//! Service machines that are up at night: a fruit machine, and a rack of candles (`droid/trade.rs` has the catalogue, and what
//! all of them are put together with).

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::trade::*;
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{Unwrap, V, W, WHITE};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------------------------------------ nickel

/// A cabinet as they were cast in the good years, on castors, because the police used to come.
pub(super) static BANDIT: Mould = Mould {
    torso: &[[0.0, 7.2, 5.0, 5.0], [0.8, 7.8, 5.7, 5.7], [12.0, 7.8, 5.7, 5.7], [12.8, 5.2, 4.2, 4.2], [16.6, 5.4, 4.4, 4.4], [17.4, 8.2, 6.3, 6.3], [20.0, 8.4, 6.5, 6.5]],
    arm: &[[0.0, 1.6, 1.9], [4.0, 1.0, 1.1], [16.0, 0.9, 1.0], [20.0, 1.2, 1.3]],
    leg: &[[0.0, 0.8, 0.8, 0.8, 6.4], [12.5, 0.8, 0.8, 0.8, 6.4], [24.0, 0.8, 0.8, 0.8, 6.4], [26.0, 0.8, 0.8, 0.8, 6.4]],
    head: [15.4, 20.0, 10.2], shoulder: 31.0, hip: 7.6, crotch: 4.0, knee: 2.0, ankle: 6.4, joint: 4.2, elbow: 11.8, wrist: 19.0, hand: 4.4, reach: 10.0, foot: [12.6, 3.0], neck: 1.8,
};
const CARCASS: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 14.0, side: 10.0 };
const PAYS: Cut = (50, 20, 13, 9);
const CHERRIES: Cut = (64, 20, 9, 14);
const ARCH: Cut = (0, 46, 26, 13);
const DOOR: Cut = (26, 46, 16, 13);
const COIN: Cut = (98, 47, 12, 12);

pub(super) fn nickel(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => reels(k), Seat::Torso => carcass(k), Seat::ArmL | Seat::ArmR => if k.made() < 0.0 { ashtray(k) } else { lever(k) }, _ => {} }
    polished(k, from, 0);
}

/// The round top of something with a flat front: half as wide as `hw`, half an oval from `y1` up, `hi` high, from `z0` in front
/// to `z1` behind, and a picture on the front of it.
fn tomb(k: &mut Kit, o: Vec3, (hw, y1, hi): (f32, f32, f32), (z0, z1): (f32, f32), n: usize, at: Cut, edge: Dab, w: W) {
    let arc = |i: usize| { let a = (i as f32 / n as f32 - 0.5) * PI; (a.sin() * hw, y1 + a.cos() * hi) };
    let uv = |x: f32, y: f32| Vec2::new(at.0 as f32 + (0.5 - x / hw * 0.49) * at.2 as f32, at.1 as f32 + (1.0 - (y - y1) / hi * 0.98).clamp(0.02, 0.98) * at.3 as f32);
    let p = |(x, y): (f32, f32), z: f32| o + v3(x, y, z);
    let d = k.dab(edge);
    let m = (0.0, y1);
    for i in 0..n {
        let (a, b) = (arc(i), arc(i + 1));
        k.flat([p(m, z0), p(a, z0), p(b, z0), p(m, z0)], [uv(m.0, m.1), uv(a.0, a.1), uv(b.0, b.1), uv(m.0, m.1)], Vec3::NEG_Z, w, WHITE);
        k.flat([p(m, z1), p(a, z1), p(b, z1), p(m, z1)], [d + Vec2::splat(3.0), d + Vec2::new(1.0, 1.0), d + Vec2::new(5.0, 1.0), d + Vec2::splat(3.0)], Vec3::Z, w, WHITE);
        k.flat([p(a, z0), p(b, z0), p(b, z1), p(a, z1)], [d + Vec2::new(1.0, 0.5), d + Vec2::new(1.0, 4.0), d + Vec2::new(5.0, 4.0), d + Vec2::new(5.0, 0.5)], v3((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5 - y1, 0.0), w, WHITE);
    }
}

fn reels(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let o = p(0.0, 0.0, 0.0);
    // ---- the box: red at the sides, and what is in front of it cast in one piece
    k.block(p(0.0, 4.5, 0.4), Vec3::new(9.4, 7.8, 6.0) * g, Quat::IDENTITY, 0.35 * g, Dab::Shell, HEAD);
    tomb(k, o, (4.7 * g, 8.2 * g, 3.3 * g), (-2.6 * g, 3.2 * g), 10, ARCH, Dab::Shell, HEAD);
    pane(k, p(0.0, 5.0, 3.43), Vec3::X, Vec3::Y, (8.0 * g, 6.4 * g), DOOR, HEAD);
    // chrome in three steps round the edge of it, as if it were a picture house
    for (r, z) in [(5.15f32, -2.75f32), (4.75, -3.05)] {
        let n = 10;
        let at = |j: usize| { let a = (j as f32 / n as f32 - 0.5) * PI; p(a.sin() * r, 8.2 + a.cos() * (r - 1.35), z) };
        for j in 0..n {
            let (a, b) = (at(j), at(j + 1));
            strap(k, a, b, (a + b) * 0.5 - p(0.0, 8.2, z), 0.9 * g, 0.62 * g, Dab::Joint, HEAD);
        }
        for s in [1.0f32, -1.0] {
            k.block(p(s * r, 4.6, z), Vec3::new(0.62, 7.6, 0.9) * g, Quat::IDENTITY, 0.12 * g, Dab::Joint, HEAD);
        }
    }
    // bulbs all along it, and by now one in three has gone
    for i in 0..9 {
        let a = (i as f32 / 8.0 - 0.5) * PI * 0.94;
        let c = p(a.sin() * 4.36, 8.25 + a.cos() * 3.02, -2.95);
        let on = i % 2 == 0 && !lost(k, 20 + i as i64, 0.9);
        k.hub(c, Vec3::Z, 0.42 * g, 0.5 * g, 8, Dab::JointDark, Dab::JointDark, HEAD);
        k.dome(c - Vec3::Z * 0.2 * g, Vec3::splat(0.36 * g), rx(-90.0), 0.0, 1.0, 2, 6, if on { Dab::Glow } else { Dab::SecondDark }, HEAD);
    }
    // ---- the glass, and what comes up behind it
    k.block(p(0.0, 4.6, -2.7), Vec3::new(8.9, 7.0, 0.6) * g, Quat::IDENTITY, 0.2 * g, Dab::Black, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.09);
    k.screen([e(4.05, 7.75), e(-4.05, 7.75), e(-4.05, 1.5), e(4.05, 1.5)], [0.0, 1.0], [0.115, 0.885]);
    k.rod(p(-4.4, 7.95, -3.1), p(4.4, 7.95, -3.1), 0.20 * g, Dab::Joint, HEAD);
    k.rod(p(-4.4, 1.3, -3.1), p(4.4, 1.3, -3.1), 0.20 * g, Dab::Joint, HEAD);
    for s in [1.0f32, -1.0] {
        // here is where it counts
        k.wedge(p(s * 4.3, 5.55, -3.2), Vec3::new(0.8, 0.9, 0.3) * g, rz(s * 90.0), Vec2::new(0.1, 1.0), Dab::Trim, HEAD);
        k.hub(p(s * 4.85, 2.2, 0.4), Vec3::X, 0.8 * g, 0.5 * g, 10, Dab::Joint, Dab::Joint, HEAD);
    }
    // ---- a coin on top, as large as a saucer, so that there is no mistaking what she is about
    if !lost(k, 40, 2.5) {
        let c = p(0.0, 13.1, -1.2);
        k.hub(c, Vec3::Z, 1.75 * g, 0.7 * g, 14, Dab::Joint, Dab::Joint, HEAD);
        ring(k, c, Vec3::Z, 1.75 * g, 0.24 * g, 0.86 * g, 14, Dab::Joint, HEAD);
        for z in [-1.0f32, 1.0] {
            pane(k, c + Vec3::Z * z * 0.37 * g, Vec3::NEG_X * -z, Vec3::Y, (2.4 * g, 2.4 * g), COIN, HEAD);
        }
        k.block(p(0.0, 11.5, -1.2), Vec3::new(2.2, 0.9, 1.1) * g, Quat::IDENTITY, 0.2 * g, Dab::Joint, HEAD);
    }
    // the turntable
    k.hull(o, Quat::IDENTITY, &[[0.9 * g, 4.4 * g, 2.8 * g, 0.0, 0.2 * g], [0.5 * g, 4.6 * g, 3.0 * g, 0.0, 0.2 * g], [0.2 * g, 3.4 * g, 2.6 * g, 0.0, 0.1 * g]], 0.3, Dab::JointDark, &|_| HEAD);
    k.hub(p(0.0, 0.0, 0.2), Vec3::Y, 2.0 * g, 0.7 * g, 12, Dab::Black, Dab::Black, HEAD);
}

fn carcass(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let q = |y: f32, hw: f32, hd: f32, ch: f32| slice(y * u, hw * u, hd * u, hd * u, ch * u);
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, TOE);
        castor(k, c, 4.4 * u, c.y, 1.4 * u, Dab::JointDark, w);
        castor(k, p(s * 6.4, 1.92, 5.3), 4.4 * u, 1.92 * u, 1.4 * u, Dab::JointDark, LEVEL);
    }
    // ---- a plinth to kick, and a stand with a waist to it, so that she is looked in the eye
    k.hull(Vec3::ZERO, Quat::IDENTITY, &[[7.8 * u, 6.0 * u, 4.8 * u, 0.0, 0.0], [7.0 * u, 8.0 * u, 6.1 * u, 0.0, 0.0], [6.4 * u, 8.4 * u, 6.5 * u, 0.0, 0.0], [4.8 * u, 8.4 * u, 6.5 * u, 0.0, 0.0], [4.2 * u, 7.9 * u, 6.0 * u, 0.0, 0.0]], 0.22, Dab::Black, &|_| CHEST);
    k.band(&q(5.7, 8.4, 6.5, 1.4), 0.16 * u, 0.7 * u, Dab::Joint, CHEST);
    k.hull(Vec3::ZERO, Quat::IDENTITY, &[[13.6 * u, 6.6 * u, 5.0 * u, 0.0, 0.0], [12.6 * u, 5.0 * u, 3.9 * u, 0.0, 0.0], [9.4 * u, 4.8 * u, 3.7 * u, 0.0, 0.0], [7.6 * u, 5.8 * u, 4.6 * u, 0.0, 0.0]], 0.22, Dab::Shell, &|_| CHEST);
    for (y, w, d) in [(12.4f32, 5.05f32, 3.95f32), (11.4, 4.95, 3.85), (10.4, 4.9, 3.8)] {
        k.band(&q(y, w, d, 0.85), 0.14 * u, 0.34 * u, Dab::Joint, CHEST);
    }
    // ---- the carcass, and what is in it: a bucket that is never quite full
    if shell::open(&k.l) {
        cage(k, (6.9 * u, 4.8 * u, 4.8 * u), (13.6 * u, 30.2 * u), 0.6 * u, CHEST);
        k.lathe(p(0.0, 0.0, 0.6), Quat::IDENTITY, &[(20.4, 4.2), (20.0, 4.0), (14.0, 2.8)].map(|(y, r)| (y * u, r * u)), 10, Dab::Bone, CHEST);
        k.hub(p(0.0, 20.0, 0.6), Vec3::Y, 3.9 * u, 0.6 * u, 10, Dab::Joint, Dab::Joint, CHEST);
        for (x, y, r, a) in [(-3.6f32, 25.0f32, 2.4f32, Vec3::Z), (0.6, 26.4, 2.8, Vec3::Z), (4.0, 24.6, 2.1, Vec3::Z)] {
            k.cog(p(x, y, -1.4), a, r * u, 0.8 * u, 10, Dab::JointDark, CHEST);
        }
        k.coil(p(-5.0, 28.6, 1.0), p(-5.0, 20.6, 1.0), 0.8 * u, 8.0, 0.24 * u, Dab::Bone, CHEST);
    }
    let top = q(30.8, 7.0, 4.9, 1.0);
    cased(k, CARCASS, &[(0.0, top), (0.8, q(30.0, 7.8, 5.7, 1.2)), (19.2, q(14.2, 7.8, 5.7, 1.2)), (20.0, q(13.4, 6.8, 4.9, 1.0))], CHEST);
    k.lid_of(&top, 0.0, true, Dab::JointDark, CHEST);
    k.lid_of(&q(13.4, 6.8, 4.9, 1.0), 0.0, false, Dab::ShellDark, CHEST);
    // fins at both corners, that go up like organ pipes
    for s in [1.0f32, -1.0] {
        for (i, (x, y)) in [(7.5f32, 30.6f32), (6.7, 29.6), (5.9, 28.6)].into_iter().enumerate() {
            k.hull(p(s * x, 0.0, -5.8 - 0.12 * i as f32), Quat::IDENTITY, &[[y * u, 0.18 * u, 0.24 * u, 0.0, 0.3 * u], [(y - 0.9) * u, 0.34 * u, 0.62 * u, 0.0, 0.0], [(14.6 + 0.5 * i as f32) * u, 0.34 * u, 0.62 * u, 0.0, 0.0], [(13.8 + 0.5 * i as f32) * u, 0.18 * u, 0.24 * u, 0.0, 0.3 * u]], 0.3, Dab::Joint, &|_| CHEST);
        }
    }
    // ---- what she pays, and for what
    k.block(p(0.0, 23.6, -5.8), Vec3::new(9.8, 5.6, 0.8) * u, Quat::IDENTITY, 0.25 * u, Dab::Joint, CHEST);
    pane(k, p(0.0, 23.6, -6.24), Vec3::NEG_X, Vec3::Y, (8.9 * u, 4.8 * u), PAYS, CHEST);
    // where it goes in, and a button for when it sticks
    k.hub(p(-3.2, 28.2, -5.8), Vec3::Z, 1.2 * u, 0.8 * u, 10, Dab::Joint, Dab::Joint, CHEST);
    k.plate(p(-3.2, 28.2, -6.24), Vec3::new(0.34, 1.6, 0.1) * u, Quat::IDENTITY, Dab::Black, CHEST);
    for (x, d) in [(0.4f32, Dab::Trim), (3.0, Dab::Glow)] {
        k.hub(p(x, 28.2, -5.9), Vec3::Z, 0.85 * u, 0.8 * u, 8, Dab::JointDark, d, CHEST);
        k.hub(p(x, 28.2, -6.3), Vec3::Z, 0.62 * u, 0.4 * u, 8, d, d, CHEST);
    }
    // ---- where it comes out: a cup, polished by hands, with a little left in it that was somebody's
    k.block(p(0.0, 19.2, -5.7), Vec3::new(7.4, 2.4, 0.9) * u, Quat::IDENTITY, 0.3 * u, Dab::Joint, CHEST);
    k.block(p(0.0, 19.0, -6.1), Vec3::new(4.6, 1.5, 0.4) * u, Quat::IDENTITY, 0.15 * u, Dab::Black, CHEST);
    k.hull(p(0.0, 15.0, -6.9), Quat::IDENTITY, &[[2.6 * u, 4.6 * u, 2.6 * u, 0.0, -0.4 * u], [2.2 * u, 4.8 * u, 2.8 * u, 0.0, -0.4 * u], [-0.4 * u, 4.0 * u, 2.0 * u, 0.0, 0.0], [-1.8 * u, 2.4 * u, 1.0 * u, 0.0, 0.6 * u]], 0.34, Dab::Joint, &|_| CHEST);
    k.hull(p(0.0, 17.64, -7.3), Quat::IDENTITY, &[[0.0, 4.2 * u, 2.2 * u, 0.0, 0.0], [-0.1 * u, 4.2 * u, 2.2 * u, 0.0, 0.0]], 0.34, Dab::Black, &|_| CHEST);
    let n = if lost(k, 50, 1.0) { 2 } else { 7 };
    for i in 0..n {
        let (a, b, t) = (k.r.f32() - 0.5, k.r.f32() - 0.5, k.r.f32());
        k.hub(p(a * 5.6, 17.8 + 0.13 * i as f32, -7.3 + b * 2.4), v3(a * 0.7, 1.0, b * 0.8), 0.85 * u, 0.26 * u, 8, Dab::Trim, if t < 0.5 { Dab::Trim } else { Dab::Joint }, CHEST);
    }
    // ---- cherries down either side of her, and a door at the back with a good lock
    for s in [1.0f32, -1.0] {
        pane(k, p(s * 7.85, 22.0, 0.0), Vec3::NEG_Z * s, Vec3::Y, (8.2 * u, 12.8 * u), CHERRIES, CHEST);
    }
    k.hub(p(4.6, 22.0, 5.8), Vec3::Z, 0.9 * u, 0.6 * u, 8, Dab::Joint, Dab::Black, CHEST);
    let y = k.s.chin;
    k.cone(p(0.0, 31.2, 0.2), p(0.0, 30.4, 0.2), 2.6 * u, 3.6 * u, 12, Dab::Joint, Dab::Joint, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 31.1, 0.2), Vec3::Y, 1.9 * u, CHEST);
    } else {
        k.hub(v3(0.0, (y + 31.0 * u) * 0.5 + 0.2 * u, 0.2 * u), Vec3::Y, 1.6 * u, y - 30.6 * u + 0.8 * u, 12, Dab::JointDark, Dab::JointDark, W::one(B::Neck));
    }
    shoulders(k, 7.7 * u, 1.9 * u, Dab::Trim, CHEST);
}

/// The one everybody knows about: a drum with a ratchet in it, a bar as thick as a thumb, and a red ball that has been held
/// by more people than most hands have.
fn lever(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, fi, _] = a.upper;
    let x = Vec3::X * side;
    let c = a.shoulder;
    k.hub(c, x, 2.3 * u, 1.5 * u, 14, Dab::Joint, Dab::Joint, W::one(up));
    k.hub(c + x * 0.85 * u, x, 1.6 * u, 0.7 * u, 12, Dab::Trim, Dab::Trim, W::one(up));
    k.hub(c + x * 1.3 * u, x, 0.7 * u, 0.6 * u, 8, Dab::Joint, Dab::Joint, W::one(up));
    k.cog(c - x * 0.95 * u, x, 2.4 * u, 0.5 * u, 12, Dab::JointDark, W::one(up));
    let o = x * 0.5 * u;
    k.cone(c + o - Vec3::Y * 1.2 * u, a.elbow + o, 0.95 * u, 0.70 * u, 10, Dab::Joint, Dab::Joint, W::one(up));
    k.knuckle(a.elbow + o * 0.6, Vec3::X, 1.0 * u, 2.3 * u, W::one(fo));
    k.cone(a.elbow + o - Vec3::Y * 0.8 * u, a.wrist, 0.68 * u, 0.58 * u, 10, Dab::Joint, Dab::Joint, W::one(fo));
    k.collar(a.wrist + Vec3::Y * 0.5 * u, Vec3::Y, 0.95 * u, 0.6 * u, Dab::Joint, W::one(ha));
    let g = a.hand / 4.4;
    k.ball(a.wrist - Vec3::Y * 1.9 * g, Vec3::splat(2.05 * g), Dab::Shell, W::one(ha));
    k.hub(a.wrist - Vec3::Y * 3.95 * g, Vec3::Y, 0.5 * g, 0.4 * g, 8, Dab::Joint, Dab::Joint, W::one(ha));
    // two claws that come out of it, when there is something to be picked up
    for z in [-1.0f32, 1.0] {
        cord(k, &[a.wrist + v3(0.0, -1.2, z * 1.95) * g, a.wrist + v3(0.0, -2.8, z * 2.45) * g, a.wrist + v3(0.0, -4.2, z * 1.9) * g, a.wrist + v3(0.0, -4.9, z * 0.9) * g], 0.26 * g, 5, Dab::Joint, &|_| W::one(fi));
    }
}
/// And the other one, that is not an arm at all. It is for your glass, and what you are smoking.
fn ashtray(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, ..] = a.upper;
    let x = Vec3::X * side;
    k.hub(a.shoulder, x, 1.8 * u, 1.3 * u, 12, Dab::Joint, Dab::Joint, W::one(up));
    k.hub(a.shoulder + x * 0.75 * u, x, 1.0 * u, 0.5 * u, 8, Dab::Trim, Dab::Trim, W::one(up));
    k.rod(a.shoulder - Vec3::Y * 1.0 * u, a.elbow, 0.55 * u, Dab::Joint, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 0.95 * u, 2.1 * u, W::one(fo));
    k.rod(a.elbow, a.wrist, 0.50 * u, Dab::Joint, W::one(fo));
    let (w, h) = (a.wrist - Vec3::Y * 0.6 * u, W::one(ha));
    let c = w + x * 0.8 * u;
    k.cone(w + Vec3::Y * 0.8 * u, w - Vec3::Y * 0.2 * u, 0.7 * u, 1.3 * u, 10, Dab::Joint, Dab::Joint, h);
    k.lathe(c, Quat::IDENTITY, &[(0.2, 3.1), (0.0, 3.3), (-0.5, 3.2), (-0.8, 2.4)].map(|(y, r)| (y * u, r * u)), 14, Dab::Joint, h);
    // a glass with something in it, and a saucer with what is left of an evening
    k.lathe(c + v3(0.0, 0.2, -1.5) * u, Quat::IDENTITY, &[(2.6, 1.0), (0.0, 0.8)].map(|(y, r)| (y * u, r * u)), 8, Dab::Own, h);
    k.hub(c + v3(0.0, 2.84, -1.5) * u, Vec3::Y, 0.86 * u, 0.1 * u, 8, Dab::Rust, Dab::Rust, h);
    hoop(k, c + v3(0.0, 2.9, -1.5) * u, Vec3::Y, &[(0.0, 1.02 * u), (-0.3 * u, 1.02 * u), (-0.3 * u, 0.86 * u), (0.0, 0.86 * u)], 8, Dab::Own, h);
    k.hub(c + v3(0.0, 0.4, 1.4) * u, Vec3::Y, 1.35 * u, 0.6 * u, 10, Dab::Black, Dab::JointDark, h);
    k.rod(c + v3(0.2, 0.9, 1.1) * u, c + v3(1.5, 1.2, 1.9) * u, 0.18 * u, Dab::Second, h);
    k.rod(c + v3(1.4, 1.18, 1.84) * u, c + v3(1.7, 1.25, 2.02) * u, 0.2 * u, Dab::Glow, h);
}

/// What can come up on the middle one. Nine by nine: `.` nothing, `1` its colour, `2` lighter, `3` darker, `g` green.
fn comes_up(how: Feel) -> (&'static [&'static [u8; 11]; 11], u32) {
    const CHERRY: [&[u8; 11]; 11] = [b"......ggg..", b".....g.gg..", b"....g..g...", b"...g...g...", b"..11..g....", b".1211..11..", b".1111.1211.", b"..113.1111.", b"...3..1113.", b".......13..", b"..........."];
    const SEVEN: [&[u8; 11]; 11] = [b"...........", b".111111111.", b".122222221.", b".111111221.", b".....1221..", b"....1221...", b"...1221....", b"...1221....", b"...1221....", b"...1111....", b"..........."];
    const HEART: [&[u8; 11]; 11] = [b"...........", b"..11...11..", b".1221.1111.", b".1221111111", b".1111111111", b".111111111.", b"..11111113.", b"...111113..", b"....1113...", b".....13....", b"..........."];
    const LEMON: [&[u8; 11]; 11] = [b"...........", b"......11...", b"...11111...", b"..1222111..", b".122111111.", b".121111113.", b".111111133.", b"..1111133..", b"...11133...", b"...1.......", b"..........."];
    const DROP: [&[u8; 11]; 11] = [b".....1.....", b".....1.....", b"....111....", b"....111....", b"...12111...", b"..1221111..", b"..1211113..", b"..1111113..", b"...11133...", b"....113....", b"..........."];
    const SKULL: [&[u8; 11]; 11] = [b"...11111...", b"..1222221..", b".122222221.", b".1.33233.1.", b".1.33233.1.", b".122232221.", b"..1222221..", b"...12121...", b"...13131...", b"...11111...", b"..........."];
    const BELL: [&[u8; 11]; 11] = [b".....1.....", b"....121....", b"...12111...", b"...12111...", b"..1211111..", b"..1211113..", b"..1211113..", b".121111133.", b".111111133.", b"....333....", b"...........",];
    const FLAME: [&[u8; 11]; 11] = [b".....1.....", b"....11.....", b"....111..1.", b"..1.111.11.", b".11.1111111", b".1111221111", b".1112222111", b".1112222211", b"..11222211.", b"...112211..", b"..........."];
    const CROSS: [&[u8; 11]; 11] = [b"...........", b".11.....11.", b".111...111.", b"..111.111..", b"...11111...", b"....111....", b"...11111...", b"..111.111..", b".111...111.", b".11.....11.", b"..........."];
    const BAR: [&[u8; 11]; 11] = [b"...........", b"...........", b"11111111111", b"13333333331", b"13223233231", b"13233323231", b"13223233231", b"13333333331", b"11111111111", b"...........", b"..........."];
    match how {
        Feel::Calm => (&CHERRY, 0xC8242C), Feel::Glad => (&SEVEN, 0xD8261E), Feel::Fond => (&HEART, 0xD83A50), Feel::Sad => (&LEMON, 0xE0C030), Feel::Weeping => (&DROP, 0x3A8AC8),
        Feel::Afraid => (&SKULL, 0x8A8478), Feel::Startled => (&BELL, 0xD8A42A), Feel::Angry => (&FLAME, 0xE05A1E), Feel::Hurt => (&CROSS, 0x2A2A2E), Feel::Tired => (&BAR, 0x8A8E96),
    }
}

pub(super) fn nickel_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (red, cream, gold) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Enamel), Ink::new(t.trim, Stuff::Enamel));
    let black = Ink::new(Rgb::hex(0x1E1A1C), Stuff::Enamel);
    match seat {
        Seat::Head => {
            field(c, q, ARCH, 0.1, true, &|x, y| {
                // a sun coming up, with her name across it
                let (dx, dy) = (x as f32 - 25.5, 27.0 - y as f32);
                let a = dy.atan2(dx);
                if (8..15).contains(&(y - 7)) && within(x, y, (12, 15, 28, 8)) {
                    if shell::written("NICKEL", x - 14, y - 17) { return cream }
                    return black;
                }
                if dx.hypot(dy) < 9.0 { gold } else if (a * 12.0).sin() > 0.0 { gold.lit(0.4) } else { red }
            });
            field(c, q, DOOR, 0.2, true, &|x, y| {
                let e = line(x, y, (2, 2, 28, 22));
                if shell::written("NO", x - 12, y - 7) || shell::written("CREDIT", x - 4, y - 14) { cream } else { black.lit(1.6).seam(e + 0.1) }
            });
            field(c, q, COIN, 0.2, true, &|x, y| {
                let (dx, dy) = (x as f32 - 11.5, y as f32 - 11.5);
                let r = dx.hypot(dy);
                let base = Rgb::hex(0xA8AEB4);
                let five = |x: i32, y: i32| (0..15).contains(&(x)) && shell::written("5", x / 3, y / 3);
                if five(x - 7, y - 5) { Ink::new(base.scale(0.42), Stuff::Enamel) } else if r > 9.6 && (dy.atan2(dx) * 8.0).sin() > 0.0 { Ink::new(base.scale(0.70), Stuff::Enamel) } else { Ink::new(base, Stuff::Enamel).lit(if dx + dy < 0.0 { 1.0 } else { -0.4 }) }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, CARCASS, 20, 0.3, &|s| {
                match s.side {
                    // cream enamel between the fins, and black behind the cup
                    0 => if s.m.abs() > 8 { red } else if s.y > 24 && s.y < 39 { if (s.m + 40) % 4 == 0 { black.lit(1.6) } else { black } } else { cream },
                    2 => { let d = line(s.m, s.y, (-10, 5, 20, 30)); if shell::written("CASH", s.m + 7, s.y - 12) || shell::written("ONLY", s.m + 7, s.y - 19) { cream } else { black.lit(1.4).seam(d + 0.1) } }
                    _ => red,
                }
            });
            field(c, q, PAYS, 0.1, true, &|x, y| {
                // three of anything, and what it is worth; the bottom line has been scratched out
                let row = y / 4;
                let (ry, col) = (y % 4, [0xC8242C, 0xD8A42A, 0x3A8A4A, 0x2A2A2E][(row % 4) as usize]);
                if y > 16 || ry == 3 { return cream.lit(-0.5) }
                for i in 0..3 { if (0..3).contains(&(x - 2 - i * 4)) { return if (x - 2 - i * 4 == 0 || x - 2 - i * 4 == 2) && ry == 2 { cream } else { Ink::new(Rgb::hex(col), Stuff::Enamel) } } }
                let pays = ["500", "50", "18", "2"][(row % 4) as usize];
                if ry < 3 && x > 15 && (x - 16) < pays.len() as i32 * 3 && (x - 16) % 3 != 2 { return if row == 3 && q.l.grade < 5 { cream.lit(-1.0) } else { black } }
                cream
            });
            field(c, q, CHERRIES, 0.2, true, &|x, y| {
                let e = line(x, y, (1, 1, 16, 26));
                let (px, py) = ((x - 1) * 11 / 16, (y - 6) * 11 / 16);
                let (g, _) = comes_up(Feel::Calm);
                if (0..11).contains(&px) && (0..11).contains(&py) {
                    match g[py as usize][px as usize] { b'1' => return Ink::new(Rgb::hex(0xE0302C), Stuff::Enamel), b'2' => return cream, b'3' => return Ink::new(Rgb::hex(0x7A1A1E), Stuff::Enamel), b'g' => return Ink::new(Rgb::hex(0x4A9A4A), Stuff::Enamel), _ => {} }
                }
                if e < 0.3 { gold } else { red.lit(-1.2) }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::ArmL | Seat::ArmR => {
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0xB8CCD0), Stuff::Glass);
        }
        _ => {}
    }
    tones(c, q, seat, 0, 0xB4BCC6);
}

/// Three reels. The two outer ones have nothing on them but eyes, and stop at whichever is true; what the middle one comes to
/// rest on she has no say in. Under them are the lamps that light when something is worth keeping. HOLD, they say.
pub(super) fn nickel_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x141214));
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * awake(m, st);
    let strip = Rgb::hex(0xF2E8CE);
    let (y0, h) = (7, 32);
    // the light behind them, and how a drum turns away from it above and below
    let shade = |y: i32| { let v = ((y - y0) as f32 + 0.5) / h as f32 * 2.0 - 1.0; (1.0 - 0.55 * v.abs().powi(3)) * if m.on { 0.42 + 0.58 * glow } else { 0.40 } };
    let put = |c: &mut Canvas, x: i32, y: i32, col: Rgb| if m.on && glow > 0.3 && col.lum() > 0.6 { let k = col.scale(shade(y)); c.set(x, y, k) } else { c.set(x, y, col.scale(shade(y))) };
    let spin = m.on && matches!(how, Feel::Afraid | Feel::Startled);
    for r in 0..3 {
        let x0 = 1 + r * 17;
        for y in y0..y0 + h { for x in x0..x0 + 16 {
            let edge = x == x0 || x == x0 + 15;
            put(&mut c, x, y, if edge { strip.scale(0.72) } else { strip });
        } }
    }
    let gone = m.age() > 3.2;
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        // ---- an eye, drawn by a sign painter
        let (cx, cy) = (26.0 + side * 17.0, 22.8 - 1.0 * st.brow[i]);
        // (when nobody is in they have stopped between two of them)
        let slip = if m.on { 0.0 } else { 7.0 + 3.0 * side };
        let blur = spin && i == 1;
        let shut = lid < 0.12;
        let sq = (st.squint[0] + st.squint[1]) * 0.5;
        for y in y0..y0 + h { for x in (cx - 8.0) as i32..(cx + 8.0) as i32 {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy - slip);
            if st.ruined[i] > 0.35 || gone && i == (m.seed % 2) as usize { if m.h(x as i64 / 2, y as i64 / 3) < 0.6 { put(&mut c, x, y, Rgb::hex(0x2A2422)) } continue; }
            if !m.on {
                // half of one, and half of a lemon
                let e = (px / 7.0).powi(2) + (py / 5.4).powi(2);
                if e < 1.0 { put(&mut c, x, y, if e > 0.72 { Rgb::hex(0x2A2226) } else { Rgb::hex(0xCFC6B4) }) }
                if (px / 6.0).powi(2) + ((py + 15.0) / 5.0).powi(2) < 1.0 { put(&mut c, x, y, Rgb::hex(0xC8AC3A)) }
                continue;
            }
            let top = -6.2 + 12.4 * (1.0 - lid.min(1.0)) - slant * side * px * 0.62 + slant.abs() * 1.9 - (lid - 1.0).max(0.0) * 3.0;
            let low = 6.2 - 5.6 * sq;
            let e = (px / 7.3).powi(2) + (py / 6.6).powi(2);
            let ink = Rgb::hex(0x241C22);
            if shut {
                let lie = if st.smile > 0.4 { px * px * 0.085 - 2.0 } else { 2.0 - px * px * 0.05 };
                if (py - lie).abs() < 1.1 && px.abs() < 7.0 || (py - lie - 2.0).abs() < 1.0 && (px.abs() - 4.0).abs() < 0.8 { put(&mut c, x, y, ink) }
                continue;
            }
            if e < 1.0 && py > top && py < low {
                let (qx, qy) = (px - g[0] * 2.4, py + g[1] * 2.4);
                let w = qx.hypot(qy);
                let col = if e > 0.80 || py < top + 1.3 { ink } else if w < 1.7 + 0.8 * st.pupil[i] { Rgb::hex(0x141016) } else if w < 4.1 { if w > 3.3 { Rgb::hex(0x1E4A6E) } else { Rgb::hex(0x3E8AC0) } } else { Rgb::hex(0xFDFBF4) };
                put(&mut c, x, y, if (qx + 1.5).hypot(qy + 1.6) < 1.0 { Rgb::WHITE } else { col });
            } else if (py - top.max(-6.9 * (1.0 - (px / 7.9).powi(2)).max(0.0).sqrt())).abs() < 1.3 && px.abs() < 7.6 || e < 1.24 && e >= 1.0 && py > 0.0 && py < low + 1.0 && px.abs() < 5.0 { put(&mut c, x, y, ink) }
            if blur && (x + (st.clock * 40.0) as i32) % 3 == 0 { put(&mut c, x, y, strip.scale(0.84)) }
        } }
        if m.on && st.tears > 0.05 {
            for j in 0..(3.0 + 9.0 * st.tears) as i32 { let y = cy as i32 + 7 + j; if y < y0 + h { c.set((cx + side * 3.0) as i32, y, Rgb::hex(0x5AAAD8)); c.set((cx + side * 3.0) as i32 + 1, y, Rgb::hex(0xA8DCF4)) } }
        }
    }
    // ---- and what has come up
    let draw = |c: &mut Canvas, how: Feel, cy: i32, fade: f32| {
        let (rows, col) = comes_up(how);
        let col = Rgb::hex(col);
        for dy in 0..14 { for dx in 0..14 {
            let ch = rows[(dy * 11 / 14) as usize][(dx * 11 / 14) as usize];
            let p = match ch { b'1' => col, b'2' => col.mix(Rgb::WHITE, 0.62), b'3' => col.scale(0.52), b'g' => Rgb::hex(0x3A8A44), _ => continue };
            let (x, y) = (19 + dx, cy - 7 + dy);
            if (y0..y0 + h).contains(&y) { put(c, x, y, p.lerp(strip, fade)) }
        } }
    };
    if spin {
        // it has not come to rest, and will not while this goes on
        for y in y0..y0 + h { for x in 19..33 { if (y + (st.clock * 60.0) as i32 + (x / 5) * 3).rem_euclid(9) < 4 { put(&mut c, x, y, [Rgb::hex(0xD87A7A), Rgb::hex(0xE0CC84), Rgb::hex(0x8AB08A)][((y / 9 + x / 6) % 3) as usize].lerp(strip, 0.3)) } } }
        if how == Feel::Afraid { draw(&mut c, how, 23 + ((st.clock * 23.0).sin() * 2.0) as i32, 0.0) }
    } else {
        let nudge = if m.on { (st.open * 4.0 * (st.clock * 13.0).sin()) as i32 } else { 8 };
        let next = [Feel::Tired, Feel::Startled, Feel::Glad, Feel::Sad][(m.seed % 4) as usize];
        draw(&mut c, if m.on { how } else { Feel::Calm }, 23 + nudge, 0.0);
        draw(&mut c, next, 23 + nudge - 17, 0.35);
        draw(&mut c, Feel::Fond, 23 + nudge + 17, 0.35);
    }
    // the line it is all about
    for x in 1..51 { if x % 17 != 0 { c.over(x, 23, Rgb::hex(0xB0202A), if x % 2 == 0 { 0.30 } else { 0.16 }) } }
    for r in 0..4 { for y in y0 - 1..y0 + h + 1 { c.set(r * 17, y, Rgb::hex(0x2A2628)); } }
    // ---- which of them is worth keeping
    let keep = if !m.on { [false; 3] } else { match how { Feel::Sad | Feel::Weeping | Feel::Fond => [false, true, false], Feel::Glad => [true; 3], Feel::Hurt | Feel::Afraid | Feel::Startled => { let n = (st.clock * 6.0) as i32 % 3; [n == 0, n == 1, n == 2] } Feel::Tired => [false; 3], _ => [st.open > 0.35, false, st.open > 0.15] } };
    for (r, on) in keep.into_iter().enumerate() {
        let x0 = 1 + r as i32 * 17;
        for y in 40..46 { for x in x0..x0 + 16 {
            let word = shell::written("HOLD", x - x0, y - 40);
            let edge = y == 45;
            if on && glow > 0.1 { if edge { c.set(x, y, Rgb::hex(0x7A5A1E)) } else if word { c.set(x, y, Rgb::hex(0x5A2A10)) } else { lamp(&mut c, x, y, Rgb::hex(0x4A3010).lerp(Rgb::hex(0xFFD24A), glow)) } } else { c.set(x, y, if word { Rgb::hex(0xA89468) } else { Rgb::hex(0x4A3A24) }) }
        } }
    }
    if m.age() > 1.9 { visage::crack(&mut c, m, (3.0, 9.0 + 12.0 * m.h(5, 1)), (30.0 + 18.0 * m.h(5, 2), 36.0), 70, 0.85) }
    weathered(&mut c, m, st, false, &[((9.0, 23.0), (8.0, 14.0), luck(m, 0)), ((43.0, 23.0), (8.0, 14.0), luck(m, 1)), ((26.0, 23.0), (8.0, 12.0), 0.75)]);
    c
}

// ------------------------------------------------------------------------------------------------ wick

/// A skirt of iron with a post in it, a tray before and a stair of lights behind.
pub(super) static STAIR: Mould = Mould {
    torso: &[[0.0, 3.4, 3.0, 3.0], [2.0, 4.6, 4.0, 4.0], [6.6, 7.6, 11.4, 6.0], [8.6, 7.6, 11.4, 9.0], [9.4, 3.4, 3.4, 6.0], [12.0, 3.4, 3.4, 3.4], [17.0, 8.6, 8.6, 8.6], [20.0, 11.2, 11.2, 11.2]],
    arm: &[[0.0, 1.1, 1.2], [10.0, 0.9, 1.0], [20.0, 0.8, 0.9]],
    leg: &[[0.0, 0.8, 0.8, 0.8, 7.0], [12.5, 0.8, 0.8, 0.8, 7.0], [24.0, 0.8, 0.8, 0.8, 5.6], [26.0, 0.8, 0.8, 0.8, 5.6]],
    head: [12.0, 22.5, 12.0], shoulder: 29.5, hip: 5.0, crotch: 2.0, knee: 1.9, ankle: 4.4, joint: 2.6, elbow: 11.6, wrist: 19.4, hand: 4.6, reach: 7.4, foot: [13.0, 3.0], neck: 1.5,
};
/// Twelve arches, five texels to each; what is written on the box; and eight panes of smoked glass.
const TRACERY: Cut = (0, 20, 60, 20);
const ALMS: Cut = (62, 20, 9, 8);
const LEADS: Cut = (0, 46, 52, 13);

pub(super) fn wick(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => lantern(k), Seat::Torso => stair(k), Seat::ArmL | Seat::ArmR => if k.made() < 0.0 { snuffer(k) } else { taper(k) }, _ => {} }
    polished(k, from, 1);
}

/// A flame, `h` high: eight sides, pale in the middle and red at the tip of it. (Its picture is the first of the spare ones.)
fn flame(k: &mut Kit, c: Vec3, h: f32, w: W) {
    let at = spare(k.seat, 0);
    let v = |x: f32, y: f32| Vec2::new(at.0 as f32 + 0.5 + x * 7.0, at.1 as f32 + 0.3 + y * 7.4);
    let r = h * 0.24;
    let ring = |j: usize| { let a = (j as f32 + 0.5) / 4.0 * TAU; v3(a.sin() * r, h * 0.34, a.cos() * r) };
    for j in 0..4 {
        let (a, b) = (c + ring(j), c + ring(j + 1));
        let out = (ring(j) + ring(j + 1)) * v3(1.0, 0.0, 1.0);
        let (t, f) = (c + Vec3::Y * h, c);
        k.flat([t, a, b, t], [v(0.5, 0.0), v(0.2, 0.62), v(0.8, 0.62), v(0.5, 0.0)], out + Vec3::Y * r, w, WHITE);
        k.flat([f, a, b, f], [v(0.5, 1.0), v(0.2, 0.62), v(0.8, 0.62), v(0.5, 1.0)], out - Vec3::Y * r, w, WHITE);
    }
}
/// A candle, its foot at `c`: `r` thick and `h` high, with what has run down it, and a wick; and a light on it, or none.
fn candle(k: &mut Kit, c: Vec3, r: f32, h: f32, lit: bool, w: W) {
    k.cone(c + Vec3::Y * h, c, r * 0.94, r, 7, Dab::Second, if lit { Dab::ShellLight } else { Dab::SecondDark }, w);
    if r > 0.4 * k.k {
        let a = k.r.f32() * TAU;
        let d = v3(a.sin(), 0.0, a.cos()) * r * 0.9;
        k.wedge(c + d + Vec3::Y * h * 0.70, Vec3::new(r * 0.6, h * 0.62, r * 0.5), Quat::from_rotation_y(a), Vec2::new(0.6, 0.8), Dab::Second, w);
    }
    let t = c + Vec3::Y * h;
    k.plate(t + Vec3::Y * r * 0.4, Vec3::new(r * 0.22, r * 0.8, r * 0.22), rz(8.0), Dab::Black, w);
    if lit {
        flame(k, t + Vec3::Y * r * 0.45, (r * 2.6).max(1.5 * k.k), w);
    }
}
/// What has run over an edge and gone hard there: so many of them along a line, and none like the next.
fn drips(k: &mut Kit, a: Vec3, b: Vec3, n: usize, long: f32, out: Vec3, w: W) {
    for i in 0..n {
        let (t, h) = ((i as f32 + 0.2 + 0.6 * k.r.f32()) / n as f32, long * (0.35 + 0.65 * k.r.f32()));
        let r = 0.36 * k.k * (0.7 + 0.5 * k.r.f32());
        k.wedge(a.lerp(b, t) - Vec3::Y * h * 0.5 + out * r * 0.5, Vec3::new(r * 1.8, h, r * 1.3), facing(Vec3::Y, out), Vec2::new(0.5, 0.6), Dab::Second, w);
    }
}

/// A lantern with somebody in it. The glass was clear once. Round it stand the lights that people have asked it to look after.
fn lantern(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let o = p(0.0, 0.0, 0.0);
    // ---- the lantern
    k.hull(o, Quat::IDENTITY, &[[1.5 * g, 3.5 * g, 3.4 * g, 0.0, 0.0], [1.1 * g, 4.0 * g, 3.8 * g, 0.0, 0.0], [0.6 * g, 4.0 * g, 3.8 * g, 0.0, 0.0], [0.1 * g, 2.6 * g, 2.6 * g, 0.0, 0.0]], 0.58, Dab::Shell, &|_| HEAD);
    k.hub(p(0.0, 0.0, 0.2), Vec3::Y, 1.8 * g, 0.7 * g, 10, Dab::Black, Dab::Black, HEAD);
    k.turned(o, ry(22.5), &[(8.9 * g, 3.45 * g), (1.3 * g, 3.45 * g)], 8, (LEADS.0 as f32, LEADS.1 as f32), LEADS.2 as f32, LEADS.3 as f32, 1.0, HEAD);
    if shell::open(&k.l) {
        k.hub(p(0.0, 5.0, 0.0), Vec3::Y, 3.1 * g, 7.4 * g, 8, Dab::Black, Dab::Black, HEAD);
    }
    k.hull(o, Quat::IDENTITY, &[[11.6 * g, 0.5 * g, 0.5 * g, 0.0, 0.0], [10.6 * g, 1.5 * g, 1.5 * g, 0.0, 0.0], [9.1 * g, 4.3 * g, 4.1 * g, 0.0, 0.0], [8.7 * g, 4.2 * g, 4.0 * g, 0.0, 0.0], [8.6 * g, 3.2 * g, 3.1 * g, 0.0, 0.0]], 0.58, Dab::Shell, &|_| HEAD);
    k.lathe(o, Quat::IDENTITY, &[(12.9, 0.1), (12.4, 0.5), (12.0, 0.45), (11.5, 0.8)].map(|(y, r)| (y * g, r * g)), 8, Dab::Joint, HEAD);
    // the pane in front, pointed at the top as windows are that one is meant to look at from the other side
    k.block(p(0.0, 5.0, -3.2), Vec3::new(5.6, 7.7, 0.7) * g, Quat::IDENTITY, 0.2 * g, Dab::Shell, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.62);
    let f = FACE as f32;
    let m = |x: f32, y: f32| V { p: e(x, y), uv: Vec2::new((0.5 - x / 6.9) * f, (8.6 - y) / 7.1 * f), w: HEAD, c: WHITE };
    let pts = [(2.4f32, 1.6f32), (2.4, 6.4), (1.75, 7.6), (0.0, 8.5), (-1.75, 7.6), (-2.4, 6.4), (-2.4, 1.6)];
    let c = (0.0f32, 4.6f32);
    for v in pts.windows(2) {
        k.f.quad(m(c.0, c.1), m(v[1].0, v[1].1), m(v[0].0, v[0].1), m(c.0, c.1));
    }
    k.f.quad(m(c.0, c.1), m(pts[0].0, pts[0].1), m(pts[6].0, pts[6].1), m(c.0, c.1));
    for v in pts.windows(2) {
        strap(k, e(v[0].0, v[0].1) - Vec3::Z * 0.1 * g, e(v[1].0, v[1].1) - Vec3::Z * 0.1 * g, Vec3::NEG_Z, 0.36 * g, 0.4 * g, Dab::Shell, HEAD);
    }
    k.rod(e(2.6, 1.5), e(-2.6, 1.5), 0.26 * g, Dab::Shell, HEAD);
    // ---- the ring behind it, and nine lights on that
    let (cy, r, z) = (5.4f32, 5.7f32, 1.9f32);
    let on = |a: f32| p(a.sin() * r, cy + a.cos() * r, z);
    let n = 12;
    for i in 0..n {
        let t = |i: usize| (i as f32 / n as f32 - 0.5) * 4.1;
        let (a, b) = (on(t(i)), on(t(i + 1)));
        strap(k, a, b, (a + b) * 0.5 - p(0.0, cy, z), 0.8 * g, 0.26 * g, Dab::Shell, HEAD);
    }
    for i in 0..9 {
        let a = (i as f32 / 8.0 - 0.5) * 3.9;
        let c = on(a);
        if i % 2 == 0 {
            k.rod(c, p(a.sin() * 2.9, cy + a.cos() * 3.0, z), 0.13 * g, Dab::Shell, HEAD);
        }
        k.cone(c + Vec3::Y * 0.36 * g, c, 0.86 * g, 0.40 * g, 8, Dab::Joint, Dab::Joint, HEAD);
        let (h, lit) = (0.9 + 1.7 * k.r.f32(), !matches!(i, 2 | 7) && !lost(k, 30 + i as i64, 0.6));
        let h = if lit { h } else { h * 0.5 };
        if lost(k, 50 + i as i64, 2.4) {
            continue;
        }
        candle(k, c + Vec3::Y * 0.30 * g, 0.46 * g, h * g, lit, HEAD);
        drips(k, c + v3(0.7, 0.32, -0.5) * g, c + v3(-0.7, 0.32, -0.5) * g, 2, 1.5 * g, Vec3::NEG_Z, HEAD);
    }
}

fn stair(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, SHIN);
        wheel(k, c, s, c.y, 1.5 * u, Hub::Cap, (Dab::Rubber, Dab::Shell, Dab::Joint), w);
        // two little brooms, for the ash
        let (c, w) = axle(k, s, TOE);
        k.hub(v3(c.x, 2.2 * u, c.z), Vec3::Y, 1.1 * u, 0.8 * u, 8, Dab::Shell, Dab::Shell, w);
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            k.wedge(v3(c.x, 1.1 * u, c.z) + v3(a.sin(), 0.0, a.cos()) * 1.2 * u, Vec3::new(0.6, 2.0, 0.4) * u, Quat::from_rotation_y(a) * rx(-22.0), Vec2::new(1.5, 1.2), Dab::Own, w);
        }
        wheel(k, p(s * 5.0, 1.4, 7.0), s, 1.4 * u, 1.2 * u, Hub::Cap, (Dab::Rubber, Dab::Shell, Dab::Joint), LEVEL);
    }
    // ---- the skirt, pierced, with what is left of a fire inside
    let bell = [(14.8f32, 2.4f32), (13.2, 3.6), (11.2, 5.4), (7.4, 8.6), (3.0, 11.2), (1.2, 11.2)].map(|(y, r)| (y * u, r * u));
    k.turned(Vec3::ZERO, ry(15.0), &bell, 12, (TRACERY.0 as f32, TRACERY.1 as f32), TRACERY.2 as f32, TRACERY.3 as f32, 1.0, CHEST);
    if shell::open(&k.l) {
        // rusted through: there are the ribs it was riveted to, and in the middle of them, on a grate, what it was all about
        k.hub(p(0.0, 2.3, 0.0), Vec3::Y, 10.5 * u, 0.7 * u, 12, Dab::Black, Dab::Black, CHEST);
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let at = |(y, r): (f32, f32)| v3(a.sin() * r, y, a.cos() * r) * u;
            let rib = [(13.4f32, 3.1f32), (11.2, 5.0), (7.4, 8.15), (2.6, 10.8)];
            for v in rib.windows(2) {
                strap(k, at(v[0]), at(v[1]), v3(a.sin(), 0.5, a.cos()), 0.62 * u, 0.5 * u, Dab::JointDark, CHEST);
            }
        }
        ring(k, p(0.0, 7.4, 0.0), Vec3::Y, 8.1 * u, 0.4 * u, 0.6 * u, 12, Dab::JointDark, CHEST);
        k.dome(p(0.0, 2.6, 0.0), Vec3::new(8.4, 2.8, 8.4) * u, Quat::IDENTITY, 0.0, 1.0, 3, 12, Dab::Rust, CHEST);
        for i in 0..14 {
            // (what has not quite gone out, and what has)
            let (a, r, large) = (i as f32 * 2.4, 1.6 + 5.2 * k.r.f32(), 0.8 + 0.5 * k.r.f32());
            let d = if i % 3 == 0 { Dab::Glow } else { Dab::Black };
            k.block(p(a.sin() * r, 5.2 - r * 0.22, a.cos() * r), Vec3::new(1.9, 1.3, 1.5) * u * large, ry(a * 50.0) * rx(16.0), 0.3 * u, d, CHEST);
        }
    } else {
        k.lathe(Vec3::ZERO, ry(15.0), &[(13.6, 2.6), (3.2, 10.4), (1.0, 10.6)].map(|(y, r)| (y * u, r * u)), 12, Dab::Black, CHEST);
    }
    for (y, r, h) in [(1.7f32, 11.35f32, 1.3f32), (3.3, 11.2, 0.5), (11.4, 5.35, 0.8)] {
        ring(k, p(0.0, y, 0.0), Vec3::Y, r * u, 0.5 * u, h * u, 12, Dab::Shell, CHEST);
    }
    // ---- a post, twisted while it was hot, and scrolls either side of it
    let post = 9;
    for i in 0..post {
        let y = 14.0 + 13.0 * i as f32 / post as f32;
        k.plate(p(0.0, y + 0.75, 0.2), Vec3::new(2.3, 1.6, 2.3) * u, ry(i as f32 * 17.0), Dab::Shell, CHEST);
    }
    k.rod(p(-5.2, 27.0, 0.0), p(5.2, 27.0, 0.0), 0.75 * u, Dab::Shell, CHEST);
    for s in [1.0f32, -1.0] {
        cord(k, &[p(s * 1.0, 15.0, 0.2), p(s * 3.6, 16.4, 0.2), p(s * 4.0, 19.8, 0.2), p(s * 1.7, 21.6, 0.2), p(s * 1.4, 24.0, 0.2), p(s * 3.8, 25.4, 0.2), p(s * 4.6, 26.6, 0.2)], 0.38 * u, 5, Dab::Shell, &|_| CHEST);
        k.ball(p(s * 3.6, 17.9, 0.2), Vec3::splat(0.62 * u), Dab::Shell, CHEST);
    }
    // ---- the box. One coin, one light; and it opens for nobody it has not met
    k.block(p(0.0, 23.2, -2.9), Vec3::new(6.6, 5.4, 3.8) * u, Quat::IDENTITY, 0.35 * u, Dab::Shell, CHEST);
    pane(k, p(0.0, 23.0, -4.84), Vec3::NEG_X, Vec3::Y, (5.4 * u, 4.4 * u), ALMS, CHEST);
    k.block(p(0.0, 26.0, -3.0), Vec3::new(3.4, 0.5, 1.1) * u, Quat::IDENTITY, 0.12 * u, Dab::Joint, CHEST);
    k.plate(p(0.0, 26.28, -3.0), Vec3::new(2.4, 0.08, 0.36) * u, Quat::IDENTITY, Dab::Black, CHEST);
    // ---- a tray of sand in front, for those that are only thin
    let (cz, r, y) = (-3.6f32, 8.4f32, 17.0f32);
    let rim = |i: usize, q: f32| { let a = (i as f32 / 10.0 - 0.5) * PI; p(a.sin() * r * q, 0.0, cz - a.cos() * r * 0.94 * q) };
    let sand = k.dab(Dab::Own);
    for i in 0..10 {
        let (a, b) = (rim(i, 1.0), rim(i + 1, 1.0));
        let up = |v: Vec3, h: f32| v + Vec3::Y * h * u;
        let out = (a + b) * 0.5 - p(0.0, 0.0, cz);
        strap(k, up(a, y + 0.3), up(b, y + 0.3), out, 2.0 * u, 0.5 * u, Dab::Shell, CHEST);
        let m = p(0.0, y + 0.6, cz);
        let t = |v: Vec3| sand + Vec2::new(3.4 + v.x / (r * u) * 3.2, 3.4 + (v.z / u - cz) / r * 3.2);
        k.flat([m, up(a, y + 0.6), up(b, y + 0.6), m], [t(m), t(a), t(b), t(m)], Vec3::Y, CHEST, WHITE);
        let d = k.dab(Dab::ShellDark);
        k.flat([p(0.0, y - 0.8, cz), up(a * v3(0.94, 1.0, 1.0), y - 0.6), up(b * v3(0.94, 1.0, 1.0), y - 0.6), p(0.0, y - 0.8, cz)], [d, d + Vec2::splat(3.0), d + Vec2::new(5.0, 3.0), d], Vec3::NEG_Y, CHEST, WHITE);
        if i % 3 != 2 {
            drips(k, up(a, y - 0.5), up(b, y - 0.5), 2, 2.4 * u, out.normalize_or(Vec3::NEG_Z), CHEST);
        }
    }
    strap(k, p(r, y + 0.3, cz), p(-r, y + 0.3, cz), Vec3::Z, 2.0 * u, 0.5 * u, Dab::Shell, CHEST);
    for s in [1.0f32, -1.0] {
        cord(k, &[p(s * 1.0, 13.6, -1.4), p(s * 2.6, 13.2, -5.0), p(s * 3.6, 14.4, -8.4), p(s * 3.8, 16.2, -9.6)], 0.40 * u, 5, Dab::Shell, &|_| CHEST);
    }
    for i in 0..11 {
        let (a, q) = ((i as f32 / 10.0 - 0.5) * 2.7, if i % 2 == 0 { 0.80 } else { 0.50 });
        let c = p(a.sin() * r * q, y + 0.5, cz - a.cos() * r * 0.94 * q - 0.2);
        let (h, lit) = (1.2 + k.r.f32() * if (3..=7).contains(&i) { 1.8 } else { 5.0 }, !matches!(i, 1 | 4 | 8) && !lost(k, 70 + i as i64, 0.8));
        let from = k.b.v.len();
        candle(k, c, 0.34 * u, if lit { h } else { h * 0.45 } * u, lit, CHEST);
        // (nobody sets one quite straight)
        let lean = rz(9.0 * (k.r.f32() - 0.5)) * rx(9.0 * (k.r.f32() - 0.5));
        turn(k, from, c, lean);
    }
    // ---- and the stair behind, a light on every step of it, in a glass
    for (l, (y, r, n)) in [(17.6f32, 7.0f32, 6usize), (21.4, 9.4, 8)].into_iter().enumerate() {
        let at = |t: f32| { let a = (t - 0.5) * 2.7; p(a.sin() * r, y, a.cos() * r * 0.86 + 0.8) };
        let m = n * 2;
        for i in 0..m {
            let (a, b) = (at(i as f32 / m as f32), at((i + 1) as f32 / m as f32));
            strap(k, a, b, Vec3::Y, 2.5 * u, 0.4 * u, Dab::Shell, CHEST);
            let out = ((a + b) * v3(0.5, 0.0, 0.5)).normalize_or(Vec3::Z);
            strap(k, a + out * 1.2 * u + Vec3::Y * 0.4 * u, b + out * 1.2 * u + Vec3::Y * 0.4 * u, out, 1.0 * u, 0.22 * u, Dab::Shell, CHEST);
            if i % 2 == 1 {
                drips(k, a + out * 1.3 * u, b + out * 1.3 * u, 1, 3.0 * u, out, CHEST);
            }
        }
        for i in 0..n {
            let c = at((i as f32 + 0.5) / n as f32) + Vec3::Y * 0.2 * u;
            if lost(k, 90 + (l * 10 + i) as i64, 2.0) {
                continue;
            }
            let from = k.b.v.len();
            k.lathe(c, Quat::IDENTITY, &[(1.9, 1.0), (1.2, 0.95), (0.0, 0.72)].map(|(y, r)| (y * u, r * u)), 8, Dab::Trim, CHEST);
            // red, mostly; a blue one is for somebody at sea
            let lit = (i * 7 + l * 3) % 5 != 1 && !lost(k, 110 + (l * 10 + i) as i64, 0.6);
            recut(k, from, Dab::Trim, if !lit { 4 } else if (i + l) % 4 == 2 { 3 } else { 2 });
            k.hub(c + Vec3::Y * 1.86 * u, Vec3::Y, 0.84 * u, 0.12 * u, 8, Dab::Second, if lit { Dab::Second } else { Dab::SecondDark }, CHEST);
            if lit {
                flame(k, c + Vec3::Y * 1.9 * u, 1.5 * u, CHEST);
            }
        }
        for t in [0.12f32, 0.5, 0.88] {
            let c = at(t);
            cord(k, &[c - Vec3::Y * 0.2 * u, c * v3(0.86, 1.0, 0.86) - Vec3::Y * 3.0 * u, v3(c.x * 0.34, 13.6 * u, c.z * 0.40)], 0.36 * u, 5, Dab::Shell, &|_| CHEST);
        }
    }
    // what it has with it for tomorrow, in a tin at its back
    k.hub(p(0.0, 13.6, 5.4), v3(0.0, 1.0, 0.18), 1.6 * u, 6.4 * u, 8, Dab::Joint, Dab::Black, CHEST);
    for i in 0..5 {
        let (a, y) = (i as f32 * 1.25, 18.6 + 0.8 * k.r.f32());
        k.rod(p(a.sin() * 0.7, y, 6.2 + a.cos() * 0.7), p(a.sin() * 0.7, 14.0, 5.5 + a.cos() * 0.7), 0.36 * u, Dab::Second, CHEST);
    }
    let y = k.s.chin;
    k.cone(p(0.0, 29.0, 0.2), p(0.0, 26.6, 0.2), 1.5 * u, 2.2 * u, 10, Dab::Shell, Dab::Shell, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 29.0, 0.2), Vec3::Y, 1.6 * u, CHEST);
    } else {
        k.hub(v3(0.0, (y + 29.0 * u) * 0.5, 0.2 * u), Vec3::Y, 1.25 * u, y - 28.4 * u + 0.8 * u, 10, Dab::Shell, Dab::Shell, W::one(B::Neck));
    }
    shoulders(k, 5.2 * u, 1.3 * u, Dab::Joint, CHEST);
}

/// Iron, no thicker than it has to be, down to the wrist.
fn poker(k: &mut Kit) {
    let a = k.arm();
    let u = k.k;
    let [_, up, fo, ha, ..] = a.upper;
    k.ball(a.shoulder, Vec3::splat(1.35 * u), Dab::Shell, W::one(up));
    k.hub(a.shoulder, Vec3::X, 0.8 * u, 3.0 * u, 8, Dab::Joint, Dab::Joint, W::one(up));
    k.cone(a.shoulder, a.elbow, 0.70 * u, 0.55 * u, 6, Dab::Shell, Dab::Shell, W::one(up));
    k.collar(a.shoulder.lerp(a.elbow, 0.5), Vec3::Y, 0.95 * u, 0.7 * u, Dab::Joint, W::one(up));
    k.hub(a.elbow, Vec3::X, 1.0 * u, 1.9 * u, 8, Dab::Shell, Dab::Joint, W::one(fo));
    k.cone(a.elbow, a.wrist, 0.58 * u, 0.48 * u, 6, Dab::Shell, Dab::Shell, W::one(fo));
    // (a hand would only get burnt)
    k.collar(a.wrist + Vec3::Y * 0.6 * u, Vec3::Y, 0.85 * u, 0.7 * u, Dab::Joint, W::one(ha));
    drips(k, a.elbow + v3(0.5, 0.6, -0.6) * u, a.elbow + v3(-0.5, 0.6, -0.6) * u, 2, 2.6 * u, Vec3::NEG_Z, W::one(fo));
}
/// The right one gives.
fn taper(k: &mut Kit) {
    poker(k);
    let a = k.arm();
    let (u, g) = (k.k, a.hand / 4.6);
    let [_, _, _, ha, fi, th] = a.upper;
    let (w, h) = (a.wrist, W::one(ha));
    // a dish with a ring to it, and in the dish the one that all the others are lit from
    cord(k, &[w + Vec3::Y * 0.2 * u, w + v3(0.0, -1.6, 0.3) * g, w + v3(0.0, -2.6, -0.8) * g, w + v3(0.0, -2.5, -2.4) * g], 0.42 * g, 5, Dab::Shell, &|_| h);
    let c = w + v3(0.0, -2.4, -3.6) * g;
    k.lathe(c, Quat::IDENTITY, &[(0.5, 1.9), (0.3, 2.0), (-0.1, 1.2), (-0.3, 0.8)].map(|(y, r)| (y * g, r * g)), 10, Dab::Joint, h);
    candle(k, c + Vec3::Y * 0.1 * g, 0.52 * g, 3.6 * g, true, h);
    drips(k, c + v3(1.4, 0.4, -1.0) * g, c + v3(-1.4, 0.4, -1.0) * g, 3, 1.4 * g, Vec3::NEG_Z, h);
    ring(k, w + v3(0.0, -2.9, 0.6) * g, Vec3::X, 0.9 * g, 0.3 * g, 0.4 * g, 8, Dab::Joint, W::one(fi));
    k.plate(w + v3(0.0, -1.1, -0.7) * g, Vec3::new(0.7, 1.1, 0.3) * g, rx(20.0), Dab::Joint, W::one(th));
}
/// The left one takes away.
fn snuffer(k: &mut Kit) {
    poker(k);
    let a = k.arm();
    let (u, g) = (k.k, a.hand / 4.6);
    let [_, _, _, ha, fi, _] = a.upper;
    let (w, h, f) = (a.wrist, W::one(ha), W::one(fi));
    cord(k, &[w + Vec3::Y * 0.2 * u, w + v3(0.0, -1.4, 0.0) * g, w + v3(0.0, -2.2, -1.0) * g, w + v3(0.0, -1.8, -2.4) * g, w + v3(0.0, -2.4, -3.2) * g], 0.34 * g, 5, Dab::Joint, &|_| h);
    let c = w + v3(0.0, -2.5, -3.2) * g;
    k.hub(c, Vec3::X, 0.45 * g, 1.0 * g, 8, Dab::Joint, Dab::Joint, h);
    // a little bell without a clapper: what it rings for is nothing
    k.lathe(c - Vec3::Y * 0.2 * g, Quat::IDENTITY, &[(0.0, 0.3), (-0.5, 0.7), (-1.8, 1.0), (-2.6, 1.6)].map(|(y, r)| (y * g, r * g)), 10, Dab::Joint, f);
    k.hub(c - Vec3::Y * 2.84 * g, Vec3::Y, 1.45 * g, 0.06 * g, 10, Dab::Black, Dab::Black, f);
}

pub(super) fn wick_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let iron = Ink::new(t.shell, Stuff::Enamel);
    let fire = |k: f32| Ink::new(Rgb::hex(0x7A2410).lerp(Rgb::hex(0xFFB84E), k.clamp(0.0, 1.0)), Stuff::Lamp);
    let h = |a: i32, b: i32| crate::rng::hash01(q.seed ^ 0xF1A, &[a as i64, b as i64]);
    let out = shell::age(q.l) > 3.6;
    match seat {
        Seat::Head => {
            field(c, q, LEADS, 0.2, false, &|x, y| {
                // smoked glass in lead, a little light coming through the lower half of it
                let m = x % 13 - 6;
                if y < 3 || y > 22 || m.abs() > 4 { return iron }
                let lead = (m + y).rem_euclid(8) == 0 || (m - y).rem_euclid(8) == 0;
                if lead { iron.lit(0.6) } else { Ink::new(Rgb::hex(0x2A201C).mix(Rgb::hex(0x8A4418), ((y - 8) as f32 / 26.0).clamp(0.0, 0.6)), Stuff::Glass) }
            });
        }
        Seat::Torso => {
            field(c, q, TRACERY, 0.5, false, &|x, y| {
                // an arch in every side of it, a round light over that, and behind them it is still warm
                let cell = (x % 10) as f32 - 4.5;
                let hole = |i: f32| if out { iron.lit(-2.6) } else { fire(i) };
                if y < 11 || y > 35 { return iron }
                let eye = (cell / 1.7).hypot((y as f32 - 15.5) / 1.8);
                if eye < 1.0 { return hole(0.35) }
                let top = 20.0 + cell.abs().powf(1.7) * 0.9;
                let bar = cell.abs() < 0.6 && y > 24;
                if cell.abs() < 3.4 && (y as f32) > top && y < 34 { if bar { iron } else { hole(0.18 + 0.82 * ((y - 20) as f32 / 14.0) * (0.72 + 0.4 * h(x / 2, y / 3))) } }
                else if eye < 1.7 || cell.abs() < 4.4 && (y as f32) > top - 1.6 && y < 35 { iron.lit(1.1) }
                else { iron }
            });
            field(c, q, ALMS, 0.2, true, &|x, y| {
                let cream = Ink::new(Rgb::hex(0xE4D8B6), Stuff::Enamel);
                if shell::written("ONE", x - 3, y - 2) || shell::written("EACH", x - 1, y - 9) { cream } else if line(x, y, (0, 0, 18, 16)) < 0.3 { Ink::new(Rgb::hex(0x9A7A3A), Stuff::Enamel) } else { iron.lit(-0.8) }
            });
        }
        _ => {}
    }
    q.dabs(c, seat, Stuff::Enamel, t.trim);
    q.own(c, seat, Rgb::hex(0xC2AC7E), Stuff::Cloth);
    // a flame, from the tip of it down to where it is blue
    field(c, q, spare(seat, 0), 0.0, true, &|x, y| {
        let mid = 1.0 - ((x as f32 - 7.5) / 8.0).abs();
        let col = match y { 0..=2 => 0xE85A1E, 3..=5 => 0xFF9A34, 6..=8 => if mid > 0.5 { 0xFFE9A8 } else { 0xFFC858 }, 9..=11 => 0xFFF4D0, 12 | 13 => 0xFFC060, _ => 0x5A74C8 };
        Ink::new(Rgb::hex(col), Stuff::Lamp)
    });
    tones(c, q, seat, 1, 0x9C7A3C);
    if seat == Seat::Torso {
        // glasses: nearest the flame one sees the light in them, and at the foot of them only the colour
        for (i, (low, high)) in [(0x8E1420u32, 0xFF6A3Cu32), (0x1C3A86, 0x6AA4F0)].into_iter().enumerate() {
            field(c, q, spare(seat, 2 + i as i32), 0.0, true, &|_, y| Ink::new(Rgb::hex(low).lerp(Rgb::hex(high), (y as f32 / 3.4).min(1.0).powf(1.4)), Stuff::Lamp));
        }
        swatches(c, q, seat, 4, &[(0x4A1E20, Stuff::Glass)]);
    }
}

/// A window that nobody has cleaned. Behind it two flames, and under them the edge of something molten; one makes the rest up
/// oneself, and is never wrong.
pub(super) fn wick_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * awake(m, st);
    let t = m.tints();
    // how the wind stands in there
    let blown = match how { Feel::Afraid | Feel::Startled => 3.4 * (st.clock * 15.0).sin(), Feel::Hurt => 2.2 * (st.clock * 23.0).sin(), _ => 0.5 * (st.clock * 3.0).sin() };
    let blue = how == Feel::Sad || how == Feel::Weeping || m.charge < 0.10;
    let eyes = [-1.0f32, 1.0].map(|s| (26.0 + s * 9.2 + g[0] * 2.4, 27.0 - g[1] * 2.6));
    let warm = [0usize, 1].map(|i| if st.ruined[i] > 0.35 || !m.on { 0.0 } else { (0.35 + 0.65 * lid.min(1.1)) * glow });
    for y in 0..FACE { for x in 0..FACE {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        // soot at the top of it, and rings where it has been wiped with a sleeve
        let n = crate::noise::tile_value(m.seed ^ 0x500, (x / 2) as f32 / 5.0, (y / 2) as f32 / 6.0, 64);
        let soot = (0.55 - py / 60.0 + 0.45 * n).clamp(0.0, 1.0);
        let mut near = 0.0f32;
        for (i, (ex, ey)) in eyes.into_iter().enumerate() { near += warm[i] * (1.0 - ((px - ex).hypot((py - ey) * 0.8) / 17.0)).max(0.0).powi(2) }
        let hue = if blue { Rgb::hex(0x4A5A90) } else if how == Feel::Angry { Rgb::hex(0xB8401A) } else { Rgb::hex(0xA85E22) };
        c.set(x, y, Rgb::hex(0x2C211C).lerp(Rgb::hex(0x0E0B0B), soot).lerp(hue, (near * 0.85).min(0.8)));
    } }
    // light on the outside of it, from the lights outside
    for i in 0..9 { c.over(12 + i / 2, 14 + i, Rgb::hex(0xF0D8B0), 0.16); c.over(13 + i / 2, 14 + i, Rgb::hex(0xF0D8B0), 0.10); }
    for (i, (ex, ey)) in eyes.into_iter().enumerate() {
        let side = i as f32 * 2.0 - 1.0;
        let gone = st.ruined[i] > 0.35;
        // the wick it stands on
        for y in 0..3 { c.set(ex as i32, ey as i32 + 7 + y, Rgb::hex(0x14100E)); c.set(ex as i32 - 1, ey as i32 + 7 + y, Rgb::hex(0x14100E)); }
        if !m.on || gone {
            // out, and only just: a thread of smoke, going straight up because nobody is breathing
            if !gone { for j in 0..26 { let x = ex + (j as f32 * 0.33 + side).sin() * (0.4 + j as f32 * 0.10); c.over(x as i32, ey as i32 + 5 - j, Rgb::hex(0x8A8684), 0.62 - 0.020 * j as f32); } }
            c.set(ex as i32, ey as i32 + 6, Rgb::hex(0x5A1E14));
            continue;
        }
        let low = lid < 0.12;
        let sq = (st.squint[0] + st.squint[1]) * 0.5;
        // as high as a lid is up, and leaning in or out as a brow does
        let tall = if low { 2.2 } else { 4.0 + 13.0 * lid.min(1.15) * (1.0 - 0.45 * sq) + 2.0 * st.brow[i] };
        let wide = if low { 1.6 } else { 4.6 + 2.2 * sq + 0.8 * st.pupil[i] };
        let foot = ey + 7.0;
        for y in (foot - tall - 2.0) as i32..=(foot + 1.0) as i32 { for x in (ex - 12.0) as i32..=(ex + 12.0) as i32 {
            let v = (foot - (y as f32 + 0.5)) / tall;
            if !(-0.06..1.0).contains(&v) { continue }
            let v = v.max(0.0);
            // (the tops of them part when it is angry, and lean together when it is not to be comforted)
            let bend = v * v * (slant * side * 6.4 + blown + g[0] * 1.2);
            let half = wide * (v * 3.4 + 0.16).min(1.0).sqrt() * (1.0 - v).powf(0.62) * 1.22;
            let d = (x as f32 + 0.5 - ex - bend).abs() / half.max(0.3);
            if d > 1.0 { continue }
            let col = if d > 0.78 || v > 0.80 { if blue { Rgb::hex(0x5A7AD8) } else { Rgb::hex(0xF07A24) } } else if d > 0.48 || v > 0.60 { if blue { Rgb::hex(0x9AB8F0) } else { Rgb::hex(0xFFB440) } } else if v < 0.16 { Rgb::hex(0x4A62B8) } else { Rgb::hex(0xFFF0C0) };
            lamp(&mut c, x, y, Rgb::hex(0x2A1410).lerp(col, glow));
        } }
        if st.tears > 0.05 {
            // wax: it runs, and then it stays where it is
            for j in 0..(3.0 + 13.0 * st.tears) as i32 { for q in 0..if j < 3 { 3 } else { 2 } { c.set((ex + side * 3.0) as i32 + q - 1, foot as i32 + 1 + j, t.second.scale(if q == 0 { 1.0 } else { 0.78 })) } }
        }
        if st.blush > 0.3 { disc(&mut c, (ex + side * 2.0, 38.0), (4.0, 2.4), &mut |c, x, y, _| c.over(x, y, Rgb::hex(0xC84A2A), 0.4 * st.blush)) }
    }
    // the edge of the pool
    if m.on {
        let smile = st.smile + 0.10;
        let (w, open) = (6.6 + 3.2 * st.wide + 2.0 * smile.max(0.0), 4.6 * st.open);
        let hue = if blue { Rgb::hex(0x8AA4E0) } else { Rgb::hex(0xFFC060) };
        for x in (26.0 - w) as i32..=(25.5 + w) as i32 {
            let u = (x as f32 + 0.5 - 26.0) / w;
            let f = (1.0 - u * u).max(0.0).sqrt();
            let y = 42.0 + smile * 5.4 * (0.42 - u * u) + st.smirk * u * 1.6 + if st.teeth > 0.45 { if (x / 2) % 2 == 0 { 1.2 } else { -1.2 } } else { 0.0 };
            for py in (y - open * f * 0.7).round() as i32..=(y + open * f + 0.7 * f).round() as i32 {
                lamp(&mut c, x, py, Rgb::hex(0x2A1410).lerp(if u.abs() > 0.72 { hue.scale(0.72) } else { hue }, glow));
            }
        }
    }
    if m.age() > 1.9 {
        visage::crack(&mut c, m, (10.0, 8.0 + 10.0 * m.h(4, 1)), (24.0 + 14.0 * m.h(4, 2), 46.0), 80, 0.8);
        if m.age() > 2.9 { visage::crack(&mut c, m, (43.0, 16.0), (26.0, 30.0 + 12.0 * m.h(4, 3)), 95, 0.9) }
    }
    weathered(&mut c, m, st, false, &[(eyes[0], (7.0, 14.0), luck(m, 0)), (eyes[1], (7.0, 14.0), luck(m, 1)), ((26.0, 42.0), (13.0, 6.0), 0.9)]);
    c
}
