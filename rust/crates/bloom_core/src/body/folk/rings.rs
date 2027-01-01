//! A body cut across: every part of it as a few rings by the rows of its picture, out of the measures.
//!
//! How wide it is there, how far it goes forward and back, and which bones it follows. Clothes are laid over the same rings, and so are wounds and whatever is to be hit, so what fits one
//! body fits them all, whatever its cut, its flesh or its age. A line drawn from ring to ring is straight: a curve is in the outline, block after tapering block, and never in the
//! surface; each facet has one light on it.
//!
//! A part is twelve rows high on its picture, from the top down, as an ordinary player skin has it. Of the trunk the first six are the chest, two are the waist and four the hips; an arm
//! has its elbow at six and its wrist at [`WRIST`], a leg its knee at six.

use super::measure::{lerp, Measure};
use crate::body::mesh::W;
use crate::body::skeleton::B;
use glam::Vec3;

/// Where on an arm the wrist turns, and where the fingers begin.
pub const WRIST: f32 = 9.7;
pub const FINGERS: f32 = 10.85;

/// What a shape hangs on, 0 their left and 1 their right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum J {
    Hips, Spine, Chest, Neck, Head,
    Shoulder(usize), Elbow(usize), Hand(usize), Fing(usize), Tips(usize), Thumb(usize),
    Hip(usize), Knee(usize), Ankle(usize), Toe(usize),
    /// a bone of something that hangs or moves by itself: one of a lock of hair's, an eyelid's; and which of those that is (`maker`)
    On(B, usize),
}
impl J {
    pub fn bone(self) -> B {
        let of = |s: usize, l: B, r: B| if s == 0 { l } else { r };
        match self {
            J::Hips => B::Pelvis, J::Spine => B::Spine, J::Chest => B::Chest, J::Neck => B::Neck, J::Head => B::Head,
            J::Shoulder(s) => of(s, B::UArmL, B::UArmR), J::Elbow(s) => of(s, B::FArmL, B::FArmR), J::Hand(s) => of(s, B::HandL, B::HandR), J::Fing(s) | J::Tips(s) => of(s, B::FingL, B::FingR), J::Thumb(s) => of(s, B::ThumbL, B::ThumbR),
            J::Hip(s) => of(s, B::ThighL, B::ThighR), J::Knee(s) => of(s, B::ShinL, B::ShinR), J::Ankle(s) => of(s, B::FootL, B::FootR), J::Toe(s) => of(s, B::ToeL, B::ToeR),
            J::On(b, _) => b,
        }
    }
    pub fn w(self) -> W {
        W::one(self.bone())
    }
}
/// -1 for the left, 1 for the right.
pub fn way(s: usize) -> f32 {
    if s == 0 { -1.0 } else { 1.0 }
}

/// A measured body on its feet: where everything hangs, and how high over the end of the trunk it bends.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    pub m: Measure,
    /// texels to a square
    pub k: f32,
    /// how high over the lower end of the trunk the joints of the pelvis, the spine and the chest are, in squares
    pub bends: [f32; 3],
}
impl Stand {
    /// Where a shape's own nought is that hangs there, in squares from the ground between the feet. (Not where the bone turns: a trunk begins at its lower end, and turns higher up.)
    pub fn at(&self, j: J) -> Vec3 {
        let m = &self.m;
        let v = Vec3::new;
        let hips = m.leg();
        let chest = hips + m.hips_h + m.waist_h;
        match j {
            J::Hips => v(0.0, hips, 0.0),
            J::Spine => v(0.0, hips + m.hips_h, 0.0),
            J::Chest => v(0.0, chest, 0.0),
            J::Neck => v(0.0, chest + m.chest_h, 0.0),
            J::Head => v(0.0, chest + m.chest_h + m.neck_h, 0.0),
            J::Shoulder(s) => v(way(s) * (m.chest_w / 2.0 + m.arm_w / 2.0 - 0.05), chest + m.chest_h - 1.62, 0.0),
            J::Elbow(s) => self.at(J::Shoulder(s)) - Vec3::Y * (m.upper - 1.5),
            J::Hand(s) => self.at(J::Elbow(s)) + Vec3::Y * m.hand().at,
            J::Fing(s) => self.at(J::Hand(s)) - Vec3::Y * m.hand().palm,
            J::Tips(s) => self.at(J::Fing(s)) - Vec3::Y * m.hand().first,
            J::Thumb(s) => { let h = m.hand(); self.at(J::Hand(s)) + v(-way(s) * h.wide * 0.22, 0.0, -h.deep * 0.5) }
            J::Hip(s) => v(way(s) * m.leg_x, hips, 0.0),
            J::Knee(s) => v(way(s) * (m.leg_x + m.knee_x), m.shin, 0.0),
            J::Ankle(s) => v(way(s) * (m.leg_x + m.knee_x), 0.0, 0.0),
            J::Toe(s) => v(way(s) * (m.leg_x + m.knee_x), 0.0, m.foot().ball),
            J::On(..) => Vec3::ZERO,
        }
    }
    /// Which bones a piece of the trunk follows that lies so high over its end.
    pub fn trunk_w(&self, y: f32) -> W {
        let [pelvis, spine, chest] = self.bends;
        let e = |t: f32| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        if y >= spine { W::mix(B::Spine, B::Chest, e((y - spine) / (chest - spine).max(0.1))) } else { W::mix(B::Pelvis, B::Spine, e((y - pelvis) / (spine - pelvis).max(0.1))) }
    }
}

/// Two mixtures of bones, mixed: the four that carry most of it.
pub fn blend(a: &W, b: &W, t: f32) -> W {
    if t <= 0.0 || a == b { return *a; }
    if t >= 1.0 { return *b; }
    let mut v: Vec<(u8, f32)> = Vec::with_capacity(8);
    for (w, k) in [(a, 1.0 - t), (b, t)] {
        for (i, x) in w.0.iter().filter(|x| x.1 > 0.0) {
            match v.iter_mut().find(|q| q.0 == *i) { Some(q) => q.1 += x * k, None => v.push((*i, x * k)) }
        }
    }
    v.sort_by(|p, q| q.1.total_cmp(&p.1));
    v.truncate(4);
    let n: f32 = v.iter().map(|x| x.1).sum::<f32>().max(1e-5);
    let mut out = [(0u8, 0.0f32); 4];
    for (o, (i, x)) in out.iter_mut().zip(v) { *o = (i, x / n); }
    W(out)
}
/// So much of the one and so much of the other.
pub fn of_two(a: J, x: f32, b: J, y: f32) -> W {
    W([(a.bone() as u8, x / (x + y)), (b.bone() as u8, y / (x + y)), (0, 0.0), (0, 0.0)])
}

/// A part cut across at a row of its picture.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub r: f32,
    /// in the frame of what it hangs on: how high, how wide, how far forward it goes (that is below nought) and how far back, and how far its middle is to one side
    pub y: f32,
    pub w: f32,
    pub f: f32,
    pub b: f32,
    pub x: f32,
    /// how wide it is behind, when that is not as wide as before
    pub wb: Option<f32>,
    /// how much light gets there
    pub sh: f32,
    pub on: W,
}
impl Ring {
    pub fn new(r: f32, y: f32, w: f32, f: f32, b: f32, on: W) -> Ring {
        Ring { r, y, w, f, b, x: 0.0, wb: None, sh: 1.0, on }
    }
    pub fn dark(self, sh: f32) -> Ring {
        Ring { sh, ..self }
    }
    pub fn aside(self, x: f32) -> Ring {
        Ring { x, ..self }
    }
    fn to(&self, o: &Ring, t: f32) -> Ring {
        let q = |a: f32, b: f32| lerp(a, b, t);
        Ring { r: q(self.r, o.r), y: q(self.y, o.y), w: q(self.w, o.w), f: q(self.f, o.f), b: q(self.b, o.b), x: q(self.x, o.x), wb: match (self.wb, o.wb) { (None, None) => None, _ => Some(q(self.wb.unwrap_or(self.w), o.wb.unwrap_or(o.w))) }, sh: q(self.sh, o.sh), on: blend(&self.on, &o.on, t) }
    }
}

/// A part of the body, from the top down.
#[derive(Clone, Debug, Default)]
pub struct Profile(pub Vec<Ring>);
impl Profile {
    pub fn at(&self, r: f32) -> Ring {
        let v = &self.0;
        if r <= v[0].r { return Ring { r, ..v[0] }; }
        for w in v.windows(2) {
            if r <= w[1].r { return Ring { r, ..w[0].to(&w[1], (r - w[0].r) / (w[1].r - w[0].r).max(1e-6)) }; }
        }
        Ring { r, ..v[v.len() - 1] }
    }
    /// The rings from one row to another, and both ends of it.
    pub fn span(&self, a: f32, b: f32) -> Vec<Ring> {
        let mut out = vec![self.at(a)];
        out.extend(self.0.iter().filter(|q| q.r > a + 0.05 && q.r < b - 0.05));
        out.push(self.at(b));
        out
    }
}

/// How high over the hips a row of the trunk lies.
pub fn trunk_y(m: &Measure, r: f32) -> f32 {
    if r <= 6.0 { m.hips_h + m.waist_h + m.chest_h * (1.0 - r / 6.0) } else if r <= 8.0 { m.hips_h + m.waist_h * (1.0 - (r - 6.0) / 2.0) } else { m.hips_h * (1.0 - (r - 8.0) / 4.0) }
}
/// And under the hip a row of a leg, and over or under a shoulder a row of an arm.
pub fn leg_y(m: &Measure, r: f32) -> f32 {
    if r <= 6.0 { -r / 6.0 * m.thigh } else { -m.thigh - (r - 6.0) / 6.0 * m.shin }
}
pub fn arm_y(m: &Measure, r: f32) -> f32 {
    if r <= 6.0 { 1.5 - r / 6.0 * m.upper } else { 1.5 - m.upper - (r - 6.0) / 6.0 * m.lower }
}

/// All of somebody, in rings: the clothes are laid over these.
#[derive(Clone, Debug)]
pub struct Rings {
    pub trunk: Profile,
    pub legs: [Profile; 2],
    pub arms: [Profile; 2],
    pub head: Profile,
}

impl Rings {
    pub fn of(st: &Stand) -> Rings {
        let m = &st.m;
        let (c, w, h) = (m.chest_d / 2.0, m.waist_d / 2.0, m.hips_d / 2.0);
        let (bust, pec, belly, rear) = (m.bust, m.pec, m.belly, m.rear);
        let (up, dn) = (|k: f32| lerp(m.chest_w, m.waist_w, k), |k: f32| lerp(m.waist_w, m.hips_w, k));
        // facets, not a smooth skin: out over the bust and under it, in to the waist, out over the hip bone, straight, and in again to the knee
        let t = |r: f32, wide: f32, f: f32, b: f32, sh: f32| Ring::new(r, trunk_y(m, r), wide, -f, b, st.trunk_w(trunk_y(m, r))).dark(sh);
        let mut trunk = vec![
            t(0.0, lerp(m.neck_w, m.chest_w, 0.62), c * 0.8, c * 0.86, 1.0),
            t(0.6, m.chest_w, c * 0.97, c, 1.0),
            t(1.7, m.chest_w, c + bust * 0.4 + pec * 0.6, c * 1.02, 1.0),
            t(3.3, m.chest_w * 1.01, c + bust + pec, c * 1.03, 1.0),
            t(5.0, up(0.4), c * 0.97 + bust * 0.3 + pec * 0.25 + belly * 0.2, c * 0.96, 0.97),
            t(6.7, m.waist_w + belly * 0.3, w + belly * 0.9, w * 0.94, 1.0),
            t(7.6, dn(0.08) + belly * 0.3, w * 1.02 + belly * 0.95, w + rear * 0.1, 1.0),
            t(10.0, m.hips_w * 0.965, h * 0.98 + belly * 0.45, h * 0.98 + rear * 0.85, 1.0),
            t(12.0, m.hips_w * 0.9, h * 0.86, h * 0.9 + rear * 0.75, 0.86),
        ];
        // (and where it bends most there is a ring more, on the line between its neighbours, so that it bends there and does not break)
        let line = Profile(trunk.clone());
        for r in [4.2, 5.8, 8.8] {
            let q = line.at(r);
            trunk.push(Ring { on: st.trunk_w(trunk_y(m, r)), y: trunk_y(m, r), ..q });
        }
        trunk.sort_by(|a, b| a.r.total_cmp(&b.r));

        let leg = |s: usize| {
            let (hip, knee, foot) = (J::Hip(s), J::Knee(s), J::Ankle(s));
            let q = |r: f32, y: f32, wide: f32, f: f32, b: f32, on: W, x: f32| Ring::new(r, y, wide, -f, b, on).aside(x * way(s));
            let out = |wide: f32, k: f32| m.hips_w / 2.0 * k - wide / 2.0 - m.leg_x;
            let (d, kn, cf, an, kx) = (m.leg_d, m.knee_w, m.shin_w, m.ankle_w, m.knee_x);
            Profile(vec![
                q(0.0, m.hips_h * 0.5, m.leg_w * 0.92, h * 0.86, h * 0.86 + rear * 0.74, J::Hips.w(), out(m.leg_w * 0.92, 0.95)),
                q(0.5, m.hips_h * 0.04, m.leg_w, (d * 0.5).max(h * 0.93), h * 0.92 + rear * 0.86, of_two(J::Hips, 0.62, hip, 0.38), out(m.leg_w, 1.0)),
                q(1.5, leg_y(m, 1.3), m.leg_w * 0.985, (d * 0.5).max(h * 0.92), d * 0.5 + rear * 0.4, of_two(J::Hips, 0.12, hip, 0.88), out(m.leg_w * 0.985, 1.0)),
                q(4.1, leg_y(m, 4.1), lerp(m.leg_w, kn, 0.86), lerp(d * 0.5, kn * 0.53, 0.7), kn * 0.53, hip.w(), kx * 0.68),
                q(5.4, leg_y(m, 5.4), kn, kn * 0.53, kn * 0.5, hip.w(), kx),
                q(6.0, leg_y(m, 6.0), kn, kn * 0.53, kn * 0.47, of_two(hip, 0.5, knee, 0.5), kx),
                q(6.6, leg_y(m, 6.6), lerp(kn, cf, 0.7), kn * 0.52, kn * 0.5, knee.w(), kx),
                q(8.2, leg_y(m, 8.2), cf, cf * 0.5, cf * 0.58, knee.w(), kx),
                q(11.2, leg_y(m, 11.2), an, an * 0.52, an * 0.55, of_two(knee, 0.8, foot, 0.2), kx),
            ])
        };
        let (aw, ad, mus) = (m.arm_w, m.arm_d, 1.0 + m.build.max(0.0) * 0.05 * (0.4 + 0.6 * m.masc));
        let arm = |s: usize| {
            let (sh, el, ha, fi) = (J::Shoulder(s), J::Elbow(s), J::Hand(s), J::Fing(s));
            let q = |r: f32, y: f32, wide: f32, d: f32, on: W| Ring::new(r, y, wide, -d / 2.0, d / 2.0, on);
            let collar = W([(if s == 0 { B::ClavL } else { B::ClavR } as u8, 0.1), (sh.bone() as u8, 0.9), (0, 0.0), (0, 0.0)]);
            Profile(vec![
                q(0.0, 1.42, aw * 0.96, ad * 0.96, collar), q(3.2, arm_y(m, 3.2), aw * mus, ad * mus, sh.w()), q(5.4, arm_y(m, 5.4), aw * 0.98, ad * 0.98, sh.w()), q(6.0, arm_y(m, 6.0), aw * 0.97, ad * 0.97, of_two(sh, 0.5, el, 0.5)),
                q(6.6, arm_y(m, 6.6), aw * 0.98, ad * 0.98, el.w()), q(WRIST, arm_y(m, WRIST), aw * 0.96, ad * 0.96, of_two(el, 0.6, ha, 0.4)), q(FINGERS, arm_y(m, FINGERS), aw * 0.97, ad * 0.96, of_two(ha, 0.6, fi, 0.4)),
                q(11.4, arm_y(m, 11.4), aw * 0.96, ad * 0.95, fi.w()), q(12.0, arm_y(m, 12.0), aw * 0.95, ad * 0.94, fi.w()),
            ])
        };
        // the head: a block, its lower end as broad as the jaw is
        let q = |y: f32, wide: f32, f: f32, b: f32| Ring::new(8.0 - y, y, wide, f, b, J::Head.w());
        let head = Profile(vec![q(8.0, m.head_w, -4.0, 4.0), q(3.4, m.cheek_w, -4.0, 4.0), q(0.0, m.chin_w, -4.0 - m.chin_z, 3.96)]);
        Rings { trunk: Profile(trunk), legs: [leg(0), leg(1)], arms: [arm(0), arm(1)], head }
    }
}

/// Clothes are cut in rows of their own (`wardrobe::Cut`): twenty down a trunk and an arm, twenty-six down a leg. Which row of the picture one of those is.
pub fn trunk_row(r: f32) -> f32 {
    let t = r / 20.0;
    if t <= 0.53 { t / 0.53 * 6.0 } else if t <= 0.71 { 6.0 + (t - 0.53) / 0.18 * 2.0 } else { 8.0 + (t - 0.71) / 0.29 * 4.0 }
}
pub fn arm_row(r: f32) -> f32 {
    if r <= 9.5 { r / 9.5 * 6.0 } else { 6.0 + (r - 9.5) / 10.5 * (WRIST - 6.0) }
}
pub fn leg_row(r: f32) -> f32 {
    if r <= 12.5 { r / 12.5 * 6.0 } else { 6.0 + (r - 12.5) / 13.5 * 5.6 }
}
