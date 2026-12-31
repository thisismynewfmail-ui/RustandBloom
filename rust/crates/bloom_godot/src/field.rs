//! Light that has hold of somebody, on the screen: the field over a display stand (`life/stand.rs`), the ring of signs it comes out of, what is round
//! their wrists and ankles, and the threads that go down from there to the plate.
//!
//! The plate itself is furniture and is built into the ground like any other. What stands over it is drawn here, all of a kind at a time, by one shader
//! (`godot/shaders/field.gdshader`). The cuffs are where the wrists are, wherever whoever hangs there has got them to by pulling: so people are drawn
//! first, and this comes after them. A thread hangs between its stud and its cuff as a chain does (`iron.rs`), only that it weighs next to nothing: it is
//! worked out point by point, once a frame, trails after whatever moves, and decides nothing.

use crate::blaze::{shape, Flock};
use crate::cast::Cast;
use crate::conv;
use bloom_core::body::skeleton::B;
use bloom_core::life::stand::{colour, starts_at, Standing, PLATE};
use bloom_core::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use godot::classes::light_3d::Param;
use godot::classes::{Mesh, Node3D, OmniLight3D, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::FxHashMap;

/// How far off one sees anything of it, and how many are lit by an own lamp at a time.
const FAR: f32 = 70.0;
const LAMPS: usize = 6;
/// So many of each at the most.
const MOST: usize = 96;
/// Points of a thread.
const KNOTS: usize = 9;

/// One thread, from the stud to the cuff.
#[derive(Clone, Copy)]
struct Thread {
    p: [Vec3; KNOTS],
    was: [Vec3; KNOTS],
}
impl Thread {
    fn between(a: Vec3, b: Vec3) -> Thread {
        let p = std::array::from_fn(|i| a.lerp(b, i as f32 / (KNOTS - 1) as f32));
        Thread { p, was: p }
    }
    fn step(&mut self, a: Vec3, b: Vec3, dt: f32, clock: f32, seed: f32) {
        // (whoever has been set down somewhere else takes it along)
        if self.p[0].distance(a) > 1.5 || self.p[KNOTS - 1].distance(b) > 1.5 { *self = Thread::between(a, b) }
        let n = 3;
        let h = (dt / n as f32).min(0.012);
        let long = a.distance(b) * 1.10 / (KNOTS - 1) as f32;
        for _ in 0..n {
            for i in 1..KNOTS - 1 {
                let v = (self.p[i] - self.was[i]) * 0.965;
                self.was[i] = self.p[i];
                // it stands up by itself like something under water, and there is a slow stream
                let sway = Vec3::new((clock * 1.3 + seed * 40.0 + i as f32 * 0.7).sin(), 0.35, (clock * 1.1 + seed * 71.0 + i as f32 * 0.9).cos()) * 1.1;
                self.p[i] += v + sway * h * h;
            }
            (self.p[0], self.p[KNOTS - 1]) = (a, b);
            for _ in 0..5 {
                for i in 0..KNOTS - 1 {
                    let d = self.p[i + 1] - self.p[i];
                    let l = d.length().max(1e-4);
                    let c = d * ((l - long) / l) * if l > long { 0.5 } else { 0.08 };
                    if i > 0 { self.p[i] += c }
                    if i + 1 < KNOTS - 1 { self.p[i + 1] -= c }
                }
                (self.p[0], self.p[KNOTS - 1]) = (a, b);
            }
        }
    }
}

struct Nodes {
    shells: Flock,
    rings: Flock,
    cuffs: Flock,
    threads: Flock,
    mat: Gd<ShaderMaterial>,
    lamps: Vec<Gd<OmniLight3D>>,
}

/// Where one of the four is, which way the arm in it goes, and how wide it has to be.
#[derive(Clone, Copy)]
struct Cuff {
    at: Vec3,
    up: Vec3,
    r: f32,
}

/// Something that holds somebody by light: where it comes from, and how it burns.
#[derive(Clone, Debug)]
pub struct Field {
    /// a number that stays the same
    pub key: u32,
    /// the middle of the plate, on top of it, and how it is turned
    pub at: Vec3,
    pub yaw: f32,
    pub who: u32,
    pub hue: f32,
    pub glow: f32,
    pub beam: bool,
    /// how high the field goes
    pub high: f32,
}
impl From<&Standing> for Field {
    fn from(s: &Standing) -> Field {
        Field { key: s.prop, at: Vec3::from(s.at) + Vec3::Y * PLATE, yaw: s.yaw + starts_at(s.prop).to_radians(), who: s.who, hue: s.set.hue, glow: s.set.glow, beam: s.set.beam, high: s.up + 2.3 }
    }
}

#[derive(Default)]
pub struct Fields {
    nodes: Option<Nodes>,
    all: Vec<Field>,
    /// how far each has come on, 0 .. 1: it does not go on and off like a lamp
    lit: FxHashMap<u32, f32>,
    threads: FxHashMap<u32, [Thread; 4]>,
    /// how hard somebody pulled at each cuff lately
    tug: FxHashMap<u32, [f32; 2]>,
    clock: f32,
}

/// A tube round the y axis, from 0 to 1, one wide: so many sides to it.
fn tube(sides: usize) -> Gd<Mesh> {
    let (mut p, mut n, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    for i in 0..=sides {
        let u = i as f32 / sides as f32;
        let a = u * std::f32::consts::TAU;
        for y in [0.0, 1.0] {
            p.push(Vec3::new(a.cos(), y, a.sin()));
            n.push(Vec3::new(a.cos(), 0.0, a.sin()));
            uv.push(Vec2::new(u, y));
        }
        if i < sides { let k = 2 * i as i32; ix.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]) }
    }
    let c = vec![[1.0; 3]; p.len()];
    shape(p, n, uv, c, ix)
}
/// A flat one, two metres each way, that looks up.
fn sheet() -> Gd<Mesh> {
    let p = vec![Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 1.0), Vec3::new(-1.0, 0.0, 1.0)];
    let uv = p.iter().map(|q| Vec2::new(q.x * 0.5 + 0.5, q.z * 0.5 + 0.5)).collect();
    shape(p, vec![Vec3::Y; 4], uv, vec![[1.0; 3]; 4], vec![0, 1, 2, 0, 2, 3])
}
/// A hoop round the y axis, one wide to the middle of what it is made of.
fn hoop(thick: f32) -> Gd<Mesh> {
    const ROUND: usize = 18;
    const SIDES: usize = 5;
    let (mut p, mut n, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    for i in 0..=ROUND {
        let a = i as f32 / ROUND as f32 * std::f32::consts::TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        for j in 0..=SIDES {
            let b = j as f32 / SIDES as f32 * std::f32::consts::TAU;
            let q = out * b.cos() + Vec3::Y * b.sin();
            p.push(out + q * Vec3::new(1.0, 1.9, 1.0) * thick);
            n.push(q);
            uv.push(Vec2::new(i as f32 / ROUND as f32, j as f32 / SIDES as f32));
            if i < ROUND && j < SIDES { let (k, w) = ((i * (SIDES + 1) + j) as i32, SIDES as i32 + 1); ix.extend([k, k + 1, k + w, k + 1, k + w + 1, k + w]) }
        }
    }
    let c = vec![[1.0; 3]; p.len()];
    shape(p, n, uv, c, ix)
}

impl Nodes {
    fn new(on: &mut Gd<Node3D>) -> Nodes {
        let mat = crate::kept::materials("field", || vec![crate::world::shader("res://shaders/field.gdshader")])[0].clone();
        let lamps = (0..LAMPS).map(|_| {
            let mut l = OmniLight3D::new_alloc();
            l.set_visible(false);
            l.set_param(Param::SPECULAR, 0.1);
            l.set_param(Param::ATTENUATION, 1.1);
            on.add_child(&l);
            l
        }).collect();
        Nodes { shells: Flock::new(on, &tube(28), &mat, 2 * MOST), rings: Flock::new(on, &sheet(), &mat, MOST), cuffs: Flock::new(on, &hoop(0.13), &mat, 4 * MOST), threads: Flock::new(on, &tube(5), &mat, 4 * MOST * (KNOTS - 1)), mat, lamps }
    }
}

/// The basis that stands along `y`, and how wide.
fn along(y: Vec3, wide: f32) -> [Vec3; 3] {
    let l = y.length().max(1e-5);
    let u = y / l;
    let x = u.any_orthonormal_vector();
    [x * wide, y, x.cross(u) * wide]
}

impl Fields {
    pub fn hear(&mut self, v: Vec<Field>) {
        self.all = v;
    }
    pub fn count(&self) -> usize {
        self.all.len()
    }
    /// Once a frame, after people have been drawn: their wrists are where they have got them to.
    pub fn show(&mut self, dt: f32, cam: Vec3, cast: &Cast, on: &mut Gd<Node3D>) {
        self.clock += dt;
        if self.all.is_empty() && self.nodes.is_none() { return }
        let nodes = self.nodes.get_or_insert_with(|| Nodes::new(on));
        nodes.mat.set_shader_parameter("clock", &(self.clock % 3600.0).to_variant());
        let mut near: Vec<(f32, &Field)> = self.all.iter().map(|f| (f.at.distance(cam), f)).filter(|q| q.0 < FAR).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MOST);
        for f in &self.all {
            let k = self.lit.entry(f.key).or_insert(0.0);
            let to = (f.who != 0) as u8 as f32;
            *k += (to - *k).clamp(-dt * 1.6, dt * 1.2);
        }
        let all = &self.all;
        self.lit.retain(|k, _| all.iter().any(|f| f.key == *k));
        let cuffs: Vec<(usize, [Option<Cuff>; 4])> = near.iter().enumerate().filter(|(_, q)| q.1.who != 0).map(|(i, q)| {
            // (as thick as that arm is with whatever they have on it: `cast::rounds_at` says so for a chain as well)
            let l = cast.limbs(q.1.who);
            (i, [(8, 0.80), (12, 0.80), (10, 0.88), (14, 0.88)].map(|(k, at)| l.get(k).filter(|r| r.r > 0.0).map(|r| Cuff { at: r.a.lerp(r.b, at), up: (r.a - r.b).normalize_or(Vec3::Y), r: r.r * 1.16 + 0.012 })))
        }).collect();
        // ---- the threads go after them
        let clock = self.clock;
        for (i, c) in &cuffs {
            let (far, f) = near[*i];
            if far > 26.0 { continue }
            let stud = |k: usize| { let a = f.yaw + [0.75f32, 0.25, 0.60, 0.40][k] * std::f32::consts::TAU; f.at + Vec3::new(a.sin() * 0.44, -0.02, a.cos() * 0.44) };
            let t = self.threads.entry(f.key).or_insert_with(|| std::array::from_fn(|k| Thread::between(stud(k), c[k].map_or(f.at, |m| m.at))));
            for k in 0..4 {
                let Some(m) = c[k] else { continue };
                t[k].step(stud(k), m.at - m.up * m.r, dt.max(1e-3), clock, hash01(f.key as u64, &[k as i64]));
            }
            let tug = cast.tug(f.who);
            let was = self.tug.entry(f.key).or_default();
            for (w, n) in was.iter_mut().zip(tug.cuff) { *w += (n.clamp(0.0, 1.0) - *w) * (1.0 - (-dt * 9.0).exp()) }
        }
        self.threads.retain(|k, _| all.iter().any(|f| f.key == *k && f.who != 0));
        self.tug.retain(|k, _| all.iter().any(|f| f.key == *k && f.who != 0));
        // ---- and onto the card
        let (lit, threads, tug) = (&self.lit, &self.threads, &self.tug);
        let seed = |f: &Field| hash01(f.key as u64, &[3]);
        let hue = |f: &Field, k: f32| { let c = colour(f.hue); [c[0], c[1], c[2], k] };
        let on_ = |f: &Field| lit.get(&f.key).copied().unwrap_or(0.0);
        nodes.shells.fill(|p| for (_, f) in &near {
            let k = on_(f);
            if k <= 0.01 || !f.beam { continue }
            let (w, h) = (0.62 + 0.08 * k, f.high * (0.35 + 0.65 * k));
            p.put(Vec3::X * w, Vec3::Y * h, Vec3::Z * w, f.at, hue(f, 1.0), [seed(f), k * f.glow, 0.0, 0.0]);
            p.put(Vec3::X * 0.24, Vec3::Y * h * 0.8, Vec3::Z * 0.24, f.at, hue(f, 1.0), [seed(f), k * f.glow, 0.0, 4.0]);
        });
        nodes.rings.fill(|p| for (_, f) in &near {
            // (the ring is there as long as there is current in it: with nobody over it, only just)
            let k = 0.16 + 0.84 * on_(f);
            let q = Quat::from_rotation_y(f.yaw);
            p.put(q * Vec3::X * 0.70, Vec3::Y, q * Vec3::Z * 0.70, f.at + Vec3::Y * 0.012, hue(f, 1.0), [seed(f), k * f.glow, 0.0, 1.0]);
        });
        nodes.cuffs.fill(|p| for (i, c) in &cuffs {
            let f = near[*i].1;
            let k = on_(f);
            let pulls = tug.get(&f.key).copied().unwrap_or_default();
            for (j, m) in c.iter().enumerate() {
                let Some(m) = m else { continue };
                // (round the wrist, and slowly turning)
                let [x, _, z] = along(m.up, m.r);
                let q = Quat::from_axis_angle(m.up, clock * 0.7 + j as f32);
                p.put(q * x, m.up * m.r, q * z, m.at, hue(f, 1.0), [seed(f), k * (0.55 + 0.45 * f.glow), if j < 2 { pulls[j] } else { 0.0 }, 2.0]);
            }
        });
        nodes.threads.fill(|p| for (far, f) in &near {
            let k = on_(f);
            let Some(t) = threads.get(&f.key).filter(|_| *far < 26.0 && k > 0.02) else { continue };
            for (j, t) in t.iter().enumerate() {
                for i in 0..KNOTS - 1 {
                    let [x, y, z] = along(t.p[i + 1] - t.p[i], 0.0075);
                    p.put(x, y, z, t.p[i], hue(f, 1.0), [(seed(f) + j as f32 * 0.23).fract(), k * (0.5 + 0.5 * f.glow), i as f32, 3.0]);
                }
            }
        });
        for (i, l) in nodes.lamps.iter_mut().enumerate() {
            let f = near.iter().map(|q| q.1).filter(|f| on_(f) > 0.02).nth(i);
            l.set_visible(f.is_some());
            let Some(f) = f else { continue };
            let c = colour(f.hue);
            l.set_color(Color::from_rgb(c[0], c[1], c[2]));
            l.set_param(Param::ENERGY, 1.5 * f.glow * on_(f) * (0.94 + 0.06 * (clock * 7.0 + seed(f) * 30.0).sin()));
            l.set_param(Param::RANGE, 4.2);
            l.set_position(conv::v3(f.at + Vec3::Y * 0.35));
        }
    }
}
