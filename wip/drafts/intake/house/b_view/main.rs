#![allow(warnings)]
//! The drawing of the house as it stands in my copy, with everything else out of the ready-made core: its own tests (rustc --test), and whatever program is called for at the end.
pub mod life { pub use bloom_core::life::*; pub mod space; }
pub use bloom_core::{anim, body, color, crew, droid, genome, ledger, mood, noise, rng, sound, time};
pub mod world { pub use bloom_core::world::*; pub mod block; pub mod tex; }
/// A block the ready-made core does not know yet, as one that lets as much light through.
pub fn known(s: u16) -> u16 { use world::block::*; if s == u16::MAX || (id(s) as usize) < bloom_core::world::block::COUNT { s } else if fast()[id(s) as usize].kind == Kind::Mat { st(STEEL_DARK, meta(s)) } else { st(GRATE, meta(s)) } }
pub mod lay;
pub mod civ {
    pub use bloom_core::civ::*;
    pub mod ways;
    pub mod plan {
        pub use bloom_core::civ::plan::*;
        use bloom_core::civ::style::style_as;
        pub fn build(o: &Order) -> Plan {
            let kuro = o.arch == bloom_core::civ::own::machina::RECLAIM_YARD;
            let h = crate::civ::own::mill::numbers::house(kuro as u8);
            let mut r = crate::rng::Rng::new(o.seed ^ (o.arch as u64) << 40 ^ (o.culture as u64) << 52).fork("body");
            let st = style_as(o.culture, o.tier, o.look, r.next_u64());
            let mut k = bloom_core::civ::own::kit::Work::new(o, &st, h.w, h.d, &mut r);
            crate::civ::own::mill::draw(&mut k, h);
            let (mut c, bulk, storeys) = (std::mem::replace(&mut k.c, bloom_core::civ::canvas::Canvas::new(1, 1, 1, 1)), std::mem::take(&mut k.bulk), k.storeys);
            crate::civ::ways::open_up(&mut c);
            Plan { order: *o, c, bulk, storeys }
        }
    }
    pub mod own {
        pub use bloom_core::civ::own::*;
        pub mod mill;
        pub mod machina {
            pub use bloom_core::civ::own::machina::*;
            pub mod tests {
                use crate::civ::canvas::KEEP;
                use crate::civ::plan::Plan;
                use crate::world::block::STONE;
                pub fn lit(q: &Plan) -> impl Fn(i32, i32, i32) -> [u8; 4] {
                    use crate::world::chunk::{ix, ColRef, Column};
                    const UP: i32 = 56;
                    let v: Vec<ColRef> = (0..16).map(|i| {
                        let (cx, cz) = (i % 4 - 1, i / 4 - 1);
                        let mut c = Column::empty(cx, cz);
                        for z in 0..32 { for x in 0..32 {
                            for y in 0..=UP { c.set(x, y, z, STONE); }
                            for y in -q.c.below..q.c.h { let s = q.c.get(cx * 32 + x, y, cz * 32 + z); if s != KEEP { c.set(x, UP + y, z, crate::known(s)); } }
                        } }
                        c.rebuild_top();
                        std::sync::Arc::new(parking_lot::RwLock::new(c))
                    }).collect();
                    let l: Vec<_> = (0..4).map(|i| crate::world::light::solve(&std::array::from_fn(|k| v[(i / 2 + k / 3) * 4 + i % 2 + k % 3].clone()), &mut Default::default())).collect();
                    move |x, y, z| { let v = l[((z >> 5) * 2 + (x >> 5)) as usize][((UP + y) >> 5) as usize].get(ix(x & 31, UP + y, z & 31)); [8, 4, 0, 12].map(|s| (v >> s & 15) as u8) }
                }
            }
        }
    }
}
use civ::own::mill;
use civ::{canvas::*, own::kit::Work, plan::Order, style::*};
use bloom_core::rng::Rng;
use world::{block::*, chunk::{ix, ColRef, Column, Sec}, props, tex};
use bloom_mill::{body::{Body, Figure}, doll::Doll, rig::{Frame, Rig}, station::{self, Job, Now, Spec}, track::Track};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use std::collections::HashMap;
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex};

const EX: i32 = 15; const EZ: i32 = 13; const UP: i32 = 58;
struct Tri { p: [Vec3; 3], uv: [Vec2; 3], n: Vec3, skin: u32 }
struct World { h: i32, b: Vec<State>, q: Vec<props::Quad>, at: HashMap<(i32,i32,i32), Vec<u32>>, tri: Vec<Tri>, near: HashMap<(i32,i32,i32), Vec<u32>>, skin: Vec<(i32,i32,Vec<[u8;4]>)>, light: Vec<Sec> , cols: Vec<ColRef> }
const NX: i32 = 64;
impl World {
    fn get(&self, x: i32, y: i32, z: i32) -> State { if x < 0 || y < 0 || z < 0 || x >= NX || z >= NX || y >= self.h { AIR } else { self.b[((y * NX + z) * NX + x) as usize] } }
    fn put(&mut self, x: i32, y: i32, z: i32, s: State) { if x >= 0 && y >= 0 && z >= 0 && x < NX && z < NX && y < self.h { self.b[((y * NX + z) * NX + x) as usize] = s } }
    fn cell(&self, x: i32, y: i32, z: i32) -> [f32; 4] {
        if y >= self.h || x < 0 || z < 0 || x >= NX || z >= NX { return [0.0, 0.0, 0.0, 1.0] } if y < 0 { return [0.0; 4] }
        let v = self.light[(((z >> 5) * 2 + (x >> 5)) * 12 + (y >> 5)) as usize].get(ix(x & 31, y, z & 31));
        [8, 4, 0, 12].map(|s| (v >> s & 15) as f32 / 15.0)
    }
    /// smooth, between the cells that are open
    fn lit(&self, p: Vec3) -> [f32; 4] {
        let q = p - 0.5; let b = q.floor(); let f = q - b; let (mut s, mut w) = ([0.0f32; 4], 1e-5f32);
        for i in 0..8 { let d = [i & 1, i >> 1 & 1, i >> 2 & 1]; let c = [b.x as i32 + d[0], b.y as i32 + d[1], b.z as i32 + d[2]]; let st = self.get(c[0], c[1], c[2]); if full_opaque(st) && fast()[id(st) as usize].light == 0 { continue } let k = (0..3).map(|j| if d[j] == 1 { f[j] } else { 1.0 - f[j] }).product::<f32>(); let l = self.cell(c[0], c[1], c[2]); for j in 0..4 { s[j] += l[j] * k } w += k; }
        s.map(|v| v / w)
    }
    fn quads(&mut self, v: &[props::Quad], at: Vec3, r: Quat) {
        for q in v { let mut q = *q; q.p = q.p.map(|p| at + r * (p / 32.0)); q.n = r * q.n; let k = self.q.len() as u32;
            let (lo, hi) = q.p.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(a, b), p| (a.min(*p), b.max(*p)));
            for y in (lo.y - 0.01).floor() as i32..=(hi.y + 0.01).floor() as i32 { for z in (lo.z - 0.01).floor() as i32..=(hi.z + 0.01).floor() as i32 { for x in (lo.x - 0.01).floor() as i32..=(hi.x + 0.01).floor() as i32 { self.at.entry((x, y, z)).or_default().push(k); } } }
            self.q.push(q); }
    }
    fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3], n: Vec3, skin: u32) {
        let k = self.tri.len() as u32; let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in (lo.y - 0.01).floor() as i32..=(hi.y + 0.01).floor() as i32 { for z in (lo.z - 0.01).floor() as i32..=(hi.z + 0.01).floor() as i32 { for x in (lo.x - 0.01).floor() as i32..=(hi.x + 0.01).floor() as i32 { self.near.entry((x, y, z)).or_default().push(k); } } }
        self.tri.push(Tri { p, uv, n, skin });
    }
    fn rig(&mut self, r: &Rig, f: &Frame, at: Affine3A, skin: u32) {
        for t in r.idx.chunks_exact(3).chain(r.open.chunks_exact(3)) { let v = [0, 1, 2].map(|i| &r.verts[t[i] as usize]); let p = v.map(|v| (at * f.bones[v.bone as usize]).transform_point3(v.p)); let n = (at * f.bones[v[0].bone as usize]).transform_vector3(v[0].n); self.tri(p, v.map(|v| v.uv), n.normalize_or(Vec3::Y), skin); }
    }
    fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, skin: u32) {
        let d = (b - a).normalize_or(Vec3::X); let r = d.cross(Vec3::Y).normalize_or(Vec3::X) * w * 0.5; let u = Vec3::Y * h * 0.5;
        let c = |e: Vec3, s: f32, t: f32| e + r * s + u * t;
        for (s0, t0, s1, t1, n) in [(-1.0, -1.0, 1.0, -1.0, -Vec3::Y), (1.0, -1.0, 1.0, 1.0, r.normalize()), (1.0, 1.0, -1.0, 1.0, Vec3::Y), (-1.0, 1.0, -1.0, -1.0, -r.normalize())] { let q = [c(a, s0, t0), c(b, s0, t0), c(b, s1, t1), c(a, s1, t1)]; let uv = Vec2::splat(0.5); self.tri([q[0], q[1], q[2]], [uv; 3], n, skin); self.tri([q[0], q[2], q[3]], [uv; 3], n, skin); }
    }
}
struct Hit { t: f32, n: Vec3, c: Vec3, glow: f32, clear: f32 }
fn lin(c: [u8; 4]) -> Vec3 { Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32).map(|v| (v / 255.0).powf(2.2)) }
fn sample(layer: u16, u: f32, v: f32) -> [u8; 4] { tex::all()[layer as usize].get(((u - u.floor()) * 32.0) as i32 & 31, ((v - v.floor()) * 32.0) as i32 & 31) }
fn trace(w: &World, o: Vec3, d: Vec3, far: f32, bx: &mut Vec<[f32; 6]>) -> Option<Hit> {
    let ft = fast(); let mut p = [o.x.floor() as i32, o.y.floor() as i32, o.z.floor() as i32]; let (dd, oo) = ([d.x, d.y, d.z], [o.x, o.y, o.z]);
    let step = dd.map(|v| if v > 0.0 { 1 } else { -1 }); let inv = dd.map(|v| if v.abs() < 1e-9 { 1e9 } else { 1.0 / v }); let mut next = [0.0f32; 3];
    for i in 0..3 { let e = if dd[i] > 0.0 { p[i] as f32 + 1.0 } else { p[i] as f32 }; next[i] = (e - oo[i]) * inv[i]; if next[i] < 0.0 { next[i] = 1e9 } }
    for _ in 0..500 {
        let s = w.get(p[0], p[1], p[2]); let mut best: Option<Hit> = None;
        if s != AIR { let q = &ft[id(s) as usize]; let base = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
            if matches!(q.kind, Kind::Plant | Kind::Crop) { for (a, b) in [(Vec3::new(0.05, 0.0, 0.05), Vec3::new(0.95, 0.0, 0.95)), (Vec3::new(0.95, 0.0, 0.05), Vec3::new(0.05, 0.0, 0.95))] { let (a, e) = (base + a, b - a); let n = e.cross(Vec3::Y).normalize(); let k = d.dot(n); if k.abs() < 1e-5 { continue } let tt = (a - o).dot(n) / k; let h = o + d * tt - a; let (u, v) = (h.dot(e) / e.dot(e), h.y); if tt > 1e-3 && (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) { let c = sample(q.layers[1], u, 1.0 - v); if c[3] > 40 { best = Some(Hit { t: tt, n: Vec3::Y, c: lin(c), glow: 1.0, clear: 0.0 }) } } } }
            else if q.kind != Kind::Model {
                let m = meta(s) & 31; let near = |k: usize| w.get(p[0] + DIR[k].0, p[1], p[2] + DIR[k].1);
                let c = if matches!(q.kind, Kind::Mat | Kind::Glass) { if (3..11).contains(&m) { stair_form(s, near) } else if matches!(m, 15 | 16 | 20) { (0..4).fold(0u8, |a, k| a | (joins(s, near(k)) as u8) << k) } else { 0 } } else { 0 };
                boxes(s, c, bx); if q.kind == Kind::Liquid { bx.push([0.0, 0.0, 0.0, 1.0, 0.9, 1.0]) }
                for b in bx.iter() { let (mut t0, mut t1, mut ax, mut sg, mut miss) = (-1e9f32, 1e9f32, 0usize, 1.0f32, false);
                    for i in 0..3 { let (lo, hi) = (p[i] as f32 + b[i], p[i] as f32 + b[i + 3]); if dd[i].abs() < 1e-9 { if oo[i] < lo || oo[i] > hi { miss = true } continue } let (mut a, mut c) = ((lo - oo[i]) * inv[i], (hi - oo[i]) * inv[i]); let mut s = -1.0; if a > c { std::mem::swap(&mut a, &mut c); s = 1.0 } if a > t0 { (t0, ax, sg) = (a, i, s) } t1 = t1.min(c); }
                    if miss || t0 > t1 || t0 < 1e-3 || best.as_ref().is_some_and(|b| t0 >= b.t) { continue }
                    let l = o + d * t0 - base; let (u, v, f) = match ax { 0 => (if sg > 0.0 { 1.0 - l.z } else { l.z }, 1.0 - l.y, 1), 2 => (if sg > 0.0 { l.x } else { 1.0 - l.x }, 1.0 - l.y, 1), _ => (l.x, l.z, if sg > 0.0 { 0 } else { 2 }) };
                    let up = q.kind == Kind::Door && meta(s) & 8 != 0; let c = sample(q.layers[if up { 0 } else { f }], u, v); if c[3] < 40 && q.kind != Kind::Liquid { continue }
                    let see = q.kind == Kind::Glass && q.flags & f::CUT == 0; let mut n = Vec3::ZERO; n[ax] = sg;
                    best = Some(Hit { t: t0, n, c: lin(c), glow: if q.flags & f::GLOW != 0 && (c[3] == tex::GLOW || matches!(id(s), LAMP | LAMP_WARM | LAMP_TUBE | EMBER | MAGMA | LAVA)) || c[3] == tex::GLOW { 1.0 } else { 0.0 }, clear: if see { 1.0 - (c[3] as f32 / 255.0).clamp(0.12, 1.0) } else { 0.0 } }); } } }
        if let Some(v) = w.at.get(&(p[0], p[1], p[2])) { for k in v { let q = &w.q[*k as usize]; let n = q.n.normalize_or(Vec3::Y); let e = d.dot(n); if e.abs() < 1e-6 { continue } let tt = (q.p[0] - o).dot(n) / e; if tt < 1e-3 || best.as_ref().is_some_and(|b| tt >= b.t) { continue } let r = o + d * tt - q.p[1]; let (a, b) = (q.p[2] - q.p[1], q.p[0] - q.p[1]); let (u, v) = (r.dot(a) / a.dot(a).max(1e-9), r.dot(b) / b.dot(b).max(1e-9)); if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) { continue } let uv = q.uv[1] + (q.uv[2] - q.uv[1]) * u + (q.uv[0] - q.uv[1]) * v; let c = sample(q.layer, uv.x, uv.y); if c[3] < 40 { continue } best = Some(Hit { t: tt, n: if e > 0.0 { -n } else { n }, c: lin(c) * Vec3::new(q.tint[0] as f32, q.tint[1] as f32, q.tint[2] as f32) / 255.0, glow: if q.flags & props::Q_GLOW != 0 { 1.0 } else { 0.0 }, clear: if q.flags & props::Q_BLEND != 0 { 0.5 } else { 0.0 } }); } }
        for k in w.near.get(&(p[0], p[1], p[2])).into_iter().flatten() { let q = &w.tri[*k as usize]; let (e1, e2) = (q.p[1] - q.p[0], q.p[2] - q.p[0]); let h = d.cross(e2); let a = e1.dot(h); if a.abs() < 1e-10 { continue } let s = o - q.p[0]; let u = s.dot(h) / a; let c = s.cross(e1); let v = d.dot(c) / a; if u < 0.0 || v < 0.0 || u + v > 1.0 { continue } let tt = e2.dot(c) / a; if tt < 1e-3 || best.as_ref().is_some_and(|b| tt >= b.t) { continue }
            let uv = q.uv[0] * (1.0 - u - v) + q.uv[1] * u + q.uv[2] * v; let (sw, sh, px) = &w.skin[q.skin as usize]; let c = px[(((uv.y * *sh as f32) as i32).clamp(0, sh - 1) * sw + ((uv.x * *sw as f32) as i32).clamp(0, sw - 1)) as usize]; if c[3] < 40 { continue }
            best = Some(Hit { t: tt, n: if q.n.dot(d) > 0.0 { -q.n } else { q.n }, c: lin(c), glow: if c[3] < 254 { (254 - c[3]) as f32 / 126.0 } else { 0.0 }, clear: 0.0 }); }
        let leave = next[0].min(next[1]).min(next[2]); if let Some(b) = best { if b.t <= leave + 1e-3 { return Some(b) } }
        let i = if next[0] < next[1] { if next[0] < next[2] { 0 } else { 2 } } else if next[1] < next[2] { 1 } else { 2 };
        if next[i] > far || (step[i] < 0 && p[i] < -1) || (step[i] > 0 && p[i] > [NX, w.h, NX][i]) { return None }
        p[i] += step[i]; next[i] = ((if step[i] > 0 { p[i] as f32 + 1.0 } else { p[i] as f32 }) - oo[i]) * inv[i];
    }
    None
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let is_kuro = a[0] == "kuro";
    let opt = |k: &str| a.iter().find_map(|s| s.strip_prefix(&format!("{k}=")).map(|s| s.to_string())); let num = |k: &str, d: f32| opt(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let h = mill::numbers::house(is_kuro as u8);
    let o = Order { arch: if is_kuro { 301 } else { 299 }, culture: if is_kuro { KURO } else { METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = Rng::new(5); let s = style_as(o.culture, 2, 0, 3); let mut k = Work::new(&o, &s, h.w, h.d, &mut r); mill::draw(&mut k, h); let c = &k.c;
    let hh = UP + c.h; let mut w = World { h: hh, b: vec![AIR; (NX * NX * hh) as usize], q: vec![], at: HashMap::new(), tri: vec![], near: HashMap::new(), skin: vec![], light: vec![], cols: vec![] };
    for z in 0..NX { for x in 0..NX { for y in 0..=UP { w.put(x, y, z, if y < UP { STONE } else if z < EZ { if z >= EZ - 7 { ASPHALT } else { PAVER } } else { PAVER_DARK }) } } }
    for y in -c.below..c.h { for z in 0..c.d { for x in 0..c.w { let s = c.get(x, y, z); if s != KEEP { w.put(EX + x, UP + y, EZ + z, s) } } } }
    // light, by whoever does it in the world
    let v: Vec<ColRef> = (0..16).map(|i| { let (cx, cz) = (i % 4 - 1, i / 4 - 1); let mut q = Column::empty(cx, cz); for z in 0..32 { for x in 0..32 { let (wx, wz) = (cx * 32 + x, cz * 32 + z); if (0..NX).contains(&wx) && (0..NX).contains(&wz) { for y in 0..hh { let s = w.get(wx, y, wz); if s != AIR { q.set(x, y, z, known(s)) } } } else { for y in 0..=UP { q.set(x, y, z, STONE) } } } } q.rebuild_top(); Arc::new(parking(q)) }).collect();
    let mut sc = Default::default();
    for i in 0..4 { let l = bloom_core::world::light::solve(&std::array::from_fn(|k| v[(i / 2 + k / 3) * 4 + i % 2 + k % 3].clone()), &mut sc); w.light.extend(l) }
    w.cols = v;
    if let Some(l) = opt("levels") {
        for y in l.split(',').filter_map(|v| v.parse::<i32>().ok()) { println!("feet {y}: lamps | sky"); for z in 0..c.d { let f = |k: usize| (0..c.w).map(|x| { let s = c.get(x, y, z); if s != KEEP && full_opaque(s) { return '#' } let v = w.cell(EX + x, UP + y, EZ + z); let v = if k == 0 { v[0].max(v[1]).max(v[2]) } else { v[3] }; let v = (v * 15.0).round() as u32; if v == 0 { '.' } else { char::from_digit(v, 16).unwrap() } }).collect::<String>(); println!("z{z:02} {} | {}", f(0), f(1)); } }
        return;
    }
    let org = Vec3::new(EX as f32, UP as f32, EZ as f32);
    for q in &c.props { w.quads(&props::model(q.kind, q.culture, q.tier, q.seed, q.fill), org + Vec3::from(q.pos), Quat::from_rotation_y(q.yaw)) }
    for m in &c.movers { let (off, t) = m.pose(num("t", 7.0), 4.0, 10.0); w.quads(&m.quads(), org + Vec3::from(m.at) + off, t) }
    for y in -c.below..c.h { for z in 0..c.d { for x in 0..c.w { let s = c.get(x, y, z); if s != KEEP && fast()[id(s) as usize].kind == Kind::Model { w.quads(&props::station(id(s), (meta(s) >> 2) as u8, 7), org + Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5), Quat::from_rotation_y(-((meta(s) & 3) as f32) * std::f32::consts::FRAC_PI_2)) } } } }
    // ---- the ways, and who is on them
    let plain = |c: [u8; 3]| (1, 1, vec![[c[0], c[1], c[2], 255]]);
    w.skin.push(plain([70, 62, 58])); w.skin.push(plain([120, 70, 36]));
    if num("rigs", 1.0) > 0.5 {
        let house = is_kuro as u8; let dir = "/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/"; let names = ["nan_worn", "basic_worn", "fem_worn", "nan_grey", "misc", "basic", "fem", "nan"];
        let dolls: Vec<Doll> = names.iter().filter_map(|n| Doll::load(&format!("{dir}{n}.doll"))).collect();
        let mk = station::by_id("hanger").unwrap(); let sp = Spec { variant: 1, long: 1.0, house }; let hr = mk.rig(&sp); let hs = w.skin.len() as u32; w.skin.push((hr.w, hr.h, hr.px.clone()));
        let ds: Vec<u32> = dolls.iter().map(|d| { let r = d.rig(&d.figure.pose(&Default::default(), 0.0), None); w.skin.push((r.w, r.h, r.px.clone())); w.skin.len() as u32 - 1 }).collect();
        let mut seat = |w: &mut World, at: Affine3A, n: usize| { let who = n % (dolls.len() + 3); let some = who < dolls.len(); let d = &dolls[who % dolls.len()]; let j = Job { option: !some as u8, seed: n as u64, has: 63, tall: d.figure.build.tall, grade: 3, awake: true, cruel: 0.5, fight: 0.5, much: 0.0, ..Default::default() }; let sco = (mk.score)(&hr, &sp, &j); let t = 3.0 + n as f32 * 1.7; let now = Now { clock: t, run: t * 0.3, rate: 1.0, t: Some(t), awake: 1.0, seed: n as u32, ..Default::default() }; let mut p = hr.still(); (p.now, p.rate) = (t, 1.0); (mk.habit)(&hr, &sp, &mut p, &now); sco.pose(&mut p, t % 50.0); let mut b = vec![Body::default()]; let mut f = hr.solve(&p, &b); for _ in 0..3 { b = sco.held(&hr, &p, &f, &b, t % 50.0).iter().map(|q| d.figure.pose(q, t)).collect(); f = hr.solve(&p, &b); }
            w.rig(&hr, &f, at, hs); if some { let r = d.rig(&b[0], None); let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() }; w.rig(&r, &one, at, ds[who]) } };
        let shift = num("s", 0.0);
        let lay = mill::layout(house);
        let e: Vec<f32> = opt("at").unwrap_or("16,2.6,-8".into()).split(',').map(|v| v.parse().unwrap()).collect(); let eye0 = Vec3::new(e[0], e[1], e[2]); let far = num("near", 40.0);
        let hues = [[150u8, 60, 40], [60, 120, 160], [190, 170, 60], [90, 150, 70], [170, 90, 170], [220, 220, 220], [220, 140, 60], [120, 120, 120], [120, 120, 120]];
        let first = w.skin.len() as u32; for c in hues { w.skin.push(plain(c)); }
        use bloom_mill::line::{self, Way}; let only = opt("ways"); let mut holds: Option<Vec<Vec<line::Hold>>> = None;
        // ---- the ways as the game draws them
        if num("real", 1.0) > 0.5 {
            use bloom_mill::{ride::Net, ways, flow::Kind};
            let g = bloom_mill::plan::graph(house, &|id| lay.long(id));
            let net = Net::new(&g, &|id| lay.way(id).filter(|c| c.drawn).map(|c| c.track.clone()));
            let solid = |p: Vec3| { let s = c.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32); if s == KEEP { p.y < 0.0 } else { s != AIR && full_opaque(s) } };
            for (name, v) in ways::groups(&net) {
                let v: Vec<u8> = v.into_iter().filter(|t| lay.way(&net.way(*t).id).is_some_and(|c| c.drawn) && only.as_ref().is_none_or(|o| o.split(',').any(|o| net.way(*t).id.starts_with(o)))).collect();
                if v.is_empty() || !v.iter().any(|t| net.way(*t).track.near(eye0).1 < far) { continue }
                let rows = ways::rows(&net, &v, house, &solid); let r = &rows.rig; let _ = name;
                let sk = w.skin.len() as u32; w.skin.push((r.w, r.h, r.px.clone())); let one = r.solve(&r.still(), &[]); w.rig(r, &one, Affine3A::from_translation(org), sk);
            }
            let disc = ways::carrier(ways::Carrier::Disc, &Spec { variant: 0, house, long: 1.0 }); let dsk = w.skin.len() as u32; w.skin.push((disc.w, disc.h, disc.px.clone()));
            let mut n = 0usize;
            let stood = |w: &mut World, at: Affine3A, n: usize| { let d = &dolls[n % dolls.len()]; let b = d.figure.pose(&Default::default(), 0.0); let r = d.rig(&b, None); let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() }; let mut at = at; at.translation += Into::<glam::Vec3A>::into(org);
                let f = disc.solve(&disc.still(), &[]); w.rig(&disc, &f, at, dsk); w.rig(&r, &one, at, ds[n % dolls.len()]); };
            if num("row", 1.0) > 0.5 { for q in lay.ways.iter().filter(|q| q.kind == Kind::Plate) {
                let t = &q.track; let k = (t.long() / 4.2) as i32; for i in 0..k { let (at, way) = t.at((i as f32 + 0.6) * 4.2); if at.distance(eye0) > far { continue } let yaw = (-way.x).atan2(-way.z); stood(&mut w, Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), at), n); n += 1; } }
                for m in lay.machines.iter().filter(|m| matches!(m.make, "porter" | "magpie" | "rattle" | "locks")) { stood(&mut w, m.at * Affine3A::from_translation(Vec3::new(0.0, 0.14, -0.55)), n); n += 1; } }
        }
        for q in &lay.ways { use bloom_mill::flow::Kind;
            if only.as_ref().is_some_and(|o| !o.split(',').any(|o| q.id.starts_with(o))) { continue }
            let t = &q.track; let near = (0..=(t.long() / 2.0) as i32).any(|i| t.at(i as f32 * 2.0).0.distance(eye0) < far); if !near { continue }
            if !q.drawn || num("real", 1.0) > 0.5 { continue }
            if num("lines", 0.0) > 0.5 { let hs2 = holds.get_or_insert_with(|| mill::cut::holds(lay, c)); let i = lay.ways.iter().position(|w| w.id == q.id).unwrap(); let r = line::build_on(t, Way::from(q.kind), house, &hs2[i]); let sk = w.skin.len() as u32; w.skin.push((r.w, r.h, r.px.clone())); let one = r.solve(&r.still(), &[]); w.rig(&r, &one, Affine3A::from_translation(org), sk); }
            else { let n = (t.long() / 0.5).ceil() as i32; let k = q.kind as u32; for i in 0..n { let (a, b) = (t.at(t.long() * i as f32 / n as f32).0, t.at(t.long() * (i + 1) as f32 / n as f32).0); let (wd, hi) = match q.kind { Kind::Rail => (0.17, 0.2), Kind::Belt => (0.9, 0.12), Kind::Chute => (0.7, 0.2), Kind::Lift => (0.7, 0.1), _ => (0.22, 0.12) }; w.beam(org + a, org + b, wd, hi, first + k); } }
            if num("folk", 1.0) > 0.5 && q.kind == Kind::Rail && !q.id.starts_with("in.") && !q.id.starts_with("out.") { let gap = if q.id == "up" { 5.5 } else if q.id.starts_with("loop") { 6.5 } else { 4.2 }; let k = (t.long() / gap) as i32; for i in 0..k { let s = (i as f32 + 0.5) * gap + shift; let mut m = t.frame(s); if Vec3::from(m.translation).distance(eye0) > far.min(34.0) { continue } m.translation += Into::<glam::Vec3A>::into(org); let n = if q.id == "up" { 8 + 11 * i as usize } else { (i as usize * 7 + q.id.len() * 3 + i as usize / 5) % 1000 }; seat(&mut w, m, n); } }
        }
        if let Some((r0, out, stops)) = h.cage() { let y = num("cage", stops[1] as f32 + 1.0); let open = num("open", 1.0); let mid = ((r0.0 + r0.2 + 1) as f32 * 0.5, (r0.1 + r0.3 + 1) as f32 * 0.5);
            for (rig, at) in [(bloom_mill::cage::cage(house), y), (bloom_mill::cage::gallows(house, 53.0), stops[0] as f32 + 6.6)] { let sk = w.skin.len() as u32; w.skin.push((rig.w, rig.h, rig.px.clone())); let mut f = rig.solve(&rig.still(), &[]);
                for (n, s) in [("gate.l", 1.0f32), ("gate.r", -1.0)] { if let Some(b) = rig.has(n) { f.bones[b as usize] = f.bones[b as usize] * Affine3A::from_rotation_y((82.0 * open * s).to_radians()); } }
                let mut a = mill::numbers::stands(mid, at, out); a.translation += Into::<glam::Vec3A>::into(org); w.rig(&rig, &f, a, sk); } }
        if num("grown", 1.0) > 0.5 { for (i, q) in mill::growth::storeys(house).iter().enumerate() {
            let r = bloom_mill::growth::storey(q, house, 40 + i as u64); let sk = w.skin.len() as u32; w.skin.push((r.w, r.h, r.px.clone())); let one = r.solve(&r.still(), &[]); eprintln!("storey {i}: {} columns {} ribs {} spines {} pipes {} cords, {} triangles, {} by {}", q.columns.len(), q.ribs.len(), q.spines.len(), q.pipes.len(), q.cords.len(), r.idx.len() / 3, r.w, r.h); w.rig(&r, &one, Affine3A::from_translation(org), sk); } }
        if num("machines", 1.0) > 0.5 { for m in &lay.machines { let Some(mk) = station::by_id(m.make) else { continue }; if Vec3::from(m.at.translation).distance(eye0) > far + 6.0 { continue }
            let r = mk.rig(&m.spec); let sk = w.skin.len() as u32; w.skin.push((r.w, r.h, r.px.clone())); let mut p = r.still(); let t = num("t", 7.0); (p.now, p.rate) = (t, 1.0); (mk.habit)(&r, &m.spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: None, awake: 1.0, ..Default::default() }); let f = r.solve(&p, &[]); let mut at = m.at; at.translation += Into::<glam::Vec3A>::into(org); w.rig(&r, &f, at, sk); } }
        let _ = (&ds, hs);
    }
    // ---- look
    let (iw, ih) = opt("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((960usize, 600usize));
    let e: Vec<f32> = opt("at").unwrap_or("16,2.6,-8".into()).split(',').map(|v| v.parse().unwrap()).collect(); let eye = org + Vec3::new(e[0], e[1], e[2]);
    // yaw 0 looks south (into the house), 90 west
    let (yaw, pitch) = (num("yaw", 0.0).to_radians(), num("pitch", 0.0).to_radians()); let fwd = Vec3::new(-yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()); let right = fwd.cross(Vec3::Y).normalize(); let up = right.cross(fwd); let tf = (num("fov", 72.0).to_radians() * 0.5).tan(); let asp = iw as f32 / ih as f32;
    let hour = num("hour", 12.0); let day = ((hour - 12.0) / 12.0 * std::f32::consts::PI).cos(); let light = (day * 2.0 + 0.4).clamp(0.0, 1.0); let sun = Vec3::new(-((hour - 12.0) / 12.0 * std::f32::consts::PI).sin(), day.max(0.12), -0.5).normalize();
    let amb = Vec3::new(0.012, 0.014, 0.03).lerp(Vec3::new(0.34, 0.40, 0.50), light); let smog = Vec3::new(0.05, 0.03, 0.022).lerp(Vec3::new(0.62, 0.52, 0.42), light); let zen = Vec3::new(0.01, 0.012, 0.03).lerp(Vec3::new(0.30, 0.42, 0.60), light);
    let fog = num("fog", 0.012); let hue = Vec3::new(0.085, 0.036, 0.012) * num("fume", 1.0); let ex = num("exp", 1.35); let inside = e[1] < 0.0 || opt("in").is_some();
    let mut px = vec![0u8; iw * ih * 3]; let next = AtomicUsize::new(0); let rows: Vec<Mutex<&mut [u8]>> = px.chunks_mut(iw * 3).map(Mutex::new).collect(); let w = &w;
    std::thread::scope(|sc| { for _ in 0..4 { sc.spawn(|| { let mut bx = vec![]; loop { let y = next.fetch_add(1, Ordering::Relaxed); if y >= ih { return } let mut line = rows[y].lock().unwrap(); for x in 0..iw {
        let (u, v) = ((x as f32 + 0.5) / iw as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / ih as f32 * 2.0); let d = (fwd + right * u * tf * asp + up * v * tf).normalize(); let (mut c, mut left, mut o, mut gone) = (Vec3::ZERO, 1.0f32, eye, 0.0f32);
        for _ in 0..5 { let Some(q) = trace(w, o, d, 260.0, &mut bx) else { let sky = smog.lerp(zen, d.y.max(0.0).powf(0.6)); c += (if inside { hue } else { sky }) * left; break }; gone += q.t; let p = o + d * q.t; let l = w.lit(p + q.n * 0.5); let n2 = q.n * q.n; let face = n2.x * 0.74 + n2.z * 0.87 + n2.y * if q.n.y > 0.0 { 1.0 } else { 0.52 }; let s = l[3] * l[3] * 0.6 + l[3] * 0.4; let lamp = Vec3::new(l[0], l[1], l[2]).map(|v| v / (3.4 - 2.4 * v)) * (0.74 + 0.26 * face) / (1.0 + amb.dot(Vec3::ONE) * s * 1.9);
            let direct = if l[3] > 0.7 && light > 0.0 && q.n.dot(sun) > 0.0 { let mut b2 = vec![]; if trace(w, p + q.n * 0.02, sun, 120.0, &mut b2).is_none() { Vec3::new(1.1, 0.9, 0.66) * q.n.dot(sun) * light } else { Vec3::ZERO } } else { Vec3::ZERO };
            let lt = amb * face * s + lamp * 1.05 + Vec3::new(0.0095, 0.0098, 0.0115) * face + direct; let mut col = q.c * (lt + q.glow * 2.0); let k = 1.0 - (-gone * fog).exp(); col = col.lerp(if inside { hue } else { smog }, k); c += col * left * (1.0 - q.clear); left *= q.clear; if left < 0.04 { break } o = p + d * 0.002; }
        for i in 0..3 { let v = c[i] * ex; let v = (v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14); line[x * 3 + i] = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8 } } } }); } });
    drop(rows); let mut f = format!("P6 {iw} {ih} 255\n").into_bytes(); f.extend(px); std::fs::write(&a[1], f).unwrap(); eprintln!("{} triangles", w.tri.len());
    let _ = Mat3::IDENTITY;
}
fn parking(q: Column) -> parking_lot::RwLock<Column> { parking_lot::RwLock::new(q) }
