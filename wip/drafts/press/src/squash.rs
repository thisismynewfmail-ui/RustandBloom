//! What becomes of somebody between platens, jaws and blades: their own shape, their own paint, somewhere else.
//!
//! Nothing is swapped for anything. Every corner of the real body is asked where it goes ([`Press::at`]), and goes there; so whatever they had on,
//! whatever was missing, is there in the cube, and if the head is in it, so is the face, and it goes on looking about. The game does the same in the
//! vertex shader while the platens close (`godot/shaders/pressed.gdshaderinc` is this file once more), and once here when they have shut (`bale.rs`).

use crate::body::{Body, Build, J, NJ};
use glam::{Affine3A, IVec3, Quat, Vec3};

/// How far out the outermost of something is, in every direction, as a table on the six sides of a box.
#[derive(Clone, Debug, PartialEq)]
pub struct Far {
    pub cells: Vec<f32>,
    /// half as large as they are when they have been folded up and nothing has pressed them yet, measured from the middle of the chamber
    pub half: Vec3,
}
pub const SIDE: usize = 16;

/// Which side of a cube a direction leaves by, and where on it (0..1).
fn side(d: Vec3) -> (usize, f32, f32) {
    let a = d.abs();
    let (s, u, v, m) = if a.x >= a.y && a.x >= a.z { ((d.x < 0.0) as usize, d.y, d.z, a.x) } else if a.y >= a.z { (2 + (d.y < 0.0) as usize, d.x, d.z, a.y) } else { (4 + (d.z < 0.0) as usize, d.x, d.y, a.z) };
    let m = m.max(1e-6);
    (s, (u / m * 0.5 + 0.5).clamp(0.0, 1.0), (v / m * 0.5 + 0.5).clamp(0.0, 1.0))
}

/// The direction in which the middle of a cell of the table lies, on the box itself; cells beyond the edge of a side are on the next one.
fn out_at(s: usize, u: f32, v: f32) -> Vec3 {
    match s { 0 => Vec3::new(1.0, u, v), 1 => Vec3::new(-1.0, u, v), 2 => Vec3::new(u, 1.0, v), 3 => Vec3::new(u, -1.0, v), 4 => Vec3::new(u, v, 1.0), _ => Vec3::new(u, v, -1.0) }
}
/// So many places to a cell each way are looked at.
const FINE: usize = 4;

impl Far {
    /// Of faces, their corners in shares of the half size of the box from its middle: how far out the outermost of them is, all round, as it is for most of
    /// each cell. (What sticks out beyond that is flattened, and what is a good deal further in is a hole.)
    pub fn of_faces(tris: impl IntoIterator<Item = [Vec3; 3]>) -> Far {
        let n = SIDE * FINE;
        let mut far = vec![0.0f32; 6 * n * n];
        for t in tris {
            // as many places on it as it takes to miss none, for each of the sides it can be seen from
            let near = t[0].abs().max_element().min(t[1].abs().max_element()).min(t[2].abs().max_element()).max(0.15);
            let long = (t[1] - t[0]).length().max((t[2] - t[0]).length()).max((t[2] - t[1]).length());
            let k = ((long / near * n as f32 * 0.62).ceil() as i32).clamp(1, 60);
            for a in 0..=k {
                for b in 0..=k - a {
                    let (u, v) = (a as f32 / k as f32, b as f32 / k as f32);
                    let q = t[0] * (1.0 - u - v) + t[1] * u + t[2] * v;
                    let (s, x, y) = side(q);
                    let c = &mut far[s * n * n + ((y * n as f32) as usize).min(n - 1) * n + ((x * n as f32) as usize).min(n - 1)];
                    *c = c.max(q.abs().max_element());
                }
            }
        }
        let mut c = vec![0.0f32; 6 * SIDE * SIDE];
        for s in 0..6 {
            for j in 0..SIDE {
                for i in 0..SIDE {
                    let mut v: Vec<f32> = (0..FINE * FINE).map(|k| far[s * n * n + (j * FINE + k / FINE) * n + i * FINE + k % FINE]).filter(|v| *v > 0.0).collect();
                    v.sort_unstable_by(f32::total_cmp);
                    c[s * SIDE * SIDE + j * SIDE + i] = v.get(v.len() * 2 / 5).copied().unwrap_or(0.0);
                }
            }
        }
        // holes are filled from beside them, over the edges of a side as well; and the whole made a little smoother: a wall has no single peaks
        let there = |c: &[f32], s: usize, i: i32, j: i32| -> f32 {
            let n = SIDE as i32;
            if i >= 0 && j >= 0 && i < n && j < n { return c[s * SIDE * SIDE + j as usize * SIDE + i as usize]; }
            let (s, u, v) = side(out_at(s, (i as f32 + 0.5) / n as f32 * 2.0 - 1.0, (j as f32 + 0.5) / n as f32 * 2.0 - 1.0));
            c[s * SIDE * SIDE + ((v * SIDE as f32) as usize).min(SIDE - 1) * SIDE + ((u * SIDE as f32) as usize).min(SIDE - 1)]
        };
        for _ in 0..SIDE {
            let was = c.clone();
            for s in 0..6 {
                for j in 0..SIDE as i32 {
                    for i in 0..SIDE as i32 {
                        if there(&was, s, i, j) <= 0.0 {
                            let n = [there(&was, s, i - 1, j), there(&was, s, i + 1, j), there(&was, s, i, j - 1), there(&was, s, i, j + 1)];
                            let k = n.iter().filter(|v| **v > 0.0).count();
                            if k > 0 { c[s * SIDE * SIDE + j as usize * SIDE + i as usize] = n.iter().sum::<f32>() / k as f32; }
                        }
                    }
                }
            }
        }
        let was = c.clone();
        for s in 0..6 {
            for j in 0..SIDE as i32 {
                for i in 0..SIDE as i32 {
                    let at = |x: i32, y: i32| there(&was, s, i + x, j + y);
                    c[s * SIDE * SIDE + j as usize * SIDE + i as usize] = (at(0, 0) * 4.0 + at(-1, 0) + at(1, 0) + at(0, -1) + at(0, 1)) / 8.0;
                }
            }
        }
        Far { cells: c.iter().map(|v| if *v <= 0.0 { 1.0 } else { v.clamp(0.22, 1.2) }).collect(), half: Vec3::splat(9.0) }
    }
    /// The same of somebody of whom one only has the corners.
    pub fn of(p: impl IntoIterator<Item = Vec3>) -> Far {
        Far::of_faces(p.into_iter().map(|p| [p; 3]))
    }
    pub fn at(&self, d: Vec3) -> f32 {
        let (s, u, v) = side(d);
        let (x, y) = ((u * SIDE as f32 - 0.5).clamp(0.0, SIDE as f32 - 1.001), (v * SIDE as f32 - 0.5).clamp(0.0, SIDE as f32 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let (a, b) = (x - i as f32, y - j as f32);
        let c = |i: usize, j: usize| self.cells[s * SIDE * SIDE + j * SIDE + i];
        (c(i, j) * (1.0 - a) + c(i + 1, j) * a) * (1.0 - b) + (c(i, j + 1) * (1.0 - a) + c(i + 1, j + 1) * a) * b
    }
}

/// Three numbers, 0..1, that belong to a point of a lattice.
fn lots(c: IVec3, seed: u32) -> Vec3 {
    let mut h = (c.x as u32).wrapping_mul(0x8DA6_B343) ^ (c.y as u32).wrapping_mul(0xD816_3841) ^ (c.z as u32).wrapping_mul(0xCB1A_B31F) ^ seed;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    Vec3::new((h & 1023) as f32, (h >> 10 & 1023) as f32, (h >> 20 & 1023) as f32) / 1023.0
}

/// What is hard breaks into plates when it is folded, and what is soft lies in pleats: which plate a place is on, and how far from its edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plate {
    /// metres to the nearest fold
    pub edge: f32,
    /// three numbers of its own, and those of the one beyond the fold
    pub own: Vec3,
    pub other: Vec3,
    /// which way that lies
    pub to: Vec3,
    /// where in the plate, from its middle, metres
    pub at: Vec3,
}
/// How large a plate is, metres: broad and low, for the weight came from above.
pub const PLATE: Vec3 = Vec3::new(0.150, 0.085, 0.150);

pub fn plate(p: Vec3, seed: u32) -> Plate {
    // (askew, or the folds would run along the walls)
    let q = Vec3::new(p.x + 0.31 * p.y, p.y - 0.22 * p.x + 0.17 * p.z, p.z - 0.27 * p.y) / PLATE;
    let c = q.floor();
    let ic = c.as_ivec3();
    let (mut best, mut mid, mut own) = (1e9f32, Vec3::ZERO, Vec3::ZERO);
    for k in 0..27 {
        let o = IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
        let r = lots(ic + o, seed);
        let m = c + o.as_vec3() + 0.12 + r * 0.76;
        let d = ((q - m) * PLATE).length_squared();
        if d < best { (best, mid, own) = (d, m, r); }
    }
    let (mut edge, mut other, mut to) = (1e9f32, own, Vec3::Y);
    for k in 0..27 {
        let o = IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
        let r = lots(ic + o, seed);
        let m = c + o.as_vec3() + 0.12 + r * 0.76;
        let w = (m - mid) * PLATE;
        let l = w.length();
        if l < 1e-4 { continue; }
        let n = w / l;
        let d = ((mid + m) * 0.5 - q).dot(n / PLATE * 1.0) ;
        let d = { let _ = d; (((mid + m) * 0.5 - q) * PLATE).dot(n) };
        if d < edge { (edge, other, to) = (d, r, n); }
    }
    Plate { edge, own, other, to, at: (q - mid) * PLATE }
}

/// Walls that come nearer.
#[derive(Clone, Debug, PartialEq)]
pub struct Press {
    /// the middle of the chamber, and which way it stands
    pub room: Affine3A,
    /// half the size of what was put in, and half the way between the walls now
    pub from: Vec3,
    pub now: Vec3,
    /// how far what is inside has been driven into the corners, 0..1: the last of the stroke
    pub fill: f32,
    pub seed: u64,
    pub far: Option<Far>,
    /// how deep the folds are, metres
    pub deep: f32,
}
impl Default for Press {
    fn default() -> Press {
        Press { room: Affine3A::IDENTITY, from: Vec3::splat(9.0), now: Vec3::splat(9.0), fill: 0.0, seed: 0, far: None, deep: 0.012 }
    }
}
/// What is outside of that share of the way to the wall is flat against it, all of it, one thing on another, no thicker than `SKIN` of the way.
pub const OUTER: f32 = 0.70;
pub const SKIN: f32 = 0.016;

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Press {
    /// As a machine's score has it just now (`Held::crush`).
    pub fn of(c: &crate::body::Crush, seed: u64, far: Option<Far>) -> Press {
        // (walls that have not come to them yet do nothing)
        let from = far.as_ref().map_or(c.from, |f| c.from.min(f.half));
        Press { room: c.room, from, now: c.now, fill: c.fill, seed, far, ..Press::default() }
    }
    /// Somebody who has been folded up in there, as so many corners: how large they are, and what stands out how far when the walls have shut.
    pub fn measure(c: &crate::body::Crush, corners: &[Vec3]) -> Far {
        let back = c.room.inverse();
        let q: Vec<Vec3> = corners.iter().map(|p| back.transform_point3(*p)).collect();
        let half = q.iter().fold(Vec3::ZERO, |m, p| m.max(p.abs())) * 1.01;
        let p = Press { from: c.from.min(half), now: c.now, ..Press::default() };
        Far { half, ..Far::of(q.iter().map(|q| p.inside(*q) / c.now)) }
    }
    fn own(&self) -> u32 {
        (crate::dice::mix(self.seed) >> 32) as u32
    }
    /// Where a corner of theirs has got to.
    pub fn at(&self, p: Vec3) -> Vec3 {
        let q = self.room.inverse().transform_point3(p);
        self.room.transform_point3(self.inside(q))
    }
    /// The same in the chamber's own directions.
    pub fn inside(&self, p: Vec3) -> Vec3 {
        let mut q = p;
        for i in 0..3 {
            let (e, h) = (self.from[i], self.now[i]);
            if h >= e { continue; }
            // what is near the wall is packed six times as tight; what is further in has not noticed yet
            let b = (e - (e - h) * 1.2).max(0.0);
            let a = p[i].abs().min(e * 1.3);
            let to = if a <= b { a } else { b + (a - b) * (h - b).max(0.0) / (e - b).max(1e-4) };
            q[i] = to.min(h) * p[i].signum();
        }
        // driven into the corners: whatever is outermost there is at the wall in the end, and flat
        if self.fill > 0.0 {
            let s = q / self.now;
            let m = s.abs().max_element();
            if m > 1e-3 {
                let out = self.far.as_ref().map(|f| f.at(s)).unwrap_or(1.0);
                let t = (m / out.max(0.2)).min(1.25);
                let mut u = if t < OUTER { t * (1.0 - SKIN) / OUTER } else { 1.0 - SKIN + SKIN * ((t - OUTER) / (1.25 - OUTER)) };
                // and folded: plates that lie over one another, and a groove where they meet
                let f = plate(p, self.own());
                let groove = (1.0 - f.edge / 0.016).clamp(0.0, 1.0);
                let sunk = self.deep * (groove * (0.35 + 0.65 * f.other.x) + 0.55 * f.own.y * f.own.y);
                u -= sunk / self.now.max_element();
                q = (s / m * (m + (u - m) * self.fill)).clamp(Vec3::splat(-1.0), Vec3::ONE) * self.now;
            }
        }
        q
    }
    /// What there is to see at a place that was at `p` and has got to `q`: how much of its own colour is left, what is laid over that, and which way it
    /// looks. `geo` is how it would look by itself; `face`: it is part of a face, and that has to be known again.
    pub fn look(&self, p: Vec3, q: Vec3, geo: Vec3, face: bool) -> ([f32; 3], [f32; 3], Vec3) {
        let s = q / self.now;
        let a = s.abs();
        let m = a.max_element();
        let (wall, half) = if a.x >= a.y && a.x >= a.z { (Vec3::X * s.x.signum(), self.now.x) } else if a.y >= a.z { (Vec3::Y * s.y.signum(), self.now.y) } else { (Vec3::Z * s.z.signum(), self.now.z) };
        let under = (1.0 - m).max(0.0) * half;
        let f = plate(p, self.own());
        let k = self.fill * if face { 0.45 } else { 1.0 };
        // what lies under something else is in its shadow; and where nothing has been driven to the wall it is dark
        let mut c = 1.0 - 0.92 * step(0.008, 0.045, under) * k;
        let over = f.own.x > f.other.x;
        let torn = f.own.z + f.other.z > 1.15;
        let line = f.edge;
        if over {
            if line < 0.007 { c *= 1.0 + 0.30 * k; }
        } else {
            let w = if torn { 0.020 } else { 0.009 };
            c *= 1.0 - k * 0.85 * (1.0 - step(w * 0.4, w, line));
        }
        c *= 1.0 + k * 0.22 * (f.own.y - 0.5);
        let n = (geo * 0.35 + wall * 0.65 + (f.own - 0.5) * 0.35).normalize_or(wall);
        let n = geo.lerp(n, self.fill).normalize_or(wall);
        ([c; 3], [0.0; 3], n)
    }
}

/// Folded up as small as somebody goes: knees to the chest, arms before the shins, and the face looking out over them.
pub fn folded(b: &Build, has: u8, seat: Affine3A) -> Body {
    let mut out = Body { at: [Affine3A::IDENTITY; NJ], has, tall: b.tall };
    let bow = |deg: f32| Quat::from_rotation_x(-deg.to_radians());
    let rx = |deg: f32| Quat::from_rotation_x(deg.to_radians());
    let on = |p: Affine3A, d: Vec3, q: Quat| p * Affine3A::from_rotation_translation(q, d);
    let hips = seat * Affine3A::from_quat(bow(-6.0));
    out.at[J::Seat as usize] = hips;
    let chest = on(hips, bow(60.0) * b.from(J::Seat, J::Chest), bow(120.0));
    out.at[J::Chest as usize] = chest;
    let neck = on(chest, b.from(J::Chest, J::Neck), bow(-59.0));
    out.at[J::Neck as usize] = neck;
    let head = on(neck, Vec3::ZERO, bow(-56.0));
    out.at[J::Head as usize] = on(head, b.from(J::Neck, J::Head), Quat::IDENTITY);
    out.at[J::Face as usize] = on(head, b.from(J::Neck, J::Face), Quat::IDENTITY);
    for (s, sh, el, wr, ha) in [(-1.0f32, J::ShoulderL, J::ElbowL, J::WristL, J::HandL), (1.0, J::ShoulderR, J::ElbowR, J::WristR, J::HandR)] {
        let u = on(chest, b.from(J::Chest, sh), Quat::from_rotation_z((s * 28.0).to_radians()) * rx(97.0));
        let f = on(u, b.from(sh, el), Quat::from_rotation_y((s * 60.0).to_radians()) * rx(150.0));
        out.at[sh as usize] = u;
        out.at[el as usize] = f;
        out.at[wr as usize] = on(f, b.from(el, wr), Quat::IDENTITY);
        out.at[ha as usize] = on(f, b.from(el, ha), Quat::IDENTITY);
    }
    for (s, hi, kn, an) in [(-1.0f32, J::HipL, J::KneeL, J::AnkleL), (1.0, J::HipR, J::KneeR, J::AnkleR)] {
        let t = on(hips, b.from(J::Seat, hi), Quat::from_rotation_z((s * 4.0).to_radians()) * rx(135.0));
        let k = on(t, b.from(hi, kn), rx(-155.0));
        out.at[hi as usize] = t;
        out.at[kn as usize] = k;
        out.at[an as usize] = on(k, b.from(kn, an), rx(26.0));
    }
    out
}
/// Between two ways of lying there.
pub fn between(a: &Body, b: &Body, k: f32) -> Body {
    let mut out = a.clone();
    for i in 0..NJ {
        let ((_, qa, pa), (_, qb, pb)) = (a.at[i].to_scale_rotation_translation(), b.at[i].to_scale_rotation_translation());
        out.at[i] = Affine3A::from_rotation_translation(qa.slerp(qb, k), pa.lerp(pb, k));
    }
    out
}
/// How large a cube somebody makes who takes up so much room folded (half sizes): one of three, as the moulds are.
pub fn cube(half: Vec3) -> f32 {
    let v = (half.x * half.y * half.z * 8.0).cbrt() * 0.75;
    if v < 0.56 { 0.5 } else if v < 0.85 { 0.75 } else { 1.0 }
}
/// The box round some corners: its middle, and half its size.
pub fn room(p: impl IntoIterator<Item = Vec3>) -> (Vec3, Vec3) {
    let (lo, hi) = crate::kit::boxed(p);
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}
