//! A picture of a weapon without any engine: for the slots of a bag, for sheets to look over, and
//! for laying beside the pictures it was modelled on.

use crate::kit::{Bone, TEXEL};
use crate::model::Model;
use crate::paint::Rgba;
use glam::{Affine3A, Mat3, Vec2, Vec3};

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
}

/// From where it is looked at.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// degrees round from straight at its right flank toward its muzzle; 180 more for the left
    pub yaw: f32,
    /// degrees above it
    pub pitch: f32,
    /// degrees it leans in the picture
    pub roll: f32,
    /// 0 without perspective; else how many times its own length away the eye is
    pub near: f32,
    /// how much of the picture it may fill
    pub fill: f32,
    /// how much light there is where the lamp does not reach
    pub dim: f32,
}
impl Default for View {
    fn default() -> Self {
        View { yaw: 26.0, pitch: 12.0, roll: 0.0, near: 1.6, fill: 0.97, dim: 1.0 }
    }
}

/// How the light falls in the reference pictures: from above and a little from the front.
fn lit(n: Vec3) -> f32 {
    if n.y > 0.92 { 1.06 } else if n.y < -0.92 { 0.46 } else {
        let flank = 0.78 - 0.10 * n.z.abs();
        flank + if n.y > 0.0 { 0.24 * n.y } else { 0.42 * n.y }
    }
}

impl Model {
    /// Draw it. `pose` says where each part has moved to.
    pub fn picture(&self, w: i32, h: i32, v: &View, pose: impl Fn(Bone) -> Affine3A) -> Picture {
        let mut out = Picture { w, h, px: vec![[0; 4]; (w * h) as usize] };
        let mut depth = vec![f32::MAX; (w * h) as usize];
        // the right flank faces the eye, the muzzle points to the right of the picture
        let look = Mat3::from_rotation_z(v.roll.to_radians()) * Mat3::from_rotation_x(v.pitch.to_radians()) * Mat3::from_rotation_y((-90.0 - v.yaw).to_radians());
        let (lo, hi) = self.bounds();
        let mid = (lo + hi) * 0.5;
        let far = (hi - lo).length() * v.near;
        let put = |p: Vec3| {
            let q = look * (p - mid);
            // toward the eye is +z
            let k = if v.near > 0.0 { far / (far - q.z).max(1.0) } else { 1.0 };
            Vec3::new(q.x * k, -q.y * k, -q.z)
        };
        let all: Vec<(Vec<Vec3>, Mat3, &crate::model::PartMesh)> = self.parts.iter().map(|p| { let x = pose(p.bone); (p.pos.iter().map(|q| put(x.transform_point3(*q))).collect(), Mat3::from(x.matrix3), p) }).collect();
        let (a, b) = all.iter().flat_map(|q| &q.0).fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(p.truncate()), b.1.max(p.truncate())));
        let size = (b - a).max(Vec2::splat(0.01));
        let k = (w as f32 * v.fill / size.x).min(h as f32 * v.fill / size.y);
        let off = Vec2::new(w as f32, h as f32) * 0.5 - (a + b) * 0.5 * k;
        for (pos, turn, part) in &all {
            for t in part.idx.chunks_exact(3) {
                let p = [0, 1, 2].map(|i| { let q = pos[t[i] as usize]; Vec3::new(q.x * k + off.x, q.y * k + off.y, q.z) });
                let uv = [0, 1, 2].map(|i| part.uv[t[i] as usize]);
                let n = *turn * part.nrm[t[0] as usize];
                let light = lit(n) * v.dim;
                self.triangle(&mut out, &mut depth, p, uv, light, far, v.near > 0.0);
            }
        }
        out
    }

    /// As whoever holds it sees it, with the eye where the game has it: over the back of the weapon and a little to the left.
    /// (`Animator::spot` in `bloom_core/src/anim/wield.rs` says how far off that is.)
    pub fn held(&self, w: i32, h: i32, stood: bool, long: bool, pose: impl Fn(Bone) -> Affine3A) -> Picture {
        let mut out = Picture { w, h, px: vec![[0; 4]; (w * h) as usize] };
        let mut depth = vec![f32::MAX; (w * h) as usize];
        // what stands on its hilt is carried leaning well forward
        let (eye, turn) = if stood { (Vec3::new(-7.4, 11.4, 21.0), Mat3::from_rotation_y(0.12) * Mat3::from_rotation_x(-0.98)) } else if long { (Vec3::new(-8.4, 10.4, 18.6), Mat3::from_rotation_y(0.03)) } else { (Vec3::new(-8.0, 7.8, 21.9), Mat3::from_rotation_y(0.03)) };
        // it looks a little down and to the right, so that the weapon is in the middle of the picture
        let look = Mat3::from_rotation_x(0.36) * Mat3::from_rotation_y(0.26);
        let k = h as f32 * 0.5 / (30.0f32).to_radians().tan();
        for part in &self.parts {
            let x = pose(part.bone);
            let pos: Vec<Vec3> = part.pos.iter().map(|p| look * (turn * x.transform_point3(*p) - eye)).collect();
            let m = turn * Mat3::from(x.matrix3);
            for t in part.idx.chunks_exact(3) {
                let q = [0, 1, 2].map(|i| pos[t[i] as usize]);
                // (whatever reaches behind the eye is left out whole; nothing that matters does)
                if q.iter().any(|p| p.z > -1.5) {
                    continue;
                }
                let p = q.map(|p| Vec3::new(w as f32 * 0.5 + p.x / -p.z * k, h as f32 * 0.5 - p.y / -p.z * k, -p.z));
                let uv = [0, 1, 2].map(|i| part.uv[t[i] as usize]);
                self.triangle(&mut out, &mut depth, p, uv, lit(m * part.nrm[t[0] as usize]), 0.0, true);
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn triangle(&self, out: &mut Picture, depth: &mut [f32], p: [Vec3; 3], uv: [Vec2; 3], light: f32, far: f32, persp: bool) {
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
        if area >= -1e-6 {
            return; // edge on, or its back is turned
        }
        // for squares that keep their places in perspective
        let q = p.map(|p| if persp { 1.0 / (far + p.z).max(1.0) } else { 1.0 });
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in (lo.y.floor().max(0.0) as i32)..=(hi.y.ceil().min(out.h as f32 - 1.0) as i32) {
            for x in (lo.x.floor().max(0.0) as i32)..=(hi.x.ceil().min(out.w as f32 - 1.0) as i32) {
                let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let e = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                let b = [e(p[1], p[2]), e(p[2], p[0]), e(p[0], p[1])];
                if b.iter().any(|b| *b < -1e-5) {
                    continue;
                }
                let s = q[0] * b[0] + q[1] * b[1] + q[2] * b[2];
                // (how far off a point is does not go evenly across the picture; one over it does)
                let z = if persp { 1.0 / s - far } else { p[0].z * b[0] + p[1].z * b[1] + p[2].z * b[2] };
                let i = (y * out.w + x) as usize;
                if z >= depth[i] {
                    continue;
                }
                let t = (uv[0] * q[0] * b[0] + uv[1] * q[1] * b[1] + uv[2] * q[2] * b[2]) / s;
                let px = self.px[((t.y * self.h as f32) as i32).clamp(0, self.h - 1) as usize * self.w as usize + ((t.x * self.w as f32) as i32).clamp(0, self.w - 1) as usize];
                if px[3] < 64 {
                    continue;
                }
                let glow = (254.0 - px[3] as f32).max(0.0) / 126.0;
                let l = light + (1.15 - light).max(0.0) * glow;
                depth[i] = z;
                out.px[i] = [0, 1, 2, 3].map(|c| if c == 3 { 255 } else { (px[c] as f32 * l).min(255.0) as u8 });
            }
        }
    }
    /// How long it is, in metres.
    pub fn long(&self) -> f32 {
        let (a, b) = self.bounds();
        (b.z - a.z) * TEXEL
    }
}

impl Picture {
    pub fn new(w: i32, h: i32, c: Rgba) -> Picture {
        Picture { w, h, px: vec![c; (w * h) as usize] }
    }
    pub fn get(&self, x: i32, y: i32) -> Rgba {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { [0; 4] } else { self.px[(y * self.w + x) as usize] }
    }
    /// Lay another picture on this one.
    pub fn stamp(&mut self, o: &Picture, x: i32, y: i32) {
        for v in 0..o.h {
            for u in 0..o.w {
                let c = o.get(u, v);
                let (a, b) = (x + u, y + v);
                if c[3] > 0 && a >= 0 && b >= 0 && a < self.w && b < self.h {
                    self.px[(b * self.w + a) as usize] = c;
                }
            }
        }
    }
    /// So many times as large, square for square.
    pub fn larger(&self, k: i32) -> Picture {
        let mut p = Picture::new(self.w * k, self.h * k, [0; 4]);
        for y in 0..p.h {
            for x in 0..p.w {
                p.px[(y * p.w + x) as usize] = self.get(x / k, y / k);
            }
        }
        p
    }
    /// As the bytes of a PNG file. (Not packed small: these are for looking at once.)
    pub fn png(&self) -> Vec<u8> {
        let mut raw = Vec::with_capacity((self.h * (self.w * 4 + 1)) as usize);
        for y in 0..self.h {
            raw.push(0);
            for x in 0..self.w {
                raw.extend(self.get(x, y));
            }
        }
        let mut z = vec![0x78, 0x01];
        let n = raw.chunks(65535).count();
        for (i, c) in raw.chunks(65535).enumerate() {
            z.push((i + 1 == n) as u8);
            z.extend((c.len() as u16).to_le_bytes());
            z.extend((!(c.len() as u16)).to_le_bytes());
            z.extend(c);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for v in &raw {
            a = (a + *v as u32) % 65521;
            b = (b + a) % 65521;
        }
        z.extend((b << 16 | a).to_be_bytes());
        let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
        let mut head = vec![];
        head.extend((self.w as u32).to_be_bytes());
        head.extend((self.h as u32).to_be_bytes());
        head.extend([8, 6, 0, 0, 0]);
        for (name, data) in [(b"IHDR", head), (b"IDAT", z), (b"IEND", vec![])] {
            out.extend((data.len() as u32).to_be_bytes());
            let mut c = name.to_vec();
            c.extend(data);
            out.extend(&c);
            let mut crc = !0u32;
            for v in &c {
                crc ^= *v as u32;
                for _ in 0..8 {
                    crc = if crc & 1 == 1 { crc >> 1 ^ 0xEDB8_8320 } else { crc >> 1 };
                }
            }
            out.extend((!crc).to_be_bytes());
        }
        out
    }
}
