//! What everything hangs on: the numbers of the bones, as whoever moves them counts them, and where each of them turns.

use crate::mesh::Hold;
use glam::{Affine3A, Quat, Vec3};

/// The bones that are of any interest here: pairs are left, right.
#[derive(Clone, Copy, Debug)]
pub struct Bones {
    pub pelvis: u8,
    pub spine: u8,
    pub chest: u8,
    pub neck: u8,
    pub head: u8,
    pub clav: [u8; 2],
    pub uarm: [u8; 2],
    pub farm: [u8; 2],
    pub hand: [u8; 2],
    pub fing: [u8; 2],
    pub thumb: [u8; 2],
    pub thigh: [u8; 2],
    pub shin: [u8; 2],
    pub foot: [u8; 2],
    pub toe: [u8; 2],
    /// of the lashes, and of the brows
    pub lid: [u8; 2],
    pub brow: [u8; 2],
    /// the first of the links that swing from the head, the chest and the hips, and how many of them there are
    pub links: [(u8, u8); 3],
}
impl Bones {
    /// As good as any, for whoever only wants to look at somebody.
    pub fn any() -> Bones {
        Bones { pelvis: 1, spine: 2, chest: 3, neck: 4, head: 5, clav: [6, 7], uarm: [8, 9], farm: [10, 11], hand: [12, 13], fing: [14, 15], thumb: [16, 17], thigh: [18, 19], shin: [20, 21], foot: [22, 23], toe: [24, 25], lid: [26, 27], brow: [28, 29], links: [(40, 44), (90, 16), (110, 16)] }
    }
}

/// Where they turn, on somebody who stands up straight with their arms at their sides. Centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub pelvis: Vec3,
    pub spine: Vec3,
    pub chest: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    /// their right ones: the left ones are across from them
    pub clav: Vec3,
    pub shoulder: Vec3,
    pub elbow: Vec3,
    pub wrist: Vec3,
    pub knuckle: Vec3,
    pub thumb: Vec3,
    pub hip: Vec3,
    pub knee: Vec3,
    pub ankle: Vec3,
    pub ball: Vec3,
}

/// Which way a side is: -1 their left (0), 1 their right (1).
pub fn way(side: usize) -> f32 {
    if side == 0 { -1.0 } else { 1.0 }
}
pub fn across(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Arms are modelled a little away from the body, where one sees what one does, and laid down at its sides when that is done: so that a shoulder is right as it is mostly seen, and not as
/// it is written down. (`spread`: by so much, radians.)
pub struct Spread {
    b: Bones,
    /// where each bone has been moved to, for one side and the other
    to: Vec<(u8, Affine3A)>,
}
impl Spread {
    pub fn new(b: &Bones, j: &Joints, spread: f32) -> Spread {
        let mut to = vec![];
        for s in 0..2 {
            let p = if s == 0 { across(j.shoulder) } else { j.shoulder };
            let m = Affine3A::from_translation(p) * Affine3A::from_quat(Quat::from_rotation_z(way(s) * spread)) * Affine3A::from_translation(-p);
            for b in [b.uarm[s], b.farm[s], b.hand[s], b.fing[s], b.thumb[s]] { to.push((b, m)); }
        }
        Spread { b: *b, to }
    }
    /// As everything is that hangs on those bones, taken together.
    fn of(&self, h: &Hold) -> Affine3A {
        let mut m = Affine3A::ZERO;
        for (b, w) in h.0.iter().filter(|x| x.1 > 0.0) {
            let q = self.to.iter().find(|x| x.0 == *b).map_or(Affine3A::IDENTITY, |x| x.1);
            m.matrix3 += q.matrix3 * *w;
            m.translation += q.translation * *w;
        }
        m
    }
    /// A place on somebody with their arms out, as it is when they hang: moved back out by its bones it is exactly where it was made.
    pub fn down(&self, p: Vec3, n: Option<Vec3>, h: &Hold) -> (Vec3, Option<Vec3>) {
        if h.0.iter().all(|x| x.1 <= 0.0 || !self.to.iter().any(|t| t.0 == x.0)) { return (p, n); }
        let m = self.of(h);
        let back = m.inverse();
        (back.transform_point3(p), n.map(|n| (m.matrix3.inverse() * n).normalize_or(n)))
    }
    /// And the other way about.
    pub fn out(&self, p: Vec3, h: &Hold) -> Vec3 {
        self.of(h).transform_point3(p)
    }
    pub fn bones(&self) -> &Bones {
        &self.b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// What is modelled with the arms out is there again when they are out.
    #[test]
    fn there_and_back() {
        let b = Bones::any();
        let z = Vec3::ZERO;
        let j = Joints { pelvis: z, spine: z, chest: z, neck: z, head: z, clav: z, shoulder: Vec3::new(13.0, 130.0, 0.0), elbow: z, wrist: z, knuckle: z, thumb: z, hip: z, knee: z, ankle: z, ball: z };
        let s = Spread::new(&b, &j, 0.4);
        for (p, h) in [(Vec3::new(20.0, 110.0, 2.0), Hold::one(b.uarm[1])), (Vec3::new(14.0, 128.0, -4.0), Hold::many(&[(b.chest, 0.3), (b.clav[1], 0.2), (b.uarm[1], 0.5)])), (Vec3::new(-15.0, 127.0, 1.0), Hold::two(b.chest, b.uarm[0], 0.6))] {
            let (q, _) = s.down(p, None, &h);
            assert!((s.out(q, &h) - p).length() < 1e-3);
        }
        let down = s.down(Vec3::new(13.0 + 20.0 * 0.4f32.sin(), 130.0 - 20.0 * 0.4f32.cos(), 0.0), None, &Hold::one(b.uarm[1])).0;
        assert!((down - Vec3::new(13.0, 110.0, 0.0)).length() < 1e-3, "{down}");
    }
}
