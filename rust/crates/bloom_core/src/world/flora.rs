//! Trees and undergrowth.

use super::block::*;
use super::map::Biome;
use crate::rng::{hash, Rng};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree { Oak, GreatOak, Birch, Spruce, GiantSpruce, Cherry, Maple, DarkOak, Palm, Dead, BoneTree }

pub fn tree_for(b: Biome, r: &mut Rng) -> Tree {
    match b {
        Biome::Birchwood => if r.chance(0.86) { Tree::Birch } else { Tree::Oak },
        Biome::Darkwood => if r.chance(0.78) { Tree::DarkOak } else { Tree::GreatOak },
        Biome::CherryGrove => if r.chance(0.86) { Tree::Cherry } else { Tree::Birch },
        Biome::MapleWood => if r.chance(0.80) { Tree::Maple } else { Tree::Oak },
        Biome::Taiga | Biome::Alpine => if r.chance(0.93) { Tree::Spruce } else { Tree::GiantSpruce },
        Biome::SnowTaiga | Biome::Tundra => if r.chance(0.80) { Tree::Spruce } else { Tree::GiantSpruce },
        Biome::PalmCoast | Biome::Beach => Tree::Palm,
        Biome::Marsh => if r.chance(0.35) { Tree::Dead } else { Tree::DarkOak },
        Biome::Steppe => if r.chance(0.5) { Tree::Dead } else { Tree::Oak },
        Biome::Blight => Tree::BoneTree,
        _ => if r.chance(0.18) { Tree::GreatOak } else { Tree::Oak },
    }
}

/// Emit a tree around its root. Logs win over leaves; callers skip leaves where
/// something already stands.
pub fn grow(t: Tree, seed: u64, snowy: bool, put: &mut dyn FnMut(i32, i32, i32, State)) {
    let mut r = Rng::new(seed);
    // a ragged ellipsoid of leaves
    let blob = |put: &mut dyn FnMut(i32, i32, i32, State), c: (f32, f32, f32), rx: f32, ry: f32, leaf: Id, s: u64| {
        let (ax, ay) = (rx.ceil() as i32 + 1, ry.ceil() as i32 + 1);
        for dy in -ay..=ay {
            for dz in -ax..=ax {
                for dx in -ax..=ax {
                    let d = (dx as f32 / rx).powi(2) + (dy as f32 / ry).powi(2) + (dz as f32 / rx).powi(2);
                    let j = (hash(s, &[dx as i64, dy as i64, dz as i64]) >> 56) as f32 / 255.0;
                    if d < 0.72 + 0.42 * j {
                        put((c.0 + dx as f32).round() as i32, (c.1 + dy as f32).round() as i32, (c.2 + dz as f32).round() as i32, leaf);
                    }
                }
            }
        }
    };
    let limb = |put: &mut dyn FnMut(i32, i32, i32, State), a: (f32, f32, f32), b: (f32, f32, f32), log: State| {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).max((b.2 - a.2).abs()) * 1.5).ceil() as i32;
        for i in 0..=n {
            let t = i as f32 / n.max(1) as f32;
            put((a.0 + (b.0 - a.0) * t).round() as i32, (a.1 + (b.1 - a.1) * t).round() as i32, (a.2 + (b.2 - a.2) * t).round() as i32, log);
        }
    };
    match t {
        Tree::Oak | Tree::Maple => {
            let leaf = if t == Tree::Maple { LEAVES_MAPLE } else { LEAVES_OAK };
            let h = r.int(5, 7);
            let n = r.int(3, 5);
            blob(put, (0.0, h as f32 + 0.6, 0.0), 2.6, 2.2, leaf, seed);
            for i in 0..n {
                let a = i as f32 / n as f32 * 6.283 + r.f32();
                let (x, z) = (a.cos() * r.range(1.4, 2.2), a.sin() * r.range(1.4, 2.2));
                let y = h as f32 - r.range(0.4, 1.8);
                limb(put, (0.0, y - 1.2, 0.0), (x * 0.8, y, z * 0.8), OAK_LOG);
                blob(put, (x, y, z), r.range(1.7, 2.3), r.range(1.4, 1.9), leaf, seed ^ i as u64);
            }
            for y in 0..=h {
                put(0, y, 0, OAK_LOG);
            }
        }
        Tree::GreatOak | Tree::DarkOak => {
            let dark = t == Tree::DarkOak;
            let (log, leaf) = if dark { (DARK_LOG, LEAVES_OAK) } else { (OAK_LOG, LEAVES_OAK) };
            let h = if dark { r.int(6, 9) } else { r.int(9, 13) };
            let n = r.int(5, 7);
            for i in 0..n {
                let a = i as f32 / n as f32 * 6.283 + r.f32() * 0.8;
                let l = r.range(3.0, if dark { 4.2 } else { 5.0 });
                let y = h as f32 - r.range(0.0, if dark { 1.6 } else { 4.0 });
                let e = (a.cos() * l, y + r.range(0.4, 2.0), a.sin() * l);
                limb(put, (0.5, y - 2.0, 0.5), e, log);
                blob(put, e, r.range(2.4, 3.2), if dark { 1.7 } else { r.range(1.8, 2.5) }, leaf, seed ^ (i as u64 * 7));
            }
            blob(put, (0.5, h as f32 + 1.6, 0.5), 3.4, 2.2, leaf, seed ^ 99);
            for y in -1..=h {
                for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    put(x, y, z, log);
                }
            }
            for (x, z) in [(-1, 0), (2, 1), (0, -1), (1, 2)] {
                if r.chance(0.7) {
                    put(x, 0, z, log);
                }
            }
        }
        Tree::Birch => {
            let h = r.int(7, 10);
            blob(put, (0.0, h as f32 - 0.6, 0.0), 2.1, 3.1, LEAVES_BIRCH, seed);
            blob(put, (r.range(-1.0, 1.0), h as f32 - 2.4, r.range(-1.0, 1.0)), 2.3, 1.5, LEAVES_BIRCH, seed ^ 5);
            for y in 0..h {
                put(0, y, 0, BIRCH_LOG);
            }
        }
        Tree::Spruce | Tree::GiantSpruce => {
            let giant = t == Tree::GiantSpruce;
            let h = if giant { r.int(20, 30) } else { r.int(9, 16) };
            let base = if giant { r.int(5, 8) } else { r.int(2, 3) };
            let c = if giant { 0.5 } else { 0.0 };
            for y in base..=h + 1 {
                // skirts: each widens downward, then the next begins narrow beneath it
                let up = ((y - base) as f32 / (h - base) as f32).min(1.0);
                let tier = (3 - (h + 1 - y) % 4) as f32;
                let rad = ((1.0 - up).powf(0.85) * if giant { 5.8 } else { 3.9 } + 0.9 - tier * 0.46).max(if y > h { 0.4 } else { 1.05 });
                let ri = rad.ceil() as i32;
                for dz in -ri..=ri + 1 {
                    for dx in -ri..=ri + 1 {
                        let d = ((dx as f32 - c).powi(2) + (dz as f32 - c).powi(2)).sqrt();
                        let j = (hash(seed, &[dx as i64, y as i64, dz as i64]) >> 56) as f32 / 255.0;
                        if d < rad - 0.25 + 0.5 * j {
                            put(dx, y, dz, LEAVES_SPRUCE);
                            if snowy && tier < 1.0 && d > rad - 1.7 {
                                put(dx, y + 1, dz, st(SNOW_LAYER, (j * 2.4) as u16));
                            }
                        }
                    }
                }
            }
            for y in 0..h {
                put(0, y, 0, SPRUCE_LOG);
                if giant && y < h - 5 {
                    put(1, y, 0, SPRUCE_LOG);
                    put(0, y, 1, SPRUCE_LOG);
                    put(1, y, 1, SPRUCE_LOG);
                }
            }
        }
        Tree::Cherry => {
            let h = r.int(4, 6);
            let lean = r.range(0.0, 6.283);
            let top = (lean.cos() * 1.6, h as f32, lean.sin() * 1.6);
            limb(put, (0.0, 0.0, 0.0), top, CHERRY_LOG);
            for i in 0..r.int(4, 6) {
                let a = i as f32 * 1.3 + lean;
                let l = r.range(2.2, 3.8);
                let e = (top.0 + a.cos() * l, h as f32 + r.range(0.2, 1.8), top.2 + a.sin() * l);
                limb(put, top, e, CHERRY_LOG);
                blob(put, e, r.range(2.2, 2.9), r.range(1.2, 1.6), LEAVES_CHERRY, seed ^ (i as u64 * 3));
                // trailing blossom
                for _ in 0..3 {
                    let (dx, dz) = (r.int(-2, 2), r.int(-2, 2));
                    for k in 0..r.int(1, 2) {
                        put(e.0 as i32 + dx, e.1 as i32 - 1 - k, e.2 as i32 + dz, LEAVES_CHERRY);
                    }
                }
            }
            blob(put, (top.0, h as f32 + 2.0, top.2), 2.8, 1.5, LEAVES_CHERRY, seed);
        }
        Tree::Palm => {
            let h = r.int(6, 10);
            let a = r.f32() * 6.283;
            let b = r.range(1.0, 2.8);
            let mut e = (0, 0, 0);
            for y in 0..=h {
                let t = (y as f32 / h as f32).powi(2) * b;
                e = ((a.cos() * t).round() as i32, y, (a.sin() * t).round() as i32);
                put(e.0, e.1, e.2, PALM_LOG);
            }
            for i in 0..8 {
                let q = i as f32 * 0.785;
                for k in 1..=4 {
                    let drop = [0, 0, 1, 2][k - 1];
                    put(e.0 + (q.cos() * k as f32).round() as i32, e.1 + 1 - drop, e.2 + (q.sin() * k as f32).round() as i32, LEAVES_PALM);
                }
            }
            put(e.0, e.1 + 1, e.2, LEAVES_PALM);
        }
        Tree::Dead => {
            let h = r.int(4, 7);
            for y in 0..=h {
                put(0, y, 0, DEAD_LOG);
            }
            for i in 0..r.int(2, 4) {
                let a = i as f32 * 2.1 + r.f32();
                let y = h as f32 - r.range(0.0, 2.0);
                limb(put, (0.0, y, 0.0), (a.cos() * 2.4, y + r.range(1.0, 2.4), a.sin() * 2.4), DEAD_LOG);
            }
        }
        Tree::BoneTree => {
            // vertebrae for a trunk, ribs for boughs, something ripening on them
            let h = r.int(7, 12);
            let a = r.f32() * 6.283;
            let mut top = (0.0, 0.0, 0.0);
            for y in 0..=h {
                let t = (y as f32 / h as f32 * 2.6).sin() * 1.4;
                top = (a.cos() * t, y as f32, a.sin() * t);
                put(top.0.round() as i32, y, top.2.round() as i32, BIO_SPINE);
            }
            for i in 0..r.int(4, 6) {
                let q = a + i as f32 * 1.1;
                let y0 = h as f32 - 0.8 - i as f32 * 0.9;
                let mut p = (top.0, y0, top.2);
                for k in 0..6 {
                    let u = k as f32 / 5.0;
                    let n = (top.0 + q.cos() * 3.6 * (u * 1.9).sin(), y0 + 1.5 * (u * 3.1).sin() - u * 2.0, top.2 + q.sin() * 3.6 * (u * 1.9).sin());
                    limb(put, p, n, BIO_BONE);
                    p = n;
                }
                let e = (p.0.round() as i32, p.1.round() as i32, p.2.round() as i32);
                put(e.0, e.1 - 1, e.2, BIO_SINEW | shape::THIN << 10);
                put(e.0, e.1 - 2, e.2, if r.chance(0.7) { BIO_SAC } else { BIO_EYE });
            }
        }
    }
}

/// Ground cover for one column, or air.
pub fn cover(b: Biome, r: &mut Rng, patch: f32) -> State {
    let g = b.grass();
    if b == Biome::Desert || b == Biome::Badlands {
        return if r.chance(0.012) { DEAD_BUSH } else { AIR };
    }
    if b == Biome::Blight {
        return if r.chance(0.02) { GLOWCAP } else { AIR };
    }
    if !r.chance(g * (0.55 + 0.9 * patch)) {
        return AIR;
    }
    // flowers gather in drifts
    let drift = patch > 0.62;
    let k = r.f32();
    match b {
        Biome::Lavender => if drift && k < 0.62 { LAVENDER } else if k < 0.70 { TALL_GRASS } else if k < 0.74 { GOLDENROD } else { SHORT_GRASS },
        Biome::Steppe => if k < 0.42 { DRY_GRASS } else if k < 0.62 { TALL_GRASS } else if k < 0.66 { GOLDENROD } else { SHORT_GRASS },
        Biome::Meadow => {
            if drift && k < 0.22 {
                [DAISY, CORNFLOWER, POPPY, GOLDENROD, TULIP][r.below(5)]
            } else if k < 0.50 { TALL_GRASS } else if k < 0.56 { DRY_GRASS } else { SHORT_GRASS }
        }
        Biome::Darkwood => if k < 0.10 { MUSHROOM } else if k < 0.45 { FERN } else { SHORT_GRASS },
        Biome::Taiga | Biome::SnowTaiga => if k < 0.50 { FERN } else if k < 0.56 { BERRY_BUSH } else { SHORT_GRASS },
        Biome::Marsh => if k < 0.32 { REED } else if k < 0.40 { MUSHROOM } else { TALL_GRASS },
        Biome::CherryGrove => if k < 0.16 { DAISY } else if k < 0.24 { TULIP } else { SHORT_GRASS },
        Biome::Oakwood | Biome::Birchwood | Biome::MapleWood => if k < 0.12 { FERN } else if k < 0.17 { BERRY_BUSH } else if k < 0.21 { DAISY } else if k < 0.36 { TALL_GRASS } else { SHORT_GRASS },
        _ => SHORT_GRASS,
    }
}
