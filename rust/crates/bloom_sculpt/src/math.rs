//! Lines and lumps: everything that is drawn here is a smooth line through a few places, or a soft lump on one.

use glam::{Quat, Vec2, Vec3};
pub use std::f32::consts::{PI, TAU};

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// From nought to one between two places, easily.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// The same, and as easily in its bend: for surfaces, where one sees that.
pub fn ease5(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
/// A lump: one in the middle, nought from `1` on, and smooth all the way.
pub fn lump(x: f32) -> f32 {
    let t = 1.0 - x * x;
    if t <= 0.0 { 0.0 } else { t * t }
}
/// One that never quite ends.
pub fn bell(x: f32) -> f32 {
    // (out there nothing is left of it, and it is asked for far more often than it is there)
    let q = x * x;
    if q > 13.0 { 0.0 } else { (-q).exp() }
}
/// The larger of the two, and round where they meet.
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = ((k - (a - b).abs()) / k).max(0.0);
    a.max(b) + h * h * k * 0.25
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    -smax(-a, -b, k)
}
/// A power that keeps its sign.
pub fn spow(v: f32, e: f32) -> f32 {
    v.signum() * v.abs().powf(e)
}

/// A number for a place, 0..1, always the same one.
pub fn hash(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77).rotate_left(13) ^ (s as u32).wrapping_mul(0xC2B2_AE3D).rotate_left(7) ^ 0x5B;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFF_FFFF) as f32 / 16_777_216.0
}
/// Soft hills and hollows, 0..1, about one of them to a step.
pub fn hills(x: f32, y: f32, s: i32) -> f32 {
    let (i, j) = (down(x), down(y));
    let (u, v) = (x - i as f32, y - j as f32);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    // (`hash` of its four corners: most of that is the same for two of them, or for all)
    const A: u32 = 0x9E37_79B1;
    const B: u32 = 0x85EB_CA77;
    let (ax, by) = ((i as u32).wrapping_mul(A), (j as u32).wrapping_mul(B));
    let c = (s as u32).wrapping_mul(0xC2B2_AE3D).rotate_left(7) ^ 0x5B;
    let (b0, b1) = (by.rotate_left(13) ^ c, by.wrapping_add(B).rotate_left(13) ^ c);
    let ax1 = ax.wrapping_add(A);
    let end = |h: u32| { let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D); let h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39); ((h ^ (h >> 15)) & 0xFF_FFFF) as f32 / 16_777_216.0 };
    lerp(lerp(end(ax ^ b0), end(ax1 ^ b0), u), lerp(end(ax ^ b1), end(ax1 ^ b1), u), v)
}
/// The whole number under it.
fn down(x: f32) -> i32 {
    let i = x as i32;
    i - ((i as f32) > x) as i32
}
/// The same with smaller ones on them.
pub fn rough(x: f32, y: f32, s: i32) -> f32 {
    hills(x, y, s) * 0.57 + hills(x * 2.1 + 7.3, y * 2.1 + 3.1, s + 1) * 0.28 + hills(x * 4.3 + 1.9, y * 4.3 + 9.7, s + 2) * 0.15
}

/// Dice, for whatever is to look as if nobody had measured it.
#[derive(Clone, Debug)]
pub struct Dice(pub u64);
impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        lerp(a, b, self.f())
    }
}

/// A smooth line through `(where, how much)`: it never overshoots.
#[derive(Clone, Debug, Default)]
pub struct Curve {
    x: Vec<f32>,
    y: Vec<f32>,
    m: Vec<f32>,
}
impl Curve {
    pub fn new(pts: &[(f32, f32)]) -> Curve {
        let (x, y): (Vec<f32>, Vec<f32>) = pts.iter().copied().unzip();
        let n = x.len();
        debug_assert!(n > 0 && x.windows(2).all(|w| w[1] > w[0]), "the places go upwards: {x:?}");
        if n < 2 { return Curve { m: vec![0.0; n], x, y }; }
        let d: Vec<f32> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / (x[i + 1] - x[i])).collect();
        let mut m = vec![0.0; n];
        (m[0], m[n - 1]) = (d[0], d[n - 2]);
        for i in 1..n - 1 {
            // (weighted by how long the pieces are: a short one beside a long one does not pull it about)
            let (h0, h1) = (x[i] - x[i - 1], x[i + 1] - x[i]);
            m[i] = if d[i - 1] * d[i] <= 0.0 { 0.0 } else { (h0 + h1) * 3.0 / ((2.0 * h1 + h0) / d[i - 1] + (h1 + 2.0 * h0) / d[i]) };
        }
        Curve { x, y, m }
    }
    pub fn at(&self, v: f32) -> f32 {
        let (xs, n) = (self.x.as_slice(), self.x.len());
        if n == 1 || v <= xs[0] { return self.y[0]; }
        if v >= xs[n - 1] { return self.y[n - 1]; }
        // (there are ten of them or so: one after the other is quickest)
        let mut i = 0;
        while i + 2 < n && xs[i + 1] <= v { i += 1; }
        let (x0, x1) = (xs[i], xs[i + 1]);
        let ([y0, y1], [m0, m1]) = ([self.y[i], self.y[i + 1]], [self.m[i], self.m[i + 1]]);
        let h = x1 - x0;
        let t = (v - x0) / h;
        let (t2, t3) = (t * t, t * t * t);
        y0 * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * h * (t3 - 2.0 * t2 + t) + y1 * (3.0 * t2 - 2.0 * t3) + m1 * h * (t3 - t2)
    }
    pub fn first(&self) -> f32 {
        self.x[0]
    }
    pub fn last(&self) -> f32 {
        self.x[self.x.len() - 1]
    }
}

/// A smooth way through places in space, walked at an even pace: nought at its beginning, one at its end.
#[derive(Clone, Debug)]
pub struct Path {
    p: Vec<Vec3>,
    /// how far along each of `p` is, and how long it is altogether
    at: Vec<f32>,
    pub long: f32,
}
impl Path {
    pub fn new(pts: &[Vec3]) -> Path {
        debug_assert!(pts.len() >= 2);
        const FINE: usize = 14;
        let n = pts.len();
        let get = |i: isize| -> Vec3 {
            if i < 0 { pts[0] * 2.0 - pts[1] } else if i as usize >= n { pts[n - 1] * 2.0 - pts[n - 2] } else { pts[i as usize] }
        };
        let mut p = Vec::with_capacity((n - 1) * FINE + 1);
        for i in 0..n - 1 {
            let q = [-1, 0, 1, 2].map(|k| get(i as isize + k));
            // (each piece takes as long as the root of its length: then no loop is thrown where two places are close together)
            let t = |a: Vec3, b: Vec3| (a - b).length().sqrt().max(1e-3);
            let (t0, t1) = (0.0, t(q[0], q[1]));
            let (t2, t3) = (t1 + t(q[1], q[2]), t1 + t(q[1], q[2]) + t(q[2], q[3]));
            for k in 0..FINE {
                let u = lerp(t1, t2, k as f32 / FINE as f32);
                let m = |a: Vec3, b: Vec3, x: f32, y: f32| a * ((y - u) / (y - x)) + b * ((u - x) / (y - x));
                let (a, b, c) = (m(q[0], q[1], t0, t1), m(q[1], q[2], t1, t2), m(q[2], q[3], t2, t3));
                p.push(m(m(a, b, t0, t2), m(b, c, t1, t3), t1, t2));
            }
        }
        p.push(pts[n - 1]);
        let mut at = Vec::with_capacity(p.len());
        let mut l = 0.0;
        for i in 0..p.len() {
            if i > 0 { l += (p[i] - p[i - 1]).length(); }
            at.push(l);
        }
        Path { p, at, long: l.max(1e-4) }
    }
    pub fn at(&self, t: f32) -> Vec3 {
        let l = t.clamp(0.0, 1.0) * self.long;
        let i = self.at.partition_point(|x| *x <= l).clamp(1, self.p.len() - 1) - 1;
        let h = (self.at[i + 1] - self.at[i]).max(1e-6);
        self.p[i].lerp(self.p[i + 1], ((l - self.at[i]) / h).clamp(0.0, 1.0))
    }
    /// Which way it goes there.
    pub fn way(&self, t: f32) -> Vec3 {
        let e = 0.02f32;
        (self.at((t + e).min(1.0)) - self.at((t - e).max(0.0))).normalize_or(Vec3::NEG_Y)
    }
}

/// A frame that runs along a way without spinning about it: across, out, along.
pub fn frames(path: &Path, n: usize, out: Vec3) -> Vec<(Vec3, Vec3, Vec3)> {
    let mut last = out;
    (0..n).map(|i| {
        let y = path.way(i as f32 / (n - 1).max(1) as f32);
        let z = (last - y * last.dot(y)).try_normalize().unwrap_or_else(|| y.any_orthonormal_vector());
        last = z;
        (y.cross(z).normalize_or(Vec3::X), z, y)
    }).collect()
}

pub fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
pub fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn rx(d: f32) -> Quat {
    Quat::from_rotation_x(d.to_radians())
}
pub fn ry(d: f32) -> Quat {
    Quat::from_rotation_y(d.to_radians())
}
pub fn rz(d: f32) -> Quat {
    Quat::from_rotation_z(d.to_radians())
}

/// How far a place is from a line between two others, and how far along it is, 0..1.
pub fn near(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    ((p - a - d * t).length(), t)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A curve goes through its places and never past them; a way is walked at an even pace.
    #[test]
    fn lines() {
        let c = Curve::new(&[(0.0, 1.0), (1.0, 3.0), (1.2, 3.0), (4.0, 0.5)]);
        for (x, y) in [(0.0, 1.0), (1.0, 3.0), (4.0, 0.5), (-5.0, 1.0), (9.0, 0.5)] { assert!((c.at(x) - y).abs() < 1e-5); }
        for i in 0..=400 { let v = c.at(i as f32 * 0.01); assert!((0.5 - 1e-4..=3.0 + 1e-4).contains(&v), "{v}"); }
        let p = Path::new(&[v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(1.0, 5.0, 0.0), v3(3.0, 5.0, 1.0)]);
        let steps: Vec<f32> = (0..40).map(|i| (p.at((i + 1) as f32 / 40.0) - p.at(i as f32 / 40.0)).length()).collect();
        let most = steps.iter().copied().fold(0.0, f32::max);
        assert!(steps.iter().all(|s| *s > most * 0.8), "{steps:?}");
        assert!((p.at(0.0) - v3(0.0, 0.0, 0.0)).length() < 1e-5 && (p.at(1.0) - v3(3.0, 5.0, 1.0)).length() < 1e-5);
    }
}

#[cfg(test)]
mod quick_tests {
    use super::*;
    /// What is made quicker is still the same.
    #[test]
    fn hills_are_made_of_the_same_numbers() {
        let slow = |x: f32, y: f32, s: i32| {
            let (i, j) = (x.floor(), y.floor());
            let (u, v) = (ease(0.0, 1.0, x - i), ease(0.0, 1.0, y - j));
            let h = |a: i32, b: i32| hash(i as i32 + a, j as i32 + b, s);
            lerp(lerp(h(0, 0), h(1, 0), u), lerp(h(0, 1), h(1, 1), u), v)
        };
        let mut d = Dice::new(7);
        for i in 0..20_000 {
            let (x, y, s) = (d.between(-90.0, 90.0), d.between(-90.0, 90.0), i - 9000);
            assert!((hills(x, y, s) - slow(x, y, s)).abs() < 1e-5, "{x} {y} {s}");
        }
        assert_eq!((down(-0.25), down(-3.0), down(2.99), down(0.0)), (-1, -3, 2, 0));
    }
}
