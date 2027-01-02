//! Bones. Rest pose has no rotations, so a pose is just local quaternions.

use super::drape::{COLS, ROWS};
use super::shape::Shape;
use glam::{Affine3A, Quat, Vec3};

macro_rules! bones {
    ($($name:ident $parent:ident),* $(,)?) => {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum B { $($name),*, COUNT }
        pub const PARENT: &[B] = &[$(B::$parent),*];
        pub const NAMES: &[&str] = &[$(stringify!($name)),*];
    };
}

bones! {
    Root Root, Pelvis Root, Spine Pelvis, Chest Spine, Neck Chest, Head Neck,
    ClavL Chest, UArmL ClavL, FArmL UArmL, HandL FArmL, FingL HandL, ThumbL HandL,
    ClavR Chest, UArmR ClavR, FArmR UArmR, HandR FArmR, FingR HandR, ThumbR HandR,
    ThighL Pelvis, ShinL ThighL, FootL ShinL, ToeL FootL,
    ThighR Pelvis, ShinR ThighR, FootR ShinR, ToeR FootR,
    // hair, simulated
    Tail1 Head, Tail2 Tail1, Tail3 Tail2, Tail4 Tail3,
    LockL1 Head, LockL2 LockL1, LockR1 Head, LockR2 LockR1, Ahoge Head,
    // cloth, simulated: a net of knots round the hips, twelve round and five down (`drape`)
    K001 Pelvis, K002 Pelvis, K003 Pelvis, K004 Pelvis, K005 Pelvis,
    K011 Pelvis, K012 Pelvis, K013 Pelvis, K014 Pelvis, K015 Pelvis,
    K021 Pelvis, K022 Pelvis, K023 Pelvis, K024 Pelvis, K025 Pelvis,
    K031 Pelvis, K032 Pelvis, K033 Pelvis, K034 Pelvis, K035 Pelvis,
    K041 Pelvis, K042 Pelvis, K043 Pelvis, K044 Pelvis, K045 Pelvis,
    K051 Pelvis, K052 Pelvis, K053 Pelvis, K054 Pelvis, K055 Pelvis,
    K061 Pelvis, K062 Pelvis, K063 Pelvis, K064 Pelvis, K065 Pelvis,
    K071 Pelvis, K072 Pelvis, K073 Pelvis, K074 Pelvis, K075 Pelvis,
    K081 Pelvis, K082 Pelvis, K083 Pelvis, K084 Pelvis, K085 Pelvis,
    K091 Pelvis, K092 Pelvis, K093 Pelvis, K094 Pelvis, K095 Pelvis,
    K101 Pelvis, K102 Pelvis, K103 Pelvis, K104 Pelvis, K105 Pelvis,
    K111 Pelvis, K112 Pelvis, K113 Pelvis, K114 Pelvis, K115 Pelvis,
    Sash1 Pelvis, Sash2 Sash1,
    FlapF Pelvis, FlapB Pelvis,
    // of whoever was born (`folk`): the bar over each eye, and each brow
    LidL Head, LidR Head, BrowL Head, BrowR Head,
    // and whatever hangs on them and swings, link by link (`folk::strand`): from the head, from the chest, from the hips. Which is what is a matter of whoever it is; and where nobody
    // moves them they go with what they hang from
    H00 Head, H01 Head, H02 Head, H03 Head, H04 Head, H05 Head, H06 Head, H07 Head,
    H08 Head, H09 Head, H10 Head, H11 Head, H12 Head, H13 Head, H14 Head, H15 Head,
    H16 Head, H17 Head, H18 Head, H19 Head, H20 Head, H21 Head, H22 Head, H23 Head,
    H24 Head, H25 Head, H26 Head, H27 Head, H28 Head, H29 Head, H30 Head, H31 Head,
    H32 Head, H33 Head, H34 Head, H35 Head, H36 Head, H37 Head, H38 Head, H39 Head,
    H40 Head, H41 Head, H42 Head, H43 Head,
    C00 Chest, C01 Chest, C02 Chest, C03 Chest, C04 Chest, C05 Chest, C06 Chest, C07 Chest,
    C08 Chest, C09 Chest, C10 Chest, C11 Chest, C12 Chest, C13 Chest, C14 Chest, C15 Chest,
    P00 Pelvis, P01 Pelvis, P02 Pelvis, P03 Pelvis, P04 Pelvis, P05 Pelvis, P06 Pelvis, P07 Pelvis,
    P08 Pelvis, P09 Pelvis, P10 Pelvis, P11 Pelvis, P12 Pelvis, P13 Pelvis, P14 Pelvis, P15 Pelvis,
}

pub const NB: usize = B::COUNT as usize;
/// Of the links of whatever hangs on somebody: the first of each row, and how many there are.
pub const LINKS: [(B, usize); 3] = [(B::H00, 44), (B::C00, 16), (B::P00, 16)];

impl B {
    #[inline]
    pub const fn i(self) -> usize {
        self as usize
    }
    pub fn from_index(i: usize) -> B {
        debug_assert!(i < NB);
        // SAFETY: repr(u8), contiguous from zero, range checked above and masked here
        unsafe { std::mem::transmute(i.min(NB - 1) as u8) }
    }
    pub fn arm(side: f32) -> [B; 6] {
        if side < 0.0 {
            [B::ClavL, B::UArmL, B::FArmL, B::HandL, B::FingL, B::ThumbL]
        } else {
            [B::ClavR, B::UArmR, B::FArmR, B::HandR, B::FingR, B::ThumbR]
        }
    }
    pub fn leg(side: f32) -> [B; 4] {
        if side < 0.0 {
            [B::ThighL, B::ShinL, B::FootL, B::ToeL]
        } else {
            [B::ThighR, B::ShinR, B::FootR, B::ToeR]
        }
    }
    /// A knot of the net that hangs from the hips. Rows count from one: nought is the seam, and
    /// moves with the pelvis.
    pub fn knot(col: usize, row: usize) -> B {
        debug_assert!(col < COLS && (1..=ROWS).contains(&row));
        B::from_index(B::K001.i() + col * ROWS + row - 1)
    }
}

/// Joint positions in texels, model space.
#[derive(Clone, Debug)]
pub struct Rest(pub [Vec3; NB]);

impl Rest {
    pub fn new(s: &Shape) -> Rest {
        let mut p = [Vec3::ZERO; NB];
        let k = s.s;
        let mut set = |b: B, x: f32, y: f32, z: f32| p[b.i()] = Vec3::new(x, y, z);
        set(B::Pelvis, 0.0, s.hip + 1.2 * k, 0.2 * k);
        set(B::Spine, 0.0, s.waist - 0.6 * k, 0.2 * k);
        set(B::Chest, 0.0, s.chest - 1.2 * k, 0.3 * k);
        set(B::Neck, 0.0, s.shoulder - 0.2 * k, 0.4 * k);
        // (in a block it is wherever the eyes have got to)
        set(B::Head, 0.0, s.block.map_or(s.chin + 0.5 * k, |e| e - 3.4 * s.head_h / 13.0), 0.4 * k);
        for side in [-1.0f32, 1.0] {
            let [cl, ua, fa, ha, fi, th] = B::arm(side);
            let (a, g) = (s.arm_at(side), s.leg_at(side));
            let x = side * a.x;
            set(cl, side * 1.2 * k, s.shoulder - 0.8 * k, 0.2 * k);
            set(ua, x, a.joint, 0.0);
            set(fa, x, a.elbow, 0.0);
            set(ha, x, a.wrist, 0.0);
            set(fi, x, a.wrist - a.hand_len * 0.5, 0.0);
            match &s.born {
                Some(q) => { let h = q.stand.m.hand(); set(th, x - side * h.wide * 0.22 * q.stand.k, a.wrist, -h.deep * 0.5 * q.stand.k) }
                None => set(th, x - side * 0.3 * a.s, a.wrist - a.hand_len * 0.16, -1.3 * a.s),
            }
            let [tg, sh, ft, to] = B::leg(side);
            let l = |r: f32| s.leg(side, r).cx;
            set(tg, l(1.0), g.hip, 0.0);
            set(sh, l(12.5), g.knee, 0.0);
            set(ft, l(24.0), g.sole + g.ankle, 0.0);
            set(to, l(26.0), g.sole + g.ankle * 0.3, s.born.as_ref().map_or(-g.foot_len * 0.42, |q| q.stand.m.foot().ball * q.stand.k));
        }
        // hair anchors
        let (hd, hy) = (s.head_d * 0.5, s.chin);
        let hh = s.head_h / 13.0;
        set(B::Tail1, 0.0, hy + 3.2 * hh, hd + 0.1 * hh);
        for (i, b) in [B::Tail2, B::Tail3, B::Tail4].into_iter().enumerate() {
            set(b, 0.0, hy + (3.2 - 3.6 * (i + 1) as f32) * hh, hd + 0.5 * hh);
        }
        for (side, a, b) in [(-1.0, B::LockL1, B::LockL2), (1.0, B::LockR1, B::LockR2)] {
            set(a, side * (s.head_w * 0.5 + 0.2), hy + 5.0 * hh, 0.4 * hh);
            set(b, side * (s.head_w * 0.5 + 0.4), hy - 0.5 * hh, 0.4 * hh);
        }
        set(B::Ahoge, 0.6 * hh, hy + s.head_h, -1.0 * hh);
        let d = s.drape.unwrap_or_default();
        for c in 0..COLS {
            for r in 1..=ROWS {
                let q = d.knot(s, c, r);
                set(B::knot(c, r), q.x, q.y, q.z);
            }
        }
        let w = s.torso(11.5);
        set(B::Sash1, -w.hw * 0.62, w.y, -w.hf - 0.4 * k);
        set(B::Sash2, -w.hw * 0.62, w.y - 3.6 * k, -w.hf - 0.6 * k);
        set(B::FlapF, 0.0, w.y, -w.hf);
        set(B::FlapB, 0.0, w.y, w.hb);
        if let Some(q) = &s.born {
            for (i, (lid, brow)) in [(B::LidL, B::BrowL), (B::LidR, B::BrowR)].into_iter().enumerate() {
                let (a, b) = (q.lid(i), q.brow(i));
                set(lid, a.x, a.y, a.z);
                set(brow, b.x, b.y, b.z);
            }
            // (in the realism mode every joint is where that figure has it)
            for (b, at) in q.real.iter().flat_map(|r| &r.rest) { set(*b, at.x, at.y, at.z); }
            for t in q.strands.iter() {
                for (b, at) in t.rest() { set(b, at.x, at.y, at.z); }
            }
        }
        Rest(p)
    }

    #[inline]
    pub fn at(&self, b: B) -> Vec3 {
        self.0[b.i()]
    }

    /// Offset of a joint from its parent joint.
    #[inline]
    pub fn local(&self, i: usize) -> Vec3 {
        if i == 0 {
            self.0[0]
        } else {
            self.0[i] - self.0[PARENT[i].i()]
        }
    }
}

/// Local rotations plus pelvis travel. Everything an animation produces.
#[derive(Clone, Debug)]
pub struct Pose {
    pub rot: [Quat; NB],
    /// Pelvis offset from rest, texels.
    pub shift: Vec3,
}

impl Default for Pose {
    fn default() -> Self {
        Pose { rot: [Quat::IDENTITY; NB], shift: Vec3::ZERO }
    }
}

/// World-ready joint frames, model space texels.
#[derive(Clone, Debug)]
pub struct Frames(pub [Affine3A; NB]);

impl Frames {
    pub fn solve(rest: &Rest, pose: &Pose) -> Frames {
        let mut g = [Affine3A::IDENTITY; NB];
        for i in 1..NB {
            let par = PARENT[i].i();
            let mut off = rest.local(i);
            if i == B::Pelvis.i() {
                off += pose.shift;
            }
            g[i] = g[par] * Affine3A::from_rotation_translation(pose.rot[i], off);
        }
        Frames(g)
    }
    /// Re-solve a bone and everything after it that descends from it.
    pub fn update_from(&mut self, rest: &Rest, pose: &Pose, first: usize) {
        for i in first.max(1)..NB {
            let par = PARENT[i].i();
            let mut off = rest.local(i);
            if i == B::Pelvis.i() {
                off += pose.shift;
            }
            self.0[i] = self.0[par] * Affine3A::from_rotation_translation(pose.rot[i], off);
        }
    }
    /// Re-solve one bone, its parent being where it is.
    pub fn one(&mut self, rest: &Rest, pose: &Pose, i: usize) {
        self.0[i] = self.0[PARENT[i].i()] * Affine3A::from_rotation_translation(pose.rot[i], rest.local(i));
    }
    #[inline]
    pub fn pos(&self, b: B) -> Vec3 {
        self.0[b.i()].translation.into()
    }
    #[inline]
    pub fn rot(&self, b: B) -> Quat {
        Quat::from_mat3a(&self.0[b.i()].matrix3)
    }
    /// Skinning matrix: rest space to posed space.
    #[inline]
    pub fn skin(&self, rest: &Rest, i: usize) -> Affine3A {
        self.0[i] * Affine3A::from_translation(-rest.0[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parents_come_first() {
        assert_eq!(PARENT.len(), NB);
        // (they are written into every corner of a body as one byte each)
        assert!(NB <= 255);
        for (first, n) in LINKS { assert!((0..n).all(|i| PARENT[first.i() + i] == PARENT[first.i()]), "a row of links hangs from one place"); }
        assert_eq!(B::knot(COLS - 1, ROWS).i() + 1, B::Sash1.i(), "as many names as there are knots");
        for (i, p) in PARENT.iter().enumerate().skip(1) {
            assert!(p.i() < i, "{}", NAMES[i]);
        }
    }
}
