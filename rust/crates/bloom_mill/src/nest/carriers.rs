//! What people are carried about on in a nest: the racks on the rail, and the rail itself; the bearers, that have six legs and a bed; the crane over the combs.
//!
//! None of these has anybody at the reins. A bearer finds its way by the feel of the floor; a rack only knows that there is another before it.

use super::figure::{figure, shown, STANDS};
use super::flesh::{meander, roll, runes};
use super::score::LIES;
use super::stuff as N;
use crate::kit::{Bench, F, P3};
use crate::rig::{Pose, Rig};
use crate::shapes::curve;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// How far over the soles of whoever hangs in a rack the rail is. (`civ/own/nest/numbers.rs` has the same.)
pub const HANGS: f32 = 3.05;

/// A frame like the almond that saints stand in, made of black bone; it hangs by its neck from two pairs of wheels. The rail goes along x, and it goes towards -x; whoever is in it looks out along -z.
pub fn rack() -> Rig {
    let mut k = Bench::new(0x7A4C);
    let k = &mut k;
    for (i, x) in [-0.17f32, 0.17].into_iter().enumerate() {
        k.part(&format!("wheel{i}"), [x, HANGS + 0.075, 0.0], |k| for z in [-0.085f32, 0.085] { k.tube([0.0, 0.0, z - 0.02], [0.0, 0.0, z + 0.02], 0.062, 8, N::BRONZE); k.cube([0.03, 0.0, z], [0.018, 0.018, 0.05], N::BONE); });
    }
    for z in [-0.125f32, 0.125] { k.taper([0.0, HANGS - 0.26, z], [0.16, 0.03], [0.0, HANGS + 0.11, z], [0.44, 0.03], N::CHITIN); }
    k.cube([0.0, HANGS - 0.24, 0.0], [0.20, 0.09, 0.26], N::BRONZE).draw(F::Sides, |t, d| meander(t, 5, Some(N::RUNE), d.f()));
    // ---- its neck and its back: one bone over another, smaller and smaller
    let back = curve(&[Vec3::new(0.0, HANGS - 0.24, 0.02), Vec3::new(0.0, 2.52, 0.13), Vec3::new(0.0, 2.05, 0.21), Vec3::new(0.0, 1.30, 0.23), Vec3::new(0.0, 0.62, 0.21), Vec3::new(0.0, 0.02, 0.14)], 3);
    for w in back.windows(2) {
        let (a, b) = (w[0], w[1]);
        let r = 0.050 + 0.020 * ((a.y - 0.2) / 2.6).clamp(0.0, 1.0);
        k.cone(a.lerp(b, 0.08).into(), a.lerp(b, 0.86).into(), r, r * 0.74, 5, N::BONE_RIBS);
        let m = a.lerp(b, 0.45);
        k.beam(m.into(), [m.x, m.y - 0.05, m.z + r * 2.3], 0.018, 0.05, N::CHITIN);
    }
    // ---- the almond
    for s in [-1.0f32, 1.0] {
        k.gut(&curve(&[Vec3::new(s * 0.02, 2.46, 0.12), Vec3::new(s * 0.34, 2.06, 0.08), Vec3::new(s * 0.50, 1.38, 0.02), Vec3::new(s * 0.45, 0.70, 0.02), Vec3::new(s * 0.22, 0.16, 0.08), Vec3::new(0.0, -0.10, 0.12)], 2).iter().map(|p| (*p, 0.040)).collect::<Vec<_>>(), 5, N::CHITIN);
        for (y, w) in [(1.86f32, 0.40f32), (1.30, 0.50), (0.74, 0.44)] { k.gut(&[(Vec3::new(0.0, y - 0.06, 0.24), 0.026), (Vec3::new(s * w * 0.62, y - 0.03, 0.20), 0.022), (Vec3::new(s * w, y, 0.02), 0.012)], 4, N::BONE); }
    }
    k.cube_r([0.0, -0.075, 0.02], [0.30, 0.03, 0.22], [8.0, 0.0, 0.0], N::SCALES);
    // the number of whoever is in it, and what is to become of them; and a light, that is out if there is nobody
    k.cube_r([-0.37, 0.40, -0.02], [0.15, 0.22, 0.018], [0.0, 14.0, 9.0], N::BRONZE).draw(F::Front, |t, d| runes(t, (1, 1), 3, 1, true, N::RUNE, (d.f() * 900.0) as u64));
    k.part("light", [0.0, 2.30, -0.02], |k| k.eye([0.0; 3], [0.0, -0.5, -1.0], 0.045, N::CHITIN, N::AMBER));
    // ---- two claws over the breastbone
    for (n, s) in [("claw.l", -1.0f32), ("claw.r", 1.0)] {
        k.part(n, [s * 0.47, 1.36, 0.02], |k| { k.feeler(&[[0.0; 3], [-s * 0.10, 0.02, -0.17], [-s * 0.34, -0.08, -0.165]], 0.030, 0.010, 5, N::BONE); });
    }
    figure(k, &STANDS);
    Rig::of(std::mem::replace(k, Bench::new(0)))
}
/// `full`: somebody hangs in it; `far`: and is only to be seen from afar, so that it is this that shows her; `rolls`: how far it has gone.
pub fn pose_rack(r: &Rig, p: &mut Pose, full: bool, far: bool, rolls: f32) {
    for i in 0..2 { p.turn(r.bone(&format!("wheel{i}")), Vec3::Z, (rolls / 0.062).to_degrees() % 360.0); }
    for (n, s) in [("claw.l", -1.0f32), ("claw.r", 1.0)] { if !full { p.turn(r.bone(n), Vec3::Y, s * 74.0); } }
    p.grow[r.bone("light") as usize] = if full { Vec3::ONE } else { Vec3::splat(0.6) };
    shown(r, p, full && far);
}

/// The rail, through all these places, with something to hang by from the roof every few metres (`up`: how far that is there).
pub fn rail(course: &[Vec3], up: &dyn Fn(Vec3) -> f32) -> Rig {
    let mut k = Bench::new(0x7A11);
    let n = course.len();
    let step = 4;
    let at = |i: usize| course[i % n];
    for i in (0..n).step_by(step) {
        let (a, b) = (at(i), at((i + step).min(n)));
        let d = (b - a).normalize_or(Vec3::X);
        // two flanges with a web between them, as wide as a hand
        k.beam((a - d * 0.02 + Vec3::Y * 0.0).into(), (b + d * 0.02).into(), 0.13, 0.030, N::BRONZE);
        k.beam((a + Vec3::Y * 0.10 - d * 0.02).into(), (b + Vec3::Y * 0.10 + d * 0.02).into(), 0.035, 0.18, N::CHITIN);
        k.beam((a + Vec3::Y * 0.20 - d * 0.02).into(), (b + Vec3::Y * 0.20 + d * 0.02).into(), 0.10, 0.028, N::CHITIN);
        if (i / step) % 4 == 0 {
            let h = up(a);
            let side = Vec3::new(-d.z, 0.0, d.x);
            let s = if roll(0x7A11, i as i64, 1) < 0.5 { 1.0 } else { -1.0 };
            k.feeler(&[(a + Vec3::Y * 0.20).into(), (a + Vec3::Y * (0.20 + h * 0.30) + side * s * 0.16).into(), (a + Vec3::Y * (0.2 + h * 0.72) + side * s * 0.10).into(), (a + Vec3::Y * (h + 0.25) + side * s * 0.34).into()], 0.050, 0.085, 5, N::BONE_RIBS);
            k.feeler(&[(a + Vec3::Y * (0.2 + h * 0.60) + side * s * 0.12).into(), (a + Vec3::Y * (h * 0.90) - side * s * 0.10 + d * 0.3).into(), (a + Vec3::Y * (h + 0.2) - side * s * 0.30 + d * 0.5).into()], 0.030, 0.050, 4, N::TENDON);
            k.lathe((a + Vec3::Y * 0.16).into(), [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.090, 0.05], [0.050, 0.13]], 6, N::BRONZE);
        }
    }
    Rig::of(k)
}

/// How many sorts of things there are that hang on the other rails.
pub const SORTS: usize = 8;
/// What goes round on those: a hook on two wheels, and on it one of the things that the machines need. (All of them are there, and one of them is shown.)
pub fn load() -> Rig {
    let mut k = Bench::new(0x10AD);
    let b = &mut k;
    for x in [-0.13f32, 0.13] { b.tube([x, 0.075, -0.09], [x, 0.075, 0.09], 0.055, 8, N::BRONZE); }
    b.taper([0.0, -0.16, 0.0], [0.10, 0.14], [0.0, 0.10, 0.0], [0.34, 0.05], N::CHITIN);
    b.feeler(&[[0.0, -0.14, 0.0], [0.0, -0.30, 0.05], [0.03, -0.42, 0.04], [0.0, -0.50, -0.03]], 0.040, 0.022, 6, N::BONE_RIBS);
    let v = Vec3::new;
    b.part("a", [0.0, -0.46, 0.0], |k| for i in 0..3 { let a = i as f32 / 3.0 * TAU; let (x, z) = (a.cos() * 0.26, a.sin() * 0.26); k.gut(&[(v(0.0, 0.0, 0.0), 0.012), (v(x, -0.30, z), 0.012)], 4, N::TENDON); k.lathe([x, -0.30, z], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.15, 0.06], [0.17, 0.18], [0.14, 0.32]], 9, N::CHITIN); k.eye([x * 1.6, -0.46, z * 1.6], [a.cos(), 0.0, a.sin()], 0.03, N::CHITIN, N::GLARE); });
    b.part("b", [0.0, -0.46, 0.0], |k| { k.lathe([0.0, -0.02, 0.0], [0.0, -1.0, 0.0], &[[0.06, 0.0], [0.24, 0.10], [0.36, 0.34], [0.40, 0.86], [0.44, 1.02]], 14, N::GLASS); k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.12, 0.0], [0.13, 0.08], [0.05, 0.14]], 9, N::BRONZE); });
    b.part("c", [0.0, -0.46, 0.0], |k| for i in 0..4 { let y = -0.22 - i as f32 * 0.26; k.lathe([0.0, y, 0.0], [0.0, -1.0, 0.0], &[[0.30, 0.0], [0.38, 0.04], [0.38, 0.15], [0.30, 0.19]], 12, if i % 2 == 0 { N::SCALES } else { N::BRONZE_RIBS }); for s in [-1.0f32, 1.0] { k.beam([s * 0.32, 0.0, 0.0], [s * 0.32, y - 0.1, 0.0], 0.014, 0.014, N::BONE); } });
    b.part("d", [0.0, -0.46, 0.0], |k| { k.tube([-0.30, -0.52, 0.0], [0.30, -0.52, 0.0], 0.30, 12, N::CABLE); for s in [-1.0f32, 1.0] { k.lathe([s * 0.30, -0.52, 0.0], [s, 0.0, 0.0], &[[0.42, 0.0], [0.42, 0.05], [0.10, 0.08]], 12, N::BRONZE); k.beam([s * 0.36, -0.52, 0.0], [s * 0.04, 0.0, 0.0], 0.022, 0.022, N::BONE); } });
    b.part("e", [0.0, -0.46, 0.0], |k| { k.sack([0.0, 0.02, 0.0], 1.25, 0.34, N::RAWHIDE); for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.gut(&[(v(0.0, 0.0, 0.0), 0.014), (v(a.cos() * 0.34, -0.70, a.sin() * 0.34), 0.014), (v(0.0, -1.24, 0.0), 0.012)], 4, N::BONE); } });
    b.part("f", [0.0, -0.46, 0.0], |k| { for s in [-1.0f32, 1.0] { k.gut(&[(v(0.0, 0.0, 0.0), 0.012), (v(s * 0.40, -0.42, 0.0), 0.012)], 4, N::TENDON); } k.cube([0.0, -0.45, 0.0], [0.92, 0.05, 0.50], N::BRONZE); for i in 0..6 { let (x, z) = (-0.30 + 0.30 * (i % 3) as f32, -0.12 + 0.24 * (i / 3) as f32); k.lathe([x, -0.42, z], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.12, 0.05], [0.10, 0.09]], 8, N::RIBBED); k.gut(&[(v(x, -0.34, z), 0.018), (v(x + 0.03, -0.20, z), 0.010)], 4, N::CABLE); } });
    b.part("g", [0.0, -0.46, 0.0], |k| { k.cube([0.0, -0.58, 0.0], [0.72, 0.92, 0.60], N::HUSK).draw(F::Sides, |t, d| meander(t, 5, Some(N::RUNE), d.f())); k.cube([0.0, -0.40, -0.31], [0.28, 0.32, 0.02], N::HOLD); for s in [-1.0f32, 1.0] { k.beam([s * 0.38, -1.05, 0.0], [s * 0.38, -0.06, 0.0], 0.035, 0.64, N::BRONZE); } });
    b.part("h", [0.0, -0.46, 0.0], |k| for i in 0..5 { let a = i as f32 / 5.0 * TAU; let (x, z) = (a.cos() * 0.13, a.sin() * 0.13); k.ringed(&[[x, 0.0, z], [x * 1.8, -0.5, z * 1.8], [x * 1.4, -0.95, z * 1.4], [x * 2.1, -1.35 - 0.04 * i as f32, z * 2.1]], 0.05, 0.035, 0.06, 7, if i % 2 == 0 { N::VIOLET_RINGS } else { N::RINGED }); });
    Rig::of(k)
}
/// `sort`: which of them hangs there; `sway`: how it swings, degrees.
pub fn pose_load(r: &Rig, p: &mut Pose, sort: usize, sway: f32) {
    for (i, n) in ["a", "b", "c", "d", "e", "f", "g", "h"].into_iter().enumerate() {
        let b = r.bone(n);
        p.grow[b as usize] = if i == sort % SORTS { Vec3::ONE } else { Vec3::ZERO };
        if i == sort % SORTS { p.turn(b, Vec3::X, sway); }
    }
}

/// What somebody under a helmet has in her arms: where her hands are is nought, she looks along -z, and it lies against her. All of it is there, and one of it is shown: rings, a bell, a crown, cord, husks, a tray of stones,
/// a flask, an empty helmet.
pub fn armful() -> Rig {
    let mut k = Bench::new(0xA2F1);
    let b = &mut k;
    let v = Vec3::new;
    b.part("a", [0.0; 3], |k| for i in 0..4 { let y = -0.10 + i as f32 * 0.075; k.lathe([0.012 * (i as f32 * 2.1).sin(), y, -0.02], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.215, 0.012], [0.215, 0.052], [0.17, 0.064]], 12, if i % 2 == 0 { N::BRONZE } else { N::SCALES }); });
    b.part("b", [0.0; 3], |k| {
        k.lathe([0.0, -0.13, -0.03], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.19, 0.03], [0.16, 0.05]], 12, N::BRONZE);
        k.lathe([0.0, -0.08, -0.03], [0.0, 1.0, 0.0], &[[0.155, 0.0], [0.165, 0.10], [0.145, 0.27], [0.085, 0.38], [0.03, 0.42]], 14, N::GLASS);
        k.lathe([0.0, -0.06, -0.03], [0.0, 1.0, 0.0], &[[0.03, 0.0], [0.05, 0.08], [0.02, 0.16]], 7, N::AMBER);
    });
    b.part("c", [0.0; 3], |k| {
        k.lathe([0.0, 0.06, -0.03], [0.0, 1.0, 0.0], &[[0.12, 0.0], [0.15, 0.02], [0.15, 0.06], [0.12, 0.08]], 12, N::CHITIN);
        for i in 0..9 { let a = i as f32 / 9.0 * TAU; let (x, z) = (a.sin(), a.cos()); k.ringed(&[[x * 0.13, 0.08, z * 0.13 - 0.03], [x * 0.20, -0.04, z * 0.18 - 0.03], [x * 0.17, -0.20 - 0.05 * (i % 3) as f32, z * 0.15 - 0.03]], 0.018, 0.010, 0.020, 5, if i % 3 == 0 { N::HOSE } else { N::CABLE }); }
        k.eye([0.0, 0.11, -0.18], [0.0, 0.2, -1.0], 0.030, N::BONE, N::RUNE);
    });
    b.part("d", [0.0; 3], |k| for i in 0..5 {
        let (r, y, o) = (0.185 - 0.010 * (i % 2) as f32, -0.09 + 0.036 * i as f32, 0.010 * (i as f32 * 1.7).sin());
        let ring: Vec<(Vec3, f32)> = (0..=14).map(|j| { let a = j as f32 / 14.0 * TAU; (v(a.sin() * r + o, y + 0.008 * (a * 3.0 + i as f32).sin(), a.cos() * r * 0.86 - 0.03), 0.020) }).collect();
        k.gut(&ring, 5, if i % 2 == 0 { N::CABLE } else { N::TENDON });
    });
    b.part("e", [0.0; 3], |k| {
        k.loft(&[([-0.27, -0.05, -0.03], [0.09, 0.10], 2.2), ([-0.10, -0.02, -0.03], [0.12, 0.15], 2.2), ([0.12, -0.03, -0.03], [0.11, 0.15], 2.2), ([0.28, -0.08, -0.03], [0.07, 0.09], 2.2)], [0.0, 1.0, 0.0], 8, N::FOLDS);
        for (x, z, y) in [(-0.20f32, -0.12f32, -0.30f32), (0.06, -0.15, -0.38), (0.24, -0.06, -0.26)] { k.feeler(&[[x, -0.06, z], [x * 1.08, -0.18, z - 0.03], [x * 1.12, y, z]], 0.055, 0.020, 5, N::PALE); }
        for i in 0..4 { let x = -0.18 + 0.12 * i as f32; k.feeler(&[[x, 0.06, 0.04], [x + 0.02, 0.13, -0.05], [x - 0.02, 0.05, -0.16]], 0.016, 0.006, 4, N::BONE); }
    });
    b.part("f", [0.0; 3], |k| {
        k.cube([0.0, -0.10, -0.05], [0.50, 0.035, 0.32], N::HUSK);
        for s in [-1.0f32, 1.0] { k.cube([s * 0.245, -0.06, -0.05], [0.025, 0.08, 0.32], N::BRONZE).draw(F::Sides, |t, d| meander(t, 5, Some(N::RUNE), d.f())); }
        for z in [-0.205f32, 0.105] { k.cube([0.0, -0.06, z], [0.50, 0.08, 0.02], N::BRONZE); }
        for i in 0..9 { let (x, z) = ((i % 3) as f32 * 0.145 - 0.145, (i / 3) as f32 * 0.09 - 0.14); for j in 0..3 { let t = j as f32 * 2.1 + i as f32; k.cone([x, -0.085, z], [x + t.cos() * 0.045, 0.045 - 0.02 * j as f32, z + t.sin() * 0.045], 0.026, 0.003, 5, if i % 4 == 1 { N::HOLD } else { N::RUNE }); } }
    });
    b.part("g", [0.0; 3], |k| {
        k.lathe([0.0, -0.16, -0.04], [0.0, 1.0, 0.0], &[[0.06, 0.0], [0.15, 0.05], [0.17, 0.18], [0.12, 0.30], [0.05, 0.36], [0.05, 0.42]], 12, N::GLASS);
        k.lathe([0.0, -0.14, -0.04], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.13, 0.05], [0.145, 0.14], [0.0, 0.15]], 10, N::HOLD);
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; let (x, z) = (a.sin(), a.cos()); k.feeler(&[[x * 0.07, -0.18, z * 0.07 - 0.04], [x * 0.185, 0.0, z * 0.185 - 0.04], [x * 0.075, 0.21, z * 0.075 - 0.04]], 0.016, 0.010, 4, N::BONE); }
    });
    b.part("h", [0.0; 3], |k| {
        k.loft(&[([0.0, -0.09, -0.01], [0.215, 0.180], 2.3), ([0.0, -0.025, -0.035], [0.235, 0.250], 2.3), ([0.0, 0.050, -0.04], [0.205, 0.225], 2.2), ([0.0, 0.097, -0.035], [0.105, 0.120], 2.2)], [0.0, 1.0, 0.0], 12, N::CHITIN);
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.100, 0.010, -0.03], [s * 0.165, 0.050, 0.01], [s * 0.175, 0.135, 0.0]], 0.020, 0.005, 5, N::BONE_RIBS); }
        k.eye([0.0, 0.01, -0.165], [0.0, 0.1, -1.0], 0.026, N::BONE, N::GLARE);
    });
    Rig::of(k)
}
/// `sort`: which of them she has; `heaves`: how it goes up and down with her, metres.
pub fn pose_armful(r: &Rig, p: &mut Pose, sort: usize, heaves: f32) {
    for (i, n) in ["a", "b", "c", "d", "e", "f", "g", "h"].into_iter().enumerate() {
        let b = r.bone(n);
        p.grow[b as usize] = if i == sort % SORTS { Vec3::ONE } else { Vec3::ZERO };
        if i == sort % SORTS { p.slide(b, Vec3::Y * heaves); }
    }
}

/// The hips of a bearer's legs: which side, how far back.
const LEGS: [(f32, f32); 6] = [(-1.0, -0.66), (1.0, -0.66), (-1.0, 0.0), (1.0, 0.0), (-1.0, 0.66), (1.0, 0.66)];
/// Something between a stretcher and a beetle: a bed with a rim of ribs, six legs under it, and at the head end of it a thing that looks where it goes.
pub fn bearer() -> Rig {
    let mut k = Bench::new(0xBEA2);
    let bed = LIES - 0.13;
    let body = k.bone("body", [0.0; 3]);
    k.on(body, |k| {
        // the shell, from below: a keel, plates over one another
        k.loft(&[([0.0, bed - 0.16, -1.02], [0.12, 0.07], 2.2), ([0.0, bed - 0.20, -0.84], [0.27, 0.15], 2.2), ([0.0, bed - 0.24, -0.30], [0.33, 0.20], 2.2), ([0.0, bed - 0.23, 0.36], [0.32, 0.19], 2.2), ([0.0, bed - 0.17, 0.88], [0.22, 0.12], 2.2), ([0.0, bed - 0.12, 1.10], [0.07, 0.05], 2.2)], [0.0, 0.0, 1.0], 9, N::CHITIN);
        for i in 0..6 { let z = -0.80 + i as f32 * 0.32; let w = 0.60 - 0.10 * ((i as f32 - 2.4) / 3.0).abs(); k.cube_r([0.0, bed - 0.045, z], [w, 0.05, 0.36], [7.0, 0.0, 0.0], N::SCALES); }
        // what one lies on: something soft, with a hollow for the head
        k.loft(&[([0.0, bed - 0.005, -0.92], [0.17, 0.030], 2.2), ([0.0, bed, -0.60], [0.25, 0.040], 2.2), ([0.0, bed, 0.40], [0.24, 0.040], 2.2), ([0.0, bed - 0.005, 0.90], [0.15, 0.028], 2.2)], [0.0, 0.0, 1.0], 8, N::HIDE);
        k.cube_r([0.0, bed + 0.055, -0.80], [0.26, 0.05, 0.16], [-12.0, 0.0, 0.0], N::FOLDS);
        // its rim, and its tail
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.12, bed, -1.06], [s * 0.33, bed + 0.03, -0.66], [s * 0.36, bed + 0.02, 0.10], [s * 0.25, bed + 0.02, 0.80], [s * 0.05, bed + 0.02, 1.12]], 0.032, 0.022, 5, N::BONE); }
        k.feeler(&[[0.0, bed - 0.10, 1.04], [0.0, bed - 0.02, 1.34], [0.0, bed + 0.16, 1.52]], 0.055, 0.010, 5, N::RINGED);
        k.bundle([0.16, bed - 0.24, -0.72], [0.12, bed - 0.20, 0.80], 3, 0.03, 0.018, [0.12, -0.12, 0.0], N::CABLE);
        k.bundle([-0.16, bed - 0.24, -0.72], [-0.12, bed - 0.20, 0.80], 3, 0.03, 0.018, [-0.12, -0.12, 0.0], N::CABLE);
        for s in [-1.0f32, 1.0] { k.slit([s * 0.325, bed - 0.20, -0.05], [s, -0.1, 0.0], [0.0, 0.0, 1.0], 0.34, 0.028, N::CHITIN, N::SLIT); }
    });
    k.on(body, |k| {
        k.part("neck", [0.0, bed - 0.12, -0.98], |k| {
            k.feeler(&[[0.0; 3], [0.0, 0.02, -0.12], [0.0, 0.10, -0.22]], 0.085, 0.060, 6, N::RINGED);
            k.part("look", [0.0, 0.12, -0.24], |k| {
                k.loft(&[([0.0, 0.0, 0.08], [0.060, 0.050], 2.2), ([0.0, 0.03, 0.0], [0.105, 0.075], 2.2), ([0.0, 0.01, -0.12], [0.085, 0.055], 2.2), ([0.0, -0.03, -0.24], [0.030, 0.022], 2.2)], [0.0, 0.0, -1.0], 8, N::CHITIN);
                for (x, y, z) in [(0.060f32, 0.050f32, -0.100f32), (0.082, 0.030, -0.040), (0.040, 0.050, -0.165)] { for s in [-1.0f32, 1.0] { k.eye([s * x, y, z], [s * 0.7, 0.5, -0.8], 0.016, N::BONE, N::GLARE); } }
                k.both(|k| { k.feeler(&[[0.03, -0.03, -0.20], [0.08, -0.08, -0.32], [0.05, -0.16, -0.40]], 0.014, 0.004, 4, N::BONE); });
            });
        });
    });
    for (i, (s, z)) in LEGS.into_iter().enumerate() {
        k.on(body, |k| {
            let hip = k.bone(&format!("hip{i}"), [s * 0.24, bed - 0.24, z]);
            k.on(hip, |k| {
                k.cone([0.0; 3], [s * 0.12, 0.02, 0.0], 0.075, 0.055, 6, N::CHITIN);
                let thigh = k.bone(&format!("thigh{i}"), [s * 0.11, 0.02, 0.0]);
                k.on(thigh, |k| {
                    k.gut(&[(Vec3::ZERO, 0.052), (Vec3::new(s * 0.14, 0.17, 0.0), 0.062), (Vec3::new(s * 0.29, 0.31, 0.0), 0.040)], 6, N::RIBBED);
                    k.beam([s * 0.06, 0.12, 0.0], [s * 0.22, 0.33, 0.0], 0.014, 0.07, N::BONE);
                    let shin = k.bone(&format!("shin{i}"), [s * 0.29, 0.31, 0.0]);
                    k.on(shin, |k| {
                        k.gut(&[(Vec3::ZERO, 0.048), (Vec3::new(s * 0.06, -0.26, 0.0), 0.034), (Vec3::new(s * 0.10, -0.66, 0.0), 0.022), (Vec3::new(s * 0.09, -0.915, 0.0), 0.010)], 5, N::CHITIN);
                        k.cube([s * 0.02, 0.02, 0.0], [0.08, 0.07, 0.09], N::BONE);
                    });
                });
            });
        });
    }
    // ---- what holds whoever lies on it: three pairs of ribs that close over them
    k.on(body, |k| for (i, (z, w)) in [(-0.44f32, 0.34f32), (0.02, 0.33), (0.52, 0.27)].into_iter().enumerate() {
        for (n, s) in [("l", -1.0f32), ("r", 1.0)] {
            k.part(&format!("rib{i}.{n}"), [s * w, bed + 0.02, z], |k| { k.feeler(&[[0.0; 3], [s * 0.05, 0.20, 0.0], [-s * 0.08, 0.34, 0.0], [-s * (w - 0.03), 0.335, 0.0]], 0.026, 0.010, 5, N::BONE); });
        }
    });
    Rig::of(k)
}
/// `walks`: how far it has gone, metres, and how fast it goes; `shut`: how far its ribs have closed; `looks`: where it looks (left, up), -1 .. 1.
pub fn pose_bearer(r: &Rig, p: &mut Pose, walks: f32, speed: f32, shut: f32, looks: [f32; 2], now: f32) {
    let go = (speed / 1.2).clamp(0.0, 1.0);
    let ph = walks / 0.62;
    let breath = (now * 1.7).sin();
    p.slide(r.bone("body"), Vec3::new(0.0, 0.012 * breath + 0.014 * go * (ph * TAU * 2.0).sin(), 0.0));
    p.turn(r.bone("body"), Vec3::Z, 0.9 * go * (ph * TAU).sin());
    for (i, (s, _)) in LEGS.into_iter().enumerate() {
        // (three stand while three go)
        let f = (ph + if (i % 2 == 0) ^ (i / 2 == 1) { 0.0 } else { 0.5 }).rem_euclid(1.0);
        let (swing, lift) = if f < 0.55 { (1.0 - 2.0 * f / 0.55, 0.0) } else { let q = (f - 0.55) / 0.45; (-1.0 + 2.0 * q, (q * PI).sin()) };
        p.turn(r.bone(&format!("hip{i}")), Vec3::Y, -s * swing * 21.0 * go);
        p.turn(r.bone(&format!("thigh{i}")), Vec3::Z, s * (16.0 * lift * go + 1.2 * breath));
        p.turn(r.bone(&format!("shin{i}")), Vec3::Z, -s * (11.0 * lift * go + 1.2 * breath));
    }
    for i in 0..3 { for (n, s) in [("l", -1.0f32), ("r", 1.0)] { p.turn(r.bone(&format!("rib{i}.{n}")), Vec3::Z, -s * 96.0 * (1.0 - super::score::span(shut, 0.12 * i as f32, 0.6 + 0.2 * i as f32))); } }
    p.turn(r.bone("neck"), Vec3::Y, looks[0] * 34.0);
    p.turn(r.bone("look"), Vec3::X, looks[1] * 24.0 + 4.0 * (now * 0.9).sin());
}

/// What goes over the combs: a bridge from one rail to the other (`from` and `to` along z, at `high`), a carriage on it, and a neck that comes down out of that. In the nest's own room; the bridge at x = 0.
pub fn crane(from: f32, to: f32, high: f32) -> Rig {
    let mut k = Bench::new(0xC2A4);
    let mid = (from + to) * 0.5;
    k.part("bridge", [0.0, high, mid], |k| {
        let h = (to - from) * 0.5;
        for x in [-0.42f32, 0.42] { k.beam([x, 0.0, -h], [x, 0.0, h], 0.12, 0.26, N::CHITIN); k.beam([x, 0.16, -h], [x, 0.16, h], 0.20, 0.05, N::BRONZE); }
        for i in 0..=(h * 2.0 / 1.5) as i32 { let z = -h + 0.2 + i as f32 * 1.5; if z < h { k.feeler(&[[-0.42, -0.10, z], [0.0, -0.22, z + 0.35], [0.42, -0.10, z + 0.7]], 0.030, 0.030, 4, N::BONE); } }
        for z in [-h, h] { k.cube([0.0, -0.02, z], [1.3, 0.34, 0.30], N::BRONZE).draw(F::Sides, |t, d| meander(t, 6, Some(N::RUNE), d.f())); for x in [-0.5f32, 0.5] { k.tube([x, -0.24, z - 0.09], [x, -0.24, z + 0.09], 0.12, 8, N::STEEL); } }
    });
    k.part("carriage", [0.0, high, 0.0], |k| {
        k.cube([0.0, 0.30, 0.0], [1.05, 0.24, 0.66], N::CHITIN);
        k.loft(&[([0.0, 0.18, 0.0], [0.34, 0.26], 2.2), ([0.0, -0.06, 0.0], [0.26, 0.22], 2.2), ([0.0, -0.24, 0.0], [0.15, 0.15], 2.2)], [0.0, -1.0, 0.0], 8, N::RIBBED);
        k.eye([0.0, 0.10, -0.33], [0.0, -0.4, -1.0], 0.07, N::BONE, N::GLARE);
        for s in [-1.0f32, 1.0] { k.slit([s * 0.53, 0.30, 0.0], [s, 0.0, 0.0], [0.0, 0.0, 1.0], 0.36, 0.04, N::CHITIN, N::SLIT); }
    });
    // its neck: as long as it has to be (one metre of it, that is drawn out)
    k.part("neck", [0.0, high - 0.2, 0.0], |k| { for (x, z) in [(-0.09f32, -0.09f32), (0.09, -0.09), (0.09, 0.09), (-0.09, 0.09)] { k.tube([x, 0.0, z], [x, -1.0, z], 0.026, 5, N::ROD); } k.tube([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.05, 6, N::CABLE); });
    k.part("hand", [0.0, high - 1.2, 0.0], |k| {
        k.lathe([0.0, 0.50, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.20, 0.08], [0.17, 0.20], [0.09, 0.26]], 8, N::BRONZE);
        k.beam([0.0, 0.26, -0.80], [0.0, 0.26, 0.80], 0.10, 0.08, N::CHITIN);
        for (i, z) in [-0.62f32, 0.0, 0.62].into_iter().enumerate() { for (n, s) in [("l", -1.0f32), ("r", 1.0)] {
            k.part(&format!("grip{i}.{n}"), [s * 0.06, 0.25, z], |k| { k.feeler(&[[0.0; 3], [s * 0.34, 0.02, 0.0], [s * 0.42, -0.26, 0.0], [s * 0.20, -0.44, 0.0]], 0.032, 0.012, 5, N::BONE); });
        } }
        // the tray that they lie in there
        k.part("tray", [0.0; 3], |k| tray(k));
    });
    Rig::of(k)
}
/// A tray as long as somebody is, with a pane over it. (Their middle is at nought; their head towards -z.)
pub fn tray(k: &mut Bench) {
    k.loft(&[([0.0, -0.17, -0.96], [0.20, 0.045], 2.2), ([0.0, -0.18, -0.70], [0.30, 0.060], 2.2), ([0.0, -0.18, 0.70], [0.29, 0.060], 2.2), ([0.0, -0.17, 0.96], [0.18, 0.045], 2.2)], [0.0, 0.0, 1.0], 8, N::SCALES);
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.16, -0.10, -0.98], [s * 0.34, -0.09, -0.62], [s * 0.34, -0.09, 0.62], [s * 0.15, -0.10, 0.98]], 0.030, 0.030, 5, N::BRONZE); }
    k.cube([0.0, -0.125, -0.74], [0.26, 0.05, 0.16], N::FOLDS);
}
/// `at`: where the middle is of whoever it has, or of its hand if it has nobody; `shut`: how far its hand has closed; `tray`: is there one in it?
pub fn pose_crane(r: &Rig, p: &mut Pose, high: f32, at: Vec3, shut: f32, tray: bool) {
    p.slide(r.bone("bridge"), Vec3::X * at.x);
    p.slide(r.bone("carriage"), Vec3::new(at.x, 0.0, at.z));
    let hand = at.y + 0.02;
    let long = (high - 0.2 - (hand + 0.48)).max(0.1);
    p.slide(r.bone("neck"), Vec3::new(at.x, 0.0, at.z));
    p.grow[r.bone("neck") as usize] = Vec3::new(1.0, long, 1.0);
    p.slide(r.bone("hand"), Vec3::new(at.x, hand - (high - 1.2), at.z));
    for i in 0..3 { for (n, s) in [("l", -1.0f32), ("r", 1.0)] { p.turn(r.bone(&format!("grip{i}.{n}")), Vec3::Z, s * 42.0 * (1.0 - shut)); } }
    p.grow[r.bone("tray") as usize] = if tray { Vec3::ONE } else { Vec3::ZERO };
}

/// So many times over, each where it is told to be: what `Floor::pose` is given for a row of the same thing.
pub fn each(r: &Rig, n: usize, out: &mut Vec<Affine3A>, at: impl Fn(usize) -> Option<(Affine3A, Pose)>) {
    out.clear();
    for i in 0..n {
        match at(i) {
            Some((m, p)) => out.extend(r.solve(&p, &[]).bones.iter().map(|b| m * *b)),
            None => out.extend(std::iter::repeat_n(Affine3A::from_scale(Vec3::ZERO), r.bones.len())),
        }
    }
}
pub fn upright(at: P3, yaw: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), at.into())
}
