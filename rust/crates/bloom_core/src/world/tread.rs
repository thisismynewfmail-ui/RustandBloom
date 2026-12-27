//! Where feet, hooves and wheels have been: snow keeps it until more snow has come down, sand until the
//! wind has gone over it.
//!
//! A picture of the ground round the viewer, 64 metres square, eight texels to the metre. It goes round:
//! what is 64 metres farther on has the same texel, so nothing has to be moved as one walks, only a strip
//! wiped clean where new ground comes in. The shader (`trodden` in `voxel.gdshaderinc`) reads it by the
//! same rule. Nobody else knows of it, and it is not saved.

use glam::{Vec2, Vec3};

/// Texels to a side, and to a metre.
pub const S: i32 = 512;
pub const PER: f32 = 8.0;

pub struct Tread {
    pub v: Vec<u8>,
    /// the texel in the middle, in the world
    mid: (i32, i32),
    /// something to show
    pub dirty: bool,
    /// what filling is owed, for less than a whole step at a time
    owed: f32,
    marked: bool,
}
impl Default for Tread {
    fn default() -> Tread {
        Tread { v: vec![0; (S * S) as usize], mid: (0, 0), dirty: false, owed: 0.0, marked: false }
    }
}

impl Tread {
    #[inline]
    fn ix(x: i32, z: i32) -> usize {
        (z.rem_euclid(S) * S + x.rem_euclid(S)) as usize
    }
    pub fn at(&self, p: Vec3) -> u8 {
        self.v[Self::ix((p.x * PER).floor() as i32, (p.z * PER).floor() as i32)]
    }
    /// Keep the viewer in the middle: what comes in on one side is untouched.
    pub fn follow(&mut self, eye: Vec3) {
        let m = ((eye.x * PER).floor() as i32, (eye.z * PER).floor() as i32);
        let (dx, dz) = (m.0 - self.mid.0, m.1 - self.mid.1);
        if dx.abs().max(dz.abs()) < 16 {
            return;
        }
        if self.marked {
            if dx.abs() >= S || dz.abs() >= S {
                self.v.fill(0);
                self.marked = false;
            } else {
                let half = S / 2;
                let fresh = |old: i32, d: i32| if d > 0 { old + half..old + half + d } else { old - half + d..old - half };
                for x in fresh(self.mid.0, dx) {
                    for z in 0..S {
                        self.v[Self::ix(x, z)] = 0;
                    }
                }
                for z in fresh(self.mid.1, dz) {
                    let a = Self::ix(0, z);
                    self.v[a..a + S as usize].fill(0);
                }
            }
            self.dirty = true;
        }
        self.mid = m;
    }
    /// A foot, a hoof: `long` and `wide` in metres, pointing the way of `yaw`; `hard` 0..1.
    pub fn press(&mut self, p: Vec3, yaw: f32, long: f32, wide: f32, hard: f32) {
        let f = Vec2::new(-yaw.sin(), -yaw.cos());
        self.stroke(Vec2::new(p.x, p.z) - f * (long - wide).max(0.0) * 0.5, Vec2::new(p.x, p.z) + f * (long - wide).max(0.0) * 0.5, wide, hard);
    }
    /// A wheel from one place to another, or a sledge, or somebody dragged.
    pub fn roll(&mut self, a: Vec3, b: Vec3, wide: f32, hard: f32) {
        if (b - a).length() < 3.0 {
            self.stroke(Vec2::new(a.x, a.z), Vec2::new(b.x, b.z), wide, hard);
        }
    }
    fn stroke(&mut self, a: Vec2, b: Vec2, wide: f32, hard: f32) {
        let (a, b, r) = (a * PER, b * PER, wide * PER * 0.5);
        let (lo, hi) = ((a.min(b) - r - 1.0).floor().as_ivec2(), (a.max(b) + r + 1.0).ceil().as_ivec2());
        let mid = glam::IVec2::new(self.mid.0, self.mid.1);
        if (lo - mid).abs().max_element() > S / 2 - 4 || (hi - mid).abs().max_element() > S / 2 - 4 {
            return;
        }
        let ab = b - a;
        for z in lo.y..hi.y {
            for x in lo.x..hi.x {
                let q = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                let t = if ab.length_squared() > 1e-6 { ((q - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                let d = (q - a - ab * t).length() - r;
                // (less than a texel wide it still leaves something)
                let k = (0.75 - d).clamp(0.0, 1.0) * hard * 150.0;
                if k > 1.0 {
                    let v = &mut self.v[Self::ix(x, z)];
                    *v = v.saturating_add(k as u8);
                    self.dirty = true;
                    self.marked = true;
                }
            }
        }
    }
    /// Snow comes down in it, or the wind smooths it: `fast` a second, 1 being the whole of it.
    pub fn fill(&mut self, dt: f32, fast: f32) {
        if !self.marked {
            return;
        }
        self.owed += dt * fast * 255.0;
        if self.owed < 2.0 {
            return;
        }
        let k = self.owed as u8;
        self.owed = 0.0;
        let mut any = 0u8;
        for v in &mut self.v {
            *v = v.saturating_sub(k);
            any |= *v;
        }
        self.marked = any != 0;
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_stay_until_it_snows_or_one_has_gone_a_long_way() {
        let mut t = Tread::default();
        let me = Vec3::new(16_000.3, 70.0, 12_345.6);
        t.follow(me);
        t.press(me, 0.0, 0.30, 0.12, 1.0);
        assert!(t.at(me) > 90 && t.at(me + Vec3::X * 0.5) == 0);
        assert!(t.at(me - Vec3::Z * 0.12) > 60, "as long as a foot");
        t.dirty = false;
        // forty metres on it has gone, and does not turn up again on the other side
        t.follow(me + Vec3::X * 20.0);
        assert!(t.at(me) > 90, "still in the picture");
        t.follow(me + Vec3::X * 40.0);
        assert!(t.dirty && t.v.iter().all(|v| *v == 0));
        t.press(me + Vec3::X * 40.0, 1.0, 0.3, 0.12, 1.0);
        t.press(me, 1.0, 0.3, 0.12, 1.0);
        assert_eq!(t.at(me), 0, "too far off to be kept");
        for _ in 0..100 {
            t.fill(0.1, 0.05);
        }
        assert!(t.v.iter().all(|v| *v < 130) && t.marked);
        for _ in 0..200 {
            t.fill(0.1, 0.05);
        }
        assert!(!t.marked && t.v.iter().all(|v| *v == 0), "snowed over");
        t.follow(me);
        t.roll(me, me + Vec3::new(1.5, 0.0, 0.4), 0.09, 0.8);
        assert!(t.at(me + Vec3::new(0.75, 0.0, 0.2)) > 40);
    }
}
