use crate::body::mesh::Surf;
use crate::color::Canvas;
use crate::droid::form::Loose;
use glam::{Mat3, Vec2, Vec3};
/// How it is turned in a picture so wide and so high: from in front and a little from one side, and what is a good deal longer
/// than it is broad across the corner of a square, or along anything wider.
pub fn posed(size: Vec3, w: i32, h: i32) -> Mat3 {
    use std::f32::consts::PI;
    let long = size.y > 1.7 * size.x.max(size.z);
    let roll = match (long, w < h * 3 / 2) { (false, _) => 0.0, (true, true) => -44.0f32, (true, false) => -86.0 };
    // (the side of an arm says more than the front of it)
    Mat3::from_rotation_z(roll.to_radians()) * Mat3::from_rotation_x(if long { 0.06 } else { 0.16 }) * Mat3::from_rotation_y(PI - if long { 0.85 } else { 0.55 })
}

struct Easel {
    c: Canvas,
    z: Vec<f32>,
}
impl Easel {
    /// One triangle, `p` in points of the picture and the third how far off: whatever `shade` says there is at each.
    fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3], shade: impl Fn(Vec2) -> Option<[u8; 4]>) {
        let (w, h) = (self.c.w, self.c.h);
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
        if area.abs() < 1e-6 {
            return;
        }
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in (lo.y.floor().max(0.0) as i32)..=(hi.y.ceil().min(h as f32 - 1.0) as i32) {
            for x in (lo.x.floor().max(0.0) as i32)..=(hi.x.ceil().min(w as f32 - 1.0) as i32) {
                let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let k = |a: Vec3, b: Vec3| ((b.x - a.x) * (q.y - a.y) - (q.x - a.x) * (b.y - a.y)) / area;
                let (a, b, c) = (k(p[1], p[2]), k(p[2], p[0]), k(p[0], p[1]));
                if a < -1e-4 || b < -1e-4 || c < -1e-4 {
                    continue;
                }
                let (z, i) = (p[0].z * a + p[1].z * b + p[2].z * c, (y * w + x) as usize);
                if z >= self.z[i] {
                    continue;
                }
                if let Some(px) = shade(uv[0] * a + uv[1] * b + uv[2] * c) {
                    (self.z[i], self.c.px[i]) = (z, px);
                }
            }
        }
    }
}

/// A picture of it, as large as it will go in so many points across and down. It is drawn twice as large and brought down, or
/// a cable would be a row of teeth.
pub fn drawn(q: &Loose, w: i32, h: i32) -> Canvas {
    const K: i32 = 2;
    let (bw, bh) = (w * K, h * K);
    let m = posed(q.hi - q.lo, w, h);
    let mut e = Easel { c: Canvas::new(bw, bh), z: vec![f32::MAX; (bw * bh) as usize] };
    // what there is of it, seen from there
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let turned = |s: &Surf| -> Vec<Vec3> { s.pos.iter().map(|p| m * Vec3::from(*p)).collect() };
    let (body, face) = (turned(&q.body), turned(&q.face));
    for p in body.iter().chain(&face) {
        (lo, hi) = (lo.min(*p), hi.max(*p));
    }
    let span = hi - lo;
    if !(span.x > 0.0 && span.y > 0.0) {
        return Canvas::new(w, h);
    }
    let rim = 1.6 * K as f32;
    let k = ((bw as f32 - 2.0 * rim) / span.x).min((bh as f32 - 2.0 * rim) / span.y);
    let mid = (lo + hi) * 0.5;
    let sun = Vec3::new(-0.35, 0.8, 0.6).normalize();
    for (s, pos, paint) in [(&q.body, &body, &q.atlas), (&q.face, &face, &q.mien)] {
        for t in s.idx.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| pos[t[i] as usize]);
            let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
            let n = if n.z < 0.0 { -n } else { n };
            let light = 0.64 + 0.42 * n.dot(sun).max(0.0) + 0.06 * n.y;
            let p = v.map(|v| { let v = (v - mid) * k; Vec3::new(bw as f32 * 0.5 + v.x, bh as f32 * 0.5 - v.y, -v.z) });
            e.tri(p, [0, 1, 2].map(|i| Vec2::from(s.uv[t[i] as usize])), |uv| {
                let c = paint.get(((uv.x * paint.w as f32) as i32).clamp(0, paint.w - 1), ((uv.y * paint.h as f32) as i32).clamp(0, paint.h - 1));
                // (holes are holes, and what shines shines: `person.gdshader`)
                let light = match c[3] { 0..=127 => return None, 230..=251 => 1.2, 204..=229 => light.max(0.95), _ => light };
                Some([(c[0] as f32 * light).min(255.0) as u8, (c[1] as f32 * light).min(255.0) as u8, (c[2] as f32 * light).min(255.0) as u8, 255])
            });
        }
    }
    let mut out = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (mut sum, mut n) = ([0u32; 3], 0);
            for i in 0..K * K {
                let p = e.c.get(x * K + i % K, y * K + i / K);
                if p[3] > 0 {
                    n += 1;
                    (0..3).for_each(|t| sum[t] += p[t] as u32);
                }
            }
            if n * 2 >= (K * K) as u32 {
                out.put(x, y, [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
            }
        }
    }
    outline(&mut out);
    out
}
pub fn outline(c: &mut Canvas) {
    let solid: Vec<f32> = c.px.iter().filter(|p| p[3] > 200).map(|p| p[0] as f32 * 0.30 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11).collect();
    let mean = solid.iter().sum::<f32>() / solid.len().max(1) as f32;
    let k = ((62.0 - mean) / 34.0).clamp(0.0, 1.0);
    if k > 0.0 {
        for p in c.px.iter_mut().filter(|p| p[3] > 0) {
            for (i, lift) in [9.0, 12.0, 14.0].iter().enumerate() {
                p[i] = (p[i] as f32 * (1.0 + 0.75 * k) + lift * k).min(255.0) as u8;
            }
        }
    }
    let edge = [(16.0, 78.0), (11.0, 98.0), (14.0, 102.0)].map(|(a, b): (f32, f32)| (a + (b - a) * k) as u8);
    let was = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            if was.get(x, y)[3] == 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| was.inside(x + a, y + b) && was.get(x + a, y + b)[3] > 0) {
                c.put(x, y, [edge[0], edge[1], edge[2], 235]);
            }
        }
    }
}
