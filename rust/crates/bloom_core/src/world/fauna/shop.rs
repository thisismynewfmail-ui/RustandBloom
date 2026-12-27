//! Where animals are put together: tubes, plates and blocks on bones, and the flat piece of hide each
//! of them is cut from.
//!
//! Everything is measured in texels (32 to a metre), the front toward -z, standing on y = 0. A surface
//! knows which bone it hangs on, or which two and how much of each, so that a neck bends without
//! coming apart. Each part is given a rectangle of the hide; what is painted there is worked out from
//! where on the living animal the texel ends up (`pelt.rs`), so a stripe goes on from neck to
//! shoulder without anybody having to match it.

use glam::{Quat, Vec2, Vec3};

/// What a part is made of, for whoever paints it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reg {
    /// hair, short or long
    Coat, Head, Neck, Leg, Tail, Tuft, Mane, Ear,
    /// no hair on it
    Skin, Nose, Mouth, Eye, Horn, Hoof, Paw, Claw, Tooth,
    // birds
    Down, Wing, Under, Fold, Fan, Beak, Shank, Comb,
    // the rest of them
    Scale, Fin, Shell, Plate, Limb, Silk,
}

/// One joint. Bones come after the one they hang on.
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub up: u8,
    /// where it turns, on the standing animal
    pub at: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub p: Vec3,
    /// on the hide, in its own texels
    pub uv: Vec2,
    pub b: [u8; 2],
    /// how much of it follows the second bone
    pub t: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub v: [Vert; 4],
    pub n: Vec3,
    pub reg: Reg,
    /// how far round the part, and how far along it, its corners are (0..1)
    pub at: [Vec2; 4],
    /// seen from both sides, with an edge that frays: how many texels of it
    pub fray: f32,
}

/// One cut through a tube.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub c: Vec3,
    /// half as wide as it is
    pub w: f32,
    /// from the middle up, and down
    pub u: f32,
    pub d: f32,
    /// how much of the corners is off, 0 square .. 0.5
    pub ch: f32,
    pub b: [u8; 2],
    pub t: f32,
}
impl Ring {
    pub fn new(c: Vec3, w: f32, u: f32, d: f32, ch: f32, b: u8) -> Ring {
        Ring { c, w, u, d, ch, b: [b, b], t: 0.0 }
    }
    pub fn on(self, a: u8, b: u8, t: f32) -> Ring {
        Ring { b: [a, b], t: t.clamp(0.0, 1.0), ..self }
    }
}

struct Patch {
    w: i32,
    h: i32,
    faces: Vec<usize>,
}

pub struct Shop {
    pub bones: Vec<Bone>,
    pub faces: Vec<Face>,
    patches: Vec<Patch>,
    /// texels of hide to one of the world's
    pub fine: f32,
}

/// The finished thing: what stands there, and how large its hide is.
pub struct Cut {
    pub bones: Vec<Bone>,
    pub faces: Vec<Face>,
    pub w: i32,
    pub h: i32,
}

impl Shop {
    pub fn new(fine: f32) -> Shop {
        Shop { bones: vec![], faces: vec![], patches: vec![], fine }
    }
    pub fn bone(&mut self, up: u8, at: Vec3) -> u8 {
        self.bones.push(Bone { up, at });
        self.bones.len() as u8 - 1
    }
    fn texels(&self, len: f32) -> i32 {
        ((len * self.fine).round() as i32).max(1)
    }

    /// Lay a face down on its patch; the corners go a b c d round it, `r` is its place there.
    fn face(&mut self, patch: usize, v: [(Vec3, [u8; 2], f32); 4], r: [Vec2; 4], reg: Reg, at: [Vec2; 4], out: Vec3, fray: f32) {
        let n = (v[2].0 - v[0].0).cross(v[3].0 - v[1].0);
        if n.length_squared() < 1e-9 {
            return;
        }
        let mk = |k: usize| Vert { p: v[k].0, uv: r[k], b: v[k].1, t: v[k].2 };
        let i = self.faces.len();
        // (counter-clockwise from outside)
        let f = if n.dot(out) >= 0.0 { Face { v: [mk(0), mk(1), mk(2), mk(3)], n: n.normalize(), reg, at, fray } } else { Face { v: [mk(3), mk(2), mk(1), mk(0)], n: -n.normalize(), reg, at: [at[3], at[2], at[1], at[0]], fray } };
        self.faces.push(f);
        self.patches[patch].faces.push(i);
    }

    /// A tube through the rings, from first to last. `up` is roughly which way the tops of the rings
    /// look; `ends` closes the first and the last, each with something of its own.
    pub fn tube(&mut self, reg: Reg, up: Vec3, rings: &[Ring], ends: [Option<Reg>; 2]) {
        let n = rings.len();
        if n < 2 {
            return;
        }
        // eight corners of each cut
        let mut pts: Vec<[Vec3; 8]> = Vec::with_capacity(n);
        for (i, r) in rings.iter().enumerate() {
            let a = rings[i.saturating_sub(1)].c;
            let b = rings[(i + 1).min(n - 1)].c;
            let t = (b - a).normalize_or(Vec3::NEG_Z);
            let u = (up - t * up.dot(t)).normalize_or(Vec3::Y);
            let mut s = t.cross(u);
            if s.x < -1e-3 || s.x.abs() <= 1e-3 && s.z < 0.0 {
                s = -s;
            }
            let (cx, cu, cd) = (r.w * r.ch * 2.0, r.u * r.ch * 2.0, r.d * r.ch * 2.0);
            let (cx, cu, cd) = (cx.min(r.w), cu.min(r.u.max(0.0)), cd.min(r.d.max(0.0)));
            let q = |x: f32, y: f32| r.c + s * x + u * y;
            pts.push([q(-r.w + cx, r.u), q(r.w - cx, r.u), q(r.w, r.u - cu), q(r.w, -r.d + cd), q(r.w - cx, -r.d), q(-r.w + cx, -r.d), q(-r.w, -r.d + cd), q(-r.w, r.u - cu)]);
        }
        // how much hide each of the eight sides wants, and each stretch
        let wide: Vec<i32> = (0..8).map(|k| pts.iter().map(|p| (p[(k + 1) % 8] - p[k]).length()).fold(0.0, f32::max)).map(|l| if l < 0.02 { 0 } else { self.texels(l) }).collect();
        let long: Vec<i32> = rings.windows(2).map(|w| self.texels((w[1].c - w[0].c).length())).collect();
        let (pw, ph) = (wide.iter().sum::<i32>().max(1), long.iter().sum::<i32>().max(1));
        self.patches.push(Patch { w: pw, h: ph, faces: vec![] });
        let patch = self.patches.len() - 1;
        let mut y = 0;
        for i in 0..n - 1 {
            let mut x = 0;
            for k in 0..8 {
                let j = (k + 1) % 8;
                if wide[k] == 0 {
                    continue;
                }
                let (x0, x1, y0, y1) = (x as f32, (x + wide[k]) as f32, y as f32, (y + long[i]) as f32);
                let v = |r: &Ring, p: Vec3| (p, r.b, r.t);
                let mid = (pts[i][k] + pts[i][j] + pts[i + 1][k] + pts[i + 1][j]) * 0.25;
                let out = mid - (rings[i].c + rings[i + 1].c) * 0.5;
                let (u0, u1, v0, v1) = (x0 / pw as f32, x1 / pw as f32, y0 / ph as f32, y1 / ph as f32);
                self.face(
                    patch,
                    [v(&rings[i], pts[i][k]), v(&rings[i + 1], pts[i + 1][k]), v(&rings[i + 1], pts[i + 1][j]), v(&rings[i], pts[i][j])],
                    [Vec2::new(x0, y0), Vec2::new(x0, y1), Vec2::new(x1, y1), Vec2::new(x1, y0)],
                    reg,
                    [Vec2::new(u0, v0), Vec2::new(u0, v1), Vec2::new(u1, v1), Vec2::new(u1, v0)],
                    out,
                    0.0,
                );
                x += wide[k];
            }
            y += long[i];
        }
        for (e, what) in ends.into_iter().enumerate() {
            let Some(what) = what else { continue };
            let i = if e == 0 { 0 } else { n - 1 };
            let r = &rings[i];
            if r.w < 0.15 || r.u + r.d < 0.3 {
                continue;
            }
            let out = if e == 0 { rings[0].c - rings[1].c } else { rings[n - 1].c - rings[n - 2].c };
            let p = &pts[i];
            let across = (p[2] - p[7]).normalize_or(Vec3::X);
            let down = (p[4] - p[1] - across * (p[4] - p[1]).dot(across)).normalize_or(Vec3::NEG_Y);
            let (w, h) = (self.texels(r.w * 2.0), self.texels(r.u + r.d));
            self.patches.push(Patch { w, h, faces: vec![] });
            let patch = self.patches.len() - 1;
            let c0 = p[7] - down * (p[7] - p[0]).dot(down).abs();
            let uv = |q: Vec3| Vec2::new(((q - c0).dot(across) / (r.w * 2.0)).clamp(0.0, 1.0), ((q - c0).dot(down) / (r.u + r.d)).clamp(0.0, 1.0));
            for q in [[0usize, 1, 2, 7], [7, 2, 3, 6], [6, 3, 4, 5]] {
                let at = q.map(|k| uv(p[k]));
                let v = q.map(|k| (p[k], r.b, r.t));
                self.face(patch, v, at.map(|a| a * Vec2::new(w as f32, h as f32)), what, at, out, 0.0);
            }
        }
    }

    /// A thin sheet with two sides that look alike: a feather, a fin, a lock of hair. Corners a b
    /// along the root, c d along the free edge (a next to d); `fray` texels of that edge are ragged.
    pub fn sheet(&mut self, reg: Reg, p: [Vec3; 4], b: [(u8, u8, f32); 4], fray: f32) {
        let (w, h) = ((p[1] - p[0]).length().max((p[2] - p[3]).length()), (p[3] - p[0]).length().max((p[2] - p[1]).length()));
        let (w, h) = (self.texels(w), self.texels(h));
        self.patches.push(Patch { w, h, faces: vec![] });
        let patch = self.patches.len() - 1;
        let at = [Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(0.0, 1.0)];
        let n = (p[2] - p[0]).cross(p[3] - p[1]);
        let v = [0, 1, 2, 3].map(|k| (p[k], [b[k].0, b[k].1], b[k].2));
        self.face(patch, v, at.map(|a| a * Vec2::new(w as f32, h as f32)), reg, at, if n.y < -1e-3 { -n } else { n }, fray.max(0.001));
    }
    /// The same, all of it on one bone.
    pub fn leaf(&mut self, reg: Reg, p: [Vec3; 4], b: u8, fray: f32) {
        self.sheet(reg, p, [(b, b, 0.0); 4], fray);
    }

    /// A block: middle, size, how it is turned, and how much smaller its front (-z) and its top are.
    pub fn block(&mut self, reg: Reg, c: Vec3, s: Vec3, rot: Quat, taper: [f32; 2], b: u8) {
        let h = s * 0.5;
        let q = |x: f32, y: f32, z: f32| {
            let k = (if z < 0.0 { taper[0] } else { 1.0 }) * if y > 0.0 { taper[1] } else { 1.0 };
            c + rot * Vec3::new(x * h.x * k, y * h.y * if z < 0.0 { taper[0].max(0.4) } else { 1.0 }, z * h.z * if y > 0.0 { taper[1] } else { 1.0 })
        };
        let sides: [([Vec3; 4], f32, f32, Vec3); 6] = [
            ([q(1.0, 1.0, -1.0), q(1.0, -1.0, -1.0), q(-1.0, -1.0, -1.0), q(-1.0, 1.0, -1.0)], s.x, s.y, Vec3::NEG_Z),
            ([q(-1.0, 1.0, 1.0), q(-1.0, -1.0, 1.0), q(1.0, -1.0, 1.0), q(1.0, 1.0, 1.0)], s.x, s.y, Vec3::Z),
            ([q(-1.0, 1.0, -1.0), q(-1.0, -1.0, -1.0), q(-1.0, -1.0, 1.0), q(-1.0, 1.0, 1.0)], s.z, s.y, Vec3::NEG_X),
            ([q(1.0, 1.0, 1.0), q(1.0, -1.0, 1.0), q(1.0, -1.0, -1.0), q(1.0, 1.0, -1.0)], s.z, s.y, Vec3::X),
            ([q(-1.0, 1.0, -1.0), q(-1.0, 1.0, 1.0), q(1.0, 1.0, 1.0), q(1.0, 1.0, -1.0)], s.x, s.z, Vec3::Y),
            ([q(-1.0, -1.0, 1.0), q(-1.0, -1.0, -1.0), q(1.0, -1.0, -1.0), q(1.0, -1.0, 1.0)], s.x, s.z, Vec3::NEG_Y),
        ];
        for (p, w, h, n) in sides {
            let (w, h) = (self.texels(w), self.texels(h));
            self.patches.push(Patch { w, h, faces: vec![] });
            let patch = self.patches.len() - 1;
            let at = [Vec2::new(0.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0)];
            self.face(patch, p.map(|p| (p, [b, b], 0.0)), at.map(|a| a * Vec2::new(w as f32, h as f32)), reg, at, rot * n, 0.0);
        }
    }

    /// Find every patch its place on one hide, the tall ones first.
    pub fn done(mut self) -> Cut {
        let area: i32 = self.patches.iter().map(|p| (p.w + 1) * (p.h + 1)).sum();
        let most = self.patches.iter().map(|p| p.w + 1).max().unwrap_or(1);
        let mut w = 16;
        while w < most || w * w < area {
            w += 16;
        }
        let mut order: Vec<usize> = (0..self.patches.len()).collect();
        order.sort_by_key(|i| (-self.patches[*i].h, -self.patches[*i].w, *i));
        // a skyline: how far down each column of the hide is taken
        let mut line = vec![0i32; w as usize];
        let mut tall = 0;
        for i in order {
            let (pw, ph) = (self.patches[i].w + 1, self.patches[i].h + 1);
            let mut best = (i32::MAX, 0);
            let mut x = 0;
            while x + pw <= w {
                let y = line[x as usize..(x + pw) as usize].iter().copied().max().unwrap_or(0);
                if y < best.0 {
                    best = (y, x);
                }
                x += 1;
            }
            let (y, x) = best;
            line[x as usize..(x + pw) as usize].fill(y + ph);
            tall = tall.max(y + ph);
            let off = Vec2::new(x as f32, y as f32);
            for f in std::mem::take(&mut self.patches[i].faces) {
                self.faces[f].v.iter_mut().for_each(|v| v.uv += off);
            }
        }
        Cut { bones: self.bones, faces: self.faces, w, h: (tall + 15) / 16 * 16 }
    }
}
