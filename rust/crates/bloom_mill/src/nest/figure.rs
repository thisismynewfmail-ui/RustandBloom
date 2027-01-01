//! Somebody, as one sees them from the other end of a hall: a few dozen sides, in the colours of whoever it is. Whoever comes near sees them themselves, and this is gone (`bloom_godot`).
//!
//! The joints are those that a grown woman has who is held like that (`cargo run -p bloom_core --example nest -- poses` prints them); the soles at nought if she stood up, metres, her front at -z.

use super::stuff as N;
use crate::kit::{Bench, Hers, P3};
use crate::rig::{Pose, Rig};
use crate::shapes::curve;
use glam::Vec3;

/// Where everything of them is: her right side; the left is the same the other way round.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub head: P3,
    pub chest: P3,
    pub hips: P3,
    pub elbow: P3,
    pub hand: P3,
    pub knee: P3,
    pub foot: P3,
    /// how far her face looks up from level, degrees
    pub up: f32,
}
pub const STANDS: Joints = Joints { head: [0.0, 1.50, -0.01], chest: [0.0, 1.22, 0.02], hips: [0.0, 0.92, 0.0], elbow: [0.23, 1.10, 0.03], hand: [0.27, 0.86, -0.04], knee: [0.09, 0.49, -0.02], foot: [0.10, 0.07, 0.03], up: 0.0 };

/// Her, on three parts of their own (`her.skin`, `her.hair`, `her.cloth`), so that she can be taken away.
pub fn figure(k: &mut Bench, j: &Joints) {
    let v = |p: P3| Vec3::from(p);
    let (head, chest, hips) = (v(j.head), v(j.chest), v(j.hips));
    let up = (head - chest).normalize_or(Vec3::Y);
    let shoulder = |s: f32| chest + up * 0.13 + Vec3::X * s * 0.155;
    let hip = |s: f32| hips + Vec3::X * s * 0.085;
    let m = |p: P3, s: f32| Vec3::new(p[0] * s, p[1], p[2]);
    let skin = k.bone("her.skin", [0.0; 3]);
    k.on(skin, |k| {
        // the head: an egg, a neck, a nose to say which way it looks
        k.turned(j.head, [j.up, 0.0, 0.0], |k| {
            let at = |x: f32, y: f32, z: f32| [head.x + x, head.y + y, head.z + z];
            k.loft(&[(at(0.0, -0.105, -0.028), [0.060, 0.060], 2.2), (at(0.0, -0.060, -0.012), [0.112, 0.132], 2.2), (at(0.0, 0.010, 0.0), [0.140, 0.172], 2.2), (at(0.0, 0.075, 0.004), [0.124, 0.156], 2.2), (at(0.0, 0.112, 0.006), [0.056, 0.068], 2.2)], [0.0, 1.0, 0.0], 8, N::OWN);
            k.taper(at(0.0, -0.030, -0.088), [0.022, 0.020], at(0.0, 0.012, -0.082), [0.012, 0.008], N::OWN);
        });
        k.cone((chest + up * 0.10).into(), (head - up * 0.05).into(), 0.050, 0.042, 6, N::OWN);
        for s in [-1.0f32, 1.0] {
            k.gut(&curve(&[shoulder(s), m(j.elbow, s), m(j.hand, s)], 3).iter().enumerate().map(|(i, p)| (*p, 0.046 - 0.004 * i as f32)).collect::<Vec<_>>(), 5, N::OWN);
            k.gut(&curve(&[hip(s), m(j.knee, s), m(j.foot, s)], 3).iter().enumerate().map(|(i, p)| (*p, 0.080 - 0.007 * i as f32)).collect::<Vec<_>>(), 5, N::OWN);
            let f = m(j.foot, s);
            k.cube([f.x, f.y - 0.03, f.z - 0.06], [0.075, 0.05, 0.20], N::OWN);
        }
    });
    k.hers(skin, Hers::Shell);
    let hair = k.bone("her.hair", [0.0; 3]);
    k.on(hair, |k| k.turned(j.head, [j.up, 0.0, 0.0], |k| {
        let at = |x: f32, y: f32, z: f32| [head.x + x, head.y + y, head.z + z];
        k.loft(&[(at(0.0, -0.10, 0.060), [0.120, 0.060], 2.2), (at(0.0, -0.03, 0.040), [0.164, 0.120], 2.2), (at(0.0, 0.050, 0.022), [0.170, 0.166], 2.2), (at(0.0, 0.112, 0.006), [0.134, 0.150], 2.2), (at(0.0, 0.140, 0.008), [0.050, 0.060], 2.2)], [0.0, 1.0, 0.0], 8, N::OWN);
        // (the eyes; they go with the hair, for they are dark)
        for s in [-1.0f32, 1.0] { k.cube(at(s * 0.028, 0.006, -0.084), [0.020, 0.010, 0.010], N::OWN); }
    }));
    k.hers(hair, Hers::Hair);
    // ---- what she has on: a smock, from the shoulders to over the knees
    let cloth = k.bone("her.cloth", [0.0; 3]);
    k.on(cloth, |k| {
        let mid = |s: f32, t: f32| m(j.knee, s).lerp(hip(s), t);
        let ends = (mid(1.0, 0.42) + mid(-1.0, 0.42)) * 0.5;
        k.gut(&[(chest + up * 0.15, 0.085), (chest + up * 0.08, 0.150), (chest - up * 0.10, 0.142), (chest.lerp(hips, 0.62), 0.128), (hips, 0.165), (hips.lerp(ends, 0.7), 0.170), (ends, 0.165)], 8, N::SMOCK);
        for s in [-1.0f32, 1.0] { let e = m(j.elbow, s); k.cone(shoulder(s).into(), shoulder(s).lerp(e, 0.55).into(), 0.066, 0.062, 6, N::SMOCK); }
    });
}
/// She is to be seen, or she is not.
pub fn shown(r: &Rig, p: &mut Pose, on: bool) {
    for n in ["her.skin", "her.hair", "her.cloth"] { if let Some(b) = r.has(n) { p.grow[b as usize] = if on { Vec3::ONE } else { Vec3::ZERO }; } }
}
