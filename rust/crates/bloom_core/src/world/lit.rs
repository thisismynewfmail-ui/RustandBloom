//! What light falls on something that moves, what the weather leaves on it, and how bright the world is
//! to whoever looks at it.
//!
//! Blocks carry their light in their corners (`light.rs`, `mesh.rs`). Whoever walks past them is lit by the
//! same numbers, read here between the cells round them, so that nothing jumps as they go. Which way that
//! light grows says where the lamps are, and a walk through the blocks toward the sun says whether there is
//! a house in its way.

use super::block::*;
use super::chunk::Reader;
use super::tex;
use glam::Vec3;

/// What the air does to whoever is out in it, at the viewer.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    /// toward the sun or the moon, and how strong it is
    pub sun: Vec3,
    pub power: f32,
    /// what the open sky gives, as one number
    pub sky: f32,
    /// falling as water, and as snow
    pub rain: f32,
    pub snow: f32,
    /// sand or ash on the wind
    pub dust: f32,
    pub temp: f32,
    /// fog, sand, the grey of rain: how much of it to the metre, and how bright it is
    pub mist: [f32; 2],
}
impl Default for Air {
    fn default() -> Air {
        Air { sun: Vec3::Y, power: 1.0, sky: 0.35, rain: 0.0, snow: 0.0, dust: 0.0, temp: 15.0, mist: [0.0002, 0.5] }
    }
}

/// How somebody, or something, is lit and what lies on them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lit {
    /// lamps red, green, blue, and the sky, each 0..1 for the levels 0..15
    pub cell: [f32; 4],
    /// toward the lamps; the longer the surer
    pub from: Vec3,
    /// is the sun on them, 0..1
    pub sun: f32,
    pub wet: f32,
    pub snow: f32,
    pub dust: f32,
    known: bool,
}

fn four(l: u16) -> [f32; 4] {
    [8, 4, 0, 12].map(|s| (l >> s & 15) as f32 / 15.0)
}

/// The light at a point, between the middles of the cells round it. What is on the other side of a
/// wall does not count.
pub fn light(r: &mut Reader, p: Vec3) -> [f32; 4] {
    let q = p - Vec3::splat(0.5);
    let (o, f) = (q.floor(), q - q.floor());
    let c = p.floor().as_ivec3();
    let own = four(r.light(c.x, c.y, c.z));
    let (mut sum, mut n) = ([0.0f32; 4], [0.0f32; 4]);
    for i in 0..8 {
        let d = Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32);
        let w = (1.0 - (d.x - f.x).abs()) * (1.0 - (d.y - f.y).abs()) * (1.0 - (d.z - f.z).abs());
        if w < 1e-3 {
            continue;
        }
        let g = (o + d).as_ivec3();
        if full_opaque(r.get(g.x, g.y, g.z)) {
            continue;
        }
        let l = four(r.light(g.x, g.y, g.z));
        for k in 0..4 {
            if (l[k] - own[k]).abs() < 0.22 {
                sum[k] += l[k] * w;
                n[k] += w;
            }
        }
    }
    std::array::from_fn(|k| if n[k] > 0.02 { sum[k] / n[k] } else { own[k] })
}

/// How much of the sun gets from `d` to `p`: nothing through a wall, a little through leaves.
pub fn sunlit(r: &mut Reader, p: Vec3, d: Vec3, far: f32) -> f32 {
    if d.y < 0.02 {
        return 0.0;
    }
    let mut left = 1.0f32;
    walk(p, d, far, |c| {
        let s = r.get(c.x, c.y, c.z);
        if s != AIR {
            if full_opaque(s) {
                left = 0.0;
            } else {
                match fast()[id(s) as usize].kind {
                    Kind::Leaves => left *= 0.55,
                    Kind::Mat if closes(s) != 0 => left = 0.0,
                    _ => {}
                }
            }
        }
        left > 0.08
    });
    if left > 0.08 { left } else { 0.0 }
}

/// Every cell a line goes through, the first one not counted, until `f` has had enough.
fn walk(p: Vec3, d: Vec3, far: f32, mut f: impl FnMut(glam::IVec3) -> bool) {
    let mut c = p.floor().as_ivec3();
    let step = d.signum().as_ivec3();
    let inv = Vec3::new(1.0 / d.x.abs().max(1e-6), 1.0 / d.y.abs().max(1e-6), 1.0 / d.z.abs().max(1e-6));
    let fr = p - p.floor();
    let first = |v: f32, s: i32| if s > 0 { 1.0 - v } else { v };
    let mut t = Vec3::new(first(fr.x, step.x), first(fr.y, step.y), first(fr.z, step.z)) * inv;
    loop {
        let m = t.min_element();
        if m > far {
            return;
        }
        if t.x <= t.y && t.x <= t.z {
            c.x += step.x;
            t.x += inv.x;
        } else if t.y <= t.z {
            c.y += step.y;
            t.y += inv.y;
        } else {
            c.z += step.z;
            t.z += inv.z;
        }
        if !f(c) {
            return;
        }
    }
}

impl Lit {
    /// Bring it up to date for something whose middle is at `p`, `dt` seconds after the last time. The
    /// first time everything is as if it had stood there for a good while.
    pub fn feel(&mut self, r: &mut Reader, p: Vec3, dt: f32, air: &Air) {
        let now = light(r, p);
        // where it grows: four metres apart, as far as there is room
        let lum = |v: [f32; 4]| (v[0] + v[1] + v[2]) / 3.0;
        let mut to = Vec3::ZERO;
        for (k, a) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            let mut at = |s: f32| {
                let (g, h) = ((p + a * s).floor().as_ivec3(), (p + a * s * 2.0).floor().as_ivec3());
                if full_opaque(r.get(g.x, g.y, g.z)) {
                    return lum(now) - 0.02;
                }
                let g = if full_opaque(r.get(h.x, h.y, h.z)) { g } else { h };
                lum(four(r.light(g.x, g.y, g.z)))
            };
            to[k] = at(1.0) - at(-1.0);
        }
        // (a lamp is seldom at one's feet, and light from below is for witches)
        to.y = to.y.max(-0.05) + 0.10 * lum(now);
        let from = to.normalize_or_zero() * (to.length() * 5.0).min(1.0) * (lum(now) * 6.0).min(1.0);
        let open = now[3] > 0.96;
        let sun = if air.power > 0.02 && now[3] > 0.2 { sunlit(r, p, air.sun, 40.0) } else { 0.0 };
        if !self.known {
            *self = Lit {
                cell: now, from, sun, known: true,
                wet: if open { (air.rain * 2.0).min(0.9) } else { 0.0 },
                snow: if open { (air.snow * 1.2).min(0.55) } else { 0.0 },
                dust: if open { air.dust * 0.6 } else { 0.0 },
            };
            return;
        }
        let ease = 1.0 - (-dt * 7.0).exp();
        for k in 0..4 {
            self.cell[k] += (now[k] - self.cell[k]) * ease;
        }
        self.from += (from - self.from) * ease;
        self.sun += (sun - self.sun) * (1.0 - (-dt * 9.0).exp());
        // ---- what comes down stays for a while, and goes indoors with them
        let thaw = if open && air.temp < 0.5 { 0.0 } else { 0.05 + (air.temp * 0.004).clamp(0.0, 0.10) };
        if open && air.snow > 0.02 {
            self.snow += (0.30 + 0.45 * air.snow - self.snow).max(0.0) * (dt * air.snow * 0.10).min(1.0);
        }
        let melted = (self.snow * thaw * dt * 2.0).min(self.snow);
        self.snow -= melted;
        self.wet = (self.wet + melted * 0.6).min(1.0);
        if open && air.rain > 0.02 {
            self.wet += (1.0 - self.wet) * (dt * (0.04 + 0.35 * air.rain)).min(1.0);
            self.dust *= 1.0 - (dt * 0.3 * air.rain).min(1.0);
        } else {
            self.wet = (self.wet - dt * (0.010 + 0.014 * self.sun)).max(0.0);
        }
        if open && air.dust > 0.08 {
            self.dust += (air.dust * 0.9 - self.dust).max(0.0) * (dt * 0.12).min(1.0);
        } else {
            self.dust = (self.dust - dt * 0.004).max(0.0);
        }
    }
}

/// How bright it is that way, on the whole: what an eye opens or shuts for. `n` counts up from call to
/// call, and each looks into other corners of the picture. Luminance, 1 being white paper in the sun.
pub fn glance(r: &mut Reader, eye: Vec3, look: Vec3, air: &Air, n: u32, lamp: f32) -> f32 {
    // spread over the picture, thicker in the middle
    let k = (n % 34) as f32 + 0.5;
    let (a, q) = (k * 2.399_963, (k / 34.0).sqrt() * 0.72);
    let side = look.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(look).normalize_or(Vec3::Y);
    let d = (look + side * a.cos() * q + up * a.sin() * q * 0.7).normalize();
    let mut hit = None;
    let through = |v: f32, far: f32| { let k = (-air.mist[0] * far).exp(); v * k + air.mist[1] * (1.0 - k) };
    let mut from = eye.floor().as_ivec3();
    walk(eye, d, 72.0, |c| {
        let s = r.get(c.x, c.y, c.z);
        if s != AIR && (full_opaque(s) || matches!(fast()[id(s) as usize].kind, Kind::Leaves | Kind::Layer | Kind::Liquid) || closes(s) != 0) {
            hit = Some((s, c));
            return false;
        }
        from = c;
        true
    });
    // the sky is a good deal brighter than what it lights
    let Some((s, c)) = hit else { return through(air.sky * if d.y > 0.0 { 1.5 } else { 1.1 }, 400.0) };
    let far = (c.as_vec3() + Vec3::splat(0.5) - eye).length();
    let q = &fast()[id(s) as usize];
    let way = from - c;
    let m = tex::mean(q.layers[if way.y > 0 { 0 } else { 1 }]);
    let lin = |v: u8| (v as f32 / 255.0).powf(2.2);
    let mut paint = lin(m.0) * 0.21 + lin(m.1) * 0.72 + lin(m.2) * 0.07;
    if q.flags & (f::GRASS | f::FOLIAGE) != 0 {
        paint *= 0.36;
    }
    if q.flags & f::GLOW != 0 {
        return through(paint * 1.4 + 0.2, far);
    }
    let l = four(r.light(from.x, from.y, from.z));
    let n = Vec3::new(way.x as f32, way.y as f32, way.z as f32).normalize_or(Vec3::Y);
    let facing = n.dot(air.sun).max(0.0);
    let sun = if facing > 0.02 && l[3] > 0.5 && air.power > 0.02 { facing * air.power * sunlit(r, from.as_vec3() + Vec3::splat(0.5), air.sun, 30.0) } else { 0.0 };
    let glow = (l[0] * 0.21 + l[1] * 0.72 + l[2] * 0.07).powf(1.8) * lamp;
    through(paint * (air.sky * (0.45 * l[3] + 0.55 * l[3] * l[3]) + sun + glow + 0.015), far)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::chunk::{Column, Store, CS};

    /// A field with one long house on it: a door at the south end, a lamp at the north.
    fn field() -> Store {
        let s = Store::default();
        for cz in -1..=1 {
            for cx in -1..=1 {
                let mut c = Column::empty(cx, cz);
                for z in 0..CS {
                    for x in 0..CS {
                        for y in 0..60 {
                            c.set(x, y, z, STONE);
                        }
                    }
                }
                if (cx, cz) == (0, 0) {
                    for z in 4..24 {
                        for x in 4..14 {
                            c.set(x, 65, z, STONE);
                            for y in 60..65 {
                                if (x == 4 || x == 13 || z == 4 || z == 23) && !(z == 23 && x == 9 && y < 63) {
                                    c.set(x, y, z, STONE);
                                }
                            }
                        }
                    }
                    c.set(9, 62, 5, LAMP_WARM);
                }
                c.rebuild_top();
                s.insert(c);
            }
        }
        let mut sc = Default::default();
        let near: [_; 9] = std::array::from_fn(|i| s.col(i as i32 % 3 - 1, i as i32 / 3 - 1).unwrap());
        let l = crate::world::light::solve(&near, &mut sc);
        near[4].write().light = l;
        s
    }

    #[test]
    fn light_is_even_and_knows_where_the_lamp_is() {
        let s = field();
        let mut r = Reader::new(&s);
        let air = Air { sun: Vec3::new(0.5, 0.8, 0.0).normalize(), ..Default::default() };
        // walking up the room it only ever gets lighter, a little at a time
        let mut last = light(&mut r, Vec3::new(9.5, 61.0, 20.5))[0];
        for i in 1..120 {
            let v = light(&mut r, Vec3::new(9.5, 61.0, 20.5 - i as f32 * 0.1))[0];
            assert!(v >= last - 1e-4 && v - last < 0.02, "{last} then {v} at {i}");
            last = v;
        }
        let mut l = Lit::default();
        l.feel(&mut r, Vec3::new(9.5, 61.0, 14.5), 0.1, &air);
        assert!(l.from.z < -0.3, "the lamp is to the north: {:?}", l.from);
        assert_eq!(l.sun, 0.0, "there is a roof");
        // out on the grass, and in the shadow of the house
        l = Lit::default();
        l.feel(&mut r, Vec3::new(20.5, 61.0, 10.5), 0.1, &air);
        assert!(l.sun == 1.0 && l.cell[3] == 1.0);
        l.feel(&mut r, Vec3::new(2.5, 61.0, 10.5), 9.0, &air);
        assert!(l.sun < 0.01, "west of it, with the sun in the east");
    }

    #[test]
    fn rain_wets_and_snow_whitens_only_those_who_are_out_in_it() {
        let s = field();
        let mut r = Reader::new(&s);
        let (out, home) = (Vec3::new(20.5, 61.0, 10.5), Vec3::new(9.5, 61.0, 14.5));
        let wet = Air { rain: 0.8, ..Default::default() };
        let cold = Air { snow: 0.8, temp: -5.0, ..Default::default() };
        let (mut a, mut b) = (Lit::default(), Lit::default());
        a.feel(&mut r, home, 0.1, &wet);
        b.feel(&mut r, home, 0.1, &cold);
        assert!(a.wet == 0.0 && b.snow == 0.0);
        for _ in 0..400 {
            a.feel(&mut r, out, 0.1, &wet);
            b.feel(&mut r, out, 0.1, &cold);
        }
        assert!(a.wet > 0.8 && b.snow > 0.3 && b.wet < 0.05, "{a:?} {b:?}");
        let was = b.snow;
        for _ in 0..300 {
            a.feel(&mut r, home, 0.1, &wet);
            b.feel(&mut r, home, 0.1, &cold);
        }
        assert!(a.wet < 0.75 && b.snow < was * 0.3 && b.wet > 0.05, "by the fire one dries, and drips");
    }

    #[test]
    fn the_eye_tells_a_cellar_from_a_field() {
        let s = field();
        let mut r = Reader::new(&s);
        let air = Air::default();
        let mut mean = |p: Vec3, d: Vec3| (0..34).map(|n| glance(&mut r, p, d, &air, n, 0.9).max(1e-3).ln()).sum::<f32>() / 34.0;
        let (field, room) = (mean(Vec3::new(20.5, 61.6, 10.5), Vec3::X), mean(Vec3::new(9.5, 61.6, 18.5), Vec3::Z));
        // (a room with a fire in it is not half as bright)
        assert!(field > room + std::f32::consts::LN_2, "{field} {room}");
    }
}
