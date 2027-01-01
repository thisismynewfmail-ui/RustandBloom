//! What cuckoos look like when they have nobody's face on.
//!
//! There are nine sorts of them, and which one somebody is was settled before they were hatched: what one does here is what one is ([`Caste`]). All of them have two arms and two legs, and that is
//! no accident; whoever was going to walk about among people had to be made like people from the start. The rest has been grown round what they do.
//!
//! A body is modelled standing up, in the room it stands in, a part to each joint of an ordinary skeleton ([`Joints`]); what goes over a joint in one piece belongs to two of them at once
//! ([`Rig`] calls such a part `UArmR+FArmR`, or `Chest~Neck` for something that bends all along). `bloom_core/src/body/cuckoo.rs` hangs it on a skeleton that walks.
//!
//! The front of the head is left free for a face that moves ([`Patch`], painted by `mien.rs`).

use super::flesh::roll;
use super::stuff as N;
use crate::kit::{Bench, F, P3};
use crate::paint::Stuff;
use crate::rig::Rig;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What somebody of them is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Caste {
    /// goes ahead, a long way, and comes back knowing something
    Skimmer,
    /// has a man's face on, and lives where he might have lived
    Caller,
    /// fetches, leads and carries
    Drover,
    /// flies what they came in
    Ferrier,
    /// takes everything off people that they have with them, and writes down whose it was
    Teller,
    /// keeps the machines, and is wired into half of them
    Wright,
    /// sees to it that nobody here dies
    Tender,
    /// stands where somebody might come in, or get out
    Warder,
    /// decides
    Proctor,
}
impl Caste {
    pub const ALL: [Caste; 9] = [Caste::Skimmer, Caste::Caller, Caste::Drover, Caste::Ferrier, Caste::Teller, Caste::Wright, Caste::Tender, Caste::Warder, Caste::Proctor];
    pub fn name(self) -> &'static str {
        match self { Caste::Skimmer => "skimmer", Caste::Caller => "caller", Caste::Drover => "drover", Caste::Ferrier => "ferrier", Caste::Teller => "teller", Caste::Wright => "wright", Caste::Tender => "tender", Caste::Warder => "warder", Caste::Proctor => "proctor" }
    }
    pub fn build(self) -> Build {
        const ANY: Build = Build { tall: 1.80, hip: 0.480, waist: 0.590, chest: 0.680, shoulder: 0.765, chin: 0.795, knee: 0.262, ankle: 0.085, span: 0.23, hips: 0.095, upper: 0.32, fore: 0.31, hand: 0.17, foot: 0.25, foot_w: 0.12, head: [0.34, 0.36], stout: 1.0 };
        match self {
            Caste::Skimmer => Build { tall: 1.62, hip: 0.525, waist: 0.620, chest: 0.700, shoulder: 0.775, chin: 0.800, knee: 0.285, span: 0.170, hips: 0.080, upper: 0.33, fore: 0.35, hand: 0.19, foot: 0.24, foot_w: 0.09, head: [0.25, 0.36], stout: 0.72, ..ANY },
            Caste::Caller => Build { tall: 1.78, span: 0.205, hips: 0.090, stout: 0.84, head: [0.33, 0.35], ..ANY },
            Caste::Drover => Build { tall: 2.04, hip: 0.470, shoulder: 0.785, chin: 0.800, span: 0.315, hips: 0.110, upper: 0.40, fore: 0.42, hand: 0.21, foot: 0.30, foot_w: 0.15, head: [0.35, 0.42], stout: 1.25, ..ANY },
            Caste::Ferrier => Build { tall: 1.60, hip: 0.465, shoulder: 0.760, chin: 0.780, span: 0.190, hips: 0.088, upper: 0.28, fore: 0.28, hand: 0.16, foot: 0.23, foot_w: 0.11, head: [0.37, 0.38], stout: 0.88, ..ANY },
            Caste::Teller => Build { tall: 1.70, hip: 0.500, shoulder: 0.765, chin: 0.785, span: 0.180, hips: 0.085, upper: 0.32, fore: 0.35, hand: 0.24, foot: 0.24, foot_w: 0.10, head: [0.34, 0.38], stout: 0.78, ..ANY },
            Caste::Wright => Build { tall: 1.86, hip: 0.470, shoulder: 0.770, chin: 0.795, span: 0.265, hips: 0.100, upper: 0.33, fore: 0.27, hand: 0.10, foot: 0.27, foot_w: 0.13, head: [0.36, 0.38], stout: 1.10, ..ANY },
            Caste::Tender => Build { tall: 1.94, hip: 0.490, shoulder: 0.775, chin: 0.800, span: 0.230, hips: 0.095, upper: 0.34, fore: 0.35, hand: 0.20, foot: 0.26, foot_w: 0.12, head: [0.33, 0.38], stout: 0.95, ..ANY },
            Caste::Warder => Build { tall: 2.58, hip: 0.455, waist: 0.565, chest: 0.665, shoulder: 0.795, chin: 0.800, knee: 0.250, ankle: 0.13, span: 0.440, hips: 0.165, upper: 0.52, fore: 0.52, hand: 0.28, foot: 0.42, foot_w: 0.24, head: [0.48, 0.52], stout: 1.95 },
            Caste::Proctor => Build { tall: 2.30, hip: 0.520, waist: 0.620, chest: 0.705, shoulder: 0.785, chin: 0.815, knee: 0.285, span: 0.235, hips: 0.092, upper: 0.42, fore: 0.44, hand: 0.25, foot: 0.28, foot_w: 0.11, head: [0.31, 0.44], stout: 0.92, ..ANY },
        }
    }
}

/// How somebody of them is built. Heights are shares of the whole, everything else metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub tall: f32,
    pub hip: f32, pub waist: f32, pub chest: f32, pub shoulder: f32, pub chin: f32,
    pub knee: f32,
    pub ankle: f32,
    /// from the middle to a shoulder joint, and to a hip
    pub span: f32, pub hips: f32,
    pub upper: f32, pub fore: f32, pub hand: f32,
    pub foot: f32, pub foot_w: f32,
    /// how wide the skull is, and how deep
    pub head: [f32; 2],
    /// 1 as thick as anybody
    pub stout: f32,
}

/// Where the joints of somebody are who stands there with their arms hanging: metres, up from between the soles, their front at -z. The first of two is their left (-x).
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub pelvis: Vec3, pub spine: Vec3, pub chest: Vec3, pub neck: Vec3, pub head: Vec3,
    pub shoulder: f32, pub chin: f32, pub crown: f32,
    pub clav: [Vec3; 2], pub uarm: [Vec3; 2], pub farm: [Vec3; 2], pub hand: [Vec3; 2], pub fing: [Vec3; 2], pub thumb: [Vec3; 2],
    pub thigh: [Vec3; 2], pub shin: [Vec3; 2], pub foot: [Vec3; 2], pub toe: [Vec3; 2],
}
impl Build {
    /// Where that puts them, near enough to look at a body by itself. (Whoever walks about has the ones of their own skeleton.)
    pub fn joints(&self) -> Joints {
        let t = self.tall;
        let two = |x: f32, y: f32, z: f32| [Vec3::new(-x, y, z), Vec3::new(x, y, z)];
        let sh = self.shoulder * t - 0.05 * self.stout.sqrt();
        Joints {
            pelvis: Vec3::new(0.0, self.hip * t + 0.035, 0.006), spine: Vec3::new(0.0, self.waist * t - 0.02, 0.006), chest: Vec3::new(0.0, self.chest * t - 0.04, 0.01), neck: Vec3::new(0.0, self.shoulder * t, 0.012),
            head: Vec3::new(0.0, self.chin * t + 0.015, 0.012), shoulder: self.shoulder * t, chin: self.chin * t, crown: t,
            clav: two(0.036, self.shoulder * t - 0.025, 0.006), uarm: two(self.span, sh, 0.0), farm: two(self.span, sh - self.upper, 0.0), hand: two(self.span, sh - self.upper - self.fore, 0.0),
            fing: two(self.span, sh - self.upper - self.fore - self.hand * 0.5, 0.0), thumb: two(self.span - 0.01, sh - self.upper - self.fore - self.hand * 0.16, -0.04),
            thigh: two(self.hips, self.hip * t, 0.0), shin: two(self.hips, self.knee * t, 0.0), foot: two(self.hips, self.ankle, 0.0), toe: two(self.hips, self.ankle * 0.3, -self.foot * 0.42),
        }
    }
}

/// Where the face is that moves: its middle, how wide and high it is, how far its edges lie behind its middle, and how far it looks down (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub at: Vec3,
    pub wide: f32,
    pub high: f32,
    pub bulge: f32,
    pub tilt: f32,
}
impl Patch {
    /// Where a point of it is, from its left above (0, 0) to its right below (1, 1) as whoever stands before it sees it, and which way it looks there. In the standing body's own room.
    pub fn spot(&self, u: f32, v: f32) -> (Vec3, Vec3) {
        // (whoever stands before it has the other's right hand to the left: their +x)
        let (x, y) = (0.5 - u, 0.5 - v);
        let r = (x * 2.0).powi(2) * 0.75 + (y * 2.0).powi(2) * 0.35;
        let p = Vec3::new(x * self.wide, y * self.high, self.bulge * r);
        let n = Vec3::new(x * self.bulge * 3.0 / self.wide.max(0.01), y * self.bulge * 1.4 / self.high.max(0.01), -1.0).normalize();
        let q = glam::Quat::from_rotation_x(self.tilt.to_radians());
        (self.at + q * p, q * n)
    }
}

/// One of them, as it is modelled.
pub struct Body {
    pub rig: Rig,
    pub face: Option<Patch>,
}

struct Look { hide: Stuff, plate: Stuff, soft: Stuff, bone: Stuff, hose: Stuff, light: Stuff }

struct Work<'a> {
    b: &'a mut Bench,
    j: Joints,
    d: Build,
    seed: u64,
    l: Look,
}
impl Work<'_> {
    fn h(&self, k: i64) -> f32 {
        roll(self.seed ^ 0xC0C0, k, 7)
    }
    /// What is made in here belongs to that joint, and is measured in the room they stand in.
    fn on(&mut self, name: &str, at: Vec3, f: impl FnOnce(&mut Bench)) {
        let id = self.b.bone(name, at.into());
        self.b.on(id, |b| b.moved((-at).into(), f));
    }
    /// The same for a limb, once on either side: `s` is -1 on the left.
    fn sides(&mut self, name: &str, at: impl Fn(&Joints, usize) -> Vec3, mut f: impl FnMut(&mut Bench, f32, &Joints, usize)) {
        let j = self.j;
        for (i, s, c) in [(0, -1.0, "L"), (1, 1.0, "R")] {
            let n: Vec<String> = name.split(['+', '~']).map(|q| format!("{q}{c}")).collect();
            let n = if name.contains('+') { n.join("+") } else if name.contains('~') { n.join("~") } else { n[0].clone() };
            let id = self.b.bone(&n, at(&j, i).into());
            self.b.on(id, |b| b.moved((-at(&j, i)).into(), |b| f(b, s, &j, i)));
        }
    }
}

/// A row of points along a limb with something hung beside it: `t` of the way from one to the other, `x` out to the side, `z` ahead (less than nought) or behind.
fn by(a: Vec3, b: Vec3, t: f32, x: f32, z: f32) -> P3 {
    (a.lerp(b, t) + Vec3::new(x, 0.0, z)).into()
}
fn path(p: &[(P3, f32)]) -> Vec<(Vec3, f32)> {
    p.iter().map(|q| (Vec3::from(q.0), q.1)).collect()
}

// ------------------------------------------------------------------ what all of them have

/// Legs: something that pulls, over something that holds, with a plate over what gets knocked.
fn legs(w: &mut Work, thick: f32, plated: bool) {
    let (d, k) = (w.d, thick);
    let (hide, plate, soft, bone) = (w.l.hide, w.l.plate, w.l.soft, w.l.bone);
    w.sides("Thigh+Shin", |j, i| j.thigh[i], |b, s, j, i| {
        let (a, m, e) = (j.thigh[i], j.shin[i], j.foot[i]);
        // the thigh bulges behind and to the side; the shin is a bone with a calf on it
        let q = path(&[
            (by(a, m, -0.10, s * 0.004, 0.004), 0.066 * k), (by(a, m, 0.14, s * 0.010, 0.006), 0.080 * k), (by(a, m, 0.42, s * 0.008, 0.008), 0.070 * k), (by(a, m, 0.76, 0.0, 0.004), 0.050 * k), (by(a, m, 1.0, 0.0, 0.0), 0.047 * k),
            (by(m, e, 0.18, s * 0.002, 0.014), 0.052 * k), (by(m, e, 0.42, 0.0, 0.016), 0.047 * k), (by(m, e, 0.78, 0.0, 0.006), 0.031 * k), (by(m, e, 1.0, 0.0, 0.0), 0.033 * k),
        ]);
        b.gut(&q, 8, hide);
        // two tendons down the back of it that stand clear of the knee
        for x in [-0.022, 0.022] {
            b.feeler(&[by(a, m, 0.30, x * k, 0.074 * k), by(a, m, 0.86, x * k, 0.066 * k), by(m, e, 0.20, x * k, 0.070 * k), by(m, e, 0.72, x * 0.4 * k, 0.044 * k)], 0.013 * k, 0.009 * k, 5, soft);
        }
    });
    w.sides("Shin", |j, i| j.shin[i], |b, _, j, i| {
        let (m, e) = (j.shin[i], j.foot[i]);
        // the knee: a cap with a spur over it; and a ridge down the shin
        b.loft(&[(by(m, e, -0.16, 0.0, -0.026 * k), [0.052 * k, 0.030 * k], 2.4), (by(m, e, -0.02, 0.0, -0.040 * k), [0.092 * k, 0.062 * k], 2.4), (by(m, e, 0.14, 0.0, -0.034 * k), [0.050 * k, 0.034 * k], 2.4)], [0.0, -1.0, 0.0], 8, plate);
        b.gut(&path(&[(by(m, e, 0.10, 0.0, -0.044 * k), 0.022 * k), (by(m, e, 0.40, 0.0, -0.046 * k), 0.018 * k), (by(m, e, 0.92, 0.0, -0.026 * k), 0.010 * k)]), 5, if plated { plate } else { bone });
    });
    if plated {
        w.sides("Thigh", |j, i| j.thigh[i], |b, s, j, i| {
            let (a, m) = (j.thigh[i], j.shin[i]);
            b.loft(&[(by(a, m, 0.04, s * 0.030 * k, -0.030 * k), [0.080 * k, 0.070 * k], 2.6), (by(a, m, 0.30, s * 0.034 * k, -0.034 * k), [0.108 * k, 0.092 * k], 2.6), (by(a, m, 0.62, s * 0.020 * k, -0.030 * k), [0.060 * k, 0.058 * k], 2.4)], [0.0, -1.0, 0.0], 8, plate);
        });
    }
    w.sides("Foot", |j, i| j.foot[i], |b, _, j, i| {
        let e = j.foot[i];
        let (l, f) = (d.foot, d.foot_w);
        b.loft(&[([e.x, e.y * 0.55, l * 0.30], [f * 0.52, e.y * 0.80], 2.6), ([e.x, e.y * 0.62, 0.0], [f * 0.72, e.y * 1.20], 2.6), ([e.x, e.y * 0.40, -l * 0.26], [f * 0.90, e.y * 0.78], 2.8), ([e.x, e.y * 0.30, -l * 0.42], [f * 0.86, e.y * 0.56], 2.8)], [0.0, 0.0, -1.0], 8, hide);
        b.gut(&path(&[([e.x, e.y * 0.9, l * 0.24], 0.020 * k), ([e.x, e.y * 0.45, l * 0.37], 0.014 * k), ([e.x, 0.012, l * 0.44], 0.006 * k)]), 5, bone);
    });
    w.sides("Toe", |j, i| j.toe[i], |b, _, j, i| {
        let t = j.toe[i];
        for (x, long) in [(-0.34, 0.20), (0.0, 0.26), (0.34, 0.20)] {
            let r = d.foot_w * 0.155;
            b.gut(&path(&[([t.x + x * d.foot_w * 0.80, r * 1.5, t.z + 0.02], r * 1.15), ([t.x + x * d.foot_w, r * 1.35, t.z - d.foot * long * 0.45], r), ([t.x + x * d.foot_w * 1.12, r * 0.6, t.z - d.foot * long * 0.85], r * 0.62), ([t.x + x * d.foot_w * 1.15, r * 0.12, t.z - d.foot * long * 1.05], r * 0.12)]), 6, bone);
        }
    });
}

/// The trunk: a cage of ribs over something dark, a windpipe for a belly, a row of spurs all down the back.
fn trunk(w: &mut Work, thick: f32, ribs: usize, open: bool) {
    let (j, d, k) = (w.j, w.d, thick);
    let (hide, plate, soft, bone, hose) = (w.l.hide, w.l.plate, w.l.soft, w.l.bone, w.l.hose);
    let hw = d.hips + 0.055 * k;
    w.on("Pelvis", j.pelvis, |b| {
        let y = j.pelvis.y;
        b.loft(&[([0.0, y - 0.115, 0.004], [hw * 1.10, 0.115 * k], 2.6), ([0.0, y - 0.045, 0.006], [hw * 2.0, 0.175 * k], 2.8), ([0.0, y + 0.035, 0.008], [hw * 1.90, 0.165 * k], 2.8), ([0.0, y + 0.095, 0.010], [hw * 1.25, 0.125 * k], 2.4)], [0.0, 1.0, 0.0], 10, hide);
        // the two wings of it, and a plate before
        b.both(|b| {
            b.gut(&path(&[([hw * 0.35, y + 0.075, -0.075 * k], 0.020 * k), ([hw * 0.86, y + 0.070, -0.062 * k], 0.026 * k), ([hw * 1.10, y + 0.020, 0.0], 0.024 * k), ([hw * 0.80, y - 0.010, 0.070 * k], 0.016 * k)]), 6, bone);
        });
        b.loft(&[([0.0, y + 0.065, -0.074 * k], [hw * 0.78, 0.036 * k], 3.0), ([0.0, y - 0.020, -0.086 * k], [hw * 0.70, 0.052 * k], 3.0), ([0.0, y - 0.120, -0.058 * k], [hw * 0.24, 0.040 * k], 2.6)], [0.0, -1.0, 0.0], 8, plate);
    });
    w.on("Pelvis+Spine", j.pelvis, |b| {
        // (rings, one over the other, from the hips to the ribs)
        b.ringed(&[[0.0, j.pelvis.y + 0.04, 0.0], [0.0, j.spine.y, -0.006 * k], [0.0, j.chest.y + 0.02, 0.0]], 0.072 * k, 0.082 * k, 0.026, 10, hose);
        for s in [-1.0, 1.0] {
            b.feeler(&[[s * hw * 0.72, j.pelvis.y + 0.04, 0.03 * k], [s * 0.076 * k, j.spine.y, 0.046 * k], [s * 0.100 * k, j.chest.y + 0.02, 0.040 * k]], 0.020 * k, 0.017 * k, 6, soft);
            b.feeler(&[[s * hw * 0.50, j.pelvis.y + 0.05, -0.055 * k], [s * 0.058 * k, j.spine.y, -0.056 * k], [s * 0.076 * k, j.chest.y + 0.03, -0.060 * k]], 0.015 * k, 0.013 * k, 6, soft);
        }
    });
    let sw = d.span - 0.030 * k;
    w.on("Chest", j.chest, |b| {
        let (y0, y1) = (j.chest.y - 0.02, j.shoulder);
        let up = |t: f32| y0 + (y1 - y0) * t;
        b.loft(&[([0.0, up(-0.10), 0.008], [0.150 * k, 0.110 * k], 2.4), ([0.0, up(0.22), 0.010], [sw * 1.36, 0.165 * k], 2.5), ([0.0, up(0.62), 0.014], [sw * 1.66, 0.185 * k], 2.6), ([0.0, up(0.92), 0.016], [sw * 1.50, 0.150 * k], 2.6), ([0.0, up(1.06), 0.014], [sw * 0.72, 0.100 * k], 2.4)], [0.0, 1.0, 0.0], 12, if open { soft } else { hide });
        b.ribs([0.0, up(0.02), 0.082 * k], [0.0, up(0.88), 0.094 * k], [0.0, 0.0, 1.0], ribs, sw * 1.80, 0.205 * k, 0.0125 * k, bone);
        // the breastbone, and two wings of plate over it
        b.gut(&path(&[([0.0, up(0.96), -0.088 * k], 0.020 * k), ([0.0, up(0.62), -0.108 * k], 0.018 * k), ([0.0, up(0.22), -0.096 * k], 0.013 * k), ([0.0, up(0.02), -0.080 * k], 0.005)]), 6, bone);
        if !open {
            b.both(|b| {
                b.loft(&[([sw * 0.36, up(0.98), -0.070 * k], [sw * 0.52, 0.030 * k], 2.6), ([sw * 0.42, up(0.76), -0.098 * k], [sw * 0.72, 0.040 * k], 2.6), ([sw * 0.34, up(0.50), -0.100 * k], [sw * 0.46, 0.026 * k], 2.4)], [0.0, -1.0, 0.0], 8, plate);
            });
        }
        // the yoke that the arms hang from
        b.both(|b| {
            b.gut(&path(&[([0.02, up(1.0), 0.030 * k], 0.026 * k), ([sw * 0.52, up(1.05), 0.018 * k], 0.032 * k), ([d.span * 0.98, up(0.92), 0.004], 0.040 * k)]), 7, hide);
        });
    });
    // ---- the back
    for (n, from, to, wide) in [("Pelvis", j.pelvis.y - 0.02, j.spine.y - 0.01, 0.050), ("Spine", j.spine.y, j.chest.y - 0.01, 0.052), ("Chest", j.chest.y, j.shoulder - 0.01, 0.060)] {
        let at = match n { "Pelvis" => j.pelvis, "Spine" => j.spine, _ => j.chest };
        let z = if n == "Chest" { 0.108 } else { 0.086 };
        w.on(n, at, |b| b.spine(&[[0.0, from, z * k], [0.0, to, z * k * if n == "Chest" { 0.98 } else { 1.05 }]], [0.0, 0.0, 1.0], wide * k, wide * k * 1.05, bone));
    }
}

/// Arms, with hands on them unless whoever it is has something else there.
fn arms(w: &mut Work, thick: f32, plated: bool, hands: bool) {
    let (d, k) = (w.d, thick);
    let (hide, plate, soft, bone) = (w.l.hide, w.l.plate, w.l.soft, w.l.bone);
    w.sides("UArm+FArm", |j, i| j.uarm[i], |b, s, j, i| {
        let (a, m, e) = (j.uarm[i], j.farm[i], j.hand[i]);
        let q = path(&[
            (by(a, m, -0.10, 0.0, 0.0), 0.044 * k), (by(a, m, 0.10, s * 0.006, 0.0), 0.053 * k), (by(a, m, 0.42, s * 0.004, 0.0), 0.045 * k), (by(a, m, 0.80, 0.0, 0.0), 0.033 * k), (by(a, m, 1.0, 0.0, 0.004), 0.036 * k),
            (by(m, e, 0.16, s * 0.004, 0.0), 0.040 * k), (by(m, e, 0.45, 0.0, 0.0), 0.034 * k), (by(m, e, 0.82, 0.0, 0.0), 0.025 * k), (by(m, e, 1.02, 0.0, 0.0), 0.027 * k),
        ]);
        b.gut(&q, 8, hide);
        b.feeler(&[by(a, m, 0.20, 0.0, -0.045 * k), by(a, m, 0.86, 0.0, -0.036 * k), by(m, e, 0.24, 0.0, -0.040 * k), by(m, e, 0.90, 0.0, -0.022 * k)], 0.012 * k, 0.008 * k, 5, soft);
    });
    w.sides("UArm", |j, i| j.uarm[i], |b, s, j, i| {
        let (a, m) = (j.uarm[i], j.farm[i]);
        // a cap over the shoulder, ribbed, that hangs a little way down
        b.loft(&[(by(a, m, -0.20, s * 0.006, 0.0), [0.060 * k, 0.070 * k], 2.4), (by(a, m, -0.08, s * 0.018, 0.0), [0.118 * k, 0.126 * k], 2.5), (by(a, m, 0.12, s * 0.024 * k, 0.0), [0.108 * k, 0.122 * k], 2.5), (by(a, m, 0.30, s * 0.026 * k, 0.0), [0.056 * k, 0.088 * k], 2.4)], [0.0, -1.0, 0.0], 9, plate);
        if plated {
            b.gut(&path(&[(by(a, m, -0.12, s * 0.060 * k, 0.0), 0.022 * k), (by(a, m, -0.22, s * 0.100 * k, 0.012), 0.014 * k), (by(a, m, -0.38, s * 0.120 * k, 0.020), 0.004)]), 6, bone);
        }
    });
    w.sides("FArm", |j, i| j.farm[i], |b, s, j, i| {
        let (m, e) = (j.farm[i], j.hand[i]);
        // the point of the elbow; and a blade of bone down the outside
        b.gut(&path(&[(by(m, e, 0.02, 0.0, 0.026 * k), 0.022 * k), (by(m, e, -0.06, 0.0, 0.058 * k), 0.013 * k), (by(m, e, -0.16, 0.0, 0.078 * k), 0.003)]), 5, bone);
        b.gut(&path(&[(by(m, e, 0.10, s * 0.036 * k, 0.0), 0.015 * k), (by(m, e, 0.45, s * 0.038 * k, 0.0), 0.014 * k), (by(m, e, 0.94, s * 0.022 * k, 0.0), 0.008 * k)]), 5, bone);
        if plated {
            b.loft(&[(by(m, e, 0.12, s * 0.012 * k, 0.0), [0.086 * k, 0.100 * k], 2.6), (by(m, e, 0.42, s * 0.012 * k, 0.0), [0.092 * k, 0.098 * k], 2.6), (by(m, e, 0.84, s * 0.008 * k, 0.0), [0.062 * k, 0.068 * k], 2.6)], [0.0, -1.0, 0.0], 8, plate);
        }
    });
    if !hands { return }
    let l = d.hand;
    w.sides("Hand", |j, i| j.hand[i], |b, _, j, i| {
        let e = j.hand[i];
        b.loft(&[([e.x, e.y + 0.012, 0.0], [0.034 * k, 0.046 * k], 2.6), ([e.x, e.y - l * 0.18, 0.0], [0.036 * k, 0.078 * k], 2.8), ([e.x, e.y - l * 0.46, 0.0], [0.030 * k, 0.074 * k], 2.8)], [0.0, -1.0, 0.0], 8, hide);
        b.tendons([e.x, e.y - 0.01, 0.0], [e.x, e.y - l * 0.44, -0.028 * k], [e.x, e.y - l * 0.44, 0.028 * k], 3, 0.006 * k, bone);
    });
    w.sides("Fing", |j, i| j.fing[i], |b, s, j, i| {
        let f = j.fing[i];
        for (n, z) in [-0.027f32, 0.0, 0.027].into_iter().enumerate() {
            let q = 1.0 - 0.12 * (n as f32 - 1.0).abs();
            b.gut(&path(&[([f.x, f.y + 0.012, z * k], 0.0125 * k), ([f.x + s * 0.004, f.y - l * 0.18 * q, z * 1.05 * k], 0.0115 * k), ([f.x, f.y - l * 0.30 * q, z * 1.1 * k], 0.0128 * k), ([f.x - s * 0.006, f.y - l * 0.52 * q, z * 1.1 * k], 0.0085 * k), ([f.x - s * 0.012, f.y - l * 0.68 * q, z * 1.1 * k], 0.0020)]), 5, bone);
        }
    });
    w.sides("Thumb", |j, i| j.thumb[i], |b, s, j, i| {
        let t = j.thumb[i];
        b.gut(&path(&[([t.x, t.y, t.z + 0.016 * k], 0.0130 * k), ([t.x - s * 0.004, t.y - l * 0.16, t.z - 0.016 * k], 0.0115 * k), ([t.x - s * 0.006, t.y - l * 0.34, t.z - 0.020 * k], 0.0070 * k), ([t.x - s * 0.008, t.y - l * 0.44, t.z - 0.014 * k], 0.0016)]), 5, bone);
    });
}

/// What the head sits on: something that swallows, and hoses that go from the skull into the back.
fn neck(w: &mut Work, thick: f32, hoses: usize) {
    let (j, d, k) = (w.j, w.d, thick);
    let (soft, hose, plate) = (w.l.soft, w.l.hose, w.l.plate);
    let hd = d.head[1];
    w.on("Neck~Head", j.neck, |b| {
        b.ringed(&[[0.0, j.shoulder - 0.05, 0.012], [0.0, (j.shoulder + j.chin) * 0.5, 0.004], [0.0, j.chin + 0.05, 0.012]], 0.056 * k, 0.050 * k, 0.018, 8, soft);
    });
    w.on("Chest~Head", j.chest, |b| {
        for i in 0..hoses {
            let t = if hoses > 1 { i as f32 / (hoses - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let (x, y) = (t * 0.085 * k, j.shoulder - 0.13);
            b.ringed(&[[x * 1.5, y - 0.04, 0.105 * k], [x * 1.9, y + 0.10, 0.165 * k + 0.02], [x * 1.4, (j.chin + j.crown) * 0.5 - 0.05, hd * 0.52 + 0.05], [x * 0.9, (j.chin + j.crown) * 0.5 + 0.02, hd * 0.36]], 0.018 * k, 0.015 * k, 0.012, 6, hose);
        }
    });
    w.on("Chest", j.chest, |b| {
        b.collar([0.0, j.shoulder - 0.012, 0.012], &[[0.074 * k, 0.0], [0.092 * k, 0.010], [0.088 * k, 0.034], [0.070 * k, 0.026]], 10, plate);
    });
}

/// Straps over the chest and round the hips, with rings at them, and something hanging from the belt. What they wear is what they work in.
fn harness(w: &mut Work, thick: f32, straps: usize, m: Stuff) {
    let (j, d, k) = (w.j, w.d, thick);
    let hw = d.hips + 0.062 * k;
    w.on("Pelvis", j.pelvis, |b| {
        let y = j.pelvis.y + 0.055;
        b.collar([0.0, y - 0.022, 0.006], &[[hw * 1.04, 0.0], [hw * 1.10, 0.004], [hw * 1.10, 0.040], [hw * 1.04, 0.044]], 12, m);
        b.lathe([0.0, y, -hw * 1.08], [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.034, 0.010], [0.024, 0.016]], 8, N::BRONZE);
        for i in 0..3 {
            let a = 0.9 + i as f32 * 0.55;
            b.beam([a.sin() * hw * 1.07, y - 0.01, -a.cos() * hw * 1.07], [a.sin() * hw * 1.20, y - 0.17 - 0.03 * i as f32, -a.cos() * hw * 1.16], 0.036, 0.012, m);
        }
    });
    w.on("Chest", j.chest, |b| {
        let (y0, y1) = (j.chest.y, j.shoulder);
        let (wide, deep) = (d.span * 0.86, 0.112 * k);
        for i in 0..straps {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let o = 0.012 * (i / 2) as f32;
            let p = [[s * wide * 0.62, y1 + 0.012, -deep * 0.10], [s * wide * 0.50, y1 - 0.04, -deep * 1.02 - o], [s * wide * 0.02, (y0 + y1) * 0.5 - 0.02, -deep * 1.16 - o], [-s * wide * 0.52, y0 + 0.02, -deep * 0.98 - o], [-s * wide * 0.80, y0, -deep * 0.10]];
            for q in p.windows(2) { b.beam(q[0], q[1], 0.040, 0.010, m); }
        }
        b.lathe([0.0, (y0 + y1) * 0.5 - 0.02, -deep * 1.20], [0.0, 0.0, -1.0], &[[0.036, 0.0], [0.040, 0.012], [0.026, 0.020]], 8, N::BRONZE);
    });
}

/// A skull that goes back a long way: from the face at `-front` to the tip behind, so wide and high at its widest.
fn skull(b: &mut Bench, j: &Joints, wide: f32, front: f32, back: f32, droop: f32, m: Stuff) {
    let (y0, y1) = (j.chin, j.crown);
    let (c, h) = ((y0 + y1) * 0.5, y1 - y0);
    b.loft(&[
        ([0.0, c - h * 0.02, -front], [wide * 0.62, h * 0.70], 2.9), ([0.0, c, -front * 0.72], [wide * 0.92, h * 0.90], 2.8), ([0.0, c + h * 0.02, 0.0], [wide, h], 2.6),
        ([0.0, c + h * 0.05, back * 0.40], [wide * 0.94, h * 0.90], 2.4), ([0.0, c + h * 0.05 - droop * 0.4, back * 0.76], [wide * 0.66, h * 0.62], 2.3), ([0.0, c + h * 0.02 - droop, back], [wide * 0.26, h * 0.24], 2.2),
    ], [0.0, 0.0, 1.0], 12, m);
}

/// A cowl: hoops of something, one behind the other, each from beside the jaw over the crown and down the other side; the first stands out before the face. `low` is how far down it comes at the
/// sides (0 the crown .. 1 the chin), `out` how far it stands off the skull.
fn cowl(b: &mut Bench, j: &Joints, wide: f32, from: f32, to: f32, n: usize, low: f32, out: f32, r: f32, m: Stuff) {
    let (y0, y1) = (j.chin, j.crown);
    let h = y1 - y0;
    for i in 0..n {
        let t = i as f32 / (n - 1).max(1) as f32;
        let z = from + (to - from) * t;
        // (highest a little behind the brow; and it closes towards the nape)
        let k = 1.0 - 0.55 * (t - 0.28).max(0.0).powi(2) * 1.9;
        let (w, top, foot) = ((wide * 0.5 + out) * k, y1 + out * 0.8 - (t - 0.25).powi(2) * h * 0.55, y1 - h * low * (1.0 - 0.25 * t));
        let line: Vec<(Vec3, f32)> = (0..=12).map(|q| {
            let a = (q as f32 / 12.0 * 2.0 - 1.0) * 1.72;
            let (x, y) = (a.sin(), a.cos());
            let y = if y >= 0.0 { foot + h * low * 0.45 + (top - foot - h * low * 0.45) * y.powf(0.75) } else { foot + h * low * 0.45 * (1.0 + y / 0.149 * 1.0).max(0.0) };
            (Vec3::new(x.signum() * x.abs().powf(0.8) * w, y, z - 0.035 * (1.0 - a.abs() / 1.72) * (1.0 - t) + 0.02 * a.abs()), r * (1.0 - 0.35 * (a.abs() / 1.72).powi(3)) * (1.0 - 0.25 * t))
        }).collect();
        b.gut(&line, 7, m);
    }
}

// ------------------------------------------------------------------ one after another

fn look(c: Caste) -> Look {
    let l = Look { hide: N::HUSK, plate: N::CHITIN, soft: N::TENDON, bone: N::BONE, hose: N::HOSE, light: N::GLARE };
    match c {
        Caste::Skimmer => Look { hide: N::HUSK.dyed(0x50583C, 0.7), soft: N::SINEW_DARK, hose: N::RINGED, light: N::SLIT, ..l },
        Caste::Caller => Look { hide: N::PALE, soft: N::FOLDS, plate: N::RINGED, hose: N::GULLET, ..l },
        Caste::Drover => Look { light: LAMP, ..l },
        Caste::Ferrier => Look { hide: N::RIBBED, light: N::HOLD, hose: N::RINGED, ..l },
        Caste::Teller => Look { hide: N::FOLDS.dyed(0x8A7A4C, 0.5), plate: N::BRONZE, light: LAMP, ..l },
        Caste::Wright => Look { hide: N::PALE, soft: N::FOLDS, plate: N::HIDE.lit(0.55), hose: N::GULLET, light: N::LAMP_COLD, ..l },
        Caste::Tender => Look { hide: N::PALE.dyed(0x8FA08A, 0.55), plate: N::RESIN, soft: N::TENDON, light: N::SLIT, ..l },
        Caste::Warder => Look { hide: N::HUSK, plate: N::SCALES, soft: N::RAWHIDE, ..l },
        Caste::Proctor => Look { hide: N::VIOLET, plate: N::CHITIN, soft: N::SINEW_DARK, hose: N::VIOLET_RINGS, light: N::RUNE, ..l },
    }
}
/// The yellow of a lamp that has been burning for a long time.
const LAMP: Stuff = crate::stuff::LAMP_AMBER;

/// Build one of them on those joints. The same number makes the same one.
pub fn body(c: Caste, seed: u32, j: &Joints) -> Body {
    let mut b = Bench::new(seed as u64 ^ (c as u64) << 8 ^ 0xC0C0_0000);
    let d = c.build();
    let mut w = Work { b: &mut b, j: *j, d, seed: seed as u64 ^ (c as u64) << 32, l: look(c) };
    let face = match c {
        Caste::Skimmer => skimmer(&mut w),
        Caste::Caller => caller(&mut w),
        Caste::Drover => drover(&mut w),
        Caste::Ferrier => ferrier(&mut w),
        Caste::Teller => teller(&mut w),
        Caste::Wright => wright(&mut w),
        Caste::Tender => tender(&mut w),
        Caste::Warder => warder(&mut w),
        Caste::Proctor => proctor(&mut w),
    };
    Body { rig: Rig::of(b), face: Some(face) }
}

/// Thin, quick, all eyes; and two feelers that never keep still.
fn skimmer(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 0.80);
    legs(w, k * 0.92, false);
    trunk(w, k * 0.92, 6, false);
    arms(w, k * 0.86, false, true);
    neck(w, k, 2);
    let (y0, y1, light) = (j.chin, j.crown, w.l.light);
    let c = (y0 + y1) * 0.5;
    let (l, r) = (w.h(1), w.h(2));
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.235, 0.155, 0.36 + 0.06 * l, 0.02, N::CHITIN);
        // ridges that run back over it
        for x in [-0.055f32, 0.0, 0.055] { b.gut(&path(&[([x, y1 - 0.045 - x.abs() * 0.4, -0.115], 0.007), ([x * 1.3, y1 - 0.004 - x.abs() * 0.3, 0.02], 0.012), ([x * 1.1, y1 - 0.02 - x.abs() * 0.2, 0.20], 0.012), ([x * 0.4, c + 0.05, 0.36], 0.005)]), 5, N::BONE); }
        b.both(|b| {
            // feelers, and a sail behind each
            b.feeler(&[[0.075, y1 - 0.05, -0.10], [0.13, y1 + 0.12, -0.06], [0.16, y1 + 0.24, 0.12], [0.14, y1 + 0.20 + 0.06 * r, 0.34]], 0.010, 0.002, 5, N::RINGED);
            b.feeler(&[[0.112, c + 0.02, 0.05], [0.17, c + 0.05, 0.14], [0.19, c + 0.02, 0.27]], 0.009, 0.003, 5, N::BONE);
            b.quad([Vec3::new(0.108, c + 0.10, 0.03), Vec3::new(0.108, c - 0.05, 0.05), Vec3::new(0.182, c - 0.02, 0.26), Vec3::new(0.150, c + 0.12, 0.20)], None, N::AMBER);
            // jaws that shut from the sides
            b.talon([0.060, y0 + 0.035, -0.125], [0.10, -0.55, -1.0], [-0.9, -0.1, 0.0], 0.10, 0.014, N::BONE);
            b.talon([0.036, y0 + 0.020, -0.120], [0.05, -0.70, -1.0], [-0.9, 0.1, 0.0], 0.075, 0.011, N::BONE);
        });
        for (x, y, r) in [(0.098f32, 0.045, 0.014), (0.104, 0.010, 0.011)] { b.both(|b| b.eye([x, c + y, -0.085], [1.0, 0.15, -0.55], r, N::CHITIN, light)); }
    });
    // what is left of wings, folded over the back
    w.on("Chest", j.chest, |b| b.both(|b| {
        let y = j.shoulder;
        b.feeler(&[[0.05, y - 0.04, 0.10], [0.13, y - 0.18, 0.17], [0.10, y - 0.50, 0.16]], 0.011, 0.003, 5, N::BONE);
        b.quad([Vec3::new(0.05, y - 0.05, 0.108), Vec3::new(0.02, y - 0.48, 0.125), Vec3::new(0.10, y - 0.50, 0.160), Vec3::new(0.13, y - 0.19, 0.170)], None, N::AMBER);
    }));
    harness(w, k * 0.95, 1, N::HIDE);
    Patch { at: Vec3::new(0.0, c - 0.005, -0.168), wide: 0.170, high: 0.225, bulge: 0.020, tilt: -4.0 }
}

/// Nothing to remember about it: that is what it is for. And at its belt, whoever it was last.
fn caller(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 0.92);
    legs(w, k, false);
    trunk(w, k, 7, false);
    arms(w, k, false, true);
    neck(w, k * 0.9, 3);
    let (y0, y1) = (j.chin, j.crown);
    let c = (y0 + y1) * 0.5;
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.300, 0.168, 0.205, 0.0, N::PALE);
        // where the edge of a face goes: a groove all round, with pins in it
        for i in 0..15 {
            let a = (i as f32 / 14.0 * 2.0 - 1.0) * 2.45;
            let (x, y) = (a.sin() * 0.136, c + 0.012 + a.cos() * 0.158);
            b.cone([x, y, -0.090], [x * 1.10, y + (y - c) * 0.06, -0.128], 0.0085, 0.004, 5, N::BRONZE);
        }
        b.gut(&(0..=16).map(|i| { let a = (i as f32 / 16.0 * 2.0 - 1.0) * 2.5; (Vec3::new(a.sin() * 0.140, c + 0.012 + a.cos() * 0.162, -0.078), 0.0085) }).collect::<Vec<_>>(), 5, N::RINGED);
        b.ringed(&[[0.0, y1 - 0.01, -0.02], [0.0, y1 - 0.02, 0.10], [0.0, c + 0.02, 0.20], [0.0, y0 + 0.02, 0.16]], 0.022, 0.018, 0.014, 6, N::RINGED);
    });
    harness(w, k, 2, N::HIDE.lit(0.6));
    // faces: what a man looks like when there is nobody behind it. They are of something like wax
    let hw = w.d.hips + 0.12;
    let n = 2 + (w.h(3) * 2.0) as usize;
    w.on("Pelvis", j.pelvis, |b| for i in 0..n {
        let a = [1.15f32, -1.25, 2.1, -2.2][i];
        b.turned([a.sin() * hw, j.pelvis.y + 0.02, -a.cos() * hw * 0.8], [0.0, -a.to_degrees(), 0.0], |b| b.moved([a.sin() * hw, j.pelvis.y - 0.10, -a.cos() * hw * 0.8], |b| {
            b.loft(&[([0.0, 0.085, 0.0], [0.080, 0.018], 2.4), ([0.0, 0.045, -0.012], [0.128, 0.034], 2.4), ([0.0, -0.030, -0.016], [0.120, 0.038], 2.4), ([0.0, -0.095, -0.006], [0.052, 0.020], 2.4)], [0.0, -1.0, 0.0], 8, N::PALE.dyed([0xC08A66, 0xA06A48, 0xD2A486, 0x7A5038][i], 0.7)).draw(F::Skin, |t, _| {
                // two holes and a third
                for (x, y, w, h) in [(0.36, 0.40, 0.05, 0.06), (0.59, 0.40, 0.05, 0.06), (0.44, 0.70, 0.12, 0.04)] { t.rect((t.w as f32 * x) as i32, (t.h as f32 * y) as i32, (t.w as f32 * w).ceil() as i32, (t.h as f32 * h).ceil() as i32, [14, 8, 9, 255]); }
            });
            b.beam([0.0, 0.08, 0.0], [0.0, 0.16, 0.02], 0.012, 0.006, N::HIDE);
        }));
    });
    Patch { at: Vec3::new(0.0, c + 0.012, -0.186), wide: 0.225, high: 0.265, bulge: 0.034, tilt: 0.0 }
}

/// Broad, long in the arm, with a hood of plate that it looks out from under; and on its left arm the reel that the tether runs off.
fn drover(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 1.16);
    legs(w, k, true);
    trunk(w, k * 1.12, 7, false);
    arms(w, k * 1.12, true, true);
    neck(w, k * 1.1, 4);
    let (y0, y1) = (j.chin, j.crown);
    let (c, l) = ((y0 + y1) * 0.5, w.h(1));
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.300, 0.170, 0.25, 0.03, N::HUSK);
        // the hood
        cowl(b, &j, 0.300, -0.215, 0.270, 6, 0.86, 0.030, 0.052, N::SCALES);
        b.loft(&[([0.0, y1 - 0.020, -0.255], [0.200, 0.040], 2.6), ([0.0, y1 + 0.004, -0.190], [0.260, 0.070], 2.5), ([0.0, y1 + 0.010, -0.080], [0.200, 0.080], 2.4)], [0.0, 0.0, 1.0], 9, N::CHITIN);
        for i in 0..4 { let z = -0.14 + i as f32 * 0.11; b.gut(&path(&[([0.0, y1 + 0.055 - i as f32 * 0.018, z], 0.022), ([0.0, y1 + 0.115 + 0.03 * l - i as f32 * 0.024, z + 0.05], 0.013), ([0.0, y1 + 0.135 + 0.04 * l - i as f32 * 0.030, z + 0.11], 0.002)]), 5, N::BONE); }
        b.both(|b| {
            b.gut(&path(&[([0.150, y0 + 0.10, -0.07], 0.024), ([0.135, y0 + 0.030, -0.135], 0.022), ([0.070, y0 - 0.006, -0.180], 0.016), ([0.020, y0 - 0.010, -0.190], 0.009)]), 6, N::BONE);
            b.ringed(&[[0.080, y0 + 0.045, -0.165], [0.120, y0 - 0.030, -0.175], [0.135, y0 - 0.075, -0.080]], 0.021, 0.021, 0.013, 7, N::GULLET);
        });
    });
    harness(w, k * 1.10, 4, N::HIDE);
    // ---- the reel
    w.sides("FArm", |j, i| j.farm[i], |b, s, j, i| {
        if i == 1 { return }
        let (m, e) = (j.farm[i], j.hand[i]);
        let c = m.lerp(e, 0.42) + Vec3::new(s * 0.085, 0.0, 0.0);
        b.tube([c.x - 0.035, c.y, 0.0], [c.x + 0.045, c.y, 0.0], 0.052, 10, N::CABLE);
        for x in [-0.042, 0.050] { b.tube([c.x + x - 0.008, c.y, 0.0], [c.x + x + 0.008, c.y, 0.0], 0.074, 10, N::BRONZE); }
        b.eye([c.x - 0.062, c.y, 0.0], [-1.0, 0.0, 0.0], 0.018, N::CHITIN, N::HOLD);
        b.feeler(&[[c.x, c.y - 0.05, -0.02], [e.x - 0.03, e.y + 0.04, -0.03], [e.x, e.y - 0.05, -0.04]], 0.010, 0.008, 5, N::CABLE);
    });
    Patch { at: Vec3::new(0.0, c - 0.020, -0.190), wide: 0.235, high: 0.225, bulge: 0.026, tilt: 3.0 }
}

/// Small, and most of its head is a window. There are holes down its back: that is where it is plugged in.
fn ferrier(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 0.90);
    legs(w, k, true);
    trunk(w, k, 6, false);
    arms(w, k, true, true);
    neck(w, k, 2);
    let (y0, y1, light) = (j.chin, j.crown, w.l.light);
    let c = (y0 + y1) * 0.5;
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.330, 0.150, 0.23, 0.0, N::CHITIN);
        // the rim of the window
        b.gut(&(0..=20).map(|i| { let a = i as f32 / 20.0 * std::f32::consts::TAU; (Vec3::new(a.sin() * 0.150, c + 0.018 + a.cos() * 0.112, -0.150 + (a.sin().abs()) * 0.045), 0.0145) }).collect::<Vec<_>>(), 6, N::BRONZE);
        b.both(|b| {
            b.lathe([0.150, c + 0.02, -0.02], [1.0, 0.0, 0.0], &[[0.060, 0.0], [0.066, 0.020], [0.046, 0.034], [0.040, 0.034]], 10, N::BRONZE);
            b.eye([0.190, c + 0.02, -0.02], [1.0, 0.0, 0.0], 0.022, N::CHITIN, light);
            b.ringed(&[[0.110, y0 + 0.05, -0.120], [0.075, y0 - 0.015, -0.160], [0.0, y0 - 0.030, -0.170]], 0.020, 0.020, 0.012, 6, N::GULLET);
        });
        for i in 0..3 { let z = -0.05 + 0.085 * i as f32; b.lathe([0.0, y1 - 0.012 - 0.01 * i as f32, z], [0.0, 1.0, 0.25], &[[0.030, 0.0], [0.030, 0.026], [0.018, 0.030], [0.018, 0.020]], 8, N::BRONZE); }
    });
    w.on("Chest", j.chest, |b| for i in 0..3 {
        let y = j.shoulder - 0.06 - 0.075 * i as f32;
        b.both(|b| { b.lathe([0.052, y, 0.085], [0.3, 0.0, 1.0], &[[0.026, 0.0], [0.028, 0.030], [0.017, 0.034], [0.015, 0.018]], 8, N::BRONZE); b.eye([0.060, y, 0.108], [0.3, 0.0, 1.0], 0.0095, N::CHITIN, light); });
    });
    harness(w, k, 2, N::HIDE.lit(0.5));
    Patch { at: Vec3::new(0.0, c + 0.016, -0.166), wide: 0.270, high: 0.205, bulge: 0.040, tilt: 0.0 }
}

/// It has a drawer for everything, and more eyes than one needs for reading. What it has written comes out where others have a tongue.
fn teller(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 0.86);
    legs(w, k, false);
    trunk(w, k * 0.96, 5, false);
    arms(w, k * 0.90, false, true);
    neck(w, k, 3);
    let (y0, y1, light) = (j.chin, j.crown, w.l.light);
    let (c, l) = ((y0 + y1) * 0.5, w.h(1));
    let seed = w.seed;
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.290, 0.155, 0.26, 0.05, N::FOLDS.dyed(0x8A7A4C, 0.4));
        // glasses on arms, one beside another
        for (i, (x, y, z, r)) in [(0.118f32, 0.095, -0.150, 0.026), (0.150, 0.030, -0.140, 0.021), (0.070, 0.150, -0.150, 0.018)].into_iter().enumerate() {
            b.both(|b| {
                b.feeler(&[[x * 0.80, c + y + 0.02, -0.05], [x * 1.25, c + y + 0.05, -0.10 - 0.02 * i as f32], [x * 1.08, c + y, z]], 0.008, 0.007, 5, N::BRONZE);
                b.lathe([x * 1.08, c + y, z + 0.004], [0.1, 0.0, -1.0], &[[r * 1.2, 0.0], [r * 1.3, r * 0.6], [r, r * 0.8]], 8, N::BRONZE);
                b.lathe([x * 1.08, c + y, z - r * 0.4], [0.1, 0.0, -1.0], &[[r, 0.0], [r * 0.7, r * 0.35], [r * 0.1, r * 0.5]], 8, if i == 1 { light } else { N::GLASS });
            });
        }
        // the tongue: a strip with writing on it
        b.beam([0.0, y0 + 0.030, -0.165], [0.0, y0 - 0.010, -0.215], 0.062, 0.006, N::SMOCK);
        b.beam([0.0, y0 - 0.010, -0.215], [0.012 * l, y0 - 0.150 - 0.05 * l, -0.200], 0.062, 0.006, N::SMOCK).draw(F::All, |t, _| super::flesh::runes(t, (1, 2), 3, 1, true, Stuff { glow: 0.0, ramp: [0x2A1010; 6], ..N::GLARE }, seed));
        b.gut(&path(&[([-0.055, y0 + 0.034, -0.150], 0.013), ([0.0, y0 + 0.018, -0.172], 0.016), ([0.055, y0 + 0.034, -0.150], 0.013)]), 6, N::RAWHIDE);
    });
    // drawers, two by four; one of them is never quite shut
    let ajar = (w.h(5) * 8.0) as usize;
    w.on("Chest", j.chest, |b| {
        let (y0, y1) = (j.chest.y + 0.005, j.shoulder - 0.05);
        for n in 0..8 {
            let (x, y) = ((n % 2) as f32 * 0.125 - 0.0625, y0 + (y1 - y0) * ((n / 2) as f32 + 0.5) / 4.0);
            let out = if n == ajar { 0.050 } else { 0.0 };
            b.cube([x, y, -0.112 - out * 0.5], [0.114, (y1 - y0) * 0.21, 0.034 + out], N::BRONZE).panel(F::Front, 0.012);
            b.lathe([x, y, -0.128 - out], [0.0, 0.0, -1.0], &[[0.009, 0.0], [0.012, 0.012], [0.005, 0.018]], 6, N::BONE);
        }
    });
    harness(w, k, 1, N::HIDE);
    // a book on a strap
    w.on("Pelvis", j.pelvis, |b| {
        b.cube_r([0.215, j.pelvis.y - 0.10, 0.0], [0.060, 0.210, 0.160], [0.0, 0.0, 6.0], N::HIDE).panel(F::R, 0.02);
        b.cube_r([0.215, j.pelvis.y - 0.10, -0.004], [0.040, 0.190, 0.162], [0.0, 0.0, 6.0], N::SMOCK);
    });
    Patch { at: Vec3::new(0.0, c + 0.010, -0.172), wide: 0.215, high: 0.240, bulge: 0.026, tilt: 6.0 }
}

/// Bald, wrinkled and pale, in straps, looking up all the time at something over it. Where the hands were there are cables, more than one can count.
fn wright(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 1.06);
    legs(w, k, false);
    trunk(w, k * 1.05, 6, false);
    arms(w, k * 1.05, false, false);
    neck(w, k, 5);
    let (y0, y1) = (j.chin, j.crown);
    let (c, l) = ((y0 + y1) * 0.5, w.h(1));
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.310, 0.160, 0.225, 0.02, N::PALE);
        // folds of it, over the brow and behind
        for i in 0..4 {
            let (y, z) = (c + 0.085 + 0.028 * i as f32, 0.150 - 0.028 * i as f32);
            b.gut(&(0..=10).map(|n| { let a = (n as f32 / 10.0 * 2.0 - 1.0) * 1.25; (Vec3::new(a.sin() * (0.158 - 0.010 * i as f32), y - (a.abs() * 0.012), -a.cos() * z), 0.0085) }).collect::<Vec<_>>(), 5, N::PALE);
            let y = y0 + 0.03 + 0.032 * i as f32;
            b.gut(&(0..=8).map(|n| { let a = (n as f32 / 8.0 * 2.0 - 1.0) * 1.1; (Vec3::new(a.sin() * 0.150, y, a.cos() * (0.150 + 0.010 * i as f32)), 0.012) }).collect::<Vec<_>>(), 5, N::FOLDS);
        }
        b.both(|b| {
            b.lathe([0.146, c + 0.055, -0.03], [1.0, 0.1, 0.0], &[[0.026, 0.0], [0.030, 0.014], [0.020, 0.030], [0.012, 0.030]], 8, N::BRONZE);
            b.feeler(&[[0.175, c + 0.06, -0.03], [0.215, c + 0.02, 0.05], [0.165, y0 - 0.02, 0.13], [0.10, j.shoulder - 0.02, 0.12]], 0.010, 0.009, 5, N::CABLE);
            // an ear that nobody would call one
            b.loft(&[([0.152, c - 0.045, 0.020], [0.016, 0.030], 2.2), ([0.166, c - 0.010, 0.026], [0.022, 0.060], 2.2), ([0.158, c + 0.025, 0.024], [0.014, 0.030], 2.2)], [0.0, 1.0, 0.0], 7, N::PALE);
        });
    });
    harness(w, k * 1.05, 4, N::HIDE);
    // ---- where the hands were: a cuff, and what comes out of it. (The long ones hang on these by themselves, and are worked out as a chain is.)
    let seed = w.seed;
    w.sides("Hand", |j, i| j.hand[i], |b, s, j, i| {
        let e = j.hand[i];
        b.lathe([e.x, e.y + 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.046, 0.0], [0.060, 0.02], [0.062, 0.09], [0.050, 0.13]], 9, N::BRONZE_RIBS);
        for n in 0..14 {
            let a = n as f32 * 2.399;
            let r = 0.044 * ((n as f32 + 0.5) / 14.0).sqrt();
            let long = 0.13 + 0.16 * roll(seed, n as i64, i as i64);
            let (x, z) = (e.x + a.cos() * r, a.sin() * r);
            b.feeler(&[[x, e.y - 0.01, z], [x + a.cos() * 0.020, e.y - long * 0.45, z + a.sin() * 0.022], [x + a.cos() * 0.034 + s * 0.010, e.y - long, z + a.sin() * 0.038]], 0.0115, 0.0030, 5, if n % 4 == 0 { N::RAWHIDE } else { N::CABLE });
        }
    });
    let _ = l;
    Patch { at: Vec3::new(0.0, c - 0.008, -0.178), wide: 0.215, high: 0.240, bulge: 0.030, tilt: -10.0 }
}

/// It has soft hands, and what hangs before its mouth is never still. Nobody dies here, and that is its doing.
fn tender(w: &mut Work) -> Patch {
    let (j, d, k) = (w.j, w.d, 0.98);
    legs(w, k, false);
    trunk(w, k, 7, true);
    arms(w, k * 0.96, false, true);
    neck(w, k, 4);
    let (y0, y1) = (j.chin, j.crown);
    let c = (y0 + y1) * 0.5;
    let seed = w.seed;
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.285, 0.150, 0.31, 0.06, N::PALE.dyed(0x8FA08A, 0.55));
        // a hood of its own skin that stands open to the front
        cowl(b, &j, 0.285, -0.190, 0.310, 8, 1.02, 0.040, 0.044, N::RESIN);
        for x in [-0.09f32, 0.0, 0.09] { b.feeler(&[[x, y1 + 0.060 - x.abs() * 0.3, -0.17], [x * 1.1, y1 + 0.052 - x.abs() * 0.3, 0.05], [x * 0.7, y1 - 0.06, 0.30], [x * 0.5, y0 + 0.05, 0.37]], 0.013, 0.008, 5, N::TENDON); }
        // and what hangs before the mouth
        for n in 0..9 {
            let x = (n as f32 / 8.0 * 2.0 - 1.0) * 0.074;
            let long = 0.15 + 0.10 * roll(seed, n, 3);
            b.feeler(&[[x, y0 + 0.070, -0.150 + x.abs() * 0.3], [x * 1.2, y0 + 0.020, -0.198 + x.abs() * 0.3], [x * 1.1, y0 - long * 0.5, -0.185 + x.abs() * 0.4], [x * 0.8, y0 - long, -0.150]], 0.0135, 0.0035, 6, if n % 2 == 0 { N::TENDON } else { N::RAWHIDE });
        }
    });
    // ---- an apron of hide, and at the belt whatever one needs for that
    harness(w, k, 2, N::HIDE.lit(0.7));
    w.on("Pelvis", j.pelvis, |b| {
        let y = j.pelvis.y + 0.04;
        b.loft(&[([0.0, y, -0.112], [0.230, 0.016], 3.0), ([0.0, y - 0.20, -0.132], [0.255, 0.018], 3.0), ([0.0, y - 0.40, -0.120], [0.205, 0.014], 3.0)], [0.0, -1.0, 0.0], 8, N::HIDE.lit(0.75));
        for (i, x) in [-0.18f32, 0.18].into_iter().enumerate() {
            b.lathe([x, y - 0.02, 0.05], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.040, 0.02], [0.040, 0.15], [0.018, 0.19]], 8, if i == 0 { N::AMBER } else { N::GLASS });
            b.lathe([x, y - 0.045, 0.05], [0.0, -1.0, 0.0], &[[0.043, 0.0], [0.043, 0.020]], 8, N::BRONZE);
        }
    });
    w.on("Chest", j.chest, |b| {
        // two vessels on its back that something goes to and fro between
        b.both(|b| {
            b.lathe([0.095, j.shoulder - 0.02, 0.150], [0.0, -1.0, 0.05], &[[0.030, 0.0], [0.062, 0.03], [0.066, 0.24], [0.030, 0.29]], 9, N::AMBER);
            for t in [0.05, 0.14, 0.23] { b.lathe([0.095, j.shoulder - 0.02 - t, 0.152 + t * 0.05], [0.0, -1.0, 0.05], &[[0.069, 0.0], [0.069, 0.014]], 9, N::BRONZE); }
            b.ringed(&[[0.095, j.shoulder + 0.01, 0.15], [0.13, j.shoulder + 0.09, 0.08], [d.span * 0.92, j.shoulder + 0.02, 0.0]], 0.013, 0.012, 0.010, 6, N::HOSE);
        });
    });
    Patch { at: Vec3::new(0.0, c + 0.014, -0.170), wide: 0.205, high: 0.200, bulge: 0.026, tilt: 5.0 }
}

/// What the carvings on their walls are of: horns, and a mouth that is never shut.
fn warder(w: &mut Work) -> Patch {
    let (j, k) = (w.j, 1.95);
    legs(w, k * 0.94, true);
    trunk(w, k * 1.02, 7, false);
    arms(w, k * 1.02, true, true);
    neck(w, k, 4);
    let (y0, y1, light) = (j.chin, j.crown, w.l.light);
    let (c, l, r) = ((y0 + y1) * 0.5, w.h(1), w.h(2));
    w.on("Head", j.head, |b| {
        // the upper half of a skull, and a jaw that hangs a hand below it
        b.loft(&[([0.0, c + 0.075, -0.300], [0.250, 0.170], 2.6), ([0.0, c + 0.085, -0.220], [0.380, 0.270], 2.6), ([0.0, c + 0.070, -0.03], [0.450, 0.360], 2.5), ([0.0, c + 0.030, 0.17], [0.380, 0.330], 2.4), ([0.0, c - 0.010, 0.300], [0.180, 0.180], 2.3)], [0.0, 0.0, 1.0], 12, N::HUSK);
        let jaw = y0 + 0.030;
        b.gut(&path(&[([-0.190, c + 0.01, 0.03], 0.046), ([-0.185, jaw + 0.060, -0.13], 0.043), ([-0.105, jaw + 0.004, -0.275], 0.042), ([0.0, jaw - 0.010, -0.312], 0.046), ([0.105, jaw + 0.004, -0.275], 0.042), ([0.185, jaw + 0.060, -0.13], 0.043), ([0.190, c + 0.01, 0.03], 0.046)]), 8, N::HUSK);
        b.loft(&[([0.0, jaw + 0.004, -0.265], [0.200, 0.030], 2.4), ([0.0, jaw + 0.020, -0.150], [0.320, 0.050], 2.4), ([0.0, jaw + 0.050, 0.02], [0.300, 0.080], 2.4)], [0.0, 0.0, 1.0], 8, N::RAWHIDE);
        // the throat, with a light far down in it
        b.loft(&[([0.0, c - 0.050, -0.205], [0.270, 0.170], 2.4), ([0.0, c - 0.060, -0.100], [0.250, 0.200], 2.2), ([0.0, c - 0.070, 0.02], [0.160, 0.150], 2.2)], [0.0, 0.0, 1.0], 9, N::RAWHIDE);
        b.lathe([0.0, c - 0.062, -0.200], [0.0, 0.0, -1.0], &[[0.088, 0.0], [0.060, 0.008], [0.012, 0.012]], 9, light);
        b.teeth([-0.135, c + 0.012, -0.285], [0.135, c + 0.012, -0.285], [0.0, -1.0, -0.15], 9, 0.090, N::BONE);
        b.teeth([-0.125, y0 + 0.062, -0.292], [0.125, y0 + 0.062, -0.292], [0.0, 1.0, -0.10], 8, 0.080, N::BONE);
        b.both(|b| {
            b.teeth([0.165, y0 + 0.105, -0.20], [0.185, y0 + 0.140, -0.06], [-0.3, 1.0, 0.0], 3, 0.06, N::BONE);
            // brows, and what is under them
            b.loft(&[([0.045, c + 0.105, -0.315], [0.060, 0.050], 2.4), ([0.110, c + 0.140, -0.290], [0.110, 0.070], 2.4), ([0.200, c + 0.150, -0.200], [0.070, 0.050], 2.4)], [1.0, 0.0, 0.3], 8, N::SCALES);
            // horns: out, back and round again; and a smaller pair under those
            let (a, e) = (0.05 * l, 0.06 * r);
            b.gut(&path(&[([0.150, y1 - 0.060, -0.06], 0.070), ([0.270, y1 + 0.060, -0.02], 0.064), ([0.390 + a, y1 + 0.090, 0.08], 0.054), ([0.450 + a, y1 - 0.010, 0.17], 0.044), ([0.430 + a, y1 - 0.150, 0.13], 0.033), ([0.385 + a, y1 - 0.225, 0.00], 0.021), ([0.370 + a, y1 - 0.225, -0.11], 0.005)]), 9, N::BONE_RIBS.weave(crate::paint::Weave::Rings(5)));
            b.gut(&path(&[([0.100, y1 - 0.010, -0.14], 0.038), ([0.150, y1 + 0.110, -0.17], 0.028), ([0.160, y1 + 0.225 + e, -0.10], 0.006)]), 7, N::BONE);
            b.gut(&path(&[([0.200, c - 0.01, -0.05], 0.030), ([0.290, c - 0.03, 0.01], 0.020), ([0.345, c + 0.02, 0.09], 0.004)]), 6, N::BONE);
        });
        for i in 0..5 { let z = -0.18 + i as f32 * 0.10; b.gut(&path(&[([0.0, y1 + 0.0 - (z * z) * 0.8, z], 0.024), ([0.0, y1 + 0.075 - (z * z) * 0.8, z + 0.05], 0.004)]), 5, N::BONE); }
    });
    // ---- spines on its shoulders, and chains between them
    w.on("Chest", j.chest, |b| b.both(|b| {
        for (i, (x, z)) in [(0.16, 0.10), (0.27, 0.07), (0.37, 0.03)].into_iter().enumerate() {
            let h = 0.26 - 0.05 * i as f32;
            b.gut(&path(&[([x, j.shoulder - 0.02, z], 0.036), ([x * 1.12, j.shoulder + h * 0.55, z + 0.05], 0.022), ([x * 1.30, j.shoulder + h, z + 0.03], 0.004)]), 6, N::BONE);
        }
    }));
    harness(w, k * 1.06, 2, N::HIDE);
    Patch { at: Vec3::new(0.0, c + 0.092, -0.318), wide: 0.330, high: 0.120, bulge: 0.050, tilt: -8.0 }
}

/// Taller than a door, and hardly there. Behind its head something stands open like a hand; nobody has ever been told what it is for.
fn proctor(w: &mut Work) -> Patch {
    let (j, d, k) = (w.j, w.d, 0.98);
    legs(w, k * 0.90, false);
    trunk(w, k, 9, false);
    arms(w, k * 0.90, false, true);
    neck(w, k, 5);
    let (y0, y1, light) = (j.chin, j.crown, w.l.light);
    let c = (y0 + y1) * 0.5;
    let seed = w.seed;
    w.on("Head", j.head, |b| {
        skull(b, &j, 0.260, 0.175, 0.46, -0.05, N::CHITIN);
        for x in [-0.07f32, 0.07] { b.gut(&path(&[([x * 0.8, y1 - 0.09, -0.150], 0.009), ([x, y1 - 0.004, 0.0], 0.015), ([x * 0.9, y1 + 0.020, 0.22], 0.013), ([x * 0.3, c + 0.10, 0.45], 0.005)]), 5, N::BONE); }
        // the fan: nine bones, a skin between them, and a sign at the end of each
        let n = 9;
        let tip = |i: usize| { let a = (i as f32 / (n - 1) as f32 * 2.0 - 1.0) * 1.75; let r = 0.44 - 0.10 * (a / 1.75).powi(2); Vec3::new(a.sin() * r, c + 0.05 + a.cos() * r, 0.17 + 0.05 * a.abs()) };
        let root = |i: usize| { let a = (i as f32 / (n - 1) as f32 * 2.0 - 1.0) * 1.75; Vec3::new(a.sin() * 0.11, c + 0.05 + a.cos() * 0.13, 0.10) };
        for i in 0..n {
            let (p, q) = (root(i), tip(i));
            b.gut(&[(p, 0.013), (p.lerp(q, 0.5) + Vec3::new(0.0, 0.0, 0.03), 0.010), (q, 0.005)], 5, N::BONE);
            b.eye((q + Vec3::new(0.0, 0.0, -0.008)).into(), [0.0, 0.0, -1.0], 0.0125, N::BRONZE, light);
            if i + 1 < n {
                let (r, s) = (root(i + 1), tip(i + 1));
                b.quad([p.lerp(q, 0.80) + Vec3::Z * 0.018, p.lerp(q, 0.12), r.lerp(s, 0.12), r.lerp(s, 0.80) + Vec3::Z * 0.018], None, N::VIOLET);
            }
        }
        b.both(|b| { b.feeler(&[[0.090, y0 + 0.05, -0.10], [0.115, y0 - 0.07, -0.13], [0.080, y0 - 0.24, -0.15]], 0.010, 0.003, 5, N::VIOLET_RINGS); });
    });
    // ---- what hangs from its belt: strips with signs on them, to the knee; and a mantle of cables down its back
    harness(w, k, 1, N::VIOLET);
    w.on("Pelvis", j.pelvis, |b| {
        let y = j.pelvis.y + 0.05;
        for i in 0..8 {
            let a = (i as f32 / 8.0) * std::f32::consts::TAU;
            let r = d.hips + 0.075;
            let long = 0.56 + 0.12 * roll(seed, i, 9);
            let (p, q) = (Vec3::new(a.sin() * r, y, -a.cos() * r * 0.86), Vec3::new(a.sin() * r * 1.46, y - long, -a.cos() * r * 1.36));
            // (its broad side looks out, whichever way that is)
            let (dn, out) = ((q - p).normalize(), Vec3::new(a.sin(), 0.0, -a.cos()));
            let z = (out - dn * out.dot(dn)).normalize();
            let x = (-dn).cross(-z);
            b.within(glam::Affine3A::from_mat3_translation(glam::Mat3::from_cols(x, -dn, -z), (p + q) * 0.5), |b| {
                b.cube([0.0; 3], [0.158, (q - p).length(), 0.012], N::CHITIN).draw(F::Front, |t, d| if i % 2 == 0 { super::flesh::runes(t, ((t.w - 5) / 2, 2), (t.h - 3) / 7, 1, true, N::RUNE, d.next()) });
                b.cube([0.0, -(q - p).length() * 0.5 - 0.012, 0.0], [0.166, 0.026, 0.020], N::BRONZE);
            });
        }
    });
    w.on("Chest", j.chest, |b| for i in 0..9 {
        let x = (i as f32 / 8.0 * 2.0 - 1.0) * d.span * 0.86;
        b.feeler(&[[x, j.shoulder - 0.01, 0.075], [x * 1.12, j.shoulder - 0.20, 0.145], [x * 1.18, j.shoulder - 0.60 - 0.10 * roll(seed, i, 4), 0.150]], 0.0155, 0.0060, 6, if i % 2 == 0 { N::VIOLET_RINGS } else { N::CABLE });
    });
    Patch { at: Vec3::new(0.0, c - 0.010, -0.192), wide: 0.180, high: 0.300, bulge: 0.030, tilt: 2.0 }
}
