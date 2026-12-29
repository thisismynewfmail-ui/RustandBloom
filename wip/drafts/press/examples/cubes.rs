//! For looking at what a press makes of somebody.
//!   cubes out.png [doll=nan,fem,..] [has=63,15] [seed=0,1] [k=0,0.4,0.8,1] [yaw=24,115,210] [size=330x330] [fold=0]
use bloom_mill::bale::*;
use bloom_mill::doll::Doll;
use bloom_mill::draw::{Eye, Picture};
use bloom_mill::squash::*;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use std::collections::HashMap;

/// Whose child each bone is, as the game numbers them.
fn parents(n: usize) -> Vec<usize> {
    let mut p = vec![0, 0, 1, 2, 3, 4, 3, 6, 7, 8, 9, 9, 3, 12, 13, 14, 15, 15, 1, 18, 19, 20, 1, 22, 23, 24, 5, 26, 27, 28, 5, 30, 5, 32, 5];
    p.extend(std::iter::repeat_n(1, 60));
    p.extend([1, 95, 1, 1]);
    p.truncate(n);
    p
}
fn euler(v: [f32; 3]) -> Quat {
    Quat::from_rotation_y(-v[1].to_radians()) * Quat::from_rotation_x(-v[0].to_radians()) * Quat::from_rotation_z(-v[2].to_radians())
}
/// Folded up: where every bone is, metres.
fn ball(rest: &[Vec3], kind: usize) -> Vec<Affine3A> {
    let par = parents(rest.len());
    let mut q = vec![Quat::IDENTITY; rest.len()];
    let (rx, ry, rz) = (|d: f32| Quat::from_rotation_x(d.to_radians()), |d: f32| Quat::from_rotation_y(d.to_radians()), |d: f32| Quat::from_rotation_z(d.to_radians()));
    q[1] = euler([-6.0, 0.0, 0.0]);
    q[2] = euler([60.0, 0.0, 0.0]);
    q[3] = euler([60.0, 0.0, 0.0]);
    q[4] = euler([-59.0, 0.0, 0.0]);
    q[5] = euler([-56.0, 0.0, 0.0]);
    let _ = kind;
    for (s, t, a) in [(-1.0f32, 18usize, 7usize), (1.0, 22, 13)] {
        q[t] = rz(s * 4.0) * rx(135.0);
        q[t + 1] = rx(-155.0);
        q[t + 2] = rx(26.0);
        q[a] = rz(s * 28.0) * rx(97.0);
        q[a + 1] = ry(s * 60.0) * rx(150.0);
    }
    let mut g = vec![Affine3A::IDENTITY; rest.len()];
    for i in 1..rest.len() {
        g[i] = g[par[i]] * Affine3A::from_rotation_translation(q[i], rest[i] - rest[par[i]]);
    }
    // what hangs from the hips lies along the legs, before them and under them
    let hip = [18usize, 22].map(|b| Vec3::from(g[b].translation));
    let knee = [19usize, 23].map(|b| Vec3::from(g[b].translation));
    let foot = [20usize, 24].map(|b| Vec3::from(g[b].translation));
    for c in 0..12 {
        for r in 0..5 {
            let i = 35 + c * 5 + r;
            if i >= rest.len() { continue; }
            let seam = Vec3::new(rest[35 + c * 5].x, rest[2].y, rest[35 + c * 5].z);
            let l = seam.y - rest[i].y;
            let v = (0.5 + seam.x / 0.25).clamp(0.0, 1.0);
            let at = |p: [Vec3; 2]| p[0].lerp(p[1], v);
            let front = seam.z < 0.02;
            let side = Vec3::X * (seam.x - seam.x.clamp(-0.10, 0.10));
            let pin = g[1].transform_point3(seam - rest[1]);
            let up = Vec3::Y * 0.07;
            let way = if front { [pin, at(hip) + Vec3::new(0.0, 0.05, -0.06) + side, at(knee) + up + side + Vec3::new(0.0, 0.0, -0.04), at(foot) + side + Vec3::new(0.0, -0.02, -0.08)] } else { [pin, at(hip) + side + Vec3::new(0.0, -0.07, 0.10), at(hip) + side + Vec3::new(0.0, -0.11, -0.05), at(foot) + side + Vec3::new(0.0, -0.06, 0.0)] };
            let (mut k, mut gone) = (0, 0.0);
            while k < 2 && gone + way[k].distance(way[k + 1]) < l { gone += way[k].distance(way[k + 1]); k += 1; }
            let p = way[k] + (way[k + 1] - way[k]).normalize_or(Vec3::NEG_Y) * (l - gone).min(0.5);
            let down = (way[k + 1] - way[k]).normalize_or(Vec3::NEG_Y);
            let x = Vec3::X - down * down.x;
            let y = -down;
            let x = x.normalize_or(Vec3::Z);
            g[i] = Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), p);
        }
    }
    g
}
fn lin(c: u8) -> f32 { let v = c as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn srgb(v: f32) -> u8 { let v = v.max(0.0); ((if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).clamp(0.0, 255.0) as u8 }

/// As `person.gdshader` has it: what light there is where it stands, and from where.
struct Light { cell: [f32; 3], from: Vec3 }
fn lit(l: &Light, n: Vec3) -> [f32; 3] {
    let a = n * n;
    let face = a.x * 0.74 + a.z * 0.87 + a.y * if n.y > 0.0 { 1.0 } else { 0.52 };
    let side = n.dot(l.from.normalize());
    std::array::from_fn(|i| {
        let c = l.cell[i] / (3.4 - 2.4 * l.cell[i]);
        c * (0.74 + 0.26 * face) * 1.05 + 0.0098 * face + c * (0.50 * side.max(0.0) - 0.40 * (-side).max(0.0) - 0.06)
    })
}
/// One painted thing with its corners moved, and what is to be said of the colour at each place: told where that was before and where it is.
type Say<'a> = &'a (dyn Fn(Vec3, Vec3, Vec3, Vec2, &Skin) -> Option<([f32; 3], Vec3)> + Sync);
fn draw(pic: (i32, i32), eye: &Eye, light: &Light, back: [f32; 3], what: &[(&Skin, &[Vec3], Say)]) -> Picture {
    let (w, h) = pic;
    let f = (eye.to - eye.at).normalize_or(Vec3::NEG_Z);
    let r = f.cross(Vec3::Y).normalize_or(Vec3::X);
    let view = Mat3::from_cols(r, r.cross(f), -f).transpose();
    let k = h as f32 * 0.5 / (eye.fov * 0.5).to_radians().tan();
    let mut img = vec![back; (w * h) as usize];
    let mut z = vec![f32::MAX; (w * h) as usize];
    for (s, was, say) in what {
        let p: Vec<Vec3> = s.pos.iter().map(|p| { let c = view * (*p - eye.at); Vec3::new(w as f32 * 0.5 + c.x / -c.z * k, h as f32 * 0.5 - c.y / -c.z * k, -c.z) }).collect();
        for t in s.idx.chunks_exact(3) {
            let i = [t[0] as usize, t[1] as usize, t[2] as usize];
            let q = i.map(|i| p[i]);
            if q.iter().any(|v| v.z < 0.05) { continue; }
            let area = (q[1].x - q[0].x) * (q[2].y - q[0].y) - (q[2].x - q[0].x) * (q[1].y - q[0].y);
            if area.abs() < 1e-7 { continue; }
            let n = (s.pos[i[2]] - s.pos[i[0]]).cross(s.pos[i[1]] - s.pos[i[0]]).normalize_or(Vec3::Y);
            let n = if n.dot(eye.at - s.pos[i[0]]) < 0.0 { -n } else { n };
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
                    let mix3 = |v: &[Vec3]| v[i[0]] * g[0] + v[i[1]] * g[1] + v[i[2]] * g[2];
                    let uv = s.uv[i[0]] * g[0] + s.uv[i[1]] * g[1] + s.uv[i[2]] * g[2];
                    if let Some((c, n)) = say(mix3(was), mix3(&s.pos), n, uv, s) {
                        let l = lit(light, n);
                        z[o] = far;
                        img[o] = std::array::from_fn(|i| if c[i] >= 10.0 { c[i] - 10.0 } else { c[i] * l[i] });
                    }
                }
            }
        }
    }
    Picture { w, h, px: img.iter().map(|c| [srgb(c[0]), srgb(c[1]), srgb(c[2]), 255]).collect() }
}
/// What `person.gdshader` makes of a texel by itself.
fn plain(s: &Skin, uv: Vec2) -> Option<[f32; 3]> {
    let c = s.texel(uv);
    if c[3] < 128 { return None; }
    let k = if (230..252).contains(&c[3]) { 2.6 } else if (204..229).contains(&c[3]) { 0.3 } else { 0.0 };
    Some(std::array::from_fn(|i| { let v = lin(c[i]); if k > 1.0 { 10.0 + v * k } else { v * (1.0 + k) } }))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let list = |k: &str, d: &str| o.get(k).copied().unwrap_or(d).split(',').map(|s| s.to_string()).collect::<Vec<_>>();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((330, 330));
    let dir = std::env::var("DOLLS").unwrap_or_else(|_| "/tmp/claude-0/s/988394540130/scratchpad/mill/dolls".into());
    let rows: Vec<(String, u8, u32)> = list("doll", "nan").into_iter().flat_map(|d| list("has", "63").into_iter().flat_map(move |h| { let d = d.clone(); list("seed", "0").into_iter().map(move |s| (d.clone(), h.parse().unwrap(), s.parse().unwrap())) })).collect();
    let cols: Vec<(f32, f32)> = list("k", "1").iter().flat_map(|k| list("yaw", "24,115,205,295").into_iter().map(move |y| (k.parse().unwrap(), y.parse().unwrap()))).collect();
    let mut out = Picture::new(w * cols.len() as i32, h * rows.len() as i32, [0, 0, 0, 255]);
    for (r, (d, has, seed)) in rows.iter().enumerate() {
        let doll = Doll::load(&format!("{dir}/{d}.doll")).expect("no such doll");
        let rest = doll.rest().to_vec();
        let g = ball(&rest, seed.wrapping_add(n("fold", 0.0) as u32) as usize);
        let m: Vec<Affine3A> = (0..rest.len()).map(|i| g[i] * Affine3A::from_translation(-rest[i])).collect();
        let t0 = std::time::Instant::now();
        let s = doll.moved_by(&m, *has).map(|s| s.finer(n("fine", 0.035)));
        let (mid, half) = room(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])));
        let side = o.get("side").and_then(|s| s.parse().ok()).unwrap_or_else(|| cube(half)) * 0.5;
        let from = half * 1.01;
        let shut = Press { room: Affine3A::from_translation(mid), from, now: Vec3::splat(side).min(from), fill: 0.0, seed: *seed as u64, far: None, ..Press::default() };
        let far = Far::of_faces(s.iter().flat_map(|s| s.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| shut.inside(s.pos[i as usize] - mid) / shut.now))));
        println!("{d} {has} {seed}: {} + {} triangles, folded {:.2} x {:.2} x {:.2}, a cube of {:.2}; {} ms", s[0].idx.len() / 3, s[1].idx.len() / 3, half.x * 2.0, half.y * 2.0, half.z * 2.0, side * 2.0, t0.elapsed().as_millis());
        for (c, (k, yaw)) in cols.iter().enumerate() {
            let press = Press { now: from.lerp(shut.now, (k / 0.75).min(1.0)), fill: ((k - 0.6) / 0.4).clamp(0.0, 1.0), far: Some(far.clone()), ..shut.clone() };
            let was: Vec<Vec<Vec3>> = s.iter().map(|s| s.pos.iter().map(|p| *p - mid).collect()).collect();
            let now: Vec<Skin> = s.iter().zip(&was).map(|(s, w)| Skin { pos: w.iter().map(|p| if *k > 0.0 { press.inside(*p) } else { *p }).collect(), ..s.clone() }).collect();
            let eye = Eye { fov: 34.0, ..Eye::round(Vec3::ZERO, *yaw, n("pitch", 22.0), 1.75 * (side / 0.25).max(1.0) * n("far", 1.0)) };
            let light = Light { cell: [0.95, 0.90, 0.84], from: Vec3::new(0.5, 0.8, -0.6) };
            let say = |p: Vec3, q: Vec3, geo: Vec3, uv: Vec2, s: &Skin| -> Option<([f32; 3], Vec3)> {
                let c = plain(s, uv)?;
                if *k <= 0.0 { return Some((c, geo)); }
                let l = press.look(p, q, geo, s.w == 52);
                Some((std::array::from_fn(|i| if c[i] >= 10.0 { c[i] } else { c[i] * l.0[i] + l.1[i] }), l.2))
            };
            let what: Vec<(&Skin, &[Vec3], Say)> = now.iter().zip(&was).map(|(s, w)| (s, &w[..], &say as Say)).collect();
            out.stamp(&draw((w * 2, h * 2), &eye, &light, [0.02, 0.012, 0.008], &what).half(), c as i32 * w, r as i32 * h);
        }
    }
    std::fs::write(a.iter().find(|w| !w.contains('=')).expect("where to"), out.png()).expect("somewhere to write to");
}
