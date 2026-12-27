//! The chart: contour lines, coasts, rivers and roads as light on black glass.
//!
//! It is worked out afresh for whatever part of the world is looked at, for every pixel of the
//! glass, and so its lines are equally fine from the whole continent down to one street. Where
//! there is nothing to show it lets through what lies behind it (`plate::circuit`).
//!
//! On top of what can be measured somebody has drawn what cannot be missed: mountains with snow on them, woods with the
//! right sort of tree, dunes, reeds. They belong to the land and not to the picture of it (`signs`).

use super::map::{mi, Biome, Map, CELL, MAP, SEA};
use crate::color::Canvas;
use crate::rng::hash01;
use glam::Vec2;

/// What part of the world, and how much of it to a pixel.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub x: f32,
    pub z: f32,
    pub step: f32,
    pub w: i32,
    pub h: i32,
}

const COAST: [f32; 3] = [64.0, 230.0, 214.0];
const WATER: [f32; 3] = [88.0, 196.0, 232.0];
const ROAD: [f32; 3] = [206.0, 228.0, 226.0];
const DOOR: [f32; 3] = [255.0, 164.0, 46.0];
const PATH: [f32; 3] = [236.0, 196.0, 104.0];

/// Lay a colour over a pixel.
fn over(p: &mut [u8; 4], c: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    let under = p[3] as f32 / 255.0;
    let all = a + under * (1.0 - a);
    if all > 0.0 {
        for i in 0..3 {
            p[i] = ((c[i] * a + p[i] as f32 * under * (1.0 - a)) / all) as u8;
        }
        p[3] = (all * 255.0) as u8;
    }
}

/// How much of each pixel some lines cover: laid on all at once, so that they do not shine twice
/// where they meet.
struct Lines {
    w: i32,
    h: i32,
    on: Vec<f32>,
}

/// A line from one point to another, so many pixels wide.
fn line(c: &mut Lines, a: Vec2, b: Vec2, wide: f32) {
    let r = wide * 0.5 + 0.6;
    // only what can be seen of it
    let (lo, hi) = (a.min(b) - Vec2::splat(r), a.max(b) + Vec2::splat(r));
    if hi.x < 0.0 || hi.y < 0.0 || lo.x > c.w as f32 || lo.y > c.h as f32 {
        return;
    }
    let d = b - a;
    let l2 = d.length_squared().max(1e-4);
    let steep = d.y.abs() > d.x.abs();
    let (from, to, end) = if steep { (lo.y, hi.y, c.h) } else { (lo.x, hi.x, c.w) };
    let (m0, m1) = if steep { (a.y, d.y) } else { (a.x, d.x) };
    let (n0, n1) = if steep { (a.x, d.x) } else { (a.y, d.y) };
    let reach = (r * 1.5).ceil() as i32 + 1;
    for i in (from.floor() as i32).max(0)..(to.ceil() as i32 + 1).min(end) {
        let t = ((i as f32 + 0.5 - m0) / if m1.abs() < 1e-4 { 1e-4 } else { m1 }).clamp(0.0, 1.0);
        let mid = (n0 + n1 * t).floor() as i32;
        for j in mid - reach..=mid + reach {
            let (x, y) = if steep { (j, i) } else { (i, j) };
            if x < 0 || y < 0 || x >= c.w || y >= c.h {
                continue;
            }
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let t = ((p - a).dot(d) / l2).clamp(0.0, 1.0);
            let k = (wide * 0.5 + 0.5 - (p - a - d * t).length()).clamp(0.0, 1.0);
            let on = &mut c.on[(y * c.w + x) as usize];
            *on = on.max(k);
        }
    }
}

/// How bright a line is that lies `d` pixels away.
fn near(d: f32, wide: f32) -> f32 {
    (wide * 0.5 + 0.5 - d.abs()).clamp(0.0, 1.0)
}

/// What is drawn on it besides the land.
#[derive(Clone, Copy, Debug)]
pub struct Layers {
    pub rivers: bool,
    pub roads: bool,
    pub paths: bool,
    /// hills, trees and dunes, as somebody would draw them
    pub signs: bool,
}
impl Default for Layers {
    fn default() -> Self {
        Layers { rivers: true, roads: true, paths: true, signs: true }
    }
}

/// A stretch of road, from node to node, in metres, before the land has bent it (`civ::land::node`).
pub type Way = ([f32; 2], [f32; 2]);

/// `roads` are laid, `paths` only worn.
pub fn draw(map: &Map, v: &View, roads: &[Way], paths: &[Way], show: Layers) -> Canvas {
    let (w, h) = (v.w.max(1), v.h.max(1));
    let row = (w + 1) as usize;
    let at = |i: i32, j: i32| (v.x + (i as f32 + 0.5) * v.step, v.z + (j as f32 + 0.5) * v.step);
    // seen from very far the hills between two pixels do not matter
    let smooth = v.step < CELL * 0.6;
    let mut tall = vec![0.0f32; row * (h + 1) as usize];
    let share = (h as usize + 1).div_ceil(4);
    std::thread::scope(|s| {
        for (k, part) in tall.chunks_mut(share * row).enumerate() {
            s.spawn(move || {
                for (n, out) in part.iter_mut().enumerate() {
                    let (x, z) = at((n % row) as i32, (k * share + n / row) as i32);
                    *out = if smooth { map.sample(&map.h, x, z) } else { map.linear(&map.h, x, z) };
                }
            });
        }
    });
    let mut c = Canvas::new(w, h);
    let every = if v.step < 2.0 { 6.0 } else if v.step < 6.0 { 12.0 } else { 24.0 };
    let share = (h as usize).div_ceil(4);
    let tall = &tall;
    std::thread::scope(|s| {
        for (k, part) in c.px.chunks_mut(share * w as usize).enumerate() {
            s.spawn(move || {
                for (n, p) in part.iter_mut().enumerate() {
                    let (i, j) = ((n as i32) % w, (k * share) as i32 + n as i32 / w);
                    let o = j as usize * row + i as usize;
                    let (a, b, d) = (tall[o], tall[o + 1], tall[o + row]);
                    let slope = (b - a).hypot(d - a).max(1e-4);
                    let (x, z) = at(i, j);
                    let shore = (a - SEA) / slope;
                    if a <= SEA {
                        // the sea: darkness, a glow along the coast, and lines for how deep it is
                        over(p, [0.0, 9.0, 15.0], 0.62);
                        over(p, COAST, 0.34 * (shore / 7.0).exp() + 0.10 * (shore / 26.0).exp());
                        let l = (SEA - a) / 14.0;
                        over(p, WATER, 0.13 * near((l - l.round()) * 14.0 / slope, 0.8) * (l > 0.5) as i32 as f32);
                    } else {
                        let up = ((a - SEA) / 150.0).clamp(0.0, 1.0);
                        let lit = ((2.0 * a - b - d) / v.step * 0.9).clamp(-1.0, 1.0);
                        // one kind of country runs into the next
                        let (u, q) = (x / CELL - 0.5, z / CELL - 0.5);
                        let (iu, iq) = (u.floor(), q.floor());
                        let edge = |t: f32| ((t - 0.5) * 2.4 + 0.5).clamp(0.0, 1.0);
                        let (fu, fq) = (edge(u - iu), edge(q - iq));
                        let near4 = |a: i32, b: i32| mi(iu as i32 + a, iq as i32 + b);
                        let mut tone = [0.0f32; 3];
                        let mut lake = 0.0f32;
                        // near enough to see it, a border wanders just as it does on the ground
                        let true_edge = v.step < 24.0;
                        if true_edge {
                            tone = tint(map.biome_at(x, z));
                        }
                        for (a, b, k) in [(0, 0, (1.0 - fu) * (1.0 - fq)), (1, 0, fu * (1.0 - fq)), (0, 1, (1.0 - fu) * fq), (1, 1, fu * fq)] {
                            let i = near4(a, b);
                            if !true_edge {
                                let t = tint(Biome::from_u8(map.biome[i]));
                                (0..3).for_each(|n| tone[n] += t[n] * k);
                            }
                            lake = lake.max(map.lake[i]);
                        }
                        // a grain in it, as if it had been laid on with a stiff brush
                        let grain = 0.94 + 0.12 * hash01(77, &[(x / v.step.max(1.0) * 0.5) as i64, (z / v.step.max(1.0) * 0.5) as i64]);
                        let k = (0.72 + 0.62 * up) * (1.0 + 0.55 * lit) * grain;
                        over(p, tone.map(|t| t * k), 0.92);
                        // the land takes a little of the light of its coast
                        over(p, COAST, 0.16 * (-shore / 8.0).exp());
                        let l = (a - SEA) / every;
                        let n = l.round();
                        // (where they would run into one another they are left out)
                        let room = (1.0 - slope / every * 2.6).clamp(0.0, 1.0);
                        if n > 0.0 {
                            let main = n as i32 % 5 == 0;
                            over(p, COAST, near((l - n) * every / slope, 0.7) * if main { 0.26 } else { 0.09 } * room);
                        }
                        if lake > 0.0 {
                            // standing water, up to where the ground rises out of it
                            let deep = (lake - a) / slope;
                            if deep > 0.0 {
                                over(p, [4.0, 26.0, 38.0], 0.86);
                                over(p, COAST, 0.30 * (-deep / 5.0).exp());
                            }
                            over(p, WATER, 0.8 * near(deep, 1.2));
                        }
                    }
                    over(p, COAST, near(shore, 2.0));
                }
            });
        }
    });
    let to = |q: [f32; 2]| Vec2::new((q[0] - v.x) / v.step, (q[1] - v.z) / v.step);
    let none = || Lines { w, h, on: vec![0.0; (w * h) as usize] };
    if show.rivers {
        let mut water = none();
        for r in &map.reaches {
            let wide = ((r.wa + r.wb) * 0.5 / v.step).clamp(0.7, 80.0);
            along(v, r.a, r.b, |x, z| map.on_river(x, z), |a, b| line(&mut water, to(a), to(b), wide));
        }
        ink(&mut c, &water, WATER, 0.66);
    }
    if show.signs {
        signs(map, v, &mut c);
    }
    if show.paths && !paths.is_empty() {
        let mut worn = none();
        for (a, b) in paths {
            along(v, *a, *b, |x, z| crate::civ::land::unbend(map.seed, x, z), |a, b| line(&mut worn, to(a), to(b), (2.0 / v.step).clamp(1.1, 4.0)));
        }
        // only here and there does one see where they went
        for (n, a) in worn.on.iter_mut().enumerate() {
            let (i, j) = (n as i32 % w, n as i32 / w);
            let (x, z) = at(i, j);
            *a *= (((x + z) / v.step / 5.0).rem_euclid(1.0) < 0.55) as i32 as f32;
        }
        ink(&mut c, &worn, PATH, 0.80);
    }
    if show.roads {
        let (mut under, mut road) = (none(), none());
        let wide = (5.0 / v.step).clamp(1.4, 9.0);
        for (a, b) in roads {
            along(v, *a, *b, |x, z| crate::civ::land::unbend(map.seed, x, z), |a, b| {
                line(&mut under, to(a), to(b), wide + 2.4);
                line(&mut road, to(a), to(b), wide);
            });
        }
        // paved in lengths, and one sees the joints
        for (n, a) in road.on.iter_mut().enumerate() {
            let (x, z) = at(n as i32 % w, n as i32 / w);
            if ((x - z) / v.step / 7.0).rem_euclid(1.0) < 0.24 {
                *a *= 0.45;
            }
        }
        ink(&mut c, &under, [2.0, 16.0, 18.0], 0.80);
        ink(&mut c, &road, ROAD, 0.92);
    }
    c
}

/// A straight line of the plan as it lies on the ground, where nothing runs quite straight: `bend` says where a point of it
/// comes to lie. From far off nobody sees the difference, and what is not on the glass is not worked out.
fn along(v: &View, a: [f32; 2], b: [f32; 2], bend: impl Fn(f32, f32) -> (f32, f32), mut f: impl FnMut([f32; 2], [f32; 2])) {
    let r = 40.0;
    if a[0].max(b[0]) + r < v.x || a[1].max(b[1]) + r < v.z || a[0].min(b[0]) - r > v.x + v.w as f32 * v.step || a[1].min(b[1]) - r > v.z + v.h as f32 * v.step {
        return;
    }
    let n = if v.step > 12.0 { 1 } else { ((a[0] - b[0]).hypot(a[1] - b[1]) / (v.step * 7.0).clamp(4.0, 24.0)).ceil().clamp(1.0, 14.0) as i32 };
    let at = |t: f32| { let q = bend(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t); [q.0, q.1] };
    let mut was = at(0.0);
    for i in 1..=n {
        let q = at(i as f32 / n as f32);
        f(was, q);
        was = q;
    }
}

fn ink(c: &mut Canvas, l: &Lines, tone: [f32; 3], a: f32) {
    for (p, k) in c.px.iter_mut().zip(&l.on) {
        if *k > 0.0 {
            over(p, tone, k * a);
        }
    }
}

/// A filled shape, its corners in order.
fn fill(c: &mut Canvas, v: &[Vec2], tone: [f32; 3], a: f32) {
    let (lo, hi) = v.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
    for y in (lo.y.floor() as i32).max(0)..(hi.y.ceil() as i32).min(c.h) {
        for x in (lo.x.floor() as i32).max(0)..(hi.x.ceil() as i32).min(c.w) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let (mut inside, mut d) = (false, f32::MAX);
            for (i, b) in v.iter().enumerate() {
                let a = v[(i + v.len() - 1) % v.len()];
                let (e, w) = (*b - a, p - a);
                d = d.min((w - e * (w.dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0)).length());
                if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                    inside = !inside;
                }
            }
            let k = (if inside { d } else { -d } + 0.5).clamp(0.0, 1.0);
            if k > 0.0 {
                over(&mut c.px[(y * c.w + x) as usize], tone, a * k);
            }
        }
    }
}

/// A thin stroke straight onto the glass.
fn stroke(c: &mut Canvas, a: Vec2, b: Vec2, wide: f32, tone: [f32; 3], al: f32) {
    let r = wide * 0.5 + 1.0;
    let (lo, hi) = (a.min(b) - Vec2::splat(r), a.max(b) + Vec2::splat(r));
    let d = b - a;
    let l2 = d.length_squared().max(1e-4);
    for y in (lo.y.floor() as i32).max(0)..(hi.y.ceil() as i32).min(c.h) {
        for x in (lo.x.floor() as i32).max(0)..(hi.x.ceil() as i32).min(c.w) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let t = ((p - a).dot(d) / l2).clamp(0.0, 1.0);
            let k = near((p - a - d * t).length(), wide);
            if k > 0.0 {
                over(&mut c.px[(y * c.w + x) as usize], tone, al * k);
            }
        }
    }
}

/// Hills, trees, dunes and reeds, drawn where there are any. They sit on the land and not on the glass, so they stay
/// where they are when the map is pushed about; and there are always about as many of them to look at.
fn signs(map: &Map, v: &View, c: &mut Canvas) {
    // so many metres from one to the next: doubled each time one steps back
    let want = v.step * 23.0;
    let gap = 2f32.powf((want / 32.0).log2().round()) * 32.0;
    // (one that close sees the hill itself)
    let faint = ((v.step - 0.9) / 1.6).clamp(0.0, 1.0);
    if faint <= 0.0 {
        return;
    }
    let (i0, j0) = ((v.x / gap).floor() as i64 - 1, (v.z / gap).floor() as i64 - 1);
    let (i1, j1) = (((v.x + v.w as f32 * v.step) / gap).ceil() as i64 + 1, ((v.z + v.h as f32 * v.step) / gap).ceil() as i64 + 1);
    let px = gap / v.step;
    for j in j0..=j1 {
        for i in i0..=i1 {
            let r = |k: i64| hash01(map.seed ^ 0x516, &[i, j, k]);
            let (x, z) = ((i as f32 + 0.5 + (r(1) - 0.5) * 0.7) * gap, (j as f32 + 0.5 + (r(2) - 0.5) * 0.6) * gap);
            if x < 0.0 || z < 0.0 || x >= MAP as f32 * CELL || z >= MAP as f32 * CELL {
                continue;
            }
            let k = mi((x / CELL) as i32, (z / CELL) as i32);
            let h = map.h[k];
            if h <= SEA + 1.5 || map.lake[k] > 0.0 {
                continue;
            }
            let b = Biome::from_u8(map.biome[k]);
            let p = Vec2::new((x - v.x) / v.step, (z - v.z) / v.step);
            let s = (px * 0.44).clamp(5.0, 15.0) * (0.8 + 0.4 * r(3));
            let t = tint(b);
            let lift = |k: f32, add: f32| t.map(|c| (c * k + add).min(255.0));
            let hill = (h - SEA) / 150.0;
            let rocky = matches!(b, Biome::Peaks | Biome::Alpine | Biome::Volcanic) || hill > 0.62 || map.rough[k] > 0.62 && hill > 0.30;
            if rocky && r(4) < 0.86 {
                // a mountain: its dark side, its lit side, and snow if it is high enough
                let s = s * (0.8 + 0.7 * hill.min(1.1));
                let (top, l, q) = (p + Vec2::new((r(5) - 0.5) * s * 0.3, -s * 1.05), p + Vec2::new(-s * 0.92, s * 0.42), p + Vec2::new(s * 0.92, s * 0.42));
                let mid = p + Vec2::new(s * 0.10, s * 0.42);
                fill(c, &[top, q, mid], [6.0, 22.0, 26.0], 0.86 * faint);
                fill(c, &[top, mid, l], lift(0.85, 26.0), 0.92 * faint);
                let edge = if b == Biome::Volcanic { [255.0, 112.0, 70.0] } else { [176.0, 226.0, 230.0] };
                stroke(c, l, top, 1.1, edge, 0.85 * faint);
                stroke(c, top, q, 1.1, edge, 0.55 * faint);
                stroke(c, top.lerp(mid, 0.10), top.lerp(mid, 0.62), 0.8, edge, 0.30 * faint);
                if h > 150.0 || matches!(b, Biome::Peaks | Biome::Glacier) {
                    let (a, d) = (top.lerp(l, 0.40), top.lerp(q, 0.34));
                    fill(c, &[top, d, top.lerp(mid, 0.26), top.lerp(mid, 0.48).lerp(a, 0.35), a], [232.0, 246.0, 250.0], 0.95 * faint);
                }
                continue;
            }
            let leaf = match b {
                Biome::CherryGrove => [255.0, 150.0, 190.0],
                Biome::MapleWood => [255.0, 130.0, 50.0],
                Biome::GoldenWood => [250.0, 200.0, 70.0],
                Biome::Jacaranda => [180.0, 130.0, 255.0],
                Biome::SnowTaiga => [176.0, 220.0, 226.0],
                Biome::Redwood => [206.0, 128.0, 82.0],
                Biome::Blight => [230.0, 60.0, 70.0],
                Biome::Bamboo => [150.0, 226.0, 110.0],
                Biome::OliveHills => [170.0, 190.0, 110.0],
                _ => [52.0, 170.0, 122.0],
            };
            let a = 0.80 * faint;
            match b {
                Biome::Taiga | Biome::SnowTaiga | Biome::Darkwood | Biome::Redwood | Biome::Pinewood => {
                    for (n, o) in [Vec2::new(-0.55, 0.1), Vec2::new(0.45, 0.32), Vec2::new(0.05, -0.35)].iter().enumerate().take(2 + (r(6) < 0.6) as usize) {
                        let (q, s) = (p + *o * s * 1.2, s * 0.46 * (0.85 + 0.3 * r(7 + n as i64)));
                        fill(c, &[q + Vec2::new(0.0, -s * 1.5), q + Vec2::new(s * 0.72, s * 0.5), q + Vec2::new(-s * 0.72, s * 0.5)], leaf, a * 0.62);
                        stroke(c, q + Vec2::new(0.0, s * 0.5), q + Vec2::new(0.0, s * 0.95), 1.0, leaf, a * 0.7);
                    }
                }
                Biome::Oakwood | Biome::Birchwood | Biome::CherryGrove | Biome::MapleWood | Biome::GoldenWood | Biome::Jacaranda | Biome::Jungle | Biome::Mangrove | Biome::Bamboo | Biome::OliveHills => {
                    for (n, o) in [Vec2::new(-0.55, 0.1), Vec2::new(0.5, 0.3), Vec2::new(0.05, -0.4)].iter().enumerate().take(2 + (r(6) < 0.6) as usize) {
                        let (q, s) = (p + *o * s * 1.2, s * 0.40 * (0.85 + 0.3 * r(7 + n as i64)));
                        let ball: Vec<Vec2> = (0..7).map(|k| { let w = k as f32 * std::f32::consts::TAU / 7.0; q + Vec2::new(w.cos(), w.sin() * 0.9 - 0.3) * s * 0.82 }).collect();
                        fill(c, &ball, leaf, a * 0.58);
                        stroke(c, q + Vec2::new(0.0, s * 0.35), q + Vec2::new(0.0, s * 1.05), 1.0, leaf, a * 0.7);
                    }
                }
                Biome::PalmCoast | Biome::Savanna if r(6) < 0.5 => {
                    let q = p + Vec2::new(0.0, s * 0.4);
                    stroke(c, q, q + Vec2::new(s * 0.12, -s * 0.8), 1.0, lift(1.2, 60.0), a);
                    for d in [-0.7f32, -0.3, 0.35, 0.75] {
                        stroke(c, q + Vec2::new(s * 0.12, -s * 0.8), q + Vec2::new(s * (0.12 + d * 0.8), -s * (0.8 - d.abs() * 0.28)), 1.0, leaf, a * 0.9);
                    }
                }
                Biome::Desert | Biome::Beach | Biome::SaltFlat if r(6) < 0.7 => {
                    let k = lift(1.3, 40.0);
                    let q = |t: f32| p + Vec2::new((t - 0.5) * s * 1.7, -(t * std::f32::consts::PI).sin() * s * 0.34);
                    (0..6).for_each(|n| stroke(c, q(n as f32 / 6.0), q((n + 1) as f32 / 6.0), 1.0, k, a * 0.7));
                }
                Biome::Badlands if r(6) < 0.75 => {
                    let k = lift(1.3, 46.0);
                    let e = [Vec2::new(-0.9, 0.35), Vec2::new(-0.55, -0.4), Vec2::new(0.4, -0.4), Vec2::new(0.85, 0.35)].map(|o| p + o * s);
                    fill(c, &e, lift(0.7, 6.0), a * 0.8);
                    e.windows(2).for_each(|w| stroke(c, w[0], w[1], 1.0, k, a * 0.8));
                }
                Biome::Marsh => {
                    let k = [90.0, 200.0, 190.0];
                    stroke(c, p + Vec2::new(-s * 0.7, 0.0), p + Vec2::new(s * 0.7, 0.0), 1.0, k, a * 0.6);
                    for d in [-0.35f32, 0.0, 0.35] {
                        stroke(c, p + Vec2::new(d * s, -1.0), p + Vec2::new(d * s * 1.5, -s * 0.6), 0.9, k, a * 0.7);
                    }
                }
                Biome::Heath | Biome::FlowerSea | Biome::Lavender | Biome::Meadow | Biome::Steppe => {
                    let k = match b { Biome::Heath => [226.0, 110.0, 200.0], Biome::FlowerSea => [255.0, 170.0, 210.0], Biome::Lavender => [180.0, 140.0, 255.0], Biome::Steppe => [226.0, 206.0, 90.0], _ => [70.0, 190.0, 130.0] };
                    for n in 0..if b == Biome::Meadow { 2 } else { 4 } {
                        let q = p + Vec2::new(r(8 + n) - 0.5, r(18 + n) - 0.5) * px * 0.8;
                        stroke(c, q, q + Vec2::new(0.0, -s * 0.24), 1.1, k, a * if b == Biome::Meadow { 0.45 } else { 0.75 });
                    }
                }
                Biome::Blight => {
                    for d in [-0.6f32, -0.2, 0.2, 0.6] {
                        let q = p + Vec2::new(d * s, s * 0.3);
                        stroke(c, q, q + Vec2::new(d * s * 0.5, -s * (0.9 - d.abs() * 0.6)), 1.2, leaf, a * 0.8);
                    }
                }
                Biome::BoneWaste | Biome::Rustfields if r(6) < 0.6 => {
                    let k = if b == Biome::BoneWaste { [226.0, 216.0, 190.0] } else { [220.0, 130.0, 80.0] };
                    stroke(c, p + Vec2::new(-s, -s) * 0.35, p + Vec2::new(s, s) * 0.35, 1.0, k, a * 0.6);
                    stroke(c, p + Vec2::new(s, -s) * 0.35, p + Vec2::new(-s, s) * 0.35, 1.0, k, a * 0.6);
                }
                Biome::Glacier => {
                    let k = [210.0, 240.0, 250.0];
                    stroke(c, p + Vec2::new(-s * 0.8, -s * 0.2), p + Vec2::new(-s * 0.1, s * 0.1), 1.0, k, a * 0.6);
                    stroke(c, p + Vec2::new(-s * 0.1, s * 0.1), p + Vec2::new(s * 0.7, -s * 0.3), 1.0, k, a * 0.6);
                }
                _ => {}
            }
        }
    }
}

/// A house on a ground plan: its corner and how wide and deep it is, where its door is, and
/// whether it is one that anybody may walk into.
#[derive(Clone, Copy, Debug)]
pub struct House {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub door: [f32; 2],
    pub open: bool,
}

/// The ground plan of a town, laid on a chart: streets a little lighter than the ground, houses
/// as dark rooms with bright walls, doors in orange. `streets`: from where to where, and how wide.
pub fn plan(c: &mut Canvas, v: &View, streets: &[([f32; 2], [f32; 2], f32)], houses: &[House]) {
    let (w, h) = (c.w, c.h);
    let to = |q: [f32; 2]| Vec2::new((q[0] - v.x) / v.step, (q[1] - v.z) / v.step);
    let mut ways = Lines { w, h, on: vec![0.0; (w * h) as usize] };
    for (a, b, wide) in streets {
        line(&mut ways, to(*a), to(*b), (wide / v.step).clamp(1.0, 60.0));
    }
    for (p, k) in c.px.iter_mut().zip(&ways.on).filter(|x| *x.1 > 0.0) {
        over(p, [2.0, 74.0, 60.0], k * 0.62);
    }
    for q in houses {
        let (a, b) = (to(q.at), to([q.at[0] + q.size[0], q.at[1] + q.size[1]]));
        let (x0, y0, x1, y1) = (a.x.round() as i32, a.y.round() as i32, b.x.round() as i32 - 1, b.y.round() as i32 - 1);
        if x1 < 0 || y1 < 0 || x0 >= w || y0 >= h {
            continue;
        }
        let wall = if q.open { [120.0, 246.0, 208.0] } else { [34.0, 132.0, 106.0] };
        for y in y0.max(0)..=y1.min(h - 1) {
            for x in x0.max(0)..=x1.min(w - 1) {
                let edge = x == x0 || x == x1 || y == y0 || y == y1;
                let p = &mut c.px[(y * w + x) as usize];
                over(p, if edge { wall } else if q.open { [0.0, 34.0, 28.0] } else { [0.0, 12.0, 11.0] }, if edge { 1.0 } else { 0.9 });
            }
        }
        // the door is in whichever wall is nearest to the step in front of it
        let d = to(q.door);
        let (dx, dy) = ((d.x.floor() as i32).clamp(x0, x1), (d.y.floor() as i32).clamp(y0, y1));
        let (l, r, u, n) = (dx - x0, x1 - dx, dy - y0, y1 - dy);
        let m = l.min(r).min(u).min(n);
        let (dx, dy, across) = if m == u { (dx, y0, true) } else if m == n { (dx, y1, true) } else if m == l { (x0, dy, false) } else { (x1, dy, false) };
        let half = ((0.7 / v.step) as i32).max(1);
        for k in -half..=half {
            let (x, y) = if across { (dx + k, dy) } else { (dx, dy + k) };
            if x >= 0 && y >= 0 && x < w && y < h {
                over(&mut c.px[(y * w + x) as usize], DOOR, 1.0);
            }
        }
    }
}

/// The colour of a country on the glass.
pub fn tint(b: Biome) -> [f32; 3] {
    match b {
        Biome::Ocean => [2.0, 19.0, 23.0],
        Biome::Beach => [69.0, 75.0, 50.0],
        Biome::Meadow => [11.0, 68.0, 51.0],
        Biome::Oakwood => [9.0, 55.0, 41.0],
        Biome::Birchwood => [18.0, 64.0, 46.0],
        Biome::Darkwood => [5.0, 41.0, 35.0],
        Biome::CherryGrove => [71.0, 46.0, 62.0],
        Biome::MapleWood => [82.0, 51.0, 27.0],
        Biome::Taiga => [9.0, 52.0, 51.0],
        Biome::SnowTaiga => [45.0, 81.0, 86.0],
        Biome::Tundra => [54.0, 81.0, 78.0],
        Biome::Steppe => [73.0, 75.0, 34.0],
        Biome::Desert => [97.0, 83.0, 44.0],
        Biome::Badlands => [107.0, 60.0, 30.0],
        Biome::Marsh => [13.0, 55.0, 58.0],
        Biome::PalmCoast => [55.0, 83.0, 53.0],
        Biome::Alpine => [29.0, 64.0, 61.0],
        Biome::Peaks => [67.0, 96.0, 102.0],
        Biome::Lavender => [63.0, 52.0, 98.0],
        Biome::Blight => [83.0, 21.0, 29.0],
        Biome::Redwood => [56.0, 46.0, 33.0],
        Biome::Jungle => [8.0, 66.0, 36.0],
        Biome::Mangrove => [15.0, 61.0, 46.0],
        Biome::Bamboo => [28.0, 77.0, 44.0],
        Biome::Savanna => [83.0, 75.0, 37.0],
        Biome::Jacaranda => [58.0, 49.0, 102.0],
        Biome::GoldenWood => [91.0, 78.0, 30.0],
        Biome::SaltFlat => [94.0, 100.0, 95.0],
        Biome::Volcanic => [49.0, 36.0, 36.0],
        Biome::Glacier => [79.0, 115.0, 123.0],
        Biome::Heath => [82.0, 44.0, 78.0],
        Biome::FlowerSea => [88.0, 57.0, 86.0],
        Biome::BoneWaste => [78.0, 78.0, 70.0],
        Biome::Rustfields => [79.0, 55.0, 41.0],
        Biome::Pinewood => [24.0, 58.0, 42.0],
        Biome::OliveHills => [65.0, 78.0, 43.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Walls where the walls are, a door in one of them, and nothing outside the picture.
    #[test]
    fn a_town_has_walls_and_doors() {
        let v = View { x: 100.0, z: 200.0, step: 0.5, w: 120, h: 80 };
        let mut c = Canvas::filled(120, 80, crate::color::Rgb(0, 20, 16));
        let house = |x: f32, z: f32, open| House { at: [x, z], size: [12.0, 10.0], door: [x + 6.0, z + 11.5], open };
        plan(&mut c, &v, &[([90.0, 236.0], [170.0, 236.0], 4.0)], &[house(110.0, 210.0, true), house(150.0, 225.0, false), house(400.0, 10.0, true)]);
        assert!(c.get(20, 30)[1] > 200, "no wall: {:?}", c.get(20, 30));
        assert!(c.get(30, 30)[1] < 60, "it is dark inside");
        assert!(c.get(32, 39)[0] > 200 && c.get(32, 39)[2] < 110, "no door: {:?}", c.get(32, 39));
        assert!(c.get(10, 72)[1] > c.get(10, 60)[1] + 15, "no street");
        assert!(c.get(105, 50)[1] < 160, "a private house is not as bright");
    }

    #[test]
    fn a_chart_shows_land_and_lets_the_sea_through() {
        let m = Map::generate(42);
        let side = super::super::map::MAP as f32 * CELL;
        let t = std::time::Instant::now();
        let v = View { x: 0.0, z: 0.0, step: side / 512.0, w: 512, h: 512 };
        let c = draw(&m, &v, &[([4000.0, 4000.0], [9000.0, 7000.0])], &[], Layers::default());
        eprintln!("the world in {:?}", t.elapsed());
        assert!(c.get(2, 2)[3] < 200, "the sea at its edge hides what is behind it");
        let shining = c.px.iter().filter(|p| p[1] > 150).count();
        assert!((3_000..90_000).contains(&shining), "{shining} bright points");
        let bare = draw(&m, &v, &[], &[], Layers { roads: false, ..Default::default() });
        assert!(c.px.iter().zip(&bare.px).filter(|(a, b)| a != b).count() > 300, "no road");
        // close to, there is as much to see
        let r = m.reaches.iter().max_by(|a, b| a.wa.total_cmp(&b.wa)).expect("a river");
        let t = std::time::Instant::now();
        let near = draw(&m, &View { x: r.a[0] - 300.0, z: r.a[1] - 200.0, step: 0.75, w: 800, h: 560 }, &[], &[], Layers::default());
        eprintln!("close to in {:?}", t.elapsed());
        assert!(near.px.iter().filter(|p| p[2] > 120).count() > 400, "a wide river, seen from close by, is not there");
    }
}
