//! What becomes of somebody between platens, jaws and blades: their own shape, their own paint, somewhere else.
//!
//! Nothing is swapped for anything. Every corner of the real body is asked where it goes ([`Press::at`]), and goes there; so whatever they had on,
//! whatever was missing, is there in the cube, and if the head is in it, so is the face, and it goes on looking about. The game does the same in the
//! vertex shader while the platens close (`godot/shaders/pressed.gdshaderinc` is this file once more), and once here when they have shut.

use crate::body::{Body, Build, J, NJ};
use crate::dice::mix;
use glam::{Affine3A, Mat3, Quat, Vec3};

/// How far out the outermost of something is, in every direction, as a table on the six sides of a box.
#[derive(Clone, Debug)]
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

impl Far {
    /// `p` in shares of the half size of the box, each corner with its own middle at nought.
    pub fn of(p: impl IntoIterator<Item = Vec3>) -> Far {
        let mut c = vec![0.0f32; 6 * SIDE * SIDE];
        for q in p {
            let (s, u, v) = side(q);
            let (i, j) = (((u * SIDE as f32) as usize).min(SIDE - 1), ((v * SIDE as f32) as usize).min(SIDE - 1));
            let far = q.abs().max_element();
            let k = &mut c[s * SIDE * SIDE + j * SIDE + i];
            *k = k.max(far);
        }
        // holes are filled from beside them, and the whole made a little smoother: a wall has no single peaks
        for _ in 0..SIDE {
            let was = c.clone();
            for s in 0..6 {
                for j in 0..SIDE {
                    for i in 0..SIDE {
                        let at = |i: isize, j: isize| if i < 0 || j < 0 || i >= SIDE as isize || j >= SIDE as isize { 0.0 } else { was[s * SIDE * SIDE + j as usize * SIDE + i as usize] };
                        if at(i as isize, j as isize) <= 0.0 {
                            let n = [at(i as isize - 1, j as isize), at(i as isize + 1, j as isize), at(i as isize, j as isize - 1), at(i as isize, j as isize + 1)];
                            let k = n.iter().filter(|v| **v > 0.0).count();
                            if k > 0 { c[s * SIDE * SIDE + j * SIDE + i] = n.iter().sum::<f32>() / k as f32; }
                        }
                    }
                }
            }
        }
        let was = c.clone();
        for s in 0..6 {
            for j in 0..SIDE {
                for i in 0..SIDE {
                    let at = |i: isize, j: isize| was[s * SIDE * SIDE + j.clamp(0, SIDE as isize - 1) as usize * SIDE + i.clamp(0, SIDE as isize - 1) as usize];
                    let (x, y) = (i as isize, j as isize);
                    c[s * SIDE * SIDE + j * SIDE + i] = (at(x, y) * 4.0 + at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1)) / 8.0;
                }
            }
        }
        Far { cells: c.iter().map(|v| if *v <= 0.0 { 1.0 } else { v.clamp(0.25, 1.2) }).collect(), half: Vec3::splat(9.0) }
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

/// Walls that come nearer.
#[derive(Clone, Debug)]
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
}
impl Press {
    /// As a machine's score has it just now (`Held::crush`).
    pub fn of(c: &crate::body::Crush, seed: u64, far: Option<Far>) -> Press {
        // (walls that have not come to them yet do nothing)
        let from = far.as_ref().map_or(c.from, |f| c.from.min(f.half));
        Press { room: c.room, from, now: c.now, fill: c.fill, seed, far }
    }
    /// Somebody who has been folded up in there, as so many corners: how large they are, and what stands out how far when the walls have shut.
    pub fn measure(c: &crate::body::Crush, corners: &[Vec3]) -> Far {
        let back = c.room.inverse();
        let q: Vec<Vec3> = corners.iter().map(|p| back.transform_point3(*p)).collect();
        let half = q.iter().fold(Vec3::ZERO, |m, p| m.max(p.abs())) * 1.01;
        let p = Press { room: Affine3A::IDENTITY, from: c.from.min(half), now: c.now, fill: 0.0, seed: 0, far: None };
        Far { half, ..Far::of(q.iter().map(|q| p.inside(*q) / c.now)) }
    }
    /// Where a corner of theirs has got to.
    pub fn at(&self, p: Vec3) -> Vec3 {
        let q = self.room.inverse().transform_point3(p);
        self.room.transform_point3(self.inside(q))
    }
    /// The same in the chamber's own directions.
    pub fn inside(&self, p: Vec3) -> Vec3 {
        let mut q = p;
        let mut packed = Vec3::ZERO;
        for i in 0..3 {
            let (e, h) = (self.from[i], self.now[i]);
            if h >= e { continue; }
            // what is near the wall is packed six times as tight; what is further in has not noticed yet
            let b = (e - (e - h) * 1.2).max(0.0);
            let a = p[i].abs().min(e * 1.3);
            let to = if a <= b { a } else { b + (a - b) * (h - b).max(0.0) / (e - b).max(1e-4) };
            packed[i] = (a - to).max(0.0);
            q[i] = to.min(h) * p[i].signum();
        }
        let hard = packed.max_element();
        // driven into the corners: whatever is outermost there is at the wall in the end
        if self.fill > 0.0 {
            let s = q / self.now;
            let m = s.abs().max_element();
            if m > 1e-3 {
                let out = self.far.as_ref().map(|f| f.at(s)).unwrap_or(1.0);
                let k = 1.0 + (1.0 / out.max(0.2) - 1.0) * self.fill;
                q = (s * k).clamp(Vec3::splat(-1.0), Vec3::ONE) * self.now;
            }
        }
        // and creased: flat pieces with sharp folds between them
        if hard > 0.004 {
            let h = |i: u64| (mix(self.seed ^ i * 77) >> 40) as f32 / 16_777_216.0;
            let fold = |i: u64| { let d = Vec3::new(h(i) - 0.5, h(i + 9) - 0.5, h(i + 18) - 0.5).normalize_or(Vec3::X); let x = p.dot(d) * (5.0 + 4.0 * h(i + 27)) + h(i + 36); (x - x.floor() - 0.5).abs() * 4.0 - 1.0 };
            let much = (hard * 6.0).min(1.0) * 0.012;
            let n = Vec3::new(fold(1), fold(2), fold(3)) * much;
            // (not through the wall, which would be seen)
            q = (q + n).clamp(-self.now, self.now);
        }
        q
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
#[allow(dead_code)]
fn _m(_: Mat3) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::WHOLE;

    /// Whatever goes in is between the walls when they have shut, and what was further out than something else still is.
    #[test]
    fn nothing_goes_through_the_walls_or_through_anything() {
        let p = Press { room: Affine3A::IDENTITY, from: Vec3::new(0.26, 0.33, 0.33), now: Vec3::splat(0.25), fill: 0.0, seed: 3, far: None };
        let mut last = -1.0;
        for i in 0..100 {
            let q = p.inside(Vec3::new(0.0, i as f32 / 100.0 * 0.33, 0.0));
            assert!(q.abs().max_element() <= 0.2501, "{q}");
            assert!(q.y >= last - 0.03, "{i}: {} after {last}", q.y);
            last = q.y;
        }
    }
    /// Folded, they fit into something the size of a tea chest.
    #[test]
    fn they_fold_up_small() {
        let b = folded(&Build::of(1.65), WHOLE, Affine3A::IDENTITY);
        let (_, h) = room(J::ALL.iter().map(|j| b.pos(*j)));
        assert!(h.max_element() < 0.36, "{h}");
    }
}
