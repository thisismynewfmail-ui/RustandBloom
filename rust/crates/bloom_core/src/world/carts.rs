//! Bodies for what goes behind a horse, between somebody's hands, on pedals or on the water: the
//! bicycle, the handcart, the wain, the coach and the rowing boat.
//!
//! Each is a list of `Piece`s, measured from their own joints: the frame, every wheel, what the
//! driver has hold of. `bloom_godot/src/carts.rs` hangs them on one another and
//! `godot/shaders/carts.gdshader` paints them: the marks in a quad's flags say what is lacquer and
//! what is a lantern. They are boxes, like the furniture, on joints, like the animals.

use super::props::{Quad, M, Q_BLEND, Q_GLOW, W};
use super::tex;
use crate::color::Rgb;
use crate::life::drive::makes::*;
use crate::rng::{hash, hash01};
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What a piece does when something moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    Body,
    /// left front, right front, left rear, right rear. Rolls; the front ones turn as well
    Wheel(u8),
    /// bars, fork and mudguard: all of the front of what one sits astride
    Fork,
    /// hinged at its front edge, left and right
    Door(u8),
    /// the board at the back, which lets down
    Tail,
    /// going round with the pedals, and the pedals, which stay level
    Crank,
    Pedal(u8),
    Oar(u8),
    /// the front axle of a cart, with the shafts on it
    Shafts,
    /// only there when somebody holds them and something is at the other end
    Reins,
}

/// One rigid piece. `at` is where its joint sits, `tilt` how far that leans, radians.
pub struct Piece {
    pub joint: Joint,
    pub at: Vec3,
    pub tilt: f32,
    pub quads: Vec<Quad>,
}

/// Marks beside those of `props`: a lantern, lacquer, and whatever is indoors.
pub const LANTERN: u8 = 8;
pub const PAINT: u8 = 64;
pub const INSIDE: u8 = 128;

/// How badly it has been used, place by place. 0 as it left the yard .. 1 there is not much left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Harm {
    pub front: f32,
    pub rear: f32,
    pub left: f32,
    pub right: f32,
    /// what holds it together: axles, spokes, the chain of a bicycle, the bottom of a boat
    pub works: f32,
    /// panes gone, on whatever has any: 1 in front, 2 behind, 4 on the left, 8 on the right
    pub glass: u8,
    /// the lantern is broken
    pub lamps: u8,
}

/// What one of them is to look like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dress {
    pub make: Make,
    pub culture: u8,
    pub tier: u8,
    pub seed: u32,
    pub harm: Harm,
    /// how full the back of it is, 0 .. 1, where that can be seen
    pub load: f32,
}

impl Dress {
    pub(super) fn h(&self, k: i64) -> f32 {
        hash01(self.seed as u64 ^ 0xCA2, &[k])
    }
    pub(super) fn pick<T: Copy>(&self, k: i64, v: &[T]) -> T {
        v[(self.h(k) * v.len() as f32) as usize % v.len()]
    }
    /// Rust, to be laid on by the shader: 0 none .. 1 more hole than iron.
    pub fn rust(&self) -> f32 {
        ([0.60, 0.30, 0.08, 0.02, 0.0][self.tier.min(4) as usize] * (0.6 + 0.8 * self.h(40))).min(1.0)
    }
}

/// People keep to the left in the east, and to the right everywhere else.
pub fn keeps_left(culture: u8) -> bool {
    matches!(culture, 3 | 5)
}

/// Is there a lantern on one of these, where people are so well off?
pub fn has_lantern(make: Make, tier: u8) -> bool {
    tier >= match make { Make::HandCart => 2, Make::Rowboat => 1, _ => 0 }
}

/// What somebody has painted on the back of it.
pub fn marque(make: Make, seed: u32) -> &'static str {
    if make == Make::Coach { ["Nightingale", "Swan", "Duchess"][(hash(seed as u64 ^ 0x3A2, &[]) % 3) as usize] } else { "" }
}

// ------------------------------------------------------------- the kit

/// What a wheelwright does with a model under construction that a joiner does not.
trait Kit {
    fn mark(&mut self, fl: u8, f: impl FnOnce(&mut Self));
    fn sheet(&mut self, p: [Vec3; 4], t: &str, c: Rgb, fl: u8);
    fn pane(&mut self, p: [Vec3; 4], c: Rgb, cracked: bool);
    fn disc(&mut self, r: f32, x: [f32; 2], n: usize, tread: &str, side: &str, c: Rgb);
    fn hoop(&mut self, r: [f32; 2], x: f32, n: usize, t: &str, c: Rgb);
    fn place(&mut self, from: usize, at: Vec3, turn: Quat);
    fn rod(&mut self, a: Vec3, b: Vec3, thick: f32, t: &str, c: Rgb);
}

impl Kit for M {
    /// Everything built meanwhile carries these marks.
    fn mark(&mut self, fl: u8, f: impl FnOnce(&mut Self)) {
        let n = self.q.len();
        f(self);
        self.q[n..].iter_mut().for_each(|q| q.flags |= fl);
    }
    /// One flat piece: its corners from the top left round by the bottom, seen from outside.
    fn sheet(&mut self, p: [Vec3; 4], t: &str, c: Rgb, fl: u8) {
        let (w, h) = ((p[3] - p[0]).length().max((p[2] - p[1]).length()), (p[1] - p[0]).length());
        let n = (p[1] - p[0]).cross(p[2] - p[1]).normalize_or(Vec3::Y);
        self.q.push(Quad { p, n, uv: [Vec2::ZERO, Vec2::new(0.0, h), Vec2::new(w, h), Vec2::new(w, 0.0)].map(|v| v / 32.0), layer: tex::id(t), tint: [c.0, c.1, c.2], flags: fl });
    }
    fn pane(&mut self, p: [Vec3; 4], c: Rgb, cracked: bool) {
        self.sheet(p, "glass", c, Q_BLEND | if cracked { INSIDE } else { 0 });
    }
    /// A solid roller about the x axis, from `x[0]` to `x[1]`.
    fn disc(&mut self, r: f32, x: [f32; 2], n: usize, tread: &str, side: &str, c: Rgb) {
        let at = |i: usize, x: f32| { let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU; Vec3::new(x, a.cos() * r, a.sin() * r) };
        for i in 0..n {
            self.sheet([at(i, x[1]), at(i, x[0]), at(i + 1, x[0]), at(i + 1, x[1])], tread, c, 0);
        }
        // the sides, in strips
        for k in 0..(n / 2 - 1) {
            let (a, b, u, v) = (k, k + 1, n - 1 - k, n - 2 - k);
            self.sheet([at(a, x[1]), at(b, x[1]), at(v, x[1]), at(u, x[1])], side, c, 0);
            self.sheet([at(u, x[0]), at(v, x[0]), at(b, x[0]), at(a, x[0])], side, c, 0);
        }
    }
    /// The rim of a wheel: from `r[0]` out to `r[1]`, `x` thick.
    fn hoop(&mut self, r: [f32; 2], x: f32, n: usize, t: &str, c: Rgb) {
        let h = x * 0.5;
        let at = |i: usize, r: f32, x: f32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; Vec3::new(x, a.cos() * r, a.sin() * r) };
        for i in 0..n {
            let j = i + 1;
            self.sheet([at(i, r[1], h), at(i, r[1], -h), at(j, r[1], -h), at(j, r[1], h)], t, c, 0);
            self.sheet([at(i, r[0], -h), at(i, r[0], h), at(j, r[0], h), at(j, r[0], -h)], t, c, 0);
            self.sheet([at(i, r[0], h), at(i, r[1], h), at(j, r[1], h), at(j, r[0], h)], t, c, 0);
            self.sheet([at(j, r[0], -h), at(j, r[1], -h), at(i, r[1], -h), at(i, r[0], -h)], t, c, 0);
        }
    }
    /// Take what was built since `from` and put it somewhere, turned.
    fn place(&mut self, from: usize, at: Vec3, turn: Quat) {
        for q in &mut self.q[from..] {
            q.p.iter_mut().for_each(|p| *p = at + turn * *p);
            q.n = turn * q.n;
        }
    }
    /// A square rod from one point to another.
    fn rod(&mut self, a: Vec3, b: Vec3, thick: f32, t: &str, c: Rgb) {
        let (n, long) = (self.q.len(), (b - a).length());
        self.t(0.0, -long * 0.5, 0.0, thick, long, thick, t, c);
        self.place(n, (a + b) * 0.5, Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)));
    }
}

/// Where the pieces are put as they are finished.
struct Shop {
    pub seed: u32,
    pub out: Vec<Piece>,
}

impl Shop {
    pub fn part(&mut self, joint: Joint, at: [f32; 3], tilt: f32, f: impl FnOnce(&mut M)) {
        let mut m = M::fresh(0, 2, self.seed);
        f(&mut m);
        self.out.push(Piece { joint, at: at.into(), tilt, quads: m.q });
    }
    /// The same in the wood and iron of the people it belongs to.
    pub fn old(&mut self, d: &Dress, joint: Joint, at: [f32; 3], f: impl FnOnce(&mut M)) {
        let mut m = M::fresh(d.culture, d.tier, self.seed);
        f(&mut m);
        self.out.push(Piece { joint, at: at.into(), tilt: 0.0, quads: m.q });
    }
}

const fn hue(v: u32) -> Rgb {
    Rgb::hex(v)
}
const DARK: Rgb = hue(0x2A2C32);
const RUBBER: Rgb = hue(0x33343A);

/// Every piece of one, the bent ones bent.
pub fn build(d: &Dress) -> Vec<Piece> {
    let mut k = Shop { seed: d.seed, out: vec![] };
    match d.make {
        Make::Bicycle => bicycle(&mut k, d),
        Make::Roadster => roadster(&mut k, d),
        Make::HandCart => handcart(&mut k, d),
        Make::Wain => wain(&mut k, d),
        Make::Coach => coach(&mut k, d),
        Make::Rowboat => boat(&mut k, d),
    }
    crumple(&mut k.out, d);
    k.out
}

/// Push in what has been hit. Whole boards go, each a little differently from the next.
fn crumple(v: &mut [Piece], d: &Dress) {
    let h = d.harm;
    if h.front.max(h.rear).max(h.left).max(h.right) < 0.05 {
        return;
    }
    let half = d.make.spec().half() * 32.0;
    let mut n = 0i64;
    for p in v.iter_mut().filter(|p| !matches!(p.joint, Joint::Wheel(_))) {
        for q in p.quads.chunks_mut(6) {
            n += 1;
            let mid = q.iter().flat_map(|q| q.p).sum::<Vec3>() / (q.len() * 4) as f32 + p.at;
            let k = |i: i64| d.h(900 + n * 3 + i) * 1.3;
            // how near each end or side it is
            let near = |far: f32, reach: f32| (1.0 - far / reach).clamp(0.0, 1.0);
            let by = Vec3::new(
                (h.left * near(mid.x + half.x, 9.0) - h.right * near(half.x - mid.x, 9.0)) * 5.0 * k(0),
                -(h.front * near(mid.z + half.z, 26.0) + h.rear * near(half.z - mid.z, 26.0)) * 3.0 * (k(1) - 0.4),
                (h.front * near(mid.z + half.z, 30.0) - h.rear * near(half.z - mid.z, 30.0)) * 11.0 * (0.5 + 0.5 * k(2)),
            );
            let turn = Quat::from_euler(glam::EulerRot::YXZ, (k(0) - 0.65) * 0.16, (k(1) - 0.65) * 0.16, (k(2) - 0.65) * 0.16);
            let w = (by.length() / 6.0).min(1.0);
            let turn = Quat::IDENTITY.slerp(turn, w);
            for q in q.iter_mut() {
                q.p.iter_mut().for_each(|v| *v = mid - p.at + turn * (*v + p.at - mid) + by);
                q.n = turn * q.n;
            }
        }
    }
}

/// All of it in one piece, standing still: for the bag, the shop window and the drawing board.
pub fn still(d: &Dress) -> Vec<Quad> {
    build(d)
        .into_iter()
        .flat_map(|p| {
            let t = Quat::from_rotation_x(p.tilt);
            p.quads.into_iter().map(move |mut q| {
                q.p.iter_mut().for_each(|v| *v = p.at + t * *v);
                q.n = t * q.n;
                q.flags &= Q_BLEND | Q_GLOW;
                q
            })
        })
        .collect()
}

/// What a cart, bicycle or boat among the furniture is a picture of, where nobody can get into it.
pub fn kerbside(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<Quad> {
    still(&Dress { make: crate::life::drive::make_of(kind, culture, tier, seed), culture, tier, seed, harm: Harm::default(), load: fill * 0.5 })
}

/// A wheel one can see through: rubber, rim, hub, and spokes from side to side.
fn spoked(m: &mut M, r: f32, wide: f32, thick: f32, n: usize) {
    m.hoop([r - thick, r], wide, 16, "rubber", RUBBER);
    m.hoop([r - thick - 1.0, r - thick], wide * 0.62, 16, "brushed", hue(0xD8DCE0));
    for i in 0..n {
        m.r(0.0, 0.0, 0.0, 0.45, (r - thick) * 2.0 - 1.0, 0.45, [i as f32 * 180.0 / n as f32, 0.0, 0.0], "brushed", hue(0xC8CCD2));
    }
    m.disc(r * 0.13 + 0.4, [-wide * 0.55 - 0.4, wide * 0.55 + 0.4], 8, "brushed", "brushed", W);
}

/// A cartwheel: iron round wood.
fn cartwheel(m: &mut M, r: f32, wide: f32, n: usize, wood: &str, iron: &str) {
    let h = wide * 0.5;
    m.hoop([r - 0.9, r], wide, 16, iron, hue(0xB0B2B6));
    m.hoop([r - 3.2, r - 0.9], wide * 0.9, 16, wood, W);
    for i in 0..n {
        m.r(0.0, 0.0, 0.0, wide * 0.5, r * 2.0 - 5.0, 1.7, [i as f32 * 180.0 / n as f32, 0.0, 0.0], wood, W);
    }
    m.disc(3.0, [-h - 1.4, h + 1.4], 8, wood, wood, W);
    m.disc(1.7, [-h - 2.2, h + 2.2], 8, iron, iron, W);
}

/// What is heaped in the back, by how much of it there is. What the husbandmen and the wreckers of
/// the neon city cart about is not turnips.
fn goods(m: &mut M, d: &Dress, y: f32, x: [f32; 2], z: [f32; 2]) {
    if d.load < 0.02 {
        return;
    }
    let (nx, nz) = (((x[1] - x[0]) / 12.5).floor().max(1.0) as i64, ((z[1] - z[0]) / 12.5).floor().max(1.0) as i64);
    let (dx, dz) = ((x[1] - x[0]) / nx as f32, (z[1] - z[0]) / nz as f32);
    for layer in 0..2i64 {
        for i in 0..nx {
            for j in 0..nz {
                let n = 200 + (layer * 64 + i * 16 + j) * 7;
                if d.h(n) > d.load * 1.25 - layer as f32 * 0.62 {
                    continue;
                }
                let (px, pz) = (x[0] + (i as f32 + 0.5) * dx + (d.h(n + 1) - 0.5) * 1.6, z[0] + (j as f32 + 0.5) * dz + (d.h(n + 2) - 0.5) * 1.6);
                let (py, turn) = (y + layer as f32 * 9.5, (d.h(n + 3) - 0.5) * 26.0);
                let kind = (d.h(n + 4) * 5.0) as i32;
                match (d.culture, kind) {
                    (9, 0 | 1) => { m.r(px, py + 4.0, pz, 10.0, 8.0, 9.0, [0.0, turn, 0.0], "hide", W); m.r(px + 1.0, py + 8.6, pz, 3.0, 2.0, 3.0, [0.0, turn, 20.0], "hide", W); }
                    (9, 2) => { m.r(px, py + 4.6, pz, 10.6, 9.2, 10.6, [0.0, turn, 0.0], "bio_plate", W); m.r(px, py + 9.4, pz, 9.0, 1.0, 9.0, [0.0, turn, 0.0], "skull", W); }
                    (9, _) => for q in 0..4 { m.r(px + (d.h(n + q) - 0.5) * 6.0, py + 1.6 + q as f32 * 1.5, pz, 1.8, 1.8, 13.0, [d.h(n + q + 9) * 20.0, d.h(n + q) * 90.0, 0.0], "bio_bone", W); },
                    // arms, and now and then a face, with the light still on
                    (3, 0..=2) => {
                        for q in 0..3 {
                            let (a, e) = (d.h(n + q + 20) * 160.0, 14.0 + d.h(n + q) * 26.0);
                            m.r(px, py + 2.0 + q as f32 * 2.2, pz, 2.6, 2.6, 8.0, [e, a, 0.0], "ceramic", hue(0xE8E2DC));
                            m.r(px + 2.0, py + 3.0 + q as f32 * 2.2, pz + 3.0, 1.6, 1.6, 6.0, [e - 40.0, a, 0.0], "steel_dark", W);
                        }
                        if kind == 0 {
                            m.r(px - 1.0, py + 8.0, pz, 6.0, 7.0, 6.4, [30.0, turn * 6.0, 14.0], "ceramic", hue(0xE8DCD4));
                            m.mark(Q_GLOW, |m| m.r(px - 1.0, py + 8.6, pz, 4.4, 1.0, 7.0, [30.0, turn * 6.0, 14.0], "plastic", hue(0xC83A3A)));
                        }
                    }
                    (_, 0) => { m.r(px, py + 5.0, pz, 10.6, 10.0, 10.6, [0.0, turn, 0.0], "crate", W); }
                    (_, 1) => m.drum(px, py, pz, 4.8, 11.0, "crate", "barrel", W),
                    (_, 2) => { m.r(px, py + 3.6, pz, 10.0, 7.2, 8.6, [0.0, turn, 0.0], "cloth_twill", hue(0xC8AE80)); m.r(px + 3.0, py + 7.6, pz, 3.0, 1.8, 3.0, [0.0, turn, 0.0], "cloth_twill", hue(0xB89A6A)); }
                    (_, 3) => { m.r(px, py + 3.0, pz, 10.0, 6.0, 10.0, [0.0, turn, 0.0], "wicker", W); m.r(px, py + 6.0, pz, 8.8, 1.6, 8.8, [0.0, turn, 0.0], d.pick(n + 5, &["fruit_red", "veg_leaf", "fruit_orange", "fruit_green"]), W); }
                    _ => m.r(px, py + 4.4, pz, 11.0, 8.8, 11.0, [0.0, turn, 0.0], "hay", W),
                }
            }
        }
    }
}

/// Where something comes to stand that is put down on the boards there (`at`, across and along, texels): on top of the box or the sack that is
/// in the way, if there is one, and well on it. For whoever is taken along in the back (`life/aboard.rs`). It goes through the
/// same load as `goods`, by the same dice.
pub fn heaped(d: &Dress, at: [f32; 2]) -> [f32; 3] {
    let flat = [at[0], 0.0, at[1]];
    let (x, z) = match d.make {
        Make::HandCart => ([-12.4f32, 12.4f32], [-11.6f32, 27.6f32]),
        Make::Wain => ([-17.5, 17.5], [-22.0, 48.0]),
        // (what fits on the rack behind the saddle)
        Make::Roadster => return flat,
        Make::Bicycle => return if d.load > 0.02 { [at[0], 5.2, at[1]] } else { flat },
        _ => return flat,
    };
    if d.load < 0.02 || at[1] < z[0] {
        return flat;
    }
    let (nx, nz) = (((x[1] - x[0]) / 12.5).floor().max(1.0) as i64, ((z[1] - z[0]) / 12.5).floor().max(1.0) as i64);
    let (dx, dz) = ((x[1] - x[0]) / nx as f32, (z[1] - z[0]) / nz as f32);
    let mut o = flat;
    for layer in 0..2i64 {
        for i in 0..nx {
            for j in 0..nz {
                let n = 200 + (layer * 64 + i * 16 + j) * 7;
                let (px, pz) = (x[0] + (i as f32 + 0.5) * dx, z[0] + (j as f32 + 0.5) * dz);
                if d.h(n) <= d.load * 1.25 - layer as f32 * 0.62 && (px - at[0]).abs() < 8.0 && (pz - at[1]).abs() < 7.0 {
                    let tall = [10.0f32, 11.0, 9.4, 7.8, 8.8][((d.h(n + 4) * 5.0) as usize).min(4)];
                    let y = layer as f32 * 9.5 + tall;
                    if y > o[1] {
                        // (a neck is some four texels wide, and a box ten)
                        o = [at[0].clamp(px - 3.4, px + 3.4), y, at[1].clamp(pz - 3.4, pz + 3.4)];
                    }
                }
            }
        }
    }
    o
}

/// Where the front of a bicycle turns, and how far that leans back.
pub const STEM: ([f32; 3], f32) = ([0.0, 25.0, -12.2], 0.30);
/// Where the hands go: the right grip, measured from there.
pub const GRIPS: [f32; 3] = [8.2, 7.4, 3.6];

/// Into the leaning space of the fork from the upright one of the frame.
fn lean(p: Vec3) -> Vec3 {
    Quat::from_rotation_x(-STEM.1) * (p - Vec3::from(STEM.0))
}

fn bicycle(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [zf, zr, _, r, _, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let c = hue(d.pick(1, &[0xE8B62C, 0x3A7A8A, 0xB8443A, 0x2C3038, 0x4A7446, 0xE8E4DA])).mix(hue(0x8A7060), [0.45, 0.2, 0.05, 0.0, 0.0][t]);
    let (bb, head, post, axle) = (v(0.0, 10.0, 0.0), v(0.0, 24.6, -12.0), v(0.0, 23.0, 6.6), v(0.0, r, zr));
    let paint = "plastic";
    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        m.mark(PAINT, |m| {
            m.rod(head - v(0.0, 2.6, 0.6), bb, 1.7, paint, c);
            // some are made to be got onto in a skirt
            let low = d.h(2) < 0.5;
            m.rod(head, if low { bb.lerp(post, 0.42) } else { post }, 1.5, paint, c);
            m.rod(bb, post, 1.6, paint, c);
            m.rod(head + v(0.0, 2.0, 0.7), head - v(0.0, 4.4, -1.4), 2.2, paint, c);
            for q in [-1.0f32, 1.0] {
                m.rod(axle + v(q * 1.5, 0.0, 0.0), bb + v(q * 1.2, 0.0, 0.0), 0.8, paint, c);
                m.rod(axle + v(q * 1.5, 0.0, 0.0), post + v(q * 1.0, -1.0, 0.0), 0.8, paint, c);
            }
            guard(m, axle, r + 1.0, [-150.0, 50.0], 2.4, c);
        });
        m.rod(post, v(0.0, 26.0, 7.4), 1.0, "brushed", W);
        m.t(0.0, 25.8, 9.4, 5.6, 1.7, 5.4, "leather", hue(0xF0C8A0));
        m.t(0.0, 25.8, 4.8, 2.4, 1.4, 5.0, "leather", hue(0xF0C8A0));
        // a rack behind, with what fits on it
        for q in [-1.8, 0.0, 1.8] {
            m.b(q, 23.4, 17.0, 0.6, 0.6, 15.0, "steel_dark");
        }
        m.rod(axle + v(2.0, 0.0, 0.0), v(2.0, 23.4, 21.0), 0.6, "steel_dark", W);
        m.rod(axle - v(2.0, 0.0, 0.0), v(-2.0, 23.4, 21.0), 0.6, "steel_dark", W);
        if d.load > 0.02 {
            m.t(0.0, 24.0, 17.0, 9.0, 6.0, 12.0, "leather", hue(0xF4D0A8));
            m.t(0.0, 28.4, 17.0, 9.4, 0.8, 12.4, "leather", hue(0xC09878));
            m.t(0.0, 26.0, 10.8, 1.6, 2.4, 0.5, "brass", W);
        }
        // the chain and what keeps skirts out of it
        m.t(2.0, 8.2, 8.0, 0.5, 0.7, 17.0, "steel_dark", DARK);
        m.mark(PAINT, |m| m.t(2.4, 10.6, 8.0, 0.5, 2.6, 16.0, paint, c));
        // a bit of red glass, to be seen by
        m.t(0.0, 19.6, 24.8, 2.6, 2.2, 1.0, "ceramic", hue(0xC83A30));
        if t >= 2 {
            m.t(0.0, 14.0, 5.4, 1.8, 6.0, 1.8, "brushed", hue(0xC8D8E0));
        }
    });
    let l = |p: Vec3| lean(p);
    let (at, tilt) = STEM;
    k.part(Joint::Fork, at, tilt, |m| {
        let hub = l(v(0.0, r, zf));
        for q in [-1.0f32, 1.0] {
            m.mark(PAINT, |m| m.rod(v(q * 1.6, -3.0, 0.0), hub + v(q * 1.6, 0.0, 0.0), 0.9, paint, c));
            m.rod(v(q * 1.0, 6.0, 0.0), v(q * 8.2, 7.4, 0.4), 1.0, "brushed", W);
            m.rod(v(q * 8.2, 7.4, 0.2), v(q * 8.2, 7.4, 5.0), 1.0, "brushed", W);
            m.t(q * 8.2, 6.6, 4.4, 1.7, 1.7, 5.0, "leather", hue(0xC09878));
            m.rod(v(q * 7.8, 6.6, 1.0), v(q * 6.6, 5.4, 4.6), 0.5, "steel_dark", W);
        }
        m.t(0.0, -3.4, 0.0, 4.2, 1.2, 1.4, "brushed", W);
        m.rod(v(0.0, -2.0, 0.0), v(0.0, 6.6, 0.0), 1.3, "brushed", W);
        m.mark(PAINT, |m| guard(m, hub, r + 1.0, [-60.0, 110.0], 2.4, c));
        m.t(4.4, 7.4, 1.0, 1.8, 1.5, 1.8, "brass", W);
        lantern(m, d, v(0.0, 0.6, -2.4), 3.0);
        // a basket for the shopping
        if d.h(3) < 0.75 {
            let (y, z) = (1.6, -7.8);
            m.t(0.0, y, z, 10.6, 0.7, 7.6, "wicker", W);
            for q in [-1.0f32, 1.0] {
                m.t(q * 5.4, y, z, 0.7, 7.0, 7.6, "wicker", W);
                m.t(0.0, y, z + q * 3.6, 10.6, 7.0, 0.7, "wicker", W);
            }
            if d.load > 0.3 {
                m.r(1.6, y + 6.0, z, 2.4, 2.4, 13.0, [38.0, 20.0, 0.0], "crust", W);
                m.t(-2.0, y + 1.0, z, 5.0, 4.8, 5.0, "paper", W);
            }
        }
    });
    k.part(Joint::Crank, bb.into(), 0.0, |m| {
        m.disc(3.2, [1.8, 2.4], 10, "brushed", "brushed", W);
        m.t(3.0, 0.0, 0.0, 0.8, 6.4, 1.1, "brushed", W);
        m.t(-3.0, -6.4, 0.0, 0.8, 6.4, 1.1, "brushed", W);
        m.t(0.0, -0.7, 0.0, 6.6, 1.4, 1.4, "steel_dark", W);
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(Joint::Pedal(i as u8), [q * 4.8, bb.y + q * 6.4, 0.0], 0.0, |m| m.t(0.0, -0.6, 0.0, 3.0, 1.2, 3.4, "steel_dark", W));
    }
    for (i, z) in [(0u8, zf), (2, zr)] {
        k.part(Joint::Wheel(i), [0.0, r, z], 0.0, |m| spoked(m, r, wide, 1.4, 7));
    }
}

/// What stands there of one of those that are somebody (`droid/wrought/roadster.rs` draws them as they are) until she has been drawn: the plain iron of it, and where other bicycles have a tube two rods.
fn roadster(k: &mut Shop, d: &Dress) {
    use crate::droid::wrought::roadster::{AXLES, HUB, STEP, TREAD, WHEEL};
    let iron = hue(0x4B494B);
    let (bb, head, post) = (Vec3::from(HUB), Vec3::from(STEM.0), v(0.0, 23.0, 6.6));
    let axle = v(0.0, WHEEL, AXLES[1]);
    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        for q in [-1.0f32, 1.0] {
            m.rod(head + v(q * 0.6, -1.6, 0.5), bb + v(q * 1.9, 0.0, 0.0), 1.6, "steel_dark", iron);
            m.rod(axle + v(q * 1.9, 0.0, 0.0), bb + v(q * 1.5, 0.0, 0.0), 0.95, "steel_dark", iron);
            m.rod(axle + v(q * 1.9, 0.0, 0.0), post + v(q * 0.9, -1.2, 0.0), 0.85, "steel_dark", iron);
        }
        m.rod(bb, v(0.0, 26.0, 7.4), 1.5, "steel_dark", iron);
        m.t(0.0, 26.2, 9.4, 5.6, 1.5, 5.4, "leather", hue(0x604838));
        m.t(0.0, 26.2, 4.8, 2.4, 1.3, 5.0, "leather", hue(0x604838));
    });
    let (at, tilt) = STEM;
    k.part(Joint::Fork, at, tilt, |m| {
        let hub = lean(v(0.0, WHEEL, AXLES[0]));
        for q in [-1.0f32, 1.0] {
            m.rod(v(q * 1.75, -7.4, 0.0), hub + v(q * 1.75, 0.0, 0.0), 1.05, "steel_dark", iron);
            m.rod(v(q * 0.6, 5.6, 0.4), v(q * 8.2, 7.4, 0.6), 1.05, "steel_dark", iron);
            m.rod(v(q * 8.2, 7.4, 0.3), v(q * 8.2, 7.4, 6.2), 1.4, "leather", hue(0x604838));
        }
        m.rod(v(0.0, -9.0, 0.0), v(0.0, 6.2, 0.0), 1.2, "steel_dark", iron);
    });
    k.part(Joint::Crank, HUB, 0.0, |m| {
        for q in [-1.0f32, 1.0] { m.t(q * 4.9, q * STEP * 0.5 - 3.6, 0.0, 0.95, 7.2, 1.3, "steel_dark", iron); }
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(Joint::Pedal(i as u8), [q * TREAD, bb.y + q * STEP, 0.0], 0.0, |m| m.t(0.0, -0.6, 0.0, 3.0, 1.2, 3.4, "steel_dark", iron));
    }
    for (i, z) in [(0u8, AXLES[0]), (2, AXLES[1])] {
        k.part(Joint::Wheel(i), [0.0, WHEEL, z], 0.0, |m| spoked(m, WHEEL, d.make.spec().axle[5], 1.4, 12));
    }
}

/// A mudguard: so many short plates round a wheel, from one bearing to another, 0 on top and
/// forward counted as less.
fn guard(m: &mut M, hub: Vec3, r: f32, arc: [f32; 2], wide: f32, c: Rgb) {
    let n = ((arc[1] - arc[0]) / 26.0).round().max(2.0) as i32;
    let step = (arc[1] - arc[0]) / n as f32;
    for i in 0..n {
        let a = (arc[0] + step * (i as f32 + 0.5)).to_radians();
        m.r(hub.x, hub.y + a.cos() * r, hub.z + a.sin() * r, wide, 0.8, r * step.to_radians() * 1.06, [a.to_degrees(), 0.0, 0.0], "plastic", c);
    }
}

/// A lamp in a round housing, looking forward.
fn lantern(m: &mut M, d: &Dress, at: Vec3, s: f32) {
    m.t(at.x, at.y - s * 0.5, at.z, s, s, s * 0.7, "brushed", W);
    let ok = d.harm.lamps & 1 == 0;
    let (l, c) = if ok { (LANTERN, hue(0xFFF8E4)) } else { (0, DARK) };
    m.mark(l, |m| m.t(at.x, at.y - s * 0.36, at.z - s * 0.4, s * 0.72, s * 0.72, s * 0.2, "ceramic", c));
}

fn handcart(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let zr = s.axle[1];
    let (y, a, b) = (12.0, -13.0, 29.0);
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, iron, _) = m.stock();
        m.b(0.0, y, (a + b) * 0.5, 27.0, 1.8, b - a, deck);
        for z in [a + 4.0, b - 4.0] {
            m.b(0.0, y - 1.8, z, 27.0, 1.8, 2.4, wood);
        }
        for q in [-1.0f32, 1.0] {
            // one long pole each side: shaft in front, frame behind
            m.rod(v(q * 12.4, y, b), v(q * 12.4, y, a), 2.2, wood, W);
            m.rod(v(q * 12.4, y, a), v(q * 11.0, 26.0, -36.0), 2.0, wood, W);
            for (i, h) in [3.0f32, 7.4].into_iter().enumerate() {
                m.t(q * 13.6, y + h, (a + b) * 0.5, 1.0, 2.8, b - a - 2.0 * i as f32, deck, W);
            }
            for z in [a + 2.0, 8.0, b - 2.0] {
                m.b(q * 12.6, y, z, 1.6, 11.0, 1.8, wood);
            }
            // legs to stand on while nobody holds it up
            m.rod(v(q * 11.6, y, a - 1.0), v(q * 11.6, 0.4, a - 3.6), 1.6, wood, W);
            m.b(q * 9.0, 7.6, zr, 10.0, 2.4, 2.4, iron);
        }
        m.b(0.0, 25.0, -36.0, 24.0, 2.0, 2.0, wood);
        for z in [a, b] {
            m.b(0.0, y + 1.8, z, 27.0, 8.0, 1.2, deck);
        }
        goods(m, d, y + 1.8, [-12.4, 12.4], [a + 1.4, b - 1.4]);
        if has_lantern(d.make, d.tier) {
            hung(m, d, v(13.0, 23.0, -20.0), 0.8);
        }
    });
    for i in [2u8, 3] {
        let [x, z] = s.wheel(i as usize);
        k.old(d, Joint::Wheel(i), [x, s.axle[4], z], |m| { let (wood, _, iron, _) = m.stock(); cartwheel(m, s.axle[4], s.axle[5], 4, wood, iron) });
    }
}

/// A lantern on a hook: the only lamp a cart has.
fn hung(m: &mut M, d: &Dress, at: Vec3, s: f32) {
    let ok = d.harm.lamps & 1 == 0;
    m.b(at.x, at.y + 1.0 * s, at.z, 0.8, 4.0 * s, 0.8, "steel_dark");
    m.b(at.x, at.y - 1.0 * s, at.z, 5.0 * s, 1.4 * s, 5.0 * s, "brass");
    m.b(at.x, at.y - 9.0 * s, at.z, 5.0 * s, 1.4 * s, 5.0 * s, "brass");
    m.mark(if ok { LANTERN } else { 0 }, |m| m.t(at.x, at.y - 7.6 * s, at.z, 3.8 * s, 6.6 * s, 3.8 * s, "ceramic", if ok { hue(0xFFD890) } else { DARK }));
    for q in [-1.0, 1.0] {
        for p in [-1.0, 1.0] {
            m.b(at.x + q * 2.0 * s, at.y - 7.6 * s, at.z + p * 2.0 * s, 0.6, 6.6 * s, 0.6, "brass");
        }
    }
}

/// From the driver's hands along the backs of the beasts.
fn reins(k: &mut Shop, hands: Vec3, backs: &[f32], far: f32) {
    k.part(Joint::Reins, [0.0; 3], 0.0, |m| {
        for x in backs {
            for q in [-1.0f32, 1.0] {
                let mid = v(x + q * 6.0, 50.0, hands.z - (hands.z - far) * 0.62);
                m.rod(hands + v(q * 2.6, 0.0, 0.0), mid, 0.6, "leather", hue(0x8A6A50));
                m.rod(mid, v(x + q * 4.0, 52.0, far), 0.6, "leather", hue(0x8A6A50));
            }
        }
    });
}

fn wain(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    reins(k, v(-9.0, 46.5, -45.0), &[0.0], -118.0);
    let zr = s.axle[1];
    let (y, a, b, half) = (22.0, -42.0, 50.0, 18.5);
    // the ones who can afford it keep the rain off
    let tilt = d.tier >= 2 && d.h(2) < 0.75;
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, iron, cloth) = m.stock();
        m.b(0.0, y, (a + b) * 0.5, half * 2.0, 2.0, b - a, deck);
        for q in [-1.0f32, 1.0] {
            m.b(q * 11.0, y - 3.0, 4.0, 3.0, 3.0, 92.0, wood);
            m.b(q * 14.0, 16.6, zr, 13.0, 3.0, 3.0, iron);
            m.b(q * 11.0, 17.0, zr, 4.0, 5.0, 7.0, wood);
            // boards with daylight between them
            for (i, h) in [2.0f32, 7.4, 12.8].into_iter().enumerate() {
                if !(d.tier == 0 && i == 2 && q > 0.0) {
                    m.t(q * (half + 0.4), y + h, (a + b) * 0.5 + 6.0, 1.4, 4.0, b - a - 14.0, deck, W);
                }
            }
            for i in 0..5 {
                m.b(q * (half - 0.4), y, -26.0 + i as f32 * 18.6, 2.0, 18.0, 2.4, wood);
            }
            // the shafts
            m.rod(v(q * 11.0, y - 1.6, -40.0), v(q * 10.0, 27.0, -64.0), 2.8, wood, W);
            m.rod(v(q * 10.0, 27.0, -63.0), v(q * 9.6, 30.0, -112.0), 2.4, wood, W);
            m.b(q * 9.6, 28.0, -100.0, 3.2, 3.6, 2.4, iron);
        }
        m.b(0.0, 21.6, -45.0, 24.0, 2.4, 3.0, wood);
        // ---- the box: a bench, a board for the feet, a brake
        m.b(0.0, 33.0, -31.0, 38.0, 2.0, 12.0, deck);
        for q in [-1.0, 1.0] {
            m.b(q * 17.0, 24.0, -31.0, 2.4, 9.0, 10.0, wood);
        }
        m.t(0.0, 34.8, -31.0, 30.0, 1.2, 10.0, "cloth_twill", cloth);
        m.r(0.0, 43.0, -24.6, 38.0, 7.0, 1.4, [8.0, 0.0, 0.0], deck, W);
        m.r(0.0, 27.0, -44.6, 36.0, 12.0, 1.4, [-24.0, 0.0, 0.0], deck, W);
        m.rod(v(19.6, 20.0, -30.0), v(21.0, 42.0, -34.0), 1.4, iron, W);
        m.t(21.0, 40.0, -34.0, 2.0, 4.0, 2.0, wood, W);
        hung(m, d, v(-20.6, 42.0, -40.0), 0.9);
        if tilt {
            // hoops, and canvas over them
            let c = if d.culture == 9 { ("hide", W) } else { ("cloth", hue(0xFFF6E0).mix(cloth, 0.08)) };
            let (z0, z1) = (-18.0, 50.0);
            let arc = [(-19.4f32, 40.0f32), (-18.0, 56.0), (-11.0, 66.0), (0.0, 69.0), (11.0, 66.0), (18.0, 56.0), (19.4, 40.0)];
            for w in arc.windows(2) {
                let (p, q) = (w[0], w[1]);
                m.sheet([v(p.0, p.1, z0), v(p.0, p.1, z1), v(q.0, q.1, z1), v(q.0, q.1, z0)], c.0, c.1, 0);
                m.sheet([v(q.0, q.1, z0), v(q.0, q.1, z1), v(p.0, p.1, z1), v(p.0, p.1, z0)], c.0, c.1.scale(0.72), 0);
                for i in 0..5 {
                    let z = z0 + 0.6 + (z1 - z0 - 1.2) * i as f32 / 4.0;
                    m.rod(v(p.0 * 1.02, p.1 + 0.4, z), v(q.0 * 1.02, q.1 + 0.4, z), 1.1, if d.culture == 9 { "bio_bone" } else { wood }, W);
                }
            }
        }
        goods(m, d, y + 2.0, [-half + 1.0, half - 1.0], [-22.0, b - 2.0]);
    });
    k.old(d, Joint::Tail, [0.0, y + 1.0, b - 0.6], |m| {
        let (wood, deck, iron, _) = m.stock();
        m.b(0.0, 0.6, 0.0, half * 2.0 - 1.0, 15.0, 1.6, deck);
        for q in [-1.0, 1.0] {
            m.b(q * 12.0, 0.0, 1.2, 2.4, 15.6, 1.2, wood);
            m.b(q * 17.0, 9.0, 1.0, 1.4, 2.6, 2.4, iron);
        }
    });
    for i in [2u8, 3] {
        let [x, z] = s.wheel(i as usize);
        k.old(d, Joint::Wheel(i), [x, s.axle[4], z], |m| { let (wood, _, iron, _) = m.stock(); cartwheel(m, s.axle[4], s.axle[5], 6, wood, iron) });
    }
}

fn coach(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [zf, zr, _, rf, rr, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let c = hue(d.pick(1, &[0x3A1420, 0x14243E, 0x1A2E26, 0x1C1C22])).mix(hue(0x8A7060), [0.4, 0.2, 0.04, 0.0, 0.0][t]);
    let (y, a, b, half, top) = (19.0, -25.0, 34.0, 20.0, 72.0);
    let gilt = if t >= 3 { "gold" } else { "brass" };
    let gone = |i: u8| d.harm.glass >> i & 1 == 1;
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, _, iron, cloth) = m.stock();
        // ---- undercarriage and springs
        m.b(0.0, 15.0, 4.0, 4.0, 3.4, 96.0, wood);
        m.b(0.0, rr - 1.4, zr, 40.0, 2.8, 2.8, iron);
        for q in [-1.0f32, 1.0] {
            for z in [zf + 4.0, zr] {
                for i in 0..3 {
                    m.b(q * 15.0, 16.0 + i as f32 * 1.0, z, 3.0, 0.9, 20.0 - i as f32 * 5.0, iron);
                }
            }
        }
        m.mark(PAINT, |m| {
            // ---- the body: waisted below, a rail under the windows
            m.t(0.0, y, (a + b) * 0.5, half * 2.0 - 6.0, 4.0, b - a - 4.0, "plastic", c);
            m.t(0.0, top, (a + b) * 0.5, half * 2.0 + 2.0, 2.4, b - a + 3.0, "plastic", c);
            for z in [a, b] {
                m.t(0.0, y + 3.0, z, half * 2.0 - 2.0, 24.0, 2.0, "plastic", c);
                m.t(0.0, 62.0, z, half * 2.0 - 2.0, 10.0, 2.0, "plastic", c);
                for q in [-1.0f32, 1.0] {
                    m.t(q * (half - 4.0), 46.0, z, 6.0, 16.0, 2.0, "plastic", c);
                }
            }
            for q in [-1.0f32, 1.0] {
                for (z0, z1) in [(a, -5.0), (13.0, b)] {
                    let (m0, w) = ((z0 + z1) * 0.5, z1 - z0);
                    m.t(q * (half - 1.0), y + 3.0, m0, 2.0, 24.0, w, "plastic", c);
                    m.t(q * (half - 1.0), 64.0, m0, 2.0, 8.0, w, "plastic", c);
                    for z in [z0 + 1.6, z1 - 1.6] {
                        m.t(q * (half - 1.0), 46.0, z, 2.0, 18.0, 3.2, "plastic", c);
                    }
                }
            }
        });
        for q in [-1.0f32, 1.0] {
            for (y, h) in [(45.4, 0.9), (22.6, 0.8), (70.6, 0.8)] {
                m.b(q * (half + 0.2), y, (a + b) * 0.5, 0.8, h, b - a + 1.0, gilt);
            }
            for (z0, z1) in [(a + 3.2, -8.2), (16.2, b - 3.2)] {
                if !gone(if q < 0.0 { 2 } else { 3 }) {
                    let (p, e) = if q < 0.0 { (z0, z1) } else { (z1, z0) };
                    let x = q * (half - 1.0);
                    m.pane([v(x, 64.0, p), v(x, 46.0, p), v(x, 46.0, e), v(x, 64.0, e)], hue(0xD0D8D0), d.harm.left.max(d.harm.right) > 0.3);
                }
            }
            // lamps either side of the box
            hung(m, d, v(q * 23.0, 60.0, a - 2.0), 1.0);
            m.t(q * (half + 0.3), 31.0, 22.0, 0.4, 7.0, 6.0, gilt, W);
        }
        for (i, z) in [(0u8, a + 0.2), (1, b - 0.2)] {
            if !gone(i) {
                m.pane([v(-13.0, 62.0, z), v(-13.0, 46.0, z), v(13.0, 46.0, z), v(13.0, 62.0, z)], hue(0xD0D8D0), false);
            }
        }
        // ---- within: buttoned benches, facing
        m.mark(INSIDE, |m| {
            m.t(0.0, 22.4, (a + b) * 0.5, half * 2.0 - 5.0, 0.8, b - a - 3.0, "carpet_red", W);
            for (z, f) in [(24.0f32, 1.0f32), (-16.0, -1.0)] {
                m.t(0.0, 23.0, z, half * 2.0 - 5.0, 7.0, 13.0, wood, W);
                m.t(0.0, 30.0, z, half * 2.0 - 5.0, 3.8, 14.0, "leather", hue(0xE8787C));
                m.t(0.0, 34.0, z + f * 6.6, half * 2.0 - 5.0, 20.0, 3.0, "leather", hue(0xE8787C));
            }
            for q in [-1.0f32, 1.0] {
                m.t(q * (half - 2.4), 47.0, -12.0, 0.6, 17.0, 4.0, "cloth_rib", cloth);
                m.t(q * (half - 2.4), 47.0, 20.0, 0.6, 17.0, 4.0, "cloth_rib", cloth);
            }
        });
        // ---- the box in front, trunks behind and on top
        m.mark(PAINT, |m| {
            m.t(0.0, 30.0, -36.0, 34.0, 16.0, 12.0, "plastic", c);
            m.r(0.0, 34.0, -55.0, 32.0, 12.0, 1.6, [-32.0, 0.0, 0.0], "plastic", c);
        });
        m.b(0.0, 38.4, -48.0, 32.0, 1.6, 14.0, wood);
        m.t(0.0, 49.0, -41.0, 36.0, 3.0, 12.0, "leather", hue(0xC8A088));
        m.b(0.0, 46.0, -39.0, 34.0, 3.0, 12.0, wood);
        m.r(0.0, 57.0, -33.6, 36.0, 12.0, 2.0, [10.0, 0.0, 0.0], "leather", hue(0xC8A088));
        for q in [-1.0f32, 1.0] {
            m.rod(v(q * 18.0, 52.0, -46.0), v(q * 18.0, 56.0, -34.0), 1.2, gilt, W);
            m.rod(v(q * 14.0, 30.0, -34.0), v(q * 14.0, 17.0, zf), 2.4, iron, W);
            m.b(q * 21.6, 13.0, 4.0, 6.0, 1.2, 12.0, iron);
            m.rod(v(q * 20.0, 14.0, 4.0), v(q * 17.0, 21.0, 4.0), 1.2, iron, W);
        }
        m.b(0.0, 22.0, b + 13.0, 36.0, 1.6, 22.0, wood);
        for i in 0..=((d.load * 3.0) as i32) {
            let q = [0.0f32, -9.0, 9.0, 2.0][i as usize];
            m.t(q, 23.6 + (i / 3) as f32 * 11.0, b + 12.0, 16.0, 11.0, 15.0, "leather", hue([0xE0B890, 0xA89080, 0xF0D0A0, 0x8A7A7A][i as usize]));
            m.b(q, 26.0 + (i / 3) as f32 * 11.0, b + 19.8, 3.0, 3.0, 0.6, gilt);
        }
        for q in [-1.0f32, 1.0] {
            m.b(q * 17.0, 74.4, (a + b) * 0.5, 1.0, 3.6, b - a - 6.0, gilt);
            m.b(0.0, 77.0, (a + b) * 0.5 + q * 26.0, 34.0, 1.0, 1.0, gilt);
        }
        m.mark(LANTERN, |m| m.t(0.0, 40.0, b + 1.6, 3.0, 4.0, 1.4, "ceramic", hue(0xC82A1E)));
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.old(d, Joint::Door(i as u8), [q * (half - 1.0), 0.0, -4.6], |m| {
            let long = 17.2;
            m.mark(PAINT, |m| {
                m.t(0.0, y + 3.0, long * 0.5, 2.2, 24.0, long, "plastic", c);
                m.t(0.0, 64.0, long * 0.5, 2.2, 7.6, long, "plastic", c);
                for z in [1.2, long - 1.2] {
                    m.t(0.0, 46.0, z, 2.2, 18.0, 2.4, "plastic", c);
                }
            });
            if !gone(2 + i as u8) {
                let (p, e) = if q < 0.0 { (2.4, long - 2.4) } else { (long - 2.4, 2.4) };
                m.pane([v(0.0, 64.0, p), v(0.0, 46.0, p), v(0.0, 46.0, e), v(0.0, 64.0, e)], hue(0xD0D8D0), d.harm.left.max(d.harm.right) > 0.3);
            }
            m.b(q * 1.4, 42.0, long - 3.0, 1.2, 1.4, 3.0, gilt);
            // whose it is
            m.t(q * 1.3, 29.0, long * 0.5, 0.4, 9.0, 8.0, gilt, W);
            m.t(q * 1.6, 31.0, long * 0.5, 0.4, 5.4, 4.6, "plastic", hue(0x7A1F33));
            m.t(q * 1.8, 33.0, long * 0.5, 0.4, 1.2, 4.6, gilt, W);
            m.mark(INSIDE, |m| m.t(-q * 1.3, 24.0, long * 0.5, 0.4, 22.0, long - 1.0, "leather", hue(0xE8787C)));
        });
    }
    reins(k, v(-9.0, 63.0, -55.0), &[-13.7, 13.7], -132.0);
    k.old(d, Joint::Shafts, [0.0, rf, zf], |m| {
        let (wood, _, iron, _) = m.stock();
        m.b(0.0, -1.4, 0.0, 40.0, 2.8, 2.8, iron);
        m.b(0.0, 1.0, 0.0, 34.0, 3.0, 5.0, wood);
        m.disc(8.0, [-0.7, 0.7], 12, iron, iron, W);
        let n = m.q.len();
        m.place(n - 22, v(0.0, 4.4, 0.0), Quat::from_rotation_z(1.5708));
        m.rod(v(0.0, 1.0, -2.0), v(0.0, 16.0, -88.0), 2.8, wood, W);
        m.b(0.0, 1.4, -14.0, 40.0, 2.0, 2.4, wood);
        m.b(0.0, 16.0, -86.0, 26.0, 1.6, 1.8, iron);
    });
    for i in 0..4u8 {
        let [x, z] = s.wheel(i as usize);
        let r = if i < 2 { rf } else { rr };
        k.old(d, Joint::Wheel(i), [x, r, z], |m| {
            let (_, _, iron, _) = m.stock();
            m.mark(PAINT, |m| cartwheel(m, r, wide - 1.0, if i < 2 { 5 } else { 6 }, "plastic", iron));
            m.q.iter_mut().filter(|q| q.layer == super::tex::id("plastic")).for_each(|q| q.tint = { let k = hue(if t >= 3 { 0xC8A03A } else { 0x8A2A2E }); [k.0, k.1, k.2] });
        });
    }
}

pub const LOCK: [f32; 3] = [19.4, 19.0, -5.0];
pub const LOOM: [f32; 2] = [17.0, 50.0];

fn boat(k: &mut Shop, d: &Dress) {
    let c = hue(d.pick(1, &[0x4E7A80, 0xB04A3A, 0xE8E4DA, 0x3A5A3E, 0xC8963A]));
    let bio = d.culture == 9;
    // half the width, station by station, from bow to stern
    let ribs = [(-54.0f32, 2.0f32), (-46.0, 9.0), (-34.0, 15.0), (-18.0, 18.6), (2.0, 19.4), (24.0, 18.6), (42.0, 15.6), (53.0, 12.6)];
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, iron, _) = m.stock();
        let (wood, deck) = if bio { ("bio_rib", "bio_plate") } else { (wood, deck) };
        for w in ribs.windows(2) {
            let ((z0, h0), (z1, h1)) = (w[0], w[1]);
            let (mid, long) = ((z0 + z1) * 0.5, z1 - z0);
            // boards one over the other, each a little further out than the one below
            for (i, (out, y0, y1)) in [(0.74f32, 1.0f32, 7.0f32), (0.89, 6.0, 12.6), (1.0, 11.6, 18.4)].into_iter().enumerate() {
                let lift = ((z0.min(z1) + 34.0).min(0.0) * -0.16 + (mid - 40.0).max(0.0) * 0.1).max(0.0);
                for q in [-1.0f32, 1.0] {
                    let (a, b) = (v(q * h0 * out, 0.0, z0), v(q * h1 * out, 0.0, z1));
                    let yaw = (b.x - a.x).atan2(long).to_degrees();
                    let paint = if i == 2 && !bio && d.tier >= 1 { c } else { W };
                    m.r((a.x + b.x) * 0.5, (y0 + y1) * 0.5 + lift, mid, 1.4, y1 - y0, (b - a).length() + 0.9, [0.0, yaw, 0.0], deck, paint);
                    if i == 2 {
                        m.r((a.x + b.x) * 0.5, y1 + lift + 0.3, mid, 2.6, 1.4, (b - a).length() + 1.0, [0.0, yaw, 0.0], wood, W);
                    }
                }
            }
            let half = h0.min(h1) * 0.76;
            m.b(0.0, 0.4, mid, half * 2.0 + 1.0, 1.4, long + 0.2, wood);
            // dry boards, above whatever has come in
            m.b(0.0, 5.8, mid, h0.min(h1) * 1.6, 1.2, long - 0.5, deck);
            m.b(0.0, 1.0, z0, h0 * 1.7, 13.0, 1.2, if bio { "bio_bone" } else { wood });
        }
        m.b(0.0, 0.0, 0.0, 1.8, 1.4, 104.0, wood);
        m.r(0.0, 13.0, -55.0, 3.0, 24.0, 3.0, [-14.0, 0.0, 0.0], wood, W);
        m.b(0.0, 1.4, 53.2, 25.0, 19.6, 1.8, deck);
        // somewhere to sit
        for (z, half) in [(4.0f32, 18.6f32), (30.0, 16.8), (-26.0, 15.6)] {
            m.b(0.0, 13.2, z, half * 2.0, 1.8, 9.0, wood);
        }
        for q in [-1.0f32, 1.0] {
            for e in [-1.4, 1.4] {
                m.b(q * LOCK[0], 18.6, LOCK[2] + e, 1.0, 3.6, 1.0, iron);
            }
        }
        m.b(0.0, 7.0, -40.0, 7.0, 2.4, 7.0, "cloth_rib");
        if has_lantern(d.make, d.tier) {
            // a light at the bow, for the fish and for the fog
            m.b(0.0, 20.0, -50.0, 1.4, 16.0, 1.4, wood);
            m.b(0.0, 35.0, -53.0, 1.2, 1.2, 7.0, wood);
            hung(m, d, v(0.0, 33.6, -56.0), 0.9);
        }
        goods(m, d, 7.0, [-9.0, 9.0], [38.0, 51.0]);
        if bio {
            for i in 0..3 {
                m.b(0.0, 23.0 + i as f32 * 5.0, -56.0 - i as f32 * 1.4, 7.0, 6.0, 6.0, "skull");
            }
        }
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.old(d, Joint::Oar(i as u8), [q * LOCK[0], LOCK[1] + 1.0, LOCK[2]], |m| {
            let (wood, _, _, _) = m.stock();
            let wood = if bio { "bio_bone" } else { wood };
            m.t(q * (LOOM[1] - LOOM[0]) * 0.5, -0.8, 0.0, LOOM[0] + LOOM[1], 1.6, 1.6, wood, W);
            m.t(q * (LOOM[1] - 6.0), -2.6, 0.0, 13.0, 5.2, 0.8, wood, if bio { W } else { c });
            m.t(-q * (LOOM[0] - 3.0), -1.1, 0.0, 6.0, 2.2, 2.2, "leather", W);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_make_has_a_body_with_all_its_pieces() {
        for make in Make::ALL {
            let s = make.spec();
            for (tier, culture, bad) in [(0, 2, 0.0), (2, 3, 0.0), (4, 1, 0.0), (1, 9, 0.9), (3, 6, 0.4)] {
                let d = Dress { make: *make, culture, tier, seed: 77 + tier as u32, harm: Harm { front: bad, rear: bad * 0.5, left: bad, ..Default::default() }, load: 0.7 };
                let v = build(&d);
                let n: usize = v.iter().map(|p| p.quads.len()).sum();
                assert!((60..4200).contains(&n), "{}: {n} faces", s.name);
                for p in &v {
                    assert!(!p.quads.is_empty(), "{}: nothing on {:?}", s.name, p.joint);
                    for q in &p.quads {
                        assert!(q.p.iter().all(|v| v.is_finite() && (*v + p.at).length() < 190.0) && q.n.is_finite(), "{} {:?}", s.name, p.joint);
                    }
                }
                let has = |j: Joint| v.iter().any(|p| p.joint == j);
                assert!(has(Joint::Body));
                if s.axle[3] > 0.0 && s.power != Power::Hands {
                    // (a cart with one axle has a horse where the other would be)
                    assert!((has(Joint::Wheel(0)) || s.team == 1) && has(Joint::Wheel(2)), "{} has no wheels", s.name);
                }
            }
        }
    }
}
