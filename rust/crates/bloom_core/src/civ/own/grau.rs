//! What only Grauholt builds: a row of coffins people live in, a chapel under a hand, a court that sits in its
//! own gallows, a hospital in a mask, a bell too large to ring with the foundry under it, a library that stands
//! on its elbows. And the two that can be seen from the next country: the Minster, and the Keep on its chains.

use super::kit::{bell, birds, oct, outline, v, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::face::peak;
use crate::civ::mover::{Motion, Mover};
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::{self, p};

own! {
    super::kuro::END, GRAU;
    COFFIN_ROW "coffin row" Home (33, 33) (17, 18) (3, 3) (0, 1) "one:living", "landlord", "", TENEMENT (30, 110) Outer coffins;
    CANDLE_HOUSE "candle house" Shop (27, 27) (24, 25) (5, 5) (0, 3) "one:chandlery", "seller,apprentice", "", SOAPWORKS (34, 240) Inner candles;
    BELL_FOUNDRY "bell foundry" Craft (25, 25) (27, 27) (2, 2) (1, 4) "one:foundry", "smelter*3,foreman", "", FOUNDRY (90, 420) Middle foundry;
    GIBBET_COURT "gibbet court" Civic (29, 29) (22, 22) (3, 3) (1, 4) "one:court", "judge,clerk,guard*3", "", COURTHOUSE (80, 500) Inner gibbets;
    CHARNEL_CHAPEL "charnel chapel" Faith (27, 27) (29, 29) (2, 2) (0, 4) "one:chapel", "priest,gravedigger", "", CHAPEL (30, 260) Middle charnel;
    CELLAR_TAVERN "cellar tavern" Table (19, 19) (24, 24) (4, 4) (0, 3) "one:tavern", "waiter*2,minstrel", "", TAVERN (28, 150) Inner cellars;
    PLAGUE_HOSPITAL "plague hospital" Civic (23, 23) (35, 35) (3, 3) (0, 3) "one:ward", "medic*2,nurse*3,gravedigger", "", HOSPITAL (60, 420) Middle plague;
    FLYING_LIBRARY "flying library" Civic (27, 27) (31, 31) (4, 4) (2, 4) "one:library", "librarian*2,scribe*2", "", LIBRARY (110, 600) Centre flying;
    RAVEN_TOWER "raven tower" Farm (19, 19) (19, 19) (7, 7) (0, 3) "one:post", "courier*2,herder", "", POST_OFFICE (30, 300) Outer ravens;
    AGES_CLOCK "clock of the ages" Works (23, 23) (23, 23) (7, 7) (2, 4) "one:workshop", "caretaker,engineer", "", CLOCK_TOWER (130, 900) Centre ages;
    ANATOMIST "anatomist's theatre" Civic (25, 25) (28, 28) (4, 4) (2, 4) "one:lecture", "scholar*3,medic", "", ACADEMY (140, 700) Inner anatomist;
    WITCH_ARCHIVE "witch-finder's archive" Civic (23, 23) (23, 24) (5, 5) (1, 4) "one:police", "guard*3,captain,scribe", "", WATCH_HOUSE (50, 420) Inner witchfinder;
    GRAVE_GATE "gravekeeper's gate" Faith (27, 27) (38, 40) (2, 2) (0, 3) "one:crypt", "gravedigger*2", "", GRAVEYARD (40, 320) Outer grave_gate;
    ALCHEMIST "alchemist's tower" Craft (19, 19) (18, 18) (5, 5) (1, 4) "one:apothecary", "scholar*2", "", LABORATORY (60, 420) Inner alchemist;
    ORGAN_BUILDER "organ builder" Play (23, 23) (27, 29) (2, 2) (1, 4) "one:concert", "minstrel*2,usher", "", MUSIC_HALL (70, 340) Inner organ;
    BLACK_MINSTER "the Black Minster" Mega (61, 61) (92, 92) (6, 6) (3, 4) "one:nave", "priest*4,monk*6,minstrel*4,mason*3,caretaker", "", CATHEDRAL (0, 1) Crown minster;
    HANGING_KEEP "the Hanging Keep" Mega (73, 73) (73, 73) (6, 6) (4, 4) "one:throne", "ruler,guard*8,servant*4,cook*2", "", MEGA_KEEP (0, 1) Crown hanging;
}

/// A needle of stone, for the head of whatever stands up straight.
fn needle(k: &mut Work, x: i32, y: i32, z: i32, m: Id) {
    k.put(x, y, z, m);
    k.put(x, y + 1, z, st(m, shape::POST));
    k.put(x, y + 2, z, st(m, shape::THIN));
}

/// Something of a dead man's size in a cage of iron on a chain, `links` long, moving a little in the wind.
fn gibbet(k: &mut Work, x: i32, y: i32, z: i32, links: i16, full: bool) {
    let mut b: Vec<([i16; 3], State)> = (0..links).map(|q| ([0, -1 - q, 0], CHAIN)).collect();
    for a in -1..=1i16 {
        for c in -1..=1i16 {
            b.push(([a, -1 - links, c], st(RUST_HEAVY, shape::SLAB)));
            b.push(([a, -5 - links, c], st(RUST_HEAVY, shape::SLAB_TOP)));
            if (a, c) != (0, 0) {
                b.extend((2..=4).map(|q| ([a, -q - links, c], st(BARS, shape::PANE))));
            }
        }
    }
    let mut props = vec![];
    if full {
        let seed = k.r.next_u64() as u32;
        props.push(props::Prop { id: 0, kind: p::BONE_PILE, pos: [0.0, -4.0 - links as f32, 0.0], yaw: 0.6, culture: k.o.culture, tier: k.o.tier, seed, fill: 1.0, owner: 0 });
        b.push(([0, -3 - links, 0], st(BIO_BONE, shape::THIN)));
        b.push(([0, -2 - links, 0], st(SKULLS, shape::POST)));
    }
    let motion = Motion::Swing { axis: if k.r.chance(0.5) { 0 } else { 2 }, far: k.r.range(0.03, 0.09), every: k.r.range(4.0, 6.5), late: k.r.f32() };
    k.c.movers.push(Mover { at: [x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5], motion, b, props, works: false, more: vec![] });
}

fn coffins(k: &mut Work) {
    // the undertaker could not sell them, and people have to live somewhere
    k.sheet(27, 3);
    let (w, d) = (k.w, k.d);
    let (z0, z1) = (4, d - 4);
    k.floor((0, 1, w - 1, d - 1), 0, |x, z| if (x * 3 + z * 5) % 7 < 2 { MOSSY_COBBLE } else { COBBLE });
    // the wall they were leaned against
    for x in 0..w {
        let top = 10 + (x / 7) % 2;
        for y in 1..=top {
            k.put(x, y, z1 + 1, if (x * 5 + y * 3) % 11 < 3 { MOSSY_BRICK } else { STONE_BRICK });
        }
        k.put(x, top + 1, z1 + 1, st(ASHLAR_GREY, shape::SLAB));
        if x % 8 == 4 {
            k.fill((x, 1, z1 + 2), (x, 7, z1 + 2), STONE_BRICK);
            k.put(x, 8, z1 + 2, st(STONE_BRICK, shape::STAIR + N as u16));
        }
    }
    // (on the other side of it are the people who could afford to stay in theirs)
    for x in 1..w - 1 {
        for y in [2, 4, 6, 8] {
            if x % 8 == 4 || (x + y / 2) % 2 == 0 {
                continue;
            }
            let m = [ASHLAR_WHITE, BLACK_MARBLE, ASHLAR_GREY, BASALT, BRASS][k.r.weighted(&[6.0, 3.0, 5.0, 1.0, 0.6])];
            k.put(x, y, z1 + 2, st(m, shape::PLATE + N as u16));
        }
        if x % 8 == 0 {
            let m = k.pick(&[DEAD_BUSH, DEAD_BUSH, BONE_FLOWER]);
            k.put(x, 1, z1 + 2, m);
        }
    }
    for x in [12, 28] {
        k.put(x, 9, z1 + 2, st(LANTERN, 0));
    }
    // a little one at one end; the rest lean that way
    let left = k.r.chance(0.5);
    let (first, tip) = if left { (10, -1) } else { (4, 1) };
    let shut = k.r.below(3) as i32;
    for i in 0..3 {
        let h = k.r.int(17, 19);
        let wood = k.pick(&[BATTEN_TAR, BATTEN_DARK, DARK_OAK, TARRED]);
        coffin(k, first + i * 9, (z0, z1), h, tip, wood, i == shut);
    }
    let (cx, h) = (if left { 3 } else { 29 }, 10);
    let half = |y: i32| outline(&[(0.0, 1.6), (0.62, 2.4), (1.0, 1.0)], y as f32 / h as f32).round() as i32;
    k.hull((cx - 2, 1, z0 + 1), (cx + 2, h, z0 + 6), |x, _, z| (z0 + 1..=z0 + 6).contains(&z) && (x - cx).abs() <= 2, |_, _, _| AIR);
    for y in 1..=h {
        for z in z0 + 1..=z0 + 6 {
            for x in cx - 2..=cx + 2 {
                let q = (x - cx).abs();
                k.put(x, y, z, if q > half(y) { KEEP } else if q == half(y) || z == z0 + 1 || z == z0 + 6 || y == h { SPRUCE } else { AIR });
            }
        }
    }
    k.door(cx, 1, z0 + 1, N, DOOR_PLANK);
    k.put(cx, 4, z0, st(GREY_WOOD, shape::PANEL + S as u16));
    k.put(cx, 6, z0 + 1, GLASS_AMBER);
    k.prop(p::PRIVY, cx as f32 + 0.5, 1.0, z0 as f32 + 5.5, 0.0);
    k.place("toilets", (cx, z0 + 2, cx, z0 + 5), 1);
    k.prop(p::CART, first as f32 + 13.8, 1.0, 1.9, 1.0);
    k.prop(p::COFFIN, first as f32 + 13.8, 1.8, 1.9, 1.0);
    k.entry(first, 0);
    k.storeys = 3;
}

/// One of them: its middle, from front to back, how high, which way it leans, of what wood; and one of
/// them has been nailed shut, though there is smoke.
fn coffin(k: &mut Work, cx: i32, (z0, z1): (i32, i32), h: i32, tip: i32, wood: Id, shut: bool) {
    let half = |y: i32| outline(&[(0.0, 3.0), (0.60, 4.4), (1.0, 2.2)], y as f32 / h as f32).round() as i32;
    let at = |y: i32| cx + if y * 2 > h { tip } else { 0 };
    let trim = if shut { GREY_WOOD } else { SPRUCE };
    for y in 0..=h {
        let q = half(y);
        for z in z0..=z1 {
            for x in at(y) - q..=at(y) + q {
                let side = (x - at(y)).abs() == q;
                let hoop = y == 4 || y == 11;
                let s = if y == 0 { if side || z == z0 || z == z1 { DARK_OAK } else { SPRUCE } } else if side || z == z0 || z == z1 || y == h { if hoop && z != z0 { RUST_HEAVY } else { wood } } else if y % 6 == 0 { SPRUCE } else { AIR };
                k.put(x, y, z, s);
            }
        }
        // the lid has a raised edge and a cross on it
        if y > 0 {
            for x in at(y) - q..=at(y) + q {
                if (x - at(y)).abs() == q || y == h {
                    k.put(x, y, z0 - 1, st(trim, shape::PANEL + S as u16));
                }
            }
        }
    }
    for y in 5..=h - 3 {
        k.put(at(y), y, z0 - 1, st(trim, shape::PANEL + S as u16));
    }
    let arm = h * 6 / 10 + 1;
    for q in [-2, -1, 1, 2] {
        k.put(at(arm) + q, arm, z0 - 1, st(trim, shape::PANEL + S as u16));
    }
    for (y, q) in [(8, 2), (9, 2), (h - 3, 1), (h - 4, 1)] {
        for x in [at(y) - q, at(y) + q] {
            k.put(x, y, z0, GLASS_AMBER);
        }
    }
    for (y, z) in [(8, z0 + 4), (14, z0 + 5)] {
        for q in [-1, 1] {
            k.put(at(y) + q * half(y), y, z, GLASS_AMBER);
            k.put(at(y) + q * half(y), y + 1, z, GLASS_AMBER);
        }
    }
    // somebody has a stove
    let (sx, sz) = (at(h) + 1, z1 - 2);
    k.fill((sx, h + 1, sz), (sx, h + 3, sz), st(DEEP_COBBLE, shape::WALL));
    k.smoke(sx, h + 4, sz);
    k.soften((cx - 5, 3, z0), (cx + 5, h, z1));
    if shut {
        for y in 1..=4 {
            for x in cx - 1..=cx + 1 {
                if (x + y) % 2 == 0 || y == 2 {
                    k.put(x, y, z0 - 1, st(GREY_WOOD, shape::PLATE + S as u16));
                }
            }
        }
        k.prop(p::COFFIN, cx as f32 + 0.5, 1.0, z0 as f32 + 6.0, 0.0);
        k.prop(p::CANDLES, cx as f32 + 0.5, 1.6, z0 as f32 + 6.0, 0.0);
        k.prop(p::BOARD, cx as f32 + 1.4, 1.0, z0 as f32 + 3.0, 0.0);
        k.put(cx, 9, z0 + 4, st(LANTERN, 0));
        k.put(cx, 8, z0 + 4, st(DARK_OAK, shape::WALL));
        return;
    }
    k.door(cx, 1, z0, N, DOOR_DARK);
    k.put(cx, 3, z0 - 1, st(DARK_OAK, shape::STAIR + S as u16));
    k.put(cx + 2, 3, z0 - 1, st(LANTERN, 1));
    k.put(cx + 2, 4, z0 - 1, st(DARK_OAK, shape::BEAM_Z));
    k.put(cx, 4, z0, MEDALLION_DARK);
    // one stair up one side, the next up the other
    k.flight((cx - 2, 1, z0 + 3), S, 6, 1, SPRUCE, DARK_OAK);
    k.flight((at(9) + 2, 7, z1 - 1), N, 6, 1, SPRUCE, KEEP);
    k.room("kitchen", (cx - 1, z0 + 1, cx + 2, z1 - 1), 1, 6);
    k.room("bedroom", (at(9) - 3, z0 + 1, at(9) + 3, z0 + 4), 7, 12);
    k.room("garret", (at(14) - 3, z0 + 1, at(14) + 1, z1 - 7), 13, h);
    for (y0, m) in [(1, WAINSCOT), (7, DAMASK_FADED), (13, DAMASK_FADED)] {
        k.paper((cx - 5, z0 + 1, cx + 5, z1 - 1), y0, y0 + 3, m);
    }
}

fn candles(k: &mut Work) {
    // wax as high as houses, in an iron pan. They were alight when the first people came
    k.sheet(50, 8);
    let wax = if k.o.tier == 0 { PLASTER_CREAM } else { SHROOM_STEM };
    let (px, pz) = (11.0f32, 12.0f32);
    let big = k.r.int(30, 33);
    // middle, half as wide, how high; and whether anybody lives in it
    let stubs = [(11.0f32, 13.6f32, 5.4f32, big, true), (4.8, 8.6, 4.4, k.r.int(16, 18), true), (17.4, 9.4, 3.9, k.r.int(11, 13), true), (17.0, 17.6, 2.6, k.r.int(19, 24), false), (4.6, 17.0, 2.4, k.r.int(6, 9), false)];
    let inside = |x: i32, y: i32, z: i32| stubs.iter().any(|(a, b, r, h, _)| y <= *h && (x as f32 - a).hypot(z as f32 - b) <= *r);
    // the pan, its rim, and the loop to carry it by
    k.disc(px, pz, 11.0, 0, RIVETED);
    k.ring(px, pz, 9.9, 11.0, 1, st(RIVETED, shape::SLAB));
    let ring: Vec<_> = (0..=8).map(|i| { let t = i as f32 / 8.0 * std::f32::consts::TAU; (v(23.4 - t.cos() * 2.1, 2.6 + t.sin() * 2.1, 12.5), 0.72) }).collect();
    k.curve(&ring, RIVETED);
    k.hull((0, 1, 0), (k.w - 1, big, k.d - 1), inside, |_, _, _| wax);
    for (a, b, r, h, lived) in stubs {
        // what has run down it, and lies about its feet
        let n = (r * 6.0) as i32;
        let mut run = 0;
        for i in 0..n {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, z) = ((a + t.sin() * (r + 0.8)).round() as i32, (b - t.cos() * (r + 0.8)).round() as i32);
            run = if run > 0 { run - 1 } else if k.r.chance(0.3) { k.r.int(1, 2) } else { 0 };
            if run > 0 {
                let long = if k.r.chance(0.25) { k.r.int(h / 2, h - 2) } else { k.r.int(2, h / 3 + 1) };
                for y in (h - long).max(3)..=h {
                    k.soft(x, y, z, if y == h - long { st(wax, shape::SLAB_TOP) } else { wax });
                }
            }
            if !(4..9).contains(&z) || (x - 11).abs() > 2 {
                k.soft(x, 1, z, st(wax, shape::SLAB));
            }
        }
        // a hollow in the top with a pool in it, the wick, and the lip broken down here and there
        for z in 0..k.d {
            for x in 0..k.w {
                let q = (x as f32 - a).hypot(z as f32 - b);
                if q <= r - 1.0 {
                    k.fill((x, h - 1, z), (x, h, z), AIR);
                    k.put(x, h - 2, z, if q < r - 1.8 { LAMP_WARM } else { wax });
                    k.put(x, h - 3, z, wax);
                } else if q <= r && k.r.chance(0.4) {
                    k.put(x, h, z, st(wax, shape::SLAB));
                }
            }
        }
        let (x, z) = (a.round() as i32, b.round() as i32);
        k.post(x, z, h - 1, h, st(BASALT, shape::POST));
        k.flame(v(x as f32 + 0.5, h as f32 + 1.0, z as f32 + 0.5), (r * 0.5).round() as i16);
        if !lived {
            k.disc(a, b, r - 0.9, 1, wax);
        }
    }
    // rooms one over the other in the tall one, a stair up the back of it, a room each in the others
    let step = 6;
    let all = (0, 0, k.w - 1, k.d - 1);
    for f in 1..=4 {
        for z in 9..=19 {
            for x in 6..=16 {
                if (x as f32 - 11.0).hypot(z as f32 - 13.6) <= 5.4 && f * step < big - 4 {
                    k.level((x, z, x, z), f * step, DARK_OAK);
                }
            }
        }
    }
    k.level(all, step, DARK_OAK);
    for z in 0..k.d {
        for x in 0..k.w {
            if inside(x, 2, z) && k.c.get(x, 1, z) == AIR {
                k.put(x, 0, z, HERRING_STONE);
            }
        }
    }
    k.winding((11, 17), 0, 0, step * 4, STONE_BRICK, DARK_LOG);
    k.door(11, 1, 9, N, DOOR_DARK);
    k.door(11, 1, 8, N, DOOR_DARK);
    k.fill((11, 1, 8), (11, 2, 8), KEEP);
    for x in [10, 12] {
        k.put(x, 2, 9, GLASS_AMBER);
        k.put(x, 3, 8, st(LANTERN, 1));
        k.put(x, 4, 8, st(BARS, shape::PANE));
    }
    k.floor((10, 0, 12, 8), 0, |_, _| STONE_BRICK);
    k.fill((10, 1, 0), (12, 1, 2), KEEP);
    k.sign(11, 5, 8, N);
    // through from one to the next
    for (x0, x1, z0, z1, y) in [(5, 8, 10, 11, 1), (14, 16, 11, 12, 1), (5, 8, 10, 11, step + 1)] {
        k.fill((x0, y, z0), (x1, y + 2, z1), AIR);
        k.floor((x0, z0, x1, z1), y - 1, |_, _| if y > 1 { DARK_OAK } else { HERRING_STONE });
    }
    k.room("chandlery", (7, 10, 15, 15), 1, step);
    k.room("store", (2, 6, 7, 12), 1, step);
    k.room("kitchen", (7, 10, 15, 15), step + 1, step * 2);
    k.room("bedroom", (2, 6, 7, 12), step + 1, step * 2);
    k.room("bedroom", (7, 10, 15, 15), step * 2 + 1, step * 3);
    k.room("study", (7, 10, 15, 15), step * 3 + 1, step * 4);
    for f in 0..5 {
        for (x, z) in [(11, 8), (16, 13), (6, 13), (15, 10), (7, 10), (1, 8), (4, 4), (18, 6), (20, 10)] {
            let y = f * step + 2;
            if (f > 0 || z != 8) && k.c.is_solid(x, y, z) && k.c.is_solid(x, y + 1, z) && y + 2 < big - 3 {
                k.fill((x, y, z), (x, y + 1, z), GLASS_AMBER);
            }
        }
    }
    // in the third a rack of them goes down into the fat, and comes up thicker
    k.bench(ST_BREWER, 18, 1, 10, W);
    k.put(18, 1, 8, st(STEEL_DARK, 0));
    let mut rack = vec![([0, 1, 0], CHAIN), ([0, 2, 0], CHAIN)];
    for a in -1..=1i16 {
        rack.push(([a, 0, 0], st(DARK_OAK, shape::BEAM_X)));
        rack.push(([a, -1, 0], st(wax, shape::THIN)));
    }
    k.mover(v(18.5, 4.2, 8.5), Motion::Slide { axis: 1, far: 1.2, every: 9.0, rest: 0.12, late: 0.0 }, rack);
    // and nobody asks what it is rendered from
    k.fill((6, -6, 9), (16, -1, 16), DEEP_COBBLE);
    k.fill((7, -5, 10), (15, -1, 15), AIR);
    k.ladder(15, 14, -5, 0, E);
    k.put(15, 1, 14, AIR);
    for i in 0..5 {
        k.prop(p::HOOK, 8.0 + i as f32 * 1.3, -1.9, 11.0, 0.0);
    }
    k.prop(p::BONE_PILE, 8.2, -5.0, 14.6, 0.4);
    k.prop(p::BONE_PILE, 10.6, -5.0, 14.8, 2.1);
    k.prop(p::BARREL, 7.8, -5.0, 10.6, 0.0);
    k.prop(p::BARREL, 9.0, -5.0, 10.5, 0.0);
    k.put(11, -1, 12, st(LANTERN, 1));
    k.place("cellar", (7, 10, 15, 15), -5);
    k.entry(11, 0);
    k.storeys = 5;
}

fn foundry(k: &mut Work) {
    // the largest anybody ever cast. It was rung once
    k.sheet(44, 7);
    let (cx, cz) = (k.w / 2, 14);
    let h = 22;
    let wall = |y: i32| 11.6 * outline(&[(0.0, 1.0), (0.05, 0.98), (0.14, 0.86), (0.3, 0.745), (0.5, 0.665), (0.75, 0.61), (0.88, 0.55), (0.95, 0.44), (1.0, 0.3)], y as f32 / h as f32);
    let (old, green) = if k.o.tier >= 4 { (COPPER, BRASS) } else { (VERDIGRIS, ROOF_PATINA) };
    let skin = |x: i32, y: i32, z: i32| match y {
        0..=1 | 4 | 16 | 18 => BRASS,
        17 => FRIEZE_DARK,
        _ => if (x * 7 + y * 3 + z * 5).rem_euclid(17) < 3 { old } else { green },
    };
    k.disc(cx as f32, cz as f32, 11.4, 0, HERRING_STONE);
    k.hull((0, 1, 0), (k.w - 1, h, k.d - 1), |x, y, z| (1..=h).contains(&y) && ((x - cx) as f32).hypot((z - cz) as f32) <= wall(y), skin);
    k.soften((0, 14, 0), (k.w - 1, h, k.d - 1));
    // the crack: wide enough for a cart at the lip, and then it wanders
    let mut at = 0.0f32;
    for y in 1..=17 {
        let half = outline(&[(1.0, 2.0), (4.0, 1.6), (9.0, 1.0), (13.0, 0.6), (17.0, 0.2)], y as f32);
        at += [0.0, 0.0, 0.0, 0.0, 0.4, 0.5, -0.3, -0.8, -0.6, 0.5, 0.9, 0.6, -0.4, -0.7, 0.3, 0.8, 0.5, 0.0][y as usize];
        for z in 0..cz {
            for x in 0..k.w {
                if (x as f32 - cx as f32 - at).abs() <= half && ((x - cx) as f32).hypot((z - cz) as f32) > wall(y) - 2.2 {
                    k.put(x, y, z, if y > 4 { KEEP } else { AIR });
                }
            }
        }
    }
    // it still has the yoke it fell with, and has been shored up since
    let top = h + 3;
    k.fill((cx - 9, top, cz - 1), (cx + 9, top + 2, cz + 1), DARK_LOG);
    for x in [cx - 9, cx + 9, cx - 3, cx + 3] {
        k.fill((x, top, cz - 1), (x, top + 2, cz + 1), RUST_HEAVY);
    }
    for q in [-1, 1] {
        k.curve(&[(v(cx as f32 + 0.5 + q as f32 * 1.0, h as f32, cz as f32 + 0.5), 0.9), (v(cx as f32 + 0.5 + q as f32 * 3.0, h as f32 + 2.0, cz as f32 + 0.5), 0.8), (v(cx as f32 + 0.5 + q as f32 * 2.4, top as f32 + 1.0, cz as f32 + 0.5), 0.8)], BRASS);
        for s in [-1, 1] {
            k.strut((cx + q * 9, top, cz + s), (cx + q * 12, 0, cz + s * 6), DARK_LOG);
        }
        k.fill((cx + q * 11, 9, cz - 3), (cx + q * 11, 9, cz + 3), st(DARK_LOG, shape::BEAM_Z));
    }
    // the hearths, and a flue up through the crown of it
    let back = cz + 8;
    k.fill((cx - 2, 1, back - 1), (cx + 2, 6, back + 3), BLACK_BRICK);
    k.fill((cx - 1, 7, back), (cx + 1, h + 5, back + 2), DARK_BRICK);
    k.fill((cx - 1, 7, back), (cx + 1, 8, back), BLACK_BRICK);
    k.fill((cx - 2, h + 6, back - 1), (cx + 2, h + 6, back + 3), RUSTIC_DARK);
    k.fill((cx, 3, back + 1), (cx, h + 7, back + 1), AIR);
    k.smoke(cx, h + 7, back + 1);
    for x in cx - 1..=cx + 1 {
        k.put(x, 1, back - 2, st(BLACK_BRICK, shape::SLAB));
        k.put(x, 2, back - 1, MAGMA);
        k.put(x, 3, back - 1, if x == cx { MAGMA } else { BLACK_BRICK });
    }
    k.bench(ST_FORGE, cx - 4, 1, back - 2, E);
    k.bench(ST_FORGE, cx + 4, 1, back - 2, W);
    k.bench(ST_ANVIL, cx - 6, 1, cz + 3, E);
    k.bench(ST_ANVIL, cx + 6, 1, cz + 3, W);
    k.bench(ST_WORKBENCH, cx + 8, 1, cz - 2, W);
    // the pit, with the next one in it, still in its clay
    k.disc(cx as f32, cz as f32, 3.4, 0, AIR);
    for y in -5..0 {
        k.drum(cx as f32, cz as f32, 4.2, y, y, BLACK_BRICK);
    }
    k.disc(cx as f32, cz as f32, 4.0, -6, MAGMA);
    k.turned(cx as f32, -5, cz as f32, 4, ADOBE, |t| 2.4 - t * 1.0);
    k.put(cx, -1, cz, MAGMA);
    k.ring(cx as f32, cz as f32, 3.4, 4.3, 1, st(WROUGHT, shape::PANE));
    k.mover(v(cx as f32 + 0.5, 12.0, cz as f32 + 0.5), Motion::Slide { axis: 4, far: 5.0, every: 34.0, rest: 0.18, late: 0.0 }, {
        let mut b = bell(3, COPPER, Some(STEEL_DARK));
        b.extend((1..=9).map(|y| ([0, y, 0], CHAIN)));
        b
    });
    // a gallery for the patterns, and for whoever minds the fire at night
    k.ring(cx as f32, cz as f32, 4.2, wall(9) - 1.0, 9, st(DARK_OAK, 0));
    k.ring(cx as f32, cz as f32, 3.4, 4.2, 10, st(WROUGHT, shape::PANE));
    k.flight((cx - 5, 1, cz + 5), N, 9, 1, DARK_OAK, KEEP);
    k.fill((cx - 5, 9, cz - 4), (cx - 5, 9, cz - 4), st(DARK_OAK, shape::STAIR + N as u16));
    k.prop(p::BED, cx as f32 + 5.6, 10.0, cz as f32 + 0.5, 2.0);
    k.prop(p::TRUNK, cx as f32 + 5.4, 10.0, cz as f32 + 2.6, 3.0);
    k.prop(p::DESK, cx as f32 + 0.5, 10.0, cz as f32 - 5.4, 2.0);
    k.prop(p::GOODS, cx as f32 - 2.6, 10.0, cz as f32 + 5.4, 0.0);
    k.prop(p::LAMP_TABLE, cx as f32 + 0.2, 10.85, cz as f32 - 5.4, 0.0);
    k.place("workshop", (cx - 6, cz - 6, cx + 6, cz + 6), 10);
    k.place("foundry", (cx - 8, cz - 7, cx + 8, cz + 7), 1);
    for (a, b) in [(-7, -4), (7, -4), (-8, 2), (8, 4)] {
        k.hang(cx + a, 8, cz + b, 2, st(LANTERN, 1));
    }
    k.prop(p::ORE_CART, cx as f32 - 6.4, 1.0, cz as f32 - 5.0, 0.7);
    k.prop(p::BARREL, cx as f32 - 8.0, 1.0, cz as f32 - 1.0, 0.0);
    k.prop(p::BARREL, cx as f32 - 7.6, 1.0, cz as f32 + 0.6, 0.0);
    // two of ordinary size by the door, for customers
    for q in [-1, 1] {
        let x = cx + q * 9;
        for s in [-2, 2] {
            k.post(x + s, 1, 1, 6, st(DARK_LOG, shape::POST));
        }
        k.fill((x - 3, 7, 1), (x + 3, 7, 1), st(DARK_OAK, shape::BEAM_X));
        let (every, late) = (k.r.range(3.0, 4.4), k.r.f32());
        k.mover(v(x as f32 + 0.5, 6.5, 1.5), Motion::Swing { axis: 0, far: 0.16, every, late }, bell(1, if q < 0 { BRASS } else { COPPER }, Some(STEEL_DARK)));
    }
    k.floor((cx - 2, 0, cx + 2, 4), 0, |_, _| COBBLE);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 11, 0, cz - 11], [cx + 12, 4, cz + 12], 0.1, old, old, false);
    k.far([cx - 8, 4, cz - 8], [cx + 9, h, cz + 9], 0.25, old, old, false);
    k.far([cx - 9, h + 3, cz - 1], [cx + 10, h + 6, cz + 2], 0.0, DARK_LOG, DARK_LOG, false);
}

fn gibbets(k: &mut Work) {
    // two legs and a beam, like any gallows. The court sits in the beam
    k.sheet(56, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (z0, z1, y0, y1) = (6, d - 4, 14, 21);
    k.family(1);
    (k.s.base, k.s.wall) = (RUSTIC_DARK, if k.o.tier >= 3 { BASALT } else { DEEP_COBBLE });
    let black = if k.o.tier >= 3 { BLACK_BRICK } else { BATTEN_TAR };
    (k.s.upper, k.s.gable, k.s.shutter, k.s.glass) = (black, black, AIR, GLASS_AMBER);
    k.s.roof = k.pick(&[ROOF_SCALE, ROOF_SLATE, ROOF_BLACK]);
    let legs = [Wing::new(4, z0, 10, z1, 2, Roof::None), Wing::new(w - 11, z0, w - 5, z1, 2, Roof::None)];
    let hall = Wing { from: 2, ..Wing::new(1, z0 - 1, w - 2, z1 + 1, 3, Roof::Steep) };
    k.house_with(vec![legs[0], legs[1], hall], vec![0, 7, y0, y1], Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    let s = k.s.clone();
    // the way through, for carts, and for those who are walked under it to see
    k.floor((10, 0, w - 11, d - 1), 0, |x, z| if (x + z) % 5 == 0 { RUSTIC_DARK } else { COBBLE });
    for z in [z0, (z0 + z1) / 2, z1] {
        for x in 11..=w - 12 {
            let q = (x - 11).min(w - 12 - x);
            k.put(x, y0 - 1, z, DARK_LOG);
            if q < 2 {
                k.put(x, y0 - 2 - (1 - q), z, DARK_LOG);
                k.put(x, y0 - 2, z, DARK_LOG);
            }
        }
        // and under the ends of the beam
        for (x, out) in [(3, -1), (w - 4, 1)] {
            for q in 0..3 {
                k.put(x + out * q, y0 - 4 + q, z, DARK_LOG);
                k.put(x + out * q, y0 - 3 + q, z, DARK_LOG);
            }
        }
    }
    for (x, z, n, full) in [(cx - 1, z0 + 2, 1, true), (cx + 1, z1 - 2, 2, false)] {
        gibbet(k, x, y0 - 2, z, n, full);
    }
    // three arms out over the street, and those who have been up there longest
    for (i, x) in [2, cx, w - 3].into_iter().enumerate() {
        for z in 1..z0 - 1 {
            k.put(x, y0 + 2, z, DARK_LOG);
        }
        k.put(x, y0 + 1, z0 - 2, DARK_LOG);
        k.put(x, y0, z0 - 2, DARK_LOG);
        k.put(x, y0 + 1, z0 - 3, DARK_LOG);
        k.put(x, y0 + 3, 1, st(DARK_LOG, shape::POST));
        gibbet(k, x, y0 + 1, 1, [1, 3, 2][i], i != 1);
    }
    // up through the left leg: the cells. Up through the right: the clerks
    for (x, rail, a, b) in [(5, W, "police", "cells"), (w - 6, E, "offices", "library")] {
        for y in [0, 7] {
            k.flight((x, y + 1, z0 + 3), S, 7, 1, s.stair, KEEP);
        }
        let beside = if rail == W { x + 1 } else { x - 1 };
        for y in [8, y0 + 1] {
            for z in z0 + 3..z0 + 10 {
                k.put(beside, y, z, st(BARS, shape::PLATE + rail as u16));
            }
        }
        let q = if rail == W { (6, z0 + 1, 9, z1 - 1) } else { (w - 10, z0 + 1, w - 7, z1 - 1) };
        k.room(a, q, 1, 7);
        k.room(b, q, 8, y0);
    }
    // the court: benches for the town, a high desk, and a dock with a floor that opens
    k.room("court", (7, z0 + 3, w - 8, z1), y0 + 1, y1);
    k.floor((cx - 1, z0 + 1, cx + 1, z0 + 2), y0, |_, _| GRATE);
    k.fill((cx - 2, y1 - 1, z0 + 1), (cx + 2, y1 - 1, z0 + 1), st(DARK_LOG, shape::BEAM_X));
    k.fill((cx, y1 - 3, z0 + 1), (cx, y1 - 2, z0 + 1), CHAIN);
    for (q, y, m) in [((5, z0 + 1, 9, z1 - 1), 1, STONE_BRICK), ((w - 10, z0 + 1, w - 6, z1 - 1), 1, PANEL_DARK), ((5, z0 + 1, 9, z1 - 1), 8, STONE_BRICK), ((w - 10, z0 + 1, w - 6, z1 - 1), 8, PANEL_DARK)] {
        k.paper(q, y, y + 5, m);
    }
    k.paper((2, z0, w - 3, z1), y0 + 1, y0 + 3, PANEL_DARK);
    k.paper((2, z0, w - 3, z1), y0 + 4, y1 - 1, DAMASK_RED);
    // the way in is inside the arch
    for (x, dir) in [(10, E), (w - 11, W)] {
        let q = if dir == E { 1 } else { -1 };
        k.fill((x + q, 1, z0 + 2), (x + q * 2, 4, z0 + 4), AIR);
        k.fill((x, 1, z0 + 2), (x, 4, z0 + 4), s.wall);
        k.door(x, 1, z0 + 3, dir, s.door);
        k.put(x + q, 3, z0 + 4, st(LANTERN, 1));
        k.put(x + q, 4, z0 + 4, st(DARK_OAK, shape::BEAM_X));
    }
    // needles at the ends of the ridge, and between them a bell with a very short rope
    let mz = (z0 + z1) / 2;
    let ry = peak(&k.c, cx, mz).unwrap_or(y1 + 16) + 1;
    for x in [cx - 2, cx + 2] {
        for z in [mz - 1, mz + 1] {
            k.post(x, z, ry - 3, ry + 3, DARK_LOG);
        }
    }
    k.fill((cx - 2, ry + 4, mz - 1), (cx + 2, ry + 4, mz + 1), black);
    k.cone(cx as f32, ry + 5, mz as f32, 3.6, 9, 0.0, s.roof, Some(st(STEEL_DARK, shape::THIN)));
    k.mover(v(cx as f32 + 0.5, ry as f32 + 3.6, mz as f32 + 0.5), Motion::Swing { axis: 0, far: 0.2, every: 5.0, late: 0.0 }, bell(1, COPPER, Some(STEEL_DARK)));
    k.prop(p::RESTRAINT, 2.0, 1.0, z0 as f32 - 1.6, 0.0);
    k.prop(p::BOARD, 1.2, 1.0, z0 as f32 - 1.6, 0.0);
    k.entry(cx, 0);
    k.sign(cx, y0, z0 - 2, N);
}

fn charnel(k: &mut Work) {
    // whoever it belonged to is buried under the town, and this is as far as he got
    k.sheet(40, 9);
    let (cx, cz) = (k.w / 2, 14);
    let (fx, fz) = (cx as f32, cz as f32);
    let r = 7.4;
    let inside = |x: i32, z: i32| oct((x - cx) as f32, (z - cz) as f32) <= r;
    let ground = if k.o.tier < 2 { GRAVEL } else { HERRING_STONE };
    k.floor((0, 0, k.w - 1, k.d - 1), 0, |x, z| if oct((x - cx) as f32, (z - cz) as f32) <= 13.0 { ground } else { KEEP });
    k.disc(fx, fz, r, 0, TILE_SLATE);
    let stone = k.pick(&[GOTHIC_BRICK, STONE_BRICK, BASALT]);
    k.hull((0, 1, 0), (k.w - 1, 10, k.d - 1), |x, y, z| y <= 10 && inside(x, z), |x, y, z| {
        let rib = (x - cx).abs() == 3 || (z - cz).abs() == 3;
        if y == 1 { RUSTIC_DARK } else if y >= 9 { BONE_BRICK } else if rib { stone } else if (3..=5).contains(&y) { SKULLS } else if y == 2 || y == 6 { BONE_BRICK } else { stone }
    });
    for (x, z) in [(cx - 7, cz), (cx + 7, cz), (cx - 5, cz - 5), (cx + 5, cz - 5), (cx - 5, cz + 5), (cx + 5, cz + 5)] {
        k.fill((x, 7, z), (x, 8, z), GLASS_LANCET);
    }
    // a cone of slates, and a lantern on it that is never let go out
    let roof = k.pick(&[ROOF_SCALE, ROOF_SLATE, ROOF_BLACK]);
    k.hull((0, 11, 0), (k.w - 1, 17, k.d - 1), |x, y, z| (11..=17).contains(&y) && oct((x - cx) as f32, (z - cz) as f32) <= 8.2 - (y - 11) as f32 * 1.02, |_, _, _| roof);
    k.soften((0, 11, 0), (k.w - 1, 17, k.d - 1));
    k.fill((cx - 1, 17, cz - 1), (cx + 1, 17, cz + 1), stone);
    k.fill((cx - 1, 18, cz - 1), (cx + 1, 19, cz + 1), GLASS_AMBER);
    k.fill((cx, 18, cz), (cx, 19, cz), LAMP_WARM);
    k.fill((cx - 1, 20, cz - 1), (cx + 1, 20, cz + 1), st(stone, shape::SLAB));
    // ---- the hand has come up behind it, and closed over it, and stands on the tips of its fingers
    let at = |x: f32, y: f32, z: f32| v(fx + 0.5 + x, y, z);
    for q in [-1.0f32, 1.0] {
        // two bones to the forearm
        k.curve(&[(at(q * 2.4, -4.0, 25.4), 1.5), (at(q * 1.7, 6.0, 25.6), 1.05), (at(q * 1.6, 15.0, 24.6), 1.05), (at(q * 2.0, 19.5, 23.2), 1.6)], BIO_BONE);
    }
    for (x, y, z) in [(-2.6f32, 21.6f32, 21.6f32), (0.0, 22.2, 21.4), (2.6, 21.6, 21.6), (-1.4, 21.0, 23.4), (1.4, 21.0, 23.4), (4.6, 20.6, 21.6)] {
        k.ball(at(x, y, z), v(1.7, 1.4, 1.5), BIO_BONE);
    }
    let long = [0.94f32, 1.0, 1.03, 0.9];
    for (i, x) in [-8.6f32, -3.1, 3.1, 8.4].into_iter().enumerate() {
        let t = long[i];
        let j = [at(x * 0.36, 22.0, 20.4), at(x * 0.92, 23.4 * t, 11.6), at(x, 17.0 * t, 5.2), at(x * 0.99, 8.4, 3.0), at(x * 0.93, 0.6, 2.2)];
        bones(k, &j[..4], 1.15);
        k.limb(j[3], j[4], 1.05, 0.6, BIO_BONE);
    }
    // (the thumb is on the left: it is a right hand)
    let j = [at(-4.0, 20.6, 21.0), at(-9.0, 18.0, 18.0), at(-11.4, 10.0, 13.6)];
    bones(k, &j, 1.3);
    k.limb(j[2], at(-11.2, 1.0, 10.6), 1.2, 0.6, BIO_BONE);
    k.soften((0, 1, 0), (k.w - 1, 28, k.d - 1));
    // in between the fingers
    for x in cx - 1..=cx + 1 {
        for y in 1..=5 {
            k.put(x, y, cz - 7, if y == 5 || y == 4 && x != cx { BONE_BRICK } else { AIR });
        }
        k.floor((x, 0, x, cz - 7), 0, |_, _| STONE_BRICK);
    }
    k.put(cx, 6, cz - 7, SKULLS);
    for x in [cx - 2, cx + 2] {
        k.put(x, 3, cz - 8, st(LANTERN, 1));
        k.put(x, 4, cz - 8, st(BIO_BONE, shape::BEAM_Z));
    }
    // ---- inside: a light made of what there was plenty of
    k.bench(ST_ALTAR, cx, 1, cz + 5, N);
    for z in [cz - 3, cz - 1, cz + 1] {
        for q in [-1.0f32, 1.0] {
            k.prop(p::PEW, fx + 0.5 + q * 2.6, 1.0, z as f32 + 0.5, 2.0);
        }
    }
    for q in [-1.0f32, 1.0] {
        k.prop(p::CANDLES, fx + 0.5 + q * 1.5, 1.0, fz + 5.5, 0.0);
        k.prop(p::BONE_PILE, fx + 0.5 + q * 4.6, 1.0, fz + 4.2, 0.0);
    }
    k.hang(cx, 10, cz, 2, SKULLS);
    for (d, (a, b)) in DIR.into_iter().enumerate() {
        let way = st(BIO_BONE, if d % 2 == 0 { shape::BEAM_Z } else { shape::BEAM_X });
        k.put(cx + a, 8, cz + b, way);
        k.put(cx + a * 2, 8, cz + b * 2, way);
        k.put(cx + a * 2, 9, cz + b * 2, st(CANDLE, 0));
        k.put(cx + a * 2, 7, cz + b * 2, st(LANTERN, 1));
    }
    k.place("chapel", (cx - 5, cz - 5, cx + 5, cz + 5), 1);
    k.focus(cx, 1, cz + 3, N);
    // ---- under it: everybody, sorted. There is one place left, and it has a light in it
    k.hull((0, -7, 0), (k.w - 1, -1, k.d - 1), |x, y, z| y <= -1 && inside(x, z), |x, y, z| if (x * 3 + z + y * 2).rem_euclid(5) == 0 { BONE_BRICK } else { SKULLS });
    k.disc(fx, fz, r, -7, DEEP_COBBLE);
    k.disc(fx, fz, r, 0, TILE_SLATE);
    k.flight((cx - 6, -6, cz + 2), N, 6, 1, STONE_BRICK, KEEP);
    k.put(cx - 6, 1, cz - 4, AIR);
    for (x, z) in [(cx - 2, cz - 1), (cx + 2, cz - 1), (cx - 2, cz + 3), (cx + 2, cz + 3)] {
        k.post(x, z, -6, -1, BONE_BRICK);
    }
    k.prop(p::COFFIN, fx + 0.5, -6.0, fz + 1.5, 0.0);
    k.prop(p::BONE_PILE, fx + 4.0, -6.0, fz + 3.6, 0.3);
    k.prop(p::BONE_PILE, fx + 4.6, -6.0, fz + 1.8, 1.3);
    k.bench(ST_LECTERN, cx + 5, -6, cz - 2, W);
    k.put(cx + 7, -4, cz, st(LANTERN, 0));
    k.put(cx + 6, -4, cz, AIR);
    k.put(cx, -1, cz - 1, st(LANTERN, 1));
    k.put(cx, -1, cz + 4, st(LANTERN, 1));
    k.place("crypt", (cx - 5, cz - 5, cx + 5, cz + 5), -6);
    // something for the smoke of it
    let censer = vec![([0, 0, 0], CHAIN), ([0, -1, 0], CHAIN), ([0, -2, 0], st(BRASS, shape::POST)), ([0, -3, 0], st(LANTERN, 1))];
    k.mover(v(fx + 0.5, 9.8, fz + 3.5), Motion::Swing { axis: 2, far: 0.5, every: 4.4, late: 0.0 }, censer);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 7, 0, cz - 7], [cx + 8, 11, cz + 8], 0.0, SKULLS, roof, true);
    k.far([cx - 8, 11, cz - 8], [cx + 9, 19, cz + 9], 0.9, roof, roof, false);
    k.far([cx - 9, 16, 4], [cx + 10, 24, 24], 0.3, BIO_BONE, BIO_BONE, false);
}

/// Joints and what is between them.
fn bones(k: &mut Work, j: &[glam::Vec3], r: f32) {
    for w in j.windows(2) {
        let m = (w[0] + w[1]) * 0.5;
        k.limb(w[0], m, r, r * 0.66, BIO_BONE);
        k.limb(m, w[1], r * 0.66, r, BIO_BONE);
        k.ball(w[1], glam::Vec3::splat(r * 1.45), BIO_BONE);
    }
}

fn cellars(k: &mut Work) {
    // one goes in through the tun, and then one goes down. The bottom one was here already
    k.sheet(22, 21);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (x0, z0, x1, z1) = (1, 3, w - 2, d - 2);
    k.floor((0, 1, w - 1, d - 1), 0, |x, z| if (x * 5 + z * 3) % 7 < 2 { MOSSY_COBBLE } else { COBBLE });
    // ---- three cellars, each older than the one above it
    let floors = [(-6, DARK_BRICK, HERRING_BRICK, GLAZED_OXBLOOD), (-12, DEEP_COBBLE, TILE_SLATE, RUSTIC_DARK), (-18, OBSIDIAN, BLACK_MARBLE, BASALT)];
    for (y, wall, floor, pier) in floors {
        k.fill((x0, y - 1, z0), (x1, y + 5, z1), wall);
        k.fill((x0 + 1, y + 1, z0 + 1), (x1 - 1, y + 5, z1 - 1), AIR);
        k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), y, |_, _| floor);
        for z in [z0 + 5, z0 + 10, z0 + 15] {
            // a row of piers down the middle, and the ribs that spring from them
            k.post(cx, z, y + 1, y + 5, pier);
            for (dir, (a, b)) in DIR.into_iter().enumerate() {
                k.put(cx + a, y + 5, z + b, st(pier, shape::STAIR_TOP + (dir as u16 + 2) % 4));
            }
            for x in x0 + 1..x1 {
                if (x - cx).abs() > 1 {
                    k.put(x, y + 5, z, st(pier, if x < x0 + 3 || x > x1 - 3 { shape::STAIR_TOP + if x < cx { W } else { E } as u16 } else { shape::SLAB_TOP }));
                }
            }
        }
    }
    // ---- the tun
    let (front, back) = (6, 19);
    let r = |z: i32| 6.7 + 0.9 * ((z - front) as f32 / (back - front) as f32 * std::f32::consts::PI).sin();
    let staves = k.pick(&[OAK, SPRUCE, TEAK]);
    let inside = |x: i32, y: i32, z: i32| (front..=back).contains(&z) && ((x - cx) as f32).hypot(y as f32 - 5.0) <= r(z);
    k.hull((0, 1, 0), (w - 1, 13, d - 1), inside, |_, _, z| if z == front || z == back { BATTEN_DARK } else { staves });
    for z in front - 1..=back + 1 {
        for y in 1..=14 {
            for x in 0..w {
                let q = ((x - cx) as f32).hypot(y as f32 - 5.0);
                let e = r(z.clamp(front, back));
                if matches!(z, 8 | 12 | 13 | 17) && q > e && q <= e + 0.95 {
                    k.put(x, y, z, RUST_HEAVY);
                } else if (z == front - 1 || z == back + 1) && q <= e && q > e - 1.0 {
                    k.put(x, y, z, staves);
                }
            }
        }
    }
    k.floor((cx - 5, front + 1, cx + 5, back - 1), 0, |_, _| OAK);
    // chocks, or it would roll into the street
    for q in [-1, 1] {
        for z in [front + 2, back - 2] {
            k.fill((cx + q * 7, 1, z - 1), (cx + q * 7, 2, z + 1), DARK_LOG);
            k.fill((cx + q * 8, 1, z - 1), (cx + q * 8, 1, z + 1), DARK_LOG);
        }
    }
    // the tap over the door, a light either side, and a round window for whoever sleeps in the back of it
    k.door(cx, 1, front, N, DOOR_PLANK);
    k.floor((cx - 1, 1, cx + 1, front - 1), 0, |_, _| STONE_BRICK);
    k.put(cx, 5, front - 1, BRASS);
    k.put(cx, 5, front - 2, st(BRASS, shape::BEAM_Z));
    k.put(cx, 5, front - 3, st(BRASS, 0));
    k.put(cx, 4, front - 3, st(BRASS, shape::POST));
    k.put(cx, 6, front - 3, st(BRASS, shape::THIN));
    k.put(cx, 7, front - 3, st(DARK_OAK, shape::BEAM_X));
    for q in [-1, 1] {
        k.fill((cx + q * 3, 4, front), (cx + q * 4, 5, front), GLASS_AMBER);
        k.fill((cx + q * 2, 9, front), (cx + q * 2, 9, front), GLASS_AMBER);
        k.put(cx + q * 2, 3, front - 1, st(LANTERN, 1));
        k.put(cx + q * 2, 4, front - 1, st(BARS, shape::PANE));
        k.prop(p::BARREL, (cx + q * 5) as f32 + 0.5, 1.0, 3.5, 0.0);
    }
    // at the other end the maker burned his mark in it, as wide as a door, and somebody has cut two windows by it
    for a in -2..=2i32 {
        for b in -2..=2i32 {
            let q = (a as f32).hypot(b as f32);
            if q > 1.7 && q < 2.5 || a == 0 || b == a {
                k.put(cx + a, 6 + b, back, TARRED);
            }
        }
        if a.abs() == 2 {
            k.fill((cx + a * 2, 8, back), (cx + a * 2, 9, back), GLASS_AMBER);
        }
    }
    k.put(cx, 2, back + 1, st(LANTERN, 0));
    k.put(cx, 1, back + 1, st(DARK_LOG, shape::POST));
    k.prop(p::BARREL, cx as f32 + 2.6, 1.0, back as f32 + 2.4, 0.0);
    k.prop(p::BARREL, cx as f32 + 3.6, 1.0, back as f32 + 2.6, 0.3);
    k.prop(p::CART, cx as f32 - 3.0, 1.0, back as f32 + 2.6, 1.0);
    k.supper(p::TABLE, 2.6, 1.0, 2.6, true, p::STOOL, &[p::TANKARD, p::TANKARD]);
    k.fill((cx + 3, 12, 15), (cx + 3, 16, 15), DARK_BRICK);
    k.put(cx + 3, 17, 15, st(DARK_BRICK, shape::WALL));
    k.smoke(cx + 3, 18, 15);
    // ---- in the tun: a hall, the way down, and two beds up in the bend of it
    k.level((cx - 6, 14, cx + 6, back - 1), 6, OAK);
    k.rail((cx - 5, 14, cx + 5, 14), 7, st(DARK_OAK, shape::FENCE));
    k.flight((cx + 3, 1, 9), S, 6, 1, OAK, KEEP);
    k.fill((cx + 3, 7, 14), (cx + 3, 9, 15), AIR);
    k.put(cx + 3, 6, 14, st(OAK, shape::STAIR + S as u16));
    k.room("garret", (cx - 5, 15, cx + 2, back - 1), 7, 11);
    k.flight((cx - 5, -5, 15), N, 6, 2, STONE_BRICK, KEEP);
    k.rail((cx - 5, 10, cx - 3, 16), 1, KEEP);
    for z in 10..=15 {
        k.put(cx - 3, 1, z, st(DARK_OAK, shape::FENCE));
    }
    k.put(cx - 5, 1, 16, st(DARK_OAK, shape::FENCE));
    k.put(cx - 4, 1, 16, st(DARK_OAK, shape::FENCE));
    k.prop(p::BARREL, cx as f32 + 0.5, 1.0, back as f32 - 0.6, 0.0);
    k.prop(p::BARREL, cx as f32 + 1.8, 1.0, back as f32 - 0.6, 0.0);
    k.prop(p::COAT_RACK, cx as f32 - 2.5, 1.0, 7.6, 0.0);
    k.prop(p::BENCH, cx as f32 + 4.4, 1.0, 16.6, 3.0);
    k.hang(cx, 10, 11, 1, st(LANTERN, 1));
    k.place("hall", (cx - 2, 7, cx + 2, back - 1), 1);
    // ---- the first: where everybody sits
    let y = -5;
    k.room("tavern", (x0 + 1, z0 + 11, x1 - 1, z1 - 1), y, 0);
    k.room("scullery", (cx + 1, z0 + 1, x1 - 1, z0 + 4), y, 0);
    k.bench(ST_STAGE, x0 + 3, y, z0 + 2, S);
    k.supper(p::TABLE, 14.5, y as f32, 10.5, false, p::STOOL, &[p::MEAL, p::TANKARD]);
    k.flight((x1 - 1, -11, z0 + 6), S, 6, 2, STONE_BRICK, KEEP);
    // ---- the second: barrels, and those who do not want to be seen
    let y = -11;
    k.room("cellar", (x0 + 1, z0 + 11, cx + 3, z1 - 1), y, -6);
    for (x, z) in [(3.6f32, 5.6f32), (3.6, 10.0), (8.0, 5.6)] {
        k.supper(p::TABLE, x, y as f32, z, true, p::CHAIR, &[p::CANDLES, p::BOTTLE]);
    }
    k.put(6, -7, 8, st(LANTERN, 1));
    k.put(14, -7, 7, st(LANTERN, 1));
    k.place("lounge", (x0 + 1, z0 + 1, cx - 1, z0 + 9), y);
    k.flight((x0 + 1, -17, z0 + 13), N, 6, 2, BASALT, KEEP);
    // ---- the third. The table was laid when they broke through to it, and nobody has liked to clear it
    let y = -17;
    for (x, on) in [(cx - 3, [p::GOBLET, p::PLATE, p::CANDLES]), (cx + 3, [p::PLATE, p::GOBLET, p::PLATE])] {
        k.supper(p::LONG_TABLE, x as f32 + 0.5, y as f32, z1 as f32 - 4.5, true, p::CHAIR, &on);
    }
    k.fill((cx + 3, -18, z0 + 2), (x1 - 2, -18, z0 + 7), WATER);
    k.rail((cx + 3, z0 + 2, x1 - 2, z0 + 7), y, st(BASALT, shape::WALL));
    for x in cx + 4..=x1 - 3 {
        for z in z0 + 3..=z0 + 6 {
            k.put(x, y, z, AIR);
        }
    }
    k.put(x0 + 3, -13, z0 + 3, st(LANTERN, 1));
    k.put(cx - 4, -13, z1 - 3, st(LANTERN, 1));
    // and a door on that side that nobody made. It gives a little, now and then, as if it were leaned on
    for a in -2..=2i32 {
        for h in 0..=4 {
            if a.abs() == 2 || h == 4 {
                k.put(cx + a, y + h, z1, RUSTIC_DARK);
            } else {
                k.put(cx + a, y + h, z1, st(OBSIDIAN, shape::PANEL + S as u16));
            }
        }
    }
    let leaf = (-1..=1i16).flat_map(|a| (0..=3i16).map(move |h| ([a, h, 0], st(RUST_HEAVY, shape::PLATE + S as u16)))).collect();
    k.mover(v(cx as f32 + 0.5, y as f32, z1 as f32 + 0.35), Motion::Slide { axis: 5, far: 0.14, every: 7.0, rest: 0.4, late: 0.0 }, leaf);
    for h in [1, 2] {
        for a in -2..=2i32 {
            k.put(cx + a, y + h, z1 - 1, st(STEEL_DARK, if a.abs() == 2 { 0 } else { shape::BEAM_X }));
        }
    }
    k.place("cellar", (x0 + 1, z0 + 9, x1 - 1, z1 - 1), y);
    k.entry(cx, 0);
    k.storeys = 4;
}

fn plague(k: &mut Work) {
    // the doctor is always in
    k.sheet(38, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (hx, hz) = (cx as f32, 10.5f32);
    let cloth = k.pick(&[SIDING_BLACK, BATTEN_TAR]);
    let hide = k.pick(&[SAILCLOTH, DRIPSTONE, SAILCLOTH]);
    // ---- the ward: one long room under a black back
    k.family(3);
    (k.s.wall, k.s.upper, k.s.gable, k.s.base, k.s.roof, k.s.glass) = (BLACK_BRICK, BLACK_BRICK, BLACK_BRICK, RUSTIC_DARK, ROOF_BLACK, LATTICE);
    let (x0, x1, z0, z1) = (3, w - 4, 15, d - 4);
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 1, Roof::Steep)], vec![0, 9], Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    // ---- the cloak, open at the front
    let robe = |x: i32, y: i32, z: i32| {
        let q = outline(&[(0.0, 9.6), (7.0, 8.8), (10.0, 7.6), (12.0, 5.2)], y as f32);
        let e = outline(&[(0.0, 7.0), (7.0, 6.4), (10.0, 5.8), (12.0, 4.6)], y as f32);
        y <= 12 && z <= 15 && ((x as f32 - hx) / q).powi(2) + ((z as f32 - hz) / e).powi(2) <= 1.0
    };
    k.hull((0, 1, 0), (w - 1, 12, 15), robe, |x, _, z| if (x - cx).abs() == 2 && z < 8 { SIDING_BLACK } else { cloth });
    // ---- the head, and what is worn on it
    let head = v(hx + 0.5, 16.0, hz + 0.5);
    let skull = |x: i32, y: i32, z: i32| y >= 12 && ((v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) - head) / v(5.6, 6.2, 5.6)).length() <= 1.0;
    k.hull((0, 12, 0), (w - 1, 21, 17), |x, y, z| y <= 21 && skull(x, y, z), |_, _, z| if z > 13 { cloth } else { hide });
    k.soften((0, 9, 0), (w - 1, 20, 14));
    let brim = 20;
    k.disc(hx, hz, 9.6, brim, st(cloth, shape::SLAB));
    k.disc(hx, hz, 6.0, brim, cloth);
    k.hull((0, brim + 1, 0), (w - 1, brim + 6, 20), |x, y, z| y <= brim + 6 && (x as f32 - hx).hypot(z as f32 - hz) <= 5.4 - (y - brim) as f32 * 0.12, |_, y, _| if y == brim + 1 { BLACK_BRICK } else { cloth });
    for a in -1..=1 {
        k.put(cx + a, brim + 1, 4, st(BRASS, shape::PANEL + S as u16));
        k.put(cx + a, brim + 2, 4, st(BRASS, shape::PANEL + S as u16));
    }
    // eyes one could stand in, and a beak full of herbs
    for q in [-1, 1] {
        let ex = cx + q * 3;
        for a in -2..=2i32 {
            for h in -2..=2i32 {
                let l = (a as f32).hypot(h as f32);
                for z in 4..=7 {
                    if l <= 1.5 {
                        k.put(ex + a, 17 + h, z, if z == 5 { GLASS_AMBER } else if z == 6 && a == 0 && h == 1 { st(LANTERN, 1) } else if z > 5 { AIR } else { KEEP });
                    } else if l < 2.4 && z == 4 {
                        k.put(ex + a, 17 + h, z, RIVETED);
                    } else if l < 2.4 && z == 5 {
                        k.put(ex + a, 17 + h, z, hide);
                    }
                }
            }
        }
    }
    k.curve(&[(v(hx + 0.5, 14.6, 6.5), 2.3), (v(hx + 0.5, 14.2, 4.0), 1.9), (v(hx + 0.5, 12.8, 2.0), 1.35), (v(hx + 0.5, 10.6, 0.9), 0.75), (v(hx + 0.5, 9.4, 0.6), 0.4)], hide);
    for z in 2..=4 {
        k.put(cx, 13 + (z - 2) / 2, z - 1, st(STEEL_DARK, 0));
    }
    // ---- the way in, under the beak
    for x in cx - 1..=cx + 1 {
        for z in 2..=6 {
            for y in 1..=5 {
                if y < 4 || y == 4 && x == cx {
                    k.put(x, y, z, if z > 4 { AIR } else { KEEP });
                }
            }
        }
    }
    k.fill((cx - 1, 1, 5), (cx + 1, 4, 5), DARK_LOG);
    k.fill((cx - 1, 1, 6), (cx + 1, 3, 7), AIR);
    k.door(cx, 1, 5, N, DOOR_DARK);
    k.floor((cx - 2, 0, cx + 2, 5), 0, |_, _| COBBLE);
    for q in [-1, 1] {
        k.hang(cx + q * 2, 6, 3, 1, st(LANTERN, 1));
        // what he carries: keys, and the bones of the ones who helped
        k.fill((cx + q * 5, 8, 3), (cx + q * 5, 9, 3), CHAIN);
        k.put(cx + q * 5, 7, 3, st(if q < 0 { SKULLS } else { BRASS }, shape::POST));
        k.put(cx + q * 5, 10, 3, st(STEEL_DARK, shape::BEAM_Z));
        k.put(cx + q * 5, 10, 4, st(STEEL_DARK, shape::BEAM_Z));
    }
    // and his stick, which is for lifting blankets with
    let sx = w - 3;
    k.fill((sx, 0, 3), (sx, 15, 3), st(DARK_LOG, 0));
    k.put(sx, 16, 3, BRASS);
    k.put(sx, 17, 3, st(SKULLS, 0));
    k.put(sx - 1, 13, 3, st(DARK_LOG, shape::BEAM_X));
    k.put(sx - 1, 12, 3, st(LANTERN, 1));
    for y in 9..=10 {
        for x in sx - 3..=sx {
            k.put(x, y, 4 + (sx - x) / 2, cloth);
            k.put(x, y, 5 + (sx - x) / 2, cloth);
        }
    }
    k.fill((sx - 1, 9, 3), (sx - 1, 10, 3), hide);
    // ---- inside him: where one is looked at, a stair up his neck, the room behind the eyes, a bed in the hat
    for z in 4..=15 {
        for x in 1..w - 1 {
            if robe(x, 1, z) && k.c.get(x, 1, z) == AIR {
                k.put(x, 0, z, TILE_SLATE);
            }
        }
    }
    k.winding((cx, 13), 0, 0, brim, STONE_BRICK, DARK_LOG);
    let all = (0, 0, w - 1, 17);
    k.level(all, 6, DARK_OAK);
    k.level(all, 12, DARK_OAK);
    k.winding((cx, 13), 0, 0, brim, STONE_BRICK, DARK_LOG);
    k.room("reception", (cx - 7, 6, cx + 7, 11), 1, 6);
    k.room("apothecary", (cx - 7, 7, cx + 7, 11), 7, 12);
    k.room("study", (cx - 4, 8, cx + 4, 11), 13, 18);
    k.floor((cx - 4, 7, cx + 4, 15), brim, |_, _| DARK_OAK);
    k.winding((cx, 13), 0, 12, brim, STONE_BRICK, DARK_LOG);
    k.prop(p::COT, cx as f32 - 1.5, brim as f32 + 1.0, 9.0, 1.0);
    k.prop(p::CANDLES, cx as f32 + 2.5, brim as f32 + 1.0, 8.5, 0.0);
    k.place("garret", (cx - 3, 8, cx + 3, 11), brim + 1);
    // ---- through to the ward: a row down each side with a sheet between each two
    for q in [-1, 1] {
        k.gap((cx + q * 5, 1, z0), N, 1, 2);
        k.gap((cx + q * 5, 1, z0 - 1), N, 1, 2);
        k.door(cx + q * 5, 1, z0, N, DOOR_WHITE);
    }
    k.fill((cx, 1, z0), (cx, 3, z0), BLACK_BRICK);
    for i in 0..4 {
        let z = z0 + 3 + i * 3;
        for (x, dir) in [(x0 + 2, 1.0), (x1 - 2, 3.0)] {
            k.prop(if k.o.tier == 0 { p::COT } else { p::BED }, x as f32 + 0.5, 1.0, z as f32 + 0.5, dir);
            for a in -1..=1 {
                k.put(x + a, 1, z + 1, st(SAILCLOTH, shape::PLATE + S as u16));
                k.put(x + a, 2, z + 1, st(SAILCLOTH, shape::PLATE + S as u16));
            }
        }
    }
    k.place("ward", (x0 + 1, z0 + 1, x1 - 1, z0 + 14), 1);
    for i in 0..2 {
        // something burning, to cover the smell
        let z = z0 as f32 + 5.5 + i as f32 * 5.0;
        let b = (0..4i16).map(|y| ([0, -y, 0], CHAIN)).chain([([0, -4, 0], st(BRASS, shape::POST)), ([0, -5, 0], st(LANTERN, 1))]).collect();
        k.mover(v(hx + 0.5, 8.9, z), Motion::Swing { axis: 0, far: 0.42, every: 5.2, late: i as f32 * 0.5 }, b);
    }
    for z in [z0 + 3, z0 + 9, z0 + 14] {
        for x in [x0 + 1, x1 - 1] {
            k.put(x, 6, z, st(LANTERN, 0));
            k.put(x, 5, z, st(BLACK_BRICK, shape::STAIR_TOP + if x < cx { W } else { E } as u16));
        }
    }
    // at the far end the other two rooms: one where he tries, and one with a door for the cart
    let zb = z1 - 5;
    k.fill((x0 + 1, 1, zb), (x1 - 1, 8, zb), BLACK_BRICK);
    k.fill((cx, 1, zb + 1), (cx, 8, z1 - 1), BLACK_BRICK);
    k.door(cx - 3, 1, zb, S, DOOR_WHITE);
    k.door(cx + 3, 1, zb, S, DOOR_DARK);
    k.room("surgery", (x0 + 1, zb + 1, cx - 1, z1 - 1), 1, 9);
    k.room("crypt", (cx + 1, zb + 1, x1 - 1, z1 - 1), 1, 9);
    k.door(cx + 4, 1, z1, S, DOOR_PLANK);
    // the nurses sleep over it, under the slates
    k.put(cx + 1, 9, z0, DARK_OAK);
    k.fill((cx + 1, 10, z0), (cx + 1, 12, z0 + 1), AIR);
    k.room("dorm", (cx - 4, z0 + 2, cx + 4, z1 - 2), 10, 15);
    // and behind: the pit, the lime, and a cart that is never quite empty
    k.fill((3, -3, d - 3), (cx + 2, 0, d - 1), SALT_CRUST);
    k.fill((4, 0, d - 2), (cx + 1, 0, d - 1), AIR);
    k.prop(p::BONE_PILE, 6.0, 0.0, d as f32 - 1.2, 0.4);
    k.prop(p::CART, cx as f32 + 7.0, 1.0, d as f32 - 1.6, 1.0);
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([1, 0, 4], [w - 1, 11, 16], 0.2, cloth, cloth, false);
    k.far([cx - 5, 11, 6], [cx + 6, 20, 16], 0.0, hide, hide, true);
    k.far([cx - 9, 20, 1], [cx + 10, 21, 20], 0.0, cloth, cloth, false);
    k.far([cx - 5, 21, 6], [cx + 6, 27, 16], 0.0, cloth, cloth, false);
    k.far([x0, 0, z0], [x1 + 1, 9, z1 + 1], 0.0, BLACK_BRICK, ROOF_BLACK, true);
    k.far([x0, 9, z0], [x1 + 1, 24, z1 + 1], 0.9, ROOF_BLACK, ROOF_BLACK, false);
}

fn flying(k: &mut Work) {
    // damp is bad for books. So it was built where there is none, and held up on its elbows
    k.sheet(58, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 15);
    k.family(0);
    let trim = GOTHIC_TRIM;
    let (x0, x1, z0, z1) = (8, w - 9, 5, d - 5);
    let ys = vec![0, 12, 18, 24, 30];
    k.house_with(vec![Wing { round: true, ..Wing::new(cx - 4, cz - 4, cx + 4, cz + 4, 1, Roof::None) }, Wing { from: 1, ..Wing::new(x0, z0, x1, z1, 4, Roof::Steep) }], ys, Front::Blank, "", "", |s| { s.lined = false; s.back_door = false; s.special_glass = Some(GLASS_LANCET) });
    let s = k.s.clone();
    let stone = s.wall;
    // the garden under it is graves, for those who asked to be near
    k.floor((2, 1, w - 3, d - 2), 0, |x, z| if (x - cx).abs() <= 1 && z < cz || (x + z * 2) % 7 == 0 { STONE_BRICK } else { MOSS });
    // elbows: two to a pier, one under the floor and one under the roof
    for z in [7, 12, 18, 23] {
        for q in [-1, 1] {
            let px = cx + q * 11;
            let into = if q < 0 { E } else { W } as u16;
            k.fill((px, 0, z), (px, 17, z), stone);
            k.fill((px + q, 0, z), (px + q, 9, z), stone);
            k.put(px + q, 10, z, st(trim, shape::STAIR + into));
            k.fill((px, 0, z - 1), (px, 4, z + 1), stone);
            for s in [-1, 1] {
                k.put(px, 5, z + s, st(trim, shape::SLAB));
            }
            needle(k, px, 18, z, trim);
            k.put(px, 21, z, st(trim, shape::THIN));
            // (each a quarter of a circle, with nothing under it)
            for (from, rise) in [(3, 8), (16, 12)] {
                let arc = |i: i32| from + (rise as f32 * (1.0 - (1.0 - (i as f32 / 5.0).min(1.0)).powi(2)).sqrt()).round() as i32;
                for i in 0..=5 {
                    let x = px - q * i;
                    let (lo, hi) = (arc(i), arc(i + 1).max(arc(i) + 1));
                    k.fill((x, lo - 1, z), (x, hi, z), if i % 2 == 0 { trim } else { stone });
                    k.put(x, hi + 1, z, st(trim, shape::STAIR + into));
                }
            }
        }
        // a rib across under the floor
        for x in x0..=x1 {
            let e = (x - x0).min(x1 - x);
            k.put(x, 11, z, stone);
            if e < 3 {
                k.put(x, 10, z, if e == 0 { stone } else { st(stone, shape::STAIR_TOP + if x < cx { W } else { E } as u16) });
            }
        }
    }
    for z in z0..=z1 {
        for x in [x0, x1] {
            k.put(x, 11, z, stone);
        }
    }
    // the stair, and a round lobby at the foot of it
    for f in [18, 24] {
        // the upper floors are galleries round a well
        k.fill((x0 + 4, f, z0 + 4), (x1 - 4, f, cz - 4), AIR);
        k.fill((x0 + 4, f, cz + 4), (x1 - 4, f, z1 - 4), AIR);
        k.rail((x0 + 3, z0 + 3, x1 - 3, cz - 3), f + 1, st(BALUSTER_DARK, shape::PANE));
        k.rail((x0 + 3, cz + 3, x1 - 3, z1 - 3), f + 1, st(BALUSTER_DARK, shape::PANE));
    }
    k.winding((cx, cz), 1, 0, 24, STONE_BRICK, BOOKSHELF);
    k.fill((cx - 1, 0, cz - 1), (cx + 1, 11, cz + 1), stone);
    // ---- books, and chains on the books
    k.bench(ST_DESK, cx - 3, 13, z0 + 3, S);
    k.bench(ST_LECTERN, cx + 3, 13, z0 + 3, S);
    k.bench(ST_LECTERN, cx + 3, 13, z1 - 3, N);
    for f in [12, 18, 24] {
        for z in z0 + 1..z1 {
            for x in [x0 + 1, x1 - 1] {
                let shelf = z % 6 != 0 && (z - cz).abs() > 1;
                if shelf && k.c.get(x, f + 1, z) == AIR && k.c.is_solid(x + if x < cx { -1 } else { 1 }, f + 2, z) {
                    k.fill((x, f + 1, z), (x, f + 4, z), BOOKSHELF);
                }
            }
        }
        for x in [x0 + 3, cx, x1 - 3] {
            if k.c.get(x, f + 1, z1 - 1) == AIR {
                k.fill((x, f + 1, z1 - 1), (x, f + 4, z1 - 1), BOOKSHELF);
            }
        }
        for (x, z) in [(cx, z0 + 4), (cx, z1 - 4)] {
            if f == 24 {
                k.prop(p::CHANDELIER, x as f32 + 0.5, 27.0, z as f32 + 0.5, 0.0);
            }
        }
        for z in [z0 + 2, z1 - 2] {
            for x in [x0 + 2, x1 - 2] {
                k.put(x, f + 5, z, st(LANTERN, 1));
            }
        }
    }
    for (z, n) in [(z0 + 6, 1), (z1 - 6, 2)] {
        k.supper(p::LONG_TABLE, cx as f32 + 0.5, 13.0, z as f32 + 0.5, true, p::CHAIR, &[p::BOOK, p::LAMP_TABLE, p::BOOK_STACK]);
        let _ = n;
    }
    for f in [18, 24] {
        for x in [cx - 1, cx + 2] {
            k.prop(p::ARMCHAIR, x as f32, f as f32 + 1.0, z0 as f32 + 1.7, 2.0);
        }
        k.prop(p::GLOBE, x1 as f32 - 1.5, f as f32 + 1.0, z1 as f32 - 1.5, 0.0);
    }
    k.place("library", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 13);
    k.place("library", (x0 + 1, z0 + 1, x1 - 1, z0 + 3), 19);
    k.place("study", (x0 + 1, z0 + 1, x1 - 1, z0 + 3), 25);
    // whatever is asked for goes up in a basket
    let mut b = vec![([0, 0, 0], CRATE), ([0, 1, 0], st(BOOKSHELF, shape::SLAB))];
    b.extend((2..=4i16).map(|y| ([0, y, 0], CHAIN)));
    k.mover(v(x1 as f32 + 2.5, 1.0, 15.5), Motion::Slide { axis: 1, far: 10.0, every: 40.0, rest: 0.2, late: 0.0 }, b);
    k.fill((x1 + 1, 17, 15), (x1 + 2, 17, 15), st(DARK_LOG, shape::BEAM_X));
    for (x, z) in [(4, 4), (4, 9), (w - 5, 4), (w - 5, 9), (5, 21), (w - 6, 21), (cx - 3, 26), (cx + 3, 26), (9, 24), (w - 10, 24), (5, 26)] {
        k.prop(p::TOMBSTONE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    }
    for (x, z) in [(x0 + 1, 7), (x1 - 1, 7), (x0 + 1, 23), (x1 - 1, 23), (cx, 9), (cx, 21)] {
        k.hang(x, 10, z, 2, st(LANTERN, 1));
    }
    k.meadow((2, 1, w - 3, d - 2), 1, 0.10, &[FERN, SHORT_GRASS, SNOWDROP]);
    k.entry(cx, 0);
    k.storeys = 4;
}

fn ravens(k: &mut Work) {
    // letters go by raven here. They come back by raven too, and not always the same letters
    k.sheet(60, 4);
    let (cx, cz) = (k.w / 2, k.d / 2);
    let old = k.pick(&[SLATE_ROCK, DEEP_COBBLE, BASALT]);
    let boards = if k.o.tier >= 2 { BATTEN_TAR } else { TARRED };
    let roof = k.pick(&[ROOF_SCALE, ROOF_SLATE, ROOF_WOOD]);
    let floors = [0, 5, 11, 16, 21, 27, 32];
    let top = 32;
    k.footing((cx - 4, cz - 4, cx + 4, cz + 4), 0, old);
    for y in 1..=top {
        for z in cz - 3..=cz + 3 {
            for x in cx - 3..=cx + 3 {
                let (a, b) = ((x - cx).abs(), (z - cz).abs());
                let s = if a == 3 && b == 3 { RUSTIC_DARK } else if a.max(b) == 3 { if (x * 3 + y * 5 + z * 7).rem_euclid(13) == 0 { MOSSY_COBBLE } else { old } } else if floors.contains(&y) { SPRUCE } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    k.winding((cx + 1, cz + 1), 0, 0, top, SPRUCE, DARK_LOG);
    // ---- lofts, hung on the shaft wherever there was a floor to hang one from
    let turn = k.r.below(2);
    let kinds = ["sorting", "garret", "", "store", ""];
    for (i, f) in floors[1..6].iter().enumerate() {
        let dir = if turn == 0 { [W, E, N, W, N] } else { [E, N, W, S, W] }[i];
        loft(k, (cx, cz), *f, dir, boards, roof, kinds[i]);
    }
    // ---- and one over all of them, more holes than wall
    let lo = top + 1;
    for r in 3..=5 {
        for z in cz - r..=cz + r {
            for x in cx - r..=cx + r {
                if (x - cx).abs().max((z - cz).abs()) == r {
                    k.put(x, top, z, SPRUCE);
                    k.soft(x, top - 1 - (5 - r), z, if r == 5 { st(DARK_LOG, shape::SLAB_TOP) } else { old });
                }
            }
        }
    }
    for y in lo..lo + 8 {
        for z in cz - 5..=cz + 5 {
            for x in cx - 5..=cx + 5 {
                let (a, b) = ((x - cx).abs(), (z - cz).abs());
                if a.max(b) != 5 {
                    if y > lo + 2 || k.c.get(x, y, z) == KEEP {
                        k.put(x, y, z, AIR);
                    }
                    continue;
                }
                let i = if a == 5 { z - cz } else { x - cx };
                let hole = (y - lo) % 3 == 1 && i.rem_euclid(2) == 0 && a.min(b) < 5;
                k.put(x, y, z, if a == b || (y - lo) % 3 == 0 { DARK_LOG } else if hole { AIR } else { boards });
                if hole && k.r.chance(0.6) {
                    perch(k, x, y, z, if a == 5 { if x > cx { E } else { W } } else if z > cz { S } else { N });
                }
            }
        }
    }
    // the roof was a spire once. Something came down on one side of it
    let (gx, gz) = [(-1, -1), (1, -1), (1, 1), (-1, 1)][k.r.below(4)];
    let ry = lo + 8;
    let slope = |y: i32| 6.4 - (y - ry) as f32 * 0.4;
    k.hull((0, ry, 0), (k.w - 1, ry + 16, k.d - 1), |x, y, z| y >= ry && ((x - cx).abs().max((z - cz).abs()) as f32) <= slope(y), |_, _, _| roof);
    for y in ry + 1..ry + 17 {
        for z in 0..k.d {
            for x in 0..k.w {
                let q = (x - cx) * gx + (z - cz) * gz;
                if q > 2 + (x * 5 + z * 3 + y * 7).rem_euclid(3) - (y - ry) / 3 {
                    k.put(x, y, z, KEEP);
                }
            }
        }
    }
    k.soften((0, ry, 0), (k.w - 1, ry + 16, k.d - 1));
    for (i, t) in [(0, 8), (2, 5), (3, 11)] {
        k.strut((cx + gx * (5 - i), ry, cz + gz * (2 + i)), (cx - gx, ry + t, cz - gz), DARK_LOG);
    }
    // nests, a desk, and a bowl of what they are fed
    for (x, z, dir) in [(cx - 4, cz - 2, E), (cx - 4, cz, E), (cx - 4, cz + 2, E), (cx + 4, cz - 2, W)] {
        k.bench(ST_COOP, x, lo, z, dir);
    }
    k.bench(ST_DESK, cx, lo, cz - 4, S);
    k.prop(p::BONE_PILE, cx as f32 + 2.6, lo as f32, cz as f32 - 3.4, 0.0);
    k.prop(p::SACK, cx as f32 - 2.0, lo as f32, cz as f32 + 4.2, 0.0);
    k.fill((cx - 4, lo + 7, cz), (cx + 4, lo + 7, cz), st(DARK_LOG, shape::BEAM_X));
    k.put(cx - 1, lo + 6, cz, st(LANTERN, 1));
    k.place("post", (cx - 4, cz - 4, cx + 4, cz + 4), lo);
    for (n, r, y, rate) in [(5usize, 9.0f32, 5i16, 0.030f32), (4, 7.5, 13, -0.045), (3, 6.0, -10, 0.05)] {
        let at: Vec<(f32, f32, i16)> = (0..n).map(|i| (i as f32 / n as f32 + k.r.range(-0.05, 0.05), r + k.r.f32() * 2.0, y + k.r.int(-3, 3) as i16)).collect();
        k.mover(v(cx as f32 + 0.5, lo as f32 + 0.5, cz as f32 + 0.5), Motion::Spin { axis: 4, rate }, birds(&at, OBSIDIAN));
    }
    k.prop(p::BENCH, cx as f32 - 1.0, 1.0, cz as f32 - 1.4, 2.0);
    k.prop(p::MAILBOX, cx as f32 - 2.6, 1.0, cz as f32 - 4.4, 0.0);
    k.door(cx, 1, cz - 3, N, DOOR_PLANK);
    k.put(cx + 1, 3, cz - 4, st(LANTERN, 1));
    k.put(cx + 1, 4, cz - 4, st(DARK_OAK, shape::BEAM_Z));
    k.floor((cx - 1, 0, cx + 1, cz - 4), 0, |_, _| COBBLE);
    k.place("hall", (cx - 2, cz - 2, cx + 2, cz - 1), 1);
    k.entry(cx, 0);
    k.storeys = 7;
    k.far([cx - 3, 0, cz - 3], [cx + 4, top, cz + 4], 0.0, old, roof, true);
    k.far([cx - 5, top, cz - 5], [cx + 6, top + 9, cz + 6], 0.0, boards, roof, false);
    k.far([cx - 6, top + 9, cz - 6], [cx + 7, top + 24, cz + 7], 1.0, roof, roof, false);
}

/// Somewhere for a bird to sit outside a hole, and now and then a bird.
fn perch(k: &mut Work, x: i32, y: i32, z: i32, dir: usize) {
    let (dx, dz) = DIR[dir];
    k.soft(x + dx, y - 1, z + dz, st(DARK_LOG, if dx != 0 { shape::BEAM_X } else { shape::BEAM_Z }));
    if k.r.chance(0.35) {
        k.soft(x + dx, y, z + dz, st(OBSIDIAN, shape::SLAB));
    }
}

/// A box of boards with a pointed roof, four deep, on the side of a shaft seven wide whose middle this is.
fn loft(k: &mut Work, (cx, cz): (i32, i32), y: i32, dir: usize, boards: Id, roof: Id, kind: &'static str) {
    let (dx, dz) = DIR[dir];
    // (beside the stair, not behind it)
    let off = -1;
    let (sx, sz) = if dx != 0 { (0, 1) } else { (1, 0) };
    let at = |a: i32, b: i32| (cx + dx * a + sx * (b + off), cz + dz * a + sz * (b + off));
    for a in 4..=7 {
        for b in -2..=2i32 {
            for h in 0..=4 {
                let (x, z) = at(a, b);
                let edge = a == 7 || b.abs() == 2;
                let hole = edge && h == 2 && (a + b) % 2 == 0 && !(a == 7 && b.abs() == 2) && kind.is_empty() || edge && h == 2 && a == 7 && b == 0;
                k.put(x, y + h, z, if h == 0 || h == 4 { SPRUCE } else if edge { if a == 7 && b.abs() == 2 { DARK_LOG } else if hole { if kind.is_empty() { AIR } else { GLASS_AMBER } } else { boards } } else { AIR });
                if hole && kind.is_empty() {
                    perch(k, x, y + h, z, if a == 7 { dir } else if (b > 0) == (sx + sz > 0) { if sx != 0 { E } else { S } } else if sx != 0 { W } else { N });
                }
            }
        }
        for b in [-1, 1] {
            let (x, z) = at(a, b);
            if a < 6 {
                k.soft(x, y - 1, z, if a == 5 { st(DARK_LOG, shape::STAIR_TOP + (dir as u16 + 2) % 4) } else { DARK_LOG });
            }
            if a == 4 {
                k.soft(x, y - 2, z, st(DARK_LOG, shape::STAIR_TOP + (dir as u16 + 2) % 4));
            }
        }
    }
    let ((ax, az), (bx, bz)) = (at(4, -2), at(7, 2));
    let (mx, mz) = ((ax + bx) as f32 * 0.5, (az + bz) as f32 * 0.5);
    let (fx, fz) = (dx as f32, dz as f32);
    let h = 7;
    k.hull((0, y + 5, 0), (k.w - 1, y + 4 + h, k.d - 1), |x, yy, z| {
        let (p, q) = (x as f32 - mx, z as f32 - mz);
        let e = (p * fx + q * fz).abs().max((p * fz + q * fx).abs() * 0.85);
        yy > y + 4 && (x - cx).abs().max((z - cz).abs()) > 3 && e <= 3.0 - (yy - y - 5) as f32 * 0.45
    }, |_, _, _| roof);
    k.soften((0, y + 5, 0), (k.w - 1, y + 4 + h, k.d - 1));
    // the door through
    let (x, z) = at(3, 0);
    k.door(x, y + 1, z, dir, DOOR_PLANK);
    let ((px, pz), (qx, qz)) = (at(4, -1), at(6, 1));
    let q = (px.min(qx), pz.min(qz), px.max(qx), pz.max(qz));
    if kind.is_empty() {
        let (x, z) = at(6, -1);
        k.bench(ST_COOP, x, y + 1, z, (dir + 2) % 4);
        let (x, z) = at(6, 1);
        k.prop(p::SACK, x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5, 0.0);
        k.place("coop", q, y + 1);
    } else {
        k.room(kind, q, y + 1, y + 4);
    }
}

fn ages(k: &mut Work) {
    // on the hour everybody goes round: the king, the priest, the farmer, the child. There are twelve of them,
    // and one more, and the clockmaker says that he did not carve that one
    k.sheet(84, 5);
    let (cx, cz) = (k.w / 2, k.d / 2);
    let stone = k.pick(&[GOTHIC_BRICK, ASHLAR_GREY, BASALT]);
    let trim = GOTHIC_TRIM;
    let roof = k.pick(&[ROOF_SCALE, ROOF_PATINA, ROOF_BLACK]);
    let floors = [0, 8, 14, 20, 30, 45, 53];
    let half = |y: i32| if (30..=44).contains(&y) { 7 } else { 5 };
    k.footing((cx - 7, cz - 7, cx + 7, cz + 7), 0, RUSTIC_DARK);
    for y in 1..=52 {
        let e = half(y);
        for z in cz - e..=cz + e {
            for x in cx - e..=cx + e {
                let (a, b) = ((x - cx).abs(), (z - cz).abs());
                let edge = a.max(b) == e;
                let s = if floors.contains(&y) { if edge { DENTIL_DARK } else { DARK_OAK } } else if edge { if a.min(b) >= e - 1 { trim } else { stone } } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    // the head is wider than the neck: three courses of corbels under it
    for (y, r) in [(29, 6), (28, 6), (27, 5)] {
        for z in cz - r..=cz + r {
            for x in cx - r..=cx + r {
                if (x - cx).abs().max((z - cz).abs()) == r {
                    k.put(x, y, z, stone);
                }
            }
        }
    }
    k.soften((0, 26, 0), (k.w - 1, 29, k.d - 1));
    // piers at the corners, with their feet apart
    for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
        for (out, to) in [(6, 18), (7, 12)] {
            k.fill((cx + a * out, 0, cz + b * 5), (cx + a * out, to, cz + b * 5), stone);
            k.fill((cx + a * 5, 0, cz + b * out), (cx + a * 5, to, cz + b * out), stone);
        }
        k.fill((cx + a * 6, 0, cz + b * 6), (cx + a * 6, 12, cz + b * 6), stone);
        needle(k, cx + a * 6, 13, cz + b * 6, trim);
        // and turrets on the corners of the head
        for (x, z) in [(8, 8), (8, 7), (7, 8), (8, 6), (6, 8)] {
            k.fill((cx + a * x, 35 + (16 - x - z) * 2, cz + b * z), (cx + a * x, 47, cz + b * z), stone);
        }
        k.fill((cx + a * 6, 46, cz + b * 6), (cx + a * 8, 47, cz + b * 8), stone);
        k.cone((cx + a * 7) as f32, 48, (cz + b * 7) as f32, 2.2, 8, 0.0, roof, Some(st(trim, shape::THIN)));
    }
    // ---- the stage, and a door at each side of it for them to come out of
    let y = 20;
    for r in 6..=10 {
        for z in cz - r..=cz + r {
            for x in cx - r..=cx + r {
                if (x - cx).abs().max((z - cz).abs()) == r && oct((x - cx) as f32, (z - cz) as f32) <= 10.6 {
                    let rim = oct((x - cx) as f32, (z - cz) as f32) > 9.6;
                    k.put(x, y, z, if rim { DENTIL_DARK } else { stone });
                    if r < 9 {
                        k.put(x, y - 1, z, stone);
                    }
                    if r < 7 {
                        k.put(x, y - 2, z, stone);
                    }
                    k.put(x, y + 7, z, if rim { st(trim, shape::SLAB) } else { roof });
                }
            }
        }
    }
    k.soften((0, y - 3, 0), (k.w - 1, y - 1, k.d - 1));
    for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
        let (sx, sz) = DIR[(dir + 1) % 4];
        let at = |out: i32, along: i32| (cx + dx * out + sx * along, cz + dz * out + sz * along);
        for q in [-4, 4] {
            let (x, z) = at(10, q);
            k.post(x, z, y + 1, y + 6, st(trim, shape::POST));
        }
        for q in -1..=1 {
            let (x, z) = at(5, q);
            k.fill((x, y + 1, z), (x, y + 4, z), LACQUER_BLACK);
            k.put(x, y + 5, z, FRIEZE_GOLD);
        }
        // tall lights below, a face above
        for q in [-2, 0, 2] {
            let (x, z) = at(5, q);
            for h in [10, 11, 12, 16, 17, 18] {
                k.put(x, h, z, GLASS_LANCET);
            }
        }
        let my = 38;
        for a in -6..=6i32 {
            for h in -6..=6i32 {
                let l = (a as f32).hypot(h as f32);
                let (x, z) = at(7, a);
                if l <= 6.3 {
                    k.put(x, my + h, z, if l > 5.4 { BRASS } else if l > 4.4 && l <= 5.4 { ASHLAR_WHITE } else { GLASS_FROST });
                    let hour = (0..12).any(|i| { let t = i as f32 / 12.0 * std::f32::consts::TAU; (t.sin() * 4.9 - a as f32).hypot(t.cos() * 4.9 - h as f32) < 0.55 });
                    let (x, z) = at(8, a);
                    if hour {
                        k.put(x, my + h, z, st(BASALT, shape::PLATE + (dir as u16 + 2) % 4));
                    } else if l > 5.4 {
                        k.put(x, my + h, z, st(BRASS, shape::PLATE + (dir as u16 + 2) % 4));
                    }
                }
            }
        }
        let (x, z) = at(7, 0);
        k.hands(v(x as f32 + 0.5 + dx as f32 * 0.8, my as f32 + 0.5, z as f32 + 0.5 + dz as f32 * 0.8), dir, 4, BASALT);
        // the bell chamber is open on every side
        for q in -3..=3i32 {
            let (x, z) = at(5, q);
            for h in 46..=50 {
                k.put(x, h, z, if h < 50 { AIR } else { st(stone, shape::STAIR_TOP + ((dir + if q < 0 { 3 } else { 1 }) % 4) as u16) });
            }
            if q == 0 {
                k.put(x, 50, z, AIR);
            }
            k.put(x, 46, z, st(BALUSTER_DARK, shape::PANE));
        }
        for q in [-3, 3] {
            let (x, z) = at(5, q);
            k.fill((x, 46, z), (x, 50, z), st(stone, 0));
        }
    }
    k.cone(cx as f32, 53, cz as f32, 6.4, 20, 0.0, roof, Some(st(GOLD, shape::THIN)));
    // ---- those who go round
    const FOLK: [(Id, Id, Id); 13] = [(CARPET_RED, PLASTER_CREAM, GOLD), (ASHLAR_WHITE, PLASTER_CREAM, FRIEZE_GOLD), (STEEL, STEEL, STEEL_DARK), (GLAZED_GREEN, PLASTER_CREAM, THATCH), (GLAZED_LAPIS, PLASTER_CREAM, GLAZED_LAPIS), (SPRUCE, PLASTER_CREAM, SPRUCE), (DAMASK_GOLD, PLASTER_CREAM, BLACK_BRICK), (PLASTER_WHITE, PLASTER_CREAM, PLASTER_WHITE), (DARK_OAK, PLASTER_CREAM, RUST_PLATE), (GLAZED_OXBLOOD, PLASTER_CREAM, DARK_OAK), (HAY, PLASTER_CREAM, THATCH), (BASALT, SKULLS, BASALT), (OBSIDIAN, OBSIDIAN, OBSIDIAN)];
    let mut b = vec![];
    for (i, (robe, face, hat)) in FOLK.into_iter().enumerate() {
        let a = i as f32 / 13.0 * std::f32::consts::TAU;
        let (x, z) = ((a.sin() * 7.9).round() as i16, (-a.cos() * 7.9).round() as i16);
        // (the eighth is the child. The last has nothing in its hood)
        let tall = if i == 7 { 2 } else if i == 12 { 4 } else { 3 };
        for h in 0..tall {
            b.push(([x, h, z], robe));
        }
        for (p, q) in DIR {
            b.push(([x + p as i16, 0, z + q as i16], st(robe, shape::SLAB)));
        }
        b.push(([x, tall, z], if i == 12 { face } else { st(face, shape::POST) }));
        b.push(([x, tall + 1, z], st(hat, shape::SLAB)));
    }
    k.mover(v(cx as f32 + 0.5, y as f32 + 1.0, cz as f32 + 0.5), Motion::Spin { axis: 4, rate: 0.006 }, b);
    // ---- the works: a train of wheels behind the faces, and what drives them
    for (x, h, z, r, ax, rate) in [(3.5f32, 38.5f32, 0.5f32, 4, 0u8, 0.02f32), (2.5, 33.5, 2.5, 1, 0, -0.06), (2.5, 42.6, -3.0, 2, 0, -0.035)] {
        k.gear(v(cx as f32 + x, h, cz as f32 + z), r, ax, rate, if r == 1 { COPPER } else { BRASS }, STEEL_DARK);
    }
    k.gear(v(cx as f32 + 0.5, 25.5, cz as f32 - 0.5), 3, 1, 0.006, BRASS, STEEL_DARK);
    k.post(cx, cz - 1, 21, 44, st(STEEL_DARK, shape::POST));
    let weight = (0..7i16).map(|y| ([0, y, 0], if y < 2 { STEEL_DARK } else { CHAIN })).collect();
    k.mover(v(cx as f32 + 3.5, 21.5, cz as f32 + 3.5), Motion::Slide { axis: 1, far: 2.5, every: 180.0, rest: 0.0, late: 0.0 }, weight);
    let pendulum = (0..=9i16).map(|y| ([0, -y, 0], if y == 9 { BRASS } else { st(BRASS, shape::THIN) })).collect();
    k.mover(v(cx as f32 + 5.5, 44.0, cz as f32 + 4.5), Motion::Swing { axis: 0, far: 0.14, every: 4.0, late: 0.0 }, pendulum);
    // the bell, and a dead man to strike it
    k.fill((cx - 4, 52, cz), (cx + 4, 52, cz), DARK_LOG);
    k.mover(v(cx as f32 + 1.5, 51.8, cz as f32 + 0.5), Motion::Swing { axis: 2, far: 0.05, every: 8.0, late: 0.5 }, bell(2, BRASS, None));
    let dead = vec![([0, -1, 0], st(BASALT, shape::SLAB)), ([0, 0, 0], st(BIO_BONE, shape::POST)), ([0, 1, 0], st(BIO_BONE, shape::POST)), ([0, 2, 0], SKULLS), ([-1, 1, 0], st(BIO_BONE, shape::BEAM_X)), ([1, 1, 0], st(BIO_BONE, shape::BEAM_X)), ([2, 1, 0], STEEL_DARK)];
    k.mover(v(cx as f32 - 3.5, 47.0, cz as f32 + 0.5), Motion::Swing { axis: 1, far: 0.7, every: 8.0, late: 0.0 }, dead);
    // ---- up through it all, in the back corner
    k.winding((cx - 3, cz + 3), 0, 0, 45, STONE_BRICK, stone);
    let q = (cx - 1, cz - 4, cx + 4, cz + 4);
    k.room("hall", (cx - 4, cz - 4, cx + 4, cz + 1), 1, 8);
    k.room("workshop", q, 9, 14);
    k.room("keeper", q, 15, 20);
    k.bench(ST_WORKBENCH, cx - 4, 31, cz - 5, S);
    k.bench(ST_WORKBENCH, cx, 31, cz + 6, N);
    k.prop(p::STOOL, cx as f32 - 2.0, 31.0, cz as f32 - 4.6, 0.0);
    k.prop(p::TOOLBOX, cx as f32 - 5.5, 31.0, cz as f32 - 5.0, 0.0);
    k.place("workshop", (cx - 6, cz - 6, cx + 6, cz + 6), 31);
    for (x, h, z) in [(cx - 5, 44, cz - 5), (cx + 5, 44, cz - 5), (cx - 5, 44, cz + 1), (cx, 44, cz + 5), (cx - 2, 26, cz - 3), (cx + 3, 26, cz + 3)] {
        k.put(x, h, z, st(LANTERN, 1));
    }
    // the door, under a point
    for x in cx - 1..=cx + 1 {
        k.fill((x, 1, cz - 5), (x, 4, cz - 5), DARK_LOG);
        k.put(x, 5, cz - 5, FRIEZE_GOLD);
    }
    k.door(cx, 1, cz - 5, N, DOOR_DARK);
    for (a, b, m) in [(1, 7, PANEL_DARK), (9, 13, STONE_BRICK), (15, 19, DAMASK_GREEN)] {
        k.paper((cx - 4, cz - 4, cx + 4, cz + 4), a, b, m);
    }
    for x in [cx - 2, cx + 2] {
        k.post(x, cz - 6, 0, 6, trim);
        k.put(x, 3, cz - 7, st(LANTERN, 1));
        k.put(x, 4, cz - 7, st(BARS, shape::PANE));
    }
    for (x, d) in [(cx - 1, E), (cx + 1, W)] {
        k.put(x, 7, cz - 6, st(trim, shape::STAIR + d as u16));
        k.put(x, 6, cz - 6, trim);
    }
    k.fill((cx, 6, cz - 6), (cx, 8, cz - 6), trim);
    needle(k, cx, 9, cz - 6, trim);
    k.floor((cx - 2, 0, cx + 2, cz - 6), 0, |_, _| STONE_BRICK);
    k.entry(cx, 0);
    k.storeys = 7;
    k.far([cx - 5, 0, cz - 5], [cx + 6, 53, cz + 6], 0.0, stone, roof, true);
    k.far([cx - 10, 19, cz - 10], [cx + 11, 28, cz + 11], 0.0, stone, trim, false);
    k.far([cx - 7, 30, cz - 7], [cx + 8, 45, cz + 8], 0.0, ASHLAR_WHITE, trim, false);
    k.far([cx - 6, 53, cz - 6], [cx + 7, 73, cz + 7], 1.0, roof, roof, false);
}

fn anatomist(k: &mut Work) {
    // everybody can see. That was the whole idea of the building: it is wider at every floor
    k.sheet(38, 9);
    let (cx, cz) = (k.w / 2, 13);
    let (fx, fz) = (cx as f32, cz as f32);
    let e = |x: i32, z: i32| oct((x - cx) as f32, (z - cz) as f32);
    let black = if k.o.tier >= 3 { BLACK_BRICK } else { BATTEN_TAR };
    let stone = k.pick(&[RUSTIC_DARK, GOTHIC_BRICK]);
    let wall = |y: i32| if y < 4 { 7.2 } else if y < 8 { 8.8 } else if y < 14 { 10.4 } else { 0.0 };
    k.footing((cx - 3, cz - 3, cx + 3, cz + 3), 0, stone);
    k.floor((0, 0, k.w - 1, k.d - 1), 0, |x, z| if e(x, z) <= 8.2 { TILE_OCTAGON } else if (x - cx).abs() <= 1 && z < cz { STONE_BRICK } else { KEEP });
    k.hull((0, 1, 0), (k.w - 1, 13, k.d - 1), |x, y, z| e(x, z) <= wall(y), |x, y, z| {
        let post = ((x - cx).abs() == 3 || (z - cz).abs() == 3) && y > 3;
        if y < 4 { stone } else if y == 4 || y == 8 { FRIEZE_DARK } else if post { DARK_LOG } else if matches!(y, 6 | 10 | 11) { LATTICE } else { black }
    });
    // (each floor rests on brackets from the one below)
    k.soften((0, 2, 0), (k.w - 1, 12, k.d - 1));
    let roof = k.pick(&[ROOF_SCALE, ROOF_ZINC, ROOF_PATINA]);
    k.hull((0, 14, 0), (k.w - 1, 18, k.d - 1), |x, y, z| y >= 14 && e(x, z) <= 11.8 - (y - 14) as f32 * 1.6, |_, _, _| roof);
    k.soften((0, 14, 0), (k.w - 1, 18, k.d - 1));
    // a lantern of clear glass over the table: he only works by daylight, he says
    for y in 14..=25 {
        for z in cz - 5..=cz + 5 {
            for x in cx - 5..=cx + 5 {
                let q = e(x, z);
                let rib = (x - cx).abs() == 2 && (z - cz).abs() >= 3 || (z - cz).abs() == 2 && (x - cx).abs() >= 3;
                if q <= 3.4 {
                    k.put(x, y, z, AIR);
                } else if q <= 4.4 && y > 16 {
                    k.put(x, y, z, if rib || y == 17 || y == 25 { STEEL_DARK } else { GLASS_FROST });
                }
            }
        }
    }
    k.hull((0, 26, 0), (k.w - 1, 30, k.d - 1), |x, y, z| y >= 26 && e(x, z) <= 5.2 - (y - 26) as f32 * 1.1, |_, _, _| roof);
    needle(k, cx, 31, cz, STEEL_DARK);
    // ---- down in the middle of it, the table
    let deep = -5;
    k.hull((0, deep, 0), (k.w - 1, 0, k.d - 1), |x, y, z| y <= 0 && e(x, z) <= 4.4, |_, _, _| TILE_WHITE);
    for z in cz - 4..=cz + 4 {
        for x in cx - 4..=cx + 4 {
            if e(x, z) <= 4.4 {
                k.put(x, deep, z, if (x - cx).abs() + (z - cz).abs() == 2 { GRATE } else { TILE_WHITE });
                if e(x, z) <= 3.4 {
                    k.put(x, 0, z, AIR);
                }
            }
        }
    }
    k.bench(ST_SURGERY, cx, deep + 1, cz, S);
    k.bench(ST_LAB, cx - 3, deep + 1, cz - 1, E);
    k.bench(ST_APOTHECARY, cx + 3, deep + 1, cz - 1, W);
    k.prop(p::IV_STAND, fx + 1.8, deep as f32 + 1.0, fz + 0.2, 0.0);
    k.prop(p::BUCKET, fx - 0.8, deep as f32 + 1.0, fz + 0.6, 0.0);
    k.prop(p::SPECIMEN, fx + 0.5, deep as f32 + 1.0, fz - 2.4, 2.0);
    k.place("surgery", (cx - 3, cz - 3, cx + 3, cz + 3), deep + 1);
    // ---- the galleries, one over the other, and all of them look down
    for (y, r0, r1) in [(4, 4.6f32, 7.9f32), (8, 5.8, 9.5)] {
        for z in 0..k.d {
            for x in 0..k.w {
                let q = e(x, z);
                if q > r0 && q <= r1 {
                    k.put(x, y, z, DARK_OAK);
                }
            }
        }
    }
    for (y, r) in [(1, 4.2f32), (5, 5.4), (9, 6.4)] {
        for z in 0..k.d {
            for x in 0..k.w {
                let q = e(x, z);
                if q <= r && DIR.iter().any(|(a, b)| e(x + a, z + b) > r) && k.c.is_solid(x, y - 1, z) {
                    k.put(x, y, z, st(WROUGHT, shape::PANE));
                }
            }
        }
        for (i, (a, b)) in DIR.into_iter().enumerate() {
            if i == 2 {
                continue; // the stair is there
            }
            let o = [5.6f32, 6.95, 8.6][y as usize / 4];
            for q in [-1.5f32, 1.5] {
                if y == 1 && i == 0 {
                    continue;
                }
                k.prop(if y == 1 { p::STOOL } else { p::BENCH }, fx + 0.5 + a as f32 * o + b as f32 * q, y as f32, fz + 0.5 + b as f32 * o + a as f32 * q, ((i + 2) % 4) as f32);
            }
        }
    }
    k.place("lecture", (cx - 6, cz - 6, cx + 6, cz - 5), 5);
    k.place("lecture", (cx - 7, cz - 7, cx + 7, cz - 6), 9);
    // ---- the stair in a turret of its own at the back, from the table to the top
    let tz = cz + 11;
    for y in deep - 1..=13 {
        for z in tz - 2..=tz + 2 {
            for x in cx - 2..=cx + 2 {
                let edge = (x - cx).abs().max((z - tz).abs()) == 2;
                if y < deep + 1 || edge {
                    k.put(x, y, z, if y > 0 { stone } else { DEEP_COBBLE });
                }
            }
        }
    }
    k.fill((cx - 1, deep + 1, tz - 1), (cx + 1, 13, tz + 1), AIR);
    k.winding((cx, tz), 0, deep + 1, 8, STONE_BRICK, stone);
    k.floor((cx - 1, tz - 1, cx + 1, tz + 1), deep, |_, _| STONE_BRICK);
    k.put(cx - 1, deep + 1, tz - 1, st(STONE_BRICK, shape::SLAB));
    k.put(cx - 1, 8, tz - 1, STONE_BRICK);
    k.cone(fx, 14, tz as f32, 3.4, 9, 0.0, roof, Some(st(STEEL_DARK, shape::THIN)));
    for (y, to) in [(deep + 1, cz + 5), (1, cz + 7), (5, cz + 8), (9, cz + 9)] {
        // off it at each floor, from the corner where it is level, by a passage as long as it has to be
        for z in to..=tz - 2 {
            for x in cx - 2..=cx {
                k.put(x, y - 1, z, if y > 1 { DARK_OAK } else { STONE_BRICK });
                k.fill((x, y, z), (x, y + 3, z), if x == cx - 1 { AIR } else { stone });
                k.put(x, y + 3, z, stone);
            }
        }
    }
    k.fill((cx - 1, deep + 1, cz + 4), (cx - 1, deep + 3, cz + 4), AIR);
    k.door(cx - 1, deep + 1, cz + 4, S, DOOR_WHITE);
    k.put(cx - 1, deep + 3, cz + 4, TILE_WHITE);
    // ---- where they are kept beforehand, and where what is left goes
    k.fill((cx + 1, deep - 1, cz + 5), (cx + 8, -1, cz + 9), DEEP_COBBLE);
    k.fill((cx + 2, deep + 1, cz + 6), (cx + 7, -2, cz + 8), AIR);
    k.fill((cx, deep + 1, cz + 7), (cx + 1, deep + 2, cz + 7), AIR);
    k.floor((cx + 2, cz + 6, cx + 7, cz + 8), deep, |_, _| TILE_WHITE);
    for z in [6.5, 8.5] {
        k.prop(p::STRETCHER, fx + 6.9, deep as f32 + 1.0, fz + z, 3.0);
    }
    k.prop(p::SPECIMEN, fx + 3.6, deep as f32 + 1.0, fz + 8.6, 0.0);
    k.put(cx + 5, -2, cz + 7, st(LANTERN, 1));
    k.place("coldroom", (cx + 2, cz + 6, cx + 7, cz + 8), deep + 1);
    // the last professor. He left himself to the college, and turns to look at whoever comes in late
    let bone = |y: i16, s: State| ([0, y, 0], s);
    let mut b: Vec<_> = (0..7i16).map(|y| bone(-y, CHAIN)).collect();
    b.extend([bone(-7, SKULLS), bone(-8, st(BIO_BONE, shape::POST)), bone(-9, st(BIO_BONE, 0)), bone(-10, st(BIO_BONE, shape::THIN)), bone(-11, st(BIO_BONE, shape::THIN))]);
    b.extend([-1i16, 1].map(|a| ([a, -8, 0], st(BIO_BONE, shape::SLAB_TOP))));
    b.extend([-1i16, 1].map(|a| ([a, -9, 0], st(BIO_BONE, shape::THIN))));
    k.mover(v(fx + 0.5, 25.0, fz + 0.5), Motion::Swing { axis: 1, far: 2.0, every: 41.0, late: 0.0 }, b);
    for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
        k.hang(cx + a * 2, 16, cz + b * 2, 2, st(LANTERN, 1));
        k.put(cx + a * 4, 3, cz + b * 4, st(LANTERN, 1));
        k.put(cx + a * 5, 7, cz + b * 5, st(LANTERN, 1));
    }
    // ---- the door, with two of his better pieces beside it
    let z = cz - 7;
    for x in cx - 1..=cx + 1 {
        k.fill((x, 1, z), (x, 3, z), stone);
    }
    k.door(cx, 1, z, N, DOOR_DARK);
    for q in [-1, 1] {
        k.put(cx + q * 2, 1, z - 2, RUSTIC_DARK);
        k.prop(p::STATUE, (cx + q * 2) as f32 + 0.5, 2.0, z as f32 - 1.5, 0.0);
        k.put(cx + q, 3, z - 1, st(LANTERN, 1));
    }
    k.sign(cx, 5, z - 2, N);
    k.entry(cx, 0);
    k.storeys = 4;
}

fn witchfinder(k: &mut Work) {
    // he took the shape of it from one of them. He took everything from one of them
    k.sheet(50, 8);
    let (cx, cz) = (k.w / 2, 13);
    let (fx, fz) = (cx as f32, cz as f32);
    k.family(if k.o.tier < 3 { 1 } else { 3 });
    let felt = k.pick(&[ROOF_BLACK, ROOF_SCALE, ROOF_SLATE]);
    (k.s.roof, k.s.shutter, k.s.glass) = (felt, AIR, GLASS_AMBER);
    if k.o.tier < 3 {
        (k.s.base, k.s.wall, k.s.upper) = (RUSTIC_DARK, BLACK_BRICK, FRAME_DIAG);
    }
    let (x0, z0, x1, z1) = (cx - 6, cz - 5, cx + 6, cz + 5);
    k.house_with(vec![Wing { cut: 2, ..Wing::new(x0, z0, x1, z1, 2, Roof::None) }], vec![0, 6, 12], Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    let s = k.s.clone();
    // ---- the hat: a brim that droops, a crown that leans and at last falls over
    let brim = 13;
    for z in 0..k.d {
        for x in 0..k.w {
            let q = (x as f32 - fx).hypot(z as f32 - fz);
            if q <= 11.0 {
                let y = brim as f32 + 0.5 - (q / 11.0).powi(3) * 2.4;
                let up = (y * 2.0).round() as i32;
                k.put(x, up.div_euclid(2), z, if up % 2 == 1 { felt } else { st(felt, shape::SLAB) });
                if q < 7.5 {
                    k.put(x, brim - 1, z, felt);
                }
            }
        }
    }
    let side = if k.r.chance(0.5) { 1.0f32 } else { -1.0 };
    // how thick it is at a height, and how far it has gone over
    let thick = |y: f32| outline(&[(13.0, 7.2), (17.0, 5.9), (22.0, 4.5), (28.0, 3.0)], y);
    let bent = |y: f32| side * outline(&[(13.0, 0.0), (18.0, 0.5), (23.0, 1.6), (28.0, 3.6)], y);
    k.hull((0, brim, 0), (k.w - 1, 28, k.d - 1), |x, y, z| (brim..=28).contains(&y) && (x as f32 - fx - bent(y as f32)).hypot((z as f32 - fz) * 1.04) <= thick(y as f32), |x, y, z| if (x * 5 + y * 3 + z * 7).rem_euclid(23) == 0 { ROOF_WOOD } else { felt });
    k.curve(&[(v(fx + 0.5 + side * 3.2, 27.4, fz + 0.5), 2.9), (v(fx + 0.5 + side * 4.8, 30.0, fz + 0.5), 2.3), (v(fx + 0.5 + side * 7.4, 31.6, fz + 0.5), 1.6), (v(fx + 0.5 + side * 9.6, 30.2, fz + 0.5), 1.0), (v(fx + 0.5 + side * 10.4, 28.0, fz + 0.5), 0.55)], felt);
    k.soften((0, brim + 1, 0), (k.w - 1, 36, k.d - 1));
    k.disc(fx, fz, 6.4, 12, DARK_OAK);
    k.hull((0, brim + 1, 0), (k.w - 1, brim + 2, k.d - 1), |x, y, z| y > brim && y < brim + 3 && (x as f32 - fx).hypot(z as f32 - fz) <= 7.2, |_, _, _| LACQUER_BLACK);
    k.hull((0, brim + 1, 0), (k.w - 1, brim + 2, k.d - 1), |x, y, z| y > brim && y < brim + 3 && (x as f32 - fx).hypot(z as f32 - fz) <= 6.0, |_, _, _| AIR);
    for a in -2..=2i32 {
        for h in 0..=3 {
            if a.abs() == 2 || h == 0 || h == 3 {
                k.put(cx + a, brim + h, cz - 8, RIVETED);
            }
        }
    }
    k.fill((cx - 1, brim + 1, cz - 7), (cx + 1, brim + 2, cz - 7), GLASS_AMBER);
    k.level((0, 0, k.w - 1, k.d - 1), 19, DARK_OAK);
    // two small lights high up, that are lit late
    for q in [-2, 2] {
        for z in 0..cz {
            if k.c.is_solid(cx + q, 21, z) {
                k.fill((cx + q, 21, z), (cx + q, 22, z), GLASS_AMBER);
                break;
            }
        }
    }
    // ---- inside: a table for asking at, then paper, then more paper, then him
    k.winding((cx, cz + 2), 0, 0, 19, s.stair, DARK_LOG);
    k.fill((x0, -7, z0), (x1, -1, z1), DEEP_COBBLE);
    k.fill((x0 + 1, -5, z0 + 1), (x1 - 1, -1, z1 - 1), AIR);
    k.flight((x1 - 1, -5, z0 + 8), N, 6, 1, STONE_BRICK, KEEP);
    k.room("interrogation", (x0 + 1, z0 + 1, cx - 2, z1 - 1), 1, 6);
    k.room("police", (cx - 1, z0 + 1, x1 - 3, cz - 1), 1, 6);
    k.room("archive", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 7, 12);
    for z in [cz - 3, cz - 1, cz + 1, cz + 3] {
        for (x, to) in [(cx - 5, cx - 3), (cx + 3, cx + 5)] {
            for x in x..=to {
                if k.free(x, 7, z) && k.free(x, 8, z) {
                    k.fill((x, 7, z), (x, 9, z), BOOKSHELF);
                }
            }
        }
    }
    k.bench(ST_DESK, cx, 7, z0 + 2, S);
    k.bench(ST_LECTERN, cx + 3, 13, cz - 3, W);
    k.bench(ST_DESK, cx - 3, 13, cz - 3, E);
    k.supper(p::TABLE, fx - 2.4, 13.0, fz + 1.6, true, p::CHAIR, &[p::CANDLES, p::BOOK]);
    k.prop(p::GOODS, fx + 4.4, 13.0, fz + 1.8, 3.0);
    k.place("library", (cx - 5, cz - 5, cx + 5, cz + 4), 13);
    k.room("garret", (cx - 3, cz - 3, cx + 3, cz), 20, 24);
    for (x, y, z) in [(cx - 3, 18, cz - 3), (cx + 3, 18, cz - 3), (cx - 3, 18, cz + 3)] {
        k.put(x, y, z, st(LANTERN, 1));
    }
    k.paper((x0, z0, x1, z1), 1, 5, STONE_BRICK);
    k.paper((x0, z0, x1, z1), 7, 11, PANEL_DARK);
    // ---- under it: four doors, and a tank just as deep as somebody standing up
    k.room("cells", (x0 + 1, z0 + 1, cx + 1, z1 - 1), -5, -1);
    k.fill((x1 - 4, -5, z0 + 1), (x1 - 2, -5, z0 + 3), RUSTIC_DARK);
    k.fill((x1 - 3, -6, z0 + 2), (x1 - 3, -5, z0 + 2), WATER);
    // ---- in front: he weighs them against the book. The book is iron
    let post = (cx - 8, 4);
    k.fill((post.0, 0, post.1), (post.0, 8, post.1), DARK_LOG);
    k.put(post.0, 9, post.1, st(STEEL_DARK, shape::POST));
    let mut b = vec![];
    for a in -3..=3i16 {
        b.push(([a, 0, 0], st(STEEL_DARK, shape::BEAM_X)));
    }
    for q in [-3i16, 3] {
        b.extend((1..=3i16).map(|y| ([q, -y, 0], CHAIN)));
        for a in -1..=1i16 {
            for c in -1..=1i16 {
                b.push(([q + a, -4, c], st(RUST_HEAVY, shape::SLAB)));
            }
        }
    }
    b.push(([-3, -3, 0], st(BLACK_BRICK, 0)));
    b.push(([3, -3, 0], st(DARK_OAK, shape::STAIR + E as u16)));
    k.mover(v(post.0 as f32 + 0.5, 9.5, post.1 as f32 - 0.6), Motion::Swing { axis: 2, far: 0.09, every: 9.0, late: 0.0 }, b);
    // and the posts, one for each year. The last has not been used
    for (i, (x, z)) in [(cx + 5, 3), (cx + 8, 2), (cx + 7, 5), (cx + 10, 5), (cx + 9, 8)].into_iter().enumerate() {
        let new = i == 4;
        let h = k.r.int(5, 7);
        k.fill((x, 0, z), (x, h, z), if new { SPRUCE_LOG } else { BASALT });
        k.put(x, h - 2, z - 1, st(RUST_HEAVY, shape::BEAM_Z));
        for (a, b) in [(-1, 0), (1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)] {
            if new {
                k.soft(x + a, 1, z + b, st(SPRUCE_LOG, if b == 0 { shape::BEAM_X } else { shape::BEAM_Z }));
            } else {
                k.put(x + a, 0, z + b, ASH);
                let deep = if k.r.chance(0.5) { shape::SLAB } else { shape::CARPET };
                k.soft(x + a, 1, z + b, st(ASH, deep));
            }
        }
    }
    for z in 0..z0 {
        for x in cx - 1..=cx + 1 {
            k.put(x, 0, z, COBBLE);
        }
    }
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([x0, 0, z0], [x1 + 1, 12, z1 + 1], 0.0, s.upper, felt, true);
    k.far([cx - 10, 12, cz - 10], [cx + 11, 14, cz + 11], 0.0, felt, felt, false);
    k.far([cx - 7, 14, cz - 7], [cx + 8, 30, cz + 8], 0.7, felt, felt, false);
}

/// Somebody very tall in a hood, with the hem of the robe at the ground: the middle of it, how high, and where
/// the hands are held out to. The robe is hollow and hangs in folds, and there is nothing in the hood.
fn mourner(k: &mut Work, (cx, cz): (f32, f32), h: f32, hands: [glam::Vec3; 2], robe: Id) {
    let girth = |y: f32| outline(&[(0.0, 5.2), (0.08, 4.7), (0.3, 3.8), (0.55, 3.4), (0.66, 3.7), (0.73, 3.1), (0.79, 2.1)], y / h);
    let head = v(cx, h * 0.865, cz - 0.9);
    let inside = |x: i32, y: i32, z: i32| {
        let (dx, fy, dz) = (x as f32 - cx, y as f32, z as f32 - cz);
        let fold = if fy < h * 0.6 { 1.0 + 0.13 * (dx.atan2(dz) * 8.0).cos() } else { 1.0 };
        let q = v(x as f32, fy, z as f32) - head;
        // (the hood comes to a point behind)
        dx.hypot(dz * 1.08) <= girth(fy) * fold && fy <= h * 0.79 || (q / v(2.75, 3.3, 3.1)).length() <= 1.0 || ((q - v(0.0, 1.4, 2.2)) / v(1.5, 1.7, 2.2)).length() <= 1.0
    };
    let (x0, x1, z0, z1) = ((cx - 6.0) as i32, (cx + 6.0) as i32, (cz - 6.0) as i32, (cz + 6.0) as i32);
    k.hull((x0, 1, z0), (x1, h as i32 + 1, z1), |x, y, z| y <= h as i32 + 1 && inside(x, y, z), |_, _, _| robe);
    for y in (h * 0.74) as i32..=(h * 0.96) as i32 {
        for z in z0..=(cz as i32) {
            for x in x0..=x1 {
                let q = v(x as f32, y as f32, z as f32) - head;
                if (q.x / 1.9).powi(2) + ((q.y + 0.5) / 2.3).powi(2) <= 1.0 && q.z < 0.2 {
                    k.put(x, y, z, if q.z < -1.0 { KEEP } else { OBSIDIAN });
                }
            }
        }
    }
    k.soften((x0, (h * 0.7) as i32, z0), (x1, h as i32 + 2, z1));
    for (i, to) in hands.into_iter().enumerate() {
        let q = if i == 0 { -1.0 } else { 1.0 };
        let shoulder = v(cx + 0.5 + (to.x - cx).signum() * 1.8, h * 0.65, cz + q * 1.6);
        let elbow = shoulder.lerp(to, 0.55) - glam::Vec3::Y * 2.2;
        k.curve(&[(shoulder, 1.6), (elbow, 1.9), (to - (to - elbow).normalize() * 1.2, 1.7)], robe);
        k.limb(to - (to - elbow).normalize() * 1.4, to, 0.8, 0.8, BIO_BONE);
    }
}

fn grave_gate(k: &mut Work) {
    // they were here before the graves. The keeper has a room in their hands, and says they have never dropped it
    k.sheet(36, 9);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let robe = k.pick(&[GNEISS, ASHLAR_GREY, GNEISS]);
    let hem = 6.0f32;
    k.floor((0, 9, w - 1, d - 1), 0, |x, z| if (x - cx).abs() <= 1 { GRAVEL } else if (x * 7 + z * 3) % 9 == 0 { COARSE_DIRT } else { MOSS });
    k.floor((0, 0, w - 1, 9), 0, |x, z| if (x + z) % 4 == 0 { MOSSY_COBBLE } else { COBBLE });
    let y0 = 9;
    let hold = |x: f32, z: f32| v(cx as f32 + 0.5 + x, y0 as f32 - 0.4, z);
    mourner(k, (5.0, hem), 25.0, [hold(-4.4, 2.6), hold(-4.4, 9.0)], robe);
    mourner(k, (w as f32 - 6.0, hem), 25.0, [hold(4.4, 2.6), hold(4.4, 9.0)], robe);
    // ---- the room they hold: a bed, a stove, and a book with a line for everybody
    let (x0, x1, z0, z1) = (cx - 4, cx + 4, 2, 9);
    k.floor((x0, z0, x1, z1), y0, |x, z| if x == x0 || x == x1 || z == z0 || z == z1 { DARK_LOG } else { DARK_OAK });
    for y in y0 + 1..=y0 + 4 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                let glass = b && (x - cx).abs() % 3 != 1 && (x - cx).abs() < 4 && (y == y0 + 2 || y == y0 + 3);
                k.put(x, y, z, if a && b || y == y0 + 4 && (a || b) { DARK_LOG } else if glass { GLASS_AMBER } else if a || b { if k.o.tier >= 2 { FRAME_CROSS } else { BATTEN_DARK } } else { AIR });
            }
        }
    }
    k.s.gable = BATTEN_DARK;
    let slate = k.pick(&[ROOF_SCALE, ROOF_SLATE, ROOF_MOSS]);
    k.roof((x0, z0, x1, z1), y0 + 4, Roof::Gable, slate, 1);
    k.fill((x1 - 1, y0 + 5, z1 - 1), (x1 - 1, y0 + 12, z1 - 1), DEEP_COBBLE);
    k.smoke(x1 - 1, y0 + 13, z1 - 1);
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), y0 + 5, |_, _| DARK_OAK);
    // up through the one on the left, and out of his sleeve
    for x in 7..x0 {
        k.fill((x, y0 - 1, 4), (x, y0 + 4, 6), robe);
    }
    k.winding((5, 6), 0, 0, y0, STONE_BRICK, robe);
    k.fill((6, y0 + 1, 5), (x0, y0 + 3, 5), AIR);
    k.floor((6, 5, x0, 5), y0, |_, _| DARK_OAK);
    // (in at the front of him, where the robe falls open)
    k.fill((4, 1, 0), (5, 3, 4), AIR);
    k.fill((4, 3, 1), (5, 4, 2), robe);
    k.door(4, 1, 2, N, DOOR_PLANK);
    k.fill((5, 1, 2), (5, 2, 2), robe);
    k.put(3, 3, 0, st(LANTERN, 0));
    k.put(3, 2, 0, st(robe, shape::POST));
    k.put(3, 1, 0, st(robe, shape::POST));
    k.door(x0, y0 + 1, 5, W, DOOR_PLANK);
    k.put(x0, y0 + 3, 5, DARK_LOG);
    k.bench(ST_DESK, cx, y0 + 1, z0 + 1, S);
    k.room("keeper", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y0 + 1, y0 + 5);
    // the gate itself stands open, with a lamp in the middle of it
    for q in [-1, 1] {
        for z in 5..=8 {
            for y in 1..=5 {
                k.put(cx + q * 4, y, z, st(WROUGHT, shape::PANE));
            }
        }
        k.fill((cx + q * 4, 1, 4), (cx + q * 4, 6, 4), st(STEEL_DARK, shape::POST));
        k.prop(p::BENCH, (cx + q * 3) as f32 + 0.3, 1.0, 11.4, if q < 0 { 1.0 } else { 3.0 });
    }
    k.hang(cx, y0 - 1, 5, 3, st(LANTERN, 1));
    // ---- those who are kept. A few have a bell on a string, in case
    for z in 9..d {
        for x in [0, w - 1] {
            k.put(x, 1, z, if z % 6 == 3 { GOTHIC_BRICK } else { st(WROUGHT, shape::PANE) });
            if z % 6 == 3 {
                k.put(x, 2, z, st(GOTHIC_TRIM, shape::POST));
            }
        }
    }
    for x in 0..w {
        k.put(x, 1, d - 1, st(WROUGHT, shape::PANE));
    }
    let end = d - 11;
    let mut rung = false;
    for z in (14..end).step_by(4) {
        for x in [3, 6, 9, w - 10, w - 7, w - 4] {
            if k.r.chance(0.14) {
                continue;
            }
            k.put(x, 0, z + 1, COARSE_DIRT);
            k.put(x, 0, z + 2, COARSE_DIRT);
            if k.r.chance(0.25) {
                needle(k, x, 1, z, GOTHIC_TRIM);
            } else {
                k.prop(p::TOMBSTONE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
            }
            if k.r.chance(0.3) || !rung {
                // the string goes down through a pipe
                k.fill((x + 1, 1, z), (x + 1, 2, z), st(DARK_LOG, shape::THIN));
                k.put(x + 1, 1, z + 1, st(PIPES, shape::THIN));
                let ring = !rung;
                rung = true;
                k.mover(v(x as f32 + 1.5, 3.0, z as f32 + 0.5), Motion::Swing { axis: 2, far: if ring { 0.5 } else { 0.02 }, every: if ring { 0.9 } else { 6.0 }, late: 0.0 }, vec![([0, -1, 0], st(BRASS, shape::POST))]);
            } else if k.r.chance(0.3) {
                let f = k.pick(&[SNOWDROP, SPIDER_LILY, CROCUS]);
                k.put(x, 1, z + 1, f);
            }
        }
    }
    // one is open, and has a ladder in it
    k.fill((w - 9, -3, 12), (w - 8, 0, 12), AIR);
    k.fill((w - 9, -4, 12), (w - 8, -4, 12), COARSE_DIRT);
    k.ladder(w - 9, 12, -3, 0, W);
    k.put(w - 6, 1, 12, st(COARSE_DIRT, 0));
    k.put(w - 7, 1, 11, st(COARSE_DIRT, shape::SLAB));
    k.prop(p::BARROW, w as f32 - 4.0, 1.0, 11.4, 1.0);
    // ---- and the house at the end, for a family that used to be large
    let (hx0, hx1, hz0, hz1) = (cx - 4, cx + 4, end, d - 3);
    k.fill((hx0, -7, hz0), (hx1, 0, hz1), DEEP_COBBLE);
    for y in 1..=6 {
        for z in hz0..=hz1 {
            for x in hx0..=hx1 {
                let (a, b) = (x == hx0 || x == hx1, z == hz0 || z == hz1);
                k.put(x, y, z, if a && b { GOTHIC_TRIM } else if a || b { if y == 1 { RUSTIC_DARK } else if y == 5 { BLIND_ARCH } else { GOTHIC_BRICK } } else { AIR });
            }
        }
    }
    k.s.gable = GOTHIC_BRICK;
    k.roof((hx0, hz0, hx1, hz1), 6, Roof::Steep, ROOF_SLATE, 1);
    for (x, z) in [(hx0, hz0), (hx1, hz0), (hx0, hz1), (hx1, hz1)] {
        needle(k, x, 7, z, GOTHIC_TRIM);
    }
    k.door(cx, 1, hz0, N, DOOR_BLACK);
    k.put(cx, 3, hz0, MEDALLION_DARK);
    for q in [-1, 1] {
        k.put(cx + q * 2, 3, hz0, GLASS_LANCET);
        k.prop(p::BRAZIER, (cx + q * 3) as f32 + 0.5, 1.0, hz0 as f32 - 1.0, 0.0);
    }
    k.fill((hx0 + 1, -5, hz0 + 1), (hx1 - 1, -1, hz1 - 1), AIR);
    k.floor((hx0 + 1, hz0 + 1, hx1 - 1, hz1 - 1), 0, |_, _| TILE_CHECK);
    k.flight((hx1 - 1, -5, hz0 + 6), N, 6, 1, STONE_BRICK, KEEP);
    k.bench(ST_ALTAR, cx - 1, 1, hz1 - 1, N);
    k.prop(p::PEW, cx as f32 - 1.0, 1.0, hz0 as f32 + 3.0, 2.0);
    k.prop(p::CANDLES, cx as f32 + 1.4, 1.0, hz1 as f32 - 0.6, 0.0);
    k.put(cx - 1, 5, hz0 + 3, st(LANTERN, 1));
    k.room("crypt", (hx0 + 1, hz0 + 1, hx1 - 2, hz1 - 2), -5, 0);
    k.place("shrine", (hx0 + 1, hz0 + 1, hx1 - 1, hz1 - 1), 1);
    for (x, z) in [(2, 12), (w - 3, end - 2), (2, d - 5), (w - 4, d - 5)] {
        let t = if k.r.chance(0.6) { Tree::Dead } else { Tree::DarkOak };
        k.tree(t, x, 1, z);
    }
    k.meadow((1, 10, w - 2, d - 2), 1, 0.12, &[SHORT_GRASS, FERN, THISTLE, DEAD_BUSH]);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([1, 0, 1], [10, 19, 10], 0.4, robe, robe, false);
    k.far([w - 10, 0, 1], [w - 1, 19, 10], 0.4, robe, robe, false);
    k.far([x0, y0, z0], [x1 + 1, y0 + 5, z1 + 1], 0.0, FRAME_CROSS, slate, true);
    k.far([x0, y0 + 5, z0], [x1 + 1, y0 + 15, z1 + 1], 0.8, slate, slate, false);
    k.far([hx0, 0, hz0], [hx1 + 1, 7, hz1 + 1], 0.0, GOTHIC_BRICK, ROOF_SLATE, false);
}

fn alchemist(k: &mut Work) {
    // every room was built after the one under it had burned, and by a different master
    k.sheet(50, 8);
    let (cx, cz) = (k.w / 2 + 1, 11);
    let lean = if k.r.chance(0.5) { 1.0f32 } else { -1.0 };
    // middle, half as wide, from where to where, of what
    let rooms = [((cx as f32, cz as f32), 5.4f32, 0, 6, RUSTIC_DARK, DEEP_COBBLE), ((cx as f32 + 0.8 * lean, cz as f32 - 0.6), 6.2, 7, 13, DARK_LOG, FRAME_CROSS), ((cx as f32 - 0.8 * lean, cz as f32 + 0.4), 5.2, 14, 20, BRASS, VERDIGRIS), ((cx as f32, cz as f32), 5.6, 21, 23, BRASS, ROOF_PATINA)];
    k.footing((cx - 3, cz - 3, cx + 3, cz + 3), 0, RUSTIC_DARK);
    for ((x0, z0), r, a, b, trim, m) in rooms {
        k.hull((0, a.max(1), 0), (k.w - 1, b, k.d - 1), |x, y, z| y <= b && (x as f32 - x0).hypot(z as f32 - z0) <= r, |x, y, z| if y == a || y == b { trim } else if (x * 3 + z * 5 + y).rem_euclid(19) == 0 && m == DEEP_COBBLE { MOSSY_COBBLE } else { m });
        k.disc(x0, z0, r, a, if a == 0 { TILE_SLATE } else { DARK_OAK });
        k.ring(x0, z0, r - 0.6, r, a, trim);
        k.about(x0, z0, r, 8, 0.0625, |c, x, z, _| {
            if c.is_solid(x, a + 3, z) {
                c.fill((x, a + 2, z), (x, a + 4, z), GLASS_GREEN);
            }
        });
    }
    k.soften((0, 5, 0), (k.w - 1, 24, k.d - 1));
    // struts, because it was never meant to be so tall
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.strut((cx + a * 4, 3, cz + b * 4), (cx + a * 5, 7, cz + b * 4), DARK_LOG);
    }
    // ---- the glass room on top, and what he looks at the sky through it with
    let ty = 24;
    k.hull((0, ty, 0), (k.w - 1, ty + 7, k.d - 1), |x, y, z| y >= ty && (v(x as f32 - cx as f32, (y - ty) as f32 * 0.86, z as f32 - cz as f32)).length() <= 5.8, |x, _, z| if (x - cx) % 3 == 0 && (z - cz).abs() > 1 || (z - cz) % 3 == 0 && (x - cx).abs() > 1 { BRASS } else { GLASS_GREEN });
    k.put(cx, ty + 7, cz, BRASS);
    k.post(cx, cz, ty + 8, ty + 9, st(BRASS, shape::POST));
    // three rings, one inside another, and none of them agree
    let hub = v(cx as f32 + 0.5, ty as f32 + 14.0, cz as f32 + 0.5);
    k.post(cx, cz, ty + 10, ty + 13, st(BRASS, shape::THIN));
    for (r, axis, rate, m) in [(4.6f32, 0u8, 0.05f32, BRASS), (3.5, 1, -0.08, COPPER), (2.4, 2, 0.12, GOLD)] {
        let mut b = vec![];
        for a in -5..=5i16 {
            for c in -5..=5i16 {
                let q = (a as f32).hypot(c as f32);
                if q <= r + 0.4 && q > r - 0.6 {
                    b.push((match axis { 0 => [a, c, 0], 1 => [0, a, c], _ => [a, c, 0] }, m));
                }
            }
        }
        k.mover(hub, Motion::Spin { axis: if axis == 2 { 1 } else { axis }, rate }, b);
    }
    k.mover(hub, Motion::Spin { axis: 1, rate: 0.01 }, vec![([0, 0, 0], CRYSTAL_GREEN)]);
    // ---- the still. It has been dripping for eleven years into the same glass
    let (sx, sz) = (4.5f32, 7.5f32);
    k.ball(v(sx, 17.5, sz), v(3.2, 3.4, 3.2), COPPER);
    k.curve(&[(v(sx, 20.5, sz), 1.2), (v(sx - 0.4, 23.6, sz - 0.8), 0.95), (v(sx - 0.6, 24.6, sz - 3.0), 0.8), (v(sx - 0.8, 21.0, sz - 4.6), 0.7), (v(sx - 0.8, 12.0, sz - 4.8), 0.6), (v(sx - 0.8, 6.4, sz - 4.8), 0.55)], COPPER);
    k.fill((3, 13, 6), (5, 13, 8), RIVETED);
    k.fill((4, 12, 7), (4, 12, 7), EMBER);
    for x in 5..cx - 3 {
        k.put(x, 15, 7, st(DARK_LOG, 0));
        k.put(x, 12, 8, st(DARK_LOG, 0));
        k.put(x, 17, 8, if x < cx - 4 { st(COPPER, 0) } else { COPPER });
    }
    k.strut((cx - 5, 8, 8), (5, 12, 8), DARK_LOG);
    let glass = v(sx - 0.7, 3.4, sz - 4.8);
    k.ball(glass, v(2.5, 2.4, 2.5), GLASS_GREEN);
    k.ball(glass - v(0.0, 0.6, 0.0), v(1.5, 1.3, 1.5), CRYSTAL_GREEN);
    k.floor((2, 1, 5, 4), 0, |_, _| RIVETED);
    for (x, z) in [(2, 1), (5, 1), (2, 4), (5, 4)] {
        k.put(x, 1, z, st(STEEL_DARK, shape::POST));
    }
    // ---- the door
    let z = cz - 5;
    for x in cx - 1..=cx + 1 {
        k.fill((x, 1, z), (x, 4, z), DARK_LOG);
        k.fill((x, 1, z - 1), (x, 4, z - 1), KEEP);
    }
    k.door(cx, 1, z, N, DOOR_GREEN);
    for x in [cx - 1, cx + 1] {
        k.put(x, 3, z - 1, st(LANTERN, 1));
        k.put(x, 4, z - 1, st(BRASS, shape::BEAM_Z));
    }
    k.sign(cx, 5, z - 1, N);
    // ---- up the back of it, and a room to each master
    k.ladder(cx - 4, cz, -6, 1, W);
    k.winding((cx, cz + 2), 0, 0, 21, STONE_BRICK, DARK_LOG);
    let q = |r: i32| (cx - r, cz - r, cx + r, cz);
    k.room("apothecary", q(4), 1, 6);
    k.room("lab", (cx - 5, cz - 5, cx + 5, cz), 8, 13);
    k.room("study", q(4), 15, 20);
    k.prop(p::TELESCOPE, cx as f32 + 0.5, 22.0, cz as f32 - 2.6, 0.0);
    k.prop(p::DESK, cx as f32 - 2.8, 22.0, cz as f32 - 0.6, 1.0);
    k.prop(p::STOOL, cx as f32 - 1.6, 22.0, cz as f32 - 0.6, 3.0);
    k.prop(p::BED, cx as f32 + 3.4, 22.0, cz as f32 + 0.5, 0.0);
    k.place("observatory", (cx - 4, cz - 4, cx + 4, cz), 22);
    k.put(cx - 2, 24, cz + 2, st(LANTERN, 0));
    k.put(cx - 2, 23, cz + 2, st(BRASS, shape::POST));
    k.put(cx - 2, 22, cz + 2, st(BRASS, shape::POST));
    // the cellar is where he keeps the one that he found in the field. He has got it to go again
    k.fill((cx - 5, -7, cz - 5), (cx + 5, -1, cz + 5), DEEP_COBBLE);
    k.fill((cx - 4, -6, cz - 4), (cx + 4, -2, cz + 4), AIR);
    k.ladder(cx - 4, cz, -6, 0, W);
    k.bench(ST_VAT, cx + 3, -6, cz + 1, W);
    k.bench(ST_LAB, cx, -6, cz - 4, S);
    k.bench(ST_LAB, cx + 2, -6, cz - 4, S);
    k.prop(p::SPECIMEN, cx as f32 - 1.0, -6.0, cz as f32 + 4.2, 0.0);
    k.prop(p::SPECIMEN, cx as f32 + 0.6, -6.0, cz as f32 + 4.2, 0.0);
    k.prop(p::BOOK_STACK, cx as f32 - 2.4, -6.0, cz as f32 + 4.0, 0.0);
    for z in [cz - 2, cz + 4] {
        k.put(cx + 4, -4, z, st(BIO_CONDUIT, shape::PANEL + E as u16));
        k.put(cx + 4, -5, z, st(BIO_CONDUIT, shape::PANEL + E as u16));
    }
    k.put(cx + 1, -2, cz + 1, st(LANTERN, 1));
    k.place("lab", (cx - 4, cz - 4, cx + 4, cz + 4), -6);
    let z = cz - 5;
    k.floor((cx - 1, 0, cx + 1, z - 1), 0, |_, _| COBBLE);
    for i in 0..2 {
        k.prop(p::BARREL, cx as f32 + 3.2 + i as f32 * 1.3, 1.0, 4.4 + i as f32, 0.0);
    }
    k.smoke(4, 25, 4);
    k.entry(cx, 0);
    k.storeys = 5;
    k.far([cx - 5, 0, cz - 5], [cx + 6, 7, cz + 6], 0.0, DEEP_COBBLE, DEEP_COBBLE, true);
    k.far([cx - 6, 7, cz - 6], [cx + 7, 14, cz + 7], 0.0, FRAME_CROSS, DARK_LOG, true);
    k.far([cx - 5, 14, cz - 5], [cx + 6, 24, cz + 6], 0.0, VERDIGRIS, VERDIGRIS, true);
    k.far([cx - 5, 24, cz - 5], [cx + 6, 31, cz + 6], 0.6, GLASS_GREEN, BRASS, false);
    k.far([2, 14, 4], [8, 21, 11], 0.0, COPPER, COPPER, false);
}

fn organ(k: &mut Work) {
    // the largest pipe sounds when nobody is playing. They have put a mattress down it, and it still does
    k.sheet(48, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    k.family(if k.o.tier < 3 { 4 } else { 0 });
    let slate = k.pick(&[ROOF_SCALE, ROOF_SLATE, ROOF_BLACK]);
    (k.s.roof, k.s.glass) = (slate, GLASS_LANCET);
    let (x0, x1, z0, z1) = (4, w - 5, 7, d - 4);
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 1, Roof::Steep)], vec![0, 10], Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    // ---- the case: a chest for the wind, and the pipes on top of it, the front of the whole house
    let (tin, brass) = if k.o.tier < 2 { (STEEL, COPPER) } else { (IRON, BRASS) };
    let case = DARK_OAK;
    for z in 2..=6 {
        for x in 1..=w - 2 {
            for y in 1..=7 {
                let edge = x == 1 || x == w - 2 || z == 2 || z == 6;
                k.put(x, y, z, if y == 7 { FRIEZE_DARK } else if !edge { AIR } else if y == 1 || y == 6 { DARK_LOG } else { PANEL_DARK });
            }
            k.put(x, 0, z, HERRING_DARK);
        }
    }
    // from the middle outward: how wide, how tall
    let ranks = [(3, 31), (1, 19), (1, 18), (1, 17), (2, 23), (1, 15), (1, 14), (3, 26)];
    let mut at = 0;
    for (i, (wide, tall)) in ranks.into_iter().enumerate() {
        let m = if i % 4 == 0 { brass } else { tin };
        let z = if wide == 3 { 3 } else { 4 };
        for q in if i == 0 { vec![0] } else { vec![-1, 1] } {
            // the outer and the inner side of it
            let (a, b) = if i == 0 { (cx - 1, cx + 1) } else { let (p, r) = (cx + q * (at + 1), cx + q * (at + wide)); (p.min(r), p.max(r)) };
            for y in 8..=8 + tall {
                for x in a..=b {
                    for zz in z - (wide > 1) as i32..=z + (wide > 2) as i32 {
                        let round = wide == 3 && (x != (a + b) / 2) && zz != z;
                        // a foot that narrows, a mouth with a lip over it, and nothing at the top
                        let foot = y < 10 && (x == a || x == b) && wide == 3;
                        let mouth = (y == 12 || y == 13) && zz == z - (wide > 1) as i32;
                        let open = y > 5 + tall && wide == 3 && x == (a + b) / 2 && zz == z;
                        if foot || round && y == 8 + tall {
                            continue;
                        }
                        k.put(x, y, zz, if open || mouth && !round { AIR } else if wide == 1 { st(m, shape::POST) } else { m });
                        if mouth && !round && wide > 1 {
                            k.put(x, y, zz + 1, LACQUER_BLACK);
                        }
                    }
                }
            }
            for x in a..=b {
                k.put(x, 14, z - (wide > 1) as i32 - 1, st(m, shape::PANEL + S as u16));
            }
            if wide == 3 {
                k.fill((a, 20, z - 1), (b, 20, z - 1), GILT);
                k.smoke((a + b) / 2, 9 + tall, z);
            }
            // carved work between the feet and the tops
            for x in a..=b {
                k.soft(x, 8, z - 1, st(case, shape::STAIR + S as u16));
                k.soft(x, 9 + if wide == 1 { tall } else { 40 }, z, st(GILT, shape::SLAB));
            }
        }
        at += if i == 0 { 1 } else { wide };
    }
    k.fill((1, 8, 5), (w - 2, 13, 6), case);
    k.fill((3, 14, 5), (w - 4, 17, 6), case);
    k.fill((cx - 7, 18, 5), (cx + 7, 20, 6), case);
    for (x, y) in [(1, 14), (w - 2, 14), (cx - 8, 18), (cx + 8, 18)] {
        needle(k, x, y, 5, GILT);
    }
    // ---- the way in is between the pedals
    for x in cx - 2..=cx + 2 {
        for y in 1..=5 {
            let side = (x - cx).abs() == 2;
            k.put(x, y, 2, if side || y == 5 { GILT } else { AIR });
            if !side && y < 5 {
                k.put(x, y, 6, if y < 4 { DARK_LOG } else { STAINED });
            }
        }
    }
    k.door(cx, 1, 6, N, DOOR_RED);
    k.fill((cx, 1, z0), (cx, 3, z0 + 1), AIR);
    k.fill((cx - 1, 1, z0), (cx + 1, 3, z0), AIR);
    k.floor((cx - 2, 0, cx + 2, 6), 0, |x, _| if (x - cx).abs() < 2 { CARPET_RED } else { STONE_BRICK });
    for q in [-1, 1] {
        k.put(cx + q * 3, 4, 1, st(LANTERN, 1));
        k.put(cx + q * 3, 5, 1, st(BRASS, shape::BEAM_Z));
        // a way round behind the front for whoever tunes it
        k.place("store", if q < 0 { (2, 3, cx - 3, 5) } else { (cx + 3, 3, w - 3, 5) }, 1);
        k.gap((cx + q * 2, 1, 4), N, 1, 2);
        k.prop(p::TOOLBOX, (cx + q * 6) as f32 + 0.5, 1.0, 4.5, 0.0);
    }
    // ---- the hall: people sit with their backs to it, and feel it in the seat
    let floor = HERRING_DARK;
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, _| if (x - cx).abs() <= 1 { CARPET_RED } else { floor });
    for z in (z0 + 4..z1 - 5).step_by(2) {
        for q in [-1.0f32, 1.0] {
            k.prop(p::PEW, cx as f32 + 0.5 + q * 3.3, 1.0, z as f32 + 0.5, 2.0);
        }
    }
    for x in x0 + 1..x1 {
        for z in z1 - 3..z1 {
            k.put(x, 1, z, if z == z1 - 3 { st(DARK_OAK, shape::STAIR + S as u16) } else { DARK_OAK });
        }
    }
    k.bench(ST_STAGE, cx, 2, z1 - 1, N);
    k.prop(p::PIANO, cx as f32 - 3.2, 2.0, z1 as f32 - 0.8, 0.0);
    k.prop(p::STOOL, cx as f32 - 3.2, 2.0, z1 as f32 - 1.9, 2.0);
    k.prop(p::HARP, cx as f32 + 3.6, 2.0, z1 as f32 - 0.8, 0.0);
    k.focus(cx, 2, z1 - 2, N);
    k.place("concert", (x0 + 1, z0 + 2, x1 - 1, z1 - 1), 1);
    for z in [z0 + 5, z1 - 6] {
        k.prop(p::CHANDELIER, cx as f32 + 0.5, 8.6, z as f32 + 0.5, 0.0);
    }
    k.paper((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, 3, PANEL_DARK);
    k.paper((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 4, 9, DAMASK_RED);
    // ---- the shop is over it, in the roof
    k.flight((x0 + 1, 1, z0 + 11), N, 10, 1, DARK_OAK, KEEP);
    k.bench(ST_SAW, cx - 2, 11, z0 + 7, S);
    k.bench(ST_WORKBENCH, cx + 2, 11, z0 + 7, S);
    k.bench(ST_WORKBENCH, cx + 2, 11, z0 + 11, N);
    for i in 0..5 {
        k.fill((cx - 3 + i, 11, z1 - 3), (cx - 3 + i, 12 + i / 2, z1 - 3), st(tin, shape::POST));
    }
    k.prop(p::LOG_PILE, cx as f32 - 2.4, 11.0, z0 as f32 + 11.4, 1.0);
    k.prop(p::BEDROLL, cx as f32 + 0.6, 11.0, z1 as f32 - 5.0, 1.0);
    k.put(cx, 14, z0 + 9, st(LANTERN, 0));
    k.put(cx, 13, z0 + 9, st(DARK_LOG, shape::POST));
    k.put(cx, 12, z0 + 9, st(DARK_LOG, shape::POST));
    k.put(cx, 11, z0 + 9, st(DARK_LOG, shape::POST));
    k.place("joinery", (cx - 4, z0 + 5, cx + 4, z1 - 3), 11);
    // ---- the lungs of it, down the side, one going up as the next goes down
    for i in 0..3 {
        let z = z0 + 4 + i * 5;
        k.fill((x1 + 1, 1, z - 1), (x1 + 3, 1, z + 1), DARK_LOG);
        k.put(x1 + 1, 5, z, st(PIPES_BRASS, 0));
        k.put(x1 + 1, 6, z, st(PIPES_BRASS, 0));
        let mut b = vec![];
        for a in 0..=2i16 {
            for c in -1..=1i16 {
                b.push(([a, 0, c], st(BATTEN_RED, shape::SLAB)));
                if a < 2 {
                    b.push(([a, -1, c], st(SAILCLOTH, shape::SLAB_TOP)));
                }
            }
        }
        b.push(([2, 1, 0], st(STEEL_DARK, 0)));
        k.mover(v(x1 as f32 + 1.4, 3.4, z as f32 + 0.5), Motion::Swing { axis: 2, far: 0.26, every: 6.0, late: i as f32 / 3.0 }, b);
    }
    for z in [z0 + 2, z0 + 17] {
        if z < d {
            k.fill((x1 + 4, 1, z), (x1 + 4, 6, z), st(DARK_LOG, shape::POST));
        }
    }
    for z in z0 + 2..=(z0 + 17).min(d - 1) {
        for x in x1 + 1..=x1 + 4 {
            k.soft(x, 9 - (x - x1) / 2, z, st(slate, if (x - x1) % 2 == 1 { shape::CUBE } else { shape::SLAB }));
        }
    }
    k.entry(cx, 0);
    k.storeys = 2;
    let wall = k.s.wall;
    k.far([x0, 0, z0], [x1 + 1, 11, z1 + 1], 0.0, wall, slate, true);
    k.far([x0, 11, z0], [x1 + 1, 24, z1 + 1], 0.9, slate, slate, false);
    k.far([1, 0, 2], [w - 1, 14, 7], 0.0, PANEL_DARK, case, false);
    k.far([cx - 7, 14, 3], [cx + 8, 26, 6], 0.0, tin, tin, false);
    k.far([cx - 1, 14, 2], [cx + 2, 39, 5], 0.0, brass, brass, false);
}

fn minster(k: &mut Work) {
    // begun before anybody can have been here to begin it. One tower is finished. They stopped work on the other
    // in the year that the masons went down to look at the foundations
    k.sheet(118, 13);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (fx, black, trim, inner) = (cx as f32, BLACK_BRICK, GOTHIC_TRIM, GOTHIC_BRICK);
    let tier4 = k.o.tier >= 4;
    let (slate, pale) = (ROOF_BLACK, if tier4 { ASHLAR_GREY } else { STONE_BRICK });
    // ---- the ground plan: a long nave with an aisle down each side, two arms, a round end
    let (nz0, nz1, xz0, xz1, az) = (9, 77, 56, 68, 77.0f32);
    let round = |x: i32, z: i32| (x as f32 - fx).hypot(z as f32 - az);
    let high = |x: i32, z: i32| (x - cx).abs() <= 10 && (nz0..=nz1).contains(&z) || (x - cx).abs() <= 27 && (xz0..=xz1).contains(&z) || z > nz1 && round(x, z) <= 10.4;
    let low = |x: i32, z: i32| (x - cx).abs() <= 20 && (20..=nz1).contains(&z) || z > nz1 && round(x, z) <= 13.6;
    let tower = |x: i32, z: i32| (11..=27).contains(&(x - cx).abs()) && (6..=20).contains(&z);
    let any = |x: i32, z: i32| high(x, z) || low(x, z) || tower(x, z);
    let edge = |f: &dyn Fn(i32, i32) -> bool, x: i32, z: i32| f(x, z) && DIR.iter().any(|(a, b)| !f(x + a, z + b));
    const LOFT: i32 = 18;
    const ATTIC: i32 = 39;
    for z in 0..d {
        for x in 0..w {
            let (h, l, t) = (high(x, z), low(x, z), tower(x, z));
            if !h && !l && !t {
                // a plinth of steps all round it
                if (-3..=3).any(|a| (-3..=3).any(|b| any(x + a, z + b))) || z < 9 && (x - cx).abs() <= 12 {
                    k.put(x, 0, z, RUSTIC_DARK);
                }
                continue;
            }
            for y in -12..=0 {
                k.put(x, y, z, if y == 0 { if (x - cx).abs() <= 1 { CARPET_RED } else if (x / 2 + z / 2) % 2 == 0 { BLACK_MARBLE } else { TILE_SLATE } } else { DEEP_COBBLE });
            }
            // the tall part
            if h && !t {
                let wall = edge(&high, x, z);
                for y in 1..=ATTIC {
                    // where the aisles open off it there is an arcade, a gallery and a row of windows, one over another
                    let along = if (x - cx).abs() == 10 { z } else { x };
                    let bay = (along - 2).rem_euclid(6);
                    let free = wall && l && !(z > nz1);
                    let s = if y == ATTIC { DARK_OAK } else if !wall { AIR } else if bay == 0 && !(z > nz1) { BASALT } else if free && y < 15 {
                        let q = (bay - 3).abs();
                        if y < 11 || y < 14 - q { AIR } else { inner }
                    } else if free && (LOFT + 1..=LOFT + 4).contains(&y) {
                        if y == LOFT + 1 { st(BALUSTER_DARK, shape::PANE) } else if y == LOFT + 4 && bay % 2 == 1 || bay == 3 { inner } else { AIR }
                    } else if y == LOFT || y == LOFT + 6 { FRIEZE_DARK } else { if l || t { inner } else { black } };
                    k.put(x, y, z, s);
                }
            } else if l && !t {
                // the aisle, the gallery over it, and a roof that leans on the tall part
                let wall = edge(&low, x, z);
                let out = if z > nz1 { round(x, z) - 10.4 } else { ((x - cx).abs() - 10) as f32 };
                let top = 27.5 - out * 0.62;
                for y in 1..=(top.ceil() as i32) {
                    let up = y as f32;
                    k.put(x, y, z, if up + 1.0 > top { if top.fract() > 0.5 || top.fract() == 0.0 { slate } else { st(slate, shape::SLAB) } } else if wall { if y == LOFT { FRIEZE_DARK } else { black } } else if y == LOFT { pale } else { AIR });
                }
            }
        }
    }
    // ---- the vault: pointed, with a rib to every bay
    for z in nz0 + 1..d {
        for x in 0..w {
            if !high(x, z) || edge(&high, x, z) {
                continue;
            }
            let nave = (x - cx).abs() < 10;
            let a = if z > nz1 { round(x, z) } else { (x - cx).abs() as f32 };
            let b = (z - (xz0 + xz1) / 2).abs() as f32 * 1.6;
            let arm = (xz0..=xz1).contains(&z);
            let e = if nave && arm { a.min(b) } else if nave { a } else { b };
            let under = ATTIC as f32 - 1.0 - (e / 10.0).powf(1.7) * 9.0;
            let rib = if nave && !arm { (z - 2).rem_euclid(6) == 0 || z > nz1 && ((x as f32 - fx).atan2(z as f32 - az) * 3.2).rem_euclid(1.6) < 0.35 } else { (x - 2).rem_euclid(6) == 0 && !nave || nave && (a - b).abs() < 1.1 };
            for y in under as i32..ATTIC {
                k.put(x, y, z, if rib { trim } else { inner });
            }
            if rib && under > 30.0 {
                k.put(x, under as i32 - 1, z, trim);
            }
        }
    }
    // ribs in the aisles, and the floor of the gallery on them
    for q in [-1, 1] {
        for z in (20..xz0).step_by(6) {
            for i in 0..9 {
                let e = (i - 4i32).abs();
                let x = cx + q * (11 + i);
                k.fill((x, LOFT - 1 - e / 2, z), (x, LOFT - 1, z), if e == 0 { trim } else { inner });
            }
        }
    }
    // ---- windows. The tall ones first
    for z in 0..d {
        for x in 0..w {
            if edge(&high, x, z) && !tower(x, z) {
                let along = if (x - cx).abs() == 10 || (x - cx).abs() == 27 { z } else { x };
                let bay = (along - 2).rem_euclid(6);
                let on = if z > nz1 { ((x as f32 - fx).atan2(z as f32 - az) * 5.1).rem_euclid(1.6) > 0.5 } else { (2..=4).contains(&bay) };
                if on && z > 20 {
                    let head = if z > nz1 { 34 } else { 35 - (bay - 3).abs() };
                    for y in 27..=head {
                        k.put(x, y, z, if (y - 27) % 4 == 3 { trim } else { STAINED });
                    }
                    if !low(x, z) {
                        for y in 6..=20 {
                            k.put(x, y, z, if (y - 6) % 5 == 4 { trim } else { GLASS_LANCET });
                        }
                    }
                }
            }
            if edge(&low, x, z) && !tower(x, z) && !high(x, z) {
                let bay = (z - 2).rem_euclid(6);
                let on = if z > nz1 { ((x as f32 - fx).atan2(z as f32 - az) * 6.4).rem_euclid(1.6) > 0.6 } else { (2..=4).contains(&bay) && (x - cx).abs() == 20 };
                if on {
                    for y in 4..=13 - if z > nz1 { 0 } else { (bay - 3).abs() } {
                        k.put(x, y, z, GLASS_LANCET);
                    }
                    if bay == 3 && z <= nz1 {
                        k.fill((x, LOFT + 1, z), (x, LOFT + 2, z), LATTICE);
                    }
                }
            }
        }
    }
    // ---- roofs over the tall part, all in one, hollow, with timbers in it
    let rise = |y: i32| 11.0 - (y - ATTIC) as f32 * 0.5;
    let under_roof = |x: i32, y: i32, z: i32| {
        let r = rise(y);
        y > ATTIC && r > 0.0 && ((x as f32 - fx).abs() <= r && (nz0 - 1..=nz1).contains(&z) || (z - (xz0 + xz1) / 2).abs() as f32 <= r - 3.0 && (x - cx).abs() <= 28 || z > nz1 && round(x, z) <= r)
    };
    k.hull((0, ATTIC + 1, 0), (w - 1, ATTIC + 23, d - 1), under_roof, |x, y, z| if z <= nz0 || (x - cx).abs() >= 27 && (xz0..=xz1).contains(&z) { black } else if y > ATTIC + 20 { trim } else { slate });
    k.soften((0, ATTIC + 1, 0), (w - 1, ATTIC + 23, d - 1));
    for z in (nz0 + 8..nz1).step_by(6) {
        for x in cx - 7..=cx + 7 {
            if k.c.get(x, ATTIC + 6, z) == AIR {
                k.put(x, ATTIC + 6, z, st(DARK_LOG, shape::BEAM_X));
            }
        }
        k.fill((cx, ATTIC + 7, z), (cx, ATTIC + 17, z), st(DARK_LOG, shape::POST));
    }
    // ---- piers outside, and two arcs from the head of each to the wall it holds up
    for z in [26, 32, 38, 44, 50, 74] {
        for q in [-1i32, 1] {
            let into = if q < 0 { E } else { W } as u16;
            let px = cx + q * 26;
            for (x, top) in [(px, 30), (px - q, 30), (px + q, 20), (px + q * 2, 10)] {
                k.fill((x, 0, z), (x, top, z), BASALT);
                k.put(x, top + 1, z, st(trim, shape::STAIR + into));
            }
            k.fill((px, 0, z - 1), (px, 14, z + 1), BASALT);
            for s in [-1, 1] {
                k.put(px, 15, z + s, st(trim, shape::STAIR + if s < 0 { S } else { N } as u16));
            }
            k.fill((px - q, 31, z), (px, 33, z), trim);
            needle(k, px, 34, z, trim);
            k.put(px, 37, z, st(trim, shape::THIN));
            let span = 14;
            for (from, up) in [(12, 9), (24, 11)] {
                let arc = |i: i32| from + (up as f32 * (1.0 - (1.0 - (i as f32 / span as f32).min(1.0)).powi(2)).sqrt()).round() as i32;
                for i in 0..=span {
                    let x = px - q * (i + 2);
                    if (x - cx).abs() <= 10 {
                        break;
                    }
                    let (lo, hi) = (arc(i), arc(i + 1).max(arc(i) + 1));
                    for y in lo..=hi {
                        if k.c.get(x, y, z) == KEEP {
                            k.put(x, y, z, if i % 3 == 2 { trim } else { BASALT });
                        }
                    }
                    if k.c.get(x, hi + 1, z) == KEEP {
                        k.put(x, hi + 1, z, st(trim, shape::STAIR + into));
                    }
                }
            }
            // a buttress up the wall itself between the windows, with a needle over the gutter
            for y in 28..=ATTIC {
                k.put(cx + q * 11, y, z, BASALT);
            }
            needle(k, cx + q * 11, ATTIC + 1, z, trim);
        }
    }
    // ---- the towers
    let floors = [LOFT, ATTIC, 51];
    for q in [-1, 1] {
        let tx = cx + q * 19;
        for y in 1..=66 {
            for z in 6..=20 {
                for x in tx - 8..=tx + 8 {
                    let (a, b) = ((x - tx).abs(), (z - 13i32).abs());
                    let wall = a == 8 || b == 7;
                    let corner = a >= 7 && b >= 6;
                    // (tall slits all the way up it, two to a face, and from the bells on it is more slit than wall)
                    let i = if a == 8 { b } else { a };
                    let slit = wall && !corner && (2..=4).contains(&i) && (if y > 51 { (54..=63).contains(&y) } else { matches!(y, 6..=14 | 23..=34 | 43..=48) && i == 3 });
                    let s = if floors.contains(&y) || y == 66 { if wall { FRIEZE_DARK } else { DARK_OAK } } else if corner { BASALT } else if slit { if y > 51 { if y % 2 == 0 { st(DARK_OAK, shape::SLAB) } else { AIR } } else { GLASS_LANCET } } else if wall { black } else { AIR };
                    k.put(x, y, z, s);
                }
            }
            // its corners step in as they go up
            for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
                for (out, to) in [(1, 60), (2, 40), (3, 18)] {
                    if y <= to {
                        for (x, z) in [(tx + a * (8 + out), 13 + b * 7), (tx + a * 8, 13 + b * (7 + out))] {
                            if !high(x, z) && !low(x, z) {
                                k.soft(x, y, z, BASALT);
                            }
                        }
                    }
                }
            }
        }
        for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
            for (out, y) in [(1, 61), (2, 41)] {
                for (x, z) in [(tx + a * (8 + out), 13 + b * 7), (tx + a * 8, 13 + b * (7 + out))] {
                    if k.free(x, y, z) {
                        needle(k, x, y, z, trim);
                    }
                }
            }
        }
        // courses of small arches round it, where a floor is
        for y in [21, 41, 52] {
            for x in tx - 8..=tx + 8 {
                k.put(x, y, 5, st(BLIND_ARCH, shape::PANEL + S as u16));
            }
        }
        k.winding((tx, 14), 1, 0, 66, STONE_BRICK, inner);
    }
    // the finished one has its needle, sixty courses of it. On the other there is a crane
    let (lx, rx) = if k.r.chance(0.5) { (cx - 19, cx + 19) } else { (cx + 19, cx - 19) };
    let bx = lx as f32;
    k.hull((0, 67, 0), (w - 1, 114, 30), |x, y, z| { let r = 7.6 - (y - 67) as f32 * 0.163; (67..=113).contains(&y) && oct(x as f32 - bx, z as f32 - 13.0) <= r }, |x, y, z| {
        let rib = (x - lx).abs() == (z - 13i32).abs() || x == lx || z == 13;
        if rib { trim } else if (y - 67) % 8 < 2 { FRIEZE_DARK } else if y < 100 && (y - 67) % 8 > 4 { st(QUATREFOIL, 0) } else { ROOF_PATINA }
    });
    needle(k, lx, 114, 13, trim);
    for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
        k.fill((lx + a * 6, 67, 13 + b * 5), (lx + a * 8, 72, 13 + b * 7), BASALT);
        k.cone((lx + a * 7) as f32, 73, (13 + b * 6) as f32, 2.3, 11, 0.0, ROOF_PATINA, Some(st(trim, shape::THIN)));
        // hooks up its edges, as if it had to be climbed
        for y in (70..108).step_by(4) {
            let r = 7.6 - (y - 67) as f32 * 0.163;
            let e = (r * 0.72).round() as i32 + 1;
            k.soft(lx + a * e, y, 13 + b * (e - 1), st(trim, shape::BEAM_X));
            k.soft(lx + a * (e - 1), y, 13 + b * e, st(trim, shape::BEAM_Z));
        }
    }
    k.fill((lx, 67, 13), (lx, 67, 13), AIR);
    for y in 67..=70 {
        for z in 6..=20 {
            for x in rx - 8..=rx + 8 {
                let wall = (x - rx).abs() == 8 || (z - 13i32).abs() == 7;
                if wall && (x * 5 + z * 3 + y * 7).rem_euclid(9) > (y - 67) * 3 {
                    k.put(x, y, z, if y == 67 { black } else { STONE_BRICK });
                }
            }
        }
    }
    k.rail((rx - 8, 6, rx + 8, 20), 67, st(DARK_LOG, shape::FENCE));
    for (x, z) in [(rx - 5, 9), (rx + 5, 9), (rx - 5, 18), (rx + 5, 18)] {
        k.fill((x, 67, z), (x, 76, z), st(DARK_LOG, 0));
    }
    k.floor((rx - 6, 8, rx + 6, 19), 73, |x, z| if (x - rx).abs() < 3 && (z - 13i32).abs() < 3 { KEEP } else { st(SPRUCE, shape::SLAB) });
    k.gear(v(rx as f32 + 0.5, 77.5, 11.5), 4, 0, 0.012, DARK_OAK, STEEL_DARK);
    let mut jib = vec![];
    for i in 0..=14i16 {
        jib.push(([0, i * 2 / 3, -i], DARK_LOG));
        jib.push(([0, i * 2 / 3 + 1, -i], st(DARK_LOG, 0)));
    }
    jib.extend((1..=12i16).map(|y| ([0, 9 - y, -14], CHAIN)));
    jib.extend([([0, -4, -14], RUSTIC_GREY), ([0, -5, -14], RUSTIC_GREY)]);
    k.mover(v(rx as f32 + 0.5, 77.0, 15.5), Motion::Swing { axis: 1, far: 0.9, every: 70.0, late: 0.0 }, jib);
    // ---- over the crossing: a thin one, open at the bottom, that whistles
    let (mx, mz) = (fx, ((xz0 + xz1) / 2) as f32);
    for y in 56..=70 {
        for (a, b) in [(-3, -1), (-3, 1), (3, -1), (3, 1), (-1, -3), (1, -3), (-1, 3), (1, 3)] {
            k.put(cx + a, y, mz as i32 + b, if y == 63 || y == 70 { trim } else { BASALT });
        }
    }
    k.disc(mx, mz, 3.4, 70, trim);
    k.cone(mx, 71, mz, 3.9, 30, 1.0, ROOF_PATINA, Some(st(GOLD, shape::THIN)));
    k.mover(v(mx + 0.5, 69.0, mz + 0.5), Motion::Swing { axis: 2, far: 0.3, every: 4.6, late: 0.2 }, bell(2, BRASS, Some(STEEL_DARK)));
    // ---- the front: three doors, a row of kings, the rose
    let nz = nz0;
    for y in 1..=ATTIC {
        for x in cx - 10..=cx + 10 {
            k.put(x, y, nz, black);
            k.put(x, y, nz + 1, inner);
        }
    }
    for i in 0..5 {
        // the great door, five arches deep
        let (half, h) = (7 - i, 15 - i);
        for x in cx - half..=cx + half {
            let e = (x - cx).abs();
            let top = h - (e * e) / (half + 1);
            for y in 1..=top {
                let on = e == half || y >= top - 1;
                let z = nz - 4 + i;
                k.put(x, y, z, if on { if (x + y) % 3 == 0 { MEDALLION_DARK } else { trim } } else { AIR });
            }
            if i == 0 {
                k.put(x, top + 1, nz - 4, st(trim, shape::SLAB));
                for y in top + 2..=top + 2 + (half - e) / 2 {
                    k.put(x, y, nz - 4, trim);
                }
            }
        }
    }
    needle(k, cx, 21, nz - 4, trim);
    for x in cx - 2..=cx + 2 {
        for y in 1..=9 {
            for z in [nz, nz + 1] {
                k.put(x, y, z, if y <= 4 { AIR } else if y == 5 { FRIEZE_GOLD } else { STAINED });
            }
        }
    }
    for x in [cx - 1, cx + 1] {
        k.door(x, 1, nz, N, DOOR_BLACK);
        k.fill((x, 3, nz), (x, 4, nz), DARK_LOG);
    }
    for x in [cx - 2, cx, cx + 2] {
        k.fill((x, 1, nz), (x, 4, nz), DARK_LOG);
    }
    for i in 0..5 {
        // thirteen kings. The niche for the next is ready
        let x = cx - 8 + i * 4;
        k.fill((x, 20, nz), (x, 22, nz), if i == 4 { LACQUER_BLACK } else { inner });
        k.put(x, 23, nz - 1, st(trim, shape::STAIR + S as u16));
        k.put(x, 19, nz - 1, st(trim, shape::STAIR_TOP + S as u16));
        if i < 4 {
            k.prop(p::STATUE, x as f32 + 0.5, 20.0, nz as f32 - 0.5, 0.0);
        }
    }
    let ry = 31;
    for a in -8..=8i32 {
        for h in -8..=8i32 {
            let l = (a as f32).hypot(h as f32);
            if l <= 7.4 {
                let spoke = ((h as f32).atan2(a as f32) / std::f32::consts::TAU * 12.0).rem_euclid(1.0);
                let stone = l > 6.5 || (l > 2.4 && l < 3.3) || l > 3.0 && !(0.2..0.8).contains(&spoke) && l < 6.0 && (a + h) % 2 == 0;
                for z in [nz, nz + 1] {
                    k.put(cx + a, ry + h, z, if stone { if z == nz { trim } else { AIR } } else if z == nz { if l < 2.4 { GLASS_ROSE } else { STAINED } } else { AIR });
                }
                if l > 6.5 {
                    k.put(cx + a, ry + h, nz - 1, st(trim, shape::PANEL + S as u16));
                }
            }
        }
    }
    // a crown of lamps on a chain behind it, so that the square has something of it at night
    k.ring(cx as f32, (nz + 5) as f32, 2.6, 3.6, ry - 1, st(trim, shape::SLAB_TOP));
    k.about(cx as f32, (nz + 5) as f32, 3.4, 12, 0.0, |c, x, z, _| c.soft(x, ry, z, st(LANTERN, 0)));
    k.fill((cx - 3, ry - 1, nz + 5), (cx + 3, ry - 1, nz + 5), st(trim, shape::BEAM_X));
    let mut y = ry;
    while y < 60 && k.free(cx, y, nz + 5) {
        k.put(cx, y, nz + 5, CHAIN);
        y += 1;
    }
    // the gable over it, with a light in the point
    for q in [-4, 0, 4] {
        k.fill((cx + q, ATTIC + 4, nz - 1), (cx + q, ATTIC + if q == 0 { 11 } else { 6 }, nz - 1), LATTICE);
    }
    needle(k, cx, ATTIC + 23, nz - 1, trim);
    // the hour, on the finished tower only
    let ty = 46;
    for a in -4..=4i32 {
        for h in -4..=4i32 {
            let l = (a as f32).hypot(h as f32);
            if l <= 4.4 {
                k.put(lx + a, ty + h, 6, if l > 3.4 { trim } else { GLASS_FROST });
                k.put(lx + a, ty + h, 5, if l > 3.4 { st(BRASS, shape::PLATE + S as u16) } else { AIR });
            }
        }
    }
    k.hands(v(lx as f32 + 0.5, ty as f32 + 0.5, 5.6), N, 3, BASALT);
    // ---- the three bells of the finished tower, and the one in the other, which has no tongue
    for (i, (x, z, r)) in [(lx - 5, 10, 2), (lx + 5, 10, 2), (lx + 5, 18, 1)].into_iter().enumerate() {
        k.fill((lx - 7, 64, z), (lx + 7, 64, z), st(DARK_LOG, shape::BEAM_X));
        k.mover(v(x as f32 + 0.5, 63.6, z as f32 + 0.5), Motion::Swing { axis: 0, far: 0.4, every: 3.8 + i as f32 * 0.5, late: i as f32 * 0.31 }, bell(r, [BRASS, COPPER, VERDIGRIS][i], Some(STEEL_DARK)));
    }
    k.fill((rx - 7, 64, 9), (rx + 7, 64, 9), DARK_LOG);
    k.mover(v(rx as f32 + 0.5, 63.6, 9.0), Motion::Swing { axis: 0, far: 0.02, every: 11.0, late: 0.0 }, bell(3, OBSIDIAN, None));
    // ---- inside: seats for a town that size, and a light to every pier
    for z in (22..xz0 - 2).step_by(2) {
        for x in [cx - 7, cx - 4, cx + 4, cx + 7] {
            k.prop(p::PEW, x as f32 + 0.5 + if x < cx { -0.4 } else { 0.4 }, 1.0, z as f32 + 0.5, 2.0);
        }
    }
    for z in (20..xz0).step_by(6) {
        for q in [-1, 1] {
            k.put(cx + q * 9, 8, z, st(LANTERN, 0));
            k.put(cx + q * 9, 7, z, st(trim, shape::STAIR_TOP + if q < 0 { W } else { E } as u16));
        }
        if z % 12 == 8 {
            k.prop(p::CHANDELIER, fx + 0.5, 25.0, z as f32 + 0.5, 0.0);
            for y in 26..=37 {
                k.soft(cx, y, z, CHAIN);
            }
        }
    }
    // chapels down both sides: a saint in each, a candle, and names
    for (i, z) in [23, 29, 35, 41, 47].into_iter().enumerate() {
        for q in [-1, 1] {
            let x = cx + q * 18;
            let dir = if q < 0 { E } else { W };
            k.fill((cx + q * 13, 1, z + 3), (cx + q * 19, 5, z + 3), if i == 4 { inner } else { st(WROUGHT, shape::PANE) });
            if i % 2 == 0 {
                k.bench(ST_ALTAR, x, 1, z, dir);
            } else {
                k.prop(p::STATUE, x as f32 + 0.5, 1.0, z as f32 + 0.5, dir as f32);
            }
            k.prop(p::CANDLES, x as f32 + 0.5, 1.0, z as f32 + 1.8, 0.0);
            k.prop(p::PEW, (cx + q * 15) as f32 + 0.5, 1.0, z as f32 + 0.5, (dir as f32 + 2.0) % 4.0);
            k.put(cx + q * 19, 2, z - 1, st(HIERO, shape::PLATE + if q < 0 { W } else { E } as u16));
            k.put(cx + q * 14, 15, z, st(LANTERN, 1));
            k.put(cx + q * 14, 16, z, CHAIN);
            k.put(cx + q * 14, 17, z, CHAIN);
            k.place("chapel", if q < 0 { (cx - 19, z - 2, cx - 12, z + 2) } else { (cx + 12, z - 2, cx + 19, z + 2) }, 1);
        }
    }
    // the choir, two steps up, and the high altar
    for z in 69..d {
        for x in 0..w {
            if high(x, z) && !edge(&high, x, z) || z > nz1 && high(x, z) {
                if (x - cx).abs() < 10 && k.c.get(x, 1, z) == AIR {
                    k.put(x, 1, z, if z == 69 { st(BLACK_MARBLE, shape::STAIR + S as u16) } else { BLACK_MARBLE });
                    if z >= 72 {
                        k.put(x, 2, z, if z == 72 { st(BLACK_MARBLE, shape::STAIR + S as u16) } else if (x - cx).abs() <= 1 { CARPET_RED } else { TILE_CHECK });
                    }
                }
            }
        }
    }
    k.bench(ST_ALTAR, cx, 3, 80, N);
    k.fill((cx - 2, 3, 82), (cx + 2, 9, 82), trim);
    k.fill((cx - 1, 5, 82), (cx + 1, 8, 82), GILT);
    k.put(cx, 6, 82, BIO_EYE);
    needle(k, cx - 2, 10, 82, GILT);
    needle(k, cx + 2, 10, 82, GILT);
    for q in [-1, 1] {
        k.bench(ST_LECTERN, cx + q * 5, 3, 74, N);
        k.prop(p::CANDLES, (cx + q * 2) as f32 + 0.5, 3.0, 80.5, 0.0);
        k.prop(p::BRAZIER, (cx + q * 5) as f32 + 0.5, 3.0, 79.5, 0.0);
        for z in [75, 77] {
            k.prop(p::PEW, (cx + q * 8) as f32 + 0.5, 3.0, z as f32 + 0.8, if q < 0 { 1.0 } else { 3.0 });
        }
    }
    k.focus(cx, 3, 78, N);
    k.place("nave", (cx - 9, 21, cx + 9, xz0 - 1), 1);
    k.place("shrine", (cx - 6, 74, cx + 6, 80), 3);
    // one arm: the chapter, with a chair too many. The other: where they put on what they wear
    let arm = |q: i32| if q < 0 { (cx - 26, xz0 + 1, cx - 21, xz1 - 1) } else { (cx + 21, xz0 + 1, cx + 26, xz1 - 1) };
    for q in [-1, 1] {
        for z in xz0 + 1..xz1 {
            let post = (z - xz0) % 4 == 0;
            k.fill((cx + q * 20, 1, z), (cx + q * 20, 7, z), if post { trim } else { PANEL_DARK });
            k.put(cx + q * 20, 8, z, FRIEZE_DARK);
        }
        k.door(cx + q * 20, 1, (xz0 + xz1) / 2, if q < 0 { E } else { W }, DOOR_DARK);
        k.put(cx + q * 23, 9, (xz0 + xz1) / 2, st(LANTERN, 1));
        k.fill((cx + q * 23, 10, (xz0 + xz1) / 2), (cx + q * 23, 29, (xz0 + xz1) / 2), CHAIN);
    }
    k.room("council", arm(-1), 1, 8);
    k.room("bindery", arm(1), 1, 8);
    // what is swung across the crossing on feast days, and was once let go of
    let mut b: Vec<_> = (0..=25i16).map(|y| ([0, -y, 0], CHAIN)).collect();
    b.extend([([0, -26, 0], BRASS), ([0, -27, 0], st(EMBER, 0)), ([0, -28, 0], BRASS), ([0, -29, 0], st(BRASS, shape::POST)), ([1, -27, 0], st(BRASS, shape::POST)), ([-1, -27, 0], st(BRASS, shape::POST)), ([0, -27, 1], st(BRASS, shape::POST)), ([0, -27, -1], st(BRASS, shape::POST))]);
    k.mover(v(fx + 0.5, 37.0, mz + 0.5), Motion::Swing { axis: 2, far: 0.62, every: 10.4, late: 0.0 }, b);
    // ---- up one floor: a gallery on each side with a row of cells, joined across the front by the organ
    let q1 = LOFT + 1;
    for q in [-1, 1] {
        let in_x = cx + q * 14;
        for z in 21..xz0 {
            k.fill((in_x, q1, z), (in_x, q1 + 4, z), PLASTER_CREAM);
        }
        for (i, z) in (21..xz0).step_by(5).enumerate() {
            let (a, b) = (cx + q * 15, cx + q * 19);
            for x in a.min(b)..=a.max(b) {
                for y in q1..q1 + 5 {
                    if k.c.get(x, y, z) == AIR {
                        k.put(x, y, z, PLASTER_CREAM);
                    }
                }
            }
            if z + 5 <= xz0 {
                k.door(in_x, q1, z + 2, if q < 0 { E } else { W }, DOOR_PLANK);
                k.prop(p::BED, (cx + q * 17) as f32 + 0.2, q1 as f32, z as f32 + 4.3, if q < 0 { 1.0 } else { 3.0 });
                k.prop(p::DESK, (cx + q * 16) as f32 + 0.5, q1 as f32, z as f32 + 1.5, 2.0);
                k.put(cx + q * 15, q1 + 2, z + 3, st(LANTERN, 0));
                k.put(cx + q * 15, q1 + 1, z + 3, st(DARK_OAK, shape::WALL));
                k.place("monkcell", if q < 0 { (cx - 19, z + 1, cx - 15, z + 4) } else { (cx + 15, z + 1, cx + 19, z + 4) }, q1);
                if i % 2 == 0 {
                    k.put(cx + q * 12, q1 + 4, z + 2, st(LANTERN, 1));
                }
            }
        }
        // from the tower to the gallery
        k.fill((cx + q * 12, q1, 20), (cx + q * 13, q1 + 2, 20), AIR);
        k.fill((cx + q * 11, q1, 14), (cx + q * 11, q1 + 2, 15), AIR);
        k.fill((cx + q * 10, q1, 14), (cx + q * 10, q1 + 2, 15), AIR);
        // and from the aisle into the tower
        k.fill((cx + q * 14, 1, 20), (cx + q * 16, 4, 20), AIR);
        k.put(cx + q * 14, 4, 20, st(inner, shape::STAIR_TOP + if q < 0 { E } else { W } as u16));
        k.put(cx + q * 16, 4, 20, st(inner, shape::STAIR_TOP + if q < 0 { W } else { E } as u16));
    }
    for z in nz + 2..=17 {
        for x in cx - 9..=cx + 9 {
            k.put(x, LOFT, z, if z == 17 { FRIEZE_DARK } else { DARK_OAK });
        }
    }
    for x in cx - 9..=cx + 9 {
        k.put(x, q1, 17, st(BALUSTER_DARK, shape::PANE));
        for z in [12, 16] {
            k.put(x, LOFT - 1, z, if (x - cx).abs() > 7 { inner } else { st(inner, shape::SLAB_TOP) });
        }
    }
    for i in 0..9i32 {
        // pipes either side of the rose, longest outside
        for q in [-1, 1] {
            let x = cx + q * (9 - i);
            let top = if i < 3 { 36 - i } else if i < 6 { 27 - i } else { 22 };
            k.fill((x, q1, nz + 2), (x, top, nz + 2), st(if i % 3 == 1 { BRASS } else { STEEL }, if i < 3 { 0 } else { shape::POST }));
            k.put(x, q1, nz + 3, PANEL_DARK);
            k.put(x, q1 + 1, nz + 3, if i % 2 == 0 { GILT } else { PANEL_DARK });
        }
    }
    k.fill((cx, q1, nz + 2), (cx, q1 + 2, nz + 2), PANEL_DARK);
    k.bench(ST_STAGE, cx, q1, nz + 4, S);
    k.prop(p::BENCH, cx as f32 + 4.0, q1 as f32, nz as f32 + 6.0, 2.0);
    k.prop(p::CANDLES, cx as f32 - 1.5, q1 as f32, nz as f32 + 4.3, 0.0);
    k.place("concert", (cx - 8, nz + 4, cx + 8, 16), q1);
    // ---- under the slates: a floor as long as the nave, given over to whoever copies the names out
    for q in [-1, 1] {
        k.fill((cx + q * 9, ATTIC + 1, 14), (cx + q * 11, ATTIC + 3, 15), AIR);
        k.floor((cx - 11, 14, cx + 11, 15), ATTIC, |_, _| DARK_OAK);
    }
    for z in (18..xz0 - 4).step_by(6) {
        for q in [-1, 1] {
            k.bench(if z % 4 == 0 { ST_DESK } else { ST_LECTERN }, cx + q * 4, ATTIC + 1, z, if q < 0 { E } else { W });
            k.fill((cx + q * 7, ATTIC + 1, z + 1), (cx + q * 7, ATTIC + 3, z + 4), BOOKSHELF);
        }
        k.put(cx, ATTIC + 5, z + 2, st(LANTERN, 1));
    }
    k.place("archive", (cx - 6, 16, cx + 6, xz0 - 4), ATTIC + 1);
    k.room("dorm", (cx - 6, 70, cx + 6, 80), ATTIC + 1, ATTIC + 6);
    // a rope through a hole in the floor, and nobody at the end of it
    k.put(cx, ATTIC, mz as i32, AIR);
    k.ring(mx, mz, 0.9, 2.2, ATTIC + 1, st(BALUSTER_DARK, shape::PANE));
    // ---- the towers, room by room
    for q in [-1, 1] {
        let tx = cx + q * 19;
        let (a, b) = (tx - 7, tx + 7);
        if tx == lx {
            k.room("chapel", (a, 7, b, 11), 1, LOFT);
            k.room("study", (a, 7, b, 11), q1, ATTIC);
            k.room("library", (a, 7, b, 11), ATTIC + 1, 51);
        } else {
            k.room("masonry", (a, 7, b, 11), 1, LOFT);
            k.room("armoury", (a, 7, b, 11), q1, ATTIC);
            k.room("workshop", (a, 7, b, 11), ATTIC + 1, 51);
        }
        for (x, y) in [(a + 1, 14), (b - 1, 14), (a + 1, 30), (b - 1, 30), (a + 1, 47), (b - 1, 47), (a + 1, 60), (b - 1, 60)] {
            k.put(x, y, 7, st(LANTERN, 0));
            k.put(x, y - 1, 7, st(trim, shape::STAIR_TOP + N as u16));
        }
        // a door to the street of its own
        k.door(tx, 1, 6, N, DOOR_DARK);
        for s in [-1, 1] {
            k.fill((tx + s * 2, 0, 5), (tx + s * 2, 6, 5), trim);
            k.put(tx + s, 7, 5, trim);
            k.put(tx + s * 2, 3, 4, st(LANTERN, 1));
            k.put(tx + s * 2, 4, 4, st(BARS, shape::PANE));
        }
        needle(k, tx, 8, 5, trim);
        for x in tx - 1..=tx + 1 {
            k.fill((x, 1, 5), (x, 4, 5), AIR);
        }
        k.focus(tx, 67, 9, N);
        k.place("guardpost", (a, 7, b, 11), 52);
    }
    k.prop(p::BEDROLL, rx as f32 - 3.0, 67.0, 9.4, 1.0);
    k.prop(p::TOOLBOX, rx as f32 + 3.0, 67.0, 8.6, 0.0);
    // ---- under the choir. It was here first. The first people thought that it was a saint, and they have kept
    // it warm ever since, and it has not decayed at all
    let deep = -11;
    for z in 58..d {
        for x in 0..w {
            let inside = (x - cx).abs() <= 16 && z <= nz1 || z > nz1 && round(x, z) <= 12.4;
            if inside {
                let wall = DIR.iter().any(|(a, b)| { let (x, z) = (x + a, z + b); !((x - cx).abs() <= 16 && (58..=nz1).contains(&z) || z > nz1 && round(x, z) <= 12.4) });
                for y in deep + 1..=-2 {
                    k.put(x, y, z, if wall { if (-8..=-5).contains(&y) { SKULLS } else { BASALT } } else { AIR });
                }
                k.put(x, deep, z, if (x + z) % 5 == 0 { OBSIDIAN } else { BLACK_MARBLE });
                k.put(x, -1, z, BASALT);
            }
        }
    }
    for z in [62, 68, 74, 80] {
        for q in [-1, 1] {
            for x in [cx + q * 6, cx + q * 12] {
                if z < 80 || (x - cx).abs() < 8 {
                    k.fill((x, deep + 1, z), (x, -2, z), BASALT);
                    for (dir, (a, b)) in DIR.into_iter().enumerate() {
                        k.soft(x + a, -2, z + b, st(BASALT, shape::STAIR_TOP + (dir as u16 + 2) % 4));
                    }
                }
            }
            k.put(cx + q * 9, -2, z, st(LANTERN, 1));
        }
    }
    let y0 = deep as f32 + 1.0;
    k.curve(&[(v(fx + 0.5, y0 + 0.4, 71.0), 0.7), (v(fx - 2.4, y0 + 1.2, 73.6), 1.1), (v(fx - 2.0, y0 + 2.6, 77.4), 1.5), (v(fx + 1.4, y0 + 3.4, 79.6), 1.7), (v(fx + 3.4, y0 + 3.8, 77.0), 1.5), (v(fx + 2.6, y0 + 4.8, 74.4), 1.3)], BIO_SPINE);
    k.ball(v(fx + 1.0, y0 + 5.0, 73.4), v(2.1, 1.7, 2.3), BIO_BONE);
    k.put(cx, deep + 6, 71, BIO_EYE);
    k.put(cx + 1, deep + 6, 71, BIO_BONE);
    for i in 0..5 {
        let t = i as f32 * 1.1;
        k.limb(v(fx - 2.2 + t * 0.8, y0 + 2.0, 75.0 + t), v(fx - 5.0 + t * 0.3, y0 + 0.2, 74.0 + t * 1.6), 0.6, 0.35, BIO_BONE);
    }
    for z in 70..=81 {
        for x in cx - 5..=cx + 5 {
            if (x - cx).abs() == 5 || z == 70 || z == 81 {
                k.put(x, deep + 1, z, st(WROUGHT, shape::PANE));
            }
        }
    }
    for (x, z) in [(cx - 4, 69), (cx + 4, 69), (cx - 6, 76), (cx + 6, 76)] {
        k.prop(p::BRAZIER, x as f32 + 0.5, y0, z as f32 + 0.5, 0.0);
    }
    k.bench(ST_ALTAR, cx, deep + 1, 67, S);
    for (x, z, dir) in [(cx - 10, 60, 1.0), (cx - 10, 65, 1.0), (cx + 10, 60, 3.0), (cx + 10, 65, 3.0)] {
        k.prop(p::COFFIN, x as f32 + 0.5, y0, z as f32 + 0.5, dir);
        k.prop(p::BONE_PILE, x as f32 + 0.5, y0, z as f32 + 3.0, 0.4);
    }
    for q in [-1.0f32, 1.0] {
        k.prop(p::PEW, fx + 0.5 + q * 2.2, y0, 64.5, 2.0);
    }
    k.place("crypt", (cx - 15, 59, cx + 15, 69), deep + 1);
    // down to it on both sides of the choir
    for q in [-1, 1] {
        let x = cx + q * 15;
        for z in 59..=74 {
            for dx in 0..2 {
                k.put(x + q * dx, 0, z, if z < 61 { TILE_SLATE } else { AIR });
            }
        }
        let first = if q < 0 { x } else { x + 1 };
        k.flight((first, deep + 1, 72), N, 11, 2, STONE_BRICK, BASALT);
        for z in 60..=73 {
            k.put(cx + q * 14, 1, z, if z > 61 { st(BALUSTER_DARK, shape::PANE) } else { k.c.get(cx + q * 14, 1, z) });
        }
        k.fill((cx + q * 15, 1, 73), (cx + q * 16, 1, 73), st(BALUSTER_DARK, shape::PANE));
    }
    // ---- outside: lamps, and things on the gutters that look down
    for (x, z) in [(cx - 9, 2), (cx + 9, 2), (cx - 9, 6), (cx + 9, 6)] {
        k.fill((x, 1, z), (x, 3, z), st(BASALT, shape::POST));
        k.put(x, 4, z, st(LANTERN, 0));
    }
    for z in [23, 29, 35, 41, 47, 53, 72] {
        for q in [-1, 1] {
            let x = cx + q * 21;
            k.put(x, 20, z, st(ASHLAR_GREY, 0));
            k.put(x + q, 20, z, st(ASHLAR_GREY, shape::BEAM_X));
            k.put(x + q * 2, 20, z, st(SKULLS, shape::SLAB_TOP));
        }
    }
    let at: Vec<(f32, f32, i16)> = (0..7).map(|i| (i as f32 / 7.0 + k.r.range(-0.05, 0.05), 11.0 + k.r.f32() * 5.0, k.r.int(-5, 6) as i16)).collect();
    k.mover(v(rx as f32 + 0.5, 84.0, 13.5), Motion::Spin { axis: 4, rate: 0.022 }, birds(&at, OBSIDIAN));
    k.entry(cx, 0);
    k.storeys = 6;
    k.far([cx - 10, 0, nz0], [cx + 11, ATTIC, nz1 + 11], 0.0, black, slate, true);
    k.far([cx - 11, ATTIC, nz0 - 1], [cx + 12, ATTIC + 22, nz1 + 8], 0.9, slate, slate, false);
    k.far([cx - 20, 0, 20], [cx + 21, 24, nz1 + 13], 0.1, black, slate, true);
    k.far([cx - 27, 0, xz0], [cx + 28, ATTIC, xz1 + 1], 0.0, black, slate, true);
    k.far([cx - 27, ATTIC, xz0], [cx + 28, ATTIC + 15, xz1 + 1], 0.8, slate, slate, false);
    for x in [lx, rx] {
        k.far([x - 8, 0, 6], [x + 9, 68, 21], 0.05, black, slate, true);
    }
    k.far([lx - 8, 68, 6], [lx + 9, 114, 21], 1.0, ROOF_PATINA, ROOF_PATINA, false);
    k.far([cx - 4, 60, mz as i32 - 4], [cx + 5, 101, mz as i32 + 5], 1.0, ROOF_PATINA, ROOF_PATINA, false);
}

fn hanging(k: &mut Work) {
    // the rock it stands on gets thinner every year. There are eight chains, and it is not agreed whether they
    // were meant to hold it up, or to hold it down
    k.sheet(134, 17);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d / 2);
    let (fx, fz) = (cx as f32, cz as f32);
    let far = |x: i32, z: i32| (x as f32 - fx).hypot(z as f32 - fz);
    let e = |x: i32, z: i32| oct((x - cx) as f32, (z - cz) as f32);
    let (wall, trim) = (k.pick(&[GOTHIC_BRICK, BASALT]), GOTHIC_TRIM);
    let slate = k.pick(&[ROOF_SCALE, ROOF_BLACK, ROOF_PATINA]);
    const TOP: i32 = 46;
    // ---- a hole in the ground, and a pillar in the hole
    let rough = |x: i32, y: i32, z: i32| ((x * 7 + z * 13 + y * 3).rem_euclid(11) as f32 - 5.0) * 0.16;
    for z in 0..d {
        for x in 0..w {
            let q = far(x, z);
            if q <= 31.0 {
                for y in -15..=0 {
                    let rim = q > 29.4 - (y as f32 * -0.12) + rough(x, y, z);
                    k.put(x, y, z, if y < -14 { SLATE_ROCK } else if rim { if (x + y * 2 + z) % 7 == 0 { MOSS_ROCK } else { SLATE_ROCK } } else if y <= -12 { WATER } else { AIR });
                }
            } else if q <= 34.5 {
                k.put(x, 0, z, if (x + z) % 5 == 0 { RUSTIC_DARK } else { COBBLE });
            }
        }
    }
    let rock = |y: f32| outline(&[(-16.0, 12.0), (-6.0, 9.0), (8.0, 7.4), (22.0, 6.6), (32.0, 8.0), (39.0, 12.0), (44.0, 17.0), (45.0, 18.5)], y);
    for y in -15..TOP {
        for z in cz - 20..=cz + 20 {
            for x in cx - 20..=cx + 20 {
                let q = far(x, z);
                let a = (x as f32 - fx).atan2(z as f32 - fz);
                // (it splits along the grain)
                let r = rock(y as f32) * (1.0 + 0.10 * (a * 5.0 + y as f32 * 0.07).sin()) + rough(x, y / 3, z);
                if q <= r {
                    let m = if (y + x / 5) % 9 == 0 { GNEISS } else if q > r - 1.0 && (x * 3 + y * 5 + z).rem_euclid(13) == 0 { MOSS_ROCK } else { SLATE_ROCK };
                    k.put(x, y, z, m);
                }
            }
        }
    }
    // ---- the platform, eight-sided, on arches that spring out of the rock
    for z in 0..d {
        for x in 0..w {
            let q = e(x, z);
            if q > 25.4 {
                continue;
            }
            k.put(x, TOP, z, if q > 24.4 { DENTIL_DARK } else if (x + z) % 6 == 0 { RUSTIC_DARK } else { COBBLE });
            k.put(x, TOP - 1, z, if q > 24.4 { st(wall, shape::SLAB_TOP) } else { wall });
            let a = (x as f32 - fx).atan2(z as f32 - fz) / std::f32::consts::TAU * 16.0;
            if (a - a.round()).abs() * q < 1.6 && q > 9.0 {
                // sixteen ribs under it
                let y = TOP - 2 - ((1.0 - ((24.4 - q) / 15.0).clamp(0.0, 1.0)).powi(3) * -11.0 + 11.0) as i32;
                k.fill((x, y.max(30), z), (x, TOP - 2, z), if (a.round() as i32) % 2 == 0 { trim } else { wall });
            }
        }
    }
    // ---- eight chains, from the far side of the hole to the edge of it
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let p = |r: f32, y: f32| v(fx + 0.5 + a.sin() * r, y, fz + 0.5 - a.cos() * r);
        let (lo, hi) = (p(33.0, 1.0), p(24.0, TOP as f32 - 1.0));
        for t in 0..=26 {
            let s = t as f32 / 26.0;
            let at = lo.lerp(hi, s) - glam::Vec3::Y * 9.0 * s * (1.0 - s);
            k.limb(at, at + v(0.0, 0.9, 0.0), if t % 2 == 0 { 1.05 } else { 0.6 }, if t % 2 == 0 { 1.05 } else { 0.6 }, if t % 2 == 0 { RUST_HEAVY } else { RUST_PLATE });
        }
        k.ball(lo, v(2.0, 2.4, 2.0), RUSTIC_DARK);
    }
    // ---- the way there: a gate, a bridge, a road round and round the rock
    for q in [-1, 1] {
        for y in 1..=11 {
            for z in 1..=6 {
                for x in 4..=9 {
                    let edge = x == 4 || x == 9 || z == 1 || z == 6;
                    k.put(cx + q * x, y, z, if edge { if y == 7 { FRIEZE_DARK } else { wall } } else if y == 7 { DARK_OAK } else { AIR });
                }
            }
        }
        k.cone(fx + q as f32 * 6.5, 12, 3.5, 4.2, 11, 0.0, slate, Some(st(trim, shape::THIN)));
        k.fill((cx + q * 6, 3, 1), (cx + q * 7, 4, 1), GLASS_AMBER);
        k.fill((cx + q * 6, 9, 1), (cx + q * 7, 9, 1), GLASS_AMBER);
        k.door(cx + q * 4, 1, 4, if q < 0 { E } else { W }, DOOR_DARK);
        k.ladder(cx + q * 8, 5, 1, 8, S);
        k.room("guardpost", if q < 0 { (cx - 8, 2, cx - 5, 5) } else { (cx + 5, 2, cx + 8, 5) }, 1, 7);
        k.room("barracks", if q < 0 { (cx - 8, 2, cx - 5, 5) } else { (cx + 5, 2, cx + 8, 5) }, 8, 11);
        k.put(cx + q * 3, 4, 2, st(LANTERN, 1));
        k.put(cx + q * 3, 5, 2, st(BARS, shape::PANE));
    }
    for x in cx - 3..=cx + 3 {
        for z in 1..=6 {
            k.put(x, 8, z, wall);
            k.put(x, 9, z, if z == 1 || z == 6 { if (x - cx) % 2 == 0 { wall } else { st(wall, shape::SLAB) } } else { AIR });
            k.put(x, 7, z, if (x - cx).abs() == 3 { st(wall, shape::STAIR_TOP + if x < cx { W } else { E } as u16) } else if z == 2 || z == 3 { st(BARS, shape::PANE) } else { AIR });
        }
        k.put(x, 6, 3, st(BARS, shape::PANE));
    }
    let foot = cz - 9;
    for z in 7..=foot {
        // (the middle of it lifts)
        let lifts = (17..=22).contains(&z);
        for x in cx - 2..=cx + 2 {
            k.put(x, 0, z, if lifts { DARK_OAK } else { COBBLE });
            if !lifts {
                let near = if z < 17 { z - 6 } else { foot + 1 - z };
                k.put(x, -1, z, wall);
                if near < 5 {
                    k.fill((x, -1 - (5 - near) * 2, z), (x, -2, z), wall);
                }
            }
        }
        for x in [cx - 2, cx + 2] {
            k.put(x, 1, z, if lifts { st(CHAIN, 0) } else { st(wall, shape::WALL) });
            if z == 16 || z == 23 {
                k.fill((x, 1, z), (x, 3, z), trim);
                k.put(x, 4, z, st(LANTERN, 0));
            }
        }
    }
    for q in [-1, 1] {
        k.garland(v(fx + 0.5 + q as f32 * 2.0, 3.2, 16.5), v(fx + 0.5 + q as f32 * 2.0, 1.4, 23.0), 0.6, RUST_HEAVY, 0, KEEP);
        k.gear(v(fx + 0.5 + q as f32 * 3.6, 3.2, 15.5), 2, 0, 0.0, DARK_OAK, STEEL_DARK);
    }
    // the road: twice round, with nothing on the outside but a rail. It moves out as the rock does, and comes up
    // through the floor of the courtyard
    let turns = 1.95f32;
    let per = TOP as f32 / turns;
    let lane = |y: f32| outline(&[(0.0, 8.0), (26.0, 8.0), (36.0, 10.6), (46.0, 13.2)], y);
    for z in cz - 18..=cz + 18 {
        for x in cx - 18..=cx + 18 {
            let q = far(x, z);
            let turn = ((x as f32 - fx).atan2(fz - z as f32) / std::f32::consts::TAU).rem_euclid(1.0);
            for n in 0..2 {
                let h = (turn + n as f32) * per;
                let (a, b) = (lane(h) - 0.2, lane(h) + 3.4);
                if turn + n as f32 > turns || q > b || q < a {
                    continue;
                }
                let half = (h * 2.0).floor() as i32;
                let fy = half / 2;
                k.fill((x, fy + 1, z), (x, fy + 4, z), AIR);
                if half % 2 == 1 {
                    k.put(x, fy + 1, z, st(STONE_BRICK, shape::SLAB));
                }
                k.put(x, fy, z, if q > b - 1.0 { trim } else { STONE_BRICK });
                k.soft(x, fy - 1, z, if q > b - 1.0 { st(wall, shape::SLAB_TOP) } else { wall });
                if q < b - 1.6 {
                    k.soft(x, fy - 2, z, wall);
                }
                // (no rail where the bridge comes in, nor up in the yard, which has its own)
                if q > b - 0.95 && fy < TOP - 1 && !(h < 3.0 && (x - cx).abs() <= 2 || h > per - 1.0 && h < per + 2.0 && fy < 2) {
                    k.put(x, fy + 1, z, if half % 2 == 1 { trim } else { st(trim, shape::WALL) });
                    if half % 2 == 1 {
                        k.put(x, fy + 2, z, st(trim, shape::SLAB));
                    }
                }
            }
        }
    }
    for i in 1..11 {
        let t = i as f32 / 11.0 * (turns - 0.2);
        let (y, a) = (t * per, t * std::f32::consts::TAU);
        let r = lane(y) + 2.9;
        let (x, z) = ((fx + a.sin() * r).round() as i32, (fz - a.cos() * r).round() as i32);
        k.fill((x, y as i32 + 1, z), (x, y as i32 + 3, z), trim);
        k.put(x, y as i32 + 4, z, st(LANTERN, 0));
    }
    let mut fence = vec![];
    for z in cz - 18..=cz + 18 {
        for x in cx - 18..=cx + 18 {
            if k.c.is_solid(x, TOP, z) && DIR.iter().any(|(a, b)| k.c.get(x + a, TOP, z + b) == AIR && !(1..=1).any(|q| k.c.is_solid(x + a, TOP - q, z + b))) {
                fence.push((x, z));
            }
        }
    }
    for (x, z) in fence {
        k.put(x, TOP + 1, z, st(BALUSTER_DARK, shape::PANE));
    }
    // ---- a wall round it with a walk on top, and long rooms inside the wall
    let y0 = TOP + 1;
    for z in 0..d {
        for x in 0..w {
            let q = e(x, z);
            if q <= 24.4 && q > 23.4 {
                for y in y0..=y0 + 7 {
                    let slit = y == y0 + 3 && (x * z) % 5 == 0;
                    k.put(x, y, z, if y == y0 + 5 { FRIEZE_DARK } else if y == y0 + 7 { if (x + z) % 2 == 0 { wall } else { st(wall, shape::SLAB) } } else if slit { AIR } else { wall });
                }
            } else if q <= 23.4 && q > 17.0 {
                let inner = q <= 18.0;
                let side = (x - cx).abs().max((z - cz).abs()) as f32 >= q - 0.01 && (x - cx).abs().min((z - cz).abs()) <= 9;
                for y in y0..y0 + 5 {
                    k.put(x, y, z, if side && inner { if y == y0 + 1 || y == y0 + 2 { if ((x + z) % 4).abs() < 2 { LATTICE } else { wall } } else { wall } } else { AIR });
                }
                if side || q > 21.4 {
                    k.put(x, y0 + 5, z, if q > 21.4 || !inner { STONE_BRICK } else { trim });
                    if inner {
                        k.put(x, y0 + 6, z, st(BALUSTER_DARK, shape::PANE));
                    }
                }
            }
        }
    }
    // (north is the way up; the rooms are east, south and west, each between two towers)
    for (kind, dir) in [("barracks", E), ("messhall", S), ("smithy", W)] {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        let at = |out: i32, along: i32| (cx + dx * out + sx * along, cz + dz * out + sz * along);
        for o in 18..=23 {
            for s in [-5, 5] {
                let (x, z) = at(o, s);
                k.fill((x, y0, z), (x, y0 + 4, z), wall);
            }
        }
        let (x, z) = at(18, 0);
        k.door(x, y0, z, (dir + 2) % 4, DOOR_PLANK);
        k.put(x, y0 + 2, z, wall);
        let (p, q) = (at(19, -4), at(23, 4));
        let q = (p.0.min(q.0), p.1.min(q.1), p.0.max(q.0), p.1.max(q.1));
        if dir == E {
            for z in [-3.0f32, -1.0, 3.0] {
                k.prop(p::BUNK, q.2 as f32 + 0.0, y0 as f32, fz + 0.5 + z, 3.0);
            }
            k.prop(p::WEAPON_RACK, q.0 as f32 + 1.2, y0 as f32, q.1 as f32 + 0.3, 2.0);
            k.supper(p::TABLE, q.0 as f32 + 1.5, y0 as f32, q.3 as f32 - 0.9, false, p::STOOL, &[p::TANKARD, p::CHESS]);
            k.put(q.0 + 2, y0 + 4, cz, st(LANTERN, 1));
            k.place(kind, q, y0);
        } else {
            k.room(kind, q, y0, y0 + 5);
        }
        // a stair to the walk beside each
        for t in 0..6 {
            let (x, z) = at(16, 8 - t);
            k.fill((x, y0, z), (x, y0 + t, z), if t > 0 { wall } else { AIR });
            k.put(x, y0 + t, z, st(STONE_BRICK, shape::STAIR + (dir as u16 + 3) % 4));
        }
        for (o, a) in [(16, 2), (16, 1), (17, 2), (17, 1)] {
            let (x, z) = at(o, a);
            k.put(x, y0 + 5, z, STONE_BRICK);
            k.fill((x, y0 + 6, z), (x, y0 + 8, z), AIR);
        }
        for a in [1, 2] {
            let (x, z) = at(18, a);
            k.put(x, y0 + 6, z, AIR);
        }
    }
    // ---- eight towers in the wall, and each goes on down underneath
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let (tx, tz) = ((fx + a.sin() * 23.0).round(), (fz - a.cos() * 23.0).round());
        let (ix, iz) = (tx as i32, tz as i32);
        let up = TOP + [22, 15, 28, 18, 25, 16, 30, 19][(i + k.r.below(8)) % 8];
        let down = TOP - if i % 2 == 0 { 12 } else { 6 };
        k.hull((ix - 5, down, iz - 5), (ix + 5, up, iz + 5), |x, y, z| (down..=up).contains(&y) && (x as f32 - tx).hypot(z as f32 - tz) <= 4.3, |x, y, z| {
            let slit = (y - down).rem_euclid(6) == 3 && ((x - ix) == 0 || (z - iz) == 0);
            if slit { GLASS_AMBER } else if y == TOP || y == up - 5 { FRIEZE_DARK } else if y < TOP && (x * 3 + y * 5 + z).rem_euclid(17) == 0 { MOSSY_BRICK } else { wall }
        });
        // its foot comes to a point, with a lamp on the end of it
        k.hull((ix - 5, down - 9, iz - 5), (ix + 5, down - 1, iz + 5), |x, y, z| y < down && (x as f32 - tx).hypot(z as f32 - tz) <= 4.2 - (down - y) as f32 * 0.46, |_, _, _| trim);
        k.hang(ix, down - 10, iz, 2, st(LANTERN, 1));
        k.cone(tx, up + 1, tz, 5.3, [17, 14, 20, 15][i % 4], 1.0, slate, Some(st(STEEL_DARK, shape::THIN)));
        // floors at the walk and above it; below, cells, one under another, with a hole to be let down through
        for f in (down..up - 2).step_by(6) {
            if (f - TOP).abs() < 4 {
                continue;
            }
            for z in iz - 3..=iz + 3 {
                for x in ix - 3..=ix + 3 {
                    if k.c.get(x, f, z) == AIR {
                        k.put(x, f, z, DARK_OAK);
                    }
                }
            }
        }
        for z in iz - 3..=iz + 3 {
            for x in ix - 3..=ix + 3 {
                if (x as f32 - tx).hypot(z as f32 - tz) <= 3.3 {
                    k.put(x, TOP, z, DARK_OAK);
                    k.put(x, TOP + 6, z, DARK_OAK);
                }
            }
        }
        // doors: into the yard, and out on to the walk; and a ladder where there is no door
        let (sx, sz) = (if tx > fx { -1 } else { 1 }, if tz > fz { -1 } else { 1 });
        let along_x = (tx - fx).abs() > (tz - fz).abs();
        if along_x { k.ladder(ix, iz - 3, down + 1, TOP + 7, N) } else { k.ladder(ix - 3, iz, down + 1, TOP + 7, W) }
        for t in 3..=5 {
            let (x, z) = if along_x { (ix + sx * t, iz) } else { (ix, iz + sz * t) };
            k.fill((x, y0, z), (x, y0 + 1, z), AIR);
        }
        for z in iz - 6..=iz + 6 {
            for x in ix - 6..=ix + 6 {
                // (the walk goes in at one side of it and out at the other)
                let (p, q) = (x as f32 - tx, z as f32 - tz);
                let (along, out) = (p * a.cos() + q * a.sin(), p * a.sin() - q * a.cos());
                if (2.4..5.6).contains(&along.abs()) && out > -1.6 && out < 0.6 && e(x, z) <= 23.4 {
                    k.put(x, TOP + 6, z, STONE_BRICK);
                    k.fill((x, TOP + 7, z), (x, TOP + 8, z), AIR);
                }
            }
        }
        k.prop(p::COT, tx + 0.5, TOP as f32 + 7.0, tz + 2.0, 1.0);
        k.prop(p::COT, tx + 0.5, down as f32 + 1.0, tz + 1.8, 1.0);
        k.prop(p::BUCKET, tx + 2.4, down as f32 + 1.0, tz - 0.4, 0.0);
        k.put(ix + 2, TOP + 9, iz - 2, st(LANTERN, 0));
        k.put(ix + 2, TOP + 8, iz - 2, st(trim, shape::POST));
        k.put(ix + 2, TOP + 7, iz - 2, st(trim, shape::POST));
        k.place(if i % 2 == 0 { "guardpost" } else { "garret" }, (ix - 2, iz - 2, ix + 2, iz + 2), TOP + 7);
        k.place("cell", (ix - 2, iz - 2, ix + 2, iz + 2), down + 1);
        // rain off the roofs goes over the side
        if i % 2 == 1 {
            let (gx, gz) = ((fx + a.sin() * 28.0).round() as i32, (fz - a.cos() * 28.0).round() as i32);
            k.strut((ix - sx * 3, TOP + 1, iz - sz * 3), (gx, TOP + 1, gz), trim);
            k.put(gx, TOP + 2, gz, st(MEDALLION_DARK, 0));
            for y in -11..=TOP {
                if k.free(gx, y, gz) {
                    k.put(gx, y, gz, WATER);
                }
            }
        }
    }
    // ---- the keep itself, eight-sided, three times stepped in, and a needle on it
    let floors = [TOP, TOP + 12, TOP + 21, TOP + 30, TOP + 39];
    let half = |y: i32| if y < TOP + 21 { 11.4 } else if y < TOP + 39 { 9.4 } else { 6.4 };
    let head = TOP + 48;
    k.hull((cx - 12, y0, cz - 12), (cx + 12, head, cz + 12), |x, y, z| y >= y0 && y <= head && e(x, z) <= half(y), |x, y, z| {
        let (a, b) = ((x - cx).abs(), (z - cz).abs());
        let rib = a == b || a.min(b) == 4;
        let i = a.min(b);
        if floors.contains(&y) || y == head { FRIEZE_DARK } else if rib { trim } else if a.max(b) as f32 >= half(y) - 1.0 && matches!(i, 0 | 1 | 2) && (y - TOP - 4).rem_euclid(9) > 2 && y > TOP + 4 { if i == 0 { trim } else { GLASS_LANCET } } else { wall }
    });
    k.soften((cx - 12, TOP + 20, cz - 12), (cx + 12, TOP + 41, cz + 12));
    for (a, b) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
        // turrets where it steps
        for (o, y, h) in [(8, TOP + 14, 14), (6, TOP + 30, 16)] {
            k.hull((0, y, 0), (w - 1, y + h, d - 1), |x, yy, z| (y..=y + h).contains(&yy) && ((x - cx - a * o) as f32).hypot((z - cz - b * o) as f32) <= 2.3, |_, yy, _| if yy == y + h - 2 { FRIEZE_DARK } else { wall });
            k.cone(fx + (a * o) as f32, y + h + 1, fz + (b * o) as f32, 3.0, 9, 1.0, slate, Some(st(trim, shape::THIN)));
        }
    }
    for dir in 0..4usize {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        // flying ribs from the outer wall over the yard
        for s in [-6, 6] {
            for t in 0..=12 {
                let y = TOP + 6 + ((1.0 - (1.0 - t as f32 / 12.0).powi(2)).sqrt() * 13.0).round() as i32;
                let next = TOP + 6 + ((1.0 - (1.0 - (t + 1).min(12) as f32 / 12.0).powi(2)).sqrt() * 13.0).round() as i32;
                let (x, z) = (cx + dx * (23 - t) + sx * s, cz + dz * (23 - t) + sz * s);
                for yy in y..=next.max(y + 1) {
                    if k.free(x, yy, z) && (t > 2 || yy > TOP + 9) {
                        k.put(x, yy, z, if t % 3 == 0 { trim } else { wall });
                    }
                }
            }
        }
    }
    let tip = 26;
    k.cone(fx, head + 1, fz, 7.6, tip, 1.0, slate, Some(st(GOLD, shape::THIN)));
    k.fill((cx - 1, head + tip - 7, cz - 1), (cx + 1, head + tip - 6, cz + 1), LAMP_WARM);
    // ---- in it: a hall, books, beds, a room to sit in and be afraid
    for f in floors {
        for z in cz - 11..=cz + 11 {
            for x in cx - 11..=cx + 11 {
                if f > TOP && k.c.get(x, f, z) == AIR || f == TOP && e(x, z) <= 10.4 {
                    k.put(x, f, z, if f == TOP { if (x + z) % 2 == 0 { TILE_SLATE } else { BLACK_MARBLE } } else { DARK_OAK });
                }
            }
        }
    }
    k.winding((cx, cz + 5), 1, TOP, floors[4], STONE_BRICK, wall);
    // the doors of it
    for z in [cz - 11, cz - 10] {
        for x in cx - 2..=cx + 2 {
            k.fill((x, y0, z), (x, y0 + 5, z), if (x - cx).abs() == 2 || z == cz - 10 { trim } else { AIR });
        }
    }
    for x in cx - 1..=cx {
        k.door(x, y0, cz - 10, N, DOOR_BLACK);
        k.put(x, y0 + 2, cz - 10, FRIEZE_GOLD);
    }
    k.fill((cx - 1, y0, cz - 9), (cx, y0 + 2, cz - 9), AIR);
    let y = |f: usize| floors[f] + 1;
    k.room("throne", (cx - 8, cz - 9, cx + 8, cz + 1), y0, floors[1]);
    k.room("library", (cx - 8, cz - 8, cx + 8, cz + 1), y(1), floors[2]);
    k.fill((cx, y(2), cz - 8), (cx, floors[3] - 1, cz - 1), PANEL_DARK);
    k.door(cx, y(2), cz - 2, E, DOOR_DARK);
    k.room("bedroom", (cx - 6, cz - 7, cx - 1, cz + 1), y(2), floors[3]);
    k.room("bedroom", (cx + 1, cz - 7, cx + 6, cz + 1), y(2), floors[3]);
    k.room("council", (cx - 6, cz - 7, cx + 6, cz + 1), y(3), floors[4]);
    let last = y(4) as f32;
    k.prop(p::THRONE, fx + 0.5, last, fz - 4.0, 2.0);
    k.prop(p::TELESCOPE, fx + 3.5, last, fz - 2.0, 0.0);
    k.prop(p::CANDLES, fx - 2.5, last, fz - 4.0, 0.0);
    k.place("observatory", (cx - 4, cz - 5, cx + 4, cz + 1), y(4));
    for (f, m) in [(0usize, STONE_BRICK), (1, PANEL_DARK), (2, DAMASK_GREEN), (3, DAMASK_RED)] {
        k.paper((cx - 11, cz - 11, cx + 11, cz + 11), y(f), y(f) + 4, m);
    }
    for f in 0..5 {
        let ceiling = floors.get(f + 1).copied().unwrap_or(head);
        for (a, b) in [(-4, -4), (4, -4), (-4, 1), (4, 1)] {
            for y in ceiling - 3..ceiling {
                if k.c.get(cx + a, y, cz + b) == AIR {
                    k.put(cx + a, y, cz + b, if y == ceiling - 3 { st(LANTERN, 1) } else { CHAIN });
                }
            }
        }
    }
    for (x, z) in [(cx - 4, cz - 14), (cx + 4, cz - 14), (cx - 14, cz + 6), (cx + 14, cz - 6), (cx - 7, cz + 14), (cx + 7, cz + 14)] {
        if k.free(x, y0, z) {
            k.put(x, y0, z, st(trim, shape::WALL));
            k.put(x, y0 + 1, z, st(LANTERN, 0));
        }
    }
    k.prop(p::WELL, fx - 12.5, y0 as f32, fz - 8.5, 0.0);
    k.prop(p::CART, fx + 12.5, y0 as f32, fz + 9.0, 0.4);
    k.prop(p::TARGET, fx + 14.0, y0 as f32, fz - 9.6, 3.0);
    k.focus(cx, y0, cz - 13, N);
    // what comes up without walking: a cage in the lee of the rock
    let (lx, lz) = (cx + 14, cz - 14);
    k.fill((lx - 1, TOP - 1, lz - 1), (lx + 1, TOP, lz + 1), AIR);
    k.rail((lx - 2, lz - 2, lx + 2, lz + 2), y0, st(WROUGHT, shape::PANE));
    let mut b = vec![];
    for a in -1..=1i16 {
        for c in -1..=1i16 {
            b.push(([a, 0, c], st(DARK_OAK, 0)));
            b.push(([a, 4, c], st(DARK_OAK, shape::SLAB)));
            if a != 0 && c != 0 {
                b.extend((1..=3i16).map(|y| ([a, y, c], st(STEEL_DARK, shape::THIN))));
            }
        }
    }
    b.extend((5..=52i16).map(|y| ([0, y, 0], CHAIN)));
    k.mover(v(lx as f32 + 0.5, -10.5, lz as f32 + 0.5), Motion::Slide { axis: 1, far: 40.0, every: 110.0, rest: 0.15, late: 0.0 }, b);
    let at: Vec<(f32, f32, i16)> = (0..8).map(|i| (i as f32 / 8.0 + k.r.range(-0.04, 0.04), 12.0 + k.r.f32() * 8.0, k.r.int(-9, 9) as i16)).collect();
    k.mover(v(fx + 0.5, TOP as f32 + 56.5, fz + 0.5), Motion::Spin { axis: 1, rate: 0.018 }, birds(&at, OBSIDIAN));
    k.entry(cx, 0);
    k.storeys = 6;
    k.far([cx - 9, 0, cz - 9], [cx + 10, 36, cz + 10], 0.0, SLATE_ROCK, SLATE_ROCK, false);
    k.far([cx - 17, 36, cz - 17], [cx + 18, TOP, cz + 18], 0.0, SLATE_ROCK, wall, false);
    k.far([cx - 24, TOP - 1, cz - 24], [cx + 25, TOP + 8, cz + 25], 0.0, wall, slate, true);
    k.far([cx - 11, TOP, cz - 11], [cx + 12, TOP + 39, cz + 12], 0.12, wall, slate, true);
    k.far([cx - 7, TOP + 39, cz - 7], [cx + 8, head + tip, cz + 8], 0.8, wall, slate, true);
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let (tx, tz) = ((fx + a.sin() * 23.0) as i32, (fz - a.cos() * 23.0) as i32);
        k.far([tx - 4, TOP - 12, tz - 4], [tx + 5, TOP + 20, tz + 5], 0.0, wall, slate, true);
        k.far([tx - 5, TOP + 20, tz - 5], [tx + 6, TOP + 38, tz + 6], 1.0, slate, slate, false);
    }
}
