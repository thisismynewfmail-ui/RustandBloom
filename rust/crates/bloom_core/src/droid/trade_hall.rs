//! Service machines that work under a roof: in a waiting room, a library and a ward (`droid/trade.rs` has the catalogue, and
//! what all of them are put together with).

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::trade::*;
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{Unwrap, W, WHITE};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------------------------------------ 1 samovar

/// A tea wagon as they were built for railway hotels: two high wheels, two low ones in front, and a stove in the middle of it.
pub(super) static TEA: Mould = Mould {
    torso: &[[0.0, 4.4, 4.4, 4.4], [4.0, 4.6, 4.6, 4.6], [4.6, 8.8, 13.4, 10.4], [9.4, 8.6, 13.0, 10.2], [10.0, 7.4, 11.0, 9.4], [20.0, 7.2, 10.8, 9.2]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 9.6], [12.5, 1.0, 1.0, 1.0, 9.6], [24.0, 1.0, 1.0, 1.0, 6.0], [26.0, 1.0, 1.0, 1.0, 5.6]],
    head: [15.5, 22.4, 15.0], shoulder: 30.0, hip: 11.4, crotch: 9.4, knee: 10.4, ankle: 8.0, joint: 0.4, reach: 12.6, foot: [22.6, 4.0], neck: 1.9, ..PLAIN
};
const APRON: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 14.0, side: 19.0 };
const TRAY: Cut = (68, 20, 14, 19);
const FIRE: Cut = (84, 20, 7, 4);

pub(super) fn samovar(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => urn(k), Seat::Torso => wagon(k), _ => {} }
    polished(k, from, 0);
    recut(k, from, Dab::JointDark, 2);
}

fn urn(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let up = |y: f32, r: f32| (y * g, r * g);
    let o = p(0.0, 0.0, 0.0);
    // the belly of it, in sixteen flutes, with its picture round it
    k.lathe(o, Quat::IDENTITY, &[up(1.0, 1.4), up(0.62, 2.0), up(0.42, 2.45), up(0.0, 2.55), up(-0.1, 2.3)], 12, Dab::Joint, HEAD);
    k.turned(o, Quat::IDENTITY, &[up(7.9, 2.7), up(7.5, 3.3), up(6.7, 3.68), up(5.2, 3.70), up(3.8, 3.42), up(2.6, 2.80), up(1.7, 1.86), up(0.95, 1.42)], 16, (0.0, 46.0), 52.0, 13.0, 1.0, HEAD);
    // its lid, the crown that a teapot goes on, and a chimney with a hat to it
    k.lathe(o, Quat::IDENTITY, &[up(9.3, 1.2), up(9.1, 1.7), up(8.6, 2.5), up(8.2, 2.95), up(7.9, 3.0), up(7.75, 2.8)], 12, Dab::Joint, HEAD);
    if shell::open(&k.l) {
        // the pipe that the fire goes up, and the water round it
        k.hub(p(0.0, 4.6, 0.0), Vec3::Y, 2.6 * g, 6.0 * g, 10, Dab::Black, Dab::Black, HEAD);
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU;
            k.plate(p(a.sin() * 2.5, 3.2 + (i % 2) as f32 * 1.7, a.cos() * 2.5), Vec3::new(0.5, 1.3, 0.3) * g, ry(a.to_degrees()), Dab::Glow, HEAD);
        }
        // two hoops and four ribs, that the brass was soldered to
        for y in [6.7f32, 4.7] {
            ring(k, p(0.0, y, 0.0), Vec3::Y, 3.34 * g, 0.18 * g, 0.36 * g, 12, Dab::JointDark, HEAD);
        }
        for i in 0..4 {
            let a = (i as f32 + 0.5) / 4.0 * TAU;
            let at = |(y, r): (f32, f32)| p(a.sin() * r, y, a.cos() * r);
            for v in [(7.9f32, 2.6f32), (6.7, 3.4), (4.6, 3.42), (2.6, 2.6), (1.2, 1.4)].windows(2) {
                strap(k, at(v[0]), at(v[1]), v3(a.sin(), 0.0, a.cos()), 0.46 * g, 0.16 * g, Dab::JointDark, HEAD);
            }
        }
    }
    let crown = !lost(k, 1, 2.2);
    if crown {
        ring(k, p(0.0, 9.95, 0.0), Vec3::Y, 1.95 * g, 0.22 * g, 0.24 * g, 12, Dab::Joint, HEAD);
    }
    for i in 0..if crown { 6 } else { 4 } {
        let a = (i as f32 + 0.5) / 6.0 * TAU;
        k.rod(p(a.sin() * 1.95, 9.95, a.cos() * 1.95), p(a.sin() * 1.75, 9.0, a.cos() * 1.75), 0.11 * g, Dab::Joint, HEAD);
    }
    let from = k.b.v.len();
    k.lathe(o, Quat::IDENTITY, &[up(12.0, 0.95), up(10.9, 1.0), up(10.8, 1.22), up(10.5, 1.22), up(10.4, 1.02), up(9.2, 1.06)], 10, Dab::Black, HEAD);
    if !lost(k, 2, 1.8) {
        for i in 0..3 {
            let a = i as f32 / 3.0 * TAU;
            k.rod(p(a.sin() * 0.8, 12.6, a.cos() * 0.8), p(a.sin() * 0.8, 11.7, a.cos() * 0.8), 0.10 * g, Dab::Joint, HEAD);
        }
        k.lathe(o, Quat::IDENTITY, &[up(13.2, 0.16), up(13.0, 0.3), up(12.5, 1.55), up(12.3, 1.62), up(12.25, 1.4)], 10, Dab::Joint, HEAD);
    }
    turn(k, from, p(0.0, 9.2, 0.0), rz(-4.5) * rx(2.0));
    for s in [1.0f32, -1.0] {
        // what the lid is lifted by, and what all of it is
        if !lost(k, 3 + s as i64, 1.6) {
            k.rod(p(s * 2.2, 8.4, 0.0), p(s * 2.35, 9.1, 0.0), 0.14 * g, Dab::Joint, HEAD);
            k.ball(p(s * 2.4, 9.3, 0.0), Vec3::splat(0.36 * g), Dab::Second, HEAD);
        }
        if lost(k, 6 + s as i64, 2.6) {
            // (where the ear was, two stumps)
            for y in [6.7f32, 4.7] {
                k.hub(p(s * 3.7, y, 0.2), Vec3::X, 0.3 * g, 0.7 * g, 6, Dab::JointDark, Dab::Black, HEAD);
            }
            continue;
        }
        cord(k, &[p(s * 3.4, 6.7, 0.2), p(s * 4.5, 7.2, 0.2), p(s * 5.3, 6.4, 0.2), p(s * 5.1, 5.1, 0.2), p(s * 4.2, 4.5, 0.2), p(s * 3.3, 4.7, 0.2)], 0.25 * g, 5, Dab::Joint, &|_| HEAD);
        k.block(p(s * 5.28, 5.9, 0.2), Vec3::new(0.86, 1.7, 0.86) * g, rz(s * 6.0), 0.20 * g, Dab::Second, HEAD);
    }
    // the gauge: a brass ring, six screws, and a white dial behind glass
    let c = p(0.0, 4.85, -4.0);
    k.hub(c + v3(0.0, 0.0, 0.75 * g), Vec3::Z, 3.0 * g, 1.3 * g, 16, Dab::Joint, Dab::JointDark, HEAD);
    hoop(k, c, Vec3::NEG_Z, &[(0.50 * g, 3.14 * g), (0.40 * g, 3.48 * g), (-0.10 * g, 3.56 * g), (-0.40 * g, 3.20 * g), (0.0, 3.02 * g)], 16, Dab::Joint, HEAD);
    dial(k, c - v3(0.0, 0.0, 0.12 * g), Vec2::splat(3.10 * g), 0.30 * g, 16);
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        k.bolt(c + v3(a.sin() * 3.33 * g, a.cos() * 3.33 * g, -0.42 * g), Vec3::NEG_Z, 0.15 * g, Dab::JointDark, HEAD);
    }
    // and the tap under it, that has dripped since it was new
    k.hub(p(0.0, 1.35, -3.3), Vec3::Z, 0.44 * g, 2.6 * g, 8, Dab::Joint, Dab::Joint, HEAD);
    k.cone(p(0.0, 1.95, -4.7), p(0.0, 0.70, -4.7), 0.52 * g, 0.62 * g, 8, Dab::Joint, Dab::JointDark, HEAD);
    cord(k, &[p(0.0, 1.3, -5.0), p(0.0, 1.25, -5.6), p(0.0, 0.7, -5.9), p(0.0, 0.1, -5.9)], 0.30 * g, 5, Dab::Joint, &|_| HEAD);
    k.rod(p(0.0, 2.0, -4.7), p(0.0, 1.8, -4.7), 0.18 * g, Dab::Joint, HEAD);
    k.block(p(0.40, 2.12, -4.7), Vec3::new(1.7, 0.34, 0.42) * g, Quat::IDENTITY, 0.12 * g, Dab::Own, HEAD);
}

/// Eight sides, a foot and an ear to it: what tea is given one in. `c` is the middle of its brim.
fn cup(k: &mut Kit, c: Vec3, r: f32, high: f32, ear: Vec3, full: bool, w: W) {
    let q = |y: f32, x: f32| (y * high, x * r);
    k.lathe(c, Quat::IDENTITY, &[q(-0.32, 0.98), q(-0.72, 0.74), q(-0.90, 0.50), q(-1.0, 0.56)], 8, Dab::Own, w);
    hoop(k, c, Vec3::Y, &[(0.0, r), (-0.34 * high, r * 0.98), (-0.34 * high, r * 0.80), (0.0, r * 0.84)], 8, Dab::Trim, w);
    if full {
        k.hub(c - Vec3::Y * high * 0.22, Vec3::Y, r * 0.86, 0.1 * high, 8, Dab::Rust, Dab::Rust, w);
    }
    let e = ear.normalize_or(Vec3::X);
    let a = [c + e * r * 0.9 - Vec3::Y * high * 0.22, c + e * r * 1.5 - Vec3::Y * high * 0.30, c + e * r * 1.4 - Vec3::Y * high * 0.62, c + e * r * 0.72 - Vec3::Y * high * 0.72];
    for v in a.windows(2) {
        strap(k, v[0], v[1], e, r * 0.24, r * 0.24, Dab::Own, w);
    }
}

fn wagon(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let old = shell::age(&k.l);
    // ---- what stays level: the axle, two springs, the forks in front and the feet it leans back on
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, SHIN);
        wheel(k, c, s, c.y, 0.95 * u, Hub::Spokes(10), (Dab::JointDark, Dab::Second, Dab::Joint), w);
        let (c, w) = axle(k, s, TOE);
        castor(k, c, 11.4 * u, c.y, 1.3 * u, Dab::JointDark, w);
        cord(k, &[p(s * 6.6, 10.4, 0.0), p(s * 6.6, 9.6, 3.4), p(s * 6.6, 10.6, 5.6), p(s * 6.6, 11.8, 4.6)], 0.34 * u, 5, Dab::JointDark, &|_| LEVEL);
        cord(k, &[p(s * 6.6, 10.4, 0.0), p(s * 6.6, 9.6, -3.4), p(s * 6.6, 10.6, -5.6), p(s * 6.6, 11.8, -4.6)], 0.34 * u, 5, Dab::JointDark, &|_| LEVEL);
        cord(k, &[p(s * 6.4, 11.4, 8.4), p(s * 6.6, 6.0, 9.4), p(s * 6.8, 1.0, 8.6)], 0.42 * u, 5, Dab::JointDark, &|_| LEVEL);
        k.hub(p(s * 6.8, 0.7, 8.6), Vec3::Y, 0.75 * u, 1.3 * u, 8, Dab::Rubber, Dab::Rubber, LEVEL);
    }
    k.rod(p(-9.2, 10.4, 0.0), p(9.2, 10.4, 0.0), 0.62 * u, Dab::JointDark, LEVEL);
    // ---- the shelf, with what keeps it going on it
    k.block(p(0.0, 12.2, -0.8), Vec3::new(14.8, 0.9, 20.4) * u, Quat::IDENTITY, 0.25 * u, Dab::Second, CHEST);
    for (z, x) in [(-9.6f32, 6.6f32), (8.0, 6.6)] {
        for s in [1.0f32, -1.0] {
            k.lathe(p(s * x, 0.0, z), Quat::IDENTITY, &[(21.4, 0.62), (19.4, 0.62), (18.6, 0.95), (17.8, 0.5), (15.0, 0.62), (14.0, 1.0), (13.2, 0.6), (11.8, 0.75)].map(|(y, r)| (y * u, r * u)), 6, Dab::Second, CHEST);
            k.ball(p(s * x, 18.6, z), Vec3::splat(0.98 * u), Dab::Joint, CHEST);
        }
    }
    scuttle(k, u);
    // ---- a black tray, painted by somebody who had time, and what hangs under the edge of it
    let q = |y: f32, d: f32| slice(y * u, (8.7 + d) * u, (13.3 + d) * u, (10.3 + d) * u, 1.6 * u);
    cased(k, APRON, &[(0.0, q(25.4, 0.35)), (0.6, q(24.8, 0.30)), (1.2, q(24.2, -0.1)), (4.6, q(20.9, -0.5)), (5.0, q(20.6, -0.8))], CHEST);
    lid(k, &q(24.75, 0.1), true, TRAY, CHEST);
    k.lid_of(&q(20.6, -0.8), 0.0, false, Dab::Black, CHEST);
    k.band(&q(25.3, 0.36), 0.05 * u, 0.42 * u, Dab::Joint, CHEST);
    if shell::open(&k.l) {
        // six irons that it was screwed to, and a pan for the ashes
        for s in [1.0f32, -1.0] {
            for z in [-12.2f32, -1.4, 9.2] {
                k.block(p(s * 7.7, 23.0, z), Vec3::new(0.8, 5.2, 0.8) * u, Quat::IDENTITY, 0.12 * u, Dab::JointDark, CHEST);
            }
        }
        k.wedge(p(0.0, 22.8, 0.0), Vec3::new(9.4, 4.6, 10.0) * u, Quat::IDENTITY, Vec2::new(0.8, 0.8), Dab::Black, CHEST);
        k.plate(p(0.0, 23.4, -4.72), Vec3::new(4.6, 0.5, 0.2) * u, Quat::IDENTITY, Dab::Glow, CHEST);
    }
    // the rail: brass, and one place in it where somebody has backed it into a door
    let r = |x: f32, z: f32, y: f32| p(x, y, z);
    let top = 27.9;
    let bent = if old > 1.2 { 0.8 } else { 0.0 };
    rail(k, &[r(-7.9, 9.4, 25.2), r(-7.9, 9.4, top), r(-7.9, 0.0, top), r(-7.9, -12.2, top), r(0.0, -12.2 + bent, top - 0.5 * bent), r(7.9, -12.2, top), r(7.9, 0.0, top), r(7.9, 9.4, top), r(7.9, 9.4, 25.2)], 0.26 * u, Dab::Joint, CHEST);
    for (x, z) in [(-7.9f32, -12.2f32), (7.9, -12.2), (-7.9, -6.0), (7.9, -6.0), (-7.9, 0.0), (7.9, 0.0), (-4.0, -12.2), (4.0, -12.2), (0.0, -12.2 + bent)] {
        k.rod(p(x, top, z), p(x, 25.0, z), 0.20 * u, Dab::Joint, CHEST);
    }
    // what she is pushed by, when she has to be, and a cloth over it
    rail(k, &[p(-7.2, 21.6, 9.6), p(-7.2, 26.4, 12.4), p(-7.2, 31.6, 13.6), p(7.2, 31.6, 13.6), p(7.2, 26.4, 12.4), p(7.2, 21.6, 9.6)], 0.42 * u, Dab::Joint, CHEST);
    k.hub(p(0.0, 31.6, 13.6), Vec3::X, 0.72 * u, 8.4 * u, 8, Dab::Second, Dab::Second, CHEST);
    // cups on hooks, as many as there are left
    for (i, (x, z, e)) in [(-5.4f32, -13.0f32, 0.0f32), (-1.8, -13.0, 0.0), (1.8, -13.0, 0.0), (5.4, -13.0, 0.0), (-8.9, -10.6, 1.0), (8.9, -10.6, 1.0), (-8.9, 8.6, 1.0), (8.9, 8.6, 1.0)].into_iter().enumerate() {
        let gone = lost(k, 20 + i as i64, 1.4);
        k.rod(p(x, 21.2, z), p(x, 19.5, z), 0.17 * u, Dab::Joint, CHEST);
        k.plate(p(x, 19.45, z), if e > 0.0 { Vec3::new(1.1, 0.30, 0.30) } else { Vec3::new(0.30, 0.30, 1.1) } * u, Quat::IDENTITY, Dab::Joint, CHEST);
        if gone {
            continue;
        }
        // (they hang by the ear, all to one side)
        let from = k.b.v.len();
        let c = p(x, 18.2, z);
        cup(k, c, 1.35 * u, 2.3 * u, Vec3::Y, false, CHEST);
        turn(k, from, p(x, 19.4, z), rz(if e > 0.0 { 0.0 } else { 14.0 }) * rx(if e > 0.0 { 14.0 } else { 0.0 }));
    }
    // ---- the stove. It has a door, and behind that is what she runs on
    let warm = p(0.0, 0.0, 0.0);
    k.lathe(warm, Quat::IDENTITY, &[(30.5, 3.3), (30.2, 4.7), (29.6, 4.8), (29.3, 4.3), (25.9, 4.5), (25.5, 5.2), (24.9, 5.3)].map(|(y, r)| (y * u, r * u)), 12, Dab::Black, CHEST);
    k.block(p(0.0, 28.0, -4.4), Vec3::new(5.4, 3.0, 0.9) * u, Quat::IDENTITY, 0.25 * u, Dab::JointDark, CHEST);
    pane(k, p(0.0, 28.0, -4.88), Vec3::NEG_X, Vec3::Y, (4.4 * u, 2.3 * u), FIRE, CHEST);
    for i in 0..3 {
        k.plate(p(-1.1 + 1.1 * i as f32, 28.0, -4.96), Vec3::new(0.30, 2.4, 0.2) * u, Quat::IDENTITY, Dab::JointDark, CHEST);
    }
    k.rod(p(2.9, 28.6, -4.8), p(2.9, 27.4, -5.2), 0.22 * u, Dab::Joint, CHEST);
    // what the urn stands in, so hot that nobody touches it
    ring(k, p(0.0, 30.7, 0.0), Vec3::Y, 3.6 * u, 0.7 * u, 0.6 * u, 12, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 30.5, 0.0), Vec3::Y, 1.7 * u, CHEST);
    } else {
        let y = k.s.chin;
        k.hub(v3(0.0, (y + 30.4 * u) * 0.5 + 0.3 * u, 0.2 * u), Vec3::Y, 1.5 * u, y - 30.0 * u + 0.8 * u, 10, Dab::Black, Dab::Black, W::one(B::Neck));
    }
    davits(k, p(8.6, 24.1, 0.0), 10.7 * u, 1.5 * u, (Dab::Joint, Dab::Joint), CHEST);
    // ---- on the tray: one for whoever is next, and a pot
    k.lathe(p(0.0, 25.0, -10.4), Quat::IDENTITY, &[(0.35 * u, 2.0 * u), (0.0, 1.2 * u)], 8, Dab::Own, CHEST);
    cup(k, p(0.0, 27.5, -10.4), 1.45 * u, 2.3 * u, v3(1.0, 0.0, -0.3), true, CHEST);
    pot(k, p(-4.9, 24.9, 6.6), u);
}

/// Something to burn: a box of charcoal, with a shovel in it.
fn scuttle(k: &mut Kit, u: f32) {
    let c = v3(0.0, 12.7, -5.2) * u;
    k.wedge(c + v3(0.0, 1.9, 0.0) * u, Vec3::new(9.2, 3.8, 6.4) * u, Quat::IDENTITY, Vec2::new(0.82, 0.76), Dab::Black, CHEST);
    for i in 0..9 {
        let (a, b, t) = (k.r.f32() - 0.5, k.r.f32() - 0.5, k.r.f32());
        k.block(c + v3(a * 7.4, 3.8 + t * 0.7, b * 4.6) * u, Vec3::new(1.9, 1.5, 1.7) * u * (0.8 + 0.5 * t), Quat::from_rotation_y(i as f32) * rx(30.0 * a), 0.4 * u, Dab::JointDark, CHEST);
    }
    let d = v3(2.6, 6.4, 1.0) * u;
    k.rod(c + d, c + v3(3.6, 9.0, 3.6) * u, 0.26 * u, Dab::Joint, CHEST);
    // and what the water came in
    let from = k.b.v.len();
    let c = v3(0.6, 12.7, 4.6) * u;
    k.lathe(c, Quat::IDENTITY, &[(6.0, 0.4), (5.6, 1.2), (5.0, 2.2), (3.8, 3.2), (1.2, 3.5), (0.0, 3.2)].map(|(y, r)| (y * u, r * u)), 10, Dab::Joint, CHEST);
    k.rod(c + v3(0.0, 6.0, 0.0) * u, c + v3(0.0, 6.6, 0.0) * u, 0.4 * u, Dab::Second, CHEST);
    cord(k, &[c + v3(2.4, 1.6, -1.0) * u, c + v3(4.2, 2.6, -1.8) * u, c + v3(4.8, 4.8, -2.1) * u], 0.44 * u, 5, Dab::Joint, &|_| CHEST);
    cord(k, &[c + v3(-2.0, 4.6, 0.0) * u, c + v3(-1.8, 7.6, 0.0) * u, c + v3(1.8, 7.6, 0.0) * u, c + v3(2.0, 4.6, 0.0) * u], 0.24 * u, 5, Dab::Black, &|_| CHEST);
    polished(k, from, 1);
}
/// A teapot of the kind that is given to people when they leave.
fn pot(k: &mut Kit, c: Vec3, u: f32) {
    k.lathe(c, Quat::IDENTITY, &[(4.5, 0.3), (4.2, 0.5), (3.9, 0.36), (3.6, 1.3), (3.1, 2.0), (1.9, 2.5), (0.8, 2.1), (0.3, 1.3), (0.0, 1.4)].map(|(y, r)| (y * u, r * u)), 10, Dab::Own, CHEST);
    cord(k, &[c + v3(2.1, 1.4, 0.0) * u, c + v3(3.2, 1.8, 0.0) * u, c + v3(3.7, 3.4, 0.0) * u], 0.40 * u, 5, Dab::Own, &|_| CHEST);
    for (a, b) in [((-2.1f32, 3.0f32), (-3.6f32, 2.9f32)), ((-3.6, 2.9), (-3.5, 1.4)), ((-3.5, 1.4), (-2.2, 1.1))] {
        strap(k, c + v3(a.0, a.1, 0.0) * u, c + v3(b.0, b.1, 0.0) * u, Vec3::Z, 0.44 * u, 0.44 * u, Dab::Own, CHEST);
    }
    ring(k, c + v3(0.0, 1.95, 0.0) * u, Vec3::Y, 2.46 * u, 0.2 * u, 0.5 * u, 10, Dab::Trim, CHEST);
}

/// Embers, and what stands over them: a picture of a fire, `w` across and `h` down.
pub(super) fn blaze(q: &Coat, x: i32, y: i32, w: i32, h: i32) -> Ink {
    let n = |k: i64| crate::rng::hash01(q.seed ^ 0xF1, &[x as i64, k]);
    let tall = h as f32 * (0.35 + 0.5 * (1.0 - ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0).abs()) * (0.55 + 0.75 * n(1)));
    let up = (h - y) as f32;
    let old = shell::age(q.l) > 4.2;
    let c = if up <= 1.0 { if n(y as i64 + 5) < 0.4 { 0x7A1E10 } else { 0xD8441A } } else if up < tall * 0.45 { 0xFFE08A } else if up < tall * 0.8 { 0xFFA93A } else if up < tall { 0xE8601E } else { 0x2A100C };
    Ink::new(Rgb::hex(if old { 0x1A1412 } else { c }), if c == 0x2A100C || old { Stuff::Enamel } else { Stuff::Lamp })
}

/// Roses, as they are painted on trays: a dark heart, three rings of petals, and leaves wherever there is room. How far from
/// the middle of one, in points, and how large it is.
fn rose(dx: f32, dy: f32, r: f32) -> Option<Rgb> {
    let d = dx.hypot(dy) / r;
    let a = dy.atan2(dx);
    let lobe = 1.0 + 0.10 * (a * 5.0).sin();
    if d < 0.26 { Some(Rgb::hex(0x5E1018)) } else if d < 0.52 * lobe { Some(Rgb::hex(0xD23A34)) } else if d < 0.62 * lobe { Some(Rgb::hex(0x8A1C22)) } else if d < 0.98 * lobe { Some(Rgb::hex(if dy < 0.0 { 0xF08A74 } else { 0xC83A38 })) } else if d < 1.62 && (a * 2.5 + 0.6).sin() > 0.62 { Some(Rgb::hex(if d < 1.25 { 0x3E7A3A } else { 0x6AA050 })) } else { None }
}

pub(super) fn samovar_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let brass = |r: usize| tone(q, 0xCF9430, r);
    match seat {
        Seat::Head => {
            field(c, q, (0, 46, 52, 13), 0.2, false, &|x, y| {
                // sixteen flutes, and each of them has its own light: a bright edge, and a dark one
                let f = (x as f32 / 6.5).fract();
                let mut i = brass(if f < 0.14 { 5 } else if f < 0.32 { 1 } else if f < 0.55 { 2 } else if f < 0.80 { 3 } else { 4 });
                // plain where it was stamped: three medals on either side, from exhibitions nobody remembers
                for (n, cx) in [26i32, 78].into_iter().enumerate() {
                    for j in -1..=1 {
                        let (dx, dy) = ((x - cx - j * 7) as f32 + 0.5, y as f32 - 8.5 + (j.abs() * 2) as f32);
                        let d = dx.hypot(dy);
                        if d < 3.4 {
                            i = brass(if d > 2.5 { 6 } else if (dx + dy + n as f32).abs() < 1.2 { 0 } else { 2 });
                        }
                    }
                }
                match y { 0 | 1 => brass(1), 2 | 21 => brass(6), 22..=25 => brass(2), _ => i }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0xEDE6D2), Stuff::Porcelain);
        }
        Seat::Torso => {
            let lacquer = Ink::new(Rgb::hex(0x1B1719), Stuff::Enamel);
            let gold = |up: f32| Ink::new(Rgb::hex(0xC9992F), Stuff::Enamel).lit(up);
            round(c, q, APRON, 5, 0.3, &|s| {
                if s.y < 2 || s.y >= 9 { return gold(if s.y == 0 { 1.0 } else { -0.4 }) }
                let n = if s.side % 2 == 0 { 7 } else { 9 };
                let cell = (s.m + 70 * n).rem_euclid(n) - n / 2;
                if let Some(c) = rose(cell as f32, s.y as f32 - 5.2, 2.7) { return Ink::new(c, Stuff::Enamel) }
                if s.y == 5 && cell.abs() >= n / 2 { gold(0.6) } else { lacquer }
            });
            field(c, q, FIRE, 0.0, true, &|x, y| blaze(q, x, y, 14, 8));
            field(c, q, TRAY, 0.2, true, &|x, y| {
                let (dx, dy) = (x as f32 - 13.5, y as f32 - 18.5);
                let e = line(x, y, (1, 1, 26, 36));
                if e < 0.3 { return gold(0.4) }
                for (cx, cy, r) in [(-7.5f32, -12.0f32, 3.6f32), (7.5, -12.0, 3.6), (-8.0, 11.5, 3.6), (8.0, 11.5, 3.6), (0.0, -14.5, 2.6), (0.0, 14.6, 2.8), (-10.0, 0.0, 2.6), (10.0, 0.0, 2.6)] {
                    if let Some(c) = rose(dx - cx, dy - cy, r) { return Ink::new(c, Stuff::Enamel) }
                }
                lacquer
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0xE9E4DA), Stuff::Porcelain);
        }
        _ => {}
    }
    tones(c, q, seat, 0, 0xCF9430);
    tones(c, q, seat, 1, 0x96502A);
    swatches(c, q, seat, 2, &[(0x35312F, Stuff::Metal)]);
}

/// A gauge. Two windows in it, for whoever stokes to see the fire by, each with a shutter and a lever to work it; a pointer
/// that says how much of everything there is in her just now; and under it the glass that shows how the tea stands, which is
/// as near as brass comes to a mouth.
pub(super) fn samovar_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let glow = bright(m, st);
    let brass = m.tints().shell;
    let lit = if m.on { 1.0 } else { 0.70 };
    visage::ground(&mut c, m, Rgb::hex(0xEFE8D6).scale(lit), 0.012);
    let ink = Rgb::hex(0x2A2422);
    let how = feel(st);
    // the scale goes most of the way round, and the end of it is red
    let at = |a: f32, r: f32| ((26.0 + a.sin() * r), (26.5 - a.cos() * r));
    for a in -140..=140 {
        let t = a as f32 * PI / 180.0;
        for r in 0..8 {
            let (x, y) = at(t, 20.5 + r as f32 * 0.5);
            if a > 76 { c.set(x as i32, y as i32, Rgb::hex(0xB8322C).scale(lit)) } else if a > 48 { c.set(x as i32, y as i32, Rgb::hex(0xDA9A3C).scale(lit)) }
        }
        let (x, y) = at(t, 24.4);
        c.set(x as i32, y as i32, ink);
        if a % 28 == 0 {
            stroke(&mut c, at(t, 20.0), at(t, 23.6), if a % 56 == 0 { 1.6 } else { 1.0 }, ink);
        }
    }
    let (lid, slant, g) = visage::mien(st);
    // warm on both sides of it, when there is something to be warm about
    for side in [-1.0f32, 1.0] {
        disc(&mut c, (26.0 + side * 13.2, 33.0), (4.6, 3.2), &mut |c, x, y, d| c.over(x, y, Rgb::hex(0xD8604A), (0.16 + 0.6 * st.blush) * (1.0 - d * 0.5) * lit));
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (cx, cy) = (26.0 + side * 9.6, 22.0);
        let gone = st.ruined[i] > 0.35;
        let lid = if gone { 0.4 } else { lid * 0.88 * awake(m, st) };
        let (shut, merry) = (lid < 0.12, st.smile > 0.4);
        // (let down, a shutter lies level; pulled about by its lever it does not)
        let top = |px: f32| -6.0 + 12.0 * (1.0 - lid.min(1.0)) - slant * side * px * 0.52 + slant.abs() * 1.6;
        let low = 5.6 - 4.4 * ((st.squint[0] + st.squint[1]) * 0.5);
        disc(&mut c, (cx, cy), (7.0, 7.0), &mut |c, x, y, d| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if d > 0.84 {
                c.set(x, y, brass.scale(if px + py < -2.0 { 1.20 } else if px + py > 3.0 { 0.58 } else { 0.86 }));
            } else if shut {
                let bend = if merry { 1.4 - px * px * -0.09 - 2.4 } else { 0.8 - px * px * 0.05 };
                c.set(x, y, if (py - bend).abs() < 0.8 { ink } else { brass.scale(0.92) });
            } else if py < top(px) || py > low {
                c.set(x, y, brass.scale(if py < top(px) && py > top(px) - 1.0 { 0.50 } else if py > low { 0.74 } else { 0.96 }));
            } else {
                let q = (px - g[0] * 2.4).hypot(py + g[1] * 2.4);
                let hot = Rgb::hex(0xFFE2A0).lerp(Rgb::hex(0xE4601C), (((px * 0.6).hypot(py - 3.0)) / 7.5).min(1.0));
                let col = Rgb::hex(0x241815).lerp(hot, if gone { 0.0 } else { glow });
                if m.on && !gone && q < 2.5 { c.set(x, y, Rgb::hex(0x1E1210)) } else if glow > 0.05 && !gone { lamp(c, x, y, col) } else { c.set(x, y, col) }
            }
        });
        if m.on && !shut && !gone {
            let (x, y) = ((cx + g[0] * 2.4 - 1.0) as i32, (cy - g[1] * 2.4 - 1.0) as i32);
            if y as f32 > cy + top(x as f32 - cx) { lamp(&mut c, x, y, Rgb::hex(0xFFF6DC)) }
        }
        // the lever
        let y = cy - 9.6 - 2.4 * st.brow[i] + if shut { 1.0 } else { 0.0 };
        stroke(&mut c, (cx - side * 4.6, y + slant * 3.0 + slant.max(0.0) * 1.0), (cx + side * 4.4, y - slant * 2.2), 2.0, ink);
        if m.on && !shut && st.tears > 0.05 {
            // (it is only steam, she says)
            let far = 4 + (13.0 * st.tears) as i32;
            for j in 0..far {
                let x = cx as i32 + side as i32 * 2;
                c.over(x, cy as i32 + 6 + j, Rgb::hex(0x7AA6BE), 0.80);
                if j == (st.clock * 9.0) as i32 % far { c.set(x, cy as i32 + 6 + j, Rgb::hex(0xDFF2FA)); c.set(x + 1, cy as i32 + 6 + j, Rgb::hex(0xDFF2FA)) }
            }
        }
    }
    // how much of it there is
    let full = if m.on { ((m.charge - 0.02) / 0.16).clamp(0.0, 1.0) } else { 0.0 };
    let to = match how { Feel::Glad | Feel::Fond => 16.0, Feel::Sad | Feel::Weeping => -118.0, Feel::Tired => -106.0, Feel::Afraid | Feel::Startled => 100.0 + 12.0 * (st.clock * 17.0).sin(), Feel::Angry => 116.0, Feel::Hurt => 138.0, Feel::Calm => -7.0 };
    let a = (-138.0 + (to + 12.0 * st.open * (st.clock * 11.0).sin() + 138.0) * full) * PI / 180.0;
    let hub = (26.0, 30.0);
    stroke(&mut c, (hub.0 - a.sin() * 4.6, hub.1 + a.cos() * 4.6), hub, 2.4, ink);
    stroke(&mut c, hub, (hub.0 + a.sin() * 10.0, hub.1 - a.cos() * 10.0), 1.6, ink);
    stroke(&mut c, hub, (hub.0 + a.sin() * 17.0, hub.1 - a.cos() * 17.0), 1.0, ink);
    disc(&mut c, hub, (2.6, 2.6), &mut |c, x, y, d| c.set(x, y, brass.scale(if d > 0.7 { 0.55 } else { 1.15 })));
    // the glass: it bends as she does, and it was blown with the ends of it turned up
    let open = (st.open * 6.0).round();
    let half = 6.8 + 2.6 * st.wide + 1.4 * st.smile.max(0.0);
    let bend = if m.on { (st.smile + 0.14).min(1.0) } else { 0.10 };
    for x in (26.0 - half - 0.5) as i32..=(25.5 + half) as i32 {
        let u = (x as f32 + 0.5 - 26.0) / half;
        let y = 40.8 + (bend + st.smirk * u * 0.8) * 5.4 * (0.40 - u * u);
        let (t, b) = ((y - 1.4 - open * 0.35).round() as i32, (y + 1.4 + open * 0.65).round() as i32);
        for py in t..=b {
            let rim = py == t || py == b || u.abs() > 0.90;
            let col = if rim { brass.scale(0.46) } else if st.teeth > 0.45 { if (x + py * 2) % 4 < 2 { Rgb::hex(0xF6E6C4) } else { Rgb::hex(0x9A5A2A) } } else if !m.on { Rgb::hex(0x4A443E) } else if py == t + 1 && open >= 2.0 { Rgb::hex(0xE9DCC0) } else { Rgb::hex(0xC4682A) };
            c.set(x, py, col);
        }
    }
    weathered(&mut c, m, st, false, &[((16.4, 22.0), (6.4, 6.4), luck(m, 0)), ((35.6, 22.0), (6.4, 6.4), luck(m, 1)), ((26.0, 41.0), (half, 4.0), 0.8)]);
    c
}


// ------------------------------------------------------------------------------------------------ dewey

/// A book truck: two boards on end with shelves between them, sloped so that nothing falls out on the way.
pub(super) static SHELVES: Mould = Mould {
    torso: &[[0.0, 6.0, 12.6, 12.6], [2.0, 8.2, 13.4, 13.4], [19.0, 8.6, 13.4, 13.4], [20.0, 8.4, 13.0, 13.0]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 6.4], [12.5, 1.0, 1.0, 1.0, 6.4], [24.0, 1.0, 1.0, 1.0, 6.4], [26.0, 1.0, 1.0, 1.0, 6.4]],
    head: [13.0, 18.8, 11.0], shoulder: 33.4, hip: 8.0, crotch: 5.4, knee: 2.4, ankle: 8.0, joint: 2.7, reach: 10.6, foot: [25.4, 3.0], neck: 1.7, ..PLAIN
};
const BOARD: [Unwrap; 2] = [Unwrap { x: 0.0, y: 20.0, front: 14.0, side: 2.0 }, Unwrap { x: 32.0, y: 20.0, front: 14.0, side: 2.0 }];
/// Twenty spines, three texels by nine each, and what is inside a book under them.
const SPINES: Cut = (64, 20, 60, 9);
const PAGES: Cut = (64, 30, 8, 3);
const STRIP_OF_LABELS: Cut = (74, 30, 4, 12);
const DRAWERS: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 15.0, side: 11.0 };

pub(super) fn dewey(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => cabinet(k), Seat::Torso => truck(k), _ => {} }
    polished(k, from, 0);
}

/// A chest of card drawers, a lamp with a green shade over it to read by, and a trumpet to hear with.
fn cabinet(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hd: f32| slice(y0 + y * g, hw * g, hd * g, hd * g, 0.25 * g);
    if shell::open(&k.l) {
        // he was made by somebody who knew that one day it would be looked at
        for (x, z) in [(4.85f32, -3.1f32), (-4.85, -3.1), (4.85, 3.1), (-4.85, 3.1)] {
            k.block(p(x, 5.0, z), Vec3::new(0.7, 7.6, 0.7) * g, Quat::IDENTITY, 0.12 * g, Dab::Bone, HEAD);
        }
        for s in [1.0f32, -1.0] {
            k.block(p(s * 5.0, 6.1, 0.0), Vec3::new(0.45, 0.8, 6.0) * g, Quat::IDENTITY, 0.1 * g, Dab::Bone, HEAD);
        }
        k.block(p(0.0, 5.4, 3.2), Vec3::new(9.4, 0.8, 0.45) * g, Quat::IDENTITY, 0.1 * g, Dab::Bone, HEAD);
    }
    cased(k, DRAWERS, &[(0.0, q(8.6, 5.3, 3.6)), (13.0, q(1.2, 5.3, 3.6))], HEAD);
    // the cornice, the plinth, four feet
    k.hull(p(0.0, 0.0, 0.0), Quat::IDENTITY, &[[9.7 * g, 5.3 * g, 3.6 * g, 0.0, 0.0], [9.4 * g, 6.0 * g, 4.3 * g, 0.0, 0.0], [9.0 * g, 6.0 * g, 4.3 * g, 0.0, 0.0], [8.5 * g, 5.4 * g, 3.7 * g, 0.0, 0.0]], 0.10, Dab::Shell, &|_| HEAD);
    k.hull(p(0.0, 0.0, 0.0), Quat::IDENTITY, &[[1.5 * g, 5.4 * g, 3.7 * g, 0.0, 0.0], [1.1 * g, 5.9 * g, 4.1 * g, 0.0, 0.0], [0.5 * g, 5.9 * g, 4.1 * g, 0.0, 0.0]], 0.10, Dab::ShellDark, &|_| HEAD);
    k.hub(p(0.0, 0.2, 0.0), Vec3::Y, 2.3 * g, 0.9 * g, 12, Dab::Joint, Dab::Black, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.70);
    k.screen([e(5.1, 8.5), e(-5.1, 8.5), e(-5.1, 1.4), e(5.1, 1.4)], [0.0, 1.0], [0.125, 0.875]);
    for s in [1.0f32, -1.0] {
        // what he is lifted by, when he is lifted
        if !lost(k, 1 + s as i64, 2.0) && s > 0.0 {
            cord(k, &[p(s * 5.4, 6.4, -1.4), p(s * 6.1, 5.6, -1.2), p(s * 6.1, 5.6, 1.2), p(s * 5.4, 6.4, 1.4)], 0.22 * g, 5, Dab::Joint, &|_| HEAD);
        }
        for z in [-1.4f32, 1.4] {
            k.block(p(s * 5.4, 6.4, z), Vec3::new(0.4, 0.9, 0.7) * g, Quat::IDENTITY, 0.1 * g, Dab::Joint, HEAD);
        }
    }
    // the lamp: a foot, a stem that bends over, and half a drum of green glass
    if !lost(k, 5, 2.8) {
        k.cone(p(0.0, 10.1, 2.0), p(0.0, 9.6, 2.0), 0.8 * g, 1.4 * g, 10, Dab::Joint, Dab::Joint, HEAD);
        cord(k, &[p(0.0, 9.9, 2.0), p(0.0, 11.6, 2.6), p(0.0, 13.2, 1.6), p(0.0, 13.6, -1.0)], 0.26 * g, 5, Dab::Joint, &|_| HEAD);
        shade(k, p(0.0, 12.2, -2.7), 4.8 * g, 2.1 * g, 1.7 * g);
        // the chain that nobody can reach
        k.rod(p(3.0, 11.8, -3.0), p(3.0, 10.4, -3.0), 0.08 * g, Dab::Joint, HEAD);
        k.ball(p(3.0, 10.2, -3.0), Vec3::splat(0.24 * g), Dab::Joint, HEAD);
    }
    // the trumpet, on the side he hears anything with
    let bell = [p(-5.3, 5.2, 0.4), p(-6.4, 5.0, 0.4), p(-7.2, 5.8, 0.1), p(-7.5, 7.4, -0.5)];
    cord(k, &bell, 0.34 * g, 5, Dab::Joint, &|_| HEAD);
    k.hub(p(-5.5, 5.2, 0.4), Vec3::X, 0.9 * g, 0.5 * g, 10, Dab::Joint, Dab::Joint, HEAD);
    if !lost(k, 6, 3.0) {
        let (a, o) = (p(-7.5, 7.2, -0.4), v3(-0.36, 0.72, -0.60).normalize());
        k.cone(a + o * 1.9 * g, a, 1.05 * g, 0.40 * g, 12, Dab::Joint, Dab::Black, HEAD);
        k.cone(a + o * 2.9 * g, a + o * 1.9 * g, 2.05 * g, 1.05 * g, 12, Dab::Joint, Dab::Black, HEAD);
        ring(k, a + o * 2.9 * g, o, 2.08 * g, 0.22 * g, 0.26 * g, 12, Dab::Joint, HEAD);
    }
}
/// A shade for a reading lamp: `half` as long as it is, `r` high and `d` deep, green outside and lit within.
fn shade(k: &mut Kit, c: Vec3, half: f32, r: f32, d: f32) {
    let n = 7;
    let arc = |i: usize, q: f32| { let a = (i as f32 / n as f32 - 0.5) * PI * 1.06; v3(0.0, a.cos() * r * q, a.sin() * d * q) };
    let (out, inn) = (k.dab(Dab::Second), k.dab(Dab::Glow));
    for i in 0..n {
        let (a, b) = (arc(i, 1.0), arc(i + 1, 1.0));
        let v = |x: f32, y: f32| out + Vec2::new(3.4 + 3.2 * x, 0.6 + y * 0.9);
        let (x, w) = (Vec3::X * half, Vec3::X * half * 0.97);
        k.flat([c + a + x, c + a - x, c + b - x, c + b + x], [v(1.0, i as f32), v(-1.0, i as f32), v(-1.0, i as f32 + 0.8), v(1.0, i as f32 + 0.8)], a + b, HEAD, WHITE);
        let (a, b) = (arc(i, 0.90), arc(i + 1, 0.90));
        let m = |x: f32| inn + Vec2::new(3.0 + 3.0 * x, 3.0);
        k.flat([c + a + w, c + a - w, c + b - w, c + b + w], [m(1.0), m(-1.0), m(-0.9), m(0.9)], -(a + b), HEAD, WHITE);
    }
    for s in [1.0f32, -1.0] {
        // brass at either end of it
        let x = Vec3::X * s * half;
        for i in 0..n {
            let (a, b) = (arc(i, 1.05), arc(i + 1, 1.05));
            let at = k.dab(Dab::Joint);
            k.flat([c + x, c + a + x, c + b + x, c + x], [at + Vec2::splat(3.0), at + Vec2::new(1.0, 2.0), at + Vec2::new(5.0, 2.0), at + Vec2::splat(3.0)], x, HEAD, WHITE);
            strap(k, c + a + x, c + b + x, a + b, half * 0.05, r * 0.06, Dab::Joint, HEAD);
        }
        k.ball(c + x * 1.03 + Vec3::Y * r * 0.3, Vec3::splat(r * 0.13), Dab::Joint, HEAD);
    }
    k.hub(c + Vec3::Y * r * 0.45, Vec3::X, r * 0.20, half * 1.7, 8, Dab::Glow, Dab::Glow, HEAD);
}

/// One book: how thick, how high and how deep, standing on the middle of its foot, its back toward `out`. `n` which of the
/// twenty it is bound like.
fn book(k: &mut Kit, foot: Vec3, q: Quat, (t, h, d): (f32, f32, f32), n: i32) {
    let at = |x: f32, y: f32| Vec2::new(SPINES.0 as f32 + (n.rem_euclid(20) * 3) as f32 + 0.04 + x * 2.92, SPINES.1 as f32 + 0.04 + y * 8.92);
    let pg = |x: f32, y: f32| Vec2::new(PAGES.0 as f32 + 0.2 + x * 7.6, PAGES.1 as f32 + 0.2 + y * 2.6);
    // (its back looks along -Z of `q`)
    let p = |x: f32, y: f32, z: f32| foot + q * v3(x * t * 0.5, y * h, z * d);
    let side = |a: f32| at(a, 0.16);
    k.flat([p(1.0, 1.0, -0.5), p(1.0, 0.0, -0.5), p(-1.0, 0.0, -0.5), p(-1.0, 1.0, -0.5)], [at(0.0, 0.0), at(0.0, 1.0), at(1.0, 1.0), at(1.0, 0.0)], q * Vec3::NEG_Z, CHEST, WHITE);
    for s in [1.0f32, -1.0] {
        k.flat([p(s, 1.0, -0.5), p(s, 0.0, -0.5), p(s, 0.0, 0.5), p(s, 1.0, 0.5)], [side(0.1), at(0.1, 0.24), at(0.9, 0.24), side(0.9)], q * Vec3::X * s, CHEST, WHITE);
    }
    let r = 0.965;
    k.flat([p(-1.0, r, 0.5), p(1.0, r, 0.5), p(1.0, r, -0.44), p(-1.0, r, -0.44)], [pg(0.0, 0.0), pg(0.0, 1.0), pg(1.0, 1.0), pg(1.0, 0.0)], q * Vec3::Y, CHEST, WHITE);
}

fn truck(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let old = shell::age(&k.l);
    // ---- four castors, one of which has always squeaked, and a floor
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, TOE);
        castor(k, c, 5.6 * u, c.y, 1.5 * u, Dab::JointDark, w);
        castor(k, p(s * 6.4, 2.4, 10.6), 5.6 * u, 2.4 * u, 1.5 * u, Dab::JointDark, LEVEL);
    }
    k.block(p(0.0, 6.1, 0.0), Vec3::new(17.0, 1.5, 27.2) * u, Quat::IDENTITY, 0.3 * u, Dab::ShellDark, CHEST);
    if shell::open(&k.l) {
        // what the boards at either end of him were nailed to: a post at every corner, and two rails across
        for z in [-12.5f32, 12.5] {
            for s in [1.0f32, -1.0] {
                k.block(p(s * 7.4, 18.9, z), Vec3::new(1.2, 24.6, 1.2) * u, Quat::IDENTITY, 0.18 * u, Dab::Bone, CHEST);
            }
            for y in [12.6f32, 25.2] {
                k.block(p(0.0, y, z), Vec3::new(14.0, 1.1, 0.8) * u, Quat::IDENTITY, 0.15 * u, Dab::Bone, CHEST);
            }
        }
    }
    // ---- a board at either end, with a hole to put one's hand through
    for (i, z) in [-12.9f32, 12.9].into_iter().enumerate() {
        let q = |y: f32, hw: f32| Sec { cz: z * u, ..slice(y * u, hw * u, 0.75 * u, 0.75 * u, 0.2 * u) };
        cased(k, BOARD[i], &[(0.0, q(33.4, 4.6)), (0.8, q(32.4, 6.8)), (2.0, q(30.8, 8.2)), (26.0, q(6.6, 8.2))], CHEST);
        k.lid_of(&q(33.4, 4.6), 0.0, true, Dab::ShellLight, CHEST);
        for s in [1.0f32, -1.0] {
            // brass corners, where he has met other furniture
            k.block(p(s * 7.7, 7.6, z), Vec3::new(1.6, 2.4, 1.9) * u, Quat::IDENTITY, 0.15 * u, Dab::Joint, CHEST);
        }
    }
    // ---- what divides the one side from the other, and four shelves that lean on it
    k.plate(p(0.0, 18.6, 0.0), Vec3::new(0.8, 24.0, 24.4) * u, Quat::IDENTITY, Dab::ShellDark, CHEST);
    let gone = lost(k, 9, 3.2);
    for s in [1.0f32, -1.0] {
        let tilt = rz(s * 9.0);
        for (l, y) in [7.3f32, 19.0].into_iter().enumerate() {
            if gone && s > 0.0 && l == 1 {
                continue;
            }
            k.plate(p(s * 4.3, y + 0.35, 0.0), Vec3::new(8.0, 0.7, 24.6) * u, tilt, Dab::Shell, CHEST);
            k.rod(p(s * 7.9, y + 2.7, -12.4), p(s * 7.9, y + 2.7, 12.4), 0.24 * u, Dab::Joint, CHEST);
            // so many books, of whatever thickness, and at the end of a row one that leans
            let (mut z, mut n) = (-11.7f32, (k.r.f32() * 40.0) as i32);
            let short = 11.2 - k.r.f32() * (2.0 + 2.6 * old);
            while z < short {
                let t = 1.15 + 1.25 * k.r.f32().powi(2);
                let (h, d) = (7.2 + 2.2 * k.r.f32(), 5.0 + 1.1 * k.r.f32());
                n += 1 + (k.r.f32() * 6.0) as i32;
                let lean = if z + t + 1.4 > short { 13.0 } else { 0.0 };
                if k.r.f32() < 0.05 * old && lean == 0.0 {
                    z += t; // out on loan
                    continue;
                }
                let q = tilt * ry(-s * 90.0) * rz(s * lean);
                let foot = p(s * 4.3, y + 0.70, z + t * 0.5 + if lean > 0.0 { 1.9 } else { 0.0 }) + tilt * v3(s * (3.1 - d * 0.5), 0.0, 0.0) * u;
                book(k, foot, q, (t * 0.96 * u, h * u, d * u), n);
                z += t + if lean > 0.0 { 9.0 } else { 0.0 };
            }
        }
    }
    // ---- the top of him: a board, a brass rail, what has just been handed in, and a bell that he does not hear
    k.block(p(0.0, 31.0, 0.0), Vec3::new(15.6, 0.9, 24.4) * u, Quat::IDENTITY, 0.2 * u, Dab::Shell, CHEST);
    for s in [1.0f32, -1.0] {
        rail(k, &[p(s * 7.3, 34.0, -12.0), p(s * 7.3, 34.0, 12.0)], 0.28 * u, Dab::Joint, CHEST);
        for z in [-11.6f32, -4.0, 4.0, 11.6] {
            k.rod(p(s * 7.3, 34.0, z), p(s * 7.3, 31.4, z), 0.22 * u, Dab::Joint, CHEST);
        }
    }
    let mut y = 31.5;
    for (i, (t, a)) in [(1.6f32, 188.0f32), (1.2, 166.0), (1.9, 184.0)].into_iter().enumerate() {
        // (flat, one on another, the backs of them toward whoever comes after)
        let q = ry(a) * rz(90.0);
        book(k, p(0.2, y + t * 0.5, 7.2) - q * Vec3::Y * 3.7 * u, q, (t * u, 7.4 * u, 5.4 * u), 3 + i as i32 * 5);
        y += t;
    }
    k.dome(p(4.4, 31.5, -9.6), Vec3::new(1.7, 1.5, 1.7) * u, Quat::IDENTITY, 0.0, 1.0, 3, 10, Dab::Joint, CHEST);
    k.hub(p(4.4, 31.6, -9.6), Vec3::Y, 2.0 * u, 0.3 * u, 10, Dab::Black, Dab::Black, CHEST);
    k.rod(p(4.4, 33.5, -9.6), p(4.4, 32.8, -9.6), 0.3 * u, Dab::Joint, CHEST);
    // ---- in front: what prints his labels, and prints them whether they are wanted or not
    k.block(p(-4.0, 27.4, -14.9), Vec3::new(6.0, 4.2, 3.0) * u, Quat::IDENTITY, 0.5 * u, Dab::Own, CHEST);
    k.plate(p(-4.0, 26.9, -16.42), Vec3::new(4.0, 0.5, 0.1) * u, Quat::IDENTITY, Dab::Black, CHEST);
    k.lamp(p(-1.9, 28.6, -16.4), Vec3::NEG_Z, 0.42 * u, CHEST);
    let long = if lost(k, 11, 1.2) { 3 } else { 5 };
    for i in 0..long {
        let at = |i: usize| { let t = i as f32; p(-4.0, 26.8 - 2.6 * t, -16.6 - [0.0, 0.8, 1.1, 0.9, 0.3, -0.2][i]) };
        let v = |x: f32, t: usize| Vec2::new(STRIP_OF_LABELS.0 as f32 + 0.05 + x * 3.9, STRIP_OF_LABELS.1 as f32 + 0.05 + t as f32 / 5.0 * 11.9);
        let (a, b, w) = (at(i), at(i + 1), Vec3::X * 1.7 * u);
        k.flat([a + w, b + w, b - w, a - w], [v(0.0, i), v(0.0, i + 1), v(1.0, i + 1), v(1.0, i)], Vec3::NEG_Z, CHEST, WHITE);
    }
    // a pencil on a string: whoever borrows it brings it back
    let swing = W::one(B::FlapF);
    let c = k.rest.at(B::FlapF) + v3(4.2, 1.0, -0.9) * u;
    k.hub(c, Vec3::Z, 0.45 * u, 0.8 * u, 8, Dab::Joint, Dab::Joint, CHEST);
    k.rod(c, c - Vec3::Y * 3.4 * u, 0.09 * u, Dab::Own, swing);
    let from = k.b.v.len();
    k.cone(c - v3(0.0, 3.3, 0.0) * u, c - v3(0.0, 7.2, 0.0) * u, 0.42 * u, 0.42 * u, 6, Dab::Trim, Dab::Trim, swing);
    k.cone(c - v3(0.0, 7.2, 0.0) * u, c - v3(0.0, 8.2, 0.0) * u, 0.42 * u, 0.08 * u, 6, Dab::ShellLight, Dab::Black, swing);
    turn(k, from, c - v3(0.0, 3.3, 0.0) * u, rz(9.0));
    // ---- a brass pillar for his head to turn on
    let y = k.s.chin;
    k.cone(p(0.0, 32.4, 0.2), p(0.0, 31.4, 0.2), 2.4 * u, 3.6 * u, 12, Dab::Joint, Dab::Joint, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 32.6, 0.2), Vec3::Y, 1.9 * u, CHEST);
    } else {
        k.hub(v3(0.0, (y + 32.4 * u) * 0.5 + 0.2 * u, 0.2 * u), Vec3::Y, 1.6 * u, y - 32.0 * u + 0.8 * u, 12, Dab::Joint, Dab::Joint, W::one(B::Neck));
    }
    shoulders(k, 7.6 * u, 1.5 * u, Dab::Joint, CHEST);
}

/// What oak is like: long lines, close together, none of them quite straight.
fn oak(col: Rgb, up: f32) -> Ink {
    Ink::new(col, Stuff::Timber).lit(up)
}

pub(super) fn dewey_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (gold, cream, black) = (Ink::new(Rgb::hex(0xC89A3C), Stuff::Enamel), Ink::new(Rgb::hex(0xEDE4CC), Stuff::Cloth), Ink::new(Rgb::hex(0x2A221C), Stuff::Enamel));
    let h = |a: i32, b: i32| crate::rng::hash01(q.seed ^ 0xB00C, &[a as i64, b as i64]);
    match seat {
        Seat::Head => {
            round(c, q, DRAWERS, 13, 0.2, &|s| {
                let i = oak(t.shell, if s.side == 2 { -0.8 } else { 0.0 });
                match s.side {
                    // a panel in each side, with a bead round it; the back of him was never meant to be seen
                    1 | 3 => { let d = line(s.m, s.y, (-9, 4, 18, 18)); if d < 0.3 { i.lit(-2.0) } else if d < 0.8 { i.lit(1.0) } else { i } }
                    2 => if shell::written("NOT FOR", s.m + 13, s.y - 7) || shell::written("LOAN", s.m + 7, s.y - 14) { black } else if s.m == 0 { i.seam(0.3) } else { i },
                    _ => i,
                }
            });
            q.dabs(c, seat, Stuff::Timber, t.trim);
        }
        Seat::Torso => {
            for (n, b) in BOARD.into_iter().enumerate() {
                round(c, q, b, 26, 0.5, &|s| {
                    let i = oak(t.shell, 0.0);
                    let (m, y) = (s.m, s.y);
                    if s.side % 2 == 1 || s.side == 0 && n == 1 || s.side == 2 && n == 0 { return i.lit(-0.8) }
                    // a black line let into it all round
                    if y > 6 && line(m, y, (-13, 7, 26, 42)) < 0.3 { return i.lit(-2.6) }
                    if n == 1 {
                        // where whoever pushes him puts their hand, and it is worn pale round there
                        if within(m, y, (-6, 10, 13, 5)) && !(m == -6 || m == 6) || within(m, y, (-6, 11, 13, 3)) { return black.lit(-1.5) }
                        if within(m, y, (-8, 8, 17, 9)) { return i.lit(0.9) }
                        for (j, w) in ["GIFT", "OF THE", "WIDOWS"].into_iter().enumerate() {
                            if shell::written(w, m + shell::long(w) / 2, y - 24 - j as i32 * 7) { return gold }
                        }
                    } else {
                        // which shelves he is for just now
                        if within(m, y, (-12, 12, 15, 17)) {
                            if line(m, y, (-12, 12, 15, 17)) < 0.8 { return gold.lit(if y == 12 { 1.0 } else { -0.6 }) }
                            let from = (q.seed % 9 + 1) * 100;
                            return if shell::written(&from.to_string(), m + 10, y - 15) || shell::written(&(from + 99).to_string(), m + 10, y - 21) { black } else { cream };
                        }
                        for (j, w) in ["PLEASE", "RETURN"].into_iter().enumerate() {
                            if shell::written(w, m + shell::long(w) / 2, y - 35 - j as i32 * 7) { return gold }
                        }
                    }
                    i
                });
            }
            const BOUND: [u32; 20] = [0x7A2A2A, 0x2E4A6E, 0x3E5E3A, 0x8A6A34, 0x4A3A5E, 0xB0905A, 0x2A2C34, 0x9A4A2E, 0x5A7A84, 0x6A2E44, 0xC2B490, 0x34544E, 0x7E3A20, 0x3A4A86, 0x9C8448, 0x4E2A24, 0x6E7A4A, 0xA83A34, 0x2C3E34, 0x8E7A9A];
            field(c, q, SPINES, 0.4, true, &|x, y| {
                let (n, px) = (x / 6, x % 6);
                let kind = (h(n, 1) * 4.0) as i32;
                let i = Ink::new(Rgb::hex(BOUND[n as usize % 20]), Stuff::Cloth).lit(if px == 0 { 0.8 } else if px == 5 { -1.0 } else { 0.0 });
                let band = match kind { 0 => y == 2 || y == 15, 1 => y == 3 || y == 5 || y == 13, 2 => y == 1 || y == 16, _ => false };
                if band { return Ink::new(if n % 3 == 1 { Rgb::hex(0xD8D0BC) } else { Rgb::hex(0xC89A3C) }, Stuff::Enamel) }
                // a title that cannot be read from here, and the number it lives by
                if (12..15).contains(&y) && kind != 1 { return if y == 13 && (px == 1 || px == 3 || px == 4) { black } else { cream } }
                if (5..11).contains(&y) && (px == 2 || px == 3) && h(n * 31 + px, y) < 0.62 { return Ink::new(if n % 3 == 1 { Rgb::hex(0xE4DCC8) } else { Rgb::hex(0xD0A448) }, Stuff::Enamel) }
                i
            });
            field(c, q, PAGES, 0.3, true, &|x, y| Ink::new(Rgb::hex(0xE4D8B8), Stuff::Cloth).lit(if x % 2 == 0 { -0.7 } else { 0.3 } - y as f32 * 0.05));
            field(c, q, STRIP_OF_LABELS, 0.0, true, &|x, y| {
                let r = y % 8;
                if r == 7 { Ink::new(Rgb::hex(0xB8B0A0), Stuff::Plastic) } else if (1..4).contains(&r) && x > 0 && x < 7 && h(x, y / 8) < 0.6 { black } else if r == 5 && x > 0 && x < 6 { Ink::new(Rgb::hex(0xB03028), Stuff::Plastic) } else { Ink::new(Rgb::hex(0xF4F0E6), Stuff::Plastic) }
            });
            q.dabs(c, seat, Stuff::Timber, t.trim);
            q.own(c, seat, Rgb::hex(0xD6C9A8), Stuff::Plastic);
        }
        _ => {}
    }
    tones(c, q, seat, 0, 0xC49A44);
}

/// One word for everything, typed on a card. He does not see why there should be more.
fn dewey_says(how: Feel) -> &'static str {
    match how { Feel::Calm => "A-Z", Feel::Glad => "FOUND", Feel::Fond => "KEPT", Feel::Sad => "LOST", Feel::Weeping => "DAMP", Feel::Afraid => "FIRE", Feel::Startled => "WHAT", Feel::Angry => "SHH", Feel::Hurt => "TORN", Feel::Tired => "SHUT" }
}
/// Two small drawers and a wide one. In the brass frames on the small ones are cards, and on each card, where a name should
/// be, there is an eye; the wide one has a pull like half a moon, which can be put on either way up, and comes out when he
/// has something to say.
pub(super) fn dewey_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let t = m.tints();
    let glow = bright(m, st);
    let brass = Rgb::hex(0xC49A44);
    let how = feel(st);
    let wood = |x: i32, y: i32, up: f32| {
        let v = y as f32;
        let g = ((v * 1.9 + (x as f32 * 0.16).sin() * 1.5 + m.h((y / 9) as i64, 3) * 9.0).sin() * 0.5 + (v * 0.83 + (x as f32 * 0.09).sin() * 2.0).sin() * 0.5) * 0.055;
        t.shell.scale(0.94 + g + up)
    };
    for y in 0..FACE { for x in 0..FACE { let col = wood(x, y, -0.22); c.set(x, y, col); } }
    let open = if m.on { (st.open * 8.0).round() as i32 } else { 0 };
    // a front to a drawer: raised, and rounded off
    let front = |c: &mut Canvas, (l, tp, w, h): Cut| {
        for y in tp..tp + h { for x in l..l + w {
            let e = (x - l).min(y - tp).min(l + w - 1 - x).min(tp + h - 1 - y);
            let up = if e == 0 { if x - l < 1 || y - tp < 1 { 0.14 } else { -0.34 } } else if e == 1 { -0.06 } else { 0.05 };
            c.set(x, y, wood(x + 17, y + 5, up));
        } }
        for i in 0..w { c.over(l + i, tp + h, Rgb::hex(0x1E140C), 0.75) }
        for i in 0..h { c.over(l + w, tp + i, Rgb::hex(0x1E140C), 0.6) }
    };
    front(&mut c, (3, 7, 22, 19));
    front(&mut c, (27, 7, 22, 19));
    if open > 0 {
        // what is in it: more cards, standing on their edges
        for y in 28..28 + open + 1 { for x in 4..48 {
            let top = 28 + open - 2 - (m.h((x / 5) as i64, 4) * 4.0) as i32;
            c.set(x, y, if y >= top && x % 5 != 4 { Rgb::hex(0xE4DAC0).scale(if x % 5 == 0 { 0.8 } else { 1.0 }) } else { Rgb::hex(0x1A120C) });
        } }
    }
    front(&mut c, (3, 28 + open, 46, 18));
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * awake(m, st);
    let ink = Rgb::hex(0x241C2C);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (cx, cy) = (26.0 + side * 12.0, 16.4 - 1.4 * st.brow[i].max(0.0));
        let a = slant * side * -0.42;
        let gone = st.ruined[i] > 0.35;
        let shut = lid < 0.12;
        let sq = (st.squint[0] + st.squint[1]) * 0.5;
        for y in 4..30 { for x in (cx - 13.0) as i32..=(cx + 13.0) as i32 {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let (u, v) = (px * a.cos() - py * a.sin(), px * a.sin() + py * a.cos());
            if u.abs() > 9.0 || v.abs() > 7.4 { continue }
            if u.abs() > 7.4 || v.abs() > 5.8 {
                c.set(x, y, brass.scale(if u + v < -4.0 { 1.22 } else if u + v > 8.0 { 0.62 } else { 0.90 }));
                continue;
            }
            // the card is let down when there is nothing to be seen, and one looks at the dark behind it
            let top = -5.8 + 11.6 * (1.0 - lid.min(1.0)) - (lid - 1.0).max(0.0) * 3.0;
            let low = 5.8 - 5.0 * sq;
            let lie = if st.smile > 0.4 { u * u * 0.05 - 1.6 } else { 1.8 };
            if gone { c.set(x, y, Rgb::hex(0x1A120C)); if m.h(x as i64 / 2, y as i64 / 2) < 0.25 { c.set(x, y, Rgb::hex(0xC8BC9E)) } }
            else if shut { c.set(x, y, if (v - lie).abs() < 0.8 { Rgb::hex(0xE4DAC0) } else { Rgb::hex(0x2A1C12) }) }
            else if v < top || v > low { c.set(x, y, Rgb::hex(0x2A1C12)) }
            else {
                let (qx, qy) = (u - g[0] * 3.0, v + g[1] * 2.0);
                let r = qx.hypot(qy);
                let paper = Rgb::hex(0xF0E8D2).scale(if m.on { 1.0 } else { 0.66 }).lerp(Rgb::hex(0xFFF6DC), 0.4 * glow);
                let mut col = if (v + 5.8) as i32 % 4 == 3 { paper.mix(Rgb::hex(0x8AA0C0), 0.35) } else { paper };
                if v - top < 1.0 { col = col.scale(0.72) }
                // stamped on it, by hand, and the ink is not dry
                if m.on && (r < 1.7 || (r - 3.7).abs() < 0.9) { col = ink }
                if m.on && r < 1.7 && qx < -0.3 && qy < -0.3 { col = paper }
                if !m.on && (r - 3.7).abs() < 0.7 { col = col.scale(0.82) }
                if m.on && glow > 0.3 && col.lum() > 0.5 { c.set(x, y, col) } else { c.set(x, y, col.scale(0.35 + 0.65 * glow.max(0.4))) }
            }
        } }
        if m.on && st.tears > 0.05 {
            let far = (4.0 + 15.0 * st.tears) as i32;
            for j in 0..far {
                // (it runs, as ink does)
                c.over((cx + side * 3.0) as i32, cy as i32 + 5 + j, ink.mix(Rgb::hex(0x4A5A9A), 0.5), 0.7);
                if j % 3 != 0 { c.over((cx + side * 3.0) as i32 + 1, cy as i32 + 5 + j, ink.mix(Rgb::hex(0x4A5A9A), 0.5), 0.35) }
            }
        }
        if st.blush > 0.2 { disc(&mut c, (cx + side * 5.0, 33.0 + open as f32), (4.0, 2.6), &mut |c, x, y, _| c.over(x, y, Rgb::hex(0xC0503A), 0.45 * st.blush)) }
    }
    // the pull
    let smile = if m.on { (st.smile + 0.12 + st.smirk * 0.2).min(1.0) } else { 0.05 };
    let (w, h, my) = (9.4 + 3.4 * st.wide, 4.2 + 3.0 * smile.abs(), 30.0 + open as f32 + if smile < 0.0 { 4.4 } else { 0.0 });
    for y in (my - h - 2.0) as i32..=(my + h + 2.0) as i32 { for x in (25.0 - w) as i32..=(27.0 + w) as i32 {
        let (px, py) = ((x as f32 + 0.5 - 26.0) / w, (y as f32 + 0.5 - my) / h * smile.signum());
        if px.abs() < 1.0 && py > -0.12 && px * px + py * py < 1.0 {
            let e = px * px + py * py > 0.62 || py < 0.12;
            c.set(x, y, if st.teeth > 0.45 && m.on && !e { if x % 3 == 0 { Rgb::hex(0x2A1C12) } else { Rgb::hex(0xE4DAC0) } } else { brass.scale(if e { 0.66 } else if py < 0.45 { 1.20 } else { 0.92 }) });
        }
    } }
    let said = if m.on && m.charge < 0.10 { "CLOSED" } else { dewey_says(how) };
    if open < 3 {
        let y = 38 + open;
        let l = shell::long(said);
        for py in y - 1..y + 6 { for px in 26 - l / 2 - 2..26 + l / 2 + 3 { if py < 45 { c.set(px, py, Rgb::hex(0xEDE4CC).scale(if m.on { 1.0 } else { 0.66 })) } } }
        visage::say(&mut c, said, 26, y, if m.on { ink } else { Rgb::hex(0x7A6E60) });
    }
    weathered(&mut c, m, st, false, &[((14.0, 16.4), (10.0, 9.0), luck(m, 0)), ((38.0, 16.4), (10.0, 9.0), luck(m, 1)), ((26.0, my), (w, h), 0.7)]);
    c
}

// ------------------------------------------------------------------------------------------------ kidney

/// A box on a post on five castors, and another post behind it to hang things from.
pub(super) static STAND: Mould = Mould {
    torso: &[[0.0, 5.4, 3.6, 3.6], [1.0, 6.2, 4.2, 4.2], [11.6, 6.2, 4.2, 4.2], [12.6, 4.6, 3.2, 3.2], [13.2, 1.3, 1.3, 1.3], [20.0, 1.3, 1.3, 1.3]],
    arm: &[[0.0, 1.2, 1.3], [9.0, 1.0, 1.1], [11.0, 1.1, 1.3], [20.0, 0.9, 1.0]],
    leg: &[[0.0, 0.8, 0.8, 0.8, 5.8], [12.5, 0.8, 0.8, 0.8, 5.8], [24.0, 0.8, 0.8, 0.8, 5.8], [26.0, 0.8, 0.8, 0.8, 5.8]],
    head: [13.0, 13.8, 7.6], shoulder: 38.0, hip: 9.6, crotch: 8.0, knee: 2.0, ankle: 6.2, joint: 3.2, elbow: 12.4, wrist: 20.6, hand: 4.4, reach: 8.2, foot: [18.2, 3.0], neck: 1.4,
};
const CABINET: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 14.0, side: 9.0 };
const FILTER: Cut = (46, 20, 12, 12);
const TRACE: Cut = (60, 20, 5, 20);
const SACKS: [Cut; 2] = [(66, 20, 9, 14), (76, 20, 9, 14)];
const HOUSING: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 16.0, side: 10.0 };

pub(super) fn kidney(k: &mut Kit) {
    match k.seat { Seat::Head => pumps(k), Seat::Torso => stand(k), Seat::ArmL | Seat::ArmR => if k.made() < 0.0 { rest(k) } else { reach(k) }, _ => {} }
}

/// Two pumps that turn, with one line going round both, and a glass under them for what it comes to.
fn pumps(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hf: f32, hb: f32| slice(y0 + y * g, hw * g, hf * g, hb * g, 1.3 * g);
    cased(k, HOUSING, &[(0.0, q(11.7, 5.2, 2.6, 2.4)), (1.0, q(11.2, 6.0, 3.3, 3.0)), (12.0, q(1.4, 6.0, 3.3, 3.0)), (13.0, q(0.9, 5.2, 2.6, 2.4))], HEAD);
    k.lid_of(&q(11.7, 5.2, 2.6, 2.4), 0.0, true, Dab::ShellLight, HEAD);
    k.lid_of(&q(0.9, 5.2, 2.6, 2.4), 0.0, false, Dab::ShellDark, HEAD);
    k.block(p(0.0, 6.3, -3.2), Vec3::new(11.0, 9.3, 0.7) * g, Quat::IDENTITY, 0.3 * g, Dab::Second, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.65);
    k.screen([e(5.2, 10.7), e(-5.2, 10.7), e(-5.2, 1.9), e(5.2, 1.9)], [0.0, 1.0], [0.06, 0.91]);
    // the line: up one side, over the one pump, down between the two, over the other. People have always taken it for spectacles
    let mut line = vec![p(5.9, 0.9, -3.4), p(5.7, 3.6, -3.9)];
    for s in [1.0f32, -1.0] {
        for i in 0..5 {
            let a = (96.0 - 48.0 * i as f32).to_radians();
            line.push(p(s * 2.42 + a.sin() * 2.36, 7.52 + a.cos() * 2.30, -3.86));
        }
    }
    line.extend([p(-5.7, 3.6, -3.9), p(-5.9, 0.9, -3.4)]);
    cord(k, &line, 0.29 * g, 5, Dab::Trim, &|_| HEAD);
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 5.9, 0.7, -3.3), Vec3::Y, 0.56 * g, 1.2 * g, 8, if s > 0.0 { Dab::Trim } else { Dab::Second }, Dab::Black, HEAD);
        // knobs, for whoever thinks they know better
        k.hub(p(s * 6.2, 7.4, 0.2), Vec3::X, 1.5 * g, 0.9 * g, 10, Dab::Second, Dab::Second, HEAD);
        k.plate(p(s * 6.7, 7.4, 0.2), Vec3::new(0.3, 2.2, 0.5) * g, rx(s * 30.0), Dab::ShellLight, HEAD);
        k.block(p(s * 3.6, 12.2, 0.0), Vec3::new(0.8, 1.6, 1.0) * g, Quat::IDENTITY, 0.2 * g, Dab::Second, HEAD);
    }
    k.rod(p(-3.9, 12.9, 0.0), p(3.9, 12.9, 0.0), 0.42 * g, Dab::Joint, HEAD);
    // the back: what drives them
    for x in [2.6f32, -2.6] {
        k.hub(p(x, 7.5, 3.2), Vec3::Z, 1.8 * g, 1.2 * g, 10, Dab::JointDark, Dab::Joint, HEAD);
    }
    k.slots(p(0.0, 3.2, 3.02), Vec3::X, Vec3::Y, 6.0 * g, 2.0 * g, 3, Dab::Black, HEAD);
    k.cone(p(0.0, 1.0, 0.2), p(0.0, -0.1, 0.2), 2.4 * g, 1.9 * g, 12, Dab::Second, Dab::Black, HEAD);
}

fn stand(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    // ---- five feet, so that she cannot be pulled over by somebody getting up too quickly
    let feet = [(5.8f32, -7.6f32), (-5.8, -7.6), (8.6, 2.8), (-8.6, 2.8), (0.0, 8.8)];
    for (i, (x, z)) in feet.into_iter().enumerate() {
        let (c, w) = if i < 2 { axle(k, x.signum(), TOE) } else { (p(x, 1.9, z), LEVEL) };
        castor(k, c, 4.6 * u, 1.9 * u, 1.3 * u, Dab::JointDark, w);
        let d = v3(x, 0.0, z).normalize();
        let (a, b) = (p(0.0, 5.6, 0.0) + d * 1.0 * u, v3(c.x, 4.9 * u, c.z) + d * 0.9 * u);
        strap(k, a, b, Vec3::Y, 2.0 * u, 1.5 * u, Dab::Shell, LEVEL);
        k.hub(v3(c.x, 5.0 * u, c.z), Vec3::Y, 1.15 * u, 1.2 * u, 8, Dab::Second, Dab::Second, LEVEL);
    }
    k.lathe(p(0.0, 0.0, 0.0), Quat::IDENTITY, &[(8.0, 1.5), (7.0, 1.7), (6.6, 2.6), (4.8, 2.9), (4.4, 2.2)].map(|(y, r)| (y * u, r * u)), 10, Dab::Shell, LEVEL);
    k.hub(p(0.0, 13.6, 0.0), Vec3::Y, 1.15 * u, 13.0 * u, 10, Dab::Joint, Dab::Joint, W::mix(B::Pelvis, B::Chest, 0.5));
    k.hub(p(0.0, 11.0, 0.0), Vec3::Y, 1.7 * u, 1.8 * u, 10, Dab::Second, Dab::Second, B_PELVIS);
    k.rod(p(1.2, 11.0, 0.0), p(4.0, 11.4, 0.0), 0.34 * u, Dab::Joint, B_PELVIS);
    k.ball(p(4.2, 11.4, 0.0), Vec3::splat(0.7 * u), Dab::Black, B_PELVIS);
    // ---- the cabinet
    let q = |y: f32, hw: f32, hd: f32, ch: f32| slice(y * u, hw * u, hd * u, hd * u, ch * u);
    if shell::open(&k.l) {
        cage(k, (5.1 * u, 3.4 * u, 3.4 * u), (20.2 * u, 36.8 * u), 0.5 * u, CHEST);
        k.hub(p(2.2, 27.0, 0.0), Vec3::Y, 2.0 * u, 8.0 * u, 10, Dab::Joint, Dab::JointDark, CHEST);
        cord(k, &[p(2.2, 31.0, 0.0), p(0.0, 33.6, -1.4), p(-2.6, 31.0, 0.4), p(-1.4, 27.4, 1.8), p(-3.0, 23.8, -0.4), p(0.4, 21.6, 0.0)], 0.5 * u, 5, Dab::Trim, &|_| CHEST);
        cord(k, &[p(-1.0, 36.0, 1.0), p(-3.4, 32.0, 1.6), p(-0.6, 29.0, -1.8), p(-3.2, 25.0, -1.2), p(-2.0, 21.4, 0.0)], 0.36 * u, 5, Dab::Wire, &|_| CHEST);
    }
    let top = q(37.4, 5.2, 3.4, 1.3);
    cased(k, CABINET, &[(0.0, top), (1.0, q(36.6, 6.2, 4.3, 1.5)), (18.6, q(21.0, 6.2, 4.3, 1.5)), (20.0, q(19.6, 4.8, 3.2, 1.2))], CHEST);
    k.lid_of(&top, 0.0, true, Dab::ShellLight, CHEST);
    k.lid_of(&q(19.6, 4.8, 3.2, 1.2), 0.0, false, Dab::ShellDark, CHEST);
    // ---- what does the work: a glass full of threads, held by two clips, red at one end and blue at the other
    let c = p(-3.5, 28.2, -5.9);
    k.turned(c, Quat::IDENTITY, &[(4.6 * u, 1.5 * u), (-4.6 * u, 1.5 * u)], 12, (FILTER.0 as f32, FILTER.1 as f32), FILTER.2 as f32, FILTER.3 as f32, 1.0, CHEST);
    for (s, d) in [(1.0f32, Dab::Trim), (-1.0, Dab::Wire)] {
        let from = k.b.v.len();
        k.cone(c + Vec3::Y * s * 5.5 * u, c + Vec3::Y * s * 4.4 * u, if s > 0.0 { 0.9 } else { 1.75 } * u, if s > 0.0 { 1.75 } else { 0.9 } * u, 10, Dab::Second, Dab::Second, CHEST);
        recut(k, from, Dab::Second, if d == Dab::Trim { 0 } else { 1 });
        k.block(c + v3(0.0, s * 2.6, 1.0) * u, Vec3::new(3.8, 1.1, 1.6) * u, Quat::IDENTITY, 0.25 * u, Dab::Second, CHEST);
    }
    // the line, from her to the glass, and from the glass to whoever it is
    cord(k, &[p(4.6, 37.2, -3.0), p(5.4, 34.4, -5.8), p(1.6, 34.8, -7.0), p(-2.8, 36.6, -6.8), p(-3.5, 34.0, -5.9)], 0.40 * u, 5, Dab::Trim, &|_| CHEST);
    cord(k, &[p(-3.5, 22.4, -5.9), p(-3.0, 18.2, -6.6), p(1.4, 16.2, -5.8), p(5.2, 18.6, -3.4), p(6.6, 24.0, -1.6), p(6.6, 31.0, -0.6)], 0.40 * u, 5, Dab::Trim, &|_| CHEST);
    // ---- a printer, and what it has to say about how somebody is
    k.block(p(2.6, 25.6, -4.7), Vec3::new(5.0, 2.8, 1.6) * u, Quat::IDENTITY, 0.35 * u, Dab::Second, CHEST);
    k.plate(p(2.6, 25.0, -5.54), Vec3::new(3.8, 0.4, 0.1) * u, Quat::IDENTITY, Dab::Black, CHEST);
    let f = W::one(B::FlapF);
    let strip: Vec<Vec3> = [(25.0f32, -5.5f32), (22.8, -6.4), (19.4, -6.7), (16.0, -6.3), (13.0, -6.7), (10.6, -7.8), (9.6, -9.6), (10.6, -10.8), (11.8, -9.8)].into_iter().take(if lost(k, 3, 1.4) { 5 } else { 9 }).map(|(y, z)| p(2.6, y, z)).collect();
    let n = strip.len() - 1;
    for i in 0..n {
        let v = |x: f32, t: usize| Vec2::new(TRACE.0 as f32 + 0.05 + x * 4.9, TRACE.1 as f32 + 0.05 + t as f32 / 8.0 * 19.9);
        let (a, b, w) = (strip[i], strip[i + 1], Vec3::X * 1.7 * u);
        k.flat([a + w, b + w, b - w, a - w], [v(0.0, i), v(0.0, i + 1), v(1.0, i + 1), v(1.0, i)], Vec3::NEG_Z + Vec3::Y * 0.2, if i < 1 { CHEST } else { f }, WHITE);
    }
    for (i, x) in [0.8f32, 2.6, 4.4].into_iter().enumerate() {
        k.hub(p(x, 29.6, -4.5), Vec3::Z, 0.75 * u, 0.7 * u, 8, if i == 1 { Dab::Trim } else { Dab::JointDark }, if i == 1 { Dab::Trim } else { Dab::Joint }, CHEST);
    }
    // ---- a pole at her back, a cross-bar, and a sack on either end of it
    for y in [23.0f32, 34.0] {
        k.block(p(0.0, y, 5.6), Vec3::new(2.2, 1.6, 3.4) * u, Quat::IDENTITY, 0.3 * u, Dab::Second, CHEST);
    }
    k.rod(p(0.0, 59.6, 7.0), p(0.0, 21.0, 7.0), 0.46 * u, Dab::Joint, CHEST);
    rail(k, &[p(-6.6, 60.6, 7.0), p(-6.6, 59.4, 7.0), p(6.6, 59.4, 7.0), p(6.6, 60.6, 7.0)], 0.34 * u, Dab::Joint, CHEST);
    for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
        if lost(k, 6 + i as i64, 2.4) {
            continue;
        }
        k.rod(p(s * 6.2, 59.4, 7.0), p(s * 6.2, 58.0, 7.0), 0.16 * u, Dab::Joint, CHEST);
        let c = p(s * 6.2, 53.8, 7.0);
        // (full at the bottom, and flat at the top)
        k.hull(c, Quat::IDENTITY, &[[4.2 * u, 1.9 * u, 0.25 * u, 0.0, 0.0], [2.4 * u, 2.4 * u, 0.55 * u, 0.0, 0.0], [-2.6 * u, 2.4 * u, 1.15 * u, 0.0, 0.0], [-3.8 * u, 1.7 * u, 0.7 * u, 0.0, 0.0]], 0.34, Dab::Own, &|_| CHEST);
        for z in [-1.0f32, 1.0] {
            pane(k, c + v3(0.0, -0.4 * u, z * 1.24 * u), Vec3::NEG_X * -z, Vec3::Y, (3.9 * u, 6.0 * u), SACKS[i], CHEST);
        }
        k.hub(c - Vec3::Y * 4.4 * u, Vec3::Y, 0.42 * u, 1.4 * u, 8, Dab::Second, Dab::Second, CHEST);
        cord(k, &[c - Vec3::Y * 5.0 * u, c + v3(-s * 0.4, -8.0, 0.6) * u, c + v3(-s * 2.0, -14.0, 0.8) * u, c + v3(-s * 3.4, -17.4, -1.4) * u, c + v3(-s * 3.2, -17.2, -4.4) * u], 0.24 * u, 5, if i == 0 { Dab::Trim } else { Dab::Own }, &|_| CHEST);
    }
    // a lamp on top of it all, that can be seen from the other end of the ward
    k.hub(p(0.0, 60.0, 7.0), Vec3::Y, 1.1 * u, 0.8 * u, 10, Dab::JointDark, Dab::JointDark, CHEST);
    if !lost(k, 9, 2.8) {
        k.dome(p(0.0, 60.4, 7.0), Vec3::new(1.0, 1.7, 1.0) * u, Quat::IDENTITY, 0.0, 1.0, 3, 8, Dab::Glow, CHEST);
    }
    // the lead she is fed by, wound up and hung on a hook
    for i in 0..3 {
        let r = 2.2 + 0.25 * i as f32;
        ring(k, p(0.0, 27.6, 8.0 + 0.5 * i as f32), Vec3::Z, r * u, 0.42 * u, 0.42 * u, 12, Dab::Rubber, CHEST);
    }
    let y = k.s.chin;
    if k.bare[0] {
        k.socket(p(0.0, 37.5, 0.2), Vec3::Y, 1.7 * u, CHEST);
    } else {
        k.bellows(v3(0.0, y + 0.6 * u, 0.2 * u), p(0.0, 37.0, 0.2), 1.6 * u, 0.3 * u, 2, &|t| W::mix(B::Neck, B::Chest, t));
    }
    shoulders(k, 6.0 * u, 1.5 * u, Dab::Second, CHEST);
}
const B_PELVIS: W = W([(B::Pelvis as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);

/// Her left arm is something to lay yours on: a board, a blue cushion, two straps that are never done up tightly, and a
/// rubber ball to hold.
fn rest(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, fi, _] = a.upper;
    k.knuckle(a.shoulder, Vec3::X, 1.25 * u, 2.6 * u, W::one(up));
    k.cone(a.shoulder - Vec3::Y * 1.2 * u, a.elbow, 0.95 * u, 0.80 * u, 8, Dab::Shell, Dab::Shell, W::one(up));
    k.hub(a.shoulder.lerp(a.elbow, 0.55), Vec3::Y, 1.15 * u, 1.4 * u, 8, Dab::Second, Dab::Second, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 1.05 * u, 2.4 * u, W::one(fo));
    let (e, w, wf) = (a.elbow, a.wrist, W::one(fo));
    let mid = (e + w) * 0.5 - Vec3::Y * 0.5 * u;
    let long = e.y - w.y;
    // (it hangs with the soft side forward, and is level when she holds it out)
    k.block(mid + Vec3::Z * 0.9 * u, Vec3::new(3.0 * u, long + 0.8 * u, 0.6 * u), Quat::IDENTITY, 0.2 * u, Dab::Joint, wf);
    k.block(mid - Vec3::Z * 0.2 * u, Vec3::new(3.6 * u, long + 1.2 * u, 1.7 * u), Quat::IDENTITY, 0.55 * u, Dab::Own, wf);
    for s in [1.0f32, -1.0] {
        k.block(mid + v3(s * 1.55, 0.0, -0.9) * u, Vec3::new(0.7 * u, long + 0.6 * u, 1.0 * u), Quat::IDENTITY, 0.25 * u, Dab::Own, wf);
    }
    for t in [0.26f32, 0.76] {
        let c = e.lerp(w, t);
        k.block(c - Vec3::Z * 0.2 * u, Vec3::new(4.1, 0.8, 2.6) * u, Quat::IDENTITY, 0.2 * u, Dab::ShellLight, wf);
        k.block(c + v3(side * 1.5, 0.0, -1.5) * u, Vec3::new(0.9, 1.0, 0.4) * u, Quat::IDENTITY, 0.1 * u, Dab::Joint, wf);
    }
    k.hub(w, Vec3::X, 0.8 * u, 1.8 * u, 8, Dab::JointDark, Dab::Joint, W::one(ha));
    k.rod(w, w - Vec3::Y * 1.8 * u, 0.35 * u, Dab::Joint, W::one(ha));
    k.ball(w - Vec3::Y * 3.0 * u, Vec3::splat(1.45 * u), Dab::Trim, W::one(fi));
}
/// And her right one is a hand, with no hard edges to it anywhere, and the line taped along it.
fn reach(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, fi, th] = a.upper;
    let fore = side * k.made();
    k.knuckle(a.shoulder, Vec3::X, 1.25 * u, 2.6 * u, W::one(up));
    k.cone(a.shoulder - Vec3::Y * 1.2 * u, a.elbow + Vec3::Y * 0.8 * u, 1.0 * u, 0.82 * u, 8, Dab::Shell, Dab::Shell, W::one(up));
    k.hub(a.shoulder.lerp(a.elbow, 0.55), Vec3::Y, 1.18 * u, 1.4 * u, 8, Dab::Second, Dab::Second, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 1.05 * u, 2.4 * u, W::one(fo));
    k.hull(a.elbow, Quat::IDENTITY, &[[-0.8 * u, 0.8 * u, 0.9 * u, 0.0, 0.0], [-1.8 * u, 1.15 * u, 1.3 * u, 0.0, 0.0], [-5.6 * u, 1.05 * u, 1.15 * u, 0.0, 0.0], [a.wrist.y - a.elbow.y + 0.6 * u, 0.75 * u, 0.85 * u, 0.0, 0.0]], 0.40, Dab::Shell, &|_| W::one(fo));
    k.hub(a.wrist + Vec3::Y * 0.2 * u, Vec3::Y, 0.95 * u, 0.8 * u, 10, Dab::Second, Dab::Second, W::one(ha));
    // the line: along the outside of it, under two bits of tape
    let o = |v: Vec3, z: f32| v + v3(side * 1.15, 0.0, z) * u;
    cord(k, &[o(a.shoulder, -0.8), o(a.shoulder.lerp(a.elbow, 0.5), -1.0), o(a.elbow, -1.5), o(a.elbow.lerp(a.wrist, 0.5), -0.6), o(a.wrist, -0.6), a.wrist + v3(side * 0.6, -1.8, -1.3 * fore) * u], 0.30 * u, 5, Dab::Trim, &move |t| if t < 0.38 { W::one(up) } else if t < 0.80 { W::one(fo) } else { W::one(ha) });
    for (c, w) in [(a.shoulder.lerp(a.elbow, 0.34), up), (a.elbow.lerp(a.wrist, 0.62), fo)] {
        k.block(o(c, -0.7) - Vec3::X * side * 0.2 * u, Vec3::new(0.7, 1.1, 1.8) * u, Quat::IDENTITY, 0.15 * u, Dab::ShellLight, W::one(w));
    }
    // three fingers and a thumb, fat ones, of the stuff that hot-water bottles are made of
    let g = a.hand / 4.4;
    let w = a.wrist;
    k.block(w - Vec3::Y * 1.0 * g, Vec3::new(1.35, 1.8, 2.3) * g, Quat::IDENTITY, 0.45 * g, Dab::Own, W::one(ha));
    for i in 0..3 {
        let z = (-0.76 + 0.76 * i as f32) * g * fore;
        let (mut y, mut x) = (w.y - 1.85 * g, w.x);
        for (j, l) in [0.95f32, 0.90].into_iter().enumerate() {
            let (l, lean) = (l * g * if i == 1 { 1.1 } else { 1.0 }, -side * [0.08, 0.36][j]);
            k.block(Vec3::new(x + lean * l * 0.5, y - l * 0.5, z), Vec3::new(0.72, l / g * 0.98, 0.70) * g, Quat::from_rotation_z(-lean), 0.22 * g, Dab::Own, W::one(fi));
            x += lean * l;
            y -= l;
        }
    }
    k.block(w + v3(-side * 0.35 * g, -1.5 * g, -1.35 * g * fore), Vec3::new(0.76, 1.5, 0.76) * g, rx(24.0 * fore), 0.24 * g, Dab::Own, W::one(th));
}

pub(super) fn kidney_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (mint, sea) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Enamel));
    let (black, white, red) = (Ink::new(Rgb::hex(0x24302E), Stuff::Enamel), Ink::new(Rgb::hex(0xF2F4EE), Stuff::Plastic), Ink::new(t.trim, Stuff::Enamel));
    let h = |a: i32, b: i32| crate::rng::hash01(q.seed ^ 0xD1A, &[a as i64, b as i64]);
    let blue = 0x3A74A8;
    match seat {
        Seat::Head => {
            round(c, q, HOUSING, 13, 0.2, &|s| {
                let i = if (18..=20).contains(&s.y) { sea } else { mint };
                if s.y == 17 || s.y == 21 { i.seam(0.6) } else if s.side == 2 && s.m == 0 && s.y < 17 { i.seam(0.4) } else { i }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, CABINET, 20, 0.3, &|s| {
                let (m, y) = (s.m, s.y);
                if (4..=6).contains(&y) { return if y == 5 { sea } else { sea.lit(0.6) } }
                match s.side {
                    0 => {
                        if within(m, y, (-12, 9, 13, 9)) {
                            // how warm it is, so that it shall not be felt going back in
                            return if line(m, y, (-12, 9, 13, 9)) < 0.3 { sea.lit(-1.0) } else if shell::written("37", m + 9, y - 11) { Ink::new(Rgb::hex(0x9AFFC0), Stuff::Lamp) } else { black };
                        }
                        if within(m, y, (-12, 34, 11, 3)) && (m + y) % 2 == 0 { return black }
                        mint
                    }
                    2 => {
                        if within(m, y, (-3, 11, 7, 7)) { return if (0..7).contains(&(m + 3)) && ((m + 3) / 2 == 1 || (y - 11) / 2 == 1) { red } else { white } }
                        if within(m, y, (-9, 28, 18, 6)) && y % 2 == 0 { return black }
                        mint.seam(line(m, y, (-12, 9, 24, 28)) + 0.1)
                    }
                    side => {
                        // on one side of her, held on with tape: somebody got well, and went to the sea
                        if side == 3 && within(m, y, (-6, 13, 12, 9)) {
                            let (x, z) = (m + 6, y - 13);
                            if x == 0 || z == 0 || x == 11 || z == 8 { return white }
                            if (x - 8) * (x - 8) + (z - 3) * (z - 3) < 4 { return Ink::new(Rgb::hex(0xF0C040), Stuff::Plastic) }
                            return Ink::new(Rgb::hex(if z < 5 { 0x9AD0E8 } else if z < 7 { 0x2E7AA8 } else { 0xE4CE90 }), Stuff::Plastic);
                        }
                        if side == 3 && within(m, y, (-2, 11, 4, 3)) { return Ink::new(Rgb::hex(0xD8C88A), Stuff::Plastic) }
                        if within(m, y, (-5, 27, 10, 8)) && y % 2 == 1 { return black }
                        mint
                    }
                }
            });
            field(c, q, FILTER, 0.0, true, &|x, y| {
                // hundreds of threads, each with a hole through it
                let up = y as f32 / 24.0;
                let col = Rgb::hex(0xC8303A).mix(Rgb::hex(0x7A1A28), up);
                if x % 12 == 3 || x % 12 == 4 { Ink::new(Rgb::hex(0xF4DEDC), Stuff::Glass) } else { Ink::new(col, Stuff::Plastic).lit(if (x + (y / 6)) % 2 == 0 { 0.9 } else { -0.7 }) }
            });
            field(c, q, TRACE, 0.0, true, &|x, y| {
                // the paper has squares on it, and over them goes the line
                let beat = (y % 10) as f32;
                let at = 4.5 + if beat == 4.0 { 3.6 } else if beat == 5.0 { -3.0 } else if beat == 8.0 { 1.2 } else { 0.0 };
                if (x as f32 - at).abs() < 0.55 || beat == 4.0 && x > 4 && x < 9 || beat == 5.0 && x < 5 && x > 0 { black } else if x % 3 == 0 || y % 3 == 0 { Ink::new(Rgb::hex(0xF0C4C0), Stuff::Plastic) } else { white }
            });
            for (n, s) in SACKS.into_iter().enumerate() {
                field(c, q, s, 0.0, true, &|x, y| {
                    let full = if n == 0 { 0x8E1820 } else { 0xD8E4C8 };
                    if x < 1 || x > 16 || y < 2 { return white }
                    if within(x, y, (3, 7, 12, 9)) {
                        return if y == 8 && x > 3 && x < 14 { Ink::new(Rgb::hex(if n == 0 { 0xB4242A } else { blue }), Stuff::Plastic) } else if n == 0 && (10..15).contains(&y) && shell::written("O", x - 7, y - 10) || n == 1 && y > 9 && y % 2 == 0 && x > 4 && x < 12 + (y % 3) { black } else { white };
                    }
                    if x > 14 && y > 5 && y % 4 == 0 { return black }
                    Ink::new(Rgb::hex(full), Stuff::Glass).lit(if h(x / 3, y / 4) < 0.2 { 0.6 } else { 0.0 } - y as f32 * 0.03)
                });
            }
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0xE2ECE4), Stuff::Glass);
            swatches(c, q, seat, 0, &[(0xB4242A, Stuff::Plastic), (blue, Stuff::Plastic)]);
        }
        Seat::ArmL | Seat::ArmR => {
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            // (a cushion on the one, and rubber on the other)
            let left = q.l.seat == Seat::ArmL;
            q.own(c, seat, Rgb::hex(if left { 0x4A86A8 } else { 0xC98A7E }), if left { Stuff::Cloth } else { Stuff::Plastic });
        }
        _ => {}
    }
}

/// Two pumps going round, and a line that goes up and down. It is the line one watches; she knows that, and keeps it as
/// even as she can.
pub(super) fn kidney_face(m: &Mask, st: &FaceState) -> Canvas {
    let t = m.tints();
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, t.shell.mix(Rgb::WHITE, 0.35).scale(if m.on { 1.0 } else { 0.84 }), 0.012);
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * 0.94 * awake(m, st);
    // how fast they go is how she feels: hardly at all when she is low, and anyhow when she is frightened
    let rate = match how { Feel::Afraid | Feel::Startled | Feel::Hurt => 7.0, Feel::Angry => 4.6, Feel::Sad | Feel::Weeping | Feel::Tired => 0.7, _ => 1.9 };
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (cx, cy) = (26.0 + side * 12.1, 18.6);
        let gone = st.ruined[i] > 0.35;
        let turn = if m.on && !gone { st.clock * rate * side + 0.6 } else { 0.4 + side };
        let shut = lid < 0.12;
        let sq = (st.squint[0] + st.squint[1]) * 0.5;
        disc(&mut c, (cx, cy), (11.0, 11.4), &mut |c, x, y, _| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let r = px.hypot(py);
            if r > 11.2 { return }
            // the housing, the line in it, and what presses on the line
            if r > 9.6 { c.set(x, y, t.second.scale(if px + py < 0.0 { 0.80 } else { 1.12 })); return }
            let mut col = if r > 7.6 { Rgb::hex(if m.on { 0xB4242A } else { 0x6A2A2C }).scale(if px + py < 0.0 { 0.86 } else { 1.12 }) } else { Rgb::hex(0xF4F6F0).scale(if m.on { 1.0 } else { 0.70 } - if r > 6.4 { 0.18 } else { 0.0 }) };
            for j in 0..2 {
                let a = turn + j as f32 * PI;
                let (rx, ry) = (px - a.sin() * 6.6, py + a.cos() * 6.6);
                let d = rx.hypot(ry);
                if d < 2.7 { col = t.joint.scale(if d > 1.9 { 0.50 } else if rx + ry < 0.0 { 1.12 } else { 0.84 }) }
            }
            let (qx, qy) = (px - g[0] * 3.0, py + g[1] * 3.0);
            let w = qx.hypot(qy);
            if gone { col = Rgb::hex(0x1A2020).lerp(col, 0.25) }
            else if w < 4.6 { col = if !m.on { Rgb::hex(0x4A5654) } else if w > 3.5 { Rgb::hex(0x2E6A5E) } else if w < 1.9 + 0.7 * st.pupil[i] { Rgb::hex(0x122420) } else { Rgb::hex(0x5FBFA4) } }
            if m.on && !gone && (qx + 1.6).hypot(qy + 1.7) < 1.1 { col = Rgb::WHITE }
            // a lid each, hinged at the top, so that nobody gets their fingers in it
            let top = -9.6 + 19.2 * (1.0 - lid.min(1.0)) - slant * side * px * 0.50 + slant.abs() * 1.8;
            let low = 9.6 - 8.6 * sq;
            let lie = if st.smile > 0.4 { px * px * 0.06 - 2.0 } else { 2.6 - px * px * 0.04 };
            if shut { col = if (py - lie).abs() < 0.9 { Rgb::hex(0x2E4A44) } else { t.shell.scale(0.94) } }
            else if py < top || py > low { let e = if py < top { top - py } else { py - low }; col = if e < 1.0 { t.shell.scale(0.42) } else { t.shell.scale(if py < top { 0.95 } else { 0.84 }) } }
            c.set(x, y, col);
        });
        if m.on && st.tears > 0.05 {
            let far = (4.0 + 14.0 * st.tears) as i32;
            for j in 0..far { c.over((cx + side * 4.0) as i32, cy as i32 + 10 + j, Rgb::hex(0x8AC8DC), 0.75); c.over((cx + side * 4.0) as i32 + 1, cy as i32 + 10 + j, Rgb::hex(0xDCF4FA), 0.55); }
            let y = cy as i32 + 10 + (st.clock * 11.0) as i32 % far;
            c.set((cx + side * 4.0) as i32, y, Rgb::WHITE);
            c.set((cx + side * 4.0) as i32 + 1, y, Rgb::WHITE);
        }
        disc(&mut c, (cx + side * 1.0, 33.0), (4.6, 2.4), &mut |c, x, y, d| c.over(x, y, Rgb::hex(0xE07A74), (0.18 + 0.6 * st.blush) * (1.0 - 0.6 * d) * if m.on { 1.0 } else { 0.3 }));
    }
    // ---- the glass
    let (x0, y0, w, h) = (9, 33, 34, 14);
    for y in y0 - 1..y0 + h + 1 { for x in x0 - 1..x0 + w + 1 { c.set(x, y, t.second.scale(0.55)); } }
    let back = Rgb::hex(0x0C1A16).lerp(Rgb::hex(0x123028), glow);
    for y in y0..y0 + h { for x in x0..x0 + w { c.set(x, y, if (x - x0) % 5 == 4 || (y - y0) % 5 == 4 { back.lerp(Rgb::hex(0x2A5A4A), 0.35 * glow) } else { back }); } }
    if m.on {
        let hue = match how { Feel::Hurt | Feel::Angry => Rgb::hex(0xFF7A5A), Feel::Afraid | Feel::Startled => Rgb::hex(0xFFE08A), _ => t.glow };
        let hue = back.lerp(hue, glow);
        let mut last = None;
        for x in x0 + 1..x0 + w - 1 {
            let u = (x as f32 + 0.5 - 26.0) / 16.0;
            let bend = -(st.smile + 0.14) * 5.2 * (u * u - 0.42);
            // a beat in the middle of it, and more of them the more there is to say
            let beat = |c: f32, a: f32| { let d = (x as f32 - c) / 1.4; a * if d.abs() < 1.0 { 1.0 - d.abs() } else if (1.0..2.4).contains(&d) { -0.45 } else { 0.0 } };
            let low = m.charge < 0.10;
            let mut v = if low { 0.0 } else { beat(26.0, 2.2) };
            if st.open > 0.06 { for j in 0..5 { v += beat(13.0 + j as f32 * 6.5, st.open * 6.0 * (0.5 + 0.5 * m.h(j, (st.clock * 9.0) as i64))) } }
            if st.teeth > 0.45 { v = if (x / 2) % 2 == 0 { 3.0 } else { -3.0 } * (1.0 - u.abs() * 0.4) }
            if how == Feel::Afraid { v += (x as f32 * 1.7 + st.clock * 9.0).sin() * 1.3 }
            let y = ((y0 + h / 2) as f32 - 0.5 + bend - v).round().clamp(y0 as f32, (y0 + h - 1) as f32) as i32;
            for py in last.map_or(y, |l: i32| l.min(y))..=last.map_or(y, |l: i32| l.max(y)) { lamp(&mut c, x, py, hue); }
            if y + 1 < y0 + h { lamp(&mut c, x, y + 1, hue.scale(0.82)); }
            last = Some(y);
        }
    }
    weathered(&mut c, m, st, false, &[((13.9, 18.6), (10.6, 10.6), luck(m, 0)), ((38.1, 18.6), (10.6, 10.6), luck(m, 1)), ((26.0, 40.0), (19.0, 8.0), 0.65)]);
    c
}

