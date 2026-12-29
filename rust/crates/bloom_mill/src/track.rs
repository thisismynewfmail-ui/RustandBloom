//! The ways things travel on: rails, belts, chains of cups, chutes. A way is a row of points with its corners rounded off; whoever is on it is so
//! many metres along it. The simulation moves people along these, and the picture draws them there: both ask here.

use glam::{Affine3A, Mat3, Vec3};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pts: Vec<Vec3>,
    /// how far along each point is
    sum: Vec<f32>,
    pub closed: bool,
}

impl Track {
    /// Through these points, its corners rounded with such a radius as far as there is room. A closed one comes back to its first point.
    pub fn new(p: &[Vec3], round: f32, closed: bool) -> Track {
        let mut p: Vec<Vec3> = p.to_vec();
        p.dedup_by(|a, b| a.distance_squared(*b) < 1e-6);
        if closed && p.len() > 2 && p[0].distance_squared(p[p.len() - 1]) < 1e-6 { p.pop(); }
        let n = p.len();
        let mut out: Vec<Vec3> = vec![];
        for i in 0..n {
            let ends = !closed && (i == 0 || i + 1 == n);
            if ends || n < 3 { out.push(p[i]); continue; }
            let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (u, v) = (a - b, c - b);
            let r = round.min(u.length() * 0.48).min(v.length() * 0.48);
            if r < 0.02 || u.normalize_or_zero().dot(v.normalize_or_zero()) < -0.999 { out.push(b); continue; }
            let (s, e) = (b + u.normalize() * r, b + v.normalize() * r);
            for k in 0..=6 {
                let t = k as f32 / 6.0;
                out.push(s * (1.0 - t) * (1.0 - t) + b * 2.0 * t * (1.0 - t) + e * t * t);
            }
        }
        if closed { out.push(out[0]); }
        let mut sum = vec![0.0];
        for w in out.windows(2) { sum.push(sum[sum.len() - 1] + (w[1] - w[0]).length()); }
        Track { pts: out, sum, closed }
    }
    pub fn long(&self) -> f32 {
        *self.sum.last().unwrap_or(&0.0)
    }
    pub fn points(&self) -> &[Vec3] {
        &self.pts
    }
    /// Where one is so many metres along it, and which way it goes there.
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let s = if self.closed { s.rem_euclid(self.long().max(1e-3)) } else { s.clamp(0.0, self.long()) };
        let k = self.sum.partition_point(|q| *q <= s).clamp(1, self.pts.len().max(2) - 1);
        let (a, b) = (self.pts[k - 1], self.pts[k]);
        let l = (self.sum[k] - self.sum[k - 1]).max(1e-5);
        (a.lerp(b, (s - self.sum[k - 1]) / l), (b - a) / l)
    }
    /// The same, for something that travels on it: it looks (-z) where it goes, its feet down.
    pub fn frame(&self, s: f32) -> Affine3A {
        let (p, d) = self.at(s);
        let d = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::NEG_Z);
        Affine3A::from_mat3_translation(Mat3::from_cols(d.cross(Vec3::Y), Vec3::Y, -d), p)
    }
    /// How far along it somebody is who stands there; and how far off it.
    pub fn near(&self, p: Vec3) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for (i, w) in self.pts.windows(2).enumerate() {
            let d = w[1] - w[0];
            let t = ((p - w[0]).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let off = p.distance(w[0] + d * t);
            if off < best.1 { best = (self.sum[i] + d.length() * t, off); }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever goes along it so many metres has gone so many metres, round corners as well.
    #[test]
    fn a_metre_is_a_metre() {
        let t = Track::new(&[Vec3::ZERO, Vec3::new(8.0, 0.0, 0.0), Vec3::new(8.0, -3.0, 9.0), Vec3::new(0.0, -7.0, 9.0)], 1.2, false);
        for i in 0..(t.long() * 4.0) as i32 - 1 {
            let (a, b) = (t.at(i as f32 * 0.25).0, t.at((i + 1) as f32 * 0.25).0);
            assert!((a.distance(b) - 0.25).abs() < 0.03, "{i}: {}", a.distance(b));
        }
        let (s, off) = t.near(t.at(11.3).0);
        assert!((s - 11.3).abs() < 0.05 && off < 0.01);
    }
    /// A ring has no end.
    #[test]
    fn round_and_round() {
        let t = Track::new(&[Vec3::ZERO, Vec3::X * 5.0, Vec3::new(5.0, 0.0, 5.0), Vec3::Z * 5.0], 1.0, true);
        assert!(t.at(t.long() + 1.0).0.distance(t.at(1.0).0) < 1e-3);
    }
}
