//! Look at buildings without the engine: a small ray tracer over the real blocks, textures and furniture.
//!
//! ```bash
//! cargo run --profile quick -p bloom_core --example look -- out.ppm arch=bakery,tavern culture=1 tier=3 seed=2
//! ```
//!
//! `arch` one or several names (underscores for blanks), side by side; `culture` and `tier` may be lists too, and then
//! every combination stands in the row. `yaw pitch zoom` move the eye, `hour` the sun; `cut=y` takes the roof off at that
//! height, `cut=z` slices the front away to that depth; `size=960x600`; `ground=grass|paved|sand|snow|sea` (`sea`: water beyond the first six rows); `row=1` builds
//! them as a street, wall to wall, and `look=3` in the third family their people have; `t` is the moment, for what moves; `at=x,y,z` puts the eye there and looks along `yaw pitch`, inside a room for instance.
use bloom_core::civ::{arch::*, canvas::KEEP, plan};
use bloom_core::world::{block::*, props, tex};
use glam::{Quat, Vec3};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

struct World {
    n: [i32; 3],
    b: Vec<State>,
    /// furniture and modelled benches, cut into triangles' worth of quads, by the cells they touch
    q: Vec<props::Quad>,
    at: HashMap<(i32, i32, i32), Vec<u32>>,
}
impl World {
    fn get(&self, x: i32, y: i32, z: i32) -> State {
        if x < 0 || y < 0 || z < 0 || x >= self.n[0] || y >= self.n[1] || z >= self.n[2] { AIR } else { self.b[((y * self.n[2] + z) * self.n[0] + x) as usize] }
    }
    fn put(&mut self, x: i32, y: i32, z: i32, s: State) {
        if x >= 0 && y >= 0 && z >= 0 && x < self.n[0] && y < self.n[1] && z < self.n[2] {
            let i = ((y * self.n[2] + z) * self.n[0] + x) as usize;
            self.b[i] = s;
        }
    }
    fn model(&mut self, v: &[props::Quad], at: Vec3, yaw: f32) {
        self.turned(v, at, Quat::from_rotation_y(yaw));
    }
    fn turned(&mut self, v: &[props::Quad], at: Vec3, r: Quat) {
        for q in v {
            let mut q = *q;
            q.p = q.p.map(|p| at + r * (p / 32.0));
            q.n = r * q.n;
            let k = self.q.len() as u32;
            let (lo, hi) = q.p.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(a, b), p| (a.min(*p), b.max(*p)));
            for y in (lo.y - 0.01).floor() as i32..=(hi.y + 0.01).floor() as i32 {
                for z in (lo.z - 0.01).floor() as i32..=(hi.z + 0.01).floor() as i32 {
                    for x in (lo.x - 0.01).floor() as i32..=(hi.x + 0.01).floor() as i32 {
                        self.at.entry((x, y, z)).or_default().push(k);
                    }
                }
            }
            self.q.push(q);
        }
    }
}

struct Hit {
    t: f32,
    n: Vec3,
    c: Vec3,
    glow: f32,
    /// lets this much of what is behind it through
    clear: f32,
}

fn shape_of(w: &World, x: i32, y: i32, z: i32, s: State, out: &mut Vec<[f32; 6]>) {
    let q = &fast()[id(s) as usize];
    let m = meta(s) & 31;
    let near = |d: usize| w.get(x + DIR[d].0, y, z + DIR[d].1);
    let c = if q.kind == Kind::Mat || q.kind == Kind::Glass {
        if (shape::STAIR..shape::PANEL).contains(&m) { stair_form(s, near) } else if matches!(m, shape::WALL | shape::FENCE | shape::PANE) { (0..4).fold(0u8, |a, d| a | (joins(s, near(d)) as u8) << d) } else { 0 }
    } else {
        0
    };
    boxes(s, c, out);
}

fn sample(layer: u16, u: f32, v: f32) -> [u8; 4] {
    let c = &tex::all()[layer as usize];
    c.get(((u - u.floor()) * 32.0) as i32 & 31, ((v - v.floor()) * 32.0) as i32 & 31)
}

fn trace(w: &World, o: Vec3, d: Vec3, far: f32, shadow: bool, bx: &mut Vec<[f32; 6]>) -> Option<Hit> {
    let ft = fast();
    let mut p = [o.x.floor() as i32, o.y.floor() as i32, o.z.floor() as i32];
    let dd = [d.x, d.y, d.z];
    let oo = [o.x, o.y, o.z];
    let step = dd.map(|v| if v > 0.0 { 1 } else { -1 });
    let inv = dd.map(|v| if v.abs() < 1e-9 { 1e9 } else { 1.0 / v });
    let mut next = [0.0f32; 3];
    for i in 0..3 {
        let edge = if dd[i] > 0.0 { p[i] as f32 + 1.0 } else { p[i] as f32 };
        next[i] = (edge - oo[i]) * inv[i];
        if next[i] < 0.0 { next[i] = 1e9 }
    }
    let mut t = 0.0;
    for _ in 0..700 {
        let s = w.get(p[0], p[1], p[2]);
        let mut best: Option<Hit> = None;
        if s != AIR {
            let q = &ft[id(s) as usize];
            let base = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
            if matches!(q.kind, Kind::Plant | Kind::Crop | Kind::Vine) {
                if !shadow {
                    // two crossed sheets, or one against a wall
                    let sheets: &[(Vec3, Vec3)] = if q.kind == Kind::Vine {
                        &[[(Vec3::new(0.0, 0.0, 0.04), Vec3::new(1.0, 0.0, 0.04))], [(Vec3::new(0.96, 0.0, 0.0), Vec3::new(0.96, 0.0, 1.0))], [(Vec3::new(0.0, 0.0, 0.96), Vec3::new(1.0, 0.0, 0.96))], [(Vec3::new(0.04, 0.0, 0.0), Vec3::new(0.04, 0.0, 1.0))]][(meta(s) & 3) as usize]
                    } else {
                        &[(Vec3::new(0.05, 0.0, 0.05), Vec3::new(0.95, 0.0, 0.95)), (Vec3::new(0.95, 0.0, 0.05), Vec3::new(0.05, 0.0, 0.95))]
                    };
                    for (a, b) in sheets {
                        let (a, e) = (base + *a, *b - *a);
                        let n = e.cross(Vec3::Y).normalize();
                        let k = d.dot(n);
                        if k.abs() < 1e-5 { continue }
                        let tt = (a - o).dot(n) / k;
                        let h = o + d * tt - a;
                        let (u, v) = (h.dot(e) / e.dot(e), h.y);
                        if tt > 1e-3 && (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) && best.as_ref().is_none_or(|b| tt < b.t) {
                            let c = sample(q.layers[1], u, 1.0 - v);
                            if c[3] > 40 {
                                best = Some(Hit { t: tt, n: Vec3::Y, c: colour(c, q.flags), glow: (c[3] == tex::GLOW) as u8 as f32, clear: 0.0 });
                            }
                        }
                    }
                }
            } else if q.kind == Kind::Model {
                // (its quads are in the other list)
            } else {
                shape_of(w, p[0], p[1], p[2], s, bx);
                if q.kind == Kind::Liquid {
                    bx.push([0.0, 0.0, 0.0, 1.0, if ft[id(w.get(p[0], p[1] + 1, p[2])) as usize].kind == Kind::Liquid { 1.0 } else { 0.875 }, 1.0]);
                }
                for b in bx.iter() {
                    let (mut t0, mut t1, mut ax, mut sg) = (-1e9f32, 1e9f32, 0usize, 1.0f32);
                    let mut miss = false;
                    for i in 0..3 {
                        let (lo, hi) = (p[i] as f32 + b[i], p[i] as f32 + b[i + 3]);
                        if dd[i].abs() < 1e-9 {
                            if oo[i] < lo || oo[i] > hi { miss = true }
                            continue;
                        }
                        let (mut a, mut c) = ((lo - oo[i]) * inv[i], (hi - oo[i]) * inv[i]);
                        let mut s = -1.0;
                        if a > c { std::mem::swap(&mut a, &mut c); s = 1.0 }
                        if a > t0 { (t0, ax, sg) = (a, i, s) }
                        t1 = t1.min(c);
                    }
                    if miss || t0 > t1 || t0 < 1e-3 || best.as_ref().is_some_and(|b| t0 >= b.t) {
                        continue;
                    }
                    let h = o + d * t0;
                    let l = h - base;
                    let (u, v, f) = match ax { 0 => (if sg > 0.0 { 1.0 - l.z } else { l.z }, 1.0 - l.y, 1), 2 => (if sg > 0.0 { l.x } else { 1.0 - l.x }, 1.0 - l.y, 1), _ => (l.x, l.z, if sg > 0.0 { 0 } else { 2 }) };
                    let upper = q.kind == Kind::Door && meta(s) & 8 != 0;
                    let c = sample(q.layers[if upper { 0 } else { f }], u, v);
                    if c[3] < 40 && q.kind != Kind::Liquid {
                        continue;
                    }
                    let see = matches!(q.kind, Kind::Glass | Kind::Liquid) && q.flags & f::CUT == 0 || q.kind == Kind::Door && q.flags & f::CUT == 0 && c[3] < 180;
                    let mut n = Vec3::ZERO;
                    n[ax] = sg;
                    let solid = if see { (c[3] as f32 / 255.0).clamp(0.12, 1.0) } else { 1.0 };
                    best = Some(Hit { t: t0, n, c: colour(c, q.flags), glow: if q.flags & f::GLOW != 0 || c[3] == tex::GLOW { 1.0 } else { 0.0 }, clear: if matches!(c[3], tex::GLOW | tex::TINT) { 0.0 } else { 1.0 - solid } });
                }
            }
        }
        if let Some(v) = w.at.get(&(p[0], p[1], p[2])) {
            for k in v {
                let q = &w.q[*k as usize];
                let n = q.n.normalize_or(Vec3::Y);
                let e = d.dot(n);
                if e.abs() < 1e-6 { continue }
                let tt = (q.p[0] - o).dot(n) / e;
                if tt < 1e-3 || best.as_ref().is_some_and(|b| tt >= b.t) { continue }
                let h = o + d * tt;
                // p goes top left, bottom left, bottom right, top right
                let (a, b) = (q.p[2] - q.p[1], q.p[0] - q.p[1]);
                let r = h - q.p[1];
                let (u, v) = (r.dot(a) / a.dot(a).max(1e-9), r.dot(b) / b.dot(b).max(1e-9));
                if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) { continue }
                let uv = q.uv[1] + (q.uv[2] - q.uv[1]) * u + (q.uv[0] - q.uv[1]) * v;
                let c = sample(q.layer, uv.x, uv.y);
                if c[3] < 40 { continue }
                let g = if q.flags & props::Q_GLOW != 0 { 1.0 } else { 0.0 };
                let col = colour(c, 0) * Vec3::new(q.tint[0] as f32, q.tint[1] as f32, q.tint[2] as f32) / 255.0;
                best = Some(Hit { t: tt, n: if e > 0.0 { -n } else { n }, c: col, glow: g, clear: if q.flags & props::Q_BLEND != 0 { 0.5 } else { 0.0 } });
            }
        }
        let leave = next[0].min(next[1]).min(next[2]);
        if let Some(b) = best {
            if b.t <= leave + 1e-3 {
                return Some(b);
            }
        }
        let i = if next[0] < next[1] { if next[0] < next[2] { 0 } else { 2 } } else if next[1] < next[2] { 1 } else { 2 };
        t = next[i].max(t);
        if t > far || (step[i] < 0 && p[i] < -2) || (step[i] > 0 && p[i] > w.n[i] + 2) {
            return None;
        }
        p[i] += step[i];
        next[i] = ((if step[i] > 0 { p[i] as f32 + 1.0 } else { p[i] as f32 }) - oo[i]) * inv[i];
    }
    None
}

fn colour(c: [u8; 4], fl: u32) -> Vec3 {
    let v = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0;
    let v = if fl & (f::GRASS | f::FOLIAGE) != 0 && c[3] == tex::TINT { v * Vec3::new(0.55, 0.78, 0.36) } else { v };
    Vec3::new(v.x.powf(2.2), v.y.powf(2.2), v.z.powf(2.2))
}

fn sky(d: Vec3, sun: Vec3, night: f32) -> Vec3 {
    let k = d.y.max(0.0).powf(0.5);
    let day = Vec3::new(0.70, 0.83, 0.95).lerp(Vec3::new(0.18, 0.40, 0.78), k) + Vec3::new(1.0, 0.85, 0.6) * d.dot(sun).max(0.0).powf(300.0);
    day.lerp(Vec3::new(0.05, 0.04, 0.12).lerp(Vec3::new(0.008, 0.01, 0.035), k), night)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or("look.ppm".into());
    let opt = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}=")).map(|s| s.to_string()));
    let num = |k: &str, d: f32| opt(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list = |k: &str, d: &str| -> Vec<u8> { opt(k).unwrap_or(d.into()).split(',').filter_map(|v| v.parse().ok()).collect() };
    let (iw, ih) = opt("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap_or(960usize), b.parse().unwrap_or(600usize)))).unwrap_or((960, 600));
    let names: Vec<String> = opt("arch").unwrap_or("cottage".into()).split(',').map(|s| s.replace('_', " ")).collect();
    let row = num("row", 0.0) > 0.0;
    let look = num("look", 0.0) as u8;
    let mut plans = vec![];
    for n in &names {
        let Some(a) = find(n) else { eprintln!("nothing is called {n}"); continue };
        for c in list("culture", "0") {
            for t in list("tier", "2") {
                for s in list("seed", "1") {
                    if !builds(c, a) { continue }
                    plans.push((plans.len(), plan::Order { arch: a, culture: c, tier: t, seed: s as u64, attached: [false; 4], w: 0, d: 0, look, wear: num("wear", 0.0) as u8 }));
                }
            }
        }
    }
    let total = plans.len();
    for (i, o) in &mut plans {
        if row {
            o.attached = [false, *i > 0, false, *i + 1 < total];
        }
    }
    // facing north, a row reads from east to west; so lay it out that way
    let plans: Vec<plan::Plan> = plans.iter().rev().map(|(_, o)| plan::build(o)).collect();
    if plans.is_empty() { return }
    const EDGE: i32 = 10;
    // (as much earth as the deepest cellar needs)
    #[allow(non_snake_case)]
    let G: i32 = plans.iter().map(|p| p.c.below).max().unwrap_or(0).max(4) + 1;
    let gap = if row { 0 } else { num("gap", 5.0) as i32 };
    let front = plans.iter().map(|p| p.c.d).max().unwrap_or(1);
    let n = [EDGE * 2 + plans.iter().map(|p| p.c.w + gap).sum::<i32>(), G + plans.iter().map(|p| p.c.h).max().unwrap_or(1), EDGE * 2 + front + 6];
    let mut w = World { n, b: vec![AIR; (n[0] * n[1] * n[2]) as usize], q: vec![], at: HashMap::new() };
    let top = match opt("ground").as_deref() { Some("paved") => PAVER, Some("sand") => SAND, Some("snow") => SNOW, _ => GRASS };
    for z in 0..n[2] {
        for x in 0..n[0] {
            for y in 0..=G { w.put(x, y, z, if y < G { DIRT } else if z < EDGE + 5 && z > EDGE - 1 { if row || top != GRASS { PAVER } else { PATH } } else { top }) }
        }
    }
    if opt("ground").as_deref() == Some("sea") {
        for z in EDGE + 12..n[2] { for x in 0..n[0] { for y in 0..=G { w.put(x, y, z, if y == G { AIR } else if y == 0 { SAND } else { WATER }) } } }
    }
    let mut x0 = EDGE;
    let (mut tallest, mut blocks) = (0, 0);
    for p in &plans {
        for y in -p.c.below..p.c.h {
            for z in 0..p.c.d {
                for x in 0..p.c.w {
                    let s = p.c.get(x, y, z);
                    if s != KEEP {
                        w.put(x0 + x, G + y, EDGE + 6 + z, s);
                        if s != AIR && y > 0 { tallest = tallest.max(y); blocks += 1 }
                    }
                }
            }
        }
        for q in &p.c.props {
            let v = props::model(q.kind, q.culture, q.tier, q.seed, q.fill);
            w.model(&v, Vec3::new(x0 as f32 + q.pos[0], G as f32 + q.pos[1], (EDGE + 6) as f32 + q.pos[2]), q.yaw);
        }
        for m in &p.c.movers {
            let (off, turn) = m.pose(num("t", 7.0), 4.0, num("hour", 10.0));
            w.turned(&m.quads(), Vec3::new(x0 as f32 + m.at[0], G as f32 + m.at[1], (EDGE + 6) as f32 + m.at[2]) + off, turn);
        }
        eprintln!("{} ({}, tier {}): {} x {} x {}, {} storeys, {} props, {} rooms", ARCHES[p.order.arch as usize].name, p.order.culture, p.order.tier, p.c.w, p.c.d, p.c.h, p.storeys, p.c.props.len(), p.c.rooms.len());
        x0 += p.c.w + gap;
    }
    for z in 0..n[2] {
        for y in 0..n[1] {
            for x in 0..n[0] {
                let s = w.get(x, y, z);
                if fast()[id(s) as usize].kind == Kind::Model {
                    let v = props::station(id(s), (meta(s) >> 2) as u8, 7);
                    w.model(&v, Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5), -((meta(s) & 3) as f32) * std::f32::consts::FRAC_PI_2);
                }
            }
        }
    }
    if let Some(c) = opt("cut") {
        let (k, v) = c.split_at(1);
        let v: i32 = v.trim_start_matches(':').parse().unwrap_or(5);
        for z in 0..n[2] { for y in G + 1..n[1] { for x in 0..n[0] {
            if k == "y" && y > G + v || k == "z" && z < EDGE + 6 + v && z >= EDGE + 6 { w.put(x, y, z, AIR) }
        } } }
        let keep = |p: Vec3| !(k == "y" && p.y > (G + v + 1) as f32 || k == "z" && p.z < (EDGE + 6 + v) as f32);
        let gone: Vec<bool> = w.q.iter().map(|q| !keep(q.p[0])).collect();
        for v in w.at.values_mut() { v.retain(|i| !gone[*i as usize]) }
    }
    // ---- where to stand
    let hour = num("hour", 10.0);
    let night = if (6.2..18.8).contains(&hour) { 0.0 } else { 1.0 };
    let a = (hour - 12.0) / 12.0 * std::f32::consts::PI;
    let sun = Vec3::new(-a.sin(), a.cos().max(0.25) * 0.85, -0.62).normalize();
    let (yaw, pitch) = (num("yaw", 24.0).to_radians(), num("pitch", -14.0).to_radians());
    let fwd = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
    let right = fwd.cross(Vec3::Y).normalize();
    let up = right.cross(fwd);
    let fov = 0.62f32;
    let aspect = iw as f32 / ih as f32;
    let eye = if let Some(p) = opt("at") {
        let v: Vec<f32> = p.split(',').filter_map(|v| v.parse().ok()).collect();
        Vec3::new(EDGE as f32 + v[0], G as f32 + v[1], (EDGE + 6) as f32 + v[2])
    } else {
        let wide = (n[0] - EDGE * 2) as f32;
        let mid = Vec3::new(n[0] as f32 * 0.5, G as f32 + tallest as f32 * num("aim", 0.42), EDGE as f32 + 6.0 + front as f32 * 0.4);
        let far = ((wide * 0.5 + front as f32 * 0.35) / (fov * aspect)).max((tallest as f32 * 0.62 + 3.0) / fov) * 1.12 / num("zoom", 1.0);
        mid - fwd * far
    };
    let mut px = vec![0u8; iw * ih * 3];
    let next = AtomicUsize::new(0);
    let rows: Vec<Mutex<&mut [u8]>> = px.chunks_mut(iw * 3).map(Mutex::new).collect();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| {
                let mut bx = Vec::with_capacity(8);
                loop {
                    let y = next.fetch_add(1, Ordering::Relaxed);
                    if y >= ih { return }
                    let mut line = rows[y].lock().expect("a row");
                    for x in 0..iw {
                        let (u, v) = ((x as f32 + 0.5) / iw as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / ih as f32 * 2.0);
                        let d = (fwd + right * u * fov * aspect + up * v * fov).normalize();
                        let (mut c, mut left, mut o) = (Vec3::ZERO, 1.0f32, eye);
                        for _ in 0..6 {
                            let Some(h) = trace(&w, o, d, 900.0, false, &mut bx) else { c += sky(d, sun, night) * left; break };
                            let p = o + d * h.t;
                            let lit = p + h.n * 0.01;
                            let shade = if night > 0.0 { 0.0 } else if h.n.dot(sun) > 0.0 { trace(&w, lit, sun, 200.0, true, &mut bx).map_or(1.0, |q| q.clear * 0.8) } else { 0.0 };
                            // a handful of looks round about for the sky's share
                            let mut open = 0.0;
                            let j = ((x * 7 + y * 13) % 16) as f32 / 16.0;
                            for k in 0..5 {
                                let a = (k as f32 + j) * 1.2566;
                                let t = if h.n.x.abs() > 0.5 { Vec3::Y } else { Vec3::X };
                                let b = h.n.cross(t).normalize();
                                let r = (h.n * 0.62 + (t * a.cos() + b * a.sin()) * 0.78).normalize();
                                open += trace(&w, lit, r, 9.0, true, &mut bx).map_or(1.0, |q| (q.t / 9.0).min(1.0) * 0.7 + q.glow * 0.6);
                            }
                            open /= 5.0;
                            let amb = Vec3::new(0.40, 0.48, 0.62).lerp(Vec3::new(0.05, 0.055, 0.10), night) * open * (0.72 + 0.28 * h.n.y);
                            let l = Vec3::new(1.55, 1.38, 1.12) * h.n.dot(sun).max(0.0) * shade + amb + Vec3::splat(h.glow * 1.7);
                            let mut k = h.c * l;
                            if h.clear > 0.0 {
                                k += sky((d - h.n * 2.0 * d.dot(h.n)).normalize(), sun, night) * 0.22;
                            }
                            c += k * left * (1.0 - h.clear);
                            left *= h.clear;
                            if left < 0.04 { break }
                            o = p + d * 0.002;
                        }
                        for i in 0..3 {
                            let v = c[i] * 1.15;
                            let v = (v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14);
                            line[x * 3 + i] = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
                        }
                    }
                }
            });
        }
    });
    drop(rows);
    eprintln!("{blocks} blocks, {tallest} high, {} quads of furniture", w.q.len());
    let mut f = format!("P6 {iw} {ih} 255\n").into_bytes();
    f.extend(px);
    std::fs::write(out, f).expect("cannot write there");
}
