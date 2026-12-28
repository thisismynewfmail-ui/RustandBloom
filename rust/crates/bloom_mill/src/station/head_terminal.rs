//! The terminal. A desk on a windpipe, two lungs under it, and behind it a back whose ribs are drawers full of cards. Whoever knows it all sits in a lower jaw: forty type bars for
//! teeth, and what they strike comes out under her chin like a tongue, over them, and down into a basket. She does not have to look it up; it is held before her eyes.
//!
//! What the numbers of a job mean: `much` what it comes to (`sum`), how much a day, more or less than nought (`way`), how many are on the books (`staff`), how many seconds (`file`); `kind` nothing.
//! `Now::state`: 1 somebody is at work round it.

use super::head_till::{backbone, dress, fine, Dress};
use super::throat::{self, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::body::J;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};

pub const MAKE: Make = Make {
    id: "terminal",
    name: "attended terminal",
    sort: Sort::Head,
    room: [1.3125, 0.875, 1.9375],
    options: with_shared![
        Choice { id: "sum", name: "What has been taken?", about: "Only the teeth on the right. The last one twice.", takes: takes::HEAD },
        Choice { id: "way", name: "Is it a good house?", about: "Seven drawers, a day to each, and then one long stroke.", takes: takes::HEAD },
        Choice { id: "staff", name: "Who is on the books?", about: "A card for each. The last one is hers.", takes: takes::HEAD },
        Choice { id: "find", name: "Look for somebody", about: "It is held before her eyes until she has found them.", takes: takes::HEAD },
        Choice { id: "none", name: "Look for nobody", about: "All the drawers, and nothing in any of them.", takes: takes::HEAD },
        Choice { id: "print", name: "Have it printed", about: "Torn off, and held out between the teeth.", takes: takes::HEAD },
        Choice { id: "file", name: "File", about: "In, stamped, and back.", takes: takes::HEAD },
        Choice { id: "empty", name: "Nobody in it", about: "Paper runs round the roller, and there is nothing on it.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.12, 24.0, 10.0, 3.1],
};
/// The end of the neck: `berths::seat_at` has the same.
const NECK: P3 = [0.0, 1.094, 0.05];
/// How high the desk is.
const DESK: f32 = 0.80;
/// So many pieces the paper is in, and how long each is.
const SLATS: usize = 11;
const SLAT: f32 = 0.076;
/// How a jaw goes round: where the n-th of forty teeth stands, and which way it looks (degrees from straight ahead, towards her left hand less than nought).
fn tooth(i: f32) -> (Vec3, f32) {
    let a = (i - 19.5) * 5.05;
    let r = a.to_radians();
    (Vec3::new(0.262 * r.sin(), 0.0, 0.015 - 0.335 * r.cos()), a)
}
/// The way of the paper: out of the gullet under her chin, over the roller and the front teeth, down before the desk and into the basket.
fn tongue() -> Vec<Vec3> {
    crate::shapes::curve(&[Vec3::new(0.0, 0.975, -0.005), Vec3::new(0.0, 1.030, -0.090), Vec3::new(0.0, 1.050, -0.160), Vec3::new(0.0, 1.038, -0.250), Vec3::new(0.0, 1.000, -0.350), Vec3::new(0.0, 0.915, -0.425), Vec3::new(0.0, 0.790, -0.452), Vec3::new(0.0, 0.640, -0.456), Vec3::new(0.0, 0.440, -0.450)], 6)
}
/// Where a piece of paper is that has come so far, in pieces: its middle, and how far it leans (degrees about x).
fn slat(way: &[Vec3], s: f32) -> (Vec3, f32) {
    let (p, d) = crate::shapes::along(way, (s + 0.5) * SLAT);
    (p, d.y.atan2(-d.z).to_degrees())
}
/// The rail that the finder runs on (across, and from the wall); where it is parked; how long its arm is, and how far it swings to bring what it has before her eyes.
const RAIL: [f32; 2] = [0.455, 0.055];
const PARK: f32 = 1.62;
const REACH: f32 = 0.575;
const SWING: f32 = 50.5;
const DRAWERS: [&str; 10] = ["drawer0", "drawer1", "drawer2", "drawer3", "drawer4", "drawer5", "drawer6", "drawer7", "drawer8", "drawer9"];
const GANGS: [&str; 10] = ["teeth0", "teeth1", "teeth2", "teeth3", "teeth4", "teeth5", "teeth6", "teeth7", "teeth8", "teeth9"];
const PAPER: [&str; SLATS] = ["tip.paper0", "tip.paper1", "tip.paper2", "tip.paper3", "tip.paper4", "tip.paper5", "tip.paper6", "tip.paper7", "tip.paper8", "tip.paper9", "tip.paper10"];
/// The way a drawer comes out: at whose height its back end is, which side, how far round and how far down it looks.
fn drawer(i: usize) -> (P3, P3) {
    let q = if i & 1 == 0 { 1.0f32 } else { -1.0 };
    let row = (i / 2) as f32;
    ([q * (0.178 + 0.010 * (row - 2.0).abs()), 1.075 + row * 0.158, 0.322], [-9.0 - row * 1.5, -q * (46.0 - row * 3.0), 0.0])
}

fn build(k: &mut Bench, s: &Spec) {
    let d = dress(s);
    let paper = S::ENAMEL.weave(crate::paint::Weave::Cast).lit(1.18).rust(0.0, 4.0).grain(0.25).edge(0.0).run(0.0);
    // ---- a foot, a windpipe; it parts, and there are two lungs
    k.taper([0.0, 0.0, 0.05], [1.06, 0.66], [0.0, 0.055, 0.05], [0.98, 0.58], d.iron);
    k.lathe([0.0, 0.05, 0.02], [0.0, 1.0, 0.0], &[[0.200, 0.0], [0.150, 0.05], [0.110, 0.10], [0.130, 0.13], [0.106, 0.17], [0.124, 0.205], [0.100, 0.245], [0.118, 0.28], [0.098, 0.32], [0.122, 0.36], [0.110, 0.40], [0.150, 0.48], [0.215, 0.60], [0.300, 0.69]], 9, if s.house == 1 { S::BLACK_IRON.lit(1.3) } else { S::GULLET.rust(0.08, 6.0) });
    k.both(|k| {
        k.gut(&[(Vec3::new(0.08, 0.50, 0.04), 0.052), (Vec3::new(0.17, 0.545, 0.10), 0.044), (Vec3::new(0.27, 0.53, 0.13), 0.040)], 7, if s.house == 1 { S::HOSE } else { S::GULLET.rust(0.08, 6.0) });
    });
    for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
        k.part(["lung0", "lung1"][i], [q * 0.315, 0.545, 0.13], |k| {
            k.loft(&[([0.0, 0.050, 0.0], [0.10, 0.10], 2.2), ([q * 0.010, 0.0, 0.0], [0.23, 0.20], 2.4), ([q * 0.022, -0.050, 0.0], [0.21, 0.185], 2.4), ([q * 0.030, -0.095, 0.0], [0.29, 0.24], 2.4), ([q * 0.040, -0.145, 0.0], [0.26, 0.215], 2.4), ([q * 0.048, -0.195, 0.0], [0.33, 0.265], 2.4), ([q * 0.054, -0.245, 0.0], [0.30, 0.24], 2.4), ([q * 0.058, -0.300, 0.005], [0.35, 0.27], 2.4), ([q * 0.060, -0.350, 0.01], [0.30, 0.23], 2.4), ([q * 0.050, -0.400, 0.02], [0.13, 0.11], 2.2)], [0.0, -1.0, 0.0], 9, if s.house == 1 { S::RUBBER } else { S::HIDE.lit(0.85) });
            k.lathe([q * 0.048, -0.205, -0.115], [0.0, 0.0, -1.0], &[[0.098, 0.0], [0.108, 0.012], [0.108, 0.036], [0.092, 0.040], [0.088, 0.020]], 10, d.trim);
        });
        // (what turns in it is not a bellows)
        k.part(["fan0", "fan1"][i], [q * 0.363, 0.340, -0.005], |k| {
            for a in 0..5 { k.turned([0.0; 3], [0.0, 0.0, a as f32 * 72.0], |k| { k.plate([0.0, 0.0, 0.0], &[[0.010, 0.012], [0.040, 0.082], [-0.006, 0.086], [-0.014, 0.012]], 0.006, S::STEEL.rust(0.05, 4.0)); }); }
            k.lathe([0.0, 0.0, 0.010], [0.0, 0.0, -1.0], &[[0.022, 0.0], [0.022, 0.018], [0.010, 0.028]], 7, d.trim);
        });
    }
    // ---- the desk
    k.turned([0.0, DESK - 0.026, 0.0], [90.0, 0.0, 0.0], |k| {
        k.plate([0.0, DESK - 0.026, 0.0], &[[-0.65, 0.40], [0.65, 0.40], [0.655, -0.10], [0.60, -0.27], [0.46, -0.385], [0.20, -0.425], [-0.20, -0.425], [-0.46, -0.385], [-0.60, -0.27], [-0.655, -0.10]], 0.052, d.top).clad(F::Skin, d.trim);
    });
    // ---- the lower jaw: bone, gum; forty bars in it, four to a part
    let arch = |r: f32, y: f32, thick: f32, from: f32, to: f32, n: usize| -> Vec<(Vec3, f32)> { (0..=n).map(|i| { let (p, _) = tooth(from + (to - from) * i as f32 / n as f32); (Vec3::new(p.x * r, y, 0.015 + (p.z - 0.015) * r), thick) }).collect() };
    let mut bone = vec![(Vec3::new(0.250, 1.010, 0.200), 0.024), (Vec3::new(0.290, 0.930, 0.140), 0.034), (Vec3::new(0.284, 0.855, 0.080), 0.044)];
    bone.extend(arch(1.0, DESK + 0.018, 0.042, 38.0, 1.0, 12));
    bone.extend([(Vec3::new(-0.284, 0.855, 0.080), 0.044), (Vec3::new(-0.290, 0.930, 0.140), 0.034), (Vec3::new(-0.250, 1.010, 0.200), 0.024)]);
    k.gut(&bone, 7, d.bone);
    k.gut(&arch(1.0, DESK + 0.056, 0.024, 40.0, -1.0, 14), 6, if s.house == 1 { S::HOSE } else { S::SINEW });
    // (where the jaw is hung)
    k.both(|k| { k.gut(&[(Vec3::new(0.250, 1.010, 0.200), 0.030), (Vec3::new(0.215, 1.050, 0.270), 0.026), (Vec3::new(0.120, 1.060, 0.350), 0.030)], 6, d.bone); });
    for (g, n) in GANGS.into_iter().enumerate() {
        let (at, a) = tooth(g as f32 * 4.0 + 1.5);
        k.part_r(n, [at.x, DESK + 0.058, at.z], [0.0, -a, 0.0], |k| {
            for i in 0..4 {
                let (p, b) = tooth(g as f32 * 4.0 + i as f32);
                let o = Quat::from_rotation_y(a.to_radians()) * (p - at);
                // (the front ones are long and narrow, those behind broad)
                let back = (a.abs() / 100.0).clamp(0.0, 1.0);
                let high = 0.128 - 0.030 * back + [0.006, -0.004, 0.003, -0.002][(g + i) % 4];
                k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y((a - b).to_radians()), Vec3::new(o.x, 0.0, o.z)), |k| {
                    k.gut(&[(Vec3::new(0.0, -0.010, 0.002), 0.0125), (Vec3::new(0.0, high * 0.50, -0.010), 0.0130 + 0.002 * back), (Vec3::new(0.0, high, 0.004), 0.0095)], 4, d.bone);
                    k.taper([0.0, high - 0.004, 0.004], [0.017, 0.016], [0.0, high + 0.022, 0.012], [0.019, 0.007], S::STEEL.rust(0.0, 4.0));
                });
            }
        });
    }
    // ---- the roller under her chin; what is written goes over it
    k.part("roller", [0.0, 1.018, -0.160], |k| { k.tube([-0.125, 0.0, 0.0], [0.125, 0.0, 0.0], 0.0285, 9, S::RUBBER); k.tube([-0.150, 0.0, 0.0], [0.150, 0.0, 0.0], 0.010, 6, S::STEEL); });
    k.both(|k| { k.gut(&[(Vec3::new(0.150, 1.018, -0.160), 0.017), (Vec3::new(0.160, 0.930, -0.150), 0.011), (Vec3::new(0.165, DESK - 0.005, -0.120), 0.020)], 6, d.trim); });
    k.part("bar", [0.0, 1.060, -0.158], |k| { k.cube([0.0, 0.0, 0.0], [0.235, 0.012, 0.016], S::BLADE); k.both(|k| { k.gut(&[(Vec3::new(0.115, 0.0, 0.0), 0.006), (Vec3::new(0.152, -0.015, -0.002), 0.006), (Vec3::new(0.152, -0.042, -0.002), 0.007)], 4, S::STEEL); }); });
    let way = tongue();
    for (i, n) in PAPER.into_iter().enumerate() {
        let (p, lean) = slat(&way, i as f32);
        k.part_r(n, p.into(), [lean, 0.0, 0.0], |k| fine(k, 3.0, |k| {
            let (w, l) = (0.170 * 3.0, (SLAT + 0.010) * 3.0);
            let holes = k.dice.fork("lines");
            let mut dice = holes;
            k.sheet([w * 0.5, 0.0, l * 0.5], [-w, 0.0, 0.0], [0.0, 0.0, -l], paper).draw(F::Skin, |t, _| {
                // (what stands on it runs along the paper, line by line; the holes at both edges are for the pins)
                for v in 0..t.h {
                    if v % 3 == 1 { for x in [0, t.w - 1] { t.put(x, v, [0; 4]); } }
                    if v % 2 == 0 { let from = 2; let to = t.w - 2 - dice.int(0, 6); let mut x = from; while x < to { let l = dice.int(1, 3); for i in 0..l { if x + i < to { t.put(x + i, v, [44, 40, 42, 255]); } } x += l + 1; } }
                }
            });
        }));
    }
    // the basket
    for i in 0..5 { let x = (i as f32 - 2.0) * 0.066; k.gut(&[(Vec3::new(x, 0.60, -0.405), 0.006), (Vec3::new(x, 0.48, -0.425), 0.007), (Vec3::new(x * 0.9, 0.395, -0.470), 0.007), (Vec3::new(x, 0.45, -0.535), 0.006), (Vec3::new(x * 1.1, 0.545, -0.560), 0.004)], 4, d.bone); }
    k.gut(&[(Vec3::new(-0.155, 0.600, -0.405), 0.009), (Vec3::new(0.155, 0.600, -0.405), 0.009)], 4, d.iron);
    k.gut(&[(Vec3::new(-0.150, 0.60, -0.405), 0.006), (Vec3::new(-0.165, 0.555, -0.52), 0.006), (Vec3::new(-0.13, 0.535, -0.560), 0.006), (Vec3::new(0.13, 0.535, -0.560), 0.006), (Vec3::new(0.165, 0.555, -0.52), 0.006), (Vec3::new(0.150, 0.60, -0.405), 0.006)], 4, d.trim);
    k.both(|k| { k.beam([0.12, 0.60, -0.40], [0.12, DESK - 0.04, -0.36], 0.014, 0.010, d.iron); });
    // ---- behind her: a back, and ribs that are drawers
    k.taper([0.0, 0.055, 0.36], [0.42, 0.14], [0.0, DESK, 0.37], [0.60, 0.12], d.iron);
    k.loft(&[([0.0, DESK - 0.02, 0.395], [0.66, 0.085], 3.4), ([0.0, 1.20, 0.400], [0.74, 0.080], 3.4), ([0.0, 1.62, 0.400], [0.68, 0.080], 3.0), ([0.0, 1.84, 0.385], [0.36, 0.080], 2.6), ([0.0, 1.90, 0.370], [0.14, 0.060], 2.4)], [0.0, 1.0, 0.0], 10, d.iron);
    backbone(k, &[([0.0, 0.84, 0.345], 0.112), ([0.0, 1.20, 0.352], 0.104), ([0.0, 1.55, 0.350], 0.094), ([0.0, 1.84, 0.300], 0.080), ([0.0, 1.94, 0.160], 0.060)], [0.0, 0.0, -1.0], d.bone, S::SINEW_DARK);
    for (i, n) in DRAWERS.into_iter().enumerate() {
        let (at, deg) = drawer(i);
        let q = at[0].signum();
        // (the rib it hangs from goes round over it)
        k.within(Affine3A::from_rotation_translation(crate::kit::turn(deg), at.into()), |k| {
            k.gut(&[(Vec3::new(-q * 0.10, 0.070, 0.085), 0.015), (Vec3::new(-q * 0.02, 0.077, 0.03), 0.021), (Vec3::new(q * 0.03, 0.076, -0.09), 0.019), (Vec3::new(q * 0.02, 0.070, -0.185), 0.015), (Vec3::new(-q * 0.05, 0.062, -0.235), 0.006)], 5, d.bone);
            for x in [-0.052f32, 0.052] { k.cube([x, 0.0, 0.0], [0.008, 0.100, 0.260], d.iron); }
            k.cube([0.0, -0.053, 0.0], [0.112, 0.008, 0.260], d.iron);
        });
        k.part_r(n, at, deg, |k| {
            k.cube([0.0, -0.043, 0.0], [0.090, 0.008, 0.270], S::STEEL.rust(0.10, 5.0));
            k.cube([0.0, 0.0, -0.138], [0.108, 0.108, 0.014], d.trim);
            k.cube([0.0, 0.018, -0.147], [0.066, 0.034, 0.006], d.card);
            k.gut(&[(Vec3::new(-0.020, -0.022, -0.146), 0.005), (Vec3::new(0.0, -0.036, -0.166), 0.007), (Vec3::new(0.020, -0.022, -0.146), 0.005)], 4, S::STEEL);
            cards(k, &d);
        });
    }
    // ---- the finder: it runs up and down a rail at her right hand, with an arm that hangs until it is wanted, and brings a card before her eyes
    k.tube([RAIL[0], DESK - 0.01, RAIL[1]], [RAIL[0], 1.815, RAIL[1]], 0.012, 6, S::STEEL);
    k.lathe([RAIL[0], DESK, RAIL[1]], [0.0, 1.0, 0.0], &[[0.030, -0.006], [0.028, 0.010], [0.016, 0.022]], 7, d.trim);
    k.gut(&[(Vec3::new(RAIL[0], 1.810, RAIL[1]), 0.016), (Vec3::new(RAIL[0] - 0.03, 1.875, RAIL[1] + 0.09), 0.013), (Vec3::new(0.26, 1.87, 0.31), 0.015), (Vec3::new(0.12, 1.80, 0.385), 0.020)], 5, d.bone);
    let finder = k.part("finder", [RAIL[0], PARK, RAIL[1]], |k| {
        k.lathe([0.0, -0.035, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.029, 0.012], [0.029, 0.058], [0.020, 0.070]], 7, d.trim);
        k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.012), (Vec3::new(0.030, 0.012, -0.180), 0.0095), (Vec3::new(0.022, 0.010, -0.380), 0.0085), (Vec3::new(0.0, 0.0, -REACH + 0.014), 0.006)], 5, d.bone);
        k.gut(&[(Vec3::new(0.0, 0.012, -0.01), 0.004), (Vec3::new(0.030, 0.026, -0.180), 0.0045), (Vec3::new(0.0, 0.010, -REACH + 0.03), 0.003)], 4, d.gut);
        k.cube([0.0, -0.004, -REACH], [0.026, 0.022, 0.014], S::STEEL);
        k.lathe([0.030, 0.026, -0.330], [-0.2, -0.3, -1.0], &[[0.009, 0.0], [0.016, 0.012], [0.017, 0.030]], 6, d.iron);
        k.lathe([0.0265, 0.0205, -0.348], [-0.2, -0.3, -1.0], &[[0.012, 0.0], [0.010, 0.012]], 6, d.lamp.lit(1.2));
        k.lamp([0.01, -0.01, -0.44], d.rgb, 0.9);
    });
    k.on(finder, |k| k.part_r("card", [0.0, -0.012, -REACH - 0.004], [0.0, -SWING, 0.0], |k| k.moved([0.0, -0.040, 0.0], |k| a_card(k, &d))));
    k.part("leaf", [0.254, 1.10, 0.23], |k| k.moved([0.0, 0.040, 0.0], |k| a_card(k, &d)));
    k.part("page", [0.0, 0.990, -0.335], |k| fine(k, 3.0, |k| {
        let mut dice = k.dice.fork("page");
        k.sheet([0.255, 0.0, 0.0], [-0.51, 0.0, 0.0], [0.0, 0.0, -0.78], paper).draw(F::Skin, |t, _| for v in (2..t.h - 2).step_by(2) { let to = t.w - 2 - dice.int(0, 7); let mut x = 2; while x < to { let l = dice.int(1, 4); for i in 0..l { if x + i < to { t.put(x + i, v, [44, 40, 42, 255]); } } x += l + 1; } });
    }));
    // ---- two pads at her temples, and on each a hook for a lid
    for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
        let pad = k.part(["tip.pad0", "tip.pad1"][i], [q * 0.262, 1.030, 0.180], |k| {
            // (it is as long again below, in its sheath: some have their temples higher up)
            k.tube([0.0, -0.215, 0.0], [0.0, 0.01, 0.0], 0.0105, 5, S::ROD);
            k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(q * 0.045, 0.110, -0.030), 0.013), (Vec3::new(q * 0.040, 0.230, -0.100), 0.012), (Vec3::new(q * 0.012, 0.300, -0.130), 0.010)], 6, S::STEEL);
            k.lathe([q * 0.012, 0.300, -0.130], [-q, 0.0, 0.0], &[[0.014, -0.012], [0.024, 0.0], [0.040, 0.012], [0.040, 0.026], [0.026, 0.032]], 8, S::RUBBER);
        });
        k.on(pad, |k| k.part(["tip.hook0", "tip.hook1"][i], [q * 0.010, 0.335, -0.140], |k| {
            k.tube([-q * 0.012, 0.0, 0.0], [q * 0.012, 0.0, 0.0], 0.010, 6, d.trim);
            k.gut(&[(Vec3::ZERO, 0.0055), (Vec3::new(q * 0.004, 0.024, -0.100), 0.0050), (Vec3::new(-q * 0.030, 0.030, -0.205), 0.0042), (Vec3::new(-q * 0.100, 0.018, -0.234), 0.0036), (Vec3::new(-q * 0.108, 0.002, -0.218), 0.0016)], 4, S::BLADE);
        }));
    }
    let _ = throat::throat_in(k, 0, NECK, true, s.house);
    k.lathe([0.0, DESK, NECK[2]], [0.0, 1.0, 0.0], &[[0.105, -0.01], [0.080, 0.030], [0.060, 0.070], [0.066, 0.110], [0.050, 0.150]], 9, if s.house == 1 { S::BLACK_IRON.lit(1.3) } else { S::GULLET.rust(0.08, 6.0) });
    k.block([0.0, 0.0, 0.05], [1.0, 0.70, 0.62]);
    k.block([0.0, 0.70, 0.0], [1.30, 0.12, 0.84]);
}
/// What is in a drawer: cards on edge, a tab here and there.
fn cards(k: &mut Bench, d: &Dress) {
    let m = d.card;
    let edge = d.ink;
    fine(k, 2.0, |k| { k.cube([0.0, -0.012, 0.0], [0.156, 0.150, 0.500], m).draw(F::Top, |t, dice| { for v in 0..t.h { let dark = v % 2 == 1; for u in 0..t.w { if dark { t.lift(u, v, -3.4); } else if dice.chance(0.10) { t.put(u, v, edge); } } } }); });
}
/// One of them.
fn a_card(k: &mut Bench, d: &Dress) {
    let ink = d.ink;
    let m = S::ENAMEL.weave(crate::paint::Weave::Cast).lit(1.1).rust(0.0, 4.0).grain(0.25).edge(0.0).run(0.0);
    fine(k, 4.0, |k| { k.cube([0.0, 0.0, 0.0], [0.48, 0.32, 0.012], m).draw(F::Front, |t, dice| lines(t, dice, ink)).draw(F::Back, |t, dice| lines(t, dice, ink)); });
}
fn lines(t: &mut crate::paint::Tile, dice: &mut crate::dice::Dice, ink: [u8; 4]) {
    for v in (1..t.h - 1).step_by(2) { let mut x = 1; let to = t.w - 1 - if v > 2 { dice.int(0, 6) } else { dice.int(3, 8) }; while x < to { let l = dice.int(1, 4); for i in 0..l { if x + i < to { t.put(x + i, v, [ink[0] / 2 + 20, ink[1] / 2 + 18, ink[2] / 2 + 18, 255]); } } x += l + 1; } }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far out her temples are, how much higher or lower than most have them, and how far down a lid begins, by what she is made like.
fn temples(class: u8) -> [f32; 2] {
    match class { 0 => [0.180, -0.020], 1 => [0.150, 0.010], 3 => [0.214, 0.006], 4 => [0.180, 0.205], _ => [0.172, 0.0] }
}
/// The face of a pad by itself is so far from the middle.
const PAD: f32 = 0.242;
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// How far the arm of the finder hangs down, and how far a hook stands off.
const HANGS: f32 = -82.0;
const OFF: f32 = 27.0;

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let m = &n.heads[0];
    let seed = crate::dice::mix(n.seed as u64 ^ 0x7E47);
    let c = n.clock + (seed % 1000) as f32 * 0.29;
    let awake = m.awake();
    let on = awake as u8 as f32;
    let (fear, quiet) = (soft((m.fear - 0.35) / 0.3) * on, soft((m.mute - 0.62) / 0.16) * on);
    let stare = since(n.clocks.stare, 0.35, 1.4) * on;
    let near = since(n.clocks.near, 0.12, 1.5);
    let works = soft(n.state * 1.4) * on * (1.0 - quiet);
    // ---- the teeth. Now and then one lifts, and lies down; every so often there is half a line of something that nobody has asked for, and it stops in the middle of a word when somebody comes
    let slot = c * 11.0;
    let (turn, u) = (slot.floor(), slot.fract());
    let dice = |k: u64| crate::dice::at(turn as i32, k as i32, seed);
    let every = 21.0 + (seed >> 9) as f32 % 27.0;
    let line = { let x = c.rem_euclid(every); (x < 0.9 + 1.2 * crate::dice::at((c / every) as i32, 5, seed)) as u8 as f32 };
    // (and whatever she says is written down as she says it)
    let says = ((line * (1.0 - near)).max(works * (dice(1) < 0.36) as u8 as f32) * (1.0 - stare)).max(soft(m.talk * 1.6) * 0.7) * (1.0 - quiet) * (dice(2) < 0.78) as u8 as f32;
    let hit = if u < 0.34 { soft(u / 0.34) } else if u < 0.80 { 1.0 - soft((u - 0.34) / 0.46) } else { 0.0 };
    let gang = (dice(3) * 10.0) as usize;
    let cross = soft((m.cross - 0.3) / 0.4) * on * (1.0 - quiet);
    let bites = { let x = (c / 3.4 + (seed >> 17) as f32 % 7.0 * 0.1).fract() * 3.4; let one = |a: f32| if x > a && x < a + 0.32 { if x < a + 0.05 { 1.0 } else { 1.0 - soft((x - a - 0.05) / 0.27) } } else { 0.0 }; 27.0 * one(0.0).max(one(0.42)).max(0.32) };
    for (i, g) in GANGS.into_iter().enumerate() {
        let b = rig.bone(g);
        let idle = soft((stir(c * 0.23 + i as f32 * 3.1, seed ^ i as u64) - 0.62) * 5.0) * 13.0 * on * (1.0 - stare);
        let half = [17.0, 8.0, 22.0, 5.0, 12.0, 25.0, 9.0, 19.0, 6.0, 14.0][i];
        let mut v = idle * (1.0 - quiet) + if awake { 0.0 } else { half };
        if gang == i { v += hit * says * if n.clocks.night > 0.6 { 26.0 } else { 40.0 }; }
        // (whoever has given up writes one figure, again and again)
        if i == 6 && quiet > 0.0 { let x = (c * 0.5).fract(); v += quiet * 40.0 * if x < 0.02 { soft(x / 0.02) } else { 1.0 - soft((x - 0.02) / 0.05) }; }
        // afraid, they stand anyhow, and chatter; cross, all of them bite at once, and there is nothing between them; whoever has given up has let them sink
        v += fear * (10.0 + 13.0 * stir(c * 0.8 + i as f32 * 2.7, seed ^ (100 + i as u64))) + cross * bites - 5.0 * quiet;
        // looked at, the jaw closes: they stand up straight, and close together
        p.turn(b, Vec3::X, v * (1.0 - 0.7 * stare) - 7.0 * stare + stir(c * 14.0, seed ^ (90 + i as u64)) * 3.2 * fear);
        p.slide(b, Vec3::Y * (0.010 * stare - 0.004 * (1.0 - on)));
    }
    p.turn(rig.bone("roller"), Vec3::X, stir(c * 0.6, seed ^ 20) * 5.0 + says * hit * 6.0);
    // ---- the paper trembles in what comes out of the lungs
    let gust = (0.35 + 0.65 * soft(stir(c * 0.35, seed ^ 21) + 0.5) + 1.6 * fear) * (1.0 - 0.8 * quiet);
    for (i, n) in PAPER.into_iter().enumerate() {
        let b = rig.bone(n);
        let low = ((i as f32 - 4.0) / 6.0).clamp(0.0, 1.0);
        p.turn(b, Vec3::X, stir(c * 1.7 - i as f32 * 0.35, seed ^ 22) * 5.0 * low * gust);
        p.slide(b, Vec3::Y * (0.5 + 0.5 * stir(c * 1.7 - i as f32 * 0.35, seed ^ 23)) * 0.016 * low * gust);
    }
    // ---- drawers: while somebody works there, now one and now another
    for (i, d) in DRAWERS.into_iter().enumerate() {
        let x = soft((stir(c * 0.31 + i as f32 * 5.3, seed ^ (40 + i as u64)) - 0.48) * 5.0);
        p.slide(rig.bone(d), Vec3::NEG_Z * (0.125 * x * works + 0.004 * fear * (0.5 + 0.5 * stir(c * 15.0, seed ^ (50 + i as u64)))));
    }
    // ---- the lungs, slowly, or as fast as it is afraid; and what turns in them
    let breath = |r: f32| { let x = (c * r).fract(); if x < 0.42 { soft(x / 0.42) } else { 1.0 - soft((x - 0.42) / 0.58) } };
    let b = if awake { breath(0.20) * (1.0 - fear) + breath(0.62) * fear } else { breath(0.07) * 0.35 };
    for (i, (l, f)) in [("lung0", "fan0"), ("lung1", "fan1")].into_iter().enumerate() {
        let k = 0.95 + 0.11 * b * [1.0, 0.86][i];
        p.grow[rig.bone(l) as usize] = Vec3::new(k, 0.985 + 0.03 * b, k);
        p.turn(rig.bone(f), Vec3::Z, (n.run * if awake { 410.0 } else { 70.0 } * [1.0, -0.93][i]).rem_euclid(360.0));
        p.slide(rig.bone(f), Vec3::NEG_Z * 0.012 * b);
    }
    // ---- pads and hooks stand off; further when somebody looks
    let [x, up] = temples(m.class);
    for i in 0..2 {
        let q = [1.0f32, -1.0][i];
        let pad = rig.bone(["tip.pad0", "tip.pad1"][i]);
        // (whoever is afraid holds on to them)
        let gap = 0.034 * (1.0 - 0.85 * fear) + 0.030 * stare + 0.05 * (1.0 - on) + 0.004 * stir(c * 0.5, seed ^ (60 + i as u64));
        p.slide(pad, Vec3::new(-q * (PAD - x - gap).max(0.0), if m.there { up } else { 0.0 }, 0.0));
        p.turn(rig.bone(["tip.hook0", "tip.hook1"][i]), Vec3::X, OFF + 14.0 * stare + 9.0 * soft((stir(c * 0.4, seed ^ (70 + i as u64)) - 0.4) * 3.0) * on);
    }
    // ---- the finder hangs, and looks about a little
    let f = rig.bone("finder");
    p.turn(f, Vec3::X, HANGS + stir(c * 0.3, seed ^ 80) * 3.0);
    p.turn(f, Vec3::Y, stir(c * 0.21, seed ^ 81) * 16.0 * on);
    for n in ["card", "leaf", "page"] { p.grow[rig.bone(n) as usize] = Vec3::splat(GONE); }
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == f) { p.lamp[l] = 0.25 + 0.55 * soft(n.clocks.night * 2.0); }
}

// ------------------------------------------------------------------------------------------------ what it does with it

struct Desk<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Throat,
    m: Manner,
    k: f32,
    teeth: [Id; 10],
    paper: [Id; SLATS],
    drawers: [Id; 10],
    roller: Id,
    bar: Id,
    finder: Id,
    card: Id,
    leaf: Id,
    page: Id,
    pads: [Id; 2],
    hooks: [Id; 2],
    way: Vec<Vec3>,
    /// how many pieces have come out by now
    fed: f32,
    temple: [f32; 2],
}
impl<'a> Desk<'a> {
    fn of(rig: &'a Rig, j: &'a Job, k: f32) -> Desk<'a> {
        let b = |n: &str| rig.bone(n);
        let mind = throat::mind(j);
        Desk { rig, j, q: Throat::of(rig, 0), m: Manner::of(&mind), k, teeth: GANGS.map(b), paper: PAPER.map(b), drawers: DRAWERS.map(b), roller: b("roller"), bar: b("bar"), finder: b("finder"), card: b("card"), leaf: b("leaf"), page: b("page"), pads: [b("tip.pad0"), b("tip.pad1")], hooks: [b("tip.hook0"), b("tip.hook1")], way: tongue(), fed: 0.0, temple: temples(mind.class) }
    }
    fn secs(&self, v: f32) -> f32 {
        self.m.secs(v * self.k)
    }
    /// All of it belongs to the score, and stands as it does by itself when nobody moves it.
    fn begins(&self, s: &mut Score) {
        for b in self.teeth.into_iter().chain(self.paper).chain(self.drawers).chain([self.finder, self.card, self.leaf, self.page]).chain(self.pads).chain(self.hooks) { s.mine(b); }
        for b in [self.card, self.leaf, self.page] { s.set(b, Dof::Size, -1.0); }
        s.set(self.finder, Dof::RX, HANGS);
        for i in 0..2 { let q = [1.0f32, -1.0][i]; s.set(self.pads[i], Dof::X, -q * (PAD - self.temple[0] - 0.036).max(0.0)); s.set(self.pads[i], Dof::Y, self.temple[1]); s.set(self.hooks[i], Dof::RX, OFF); }
    }
    fn there(&self, s: &mut Score, b: Id, t: f32, on: bool) {
        s.go(b, Dof::Size, t, 0.01, if on { 0.0 } else { -1.0 }, Ease::Line);
    }
    fn user(&self, j: J) -> Spot {
        Spot::Of(throat::user(self.rig), j, Vec3::ZERO)
    }
    fn front(&self, i: usize) -> Spot {
        Spot::On(self.drawers[i], Vec3::new(0.0, 0.03, -0.10))
    }
    // ---- the paper
    /// So many pieces come out, or (less than nought) are drawn in again. Says when.
    fn feeds(&mut self, s: &mut Score, t: f32, long: f32, by: f32) -> f32 {
        if by.abs() < 1e-3 { return t; }
        let n = SLATS as f32;
        let steps = (by.abs() / 0.5).ceil().max(1.0) as usize;
        let rest: Vec<(Vec3, f32)> = (0..SLATS).map(|i| slat(&self.way, i as f32)).collect();
        for (i, b) in self.paper.into_iter().enumerate() {
            let mut was = (i as f32 + self.fed + 0.5).rem_euclid(n) - 0.5;
            for k in 0..steps {
                let at = t + long * k as f32 / steps as f32;
                let one = long / steps as f32;
                let mut to = was + by / steps as f32;
                // (whatever has gone down into the basket comes out again under her chin)
                if to >= n - 0.5 && was < n - 0.5 && by > 0.0 { to -= n; was -= n; }
                if to < -0.5 && by < 0.0 { to += n; was += n; }
                let put = |s: &mut Score, at: f32, long: f32, v: f32| { let (p, lean) = slat(&self.way, v.clamp(-0.5, n - 0.5)); let d = Quat::from_rotation_x(-rest[i].1.to_radians()) * (p - rest[i].0); s.go(b, Dof::Y, at, long, d.y, Ease::Line); s.go(b, Dof::Z, at, long, d.z, Ease::Line); s.go(b, Dof::RX, at, long, lean - rest[i].1, Ease::Line); };
                if (was < 0.0 && by > 0.0) || (was > n - 1.0 && by < 0.0 && k == 0) { put(s, at, 0.002, was); self.there(s, b, at, true); }
                put(s, at + 0.003, one - 0.003, to);
                was = to;
            }
        }
        self.fed += by;
        let v = s.now(self.roller, Dof::RX, t);
        s.go(self.roller, Dof::RX, t, long, v - by * 150.0, Ease::Line);
        t + long
    }
    /// It runs on until everything is where it was: what has been written falls into the basket.
    fn runs_out(&mut self, s: &mut Score, t: f32) -> f32 {
        let n = SLATS as f32;
        let left = (n - self.fed.rem_euclid(n)).rem_euclid(n);
        if left < 0.01 { return t; }
        let long = left * 0.055 + 0.08;
        s.hum(t, long, "arm.on.mill.head.paper", Spot::On(self.roller, Vec3::ZERO), 0.4, 1.2);
        let e = self.feeds(s, t, long, left);
        // (what is a score's is given back to habit within its last half second: by then all has to lie as it lay)
        s.end(e + 0.46);
        e
    }
    // ---- the teeth
    fn strikes(&self, s: &mut Score, t: f32, g: usize, hard: f32) {
        let b = self.teeth[g];
        // (those in front have the paper over them, and cannot go so far)
        let far = if (4..6).contains(&g) { 27.0 } else if (3..7).contains(&g) { 36.0 } else { 47.0 } * (0.75 + 0.25 * hard).min(1.15);
        let e = s.go(b, Dof::RX, t, 0.034, far, Ease::Hit);
        s.go(b, Dof::RX, e, 0.055, 0.0, Ease::Out);
        s.sound(e, "arm.mill.head.tooth", Spot::On(b, Vec3::Y * 0.1), 0.32 * hard, 0.84 + 0.045 * g as f32);
    }
    /// So many lines are written by these teeth, from `t` on for so long: by words, not by the clock. Whoever has given up stops in the middle of one, and the house writes the rest.
    fn types(&mut self, s: &mut Score, t: f32, long: f32, by: &[usize], lines: usize, hard: f32) -> f32 {
        let act = self.m.act(s, t, long);
        let (from, end) = (act.t, act.done);
        let hard = hard * self.m.hard;
        let twice = self.m.tells();
        let mut u = from;
        let mut last = 99;
        let mut line = 0;
        let each = (end - from) / lines.max(1) as f32;
        while u < end - 0.05 {
            if let Some([a, b]) = act.halts {
                if u > a && u < b {
                    // it stays half way up
                    let g = by[s.dice.below(by.len())];
                    s.go(self.teeth[g], Dof::RX, a, 0.4, 21.0, Ease::Oil);
                    s.go(self.teeth[g], Dof::RX, b, 0.06, 0.0, Ease::Hit);
                    act.house(s, &self.q, Spot::On(self.teeth[g], Vec3::Y * 0.1));
                    u = b + 0.05;
                    continue;
                }
            }
            let driven = act.halts.is_some_and(|h| u >= h[1]);
            let word = if driven { 9 } else { s.dice.int(1, 5) };
            for _ in 0..word {
                if u > end - 0.04 { break; }
                let mut g = by[s.dice.below(by.len())];
                if g == last { g = by[s.dice.below(by.len())]; }
                last = g;
                self.strikes(s, u, g, if driven { 1.5 } else { hard });
                if twice && s.dice.chance(0.3) { self.strikes(s, u + 0.10, g, hard); }
                u += if driven { 0.034 } else { self.secs(s.dice.range(0.048, 0.085)) };
            }
            if !driven { u += self.secs(s.dice.range(0.03, 0.13)); }
            // the end of a line: it goes on by one; whoever is afraid tears it to and fro
            if u > from + each * (line + 1) as f32 && line + 1 < lines {
                line += 1;
                let d = 0.075;
                if twice { u = self.feeds(s, u, d, 1.4); u = self.feeds(s, u + 0.02, d, -0.6); u = self.feeds(s, u + 0.02, 0.05, 0.2); } else { u = self.feeds(s, u, d, 1.0); }
                s.sound(u, "arm.mill.head.tick", Spot::On(self.roller, Vec3::ZERO), 0.25, 1.2);
            }
        }
        end.max(u)
    }
    // ---- the drawers
    fn opens(&self, s: &mut Score, t: f32, i: usize, far: f32, long: f32) -> f32 {
        let e = if self.m.is(Mood::Quiet) { Ease::Notch(3) } else { Ease::Snap };
        let e = s.go(self.drawers[i], Dof::Z, t, long, -0.190 * far, e);
        s.sound(t, "arm.mill.head.drawer", self.front(i), 0.28 * self.m.hard, 1.5 - 0.04 * i as f32);
        e
    }
    fn shuts(&self, s: &mut Score, t: f32, i: usize, long: f32) -> f32 {
        let e = s.go(self.drawers[i], Dof::Z, t, long, 0.0, Ease::Hit);
        s.sound(e - 0.02, "arm.mill.head.drawer", self.front(i), 0.34 * self.m.hard, 1.25 - 0.04 * i as f32);
        e
    }
    // ---- her
    /// The pads close on her temples, and the hooks take her lids and hold them open; she reads what she is given to read.
    fn seizes(&self, s: &mut Score, t: f32) -> f32 {
        if self.m.omits() && !self.m.is(Mood::Lost) { return t + 0.05; }
        let first = s.dice.below(2);
        let mut end = t;
        for o in 0..2 {
            let i = if o == 0 { first } else { 1 - first };
            let q = [1.0f32, -1.0][i];
            let t = t + 0.07 * o as f32;
            let e = s.go(self.pads[i], Dof::X, t, self.secs(0.20), -q * (PAD - self.temple[0]).max(0.0), Ease::Snap);
            s.sound(e - 0.04, "arm.mill.head.finger", Spot::On(self.pads[i], Vec3::new(0.0, 0.30, -0.13)), 0.3, 0.8 + 0.1 * o as f32);
            s.go(self.q.seat, Dof::RZ, e - 0.04, 0.06, -q * 1.3, Ease::Out);
            s.go(self.q.seat, Dof::RZ, e + 0.03, 0.2, 0.0, Ease::Soft);
            let e2 = s.go(self.hooks[i], Dof::RX, e - 0.05, self.secs(0.16), -4.0, Ease::Stalk);
            let e3 = s.go(self.hooks[i], Dof::RX, e2 + 0.02, 0.09, 7.0, Ease::Out);
            // (theirs left is at -x, where the second pad is)
            let eye = 1 - i;
            s.lid(0, eye, e2, 0.02, Some(0.9));
            s.lid(0, eye, e2 + 0.02, 0.09, Some(1.2));
            end = end.max(e3);
        }
        s.cue(end, What::Hurt(0.02));
        s.fight(0, t, 0.1, 0.25);
        self.q.runs(s, end - 0.1, 0.45, 0.4, false);
        end
    }
    fn lets_go(&self, s: &mut Score, t: f32) {
        if self.m.omits() && !self.m.is(Mood::Lost) { return; }
        for i in 0..2 {
            let q = [1.0f32, -1.0][i];
            let t = t + s.dice.range(0.0, 0.12);
            s.lid(0, 1 - i, t, 0.05, Some(0.35));
            s.lid(0, 1 - i, t + 0.07, 0.12, Some(1.0));
            s.lid(0, 1 - i, t + 0.24, 0.02, None);
            let e = s.go(self.hooks[i], Dof::RX, t, 0.14, OFF, Ease::Snap);
            s.go(self.pads[i], Dof::X, e - 0.05, self.secs(0.32), -q * (PAD - self.temple[0] - 0.036).max(0.0), Ease::Soft);
        }
        s.fight(0, t + 0.1, 0.3, 0.35);
    }
    /// It is said now; and she looks at whoever has asked.
    fn serves(&self, s: &mut Score, t: f32, about: &'static str) {
        s.deed(t, Deed::Serve(0));
        if throat::awake(self.j) { s.say(t, Voice::Head, about); }
        if !self.m.omits() { s.sees(0, t + 0.05, Some(self.user(J::Face))); }
    }
    /// Whoever is glad to be asked writes more than was asked for: softly, with the other hand.
    fn adds(&mut self, s: &mut Score, t: f32) -> f32 {
        if !self.m.kind() { return t; }
        let t = self.feeds(s, t + 0.10, 0.08, 1.0);
        let long = self.secs(s.dice.range(0.5, 0.9));
        s.smile(0, t, 0.3, Some(0.4));
        s.smile(0, t + long + 0.4, 0.4, Some(0.0));
        s.smile(0, t + long + 0.85, 0.02, None);
        self.types(s, t + 0.05, long, &[0, 1, 2, 3, 4], 1, 0.55)
    }
}
const RIGHT: [usize; 5] = [5, 6, 7, 8, 9];
const ALL_OF_THEM: [usize; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

/// The teeth, for the scores that all machines have in common.
struct Jaw;
impl Limb for Jaw {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let j = Job::default();
        let d = Desk::of(rig, &j, 1.0);
        if t <= 0.0 && long <= 0.0 {
            for b in d.teeth.into_iter().chain([d.card, d.leaf, d.page]) { s.mine(b); }
            for b in [d.card, d.leaf, d.page] { s.set(b, Dof::Size, -1.0); }
            for b in d.paper { s.mine(b); }
        }
        // (with nobody behind them they stand half up, as they were let go of)
        let half = [17.0, 8.0, 22.0, 5.0, 12.0, 25.0, 9.0, 19.0, 6.0, 14.0];
        for (i, b) in d.teeth.into_iter().enumerate() {
            let v = if life > 0.5 { 0.0 } else { half[i] };
            if t <= 0.0 && long <= 0.0 { s.set(b, Dof::RX, v) } else { let late = s.dice.range(0.0, 0.35) * long; s.go(b, Dof::RX, t + late, long - late, v, if life > 0.5 { Ease::Snap } else { Ease::Oil }); }
        }
        t + long
    }
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let j = Job::default();
        let d = Desk::of(rig, &j, 1.0);
        let one = |s: &mut Score, t: f32, g: usize, hard: f32| { let v = s.now(d.teeth[g], Dof::RX, t); let e = s.go(d.teeth[g], Dof::RX, t, 0.045, 42.0 * hard, Ease::Hit); s.go(d.teeth[g], Dof::RX, e, 0.10, v, Ease::Out); s.sound(e, "arm.mill.head.tooth", Spot::On(d.teeth[g], Vec3::Y * 0.1), 0.35 * hard, 0.84 + 0.045 * g as f32); };
        match i % 4 {
            // from one end of the jaw to the other
            0 => { for g in 0..10 { one(s, t + 0.045 * g as f32, g, 0.8); } t + 0.65 }
            // one, three times
            1 => { let g = s.dice.below(10); for k in 0..3 { one(s, t + 0.17 * k as f32, g, 1.0); } t + 0.65 }
            // all at once: it shuts
            2 => { for g in 0..10 { one(s, t + 0.004 * g as f32, g, 0.7); } s.cue(t + 0.05, What::Jolt(0.01)); t + 0.35 }
            _ => { for k in 0..5 { let g = s.dice.below(10); one(s, t + 0.07 * k as f32, g, 0.7); } t + 0.55 }
        }
    }
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.bone("roller"), Vec3::new(0.0, 0.0, -0.05))
    }
    /// The paper is threaded; the pads feel for her temples, and find them.
    fn fastens(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let mut d = Desk::of(rig, j, 1.0);
        for i in 0..2 {
            let q = [1.0f32, -1.0][i];
            let (b, x) = (d.pads[i], -q * (PAD - d.temple[0]).max(0.0));
            s.mine(b); s.mine(d.hooks[i]);
            s.set(b, Dof::X, 0.0); s.set(b, Dof::Y, 0.0); s.set(d.hooks[i], Dof::RX, OFF);
            let t = t + 0.08 * i as f32;
            s.go(b, Dof::Y, t, 0.26, d.temple[1], Ease::Soft);
            let e = s.go(b, Dof::X, t + 0.10, 0.24, x, Ease::Stalk);
            s.sound(e - 0.02, "arm.mill.head.finger", Spot::On(b, Vec3::new(0.0, 0.30, -0.13)), 0.35, 0.9);
            s.go(b, Dof::X, e + 0.12, 0.25, x + q * 0.036, Ease::Soft);
        }
        let e = d.feeds(s, t + 0.20, 0.55, SLATS as f32);
        s.hum(t + 0.2, 0.55, "arm.on.mill.head.paper", Spot::On(d.roller, Vec3::ZERO), 0.4, 1.0);
        e + 0.05
    }
    /// It is cut under her chin; the pads draw off.
    fn undoes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let d = Desk::of(rig, j, 1.0);
        for i in 0..2 {
            let q = [1.0f32, -1.0][i];
            let x = -q * (PAD - d.temple[0] - 0.036).max(0.0);
            s.mine(d.pads[i]); s.mine(d.hooks[i]);
            s.set(d.pads[i], Dof::X, x); s.set(d.pads[i], Dof::Y, d.temple[1]); s.set(d.hooks[i], Dof::RX, OFF);
            s.go(d.pads[i], Dof::X, t + 0.06 * i as f32, 0.35, 0.0, Ease::Soft);
            s.go(d.pads[i], Dof::Y, t + 0.30, 0.5, 0.0, Ease::Soft);
        }
        let e = s.go(d.bar, Dof::Y, t + 0.30, 0.07, -0.022, Ease::Hit);
        s.sound(e, "arm.mill.head.bar", Spot::On(d.bar, Vec3::ZERO), 0.55, 1.0);
        s.go(d.bar, Dof::Y, e + 0.05, 0.2, 0.0, Ease::Soft);
        // what hangs over the teeth goes down by itself
        for (i, b) in d.paper.into_iter().enumerate().skip(2) { s.go(b, Dof::Y, e + 0.03 * (SLATS - i) as f32, 0.10, -0.012, Ease::Out); s.go(b, Dof::Y, e + 0.03 * (SLATS - i) as f32 + 0.10, 0.3, 0.0, Ease::Soft); }
        e + 0.15
    }
    fn aside(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, until: f32) {
        if !throat::awake(j) { return; }
        let d = Desk::of(rig, j, 1.0);
        for (i, b) in d.teeth.into_iter().enumerate() { s.go(b, Dof::RX, t + 0.1 + 0.02 * i as f32, 0.3, -8.0, Ease::Soft); s.go(b, Dof::RX, until - 0.3 - 0.02 * i as f32, 0.3, 0.0, Ease::Soft); }
        // the pads are drawn off, so that one gets at her ears
        for i in 0..2 {
            let q = [1.0f32, -1.0][i];
            s.mine(d.pads[i]); s.mine(d.hooks[i]);
            let x = -q * (PAD - d.temple[0] - 0.036).max(0.0);
            s.set(d.pads[i], Dof::X, x); s.set(d.pads[i], Dof::Y, d.temple[1]); s.set(d.hooks[i], Dof::RX, OFF);
            s.go(d.pads[i], Dof::X, t + 0.1, 0.4, 0.0, Ease::Soft);
            s.go(d.hooks[i], Dof::RX, t + 0.1, 0.4, OFF + 26.0, Ease::Soft);
            s.go(d.pads[i], Dof::X, until - 0.5, 0.4, x, Ease::Soft);
            s.go(d.hooks[i], Dof::RX, until - 0.5, 0.4, OFF, Ease::Soft);
        }
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    if throat::shared(&mut s, rig, spec, j, &Jaw) { return s.done(); }
    let k = s.dice.range(0.86, 1.18);
    let mut d = Desk::of(rig, j, k);
    d.begins(&mut s);
    s.fight(0, 0.0, 0.1, 0.35);
    match MAKE.options.get(j.option as usize).map_or("", |o| o.id) {
        "sum" => sum(&mut s, &mut d),
        "way" => which_way(&mut s, &mut d),
        "staff" => staff(&mut s, &mut d),
        "find" => find(&mut s, &mut d),
        "none" => none(&mut s, &mut d),
        "print" => print(&mut s, &mut d),
        "file" => file(&mut s, &mut d),
        _ => empty(&mut s, &mut d),
    }
    s.sees(0, s.long - 0.1, None);
    s.done()
}

/// What has been taken. Two to four drawers; figures only, by the teeth on the right; and the last of them twice.
fn sum(s: &mut Score, d: &mut Desk) {
    let t = d.seizes(s, 0.02);
    let n = s.dice.int(2, 4) as usize;
    let mut which = ALL_OF_THEM;
    s.dice.shuffle(&mut which);
    let step = d.secs(s.dice.range(0.16, 0.26));
    for (o, i) in which.into_iter().take(n).enumerate() {
        let t = t + 0.02 + step * o as f32;
        let e = d.opens(s, t, i, s.dice.clone().range(0.75, 1.0), 0.15);
        s.sees(0, t + 0.06, Some(d.front(i)));
        let stays = d.secs(s.dice.range(0.55, 1.0));
        d.shuts(s, e + stays, i, 0.13);
    }
    let from = t + step * 1.1;
    let lines = s.dice.int(2, 4) as usize;
    let e = d.types(s, from, d.secs(1.15), &RIGHT, lines, 1.0);
    s.sees(0, from + 0.5, Some(Spot::On(d.roller, Vec3::ZERO)));
    // a slip, struck over
    let mut e = e;
    if s.dice.chance(0.18) { e = d.feeds(s, e + 0.05, 0.05, -0.15); for i in 0..3 { d.strikes(s, e + 0.02 + 0.045 * i as f32, 7, 1.0); } e = d.feeds(s, e + 0.17, 0.05, 0.15); }
    // the last, and again
    let g = RIGHT[s.dice.below(5)];
    d.strikes(s, e + 0.10, g, 1.3);
    d.strikes(s, e + 0.10 + d.secs(0.20), g, 1.5);
    let said = e + 0.14 + d.secs(0.20);
    d.feeds(s, said + 0.05, 0.10, 1.0);
    d.serves(s, said, "sum");
    d.lets_go(s, said + 0.08);
    let t = d.adds(s, said + 0.2).max(said + d.secs(0.35));
    let e = d.runs_out(s, t);
    s.end(e.max(said + 0.75));
}

/// What it gains or loses: seven drawers, one for every day backwards; it stops at one of them; and then one long stroke, up or down.
fn which_way(s: &mut Score, d: &mut Desk) {
    let t = d.seizes(s, 0.02);
    // (from the top down, from side to side; or round)
    let round = s.dice.chance(0.4);
    let order: Vec<usize> = if round { vec![8, 6, 4, 2, 3, 5, 7] } else { vec![9, 8, 7, 6, 5, 4, 3] };
    let stops = s.dice.below(7);
    let mut t = t + 0.03;
    for (o, i) in order.iter().copied().enumerate() {
        let e = d.opens(s, t, i, 0.9, 0.11);
        s.sees(0, t + 0.04, Some(d.front(i)));
        d.strikes(s, e, RIGHT[(o * 3 + 1) % 5], 0.9);
        let mut hold = d.secs(0.09);
        if o == stops {
            // that was the day. One tooth goes on striking it
            let w = d.secs(s.dice.range(0.25, 0.55));
            for k in 0..(w / 0.13) as usize { d.strikes(s, e + 0.12 + 0.13 * k as f32, RIGHT[(o * 3 + 1) % 5], 0.7); }
            hold += w;
        }
        d.shuts(s, e + hold + d.secs(0.10), i, 0.12);
        t = e + hold;
        if o % 2 == 1 { d.feeds(s, t, 0.05, 0.5); }
    }
    // ---- the stroke: a tooth stays down, and the paper is drawn under it
    let g = if s.dice.chance(0.5) { 3 } else { 6 };
    let up = d.j.much >= 0.0;
    let hard = (d.j.much.abs() / 60.0).clamp(0.35, 1.0);
    let b = d.teeth[g];
    let t = t + d.secs(0.14);
    let e = s.go(b, Dof::RX, t, 0.05, 37.0, Ease::Hit);
    s.sound(e, "arm.mill.head.tooth", Spot::On(b, Vec3::Y * 0.1), 0.7, 0.7);
    s.sees(0, t, Some(Spot::On(b, Vec3::Y * 0.1)));
    let long = d.secs(0.30 + 0.12 * hard);
    s.sound(e, "arm.mill.head.leaf", Spot::On(d.roller, Vec3::ZERO), 0.6, if up { 1.2 } else { 0.75 });
    let end = d.feeds(s, e, long, (1.2 + 1.6 * hard) * if up { 1.0 } else { -1.0 });
    s.go(d.q.seat, Dof::RX, e, long, if up { 4.0 } else { -8.0 }, Ease::Soft);
    s.go(d.q.seat, Dof::RX, end + 0.4, 0.5, 0.0, Ease::Soft);
    s.go(b, Dof::RX, end + 0.05, 0.10, 0.0, Ease::Out);
    let said = end + 0.02;
    d.serves(s, said, "way");
    d.lets_go(s, said + 0.10);
    let t = d.adds(s, said + 0.2).max(said + d.secs(0.4));
    let e = d.runs_out(s, t);
    s.end(e.max(said + 0.8));
}

/// Who is on the books: one drawer, and a card is turned over for each of them (`much`). The last one stays lying there. It is hers.
fn staff(s: &mut Score, d: &mut Desk) {
    let t = d.seizes(s, 0.02);
    let i = [2usize, 4, 6][s.dice.below(3)];
    let (at, deg) = drawer(i);
    let way = crate::kit::turn(deg) * Vec3::NEG_Z;
    let e = d.opens(s, t, i, 1.12, 0.18);
    s.sees(0, t, Some(d.front(i)));
    let n = (d.j.much.round() as i32).clamp(0, 14) as usize + 1;
    // (they stand in the drawer, and fall towards whoever reads them)
    let place = Vec3::from(at) + way * 0.262 + Vec3::Y * 0.052;
    let o = place - Vec3::new(0.254, 1.10, 0.23);
    let b = d.leaf;
    for (dof, v) in [(Dof::RX, 0.0), (Dof::RY, deg[1]), (Dof::X, o.x), (Dof::Y, o.y), (Dof::Z, o.z)] { s.set(b, dof, v); }
    let one = d.secs((0.26 - 0.012 * n as f32).max(0.10));
    let twice = if n > 2 && s.dice.chance(0.3) { s.dice.below(n - 1) } else { 99 };
    let mut u = e + 0.04;
    for c in 0..n {
        let last = c + 1 == n;
        for again in 0..if c == twice { 2 } else { 1 } {
            s.go(b, Dof::RX, u, 0.002, 26.0, Ease::Line);
            d.there(s, b, u + 0.002, true);
            let e = s.go(b, Dof::RX, u + 0.012, one * if last { 1.25 } else { 0.62 }, -96.0, if last { Ease::Stalk } else { Ease::In });
            s.sound(e, "arm.mill.head.ticket", Spot::On(b, Vec3::ZERO), 0.3, 1.0 + 0.03 * c as f32);
            if last { u = e; break; }
            d.strikes(s, e - 0.03, RIGHT[(c * 2 + again) % 5], 0.8);
            d.there(s, b, u + one * 0.92, false);
            u += one;
        }
    }
    // ---- she looks at it; or everywhere else
    let looks = s.dice.chance(0.6) && !d.m.omits();
    if looks { s.sees(0, u, Some(Spot::On(b, Vec3::new(0.0, 0.05, 0.0)))); s.go(d.q.seat, Dof::RY, u, 0.35, deg[1] * 0.18, Ease::Soft); } else { s.sees(0, u, Some(Spot::On(d.q.seat, Vec3::new(-at[0].signum() * 1.2, 0.2, -1.2)))); }
    let hold = d.secs(s.dice.range(0.30, 0.75));
    let said = u + hold;
    let e = d.feeds(s, u + 0.05, 0.10, 1.0);
    d.types(s, e, (hold - 0.2).max(0.15), &RIGHT[2..4], 1, 0.8);
    d.serves(s, said, "staff");
    d.lets_go(s, said + 0.10);
    s.go(d.q.seat, Dof::RY, said, 0.4, 0.0, Ease::Soft);
    // it is put back with the others, a little more slowly than it came
    let e = s.go(b, Dof::RX, said + d.secs(0.30), d.secs(0.34), 26.0, Ease::Soft);
    d.there(s, b, e, false);
    let e = d.shuts(s, e + 0.03, i, 0.16);
    let t = d.adds(s, said + 0.2).max(said + d.secs(0.4));
    let e2 = d.runs_out(s, t);
    s.end(e.max(e2) + 0.15);
}

/// Somebody by name. The finder lifts its arm, runs down the tower, past it, and back; and one card is held before her eyes until she has found them.
fn find(s: &mut Score, d: &mut Desk) {
    let f = d.finder;
    let e0 = s.go(f, Dof::RX, 0.05, d.secs(0.30), 0.0, Ease::Snap);
    s.sound(0.05, "arm.mill.head.finger", Spot::On(f, Vec3::ZERO), 0.35, 0.8);
    let t = d.seizes(s, 0.10).max(e0);
    if let Some(l) = d.rig.lamps.iter().position(|l| l.bone == f) { s.lamp(l, 0.0, 0.01, 1.0); s.lamp(l, 0.1, 0.2, 2.4); }
    // ---- wrong ones first, none or one or two
    let row = |i: usize| drawer(i).0[1] + 0.045 - PARK;
    let wrong = s.dice.weighted(&[1.0, 1.0, 0.6]);
    // (it only reaches those on its own side)
    let mut mine = [0usize, 2, 4, 6, 8];
    s.dice.shuffle(&mut mine);
    let mut u = t;
    for (o, i) in mine.into_iter().take(wrong + 1).enumerate() {
        let right = o == wrong;
        let from = s.now(f, Dof::Y, u);
        let to = row(i);
        // past it, and back
        let past = (to - from).signum() * s.dice.range(0.03, 0.10);
        let long = d.secs(0.16 + 0.28 * (to - from).abs());
        s.hum(u, long, "arm.on.mill.head.clockwork", Spot::On(f, Vec3::ZERO), 0.35, 1.5);
        let e = s.go(f, Dof::Y, u, long, to + past, if d.m.is(Mood::Quiet) { Ease::Notch(4) } else { Ease::Soft });
        let e = s.go(f, Dof::Y, e + 0.03, 0.12, to, Ease::Snap);
        s.go(f, Dof::RY, u, long, -18.0, Ease::Soft);
        s.sees(0, u, Some(Spot::On(f, Vec3::new(0.0, 0.0, -0.4))));
        let o = d.opens(s, e - 0.06, i, 1.0, 0.13);
        s.go(f, Dof::RY, o - 0.05, 0.14, 2.0, Ease::Stalk);
        let hold = d.secs(if right { 0.10 } else { s.dice.range(0.12, 0.30) });
        if !right { d.shuts(s, o + hold + 0.10, i, 0.12); s.sound(o + hold, "arm.mill.head.ticket", d.front(i), 0.25, 0.8); u = o + hold + 0.08; continue; }
        // ---- that one. It comes right out, and stands before her eyes
        s.set(d.card, Dof::RZ, 0.0);
        d.there(s, d.card, o + hold, true);
        s.sound(o + hold, "arm.mill.head.ticket", d.front(i), 0.45, 1.2);
        let up = o + hold + 0.03;
        let e = s.go(f, Dof::Y, up, 0.10, (to + 0.09).min(0.155), Ease::Out);
        d.shuts(s, e + 0.12, i, 0.14);
        let eyes = NECK[1] + 0.255 + if d.temple[1] > 0.1 { 0.26 } else { 0.0 } - PARK;
        s.go(f, Dof::Y, e, d.secs(0.34), eyes, Ease::Soft);
        u = s.go(f, Dof::RY, e, d.secs(0.36), SWING, if d.m.tells() { Ease::Snap } else { Ease::Stalk });
        s.sees(0, e + 0.1, Some(Spot::On(d.card, Vec3::ZERO)));
    }
    // ---- she reads it: from side to side, and once more; longer if it is somebody she knows
    let knows = s.dice.chance(0.3);
    let reads = d.secs(s.dice.range(0.40, 0.75)) + if knows { d.secs(0.7) } else { 0.0 };
    let mut r = u;
    let mut side = 1.0f32;
    while r < u + reads { s.sees(0, r, Some(Spot::On(d.card, Vec3::new(0.05 * side, -0.02, 0.0)))); side = -side; r += s.dice.range(0.10, 0.18); }
    if knows { s.lid(0, 0, u + reads * 0.5, 0.3, Some(0.75)); s.lid(0, 1, u + reads * 0.5, 0.3, Some(0.75)); }
    let said = u + reads;
    let long = (reads * 0.8).max(0.3);
    d.types(s, u + 0.08, long, &ALL_OF_THEM, 2, 0.9);
    d.serves(s, said, "find");
    d.lets_go(s, said + 0.12);
    // ---- it is taken away from her again
    let away = said + d.secs(if knows { 0.45 } else { 0.15 });
    let e = s.go(f, Dof::RY, away, d.secs(0.34), -14.0, Ease::Soft);
    if knows && !d.m.omits() { s.sees(0, away - 0.05, Some(Spot::On(d.card, Vec3::ZERO))); s.sees(0, e, Some(d.user(J::Face))); }
    let i = mine[wrong];
    let at = row(i);
    s.go(f, Dof::Y, away + 0.05, d.secs(0.34), (at + 0.06).min(0.155), Ease::Soft);
    let o = d.opens(s, e - 0.15, i, 1.0, 0.13);
    let e = s.go(f, Dof::Y, o.max(e), 0.12, at, Ease::In);
    d.there(s, d.card, e, false);
    d.shuts(s, e + 0.08, i, 0.13);
    let e = s.go(f, Dof::Y, e + 0.10, d.secs(0.45), 0.0, Ease::Soft);
    s.go(f, Dof::RX, e - 0.30, 0.45, HANGS, Ease::Soft);
    s.go(f, Dof::RY, e - 0.30, 0.45, 0.0, Ease::Soft);
    if let Some(l) = d.rig.lamps.iter().position(|l| l.bone == f) { s.lamp(l, e - 0.2, 0.3, 1.0); }
    let t = d.adds(s, said + 0.25).max(said + 0.5);
    let e2 = d.runs_out(s, t);
    s.end(e.max(e2) + 0.2);
}

/// There is nobody of that name. All the drawers at once, and all shut; and one stays open.
fn none(s: &mut Score, d: &mut Desk) {
    let t = d.seizes(s, 0.02);
    let mut order = ALL_OF_THEM;
    match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
    let gap = s.dice.range(0.015, 0.055);
    let left = s.dice.below(10);
    let goes = if s.dice.chance(0.4) || d.m.tells() { 2 } else { 1 };
    let mut u = t;
    for g in 0..goes {
        let quick = if g > 0 { 0.7 } else { 1.0 };
        for (o, i) in order.into_iter().enumerate() { d.opens(s, u + gap * o as f32 * quick, i, 1.0, 0.14); }
        s.cue(u + 0.12, What::Jolt(0.03));
        let mut r = u + 0.12;
        let all = u + gap * 10.0 * quick + d.secs(if g > 0 { 0.35 } else { 0.55 });
        while r < all { let i = s.dice.below(10); s.sees(0, r, Some(d.front(i))); r += s.dice.range(0.07, 0.14); }
        d.types(s, u + 0.2, (all - u - 0.25).max(0.15), &ALL_OF_THEM, 1, 0.7);
        for (o, i) in order.into_iter().enumerate() { if g + 1 == goes && i == left { continue; } d.shuts(s, all + gap * 0.6 * o as f32, i, 0.11); }
        s.cue(all + 0.12, What::Jolt(0.05));
        u = all + 0.24 + d.secs(0.10);
    }
    // ---- she looks into the one that has stayed open, and there is nothing in that either
    s.sees(0, u - 0.05, Some(d.front(left)));
    let g = if left % 2 == 0 { 1.0 } else { -1.0 };
    s.go(d.q.seat, Dof::RY, u - 0.05, d.secs(0.4), -g * 9.0, Ease::Soft);
    let said = u + d.secs(s.dice.range(0.40, 0.75));
    d.serves(s, said, "none");
    d.lets_go(s, said + 0.08);
    s.go(d.q.seat, Dof::RY, said, 0.5, 0.0, Ease::Soft);
    d.strikes(s, said - 0.08, 4, 0.6);
    let e = s.go(d.drawers[left], Dof::Z, said + d.secs(0.35), d.secs(0.55), 0.0, Ease::Soft);
    s.sound(e, "arm.mill.head.drawer", d.front(left), 0.18, 1.0);
    let e2 = d.runs_out(s, said + d.secs(0.3));
    s.end(e.max(e2) + 0.2);
}

/// A page. All of the teeth, line upon line; the paper runs out as long as an arm; the bar comes down; and it is held out between the front teeth.
fn print(s: &mut Score, d: &mut Desk) {
    let t = d.seizes(s, 0.02);
    for i in 0..s.dice.int(2, 4) as usize { let w = s.dice.below(10); let o = d.opens(s, t + 0.22 * i as f32, w, 0.9, 0.14); d.shuts(s, o + d.secs(0.7), w, 0.13); s.sees(0, t + 0.22 * i as f32, Some(d.front(w))); }
    let lines = s.dice.int(5, 7) as usize;
    let e = d.types(s, t + 0.10, d.secs(1.55), &ALL_OF_THEM, lines, 1.0);
    let e = d.feeds(s, e, 0.16, 1.5);
    // ---- the bar
    let cut = e + 0.09;
    s.go(d.bar, Dof::Y, cut - 0.07, 0.07, -0.024, Ease::Hit);
    s.go(d.bar, Dof::Y, cut + 0.06, 0.20, 0.0, Ease::Soft);
    s.sound(cut, "arm.mill.head.bar", Spot::On(d.bar, Vec3::ZERO), 0.7 * d.m.hard, 1.0);
    s.cue(cut, What::Jolt(0.02));
    let n = SLATS as f32;
    // what hangs over the teeth is the page now
    for (i, b) in d.paper.into_iter().enumerate() { if (i as f32 + d.fed + 0.5).rem_euclid(n) - 0.5 > 2.6 { d.there(s, b, cut, false); } }
    let b = d.page;
    let askew = s.dice.range(-9.0, 9.0);
    for (dof, v) in [(Dof::RX, -62.0), (Dof::RZ, 0.0), (Dof::RY, 0.0), (Dof::Y, 0.012), (Dof::Z, 0.0)] { s.set(b, dof, v); }
    d.there(s, b, cut, true);
    // the front teeth have it, and lift it towards whoever has asked
    for g in [4usize, 5] { s.go(d.teeth[g], Dof::RX, cut - 0.05, 0.08, 16.0, Ease::Hit); }
    let e = s.go(b, Dof::RX, cut + 0.05, d.secs(0.32), -12.0, if d.m.omits() { Ease::Soft } else { Ease::Snap });
    s.go(b, Dof::RY, cut + 0.05, d.secs(0.30), askew, Ease::Soft);
    s.go(b, Dof::Z, cut + 0.05, d.secs(0.32), -0.035, Ease::Soft);
    s.go(d.q.seat, Dof::RX, cut + 0.1, 0.3, 4.0, Ease::Soft);
    let said = e + d.secs(0.06);
    d.serves(s, said, "print");
    d.lets_go(s, said - 0.1);
    // it is held for a while; it trembles; and it is taken
    let hold = d.secs(s.dice.range(0.35, 0.6));
    s.go(b, Dof::RX, said, hold * 0.5, -17.0, Ease::Soft);
    s.go(b, Dof::RX, said + hold * 0.5, hold * 0.5, -12.0, Ease::Soft);
    let t = said + hold;
    s.go(b, Dof::Z, t, 0.18, -0.20, Ease::In);
    d.there(s, b, t + 0.18, false);
    s.sound(t + 0.05, "arm.mill.head.leaf", Spot::On(b, Vec3::ZERO), 0.4, 1.3);
    for g in [4usize, 5] { s.go(d.teeth[g], Dof::RX, t + 0.03, 0.10, 0.0, Ease::Out); }
    s.go(d.q.seat, Dof::RX, t, 0.4, 0.0, Ease::Soft);
    // ---- and more of it comes, and hangs down again where that was
    let t = d.adds(s, t + 0.05).max(t + 0.12);
    let left = 2.0 * n - d.fed;
    s.hum(t, left * 0.05, "arm.on.mill.head.paper", Spot::On(d.roller, Vec3::ZERO), 0.4, 1.2);
    let e = d.feeds(s, t, left * 0.05, left);
    s.end(e + 0.48);
}

/// The clerk's work: a card out, under the teeth, stamped, and back; and the next. For as long as they are at it (`much`, seconds).
fn file(s: &mut Score, d: &mut Desk) {
    let all = if d.j.much > 3.0 { d.j.much.min(60.0) } else { s.dice.range(12.0, 16.0) };
    let b = d.leaf;
    let o = Vec3::new(0.254, 1.10, 0.23);
    let mut t = 0.15;
    let mut last = 99;
    for (dof, v) in [(Dof::RX, 0.0), (Dof::RY, 0.0), (Dof::X, 0.0), (Dof::Y, 0.0), (Dof::Z, 0.0)] { s.set(b, dof, v); }
    let mut said = false;
    while t < all - 2.4 {
        let mut i = s.dice.below(10);
        if i == last { i = (i + 3) % 10; }
        last = i;
        let (at, deg) = drawer(i);
        let way = crate::kit::turn(deg) * Vec3::NEG_Z;
        let place = Vec3::from(at) + way * 0.235 + Vec3::Y * 0.055 - o;
        let e = d.opens(s, t, i, 1.0, d.secs(0.20));
        s.sees(0, t, Some(d.front(i)));
        for (dof, v) in [(Dof::RX, 0.0), (Dof::RY, deg[1]), (Dof::X, place.x), (Dof::Y, place.y - 0.05), (Dof::Z, place.z)] { s.go(b, dof, e - 0.02, 0.002, v, Ease::Line); }
        d.there(s, b, e, true);
        let e = s.go(b, Dof::Y, e + 0.01, d.secs(0.22), place.y + 0.05, Ease::Soft);
        // under the teeth
        let to = Vec3::new(0.0, 1.052, -0.205) - o;
        let long = d.secs(0.40);
        for (dof, v) in [(Dof::X, to.x), (Dof::Y, to.y), (Dof::Z, to.z), (Dof::RX, -82.0), (Dof::RY, 0.0)] { s.go(b, dof, e, long, v, Ease::Soft); }
        s.sees(0, e, Some(Spot::On(b, Vec3::ZERO)));
        let e = e + long + d.secs(s.dice.range(0.04, 0.35));
        for g in 2..8 { d.strikes(s, e + 0.003 * g as f32, g, 1.1); }
        s.sound(e + 0.03, "arm.mill.head.punch", Spot::On(d.roller, Vec3::ZERO), 0.55, 0.9);
        s.go(d.q.seat, Dof::Y, e, 0.04, -0.003, Ease::Out);
        s.go(d.q.seat, Dof::Y, e + 0.05, 0.15, 0.0, Ease::Soft);
        if !said { s.deed(e + 0.04, Deed::Serve(0)); said = true; }
        let e = e + d.secs(0.16);
        // back; or into the wrong one, and fetched out again
        let wrong = s.dice.chance(0.16);
        let homes = if wrong { vec![(i + 2) % 10, i] } else { vec![i] };
        let mut u = e;
        for (h, x) in homes.iter().copied().enumerate() {
            let (at, deg) = drawer(x);
            let way = crate::kit::turn(deg) * Vec3::NEG_Z;
            let place = Vec3::from(at) + way * 0.235 + Vec3::Y * 0.055 - o;
            if x != i { d.opens(s, u + 0.1, x, 1.0, 0.16); }
            let long = d.secs(0.38);
            for (dof, v) in [(Dof::X, place.x), (Dof::Y, place.y + 0.05), (Dof::Z, place.z), (Dof::RX, 0.0), (Dof::RY, deg[1])] { s.go(b, dof, u, long, v, Ease::Soft); }
            let e = s.go(b, Dof::Y, u + long, 0.13, place.y - 0.05, Ease::In);
            s.sound(e, "arm.mill.head.ticket", d.front(x), 0.3, 0.9);
            if h + 1 < homes.len() {
                let e = s.go(b, Dof::Y, e + d.secs(0.30), 0.14, place.y + 0.05, Ease::Snap);
                s.go(d.q.seat, Dof::RZ, e, 0.12, 3.0, Ease::Out);
                s.go(d.q.seat, Dof::RZ, e + 0.15, 0.3, 0.0, Ease::Soft);
                d.shuts(s, e + 0.05, x, 0.14);
                u = e;
            } else { d.there(s, b, e, false); d.shuts(s, e + 0.02, x, 0.14); u = e; }
        }
        // a line about it
        if s.dice.chance(0.6) { let l = d.secs(s.dice.range(0.3, 0.8)); u = d.types(s, u + 0.05, l, &ALL_OF_THEM, 1, 0.8); u = d.feeds(s, u, 0.08, 1.0); }
        t = u + d.secs(s.dice.range(0.05, 0.6));
    }
    if !said { s.deed(t, Deed::Serve(0)); }
    let e = d.runs_out(s, t + 0.1);
    s.end(e.max(t) + 0.3);
}

/// Nobody behind it. Paper runs round the roller; one tooth strikes; a drawer has a look.
fn empty(s: &mut Score, d: &mut Desk) {
    let half = [17.0, 8.0, 22.0, 5.0, 12.0, 25.0, 9.0, 19.0, 6.0, 14.0];
    for (b, v) in d.teeth.into_iter().zip(half) { s.set(b, Dof::RX, v); }
    for i in 0..2 { s.set(d.pads[i], Dof::X, 0.0); s.set(d.pads[i], Dof::Y, 0.0); }
    let n = s.dice.int(3, 6) as f32;
    let t = s.dice.range(0.05, 0.25);
    s.hum(t, n * 0.11, "arm.on.mill.head.paper", Spot::On(d.roller, Vec3::ZERO), 0.35, 0.8);
    let e = d.feeds(s, t, n * 0.11, n);
    s.deed(e, Deed::Serve(0));
    if s.dice.chance(0.6) { let g = s.dice.below(10); let b = d.teeth[g]; let e = s.go(b, Dof::RX, e + 0.05, 0.05, 45.0, Ease::Hit); s.go(b, Dof::RX, e, 0.3, half[g], Ease::Soft); s.sound(e, "arm.mill.head.tooth", Spot::On(b, Vec3::Y * 0.1), 0.4, 1.0); }
    let w = s.dice.below(10);
    let o = d.opens(s, t + 0.15, w, 0.6, 0.35);
    let e2 = d.shuts(s, o + 0.45, w, 0.4);
    // the pads come together, and there is nothing between them
    for i in 0..2 { let q = [1.0f32, -1.0][i]; let e = s.go(d.pads[i], Dof::X, 0.25 + 0.05 * i as f32, 0.4, -q * 0.10, Ease::Stalk); s.go(d.pads[i], Dof::X, e + 0.3, 0.5, 0.0, Ease::Soft); }
    let e = d.runs_out(s, e + 0.4);
    s.end(e.max(e2) + 0.2);
}

/// What comes to whoever is in it, where what is said is not a matter of what is so.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "sum", temper: Temper::Any, text: "That is what it comes to. It won't come to anything else." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Any, text: "It is written down now." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Fond, text: "There. That's not so bad, is it?" },
    Line { who: Voice::Head, about: "sum", temper: Temper::Talks, text: "I do them all in my head. There is a good deal of room there." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Pleads, text: "Is it right? Do say if it's right. I can't turn it back." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Fights, text: "Don't pull at it. It's my mouth that you are pulling at." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Numb, text: "That." },
    Line { who: Voice::Head, about: "way", temper: Temper::Any, text: "It goes up, so far." },
    Line { who: Voice::Head, about: "way", temper: Temper::Any, text: "That is today. It is a small street." },
    Line { who: Voice::Head, about: "way", temper: Temper::Fond, text: "It's been a good day. One can see it by the edge." },
    Line { who: Voice::Head, about: "way", temper: Temper::Talks, text: "I could draw you any day you like. They are all in there." },
    Line { who: Voice::Head, about: "way", temper: Temper::Pleads, text: "It will be better tomorrow. I am almost certain of it." },
    Line { who: Voice::Head, about: "way", temper: Temper::Fights, text: "It goes down because they take it away. Ask them." },
    Line { who: Voice::Head, about: "way", temper: Temper::Numb, text: "Down." },
    Line { who: Voice::Head, about: "staff", temper: Temper::Any, text: "Those are all who are down for today." },
    Line { who: Voice::Head, about: "staff", temper: Temper::Any, text: "One of them has not come. It doesn't say why." },
    Line { who: Voice::Head, about: "staff", temper: Temper::Fond, text: "They all sign so nicely." },
    Line { who: Voice::Head, about: "staff", temper: Temper::Talks, text: "I know their hands. That one was in a hurry to be gone." },
    Line { who: Voice::Head, about: "staff", temper: Temper::Pleads, text: "My name is not there, is it? Would you look for me?" },
    Line { who: Voice::Head, about: "staff", temper: Temper::Fights, text: "You can count as well as I can." },
    Line { who: Voice::Head, about: "staff", temper: Temper::Numb, text: "These." },
    Line { who: Voice::Head, about: "find", temper: Temper::Any, text: "There. It was further back than I thought." },
    Line { who: Voice::Head, about: "find", temper: Temper::Any, text: "I have it. Mind, it's old." },
    Line { who: Voice::Head, about: "find", temper: Temper::Fond, text: "I always know where that one is. There it is." },
    Line { who: Voice::Head, about: "find", temper: Temper::Talks, text: "It was behind my left ear. Everything that begins like that is behind my left ear." },
    Line { who: Voice::Head, about: "find", temper: Temper::Pleads, text: "Is it the right one? I can't see them from in front." },
    Line { who: Voice::Head, about: "find", temper: Temper::Fights, text: "That's the last time. It goes through my neck, that rail." },
    Line { who: Voice::Head, about: "find", temper: Temper::Numb, text: "There." },
    Line { who: Voice::Head, about: "none", temper: Temper::Any, text: "There is nobody of that name. There may have been." },
    Line { who: Voice::Head, about: "none", temper: Temper::Any, text: "The drawer is there, and nothing is in it." },
    Line { who: Voice::Head, about: "none", temper: Temper::Fond, text: "I'm sorry. I have looked twice." },
    Line { who: Voice::Head, about: "none", temper: Temper::Talks, text: "Nothing. It's odd. It is quite clean in there, as if somebody had wiped it." },
    Line { who: Voice::Head, about: "none", temper: Temper::Pleads, text: "I did look. I did. You can feel how empty it is." },
    Line { who: Voice::Head, about: "none", temper: Temper::Fights, text: "Who took it out? It was not I." },
    Line { who: Voice::Head, about: "none", temper: Temper::Numb, text: "Nothing." },
    Line { who: Voice::Head, about: "print", temper: Temper::Any, text: "Here. It's still warm." },
    Line { who: Voice::Head, about: "print", temper: Temper::Any, text: "Please take it. I can't shut until you have." },
    Line { who: Voice::Head, about: "print", temper: Temper::Fond, text: "I have made it neat. I hope that it's for something nice." },
    Line { who: Voice::Head, about: "print", temper: Temper::Talks, text: "It says what they told me. I read it twice while I bit it." },
    Line { who: Voice::Head, about: "print", temper: Temper::Pleads, text: "Take it, please. It pulls." },
    Line { who: Voice::Head, about: "print", temper: Temper::Fights, text: "Take it, and don't come back for another." },
    Line { who: Voice::Head, about: "print", temper: Temper::Numb, text: "There you are." },
];
