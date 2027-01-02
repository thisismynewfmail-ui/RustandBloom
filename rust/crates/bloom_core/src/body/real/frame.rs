//! Somebody's measures in this mode, out of the very ones they have in the other.
//!
//! What a gene, a year, a winter without bread or a child that is coming does to a body is written down once (`folk::measure`), for a figure in squares. Nothing of that is said again here. A
//! figure of blocks is four heads high and one of these is seven, so no length of the one is a length of the other; but how much broader than usual somebody is at the hips, or how much longer
//! in the leg, is the same in both. So three people of the usual sort are known in both ways ([`USUAL`]: a grown woman, a grown man, and somebody who is not grown up), and everybody else is as
//! much more or less of everything here as they are there.
//!
//! Nobody under eighteen has anything of the first two: theirs is the third line, straight at the sides, and nothing else, whatever their genes will make of it later.

use crate::body::folk::measure::{between, lerp, Measure};
use crate::body::folk::rings::WRIST;
use crate::body::folk::Stand;
use crate::body::shape::{height, Condition, Shape, PX};
use crate::body::skeleton::{B, LINKS};
use crate::genome::Pheno;
use bloom_sculpt::body::{Body, Build};
use bloom_sculpt::bones::{across, Bones, Joints};
use bloom_sculpt::head::{Lines, Seat, Skull, TALL};
use glam::Vec3;

/// Texels to a centimetre.
pub const CM: f32 = PX / 100.0;

/// What is measured: shoulders with their arms, the chest, the waist, the hips (each of these wide and deep), the seat, the neck, an upper arm and a forearm, how long; and then how thick an arm
/// is, a thigh, a knee, a calf, an ankle; and how long a foot.
const N: usize = 17;

/// Somebody of the usual sort, as both modes have them.
struct Usual {
    /// how tall they are, centimetres, and how many squares that is
    tall: f32,
    squares: f32,
    /// those measures in squares
    blocks: [f32; N],
    /// and here: halves of a width or a depth and whole lengths, centimetres; and for a limb one, for it is as thick as it was drawn
    here: [f32; N],
    /// how much of them is legs, under the shoulders: there, and here
    legs: [f32; 2],
    /// how long the neck is; and there, in squares
    neck: [f32; 2],
    /// how high the waist is between the hips and the shoulders; and the joints of the pelvis, the spine and the chest
    waist: f32,
    bends: [f32; 3],
    /// how far out a shoulder turns, of how far out it goes; how far a leg does of the hips; how far in under that the knee stands, and the ankle
    joint: f32,
    hip: f32,
    knee: f32,
    ankle: f32,
    /// how high an ankle is, where the ball of a foot is, and how large hands and feet are against what was drawn
    high: f32,
    ball: f32,
    hand: f32,
    foot: f32,
}
/// A woman, a man (both as `folk::measure` has somebody of the first of its five cuts with nothing special about them), and whoever is neither yet.
const USUAL: [Usual; 3] = [
    Usual {
        tall: 165.0, squares: 32.04, blocks: [5.35, 5.9, 3.4, 5.5, 3.2, 8.0, 3.9, 0.60, 2.9, 5.0, 4.6, 2.34, 3.95, 3.25, 3.25, 3.1, 4.20], here: [16.4, 12.0, 8.2, 8.7, 6.9, 16.1, 8.3, 3.1, 3.30, 26.0, 22.4, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        legs: [0.5992, 0.6471], neck: [5.6, 0.34], waist: 0.386, bends: [0.0747, 0.303, 0.531], joint: 0.7744, hip: 0.4969, knee: 0.8125, ankle: 0.7625, high: 8.0, ball: -10.8, hand: 1.0, foot: 1.0,
    },
    Usual {
        tall: 178.0, squares: 32.62, blocks: [6.15, 7.0, 3.7, 6.3, 3.5, 6.6, 3.7, 0.30, 3.7, 5.25, 4.83, 2.615, 3.35, 3.1, 3.15, 3.0, 4.54], here: [21.8, 15.8, 10.6, 12.8, 8.6, 15.0, 9.0, 1.5, 5.0, 29.8, 25.4, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        legs: [0.5785, 0.6326], neck: [7.2, 0.42], waist: 0.359, bends: [0.0737, 0.2855, 0.525], joint: 0.7798, hip: 0.5533, knee: 0.8916, ankle: 0.8675, high: 8.6, ball: -12.4, hand: 1.10, foot: 1.10,
    },
    Usual {
        tall: 165.0, squares: 32.14, blocks: [5.2, 5.9, 3.4, 5.8, 3.3, 5.96, 3.4, 0.16, 2.9, 5.0, 4.6, 2.19, 2.95, 2.85, 2.85, 2.75, 4.09], here: [15.6, 11.9, 8.2, 11.5, 7.8, 12.1, 8.2, 0.6, 3.35, 26.0, 22.4, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        legs: [0.5882, 0.632], neck: [5.4, 0.34], waist: 0.370, bends: [0.0747, 0.303, 0.531], joint: 0.77, hip: 0.56, knee: 0.90, ankle: 0.86, high: 8.0, ball: -10.6, hand: 1.0, foot: 1.0,
    },
];
/// How many heads high a grown woman is here, a grown man, and a child on the day it is born.
const HEADS: [f32; 3] = [165.0 / TALL, 178.0 / TALL, 3.9];
/// How much of what sets somebody apart is seen: a figure of blocks has few lines, and says things loudly.
const LOUD: f32 = 0.75;

/// The bones, as the sculptor counts them.
pub fn bones() -> Bones {
    let two = |a: B, b: B| [a as u8, b as u8];
    Bones {
        pelvis: B::Pelvis as u8, spine: B::Spine as u8, chest: B::Chest as u8, neck: B::Neck as u8, head: B::Head as u8, clav: two(B::ClavL, B::ClavR), uarm: two(B::UArmL, B::UArmR), farm: two(B::FArmL, B::FArmR), hand: two(B::HandL, B::HandR),
        fing: two(B::FingL, B::FingR), thumb: two(B::ThumbL, B::ThumbR), thigh: two(B::ThighL, B::ThighR), shin: two(B::ShinL, B::ShinR), foot: two(B::FootL, B::FootR), toe: two(B::ToeL, B::ToeR), lid: two(B::LidL, B::LidR), brow: two(B::BrowL, B::BrowR),
        links: LINKS.map(|(b, n)| (b as u8, n as u8)),
    }
}

/// Somebody, measured for this mode.
pub struct Frame {
    /// as the other mode has them: everything that is asked about their genes, their flesh and their years is asked of that
    pub m: Measure,
    pub body: Body,
    pub skull: Skull,
    pub lines: Lines,
    pub seat: Seat,
    /// how tall they are, centimetres
    pub tall: f32,
}

impl Frame {
    pub fn of(p: &Pheno, c: &Condition) -> Frame {
        let m = Measure::of(p, c);
        let tall = height(p, c.age) / CM;
        // as much of a woman, of a man, and of somebody who is neither as they are
        let share = [m.fem, m.masc, (1.0 - m.fem - m.masc).max(0.0)];
        let mix = |f: &dyn Fn(&Usual) -> f32| -> f32 { USUAL.iter().zip(share).map(|(u, w)| f(u) * w).sum() };
        // everything that only goes by how large somebody is
        let k = tall / mix(&|u| u.tall);
        let own = [m.chest_w * 0.5 + m.arm_w, m.chest_w, m.chest_d, m.waist_w, m.waist_d, m.hips_w, m.hips_d, m.rear, m.neck_w, m.upper, m.lower, (m.arm_w + (m.arm_d - 0.72)) * 0.5, m.leg_w, m.knee_w, m.shin_w, m.ankle_w, m.foot];
        let all = m.total();
        // (a back may be broad and an arm thick, but the further they are from the usual the less more of it there is: a wardrobe has shoulders like that, and no person)
        let most = |v: f32, i: usize| { let l = match i { 0 => 0.10, 1 | 2 | 11 => 0.15, _ => return v }; if v > 0.0 { l * (v / l).tanh() } else { v } };
        let got: [f32; N] = std::array::from_fn(|i| mix(&|u| { let odd = (own[i] / all) / (u.blocks[i] / u.squares); u.here[i] * most(odd.max(0.02).ln() * LOUD, i).exp() }));
        let wide = |i: usize| got[i] * k;
        // ---- the head: larger on whoever is small, and largest on a child
        let ripe = m.fem + m.masc;
        let g = |z: f32, much: f32| (z * 0.62).clamp(-1.3, 1.3) * much;
        // (what a jaw or a nose does to a face it does to a woman's or a child's more quietly)
        let bold = lerp(0.62, 1.0, m.masc);
        let fat = m.soft / 0.36;
        let mut skull = Skull { broad: g(p.face, 0.9), cheek: g(p.cheek, 0.9), jaw: g(p.jaw, bold), chin_w: g(p.jaw, 0.4 * bold), chin: g(p.more.chin, bold), nose: g(p.nose, bold), brow: g(p.more.forehead, 0.8), soft: fat * 0.8, masc: m.masc, kid: 1.0 - m.grow, old: m.old, neck: [0.0; 2] };
        let heads = lerp(lerp(HEADS[2], HEADS[0], m.grow), lerp(HEADS[0], HEADS[1], m.masc) * k.powf(0.45), ripe);
        let lines = Lines::new(&skull);
        // (from the crown to the chin, as it is drawn)
        let (crown, chin) = (lines.top(), lines.low(0.0));
        let hk = tall / heads / (crown - chin);
        let chin_y = tall - (crown - chin) * hk;
        // ---- what is under it
        let neck = mix(&|u| u.neck[0] * (m.neck_h / u.neck[1]).max(0.05).powf(0.35)) * k;
        let top = chin_y - neck;
        let legs = m.leg() / (m.leg() + m.trunk());
        let hip = top * mix(&|u| u.legs[1] * (legs / u.legs[0]).powf(0.85));
        let long = top - hip;
        let at = |t: f32| hip + long * t;
        let bends: [f32; 3] = std::array::from_fn(|i| at(mix(&|u| u.bends[i])));
        // (squares of theirs, centimetres)
        let sq = tall / all;
        let bust = m.bust * sq / (0.95 * 165.0 / 32.04);
        let b = Build {
            tall, k, fem: m.fem, masc: m.masc, grow: m.grow, old: m.old, soft: (0.1 + 0.9 * fat).clamp(0.0, 1.0), strong: (0.2 + 0.3 * m.masc + 0.36 * m.build).clamp(0.0, 1.0), chin: chin_y, top, neck: wide(8),
            shoulder: wide(0), chest: wide(1), chest_d: wide(2), waist: wide(3).max(7.9 * k), waist_d: wide(4).max(6.3 * k), waist_y: at(mix(&|u| u.waist)), hip: wide(5), hip_d: wide(6), bust: 4.2 * k * bust.max(0.0).powf(0.85), pec: m.masc * (1.5 * (m.pec / 0.14).max(0.05).powf(0.5)).clamp(0.5, 3.2) * k, belly: m.belly * sq * 0.86,
            seat: wide(7), arm: got[11], fore: lerp(1.0, got[11], 0.8), thigh: got[12], knee: got[13], calf: got[14], ankle: got[15], hand: mix(&|u| u.hand), foot: mix(&|u| u.foot) * got[16],
        };
        let hx = wide(5) * mix(&|u| u.hip);
        let kx = (hx * mix(&|u| u.knee)).max(5.0 * b.knee * k * 0.98);
        let ax = (hx * mix(&|u| u.ankle)).min(kx).max(3.0 * b.ankle * k * 1.1);
        let (sx, sy) = (b.shoulder * mix(&|u| u.joint), top - 4.6 * k);
        let (elbow, wrist) = (sy - wide(9), sy - wide(9) - wide(10));
        let high = mix(&|u| u.high) * k;
        let v = Vec3::new;
        // (the knee is a little over half way down from the hip, as it is there)
        let knee = high + (hip - high) * 0.5423;
        let j = Joints {
            pelvis: v(0.0, bends[0], 0.0), spine: v(0.0, bends[1], 0.0), chest: v(0.0, bends[2], 0.0), neck: v(0.0, top - 2.0 * k, 1.1 * k), head: v(0.0, chin_y + 3.4 * hk, 0.55 * k), clav: v(2.7 * k, top - 3.4 * k, 0.0), shoulder: v(sx, sy, 0.0), elbow: v(sx, elbow, 0.0), wrist: v(sx, wrist, 0.0),
            knuckle: v(sx, wrist - 8.0 * b.hand * k, 0.0), thumb: v(sx, wrist - 2.6 * b.hand * k, -2.2 * b.hand * k), hip: v(hx, hip, 0.0), knee: v(kx, knee, 0.0), ankle: v(ax, high, 0.0), ball: v(ax, 1.5 * k, mix(&|u| u.ball * b.foot / u.foot) * k),
        };
        // (the nape is as broad as the neck it goes into)
        skull.neck = [((b.neck / hk - 3.30) * 1.05).clamp(-0.6, 2.7); 2];
        let lines = Lines::new(&skull);
        let seat = Seat { at: v(0.0, chin_y - chin * hk, 0.0), k: hk };
        Frame { body: Body::new(b, j, bones()), skull, lines, seat, tall, m }
    }
    /// Where every joint of theirs is, texels.
    pub fn rest(&self) -> Vec<(B, Vec3)> {
        let j = &self.body.j;
        let mut v = vec![(B::Pelvis, j.pelvis), (B::Spine, j.spine), (B::Chest, j.chest), (B::Neck, j.neck), (B::Head, j.head)];
        let pairs = [(B::ClavL, B::ClavR, j.clav), (B::UArmL, B::UArmR, j.shoulder), (B::FArmL, B::FArmR, j.elbow), (B::HandL, B::HandR, j.wrist), (B::FingL, B::FingR, j.knuckle), (B::ThumbL, B::ThumbR, j.thumb), (B::ThighL, B::ThighR, j.hip), (B::ShinL, B::ShinR, j.knee), (B::FootL, B::FootR, j.ankle), (B::ToeL, B::ToeR, j.ball)];
        v.extend(pairs.into_iter().flat_map(|(l, r, p)| [(l, across(p)), (r, p)]));
        for (i, (lid, brow)) in [(B::LidL, B::BrowL), (B::LidR, B::BrowR)].into_iter().enumerate() {
            let p = self.before(i, 0.0);
            v.extend([(lid, p + Vec3::Y * 1.2 * self.seat.k), (brow, p + Vec3::Y * 3.1 * self.seat.k)]);
        }
        v.into_iter().map(|(b, p)| (b, p * CM)).collect()
    }
    /// The skin before the middle of an eye, 0 their left, or so far over it; centimetres.
    pub fn before(&self, side: usize, up: f32) -> Vec3 {
        let x = bloom_sculpt::head::EYE;
        self.seat.put(self.lines.before(if side == 0 { -x } else { x }, up))
    }
    /// The same body in squares, for everybody who asks for it in those: eight of them are this head, from the chin to the crown.
    pub fn stand(&self) -> Stand {
        let (b, j, m) = (&self.body.b, &self.body.j, &self.m);
        let sq = (self.tall - b.chin) / 8.0;
        let trunk = (b.top - self.body.split) / sq;
        let [o, i, f, r] = self.body.arm_at((j.shoulder.y - j.elbow.y) * 0.5);
        let leg = |y: f32| { let (w, f, r, _) = self.body.leg_at(y); (w * 2.0 / sq, (f + r) / sq) };
        let (thigh, knee, calf, ankle) = (leg(lerp(self.body.split, j.knee.y, 0.3)), leg(j.knee.y), leg(lerp(j.knee.y, j.ankle.y, 0.3)), leg(j.ankle.y + 3.0 * b.k));
        let shin = j.knee.y / sq;
        let wide = |y: f32| self.lines.bone(std::f32::consts::FRAC_PI_2, y).x * 2.0 * self.seat.k / sq;
        let lower = (j.elbow.y - j.wrist.y) / sq * 6.0 / (WRIST - 6.0);
        let m = Measure {
            chest_w: b.chest * 2.0 / sq, chest_d: b.chest_d * 2.0 / sq, chest_h: 0.53 * trunk, waist_w: b.waist * 2.0 / sq, waist_d: b.waist_d * 2.0 / sq, waist_h: 0.18 * trunk, hips_w: b.hip * 2.0 / sq, hips_d: b.hip_d * 2.0 / sq, hips_h: 0.29 * trunk,
            rear: b.seat / sq, bust: b.bust / sq, pec: b.pec / sq, belly: b.belly / sq, arm_w: (o + i) / sq, arm_d: (f + r) / sq, upper: (j.shoulder.y - j.elbow.y) / sq + 1.5, lower,
            leg_w: thigh.0, leg_d: thigh.1, knee_w: knee.0, shin_w: calf.0, ankle_w: ankle.0, thigh: self.body.split / sq - shin, shin, leg_x: j.hip.x / sq, knee_x: (j.knee.x - j.hip.x) / sq,
            neck_h: (b.chin - b.top) / sq, neck_w: b.neck * 2.0 / sq, head_w: wide(4.0), cheek_w: wide(-1.0), chin_w: wide(-6.6), chin_z: 0.0, foot: 23.0 * b.foot * b.k / sq, ..m.clone()
        };
        let y = |p: Vec3| (p.y - self.body.split) / sq;
        Stand { bends: [y(j.pelvis), y(j.spine), y(j.chest)], m, k: sq * CM }
    }
    /// Their outline, for whatever moves them, hits them or is hung on them. `of`: as the other mode has it, of which nothing is left but what has nothing to do with lengths.
    pub fn outline(&self, mut s: Shape) -> Shape {
        let (b, j) = (&self.body, &self.body.j);
        let st = self.stand();
        (s.h, s.ankle, s.knee, s.hip, s.crotch, s.shoulder, s.chin) = (self.tall * CM, j.ankle.y * CM, j.knee.y * CM, j.hip.y * CM, b.split * CM, b.b.top * CM, b.b.chin * CM);
        let trunk = s.shoulder - s.crotch;
        (s.waist, s.chest) = (s.shoulder - trunk * 11.5 / 20.0, s.shoulder - trunk * 5.0 / 20.0);
        (s.head_h, s.head_w, s.head_d) = (8.0 * st.k, st.m.head_w * st.k, 19.4 * self.seat.k * CM);
        (s.shoulder_x, s.yoke, s.hip_x) = (j.shoulder.x * CM, (b.b.top - j.shoulder.y) * CM / s.s, j.hip.x * CM);
        (s.elbow, s.wrist, s.hand_len) = (j.elbow.y * CM, j.wrist.y * CM, 16.6 * b.b.hand * b.b.k * CM);
        (s.foot_len, s.foot_w, s.neck_r) = (23.0 * b.b.foot * b.b.k * CM, 8.6 * b.b.foot * b.b.k * CM, b.b.neck * CM);
        // ---- its rows, each at the height it has always been at
        let down = |r: f32| lerp(b.b.top, b.split, r / 20.0);
        let most = |y: f32, a: f32| [0.0f32, 0.30, 0.55, 0.80].iter().map(|d| b.trunk(a + d, y, bloom_sculpt::body::SKIN).z.abs()).fold(0.0, f32::max);
        let torso = |r: f32| { let y = down(r); [b.wide_at(y) * CM, most(y, 0.0) * CM, most(y, std::f32::consts::PI) * CM] };
        let (hip, knee, ankle, t) = (s.hip, s.knee, s.ankle, s.s);
        let leg = |r: f32| {
            let y = if r < 12.5 { let top = hip + t; top + (knee - top) * r / 12.5 } else { knee + (ankle * 0.55 - knee) * (r - 12.5) / 13.5 } / CM;
            let (w, f, k, m) = b.leg_at(y.min(b.split));
            // (where it is still half of the hips it goes from the middle to their side)
            let u = between(b.split - 13.0 * b.b.k, b.split, y);
            let (inner, outer) = (lerp(m.x - w, 0.0, u).max(0.0), lerp(m.x + w, b.wide_at(y), u));
            let (f, k) = (lerp(f, most(y.max(b.split - 2.0), 0.0), u), lerp(k, most(y.max(b.split - 2.0), std::f32::consts::PI), u));
            [(outer - inner) * 0.5 * CM, f * CM, k * CM, (outer + inner) * 0.5 * CM]
        };
        let (joint, elbow, wrist, top) = (s.shoulder_y(), s.elbow, s.wrist, s.shoulder_y() + crate::body::folk::Born::OVER * st.k);
        let arm = |r: f32| { let y = if r < 9.5 { top + (elbow - top) * r / 9.5 } else { elbow + (wrist - elbow) * (r - 9.5) / 10.5 }; let [o, i, f, k] = b.arm_at((joint - y) / CM); [(o + i) * 0.5 * CM, (f + k) * 0.5 * CM] };
        s.traced(&torso, &leg, &arm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::{BodyForm, Genome, Population, HUMAN};
    use crate::rng::Rng;

    fn someone(male: bool, seed: u64) -> Pheno {
        Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(seed)))
    }
    fn plain(male: bool) -> Pheno {
        Pheno { form: BodyForm::Classic, height: if male { 178.0 } else { 165.0 }, limb: 0.0, hip: 0.0, waist: 0.0, bust: 0.0, seat: 0.0, shoulder: 0.0, frame: 0.0, face: 0.0, jaw: 0.0, cheek: 0.0, nose: 0.0, more: Default::default(), ..someone(male, 21) }
    }
    const USUALLY: Condition = Condition { age: 26.0, fat: 0.35, muscle: 0.4, pregnant: 0.0 };

    /// Somebody with nothing special about them is the figure that was drawn and agreed on, to a few millimetres.
    #[test]
    fn whoever_is_as_usual_is_as_they_were_drawn() {
        for male in [false, true] {
            let f = Frame::of(&plain(male), &USUALLY);
            let w = bloom_sculpt::some::somebody(male, if male { 178.0 } else { 165.0 });
            let (a, b) = (&f.body.b, &w.b);
            for (what, x, y, near) in [("shoulders", a.shoulder, b.shoulder, 0.3), ("a chest", a.chest, b.chest, 0.3), ("a waist", a.waist, b.waist, 0.3), ("its height", a.waist_y, b.waist_y, 0.8), ("hips", a.hip, b.hip, 0.3), ("a neck", a.neck, b.neck, 0.2), ("a bust", a.bust, b.bust, 0.3), ("a seat", a.seat, b.seat, 0.3), ("the chin", a.chin, b.chin, 0.9), ("the shoulders' height", a.top, b.top, 0.9), ("an arm", a.arm, b.arm, 0.06), ("a thigh", a.thigh, b.thigh, 0.04), ("a knee", f.body.j.knee.y, w.j.knee.y, 1.0), ("a wrist", f.body.j.wrist.y, w.j.wrist.y, 1.2)] {
                assert!((x - y).abs() < near, "{what} of {}: {x} and not {y}", if male { "a man" } else { "a woman" });
            }
        }
    }
    /// Each gene does here what it does there, the same way; and none of it takes anybody apart.
    #[test]
    fn genes_do_the_same_here() {
        type Set = fn(&mut Pheno, f32);
        type Get = fn(&Frame) -> f32;
        let all: [(&str, Set, Get, f32); 9] = [
            ("shoulders", |p, v| p.shoulder = v, |f| f.body.b.shoulder, 0.5), ("a waist", |p, v| p.waist = v, |f| f.body.b.waist, 0.5), ("hips", |p, v| p.hip = v, |f| f.body.b.hip, 0.7), ("a seat", |p, v| p.seat = v, |f| f.body.b.seat, 0.3), ("thighs", |p, v| p.more.thigh = v, |f| f.body.b.thigh, 0.05),
            ("a neck", |p, v| p.more.neck = v, |f| f.body.b.chin - f.body.b.top, 1.0), ("legs", |p, v| p.limb = v, |f| f.body.j.hip.y, 2.0), ("a face", |p, v| p.face = v, |f| f.lines.bone(1.57, 0.0).x, 0.2), ("a jaw", |p, v| p.jaw = v, |f| f.lines.bone(1.57, -6.0).x, 0.15),
        ];
        for male in [false, true] {
            for (what, set, get, least) in all {
                let at = |v: f32| { let mut p = plain(male); set(&mut p, v); get(&Frame::of(&p, &USUALLY)) };
                assert!(at(1.8) - at(-1.8) > least * if male { 0.3 } else { 1.0 }, "{what}: {} and {}", at(-1.8), at(1.8));
            }
        }
        let bust = |v: f32| Frame::of(&Pheno { bust: v, ..plain(false) }, &USUALLY).body.b.bust;
        assert!(bust(1.8) - bust(-1.8) > 1.0);
        let due = |v: f32| Frame::of(&plain(false), &Condition { pregnant: v, ..USUALLY }).body.b.belly;
        assert!(due(0.1) < 0.3 && due(1.0) > 9.0);
    }
    /// A girl and a boy have one and the same body until they are eighteen, straight at the sides, and nothing in front of it.
    #[test]
    fn a_child_has_the_body_of_a_child_here_too() {
        for seed in 0..30 {
            let (girl, boy) = (someone(false, seed), someone(true, seed + 100));
            for age in [0.5, 3.0, 7.0, 11.0, 14.0, 16.0, 17.95] {
                for p in [&girl, &boy] {
                    let f = Frame::of(p, &Condition { age, fat: 0.35, muscle: 0.4, pregnant: 1.0 });
                    let b = &f.body.b;
                    assert!(b.fem == 0.0 && b.masc == 0.0 && b.bust == 0.0 && b.pec == 0.0 && b.seat < 1.2, "{age}: {b:?}");
                    assert!(b.hip / b.waist < 1.10 && b.chest / b.waist < 1.08, "straight sides at {age}: {} {} {}", b.chest, b.waist, b.hip);
                    assert!((f.tall - height(p, age) / CM).abs() < 0.01);
                }
            }
            let (baby, grown) = (Frame::of(&girl, &Condition { age: 0.5, ..USUALLY }), Frame::of(&girl, &USUALLY));
            let heads = |f: &Frame| f.tall / (f.tall - f.body.b.chin);
            assert!(heads(&baby) < 4.4 && (6.6..8.0).contains(&heads(&grown)), "{} and {}", heads(&baby), heads(&grown));
        }
    }
    /// Whoever it is, the outline has everything in its place, and they weigh what they weigh in the other mode.
    #[test]
    fn an_outline_hangs_together() {
        for seed in 0..40 {
            let p = someone(seed % 2 == 0, seed);
            for age in [0.5, 4.0, 9.0, 15.0, 25.0, 80.0] {
                let c = Condition { age, fat: p.fat_set, muscle: p.muscle, pregnant: 0.0 };
                let (s, q) = (super::super::shape(&p, &c), Shape::blocks(&p, &c));
                assert!(s.shoulder < s.chin && s.waist < s.chest && s.knee < s.hip && s.ankle < s.knee && s.wrist < s.elbow && s.elbow < s.shoulder, "{age}: {s:?}");
                assert!((s.h - q.h).abs() < 0.01 && (s.mass() - q.mass()).abs() < 0.01 && (s.chin + s.head_h - s.h).abs() < 0.02);
                for k in 0..=20 {
                    let (t, a, g) = (s.torso(k as f32), s.arm(1.0, k as f32), s.leg(1.0, k as f32 * 1.3));
                    for q in [t, a, g] { assert!(q.hw > 0.3 && q.hf > 0.2 && q.hb > 0.2 && q.hw.is_finite() && q.y.is_finite(), "{age}, row {k}: {q:?}"); }
                }
                assert!(s.eye(0).x < 0.0 && s.eye(1).x > 0.0 && s.eye(0).y > s.chin && s.eye(0).y < s.h);
            }
        }
    }
}
