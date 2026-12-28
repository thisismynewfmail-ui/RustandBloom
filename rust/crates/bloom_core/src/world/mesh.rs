//! Turns a 32-cubed section into triangles.

use super::block::*;
use super::chunk::*;
use super::props::{self, Quad, Q_BLEND, Q_CUT, Q_GLOW};
use crate::noise::perlin2;
use crate::rng::hash01;
use glam::{Quat, Vec3};
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use std::sync::{Arc, OnceLock};

pub const F_GLOW: u8 = 1;
pub const F_GRASS: u8 = 2;
pub const F_LEAF: u8 = 4;
pub const F_WATER: u8 = 8;
/// Vertex moves in the wind.
pub const F_SWAY: u8 = 16;
/// Built or furnished: snow does not settle indoors but may on roofs. (On a picture of snow it says the opposite
/// of hard: a layer that fell there, whose edges are round.)
pub const F_MODEL: u8 = 32;
/// Part of a tree's crown: stirs rather than sways.
pub const F_CROWN: u8 = 64;
/// Every block shows a different part of its picture (`tex::shuffles`).
pub const F_SHUFFLE: u8 = 128;
/// Beside what `tex::marks` says of the picture: nothing stands between this and the sky, so that
/// rain and snow reach it.
pub const M_OPEN: u8 = 128;

#[derive(Default, Clone)]
pub struct Mesh {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    /// lamp light rgb, sky
    pub light: Vec<[u8; 4]>,
    /// layer low, layer high, flags, occlusion
    pub info: Vec<[u8; 4]>,
    /// dye, and `tex::marks` with `M_OPEN`
    pub tint: Vec<[u8; 4]>,
    pub idx: Vec<u32>,
}

impl Mesh {
    #[allow(clippy::too_many_arguments)]
    fn quad(&mut self, p: [Vec3; 4], n: Vec3, uv: [[f32; 2]; 4], layer: u16, flags: [u8; 4], l: [[f32; 4]; 4], ao: [f32; 4], tint: [u8; 3], open: bool) {
        let b = self.pos.len() as u32;
        let marks = super::tex::marks(layer) | if open { M_OPEN } else { 0 };
        for i in 0..4 {
            self.pos.push(p[i].into());
            self.nrm.push(n.into());
            self.uv.push(uv[i]);
            self.light.push(l[i].map(|v| (v * 17.0).clamp(0.0, 255.0) as u8));
            self.info.push([layer as u8, (layer >> 8) as u8, flags[i], (ao[i] * 255.0) as u8]);
            self.tint.push([tint[0], tint[1], tint[2], marks]);
        }
        // split along the darker diagonal so occlusion does not streak
        if ao[0] + ao[2] >= ao[1] + ao[3] {
            self.idx.extend_from_slice(&[b, b + 2, b + 1, b, b + 3, b + 2]);
        } else {
            self.idx.extend_from_slice(&[b + 1, b + 3, b + 2, b + 1, b, b + 3]);
        }
    }
    /// Whatever was laid from the `from`th corner on, but for what shines.
    fn since(&self, from: usize) -> Mesh {
        let mut m = Mesh::default();
        for q in (from / 4..self.pos.len() / 4).filter(|q| self.info[q * 4][2] & F_GLOW == 0) {
            let (v, b) = (q * 4..q * 4 + 4, m.pos.len() as u32);
            m.pos.extend_from_slice(&self.pos[v.clone()]);
            m.nrm.extend_from_slice(&self.nrm[v.clone()]);
            m.uv.extend_from_slice(&self.uv[v.clone()]);
            m.light.extend_from_slice(&self.light[v.clone()]);
            m.info.extend_from_slice(&self.info[v.clone()]);
            m.tint.extend_from_slice(&self.tint[v]);
            m.idx.extend(self.idx[q * 6..q * 6 + 6].iter().map(|i| i - (q * 4) as u32 + b));
        }
        m
    }
}

/// One surface laid out in bytes the way the graphics card is to have it, so that the thread that draws has nothing left to do
/// but hand it over: places, and then slopes, each with room beside it for a second one nobody asks for; light, place in the
/// picture, what it is and what it is dyed; corners.
pub struct Packed {
    pub verts: Vec<u8>,
    pub looks: Vec<u8>,
    pub index: Vec<u8>,
    pub n: usize,
    pub corners: usize,
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

impl Mesh {
    pub fn pack(&self) -> Option<Packed> {
        if self.idx.is_empty() {
            return None;
        }
        let n = self.pos.len();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        let mut verts = Vec::with_capacity(n * 20);
        for p in &self.pos {
            for i in 0..3 {
                (lo[i], hi[i]) = (lo[i].min(p[i]), hi[i].max(p[i]));
                verts.extend_from_slice(&p[i].to_le_bytes());
            }
        }
        for q in &self.nrm {
            // folded out onto a square, as the engine does it
            let s = (q[0].abs() + q[1].abs() + q[2].abs()).max(1e-9);
            let (x, y, z) = (q[0] / s, q[1] / s, q[2] / s);
            let one = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
            let o = if z >= 0.0 { [x, y] } else { [(1.0 - y.abs()) * one(x), (1.0 - x.abs()) * one(y)] };
            for v in o {
                verts.extend_from_slice(&(((v * 0.5 + 0.5) * 65535.0).clamp(0.0, 65535.0) as u16).to_le_bytes());
            }
            verts.extend_from_slice(&[0, 0, 0xFF, 0xBF]);
        }
        let mut looks = Vec::with_capacity(n * 20);
        for i in 0..n {
            looks.extend_from_slice(&self.light[i]);
            looks.extend_from_slice(&self.uv[i][0].to_le_bytes());
            looks.extend_from_slice(&self.uv[i][1].to_le_bytes());
            looks.extend_from_slice(&self.info[i]);
            looks.extend_from_slice(&self.tint[i]);
        }
        let index = if n <= 1 << 16 { self.idx.iter().flat_map(|i| (*i as u16).to_le_bytes()).collect() } else { self.idx.iter().flat_map(|i| i.to_le_bytes()).collect() };
        Some(Packed { verts, looks, index, n, corners: self.idx.len(), lo, hi })
    }
}

#[derive(Default, Clone)]
pub struct SectionMesh {
    pub solid: Mesh,
    pub cut: Mesh,
    pub blend: Mesh,
    /// Grass and flowers: they cast no shadows and are not seen from afar.
    pub plant: Mesh,
    /// Cups and other small things, and furniture under a roof: no shadows either, and nobody sees them from the next house.
    pub small: Mesh,
    /// What stands between the sun and the ground, for the picture of the shadows: places and corners and nothing else.
    pub hull: Hull,
    /// The same of whatever has holes in it, fences and lattices: that needs its picture.
    pub fence: Mesh,
}

/// Something that is only there to be in the way.
#[derive(Default, Clone)]
pub struct Hull {
    pub pos: Vec<[f32; 3]>,
    pub idx: Vec<u32>,
}
/// Does a light ever stand before a face that looks this way? The sun and the moon come from above, and a lantern from any side;
/// what looks down throws no shadow that the top of it does not.
fn can_be_lit(n: Vec3) -> bool {
    n.y > -0.7
}
impl Hull {
    fn quad(&mut self, v: [[f32; 3]; 4]) {
        let b = self.pos.len() as u32;
        self.pos.extend_from_slice(&v);
        self.idx.extend_from_slice(&[b, b + 2, b + 1, b, b + 3, b + 2]);
    }
    /// Whole blocks and crowns in areas as large as they go, whatever they are painted with; the rest as it is drawn, from the
    /// `rest`th corner on.
    fn of(p: &Pad, solid: &Mesh, rest: usize) -> Hull {
        let mut out = Hull::default();
        let ft = fast();
        // (the cloth of an awning and the glass of a lamp let light through, and throw a shadow all the same)
        let there = |s: State| s != AIR && (full_opaque(s) || match ft[id(s) as usize].kind { Kind::Leaves => true, Kind::Mat => meta(s) & 31 == shape::CUBE, _ => false });
        let mut mask = [0u32; 32];
        for f in FACES.iter().filter(|f| can_be_lit(v3(f.n))) {
            for d in 0..32 {
                let mut any = 0;
                for (b, row) in mask.iter_mut().enumerate() {
                    *row = 0;
                    for a in 0..32 {
                        let (x, y, z) = slot(f, d, a, b as i32);
                        if there(p.st(x, y, z)) && !there(p.st(x + f.n.0, y + f.n.1, z + f.n.2)) {
                            *row |= 1 << a;
                        }
                    }
                    any |= *row;
                }
                if any == 0 {
                    continue;
                }
                for b in 0..32usize {
                    while mask[b] != 0 {
                        let a = mask[b].trailing_zeros();
                        let w = (!(mask[b] >> a)).trailing_zeros().min(32 - a);
                        let run = (if w == 32 { u32::MAX } else { (1 << w) - 1 }) << a;
                        let h = (b..32).take_while(|k| mask[*k] & run == run).count();
                        mask[b..b + h].iter_mut().for_each(|m| *m &= !run);
                        let (x, y, z) = slot(f, d, a as i32, b as i32);
                        let (n, r, u) = (v3(f.n), v3(f.r), v3(f.u));
                        let c = Vec3::new(x as f32, y as f32, z as f32) + Vec3::splat(0.5) + n * 0.5 - r * 0.5 - u * 0.5;
                        let (wr, hu) = (r * w as f32, u * h as f32);
                        out.quad([c + hu, c, c + wr, c + wr + hu].map(|v| v.into()));
                    }
                }
            }
        }
        for i in (rest..solid.pos.len()).step_by(4) {
            if can_be_lit(solid.nrm[i].into()) {
                out.quad([0, 1, 2, 3].map(|k| solid.pos[i + k]));
            }
        }
        out
    }
    pub fn pack(&self) -> Option<Packed> {
        if self.idx.is_empty() {
            return None;
        }
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &self.pos {
            for i in 0..3 {
                (lo[i], hi[i]) = (lo[i].min(p[i]), hi[i].max(p[i]));
            }
        }
        let n = self.pos.len();
        let index = if n <= 1 << 16 { self.idx.iter().flat_map(|i| (*i as u16).to_le_bytes()).collect() } else { self.idx.iter().flat_map(|i| i.to_le_bytes()).collect() };
        Some(Packed { verts: self.pos.iter().flatten().flat_map(|v| v.to_le_bytes()).collect(), looks: vec![], index, n, corners: self.idx.len(), lo, hi })
    }
}
impl SectionMesh {
    pub fn is_empty(&self) -> bool {
        self.solid.idx.is_empty() && self.cut.idx.is_empty() && self.blend.idx.is_empty() && self.plant.idx.is_empty() && self.small.idx.is_empty()
    }
}

const P: i32 = 34;
#[inline]
fn px(x: i32, y: i32, z: i32) -> usize {
    (((y + 1) * P + (z + 1)) * P + (x + 1)) as usize
}

/// Section plus a one-cell border.
pub struct Pad {
    s: Vec<State>,
    l: Vec<u16>,
    /// how deep new snow lies here, in eighths of a block, for what is not a whole block: column by
    /// column, nought if it does not
    deep: Vec<f32>,
}

/// How deep snow lies at one spot, in eighths, where `white` has come down: it drifts.
fn drifted(x: i32, z: i32, white: u8) -> f32 {
    white as f32 * 0.5 + perlin2(9, x as f32 * 0.09, z as f32 * 0.09) + hash01(9, &[x as i64, z as i64]) * 0.8 - 0.4
}
/// People tread it away where they walk.
fn trodden(q: &Fast) -> bool {
    q.kind != Kind::Leaves && q.flags & (f::NATURAL | f::ROOF) == 0
}
/// Does new snow stay where this much light falls?
fn cold(l: u16) -> bool {
    l >> 12 == 15 && (l & 15).max(l >> 4 & 15).max(l >> 8 & 15) <= 9
}

impl Pad {
    pub fn gather(near: &[ColRef; 9], sy: i32) -> Option<Pad> {
        let g: Vec<_> = near.iter().map(|c| c.read()).collect();
        // nothing to see in uniform air or buried rock
        if let Sec::Same(v) = g[4].sec[sy as usize] {
            if v == AIR && g[4].props.iter().all(|p| (p.pos[1] as i32) >> 5 != sy) {
                return None;
            }
            if full_opaque(v) {
                let up = sy as usize == SECTIONS - 1 || matches!(g[4].sec[sy as usize + 1], Sec::Same(u) if full_opaque(u));
                let dn = sy == 0 || matches!(g[4].sec[sy as usize - 1], Sec::Same(u) if full_opaque(u));
                let sides = [1usize, 3, 5, 7].iter().all(|i| matches!(g[*i].sec[sy as usize], Sec::Same(u) if full_opaque(u)));
                if up && dn && sides {
                    return None;
                }
            }
        }
        let n = (P * P * P) as usize;
        let mut p = Pad { s: vec![AIR; n], l: vec![0xF000; n], deep: vec![] };
        let y0 = sy * 32;
        let ft = fast();
        for z in -1..33 {
            for x in -1..33 {
                let (wx, wz) = (x + 32, z + 32);
                let c = &g[((wz >> 5) * 3 + (wx >> 5)) as usize];
                let (lx, lz) = (wx & 31, wz & 31);
                for y in -1..33 {
                    let i = px(x, y, z);
                    p.s[i] = c.get(lx, y0 + y, lz);
                    p.l[i] = c.light_at(lx, y0 + y, lz);
                }
                if c.white > 0 {
                    // what has fallen since: on whatever lies open to the sky and is not kept warm
                    let deep = drifted(c.cx * 32 + lx, c.cz * 32 + lz, c.white);
                    if p.deep.is_empty() {
                        p.deep = vec![0.0; (P * P) as usize];
                    }
                    p.deep[((z + 1) * P + x + 1) as usize] = deep.max(0.01);
                    for y in 0..33 {
                        let i = px(x, y, z);
                        if !(p.s[i] == AIR || id(p.s[i]) == SNOW_LAYER) || !cold(p.l[i]) {
                            continue;
                        }
                        let b = p.s[px(x, y - 1, z)];
                        let q = &ft[id(b) as usize];
                        if !(full_opaque(b) || q.kind == Kind::Leaves) || q.flags & f::GLOW != 0 {
                            continue;
                        }
                        let deep = deep - if trodden(q) { 1.0 } else { 0.0 };
                        if deep > 0.5 {
                            let have = if p.s[i] == AIR { 0 } else { meta(p.s[i]) & 7 };
                            p.s[i] = st(SNOW_LAYER, ((deep - 0.5) as u16).min(4).max(have));
                        }
                    }
                }
            }
        }
        Some(p)
    }
    #[inline]
    fn st(&self, x: i32, y: i32, z: i32) -> State {
        self.s[px(x, y, z)]
    }
    /// Is there nothing between this cell and the sky?
    #[inline]
    fn open(&self, x: i32, y: i32, z: i32) -> bool {
        self.l[px(x, y, z)] >> 12 == 15 && self.l[px(x, (y + 1).min(32), z)] >> 12 == 15
    }
    /// Eighths of a block of new snow in this column.
    fn snow(&self, x: i32, z: i32) -> f32 {
        if self.deep.is_empty() { 0.0 } else { self.deep[((z + 1) * P + x + 1) as usize] }
    }
}

fn unpack(l: u16) -> [f32; 4] {
    [(l >> 8 & 15) as f32, (l >> 4 & 15) as f32, (l & 15) as f32, (l >> 12) as f32]
}

struct Face {
    n: (i32, i32, i32),
    r: (i32, i32, i32),
    u: (i32, i32, i32),
    /// 0 top, 1 side, 2 bottom
    t: usize,
}
const FACES: [Face; 6] = [
    Face { n: (0, 0, -1), r: (-1, 0, 0), u: (0, 1, 0), t: 1 },
    Face { n: (1, 0, 0), r: (0, 0, -1), u: (0, 1, 0), t: 1 },
    Face { n: (0, 0, 1), r: (1, 0, 0), u: (0, 1, 0), t: 1 },
    Face { n: (-1, 0, 0), r: (0, 0, 1), u: (0, 1, 0), t: 1 },
    Face { n: (0, 1, 0), r: (-1, 0, 0), u: (0, 0, 1), t: 0 },
    Face { n: (0, -1, 0), r: (-1, 0, 0), u: (0, 0, -1), t: 2 },
];

#[derive(Clone, Copy, PartialEq)]
struct Key {
    layer: u16,
    flags: u8,
    open: bool,
    l: [u16; 4],
    ao: [u8; 4],
}

const AO: [f32; 4] = [0.42, 0.62, 0.81, 1.0];

/// The side of a cell (as `closes` counts them) that lies this way.
fn side(d: (i32, i32, i32)) -> u8 {
    match d {
        (0, 0, -1) => 0,
        (1, 0, 0) => 1,
        (0, 0, 1) => 2,
        (-1, 0, 0) => 3,
        (0, 1, 0) => 4,
        _ => 5,
    }
}
/// Is there a board between a cell and its neighbour this way?
#[inline]
fn boarded(a: State, b: State, way: (i32, i32, i32)) -> bool {
    (a != AIR && closes(a) >> side(way) & 1 != 0) || (b != AIR && closes(b) >> side((-way.0, -way.1, -way.2)) & 1 != 0)
}

/// Light and occlusion at the four corners of a cube face.
fn corners(p: &Pad, x: i32, y: i32, z: i32, f: &Face) -> ([u16; 4], [u8; 4]) {
    let (ox, oy, oz) = (x + f.n.0, y + f.n.1, z + f.n.2);
    let mut l = [0u16; 4];
    let mut ao = [0u8; 4];
    // corner order: top-left, bottom-left, bottom-right, top-right
    for (i, (a, b)) in [(-1, 1), (-1, -1), (1, -1), (1, 1)].into_iter().enumerate() {
        let c = |a: i32, b: i32| px(ox + f.r.0 * a + f.u.0 * b, oy + f.r.1 * a + f.u.1 * b, oz + f.r.2 * a + f.u.2 * b);
        let (i0, i1, i2, i3) = (c(0, 0), c(a, 0), c(0, b), c(a, b));
        let (s1, s2, s3) = (full_opaque(p.s[i1]), full_opaque(p.s[i2]), full_opaque(p.s[i3]));
        ao[i] = if s1 && s2 { 0 } else { 3 - (s1 as u8 + s2 as u8 + s3 as u8) };
        let (wa, wb) = ((f.r.0 * a, f.r.1 * a, f.r.2 * a), (f.u.0 * b, f.u.1 * b, f.u.2 * b));
        let (s1, s2) = (s1 || boarded(p.s[i0], p.s[i1], wa), s2 || boarded(p.s[i0], p.s[i2], wb));
        let s3 = s3 || (s1 || boarded(p.s[i1], p.s[i3], wb)) && (s2 || boarded(p.s[i2], p.s[i3], wa));
        let mut sum = [0u32; 4];
        let mut n = 0;
        for (j, blocked) in [(i0, false), (i1, s1), (i2, s2), (i3, s3 || (s1 && s2))] {
            if !blocked {
                let v = p.l[j];
                for k in 0..4 {
                    sum[k] += (v >> (12 - 4 * k) & 15) as u32;
                }
                n += 1;
            }
        }
        let q = |k: usize| ((sum[k] * 2 / n + 1) / 2) as u16;
        l[i] = q(0) << 12 | q(1) << 8 | q(2) << 4 | q(3);
    }
    (l, ao)
}

fn vflags(q: &Fast) -> u8 {
    let mut v = 0;
    if q.flags & f::GLOW != 0 {
        v |= F_GLOW;
    }
    if q.flags & f::GRASS != 0 {
        v |= F_GRASS;
    }
    if q.flags & f::FOLIAGE != 0 {
        v |= F_LEAF;
    }
    if q.flags & f::WATER != 0 {
        v |= F_WATER;
    }
    if matches!(q.kind, Kind::Mat | Kind::Leaves) && super::tex::shuffles(q.layers[1]) {
        v |= F_SHUFFLE;
    }
    v
}

/// Corner lights of one cell, for smoothly lit odd shapes.
struct Cell([[f32; 4]; 8]);
impl Cell {
    fn new(p: &Pad, x: i32, y: i32, z: i32) -> Cell {
        let own = unpack(p.l[px(x, y, z)]);
        let mut c = [[0.0f32; 4]; 8];
        for (i, o) in c.iter_mut().enumerate() {
            let (dx, dy, dz) = ((i & 1) as i32 * 2 - 1, (i >> 1 & 1) as i32 * 2 - 1, (i >> 2 & 1) as i32 * 2 - 1);
            let mut n = [1.0f32; 4];
            *o = own;
            for (a, b, d) in [(dx, 0, 0), (0, dy, 0), (0, 0, dz), (dx, dy, 0), (0, dy, dz), (dx, 0, dz), (dx, dy, dz)] {
                let j = px(x + a, y + b, z + d);
                if !full_opaque(p.s[j]) {
                    let v = unpack(p.l[j]);
                    for k in 0..4 {
                        // (light loses a level a step: one that differs by more is behind something,
                        // and a roof is not to be darkened by the attic under it)
                        if (v[k] - own[k]).abs() <= 3.0 {
                            o[k] += v[k];
                            n[k] += 1.0;
                        }
                    }
                }
            }
            for (v, n) in o.iter_mut().zip(n) {
                *v /= n;
            }
        }
        Cell(c)
    }
    fn at(&self, x: f32, y: f32, z: f32) -> [f32; 4] {
        let (x, y, z) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0), z.clamp(0.0, 1.0));
        let mut o = [0.0; 4];
        for (i, c) in self.0.iter().enumerate() {
            let w = (if i & 1 == 1 { x } else { 1.0 - x }) * (if i & 2 == 2 { y } else { 1.0 - y }) * (if i & 4 == 4 { z } else { 1.0 - z });
            for k in 0..4 {
                o[k] += c[k] * w;
            }
        }
        o
    }
}

fn v3(t: (i32, i32, i32)) -> Vec3 {
    Vec3::new(t.0 as f32, t.1 as f32, t.2 as f32)
}

/// Emit an axis-aligned piece of a block with world-aligned texels.
#[allow(clippy::too_many_arguments)]
fn piece(m: &mut Mesh, p: &Pad, c: &Cell, at: (i32, i32, i32), b: &[f32; 6], layers: [u16; 3], fl: u8, tint: [u8; 3], hide: impl Fn(usize) -> bool) {
    let o = Vec3::new(at.0 as f32, at.1 as f32, at.2 as f32);
    let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let open = p.open(at.0, at.1, at.2);
    // fallen snow has no hard edges: its steps are not grounded like the steps of a stair
    let soft = super::tex::marks(layers[0]) & super::tex::SNOWY != 0;
    let fl = if soft { fl | F_MODEL } else { fl };
    for (fi, f) in FACES.iter().enumerate() {
        let (n, r, u) = (v3(f.n), v3(f.r), v3(f.u));
        let flush = match fi {
            0 => b[2] <= 0.001,
            1 => b[3] >= 0.999,
            2 => b[5] >= 0.999,
            3 => b[0] <= 0.001,
            4 => b[4] >= 0.999,
            _ => b[1] <= 0.001,
        };
        if flush && hide(fi) {
            continue;
        }
        let ce = mid + n * half;
        let (hr, hu) = (r * half, u * half);
        let v = [ce - hr + hu, ce - hr - hu, ce + hr - hu, ce + hr + hu];
        // texture coordinate: position within the block along right and down
        let uv = v.map(|q| {
            let a = q.dot(r.abs()) * r.dot(Vec3::ONE).signum();
            let d = q.dot(u.abs()) * u.dot(Vec3::ONE).signum();
            [if a < 0.0 || r.dot(Vec3::ONE) < 0.0 { 1.0 + a } else { a }, if u.dot(Vec3::ONE) < 0.0 { -d } else { 1.0 - d }]
        });
        let l = v.map(|q| {
            let s = q + n * 0.25;
            c.at(s.x, s.y, s.z)
        });
        // inner corners of stairs and slabs still want grounding
        let ao = v.map(|q| if soft { 1.0 } else if fi == 4 && q.y < 0.6 && !flush { 0.90 } else if fi != 4 && q.y < 0.02 && full_opaque(p.st(at.0 + f.n.0, at.1 - 1, at.2 + f.n.2)) { 0.78 } else { 1.0 });
        m.quad(v.map(|q| q + o), n, uv, layers[f.t], [fl; 4], l, ao, tint, open);
    }
}

/// New snow on what is not a whole block: on the treads of a stair and a roof, along a rail, on a post.
/// `deep` in eighths. It lies a texel proud of whatever it lies on.
fn cap(m: &mut Mesh, p: &Pad, c: &Cell, at: (i32, i32, i32), bx: &[[f32; 6]], deep: f32, near: impl Fn(usize) -> State) {
    let high = ((deep * 2.2).floor() / 32.0).clamp(0.0, 0.34);
    if high < 0.02 {
        return;
    }
    let white = [super::tex::id("snow"); 3];
    // where nothing stands beside it, it hangs over a little
    let lip = |i: usize| if near(i) == AIR { 1.0 / 32.0 } else { 0.0 };
    let lips = [lip(0), lip(1), lip(2), lip(3)];
    for (k, b) in bx.iter().enumerate() {
        // what stands on this piece covers part of it
        let over = bx.iter().enumerate().find(|(j, o)| *j != k && (o[1] - b[4]).abs() < 0.01 && o[0] < b[3] - 0.01 && o[3] > b[0] + 0.01 && o[2] < b[5] - 0.01 && o[5] > b[2] + 0.01).map(|v| v.1);
        let mut bare = vec![];
        match over {
            None => bare.push([b[0], b[2], b[3], b[5]]),
            Some(o) => {
                // the strips left and right of it, and before and behind
                if o[0] > b[0] + 0.01 { bare.push([b[0], b[2], o[0], b[5]]) }
                if o[3] < b[3] - 0.01 { bare.push([o[3], b[2], b[3], b[5]]) }
                if o[2] > b[2] + 0.01 { bare.push([o[0], b[2], o[3], o[2]]) }
                if o[5] < b[5] - 0.01 { bare.push([o[0], o[5], o[3], b[5]]) }
            }
        }
        for [x0, z0, x1, z1] in bare {
            // a rail holds less than a roof does
            let h = high.min((x1 - x0).min(z1 - z0) * 0.6);
            if h < 0.02 {
                continue;
            }
            let (e0, e1, e2, e3) = (if z0 <= 0.001 { lips[0] } else { 0.0 }, if x1 >= 0.999 { lips[1] } else { 0.0 }, if z1 >= 0.999 { lips[2] } else { 0.0 }, if x0 <= 0.001 { lips[3] } else { 0.0 });
            let q = [x0 - e3, b[4], z0 - e0, x1 + e1, b[4] + h, z1 + e2];
            piece(m, p, c, at, &q, white, F_SHUFFLE, [255; 3], |i| i == 5 || i < 4 && full_opaque(near(i)));
        }
    }
}

type StationCache = Mutex<FxHashMap<(Id, u8), Arc<Vec<Quad>>>>;
fn station_model(b: Id, culture: u8) -> Arc<Vec<Quad>> {
    static C: OnceLock<StationCache> = OnceLock::new();
    C.get_or_init(Default::default)
        .lock()
        .entry((b, culture))
        .or_insert_with(|| Arc::new(props::station(b, culture, b as u32 * 31 + culture as u32)))
        .clone()
}

/// A workstation as it stands in its cell: which way it is turned, about the middle of the floor, and its faces in texels.
pub(crate) fn stands_so(s: State) -> (Quat, Arc<Vec<Quad>>) {
    (Quat::from_rotation_y(-((meta(s) & 3) as f32) * std::f32::consts::FRAC_PI_2), station_model(id(s), (meta(s) >> 2) as u8))
}

fn put_model(out: &mut SectionMesh, quads: &[Quad], at: Vec3, yaw: Quat, small: bool, light: impl Fn(Vec3) -> [f32; 4]) {
    for q in quads {
        let p = q.p.map(|v| at + yaw * (v / 32.0));
        let n = yaw * q.n;
        let l = p.map(|v| light(v + n * 0.06));
        let m = if q.flags & Q_BLEND != 0 {
            &mut out.blend
        } else if small {
            &mut out.small
        } else if q.flags & Q_CUT != 0 {
            &mut out.cut
        } else {
            &mut out.solid
        };
        let fl = F_MODEL | if q.flags & Q_GLOW != 0 { F_GLOW } else { 0 };
        let low = if n.y > -0.5 { 1.0 } else { 0.7 };
        m.quad(p, n, q.uv.map(|v| [v.x, v.y]), q.layer, [fl; 4], l, [low; 4], q.tint, l[0][3] > 14.5);
    }
}

/// A model on its own, evenly lit.
pub fn loose(quads: &[Quad], light: [f32; 4]) -> SectionMesh {
    let mut out = SectionMesh::default();
    put_model(&mut out, quads, Vec3::ZERO, Quat::IDENTITY, false, |_| light);
    out
}

/// From how far off a section is looked at.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Look {
    /// Every corner of it has a light of its own.
    Near,
    /// From a hundred metres: every face has one light, in whole steps, and its corners are no darker than the rest of it. Then five
    /// faces out of six are part of a larger one.
    Far,
    /// The same without grass, cups and the furniture in the houses. None of that is drawn so far off, and in the middle of a city it
    /// is a third of everything there is to be made, handed over and kept.
    Bare,
}

/// Build one section. Positions are relative to the section's corner.
pub fn build(near: &[ColRef; 9], sy: i32) -> Option<SectionMesh> {
    build_for(near, sy, Look::Near)
}
pub fn build_for(near: &[ColRef; 9], sy: i32, look: Look) -> Option<SectionMesh> {
    let (far, bare) = (look != Look::Near, look == Look::Bare);
    let p = Pad::gather(near, sy)?;
    let ft = fast();
    let mut out = SectionMesh::default();
    let (cx, cz) = {
        let c = near[4].read();
        (c.cx, c.cz)
    };

    // ---- whole cubes, merged ----
    let mut mask: Vec<Option<Key>> = vec![None; 1024];
    for f in &FACES {
        for d in 0..32 {
            let mut any = false;
            for a in 0..32 {
                for b in 0..32 {
                    // d along the normal axis, a along right, b along up
                    let (x, y, z) = slot(f, d, a, b);
                    let s = p.st(x, y, z);
                    let i = (b * 32 + a) as usize;
                    mask[i] = None;
                    if s == AIR {
                        continue;
                    }
                    let q = facts(s);
                    if q.kind == Kind::Leaves {
                        // foliage is lit flat per face, so whole flanks of a crown merge
                        let j = px(x + f.n.0, y + f.n.1, z + f.n.2);
                        let n = p.s[j];
                        if !full_opaque(n) && ft[id(n) as usize].kind != Kind::Leaves {
                            let shade = if f.n.1 < 0 { 1 } else { 3 };
                            mask[i] = Some(Key { layer: q.layers[1], flags: vflags(q) | F_CROWN, open: p.l[j] >> 12 == 15, l: [p.l[j]; 4], ao: [shade; 4] });
                            any = true;
                        }
                        continue;
                    }
                    let cube = q.kind == Kind::Mat && meta(s) & 31 == shape::CUBE;
                    if !cube {
                        continue;
                    }
                    let n = p.st(x + f.n.0, y + f.n.1, z + f.n.2);
                    if full_opaque(n) || (n == s && q.flags & f::OPAQUE == 0) {
                        continue;
                    }
                    let (mut l, mut ao) = corners(&p, x, y, z, f);
                    if far {
                        let mean = |s: u32, step: u16| {
                            let v = l.iter().map(|v| v >> s & 15).sum::<u16>();
                            ((v + 2 * step) / (4 * step) * step).min(15) << s
                        };
                        let sky = l.iter().map(|v| v >> 12).sum::<u16>();
                        l = [mean(0, 3) | mean(4, 3) | mean(8, 3) | if sky >= 54 { 15 } else { (sky + 4) / 8 * 2 } << 12; 4];
                        ao = [if ao.iter().sum::<u8>() >= 8 { 3 } else { 2 }; 4];
                    }
                    let open = p.l[px(x + f.n.0, y + f.n.1, z + f.n.2)] >> 12 == 15;
                    mask[i] = Some(Key { layer: q.layers[f.t], flags: vflags(q), open, l, ao });
                    any = true;
                }
            }
            if !any {
                continue;
            }
            for b in 0..32usize {
                let mut a = 0usize;
                while a < 32 {
                    let Some(k) = mask[b * 32 + a] else {
                        a += 1;
                        continue;
                    };
                    let flat = k.l.iter().all(|v| *v == k.l[0]) && k.ao.iter().all(|v| *v == k.ao[0]);
                    let (mut w, mut h) = (1, 1);
                    if flat {
                        while a + w < 32 && mask[b * 32 + a + w] == Some(k) {
                            w += 1;
                        }
                        'grow: while b + h < 32 {
                            for i in 0..w {
                                if mask[(b + h) * 32 + a + i] != Some(k) {
                                    break 'grow;
                                }
                            }
                            h += 1;
                        }
                    }
                    for j in 0..h {
                        for i in 0..w {
                            mask[(b + j) * 32 + a + i] = None;
                        }
                    }
                    let (x, y, z) = slot(f, d, a as i32, b as i32);
                    let (n, r, u) = (v3(f.n), v3(f.r), v3(f.u));
                    // corner of the first cell, on its face, at the left and bottom
                    let c = Vec3::new(x as f32, y as f32, z as f32) + Vec3::splat(0.5) + n * 0.5 - r * 0.5 - u * 0.5;
                    let (wr, hu) = (r * w as f32, u * h as f32);
                    let v = [c + hu, c, c + wr, c + wr + hu];
                    let (w, h) = (w as f32, h as f32);
                    let uv = [[0.0, 0.0], [0.0, h], [w, h], [w, 0.0]];
                    let to = if k.flags & F_CROWN != 0 { &mut out.cut } else { &mut out.solid };
                    to.quad(v, n, uv, k.layer, [k.flags; 4], k.l.map(unpack), k.ao.map(|i| AO[i as usize]), [255; 3], k.open);
                    a += w as usize;
                }
            }
        }
    }

    let (cubes, holes) = (out.solid.pos.len(), out.cut.pos.len());

    // ---- everything that is not a plain cube ----
    let mut bx = Vec::with_capacity(8);
    for y in 0..32 {
        for z in 0..32 {
            for x in 0..32 {
                let s = p.st(x, y, z);
                if s == AIR {
                    continue;
                }
                let q = facts(s);
                let m = meta(s);
                if q.kind == Kind::Leaves || (q.kind == Kind::Mat && m & 31 == shape::CUBE) {
                    continue;
                }
                let nb = |i: usize| {
                    let f = &FACES[i];
                    p.st(x + f.n.0, y + f.n.1, z + f.n.2)
                };
                let cell = Cell::new(&p, x, y, z);
                let fl = vflags(q);
                let at = (x, y, z);
                let o = Vec3::new(x as f32, y as f32, z as f32);
                let (wx, wz) = (cx * 32 + x, cz * 32 + z);
                let open = p.open(x, y, z);
                let h = |k: i64| hash01(17, &[wx as i64, (sy * 32 + y) as i64, wz as i64, k]);
                match q.kind {
                    Kind::Mat | Kind::Glass => {
                        let v = m & 31;
                        let con = if (shape::STAIR..shape::PANEL).contains(&v) {
                            stair_form(s, |d| nb(d))
                        } else if matches!(v, shape::WALL | shape::FENCE | shape::PANE) {
                            (0..4).fold(0u8, |a, d| a | (joins(s, nb(d)) as u8) << d)
                        } else {
                            0
                        };
                        boxes(s, con, &mut bx);
                        let target = if q.kind == Kind::Glass {
                            if q.flags & f::CUT != 0 { &mut out.cut } else { &mut out.blend }
                        } else {
                            &mut out.solid
                        };
                        let level = matches!(v, shape::SLAB | shape::SLAB_TOP | shape::CARPET | shape::CUBE);
                        for b in &bx {
                            piece(target, &p, &cell, at, b, q.layers, fl, [255; 3], |i| {
                                let n = nb(i);
                                full_opaque(n) || (n == s && (level && i < 4 || q.kind == Kind::Glass && matches!(v, shape::CUBE | shape::PANE)))
                            });
                        }
                        let deep = p.snow(x, z) - if trodden(q) { 1.2 } else { 0.0 };
                        if deep > 0.5 && nb(4) == AIR && cold(p.l[px(x, y, z)]) && q.flags & f::GLOW == 0 && !matches!(v, shape::CARPET | shape::CEIL | shape::PANE) {
                            cap(&mut out.solid, &p, &cell, at, &bx, deep, nb);
                        }
                    }
                    Kind::Liquid => {
                        let above = ft[id(nb(4)) as usize].kind == Kind::Liquid;
                        let top = if above { 1.0 } else { 0.875 - (m & 7) as f32 * 0.11 };
                        let b = [0.0, 0.0, 0.0, 1.0, top, 1.0];
                        // a plant that stands under water: the water, and the plant in it
                        let sunk = q.flags & f::CUT != 0;
                        let layers = if sunk { [super::tex::id("water"); 3] } else { q.layers };
                        if sunk && !bare {
                            let a = h(4) * 3.0;
                            for k in 0..2 {
                                let q2 = a + k as f32 * std::f32::consts::FRAC_PI_2;
                                let d = Vec3::new(q2.cos(), 0.0, q2.sin()) * 0.48;
                                let c = Vec3::new(0.5 + (h(2) - 0.5) * 0.2, 0.0, 0.5 + (h(3) - 0.5) * 0.2);
                                let v = [c - d + Vec3::Y, c - d, c + d, c + d + Vec3::Y];
                                out.plant.quad(v.map(|t| t + o), Vec3::Y, [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], q.layers[0], [F_SWAY, 0, 0, F_SWAY], v.map(|t| cell.at(t.x, t.y, t.z)), [1.0; 4], [255; 3], false);
                            }
                        }
                        piece(&mut out.blend, &p, &cell, at, &b, layers, fl, [255; 3], |i| {
                            let n = nb(i);
                            full_opaque(n) || ft[id(n) as usize].kind == Kind::Liquid
                        });
                        if !above && !full_opaque(nb(4)) {
                            // the hidden top face when flush was skipped by height
                        }
                    }
                    Kind::Plant | Kind::Crop => {
                        let i = id(s);
                        // snow lies between the stalks, and in the end over them
                        let deep = if cold(p.l[px(x, y, z)]) && full_opaque(nb(5)) { p.snow(x, z) } else { 0.0 };
                        if deep > 0.5 {
                            let level = ((deep - 0.5) as u16).min(4);
                            piece(&mut out.solid, &p, &cell, at, &[0.0, 0.0, 0.0, 1.0, (level + 1) as f32 / 8.0, 1.0], [super::tex::id("snow"); 3], F_SHUFFLE, [255; 3], |k| k == 5 || k < 4 && full_opaque(nb(k)));
                            if level >= 3 && matches!(i, SHORT_GRASS | FERN) {
                                continue;
                            }
                        }
                        if bare && i != FIRE {
                            continue;
                        }
                        let tall = match i {
                            TALL_GRASS | DRY_GRASS | REED => 1.35 + 0.25 * h(1),
                            LAVENDER | SUNFLOWER => 1.15 + 0.2 * h(1),
                            SHORT_GRASS | FERN => 0.75 + 0.35 * h(1),
                            FIRE => 1.0,
                            _ => 0.85 + 0.15 * h(1),
                        };
                        let l0 = cell.at(0.5, 0.3, 0.5);
                        let l1 = cell.at(0.5, 0.9, 0.5);
                        let layer = if q.kind == Kind::Crop { q.layers[((m & 7) as usize * 3 / 8).min(2)] } else { q.layers[1] };
                        let mut plane = |a: Vec3, b: Vec3| {
                            let up = Vec3::Y * tall;
                            let v = [a + up, a, b, b + up].map(|t| t + o);
                            let n = Vec3::Y; // lit like the ground they grow from
                            let g = fl | if i == FIRE { 0 } else { F_SWAY };
                            let to = if i == FIRE { &mut out.cut } else { &mut out.plant };
                            to.quad(v, n, [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], layer, [g, fl, fl, g], [l1, l0, l0, l1], [1.0, 0.72, 0.72, 1.0], [255; 3], open);
                        };
                        if q.kind == Kind::Crop {
                            for t in [0.22, 0.78] {
                                plane(Vec3::new(0.0, 0.0, t), Vec3::new(1.0, 0.0, t));
                                plane(Vec3::new(t, 0.0, 0.0), Vec3::new(t, 0.0, 1.0));
                            }
                        } else {
                            let (jx, jz) = ((h(2) - 0.5) * 0.3, (h(3) - 0.5) * 0.3);
                            let c = Vec3::new(0.5 + jx, 0.0, 0.5 + jz);
                            let n = 2;
                            for k in 0..n {
                                let a = h(4) * 0.8 + k as f32 * std::f32::consts::PI / n as f32;
                                let d = Vec3::new(a.cos(), 0.0, a.sin()) * 0.52;
                                plane(c - d, c + d);
                            }
                        }
                    }
                    Kind::Door => {
                        boxes(s, 0, &mut bx);
                        let t = if q.flags & f::CUT != 0 { &mut out.cut } else if id(s) == DOOR_GLASS || id(s) == DOOR_BIO { &mut out.blend } else { &mut out.solid };
                        // the upper half has a face of its own
                        let face = q.layers[if m & 8 != 0 { 0 } else { 1 }];
                        piece(t, &p, &cell, at, &bx[0], [face; 3], fl | F_MODEL, [255; 3], |_| false);
                        if m & 8 == 0 {
                            // handle, on the lower half
                            let b = bx[0];
                            let (ex, ez) = (b[3] - b[0], b[5] - b[2]);
                            let knob = if ex > ez { [0.10, 0.92, b[2] - 0.05, 0.17, 1.0, b[5] + 0.05] } else { [b[0] - 0.05, 0.92, 0.10, b[3] + 0.05, 1.0, 0.17] };
                            let br = super::tex::id("brass");
                            piece(&mut out.solid, &p, &cell, at, &knob, [br; 3], F_MODEL, [255; 3], |_| false);
                        }
                    }
                    Kind::Ladder => {
                        let d = m & 3;
                        let place = |a0: f32, y0: f32, a1: f32, y1: f32, t0: f32, t1: f32| match d {
                            0 => [a0, y0, t0, a1, y1, t1],
                            2 => [a0, y0, 1.0 - t1, a1, y1, 1.0 - t0],
                            1 => [1.0 - t1, y0, a0, 1.0 - t0, y1, a1],
                            _ => [t0, y0, a0, t1, y1, a1],
                        };
                        for a in [0.14, 0.78] {
                            piece(&mut out.solid, &p, &cell, at, &place(a, 0.0, a + 0.09, 1.0, 0.02, 0.11), q.layers, F_MODEL, [255; 3], |_| false);
                        }
                        for k in 0..3 {
                            let yy = 0.12 + k as f32 / 3.0;
                            piece(&mut out.solid, &p, &cell, at, &place(0.10, yy, 0.90, yy + 0.08, 0.05, 0.14), q.layers, F_MODEL, [225; 3], |_| false);
                        }
                    }
                    Kind::Torch => {
                        let w = 0.045 + if id(s) == CANDLE { 0.02 } else { 0.0 };
                        let top = if id(s) == CANDLE { 0.32 } else { 0.55 };
                        // leans off the wall when it has one
                        let (ox, oz) = match m & 7 { 1 => (0.0, -0.36), 2 => (0.36, 0.0), 3 => (0.0, 0.36), 4 => (-0.36, 0.0), _ => (0.0, 0.0) };
                        let y0 = if m & 7 > 0 { 0.2 } else { 0.0 };
                        let b = [0.5 - w + ox, y0, 0.5 - w + oz, 0.5 + w + ox, y0 + top, 0.5 + w + oz];
                        piece(&mut out.solid, &p, &cell, at, &b, q.layers, F_MODEL, [255; 3], |_| false);
                        if unlit(s) {
                            continue;
                        }
                        let hot = [[15.0, 13.0, 9.0, 0.0]; 4];
                        for (dx, dz) in [(0.13, 0.0), (0.0, 0.13)] {
                            let c = o + Vec3::new(0.5 + ox, y0 + top - 0.02, 0.5 + oz);
                            let r = Vec3::new(dx, 0.0, dz);
                            let v = [c - r + Vec3::Y * 0.3, c - r, c + r, c + r + Vec3::Y * 0.3];
                            out.cut.quad(v, Vec3::Y, [[0.12, 0.0], [0.12, 1.0], [0.88, 1.0], [0.88, 0.0]], q.layers[0], [F_GLOW | F_SWAY, F_GLOW, F_GLOW, F_GLOW | F_SWAY], hot, [1.0; 4], [255; 3], false);
                        }
                    }
                    Kind::Lantern => {
                        let hang = m & 1 == 1;
                        let y0 = if hang { 0.22 } else { 0.0 };
                        let hot = Cell([[15.0, 13.0, 9.0, 4.0]; 8]);
                        let (by, glow) = if unlit(s) { (&cell, 0) } else { (&hot, F_GLOW) };
                        piece(&mut out.solid, &p, by, at, &[0.32, y0 + 0.06, 0.32, 0.68, y0 + 0.44, 0.68], [q.layers[1]; 3], glow | F_MODEL, [255; 3], |_| false);
                        let cap = [q.layers[0]; 3];
                        piece(&mut out.solid, &p, &cell, at, &[0.29, y0 + 0.44, 0.29, 0.71, y0 + 0.52, 0.71], cap, F_MODEL, [255; 3], |_| false);
                        piece(&mut out.solid, &p, &cell, at, &[0.29, y0, 0.29, 0.71, y0 + 0.06, 0.71], cap, F_MODEL, [255; 3], |_| false);
                        if hang {
                            piece(&mut out.solid, &p, &cell, at, &[0.48, y0 + 0.52, 0.48, 0.52, 1.0, 0.52], cap, F_MODEL, [255; 3], |_| false);
                        }
                    }
                    Kind::Rail => {
                        let xway = m & 1 == 1;
                        for k in 0..3 {
                            let t = 0.08 + k as f32 * 0.33;
                            let b = if xway { [t, 0.0, 0.05, t + 0.18, 0.06, 0.95] } else { [0.05, 0.0, t, 0.95, 0.06, t + 0.18] };
                            piece(&mut out.solid, &p, &cell, at, &b, [q.layers[1]; 3], F_MODEL, [255; 3], |_| false);
                        }
                        for t in [0.17, 0.75] {
                            let b = if xway { [0.0, 0.06, t, 1.0, 0.14, t + 0.08] } else { [t, 0.06, 0.0, t + 0.08, 0.14, 1.0] };
                            piece(&mut out.solid, &p, &cell, at, &b, [q.layers[0]; 3], F_MODEL, [255; 3], |_| false);
                        }
                    }
                    Kind::Layer | Kind::Flat => {
                        let top = if q.kind == Kind::Flat { 0.02 } else { ((m & 7) + 1) as f32 / 8.0 };
                        let t = if q.kind == Kind::Flat { &mut out.cut } else { &mut out.solid };
                        piece(t, &p, &cell, at, &[0.0, 0.0, 0.0, 1.0, top, 1.0], q.layers, fl, [255; 3], |i| {
                            let n = nb(i);
                            i == 5 || (full_opaque(n) && i != 4) || (q.kind == Kind::Flat && i < 4)
                        });
                    }
                    Kind::Vine => {
                        let e = 0.04;
                        let (a, b) = match m & 3 {
                            0 => (Vec3::new(1.0, 0.0, e), Vec3::new(0.0, 0.0, e)),
                            1 => (Vec3::new(1.0 - e, 0.0, 1.0), Vec3::new(1.0 - e, 0.0, 0.0)),
                            2 => (Vec3::new(0.0, 0.0, 1.0 - e), Vec3::new(1.0, 0.0, 1.0 - e)),
                            _ => (Vec3::new(e, 0.0, 0.0), Vec3::new(e, 0.0, 1.0)),
                        };
                        let v = [a + Vec3::Y, a, b, b + Vec3::Y];
                        let n = (b - a).cross(Vec3::Y);
                        out.cut.quad(v.map(|t| t + o), n, [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], q.layers[1], [fl; 4], v.map(|t| cell.at(t.x, t.y, t.z)), [1.0; 4], [255; 3], open);
                    }
                    Kind::Chain => {
                        for (a, b) in [(Vec3::new(0.15, 0.0, 0.15), Vec3::new(0.85, 0.0, 0.85)), (Vec3::new(0.85, 0.0, 0.15), Vec3::new(0.15, 0.0, 0.85))] {
                            let v = [a + Vec3::Y, a, b, b + Vec3::Y];
                            out.cut.quad(v.map(|t| t + o), Vec3::Z, [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], q.layers[1], [fl; 4], v.map(|t| cell.at(t.x, t.y, t.z)), [1.0; 4], [255; 3], open);
                        }
                    }
                    Kind::Model => {
                        let quads = station_model(id(s), (m >> 2) as u8);
                        // facing 0 looks north, the way models are built
                        let yaw = Quat::from_rotation_y(-((m & 3) as f32) * std::f32::consts::FRAC_PI_2);
                        let l = |v: Vec3| {
                            let r = v - o;
                            cell.at(r.x, r.y, r.z)
                        };
                        put_model(&mut out, &quads, o + Vec3::new(0.5, 0.0, 0.5), yaw, false, l);
                    }
                    Kind::Air | Kind::Leaves => {}
                }
            }
        }
    }

    // ---- loose objects ----
    let c = near[4].read();
    for pr in &c.props {
        // (a machine with joints is nothing that stands about in the ground: whoever moves it draws all of it. From far off it is only what it looks like)
        if (pr.pos[1] as i32) >> 5 != sy || !far && super::rig::of(pr.kind).is_some() {
            continue;
        }
        let at = Vec3::new(pr.pos[0] - (cx * 32) as f32, pr.pos[1] - (sy * 32) as f32, pr.pos[2] - (cz * 32) as f32);
        let light = |v: Vec3| -> [f32; 4] {
            let (x, y, z) = (v.x.floor() as i32, (v.y + 0.02).floor() as i32, v.z.floor() as i32);
            let (x, y, z) = (x.clamp(-1, 32), y.clamp(-1, 32), z.clamp(-1, 32));
            let mut best = unpack(p.l[px(x, y, z)]);
            if full_opaque(p.s[px(x, y, z)]) {
                // hung on a wall: borrow the light of the room
                let (mx, my, mz) = ((at.x.floor() as i32).clamp(-1, 32), ((at.y + 0.3).floor() as i32).clamp(-1, 32), (at.z.floor() as i32).clamp(-1, 32));
                best = unpack(p.l[px(mx, my, mz)]);
            }
            best
        };
        // a cup casts no shadow worth having, nor does anything with a roof over it, and nobody sees
        // either from the next street
        let d = pr.def();
        let small = light(at + Vec3::Y * 0.3)[3] < 14.5 || d.carry || d.size.iter().all(|v| *v < 27.0);
        if small && bare {
            continue;
        }
        let quads = props::still(pr.kind, pr.culture, pr.tier, pr.seed, pr.fill);
        put_model(&mut out, &quads, at, Quat::from_rotation_y(pr.yaw), small, light);
    }
    (out.hull, out.fence) = (Hull::of(&p, &out.solid, cubes), out.cut.since(holes));
    Some(out)
}

/// Cell coordinates for depth `d`, columns `a` along right, rows `b` along up.
#[inline]
fn slot(f: &Face, d: i32, a: i32, b: i32) -> (i32, i32, i32) {
    let e = |s: i32, v: i32| if s > 0 { v } else if s < 0 { 31 - v } else { 0 };
    let nd = |s: i32| if s != 0 { d } else { 0 };
    (
        nd(f.n.0) + e(f.r.0, a) + e(f.u.0, b),
        nd(f.n.1) + e(f.r.1, a) + e(f.u.1, b),
        nd(f.n.2) + e(f.r.2, a) + e(f.u.2, b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::light;
    use parking_lot::RwLock;

    /// From afar nothing is missing but what is not drawn from there: grass, cups, and the chairs in the houses. And where there is
    /// nothing else there is nothing at all, which is not to be taken for an empty room when one comes nearer.
    #[test]
    fn from_afar_nobody_misses_the_cups() {
        use crate::world::props::{p, Prop};
        let near = field(|x, y, z| match y {
            0..8 => if x == 3 && y == 7 { WATER } else { OAK },
            8 if x > 20 && z > 20 => TALL_GRASS,
            // a house, open to the south, with a table in it
            8..12 if (5..15).contains(&x) && z == 5 || (x == 5 || x == 14) && (5..15).contains(&z) => OAK,
            12 if (5..15).contains(&x) && (5..15).contains(&z) => OAK,
            31 => if x < 4 && z < 4 { OAK } else { AIR },
            _ => AIR,
        });
        let thing = |kind: u16, at: [f32; 3]| Prop { id: 0, kind, pos: at, yaw: 0.0, culture: 0, tier: 2, seed: 7, fill: 1.0, owner: 0 };
        // a table in the house and one in the open, a mug on each; and one that somebody has left on the roof, at the very bottom of the next section
        near[4].write().props = vec![thing(p::TABLE, [9.5, 8.0, 9.5]), thing(p::MUG, [9.5, 8.9, 9.5]), thing(p::TABLE, [24.5, 8.0, 9.5]), thing(p::MUG, [24.5, 8.9, 9.5]), thing(p::MUG, [2.5, 32.0, 2.5])];
        let (whole, bare) = (build_for(&near, 0, Look::Far).expect("a field"), build_for(&near, 0, Look::Bare).expect("a field"));
        assert!(!whole.small.idx.is_empty() && !whole.plant.idx.is_empty() && bare.small.idx.is_empty() && bare.plant.idx.is_empty());
        for (a, b) in [(&whole.solid, &bare.solid), (&whole.cut, &bare.cut), (&whole.blend, &bare.blend), (&whole.fence, &bare.fence)] {
            assert!(a.pos == b.pos && a.idx == b.idx && a.light == b.light);
        }
        assert!(whole.hull.pos == bare.hull.pos && whole.hull.idx == bare.hull.idx, "it throws the same shadows");
        // (the table in the open is as large as a cart, and is seen from there)
        let table = |m: &SectionMesh| m.solid.info.iter().filter(|i| i[2] & F_MODEL != 0).count();
        assert!(table(&bare) > 0 && table(&bare) == table(&whole));
        assert!(build_for(&near, 1, Look::Far).is_some_and(|m| !m.is_empty()) && build_for(&near, 1, Look::Bare).is_none_or(|m| m.is_empty()));
    }
    fn field(f: impl Fn(i32, i32, i32) -> State) -> [ColRef; 9] {
        let near: [ColRef; 9] = std::array::from_fn(|i| {
            let (cx, cz) = (i as i32 % 3 - 1, i as i32 / 3 - 1);
            let mut c = Column::empty(cx, cz);
            for y in 0..64 {
                for z in 0..32 {
                    for x in 0..32 {
                        c.set(x, y, z, f(cx * 32 + x, y, cz * 32 + z));
                    }
                }
            }
            c.rebuild_top();
            std::sync::Arc::new(RwLock::new(c))
        });
        let l = light::solve(&near, &mut Default::default());
        near[4].write().light = l;
        near
    }

    #[test]
    fn flat_ground_merges() {
        let n = field(|_, y, _| if y < 10 { STONE } else { AIR });
        let m = build(&n, 0).unwrap();
        assert_eq!(m.solid.idx.len(), 6, "one big quad for the whole top");
        assert!(build(&n, 1).is_none());
    }

    /// A wall throws the same shadow whatever it is made of, also of what light comes through: the cloth of an awning, the glass of a lamp.
    #[test]
    fn cloth_and_lamps_throw_a_shadow() {
        let of = |s: State| {
            let n = field(|x, y, z| if y < 10 { STONE } else if z == 12 && y < 20 && (6..20).contains(&x) { s } else { AIR });
            build(&n, 0).expect("a wall").hull.pos
        };
        let brick = of(RED_BRICK);
        assert!(brick.len() > 12);
        for s in [AWNING_RED, AWNING_OCHRE, LAMP_WARM, LAMP_STREET, LEAVES_OAK] {
            assert_eq!(of(s), brick, "{}", BLOCKS[id(s) as usize].name);
        }
    }

    #[test]
    fn faces_wind_outward() {
        let n = field(|x, y, z| if (x, y, z) == (5, 5, 5) { STONE } else if (x, y, z) == (9, 5, 9) { st(OAK, shape::STAIR) } else { AIR });
        let m = build(&n, 0).unwrap().solid;
        for t in m.idx.chunks(3) {
            let v: Vec<Vec3> = t.iter().map(|i| Vec3::from(m.pos[*i as usize])).collect();
            let g = (v[1] - v[0]).cross(v[2] - v[0]).normalize();
            let nn = Vec3::from(m.nrm[t[0] as usize]);
            // Godot wants clockwise fronts, so the geometric normal is reversed
            assert!(g.dot(nn) < -0.99, "{g} {nn}");
        }
    }

    #[test]
    fn snow_lies_on_rails_and_roofs_and_between_the_grass() {
        let n = field(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 4 => GRASS,
            (4, 4, 4) => TALL_GRASS,
            (8, 4, 4) => st(OAK, shape::FENCE),
            (12, 4, 4) => st(ROOF_RED, shape::STAIR),
            // and one that has a lid on it
            (20, 4, 20) => st(ROOF_RED, shape::STAIR),
            (18..=22, 9, 18..=22) => STONE,
            _ => AIR,
        });
        let white = |n: &[ColRef; 9]| {
            let snow = crate::world::tex::id("snow");
            let m = build(n, 0).unwrap().solid;
            // how high it reaches over each cell, from the triangles that look up
            let mut top = FxHashMap::<(i32, i32), f32>::default();
            for q in 0..m.pos.len() / 4 {
                let i = q * 4;
                if m.info[i][0] as u16 | (m.info[i][1] as u16) << 8 != snow || m.nrm[i][1] < 0.5 {
                    continue;
                }
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for p in &m.pos[i..i + 4] {
                    (lo, hi) = ([lo[0].min(p[0]), lo[1].min(p[2])], [hi[0].max(p[0]), hi[1].max(p[2])]);
                }
                for z in (lo[1] + 0.1).floor() as i32..=(hi[1] - 0.1).floor() as i32 {
                    for x in (lo[0] + 0.1).floor() as i32..=(hi[0] - 0.1).floor() as i32 {
                        let t = top.entry((x, z)).or_insert(0.0);
                        *t = t.max(m.pos[i][1]);
                    }
                }
            }
            top
        };
        assert!(white(&n).is_empty());
        n.iter().for_each(|c| c.write().white = 6);
        let t = white(&n);
        let at = |x: i32, z: i32| t.get(&(x, z)).copied().unwrap_or(0.0);
        assert!(at(30, 30) > 4.1, "on open ground");
        assert!(at(4, 4) > 4.1, "round the stalks of the grass");
        assert!(at(8, 4) > 5.0, "on the post of a fence: {}", at(8, 4));
        assert!(at(12, 4) > 5.0, "on the upper step of a stair: {}", at(12, 4));
        assert!(at(20, 20) == 0.0 || at(20, 20) > 9.0, "nothing under a roof: {}", at(20, 20));
    }

    #[test]
    fn everything_meshes() {
        let n = field(|x, y, z| {
            if y != 4 || !(0..32).contains(&x) || !(0..32).contains(&z) {
                return if y < 4 { DIRT } else { AIR };
            }
            let i = (z * 32 + x) as usize;
            if i < COUNT { st(i as u16, 0) } else { st(OAK, (i % 28) as u16) }
        });
        let t = std::time::Instant::now();
        let m = build(&n, 0).unwrap();
        eprintln!("busy section: {:.1} ms, {} tris", t.elapsed().as_secs_f32() * 1000.0, (m.solid.idx.len() + m.cut.idx.len() + m.blend.idx.len()) / 3);
        for q in [&m.solid, &m.cut, &m.blend] {
            assert!(!q.idx.is_empty());
            assert!(q.uv.iter().all(|u| u.iter().all(|v| (-0.1..64.1).contains(v))));
            assert!(q.info.iter().all(|i| (i[0] as usize | (i[1] as usize) << 8) < crate::world::tex::all().len()));
        }
    }

    /// And every lamp there is, when it is out: grey, and nothing about it burns.
    #[test]
    fn a_lamp_that_is_out_meshes() {
        let lamps: Vec<u16> = (0..COUNT as u16).filter(|i| lamp(*i)).collect();
        assert!(lamps.len() > 10);
        let of = |on: bool| build(&field(|x, y, z| {
            if y != 4 || !(0..32).contains(&x) || !(0..32).contains(&z) || (x + z) % 2 == 1 {
                return if y < 4 { DIRT } else { AIR };
            }
            lit(st(lamps[(z * 32 + x) as usize / 2 % lamps.len()], 0), on)
        }), 0).unwrap();
        let (day, night) = (of(true), of(false));
        let layers = |m: &SectionMesh| { let mut v: Vec<u16> = [&m.solid, &m.cut, &m.blend].iter().flat_map(|q| q.info.iter().map(|i| i[0] as u16 | (i[1] as u16) << 8)).collect(); v.sort(); v.dedup(); v };
        assert!(layers(&day) != layers(&night) && layers(&night).iter().any(|l| *l as usize >= super::super::tex::names().count()), "the grey twins are used");
    }
}
