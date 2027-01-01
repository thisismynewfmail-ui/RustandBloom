//! What years do to a building, and what nobody doing anything about it does.
//!
//! First it looks tired: cracks, moss, a board where a pane was. Then the roof goes, because the roof
//! always goes first, and the rain does the rest: floors, then the tops of the walls, and the rubble of them
//! round their feet with a tree in it. A little of it is what makes a poor street poor. A lot of it is what
//! is left of whoever was here before.

use super::canvas::*;
use super::plan::Order;
use crate::noise::fbm2;
use crate::rng::{hash, Rng};
use crate::world::block::*;
use crate::world::flora::{self, Tree};
use crate::world::props::{p, Use};

/// What a material is like when it has been let go. The same again for what does not show it.
pub fn tired(m: Id, k: u32) -> Id {
    match m {
        STONE_BRICK | GOTHIC_BRICK | RUSTIC_GREY | ASHLAR_GREY => [MOSSY_BRICK, CRACKED_BRICK][k as usize % 2],
        COBBLE | FIELD_STONE | DEEP_COBBLE => MOSSY_COBBLE,
        LIMESTONE_BRICK | ASHLAR | RUSTIC | MARBLE_BRICK => [LIMESTONE, LICHEN_ROCK, m][k as usize % 3],
        ASHLAR_WHITE | ASHLAR_ROSE => [TRAVERTINE, m][k as usize % 2],
        SANDSTONE_BRICK => [SANDSTONE, SANDSTONE, m][k as usize % 3],
        RED_BRICK | BROWN_BRICK | DARK_BRICK | YELLOW_BRICK | BRICK_LONG => [HERRING_BRICK, m, m][k as usize % 3],
        PLASTER_WHITE | PLASTER_CREAM | PLASTER_YELLOW | PLASTER_PINK | PLASTER_GREEN | PLASTER_BLUE | PLASTER_TEAL | PLASTER_RED => [ADOBE, FRAME_BRICK, m][k as usize % 3],
        SIDING_WHITE | SIDING_BLUE | SIDING_RED | SIDING_GREEN | SIDING_YELLOW | SIDING_TEAL | SIDING_BLACK => SIDING_PEELING,
        CORRUGATED => CORRUGATED_RUST,
        STEEL | IRON | CLAD_WHITE | CLAD_BLUE | CLAD_RED | CLAD_BLACK | RIVETED | GREEBLE_LIGHT | GREEBLE_DARK => [RUST_PLATE, m, RUST_HEAVY][k as usize % 3],
        STEEL_DARK | FIN_STEEL => RUST_HEAVY,
        COPPER | BRASS | GILT => VERDIGRIS,
        CONCRETE_WHITE | CONCRETE_PANEL | CONCRETE => [CONCRETE_DARK, m][k as usize % 2],
        OAK | SPRUCE | BIRCH | TEAK | CHERRY | DARK_OAK | BATTEN_DARK | BATTEN_RED | BATTEN_PALE => GREY_WOOD,
        ROOF_RED | ROOF_RUST | ROOF_BROWN | ROOF_SLATE | ROOF_BLUE | ROOF_BLACK | ROOF_WOOD | ROOF_BARREL | ROOF_ASH | ROOF_SCALE => ROOF_MOSS,
        ROOF_TEAL | ROOF_COPPER => ROOF_PATINA,
        ROLLER => ROLLER_TAGGED,
        DAMASK_RED | DAMASK_GREEN | DAMASK_BLUE | DAMASK_GOLD | PAPER_STRIPE => DAMASK_FADED,
        ADOBE_WHITE => ADOBE,
        _ => m,
    }
}

/// How long a thing lasts with the rain on it: 0 gone in a winter, 1 as good as for ever.
fn lasting(s: State) -> f32 {
    let q = &fast()[id(s) as usize];
    if q.flags & f::WOOD != 0 || matches!(q.kind, Kind::Door | Kind::Ladder | Kind::Lantern | Kind::Torch | Kind::Model | Kind::Leaves) {
        return 0.25;
    }
    if q.flags & f::ROOF != 0 || matches!(id(s), THATCH | SAILCLOTH | REED_MAT | SHOJI | KUMIKO | SCREEN_CRANE | GINGHAM | AWNING_RED | AWNING_GREEN | AWNING_INDIGO | AWNING_OCHRE | HAY) {
        return 0.15;
    }
    match id(s) {
        // whatever that light is, it has not gone out
        CRYSTAL_BLUE | CRYSTAL_GREEN | HIERO | BONE_INLAY => return 0.95,
        _ => {}
    }
    if q.kind == Kind::Glass || q.flags & f::GLOW != 0 {
        return 0.2;
    }
    match id(s) {
        BLACK_MARBLE | MARBLE | OBSIDIAN | BASALT | GOLD | GOTHIC_TRIM => 0.95,
        _ => 0.72,
    }
}

/// Let a finished drawing go for as long as its order says.
pub fn age(c: &mut Canvas, o: &Order) {
    let w = o.wear.min(100) as f32 / 100.0;
    let mut r = Rng::new(hash(o.seed, &[0x3EA2, o.wear as i64]));
    let seed = o.seed as u32;
    tire(c, w, seed, &mut r);
    if w > 0.36 {
        fall(c, (w - 0.36) / 0.64, seed, &mut r);
    }
}

/// Cracks and moss, boards and gaps: nothing that stops anybody living there.
fn tire(c: &mut Canvas, w: f32, seed: u32, r: &mut Rng) {
    let much = (w * 1.5).min(0.85);
    for y in 1..c.h {
        for z in 0..c.d {
            for x in 0..c.w {
                let s = c.get(x, y, z);
                if s == KEEP || s == AIR {
                    continue;
                }
                let q = &fast()[id(s) as usize];
                // in patches, and lower down first, where it is damp
                let n = fbm2(seed, (x + z) as f32 * 0.19 + 7.0, y as f32 * 0.24 + (x - z) as f32 * 0.09, 2) * 0.5 + 0.5 + if y < 4 { 0.12 } else { 0.0 };
                match q.kind {
                    Kind::Mat if n < much && r.chance(0.8) => {
                        let m = tired(id(s), r.next_u64() as u32 >> 5);
                        if m != id(s) {
                            c.put(x, y, z, st(m, meta(s)));
                        }
                        if q.flags & f::ROOF != 0 && meta(s) != shape::CUBE && c.get(x, y + 1, z) == KEEP && r.chance(w * 0.10) {
                            c.put(x, y, z, AIR);
                        }
                    }
                    Kind::Glass if r.chance(w * 0.55) => {
                        // boarded up, or let in the weather
                        let side = DIR.iter().position(|(a, b)| c.get(x + a, y, z + b) == KEEP);
                        c.put(x, y, z, match side { Some(d) if r.chance(0.65) => st(GREY_WOOD, shape::PANEL + d as u16), _ if w > 0.2 && r.chance(0.5) => AIR, _ => GLASS_FROST });
                    }
                    _ if q.flags & f::GLOW != 0 && q.kind == Kind::Mat && !matches!(id(s), CRYSTAL_BLUE | CRYSTAL_GREEN) && r.chance(w * 0.6) => c.put(x, y, z, st(GREEBLE_DARK, meta(s))),
                    _ => {}
                }
            }
        }
    }
    // what grows at the foot of a wall nobody weeds
    for z in 0..c.d {
        for x in 0..c.w {
            if c.get(x, 1, z) == KEEP && matches!(c.get(x, 0, z), KEEP | GRASS) && DIR.iter().any(|(a, b)| c.is_solid(x + a, 1, z + b)) && r.chance(w * 0.5) {
                c.put(x, 1, z, [DRY_GRASS, TALL_GRASS, THISTLE, SHORT_GRASS][r.below(4)]);
            }
        }
    }
    let mut ivy = vec![];
    for _ in 0..((c.w * c.d) as f32 * w * 0.16) as i32 {
        let (x, z, d) = (r.int(0, c.w - 1), r.int(0, c.d - 1), r.below(4));
        let (a, b) = DIR[d];
        for y in 1..r.int(2, 9).min(c.h - 1) {
            if c.get(x, y, z) != KEEP || !c.is_solid(x + a, y, z + b) || !full_opaque(c.get(x + a, y, z + b)) {
                break;
            }
            ivy.push((x, y, z, d as u16));
        }
    }
    for (x, y, z, d) in ivy {
        c.put(x, y, z, st(VINE, d));
    }
}

/// The roof, then the floors, then the walls from the top down.
fn fall(c: &mut Canvas, k: f32, seed: u32, r: &mut Rng) {
    let (w, d) = (c.w, c.d);
    let top = (1..c.h).rev().find(|y| (0..d).any(|z| (0..w).any(|x| c.is_solid(x, *y, z)))).unwrap_or(1);
    // how high the walls still stand at each spot: broken along a jagged line, higher at the corners
    let stands = |x: i32, z: i32| -> f32 {
        let n = fbm2(seed ^ 0x91, x as f32 * 0.13, z as f32 * 0.13, 3) * 0.5 + 0.5;
        let teeth = fbm2(seed ^ 0x92, x as f32 * 0.55, z as f32 * 0.55, 1) * 0.12;
        (1.15 - k * 0.95 + (n - 0.5) * 0.9 * k + teeth).clamp(0.04, 1.2) * top as f32
    };
    let mut fell = vec![0.0f32; (w * d) as usize];
    for y in 1..c.h {
        for z in 0..d {
            for x in 0..w {
                let s = c.get(x, y, z);
                if s == KEEP || s == AIR {
                    continue;
                }
                let last = lasting(s);
                let hold = stands(x, z) * (0.45 + last * 0.75) + if last > 0.9 { 3.0 } else { 0.0 };
                // floors go in the middle first
                let open = !DIR.iter().any(|(a, b)| c.is_solid(x + a, y + 1, z + b) || c.is_solid(x + a, y - 1, z + b));
                let gone = y as f32 > hold || last < 0.5 && r.chance(k * 1.3 - last) || open && last < 0.9 && r.chance(k * 0.55);
                if gone {
                    c.put(x, y, z, AIR);
                    if full_opaque(s) && last > 0.5 {
                        fell[(z * w + x) as usize] += 1.0;
                    }
                }
            }
        }
    }
    // nothing hangs in the air: whatever does not lead down to the ground, block by block, comes down too
    let ix = |x: i32, y: i32, z: i32| ((y * d + z) * w + x) as usize;
    let mut held = vec![false; (w * d * c.h) as usize];
    let mut open: Vec<(i32, i32, i32)> = (0..d).flat_map(|z| (0..w).map(move |x| (x, 1, z))).filter(|q| c.is_solid(q.0, 1, q.2)).collect();
    open.iter().for_each(|q| held[ix(q.0, q.1, q.2)] = true);
    while let Some((x, y, z)) = open.pop() {
        for (a, b, e) in (-1..=1).flat_map(|b| (-1..=1).flat_map(move |e| (-1..=1).map(move |a| (a, b, e)))) {
            // (touching by a face or an edge will do; by a corner will not)
            if a * b * e != 0 {
                continue;
            }
            let (p, q, r) = (x + a, y + b, z + e);
            if p >= 0 && r >= 0 && q >= 1 && p < w && r < d && q < c.h && !held[ix(p, q, r)] && c.is_solid(p, q, r) {
                held[ix(p, q, r)] = true;
                open.push((p, q, r));
            }
        }
    }
    for y in 1..c.h {
        for z in 0..d {
            for x in 0..w {
                let s = c.get(x, y, z);
                if s != KEEP && s != AIR && !held[ix(x, y, z)] && !matches!(fast()[id(s) as usize].kind, Kind::Plant | Kind::Vine) {
                    c.put(x, y, z, AIR);
                    fell[(z * w + x) as usize] += 0.6;
                }
            }
        }
    }
    // some of it lies where it fell, and spread a little
    let heap = |x: i32, z: i32| (-1..=1).flat_map(|b| (-1..=1).map(move |a| (x + a, z + b))).filter(|q| q.0 >= 0 && q.1 >= 0 && q.0 < w && q.1 < d).map(|q| fell[(q.1 * w + q.0) as usize]).sum::<f32>() / 9.0;
    for z in 0..d {
        for x in 0..w {
            let h = (heap(x, z) * 0.32 * r.range(0.5, 1.4)).min(3.2);
            if h < 0.4 {
                continue;
            }
            // (from the lowest thing there is to lie on)
            let Some(y0) = (1..6.min(c.h)).find(|y| !c.is_solid(x, *y, z)) else { continue };
            let n = h as i32;
            for q in 0..n {
                c.put(x, y0 + q, z, [COBBLE, MOSSY_COBBLE, CRACKED_BRICK, GRAVEL][r.below(4)]);
            }
            if h.fract() > 0.35 {
                c.put(x, y0 + n, z, st([MOSSY_COBBLE, COBBLE, CRACKED_BRICK][r.below(3)], if r.chance(0.4) { shape::STAIR + r.below(4) as u16 } else { shape::SLAB }));
            }
        }
    }
    // the machinery stopped; the furniture went, or rotted, all but what was made of stone
    c.movers.clear();
    c.marks.retain(|m| m.kind == MarkKind::Entry);
    let mut props = std::mem::take(&mut c.props);
    props.retain(|q| {
        let stone = matches!(q.kind, p::STATUE | p::BUST | p::TOMBSTONE | p::FOUNTAIN | p::WELL | p::COFFIN | p::ANCHOR | p::BONE_PILE);
        let holds = c.is_solid(q.pos[0].floor() as i32, (q.pos[1] - 0.1).floor() as i32, q.pos[2].floor() as i32);
        holds && (stone && r.chance(0.7) || r.chance((0.55 - k) * 0.9)) && !c.is_solid(q.pos[0].floor() as i32, (q.pos[1] + 0.4).floor() as i32, q.pos[2].floor() as i32) && !matches!(crate::world::props::DEFS[q.kind as usize].what, Use::Light | Use::Eat(_) | Use::Drink(..))
    });
    c.props = props;
    if k > 0.3 {
        c.rooms.clear();
    }
    // green gets in: grass on the floors, and here and there a tree that has the place to itself
    for z in 0..d {
        for x in 0..w {
            for y in 0..c.h.min(9) {
                let (g, over) = (c.get(x, y, z), c.get(x, y + 1, z));
                if g != KEEP && full_opaque(g) && matches!(over, AIR | KEEP) && !(y + 2..c.h).any(|q| c.is_solid(x, q, z)) {
                    if y == 0 && r.chance(k * 0.6) {
                        c.put(x, y, z, if r.chance(0.7) { MOSS } else { GRASS });
                    }
                    if r.chance(k * 0.22) {
                        c.put(x, y + 1, z, [FERN, SHORT_GRASS, TALL_GRASS, SHORT_GRASS, WILD_ROSE, DAISY][r.below(6)]);
                    }
                    break;
                }
            }
        }
    }
    for _ in 0..(k * (w * d) as f32 / 90.0) as i32 {
        let (x, z) = (r.int(2, w - 3), r.int(2, d - 3));
        let Some(y) = (0..6).find(|y| matches!(c.get(x, y + 1, z), AIR | KEEP) || fast()[id(c.get(x, y + 1, z)) as usize].kind == Kind::Plant) else { continue };
        if (y + 2..c.h).any(|q| c.is_solid(x, q, z)) {
            continue;
        }
        let t = [Tree::Birch, Tree::Bush, Tree::Oak, Tree::Bush, Tree::Dead][r.below(5)];
        flora::grow(t, r.next_u64(), false, &mut |dx, dy, dz, v| {
            let (a, h, b) = (x + dx, y + 1 + dy, z + dz);
            if matches!(c.get(a, h, b), KEEP | AIR) {
                c.put(a, h, b, v);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::arch::*;
    use super::super::plan::{build, Order};
    use super::super::style::*;

    #[test]
    fn it_goes_downhill_from_there() {
        for (a, cu) in [(TOWN_HALL, CROWN), (COTTAGE, HEARTH), (APARTMENTS, METRO), (TEMPLE, OSSU), (TAVERN, YUKI)] {
            let of = |wear: u8| build(&Order { arch: a, culture: cu, tier: 2, seed: 77, attached: [false; 4], w: 0, d: 0, look: 0, wear, fit: None, form: 0, face: 0, high: 0 });
            let mass = |p: &super::super::plan::Plan| (1..p.c.h).map(|y| (0..p.c.d).map(|z| (0..p.c.w).filter(|x| p.c.is_solid(*x, y, z)).count()).sum::<usize>()).sum::<usize>() as f32;
            let (new, shabby, ruin, old) = (of(0), of(28), of(70), of(98));
            let n = mass(&new);
            eprintln!("{} of {cu}: {n} blocks, then {:.2}, {:.2}, {:.2}", ARCHES[a as usize].name, mass(&shabby) / n, mass(&ruin) / n, mass(&old) / n);
            assert!(mass(&shabby) > n * 0.9, "a shabby house is still a house");
            assert!(mass(&ruin) < n * 0.85 && mass(&old) < mass(&ruin), "and a ruin is not");
            assert!(mass(&old) > n * 0.03, "but there is something left to find");
            // the same drawing, let go for the same time, is the same ruin
            assert!(of(70).c.b == ruin.c.b);
        }
    }
}
