//! A whale's mouth without the whale: arches of bone, each smaller than the last, hide stretched between them, baleen hanging down at both sides, red light behind, and a tongue that lies out over
//! the sill like the tongue of a sleeping dog. From the palate hangs, by the neck and upside down, whoever receives here, and is courteous. (-7; runs it: a head)
//!
//! Whoever is set down before it stands with their back to it, and sees whoever stands in the gallery; what comes from behind them comes without a sound. Everything the tongue does is one shape that
//! goes over into another ([`Lie`]), and whoever lies on it lies on that shape ([`Rides`]).
//!
//! `in`: the lift from the Intake sets them down there. `out.0`: down the gullet at the side, to `hang`; they come out on their back, feet first. `in.1`: the same gullet the other way, head first, for
//! whoever has been fetched (`back`); `out.1`: over the sill again, on their feet, to the lift.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::stir;
use crate::kit::{across, Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::shapes::{along, curve};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI};

pub const MAKE: Make = Make {
    id: "receive",
    name: "the tongue",
    sort: Sort::Station,
    room: [6.4, 5.4, 5.4],
    options: &[
        Choice { id: "lay", name: "Lay down", about: "They lie down on it. It does the rest.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "walk", name: "Walk in", about: "On their own feet, as long as they go.", takes: takes::BODY },
        Choice { id: "floor", name: "By the floor", about: "For whoever is too heavy to be asked: a chain round the ankles.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "back", name: "Back", about: "The number is crossed out. The only refund in the house.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.0],
};

// ------------------------------------------------------------------------------------------------ the tongue

/// So many pieces, from the root to the tip.
const N: usize = 15;
const SEGS: [&str; N] = ["lick0", "lick1", "lick2", "lick3", "lick4", "lick5", "lick6", "lick7", "lick8", "lick9", "lick10", "lick11", "lick12", "lick13", "lick14"];
/// How it lies: points on it, from its root in the throat to its tip.
type Lie = [Vec3; 6];
const fn pt(y: f32, z: f32) -> Vec3 {
    Vec3::new(0.0, y, z)
}
/// Asleep, over the sill, its tip on the step.
const REST: Lie = [pt(0.84, 1.12), pt(0.74, 0.30), pt(0.66, -0.60), pt(0.57, -1.35), pt(0.30, -2.02), pt(0.13, -2.66)];
/// Out over the floor, as flat as a carpet: to the heels of whoever stands there.
const OUT: Lie = [pt(0.84, 1.12), pt(0.72, 0.12), pt(0.62, -0.92), pt(0.47, -1.78), pt(0.20, -2.52), pt(0.13, -3.16)];
/// Under their heels, and up.
const UNDER: Lie = [pt(0.84, 1.12), pt(0.72, 0.05), pt(0.68, -1.00), pt(0.70, -1.90), pt(0.44, -2.75), pt(0.34, -3.42)];
/// It rises before whoever sits on it, and leans over them; and lays them down its own throat.
const OVER: Lie = [pt(0.78, 1.14), pt(0.76, 0.74), pt(0.72, 0.30), pt(0.86, -0.22), pt(1.42, -0.52), pt(2.02, -0.42)];
const DOWN: Lie = [pt(0.70, 1.20), pt(0.74, 0.96), pt(0.86, 0.66), pt(1.22, 0.38), pt(1.62, 0.44), pt(1.76, 0.82)];
/// With somebody on it who sits at that z: it bears them up behind the back.
fn cradle(z: f32) -> Lie {
    let back = (z + 0.60).min(0.92);
    [pt(0.86, 1.14), pt(0.82 + 0.10 * (z + 0.6).clamp(0.0, 0.8), (z + 1.25).clamp(back + 0.10, 1.04)), pt(1.08, back), pt(0.70, z + 0.10), pt(0.64 - 0.10 * ((-z - 1.6) / 0.9).clamp(0.0, 1.0), z - 0.52), pt(0.58 - 0.24 * ((-z - 1.4) / 1.0).clamp(0.0, 1.0), z - 1.12)]
}
fn line(q: &Lie) -> Vec<Vec3> {
    curve(q, 5)
}
/// Where the i-th piece of it is then, and how far it is tipped and turned, in degrees.
fn piece(l: &[Vec3], long: f32, i: usize) -> (Vec3, f32, f32) {
    let (at, d) = along(l, long * (i as f32 + 0.5) / N as f32);
    (at, d.y.clamp(-1.0, 1.0).asin().to_degrees(), (-d.x).atan2(-d.z.min(-1e-4)).to_degrees())
}
fn length(l: &[Vec3]) -> f32 {
    l.windows(2).map(|w| (w[1] - w[0]).length()).sum()
}
/// How high its upper side is there; where it lies over itself, the part nearer the tip is meant.
fn upon(l: &[Vec3], z: f32) -> f32 {
    for w in l.windows(2).rev() {
        let (a, b) = (w[0].z.min(w[1].z), w[0].z.max(w[1].z));
        if (a..=b).contains(&z) && b - a > 1e-4 { return w[0].y + (w[1].y - w[0].y) * (z - w[0].z) / (w[1].z - w[0].z) + 0.085; }
    }
    l.iter().min_by(|a, b| (a.z - z).abs().total_cmp(&(b.z - z).abs())).map_or(0.7, |v| v.y) + 0.085
}

// ------------------------------------------------------------------------------------------------ what it is made of

/// One arch: which one, and how far up it goes on the +x side, 0 at its foot .. 1 at the palate.
fn arch(i: f32, a: f32) -> Vec3 {
    let q = i / 6.0;
    let (z, w, h) = (-1.55 + 2.30 * q, 2.75 - 1.42 * q, 5.0 - 2.25 * q);
    let (sn, c) = (a * FRAC_PI_2).sin_cos();
    Vec3::new(w * c.max(0.0).powf(0.6), h * sn.max(0.0).powf(0.9), z - 0.35 * a)
}
/// The rings of the gullet: where the middle of each is, which way it goes there, and how wide it is. The second and third are the crop, where everybody is turned round.
const RINGS: [(P3, P3, f32); 8] = [
    ([0.0, 1.14, 1.00], [0.0, 0.0, 1.0], 0.60), ([-0.05, 1.10, 1.38], [-0.25, 0.0, 1.0], 0.76), ([-0.38, 1.08, 1.64], [-0.85, 0.0, 0.5], 0.80), ([-0.92, 1.08, 1.62], [-1.0, 0.0, 0.0], 0.68),
    ([-1.42, 1.08, 1.60], [-1.0, 0.0, 0.0], 0.60), ([-1.92, 1.08, 1.60], [-1.0, 0.0, 0.0], 0.58), ([-2.42, 1.08, 1.60], [-1.0, 0.0, 0.0], 0.57), ([-2.90, 1.08, 1.60], [-1.0, 0.0, 0.0], 0.58),
];
const RING: [&str; 8] = ["ring.a", "ring.b", "ring.c", "ring.d", "ring.e", "ring.f", "ring.g", "ring.h"];
const BULBS: [&str; 5] = ["bulb0", "bulb1", "bulb2", "bulb3", "bulb4"];
/// Baleen: four curtains to a side.
const BALEEN: [&str; 8] = ["baleen.l0", "baleen.l1", "baleen.l2", "baleen.l3", "baleen.r0", "baleen.r1", "baleen.r2", "baleen.r3"];
/// Where the stamp is inked.
const PAD: P3 = [-1.52, 0.86, -0.72];
/// Where they stand when they come, and go.
const DOOR: P3 = [0.0, 0.10, -3.30];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let (bone, hide, flesh, brass) = if black { (S::BLACK_IRON, S::RUBBER, S::SINEW_DARK, S::STEEL) } else { (S::BONE, S::HIDE, S::SINEW, S::BRASS) };
    let (bulb, warm) = if black { (S::LAMP_COLD, [0.45, 0.62, 0.80]) } else { (S::LAMP_AMBER, [0.62, 0.42, 0.20]) };
    idle::build(k);
    // ---- the step before it, a tray under the tongue, and a sill
    k.stand([0.0, 0.0, -0.30], [2.7, 0.16, 3.6], S::PLATE_DARK).band(F::Sides, 0.0, 0.05, S::HAZARD);
    k.stand([0.0, 0.16, -0.20], [2.2, 0.05, 3.1], S::OIL);
    k.taper([0.0, 0.16, -1.46], [1.9, 0.62], [0.0, 0.40, -1.36], [1.5, 0.30], S::BLACK_IRON).band(F::Front, 0.0, 0.04, brass);
    k.block([0.0, 0.0, -0.2], [2.7, 0.6, 3.2]);
    // ---- arches, and the hide between them. It has been mended; here and there it has not
    for i in 0..7 {
        let (r0, r1, n) = if i == 0 { (0.26, 0.13, 8) } else { (0.145 - 0.008 * i as f32, 0.065, 6) };
        k.both(|k| {
            let pts: Vec<(Vec3, f32)> = (0..10).map(|j| { let a = j as f32 / 9.0; let knob = if j == 0 { 1.25 } else if j == 1 { 0.9 } else { 1.0 }; (arch(i as f32, a), (r0 + (r1 - r0) * a) * knob) }).collect();
            k.gut(&pts, n, bone);
        });
    }
    for x in [-1.0f32, 1.0] {
        for i in 0..6 {
            for j in 0..6 {
                let (a, b) = (0.10 + 0.125 * j as f32, 0.10 + 0.125 * (j + 1) as f32);
                // (torn: the outer ones most)
                if k.dice.chance(if i == 0 { 0.72 } else { 0.10 + 0.05 * s.variant as f32 }) { continue; }
                let at = |i: f32, a: f32| { let v = arch(i, a); Vec3::new(v.x * x * 0.985, v.y, v.z) };
                let (p0, p1, p2, p3) = (at(i as f32, b), at(i as f32, a), at(i as f32 + 1.0, a), at(i as f32 + 1.0, b));
                // (it hangs in a little between them)
                let mid = (p0 + p1 + p2 + p3) / 4.0 + Vec3::new(-x * 0.14, 0.0, 0.0);
                for (u, v) in [(p0, p1), (p1, p2), (p2, p3), (p3, p0)] { k.quad([u, v, mid, mid], None, hide); }
            }
        }
    }
    // ---- the palate: a ridge of vertebrae, and folds across it
    k.spine(&[[0.0, 5.06, -1.92], [0.0, 4.62, -1.0], [0.0, 3.92, -0.20], [0.0, 3.30, 0.42], [0.0, 2.92, 0.86]], [0.0, 1.0, 0.25], 0.44, 0.28, bone);
    for i in 0..9 {
        let q = 0.4 + i as f32 * 0.62;
        let a = |a: f32, x: f32| { let v = arch(q, a); Vec3::new(v.x * x, v.y - 0.03, v.z) };
        k.gut(&[(a(0.80, -1.0), 0.02), (a(0.90, -1.0) + Vec3::NEG_Y * 0.05, 0.055), (a(0.99, 0.0) + Vec3::NEG_Y * 0.10, 0.075), (a(0.90, 1.0) + Vec3::NEG_Y * 0.05, 0.055), (a(0.80, 1.0), 0.02)], 5, flesh);
    }
    // ---- the lower jaw, worn down: teeth that have only ever been held on to
    k.both(|k| {
        k.gut(&[(Vec3::new(1.36, 0.92, 0.98), 0.17), (Vec3::new(1.30, 0.60, 0.40), 0.13), (Vec3::new(1.20, 0.46, -0.40), 0.115), (Vec3::new(1.06, 0.40, -1.10), 0.11), (Vec3::new(0.90, 0.36, -1.62), 0.12), (Vec3::new(0.76, 0.30, -1.86), 0.09)], 8, bone);
        k.gut(&[(Vec3::new(1.34, 0.86, 0.96), 0.10), (Vec3::new(1.52, 1.10, 0.90), 0.07), (arch(6.0, 0.34), 0.09)], 6, bone);
        for (x, z) in [(1.22f32, 0.30f32), (1.14, -0.30), (1.03, -0.95), (0.88, -1.58)] { k.gut(&[(Vec3::new(x + 0.10, 0.02, z), 0.09), (Vec3::new(x + 0.03, 0.20, z), 0.055), (Vec3::new(x, 0.38, z), 0.07)], 6, bone); }
        for i in 0..8 {
            let u = i as f32 / 7.0;
            let (x, y, z) = (0.86 + 0.32 * u, 0.44 + 0.12 * u * u, -1.66 + 1.62 * u);
            let l = k.dice.range(0.10, 0.17);
            if !k.dice.chance(0.14) { k.lathe([x, y - 0.03, z], [-0.10, 1.0, 0.0], &[[0.055, 0.0], [0.062, 0.05], [0.050, l], [0.028, l + 0.028]], 6, if i % 5 == 3 && !black { S::BRASS } else { S::SHELL.lit(if black { 0.45 } else { 0.85 }) }); }
        }
        // something to hold on to, for whoever walks in by themselves
        for z in [-2.28f32, -1.72] { k.tube([0.88, 0.0, z], [0.88, 0.98 + (z + 2.28) * 0.25, z], 0.022, 6, brass); k.tube([0.88, 0.0, z], [0.88, 0.03, z], 0.06, 8, brass); }
        k.pipe(&[[0.88, 0.90, -2.42], [0.88, 0.98, -2.32], [0.88, 1.14, -1.66], [0.92, 1.16, -1.50], [0.98, 0.92, -1.42], [1.00, 0.52, -1.40]], 0.024, 6, brass);
    });
    // ---- the tongue: a groove down the middle, treads on it, and along both edges what the tongue of a cat has: one can go in along it, and not out
    let (l, r) = (line(&REST), length(&line(&REST)));
    for (i, n) in SEGS.iter().enumerate() {
        let (at, tip, _) = piece(&l, r, i);
        let u = i as f32 / (N - 1) as f32;
        let w = (1.16 + 0.26 * (u * PI).sin()) * if i + 1 == N { 0.56 } else if i + 2 == N { 0.80 } else { 1.0 };
        let thick = 0.17 - 0.05 * u;
        k.part(n, at.into(), |k| k.turned([0.0; 3], [tip, 0.0, 0.0], |k| {
            k.loft(&[([-w * 0.50, -0.02, 0.0], [0.14, 0.05], 2.4), ([-w * 0.40, 0.015, 0.0], [0.31, thick * 0.8], 2.6), ([-w * 0.20, 0.03, 0.0], [0.36, thick], 2.6), ([0.0, -0.012, 0.0], [0.37, thick], 2.6), ([w * 0.20, 0.03, 0.0], [0.36, thick], 2.6), ([w * 0.40, 0.015, 0.0], [0.31, thick * 0.8], 2.6), ([w * 0.50, -0.02, 0.0], [0.14, 0.05], 2.4)], [1.0, 0.0, 0.0], 8, flesh);
            if i > 0 && i + 2 < N { for x in [-0.21f32, 0.21] { k.cube([x * w, 0.085 + 0.0 * u, 0.0], [w * 0.28, 0.020, 0.13], S::STEEL.weave(crate::paint::Weave::Tread)); } }
            for x in [-1.0f32, 1.0] { for q in 0..2 { let x = x * w * (0.37 + 0.07 * q as f32); k.cone([x, 0.05 - 0.02 * q as f32, -0.04 + 0.10 * q as f32], [x * 0.98, 0.115 - 0.02 * q as f32, 0.05 + 0.10 * q as f32], 0.020, 0.004, 4, bone); } }
            if i + 1 == N { k.gut(&[(Vec3::new(-0.24, 0.0, -0.06), 0.045), (Vec3::new(-0.12, 0.02, -0.17), 0.055), (Vec3::new(0.0, 0.01, -0.13), 0.045), (Vec3::new(0.12, 0.02, -0.17), 0.055), (Vec3::new(0.24, 0.0, -0.06), 0.045)], 6, flesh); }
        }));
    }
    k.gut(&[(Vec3::new(0.0, 0.30, -0.70), 0.05), (Vec3::new(0.0, 0.42, -0.20), 0.10), (Vec3::new(0.0, 0.58, 0.50), 0.20), (Vec3::new(0.0, 0.72, 1.10), 0.30)], 8, flesh);
    // ---- baleen: it parts, and brushes over whoever goes by
    for (i, n) in BALEEN.iter().enumerate() {
        let (x, q) = (if i < 4 { -1.0f32 } else { 1.0 }, (i % 4) as f32);
        let top = arch(0.9 + 1.25 * q, 0.70);
        k.part(n, [x * (top.x - 0.06), top.y - 0.06, top.z], |k| {
            k.gut(&[(Vec3::new(x * 0.06, 0.04, -0.24), 0.045), (Vec3::new(-x * 0.03, 0.0, 0.0), 0.055), (Vec3::new(x * 0.06, 0.04, 0.24), 0.045)], 6, bone);
            for j in 0..5 {
                let z = -0.22 + 0.11 * j as f32;
                let l = (1.62 - 0.24 * q) * k.dice.range(0.86, 1.08);
                let m = if (i + j) % 3 == 0 { S::BONE_RIBS.lit(if black { 0.35 } else { 0.85 }) } else { hide };
                k.sheet([x * 0.01, 0.0, z - 0.045], [0.0, 0.0, 0.095], [-x * 0.16, -l, 0.03], m);
                for f in 0..2 { let zz = z - 0.03 + 0.045 * f as f32; k.sheet([-x * 0.15, -l + 0.01, zz], [0.0, 0.0, 0.026], [-x * 0.04, -k.dice.clone().range(0.10, 0.24), 0.02], flesh); }
            }
        });
    }
    // ---- lamps along the palate: they run ahead of whoever goes in
    for (i, n) in BULBS.iter().enumerate() {
        let v = arch(0.55 + 1.15 * i as f32, 0.985);
        k.part(n, [0.30 * if i % 2 == 0 { 1.0 } else { -1.0 }, v.y - 0.20, v.z], |k| {
            k.tube([0.0, 0.20, 0.0], [0.0, 0.0, 0.0], 0.012, 4, S::RUBBER);
            k.lathe([0.0, 0.01, 0.0], [0.0, -1.0, 0.0], &[[0.035, 0.0], [0.040, 0.04], [0.060, 0.09], [0.050, 0.14], [0.02, 0.17]], 7, bulb);
            k.lamp([0.0, -0.22, 0.0], warm, 3.2);
        });
    }
    // ---- the gullet: rings of bone in a skin that has slits in it. One sees who goes down
    let red = if black { [1.0, 0.10, 0.05] } else { [1.0, 0.26, 0.07] };
    k.cube([0.0, 1.70, 2.36], [0.9, 0.12, 0.08], S::EMBER);
    k.stand([0.0, 0.0, 2.44], [1.3, 1.80, 0.20], S::PLATE_DARK);
    k.lamp([0.0, 1.55, 1.75], red, 3.6);
    k.lamp([-1.9, 1.15, 1.60], red.map(|c| c * 0.55), 2.4);
    for (i, (at, way, r)) in RINGS.into_iter().enumerate() {
        k.part(RING[i], at, |k| {
            let d = Vec3::from(way).normalize();
            let v = Bench::round(Vec3::ZERO, d, r, 12);
            let ring: Vec<(Vec3, f32)> = (0..=12).map(|j| (v[j % 12], 0.052 + 0.018 * (0.5 - 0.5 * (v[j % 12].y / r)))).collect();
            k.gut(&ring, 5, bone);
            // (what lies over it reaches nearly to the next)
            if let Some((next, way2, r2)) = RINGS.get(i + 1) {
                let (c, d2) = (Vec3::from(*next) - Vec3::from(at), Vec3::from(*way2).normalize());
                let w = Bench::round(c, d2, *r2, 12);
                for j in 0..12 {
                    let h = (j + 1) % 12;
                    // (open above and in front, so that light falls in)
                    if i == 0 && v[j].y > r * 0.3 { continue; }
                    k.quad([v[j] * 0.98, v[j].lerp(w[j], 0.70), v[h].lerp(w[h], 0.70), v[h] * 0.98], None, if j % 4 == 1 { flesh } else { hide });
                }
            }
            for j in [2usize, 5, 8] { let q = v[j]; k.gut(&[(q * 1.03, 0.020), (q * 1.10 + d * 0.10, 0.034), (q * 1.04 + d * 0.24, 0.012)], 4, S::SINEW_DARK); }
        });
        if i > 0 { for z in [-0.30f32, 0.30] { let q = across(Vec3::from(way)).0; let f = Vec3::from(at) + q * z * r * 1.6; k.gut(&[(Vec3::new(f.x, 0.0, f.z), 0.08), (Vec3::new(f.x, 0.16, f.z), 0.045), (Vec3::new(at[0], at[1] - r * 0.96, at[2]) + q * z * 0.8, 0.05)], 6, bone); } }
    }
    // ---- two long ribs with pads: they measure
    for (n, x) in [("cal.l", -1.0f32), ("cal.r", 1.0)] {
        k.part(n, [x * 1.10, 0.62, -0.22], |k| {
            k.tube([0.0, 0.0, -0.10], [0.0, 0.0, 0.10], 0.085, 8, S::IRON);
            k.gut(&[(Vec3::ZERO, 0.075), (Vec3::new(x * 0.34, 0.34, 0.0), 0.058), (Vec3::new(x * 0.44, 0.78, 0.0), 0.050), (Vec3::new(x * 0.26, 1.18, 0.0), 0.040), (Vec3::new(x * 0.02, 1.34, 0.0), 0.028)], 7, bone);
            k.gut(&[(Vec3::new(x * 0.05, 0.05, 0.05), 0.016), (Vec3::new(x * 0.32, 0.55, 0.075), 0.032), (Vec3::new(x * 0.24, 1.12, 0.05), 0.012)], 5, S::SINEW_DARK);
            k.lathe([x * 0.03, 1.33, 0.0], [-x, -0.25, 0.0], &[[0.03, 0.0], [0.085, 0.03], [0.085, 0.06]], 9, S::HIDE);
            for i in 0..6 { let u = i as f32 / 5.0; k.cube([x * (0.40 + 0.10 * (u * PI).sin()), 0.46 + 0.56 * u, -0.055], [0.055, 0.012, 0.01], brass); }
        });
    }
    // ---- a dial on a pole beside the sill: it knows what one weighs before anybody has said good evening
    let (dx, dz) = (1.96, -1.92);
    k.pipe(&[[dx, 0.0, dz + 0.20], [dx, 1.7, dz + 0.20], [dx, 2.30, dz + 0.16]], 0.045, 8, brass);
    k.tube([dx, 0.0, dz + 0.20], [dx, 0.05, dz + 0.20], 0.16, 10, brass);
    super::weigh::scale(k, "dial", [dx, 2.36, dz], 0.36, s.house);
    k.hose_still(&[[dx, 0.10, dz + 0.24], [dx - 0.3, 0.06, dz + 0.5], [1.4, 0.10, -0.9]], 0.035, S::HOSE);
    // ---- what it is, on enamel, from two chains
    k.cube([-1.78, 2.86, -1.98], [1.24, 0.30, 0.04], if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.05, 4.0) }).draw(F::Front, |t, _| { let c = if black { [214, 44, 28, 205] } else { [40, 28, 22, 255] }; t.write((t.w - 35) / 2, (t.h - 5) / 2, "RECEIVING", 1, c); });
    for x in [-2.30f32, -1.28] { k.beam([x, 3.0, -1.98], [x * 0.98, 3.62, -1.84], 0.018, 0.018, S::IRON); k.tube([x * 0.98, 3.60, -1.86], [x * 0.98, 3.66, -1.70], 0.03, 5, S::IRON); }
    k.gut(&[(Vec3::new(-2.36, 3.55, -1.72), 0.05), (Vec3::new(-1.80, 3.70, -1.76), 0.045), (Vec3::new(-1.14, 3.66, -1.72), 0.03)], 6, bone);
    // ---- its hand, with an ink pad on the jaw
    k.lathe([-1.58, 0.0, -0.30], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.17, 0.10], [0.12, 0.40], [0.18, 0.60]], 9, S::BLACK_IRON);
    let a = k.arm("stamp", [-1.58, 0.60, -0.30], [0.0, -60.0, 0.0], Size { upper: 0.98, fore: 0.90, heft: 0.150 }, if black { Look::Insect } else { Look::Bone }, Tool::Stamp(0.24));
    k.at_home(a, [0.20, 0.72, -0.62], [0.0, -1.0, -0.35]);
    k.gut(&[(Vec3::new(-1.30, 0.44, -0.70), 0.05), (Vec3::new(PAD[0], 0.62, PAD[2]), 0.04), (Vec3::new(PAD[0], 0.80, PAD[2]), 0.05)], 6, bone);
    k.stand([PAD[0], 0.80, PAD[2]], [0.26, 0.05, 0.20], S::IRON).inlay(F::Top, 0.03, S::HIDE.dyed(0x4A2C78, 0.9));
    // ---- the chain for whoever is too heavy to be asked, and what it takes hold with
    k.part("dog", [0.42, 0.98, 0.86], |k| {
        for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, 0.0, 0.02), 0.030), (Vec3::new(q * 0.10, -0.01, -0.06), 0.028), (Vec3::new(q * 0.105, -0.02, -0.17), 0.022), (Vec3::new(q * 0.03, -0.02, -0.24), 0.008)], 6, S::STEEL); }
        k.tube([0.0, -0.05, 0.02], [0.0, 0.05, 0.02], 0.035, 7, S::IRON);
    });
    let dog = k.now();
    let _ = dog;
    let b = k.bones.iter().position(|b| b.name == "dog").expect("it has just been made") as Id;
    k.tube([0.30, 1.30, 1.32], [0.62, 1.30, 1.32], 0.13, 9, S::IRON);
    k.chain("tow", (0, [0.45, 1.20, 1.28]), (b, [0.0, 0.0, 0.05]), 4.7, 0.042, S::STEEL);
    // ---- who receives here: by the neck from the palate, the wrong way up for everybody but themselves
    let top = [0.0, 3.34, 0.06];
    k.lathe([top[0], top[1] + 0.26, top[2]], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.17, 0.08], [0.15, 0.20], [0.09, 0.30]], 9, bone);
    let swing = k.bone("swing", top);
    let drop = k.on(swing, |k| k.bone("drop", [0.0, -0.62, 0.0]));
    k.on(drop, |k| {
        let up = k.bone_r("wrong.way", [0.0; 3], [0.0, 0.0, 180.0]);
        k.on(up, |k| { throat::throat_in(k, 0, [0.0; 3], true, s.house); });
        k.lathe([0.0, 0.14, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.080, 0.03], [0.060, 0.08], [0.045, 0.12]], 8, if black { S::HOSE } else { S::GULLET });
    });
    throat::gut(k, "stalk", (0, [top[0], top[1] - 0.02, top[2]], [0.0, -1.0, 0.0]), (drop, [0.0, 0.24, 0.0], [0.0, 1.0, 0.0]), 1.50, 0.052, 13, 0.4, if black { S::HOSE } else { S::GULLET });
    // ---- one has been sewn up with wire, and has been given two teeth of steel; in the other something has stayed behind
    if s.variant == 1 {
        for (x, z, y) in [(1.0f32, -1.1f32, 2.6f32), (-1.0, 0.2, 3.0)] {
            let q = |a: f32, b: f32| Vec3::new(x * (1.52 - 0.10 * (b / 0.9)), y + b, z + a);
            for i in 0..6 { let b = 0.16 * i as f32; k.beam((q(-0.10, b)).into(), (q(0.10, b + 0.08)).into(), 0.012, 0.012, S::STEEL); k.beam((q(0.10, b + 0.08)).into(), (q(-0.10, b + 0.16)).into(), 0.012, 0.012, S::STEEL); }
        }
        for x in [-1.34f32, 1.34] { k.cube([x, 1.05, -1.62], [0.12, 0.46, 0.13], S::PLATE_RUST); k.cube([x, 1.05, -1.62], [0.14, 0.05, 0.15], S::WEBBING); }
    }
    if s.variant == 2 {
        // (gloves, a ribbon, one shoe on a string: nobody goes back in there for it)
        for (x, y, z, m) in [(1.18f32, 2.05f32, -1.40f32, S::ENAMEL_RED), (-1.22, 2.30, -1.10, S::HOSE), (1.24, 1.80, -0.55, S::SHELL)] { k.sheet([x, y, z], [0.10, 0.0, 0.03], [0.02, -0.34, 0.0], m); }
        k.pipe(&[[-1.20, 2.62, -1.62], [-1.19, 2.20, -1.64], [-1.20, 1.96, -1.63]], 0.006, 4, S::HIDE);
        k.loft(&[([-1.20, 1.93, -1.71], [0.055, 0.05], 2.6), ([-1.20, 1.92, -1.63], [0.075, 0.06], 2.6), ([-1.20, 1.95, -1.55], [0.065, 0.10], 2.6)], [0.0, 0.0, 1.0], 7, S::PLATE_DARK);
    }
    k.socket("in", DOOR, [0.0, 0.0, 1.0]);
    k.socket("out.0", [-3.30, 0.90, 1.60], [-1.0, 0.0, 0.0]);
    k.socket("in.1", [-3.30, 0.90, 1.60], [1.0, 0.0, 0.0]);
    k.socket("out.1", DOOR, [0.0, 0.0, -1.0]);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// The tongue lies so: laid over whatever a score wants of it.
fn lies(rig: &Rig, p: &mut Pose, q: &Lie) {
    let (l, r) = (line(q), line(&REST));
    let (a, b) = (length(&l), length(&r));
    for (i, n) in SEGS.iter().enumerate() {
        let (x, y) = (piece(&l, a, i), piece(&r, b, i));
        let id = rig.bone(n);
        p.slide(id, x.0 - y.0);
        p.turn(id, Vec3::X, x.1 - y.1);
        p.turn(id, Vec3::Y, x.2);
    }
}
fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let (c, free) = (n.clock, idle(n));
    idle::knows(rig, p, n, [[-0.6, 0.8, -3.0], [0.6, 1.5, -1.8]]);
    throat::alive(rig, p, n, 0);
    idle::acts(rig, spec, p, n, "receive", 11.0, &|s, _| passes_time(s, rig));
    if n.t.is_none() { idle::notices(rig, spec, p, n, "receive", &|s| notices(s, rig)); }
    let near = since(n.clocks.near, 1.4, 2.4) * free;
    let eyes = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
    // ---- the tongue breathes; now and then the tip lifts, feels along the sill and lies down again; and to somebody who stands there it comes, across the floor
    let mut q = REST;
    let sigh = (c * 0.85 + s as f32).sin();
    let feels = { let x = (c + (s % 19) as f32).rem_euclid(17.0); since(x, 1.4, 1.0) * since(7.5 - x, 1.8, 0.1) } * free * (1.0 - near);
    let side = stir(c * 0.45, s ^ 3);
    for (k, v) in q.iter_mut().enumerate() {
        let u = k as f32 / 5.0;
        v.y += 0.012 * sigh * (1.0 - u) + feels * u * u * u * (0.24 + 0.14 * stir(c * 0.9, s ^ 5));
        v.x += feels * u * u * 0.38 * side;
        v.z += feels * u * 0.10 * stir(c * 0.6, s ^ 7);
    }
    if near > 0.0 {
        let to = Vec3::new(eyes.x.clamp(-0.9, 0.9), 0.0, (eyes.z + 0.62).clamp(-3.30, -2.5));
        let tip = 0.30 + 0.16 * stir(c * 0.8, s ^ 9);
        let reach: Lie = [REST[0], pt(0.72, 0.12), pt(0.62, -0.92), pt(0.46, -1.76) + Vec3::X * to.x * 0.18, pt(0.20, -2.42) + Vec3::X * to.x * 0.55, Vec3::new(to.x + 0.10 * stir(c * 0.7, s ^ 11), 0.13 + tip * since(n.clocks.near - 1.6, 0.8, 0.5), to.z)];
        for k in 0..6 { q[k] = q[k].lerp(reach[k], near); }
    }
    lies(rig, p, &q);
    // ---- the needle creeps; it says what one weighs who stands before it
    if n.t.is_none() { p.turn(rig.bone("dial"), Vec3::Z, -132.0); }
    p.turn(rig.bone("dial"), Vec3::Z, 3.0 + 3.0 * stir(c * 0.5, s ^ 13) + near * 96.0 + near * 3.0 * stir(c * 3.0, s ^ 14));
    // ---- the ribs embrace nobody; the curtains hang, and part a little
    let hug = { let x = (c + (s % 31) as f32).rem_euclid(26.0); since(x, 2.2, 1.0) * since(6.0 - x, 2.0, 0.1) } * free * (1.0 - near);
    p.turn(rig.bone("cal.l"), Vec3::Z, 1.5 * stir(c * 0.4, s ^ 15) - 25.0 * hug + 14.0 * near);
    p.turn(rig.bone("cal.r"), Vec3::Z, 1.5 * stir(c * 0.43, s ^ 16) + 25.0 * hug - 14.0 * near);
    for (i, b) in BALEEN.iter().enumerate() {
        let x = if i < 4 { 1.0f32 } else { -1.0 };
        let b = rig.bone(b);
        p.turn(b, Vec3::Z, 2.6 * stir(c * 0.36 + i as f32 * 0.4, s ^ 17) - x * 11.0 * near);
        p.turn(b, Vec3::X, 3.4 * stir(c * 0.31 - i as f32 * 0.3, s ^ 18) + 1.5 * sigh);
    }
    // ---- light behind the breath; whoever hangs there sways a little, as everything does that hangs in a throat
    let b = 0.5 + 0.5 * (c * 0.85 + s as f32 - 0.6).sin();
    p.lamp[5] *= 0.62 + 0.38 * b;
    p.lamp[6] *= 0.62 + 0.38 * b;
    for i in 0..5 { p.lamp[i] *= if n.t.is_none() { 0.42 + 0.16 * stir(c * 1.1 + i as f32, s ^ 19) + 0.58 * near * since(n.clocks.near - 0.35 * i as f32, 0.3, 0.5) } else { 1.0 }; }
    let w = rig.bone("swing");
    p.turn(w, Vec3::X, 2.2 * stir(c * 0.42, s ^ 21) + 1.4 * sigh);
    p.turn(w, Vec3::Z, 2.6 * stir(c * 0.37, s ^ 22));
    for (i, r) in RING.iter().enumerate() { let g = 1.0 + 0.010 * (c * 0.85 + s as f32 - 0.35 * i as f32).sin(); p.grow[rig.bone(r) as usize] *= Vec3::splat(g); }
}
/// What it does with its hand while nobody is there.
fn passes_time(s: &mut Score, rig: &Rig) {
    let mut h = s.hand_at(rig.arm("stamp"), 0.8);
    let pad = Spot::at(PAD).off([0.0, 0.02, 0.0]);
    match s.dice.below(4) {
        0 => {
            // it is inked, and tried on the jaw
            s.point(&h, Way::DOWN, 0.8);
            s.to(&mut h, pad.off([0.0, 0.22, 0.0]), 1.2, Ease::Soft);
            for _ in 0..s.dice.int(2, 3) { s.to(&mut h, pad, 0.16, Ease::Hit); s.wait(&mut h, 0.2); s.to(&mut h, pad.off([0.0, 0.10, 0.0]), 0.25, Ease::Out); }
            let jaw = Spot::at([-1.12, 0.60, -0.62]);
            s.over(&mut h, jaw.off([0.0, 0.24, 0.0]), 0.9, Ease::Soft, [0.0, 0.12, 0.0]);
            s.to(&mut h, jaw, 0.16, Ease::Hit);
            s.wait(&mut h, 0.5);
            s.to(&mut h, jaw.off([0.0, 0.24, 0.0]), 0.4, Ease::Out);
            s.home(&mut h, 1.3);
        }
        1 | 2 => {
            // a curtain is lifted, and somebody looked for behind it
            let b = rig.bone(BALEEN[1]);
            let edge = Spot::at([-1.62, 2.05, -0.62]);
            s.point(&h, Way::dir([-0.4, 0.2, 1.0]), 0.8);
            s.to(&mut h, edge.off([0.18, -0.05, -0.18]), 1.4, Ease::Stalk);
            s.to(&mut h, edge.off([-0.12, 0.0, 0.02]), 0.6, Ease::Soft);
            s.go(b, Dof::RZ, h.t - 0.45, 0.6, -13.0, Ease::Soft);
            s.wait(&mut h, 1.6);
            s.to(&mut h, edge.off([0.22, 0.0, -0.20]), 0.5, Ease::Out);
            let mut q = h.t - 0.45;
            for v in [7.0, -4.0, 2.0, 0.0] { q = s.go(b, Dof::RZ, q, 0.6, v, Ease::Soft); }
            s.home(&mut h, 1.4);
        }
        _ => {}
    }
}
/// Somebody stands there: the hand stops, and turns to them; whoever hangs from the palate comes down to look.
fn notices(s: &mut Score, rig: &Rig) {
    let mut h = s.hand_at(rig.arm("stamp"), 0.5);
    let you = Spot::on(rig.bone("you"), [0.0; 3]);
    s.point(&h, Way::To(you), 0.5);
    s.to(&mut h, Spot::at([-1.10, 1.62, -1.10]), 1.0, Ease::Stalk);
    s.go(rig.bone("drop"), Dof::Y, 0.8, 1.6, -0.42, Ease::Stalk);
    s.heeds(rig.bone("seat0"), 0.9, 0.8, Some(you), 40.0, 10.0);
    s.wait(&mut h, 12.0);
}

// ------------------------------------------------------------------------------------------------ what it does with somebody

/// How somebody lies on the tongue, or stands on it: where along it, how high over it, how far they lean back (degrees; less than nought: forward), and how far before them their feet are, as a
/// share of a leg.
#[derive(Clone, Copy, Debug)]
struct Rides { z: f32, lift: f32, tilt: f32, feet: f32 }
impl Rides {
    fn mix(self, o: Rides, m: f32) -> Rides {
        let f = |a: f32, b: f32| a + (b - a) * m;
        Rides { z: f(self.z, o.z), lift: f(self.lift, o.lift), tilt: f(self.tilt, o.tilt), feet: f(self.feet, o.feet) }
    }
}
/// A share of a body's height, for whoever sits on it leaning back; and for whoever stands.
const SAT: f32 = 0.105;
const STOOD: f32 = 0.758;

struct Mouth<'a> { rig: &'a Rig, j: &'a Job, m: Hands, k: f32, now: Lie, who: Option<Rides>, segs: [Id; N] }
impl Mouth<'_> {
    fn b(&self, n: &str) -> Id { self.rig.bone(n) }
    fn you(&self) -> Spot { if self.j.at.length() > 0.1 { Spot::At(self.j.at + Vec3::new(0.0, 0.0, -2.4)) } else { Spot::at([0.5, 1.5, -5.0]) } }
    fn awake(&self) -> bool { self.j.awake && self.j.has & 1 != 0 }
    /// The tongue goes over from how it lies into another lie, and whoever is on it goes with it. `gulp`: a swelling runs along it meanwhile from the tip to the root, so high.
    #[allow(clippy::too_many_arguments)]
    fn moves(&mut self, s: &mut Score, t: f32, secs: f32, to: Lie, who: Option<Rides>, gulp: f32, e: Ease) -> f32 {
        let n = (secs * 6.5).ceil().max(3.0) as usize;
        let from = self.now;
        let rest = line(&REST);
        let long = length(&rest);
        let r: Vec<_> = (0..N).map(|i| piece(&rest, long, i)).collect();
        for i in 0..n {
            let u = (i + 1) as f32 / n as f32;
            let m = e.at(u);
            let mut q: Lie = std::array::from_fn(|k| from[k].lerp(to[k], m));
            for (k, v) in q.iter_mut().enumerate() { let d = (k as f32 / 5.0 - (1.15 - 1.30 * u)) / 0.22; v.y += gulp * (-d * d).exp() * (1.0 - (2.0 * u - 1.0).powi(6)); }
            let (t0, dt) = (t + secs * i as f32 / n as f32, secs / n as f32);
            let l = line(&q);
            let all = length(&l);
            for (k, b) in self.segs.into_iter().enumerate() {
                let x = piece(&l, all, k);
                let d = x.0 - r[k].0;
                s.go(b, Dof::Y, t0, dt, d.y, Ease::Line);
                s.go(b, Dof::Z, t0, dt, d.z, Ease::Line);
                s.go(b, Dof::RX, t0, dt, x.1 - r[k].1, Ease::Line);
            }
            if let (Some(a), Some(b)) = (self.who, who) { self.lays(s, t0, dt, &l, a.mix(b, m)); }
        }
        self.now = to;
        if who.is_some() { self.who = who; }
        t + secs
    }
    /// Whoever is on it is there then.
    fn lays(&self, s: &mut Score, t: f32, secs: f32, l: &[Vec3], w: Rides) {
        let k = self.k;
        let seat = Vec3::new(0.0, upon(l, w.z) + w.lift * k, w.z);
        s.seat(0, t, secs, Spot::At(seat), Quat::from_rotation_x(w.tilt.to_radians()), Ease::Line);
        for (q, x) in [(J::AnkleL, -0.078f32), (J::AnkleR, 0.078)] {
            let z = w.z - w.feet * 0.63 * k;
            s.pin(0, q, t, secs, Spot::At(Vec3::new(x * k, upon(l, z) + 0.082 * k, z)), 0.94, Ease::Line);
        }
    }
    /// It goes in by a gulp, or a few, as far as `z`; the curtains brush over them, and the lamps run ahead.
    fn draws_in(&mut self, s: &mut Score, t: f32, z: f32, gulps: i32) -> f32 {
        let from = self.who.map_or(-2.6, |w| w.z);
        let mut t = t;
        for i in 0..gulps {
            let to = from + (z - from) * (i + 1) as f32 / gulps as f32;
            let secs = self.m.secsish((to - from).abs().max(0.5) / gulps as f32 * 0.55 + s.dice.range(0.75, 1.05));
            s.sound(t, "arm.mill.lick", Spot::on(self.segs[9], [0.0; 3]), 0.7, s.dice.clone().range(0.85, 1.05));
            s.hum(t, secs, "arm.on.mill.tongue", Spot::on(self.segs[7], [0.0; 3]), 0.5, 1.0);
            let sits = Rides { z: to, lift: SAT, tilt: 42.0 + s.dice.range(-3.0, 4.0), feet: 0.92 };
            let e = *s.dice.pick(&[Ease::Oil, Ease::Snap, Ease::Soft]);
            self.moves(s, t, secs, cradle(to), Some(sits), 0.07, e);
            self.brushes(s, t + secs * 0.3, to);
            self.lights(s, t, to);
            t += secs + s.dice.range(0.10, 0.35) + self.j.cruel * s.dice.range(0.0, 0.5);
        }
        t
    }
    /// The curtains next to somebody at that z are pushed aside and fall back.
    fn brushes(&self, s: &mut Score, t: f32, z: f32) {
        for (i, b) in BALEEN.iter().enumerate() {
            let own = arch(0.9 + 1.25 * (i % 4) as f32, 0.70).z;
            let much = (1.0 - (own - z - 0.2).abs() / 0.9).max(0.0);
            if much <= 0.05 { continue; }
            let x = if i < 4 { -1.0f32 } else { 1.0 };
            let b = self.b(b);
            let mut q = t + s.dice.range(0.0, 0.25);
            for v in [1.0f32, -0.55, 0.30, -0.12, 0.0] { q = s.go(b, Dof::RX, q, 0.55, 26.0 * v * much, Ease::Soft); }
            s.go(b, Dof::RZ, t, 0.4, x * 9.0 * much, Ease::Soft);
            s.go(b, Dof::RZ, t + 0.5, 1.2, 0.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.brush", Spot::at([0.8, 1.6, z]), 0.4, 0.8);
    }
    fn lights(&self, s: &mut Score, t: f32, z: f32) {
        for i in 0..5 { let own = arch(0.55 + 1.15 * i as f32, 0.985).z; let on = (own - z - 0.3).abs() < 0.75; s.lamp(i, t + 0.10 * i as f32, 0.25, if on { 1.0 } else { 0.28 }); }
    }
    /// Whoever hangs from the palate comes down so far, and swings to one side or the other.
    fn hangs(&self, s: &mut Score, t: f32, secs: f32, by: f32, side: f32, fore: f32) {
        s.go(self.b("drop"), Dof::Y, t, secs, -by, Ease::Stalk);
        s.go(self.b("swing"), Dof::RZ, t, secs * 1.2, side, Ease::Soft);
        s.go(self.b("swing"), Dof::RX, t, secs * 1.2, fore, Ease::Soft);
        s.sound(t, "arm.mill.gut", Spot::on(self.b("drop"), [0.0; 3]), 0.4, 0.8);
    }
    fn dial(&self, s: &mut Score, t: f32, secs: f32, share: f32, e: Ease) { s.go(self.b("dial"), Dof::RZ, t, secs, -132.0 + 264.0 * share, e); }
    fn share(&self) -> f32 { (0.10 + 0.70 * self.j.much).clamp(0.1, 0.8) }
    /// The ribs close round them, one after the other, open a little, close again, and say how much there is of them. Says when they have let go.
    fn measures(&self, s: &mut Score, t: f32) -> f32 {
        let (l, r) = (self.b("cal.l"), self.b("cal.r"));
        let shut = 34.0 - 6.0 * (self.k - 1.0) * 2.5;
        let one = self.m.secsish(0.7);
        let first = s.dice.chance(0.5);
        let (a, b) = if first { ((l, -shut), (r, shut)) } else { ((r, shut), (l, -shut)) };
        let e = s.go(a.0, Dof::RZ, t, one, a.1, Ease::Stalk);
        s.sound(e, "arm.mill.ribs", Spot::on(a.0, [0.0, 1.2, 0.0]), 0.4, 0.9);
        let e = s.go(b.0, Dof::RZ, e - one * 0.4, one, b.1, Ease::Stalk);
        s.sound(e, "arm.mill.felt", Spot::on(b.0, [0.0, 1.2, 0.0]), 0.5, 1.0);
        s.cue(e, What::Dread(0.2));
        s.fight(0, e - 0.1, 0.2, 0.55);
        s.fight(0, e + 0.6, 0.6, 0.2 + 0.4 * self.j.fight);
        self.dial(s, e - 0.4, 0.9, self.share(), Ease::Snap);
        s.sound(e + 0.3, "arm.mill.index", Spot::on(self.b("dial"), [0.0; 3]), 0.5, 1.0);
        let mut e = e;
        // (a lock of hair is caught in it, or a cap: it does not notice at once)
        let squeezes = s.dice.int(1, 2) + (self.j.cruel > 0.6) as i32;
        for _ in 0..squeezes {
            let k = s.dice.range(0.10, 0.22);
            for (b, v) in [a, b] { s.go(b, Dof::RZ, e + 0.15, 0.25, v * (1.0 - k), Ease::Soft); s.go(b, Dof::RZ, e + 0.42, 0.30, v * (1.0 + 0.05 * self.j.cruel), Ease::Oil); }
            e += 0.75;
            s.sound(e, "arm.mill.strain", Spot::at([0.0, 1.1, -0.2]), 0.3, 1.2);
            s.cue(e, What::Hurt(0.05 + 0.10 * self.j.cruel));
        }
        s.go(b.0, Dof::RZ, e + 0.2, 0.7, 0.0, Ease::Soft);
        s.go(a.0, Dof::RZ, e + 0.45, 0.8, 0.0, Ease::Soft);
        e + 0.9
    }
    /// Ink, and the stamp, where there is room for it. Says when it has been done.
    fn stamps(&self, s: &mut Score, t: f32, prone: bool) -> f32 {
        let (j, k, m) = (self.j, self.k, &self.m);
        let mut h = s.hand_at(self.rig.arm("stamp"), t);
        let pad = Spot::at(PAD).off([0.0, 0.02, 0.0]);
        s.point(&h, Way::DOWN, 0.4);
        s.to(&mut h, pad.off([0.0, 0.18, 0.0]), m.secsish(0.6), Ease::Soft);
        for _ in 0..s.dice.int(1, 2) { s.to(&mut h, pad, 0.15, Ease::Hit); s.sound(h.t, "arm.mill.felt", pad, 0.4, 1.2); s.wait(&mut h, 0.1); s.to(&mut h, pad.off([0.0, 0.12, 0.0]), 0.2, Ease::Out); }
        // shoulder, neck; or the brow, for whoever is to see it every morning in the glass
        let head = j.has & 1 != 0;
        let (at, way) = if prone { (Spot::limb(J::Chest, [0.0, 0.07 * k, 0.10 * k]), Vec3::new(-0.2, 0.0, 1.0)) } else {
            match s.dice.weighted(&[1.0, if head { 0.7 } else { 0.0 }, if head && j.cruel > 0.5 { 1.0 } else { 0.0 }]) {
                0 => (Spot::limb(J::ShoulderL, [-0.055 * k, -0.03 * k, 0.0]), Vec3::new(-1.0, 0.25, -0.35)),
                1 => (Spot::limb(J::Neck, [-0.055 * k, 0.0, -0.01]), Vec3::new(-1.0, 0.1, -0.45)),
                _ => (Spot::limb(J::Neck, [0.0, 0.335 * k, -0.17 * k]), Vec3::new(-0.35, 0.3, -1.0)),
            }
        };
        let joint = match at { Spot::Limb(q, _) => q, _ => J::Chest };
        s.point(&h, Way::Body(joint, -way), 0.6);
        s.over(&mut h, at.off((way.normalize() * 0.30).into()), m.secsish(0.9), Ease::Soft, [-0.10, 0.25, 0.0]);
        let w = 0.10 + j.cruel * s.dice.range(0.3, 1.2);
        if !prone { s.sees(0, h.t - 0.5, Some(Spot::on(self.rig.arms[h.arm].tool, [0.0, -0.2, 0.0]))); }
        s.wait(&mut h, w);
        s.to(&mut h, at.off((way.normalize() * 0.010).into()), 0.14, Ease::Hit);
        let hit = h.t;
        s.deed(hit, Deed::Stamp);
        s.sound(hit, "arm.mill.stampdown", at, 0.8, 1.0);
        s.cue(hit, What::Jolt(0.05));
        s.cue(hit, What::Hurt(0.2));
        s.fight(0, hit, 0.08, 0.85);
        s.fight(0, hit + 0.4, 0.7, 0.25 + 0.4 * j.fight);
        s.shows(0, hit, 1.0, Feeling::Surprise, 0.8);
        s.wait(&mut h, 0.25 + 0.3 * j.cruel);
        s.to(&mut h, at.off((way.normalize() * 0.24).into()), 0.35, Ease::Out);
        if j.cruel < 0.3 {
            // (it blows on it, so that it does not smear)
            s.wait(&mut h, 0.4);
            for d in [0.05f32, -0.05, 0.04] { s.to(&mut h, at.off((way.normalize() * 0.20 + Vec3::Y * d).into()), 0.18, Ease::Soft); }
        }
        s.home(&mut h, 1.0);
        hit
    }
    /// The tip rises before them and leans over; the last one sees is the face, between it and the palate. Then the throat has them, and one can see where they are.
    fn swallows_them(&mut self, s: &mut Score, t: f32, prone: bool) -> f32 {
        let (j, k) = (self.j, self.k);
        let slow = 0.85 + 0.75 * j.cruel;
        self.hangs(s, t, 0.9, -0.20, 0.0, 0.0);
        s.sees(0, t, Some(self.you()));
        s.sound(t, "arm.mill.breath", Spot::at([0.0, 1.4, 1.0]), 0.8, 0.8);
        for (i, b) in BALEEN.iter().enumerate() { let x = if i < 4 { 1.0 } else { -1.0 }; s.go(self.b(b), Dof::RZ, t + 0.1 * (i % 4) as f32, 0.9, x * 16.0, Ease::Soft); }
        let w = self.who.unwrap_or(Rides { z: -0.4, lift: SAT, tilt: 42.0, feet: 0.92 });
        let a = if prone { Rides { z: 0.34, lift: SAT, tilt: -86.0, feet: -0.98 } } else { Rides { z: 0.22, lift: SAT, tilt: 58.0, feet: 0.80 } };
        let _ = w;
        let t1 = self.moves(s, t, 1.5 * slow, OVER, Some(a), 0.0, Ease::Stalk);
        for i in 0..5 { s.lamp(i, t + 0.4 * slow, 1.0 * slow, 0.30); }
        s.fight(0, t + 0.5, 0.5, (0.5 + 0.5 * j.fight).min(1.0));
        s.shows(0, t + 0.4, 1.6 * slow, Feeling::Fear, 1.0);
        s.cue(t + 0.8 * slow, What::Dread(0.8));
        // (there it stops, for as long as one can stand it)
        let hold = 0.15 + j.cruel * s.dice.range(0.3, 1.5);
        let t2 = t1 + hold;
        self.moves(s, t2, 0.95, DOWN, None, 0.0, Ease::In);
        s.sound(t2 + 0.2, "arm.mill.lick", Spot::at([0.0, 1.5, 0.3]), 0.9, 0.7);
        s.sound(t2 + 0.7, "arm.mill.swallow", Spot::at([0.0, 1.1, 1.2]), 1.0, 0.9);
        s.cue(t2 + 0.8, What::Jolt(0.10));
        s.fx(t2 + 0.7, 0.7, Fx::Steam, Spot::at([0.0, 1.5, 0.7]), [0.0, 0.3, -1.0], 0.9);
        // ---- down: on their back into the crop, turned round there, and off to the side with their feet first
        let own = |x: f32, y: f32, z: f32| Spot::limb(J::Seat, [x * k, y * k, z * k]);
        for (q, x) in [(J::AnkleL, -0.09f32), (J::AnkleR, 0.09)] { s.pin(0, q, t2, 0.6, own(x, -0.67, -0.03), 0.9, Ease::Soft); }
        for (q, x) in [(J::WristL, -0.10f32), (J::WristR, 0.10)] { s.pin(0, q, t2 + 0.1, 0.5, own(x, 0.20, -0.17), 0.8, Ease::Soft); }
        let flat = Quat::from_rotation_x(FRAC_PI_2);
        let q0 = if prone { Quat::from_rotation_x(-FRAC_PI_2) } else { flat };
        let e = s.seat(0, t2, 0.80, Spot::at([0.0, 0.98, 0.98]), q0, Ease::In);
        s.sees(0, e, None);
        s.fight(0, e, 0.4, 0.30);
        let half = if prone { Quat::from_rotation_y(-0.8) * Quat::from_rotation_x(-FRAC_PI_2) } else { Quat::from_rotation_y(0.8) * flat };
        let e = s.seat(0, e, 0.55 * slow, Spot::at([-0.18, 0.98, 1.42]), half, Ease::Soft);
        let out = Quat::from_rotation_y(FRAC_PI_2) * flat;
        let e = s.seat(0, e, 0.60 * slow, Spot::at([-0.75, 1.02, 1.60]), out, Ease::Soft);
        let last = s.seat(0, e, 2.1 * slow, Spot::at([-3.30, 1.02, 1.60]), out, Ease::Line);
        // (one sees the lump go)
        let rings: Vec<Id> = RING.iter().map(|r| self.b(r)).collect();
        s.swallows(&rings, t2 + 0.55, last - t2 - 0.3, 0.17);
        s.hum(t2 + 0.6, last - t2 - 0.6, "arm.on.mill.gut", Spot::at([-1.4, 1.1, 1.6]), 0.6, 0.8);
        if self.awake() { s.say(e + 0.5, Voice::Victim, "inside"); }
        // ---- it lies down again, licks its lip, and the curtains close
        let q = self.moves(s, t2 + 1.35, 1.6, REST, None, 0.0, Ease::Soft);
        for b in BALEEN { s.go(self.b(b), Dof::RZ, t2 + 1.4, 1.6, 0.0, Ease::Soft); }
        self.hangs(s, t2 + 1.2, 1.4, 0.0, 0.0, 0.0);
        self.dial(s, t2 + 0.8, 1.2, 0.0, Ease::Soft);
        for i in 0..5 { s.lamp(i, t2 + 1.4 + 0.1 * i as f32, 0.6, 0.45); }
        s.sound(q - 0.4, "arm.mill.lick", Spot::on(self.segs[13], [0.0; 3]), 0.4, 1.1);
        s.sound(last - 0.4, "arm.mill.clip", Spot::at([-3.1, 1.6, 1.5]), 0.8, 1.0);
        s.deed(last, Deed::Pass(0));
        f32::max(last, q)
    }
    /// They stand where the lift has set them down, and look at whoever is there. The curtains part behind them, and it comes.
    fn stands_there(&self, s: &mut Score) {
        let j = self.j;
        if j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0 { s.stands(0, 0.0, 0.0, j.tall, Spot::at(DOOR), 0.0, 0.0, Ease::Line); } else { s.seat(0, 0.0, 0.0, Spot::at([0.0, DOOR[1] + 0.09 * self.k, DOOR[2]]), Quat::from_rotation_x(0.06), Ease::Line); }
        s.fight(0, 0.0, 0.1, 0.12 + 0.2 * j.fight);
        s.sees(0, 0.0, Some(self.you()));
        self.dial(s, 0.2, 1.1, self.share(), Ease::Snap);
        self.dial(s, 1.5, 0.6, self.share() * 0.97, Ease::Soft);
        for (i, b) in BALEEN.iter().enumerate() { let x = if i < 4 { 1.0 } else { -1.0 }; s.go(self.b(b), Dof::RZ, 0.2 + 0.12 * (i % 4) as f32, 1.4, x * 12.0, Ease::Soft); s.go(self.b(b), Dof::RZ, 5.0, 1.6, 0.0, Ease::Soft); }
        for i in 0..5 { s.lamp(i, 0.3 + 0.2 * i as f32, 0.3, 0.75); }
    }
    /// Over they go: the tip is under their heels and lifts, and the rest of it is there for them to sit down on. Says when they lie.
    fn tips_them(&mut self, s: &mut Score, t: f32) -> f32 {
        let k = self.k;
        self.moves(s, t, 0.42, UNDER, None, 0.0, Ease::Snap);
        s.sound(t + 0.1, "arm.mill.lick", Spot::on(self.segs[13], [0.0; 3]), 0.8, 1.1);
        let l = line(&UNDER);
        let sits = Rides { z: -2.62, lift: SAT, tilt: 34.0, feet: 0.95 };
        let seat = Vec3::new(0.0, upon(&l, sits.z) + sits.lift * k, sits.z);
        s.fight(0, t + 0.05, 0.12, 1.0);
        s.fight(0, t + 1.0, 0.8, 0.25 + 0.45 * self.j.fight);
        s.shows(0, t + 0.05, 1.1, Feeling::Surprise, 1.0);
        s.floor(0, t + 0.04, None);
        s.seat(0, t + 0.06, 0.24, Spot::at([0.0, DOOR[1] + 0.70 * k, DOOR[2] + 0.14]), Quat::from_rotation_x(0.38), Ease::In);
        let e = s.seat(0, t + 0.30, 0.34, Spot::At(seat), Quat::from_rotation_x(sits.tilt.to_radians()), Ease::In);
        for (q, x) in [(J::AnkleL, -0.078f32), (J::AnkleR, 0.078)] {
            let z = sits.z - sits.feet * 0.63 * k;
            let up = s.dice.range(0.12, 0.34);
            s.pin(0, q, t + 0.05, 0.28, Spot::At(Vec3::new(x * k, 0.34 + up, z - 0.05)), 0.94, Ease::Out);
            s.pin(0, q, t + 0.33, 0.36, Spot::At(Vec3::new(x * k, upon(&l, z) + 0.082 * k, z)), 0.94, Ease::In);
        }
        s.sound(e, "arm.mill.felt", Spot::At(seat), 0.8, 0.7);
        s.cue(e, What::Jolt(0.06));
        s.cue(e, What::Hurt(0.08));
        self.who = Some(sits);
        e + 0.1
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let worn = s.dice.range(0.1, 0.5);
    let segs = std::array::from_fn(|i| rig.bone(SEGS[i]));
    let mut w = Mouth { rig, j, m: Hands::new(j.cruel, worn, 1.10 - 0.30 * j.cruel), k: j.tall / 1.65, now: REST, who: None, segs };
    s.set(rig.bone("dial"), Dof::RZ, -132.0);
    for b in ["swing", "cal.l", "cal.r"] { s.mine(rig.bone(b)); }
    s.mine(rig.bone(BALEEN[1]));
    let end = match j.option {
        1 => walk(&mut s, &mut w),
        2 => floor(&mut s, &mut w),
        3 => back(&mut s, &mut w),
        _ => lay(&mut s, &mut w),
    };
    s.end(end + 0.3);
    s.done()
}

/// They lie down on it: nobody has asked them to.
fn lay(s: &mut Score, w: &mut Mouth) -> f32 {
    let j = w.j;
    w.stands_there(s);
    // ---- it comes along the floor behind them. It may touch a heel first, and draw back, and wait
    let slow = w.m.secsish(s.dice.range(1.5, 2.3)) + 0.5 * j.cruel;
    let t = w.moves(s, 0.5, slow, OUT, None, 0.0, Ease::Stalk);
    s.hum(0.5, slow, "arm.on.mill.tongue", Spot::on(w.segs[12], [0.0; 3]), 0.18, 0.7);
    let mut t = t;
    if s.dice.chance(0.35 + 0.45 * j.cruel) {
        let mut lick = OUT;
        lick[5] = pt(0.30, -3.30);
        t = w.moves(s, t, 0.35, lick, None, 0.0, Ease::Soft);
        s.sound(t, "arm.mill.lick", Spot::at([0.0, 0.2, -3.2]), 0.35, 1.3);
        // (something wet was there: they look down, and see nothing)
        s.sees(0, t + 0.15, Some(Spot::at([0.0, 0.1, -3.5])));
        let foot = if s.dice.chance(0.5) { J::AnkleL } else { J::AnkleR };
        if let Some(at) = s.pinned(0, foot) { s.pin(0, foot, t + 0.05, 0.2, at.off([0.0, 0.10, -0.06]), 1.0, Ease::Out); s.pin(0, foot, t + 0.5, 0.3, at, 1.0, Ease::Soft); }
        t = w.moves(s, t, 0.5, OUT, None, 0.0, Ease::Out);
        if w.awake() { s.say(t, Voice::Victim, "wet"); }
        t += 0.5 + j.cruel * s.dice.range(0.4, 1.4);
        s.sees(0, t - 0.4, Some(w.you()));
    } else if w.awake() { s.say(1.0, Voice::Victim, "here"); }
    let t = w.tips_them(s, t + 0.1);
    // ---- in, gulp by gulp; whoever is cruel lets them out again once, as far as the light
    let gulps = s.dice.int(2, 3);
    let mut t = t + 0.15;
    if j.cruel > 0.6 && s.dice.chance(0.7) {
        t = w.draws_in(s, t, -1.35, 1);
        s.shows(0, t, 1.0, Feeling::Joy, 0.4);
        t = w.draws_in(s, t + 0.25, -2.35, 1) + 0.35;
    }
    let t = w.draws_in(s, t, -0.52, gulps);
    s.sees(0, t - 1.0, Some(w.you()));
    // ---- a face beside theirs, and the wrong way up
    let side = s.dice.sign();
    w.hangs(s, t - 0.5, w.m.secsish(1.2), 1.02 - (w.k - 1.0) * 0.5, side * (16.5 + 6.0 * (w.k - 1.0)), 5.0);
    let face = Spot::on(w.b("seat0"), [0.0, 0.24, -0.1]);
    // (they turn their head to it as far as one does when somebody speaks beside one's ear; the eyes go the rest of the way)
    let beside = Spot::at([side * 1.0, 1.44 + 0.7 * (w.k - 1.0), -0.95]);
    s.heeds(w.b("seat0"), t - 0.2, 0.6, Some(Spot::limb(J::Face, [0.0; 3])), 44.0, 6.0);
    s.say(t + 0.4, Voice::Head, "greets");
    s.sees(0, t + 0.7, Some(beside));
    s.eyes(0, t + 0.7, Some(face));
    s.fight(0, t + 0.6, 0.15, 0.8);
    s.fight(0, t + 1.2, 0.8, 0.2 + 0.4 * j.fight);
    let ask = t + 1.9 + 0.5 * j.cruel;
    s.say(ask, Voice::Head, "name");
    s.deed(ask + 0.8, Deed::Ask);
    if w.awake() { s.say(ask + 1.1, Voice::Victim, "name"); }
    let wrong = s.dice.chance(0.30);
    let t = w.measures(s, ask + 0.6);
    if wrong { s.say(t - 0.2, Voice::Head, "misread"); w.dial(s, t, 0.4, w.share() * 0.6, Ease::Snap); w.dial(s, t + 0.7, 0.5, w.share(), Ease::Snap); }
    let hit = w.stamps(s, t - 0.5, false);
    if w.awake() { s.say(hit + 0.7, Voice::Victim, "stamp"); }
    s.sees(0, hit + 0.6, Some(beside));
    s.say(hit + 1.6, Voice::Head, "last");
    let kept = s.dice.range(0.0, 1.2) + 1.6 * j.cruel;
    s.heeds(w.b("seat0"), hit + 1.9 + kept, 0.6, None, 44.0, 6.0);
    s.eyes(0, hit + 2.0 + kept, None);
    w.swallows_them(s, hit + 2.0 + kept, false)
}

/// On their own feet: they turn round, and there it is, and it is lit, and somebody in it says good evening.
fn walk(s: &mut Score, w: &mut Mouth) -> f32 {
    let (j, k) = (w.j, w.k);
    w.stands_there(s);
    let slow = 0.52 + 0.16 * (1.0 - j.fight) + s.dice.range(0.0, 0.10);
    w.moves(s, 0.2, 1.4, OUT, None, 0.0, Ease::Soft);
    s.say(0.5, Voice::Head, "in");
    w.hangs(s, 0.4, 1.3, 0.34, 0.0, -9.0);
    let turn = s.dice.sign();
    let door = Spot::at(DOOR);
    s.sees(0, 0.8, Some(Spot::on(w.b("seat0"), [0.0, 0.2, 0.0])));
    let t = s.walks(0, 0.9, j.tall, &[(door, 0.0), (door, 90.0 * turn), (door, 180.0 * turn)], slow);
    if w.awake() { s.say(t + 0.1, Voice::Victim, "walks"); }
    s.shows(0, t, 1.2, Feeling::Fear, 0.5);
    let t = t + 0.4 + s.dice.range(0.0, 0.8) + 0.6 * j.fight;
    // ---- step by step: under every foot it gives a little, and the next lamp comes on
    let l = line(&OUT);
    let on = |z: f32| Spot::at([0.0, upon(&l, z) - 0.005, z]);
    let zs = [-2.92f32, -2.52, -2.10, -1.68, -1.26, -0.86, -0.50];
    // (some stop half way: then it walks for them)
    let stops = j.fight > 0.55 && s.dice.chance(0.75);
    let n = if stops { 4 } else { zs.len() };
    let mut way = vec![(door, 180.0 * turn)];
    way.extend(zs[..n].iter().map(|z| (on(*z), 180.0 * turn)));
    let mut e = s.walks(0, t, j.tall, &way, slow);
    for (i, z) in zs[..n].iter().enumerate() {
        let t0 = t + slow * (i as f32 + 0.78);
        // (which piece of it that is)
        let all = length(&l);
        let Some(q) = (0..N).min_by(|a, b| (piece(&l, all, *a).0.z - z).abs().total_cmp(&(piece(&l, all, *b).0.z - z).abs())) else { continue };
        for (d, v) in [(0i32, -0.030f32), (-1, -0.014), (1, -0.014)] { let Some(b) = w.segs.get((q as i32 + d).max(0) as usize) else { continue }; let was = s.now(*b, Dof::Y, t0); s.go(*b, Dof::Y, t0, 0.10, was + v, Ease::Out); s.go(*b, Dof::Y, t0 + slow * 1.2, 0.5, was, Ease::Soft); }
        s.sound(t0, "arm.mill.sole", on(*z), 0.5, 0.95);
        w.lights(s, t0 - 0.3, *z + 0.35);
        if i > 1 { w.brushes(s, t0, *z); }
    }
    let mut z = zs[n - 1];
    if stops {
        s.sees(0, e, Some(w.you()));
        if w.awake() { s.say(e + 0.3, Voice::Victim, "stops"); }
        s.say(e + 1.3, Voice::Head, "stops");
        e += 1.4 + 0.8 * j.cruel;
        // ---- it takes them along as they stand
        w.now = OUT;
        w.who = Some(Rides { z, lift: STOOD, tilt: 0.0, feet: 0.0 });
        s.fight(0, e, 0.3, 0.7);
        // (they stand with their face to the throat; whoever is carried backwards has turned to the light)
        e = s.walks(0, e - 0.6, j.tall, &[(on(z), 180.0 * turn), (on(z), 90.0 * turn), (on(z), 0.0)], slow * 0.8);
        let mut lie = OUT;
        for v in &mut lie[3..] { v.z += 0.55; v.y += 0.06; }
        s.sound(e, "arm.mill.lick", on(z), 0.7, 0.9);
        e = w.moves(s, e, w.m.secsish(1.8), lie, Some(Rides { z: -0.50, lift: STOOD - 0.02, tilt: -4.0, feet: 0.04 }), 0.05, Ease::Notch(3));
        z = -0.50;
    } else {
        s.say(e - 0.3, Voice::Head, "turn");
        e = s.walks(0, e + 0.2, j.tall, &[(on(z), 180.0 * turn), (on(z), 90.0 * turn), (on(z), 0.0)], slow);
        w.now = OUT;
        w.who = Some(Rides { z, lift: STOOD, tilt: 0.0, feet: 0.0 });
    }
    s.sees(0, e - 0.3, Some(w.you()));
    // ---- measured, asked, stamped
    w.hangs(s, e - 0.4, 1.0, 0.42 - 1.3 * (k - 1.0), 23.0 * turn, 23.0);
    s.sees(0, e + 0.4, Some(Spot::at([turn * 1.1, 2.1 * k, -1.35])));
    s.eyes(0, e + 0.4, Some(Spot::on(w.b("seat0"), [0.0, 0.24, -0.1])));
    s.heeds(w.b("seat0"), e, 0.6, Some(Spot::limb(J::Face, [0.0; 3])), 44.0, 6.0);
    s.say(e + 0.3, Voice::Head, "name");
    s.deed(e + 1.2, Deed::Ask);
    let t = w.measures(s, e + 0.4);
    let hit = w.stamps(s, t - 0.6, false);
    s.eyes(0, hit + 0.8, None);
    s.sees(0, hit + 0.8, Some(w.you()));
    if w.awake() { s.say(hit + 0.7, Voice::Victim, "stamp"); }
    s.say(hit + 1.5, Voice::Head, "sit");
    // ---- they are asked to sit; it is behind their knees already
    let t = hit + 2.1 + 0.9 * j.cruel;
    let sits = Rides { z: z + 0.12, lift: SAT, tilt: 36.0, feet: 0.86 };
    s.heeds(w.b("seat0"), t + 0.8, 0.5, None, 44.0, 6.0);
    let t = w.moves(s, t, 0.85, cradle(z + 0.12), Some(sits), 0.0, Ease::Snap);
    s.fight(0, t - 0.6, 0.2, 0.8);
    s.sound(t - 0.2, "arm.mill.felt", Spot::at([0.0, 0.8, z]), 0.6, 0.8);
    w.swallows_them(s, t + 0.35 + 0.8 * j.cruel, false)
}

/// Whoever is too heavy to be asked: something runs out over the floor and has them by one ankle. They go down on their hands, with their face to the light, and hold on to whatever there is.
fn floor(s: &mut Score, w: &mut Mouth) -> f32 {
    let (j, k) = (w.j, w.k);
    let rig = w.rig;
    let (dog, tow) = (w.b("dog"), rig.cord("tow"));
    w.stands_there(s);
    s.pays(rig, tow, 0.0, 0.0, 1.0, Ease::Line);
    // ---- the chain pays out along the tongue, and the hook feels its way
    let runs = w.m.secsish(1.9);
    s.pays(rig, tow, 0.4, runs, 4.62, Ease::Soft);
    s.hum(0.4, runs, "arm.on.mill.chainrun", Spot::at([0.4, 1.1, 0.9]), 0.4, 1.0);
    let l = line(&REST);
    let mut t = 0.4;
    for z in [0.2f32, -0.9, -2.0, -2.9] { t = s.rides(rig, dog, t, runs / 4.0, Spot::at([0.10, upon(&l, z) + 0.03, z]), Quat::IDENTITY, Ease::Line, [0.0; 3]); }
    let left = s.dice.chance(0.5);
    let (leg, other) = if left { (J::AnkleL, J::AnkleR) } else { (J::AnkleR, J::AnkleL) };
    let legs = j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0;
    // (whoever has no legs is taken round the middle)
    let hold = if legs { Spot::limb(leg, [0.0, 0.02, 0.10]) } else { Spot::limb(J::Seat, [0.0, 0.06, 0.16]) };
    // it looks for the ankle: once beside it, sometimes
    if s.dice.chance(0.45) { t = s.rides(rig, dog, t + 0.2, 0.25, Spot::at([if left { 0.12 } else { -0.12 }, 0.2, -3.05]), Quat::IDENTITY, Ease::Snap, [0.0; 3]); s.sound(t, "arm.mill.slip", Spot::on(dog, [0.0; 3]), 0.6, 1.0); s.sees(0, t + 0.1, Some(Spot::at([0.0, 0.1, -3.4]))); t += 0.4 + 0.5 * j.cruel; }
    if w.awake() { s.say(t - 0.3, Voice::Victim, "chain"); }
    let t = s.rides(rig, dog, t, 0.22, hold, Quat::IDENTITY, Ease::Hit, [0.0; 3]);
    s.sound(t, "arm.mill.hook_home", hold, 0.9, 1.0);
    s.cue(t, What::Hurt(0.3));
    s.fight(0, t, 0.1, 0.9);
    s.say(t + 0.1, Voice::Head, "floor");
    let t = t + 0.35 + 0.8 * j.cruel;
    // ---- the drum takes it in: tight, and away from under them
    let l = line(&REST);
    let ground = |z: f32| if z < -2.72 { 0.02 } else { upon(&l, z) };
    s.whips(tow, t, 0.35, 0.10, true);
    s.sound(t + 0.1, "arm.mill.taut", Spot::at([0.0, 0.5, -1.5]), 0.9, 1.0);
    s.pays(rig, tow, t, 0.3, 0.0, Ease::In);
    s.floor(0, t, None);
    // (first the foot, then the knees, then the hands)
    let lies = |z: f32, y: f32| (Spot::at([0.0, y, z]), Quat::from_rotation_x(-1.02));
    let (z0, y0) = (-3.12f32, 0.02 + 0.13 * k);
    if legs {
        s.pin(0, leg, t, 0.32, Spot::at([if left { -0.10 * k } else { 0.10 * k }, 0.30, -2.86]), 0.92, Ease::In);
        s.seat(0, t + 0.05, 0.30, Spot::at([0.0, 0.62 * k, DOOR[2] + 0.08]), Quat::from_rotation_x(-0.55), Ease::In);
    }
    let fall = s.seat(0, t + 0.35, 0.42, lies(z0, y0).0, lies(z0, y0).1, Ease::In);
    for (q, x) in [(J::WristL, -0.24f32), (J::WristR, 0.24)] { s.pin(0, q, t + 0.15, 0.50, Spot::at([x * k, 0.05, z0 - 0.62 * k]), 0.92, Ease::In); }
    let trail = |z: f32, x: f32| Spot::at([x * k, ground(z + 0.63 * k) + 0.07, z + 0.63 * k]);
    for (q, x) in [(leg, if left { -0.09f32 } else { 0.09 }), (other, if left { 0.09 } else { -0.09 })] { s.pin(0, q, t + 0.40, 0.40, trail(z0, x), 0.92, Ease::Soft); }
    s.sound(fall, "arm.mill.drop", Spot::at([0.0, 0.1, -3.4]), 0.9, 0.8);
    s.cue(fall, What::Jolt(0.18));
    s.cue(fall, What::Hurt(0.4));
    s.shows(0, fall, 3.0, Feeling::Pain, 0.8);
    s.sees(0, fall + 0.2, Some(w.you()));
    // ---- dragged, by the drum's own time: a pull, a pause. The hands go along the floor after them
    let stops = [-2.75f32, -2.10, -1.62, -0.95, -0.42];
    let mut t = fall + 0.4 + 0.6 * j.cruel;
    let grip = Spot::at([0.0, 0.62, -1.74]);
    let mut held = false;
    let arms = j.has & 12 != 0;
    s.fight(0, t, 0.4, 0.55 + 0.45 * j.fight);
    if w.awake() { s.say(t + 0.3, Voice::Victim, "drag"); }
    let mut was = z0;
    for (i, z) in stops.into_iter().enumerate() {
        let secs = w.m.secsish(0.55 + (z - was) * 0.9);
        s.hum(t, secs, "arm.on.mill.winch", Spot::at([0.4, 1.2, 1.2]), 0.6, 0.9);
        s.sound(t, "arm.mill.pawl", Spot::at([0.4, 1.2, 1.2]), 0.5, 1.0);
        let n = 3;
        for q in 0..n {
            let u = Ease::Oil.at((q + 1) as f32 / n as f32);
            let zz = was + (z - was) * u;
            let (t0, dt) = (t + secs * q as f32 / n as f32, secs / n as f32);
            // (over the sill they are bent)
            let slope = (ground(zz + 0.25) - ground(zz - 0.25)) / 0.5;
            s.seat(0, t0, dt, Spot::at([0.0, ground(zz) + 0.12 * k, zz]), Quat::from_rotation_x(-1.02 - slope.atan().clamp(-0.6, 0.6) * 0.8), Ease::Line);
            for (q, x) in [(leg, if left { -0.09f32 } else { 0.09 }), (other, if left { 0.09 } else { -0.09 })] { s.pin(0, q, t0, dt, trail(zz, x), 0.92, Ease::Line); }
        }
        for (h, x) in [(J::WristL, -1.0f32), (J::WristR, 1.0)] {
            let along = s.dice.range(-0.05, 0.08);
            if arms && i == 2 && j.fight > 0.25 {
                // ---- the last of the teeth: that is what they are there for
                s.pin(0, h, t, secs * 0.6, grip.off([x * 0.86, 0.0, along]), 0.95, Ease::Snap);
                held = true;
            } else if !held { s.pin(0, h, t, secs, Spot::at([x * 0.26 * k, ground(z - 0.60 * k) + 0.05, z - 0.60 * k]), 0.90, Ease::Oil); }
        }
        t += secs;
        was = z;
        if held && i == 2 {
            // ---- the drum waits; it has time. Then it leans, and one hand goes, and then the other
            s.sound(t, "arm.mill.strain", grip, 0.8, 0.9);
            s.cue(t + 0.3, What::Hurt(0.35));
            if w.awake() { s.say(t + 0.2, Voice::Victim, "holds"); }
            s.say(t + 1.0, Voice::Head, "holds");
            t += 1.0 + 0.8 * j.fight + 1.2 * j.cruel;
            let first = if s.dice.chance(0.5) { (J::WristL, J::WristR) } else { (J::WristR, J::WristL) };
            for (n, h) in [first.0, first.1].into_iter().enumerate() {
                let t0 = t + 0.55 * n as f32;
                s.sound(t0, "arm.mill.slip", grip, 0.8, 1.0 + 0.1 * n as f32);
                let x = if h == J::WristL { -1.0 } else { 1.0 };
                s.pin(0, h, t0, 0.35, Spot::at([x * 0.30 * k, ground(-1.95) + 0.06, -2.05]), 0.90, Ease::Out);
            }
            s.cue(t + 0.55, What::Jolt(0.05));
            t += 0.75;
            held = false;
        }
        w.lights(s, t - 0.4, z);
        w.brushes(s, t - 0.3, z);
        t += s.dice.range(0.10, 0.45) + 0.4 * j.cruel;
        // ---- weighed by halves: one cannot lie on it whole
        if i == 3 {
            s.say(t, Voice::Head, "halves");
            w.dial(s, t, 0.5, w.share() * 0.48, Ease::Snap);
            t = w.measures(s, t) - 0.2;
        }
    }
    w.dial(s, t, 0.6, (w.share() * 1.15).min(0.9), Ease::Snap);
    let side = s.dice.sign();
    w.hangs(s, t - 1.0, 1.1, 0.92, side * 15.0, 27.0);
    s.heeds(w.b("seat0"), t - 0.4, 0.6, Some(Spot::limb(J::Head, [0.0; 3])), 44.0, 6.0);
    s.deed(t + 0.4, Deed::Ask);
    s.say(t + 0.3, Voice::Head, "name");
    let hit = w.stamps(s, t + 1.0, true);
    if w.awake() { s.say(hit + 0.6, Voice::Victim, "stamp"); }
    // ---- the hook is let go: it is not needed any more
    let t = hit + 1.2 + 0.8 * j.cruel;
    s.sound(t, "arm.mill.unhook", hold, 0.6, 1.0);
    s.heeds(w.b("seat0"), t, 0.5, None, 44.0, 6.0);
    s.rides(rig, dog, t, 0.5, Spot::at([0.36, 1.10, 0.30]), Quat::IDENTITY, Ease::Soft, [0.0, 0.1, 0.0]);
    s.returns(rig, dog, t + 0.5, 0.9, Ease::Soft, [0.0, 0.05, 0.0]);
    s.pays(rig, tow, t + 0.1, 1.2, 1.0, Ease::Soft);
    s.pays(rig, tow, t + 1.4, 0.4, 4.7, Ease::Line);
    w.who = Some(Rides { z: -0.42, lift: 0.12, tilt: -76.0, feet: -1.0 });
    for (h, x) in [(J::WristL, -0.28f32), (J::WristR, 0.28)] { s.pin(0, h, t + 0.2, 0.6, Spot::at([x * k, 1.0, -0.62]), 0.85, Ease::Soft); }
    w.swallows_them(s, t + 0.35, true)
}

/// The only refund in the house: the lump comes back up the gullet, and is set down where it stood.
fn back(s: &mut Score, w: &mut Mouth) -> f32 {
    let (j, k) = (w.j, w.k);
    s.say(0.2, Voice::Head, "beg");
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    let own = |x: f32, y: f32, z: f32| Spot::limb(J::Seat, [x * k, y * k, z * k]);
    // ---- up they come, head first now: the rings swell the other way
    s.seat(0, 0.0, 0.0, Spot::at([-3.30, 1.02, 1.60]), Quat::from_rotation_y(FRAC_PI_2) * flat, Ease::Line);
    s.fight(0, 0.0, 0.1, 0.25 + 0.2 * j.fight);
    for (q, x) in [(J::AnkleL, -0.09f32), (J::AnkleR, 0.09)] { s.pin(0, q, 0.0, 0.0, own(x, -0.67, -0.03), 0.9, Ease::Line); }
    for (q, x) in [(J::WristL, -0.10f32), (J::WristR, 0.10)] { s.pin(0, q, 0.0, 0.0, own(x, 0.20, -0.17), 0.8, Ease::Line); }
    let slow = w.m.secsish(1.0);
    let mut rings: Vec<Id> = RING.iter().map(|r| w.b(r)).collect();
    rings.reverse();
    let up = 2.2 * slow;
    s.swallows(&rings, 0.1, up + 1.6 * slow, 0.17);
    s.hum(0.0, up + 1.4 * slow, "arm.on.mill.gut", Spot::at([-1.4, 1.1, 1.6]), 0.6, 1.1);
    let e = s.seat(0, 0.2, up, Spot::at([-0.75, 1.02, 1.60]), Quat::from_rotation_y(FRAC_PI_2) * flat, Ease::Soft);
    let e = s.seat(0, e, 0.6 * slow, Spot::at([-0.18, 1.00, 1.42]), Quat::from_rotation_y(0.8) * flat, Ease::Soft);
    // ---- the tongue goes in after them, as far as it gets
    w.moves(s, 0.6, up, DOWN, None, 0.0, Ease::Soft);
    for (i, b) in BALEEN.iter().enumerate() { let x = if i < 4 { 1.0 } else { -1.0 }; s.go(w.b(b), Dof::RZ, e - 0.8 + 0.1 * (i % 4) as f32, 1.0, x * 14.0, Ease::Soft); }
    let e = s.seat(0, e, 0.7 * slow, Spot::at([0.0, 0.99, 0.95]), flat, Ease::Soft);
    s.sound(e - 0.2, "arm.mill.swallow", Spot::at([0.0, 1.1, 1.1]), 0.8, 1.2);
    s.fx(e, 0.8, Fx::Steam, Spot::at([0.0, 1.4, 0.8]), [0.0, 0.3, -1.0], 0.8);
    let sits = Rides { z: 0.20, lift: SAT, tilt: 56.0, feet: 0.80 };
    let l = line(&OVER);
    let q = upon(&l, 0.20) + SAT * k;
    // (it unrolls, and there they are)
    w.moves(s, e, 0.9 * slow, OVER, None, 0.0, Ease::Soft);
    let e1 = s.seat(0, e, 0.9 * slow, Spot::at([0.0, q, 0.20]), Quat::from_rotation_x(56.0f32.to_radians()), Ease::Soft);
    let feet = 0.20 - 0.80 * 0.63 * k;
    for (h, x) in [(J::AnkleL, -0.10f32), (J::AnkleR, 0.10)] { s.pin(0, h, e, 0.9 * slow, Spot::at([x * k, upon(&l, feet) + 0.082 * k, feet]), 0.94, Ease::Soft); }
    for h in [J::WristL, J::WristR] { let at = s.pinned(0, h).unwrap_or(own(0.0, 0.2, -0.17)); s.pin(0, h, e, 0.5, at, 0.0, Ease::Soft); }
    w.who = Some(sits);
    s.sees(0, e1 - 0.3, Some(w.you()));
    s.shows(0, e1, 2.5, Feeling::Surprise, 0.8);
    s.fight(0, e1 - 0.4, 0.3, 0.6);
    for i in 0..5 { s.lamp(i, e1 - 0.6 + 0.12 * i as f32, 0.3, 1.0); }
    let t = w.draws_in(s, e1 + 0.1, -0.52, 1);
    // ---- the number is crossed out: once this way, once that way
    let side = s.dice.sign();
    w.hangs(s, t - 0.8, 1.2, 1.02 - (k - 1.0) * 0.5, side * 16.5, 5.0);
    s.heeds(w.b("seat0"), t - 0.4, 0.6, Some(Spot::limb(J::Face, [0.0; 3])), 44.0, 6.0);
    s.sees(0, t + 0.2, Some(Spot::at([side * 1.0, 1.44 + 0.7 * (k - 1.0), -0.95])));
    s.eyes(0, t + 0.2, Some(Spot::on(w.b("seat0"), [0.0, 0.24, -0.1])));
    let mut h = s.hand_at(w.rig.arm("stamp"), t - 0.8);
    let pad = Spot::at(PAD).off([0.0, 0.02, 0.0]);
    s.point(&h, Way::DOWN, 0.4);
    s.to(&mut h, pad.off([0.0, 0.14, 0.0]), 0.6, Ease::Soft);
    s.to(&mut h, pad, 0.2, Ease::Hit);
    s.to(&mut h, pad.off([0.0, 0.14, 0.0]), 0.25, Ease::Out);
    let at = Spot::limb(J::ShoulderL, [-0.055 * k, -0.03 * k, 0.0]);
    let way = Vec3::new(-1.0, 0.25, -0.35).normalize();
    s.point(&h, Way::Body(J::ShoulderL, -way), 0.5);
    s.over(&mut h, at.off((way * 0.26).into()), w.m.secsish(0.8), Ease::Soft, [-0.1, 0.25, 0.0]);
    s.say(h.t, Voice::Head, "out");
    for d in [1.0f32, -1.0] {
        s.to(&mut h, at.off((way * 0.02 + Vec3::new(0.0, 0.055, 0.045 * d)).into()), 0.25, Ease::Soft);
        s.to(&mut h, at.off((way * 0.008 + Vec3::new(0.0, -0.055, -0.045 * d)).into()), 0.35, Ease::Soft);
        s.sound(h.t - 0.3, "arm.mill.chalk", at, 0.5, 0.9);
        s.to(&mut h, at.off((way * 0.10).into()), 0.2, Ease::Out);
    }
    s.deed(h.t, Deed::Serve(0));
    if j.cruel < 0.5 { for _ in 0..2 { s.to(&mut h, at.off((way * 0.05 + Vec3::Y * 0.06).into()), 0.2, Ease::Soft); s.to(&mut h, at.off((way * 0.014 + Vec3::Y * 0.02).into()), 0.2, Ease::Soft); } }
    let done = h.t;
    s.home(&mut h, 1.0);
    if w.awake() { s.say(done + 0.2, Voice::Victim, "back"); }
    s.heeds(w.b("seat0"), done + 0.5, 0.6, Some(w.you()), 44.0, 6.0);
    // ---- out over the sill. It does not like to: it may hold them there a moment longer
    s.eyes(0, done + 0.4, None);
    s.sees(0, done + 0.4, Some(w.you()));
    w.hangs(s, done + 0.3, 1.0, 0.50, side * 14.0, 8.0);
    let mut t = w.draws_in(s, done + 0.4, -1.75, 1);
    if s.dice.chance(0.30 + 0.5 * j.cruel) { s.say(t, Voice::Head, "holds.on"); t = w.draws_in(s, t, -1.25, 1) + 0.4 + 0.8 * j.cruel; s.shows(0, t - 1.0, 1.2, Feeling::Fear, 0.8); }
    s.sees(0, t, Some(w.you()));
    let t = w.draws_in(s, t, -2.62, 1);
    // and up, on to their feet: it stands them there as one stands a vase back on its shelf
    let e = w.moves(s, t, 0.8, UNDER, Some(Rides { z: -2.70, lift: SAT, tilt: 20.0, feet: 0.90 }), 0.0, Ease::Soft);
    if j.has & 48 != 0 {
        for (h, x) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)] { s.pin(0, h, e, 0.4, Spot::at([x * k, DOOR[1] + 0.081 * k, DOOR[2]]), 1.0, Ease::Soft); }
        s.seat(0, e + 0.1, 0.45, Spot::at([0.0, DOOR[1] + 0.52 * k, DOOR[2] + 0.12]), Quat::from_rotation_x(-0.30), Ease::Soft);
        s.stands(0, e + 0.55, 0.55, j.tall, Spot::at(DOOR), 0.0, 0.0, Ease::Soft);
    } else { s.seat(0, e, 0.7, Spot::at([0.0, DOOR[1] + 0.09 * k, DOOR[2]]), Quat::from_rotation_x(0.06), Ease::Soft); }
    s.fight(0, e + 0.6, 0.6, 0.15);
    s.sound(e + 0.2, "arm.mill.lick", Spot::at([0.0, 0.3, -3.1]), 0.5, 1.1);
    let r = w.moves(s, e + 0.9, 1.4, REST, None, 0.0, Ease::Soft);
    w.hangs(s, e + 0.8, 1.4, 0.0, 0.0, 0.0);
    s.heeds(w.b("seat0"), e + 1.2, 0.6, None, 44.0, 6.0);
    for b in BALEEN { s.go(w.b(b), Dof::RZ, e + 1.0, 1.4, 0.0, Ease::Soft); }
    for i in 0..5 { s.lamp(i, e + 1.2, 0.8, 0.45); }
    s.say(e + 1.0, Voice::Head, "goodbye");
    let t = (e + 1.8).max(r - 0.3);
    s.sound(t - 0.4, "arm.mill.clip", Spot::at([1.2, 0.8, -2.0]), 0.7, 1.0);
    s.deed(t, Deed::Pass(1));
    t.max(r)
}

/// What is said there. Whoever hangs from the palate has beautiful manners, and one question.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "greets", temper: Temper::Any, text: "Good evening. Please don't get up." },
    Line { who: Voice::Head, about: "greets", temper: Temper::Exact, text: "Good evening. You are number {no}. I am only the one who asks." },
    Line { who: Voice::Head, about: "greets", temper: Temper::Fond, text: "There you are. Is that comfortable? It has been told to be careful." },
    Line { who: Voice::Head, about: "greets", temper: Temper::Sour, text: "Yes, I hang like this. One gets used to it. You have your own to get used to." },
    Line { who: Voice::Head, about: "name", temper: Temper::Any, text: "And what are you called? Take your time. It is the last time somebody writes it down." },
    Line { who: Voice::Head, about: "name", temper: Temper::Exact, text: "Name, and what for. One word will do for each." },
    Line { who: Voice::Head, about: "name", temper: Temper::Soft, text: "Would you tell me your name? I like to have heard it once from the person." },
    Line { who: Voice::Head, about: "misread", temper: Temper::Any, text: "Forgive me, I read them upside down. It is a nine." },
    Line { who: Voice::Head, about: "misread", temper: Temper::Exact, text: "That was the one before you. You are heavier." },
    Line { who: Voice::Head, about: "last", temper: Temper::Any, text: "Everybody says so. Lean back, please." },
    Line { who: Voice::Head, about: "last", temper: Temper::Fond, text: "You have been no trouble at all. Shut your eyes, if you like. I do." },
    Line { who: Voice::Head, about: "last", temper: Temper::Sour, text: "That's all from me. Feet together. Mind the lamp." },
    Line { who: Voice::Head, about: "last", temper: Temper::Soft, text: "It is dark for a moment, and then it isn't. I have never been further than here." },
    Line { who: Voice::Head, about: "in", temper: Temper::Any, text: "Do come in. There is a rail on both sides. It gives a little under the foot." },
    Line { who: Voice::Head, about: "in", temper: Temper::Fond, text: "On your own feet! How nice. Do come in, come in, mind your head." },
    Line { who: Voice::Head, about: "stops", temper: Temper::Any, text: "Quite all right. Stand still, then. It comes to the same thing." },
    Line { who: Voice::Head, about: "stops", temper: Temper::Exact, text: "Most people stop at that lamp. It has been allowed for." },
    Line { who: Voice::Head, about: "turn", temper: Temper::Any, text: "Would you face the way you came? I like people to have seen the door." },
    Line { who: Voice::Head, about: "sit", temper: Temper::Any, text: "And now if you would sit. It is just behind your knees." },
    Line { who: Voice::Head, about: "floor", temper: Temper::Any, text: "I do apologise for the chain. It is for people one cannot lift." },
    Line { who: Voice::Head, about: "floor", temper: Temper::Exact, text: "Hands flat, please. They always put the hands out. It is the wrists that go." },
    Line { who: Voice::Head, about: "holds", temper: Temper::Any, text: "You may hold on as long as you like. That is what they are for." },
    Line { who: Voice::Head, about: "holds", temper: Temper::Fond, text: "Good teeth, aren't they? Everybody has held on to those." },
    Line { who: Voice::Head, about: "halves", temper: Temper::Any, text: "There is a good deal of you. We'll do it in two halves and add up." },
    Line { who: Voice::Head, about: "beg", temper: Temper::Any, text: "One moment, please. Somebody has asked for you back." },
    Line { who: Voice::Head, about: "out", temper: Temper::Any, text: "I am crossing it out. You will always see that there was one. I am sorry." },
    Line { who: Voice::Head, about: "holds.on", temper: Temper::Any, text: "Now then. Let go. Let go of them. It does not often have to give anything back." },
    Line { who: Voice::Head, about: "goodbye", temper: Temper::Any, text: "Good evening. Do tell people it is not true, what they say." },
    Line { who: Voice::Head, about: "goodbye", temper: Temper::Soft, text: "Good evening. I should walk quickly, if I were you, and not look at the lift." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "Hello? I think I've been put down on the wrong floor." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Talks, text: "You there! Is this repairs? There's a smell, like a cellar. Is that usual?" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Proud, text: "I shall wait here. Somebody will come for me. Somebody always comes." },
    Line { who: Voice::Victim, about: "wet", temper: Temper::Any, text: "Something touched my foot. Is there an animal down here?" },
    Line { who: Voice::Victim, about: "wet", temper: Temper::Warns, text: "Why are you looking past me? What's behind me? What is it?" },
    Line { who: Voice::Victim, about: "name", temper: Temper::Any, text: "{name}. It's {name}. With one of those at the end that you don't hear." },
    Line { who: Voice::Victim, about: "name", temper: Temper::Fights, text: "What are you? What's wrong with your head? Get it off me, get this off!" },
    Line { who: Voice::Victim, about: "name", temper: Temper::Bargains, text: "I'll tell you anything you like if you let me sit up." },
    Line { who: Voice::Victim, about: "stamp", temper: Temper::Any, text: "That won't come off. Will that come off? It isn't mine, that dress." },
    Line { who: Voice::Victim, about: "stamp", temper: Temper::Pleads, text: "Please. There's been a mistake with the paper. Would you look at the paper again?" },
    Line { who: Voice::Victim, about: "stamp", temper: Temper::Numb, text: "Is it further, from here? Or is this it?" },
    Line { who: Voice::Victim, about: "walks", temper: Temper::Any, text: "Oh. Do people go in there?" },
    Line { who: Voice::Victim, about: "walks", temper: Temper::Proud, text: "I can walk, thank you. I have always walked." },
    Line { who: Voice::Victim, about: "stops", temper: Temper::Any, text: "No. I don't think I will. I'm sorry to be difficult. I'd like to go back now." },
    Line { who: Voice::Victim, about: "chain", temper: Temper::Any, text: "What's that on the floor? It's coming this way." },
    Line { who: Voice::Victim, about: "drag", temper: Temper::Any, text: "Take my hand! You're standing right there, take my hand!" },
    Line { who: Voice::Victim, about: "drag", temper: Temper::Fights, text: "Get it off my leg! I'll walk! I said I'd walk!" },
    Line { who: Voice::Victim, about: "holds", temper: Temper::Any, text: "I've got it. I've got hold. Don't let them pull again, just tell them not to pull." },
    Line { who: Voice::Victim, about: "holds", temper: Temper::Numb, text: "There are marks here. Somebody's hands have been here before." },
    Line { who: Voice::Victim, about: "inside", temper: Temper::Any, text: "I can see you through the gaps. Can you see me? Knock, if you can see me." },
    Line { who: Voice::Victim, about: "inside", temper: Temper::Talks, text: "It's warm. That's the horrid part. I hadn't thought it would be warm." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Any, text: "They came? Who came? Did they say my name?" },
    Line { who: Voice::Victim, about: "back", temper: Temper::Warns, text: "There are more of them. Down there, on hooks. They asked me to tell somebody." },
];
