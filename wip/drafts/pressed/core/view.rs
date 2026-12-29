// How I look at things here: as `person.gdshader` has it, near enough. Not part of anything that is handed in.
use bloom_mill::bale::Skin;
use bloom_mill::draw::{Eye, Picture};
use glam::{Mat3, Vec2, Vec3};

fn lin(c: u8) -> f32 { let v = c as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn srgb(v: f32) -> u8 { let v = v.max(0.0); ((if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).clamp(0.0, 255.0) as u8 }

pub struct Light { pub cell: [f32; 4], pub from: Vec3, pub sky: f32 }
impl Light {
    pub fn hall() -> Light { Light { cell: [0.95, 0.88, 0.78, 0.0], from: Vec3::new(0.5, 0.8, -0.6), sky: 0.0 } }
    fn on(&self, n: Vec3) -> [f32; 3] {
        let a = n * n;
        let face = a.x * 0.74 + a.z * 0.87 + a.y * if n.y > 0.0 { 1.0 } else { 0.52 };
        let sure = self.from.length().min(1.0);
        let side = n.dot(self.from.normalize_or(Vec3::Y));
        std::array::from_fn(|i| {
            let c = self.cell[i] / (3.4 - 2.4 * self.cell[i]);
            self.sky * face + c * (0.74 + 0.26 * face) * 1.05 + 0.0098 * face + c * sure * (0.50 * side.max(0.0) - 0.40 * (-side).max(0.0) - 0.06)
        })
    }
}
/// `smooth`: look the way the corners say; or the way each triangle lies.
pub fn draw(pic: (i32, i32), eye: &Eye, light: &Light, back: [f32; 3], what: &[&Skin]) -> Picture {
    let (w, h) = pic;
    let f = (eye.to - eye.at).normalize_or(Vec3::NEG_Z);
    let r = f.cross(Vec3::Y).normalize_or(Vec3::X);
    let view = Mat3::from_cols(r, r.cross(f), -f).transpose();
    let k = h as f32 * 0.5 / (eye.fov * 0.5).to_radians().tan();
    let mut img = vec![back; (w * h) as usize];
    let mut z = vec![f32::MAX; (w * h) as usize];
    for s in what {
        let p: Vec<Vec3> = s.pos.iter().map(|p| { let c = view * (*p - eye.at); Vec3::new(w as f32 * 0.5 + c.x / -c.z * k, h as f32 * 0.5 - c.y / -c.z * k, -c.z) }).collect();
        for t in s.idx.chunks_exact(3) {
            let i = [t[0] as usize, t[1] as usize, t[2] as usize];
            let q = i.map(|i| p[i]);
            if q.iter().any(|v| v.z < 0.05) { continue; }
            let area = (q[1].x - q[0].x) * (q[2].y - q[0].y) - (q[2].x - q[0].x) * (q[1].y - q[0].y);
            if area.abs() < 1e-7 { continue; }
            let n = (s.pos[i[2]] - s.pos[i[0]]).cross(s.pos[i[1]] - s.pos[i[0]]).normalize_or(Vec3::Y);
            let n = if n.dot(eye.at - s.pos[i[0]]) < 0.0 { -n } else { n };
            let l = light.on(n);
            let (lo, hi) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]));
            for y in (lo.y.floor() as i32).max(0)..=(hi.y.ceil() as i32).min(h - 1) {
                for x in (lo.x.floor() as i32).max(0)..=(hi.x.ceil() as i32).min(w - 1) {
                    let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let e = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                    let g = [e(q[1], q[2]) / q[0].z, e(q[2], q[0]) / q[1].z, e(q[0], q[1]) / q[2].z];
                    if g.iter().any(|v| *v < -1e-6) { continue; }
                    let sum = g[0] + g[1] + g[2];
                    let (far, o) = (1.0 / sum, (y * w + x) as usize);
                    if far >= z[o] { continue; }
                    let g = g.map(|v| v / sum);
                    let uv = s.uv[i[0]] * g[0] + s.uv[i[1]] * g[1] + s.uv[i[2]] * g[2];
                    let c = s.texel(uv);
                    if c[3] < 128 { continue; }
                    let tint: [f32; 3] = std::array::from_fn(|j| (0..3).map(|v| s.tint[i[v]][j] as f32 / 255.0 * g[v]).sum());
                    let glow = if (230..252).contains(&c[3]) { 2.6 } else if (204..229).contains(&c[3]) { 0.4 } else { 0.0 };
                    z[o] = far;
                    img[o] = std::array::from_fn(|j| { let v = lin(c[j]) * tint[j]; v * (l[j] + glow) });
                }
            }
        }
    }
    Picture { w, h, px: img.iter().map(|c| [srgb(c[0]), srgb(c[1]), srgb(c[2]), 255]).collect() }
}
