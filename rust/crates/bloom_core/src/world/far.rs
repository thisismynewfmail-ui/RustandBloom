//! The horizon. Beyond the detailed columns the land continues as coarser and coarser
//! blocks, still stepped and square, with forests and skylines standing on it.

use super::block::*;
use super::flora::Tree;
use super::gen::{Generator, LATTICE};
use super::map::*;
use super::tex;
use crate::color::Rgb;
use crate::rng::hash01;

/// Vertex classes the far shader understands.
pub const PLAIN: u8 = 0;
pub const GRASSY: u8 = 1;
pub const LEAFY: u8 = 2;
pub const WATERY: u8 = 3;
/// Wall with windows drawn by the shader; the low bits carry a style.
pub const WALL: u8 = 4;
pub const LIT: u8 = 6;

/// A building seen from far away.
#[derive(Clone, Copy, Debug)]
pub struct Mass {
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    pub wall: Rgb,
    pub roof: Rgb,
    /// how much smaller the top is, for pitched roofs and spires
    pub taper: f32,
    pub windows: bool,
    pub glow: bool,
}

#[derive(Default, Clone)]
pub struct FarMesh {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    /// rgb and class
    pub col: Vec<[u8; 4]>,
    pub idx: Vec<u32>,
}

impl FarMesh {
    fn quad(&mut self, p: [[f32; 3]; 4], n: [f32; 3], c: Rgb, class: u8) {
        let b = self.pos.len() as u32;
        for v in p {
            self.pos.push(v);
            self.nrm.push(n);
            self.col.push([c.0, c.1, c.2, class * 16]);
        }
        self.idx.extend_from_slice(&[b, b + 2, b + 1, b, b + 3, b + 2]);
    }
    /// Box without a floor. `t` shrinks the top.
    fn block(&mut self, lo: [f32; 3], hi: [f32; 3], t: f32, wall: (Rgb, u8), roof: (Rgb, u8)) {
        let ([x0, y0, z0], [x1, y1, z1]) = (lo, hi);
        let (ix, iz) = ((x1 - x0) * 0.5 * t, (z1 - z0) * 0.5 * t);
        let (a0, a1, c0, c1) = (x0 + ix, x1 - ix, z0 + iz, z1 - iz);
        self.quad([[a1, y1, c0], [x1, y0, z0], [x0, y0, z0], [a0, y1, c0]], [0.0, 0.0, -1.0], wall.0, wall.1);
        self.quad([[a0, y1, c1], [x0, y0, z1], [x1, y0, z1], [a1, y1, c1]], [0.0, 0.0, 1.0], wall.0, wall.1);
        self.quad([[a0, y1, c0], [x0, y0, z0], [x0, y0, z1], [a0, y1, c1]], [-1.0, 0.0, 0.0], wall.0, wall.1);
        self.quad([[a1, y1, c1], [x1, y0, z1], [x1, y0, z0], [a1, y1, c0]], [1.0, 0.0, 0.0], wall.0, wall.1);
        if t < 0.98 {
            self.quad([[a1, y1, c1], [a1, y1, c0], [a0, y1, c0], [a0, y1, c1]], [0.0, 1.0, 0.0], roof.0, roof.1);
        }
    }
}

/// `(tile size in metres, metres per block)` for each level.
pub const LEVELS: [(i32, i32); 3] = [(256, 4), (1024, 16), (4096, 64)];

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    y: i32,
    c: Rgb,
    k: u8,
}

fn paint(s: State) -> (Rgb, u8) {
    let q = &fast()[id(s) as usize];
    let c = tex::mean(q.layers[0]);
    let k = if q.flags & f::GRASS != 0 { GRASSY } else if q.flags & f::WATER != 0 { WATERY } else { PLAIN };
    (c, k)
}

/// Build tile `(tx, tz)` at `level`; positions are relative to the tile corner.
pub fn build(g: &Generator, level: usize, tx: i32, tz: i32) -> FarMesh {
    let (size, step) = LEVELS[level];
    let n = (size / step) as usize;
    let (ox, oz) = (tx * size, tz * size);
    let mut m = FarMesh::default();
    let mut cells = vec![Cell { y: 0, c: Rgb(0, 0, 0), k: 0 }; (n + 2) * (n + 2)];
    let at = |x: usize, z: usize| z * (n + 2) + x;
    let mut hs = vec![(0i32, 0i32); (n + 3) * (n + 3)];
    for z in 0..n + 3 {
        for x in 0..n + 3 {
            let (wx, wz) = (ox + (x as i32 - 1) * step + step / 2, oz + (z as i32 - 1) * step + step / 2);
            hs[z * (n + 3) + x] = if wx < 0 || wz < 0 || wx >= SIZE as i32 || wz >= SIZE as i32 { (20, SEA as i32) } else { g.height(wx, wz) };
        }
    }
    for z in 0..n + 2 {
        for x in 0..n + 2 {
            let (h, w) = hs[z * (n + 3) + x];
            let (wx, wz) = (ox + (x as i32 - 1) * step + step / 2, oz + (z as i32 - 1) * step + step / 2);
            let slope = {
                let a = hs[z * (n + 3) + x + 1].0;
                let b = hs[(z + 1) * (n + 3) + x].0;
                // steepness per two metres, as the column generator measures it
                ((h - a).abs().max((h - b).abs()) * 2 / step.min(8)).min(20)
            };
            cells[at(x, z)] = if h < w {
                let (c, k) = paint(WATER);
                Cell { y: w, c, k }
            } else {
                let b = g.map.biome_at(wx as f32, wz as f32);
                let s = g.over.as_ref().and_then(|o| o.paint(wx as f32, wz as f32)).unwrap_or_else(|| g.skin(wx, wz, h, w, slope, b).0);
                let (c, k) = paint(s);
                // mottling, so far fields are not a flat colour
                let v = 0.94 + 0.04 * (hash01(3, &[(wx / step / 3) as i64, (wz / step / 3) as i64]) * 4.0).floor();
                // coarser land steps in taller courses, which also merges into fewer faces
                let q = [2, 4, 8][level];
                Cell { y: ((h + q / 2) / q * q + 1).max(w + 1), c: c.scale(v), k }
            };
        }
    }
    // tops, merged along rows; walls where a neighbour is lower
    let st = step as f32;
    for z in 1..=n {
        let mut x = 1;
        while x <= n {
            let c = cells[at(x, z)];
            let mut e = x + 1;
            while e <= n && cells[at(e, z)] == c {
                e += 1;
            }
            let (x0, x1) = ((x - 1) as f32 * st, (e - 1) as f32 * st);
            let (z0, z1) = ((z - 1) as f32 * st, z as f32 * st);
            let y = c.y as f32;
            m.quad([[x1, y, z1], [x1, y, z0], [x0, y, z0], [x0, y, z1]], [0.0, 1.0, 0.0], c.c, c.k);
            x = e;
        }
        for x in 1..=n {
            let c = cells[at(x, z)];
            if c.k == WATERY {
                continue;
            }
            let (x0, x1) = ((x - 1) as f32 * st, x as f32 * st);
            let (z0, z1) = ((z - 1) as f32 * st, z as f32 * st);
            let y = c.y as f32;
            let side = if c.k == GRASSY { (tex::mean(tex::id("dirt")).lerp(c.c, 0.35), PLAIN) } else { (c.c.scale(0.92), c.k) };
            let mut wall = |o: Cell, p: [[f32; 2]; 2], nn: [f32; 3]| {
                if o.y < c.y {
                    let b = o.y as f32;
                    m.quad([[p[0][0], y, p[0][1]], [p[0][0], b, p[0][1]], [p[1][0], b, p[1][1]], [p[1][0], y, p[1][1]]], nn, side.0, side.1);
                }
            };
            wall(cells[at(x, z - 1)], [[x1, z0], [x0, z0]], [0.0, 0.0, -1.0]);
            wall(cells[at(x, z + 1)], [[x0, z1], [x1, z1]], [0.0, 0.0, 1.0]);
            wall(cells[at(x - 1, z)], [[x0, z0], [x0, z1]], [-1.0, 0.0, 0.0]);
            wall(cells[at(x + 1, z)], [[x1, z1], [x1, z0]], [1.0, 0.0, 0.0]);
        }
    }
    // Finer land replaces this tile square by square. Along every line where that can
    // happen, hang a curtain so no daylight shows through the join.
    let every = [8, 16, 16][level];
    for a in (0..=n).step_by(every) {
        for turn in [false, true] {
            let mut b = 1;
            while b <= n {
                let cell = |k: usize| {
                    let i = a.clamp(1, n);
                    cells[if turn { at(k, i) } else { at(i, k) }]
                };
                let c = cell(b);
                let mut e = b + 1;
                while e <= n && cell(e) == c {
                    e += 1;
                }
                let (p, q, r) = (a as f32 * st, (b - 1) as f32 * st, (e - 1) as f32 * st);
                let (y, low) = (c.y as f32 - 0.02, c.y as f32 - st.min(12.0));
                let side = if c.k == GRASSY { (tex::mean(tex::id("dirt")).lerp(c.c, 0.35), PLAIN) } else { (c.c, c.k) };
                if turn {
                    m.quad([[r, y, p], [r, low, p], [q, low, p], [q, y, p]], [0.0, 0.0, -1.0], side.0, side.1);
                } else {
                    m.quad([[p, y, q], [p, low, q], [p, low, r], [p, y, r]], [-1.0, 0.0, 0.0], side.0, side.1);
                }
                b = e;
            }
        }
    }
    trees(g, level, ox, oz, &mut m);
    if let Some(o) = &g.over {
        let mut v = Vec::new();
        o.skyline(ox as f32, oz as f32, (ox + size) as f32, (oz + size) as f32, level as u8, &mut v);
        for b in v {
            let lo = [b.lo[0] - ox as f32, b.lo[1], b.lo[2] - oz as f32];
            let hi = [b.hi[0] - ox as f32, b.hi[1], b.hi[2] - oz as f32];
            m.block(lo, hi, b.taper, (b.wall, if b.glow { LIT } else if b.windows { WALL } else { PLAIN }), (b.roof, if b.glow { LIT } else { PLAIN }));
        }
    }
    m
}

fn crown(t: Tree) -> (f32, f32, f32, &'static str, u8) {
    // half width, bottom, top, leaf texture, class
    match t {
        Tree::Oak => (2.6, 3.0, 9.0, "leaves_oak", LEAFY),
        Tree::Maple => (2.6, 3.0, 9.0, "leaves_maple", PLAIN),
        Tree::GreatOak => (4.6, 6.0, 15.0, "leaves_oak", LEAFY),
        Tree::DarkOak => (4.0, 5.0, 10.0, "leaves_oak", LEAFY),
        Tree::Birch => (2.0, 4.0, 12.0, "leaves_birch", LEAFY),
        Tree::Spruce => (2.8, 2.0, 14.0, "leaves_spruce", PLAIN),
        Tree::GiantSpruce => (4.6, 6.0, 27.0, "leaves_spruce", PLAIN),
        Tree::Cherry => (3.8, 4.0, 8.0, "leaves_cherry", PLAIN),
        Tree::Palm => (2.8, 7.5, 10.0, "leaves_palm", LEAFY),
        Tree::Dead => (0.6, 0.0, 6.0, "dead_log", PLAIN),
        Tree::BoneTree => (1.4, 0.0, 10.0, "bio_bone", PLAIN),
    }
}

fn trees(g: &Generator, level: usize, ox: i32, oz: i32, m: &mut FarMesh) {
    let size = LEVELS[level].0;
    // farther levels keep one tree in several and draw it larger
    let skip = [1, 3, 0][level];
    if skip == 0 {
        return;
    }
    let k = size / LATTICE;
    for gz in (oz.div_euclid(LATTICE)..=oz.div_euclid(LATTICE) + k).step_by(skip) {
        for gx in (ox.div_euclid(LATTICE)..=ox.div_euclid(LATTICE) + k).step_by(skip) {
            let Some((tx, tz, seed, _, t)) = g.tree_in(gx, gz) else { continue };
            if tx < ox || tz < oz || tx >= ox + size || tz >= oz + size {
                continue;
            }
            let (h, w) = g.height(tx, tz);
            if h < w || h > 176 {
                continue;
            }
            let (r, b, top, leaf, class) = crown(t);
            let v = hash01(seed, &[1]);
            let grow = if level == 0 { 1.0 } else { 1.75 };
            let (r, top) = (r * (0.85 + 0.3 * v) * grow, top * (0.85 + 0.3 * v) * (0.6 + 0.4 * grow));
            let c = tex::mean(tex::id(leaf)).scale(0.80 + 0.22 * hash01(seed, &[2]));
            let (x, y, z) = ((tx - ox) as f32 + 0.5, h as f32 + 1.0, (tz - oz) as f32 + 0.5);
            let q = (c, class);
            let conifer = matches!(t, Tree::Spruce | Tree::GiantSpruce);
            if conifer && level == 0 {
                let mid = b + (top - b) * 0.45;
                m.block([x - r, y + b, z - r], [x + r, y + mid, z + r], 0.42, q, q);
                m.block([x - r * 0.62, y + mid, z - r * 0.62], [x + r * 0.62, y + top, z + r * 0.62], 0.82, q, q);
            } else {
                let b = if level == 0 { b } else { b * 0.5 };
                m.block([x - r, y + b, z - r], [x + r, y + top, z + r], if conifer { 0.85 } else { 0.18 }, q, q);
            }
            if level == 0 && !matches!(t, Tree::Dead | Tree::BoneTree) {
                let lc = tex::mean(tex::id(if t == Tree::Birch { "birch_log" } else { "oak_log" }));
                m.block([x - 0.5, y, z - 0.5], [x + 0.5, y + b, z + 0.5], 0.0, (lc, PLAIN), (lc, PLAIN));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn horizon_is_light() {
        let g = Generator { map: Arc::new(Map::generate(7)), over: None };
        for l in 0..3 {
            let t = std::time::Instant::now();
            let k = LEVELS[l].0;
            let m = build(&g, l, 8000 / k, 8000 / k);
            eprintln!("far level {l}: {:.1} ms, {} quads", t.elapsed().as_secs_f32() * 1e3, m.pos.len() / 4);
            assert!(!m.idx.is_empty());
            assert!(m.pos.iter().all(|p| p.iter().all(|v| v.is_finite())));
        }
    }
}
