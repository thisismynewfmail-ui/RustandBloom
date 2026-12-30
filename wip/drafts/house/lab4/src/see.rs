//! A quick look at what has been drawn: rays through the blocks, with their textures, and light from lamps with shadows.
use crate::civ::canvas::{Canvas, KEEP};
use crate::world::block::*;
use crate::world::tex;
use glam::{Affine3A, Vec3};
use std::collections::HashMap;

pub struct Lamp { pub at: Vec3, pub glow: Vec3, pub reach: f32 }
/// A box that is no block: a machine, somebody in a frame.
pub struct Thing { pub at: Affine3A, pub lo: Vec3, pub hi: Vec3, pub col: Vec3, pub glow: f32 }
pub struct Scene<'a> { pub c: &'a Canvas, pub lamps: Vec<Lamp>, pub things: Vec<Thing>, pub sky: Vec3, pub sun: Option<(Vec3, Vec3)>, pub amb: Vec3, pub fog: Vec3, pub thick: f32, cache: HashMap<State, (bool, Vec<[f32; 6]>)>, grid: HashMap<(i32, i32, i32), Vec<u32>>, near: HashMap<(i32, i32, i32), Vec<u32>> }
const G: f32 = 4.0;
impl<'a> Scene<'a> {
    pub fn new(c: &'a Canvas, lamps: Vec<Lamp>, things: Vec<Thing>) -> Scene<'a> {
        let mut cache = HashMap::new();
        for s in &c.b { if *s != KEEP && id(*s) != 0 { cache.entry(*s).or_insert_with(|| { let mut v = vec![]; boxes(*s, 0, &mut v); (full_opaque(*s), v) }); } }
        let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
        for (i, t) in things.iter().enumerate() {
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for k in 0..8 { let p = t.at.transform_point3(Vec3::new(if k & 1 == 0 { t.lo.x } else { t.hi.x }, if k & 2 == 0 { t.lo.y } else { t.hi.y }, if k & 4 == 0 { t.lo.z } else { t.hi.z })); lo = lo.min(p); hi = hi.max(p); }
            let (a, b) = ((lo / G).floor(), (hi / G).floor());
            for x in a.x as i32..=b.x as i32 { for y in a.y as i32..=b.y as i32 { for z in a.z as i32..=b.z as i32 { grid.entry((x, y, z)).or_default().push(i as u32); } } }
        }
        let mut near: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
        for (i, l) in lamps.iter().enumerate() {
            let (a, b) = (((l.at - l.reach) / 8.0).floor(), ((l.at + l.reach) / 8.0).floor());
            for x in a.x as i32..=b.x as i32 { for y in a.y as i32..=b.y as i32 { for z in a.z as i32..=b.z as i32 { near.entry((x, y, z)).or_default().push(i as u32); } } }
        }
        Scene { c, lamps, things, sky: Vec3::new(0.05, 0.05, 0.07), sun: None, amb: Vec3::splat(0.012), fog: Vec3::new(0.05, 0.035, 0.03), thick: 0.004, cache, grid, near }
    }
    fn state(&self, x: i32, y: i32, z: i32) -> State {
        if !self.c.inside(x, y, z) { return if y < 0 { 1 } else { 0 }; }
        let s = self.c.get(x, y, z);
        if s == KEEP { if y < 0 { 1 } else { 0 } } else { s }
    }
    /// What a ray meets first: how far, which way that side looks, and what is seen there; none, if nothing for so many metres.
    fn hit(&self, o: Vec3, d: Vec3, far: f32, shade: bool) -> Option<(f32, Vec3, Vec3, f32)> {
        let inv = Vec3::ONE / Vec3::new(if d.x.abs() < 1e-6 { 1e-6 } else { d.x }, if d.y.abs() < 1e-6 { 1e-6 } else { d.y }, if d.z.abs() < 1e-6 { 1e-6 } else { d.z });
        let mut best = far;
        let mut got: Option<(f32, Vec3, Vec3, f32)> = None;
        // ---- things first
        if !self.things.is_empty() {
            let (mut c, step) = ((o / G).floor(), d.signum());
            let mut t = [0, 1, 2].map(|i| ((c[i] + (step[i] > 0.0) as i32 as f32) * G - o[i]) * inv[i]);
            let dt = [0, 1, 2].map(|i| (G * inv[i]).abs());
            let mut at = 0.0;
            while at < best {
                if let Some(v) = self.grid.get(&(c.x as i32, c.y as i32, c.z as i32)) { for i in v {
                    let q = &self.things[*i as usize];
                    let m = q.at.inverse();
                    let (a, b) = (m.transform_point3(o), m.transform_vector3(d));
                    let ib = Vec3::ONE / Vec3::new(if b.x.abs() < 1e-6 { 1e-6 } else { b.x }, if b.y.abs() < 1e-6 { 1e-6 } else { b.y }, if b.z.abs() < 1e-6 { 1e-6 } else { b.z });
                    let (u, w) = ((q.lo - a) * ib, (q.hi - a) * ib);
                    let (n, f) = (u.min(w), u.max(w));
                    let (n0, f0) = (n.max_element(), f.min_element());
                    if n0 > 1e-3 && n0 <= f0 && n0 < best {
                        if shade { return Some((n0, Vec3::ZERO, Vec3::ZERO, 0.0)); }
                        best = n0;
                        let nn = if n.x == n0 { Vec3::X * -b.x.signum() } else if n.y == n0 { Vec3::Y * -b.y.signum() } else { Vec3::Z * -b.z.signum() };
                        got = Some((n0, q.at.transform_vector3(nn), q.col, q.glow));
                    }
                } }
                let i = if t[0] < t[1] && t[0] < t[2] { 0 } else if t[1] < t[2] { 1 } else { 2 };
                at = t[i]; t[i] += dt[i]; c[i] += step[i];
            }
        }
        let (mut c, step) = ([0, 1, 2].map(|i| o[i].floor() as i32), [0, 1, 2].map(|i| if d[i] > 0.0 { 1 } else { -1 }));
        let mut t = [0, 1, 2].map(|i| ((c[i] + (step[i] > 0) as i32) as f32 - o[i]) * inv[i]);
        let dt = [0, 1, 2].map(|i| inv[i].abs());
        let mut at = 0.0;
        let mut side = 3;
        loop {
            if at >= best { return got; }
            let s = self.state(c[0], c[1], c[2]);
            if id(s) != 0 {
                let rock = !self.c.inside(c[0], c[1], c[2]);
                if rock || self.cache.get(&s).is_none_or(|q| q.0) {
                    if side < 3 {
                        let mut n = Vec3::ZERO; n[side] = -step[side] as f32;
                        if shade { return Some((at, n, Vec3::ZERO, 0.0)); }
                        let (col, glow, _) = self.look(s, o + d * at, n, rock);
                        return Some((at, n, col, glow));
                    }
                } else if let Some((_, v)) = self.cache.get(&s) {
                    let base = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
                    let mut near: Option<(f32, Vec3)> = None;
                    for b in v {
                        let (u, w) = ((base + Vec3::new(b[0], b[1], b[2]) - o) * inv, (base + Vec3::new(b[3], b[4], b[5]) - o) * inv);
                        let (n, f) = (u.min(w), u.max(w));
                        let (n0, f0) = (n.max_element(), f.min_element());
                        if n0 <= 1e-3 || n0 > f0 || n0 >= best || near.is_some_and(|q| q.0 <= n0) { continue; }
                        let nn = if n.x == n0 { Vec3::X * -d.x.signum() } else if n.y == n0 { Vec3::Y * -d.y.signum() } else { Vec3::Z * -d.z.signum() };
                        let (_, _, a) = self.look(s, o + d * n0, nn, false);
                        if a { near = Some((n0, nn)); }
                    }
                    if let Some((n0, nn)) = near {
                        if shade { return Some((n0, nn, Vec3::ZERO, 0.0)); }
                        let (col, glow, _) = self.look(s, o + d * n0, nn, false);
                        return Some((n0, nn, col, glow));
                    }
                }
            }
            let i = if t[0] < t[1] && t[0] < t[2] { 0 } else if t[1] < t[2] { 1 } else { 2 };
            at = t[i]; t[i] += dt[i]; c[i] += step[i]; side = i;
        }
    }
    /// Colour, how much it glows, and whether there is anything there at all.
    fn look(&self, s: State, p: Vec3, n: Vec3, rock: bool) -> (Vec3, f32, bool) {
        if rock { return (Vec3::splat(0.05), 0.0, true); }
        let q = &fast()[id(s) as usize];
        let l = q.layers[if n.y > 0.5 { 0 } else if n.y < -0.5 { 2 } else { 1 }];
        let (u, v) = if n.y.abs() > 0.5 { (p.x, p.z) } else if n.x.abs() > 0.5 { (p.z, -p.y) } else { (p.x, -p.y) };
        let k = tex::N as f32;
        let c = tex::all()[l as usize].get(((u - u.floor()) * k) as i32, ((v - v.floor()) * k) as i32);
        let lin = |x: u8| (x as f32 / 255.0).powf(2.2);
        let li = block(s).light;
        let glow = if li != (0, 0, 0) { 1.0 } else { 0.0 };
        (Vec3::new(lin(c[0]), lin(c[1]), lin(c[2])), glow, c[3] > 60)
    }
    fn lit(&self, p: Vec3, n: Vec3) -> Vec3 {
        let mut l = self.amb;
        if let Some((d, c)) = self.sun {
            // (what comes from the whole of the sky: as much as one sees of it straight up, and a little aslant)
            for (q, k) in [(Vec3::Y, 0.5f32), (Vec3::new(0.6, 0.6, 0.5), 0.25), (Vec3::new(-0.6, 0.6, -0.5), 0.25)] { let q = q.normalize(); if n.dot(q) > -0.2 && self.hit(p + n * 0.02, q, 90.0, true).is_none() { l += self.sky * k * (0.4 + 0.6 * n.dot(q).max(0.0)); } }
            let cos = n.dot(d); if cos > 0.0 && self.hit(p + n * 0.02, d, 160.0, true).is_none() { l += c * cos; }
        }
        let c = (p / 8.0).floor();
        if let Some(v) = self.near.get(&(c.x as i32, c.y as i32, c.z as i32)) { for i in v {
            let q = &self.lamps[*i as usize];
            let to = q.at - p;
            let r = to.length();
            if r > q.reach { continue; }
            let to = to / r;
            let cos = n.dot(to).max(0.0);
            if cos <= 0.0 { continue; }
            let fall = { let k = 1.0 - (r / q.reach).powi(2); k * k / (1.0 + 0.25 * r * r) };
            if fall < 0.0005 { continue; }
            if self.hit(p + n * 0.02, to, r - 0.75, true).is_some() { continue; }
            l += q.glow * (cos * fall);
        } }
        l
    }
    pub fn shot(&self, eye: Vec3, at: Vec3, fov: f32, w: usize, h: usize) -> Vec<u8> {
        let f = (at - eye).normalize();
        let r = f.cross(Vec3::Y).normalize();
        let u = r.cross(f);
        let k = (fov.to_radians() * 0.5).tan();
        let rows: Vec<std::sync::Mutex<Vec<u8>>> = (0..h).map(|_| Default::default()).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|sc| { for _ in 0..3 { sc.spawn(|| loop {
            let y = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if y >= h { break; }
            let mut row = Vec::with_capacity(w * 3);
            for x in 0..w {
                let (sx, sy) = ((2.0 * (x as f32 + 0.5) / w as f32 - 1.0) * k * w as f32 / h as f32, (1.0 - 2.0 * (y as f32 + 0.5) / h as f32) * k);
                let d = (f + r * sx + u * sy).normalize();
                let c = match self.hit(eye, d, 260.0, false) {
                    Some((t, n, col, glow)) => { let p = eye + d * t; let l = if glow > 0.0 { col * (1.2 + 2.0 * glow) } else { col * self.lit(p, n) }; let a = (-t * self.thick).exp(); l * a + self.fog * (1.0 - a) }
                    None => self.sky,
                };
                // (as a film would have it)
                let c = c * 1.6; let c = (c * (c * 2.51 + 0.03)) / (c * (c * 2.43 + 0.59) + 0.14);
                for v in [c.x, c.y, c.z] { row.push((v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8); }
            }
            *rows[y].lock().unwrap() = row;
        }); } });
        rows.into_iter().flat_map(|r| r.into_inner().unwrap()).collect()
    }
}
