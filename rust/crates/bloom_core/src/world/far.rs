//! The horizon. Beyond the detailed columns the land continues as coarser and coarser
//! blocks, still stepped and square, with forests and skylines standing on it.

use super::block::*;
use super::flora::Far;
use super::gen::{Generator, LATTICE};
use super::map::*;
use super::tex;
use crate::color::Rgb;
use crate::rng::hash01;
use std::sync::OnceLock;

/// Vertex classes the far shader understands.
pub const PLAIN: u8 = 0;
pub const GRASSY: u8 = 1;
pub const LEAFY: u8 = 2;
pub const WATERY: u8 = 3;
/// Wall with windows drawn by the shader; the low bits carry a style.
pub const WALL: u8 = 4;
pub const LIT: u8 = 6;
/// A hall of the works: fire behind all its panes, on the beat of the house. (Of a mass that has windows and glows)
pub const WORKS: u8 = 7;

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

/// The colour of a block from so far away that one sees nothing else of it.
pub fn shade(s: State) -> Rgb {
    paint(s).0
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
            hs[z * (n + 3) + x] = if wx < 0 || wz < 0 || wx >= g.map.side * 32 || wz >= g.map.side * 32 { (20, SEA as i32) } else { g.height(wx, wz) };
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
                // (what keeps a far field from being one flat colour is laid over it by the shader, or no two squares could be one)
                // coarser land steps in taller courses, which also merges into fewer faces
                let q = [2, 4, 8][level];
                let (mut c, mut k, mut h) = (c, k, h);
                if level == 2 {
                    // nobody can tell one tree from another out there, but a wood is still dark, and stands higher
                    if let Some((leaf, top)) = canopy(g, wx, wz, step) {
                        (c, k) = (tex::mean(tex::id(leaf)).scale(0.74), if tinted(leaf) { LEAFY } else { PLAIN });
                        h += (top * 0.6) as i32;
                    }
                }
                Cell { y: ((h + q / 2) / q * q + 1).max(w + 1), c, k }
            };
        }
    }
    // tops, in areas as large as they go; walls where a neighbour is lower, as long as they go
    let st = step as f32;
    let mut done = vec![false; (n + 2) * (n + 2)];
    for z in 1..=n {
        for x in 1..=n {
            if done[at(x, z)] {
                continue;
            }
            let c = cells[at(x, z)];
            let fits = |done: &[bool], x: usize, z: usize| !done[at(x, z)] && cells[at(x, z)] == c;
            let e = (x..=n).take_while(|e| fits(&done, *e, z)).count() + x;
            let f = (z..=n).take_while(|f| (x..e).all(|q| fits(&done, q, *f))).count() + z;
            for k in z..f {
                done[at(x, k)..at(e, k)].fill(true);
            }
            let (x0, x1, z0, z1) = ((x - 1) as f32 * st, (e - 1) as f32 * st, (z - 1) as f32 * st, (f - 1) as f32 * st);
            let y = c.y as f32;
            m.quad([[x1, y, z1], [x1, y, z0], [x0, y, z0], [x0, y, z1]], [0.0, 1.0, 0.0], c.c, c.k);
        }
    }
    let side = |c: Cell| if c.k == GRASSY { (tex::mean(tex::id("dirt")).lerp(c.c, 0.35), PLAIN) } else { (c.c.scale(0.92), c.k) };
    for (turn, back) in [(false, true), (false, false), (true, true), (true, false)] {
        for i in 1..=n {
            let mut j = 1;
            while j <= n {
                // the square itself, and the one it looks out over
                let pair = |j: usize| {
                    let o = if back { i - 1 } else { i + 1 };
                    if turn { (cells[at(i, j)], cells[at(o, j)]) } else { (cells[at(j, i)], cells[at(j, o)]) }
                };
                let (c, o) = pair(j);
                if c.k == WATERY || o.y >= c.y {
                    j += 1;
                    continue;
                }
                let e = (j..=n).take_while(|e| { let (d, p) = pair(*e); d == c && p.y == o.y }).count() + j;
                let (a0, a1) = ((j - 1) as f32 * st, (e - 1) as f32 * st);
                let q = if back { (i - 1) as f32 * st } else { i as f32 * st };
                let (y, b) = (c.y as f32, o.y as f32);
                let (p, nn) = match (turn, back) {
                    (false, true) => ([[a1, q], [a0, q]], [0.0, 0.0, -1.0]),
                    (false, false) => ([[a0, q], [a1, q]], [0.0, 0.0, 1.0]),
                    (true, true) => ([[q, a0], [q, a1]], [-1.0, 0.0, 0.0]),
                    (true, false) => ([[q, a1], [q, a0]], [1.0, 0.0, 0.0]),
                };
                let s = side(c);
                m.quad([[p[0][0], y, p[0][1]], [p[0][0], b, p[0][1]], [p[1][0], b, p[1][1]], [p[1][0], y, p[1][1]]], nn, s.0, s.1);
                j = e;
            }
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
    let mut v = Vec::new();
    for w in g.map.sights(ox, oz, ox + size - 1, oz + size - 1) {
        super::wonders::outline(&g.map, w, &mut v);
    }
    // each piece of a landmark is drawn by the one tile its middle stands in: a tile goes when the land it lies on has come, and what
    // reached out of it would go too
    let within = |lo: f32, hi: f32, o: i32| ((lo + hi) * 0.5 >= o as f32) && ((lo + hi) * 0.5 < (o + size) as f32);
    v.retain(|b| within(b.lo[0], b.hi[0], ox) && within(b.lo[2], b.hi[2], oz));
    if let Some(o) = &g.over {
        o.skyline(ox as f32, oz as f32, (ox + size) as f32, (oz + size) as f32, level as u8, &mut v);
    }
    {
        for b in v {
            let lo = [b.lo[0] - ox as f32, b.lo[1], b.lo[2] - oz as f32];
            let hi = [b.hi[0] - ox as f32, b.hi[1], b.hi[2] - oz as f32];
            m.block(lo, hi, b.taper, (b.wall, if b.glow && b.windows { WORKS } else if b.glow { LIT } else if b.windows { WALL } else { PLAIN }), (b.roof, if b.glow && !b.windows { LIT } else { PLAIN }));
        }
    }
    m
}

/// What a square of country is grown over with, if it is a wood: what the leaves are like, and how tall.
fn canopy(g: &Generator, x: i32, z: i32, step: i32) -> Option<(&'static str, f32)> {
    if g.map.biome_at(x as f32, z as f32).trees() < 0.30 {
        return None;
    }
    let found: Vec<_> = (0..6).filter_map(|i| g.tree_in((x - step / 2 + i * 11).div_euclid(LATTICE), (z - step / 2 + (i * 29) % step).div_euclid(LATTICE))).collect();
    let o = found.iter().map(|t| t.4.outline()).find(|o| o.far != Far::Not && o.far != Far::Bare)?;
    (found.len() >= 3).then_some((o.leaf, o.top))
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
            let o = t.outline();
            if o.far == Far::Not || tx < ox || tz < oz || tx >= ox + size || tz >= oz + size {
                continue;
            }
            let (h, w) = g.height(tx, tz);
            if h < w - if t.wades() { 2 } else { 0 } || h > TREELINE {
                continue;
            }
            let v = hash01(seed, &[1]);
            let grow = if level == 0 { 1.0 } else { 1.75 };
            let (r, b, top) = (o.half * (0.85 + 0.3 * v) * grow, o.low, o.top * (0.85 + 0.3 * v) * (0.6 + 0.4 * grow));
            let (leaf, log) = (tex::id(o.leaf), tex::id(o.log));
            let c = tex::mean(leaf).scale(0.80 + 0.22 * hash01(seed, &[2]));
            let q = (c, if tinted(o.leaf) { LEAFY } else { PLAIN });
            let (x, y, z) = ((tx - ox) as f32 + 0.5, h as f32 + 1.0, (tz - oz) as f32 + 0.5);
            let b0 = if level == 0 { b } else { b * 0.5 };
            match o.far {
                Far::Spire if level == 0 => {
                    let mid = b + (top - b) * 0.45;
                    m.block([x - r, y + b, z - r], [x + r, y + mid, z + r], 0.42, q, q);
                    m.block([x - r * 0.62, y + mid, z - r * 0.62], [x + r * 0.62, y + top, z + r * 0.62], 0.82, q, q);
                }
                Far::Bare => m.block([x - r.min(1.4), y, z - r.min(1.4)], [x + r.min(1.4), y + top, z + r.min(1.4)], 0.5, q, q),
                _ => m.block([x - r, y + b0, z - r], [x + r, y + top, z + r], if o.far == Far::Spire { 0.85 } else { 0.20 }, q, q),
            }
            if level == 0 && o.far != Far::Bare {
                let lc = tex::mean(log);
                let half = if o.top > 25.0 { 1.4 } else { 0.5 };
                m.block([x - half, y, z - half], [x + half, y + b, z + half], 0.0, (lc, PLAIN), (lc, PLAIN));
            }
        }
    }
}
/// Do these leaves take their colour from the climate, as the near shader has it?
fn tinted(leaf: &'static str) -> bool {
    static T: OnceLock<Vec<&'static str>> = OnceLock::new();
    T.get_or_init(|| BLOCKS.iter().filter(|b| b.kind == Kind::Leaves && b.flags & f::FOLIAGE != 0).map(|b| b.tex[1]).collect()).contains(&leaf)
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
