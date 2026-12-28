//! A picture of a machine without any engine: in the dark it stands in, by the light of its own fires, with whoever is in it. For looking
//! at a moment, or at a row of moments side by side, in about a second.

use crate::body::Vert4;
use crate::kit::Bench;
use crate::paint::shines;
use crate::rig::{Frame, Rig};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Vec2, Vec3};

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}

/// Whoever looks: from where, at what, and how much of it they see (degrees from top to bottom).
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: Vec3,
    pub to: Vec3,
    pub fov: f32,
}
impl Eye {
    /// Round a thing: so many degrees from straight before it (towards its left hand), so many above, so far off.
    pub fn round(to: Vec3, yaw: f32, pitch: f32, far: f32) -> Eye {
        let (y, p) = (yaw.to_radians(), pitch.to_radians());
        Eye { at: to + Vec3::new(y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()) * far, to, fov: 45.0 }
    }
}

#[derive(Clone, Debug)]
pub struct Room {
    /// what light there is everywhere
    pub dim: [f32; 3],
    /// where a lamp is, its colour, how far it reaches
    pub lights: Vec<(Vec3, [f32; 3], f32)>,
    /// what the air is full of: its colour, and how much of it to the metre
    pub haze: ([f32; 3], f32),
    pub floor: bool,
    /// how far behind it a wall stands
    pub wall: Option<f32>,
}
impl Room {
    /// By the light of a furnace somewhere to the left, and a lamp high on the right.
    pub fn mill() -> Room {
        Room { dim: [0.060, 0.046, 0.042], lights: vec![(Vec3::new(5.0, 3.0, -5.0), [1.0, 0.50, 0.17], 13.0), (Vec3::new(-4.5, 5.5, -2.5), [0.95, 0.72, 0.42], 9.0), (Vec3::new(0.0, 4.0, 4.0), [0.55, 0.22, 0.08], 8.0)], haze: ([0.016, 0.0078, 0.0036], 0.045), floor: true, wall: None }
    }
    /// Plain light, for looking at how a thing is made.
    pub fn plain() -> Room {
        Room { dim: [0.46, 0.46, 0.48], lights: vec![(Vec3::new(5.0, 8.0, -7.0), [0.95, 0.93, 0.88], 26.0)], haze: ([0.0; 3], 0.0), floor: true, wall: None }
    }
}

/// A flying thing in a picture: where, how large (metres), its colour (above one it shines), how solid.
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub p: Vec3,
    /// where it was a moment ago: it is drawn as a streak
    pub q: Vec3,
    pub r: f32,
    pub c: [f32; 3],
    pub a: f32,
}

pub struct Scene<'a> {
    pub rigs: Vec<(&'a Rig, &'a Frame, Affine3A, &'a [f32], &'a [f32])>,
    pub loose: Vec<Vert4>,
    pub motes: Vec<Mote>,
}

struct Tri {
    p: [Vec3; 3],
    uv: [Vec2; 3],
    n: Vec3,
    rig: usize,
    c: [u8; 3],
    polish: f32,
    heat: f32,
    /// how brightly its part burns
    lit: f32,
}

fn lin(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn out(v: f32) -> u8 {
    // a little softer at the bright end, as in the game
    let v = v.max(0.0);
    let v = if v > 0.75 { 0.75 + 0.25 * (1.0 - (-(v - 0.75) * 1.6).exp()) } else { v };
    (if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } * 255.0).clamp(0.0, 255.0) as u8
}

/// What something glows like that is so hot, 0..1.
pub fn hot(h: f32) -> [f32; 3] {
    let h = h.clamp(0.0, 1.0);
    let k = h * h;
    [k * 2.6, (h - 0.25).max(0.0).powi(2) * 2.6, (h - 0.60).max(0.0).powi(2) * 3.6]
}

pub fn picture(w: i32, h: i32, eye: &Eye, room: &Room, s: &Scene) -> Picture {
    let lut: Vec<f32> = (0..=255u8).map(lin).collect();
    let f = (eye.to - eye.at).normalize_or(Vec3::NEG_Z);
    let r = f.cross(Vec3::Y).normalize_or(Vec3::X);
    let view = Mat3::from_cols(r, r.cross(f), -f).transpose();
    let k = h as f32 * 0.5 / (eye.fov * 0.5).to_radians().tan();
    let near = 0.05;
    let mut tris: Vec<Tri> = vec![];
    let floor = room_of(room, eye);
    let still = floor.solve(&floor.still(), &[]);
    let base = [1.0f32];
    let mut all: Vec<(&Rig, &Frame, Affine3A, &[f32], &[f32])> = vec![(&floor, &still, Affine3A::IDENTITY, &[], &base)];
    all.extend(s.rigs.iter().copied());
    for (ri, (rig, fr, place, heat, lamps)) in all.iter().enumerate() {
        // (what has a lamp on it shines as brightly as that burns)
        let mut lit = vec![f32::NAN; rig.bones.len()];
        for (l, k) in rig.lamps.iter().zip(lamps.iter()) { lit[l.bone as usize] = lit[l.bone as usize].max(*k); }
        if rig.lamps.is_empty() { if let Some(k) = lamps.first() { lit.fill(*k); } }
        let xs: Vec<Affine3A> = fr.bones.iter().map(|b| *place * *b).collect();
        for t in rig.idx.chunks_exact(3).chain(rig.open.chunks_exact(3)) {
            let v = [0, 1, 2].map(|i| &rig.verts[t[i] as usize]);
            let x = &xs[v[0].bone as usize];
            let p = v.map(|v| x.transform_point3(v.p));
            let n = x.transform_vector3(v[0].n).normalize_or(Vec3::Y);
            if n.dot(eye.at - p[0]) <= 0.0 {
                continue;
            }
            tris.push(Tri { p, uv: v.map(|v| v.uv), n, rig: ri, c: v[0].tint, polish: v[0].polish, heat: heat.get(v[0].bone as usize).copied().unwrap_or(0.0), lit: Some(lit[v[0].bone as usize]).filter(|k| !k.is_nan()).unwrap_or(1.0) });
        }
    }
    for t in s.loose.chunks_exact(3) {
        if t[0].n.dot(eye.at - t[0].p) > 0.0 {
            tris.push(Tri { p: [t[0].p, t[1].p, t[2].p], uv: [Vec2::ZERO; 3], n: t[0].n, rig: usize::MAX, c: t[0].c, polish: 0.3, heat: 0.0, lit: 1.0 });
        }
    }
    // seen from the eye; what reaches behind it is cut off there
    let mut seen: Vec<([Vec3; 3], [Vec2; 3], [Vec3; 3], usize)> = vec![];
    for (i, t) in tris.iter().enumerate() {
        let c = t.p.map(|p| view * (p - eye.at));
        let inside = c.map(|c| -c.z > near);
        if inside.iter().all(|b| !b) {
            continue;
        }
        let mut poly: Vec<(Vec3, Vec2, Vec3)> = vec![];
        for a in 0..3 {
            let b = (a + 1) % 3;
            if inside[a] { poly.push((c[a], t.uv[a], t.p[a])); }
            if inside[a] != inside[b] {
                let q = (-near - c[a].z) / (c[b].z - c[a].z);
                poly.push((c[a].lerp(c[b], q), t.uv[a].lerp(t.uv[b], q), t.p[a].lerp(t.p[b], q)));
            }
        }
        for j in 1..poly.len().saturating_sub(1) {
            let q = [poly[0], poly[j], poly[j + 1]];
            seen.push((q.map(|v| Vec3::new(w as f32 * 0.5 + v.0.x / -v.0.z * k, h as f32 * 0.5 - v.0.y / -v.0.z * k, -v.0.z)), q.map(|v| v.1), q.map(|v| v.2), i));
        }
    }
    let shade = |t: &Tri, uv: Vec2, wp: Vec3, dist: f32| -> Option<[f32; 3]> {
        let (rgb, glow) = if t.rig == usize::MAX { (t.c.map(|c| lut[c as usize]), if t.c == [120, 226, 255] { 1.0 } else { 0.0 }) } else {
            let r = all[t.rig].0;
            let p = r.px[((uv.y * r.h as f32) as i32).clamp(0, r.h - 1) as usize * r.w as usize + ((uv.x * r.w as f32) as i32).clamp(0, r.w - 1) as usize];
            if p[3] < 64 { return None; }
            ([0, 1, 2].map(|i| lut[p[i] as usize] * t.c[i] as f32 / 255.0), shines(p[3]))
        };
        let n = t.n;
        let q = n * n;
        let face = q.x * 0.74 + q.z * 0.87 + q.y * if n.y > 0.0 { 1.0 } else { 0.5 };
        let mut l = room.dim.map(|d| d * face);
        let look = (wp - eye.at).normalize_or(Vec3::NEG_Z);
        for (at, c, reach) in &room.lights {
            let d = *at - wp;
            let far = d.length();
            let fall = (1.0 - far / reach).max(0.0).powi(2) / (1.0 + far * 0.10);
            let side = n.dot(d / far.max(1e-3));
            let much = fall * (side.max(0.0) * 0.86 + 0.14) * 1.9;
            let shine = (look - n * 2.0 * look.dot(n)).dot(d / far.max(1e-3)).max(0.0).powf(18.0 + 40.0 * t.polish) * t.polish * t.polish * fall * 2.4;
            for i in 0..3 { l[i] += c[i] * (much + shine * 1.2); }
        }
        let h = hot(t.heat);
        let mut c = [0, 1, 2].map(|i| rgb[i] * (l[i] * (1.0 - glow) + glow * 2.3 * t.lit) + h[i] * (0.55 + 0.45 * rgb[i]));
        let air = 1.0 - (-dist * room.haze.1).exp();
        for i in 0..3 { c[i] += (room.haze.0[i] - c[i]) * air; }
        Some(c)
    };
    let bands = 8usize;
    let rows = (h as usize).div_ceil(bands);
    let mut img = vec![[0.0f32; 3]; (w * h) as usize];
    let mut depth = vec![f32::MAX; (w * h) as usize];
    std::thread::scope(|sc| {
        for (b, (px, dz)) in img.chunks_mut(rows * w as usize).zip(depth.chunks_mut(rows * w as usize)).enumerate() {
            let (seen, tris, shade) = (&seen, &tris, &shade);
            sc.spawn(move || {
                let y0 = (b * rows) as i32;
                let y1 = y0 + (px.len() / w as usize) as i32;
                px.fill(room.haze.0);
                for (p, uv, wp, ti) in seen {
                    let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
                    if area.abs() < 1e-6 { continue; }
                    let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
                    let (ya, yb) = ((lo.y.floor() as i32).max(y0), (hi.y.ceil() as i32).min(y1 - 1));
                    let (xa, xb) = ((lo.x.floor() as i32).max(0), (hi.x.ceil() as i32).min(w - 1));
                    let q = p.map(|p| 1.0 / p.z);
                    for y in ya..=yb {
                        for x in xa..=xb {
                            let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                            let e = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                            let g = [e(p[1], p[2]), e(p[2], p[0]), e(p[0], p[1])];
                            if g.iter().any(|b| *b < -1e-5) { continue; }
                            let s = q[0] * g[0] + q[1] * g[1] + q[2] * g[2];
                            let z = 1.0 / s;
                            let i = ((y - y0) * w + x) as usize;
                            if z >= dz[i] { continue; }
                            let m = [q[0] * g[0] / s, q[1] * g[1] / s, q[2] * g[2] / s];
                            let t = uv[0] * m[0] + uv[1] * m[1] + uv[2] * m[2];
                            let at = wp[0] * m[0] + wp[1] * m[1] + wp[2] * m[2];
                            if let Some(c) = shade(&tris[*ti], t, at, z) { (px[i], dz[i]) = (c, z); }
                        }
                    }
                }
            });
        }
    });
    // what flies about: streaks and puffs, over what lies behind them
    let mut motes: Vec<&Mote> = s.motes.iter().collect();
    motes.sort_by(|a, b| (b.p - eye.at).length_squared().total_cmp(&(a.p - eye.at).length_squared()));
    for m in motes {
        let (a, b) = (view * (m.p - eye.at), view * (m.q - eye.at));
        if -a.z < near || -b.z < near { continue; }
        let put = |v: Vec3| Vec2::new(w as f32 * 0.5 + v.x / -v.z * k, h as f32 * 0.5 - v.y / -v.z * k);
        let (pa, pb) = (put(a), put(b));
        let r = (m.r / -a.z * k).max(0.6);
        let (lo, hi) = (pa.min(pb) - r, pa.max(pb) + r);
        for y in (lo.y as i32).max(0)..=(hi.y as i32).min(h - 1) {
            for x in (lo.x as i32).max(0)..=(hi.x as i32).min(w - 1) {
                let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let d = pb - pa;
                let u = if d.length_squared() > 1e-6 { ((c - pa).dot(d) / d.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                let off = (c - pa - d * u).length() / r;
                let i = (y * w + x) as usize;
                if off >= 1.0 || depth[i] < -a.z { continue; }
                // (a puff in whole squares, like the rest)
                let soft = if m.r > 0.06 { ((1.0 - off) * 4.0).ceil() / 4.0 } else { 1.0 };
                let al = m.a * soft;
                for j in 0..3 { img[i][j] = if m.c[0] > 1.0 { img[i][j] + m.c[j] * al } else { img[i][j] * (1.0 - al) + m.c[j] * al }; }
            }
        }
    }
    Picture { w, h, px: img.iter().map(|c| [out(c[0]), out(c[1]), out(c[2]), 255]).collect() }
}

/// A floor to stand on, a square metre to the slab, and a wall behind.
fn room_of(room: &Room, eye: &Eye) -> Rig {
    let mut k = Bench::new(77);
    if room.floor {
        let m = S::IRON.weave(crate::paint::Weave::Tread).lit(0.8);
        let (x, z) = (eye.to.x.round(), eye.to.z.round());
        for i in -4..4 {
            for j in -4..4 {
                k.quad([Vec3::new(x + i as f32 * 3.0, 0.0, z + j as f32 * 3.0 + 3.0), Vec3::new(x + i as f32 * 3.0, 0.0, z + j as f32 * 3.0), Vec3::new(x + i as f32 * 3.0 + 3.0, 0.0, z + j as f32 * 3.0), Vec3::new(x + i as f32 * 3.0 + 3.0, 0.0, z + j as f32 * 3.0 + 3.0)], Some(Vec3::Y), m);
            }
        }
    }
    if let Some(z) = room.wall {
        for i in -4..4 {
            for j in 0..4 {
                let (x, y) = (i as f32 * 3.0, j as f32 * 3.0);
                k.quad([Vec3::new(x, y + 3.0, z), Vec3::new(x, y, z), Vec3::new(x + 3.0, y, z), Vec3::new(x + 3.0, y + 3.0, z)], Some(Vec3::NEG_Z), S::PLATE_DARK);
            }
        }
    }
    if k.tiles.is_empty() {
        k.cube([0.0, -900.0, 0.0], [0.1; 3], S::IRON);
    }
    Rig::of(k)
}

impl Picture {
    pub fn new(w: i32, h: i32, c: [u8; 4]) -> Picture {
        Picture { w, h, px: vec![c; (w * h) as usize] }
    }
    /// Lay another picture on this one.
    pub fn stamp(&mut self, o: &Picture, x: i32, y: i32) {
        for v in 0..o.h {
            for u in 0..o.w {
                let (a, b) = (x + u, y + v);
                if a >= 0 && b >= 0 && a < self.w && b < self.h {
                    self.px[(b * self.w + a) as usize] = o.px[(v * o.w + u) as usize];
                }
            }
        }
    }
    /// Words in a corner of it.
    pub fn note(&mut self, x: i32, y: i32, s: &str, size: i32) {
        let mut t = crate::paint::Tile::blank(self.w, self.h, S::IRON);
        t.write(x, y, s, size, [255, 236, 200, 255]);
        for (p, q) in self.px.iter_mut().zip(&t.px) {
            if q[3] > 0 { *p = *q; }
        }
    }
    /// Half as large, four squares to one: the same without steps along its edges.
    pub fn half(&self) -> Picture {
        let (w, h) = (self.w / 2, self.h / 2);
        let px = (0..w * h).map(|i| {
            let (x, y) = ((i % w) * 2, (i / w) * 2);
            let g = |a: i32, b: i32| self.px[((y + b) * self.w + x + a) as usize];
            let q = [g(0, 0), g(1, 0), g(0, 1), g(1, 1)];
            [0, 1, 2, 3].map(|c| (q.iter().map(|p| p[c] as u32).sum::<u32>() / 4) as u8)
        }).collect();
        Picture { w, h, px }
    }
    /// As the bytes of a PNG file.
    pub fn png(&self) -> Vec<u8> {
        let mut raw = Vec::with_capacity((self.h * (self.w * 3 + 1)) as usize);
        let row = |y: i32| &self.px[(y * self.w) as usize..((y + 1) * self.w) as usize];
        for y in 0..self.h {
            // each row as it differs from the one above
            raw.push(if y > 0 { 2 } else { 0 });
            for x in 0..self.w as usize {
                for c in 0..3 {
                    raw.push(row(y)[x][c].wrapping_sub(if y > 0 { row(y - 1)[x][c] } else { 0 }));
                }
            }
        }
        let z = squeeze(&raw);
        let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
        let mut head = vec![];
        head.extend((self.w as u32).to_be_bytes());
        head.extend((self.h as u32).to_be_bytes());
        head.extend([8, 2, 0, 0, 0]);
        let table: Vec<u32> = (0..256u32).map(|i| (0..8).fold(i, |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 })).collect();
        for (name, data) in [(b"IHDR", head), (b"IDAT", z), (b"IEND", vec![])] {
            out.extend((data.len() as u32).to_be_bytes());
            let mut c = name.to_vec();
            c.extend(data);
            out.extend(&c);
            out.extend((!c.iter().fold(!0u32, |k, v| k >> 8 ^ table[((k ^ *v as u32) & 255) as usize])).to_be_bytes());
        }
        out
    }
}

/// zlib, with the plainest of its codes: what has just been said is referred to, the rest is spelt out.
fn squeeze(d: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    let (mut acc, mut n) = (0u64, 0u32);
    let mut bits = |z: &mut Vec<u8>, v: u32, k: u32| { acc |= (v as u64) << n; n += k; while n >= 8 { z.push(acc as u8); acc >>= 8; n -= 8; } };
    let rev = |v: u32, k: u32| (0..k).fold(0, |r, i| r | (v >> i & 1) << (k - 1 - i));
    let sym = |s: u32| if s < 144 { (rev(0x30 + s, 8), 8) } else if s < 256 { (rev(0x190 + s - 144, 9), 9) } else if s < 280 { (rev(s - 256, 7), 7) } else { (rev(0xC0 + s - 280, 8), 8) };
    const LEN: [(u32, u32); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
    bits(&mut z, 1, 1);
    bits(&mut z, 1, 2);
    let mut last = vec![usize::MAX; 1 << 15];
    let mut i = 0;
    while i < d.len() {
        let mut found = (0usize, 0usize);
        if i + 4 <= d.len() {
            let h = ((d[i] as u32 | (d[i + 1] as u32) << 8 | (d[i + 2] as u32) << 16 | (d[i + 3] as u32) << 24).wrapping_mul(2_654_435_761) >> 17) as usize;
            let j = last[h];
            last[h] = i;
            if j != usize::MAX && i - j <= 32768 {
                let l = (0..258.min(d.len() - i)).take_while(|k| d[j + k] == d[i + k]).count();
                if l >= 4 { found = (l, i - j); }
            }
        }
        if found.0 >= 4 {
            let c = LEN.iter().rposition(|q| q.0 <= found.0 as u32).unwrap_or(0);
            let (s, k) = sym(257 + c as u32);
            bits(&mut z, s, k);
            bits(&mut z, found.0 as u32 - LEN[c].0, LEN[c].1);
            let far = found.1 as u32;
            let (mut code, mut base, mut extra) = (0u32, 1u32, 0u32);
            for c in 0..30u32 {
                let e = if c < 4 { 0 } else { c / 2 - 1 };
                let b = if c < 4 { c + 1 } else { ((2 + (c & 1)) << e) + 1 };
                if b <= far { (code, base, extra) = (c, b, e); }
            }
            bits(&mut z, rev(code, 5), 5);
            bits(&mut z, far - base, extra);
            i += found.0;
        } else {
            let (s, k) = sym(d[i] as u32);
            bits(&mut z, s, k);
            i += 1;
        }
    }
    let (s, k) = sym(256);
    bits(&mut z, s, k);
    bits(&mut z, 0, 7);
    let (mut a, mut b) = (1u32, 0u32);
    for v in d {
        a = (a + *v as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend((b << 16 | a).to_be_bytes());
    z
}
