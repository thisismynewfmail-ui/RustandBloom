//! The lie of the land, as an animal sees it: where the grass is, where one can drink, where there is
//! something to stand behind, what is up a tree, and how deep the water is.
//!
//! A column of ground is looked over once, in plots of eight metres, and again only when somebody has been
//! digging there. Looking a plot up afterwards costs nothing.

use super::*;
use crate::world::block::{self, *};
use rustc_hash::FxHashMap;

/// Eight metres square, seen in sixteen glances.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plot {
    /// out of sixteen: something green to eat, something ripening, leaves overhead, water
    pub grass: u8,
    pub crop: u8,
    pub cover: u8,
    pub water: u8,
    /// flesh underfoot, or iron: what the bad places have for grass
    pub sore: u8,
    pub rust: u8,
    /// one of the glances that fell on water, on a crop, on a tree
    pub wet_at: (u8, u8),
    pub crop_at: (u8, u8),
    pub tree_at: (u8, u8),
    /// how high the ground is, and the highest thing on it
    pub y: i16,
    pub top: i16,
}

/// (the version of the ground it was seen on, and its sixteen plots)
#[derive(Default)]
pub struct Lay {
    cols: FxHashMap<(i32, i32), (u32, [Plot; 16])>,
    /// how many more columns may be looked over this step
    pub left: i32,
}

fn look_over(c: &crate::world::chunk::Column) -> [Plot; 16] {
    let mut v = [Plot { y: i16::MAX, ..Default::default() }; 16];
    for (i, p) in v.iter_mut().enumerate() {
        let (px, pz) = ((i as i32 % 4) * 8, (i as i32 / 4) * 8);
        for k in 0..16 {
            let (dx, dz) = ((k % 4) * 2 + (k / 4) % 2, (k / 4) * 2 + 1);
            let (x, z) = (px + dx, pz + dz);
            let top = c.top[(z << 5 | x) as usize] as i32;
            if top == 0 {
                continue;
            }
            let under = c.get(x, top - 1, z);
            let on = c.get(x, top, z);
            let q = &fast()[block::id(under) as usize];
            p.top = p.top.max(top as i16);
            let here = (dx as u8, dz as u8);
            if q.kind == block::Kind::Liquid {
                if block::id(under) != LAVA {
                    p.water += 1;
                    p.wet_at = here;
                }
                p.y = p.y.min(top as i16);
                continue;
            }
            if q.kind == block::Kind::Leaves || q.flags & f::WOOD != 0 && q.flags & f::NATURAL != 0 {
                p.cover += 1;
                p.tree_at = here;
                continue;
            }
            p.y = p.y.min(top as i16);
            let g = &fast()[block::id(on) as usize];
            if g.kind == block::Kind::Crop {
                p.crop += 1;
                p.crop_at = here;
            } else if g.kind == block::Kind::Plant && block::id(on) != FIRE || block::id(under) == GRASS {
                p.grass += 1;
            }
            p.sore += (q.flags & f::BIO != 0) as u8;
            p.rust += (q.flags & f::METAL != 0 || matches!(block::id(under), COARSE_DIRT | GRAVEL)) as u8;
        }
        if p.y == i16::MAX {
            p.y = p.top;
        }
    }
    v
}

impl Stage {
    /// The plot a point lies in, if anybody has had time to look.
    pub(in crate::life) fn plot_at(&mut self, x: f32, z: f32) -> Option<Plot> {
        let (bx, bz) = (x.floor() as i32, z.floor() as i32);
        let k = (bx >> 5, bz >> 5);
        let i = (((bz & 31) >> 3) * 4 + ((bx & 31) >> 3)) as usize;
        if let Some((_, v)) = self.lay.cols.get(&k) {
            return Some(v[i]);
        }
        if self.lay.left <= 0 {
            return None;
        }
        self.lay.left -= 1;
        let c = self.store.col(k.0, k.1)?;
        let c = c.try_read()?;
        let v = look_over(&c);
        self.lay.cols.insert(k, (c.ground, v));
        Some(v[i])
    }
    /// Forget what is far off, and what is no longer as it was.
    pub(super) fn relay(&mut self, x: f32, z: f32) {
        let store = &self.store;
        self.lay.cols.retain(|k, v| (k.0 as f32 * 32.0 + 16.0 - x).abs() < 220.0 && (k.1 as f32 * 32.0 + 16.0 - z).abs() < 220.0 && store.col(k.0, k.1).is_some_and(|c| c.try_read().is_none_or(|c| c.ground == v.0)));
    }
    /// The best plot within reach, by a score that is nought for no good at all. Says where in it to go.
    pub(super) fn seek(&mut self, at: Vec3, reach: f32, want: impl Fn(&Plot) -> f32, spot: impl Fn(&Plot) -> (u8, u8)) -> Option<Vec3> {
        let n = (reach / 8.0).ceil() as i32;
        let (cx, cz) = ((at.x / 8.0).floor() as i32, (at.z / 8.0).floor() as i32);
        let mut best: Option<(f32, Vec3)> = None;
        for dz in -n..=n {
            for dx in -n..=n {
                let (x, z) = ((cx + dx) * 8, (cz + dz) * 8);
                let d = (x as f32 + 4.0 - at.x).hypot(z as f32 + 4.0 - at.z);
                if d > reach {
                    continue;
                }
                let Some(p) = self.plot_at(x as f32 + 1.0, z as f32 + 1.0) else { continue };
                let v = want(&p);
                if v <= 0.0 {
                    continue;
                }
                // (up a cliff is further than it looks)
                let v = v / (1.0 + (d + (p.y as f32 - at.y).abs() * 3.0) / 28.0);
                if best.is_none_or(|b| v > b.0) {
                    let (sx, sz) = spot(&p);
                    best = Some((v, Vec3::new(x as f32 + sx as f32 + 0.5, p.y as f32, z as f32 + sz as f32 + 0.5)));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Where the bed of the water is here and where its face, if there is any.
    pub(super) fn pool(&mut self, r: &mut Reader, x: f32, z: f32, y: f32) -> Option<(f32, f32)> {
        let (bx, bz) = (x.floor() as i32, z.floor() as i32);
        let wet = |s: State| fast()[block::id(s) as usize].kind == block::Kind::Liquid && block::id(s) != LAVA;
        let top = r.top(bx, bz)? - 1;
        // (under a bridge or a branch the face of it is not the first thing met from above)
        let mut s = top;
        if !wet(r.get(bx, s, bz)) {
            s = y.floor() as i32 + 1;
            while s > y as i32 - 3 && !wet(r.get(bx, s, bz)) {
                s -= 1;
            }
            if !wet(r.get(bx, s, bz)) {
                return None;
            }
        }
        while wet(r.get(bx, s + 1, bz)) {
            s += 1;
        }
        let mut b = s;
        while s - b < 14 && wet(r.get(bx, b - 1, bz)) {
            b -= 1;
        }
        Some((b as f32, s as f32 + 0.88))
    }

    /// Something high to sit on within so many metres.
    pub(super) fn perch_by(&mut self, r: &mut Reader, at: Vec3, reach: f32, rng: &mut Rng) -> Option<Vec3> {
        let mut best: Option<(f32, Vec3)> = None;
        for _ in 0..14 {
            let (a, d) = (rng.range(0.0, std::f32::consts::TAU), reach * rng.f32().sqrt());
            let (x, z) = (at.x + a.sin() * d, at.z + a.cos() * d);
            let Some(p) = self.plot_at(x, z) else { continue };
            let (x, z) = if p.cover > 0 { ((x / 8.0).floor() * 8.0 + p.tree_at.0 as f32 + 0.5, (z / 8.0).floor() * 8.0 + p.tree_at.1 as f32 + 0.5) } else { (x.floor() + 0.5, z.floor() + 0.5) };
            let Some(top) = r.top(x.floor() as i32, z.floor() as i32) else { continue };
            let up = top as f32 - p.y as f32;
            if up < 2.5 {
                continue;
            }
            let v = up.min(16.0) - d * 0.12;
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, Vec3::new(x, top as f32, z)));
            }
        }
        best.map(|b| b.1)
    }
}
