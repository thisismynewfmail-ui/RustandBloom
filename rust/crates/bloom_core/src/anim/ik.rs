//! Springs and analytic two-bone inverse kinematics.

use glam::{Mat3, Quat, Vec3};

/// Critically damped follower: no overshoot, frame-rate independent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Follow<T> {
    pub x: T,
    pub v: T,
}

macro_rules! follow {
    ($t:ty) => {
        impl Follow<$t> {
            /// `half` is roughly the time to close half the gap.
            pub fn to(&mut self, goal: $t, half: f32, dt: f32) -> $t {
                let y = (4.0 * 0.693_147_2) / (half * 2.0 + 1e-5);
                let y = y * 0.5;
                let j0 = self.x - goal;
                let j1 = self.v + j0 * y;
                let e = (-y * dt).exp();
                self.x = goal + (j0 + j1 * dt) * e;
                self.v = (self.v - j1 * (y * dt)) * e;
                self.x
            }
        }
    };
}
follow!(f32);
follow!(Vec3);
impl<T: Default> Follow<T> {
    pub fn at(x: T) -> Self {
        Follow { x, v: T::default() }
    }
}

/// Underdamped spring that wobbles after an impulse, for flinches and recoil.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wobble {
    pub x: Vec3,
    pub v: Vec3,
}
impl Wobble {
    pub fn kick(&mut self, v: Vec3) {
        self.v += v;
    }
    pub fn step(&mut self, freq: f32, damp: f32, dt: f32) -> Vec3 {
        let w = freq * std::f32::consts::TAU;
        let n = (dt * 120.0).ceil().max(1.0) as i32;
        let h = dt / n as f32;
        for _ in 0..n {
            let a = -self.x * w * w - self.v * 2.0 * damp * w;
            self.v += a * h;
            self.x += self.v * h;
        }
        self.x
    }
}

/// Rotation whose +Y is `up` and whose +Z is as close to `back` as possible.
pub fn basis(up: Vec3, back: Vec3) -> Quat {
    let y = up.normalize_or(Vec3::Y);
    let mut x = y.cross(back);
    if x.length_squared() < 1e-8 {
        x = y.cross(if y.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z });
    }
    let x = x.normalize();
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

pub struct Limb {
    pub upper: Quat,
    pub lower: Quat,
    pub mid: Vec3,
    pub end: Vec3,
}

/// Solve a limb whose rest pose hangs along `rest_u` then `rest_l`.
/// `bend` is the direction the middle joint pushes toward. Knees bend to the front
/// of the limb, elbows to its back: `knee` picks which way the limb faces.
pub fn limb(a: Vec3, target: Vec3, bend: Vec3, rest_u: Vec3, rest_l: Vec3, knee: bool) -> Limb {
    let (l1, l2) = (rest_u.length(), rest_l.length());
    let d = target - a;
    // (of a limb that is all one piece there is only one length)
    let far = (l1 + l2) * 0.9995;
    let dist = d.length().clamp(((l1 - l2).abs() + 0.05 * l1).min(far), far);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let ca = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    let sa = (1.0 - ca * ca).sqrt();
    let mut b = bend - dir * bend.dot(dir);
    if b.length_squared() < 1e-6 {
        b = dir.cross(Vec3::X);
        if b.length_squared() < 1e-6 {
            b = Vec3::NEG_Z;
        }
    }
    let b = b.normalize();
    let mid = a + (dir * ca + b * sa) * l1;
    let end = a + dir * dist;
    let z = if knee { -b } else { b };
    let fix = |r: Vec3| basis(-r, Vec3::Z).inverse();
    Limb {
        upper: basis(a - mid, z) * fix(rest_u),
        lower: basis(mid - end, z) * fix(rest_l),
        mid,
        end,
    }
}

/// The same for a leg that folds as far as it is asked to. With a thigh that is longer than the shin the knee gets past the
/// ankle at the bottom of it, and there `limb` turns the shin round about itself, foot and all; this does not.
pub fn folds(a: Vec3, target: Vec3, bend: Vec3, rest_u: Vec3, rest_l: Vec3, knee: bool) -> Limb {
    let mut l = limb(a, target, bend, rest_u, rest_l, knee);
    let dir = (l.end - a).normalize_or(Vec3::NEG_Y);
    let out = (l.mid - a) - dir * (l.mid - a).dot(dir);
    if (l.mid - l.end).cross(out).dot((a - l.mid).cross(out)) < 0.0 {
        l.lower = l.lower * Quat::from_axis_angle(rest_l.normalize_or(Vec3::NEG_Y), std::f32::consts::PI);
    }
    l
}

/// Limit a rotation to at most `max` radians.
pub fn clamp_rot(q: Quat, max: f32) -> Quat {
    let q = if q.w < 0.0 { -q } else { q };
    let (axis, ang) = q.to_axis_angle();
    if ang > max { Quat::from_axis_angle(axis, max) } else { q }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Down into the deepest crouch there is and up again: the shin goes over with the thigh, and never turns round.
    #[test]
    fn a_shin_stays_the_right_way_round() {
        let (u, l) = (Vec3::new(0.0, -10.0, 0.0), Vec3::new(0.0, -8.0, 0.0));
        let mut was: Option<Quat> = None;
        for n in 0..=100 {
            let far = 17.5 - 15.0 * n as f32 / 100.0;
            let r = folds(Vec3::ZERO, Vec3::new(0.3, -far, 0.4), Vec3::NEG_Z, u, l, true);
            assert!((r.upper * u + r.lower * l - r.end).length() < 0.01, "{far}");
            if let Some(w) = was {
                assert!(w.angle_between(r.lower).to_degrees() < 14.0, "at {far:.1} it turns by {:.0}", w.angle_between(r.lower).to_degrees());
            }
            was = Some(r.lower);
        }
    }
    #[test]
    fn limb_reaches() {
        let (u, l) = (Vec3::new(-0.3, -10.0, 0.0), Vec3::new(0.0, -9.0, 0.0));
        for i in 0..200 {
            let t = i as f32 * 0.37;
            let goal = Vec3::new(t.sin() * 9.0, -12.0 + (t * 1.7).cos() * 5.0, (t * 0.6).sin() * 9.0);
            for knee in [true, false] {
                let bend = if knee { Vec3::NEG_Z } else { Vec3::Z };
                let r = limb(Vec3::ZERO, goal, bend, u, l, knee);
                let mid = r.upper * u;
                let end = mid + r.lower * l;
                assert!((mid - r.mid).length() < 0.01, "{mid} {}", r.mid);
                assert!((end - r.end).length() < 0.01);
                if goal.length() < 18.9 {
                    assert!((end - goal).length() < 0.05, "{end} {goal}");
                }
            }
        }
    }
    #[test]
    fn follow_converges_without_overshoot() {
        let mut f = Follow::at(0.0f32);
        for _ in 0..240 {
            assert!(f.to(1.0, 0.1, 1.0 / 60.0) <= 1.0001);
        }
        assert!((f.x - 1.0).abs() < 1e-3);
    }
}
