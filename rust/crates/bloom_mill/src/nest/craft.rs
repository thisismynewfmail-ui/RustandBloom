//! What they came in: a ring of ribs round a thing like a skull seen from above, with three claws to stand on and an iris below that opens. When it is in the air an inner ring turns in it, against the outer one, and
//! there is a light behind its ribs; from below one sees mostly that.
//!
//! Its middle is at nought; it looks along -z; it is eleven metres across.

use super::flesh::{meander, runes};
use super::stuff as N;
use crate::kit::{Bench, F};
use crate::rig::{Pose, Rig};
use crate::shapes::curve;
use glam::Vec3;
use std::f32::consts::TAU;

pub const WIDE: f32 = 5.5;
const RIBS: usize = 18;
const LEAVES: usize = 7;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn craft() -> Rig {
    let mut k = Bench::new(0xC2AF7);
    let b = &mut k;
    // ---- the outer ring: vertebrae, lying round
    for i in 0..RIBS * 2 {
        let (a0, a1) = (i as f32 / (RIBS * 2) as f32 * TAU, (i + 1) as f32 / (RIBS * 2) as f32 * TAU);
        let p = |a: f32, r: f32, y: f32| v(a.sin() * r, y, -a.cos() * r);
        let (a, c) = (p(a0, 4.75, 0.0), p(a1, 4.75, 0.0));
        b.cone(a.lerp(c, -0.04).into(), a.lerp(c, 0.96).into(), 0.56, 0.44, 8, if i % 2 == 0 { N::CHITIN } else { N::RIBBED });
        if i % 2 == 0 {
            // a rib from there over the top to the middle, and one under it that ends in the air
            b.gut(&curve(&[p(a0, 4.9, 0.30), p(a0, 4.1, 1.05), p(a0, 2.7, 1.45), p(a0, 1.2, 1.50)], 3).iter().enumerate().map(|(i, q)| (*q, 0.17 - 0.010 * i as f32)).collect::<Vec<_>>(), 6, N::BONE);
            b.gut(&curve(&[p(a0, 4.9, -0.25), p(a0 + 0.10, 5.45, -0.55), p(a0 + 0.24, 5.35, -1.15), p(a0 + 0.34, 4.85, -1.55)], 3).iter().enumerate().map(|(i, q)| (*q, 0.15 - 0.014 * i as f32)).collect::<Vec<_>>(), 6, N::BONE_RIBS);
        }
        if i % 4 == 1 { let q = p((a0 + a1) * 0.5, 5.26, 0.05); b.slit(q.into(), [q.x, 0.0, q.z], [0.0, 1.0, 0.0], 0.62, 0.10, N::CHITIN, N::SLIT); }
    }
    // skin between the ribs, thin enough for the light behind it
    for i in 0..RIBS { let (a0, a1) = (i as f32 / RIBS as f32 * TAU, (i + 1) as f32 / RIBS as f32 * TAU); if i % 3 == 2 { continue } let p = |a: f32, r: f32, y: f32| v(a.sin() * r, y, -a.cos() * r); for w in [(4.55f32, 0.62f32, 3.3f32, 1.20f32), (3.3, 1.20, 1.5, 1.40)] { b.quad([p(a0, w.0, w.1), p(a1, w.0, w.1), p(a1, w.2, w.3), p(a0, w.2, w.3)], Some(Vec3::Y), if i % 2 == 0 { N::RESIN } else { N::HIDE }); b.quad([p(a0, w.0, w.1), p(a1, w.0, w.1), p(a1, w.2, w.3), p(a0, w.2, w.3)], Some(Vec3::NEG_Y), N::AMBER); } }
    // ---- the head in the middle: a crown, two horns laid back, an eye before
    b.loft(&[([0.0, 0.95, 0.0], [3.0, 3.0], 2.2), ([0.0, 1.55, 0.05], [2.7, 2.9], 2.2), ([0.0, 2.10, 0.25], [1.7, 2.1], 2.2), ([0.0, 2.36, 0.45], [0.7, 0.9], 2.2)], [0.0, 1.0, 0.0], 14, N::SCALES);
    b.lathe([0.0, 0.70, 0.0], [0.0, 1.0, 0.0], &[[1.62, 0.0], [1.74, 0.14], [1.58, 0.30]], 20, N::BRONZE).draw(F::Skin, |t, d| meander(t, 6, Some(N::RUNE), d.f()));
    for s in [-1.0f32, 1.0] {
        b.gut(&curve(&[v(s * 0.70, 2.0, -0.35), v(s * 1.55, 2.65, 0.35), v(s * 1.95, 2.55, 1.75), v(s * 1.45, 2.25, 3.05), v(s * 0.75, 2.45, 3.85)], 4).iter().enumerate().map(|(i, q)| (*q, 0.27 * (1.0 - i as f32 / 17.5) + 0.02)).collect::<Vec<_>>(), 8, N::BONE_RIBS);
        for (x, y, r) in [(0.42f32, 1.78f32, 0.15f32), (0.80, 1.60, 0.11), (0.62, 1.38, 0.08)] { b.eye([s * x, y, -1.18 + 0.22 * x], [s * 0.35, 0.15, -1.0], r, N::BONE, N::GLARE); }
    }
    for i in 0..5 { b.cone([0.0, 2.25 - 0.06 * i as f32, 0.6 + 0.55 * i as f32], [0.0, 2.95 - 0.16 * i as f32, 1.0 + 0.62 * i as f32], 0.13, 0.02, 5, N::BONE); }
    // ---- the inner ring, with the signs on it
    b.part("inner", [0.0, 0.10, 0.0], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[3.30, 0.0], [3.55, 0.08], [3.55, 0.30], [3.30, 0.40]], 24, N::BRONZE).draw(F::Skin, |t, d| { let s = (t.h / 7).max(1); runes(t, (1, 1), (t.w / (7 * s)).max(1), s, false, N::RUNE, (d.f() * 9e4) as u64) });
        k.ring([0.0, 0.18, 0.0], 9, 3.42, |k, i| { k.eye([0.0, -0.22, 0.0], [0.0, -1.0, -0.1], 0.13, N::CHITIN, if i % 3 == 0 { N::RUNE } else { N::SLIT }); k.lamp([0.0, -0.5, 0.0], [0.66, 0.42, 1.0], 7.0); });
        for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.gut(&[(v(a.sin() * 1.3, 0.55, a.cos() * 1.3), 0.12), (v(a.sin() * 2.5, 0.30, a.cos() * 2.5), 0.09), (v(a.sin() * 3.35, 0.20, a.cos() * 3.35), 0.07)], 6, N::CHITIN); }
    });
    // ---- the iris underneath, in leaves that slide over one another; and what is behind it
    // (a lip, open in the middle)
    b.skin(&[Bench::round(v(0.0, 0.10, 0.0), Vec3::NEG_Y, 1.62, 18), Bench::round(v(0.0, 0.05, 0.0), Vec3::NEG_Y, 1.98, 18), Bench::round(v(0.0, -0.16, 0.0), Vec3::NEG_Y, 1.94, 18), Bench::round(v(0.0, -0.22, 0.0), Vec3::NEG_Y, 1.62, 18)], [false, false], N::CHITIN);
    b.part("core", [0.0, 0.18, 0.0], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[1.45, 0.0], [1.05, 0.10], [0.0, 0.13]], 16, N::HOLD); k.lamp([0.0, -0.8, 0.0], [0.50, 1.0, 0.86], 12.0); });
    for i in 0..LEAVES {
        let a = i as f32 / LEAVES as f32 * 360.0;
        let r = a.to_radians();
        b.part_r(&format!("leaf{i}"), [r.sin() * -1.62, -0.17, r.cos() * -1.62], [0.0, a, 0.0], |k| { let y = -0.02 * (i % 2) as f32; let q = [v(-0.78, y, 0.0), v(0.78, y, 0.0), v(0.30, y - 0.10, 1.72), v(-0.30, y - 0.10, 1.72)]; k.quad(q, Some(Vec3::NEG_Y), N::SCALES); k.quad(q, Some(Vec3::Y), N::HUSK); k.gut(&[(v(0.0, y - 0.03, 0.05), 0.06), (v(0.0, y - 0.13, 1.66), 0.02)], 5, N::BONE); });
    }
    // ---- three claws to stand on
    for i in 0..3 {
        let a = i as f32 / 3.0 * 360.0 + 60.0;
        let r = a.to_radians();
        b.part_r(&format!("claw{i}"), [r.sin() * -3.9, -0.30, r.cos() * -3.9], [0.0, a, 0.0], |k| {
            k.gut(&curve(&[v(0.0, 0.1, 0.0), v(0.0, -0.75, -0.75), v(0.0, -1.6, -0.55), v(0.0, -2.28, -0.95)], 3).iter().enumerate().map(|(i, q)| (*q, 0.26 - 0.018 * i as f32)).collect::<Vec<_>>(), 8, N::RIBBED);
            for s in [-1.0f32, 0.0, 1.0] { k.gut(&[(v(0.0, -2.10, -0.90), 0.12), (v(s * 0.35, -2.24, -1.25), 0.10), (v(s * 0.62, -2.34, -1.75), 0.02)], 6, N::BONE); }
            k.gut(&[(v(0.0, -2.10, -0.88), 0.11), (v(0.0, -2.30, -0.30), 0.02)], 6, N::BONE);
        });
    }
    // ---- and what trails after it
    let base = b.now();
    for i in 0..5 { let a = (i as f32 + 0.5) / 5.0 * TAU; let at = [a.sin() * 2.55, -0.10, a.cos() * 2.55]; b.part(&format!("tail{i}"), at, |k| { k.gut(&curve(&[Vec3::ZERO, v(0.0, -0.9, 0.12), v(0.0, -1.7, 0.35), v(0.0, -2.35, 0.25)], 3).iter().enumerate().map(|(i, q)| (*q, 0.085 - 0.007 * i as f32)).collect::<Vec<_>>(), 6, N::VIOLET_RINGS); }); }
    let _ = base;
    Rig::of(k)
}
/// `open`: how far its iris is, 0 .. 1; `flies`: 0 it stands on its claws .. 1 they are drawn in; `lean`: which way it leans, by how it goes (metres a second, in its own room); `glows`: how brightly it shines.
pub fn pose_craft(r: &Rig, p: &mut Pose, now: f32, open: f32, flies: f32, lean: Vec3, glows: f32) {
    let b = r.bone("inner");
    p.turn(b, Vec3::Y, (now * (6.0 + 60.0 * flies)) % 360.0);
    p.turn(0, Vec3::X, (lean.z * 1.5).clamp(-14.0, 14.0));
    p.turn(0, Vec3::Z, (-lean.x * 1.5).clamp(-14.0, 14.0));
    for i in 0..LEAVES { p.turn(r.bone(&format!("leaf{i}")), Vec3::X, 104.0 * open); }
    p.grow[r.bone("core") as usize] = Vec3::splat(0.75 + 0.25 * open + 0.02 * (now * 9.0).sin() * open);
    for i in 0..3 { p.turn(r.bone(&format!("claw{i}")), Vec3::X, 68.0 * flies); }
    for i in 0..5 { let k = now * 1.7 + i as f32 * 1.26; p.turn(r.bone(&format!("tail{i}")), Vec3::X, 13.0 * k.sin() + 10.0 * flies); p.turn(r.bone(&format!("tail{i}")), Vec3::Z, 9.0 * (k * 0.77).cos()); }
    for l in &mut p.lamp { *l = 0.15 + 0.85 * glows; }
}
