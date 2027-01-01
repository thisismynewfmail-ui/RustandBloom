//! What a town has underfoot where it has neither a street nor a house: lawns, beds, beans, yards, graves, rails, and the water it has let in.
//!
//! The plan (`scheme`) says only what sort of ground a metre is. What that looks like depends on who lives there: the same bed is tulips in rows in Meridian and
//! thistles round a slag heap in the Deepworks. Streets that somebody laid out on purpose have a surface of their own here too, with lines on it where there
//! is traffic to be told what to do. Whatever goes over all this on legs, or under it in a cut, is in `over`.

use super::over::{self, Patch};
use super::style::*;
use super::town::*;
use super::ward::Quarter;
use crate::noise::perlin2;
use crate::rng::{hash, hash01};
use crate::world::block::*;
use crate::world::chunk::{Column, CS, HEIGHT};

/// What walls are made of that stand in water, and what lies on top of them.
pub(super) fn quay(c: u8) -> (State, State) {
    match c {
        CROWN => (LIMESTONE_BRICK, STONE_TRIM),
        METRO => (CONCRETE, CONCRETE_WHITE),
        KURO => (CONCRETE_DARK, CURB),
        GRAU => (STONE_BRICK, GOTHIC_TRIM),
        YUKI => (FIELD_STONE, STONE_BRICK),
        DEEP => (DEEP_COBBLE, IRON),
        SALT => (TARRED, GREY_WOOD),
        OSSU => (SANDSTONE_BRICK, SANDSTONE_GLYPH),
        HUSK => (BIO_PLATE, BIO_RIB),
        _ => (FIELD_STONE, STONE_BRICK),
    }
}
/// What keeps people from falling off the edge of something.
pub(super) fn rail(c: u8) -> State {
    match c {
        CROWN => st(WROUGHT, shape::PANE),
        METRO => st(RAILING, shape::PANE),
        KURO | DEEP => st(RAILING_BLACK, shape::PANE),
        GRAU => st(STONE_BRICK, shape::WALL),
        YUKI => st(RED_LACQUER, shape::FENCE),
        SALT => st(DRIFTWOOD, shape::FENCE),
        OSSU => st(SANDSTONE_BRICK, shape::SLAB),
        HUSK => st(BIO_BONE, shape::FENCE),
        _ => st(SPRUCE, shape::FENCE),
    }
}

/// Fill a stretch from below to above, both included.
pub(super) fn fill(col: &mut Column, x: i32, z: i32, from: i32, to: i32, s: State) {
    for q in from.max(1)..=to.min(HEIGHT - 2) {
        col.set(x, q, z, s);
    }
}

/// One metre of it. `k` is its place on the map of the town, `y` how high the ground is there; says whether that is all there is to do.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay(p: &Patch, col: &mut Column, k: usize, x: i32, z: i32, wx: i32, wz: i32, y: i32, ward: Option<&super::ward::Ward>, tier: u8) -> bool {
    let t = p.t;
    let c = t.culture;
    let r = hash01(61, &[wx as i64, wz as i64]);
    let patch = perlin2(62, wx as f32 * 0.09, wz as f32 * 0.09);
    let mut put = |col: &mut Column, ground: State, over: State| {
        col.set(x, y, z, ground);
        if over != AIR { col.set(x, y + 1, z, over); }
    };
    match t.tile.at(k) {
        LAWN => {
            col.set(x, y - 1, z, DIRT);
            let (g, o) = match c {
                YUKI => (if patch > 0.18 { MOSS } else { GRASS }, if r < 0.03 { FERN } else if r < 0.07 { SHORT_GRASS } else { AIR }),
                DEEP => (if patch > 0.1 { COARSE_DIRT } else { GRASS }, if r < 0.08 { DRY_GRASS } else if r < 0.095 { THISTLE } else { AIR }),
                SALT => (if patch > 0.34 { SAND } else { GRASS }, if r < 0.05 { HEATHER } else if r < 0.10 { SHORT_GRASS } else { AIR }),
                OSSU => (if patch > 0.3 { SAND } else { GRASS }, if r < 0.06 { SHORT_GRASS } else { AIR }),
                _ => (GRASS, if r < 0.05 { SHORT_GRASS } else if r < 0.062 { DAISY } else if r < 0.07 { CLOVER } else { AIR }),
            };
            put(col, g, o);
        }
        BED => {
            col.set(x, y - 1, z, DIRT);
            let of: &[State] = match c {
                CROWN => &[WILD_ROSE, LAVENDER, PEONY, TULIP, IRIS],
                METRO => &[TULIP, DAISY, HYDRANGEA, GOLDENROD],
                KURO => &[SPIDER_LILY, HYDRANGEA, IRIS],
                GRAU => &[WILD_ROSE, FOXGLOVE, BLUEBELL, THISTLE],
                YUKI => &[IRIS, PEONY, LILY_FLOWER],
                DEEP => &[THISTLE, HEATHER, DRY_GRASS],
                SALT => &[HEATHER, PAMPAS, THISTLE],
                OSSU => &[ALOE_BLOOM, AGAVE, POPPY, SUNFLOWER],
                _ => &[TULIP, POPPY, CORNFLOWER, LAVENDER, FOXGLOVE],
            };
            // (so many feet of one and then so many of the next, as they come out of the nursery)
            let n = hash(63, &[wx.div_euclid(4) as i64, wz.div_euclid(3) as i64]) as usize % of.len();
            put(col, if c == OSSU { SAND } else { GRASS }, if r < 0.84 { of[n] } else { AIR });
        }
        PATH_T => {
            let v = match c {
                CROWN => if r < 0.2 { SAND } else { GRAVEL },
                METRO => if patch > 0.3 { PAVER_WARM } else { PAVER },
                KURO => if (wx + wz * 2).rem_euclid(5) < 2 { STONE_BRICK } else { GRAVEL },
                GRAU => if r < 0.4 { MOSSY_COBBLE } else { COBBLE },
                YUKI => if r < 0.45 { STONE_BRICK } else { GRAVEL },
                DEEP => if r < 0.5 { CINDER } else { GRAVEL },
                SALT => GREY_WOOD,
                OSSU => if (wx + wz).rem_euclid(2) == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK },
                _ => if r < 0.7 { PATH } else { GRAVEL },
            };
            put(col, v, AIR);
        }
        YARD => {
            let q = ward.map_or(Quarter::Homes, |w| w.kind);
            let (g, o) = match (c, q) {
                (_, Quarter::Garrison) => (if patch > 0.0 { COARSE_DIRT } else { GRAVEL }, AIR),
                (METRO | KURO, Quarter::Works | Quarter::Harbour) => (if patch > 0.25 { ASPHALT } else { CONCRETE_DARK }, if r > 0.994 { CRATE } else if r > 0.99 { st(STEEL_DARK, shape::BEAM_X) } else { AIR }),
                (_, Quarter::Works | Quarter::Harbour) => (if patch > 0.2 { COARSE_DIRT } else if r < 0.2 { CINDER } else { GRAVEL }, if r > 0.994 { CRATE } else if r > 0.988 { st(SPRUCE_LOG, shape::BEAM_X) } else { AIR }),
                (_, Quarter::Slum) => (if patch > 0.2 { MUD } else if r < 0.3 { GRAVEL } else { COARSE_DIRT }, if r < 0.03 { DRY_GRASS } else if r > 0.99 { st(if matches!(c, METRO | KURO) { CORRUGATED_RUST } else { GREY_WOOD }, shape::SLAB) } else { AIR }),
                (METRO, _) => (if wx.rem_euclid(5) == 0 || wz.rem_euclid(5) == 0 { CONCRETE } else if tier >= 2 { PAVER } else { ASPHALT }, if r > 0.998 { CRATE } else { AIR }),
                (KURO, _) => (if r < 0.03 { VENT } else if patch > 0.25 { PAVER } else { PAVER_DARK }, if r > 0.997 { AC_UNIT } else { AIR }),
                (CROWN, _) => (if wx.rem_euclid(6) == 0 || wz.rem_euclid(6) == 0 { PAVER_WARM } else { COBBLE }, AIR),
                (GRAU, _) => (if r < 0.35 { MOSSY_COBBLE } else if patch > 0.3 { GRASS } else { COBBLE }, AIR),
                (YUKI, _) => (GRAVEL, if r > 0.996 { st(STONE_BRICK, shape::WALL) } else { AIR }),
                (DEEP, _) => (if patch > 0.1 { CINDER } else if r < 0.4 { COARSE_DIRT } else { GRAVEL }, if r > 0.996 { CRATE } else { AIR }),
                (SALT, _) => (if patch > 0.22 { SAND } else if patch > -0.1 { GRAVEL } else { GREY_WOOD }, if r > 0.995 { st(ROPE_BALE, shape::SLAB) } else { AIR }),
                (OSSU, _) => (if wx.rem_euclid(4) == 0 && wz.rem_euclid(4) == 0 { TILE_TEAL } else if patch > 0.3 { SAND } else { SANDSTONE }, AIR),
                _ => (if patch > 0.2 { GRASS } else if r < 0.55 { PATH } else { GRAVEL }, if r > 0.996 { HAY } else if r > 0.992 { st(SPRUCE_LOG, shape::BEAM_Z) } else { AIR }),
            };
            put(col, g, o);
        }
        CROP => {
            let (a, b) = (wx.div_euclid(12), wz.div_euclid(15));
            let of: &[State] = match c { YUKI => &[WHEAT, CARROT, WHEAT], OSSU => &[CORN, TOMATO, WHEAT], GRAU | SALT => &[CARROT, WHEAT], DEEP => &[CARROT], _ => &[WHEAT, CORN, CARROT, TOMATO, WHEAT] };
            let h = hash(64, &[a as i64, b as i64]);
            let of = of[h as usize % of.len()];
            // (somebody has to get at it with a hoe)
            if wx.rem_euclid(12) == 0 || wz.rem_euclid(15) == 0 { put(col, PATH, AIR); }
            else { put(col, FARMLAND, if r < 0.95 { st(of, (3 + (h >> 8) % 5 - (r * 7.0) as u64 % 2) as u16) } else { AIR }); }
        }
        GROVE => {
            col.set(x, y - 1, z, DIRT);
            put(col, if patch > 0.2 { MOSS } else if r < 0.3 { PODZOL } else { GRASS }, if r < 0.16 { FERN } else if r < 0.19 { if c == GRAU { MUSHROOM } else { BLUEBELL } } else if r < 0.21 { SAPLING } else { AIR });
        }
        HEDGE_T => {
            let (g, o) = match c {
                OSSU => (SAND, if r < 0.3 { AGAVE } else { st(ADOBE, shape::SLAB) }),
                DEEP => (COARSE_DIRT, st(RAILING_BLACK, shape::PANE)),
                SALT => (SAND, st(DRIFTWOOD, shape::FENCE)),
                _ => (GRASS, HEDGE),
            };
            put(col, g, o);
        }
        GRAVE_T => grave(col, c, x, z, wx, wz, y, r),
        RAIL_T => rails(t, col, x, z, wx, wz, y, r),
        POND => {
            // (how high the water stands has been worked out for the whole of it: `scheme::flood`)
            let edge = DIR.iter().any(|(a, b)| t.tile_at(wx + a, wz + b) != POND);
            fill(col, x, z, y - if edge { 1 } else { 2 }, y, WATER);
            col.set(x, y - if edge { 2 } else { 3 }, z, if c == OSSU { TILE_TEAL } else if r < 0.5 { GRAVEL } else { CLAY });
            let paved = DIR.iter().any(|(a, b)| t.tile_at(wx + a * 2, wz + b * 2) == PLAZA_T);
            if !paved && matches!(c, YUKI | HEARTH | CROWN | METRO | KURO) { if r < 0.06 { col.set(x, y + 1, z, LILY); } else if edge && r > 0.8 { col.set(x, y + 1, z, REED); } }
        }
        CANAL => {
            let (bank, _) = quay(c);
            let Some((_, run)) = p.cut(wx, wz) else { return true };
            let w = run.y[0] as i32;
            // where the next stretch lies lower, or somebody else's water does, a wall holds this one back
            let weir = DIR.iter().any(|(a, b)| {
                let (q, e) = (wx + a, wz + b);
                let Some(j) = t.ix(q, e) else { return false };
                if t.tile.at(j) == CANAL { p.cut(q, e).is_some_and(|o| (o.1.y[0] as i32) < w) } else { t.wet.at(j) && !dug(t.tile.at(j)) && !matches!(t.tile.at(j), ROAD | WALK) }
            });
            fill(col, x, z, w + 1, y + 3, AIR);
            if weir { fill(col, x, z, w - 3, w, bank); } else { fill(col, x, z, w - 2, w, WATER); }
            col.set(x, w - 3, z, if r < 0.5 { GRAVEL } else { bank });
        }
        _ => return false,
    }
    let _ = CS;
    true
}

/// Who lies there. Stones in rows, as far apart as people are long, and here and there one that has been forgotten.
#[allow(clippy::too_many_arguments)]
fn grave(col: &mut Column, c: u8, x: i32, z: i32, wx: i32, wz: i32, y: i32, r: f32) {
    let (a, b) = (wx.rem_euclid(3), wz.rem_euclid(5));
    let who = hash(65, &[wx.div_euclid(3) as i64, wz.div_euclid(5) as i64]);
    let lies = who % 9 != 0;
    let fresh = who % 31 == 1;
    col.set(x, y - 1, z, DIRT);
    col.set(x, y, z, if fresh && a == 1 && (2..=3).contains(&b) { COARSE_DIRT } else { GRASS });
    if !lies { if r < 0.12 { col.set(x, y + 1, z, TALL_GRASS); } return }
    if (a, b) == (1, 1) {
        let (m, tall) = match c { GRAU => ([GOTHIC_TRIM, STONE_BRICK, BLACK_MARBLE], 2), CROWN => ([MARBLE, LIMESTONE, STONE_TRIM], 2), YUKI => ([STONE_BRICK, GRANITE, FIELD_STONE], 2), DEEP => ([IRON, DEEPSTONE, RUST_PLATE], 1), SALT => ([DRIFTWOOD, GREY_WOOD, TARRED], 1), OSSU => ([SANDSTONE_GLYPH, SANDSTONE, ADOBE_WHITE], 1), METRO | KURO => ([GRANITE, MARBLE, BLACK_MARBLE], 1), _ => ([FIELD_STONE, STONE, MOSSY_COBBLE], 1) };
        let m = m[(who >> 5) as usize % 3];
        let s = match (who >> 9) % 3 { 0 => st(m, shape::PANEL), 1 => st(m, shape::WALL), _ => st(m, shape::SLAB) };
        col.set(x, y + 1, z, s);
        if tall == 2 && (who >> 9) % 3 == 1 { col.set(x, y + 2, z, st(m, if c == GRAU { shape::POST } else { shape::WALL })); }
    } else if a == 1 && (2..=3).contains(&b) {
        col.set(x, y + 1, z, if fresh { st(COARSE_DIRT, shape::CARPET) } else if who % 5 == 0 { [WILD_ROSE, LILY_FLOWER, SNOWDROP, DAISY][(who >> 12) as usize % 4] } else { AIR });
    }
}

/// Rails on gravel, and the wagons that have been left on them.
#[allow(clippy::too_many_arguments)]
fn rails(t: &Town, col: &mut Column, x: i32, z: i32, wx: i32, wz: i32, y: i32, r: f32) {
    let on = |a: i32, b: i32| t.tile_at(wx + a, wz + b) == RAIL_T;
    let xway = on(1, 0) || on(-1, 0);
    col.set(x, y, z, if r < 0.5 { GRAVEL } else if r < 0.7 { CINDER } else { COBBLE });
    col.set(x, y + 1, z, st(RAIL, xway as u16));
}
/// Is there part of a wagon over this place, and which? Wagons stand over the track and a little to both sides of it.
pub(super) fn wagon(t: &Town, wx: i32, wz: i32) -> Option<[State; 4]> {
    const LONG: i32 = 12;
    for off in [0, -1, 1] {
        for xway in [true, false] {
            let (a, b) = if xway { (wx, wz + off) } else { (wx + off, wz) };
            if t.tile_at(a, b) != RAIL_T { continue }
            let along = |q: i32| if xway { t.tile_at(a + q, b) } else { t.tile_at(a, b + q) };
            if along(1) != RAIL_T && along(-1) != RAIL_T { continue }
            let (u, track) = if xway { (a, b) } else { (b, a) };
            let (i, q) = (u.div_euclid(LONG), u.rem_euclid(LONG));
            let who = hash(66, &[i as i64, track as i64, t.seed as i64]);
            if who % 100 >= 38 || !(1..=10).contains(&q) { continue }
            // (the whole of it stands on rails, or none of it)
            if along(1 - q) != RAIL_T || along(10 - q) != RAIL_T { continue }
            let (end, side) = (q == 1 || q == 10, off != 0);
            let skin = [RUST_PLATE, HULL_RED, CORRUGATED_RUST, HULL_GREEN, STEEL_DARK][(who >> 8) as usize % 5];
            let under = if !side && matches!(q, 2 | 3 | 8 | 9) { STEEL_DARK } else if side { AIR } else { st(STEEL_DARK, if xway { shape::BEAM_X } else { shape::BEAM_Z }) };
            return Some(match (who >> 16) % 4 {
                // open, with something in it
                0 | 1 => { let load = [ORE_COAL, GRAVEL, CINDER, RUST_PLATE][(who >> 20) as usize % 4]; let wall = end || side; [under, if wall { skin } else { load }, if wall { st(skin, shape::SLAB) } else if q % 3 == 0 { st(load, shape::SLAB) } else { AIR }, AIR] }
                // shut
                2 => [under, if end || side { skin } else { GREY_WOOD }, if side && (5..=6).contains(&q) { TARRED } else { skin }, st(STEEL_DARK, if side { shape::SLAB } else { shape::CUBE })],
                // and one for timber
                _ => [under, st(STEEL_DARK, shape::SLAB_TOP), if side && end { st(STEEL_DARK, shape::POST) } else if end { AIR } else { SPRUCE_LOG }, if !side && !end { SPRUCE_LOG } else { AIR }],
            });
        }
    }
    None
}

// ------------------------------------------------------------ streets that somebody has laid out

/// Where a place is in the street it belongs to.
#[derive(Clone, Copy)]
pub(super) struct Spot<'t> {
    pub s: &'t Street,
    /// how far from the middle of it, and how far along
    pub d: f32,
    pub u: f32,
    /// the direction in which it goes
    pub way: (f32, f32),
    /// how far from the kerb of the nearest street that crosses this one, if it does so close by; less than nothing is on the crossing itself
    pub cross: f32,
}
/// The street a place is in.
pub(super) fn spot<'t>(near: &[&'t Street], wx: i32, wz: i32) -> Option<Spot<'t>> {
    let mut best: Option<Spot> = None;
    let mut all: [(f32, (f32, f32)); 24] = [(f32::MAX, (0.0, 0.0)); 24];
    for (k, s) in near.iter().enumerate() {
        let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
        let len = dx.hypot(dz).max(0.01);
        let way = (dx / len, dz / len);
        let (px, pz) = (wx as f32 + 0.5 - s.a[0], wz as f32 + 0.5 - s.a[1]);
        let u = px * way.0 + pz * way.1;
        let v = u.clamp(0.0, len);
        let d = (px - way.0 * v).hypot(pz - way.1 * v);
        if k < all.len() { all[k] = (d - s.half, way); }
        if best.as_ref().is_none_or(|b| d - s.half < b.d - b.s.half) { best = Some(Spot { s, d, u, way, cross: f32::MAX }); }
    }
    best.map(|mut b| {
        b.cross = all.iter().filter(|q| (q.1.0 * b.way.0 + q.1.1 * b.way.1).abs() < 0.8 && q.0 < 90.0 && q.1 != (0.0, 0.0)).map(|q| q.0).fold(f32::MAX, f32::min);
        b
    })
}

/// The surface of a street, if it is of a sort that has one of its own. Anything else is paved as it always was.
pub(super) fn surface(c: u8, tier: u8, q: &Spot, wx: i32, wz: i32) -> Option<State> {
    let r = hash01(67, &[wx as i64, wz as i64]);
    let (d, half) = (q.d, q.s.half);
    let xway = q.way.1.abs() < 0.04;
    let upright = xway || q.way.0.abs() < 0.04;
    let modern = matches!(c, METRO | KURO);
    // (a counted step along it: the same from one stretch to the next)
    let step = if xway { wx } else { wz };
    Some(match q.s.sort {
        sort::AVENUE if half >= 3.0 && d < 1.6 && q.cross > 1.0 => if r < 0.1 { MOSS } else { GRASS },
        sort::AVENUE if half >= 3.0 && d < 2.4 && q.cross > 1.0 => if modern { CURB } else { STONE_TRIM },
        sort::WALK => if r < 0.25 { SAND } else { GRAVEL },
        sort::TRAM if d < 1.0 && upright => if xway { TRAM_RAIL_X } else { TRAM_RAIL_Z },
        sort::TRAM if d < 2.0 => if modern { PAVER_DARK } else { DEEP_COBBLE },
        sort::SACRED => match c {
            OSSU => if d > half - 1.0 { if step.rem_euclid(4) < 2 { GLAZED_LAPIS } else { SANDSTONE_GLYPH } } else if d < 0.9 { SANDSTONE_BRICK } else if r < 0.12 { SAND } else { SANDSTONE },
            YUKI => if d < 1.3 { STONE_BRICK } else { GRAVEL },
            GRAU => if d > half - 0.9 { GOTHIC_TRIM } else { COBBLE },
            _ => if d > half - 0.9 { STONE_TRIM } else { PAVER_WARM },
        },
        sort::BOARDS => if c == DEEP { if r < 0.15 { RUST_PLATE } else { GREY_WOOD } } else if r < 0.12 { TARRED } else if r < 0.3 { DRIFTWOOD } else { GREY_WOOD },
        sort::COVERED => match c {
            KURO => if d < 0.7 { TACTILE } else if (wx.div_euclid(2) + wz.div_euclid(2)).rem_euclid(2) == 0 { TERRAZZO } else { TILE_WHITE },
            OSSU => if d < 0.8 { TILE_STAR } else if r < 0.2 { SANDSTONE } else { SANDSTONE_BRICK },
            METRO => if (wx + wz).rem_euclid(4) == 0 { TILE_CHECK } else { TERRAZZO },
            _ => if d < 0.8 { STONE_TRIM } else { HERRING_STONE },
        },
        sort::MEWS => if d < 0.6 { if modern { GRATE } else { DEEP_COBBLE } } else { COBBLE },
        // in the two great modern cities somebody has painted lines on it
        _ if modern && q.s.rank > 0 && half >= 2.2 => {
            let worn = tier == 0 && perlin2(41, wx as f32 * 0.16, wz as f32 * 0.16) > 0.28;
            if worn { if r < 0.5 { CONCRETE_DARK } else { GRAVEL } }
            else if q.cross < 0.0 { ASPHALT }
            else if upright && half >= 2.8 && (0.6..3.4).contains(&q.cross) && q.s.rank <= 2 { if (if xway { wz } else { wx }).rem_euclid(2) == 0 { CROSSWALK } else { ASPHALT } }
            else if upright && half >= 2.8 && d < 0.55 && step.rem_euclid(7) < 4 && q.cross > 4.0 { ASPHALT_LINE }
            else if c == KURO && half < 2.8 { PAVER_DARK }
            else if d > half - 0.6 { CURB }
            else { ASPHALT }
        }
        _ => return None,
    })
}

/// What becomes of the ground beside water that has been dug: a wall, a stone on top of it, and something to lean on.
#[allow(clippy::too_many_arguments)]
pub(super) fn bank(p: &Patch, col: &mut Column, tile: u8, x: i32, z: i32, wx: i32, wz: i32, y: i32) {
    if p.runs.is_empty() && !p.ponds { return }
    let t = p.t;
    let c = t.culture;
    let (wall, cope) = quay(c);
    let mut low = None;
    for a in -1..=1 { for b in -1..=1 {
        if (a, b) == (0, 0) || t.tile_at(wx + a, wz + b) != CANAL { continue }
        if let Some((_, r)) = p.cut(wx + a, wz + b) { low = Some(low.map_or(r.y[0] as i32, |l: i32| l.min(r.y[0] as i32))); }
    } }
    if let Some(w) = low {
        fill(col, x, z, w - 3, y - 1, wall);
        let side = DIR.iter().any(|(a, b)| t.tile_at(wx + a, wz + b) == CANAL);
        if tile != LOT && side {
            col.set(x, y, z, cope);
            // a rail, and every so often nobody has put one, and there are steps
            if matches!(tile, WALK | PLAZA_T | PATH_T | ROAD) && y - w > 1 && ((wx + wz).rem_euclid(19) > 2 || tile == ROAD) { col.set(x, y + 1, z, rail(c)); }
        }
    }
    // a basin in a square has a rim that one can sit on
    if tile == PLAZA_T && DIR.iter().any(|(a, b)| t.tile_at(wx + a, wz + b) == POND) {
        col.set(x, y, z, wall);
        col.set(x, y + 1, z, st(cope, shape::SLAB));
    }
}

/// A street that goes over water somebody has dug: an arch from one wall to the other, the water under it, and something to lean on. Says whether it does.
#[allow(clippy::too_many_arguments)]
pub(super) fn bridge(p: &Patch, col: &mut Column, x: i32, z: i32, wx: i32, wz: i32, y: i32) -> bool {
    let Some((d, run)) = p.cut(wx, wz) else { return false };
    let t = p.t;
    let c = t.culture;
    let (wall, _) = quay(c);
    let w = run.y[0] as i32;
    if y <= w + 1 { return false }
    let plank = run.sort == self::run::MOAT;
    // (as round as there is room for)
    let rise = (1.0 - (d / (run.half + 0.4)).powi(2)).max(0.0).sqrt();
    let free = if plank { y - 1 } else { w + 1 + ((y - 2 - w) as f32 * rise) as i32 };
    for q in w + 1..y { col.set(x, q, z, if q <= free { AIR } else { wall }); }
    if plank { col.set(x, y, z, if (wx + wz).rem_euclid(7) == 0 { SPRUCE } else { DARK_OAK }); }
    fill(col, x, z, w - 2, w, WATER);
    col.set(x, w - 3, z, wall);
    if DIR.iter().any(|(a, b)| t.tile_at(wx + a, wz + b) == CANAL) {
        col.set(x, y + 1, z, if plank { st(DARK_OAK, shape::FENCE) } else { rail(c) });
    }
    true
}

/// What it looks like from so far away that one sees only a colour.
pub(super) fn from_afar(t: &Town, tile: u8, x: i32, z: i32) -> Option<State> {
    Some(match tile {
        LAWN | GROVE | HEDGE_T | GRAVE_T => if t.culture == DEEP { COARSE_DIRT } else { GRASS },
        BED => if t.culture == OSSU { SAND } else { MOSS },
        PATH_T => if matches!(t.culture, METRO | KURO) { PAVER } else { GRAVEL },
        CROP => if hash(64, &[x.div_euclid(12) as i64, z.div_euclid(15) as i64]) % 2 == 0 { HAY } else { FARMLAND },
        YARD => match t.culture { METRO => CONCRETE, KURO => PAVER_DARK, OSSU => SANDSTONE, CROWN | GRAU => COBBLE, _ => GRAVEL },
        RAIL_T => GRAVEL,
        CANAL | POND => WATER,
        TOWER_T => over::masonry(t.culture).0,
        _ => return None,
    })
}

/// The same on a chart, under its streets and houses: gardens, water, squares, and the wall round all of it.
pub fn chart(c: &mut crate::color::Canvas, v: &crate::world::chart::View, t: &Town) {
    let to = |q: i32, o: f32| (q as f32 - o) / v.step;
    let (x0, x1) = ((to(t.x0, v.x).floor() as i32).max(0), (to(t.x0 + t.n, v.x).ceil() as i32).min(c.w));
    let (y0, y1) = ((to(t.z0, v.z).floor() as i32).max(0), (to(t.z0 + t.n, v.z).ceil() as i32).min(c.h));
    for y in y0..y1 {
        for x in x0..x1 {
            let tile = t.tile_at((v.x + (x as f32 + 0.5) * v.step).floor() as i32, (v.z + (y as f32 + 0.5) * v.step).floor() as i32);
            let (colour, much) = match tile {
                LAWN | GROVE | HEDGE_T | GRAVE_T => ([12.0, 104.0, 66.0], 0.60),
                BED => ([84.0, 112.0, 70.0], 0.60),
                PATH_T => ([66.0, 150.0, 116.0], 0.55),
                CROP => ([74.0, 92.0, 40.0], 0.45),
                CANAL | POND => ([24.0, 92.0, 122.0], 0.90),
                PLAZA_T => ([40.0, 128.0, 110.0], 0.75),
                YARD => ([6.0, 54.0, 48.0], 0.45),
                RAIL_T => ([104.0, 120.0, 112.0], 0.60),
                WALL_T | TOWER_T => ([150.0, 246.0, 214.0], 0.90),
                _ => continue,
            };
            crate::world::chart::over(&mut c.px[(y * c.w + x) as usize], colour, much);
        }
    }
}
