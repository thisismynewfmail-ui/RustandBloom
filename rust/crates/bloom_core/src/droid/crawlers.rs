//! Service machines that nobody would call a car: a scrap sorter made of scrap, a length of pipe that goes down pipes, and
//! a street lamp on wheels. (See `droid/rovers.rs` for how wheels hang on legs, and `droid/misc.rs` for what they share.)

use super::book::*;
use super::kit::*;
use super::misc::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---------------------------------------------------------------- 7 Tetanus
// It was not made in a works. It is a card-index cabinet on two belts that do not match, with a wire crate on its back, a
// magnet, a tin-opener, and a biscuit tin for a head with a colander over it. All of it came over the same heap.
pub const TETA: f32 = 37.0;
pub static TETA_CAST: Mould = { const G: f32 = 53.0 / TETA; Mould {
    torso: &[[0.0, 4.4 * G, 1.0 * G, 6.0 * G], [2.0, 4.8 * G, 1.2 * G, 6.2 * G], [20.0, 4.8 * G, 1.2 * G, 6.2 * G]], arm: &[[0.0, 1.1 * G, 1.1 * G], [9.5, 0.9 * G, 0.9 * G], [20.0, 0.9 * G, 0.9 * G]],
    leg: &[[0.0, 1.5 * G, 2.6 * G, 2.6 * G, 6.2 * G], [26.0, 1.5 * G, 2.6 * G, 2.6 * G, 6.2 * G]],
    head: [9.4 * G, 10.6 * G, 8.4 * G], shoulder: 22.4 * G, hip: 6.4 * G, crotch: 8.4 * G, knee: 2.6 * G, ankle: 14.0 * G, joint: 1.5 * G, elbow: 8.0 * G, wrist: 12.8 * G, hand: 3.6 * G, reach: 7.6 * G, foot: [-20.0 * G, 3.0 * G], neck: 1.0 * G,
} };
const FILE: Skin = Skin { x: 0, y: 0, front: 13, side: 9, rows: 20 };
const SIEVE: Skin = Skin { x: 0, y: 46, front: 13, side: 13, rows: 8 };
const TIN: Skin = Skin { x: 78, y: 46, front: 13, side: 9, rows: 13 };
const SIGN: (i32, i32, i32, i32) = (68, 25, 12, 12);
const PLATE: (i32, i32, i32, i32) = (82, 25, 16, 5);

pub fn teta(k: &mut Kit) {
    match k.seat { Seat::Head => teta_head(k), Seat::Torso => teta_body(k), Seat::ArmL | Seat::ArmR => teta_arm(k), _ => stock(k) }
}
fn teta_body(k: &mut Kit) {
    let u = unit(k, TETA);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, no) = (W::one(B::Chest), Quat::IDENTITY);
    // ---- belts: low in front and high behind, because of what there was to put in them. On their right a pram's wheel and
    // a pulley, on their left a car's and the lid of a saucepan
    for side in [-1.0f32, 1.0] {
        let [thigh, shin, _, toe] = B::leg(side).map(W::one);
        let x = side * 6.2;
        belt(k, x * u, &[[0.0, 2.6, 2.1], [8.4, 4.2, 3.7]].map(|q| q.map(|n| n * u)), 3.0 * u, 0.5 * u, 38, thigh);
        if side > 0.0 {
            dipped(k, Seat::LegL, |k| {
                spoked(k, v(x + 0.9, 4.2, 8.4), side, 3.66 * u, 0.9 * u, 12, 0.0, [Dab::Second, Dab::Joint, Dab::Joint], toe);
                hoop(k, v(x + 0.9, 4.2, 8.4), Vec3::X, 3.05 * u, 0.24 * u, 1.0 * u, 18, Dab::Joint, toe);
            });
            disc(k, v(x + 0.1, 2.6, 0.0), side, 2.06 * u, 2.6 * u, Dab::Rust, 6, shin);
        } else {
            disc(k, v(x - 0.1, 4.2, 8.4), side, 3.62 * u, 2.8 * u, Dab::JointDark, 5, toe);
            k.lathe(v(x - 1.4, 4.2, 8.4), rz(90.0), &[(0.7 * u, 0.5 * u), (0.55 * u, 1.3 * u), (0.0, 1.9 * u)], 10, Dab::Joint, toe);
            k.lathe(v(x - 1.0, 2.6, 0.0), rz(90.0), &[(0.6 * u, 0.6 * u), (0.42 * u, 1.5 * u), (0.0, 2.0 * u), (-1.6 * u, 2.0 * u)], 12, Dab::Second, shin);
            k.hub(v(x - 1.85, 2.6, 0.0), Vec3::X, 0.40 * u, 0.7 * u, 6, Dab::Black, Dab::Black, shin);
        }
        k.hub(v(x, 2.0, 4.3), Vec3::X, 1.4 * u, 2.4 * u, 10, Dab::Rubber, Dab::JointDark, thigh);
        k.plate(v(side * 4.5, 4.0, 4.2), v(0.4, 1.4, 9.0), rx(-11.0), Dab::Rust, thigh);
    }
    let level = W::one(B::ThighR);
    k.rod(v(-6.0, 2.6, 0.0), v(6.0, 2.6, 0.0), 0.5 * u, Dab::JointDark, level);
    k.rod(v(-6.0, 4.2, 8.4), v(6.0, 4.2, 8.4), 0.5 * u, Dab::JointDark, level);
    // a door off a blue car for a floor, and somebody's number for a bumper
    dipped(k, Seat::LegL, |k| {
        k.block(v(0.0, 6.6, 4.4), v(9.6, 1.1, 11.0), rx(-4.0), 0.3 * u, Dab::Trim, on);
        board(k, v(0.0, 4.0, -2.75), Vec3::NEG_X, Vec3::Y, Vec2::new(8.0, 2.5) * u, 0.3 * u, PLATE, Dab::Joint, on);
    });
    for x in [-3.0f32, 3.0] { k.cone(v(x, 4.1, -2.6), v(x, 6.2, 0.4), 0.30 * u, 0.30 * u, 6, Dab::JointDark, Dab::JointDark, on); }
    // ---- the cabinet
    let open = shell::open(&k.l);
    if open {
        guts(k, v(0.0, 14.8, 2.6), v(6.8, 11.0, 5.2), on);
    }
    set(k, v(0.0, 0.0, 2.6), no, |k| {
        wall(k, FILE, &cuts(u, [[0.0, 21.6, 4.5, 3.3, 3.3, 0.24], [0.9, 21.2, 4.8, 3.6, 3.5, 0.28], [19.0, 7.9, 4.8, 3.6, 3.5, 0.28], [19.9, 7.4, 4.5, 3.3, 3.3, 0.24]]), [Some(Dab::ShellLight), Some(Dab::ShellDark)], on);
        for (row, y) in [18.9f32, 15.7, 12.5, 9.4].into_iter().enumerate() {
            for (col, x) in [2.25f32, -2.25].into_iter().enumerate() {
                let n = row * 2 + col;
                // (one of them never quite shuts)
                if n == 7 { continue }
                if !there(k, 20 + n as i64, 0.7) { k.plate(v(x, y, -3.5), v(3.9, 2.7, 0.4), no, Dab::Black, on); continue }
                k.block(v(x, y - 0.75, -3.9), v(1.5, 0.42, 0.55), no, 0.12 * u, Dab::Joint, on);
            }
        }
        // and what is in it, he will not say
        let (x, y) = (-2.25f32, 9.4f32);
        k.block(v(x, y, -4.5), v(4.0, 2.75, 2.0), no, 0.14 * u, Dab::Shell, on);
        k.plate(v(x, y + 1.36, -4.45), v(3.5, 0.12, 1.5), no, Dab::Black, on);
        k.block(v(x, y - 0.55, -5.62), v(1.5, 0.42, 0.45), no, 0.12 * u, Dab::Joint, on);
        dipped(k, Seat::LegL, |k| {
            for (i, (dx, long)) in [(-0.75f32, 0.85f32), (-0.18, 1.02), (0.40, 0.94)].into_iter().enumerate() {
                let c = v(x + dx, y + 1.42, -5.25);
                let q = rx(-12.0 - 4.0 * i as f32);
                k.block(c, v(0.46, 0.48, 0.9), q, 0.12 * u, Dab::Shell, on);
                k.block(c + v(0.0, -long * 0.42, -0.46), v(0.42, long * 0.9, 0.42), q, 0.12 * u, Dab::Shell, on);
            }
        });
    });
    // ---- shoulders: a scaffolding pole, a road sign, and half a kettle
    k.rod(v(-7.2, 20.9, 0.2), v(7.2, 20.9, 0.2), 0.56 * u, Dab::Joint, on);
    for side in [-1.0f32, 1.0] { k.block(v(side * 5.1, 20.9, 0.2), v(1.0, 1.7, 1.7), no, 0.2 * u, Dab::Rust, on); }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        if k.bare[1 + i] { let a = k.s.arm_at(side); k.socket(Vec3::new(side * (a.x - 0.5 * u), a.joint, 0.0), Vec3::X * side, 0.8 * u, on); }
    }
    if there(k, 31, 0.6) {
        let out = Vec3::new(0.74, 0.58, -0.34).normalize();
        let r = Vec3::Y.cross(out).normalize();
        dipped(k, Seat::LegL, |k| board(k, v(7.6, 22.7, 0.0), r, out.cross(r), Vec2::new(6.8, 6.4) * u, 0.0, SIGN, Dab::Joint, on));
        k.block(v(6.7, 21.9, 0.1), v(1.6, 0.4, 0.9), rz(-36.0), 0.1 * u, Dab::Joint, on);
    }
    k.lathe(v(-7.0, 21.6, 0.1), rz(16.0), &[(1.5 * u, 0.6 * u), (1.2 * u, 1.7 * u), (0.4 * u, 2.4 * u), (-0.5 * u, 2.6 * u)], 10, Dab::Second, on);
    // ---- the crate on its back, and what it has not sorted yet: pipes, a spring, the handlebars of a bicycle
    let (cz, cy) = (9.4f32, 15.2f32);
    for y in [-4.2f32, -1.4, 1.4, 4.2] { let p = [v(-4.4, cy + y, cz - 2.8), v(4.4, cy + y, cz - 2.8), v(4.7, cy + y, cz + 2.8), v(-4.7, cy + y, cz + 2.8)]; wire(k, &p, if y > 4.0 { 0.24 } else { 0.13 } * u, true, Dab::Joint, &|_| on); }
    for i in 0..5 { let x = -4.4 + 2.2 * i as f32; wire(k, &[v(x, cy + 4.2, cz + 2.8), v(x * 0.96, cy - 4.2, cz + 2.7), v(x * 0.92, cy - 4.2, cz - 2.7)], 0.13 * u, false, Dab::Joint, &|_| on); }
    for side in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.rod(v(side * 4.6, cy + 4.2, cz + z * 1.4), v(side * 4.4, cy - 4.2, cz + z * 1.3), 0.12 * u, Dab::Joint, on); } }
    k.block(v(0.0, cy - 2.6, cz), v(8.0, 3.0, 4.6), no, 0.6 * u, Dab::Rust, on);
    dipped(k, Seat::LegL, |k| {
        k.cone(v(2.4, cy + 7.6, cz + 1.0), v(1.2, cy - 2.4, cz - 0.6), 0.52 * u, 0.52 * u, 8, Dab::Own, Dab::Black, on);
        k.cone(v(0.9, cy + 5.8, cz + 2.0), v(1.4, cy - 2.4, cz + 0.8), 0.40 * u, 0.40 * u, 8, Dab::Joint, Dab::Black, on);
        k.block(v(-2.4, cy + 0.4, cz + 0.6), v(3.0, 3.6, 2.6), rz(18.0) * ry(20.0), 0.3 * u, Dab::Trim, on);
    });
    spring(k, v(3.4, cy + 3.8, cz - 1.0), v(3.2, cy - 1.0, cz - 1.0), 0.9 * u, 4.0, 0.2 * u, Dab::JointDark, on, on);
    if there(k, 33, 0.7) {
        k.hose(&[v(-3.8, cy + 7.0, cz + 2.8), v(-4.4, cy + 7.9, cz + 0.6), v(-2.0, cy + 8.6, cz - 0.6), v(0.4, cy + 7.9, cz + 0.6), v(-0.2, cy + 7.0, cz + 2.8)], 0.30 * u, Dab::Joint, &|_| on);
        k.rod(v(-2.0, cy + 8.6, cz - 0.6), v(-1.6, cy - 1.0, cz), 0.30 * u, Dab::Joint, on);
        for x in [-3.7f32, -0.3] { k.cone(v(x, cy + 6.9, cz + 3.0), v(x, cy + 6.7, cz + 4.6), 0.44 * u, 0.40 * u, 8, Dab::Black, Dab::Black, on); }
    }
    // a length of stove pipe, with a hat on it against the rain
    let p = [v(4.9, 8.6, 6.6), v(5.3, 17.0, 6.8), v(5.0, 21.6, 7.4)];
    k.cone(p[1], p[0], 0.80 * u, 0.84 * u, 8, Dab::Black, Dab::Black, on);
    k.cone(p[2], p[1], 0.80 * u, 0.80 * u, 8, Dab::Rust, Dab::Black, on);
    k.collar(p[1], Vec3::Y, 0.98 * u, 0.5 * u, Dab::JointDark, on);
    if there(k, 34, 0.9) { k.cone(p[2] + v(0.0, 1.7, 0.1), p[2] + v(0.0, 0.8, 0.0), 0.12 * u, 1.35 * u, 8, Dab::Black, Dab::Black, on); k.rod(p[2] + v(0.5, 1.0, 0.0), p[2] + v(0.5, -0.4, 0.0), 0.10 * u, Dab::Joint, on); }
    // ---- a neck off a vacuum cleaner, with a jubilee clip at either end. It pokes forward
    let (a, b) = (Vec3::new(0.0, k.s.chin, 0.4 * u), v(0.0, 21.4, 2.4));
    let w = nape(B::Chest, b.y, a.y);
    k.bellows(a, b, 1.35 * u, 0.24 * u, 6, &|t| w(a.y + (b.y - a.y) * t));
    k.collar(b + v(0.0, 0.3, -0.1), a - b, 1.5 * u, 0.5 * u, Dab::Joint, on);
    k.cable(&[b + v(1.2, 0.4, 0.6), v(2.3, 23.6, 2.6), a + v(1.3, 0.4, 0.8)], 0.17 * u, 2, &|t| w(b.y + (a.y - b.y) * t));
    scruff(k, 1.2 * u);
}

/// On their right a magnet with what has stuck to it; on their left a tin-opener, that it has also used on itself.
fn teta_arm(k: &mut Kit) {
    let a = k.arm();
    let (u, side, no) = (unit(k, TETA), k.side(), Quat::IDENTITY);
    let [_, up, fo, ha, fi, _] = a.upper;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.knuckle(a.shoulder, Vec3::X, 1.05 * u, 2.4 * u, W::one(up));
    let fore = a.elbow.y - a.wrist.y;
    if k.made() > 0.0 {
        // a length of angle iron, and half a shock absorber
        k.block((a.shoulder + a.elbow) * 0.5 + d(side * 0.35, 0.0, 0.0), Vec3::new(0.4 * u, a.shoulder.y - a.elbow.y, 1.5 * u), no, 0.08 * u, Dab::Rust, W::one(up));
        k.block((a.shoulder + a.elbow) * 0.5 + d(0.0, 0.0, 0.6), Vec3::new(1.2 * u, a.shoulder.y - a.elbow.y, 0.36 * u), no, 0.08 * u, Dab::Rust, W::one(up));
        k.bolts(a.shoulder + d(side * 0.6, -1.8, -0.1), a.elbow + d(side * 0.6, 1.6, -0.1), 3, Vec3::X * side, 0.26 * u, Dab::Joint, W::one(up));
        k.knuckle(a.elbow, Vec3::X, 0.95 * u, 2.3 * u, W::one(fo));
        k.piston(a.elbow - d(0.0, 0.5, 0.0), a.wrist, 0.62 * u, W::one(fo), W::one(fo));
        spring(k, a.elbow - d(0.0, 0.7, 0.0), a.wrist + d(0.0, 0.5, 0.0), 1.0 * u, 3.5, 0.2 * u, Dab::JointDark, W::one(fo), W::one(fo));
        k.hub(a.wrist, Vec3::Y, 0.95 * u, 0.7 * u, 8, Dab::JointDark, Dab::Joint, W::one(ha));
        // the magnet: a horseshoe, with bright ends, and it is always on
        let c = a.wrist - d(0.0, 2.4, 0.0);
        let bend = |t: f32| c + d(0.0, t.sin() * 1.75, t.cos() * 1.75);
        let n = 7;
        for i in 0..n {
            let (p, q) = (bend(i as f32 / n as f32 * TAU * 0.5), bend((i + 1) as f32 / n as f32 * TAU * 0.5));
            k.block((p + q) * 0.5, Vec3::new(1.3 * u, p.distance(q) + 0.26 * u, 1.05 * u), facing(q - p, Vec3::X), 0.12 * u, Dab::Trim, W::one(ha));
        }
        for z in [-1.75f32, 1.75] {
            k.block(c + d(0.0, -0.55, z), d(1.3, 1.2, 1.05), no, 0.12 * u, Dab::Trim, W::one(ha));
            k.block(c + d(0.0, -1.65, z), d(1.34, 1.1, 1.09), no, 0.12 * u, Dab::Joint, W::one(ha));
        }
        for i in 0..9 {
            let j = |m: i64| hash01(k.l.seed as u64 ^ 0x4A11, &[i, m]) - 0.5;
            let z = if i % 2 == 0 { -1.75 } else { 1.75 };
            k.rod(c + d(j(1) * 0.9, -2.15, z + j(2) * 0.9), c + d(j(1) * 0.9 + j(3) * 1.4, -2.7 - 0.8 * (j(4) + 0.5), z + j(2) * 0.9 + j(5) * 1.4), 0.10 * u, if i % 3 == 0 { Dab::Rust } else { Dab::JointDark }, W::one(ha));
        }
        k.hub(c + d(0.3, -2.4, -1.7), Vec3::new(0.2, 1.0, 0.1), 0.48 * u, 0.2 * u, 8, Dab::Trim, Dab::Second, W::one(ha));
    } else {
        // the leg of a chair, and the two handles of the opener
        k.lathe(a.elbow, no, &[(a.shoulder.y - a.elbow.y, 0.66 * u), ((a.shoulder.y - a.elbow.y) * 0.72, 0.60 * u), ((a.shoulder.y - a.elbow.y) * 0.66, 0.92 * u), ((a.shoulder.y - a.elbow.y) * 0.56, 0.62 * u), (0.0, 0.50 * u)], 8, Dab::Own, W::one(up));
        k.knuckle(a.elbow, Vec3::X, 0.95 * u, 2.3 * u, W::one(fo));
        for z in [-0.78f32, 0.78] {
            k.block(a.elbow.lerp(a.wrist, 0.52) + d(0.0, 0.0, z), Vec3::new(0.62 * u, fore * 0.96, 0.95 * u), rx(z * 5.0), 0.2 * u, Dab::Joint, W::one(fo));
            k.block(a.elbow.lerp(a.wrist, 0.40) + d(0.0, 0.0, z * 1.18), Vec3::new(0.86 * u, fore * 0.56, 0.9 * u), rx(z * 5.0), 0.24 * u, Dab::Trim, W::one(fo));
        }
        k.hub(a.wrist, Vec3::X, 1.0 * u, 0.9 * u, 10, Dab::Joint, Dab::JointDark, W::one(ha));
        k.block(a.wrist - d(0.0, 1.3, 0.0), d(0.6, 2.2, 1.6), no, 0.16 * u, Dab::Joint, W::one(ha));
        // the wheel with teeth that turns the tin, the one with an edge that goes into it, and the key
        k.cog(a.wrist + d(-side * 0.55, -2.1, 0.0), Vec3::X, 1.25 * u, 0.42 * u, 11, Dab::Joint, W::one(fi));
        k.cone(a.wrist + d(side * 0.75, -2.6, 0.0), a.wrist + d(side * 0.35, -2.6, 0.0), 0.2 * u, 1.35 * u, 12, Dab::Joint, Dab::JointDark, W::one(fi));
        k.cone(a.wrist + d(side * 0.36, -2.6, 0.0), a.wrist + d(side * 0.10, -2.6, 0.0), 1.35 * u, 0.6 * u, 12, Dab::Joint, Dab::JointDark, W::one(fi));
        k.rod(a.wrist + d(0.0, -2.1, 0.0), a.wrist + d(side * 1.9, -1.9, 0.0), 0.24 * u, Dab::JointDark, W::one(ha));
        k.block(a.wrist + d(side * 2.0, -1.9, 0.0), d(0.3, 0.9, 2.6), rx(28.0), 0.12 * u, Dab::Joint, W::one(ha));
    }
}

/// A biscuit tin, a headlamp out of a car, a gauge off a boiler, and a colander.
fn teta_head(k: &mut Kit) {
    let u = unit(k, 10.6);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    cuff(k, 1.5 * u, 0.7 * u, Dab::Joint);
    if shell::open(&k.l) {
        k.block(v(0.0, 4.0, 0.6), d(5.6, 4.4, 3.6), no, 0.5 * u, Dab::Black, h);
        k.cog(v(-1.6, 4.4, 1.2), Vec3::X, 1.9 * u, 0.4 * u, 10, Dab::Rust, h);
        for (i, x) in [-2.0f32, 0.4, 2.2].into_iter().enumerate() { k.cable(&[v(x, 6.4, -1.0), v(x * 1.2, 5.8, 1.6), v(x * 0.7, 3.0, 2.6), v(x * 0.4, 0.6, 1.2)], 0.19 * u, i, &|_| h); }
    }
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| {
        wall(k, TIN, &[cut(0.0, 7.7, 4.2, 2.7, 2.7, 0.7), cut(1.0, 7.4, 4.5, 3.0, 3.0, 0.8), cut(12.0, 0.9, 4.5, 3.0, 3.0, 0.8), cut(12.9, 0.5, 4.2, 2.7, 2.7, 0.7)], [Some(Dab::Second), Some(Dab::SecondDark)], h);
    });
    // the front of it, and what has been let into the front of it
    let at = |x: f32, y: f32, z: f32| v(4.25 - x / 52.0 * 8.5, 7.25 - y / 52.0 * 6.2, z);
    k.screen([at(0.0, 0.0, -3.06), at(52.0, 0.0, -3.06), at(52.0, 52.0, -3.06), at(0.0, 52.0, -3.06)], [0.0, 1.0], [0.0, 1.0]);
    // (the lamp: a chrome bowl, the glass standing out of it)
    let (cx, cy, rx_, ry_) = (17.0f32, 18.0f32, 14.0f32, 16.5f32);
    let c = at(cx, cy, -3.1);
    let n = 5;
    for a in 0..n {
        for b in 0..n {
            let f = |a: usize, b: usize| {
                // (a square laid on a round: its corners are drawn in to the rim)
                let (p, q) = (a as f32 / n as f32 * 2.0 - 1.0, b as f32 / n as f32 * 2.0 - 1.0);
                let (x, y) = (p * (1.0 - q * q * 0.5).sqrt(), q * (1.0 - p * p * 0.5).sqrt());
                (at(cx + x * rx_, cy + y * ry_, -3.75 - 0.75 * (1.0 - x * x - y * y).max(0.0)), Vec2::new((cx + x * rx_) / 52.0, (cy + y * ry_) / 52.0) * crate::body::face::FACE as f32)
            };
            let q = [f(a, b), f(a, b + 1), f(a + 1, b + 1), f(a + 1, b)].map(|(p, uv)| V { p, uv, w: h, c: WHITE });
            if (q[2].p - q[0].p).cross(q[3].p - q[1].p).z <= 0.0 { k.f.quad(q[0], q[1], q[2], q[3]) } else { k.f.quad(q[3], q[2], q[1], q[0]) }
        }
    }
    let r = rx_ / 52.0 * 8.5;
    set(k, c, Quat::from_rotation_x(-TAU * 0.25), |k| {
        k.lathe(Vec3::ZERO, no, &[(0.7 * u, (r + 0.05) * u), (0.62 * u, (r + 0.42) * u), (0.1 * u, (r + 0.50) * u), (-0.2 * u, (r + 0.1) * u)], 16, Dab::Joint, h);
    });
    // the gauge, that somebody screwed on
    let g = at(41.0, 15.5, -3.1);
    hoop(k, g + d(0.0, 0.0, -0.10), Vec3::Z, 1.62 * u, 0.30 * u, 0.46 * u, 14, Dab::Trim, h);
    // what it hears with, on their left a tap and on their right the bell of a telephone
    k.hub(v(-4.8, 4.0, 0.2), Vec3::X, 0.62 * u, 1.0 * u, 8, Dab::Trim, Dab::Trim, h);
    k.hose(&[v(-5.2, 4.0, 0.2), v(-6.3, 4.1, 0.0), v(-6.5, 3.0, -0.2)], 0.40 * u, Dab::Trim, &|_| h);
    k.rod(v(-5.4, 4.2, 0.2), v(-5.4, 5.6, 0.2), 0.20 * u, Dab::Trim, h);
    k.block(v(-5.4, 5.7, 0.2), d(0.44, 0.44, 1.9), no, 0.12 * u, Dab::Trim, h);
    k.lathe(v(4.4, 4.2, 0.3), rz(-90.0), &[(0.95 * u, 0.3 * u), (0.8 * u, 0.9 * u), (0.3 * u, 1.4 * u), (0.0, 1.55 * u)], 10, Dab::Joint, h);
    // ---- the colander, pushed back a little and over one ear
    if there(k, 9, 0.35) {
        set(k, v(0.25, 6.75, 0.35), rz(-7.0) * rx(7.0), |k| {
            spun(k, Vec3::ZERO, no, SIEVE, &[(3.7 * u, 1.3 * u), (3.3 * u, 2.6 * u), (2.2 * u, 3.9 * u), (0.75 * u, 4.75 * u), (0.2 * u, 4.95 * u)], 16, h);
            k.hub(d(0.0, 3.72, 0.0), Vec3::Y, 1.32 * u, 0.10 * u, 12, Dab::Second, Dab::Second, h);
            hoop(k, d(0.0, 0.12, 0.0), Vec3::Y, 5.35 * u, 0.62 * u, 0.24 * u, 18, Dab::Second, h);
            for side in [-1.0f32, 1.0] { wire(k, &(0..=6).map(|i| { let g = i as f32 / 6.0 * TAU * 0.5; d(side * (5.2 + g.sin() * 1.1), 0.12, g.cos() * 1.5) }).collect::<Vec<_>>(), 0.22 * u, false, Dab::Joint, &|_| h); }
            for g in [30.0f32, 150.0, 270.0] { k.rod(ry(g) * d(0.0, 3.6, 0.9), ry(g) * d(0.0, 4.2, 1.2), 0.24 * u, Dab::Joint, h); }
        });
    }
}

pub fn teta_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let old = shell::age(q.l);
    let ink = |h: u32, s: Stuff| Ink::new(Rgb::hex(h), s);
    // (nothing on it was new when it was put on)
    let tired = |x: i32, y: i32, i: Ink, k: f32| { let n = crate::noise::tile_value(q.seed ^ 0x7E7A, x as f32 / 7.0, y as f32 / 6.0, 64) * 0.75 + hash01(q.seed ^ 0x7E, &[x as i64, y as i64]) * 0.25; if n < k { Ink { c: Rgb::hex(if n < k * 0.6 { 0x6A3E26 } else { 0x8A5A38 }), s: Stuff::Metal, ..i } } else { i } };
    match seat {
        Seat::Head => {
            // holes, in rings, as a colander has them
            plot(c, q, SIEVE, 0.3, &|o| {
                let ring = o.py / 3;
                if (1..5).contains(&ring) && o.py % 3 == 1 && (o.gx + ring % 2 * 2) % 4 < 2 { return None }
                Some(tired(o.gx, o.py, Ink::new(t.second, Stuff::Metal).lit(0.3), 0.14 + 0.03 * old))
            });
            // what was printed on the tin: a border, and somebody's name for a biscuit
            plot(c, q, TIN, 0.5, &|o| {
                let i = if (1.2..2.2).contains(&o.y) || (10.8..11.8).contains(&o.y) { ink(0xC8A24A, Stuff::Enamel) } else { ink(0x2E5E62, Stuff::Enamel) };
                let i = if o.face % 2 == 1 && o.says("RICH", 0.0, 4.0) || o.face == 2 && (o.says("TEA", 0.0, 3.0) || o.says("ASSTD", 0.0, 6.4)) { ink(0xE6D8B0, Stuff::Enamel) } else { i };
                Some(tired(o.gx, o.py + 40, i, 0.22 + 0.04 * old))
            });
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        Seat::Torso => {
            plot(c, q, FILE, 0.5, &|o| {
                let mut i = Ink::new(t.shell, Stuff::Enamel);
                if o.face == 0 {
                    // eight little drawers, and a card in the front of each. There is none in the last
                    let (col, row) = ((o.x > 0.0) as usize, ((o.y - 1.5) / 4.55).floor() as i32);
                    let (x, y) = (o.x - if col == 1 { 3.1 } else { -3.1 }, o.y - 1.5 - 4.55 * (row as f32 + 0.5));
                    if (0..4).contains(&row) {
                        let e = (2.9 - x.abs()).min(2.05 - y.abs());
                        i = if e < 0.0 { i.lit(-1.6) } else { i.lit(0.3).seam(e + 0.3) };
                        let n = row as usize * 2 + col;
                        if n < 7 && x.abs() < 2.3 && (-1.6..1.1).contains(&y) {
                            let w = ["FE", "CU", "AL", "PB", "TI", "AG", "AU"][n];
                            i = ink(0xD8CCA4, Stuff::Cloth);
                            if shell::written(w, (x * 2.0).floor() as i32 + 4, (y * 2.0).floor() as i32 + 3) { i = ink(0x2A2420, Stuff::Cloth) }
                        }
                    }
                } else if o.face == 2 { i = i.seam((o.y - 10.0).abs() + 0.3) } else {
                    // stickers, as such things collect them: a mark for poison, half off
                    if o.within(0.6, 7.0, 4.4, 4.4) > 0.0 { i = ink(if (o.x - 0.6).abs() + (o.y - 7.0).abs() < 1.1 { 0x1E1C1A } else { 0xD8B038 }, Stuff::Cloth) }
                }
                let card = i.s == Stuff::Cloth;
                Some(tired(o.gx, o.py, i, (0.20 + 0.012 * o.y + 0.04 * old) * if card { 0.62 } else { 1.0 }))
            });
            // a triangle with a red edge, that used to mean something to somebody
            scene(c, q, SIGN, 0.5, &|x, y| {
                let (fx, fy) = ((x as f32 + 0.5) / 12.0 - 1.0, (y as f32 + 0.5) / 12.0 - 1.0);
                let e = (0.92 - fy).min((fy + 0.95 - 2.0 * (fx.abs() - 0.03)) * 0.47);
                if e < 0.0 { return None }
                let i = if e < 0.24 { ink(0xB8342A, Stuff::Enamel) } else if fx.abs() < 0.11 && (-0.22..0.36).contains(&fy) || fx.abs() < 0.11 && (0.48..0.66).contains(&fy) { ink(0x1E1C1A, Stuff::Enamel) } else { ink(0xDCD8CC, Stuff::Enamel) };
                Some(tired(x + 60, y, i, 0.16 + 0.04 * old))
            });
            let num = format!("{} TET", number(q.l.seed, 3));
            scene(c, q, PLATE, 0.5, &|x, y| Some(tired(x + 90, y, if x == 0 || y == 0 || x == 31 || y == 9 || shell::written(&num, x - 3, y - 2) { ink(0x1E1C1A, Stuff::Enamel) } else { ink(0xD8B038, Stuff::Enamel) }, 0.12)));
            q.dabs(c, seat, Stuff::Metal, Rgb::hex(0x7A5234));
            paints(c, q, Seat::LegL, Stuff::Enamel, Paint { shell: 0xD9D6D5, second: 0x3A3836, trim: 0x3E5E8A, ..q.l.model().paint }, 0xB06A44);
        }
        _ => { q.dabs(c, seat, Stuff::Metal, Rgb::hex(0x7A5234)); q.own(c, seat, Rgb::hex(0x7A5234), Stuff::Timber) }
    }
}

/// A lamp with a tin eyelid, a needle on a dial, and a mouth it has cut for itself, with the edges left as they were.
pub fn teta_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let tin = Rgb::hex(0x2E5E62);
    let old = m.age();
    visage::ground(&mut c, m, tin, 0.03);
    // the print on the tin, and the rust that is coming through it
    all(|x, y, fx, fy| {
        if (2..4).contains(&y) || (48..50).contains(&y) { c.set(x, y, Rgb::hex(0xC8A24A)) }
        let n = crate::noise::tile_value(m.seed ^ 0x7E7A, fx / 11.0, fy / 9.0, 64) * 0.75 + m.h(x as i64, y as i64) * 0.25;
        let k = 0.24 + 0.04 * old;
        if n < k { c.over(x, y, Rgb::hex(if n < k * 0.7 { 0x6A3E26 } else { 0x96633E }), 0.88) }
    });
    // ---- the lamp
    let (cx, cy, rx, ry) = (17.0f32, 18.0f32, 14.0f32, 16.5f32);
    let glow = t.glow;
    let lid = d.lid[0];
    all(|x, y, fx, fy| {
        let r = ((fx - cx) / rx).hypot((fy - cy) / ry);
        if r > 1.04 { return }
        let inn = (fx - cx) / rx;
        let top = cy - ry - 1.0 + 2.05 * ry * (1.0 - lid.min(1.0)) + if lid < 1.0 || d.slant != 0.0 { d.slant * inn * 7.5 + 2.0 * d.slant.max(0.0) } else { 0.0 } - d.brow * 1.2;
        let low = cy + ry + 1.0 - d.squint * 13.0 - if d.merry { 15.0 - 0.075 * (fx - cx).powi(2) } else { d.smile.max(0.0) * 3.5 };
        let top = if d.merry { cy - ry * 0.55 } else { top };
        let shut = if m.on { fy < top || fy > low } else { fy < cy + 1.0 };
        if shut {
            // half of a tin lid, with the rings pressed in it
            let e = if m.on && fy > low { fy - low } else if m.on { top - fy } else { cy + 1.0 - fy };
            let ring = ((r * 5.0) as i32) % 2 == 0;
            let col = t.second.scale(if e < 1.1 { 1.12 } else if ring { 0.72 } else { 0.84 });
            c.set(x, y, col);
            return;
        }
        // fluted glass before a bowl of silver, and the bulb in it, that looks about
        let flute = [1.0f32, 1.10, 0.92, 0.84][(x.rem_euclid(4)) as usize];
        let (bx, by) = (cx + d.gaze[0] * 5.0, cy - d.gaze[1] * 5.5);
        let e = (fx - bx).hypot((fy - by) * 0.90);
        let small = 2.2 + 2.8 * d.pupil;
        if d.power > 0.0 {
            let col = if e < small { Rgb::hex(0x2A2016) } else if e < small + 1.8 { Rgb::hex(0xFFFFF0) } else { glow.lerp(Rgb::hex(0xA8783A), ((e - small) / 17.0).clamp(0.0, 0.85)) };
            let col = col.scale((0.24 + 0.76 * d.power) * if e < small { 1.0 } else { flute });
            if e < small { c.set(x, y, col) } else { lit(&mut c, x, y, col) }
        } else {
            c.set(x, y, Rgb::hex(0x6E7274).scale(flute * (1.0 - 0.45 * r)));
            if e < 4.0 { c.set(x, y, Rgb::hex(0x3A3C3E)) }
        }
        if (fx - cx + 6.0).hypot(fy - cy + 8.0) < 2.2 { c.over(x, y, Rgb::WHITE, 0.8) }
    });
    // ---- the gauge. Nobody knows what it was a gauge of; it goes up when things are bad
    let (gx, gy, gr) = (41.0f32, 15.5f32, 9.0f32);
    let high = (0.30 - d.smile * 0.26 + d.slant.max(0.0) * 0.42 + (d.lid[1] - 1.0).max(0.0) * 1.6 + if d.teeth { 0.30 } else { 0.0 } + 0.15 * m.dread).clamp(0.02, 0.98);
    let high = if m.on { high } else { 0.0 };
    all(|x, y, fx, fy| {
        let (dx, dy) = ((fx - gx) / gr, (fy - gy) / (gr * 1.16));
        let r = dx.hypot(dy);
        if r > 1.0 { return }
        // from lower left round over the top to lower right
        let a = (dx.atan2(-dy) / TAU + 0.5).rem_euclid(1.0);
        let on = (a - 0.12) / 0.76;
        let mut col = Rgb::hex(0xE4DEC8).scale(1.04 - 0.16 * r);
        if (0.70..0.92).contains(&r) && (0.0..1.0).contains(&on) { col = if on > 0.74 { Rgb::hex(0xB8342A) } else if ((on * 14.0) as i32) % 2 == 0 { Rgb::hex(0x3A342C) } else { col } }
        c.set(x, y, col);
    });
    let a = (0.12 + 0.76 * high - 0.5) * TAU;
    for i in 0..14 { let q = i as f32 * 0.5 - 1.6; let (x, y) = (gx + a.sin() * q, gy - a.cos() * q * 1.16); c.set(x as i32, y as i32, Rgb::hex(0x14100C)); if i < 6 { c.set(x as i32 + 1, y as i32, Rgb::hex(0x14100C)) } }
    if d.lid[1] < 0.35 && m.on || d.merry { for y in 5..27 { for x in 32..50 { let (dx, dy) = ((x as f32 + 0.5 - gx) / gr, (y as f32 + 0.5 - gy) / (gr * 1.16)); if dx.hypot(dy) <= 1.0 && dy < if d.merry { -0.1 } else { 0.3 } { c.over(x, y, Rgb::hex(0x4A4438), 0.55) } } } }
    // ---- the mouth: it goes along under both, and wherever the wheel bit there is a tooth of tin
    let half = 15.0 + 3.0 * d.wide + 2.5 * d.smile.abs();
    let bite = if d.teeth { 5.0 } else { 3.6 };
    for x in (26.0 - half) as i32..(26.0 + half) as i32 {
        let v = (x as f32 + 0.5 - 26.0) / half;
        let y = 42.5 + d.smile * 7.0 * (0.42 - v * v);
        let open = (1.0 - v * v).max(0.0).powf(0.4) * (2.5 + d.open * 4.6 + if d.teeth { 1.4 } else { 0.0 });
        let saw = |o: i32| { let p = (x + o).rem_euclid(5) as f32; (2.5 - (p - 2.0).abs()) / 2.5 * bite };
        let (a, b) = ((y - open - 1.0 + saw(0) * 0.62).round() as i32, (y + open + 0.6 - saw(2) * 0.62).round() as i32);
        for yy in a..=b.max(a) { c.set(x, yy, Rgb::hex(0x0C0A09)) }
        c.over(x, a - 1, Rgb::hex(0xDCE4E4), 0.85);
        c.over(x, a - 2, Rgb::hex(0x1A2C2E), 0.45);
        c.over(x, b.max(a) + 1, Rgb::hex(0xC4CCCC), 0.80);
        if d.open > 0.35 && (a + 2..b - 1).contains(&(y as i32)) { c.set(x, y as i32, Rgb::hex(0x5A2A14)) }
    }
    if d.tears > 0.05 {
        // rust, in water
        for y in 33..(34.0 + 15.0 * d.tears) as i32 { c.over(16, y, Rgb::hex(0xA8602E), 0.85); c.over(17, y, Rgb::hex(0xC88850), 0.70) }
        let q = 33 + ((st.clock * 0.5).fract() * 14.0) as i32;
        for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { c.set(16 + dx, q + dy, Rgb::hex(0xE0A868)) }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ---------------------------------------------------------------- 8 Drain
// A length of pipe that goes down pipes. Its belts are set at a slant because where it works the floor is; its lamps stand
// in a ring round the one eye it needs; and it is a cleaner orange above a certain line than below it.
pub const DRAIN: f32 = 23.4;
pub static DRAIN_CAST: Mould = { const G: f32 = 53.0 / DRAIN; Mould {
    torso: &[[0.0, 3.4 * G, 4.0 * G, 19.0 * G], [10.0, 4.0 * G, 4.4 * G, 20.0 * G], [20.0, 3.0 * G, 4.0 * G, 19.0 * G]], arm: &[[0.0, 0.9 * G, 0.9 * G], [20.0, 0.7 * G, 0.7 * G]],
    leg: &[[0.0, 1.5 * G, 2.9 * G, 2.9 * G, 5.8 * G], [24.0, 1.5 * G, 2.9 * G, 2.9 * G, 5.8 * G], [26.0, 1.0 * G, 2.9 * G, 2.9 * G, 2.0 * G]],
    head: [8.2 * G, 8.6 * G, 7.0 * G], shoulder: 11.4 * G, hip: 4.0 * G, crotch: 3.0 * G, knee: 3.2 * G, ankle: 19.0 * G, joint: 2.8 * G, elbow: 6.6 * G, wrist: 10.0 * G, hand: 2.4 * G, reach: 5.6 * G, foot: [19.05 * G, 2.0 * G], neck: 1.1 * G,
} };
const PIPE: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 20 };
const DRUM: Skin = Skin { x: 0, y: 46, front: 13, side: 13, rows: 6 };
const SLIME: u32 = 0x5E7A26;

pub fn drain(k: &mut Kit) {
    match k.seat { Seat::Head => drain_head(k), Seat::Torso => drain_body(k), _ => stock(k) }
}
fn drain_body(k: &mut Kit) {
    let u = unit(k, DRAIN);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    // ---- the belts, each leaning on the wall of a pipe that is not there
    for side in [-1.0f32, 1.0] {
        let level = W::one(B::leg(side)[0]);
        set(k, v(side * 5.5, 3.3, 7.6), rz(side * 34.0), |k| {
            belt(k, 0.0, &[[-7.2, 0.0, 2.35], [7.2, 0.0, 2.35]].map(|q| q.map(|n| n * u)), 2.9 * u, 0.55 * u, 42, level);
            for s in [-1.0f32, 1.0] {
                // (boxed in: what gets into a chain down there does not come out)
                k.hull(v(s * 1.25, 0.0, 0.0), rz(90.0), &[[0.22, 2.0, 8.9, 0.0, 0.0], [-0.22, 2.0, 8.9, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.62, if s == side { Dab::Second } else { Dab::Black }, &|_| level);
            }
            for z in [-7.2f32, -2.4, 2.4, 7.2] {
                k.hub(v(side * 1.55, 0.0, z), Vec3::X, 0.92 * u, 0.36 * u, 8, Dab::JointDark, Dab::JointDark, level);
                k.bolt(v(side * 1.72, 0.0, z), Vec3::X * side, 0.34 * u, Dab::Joint, level);
            }
            k.block(v(side * 1.5, 2.15, 0.0), v(0.5, 0.5, 15.2), no, 0.12 * u, Dab::Shell, level);
        });
        // the struts it is held on by, and a spring that pushes it out
        for z in [2.4f32, 12.6] {
            k.cone(v(side * 5.4, 4.8, z), v(side * 2.6, 7.4, z), 0.55 * u, 0.7 * u, 6, Dab::Second, Dab::Second, on);
            k.knuckle(v(side * 5.1, 5.0, z), Vec3::Z, 0.66 * u, 1.7 * u, level);
        }
        spring(k, v(side * 5.6, 5.4, 7.6), v(side * 3.4, 8.4, 7.6), 0.62 * u, 4.5, 0.17 * u, Dab::Bone, level, on);
    }
    // ---- the pipe
    if shell::open(&k.l) {
        guts(k, v(0.0, 7.6, 8.0), v(4.8, 4.6, 16.0), on);
    }
    set(k, v(0.0, 7.6, 7.4), rx(90.0), |k| {
        spun(k, Vec3::ZERO, no, PIPE, &r(&[(12.6, 1.5), (12.0, 3.0), (11.0, 3.75), (10.4, 3.9), (-9.6, 3.9), (-10.2, 3.9)]), 14, on);
        k.lathe(v(0.0, -10.0, 0.0), no, &r(&[(0.35, 4.3), (0.0, 4.55), (-0.7, 4.55), (-1.0, 4.1)]), 14, Dab::Second, on);
        for y in [-3.6f32, 4.4, 10.2] { k.hub(v(0.0, y, 0.0), Vec3::Y, 4.12 * u, 0.62 * u, 14, Dab::Second, Dab::Second, on); }
        for i in 0..10 { let g = (i as f32 + 0.5) / 10.0 * TAU; k.bolt(v(g.sin() * 4.15, -10.75, -g.cos() * 4.15), Vec3::NEG_Y, 0.34 * u, Dab::Joint, on); }
        k.hub(v(0.0, -11.0, 0.0), Vec3::Y, 3.6 * u, 0.1 * u, 14, Dab::Black, Dab::Black, on);
        // (a grating, against rats. Something larger has been at it from the inside)
        for (i, x) in [-2.3f32, -0.8, 0.8, 2.3].into_iter().enumerate() {
            let long = (3.75f32 * 3.75 - x * x).sqrt();
            let bow = [0.0f32, 0.3, 1.5, 0.2][i];
            k.hose(&[v(x, -11.1, -long), v(x + bow * 0.55, -11.25 - bow * 0.6, 0.0), v(x, -11.1, long)], 0.24 * u, if i == 2 { Dab::Rust } else { Dab::JointDark }, &|_| on);
        }
    });
    // on top a hatch, with a wheel to it, that somebody has shut from outside
    k.lathe(v(0.0, 11.3, 6.6), no, &r(&[(0.75, 1.7), (0.55, 2.15), (-0.4, 2.3)]), 12, Dab::Shell, on);
    if there(k, 12, 0.6) {
        k.rod(v(0.0, 11.9, 6.6), v(0.0, 13.0, 6.6), 0.26 * u, Dab::Joint, on);
        hoop(k, v(0.0, 13.0, 6.6), Vec3::Y, 1.45 * u, 0.28 * u, 0.28 * u, 12, Dab::Trim, on);
        for g in [0.0f32, 60.0, 120.0] { k.plate(v(0.0, 13.0, 6.6), v(2.5, 0.2, 0.26), ry(g), Dab::Trim, on); }
    }
    for side in [-1.0f32, 1.0] {
        k.hose(&[v(side * 2.7, 10.4, 1.2), v(side * 3.0, 11.6, 1.8), v(side * 3.0, 11.7, 6.6), v(side * 3.0, 11.6, 11.2), v(side * 2.7, 10.4, 11.8)], 0.26 * u, Dab::Joint, &|_| on);
        shoulder(k, side, 3.6 * u, 0.92 * u, on);
    }
    // ---- the line it was let down on: a reel of it behind, and the end, which was cut
    let c = v(0.0, 12.6, 14.4);
    for x in [-2.0f32, 2.0] { k.lathe(c + v(x, 0.0, 0.0), rz(if x < 0.0 { 90.0 } else { -90.0 }), &r(&[(0.3, 1.2), (0.2, 2.9), (0.0, 3.0), (-0.1, 3.0)]), 14, Dab::Second, on); k.block(c + v(x * 1.05, -1.8, 0.0), v(0.5, 2.6, 1.2), no, 0.1 * u, Dab::Black, on); }
    dipped(k, Seat::LegL, |k| {
        for i in 0..5 { k.hub(c + v(-1.5 + 0.75 * i as f32, 0.0, 0.0), Vec3::X, (2.25 + 0.12 * (i % 2) as f32) * u, 0.76 * u, 12, Dab::Shell, Dab::Shell, on); }
        if there(k, 14, 0.5) {
            let p = [c + v(0.6, 0.4, 2.2), v(0.9, 9.6, 18.0), v(1.2, 5.0, 20.4), v(1.8, 1.0, 21.2), v(3.4, 0.4, 23.2)];
            k.hose(&p, 0.36 * u, Dab::Shell, &|_| on);
            for i in 0..4 { let g = i as f32 * 1.7; k.rod(p[4], p[4] + v(0.7 + g.sin() * 0.3, 0.1 + g.cos() * 0.3, 0.7 + g.cos() * 0.35), 0.10 * u, Dab::Trim, on); }
        }
    });
    // ---- before it, on two arms, a shaft with chains on, that goes round and says so
    let (shaft, spin) = (v(0.0, 5.7, -8.0), W::one(B::ToeR));
    for side in [-1.0f32, 1.0] {
        k.cone(shaft + v(side * 3.9, 0.0, 0.0), v(side * 3.1, 7.4, -2.6), 0.46 * u, 0.6 * u, 6, Dab::Second, Dab::Second, on);
        k.hub(shaft + v(side * 3.9, 0.0, 0.0), Vec3::X, 0.95 * u, 1.0 * u, 10, Dab::JointDark, Dab::Joint, on);
    }
    k.hub(shaft, Vec3::X, 0.72 * u, 7.2 * u, 8, Dab::Joint, Dab::Joint, spin);
    for i in 0..9 {
        if !there(k, 20 + i as i64, 0.6) { continue }
        let (x, g) = (-3.0 + 0.75 * i as f32, i as f32 * 2.39996);
        let at = |t: f32| { let a = g - t * 0.85; shaft + v(x + 0.12 * t * (g * 3.0).sin(), a.cos() * (0.7 + 3.1 * t), a.sin() * (0.7 + 3.1 * t)) };
        links(k, &[at(0.0), at(0.27), at(0.54), at(0.80)], 0.72 * u, if i % 3 == 0 { Dab::Rust } else { Dab::Joint }, spin);
        k.block(at(0.93), v(0.66, 0.66, 0.66), Quat::from_rotation_x(-g), 0.14 * u, Dab::JointDark, spin);
    }
    // ---- and what it has been in, that has not all dripped off yet
    dipped(k, Seat::LegL, |k| for i in 0..11 {
        let j = |m: i64| hash01(k.l.seed as u64 ^ 0x5117E, &[i, m]);
        let (x, z) = ((j(1) - 0.5) * 6.0, -1.8 + 19.0 * j(2));
        let y = 7.6 - (15.2 - x * x).max(0.5).sqrt();
        let long = 0.6 + 1.7 * j(3);
        k.cone(v(x, y + 0.3, z), v(x, y - long, z), 0.30 * u, 0.12 * u, 5, Dab::Own, Dab::Own, on);
        k.ball(v(x, y - long, z), Vec3::new(0.2, 0.3, 0.2) * u, Dab::Own, on);
    });
    // ---- a short crook of a neck
    let (a, b) = (Vec3::new(0.0, k.s.chin, 0.4 * u), v(0.0, 11.0, 1.4));
    let w = nape(B::Pelvis, b.y, a.y);
    k.lathe(v(0.0, 11.0, 1.4), no, &r(&[(0.6, 1.6), (0.3, 2.0), (-0.4, 2.2)]), 12, Dab::Second, on);
    k.bellows(a, b, 1.42 * u, 0.24 * u, 5, &|t| w(a.y + (b.y - a.y) * t));
    scruff(k, 1.2 * u);
}

/// A drum with one eye in the end of it, twelve lamps round that, and a bar to hold it by.
fn drain_head(k: &mut Kit) {
    let u = unit(k, 9.8);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 1.45 * u, 0.8 * u, Dab::Joint);
    k.block(v(0.0, 0.55, 0.3), d(5.0, 0.8, 3.0), no, 0.24 * u, Dab::Second, h);
    if shell::open(&k.l) {
        k.hub(v(0.0, 5.1, 0.6), Vec3::Z, 2.6 * u, 3.6 * u, 10, Dab::Black, Dab::JointDark, h);
        for (i, g) in [0.4f32, 2.3, 4.1].into_iter().enumerate() { k.cable(&[v(g.sin() * 2.4, 5.1 + g.cos() * 2.4, -1.6), v(g.sin() * 3.0, 5.1 + g.cos() * 3.0, 0.4), v((g + 0.8).sin() * 2.7, 5.1 + (g + 0.8).cos() * 2.7, 2.2), v(0.0, 5.1, 3.0)], 0.2 * u, i, &|_| h); }
    }
    set(k, v(0.0, 5.1, 0.0), rx(90.0), |k| {
        spun(k, Vec3::ZERO, no, DRUM, &r(&[(3.8, 1.4), (3.4, 2.9), (2.4, 3.9), (1.9, 4.1), (-2.2, 4.1)]), 14, h);
        if shell::age(&k.l) < 3.3 { k.hub(d(0.0, 3.8, 0.0), Vec3::Y, 1.42 * u, 0.1 * u, 10, Dab::Second, Dab::Black, h); }
        // a tyre round the front of it, for when it meets a wall
        k.lathe(d(0.0, -2.4, 0.0), no, &r(&[(0.6, 4.2), (0.3, 4.66), (-0.55, 4.66), (-0.95, 4.35), (-0.95, 3.95)]), 16, Dab::Black, h);
        k.hub(d(0.0, 1.2, 0.0), Vec3::Y, 4.28 * u, 0.5 * u, 14, Dab::Second, Dab::Second, h);
    });
    porthole(k, v(0.0, 5.1, -3.28), Vec2::splat(3.98 * u), 0.42 * u, 16);
    // three fingers of steel stand out before it
    for g in [0.0f32, 120.0, 240.0] {
        let q = rz(g);
        if g == 0.0 || there(k, 30 + g as i64, 0.7) { k.hose(&[v(0.0, 5.1, 0.0) + q * d(0.0, 4.55, -2.4), v(0.0, 5.1, 0.0) + q * d(0.0, 4.75, -4.0), v(0.0, 5.1, 0.0) + q * d(0.0, 4.0, -4.7)], 0.24 * u, Dab::Joint, &|_| h); }
    }
    k.hose(&[v(0.0, 9.3, -1.4), v(0.0, 10.4, -0.9), v(0.0, 10.5, 1.0), v(0.0, 9.2, 1.8)], 0.32 * u, Dab::Trim, &|_| h);
    for side in [-1.0f32, 1.0] {
        k.block(v(side * 2.3, 1.2, 0.3), d(0.6, 1.9, 1.8), rz(side * -18.0), 0.14 * u, Dab::Second, h);
        k.hub(v(side * 4.3, 5.1, 0.6), Vec3::X, 0.95 * u, 0.6 * u, 8, Dab::JointDark, Dab::Joint, h);
    }
}

pub fn drain_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let orange = Ink::new(t.shell, Stuff::Enamel);
    // (how high a point of something lying on its side is, 1 the top .. -1 the bottom; the first column is at the top)
    let slimed = |gx: i32, wide: i32, y: i32, line: f32, i: Ink| {
        let up = (gx as f32 / wide as f32 * TAU).cos();
        let n = crate::noise::tile_value(q.seed ^ 0x5117, gx as f32 / 4.0, y as f32 / 5.0, 64) - 0.5;
        let k = line - up + n * 0.42;
        if k > 0.34 { Ink { c: Rgb::hex(SLIME).mix(Rgb::hex(0x2E3818), (0.25 + 0.5 * hash01(q.seed, &[gx as i64 / 2, y as i64 / 2])).min(0.8)), s: Stuff::Plastic, up: 0.0, ..i } } else if k > 0.0 { Ink { c: i.c.mix(Rgb::hex(SLIME), 0.62), ..i } } else { i }
    };
    match seat {
        Seat::Head => {
            plot(c, q, DRUM, 0.4, &|o| Some(slimed(o.gx, 104, o.py, -0.72, if (o.y - 3.4).abs() < 0.5 { orange } else { orange.lit(0.2).seam((o.y - 2.2).abs() + 0.4) })));
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        Seat::Torso => {
            // (which round of the town it was given; it has that on either side of it)
            let round = format!("{}{}", ["B", "C", "E", "F", "H", "L"][(q.l.seed % 6) as usize], number(q.l.seed, 2));
            plot(c, q, PIPE, 0.5, &|o| {
                let mut i = patched(q, o, PIPE.rows, orange.seam((o.y - 9.9).abs() + 0.3));
                let (l, r) = ((27 - o.py, o.gx - 13), (o.py - 16, 75 - o.gx));
                if shell::written(&round, l.0, l.1) || shell::written(&round, r.0, r.1) { i = Ink::new(Rgb::hex(0xE8E2D0), Stuff::Enamel) }
                // two white bands, so that it may be seen by whoever is still looking
                if (3.4..4.6).contains(&o.y) || (15.6..16.8).contains(&o.y) { i = Ink::new(Rgb::hex(0xD8D6CC), Stuff::Enamel) }
                Some(slimed(o.gx, 88, o.py, -0.02, i))
            });
            q.dabs(c, seat, Stuff::Metal, t.trim);
            // (up to the line everything is the one colour)
            let (x, y) = bank(Seat::Torso);
            swatch(c, q, (x + 24, y), Ink::new(t.second.mix(Rgb::hex(SLIME), 0.35), Stuff::Metal));
            paints(c, q, Seat::LegL, Stuff::Rubber, Paint { shell: 0xD0A02C, second: 0x3A3836, trim: 0xB87040, ..q.l.model().paint }, SLIME);
            q.own(c, Seat::LegL, Rgb::hex(0x7A9A34), Stuff::Plastic);
        }
        _ => stock_paint(c, q, seat),
    }
}

/// One eye, and twelve lamps in a ring. It has worked out for itself which of them to put on: the lower ones when it is
/// glad, the upper ones when it is not, and all of them when it has heard something.
pub fn drain_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let glow = m.tints().glow;
    let lid = (d.lid[0] + d.lid[1]) * 0.5;
    let rage = d.slant.max(0.0);
    let fear = (lid - 1.05).max(0.0) * 5.0;
    all(|x, y, fx, fy| {
        let r = (fx - 26.0).hypot(fy - 26.0);
        let g = if r > 24.6 { 0.55 } else if r > 23.8 { 1.5 } else if r > 15.4 && r < 16.4 { 1.7 } else { 1.0 };
        c.set(x, y, Rgb::hex(0x1C211E).scale(g));
    });
    // ---- the lamps
    for i in 0..12 {
        let a = i as f32 / 12.0; // 0 at the top, and round by the right of whoever looks
        let down = 1.0 - ((a - 0.5).abs() * 2.0); // 1 at the foot of the ring .. 0 at the head of it
        let up = 1.0 - down;
        let brow = ((a - 0.12).abs() < 0.07 || (a - 0.88).abs() < 0.07) as u8 as f32;
        let mut b: f32 = 0.20;
        if d.smile > 0.05 { b = b.max((down - (0.80 - 0.62 * d.smile)).clamp(0.0, 0.16) / 0.16) }
        if d.smile < -0.05 { b = b.max((up - (0.86 + 0.46 * d.smile)).clamp(0.0, 0.16) / 0.16) * if down > 0.7 { 0.3 } else { 1.0 } }
        if d.open > 0.06 { b = if down > 1.0 - d.open * 1.05 { 1.0 } else { 0.16 } }
        if rage > 0.3 { b = brow.max(if down > 0.8 { 0.0 } else { 0.18 }) }
        if fear > 0.1 { b = 1.0 }
        if d.teeth { b = (i % 2) as f32 }
        let hue = if rage > 0.3 || d.teeth { Rgb::hex(0xFF3A22) } else if d.blush > 0.4 { Rgb::hex(0xFFD8A0) } else { glow };
        let (lx, ly) = (26.0 + (a * TAU).sin() * 20.0, 26.0 - (a * TAU).cos() * 20.0);
        // (nearly run down it keeps one, a red one, to be found by)
        let (hue, b) = if m.on && m.charge < 0.10 { (Rgb::hex(0xE03A24), if i == 6 { 0.9 } else { 0.0 }) } else { (hue, b * d.power) };
        let out = m.age() > 2.4 && m.h(i, 840) < 0.17 * (m.age() - 1.6);
        for y in (ly - 5.0) as i32..=(ly + 5.0) as i32 {
            for x in (lx - 5.0) as i32..=(lx + 5.0) as i32 {
                let e = (x as f32 + 0.5 - lx).hypot(y as f32 + 0.5 - ly);
                if e < 2.6 && b > 0.05 && !out { lit(&mut c, x, y, if e < 1.5 && b > 0.6 { Rgb::WHITE.mix(hue, if rage > 0.3 || d.teeth { 0.45 } else { 0.12 }) } else { hue.scale(0.30 + 0.70 * b) }) }
                else if e < 2.6 { c.set(x, y, if e < 1.2 { Rgb::hex(0x4A5450) } else { Rgb::hex(0x343B38) }) }
                else if e < 3.5 { c.set(x, y, Rgb::hex(0x6E7874).scale(if (y as f32) < ly { 1.0 } else { 0.6 })) }
                else if b > 0.6 && e < 5.0 && !out && c.inside(x, y) { c.over(x, y, hue, 0.26) }
            }
        }
    }
    // ---- the eye
    let (cx, cy) = (26.0 + d.gaze[0] * 4.4, 26.0 - d.gaze[1] * 4.4);
    all(|x, y, fx, fy| {
        let r = (fx - 26.0).hypot(fy - 26.0);
        if r > 14.6 { return }
        let v = (fx - 26.0) / 14.6;
        let top = 11.4 + 29.0 * (1.0 - lid.min(1.0)) + rage * (1.0 - v.abs()) * 9.0 - d.slant.min(0.0) * v * v * 11.0;
        let low = 40.6 - d.squint * 9.0 - if d.merry { 15.0 - 17.0 * v * v } else { d.smile.max(0.0) * 4.0 * (1.0 - v * v) };
        let top = if d.merry { 12.0 } else { top };
        if m.on && (fy < top || fy > low) || !m.on {
            let e = if !m.on { 9.0 } else if fy < top { top - fy } else { fy - low };
            // rubber, that wipes as it shuts
            let leaf = if m.on { if e < 1.2 { Rgb::hex(0x6A7470) } else if (e as i32) % 4 == 3 { Rgb::hex(0x2A302E) } else { Rgb::hex(0x3A4340) } } else { let s = ((fy - 26.0).atan2(fx - 26.0) * 6.0 / TAU + r * 0.03).rem_euclid(1.0); if s < 0.10 { Rgb::hex(0x141816) } else { Rgb::hex(0x2C3331) } };
            c.set(x, y, if r > 13.6 { leaf.scale(0.7) } else { leaf });
            return;
        }
        let e = (fx - cx).hypot(fy - cy);
        let hole = 2.2 + 4.2 * d.pupil - fear.min(1.0) * 0.9;
        let col = if e < hole { Rgb::hex(0x040605) } else if e < hole + 1.3 { Rgb::WHITE.mix(glow, 0.35) } else if e < 9.6 {
            let k = ((fy - cy).atan2(fx - cx) * 11.0 / TAU).rem_euclid(1.0);
            glow.mix(Rgb::hex(0x2E6A3A), 0.50).scale(if k < 0.22 { 0.66 } else { 0.94 })
        } else if e < 10.8 { Rgb::hex(0x16301C) } else { Rgb::hex(0x0E1512) };
        let col = col.scale(0.30 + 0.70 * d.power);
        if (hole..9.6).contains(&e) { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
        if (fx - 21.0).hypot(fy - 20.0) < 1.9 || (fx - 31.0).hypot(fy - 31.5) < 1.0 { c.over(x, y, Rgb::hex(0xF4FFF8), 0.9) }
    });
    // what runs off it
    if d.tears > 0.05 {
        for (i, x) in [18, 33].into_iter().enumerate() {
            for y in 35..(36.0 + 13.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0x9AC83E), 0.85); c.over(x + 1, y, Rgb::hex(0xC8EC78), 0.60) }
            let q = 35 + ((st.clock * 0.45 + i as f32 * 0.4).fract() * 12.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, q + dy, Rgb::hex(0xD4F48A)) }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.2 {
        visage::within(&mut c, m, &|x, y| 6.0 + 6.0 * (m.age() - 3.2) - (x - if m.seed % 2 == 0 { 40.0 } else { 12.0 }).hypot(y - 41.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5);
    }
    c
}

// ---------------------------------------------------------------- 10 Pathlight, whom everybody calls Lantern
// Cast iron, from the time when the bar under a street lamp was for the lamplighter's ladder. There is a ring on the post
// at the height of a hand. What burns in it is who it is.
pub const PATHL: f32 = 51.0;
pub static PATHL_CAST: Mould = { const G: f32 = 53.0 / PATHL; Mould {
    torso: &[[0.0, 1.2 * G, 1.2 * G, 1.2 * G], [16.0, 1.4 * G, 1.4 * G, 1.4 * G], [18.0, 3.6 * G, 3.6 * G, 3.6 * G], [20.0, 4.4 * G, 4.4 * G, 4.4 * G]], arm: &[[0.0, 1.0 * G, 1.0 * G], [20.0, 0.8 * G, 0.8 * G]],
    leg: &[[0.0, 0.7 * G, 2.9 * G, 2.9 * G, 5.1 * G], [24.0, 0.7 * G, 2.9 * G, 2.9 * G, 5.1 * G], [26.0, 0.5 * G, 1.4 * G, 1.4 * G, 0.4 * G]],
    head: [10.6 * G, 14.0 * G, 10.6 * G], shoulder: 35.4 * G, hip: 4.0 * G, crotch: 2.0 * G, knee: 2.9 * G, ankle: 4.667 * G, joint: 1.7 * G, elbow: 9.6 * G, wrist: 16.0 * G, hand: 3.6 * G, reach: 5.6 * G, foot: [11.9 * G, 1.0 * G], neck: 0.9 * G,
} };
const PLINTH: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 8 };
const SHAFT: Skin = Skin { x: 0, y: 8, front: 4, side: 4, rows: 12 };
const ENAMEL: (i32, i32, i32, i32) = (68, 25, 10, 7);
const PANES: Skin = Skin { x: 0, y: 46, front: 12, side: 12, rows: 8 };
const ROOF: Skin = Skin { x: 0, y: 54, front: 12, side: 12, rows: 5 };

pub fn light(k: &mut Kit) {
    match k.seat { Seat::Head => light_head(k), Seat::Torso => light_body(k), _ => stock(k) }
}
/// A moth, at `c`, its head toward `up` and its back to `out`, with its wings so far open: it has come for the light, and
/// has no other business here.
fn moth(k: &mut Kit, c: Vec3, up: Vec3, out: Vec3, long: f32, open: f32, w: W) {
    let q = facing(up, out);
    let p = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, z) * long;
    let (a, b) = (k.dab(Dab::Second), k.dab(Dab::SecondDark));
    for s in [-1.0f32, 1.0] {
        let (sn, cs) = (open.sin(), open.cos());
        let at = |x: f32, y: f32| p(s * x * cs, y, -x * sn - 0.04);
        k.flat([at(0.04, 0.30), at(0.04, -0.12), at(0.62, -0.06), at(0.74, 0.40)], [a + Vec2::new(0.5, 0.5), a + Vec2::new(0.5, 4.0), a + Vec2::new(5.0, 4.0), a + Vec2::new(6.0, 0.5)], q * Vec3::NEG_Z, w, WHITE);
        k.flat([at(0.04, -0.10), at(0.04, -0.44), at(0.34, -0.58), at(0.52, -0.08)], [b + Vec2::new(0.5, 0.5), b + Vec2::new(0.5, 4.0), b + Vec2::new(3.0, 5.0), b + Vec2::new(5.0, 0.5)], q * Vec3::NEG_Z, w, WHITE);
        k.plate(p(s * 0.42 * cs, 0.17, -0.42 * sn - 0.07), Vec3::new(0.13, 0.13, 0.03) * long, q, Dab::Black, w);
        wire(k, &[p(s * 0.03, 0.40, -0.06), p(s * 0.20, 0.66, -0.14)], 0.022 * long, false, Dab::Black, &|_| w);
    }
    k.block(p(0.0, 0.02, -0.07), Vec3::new(0.13, 0.80, 0.14) * long, q, 0.05 * long, Dab::Bone, w);
}
fn light_body(k: &mut Kit) {
    let u = unit(k, PATHL);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    // ---- two wheels off a perambulator's grandmother, a castor before and a castor behind
    for side in [-1.0f32, 1.0] {
        spoked(k, v(side * 5.1, 2.9, 0.0), side, 2.9 * u, 0.62 * u, 8, 0.10, [Dab::Shell, Dab::Shell, Dab::Trim], W::one(B::leg(side)[1]));
    }
    let level = W::one(B::ThighR);
    k.rod(v(-5.1, 2.9, 0.0), v(5.1, 2.9, 0.0), 0.42 * u, Dab::JointDark, level);
    for (z, w) in [(-5.0f32, W::one(B::ToeR)), (5.0, level)] {
        k.hub(v(0.0, 1.4, z), Vec3::X, 1.38 * u, 0.8 * u, 12, Dab::Rubber, Dab::ShellDark, w);
        k.hub(v(0.0, 1.4, z), Vec3::X, 0.62 * u, 0.98 * u, 8, Dab::Trim, Dab::Trim, w);
        for s in [-1.0f32, 1.0] { k.plate(v(s * 0.62, 2.2, z * 0.98), v(0.22, 2.2, 0.9), no, Dab::Shell, level); }
        k.hub(v(0.0, 3.4, z * 0.96), Vec3::Y, 0.9 * u, 0.5 * u, 8, Dab::Shell, Dab::ShellDark, level);
    }
    // ---- the foot of it: eight-sided, in three steps, with a little door that nobody has the key to
    if shell::open(&k.l) {
        guts(k, v(0.0, 6.4, 0.0), v(4.6, 3.6, 4.6), on);
        k.rod(v(0.0, 8.0, 0.0), v(0.0, 34.0, 0.0), 0.5 * u, Dab::Rust, on);
        for i in 0..2 { let s = if i == 0 { 0.5 } else { -0.5 }; k.cable(&[v(s, 8.0, 0.3), v(-s, 16.0, 0.4), v(s, 25.0, -0.3), v(-s, 33.0, 0.2)], 0.18 * u, i, &|_| on); }
    }
    let turn = ry(22.5);
    spun(k, Vec3::ZERO, turn, PLINTH, &r(&[(10.6, 1.9), (10.2, 2.3), (8.9, 2.6), (8.5, 3.7), (5.2, 4.1), (4.7, 5.0), (3.4, 5.2), (3.0, 4.6)]), 8, on);
    k.lathe(v(0.0, 3.05, 0.0), turn, &r(&[(0.0, 4.5), (-0.3, 3.8)]), 8, Dab::ShellDark, on);
    k.block(v(0.0, 6.8, -3.62), v(1.9, 2.5, 0.3), rx(7.0), 0.1 * u, Dab::ShellDark, on);
    k.hub(v(0.55, 6.8, -3.82), Vec3::NEG_Z, 0.26 * u, 0.2 * u, 6, Dab::Trim, Dab::Black, on);
    // ---- the post, fluted, with rings on it, and leaves where it comes out of its foot
    let (ch, sp) = (W::one(B::Chest), W::one(B::Spine));
    spun(k, Vec3::ZERO, turn, SHAFT, &r(&[(34.6, 0.86), (22.0, 1.06), (10.5, 1.34)]), 8, sp);
    k.lathe(v(0.0, 10.9, 0.0), turn, &r(&[(0.9, 1.35), (0.5, 1.9), (0.0, 2.0), (-0.5, 1.7)]), 8, Dab::Shell, on);
    for i in 0..8 { let g = i as f32 / 8.0 * TAU; let o = Vec3::new(g.sin(), 0.0, g.cos()); leaf(k, v(0.0, 11.5, 0.0) + o * 1.30 * u, Vec3::Y + o * 0.16, o, 3.0 * u, Dab::ShellLight, on); }
    for (y, r0) in [(22.0f32, 1.45f32), (31.6, 1.25)] { k.lathe(v(0.0, y, 0.0), turn, &r(&[(0.55, r0 * 0.8), (0.25, r0), (-0.25, r0), (-0.55, r0 * 0.8)]), 8, Dab::Shell, sp); }
    k.lathe(v(0.0, 34.6, 0.0), turn, &r(&[(1.0, 0.9), (0.7, 1.4), (0.2, 1.7), (-0.4, 1.0)]), 8, Dab::Shell, ch);
    // ---- its number, in blue enamel, as they all had
    board(k, v(0.0, 25.2, -1.24), Vec3::NEG_X, Vec3::Y, Vec2::new(3.8, 2.7) * u, 0.24 * u, ENAMEL, Dab::Joint, sp);
    // ---- the ring to hold on to, on a bracket at the side of the post that is toward the wall
    if there(k, 7, 0.4) {
        k.block(v(1.55, 20.6, 0.0), v(1.5, 0.7, 0.8), no, 0.14 * u, Dab::Trim, sp);
        k.hub(v(2.3, 20.6, 0.0), Vec3::X, 0.5 * u, 0.5 * u, 8, Dab::Trim, Dab::Trim, sp);
        // (worn thin on one side, and that is not a thing a works does)
        let n = 14;
        for i in 0..n {
            let g = |i: usize| i as f32 / n as f32 * TAU;
            let at = |g: f32| v(2.35, 19.2, 0.0) + v(0.0, g.cos() * 1.5, g.sin() * 1.5);
            let thin = 0.34 - 0.17 * (g(i) + 0.22 - TAU * 0.5).cos().max(0.0);
            k.rod(at(g(i)), at(g(i + 1)), thin * u, Dab::Trim, sp);
        }
    }
    // ---- the bar for the ladder. It is as good as a pair of shoulders
    k.cone(v(4.9, 33.7, 0.0), v(-4.9, 33.7, 0.0), 0.46 * u, 0.46 * u, 8, Dab::Shell, Dab::Shell, ch);
    k.lathe(v(0.0, 33.7, 0.0), rz(90.0), &r(&[(1.3, 0.5), (0.9, 0.85), (-0.9, 0.85), (-1.3, 0.5)]), 8, Dab::Shell, ch);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let a = k.s.arm_at(side);
        let c = Vec3::new(side * (a.x - 0.5 * u), a.joint, 0.0);
        if k.bare[1 + i] { k.ball(c, Vec3::new(0.80, 0.98, 0.98) * u, Dab::Trim, ch); k.hub(c - Vec3::X * side * 0.7 * u, Vec3::X, 0.72 * u, 0.34 * u, 8, Dab::Shell, Dab::Shell, ch); }
        let p: Vec<Vec3> = (0..=9).map(|i| { let t = i as f32 / 9.0; let a = t * 1.15 * TAU; let q = 0.35 + 1.15 * (1.0 - t); v(side * (2.3 + a.sin() * q), 32.0 - 0.15 * t + a.cos() * q, 0.0) }).collect();
        wire(k, &p, 0.22 * u, false, Dab::Shell, &|_| ch);
    }
    // ---- an umbrella that somebody left. It is offered to everybody it walks with
    if there(k, 8, 0.8) {
        let (a, b) = (v(-3.6, 33.0, -0.7), v(-3.0, 17.4, -1.2));
        let up = (a - b).normalize();
        k.rod(b - up * 1.4 * u, a - up * 0.6 * u, 0.13 * u, Dab::Joint, ch);
        k.lathe(b, along(up), &r(&[(11.4, 0.34), (10.6, 0.86), (5.0, 1.02), (0.4, 0.40), (0.0, 0.20)]), 8, Dab::Black, ch);
        k.collar(b + up * 6.6 * u, up, 1.06 * u, 0.5 * u, Dab::Rubber, ch);
        k.hose(&[a - up * 2.0 * u, a, a + v(0.1, 1.15, 0.2), a + v(0.1, 1.3, 1.5), a + v(0.0, 0.3, 1.8)], 0.30 * u, Dab::Own, &|_| ch);
    }
    moth(k, v(0.75, 28.6, -0.95), Vec3::new(0.25, 1.0, 0.0), Vec3::new(0.55, 0.0, -0.85), 2.0 * u, 0.12, sp);
    moth(k, v(3.4, 34.25, 0.0), Vec3::new(1.0, 0.0, -0.5), Vec3::Y, 1.7 * u, 0.9, ch);
    // ---- the socket the lantern turns in
    let w = nape(B::Chest, 34.8 * u, k.s.chin);
    let top = Vec3::new(0.0, k.s.chin - 0.1 * u, 0.4 * u);
    k.cone2(top, v(0.0, 35.0, 0.1), 0.78 * u, 0.90 * u, 8, Dab::Trim, Dab::Trim, w(top.y), w(35.0 * u));
    k.collar(top - v(0.0, 0.7, 0.0), Vec3::Y, 1.0 * u, 0.4 * u, Dab::JointDark, W::one(B::Neck));
    scruff(k, 0.9 * u);
}

/// Six panes and a copper roof, and in the middle of them a flame.
fn light_head(k: &mut Kit) {
    let u = unit(k, 14.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 1.05 * u, 0.7 * u, Dab::Trim);
    let hex = ry(30.0);
    let six = |i: usize, r: f32, y: f32| { let g = (i as f32 + 0.5) / 6.0 * TAU; v(g.sin() * r, y, -g.cos() * r) };
    // four crooked fingers hold it up
    for i in 0..4 { let g = (i as f32 + 0.5) / 4.0 * TAU; let d = |q: f32, y: f32| v(g.sin() * q, y, -g.cos() * q); k.hose(&[d(0.7, 0.2), d(1.9, 0.35), d(2.75, 1.0), d(2.7, 1.9)], 0.24 * u, Dab::Shell, &|_| h); }
    k.lathe(v(0.0, 1.9, 0.0), hex, &r(&[(0.5, 3.0), (0.3, 3.4), (-0.2, 3.4), (-0.5, 2.6)]), 6, Dab::Shell, h);
    // the glass, wider above than below, and a bar down every corner
    let (low, high) = ((2.4f32, 3.0f32), (9.4f32, 4.75f32));
    k.turned(o, hex, &r(&[(high.0, high.1), (low.0, low.1)]), 6, (PANES.x as f32, PANES.y as f32), 48.0, PANES.rows as f32, 1.0, h);
    for i in 0..6 {
        k.cone(six(i, high.1 + 0.05, high.0), six(i, low.1 + 0.05, low.0), 0.26 * u, 0.26 * u, 4, Dab::Shell, Dab::Shell, h);
        let (p, q) = (six(i, high.1, high.0 - 0.1), six(i + 1, high.1, high.0 - 0.1));
        strap(k, p.lerp(q, 0.03), p.lerp(q, 0.97), ((p + q) * 0.5 - o) * Vec3::new(1.0, 0.0, 1.0), 0.55 * u, 0.3 * u, Dab::Shell, h);
        // a crown of little iron flames along the eaves
        let (a, b) = (six(i, 5.45, 9.95), six(i + 1, 5.45, 9.95));
        for t in [0.0f32, 0.5] { let c = a.lerp(b, t); let n = ((c - o) * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::X); if there(k, 20 + i as i64 * 2 + (t > 0.0) as i64, 0.8) { k.wedge(c + Vec3::Y * 0.62 * u, Vec3::new(if t > 0.0 { 0.8 } else { 0.6 }, if t > 0.0 { 1.2 } else { 1.7 }, 0.22) * u, facing(Vec3::Y, n) * rz(180.0), Vec2::new(0.15, 1.0), Dab::Shell, h); } }
    }
    // the roof: copper, that has gone the colour copper goes; a chimney; a ball on the top
    if shell::open(&k.l) { k.cone(v(0.0, 11.6, 0.0), v(0.0, 9.6, 0.0), 1.2 * u, 3.6 * u, 6, Dab::Black, Dab::Black, h); }
    spun(k, o, hex, ROOF, &r(&[(12.2, 1.3), (11.4, 2.4), (10.3, 5.0), (9.9, 5.55), (9.4, 5.45), (9.35, 4.7)]), 6, h);
    k.lathe(v(0.0, 12.1, 0.0), no, &r(&[(2.2, 0.12), (1.75, 0.46), (1.3, 0.46), (1.05, 0.24), (0.95, 0.9), (0.62, 1.45), (0.5, 1.2), (0.1, 1.05), (-0.2, 1.15)]), 8, Dab::Trim, h);
    // the burner
    k.lathe(v(0.0, 2.3, 0.0), no, &r(&[(1.25, 0.42), (1.0, 0.95), (0.5, 0.75), (0.3, 1.3), (0.0, 1.5)]), 8, Dab::Trim, h);
    k.cone(v(0.0, 4.55, 0.0), v(0.0, 3.4, 0.0), 0.15 * u, 0.24 * u, 5, Dab::Black, Dab::Black, h);
    // ---- and the flame. The face is on a sheet bent round the front of it, that draws in toward the tip and is lined, so that
    // nobody sees its eyes from behind; and in it stand two more, crossed, which are what there is of it from the side. On
    // these and on the lining is a flame with nobody in it
    let (tall, deep, px) = (6.9f32, 2.1f32, 2.95f32 / 26.0);
    let at = |y: f32| 2.95 + tall * y;
    let quad = |k: &mut Kit, p: [(Vec3, f32, f32); 4]| { let q = p.map(|(p, a, b)| V { p, uv: Vec2::new(a, b * (FACE as f32 - 0.02)), w: h, c: WHITE }); k.f.quad(q[0], q[1], q[2], q[3]) };
    const BELLY: [(f32, f32); 6] = [(0.0, 0.78), (0.2, 1.0), (0.4, 0.92), (0.6, 0.68), (0.8, 0.36), (1.0, 0.10)];
    for (r, i) in BELLY.windows(2).flat_map(|r| (0..16).map(move |i| (r, i))) {
        let (i, lining) = (i % 8, i > 7);
        let slim = if lining { 0.93 } else { 1.0 };
        // (so many columns of the picture from the middle of it, and so far round)
        let p = |j: usize, (y, swell): (f32, f32)| { let x = (j as f32 / 4.0 - 1.0) * 19.0; let c = (1.0 - (x / 26.0).powi(2)).sqrt(); (v(-x * px * slim, at(y), -deep * c * swell * slim), if lining { 47.0 + (x.abs() / 3.8).min(4.98) } else { 26.0 + x }, 1.0 - y) };
        quad(k, [p(i + 1, r[1]), p(i + 1, r[0]), p(i, r[0]), p(i, r[1])]);
    }
    for (side, z) in [(Vec3::Z * 0.86, 0.0f32), (Vec3::X * 0.90, 0.5)] {
        for s in [-1.0f32, 1.0] {
            let p = |out: f32, y: f32| (v(0.0, at(y), z) + side * (s * out * 18.6 * px * u), 46.02 + 5.96 * out, 1.0 - y);
            quad(k, [p(0.0, 1.0), p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)]);
        }
    }
    // ---- moths. One has settled on the glass, two go round, and one is where moths end up
    moth(k, six(1, 4.35, 7.0).lerp(six(2, 4.35, 7.0), 0.45), Vec3::new(0.1, 1.0, 0.0), Vec3::new(1.0, -0.2, 0.0), 2.0 * u, 0.10, h);
    if there(k, 40, 0.8) { moth(k, v(6.8, 8.2, -3.2), Vec3::new(-0.75, 0.62, 0.2), Vec3::new(0.30, 0.42, -0.85), 2.3 * u, 0.42, W::one(B::LockR1)); }
    if there(k, 41, 0.8) { moth(k, v(-6.2, 11.6, -3.2), Vec3::new(0.85, 0.35, 0.2), Vec3::new(-0.20, 0.55, -0.80), 1.9 * u, 0.30, W::one(B::Ahoge)); }
    moth(k, v(1.5, 2.65, -1.7), Vec3::new(1.0, 0.0, 0.4), Vec3::Y, 1.3 * u, 0.05, h);
}

pub fn light_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let old = shell::age(q.l);
    let iron = Ink::new(t.shell, Stuff::Enamel);
    let n = |x: i32, y: i32, k: i64| hash01(q.seed ^ 0x1A17, &[x as i64, y as i64, k]);
    match seat {
        Seat::Head => {
            // soot above, a tide of dust below, and the light on it
            plot(c, q, PANES, 0.4, &|o| {
                let (px, py) = (o.gx.rem_euclid(16), o.py);
                let front = !(16..80).contains(&o.gx);
                let g = |up: f32| Some(Ink::new(Rgb::hex(0xF0E8CC), Stuff::Glass).lit(up));
                if n(px + o.gx / 16 * 20, py, 1) < (1.6 - py as f32) * 0.30 + 0.04 * old || py > 13 && n(o.gx, py, 2) < 0.14 + 0.08 * old { return Some(Ink::new(Rgb::hex(0x2E2A24), Stuff::Cloth)) }
                if old >= 2.0 && (crate::noise::tile_value(q.seed ^ 0x5C, o.gx as f32 / 6.0, py as f32 / 5.0, 64) - 0.5).abs() < 0.018 { return g(2.0) }
                // (one long light down every pane, and a short one beside it; but none in front, where it is looked in the face)
                if !front && (px == 4 && (2..12).contains(&py) || px == 5 && (2..8).contains(&py)) { g(1.2) } else { None }
            });
            // (copper goes green where the rain stands, and stays brown where it runs)
            plot(c, q, ROOF, 0.4, &|o| {
                let v = crate::noise::tile_value(q.seed ^ 0xC0, o.gx as f32 / 5.0, o.py as f32 / 4.0, 64);
                Some(Ink::new(if v < 0.34 { Rgb::hex(0x7A5236) } else { t.second.mix(Rgb::hex(0x3E6A60), (v - 0.34) * 0.9) }, Stuff::Metal).seam(((o.gx.rem_euclid(16) as f32) * 0.5).min(8.0 - o.gx.rem_euclid(16) as f32 * 0.5) + 0.2))
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, PLINTH, 0.5, &|o| Some(patched(q, o, PLINTH.rows, iron.seam(((o.gx.rem_euclid(11) as f32) * 0.5).min(5.5 - o.gx.rem_euclid(11) as f32 * 0.5) + 0.3))));
            plot(c, q, SHAFT, 0.3, &|o| Some(iron.lit(if o.gx % 4 == 0 { -1.5 } else if o.gx % 4 == 2 { 0.7 } else { 0.0 })));
            let num = number(q.l.seed, 2);
            scene(c, q, ENAMEL, 0.3, &|x, y| {
                let edge = x.min(19 - x).min(y).min(13 - y);
                let big = shell::written(&num, (x - 3) / 2, (y - 2) / 2) && x >= 3 && y >= 2;
                Some(Ink::new(if big || edge == 0 { Rgb::hex(0xECEAE0) } else { Rgb::hex(0x24407A) }, Stuff::Enamel))
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x6E4A2C));
        }
        _ => stock_paint(c, q, seat),
    }
    if !seat.leg() && !seat.arm() {
        // (a moth is the colour of dust, and comes off on one's fingers)
        let (x, y) = bank(seat);
        for (i, h) in [(3, 0xCDBE9Cu32), (4, 0x9C8A6A)] { swatch(c, q, (x + 8 * i, y), Ink::new(Rgb::hex(h), Stuff::Cloth)); }
    }
}

/// A flame with two dark places in it and another under them. It is tall when it is glad and low and blue when it is not;
/// it has never learnt to hide anything, being lit from inside.
pub fn light_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let glow = m.tints().glow;
    let old = m.age();
    let rage = d.slant.max(0.0);
    let woe = (-d.smile).max(0.0) * (1.0 - rage);
    let fear = ((d.lid[0] + d.lid[1]) * 0.5 - 1.05).max(0.0) * 5.0;
    let sleep = 1.0 - ((d.lid[0] + d.lid[1]) * 0.5 / 0.25).clamp(0.0, 1.0);
    let sleep = if d.merry { 0.0 } else { sleep };
    // the last six columns are for what one sees of it from the side and from behind: half a flame, from its middle to its
    // edge, at a third of the width and with nobody in it
    const ASIDE: i32 = FACE - 6;
    all(|x, y, _, _| c.put(x, y, [40, 30, 18, 1]));
    if !m.on || d.power <= 0.0 {
        // out: the end of the wick, a little smoke, and where one had taken something for a face one sees through to the wall
        c.set(ASIDE, 40, Rgb::hex(0x9A3A18));
        for y in 8..37 { if y % 7 < if y < 22 { 2 } else { 3 } { c.set(ASIDE, y, Rgb::hex(if y < 22 { 0x7C7A74 } else { 0x9C9A92 })) } }
        return c;
    }
    // how high it stands
    let tall = (39.0 + 11.0 * d.smile.max(0.0) + 7.0 * rage - 13.0 * woe - 7.0 * fear.min(1.0) - 21.0 * sleep) * (0.42 + 0.58 * d.power);
    let tall = tall.clamp(12.0, 50.0);
    let base = 50.5f32;
    let lean = d.gaze[0] * 5.0;
    let body = 18.0 - 3.0 * fear.min(1.0) + 1.0 * woe - 6.0 * sleep;
    let half = |y: f32| {
        let t = ((base - y) / tall).clamp(0.0, 1.0); // 0 the foot .. 1 the tip
        let w = if t < 0.30 { 0.62 + 0.38 * (t / 0.30 * 1.5708).sin() } else { (1.0 - ((t - 0.30) / 0.70).powf(1.55)).max(0.0) };
        // tongues: long ones in a temper, quick small ones in a fright
        let lick = (y * 0.55 + 1.0).sin() * (0.7 + 3.4 * rage) + (y * 1.9).sin() * (0.5 + 2.4 * fear.min(1.0) + 1.0 * rage);
        (body * w + lick * (t * 1.4).min(1.0) * if w > 0.12 { 1.0 } else { 0.0 }).max(0.0)
    };
    let mid = |y: f32| { let t = ((base - y) / tall).clamp(0.0, 1.0); 26.0 + lean * t * t + (t * 5.0 + 0.6).sin() * 2.0 * t };
    // orange outside, yellow in that, and white where it is hottest; blue at the foot, and more of that the lower it burns
    // (half way from the one to the other is the colour of nothing that burns, and so it does not stay there)
    let cold = ((woe - 0.12) * 2.6).clamp(0.0, 1.0);
    let outer = glow.mix(Rgb::hex(0xE0401A), 0.32 + 0.45 * rage).mix(Rgb::hex(0x2E56D0), cold).mix(Rgb::hex(0x8A9AD0), fear.min(1.0) * 0.45);
    let inner = Rgb::hex(0xFFC858).mix(Rgb::hex(0xFF8A30), rage * 0.7).mix(Rgb::hex(0x6C9CFF), cold).mix(Rgb::hex(0xDCE4FF), fear.min(1.0) * 0.60);
    let white = Rgb::hex(0xFFF6D2).mix(Rgb::hex(0xC8DEFF), cold);
    let (ey, my) = (base - (tall * 0.50).clamp(9.0, 21.0) - 1.5, base - (tall * 0.20).clamp(4.5, 9.0));
    all(|x, y, fx, fy| {
        let w = half(fy);
        let e = if x < ASIDE { (fx - mid(fy)).abs() } else { (fx - ASIDE as f32) * 3.1 } / w.max(0.01);
        if w < 0.6 || e > 1.0 || fy < base - tall {
            // sparks
            if (rage > 0.3 || d.smile > 0.5) && m.h(x as i64 / 2, y as i64 / 2 + 900) < 0.012 && (fx - 26.0).abs() < 18.0 { lit(&mut c, x, y, Rgb::hex(0xFFB84A)) }
            return;
        }
        let t = (base - fy) / tall;
        let mut col = if e > 0.80 || t > 0.90 { outer } else if e > 0.56 || t > 0.74 { outer.mix(inner, 0.62) } else if e > 0.34 { inner } else { inner.mix(white, 0.62) };
        if t < 0.13 { col = col.mix(Rgb::hex(0x3E62E0), 0.72 * (1.0 - t / 0.13) + 0.20) }
        lit(&mut c, x, y, col.scale(0.62 + 0.38 * d.power));
    });
    // ---- the dark places
    let soot = Rgb::hex(0x34160A).mix(Rgb::hex(0x141C44), woe * 0.7);
    for i in 0..2 {
        if old > 3.2 && i == (m.seed % 2) as usize { continue }
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (cx, cy) = (mid(ey) + out * 7.2 + d.gaze[0] * 1.6, ey - d.gaze[1] * 2.0);
        let lid = d.lid[i];
        let up = 6.2 * lid.min(1.25) + 1.6 * (lid - 1.0).max(0.0) * 4.0;
        let low = 5.2 * lid.min(1.0) * (1.0 - 0.6 * d.squint);
        for y in (cy - 11.0) as i32..=(cy + 9.0) as i32 {
            for x in (cx - 6.0) as i32..=(cx + 6.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let v = px / 4.8;
                if v.abs() > 1.0 || c.get(x, y)[3] < 8 { continue }
                let inn = -v * out;
                let on = if d.merry { (py - (v * v * 4.0 - 2.4)).abs() < 1.5 } else if lid < 0.12 { (py - 1.0).abs() < 1.0 } else {
                    let r = (1.0 - v * v).sqrt();
                    let top = -up * r + d.slant * inn * 4.6 - d.brow;
                    py > top && py < low * r
                };
                if on { c.set(x, y, soot) }
            }
        }
        // a spark in each, where it is looking
        if lid > 0.3 && !d.merry {
            let (sx, sy) = ((cx + d.gaze[0] * 1.4 - 0.2) as i32, (cy - d.gaze[1] * 1.6 - 1.2) as i32);
            let wide = if d.pupil > 0.3 { 2 } else { 1 };
            for dy in 0..wide { for dx in 0..wide { lit(&mut c, sx + dx, sy + dy, white) } }
        }
    }
    let hw = 5.8 + 2.4 * d.wide + 1.4 * d.smile.abs();
    for x in (mid(my) - hw) as i32..=(mid(my) + hw) as i32 {
        let v = (x as f32 + 0.5 - mid(my)) / hw;
        if v.abs() > 1.0 { continue }
        let y = my + d.smile * 5.0 * (0.42 - v * v) + if d.teeth { if x % 3 == 0 { 1.4 } else { -0.8 } } else { 0.0 };
        let open = (1.0 - v * v).sqrt() * (0.7 + d.open * 3.8);
        for yy in (y - open).round() as i32..=(y + open * 0.8).round() as i32 { if c.get(x, yy)[3] > 8 { c.set(x, yy, soot) } }
    }
    // it cannot weep: it gutters, and wax runs down
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = (mid(ey) + if i == 0 { -8.0 } else { 7.0 }) as i32;
            for y in ey as i32 + 5..(ey + 6.0 + 9.0 * d.tears) as i32 { c.set(x, y, Rgb::hex(0xF4E8CC)); c.set(x + 1, y, Rgb::hex(0xD8C49A)) }
            let q = ey as i32 + 6 + ((st.clock * 0.4 + i as f32 * 0.4).fract() * 8.0) as i32;
            for (dx, dy) in [(-1, 0), (0, 0), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { c.set(x + dx, q + dy, Rgb::hex(0xFFF8E4)) }
        }
    }
    // (there is nothing about a flame that wears; what does is the glass in front of it. An old one smokes)
    if old > 1.4 {
        for y in 0..FACE { for x in 0..FACE { if c.get(x, y)[3] < 8 && m.h(x as i64 / 2, y as i64 / 3 + 60) < 0.010 * old && (x - 26).abs() < 12 && (y as f32) < base - tall + 8.0 { c.set(x, y, Rgb::hex(0x3A3630)) } } }
    }
    c
}
