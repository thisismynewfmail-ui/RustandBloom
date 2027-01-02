//! Corners and the faces between them.
//!
//! Everything is made of sheets: rows and columns of corners, told one by one. Light is laid over a sheet as if it were as smooth as what it stands for, and breaks only where one sheet
//! ends and another begins (`Dot::smooth`). Besides the way it looks every corner knows which way the line round the figure is drawn from there ([`Surf::ink`]): that goes round corners
//! in one piece, whatever the light does, and so it never tears.

use crate::bones::Spread;
use crate::math::*;
use glam::{Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;

/// What a corner follows: up to four bones, and how much of each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold(pub [(u8, f32); 4]);
impl Hold {
    pub fn one(b: u8) -> Hold {
        Hold([(b, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)])
    }
    /// So much of the second, and the rest of the first.
    pub fn two(a: u8, b: u8, t: f32) -> Hold {
        let t = t.clamp(0.0, 1.0);
        Hold([(a, 1.0 - t), (b, t), (0, 0.0), (0, 0.0)])
    }
    pub fn many(v: &[(u8, f32)]) -> Hold {
        let mut q: Vec<(u8, f32)> = Vec::with_capacity(8);
        for (b, w) in v.iter().filter(|x| x.1 > 1e-4) {
            match q.iter_mut().find(|x| x.0 == *b) { Some(x) => x.1 += w, None => q.push((*b, *w)) }
        }
        q.sort_by(|a, b| b.1.total_cmp(&a.1));
        q.truncate(4);
        let all: f32 = q.iter().map(|x| x.1).sum::<f32>().max(1e-5);
        let mut out = [(0u8, 0.0f32); 4];
        for (o, (b, w)) in out.iter_mut().zip(q) { *o = (b, w / all); }
        Hold(out)
    }
    pub fn mix(&self, o: &Hold, t: f32) -> Hold {
        if t <= 0.0 { return *self; }
        if t >= 1.0 { return *o; }
        let v: Vec<(u8, f32)> = self.0.iter().map(|(b, w)| (*b, w * (1.0 - t))).chain(o.0.iter().map(|(b, w)| (*b, w * t))).collect();
        Hold::many(&v)
    }
}

/// How something takes the light (`person_real.gdshaderinc` has the same list).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Stuff { Skin, #[default] Cloth, Silk, Leather, Metal, Hair, Gloss, Glow, Glass, Fur }

/// A corner.
#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub p: Vec3,
    pub uv: Vec2,
    pub hold: Hold,
    /// what its colour is multiplied with: shade where little light gets to
    pub c: Vec3,
    pub stuff: Stuff,
    /// how thick the line round it is, 0..1
    pub line: f32,
    /// the light is smooth over everything that has the same number, and the line over everything that has the same `part`
    pub smooth: u32,
    pub part: u32,
    /// which way it looks, when somebody knows better than the faces round it
    pub n: Option<Vec3>,
}

/// A surface that is done.
#[derive(Default, Clone, Debug)]
pub struct Surf {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    /// which way the line is drawn
    pub ink: Vec<[f32; 4]>,
    pub uv: Vec<[f32; 2]>,
    /// colour; and in the last one what it is made of (the upper half) and how thick its line is (the lower)
    pub col: Vec<[u8; 4]>,
    pub bone: Vec<[u8; 4]>,
    pub wgt: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

/// What all corners of a sheet have in common.
#[derive(Clone, Copy, Debug)]
pub struct Make {
    pub stuff: Stuff,
    pub line: f32,
    pub smooth: u32,
    pub part: u32,
}

/// How the edges of a piece of cloth are finished: how thick it is, how far its inside is to be seen, and on which of its sides (top, bottom, and the two beside them).
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub thick: f32,
    pub deep: f32,
    pub on: [bool; 4],
}
pub const RAW: Edge = Edge { thick: 0.0, deep: 0.0, on: [false; 4] };

#[derive(Default, Clone)]
pub struct Mesh {
    pub dots: Vec<Dot>,
    pub tris: Vec<[u32; 3]>,
    count: u32,
}

fn cell(p: Vec3) -> (i32, i32, i32) {
    ((p.x * 400.0).round() as i32, (p.y * 400.0).round() as i32, (p.z * 400.0).round() as i32)
}

impl Mesh {
    /// A number nobody has had yet, for `Dot::smooth` or `Dot::part`.
    pub fn fresh(&mut self) -> u32 {
        self.count += 1;
        self.count
    }
    pub fn make(&mut self, stuff: Stuff, line: f32) -> Make {
        let n = self.fresh();
        Make { stuff, line, smooth: n, part: n }
    }
    pub fn dot(&mut self, d: Dot) -> u32 {
        self.dots.push(d);
        self.dots.len() as u32 - 1
    }
    /// Four corners, counter-clockwise as one sees them from outside.
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        let p = |i: u32| self.dots[i as usize].p;
        // (cut across where it is shorter)
        if (p(a) - p(c)).length_squared() <= (p(b) - p(d)).length_squared() {
            self.tris.extend([[a, b, c], [a, c, d]]);
        } else {
            self.tris.extend([[a, b, d], [b, c, d]]);
        }
    }

    /// Rows from above, columns from left to right as one sees it from outside. What `f` is told: which row, and which column.
    pub fn grid(&mut self, rows: usize, cols: usize, m: Make, mut f: impl FnMut(usize, usize) -> (Vec3, Vec2, Hold, Vec3)) -> u32 {
        let first = self.dots.len() as u32;
        for i in 0..rows { for j in 0..cols {
            let (p, uv, hold, c) = f(i, j);
            self.dots.push(Dot { p, uv, hold, c, stuff: m.stuff, line: m.line, smooth: m.smooth, part: m.part, n: None });
        } }
        let at = |i: usize, j: usize| first + (i * cols + j) as u32;
        for i in 1..rows { for j in 1..cols { self.quad(at(i - 1, j - 1), at(i, j - 1), at(i, j), at(i - 1, j)); } }
        first
    }

    /// The same, and it has a thickness: along its edges one sees that it is folded in, and a little of its inside.
    pub fn cloth(&mut self, rows: usize, cols: usize, m: Make, e: Edge, mut f: impl FnMut(usize, usize) -> (Vec3, Vec2, Hold, Vec3)) -> u32 {
        let first = self.grid(rows, cols, m, &mut f);
        if e.thick <= 0.0 { return first; }
        let at = |i: usize, j: usize| (first as usize) + i * cols + j;
        let p = |s: &Mesh, i: usize, j: usize| s.dots[at(i, j)].p;
        let wrap = (p(self, rows / 2, 0) - p(self, rows / 2, cols - 1)).length() < 1e-3;
        // (which way it looks at a place on its edge, and which way is into the middle of it)
        let look = |s: &Mesh, i: usize, j: usize| -> Vec3 {
            let (i0, i1) = (i.saturating_sub(1), (i + 1).min(rows - 1));
            let (j0, j1) = if wrap { (if j == 0 { cols - 2 } else { j - 1 }, if j == cols - 1 { 1 } else { j + 1 }) } else { (j.saturating_sub(1), (j + 1).min(cols - 1)) };
            (p(s, i1, j) - p(s, i0, j)).cross(p(s, i, j1) - p(s, i, j0)).normalize_or(Vec3::Y)
        };
        let inner = Make { smooth: self.fresh(), ..m };
        let side = |s: &mut Mesh, n: usize, place: &dyn Fn(usize, usize) -> (usize, usize), flip: bool, steps: usize| {
            // four lines along the edge: as it is, bent over, in by its thickness, and as far in as one sees
            let base = s.dots.len() as u32;
            for k in 0..n {
                let (i, j) = place(k, 0);
                let (i2, j2) = place(k, steps.max(1));
                let d = s.dots[at(i, j)];
                let (nrm, into) = (look(s, i, j), (p(s, i2, j2) - d.p).normalize_or(Vec3::NEG_Y));
                let deep = e.deep.min((p(s, i2, j2) - d.p).length());
                // (the line goes round the outside of it: one round the inside as well would be a second one beside the first)
                for (q, sh, line) in [(d.p, 0.96, 0.8), (d.p - nrm * e.thick * 0.5 - into * e.thick * 0.35, 0.9, 0.0), (d.p - nrm * e.thick, 0.72, 0.0), (d.p - nrm * e.thick + into * deep, 0.5, 0.0)] {
                    s.dots.push(Dot { p: q, c: d.c * sh, smooth: inner.smooth, n: None, line: d.line * line, ..d });
                }
            }
            for k in 1..n as u32 { for q in 0..3u32 {
                let c = |k: u32, q: u32| base + k * 4 + q;
                if flip { s.quad(c(k - 1, q), c(k, q), c(k, q + 1), c(k - 1, q + 1)); } else { s.quad(c(k, q), c(k - 1, q), c(k - 1, q + 1), c(k, q + 1)); }
            } }
        };
        let some = |n: usize| (n / 6).clamp(1, 4);
        if e.on[0] { side(self, cols, &|k, s| (s.min(rows - 1), k), false, some(rows)); }
        if e.on[1] { side(self, cols, &|k, s| (rows - 1 - s.min(rows - 1), k), true, some(rows)); }
        if e.on[2] { side(self, rows, &|k, s| (k, s.min(cols - 1)), true, some(cols)); }
        if e.on[3] { side(self, rows, &|k, s| (k, cols - 1 - s.min(cols - 1)), false, some(cols)); }
        first
    }

    /// A block with its edges taken off: buckles, buttons that are not round, soles, straps. `round`: how much is taken off; `taper`: how wide and how deep its lower end is of its upper.
    #[allow(clippy::too_many_arguments)]
    pub fn block(&mut self, at: Vec3, size: Vec3, turn: Quat, round: f32, taper: Vec2, uv: Vec2, hold: &dyn Fn(Vec3) -> Hold, tone: Vec3, m: Make) {
        let h = size * 0.5;
        let r = round.min(h.min_element() * 0.95);
        let first = self.dots.len() as u32;
        const WAYS: [Vec3; 6] = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
        // three corners to a corner, one on each of its sides
        let corner = |s: [f32; 3], axis: usize| {
            let mut q = Vec3::new(s[0] * (h.x - r), s[1] * (h.y - r), s[2] * (h.z - r));
            q[axis] += s[axis] * r;
            let t = (0.5 - q.y / size.y).clamp(0.0, 1.0);
            q.x *= lerp(1.0, taper.x, t);
            q.z *= lerp(1.0, taper.y, t);
            at + turn * q
        };
        let mut id = [[0u32; 3]; 8];
        for (c, ids) in id.iter_mut().enumerate() {
            let s = [if c & 1 == 0 { -1.0 } else { 1.0 }, if c & 2 == 0 { -1.0 } else { 1.0 }, if c & 4 == 0 { -1.0 } else { 1.0 }];
            for (axis, i) in ids.iter_mut().enumerate() {
                let p = corner(s, axis);
                let n = turn * (WAYS[axis * 2] * s[axis]);
                *i = self.dots.len() as u32;
                self.dots.push(Dot { p, uv, hold: hold(p), c: tone * if axis == 1 && s[1] < 0.0 { 0.82 } else { 1.0 }, stuff: m.stuff, line: m.line, smooth: m.smooth, part: m.part, n: Some(n) });
            }
        }
        let face = |s: &mut Mesh, q: [u32; 4]| {
            let p = q.map(|i| s.dots[i as usize].p);
            let n = (p[2] - p[0]).cross(p[3] - p[1]);
            if n.dot((p[0] + p[1] + p[2] + p[3]) * 0.25 - at) >= 0.0 { s.quad(q[0], q[1], q[2], q[3]); } else { s.quad(q[3], q[2], q[1], q[0]); }
        };
        for axis in 0..3 {
            let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
            for s in 0..2usize {
                let q = |i: usize, j: usize| id[(s << axis) | (i << b) | (j << c)][axis];
                face(self, [q(0, 0), q(1, 0), q(1, 1), q(0, 1)]);
                // the edges between this side and the next one round
                for i in 0..2usize {
                    let w = |j: usize, a: usize| id[(s << axis) | (i << b) | (j << c)][a];
                    face(self, [w(0, axis), w(1, axis), w(1, b), w(0, b)]);
                }
            }
        }
        for c in 0..8usize {
            let q = id[c];
            let p = q.map(|i| self.dots[i as usize].p);
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            self.tris.push(if n.dot((p[0] + p[1] + p[2]) / 3.0 - at) >= 0.0 { q } else { [q[0], q[2], q[1]] });
        }
        debug_assert!(first < self.dots.len() as u32);
    }

    /// Something turned on a lathe, its foot at `at` and growing along `up`: how far along, and how wide there. Buttons, studs, beads, rings.
    #[allow(clippy::too_many_arguments)]
    pub fn lathe(&mut self, at: Vec3, up: Vec3, out: Vec3, prof: &[(f32, f32)], n: usize, oval: f32, uv: Vec2, hold: &dyn Fn(Vec3) -> Hold, tone: Vec3, m: Make) {
        let y = up.normalize_or(Vec3::Y);
        let z = (out - y * out.dot(y)).try_normalize().unwrap_or_else(|| y.any_orthonormal_vector());
        let x = y.cross(z);
        self.grid(prof.len(), n + 1, m, |i, j| {
            let (l, r) = prof[prof.len() - 1 - i];
            let a = (j % n) as f32 / n as f32 * TAU;
            let p = at + y * l + (x * a.sin() * oval + z * a.cos()) * r;
            (p, uv, hold(p), tone)
        });
    }

    /// Say of a sheet's corners which way they look, when somebody knows better than the faces round them: of those of which something is said.
    pub fn looks(&mut self, first: u32, rows: usize, cols: usize, mut f: impl FnMut(usize, usize, Vec3) -> Option<Vec3>) {
        for i in 0..rows { for j in 0..cols { let d = &mut self.dots[first as usize + i * cols + j]; if let Some(n) = f(i, j, d.p) { d.n = Some(n.normalize_or(Vec3::Y)); } } }
    }

    /// Move everything from a corner on.
    pub fn each_from(&mut self, first: usize, mut f: impl FnMut(&mut Dot)) {
        self.dots[first..].iter_mut().for_each(&mut f);
    }

    /// Lay the arms down, and everything that hangs on them: see `bones::Spread`. The light and the line are worked out as they were while it was made, and go along with it.
    pub fn lay(&mut self, s: &Spread) {
        for d in &mut self.dots { (d.p, d.n) = s.down(d.p, d.n, &d.hold); }
    }

    /// Work out the light and the line, and hand it over. `scale`: what a length here is there; `down`: see `paint::Sheet::down`.
    pub fn finish(&self, scale: f32, down: f32) -> Surf {
        let mut light: FxHashMap<(u32, (i32, i32, i32)), Vec3> = FxHashMap::default();
        let mut line: FxHashMap<(u32, (i32, i32, i32)), Vec3> = FxHashMap::default();
        let mut kept = Vec::with_capacity(self.tris.len());
        for t in &self.tris {
            let d = t.map(|i| &self.dots[i as usize]);
            let p = d.map(|q| q.p);
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            if n.length_squared() < 1e-10 { continue; }
            kept.push(*t);
            let n = n.normalize();
            for k in 0..3 {
                // (each face counts for as much as it has of the corner)
                let (a, b) = ((p[(k + 1) % 3] - p[k]).normalize_or_zero(), (p[(k + 2) % 3] - p[k]).normalize_or_zero());
                let w = a.dot(b).clamp(-1.0, 1.0).acos();
                *light.entry((d[k].smooth, cell(p[k]))).or_default() += n * w;
                *line.entry((d[k].part, cell(p[k]))).or_default() += n * w;
            }
        }
        let mut s = Surf::default();
        let mut to = vec![u32::MAX; self.dots.len()];
        for t in &kept {
            for i in t {
                if to[*i as usize] != u32::MAX { continue; }
                to[*i as usize] = s.pos.len() as u32;
                let d = &self.dots[*i as usize];
                let n = d.n.unwrap_or_else(|| light[&(d.smooth, cell(d.p))].normalize_or(Vec3::Y));
                let o = line[&(d.part, cell(d.p))].normalize_or(n);
                s.pos.push((d.p * scale).into());
                s.nrm.push(n.into());
                s.ink.push([o.x, o.y, o.z, 1.0]);
                s.uv.push([d.uv.x, d.uv.y * down]);
                let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                s.col.push([q(d.c.x), q(d.c.y), q(d.c.z), (d.stuff as u8) << 4 | (d.line.clamp(0.0, 1.0) * 15.0 + 0.5) as u8]);
                s.bone.push(d.hold.0.map(|b| b.0));
                s.wgt.push(d.hold.0.map(|b| b.1));
            }
            // (the engine takes the front of a face to be the side from which it goes round clockwise)
            s.idx.extend([to[t[0] as usize], to[t[2] as usize], to[t[1] as usize]]);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn volume(m: &Mesh) -> f32 {
        m.tris.iter().map(|t| { let p = t.map(|i| m.dots[i as usize].p); p[0].dot(p[1].cross(p[2])) / 6.0 }).sum()
    }
    /// Whatever is closed has its outside outside, and a block is as large as it is said to be.
    #[test]
    fn outside_is_outside() {
        let mut m = Mesh::default();
        let k = m.make(Stuff::Metal, 1.0);
        m.block(v3(3.0, 1.0, -2.0), v3(2.0, 3.0, 4.0), rz(30.0), 0.2, Vec2::ONE, Vec2::ZERO, &|_| Hold::one(1), Vec3::ONE, k);
        let v = volume(&m);
        assert!((20.0..24.0).contains(&v), "{v}");
        let mut m = Mesh::default();
        let k = m.make(Stuff::Metal, 1.0);
        m.lathe(v3(0.0, 2.0, 0.0), Vec3::Y, Vec3::Z, &[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)], 24, 1.0, Vec2::ZERO, &|_| Hold::one(1), Vec3::ONE, k);
        let v = volume(&m);
        assert!((3.0..3.2).contains(&v), "{v}");
        let s = m.finish(0.01, 1.0);
        assert!(s.nrm.iter().chain(&[]).all(|n| (Vec3::from(*n).length() - 1.0).abs() < 1e-3) && s.idx.len() % 3 == 0);
    }
    /// Bones are never more than four, and always the whole of them.
    #[test]
    fn a_corner_is_held() {
        let h = Hold::many(&[(1, 0.2), (2, 0.2), (3, 0.2), (4, 0.2), (5, 0.1), (1, 0.1)]);
        assert!((h.0.iter().map(|x| x.1).sum::<f32>() - 1.0).abs() < 1e-5 && h.0[0].0 == 1);
        let q = Hold::one(1).mix(&Hold::one(2), 0.25);
        assert_eq!((q.0[0], q.0[1]), ((1, 0.75), (2, 0.25)));
    }
}
