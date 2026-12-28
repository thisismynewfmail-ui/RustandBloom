//! What only Hearthvale builds: a council that meets up a tree, kilns whose hats turn away from the wind, a barrel
//! one drinks inside, houses with the meadow on their roofs. They are kind people, and they count everything.

use super::kit::{cast_model, lumps, outline, v, Lump, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::p;
use glam::Vec3;
use std::f32::consts::TAU;

own! {
    super::START, HEARTH;
    MOOT_OAK "moot oak" Civic (27, 27) (27, 27) (2, 2) (0, 4) "one:council", "clerk", "", GUILDHALL (30, 900) Centre moot_oak;
    OAST_HOUSES "oast houses" Farm (25, 25) (22, 23) (2, 2) (1, 4) "one:brewhouse", "brewer,farmhand", "", BREWERY (75, 320) Outer oasts;
    DOVECOTE "dovecote" Farm (17, 17) (17, 17) (2, 2) (0, 3) "one:coop", "herder", "", COOP (26, 260) Middle dovecote;
    CIDER_TUN "cider tun" Table (21, 21) (27, 27) (2, 2) (0, 3) "one:tavern", "waiter*2,minstrel", "", TAVERN (28, 330) Inner cider_tun;
    COMMON_OVENS "common ovens" Shop (23, 23) (23, 23) (1, 1) (0, 3) "one:bakery", "seller", "", BAKERY (24, 230) Inner ovens;
    HILL_BURROWS "hill burrows" Home (33, 33) (25, 25) (1, 1) (0, 3) "split:living/5,bedroom/4", "", "", ROW_HOUSE (24, 110) Outer burrows;
    SHEARING_RING "shearing ring" Farm (27, 27) (27, 27) (1, 1) (0, 3) "one:weaving", "farmhand,weaver", "", WEAVER (125, 600) Outer shearing;
    MAYPOLE "maypole green" Play (23, 23) (23, 23) (1, 1) (0, 4) "one:park", "minstrel", "", PARK (40, 700) Centre maypole;
    HEDGE_MAZE "hedge maze" Play (35, 35) (46, 46) (1, 1) (1, 4) "one:garret", "gardener", "", PARK (190, 900) Outer maze;
    TALLY_BELL "bell of the counted" Faith (15, 15) (16, 16) (2, 2) (0, 4) "one:chapel", "priest", "", CHAPEL (50, 560) Inner tally_bell;
    WICKER_WORKS "wicker works" Craft (21, 21) (27, 27) (1, 1) (0, 3) "split:joinery/7,store/3", "apprentice", "", JOINERY (150, 900) Outer wicker;
    FIVE_SAILS "mill of five sails" Farm (21, 21) (19, 19) (4, 4) (1, 4) "one:millroom", "miller", "", WINDMILL (58, 420) Height five_sails;
    BRIDGE_INN "bridge inn" Table (31, 31) (24, 24) (2, 2) (1, 4) "split:tavern/8,scullery/3", "waiter*2,porter", "", INN (110, 480) Middle bridge_inn;
    FACE_HOUSE "house of faces" Craft (21, 21) (24, 24) (2, 2) (0, 3) "split:toys/6,joinery/5", "seller", "", TOYSHOP (92, 540) Middle face_house;
    SMOKE_LOFT "smoke loft" Farm (15, 15) (14, 14) (3, 3) (0, 2) "one:smokehouse", "cook", "", SMOKEHOUSE (42, 330) Outer smoke_loft;
    MOTHER_OAK "the Mother Oak" Mega (77, 77) (77, 77) (9, 9) (2, 4) "one:guild", "ruler,cook*3,farmhand*6,waiter*3,caretaker*3,minstrel*2", "", MEGA_HALL (0, 1) Crown mother_oak;
    LONG_BARROW "the Long Barrow" Mega (63, 63) (92, 92) (3, 3) (2, 4) "one:guild", "ruler,gravedigger*4,farmhand*6,priest*2,cook*2", "", MEGA_HALL (0, 1) Crown long_barrow;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::machina::END, HEARTH;
        LOCK_UP "moot lock-up" Civic (19, 19) (21, 21) (2, 2) (0, 4) "one:police", "guard*2", "", WATCH_HOUSE (26, 210) Inner lock_up;
        GREAT_LOCK "great lock" Civic (31, 31) (37, 37) (3, 3) (1, 4) "one:police", "guard*5,captain,clerk", "bell", WATCH_HOUSE (150, 2000) Inner lock_up;
        SHEAF_HALL "hall of the sheaf" Civic (49, 49) (45, 45) (4, 4) (2, 4) "one:council", "mayor,scribe*2,guard*2,caretaker", "", TOWN_HALL (250, 2000) Height sheaf;
    }
}

const GRASSES: [Id; 6] = [SHORT_GRASS, SHORT_GRASS, TALL_GRASS, DAISY, CLOVER, POPPY];
const BLOOMS: [Id; 8] = [WILD_ROSE, DAISY, POPPY, CORNFLOWER, FOXGLOVE, GOLDENROD, BLUEBELL, TULIP];

/// Where one comes to by going so much of the way round from the front, sunwise, and so far out.
fn out(cx: f32, cz: f32, share: f32, r: f32) -> (f32, f32) {
    let (s, c) = (share * TAU).sin_cos();
    (cx + s * r, cz - c * r)
}
/// The same, to the nearest block.
fn spot(cx: f32, cz: f32, share: f32, r: f32) -> (i32, i32) {
    let (x, z) = out(cx, cz, share, r);
    (x.round() as i32, z.round() as i32)
}
/// A ragged cloud of leaves, round whatever is there already.
fn leaves(k: &mut Work, at: Vec3, r: Vec3, of: Id) {
    let seed = k.r.next_u64();
    let (lo, hi) = ((at - r).floor().as_ivec3() - 1, (at + r).ceil().as_ivec3() + 1);
    for y in lo.y..=hi.y {
        for z in lo.z..=hi.z {
            for x in lo.x..=hi.x {
                let q = (v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) - at) / r;
                if q.length_squared() < 0.72 + 0.42 * hash01(seed, &[x as i64, y as i64, z as i64]) && k.free(x, y, z) {
                    k.put(x, y, z, of);
                }
            }
        }
    }
}
/// A round hat: thatch or tile over something round, `h` high in the middle, the more flared the bigger `bell` is.
fn hat(k: &mut Work, fx: f32, fz: f32, r: f32, y: f32, h: f32, bell: f32, m: Id) {
    let n = r.ceil() as i32 + 1;
    let (cx, cz) = (fx.round() as i32, fz.round() as i32);
    k.drape((cx - n, cz - n, cx + n, cz + n), m, |x, z| {
        let q = (x as f32 - fx).hypot(z as f32 - fz);
        (q <= r + 0.35).then(|| y + h * (1.0 - q / (r + 0.35)).powf(bell))
    });
}
/// A little roof with one ridge, over a porch or a stair.
fn gable(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: f32, along_x: bool, m: Id) {
    k.drape((x0, z0, x1, z1), m, |x, z| Some(y + if along_x { (z - z0).min(z1 - z) } else { (x - x0).min(x1 - x) } as f32));
}
/// A lantern on a post, as one stands by every path.
fn lamp_post(k: &mut Work, x: i32, y: i32, z: i32) {
    k.post(x, z, y, y + 1, st(OAK_LOG, shape::POST));
    k.put(x, y + 2, z, LANTERN);
}

fn moot_oak(k: &mut Work) {
    k.sheet(38, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let rich = k.o.tier >= 3;
    let (tile, wall) = if rich { (ROOF_SCALE_RED, FRAME_CROSS) } else { (THATCH, k.pick(&[FRAME, FRAME_CURVED, FRAME_DIAG])) };
    let deck = 9;
    k.disc(fx, fz, 12.6, 0, GRASS);
    k.ring(fx, fz, 5.4, 7.0, 0, PATH);
    k.floor((cx - 1, 0, cx + 1, cz - 5), 0, |_, _| PATH);
    // the house in the tree: a floor, a wall right round it, a hat
    k.disc(fx, fz, 8.4, deck, if rich { DARK_OAK } else { OAK });
    k.ring(fx, fz, 7.6, 8.4, deck, DARK_LOG);
    k.drum(fx, fz, 7.6, deck + 1, deck + 4, wall);
    k.about(fx, fz, 7.6, 8, 0.0, |c, x, z, _| for y in deck + 1..=deck + 4 { c.put(x, y, z, DARK_LOG) });
    k.about(fx, fz, 7.6, 8, 0.0625, |c, x, z, _| { c.put(x, deck + 2, z, GLASS_AMBER); c.put(x, deck + 3, z, GLASS_AMBER) });
    hat(k, fx, fz, 9.6, deck as f32 + 4.5, 9.0, 1.15, tile);
    // the oak, which was here before anybody had anything to decide
    let mid = v(fx + 0.5, 0.0, fz + 0.5);
    k.limb(mid - Vec3::Y * 3.0, mid + Vec3::Y * 9.0, 3.1, 2.5, OAK_LOG);
    k.limb(mid + Vec3::Y * 9.0, mid + Vec3::Y * 20.0, 2.5, 1.9, OAK_LOG);
    for i in 0..7 {
        let a = (i as f32 + k.r.f32() * 0.5) / 7.0;
        if !(0.1..0.9).contains(&a) {
            continue; // roots stay off the path
        }
        let (x, z) = out(mid.x, mid.z, a, 4.4 + k.r.f32());
        k.curve(&[(mid + Vec3::Y * 3.0, 1.6), (v((mid.x + x) / 2.0, 1.4, (mid.z + z) / 2.0), 1.1), (v(x, 0.2, z), 0.6)], OAK_LOG);
    }
    let turn = k.r.f32();
    for i in 0..7 {
        let a = turn + i as f32 / 7.0;
        let far = 7.0 + k.r.f32() * 2.6;
        let up = 21.0 + k.r.f32() * 4.5;
        let (x1, z1) = out(mid.x, mid.z, a, far * 0.5);
        let (x2, z2) = out(mid.x, mid.z, a + 0.03, far);
        k.curve(&[(mid + Vec3::Y * 17.0, 1.5), (v(x1, 20.4, z1), 1.1), (v(x2, up, z2), 0.6)], OAK_LOG);
        leaves(k, v(x2, up + 1.4, z2), v(4.2, 3.0, 4.2), if i % 3 == 0 { LEAVES_BLOOM } else { LEAVES_OAK });
    }
    leaves(k, mid + Vec3::Y * 27.0, v(7.6, 5.4, 7.6), LEAVES_OAK);
    leaves(k, mid + v(1.6, 32.0, -1.0), v(4.6, 3.6, 4.6), LEAVES_OAK);
    // struts under the floor, and a lamp by each
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0;
        let ((x0, z0), (x1, z1)) = (spot(fx, fz, a, 2.6), spot(fx, fz, a, 7.2));
        k.strut((x0, 5, z0), (x1, deck - 1, z1), DARK_LOG);
        let (x, z) = spot(fx, fz, i as f32 / 8.0, 8.3);
        k.hang(x, deck - 1, z, 1, st(LANTERN, 1));
    }
    k.snail((fx, fz), (4.0, 5.4), (0, deck), 0.06, 11.5, OAK, MASHRAB);
    // a ring of seats below, the counting table, and stones that say who sat there. There is one more stone than seats
    for i in 0..9 {
        let a = 0.1 + i as f32 / 8.0 * 0.8;
        let (x, z) = out(mid.x, mid.z, a, 9.6);
        k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
    }
    for i in 0..10 {
        let (x, z) = spot(fx, fz, 0.06 + i as f32 / 9.0 * 0.88, 11.8);
        k.put(x, 1, z, FIELD_STONE);
        k.put(x, 2, z, st(FIELD_STONE, if i == 9 { shape::CUBE } else { shape::SLAB }));
    }
    k.bench(ST_BOARD, cx - 3, 1, 1, S);
    k.bench(ST_DESK, cx - 5, 1, cz - 6, E);
    k.focus(cx, 1, cz - 6, N);
    k.place("council", (cx - 9, cz - 9, cx + 9, cz + 9), 1);
    // upstairs: where it is written down
    let y = deck + 1;
    k.room("offices", (cx - 4, cz + 4, cx + 4, cz + 6), y, y + 5);
    k.room("library", (cx + 4, cz - 3, cx + 6, cz + 3), y, y + 5);
    // a tag for everybody who was ever born here, turning on their strings
    let (x, z) = out(mid.x, mid.z, 0.12, 7.4);
    let mut b: Vec<([i16; 3], State)> = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, c)| ([*a, 0, *c], st(OAK, shape::CARPET))).collect();
    for (i, (a, c)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
        for y in 1..=2 + i as i16 % 3 {
            b.push(([a, -y, c], st(BIRCH, shape::PLATE + (i % 4) as u16)));
        }
    }
    k.mover(v(x, 7.6, z), Motion::Spin { axis: 1, rate: 0.05 }, b);
    k.meadow((0, 0, k.w - 1, k.d - 1), 1, 0.12, &GRASSES);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 7, deck, cz - 7], [cx + 8, deck + 8, cz + 8], 0.5, FRAME, tile, true);
    k.far([cx - 11, 20, cz - 11], [cx + 12, 32, cz + 12], 0.35, LEAVES_OAK, LEAVES_OAK, false);
    k.far([cx - 2, 0, cz - 2], [cx + 3, 20, cz + 3], 0.2, OAK_LOG, OAK_LOG, false);
}

fn oasts(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    k.sheet(34, 4);
    k.family(if k.o.tier < 3 { 0 } else { 4 });
    let brick = k.pick(&[RED_BRICK, BRICK_BANDED, BRICK_DIAPER]);
    let tile = k.pick(&[ROOF_BARREL, ROOF_RED, ROOF_SCALE_RED]);
    (k.s.wall, k.s.roof) = (brick, tile);
    k.floor((0, 0, w - 1, 11), 0, |x, z| if (x * 5 + z * 3) % 11 < 2 { COBBLE } else { PATH });
    // the long store they lean on, open in the middle for a cart
    k.house(vec![Wing::new(2, 11, w - 3, d - 3, 2, Roof::Barn)], vec![0, 5, 10], Front::Bay, "split:brewhouse/8,cellar/4", "split:granary/6,garret/3");
    for i in 0..2 {
        let (x, z, r, high) = ([4, w - 5][i as usize], 7, 3.9f32, 9);
        let (fx, fz) = (x as f32, z as f32);
        k.disc(fx, fz, r, 0, COBBLE);
        k.drum(fx, fz, r, 1, high, brick);
        k.ring(fx, fz, r, r + 0.9, high, ASHLAR);
        // a floor of slats, and the hops spread to dry on it
        k.disc(fx, fz, r - 1.0, 5, FIN_WOOD);
        k.floor((x - 2, z - 2, x + 2, z), 6, |a, b| if (a - x).abs() + (b - z).abs() < 4 { st(ROOF_SEDUM, shape::SLAB) } else { AIR });
        k.about(fx, fz, r, 6, 0.0, |c, x, z, _| { c.put(x, 3, z, st(BARS, shape::PANE)); c.put(x, 8, z, WINDOW) });
        // the roof stops short of its point, and there is a hole
        for y in 0..9 {
            let q = 5.2 - y as f32 * 0.42;
            k.ring(fx, fz, q - 1.3, q, high + 1 + y, tile);
        }
        // the fire under it
        k.put(x, 1, z - 1, EMBER);
        for (a, b) in [(-1, -1), (1, -1), (0, -2)] {
            k.put(x + a, 1, z + b, st(brick, shape::SLAB));
        }
        // through from the store, upstairs and down
        for y in [1, 6] {
            k.fill((x, y, z + 3), (x, y + 1, 12), AIR);
        }
        // the hat, white, that keeps its back to the wind
        let mut b = vec![];
        for (y, z0, z1, half) in [(0i16, -1i16, 1i16, 1i16), (1, 0, 1, 1), (2, 0, 1, 1), (3, 0, 1, 0), (4, 1, 1, 0)] {
            for a in -half..=half {
                for c in z0..=z1 {
                    let inside = a == 0 && c == 0 && y < 3;
                    if !inside {
                        b.push(([a, y, c], if y == 4 { st(SIDING_WHITE, shape::SLAB) } else { SIDING_WHITE }));
                    }
                }
            }
        }
        for c in 2..=4 {
            b.push(([0, 3, -c], st(DARK_OAK, shape::BEAM_Z)));
        }
        b.push(([0, 3, -1], st(DARK_OAK, shape::BEAM_Z)));
        b.push(([0, 4, -4], st(SIDING_RED, shape::PLATE + W as u16)));
        b.push(([0, 2, -4], st(SIDING_RED, shape::PLATE + W as u16)));
        k.mover(v(fx + 0.5, high as f32 + 10.0, fz + 0.5), Motion::Swing { axis: 1, far: 0.9, every: 31.0, late: 0.12 + i as f32 * 0.07 }, b);
    }
    // sacks waiting for the cart, and the poles the hops came down from
    k.prop(p::CART, w as f32 * 0.5 + 0.5, 1.0, 5.0, 0.2);
    for (a, b) in [(-3.0, 8.4), (-2.2, 9.0), (3.0, 8.4), (2.3, 7.6)] {
        k.prop(p::SACK, w as f32 * 0.5 + a, 1.0, b, a);
    }
    for x in (1..w - 1).step_by(3) {
        k.post(x, d - 1, 1, 6, st(SPRUCE_LOG, shape::THIN));
        for y in 2..=6 {
            k.put(x + 1, y, d - 1, LEAVES_OAK);
        }
    }
    lamp_post(k, w / 2 - 3, 1, 2);
    lamp_post(k, w / 2 + 3, 1, 2);
    k.entry(w / 2, 0);
}

fn dovecote(k: &mut Work) {
    k.sheet(36, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let (stone, band) = if k.o.tier >= 2 { (k.pick(&[ASHLAR, PLASTER_WHITE, BRICK_BANDED]), ASHLAR_WHITE) } else { (k.pick(&[FIELD_STONE, PLASTER_WHITE, PLASTER_CREAM]), OAK) };
    let loft = 13;
    k.disc(fx, fz, 8.0, 0, PATH);
    // two walls, the inner one all holes
    k.drum(fx, fz, 5.4, 0, 18, stone);
    k.disc(fx, fz, 5.4, 0, COBBLE);
    for y in 1..=12 {
        for z in cz - 5..=cz + 5 {
            for x in cx - 5..=cx + 5 {
                let q = (x as f32 - fx).hypot(z as f32 - fz);
                if q > 3.75 && q <= 4.75 && k.free(x, y, z) {
                    let deep = (x + z + y) % 2 == 0 && y > 1 && y < 12;
                    // straw in most of them. In one or two of them something that is not straw
                    let s = if !deep { stone } else if k.r.chance(0.4) { st(HAY, shape::SLAB) } else if k.r.chance(0.012) { SKULLS } else { AIR };
                    k.put(x, y, z, s);
                }
            }
        }
    }
    k.disc(fx, fz, 4.6, loft, OAK);
    // the holes they come and go by, a shelf under each row of them
    for (row, y) in [7, 9, 11, 16].into_iter().enumerate() {
        for i in 0..18 {
            let (x, z) = spot(fx, fz, (i as f32 + (row % 2) as f32 * 0.5) / 18.0, 5.3);
            if (x - cx).abs() > 1 || z > cz {
                k.put(x, y, z, AIR);
            }
        }
        if y > 11 || y < 9 {
            k.ring(fx, fz, 5.4, 6.1, y - 1, st(band, shape::SLAB_TOP));
        }
    }
    // the way up goes round the outside of it
    k.snail((fx, fz), (6.2, 7.5), (0, loft), 0.25, 17.33, OAK, MASHRAB);
    k.floor((cx - 1, cz - 7, cx + 1, cz - 6), loft, |_, _| OAK);
    for x in cx - 1..=cx + 1 {
        k.fill((x, loft + 1, cz - 7), (x, loft + 3, cz - 6), AIR);
        k.put(x, loft + 1, cz - 7, st(MASHRAB, shape::PLATE + N as u16));
    }
    for y in [1, loft + 1] {
        k.gap((cx, y, cz - 4), N, 1, 2);
        k.door(cx, y, cz - 5, N, if y == 1 { DOOR_GREEN } else { DOOR_PLANK });
    }
    for i in 0..7 {
        // posts under it wherever it is high enough to want them
        let (x, z) = spot(fx, fz, 0.36 + i as f32 * 0.085, 7.5);
        let top = (1..loft).find(|y| !k.free(x, *y, z)).unwrap_or(0);
        k.post(x, z, 1, top - 1, st(OAK_LOG, shape::POST));
    }
    // a hat, a lantern on it for them to come home by, a bird on that
    let tile = if k.o.tier >= 2 { ROOF_WOOD } else { THATCH };
    hat(k, fx, fz, 6.8, 19.0, 9.0, 1.3, tile);
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.post(cx + a, cz + b, 25, 28, st(OAK_LOG, shape::POST));
    }
    k.put(cx, 28, cz, st(LANTERN, 1));
    hat(k, fx, fz, 2.2, 29.0, 3.5, 1.0, tile);
    k.prop(p::VANE, fx + 0.5, 32.5, fz + 0.5, 0.0);
    // the ladder that walks round the walls by itself
    k.post(cx, cz, 1, 12, st(OAK_LOG, shape::POST));
    let mut b = vec![];
    for y in [0i16, 7] {
        for a in 1..=3 {
            b.push(([a, y, 0], st(OAK, shape::BEAM_X)));
        }
    }
    for y in -1..=8 {
        b.push(([3, y, 0], st(LADDER, W as u16)));
    }
    k.mover(v(fx + 0.5, 4.5, fz + 0.5), Motion::Spin { axis: 1, rate: 0.022 }, b);
    for (a, b, dir) in [(-3, 0, E), (3, 0, W), (0, 3, N)] {
        k.bench(ST_COOP, cx + a, 1, cz + b, dir);
    }
    k.prop(p::SACK, fx + 2.4, 1.0, fz + 2.6, 0.4);
    k.prop(p::BASKET, fx - 1.4, 1.0, fz + 2.6, 0.0);
    k.place("coop", (cx - 3, cz - 3, cx + 3, cz + 3), 1);
    // up there somebody reads what they bring back
    let y = loft as f32 + 1.0;
    k.prop(p::BED, fx - 2.4, y, fz + 1.4, 0.0);
    k.prop(p::DESK, fx + 0.8, y, fz + 3.6, 0.0);
    k.prop(p::STOOL, fx + 0.8, y, fz + 2.3, 2.0);
    k.prop(p::LETTER, fx + 0.6, y + 0.82, fz + 3.5, 0.3);
    k.prop(p::CANDLES, fx + 1.3, y + 0.82, fz + 3.7, 0.0);
    k.prop(p::TRUNK, fx + 3.6, y, fz + 0.2, 3.0);
    k.hang(cx, loft + 5, cz, 1, st(LANTERN, 1));
    k.place("garret", (cx - 3, cz - 3, cx + 3, cz + 3), loft + 1);
    // roses at the foot, because this is still Hearthvale
    for i in 0..26 {
        let (x, z) = spot(fx, fz, 0.06 + i as f32 / 26.0 * 0.2, 6.3);
        if k.free(x, 1, z) && x > cx + 1 {
            k.put(x, 0, z, GRASS);
            k.put(x, 1, z, BLOOMS[i % 8]);
        }
        let (x, z) = spot(fx, fz, 0.74 + i as f32 / 26.0 * 0.2, 6.2);
        if x < cx - 1 {
            for y in 1..k.r.int(3, 9) {
                if k.c.is_solid(x + 1, y, z) {
                    k.soft(x, y, z, st(VINE, E as u16));
                } else if k.c.is_solid(x, y, z + 1) {
                    k.soft(x, y, z, st(VINE, S as u16));
                }
            }
        }
    }
    for x in [cx - 2, cx + 2] {
        k.put(x, 3, cz - 6, st(LANTERN, 1));
    }
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 5, 0, cz - 5], [cx + 6, 18, cz + 6], 0.0, stone, tile, false);
    k.far([cx - 7, 18, cz - 7], [cx + 8, 28, cz + 8], 0.9, tile, tile, false);
}

fn cider_tun(k: &mut Work) {
    k.sheet(26, 4);
    let (w, cx) = (k.w, k.w / 2);
    let (z0, z1) = (8, k.d - 3);
    let (fy, long) = (6.4, (z1 - z0) as f32);
    let staves = if k.o.tier >= 2 { [OAK, TEAK] } else { [SPRUCE, OAK] };
    let fat = move |z: i32| 7.9 - 1.0 * (((z - z0) as f32 / long - 0.5) * 2.0).powi(2);
    k.floor((0, 0, w - 1, k.d - 1), 0, |x, z| if (x - cx).abs() < 2 && z < z0 { COBBLE } else if (x * 7 + z * 3) % 9 < 4 { PATH } else { GRASS });
    for z in z0..=z1 {
        let r = fat(z);
        let end = z == z0 || z == z1;
        let hoop = [z0, z0 + 1, z0 + 5, z1 - 5, z1 - 1, z1].contains(&z);
        for y in 0..=16 {
            for x in 0..w {
                let (dx, dy) = ((x - cx) as f32, y as f32 + 0.5 - fy);
                let q = dx.hypot(dy);
                if q > r + if hoop { 0.8 } else { 0.0 } {
                    continue;
                }
                let turn = (dy.atan2(dx) / TAU * 36.0).floor() as i32;
                let s = if q > r { STEEL_DARK } else if y == 0 { OAK } else if q > r - 1.2 { staves[turn.rem_euclid(2) as usize] } else if end { if y == 8 { DARK_OAK } else { staves[(x / 2 % 2) as usize] } } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    // the head of it: a door, two round lights, the tap over the door, and what it is all about over that
    let head = z0;
    for y in 1..=15 {
        for x in cx - 8..=cx + 8 {
            let q = ((x - cx) as f32).hypot(y as f32 + 0.5 - fy);
            if q <= fat(z0) + 0.8 && q > fat(z0) - 0.8 {
                k.put(x, y, head - 1, staves[0]);
            }
        }
    }
    k.fill((cx - 1, 1, head), (cx + 1, 3, head), DARK_LOG);
    k.gap((cx, 1, head + 1), N, 1, 2);
    k.door(cx, 1, head, N, if k.o.tier >= 1 { DOOR_GREEN } else { DOOR_PLANK });
    for x in [cx - 4, cx + 4] {
        for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            k.put(x + a, 5 + b, head, if a == 0 && b == 0 { GLASS_AMBER } else { WINDOW });
        }
        k.put(x, 3, head - 1, st(FLOWER_BOX, shape::SLAB_TOP));
    }
    for x in [cx - 2, cx + 2] {
        k.put(x, 3, head - 1, st(LANTERN, 1));
    }
    for (a, b, m) in [(0, 0, RED_LACQUER), (1, 0, RED_LACQUER), (-1, 0, RED_LACQUER), (0, -1, RED_LACQUER), (1, 1, RED_LACQUER), (-1, 1, RED_LACQUER), (0, 1, DARK_LOG), (0, 2, DARK_LOG), (1, 2, SIDING_GREEN)] {
        k.put(cx + a, 11 + b, head - 1, st(m, shape::PANEL + S as u16));
    }
    k.put(cx, 7, head - 1, BRASS);
    for z in head - 4..head - 1 {
        k.put(cx, 7, z, st(BRASS, shape::BEAM_Z));
    }
    k.put(cx, 6, head - 4, st(BRASS, shape::POST));
    k.put(cx, 7, head - 4, BRASS);
    k.put(cx, 8, head - 3, st(BRASS, shape::POST));
    for x in cx - 1..=cx + 1 {
        k.put(x, 9, head - 3, st(DARK_OAK, shape::BEAM_X));
    }
    // chocks to keep it where it is
    for z in [z0 + 2, z0 + 3, z1 - 3, z1 - 2] {
        for (x, d) in [(cx - 7, E), (cx + 7, W)] {
            k.put(x, 1, z, FIELD_STONE);
            k.put(x, 2, z, st(FIELD_STONE, shape::STAIR + (d as u16 + 2) % 4));
            k.put(x - DIR[d].0, 1, z, st(FIELD_STONE, shape::STAIR + d as u16));
        }
    }
    // a gallery down both sides and across the end
    let y = 6;
    for z in z0 + 1..z1 {
        for x in cx - 7..=cx + 7 {
            if ((x - cx).abs() >= 4 || z > z1 - 4) && k.free(x, y, z) {
                k.put(x, y, z, OAK);
            }
        }
        if z <= z1 - 4 {
            for (x, d) in [(cx - 4, E), (cx + 4, W)] {
                k.put(x, y + 1, z, st(MASHRAB, shape::PLATE + d as u16));
            }
        }
    }
    for x in cx - 3..=cx + 3 {
        k.put(x, y + 1, z1 - 3, st(MASHRAB, shape::PLATE + N as u16));
    }
    for z in [z0 + 4, z0 + 9] {
        for x in [cx - 4, cx + 4] {
            k.post(x, z, 1, y - 1, st(DARK_LOG, shape::POST));
        }
    }
    k.flight((cx + 3, 1, z0 + 3), S, 6, 1, OAK, KEEP);
    for z in z0 + 8..=z0 + 9 {
        k.put(cx + 3, y, z, OAK);
        k.put(cx + 4, y + 1, z, AIR);
    }
    k.put(cx + 3, y + 1, z0 + 9, st(MASHRAB, shape::PLATE_L + 1));
    k.put(cx + 3, y + 1, z0 + 8, st(MASHRAB, shape::PLATE + W as u16));
    // the bar under the gallery, and what is drunk there
    for (i, b) in [ST_TAP, ST_TAP, ST_REGISTER].into_iter().enumerate() {
        k.bench(b, cx - 3, 1, z0 + 3 + i as i32 * 2, E);
        k.put(cx - 3, 1, z0 + 4 + i as i32 * 2, st(DARK_OAK, shape::SLAB_TOP));
    }
    for z in [6.0, 7.4] {
        k.prop(p::BARREL, cx as f32 - 3.4, 1.0, z0 as f32 + z, 0.0);
    }
    k.bench(ST_STOVE, cx - 3, 1, z1 - 1, N);
    k.prop(p::HEARTH, cx as f32 + 0.5, 1.0, z1 as f32 - 0.3, 0.0);
    k.laid(p::TABLE, cx as f32 + 0.6, 1.0, z0 as f32 + 10.5, 0.0, p::STOOL, &[N, E, W], &[p::TANKARD, p::MEAL]);
    k.laid(p::TABLE, cx as f32 + 0.4, 1.0, z0 as f32 + 5.4, 0.0, p::STOOL, &[N, S], &[p::MEAL, p::CANDLES]);
    k.laid(p::TABLE, cx as f32 + 3.4, 1.0, z1 as f32 - 2.6, 0.0, p::STOOL, &[N, W], &[p::TANKARD]);
    for (i, z) in [z0 + 3, z0 + 7, z0 + 11].into_iter().enumerate() {
        for x in [cx as f32 - 5.3, cx as f32 + 6.3] {
            k.laid(p::TABLE, x, y as f32 + 1.0, z as f32 + 0.5, 0.0, p::STOOL, &[N, S], &[if i == 1 { p::CHESS } else { p::TANKARD }]);
        }
    }
    k.prop(p::GUITAR, cx as f32 - 0.4, y as f32 + 1.0, z1 as f32 - 0.4, 0.0);
    k.prop(p::STOOL, cx as f32 + 0.6, y as f32 + 1.0, z1 as f32 - 1.0, 0.0);
    for z in [z0 + 4, z0 + 8, z0 + 12] {
        k.hang(cx, 13, z, 2, st(LANTERN, 1));
    }
    k.place("tavern", (cx - 5, z0 + 1, cx + 5, z1 - 1), 1);
    k.place("lounge", (cx - 6, z0 + 2, cx + 6, z1 - 1), y + 1);
    k.fill((cx + 1, 12, z1 - 2), (cx + 2, 17, z1 - 1), FIELD_STONE);
    k.put(cx + 1, 18, z1 - 1, st(FIELD_STONE, shape::WALL));
    k.smoke(cx + 1, 19, z1 - 1);
    // out in front: the stone that goes round over the apples, with nothing harnessed to it
    let (mx, mz) = (4.0f32, 4.0f32);
    k.ring(mx, mz, 2.6, 3.6, 1, st(FIELD_STONE, shape::WALL));
    k.ring(mx, mz, 0.6, 2.6, 0, SHROOM_RED);
    k.post(4, 4, 1, 3, st(OAK_LOG, shape::POST));
    let mut b: Vec<([i16; 3], State)> = (-1..=3i16).map(|a| ([a, 0, 0], st(OAK, shape::BEAM_X))).collect();
    for y in -1..=1i16 {
        for z in -1..=1i16 {
            if (y, z) != (0, 0) {
                b.push(([2, y, z], if y != 0 && z != 0 { st(STONE, if y > 0 { shape::STAIR } else { shape::STAIR_TOP } + if z > 0 { N } else { S } as u16) } else { STONE }));
            }
        }
    }
    k.mover(v(mx + 0.5, 2.5, mz + 0.5), Motion::Spin { axis: 1, rate: 0.035 }, b);
    let far = w as f32 - 3.5;
    k.laid(p::LONG_TABLE, far, 1.0, 3.5, 1.0, p::BENCH, &[N, S], &[p::TANKARD, p::APPLE, p::BREAD]);
    for (x, z) in [(w as f32 - 1.2, 6.4), (w as f32 - 2.2, 6.9), (w as f32 - 1.4, 7.6)] {
        k.prop(p::BASKET, x, 1.0, z, x);
        k.prop(p::APPLE, x + 0.1, 1.2, z, 0.0);
    }
    k.sign(cx, 5, head - 1, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 7, 0, z0], [cx + 8, 14, z1 + 1], 0.3, staves[0], staves[1], false);
}

fn ovens(k: &mut Work) {
    k.sheet(30, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let brick = k.pick(&[RED_BRICK, BROWN_BRICK, BRICK_BANDED]);
    let tile = if k.o.tier >= 3 { ROOF_BARREL } else { THATCH };
    k.disc(fx, fz, 11.2, 0, TILE_TERRACOTTA);
    k.ring(fx, fz, 10.4, 11.2, 0, COBBLE);
    // one roof like a skirt round one chimney
    k.drape((0, 0, k.w - 1, k.d - 1), tile, |x, z| {
        let q = (x as f32 - fx).hypot(z as f32 - fz);
        (q < 11.4).then(|| 5.0 + 7.6 * (1.0 - q / 11.5).powf(0.85))
    });
    for y in 1..=20 {
        k.disc(fx, fz, if y < 12 { 2.6 } else { 1.9 }, y, brick);
    }
    k.disc(fx, fz, 2.6, 18, ASHLAR);
    k.put(cx, 21, cz, EMBER);
    for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
        k.put(cx + a, 21, cz + b, st(brick, if a == 0 || b == 0 { shape::WALL } else { shape::CUBE }));
    }
    k.smoke(cx, 23, cz);
    // five ovens round the foot of it, and a sixth one longer than the rest
    for i in 0..6 {
        let a = i as f32 / 6.0;
        if i == 3 {
            continue;
        }
        let (x, z) = spot(fx, fz, a, 4.3);
        k.dome(x as f32, 1, z as f32, 2.2, 3, HERRING_BRICK, None);
        k.put(x, 1, z, EMBER);
        let dir = [N, E, E, S, W, W][i];
        let (dx, dz) = DIR[dir];
        let (ox, oz) = (x + dx * 2, z + dz * 2);
        k.fill((ox, 1, oz), (ox + dx, 3, oz + dz), AIR);
        k.bench(ST_OVEN, ox, 1, oz, dir);
        k.put(ox, 2, oz, st(HERRING_BRICK, shape::STAIR + (dir as u16 + 2) % 4));
    }
    // it is never lit, and never cold, and there is a chain on it
    for z in cz + 3..=cz + 6 {
        for x in cx - 1..=cx + 1 {
            for y in 1..=3 {
                k.put(x, y, z, if x == cx && y < 3 { if z == cz + 6 { st(BARS, shape::PANE) } else { EMBER } } else if y == 3 && x != cx { st(HERRING_BRICK, shape::STAIR + if x < cx { E } else { W } as u16) } else { HERRING_BRICK });
            }
        }
    }
    // posts, and a low wall between them to stand bread on
    for i in 0..16 {
        let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 16.0, 10.5);
        k.post(x, z, 1, 4, st(OAK_LOG, shape::POST));
        if i % 4 == 0 || i % 4 == 3 {
            let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 16.0, 9.5);
            k.put(x, 4, z, st(LANTERN, 1));
        }
    }
    for i in 0..66 {
        let a = i as f32 / 66.0;
        if [0.0, 0.25, 0.5, 0.75, 1.0].iter().any(|g: &f32| (a - g).abs() < 0.045) {
            continue;
        }
        let (x, z) = spot(fx, fz, a, 10.5);
        k.soft(x, 1, z, st(FIELD_STONE, shape::WALL));
    }
    // where it is kneaded, where it is sold, where one waits for it
    k.bench(ST_REGISTER, cx - 3, 1, cz - 9, N);
    k.prop(p::DISPLAY_CASE, fx - 3.5, 1.0, fz - 8.5, 0.0);
    k.prop(p::BREAD, fx - 3.4, 2.07, fz - 8.5, 0.3);
    for (a, dir, t) in [(0.13, 0.5, [p::BREAD, p::PIE]), (0.87, 3.5, [p::PIE, p::CAKE])] {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 9.0);
        k.laid(p::LONG_TABLE, x, 1.0, z, dir, p::STOOL, &[], &t);
    }
    for a in [0.36, 0.42, 0.58, 0.64] {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 9.3);
        k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
    }
    for (i, a) in [0.19, 0.21, 0.31, 0.8, 0.7].into_iter().enumerate() {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 9.6);
        k.prop(if i > 2 { p::BARREL } else { p::SACK }, x, 1.0, z, i as f32);
    }
    k.place("bakery", (cx - 9, cz - 9, cx + 9, cz + 9), 1);
    // the smoke turns a little wheel, and the wheel turns whatever is on the spit that day
    let b = [(1i16, 0i16, E), (-1, 0, W), (0, 1, S), (0, -1, N)].iter().map(|(a, c, d)| ([*a, 0, *c], st(BRASS, shape::PLATE + *d as u16))).chain([([0, 0, 0], st(STEEL_DARK, shape::THIN)), ([0, 1, 0], st(BRASS, shape::SLAB))]).collect();
    k.mover(v(fx + 0.5, 22.5, fz + 0.5), Motion::Spin { axis: 1, rate: 0.16 }, b);
    k.entry(cx, 0);
    k.far([cx - 10, 0, cz - 10], [cx + 11, 12, cz + 11], 0.7, brick, tile, false);
    k.far([cx - 1, 12, cz - 1], [cx + 2, 21, cz + 2], 0.0, brick, brick, false);
}

fn burrows(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    k.sheet(24, 8);
    let seed = k.r.next_u64() as u32;
    let front = 5;
    let homes = [6, w / 2, w - 7];
    let hill = move |x: i32, z: i32| -> f32 {
        if z < front {
            return 0.0;
        }
        let a = ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0).abs();
        let b = ((z - 12) as f32 / (d - 11) as f32).max(0.0);
        // it lifts an eyebrow over each door
        let brow = homes.iter().map(|c| 1.0 - ((x - c + 1) as f32 / 4.6).abs()).fold(0.0, f32::max) * (1.0 - (z - front) as f32 / 5.0).max(0.0) * 1.3;
        let lump = fbm2(seed, x as f32 * 0.17, z as f32 * 0.17, 2) * 1.2 * (1.0 - a.powi(4));
        ((5.9 + (z - front).min(4) as f32 * 1.0 + brow) * (1.0 - a.powi(9)) * (1.0 - b.powf(2.4)) + lump).max(0.0)
    };
    // the hill, and it is only a hill to anybody who comes at it from behind
    for z in front..d {
        for x in 0..w {
            let t = (hill(x, z) * 2.0).round() as i32;
            if t < 1 {
                continue;
            }
            let top = t / 2;
            for y in 0..=top {
                k.put(x, y, z, if y < top { if z == front && y > 0 && y < 5 { FIELD_STONE } else { DIRT } } else if t % 2 == 1 { DIRT } else { GRASS });
            }
            if t % 2 == 1 {
                k.put(x, top, z, GRASS);
                k.put(x, top + 1, z, st(GRASS, shape::SLAB));
            } else if k.r.chance(0.34) {
                let g = if k.r.chance(0.3) { k.pick(&BLOOMS) } else { k.pick(&GRASSES) };
                k.put(x, top + 1, z, g);
            }
        }
    }
    k.floor((0, 0, w - 1, front - 1), 0, |x, z| if z == 1 || z == 2 { PATH } else if (x + z) % 9 == 0 { COARSE_DIRT } else { GRASS });
    let paint = [(SIDING_GREEN, DOOR_GREEN), (SIDING_RED, DOOR_RED), (SIDING_BLUE, DOOR_BLUE), (SIDING_YELLOW, DOOR_OAK)];
    let first = k.r.below(4);
    let rich = k.o.tier >= 2;
    let (lining, boards) = if rich { (k.pick(&[PLASTER_CREAM, PANEL_OAK, PLASTER_YELLOW]), HERRING_OAK) } else { (k.pick(&[PLASTER_CREAM, SPRUCE]), OAK) };
    for (i, c) in homes.into_iter().enumerate() {
        let (z0, z1) = (front, 20);
        k.fill((c - 4, 0, z0), (c + 4, 5, z1), lining);
        k.fill((c - 4, 0, z0), (c + 4, 5, z0), FIELD_STONE);
        k.floor((c - 3, z0 + 1, c + 3, z1 - 1), 0, |_, _| boards);
        k.hollow((c - 3, z0 + 1, c + 3, z1 - 1), 1, 4);
        // the ceiling comes round to meet the walls, a beam every few steps
        for z in z0 + 1..z1 {
            for (x, q) in [(c - 3, W), (c + 3, E)] {
                k.put(x, 4, z, st(if z % 3 == 0 { OAK_LOG } else { lining }, shape::STAIR_TOP + q as u16));
            }
            if z % 3 == 0 {
                for x in c - 2..=c + 2 {
                    k.put(x, 4, z, st(OAK_LOG, shape::BEAM_X));
                }
            }
        }
        // round openings from room to room
        for z in [z0 + 6, z0 + 10] {
            for x in c - 3..=c + 3 {
                for y in 1..=4 {
                    let a = (x - c).abs();
                    k.put(x, y, z, if a < 2 && y < 3 || a == 0 && y == 3 { AIR } else if a == 1 && y == 3 { st(OAK_LOG, shape::STAIR_TOP + if x < c { W } else { E } as u16) } else { lining });
                }
            }
        }
        // the round door, a round window, a step
        let dx = c - 1;
        let (board, door) = paint[(first + i) % 4];
        for a in -2..=2i32 {
            for y in 1..=4 {
                let rim = a.abs() == 2 || y == 4;
                let s = if a.abs() == 2 && y == 4 { FIELD_STONE } else if rim { TEAK } else { board };
                k.put(dx + a, y, z0, s);
                k.put(dx + a, y, z0 - 1, if a.abs() == 2 && y == 4 { AIR } else if rim { st(TEAK, shape::PANEL + S as u16) } else { AIR });
            }
        }
        k.put(dx, 3, z0, st(GLASS_AMBER, 0));
        k.door(dx, 1, z0, N, door);
        k.hollow((dx - 1, z0 + 1, dx + 1, z0 + 1), 1, 3);
        k.put(c + 3, 2, z0, GLASS_AMBER);
        k.put(c + 3, 3, z0, GLASS_AMBER);
        k.put(c + 3, 4, z0 - 1, st(TEAK, shape::SLAB_TOP));
        k.put(c + 3, 1, z0 - 1, st(FLOWER_BOX, 0));
        k.put(dx + 3, 3, z0 - 1, st(LANTERN, 1));
        k.floor((dx, 0, dx, z0 - 1), 0, |_, _| COBBLE);
        // (a bar for the door. It is on the outside, and so is the bar)
        for a in [-1, 1] {
            k.put(dx + a, 2, z0 - 1, st(DARK_LOG, shape::PLATE + S as u16));
        }
        // who lives here (the openings are shown to the furnishers as doors, or they would put a dresser in one)
        for z in [z0 + 6, z0 + 10] {
            k.door(c, 1, z, N, DOOR_OAK);
        }
        let from = k.c.rooms.len();
        k.room("living", (c - 3, z0 + 1, c + 3, z0 + 5), 1, 4);
        let side = (i == 1) as i32 * 2; // (there is a stair down along that wall)
        k.room("kitchen", (c - 3, z0 + 7, c + 3 - side, z0 + 9), 1, 4);
        k.room("bedroom", (c - 3, z0 + 11, c + 3 - side, z1 - 1), 1, 4);
        for z in [z0 + 6, z0 + 10] {
            k.hollow((c, z, c, z), 1, 2);
        }
        for r in &mut k.c.rooms[from..] {
            r.unit = 64 + i as u16;
        }
        let top = hill(c + 2, z0 + 3) as i32 + 1;
        k.post(c + 2, z0 + 3, 5, top + 2, FIELD_STONE);
        k.put(c + 2, top + 3, z0 + 3, st(TILE_TERRACOTTA, shape::POST));
        k.smoke(c + 2, top + 4, z0 + 3);
        // a bit of garden each
        for x in c - 3..=c + 4 {
            if (x - dx).abs() > 1 {
                k.put(x, 0, 0, GRASS);
                k.put(x, 1, 0, st(OAK, shape::FENCE));
                let g = k.pick(&BLOOMS);
                k.put(x, 1, 3, g);
            }
        }
    }
    // the one in the middle has a cellar, and the cellar has a door in it that nobody here made
    let c = homes[1];
    k.fill((c - 4, -6, 17), (c + 4, -1, d - 1), COBBLE);
    k.hollow((c - 3, 18, c + 3, d - 2), -5, -2);
    k.fill((c + 2, -5, 15), (c + 2, 0, 18), COBBLE);
    k.flight((c + 3, -5, 19), N, 6, 1, STONE_BRICK, COBBLE);
    for z in 14..=17 {
        k.put(c + 2, 1, z, st(OAK, shape::PLATE + E as u16));
    }
    k.room("cellar", (c - 1, 18, c + 1, 19), -5, -1);
    for (a, b) in [(-2.5, 1.6), (-1.6, 1.8), (0.4, 1.7), (1.4, 1.6)] {
        k.prop(p::BARREL, c as f32 + 0.5 + a, -5.0, d as f32 - 1.0 - b + 0.6, 0.0);
    }
    k.put(c - 1, -2, 20, st(LANTERN, 1));
    let z = 21;
    for x in 4..=c - 4 {
        let rib = x % 3 == 0;
        for y in -6..=-1 {
            for a in -2..=2i32 {
                let edge = a.abs() == 2 || y == -6 || y == -1;
                k.put(x, y, z + a, if edge { if y == -6 && a.abs() < 2 { BIO_PLATE } else if rib { BIO_RIB } else { COARSE_DIRT } } else { AIR });
            }
        }
    }
    k.fill((4, -5, z - 1), (4, -2, z + 1), BIO_SINEW);
    k.put(4, -4, z, BIO_EYE);
    k.fill((c - 4, -5, z - 1), (c - 4, -2, z + 1), COBBLE);
    k.door(c - 4, -5, z, E, DOOR_BARS);
    for a in [-1, 1] {
        k.put(c - 3, -4, z + a, st(DARK_LOG, shape::BEAM_Z));
    }
    k.prop(p::TAG_BIN, 6.5, -5.0, z as f32 - 0.6, 1.0);
    k.prop(p::STOOL, 7.6, -5.0, z as f32 + 1.4, 1.0);
    k.place("store", (5, z - 1, c - 5, z + 1), -5);
    // what grows on it hangs down in front
    for x in 0..w {
        if homes.iter().any(|c| (x - c + 1).abs() < 3) || k.r.chance(0.4) {
            continue;
        }
        let top = (2..12).rev().find(|y| k.c.is_solid(x, *y, front)).unwrap_or(2);
        for y in (top - k.r.int(1, 4)).max(2)..=top {
            k.soft(x, y, front - 1, st(VINE, S as u16));
        }
    }
    // the top belongs to everybody
    let (tx, tz) = (w / 2 - 4, 13);
    let y = (hill(tx, tz) * 2.0).round() as i32 / 2 + 1;
    k.tree(Tree::Olive, tx, y, tz);
    k.prop(p::LAUNDRY, w as f32 * 0.5 + 6.0, (hill(w / 2 + 6, 14) * 2.0).round() / 2.0, 14.5, 0.0);
    k.entry(homes[1] - 1, 0);
    k.far([1, 0, front], [w - 1, 7, d - 3], 0.25, GRASS, GRASS, false);
}

fn shearing(k: &mut Work) {
    k.sheet(24, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let wall = if k.o.tier >= 2 { k.pick(&[FRAME, FRAME_BRICK]) } else { k.pick(&[SPRUCE, BATTEN_DARK, FRAME]) };
    k.disc(fx, fz, 12.8, 0, PATH);
    k.ring(fx, fz, 6.8, 11.0, 0, OAK);
    k.disc(fx, fz, 6.0, 0, COARSE_DIRT);
    // a roof with no beginning, over a wall on the outside and posts on the inside
    for y in 1..=5 {
        k.ring(fx, fz, 10.7, 11.7, y, if y == 1 { FIELD_STONE } else { wall });
    }
    k.drape((0, 0, k.w - 1, k.d - 1), THATCH, |x, z| {
        let q = (x as f32 - fx).hypot(z as f32 - fz);
        (6.3..12.9).contains(&q).then(|| 9.0 - (q - 9.4).abs() * 1.12)
    });
    for i in 0..20 {
        let a = (i as f32 + 0.5) / 20.0;
        let (x, z) = spot(fx, fz, a, 7.2);
        k.post(x, z, 1, 6, st(OAK_LOG, shape::POST));
        let (x, z) = spot(fx, fz, a, 11.4);
        k.post(x, z, 1, 5, OAK_LOG);
    }
    for i in 0..10 {
        let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 10.0 + 0.05, 11.2);
        if (x - cx).abs() > 3 || z > cz {
            k.put(x, 3, z, WINDOW);
        }
    }
    // in at the front, between the horns
    k.fill((cx - 2, 1, 0), (cx + 2, 5, cz - 6), AIR);
    k.fill((cx - 1, 0, 0), (cx + 1, 0, cz - 6), COBBLE);
    for x in [cx - 2, cx + 2] {
        k.post(x, 1, 1, 6, OAK_LOG);
        k.post(x, 2, 1, 5, OAK_LOG);
        for z in 2..=cz - 7 {
            for y in 1..=4 {
                k.put(x, y, z, wall);
            }
        }
        k.fill((x, 1, 4), (x, 2, 4), AIR);
    }
    let mid = fx + 0.5;
    k.fill((cx - 3, 6, 1), (cx + 3, 6, 2), OAK_LOG);
    // what they put over the gate: the ram, bigger than any ram has been
    let ram = [
        "..hhh.www.hhh..",
        ".hh.hhwwwhh.hh.",
        "hh....www....hh",
        "hh..hhfffhh..hh",
        "hh.hh.fff.hh.hh",
        "hh.h.efffe.h.hh",
        ".hh...fff...hh.",
        "..hh..fff..hh..",
        ".......n.......",
    ];
    for (row, line) in ram.iter().enumerate() {
        for (col, m) in line.chars().enumerate() {
            let (x, y) = (cx - 7 + col as i32, 15 - row as i32);
            match m {
                'h' => k.fill((x, y, 1), (x, y, 2), BONE_BRICK),
                'w' => k.fill((x, y, 0), (x, y, 3), SAILCLOTH),
                'f' => k.fill((x, y, if row > 4 { 0 } else { 1 }), (x, y, 2), BATTEN_TAR),
                'e' => k.put(x, y, 1, LAMP_WARM),
                'n' => k.put(x, y, 0, st(BATTEN_TAR, shape::SLAB_TOP)),
                _ => {}
            }
        }
    }
    // a wheel with a notch for everyone who goes through
    k.gear(v(mid, 11.5, 4.5), 3, 2, 0.03, OAK, DARK_OAK);
    k.post(cx, 5, 8, 11, st(DARK_LOG, shape::POST));
    // the ring is cut up like a cake: wool, looms, and pens for those who are waiting
    for a in [0.18, 0.36, 0.64, 0.82] {
        for r in 7..=11 {
            let (x, z) = spot(fx, fz, a, r as f32);
            for y in 1..=if a < 0.7 && a > 0.3 { 5 } else { 2 } {
                k.soft(x, y, z, if y > 2 || a < 0.7 { wall } else { st(OAK, shape::FENCE) });
            }
        }
    }
    let loom = [(-3, 9, N), (1, 9, N), (4, 9, N)];
    for (a, b, dir) in loom {
        k.bench(ST_LOOM, cx + a, 1, cz + b, dir);
    }
    for (a, b, dir) in [(-9, -2, E), (-9, 3, E), (9, -3, W)] {
        k.bench(ST_TROUGH, cx + a, 1, cz + b, dir);
    }
    k.prop(p::SPINNING, fx - 0.6, 1.0, fz + 9.4, 0.0);
    k.prop(p::STOOL, fx - 0.6, 1.0, fz + 8.4, 2.0);
    for (i, a) in [0.22, 0.25, 0.28, 0.3, 0.33].into_iter().enumerate() {
        let (x, z) = out(mid, fz + 0.5, a, 10.0);
        k.prop(p::WOOL_BALE, x, 1.0 + (i % 2) as f32 * 0.0, z, a * 4.0 + 1.0);
        let (x, z) = spot(fx, fz, a, 9.0);
        k.soft(x, 1, z, st(SAILCLOTH, shape::SLAB));
    }
    // rails along the inside, with a way through to each part
    for i in 0..56 {
        let a = i as f32 / 56.0;
        if a < 0.1 || a > 0.9 || [0.27, 0.5, 0.73].iter().any(|g: &f32| (a - g).abs() < 0.035) {
            continue;
        }
        let (x, z) = spot(fx, fz, a, 7.2);
        k.soft(x, 1, z, st(OAK, shape::FENCE));
    }
    // the last pen has a lock on it, and straw, and a stool
    let (bx, bz) = (cx - 9, cz - 6);
    for z in bz - 1..=bz + 2 {
        for x in bx - 1..=bx + 2 {
            for y in 1..=3 {
                if (x == bx + 2 || z == bz + 2) && k.free(x, y, z) {
                    k.put(x, y, z, st(BARS, shape::PANE));
                }
            }
        }
    }
    k.door(bx + 1, 1, bz + 2, S, DOOR_BARS);
    k.prop(p::BUCKET, bx as f32 + 1.4, 1.0, bz as f32 + 0.4, 0.0);
    k.prop(p::STOOL, bx as f32 + 0.6, 1.0, bz as f32 + 1.4, 1.0);
    // the floor in the middle where it is done
    k.disc(fx, fz, 2.6, 0, SPRUCE);
    k.post(cx, cz, 1, 4, st(OAK_LOG, shape::POST));
    k.put(cx, 5, cz, LANTERN);
    for (a, r) in [(0.1, 2.0), (0.45, 2.2), (0.8, 1.9)] {
        let (x, z) = out(mid, fz + 0.5, a, r);
        k.prop(p::STOOL, x, 1.0, z, 0.0);
    }
    k.put(cx + 1, 1, cz + 1, st(SAILCLOTH, shape::SLAB));
    k.put(cx - 1, 1, cz - 1, st(SAILCLOTH, shape::CARPET));
    for a in [0.3, 0.5, 0.7] {
        let (x, z) = spot(fx, fz, a, 8.4);
        k.put(x, 5, z, st(LANTERN, 1));
    }
    k.place("weaving", (cx - 5, cz + 7, cx + 6, cz + 10), 1);
    k.place("stable", (cx - 11, cz - 5, cx - 7, cz + 5), 1);
    k.bench(ST_BOARD, cx + 4, 1, 1, N);
    k.entry(cx, 0);
    k.far([cx - 11, 0, cz - 11], [cx + 12, 9, cz + 12], 0.12, wall, THATCH, false);
}

fn maypole(k: &mut Work) {
    k.sheet(28, 4);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    k.disc(fx, fz, 11.4, 0, GRASS);
    k.ring(fx, fz, 6.4, 7.8, 0, PATH);
    k.floor((cx - 1, 0, cx + 1, cz - 7), 0, |_, _| PATH);
    k.disc(fx, fz, 1.6, 0, FIELD_STONE);
    // the pole, in a spiral of paint
    for y in 1..=20 {
        k.put(cx, y, cz, if y % 4 < 2 { st(RED_LACQUER, shape::POST) } else { st(PLASTER_WHITE, shape::POST) });
    }
    for (a, b) in DIR {
        k.put(cx + a, 1, cz + b, st(FIELD_STONE, shape::SLAB));
    }
    k.put(cx, 21, cz, LEAVES_BLOOM);
    k.put(cx, 22, cz, st(GOLD, shape::THIN));
    // the ribbons. Nobody is holding them
    let dye = [AWNING_RED, PLASTER_BLUE, PLASTER_YELLOW, PLASTER_PINK, SIDING_GREEN, SAILCLOTH, SIDING_RED, SIDING_TEAL];
    let turn = k.r.below(8);
    let mut b = vec![];
    for i in 0..8usize {
        let a = i as f32 / 8.0 * TAU;
        let (s, c) = a.sin_cos();
        let m = dye[(i + turn) % 8];
        let mut last = (0i16, 0i16);
        for y in 0..=14i16 {
            let far = 0.8 + 5.8 * (y as f32 / 14.0).powf(1.5);
            let at = ((s * far).round() as i16, (-c * far).round() as i16);
            let side = match i { 0 | 4 => W, 2 | 6 => N, _ => N } as u16;
            b.push(([at.0, -y, at.1], st(m, shape::PLATE + side)));
            if at != last && y > 0 {
                b.push(([last.0, -y, last.1], st(m, shape::PLATE + side)));
            }
            last = at;
        }
        b.push(([last.0, -15, last.1], st(LEAVES_BLOOM, 0)));
    }
    k.mover(v(fx + 0.5, 19.5, fz + 0.5), Motion::Spin { axis: 1, rate: 0.018 }, b);
    // stones about the green, one for each time the ground was good to them. The last is already cut
    for i in 0..9 {
        let a = 0.1 + i as f32 * 0.1;
        let (x, z) = spot(fx, fz, a, 10.4);
        let last = i == 8;
        let m = if last { ASHLAR_WHITE } else { [FIELD_STONE, MOSS_ROCK, LICHEN_ROCK][i % 3] };
        k.put(x, 1, z, m);
        k.put(x, 2, z, m);
        if i % 3 != 1 || last {
            k.put(x, 3, z, st(m, shape::SLAB));
        }
    }
    for i in 0..8 {
        let a = 0.15 + i as f32 * 0.1;
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 9.3);
        if i % 2 == 0 {
            k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
        } else {
            let (x, z) = (x as i32, z as i32);
            lamp_post(k, x, 1, z);
        }
    }
    // an arch of flowers to come in by
    for (a, y) in [(-2, 1), (-2, 2), (-2, 3), (2, 1), (2, 2), (2, 3), (-1, 4), (0, 4), (1, 4), (0, 5), (-2, 4), (2, 4)] {
        for z in 1..=2 {
            k.put(cx + a, y, z, if (a + y + z) % 3 == 0 { LEAVES_BLOOM } else { FLOWER_BOX });
        }
    }
    // a cart for the fiddlers, tables for the rest
    let (sx, sz) = (cx + 6, cz + 5);
    k.floor((sx - 1, sz - 1, sx + 1, sz + 1), 1, |_, _| st(OAK, shape::SLAB));
    k.bench(ST_STAGE, sx, 1, sz + 1, N);
    k.put(sx, 1, sz + 1, st(ST_STAGE, N as u16));
    k.focus(sx, 1, sz, N);
    for (a, b) in [(-2, 2), (2, 2)] {
        k.post(sx + a, sz + b, 1, 4, st(OAK_LOG, shape::POST));
    }
    for x in sx - 2..=sx + 2 {
        for z in sz..=sz + 2 {
            k.put(x, 5, z, st([AWNING_RED, AWNING_OCHRE][(x & 1) as usize], if z == sz + 2 { shape::SLAB_TOP } else { shape::SLAB }));
        }
    }
    k.laid(p::LONG_TABLE, fx - 6.5, 1.0, fz + 5.0, 0.6, p::STOOL, &[N, S], &[p::CAKE, p::PIE, p::TANKARD]);
    k.laid(p::LONG_TABLE, fx - 7.6, 1.0, fz - 3.4, 3.4, p::STOOL, &[N, S], &[p::BREAD, p::FRUIT_BOWL, p::TANKARD]);
    k.place("park", (cx - 9, cz - 9, cx + 9, cz + 9), 1);
    k.meadow((0, 0, k.w - 1, k.d - 1), 1, 0.3, &[SHORT_GRASS, DAISY, CLOVER, POPPY, DAISY, BLUEBELL, SHORT_GRASS]);
    k.entry(cx, 0);
    k.far([cx - 1, 0, cz - 1], [cx + 2, 21, cz + 2], 0.2, RED_LACQUER, RED_LACQUER, false);
}

fn maze(k: &mut Work) {
    k.sheet(24, 4);
    let (w, d) = (k.w, k.d);
    let (cx, z0) = (w / 2, d - 32);
    const N0: i32 = 10; // cells each way, three blocks to a cell
    let x0 = cx - 15;
    k.floor((0, 0, w - 1, z0 - 1), 0, |x, z| if (x - cx).abs() < 2 { GRAVEL } else if (x * 3 + z * 7) % 13 == 0 { COARSE_DIRT } else { GRASS });
    k.floor((x0 - 1, z0 - 1, x0 + N0 * 3 + 1, d - 1), 0, |x, z| if (x * 5 + z * 11) % 17 == 0 { MOSS } else { GRAVEL });
    // hedges everywhere, and then a way worn through them
    k.fill((x0, 1, z0), (x0 + N0 * 3, 3, z0 + N0 * 3), HEDGE);
    let mut been = vec![false; (N0 * N0) as usize];
    let at = |a: i32, b: i32| (b * N0 + a) as usize;
    let room = |k: &mut Work, a: i32, b: i32| k.fill((x0 + a * 3 + 1, 1, z0 + b * 3 + 1), (x0 + a * 3 + 2, 3, z0 + b * 3 + 2), AIR);
    let open = |k: &mut Work, a: i32, b: i32, dir: usize| {
        let (x, z) = (x0 + a * 3 + 1, z0 + b * 3 + 1);
        let q = match dir { N => (x, z - 1, x + 1, z - 1), S => (x, z + 2, x + 1, z + 2), E => (x + 2, z, x + 2, z + 1), _ => (x - 1, z, x - 1, z + 1) };
        k.hollow(q, 1, 3);
    };
    // (the middle is kept out of it, and opened afterwards)
    for b in 3..7 {
        for a in 3..7 {
            been[at(a, b)] = true;
        }
    }
    let mut way = vec![(N0 / 2 - 1, 0)];
    been[at(N0 / 2 - 1, 0)] = true;
    room(k, N0 / 2 - 1, 0);
    let mut ends = vec![];
    let mut dead = false;
    while let Some((a, b)) = way.last().copied() {
        let next: Vec<usize> = (0..4).filter(|q| { let (x, z) = (a + DIR[*q].0, b + DIR[*q].1); x >= 0 && z >= 0 && x < N0 && z < N0 && !been[at(x, z)] }).collect();
        if next.is_empty() {
            if !dead {
                ends.push((a, b));
            }
            dead = true;
            way.pop();
            continue;
        }
        dead = false;
        let dir = next[k.r.below(next.len())];
        let (x, z) = (a + DIR[dir].0, b + DIR[dir].1);
        open(k, a, b, dir);
        room(k, x, z);
        been[at(x, z)] = true;
        way.push((x, z));
    }
    for _ in 0..7 {
        // a few ways round, so that one can also be lost in a circle
        let (a, b, dir) = (k.r.int(1, N0 - 2), k.r.int(1, N0 - 2), k.r.below(4));
        open(k, a, b, dir);
    }
    // the middle, where the hedge has been kept back from something
    let (mx, mz) = (x0 + 15, z0 + 15);
    k.fill((mx - 5, 1, mz - 5), (mx + 5, 3, mz + 5), AIR);
    k.fill((mx - 5, 0, mz - 5), (mx + 5, 0, mz + 5), PODZOL);
    for (a, b, c, e) in [(-6, -6, 6, -6), (-6, 6, 6, 6), (-6, -6, -6, 6), (6, -6, 6, 6)] {
        k.fill((mx + a, 1, mz + b), (mx + c, 4, mz + e), HEDGE);
    }
    for dir in 0..4usize {
        let (dx, dz) = DIR[dir];
        let (px, pz) = (DIR[(dir + 1) % 4].0, DIR[(dir + 1) % 4].1);
        if dir == N || k.r.chance(0.4) {
            for q in 0..2 {
                for far in 5..=7 {
                    k.fill((mx + dx * far + px * q, 1, mz + dz * far + pz * q), (mx + dx * far + px * q, 3, mz + dz * far + pz * q), AIR);
                }
            }
        }
    }
    k.ring(mx as f32, mz as f32, 2.6, 3.6, 0, MOSS_ROCK);
    k.disc(mx as f32, mz as f32, 1.6, 0, MOSS_ROCK);
    // it is only the old stump, the gardener says, and the way the branches have grown
    let foot = v(mx as f32 + 0.5, 1.0, mz as f32 + 0.5);
    for i in 0..7 {
        let a = i as f32 / 7.0 + 0.07;
        let ((x0, z0), (x1, z1)) = (out(foot.x, foot.z, a, 2.5), out(foot.x, foot.z, a + 0.12, 1.1));
        k.curve(&[(v(x0, 0.6, z0), 0.7), (v(x1, 4.0, z1), 0.6), (foot + v(0.0, 7.4, 0.2), 0.8)], if i % 3 == 0 { DARK_LOG } else { DEAD_LOG });
    }
    for y in 5..=8 {
        // (there is a chest in there, and it has too many ribs)
        k.disc(mx as f32, mz as f32, 0.9, y, BIO_SPINE);
    }
    for q in [-1.0f32, 1.0] {
        k.curve(&[(foot + v(q * 0.8, 8.2, 0.0), 0.8), (foot + v(q * 3.0, 6.8, -0.4), 0.6), (foot + v(q * 3.4, 3.4, -1.2), 0.5), (foot + v(q * 2.9, 1.0, -2.6), 0.4)], DEAD_LOG);
    }
    leaves(k, foot + v(0.0, 7.8, 0.6), v(2.7, 1.3, 1.9), LEAVES_CRIMSON);
    let skull = [
        "d...d.....d...d",
        "dd.dd.....dd.dd",
        ".ddd..d.d..ddd.",
        "..dddd...dddd..",
        "....ddd.ddd....",
        "......bbb......",
        "......ebe......",
        "......bbb......",
        ".......b.......",
    ];
    let mut b = vec![];
    for (row, line) in skull.iter().enumerate() {
        for (col, m) in line.chars().enumerate() {
            let at = [col as i16 - 7, 8 - row as i16, 0];
            let deep = [at[0], at[1], -1];
            match m {
                'd' => b.push((at, DEAD_LOG)),
                'b' => b.extend([(at, BIO_BONE), (deep, if row > 6 { BIO_BONE } else { st(BIO_BONE, shape::SLAB) })]),
                'e' => b.extend([(at, BIO_BONE), (deep, st(EMBER, shape::PANEL + S as u16))]),
                _ => {}
            }
        }
    }
    k.mover(foot + v(0.0, 8.8, -0.6), Motion::Swing { axis: 1, far: 1.1, every: 37.0, late: 0.2 }, b);
    k.prop(p::ROCKER, mx as f32 + 0.5, 1.0, mz as f32 - 3.4, 2.0);
    for (a, b) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
        k.put(mx + a, 1, mz + b, st(CANDLE, 0));
        k.put(mx + a, 1, mz + b + if b > 0 { -1 } else { 1 }, st(CANDLE, 0));
    }
    k.place("shrine", (mx - 5, mz - 5, mx + 5, mz + 5), 1);
    // somebody has sat down at every dead end, and left something
    for (i, (a, b)) in ends.into_iter().filter(|(a, b)| (a - 4).abs() > 2 && (b - 4).abs() > 2).take(7).enumerate() {
        let (x, z) = ((x0 + a * 3 + 2) as f32, (z0 + b * 3 + 2) as f32);
        if i % 3 == 2 {
            k.put(x as i32 - 1, 1, z as i32 - 1, st(DEAD_LOG, shape::POST));
            k.put(x as i32 - 1, 2, z as i32 - 1, LANTERN);
        } else {
            let turn = (0..4).find(|q| k.free(x as i32 - 1 + DIR[*q].0 * 2, 1, z as i32 - 1 + DIR[*q].1 * 2)).unwrap_or(0);
            k.prop(p::STOOL, x, 1.0, z, turn as f32);
        }
    }
    // the gate, clipped birds either side of it, the gardener's hut, and a stair to shout directions from
    let gx = x0 + (N0 / 2 - 1) * 3 + 1;
    k.hollow((gx, z0 - 1, gx + 1, z0), 1, 3);
    k.fill((gx - 2, 1, z0), (gx - 1, 6, z0 + 1), HEDGE);
    k.fill((gx + 2, 1, z0), (gx + 3, 6, z0 + 1), HEDGE);
    for x in gx - 1..=gx + 2 {
        k.put(x, 5, z0, LEAVES_BLOOM);
        k.put(x, 6, z0, HEDGE);
    }
    for (x, q) in [(gx - 2, 1), (gx + 3, -1)] {
        k.put(x, 7, z0, HEDGE);
        k.put(x, 8, z0, HEDGE);
        k.put(x + q, 8, z0, st(HEDGE, shape::SLAB));
        k.put(x - q, 7, z0, st(HEDGE, shape::STAIR + if q > 0 { E } else { W } as u16));
    }
    for z in 0..z0 {
        k.floor((gx, z, gx + 1, z), 0, |_, _| GRAVEL);
    }
    let hz = z0 - 7;
    k.s.roof = THATCH;
    k.block((2, hz, 8, hz + 5), 0, 1, Roof::Steep, Front::House, "one:garret", "");
    k.bench(ST_COMPOST, 10, 1, hz + 4, N);
    k.prop(p::BARROW, 10.5, 1.0, hz as f32 + 1.6, 0.6);
    let sx = w - 8;
    k.switchback((sx, hz + 4), N, 3, 0, 6, SPRUCE, MASHRAB);
    k.deck((sx - 1, hz + 4, sx + 3, hz + 6), 6, OAK, st(OAK, shape::FENCE));
    for x in sx..=sx + 1 {
        k.put(x, 7, hz + 4, AIR);
    }
    for (x, z) in [(sx - 1, hz + 4), (sx + 3, hz + 4), (sx - 1, hz + 6), (sx + 3, hz + 6)] {
        k.post(x, z, 1, 5, st(OAK_LOG, shape::POST));
        k.post(x, z, 7, 9, st(OAK_LOG, shape::POST));
    }
    gable(k, (sx - 2, hz + 3, sx + 4, hz + 7), 10.0, true, THATCH);
    k.prop(p::STOOL, sx as f32 + 2.5, 7.0, hz as f32 + 5.5, 0.0);
    for (x, z) in [(gx - 2, 2), (gx + 3, 2), (gx - 2, hz + 5), (gx + 3, hz + 5)] {
        lamp_post(k, x, 1, z);
    }
    k.meadow((0, 0, w - 1, z0 - 2), 1, 0.2, &BLOOMS);
    k.entry(gx, 0);
    k.far([x0, 0, z0], [x0 + 31, 4, d], 0.0, HEDGE, HEDGE, false);
}

fn tally_bell(k: &mut Work) {
    k.sheet(32, 4);
    let (w, cx) = (k.w, k.w / 2);
    let (z0, z1) = (3, 13);
    let rich = k.o.tier >= 3;
    let (wall, tile) = if rich { (ASHLAR, ROOF_SCALE) } else { (k.pick(&[FIELD_STONE, PLASTER_WHITE, SPRUCE]), ROOF_WOOD) };
    let mz = (z0 + z1) / 2;
    k.footing((cx - 5, z0, cx + 5, z1), 0, FIELD_STONE);
    k.floor((cx - 1, 0, cx + 1, z0), 0, |_, _| COBBLE);
    // the room they say it in
    k.floor((cx - 4, z0 + 1, cx + 4, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { COBBLE });
    k.walls((cx - 5, z0, cx + 5, z1), 1, 5, wall);
    k.hollow((cx - 4, z0 + 1, cx + 4, z1 - 1), 1, 5);
    for z in [z0 + 3, mz, z1 - 3] {
        for x in [cx - 5, cx + 5] {
            k.put(x, 2, z, GLASS_AMBER);
            k.put(x, 3, z, GLASS_AMBER);
        }
    }
    k.door(cx, 1, z0, N, DOOR_DARK);
    k.put(cx, 3, z0, st(DARK_LOG, 0));
    // four legs that lean together over it, and what they carry
    for (x, q) in [(cx - 4, -1), (cx + 4, 1)] {
        for (z, s) in [(mz - 4, -1), (mz + 4, 1)] {
            k.post(x, z, 7, 19, DARK_LOG);
            k.strut((x + q * 2, 0, z + s * 2), (x + q, 9, z + s), DARK_LOG);
            k.strut((x + q * 2, 0, z + s), (x + q, 7, z), DARK_LOG);
        }
    }
    for y in [12, 19] {
        for i in -4..=4 {
            for q in [-4, 4] {
                k.put(cx + i, y, mz + q, if y == 19 { DARK_LOG } else { st(DARK_LOG, shape::BEAM_X) });
                k.put(cx + q, y, mz + i, if y == 19 { DARK_LOG } else { st(DARK_LOG, shape::BEAM_Z) });
            }
        }
    }
    for q in [-1, 1] {
        for i in 0..3 {
            // braces in the corners, as in a barn
            for (x, z) in [(cx + q * (3 - i), mz - 4), (cx + q * (3 - i), mz + 4), (cx - 4, mz + q * (3 - i)), (cx + 4, mz + q * (3 - i))] {
                k.put(x, 16 + i, z, DARK_LOG);
            }
        }
    }
    k.drape((cx - 6, mz - 6, cx + 6, mz + 6), tile, |x, z| Some(19.5 + 11.0 * (1.0 - (x - cx).abs().max((z - mz).abs()) as f32 / 6.2).powf(1.5)));
    k.put(cx, 30, mz, st(DARK_LOG, shape::THIN));
    k.put(cx, 31, mz, st(GOLD, shape::THIN));
    // a floor on the roof of the room, for whoever wants to find somebody
    k.floor((cx - 5, z0, cx + 5, z1), 6, |x, z| if x == cx - 5 || x == cx + 5 || z == z0 || z == z1 { DARK_OAK } else { OAK });
    k.flight((cx + 4, 1, z1 - 1), N, 6, 1, OAK, wall);
    k.rail((cx - 5, z0, cx + 5, z1), 7, st(MASHRAB, shape::PANE));
    for z in z1 - 6..=z1 - 2 {
        k.put(cx + 3, 7, z, st(MASHRAB, shape::PLATE + E as u16));
    }
    // the boards: a notch for everybody, and nobody remembers cutting the last row
    for (q, dir) in [(-1, E), (1, W)] {
        for z in mz - 3..=mz + 3 {
            for y in 7..=10 {
                let x = cx + q * 5;
                let new = y == 7 && z > mz;
                k.put(x, y, z, if (z - mz).abs() == 3 { DARK_LOG } else if new { BIO_TAG } else { BATTEN_PALE });
                if (z - mz).abs() < 3 && !new && k.r.chance(0.7) {
                    let m = k.pick(&[BIRCH, GREY_WOOD, OAK]);
                    k.put(x - q, y, z, st(m, shape::PLATE + (dir as u16 + 2) % 4));
                }
            }
        }
        k.put(cx + q * 5, 11, mz, st(LANTERN, 0));
        // the oldest are on the front of it. Those have all been struck through
        for a in 3..=4 {
            for y in 2..=5 {
                k.put(cx + q * a, y, z0, BATTEN_PALE);
                let m = if y == 5 { DARK_OAK } else { k.pick(&[BIRCH, GREY_WOOD, OAK]) };
                k.put(cx + q * a, y, z0 - 1, st(m, if y == 5 { shape::SLAB } else { shape::PLATE + S as u16 }));
            }
        }
    }
    // the bell. There is no rope, and there never was one
    let metal = if rich { BRASS } else { COPPER };
    let mut b = vec![([0i16, 0i16, 0i16], st(DARK_LOG, shape::BEAM_X)), ([1, 0, 0], st(DARK_LOG, shape::BEAM_X)), ([-1, 0, 0], st(DARK_LOG, shape::BEAM_X)), ([0, -7, 0], STEEL_DARK)];
    for (y, r) in [(-1i16, 1.2f32), (-2, 1.6), (-3, 1.9), (-4, 2.0), (-5, 2.4), (-6, 3.0)] {
        for a in -3..=3i16 {
            for c in -3..=3i16 {
                let q = (a as f32).hypot(c as f32);
                if q <= r + 0.2 && (q > r - 1.0 || y == -1) {
                    b.push(([a, y, c], metal));
                }
            }
        }
    }
    for y in 2..=6i16 {
        b.push(([0, -y, 0], CHAIN));
    }
    k.mover(v(cx as f32 + 0.5, 18.5, mz as f32 + 0.5), Motion::Swing { axis: 2, far: 0.42, every: 6.4, late: 0.1 }, b);
    // (it leaves the foot of the stair alone)
    k.room("chapel", (cx - 4, z0 + 1, cx + 2, z1 - 1), 1, 6);
    k.place("library", (cx - 4, z0 + 1, cx + 4, z1 - 1), 7);
    k.prop(p::BENCH, cx as f32 - 2.5, 7.0, z1 as f32 - 0.5, 0.0);
    k.prop(p::BENCH, cx as f32 + 0.5, 7.0, z0 as f32 + 1.5, 2.0);
    for x in [cx - 2, cx + 2] {
        k.put(x, 3, z0 - 1, st(LANTERN, 1));
    }
    for (x, z) in [(0, 0), (2, 0), (3, 0), (w - 4, 0), (w - 2, 0), (0, 5), (w - 1, 6)] {
        k.prop(p::TOMBSTONE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    }
    k.meadow((0, 0, w - 1, z0 - 2), 1, 0.25, &GRASSES);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 5, 0, z0], [cx + 6, 6, z1 + 1], 0.0, wall, OAK, true);
    k.far([cx - 4, 6, mz - 4], [cx + 5, 29, mz + 5], 0.7, DARK_LOG, tile, false);
}

fn wicker(k: &mut Work) {
    k.sheet(34, 4);
    let (w, cx) = (k.w, k.w / 2);
    let z = 6;
    let (fx, fz) = (cx as f32 + 0.5, z as f32 + 0.5);
    k.floor((0, 0, w - 1, 13), 0, |x, z| if (x - cx).abs() < 2 { PATH } else if (x * 7 + z * 5) % 11 < 3 { COARSE_DIRT } else { GRASS });
    // the shop, behind it
    k.family(if k.o.tier >= 2 { 0 } else { 3 });
    k.house(vec![Wing::new(3, 14, w - 4, k.d - 3, 1, Roof::Steep)], vec![0, 6], Front::Open, "split:joinery/7,store/3", "");
    // him. He is hollow, and he is not finished: they have been at it for as long as anybody can remember
    let weave = |q: Vec3| if ((q.x + q.z).floor() as i32 + q.y.floor() as i32) % 5 == 0 { AIR } else if (q.y.floor() as i32) % 6 == 0 { ROPE_BALE } else { REED_MAT };
    for q in [-1.0f32, 1.0] {
        k.limb_of(v(fx + q * 4.4, 0.6, fz), v(fx + q * 2.6, 9.0, fz), 1.7, 2.0, weave);
        k.ball(v(fx + q * 4.5, 1.3, fz - 0.8), v(1.8, 1.1, 2.4), REED_MAT);
    }
    k.limb_of(v(fx, 11.6, fz), v(fx, 16.6, fz), 4.0, 4.4, weave);
    k.limb(v(fx, 11.6, fz), v(fx, 16.6, fz), 2.8, 3.2, AIR);
    k.limb_of(v(fx, 20.5, fz), v(fx, 21.0, fz), 1.4, 1.4, weave);
    k.ball(v(fx, 24.2, fz), v(2.7, 3.1, 2.6), REED_MAT);
    k.ball(v(fx, 24.2, fz), v(1.6, 2.0, 1.5), AIR);
    for x in [cx - 1, cx + 1] {
        k.fill((x, 25, z - 3), (x, 25, z - 1), AIR);
        k.put(x, 25, z - 1, LAMP_WARM);
        k.put(x, 26, z - 3, st(DARK_LOG, shape::SLAB));
    }
    for x in cx - 1..=cx + 1 {
        k.put(x, 23, z - 2, st(BARS, shape::PANE));
        k.put(x, 23, z - 1, AIR);
    }
    // straw for hair, and a crown of last year's flowers
    for i in 0..14 {
        let (x, c) = spot(cx as f32, z as f32, i as f32 / 14.0, 2.4);
        k.put(x, 27, c, if i % 3 == 0 { LEAVES_BLOOM } else { HAY });
        k.soft(x, 28, c, [DRY_GRASS, POPPY, DRY_GRASS, WHEAT][i % 4]);
    }
    k.disc(cx as f32, z as f32, 1.6, 27, HAY);
    // his arms, which move when there is wind and also when there is not
    for (q, late) in [(-1i16, 0.0f32), (1, 0.37)] {
        let mut b = vec![];
        let mut arm = |a: Vec3, c: Vec3, r: f32| {
            for x in -11..=11i16 {
                for y in -9..=6i16 {
                    for z in -2..=2i16 {
                        let p0 = v(x as f32, y as f32, z as f32);
                        let e = c - a;
                        let t = ((p0 - a).dot(e) / e.length_squared()).clamp(0.0, 1.0);
                        if (p0 - a - e * t).length() <= r && !b.iter().any(|(o, _)| *o == [x, y, z]) {
                            b.push(([x, y, z], if (x + y + z).rem_euclid(5) == 0 { ROPE_BALE } else { REED_MAT }));
                        }
                    }
                }
            }
        };
        let s = q as f32;
        arm(v(s * 0.6, 0.0, 0.0), v(s * 3.6, -4.0, -0.6), 1.45);
        arm(v(s * 3.6, -4.0, -0.6), v(s * 5.2, 0.4, -1.2), 1.2);
        for (x, y) in [(5, 2), (6, 2), (4, 2), (5, 3)] {
            b.push(([q * x, y, -1], st(REED_MAT, shape::POST)));
        }
        k.mover(v(fx + s * 4.6, 18.4, fz), Motion::Swing { axis: 0, far: 0.16, every: 9.0 + s, late }, b);
    }
    // a floor in his chest, straw on it, and a gate that shuts from the outside
    k.disc(cx as f32, z as f32, 3.3, 10, SPRUCE);
    k.disc(cx as f32, z as f32, 3.0, 11, st(HAY, shape::CARPET));
    for y in 12..=15 {
        for x in cx - 1..=cx + 1 {
            k.put(x, y, z - 4, st(BARS, shape::PANE));
            k.put(x, y, z - 5, AIR);
        }
    }
    k.prop(p::BENCH, fx, 11.0, fz - 2.2, 2.0);
    k.prop(p::BENCH, fx - 2.4, 11.0, fz + 0.4, 1.0);
    k.place("cell", (cx - 2, z - 2, cx + 2, z + 2), 11);
    k.hang(cx, 19, z, 2, st(LANTERN, 1));
    // the scaffold they work from, two flights and a landing
    let sz = z + 4;
    k.switchback((cx + 4, sz), E, 5, 0, 10, SPRUCE, MASHRAB);
    k.floor((cx - 1, sz, cx + 3, sz + 1), 10, |_, _| SPRUCE);
    k.rail((cx - 1, sz + 1, cx + 3, sz + 1), 11, st(MASHRAB, shape::PANE));
    k.put(cx - 1, 11, sz, st(MASHRAB, shape::PANE));
    for (x, c) in [(cx + 3, sz + 1), (cx + 10, sz), (cx + 10, sz + 1), (cx + 4, sz + 1)] {
        let top = (1..14).find(|y| !k.free(x, *y, c)).unwrap_or(1);
        k.post(x, c, 1, top - 1, st(SPRUCE_LOG, shape::POST));
    }
    for y in 11..=13 {
        for c in z + 2..=sz {
            k.put(cx, y, c, AIR);
        }
    }
    k.put(cx, 10, z + 3, SPRUCE);
    k.door(cx, 11, z + 4, S, DOOR_BARS);
    // what he is made of, and what else they make of it
    for (x, z, t) in [(2.0, 9.0, p::LOG_PILE), (2.4, 11.4, p::BASKET), (3.6, 11.8, p::BASKET), (3.0, 12.4, p::BASKET), (w as f32 - 3.0, 12.6, p::BASKET), (1.4, 4.0, p::HAY_PILE)] {
        k.prop(t, x, 1.0, z, x);
    }
    k.post(2, 2, 1, 3, st(REED_MAT, shape::POST));
    lamp_post(k, cx - 3, 1, 1);
    lamp_post(k, cx + 3, 1, 1);
    k.entry(cx, 0);
    k.far([cx - 4, 0, z - 4], [cx + 5, 20, z + 5], 0.0, REED_MAT, REED_MAT, false);
    k.far([cx - 2, 20, z - 2], [cx + 3, 28, z + 3], 0.2, REED_MAT, HAY, false);
    k.far([3, 0, 14], [w - 3, 13, k.d - 2], 0.4, k.s.wall, k.s.roof, true);
}

fn five_sails(k: &mut Work) {
    k.sheet(38, 4);
    let (cx, cz) = (k.w / 2, k.d / 2 + 1);
    let (fx, fz) = (cx as f32, cz as f32);
    let coat = if k.o.tier >= 3 { k.pick(&[SIDING_WHITE, SIDING_RED]) } else { k.pick(&[SIDING_WHITE, BATTEN_TAR, BATTEN_PALE]) };
    let foot = k.pick(&[FIELD_STONE, RED_BRICK, COBBLE]);
    let fat = |y: i32| 7.2 - y as f32 * 0.13;
    k.disc(fx, fz, 9.6, 0, PATH);
    for y in 0..=20 {
        k.disc(fx, fz, fat(y), y, if y <= 6 { foot } else { coat });
        if y > 0 && y < 20 {
            k.disc(fx, fz, fat(y) - 1.0, y, AIR);
        }
    }
    let floors = [0, 7, 14, 19];
    for (i, y) in floors.into_iter().enumerate() {
        k.disc(fx, fz, fat(y) - if i == 0 { 1.0 } else { 0.4 }, y, if i == 0 { COBBLE } else { OAK });
    }
    k.ring(fx, fz, fat(13), fat(13) + 0.5, 13, st(DARK_OAK, shape::SLAB_TOP));
    // a gallery to reach the sails from
    k.ring(fx, fz, 5.9, 8.9, 7, OAK);
    for i in 0..64 {
        let (x, z) = spot(fx, fz, i as f32 / 64.0, 8.9);
        k.soft(x, 8, z, st(OAK, shape::FENCE));
    }
    for i in 0..10 {
        let a = (i as f32 + 0.5) / 10.0;
        let ((x0, z0), (x1, z1)) = (spot(fx, fz, a, 6.9), spot(fx, fz, a, 8.4));
        k.strut((x0, 4, z0), (x1, 6, z1), DARK_LOG);
    }
    for y in [3, 10, 16] {
        k.about(fx, fz, fat(y) - 0.4, 6, if y == 10 { 0.083 } else { 0.0 }, |c, x, z, _| { c.put(x, y, z, WINDOW); if y == 10 { c.put(x, y + 1, z, WINDOW) } });
    }
    k.door(cx, 1, cz - 7, N, DOOR_RED);
    k.gap((cx, 1, cz - 6), N, 1, 2);
    k.put(cx, 3, cz - 7, DARK_LOG);
    for q in [E, W] {
        // out onto the gallery
        let x = cx + DIR[q].0 * 6;
        k.gap((x, 8, cz), q, 1, 2);
        k.door(x, 8, cz, q, DOOR_PLANK);
        k.gap((x + DIR[q].0, 8, cz), q, 1, 2);
    }
    // up through it, against the wall
    k.snail((fx, fz), (3.8, 5.1), (0, 7), 0.12, 11.0, OAK, MASHRAB);
    k.snail((fx, fz), (2.9, 4.0), (7, 14), 0.3, 8.6, OAK, MASHRAB);
    k.ladder(cx + 2, cz + 1, 15, 20, S);
    k.put(cx + 2, 19, cz + 2, OAK);
    // the cap, like a boat upside down
    let cap = if coat == SIDING_WHITE { ROOF_SCALE_RED } else { ROOF_WOOD };
    for z in cz - 7..=cz + 6 {
        for x in cx - 5..=cx + 5 {
            for y in 20..=26 {
                let q = v((x as f32 - fx) / 5.2, (y as f32 - 19.6) / 6.8, (z as f32 - fz + 0.5) / 6.4);
                let l = q.length();
                if l <= 1.0 {
                    k.put(x, y, z, if l > 0.74 || y == 20 && l > 0.7 { cap } else { AIR });
                }
            }
        }
    }
    k.put(cx, 26, cz, st(GOLD, shape::THIN));
    // five arms, because the fifth was always there and nobody likes to take it off
    let hub = v(fx + 0.5, 23.0, fz - 7.6);
    for z in cz - 8..=cz - 6 {
        k.put(cx, 22, z, DARK_LOG);
    }
    let turn = Motion::Wind { axis: 5, rate: 0.07 };
    k.arms(hub, 2, 5, (2.6, 10.6), 2.0, turn, OAK, SAILCLOTH);
    k.mover(hub - Vec3::Z * 0.8, turn, vec![([0, 0, 0], STEEL_DARK), ([1, 0, 0], st(STEEL_DARK, shape::SLAB)), ([-1, 0, 0], st(STEEL_DARK, shape::SLAB))]);
    // a little one behind, that turns the rest of it to the wind
    k.arms(v(fx + 0.5, 24.5, fz + 7.9), 0, 6, (0.8, 2.6), 0.8, Motion::Wind { axis: 0, rate: 0.4 }, OAK, SIDING_RED);
    k.put(cx, 24, cz + 6, st(DARK_LOG, shape::BEAM_Z));
    k.put(cx, 24, cz + 7, st(DARK_LOG, shape::BEAM_Z));
    // what the wind does indoors
    k.gear(v(fx + 0.5, 22.4, fz - 2.4), 2, 2, 0.07, OAK, STEEL_DARK);
    let post: Vec<([i16; 3], State)> = (0..12i16).map(|y| ([0, y, 0], st(OAK_LOG, shape::POST))).collect();
    k.mover(v(fx + 0.5, 8.5, fz + 0.5), Motion::Wind { axis: 1, rate: 0.12 }, post);
    k.gear(v(fx + 0.5, 12.5, fz + 0.5), 2, 1, 0.12, OAK, STEEL_DARK);
    k.bench(ST_MILL, cx - 2, 8, cz - 1, N);
    k.bench(ST_MILL, cx + 1, 8, cz - 3, W);
    for (x, z) in [(cx - 2, cz - 1), (cx + 1, cz - 3)] {
        k.post(x, z, 10, 13, st(SAILCLOTH, shape::THIN));
    }
    k.bench(ST_COUNTER, cx - 2, 1, cz - 2, E);
    for (i, a) in [0.55, 0.62, 0.69, 0.76].into_iter().enumerate() {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 1.6);
        k.prop(p::SACK, x, 1.0, z, i as f32);
        let (x, z) = out(fx + 0.5, fz + 0.5, a + 0.3, 2.4);
        k.prop(p::SACK, x, 15.0, z, i as f32);
    }
    for y in [6, 13, 18] {
        k.put(cx - 1, y, cz + 1, st(LANTERN, 1));
    }
    k.place("millroom", (cx - 4, cz - 4, cx + 4, cz + 4), 8);
    k.place("store", (cx - 4, cz - 4, cx + 4, cz + 4), 1);
    k.place("granary", (cx - 3, cz - 3, cx + 3, cz + 3), 15);
    k.prop(p::CART, fx - 5.4, 1.0, fz - 6.6, 0.7);
    k.prop(p::SACK, fx - 4.2, 1.0, fz - 7.8, 0.4);
    k.put(cx - 1, 3, cz - 8, st(LANTERN, 1));
    k.meadow((0, 0, k.w - 1, k.d - 1), 1, 0.2, &[WHEAT, DAISY, POPPY, TALL_GRASS, CORNFLOWER]);
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([cx - 5, 0, cz - 5], [cx + 6, 20, cz + 6], 0.35, coat, cap, true);
    k.far([cx - 4, 20, cz - 5], [cx + 5, 26, cz + 6], 0.5, cap, cap, false);
}

fn bridge_inn(k: &mut Work) {
    k.sheet(36, 5);
    let (w, d) = (k.w, k.d);
    let deck = 4;
    let (x0, x1, z0, z1) = (5, w - 6, 9, d - 4);
    let (bank, far) = (6, w - 5);
    // the stream comes out from under it and lies in front of it for a while before it goes on
    for z in 1..d {
        for x in 0..w {
            let edge = ((x * 7 + z * 3) % 5 == 0) as i32;
            let wet = (x - bank).min(far - x).min(z - 1 + edge);
            if wet > 0 {
                k.fill((x, -4, z), (x, -3, z), GRAVEL);
                k.fill((x, -2, z), (x, -1, z), WATER);
                k.fill((x, 0, z), (x, 3, z), AIR);
                if z < 5 && k.r.chance(0.10) {
                    k.put(x, 0, z, LILY);
                }
            } else {
                k.fill((x, -4, z), (x, -1, z), COBBLE);
                k.put(x, 0, z, if x < 5 && z < 5 { COBBLE } else { GRASS });
                if wet == 0 && x > 5 {
                    let g = k.pick(&[REED, TALL_GRASS, IRIS, FERN]);
                    k.put(x, 1, z, g);
                }
            }
        }
    }
    // (the willow first, or it grows into the tavern)
    k.tree(Tree::Willow, 2, 1, d - 3);
    let stone = k.pick(&[FIELD_STONE, ASHLAR_GREY, COBBLE]);
    k.family(if k.o.tier >= 3 { 5 } else { 0 });
    k.s.base = stone;
    // it stands with its feet in the water, and leans out over them
    let ys = vec![deck, deck + 5, deck + 9];
    k.house_with(vec![Wing::new(x0, z0, x1, z1 - 1, 1, Roof::None), Wing { from: 1, ..Wing::new(x0 - 1, z0 - 1, x1 + 1, z1, 2, Roof::Gable) }], ys, Front::House, "split:tavern/8,scullery/4", "hall:hall;guestroom", |s| (s.back_door, s.board) = (false, true));
    let span = (x1 - x0 + 1) / 3;
    for i in 0..3 {
        // three arches, and a pier like the bow of a boat between each two
        let a = x0 + 1 + i * span;
        for x in a..a + span - 1 {
            let t = (x - a).min(a + span - 2 - x);
            if x <= bank || x >= far {
                continue;
            }
            for z in z0 - 1..=z1 {
                k.fill((x, 0, z), (x, [1, 2, 3][t.min(2) as usize], z), AIR);
                k.fill((x, -2, z), (x, -1, z), WATER);
            }
        }
        let px = a + span - 1;
        if i < 2 {
            for (z, dir) in [(z0 - 1, S), (z1, N)] {
                k.fill((px, -4, z), (px, 1, z), stone);
                k.put(px, 2, z, st(stone, shape::STAIR + dir as u16));
            }
        }
    }
    // a terrace over the water, and steps up to it from the street
    k.floor((1, 5, w - 2, z0 - 1), deck, |x, z| if x == 1 || z == 5 || x == w - 2 { DARK_OAK } else { OAK });
    k.fill((1, 0, 5), (4, deck - 1, z0 - 1), stone);
    for x in (6..w - 1).step_by(5) {
        k.post(x, 5, -3, deck - 1, OAK_LOG);
    }
    k.flight((4, 1, 1), S, 4, 4, stone, stone);
    for x in 5..w - 1 {
        k.put(x, deck + 1, 5, st(OAK, shape::FENCE));
    }
    for z in 5..z0 {
        k.put(1, deck + 1, z, st(OAK, shape::FENCE));
        k.put(w - 2, deck + 1, z, st(OAK, shape::FENCE));
    }
    k.hollow((1, 5, 4, 5), deck + 1, deck + 3);
    let door = k.c.marks.iter().find(|m| m.kind == MarkKind::Entry).map_or(w / 2, |m| m.at.0);
    for x in [x0 + 2, x0 + 7, x1 - 2] {
        if (x - door).abs() > 2 {
            k.laid(p::TABLE, x as f32 + 0.5, deck as f32 + 1.0, 6.6, 0.0, p::CHAIR, &[E, W], &[p::TANKARD, p::MEAL]);
        }
    }
    for x in [1, 5, w - 2] {
        k.put(x, deck + 2, 5, LANTERN);
    }
    for x in [0, 5] {
        k.put(x, 1, 1, st(stone, shape::WALL));
        k.put(x, 2, 1, LANTERN);
    }
    // the wheel goes round whether there is anything to grind or not
    k.paddles(v(w as f32 - 6.5, 1.4, 2.9), 2, 3, 3, -0.05, OAK_LOG, OAK);
    k.post(w - 7, 5, -3, deck - 1, OAK_LOG);
    // a grating in the scullery floor, over the deepest part. They say it is for the washing-up
    for r in 0..k.c.rooms.len() {
        let q = k.c.rooms[r].clone();
        if q.kind == "scullery" {
            let (x, z) = ((q.x0 + q.x1) / 2, (q.z0 + q.z1) / 2);
            k.put(x.clamp(bank + 2, far - 2), deck, z, GRATE);
        }
    }
    k.prop(p::BOAT, 9.6, -0.3, 3.2, 1.0);
    k.meadow((0, 0, w - 1, d - 1), 1, 0.16, &GRASSES);
    k.entry(2, 0);
    k.storeys = 2;
}

fn face_house(k: &mut Work) {
    k.sheet(34, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (x0, x1, z0, z1) = (cx - 6, cx + 6, 7, d - 3);
    k.family(2);
    let skin = k.pick(&[SPRUCE, OAK, BATTEN_DARK]);
    (k.s.wall, k.s.upper, k.s.gable, k.s.roof) = (skin, skin, skin, if k.o.tier >= 2 { ROOF_WOOD } else { THATCH });
    k.floor((0, 0, w - 1, z0 - 1), 0, |x, z| if (x - cx).abs() < 2 { PATH } else if (x + z * 3) % 7 == 0 { COARSE_DIRT } else { GRASS });
    k.house(vec![Wing::new(x0, z0, x1, z1, 2, Roof::Steep)], vec![0, 5, 11], Front::Blank, "split:toys/6,joinery/5", "split:bedroom/5,study/4");
    // the front of it is a face. It was a joke, once
    let z = z0 - 1;
    k.fill((x0, 1, z - 2), (x1, 13, z), AIR);
    k.fill((x0 + 1, 1, z0), (x1 - 1, 12, z0), skin);
    for x in cx - 2..=cx + 2 {
        // lips, and what is between them
        k.put(x, 4, z0, if (x - cx).abs() == 2 { RED_LACQUER } else { BLACK_BRICK });
        k.put(x, 5, z, st(RED_LACQUER, shape::SLAB));
        k.put(x, 4, z, st(if (x - cx).abs() == 2 { RED_LACQUER } else { SNOW }, if (x - cx).abs() == 2 { shape::PANEL + S as u16 } else { shape::STAIR_TOP + S as u16 }));
        if (x - cx).abs() == 2 {
            k.fill((x, 1, z), (x, 3, z), st(RED_LACQUER, shape::PANEL + S as u16));
        }
    }
    k.fill((cx - 1, 1, z0), (cx + 1, 3, z0), AIR);
    k.fill((cx - 1, 6, z), (cx + 1, 6, z), DARK_OAK);
    k.fill((cx, 6, z - 1), (cx, 7, z), DARK_OAK);
    k.put(cx, 8, z, DARK_OAK);
    k.put(cx, 9, z, st(DARK_OAK, shape::STAIR + S as u16));
    for q in [-1i32, 1] {
        // an eye, lit from behind, with a lid, and a brow over it that says what it thinks
        for a in 3..=5 {
            for y in 7..=9 {
                let white = !(a == 4 && y == 8);
                k.put(cx + q * a, y, z0, if white { SNOW } else { GLASS_AMBER });
            }
            k.put(cx + q * a, 9, z, st(skin, shape::SLAB_TOP));
        }
        for (a, y) in [(2, 9), (3, 10), (4, 10), (5, 11), (6, 11)] {
            k.put(cx + q * a, y, z, DARK_LOG);
        }
        // ears
        for y in 6..=9 {
            k.put(cx + q * 7, y, z0 + 2, skin);
            k.put(cx + q * 8, y, z0 + 2, st(skin, if y == 6 || y == 9 { shape::SLAB } else { shape::CUBE }));
        }
        // and a beard, which is only ivy
        for a in 3..=6 {
            for y in 1..=5 - (a - 3) / 2 {
                if k.r.chance(0.8) {
                    k.put(cx + q * a, y, z, st(VINE, S as u16));
                }
            }
        }
        k.put(cx + q * 3, 5, z, st(LANTERN, 1));
    }
    // a post for every family in the place, and one that has been covered up
    let bands = [RED_LACQUER, SIDING_BLUE, SIDING_YELLOW, SIDING_GREEN, SAILCLOTH, BATTEN_TAR];
    for (i, (x, z)) in [(x0 - 2, 5), (x1 + 2, 5), (x0 - 1, 2), (x1 + 2, 1), (x0 + 2, 1), (x1 - 1, 2)].into_iter().enumerate() {
        let n = if i == 3 { 3 } else if i > 3 { 2 } else { k.r.int(3, 5) };
        for j in 0..n {
            let y = 1 + j * 2;
            let m = if i == 3 { SAILCLOTH } else { k.pick(&bands) };
            let log = if j % 2 == 0 { OAK_LOG } else { DARK_LOG };
            k.put(x, y, z, if i == 3 { SAILCLOTH } else { log });
            k.put(x, y + 1, z, m);
            if i != 3 {
                // brow, eyes, beak, whatever the family has
                let brow = [st(m, shape::STAIR_TOP + S as u16), st(DARK_OAK, shape::SLAB_TOP), st(SIDING_YELLOW, shape::SLAB)];
                let brow = k.pick(&brow);
                k.put(x, y + 1, z - 1, brow);
                if j == n - 1 {
                    for q in [-1, 1] {
                        k.put(x + q, y + 1, z, st(m, shape::BEAM_X));
                    }
                    k.put(x, y + 2, z, st(log, shape::SLAB));
                }
            }
        }
        if i == 3 {
            for y in [2, 4] {
                k.put(x, y, z - 1, st(ROPE_BALE, shape::PLATE + S as u16));
            }
        }
    }
    // the ones he has finished look out of the back wall. Nobody has ordered the last
    for x in (x0 + 2..x1 - 1).step_by(2) {
        k.put(x, 3, z1, MEDALLION);
    }
    k.prop(p::LOG_PILE, x0 as f32 - 1.0, 1.0, z0 as f32 + 5.0, 1.0);
    k.entry(cx, 0);
    k.sign(cx, 12, z, N);
}

fn smoke_loft(k: &mut Work) {
    k.sheet(34, 4);
    let (x0, x1, z0, z1) = (2, 9, 4, 11);
    let cz = (z0 + z1) / 2;
    let cx = (x0 + x1) / 2;
    let mid = x0 as f32 + 4.0;
    let (tar, slat) = (k.pick(&[BATTEN_TAR, TARRED, BATTEN_DARK]), DARK_OAK);
    k.floor((0, 0, k.w - 1, k.d - 1), 0, |x, z| if (x * 3 + z * 5) % 7 < 3 { COBBLE } else { PATH });
    // two lofts on each other's shoulders, slatted all the way up so that they can breathe
    for (f, y) in [0, 6].into_iter().enumerate() {
        k.floor((x0, z0, x1, z1), y, |_, _| if f == 0 { COBBLE } else { FIN_WOOD });
        for h in 1..=5 {
            // a louvre is a board let down in front of a gap
            k.walls((x0, z0, x1, z1), y + h, y + h, if f == 0 && h < 3 { FIELD_STONE } else if h % 2 == 0 && f > 0 { st(slat, shape::SLAB_TOP) } else { tar });
            for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
                k.put(x, y + h, z, DARK_LOG);
            }
        }
        k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1, y + 5);
        k.drape((x0 - 1, z0 - 1, x1 + 1, z1 + 1), ROOF_WOOD, |x, z| (x < x0 || x > x1 || z < z0 || z > z1).then_some(y as f32 + 6.0));
    }
    k.floor((x0, z0, x1, z1), 12, |_, _| FIN_WOOD);
    // and on top of them the boar, who was here first. How high the middle of him is, and how thick, from the nose back
    let along = [(0.0f32, 15.2f32, 2.4f32), (3.0, 15.6, 2.8), (5.5, 16.8, 4.2), (8.0, 17.4, 4.9), (12.0, 17.0, 4.5)];
    let line = |z: f32| {
        let i = (1..along.len()).find(|i| z <= along[*i].0).unwrap_or(along.len() - 1);
        let ((a, y0, r0), (b, y1, r1)) = (along[i - 1], along[i]);
        let t = ((z - a) / (b - a)).clamp(0.0, 1.0);
        (y0 + (y1 - y0) * t, r0 + (r1 - r0) * t)
    };
    // (he is round in the snout, and goes straight down at the neck to sit on the wall)
    let within = |p: Vec3, by: f32| {
        let (y, r) = line(p.z);
        let dy = if p.z < 4.0 { p.y - y } else { (p.y - y).max(0.0) };
        p.y > 12.0 && (p.x - mid).hypot(dy) <= r - by
    };
    let (lo, hi) = (v(0.0, 12.0, 0.0), v(13.0, 24.0, z1 as f32 + 0.5));
    k.carve(lo, hi, |p| within(p, 0.0), |p| if p.z > 6.0 && (p.y as i32) % 3 == 0 { slat } else { tar });
    k.carve(lo, hi, |p| p.y > 13.0 && p.z > z0 as f32 + 1.0 && p.z < z1 as f32 && within(p, 1.1), |_| AIR);
    for q in [-1.0f32, 1.0] {
        let at = |x: f32, y: f32, z: f32| v(mid + q * x, y, z);
        k.limb(at(3.1, 20.4, 8.4), at(5.0, 24.6, 9.2), 1.35, 0.4, tar);
        k.limb(at(3.3, 20.8, 7.6), at(4.6, 23.2, 8.2), 0.8, 0.3, CHERRY);
        k.curve(&[(at(2.0, 12.0, 2.6), 0.7), (at(3.7, 12.5, 1.9), 0.65), (at(4.7, 14.2, 1.4), 0.55), (at(4.6, 16.4, 1.2), 0.5), (at(3.9, 18.0, 1.2), 0.4)], BONE_BRICK);
        let (x, z) = (at(2.5, 0.0, 0.0).x.floor() as i32, 3);
        k.put(x, 18, z, EMBER);
        k.put(x, 19, z, slat);
        k.put(x + q as i32, 18, z, slat);
        k.put(x + q as i32, 19, z + 1, slat);
    }
    // bristles
    for z in 3..=z1 {
        let (y, r) = line(z as f32 + 0.5);
        let y = (y + r) as i32;
        for x in cx..=cx + 1 {
            k.fill((x, y, z), (x, y + 1 + (z % 2), z), THATCH);
        }
    }
    // the mouth is open a little, and it is red in there
    k.limb(v(mid, 11.0, 5.0), v(mid, 10.7, 1.6), 1.8, 1.4, tar);
    k.fill((cx - 1, 12, 1), (cx + 2, 12, 3), EMBER);
    for z in 1..=3 {
        for x in [cx - 1, cx + 2] {
            k.put(x, 12, z, st(BONE_BRICK, if z % 2 == 1 { shape::POST } else { shape::THIN }));
        }
    }
    for x in cx - 1..=cx + 2 {
        k.put(x, 12, 0, st(BONE_BRICK, if x < cx || x > cx + 1 { shape::POST } else { shape::THIN }));
    }
    // the smoke comes up through his neck and leaves by the nose
    k.carve(v(0.0, 12.0, 0.0), v(12.0, 19.0, 0.6), |p| p.z < 1.0 && (p.x - mid).hypot((p.y - 15.4) * 1.05) <= 2.55, |_| CHERRY);
    for x in [cx - 1, cx + 2] {
        k.put(x, 15, 0, EMBER);
        k.put(x, 16, 0, st(CHERRY, shape::SLAB_TOP));
        k.smoke(x, 15, 0);
    }
    for f in [6, 12] {
        // on its way it passes through the middle of every floor, and so does the rack
        k.fill((cx - 1, f, cz - 1), (cx + 1, f, cz + 1), AIR);
        for x in cx - 1..=cx + 1 {
            k.put(x, f + 1, cz - 2, st(BARS, shape::PLATE + S as u16));
            k.put(x, f + 1, cz + 2, st(BARS, shape::PLATE + N as u16));
        }
        for z in cz - 1..=cz + 1 {
            k.put(cx - 2, f + 1, z, st(BARS, shape::PLATE + E as u16));
            k.put(cx + 2, f + 1, z, st(BARS, shape::PLATE + W as u16));
        }
    }
    k.fill((cx - 1, 0, cz - 1), (cx + 1, 0, cz + 1), EMBER);
    k.ring(cx as f32, cz as f32, 0.9, 1.7, 1, st(COBBLE, shape::SLAB));
    // the doors, the stair up the outside, and the way round to the back of his head
    k.door(cx, 1, z0, N, DOOR_PLANK);
    k.put(cx + 1, 3, z0 - 1, st(LANTERN, 1));
    k.switchback((x1 + 1, z1 + 1), N, 6, 0, 12, SPRUCE, MASHRAB);
    k.floor((cx - 1, z1 + 1, x1 + 2, z1 + 2), 12, |_, _| SPRUCE);
    k.hollow((cx - 1, z1 + 1, x1 + 2, z1 + 2), 13, 15);
    k.verge((cx - 1, z1 + 1, x1 + 2, z1 + 2), 13, MASHRAB);
    for x in [cx - 1, x1 + 2] {
        k.post(x, z1 + 2, 1, 11, st(DARK_LOG, shape::POST));
    }
    k.put(x1 + 1, 7, z0 + 1, st(MASHRAB, shape::PLATE + N as u16));
    k.gap((x1, 7, z0 + 1), E, 1, 2);
    k.door(x1, 7, z0 + 1, E, DOOR_PLANK);
    k.door(cx + 1, 13, z1, S, DOOR_PLANK);
    k.put(cx + 3, 15, z1 + 1, st(LANTERN, 1));
    // hams on every beam, and one long thing in a cloth that has been there since the hard winter
    for (f, y) in [(1, 6), (2, 12)] {
        let q = f - 1;
        for (i, (x, z)) in [(x0 + 1 + q, z0 + 1 + q), (x1 - 1 - q, z0 + 1 + q), (x0 + 1 + q, z1 - 1 - q), (x0 + 1 + q, cz), (cx, z0 + 1 + q), (cx, z1 - 1 - q)].into_iter().enumerate() {
            k.put(x, y + 5, z, st(DARK_LOG, shape::BEAM_X));
            if f == 2 && i == 3 {
                k.fill((x, y + 3, z), (x, y + 4, z), st(SAILCLOTH, shape::THIN));
            } else {
                k.prop(p::HAM, x as f32 + 0.5, y as f32 + 4.5, z as f32 + 0.5, i as f32);
            }
        }
    }
    // more of them out on poles, where the street can see what there is
    for (x, y) in [(x0, 5), (x0 + 2, 5), (x1, 5), (x0 - 1, 11), (x1 + 1, 11)] {
        k.fill((x, y, 1), (x, y, z0 - 1), st(DARK_LOG, shape::BEAM_Z));
        for z in [1.5, 2.7] {
            k.prop(p::HAM, x as f32 + 0.5, y as f32 - 0.5, z, 1.0);
        }
    }
    let rack = (-1..=1i16).flat_map(|a| [([a, 0, 0], st(DARK_LOG, shape::BEAM_X)), ([a, 1, 0], if a == 0 { CHAIN } else { AIR })]).collect();
    let at = v(cx as f32 + 0.5, 4.6, cz as f32 + 0.5);
    k.carry(at, Motion::Slide { axis: 1, far: 11.5, every: 64.0, rest: 0.2, late: 0.3 }, rack, &[(p::HAM, [-0.8, -0.5, 0.0], 0.0), (p::HAM, [0.0, -0.5, 0.0], 1.0), (p::HAM, [0.8, -0.5, 0.0], 0.5)]);
    k.bench(ST_BUTCHER, x0 + 1, 1, z1 - 1, N);
    k.prop(p::BARREL, x1 as f32 - 0.5, 1.0, z1 as f32 - 0.5, 0.0);
    k.prop(p::BUCKET, x0 as f32 + 1.5, 1.0, z0 as f32 + 1.5, 0.0);
    k.prop(p::LOG_PILE, 1.0, 1.0, z1 as f32 + 2.0, 0.0);
    k.prop(p::LOG_PILE, x0 as f32 + 0.2, 1.0, 1.6, 1.0);
    // somebody has to sit up with it
    for (x, y, z) in [(x1 - 1, 7, z1 - 1), (x1 - 1, 13, z1 - 2)] {
        k.prop(p::STOOL, x as f32 + 0.5, y as f32, z as f32 + 0.5, 1.0);
        k.put(x - 1, y + 4, z, st(DARK_LOG, shape::BEAM_X));
        k.put(x - 1, y + 3, z, st(LANTERN, 1));
    }
    for y in [1, 7, 13] {
        k.place("smokehouse", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y);
    }
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([x0, 0, z0], [x1 + 1, 12, z1 + 1], 0.0, tar, tar, false);
    k.far([x0 - 1, 12, 2], [x1 + 2, 22, z1 + 1], 0.3, tar, tar, false);
}

/// Planks from one place to another, climbing half a block at a time: three across, with a rope down either side.
fn gangway(k: &mut Work, a: Vec3, b: Vec3, m: Id, rope: Id) {
    let e = (b - a).with_y(0.0);
    let long = e.length().max(1.0);
    let (lo, hi) = (a.min(b).floor().as_ivec3() - 3, a.max(b).ceil().as_ivec3() + 3);
    for z in lo.z..=hi.z {
        for x in lo.x..=hi.x {
            let q = (v(x as f32 + 0.5, 0.0, z as f32 + 0.5) - a).with_y(0.0);
            let (along, off) = (q.dot(e) / long, (q - e * (q.dot(e) / (long * long))).length());
            if !(-0.6..=long + 0.6).contains(&along) || off > 2.6 {
                continue;
            }
            let t = ((a.y + (b.y - a.y) * (along / long).clamp(0.0, 1.0)) * 2.0).round() as i32;
            let y = t.div_euclid(2);
            if off > 1.7 {
                if off < 2.5 && along > 0.5 && along < long - 0.5 && k.free(x, y, z) {
                    k.put(x, y, z, st(rope, shape::PANE));
                }
                continue;
            }
            if t & 1 == 1 {
                k.put(x, y - 1, z, st(m, shape::SLAB_TOP));
                k.put(x, y, z, st(m, shape::SLAB));
            } else {
                k.put(x, y - 1, z, m);
            }
            for h in 0..3 {
                k.put(x, (t + 1).div_euclid(2) + h, z, AIR);
            }
        }
    }
}

fn mother_oak(k: &mut Work) {
    // nobody planted it. It was the first thing any of them can remember, and they moved in
    k.sheet(104, 8);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let mid = v(fx + 0.5, 0.0, fz + 0.5);
    let phase = k.r.f32() * TAU;
    let inner = 11.4f32;
    let bark = move |y: f32, a: f32| -> (f32, f32) {
        let ridge = (a * 7.0 + phase + y * 0.05).sin() * 0.9 + (a * 13.0 - y * 0.08).sin() * 0.5;
        (14.4 + 8.0 * (-y.max(0.0) / 4.2).exp() - y.clamp(0.0, 44.0) * 0.03 + (y - 46.0).max(0.0) * 0.35 + ridge, ridge)
    };
    let floors = [0, 8, 15, 22, 29, 36, 43, 50];
    let top = 57;
    k.floor((0, 0, k.w - 1, k.d - 1), 0, |x, z| {
        let q = ((x - cx) as f32).hypot((z - cz) as f32);
        if (x - cx).abs() < 3 && z < cz || (z - cz).abs() < 2 || q > 25.0 && q < 28.0 { PATH } else if q < 30.0 && (x * 5 + z * 7) % 11 < 4 { LITTER } else { GRASS }
    });
    for y in -4..=top {
        for z in cz - 26..=cz + 26 {
            for x in cx - 26..=cx + 26 {
                let (dx, dz) = ((x - cx) as f32, (z - cz) as f32);
                let q = dx.hypot(dz);
                let (r, ridge) = bark(y as f32, dz.atan2(dx));
                if q > r {
                    continue;
                }
                let floor = floors.contains(&y);
                let s = if q > inner { if ridge < -0.8 { DARK_LOG } else { OAK_LOG } } else if y < 0 { DIRT } else if q > inner - 1.0 { if floor { DARK_LOG } else { OAK } } else if y == 0 { COBBLE } else if floor { OAK } else if y == top { OAK_LOG } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    // the roots, which are streets of their own
    for i in 0..10 {
        let a = (i as f32 + 0.5) / 10.0 + (k.r.f32() - 0.5) * 0.03;
        if a.min(1.0 - a) < 0.07 || (a - 0.25).abs() < 0.04 || (a - 0.75).abs() < 0.04 {
            continue;
        }
        let at = |r: f32, y: f32, turn: f32| { let (x, z) = out(mid.x, mid.z, a + turn, r); v(x, y, z) };
        let bend = (k.r.f32() - 0.5) * 0.06;
        k.curve(&[(at(15.2, 10.5, 0.0), 3.3), (at(20.0, 6.2, bend), 3.0), (at(27.0, 2.8, bend * 0.4), 2.1), (at(35.0, -0.6, bend * -1.0), 1.2)], OAK_LOG);
    }
    // three ways in between them
    for (dir, half, high) in [(N, 2, 6), (E, 1, 4), (W, 1, 4)] {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        for r in 10..=24 {
            for q in -half..=half {
                for y in 1..=high - (q as i32).abs().max(0) / 2 {
                    k.put(cx + dx * r + sx * q, y, cz + dz * r + sz * q, AIR);
                }
            }
            if r % 4 == 1 {
                k.put(cx + dx * r + sx * (half + 1), 3, cz + dz * r + sz * (half + 1), LAMP_WARM);
            }
        }
    }
    // windows, deep in the bark, wherever somebody wanted to see out
    for (f, y) in floors.into_iter().enumerate().skip(1) {
        for i in 0..8 {
            let a = (i as f32 + if f % 2 == 0 { 0.5 } else { 0.25 }) / 8.0;
            for step in 0..24 {
                let r = 10.6 + step as f32 * 0.5;
                for (q, h) in [(0.0, 2), (0.0, 3), (0.0, 4), (-1.0, 3), (1.0, 3)] {
                    let (x, z) = out(fx, fz, a, r);
                    let (ox, oz) = out(0.0, 0.0, a + 0.25, q);
                    let (x, z) = ((x + ox).round() as i32, (z + oz).round() as i32);
                    if !k.free(x, y + h, z) && !matches!(k.c.get(x, y + h, z), GLASS_AMBER) {
                        k.put(x, y + h, z, if r < 12.0 { GLASS_AMBER } else { AIR });
                    }
                }
            }
        }
    }
    // one stair from the ground to the fork, round a shaft with something hanging in it
    let rise = 9.0;
    for y in floors.into_iter().skip(1) {
        k.disc(fx, fz, 2.6, y, AIR);
    }
    k.snail((fx, fz), (3.2, 4.7), (0, 50), 0.55, rise, OAK, MASHRAB);
    for y in floors.into_iter().skip(1) {
        for z in cz - 4..=cz + 4 {
            for x in cx - 4..=cx + 4 {
                let q = ((x - cx) as f32).hypot((z - cz) as f32);
                let turn = ((x - cx) as f32).atan2((cz - z) as f32) / TAU;
                let h = (turn - 0.55).rem_euclid(1.0) * rise;
                let near = (0..6).any(|n| (h + n as f32 * rise - y as f32).abs() < 2.4);
                if q > 2.6 && q < 3.7 && !near && k.c.is_solid(x, y, z) && k.free(x, y + 1, z) {
                    k.put(x, y + 1, z, st(OAK, shape::FENCE));
                }
            }
        }
    }
    // it is a knot in the wood, they say, and it is only the wind that moves it. It is warm, and it keeps time
    let mut b = vec![];
    for x in -3..=3i16 {
        for y in -3..=3i16 {
            for z in -3..=3i16 {
                let q = v(x as f32, y as f32 * 0.8, z as f32).length();
                if q <= 2.3 {
                    let vein = (x * 2 + y * 3 + z * 5).rem_euclid(5) == 0;
                    if q > 1.3 {
                        b.push(([x, y, z], if vein { BIO_SAC } else if (x + y + z).rem_euclid(3) == 0 { BIO_SINEW } else { OAK_LOG }));
                    }
                }
            }
        }
    }
    for y in 3..=17i16 {
        b.push(([0, y, 0], if y % 3 == 0 { BIO_SINEW } else { st(OAK_LOG, shape::POST) }));
    }
    for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        b.push(([x, -3, z], st(OAK_LOG, shape::THIN)));
        b.push(([x, -4, z], st(BIO_SINEW, shape::THIN)));
    }
    k.mover(v(mid.x, 38.0, mid.z), Motion::Slide { axis: 1, far: 0.45, every: 1.9, rest: 0.12, late: 0.0 }, b);
    // shelves of fungus up the outside of it, as wide as a room. People put chairs on them
    let shelves = [(1usize, S), (2, W), (2, N), (3, E), (4, N), (4, S), (5, W), (3, S), (6, N), (6, E), (5, S)];
    for (i, (f, dir)) in shelves.into_iter().enumerate() {
        let (y, a) = (floors[f], dir as f32 / 4.0);
        let far = bark(y as f32, (0.25 - a) * -TAU).0;
        let (px, pz) = out(fx, fz, a, far);
        let (ox, oz) = out(0.0, 0.0, a + 0.25, [-2.2, 2.2, 0.0][i % 3]);
        let (px, pz) = (px + ox, pz + oz);
        let cap = [SHROOM_RED, OAK, THATCH][i % 3];
        let n = 5;
        for z in pz as i32 - n..=pz as i32 + n {
            for x in px as i32 - n..=px as i32 + n {
                let q = (x as f32 - px).hypot(z as f32 - pz);
                let own = (x as f32 - fx).hypot(z as f32 - fz);
                if q > 4.3 || own < inner + 0.4 {
                    continue;
                }
                k.put(x, y, z, OAK);
                k.put(x, y - 1, z, if q < 3.0 { SHROOM_STEM } else { st(SHROOM_STEM, shape::SLAB_TOP) });
                for h in 1..=3 {
                    k.put(x, y + h, z, if q > 3.5 && h == 1 && own > far { st(OAK, shape::FENCE) } else { AIR });
                }
                k.put(x, y + 4, z, if q > 3.6 { st(cap, shape::SLAB) } else { cap });
                if q < 2.6 {
                    k.put(x, y + 5, z, st(cap, shape::SLAB));
                }
            }
        }
        // the way out to it, and a door against the draught
        let (dx, dz) = DIR[dir];
        for r in 11..=far as i32 + 2 {
            k.put(cx + dx * r, y, cz + dz * r, OAK);
            k.fill((cx + dx * r, y + 1, cz + dz * r), (cx + dx * r, y + 2, cz + dz * r), AIR);
        }
        k.door(cx + dx * 11, y + 1, cz + dz * 11, dir, DOOR_PLANK);
        let (lx, lz) = spot(px, pz, a, 1.0);
        k.put(lx, y + 3, lz, st(LANTERN, 1));
        let (bx, bz) = out(px + 0.5, pz + 0.5, a, 2.2);
        k.prop(if i % 2 == 0 { p::BENCH } else { p::STOOL }, bx, y as f32 + 1.0, bz, a * 4.0);
    }
    // the hall at the foot of it
    for i in 0..10 {
        let a = 0.09 + i as f32 / 9.0 * 0.82;
        if (a - 0.25).abs() < 0.05 || (a - 0.75).abs() < 0.05 || (a - 0.5).abs() < 0.08 {
            continue;
        }
        let (x, z) = out(mid.x, mid.z, a, 7.8);
        k.laid(p::LONG_TABLE, x, 1.0, z, a * 4.0 + 2.0, p::STOOL, &[N, S], &[p::MEAL, p::TANKARD, p::BREAD]);
    }
    k.prop(p::THRONE, mid.x, 1.0, mid.z + 9.4, 0.0);
    k.focus(cx, 1, cz + 7, N);
    k.bench(ST_BOARD, cx - 5, 1, cz - 9, S);
    k.place("guild", (cx - 9, cz - 9, cx + 9, cz + 9), 1);
    // and over it everything a village has, one floor on another
    let sides = [(cx - 6, cz + 6, cx + 6, cz + 10), (cx - 6, cz - 10, cx + 6, cz - 6), (cx + 6, cz - 5, cx + 10, cz + 5), (cx - 10, cz - 5, cx - 6, cz + 5)];
    let plan: [[&'static str; 4]; 7] = [["dining", "", "lounge", "cellar"], ["bakehouse", "kitchen", "store", "scullery"], ["weaving", "classroom", "sewing", "library"], ["dorm", "bedroom", "bedroom", "dorm"], ["granary", "store", "smokehouse", "granary"], ["council", "library", "offices", "study"], ["", "", "", "shrine"]];
    for (f, kinds) in plan.into_iter().enumerate() {
        let y = floors[f + 1];
        let up = floors.get(f + 2).copied().unwrap_or(top);
        for (((x0, z0, x1, z1), kind), dir) in sides.into_iter().zip(kinds).zip([S, N, E, W]) {
            if kind.is_empty() {
                continue;
            }
            // (two halves and a way between them, where there is a door in the middle of the wall)
            for q in if !shelves.contains(&(f + 1, dir)) { vec![(x0, z0, x1, z1)] } else if dir % 2 == 0 { vec![(x0, z0, cx - 2, z1), (cx + 2, z0, x1, z1)] } else { vec![(x0, z0, x1, cz - 2), (x0, cz + 2, x1, z1)] } {
                k.room(kind, q, y + 1, up);
            }
        }
        for i in 0..4 {
            let (x, z) = spot(fx, fz, i as f32 / 4.0 + 0.125, 7.4);
            k.put(x, up - 1, z, st(LANTERN, 1));
        }
    }
    for i in 0..4 {
        let (x, z) = spot(fx, fz, i as f32 / 4.0 + 0.125, 7.4);
        k.put(x, 7, z, st(LANTERN, 1));
    }
    // the bar on the first floor is where all of them meet. It is not left to chance who can get to it
    let y = floors[1] + 1;
    for x in cx - 3..=cx + 3 {
        if (x - cx) % 2 == 0 {
            k.bench(ST_TAP, x, y, cz - 8, N);
        } else {
            k.put(x, y, cz - 8, st(DARK_OAK, shape::SLAB_TOP));
            k.prop(p::STOOL, x as f32 + 0.5, y as f32, cz as f32 - 6.5, 0.0);
        }
    }
    for x in [-2.3, -1.2, 2.2] {
        k.prop(p::BARREL, mid.x + x, y as f32, cz as f32 - 9.5, 2.0);
    }
    for (q, on) in [(-1.0f32, p::CHESS), (1.0, p::PIE)] {
        k.laid(p::TABLE, mid.x + q * 6.2, y as f32, cz as f32 - 6.8, 0.0, p::STOOL, &[if q < 0.0 { E } else { W }, S], &[p::TANKARD, on, p::TANKARD]);
    }
    k.prop(p::GUITAR, mid.x + 0.6, y as f32, cz as f32 - 9.6, 2.0);
    k.place("tavern", (cx - 6, cz - 9, cx + 6, cz - 6), y);
    // the boughs. Three of them have a path along the top and somebody living at the end of it
    let mut tips = vec![];
    for i in 0..8 {
        let a = i as f32 / 8.0 + 0.0625 + (k.r.f32() - 0.5) * 0.02;
        let at = |r: f32, y: f32| { let (x, z) = out(mid.x, mid.z, a, r); v(x, y, z) };
        let lift = if i % 3 == 1 { 0.0 } else { k.r.f32() * 5.0 + 1.0 };
        k.curve(&[(at(14.5, 53.0), 3.2), (at(17.0, 53.0 + lift * 0.5), 2.9), (at(22.5, 56.0 + lift), 2.2), (at(29.0, 60.0 + lift), 1.0)], OAK_LOG);
        tips.push((at(29.0, 60.0 + lift), a));
        leaves(k, at(29.0, 63.0 + lift), v(8.4, 5.6, 8.4), if i % 4 == 2 { LEAVES_BLOOM } else { LEAVES_OAK });
        if i % 3 != 1 {
            leaves(k, at(18.0, 62.0 + lift), v(8.0, 5.4, 8.0), LEAVES_OAK);
        }
    }
    for y in top..top + 10 {
        k.disc(fx, fz, 17.0 - (y - top) as f32 * 1.15, y, OAK_LOG);
    }
    k.limb(mid + Vec3::Y * 66.0, mid + Vec3::Y * 84.0, 6.0, 1.4, OAK_LOG);
    for i in 0..6 {
        let a = i as f32 / 6.0;
        let (x, z) = out(mid.x, mid.z, a, 12.5);
        k.curve(&[(mid + Vec3::Y * 65.0, 2.2), (v(x, 73.0, z), 1.0)], OAK_LOG);
        leaves(k, v(x, 76.0, z), v(8.0, 5.8, 8.0), LEAVES_OAK);
    }
    leaves(k, mid + Vec3::Y * 84.0, v(11.0, 7.6, 11.0), LEAVES_OAK);
    leaves(k, mid + Vec3::Y * 92.0, v(5.6, 4.6, 5.6), LEAVES_BLOOM);
    for i in [1usize, 4, 7] {
        let a = tips[i].1;
        let (x, z) = out(mid.x, mid.z, a, 23.0);
        let y = 59;
        let (hx, hz) = (x.floor(), z.floor());
        k.disc(hx, hz, 4.6, y, OAK);
        k.ring(hx, hz, 4.0, 4.6, y, DARK_LOG);
        k.drum(hx, hz, 3.6, y + 1, y + 3, FRAME);
        k.about(hx, hz, 3.6, 8, 0.0625, |c, x, z, _| c.put(x, y + 2, z, GLASS_AMBER));
        hat(k, hx, hz, 5.0, y as f32 + 3.8, 5.6, 1.25, THATCH);
        let from = floors.len() as u16 + i as u16;
        let rooms = k.c.rooms.len();
        k.room("garret", (hx as i32 - 2, hz as i32 - 2, hx as i32 + 2, hz as i32 + 2), y + 1, y + 4);
        for r in &mut k.c.rooms[rooms..] {
            r.unit = 64 + from;
        }
        // out through the bark, and along
        let ((ax, az), (bx, bz)) = (out(mid.x, mid.z, a, 8.0), out(mid.x, mid.z, a, 20.6));
        gangway(k, v(ax, 51.0, az), v(bx, y as f32 + 1.0, bz), OAK, ROPE_BALE);
            }
    // up here there is only the wind, and somewhere to sit and listen to it
    for (a, b, t) in [(2.0, 9.0, 0.0), (4.4, 7.9, 0.0), (7.6, 4.6, 3.5)] {
        k.prop(p::BENCH, mid.x + a, 51.0, mid.z + b, t);
    }
    k.prop(p::TELESCOPE, mid.x + 1.0, 51.0, mid.z - 8.0, 0.0);
    // lanterns from bough to bough
    for i in 0..8 {
        let (p0, p1) = (tips[i].0, tips[(i + 1) % 8].0);
        k.garland(p0.with_y(p0.y - 2.0), p1.with_y(p1.y - 2.0), 5.0, ROPE_BALE, 5, st(LANTERN, 1));
    }
    for i in 0..14 {
        let a = 0.05 + i as f32 / 13.0 * 0.9;
        let (x, z) = spot(fx, fz, a, 24.5 + (i % 2) as f32 * 5.0);
        if k.free(x, 1, z) && k.free(x, 3, z) {
            lamp_post(k, x, 1, z);
        }
        let (x, z) = out(mid.x, mid.z, a + 0.035, 29.4);
        if i % 3 == 0 && k.free(x as i32, 1, z as i32) {
            k.prop(p::BENCH, x, 1.0, z, a * 4.0);
        }
    }
    k.meadow((0, 0, k.w - 1, k.d - 1), 1, 0.13, &[FERN, BLUEBELL, SHORT_GRASS, FOXGLOVE, MUSHROOM_BROWN, TALL_GRASS, CLOVER]);
    k.entry(cx, 0);
    k.storeys = 9;
    k.far([cx - 14, 0, cz - 14], [cx + 15, 56, cz + 15], 0.12, OAK_LOG, OAK_LOG, false);
    k.far([cx - 18, 0, cz - 18], [cx + 19, 7, cz + 19], 0.6, OAK_LOG, OAK_LOG, false);
    k.far([cx - 34, 58, cz - 34], [cx + 35, 73, cz + 35], 0.2, LEAVES_OAK, LEAVES_OAK, false);
    k.far([cx - 18, 73, cz - 18], [cx + 19, 96, cz + 19], 0.6, LEAVES_OAK, LEAVES_OAK, false);
}

fn long_barrow(k: &mut Work) {
    // half of it is for the harvest and half of it is for them, and in a bad year it is hard to say which half is which
    k.sheet(46, 14);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let front = 15;
    let long = (d - 2 - front) as f32;
    let wide = move |z: i32| -> f32 {
        let t = (z - front) as f32 / long;
        (28.5 - 11.0 * t) * if t > 0.9 { (1.0 - ((t - 0.9) / 0.1).powi(2) * 0.75).max(0.0).sqrt() } else { 1.0 }
    };
    let ridge = move |z: i32| -> f32 { 26.0 - 11.0 * (z - front) as f32 / long };
    let seed = k.r.next_u64() as u32;
    let hill = move |x: i32, z: i32| -> f32 {
        if z < front || z > d - 2 {
            return 0.0;
        }
        let (a, w1) = ((x - cx).abs() as f32, wide(z));
        let lump = fbm2(seed, x as f32 * 0.12, z as f32 * 0.12, 2) * 0.8;
        // a wall of doors, a path along the top of it, another wall of doors, and then turf
        if a > w1 { 0.0 } else if a > w1 - 5.0 { 5.4 + (w1 - a) * 0.72 } else if a > w1 - 8.0 { 9.0 } else { let u = a / (w1 - 8.0).max(1.0); 13.6 + (ridge(z) - 13.6).max(0.0) * (1.0 - u.powf(2.3)) + lump * (1.0 - u) }
    };
    let stones = [GNEISS, LICHEN_ROCK, STONE, MOSS_ROCK];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < front && (x - cx).abs() < 4 { COBBLE } else if fbm2(seed ^ 7, x as f32 * 0.2, z as f32 * 0.2, 2) > 0.34 { PATH } else { GRASS });
    for z in front..d - 1 {
        for x in 0..w {
            let t = (hill(x, z) * 2.0).round() as i32;
            if t < 1 {
                continue;
            }
            let top = t / 2;
            let a = (x - cx).abs() as f32;
            let w1 = wide(z);
            let face = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(b, c)| hill(x + b, z + c) + 2.5 < hill(x, z));
            for y in 0..top {
                let wall = a <= w1 && (a > w1 - 1.6 && y < 6 || a < w1 - 7.0 && a > w1 - 9.6 && y >= 9 && y < 14) || z == front || face && y + 1 < top;
                k.put(x, y, z, if wall { FIELD_STONE } else { DIRT });
            }
            let path = a > w1 - 8.0 && a <= w1 - 5.0;
            if t % 2 == 1 {
                k.put(x, top - 1, z, if path { FIELD_STONE } else { GRASS });
                k.put(x, top, z, st(if path { FIELD_STONE } else { GRASS }, shape::SLAB));
            } else {
                k.put(x, top - 1, z, if path { FIELD_STONE } else { GRASS });
                if !path && k.r.chance(0.22) {
                    let g = if k.r.chance(0.3) { k.pick(&BLOOMS) } else { k.pick(&GRASSES) };
                    k.put(x, top, z, g);
                }
            }
        }
    }
    // ---- the nave: tables all the way down it, laid on both sides
    let nave = 60;
    for z in front..=nave {
        for y in 0..=17 {
            let half = match y { ..=12 => 4, 13 => 4, 14 => 3, 15 => 2, 16 => 1, _ => 0 };
            for a in -half - 1..=half + 1 {
                let s = if (a as i32).abs() > half || y == 17 { FIELD_STONE } else if y == 0 { if (a + z) % 2 == 0 { HERRING_STONE } else { COBBLE } } else { AIR };
                if (y as f32) < ridge(z) - 1.0 {
                    k.put(cx + a, y, z, s);
                }
            }
        }
    }
    // galleries down both sides of it, on posts, with rails
    for z in front + 2..=nave - 10 {
        for q in [-1, 1] {
            for a in 3..=4 {
                k.put(cx + q * a, 9, z, OAK);
            }
            k.put(cx + q * 3, 10, z, st(MASHRAB, shape::PLATE + if q > 0 { W } else { E } as u16));
            if z % 5 == 0 {
                k.post(cx + q * 3, z, 1, 8, OAK_LOG);
                k.put(cx + q * 2, 8, z, st(OAK_LOG, shape::STAIR_TOP + if q > 0 { E } else { W } as u16));
                k.post(cx + q * 4, z, 12, 13, st(OAK_LOG, shape::POST));
                k.put(cx, 15, z, st(LANTERN, 1));
                k.put(cx, 16, z, CHAIN);
            }
        }
    }
    for q in [-1, 1] {
        // the stairs to them, at the far end, heading back toward the door
        let x = if q > 0 { cx + 3 } else { cx - 4 };
        k.flight((x, 1, nave - 1), N, 9, 2, OAK, FIELD_STONE);
        for z in nave - 9..nave {
            k.put(cx + q * 2, 1 + (nave - 1 - z) + 1, z, st(MASHRAB, shape::PLATE + if q > 0 { E } else { W } as u16));
        }
    }
    for (i, z) in (front + 5..nave - 12).step_by(3).enumerate() {
        let on = [[p::MEAL, p::TANKARD, p::CANDLES], [p::BREAD, p::GOBLET, p::CHEESE], [p::PIE, p::CANDLES, p::MEAL]][i % 3];
        k.laid(p::LONG_TABLE, cx as f32 + 0.5, 1.0, z as f32 + 0.5, 1.0, p::CHAIR, &[N, S], &on);
    }
    k.place("guild", (cx - 4, front + 2, cx + 4, nave - 1), 1);
    // ---- chambers either side, below and above: grain to the west, and the others to the east
    let below = [["granary", "winery", "granary", "cellar"], ["crypt", "crypt", "crypt", "crypt"]];
    let outer = [["barn", "dairy", "store", "smokehouse"], ["monkcell", "crypt", "masonry", "shrine"]];
    let above = [["living", "kitchen", "dorm", "weaving"], ["library", "chapel", "bedroom", "office"]];
    for (s, q) in [(0usize, -1i32), (1, 1)] {
        for i in 0..4 {
            let (z0, z1) = (front + 3 + i as i32 * 10, front + 11 + i as i32 * 10);
            let zc = (z0 + z1) / 2;
            let w0 = wide(z1) as i32;
            let floor = if s == 0 { OAK } else { TILE_SLATE };
            let lining = if s == 0 { SPRUCE } else { STONE_BRICK };
            let span = |a: i32, b: i32| (cx + (q * a).min(q * b), z0, cx + (q * a).max(q * b), z1);
            let put = |k: &mut Work, r: (i32, i32, i32, i32), y: i32, high: i32| {
                k.fill((r.0 - 1, y, r.1 - 1), (r.2 + 1, y + high + 1, r.3 + 1), lining);
                k.floor(r, y, |_, _| floor);
                k.hollow(r, y + 1, y + high);
            };
            let mid = 6 + (w0 - 8) / 2;
            // the inner one, and the one with a door to the weather
            put(k, span(6, mid - 1), 0, 4);
            put(k, span(mid + 1, w0 - 3), 0, 3);
            put(k, span(6, w0 - 10), 9, 4);
            k.fill((cx + (q * 6).min(q * 6), 0, z0 - 1), (cx + q * 6, 0, z0 - 1), lining);
            for (x, y) in [(cx + q * 5, 1), (cx + q * mid, 1), (cx + q * 5, 10)] {
                k.gap((x, y, zc), E, 1, 2);
                k.door(x, y, zc, if q > 0 { W } else { E }, if s == 0 { DOOR_OAK } else { DOOR_DARK });
            }
            let paint = [DOOR_RED, DOOR_GREEN, DOOR_BLUE, DOOR_WHITE, DOOR_OAK, DOOR_BLACK];
            for (y, wall) in [(1, wide(zc) as i32), (10, (wide(zc) - 8.0) as i32)] {
                // out through the side of the hill
                let from = if y == 1 { w0 - 2 } else { w0 - 9 };
                for a in from..=wall + 1 {
                    for h in 0..=2 {
                        k.put(cx + q * a, y + h, zc, if h < 2 { AIR } else { FIELD_STONE });
                    }
                    k.put(cx + q * a, y - 1, zc, FIELD_STONE);
                }
                k.fill((cx + q * (wall + 1), y, zc - 1), (cx + q * (wall + 1), y + 2, zc + 1), AIR);
                for c in -2..=2i32 {
                    for h in 0..=3 {
                        if c.abs() == 2 || h == 3 {
                            k.put(cx + q * wall, y + h, zc + c, if c.abs() == 2 && h == 3 { FIELD_STONE } else { TEAK });
                        } else if c != 0 || h == 2 {
                            k.put(cx + q * wall, y + h, zc + c, if h == 2 && c == 0 { GLASS_AMBER } else { [SIDING_RED, SIDING_GREEN, SIDING_BLUE, SIDING_YELLOW][(i + s * 2 + y as usize) % 4] });
                        }
                    }
                }
                let leaf = paint[(i * 2 + s + y as usize) % 6];
                k.door(cx + q * wall, y, zc, if q > 0 { E } else { W }, leaf);
                k.soft(cx + q * (wall + 1), y + 2, zc + 3, st(LANTERN, 1));
                k.put(cx + q * wall, y + 1, zc + 4, GLASS_AMBER);
                k.put(cx + q * (wall - 1), y + 1, zc + 4, if k.free(cx + q * (wall - 1), y + 1, zc + 4) { AIR } else { FIELD_STONE });
            }
            k.room(below[s][i], span(6, mid - 1), 1, 5);
            k.room(outer[s][i], span(mid + 1, w0 - 3), 1, 4);
            let from = k.c.rooms.len();
            k.room(above[s][i], span(6, w0 - 10), 10, 14);
            for r in &mut k.c.rooms[from..] {
                r.unit = 64 + (s * 4 + i) as u16;
            }
        }
    }
    // ---- the round room at the end, where they are weighed against each other
    let (rx, rz) = (cx as f32, 73.0f32);
    let floor = TILE_SLATE;
    for y in 0..=17 {
        let r = if y < 5 { 10.0 } else { 10.0 * (1.0 - ((y - 4) as f32 / 13.6).powi(2)).max(0.0).sqrt() }.max(1.4);
        k.disc(rx, rz, r + 1.6, y, FIELD_STONE);
        k.disc(rx, rz, r, y, if y == 0 { floor } else { AIR });
    }
    for y in 14..26 {
        k.disc(rx, rz, 1.4, y, AIR);
    }
    k.ring(rx, rz, 1.4, 2.6, (ridge(73) as i32).min(18), FIELD_STONE);
    k.ring(rx, rz, 5.6, 6.6, 0, HERRING_STONE);
    k.fill((cx - 2, 1, nave), (cx + 2, 6, 66), AIR);
    k.fill((cx - 2, 0, nave), (cx + 2, 0, 66), HERRING_STONE);
    for x in [cx - 3, cx + 3] {
        k.fill((x, 1, nave), (x, 7, 63), stones[0]);
    }
    k.fill((cx - 3, 7, nave), (cx + 3, 8, 62), stones[1]);
    for i in 0..18 {
        // a shelf for each: a sack, or somebody
        let a = 0.06 + i as f32 / 17.0 * 0.88;
        let (x, z) = spot(rx, rz, a, 10.8);
        for y in [2, 4] {
            k.put(x, y, z, if (x > cx) == (y == 2) { SKULLS } else if x > cx { BONE_BRICK } else { HAY });
        }
        k.put(x, 3, z, if i % 3 == 0 { LAMP_WARM } else { FIELD_STONE });
    }
    let mut b: Vec<([i16; 3], State)> = (-6..=6i16).map(|x| ([x, 0, 0], if x.abs() < 2 { DARK_LOG } else { st(OAK_LOG, shape::BEAM_X) })).collect();
    b.extend([([0, 1, 0], DARK_LOG), ([0, 2, 0], CHAIN), ([0, 3, 0], CHAIN), ([0, -1, 0], st(BRASS, shape::POST)), ([0, -2, 0], st(BRASS, shape::THIN))]);
    for q in [-1i16, 1] {
        for y in 1..=4 {
            b.push(([q * 6, -y, 0], CHAIN));
        }
        for x in -1..=1i16 {
            for z in -1..=1i16 {
                b.push(([q * 6 + x, -5, z], st(COPPER, shape::SLAB_TOP)));
                if x * z == 0 {
                    b.push(([q * 6 + x, -4, z], if q < 0 { HAY } else { SKULLS }));
                }
            }
        }
    }
    k.mover(v(rx + 0.5, 12.5, rz + 0.5), Motion::Swing { axis: 2, far: 0.1, every: 13.0, late: 0.0 }, b);
    k.disc(rx, rz, 1.7, 1, st(GNEISS, shape::SLAB));
    k.put(cx, 1, 73, GNEISS);
    k.bench(ST_ALTAR, cx, 2, 73, N);
    k.focus(cx, 1, 70, N);
    for i in 0..7 {
        let a = 0.14 + i as f32 / 6.0 * 0.72;
        let (x, z) = out(rx + 0.5, rz + 0.5, a, 8.9);
        k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
    }
    k.place("temple", (cx - 8, 65, cx + 8, 81), 1);
    // under that, whoever was here before the harvest was
    for y in -8..=-1 {
        k.disc(rx, rz, 9.4, y, STONE_BRICK);
        if y > -8 && y < -1 {
            k.disc(rx, rz, 8.4, y, AIR);
        }
    }
    k.disc(rx, rz, 2.2, 0, floor);
    for y in -7..=-1 {
        k.disc(rx, rz, 1.4, y, if y % 3 == 0 { SKULLS } else { STONE_BRICK });
    }
    k.snail((rx, rz), (3.0, 4.6), (-8, 0), 0.62, 9.2, STONE_BRICK, BARS);
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0;
        let (x, z) = out(rx + 0.5, rz + 0.5, a, 6.9);
        k.prop(p::COFFIN, x, -7.0, z, a * 4.0 + 1.0);
        let (x, z) = spot(rx, rz, i as f32 / 8.0, 8.6);
        k.put(x, -5, z, if i == 3 { BIO_EYE } else { LAMP_WARM });
    }
    k.place("crypt", (cx - 7, 66, cx + 7, 80), -7);
    // ---- the front: stones that were already standing when they came
    for i in -6..=6i32 {
        if i.abs() < 2 {
            continue;
        }
        let x = cx + i * 4 + i.signum();
        let high = 15 - i.abs() + k.r.int(-1, 1);
        let z = front - 1 - (i * i) / 7;
        let m = stones[k.r.below(4)];
        for y in 0..=high {
            let half = if y == high { 0 } else { 1 };
            k.fill((x - half, y, z - 1), (x + half, y, z), m);
        }
        // dry stone behind, to hold the hill back
        k.fill((x - 2, 0, z + 1), (x + 2, (high - 2).min(ridge(front) as i32), front), FIELD_STONE);
    }
    for q in [-1, 1] {
        k.fill((cx + q * 4 - 1, 0, front - 3), (cx + q * 4 + 1, 12, front - 1), GNEISS);
        k.fill((cx + q * 7 - 1, 0, front - 1), (cx + q * 7 + 1, 16, front), FIELD_STONE);
    }
    k.fill((cx - 7, 13, front - 3), (cx + 7, 15, front - 1), GNEISS);
    k.fill((cx - 2, 9, front - 2), (cx + 2, 12, front + 1), FIELD_STONE);
    k.fill((cx - 2, 1, front - 3), (cx + 2, 8, front + 2), AIR);
    k.floor((cx - 2, front - 3, cx + 2, front + 2), 0, |_, _| HERRING_STONE);
    for x in cx - 6..=cx + 6 {
        k.put(x, 14, front - 4, st(if (x - cx).abs() < 2 { MEDALLION } else { GNEISS }, shape::PANEL + S as u16));
    }
    for q in [-1, 1] {
        k.prop(p::BRAZIER, cx as f32 + 0.5 + q as f32 * 3.6, 1.0, front as f32 - 5.0, 0.0);
        k.put(cx + q * 2, 7, front, st(LANTERN, 1));
        // the way up to the path among the upper doors
        let b = wide(front + 1) as i32;
        for i in 0..9 {
            let z = front + 1 + i;
            for t in 0..2 {
                let x = cx + q * (b - 6 - t);
                k.fill((x, 0, z - 10), (x, i, z - 10), FIELD_STONE);
                k.put(x, 1 + i, z - 10, st(FIELD_STONE, shape::STAIR + S as u16));
                for h in 2..=4 {
                    k.put(x, i + h, z - 10, AIR);
                }
            }
        }
        for t in 0..2 {
            let x = cx + q * (b - 6 - t);
            for z in front..front + 4 {
                k.put(x, 9, z, FIELD_STONE);
                k.fill((x, 10, z), (x, 12, z), AIR);
            }
        }
    }
    // white stone over the door, and three turns of dark ones set in it by somebody with a very long arm
    for x in cx - 19..=cx + 19 {
        for y in 9..26 {
            let (a, b) = ((x - cx) as f32, y as f32 - 15.6);
            if !k.c.is_solid(x, y, front) || a.abs() < 8.0 && y < 16 || (a / 18.6).powi(2) + ((y as f32 - 9.0) / 16.4).powi(2) > 1.0 {
                continue;
            }
            let dark = [(-9.6f32, 0.6f32, 4.6f32), (9.6, 0.6, 4.6), (0.0, 5.6, 4.4)].iter().any(|(u, w, r)| {
                let (p, q) = (a - u, b - w);
                let l = p.hypot(q);
                l < *r && (l / 1.9 - q.atan2(p * if *u > 0.0 { -1.0 } else { 1.0 }) / TAU).rem_euclid(1.0) < 0.42
            });
            k.put(x, y, front, if dark { SLATE_ROCK } else if (x * 7 + y * 5) % 9 == 0 { LIMESTONE } else { CHALK });
        }
    }
    k.bench(ST_BOARD, cx - 6, 1, front - 6, N);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 26, 0, front], [cx + 27, 10, d - 6], 0.12, FIELD_STONE, GRASS, true);
    k.far([cx - 18, 10, front], [cx + 19, 24, d - 14], 0.5, FIELD_STONE, GRASS, false);
}

/// Somewhere for a dog: three across, open to the street side, with a bowl.
fn kennel(k: &mut Work, x: i32, z: i32, roof: Id) {
    k.fill((x, 0, z), (x + 2, 0, z + 2), SPRUCE);
    k.walls((x, z, x + 2, z + 2), 1, 2, SPRUCE);
    k.fill((x + 1, 1, z), (x + 1, 2, z + 1), AIR);
    k.put(x + 1, 2, z, st(SPRUCE, shape::SLAB_TOP));
    k.put(x + 1, 1, z + 1, st(HAY, shape::CARPET));
    gable(k, (x - 1, z - 1, x + 3, z + 2), 3.0, false, roof);
    k.prop(p::BUCKET, x as f32 + 2.6, 1.0, z as f32 - 0.7, 0.4);
}

fn lock_up(k: &mut Work) {
    // nobody here had ever wanted one, so nobody knew what it ought to look like. The carpenter knew what a lock looks like.
    // The key hangs out in front, where everybody can see it. It has not been taken down since, and it is worn bright
    let big = k.w > 24;
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let fx = cx as f32 + 0.5;
    let (hb, zf, zb, top) = if big { (10, 9, 21, 18) } else { (7, 6, 15, 12) };
    k.sheet(top + 24, 6);
    let rich = k.o.tier;
    let wood = if rich >= 3 { k.pick(&[TEAK, OAK]) } else { k.pick(&[OAK, BATTEN_PALE, BIRCH]) };
    let iron = if rich == 0 { RUST_PLATE } else { RIVETED };
    let brass = if rich >= 3 { GILT } else { BRASS };
    let frame = k.pick(&[FRAME, FRAME_CROSS, FRAME_DIAG, FRAME_CURVED]);
    let tile = k.pick(&[ROOF_WOOD, ROOF_BROWN, ROOF_WOOD]);
    // ---- the body of it: a house with round shoulders
    let r = if big { 5.0f32 } else { 4.0 };
    let half = move |y: i32| { let o = (y as f32 - top as f32 + r).max(0.0); hb as f32 - r + (r * r - o * o).max(0.0).sqrt() };
    let inside = move |x: i32, y: i32, z: i32| (0..=top).contains(&y) && (zf..=zb).contains(&z) && (x - cx).abs() as f32 <= half(y) + 0.3;
    let rim = move |x: i32, y: i32| y == 0 || !inside(x - 1, y, zf) || !inside(x + 1, y, zf) || !inside(x, y + 1, zf);
    k.hull((cx - hb, 0, zf), (cx + hb, top, zb), inside, |x, y, z| {
        let i = if z == zb { x - cx + hb } else { z - zf };
        if z == zf { if rim(x, y) { iron } else { wood } } else if y as f32 > top as f32 - r + 0.5 && z != zb { tile } else if y <= 1 { FIELD_STONE } else if i % 4 == 0 || y % 6 == 0 { DARK_LOG } else { frame }
    });
    k.soften((cx - hb - 1, top - 5, zf), (cx + hb + 1, top + 1, zb));
    k.floor((cx - hb + 1, zf + 1, cx + hb - 1, zb - 1), 0, |x, z| if (x * 3 + z * 5) % 7 < 2 { FIELD_STONE } else { COBBLE });
    let storeys = top / 6;
    for f in 1..storeys {
        k.level((cx - hb, zf, cx + hb, zb), f * 6, OAK);
    }
    // ---- its face: iron round the edge, two straps, and a plate of brass with the keyhole in it. One goes in by the keyhole
    let (ky, kr, er) = if big { (10, 10.5f32, 21.5f32) } else { (6, 5.0, 10.5) };
    let slot = move |y: i32| if big { if y < 4 { 2 } else { 1 } } else if y < 3 { 1 } else { 0 };
    let round = move |a: i32, y: i32, q: f32| (a * a + (y - ky) * (y - ky)) as f32 <= q;
    for y in 0..=top {
        for x in cx - hb..=cx + hb {
            let a = x - cx;
            if !inside(x, y, zf) {
                continue;
            }
            let hole = y > 0 && (round(a, y, kr) || y < ky && a.abs() <= slot(y));
            if hole {
                let door = y < 3 && a.abs() <= big as i32;
                k.put(x, y, zf - 1, AIR);
                k.put(x, y, zf, if door { AIR } else if a * a + (y - ky) * (y - ky) <= big as i32 { LAMP_WARM } else if round(a, y, kr) || y > 3 { GLASS_AMBER } else { BATTEN_TAR });
            } else if rim(x, y) {
                k.put(x, y, zf - 1, iron);
            } else if round(a, y, er) || y < ky && a.abs() <= slot(y) + 1 {
                k.put(x, y, zf - 1, brass);
            } else if (y == 3 || y == top - 3) && (big || a.abs() > 4) {
                k.put(x, y, zf - 1, st(if a % 3 == 0 { brass } else { iron }, shape::PANEL + S as u16));
            }
        }
    }
    for x in cx - big as i32..=cx + big as i32 {
        k.door(x, 1, zf, N, DOOR_DARK);
    }
    // small windows with bars on them, and roses on the bars
    let mut panes = vec![];
    for f in 0..storeys {
        let y = f * 6 + if big && f == 2 { 2 } else { 3 };
        for a in if big { vec![6, 7] } else { vec![5] } {
            if f > 0 || big {
                panes.extend([(cx - a, y, zf, N), (cx + a, y, zf, N)]);
            }
        }
        for z in (zf + 2..zb - 1).step_by(4) {
            panes.extend([(cx - hb, y, z, W), (cx + hb, y, z, E)]);
        }
        for a in if f == 0 { vec![] } else if big { vec![-6, -2, 2, 6] } else { vec![-4, 0] } {
            panes.push((cx + a, y, zb, S));
        }
    }
    for (x, y, z, dir) in panes {
        let (dx, dz) = DIR[dir];
        for h in 0..2 {
            if k.c.is_solid(x, y + h, z) {
                k.put(x, y + h, z, WINDOW);
                k.put(x + dx, y + h, z + dz, st(BARS, shape::PANE));
            }
        }
        k.put(x + dx, y - 1, z + dz, st(FLOWER_BOX, shape::SLAB_TOP));
    }
    // ---- the bow of it, and what hangs there
    let (t, u) = if big { (2.1f32, 7.5f32) } else { (1.5, 4.0) };
    let (s, zc) = (hb as f32 - t - 0.1, (zf + zb) as f32 * 0.5 + 0.5);
    let up = top as f32 + u;
    let mut pts = vec![(v(fx - s, top as f32 - 0.6, zc), t), (v(fx - s, top as f32 + u * 0.5, zc), t)];
    pts.extend((0..=8).map(|i| { let a = i as f32 / 8.0 * TAU * 0.5; (v(fx - a.cos() * s, up + a.sin() * s, zc), t) }));
    pts.extend([(v(fx + s, top as f32 + u * 0.5, zc), t), (v(fx + s, top as f32 - 0.6, zc), t)]);
    let bow: Vec<Lump> = lumps(&pts, if rich == 0 { RUST_PLATE } else { STEEL }).collect();
    k.model(&bow, 0.2);
    let iz = zc as i32;
    let edge = hb - r as i32;
    if big {
        let (_, high) = k.badge((cx, top + 1, iz), 1, true);
        for x in [cx - 3, cx + 3] {
            let mut y = top + high + 1;
            while k.free(x, y, iz) && y < k.c.h - 1 {
                k.put(x, y, iz, CHAIN);
                y += 1;
            }
        }
    } else {
        // the light of the watch: it is lit when somebody is in
        let mut b = vec![([0, -1, 0], CHAIN), ([0, -2, 0], st(STEEL_DARK, shape::SLAB))];
        for a in -1..=1i16 {
            for c in -1..=1i16 {
                b.push(([a, -3, c], STEEL_DARK));
                b.push(([a, -7, c], st(STEEL_DARK, shape::SLAB_TOP)));
                b.extend((4..=6i16).map(|y| ([a, -y, c], if a != 0 && c != 0 { st(STEEL_DARK, shape::THIN) } else if a == 0 && c == 0 { LAMP_WARM } else { GLASS_AMBER })));
            }
        }
        k.mover(v(fx, up + s - t, zc), Motion::Swing { axis: 2, far: 0.09, every: 6.5, late: 0.0 }, b);
    }
    for x in cx - edge..=cx + edge {
        for z in zf..=zb {
            if (x - cx).abs() == edge || z == zf || z == zb {
                k.soft(x, top + 1, z, st(OAK, shape::FENCE));
            }
        }
    }
    if big {
        k.put(cx, top + 2, zf, LANTERN);
    } else {
        k.shield((cx, top + 1, zf), DARK_LOG, PLASTER_BLUE, brass);
    }
    k.put(cx, top + 2, zb, LANTERN);
    // ---- inside, under it: a desk to say it at, a fire, and at the back the ones it was said about
    let (xw, xe, z0, z1) = (cx - hb + 1, cx + hb - 1, zf + 1, zb - 1);
    let bars = if big { 15 } else { 11 };
    let lane = if big { 2 } else { 1 };
    k.flight((xw, 1, z1 - 1), N, 6, 1, OAK, SPRUCE);
    if big {
        k.flight((xw + 1, 7, z1 - 6), S, 6, 1, OAK, SPRUCE);
    }
    k.fill((xw + lane + 1, 1, bars), (xw + lane + 1, 5, z1), FIELD_STONE);
    k.cells((xw + lane + 2, bars, xe, z1), (1, 6), N, if big { 3 } else { 4 }, FIELD_STONE);
    let dx = cx + if big { 4 } else { 3 };
    k.bench(ST_GUARD, dx, 1, z0 + 1, E);
    for z in z0 + 2..bars - 1 {
        k.prop(p::COUNTER_S, dx as f32 + 0.5, 1.0, z as f32 + 0.5, 3.0);
    }
    k.prop(p::STOOL, dx as f32 + 1.6, 1.0, z0 as f32 + 2.6, 3.0);
    k.prop(p::WEAPON_RACK, xe as f32 + 0.8, 1.0, z0 as f32 + 1.4, 3.0);
    k.prop(p::LEDGER, dx as f32 + 0.5, 2.0, z0 as f32 + 2.4, 1.0);
    k.prop(p::WATCH_ORDERS, xe as f32 + 0.9, 2.4, z0 as f32 + 3.0, 3.0);
    k.prop(p::BENCH, cx as f32 - 2.6, 1.0, z0 as f32 + 0.4, 2.0);
    k.bench(ST_BOARD, xw + lane + 1, 1, z0, S);
    k.place("police", (xw + lane, z0, xe, bars - 1), 1);
    k.put(cx, 5, z0 + 1, st(LANTERN, 1));
    k.put(cx + hb / 2, 5, bars, st(LANTERN, 1));
    let floor = |k: &mut Work, f: i32| k.brink((xw, z0, xe, z1), f * 6, st(OAK, shape::FENCE));
    floor(k, 1);
    let up = if big { cx + 4 } else { cx + 2 };
    if big {
        floor(k, 2);
        k.ladder(up, z0, 13, top, N);
        // the guard room and what they fight with; over them the court of the hundred, which sits when there is somebody to sit on
        for x in xw + 2..=xe {
            k.fill((x, 7, 15), (x, 11, 15), if x % 4 == 0 { DARK_LOG } else { PLASTER_CREAM });
        }
        k.fill((cx + 2, 7, 16), (cx + 2, 11, z1), PLASTER_CREAM);
        k.fill((xw + 2, 7, 16), (xw + 2, 11, z1), PLASTER_CREAM);
        k.door(cx - 2, 7, 15, N, DOOR_OAK);
        k.door(cx + 5, 7, 15, N, DOOR_OAK);
        k.room("barracks", (xw + 2, z0, xe, 14), 7, 12);
        k.room("armoury", (xw + 3, 16, cx + 1, z1), 7, 12);
        k.room("office", (cx + 3, 16, xe, z1), 7, 12);
        k.room_from("court", (cx - 5, z0, cx + 7, z1), 13, 17, &[(cx - 5, z1 - 1)]);
        k.paper((xw + 2, z0, xe, z1), 7, 11, PLASTER_CREAM);
        k.paper((xw + 2, z0, xe, z1), 13, 15, PANEL_OAK);
        for (x, y, z) in [(cx - 4, 11, z0 + 2), (cx + 5, 11, z0 + 2), (cx - 5, 17, z0 + 5), (cx + 5, 17, z0 + 5)] {
            k.soft(x, y, z, st(LANTERN, 1));
        }
    } else {
        k.ladder(up, z1, 7, top, S);
        k.room("barracks", (xw + 1, z0, xe, z1), 7, 12);
        k.paper((xw + 1, z0, xe, z1), 7, 10, PLASTER_CREAM);
        k.soft(cx - 2, 11, z0 + 3, st(LANTERN, 1));
    }
    k.prop(p::STOOL, cx as f32 - 1.0, top as f32 + 1.0, zf as f32 + 1.9, 2.0);
    k.prop(p::HAND_BELL, cx as f32 + 0.4, top as f32 + 1.0, zf as f32 + 1.4, 0.0);
    k.place("guardpost", (cx - edge + 1, zf + 1, cx + edge - 1, if big { iz - 1 } else { zb - 1 }), top + 1);
    // ---- in front: the way in, the stocks, the key
    for z in 0..zf {
        for x in 0..w {
            let q = (x - cx).abs();
            if q <= 1 { k.put(x, 0, z, COBBLE) } else if (x * 5 + z * 3) % 7 < 4 && q < hb { k.put(x, 0, z, PATH) }
        }
    }
    k.prop(p::PILLORY, cx as f32 - 3.8, 1.0, 2.6, 0.2);
    if big {
        k.prop(p::PILLORY, cx as f32 - 7.4, 1.0, 3.4, 3.8);
        k.prop(p::PILLORY, cx as f32 - 5.6, 1.0, 5.8, 0.1);
    }
    let (px, pz, ph) = if big { (cx + 12, 2, 14) } else { (cx + 8, 1, 11) };
    k.post(px, pz, 0, ph, OAK_LOG);
    k.fill((px - 3, ph, pz), (px, ph, pz), st(OAK_LOG, shape::BEAM_X));
    k.put(px - 1, ph - 1, pz, st(OAK_LOG, shape::STAIR_TOP + E as u16));
    k.put(px, ph + 1, pz, st(tile, shape::SLAB));
    k.put(px, ph - 6, pz - 1, st(LANTERN, 0));
    // (as it would be drawn: a ring, a stem, two teeth)
    let shape_of: &[&str] = if big { &[".xxx.", "x...x", "x...x", "x...x", ".xxx.", "..x..", "..x..", "..x..", "..xxx", "..x..", "..xx."] } else { &["xxx", "x.x", "xxx", ".x.", ".x.", ".xx", ".x.", ".xx"] };
    let mut key: Vec<([i16; 3], State)> = vec![([0, 0, 0], CHAIN)];
    for (row, l) in shape_of.iter().enumerate() {
        for (a, q) in l.chars().enumerate().filter(|q| q.1 == 'x') {
            let _ = q;
            key.push(([a as i16 - (l.len() / 2) as i16 + (l.len() % 2 == 0) as i16, -1 - row as i16, 0], st(brass, shape::PANEL + S as u16)));
        }
    }
    k.mover(v(px as f32 - 2.5, ph as f32 - 0.6, pz as f32 + 0.3), Motion::Swing { axis: 2, far: 0.07, every: 5.0, late: 0.3 }, key);
    if big {
        // ---- behind: a yard with a wall round it, dogs, straw men to run at; and the old lock-up, which had no window.
        // It is not used. The straw in it is fresh
        let (a0, a1, b1) = (1, w - 2, d - 2);
        k.floor((a0, zb + 1, a1, b1), 0, |x, z| if (x * 7 + z * 3) % 9 < 5 { PATH } else { COARSE_DIRT });
        for z in zb - 3..=b1 {
            for x in a0..=a1 {
                if (x == a0 || x == a1 || z == b1) || z == zb - 3 && (x - cx).abs() > hb {
                    k.fill((x, 0, z), (x, 3, z), FIELD_STONE);
                    k.put(x, 4, z, st(FIELD_STONE, shape::SLAB));
                }
            }
        }
        k.door(xw + 1, 1, zb, S, DOOR_PLANK);
        let (ox, oz) = (6.0, d as f32 - 7.0);
        k.disc(ox, oz, 3.6, 0, COBBLE);
        k.drum(ox, oz, 3.4, 1, 3, FIELD_STONE);
        k.dome(ox, 4, oz, 3.9, 4, FIELD_STONE, Some(st(FIELD_STONE, shape::POST)));
        k.gap((6, 1, d - 11), E, 1, 2);
        k.door(6, 1, d - 10, N, DOOR_PLANK);
        k.prop(p::COT, 6.5, 1.0, d as f32 - 5.8, 0.0);
        k.prop(p::BUCKET, 8.4, 1.0, d as f32 - 6.4, 0.0);
        k.place("cell", (5, d - 9, 7, d - 5), 1);
        for i in 0..3 {
            kennel(k, w - 13 + i * 4, d - 6, tile);
        }
        k.prop(p::WELL, cx as f32 + 1.0, 1.0, zb as f32 + 5.0, 0.0);
        k.prop(p::TARGET, a1 as f32 - 0.8, 1.0, zb as f32 + 2.2, 3.0);
        k.prop(p::TARGET, a1 as f32 - 0.8, 1.0, zb as f32 + 4.6, 3.0);
        k.prop(p::CART, cx as f32 - 5.0, 1.0, zb as f32 + 3.4, 0.6);
        k.prop(p::HAY_PILE, w as f32 - 2.8, 1.0, zb as f32 - 0.8, 0.0);
        lamp_post(k, cx + 5, 1, zb + 3);
        lamp_post(k, 10, 1, d - 8);
    } else {
        kennel(k, cx + 2, d - 4, tile);
        k.prop(p::LOG_PILE, cx as f32 - 3.0, 1.0, zb as f32 + 1.9, 0.0);
        k.prop(p::BARREL, cx as f32 - 5.6, 1.0, zb as f32 + 1.8, 0.0);
    }
    lamp_post(k, cx - 2, 1, 0);
    k.meadow((0, 0, w - 1, d - 1), 1, 0.12, &GRASSES);
    k.entry(cx, 0);
    k.storeys = storeys;
    k.far([cx - hb, 0, zf], [cx + hb + 1, top - 2, zb + 1], 0.0, frame, wood, true);
    k.far([cx - hb, top - 2, zf], [cx + hb + 1, top + 1, zb + 1], 0.3, tile, tile, false);
    k.far([cx - hb, top, iz - 1], [cx + hb + 1, top + 10, iz + 2], 0.0, STEEL, STEEL, false);
}

fn sheaf(k: &mut Work) {
    // there is a straw in it for everybody who lives here, and once a year they are drawn, all of them on one evening. Nobody
    // will say what the short one is for. One sits round it with one's back to the wall, and cannot see who is sitting opposite
    k.sheet(52, 5);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 27);
    let (fx, fz) = (cx as f32, cz as f32);
    let mid = v(fx + 0.5, 0.0, fz + 0.5);
    let rich = k.o.tier >= 3;
    let red = k.pick(&[DAMASK_RED, RED_LACQUER, SIDING_RED]);
    let ear = if rich { ROOF_GOLD } else { HAY };
    const F: i32 = 2;
    // ---- a square to stand in, a few steps, a terrace
    k.floor((0, 0, w - 1, 8), 0, |x, z| if (x - cx).abs() <= 2 { COBBLE } else if (x * 3 + z * 7) % 11 < 4 { FIELD_STONE } else { HERRING_BRICK });
    k.fill((1, 0, 9), (w - 2, F, 19), FIELD_STONE);
    k.floor((1, 9, w - 2, 19), F, |x, z| if (x + z) % 7 == 0 { FIELD_STONE } else { HERRING_BRICK });
    for x in 1..w - 1 {
        if (x - cx).abs() > 8 {
            k.put(x, F + 1, 9, if x % 4 == 0 { FIELD_STONE } else { st(FIELD_STONE, shape::WALL) });
            if x % 4 == 0 {
                let g = k.pick(&BLOOMS);
                k.put(x, F + 2, 9, if x % 8 == 0 { LANTERN } else { g });
            }
            if x % 4 == 0 && x % 8 != 0 {
                k.put(x, F + 1, 9, FLOWER_BOX);
            }
        }
    }
    k.flight((cx + 8, 1, 7), S, F, 17, STONE_BRICK, FIELD_STONE);
    // ---- a long house on either side of it, where it is written down
    k.family(if rich { 5 } else { 0 });
    k.s.roof = k.pick(&[ROOF_SCALE_RED, ROOF_BROWN, ROOF_RED]);
    for (a, b, down, up) in [(2, 12, "split:library/8,study/4", "split:dining/6,study/4,guestroom/4"), (w - 13, w - 3, "split:offices/6,offices/5", "split:offices/5,office/4,office/4")] {
        k.known(|k| {
            k.house(vec![Wing::new(a, 17, b, 37, 2, Roof::Steep)], vec![F, F + 5, F + 10], Front::House, down, up);
        });
    }
    // ---- the sheaf: spread at the foot, tied in the middle, and falling open at the top
    let girth = |y: f32| outline(&[(3.0, 12.4), (7.0, 11.0), (11.0, 8.6), (15.0, 6.5), (18.0, 5.7), (20.0, 5.8), (24.0, 8.0), (28.0, 10.6), (31.0, 11.0), (34.0, 9.2), (36.0, 6.0), (37.0, 3.0)], y);
    let turn = |x: i32, z: i32| (x as f32 - fx).atan2(fz - z as f32) / TAU;
    let far = |x: i32, z: i32| (x as f32 - fx).hypot(z as f32 - fz);
    k.disc(fx, fz, 13.6, 0, FIELD_STONE);
    k.disc(fx, fz, 13.6, 1, FIELD_STONE);
    k.disc(fx, fz, 13.0, F, FIELD_STONE);
    let inside = |x: i32, y: i32, z: i32| {
        let fold = (turn(x, z) * TAU * 20.0).cos();
        y > F && far(x, z) <= girth(y as f32) + fold * if y > 24 { 0.9 } else { 0.45 }
    };
    k.hull((cx - 14, F + 1, cz - 14), (cx + 14, 37, cz + 14), inside, |x, y, z| {
        let i = (turn(x, z) * 60.0).floor() as i32;
        if y > 29 && (i + y) % 3 != 0 { ear } else { [THATCH, HAY, THATCH, REED_MAT, HAY][i.rem_euclid(5) as usize] }
    });
    k.level((cx - 13, cz - 13, cx + 13, cz + 13), F, HERRING_OAK);
    k.disc(fx, fz, 10.6, F, HERRING_OAK);
    // the ears of it, hanging out all round, and a few in the middle that still stand up
    for i in 0..22 {
        let a = (i as f32 + 0.5) / 22.0;
        let up = 30.0 + k.r.range(-0.6, 2.2);
        let long = k.r.range(13.6, 15.4);
        let at = |r: f32, y: f32| { let (x, z) = out(mid.x, mid.z, a, r); v(x, y, z) };
        let sway = i % 5 == 2;
        let stalk = [(at(8.4, 27.5), 0.7), (at(11.2, up), 0.65), (at(13.0, up + 0.4), 0.65)];
        let grain = [(at(13.0, up + 0.4), 0.9), (at(long, up - 1.6), 1.35), (at(long + 0.9, up - 4.6), 1.1), (at(long + 0.8, up - 6.4), 0.35)];
        let s: Vec<Lump> = lumps(&stalk, HAY).collect();
        k.model(&s, 0.2);
        if sway {
            let hub = at(13.0, up + 0.4).floor() + 0.5;
            let g: Vec<Lump> = lumps(&grain.map(|(p, r)| (p - hub, r)), ear).collect();
            let (sn, cs) = (a * TAU).sin_cos();
            k.mover(hub, Motion::Swing { axis: if cs.abs() > sn.abs() { 0 } else { 2 }, far: 0.1, every: 5.0 + i as f32 * 0.13, late: a }, cast_model(&g, 0.3));
        } else {
            let g: Vec<Lump> = lumps(&grain, ear).collect();
            k.model(&g, 0.3);
        }
    }
    for i in 0..7 {
        let a = i as f32 / 7.0 + 0.03;
        let r = if i == 0 { 0.6 } else { k.r.range(3.0, 5.2) };
        let (x, z) = out(mid.x, mid.z, a, r);
        let (x1, z1) = out(mid.x, mid.z, a, r * 1.35);
        let y = k.r.range(39.0, 42.0) + if i == 0 { 2.0 } else { 0.0 };
        let g: Vec<Lump> = lumps(&[(v(x, 33.0, z), 0.8), (v(x, y - 5.0, z), 0.7), (v(x1, y - 2.6, z1), 1.25), (v(x1, y, z1), 0.5)], ear).collect();
        k.model(&g, 0.3);
    }
    // ---- round the middle of it a ribbon, a gallery under the ribbon, and a bow over the door on to the gallery
    let deck = 14;
    k.disc(fx, fz, 6.6, deck, OAK);
    k.ring(fx, fz, 5.6, 9.4, deck, OAK);
    k.ring(fx, fz, 8.6, 9.4, deck, DARK_LOG);
    for i in 0..60 {
        let (x, z) = spot(fx, fz, i as f32 / 60.0, 9.2);
        k.soft(x, deck + 1, z, st(OAK, shape::FENCE));
    }
    for i in 0..12 {
        let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 12.0, 8.6);
        let low = (F..deck).rev().find(|y| !k.free(x, *y, z)).unwrap_or(F);
        k.post(x, z, low + 1, deck - 1, OAK_LOG);
        k.put(x, deck + 1, z, st(OAK_LOG, shape::POST));
        if i % 2 == 0 {
            k.put(x, deck + 2, z, LANTERN);
        }
    }
    for y in 17..=19 {
        k.ring(fx, fz, 5.0, 6.9, y, red);
    }
    let zz = mid.z - 7.8;
    let mut bow: Vec<Lump> = vec![Lump::egg(v(mid.x, 18.2, zz), v(1.5, 1.7, 1.2), red)];
    for q in [-1.0f32, 1.0] {
        let p = |a: f32, y: f32, o: f32| v(mid.x + q * a, y, zz - o);
        bow.extend(lumps(&[(p(0.4, 18.2, 0.0), 0.6), (p(3.0, 21.2, 0.3), 0.85), (p(6.0, 21.6, 0.3), 0.95), (p(7.0, 19.0, 0.2), 0.9), (p(5.0, 16.9, 0.1), 0.8), (p(2.0, 17.4, 0.0), 0.7), (p(0.4, 18.2, 0.0), 0.6)], red));
        bow.extend(lumps(&[(p(0.8, 17.6, 0.2), 0.6), (p(2.6, 16.8, 1.6), 0.7), (p(3.2, 15.8, 2.6), 0.7)], red));
        let tail: Vec<Lump> = lumps(&[(v(0.0, 0.0, 0.0), 0.7), (v(q * 0.8, -3.0, -0.1), 0.8), (v(q * 0.5, -6.0, 0.0), 0.85), (v(q * 1.2, -7.6, 0.0), 0.6)], red).collect();
        k.mover(p(3.2, 15.5, 2.7), Motion::Swing { axis: 0, far: 0.07, every: 4.6 + q, late: 0.0 }, cast_model(&tail, 0.2));
    }
    k.model(&bow, 0.2);
    // ---- the way in, between the stalks: a porch, and the arms of the place over it
    let front = cz - 12;
    for z in front - 1..=front + 4 {
        for x in cx - 2..=cx + 2 {
            k.fill((x, F + 1, z), (x, F + if (x - cx).abs() == 2 { 4 } else { 5 }, z), AIR);
        }
        for q in [-3, 3] {
            k.fill((cx + q, F + 1, z), (cx + q, F + 5, z), DARK_LOG);
        }
        k.fill((cx - 3, F + 6, z), (cx + 3, F + 6, z), DARK_LOG);
    }
    for x in cx - 1..=cx + 1 {
        k.door(x, F + 1, front + 1, N, DOOR_OAK);
        k.put(x, F + 3, front + 1, GLASS_AMBER);
        k.put(x, F + 4, front + 1, GLASS_AMBER);
        k.put(x, F + 5, front + 1, DARK_LOG);
    }
    for q in [-2, 2] {
        k.fill((cx + q, F + 1, front + 1), (cx + q, F + 5, front + 1), DARK_LOG);
    }
    for x in [cx - 5, cx + 5] {
        k.fill((x, F + 1, front - 3), (x, F + 6, front - 3), OAK_LOG);
        k.put(x, F + 5, front - 4, st(LANTERN, 0));
    }
    k.fill((cx - 5, F + 6, front - 3), (cx + 5, F + 6, front - 3), OAK_LOG);
    gable(k, (cx - 6, front - 4, cx + 6, front + 2), F as f32 + 6.5, false, k.s.roof);
    // ---- under it: the straws in the middle, a stair round the straws, and round the stair everybody
    for y in F + 1..=23 {
        k.disc(fx, fz, 1.5, y, if y % 6 == 0 { ROPE_BALE } else { HAY });
    }
    k.disc(fx, fz, 7.0, 23, OAK);
    k.snail((fx, fz), (1.9, 3.5), (F, deck), 0.12, 8.0, OAK, MASHRAB);
    k.snail((fx, fz), (1.9, 3.5), (deck, 23), 0.7, 8.0, OAK, MASHRAB);
    let y = F as f32 + 1.0;
    let chair = if rich { p::CARVED_CHAIR } else { p::CHAIR };
    for i in 0..11 {
        let a = 0.12 + i as f32 / 10.0 * 0.76;
        let (x, z) = out(mid.x, mid.z, a, 6.7);
        k.prop(p::LONG_TABLE, x, y, z, a * 4.0);
        let t = [p::LEDGER, p::TANKARD, p::CANDLES, p::LETTER, p::BREAD, p::CANDLES][i % 6];
        k.prop(t, x, y + 25.0 / 32.0, z, a * 4.0);
    }
    for i in 0..20 {
        let a = 0.115 + i as f32 / 19.0 * 0.77;
        let (x, z) = out(mid.x, mid.z, a, 8.1);
        k.prop(chair, x, y, z, (a + 0.5) * 4.0);
    }
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0;
        let (x, z) = spot(fx, fz, a, 5.4);
        let top = (F + 5..deck).find(|y| !k.free(x, *y, z)).unwrap_or(deck);
        k.hang(x, top - 1, z, (top - 9).max(1), st(LANTERN, 1));
        let (x, z) = out(mid.x, mid.z, a, 10.2);
        k.prop(p::BANNER, x, y + 2.4, z, (a + 0.5) * 4.0);
    }
    k.bench(ST_DESK, cx - 4, F + 1, cz - 8, E);
    k.focus(cx, F + 1, cz - 5, S);
    k.place("council", (cx - 8, cz - 8, cx + 8, cz + 8), F + 1);
    for q in [-1, 1] {
        // through the stalks into the long houses
        let x0 = cx + q * 12;
        for a in 0..=3 {
            k.fill((x0 - q * a, F + 1, cz - 1), (x0 - q * a, F + 3, cz + 1), AIR);
        }
        k.fill((x0, F + 1, cz - 1), (x0, F + 4, cz + 1), DARK_LOG);
        k.door(x0, F + 1, cz, if q > 0 { E } else { W }, DOOR_OAK);
        for s in 1..=2 {
            for y in F + 1..=F + 2 {
                if !k.free(x0 + q * s, y, cz) { k.put(x0 + q * s, y, cz, AIR) }
            }
        }
    }
    // ---- out on to the gallery, and over it the loft, where the straws are that have been drawn
    k.fill((cx, deck + 1, cz - 8), (cx, deck + 2, cz - 4), AIR);
    k.door(cx, deck + 1, cz - 6, N, DOOR_RED);
    k.focus(cx, deck + 1, cz - 9, N);
    k.fill((cx - 2, deck + 4, cz + 3), (cx - 2, deck + 4, cz + 3), st(LANTERN, 1));
    for i in 0..14 {
        let a = (i as f32 + 0.5) / 14.0;
        let (x, z) = spot(fx, fz, a, 6.2);
        k.fill((x, 24, z), (x, 26, z), if i % 3 == 0 { HAY } else { BOOKSHELF });
    }
    k.bench(ST_DESK, cx, 24, cz + 5, N);
    k.prop(p::BASKET, fx - 3.6, 24.0, fz + 2.2, 0.0);
    k.prop(p::BASKET, fx + 4.6, 24.0, fz - 1.2, 0.0);
    k.hang(cx + 4, 34, cz, 6, st(LANTERN, 1));
    k.hang(cx - 4, 34, cz, 6, st(LANTERN, 1));
    k.place("library", (cx - 5, cz - 5, cx + 5, cz + 5), 24);
    // ---- behind it a garden, with a bed in it for each of the year's
    k.floor((14, cz + 14, w - 15, d - 2), 0, |x, z| if (x - cx).abs() <= 1 { PATH } else if (z + x / 6) % 3 == 0 { FARMLAND } else { GRASS });
    k.meadow((14, cz + 14, w - 15, d - 2), 1, 0.35, &[WHEAT, POPPY, CORNFLOWER, DAISY]);
    for x in [cx - 11, cx + 11] {
        k.prop(p::FLAG, x as f32 + 0.5, 1.0, 4.5, 0.0);
        k.prop(p::BENCH, x as f32 + if x < cx { -4.0 } else { 5.0 }, 1.0, 5.6, 0.0);
    }
    for x in [cx - 5, cx + 5, 3, w - 4] {
        lamp_post(k, x, 1, 1);
    }
    k.bench(ST_BOARD, cx - 7, F + 1, 11, N);
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([cx - 12, 0, cz - 12], [cx + 13, 16, cz + 13], 0.5, THATCH, HAY, false);
    k.far([cx - 6, 14, cz - 6], [cx + 7, 22, cz + 7], 0.0, THATCH, red, false);
    k.far([cx - 11, 22, cz - 11], [cx + 12, 36, cz + 12], 0.1, HAY, ear, false);
}
