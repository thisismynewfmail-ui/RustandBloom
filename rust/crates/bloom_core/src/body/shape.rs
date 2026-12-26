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
    torso: [Curve; 3],
    leg: [Curve; 4],
    arm: [Curve; 2],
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

impl Shape {
    pub fn new(p: &Pheno, c: &Condition) -> Shape {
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
        let shoulder = chin - 0.70 * (h / 53.0);
        // Measured off the reference: belt 6.5/24 of the way from shoulder to floor,
        // hips fullest at 10/24, knees at 16/24.
        let leg_share = if p.male && adult { 0.478 } else { 0.466 } + 0.012 * p.limb.clamp(-2.0, 2.0) - 0.050 * youth;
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
            hw = [3.9, 4.6, 4.75, 4.75, 4.65, 4.4, 4.2, 5.25, 6.55, 6.7, 6.68];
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
            lw = [3.18, 3.28, 3.26, 2.92, 2.52, 2.50, 2.58, 2.36, 2.22, 2.22];
            lf = [3.1, 3.3, 3.3, 3.0, 2.75, 2.6, 2.48, 2.35, 2.3, 2.3];
            lb = [4.25, 4.2, 3.7, 3.0, 2.55, 2.7, 2.95, 2.55, 2.3, 2.3];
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
        let gap = if adult && !p.male { [0.0, 0.0, 0.06, 0.12, 0.18, 0.2, 0.2, 0.26, 0.32, 0.32] } else { [0.0, 0.0, 0.15, 0.3, 0.4, 0.45, 0.45, 0.5, 0.55, 0.55] };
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
            BodyForm::Slim => 0.92,
            BodyForm::Classic => 1.08,
            BodyForm::Broad => 1.22,
        } * if p.male && adult { 1.12 } else { 1.0 };
        let ar = [0.0, 1.0, 3.0, 6.0, 9.5, 11.0, 14.0, 17.5, 20.0];
        let mut aw = [1.35, 1.48, 1.50, 1.46, 1.42, 1.42, 1.40, 1.36, 1.34];
        let mut ad = [1.6, 1.80, 1.84, 1.80, 1.74, 1.74, 1.70, 1.64, 1.62];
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
            hip_x: x0,
            elbow,
            wrist,
            hand_len,
            foot_len: h * 0.136,
            foot_w: 4.35 * k * if p.male { 1.1 } else { 1.0 },
            neck_r: (if p.male && adult { 2.75 } else { 2.25 } + 0.5 * dm + fat(0.6)) * k,
            jaw: (0.5 + 0.18 * p.jaw + if p.male && adult { 0.28 } else { 0.0 }).clamp(0.0, 1.0),
            stoop: 0.30 * smooth(62.0, 92.0, c.age),
            drape: None,
            torso,
            leg,
            arm,
        }
    }

    pub fn shoulder_y(&self) -> f32 {
        self.shoulder - 1.3 * self.s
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
            ch: 0.55 * self.s,
            bu: 0.0,
        }
    }

    /// `side`: -1 left, +1 right.
    pub fn leg(&self, side: f32, r: f32) -> Sec {
        let top = self.hip + 1.0 * self.s;
        let y = if r < 12.5 {
            top + (self.knee - top) * r / 12.5
        } else {
            self.knee + (self.ankle * 0.55 - self.knee) * (r - 12.5) / (LEG_ROWS - 12.5)
        };
        Sec {
            y,
            cx: side * self.leg[3].at(r),
            cz: 0.0,
            hw: self.leg[0].at(r),
            hf: self.leg[1].at(r),
            hb: self.leg[2].at(r),
            ch: 0.50 * self.s,
            bu: 0.0,
        }
    }

    pub fn arm(&self, side: f32, r: f32) -> Sec {
        let top = self.shoulder - 0.15 * self.s;
        let y = if r < 9.5 {
            top + (self.elbow - top) * r / 9.5
        } else {
            self.elbow + (self.wrist - self.elbow) * (r - 9.5) / (ARM_ROWS - 9.5 - 0.0)
        };
        let d = self.arm[1].at(r);
        Sec {
            y,
            cx: side * self.shoulder_x,
            cz: 0.0,
            hw: self.arm[0].at(r),
            hf: d,
            hb: d,
            ch: 0.28 * self.s,
            bu: 0.0,
        }
    }

    /// Head cross-section, `r` from 0 (crown) to 13 (chin).
    pub fn head(&self, r: f32) -> Sec {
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
        v / PX.powi(3) * 1010.0 * 0.62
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
