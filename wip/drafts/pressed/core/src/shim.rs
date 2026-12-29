use crate::body::shape::PX;
use crate::droid::*;
use glam::Vec3;
pub type Id = u32;
impl Limb {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.first);
        re(&mut self.soul);
    }
    /// From new to as good as `v`, 5 as it left the works .. 1 the frame and not much more .. 0 broken.
    fn age_to(&mut self, v: f32) {
        // (a hair less, so that what is rounded is rounded down)
        self.wear_by(((5.0 - v.clamp(0.0, 5.0)) * 100.0 + 0.3) * self.class.tough());
    }
}
impl Lump {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.limb.rename(re);
        self.on.iter_mut().flatten().for_each(|l| l.rename(re));
    }
    /// The box it fills, metres, hanging as it does on a body, with the middle of it at nought. Near enough, and asked many
    /// times a second: what there is to see of it (`form::loose`) takes a good deal longer.
    pub fn bulk(&self) -> (Vec3, Vec3) {
        if let Some(how) = self.pressed {
            let half = crate::droid::pressed::bulk(self, how);
            return (-half, half);
        }
        let s = self.limb.shape();
        let k = s.s;
        let arm = |s: &crate::body::shape::Shape| Vec3::new(4.2 * s.s, s.shoulder - s.wrist + s.hand_len + 0.6 * s.s, 5.0 * s.s);
        let leg = |s: &crate::body::shape::Shape| Vec3::new(5.4 * s.s, s.hip + 0.6 * s.s, s.foot_len.max(6.0 * s.s));
        let size = match self.limb.seat {
            Seat::Head => Vec3::new(s.head_w + 1.0 * k, s.head_h + 1.2 * k, s.head_d + 1.0 * k),
            Seat::Torso => {
                let wide = self.on[..2].iter().flatten().map(|l| arm(&l.shape()).x * 0.75).sum::<f32>();
                let long = self.on[2..].iter().flatten().map(|l| leg(&l.shape()).y).fold(0.0, f32::max);
                Vec3::new(2.0 * s.shoulder_x + 1.5 * k + wide, (s.shoulder - s.crotch).max(6.0 * k) + long * 0.94, 7.5 * k)
            }
            q if q.arm() => arm(&s),
            _ => leg(&s),
        } / PX;
        (size * -0.5, size * 0.5)
    }
}

