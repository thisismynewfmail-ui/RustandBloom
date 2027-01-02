//! Body proportions.
//!
//! Every body part is described by a smooth cross-section profile `Sec(row)`, where
//! `row` runs down the part in *design texels*. Skin, clothing, wounds and contact
//! zones all sample the same profiles, so a garment is guaranteed to fit whoever
//! puts it on and a hit always lands on the texel it looks like it landed on.

use crate::genome::{BodyForm, Pheno};
use glam::Vec3;

/// Texels per metre.
pub const PX: f32 = 32.0;

pub const TORSO_ROWS: f32 = 20.0;
pub const LEG_ROWS: f32 = 26.0;
pub const ARM_ROWS: f32 = 20.0;

/// One cross-section: a chamfered, slightly bulging rectangle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sec {
    pub y: f32,
    pub cx: f32,
    pub cz: f32,
    /// half width (x)
    pub hw: f32,
    /// depth in front of centre (-z)
    pub hf: f32,
    /// depth behind centre (+z)
    pub hb: f32,
    /// corner chamfer
    pub ch: f32,
    /// outward bulge at the middle of each face
    pub bu: f32,
}

impl Sec {
    /// Raise the top edge of a worn shell so it never shares a plane with the skin.
    pub fn lifted(mut self, r: f32, t: f32) -> Sec {
        self.y += t * 0.85 * (1.0 - r).clamp(0.0, 1.0);
        self
    }
    /// Twelve perimeter points, three per face, starting at the front.
    /// Order: front (their right to left), left, back, right.
    pub fn ring(&self, t: f32) -> [Vec3; 12] {
        let (w, f, b) = (self.hw + t, self.hf + t, self.hb + t);
        let c = (self.ch + t * 0.35).min(w * 0.8).min((f + b) * 0.4);
        let u = self.bu;
        let zm = (b - f) * 0.5;
        let p = |x: f32, z: f32| Vec3::new(self.cx + x, self.y, self.cz + z);
        [
            p(w - c, -f),
            p(0.0, -f - u),
            p(-w + c, -f),
            p(-w, -f + c),
            p(-w - u, zm),
            p(-w, b - c),
            p(-w + c, b),
            p(0.0, b + u),
            p(w - c, b),
            p(w, b - c),
            p(w + u, zm),
            p(w, -f + c),
        ]
    }
}

/// Monotone cubic through `(row, value)` knots: smooth, and never overshoots.
#[derive(Clone, Debug, Default)]
pub struct Curve {
    x: Vec<f32>,
    y: Vec<f32>,
    m: Vec<f32>,
}

impl Curve {
    pub fn new(x: &[f32], y: &[f32]) -> Curve {
        let n = x.len();
        debug_assert_eq!(n, y.len());
        let d: Vec<f32> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / (x[i + 1] - x[i])).collect();
        let mut m = vec![0.0; n];
        m[0] = d[0];
        m[n - 1] = d[n - 2];
        for i in 1..n - 1 {
            m[i] = if d[i - 1] * d[i] <= 0.0 { 0.0 } else { (d[i - 1] + d[i]) * 0.5 };
        }
        for i in 0..n - 1 {
            if d[i].abs() < 1e-6 {
                m[i] = 0.0;
                m[i + 1] = 0.0;
            } else {
                let (a, b) = (m[i] / d[i], m[i + 1] / d[i]);
                let s = a * a + b * b;
                if s > 9.0 {
                    let t = 3.0 / s.sqrt();
                    m[i] = t * a * d[i];
                    m[i + 1] = t * b * d[i];
                }
            }
        }
        Curve { x: x.to_vec(), y: y.to_vec(), m }
    }
    pub fn at(&self, v: f32) -> f32 {
        let n = self.x.len();
        if v <= self.x[0] {
            return self.y[0];
        }
        if v >= self.x[n - 1] {
            return self.y[n - 1];
        }
        let i = (0..n - 1).find(|&i| v < self.x[i + 1]).unwrap_or(n - 2);
        let h = self.x[i + 1] - self.x[i];
        let t = (v - self.x[i]) / h;
        let (t2, t3) = (t * t, t * t * t);
        self.y[i] * (2.0 * t3 - 3.0 * t2 + 1.0)
            + self.m[i] * h * (t3 - 2.0 * t2 + t)
            + self.y[i + 1] * (-2.0 * t3 + 3.0 * t2)
            + self.m[i + 1] * h * (t3 - t2)
    }
}

/// How life, rather than inheritance, has treated this body.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Condition {
    pub age: f32,
    /// 0 starved .. 1 obese
    pub fat: f32,
    /// 0 wasted .. 1 powerful
    pub muscle: f32,
    /// 0 none .. 1 full term
    pub pregnant: f32,
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub male: bool,
    pub adult: bool,
    /// Standing height, texels.
    pub h: f32,
    /// Thickness scale relative to the 53-texel design body.
    pub s: f32,
    pub ankle: f32,
    pub knee: f32,
    pub hip: f32,
    pub crotch: f32,
    pub waist: f32,
    pub chest: f32,
    pub shoulder: f32,
    pub chin: f32,
    pub head_h: f32,
    pub head_w: f32,
    pub head_d: f32,
    pub shoulder_x: f32,
    /// how far under the top of the torso an arm is hung, in thicknesses
    pub yoke: f32,
    pub hip_x: f32,
    pub elbow: f32,
    pub wrist: f32,
    pub hand_len: f32,
    pub foot_len: f32,
    pub foot_w: f32,
    pub neck_r: f32,
    /// 0 soft .. 1 strong
    pub jaw: f32,
    /// Forward stoop of the very old, radians.
    pub stoop: f32,
    /// What hangs from the hips, when anything does.
    pub drape: Option<super::drape::Drape>,
    /// Limbs that did not come with this body, each with measurements of its own (`droid`). Nobody born has any.
    pub odd: Option<std::sync::Arc<Odd>>,
    /// all of it is one block, down to the ground, and so high up in it are the eyes, texels (`droid::pressed`)
    pub block: Option<f32>,
    /// What there is of whoever was born, and not cast: their own measures, their face, and what hangs on them (`folk`)
    pub born: Option<std::sync::Arc<super::folk::Born>>,
    torso: [Curve; 3],
    leg: [Curve; 4],
    arm: [Curve; 2],
}

/// An arm's measurements: where its joints are, in the body it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmAt {
    /// thickness scale, as `Shape::s`
    pub s: f32,
    /// how far out it hangs
    pub x: f32,
    /// the height of the upper edge, the joint, the elbow, the wrist
    pub top: f32,
    pub joint: f32,
    pub elbow: f32,
    pub wrist: f32,
    pub hand_len: f32,
}
/// A leg's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegAt {
    pub s: f32,
    pub x: f32,
    pub hip: f32,
    pub knee: f32,
    /// how high the ankle is over its own sole, and where that sole is when both legs hang straight: nought, except on
    /// the shorter of two that do not match
    pub ankle: f32,
    pub sole: f32,
    pub foot_len: f32,
    pub foot_w: f32,
}
/// Limbs of other makes: left, right.
#[derive(Clone, Debug)]
pub struct Odd {
    arm: [(ArmAt, [Curve; 2]); 2],
    leg: [(LegAt, [Curve; 4]); 2],
}
/// 0 for the left, 1 for the right.
fn hand(side: f32) -> usize {
    (side > 0.0) as usize
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Fraction of adult height reached at an age (WHO growth curves, coarsely).
pub fn growth(age: f32, male: bool) -> f32 {
    let stop = if male { 17.5 } else { 15.5 };
    let xs = [0.0, 1.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, stop];
    let ys = if male {
        [0.285, 0.43, 0.495, 0.585, 0.655, 0.72, 0.78, 0.845, 0.925, 1.0]
    } else {
        [0.30, 0.455, 0.525, 0.62, 0.70, 0.775, 0.845, 0.925, 0.985, 1.0]
    };
    Curve::new(&xs, &ys).at(age.max(0.0))
}

impl Condition {
    /// The build someone settles at with ordinary food and work.
    pub fn natural(p: &Pheno, age: f32) -> Condition {
        Condition { age, fat: 0.10 + 0.5 * p.fat_set, muscle: 0.15 + 0.5 * p.muscle, pregnant: 0.0 }
    }
}

/// How tall somebody is standing up, texels.
pub fn height(p: &Pheno, age: f32) -> f32 {
    // (the spine settles late in life)
    p.height * PX / 100.0 * growth(age, p.male) * (1.0 - 0.045 * smooth(55.0, 90.0, age))
}

impl Shape {
    /// Somebody who was born, as people are drawn just now: in blocks, or (`real`) the way they are in the realism mode.
    pub fn new(p: &Pheno, c: &Condition) -> Shape {
        if super::real::on() { super::real::shape(p, c) } else { Shape::blocks(p, c) }
    }
    /// The outline that everything else goes by, taken off their own measures (`folk::Measure`), row by row at the same height.
    pub fn blocks(p: &Pheno, c: &Condition) -> Shape {
        use super::folk::{rings, Born, Features, Measure, Rings, Stand};
        let h = height(p, c.age);
        let m = Measure::of(p, c);
        let k = h / m.total();
        let youth = 1.0 - smooth(3.0, 17.0, c.age);
        let s = h / 53.0 * (1.0 + 0.30 * youth);
        let (crotch, trunk) = (k * m.leg(), k * m.trunk());
        let shoulder = crotch + trunk;
        // (a thigh turns a little higher up than it begins, inside the hips, and so does an ankle over its sole)
        let hip = crotch + 0.9 * k * (0.7 + 0.3 * m.grow);
        let (waist, chest) = (shoulder - trunk * 11.5 / TORSO_ROWS, shoulder - trunk * 5.0 / TORSO_ROWS);
        let bends = [hip + 1.2 * s, waist - 0.6 * s, chest - 1.2 * s].map(|y| (y - crotch) / k);
        let stand = Stand { m, k, bends };
        let (rows, m) = (Rings::of(&stand), &stand.m);
        let (foot, hand) = (m.foot(), m.hand());
        // each of its rows is the ring at the same height
        fn along(q: &rings::Profile, y: f32) -> rings::Ring {
            let v = &q.0;
            let i = v.windows(2).position(|w| y >= w[1].y).unwrap_or(v.len() - 2);
            let (a, b) = (v[i], v[i + 1]);
            q.at(a.r + (b.r - a.r) * ((a.y - y) / (a.y - b.y).max(1e-4)).clamp(0.0, 1.0))
        }
        let line = |n: usize, f: &dyn Fn(f32) -> f32| { let r: Vec<f32> = (0..=n).map(|i| i as f32).collect(); let y: Vec<f32> = r.iter().map(|r| f(*r)).collect(); Curve::new(&r, &y) };
        let torso = |r: f32| along(&rows.trunk, (1.0 - r / TORSO_ROWS) * trunk / k);
        let (knee, ankle) = (k * m.shin, k * foot.high);
        let leg_y = |r: f32| { let top = hip + s; if r < 12.5 { top + (knee - top) * r / 12.5 } else { knee + (ankle * 0.55 - knee) * (r - 12.5) / (LEG_ROWS - 12.5) } };
        let leg = |r: f32| along(&rows.legs[1], (leg_y(r) - crotch) / k);
        let joint = shoulder - 1.62 * k;
        let (elbow, wrist, over) = (joint - (m.upper - 1.5) * k, joint - (m.upper - 1.5 - hand.at) * k, Born::OVER * k);
        let arm_y = |r: f32| if r < 9.5 { joint + over + (elbow - joint - over) * r / 9.5 } else { elbow + (wrist - elbow) * (r - 9.5) / (ARM_ROWS - 9.5) };
        let arm = |r: f32| along(&rows.arms[1], (arm_y(r) - joint) / k);
        Shape {
            male: p.male, adult: c.age >= 18.0, h, s, ankle, knee, hip, crotch, waist, chest, shoulder, chin: shoulder + k * m.neck_h,
            head_h: 8.0 * k, head_w: m.head_w * k, head_d: 8.0 * k, shoulder_x: (m.chest_w / 2.0 + m.arm_w / 2.0 - 0.05) * k, yoke: 1.62 * k / s, hip_x: m.leg_x * k, elbow, wrist, hand_len: (hand.palm + hand.first + hand.last) * k,
            foot_len: m.foot * k / 0.95, foot_w: foot.wide * k, neck_r: m.neck_w * 0.5 * k, jaw: (0.5 + 0.18 * p.jaw + 0.28 * m.masc).clamp(0.0, 1.0), stoop: 0.30 * smooth(62.0, 92.0, c.age),
            drape: None, odd: None, block: None,
            torso: [line(20, &|r| torso(r).w * 0.5 * k), line(20, &|r| -torso(r).f * k), line(20, &|r| torso(r).b * k)],
            leg: [line(26, &|r| leg(r).w * 0.5 * k), line(26, &|r| -leg(r).f * k), line(26, &|r| leg(r).b * k), line(26, &|r| (m.leg_x + leg(r).x) * k)],
            arm: [line(20, &|r| arm(r).w * 0.5 * k), line(20, &|r| (arm(r).b - arm(r).f) * 0.5 * k)],
            born: Some(std::sync::Arc::new(Born { face: Features::of(p, &stand.m), strands: vec![], over: 0.0, custom: 0, crest: 0.6, real: None, stand })),
        }
    }
    /// The outline that whatever is cast is made after (`droid::book`): a mould of its own, and nobody's body any more.
    pub fn cast(p: &Pheno, c: &Condition) -> Shape {
        let adult = c.age >= 18.0;
        let g = growth(c.age, p.male);
        // spinal compression late in life
        let shrink = 1.0 - 0.045 * smooth(55.0, 90.0, c.age);
        let h = p.height * PX / 100.0 * g * shrink;
        // children are proportionally wider and larger headed
        let youth = 1.0 - smooth(3.0, 17.0, c.age);
        let s = h / 53.0 * (1.0 + 0.30 * youth);

        // The reference is a shade over four heads tall; that ratio is most of its charm.
        let head_frac = 0.238 + 0.100 * youth + if p.male && adult { -0.006 } else { 0.0 };
        let head_h = (h * head_frac).clamp(7.5, 14.4);
        let chin = h - head_h;
        // (a grown woman's head is carried a little clear of her shoulders)
        let woman = adult && !p.male;
        let shoulder = chin - if woman { 1.25 } else { 0.70 } * (h / 53.0);
        // Measured off the reference: belt 6.5/24 of the way from shoulder to floor,
        // hips fullest at 10/24, knees at 16/24.
        let leg_share = if p.male && adult { 0.478 } else if woman { 0.472 } else { 0.466 } + 0.012 * p.limb.clamp(-2.0, 2.0) - 0.050 * youth;
        let hip = h * leg_share;
        let crotch = hip - 1.5 * (h / 53.0);
        let ankle = 2.9 * s.min(h / 44.0);
        let knee = ankle + (hip - ankle) * 0.485;
        let torso_len = shoulder - crotch;
        let waist = shoulder - torso_len * 11.5 / TORSO_ROWS;
        let chest = shoulder - torso_len * 5.0 / TORSO_ROWS;

        let df = c.fat - 0.35;
        let dm = c.muscle - 0.4;
        let fat = |k: f32| df * k;
        let k = s;
        let r = [0.0, 1.0, 3.0, 5.0, 6.4, 8.0, 11.5, 14.5, 17.6, 19.2, 20.0];

        let (mut hw, mut hf, mut hb);
        if !adult {
            // Neutral body plan for everyone under 18.
            hw = [4.2, 5.0, 5.2, 5.2, 5.15, 5.05, 5.0, 5.05, 5.15, 5.1, 4.9];
            hf = [2.0, 2.6, 2.9, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 2.8];
            hb = [2.2, 2.7, 2.8, 2.8, 2.7, 2.6, 2.6, 2.7, 2.9, 2.9, 2.7];
            for i in 0..11 {
                hw[i] += fat(1.6);
                hf[i] += fat(2.0) * smooth(4.0, 11.0, r[i]);
            }
        } else if p.male {
            hw = [5.0, 6.35, 6.65, 6.5, 6.25, 5.8, 5.35, 5.5, 5.8, 5.75, 5.5];
            hf = [2.3, 3.1, 3.7, 3.95, 3.75, 3.25, 3.0, 3.1, 3.25, 3.2, 3.0];
            hb = [2.5, 3.15, 3.35, 3.15, 2.95, 2.75, 2.75, 3.0, 3.45, 3.4, 3.05];
            for i in 0..11 {
                let up = 1.0 - smooth(5.0, 11.0, r[i]);
                let mid = smooth(6.0, 11.0, r[i]) * (1.0 - smooth(15.0, 20.0, r[i]));
                hw[i] += up * (0.32 * p.shoulder + 0.25 * p.frame + 1.5 * dm) + mid * (fat(3.0) + 0.25 * p.waist);
                hf[i] += up * (0.8 * dm + fat(1.0)) + mid * fat(6.0);
                hb[i] += up * 0.5 * dm + mid * fat(1.6);
            }
        } else {
            let low = 0.6 + 0.8 * p.fat_low;
            hw = [3.7, 4.55, 4.78, 4.78, 4.62, 4.30, 4.00, 5.05, 6.36, 6.50, 6.44];
            hf = [2.0, 2.5, 2.8, 2.9, 2.85, 2.6, 2.5, 2.85, 3.25, 3.3, 3.1];
            hb = [2.2, 2.6, 2.7, 2.6, 2.5, 2.35, 2.45, 3.25, 4.35, 4.45, 4.2];
            let bust = (1.85 + 0.50 * p.bust + fat(2.2)).clamp(0.35, 3.6);
            let bump = [0.0, 0.08, 0.46, 0.86, 1.0, 0.10, 0.0, 0.0, 0.0, 0.0, 0.0];
            for i in 0..11 {
                let up = 1.0 - smooth(5.0, 11.0, r[i]);
                let mid = smooth(6.0, 11.0, r[i]) * (1.0 - smooth(14.0, 18.0, r[i]));
                let lo = smooth(12.0, 17.0, r[i]);
                hw[i] += up * (0.26 * p.shoulder + 0.2 * p.frame + 0.7 * dm)
                    + mid * (fat(3.2) + 0.28 * p.waist)
                    + lo * (0.50 * p.hip + fat(2.6) * low);
                hf[i] += bump[i] * bust + mid * fat(4.6) + lo * fat(2.0);
                hb[i] += mid * fat(1.3) + lo * (0.38 * p.seat + fat(2.2) * low + 0.5 * dm);
            }
        }
        if adult && c.pregnant > 0.0 {
            let b = [0.0, 0.0, 0.0, 0.1, 0.25, 0.55, 0.95, 1.0, 0.6, 0.15, 0.0];
            for i in 0..11 {
                hf[i] += b[i] * 5.0 * smooth(0.18, 1.0, c.pregnant);
                hw[i] += b[i] * 0.7 * smooth(0.18, 1.0, c.pregnant);
            }
        }
        let sc = |a: &[f32]| -> Vec<f32> { a.iter().map(|v| (v * k).max(0.8)).collect() };
        let torso = [Curve::new(&r, &sc(&hw)), Curve::new(&r, &sc(&hf)), Curve::new(&r, &sc(&hb))];

        // legs
        let lr = [0.0, 2.0, 5.0, 9.0, 12.5, 14.5, 17.5, 21.0, 24.0, 26.0];
        let (mut lw, mut lf, mut lb);
        if !adult {
            lw = [2.45, 2.5, 2.5, 2.4, 2.3, 2.3, 2.3, 2.1, 2.0, 2.0];
            lf = [2.5, 2.5, 2.5, 2.4, 2.3, 2.25, 2.2, 2.0, 2.0, 2.0];
            lb = [2.5, 2.5, 2.5, 2.4, 2.2, 2.3, 2.35, 2.1, 2.0, 2.0];
        } else if p.male {
            lw = [2.85, 3.0, 3.05, 2.9, 2.7, 2.65, 2.8, 2.45, 2.3, 2.3];
            lf = [3.0, 3.2, 3.25, 3.05, 2.85, 2.7, 2.6, 2.4, 2.3, 2.3];
            lb = [3.1, 3.1, 3.0, 2.75, 2.55, 2.75, 3.05, 2.5, 2.3, 2.3];
        } else {
            // drawn after the same mould as the made ones (`droid::book::DOLL`), only softer: full above, fine at the knee
            // and at the ankle, and with a calf between the two
            lw = [2.98, 3.08, 3.02, 2.62, 2.20, 2.16, 2.36, 2.04, 1.84, 1.84];
            lf = [3.0, 3.12, 3.06, 2.70, 2.36, 2.20, 2.10, 1.98, 1.94, 1.98];
            lb = [4.10, 4.02, 3.50, 2.74, 2.24, 2.42, 2.78, 2.28, 1.98, 2.00];
        }
        for i in 0..10 {
            let th = 1.0 - smooth(8.0, 14.0, lr[i]);
            let fk = fat(2.2) * th + fat(0.9) * (1.0 - th) + dm * 0.9;
            let gy = if adult && !p.male { 0.16 * p.hip * th } else { 0.0 };
            lw[i] += fk + gy;
            lf[i] += fk * 0.8;
            lb[i] += fk * 0.8 + if adult && !p.male { 0.12 * p.seat * th } else { 0.0 };
        }
        let hip_hw = Curve::new(&r, &sc(&hw)).at(18.0);
        let top_w = lw[1] * k;
        let x0 = (hip_hw - top_w - 0.05).max(top_w * 0.72);
        // Keep the inner faces a hair apart so the legs read as two columns with no
        // daylight between them; wide stances come from the pose, not the build.
        let gap = if woman { [0.0, 0.02, 0.10, 0.30, 0.52, 0.58, 0.46, 0.62, 0.76, 0.76] } else { [0.0, 0.0, 0.15, 0.3, 0.4, 0.45, 0.45, 0.5, 0.55, 0.55] };
        let mut lx = [0.0f32; 10];
        for i in 0..10 {
            let close = lw[i] * k + gap[i] * k;
            let t = smooth(0.0, 11.0, lr[i]);
            lx[i] = x0 + (close - x0) * t;
        }
        let leg = [
            Curve::new(&lr, &sc(&lw)),
            Curve::new(&lr, &sc(&lf)),
            Curve::new(&lr, &sc(&lb)),
            Curve::new(&lr, &lx),
        ];

        // arms
        let form = match p.form {
            BodyForm::Classic => 1.08,
            BodyForm::Broad => 1.22,
            _ => 0.92,
        } * if p.male && adult { 1.12 } else { 1.0 };
        let ar = [0.0, 1.0, 3.0, 6.0, 9.5, 11.0, 14.0, 17.5, 20.0];
        // (and a woman's are finer toward the wrist)
        let (mut aw, mut ad) = if woman {
            ([1.30, 1.42, 1.43, 1.36, 1.27, 1.26, 1.22, 1.12, 1.05], [1.50, 1.68, 1.70, 1.62, 1.50, 1.48, 1.42, 1.30, 1.22])
        } else {
            ([1.35, 1.48, 1.50, 1.46, 1.42, 1.42, 1.40, 1.36, 1.34], [1.6, 1.80, 1.84, 1.80, 1.74, 1.74, 1.70, 1.64, 1.62])
        };
        for i in 0..9 {
            let up = 1.0 - smooth(7.0, 14.0, ar[i]);
            aw[i] = aw[i] * form + fat(1.1) * (0.4 + 0.6 * up) + dm * (0.35 + 0.75 * up);
            ad[i] = ad[i] * form + fat(1.2) * (0.4 + 0.6 * up) + dm * (0.35 + 0.75 * up);
        }
        let arm = [Curve::new(&ar, &sc(&aw)), Curve::new(&ar, &sc(&ad))];
        let shoulder_x = torso[0].at(1.6) + arm[0].at(1.5) - 0.25 * k;
        // Shoulder to fingertip is 10/24 of shoulder height on the reference: the
        // hands finish level with the hips, not down the thigh.
        let arm_len = shoulder * if p.male && adult { 0.440 } else { 0.420 } * (1.0 + 0.012 * p.limb.clamp(-2.0, 2.0));
        let hand_len = 3.1 * k;
        let limb = arm_len - hand_len - 1.15 * k;
        let sh_y = shoulder - 1.3 * k;
        let elbow = sh_y - limb * 0.50;
        let wrist = sh_y - limb;

        Shape {
            male: p.male,
            adult,
            h,
            s,
            ankle,
            knee,
            hip,
            crotch,
            waist,
            chest,
            shoulder,
            chin,
            head_h,
            head_w: head_h * (1.0 + 0.012 * p.face.clamp(-2.0, 2.0) * -1.0) + fat(0.8),
            head_d: head_h * 1.0,
            shoulder_x,
            yoke: 1.3,
            hip_x: x0,
            elbow,
            wrist,
            hand_len,
            foot_len: h * 0.136,
            foot_w: if woman { 3.95 } else { 4.35 } * k * if p.male { 1.1 } else { 1.0 },
            neck_r: (if p.male && adult { 2.75 } else if woman { 2.15 } else { 2.25 } + 0.5 * dm + fat(0.6)) * k,
            jaw: (0.5 + 0.18 * p.jaw + if p.male && adult { 0.28 } else { 0.0 }).clamp(0.0, 1.0),
            stoop: 0.30 * smooth(62.0, 92.0, c.age),
            drape: None,
            odd: None,
            block: None,
            born: None,
            torso,
            leg,
            arm,
        }
    }

    pub fn shoulder_y(&self) -> f32 {
        self.shoulder - self.yoke * self.s
    }
    /// The middle of an eye, 0 their left and 1 their right, on the front of a head that is held straight: texels, from the ground between the feet.
    pub fn eye(&self, side: usize) -> Vec3 {
        let to = if side == 0 { -1.0 } else { 1.0 };
        match (&self.born, self.block) {
            (Some(b), _) => b.eye(side),
            (_, Some(y)) => Vec3::new(to * 3.0 * self.head_h / 13.0, y, -self.head_d * 0.5),
            _ => { let hh = self.head_h / 13.0; Vec3::new(to * 3.0 * hh, self.chin + 3.7 * hh, 0.4 * self.s - self.head_d * 0.5) }
        }
    }

    /// How high they look out of it when they stand up straight, texels: between the eyes.
    pub fn outlook(&self) -> f32 {
        if self.born.is_some() { (self.eye(0).y + self.eye(1).y) * 0.5 } else { self.h * 0.925 }
    }

    pub fn arm_at(&self, side: f32) -> ArmAt {
        match &self.odd {
            Some(o) => o.arm[hand(side)].0,
            None => ArmAt { s: self.s, x: self.shoulder_x, top: self.shoulder_y() + self.born.as_ref().map_or(1.15 * self.s, |b| super::folk::Born::OVER * b.stand.k), joint: self.shoulder_y(), elbow: self.elbow, wrist: self.wrist, hand_len: self.hand_len },
        }
    }
    pub fn leg_at(&self, side: f32) -> LegAt {
        match &self.odd {
            Some(o) => o.leg[hand(side)].0,
            None => LegAt { s: self.s, x: self.hip_x, hip: self.hip, knee: self.knee, ankle: self.ankle, sole: 0.0, foot_len: self.foot_len, foot_w: self.foot_w },
        }
    }

    /// A body put together out of several: the head of one, the torso of another, arms and legs of whoever had them.
    /// Every part keeps its own size. `stand` is how high the hips are when there are no legs to say so.
    pub fn joined(head: &Shape, torso: &Shape, arms: [&Shape; 2], legs: [Option<&Shape>; 2], stand: f32) -> Shape {
        // both legs hang from one height, and the shorter one does not reach the ground: that is for whoever walks on them
        let long = legs.iter().flatten().map(|l| l.hip).fold(0.0f32, f32::max);
        let hip = if long > 0.0 { long } else { stand };
        let mut s = torso.clone();
        let up = hip - torso.hip;
        for y in [&mut s.hip, &mut s.crotch, &mut s.waist, &mut s.chest, &mut s.shoulder, &mut s.chin, &mut s.elbow, &mut s.wrist, &mut s.knee] {
            *y += up;
        }
        (s.head_h, s.head_w, s.head_d, s.jaw) = (head.head_h, head.head_w, head.head_d, head.jaw);
        s.chin = s.shoulder + (torso.chin - torso.shoulder).max(0.42 * head.head_h / 12.6);
        s.h = s.chin + s.head_h;
        s.neck_r = torso.neck_r.min(head.head_w * 0.32);
        let side = |i: usize| if i == 0 { -1.0f32 } else { 1.0 };
        let arm = [0, 1].map(|i| {
            let a = arms[i];
            let q = a.arm_at(side(i));
            let (curves, wide) = match &a.odd { Some(o) => (o.arm[i].1.clone(), o.arm[i].1[0].at(1.5)), None => (a.arm.clone(), a.arm[0].at(1.5)) };
            // it hangs off this torso, not the one it was made for
            let joint = s.shoulder - torso.yoke * torso.s;
            let d = joint - q.joint;
            (ArmAt { x: torso.shoulder_x - torso.arm[0].at(1.5) + wide, top: q.top + d, joint, elbow: q.elbow + d, wrist: q.wrist + d, ..q }, curves)
        });
        let leg = [0, 1].map(|i| {
            let l = legs[i].or(legs[1 - i]).unwrap_or(torso);
            let q = l.leg_at(side(i));
            let mut curves = match &l.odd { Some(o) => o.leg[i].1.clone(), None => l.leg.clone() };
            // under these hips, and beside whatever the other one is
            let x = torso.hip_x.max(q.x * 0.72);
            let mv = x - q.x;
            for v in &mut curves[3].y {
                *v = (*v + mv).max(0.2);
            }
            let d = hip - q.hip;
            (LegAt { x, hip, knee: q.knee + d, sole: q.sole + d, ..q }, curves)
        });
        (s.elbow, s.wrist, s.hand_len, s.shoulder_x) = (arm[1].0.elbow, arm[1].0.wrist, arm[1].0.hand_len, arm[0].0.x.max(arm[1].0.x));
        (s.knee, s.ankle, s.foot_len, s.foot_w, s.hip_x) = (leg[1].0.knee, leg[1].0.ankle, leg[1].0.foot_len, leg[1].0.foot_w, leg[1].0.x);
        s.odd = Some(std::sync::Arc::new(Odd { arm, leg }));
        s.drape = None;
        s
    }

    /// How far the end of its neck stands out under the jaw, texels. (Whoever is a block has none.)
    pub fn stub(&self) -> f32 {
        if self.block.is_some() { 0.0 } else { 0.55 * self.head_h / 12.6 }
    }
    /// Nothing but the head, standing on the end of its neck: everything else is where the ground is.
    pub fn only_head(mut self) -> Shape {
        let neck = 0.55 * self.head_h / 12.6;
        for y in [&mut self.hip, &mut self.crotch, &mut self.waist, &mut self.chest, &mut self.shoulder, &mut self.elbow, &mut self.wrist, &mut self.knee, &mut self.ankle] {
            *y = 0.0;
        }
        self.chin = neck;
        self.h = neck + self.head_h;
        (self.odd, self.drape) = (None, None);
        self
    }

    /// The same body with everything about it thicker or thinner, and none of it longer.
    pub fn girth(mut self, torso: f32, arm: f32, leg: f32) -> Shape {
        let k = |c: &mut Curve, q: f32| c.y.iter_mut().chain(c.m.iter_mut()).for_each(|v| *v *= q);
        self.torso.iter_mut().for_each(|c| k(c, torso));
        self.arm.iter_mut().for_each(|c| k(c, arm));
        self.leg.iter_mut().take(3).for_each(|c| k(c, leg));
        self
    }
    /// Take a mould instead of an ordinary body's outline: cross-sections drawn by hand, row by row, in texels of a body
    /// fifty-three high. Torso: row, half width, front, back. Arm: row, half width, half depth. Leg: row, half width, front,
    /// back, and how far out it stands. The heights of the joints stay what they are.
    pub fn moulded(mut self, torso: &[[f32; 4]], arm: &[[f32; 3]], leg: &[[f32; 5]]) -> Shape {
        fn cut<const N: usize>(p: &[[f32; N]], i: usize, k: f32) -> Curve {
            Curve::new(&p.iter().map(|v| v[0]).collect::<Vec<_>>(), &p.iter().map(|v| v[i] * k).collect::<Vec<_>>())
        }
        let k = self.s;
        self.torso = [cut(torso, 1, k), cut(torso, 2, k), cut(torso, 3, k)];
        self.arm = [cut(arm, 1, k), cut(arm, 2, k)];
        self.leg = [cut(leg, 1, k), cut(leg, 2, k), cut(leg, 3, k), cut(leg, 4, k)];
        self.hip_x = self.leg[3].at(0.0);
        self
    }
    /// The same with an outline that has been drawn by somebody else (`real::frame`): told the row, half as wide as the torso is there, how far it goes forward and how far back; the same of a
    /// leg, and how far out its middle is; and half as wide and as deep as an arm is. Texels. The heights of the joints stay what they are.
    pub fn traced(mut self, torso: &dyn Fn(f32) -> [f32; 3], leg: &dyn Fn(f32) -> [f32; 4], arm: &dyn Fn(f32) -> [f32; 2]) -> Shape {
        fn lines<const N: usize>(n: usize, f: &dyn Fn(f32) -> [f32; N]) -> [Curve; N] {
            let r: Vec<f32> = (0..=n).map(|i| i as f32).collect();
            let v: Vec<[f32; N]> = r.iter().map(|r| f(*r)).collect();
            std::array::from_fn(|k| Curve::new(&r, &v.iter().map(|q| q[k]).collect::<Vec<_>>()))
        }
        (self.torso, self.leg, self.arm) = (lines(20, torso), lines(26, leg), lines(20, arm));
        self
    }
    /// Is it smooth, and nowhere square?
    pub fn smooth(&self) -> bool {
        self.born.as_ref().is_some_and(|b| b.real.is_some())
    }
    /// Draw a part of the torso in or let it out: `f` is told the row, and gives what to multiply width, front and back by.
    pub fn recut(mut self, f: impl Fn(f32) -> [f32; 3]) -> Shape {
        const R: [f32; 21] = { let mut r = [0.0; 21]; let mut i = 0; while i < 21 { r[i] = i as f32; i += 1; } r };
        for (n, c) in self.torso.iter_mut().enumerate() {
            let y: Vec<f32> = R.iter().map(|r| (c.at(*r) * f(*r)[n]).max(0.5)).collect();
            *c = Curve::new(&R, &y);
        }
        self
    }
    /// A leg cut differently: `f` is told the row, and gives what to multiply width, front and back by.
    pub fn relegged(mut self, f: impl Fn(f32) -> [f32; 3]) -> Shape {
        const R: [f32; 27] = { let mut r = [0.0; 27]; let mut i = 0; while i < 27 { r[i] = i as f32; i += 1; } r };
        for (n, c) in self.leg.iter_mut().take(3).enumerate() {
            let y: Vec<f32> = R.iter().map(|r| (c.at(*r) * f(*r)[n]).max(0.4)).collect();
            *c = Curve::new(&R, &y);
        }
        self
    }
    /// And an arm: width, and depth.
    pub fn rearmed(mut self, f: impl Fn(f32) -> [f32; 2]) -> Shape {
        const R: [f32; 21] = { let mut r = [0.0; 21]; let mut i = 0; while i < 21 { r[i] = i as f32; i += 1; } r };
        for (n, c) in self.arm.iter_mut().enumerate() {
            let y: Vec<f32> = R.iter().map(|r| (c.at(*r) * f(*r)[n]).max(0.4)).collect();
            *c = Curve::new(&R, &y);
        }
        self
    }
    /// Its arms so much longer or shorter than they would be, measured from the shoulder.
    pub fn arms_long(mut self, k: f32) -> Shape {
        let j = self.shoulder_y();
        self.elbow = j + (self.elbow - j) * k;
        self.wrist = j + (self.wrist - j) * k;
        self
    }

    pub fn torso(&self, r: f32) -> Sec {
        let t = r / TORSO_ROWS;
        Sec {
            y: self.shoulder + (self.crotch - self.shoulder) * t,
            cx: 0.0,
            cz: 0.0,
            hw: self.torso[0].at(r),
            hf: self.torso[1].at(r),
            hb: self.torso[2].at(r),
            ch: if self.born.is_some() { 0.0 } else { 0.55 * self.s },
            bu: 0.0,
        }
    }

    /// `side`: -1 left, +1 right.
    pub fn leg(&self, side: f32, r: f32) -> Sec {
        let q = self.leg_at(side);
        let c = self.odd.as_ref().map_or(&self.leg, |o| &o.leg[hand(side)].1);
        let top = q.hip + 1.0 * q.s;
        let y = if r < 12.5 {
            top + (q.knee - top) * r / 12.5
        } else {
            q.knee + (q.sole + q.ankle * 0.55 - q.knee) * (r - 12.5) / (LEG_ROWS - 12.5)
        };
        Sec {
            y,
            cx: side * c[3].at(r),
            cz: 0.0,
            hw: c[0].at(r),
            hf: c[1].at(r),
            hb: c[2].at(r),
            ch: if self.born.is_some() { 0.0 } else { 0.50 * q.s },
            bu: 0.0,
        }
    }

    pub fn arm(&self, side: f32, r: f32) -> Sec {
        let q = self.arm_at(side);
        let c = self.odd.as_ref().map_or(&self.arm, |o| &o.arm[hand(side)].1);
        let y = if r < 9.5 {
            q.top + (q.elbow - q.top) * r / 9.5
        } else {
            q.elbow + (q.wrist - q.elbow) * (r - 9.5) / (ARM_ROWS - 9.5 - 0.0)
        };
        let d = c[1].at(r);
        Sec {
            y,
            cx: side * q.x,
            cz: 0.0,
            hw: c[0].at(r),
            hf: d,
            hb: d,
            ch: if self.born.is_some() { 0.0 } else { 0.28 * q.s },
            bu: 0.0,
        }
    }

    /// A foot, from the ankle (0) to the sole (4).
    pub fn foot(&self, side: f32, r: f32) -> Sec {
        let s = self.leg_at(side);
        let a = self.leg(side, 25.0);
        if let Some(b) = &self.born {
            let (q, k, e) = (b.stand.m.foot(), b.stand.k, (r / 2.4).clamp(0.0, 1.0));
            let to = |a: f32, b: f32| a + (b - a) * e;
            return Sec { y: s.sole + s.ankle * (1.0 - (r / 4.0).clamp(0.0, 1.0)), cx: a.cx, cz: 0.0, hw: to(a.hw, q.wide * 0.5 * k), hf: to(a.hf, -q.toe * k), hb: to(a.hb, q.heel * k), ch: 0.0, bu: 0.0 };
        }
        let t = (r / 4.0).clamp(0.0, 1.0);
        let reach = [0.0, 0.06, 0.55, 1.0, 1.0];
        let i = (r.floor() as usize).min(3);
        let e = reach[i] + (reach[i + 1] - reach[i]) * (r - i as f32).clamp(0.0, 1.0);
        Sec {
            y: s.sole + s.ankle * (1.0 - t),
            cx: a.cx,
            cz: 0.0,
            hw: a.hw + (s.foot_w * 0.5 - a.hw) * e,
            hf: a.hf + (s.foot_len * 0.64 - a.hf) * e,
            hb: a.hb + (s.foot_len * 0.31 - a.hb) * e,
            ch: 0.45 * s.s,
            bu: 0.0,
        }
    }

    /// Head cross-section, `r` from 0 (crown) to 13 (chin).
    pub fn head(&self, r: f32) -> Sec {
        if let Some(b) = &self.born {
            // a block, its lower end as broad as the jaw is
            let (m, k, y) = (&b.stand.m, b.stand.k, 8.0 * (1.0 - r / 13.0));
            let (w, low) = if y > 3.4 { (m.cheek_w + (m.head_w - m.cheek_w) * (y - 3.4) / 4.6, 0.0) } else { (m.chin_w + (m.cheek_w - m.chin_w) * y / 3.4, 1.0 - y / 3.4) };
            return Sec { y: self.chin + y * k, cx: 0.0, cz: 0.0, hw: w * 0.5 * k, hf: (4.0 + m.chin_z * low) * k, hb: (4.0 - 0.04 * low) * k, ch: 0.0, bu: 0.0 };
        }
        let k = self.head_h / 13.0;
        let (w, d) = (self.head_w * 0.5, self.head_d * 0.5);
        // a soft jaw narrows, a strong one stays square
        let soft = 1.0 - self.jaw;
        let taper = smooth(9.0, 13.0, r);
        Sec {
            y: self.chin + self.head_h * (1.0 - r / 13.0),
            cx: 0.0,
            cz: -0.35 * k,
            hw: w - taper * (0.15 + 0.75 * soft) * k,
            hf: d - taper * 0.25 * k,
            hb: d - smooth(9.5, 13.0, r) * 1.2 * k,
            ch: 0.32 * k,
            bu: 0.0,
        }
    }

    pub fn neck(&self, r: f32) -> Sec {
        if let Some(b) = &self.born {
            let (k, t) = (b.stand.k, (r / 4.0).clamp(0.0, 1.0));
            let (top, bot, w) = (self.chin + 0.3 * k, self.shoulder - 0.7 * k, self.neck_r * (1.0 + 0.06 * t));
            return Sec { y: top + (bot - top) * t, cx: 0.0, cz: 0.0, hw: w, hf: w * 0.86, hb: w * 0.86, ch: 0.0, bu: 0.0 };
        }
        let top = self.chin + 1.6 * self.s;
        let bot = self.shoulder - 1.0 * self.s;
        Sec {
            y: top + (bot - top) * r / 4.0,
            cx: 0.0,
            cz: 0.35 * self.s,
            hw: self.neck_r,
            hf: self.neck_r,
            hb: self.neck_r,
            ch: 0.4 * self.s,
            bu: 0.0,
        }
    }

    /// Total mass in kilograms, integrated from the profiles so that a heavy person
    /// really is harder to carry and bleeds out more slowly.
    pub fn mass(&self) -> f32 {
        // (what somebody weighs is a matter of who they are, and not of how they are drawn)
        if let Some(r) = self.born.as_ref().and_then(|b| b.real.as_ref()) { return r.mass; }
        let area = |s: &Sec| 4.0 * s.hw * (s.hf + s.hb) * 0.5 * 0.9;
        let sum = |f: &dyn Fn(f32) -> Sec, rows: f32| -> f32 {
            let n = 24;
            let mut v = 0.0;
            for i in 0..n {
                let a = f(rows * i as f32 / n as f32);
                let b = f(rows * (i + 1) as f32 / n as f32);
                v += (area(&a) + area(&b)) * 0.5 * (a.y - b.y).abs();
            }
            v
        };
        let v = sum(&|r| self.torso(r), TORSO_ROWS)
            + 2.0 * sum(&|r| self.leg(1.0, r), LEG_ROWS)
            + 2.0 * sum(&|r| self.arm(1.0, r), ARM_ROWS)
            // the stylised head is larger than life; count a realistic one
            + self.head_h.powi(3) * 0.22;
        // (women are drawn a little finer than they are)
        v / PX.powi(3) * 1010.0 * if self.adult && !self.male { 0.69 } else { 0.62 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::*;
    use crate::rng::Rng;

    #[test]
    fn plausible_bodies() {
        let mut r = Rng::new(11);
        for i in 0..300 {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), i % 2 == 0, &mut r));
            for age in [0.5, 4.0, 9.0, 15.0, 25.0, 80.0] {
                let c = Condition { age, fat: p.fat_set, muscle: p.muscle, pregnant: 0.0 };
                let s = Shape::new(&p, &c);
                assert!(s.shoulder < s.chin && s.waist < s.chest && s.knee < s.hip && s.ankle < s.knee);
                assert!((s.chin + s.head_h - s.h).abs() < 0.01);
                for k in 0..=20 {
                    let q = s.torso(k as f32);
                    assert!(q.hw > 0.5 && q.hf > 0.3 && q.hb > 0.3);
                }
                if age == 25.0 {
                    let m = s.mass();
                    assert!((30.0..165.0).contains(&m), "mass {m} height {}", p.height);
                }
            }
        }
    }

    /// Limbs of other makes keep their own size, and hang where they are fitted.
    #[test]
    fn a_body_out_of_several() {
        let mut r = Rng::new(13);
        let mut one = |tall: f32| {
            let p = Pheno { height: tall, ..Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut r)) };
            // (it is only ever those who were cast who are put together out of several)
            Shape::cast(&p, &Condition { age: 25.0, fat: 0.35, muscle: 0.4, pregnant: 0.0 })
        };
        let (small, large) = (one(150.0), one(215.0));
        // all of one make, it is the body it always was
        let same = Shape::joined(&small, &small, [&small, &small], [Some(&small), Some(&small)], 0.0);
        for side in [-1.0, 1.0] {
            for k in 0..=20 {
                assert!((same.arm(side, k as f32).y - small.arm(side, k as f32).y).abs() < 0.02 && (same.arm(side, k as f32).cx - small.arm(side, k as f32).cx).abs() < 0.02);
                assert!((same.leg(side, k as f32).cx - small.leg(side, k as f32).cx).abs() < 0.02 && (same.torso(k as f32).y - small.torso(k as f32).y).abs() < 0.02);
            }
        }
        assert!((same.h - small.h).abs() < 0.3);
        let odd = Shape::joined(&small, &small, [&small, &large], [Some(&small), Some(&large)], 0.0);
        let (l, g) = (odd.arm_at(-1.0), odd.arm_at(1.0));
        assert!((l.joint - g.joint).abs() < 1e-4 && l.wrist > g.wrist + 5.0, "the long arm hangs lower");
        assert!((odd.leg_at(1.0).sole).abs() < 1e-3 && odd.leg_at(-1.0).sole > 5.0, "the short leg does not reach the ground");
        assert!((odd.arm(1.0, 12.0).hw - large.arm(1.0, 12.0).hw).abs() < 1e-4 && odd.h > small.h);
        // and with nothing to stand on
        let low = Shape::joined(&small, &small, [&small, &small], [None, None], 4.0);
        assert!((low.hip - 4.0).abs() < 1e-3 && low.h < small.h * 0.7);
    }

    /// How grown women are built was looked at and chosen, line by line, against the pictures in `NPC_refs`: four heads high; narrow at the waist, full at the hips and the thigh, a seat that
    /// stands out behind, fine at the knee and at the wrist, on large feet. It is not to be changed back in passing, whatever else is changed here.
    #[test]
    fn grown_women_have_the_bodies_they_were_given() {
        let mut r = Rng::new(21);
        let p = Pheno { height: 165.0, limb: 0.0, hip: 0.0, waist: 0.0, bust: 0.0, seat: 0.0, shoulder: 0.0, frame: 0.0, form: BodyForm::Classic, ..Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut r)) };
        let one = |male: bool, age: f32| Shape::new(&Pheno { male, ..p.clone() }, &Condition { age, fat: 0.35, muscle: 0.4, pregnant: 0.0 });
        let s = one(false, 26.0);
        let k = s.s;
        let near = |a: f32, b: f32, what: &str| assert!((a / k - b).abs() < 0.14, "{what}: {} and not {b}", a / k);
        near(s.leg(1.0, 13.0).hw, 2.66, "a knee");
        near(s.leg(1.0, 3.0).hw, 3.19, "a thigh");
        near(s.arm(1.0, 20.0).hw, 1.89, "a wrist");
        near(s.torso(11.5).hw, 4.55, "the waist");
        near(s.torso(17.6).hw, 6.26, "the hips");
        near(s.torso(17.6).hb, 3.89, "the seat");
        near(s.chin - s.shoulder, 0.86, "the neck");
        near(s.foot_w, 5.20, "a foot");
        assert!((3.9..4.2).contains(&(s.h / s.head_h)), "{} heads high", s.h / s.head_h);
        assert!(s.torso(17.6).hw > 1.32 * s.torso(11.5).hw, "hips against waist: {}", s.torso(17.6).hw / s.torso(11.5).hw);
        // a man goes straight down from the ribs, and is broader above than below
        let him = one(true, 26.0);
        assert!(him.torso(17.6).hw < 1.04 * him.torso(11.5).hw && him.torso(3.0).hw > 1.08 * him.torso(17.6).hw, "{} {} {}", him.torso(3.0).hw, him.torso(11.5).hw, him.torso(17.6).hw);
        // and nobody under eighteen has anything of either: a girl of sixteen is as straight as a boy of nine
        for (age, male) in [(4.0, false), (9.0, true), (9.0, false), (13.0, false), (16.0, false), (17.9, false), (17.9, true)] {
            let q = one(male, age);
            let (w, h) = (q.torso(11.5), q.torso(17.6));
            assert!((h.hw / w.hw - 1.0).abs() < 0.06 && (q.torso(5.0).hf - w.hf).abs() < 0.25 * q.s, "{age}: {} against {}", h.hw, w.hw);
        }
    }

    #[test]
    fn minors_use_the_neutral_plan() {
        let mut r = Rng::new(12);
        for _ in 0..50 {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut r));
            let s = Shape::new(&p, &Condition { age: 17.9, fat: 0.35, muscle: 0.4, pregnant: 1.0 });
            let (w, h) = (s.torso(11.0).hw, s.torso(17.0).hw);
            assert!((h / w - 1.0).abs() < 0.06, "no waist-hip contrast");
            assert!((s.torso(5.0).hf - s.torso(11.0).hf).abs() < 0.2);
        }
    }
}
