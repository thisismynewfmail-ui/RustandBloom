//! A picture of a machine without any engine: in the dark it stands in, by the light of its own fires, with whoever is in it. For looking
//! at a moment, or at a row of moments side by side, in about a second.

use crate::body::Vert4;
use crate::fly::Sort;
use crate::hall::{self, Cone, Haze, Hearth};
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
    /// the light and the air of the game (`hall.rs`), instead of what stands above; `lights` are then the lamps on a machine itself
    pub hall: Option<Hall>,
}
/// A place in the works, as far as light goes.
#[derive(Clone, Debug)]
pub struct Hall {
    /// lamps and fires that are blocks: where, and their levels of red, green and blue, up to fifteen
    pub blocks: Vec<(Vec3, [f32; 3])>,
    /// fires that live, and how much of its light each gives just now
    pub fires: Vec<(Hearth, f32)>,
    /// what flashes at this moment: where, its colour, how strong, how far it reaches (`fly::glims`)
    pub glims: Vec<(Vec3, [f32; 3], f32, f32)>,
    pub haze: Haze,
    /// lamps that hang in the hall: only what one sees of them in the air
    pub lamps: Vec<Cone>,
    /// how far the eye has opened in the dark
    pub eye: f32,
}
impl Hall {
    /// The flood at a place: every lamp gives up a level for every metre along the three ways.
    pub fn cell(&self, w: Vec3) -> [f32; 3] {
        self.blocks.iter().fold([0.0; 3], |c, (at, l)| { let far = (*at - w).abs().element_sum(); [0, 1, 2].map(|i| c[i].max((l[i] - far).max(0.0) / 15.0)) })
    }
    /// All the light there is on a face at `w` that looks along `n`.
    pub fn light(&self, w: Vec3, n: Vec3, lamps: &[(Vec3, [f32; 3], f32)]) -> [f32; 3] {
        let mut l = hall::light_on(hall::kindle(self.cell(w + n * 0.15), w, &self.fires), n);
        let f = hall::fire_on(w, n, &self.fires);
        (0..3).for_each(|i| l[i] += f[i]);
        for (at, hue, power, reach, decay) in lamps.iter().map(|q| (q.0, q.1, LAMP, q.2, 0.6)).chain(self.glims.iter().map(|q| (q.0, q.1, q.2, q.3, 1.4))) {
            // (a lamp of the engine's, without a shadow; those on machines are soft near by, or a hand that holds one would burn whatever it touches white)
            let d = at - w;
            let r = d.length();
            if r >= reach { continue; }
            let k = (1.0 - (r / reach).powi(4)).powi(2) * r.max(0.12).powf(-decay) * ((n.dot(d / r.max(1e-3)) + 0.1) / 1.1).clamp(0.0, 1.0) * power;
            (0..3).for_each(|i| l[i] += hue[i] * k);
        }
        l
    }
}
/// How strong the lamps on a machine are. (`mill_air.rs` asks here.)
pub const LAMP: f32 = 0.62;

impl Room {
    /// As in the works: a furnace to the left and in front, somewhere below in the shaft; a lamp in a cage high on the right; embers behind.
    pub fn works() -> Room {
        let at = Vec3::new(9.0, 0.6, -10.0);
        Room {
            hall: Some(Hall {
                blocks: vec![(Vec3::new(5.0, 0.5, -5.5), [14.0, 7.0, 2.0]), (Vec3::new(-4.5, 6.0, -2.5), [15.0, 11.0, 6.0]), (Vec3::new(1.0, 5.0, 5.0), [14.0, 7.0, 2.0])],
                fires: vec![(Hearth { at, power: 1.25, ..Default::default() }, 1.0)],
                glims: vec![], haze: Haze::default(), lamps: vec![], eye: 1.30,
            }),
            floor: true, wall: Some(2.9), ..Room::plain()
        }
    }
    /// By the light of a furnace somewhere to the left, and a lamp high on the right.
    pub fn mill() -> Room {
        Room { dim: [0.060, 0.046, 0.042], lights: vec![(Vec3::new(5.0, 3.0, -5.0), [1.0, 0.50, 0.17], 13.0), (Vec3::new(-4.5, 5.5, -2.5), [0.95, 0.72, 0.42], 9.0), (Vec3::new(0.0, 4.0, 4.0), [0.55, 0.22, 0.08], 8.0)], haze: ([0.016, 0.0078, 0.0036], 0.045), floor: true, wall: None, hall: None }
    }
    /// Plain light, for looking at how a thing is made.
    pub fn plain() -> Room {
        Room { dim: [0.46, 0.46, 0.48], lights: vec![(Vec3::new(5.0, 8.0, -7.0), [0.95, 0.93, 0.88], 26.0)], haze: ([0.0; 3], 0.0), floor: true, wall: None, hall: None }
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
    /// how high it is for its width
    pub flat: f32,
    /// 0 it is seen by the light that falls on it .. 1 by its own
    pub shine: f32,
    pub sort: Sort,
    /// which one it is, and how far it is turned
    pub seed: f32,
    pub turn: f32,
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
        let look = (wp - eye.at).normalize_or(Vec3::NEG_Z);
        let h = hot(t.heat);
        if let Some(q) = &room.hall {
            let (l, g) = (q.light(wp, n, &room.lights), hall::glint(wp, n, look, t.polish, if t.rig == usize::MAX { 0.5 } else { let r = all[t.rig].0; crate::dice::at((uv.x * r.w as f32) as i32, (uv.y * r.h as f32) as i32, 3) }, &q.fires));
            let c = [0, 1, 2].map(|i| rgb[i] * (l[i] * (1.0 - glow) + glow * (0.3 + 2.2 * t.lit)) + g[i] * (0.06 + 0.5 * rgb[i]) * (1.0 - glow) + h[i] * (0.55 + 0.45 * rgb[i]));
            return Some(hall::through(c, eye.at, look, (wp - eye.at).length(), &q.fires, &q.haze));
        }
        let q = n * n;
        let face = q.x * 0.74 + q.z * 0.87 + q.y * if n.y > 0.0 { 1.0 } else { 0.5 };
        let mut l = room.dim.map(|d| d * face);
        for (at, c, reach) in &room.lights {
            let d = *at - wp;
            let far = d.length();
            let fall = (1.0 - far / reach).max(0.0).powi(2) / (1.0 + far * 0.10);
            let side = n.dot(d / far.max(1e-3));
            let much = fall * (side.max(0.0) * 0.86 + 0.14) * 1.9;
            let shine = (look - n * 2.0 * look.dot(n)).dot(d / far.max(1e-3)).max(0.0).powf(18.0 + 40.0 * t.polish) * t.polish * t.polish * fall * 2.4;
            for i in 0..3 { l[i] += c[i] * (much + shine * 1.2); }
        }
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
                match &room.hall {
                    // (where nothing stands there is still the air)
                    Some(q) => for (i, c) in px.iter_mut().enumerate() {
                        let (x, y) = (i as i32 % w, y0 + i as i32 / w);
                        let d = view.transpose() * Vec3::new((x as f32 + 0.5 - w as f32 * 0.5) / k, -(y as f32 + 0.5 - h as f32 * 0.5) / k, -1.0);
                        *c = hall::through([0.0; 3], eye.at, d.normalize(), 28.0, &q.fires, &q.haze);
                    },
                    None => px.fill(room.haze.0),
                }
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
    motes.sort_by(|a, b| (b.sort == Sort::Flat).cmp(&(a.sort == Sort::Flat)).then((b.p - eye.at).length_squared().total_cmp(&(a.p - eye.at).length_squared())));
    for m in motes {
        // (what does not shine is lit like everything else: a cloud from all round it)
        let mut c = m.c;
        if m.shine < 1.0 {
            let l = match &room.hall {
                Some(q) => { let (a, b) = (q.light(m.p, Vec3::Y, &room.lights), q.light(m.p, -(m.p - eye.at).normalize_or(Vec3::Z), &room.lights)); [0, 1, 2].map(|i| (a[i] + b[i]) * 0.62 + 0.012) }
                None => room.lights.iter().fold(room.dim, |l, (at, c, reach)| { let far = at.distance(m.p); let k = (1.0 - far / reach).max(0.0).powi(2) / (1.0 + far * 0.10) * 1.1; [0, 1, 2].map(|i| l[i] + c[i] * k) }),
            };
            let wet = if m.sort == Sort::Drop && (m.seed * 13.0).fract() > 0.7 { 0.14 } else { 0.0 };
            c = [0, 1, 2].map(|i| (m.c[i] + wet) * (l[i] * (1.0 - m.shine) + m.shine));
        }
        if let Some(q) = &room.hall {
            let d = m.p - eye.at;
            let far = d.length();
            c = hall::through(c, eye.at, d / far.max(1e-3), far, &[], &Haze { hue: [0.0; 3], ..q.haze });
        }
        if m.sort == Sort::Flat {
            // squares on the floor, as many as there have run together by now
            let n = (m.r * 32.0).ceil() as i32;
            for i in -n..n {
                for j in -n..n {
                    let q = Vec2::new(i as f32 + 0.5, j as f32 + 0.5) / 32.0;
                    let rough = crate::dice::soft(q.x * 7.0 + m.seed * 90.0, q.y * 7.0, 5) * 0.55 + crate::dice::soft(q.x * 19.0, q.y * 19.0 + m.seed * 70.0, 6) * 0.25;
                    if q.length() > m.r * (0.55 + rough * 0.75) { continue; }
                    let p = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| view * (m.p + Vec3::new(q.x + a / 32.0, 0.012, q.y + b / 32.0) - eye.at));
                    if p.iter().any(|p| -p.z < near) { continue; }
                    let c = match &room.hall { Some(h) => { let at = m.p + Vec3::new(q.x, 0.01, q.y); let g = mirrors(at, (at - eye.at).normalize_or(Vec3::NEG_Y), h); [0, 1, 2].map(|i| c[i] + g[i]) } None => c };
                    let put = |v: Vec3| Vec2::new(w as f32 * 0.5 + v.x / -v.z * k, h as f32 * 0.5 - v.y / -v.z * k);
                    let p2 = p.map(put);
                    let (lo, hi) = (p2.iter().copied().reduce(Vec2::min).unwrap(), p2.iter().copied().reduce(Vec2::max).unwrap());
                    let z = -p[0].z;
                    for y in (lo.y.floor() as i32).max(0)..=(hi.y as i32).min(h - 1) {
                        for x in (lo.x.floor() as i32).max(0)..=(hi.x as i32).min(w - 1) {
                            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                            let side = |a: Vec2, b: Vec2| (b - a).perp_dot(at - a);
                            let e = [0, 1, 2, 3].map(|i| side(p2[i], p2[(i + 1) % 4]));
                            if !(e.iter().all(|v| *v >= -0.01) || e.iter().all(|v| *v <= 0.01)) { continue; }
                            let i = (y * w + x) as usize;
                            if depth[i] < z - 0.05 { continue; }
                            for j in 0..3 { img[i][j] = img[i][j] * (1.0 - m.a) + c[j] * m.a; }
                        }
                    }
                }
            }
            continue;
        }
        let (a, b) = (view * (m.p - eye.at), view * (m.q - eye.at));
        if -a.z < near || -b.z < near { continue; }
        let put = |v: Vec3| Vec2::new(w as f32 * 0.5 + v.x / -v.z * k, h as f32 * 0.5 - v.y / -v.z * k);
        let (pa, pb) = (put(a), put(b));
        let r = (m.r / -a.z * k).max(0.6);
        let soft = matches!(m.sort, Sort::Puff | Sort::Flame);
        let wide = if soft { r * 1.42 } else { r };
        let (lo, hi) = (pa.min(pb) - wide, pa.max(pb) + wide);
        let (cs, sn) = (m.turn.cos(), m.turn.sin());
        let squares = (m.r * 2.0 * 34.0).floor().clamp(3.0, 9.0);
        let gone = 1.0 - (m.a / 0.6).min(1.0);
        for y in (lo.y as i32).max(0)..=(hi.y as i32).min(h - 1) {
            for x in (lo.x as i32).max(0)..=(hi.x as i32).min(w - 1) {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let i = (y * w + x) as usize;
                if depth[i] < -a.z { continue; }
                let (mut al, mut c) = (m.a, c);
                if soft {
                    // a cloud is a square that tumbles, with squares missing at its corners (`puff.gdshader`)
                    let o = (at - pa) / r;
                    let q = Vec2::new(o.x * cs + o.y * sn, o.y * cs - o.x * sn);
                    if q.x.abs() >= 1.0 || q.y.abs() >= 1.0 { continue; }
                    let cell = ((q * 0.5 + 0.5) * squares).floor();
                    let grain = crate::dice::at(cell.x as i32, cell.y as i32, (m.seed * 1e6) as u64);
                    let e = (cell + 0.5 - squares * 0.5).abs() / (squares * 0.5);
                    if e.dot(e) * 0.62 + grain * 0.42 > 1.06 - 0.45 * gone * (m.sort == Sort::Puff) as u8 as f32 { continue; }
                    if m.sort == Sort::Puff { c = c.map(|v| v * (0.88 + 0.24 * grain)); }
                } else {
                    let d = pb - pa;
                    let u = if d.length_squared() > 1e-6 { ((at - pa).dot(d) / d.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                    let off = (at - pa - d * u).length() / r;
                    if off >= 1.0 { continue; }
                    // (what runs is hotter in the middle than at its rim)
                    if m.sort == Sort::Thread && (at - pa).perp_dot(d.normalize_or_zero()).abs() / r > 0.62 { c = [c[0] * 0.80, c[1] * 0.52, c[2] * 0.30]; }
                    // (thinner than a dot: then as much weaker)
                    al *= (m.r / -a.z * k / 0.6).min(1.0).max(0.25);
                }
                for j in 0..3 { img[i][j] = img[i][j] * (1.0 - al) + c[j] * al; }
            }
        }
    }
    if let Some(q) = &room.hall {
        // lamps in the soot: a halo, and the cone they throw
        let lamps: Vec<Cone> = q.lamps.iter().copied().chain(room.lights.iter().filter(|l| l.1.iter().any(|v| *v > 0.02)).map(|l| Cone::small(l.0, l.1, l.2))).collect();
        if !lamps.is_empty() {
            for (i, c) in img.iter_mut().enumerate() {
                let (x, y) = (i as i32 % w, i as i32 / w);
                let d = view.transpose() * Vec3::new((x as f32 + 0.5 - w as f32 * 0.5) / k, -(y as f32 + 0.5 - h as f32 * 0.5) / k, -1.0);
                let long = d.length();
                for l in &lamps { let g = l.seen(eye.at, d / long, depth[i].min(1e4) * long, q.haze.thick); for j in 0..3 { c[j] += g[j]; } }
            }
        }
        for c in &mut img { for v in c { *v *= q.eye; } }
        halo(&mut img, w as usize, h as usize);
    }
    if room.hall.is_some() {
        // the game bends nothing on the way to the screen, and then does what a printer would do (`sky.rs`, `Grade`: that of the works)
        let srgb = |v: f32| { let v = v.clamp(0.0, 1.0); if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } };
        let print = |c: &[f32; 3]| {
            let c = c.map(srgb);
            let l = c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11;
            let s = 1.0 + 0.10 * (1.0 - (c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])));
            let t = { let t = (l / 0.85).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
            let (shade, light) = ([1.02, 0.97, 0.90], [1.02, 1.0, 0.95]);
            [0, 1, 2].map(|i| { let v = ((l + (c[i] - l) * s) * (shade[i] + (light[i] - shade[i]) * t)).clamp(0.0, 1.0); let v = v + (v * v * (3.0 - 2.0 * v) - v) * 0.14; ((0.010 * shade[i] + v * 0.990) * 255.0) as u8 })
        };
        return Picture { w, h, px: img.iter().map(|c| { let q = print(c); [q[0], q[1], q[2], 255] }).collect() };
    }
    Picture { w, h, px: img.iter().map(|c| [out(c[0]), out(c[1]), out(c[2]), 255]).collect() }
}
/// What something wet that lies on the floor has of the hall in it: the glow over there, the more the flatter one looks.
fn mirrors(at: Vec3, look: Vec3, q: &Hall) -> [f32; 3] {
    let up = Vec3::new(look.x, -look.y, look.z);
    let f = 0.05 + 0.80 * (1.0 + look.y).clamp(0.0, 1.0).powi(4);
    hall::through([0.0; 3], at, up, 24.0, &q.fires, &q.haze).map(|v| v * f)
}
/// What is brighter than a screen can show spills over: the halo of the game (`sky.rs`: above 1.15).
fn halo(img: &mut [[f32; 3]], w: usize, h: usize) {
    const Q: usize = 4;
    let (a, b) = (w.div_ceil(Q), h.div_ceil(Q));
    let mut low = vec![[0.0f32; 3]; a * b];
    for y in 0..h { for x in 0..w { let c = img[y * w + x]; let m = c[0].max(c[1]).max(c[2]); if m > 1.15 { let k = (m - 1.15).min(3.0) / m / (Q * Q) as f32; for j in 0..3 { low[y / Q * a + x / Q][j] += c[j] * k; } } } }
    let mut sum = vec![[0.0f32; 3]; a * b];
    for (r, k) in [(1usize, 0.34f32), (3, 0.28), (8, 0.20)] {
        let mut v = low.clone();
        for _ in 0..2 {
            for (nx, ny) in [(1usize, 0usize), (0, 1)] {
                let was = v.clone();
                for y in 0..b { for x in 0..a {
                    let mut s = [0.0f32; 3];
                    for i in 0..=2 * r { let (u, t) = ((x + nx * i) as i32 - (nx * r) as i32, (y + ny * i) as i32 - (ny * r) as i32); if u >= 0 && t >= 0 && (u as usize) < a && (t as usize) < b { let q = was[t as usize * a + u as usize]; for j in 0..3 { s[j] += q[j]; } } }
                    v[y * a + x] = s.map(|q| q / (2 * r + 1) as f32);
                } }
            }
        }
        for (s, q) in sum.iter_mut().zip(&v) { for j in 0..3 { s[j] += q[j] * k; } }
    }
    for y in 0..h { for x in 0..w {
        // (between the four that are nearest)
        let (u, v) = (((x as f32 + 0.5) / Q as f32 - 0.5).max(0.0), ((y as f32 + 0.5) / Q as f32 - 0.5).max(0.0));
        let (i, j) = (u as usize, v as usize);
        let (f, g) = (u - i as f32, v - j as f32);
        let at = |x: usize, y: usize| sum[y.min(b - 1) * a + x.min(a - 1)];
        let (p, q, r, s) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        for c in 0..3 { img[y * w + x][c] += (p[c] * (1.0 - f) + q[c] * f) * (1.0 - g) + (r[c] * (1.0 - f) + s[c] * f) * g; }
    } }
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

