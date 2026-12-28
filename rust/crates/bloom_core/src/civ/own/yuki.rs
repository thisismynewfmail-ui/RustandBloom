//! What only Yukimori builds: a hill with a gate for every wish, a house that is the moon, a temple where dolls
//! are left that nobody dares to throw away, a pier for sending the dead home by water. And over the snow the
//! White Heron, and somebody very large who has been sitting there since before the snow.

use super::kit::{bell, lumps, outline, v, Lump, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::p;

own! {
    super::grau::END, YUKI;
    THOUSAND_GATES "thousand gates" Faith (25, 25) (45, 46) (1, 1) (0, 4) "one:shrine", "priest,gardener", "", SHRINE (30, 280) Outer thousand;
    OPEN_SPRINGS "outdoor springs" Play (29, 29) (35, 36) (1, 1) (0, 4) "one:bathhall", "attendant*3", "", BATHHOUSE (56, 320) Outer springs;
    CEDAR_BREWERY "cedar-ball brewery" Farm (25, 25) (31, 31) (2, 2) (1, 4) "one:brewhouse", "brewer*2,seller", "", BREWERY (64, 340) Middle brewery;
    DRUM_BRIDGE "drum bridge garden" Play (31, 31) (27, 28) (1, 1) (1, 4) "one:park", "gardener,hostess", "", PARK (90, 440) Middle drum_bridge;
    WRESTLERS_RING "wrestlers' ring" Play (29, 29) (35, 35) (1, 1) (1, 4) "one:arena", "gladiator*4,usher,guard", "", ARENA (130, 600) Middle wrestlers;
    SILK_HOUSE "silk house" Craft (19, 19) (26, 27) (4, 4) (0, 3) "one:weaving", "weaver*3", "", WEAVER (36, 170) Outer silk;
    SWORD_HAMMER "swordsmith's hammer" Craft (25, 25) (22, 23) (1, 1) (1, 4) "one:smithy", "apprentice*2", "", SMITHY (50, 320) Outer hammer;
    MOON_PAVILION "moon pavilion" Table (21, 21) (24, 24) (2, 2) (1, 4) "one:tearoom", "hostess*2", "", TEAHOUSE (70, 300) Inner moon;
    ICE_HOUSE "ice house" Works (21, 21) (23, 23) (1, 1) (0, 3) "one:coldroom", "porter*2", "", GRANARY (44, 260) Outer ice;
    DOLL_TEMPLE "doll temple" Faith (23, 23) (33, 34) (2, 2) (0, 4) "one:temple", "priest*2", "", TEMPLE (76, 420) Middle dolls;
    LANTERN_PIER "pier of lanterns" Faith (17, 17) (39, 40) (1, 1) (0, 4) "one:shrine", "priest,sailor", "", SHRINE (28, 300) Quay lantern_pier;
    CRANE_HOUSE "house of the weaving crane" Shop (25, 25) (25, 25) (1, 1) (1, 4) "one:tailor", "weaver", "", TAILOR (60, 300) Inner crane_house;
    SHADOW_THEATRE "shadow theatre" Play (25, 25) (31, 32) (1, 1) (1, 4) "one:auditorium", "actor*3,usher", "", THEATRE (110, 520) Inner shadows;
    LONG_HOUSES "lane of long houses" Home (21, 21) (36, 41) (2, 2) (0, 2) "one:flat", "landlord", "", TENEMENT (24, 90) Outer long_houses;
    FIRE_WATCH "fire-watch tower" Civic (17, 17) (16, 16) (5, 5) (0, 4) "one:enginebay", "firefighter*3", "", FIRE_STATION (26, 260) Middle fire_watch;
    WHITE_HERON "White Heron Castle" Mega (73, 73) (76, 76) (6, 6) (3, 4) "one:armoury", "ruler,guard*8,servant*3,soldier*4", "", MEGA_KEEP (0, 1) Crown heron;
    SEATED_GIANT "the Seated Giant" Mega (67, 67) (66, 66) (7, 7) (3, 4) "one:temple", "ruler,priest*4,monk*8,keeper", "", MEGA_TEMPLE (0, 1) Crown giant;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::metro::since::END, YUKI;
        HELMET_POST "helmet post" Civic (23, 23) (21, 21) (2, 2) (0, 4) "one:police", "guard*2", "bell", WATCH_HOUSE (26, 210) Middle helmet;
        HELMET_GATE "helmet gate" Civic (37, 37) (41, 41) (2, 2) (1, 4) "one:police", "guard*6,captain,clerk", "bell", WATCH_HOUSE (160, 2000) Middle helmet;
        PETITION_HALL "hall of petitions" Civic (59, 59) (49, 49) (3, 3) (2, 4) "one:council", "mayor,clerk*2,scribe*2,guard*2,caretaker", "", TOWN_HALL (250, 2000) Height petitions;
    }
}

/// A gate with nothing on either side of it: its middle at the foot, whether the way through it runs along x,
/// half as wide, how high it is under the lower beam.
fn torii(k: &mut Work, (x, y, z): (i32, i32, i32), along_x: bool, half: i32, h: i32, m: Id, cap: Id) {
    let at = |a: i32| if along_x { (x, z + a) } else { (x + a, z) };
    let beam = if along_x { shape::BEAM_Z } else { shape::BEAM_X };
    for q in [-half, half] {
        let (px, pz) = at(q);
        k.fill((px, y, pz), (px, y + h + 1, pz), if half > 3 { m } else { st(m, shape::POST) });
        k.put(px, y, pz, if half > 3 { STONE_BRICK } else { st(LACQUER_BLACK, shape::POST) });
    }
    for a in -half..=half {
        let (px, pz) = at(a);
        if a.abs() < half {
            k.put(px, y + h, pz, st(m, beam));
        }
    }
    let over = half + if half > 3 { 2 } else { 1 };
    for a in -over..=over {
        let (px, pz) = at(a);
        let up = (a.abs() == over && half > 3) as i32;
        k.put(px, y + h + 2, pz, if up == 1 { st(m, shape::SLAB_TOP) } else { m });
        k.put(px, y + h + 3, pz, if up == 1 { cap } else { st(cap, shape::SLAB) });
    }
    if half > 3 {
        let (px, pz) = at(0);
        k.put(px, y + h + 1, pz, GILT);
    }
}

/// A lamp of stone, three high.
fn stone_lamp(k: &mut Work, x: i32, y: i32, z: i32) {
    k.put(x, y, z, st(STONE_BRICK, shape::WALL));
    k.put(x, y + 1, z, PAPER_LANTERN);
    k.put(x, y + 2, z, st(ASHLAR_GREY, shape::SLAB));
}

/// A fox sitting up straight, looking toward `dir`: where it sits, how much larger than life, and of what.
fn fox(k: &mut Work, at: glam::Vec3, dir: usize, big: f32, m: Id) {
    let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
    // sideways, up, toward where it looks
    let to = |a: f32, y: f32, f: f32| at + v((sx as f32 * a + dx as f32 * f) * big, y * big, (sz as f32 * a + dz as f32 * f) * big);
    k.limb(to(0.0, 0.7, -0.7), to(0.0, 2.3, 0.1), 1.05 * big, 0.72 * big, m);
    for a in [-0.45, 0.45] {
        k.limb(to(a, 0.1, 0.9), to(a, 1.8, 0.5), 0.36 * big, 0.36 * big, m);
        k.limb(to(a * 1.3, 4.0, 0.3), to(a * 1.5, 4.75, 0.3), 0.36 * big, 0.12 * big, m);
    }
    k.ball(to(0.0, 3.35, 0.35), glam::Vec3::splat(0.86 * big), m);
    k.limb(to(0.0, 3.2, 0.9), to(0.0, 3.0, 1.8), 0.46 * big, 0.24 * big, m);
    k.curve(&[(to(0.0, 0.5, -1.4), 0.4 * big), (to(0.3, 1.2, -2.3), 0.62 * big), (to(0.2, 2.6, -2.5), 0.66 * big), (to(0.0, 3.7, -2.0), 0.25 * big)], m);
    k.limb(to(0.0, 2.45, 0.5), to(0.0, 2.45, 0.9), 0.55 * big, 0.5 * big, CARPET_RED);
}

fn thousand(k: &mut Work) {
    // whoever has had a wish granted gives a gate. There is one that has not been painted, and no name on it
    k.sheet(36, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (tz, peak) = (35, 11);
    let hill = |x: i32, z: i32| {
        let q = (((x - cx) as f32 / 12.6).powi(2) + ((z - tz) as f32 / if z > tz { 9.8 } else { 13.5 }).powi(2)).sqrt();
        ((peak as f32 + 2.6) * (1.0 - q.powf(1.7)).max(0.0) + 0.2).min(peak as f32) as i32
    };
    for z in 0..d {
        for x in 0..w {
            let h = hill(x, z);
            if h > 0 {
                k.fill((x, 0, z), (x, h - 1, z), DIRT);
                k.put(x, h, z, if (x * 7 + z * 5) % 11 < 2 { MOSS_ROCK } else { GRASS });
            }
        }
    }
    // ---- the way up: along, across, along, across, and out in front of the shrine
    let legs = [((6, 0), S, 15, 0, 0), ((6, 15), E, 12, 0, 1), ((18, 15), S, 11, 1, 5), ((18, 26), W, 13, 5, 9), ((5, 26), S, 5, 9, peak), ((5, 31), E, 6, peak, peak)];
    let mut way: Vec<(i32, i32, i32, usize, bool)> = vec![];
    for ((x, z), dir, n, a, b) in legs {
        for i in 0..n {
            let y = a + (b - a) * i / (n - 1).max(1);
            way.push((x + DIR[dir].0 * i, z + DIR[dir].1 * i, y, dir, i == 0));
        }
    }
    let mut last = 0;
    for (x, z, y, dir, turn) in way.iter().copied() {
        let (sx, sz) = DIR[(dir + 1) % 4];
        let step = y > last;
        for a in -1..=1 {
            for b in if turn { -1..=1 } else { 0..=0 } {
                let (px, pz) = (x + sx * a + DIR[dir].0 * b, z + sz * a + DIR[dir].1 * b);
                k.fill((px, 0, pz), (px, y, pz), STONE_BRICK);
                k.fill((px, y + 1, pz), (px, y + 5, pz), AIR);
                k.put(px, y, pz, if step && !turn { st(STONE_BRICK, shape::STAIR + dir as u16) } else if a == 0 { STONE_BRICK } else { HERRING_STONE });
            }
        }
        last = y;
    }
    // ---- the gates
    let raw = k.r.int(4, 9);
    let mut n = 0;
    for (i, (x, z, y, dir, _)) in way.iter().copied().enumerate() {
        let near = |j: i32| way.get((i as i32 + j).max(0) as usize).is_some_and(|q| q.4);
        if i < 4 || i + 4 > way.len() || i % 2 == 1 || (-2..=2).any(near) {
            continue;
        }
        n += 1;
        torii(k, (x, y + 1, z), dir % 2 == 1, 2, 3, if n == raw { BIRCH } else if n % 7 == 3 { CARPET_RED } else { RED_LACQUER }, if n == raw { BIRCH } else { SIDING_BLACK });
    }
    torii(k, (6, 1, 2), false, 4, 6, RED_LACQUER, ROOF_BLACK);
    k.garland(v(3.0, 6.4, 2.5), v(10.0, 6.4, 2.5), 0.8, ROPE_BALE, 2, st(PLASTER_WHITE, shape::THIN));
    for (x, z, dir) in [(1.5f32, 5.0f32, E), (12.6, 5.0, W)] {
        k.fill((x as i32 - 1, 0, z as i32 - 1), (x as i32 + 1, 1, z as i32 + 1), RUSTIC_GREY);
        fox(k, v(x + 0.5, 2.0, z + 0.5), dir, 1.05, ASHLAR_WHITE);
    }
    // ---- the shrine at the top, small, because it does not have to be larger
    let y = peak;
    let (x0, x1, z0, z1) = (cx - 3, cx + 3, 33, 38);
    k.floor((cx - 5, 30, cx + 5, 39), y, |x, z| if (x + z) % 5 == 0 { MOSS_ROCK } else { GRAVEL });
    k.fill((cx - 6, y + 1, 29), (cx + 6, y + 9, 41), AIR);
    for x in cx - 6..=cx + 6 {
        k.fill((x, 0, 29), (x, y, 29), FIELD_STONE);
        k.put(x, y + 1, 29, st(RED_LACQUER, shape::FENCE));
    }
    k.fill((x0, y + 1, z0), (x1, y + 1, z1), DARK_OAK);
    for x in x0..=x1 {
        k.put(x, y + 1, z0 - 1, st(DARK_OAK, shape::STAIR + S as u16));
    }
    for yy in y + 2..=y + 5 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                k.put(x, yy, z, if a && b { RED_LACQUER } else if a { if yy == y + 3 { KUMIKO } else { PLASTER_WHITE } } else if z == z1 { SCREEN_CRANE } else { AIR });
            }
        }
    }
    k.roof((x0, z0 - 1, x1, z1), y + 5, Roof::Swept, ROOF_TEAL, 2);
    k.bench(ST_ALTAR, cx, y + 2, z1 - 1, N);
    for q in [-1, 1] {
        k.prop(p::CANDLES, (cx + q) as f32 + 0.5, y as f32 + 2.0, z1 as f32 - 0.6, 0.0);
        k.prop(p::CUSHION, (cx + q) as f32 + 0.5, y as f32 + 2.0, z0 as f32 + 1.5, 2.0);
        fox(k, v((cx + q * 5) as f32 + 0.5, y as f32 + 1.0, z0 as f32 - 0.4), N, 0.62, ASHLAR_GREY);
        k.put(cx + q * 3, y + 4, z0 - 1, st(PAPER_LANTERN, 1));
        stone_lamp(k, cx + q * 2, y + 1, 30);
    }
    k.place("shrine", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 2);
    k.focus(cx, y + 2, z0 + 1, N);
    // ---- round the back there is an older way in. These are not painted either, and are too low for people
    let back = 44;
    k.fill((cx - 1, 1, 39), (cx + 1, 3, back), AIR);
    k.fill((cx - 2, 0, 39), (cx + 2, 0, back), PEAT);
    for z in (40..back).step_by(2) {
        for q in [-1, 1] {
            k.put(cx + q, 1, z, st(DEAD_LOG, shape::THIN));
            k.put(cx + q, 2, z, st(DEAD_LOG, shape::THIN));
            k.put(cx + q, 3, z, st(DEAD_LOG, shape::BEAM_X));
        }
        k.put(cx, 3, z, st(DEAD_LOG, shape::BEAM_X));
    }
    k.fill((cx - 5, 0, 31), (cx + 5, 6, 38), PEAT);
    k.fill((cx - 4, 1, 32), (cx + 4, 4, 38), AIR);
    for (x, z) in [(cx - 3, 33), (cx + 1, 32), (cx + 3, 34), (cx - 4, 36), (cx + 4, 36), (cx - 1, 32)] {
        let f = k.pick(&[BIO_BONE, ASHLAR_WHITE, DEAD_LOG]);
        k.put(x, 1, z, st(f, shape::POST));
        k.put(x, 2, z, st(f, shape::SLAB));
    }
    k.prop(p::BONE_PILE, cx as f32 - 1.6, 1.0, 34.0, 0.6);
    k.prop(p::BONE_PILE, cx as f32 + 2.8, 1.0, 36.6, 2.0);
    k.prop(p::CANDLES, cx as f32 + 0.5, 1.0, 32.6, 0.0);
    k.put(cx, 2, 31, st(GLOW_MOSS, 0));
    k.put(cx, 1, 31, BIO_BONE);
    k.place("crypt", (cx - 4, 32, cx + 4, 38), 1);
    // ---- trees, close together
    for (x, z, t) in [(21, 7, Tree::Maple), (22, 32, Tree::Spruce), (2, 36, Tree::Spruce), (20, 39, Tree::Pine), (4, 42, Tree::Spruce), (23, 24, Tree::Spruce)] {
        let y = hill(x, z);
        k.tree(t, x, y + 1, z);
    }
    k.meadow((8, 17, 16, 24), 1, 0.0, &[FERN]);
    for z in 16..30 {
        for x in 1..w - 1 {
            let y = hill(x, z);
            if y > 0 && k.free(x, y + 1, z) && k.c.get(x, y, z) == GRASS && k.r.chance(0.16) {
                let m = k.pick(&[FERN, FERN, SPIDER_LILY, SHORT_GRASS]);
                k.put(x, y + 1, z, m);
            }
        }
    }
    for (x, z) in [(3, 8), (9, 8), (9, 13), (14, 12), (21, 17), (16, 22)] {
        stone_lamp(k, x, hill(x, z) + 1, z);
    }
    k.entry(6, 0);
    k.far([0, 0, 21], [w, 6, d - 1], 0.5, GRASS, GRASS, false);
    k.far([5, 0, 26], [w - 5, peak + 1, d - 4], 0.4, GRASS, GRASS, false);
    k.far([x0, y, z0], [x1 + 1, y + 6, z1 + 1], 0.0, RED_LACQUER, ROOF_TEAL, false);
    k.far([x0 - 2, y + 6, z0 - 3], [x1 + 3, y + 11, z1 + 3], 0.8, ROOF_TEAL, ROOF_TEAL, false);
    k.far([4, 1, 1], [9, 7, 15], 0.0, RED_LACQUER, LACQUER_BLACK, false);
    k.far([8, 2, 13], [18, 8, 18], 0.0, RED_LACQUER, LACQUER_BLACK, false);
}

fn springs(k: &mut Work) {
    // the water comes out of the rock too hot to touch, and is just right by the time it gets to the street. There is
    // one pool off to the side that nobody goes into. It is a good colour to look at
    k.sheet(28, 5);
    let (w, d) = (k.w, k.d);
    let rough = |x: i32, z: i32| ((x * 7 + z * 13).rem_euclid(5)) as f32 * 0.35;
    // ---- terraces of rock, each a little further back
    let height = |x: i32, z: i32| {
        let zz = z as f32 + rough(x, z) + ((x as f32) * 0.32).sin() * 1.2;
        if zz > 24.0 { 6 } else if x > 19 && zz > 15.5 { 5 } else if zz > 14.5 { 3 } else { 0 }
    };
    for z in 4..d {
        for x in 0..w {
            let h = height(x, z);
            for y in 0..=h {
                k.put(x, y, z, if y == h && h > 0 && (x * 5 + z * 3) % 7 < 3 { MOSS } else if h > 0 && (x + y * 2 + z) % 6 == 0 { MOSS_ROCK } else if h > 0 { SLATE_ROCK } else if (x * 3 + z * 7) % 9 == 0 { MOSS_ROCK } else { GRAVEL });
            }
        }
    }
    let pools = [(17.0f32, 9.4f32, 8.8f32, 3.6f32, 0, WATER), (12.6, 19.6, 6.4, 3.0, 3, WATER), (24.4, 20.0, 3.0, 2.6, 5, ICHOR)];
    for (px, pz, rx, rz, y, m) in pools {
        for z in 4..d {
            for x in 0..w {
                let q = ((x as f32 - px) / rx).powi(2) + ((z as f32 - pz) / rz).powi(2) + rough(x, z) * 0.10;
                if q <= 1.0 {
                    k.put(x, y - 2, z, STONE);
                    k.fill((x, y - 1, z), (x, y, z), m);
                    k.fill((x, y + 1, z), (x, y + 3, z), AIR);
                } else if q <= 1.6 && height(x, z) <= y {
                    k.fill((x, y - 1, z), (x, y, z), if (x + z) % 3 == 0 { MOSS_ROCK } else { STONE });
                    if (x * 11 + z * 5) % 6 == 0 {
                        k.put(x, y + 1, z, st(SLATE_ROCK, if (x + z) % 2 == 0 { shape::SLAB } else { shape::CUBE }));
                    }
                }
            }
        }
        for (a, b) in [(-0.6, 0.2), (0.5, -0.3), (0.0, 0.5)] {
            k.smoke((px + rx * a) as i32, y + 1, (pz + rz * b) as i32);
        }
    }
    // it spills from one to the next, and out of the rock at the top
    for (x, zt, zb, hi, lo) in [(12, 17, 12, 3, 0), (13, 17, 12, 3, 0), (10, 25, 21, 6, 3)] {
        for z in zb..=zt {
            if k.c.is_solid(x, hi, z) || k.free(x, hi, z) {
                k.put(x, hi, z, WATER);
            }
        }
        for z in zb..zt {
            if height(x, z) < hi {
                k.fill((x, lo, z), (x, hi, z), if z == zb + (zt - zb) / 2 || height(x, z + 1) == hi { WATER } else { AIR });
                k.put(x, lo, z, WATER);
            }
        }
    }
    // ---- a way up beside it, hewn, two wide
    k.fill((2, 0, 4), (5, 0, 13), HERRING_STONE);
    k.fill((2, 1, 4), (5, 5, 13), AIR);
    k.fill((3, 0, 13), (4, 3, 23), STONE_BRICK);
    k.fill((3, 4, 13), (4, 9, 23), AIR);
    k.flight((4, 1, 13), S, 3, 2, STONE_BRICK, SLATE_ROCK);
    k.fill((3, 3, 16), (4, 3, 21), STONE_BRICK);
    k.flight((4, 4, 22), S, 3, 2, STONE_BRICK, SLATE_ROCK);
    for (x, z0, z1, y) in [(2, 13, 24, 0), (5, 13, 15, 0)] {
        for z in z0..=z1 {
            let h = height(x, z).max(k.c.get(3, 3, z).min(1) as i32 * 3 + y);
            if k.free(x, h + 1, z) && k.c.is_solid(x, h, z) {
                k.put(x, h + 1, z, st(DARK_OAK, shape::FENCE));
            }
        }
    }
    // ---- the bath house, long and low, with everybody's slippers in front of it
    k.family(if k.o.tier < 2 { 0 } else { 2 });
    k.s.roof = k.pick(&[ROOF_BLACK, ROOF_ASH, ROOF_WOOD]);
    let (x0, z0, x1, z1) = (4, 27, w - 4, d - 3);
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 1, Roof::Swept)], vec![6, 11], Front::House, "split:lobby/5,changing/4,lounge/5", "", |_| {});
    for z in 25..z0 {
        for x in 1..w - 1 {
            if k.c.get(x, 6, z) != WATER {
                k.fill((x, 3, z), (x, 6, z), if z == 25 { SLATE_ROCK } else { DARK_OAK });
                if !(z == z0 - 1 && fast()[id(k.c.get(x, 7, z)) as usize].kind == Kind::Lantern) {
                    k.fill((x, 7, z), (x, 9, z), AIR);
                }
            }
        }
    }
    k.fill((3, 6, 25), (4, 6, 26), STONE_BRICK);
    // a fence of split bamboo round the red one, and paper on the rope
    for z in 15..24 {
        for x in 18..w {
            let q = |x: i32, z: i32| ((x as f32 - 24.4) / 4.3).powi(2) + ((z as f32 - 20.0) / 3.7).powi(2);
            if q(x, z) <= 1.0 && DIR.iter().any(|(a, b)| q(x + a, z + b) > 1.0) && k.c.is_solid(x, 5, z) {
                k.put(x, 6, z, st(DARK_OAK, shape::FENCE));
                k.put(x, 7, z, if (x + z) % 2 == 0 { st(ROPE_BALE, shape::SLAB) } else { st(PLASTER_WHITE, shape::THIN) });
            }
        }
    }
    // ---- a roof on posts over the middle one, with somewhere to put a towel
    let (px, pz) = (15, 19);
    for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        k.fill((px + a, 1, pz + b), (px + a, 8, pz + b), DARK_LOG);
    }
    k.roof((px - 2, pz - 2, px + 2, pz + 2), 8, Roof::Swept, ROOF_WOOD, 2);
    k.put(px, 7, pz, st(PAPER_LANTERN, 1));
    k.put(px, 8, pz, st(DARK_LOG, shape::BEAM_X));
    // ---- a bamboo that fills, and tips, and knocks on a stone
    let b = (-2..=2i16).map(|a| ([0, 0, a], st(BAMBOO, shape::BEAM_Z))).collect();
    k.mover(v(27.5, 1.8, 7.0), Motion::Swing { axis: 0, far: 0.42, every: 6.5, late: 0.0 }, b);
    k.put(27, 1, 7, st(BAMBOO, shape::FENCE));
    k.put(27, 1, 5, st(MOSS_ROCK, shape::SLAB));
    k.fill((27, 1, 9), (27, 2, 9), st(BAMBOO, shape::POST));
    // ---- the street does not need to see all of it
    for x in 0..w {
        for z in [3] {
            if !(2..=6).contains(&x) {
                k.fill((x, 1, z), (x, 2, z), if x % 4 == 0 { st(BAMBOO, 0) } else { BAMBOO_WALL });
            }
        }
    }
    for x in [2, 6] {
        k.fill((x, 1, 3), (x, 4, 3), DARK_LOG);
    }
    k.roof((2, 2, 6, 4), 4, Roof::Gable, ROOF_WOOD, 1);
    for x in 2..=6 {
        k.put(x, 4, 3, DARK_LOG);
        if x > 2 && x < 6 {
            k.put(x, 3, 3, st(AWNING_INDIGO, shape::PLATE + S as u16));
        }
    }
    k.floor((3, 0, 5, 3), 0, |_, _| STONE_BRICK);
    for (x, z) in [(7, 5), (26, 13), (1, 11)] {
        let y = height(x, z);
        stone_lamp(k, x, y + 1, z);
    }
    for (x, y, z, f) in [(8.5f32, 1.0f32, 5.6f32, 2.0f32), (22.0, 1.0, 5.4, 2.0), (18.6, 7.0, 25.8, 0.0), (7.4, 7.0, 25.8, 0.0)] {
        k.fill((x as i32 - 1, y as i32, z as i32), (x as i32, y as i32 + 1, z as i32), AIR);
        k.prop(p::BENCH, x, y, z, f);
    }
    k.prop(p::BUCKET, 6.6, 1.0, 9.0, 0.0);
    k.prop(p::BUCKET, 6.4, 1.0, 10.2, 1.0);
    k.tree(Tree::Crimson, 19, 4, 23);
    k.tree(Tree::Pine, 1, 4, 17);
    k.tree(Tree::Maple, 27, 6, 16);
    k.place("bathhall", (7, 5, 26, 13), 1);
    k.entry(4, 0);
    k.far([0, 0, 14], [w, 4, d], 0.1, SLATE_ROCK, MOSS_ROCK, false);
}

fn brewery(k: &mut Work) {
    // when the ball over the door is green the new sake is in. It goes brown as the year does
    k.sheet(40, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    k.family(1);
    let roof = k.pick(&[ROOF_BLACK, ROOF_ASH, ROOF_BLACK]);
    k.s.roof = roof;
    let (x0, z0, x1, z1) = (cx - 7, 8, cx + 7, d - 4);
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 1, Roof::Steep), Wing::new(x0 - 3, z0 + 4, x0, z1 - 1, 1, Roof::None), Wing::new(x1, z0 + 4, x1 + 3, z1 - 1, 1, Roof::None)], vec![0, 9], Front::Bay, "", "", |s| { s.lined = false; s.back_door = false; s.sealed = true });
    for (a, b, into) in [(x0 - 4, x0 - 1, E), (x1 + 1, x1 + 4, W)] {
        // aisles under a skirt of tiles
        for z in z0 + 3..=z1 {
            for x in a..=b {
                let e = if into == E { x - a } else { b - x };
                k.put(x, 7 + e, z, st(roof, shape::STAIR + into as u16));
                if e > 0 {
                    k.fill((x, 7, z), (x, 6 + e, z), if z == z0 + 4 || z == z1 - 1 { PLASTER_WHITE } else { AIR });
                }
            }
        }
        k.fill((a + 1, 7, z0 + 5), (b, 8, z1 - 2), AIR);
    }
    for z in z0 + 5..z1 - 1 {
        // open between the aisles and the hall
        for x in [x0, x1] {
            let post = (z - z0) % 4 == 1;
            k.fill((x, 1, z), (x, 7, z), if post { DARK_LOG } else { AIR });
            k.put(x, 8, z, DARK_LOG);
        }
    }
    // ---- the ball, under a little roof of its own
    let hue = k.pick(&[HEDGE, HEDGE, LEAVES_PINE, NEEDLES]);
    k.fill((cx - 1, 17, z0 - 5), (cx + 1, 17, z0), DARK_LOG);
    k.roof((cx - 2, z0 - 5, cx + 2, z0 - 1), 17, Roof::Gable, roof, 1);
    for q in [-1, 1] {
        k.fill((cx + q * 4, 11, z0), (cx + q * 4, 13, z0), KUMIKO);
        k.fill((cx + q * 3, 11, z0), (cx + q * 3, 13, z0), KUMIKO);
    }
    let mut b = vec![([0, 0, 0], ROPE_BALE), ([0, -1, 0], ROPE_BALE)];
    for x in -3..=3i16 {
        for y in -3..=3i16 {
            for z in -3..=3i16 {
                if (v(x as f32, y as f32, z as f32)).length() <= 3.1 {
                    b.push(([x, y - 4, z], hue));
                }
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, 16.5, z0 as f32 - 2.5), Motion::Swing { axis: 0, far: 0.05, every: 7.0, late: 0.0 }, b);
    // ---- casks in straw, stacked for everybody to see who has been giving
    for (row, n) in [(0, 4), (1, 3), (2, 2)] {
        for i in 0..n {
            for q in [-1, 1] {
                let x = cx + q * (4 + row + i * 2) + if q < 0 { -1 } else { 0 };
                let y = 1 + row * 2;
                if !(1..w - 2).contains(&x) {
                    continue;
                }
                k.fill((x, y, 3), (x + 1, y + 1, 4), REED_MAT);
                let mark = k.pick(&[SCREEN_CRANE, GILT, CARPET_RED, NAMAKO]);
                k.put(x, y, 2, st(mark, shape::PLATE + S as u16));
                k.put(x + 1, y, 2, st(mark, shape::PLATE + S as u16));
                k.put(x, y + 1, 2, st(ROPE_BALE, shape::PLATE + S as u16));
                k.put(x + 1, y + 1, 2, st(ROPE_BALE, shape::PLATE + S as u16));
            }
        }
    }
    // ---- three tuns one could keep a family in. The third has been roped shut, and is never tapped
    for (i, (x, z)) in [(cx - 5, z1 - 4), (cx, z1 - 4), (cx + 5, z1 - 4)].into_iter().enumerate() {
        k.drum(x as f32, z as f32, 2.4, 1, 6, SPRUCE);
        for y in [1, 3, 5] {
            k.about(x as f32, z as f32, 2.4, 20, 0.0, |c, x, z, _| c.put(x, y, z, BAMBOO_WALL));
        }
        k.disc(x as f32, z as f32, 1.9, 5, if i == 2 { BATTEN_DARK } else { PLASTER_CREAM });
        k.disc(x as f32, z as f32, 1.9, 1, SPRUCE);
        if i == 2 {
            k.about(x as f32, z as f32, 3.3, 14, 0.0, |c, x, z, _| c.soft(x, 4, z, st(ROPE_BALE, 0)));
            for a in -1..=1 {
                k.put(x + a, 3, z - 3, st(PLASTER_WHITE, shape::PLATE + S as u16));
            }
        } else {
            k.put(x, 2, z - 3, st(BRASS, shape::BEAM_Z));
        }
    }
    // a gangway across the back of them, to stir from
    k.floor((x0 + 1, z1 - 1, x1 - 1, z1 - 1), 5, |_, _| DARK_OAK);
    k.flight((x0 + 1, 1, z1 - 6), S, 5, 1, DARK_OAK, KEEP);
    for x in x0 + 2..x1 {
        k.soft(x, 6, z1 - 2, st(DARK_OAK, shape::FENCE));
    }
    k.prop(p::BROOM, cx as f32 - 4.0, 6.0, z1 as f32 - 0.6, 0.0);
    // ---- the floor: coppers, a till by the door, the press with its beam and the stones on the end of it
    k.bench(ST_BREWER, cx - 5, 1, z0 + 4, E);
    k.bench(ST_BREWER, cx - 5, 1, z0 + 6, E);
    k.bench(ST_BREWER, cx - 5, 1, z0 + 8, E);
    k.bench(ST_REGISTER, cx + 5, 1, z0 + 2, W);
    k.fill((cx + 4, 1, z0 + 5), (cx + 6, 2, z0 + 7), SPRUCE);
    k.put(cx + 5, 3, z0 + 6, st(SAILCLOTH, 0));
    k.fill((cx + 7, 1, z0 + 6), (cx + 7, 6, z0 + 6), DARK_LOG);
    let mut b: Vec<_> = (-10..=0i16).map(|a| ([a, 0, 0], DARK_LOG)).collect();
    b.extend([([-10, -1, 0], CHAIN), ([-10, -2, 0], RUSTIC_GREY), ([-9, -1, 0], CHAIN), ([-9, -2, 0], RUSTIC_GREY)]);
    k.mover(v(cx as f32 + 7.5, 5.5, z0 as f32 + 6.5), Motion::Swing { axis: 5, far: 0.05, every: 19.0, late: 0.0 }, b);
    for i in 0..3 {
        k.prop(p::BARREL, x1 as f32 + 2.2, 1.0, z0 as f32 + 6.0 + i as f32 * 1.2, 0.0);
        k.prop(p::SACK, x0 as f32 - 1.4, 1.0, z0 as f32 + 6.0 + i as f32 * 0.9, 0.0);
    }
    k.supper(p::LOW_TABLE, x1 as f32 + 1.6, 1.0, z0 as f32 + 12.0, true, p::CUSHION, &[p::BOTTLE, p::TEACUP]);
    for (x, z) in [(cx - 3, z0 + 4), (cx + 3, z0 + 4), (cx - 3, z0 + 9), (cx + 3, z0 + 9)] {
        k.put(x, 8, z, st(PAPER_LANTERN, 1));
    }
    k.place("brewhouse", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    // ---- and the chimney over the steamer, square, with the name down it for those who come by road
    let (fx, fz) = (x1 + 2, z1 + 1);
    for y in 0..=23 {
        k.fill((fx - 1, y, fz - 1), (fx + 1, y, fz + 1), if y == 22 { WHITE_BRICK } else { RED_BRICK });
    }
    k.fill((fx, 20, fz), (fx, 23, fz), AIR);
    for y in (9..20).step_by(2) {
        k.put(fx, y, fz - 2, st(PLASTER_WHITE, shape::PLATE + S as u16));
    }
    k.smoke(fx, 24, fz);
    k.far([fx - 1, 0, fz - 1], [fx + 2, 24, fz + 2], 0.0, RED_BRICK, RED_BRICK, false);
}

fn drum_bridge(k: &mut Work) {
    // with its reflection the bridge makes a whole moon. Something white goes through it on still evenings
    k.sheet(24, 7);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 15);
    let shore = |x: i32, z: i32| {
        let (a, b) = ((x - cx) as f32, (z - cz) as f32);
        let t = b.atan2(a);
        a.hypot(b * 1.25) - (11.2 + (t * 3.0).sin() * 1.3 + (t * 5.0 + 1.0).cos() * 0.7)
    };
    // ---- the pond, deep in the middle, and stones along it
    for z in 0..d {
        for x in 0..w {
            let q = shore(x, z);
            if q < 0.0 {
                let deep = if q < -5.0 { 5 } else if q < -2.0 { 3 } else { 1 };
                k.fill((x, -deep - 1, z), (x, -deep, z), if (x + z) % 3 == 0 { MOSS_ROCK } else { MUD });
                k.fill((x, -deep, z), (x, 0, z), WATER);
            } else if q < 1.3 {
                k.put(x, 0, z, if (x * 5 + z * 3) % 4 == 0 { MOSS_ROCK } else { STONE });
                if (x * 7 + z * 11) % 9 == 0 {
                    k.put(x, 1, z, st(SLATE_ROCK, shape::SLAB));
                }
            } else {
                k.put(x, 0, z, if (x * 3 + z * 5) % 13 == 0 { GRAVEL } else { MOSS });
            }
        }
    }
    // ---- the bridge, across the front of it, as round as it can be and still be walked
    let bz = cz - 5;
    let rise = |a: i32| { let t = (a as f32 / 8.5).abs(); if t > 1.0 { 0.0 } else { 6.4 * (1.0 - t * t).sqrt() } };
    let red = if k.o.tier >= 2 { RED_LACQUER } else { SPRUCE };
    for a in -9..=9i32 {
        let y = (rise(a) - 0.4).round().max(0.0) as i32;
        let up = (rise(a.abs() - 1) - 0.4).round().max(0.0) as i32;
        for z in bz - 1..=bz + 1 {
            let x = cx + a;
            // (steps where it is steep: never more than one at a time)
            for h in y..up.max(y) {
                k.put(x, h + 1, z, st(red, shape::STAIR + if a < 0 { E } else { W } as u16));
            }
            k.put(x, y, z, if y == 0 && a.abs() == 9 { STONE_BRICK } else { red });
            if y > 1 {
                k.put(x, y - 1, z, st(DARK_OAK, if z == bz { shape::SLAB_TOP } else { shape::CUBE }));
            }
        }
        for z in [bz - 2, bz + 2] {
            let x = cx + a;
            let y = y.max(up);
            k.put(x, y, z, st(red, shape::SLAB_TOP));
            k.put(x, y + 1, z, if a % 3 == 0 { red } else { st(red, shape::FENCE) });
            if a % 3 == 0 {
                k.put(x, y + 2, z, if a == 0 { GILT } else { st(GILT, shape::SLAB) });
            }
            if (y - 1..=y).contains(&(up - 1)) && up > 1 {
                k.put(x, y - 1, z, st(DARK_OAK, shape::CUBE));
            }
        }
    }
    // ---- an island with a roof on it, and stones to it through the water
    let (ix, iz) = (cx + 4, cz + 3);
    k.carve(v(ix as f32 - 5.0, -5.0, iz as f32 - 4.0), v(ix as f32 + 6.0, 1.0, iz as f32 + 5.0), |q| (q.x - ix as f32 - 0.5).hypot((q.z - iz as f32 - 0.5) * 1.15) <= 4.4 - q.y.max(-4.0) * 0.18, |q| if q.y > 0.0 && q.y < 1.0 { MOSS } else { MOSS_ROCK });
    k.floor((ix - 2, iz - 2, ix + 2, iz + 2), 1, |_, _| DARK_OAK);
    for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        k.fill((ix + a, 2, iz + b), (ix + a, 5, iz + b), st(red, 0));
    }
    for a in -1..=1 {
        k.put(ix + a, 2, iz + 2, st(KUMIKO, shape::PANE));
        k.put(ix + a, 3, iz + 2, st(KUMIKO, shape::PANE));
        k.put(ix + 2, 2, iz + a, st(red, shape::FENCE));
    }
    k.roof((ix - 2, iz - 2, ix + 2, iz + 2), 5, Roof::Swept, ROOF_TEAL, 2);
    k.put(ix, 5, iz, st(PAPER_LANTERN, 1));
    k.supper(p::LOW_TABLE, ix as f32 + 0.6, 2.0, iz as f32 + 0.4, true, p::CUSHION, &[p::TEAPOT, p::TEACUP]);
    k.place("tearoom", (ix - 1, iz - 1, ix + 1, iz + 1), 2);
    k.put(ix - 3, 1, iz, st(DARK_OAK, shape::STAIR + E as u16));
    let mut x = ix - 4;
    while x > 0 && shore(x, iz) < 0.6 {
        k.fill((x, -4, iz), (x, 0, iz), STONE);
        k.put(x, 1, iz, AIR);
        if (x - ix) % 2 == 0 {
            k.put(x, 0, iz, MOSS_ROCK);
        }
        x -= 1;
    }
    // ---- what lives in it
    let fish = |m: Id, tail: Id| vec![([0i16, 0i16, 0i16], st(m, shape::BEAM_X)), ([1, 0, 0], st(m, shape::BEAM_X)), ([-1, 0, 0], st(tail, shape::PLATE + N as u16))];
    for (i, (r, y, rate, m, t)) in [(6i16, -0.3f32, 0.021f32, CORAL_FLAME, PLASTER_WHITE), (4, -0.9, -0.03, PLASTER_WHITE, CLAD_RED), (8, -0.5, 0.016, CLAD_RED, PLASTER_WHITE), (5, -0.2, -0.018, GILT, GILT)].into_iter().enumerate() {
        let m = if m == CORAL_FLAME { TILE_TERRACOTTA } else { m };
        let mut b = vec![];
        for (n, q) in [0i16, 1].into_iter().enumerate() {
            for (at, s) in fish(m, t) {
                let s2 = if n == 0 { 1 } else { -1 };
                b.push(([at[0] * -s2, at[1], (r + q) * s2], s));
            }
        }
        k.mover(v(cx as f32 - 3.0 + i as f32 * 1.2, y, cz as f32 + 0.5), Motion::Spin { axis: 1, rate }, b);
    }
    let mut b = vec![];
    for a in -5..=5i16 {
        let r = ((1.0 - (a as f32 / 5.6).powi(2)) * 1.6) as i16;
        for c in -r..=r {
            b.push(([a, 0, c], st(PLASTER_WHITE, if c.abs() == r { shape::SLAB } else { shape::CUBE })));
        }
    }
    k.mover(v(6.5, -4.0, bz as f32 + 1.0), Motion::Slide { axis: 0, far: w as f32 - 13.0, every: 97.0, rest: 0.3, late: 0.0 }, b);
    // ---- the rest of the garden is mostly restraint
    k.floor((cx - 1, 0, cx + 1, 3), 0, |_, _| STONE_BRICK);
    for a in -11..=11i32 {
        if a.abs() > 8 {
            for z in bz - 1..=bz + 1 {
                k.put(cx + a, 0, z, STONE_BRICK);
                k.fill((cx + a, 1, z), (cx + a, 2, z), if a.abs() > 9 { AIR } else { k.c.get(cx + a, 1, z) });
            }
        }
    }
    for x in 3..w - 3 {
        for z in 3..=4 {
            if shore(x, z) > 0.0 {
                k.put(x, 0, z, HERRING_STONE);
                k.put(x, 1, z, AIR);
            }
        }
    }
    for q in [-1, 1] {
        for z in 5..bz {
            for a in 10..=11 {
                k.put(cx + q * a, 0, z, HERRING_STONE);
                k.put(cx + q * a, 1, z, AIR);
            }
        }
        k.fill((cx + q * 3, 1, 1), (cx + q * 3, 4, 1), DARK_LOG);
        stone_lamp(k, cx + q * 8, 1, 5);
    }
    k.roof((cx - 3, 0, cx + 3, 2), 4, Roof::Gable, ROOF_WOOD, 1);
    for x in cx - 3..=cx + 3 {
        k.put(x, 4, 1, DARK_LOG);
    }
    for x in 0..w {
        for z in [0, d - 1] {
            if (x - cx).abs() > 3 || z > 0 {
                k.put(x, 1, z, BAMBOO_WALL);
                k.put(x, 2, z, st(BAMBOO_WALL, shape::SLAB));
            }
        }
    }
    for z in 0..d {
        for x in [0, w - 1] {
            k.put(x, 1, z, BAMBOO_WALL);
            k.put(x, 2, z, st(BAMBOO_WALL, shape::SLAB));
        }
    }
    for (x, z, f) in [(3.5f32, 20.5f32, 1.0f32), (w as f32 - 2.6, 9.0, 3.0), (12.0, d as f32 - 2.4, 0.0)] {
        k.put(x as i32, 1, z as i32, AIR);
        k.prop(p::BENCH, x, 1.0, z, f);
    }
    k.tree(Tree::Pine, 3, 1, 5);
    k.tree(Tree::Cherry, w - 5, 1, d - 5);
    k.tree(Tree::Maple, 5, 1, d - 5);
    k.tree(Tree::Willow, w - 4, 1, 13);
    k.meadow((1, 1, w - 2, d - 2), 1, 0.05, &[IRIS, FERN, SHORT_GRASS]);
    for (x, z) in [(cx - 6, cz + 2), (cx - 4, cz + 4), (cx + 9, cz - 1)] {
        if k.c.get(x, 0, z) == WATER {
            k.put(x, 1, z, LILY);
        }
    }
    k.place("park", (2, 3, w - 3, 5), 1);
    k.focus(cx, 1, 3, N);
    k.entry(cx, 0);
    k.far([cx - 9, 0, bz - 2], [cx + 10, 8, bz + 3], 0.6, red, red, false);
    k.far([ix - 4, 5, iz - 4], [ix + 5, 11, iz + 5], 0.9, ROOF_TEAL, ROOF_TEAL, false);
}

fn wrestlers(k: &mut Work) {
    // the drum at dawn says that there will be wrestling. The ring is older than the hall, and made of something else
    k.sheet(42, 5);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 21);
    let half = 11;
    let roof = k.pick(&[ROOF_BLACK, ROOF_ASH, ROOF_BLUE]);
    let red = if k.o.tier >= 2 { RED_LACQUER } else { DARK_LOG };
    k.floor((cx - half, cz - half, cx + half, cz + half), 0, |x, z| if (x - cx).abs().max((z - cz).abs()) == half { STONE_BRICK } else { DARK_OAK });
    // ---- three steps of mats on every side, looking down on the ring
    for z in cz - half + 1..cz + half {
        for x in cx - half + 1..cx + half {
            let e = (x - cx).abs().max((z - cz).abs());
            let aisle = (x - cx).abs() <= 1 || (z - cz).abs() <= 1;
            // (they come in at the front, between the seats)
            let way = z < cz && (x - cx).abs() <= 1;
            let h = if way { 0 } else { match e { 10 => 3, 8..=9 => 2, 7 => 1, _ => 0 } };
            for y in 1..=h {
                k.put(x, y, z, if y == h { if aisle { DARK_OAK } else { TATAMI } } else { DARK_OAK });
            }
            if way {
                k.put(x, 0, z, if x == cx { CARPET_RED } else { DARK_OAK });
            } else if aisle && (z - cz).abs() == e && (7..=10).contains(&e) && e != 9 {
                k.put(x, h, z, st(DARK_OAK, shape::STAIR + if z < cz { N } else { S } as u16));
            } else if aisle && (x - cx).abs() == e && (7..=10).contains(&e) && e != 9 {
                k.put(x, h, z, st(DARK_OAK, shape::STAIR + if x < cx { W } else { E } as u16));
            }
        }
    }
    for side in 0..4usize {
        let ((dx, dz), (sx, sz)) = (DIR[side], DIR[(side + 1) % 4]);
        for (e, y) in [(7, 2), (9, 3), (10, 4)] {
            for s in [-7, -5, -3, 3, 5, 7] {
                if (s as i32).abs() < e && k.r.chance(0.85) {
                    k.prop(p::CUSHION, (cx + dx * e + sx * s) as f32 + 0.5, y as f32, (cz + dz * e + sz * s) as f32 + 0.5, ((side + 2) % 4) as f32);
                }
            }
        }
    }
    // ---- the ring: a block of clay, a circle of rope let into it, salt, and water for whoever won
    k.fill((cx - 4, 1, cz - 4), (cx + 4, 1, cz + 4), ADOBE);
    for (a, b, dir) in [(0, -5, S), (0, 5, N), (-5, 0, E), (5, 0, W)] {
        k.put(cx + a, 1, cz + b, st(ADOBE, shape::STAIR + dir as u16));
    }
    k.about(cx as f32, cz as f32, 3.3, 26, 0.0, |c, x, z, _| c.put(x, 2, z, st(ROPE_BALE, shape::CARPET)));
    k.put(cx, 1, cz, BONE_BRICK);
    for (a, b) in [(-1, 0), (1, 0)] {
        k.put(cx + a, 2, cz + b, st(PLASTER_WHITE, shape::CARPET));
    }
    k.prop(p::BUCKET, cx as f32 - 3.6, 2.0, cz as f32 - 3.4, 0.0);
    k.focus(cx, 2, cz - 1, N);
    k.place("arena", (cx - 3, cz - 3, cx + 3, cz + 3), 2);
    // ---- the roof over the ring hangs from the roof over the hall. Four tassels, one for each of the winds
    k.roof((cx - 4, cz - 4, cx + 4, cz + 4), 9, Roof::Swept, roof, 1);
    k.fill((cx - 4, 9, cz - 4), (cx + 4, 9, cz + 4), CARPET_BLUE);
    for (a, b, m) in [(-4, -4, GLAZED_GREEN), (4, -4, CARPET_RED), (-4, 4, PLASTER_WHITE), (4, 4, LACQUER_BLACK)] {
        for y in 14..=17 {
            k.put(cx + a, y, cz + b, CHAIN);
        }
        let every = 5.0 + (a + b) as f32 * 0.1;
        k.mover(v((cx + a) as f32 + 0.5, 8.9, (cz + b) as f32 + 0.5), Motion::Swing { axis: 0, far: 0.07, every, late: 0.0 }, vec![([0, 0, 0], st(m, shape::POST)), ([0, -1, 0], st(m, shape::POST)), ([0, -2, 0], st(m, shape::THIN))]);
    }
    k.put(cx, 8, cz, st(PAPER_LANTERN, 1));
    // ---- the hall: posts, a skirt of roof, a band of paper to let light in, and the great roof over all
    for z in cz - half..=cz + half {
        for x in cx - half..=cx + half {
            let (a, b) = ((x - cx).abs(), (z - cz).abs());
            let e = a.max(b);
            if e == half {
                let post = a.min(b) % 4 == 3 || a == b;
                for y in 1..=8 {
                    let door = a.min(b) <= 1 && y <= 4;
                    k.put(x, y, z, if post { red } else if door { AIR } else if y <= 2 { BATTEN_DARK } else if y <= 6 { KUMIKO } else { PLASTER_WHITE });
                }
            }
            if e == 8 {
                for y in 9..=16 {
                    let post = a.min(b) % 4 == 0 || a == b;
                    k.put(x, y, z, if post { red } else if y < 12 { AIR } else if y < 15 { SHOJI } else { PLASTER_WHITE });
                }
            }
            if e < half {
                k.fill((x, 5, z), (x, 8, z), if k.c.get(x, 8, z) == KEEP { AIR } else { k.c.get(x, 8, z) });
            }
        }
    }
    for e in 8..=13 {
        for z in cz - e..=cz + e {
            for x in cx - e..=cx + e {
                let (a, b) = ((x - cx).abs(), (z - cz).abs());
                if a.max(b) == e && (0..d).contains(&z) {
                    let up = if a == e && a >= b { if x < cx { E } else { W } } else if z < cz { S } else { N };
                    let y = 8 + (13 - e) * 2 / 3 + (a == b && e >= 12) as i32;
                    k.put(x, y, z, if (13 - e) % 3 == 1 { roof } else { st(roof, shape::STAIR + up as u16) });
                    if e < 12 && e > 8 {
                        k.soft(x, y - 1, z, st(DARK_OAK, shape::SLAB_TOP));
                    }
                }
            }
        }
    }
    k.roof((cx - 8, cz - 8, cx + 8, cz + 8), 16, Roof::Swept, roof, 3);
    for q in [-1, 1] {
        // horns on the ridge
        let y = super::super::face::peak(&k.c, cx + q * 5, cz).unwrap_or(26);
        for t in 0..=4 {
            for side in [-1, 1] {
                k.put(cx + q * 5, y + t, cz + side * t, if t == 4 { GILT } else { red });
            }
        }
        k.prop(p::BANNER, (cx + q * 9) as f32, 9.0, cz as f32 - 7.4, 0.0);
    }
    // ---- in front: names on banners, and the drum on its tower of poles
    let (tx, tz) = (if k.r.chance(0.5) { 4 } else { w - 5 }, 5);
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.strut((tx + a * 3, 0, tz + b * 3), (tx + a * 2, 18, tz + b * 2), DARK_LOG);
    }
    for y in [5, 10, 15] {
        for (a, b) in [((-3, -3), (3, -3)), ((3, -3), (3, 3)), ((3, 3), (-3, 3)), ((-3, 3), (-3, -3))] {
            let s = if y == 5 { 1.0 } else { 0.76 };
            let f = |q: i32| (q as f32 * s).round() as i32;
            k.strut((tx + f(a.0), y, tz + f(a.1)), (tx + f(b.0), y, tz + f(b.1)), st(BAMBOO_WALL, 0));
        }
    }
    k.fill((tx, 1, tz), (tx, 18, tz), st(DARK_LOG, 0));
    k.ladder(tx, tz + 1, 1, 19, N);
    k.floor((tx - 2, tz - 2, tx + 2, tz + 2), 18, |x, z| if (x, z) == (tx, tz + 1) { st(LADDER, N as u16) } else { DARK_OAK });
    k.rail((tx - 2, tz - 2, tx + 2, tz + 2), 19, st(red, shape::FENCE));
    for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        k.fill((tx + a, 19, tz + b), (tx + a, 22, tz + b), st(red, 0));
    }
    k.roof((tx - 2, tz - 2, tx + 2, tz + 2), 22, Roof::Swept, roof, 1);
    k.prop(p::DRUM, tx as f32 + 0.5, 19.0, tz as f32 - 0.8, 0.0);
    k.put(tx, 21, tz, st(PAPER_LANTERN, 1));
    k.put(tx, 22, tz, st(DARK_LOG, shape::BEAM_X));
    k.put(tx, 19, tz, AIR);
    for i in 0..5 {
        let x = if tx < cx { 11 + i * 4 } else { 1 + i * 4 };
        let z = 3 + (i % 2) * 2;
        if (x - cx).abs() < 3 {
            continue;
        }
        let m = k.pick(&[AWNING_INDIGO, CARPET_RED, GLAZED_LAPIS, SIDING_YELLOW, GLAZED_GREEN]);
        k.fill((x, 0, z), (x, 10, z), st(BAMBOO, shape::POST));
        let cloth = (0..8i16).map(|y| ([0, -y, 0], st(m, shape::PLATE + W as u16))).collect();
        let late = k.r.f32();
        k.mover(v(x as f32 + 1.2, 10.4, z as f32 + 0.5), Motion::Swing { axis: 2, far: 0.12, every: 3.4, late }, cloth);
    }
    k.floor((cx - 2, 0, cx + 2, cz - half - 1), 0, |_, _| STONE_BRICK);
    k.bench(ST_REGISTER, cx + 4, 1, cz - half - 3, N);
    k.bench(ST_STALL, cx - 4, 1, cz - half - 3, N);
    k.entry(cx, 0);
    k.far([cx - half, 0, cz - half], [cx + half + 1, 9, cz + half + 1], 0.0, KUMIKO, roof, true);
    k.far([cx - 13, 8, cz - 13], [cx + 14, 12, cz + 14], 0.4, roof, roof, false);
    k.far([cx - 8, 12, cz - 8], [cx + 9, 17, cz + 9], 0.0, SHOJI, roof, true);
    k.far([cx - 11, 17, cz - 11], [cx + 12, 30, cz + 12], 0.9, roof, roof, false);
    k.far([tx - 3, 0, tz - 3], [tx + 4, 25, tz + 4], 0.3, DARK_LOG, roof, false);
}

fn silk(k: &mut Work) {
    // the whole house is kept warm for them. One can hear them eat all night. In the top loft there is one cocoon that
    // was not hung there by anybody, as long as a man is tall
    k.sheet(34, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (z0, z1) = (4, d - 3);
    let straw = if k.r.chance(0.35) { ROOF_MOSS } else { THATCH };
    let half = |y: i32| 9.3 - (y - 3) as f32 * 0.40;
    let top = 25;
    // ---- the roof is the house: it starts at one's shoulder and does not stop
    for z in z0 - 2..=z1 + 1 {
        for y in 3..=top {
            let q = half(y);
            for x in 0..w {
                let a = (x - cx).abs() as f32;
                if a <= q {
                    k.put(x, y, z, if a > q - 2.2 { straw } else if y > top - 3 { straw } else { AIR });
                }
            }
        }
    }
    k.soften((0, 3, z0 - 2), (w - 1, top, z1 + 1));
    for z in z0 - 2..=z1 + 1 {
        k.put(cx, top + 1, z, st(straw, shape::SLAB));
        if (z - z0) % 4 == 0 {
            for q in [-1, 1] {
                k.put(cx + q, top + 1, z, st(DARK_LOG, shape::BEAM_X));
                k.put(cx + q * 2, top, z, st(DARK_LOG, shape::BEAM_X));
            }
            k.put(cx, top + 2, z, st(DARK_LOG, shape::BEAM_X));
        }
    }
    // ---- the two ends of it, boards and paper, a row of lights to every loft
    let floors = [0, 6, 11, 16];
    for z in [z0, z1] {
        for y in 1..=top - 3 {
            for x in cx - 7..=cx + 7 {
                let a = (x - cx).abs();
                if a as f32 > half(y.max(3)) - 1.0 || a > 7 {
                    continue;
                }
                let f = floors.iter().rev().find(|f| **f < y).copied().unwrap_or(0);
                let up = y - f;
                let pane = up >= 2 && up <= if f == 0 { 4 } else { 3 } && a % 4 != 3 && a as f32 <= half(y.max(3)) - 3.4;
                k.put(x, y, z, if floors.contains(&y) || a % 4 == 3 && y < 20 { DARK_LOG } else if pane { if f == 0 { KUMIKO } else { SHOJI } } else if y > 19 { BATTEN_DARK } else { SPRUCE });
            }
        }
    }
    // the low walls under the eaves
    for z in z0..=z1 {
        for x in [cx - 7, cx + 7] {
            for y in 1..=5 {
                k.put(x, y, z, if (z - z0) % 4 == 0 { DARK_LOG } else if y == 1 { FIELD_STONE } else if (2..=3).contains(&y) && (z - z0) % 4 == 2 { SHOJI } else { PLASTER_CREAM });
            }
        }
        for x in cx - 6..=cx + 6 {
            k.put(x, 0, z, if z > z0 && z < z1 { TATAMI } else { DARK_LOG });
            if z > z0 && z < z1 {
                k.fill((x, 1, z), (x, 5, z), AIR);
            }
        }
    }
    for (i, f) in floors[1..].iter().enumerate() {
        for z in z0 + 1..z1 {
            for x in cx - 7..=cx + 7 {
                if k.c.get(x, *f, z) == AIR {
                    k.put(x, *f, z, if (x + z + i as i32) % 5 == 0 { SPRUCE } else { DARK_OAK });
                }
            }
            if (z - z0) % 4 == 0 {
                for x in cx - 6..=cx + 6 {
                    k.soft(x, f - 1, z, st(DARK_LOG, shape::BEAM_X));
                }
            }
        }
    }
    // ---- the door, and three stairs, each narrower
    k.door(cx, 1, z0, N, DOOR_SHOJI);
    k.put(cx, 3, z0, DARK_LOG);
    for x in [cx - 1, cx + 1] {
        k.fill((x, 1, z0), (x, 3, z0), DARK_LOG);
        k.put(x * 2 - cx, 3, z0 - 1, st(PAPER_LANTERN, 1));
    }
    k.floor((cx - 1, 0, cx + 1, z0 - 1), 0, |_, _| STONE_BRICK);
    k.flight((cx + 5, 1, z1 - 3), N, 6, 1, DARK_OAK, KEEP);
    k.flight((cx - 4, 7, z0 + 4), S, 5, 1, DARK_OAK, KEEP);
    k.flight((cx + 2, 12, z1 - 4), N, 5, 1, DARK_OAK, KEEP);
    // ---- below: a hearth sunk in the floor, looms, where the family sleeps
    k.fill((cx - 1, 0, z0 + 6), (cx + 1, 0, z0 + 8), RUSTIC_GREY);
    k.put(cx, 0, z0 + 7, EMBER);
    k.prop(p::POT, cx as f32 + 0.5, 1.0, z0 as f32 + 7.5, 0.0);
    k.fill((cx, 3, z0 + 7), (cx, 4, z0 + 7), CHAIN);
    for (x, z, f) in [(cx - 2, z0 + 7, 1.0), (cx + 2, z0 + 7, 3.0), (cx, z0 + 9, 0.0), (cx, z0 + 5, 2.0)] {
        k.prop(p::CUSHION, x as f32 + 0.5, 1.0, z as f32 + 0.5, f);
    }
    k.place("living", (cx - 3, z0 + 4, cx + 3, z0 + 10), 1);
    k.bench(ST_LOOM, cx - 5, 1, z0 + 3, E);
    k.bench(ST_LOOM, cx - 5, 1, z0 + 6, E);
    k.bench(ST_LOOM, cx - 5, 1, z0 + 9, E);
    k.bench(ST_STOVE, cx + 5, 1, z0 + 3, W);
    k.prop(p::SPINNING, cx as f32 + 5.4, 1.0, z0 as f32 + 6.5, 3.0);
    k.prop(p::WOOL_BALE, cx as f32 + 5.4, 1.0, z0 as f32 + 8.5, 3.0);
    for i in 0..3 {
        k.prop(p::COT, cx as f32 - 3.5 + i as f32 * 2.0, 1.0, z1 as f32 - 1.6, 0.0);
    }
    k.place("weaving", (cx - 6, z0 + 1, cx - 3, z1 - 6), 1);
    k.put(cx - 3, 5, z0 + 3, st(PAPER_LANTERN, 1));
    k.put(cx + 3, 5, z1 - 4, st(PAPER_LANTERN, 1));
    // ---- above: trays, one over another, and white things in the trays
    for (f, n, from) in [(6, 5, 2), (11, 3, 4), (16, 1, 6)] {
        for z in (z0 + from..z1 - 3).step_by(3) {
            for q in [-1, 1] {
                for a in (n - 2).max(1)..=n {
                    let x = cx + q * a;
                    if !k.free(x, f + 1, z) || !k.c.is_solid(x, f, z) || !k.free(x, f + 1, z - 1) || !k.free(x, f + 1, z + 1) {
                        continue;
                    }
                    let full = k.r.chance(0.7);
                    for y in 1..=3 {
                        k.put(x, f + y, z, if y % 2 == 1 { st(BAMBOO_WALL, shape::SLAB_TOP) } else if full { st(PLASTER_WHITE, shape::POST) } else { AIR });
                    }
                }
            }
        }
        k.put(cx, f + 4, z0 + 3, st(PAPER_LANTERN, 1));
        k.place("store", (cx - n, z0 + 1, cx + n, z1 - 1), f + 1);
    }
    let big = vec![([0, 0, 0], ROPE_BALE), ([0, -1, 0], st(PLASTER_WHITE, shape::POST)), ([0, -2, 0], PLASTER_WHITE), ([0, -3, 0], PLASTER_WHITE), ([0, -4, 0], st(PLASTER_WHITE, shape::POST))];
    k.mover(v(cx as f32 - 0.5, 21.8, z1 as f32 - 3.0), Motion::Swing { axis: 2, far: 0.06, every: 3.1, late: 0.0 }, big);
    // mulberry by the door
    k.tree(Tree::Bloom, 2, 1, 1);
    k.prop(p::BASKET, cx as f32 + 3.0, 1.0, 2.0, 0.0);
    k.prop(p::BASKET, cx as f32 + 4.0, 1.0, 2.3, 0.0);
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([1, 3, z0 - 2], [w - 1, top + 1, z1 + 2], 0.95, straw, straw, false);
}

fn hammer(k: &mut Work) {
    // the stream does the heavy work, and he does the rest at night, by the colour
    k.sheet(30, 5);
    let (w, d) = (k.w, k.d);
    let roof = k.pick(&[ROOF_WOOD, ROOF_ASH, ROOF_BLACK]);
    let (x0, z0, x1, z1) = (9, 5, w - 3, d - 5);
    k.family(if k.o.tier < 3 { 0 } else { 2 });
    k.floor((x0, z0, x1, z1), 0, |x, z| if (x + z * 3) % 7 == 0 { FIELD_STONE } else { COARSE_DIRT });
    // ---- the shop: open to the street, black with twenty generations of soot
    for y in 1..=6 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                let post = (a || b) && (a && b || a && (z - z0) % 4 == 0 || b && (x - x0) % 4 == 0);
                let open = z == z0 && y <= 4;
                k.put(x, y, z, if post { DARK_LOG } else if open { AIR } else if a || b { if y == 1 { FIELD_STONE } else if y == 6 { DARK_LOG } else if y == 4 && !(z == z0) { KUMIKO } else { BATTEN_TAR } } else { AIR });
            }
        }
    }
    k.roof((x0, z0, x1, z1), 6, Roof::Swept, roof, 2);
    // smoke goes out under a second roof on top of the first
    let (mx, mz) = ((x0 + x1) / 2, (z0 + z1) / 2);
    k.fill((mx - 2, 8, mz - 1), (mx + 2, 13, mz + 1), AIR);
    for y in 12..=15 {
        for z in mz - 2..=mz + 2 {
            for x in mx - 3..=mx + 3 {
                let (a, b) = ((x - mx).abs() == 3, (z - mz).abs() == 2);
                if a || b {
                    k.put(x, y, z, if a && b { DARK_LOG } else if y > 12 { st(BATTEN_TAR, shape::SLAB) } else { DARK_LOG });
                } else {
                    k.put(x, y, z, AIR);
                }
            }
        }
    }
    k.roof((mx - 3, mz - 2, mx + 3, mz + 2), 15, Roof::Swept, roof, 1);
    k.smoke(mx, 18, mz);
    // a rope along the front with paper on it: what is made here is not only iron
    k.garland(v(x0 as f32 + 1.0, 5.6, z0 as f32 - 0.5), v(x1 as f32, 5.6, z0 as f32 - 0.5), 0.8, ROPE_BALE, 2, st(PLASTER_WHITE, shape::THIN));
    // ---- the stream, a flume on legs, and the wheel in between
    let sx = 3;
    for z in 0..d {
        k.fill((sx - 2, -2, z), (sx + 2, 0, z), if z % 3 == 0 { MOSS_ROCK } else { STONE });
        k.fill((sx - 1, -1, z), (sx + 1, 0, z), WATER);
        if (z * 7) % 5 == 0 {
            k.put(sx - 2, 1, z, st(MOSS_ROCK, shape::SLAB));
        }
    }
    let wz = mz;
    for z in wz + 1..d {
        k.put(sx, 9, z, WATER);
        k.put(sx, 8, z, SPRUCE);
        for q in [-1, 1] {
            k.put(sx + q, 9, z, st(SPRUCE, shape::PANEL + if q < 0 { E } else { W } as u16));
            k.put(sx + q, 8, z, st(SPRUCE, shape::SLAB_TOP));
        }
        if (z - wz) % 4 == 2 {
            for q in [-1, 1] {
                k.fill((sx + q, 1, z), (sx + q, 7, z), st(DARK_LOG, shape::POST));
            }
        }
    }
    for y in 1..=8 {
        k.put(sx, y, wz + 5, WATER);
    }
    k.fill((sx, 8, wz + 1), (sx, 9, wz + 4), AIR);
    k.fill((sx - 1, 8, wz + 1), (sx + 1, 9, wz + 4), AIR);
    k.bucket_wheel(v(sx as f32 + 0.5, 4.4, wz as f32 + 0.5), 4, 3, 0, -0.07, DARK_OAK, st(SPRUCE, 0));
    for x in [sx - 2, sx + 2] {
        k.fill((x, 1, wz), (x, 4, wz), DARK_LOG);
    }
    // the axle goes through the wall; the pegs on it lift the hammer, and let it go
    for x in sx + 3..=x0 + 1 {
        k.put(x, 4, wz, st(DARK_LOG, shape::BEAM_X));
    }
    k.gear(v(x0 as f32 + 2.0, 4.4, wz as f32 + 0.5), 1, 0, -0.07, DARK_OAK, STEEL_DARK);
    let mut b: Vec<_> = (-4..=3i16).map(|z| ([0, 0, z], DARK_LOG)).collect();
    b.extend([([0, -1, -4], STEEL_DARK), ([0, 1, -4], STEEL_DARK), ([0, 0, -5], st(STEEL_DARK, 0))]);
    k.mover(v(x0 as f32 + 3.5, 3.2, wz as f32 + 1.5), Motion::Swing { axis: 3, far: 0.17, every: 1.9, late: 0.0 }, b);
    k.fill((x0 + 2, 1, wz + 1), (x0 + 2, 3, wz + 1), DARK_LOG);
    k.fill((x0 + 4, 1, wz + 1), (x0 + 4, 3, wz + 1), DARK_LOG);
    k.put(x0 + 3, 1, wz - 3, STEEL_DARK);
    // ---- fire, water, a floor he kneels on, and the ones that are finished
    k.fill((mx + 1, 1, z1 - 1), (mx + 4, 1, z1 - 1), RUSTIC_DARK);
    k.bench(ST_FORGE, mx + 2, 1, z1 - 1, N);
    k.bench(ST_ANVIL, mx + 2, 1, z1 - 4, S);
    k.bench(ST_ANVIL, mx + 4, 1, z1 - 5, W);
    k.bench(ST_WORKBENCH, x1 - 1, 1, z0 + 3, W);
    k.fill((mx - 1, 1, z1 - 1), (mx, 1, z1 - 1), st(SPRUCE, 0));
    k.put(mx - 1, 1, z1 - 1, WATER);
    k.put(mx - 2, 1, z1 - 1, SPRUCE);
    k.put(mx - 1, 1, z1 - 2, st(SPRUCE, shape::PANEL + S as u16));
    k.prop(p::WEAPON_RACK, x1 as f32 - 0.2, 1.0, z1 as f32 - 2.0, 3.0);
    k.prop(p::BRAZIER, mx as f32 + 4.6, 1.0, z0 as f32 + 2.6, 0.0);
    k.prop(p::LOG_PILE, x1 as f32 - 1.0, 1.0, z1 as f32 - 4.6, 3.0);
    k.prop(p::STOOL, x1 as f32 - 2.2, 1.0, z0 as f32 + 3.5, 1.0);
    for x in [x0 + 4, mx + 3] {
        k.put(x, 5, z0 + 2, st(PAPER_LANTERN, 1));
        k.put(x, 6, z0 + 2, st(DARK_LOG, shape::BEAM_Z));
    }
    // a shelf for the one that came back by itself
    k.fill((x1 - 1, 3, z0 + 6), (x1 - 1, 3, z0 + 8), st(LACQUER_BLACK, shape::SLAB));
    k.put(x1 - 1, 4, z0 + 7, st(PLASTER_WHITE, shape::THIN));
    k.place("smithy", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    k.floor((mx - 1, 0, mx + 1, z0 - 1), 0, |_, _| STONE_BRICK);
    stone_lamp(k, mx - 3, 1, 2);
    stone_lamp(k, mx + 3, 1, 2);
    k.tree(Tree::Maple, w - 3, 1, 2);
    k.entry(mx, 0);
    k.sign(mx, 6, z0 - 1, N);
    k.far([x0, 0, z0], [x1 + 1, 7, z1 + 1], 0.0, BATTEN_TAR, roof, true);
    k.far([x0 - 2, 7, z0 - 2], [x1 + 3, 14, z1 + 3], 0.8, roof, roof, false);
    k.far([mx - 4, 12, mz - 3], [mx + 5, 20, mz + 4], 0.6, roof, roof, false);
}

fn moon(k: &mut Work) {
    // each of them is built on some night of the month, and stays there
    k.sheet(26, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (my, r) = (9.6f32, 8.5f32);
    let (z0, z1) = (8, d - 4);
    let from = |x: i32, y: i32| (x as f32 - cx as f32).hypot(y as f32 - my);
    let black = if k.o.tier >= 3 { SIDING_BLACK } else { BATTEN_TAR };
    // young, half, nearly, full, full
    let phase = k.r.below(5);
    let shift = [4.6f32, 8.6, 13.0, 40.0, 40.0][phase] * if k.r.chance(0.5) { 1.0 } else { -1.0 };
    // ---- a drum on its edge
    k.hull((0, 1, z0), (w - 1, 19, z1), |x, y, z| (z0..=z1).contains(&z) && from(x, y) <= r, |x, y, _| if y > 11 { ROOF_BLACK } else if (x + y) % 9 == 0 { st(black, 0) } else { black });
    k.soften((0, 2, z0), (w - 1, 20, z1));
    for z in [z0 - 1, z1 + 1] {
        for y in 1..=19 {
            for x in 0..w {
                if from(x, y) <= r && from(x, y) > r - 1.5 {
                    k.put(x, y, z, black);
                }
            }
        }
    }
    // the face of it: paper, as much as is lit tonight
    for z in [z0, z1] {
        for y in 2..=18 {
            for x in 1..w - 1 {
                if from(x, y) <= r - 1.0 {
                    let dark = (x as f32 - cx as f32 - shift).hypot(y as f32 - my) <= r - 0.6;
                    let rib = (x - cx) % 4 == 0 && y % 4 == 1;
                    k.put(x, y, z, if dark { black } else if rib { KUMIKO } else { SHOJI });
                }
            }
        }
    }
    // ---- it stands in water; one goes to it over stones, and in at the foot of the dark side
    k.pool((2, 2, w - 3, 6), 0, 2, SLATE_ROCK);
    k.fill((cx - 5, 0, z0 - 1), (cx + 5, 0, z1 + 1), SLATE_ROCK);
    for z in 1..=6 {
        for x in cx - 1..=cx + 1 {
            k.fill((x, -2, z), (x, 0, z), if z % 2 == 0 { STONE_BRICK } else { MOSS_ROCK });
        }
    }
    let floor = 2;
    k.fill((cx - 4, 1, z0 + 1), (cx + 4, floor, z1 - 1), DARK_OAK);
    k.floor((cx - 5, z0 + 1, cx + 5, z1 - 1), floor, |x, _| if (x - cx).abs() < 5 { TATAMI } else { black });
    for x in cx - 1..=cx + 1 {
        k.put(x, 1, 6, st(STONE_BRICK, shape::STAIR + S as u16));
        k.put(x, 1, 7, STONE_BRICK);
        k.put(x, floor, 7, st(STONE_BRICK, shape::STAIR + S as u16));
        k.fill((x, floor, 6), (x, 5, 6), AIR);
        k.fill((x, 3, 7), (x, 5, 7), AIR);
        k.put(x, floor, z0, STONE_BRICK);
        k.fill((x, 3, z0), (x, 5, z0), black);
    }
    k.door(cx, 3, z0, N, DOOR_SHOJI);
    for x in [cx - 2, cx + 2] {
        k.put(x, 4, z0 - 2, st(PAPER_LANTERN, 1));
        k.put(x, 5, z0 - 2, st(black, shape::BEAM_Z));
    }
    // ---- below, tea. Above, behind the paper, only mats, and whatever light there is
    let up = 9;
    k.floor((1, z0 + 1, w - 2, z1 - 1), up, |x, _| if from(x, up) <= r - 1.0 { TATAMI } else if from(x, up) <= r { black } else { KEEP });
    k.flight((cx + 4, 3, z1 - 2), N, 7, 1, DARK_OAK, KEEP);
    for z in z1 - 8..=z1 - 2 {
        k.put(cx + 3, up + 1, z, st(DARK_OAK, shape::FENCE));
    }
    k.bench(ST_STOVE, cx - 4, 3, z1 - 1, N);
    k.bench(ST_COUNTER, cx - 2, 3, z1 - 2, N);
    k.supper(p::LOW_TABLE, cx as f32 - 2.4, 3.0, z0 as f32 + 3.4, true, p::CUSHION, &[p::TEAPOT, p::TEACUP]);
    k.supper(p::LOW_TABLE, cx as f32 + 1.8, 3.0, z0 as f32 + 4.6, false, p::CUSHION, &[p::TEACUP, p::PASTRY]);
    k.put(cx, 8, z0 + 4, st(PAPER_LANTERN, 1));
    k.place("tearoom", (cx - 4, z0 + 1, cx + 3, z1 - 1), 3);
    for (x, z) in [(cx - 6, z0 + 2), (cx - 2, z0 + 2), (cx + 2, z0 + 2), (cx + 6, z0 + 2), (cx, z1 - 1)] {
        k.put(x, up + 6, z, st(PAPER_LANTERN, 1));
        k.put(x, up + 7, z, st(black, shape::BEAM_X));
    }
    for x in [cx - 4, cx, cx + 4] {
        k.prop(p::CUSHION, x as f32 + 0.5, up as f32 + 1.0, z0 as f32 + 3.5, 0.0);
    }
    k.supper(p::LOW_TABLE, cx as f32 - 2.0, up as f32 + 1.0, z0 as f32 + 6.4, true, p::CUSHION, &[p::BOTTLE, p::TEACUP]);
    k.prop(p::BONSAI, cx as f32 - 6.0, up as f32 + 1.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::HARP, cx as f32 - 3.4, up as f32 + 1.0, z1 as f32 - 0.9, 0.0);
    k.bench(ST_STAGE, cx - 1, up + 1, z1 - 2, N);
    k.place("lounge", (cx - 6, z0 + 1, cx + 2, z1 - 1), up + 1);
    // ---- a rabbit goes by behind the paper, late
    let hare = vec![([0, 0, 0], BASALT), ([1, 0, 0], BASALT), ([2, 0, 0], st(BASALT, shape::SLAB)), ([2, 1, 0], st(BASALT, shape::SLAB)), ([2, 2, 0], st(BASALT, shape::THIN)), ([-1, 0, 0], st(BASALT, shape::SLAB))];
    k.mover(v(4.0, 13.2, z0 as f32 + 1.4), Motion::Slide { axis: 0, far: 11.0, every: 53.0, rest: 0.36, late: 0.0 }, hare);
    k.tree(Tree::Bamboo, 1, 1, d - 3);
    for (x, z) in [(1, 1), (w - 2, 1)] {
        stone_lamp(k, x, 1, z);
    }
    for (x, z) in [(4, 3), (6, 5), (w - 6, 4)] {
        k.put(x, 1, z, LILY);
    }
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 8, 1, z0 - 1], [cx + 9, 18, z1 + 2], 0.0, if phase > 0 { SHOJI } else { black }, ROOF_BLACK, false);
}

fn ice(k: &mut Work) {
    // cut in the first month, and sold in the seventh. The blocks at the bottom are not for sale
    k.sheet(30, 13);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 12);
    let (fx, fz) = (cx as f32, cz as f32);
    // ---- a hat of straw as big as a house, down to the ground
    let hat = |y: i32| outline(&[(0.0, 10.0), (2.0, 9.7), (8.0, 6.9), (13.0, 4.0), (16.0, 2.0), (18.0, 0.6)], y as f32);
    k.hull((0, 1, 0), (w - 1, 18, d - 1), |x, y, z| (x as f32 - fx).hypot(z as f32 - fz) <= hat(y), |_, y, _| if y % 4 == 3 { ROPE_BALE } else { THATCH });
    k.hull((0, 1, 0), (w - 1, 16, d - 1), |x, y, z| (x as f32 - fx).hypot(z as f32 - fz) <= hat(y) - 1.0, |_, _, _| THATCH);
    k.soften((0, 2, 0), (w - 1, 19, d - 1));
    k.fill((cx, 17, cz), (cx, 20, cz), st(DARK_LOG, shape::POST));
    for q in [-1, 1] {
        k.put(cx + q, 18, cz, st(ROPE_BALE, shape::BEAM_X));
        k.put(cx, 18, cz + q, st(ROPE_BALE, shape::BEAM_Z));
        // two poles crossed over it, and the rope that keeps it on in a wind
        k.strut((cx + q * 3, 20, cz - 1), (cx + q, 17, cz), DARK_LOG);
    }
    // ---- a hole under it, lined with stone, and the winter packed into the hole
    let deep = 11;
    k.drum(fx, fz, 7.0, -deep, -1, FIELD_STONE);
    k.disc(fx, fz, 7.0, -deep, SNOW);
    k.disc(fx, fz, 7.0, -deep - 1, FIELD_STONE);
    k.disc(fx, fz, 6.0, 0, AIR);
    k.ring(fx, fz, 6.0, 9.4, 0, HERRING_STONE);
    for z in cz - 1..=cz + 4 {
        for x in cx - 4..=cx + 4 {
            if (x as f32 - fx).hypot(z as f32 - fz) <= 4.2 {
                // stacked up at the back; a floor to stand on at the front of it
                for y in -deep + 1..=-5 + (z - cz) / 2 {
                    k.put(x, y, z, if (x + y * 2 + z).rem_euclid(5) == 0 { PACKED_ICE } else { ICE });
                }
            }
        }
    }
    // three of them, standing up in it, looking at the stair
    for (x, tall) in [(cx - 2, 3), (cx, 3), (cx + 2, 2)] {
        let y = -deep + 1;
        k.fill((x, y, cz), (x, y + tall - 1, cz), st(LACQUER_BLACK, shape::POST));
        k.put(x, y + tall, cz, st(DRIPSTONE, shape::POST));
        k.fill((x - 1, y, cz - 1), (x + 1, y + 4, cz - 1), ICE);
    }
    // ---- down: round the wall, half a step at a time
    k.helix((fx, fz), (4.2, 6.0), (-deep, 0), 9.0, 0.62, SPRUCE, KEEP);
    k.hem((cx - 8, cz - 8, cx + 8, cz + 8), 0, BATTEN_DARK);
    // ---- a hoist over it, with a block on the hook
    k.fill((cx - 7, 8, cz), (cx + 7, 8, cz), DARK_LOG);
    k.fill((cx, 8, cz - 4), (cx, 8, cz), DARK_LOG);
    let mut b: Vec<_> = (0..=8i16).map(|y| ([0, y, 0], CHAIN)).collect();
    b.extend([([0, -1, 0], ICE), ([1, -1, 0], ICE), ([0, -2, 0], ICE), ([1, -2, 0], ICE)]);
    k.mover(v(fx + 0.5, -1.0, fz - 2.5), Motion::Slide { axis: 4, far: 5.0, every: 46.0, rest: 0.2, late: 0.0 }, b);
    // ---- the door, low, so that the cold does not see it
    for z in 0..=cz - 8 {
        for x in cx - 1..=cx + 1 {
            for y in 1..=3 {
                if z > 0 {
                    k.put(x, y, z, if x == cx && y < 3 { AIR } else if z == 1 { DARK_LOG } else { THATCH });
                }
            }
            k.put(x, 0, z, COBBLE);
        }
    }
    k.fill((cx - 2, 4, 1), (cx + 2, 4, 3), st(THATCH, shape::SLAB));
    k.fill((cx - 1, 1, cz - 8), (cx + 1, 3, cz - 7), AIR);
    k.door(cx, 1, 1, N, DOOR_PLANK);
    k.put(cx + 2, 3, 0, st(PAPER_LANTERN, 1));
    k.put(cx + 2, 4, 0, st(DARK_LOG, shape::BEAM_Z));
    for (x, z) in [(cx - 5, cz - 5), (cx + 5, cz + 5), (cx + 5, cz - 5), (cx - 5, cz + 5)] {
        k.soft(x, 5, z, st(PAPER_LANTERN, 1));
    }
    for (x, y, z) in [(cx + 5, -3, cz + 3), (cx - 5, -7, cz - 3), (cx + 1, -7, cz - 4)] {
        k.soft(x, y, z, st(PAPER_LANTERN, 1));
    }
    k.bench(ST_REGISTER, cx - 7, 1, cz + 2, E);
    k.prop(p::CRATE_S, fx - 6.4, 1.0, fz + 4.0, 0.2);
    k.prop(p::HOOK, fx + 7.6, 3.4, fz + 1.0, 1.0);
    k.prop(p::SACK, fx + 7.8, 1.0, fz + 2.8, 0.0);
    k.prop(p::BENCH, fx + 7.6, 1.0, fz - 1.6, 3.0);
    k.prop(p::BARROW, fx - 6.4, 1.0, 1.8, 0.8);
    k.place("coldroom", (cx - 3, cz - 5, cx + 3, cz - 2), -deep + 1);
    k.place("store", (cx - 8, cz - 4, cx - 6, cz + 4), 1);
    k.entry(cx, 0);
    k.far([cx - 10, 0, cz - 10], [cx + 11, 18, cz + 11], 0.95, THATCH, THATCH, false);
}

/// A doll of wood, taller than those who bring them would like: body, face, hair. Where its feet are.
fn doll(k: &mut Work, x: i32, y: i32, z: i32) {
    let robe = k.pick(&[CARPET_RED, GLAZED_LAPIS, DAMASK_GOLD, GLAZED_GREEN, PLASTER_PINK, CARPET_BLUE, GLAZED_OXBLOOD]);
    k.put(x, y, z, st(robe, shape::POST));
    k.put(x, y + 1, z, st(PLASTER_WHITE, shape::POST));
    k.put(x, y + 2, z, st(LACQUER_BLACK, shape::SLAB));
}

fn dolls(k: &mut Work) {
    // nobody throws a doll away. One brings it here, and does not look back from the gate. Their hair is cut in spring
    k.sheet(34, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let steps = 6;
    let zf = 6;
    let red = if k.o.tier >= 1 { RED_LACQUER } else { DARK_OAK };
    // ---- the stand: like the one in every house on the third day of the third month, but this one is a hill
    for i in 0..steps {
        let (e, z0) = (1 + i, zf + i * 2);
        for z in z0..d - 1 - i / 2 {
            for x in e..w - e {
                k.put(x, i + 1, z, if (x - cx).abs() <= 1 { STONE_BRICK } else if z < z0 + 2 { CARPET_RED } else if x == e || x == w - e - 1 { GILT } else { DARK_OAK });
            }
        }
        for x in cx - 1..=cx + 1 {
            k.put(x, i + 1, z0, st(STONE_BRICK, shape::STAIR + S as u16));
        }
        // the front row on each step, and a few down the sides of it
        for x in e..w - e {
            if (x - cx).abs() > 2 && (x + i) % 2 == 0 {
                if k.r.chance(0.92) {
                    doll(k, x, i + 2, z0 + 1);
                }
            }
        }
    }
    for i in 0..steps - 1 {
        for z in (zf + i * 2 + 5..d - 3 - i / 2).step_by(3) {
            for x in [1 + i, w - 2 - i] {
                if k.r.chance(0.6) {
                    doll(k, x, i + 2, z);
                }
            }
        }
    }
    // hair, black, all the way down from the top. It was not there last year
    for i in 0..9 {
        let x = [3, 5, 6, 8, 9, w - 4, w - 6, w - 8, w - 9][i];
        let from = steps - k.r.int(0, 2);
        for s in (1..=from).rev() {
            let z = zf + (s - 1) * 2;
            if x >= s && x < w - s {
                k.put(x, s + 1, z, st(LACQUER_BLACK, shape::CARPET));
                k.put(x, s, z - 1, st(LACQUER_BLACK, shape::PLATE + S as u16));
                k.soft(x, s, z - 2, st(LACQUER_BLACK, shape::CARPET));
            }
        }
    }
    // ---- the hall on top of it
    let y = steps;
    let (x0, x1, z0, z1) = (cx - 6, cx + 6, zf + steps * 2 + 1, d - 5);
    k.floor((x0, z0, x1, z1), y, |x, z| if x == x0 || x == x1 || z == z0 || z == z1 { DARK_OAK } else { TATAMI });
    for yy in y + 1..=y + 6 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                let post = a && (z - z0) % 4 == 0 || b && (x - cx).abs() % 4 == 2 || a && b;
                let door = z == z0 && (x - cx).abs() <= 1;
                k.put(x, yy, z, if post { red } else if door { if yy > y + 3 { red } else { AIR } } else if a || b { if yy == y + 1 || yy == y + 6 { DARK_OAK } else if z == z0 { KUMIKO } else { PLASTER_WHITE } } else { AIR });
            }
        }
    }
    let roof = k.pick(&[ROOF_BLACK, ROOF_TEAL, ROOF_ASH]);
    k.floor((x0, z0, x1, z1), y + 7, |_, _| DARK_OAK);
    k.roof((x0, z0, x1, z1), y + 7, Roof::Swept, roof, 3);
    // ---- shelves of them inside, up to the ceiling, and all of them turned toward the door
    for z in z0 + 2..z1 {
        for x in [x0 + 1, x1 - 1] {
            for h in [1, 3, 5] {
                k.put(x, y + h, z, st(DARK_OAK, shape::SLAB));
                let robe = k.pick(&[CARPET_RED, GLAZED_LAPIS, DAMASK_GOLD, PLASTER_PINK, GLAZED_GREEN]);
                if h < 5 {
                    k.put(x, y + h + 1, z, st(if (z + h) % 3 == 0 { PLASTER_WHITE } else { robe }, shape::POST));
                }
            }
        }
    }
    k.bench(ST_ALTAR, cx, y + 1, z1 - 4, N);
    for q in [-1, 1] {
        k.prop(p::CANDLES, (cx + q) as f32 + 0.5, y as f32 + 1.0, z1 as f32 - 3.4, 0.0);
        k.prop(p::CUSHION, (cx + q) as f32 + 0.5, y as f32 + 1.0, z0 as f32 + 2.5, 2.0);
        k.prop(p::CUSHION, (cx + q * 2) as f32 + 0.5, y as f32 + 1.0, z0 as f32 + 4.0, 2.0);
        k.prop(p::BRAZIER, (cx + q * 3) as f32 + 0.5, y as f32 + 1.0, z1 as f32 - 4.5, 0.0);
        k.put(cx + q * 3, y + 5, z0 + 2, st(PAPER_LANTERN, 1));
        k.put(cx + q * 3, y + 6, z0 + 2, st(DARK_LOG, shape::BEAM_X));
        k.put(cx + q * 3, y + 4, z0 - 1, st(PAPER_LANTERN, 1));
        k.put(cx + q * 3, y + 5, z0 - 1, st(DARK_LOG, shape::BEAM_Z));
    }
    // the first one. She sits behind the altar, and one is asked to keep still while she is looking
    k.fill((cx - 2, y + 1, z1 - 2), (cx + 2, y + 1, z1 - 1), CARPET_RED);
    k.fill((cx - 1, y + 2, z1 - 2), (cx + 1, y + 2, z1 - 1), GLAZED_OXBLOOD);
    k.fill((cx - 1, y + 3, z1 - 1), (cx + 1, y + 3, z1 - 1), DAMASK_GOLD);
    let mut b = vec![];
    for a in -1..=1i16 {
        for c in -1..=1i16 {
            for h in 0..=2i16 {
                let hair = c == 1 || h == 2 || a.abs() == 1 && c == 0;
                b.push(([a, h, c], if hair { LACQUER_BLACK } else if h == 1 && a.abs() == 1 { st(LACQUER_BLACK, 0) } else { PLASTER_WHITE }));
            }
        }
    }
    b.push(([0, 0, -1], st(CARPET_RED, 0)));
    k.mover(v(cx as f32 + 0.5, y as f32 + 4.0, z1 as f32 - 1.0), Motion::Swing { axis: 1, far: 0.75, every: 23.0, late: 0.0 }, b);
    k.focus(cx, y + 1, z1 - 5, N);
    k.place("temple", (x0 + 2, z0 + 1, x1 - 2, z1 - 3), y + 1);
    // ---- under the stand: where they are kept when there is no more room, and where the shears are
    k.fill((cx - 5, 1, d - 10), (cx + 5, y - 1, d - 4), AIR);
    k.floor((cx - 5, d - 10, cx + 5, d - 4), 0, |_, _| COBBLE);
    k.fill((cx, 1, d - 4), (cx, 3, d - 1), AIR);
    k.fill((cx - 1, 1, d - 3), (cx - 1, 3, d - 2), DARK_OAK);
    k.fill((cx + 1, 1, d - 3), (cx + 1, 3, d - 2), DARK_OAK);
    k.door(cx, 1, d - 3, S, DOOR_PLANK);
    k.put(cx, 3, d - 3, DARK_OAK);
    for (i, x) in [cx - 4, cx - 2, cx + 2, cx + 4].into_iter().enumerate() {
        for z in [d - 9, d - 7] {
            k.put(x, 1, z, if i % 2 == 0 { CRATE } else { st(CRATE, shape::SLAB) });
            if i % 2 == 0 {
                doll(k, x, 2, z);
            }
        }
    }
    k.fill((cx - 5, 1, d - 5), (cx - 4, 2, d - 5), st(LACQUER_BLACK, 0));
    k.bench(ST_SEWING, cx + 4, 1, d - 5, W);
    k.put(cx, y - 1, d - 7, st(PAPER_LANTERN, 1));
    k.place("store", (cx - 5, d - 10, cx + 5, d - 4), 1);
    // ---- the gate one does not look back from: two posts and a rope
    for z in 0..zf {
        for x in cx - 2..=cx + 2 {
            k.put(x, 0, z, if (x - cx).abs() == 2 { GRAVEL } else { STONE_BRICK });
        }
    }
    for q in [-1, 1] {
        k.fill((cx + q * 3, 1, 1), (cx + q * 3, 6, 1), red);
        k.put(cx + q * 3, 7, 1, st(roof, shape::SLAB));
        stone_lamp(k, cx + q * 6, 1, 2);
        k.prop(p::BRAZIER, (cx + q * 4) as f32 + 0.5, 1.0, 3.5, 0.0);
    }
    for x in cx - 3..=cx + 3 {
        k.put(x, 6, 1, st(ROPE_BALE, shape::BEAM_X));
        if x % 2 == 0 {
            k.put(x, 5, 1, st(PLASTER_WHITE, shape::THIN));
        }
    }
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([1, 0, zf], [w - 1, 3, d - 1], 0.0, CARPET_RED, CARPET_RED, false);
    k.far([4, 3, zf + 6], [w - 4, y + 1, d - 2], 0.0, CARPET_RED, DARK_OAK, false);
    k.far([x0, y, z0], [x1 + 1, y + 8, z1 + 1], 0.0, red, roof, true);
    k.far([x0 - 3, y + 8, z0 - 3], [x1 + 4, y + 17, z1 + 4], 0.9, roof, roof, false);
}

fn lantern_pier(k: &mut Work) {
    // on the last night of the feast each of the dead is given a light, and the tide takes them home. Every year one
    // or two come back
    k.sheet(26, 8);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let deck = if k.o.tier >= 2 { DARK_OAK } else { SPRUCE };
    let red = if k.o.tier >= 1 { RED_LACQUER } else { SPRUCE };
    // ---- the bank
    k.floor((1, 0, w - 2, 5), 0, |x, z| if (x + z * 2) % 7 == 0 { MOSS_ROCK } else { STONE_BRICK });
    k.fill((1, -7, 5), (w - 2, -1, 5), FIELD_STONE);
    torii(k, (cx, 1, 2), false, 4, 6, red, ROOF_BLACK);
    // ---- the pier: long, narrow, a lamp on every other post
    let end = d - 13;
    for z in 6..=end {
        for x in cx - 1..=cx + 1 {
            k.put(x, 0, z, deck);
        }
        k.put(cx - 2, 0, z, st(deck, shape::SLAB_TOP));
        k.put(cx + 2, 0, z, st(deck, shape::SLAB_TOP));
        if z % 4 == 0 {
            for q in [-1, 1] {
                k.fill((cx + q * 2, -8, z), (cx + q * 2, 2, z), st(red, 0));
                k.put(cx + q * 2, 3, z, st(GILT, shape::SLAB));
                if (z / 4) % 2 == 0 {
                    k.put(cx + q * 2, 3, z, PAPER_LANTERN);
                }
            }
            for x in cx - 1..=cx + 1 {
                k.put(x, -1, z, st(DARK_LOG, shape::BEAM_X));
            }
        } else {
            for q in [-1, 1] {
                k.put(cx + q * 2, 1, z, st(red, shape::FENCE));
            }
        }
    }
    // ---- at the end of it a round place with a roof, and the water on every side
    let pz = d - 8;
    let (fx, fz) = (cx as f32, pz as f32);
    let e = |x: i32, z: i32| super::kit::oct(x as f32 - fx, z as f32 - fz);
    for z in pz - 7..=(pz + 7).min(d - 1) {
        for x in 0..w {
            let q = e(x, z);
            if q <= 6.4 {
                k.put(x, 0, z, if q > 5.4 { DARK_LOG } else { deck });
                if q > 5.4 && !((x - cx).abs() <= 1 && z < pz) {
                    k.put(x, 1, z, st(red, shape::FENCE));
                }
            }
        }
    }
    for (a, b) in [(-2, -6), (2, -6), (6, -2), (6, 2), (2, 6), (-2, 6), (-6, 2), (-6, -2)] {
        k.fill((cx + a, -8, pz + b), (cx + a, 6, pz + b), red);
        k.put(cx + a * 5 / 6, 5, pz + b * 5 / 6, st(PAPER_LANTERN, 1));
        k.put(cx + a * 5 / 6, 6, pz + b * 5 / 6, st(red, shape::BEAM_X));
    }
    let roof = k.pick(&[ROOF_TEAL, ROOF_BLACK, ROOF_PATINA]);
    for y in 7..=17 {
        // it sweeps up to a point, and out at the edge
        let r = outline(&[(7.0, 8.4), (8.0, 6.9), (10.0, 4.8), (13.0, 2.6), (17.0, 0.6)], y as f32);
        for z in pz - 9..=pz + 9 {
            for x in 0..w {
                if (0..d).contains(&z) && e(x, z) <= r {
                    k.put(x, y, z, roof);
                }
            }
        }
    }
    k.hull((cx - 5, 7, pz - 5), (cx + 5, 9, pz + 5), |x, y, z| y < 10 && e(x, z) <= 6.2 - (y - 7) as f32, |_, _, _| roof);
    k.soften((0, 7, pz - 9), (w - 1, 18, (pz + 9).min(d - 1)));
    k.fill((cx, 18, pz), (cx, 20, pz), st(GILT, shape::POST));
    k.bench(ST_ALTAR, cx, 1, pz + 3, N);
    for q in [-1, 1] {
        k.prop(p::CANDLES, (cx + q) as f32 + 0.5, 1.0, pz as f32 + 3.5, 0.0);
        k.prop(p::BENCH, (cx + q * 4) as f32 + 0.5, 1.0, pz as f32 + 0.5, if q < 0 { 1.0 } else { 3.0 });
        k.prop(p::CUSHION, (cx + q) as f32 + 0.5, 1.0, pz as f32 + 0.6, 2.0);
    }
    k.mover(v(fx + 0.5, 6.8, fz + 0.5), Motion::Swing { axis: 0, far: 0.1, every: 6.0, late: 0.0 }, bell(1, BRASS, Some(ROPE_BALE)));
    k.focus(cx, 1, pz + 2, N);
    k.place("shrine", (cx - 4, pz - 4, cx + 4, pz + 4), 1);
    // ---- a gate out in the water, for whoever comes from the other side
    let gx = if k.r.chance(0.5) { 2 } else { w - 3 };
    for q in [-3, 3] {
        k.fill((gx, -8, 20 + q), (gx, 6, 20 + q), red);
        k.put(gx, 0, 20 + q, STONE_BRICK);
    }
    for a in -5..=5i32 {
        k.put(gx, 7, 20 + a, red);
        k.put(gx, 8, 20 + a, st(ROOF_BLACK, if a.abs() == 5 { shape::CUBE } else { shape::SLAB }));
        if a.abs() < 4 {
            k.put(gx, 5, 20 + a, st(red, shape::BEAM_Z));
        }
    }
    k.put(gx, 6, 20, GILT);
    // ---- the lights. They go out with the water; and see how many are coming the other way
    for i in 0..9 {
        let far = 9.0 + k.r.f32() * 9.0;
        let x = if i % 2 == 0 { 1.5 + k.r.f32() * 3.0 } else { w as f32 - 1.5 - k.r.f32() * 3.0 };
        let z = 7.5 + k.r.f32() * 8.0;
        let (every, late) = (k.r.range(60.0, 110.0), k.r.f32());
        k.mover(v(x, -0.1, z), Motion::Slide { axis: 2, far, every, rest: 0.05, late }, vec![([0, 0, 0], st(BIRCH, shape::SLAB_TOP)), ([0, 1, 0], st(LAMP_WARM, shape::POST))]);
    }
    k.prop(p::BOAT, cx as f32 + 4.4, -0.4, 10.0, 0.0);
    k.bench(ST_STALL, cx - 5, 1, 4, S);
    k.prop(p::BASKET, cx as f32 - 3.4, 1.0, 4.4, 0.0);
    stone_lamp(k, cx + 6, 1, 4);
    stone_lamp(k, cx - 7, 1, 1);
    k.entry(cx, 0);
    k.far([cx - 6, 0, pz - 6], [cx + 7, 7, pz + 6], 0.0, red, roof, false);
    k.far([cx - 8, 7, pz - 8], [cx + 9, 18, pz + 8], 0.95, roof, roof, false);
    k.far([cx - 2, -1, 6], [cx + 3, 1, end], 0.0, deck, deck, false);
}

fn crane_house(k: &mut Work) {
    // the best cloth in the country, on one condition: that nobody opens the door of the back room while she is weaving
    k.sheet(32, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (z0, z1) = (7, d - 4);
    let white = PLASTER_WHITE;
    let (fx, mz) = (cx as f32 + 0.5, (z0 + z1) as f32 * 0.5 + 0.5);
    // ---- she has settled over the house, and it is warm in there
    let body = |x: i32, y: i32, z: i32| y >= 6 && ((x - cx) as f32 / 9.3).abs().powf(3.0) + ((z as f32 + 0.5 - mz) / 9.0).abs().powf(3.0) + ((y as f32 - 5.6) / 5.0).max(0.0).powf(2.0) <= 1.0;
    k.hull((0, 6, 2), (w - 1, 12, d - 1), body, |x, y, z| if (z + (x - cx).abs() / 2 + y).rem_euclid(4) == 0 { ASHLAR_GREY } else { white });
    k.soften((0, 6, 2), (w - 1, 13, d - 1));
    // ---- the house under them
    for z in z0..=z1 {
        for x in cx - 8..=cx + 8 {
            let a = (x - cx).abs();
            let edge = a == 8 || z == z0 || z == z1;
            let roof = (1..30).find(|y| k.c.is_solid(x, *y, z)).unwrap_or(6);
            for y in 1..roof {
                let post = edge && (a == 8 && (z - z0) % 4 == 0 || a != 8 && a % 4 == 0 || a == 8 && (z == z0 || z == z1));
                k.put(x, y, z, if post { DARK_LOG } else if edge { if y == 1 { FIELD_STONE } else if z == z0 && y <= 4 { SHOJI } else if y == 5 { DARK_LOG } else if y > 5 && (x + z) % 2 == 0 { KUMIKO } else { white } } else { AIR });
            }
            k.put(x, 0, z, if edge { DARK_LOG } else { TATAMI });
        }
    }
    for z in z0 - 1..=z1 + 1 {
        for x in cx - 9..=cx + 9 {
            // (where she does not reach, there is a course of tiles)
            if (6..14).all(|y| k.free(x, y, z)) {
                k.put(x, 6, z, st(ROOF_ASH, shape::SLAB));
            }
        }
    }
    // ---- wings, half open, the way they are when one of them is about to dance. Every feather by itself at the end
    for q in [-1.0f32, 1.0] {
        for i in 0..9 {
            let f = i as f32;
            let root = v(fx + q * 6.4, 9.6 - f * 0.12, z0 as f32 + 3.0 + f * 1.1);
            let tip = v(fx + q * (11.4 - f * 0.45), 23.0 - f * 1.25, z0 as f32 + 0.5 + f * 1.75);
            let elbow = root.lerp(tip, 0.45) + v(q * 2.0, 0.6, 0.0);
            let black = 0.52 + f * 0.015;
            let at = |t: f32| root * ((1.0 - t) * (1.0 - t)) + elbow * (2.0 * t * (1.0 - t)) + tip * (t * t);
            for j in 0..26 {
                let t = j as f32 / 25.0;
                let p = at(t);
                let r = 0.85 - (t - 0.6).max(0.0) * 0.7;
                k.ball(p, v(0.62, r.max(0.55), r.max(0.6)), if t > black { SIDING_BLACK } else { white });
            }
        }
    }
    // ---- the neck, thin as it is, and the head turned to see who is at the door
    let side = if k.r.chance(0.5) { 1.0f32 } else { -1.0 };
    let zf = z0 as f32;
    k.curve(&[(v(fx, 9.0, zf + 1.5), 2.2), (v(fx, 11.0, zf - 1.4), 1.5), (v(fx, 14.4, zf - 3.4), 0.95), (v(fx, 18.4, zf - 3.2), 0.75), (v(fx, 22.2, zf - 2.2), 0.75)], white);
    k.curve(&[(v(fx, 13.4, zf - 4.2), 0.62), (v(fx, 16.6, zf - 4.2), 0.62), (v(fx, 20.4, zf - 3.6), 0.6)], SIDING_BLACK);
    k.ball(v(fx + side * 0.3, 23.2, zf - 2.4), v(1.5, 1.1, 1.05), white);
    k.curve(&[(v(fx + side * 1.6, 23.0, zf - 2.4), 0.6), (v(fx + side * 4.0, 22.5, zf - 2.4), 0.5), (v(fx + side * 6.6, 21.6, zf - 2.4), 0.45)], DRIPSTONE);
    let (hx, hz) = (cx, z0 - 3);
    let top = (20..28).rev().find(|y| k.c.is_solid(hx, *y, hz)).unwrap_or(24);
    k.put(hx, top + 1, hz, st(GLAZED_OXBLOOD, shape::CARPET));
    k.put(hx + side as i32, top + 1, hz, st(GLAZED_OXBLOOD, shape::CARPET));
    k.put(hx + side as i32, top, hz, GLAZED_OXBLOOD);
    k.put(hx + side as i32, top - 1, hz - 1, st(BASALT, shape::PANEL + S as u16));
    // ---- behind, black plumes that hang over the back of the house
    for i in -4..=4i32 {
        let x = fx + i as f32 * 1.15;
        let long = 3.4 - (i as f32).abs() * 0.4;
        k.curve(&[(v(x * 0.9 + fx * 0.1, 9.4, z1 as f32 - 1.6), 0.8), (v(x, 9.0, z1 as f32 + 1.4), 0.75), (v(x + i as f32 * 0.12, 8.2 - long, z1 as f32 + 2.6), 0.5)], SIDING_BLACK);
    }
    // ---- the shop: bolts of it, a till, a glass, somewhere to be measured
    k.fill((cx - 1, 1, z0), (cx + 1, 4, z0), DARK_LOG);
    k.door(cx, 1, z0, N, DOOR_SHOJI);
    for q in [-1, 1] {
        k.put(cx + q * 3, 4, z0 - 1, st(PAPER_LANTERN, 1));
        k.put(cx + q * 3, 5, z0 - 1, st(DARK_LOG, shape::BEAM_Z));
        let hue = k.pick(&[AWNING_INDIGO, CARPET_RED, GLAZED_LAPIS]);
        k.put(cx + q, 3, z0 - 1, st(hue, shape::PLATE + S as u16));
    }
    let mid = z0 + 7;
    k.level((cx - 7, z0 + 1, cx + 7, z1 - 1), 6, white);
    for x in cx - 7..=cx + 7 {
        for y in 1..=6 {
            if k.c.get(x, y, mid) == AIR {
                k.put(x, y, mid, if y > 4 { white } else if x % 3 == 0 { DARK_LOG } else { SCREEN_CRANE });
            }
        }
    }
    k.door(cx + 5, 1, mid, N, DOOR_SHOJI);
    k.put(cx + 5, 3, mid, DARK_LOG);
    k.room("tailor", (cx - 7, z0 + 1, cx + 7, mid - 1), 1, 6);
    // ---- and the room behind. A loom, a lamp, a mirror turned to the wall, and white feathers on the floor
    k.bench(ST_LOOM, cx - 2, 1, z1 - 2, N);
    k.bench(ST_LOOM, cx + 2, 1, z1 - 2, N);
    k.prop(p::MIRROR, cx as f32 - 7.2, 1.6, mid as f32 + 3.5, 3.0);
    k.prop(p::COT, cx as f32 - 5.4, 1.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::WOOL_BALE, cx as f32 + 6.4, 1.0, z1 as f32 - 1.0, 0.0);
    k.prop(p::WOOL_BALE, cx as f32 + 6.4, 1.0, z1 as f32 - 2.2, 0.0);
    k.put(cx, 5, z1 - 3, st(PAPER_LANTERN, 1));
    for (x, z) in [(cx - 1, mid + 2), (cx + 3, mid + 1), (cx - 4, mid + 3), (cx, z1 - 1), (cx + 5, z1 - 3)] {
        k.put(x, 1, z, st(PLASTER_WHITE, shape::CARPET));
    }
    k.place("weaving", (cx - 7, mid + 1, cx + 7, z1 - 1), 1);
    // what she has done so far, hung up to dry, if one looks at the back
    for i in 0..3 {
        let x = 2.5 + i as f32 * 1.2;
        let m = k.pick(&[SCREEN_CRANE, DAMASK_RED, GLAZED_LAPIS, DAMASK_GOLD]);
        let cloth = (0..4i16).map(|y| ([0, -y, 0], st(m, shape::PLATE + E as u16))).collect();
        let late = k.r.f32();
        k.mover(v(x, 5.0, 3.5), Motion::Swing { axis: 2, far: 0.12, every: 3.7, late }, cloth);
    }
    k.fill((1, 1, 3), (1, 5, 3), st(BAMBOO, shape::POST));
    k.fill((6, 1, 3), (6, 5, 3), st(BAMBOO, shape::POST));
    k.fill((1, 6, 3), (6, 6, 3), st(BAMBOO, shape::BEAM_X));
    k.floor((cx - 1, 0, cx + 1, z0 - 1), 0, |_, _| STONE_BRICK);
    stone_lamp(k, w - 4, 1, 3);
    k.entry(cx, 0);
    k.sign(cx, 5, z0 - 1, N);
    k.far([cx - 8, 0, z0], [cx + 9, 8, z1 + 1], 0.0, white, white, true);
    k.far([1, 10, z0], [5, 21, z1 - 4], 0.5, white, SIDING_BLACK, false);
    k.far([w - 5, 10, z0], [w - 1, 21, z1 - 4], 0.5, white, SIDING_BLACK, false);
    k.far([cx - 1, 7, z0 - 5], [cx + 2, 23, z0 - 1], 0.0, white, CARPET_RED, false);
}

fn shadows(k: &mut Work) {
    // the front of it is a fan, eleven paces to a rib. All day it is only paper. After dark they come on
    k.sheet(34, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (fz, r) = (6, 11.6f32);
    let hub = 5.0f32;
    let gild = if k.o.tier >= 3 { GILT } else { RED_LACQUER };
    // ---- the house behind it
    k.family(if k.o.tier < 3 { 0 } else { 3 });
    let roof = k.pick(&[ROOF_BLACK, ROOF_ASH]);
    k.s.roof = roof;
    let (x0, x1, z0, z1) = (cx - 10, cx + 10, fz + 4, d - 4);
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 1, Roof::Low)], vec![0, 9], Front::Blank, "", "", |s| { s.lined = false; s.back_door = false; s.sealed = true });
    // ---- the fan: ribs from one point, paper between, a rim, and a dark room behind it with a lamp
    for y in 1..=(hub + r) as i32 + 1 {
        for x in 0..w {
            let (a, b) = ((x - cx) as f32, y as f32 - hub);
            let q = a.hypot(b);
            let inside = q <= r && b >= -0.6;
            if inside {
                let s = if q > r - 1.0 { gild } else if q < 2.6 { LACQUER_BLACK } else if q > r - 2.2 { SCREEN_CRANE } else { SHOJI };
                k.put(x, y, fz, s);
                // (the room behind the paper, as black as it can be made)
                for z in fz + 1..=fz + 3 {
                    let back = z == fz + 3 || q > r - 1.2;
                    k.put(x, y, z, if back { SIDING_BLACK } else { AIR });
                }
            } else if b < -0.6 && a.abs() <= 10.0 {
                k.put(x, y, fz, if (x - cx) % 5 == 0 { DARK_LOG } else if y == 4 { DARK_LOG } else { BATTEN_TAR });
                for z in fz + 1..=fz + 3 {
                    k.put(x, y, z, if a.abs() == 10.0 { BATTEN_TAR } else { AIR });
                }
            }
        }
    }
    for i in 1..8 {
        let a = i as f32 / 8.0 * std::f32::consts::PI;
        let at = |q: f32| (cx + (a.cos() * q).round() as i32, (hub + a.sin() * q).round() as i32, fz);
        k.strut(at(2.4), at(r - 1.4), DARK_LOG);
    }
    for x in cx - 10..=cx + 10 {
        for z in fz + 1..=fz + 3 {
            k.put(x, 4, z, DARK_OAK);
            k.put(x, 0, z, STONE_BRICK);
        }
    }
    for x in [cx - 8, cx - 4, cx, cx + 4, cx + 8] {
        k.put(x, 5, fz + 2, st(LANTERN, 0));
    }
    // ---- who is on tonight: a man, a horse, a crane, and something with too many arms that nobody has carved
    let ink = BASALT;
    let man = vec![([0, 0, 0], st(ink, shape::THIN)), ([1, 0, 0], st(ink, shape::THIN)), ([0, 1, 0], ink), ([0, 2, 0], ink), ([0, 3, 0], st(ink, shape::POST)), ([1, 2, 0], st(ink, shape::BEAM_X)), ([2, 3, 0], st(ink, shape::THIN)), ([0, 4, 0], st(ink, shape::SLAB))];
    let horse = vec![([-2, 0, 0], st(ink, shape::THIN)), ([1, 0, 0], st(ink, shape::THIN)), ([-2, 1, 0], ink), ([-1, 1, 0], ink), ([0, 1, 0], ink), ([1, 1, 0], ink), ([2, 2, 0], ink), ([2, 3, 0], st(ink, shape::POST)), ([3, 3, 0], st(ink, shape::SLAB_TOP)), ([-3, 1, 0], st(ink, shape::SLAB))];
    let mut odd = vec![([0, 0, 0], st(ink, shape::POST)), ([0, 1, 0], ink), ([0, 2, 0], ink), ([0, 3, 0], ink), ([0, 4, 0], st(ink, shape::POST)), ([0, 5, 0], ink)];
    for (a, y) in [(1i16, 1i16), (2, 0), (1, 3), (2, 4), (3, 5), (-1, 1), (-2, 2), (-1, 3), (-2, 4), (-3, 4), (3, 1), (-3, 0)] {
        odd.push(([a, y, 0], st(ink, shape::THIN)));
    }
    for (b, y, far, every, rest, late) in [(man, 6.0, 8.0, 31.0, 0.1, 0.0), (horse, 6.0, 9.0, 23.0, 0.12, 0.4), (odd, 9.0, 5.0, 67.0, 0.3, 0.2)] {
        k.mover(v(cx as f32 - 3.5, y, fz as f32 + 1.4), Motion::Slide { axis: 0, far, every, rest, late }, b);
    }
    let bird = vec![([0, 0, 0], st(ink, shape::BEAM_X)), ([1, 0, 0], st(ink, shape::BEAM_X)), ([2, 1, 0], st(ink, shape::THIN)), ([-1, 1, 0], st(ink, shape::SLAB)), ([-2, 2, 0], st(ink, shape::SLAB))];
    k.mover(v(cx as f32 + 0.5, 6.5, fz as f32 + 1.4), Motion::Ring { axis: 2, r: 7.0, rate: 0.018, late: 0.1 }, bird);
    // ---- in under the hub of it, and through the dark
    for x in cx - 1..=cx + 1 {
        for z in [fz, z0] {
            k.fill((x, 1, z), (x, 3, z), if x == cx { AIR } else { DARK_LOG });
        }
        k.fill((x, 1, fz - 3), (x, 4, fz - 1), AIR);
    }
    k.door(cx, 1, z0, N, DOOR_DARK);
    for q in [-1, 1] {
        k.put(cx + q, 3, fz - 1, st(CARPET_RED, shape::PLATE + S as u16));
        k.put(cx + q * 3, 3, fz - 1, st(PAPER_LANTERN, 1));
        k.put(cx + q * 3, 4, fz - 1, st(DARK_LOG, shape::BEAM_Z));
        k.bench(if q < 0 { ST_REGISTER } else { ST_STALL }, cx + q * 5, 1, fz + 2, if q < 0 { E } else { W });
    }
    k.place("lobby", (cx - 9, fz + 1, cx + 9, fz + 3), 1);
    // ---- the hall: mats, a white sheet at the far end, and the people who move the sticks behind the sheet
    let sheet = z1 - 5;
    for x in x0 + 1..x1 {
        for y in 1..=8 {
            let lit = (x - cx).abs() <= 7 && (3..=7).contains(&y);
            k.put(x, y, sheet, if lit { SHOJI } else if y == 2 || y == 8 || (x - cx).abs() == 8 { gild } else { CARPET_RED });
        }
        for z in z0 + 1..sheet {
            k.put(x, 0, z, if (x - cx).abs() <= 1 { DARK_OAK } else { TATAMI });
        }
        for z in sheet + 1..z1 {
            k.put(x, 0, z, DARK_OAK);
        }
    }
    k.fill((x1 - 1, 1, sheet), (x1 - 1, 1, sheet), CARPET_RED);
    k.door(x1 - 1, 1, sheet, N, DOOR_DARK);
    for z in (z0 + 3..sheet - 1).step_by(2) {
        for x in [cx - 7, cx - 5, cx - 3, cx + 3, cx + 5, cx + 7] {
            k.prop(p::CUSHION, x as f32 + 0.5, 1.0, z as f32 + 0.5, 2.0);
        }
    }
    let ship = vec![([0, 0, 0], ink), ([1, 0, 0], ink), ([2, 0, 0], ink), ([-1, 1, 0], st(ink, shape::SLAB)), ([3, 1, 0], st(ink, shape::SLAB)), ([1, 1, 0], st(ink, shape::THIN)), ([1, 2, 0], st(ink, shape::THIN)), ([2, 2, 0], ink), ([2, 1, 0], ink)];
    k.mover(v(cx as f32 - 5.5, 3.4, sheet as f32 + 1.4), Motion::Slide { axis: 0, far: 9.0, every: 29.0, rest: 0.15, late: 0.0 }, ship);
    k.bench(ST_STAGE, cx, 1, sheet + 3, N);
    k.bench(ST_WORKBENCH, cx - 6, 1, z1 - 1, N);
    k.prop(p::STOOL, cx as f32 + 3.0, 1.0, sheet as f32 + 3.4, 0.0);
    k.prop(p::CLOTHES_RAIL, cx as f32 + 5.4, 1.0, z1 as f32 - 0.4, 0.0);
    k.put(cx, 6, sheet + 3, st(LANTERN, 1));
    k.put(cx, 7, sheet + 3, CHAIN);
    k.put(cx, 8, sheet + 3, CHAIN);
    for z in [z0 + 3, z0 + 8] {
        for x in [cx - 8, cx + 8] {
            k.put(x, 7, z, st(PAPER_LANTERN, 1));
            k.put(x, 8, z, st(DARK_LOG, shape::BEAM_X));
        }
    }
    k.focus(cx, 1, sheet - 2, N);
    k.place("auditorium", (x0 + 1, z0 + 1, x1 - 1, sheet - 1), 1);
    k.place("backstage", (x0 + 1, sheet + 1, x1 - 1, z1 - 1), 1);
    k.paper((x0 + 1, z0 + 1, x1 - 1, sheet - 1), 1, 8, if k.o.tier >= 2 { SCREEN_CRANE } else { BATTEN_DARK });
    // ---- down both sides, for people who cannot pay, one long sheet of paper each, with old pieces cut out and pasted
    // on it: the night they all went home in a row; and the boat that came for the moon
    let row = ["X.X..X....X...X.X", "XXX..X..X.X...XXX", ".X..XX..X.XX...XX", "XXXXXX.XXXX..XXXX", ".XXX....X...XXXXX", ".X.X...X.X..X.X.X"];
    let boat = ["......XX......XX.", ".X...XXXX....XXXX", "XXX..XXXX....XXXX", ".X.....X......XX.", "XXX.XXXXXXX......", ".X...XXXXX...XXXX"];
    let turn = k.r.below(2);
    for (s, (x, out)) in [(x0, -1), (x1, 1)].into_iter().enumerate() {
        let cut = if s == turn { row } else { boat };
        for z in z0 + 1..z1 {
            for y in 2..=9 {
                let edge = z == z0 + 1 || z == z1 - 1 || y == 2 || y == 9;
                k.put(x, y, z, if edge { DARK_LOG } else { SHOJI });
                let a = z - z0 - 2;
                let ink = !edge && (0..17).contains(&a) && cut[(8 - y) as usize].as_bytes()[a as usize] == b'X';
                k.put(x + out, y, z, if ink { st(BASALT, shape::PLATE + if out < 0 { E } else { W } as u16) } else { KEEP });
            }
            if z % 4 == 0 {
                k.put(x + out, 1, z, st(STONE_BRICK, shape::SLAB));
                k.put(x + out, 9, z, st(PAPER_LANTERN, 1));
            }
        }
    }
    // and on the back wall a paper moon, and the one with the arms, who is not in any of the pieces
    for y in 1..=9 {
        for x in cx - 4..=cx + 4 {
            let q = ((x - cx) as f32).hypot(y as f32 - 5.0);
            if q <= 4.6 {
                k.put(x, y, z1, if q > 3.7 { DARK_LOG } else { SHOJI });
                k.put(x, y, z1 + 1, KEEP);
            }
        }
    }
    let ink = |k: &mut Work, a: i32, y: i32, v: u16| k.put(cx + a, y, z1 + 1, st(BASALT, v));
    for y in 2..=7 {
        ink(k, 0, y, if y == 7 { shape::POST } else { shape::PLATE + N as u16 });
    }
    for q in [-1, 1] {
        ink(k, q, 2, shape::PLATE + N as u16);
        for (y, n, up) in [(6, 2, 1), (5, 3, -1), (4, 2, 1), (3, 3, 0)] {
            for a in 1..n {
                ink(k, q * a, y, shape::BEAM_X);
            }
            if up != 0 {
                ink(k, q * n, y + up.min(0), shape::THIN);
                ink(k, q * n, y + up.max(0), shape::THIN);
            } else {
                ink(k, q * n, y, shape::BEAM_X);
            }
        }
    }
    k.floor((cx - 2, 0, cx + 2, fz), 0, |_, _| STONE_BRICK);
    k.entry(cx, 0);
    k.far([cx - 11, 1, fz], [cx + 12, 17, fz + 4], 0.35, SHOJI, gild, false);
}

fn long_houses(k: &mut Work) {
    // ten doors on one lane, one well, one privy, one wall between any two families; and everybody knows
    k.sheet(20, 7);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let boards = k.pick(&[GREY_WOOD, BATTEN_DARK, SPRUCE]);
    let shakes = if k.o.tier == 0 { ROOF_WOOD } else { k.pick(&[ROOF_WOOD, ROOF_ASH]) };
    let (z0, long) = (4, 5);
    let n = (d - z0 - 7) / long;
    for z in 0..d {
        for x in cx - 1..=cx + 1 {
            k.put(x, 0, z, if x == cx { DARK_OAK } else { COBBLE });
        }
    }
    let gone = k.r.int(1, n - 1);
    for q in [-1, 1] {
        for i in 0..n {
            let z = z0 + i * long;
            let empty = i == gone && q > 0;
            let (a, b) = (cx + q * 2, cx + q * 8);
            let (lo, hi) = (a.min(b), a.max(b));
            // four mats and a kitchen one can reach across
            for zz in z..=z + long {
                for x in lo..=hi {
                    let edge = x == lo || x == hi || zz == z || zz == z + long;
                    for y in 1..=5 {
                        let front = x == a && !(zz == z || zz == z + long);
                        k.put(x, y, zz, if !edge { AIR } else if zz == z || zz == z + long { if x == a { DARK_LOG } else { boards } } else if front { if y == 3 && zz == z + 1 { SHOJI } else if y == 2 && zz == z + 1 { KUMIKO } else { boards } } else if x == b && y == 3 && zz == z + 2 { SHOJI } else { boards });
                    }
                    k.put(x, 0, zz, if edge { DARK_LOG } else if (x - a).abs() <= 1 { COBBLE } else { TATAMI });
                }
            }
            // a second floor under the slope, for whoever is smallest
            for zz in z + 1..z + long {
                for x in lo + 1..hi {
                    if (x - a).abs() >= 3 {
                        k.put(x, 5, zz, SPRUCE);
                    }
                }
            }
            let dir = if q < 0 { E } else { W };
            k.door(a, 1, z + 3, dir, DOOR_SHOJI);
            k.put(a, 3, z + 3, DARK_LOG);
            if i % 2 == 0 {
                k.put(a - q, 3, z + 2, st(PAPER_LANTERN, 1));
                k.put(a - q, 4, z + 2, st(DARK_LOG, shape::BEAM_X));
            }
            if empty {
                // boards across it, and a paper seal. The lamp inside is still alight
                k.put(a - q, 1, z + 3, st(GREY_WOOD, shape::PLATE + (dir as u16 + 2) % 4));
                k.put(a - q, 2, z + 3, st(PLASTER_WHITE, shape::PLATE + (dir as u16 + 2) % 4));
                k.put(a + q * 3, 1, z + 2, PAPER_LANTERN);
                k.prop(p::PLATE, (a + q * 4) as f32 + 0.5, 1.0, z as f32 + 2.5, 0.0);
                k.prop(p::TEACUP, (a + q * 4) as f32 + 0.5, 1.0, z as f32 + 3.2, 0.0);
                continue;
            }
            k.bench(ST_STOVE, a + q, 1, z + 1, if q < 0 { W } else { E });
            k.prop(p::BUCKET, (a + q * 2) as f32 + 0.5, 1.0, z as f32 + 1.5, 0.0);
            k.prop(p::COT, (a + q * 4) as f32 + 0.5, 1.0, z as f32 + 1.6, if q < 0 { 1.0 } else { 3.0 });
            k.prop(p::COT, (a + q * 4) as f32 + 0.5, 1.0, z as f32 + 4.4, if q < 0 { 1.0 } else { 3.0 });
            k.supper(p::LOW_TABLE, (a + q * 3) as f32 + 0.5, 1.0, z as f32 + 3.0, false, p::CUSHION, &[p::NOODLES, p::TEACUP]);
            k.put(a + q * 2, 4, z + 3, st(PAPER_LANTERN, 1));
            k.place("flat", (lo + 1, z + 1, hi - 1, z + long - 1), 1);
            k.ladder(b - q, z + 2, 1, 6, if q < 0 { W } else { E });
            k.prop(p::COT, (a + q * 4) as f32 + 0.5, 6.0, z as f32 + 3.6, if q < 0 { 1.0 } else { 3.0 });
            k.place("garret", (lo + 1, z + 1, hi - 1, z + long - 1), 6);
            // washing over the lane
            if i % 2 == 1 && q < 0 {
                let m = k.pick(&[AWNING_INDIGO, PLASTER_WHITE, GINGHAM]);
                k.garland(v(cx as f32 - 1.0, 6.4, z as f32 + 2.5), v(cx as f32 + 2.0, 6.4, z as f32 + 2.8), 0.3, BAMBOO, 1, st(m, shape::PLATE + N as u16));
            }
        }
        // one roof over the whole row, with stones on it to keep it there
        let (a, b) = (cx + q * 1, cx + q * 9);
        let z1 = z0 + n * long;
        for z in z0 - 1..=z1 + 1 {
            for x in a.min(b)..=a.max(b) {
                let e = (x - a).abs().min((x - b).abs());
                let up = if x < (a + b) / 2 { E } else { W };
                k.put(x, 6 + e, z, if x == (a + b) / 2 { st(shakes, shape::CUBE) } else { st(shakes, shape::STAIR + up as u16) });
                if e > 0 && (z == z0 || z == z1) {
                    k.fill((x, 6, z), (x, 5 + e, z), boards);
                }
                if (x * 3 + z * 5) % 13 == 0 && e > 0 {
                    k.put(x, 7 + e, z, st(FIELD_STONE, shape::SLAB));
                }
            }
        }
    }
    // ---- the gate, with everybody's name on it, and a ladder with a bell for when it burns
    for q in [-1, 1] {
        k.fill((cx + q * 2, 1, 2), (cx + q * 2, 6, 2), DARK_LOG);
        for y in 1..=4 {
            k.put(cx + q * 3, y, 2, boards);
        }
    }
    k.fill((cx - 3, 6, 2), (cx + 3, 6, 2), DARK_LOG);
    k.roof((cx - 3, 1, cx + 3, 3), 6, Roof::Gable, shakes, 1);
    for x in cx - 1..=cx + 1 {
        k.put(x, 5, 2, st(if x == cx { PLASTER_WHITE } else { SPRUCE }, shape::PLATE + S as u16));
    }
    let lx = cx - 5;
    k.fill((lx, 0, 2), (lx, 15, 2), DARK_LOG);
    k.ladder(lx, 1, 1, 12, S);
    k.fill((lx - 1, 15, 2), (lx + 1, 15, 2), st(DARK_LOG, shape::BEAM_X));
    k.mover(v(lx as f32 + 1.5, 14.8, 2.5), Motion::Swing { axis: 0, far: 0.1, every: 4.2, late: 0.0 }, bell(1, BRASS, None));
    // ---- at the blind end: the well, the privy, a fox the size of a cat
    let end = z0 + n * long + 2;
    k.floor((cx - 8, end, cx + 8, d - 1), 0, |x, z| if (x + z) % 4 == 0 { MOSSY_COBBLE } else { COBBLE });
    k.prop(p::WELL, cx as f32 - 4.0, 1.0, end as f32 + 2.0, 0.0);
    k.fill((cx + 4, 1, end + 1), (cx + 8, 4, end + 3), boards);
    k.fill((cx + 5, 1, end + 2), (cx + 7, 3, end + 2), AIR);
    k.door(cx + 5, 1, end + 1, N, DOOR_PLANK);
    k.prop(p::PRIVY, cx as f32 + 7.2, 1.0, end as f32 + 2.5, 3.0);
    k.fill((cx + 3, 5, end), (cx + 8, 5, end + 4), st(shakes, shape::SLAB));
    k.place("toilets", (cx + 5, end + 2, cx + 7, end + 2), 1);
    k.fill((cx - 1, 1, d - 2), (cx + 1, 1, d - 2), RUSTIC_GREY);
    torii(k, (cx, 1, d - 4), false, 1, 2, RED_LACQUER, LACQUER_BLACK);
    k.put(cx, 2, d - 2, st(ASHLAR_WHITE, shape::POST));
    k.put(cx, 3, d - 2, st(ASHLAR_WHITE, shape::SLAB));
    k.put(cx - 1, 2, d - 2, PAPER_LANTERN);
    k.prop(p::BENCH, cx as f32 + 1.0, 1.0, end as f32 + 0.6, 2.0);
    k.prop(p::LAUNDRY, cx as f32 - 6.0, 1.0, d as f32 - 1.6, 0.0);
    k.entry(cx, 0);
    k.storeys = 2;
    for q in [-1, 1] {
        let (a, b) = (cx + q, cx + q * 9);
        k.far([a.min(b), 0, z0], [a.max(b) + 1, 6, z0 + n * long], 0.0, boards, shakes, true);
        k.far([a.min(b), 6, z0], [a.max(b) + 1, 10, z0 + n * long], 0.8, shakes, shakes, false);
    }
}

fn fire_watch(k: &mut Work) {
    // paper and wood and lamps. Somebody has to stay awake
    k.sheet(40, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 9);
    let tar = k.pick(&[BATTEN_TAR, SIDING_BLACK, BATTEN_DARK]);
    let roof = k.pick(&[ROOF_BLACK, ROOF_ASH, ROOF_PATINA]);
    // ---- the lower house, open at the front for the pump
    let (x0, x1, z0, z1) = (cx - 6, cx + 6, 4, d - 2);
    k.floor((x0, z0, x1, z1), 0, |_, _| COBBLE);
    for y in 1..=5 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                let post = a && b || b && (x - cx).abs() == 3 || a && (z - z0) % 4 == 0;
                let open = z == z0 && (x - cx).abs() < 3 && y <= 4;
                k.put(x, y, z, if post { DARK_LOG } else if open { AIR } else if a || b { if y <= 2 { NAMAKO } else if y == 3 && b { KUMIKO } else { PLASTER_WHITE } } else { AIR });
            }
        }
    }
    k.roof((x0, z0, x1, z1), 5, Roof::Swept, roof, 2);
    // ---- the tower: black boards, narrower as it goes, four posts through all of it
    let half = |y: i32| if y < 12 { 3 } else { 2 };
    let top = 24;
    for y in 1..=top {
        let e = half(y);
        for z in cz - e..=cz + e {
            for x in cx - e..=cx + e {
                let (a, b) = ((x - cx).abs(), (z - cz).abs());
                let slit = a.min(b) == 0 && (y % 6 == 3) && y > 8;
                k.put(x, y, z, if a == e && b == e { DARK_LOG } else if a.max(b) == e { if y < 6 { if a.min(b) <= 1 { AIR } else { tar } } else if slit { SHOJI } else if y == 11 { roof } else { tar } } else if y == 6 || y == 12 || y == 18 { DARK_OAK } else { AIR });
            }
        }
    }
    for y in [12, 13] {
        // a skirt where it steps in
        let e = 4 - (y - 12);
        for z in cz - e..=cz + e {
            for x in cx - e..=cx + e {
                let (a, b) = ((x - cx).abs(), (z - cz).abs());
                if a.max(b) == e {
                    let up = if a >= b { if x < cx { E } else { W } } else if z < cz { S } else { N };
                    k.put(x, y, z, st(roof, shape::STAIR + up as u16));
                }
            }
        }
    }
    k.ladder(cx + 1, cz + 1, 1, top + 1, S);
    k.fill((cx + 1, 1, cz + 2), (cx + 1, top, cz + 2), tar);
    for y in [6, 12, 18, top] {
        k.put(cx + 1, y, cz + 1, st(LADDER, S as u16));
    }
    // ---- the platform, the bell, the drum, and a view of every roof there is
    k.floor((cx - 3, cz - 3, cx + 3, cz + 3), top, |x, z| if (x, z) == (cx + 1, cz + 1) { st(LADDER, S as u16) } else { DARK_OAK });
    for (a, b) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        for q in [-2, 2] {
            k.soft(cx + a * 3 + b * q, top - 1, cz + b * 3 + a * q, st(DARK_LOG, shape::STAIR_TOP + DIR.iter().position(|d| *d == (-a, -b)).unwrap_or(0) as u16));
        }
    }
    k.rail((cx - 3, cz - 3, cx + 3, cz + 3), top + 1, st(RED_LACQUER, shape::FENCE));
    for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        k.fill((cx + a, top + 1, cz + b), (cx + a, top + 4, cz + b), st(DARK_LOG, 0));
    }
    k.put(cx + 1, top + 1, cz + 1, st(LADDER, S as u16));
    k.put(cx + 1, top + 1, cz + 2, st(DARK_OAK, shape::FENCE));
    k.roof((cx - 3, cz - 3, cx + 3, cz + 3), top + 4, Roof::Swept, roof, 2);
    k.mover(v(cx as f32 - 0.5, top as f32 + 4.8, cz as f32 - 0.5), Motion::Swing { axis: 0, far: 0.14, every: 4.4, late: 0.0 }, bell(1, BRASS, Some(DARK_OAK)));
    k.prop(p::DRUM, cx as f32 - 1.4, top as f32 + 1.0, cz as f32 + 1.8, 0.0);
    k.prop(p::STOOL, cx as f32 + 2.0, top as f32 + 1.0, cz as f32 - 1.6, 0.0);
    k.put(cx + 2, top + 3, cz + 2, st(PAPER_LANTERN, 1));
    k.put(cx + 2, top + 4, cz + 2, st(DARK_LOG, shape::BEAM_X));
    k.place("guardpost", (cx - 2, cz - 2, cx + 2, cz), top + 1);
    for y in [6, 12, 18] {
        k.put(cx - 1, y + 3, cz - 1, st(PAPER_LANTERN, 0));
        k.put(cx - 1, y + 2, cz - 1, st(DARK_OAK, shape::FENCE));
        k.put(cx - 1, y + 1, cz - 1, st(DARK_OAK, shape::FENCE));
    }
    // ---- below: the pump, the hooks for pulling houses down, beds along the back
    k.prop(p::CART, cx as f32 - 3.8, 1.0, z0 as f32 + 2.4, 2.0);
    for i in 0..4 {
        k.prop(p::BUCKET, x1 as f32 - 0.2, 1.0, z0 as f32 + 1.6 + i as f32 * 0.8, 0.0);
    }
    k.prop(p::COT, x0 as f32 + 1.6, 1.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::COT, x1 as f32 - 0.6, 1.0, z1 as f32 - 1.6, 0.0);
    k.bench(ST_GUARD, cx + 4, 1, z0 + 2, N);
    k.prop(p::WEAPON_RACK, x0 as f32 + 1.3, 1.0, cz as f32 + 0.5, 1.0);
    k.put(cx - 4, 5, z0 + 3, st(PAPER_LANTERN, 1));
    k.put(cx + 4, 5, z0 + 5, st(PAPER_LANTERN, 1));
    k.place("enginebay", (x0 + 1, z0 + 1, x1 - 1, cz - 4), 1);
    k.place("barracks", (x0 + 1, cz + 3, x1 - 1, z1 - 1), 1);
    // ---- the standard they carry to the fire and plant on the roof next to it. It is turned so that the streamers fly
    let sx = cx + 5;
    k.fill((sx, 0, 2), (sx, 5, 2), st(DARK_LOG, shape::POST));
    let mut b = vec![([0, 3, 0], st(PLASTER_WHITE, 0)), ([0, 4, 0], st(LACQUER_BLACK, shape::POST)), ([0, 2, 0], st(LACQUER_BLACK, shape::SLAB_TOP)), ([0, 0, 0], st(DARK_LOG, shape::THIN)), ([0, 1, 0], st(DARK_LOG, shape::THIN))];
    for (a, c, s) in [(1i16, 0i16, W), (-1, 0, E), (0, 1, N), (0, -1, S)] {
        for y in 0..=2i16 {
            b.push(([a, y, c], st(if y % 2 == 0 { PLASTER_WHITE } else { LACQUER_BLACK }, shape::PLATE + s as u16)));
        }
    }
    k.mover(v(sx as f32 + 0.5, 6.0, 2.5), Motion::Spin { axis: 1, rate: 0.12 }, b);
    k.put(cx - 5, 1, 2, st(SPRUCE, 0));
    k.put(cx - 5, 2, 2, WATER);
    k.put(cx - 5, 2, 2, AIR);
    k.floor((cx - 3, 0, cx + 3, z0), 0, |_, _| COBBLE);
    k.entry(cx, 0);
    k.storeys = 5;
    k.far([x0, 0, z0], [x1 + 1, 6, z1 + 1], 0.0, PLASTER_WHITE, roof, true);
    k.far([cx - 3, 6, cz - 3], [cx + 4, 24, cz + 4], 0.2, tar, roof, false);
    k.far([cx - 5, top + 4, cz - 5], [cx + 6, top + 10, cz + 6], 0.8, roof, roof, false);
}

/// A slope of dressed stone the way these people lay it: steep at the top and spreading at the foot, solid behind.
fn battered(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y0: i32, y1: i32, foot: f32) {
    for y in y0..=y1 {
        let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
        let e = (foot * (1.0 - t).powf(2.2)).round() as i32;
        for z in z0 - e..=z1 + e {
            for x in x0 - e..=x1 + e {
                let edge = x == x0 - e || x == x1 + e || z == z0 - e || z == z1 + e;
                let corner = (x - x0 + e).min(x1 + e - x) < 2 && (z - z0 + e).min(z1 + e - z) < 2;
                let s = if !edge { FIELD_STONE } else if corner { if y % 2 == 0 { RUSTIC_GREY } else { STONE_BRICK } } else if (x * 5 + y * 3 + z * 7).rem_euclid(11) < 3 { MOSSY_COBBLE } else { COBBLE };
                if edge || y > y1 - 2 || k.c.get(x, y, z) == KEEP {
                    k.put(x, y, z, s);
                }
            }
        }
    }
}

/// A white wall three high with a cap of tiles, and holes to shoot through: from here to there, in a straight line.
fn parapet(k: &mut Work, a: (i32, i32), b: (i32, i32), y: i32, roof: Id) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs());
    let (dx, dz) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
    for i in 0..=n {
        let (x, z) = (a.0 + dx * i, a.1 + dz * i);
        if !k.free(x, y, z) || !k.free(x, y + 1, z) {
            continue;
        }
        k.put(x, y, z, FIELD_STONE);
        k.put(x, y + 1, z, if i % 4 == 2 { st(LACQUER_BLACK, shape::POST) } else { PLASTER_WHITE });
        k.put(x, y + 2, z, PLASTER_WHITE);
        k.put(x, y + 3, z, st(roof, shape::SLAB));
    }
}

/// A gable set on a roof, to break it: the middle of its foot, which way it looks, half its width.
fn beak(k: &mut Work, (x, y, z): (i32, i32, i32), dir: usize, half: i32, roof: Id) {
    let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
    let (lo, hi) = ((dir + 3) % 4, (dir + 1) % 4);
    for a in -half..=half {
        let h = half - a.abs();
        for back in -1..half + 2 {
            let (px, pz) = (x + sx * a - dx * back, z + sz * a - dz * back);
            if back == 0 {
                k.fill((px, y, pz), (px, y + h - 1, pz), PLASTER_WHITE);
                if a == 0 && half > 2 {
                    k.put(px, y + h - 2, pz, LACQUER_BLACK);
                }
            } else if back > 0 {
                for q in 0..h {
                    if k.c.get(px, y + q, pz) == KEEP {
                        k.put(px, y + q, pz, PLASTER_WHITE);
                    }
                }
            }
            if back <= 0 || k.c.get(px, y + h, pz) == KEEP {
                let s = if a == 0 { roof } else { st(roof, shape::STAIR + if a < 0 { hi } else { lo } as u16) };
                k.put(px, y + h, pz, s);
            }
            if a == 0 && (back < 1 || k.c.get(px, y + h + 1, pz) == KEEP) {
                k.put(px, y + h + 1, pz, st(roof, shape::SLAB));
            }
        }
    }
}

fn heron(k: &mut Work) {
    // it looks as if it might get up and go. Six floors one can see from outside, and seven inside
    k.sheet(78, 10);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let roof = if k.o.tier >= 4 { ROOF_ASH } else { ROOF_BLACK };
    k.family(1);
    (k.s.wall, k.s.upper, k.s.gable, k.s.frame, k.s.trim, k.s.base, k.s.roof, k.s.glass) = (PLASTER_WHITE, PLASTER_WHITE, PLASTER_WHITE, PLASTER_WHITE, ASHLAR_WHITE, FIELD_STONE, roof, KUMIKO);
    // ---- water, and a wall standing in it
    let (a0, b0, a1, b1) = (4, 12, w - 5, d - 5);
    for z in 2..d {
        for x in 0..w {
            if z <= 9 || x < 2 || x > w - 3 || z > d - 3 {
                k.put(x, -5, z, MUD);
                k.fill((x, -4, z), (x, -1, z), WATER);
                k.put(x, 0, z, AIR);
            }
        }
    }
    k.floor((0, 0, w - 1, 1), 0, |x, z| if (x + z) % 5 == 0 { MOSS_ROCK } else { STONE_BRICK });
    battered(k, (a0, b0, a1, b1), -5, 6, 2.6);
    k.floor((a0 + 1, b0 + 1, a1 - 1, b1 - 1), 6, |x, z| if (x * 3 + z * 7) % 13 == 0 { MOSS } else { GRAVEL });
    // ---- the second terrace, where the towers are
    const COURT: i32 = 18;
    let (c0, e0, c1, e1) = (13, 33, w - 10, d - 9);
    battered(k, (c0, e0, c1, e1), 6, COURT, 5.4);
    k.floor((c0 + 1, e0 + 1, c1 - 1, e1 - 1), COURT, |x, z| if (x * 3 + z * 7) % 13 == 0 { MOSS } else { GRAVEL });
    // ---- the first gate: over a bridge, to one side, so that whoever comes has to turn
    let gx = 15i32;
    for z in 1..=10 {
        for x in gx - 2..=gx + 2 {
            let next = |q: i32| [0, 0, 1, 1, 2, 2, 2, 2, 1, 1, 0, 0][q as usize];
            let (y, before, after) = (next(z), next(z - 1), next(z + 1));
            let edge = (x - gx).abs() == 2;
            k.put(x, y, z, if edge { RED_LACQUER } else if before < y { st(DARK_OAK, shape::STAIR + S as u16) } else if after < y { st(DARK_OAK, shape::STAIR + N as u16) } else { DARK_OAK });
            k.fill((x, y + 1, z), (x, y + 5, z), AIR);
            if edge {
                k.put(x, y + 1, z, st(RED_LACQUER, shape::FENCE));
                if z % 3 == 1 {
                    k.fill((x, -5, z), (x, y - 1, z), DARK_LOG);
                    k.put(x, y + 2, z, st(GILT, shape::SLAB));
                }
            }
            if y > 0 {
                k.put(x, y - 1, z, st(DARK_LOG, shape::SLAB_TOP));
            }
        }
    }
    // through the foot of the wall, and up inside it
    k.fill((gx - 2, 1, 11), (gx + 2, 11, 24), AIR);
    k.fill((gx - 2, 1, 9), (gx + 2, 5, 12), AIR);
    for z in 11..=24 {
        for x in gx - 2..=gx + 2 {
            k.put(x, 0, z, STONE_BRICK);
        }
        for x in [gx - 3, gx + 3] {
            k.fill((x, 0, z), (x, 6, z), RUSTIC_GREY);
        }
    }
    k.flight((gx + 2, 1, 18), S, 6, 5, STONE_BRICK, FIELD_STONE);
    k.fill((gx + 2, 1, 18), (gx - 2, 1, 18), st(STONE_BRICK, shape::STAIR + S as u16));
    k.fill((gx - 2, 1, 24), (gx + 2, 6, 24), GRAVEL);
    k.fill((gx - 2, 7, 18), (gx + 2, 12, 25), AIR);
    for x in [gx - 2, gx + 2] {
        k.fill((x, 1, 13), (x, 5, 13), DARK_LOG);
    }
    k.fill((gx - 2, 5, 13), (gx + 2, 5, 13), DARK_LOG);
    for x in [gx - 1, gx + 1] {
        for y in 1..=4 {
            // the leaves of it stand open
            k.put(x + if x < gx { -1 } else { 1 }, y, 14, st(RIVETED, shape::PLATE + if x < gx { W } else { E } as u16));
            k.put(x + if x < gx { -1 } else { 1 }, y, 15, st(RIVETED, shape::PLATE + if x < gx { W } else { E } as u16));
        }
    }
    // the house over it
    k.fill((gx - 6, 6, 12), (gx + 6, 6, 17), DARK_LOG);
    white_house(k, (gx - 6, 12, gx + 6, 17), 6, 1, roof);
    k.door(gx - 3, 7, 17, S, DOOR_OAK);
    k.room_from("guardpost", (gx - 5, 13, gx - 1, 16), 7, 12, &[(gx - 1, 14), (gx - 1, 15)]);
    k.room_from("armoury", (gx + 1, 13, gx + 5, 16), 7, 12, &[(gx + 1, 14), (gx + 1, 15)]);
    // ---- round the edge of the terrace, white walls, and a turret where they meet
    for (p, q) in [((a0, b0), (a1, b0)), ((a1, b0), (a1, b1)), ((a0, b1), (a1, b1)), ((a0, b0), (a0, b1))] {
        parapet(k, p, q, 7, roof);
    }
    for (x, z, tall) in [(a1 - 8, b0, 2), (a0, b1 - 8, 1)] {
        k.fill((x, 6, z), (x + 8, 6, z + 8), FIELD_STONE);
        white_house(k, (x, z, x + 8, z + 8), 6, tall, roof);
        if x > cx { k.door(x, 7, z + 4, W, DOOR_OAK) } else { k.door(x + 3, 7, z, N, DOOR_OAK) }
        if tall > 1 {
            k.ladder(x + 6, z + 2, 7, 13, E);
            k.fill((x + 7, 7, z + 2), (x + 7, 12, z + 2), DARK_LOG);
            k.room("guardpost", (x + 2, z + 2, x + 6, z + 6), 13, 18);
        }
        bunks(k, (x + 1, z + 1, x + 7, z + 7), 7, if x > cx { E } else { W });
    }
    // ---- the way on: all along the front of the second terrace, under its wall, and up at the far end
    let ux = w - 17;
    k.fill((ux - 3, 7, e0 - 9), (ux + 3, COURT + 6, e0 + 3), AIR);
    for i in 0..COURT - 6 {
        let z = e0 - 9 + i;
        for x in ux - 2..=ux + 2 {
            k.fill((x, 6, z), (x, 6 + i, z), FIELD_STONE);
            k.put(x, 7 + i, z, st(STONE_BRICK, shape::STAIR + S as u16));
        }
        for x in [ux - 3, ux + 3] {
            k.fill((x, 6, z), (x, 7 + i, z), RUSTIC_GREY);
            k.put(x, 8 + i, z, st(ASHLAR_GREY, shape::WALL));
        }
    }
    k.fill((ux - 2, COURT, e0 + 3), (ux + 2, COURT, e0 + 4), STONE_BRICK);
    for (p, q) in [((c0, e0), (c1, e0)), ((c1, e0), (c1, e1)), ((c0, e1), (c1, e1)), ((c0, e0), (c0, e1))] {
        parapet(k, p, q, COURT + 1, roof);
    }
    k.fill((ux - 2, COURT + 1, e0 - 1), (ux + 2, COURT + 5, e0 + 4), AIR);
    for x in [ux - 3, ux + 3] {
        k.fill((x, COURT + 1, e0 + 1), (x, COURT + 5, e0 + 1), DARK_LOG);
    }
    k.fill((ux - 4, COURT + 5, e0 + 1), (ux + 4, COURT + 5, e0 + 1), DARK_LOG);
    k.roof((ux - 4, e0, ux + 4, e0 + 2), COURT + 5, Roof::Gable, roof, 1);
    // ---- the great tower
    let (kx, kz) = (cx - 3, e0 + 21);
    let tiers = [(14, 11), (12, 9), (9, 7), (7, 5), (5, 4)];
    let step = 6;
    let ys: Vec<i32> = (0..=tiers.len() as i32).map(|f| COURT + f * step).collect();
    let wings: Vec<Wing> = tiers.iter().enumerate().map(|(f, (a, b))| Wing { from: f as i32, ..Wing::new(kx - a, kz - b, kx + a, kz + b, f as i32 + 1, Roof::Swept) }).collect();
    k.house_with(wings, ys.clone(), Front::House, "", "", |s| { s.lined = false; s.back_door = false });
    // gables on its roofs, turn about
    for (f, dir, off, half) in [(1usize, N, 6, 4), (1, N, -6, 4), (1, S, 0, 5), (2, N, 0, 5), (2, E, 0, 4), (2, W, 0, 4), (3, S, 0, 4), (3, N, 0, 3), (1, E, 0, 5), (1, W, 0, 5), (4, N, 0, 3), (4, S, 0, 3)] {
        let (a, b) = tiers[f - 1];
        let (dx, dz) = DIR[dir];
        let at = (kx + dx * (a + 1) + if dx == 0 { off } else { 0 }, ys[f] + 1, kz + dz * (b + 1) + if dz == 0 { off } else { 0 });
        beak(k, at, dir, half, roof);
    }
    let ridge = (ys[5]..k.c.h).rev().find(|y| !matches!(k.c.get(kx, *y, kz), KEEP | AIR)).unwrap_or(ys[5] + 6);
    for q in [-1, 1] {
        // two fish of gold, to call rain if it burns
        let x = kx as f32 + 0.5 + q as f32 * 4.0;
        let y = ridge as f32 + 0.4;
        k.curve(&[(v(x + q as f32 * 0.6, y, kz as f32 + 0.5), 0.8), (v(x + q as f32 * 1.4, y + 1.4, kz as f32 + 0.5), 0.75), (v(x + q as f32 * 0.8, y + 3.0, kz as f32 + 0.5), 0.5), (v(x - q as f32 * 0.4, y + 4.0, kz as f32 + 0.5), 0.3)], GOLD);
    }
    // ---- inside it: black posts, boards worn to a shine, a stair on each floor as steep as the last
    let inner = |f: usize| { let (a, b) = tiers[f]; (kx - a + 1, kz - b + 1, kx + a - 1, kz + b - 1) };
    for f in 0..tiers.len() {
        let (x0, z0, x1, z1) = inner(f);
        let y = ys[f];
        k.floor((x0, z0, x1, z1), y, |x, z| if (x - kx).abs() < 3 && (z - kz).abs() < 3 || f == 4 { TATAMI } else { DARK_OAK });
        for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (px, pz) = (kx + a * 4, kz + b * 3);
            if f < 4 {
                k.fill((px, y + 1, pz), (px, y + step - 1, pz), DARK_LOG);
                if inner(f).1 < pz && pz < inner(f).3 {
                    k.soft(px - a, y + step - 2, pz, st(PAPER_LANTERN, 1));
                }
            }
        }
        for x in x0..=x1 {
            for z in [kz - 3, kz + 3] {
                if f < 4 && k.free(x, y + step - 1, z) {
                    k.put(x, y + step - 1, z, st(DARK_LOG, shape::BEAM_X));
                }
            }
        }
    }
    for (f, y) in ys[..4].iter().enumerate() {
        if f % 2 == 0 { k.flight((kx - 3, y + 1, kz + 1), E, step, 2, DARK_OAK, KEEP) } else { k.flight((kx + 3, y + 1, kz - 1), W, step, 2, DARK_OAK, KEEP) }
    }
    for f in 1..tiers.len() {
        // a rail round the top of each stair
        let y = ys[f] + 1;
        let (z0, z1, from) = if f % 2 == 1 { (kz + 1, kz + 2, kx - 3) } else { (kz - 2, kz - 1, kx + 3) };
        for x in kx - 3..=kx + 2 {
            for z in [z0 - 1, z1 + 1] {
                k.soft(x + (f % 2 == 0) as i32, y, z, st(DARK_OAK, shape::FENCE));
            }
        }
        for z in z0..=z1 {
            k.soft(from + if f % 2 == 1 { -1 } else { 1 }, y, z, st(DARK_OAK, shape::FENCE));
        }
    }
    let (x0, z0, x1, z1) = inner(0);
    let west = &[(kx - 4, kz)][..];
    let east = &[(kx + 4, kz)][..];
    k.room_from("armoury", (x0, z0, kx - 5, z1), ys[0] + 1, ys[1], west);
    for i in 0..4 {
        k.supper(p::LOW_TABLE, kx as f32 + 9.6, ys[0] as f32 + 1.0, z0 as f32 + 2.5 + i as f32 * 4.6, true, p::CUSHION, &[p::NOODLES, p::TEACUP]);
    }
    k.bench(ST_STOVE, x1, ys[0] + 1, z1 - 1, W);
    // whoever comes in walks between those who held it before. Nobody has dusted the last one
    for i in 0..4 {
        for q in [-1, 1] {
            k.prop(p::ARMOUR, (kx + q * 3) as f32 + 0.5, ys[0] as f32 + 1.0, z0 as f32 + 1.0 + i as f32 * 1.8, if q < 0 { 1.0 } else { 3.0 });
        }
    }
    k.place("messhall", (kx + 5, z0, x1, z1), ys[0] + 1);
    k.room_from("store", (kx - 3, kz + 5, kx + 3, z1), ys[0] + 1, ys[1], &[(kx, kz + 4)]);
    let (x0, z0, x1, z1) = inner(1);
    bunks(k, (x0, z0, kx - 5, z1), ys[1] + 1, W);
    k.room_from("armoury", (kx + 5, z0, x1, z1), ys[1] + 1, ys[2], east);
    let (x0, z0, x1, z1) = inner(2);
    k.room_from("study", (x0, z0, kx - 6, z1), ys[2] + 1, ys[3], &[(kx - 5, kz)]);
    k.room_from("library", (kx + 6, z0, x1, z1), ys[2] + 1, ys[3], &[(kx + 5, kz)]);
    k.supper(p::LOW_TABLE, kx as f32 + 0.5, ys[2] as f32 + 1.0, z0 as f32 + 1.0, true, p::CUSHION, &[p::TEACUP, p::LETTER]);
    k.supper(p::LOW_TABLE, kx as f32 + 0.5, ys[2] as f32 + 1.0, z1 as f32 - 0.4, true, p::CUSHION, &[p::TEACUP, p::BOTTLE]);
    k.place("council", (kx - 3, z0, kx + 3, kz - 3), ys[2] + 1);
    let (x0, z0, x1, z1) = inner(3);
    k.prop(p::COT, x1 as f32 - 0.4, ys[3] as f32 + 1.0, z0 as f32 + 0.6, 3.0);
    k.prop(p::BONSAI, x0 as f32 + 0.6, ys[3] as f32 + 1.0, z0 as f32 + 0.6, 0.0);
    k.prop(p::ARMOUR, x0 as f32 + 0.5, ys[3] as f32 + 1.0, z1 as f32 + 0.3, 1.0);
    k.place("bedroom", (x0, z0, x1, z1), ys[3] + 1);
    // ---- the top floor is hers. She was here before the castle, and once a year tells its lord how long he has
    let (x0, z0, x1, z1) = inner(4);
    let y = ys[4];
    k.bench(ST_ALTAR, kx + 3, y + 1, z0 + 1, S);
    k.prop(p::CUSHION, kx as f32 + 3.5, y as f32 + 1.0, z0 as f32 + 3.5, 0.0);
    k.prop(p::MIRROR, x1 as f32 + 0.8, y as f32 + 1.6, kz as f32 + 0.5, 3.0);
    k.prop(p::CANDLES, kx as f32 + 1.8, y as f32 + 1.0, z0 as f32 + 1.0, 0.0);
    let robe = [CARPET_RED, GLAZED_LAPIS, PLASTER_WHITE][k.r.below(3)];
    let lady = vec![([0, 0, 0], robe), ([1, 0, 0], st(robe, shape::SLAB)), ([-1, 0, 0], st(robe, shape::SLAB)), ([0, 0, 1], st(robe, shape::SLAB)), ([0, 1, 0], st(robe, shape::POST)), ([0, 2, 0], st(PLASTER_WHITE, shape::POST)), ([0, 3, 0], st(LACQUER_BLACK, shape::SLAB)), ([0, 1, 1], st(LACQUER_BLACK, shape::THIN)), ([0, 2, 1], st(LACQUER_BLACK, shape::THIN))];
    k.mover(v(x0 as f32 + 1.5, y as f32 + 1.0, z1 as f32 - 0.5), Motion::Swing { axis: 1, far: 0.9, every: 60.0, late: 0.25 }, lady);
    k.place("shrine", (x0, z0, x1, z1), y + 1);
    for f in 0..tiers.len() {
        let (x0, z0, x1, z1) = inner(f);
        for (x, z) in [(x0 + 1, z0 + 1), (x1 - 1, z0 + 1), (x0 + 1, z1 - 1), (x1 - 1, z1 - 1)] {
            k.soft(x, ys[f] + step - 1, z, st(PAPER_LANTERN, 1));
        }
        k.paper((x0, z0, x1, z1), ys[f] + 1, ys[f] + step - 2, if f < 2 { BATTEN_DARK } else if f < 4 { SCREEN_CRANE } else { LACQUER_BLACK });
    }
    // ---- three lesser towers on the corners, and a gallery between two of them
    for (i, (x, z)) in [(c0, e0), (c1 - 8, e1 - 8), (c0, e1 - 8)].into_iter().enumerate() {
        white_house(k, (x, z, x + 8, z + 8), COURT, 2, roof);
        let into = if x > cx { W } else { E };
        k.door(if x > cx { x } else { x + 8 }, COURT + 1, z + 4, into, DOOR_OAK);
        let (lx, wx, face) = if x > cx { (x + 6, x + 7, E) } else { (x + 2, x + 1, W) };
        k.ladder(lx, z + 2, COURT + 1, COURT + 7, face);
        k.fill((wx, COURT + 1, z + 2), (wx, COURT + 6, z + 2), DARK_LOG);
        k.room(["study", "store", "tearoom"][i], (x + 1, z + 1, x + 7, z + 7), COURT + 1, COURT + 6);
        k.room("guardpost", (x + 2, z + 2, x + 6, z + 6), COURT + 7, COURT + 12);
    }
    for z in e0 + 9..e1 - 8 {
        for x in c0..=c0 + 5 {
            let edge = x == c0 || x == c0 + 5;
            for y in 1..=4 {
                k.put(x, COURT + y, z, if edge { if y == 3 && z % 3 == 0 { KUMIKO } else if y == 1 { BATTEN_DARK } else { PLASTER_WHITE } } else { AIR });
            }
            k.put(x, COURT, z, DARK_OAK);
        }
    }
    k.roof((c0, e0 + 9, c0 + 5, e1 - 9), COURT + 5, Roof::Gable, roof, 1);
    k.fill((c0, COURT + 5, e0 + 9), (c0 + 5, COURT + 5, e1 - 9), DARK_LOG);
    for z in [e0 + 8, e1 - 8] {
        k.door(c0 + 3, COURT + 1, z, N, DOOR_OAK);
    }
    k.door(c0 + 5, COURT + 1, kz, E, DOOR_SHOJI);
    for z in (e0 + 11..kz - 2).step_by(3) {
        k.prop(p::COT, c0 as f32 + 2.0, COURT as f32 + 1.0, z as f32 + 0.5, 1.0);
        k.prop(p::TRUNK, c0 as f32 + 1.6, COURT as f32 + 1.0, z as f32 + 1.9, 1.0);
    }
    k.place("dorm", (c0 + 1, e0 + 10, c0 + 4, kz - 3), COURT + 1);
    for z in (kz + 4..e1 - 11).step_by(4) {
        k.supper(p::LOW_TABLE, c0 as f32 + 2.5, COURT as f32 + 1.0, z as f32 + 0.5, false, p::CUSHION, &[p::NOODLES, p::TEACUP]);
    }
    k.place("messhall", (c0 + 1, kz + 2, c0 + 4, e1 - 10), COURT + 1);
    // ---- the lower court: a long house for the garrison, trees, a well
    let (hx0, hx1) = (gx + 12, gx + 28);
    k.fill((hx0, 6, b0 + 3), (hx1, 6, b0 + 9), FIELD_STONE);
    white_house(k, (hx0, b0 + 3, hx1, b0 + 9), 6, 1, roof);
    k.door(hx0 + 4, 7, b0 + 9, S, DOOR_SHOJI);
    k.door(hx1 - 4, 7, b0 + 9, S, DOOR_SHOJI);
    k.fill((hx0 + 8, 7, b0 + 4), (hx0 + 8, 11, b0 + 8), PLASTER_WHITE);
    bunks(k, (hx0 + 1, b0 + 4, hx0 + 7, b0 + 8), 7, N);
    k.room("stable", (hx0 + 9, b0 + 4, hx1 - 1, b0 + 8), 7, 12);
    // nine plates on the edge of the well. She counts them, evenings. There should be ten
    let (px, pz) = (c1 - 14, e1 - 12);
    k.prop(p::WELL, px as f32 + 0.5, COURT as f32 + 1.0, pz as f32 + 0.5, 0.0);
    for i in 0..9 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        k.prop(p::PLATE, px as f32 + 0.5 + a.sin() * 1.7, COURT as f32 + 1.0, pz as f32 + 0.5 + a.cos() * 1.7, 0.0);
    }
    for (x, y, z) in [(gx + 14, 7, 27), (gx + 26, 7, 26), (a0 + 3, 7, 30), (a1 - 4, 7, 44), (c1 - 4, COURT + 1, e0 + 14), (a0 + 3, 7, 52)] {
        k.tree(Tree::Cherry, x, y, z);
    }
    k.tree(Tree::Pine, c1 - 6, COURT + 1, e0 + 26);
    for (x, y, z) in [(gx + 5, 7, 27), (gx + 20, 7, 23), (ux - 5, 7, e0 - 10), (ux - 5, COURT + 1, e0 + 5), (kx - 5, COURT + 1, kz - 15), (kx + 5, COURT + 1, kz - 15)] {
        if k.free(x, y, z) {
            stone_lamp(k, x, y, z);
        }
    }
    let at: Vec<(f32, f32, i16)> = (0..5).map(|i| (i as f32 / 5.0 + k.r.range(-0.06, 0.06), 14.0 + k.r.f32() * 9.0, k.r.int(-6, 6) as i16)).collect();
    k.mover(v(kx as f32 + 0.5, 56.0, kz as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.016 }, super::kit::birds(&at, PLASTER_WHITE));
    k.entry(gx, 0);
    k.storeys = 6;
    k.far([a0 - 1, 0, b0 - 1], [a1 + 2, 7, b1 + 2], 0.03, COBBLE, GRAVEL, false);
    k.far([c0 - 4, 7, e0 - 4], [c1 + 5, COURT, e1 + 5], 0.14, COBBLE, GRAVEL, false);
}

/// Beds for people who sleep in turns, along the `against` side of a room, two cells apart, and what they keep.
fn bunks(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, against: usize) {
    let along_z = against % 2 == 1;
    let n = if along_z { (z1 - z0) / 2 } else { (x1 - x0) / 2 };
    for i in 0..=n {
        let q = i as f32 * 2.0 + 0.5;
        let (x, z) = match against { W => (x0 as f32 + 1.0, z0 as f32 + q), E => (x1 as f32, z0 as f32 + q), N => (x0 as f32 + q, z0 as f32 + 1.0), _ => (x0 as f32 + q, z1 as f32) };
        k.prop(p::BUNK, x, y as f32, z, ((against + 2) % 4) as f32);
    }
    k.place("barracks", (x0, z0, x1, z1), y);
}

/// A plain white house of theirs that stands on something, `tall` storeys of six, each a little smaller than the
/// one under it, with a skirt of tiles between. Its floors are there; its doors and rooms are not.
fn white_house(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, tall: i32, roof: Id) {
    for f in 0..tall {
        let (a0, b0, a1, b1) = (x0 + f, z0 + f, x1 - f, z1 - f);
        let y = y + f * 6;
        for z in b0..=b1 {
            for x in a0..=a1 {
                let (a, b) = (x == a0 || x == a1, z == b0 || z == b1);
                k.put(x, y, z, DARK_OAK);
                let i = if a { z - b0 } else { x - a0 };
                for h in 1..=5 {
                    k.put(x, y + h, z, if !(a || b) { AIR } else if h == 1 { NAMAKO } else if h == 5 { ASHLAR_WHITE } else if (h == 3 || h == 4) && i % 4 == 2 && !(a && b) { KUMIKO } else { PLASTER_WHITE });
                }
            }
        }
        k.fill((a0, y + 6, b0), (a1, y + 6, b1), DARK_OAK);
        if f + 1 < tall {
            for e in 0..=2 {
                for z in b0 - e..=b1 + e {
                    for x in a0 - e..=a1 + e {
                        if (x == a0 - e || x == a1 + e || z == b0 - e || z == b1 + e) && k.free(x, y + 7 - e, z) {
                            let up = if x == a0 - e { E } else if x == a1 + e { W } else if z == b0 - e { S } else { N };
                            k.put(x, y + 7 - e, z, st(roof, shape::STAIR + up as u16));
                        }
                    }
                }
            }
        } else {
            k.roof((a0, b0, a1, b1), y + 6, Roof::Swept, roof, 2);
        }
    }
}

fn giant(k: &mut Work) {
    // the monks say that they only cast the bronze. What they cast it round was already sitting here, in the snow, with its
    // legs crossed; and it was warm. One eye has a lamp in it. Nobody has got the other to open
    k.sheet(92, 9);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (fx, mz) = (cx as f32 + 0.5, 37.0f32);
    let egg = |p: glam::Vec3, at: glam::Vec3, r: glam::Vec3| ((p - at) / r).length() <= 1.0;
    let limb = |p: glam::Vec3, a: glam::Vec3, b: glam::Vec3, r0: f32, r1: f32| { let e = b - a; let t = ((p - a).dot(e) / e.length_squared()).clamp(0.0, 1.0); (p - a - e * t).length() <= r0 + (r1 - r0) * t };
    let head = v(fx, 62.0, mz - 2.0);
    let body = |x: i32, y: i32, z: i32| {
        let p = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
        // (one half is as good as the other)
        let q = v(fx + (p.x - fx).abs(), p.y, p.z);
        y >= 8 && (egg(p, v(fx, 14.0, mz - 8.0), v(26.0, 8.6, 16.0))
            || egg(q, v(fx + 19.0, 14.5, mz - 13.0), v(9.5, 7.6, 10.5))
            || egg(p, v(fx, 32.0, mz), v(14.6, 22.0, 10.8))
            || egg(p, v(fx, 45.0, mz + 0.5), v(18.6, 6.8, 9.0))
            || limb(q, v(fx + 17.0, 44.0, mz), v(fx + 20.0, 28.0, mz - 3.0), 5.6, 5.0)
            || limb(q, v(fx + 20.0, 27.0, mz - 4.0), v(fx + 5.0, 21.0, mz - 18.0), 5.0, 3.4)
            || egg(p, v(fx, 21.0, mz - 19.0), v(8.0, 2.4, 5.0))
            || limb(p, v(fx, 46.0, mz - 0.5), v(fx, 55.0, mz - 1.5), 6.0, 5.4)
            || egg(p, head, v(10.4, 12.6, 10.6))
            || egg(p, v(fx, 74.6, mz), v(6.0, 4.4, 6.0))
            || limb(q, v(fx + 10.4, 66.0, mz), v(fx + 11.0, 54.0, mz - 0.5), 1.7, 2.0))
    };
    // ---- the bronze: green where the rain runs, brown where it does not, and seams where the pourings met
    let skin = |x: i32, y: i32, z: i32| {
        let p = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
        let on_head = y > 52 && (p - head).length() < 15.0;
        let hair = on_head && (y >= 68 || p.z > head.z - 3.5 && y > 57 || y >= 66 && p.z < head.z);
        let fold = !on_head && y > 20 && y < 50 && ((p.x - fx) * 0.72 + p.y).rem_euclid(5.0) < 1.0 && (p.x - fx) < 9.0 || y <= 20 && y > 9 && ((p.x - fx).abs() * 0.4 + p.z * 0.5).rem_euclid(5.0) < 0.9;
        let streak = (x * 7 + z * 5).rem_euclid(13) < 2;
        if hair { if (x + z + y).rem_euclid(2) == 0 { SLATE_ROCK } else { ROOF_BLACK } } else if fold { COPPER } else if streak || (x * 3 + y * 5 + z).rem_euclid(17) < 4 { VERDIGRIS } else { ROOF_PATINA }
    };
    k.hull((0, 8, 0), (w - 1, 80, d - 1), body, skin);
    k.soften((0, 9, 0), (w - 1, 80, d - 1));
    // ---- the flower it sits on, two rows of petals, on a drum of stone
    let round = |x: i32, z: i32| (x as f32 + 0.5 - fx).hypot((z as f32 + 0.5 - mz + 6.0) * 1.06);
    let turn = |x: i32, z: i32| (x as f32 + 0.5 - fx).atan2(z as f32 + 0.5 - mz + 6.0);
    for y in 0..=9 {
        for z in 0..d {
            for x in 0..w {
                let q = round(x, z);
                let petal = |n: f32, off: f32| ((turn(x, z) * n + off).cos()).abs();
                let r = if y < 2 { 29.0 } else if y < 6 { 25.6 + petal(8.0, 0.0) * (y - 1) as f32 * 0.75 } else { 25.0 + petal(8.0, 1.57) * (y - 5) as f32 * 0.8 };
                if q > r {
                    continue;
                }
                let edge = q > r - 1.3;
                let s = if y == 9 { if edge { ROOF_PATINA } else { BRASS } } else if y < 2 { if y == 0 { if edge { STONE_BRICK } else if (x + z) % 2 == 0 { BLACK_MARBLE } else { TILE_SLATE } } else if edge { RUSTIC_GREY } else { AIR } } else if edge || q > 24.2 { if petal(8.0, if y < 6 { 0.0 } else { 1.57 }) > 0.92 { BRASS } else { VERDIGRIS } } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    // ---- the face
    let front = |x: i32, y: i32| (0..d).find(|z| body(x, y, *z)).unwrap_or(30);
    let lit = if k.r.chance(0.5) { 1 } else { -1 };
    for q in [-1i32, 1] {
        for a in 2..=6 {
            let x = cx + q * a;
            let z = front(x, 63);
            // brows; and lids, all but shut
            let brow = 66 + (a == 3 || a == 4 || a == 5) as i32;
            k.put(x, brow, front(x, brow) - 1, st(COPPER, shape::PANEL + S as u16));
            if q == lit {
                k.put(x, 63, z, if a == 4 { LACQUER_BLACK } else { LAMP_WARM });
                k.put(x, 62, front(x, 62), if (3..=5).contains(&a) { LAMP_WARM } else { COPPER });
                k.put(x, 64, front(x, 64) - 1, st(COPPER, shape::SLAB));
                k.put(x, 63, z + 1, AIR);
            } else {
                k.put(x, 62, front(x, 62) - 1, st(BASALT, shape::PANEL + S as u16));
                k.put(x, 63, z - 1, st(COPPER, shape::PANEL + S as u16));
            }
        }
        k.fill((cx + q * 5, 52, front(cx + q * 5, 53)), (cx + q * 5, 52, front(cx + q * 5, 53)), VERDIGRIS);
    }
    let nose = front(cx, 60) as f32;
    k.limb(v(fx, 65.0, nose + 0.9), v(fx, 58.6, nose - 0.6), 0.9, 1.6, ROOF_PATINA);
    for a in -3..=3i32 {
        let z = front(cx + a, 55);
        k.put(cx + a, 55, z - 1, st(COPPER, if a.abs() == 3 { shape::SLAB_TOP } else { shape::CUBE }));
        if a.abs() < 3 {
            k.put(cx + a, 54, front(cx + a, 54) - 1, st(COPPER, shape::SLAB_TOP));
        }
    }
    k.put(cx, 69, front(cx, 69) - 1, GOLD);
    // ---- behind him a leaf of gilt, taller than he is, with a piece gone from it
    let (bx, by) = (if lit > 0 { -1 } else { 1 }, 72.0f32);
    for y in 14..=89 {
        let half = outline(&[(14.0, 9.0), (30.0, 21.0), (50.0, 24.0), (66.0, 20.0), (78.0, 11.0), (89.0, 0.6)], y as f32);
        for x in 0..w {
            let a = (x as f32 + 0.5 - fx).abs();
            let bite = ((x as f32 + 0.5 - fx) - bx as f32 * 17.0).hypot(y as f32 - by) < 7.0 + ((x * 3 + y * 5).rem_euclid(4)) as f32 * 0.6;
            if a > half || bite {
                continue;
            }
            let rim = a > half - 2.0;
            let ring = (v(a, y as f32 - 62.0, 0.0)).length();
            let flame = rim && (y + (a as i32)) % 3 == 0;
            let s = if (15.0..16.6).contains(&ring) || (11.8..12.6).contains(&ring) { GILT } else if rim { if flame { GOLD } else { GILT } } else if (x + y) % 6 == 0 || (x - y).rem_euclid(6) == 0 { BRASS } else if ring < 15.0 { GILT } else { KEEP };
            if s != KEEP {
                for z in [mz as i32 + 13] {
                    if k.free(x, y, z) {
                        k.put(x, y, z, s);
                    }
                }
            }
        }
    }
    for y in [24, 34, 44] {
        for q in [-6, 6] {
            for z in mz as i32 + 6..mz as i32 + 13 {
                if k.c.get(cx + q, y, z) == KEEP {
                    k.put(cx + q, y, z, DARK_LOG);
                }
            }
        }
    }
    // ---- in him. A floor at every ninth step, and the stair goes round what holds him up
    let (sx, sz) = (cx, mz as i32 + 1);
    let floors = [9, 18, 27, 36, 45, 57];
    for f in floors {
        let m = if f == 36 { GRATE } else { DARK_OAK };
        for z in 0..d {
            for x in 0..w {
                if k.c.get(x, f, z) == AIR && body(x, f, z) {
                    k.put(x, f, z, if m == GRATE && (x + z) % 3 != 0 { DARK_OAK } else { m });
                }
            }
        }
    }
    k.fill((cx - 7, 9, sz - 10), (cx + 7, 9, sz + 3), BRASS);
    k.winding((sx, sz), 1, 0, 57, STONE_BRICK, BIO_SPINE);
    for f in floors {
        // (a rail where one could step into the stair from the wrong side)
        for (a, b) in [(-3, -1), (-3, 0), (-3, 1), (3, -1), (3, 0), (3, 1)] {
            k.soft(sx + a, f + 1, sz + b, st(BRASS, shape::FENCE));
        }
    }
    // the hall in the flower: people come in between two petals, and there he is, underneath
    let zf = (0..d).find(|z| k.c.is_solid(cx, 3, *z)).unwrap_or(6);
    for z in zf - 3..=zf + 3 {
        for x in cx - 3..=cx + 3 {
            let post = (x - cx).abs() == 3;
            k.fill((x, 1, z), (x, 6, z), if z < zf { AIR } else if post { DARK_LOG } else { AIR });
            if z >= zf {
                k.put(x, 7, z, DARK_LOG);
            }
            k.put(x, 0, z, STONE_BRICK);
        }
    }
    for x in cx - 2..=cx + 2 {
        k.put(x, 6, zf, st(AWNING_INDIGO, shape::PLATE + S as u16));
        k.put(x, 5, zf, if (x - cx).abs() == 2 { st(AWNING_INDIGO, shape::PLATE + S as u16) } else { AIR });
    }
    for i in 0..16 {
        let a = (i as f32 + 0.5) / 16.0 * std::f32::consts::TAU;
        let (x, z) = ((fx + a.sin() * 15.5) as i32, (mz - 6.0 - a.cos() * 14.5) as i32);
        if (x - sx).abs() < 5 && (z - sz).abs() < 5 {
            continue;
        }
        k.fill((x, 1, z), (x, 8, z), DARK_LOG);
        k.put(x, 1, z, STONE_BRICK);
        if i % 2 == 0 {
            k.put(x, 6, z - 1, st(PAPER_LANTERN, 1));
            k.put(x, 7, z - 1, st(DARK_LOG, shape::BEAM_Z));
        }
    }
    let az = sz - 6;
    k.bench(ST_ALTAR, cx, 1, az, N);
    for q in [-1, 1] {
        k.prop(p::CANDLES, (cx + q * 2) as f32 + 0.5, 1.0, az as f32 + 0.5, 0.0);
        k.prop(p::BRAZIER, (cx + q * 4) as f32 + 0.5, 1.0, az as f32 - 1.0, 0.0);
        for i in 0..3 {
            for j in 0..2 {
                k.prop(p::CUSHION, (cx + q * (2 + j * 2)) as f32 + 0.5, 1.0, az as f32 - 4.0 - i as f32 * 2.0, 2.0);
            }
        }
        // a hundred small ones of him, for a hundred years; and room for the next
        for i in 0..9 {
            let z = 16 + i * 3;
            let x = cx + q * (22 - (i - 4i32).abs() / 2);
            if k.c.get(x, 1, z) == AIR {
                k.put(x, 1, z, RUSTIC_GREY);
                if i < 8 || q < 0 {
                    k.put(x, 2, z, VERDIGRIS);
                    k.put(x, 3, z, st(ROOF_PATINA, shape::POST));
                } else {
                    k.put(x, 2, z, PAPER_LANTERN);
                }
            }
        }
    }
    k.focus(cx, 1, az - 1, N);
    k.place("temple", (cx - 8, 12, cx + 8, az - 1), 1);
    // a red way to him, an iron pot of ash the size of a cart, cloth between the posts, and lamps in rows
    k.floor((cx - 1, zf, cx + 1, az - 1), 0, |_, _| CARPET_RED);
    for z in 15..=17 {
        for x in cx - 1..=cx + 1 {
            k.put(x, 1, z, if (x, z) == (cx, 16) { EMBER } else if x == cx || z == 16 { ASH } else { RIVETED });
        }
    }
    k.smoke(cx, 2, 16);
    for z in (13..az - 1).step_by(4) {
        for q in [-1, 1] {
            for x in [cx + q * 5, cx + q * 9] {
                k.put(x, 8, z, CHAIN);
                k.put(x, 7, z, st(PAPER_LANTERN, 1));
            }
            let m = [AWNING_INDIGO, CARPET_RED, DAMASK_GOLD][(z / 4) as usize % 3];
            k.fill((cx + q * 7, 5, z), (cx + q * 7, 8, z), st(m, shape::PLATE + N as u16));
        }
    }
    k.prop(p::DRUM, cx as f32 + 9.0, 1.0, az as f32 - 2.0, 0.0);
    // his lap: where the monks live, in the warm
    for i in 0..3 {
        for j in 0..2 {
            k.supper(p::LOW_TABLE, cx as f32 + 7.5 + j as f32 * 4.6, 10.0, 21.5 + i as f32 * 3.6, true, p::CUSHION, &[p::NOODLES, p::TEACUP]);
            k.prop(p::COT, cx as f32 - 6.5 - j as f32 * 4.0, 10.0, 21.0 + i as f32 * 3.2, 1.0);
        }
        k.prop(p::TRUNK, cx as f32 - 15.4, 10.0, 21.0 + i as f32 * 3.2, 1.0);
    }
    k.place("messhall", (cx + 5, 19, cx + 15, 32), 10);
    k.place("dorm", (cx - 15, 19, cx - 5, 32), 10);
    k.room_from("kitchen", (cx - 4, 16, cx + 4, 22), 10, 15, &[(cx, 23)]);
    k.floor((cx - 4, 16, cx + 4, 22), 9, |_, _| BRASS);
    // his belly: the sutras. A door in the front of it, and one is standing in his hands
    k.flight((cx - 1, 19, sz - 5), N, 3, 3, DARK_OAK, DARK_OAK);
    k.room_from("library", (cx + 3, sz - 8, cx + 10, sz - 3), 19, 27, &[(cx + 3, sz - 3)]);
    k.room_from("study", (cx - 10, sz - 8, cx - 3, sz - 3), 19, 27, &[(cx - 3, sz - 3)]);
    for z in 12..sz - 7 {
        for x in cx - 1..=cx + 1 {
            k.fill((x, 22, z), (x, 25, z), if z < 14 && (x - cx).abs() == 5 { ROOF_PATINA } else { AIR });
            if k.c.get(x, 21, z) == AIR || z > 24 {
                k.put(x, 21, z, if z > 24 { DARK_OAK } else { BRASS });
            }
        }
    }
    for z in 14..=23 {
        for x in cx - 6..=cx + 6 {
            if body(x, 21, z) && !body(x, 24, z) {
                k.put(x, 21, z, if (x + z) % 5 == 0 { VERDIGRIS } else { ROOF_PATINA });
                k.fill((x, 22, z), (x, 24, z), AIR);
                if DIR.iter().any(|(a, b)| !body(x + a, 21, z + b)) {
                    k.put(x, 22, z, st(BRASS, shape::FENCE));
                }
            }
        }
    }
    k.prop(p::BENCH, cx as f32 - 2.6, 22.0, 19.5, 1.0);
    k.prop(p::BRAZIER, cx as f32 + 3.6, 22.0, 19.5, 0.0);
    k.place("shrine", (cx - 4, 16, cx + 4, 21), 22);
    // under his ribs: where the castings are mended from inside. The hammers are muffled
    k.room_from("workshop", (cx - 11, sz - 8, cx + 11, sz - 4), 28, 36, &[(cx - 3, sz - 3), (cx + 3, sz - 3)]);
    k.room_from("smithy", (cx - 9, sz + 4, cx + 9, sz + 7), 28, 36, &[(cx + 3, sz + 3)]);
    // ---- and here the bronze is thin. Behind the grating is what it was poured round
    let y = 36;
    for z in 0..d {
        for x in 0..w {
            for yy in y + 1..=y + 7 {
                if k.c.get(x, yy, z) == AIR && DIR.iter().any(|(a, b)| k.c.is_solid(x + a, yy, z + b)) && body(x, yy, z) && (z - sz).abs() > 3 {
                    k.put(x, yy, z, if (x + z) % 5 == 0 { BIO_BONE } else if yy % 3 == 0 { BIO_VEIN } else { BIO_SINEW });
                }
            }
        }
    }
    let mut heart = vec![([0, 4, 0], CHAIN), ([0, 5, 0], CHAIN)];
    for x in -2..=2i16 {
        for yy in -3..=3i16 {
            for z in -2..=2i16 {
                if (v(x as f32 / 2.5, yy as f32 / 3.4, z as f32 / 2.4)).length() <= 1.0 {
                    heart.push(([x, yy, z], if (x + yy + z) % 3 == 0 { BIO_VEIN } else { BIO_FLESH }));
                }
            }
        }
    }
    k.mover(v(fx, 41.0, sz as f32 - 7.4), Motion::Swing { axis: 2, far: 0.06, every: 2.6, late: 0.0 }, heart);
    k.about(fx - 0.5, sz as f32 - 7.9, 2.9, 16, 0.0, |c, x, z, _| c.soft(x, y + 1, z, st(BRASS, shape::FENCE)));
    for q in [-1, 1] {
        k.prop(p::CUSHION, (cx + q * 4) as f32 + 0.5, y as f32 + 1.0, sz as f32 - 2.5, if q < 0 { 1.0 } else { 3.0 });
        for h in 0..3 {
            k.put(cx + q * 4, y + 6 + h, sz - 5, if h == 0 { st(PAPER_LANTERN, 1) } else { CHAIN });
        }
        k.put(cx + q * 8, y + 2, sz - 3, st(LANTERN, 0));
        k.put(cx + q * 8, y + 1, sz - 3, st(BRASS, shape::POST));
    }
    k.bench(ST_LECTERN, cx + 5, y + 1, sz - 2, W);
    k.place("shrine", (cx - 8, sz - 5, cx + 8, sz - 3), y + 1);
    // his shoulders: cells
    for q in [-1, 1] {
        for i in 0..2 {
            let x = cx + q * (6 + i * 5);
            for z in sz - 5..=sz + 5 {
                for yy in 46..=50 {
                    if k.c.get(x, yy, z) == AIR {
                        k.put(x, yy, z, if (z - sz).abs() <= 1 && yy < 48 { AIR } else { BATTEN_DARK });
                    }
                }
            }
            k.prop(p::COT, (x + q * 2) as f32 + 0.5, 46.0, sz as f32 - 2.4, 0.0);
            k.prop(p::CANDLES, (x + q * 3) as f32 + 0.5, 46.0, sz as f32 + 2.4, 0.0);
            k.place("monkcell", ((x + q).min(x + q * 4), sz - 4, (x + q).max(x + q * 4), sz + 4), 46);
        }
    }
    // ---- his head: a lamp behind the one eye, and somebody to trim it. The other is only bronze, from this side too
    let ez = front(cx + lit * 4, 63) + 3;
    k.prop(p::TELESCOPE, (cx + lit * 6) as f32 + 0.5, 58.0, ez as f32 + 2.4, 0.0);
    k.put(cx + lit * 4, 62, ez - 1, st(LANTERN, 0));
    k.put(cx + lit * 4, 61, ez - 1, st(BRASS, shape::POST));
    k.put(cx + lit * 4, 60, ez - 1, st(BRASS, shape::POST));
    k.put(cx + lit * 4, 59, ez - 1, st(BRASS, shape::POST));
    k.put(cx + lit * 4, 58, ez - 1, BRASS);
    k.fill((cx + lit * 2, 58, ez + 1), (cx + lit * 2, 59, ez + 1), st(DARK_OAK, shape::POST));
    k.prop(p::COT, (cx - lit * 5) as f32 + 0.5, 58.0, sz as f32 - 1.4, 0.0);
    k.prop(p::STOOL, (cx + lit * 2) as f32 + 0.5, 58.0, ez as f32 + 2.6, 0.0);
    k.prop(p::BOOK_STACK, (cx - lit * 6) as f32 + 0.5, 58.0, sz as f32 + 1.6, 0.0);
    k.prop(p::SPECIMEN, (cx - lit * 4) as f32 + 0.5, 58.0, ez as f32 + 1.4, 0.0);
    k.place("keeper", (cx - 6, ez, cx + 6, sz - 3), 58);
    k.gear(v((cx + lit * 4) as f32 + 0.5, 62.4, ez as f32 + 0.6), 1, 2, 0.05, BRASS, COPPER);
    for f in [9, 18, 27, 36, 45, 57] {
        for (a, b) in [(-6, -6), (6, -6), (-5, 5), (5, 5)] {
            let (x, z) = (cx + a, sz + b);
            let up = (f + 3..f + 9).rev().find(|y| k.c.get(x, *y, z) == AIR && k.c.is_solid(x, y + 1, z));
            if let Some(y) = up {
                k.put(x, y, z, st(PAPER_LANTERN, 1));
            }
        }
    }
    // ---- round about: stone, incense, two of his attendants, and pines
    for z in 0..d {
        for x in 0..w {
            if round(x, z) > 28.0 && round(x, z) <= 33.0 && k.c.get(x, 0, z) == KEEP {
                k.put(x, 0, z, if (x + z) % 7 == 0 { MOSS_ROCK } else { GRAVEL });
            }
        }
    }
    k.floor((cx - 3, 0, cx + 3, zf), 0, |x, _| if (x - cx).abs() == 3 { GRAVEL } else { STONE_BRICK });
    for q in [-1, 1] {
        stone_lamp(k, cx + q * 6, 1, 2);
        stone_lamp(k, cx + q * 14, 1, 4);
        fox(k, v((cx + q * 9) as f32 + 0.5, 1.0, 3.2), N, 0.9, ASHLAR_GREY);
        k.tree(Tree::Pine, cx + q * 29, 1, 5);
        k.tree(Tree::Pine, cx + q * 28, 1, d - 5);
        k.prop(p::BENCH, (cx + q * 24) as f32 + 0.5, 1.0, 7.5, 2.0);
    }
    k.smoke(cx, 2, 3);
    k.entry(cx, 0);
    k.storeys = 7;
    k.far([cx - 28, 0, 3], [cx + 29, 9, d - 6], 0.0, VERDIGRIS, BRASS, false);
    k.far([cx - 26, 9, mz as i32 - 23], [cx + 27, 22, mz as i32 + 8], 0.3, ROOF_PATINA, ROOF_PATINA, false);
    k.far([cx - 18, 20, mz as i32 - 10], [cx + 19, 51, mz as i32 + 10], 0.1, ROOF_PATINA, ROOF_PATINA, false);
    k.far([cx - 10, 50, mz as i32 - 12], [cx + 11, 78, mz as i32 + 9], 0.2, ROOF_PATINA, ROOF_BLACK, false);
    k.far([cx - 22, 20, mz as i32 + 13], [cx + 23, 86, mz as i32 + 14], 0.5, GILT, GILT, false);
}

/// A bell on four legs, for whoever sees smoke first: the middle of it, how high the platform is, the tiles of its hat. With
/// a ladder up the back.
fn fire_bell(k: &mut Work, (cx, cz): (i32, i32), high: i32, roof: Id) {
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.fill((cx + a * 2, 1, cz + b * 2), (cx + a * 2, 2, cz + b * 2), st(DARK_LOG, shape::POST));
        for y in 3..=high + 4 {
            let e = if y < high { 2 } else { 1 };
            k.put(cx + a * e, y, cz + b * e, st(DARK_LOG, shape::POST));
        }
    }
    for y in (4..high).step_by(4) {
        for t in -1..=1 {
            k.put(cx + t, y, cz - 2, st(DARK_LOG, shape::BEAM_X));
            k.put(cx - 2, y, cz + t, st(DARK_LOG, shape::BEAM_Z));
            k.put(cx + 2, y, cz + t, st(DARK_LOG, shape::BEAM_Z));
        }
    }
    k.floor((cx - 2, cz - 2, cx + 2, cz + 2), high, |_, _| DARK_OAK);
    for (a, b) in [(-1, 0), (1, 0), (0, -1)] {
        k.put(cx + a, high + 1, cz + b, st(RED_LACQUER, shape::PLATE + if a < 0 { W } else if a > 0 { E } else { N } as u16));
    }
    k.fill((cx, 1, cz + 2), (cx, high, cz + 2), st(DARK_LOG, shape::POST));
    k.fill((cx, high, cz + 2), (cx, high, cz + 2), DARK_OAK);
    k.ladder(cx, cz + 1, 1, high, S);
    k.cone(cx as f32, high + 5, cz as f32, 3.2, 3, 0.0, roof, Some(st(GILT, shape::POST)));
    k.mover(v(cx as f32 + 0.5, high as f32 + 4.6, cz as f32 - 0.5), Motion::Swing { axis: 0, far: 0.05, every: 3.6, late: 0.0 }, vec![([0, 0, 0], st(VERDIGRIS, shape::POST)), ([0, -1, 0], VERDIGRIS), ([0, -2, 0], st(VERDIGRIS, shape::SLAB_TOP))]);
    k.place("guardpost", (cx - 1, cz - 1, cx + 1, cz + 1), high + 1);
}
/// What they stop people with who have to be stopped alive: long poles in a rack, a fork, a rake and a thing with hooks.
fn catchers(k: &mut Work, x: i32, z: i32, n: i32) {
    for i in 0..=n * 2 {
        k.put(x, 1, z + i, st(DARK_LOG, if i % 2 == 0 { shape::POST } else { shape::BEAM_Z }));
        k.put(x, 2, z + i, st(DARK_LOG, if i % 2 == 0 { shape::POST } else { shape::BEAM_Z }));
        if i % 2 == 1 {
            k.fill((x, 3, z + i), (x, 4, z + i), st(TEAK, shape::THIN));
            k.put(x, 5, z + i, st(IRON, [shape::BEAM_Z, shape::PANE, shape::FENCE][(i / 2) as usize % 3]));
        }
    }
}

fn helmet(k: &mut Work) {
    // the helmet was found first, when they dug the holes for the gateposts. They stopped digging when it was plain that it was
    // on somebody
    let big = k.w > 26;
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let tile = k.pick(&[ROOF_BLACK, ROOF_ASH, ROOF_BLACK]);
    let (g0, g1, h0, h1, lid) = if big { (4, w - 5, 8, 18, 7) } else { (3, w - 4, 5, 13, 6) };
    let cz = (h0 + h1) / 2;
    let (ax, az, hi) = if big { (8.6f32, 7.4f32, 10.5f32) } else { (6.4, 5.4, 9.4) };
    k.sheet(lid + hi as i32 + 16, 6);
    let iron = if k.o.tier >= 3 { LACQUER_BLACK } else { k.pick(&[CLAD_BLACK, BASALT, STEEL_DARK]) };
    let lace = k.pick(&[RED_LACQUER, RED_LACQUER, GLAZED_LAPIS, SIDING_GREEN]);
    let gold = if k.o.tier >= 2 { GILT } else { BRASS };
    let half = if big { 2 } else { 1 };
    // ---- the gatehouse, which is what they built round it: white over grey, and a hole to go through
    k.floor((0, 0, w - 1, h0), 0, |x, z| if (x - cx).abs() <= half { STONE_BRICK } else if (x * 5 + z * 3) % 9 < 3 { MOSSY_COBBLE } else { GRAVEL });
    for z in h0..=h1 {
        for x in g0..=g1 {
            let (a, b) = (x == g0 || x == g1, z == h0 || z == h1);
            let along = if a { z - h0 } else { (x - cx).abs() - half - 1 };
            k.put(x, 0, z, STONE_BRICK);
            for y in 1..lid {
                let s = if !(a || b) { AIR } else if a && b || along % 4 == 0 { DARK_LOG } else if y == 1 { RUSTIC_GREY } else if y == 2 { NAMAKO } else if y == lid - 1 { BATTEN_DARK } else if y == 4 && along % 4 == 2 { KUMIKO } else { PLASTER_WHITE };
                k.put(x, y, z, s);
            }
            k.put(x, lid, z, DARK_OAK);
        }
    }
    for z in h0..=h1 {
        for a in -half - 1..=half + 1 {
            let post = a.abs() == half + 1;
            for y in 1..lid {
                k.put(cx + a, y, z, if !post { AIR } else if (z - h0) % 5 == 0 { DARK_LOG } else if y < 3 { NAMAKO } else { PLASTER_WHITE });
            }
        }
    }
    // the leaves of the gate, folded back, and a beam that would take six people to lift
    for q in [-1, 1] {
        for z in h0 + 1..=h0 + half + 1 {
            for y in 1..lid - 1 {
                k.put(cx + q * half, y, z, st(if y % 3 == 1 { RIVETED } else { BATTEN_TAR }, shape::PLATE + if q < 0 { W } else { E } as u16));
            }
        }
        k.fill((cx + q * (half + 1), 1, h0 - 1), (cx + q * (half + 1), lid - 1, h0 - 1), if big { DARK_LOG } else { st(DARK_LOG, shape::POST) });
    }
    k.fill((cx - half - 1, lid - 1, h0), (cx + half + 1, lid - 1, h0), DARK_LOG);
    // ---- the helmet: a bowl of plates, and a floor in the bowl
    let turn = |x: i32, z: i32| ((x - cx) as f32).atan2((cz - z) as f32) / std::f32::consts::TAU;
    let base = lid + 1;
    k.hull((cx - 9, base, cz - 8), (cx + 9, base + hi as i32, cz + 8), |x, y, z| y >= base && (((x - cx) as f32 / ax).powi(2) + ((z - cz) as f32 / az).powi(2) + ((y - base) as f32 / hi).powi(2)) <= 1.0, |x, y, z| {
        let rib = (turn(x, z) * 16.0 + 0.5).rem_euclid(1.0);
        if y == base { gold } else if (rib - 0.5).abs() < 0.13 { STEEL } else { iron }
    });
    k.soften((cx - 10, base + 1, cz - 9), (cx + 10, base + hi as i32 + 1, cz + 9));
    k.floor((cx - ax as i32 + 1, cz - az as i32 + 1, cx + ax as i32 - 1, cz + az as i32 - 1), lid, |_, _| DARK_OAK);
    let tip = base + hi as i32;
    k.disc(cx as f32, cz as f32, 1.4, tip, gold);
    k.put(cx, tip + 1, cz, st(gold, shape::POST));
    // the guard for the neck, in five skirts laced one to the next: that is the roof
    let e = |x: i32, z: i32| ((x - cx) as f32).hypot((z - cz) as f32 * ax / az);
    let (e0, step, rows) = (ax - 0.8, if big { 1.75f32 } else { 1.5 }, if big { 5 } else { 4 });
    let open = |x: i32, z: i32| turn(x, z).abs() < 0.155;
    for i in 0..rows {
        let (a, y) = (e0 + i as f32 * step, base as f32 + 2.6 - i as f32 * 1.05);
        for (edge, m) in [(false, if i % 2 == 0 { lace } else { iron }), (true, gold)] {
            k.drape((0, 0, w - 1, d - 1), m, |x, z| {
                let q = e(x, z);
                (q > a && q <= a + step && (q > a + step - 0.62) == edge && !open(x, z)).then(|| y - (q - a) * 0.5)
            });
        }
    }
    // where the face would be the roof is only boards, under a peak
    for z in 0..=h1 {
        for x in g0..=g1 {
            if open(x, z) && k.c.get(x, lid + 1, z) == KEEP && z >= h0 {
                k.put(x, lid + 1, z, st(tile, shape::SLAB));
            }
        }
    }
    for (edge, m) in [(false, iron), (true, gold)] {
        let long = if big { 4.4 } else { 3.2 };
        k.drape((0, 0, w - 1, cz), m, |x, z| {
            let q = e(x, z);
            (q > ax - 0.6 && q <= ax + long && (q > ax + long - 0.8) == edge && turn(x, z).abs() < 0.19).then(|| base as f32 + 1.8 - (q - ax) * 0.55)
        });
    }
    // two flaps turned back on either side of the face, with the mark of the house on them
    let (fx, fz) = (ax as i32 + 1, cz - az as i32 + if big { 0 } else { 0 });
    for q in [-1, 1] {
        for a in 0..=4 {
            for y in 0..=5 {
                let edge = a == 0 || a == 4 || y == 0 || y == 5;
                let mark = a == 2 && (2..=3).contains(&y);
                if (a == 4 || a == 0) && y == 5 {
                    continue;
                }
                k.put(cx + q * (fx + a), lid - 1 + y, fz - 1 - (a == 4) as i32, if edge || mark { gold } else { lace });
            }
        }
    }
    // and the horns, with what the watch is known by between them
    let zz = cz - az as i32 - 1;
    if big { k.badge((cx, base + 2, zz), 1, false); } else { k.shield((cx, base + 1, zz), if lace == RED_LACQUER { LACQUER_BLACK } else { RED_LACQUER }, GLAZED_LAPIS, gold) }
    for y in base + 1..base + 13 {
        for x in cx - 6..=cx + 6 {
            if !k.free(x, y, zz) {
                let back = (zz + 1..cz).find(|z| !k.free(x, y, *z)).unwrap_or(zz + 1);
                k.fill((x, y, zz + 1), (x, y, back), iron);
            }
        }
    }
    let s = if big { 1.0f32 } else { 0.74 };
    let mut horns: Vec<Lump> = vec![];
    for q in [-1.0f32, 1.0] {
        let p = |a: f32, y: f32, o: f32| v(cx as f32 + 0.5 + q * a * s, base as f32 + 1.0 + y * s, zz as f32 + 0.4 - o);
        horns.extend(lumps(&[(p(1.0, 0.2, 0.4), 0.8 * s), (p(4.8, 1.6, 0.9), 1.0 * s), (p(7.6, 5.4, 0.9), 1.15 * s), (p(8.6, 11.0, 0.5), 1.05 * s), (p(7.4, 17.0, 0.0), 0.3)], if k.o.tier >= 3 { GOLD } else { gold }));
    }
    k.model(&horns, 0.2);
    // under the peak, two lights: somebody is awake
    for q in [-1, 1] {
        for a in if big { vec![half + 3, half + 4, half + 5] } else { vec![half + 3, half + 4] } {
            for y in if big { vec![3, 4] } else { vec![3] } {
                k.put(cx + q * a, y, h0, LAMP_WARM);
                k.put(cx + q * a, y, h0 - 1, st(KUMIKO, shape::PLATE + S as u16));
            }
        }
        // two lanterns as long as a child, hung from the edge of it
        let x = cx + q * (half + 2);
        for y in if big { lid - 4..=lid - 2 } else { lid - 3..=lid - 2 } {
            k.put(x, y, h0 - 2, PAPER_LANTERN);
        }
        k.put(x, lid - 1, h0 - 2, st(LACQUER_BLACK, shape::SLAB));
        k.put(x, if big { lid - 5 } else { lid - 4 }, h0 - 2, st(LACQUER_BLACK, shape::SLAB_TOP));
        stone_lamp(k, cx + q * (half + 3), 1, 1);
    }
    // ---- on the right the one who asks who goes there; on the left the ones who are asleep; over both, what they put on
    let (rx, lx) = (cx + half + 2, cx - half - 2);
    k.fill((rx - 1, 2, cz - 1), (rx - 1, 3, cz + 1), AIR);
    k.bench(ST_GUARD, rx, 1, cz, E);
    k.prop(p::LOW_TABLE, g1 as f32 - 1.6, 1.0, h0 as f32 + 2.6, 1.0);
    k.prop(p::TEAPOT, g1 as f32 - 1.6, 1.4, h0 as f32 + 2.6, 0.0);
    k.prop(p::CUSHION, g1 as f32 - 3.0, 1.0, h0 as f32 + 2.6, 1.0);
    k.prop(p::CUSHION, rx as f32 + 1.6, 1.0, cz as f32 + 0.5, 3.0);
    k.prop(p::FILES, g1 as f32 - 0.5, 1.0, h1 as f32 - 1.0, 3.0);
    k.prop(p::WEAPON_RACK, g1 as f32 - 2.6, 1.0, h1 as f32 - 0.2, 0.0);
    k.prop(p::WATCH_ORDERS, g1 as f32 - 0.1, 2.4, cz as f32 + 0.5, 3.0);
    k.door(rx - 1, 1, h1 - 2, E, DOOR_SHOJI);
    k.door(lx + 1, 1, h1 - 2, W, DOOR_SHOJI);
    k.floor((g0 + 1, h0 + 1, lx, h1 - 1), 0, |_, _| TATAMI);
    k.place("police", (rx, h0 + 1, g1 - 1, h1 - 1), 1);
    if big {
        k.flight((lx - 1, 1, h1 - 2), N, lid, 1, DARK_OAK, DARK_OAK);
        for i in 0..4 {
            k.prop(if k.o.tier < 3 { p::FUTON } else { p::SILK_FUTON }, g0 as f32 + 2.0 + i as f32 * 1.7 - if i > 1 { 3.4 } else { 0.0 }, 1.0, if i > 1 { h1 as f32 - 1.0 } else { h0 as f32 + 2.2 }, if i > 1 { 0.0 } else { 2.0 });
        }
        k.prop(p::HIBACHI, lx as f32 - 3.0, 1.0, cz as f32 + 0.5, 0.0);
    } else {
        k.ladder(lx, h1 - 4, 1, lid, E);
        k.prop(p::FUTON, g0 as f32 + 1.6, 1.0, h0 as f32 + 2.2, 2.0);
        k.prop(p::FUTON, g0 as f32 + 1.6, 1.0, h1 as f32 - 1.0, 0.0);
    }
    k.prop(p::SNOW_CLOAK, g0 as f32 + 1.1, 2.0, cz as f32 + 0.5, 1.0);
    k.place("barracks", (g0 + 1, h0 + 1, lx, h1 - 1), 1);
    k.brink((cx - ax as i32, cz - az as i32, cx + ax as i32, cz + az as i32), lid, st(DARK_OAK, shape::FENCE));
    for (i, (a, b)) in [(3.4f32, 0.0f32), (0.0, 3.6), (3.0, 3.0), (-1.0, 3.8)].into_iter().enumerate() {
        let r = if big { 1.35 } else { 0.86 };
        k.prop(if i % 2 == 0 { p::ARMOUR } else { p::WEAPON_RACK }, cx as f32 + 0.5 + a * r, lid as f32 + 1.0, cz as f32 + 0.5 + b * r, if a > b { 3.0 } else { 0.0 });
    }
    k.put(cx, lid + 5, cz, st(PAPER_LANTERN, 1));
    k.place("armoury", (cx - 3, cz - 3, cx + 4, cz + 3), lid + 1);
    for (x, z) in [(lx - 2, cz), (rx + 2, cz)] {
        k.put(x, lid - 1, z, st(PAPER_LANTERN, 1));
    }
    if big { yard_of_helmet(k, (g0, h1, g1), tile, lace) } else {
        // ---- behind it a scrap of yard, two doors of bars, a bell on a post
        k.floor((1, h1 + 1, w - 2, d - 1), 0, |x, z| if (x + z * 2) % 5 == 0 { GRAVEL } else { SALT_CRUST });
        k.fill((g0, 1, d - 1), (g1, 4, d - 1), BATTEN_DARK);
        for x in [g0, g1 - 7] {
            k.fill((x, 1, d - 5), (x, 4, d - 1), BATTEN_DARK);
        }
        k.fill((g1, 1, d - 5), (g1, 4, d - 1), BATTEN_DARK);
        k.cells((g1 - 6, d - 5, g1 - 1, d - 2), (1, 5), N, 2, BATTEN_DARK);
        k.fill((g0, 1, d - 5), (g1 - 8, 4, d - 1), AIR);
        k.roof((g1 - 7, d - 5, g1, d - 1), 5, Roof::Shed, tile, 1);
        k.fill((g1 - 7, 5, d - 5), (g1, 5, d - 1), DARK_LOG);
        fire_bell(k, (g0 + 2, d - 4), 9, tile);
        catchers(k, g0 + 6, d - 4, 1);
    }
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([g0, 0, h0], [g1 + 1, lid, h1 + 1], 0.0, PLASTER_WHITE, tile, true);
    k.far([cx - ax as i32 - 7, lid, cz - 8], [cx + ax as i32 + 8, lid + 4, cz + 9], 0.5, lace, iron, false);
    k.far([cx - ax as i32, lid + 2, cz - az as i32], [cx + ax as i32 + 1, tip + 1, cz + az as i32 + 1], 0.45, iron, iron, false);
}

/// Behind the large one: sand that is raked every morning, and a straw mat in the middle of it to kneel on.
fn yard_of_helmet(k: &mut Work, (g0, h1, g1): (i32, i32, i32), tile: Id, lace: Id) {
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (y0, b0) = (h1 + 1, d - 12);
    k.floor((2, y0, w - 3, d - 2), 0, |x, z| if (x - cx).abs() <= 1 && z < b0 - 5 { STONE_BRICK } else if z % 3 == 0 { GRAVEL } else { SALT_CRUST });
    for (a, b) in [((2, h1 - 1), (2, d - 2)), ((w - 3, h1 - 1), (w - 3, d - 2)), ((2, d - 2), (w - 3, d - 2))] {
        parapet(k, a, b, 1, tile);
    }
    // ---- the hall at the back of it, open in front: from there one is looked down on
    let (a0, a1, z1) = (5, w - 6, d - 4);
    k.fill((a0 - 1, 0, b0 - 2), (a1 + 1, 1, z1 + 1), DARK_OAK);
    k.fill((a0 - 1, 1, b0 - 3), (a1 + 1, 1, b0 - 3), st(DARK_OAK, shape::STAIR + S as u16));
    k.floor((a0, b0, a1, z1), 1, |_, _| TATAMI);
    for z in b0..=z1 {
        for x in a0..=a1 {
            let (a, b) = (x == a0 || x == a1, z == z1);
            let inner = x == a0 + 9 || x == a1 - 9;
            for y in 2..=6 {
                let post = (x - a0) % 9 == 0 && (z == b0 || b);
                k.put(x, y, z, if post || y == 6 && (a || b || z == b0) { DARK_LOG } else if a || b || inner { if y == 2 { BATTEN_DARK } else if y == 4 && (x + z) % 4 == 1 && !inner { KUMIKO } else { PLASTER_WHITE } } else { AIR });
            }
        }
    }
    k.fill((a0, 7, b0), (a1, 7, z1), DARK_OAK);
    k.roof((a0 - 1, b0 - 2, a1 + 1, z1), 7, Roof::Swept, tile, 1);
    for x in (a0 - 1..=a1 + 1).step_by(6) {
        k.fill((x, 2, b0 - 2), (x, 6, b0 - 2), st(DARK_LOG, shape::POST));
    }
    // the one who decides, a screen behind him, a clerk to either hand; and on the step a pen for writing one's name with
    k.prop(p::BYOBU, cx as f32 + 0.5, 2.0, z1 as f32 - 0.2, 0.0);
    k.prop(p::ZAISU, cx as f32 + 0.5, 2.0, z1 as f32 - 1.8, 0.0);
    k.prop(p::LOW_TABLE, cx as f32 + 0.5, 2.0, z1 as f32 - 3.2, 0.0);
    k.prop(p::LEDGER, cx as f32 + 0.2, 2.4, z1 as f32 - 3.2, 0.0);
    k.bench(ST_DESK, cx - 3, 2, b0 + 3, E);
    k.bench(ST_DESK, cx + 3, 2, b0 + 3, W);
    for q in [-1, 1] {
        k.put(cx + q * 3, 6, b0 + 5, st(PAPER_LANTERN, 1));
        k.put(cx + q * 4, 5, b0 - 2, st(PAPER_LANTERN, 1));
        k.fill((cx + q * 2, 1, b0 - 5), (cx + q * 2, 1, b0 - 5), st(lace, shape::SLAB));
    }
    k.place("court", (a0 + 10, b0, a1 - 10, z1 - 1), 2);
    k.floor((cx - 1, b0 - 7, cx + 1, b0 - 6), 0, |_, _| REED_MAT);
    k.prop(p::CUSHION, cx as f32 + 0.5, 1.0, b0 as f32 - 6.0, 2.0);
    k.focus(cx, 1, b0 - 7, S);
    // to the left of him the ones he has decided about
    k.cells((a0 + 1, b0 + 2, a0 + 8, z1 - 1), (2, 7), N, 3, BATTEN_DARK);
    k.fill((a1 - 8, 2, b0 + 1), (a1 - 8, 2, b0 + 1), AIR);
    for x in a1 - 8..a1 {
        k.fill((x, 2, b0), (x, 5, b0), if x == a1 - 5 { AIR } else if (x - a1) % 2 == 0 { SHOJI } else { DARK_OAK });
    }
    k.door(a1 - 5, 2, b0, N, DOOR_SHOJI);
    k.fill((a1 - 5, 4, b0), (a1 - 5, 5, b0), SHOJI);
    k.room("office", (a1 - 8, b0 + 1, a1 - 1, z1 - 1), 2, 7);
    // ---- in the yard: the bell, the poles, a tree that is let grow as it likes
    fire_bell(k, (w - 8, y0 + 4), 15, tile);
    catchers(k, 4, y0 + 3, 3);
    k.prop(p::TARGET, 6.0, 1.0, b0 as f32 - 4.4, 0.4);
    k.tree(Tree::Cherry, g0 + 6, 1, y0 + 3);
    k.prop(p::BENCH, cx as f32 + 6.0, 1.0, b0 as f32 - 4.4, 3.4);
    stone_lamp(k, cx - 4, 1, y0 + 1);
    stone_lamp(k, cx + 4, 1, y0 + 1);
    let _ = g1;
    k.far([a0 - 1, 0, b0 - 2], [a1 + 2, 7, z1 + 1], 0.0, PLASTER_WHITE, tile, true);
    k.far([a0 - 2, 7, b0 - 3], [a1 + 3, 13, z1 + 2], 0.8, tile, tile, false);
    k.far([w - 11, 0, y0 + 2], [w - 5, 22, y0 + 7], 0.5, DARK_LOG, tile, false);
}

/// A gallery on legs, open below, with paper windows and a roof of its own: along x or z, from one end of its middle line to
/// the other, two and a half to either side, the floor of it at `y`.
fn gallery(k: &mut Work, a: (i32, i32), b: (i32, i32), y: i32, lace: Id, tile: Id) {
    let along_x = a.1 == b.1;
    let q = if along_x { (a.0.min(b.0), a.1 - 3, a.0.max(b.0), a.1 + 3) } else { (a.0 - 3, a.1.min(b.1), a.0 + 3, a.1.max(b.1)) };
    for z in q.1..=q.3 {
        for x in q.0..=q.2 {
            let (i, o) = if along_x { (x - q.0, (z - a.1).abs()) } else { (z - q.1, (x - a.0).abs()) };
            k.put(x, y, z, DARK_OAK);
            let post = o == 3 && i % 4 == 0;
            if post {
                k.fill((x, 1, z), (x, y - 1, z), lace);
                k.put(x, 1, z, STONE_BRICK);
            }
            for h in 1..=4 {
                k.put(x, y + h, z, if post { lace } else if o == 3 { if h == 1 { BATTEN_DARK } else if h == 4 { lace } else { SHOJI } } else { AIR });
            }
            if o == 3 && !post {
                k.put(x, y - 1, z, st(lace, if along_x { shape::BEAM_X } else { shape::BEAM_Z }));
            }
        }
    }
    k.fill((q.0, y + 5, q.1), (q.2, y + 5, q.3), DARK_OAK);
    k.roof(q, y + 5, Roof::Gable, tile, 1);
}
/// A bird of gilt that turns on the end of a roof to look where the weather is coming from.
fn phoenix(m: Id) -> Vec<([i16; 3], State)> {
    let l = |a: (f32, f32, f32), b: (f32, f32, f32), r: f32, q: f32| Lump::limb(v(a.0, a.1, a.2), v(b.0, b.1, b.2), r, q, m);
    let mut v0 = vec![l((0.5, 0.0, 0.5), (0.5, 1.4, 0.5), 0.35, 0.4), Lump::egg(v(0.5, 2.6, 0.5), v(0.9, 1.0, 1.4), m), l((0.5, 3.2, -0.4), (0.5, 4.8, -0.9), 0.55, 0.45), l((0.5, 4.9, -0.9), (0.5, 4.7, -2.0), 0.5, 0.2)];
    for q in [-1.0f32, 1.0] {
        v0.push(l((0.5 + q * 0.5, 3.0, 0.4), (0.5 + q * 3.0, 5.2, 0.8), 0.7, 0.45));
        v0.push(l((0.5 + q * 3.0, 5.2, 0.8), (0.5 + q * 3.6, 3.6, 1.0), 0.45, 0.3));
    }
    for t in [-0.8f32, 0.0, 0.8] {
        v0.extend(lumps(&[(v(0.5 + t * 0.4, 2.8, 1.6), 0.5), (v(0.5 + t, 4.6, 3.0), 0.5), (v(0.5 + t * 1.6, 6.6, 3.2), 0.3)], m));
    }
    super::kit::cast_model(&v0, 0.4)
}

fn petitions(k: &mut Work) {
    // every petition is answered. It has to be handed in at the gate in the proper form. Some have been answered the day before
    k.sheet(54, 6);
    k.family(3);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 33);
    let tile = k.pick(&[ROOF_BLACK, ROOF_BLACK, ROOF_PATINA, ROOF_ASH]);
    let lace = if k.o.tier >= 3 { RED_LACQUER } else { k.pick(&[RED_LACQUER, DARK_LOG]) };
    let gold = if k.o.tier >= 3 { GOLD } else { BRASS };
    // ---- sand, raked; a paved way; water to be reflected in, and a bridge over the water
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z > 38 { MOSS } else if (x - cx).abs() <= 2 { STONE_BRICK } else if (x - cx).abs() == 3 { GRAVEL } else if z % 3 == 0 { GRAVEL } else { SALT_CRUST });
    k.fill((11, -2, 13), (w - 12, 0, 21), FIELD_STONE);
    k.fill((12, -1, 14), (w - 13, 0, 20), WATER);
    for (x, z) in [(15, 16), (20, 18), (w - 17, 15), (w - 21, 19), (w - 25, 17), (24, 15)] {
        k.soft(x, 1, z, LILY);
    }
    for z in 11..=23 {
        // (it goes up so that one arrives a little out of breath)
        let t = (z - 17) as f32 / 6.0;
        let y = (2.6 * (1.0 - t * t) * 2.0).round() as i32;
        for x in cx - 3..=cx + 3 {
            let edge = (x - cx).abs() == 3;
            let (f, slab) = (y / 2, y % 2 == 1);
            k.put(x, f, z, if edge { lace } else { DARK_OAK });
            if f > 0 && (z < 13 || z > 21) {
                k.fill((x, 0, z), (x, f - 1, z), FIELD_STONE);
            }
            if slab {
                k.put(x, f + 1, z, st(if edge { lace } else { DARK_OAK }, shape::SLAB));
            }
            if edge {
                k.put(x, f + 1, z, lace);
                k.put(x, f + 2, z, if z % 4 == 1 { st(gold, shape::POST) } else { st(lace, shape::FENCE) });
            }
        }
    }
    // ---- the hall, on its step: red posts, white walls, two roofs one over the other
    let (a0, a1, b0, b1) = (cx - 11, cx + 11, 27, 39);
    const F: i32 = 2;
    k.fill((a0 - 4, 0, b0 - 4), (a1 + 4, F, b1 + 4), STONE_BRICK);
    for x in a0 - 4..=a1 + 4 {
        for z in b0 - 4..=b1 + 4 {
            if (x == a0 - 4 || x == a1 + 4 || z == b0 - 4 || z == b1 + 4) && ((x - cx).abs() > 5 || z > cz && (x - cx).abs() > 1) {
                k.put(x, F + 1, z, st(lace, shape::FENCE));
            }
        }
    }
    k.flight((cx + 5, 1, b0 - 6), S, F, 11, STONE_BRICK, STONE_BRICK);
    k.fill((cx - 5, 0, b0 - 6), (cx + 5, 0, b0 - 5), STONE_BRICK);
    for z in b0..=b1 {
        for x in a0..=a1 {
            let (a, b) = (x == a0 || x == a1, z == b0 || z == b1);
            let along = if b { x - cx } else { z - cz };
            let post = (a && b) || (a || b) && along.rem_euclid(4) == 2;
            let front = z == b0 && (x - cx).abs() <= 6;
            k.put(x, F, z, if a || b { DARK_OAK } else if (x - cx).abs() <= 2 { DARK_OAK } else { TATAMI });
            for y in F + 1..=F + 8 {
                let s = if !(a || b) { AIR } else if post { lace } else if y == F + 8 || y == F + 6 { lace } else if y == F + 7 { PLASTER_WHITE } else if front { if y > F + 4 { KUMIKO } else { AIR } } else if y == F + 1 { NAMAKO } else if y < F + 6 && y > F + 2 && along.rem_euclid(4) == 0 { KUMIKO } else { PLASTER_WHITE };
                k.put(x, y, z, s);
            }
        }
    }
    for x in (a0 - 3..=a1 + 3).step_by(4) {
        for z in [b0 - 3, b1 + 3] {
            k.fill((x, F + 1, z), (x, F + 6, z), if (x - cx).abs() < 4 && z < cz { lace } else { st(lace, shape::POST) });
        }
    }
    for z in (b0 + 1..b1).step_by(4) {
        for x in [a0 - 3, a1 + 3] {
            k.fill((x, F + 1, z), (x, F + 6, z), st(lace, shape::POST));
        }
    }
    // the lower roof, a skirt right round it
    k.drape((a0 - 5, b0 - 5, a1 + 5, b1 + 5), tile, |x, z| {
        let o = (a0 - x).max(x - a1).max(b0 - z).max(z - b1);
        (0..=5).contains(&o).then(|| (F + 10) as f32 - o as f32 * 0.66 + if o > 3 { 0.3 } else { 0.0 })
    });
    for (x, z) in [(a0 - 5, b0 - 5), (a1 + 5, b0 - 5), (a0 - 5, b1 + 5), (a1 + 5, b1 + 5)] {
        k.put(x, F + 8, z, st(gold, shape::SLAB));
        k.hang(x + if x < cx { 1 } else { -1 }, F + 6, z + if z < cz { 1 } else { -1 }, 1, st(PAPER_LANTERN, 1));
    }
    for x in (a0 - 1..=a1 + 1).step_by(4) {
        // a row of them along the eaves, that are lit in the evening one after the other
        k.hang(x, F + 7, b0 - 4, 1, st(PAPER_LANTERN, 1));
    }
    // over it a second storey, that is only for being high
    let (c0, c1, e0, e1) = (a0 + 3, a1 - 3, b0 + 2, b1 - 2);
    k.fill((a0, F + 9, b0), (a1, F + 9, b1), DARK_OAK);
    k.fill((c0 + 1, F + 9, e0 + 1), (c1 - 1, F + 9, e1 - 1), AIR);
    const TOP: i32 = F + 20;
    for y in F + 9..=TOP {
        for z in e0..=e1 {
            for x in c0..=c1 {
                let (a, b) = (x == c0 || x == c1, z == e0 || z == e1);
                if a || b {
                    let along = if b { x - cx } else { z - cz };
                    k.put(x, y, z, if a && b || along.rem_euclid(4) == 2 || y == TOP || y == F + 14 { lace } else if (y - F) % 5 == 1 || (y - F) % 5 == 2 { KUMIKO } else { PLASTER_WHITE });
                } else {
                    k.put(x, y, z, AIR);
                }
            }
        }
    }
    k.fill((c0, TOP + 1, e0), (c1, TOP + 1, e1), DARK_OAK);
    k.roof((c0 - 1, e0 - 1, c1 + 1, e1 + 1), TOP + 1, Roof::Swept, tile, 3);
    let ridge = (TOP + 1..k.c.h).rev().find(|y| !k.free(cx, *y, cz)).unwrap_or(TOP + 8);
    k.badge((cx, F + 10, e0 - 1), 1, false);
    for q in [-1, 1] {
        // two birds that were put there for the look of it. They turn round when anybody comes over the bridge
        let x = cx + q * 5;
        let y = (TOP + 1..k.c.h).rev().find(|y| !k.free(x, *y, cz)).unwrap_or(ridge);
        k.mover(v(x as f32 + 0.5, y as f32 + 0.9, cz as f32 + 0.5), Motion::Swing { axis: 1, far: 0.8, every: 23.0, late: if q > 0 { 0.0 } else { 0.06 } }, phoenix(gold));
    }
    // ---- its wings: a gallery to either hand on red legs, a tower where it turns, and on toward whoever is coming
    let g = 6; // how high they are over the ground
    let tz = 31;
    for q in [-1, 1] {
        let (x1, tx) = (cx + q * 16, cx + q * 25);
        gallery(k, (x1.min(tx), tz), (x1.max(tx), tz), g, lace, tile);
        gallery(k, (tx, 10), (tx, tz), g, lace, tile);
        let (t0, t1, u0, u1) = (tx - 4, tx + 4, tz - 4, tz + 4);
        for y in 1..=g + 11 {
            for z in u0..=u1 {
                for x in t0..=t1 {
                    let (a, b) = (x == t0 || x == t1, z == u0 || z == u1);
                    let post = a && b;
                    let slab = y == g || y == g + 5 || y == g + 11;
                    let s = if y < g { if post || (a && z == tz || b && x == tx) { lace } else { continue } } else if slab { DARK_OAK } else if post || (a || b) && (y == g + 4 || y == g + 10) { lace } else if a || b { let i = if a { z - tz } else { x - tx }; if (y == g + 2 || y == g + 3 || y == g + 7 || y == g + 8) && i.abs() < 3 { KUMIKO } else { PLASTER_WHITE } } else { AIR };
                    k.put(x, y, z, s);
                }
            }
        }
        // (a skirt of tiles between its floors, and a hat)
        for o in 0..=2 {
            for z in u0 - o..=u1 + o {
                for x in t0 - o..=t1 + o {
                    if (x == t0 - o || x == t1 + o || z == u0 - o || z == u1 + o) && k.free(x, g + 7 - o, z) && o > 0 {
                        let up = if x == t0 - o { E } else if x == t1 + o { W } else if z == u0 - o { S } else { N };
                        k.put(x, g + 7 - o, z, st(tile, shape::STAIR + up as u16));
                    }
                }
            }
        }
        k.roof((t0, u0, t1, u1), g + 11, Roof::Swept, tile, 2);
        // the ways through it: from the hall, down the gallery, out along the arm
        let into = cx + q * 11;
        for (x, z, wide_x) in [(cx + q * 21, tz, false), (tx, tz - 4, true)] {
            for t in -1..=1 {
                let (x, z) = if wide_x { (x + t, z) } else { (x, z + t) };
                k.fill((x, g + 1, z), (x, g + 3, z), AIR);
            }
        }
        // from the terrace a stair up to the gallery, under its own end
        for i in 0..g - F {
            let x = into + q * (2 + i);
            for z in tz - 1..=tz + 1 {
                k.fill((x, F + 1, z), (x, F + i, z), DARK_OAK);
                k.put(x, F + 1 + i, z, st(DARK_OAK, shape::STAIR + if q > 0 { E } else { W } as u16));
                k.fill((x, F + 2 + i, z), (x, F + 5 + i, z), AIR);
            }
        }
        for t in -1..=1 {
            k.fill((x1, g + 1, tz + t), (x1, g + 3, tz + t), AIR);
            k.put(into + q * 4 + q, g, tz + t, DARK_OAK);
        }
        k.door(into, F + 1, tz, if q > 0 { E } else { W }, DOOR_SHOJI);
        k.fill((into, F + 3, tz), (into, F + 3, tz), SHOJI);
        // up in the tower, by a ladder
        k.ladder(tx + q * 3, tz + 3, g + 1, g + 5, if q > 0 { E } else { W });
        let arm = (tx - 2, 11, tx + 2, tz - 5);
        if q < 0 {
            // ---- here it is written down: low desks one behind the other, a brush on each
            for (i, z) in (12..tz - 6).step_by(4).enumerate() {
                k.bench(ST_DESK, tx - 1, g + 1, z, S);
                k.prop(p::CUSHION, tx as f32 - 0.5, g as f32 + 1.0, z as f32 + 1.6, 0.0);
                k.prop(p::LOW_TABLE, tx as f32 + 2.0, g as f32 + 1.0, z as f32 + 0.6, 1.0);
                k.prop(if i % 2 == 0 { p::LEDGER } else { p::LETTER }, tx as f32 + 2.0, g as f32 + 1.4, z as f32 + 0.5, 0.3);
            }
            k.place("offices", arm, g + 1);
            k.room_from("library", (t0 + 1, u0 + 1, t1 - 1, u1 - 1), g + 6, g + 11, &[(tx + q * 2, tz + 3)]);
        } else {
            // ---- and here one waits, in the order in which one came
            for z in (12..tz - 6).step_by(3) {
                k.prop(p::CUSHION, tx as f32 - 1.2, g as f32 + 1.0, z as f32 + 0.5, 1.0);
                k.prop(p::CUSHION, tx as f32 + 2.2, g as f32 + 1.0, z as f32 + 0.5, 3.0);
            }
            k.bench(ST_DESK, tx, g + 1, tz - 6, S);
            k.prop(p::HIBACHI, tx as f32 + 0.5, g as f32 + 1.0, 18.5, 0.0);
            k.place("reception", arm, g + 1);
            // the hours are beaten here. There is one more of them than there used to be
            k.prop(p::DRUM, tx as f32 + 0.5, g as f32 + 6.0, tz as f32 + 0.5, 0.0);
            k.prop(p::CUSHION, tx as f32 + 0.5, g as f32 + 6.0, tz as f32 + 2.0, 0.0);
            k.place("guardpost", (t0 + 1, u0 + 1, t1 - 1, u1 - 1), g + 6);
        }
        let ways: Vec<(i32, i32)> = (-1..=1).flat_map(|t| [(cx + q * 22, tz + t), (tx + t, tz - 3)]).chain([(tx + q * 3, tz + 3)]).collect();
        k.room_from(if q < 0 { "study" } else { "tearoom" }, (t0 + 1, u0 + 1, t1 - 1, u1 - 1), g + 1, g + 5, &ways);
        for z in (13..tz - 5).step_by(6) {
            k.put(tx, g + 4, z, st(PAPER_LANTERN, 1));
        }
        for z in (12..tz - 5).step_by(4) {
            stone_lamp(k, cx + q * 6, 1, if z > 21 { 23 } else { z.min(9) });
        }
        k.put(tx, g + 10, tz, st(PAPER_LANTERN, 1));
        for z in (12..tz - 4).step_by(4) {
            k.hang(tx - q * 3, g - 1, z, 1, st(PAPER_LANTERN, 1));
        }
        for x in [cx + q * 18, tx] {
            k.hang(x, g - 1, tz - 3 - (x == tx) as i32, 1, st(PAPER_LANTERN, 1));
        }
        k.tree(if q < 0 { Tree::Pine } else { Tree::Cherry }, cx + q * if q < 0 { 14 } else { 19 }, 1, if q < 0 { 7 } else { 9 });
    }
    // ---- in the hall: two rows facing, a dais with a screen behind it, and one place that is always laid and never taken
    let y = F as f32 + 1.0;
    for i in 0..4 {
        for q in [-1.0f32, 1.0] {
            for row in 0..2 {
                k.prop(if k.o.tier >= 3 && row == 0 { p::ZAISU } else { p::CUSHION }, cx as f32 + 0.5 + q * (3.6 + row as f32 * 2.4), y, b0 as f32 + 2.4 + i as f32 * 1.7, if q < 0.0 { 1.0 } else { 3.0 });
            }
        }
    }
    k.fill((cx - 5, F + 1, b1 - 3), (cx + 5, F + 1, b1 - 1), DARK_OAK);
    k.fill((cx - 5, F + 1, b1 - 4), (cx + 5, F + 1, b1 - 4), st(DARK_OAK, shape::STAIR + S as u16));
    k.prop(p::BYOBU, cx as f32 - 1.0, y + 1.0, b1 as f32 - 0.2, 0.0);
    k.prop(p::BYOBU, cx as f32 + 2.2, y + 1.0, b1 as f32 - 0.2, 0.0);
    k.prop(p::ZAISU, cx as f32 - 1.2, y + 1.0, b1 as f32 - 1.6, 0.0);
    k.prop(p::LOW_TABLE, cx as f32 - 1.2, y + 1.0, b1 as f32 - 2.6, 0.0);
    k.prop(p::CUSHION, cx as f32 + 2.4, y + 1.0, b1 as f32 - 1.6, 0.0);
    k.prop(p::TEACUP, cx as f32 + 2.4, y + 1.0, b1 as f32 - 2.5, 0.0);
    k.prop(p::CANDLES, cx as f32 + 3.6, y + 1.0, b1 as f32 - 2.2, 0.0);
    k.prop(p::TOKONOMA, a0 as f32 + 3.0, y, b1 as f32 - 0.6, 0.0);
    k.prop(p::BONSAI, a1 as f32 - 2.0, y, b1 as f32 - 1.0, 0.0);
    k.bench(ST_DESK, cx - 8, F + 1, b1 - 4, E);
    k.bench(ST_DESK, cx + 8, F + 1, b1 - 4, W);
    for x in [cx - 6, cx + 6] {
        for z in [b0 + 3, cz, b1 - 4] {
            k.hang(x, F + 8, z, 2, st(PAPER_LANTERN, 1));
        }
    }
    for (x, z) in [(cx - 4, cz - 2), (cx + 4, cz - 2), (cx - 4, cz + 2), (cx + 4, cz + 2), (cx, cz)] {
        k.hang(x, TOP, z, 6, st(PAPER_LANTERN, 1));
    }
    k.focus(cx, F + 1, b0 - 3, N);
    k.place("council", (a0 + 1, b0 + 1, a1 - 1, b1 - 1), F + 1);
    // ---- at the gate the box, with a slit in it
    k.fill((cx + 5, 1, 2), (cx + 6, 1, 2), DARK_LOG);
    k.fill((cx + 5, 2, 2), (cx + 6, 2, 2), LACQUER_BLACK);
    k.fill((cx + 5, 3, 2), (cx + 6, 3, 2), st(tile, shape::SLAB));
    k.bench(ST_BOARD, cx - 6, 1, 2, N);
    // behind the hall, a storehouse for the answers
    white_store(k, (cx - 5, b1 + 5, cx + 5, d - 2), F, tile);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([a0 - 3, 0, b0 - 3], [a1 + 4, F + 8, b1 + 4], 0.0, PLASTER_WHITE, tile, true);
    k.far([a0 - 5, F + 8, b0 - 5], [a1 + 6, F + 12, b1 + 6], 0.4, tile, tile, false);
    k.far([c0, F + 9, e0], [c1 + 1, TOP, e1 + 1], 0.0, PLASTER_WHITE, tile, true);
    k.far([c0 - 4, TOP, e0 - 4], [c1 + 5, ridge, e1 + 5], 0.7, tile, tile, false);
    for q in [-1, 1] {
        let tx = cx + q * 25;
        k.far([tx - 4, 0, tz - 4], [tx + 5, g + 11, tz + 5], 0.0, lace, tile, true);
        k.far([tx - 6, g + 11, tz - 6], [tx + 7, g + 17, tz + 7], 0.8, tile, tile, false);
        k.far([tx - 3, g, 10], [tx + 4, g + 8, tz - 3], 0.2, SHOJI, tile, true);
    }
}

/// A white storehouse with one small door, and shelves, its floor at `y`.
fn white_store(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, tile: Id) {
    k.fill((x0, 0, z0), (x1, y, z1), STONE_BRICK);
    for z in z0..=z1 {
        for x in x0..=x1 {
            let edge = x == x0 || x == x1 || z == z0 || z == z1;
            k.put(x, y, z, DARK_OAK);
            for h in 1..=5 {
                k.put(x, y + h, z, if !edge { AIR } else if h < 3 { NAMAKO } else { PLASTER_WHITE });
            }
        }
    }
    k.fill((x0, y + 6, z0), (x1, y + 6, z1), DARK_OAK);
    k.roof((x0, z0, x1, z1), y + 6, Roof::Gable, tile, 1);
    let cx = (x0 + x1) / 2;
    k.door(cx, y + 1, z0, N, DOOR_BLACK);
    k.put(cx, y + 3, z0, NAMAKO);
    for x in (x0 + 1..x1).step_by(2) {
        if (x - cx).abs() > 1 {
            k.fill((x, y + 1, z1 - 1), (x, y + 3, z1 - 1), BOOKSHELF);
        }
    }
    k.put(cx, y + 5, (z0 + z1) / 2, st(PAPER_LANTERN, 1));
    k.place("library", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1);
}
