//! Mesh assembly: lofts, slabs, crease-aware normals.

use super::shape::Sec;
use super::skeleton::B;
use glam::{Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct W(pub [(u8, f32); 4]);

impl W {
    pub fn one(b: B) -> W {
        W([(b as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)])
    }
    pub fn mix(a: B, b: B, t: f32) -> W {
        let t = t.clamp(0.0, 1.0);
        W([(a as u8, 1.0 - t), (b as u8, t), (0, 0.0), (0, 0.0)])
    }
    pub fn four(v: [(B, f32); 4]) -> W {
        let n: f32 = v.iter().map(|x| x.1).sum::<f32>().max(1e-5);
        W(v.map(|(b, w)| (b as u8, w / n)))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct V {
    pub p: Vec3,
    pub uv: Vec2,
    pub w: W,
    pub c: [u8; 4],
}

/// What a stretch of hair is, for whoever has to take a head apart again (`droid::pieces`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    /// what the locks are sewn to
    Sewn,
    /// one lock of it
    Lock,
    /// a ribbon, a comb: whatever has been tied into it
    Tied,
}

/// Unindexed quads while building; welded at the end.
#[derive(Default, Clone)]
pub struct Builder {
    pub v: Vec<V>,
    /// which of it is hair: from which corner to which. Nothing that is drawn goes by it
    pub hair: Vec<(u32, u32, Hair)>,
}

/// Finished, indexed surface.
#[derive(Default, Clone, Debug)]
pub struct Surf {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub col: Vec<[u8; 4]>,
    pub bone: Vec<[u8; 4]>,
    pub wgt: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

pub const WHITE: [u8; 4] = [255; 4];

/// Where a loft's texels live and how wide each of its faces is.
#[derive(Clone, Copy, Debug)]
pub struct Unwrap {
    pub x: f32,
    pub y: f32,
    pub front: f32,
    pub side: f32,
}

impl Unwrap {
    /// Texel column of each of the twelve ring points (plus the wrap-around).
    fn cols(&self) -> [f32; 13] {
        let (f, s) = (self.front, self.side);
        let e = 0.5;
        [
            e, f * 0.5, f - e,
            f + e, f + s * 0.5, f + s - e,
            f + s + e, f + s + f * 0.5, 2.0 * f + s - e,
            2.0 * f + s + e, 2.0 * f + s * 1.5, 2.0 * (f + s) - e,
            // never sample past the rectangle: its neighbour belongs to another part
            2.0 * (f + s) - 0.02,
        ]
    }
    pub fn width(&self) -> f32 {
        2.0 * (self.front + self.side)
    }
}

impl Builder {
    /// Everything since `from` is that sort of hair.
    pub fn is_hair(&mut self, from: usize, what: Hair) {
        self.hair.push((from as u32, self.v.len() as u32, what));
    }
    /// Counter-clockwise when seen from outside.
    pub fn quad(&mut self, a: V, b: V, c: V, d: V) {
        self.v.extend_from_slice(&[a, b, c, d]);
    }

    /// Skin a stack of cross-sections. `rows` are design rows, top to bottom.
    /// `keep` decides which of the 12 perimeter faces to emit (all when `None`).
    #[allow(clippy::too_many_arguments)]
    pub fn loft(
        &mut self,
        rows: &[f32],
        sec: &dyn Fn(f32) -> Sec,
        thick: &dyn Fn(f32) -> f32,
        weight: &dyn Fn(f32, Vec3) -> W,
        uv: Unwrap,
        keep: Option<&dyn Fn(usize, f32) -> bool>,
    ) {
        let cols = uv.cols();
        let rings: Vec<([Vec3; 12], f32)> = rows.iter().map(|&r| (sec(r).ring(thick(r)), r)).collect();
        for w in rings.windows(2) {
            let ((a, ra), (b, rb)) = (&w[0], &w[1]);
            for i in 0..12 {
                if let Some(k) = keep {
                    if !k(i, (ra + rb) * 0.5) {
                        continue;
                    }
                }
                let j = (i + 1) % 12;
                let m = |p: Vec3, u: f32, r: f32| V {
                    p,
                    uv: Vec2::new(uv.x + u, uv.y + r),
                    w: weight(r, p),
                    c: WHITE,
                };
                let (ua, ub) = (cols[i], cols[i + 1]);
                self.quad(m(a[i], ua, *ra), m(b[i], ua, *rb), m(b[j], ub, *rb), m(a[j], ub, *ra));
            }
        }
    }

    /// Close a ring with a fan. `up` for the top end.
    pub fn cap(&mut self, sec: &Sec, t: f32, up: bool, w: W, uv: Vec2, span: Vec2) {
        let r = sec.ring(t);
        let (hw, d) = (sec.hw + t, sec.hf + sec.hb + 2.0 * t);
        let m = |p: Vec3| V {
            p,
            uv: uv
                + Vec2::new(
                    ((sec.cx + hw - p.x) / (2.0 * hw)).clamp(0.02, 0.98) * span.x,
                    ((p.z - sec.cz + sec.hf + t) / d).clamp(0.02, 0.98) * span.y,
                ),
            w,
            c: WHITE,
        };
        // three strips across the twelve-gon keep the triangles well shaped
        let q = [[0, 11, 3, 2], [11, 9, 5, 3], [9, 8, 6, 5]];
        for [a, b, c, d] in q {
            let (a, b, c, d) = (m(r[a]), m(r[b]), m(r[c]), m(r[d]));
            if up {
                self.quad(a, d, c, b);
            } else {
                self.quad(a, b, c, d);
            }
        }
    }

    /// Oriented box. `size` full extents; `taper` scales the bottom face in x and z.
    /// All six faces sample the same `uv` rectangle offset per face.
    #[allow(clippy::too_many_arguments)]
    pub fn slab(&mut self, c: Vec3, size: Vec3, rot: Quat, taper: Vec2, uv: Vec2, col: [u8; 4], w: &dyn Fn(Vec3) -> W) {
        self.block(c, size, rot, taper, uv, size.into(), col, w);
    }
    /// The same, cut from a swatch of cloth: a piece that is larger than the swatch has it
    /// stretched over itself, and shows nothing of the one beside it.
    #[allow(clippy::too_many_arguments)]
    pub fn cut(&mut self, c: Vec3, size: Vec3, rot: Quat, taper: Vec2, uv: Vec2, col: [u8; 4], w: &dyn Fn(Vec3) -> W) {
        self.block(c, size, rot, taper, uv, size.min(Vec3::splat(7.0)).into(), col, w);
    }
    /// And with the size of the picture on it told apart from its own.
    #[allow(clippy::too_many_arguments)]
    pub fn block(&mut self, c: Vec3, size: Vec3, rot: Quat, taper: Vec2, uv: Vec2, (sx, sy, sz): (f32, f32, f32), col: [u8; 4], w: &dyn Fn(Vec3) -> W) {
        let h = size * 0.5;
        let p = |x: f32, y: f32, z: f32| {
            let t = if y < 0.0 { taper } else { Vec2::ONE };
            c + rot * Vec3::new(x * h.x * t.x, y * h.y, z * h.z * t.y)
        };
        let mk = |q: Vec3, u: f32, v: f32| V { p: q, uv: uv + Vec2::new(u, v), w: w(q), c: col };
        // front -z
        self.quad(mk(p(1., 1., -1.), 0., 0.), mk(p(1., -1., -1.), 0., sy), mk(p(-1., -1., -1.), sx, sy), mk(p(-1., 1., -1.), sx, 0.));
        // back +z
        self.quad(mk(p(-1., 1., 1.), 0., 0.), mk(p(-1., -1., 1.), 0., sy), mk(p(1., -1., 1.), sx, sy), mk(p(1., 1., 1.), sx, 0.));
        // left -x
        self.quad(mk(p(-1., 1., -1.), 0., 0.), mk(p(-1., -1., -1.), 0., sy), mk(p(-1., -1., 1.), sz, sy), mk(p(-1., 1., 1.), sz, 0.));
        // right +x
        self.quad(mk(p(1., 1., 1.), 0., 0.), mk(p(1., -1., 1.), 0., sy), mk(p(1., -1., -1.), sz, sy), mk(p(1., 1., -1.), sz, 0.));
        // top
        self.quad(mk(p(1., 1., 1.), 0., 0.), mk(p(1., 1., -1.), 0., sz), mk(p(-1., 1., -1.), sx, sz), mk(p(-1., 1., 1.), sx, 0.));
        // bottom
        self.quad(mk(p(1., -1., -1.), 0., 0.), mk(p(1., -1., 1.), 0., sz), mk(p(-1., -1., 1.), sx, sz), mk(p(-1., -1., -1.), sx, 0.));
    }

    /// The same out of a swatch, of whatever size it is itself. A swatch is eight texels square, and what lies beside it is another colour: where a face is
    /// larger than that it has the picture over again, turned about each time, so that nobody sees where one ends and the next begins.
    #[allow(clippy::too_many_arguments)]
    pub fn tiled(&mut self, c: Vec3, size: Vec3, rot: Quat, taper: Vec2, uv: Vec2, col: [u8; 4], w: &dyn Fn(Vec3) -> W) {
        const MOST: f32 = 7.0;
        let h = size * 0.5;
        let p = |q: Vec3| {
            let t = if q.y < 0.0 { taper } else { Vec2::ONE };
            c + rot * Vec3::new(q.x * h.x * t.x, q.y * h.y, q.z * h.z * t.y)
        };
        let (sx, sy, sz) = size.into();
        // each side of it: the corner it begins at, which way it goes along and down, and how far that is
        for (o, u, v, lu, lv) in [
            ([1., 1., -1.], [-2., 0., 0.], [0., -2., 0.], sx, sy),
            ([-1., 1., 1.], [2., 0., 0.], [0., -2., 0.], sx, sy),
            ([-1., 1., -1.], [0., 0., 2.], [0., -2., 0.], sz, sy),
            ([1., 1., 1.], [0., 0., -2.], [0., -2., 0.], sz, sy),
            ([1., 1., 1.], [-2., 0., 0.], [0., 0., -2.], sx, sz),
            ([1., -1., -1.], [-2., 0., 0.], [0., 0., 2.], sx, sz),
        ] {
            let (o, u, v) = (Vec3::from(o), Vec3::from(u), Vec3::from(v));
            let (nu, nv) = ((lu / MOST).ceil().max(1.0), (lv / MOST).ceil().max(1.0));
            let (du, dv) = (lu / nu, lv / nv);
            let m = |i: usize, j: usize| {
                let q = p(o + u * (i as f32 / nu) + v * (j as f32 / nv));
                V { p: q, uv: uv + Vec2::new((i % 2) as f32 * du, (j % 2) as f32 * dv), w: w(q), c: col }
            };
            for i in 0..nu as usize {
                for j in 0..nv as usize {
                    self.quad(m(i, j), m(i, j + 1), m(i + 1, j + 1), m(i + 1, j));
                }
            }
        }
    }

    /// Any solid that can be drawn as one eight-sided slice after another. Each of them, from the top down: how high it lies,
    /// its half width, its half depth, and how far its middle is out of line. `ch` is what is cut off the corners, as a
    /// share of the smaller half; `uv` the corner of a swatch eight texels square.
    #[allow(clippy::too_many_arguments)]
    pub fn slices(&mut self, c: Vec3, rot: Quat, p: &[[f32; 5]], ch: f32, uv: Vec2, col: [u8; 4], w: &dyn Fn(Vec3) -> W) {
        let ring = |q: &[f32; 5]| -> [Vec3; 8] {
            let [y, hx, hz, x, z] = *q;
            let b = hx.min(hz) * ch;
            [(hx - b, -hz), (hx, -hz + b), (hx, hz - b), (hx - b, hz), (-hx + b, hz), (-hx, hz - b), (-hx, -hz + b), (-hx + b, -hz)].map(|(px, pz)| c + rot * Vec3::new(x + px, y, z + pz))
        };
        // (the picture runs down it and up again, so that no slice shows where it was joined)
        let fold = |v: f32| { let t = v.rem_euclid(13.6); if t > 6.8 { 13.6 - t } else { t } };
        let mut gone = 0.0;
        for i in 0..p.len() - 1 {
            let (a, b) = (ring(&p[i]), ring(&p[i + 1]));
            let step = (p[i][0] - p[i + 1][0]).abs().max(0.2);
            for j in 0..8 {
                let e = (j + 1) % 8;
                let u = |j: usize| [0.5f32, 6.5][j % 2];
                let m = |p: Vec3, j: usize, v: f32| V { p, uv: uv + Vec2::new(u(j), fold(v)), w: w(p), c: col };
                self.quad(m(a[j], j, gone), m(a[e], e, gone), m(b[e], e, gone + step), m(b[j], j, gone + step));
            }
            gone += step;
        }
        for (r, up) in [(ring(&p[0]), true), (ring(&p[p.len() - 1]), false)] {
            let c = r.iter().copied().sum::<Vec3>() / 8.0;
            let m = |p: Vec3, x: f32| V { p, uv: uv + Vec2::new(x, 2.0), w: w(p), c: col };
            for j in (0..8).step_by(2) {
                let (a, b, e) = (r[j], r[j + 1], r[(j + 2) % 8]);
                if up { self.quad(m(c, 3.0), m(e, 5.0), m(b, 3.0), m(a, 1.0)) } else { self.quad(m(c, 3.0), m(a, 1.0), m(b, 3.0), m(e, 5.0)) }
            }
        }
    }

    /// Weld and compute normals. Faces meeting at more than `crease` degrees stay
    /// sharp. `scale` converts texels to metres, `tex` is the texture size.
    pub fn finish(&self, crease: f32, scale: f32, tex: Vec2) -> Surf {
        let cosc = crease.to_radians().cos();
        let q = |p: Vec3| ((p.x * 64.0).round() as i32, (p.y * 64.0).round() as i32, (p.z * 64.0).round() as i32);
        let nq = self.v.len() / 4;
        let mut fnrm = Vec::with_capacity(nq);
        let mut at: FxHashMap<(i32, i32, i32), Vec<u32>> = FxHashMap::default();
        for f in 0..nq {
            let v = &self.v[f * 4..f * 4 + 4];
            // area-weighted normal, robust for triangles posing as quads
            let n = (v[2].p - v[0].p).cross(v[3].p - v[1].p);
            fnrm.push(n);
            for x in v {
                let e = at.entry(q(x.p)).or_default();
                if e.last() != Some(&(f as u32)) {
                    e.push(f as u32);
                }
            }
        }
        let mut s = Surf::default();
        let mut weld: FxHashMap<([i32; 3], [i32; 3], [i32; 2], [u8; 4]), u32> = FxHashMap::default();
        for f in 0..nq {
            let own = fnrm[f];
            if own.length_squared() < 1e-10 {
                continue;
            }
            let on = own.normalize();
            let mut ids = [0u32; 4];
            for (k, x) in self.v[f * 4..f * 4 + 4].iter().enumerate() {
                let mut n = Vec3::ZERO;
                for &g in &at[&q(x.p)] {
                    let m = fnrm[g as usize];
                    if m.length_squared() > 1e-10 && m.normalize().dot(on) > cosc {
                        n += m;
                    }
                }
                let n = n.normalize_or(on);
                let p = x.p * scale;
                let uv = x.uv / tex;
                let key = (
                    [q(x.p).0, q(x.p).1, q(x.p).2],
                    [(n.x * 200.0) as i32, (n.y * 200.0) as i32, (n.z * 200.0) as i32],
                    [(uv.x * 8192.0) as i32, (uv.y * 8192.0) as i32],
                    x.c,
                );
                let next = s.pos.len() as u32;
                let id = *weld.entry(key).or_insert(next);
                if id == next {
                    s.pos.push(p.into());
                    s.nrm.push(n.into());
                    s.uv.push(uv.into());
                    s.col.push(x.c);
                    s.bone.push(x.w.0.map(|b| b.0));
                    s.wgt.push(x.w.0.map(|b| b.1));
                }
                ids[k] = id;
            }
            // Godot front faces are clockwise
            s.idx.extend_from_slice(&[ids[0], ids[2], ids[1], ids[0], ids[3], ids[2]]);
        }
        s
    }
}

/// Evenly spaced rows, always including both ends.
pub fn rows(a: f32, b: f32, step: f32) -> Vec<f32> {
    let n = ((b - a) / step).ceil().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}
