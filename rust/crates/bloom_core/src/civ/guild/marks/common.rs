//! What everybody has.
//!
//! A wall with soldiers behind it is the same idea wherever one goes, and so is a place to sell onions, and so is a field full of tents. Each people builds it in
//! its own way all the same: the towers, the roofs, the flags are theirs (`tongue`), only the drawing is not.

use super::*;
use crate::civ::arch::*;
use crate::civ::guild::grand::{middle, raise, Grand, Ground, Lid, Part, Sheet};
use crate::civ::guild::skin::Skin;
use crate::civ::guild::Build;
use crate::civ::own::kit::v;
use crate::civ::style::*;
use crate::rng::hash01;
use Ground::*;
use Lid::*;
use Part::*;

marks! { super::ossu::END, super::ANYBODY;
    FORT "fortress" Civic (132, 122) 7 (0, 4) Grand 6 "one:barracks" "", "captain*3,soldier*26,guard*16,cook*5,smith*3,groom*4,medic*2,clerk*2", BARRACKS (100, 2600) Middle fort;
    STOCKADE "stockade" Civic (82, 76) 4 (0, 4) Grand 5 "one:barracks" "", "captain,soldier*12,guard*6,cook*2,smith,groom*2", BARRACKS (70, 900) Outer stockade;
    MARKET_PLACE "market place" Shop (32, 28) 1 (0, 4) Open 4 "one:market" "", "seller*9,porter*2", MARKET_HALL (40, 700) Centre market_place;
    ENCAMPMENT "encampment" Home (92, 84) 1 (0, 3) Open 3 "one:camp" "", "captain,guard*3,cook*2,hunter*3,herder*2", LODGING (26, 900) Centre encampment;
    TENT_LINES "lines of tents" Home (54, 44) 1 (0, 2) Open 3 "one:camp" "", "cook", LODGING (30, 260) Middle tent_lines;
    WAGON_PARK "wagon park" Craft (58, 46) 1 (0, 3) Open 4 "one:smithy" "", "smith,groom*3,porter*3", WAREHOUSE (34, 600) Outer wagon_park;
}

const FORT_G: Grand = Grand {
    sheets: &[
        Sheet { cols: &[20, 26, 18, 26, 20], rows: &[18, 28, 20, 26, 18], plan: &["TWGWT", "W...W", "W.K.W", "S...B", "TWWWT"] },
        Sheet { cols: &[20, 26, 18, 26, 20], rows: &[18, 26, 24, 24, 18], plan: &["TWGWT", "W...W", "B.MMW", "S...W", "TWWWT"] },
    ],
    parts: &[
        ('T', Tower(5, "one:armoury", "hall:hall;barracks+office", Teeth)),
        ('W', Rooms(3, "hall:hall;armoury+store+smithy+ward+offices", "hall:hall;barracks+office+bath", Teeth)),
        ('G', Gate(4, "one:guardpost", Teeth)),
        ('K', Tower(7, "one:council", "hall:hall;office+bedroom+library+study", Teeth)),
        ('M', Tower(6, "one:council", "hall:hall;office+bedroom+library+study", Teeth)),
        ('S', Rooms(2, "one:stable", "hall:hall;barracks+store", Teeth)),
        ('B', Rooms(2, "one:messhall", "hall:hall;barracks+office", Teeth)),
        ('.', Court(Parade)),
    ],
    high: (1, 5, 4),
    way: None,
};
fn fort(k: &mut Work) {
    raise(k, &FORT_G, &|b, l| {
        modern_walls(b, l);
        let g = l.of('G');
        for z in [g.1 + 3, g.3 - 3] { b.portcullis(middle(g).0, 4, 1, 5, z); }
        for q in l.each('T') { let (x, z) = middle(q); b.searchlight((x, b.level(5) + 2, z)); }
        for s in [-12, 12] { b.pole(middle(g).0 + s, (g.1 - 3).max(1), 14); }
        // guns on the wall over the gate, and in the yard the ones that are being mended
        let y = b.level(3) + 1;
        for w in l.each('W') { if w.1 == l.all.1 { for x in (w.0 + 5..w.2 - 3).step_by(8) { gun(b, (x, y, w.1 + 1)); } } }
        if let Some(q) = l.each('.').first().copied() { for x in (q.0 + 4..q.2 - 3).step_by(7).take(3) { gun(b, (x, 1, q.1 + 5)); } }
    });
}
/// A gun on its carriage, looking out.
fn gun(b: &mut Build, (x, y, z): (i32, i32, i32)) {
    for a in -1..3 { b.k.put(x, y + 1, z + a, st(IRON, shape::BEAM_Z)); }
    b.k.put(x, y, z + 1, DARK_OAK);
    for s in [-1, 1] { b.k.soft(x + s, y, z + 1, st(DARK_OAK, shape::PANEL + if s < 0 { E } else { W } as u16)); }
}
/// Those who build with glass do not build this with glass.
fn modern_walls(b: &mut Build, l: &crate::civ::guild::grand::Laid) {
    let raw = match b.k.o.culture { METRO => Skin::Net { frame: BOARD_CONCRETE, glass: GLASS_DARK }, KURO => Skin::Plant { wall: GREEBLE_DARK }, _ => return };
    for (c, n) in [('T', 5), ('W', 3), ('G', 4), ('K', 7), ('M', 6), ('S', 2), ('B', 2)] { for q in l.each(c) { b.clothe(q, 0, n, raw); } }
}

const STOCKADE_G: Grand = Grand {
    sheets: &[Sheet { cols: &[14, 18, 12, 18, 14], rows: &[13, 30, 14, 12], plan: &["TWGWT", "W...W", "S...B", "TWWWT"] }, Sheet { cols: &[14, 18, 12, 18, 14], rows: &[13, 16, 24, 16], plan: &["TWGWT", "S...B", "W...W", "TWKWT"] }],
    parts: &[
        ('T', Tower(4, "one:guardpost", "one:guardpost", Cap)),
        ('W', Rooms(2, "hall:hall;armoury+store+smithy+office", "hall:hall;barracks+bath", Own)),
        ('G', Gate(3, "one:guardpost", Cap)),
        ('K', Tower(5, "one:council", "hall:hall;office+bedroom+study", Cap)),
        ('S', Rooms(1, "one:stable", "", Own)),
        ('B', Rooms(1, "one:messhall", "", Own)),
        ('.', Court(Parade)),
    ],
    high: (0, 4, 3),
    way: None,
};
fn stockade(k: &mut Work) {
    raise(k, &STOCKADE_G, &|b, l| {
        let g = l.of('G');
        b.portcullis(middle(g).0, 4, 1, 4, g.1 + 3);
        let t = l.of('T');
        b.searchlight((middle(t).0, b.level(4) - 2, t.1 - 2));
        for s in [-9, 9] { b.pole(middle(g).0 + s, (g.1 - 2).max(1), 10); }
        // stakes before the wall, as sharp as they ever were
        for x in l.all.0..=l.all.2 { if (x - middle(g).0).abs() > 6 && x % 2 == 0 { b.k.soft(x, 1, l.all.1 - 2, st(SPRUCE_LOG, shape::THIN)); b.k.soft(x, 2, l.all.1 - 2, st(SPRUCE_LOG, shape::THIN)); } }
    });
}

/// Rows of tables under striped cloth, a lane between every two rows, and in the middle of it whoever shouts loudest.
fn market_place(k: &mut Work) {
    k.sheet(12, 3);
    let (w, d) = (k.w, k.d);
    let (pave, line, frame) = match k.o.culture { HEARTH => (COBBLE, PAVER_WARM, SPRUCE), CROWN => (PLAZA, CURB, DARK_OAK), METRO => (PAVER, PAVER_DARK, STEEL_DARK), KURO => (PAVER_DARK, CONCRETE, STEEL_DARK), GRAU => (STONE_BRICK, COBBLE, DARK_OAK), YUKI => (HERRING_STONE, STONE_BRICK, CHERRY), DEEP => (PAVER_DARK, TREAD_PLATE, IRON), SALT => (GREY_WOOD, DRIFTWOOD, SPRUCE), _ => (SANDSTONE_BRICK, TILE_TERRACOTTA, PALM_LOG) };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if x % 7 == 0 || z % 7 == 0 { line } else { pave });
    let cloth = [AWNING_RED, AWNING_INDIGO, AWNING_OCHRE, AWNING_GREEN];
    let goods = [p::BASKET, p::CRATE_S, p::SACK, p::BARREL, p::CART];
    let mut i = k.r.below(4);
    for z in (2..d - 5).step_by(7) {
        for x in (2..w - 6).step_by(7) {
            // (a cross in the middle stays open)
            if (x + 2 - w / 2).abs() < 3 { continue }
            i += 1;
            for (a, b) in [(0, 0), (4, 0), (0, 3), (4, 3)] { for y in 1..=2 + (b > 0) as i32 { k.put(x + a, y, z + b, st(frame, shape::POST)); } }
            for a in -1..=5 { for b in -1..=4 { k.put(x + a, if b < 1 { 3 } else { 4 }, z + b, st(if a % 2 == 0 { cloth[i % 4] } else { SAILCLOTH }, if b == 1 { shape::SLAB } else if b < 1 { shape::SLAB_TOP } else { shape::SLAB })); } }
            k.bench(ST_STALL, x + 2, 1, z, N);
            for a in [1, 3] { k.put(x + a, 1, z, st(frame, shape::CUBE)); }
            let n = k.r.below(3);
            for (c, a) in [(0, 1), (1, 3)] { k.prop(goods[(n + c) % goods.len()], (x + a) as f32 + 0.5, 1.0, z as f32 + 2.5, 0.0); }
        }
    }
    let (cx, cz) = (w / 2, d / 2);
    for y in 1..=5 { k.put(cx, y, cz, st(frame, if y < 5 { shape::WALL } else { shape::CUBE })); }
    for (s, (a, b)) in DIR.iter().enumerate() { k.put(cx + a, 5, cz + b, st(LANTERN, shape::CUBE)); k.prop(p::BENCH, (cx + a * 2) as f32 + 0.5, 1.0, (cz + b * 2) as f32 + 0.5, s as f32); }
    for (a, b) in [(1, 1), (w - 2, 1), (1, d - 2), (w - 2, d - 2)] { k.prop(p::STREET_LAMP, a as f32 + 0.5, 1.0, b as f32 + 0.5, 0.0); }
    k.place("market", (1, 1, w - 2, d - 2), 1);
    k.sign(cx, 6, cz, N);
    k.entry(cx, 0);
    k.far([1, 0, 1], [w - 1, 4, d - 1], 0.0, AWNING_RED, SAILCLOTH, false);
}

// ---------------------------------------------------------------- under cloth

/// What their tents are made of: cloth, a second cloth, poles, and whether they are round.
fn cloth(c: u8) -> (Id, Id, Id, bool) {
    match c { HEARTH => (SAILCLOTH, AWNING_GREEN, SPRUCE, false), CROWN => (AWNING_RED, SAILCLOTH, DARK_OAK, false), METRO => (CORRUGATED, CLAD_BLUE, STEEL_DARK, false), KURO => (BATTEN_TAR, AWNING_INDIGO, STEEL_DARK, false), GRAU => (TARRED, AWNING_RED, DARK_OAK, false), YUKI => (SAILCLOTH, AWNING_RED, CHERRY, true), DEEP => (CORRUGATED_RUST, CORRUGATED, IRON, false), SALT => (SAILCLOTH, TARRED, SPRUCE, false), _ => (AWNING_OCHRE, SAILCLOTH, PALM_LOG, true) }
}
/// A tent one can stand up in: so wide, so deep, its door to one side. Beds along its walls, a lamp, what somebody owns.
fn tent(k: &mut Work, (x0, z0): (i32, i32), (w, d): (i32, i32), dir: usize, beds: i32) {
    let (a, b, pole, round) = cloth(k.o.culture);
    let (x1, z1) = (x0 + w - 1, z0 + d - 1);
    let along_x = dir % 2 == 1;
    let (cx, cz) = ((x0 + x1) as f32 * 0.5, (z0 + z1) as f32 * 0.5);
    let high = |x: i32, z: i32| -> Option<i32> {
        if round { let q = ((x as f32 - cx) / (w as f32 * 0.5)).hypot((z as f32 - cz) / (d as f32 * 0.5)); return (q <= 1.05).then_some(if q > 0.78 { 2 } else { 2 + ((1.0 - q) * w.min(d) as f32 * 0.52) as i32 + 1 }) }
        let (u, half) = if along_x { ((z as f32 - cz).abs(), d as f32 * 0.5) } else { ((x as f32 - cx).abs(), w as f32 * 0.5) };
        Some(1 + ((half - u) * 1.05) as i32)
    };
    for z in z0..=z1 { for x in x0..=x1 {
        let Some(h) = high(x, z) else { continue };
        let edge = DIR.iter().any(|(p, q)| { let (x, z) = (x + p, z + q); x < x0 || x > x1 || z < z0 || z > z1 || high(x, z).is_none() });
        let side = if along_x { z == z0 || z == z1 } else { x == x0 || x == x1 };
        let m = if (if along_x { x - x0 } else { z - z0 }) % 4 == 3 { b } else { a };
        k.put(x, 0, z, if edge { COARSE_DIRT } else { REED_MAT });
        for y in 1..=h.max(2) { let skin = y >= h || edge && (round || side || y <= h); k.put(x, y, z, if skin { st(m, if y == h && !edge { shape::CUBE } else { shape::CUBE }) } else { AIR }); }
    } }
    // the way in, a flap to either side of it
    let (fx, fz) = DIR[dir];
    let (mx, mz) = (((x0 + x1) / 2), ((z0 + z1) / 2));
    let (ex, ez) = (if fx > 0 { x1 } else if fx < 0 { x0 } else { mx }, if fz > 0 { z1 } else if fz < 0 { z0 } else { mz });
    for s in -1..=1 { for y in 1..=3 { let (x, z) = (ex + fz.abs() * s, ez + fx.abs() * s); if s == 0 { k.put(x, y, z, if y < 3 { AIR } else { b }); } } }
    for y in 1..=(w.min(d) / 2 + 2) { k.soft(mx, y, mz, st(pole, shape::POST)); }
    k.soft(mx, 3, mz + 1, st(LANTERN, shape::CUBE));
    // beds: heads to the cloth
    for i in 0..beds {
        let (s, t) = (i % 2, i / 2);
        let (x, z) = if along_x { (x0 as f32 + 2.5 + t as f32 * 2.0, if s == 0 { z0 as f32 + 2.4 } else { z1 as f32 - 1.4 }) } else { (if s == 0 { x0 as f32 + 2.4 } else { x1 as f32 - 1.4 }, z0 as f32 + 2.5 + t as f32 * 2.0) };
        k.prop(if k.o.tier < 2 { p::BEDROLL } else { p::COT }, x, 1.0, z, if along_x { if s == 0 { 0.0 } else { 2.0 } } else if s == 0 { 3.0 } else { 1.0 });
    }
    let junk = [p::SACK, p::CRATE_S, p::BUCKET, p::BASKET][k.r.below(4)];
    k.prop(junk, mx as f32 + 1.6, 1.0, mz as f32 - 0.4, 1.0);
}
/// A fire with seats round it, and something hanging over it.
fn hearth_fire(k: &mut Work, x: i32, z: i32, r: i32) {
    for a in -r..=r { for c in -r..=r { let q = (a as f32).hypot(c as f32); if q < r as f32 + 0.3 { k.put(x + a, 0, z + c, if q < 1.6 { GRAVEL } else { COARSE_DIRT }); } } }
    k.prop(p::CAMPFIRE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    k.smoke(x, 2, z);
    for s in 0..6 { let t = s as f32 / 6.0 * std::f32::consts::TAU + 0.3; k.prop(p::LOG_SEAT, x as f32 + 0.5 + t.cos() * (r as f32 - 0.6), 1.0, z as f32 + 0.5 + t.sin() * (r as f32 - 0.6), ((s * 4 / 6 + 1) % 4) as f32); }
}
/// A platform on four posts with a roof on it, a ladder, and somebody who ought to be awake.
fn watch_tower(k: &mut Work, x: i32, z: i32, high: i32) {
    let (a, _, pole, _) = cloth(k.o.culture);
    for (p, q) in [(0, 0), (4, 0), (0, 4), (4, 4)] { for y in 1..high + 4 { k.put(x + p, y, z + q, st(pole, shape::WALL)); } }
    for y in (4..high).step_by(5) { for i in 1..4 { k.put(x + i, y, z, st(pole, shape::BEAM_X)); k.put(x + i, y, z + 4, st(pole, shape::BEAM_X)); k.put(x, y, z + i, st(pole, shape::BEAM_Z)); k.put(x + 4, y, z + i, st(pole, shape::BEAM_Z)); } }
    for p in 0..5 { for q in 0..5 { k.put(x + p, high, z + q, GREY_WOOD); if p == 0 || p == 4 || q == 0 || q == 4 { k.put(x + p, high + 1, z + q, st(pole, shape::FENCE)); } k.put(x + p, high + 4, z + q, st(a, shape::SLAB)); } }
    k.ladder(x + 2, z + 1, 1, high, N);
    k.put(x + 2, high + 1, z + 1, AIR);
    k.put(x + 3, high + 3, z + 3, LANTERN);
}
/// A cart with a cover, its shafts on the ground.
fn caravan(k: &mut Work, (x, z): (i32, i32), along_x: bool) {
    let (a, b, pole, _) = cloth(k.o.culture);
    for i in 0..7 { for c in 0..4 {
        let (px, pz) = if along_x { (x + i, z + c) } else { (x + c, z + i) };
        k.put(px, 2, pz, GREY_WOOD);
        let side = c == 0 || c == 3;
        if side { k.put(px, 3, pz, st(SPRUCE, shape::CUBE)); k.put(px, 4, pz, if i % 2 == 0 { a } else { b }); if i == 1 || i == 5 { k.put(px, 1, pz, st(SPRUCE_LOG, shape::WALL)); } } else { k.put(px, 3, pz, if i == 6 { st(SPRUCE, shape::CUBE) } else if (i + c) % 3 == 0 { CRATE } else { AIR }); k.put(px, 5, pz, if i % 2 == 0 { a } else { b }); }
    } }
    for i in 1..4 { for c in [1, 2] { let (px, pz) = if along_x { (x - i, z + c) } else { (x + c, z - i) }; k.soft(px, if i < 2 { 2 } else { 1 }, pz, st(pole, if along_x { shape::BEAM_X } else { shape::BEAM_Z })); } }
}
fn trodden(k: &mut Work) {
    let (w, d) = (k.w, k.d);
    let s = k.o.seed;
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| { let r = hash01(s, &[x as i64, z as i64]); let e = x.min(w - 1 - x).min(z).min(d - 1 - z); if e < 4 && r < 0.6 { GRASS } else if r < 0.18 { MUD } else if r < 0.5 { PATH } else { COARSE_DIRT } });
}

/// Somebody has stopped here, with everything they own and everybody they know. The wagons stand round the outside, as they always have; whoever
/// gives the orders has the largest tent, and can see the gate from it.
fn encampment(k: &mut Work) {
    k.sheet(24, 3);
    trodden(k);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d / 2);
    let (_, _, pole, _) = cloth(k.o.culture);
    // a fence of stakes where there are no wagons, and a gate
    for x in 2..w - 2 { for z in [2, d - 3] { if z == 2 && (x - cx).abs() < 5 { continue } for y in 1..=2 { k.put(x, y, z, st(SPRUCE_LOG, if (x + y) % 3 == 0 { shape::WALL } else { shape::FENCE })); } } }
    for z in 2..d - 2 { for x in [2, w - 3] { for y in 1..=2 { k.put(x, y, z, st(SPRUCE_LOG, if (z + y) % 3 == 0 { shape::WALL } else { shape::FENCE })); } } }
    for s in [-5, 5] { k.post(cx + s, 2, 1, 5, st(pole, shape::WALL)); }
    for a in -5..=5 { k.put(cx + a, 6, 2, st(pole, shape::BEAM_X)); }
    k.put(cx, 5, 2, LANTERN);
    for (x, z) in [(cx - 13, 4), (cx + 9, 4)] { watch_tower(k, x, z, 9); }
    for (x, z) in [(5, d - 9), (w - 10, d - 9)] { watch_tower(k, x, z, 11); }
    // the great fire, and the great tent behind it
    hearth_fire(k, cx, cz - 2, 6);
    tent(k, (cx - 8, cz + 9), (17, 15), N, 6);
    k.bench(ST_DESK, cx - 4, 1, cz + 20, N);
    // tents in a ring, every one with its back to the night
    for (x, z, dir) in [(8, 14, E), (8, 27, E), (8, 40, E), (w - 18, 14, W), (w - 18, 27, W), (w - 18, 40, W), (22, 12, S), (w - 32, 12, S)] { let (tw, td) = if dir % 2 == 1 { (10, 9) } else { (9, 10) }; tent(k, (x, z), (tw, td), dir, 4); }
    for (x, z, dir) in [(10, 54, E), (w - 20, 54, W)] { tent(k, (x, z), (10, 9), dir, 4); }
    for (x, z) in [(26, cz + 2), (w - 27, cz + 2)] { hearth_fire(k, x, z, 3); }
    // the wagons, the beasts, and what there is to eat
    for (i, x) in (24..w - 24).step_by(12).enumerate() { if (x - cx).abs() > 10 || i % 2 == 0 { caravan(k, (x, d - 9), true); } }
    let pen = (w - 26, d - 30, w - 8, d - 14);
    for x in pen.0..=pen.2 { for z in [pen.1, pen.3] { if x != pen.0 + 4 { k.put(x, 1, z, st(SPRUCE, shape::FENCE)); } } }
    for z in pen.1..=pen.3 { for x in [pen.0, pen.2] { k.put(x, 1, z, st(SPRUCE, shape::FENCE)); } }
    for (a, b) in [(3, 3), (9, 5), (14, 9)] { k.put(pen.0 + a, 1, pen.1 + b, HAY); }
    k.bench(ST_TROUGH, pen.0 + 6, 1, pen.3 - 1, N);
    for (i, (x, z)) in [(20, d - 26), (23, d - 24), (20, d - 22), (24, d - 21)].into_iter().enumerate() { k.prop([p::BARREL, p::CRATE_S, p::SACK, p::BASKET][i], x as f32, 1.0, z as f32, 0.0); }
    k.bench(ST_STOVE, 28, 1, d - 24, N);
    k.bench(ST_WORKBENCH, 32, 1, d - 24, N);
    for a in 0..3 { k.prop(p::TARGET, (cx + 18 + a * 3) as f32, 1.0, 9.5, 0.0); }
    k.place("camp", (4, 4, w - 5, d - 5), 1);
    k.sign(cx, 4, 2, N);
    k.entry(cx, 0);
    k.far([6, 0, 12], [w - 6, 6, d - 12], 0.2, cloth(k.o.culture).0, cloth(k.o.culture).1, false);
}

fn tent_lines(k: &mut Work) {
    k.sheet(14, 3);
    trodden(k);
    let (w, d) = (k.w, k.d);
    for (r, z) in (3..d - 10).step_by(20).enumerate() { for x in (3..w - 10).step_by(12) { let low = r % 2 == 1; tent(k, (x, z + if low { 2 } else { 0 }), (9, 9), if low { N } else { S }, 4); } }
    for z in (16..d - 4).step_by(20) { for x in (9..w - 6).step_by(18) { hearth_fire(k, x, z, 2); } }
    k.bench(ST_STOVE, w - 5, 1, d / 2, W);
    k.prop(p::BARREL, w as f32 - 4.5, 1.0, d as f32 / 2.0 + 2.0, 0.0);
    k.place("camp", (2, 2, w - 3, d - 3), 1);
    k.sign(w / 2, 3, 1, N);
    k.entry(w / 2, 0);
    k.far([3, 0, 3], [w - 3, 6, d - 3], 0.2, cloth(k.o.culture).0, cloth(k.o.culture).1, false);
}

/// Where carts are mended: a roof on posts with a fire under it, wheels against the wall, and a dozen wagons that will go again tomorrow.
fn wagon_park(k: &mut Work) {
    k.sheet(16, 3);
    trodden(k);
    let (w, d) = (k.w, k.d);
    let (a, _, pole, _) = cloth(k.o.culture);
    let q = (4, d - 15, w - 5, d - 4);
    for x in (q.0..=q.2).step_by(7) { for z in [q.1, q.3] { k.post(x, z, 1, 5, st(pole, shape::WALL)); } }
    for x in q.0 - 1..=q.2 + 1 { for z in q.1 - 1..=q.3 + 1 { let e = (z - q.1 + 1).min(q.3 + 1 - z); k.put(x, 6 + e / 3, z, st(a, if e % 3 == 0 { shape::SLAB } else { shape::CUBE })); } }
    for x in q.0..=q.2 { for y in 1..=3 { k.put(x, y, q.3, st(GREY_WOOD, shape::CUBE)); } }
    for z in q.1 + 1..q.3 { for x in q.0..=q.2 { k.put(x, 0, z, COBBLE); } }
    for (i, x) in (q.0 + 4..q.2 - 3).step_by(8).enumerate() { k.bench([ST_FORGE, ST_WORKBENCH, ST_ANVIL, ST_SAW, ST_WORKBENCH][i % 5], x, 1, q.3 - 1, N); k.prop([p::BARREL, p::CRATE_S][i % 2], x as f32 + 2.5, 1.0, q.3 as f32 - 0.5, 0.0); k.put(x, 5, q.1 + 5, LANTERN); }
    for (r, z) in (5..d - 24).step_by(9).enumerate() { for x in (7 + (r as i32 % 2) * 4..w - 12).step_by(13) { caravan(k, (x, z), true); } }
    k.place("smithy", (q.0, q.1, q.2, q.3 - 1), 1);
    k.sign(w / 2, 5, q.1 - 1, N);
    k.entry(w / 2, 0);
    k.far([q.0, 0, q.1], [q.2 + 1, 8, q.3 + 1], 0.2, GREY_WOOD, a, false);
}
