//! A body: a trunk, and limbs that grow out of it.
//!
//! It is all lines: how broad the trunk is at every height, how far it goes forward and back, how round a limb is so far along. They are drawn through the measures somebody's genes, years
//! and habits have given them ([`Build`]), and nothing else says how large anything on anybody is: whatever they wear is the same surface once more, a little further out ([`Fit`]).
//!
//! What makes a figure is hardly ever in how wide it is anywhere, but in the way one line goes over into the next: a back that is hollow where the hips begin, a thigh that is full before and a
//! calf that is full behind, so that a leg seen from the side is a long S; knees that stand a little inside the line from hip to foot and calves that stand outside of it; a neck that
//! leans forwards and runs out into the shoulders. Those lines are written down once for a woman, once for a man and once for somebody who is not grown up yet, and everybody has as much of each
//! as they are ([`Build::of`]).
//!
//! An arm begins as a ring on the side of the trunk and turns out of it, and a leg begins as half of the hips and closes below them; so there is no seam at a shoulder or a groin, neither in
//! the skin nor in a shirt, and the light goes over both in one piece. Everything is modelled with the arms a little out ([`OUT`]), as one mostly sees them, and let down afterwards
//! (`bones::Spread`).

use crate::bones::*;
use crate::math::*;
use crate::mesh::*;
use glam::Vec3;

/// How far out the arms are while it is made, radians.
pub const OUT: f32 = 0.34;

/// The measures of a body, centimetres. What is called a width or a depth is half of one.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// how tall they are; and how much larger than usual that makes everything that is not measured by itself
    pub tall: f32,
    pub k: f32,
    /// how far that body has become a woman's, or a man's, how far it is grown, and how old it is, each 0..1. Nobody under eighteen has anything of the first two
    pub fem: f32,
    pub masc: f32,
    pub grow: f32,
    pub old: f32,
    /// flesh over what is usual 0..1, and strength 0..1
    pub soft: f32,
    pub strong: f32,
    /// how high the chin is, and the top of the shoulders
    pub chin: f32,
    pub top: f32,
    pub neck: f32,
    /// from the middle to the outside of an arm that hangs; the chest under the arms; the waist; the hips
    pub shoulder: f32,
    pub chest: f32,
    pub chest_d: f32,
    pub waist: f32,
    pub waist_d: f32,
    pub waist_y: f32,
    pub hip: f32,
    pub hip_d: f32,
    /// how far something stands out from that: a bust, a man's chest, a belly, a seat
    pub bust: f32,
    pub pec: f32,
    pub belly: f32,
    pub seat: f32,
    /// how thick a limb is, one being usual: an arm above and below the elbow, a thigh, a knee, a calf, an ankle; and a hand and a foot, how long
    pub arm: f32,
    pub fore: f32,
    pub thigh: f32,
    pub knee: f32,
    pub calf: f32,
    pub ankle: f32,
    pub hand: f32,
    pub foot: f32,
}
impl Build {
    /// As much of a woman's line, a man's and that of somebody who is neither yet as they are.
    fn of<const N: usize>(&self, f: [f32; N], m: [f32; N], n: [f32; N]) -> [f32; N] {
        let r = (1.0 - self.fem - self.masc).max(0.0);
        let mut i = 0;
        f.map(|q| { let v = q * self.fem + m[i] * self.masc + n[i] * r; i += 1; v })
    }
}

/// How cloth lies on a body. Bare skin is `SKIN`.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// how far it goes straight across what stands out on both sides, instead of in between: 0 as the skin does .. 1
    pub over: f32,
    /// how far it hangs down from what stands out, instead of following it in underneath: 0 .. 1
    pub hang: f32,
}
pub const SKIN: Fit = Fit { over: 0.0, hang: 0.0 };
pub const CLOSE: Fit = Fit { over: 0.75, hang: 0.0 };

/// A body, its lines drawn.
pub struct Body {
    pub b: Build,
    pub j: Joints,
    pub n: Bones,
    pub spread: Spread,
    /// the trunk, by its height: how wide, how deep, where its middle is, and how square it is before and behind
    wide: Curve,
    deep: Curve,
    mid: Curve,
    square: [Curve; 2],
    /// an arm, by how far along it is from the joint: outwards, inwards, forwards, backwards
    arm: [Curve; 4],
    /// a leg, by its height: half as wide as it is, forwards, backwards, and where its middle is to the side
    leg: [Curve; 4],
    /// heights on the trunk
    pub pit: f32,
    pub bust_y: f32,
    pub hip_y: f32,
    pub split: f32,
    /// where the neck comes out of the shoulders
    pub nape: f32,
}

/// Where a leg is as round as a leg: so far under where it begins.
const ROUND: f32 = 13.0;
/// How much of the way round a leg belongs to the outside of the hips, where it begins.
pub const SHARE: f32 = 0.62;

/// How far down a leg its lines are told: nought where it begins, one at the knee, two at the ankle.
const LEG_AT: [f32; 21] = [-0.10, 0.0, 0.165, 0.34, 0.49, 0.64, 0.80, 0.93, 1.0, 1.06, 1.115, 1.21, 1.30, 1.40, 1.50, 1.60, 1.70, 1.80, 1.90, 2.0, 2.09];
/// A woman's leg: half as wide, forwards, backwards, and how far its middle is outside of the line from hip to knee to ankle.
const LEG_F: [[f32; 21]; 4] = [
    [8.45, 8.40, 8.22, 7.62, 6.92, 6.16, 5.40, 4.90, 4.72, 4.62, 4.60, 4.78, 5.05, 4.86, 4.18, 3.52, 3.04, 2.80, 2.74, 2.92, 2.96],
    [8.10, 8.20, 8.26, 8.06, 7.80, 7.28, 6.70, 6.14, 5.78, 5.34, 4.78, 3.66, 3.06, 2.74, 2.58, 2.40, 2.28, 2.24, 2.34, 2.70, 3.10],
    [9.20, 8.80, 8.14, 7.28, 6.66, 5.94, 5.10, 4.84, 4.94, 5.30, 5.94, 7.06, 7.72, 7.48, 6.66, 5.58, 4.66, 4.10, 3.90, 4.10, 4.46],
    [0.35, 0.30, 0.14, 0.08, 0.08, 0.08, 0.04, 0.00, 0.00, 0.04, 0.14, 0.52, 0.82, 0.90, 0.82, 0.66, 0.46, 0.26, 0.10, 0.0, 0.0],
];
/// A man's: straighter, and more bone in it.
const LEG_M: [[f32; 21]; 4] = [
    [8.70, 8.70, 8.60, 8.16, 7.60, 6.94, 6.20, 5.62, 5.42, 5.30, 5.28, 5.56, 5.90, 5.70, 4.98, 4.24, 3.70, 3.44, 3.36, 3.54, 3.56],
    [8.80, 9.00, 9.26, 9.10, 8.70, 8.10, 7.40, 6.84, 6.46, 6.00, 5.40, 4.30, 3.76, 3.46, 3.24, 3.04, 2.90, 2.86, 2.96, 3.30, 3.70],
    [9.40, 9.10, 8.66, 7.96, 7.34, 6.60, 5.80, 5.46, 5.52, 5.86, 6.44, 7.56, 8.30, 8.00, 7.06, 5.96, 5.08, 4.62, 4.46, 4.66, 5.00],
    [0.20, 0.18, 0.10, 0.10, 0.12, 0.12, 0.06, 0.02, 0.00, 0.04, 0.16, 0.56, 0.84, 0.90, 0.80, 0.62, 0.42, 0.24, 0.08, 0.0, 0.0],
];
/// And somebody's who is still growing: nothing but long.
const LEG_N: [[f32; 21]; 4] = [
    [7.50, 7.40, 7.10, 6.60, 6.14, 5.70, 5.30, 5.06, 4.98, 4.86, 4.78, 4.80, 4.86, 4.66, 4.22, 3.74, 3.36, 3.14, 3.10, 3.24, 3.28],
    [7.50, 7.50, 7.36, 7.02, 6.62, 6.22, 5.86, 5.60, 5.44, 5.10, 4.68, 4.00, 3.60, 3.34, 3.14, 2.96, 2.84, 2.80, 2.88, 3.16, 3.46],
    [7.90, 7.60, 7.16, 6.52, 6.00, 5.52, 5.12, 5.00, 5.06, 5.26, 5.60, 6.24, 6.60, 6.40, 5.80, 5.14, 4.64, 4.34, 4.26, 4.40, 4.66],
    [0.10, 0.10, 0.05, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.02, 0.08, 0.28, 0.42, 0.45, 0.40, 0.30, 0.20, 0.10, 0.04, 0.0, 0.0],
];
/// An arm, from so far to the elbow (up to one) and from there to the wrist (two): outwards, inwards, forwards, backwards.
const ARM_AT: [f32; 13] = [0.28, 0.42, 0.56, 0.72, 0.88, 1.0, 1.14, 1.28, 1.46, 1.64, 1.82, 2.0, 2.14];
const ARM_F: [[f32; 13]; 4] = [
    [3.66, 3.42, 3.20, 2.94, 2.74, 2.68, 2.90, 2.96, 2.68, 2.26, 1.84, 1.56, 1.52],
    [3.30, 3.16, 3.02, 2.82, 2.66, 2.62, 2.74, 2.66, 2.36, 2.00, 1.66, 1.46, 1.46],
    [3.80, 3.62, 3.40, 3.10, 2.82, 2.74, 2.98, 3.04, 2.84, 2.48, 2.14, 2.02, 2.20],
    [3.98, 3.76, 3.52, 3.22, 2.98, 3.02, 3.06, 2.96, 2.66, 2.30, 2.04, 1.98, 2.14],
];
const ARM_M: [[f32; 13]; 4] = [
    [5.00, 4.66, 4.34, 3.98, 3.66, 3.56, 3.96, 4.10, 3.72, 3.06, 2.44, 2.08, 2.02],
    [4.30, 4.20, 4.06, 3.78, 3.50, 3.44, 3.70, 3.62, 3.20, 2.66, 2.20, 1.94, 1.92],
    [5.20, 5.06, 4.86, 4.40, 3.86, 3.66, 4.04, 4.18, 3.86, 3.30, 2.82, 2.66, 2.90],
    [5.40, 5.20, 4.96, 4.56, 4.12, 4.06, 4.10, 3.98, 3.56, 3.04, 2.70, 2.60, 2.80],
];
const ARM_N: [[f32; 13]; 4] = [
    [3.50, 3.30, 3.12, 2.92, 2.76, 2.70, 2.82, 2.82, 2.60, 2.26, 1.90, 1.68, 1.64],
    [3.20, 3.08, 2.96, 2.80, 2.66, 2.62, 2.68, 2.60, 2.36, 2.06, 1.76, 1.58, 1.58],
    [3.60, 3.46, 3.28, 3.04, 2.82, 2.76, 2.90, 2.92, 2.76, 2.46, 2.18, 2.08, 2.24],
    [3.72, 3.56, 3.36, 3.12, 2.94, 2.96, 2.98, 2.88, 2.64, 2.34, 2.10, 2.04, 2.18],
];

impl Body {
    pub fn new(b: Build, j: Joints, n: Bones) -> Body {
        let k = b.k;
        let (s, top) = (j.shoulder.y, b.top);
        let to = |a: f32, c: f32, t: f32| lerp(a, c, t);
        let split = j.hip.y - 2.6 * k;
        let nape = lerp(top, b.chin, 0.31);
        let (pit, bust_y) = (s - 8.4 * k, s - 10.6 * k);
        let under = lerp(b.waist_y, bust_y, 0.56);
        let (waist_y, hip_y) = (b.waist_y, split + 2.8 * k);
        let at = |t: f32| to(split, waist_y, t);
        let (sh, nk) = (b.shoulder, b.neck);
        // (a man's shoulders rise towards his neck, as far as he works with them)
        let trap = 1.0 + 0.16 * b.masc + 0.14 * b.strong * b.masc;
        // ---- the trunk, from below
        let ys = [split - 14.0 * k, split - 4.0 * k, split, at(0.13), at(0.27), at(0.38), at(0.48), at(0.58), at(0.68), at(0.79), at(0.89), waist_y, lerp(waist_y, under, 0.42), under, bust_y, lerp(bust_y, s, 0.42), lerp(bust_y, s, 0.72), s, top - 2.1 * k, top - 1.15 * k, top - 0.5 * k, top, lerp(top, nape, 0.32), lerp(top, nape, 0.64), nape, to(nape, b.chin, 0.50), b.chin, b.chin + 7.0 * k.max(0.6)];
        let line = |v: [f32; 28]| Curve::new(&ys.iter().copied().zip(v).collect::<Vec<_>>());
        let (hip, wst, cst) = (b.hip, b.waist, b.chest);
        // (from the neck it goes out nearly level, and over the end of the collarbone it turns down: that corner is what a shoulder is)
        let w0 = sh * 0.545;
        let wide = line([
            hip * 0.93, hip * 0.975, hip * 0.995, hip, hip * 0.992, to(hip, wst, 0.090), to(hip, wst, 0.170), to(hip, wst, 0.285), to(hip, wst, 0.440), to(hip, wst, 0.650), to(hip, wst, 0.850), wst, to(wst, cst, 0.17),
            to(wst, cst, 0.56), to(wst, cst, 0.93), cst, to(cst, sh * 0.84, 0.55), sh * 0.852, sh * 0.806, sh * 0.734, sh * 0.648, w0, to(nk, w0, (0.66 * trap).min(0.9)), to(nk, w0, 0.31 * trap), nk * 1.12 * trap.sqrt(), nk * 0.985, nk * 1.0, nk * 1.34,
        ]);
        let (c, w, h, nd) = (b.chest_d, b.waist_d, b.hip_d, nk * lerp(1.16, 1.08, b.masc));
        let up = c * 0.72;
        let deep = line([h * 0.92, h * 0.96, h * 0.985, h * 0.985, h * 0.98, h * 0.985, h * 0.99, h * 0.995, to(h, w, 0.10), to(h, w, 0.34), to(h, w, 0.70), w, to(w, c, 0.08), to(w, c, 0.44), c * 0.975, c * 1.0, c * 0.97, c * 0.88, c * 0.80, c * 0.765, c * 0.74, up, to(nd, up, 0.68), to(nd, up, 0.34), nd * 1.06, nd * 1.0, nd * 1.0, nd * 1.34]);
        // (the line of the back: the middle of it goes forward at the waist, back at the shoulders, and the neck comes forward again. A woman's is the more hollow)
        let mid = line(b.of(
            [0.35, 0.35, 0.35, 0.55, 0.70, 0.68, 0.48, 0.20, -0.16, -0.56, -0.88, -1.06, -1.00, -0.60, 0.0, 0.36, 0.72, 1.08, 1.24, 1.32, 1.38, 1.42, 1.46, 1.44, 1.34, 0.88, 0.50, 1.05],
            [0.25, 0.25, 0.25, 0.40, 0.45, 0.40, 0.20, -0.10, -0.32, -0.56, -0.76, -0.90, -0.92, -0.62, -0.08, 0.32, 0.76, 1.24, 1.50, 1.66, 1.78, 1.88, 1.98, 1.98, 1.86, 1.30, 0.80, 1.20],
            [0.20, 0.20, 0.20, 0.30, 0.36, 0.34, 0.22, 0.02, -0.18, -0.38, -0.52, -0.60, -0.56, -0.32, 0.0, 0.24, 0.50, 0.80, 0.96, 1.04, 1.10, 1.14, 1.18, 1.18, 1.10, 0.76, 0.48, 0.90],
        ).map(|v| v * k));
        let square = [
            line([2.1, 2.2, 2.35, 2.40, 2.40, 2.38, 2.34, 2.30, 2.26, 2.22, 2.18, 2.14, 2.16, 2.28, 2.42, 2.46, 2.42, 2.34, 2.26, 2.20, 2.14, 2.10, 2.06, 2.03, 2.0, 2.0, 2.0, 2.0]),
            line([2.1, 2.15, 2.2, 2.22, 2.24, 2.26, 2.28, 2.30, 2.32, 2.34, 2.34, 2.32, 2.36, 2.46, 2.60, 2.66, 2.66, 2.60, 2.50, 2.42, 2.34, 2.26, 2.18, 2.10, 2.03, 2.0, 2.0, 2.0]),
        ];
        // ---- an arm
        let (e, wr) = ((j.shoulder - j.elbow).length(), (j.shoulder - j.wrist).length());
        let m = b.strong * (0.35 + 0.65 * b.masc);
        let along = |t: f32| if t <= 1.0 { e * t } else { e + (wr - e) * (t - 1.0) };
        let mut side = 0;
        let arm = [[0; 0]; 4].map(|_| {
            let q = b.of(ARM_F[side], ARM_M[side], ARM_N[side]);
            side += 1;
            Curve::new(&ARM_AT.iter().enumerate().map(|(i, t)| {
                let much = if *t < 0.95 { b.arm } else if *t < 1.1 { (b.arm + b.fore) * 0.5 } else { b.fore };
                // (what one lifts with)
                let more = 0.42 * m * (bell((t - 0.50) / 0.26) * if side >= 3 { 1.0 } else { 0.5 } + 0.6 * bell((t - 1.22) / 0.20));
                (along(*t), (q[i] * much + more) * k)
            }).collect::<Vec<_>>())
        });
        // ---- a leg
        let (hj, kn, an) = (j.hip, j.knee, j.ankle);
        let high = |t: f32| if t <= 1.0 { to(split, kn.y, t) } else { to(kn.y, an.y, t - 1.0) };
        let mut side = 0;
        let leg = [[0; 0]; 4].map(|_| {
            let q = b.of(LEG_F[side], LEG_M[side], LEG_N[side]);
            side += 1;
            let mut v: Vec<(f32, f32)> = LEG_AT.iter().enumerate().map(|(i, t)| {
                if side == 4 {
                    let x = if *t <= 1.0 { to(hj.x, kn.x, t.max(0.0)) } else { to(kn.x, an.x, (t - 1.0).min(1.0)) };
                    return (high(*t), x + q[i] * k);
                }
                // (each part of it has its own measure, and they go over into one another)
                let much = lerp(lerp(lerp(b.thigh, b.knee, ease(0.45, 1.0, *t)), b.calf, ease(1.0, 1.25, *t)), b.ankle, ease(1.42, 1.85, *t));
                let run = m * (0.45 * bell((t - 0.42) / 0.28) * if side == 2 { 1.0 } else { 0.5 } + 0.45 * bell((t - 1.30) / 0.14) * if side == 3 { 1.0 } else { 0.4 });
                (high(*t), (q[i] * much + run) * k)
            }).collect();
            v.reverse();
            Curve::new(&v)
        });
        Body { spread: Spread::new(&n, &j, OUT), b, j, n, wide, deep, mid, square, arm, leg, pit, bust_y, hip_y, split, nape }
    }

    // ------------------------------------------------------------------------------------------ the trunk
    /// What stands out before, at a place across and up: how far.
    fn front(&self, x: f32, y: f32, f: Fit) -> f32 {
        let (b, k, ax) = (&self.b, self.b.k, x.abs());
        let mut d = 0.0;
        if b.bust > 0.01 {
            // two, each fuller below than above; cloth goes straight across from one to the other, and hangs from them as far as it hangs at all
            let (r, c) = (b.chest * (0.47 + 0.006 * b.bust / k), b.chest * 0.47);
            let one = |x: f32, y: f32| {
                let (u, v) = ((x - c) / r, (y - self.bust_y) / r);
                let q = (1.0 - u * u * if u < 0.0 { 1.02 } else { 0.86 } - v * v * if v > 0.0 { 0.40 } else { 1.20 }).max(0.0);
                // (it runs out into the chest above, and stops underneath)
                q.powf(lerp(0.98, 1.62, ease(-0.45, 0.85, v)))
            };
            let at = |y: f32| { let q = one(ax, y); if ax < c { lerp(q, smax(q, one(c, y) * (1.0 - 0.10 * (1.0 - ax / c).powi(2)), 0.2), f.over) } else { q } };
            let mut q = at(y);
            if f.hang > 0.0 && y < self.bust_y { q = lerp(q, q.max(at(self.bust_y) * (1.0 - 0.021 * (self.bust_y - y) / k)), f.hang); }
            d += b.bust * q;
        }
        if b.pec > 0.01 {
            let c = b.chest * 0.44;
            let (u, v) = ((ax - c) / (b.chest * 0.50), (y - self.bust_y - 1.6 * k) / (7.6 * k));
            d += b.pec * (1.0 - u * u * (1.0 - f.over * 0.8 * (ax < c) as i32 as f32) - v * v * if v > 0.0 { 0.8 } else { 1.25 }).max(0.0).powf(1.15);
        }
        if f.over < 0.5 {
            // the collarbones, from the hollow of the throat out to the shoulders, and the dips over them
            let (t, c) = self.bone_at(ax);
            let way = ease(0.0, 0.10, t) * ease(1.0, 0.80, t) * b.grow * (1.0 - 0.7 * b.soft) * k;
            d += 0.30 * way * bell((y - c) / (0.62 * k)) - 0.34 * way * bell((y - c - 1.25 * k) / (0.80 * k)) * ease(0.9, 0.35, t);
            d -= 0.30 * k * bell(ax / (1.0 * k)) * bell((y - c - 0.2 * k) / (1.0 * k)) * b.grow;
        }
        if b.belly > 0.01 {
            let m = lerp(self.hip_y, b.waist_y, 0.66);
            d += b.belly * bell(ax / (b.waist * 0.86)) * bell((y - m) / if y > m { 11.0 * k } else { lerp(9.0, 16.0, f.hang) * k });
        }
        d
    }
    /// A collarbone, for a place so far to the side: how far along it that is, 0..1, and how high it lies there.
    pub fn bone_at(&self, ax: f32) -> (f32, f32) {
        let k = self.b.k;
        let t = (ax - 1.5 * k) / (self.b.shoulder * 0.70 - 1.5 * k);
        (t, self.b.top - 2.5 * k + 1.5 * k * t.clamp(0.0, 1.0).powf(1.5) - 0.35 * k * (t.clamp(0.0, 1.0) * PI).sin())
    }
    /// And behind.
    fn behind(&self, x: f32, y: f32, f: Fit) -> f32 {
        let (b, k, ax) = (&self.b, self.b.k, x.abs());
        let c = b.hip * 0.46;
        // (round and full from under the hollow of the back down to where the legs begin, and there it turns in quickly)
        let m = self.split + 7.4 * k;
        let v = (y - m).abs() / if y > m { 9.6 * k } else { lerp(6.9, 15.0, f.hang) * k };
        let tall = (-v.powf(2.5)).exp();
        let side = if ax < c { lerp(bell((ax - c) / (b.hip * 0.40)), 1.0, f.over * 0.9) } else { bell((ax - c) / (b.hip * 0.50)) };
        let mut d = b.seat * tall * side;
        // (the line between them, on the skin; shoulder blades; and the hollow of the spine)
        d -= (1.0 - f.over) * (0.45 + 0.16 * b.seat / k) * k.min(1.2) * bell(ax / (1.5 * k)) * ease(self.split + 11.0 * k, self.split + 3.0 * k, y) * b.grow;
        d += (0.30 + 0.45 * b.strong * b.masc) * k * bell((ax - b.chest * 0.52) / (4.4 * k)) * bell((y - self.pit - 1.0 * k) / (7.5 * k)) * (1.0 - 0.6 * f.over);
        d -= 0.50 * k * (1.0 - f.over) * bell(ax / (2.0 * k)) * ease(self.hip_y + 5.0 * k, b.waist_y - 2.0 * k, y) * ease(self.j.shoulder.y, self.pit - 4.0 * k, y);
        d
    }
    /// The trunk, `a` how far round from straight before, radians, their right being above nought; `y` how high.
    pub fn trunk(&self, a: f32, y: f32, f: Fit) -> Vec3 {
        let (w, c) = (self.wide.at(y), self.mid.at(y));
        let (s, q) = a.sin_cos();
        let e = 2.0 / self.square[(q < 0.0) as usize].at(y);
        let (x, z) = (w * spow(s, e), self.deep.at(y) * q.abs().powf(e));
        if q >= 0.0 { v3(x, y, c - z - self.front(x, y, f) * ease(0.0, 0.42, q)) } else { v3(x, y, c + z + self.behind(x, y, f) * ease(0.0, 0.42, -q)) }
    }
    /// Half as wide as it is at a height, and where it is before and behind.
    pub fn wide_at(&self, y: f32) -> f32 {
        self.wide.at(y)
    }
    pub fn deep_at(&self, y: f32) -> (f32, f32) {
        (self.mid.at(y) - self.deep.at(y), self.mid.at(y) + self.deep.at(y))
    }
    /// The same so far off it, straight out from where it is.
    pub fn trunk_off(&self, a: f32, y: f32, f: Fit, off: f32) -> Vec3 {
        let p = self.trunk(a, y, f);
        if off == 0.0 { return p; }
        p + self.trunk_way(a, y, f) * off
    }
    /// Which way it looks there.
    pub fn trunk_way(&self, a: f32, y: f32, f: Fit) -> Vec3 {
        let (da, dy) = (0.05, 0.5 * self.b.k);
        let u = self.trunk(a + da, y, f) - self.trunk(a - da, y, f);
        let v = self.trunk(a, y + dy, f) - self.trunk(a, y - dy, f);
        v.cross(u).normalize_or(v3(a.sin(), 0.0, -a.cos()))
    }
    /// How far round it is to what is so far to the side at a height, before or behind, radians. Their right is above nought.
    pub fn round_to(&self, x: f32, y: f32, back: bool) -> f32 {
        let e = self.square[back as usize].at(y) * 0.5;
        let a = (x.abs() / self.wide.at(y)).clamp(0.0, 1.0).powf(e).asin();
        x.signum() * if back { PI - a } else { a }
    }
    /// How high the trunk's own skin goes up the neck: from there on it is the head's (`head::Neck`).
    pub fn ring(&self) -> f32 {
        self.b.chin - 1.6 * self.b.k
    }
    /// A place on the neck for a head to sit on, which way it looks, and what it follows.
    pub fn neck(&self, a: f32, y: f32) -> (Vec3, Vec3, Hold) {
        let p = self.trunk(a, y, SKIN);
        (p, self.trunk_way(a, y, SKIN), self.trunk_hold(p))
    }
    /// How high the top of a shoulder is so far to the side.
    pub fn ridge(&self, x: f32) -> f32 {
        let (mut lo, mut hi) = (self.j.shoulder.y - 2.0 * self.b.k, self.nape + 2.0 * self.b.k);
        for _ in 0..18 { let m = (lo + hi) * 0.5; if self.wide.at(m) > x.abs() { lo = m } else { hi = m } }
        (lo + hi) * 0.5
    }
    /// A way over a shoulder, so far to the side before, on top and behind: from a height on the chest over the ridge to a height on the back, so far off the skin.
    pub fn over(&self, side: usize, x: [f32; 3], from: f32, to: f32, f: Fit, off: f32) -> Vec<Vec3> {
        let w = way(side);
        let top = self.ridge(x[1]);
        let mut v = vec![];
        for (i, n) in [(0usize, from), (2, to)] {
            let mut h: Vec<Vec3> = [0.0f32, 0.34, 0.66, 0.90].iter().map(|t| {
                let y = lerp(n, top - 0.5 * self.b.k, *t);
                let q = lerp(x[i], x[1], ease(0.0, 1.0, *t));
                self.trunk_off(self.round_to(q * w, y, i == 2), y, f, lerp(-0.14 * self.b.k, off, ease(0.0, 0.5, *t)))
            }).collect();
            if i == 2 { h.reverse(); } else { h.push(v3(x[1] * w, top + off * 0.9, self.mid.at(top) * 0.8)); }
            v.extend(h);
        }
        v
    }
    /// How far round it is to what is so far before or behind the middle, on their right side.
    fn flank(&self, y: f32, z: f32) -> f32 {
        let (mut lo, mut hi) = if z < self.mid.at(y) { (0.05f32, PI * 0.5) } else { (PI - 0.05, PI * 0.5) };
        for _ in 0..16 { let m = (lo + hi) * 0.5; let q = self.trunk(m, y, CLOSE).z; if (q < z) == (z < self.mid.at(y)) { lo = m } else { hi = m } }
        (lo + hi) * 0.5
    }
    /// How deep in the shade a place on the trunk lies, 0..1, wherever the light comes from: under a bust, in the folds where a thigh begins, along the spine, under a seat. Two tones of light
    /// do not say what is round and what is hollow where all of it is lit; whoever paints a skin, or something that lies close on it, has to.
    pub fn shade(&self, a: f32, y: f32) -> f32 {
        let (b, k) = (&self.b, self.b.k);
        let front = a.cos();
        let x = self.trunk(a, y, SKIN).x.abs();
        let mut d: f32 = 0.0;
        if front > 0.0 {
            let f = ease(0.0, 0.25, front);
            if b.bust > 0.5 {
                let (r, c) = (b.chest * 0.50, b.chest * 0.47);
                let u = ((x - c) / r).clamp(-1.0, 1.0);
                let edge = self.bust_y - r * 0.90 * (1.0 - u * u).sqrt();
                let much = (b.bust / (4.0 * k)).min(1.3);
                d += 0.62 * much * f * bell((y - edge) / if y > edge { 2.3 * k } else { 1.1 * k }) * ease(1.0, 0.70, u.abs());
                d += 0.34 * much * f * bell(x / (1.5 * k)) * bell((y - self.bust_y - 0.5 * k) / (4.0 * k));
            }
            // from the edge of the ribs down beside the belly, and the fold over each thigh
            let side = b.waist * 0.60;
            d += (0.14 + 0.20 * b.strong) * b.grow * f * bell((x - side) / (1.3 * k)) * ease(self.hip_y + 6.0 * k, b.waist_y - 3.0 * k, y) * ease(self.bust_y - 7.0 * k, b.waist_y + 2.0 * k, y);
            let t = ((y - self.split) / (10.5 * k)).clamp(0.0, 1.0);
            let fold = lerp(1.2 * k, b.hip * 0.88, t.powf(0.80));
            d += 0.40 * b.grow * bell((x - fold) / (1.5 * k)) * ease(1.0, 0.75, t) * ease(self.split - 1.0 * k, self.split + 0.5 * k, y);
        } else {
            let f = ease(0.0, 0.25, -front);
            d += 0.34 * f * bell(x / (1.3 * k)) * ease(self.hip_y + 9.0 * k, b.waist_y, y) * ease(b.top - 1.0 * k, self.pit + 1.0 * k, y);
            // the seat: between, and under each of it
            let c = b.hip * 0.46;
            let u = ((x - c) / (b.hip * 0.48)).clamp(-1.0, 1.0);
            let edge = self.split + 2.2 * k - 2.4 * k * (1.0 - u * u).sqrt();
            let much = (b.seat / (2.6 * k)).clamp(0.0, 1.3);
            d += 0.62 * much * f * bell((y - edge) / if y > edge { 2.6 * k } else { 1.2 * k }) * ease(1.0, 0.72, u.abs());
            d += 0.50 * much * f * bell(x / (1.5 * k)) * ease(self.split + 13.0 * k, self.split + 6.0 * k, y);
            // and the lower edge of a shoulder blade
            let w = ((x - b.chest * 0.52) / (5.0 * k)).clamp(-1.0, 1.0);
            d += 0.16 * f * b.grow * bell((y - self.pit + 3.6 * k - 1.6 * k * w * w) / (1.3 * k)) * ease(1.0, 0.5, w.abs());
        }
        d.min(1.0)
    }
    /// The same on a leg: inside, high up, under the seat, behind a knee.
    pub fn leg_shade(&self, u: f32, y: f32) -> f32 {
        let k = self.b.k;
        let t = Self::leg_turn(u);
        let (s, c) = t.sin_cos();
        let inner = ease(0.35, -0.55, s);
        let mut d = 0.46 * inner * ease(self.split - 20.0 * k, self.split + 1.0 * k, y);
        d += 0.34 * ease(-0.2, -0.8, c) * bell((y - self.split + 1.6 * k) / (1.6 * k));
        d += 0.24 * ease(-0.4, -0.95, c) * bell((y - self.j.knee.y - 0.5 * k) / (3.2 * k));
        d += 0.12 * inner * bell((y - self.j.knee.y + 3.0 * k) / (4.0 * k));
        d.min(1.0)
    }
    pub fn trunk_hold(&self, p: Vec3) -> Hold {
        let (n, j, k) = (&self.n, &self.j, self.b.k);
        let (y, ax, s) = (p.y, p.x.abs(), if p.x < 0.0 { 0 } else { 1 });
        if y > self.b.top + 0.5 * k {
            // the neck: from the shoulders to the head
            let t = ease(self.b.top, self.b.chin - 1.0 * k, y);
            let u = ease(self.b.chin - 2.5 * k, self.b.chin + 3.0 * k, y);
            let side = ease(self.b.neck * 1.1, self.b.neck * 2.0, ax) * (1.0 - t);
            return Hold::many(&[(n.chest, (1.0 - t) * (1.0 - side * 0.35)), (n.clav[s], (1.0 - t) * side * 0.35), (n.neck, t * (1.0 - u)), (n.head, t * u)]);
        }
        let up = ease(j.spine.y - 1.0 * k, j.chest.y + 3.0 * k, y);
        let mid = ease(j.pelvis.y - 1.0 * k, j.spine.y + 3.0 * k, y);
        let mut v = vec![(n.pelvis, 1.0 - mid), (n.spine, mid * (1.0 - up)), (n.chest, mid * up)];
        // the shoulders go with the collarbones, as far as they shrug
        let c = ease(self.pit - 1.0 * k, j.shoulder.y, y) * ease(self.b.shoulder * 0.34, self.b.shoulder * 0.86, ax) * 0.55;
        // and the lower end of it with the legs
        let t = self.hip_share(y) * ease(0.0, self.b.hip * 0.40, ax);
        v.iter_mut().for_each(|q| q.1 *= (1.0 - c) * (1.0 - t));
        v.extend([(n.clav[s], c), (n.thigh[s], t)]);
        Hold::many(&v)
    }
    /// How much of what is at that height goes with a thigh.
    fn hip_share(&self, y: f32) -> f32 {
        let h = self.j.hip.y;
        ease(h + 9.5 * self.b.k, h - 9.0 * self.b.k, y)
    }

    // ------------------------------------------------------------------------------------------ an arm
    /// How long an arm is from the joint to the wrist, and to the elbow.
    pub fn reach(&self) -> (f32, f32) {
        ((self.j.shoulder - self.j.wrist).length(), (self.j.shoulder - self.j.elbow).length())
    }
    /// The way an arm goes, and the side of it that is turned away from the body.
    pub fn arm_axes(&self, side: usize) -> (Vec3, Vec3) {
        let w = way(side);
        (v3(w * OUT.sin(), -OUT.cos(), 0.0), v3(w * OUT.cos(), OUT.sin(), 0.0))
    }
    pub fn joint(&self, side: usize) -> Vec3 {
        if side == 0 { across(self.j.shoulder) } else { self.j.shoulder }
    }
    /// From here on it is as round as an arm.
    pub fn arm_from(&self) -> f32 {
        9.4 * self.b.k
    }
    /// An arm by itself: `a` how far round it is from its outer side by way of the front, `s` how far along it, centimetres from the joint; `off` how far out.
    fn tube(&self, side: usize, a: f32, s: f32, off: f32) -> Vec3 {
        let (d, out) = self.arm_axes(side);
        let (sn, c) = a.sin_cos();
        let r = if c >= 0.0 { self.arm[0].at(s) } else { self.arm[1].at(s) } + off;
        let z = if sn >= 0.0 { self.arm[2].at(s) } else { self.arm[3].at(s) } + off;
        // (an arm sits a little behind the middle of the shoulder, the elbow further back than that, and the forearm comes forward)
        let (w, e) = self.reach();
        let bow = (lerp(0.55, 0.75, ease(0.0, e, s)) - 1.15 * ease(e, w, s)) * self.b.k;
        // (and the forearm lies a little out)
        let lean = 0.35 * self.b.k * bell((s - lerp(e, w, 0.25)) / (0.5 * (w - e)));
        self.joint(side) + d * s + out * (r * c + lean) + v3(0.0, 0.0, bow - z * sn)
    }
    /// How far an arm goes outwards, inwards, forwards and back, so many centimetres from the joint.
    pub fn arm_at(&self, s: f32) -> [f32; 4] {
        let s = s.max(self.arm_from());
        std::array::from_fn(|i| self.arm[i].at(s))
    }
    /// The ring on the trunk that an arm begins with: its upper and lower end, and how far it goes forwards and back from where.
    fn hole(&self, off: f32) -> (f32, f32, f32, f32, f32) {
        let k = self.b.k;
        let (f, r) = self.deep_at(self.j.shoulder.y - 3.0 * k);
        let m = 0.9 * k;
        (self.b.top - 1.25 * k + off * 0.6, self.pit - 0.2 * k - off * 1.1, (m - f) * 0.68 + off, (r - m) * 0.68 + off, m)
    }
    fn root(&self, side: usize, a: f32, f: Fit, off: f32) -> (Vec3, Vec3) {
        let k = self.b.k;
        let (hi, lo, fo, ba, m) = self.hole(off);
        let (sn, c) = a.sin_cos();
        let y = (hi + lo) * 0.5 + (hi - lo) * 0.5 * c;
        let z = m - if sn >= 0.0 { fo } else { ba } * sn * (1.0 - 0.10 * ease(0.2, 1.0, -c));
        let yy = y.min(self.b.top - 0.6 * k);
        let b = self.flank(yy, z);
        let p = self.trunk_off(b, yy, f, off) + v3(0.0, y - yy, 0.0);
        let n = self.trunk_way(b, yy, f);
        let w = way(side);
        (v3(p.x * w, p.y, p.z), v3(n.x * w, n.y, n.z))
    }
    /// Which way the trunk looks there.
    pub fn root_way(&self, side: usize, a: f32, f: Fit) -> Vec3 {
        self.root(side, a, f, 0.0).1
    }
    /// How far the trunk is taken in where an arm covers it, centimetres on somebody of the usual size: or the one would show through the other.
    pub fn sunk(&self, p: Vec3, y: f32, a: f32) -> f32 {
        let (hi, lo, fo, ba, m) = self.hole(0.0);
        let v = (y - (hi + lo) * 0.5) / ((hi - lo) * 0.5);
        let u = (p.z - m) / if p.z < m { fo } else { ba };
        if a.sin().abs() < 0.5 { 0.0 } else { 2.6 * ease(0.98, 0.45, (v * v + u * u).sqrt()) }
    }
    /// Which way something looks that lies there, over a shoulder or on the slope before it or behind it: without a jump anywhere on the way from the one to the other.
    pub fn lies(&self, q: Vec3, w: f32) -> Vec3 {
        let (k, x) = (self.b.k, q.x.abs());
        let d = 0.5 * k;
        let top = v3(w * (self.ridge(x - d) - self.ridge(x + d)) / (2.0 * d), 1.0, 0.0).normalize();
        let y = q.y.min(self.ridge(x) - 1.6 * k);
        let (f, b) = self.deep_at(y);
        let t = (q.z - (f + b) * 0.5) / ((b - f) * 0.5).max(0.1);
        let n = self.trunk_way(self.round_to(x * w, y, t > 0.0), y, CLOSE);
        top.lerp(n, ease(0.10, 0.90, t.abs()).max(ease(self.ridge(x) - 1.5 * k, self.ridge(x) - 3.5 * k, q.y))).normalize_or(Vec3::Y)
    }
    /// How near a place on the trunk is to the ring an arm begins with: one on it, less inside of it.
    pub fn hole_at(&self, p: Vec3, y: f32, off: f32) -> f32 {
        let (hi, lo, fo, ba, m) = self.hole(off);
        let v = (y - (hi + lo) * 0.5) / ((hi - lo) * 0.5);
        let u = (p.z - m) / if p.z < m { fo } else { ba };
        if p.x.abs() < self.b.shoulder * 0.40 { 9.0 } else { (v * v + u * u).sqrt() - 1.0 }
    }
    /// An arm with what joins it to the trunk. `t`: nought on the trunk, one where it is an arm, and from there on so many centimetres along: see [`Body::arm_t`].
    pub fn arm(&self, side: usize, a: f32, t: f32, f: Fit, off: f32) -> Vec3 {
        let from = self.arm_from();
        if t >= 1.0 { return self.tube(side, a, from + (t - 1.0), off); }
        let (p0, n0) = self.root(side, a, f, off - 0.05);
        let p1 = self.tube(side, a, from, off);
        // it leaves the trunk the way the trunk goes there, outwards, and arrives the way an arm goes; and it takes its time about it, above: that is the round of a shoulder
        let x = v3(way(side), -0.18, 0.0);
        let c = ease(-0.7, 0.9, a.cos());
        let far = (p1 - p0).length();
        let t0 = (x - n0 * x.dot(n0)).normalize_or_zero() * far * lerp(0.55, 1.22, c);
        let t1 = (self.tube(side, a, from + 0.5, off) - p1).normalize_or_zero() * far * lerp(0.85, 1.08, c);
        let (t2, t3) = (t * t, t * t * t);
        p0 * (2.0 * t3 - 3.0 * t2 + 1.0) + t0 * (t3 - 2.0 * t2 + t) + p1 * (3.0 * t2 - 2.0 * t3) + t1 * (t3 - t2)
    }
    /// Which way an arm looks at a place.
    pub fn arm_way(&self, side: usize, a: f32, t: f32, f: Fit, off: f32) -> Vec3 {
        let e = if t < 1.0 { 0.05 } else { 0.4 };
        let u = self.arm(side, a + 0.06, t, f, off) - self.arm(side, a - 0.06, t, f, off);
        let v = self.arm(side, a, t + e, f, off) - self.arm(side, a, (t - e).max(0.0), f, off);
        v.cross(u).normalize_or(self.arm_axes(side).1) * way(side)
    }
    /// How far along something is that is so many centimetres from the joint, as `arm` counts it.
    pub fn arm_t(&self, s: f32) -> f32 {
        let f = self.arm_from();
        if s >= f { 1.0 + s - f } else { (s / f).max(0.0) }
    }
    pub fn arm_hold(&self, side: usize, a: f32, t: f32, p: Vec3) -> Hold {
        let n = &self.n;
        if t < 1.0 {
            // from the trunk's own hold over to the arm's: sooner in the pit, where there is less of it
            let w = ease5(-0.10, lerp(0.72, 1.0, ease(-1.0, 0.6, a.cos())), t);
            return self.trunk_hold(p).mix(&Hold::many(&[(n.uarm[side], 1.0)]), w);
        }
        let s = self.arm_from() + t - 1.0;
        let (w, e) = self.reach();
        let k = self.b.k;
        let el = ease(e - 3.8 * k, e + 3.8 * k, s);
        let wr = ease(w - 2.6 * k, w + 1.6 * k, s);
        Hold::many(&[(n.uarm[side], 1.0 - el), (n.farm[side], el * (1.0 - wr)), (n.hand[side], el * wr)])
    }

    // ------------------------------------------------------------------------------------------ a leg
    /// Half as wide as a leg is at a height, how far it goes forwards and back, and where its middle is.
    pub fn leg_at(&self, y: f32) -> (f32, f32, f32, Vec3) {
        (self.leg[0].at(y), self.leg[1].at(y), self.leg[2].at(y), v3(self.leg[3].at(y), y, 0.0))
    }
    /// How far round a leg it is from straight before, radians, for a place on its way round.
    pub fn leg_turn(u: f32) -> f32 {
        (if u < SHARE { lerp(-50.0, 230.0, u / SHARE) } else { lerp(230.0, 310.0, (u - SHARE) / (1.0 - SHARE)) }).to_radians()
    }
    /// A leg. `u`: how far round it, 0..1: from the front of it between the legs, by the outside, to the back and through between them again; `y` how high; `off` how far out.
    pub fn leg(&self, side: usize, u: f32, y: f32, f: Fit, off: f32) -> Vec3 {
        let u = u.rem_euclid(1.0);
        let (w, fr, bk, m) = self.leg_at(y);
        let w_ = way(side);
        // where it is a leg: round about its middle. It is widest a little before that at the thigh and behind it at the calf, where the flesh is
        let (s, c) = Self::leg_turn(u).sin_cos();
        let z0 = (bk - fr) * 0.5;
        let half = (bk + fr) * 0.5 + off;
        let e = 2.0 / 2.12;
        let q = m + v3(spow(s, e) * (w + off), 0.0, z0 - spow(c, e) * half);
        let t = ease(self.split, self.split - ROUND * self.b.k, y);
        if t >= 1.0 { return v3(q.x * w_, q.y, q.z); }
        // where it is still half of the hips: round the outside of them, and straight through in between
        let p = if u < SHARE { self.trunk_off(PI * (u / SHARE), y, f, off) } else {
            let v = (u - SHARE) / (1.0 - SHARE);
            let (b, a) = (self.trunk_off(PI, y, f, off), self.trunk_off(0.0, y, f, off));
            v3(0.0, y, lerp(b.z, a.z, v))
        };
        let mut r = p.lerp(q, t);
        // (neither leg goes over into the other's half)
        r.x = r.x.max(0.0);
        v3(r.x * w_, r.y, r.z)
    }
    pub fn leg_way(&self, side: usize, u: f32, y: f32, f: Fit, off: f32) -> Vec3 {
        let d = 0.5 * self.b.k;
        let v = self.leg(side, u + 0.01, y, f, off) - self.leg(side, u - 0.01, y, f, off);
        let h = self.leg(side, u, y + d, f, off) - self.leg(side, u, y - d, f, off);
        h.cross(v).normalize_or(v3(way(side), 0.0, 0.0)) * way(side)
    }
    pub fn leg_hold(&self, side: usize, p: Vec3) -> Hold {
        let (n, j, k) = (&self.n, &self.j, self.b.k);
        let t = self.hip_share(p.y);
        let high = ease(j.hip.y - 9.0 * k, self.split, p.y);
        // (as the trunk has it where they meet)
        let t = lerp(1.0, t, high) * lerp(1.0, ease(0.0, self.b.hip * 0.40, p.x.abs()), high);
        let kn = ease(j.knee.y + 5.2 * k, j.knee.y - 5.2 * k, p.y);
        let an = ease(j.ankle.y + 4.0 * k, j.ankle.y - 1.5 * k, p.y);
        Hold::many(&[(n.pelvis, 1.0 - t), (n.thigh[side], t * (1.0 - kn)), (n.shin[side], t * kn * (1.0 - an)), (n.foot[side], t * kn * an)])
    }
    /// How high a leg is so far down it, 0 at the hip and 1 at the ankle.
    pub fn leg_y(&self, t: f32) -> f32 {
        if t < 0.5 { lerp(self.j.hip.y, self.j.knee.y, t * 2.0) } else { lerp(self.j.knee.y, self.j.ankle.y, t * 2.0 - 1.0) }
    }
}
