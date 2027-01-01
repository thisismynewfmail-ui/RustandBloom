//! Where people are in a nest who have been made into something: what they sit in, hang from, are walled into, wind and breathe for. And what is there besides: the thing in the roof of the hall, and those that are
//! carved out of the piers along its walls.
//!
//! Each of these is one place, and stands as often as there are such places (`Rig::many`): the seat's own room, as `civ/own/nest/numbers.rs` has it, with her soles at nought and her front at -z.

use super::figure::{figure, shown, STANDS};
use super::flesh::{meander, runes};
use super::forms::Form;
use super::shells::SITS;
use super::stuff as N;
use crate::kit::{Bench, F, P3};
use crate::rig::{Pose, Rig};
use crate::shapes::curve;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// Which forms have something that stands there whether anybody is in it or not.
pub fn has_one(f: Form) -> bool {
    !matches!(f, Form::Cubed | Form::Leaved | Form::Shown | Form::Balled)
}
pub fn place(f: Form) -> Rig {
    let mut k = Bench::new(0x91AC + f as u64 * 57);
    let b = &mut k;
    match f {
        Form::Caged => cage(b),
        Form::Celled => cell(b),
        Form::Posted => shaft(b),
        Form::Lamped => line(b),
        Form::Voiced => stall(b),
        Form::Tapped => frame(b),
        Form::Reeded => bellows(b),
        Form::Spun => spinner(b),
        Form::Hearted => throne(b),
        Form::Jarred => jar(b),
        Form::Helmed => peg(b),
        Form::Cubed | Form::Leaved | Form::Shown | Form::Balled => {}
    }
    Rig::of(k)
}
/// `full`: somebody is there; `far`: only to be seen from afar; `go`: how fast it all goes just now; `now`: seconds of the nest's own; `n`: which one; `high`: how far it is up to the roof.
#[allow(clippy::too_many_arguments)]
pub fn pose(f: Form, r: &Rig, p: &mut Pose, full: bool, far: bool, go: f32, now: f32, n: usize, high: f32) {
    let own = n as f32 * 1.7;
    let live = full as u8 as f32;
    match f {
        Form::Caged => { p.turn(r.bone("door"), Vec3::Y, if full { 0.0 } else { 74.0 }); p.turn(r.bone("eye"), Vec3::Y, 24.0 * (now * 0.5 + own).sin()); }
        Form::Celled => { shown(r, p, full && far); p.grow[r.bone("lamp") as usize] = if full { Vec3::ONE } else { Vec3::ZERO }; p.grow[r.bone("tray") as usize] = if full { Vec3::ONE } else { Vec3::ZERO }; }
        Form::Lamped => { let long = (high - 2.05).max(0.2); p.grow[r.bone("cable") as usize] = Vec3::new(1.0, long, 1.0); p.slide(r.bone("top"), Vec3::Y * long); }
        Form::Voiced => p.turn(r.bone("drum"), Vec3::X, (now * 40.0 * go * live + own * 50.0) % 360.0),
        Form::Tapped => { for i in 0..4 { let f = (now * 0.035 * go * (0.4 + 0.6 * live) + i as f32 * 0.25 + own * 0.13).fract(); let b = r.bone(&format!("stone{i}")); p.grow[b as usize] = Vec3::splat(if f < 0.86 { 0.15 + f } else { 0.0 }); } p.grow[r.bone("pump") as usize] = Vec3::splat(1.0 + 0.10 * live * (now * 6.0 * go.max(0.2) + own).sin().max(0.0)); }
        Form::Reeded => { let k = 0.5 + 0.5 * (now * 1.85 + own).sin(); p.grow[r.bone("bag") as usize] = Vec3::new(1.0, 1.0, if full { 0.55 + 0.45 * k } else { 0.45 }); }
        Form::Spun => { let a = (now / 2.6 + n as f32 * 0.17).rem_euclid(1.0) * 360.0; p.turn(r.bone("wheel"), Vec3::X, if full { -a } else { 0.0 }); p.turn(r.bone("reel"), Vec3::X, if full { (now * 300.0) % 360.0 } else { 0.0 }); }
        Form::Hearted => { let beat = beats(now, go); p.grow[r.bone("sack") as usize] = Vec3::splat(1.0 + live * 0.09 * beat); for i in 0..6 { p.turn(r.bone(&format!("rib{i}")), Vec3::Y, (if i % 2 == 0 { -1.0 } else { 1.0 }) * live * 2.6 * beat); } }
        Form::Jarred => for i in 0..4 { let f = (now * 0.20 + i as f32 * 0.27 + own * 0.3).fract(); let b = r.bone(&format!("bubble{i}")); p.slide(b, Vec3::Y * 1.95 * f); p.grow[b as usize] = Vec3::splat(live * (0.4 + 0.7 * f)); },
        _ => {}
    }
}
/// Two beats and a rest, as fast as it all goes: 0 .. 1.
pub fn beats(now: f32, go: f32) -> f32 {
    let t = (now * (0.35 + 0.75 * go)).fract();
    let one = |c: f32| (-((t - c) / 0.055).powi(2)).exp();
    (one(0.10) + 0.7 * one(0.30)).min(1.0)
}

/// A cage like a chest without anything in it, on a plate of bronze. The catch is on the outside; and there is an eye on it. (Two sit in one; this is the middle of it.)
fn cage(k: &mut Bench) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[1.62, 0.0], [1.62, 0.08], [1.52, 0.10], [0.0, 0.10]], 16, N::BRONZE).draw(F::Skin, |t, d| meander(t, 4, Some(N::RUNE), d.f()));
    let n = 18;
    let at = |i: usize, t: f32| { let a = (i as f32 + 0.5) / n as f32 * TAU; let r = 1.44 * (1.0 + 0.10 * (t * PI).sin()) * (1.0 - t.powi(5)); v(a.sin() * r, 0.05 + 3.15 * t, -a.cos() * r) };
    for i in 0..n {
        // (the door is where nought is: two bars of it are on a hinge)
        if i == 0 || i == n - 1 { continue }
        k.gut(&(0..=5).map(|j| { let t = j as f32 / 5.0; (at(i, t), 0.040 - 0.014 * t) }).collect::<Vec<_>>(), 5, N::BONE);
    }
    for t in [0.28f32, 0.62] { let ring: Vec<(Vec3, f32)> = (1..=n - 2).map(|i| (at(i, t), 0.022)).collect(); k.gut(&ring, 4, N::TENDON); }
    k.lathe([0.0, 3.06, 0.0], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.30, 0.10], [0.14, 0.30], [0.03, 0.62]], 9, N::BONE_RIBS);
    let hinge = at(1, 0.3);
    k.part("door", [hinge.x, 0.0, hinge.z], |k| {
        for i in [0usize, n - 1] { k.gut(&(0..=4).map(|j| { let t = 0.02 + j as f32 / 4.0 * 0.66; (at(i, t) - v(hinge.x, 0.0, hinge.z), 0.038) }).collect::<Vec<_>>(), 5, N::BONE); }
        for t in [0.10f32, 0.36, 0.64] { let (a, b) = (at(1, t), at(n - 2, t)); k.beam((a - v(hinge.x, 0.0, hinge.z)).into(), (b - v(hinge.x, 0.0, hinge.z)).lerp(a - v(hinge.x, 0.0, hinge.z), 0.06).into(), 0.03, 0.04, N::BRONZE); }
        let c = at(n - 1, 0.36) - v(hinge.x, 0.0, hinge.z);
        k.part("eye", [c.x - 0.10, c.y, c.z - 0.06], |k| { k.lathe([0.0, -0.09, 0.0], [0.0, 1.0, 0.0], &[[0.07, 0.0], [0.09, 0.06], [0.09, 0.14], [0.05, 0.19]], 8, N::BRONZE); k.eye([0.0, 0.0, -0.085], [0.0, 0.0, -1.0], 0.045, N::BONE, N::GLARE); });
    });
}

/// One cell of the combs: a hole as long as somebody is. Whoever is in it lies in a tray, their head to the pane. (The room it is made in is the seat's: she lies along y, and looks along -z, so up is -z here.)
fn cell(k: &mut Bench) {
    // out of the wall that is at her head, seen from the passage: y goes out of it
    let (w, h, front) = (0.40f32, 0.66f32, 2.04f32);
    for s in [-1.0f32, 1.0] { k.beam([s * w, front, 0.26], [s * w, front, -h + 0.26 - 0.10], 0.07, 0.10, N::BRONZE); k.gut(&curve(&[v(s * (w + 0.04), front + 0.02, 0.26), v(s * (w + 0.02), front + 0.10, -0.10), v(s * 0.20, front + 0.08, -0.52), v(0.0, front + 0.05, -0.56)], 2).iter().map(|p| (*p, 0.034)).collect::<Vec<_>>(), 5, N::BONE_RIBS); }
    k.beam([-w, front, 0.26], [w, front, 0.26], 0.07, 0.10, N::BRONZE);
    k.part("lamp", [0.34, front + 0.06, 0.14], |k| k.eye([0.0; 3], [0.0, 1.0, 0.0], 0.026, N::CHITIN, N::SLIT));
    k.part("tray", [0.0; 3], |k| {
        k.cube([0.0, 1.0, 0.20], [0.66, 1.96, 0.05], N::SCALES);
        for s in [-1.0f32, 1.0] { k.beam([s * 0.33, 0.06, 0.13], [s * 0.33, 1.98, 0.13], 0.035, 0.10, N::BRONZE); }
        // the pane, and her number on it
        for x in [-0.27f32, -0.10, 0.22] { k.cube([x, front + 0.03, -0.10], [0.05, 0.012, 0.52], N::GLASS); }
        k.cube([-0.16, front + 0.045, 0.17], [0.20, 0.012, 0.10], N::BRONZE).draw(F::Top, |t, d| runes(t, (1, 1), 2, 1, false, N::RUNE, (d.f() * 9e4) as u64));
    });
    figure(k, &STANDS);
}

/// What stands on whoever is a pillar, and goes up to the balcony: a hood behind her head, and then a shaft like a windpipe.
fn shaft(k: &mut Bench) {
    k.lathe([0.0, -0.56, 0.0], [0.0, 1.0, 0.0], &[[0.62, 0.0], [0.62, 0.20], [0.50, 0.34], [0.44, 0.56]], 12, N::SCALES);
    k.gut(&[(v(0.0, 1.30, 0.34), 0.20), (v(0.0, 1.62, 0.30), 0.24), (v(0.0, 1.96, 0.14), 0.30), (v(0.0, 2.25, 0.02), 0.36), (v(0.0, 2.6, 0.0), 0.34)], 10, N::HUSK);
    for i in 0..13 { let y = 2.5 + i as f32 * 0.52; k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.36, 0.10], [0.36, 0.30], [0.26, 0.52]], 10, if i % 4 == 3 { N::BRONZE_RIBS } else { N::RIBBED }); }
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.30, 1.1, 0.30], [s * 0.42, 2.2, 0.16], [s * 0.34, 3.4, -0.10], [s * 0.30, 5.6, 0.12], [s * 0.38, 8.8, 0.0]], 0.07, 0.05, 6, N::BONE); }
    k.lathe([0.0, 9.0, 0.0], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.62, 0.30], [0.86, 0.56]], 12, N::BRONZE).draw(F::Skin, |t, d| meander(t, 7, Some(N::RUNE), d.f()));
    for i in 0..5 { let a = (i as f32 / 5.0 - 0.4) * PI; k.feeler(&[[a.sin() * 0.30, 8.4, -a.cos() * 0.30], [a.sin() * 0.60, 8.9, -a.cos() * 0.60], [a.sin() * 0.95, 9.45, -a.cos() * 0.95]], 0.07, 0.03, 5, N::BONE); }
}

/// What a bell hangs by: a cable as long as it has to be, and where that goes into the roof.
fn line(k: &mut Bench) {
    k.part("cable", [0.0, 2.05, 0.0], |k| { k.tube([0.0; 3], [0.0, 1.0, 0.0], 0.028, 6, N::CABLE); for s in [-1.0f32, 1.0] { k.tube([s * 0.05, 0.0, 0.02], [s * 0.05, 1.0, 0.02], 0.012, 4, N::TENDON); } });
    k.part("top", [0.0, 2.05, 0.0], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.50, 0.0], [0.34, 0.16], [0.12, 0.44], [0.05, 0.60]], 9, N::RESIN); });
}

/// A stall in the choir: something to sit on, a back of ribs, and a drum of signs before it that turns as she counts.
fn stall(k: &mut Bench) {
    k.loft(&[([0.0, -0.10, 0.20], [0.86, 0.80], 3.0), ([0.0, 0.42, 0.16], [0.66, 0.60], 2.6), ([0.0, 0.60, 0.06], [0.56, 0.56], 2.6), ([0.0, 0.74, 0.02], [0.58, 0.56], 2.8)], [0.0, 1.0, 0.0], 9, N::CHITIN);
    for x in [-0.28f32, -0.14, 0.0, 0.14, 0.28] { k.gut(&curve(&[v(x * 0.7, 0.66, 0.28), v(x * 1.1, 1.10, 0.40), v(x * 1.5, 1.62, 0.34), v(x * 1.6, 2.05 - x.abs(), 0.10)], 2).iter().enumerate().map(|(i, p)| (*p, 0.046 - 0.005 * i as f32)).collect::<Vec<_>>(), 5, N::BONE); }
    for s in [-1.0f32, 1.0] { k.gut(&[(v(s * 0.36, 0.62, 0.20), 0.04), (v(s * 0.42, 0.90, 0.02), 0.04), (v(s * 0.34, 0.92, -0.26), 0.03)], 5, N::RIBBED); }
    k.gut(&curve(&[v(0.0, 2.27, 0.16), v(0.0, 2.9, 0.40), v(0.0, 3.3, 1.0), v(0.0, 3.1, 1.7)], 3).iter().map(|p| (*p, 0.07)).collect::<Vec<_>>(), 6, N::CABLE);
    k.part("drum", [0.0, 0.62, -0.62], |k| { k.lathe([-0.24, 0.0, 0.0], [1.0, 0.0, 0.0], &[[0.10, 0.0], [0.135, 0.02], [0.135, 0.46], [0.10, 0.48]], 10, N::BRONZE).draw(F::Skin, |t, d| runes(t, (1, 1), 3, 1, false, N::RUNE, (d.f() * 9e4) as u64)); });
    for s in [-1.0f32, 1.0] { k.gut(&[(v(s * 0.34, 0.0, -0.50), 0.034), (v(s * 0.36, 0.40, -0.62), 0.03), (v(s * 0.26, 0.62, -0.62), 0.02)], 5, N::BONE); }
}

/// One place on the line: a frame to lean in, a pump, and a lattice over the belt that the stones drop off.
fn frame(k: &mut Bench) {
    for s in [-1.0f32, 1.0] { k.gut(&curve(&[v(s * 0.18, -0.45, 0.10), v(s * 0.42, 0.3, 0.26), v(s * 0.50, 1.15, 0.36), v(s * 0.30, 1.95, 0.46), v(0.0, 2.20, 0.46)], 2).iter().map(|p| (*p, 0.045)).collect::<Vec<_>>(), 5, N::CHITIN); }
    for (y, w, z) in [(0.30f32, 0.40f32, 0.30f32), (0.80, 0.48, 0.36), (1.25, 0.48, 0.42)] { k.gut(&[(v(-w, y, z), 0.03), (v(0.0, y + 0.02, z + 0.10), 0.034), (v(w, y, z), 0.03)], 5, N::BONE); }
    k.cube([0.0, -0.02, 0.02], [0.46, 0.05, 0.34], N::SCALES);
    k.part("pump", [0.0, 1.55, 0.72], |k| { k.sack([0.0, 0.34, 0.0], 0.62, 0.25, N::RAWHIDE); for i in 0..3 { let a = i as f32 / 3.0 * TAU; k.gut(&[(v(a.cos() * 0.05, 0.33, a.sin() * 0.05), 0.02), (v(a.cos() * 0.26, 0.02, a.sin() * 0.26), 0.018), (v(a.cos() * 0.10, -0.29, a.sin() * 0.10), 0.012)], 4, N::TENDON); } });
    k.gut(&curve(&[v(0.0, 2.2, 0.46), v(0.0, 2.45, 0.60), v(0.0, 1.95, 0.72)], 2).iter().map(|p| (*p, 0.04)).collect::<Vec<_>>(), 5, N::BONE_RIBS);
    // (the belt goes along before her: at -2.6 on her side is its middle)
    for s in [-1.0f32, 1.0] { k.gut(&curve(&[v(s * 0.60, 0.60, 0.34), v(s * 0.72, 0.9, -0.40), v(s * 0.36, 1.35, -1.30), v(s * 0.12, 1.30, -1.85)], 3).iter().map(|p| (*p, 0.022)).collect::<Vec<_>>(), 5, N::GULLET); }
    let g = v(0.0, 1.05, -1.95);
    for i in 0..3 { for j in 0..3 { k.beam([g.x + (i as f32 - 1.0) * 0.16, g.y - 0.28, g.z + (j as f32 - 1.0) * 0.16], [g.x + (i as f32 - 1.0) * 0.16, g.y + 0.30, g.z + (j as f32 - 1.0) * 0.16], 0.010, 0.010, N::BRASS); } }
    for y in [-0.2f32, 0.05, 0.3] { k.beam([g.x - 0.2, g.y + y, g.z], [g.x + 0.2, g.y + y, g.z], 0.014, 0.014, N::BRASS); k.beam([g.x, g.y + y, g.z - 0.2], [g.x, g.y + y, g.z + 0.2], 0.014, 0.014, N::BRASS); }
    k.lathe([g.x, g.y + 0.32, g.z], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.20, 0.06], [0.07, 0.16]], 8, N::BRONZE);
    k.gut(&curve(&[v(0.0, 2.45, 0.60), v(0.0, 2.5, -0.6), v(0.0, 2.1, -1.7), v(0.0, 1.45, -1.95)], 2).iter().map(|p| (*p, 0.05)).collect::<Vec<_>>(), 5, N::BONE_RIBS);
    for (i, (x, y, z)) in [(-0.16f32, -0.10f32, 0.0f32), (0.16, 0.08, 0.16), (0.0, 0.18, -0.16), (0.16, -0.2, -0.16)].into_iter().enumerate() { k.part(&format!("stone{i}"), [g.x + x, g.y + y, g.z + z], |k| for j in 0..3 { let t = j as f32 * 2.1 + i as f32; k.cone([0.0; 3], [t.cos() * 0.045, 0.09 - 0.02 * j as f32, t.sin() * 0.045], 0.026, 0.003, 4, N::RUNE); }); }
}

/// On the flank of the great duct: a plate to stand against, and a bag as large as three chests that fills when she does.
fn bellows(k: &mut Bench) {
    k.cube([0.0, 0.95, 0.42], [0.95, 2.1, 0.10], N::HUSK).draw(F::Front, |t, d| meander(t, 7, Some(N::RUNE), d.f()));
    k.cube([0.0, -0.05, 0.12], [0.62, 0.06, 0.52], N::SCALES);
    for s in [-1.0f32, 1.0] { k.gut(&curve(&[v(s * 0.46, -0.05, 0.36), v(s * 0.52, 0.9, 0.34), v(s * 0.40, 1.9, 0.36), v(0.0, 2.22, 0.40)], 2).iter().map(|p| (*p, 0.045)).collect::<Vec<_>>(), 5, N::BONE_RIBS); }
    k.part("bag", [0.0, 0.0, 0.48], |k| for i in 0..4 { let z = i as f32 * 0.30; k.skin(&[Bench::round(v(0.0, 1.0, z), Vec3::Z, 0.36, 12), Bench::round(v(0.0, 1.0, z + 0.15), Vec3::Z, 0.62, 12), Bench::round(v(0.0, 1.0, z + 0.30), Vec3::Z, 0.36, 12)], [false, i == 3], if i % 2 == 0 { N::HIDE } else { N::FOLDS }); });
    k.gut(&curve(&[v(0.0, 1.05, -0.24), v(0.30, 0.95, -0.22), v(0.46, 1.15, 0.05), v(0.30, 1.30, 0.40)], 3).iter().map(|p| (*p, 0.045)).collect::<Vec<_>>(), 7, N::RINGED);
}

/// A wheel before a seat, and over it the reel. What is wound there goes up into the roof.
fn spinner(k: &mut Bench) {
    k.loft(&[([0.0, -0.40, 0.16], [0.70, 0.66], 2.8), ([0.0, 0.20, 0.12], [0.36, 0.36], 2.2), ([0.0, 0.70, 0.02], [0.52, 0.50], 2.6)], [0.0, 1.0, 0.0], 9, N::CHITIN);
    for x in [-0.18f32, 0.0, 0.18] { k.gut(&curve(&[v(x, 0.62, 0.22), v(x * 1.3, 1.1, 0.34), v(x, 1.56, 0.24)], 2).iter().map(|p| (*p, 0.036)).collect::<Vec<_>>(), 5, N::BONE); }
    k.part("wheel", [0.0, 1.02, -0.72], |k| {
        let r = 0.52;
        for i in 0..14 { let (a, b) = (i as f32 / 14.0 * TAU, (i + 1) as f32 / 14.0 * TAU); k.beam([0.0, a.cos() * r, a.sin() * r], [0.0, b.cos() * r, b.sin() * r], 0.10, 0.07, if i % 2 == 0 { N::BONE } else { N::CHITIN }); }
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.gut(&[(Vec3::ZERO, 0.05), (v(0.0, (a + 0.3).cos() * r * 0.5, (a + 0.3).sin() * r * 0.5), 0.04), (v(0.0, a.cos() * r, a.sin() * r), 0.03)], 5, N::BONE_RIBS); }
        k.tube([-0.30, 0.17, 0.0], [0.30, 0.17, 0.0], 0.030, 6, N::ROD);
        k.tube([-0.14, 0.0, 0.0], [0.14, 0.0, 0.0], 0.09, 8, N::BRONZE);
    });
    for s in [-1.0f32, 1.0] { k.gut(&[(v(s * 0.34, -0.40, -0.80), 0.06), (v(s * 0.30, 0.4, -0.76), 0.05), (v(s * 0.13, 1.02, -0.72), 0.04)], 6, N::RIBBED); k.gut(&curve(&[v(s * 0.55, -0.40, -1.05), v(s * 0.72, 1.2, -1.20), v(s * 0.55, 2.35, -1.05), v(s * 0.36, 2.62, -0.95)], 2).iter().map(|p| (*p, 0.07)).collect::<Vec<_>>(), 6, N::CHITIN); }
    k.part("reel", [0.0, 2.62, -0.95], |k| { k.tube([-0.32, 0.0, 0.0], [0.32, 0.0, 0.0], 0.19, 10, N::CABLE); for s in [-1.0f32, 1.0] { k.lathe([s * 0.32, 0.0, 0.0], [s, 0.0, 0.0], &[[0.28, 0.0], [0.26, 0.04], [0.08, 0.07]], 10, N::BONE); } k.cube([0.0, 0.20, 0.0], [0.5, 0.03, 0.03], N::TENDON); });
    for i in 0..3 { let x = -0.10 + i as f32 * 0.10; k.beam([x, 1.52, -0.72], [x * 1.6, 2.46, -0.88], 0.012, 0.012, N::TENDON); }
    k.gut(&curve(&[v(0.0, 2.80, -0.90), v(0.10, 4.4, -0.60), v(-0.10, 6.4, -0.80), v(0.0, 8.2, -0.60)], 3).iter().map(|p| (*p, 0.018)).collect::<Vec<_>>(), 4, N::TENDON);
}

/// Where the heart hangs: a rib cage as high as a house that stands open, a sack over it that beats, and cables from there into everything.
fn throne(k: &mut Bench) {
    k.lathe([0.0, -0.40, 0.0], [0.0, 1.0, 0.0], &[[0.95, 0.0], [0.90, 0.16], [0.52, 0.28], [0.0, 0.30]], 14, N::BRONZE).draw(F::Skin, |t, d| meander(t, 5, Some(N::RUNE), d.f()));
    k.gut(&curve(&[v(0.0, -0.3, 0.95), v(0.0, 1.2, 1.35), v(0.0, 3.4, 1.20), v(0.0, 5.4, 0.55), v(0.0, 6.4, 0.10)], 4).iter().enumerate().map(|(i, p)| (*p, if i % 2 == 0 { 0.26 } else { 0.19 })).collect::<Vec<_>>(), 9, N::BONE_RIBS);
    for i in 0..6 { let s = if i % 2 == 0 { -1.0f32 } else { 1.0 }; let y = 1.0 + (i / 2) as f32 * 1.30; k.part(&format!("rib{i}"), [0.0, y, 1.25], |k| { k.gut(&curve(&[v(0.0, 0.0, 0.0), v(s * 0.9, 0.30, -0.10), v(s * 1.55, 0.20, -0.95), v(s * 1.25, -0.25, -1.95), v(s * 0.70, -0.45, -2.25)], 3).iter().enumerate().map(|(i, p)| (*p, 0.12 - 0.0075 * i as f32)).collect::<Vec<_>>(), 7, N::BONE); }); }
    k.part("sack", [0.0, 3.55, 0.10], |k| { k.sack([0.0, 0.62, 0.0], 1.45, 0.52, N::RAWHIDE); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.gut(&[(v(a.cos() * 0.10, 0.60, a.sin() * 0.10), 0.05), (v(a.cos() * 0.54, -0.10, a.sin() * 0.54), 0.040), (v(a.cos() * 0.30, -0.70, a.sin() * 0.30), 0.02)], 5, if i % 2 == 0 { N::TENDON } else { N::VIOLET_RINGS }); } });
    for i in 0..7 { let a = i as f32 / 7.0 * TAU; k.gut(&curve(&[v(a.cos() * 0.25, 2.75, 0.10 + a.sin() * 0.25), v(a.cos() * 0.55, 2.25, a.sin() * 0.5 + 0.15), v(a.cos() * 0.34, 1.75, 0.18 + a.sin() * 0.10)], 3).iter().map(|p| (*p, 0.026)).collect::<Vec<_>>(), 5, N::GULLET); }
    for i in 0..8 { let a = (i as f32 + 0.5) / 8.0 * TAU; k.gut(&curve(&[v(a.cos() * 0.2, 4.2, 0.1 + a.sin() * 0.2), v(a.cos() * 1.0, 5.4, a.sin() * 0.7), v(a.cos() * 2.4, 7.0, a.sin() * 1.1 - 0.4), v(a.cos() * 4.2, 15.4, a.sin() * 1.6 - 0.8)], 3).iter().map(|p| (*p, 0.055)).collect::<Vec<_>>(), 5, N::CABLE); }
}

/// A vessel with somebody in it. (What it is filled with one sees through: that is drawn by itself.)
fn jar(k: &mut Bench) {
    k.lathe([0.0, -0.35, 0.0], [0.0, 1.0, 0.0], &[[0.72, 0.0], [0.74, 0.16], [0.60, 0.24], [0.56, 0.32]], 12, N::BRONZE).draw(F::Skin, |t, d| meander(t, 4, Some(N::RUNE), d.f()));
    for i in 0..5 { let a = (i as f32 + 0.5) / 5.0 * TAU; k.gut(&[(v(a.sin() * 0.56, -0.05, -a.cos() * 0.56), 0.040), (v(a.sin() * 0.64, 1.0, -a.cos() * 0.64), 0.044), (v(a.sin() * 0.54, 2.14, -a.cos() * 0.54), 0.034)], 5, N::BONE_RIBS); }
    k.ring([0.0, 1.05, 0.0], 10, 0.53, |k, i| { k.sheet([-0.16, 1.05, 0.0], [if i % 3 == 0 { 0.08 } else { 0.03 }, 0.0, 0.0], [0.0, -2.10, 0.0], N::GLASS); });
    k.lathe([0.0, 2.10, 0.0], [0.0, 1.0, 0.0], &[[0.56, 0.0], [0.62, 0.06], [0.50, 0.24], [0.20, 0.38], [0.08, 0.62]], 12, N::CHITIN);
    for s in [-1.0f32, 1.0] { k.eye([s * 0.22, 2.32, -0.36], [s * 0.3, 0.2, -1.0], 0.040, N::BONE, N::HOLD); }
    k.ringed(&[[0.0, 2.6, 0.0], [0.0, 3.0, 0.30], [0.0, 2.9, 0.9], [0.0, 2.4, 1.2]], 0.07, 0.07, 0.07, 7, N::RINGED);
    for i in 0..4 { let a = i as f32 * 2.4; k.part(&format!("bubble{i}"), [a.cos() * 0.32, 0.02, a.sin() * 0.32], |k| { k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[0.010, 0.0], [0.026, 0.022], [0.010, 0.044]], 5, N::HOLD); }); }
}

/// Where whoever goes about under a helmet stands when there is nothing to do: two footprints, and a hook over them.
fn peg(k: &mut Bench) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.40, 0.0], [0.38, 0.03], [0.0, 0.03]], 10, N::BRONZE).draw(F::All, |t, d| meander(t, 4, Some(N::RUNE), d.f()));
    k.gut(&curve(&[v(0.0, 0.0, 0.42), v(0.0, 1.3, 0.50), v(0.0, 2.15, 0.40), v(0.0, 2.35, 0.10), v(0.0, 2.15, 0.0)], 3).iter().enumerate().map(|(i, p)| (*p, 0.055 - 0.003 * i as f32)).collect::<Vec<_>>(), 6, N::BONE_RIBS);
}

// ------------------------------------------------------------- what is there besides

/// How many pieces the thing in the roof is told to bend in.
pub const JOINTS: usize = 16;
/// As thick as a tower where it comes out of the roof, and as an arm at its tip: violet, ringed, and written on from top to bottom. It hangs down from nought along -y, `long` metres; round its root there are smaller ones.
pub fn stem(long: f32) -> Rig {
    let mut k = Bench::new(0x57E4);
    let step = long / JOINTS as f32;
    let thick = |t: f32| 1.95 * (1.0 - t).powf(0.72) + 0.10;
    let mut on = 0;
    for i in 0..JOINTS {
        let b = k.on(on, |k| k.bone(&format!("joint{i}"), [0.0, if i == 0 { 0.0 } else { -step }, 0.0]));
        k.on(b, |k| {
            let (a, c) = (i as f32 / JOINTS as f32, (i + 1) as f32 / JOINTS as f32);
            let n = 14;
            // three rings of it, that lie over one another like the scales of a snake's belly
            for j in 0..3 {
                let (t0, t1) = (a + (c - a) * j as f32 / 3.0, a + (c - a) * (j + 1) as f32 / 3.0);
                let (y0, y1) = (-(j as f32) * step / 3.0, -((j + 1) as f32) * step / 3.0);
                k.skin(&[Bench::round(v(0.0, y0 + 0.05, 0.0), Vec3::NEG_Y, thick(t0) * 0.93, n), Bench::round(v(0.0, y0 - step * 0.10, 0.0), Vec3::NEG_Y, thick(t0) * 1.04, n), Bench::round(v(0.0, y1 - 0.06, 0.0), Vec3::NEG_Y, thick(t1) * 0.94, n)], [false, i == JOINTS - 1 && j == 2], if j == 1 { N::VIOLET } else { N::VIOLET_RINGS });
            }
            // what stands written on it, in a band that winds down
            let r = thick((a + c) * 0.5) * 1.015;
            let seg = 4;
            for q in 0..seg { let w = i as f32 * 0.55 + q as f32 / seg as f32 * TAU; if (i + q) % 2 == 1 && i > 2 { continue } let size = (r * 0.62).min(0.85); k.turned([0.0; 3], [0.0, w.to_degrees(), 0.0], |k| { k.cube([0.0, -step * 0.52, -r], [size, size, 0.03], N::VIOLET).draw(F::Front, |t, d| { let s = (t.w / 7).max(1); runes(t, (s, s), 1, s, false, N::RUNE, (d.f() * 9e4) as u64) }); }); }
            // suckers, on the side that it curls to
            if i > 3 { for q in 0..2 { let y = -step * (0.3 + 0.45 * q as f32); let r = thick(a + (c - a) * (0.3 + 0.45 * q as f32)); for x in [-0.32f32, 0.32] { k.lathe([x * r, y, r * 0.93], [x * 0.35, 0.0, 1.0], &[[r * 0.16, 0.0], [r * 0.20, r * 0.08], [r * 0.10, r * 0.10], [0.0, r * 0.02]], 8, N::PALE); } } }
        });
        on = b;
    }
    // smaller ones round its root
    for i in 0..7 {
        let a = (i as f32 + 0.3) / 7.0 * TAU;
        let l = 3.6 + 2.6 * ((i * 5) % 7) as f32 / 7.0;
        k.part(&format!("root{i}"), [a.sin() * 3.7, 1.0, a.cos() * 3.7], |k| {
            k.gut(&curve(&[v(0.0, 0.6, 0.0), v(a.sin() * 0.7, -l * 0.35, a.cos() * 0.7), v(a.sin() * 0.3, -l * 0.7, a.cos() * 0.3), v(-a.sin() * 0.5, -l, -a.cos() * 0.5)], 4).iter().enumerate().map(|(i, p)| (*p, 0.42 * (1.0 - i as f32 / 13.0) + 0.04)).collect::<Vec<_>>(), 8, if i % 2 == 0 { N::VIOLET_RINGS } else { N::RINGED });
        });
    }
    Rig::of(k)
}
/// `wakes`: how awake it is, 0 .. 1; `to`: where it would like to reach, in its own room; `now` seconds.
pub fn pose_stem(r: &Rig, p: &mut Pose, now: f32, wakes: f32, to: Option<Vec3>) {
    let lean = to.map_or(Vec3::ZERO, |t| v(t.x, 0.0, t.z).clamp_length_max(6.0) / 6.0);
    for i in 0..JOINTS {
        let t = i as f32 / JOINTS as f32;
        let (a, b) = (now * (0.23 + 0.30 * wakes) - t * 3.4, now * (0.17 + 0.24 * wakes) - t * 2.6 + 1.3);
        let much = (1.4 + 7.5 * t * t) * (0.65 + 0.75 * wakes);
        // (its tip curls, always to the same side)
        let curl = 9.5 * ((t - 0.55) / 0.45).max(0.0);
        let q = Quat::from_rotation_x((much * a.sin() - curl + lean.z * -5.0 * (1.0 - t)).to_radians()) * Quat::from_rotation_z((much * b.sin() + lean.x * 5.0 * (1.0 - t)).to_radians());
        p.turn[r.bone(&format!("joint{i}")) as usize] = q;
    }
    for i in 0..7 { let k = now * 0.5 + i as f32 * 1.9; p.turn[r.bone(&format!("root{i}")) as usize] = Quat::from_rotation_x(0.10 * k.sin()) * Quat::from_rotation_z(0.10 * (k * 0.8).cos()); }
}

/// One of those along the walls of the hall: as high as two men, horned, on its knees behind a shield of its own ribs, with its mouth open. Its eyes shine when there is somebody before it who does not belong there.
pub fn idol() -> Rig {
    let mut k = Bench::new(0x1D01);
    let b = &mut k;
    b.loft(&[([0.0, 0.0, 0.0], [2.0, 1.6], 3.2), ([0.0, 0.42, 0.0], [1.9, 1.5], 3.2), ([0.0, 0.50, 0.0], [1.6, 1.3], 3.0)], [0.0, 1.0, 0.0], 12, N::BRONZE).draw(F::Skin, |t, d| meander(t, 9, Some(N::RUNE), d.f()));
    // the trunk, bent forward over whoever stands there
    b.loft(&[([0.0, 0.46, 0.20], [1.35, 0.95], 2.3), ([0.0, 1.05, 0.22], [1.05, 0.80], 2.2), ([0.0, 1.75, 0.10], [1.30, 0.86], 2.3), ([0.0, 2.35, -0.10], [1.55, 0.85], 2.4), ([0.0, 2.75, -0.18], [0.80, 0.60], 2.2)], [0.0, 1.0, 0.0], 12, N::CHITIN);
    for i in 0..6 { let y = 1.10 + i as f32 * 0.23; let w = 0.52 + 0.05 * i as f32; for s in [-1.0f32, 1.0] { b.gut(&curve(&[v(s * 0.06, y + 0.16, 0.62), v(s * w, y + 0.05, 0.30), v(s * w * 1.02, y - 0.05, -0.28), v(s * 0.10, y - 0.20, -0.52)], 2).iter().enumerate().map(|(i, p)| (*p, 0.055 - 0.004 * i as f32)).collect::<Vec<_>>(), 5, N::BONE); } }
    // arms on its knees, long hands that hang down before the plinth
    for s in [-1.0f32, 1.0] {
        b.gut(&curve(&[v(s * 0.72, 2.45, -0.08), v(s * 1.02, 1.75, -0.14), v(s * 0.78, 1.12, -0.62)], 3).iter().map(|p| (*p, 0.17)).collect::<Vec<_>>(), 8, N::RIBBED);
        for f in 0..4 { let x = s * (0.62 + 0.09 * f as f32); b.gut(&[(v(x, 1.12, -0.66), 0.045), (v(x, 0.88, -0.84), 0.036), (v(x + s * 0.02, 0.40, -0.86), 0.008)], 5, N::BONE); }
        b.gut(&curve(&[v(s * 0.45, 0.66, 0.30), v(s * 0.86, 1.00, -0.42), v(s * 0.60, 0.52, -0.62)], 3).iter().map(|p| (*p, 0.21)).collect::<Vec<_>>(), 8, N::CHITIN);
        // horns: out, back, and round to the front again
        b.gut(&curve(&[v(s * 0.24, 3.45, -0.24), v(s * 0.72, 3.86, -0.10), v(s * 1.12, 3.66, 0.02), v(s * 1.20, 3.10, -0.20), v(s * 0.98, 2.82, -0.52)], 4).iter().enumerate().map(|(i, p)| (*p, 0.17 * (1.0 - i as f32 / 17.0) + 0.012)).collect::<Vec<_>>(), 8, N::BONE_RIBS);
        b.gut(&curve(&[v(s * 0.12, 3.58, -0.30), v(s * 0.20, 4.10, -0.26), v(s * 0.10, 4.46, -0.46)], 3).iter().enumerate().map(|(i, p)| (*p, 0.08 * (1.0 - i as f32 / 7.0) + 0.008)).collect::<Vec<_>>(), 6, N::BONE);
    }
    // the head, and the mouth in it: that is most of it
    b.loft(&[([0.0, 2.74, -0.24], [0.44, 0.40], 2.2), ([0.0, 2.98, -0.34], [0.58, 0.56], 2.3), ([0.0, 3.28, -0.34], [0.72, 0.66], 2.3), ([0.0, 3.54, -0.26], [0.62, 0.60], 2.2), ([0.0, 3.74, -0.18], [0.28, 0.30], 2.2)], [0.0, 1.0, 0.0], 12, N::HUSK);
    b.part("jaw", [0.0, 3.02, -0.30], |k| { k.loft(&[([0.0, -0.02, 0.0], [0.60, 0.20], 2.3), ([0.0, -0.20, -0.22], [0.48, 0.18], 2.3), ([0.0, -0.30, -0.42], [0.26, 0.12], 2.2)], [0.0, -0.4, -1.0], 9, N::HUSK); k.teeth([-0.18, -0.16, -0.40], [0.18, -0.16, -0.40], [0.0, 1.0, -0.2], 6, 0.13, N::BONE); });
    b.cube([0.0, 3.06, -0.60], [0.42, 0.22, 0.12], N::GULLET);
    b.teeth([-0.22, 3.17, -0.66], [0.22, 3.17, -0.66], [0.0, -1.0, -0.15], 8, 0.15, N::BONE);
    b.gut(&[(v(0.0, 3.22, -0.66), 0.10), (v(0.0, 3.34, -0.72), 0.07), (v(0.0, 3.46, -0.62), 0.05)], 6, N::HUSK);
    b.part("eyes", [0.0, 3.36, -0.60], |k| for s in [-1.0f32, 1.0] { k.eye([s * 0.19, 0.0, 0.0], [s * 0.25, -0.15, -1.0], 0.065, N::BONE, N::GLARE); });
    Rig::of(k)
}
/// `sees`: how much it minds whoever is there, 0 .. 1.
pub fn pose_idol(r: &Rig, p: &mut Pose, sees: f32, now: f32) {
    p.grow[r.bone("eyes") as usize] = Vec3::splat(0.55 + 0.60 * sees + 0.05 * (now * 7.0).sin() * sees);
    p.turn(r.bone("jaw"), Vec3::X, 5.0 + 13.0 * sees + 2.0 * (now * 0.6).sin());
}

/// The belt that the stones drop on: from nought along +x, `long` metres; and at the end of it a wheel with cups that lifts them into a mouth, and that spits them into whichever box is open.
pub fn belt(long: f32) -> Rig {
    let mut k = Bench::new(0xBE17);
    let b = &mut k;
    for s in [-1.0f32, 1.0] { b.beam([0.0, 0.52, s * 0.40], [long, 0.52, s * 0.40], 0.06, 0.16, N::BRONZE); let n = (long / 1.6) as usize; for i in 0..=n { let x = i as f32 / n as f32 * long; b.gut(&[(v(x, 0.0, s * 0.52), 0.05), (v(x, 0.28, s * 0.48), 0.04), (v(x, 0.50, s * 0.40), 0.03)], 5, N::BONE); } }
    b.cube([long * 0.5, 0.47, 0.0], [long, 0.02, 0.72], N::HOSE);
    let n = (long / 0.5) as usize;
    for i in 0..n { b.part(&format!("slat{i}"), [0.0, 0.545, 0.0], |k| { k.cube([0.0; 3], [0.10, 0.03, 0.70], N::SCALES); if i % 3 != 1 { for j in 0..3 { let t = i as f32 * 1.7 + j as f32 * 2.1; k.cone([0.18 + 0.06 * t.sin(), -0.02, 0.18 * t.cos()], [0.18 + 0.10 * t.sin(), 0.07, 0.22 * t.cos()], 0.024, 0.003, 4, N::RUNE); } } }); }
    b.part("lift", [long + 0.55, 1.05, 0.0], |k| { for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.gut(&[(Vec3::ZERO, 0.05), (v(a.cos() * 0.62, a.sin() * 0.62, 0.0), 0.03)], 5, N::BONE); k.within(glam::Affine3A::from_rotation_translation(Quat::from_rotation_z(a), v(a.cos() * 0.70, a.sin() * 0.70, 0.0)), |k| { k.vessel([0.0, -0.08, 0.0], &[[0.05, 0.0], [0.11, 0.08], [0.12, 0.13]], 0.012, 7, N::BRONZE, N::OIL); }); } k.tube([0.0, 0.0, -0.45], [0.0, 0.0, 0.45], 0.08, 8, N::STEEL); });
    for s in [-1.0f32, 1.0] { b.gut(&curve(&[v(long + 0.20, 0.0, s * 0.55), v(long + 0.62, 0.6, s * 0.60), v(long + 0.55, 1.05, s * 0.45)], 2).iter().map(|p| (*p, 0.08)).collect::<Vec<_>>(), 6, N::CHITIN); }
    // the mouth over the boxes
    b.funnel([long + 1.50, 1.95, 0.0], [0.95, 0.95], [long + 1.50, 1.25, 0.0], [0.34, 0.34], N::HUSK, N::OIL);
    b.gut(&curve(&[v(long + 2.2, 0.0, 0.0), v(long + 2.3, 1.3, 0.0), v(long + 1.95, 1.9, 0.0)], 2).iter().map(|p| (*p, 0.12)).collect::<Vec<_>>(), 7, N::BONE_RIBS);
    b.part("spout", [long + 1.50, 1.25, 0.0], |k| { k.ringed(&[[0.0; 3], [0.10, -0.20, 0.0], [0.35, -0.42, 0.0], [0.62, -0.50, 0.0]], 0.13, 0.09, 0.07, 8, N::RINGED); });
    b.eye([long + 1.05, 1.80, 0.30], [-0.5, 0.0, 1.0], 0.05, N::BONE, N::AMBER);
    Rig::of(k)
}
pub fn pose_belt(r: &Rig, p: &mut Pose, long: f32, gone: f32) {
    let n = (long / 0.5) as usize;
    for i in 0..n { p.slide(r.bone(&format!("slat{i}")), Vec3::X * (i as f32 * long / n as f32 + gone).rem_euclid(long)); }
    p.turn(r.bone("lift"), Vec3::Z, -(gone / 0.70).to_degrees() % 360.0);
    p.turn(r.bone("spout"), Vec3::Y, 62.0 * (gone * 0.05).sin());
}

/// A bin of ribs for balls, as they have it in the room where they play. (`wide` cells of it, `deep` of them behind one another.)
pub fn bin(wide: usize, deep: usize) -> Rig {
    let mut k = Bench::new(0xB177);
    let (w, d) = (wide as f32 * 1.32, deep as f32 * 1.34);
    k.cube([0.0, 0.05, 0.0], [w + 0.2, 0.10, d + 0.2], N::BRONZE).draw(F::Sides, |t, s| meander(t, 3, None, s.f()));
    let n = wide * 4 + 1;
    for i in 0..n { let x = (i as f32 / (n - 1) as f32 - 0.5) * (w + 0.06); for s in [-1.0f32, 1.0] { k.gut(&[(v(x, 0.05, s * (d * 0.5 + 0.02)), 0.032), (v(x * 1.03, 0.55, s * (d * 0.5 + 0.12)), 0.030), (v(x, 1.0, s * (d * 0.5 + 0.02)), 0.014)], 5, N::BONE); } }
    let n = deep * 4 + 1;
    for i in 0..n { let z = (i as f32 / (n - 1) as f32 - 0.5) * (d + 0.06); for s in [-1.0f32, 1.0] { k.gut(&[(v(s * (w * 0.5 + 0.02), 0.05, z), 0.032), (v(s * (w * 0.5 + 0.12), 0.55, z * 1.03), 0.030), (v(s * (w * 0.5 + 0.02), 1.0, z), 0.014)], 5, N::BONE); } }
    Rig::of(k)
}
/// (for whoever wants to know how somebody sits in a stall)
pub const SEATED: P3 = SITS.hips;
