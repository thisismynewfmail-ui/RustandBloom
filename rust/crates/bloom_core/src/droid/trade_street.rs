//! Service machines that work in the street: one that brings parcels, one that brings current, one that looks on, one that
//! takes away what is left, and one that says what there is to buy (`droid/trade.rs` has the catalogue, and what all of them
//! are put together with).

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::trade::*;
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{Unwrap, W, WHITE};
use crate::body::paint::Part;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------------------------------------ 2 parcel

/// A box as long as a doorstep, on six wheels that climb one.
pub(super) static CRATE: Mould = Mould {
    torso: &[[0.0, 11.0, 15.0, 19.0], [3.0, 12.0, 18.0, 20.0], [12.0, 12.4, 20.0, 20.0], [18.0, 11.4, 19.0, 19.0], [20.0, 10.0, 17.0, 17.0]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 14.6], [12.5, 1.0, 1.0, 1.0, 14.6], [24.0, 1.0, 1.0, 1.0, 14.6], [26.0, 1.0, 1.0, 1.0, 14.6]],
    head: [24.0, 19.9, 12.0], shoulder: 29.5, hip: 12.0, crotch: 8.5, knee: 6.3, ankle: 21.0, joint: -11.5, reach: 18.6, foot: [32.6, 5.0], neck: 2.2, ..PLAIN
};
const HULL: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 12.0, side: 19.0 };
const HATCH: Cut = (62, 20, 12, 10);
const NOTE: Cut = (74, 20, 9, 6);
const CASE: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 16.0, side: 10.0 };
/// Where it has been kicked, in the order of its getting about: which side, how far along, how far down.
const KICKS: [(usize, i32, i32); 6] = [(1, -3, 1), (3, -4, 2), (2, -9, 3), (1, 10, 3), (3, -16, 2), (2, 4, 6)];
const SOLE: [&[u8; 6]; 10] = [b".1111.", b"111111", b"1.11.1", b"111111", b"1.11.1", b"111111", b".1111.", b"......", b".1111.", b".1111."];
const CARD: Cut = (78, 46, 9, 5);

pub(super) fn parcel(k: &mut Kit) {
    match k.seat { Seat::Head => notice(k), Seat::Torso => crate_on_wheels(k), _ => {} }
}

/// A notice under a hood, a slot below it that puts out a card, and a flag, so that nobody shall back over it.
fn notice(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hf: f32, hb: f32| slice(y0 + y * g, hw * g, hf * g, hb * g, 0.7 * g);
    // (everybody who comes to a door is taller than it is, so it is hung to look up)
    let (hinge, up) = (p(0.0, 2.2, 0.4), rx(14.0));
    let first = k.b.v.len();
    cased(k, CASE, &[(0.0, q(11.9, 7.0, 2.4, 2.6)), (1.0, q(11.4, 7.7, 3.0, 3.5)), (12.0, q(2.2, 7.7, 3.0, 3.2)), (13.0, q(1.5, 7.0, 2.5, 2.4))], HEAD);
    k.lid_of(&q(11.9, 7.0, 2.4, 2.6), 0.0, true, Dab::SecondDark, HEAD);
    k.lid_of(&q(1.5, 7.0, 2.5, 2.4), 0.0, false, Dab::SecondDark, HEAD);
    // the glass, let into a black frame, and the hood over it, that keeps the sun off
    k.block(p(0.0, 7.1, -3.0), Vec3::new(14.8, 9.0, 0.8) * g, Quat::IDENTITY, 0.35 * g, Dab::Black, HEAD);
    let e = |x: f32, y: f32| hinge + up * (p(x, y, -3.46) - hinge);
    k.screen([e(6.9, 11.2), e(-6.9, 11.2), e(-6.9, 3.0), e(6.9, 3.0)], [0.0, 1.0], [0.20, 0.794]);
    k.plate(p(0.0, 12.1, -1.5), Vec3::new(16.8, 0.55, 7.0) * g, rx(-1.5), Dab::Shell, HEAD);
    for s in [1.0f32, -1.0] {
        if lost(k, 1 + s as i64, 2.4) {
            continue;
        }
        k.wedge(p(s * 8.15, 8.2, -2.1), Vec3::new(0.5, 7.6, 5.6) * g, Quat::IDENTITY, Vec2::new(1.0, 0.34), Dab::Shell, HEAD);
        // what it feels its way along a hedge with
        k.hub(p(s * 8.0, 5.0, 0.6), Vec3::X, 1.75 * g, 0.9 * g, 10, Dab::Black, Dab::Black, HEAD);
        k.hub(p(s * 8.4, 5.0, 0.6), Vec3::X, 1.15 * g, 0.7 * g, 10, Dab::Glow, Dab::JointDark, HEAD);
    }
    // the card it leaves, half out of its slot, and has been since the last house
    k.plate(p(0.0, 2.2, -2.95), Vec3::new(6.4, 0.7, 0.5) * g, Quat::IDENTITY, Dab::Black, HEAD);
    if !lost(k, 5, 1.8) {
        let q = rx(-30.0) * rz(3.0);
        k.plate(p(0.3, 1.50, -3.75), Vec3::new(4.7, 0.16, 2.6) * g, q, Dab::Second, HEAD);
        pane(k, p(0.3, 1.50, -3.75) + q * v3(0.0, 0.10, 0.0) * g, q * Vec3::NEG_X, q * Vec3::Z, (4.5 * g, 2.5 * g), CARD, HEAD);
    }
    // the port at the back, and what cools it
    k.slots(p(0.0, 8.8, 3.52), Vec3::X, Vec3::Y, 7.0 * g, 3.4 * g, 4, Dab::Black, HEAD);
    turn(k, first, hinge, up);
    // the turntable under it, and the hinge
    k.hub(hinge - Vec3::Y * 0.7 * g, Vec3::X, 1.35 * g, 7.4 * g, 10, Dab::Black, Dab::Joint, HEAD);
    k.cone(p(0.0, 1.5, 0.2), p(0.0, 0.4, 0.2), 2.4 * g, 2.5 * g, 12, Dab::JointDark, Dab::JointDark, HEAD);
    k.hub(p(0.0, 0.2, 0.2), Vec3::Y, 2.6 * g, 0.7 * g, 12, Dab::Black, Dab::Black, HEAD);
    // and the flag, on something that whips about
    let whip = W::one(B::Ahoge);
    k.hub(p(0.6, 12.6, 1.7), Vec3::Y, 0.62 * g, 1.0 * g, 8, Dab::Black, Dab::Black, HEAD);
    let tall = if lost(k, 6, 2.8) { 16.5 } else { 25.0 };
    k.rod(p(0.6, tall, 1.7), p(0.6, 12.8, 1.7), 0.17 * g, Dab::JointDark, whip);
    if tall > 20.0 {
        k.ball(p(0.6, 25.2, 1.7), Vec3::splat(0.40 * g), Dab::Glow, whip);
        let torn = shell::age(&k.l) > 1.6;
        let at = |t: f32, y: f32| p(0.7 + 0.9 * (t * 5.0).sin() * t, 22.2 + y * (2.4 - 1.5 * t), 1.9 + 8.2 * t);
        for i in 0..if torn { 3 } else { 5 } {
            let (a, b) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
            let uv = k.dab(Dab::Trim);
            let t = |x: f32, y: f32| uv + Vec2::new(0.5 + x * 6.0, 3.3 - y * 2.8);
            k.flat([at(a, 1.0), at(a, -1.0), at(b, -1.0), at(b, 1.0)], [t(a, 1.0), t(a, -1.0), t(b, -1.0), t(b, 1.0)], Vec3::X, whip, WHITE);
        }
    }
}

fn crate_on_wheels(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    // ---- six wheels, two and two and two on arms that give, so that five of them are always on the ground
    for s in [1.0f32, -1.0] {
        let (trim, wide) = ((Dab::Rubber, Dab::Second, Dab::Trim), 4.0 * u);
        for i in [SHIN, TOE] {
            let (c, w) = axle(k, s, i);
            wheel(k, c, s, c.y, wide, Hub::Cap, trim, w);
            tread(k, c, c.y, wide, w);
        }
        let c = p(s * 14.6, 6.3, 13.7);
        wheel(k, c, s, c.y, wide, Hub::Cap, trim, LEVEL);
        tread(k, c, c.y, wide, LEVEL);
        for (a, b) in [((13.7f32, 6.3f32), (6.0f32, 15.6f32)), ((6.0, 15.6), (-6.9, 13.0)), ((-6.9, 13.0), (0.0, 6.3)), ((-6.9, 13.0), (-13.7, 6.3))] {
            strap(k, p(s * 12.5, a.1, a.0), p(s * 12.5, b.1, b.0), Vec3::X, 1.9 * u, 0.9 * u, Dab::JointDark, LEVEL);
        }
        for (z, y, r) in [(6.0f32, 15.6f32, 2.0f32), (-6.9, 13.0, 1.7), (13.7, 6.3, 1.4), (0.0, 6.3, 1.4), (-13.7, 6.3, 1.4)] {
            k.hub(p(s * 12.7, y, z), Vec3::X, r * u, 1.8 * u, 10, Dab::Black, Dab::Joint, LEVEL);
        }
    }
    // ---- the box: a bow in front to push the rain aside, and a flat stern
    let q = |y: f32, hw: f32, hf: f32, hb: f32, ch: f32| slice(y * u, hw * u, hf * u, hb * u, ch * u);
    if shell::open(&k.l) {
        // what is still in there, and whom it was for
        let from = k.b.v.len();
        k.block(p(1.5, 16.5, 4.0), Vec3::new(12.0, 9.0, 14.0) * u, ry(9.0), 0.4 * u, Dab::Second, CHEST);
        k.plate(p(1.5, 16.5, 4.0), Vec3::new(12.3, 9.3, 1.2) * u, ry(9.0), Dab::Trim, CHEST);
        recut(k, from, Dab::Second, 0);
        recut(k, from, Dab::Trim, 2);
        cage(k, (10.0 * u, 14.6 * u, 17.6 * u), (9.4 * u, 28.4 * u), 0.7 * u, CHEST);
        k.hub(p(-5.6, 14.0, -9.0), Vec3::Z, 2.6 * u, 6.4 * u, 10, Dab::JointDark, Dab::Joint, CHEST);
        k.block(p(5.0, 13.0, -9.6), Vec3::new(6.4, 6.0, 7.4) * u, Quat::IDENTITY, 0.5 * u, Dab::Bone, CHEST);
        k.cable(&[p(5.0, 16.0, -9.6), p(3.0, 21.0, -7.0), p(0.6, 25.0, -2.0), p(0.0, 28.6, 0.0)], 0.44 * u, 0, &|_| CHEST);
        k.cable(&[p(-5.0, 16.6, -9.0), p(-3.4, 20.0, -4.0), p(-0.8, 24.0, -1.6), p(0.0, 28.6, 0.0)], 0.44 * u, 2, &|_| CHEST);
    }
    let top = q(29.0, 10.8, 14.0, 19.2, 2.6);
    let from = k.b.v.len();
    cased(k, HULL, &[(0.0, top), (0.6, q(28.2, 11.6, 15.4, 19.9, 2.8)), (3.0, q(23.2, 12.1, 17.6, 20.1, 2.9)), (5.0, q(19.0, 12.4, 19.4, 20.2, 3.0)), (8.6, q(11.6, 12.0, 19.6, 19.8, 3.0)), (10.0, q(8.6, 10.2, 17.0, 17.4, 2.6))], CHEST);
    // where it has been kicked it has gone in, first on the one side and then on the other
    for (s, much) in [(-1.0f32, 2.6f32), (1.0, 2.0)] {
        if shell::age(&k.l) > if s < 0.0 { 0.7 } else { 1.6 } {
            for v in k.b.v[from..].iter_mut().filter(|v| v.p.x * s > 10.0 * u && (0.0..1.6 * u).contains(&v.p.z)) {
                let y = v.p.y / u;
                if (22.0..24.0).contains(&y) { v.p.x -= s * much * u } else if (18.0..20.0).contains(&y) { v.p.x -= s * much * 0.7 * u }
            }
        }
    }
    k.lid_of(&top, 0.0, true, Dab::Shell, CHEST);
    k.lid_of(&q(8.6, 10.2, 17.0, 17.4, 2.6), 0.0, false, Dab::Black, CHEST);
    // a rubber lip all the way round it, at the height of a shin
    k.band(&q(11.2, 12.0, 19.6, 19.8, 3.0), 0.55 * u, 1.7 * u, Dab::Rubber, CHEST);
    // the hatch: what it is all for. It opens for a number that somebody has forgotten
    let l = Sec { cz: 11.4 * u, ..q(30.9, 10.6, 7.4, 7.6, 1.6) };
    let low = Sec { y: 29.2 * u, hw: 11.4 * u, hf: 8.2 * u, hb: 8.4 * u, ..l };
    k.band(&Sec { y: 29.3 * u, ..low }, 0.12 * u, 0.7 * u, Dab::Rubber, CHEST);
    k.hull(v3(0.0, 0.0, 11.5 * u), Quat::IDENTITY, &[[30.9 * u, 10.6 * u, 7.5 * u, 0.0, 0.0], [30.2 * u, 11.4 * u, 8.3 * u, 0.0, 0.0], [29.3 * u, 11.4 * u, 8.3 * u, 0.0, 0.0]], 0.22, Dab::Second, &|_| CHEST);
    pane(k, p(0.0, 30.94, 11.5), Vec3::NEG_X, Vec3::Z, (18.4 * u, 13.4 * u), HATCH, CHEST);
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 6.0, 30.0, 3.0), Vec3::X, 0.95 * u, 4.0 * u, 8, Dab::JointDark, Dab::Black, CHEST);
        k.rod(p(s * 4.0, 29.6, 20.0), p(s * 4.0, 30.0, 22.0), 0.5 * u, Dab::Black, CHEST);
        // lamps, fore and aft
        let c = p(s * 7.6, 22.4, -17.9);
        k.hub(c, v3(0.0, 0.16, -1.0), 2.3 * u, 1.5 * u, 10, Dab::Black, Dab::Black, CHEST);
        if !lost(k, 10 + s as i64, 1.7) {
            k.hub(c - v3(0.0, 0.0, 0.5 * u), v3(0.0, 0.16, -1.0), 1.7 * u, 1.0 * u, 8, Dab::Glow, Dab::Glow, CHEST);
        }
        let from = k.b.v.len();
        k.block(p(s * 8.4, 21.6, 20.3), Vec3::new(3.4, 1.7, 0.8) * u, Quat::IDENTITY, 0.25 * u, Dab::Glow, CHEST);
        recut(k, from, Dab::Glow, 1);
    }
    k.rod(p(-4.4, 30.0, 22.0), p(4.4, 30.0, 22.0), 0.7 * u, Dab::Black, CHEST);
    // somebody's, that would not go in with the rest
    if !lost(k, 14, 2.6) {
        let from = k.b.v.len();
        let r = ry(-14.0);
        k.block(p(-3.0, 33.4, 13.6), Vec3::new(9.6, 5.2, 7.2) * u, r, 0.25 * u, Dab::Second, CHEST);
        recut(k, from, Dab::Second, 0);
        let from = k.b.v.len();
        k.plate(p(-3.0, 33.4, 13.6), Vec3::new(9.8, 5.4, 0.55) * u, r, Dab::Second, CHEST);
        k.plate(p(-3.0, 33.4, 13.6), Vec3::new(0.55, 5.4, 7.4) * u, r, Dab::Second, CHEST);
        k.block(p(-3.0, 36.3, 13.6), Vec3::new(2.0, 0.7, 1.4) * u, r * ry(40.0), 0.2 * u, Dab::Second, CHEST);
        recut(k, from, Dab::Second, 2);
        pane(k, p(-3.0, 36.06, 13.6) + r * v3(2.5, 0.0, -1.8) * u, r * Vec3::NEG_X, r * Vec3::Z, (3.6 * u, 2.4 * u), NOTE, CHEST);
    }
    // ---- a stalk for what it says it with, and the plates where arms would have been a kindness
    let (y0, y1) = (28.8 * u, k.s.chin + 0.6 * u);
    k.cone(v3(0.0, y0 + 1.6 * u, 0.2 * u), v3(0.0, y0, 0.2 * u), 2.6 * u, 4.0 * u, 12, Dab::JointDark, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(v3(0.0, y0 + 1.8 * u, 0.2 * u), Vec3::Y, 2.3 * u, CHEST);
    } else {
        k.bellows(v3(0.0, y1, 0.2 * u), v3(0.0, y0 + 1.2 * u, 0.2 * u), 2.3 * u, 0.4 * u, 3, &|t| W::mix(B::Neck, B::Chest, t));
        k.cable(&[v3(2.0 * u, y1 - 0.6 * u, 1.4 * u), v3(2.9 * u, y0 + 3.0 * u, 2.6 * u), v3(2.6 * u, y0 + 0.4 * u, 3.6 * u)], 0.36 * u, 0, &|t| W::mix(B::Neck, B::Chest, t));
    }
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        if k.bare[1 + i] {
            blank(k, p(s * 11.7, 27.4, 0.0), Vec3::X * s, 1.6 * u, Dab::Shell, CHEST);
            continue;
        }
        // whoever has been given a pair all the same has them out of the way of the wheels, and off the ground: they hang from
        // davits, as boats do
        let j = v3(s * 16.6 * u, k.s.arm_at(s).joint, 0.0);
        let way = [p(s * 12.2, 25.4, 0.0), p(s * 15.4, 30.4, 0.0), v3(s * 16.2 * u, j.y - 3.0 * u, 0.0), j];
        k.block(p(s * 12.2, 26.4, 0.0), Vec3::new(1.4, 4.6, 5.6) * u, rz(s * 4.0), 0.4 * u, Dab::JointDark, CHEST);
        for (a, b) in way.windows(2).map(|v| (v[0], v[1])) {
            k.hub((a + b) * 0.5, b - a, 0.95 * u, (b - a).length() + 0.9 * u, 8, Dab::Trim, Dab::Trim, CHEST);
        }
        strap(k, p(s * 12.6, 27.4, 4.6), way[2], Vec3::X * s, 0.9 * u, 0.6 * u, Dab::JointDark, CHEST);
        k.hub(j, Vec3::X, 1.7 * u, 2.2 * u, 10, Dab::JointDark, Dab::Joint, CHEST);
    }
}
/// Lugs on a tyre.
fn tread(k: &mut Kit, c: Vec3, r: f32, wide: f32, w: W) {
    for i in 0..8 {
        let a = (i as f32 + 0.25) / 8.0 * TAU;
        let d = v3(0.0, a.cos(), a.sin());
        for s in [1.0f32, -1.0] {
            let d = Quat::from_rotation_x(s * 0.2) * d;
            k.plate(c + d * r * 0.985 + Vec3::X * s * wide * 0.26, Vec3::new(wide * 0.44, r * 0.10, r * 0.24), facing(d, Vec3::X) * ry(90.0), Dab::Rubber, w);
        }
    }
}

pub(super) fn parcel_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (plum, cream) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Enamel));
    let (black, white, red) = (Ink::new(Rgb::hex(0x24222A), Stuff::Enamel), Ink::new(Rgb::hex(0xEFECE4), Stuff::Plastic), Ink::new(Rgb::hex(0xC43A2E), Stuff::Plastic));
    let old = shell::age(q.l);
    match seat {
        Seat::Head => {
            round(c, q, CASE, 13, 0.2, &|s| {
                let i = if s.side == 0 { cream.lit(-0.6) } else { cream };
                if s.side == 2 && s.y == 21 || s.side % 2 == 1 && (s.m == 0) && s.y > 3 { i.seam(0.4) } else if s.side == 2 && shell::written("DS4", s.m + 5, s.y - 15) { plum } else { i.seam((s.y.min(25 - s.y) as f32) * 0.5) }
            });
            field(c, q, CARD, 0.2, true, &|x, y| if y == 2 && within(x, y, (2, 2, 13, 1)) || y > 3 && y < 9 && y % 2 == 0 && within(x, y, (2, 0, 10 + y % 3, 9)) { black } else { white });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, HULL, 10, 0.6, &|s| {
                let (m, y) = (s.m, s.y);
                // a cream band with the firm's name in it, and under it whatever has been stuck on since
                let mut i = if (4..=10).contains(&y) { if s.side % 2 == 1 && shell::written("DOORSTEP", m + 15, y - 5) { plum } else { cream } } else { plum };
                if y == 4 || y == 10 { i = i.seam(0.6) }
                if y == 11 { i = Ink::new(t.trim, Stuff::Enamel) }
                match s.side {
                    1 | 3 => {
                        // this way up
                        if within(m, y, (8, 13, 9, 6)) { i = if y == 18 || matches!((m - 8, y - 13), (2, _) | (6, _) | (1, 1) | (3, 1) | (5, 1) | (7, 1)) { black } else { white } }
                        // and mind how you go
                        if within(m, y, (-17, 13, 15, 5)) && old > 0.7 { i = if within(m, y, (-16, 14, 13, 3)) && (m + y) % 3 != 0 { white } else { red } }
                    }
                    0 => {
                        // what it hears with and calls out with; what it is called
                        if within(m, y, (-5, 13, 10, 4)) && (m + y) % 2 == 0 { i = black }
                        if within(m, y, (-6, 5, 12, 5)) { i = if shell::written(&format!("{:03}", q.seed % 1000), m + 6, y - 5) { black } else { cream } }
                    }
                    _ => if within(m, y, (-8, 12, 16, 6)) { i = if (m + y).rem_euclid(6) < 3 { red } else { white } },
                }
                // somebody's boot, and somebody else's: a sole and a heel, and the place gone in under it
                for (side, bx, by) in KICKS.into_iter().take(if old > 0.7 { 1 + (old * 1.7) as usize } else { 0 }) {
                    let (dx, dy) = (m - bx, y - by);
                    if side != s.side || !within(dx, dy, (-1, -1, 8, 12)) { continue }
                    let on = |x: i32, y: i32| (0..6).contains(&x) && (0..10).contains(&y) && SOLE[y as usize][x as usize] == b'1';
                    if on(dx, dy) { i = Ink::new(Rgb::hex(0x5E4630), Stuff::Rubber) }
                }
                i
            });
            field(c, q, HATCH, 0.2, true, &|x, y| {
                let e = line(x, y, (1, 1, 22, 18));
                // nine buttons and a lamp; a hand pointing at them
                let (kx, ky) = (x - 14, y - 4);
                if within(kx, ky, (0, 0, 8, 11)) { return if kx % 3 < 2 && ky % 3 < 2 && ky < 9 && kx < 8 { white } else if ky > 9 { Ink::new(Rgb::hex(0x6AD070), Stuff::Lamp) } else { black } }
                if shell::written("NO", x - 3, y - 4) || shell::written("CASH", x - 3 + 1, y - 11) && x < 14 { return plum }
                cream.seam(e.abs() + 0.2)
            });
            field(c, q, NOTE, 0.2, true, &|x, y| if y > 1 && y < 10 && y % 2 == 0 && x > 1 && x < 15 - (y % 3) * 2 { black } else { white });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            swatches(c, q, seat, 0, &[(0xB08A5C, Stuff::Cloth), (0xE0382C, Stuff::Lamp), (0xE8DDC0, Stuff::Cloth)]);
        }
        _ => {}
    }
}

/// It has a notice for everything, and all of them were written by somebody else, about something else.
fn parcel_says(how: Feel) -> [&'static str; 2] {
    match how {
        Feel::Calm => ["SORRY WE", "MISSED YOU"], Feel::Glad => ["YOU ARE IN", "SIGN HERE"], Feel::Fond => ["THIS ONE IS", "FOR YOU"], Feel::Sad => ["NOBODY", "AT HOME"], Feel::Weeping => ["PLEASE", "KEEP DRY"],
        Feel::Afraid => ["DO NOT DROP", "DO NOT KICK"], Feel::Startled => ["HELLO", "ANYONE"], Feel::Angry => ["RETURN TO", "SENDER"], Feel::Hurt => ["DAMAGED IN", "TRANSIT"], Feel::Tired => ["OUT OF", "HOURS"],
    }
}
pub(super) fn parcel_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x141019));
    let glow = bright(m, st);
    let back = Rgb::hex(0x1C1424).lerp(Rgb::hex(0x2E1E38), glow);
    visage::glass(&mut c, m, 0, 8, FACE, 36, back, 9.0);
    let how = feel(st);
    let col = m.tints().glow;
    let hue = match how { Feel::Angry | Feel::Hurt => Rgb::hex(0xFF6A3A), Feel::Sad | Feel::Weeping => col.mix(Rgb::hex(0x9AC0FF), 0.62), Feel::Fond => col.mix(Rgb::hex(0xFF8AA0), 0.5), _ => col };
    let hue = back.lerp(hue, glow);
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * awake(m, st);
    if m.on {
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            // two blocks of dots for eyes: what is not lit is a lid
            let cx = 26.0 + side * 11.0 + g[0] * 2.0;
            let cy = 18.2 - g[1] * 1.6;
            for y in 11..27 {
                for x in 4..48 {
                    let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    if px.abs() > 6.0 || py.abs() > 6.0 || px.abs() > 5.0 && py.abs() > 5.0 { continue }
                    let top = -6.0 + 12.0 * (1.0 - lid.min(1.0)) - (lid - 1.0).max(0.0) * 4.0 - slant * side * px * 0.62 + slant.abs() * 2.0;
                    let low = 6.0 - 5.0 * ((st.squint[0] + st.squint[1]) * 0.5);
                    let shut = lid < 0.12;
                    let on = if st.ruined[i] > 0.35 { m.h(x as i64, y as i64) < 0.12 } else if how == Feel::Hurt { (-px * side - 2.4 + py.abs() * 0.9).abs() < 1.5 } else if shut { (py - if st.smile > 0.4 { px * px * 0.06 - 1.0 } else { 1.5 }).abs() < 1.0 } else { py > top && py < low };
                    if !on { continue }
                    let (qx, qy) = (px - g[0] * 2.0, py + g[1] * 2.0);
                    // what it looks with: a hole in the light
                    if !shut && how != Feel::Hurt && qx.abs() < 2.0 && qy.abs() < 2.4 + 0.8 * st.pupil[i] { continue }
                    lamp(&mut c, x, y, if qx + qy < -5.0 { hue.lerp(Rgb::WHITE, 0.35 * glow) } else { hue });
                }
            }
            if st.tears > 0.05 {
                for j in 0..3 {
                    let y = 25 + ((st.clock * 12.0) as i32 + j * 4 + i as i32 * 2) % 14;
                    lamp(&mut c, (26.0 + side * 13.0) as i32, y, Rgb::hex(0x8AD0FF).scale(glow));
                    lamp(&mut c, (26.0 + side * 13.0) as i32, y + 1, Rgb::hex(0x8AD0FF).scale(glow));
                }
            }
        }
    }
    let said = if m.charge < 0.10 && m.on { ["LAST", "COLLECTION"] } else { parcel_says(how) };
    let (hurt, speaks) = (how == Feel::Hurt, m.on && st.open > 0.5 && how == Feel::Calm);
    let jump = if hurt { ((st.clock * 21.0).sin() * 1.6) as i32 } else { 0 };
    for (i, w) in said.iter().enumerate() {
        if speaks && i == 1 {
            continue;
        }
        let y = 29 + i as i32 * 7;
        let wide = shell::long(w);
        for dy in 0..5 {
            for dx in 0..wide {
                if shell::written(w, dx, dy) {
                    let (x, y) = (26 - wide / 2 + dx + if i == 0 { jump } else { -jump }, y + dy);
                    if m.on { lamp(&mut c, x, y, hue) } else { c.over(x, y, Rgb::hex(0x5A4A5E), 0.55) }
                }
            }
        }
    }
    // when it speaks, a line that jumps, where the end of the sentence was
    if speaks {
        for x in 5..47 {
            let a = (st.open * 3.8 * (x as f32 * 0.9 + st.clock * 19.0).sin() * (1.0 - ((x - 26) as f32 / 22.0).powi(2))).round() as i32;
            for y in a.min(0)..=a.max(0) {
                lamp(&mut c, x, 38 + y, hue.lerp(Rgb::WHITE, 0.25));
            }
        }
    }
    visage::scan(&mut c, m, st, 0, 8, FACE, 36, true);
    for y in 9..43 {
        for x in 0..FACE {
            // (what is lit is lit between the lines as well, only not so much)
            let p = c.rgb(x, y);
            if p.lum() > 0.34 { lamp(&mut c, x, y, p) }
        }
    }
    if m.age() > 2.2 {
        visage::crack(&mut c, m, (4.0 + 30.0 * m.h(1, 7), 9.0), (20.0 + 30.0 * m.h(1, 8), 42.0), 60, 0.9);
        visage::crack(&mut c, m, (50.0, 14.0 + 18.0 * m.h(2, 7)), (24.0, 24.0 + 10.0 * m.h(2, 8)), 90, 0.8);
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ------------------------------------------------------------------------------------------------ 3 plug

/// A post on a skirt, with a drum of cable at either shoulder.
pub(super) static POST: Mould = Mould {
    torso: &[[0.0, 5.0, 4.2, 4.2], [1.0, 5.9, 5.0, 5.0], [16.0, 6.3, 5.4, 5.4], [17.4, 9.0, 8.6, 8.6], [18.4, 10.6, 10.0, 10.0], [20.0, 11.0, 10.4, 10.4]],
    arm: &[[0.0, 1.7, 3.4], [4.0, 1.2, 1.4], [16.0, 1.1, 1.3], [20.0, 1.3, 1.5]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 7.4], [12.5, 1.0, 1.0, 1.0, 7.4], [24.0, 1.0, 1.0, 1.0, 6.4], [26.0, 1.0, 1.0, 1.0, 6.4]],
    head: [13.6, 15.4, 8.0], shoulder: 36.6, hip: 8.0, crotch: 5.0, knee: 2.9, ankle: 4.6, joint: 2.9, elbow: 12.0, wrist: 20.4, hand: 5.4, reach: 8.2, foot: [14.0, 4.0], neck: 2.0,
};
const PILLAR: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 12.0, side: 10.0 };
const SKIRT: Cut = (44, 20, 84, 6);
const FACEPLATE: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 17.0, side: 9.0 };

pub(super) fn plug(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => outlet(k), Seat::Torso => post(k), Seat::ArmL | Seat::ArmR => flex(k), _ => {} }
    polished(k, from, 0);
}

/// A plate with two holes and an earth, in a box to keep the wet out, with the lid of it propped up for good.
fn outlet(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hf: f32, hb: f32| slice(y0 + y * g, hw * g, hf * g, hb * g, 0.9 * g);
    cased(k, FACEPLATE, &[(0.0, q(11.5, 5.4, 1.6, 2.6)), (0.8, q(11.0, 6.1, 2.2, 3.2)), (12.2, q(1.0, 6.1, 2.2, 3.2)), (13.0, q(0.5, 5.4, 1.6, 2.6))], HEAD);
    k.lid_of(&q(11.5, 5.4, 1.6, 2.6), 0.0, true, Dab::ShellLight, HEAD);
    k.lid_of(&q(0.5, 5.4, 1.6, 2.6), 0.0, false, Dab::ShellDark, HEAD);
    k.block(p(0.0, 6.0, -2.4), Vec3::new(11.5, 10.1, 0.9) * g, Quat::IDENTITY, 0.4 * g, Dab::Rubber, HEAD);
    k.block(p(0.0, 6.0, -2.8), Vec3::new(11.0, 9.6, 1.0) * g, Quat::IDENTITY, 0.5 * g, Dab::Second, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.34);
    k.screen([e(5.1, 10.4), e(-5.1, 10.4), e(-5.1, 1.6), e(5.1, 1.6)], [0.03, 0.97], [0.03, 0.97]);
    // the lid: two hinges, a lip all round, and a notice inside it that nobody has read
    if !lost(k, 1, 2.7) {
        let from = k.b.v.len();
        let c = |x: f32, y: f32, z: f32| p(x, 11.6 + y, -1.0 + z);
        k.block(c(0.0, 0.3, -3.6), Vec3::new(13.2, 0.8, 7.6) * g, Quat::IDENTITY, 0.3 * g, Dab::Shell, HEAD);
        for s in [1.0f32, -1.0] {
            k.wedge(c(s * 6.3, -0.5, -3.7), Vec3::new(0.7, 1.4, 7.2) * g, Quat::IDENTITY, Vec2::new(1.0, 0.9), Dab::Shell, HEAD);
        }
        k.wedge(c(0.0, -0.5, -7.1), Vec3::new(13.2, 1.4, 0.7) * g, Quat::IDENTITY, Vec2::new(0.94, 1.0), Dab::Shell, HEAD);
        k.plate(c(0.0, -0.13, -3.7), Vec3::new(9.4, 0.08, 4.6) * g, Quat::IDENTITY, Dab::SecondDark, HEAD);
        k.block(c(0.0, -1.1, -7.5), Vec3::new(2.4, 1.3, 0.6) * g, Quat::IDENTITY, 0.2 * g, Dab::Trim, HEAD);
        turn(k, from, p(0.0, 11.6, -1.0), rx(24.0));
    }
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 3.6, 11.7, -0.8), Vec3::X, 0.62 * g, 2.0 * g, 8, Dab::JointDark, Dab::Joint, HEAD);
        // clips for a cable that is not in use, which none ever is
        k.hub(p(s * 6.3, 6.0, 0.8), Vec3::X, 1.5 * g, 0.7 * g, 10, Dab::Black, Dab::Black, HEAD);
        ring(k, p(s * 6.9, 6.0, 0.8), Vec3::X, 1.5 * g, 0.5 * g, 0.7 * g, 10, Dab::Trim, HEAD);
    }
    // what comes in at the back of it
    k.slots(p(0.0, 8.0, 3.24), Vec3::X, Vec3::Y, 6.0 * g, 3.6 * g, 4, Dab::Black, HEAD);
    k.hub(p(0.0, 3.4, 3.4), Vec3::Z, 1.5 * g, 1.2 * g, 10, Dab::Black, Dab::Joint, HEAD);
    cord(k, &[p(0.0, 3.4, 3.8), p(0.0, 2.9, 4.7), p(0.0, 1.0, 4.3), p(0.0, 0.0, 2.2)], 0.62 * g, 5, Dab::Rubber, &|_| HEAD);
    k.hub(p(0.0, 0.25, 0.3), Vec3::Y, 2.6 * g, 0.9 * g, 12, Dab::Black, Dab::Black, HEAD);
}

fn post(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let q = |y: f32, hw: f32, hd: f32, ch: f32| slice(y * u, hw * u, hd * u, hd * u, ch * u);
    // ---- under the skirt: wheels, and two copper brushes that feel for a live plate in the road
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, SHIN);
        wheel(k, c, s, c.y, 2.0 * u, Hub::Cap, (Dab::Rubber, Dab::JointDark, Dab::Joint), w);
        let (c, w) = axle(k, s, TOE);
        k.hub(v3(c.x, 2.9 * u, c.z), Vec3::Y, 1.2 * u, 1.0 * u, 8, Dab::Black, Dab::Black, w);
        for i in 0..12 {
            let (a, r) = (i as f32 / 12.0 * TAU, if i % 2 == 0 { 2.1 } else { 1.7 });
            k.wedge(v3(c.x, 1.35 * u, c.z) + v3(a.sin(), 0.0, a.cos()) * r * 0.72 * u, Vec3::new(0.62, 2.5, 0.40) * u, Quat::from_rotation_y(a) * rx(-24.0), Vec2::new(1.5, 1.2), if i % 2 == 0 { Dab::Joint } else { Dab::Rust }, w);
        }
        wheel(k, p(s * 5.6, 1.6, 7.4), s, 1.6 * u, 1.4 * u, Hub::Cap, (Dab::Rubber, Dab::JointDark, Dab::Joint), LEVEL);
    }
    // ---- the skirt
    let skirt = [(10.4f32, 6.6f32), (9.4, 8.9), (8.2, 10.6), (5.6, 11.2), (3.0, 11.5), (1.9, 11.2)].map(|(y, r)| (y * u, r * u));
    k.turned(Vec3::ZERO, ry(15.0), &skirt, 12, (SKIRT.0 as f32, SKIRT.1 as f32), SKIRT.2 as f32, SKIRT.3 as f32, 0.95, CHEST);
    if shell::open(&k.l) {
        k.hub(p(0.0, 5.0, 0.0), Vec3::Y, 8.8 * u, 5.6 * u, 12, Dab::Black, Dab::Black, CHEST);
        cage(k, (7.0 * u, 6.6 * u, 6.6 * u), (2.6 * u, 9.6 * u), 0.7 * u, CHEST);
    }
    k.hub(p(0.0, 2.3, 0.0), Vec3::Y, 10.2 * u, 0.6 * u, 12, Dab::Black, Dab::Black, CHEST);
    ring(k, p(0.0, 5.5, 0.0), Vec3::Y, 11.35 * u, 1.0 * u, 1.5 * u, 12, Dab::Rubber, CHEST);
    // ---- the post, and what is in it
    if shell::open(&k.l) {
        // three coils on one iron core, that hum
        cage(k, (4.7 * u, 3.9 * u, 3.9 * u), (9.0 * u, 35.6 * u), 0.6 * u, CHEST);
        k.block(p(0.0, 20.0, 0.8), Vec3::new(8.0, 13.0, 2.4) * u, Quat::IDENTITY, 0.5 * u, Dab::Bone, CHEST);
        for x in [-2.7f32, 0.0, 2.7] {
            k.hub(p(x, 20.0, 0.8), Vec3::Y, 1.5 * u, 8.6 * u, 10, Dab::Joint, Dab::Black, CHEST);
        }
        k.cable(&[p(-3.6, 33.0, -1.6), p(-3.8, 28.0, -2.8), p(-3.0, 24.4, -2.0), p(-2.7, 23.6, 0.0)], 0.5 * u, 0, &|_| CHEST);
        k.cable(&[p(3.4, 33.0, -1.6), p(3.9, 27.0, -2.9), p(3.0, 24.4, -2.0), p(2.7, 23.6, 0.0)], 0.5 * u, 1, &|_| CHEST);
        k.cable(&[p(0.4, 33.0, -2.0), p(1.4, 27.0, -3.2), p(-0.6, 24.8, -2.0), p(0.0, 23.6, 0.0)], 0.5 * u, 3, &|_| CHEST);
    }
    let top = q(36.4, 5.0, 4.2, 1.2);
    cased(k, PILLAR, &[(0.0, top), (0.7, q(35.7, 5.8, 5.0, 1.4)), (23.4, q(11.0, 6.3, 5.4, 1.5)), (24.0, q(10.0, 6.4, 5.5, 1.5))], CHEST);
    k.lid_of(&top, 0.0, true, Dab::ShellLight, CHEST);
    // a lamp for every one she is feeding
    let busy = 2 + (crate::rng::hash01(k.l.seed as u64, &[88]) * 4.0) as usize;
    for i in 0..6 {
        let c = p(-3.0, 28.4 - 2.3 * i as f32, -5.22 - 0.018 * (7.7 + 2.3 * i as f32));
        k.hub(c, Vec3::Z, 0.90 * u, 0.5 * u, 8, Dab::Black, Dab::Black, CHEST);
        let on = i < busy && !lost(k, 30 + i as i64, 2.4);
        k.hub(c - v3(0.0, 0.0, 0.34 * u), Vec3::NEG_Z, 0.66 * u, 0.5 * u, 8, if on { Dab::Glow } else { Dab::Glass }, if on { Dab::Glow } else { Dab::Glass }, CHEST);
    }
    // a red knob that would put all of them out
    k.hub(p(2.6, 14.6, -5.6), Vec3::Z, 1.7 * u, 0.5 * u, 10, Dab::Trim, Dab::Trim, CHEST);
    let from = k.b.v.len();
    k.cone(p(2.6, 14.6, -7.0), p(2.6, 14.6, -5.7), 1.0 * u, 1.35 * u, 10, Dab::Second, Dab::Second, CHEST);
    recut(k, from, Dab::Second, 1);
    // and a handle at the back, for when it is she who has stopped
    for s in [1.0f32, -1.0] {
        k.block(p(s * 3.0, 30.0, 6.0), Vec3::new(1.0, 1.4, 2.2) * u, Quat::IDENTITY, 0.25 * u, Dab::Black, CHEST);
    }
    k.rod(p(-3.4, 30.0, 6.9), p(3.4, 30.0, 6.9), 0.55 * u, Dab::Black, CHEST);
    // ---- neck and shoulders
    let y = k.s.chin;
    k.cone(p(0.0, 37.0, 0.2), p(0.0, 36.2, 0.2), 2.6 * u, 3.6 * u, 12, Dab::JointDark, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 36.9, 0.2), Vec3::Y, 2.0 * u, CHEST);
    } else {
        k.bellows(v3(0.0, y + 0.8 * u, 0.2 * u), p(0.0, 36.6, 0.2), 1.9 * u, 0.36 * u, 2, &|t| W::mix(B::Neck, B::Chest, t));
    }
    shoulders(k, 5.8 * u, 2.2 * u, Dab::Second, CHEST);
}

/// A drum with a good many yards on it, a length let off, and what it ends in.
fn flex(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, _, th] = a.upper;
    let x = Vec3::X * side;
    let c = a.shoulder;
    // the drum: two cheeks, and the cable wound between them
    for s in [1.0f32, -1.0] {
        let o = c + x * s * 1.25 * u;
        k.cone(o + x * s * 0.35 * u, o - x * s * 0.15 * u, 3.0 * u, 3.5 * u, 14, Dab::Shell, Dab::Shell, W::one(up));
    }
    let n = 12;
    for (i, r) in [2.95f32, 3.1, 2.9].into_iter().enumerate() {
        hoop(k, c + x * (i as f32 - 1.0) * 0.72 * u, x, &[(0.36 * u, 2.4 * u), (0.2 * u, r * u), (-0.2 * u, r * u), (-0.36 * u, 2.4 * u)], n, Dab::Trim, W::one(up));
    }
    k.hub(c + x * 1.75 * u, x, 1.5 * u, 0.5 * u, 10, Dab::Second, Dab::Second, W::one(up));
    k.stencil(if k.made() < 0.0 { "L" } else { "N" }, c + x * 2.02 * u, Vec3::NEG_Z * side, Vec3::Y, 1.5 * u, Dab::Black, W::one(up));
    // what is let off it hangs as it likes, and bends where an arm does
    let (e, w) = (a.elbow, a.wrist);
    let pts = [c + (x * 0.2 + v3(0.0, 0.6, -2.75)) * u, c + (x * 0.5 + v3(0.0, -3.2, -2.75)) * u, c.lerp(e, 0.66) + (x * 0.9 + v3(0.0, 0.0, -1.5)) * u, e + (x * 0.5 - Vec3::Z * 0.2) * u, e.lerp(w, 0.55) + (x * 0.2 + v3(0.0, 0.0, 0.3)) * u, w + Vec3::Y * 0.9 * u];
    let bend = move |t: f32| { let q = ((t - 0.50) / 0.20).clamp(0.0, 1.0); W::mix(up, fo, q * q * (3.0 - 2.0 * q)) };
    cord(k, &pts, 0.95 * u, 7, Dab::Trim, &bend);
    if shell::age(&k.l) > 1.7 {
        // mended, more than once, and not by anybody who was paid to
        let from = k.b.v.len();
        k.hub(c.lerp(e, 0.62) + x * 0.75 * u, (c - e).normalize() + x * 0.1, 1.15 * u, 1.6 * u, 8, Dab::Black, Dab::Black, W::one(up));
        k.hub(e.lerp(w, 0.62) + x * 0.2 * u, Vec3::Y, 1.12 * u, 1.3 * u, 8, Dab::Rubber, Dab::Rubber, W::one(fo));
        let _ = from;
    }
    let hw = W::one(ha);
    k.bellows(w + Vec3::Y * 1.3 * u, w - Vec3::Y * 0.9 * u, 1.35 * u, 0.32 * u, 3, &|_| hw);
    // the plug: something to hold it by, a face, two pins and a longer one
    let g = a.hand / 5.4;
    k.hull(w, Quat::IDENTITY, &[[-0.7 * g, 1.10 * g, 1.25 * g, 0.0, 0.0], [-1.3 * g, 1.65 * g, 1.95 * g, 0.0, 0.0], [-2.8 * g, 1.55 * g, 1.80 * g, 0.0, 0.0], [-3.3 * g, 1.75 * g, 2.35 * g, 0.0, 0.0], [-4.3 * g, 1.75 * g, 2.35 * g, 0.0, 0.0], [-4.6 * g, 1.45 * g, 2.05 * g, 0.0, 0.0]], 0.42, Dab::Second, &|_| hw);
    for (z, x2, long, r) in [(-1.05f32, -0.55f32, 1.5f32, 0.36f32), (1.05, -0.55, 1.5, 0.36), (0.0, 0.75, 1.9, 0.42)] {
        let b = w + v3(side * x2 * g, -4.5 * g, z * g);
        if !lost(k, 40 + (z * 2.0) as i64, 3.0) {
            k.cone(b, b - Vec3::Y * long * g, r * g, r * 0.8 * g, 8, Dab::Joint, Dab::Joint, hw);
        }
    }
    for i in 0..3 {
        k.plate(w + v3(side * 1.62 * g, (-1.7 - 0.45 * i as f32) * g, 0.0), Vec3::new(0.12, 0.2, 2.2) * g, Quat::IDENTITY, Dab::Black, hw);
    }
    // a catch to let go with
    let fore = k.side() * k.made();
    k.block(w + v3(0.0, -2.0 * g, -2.15 * g * fore), Vec3::new(1.1, 1.9, 0.7) * g, Quat::IDENTITY, 0.2 * g, Dab::Shell, W::one(th));
}

pub(super) fn plug_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (blue, cream) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Plastic));
    let (black, white) = (Ink::new(Rgb::hex(0x211F22), Stuff::Enamel), Ink::new(Rgb::hex(0xF2EFE6), Stuff::Enamel));
    let sun = Ink::new(Rgb::hex(0xF0C030), Stuff::Enamel);
    match seat {
        Seat::Head => {
            round(c, q, FACEPLATE, 13, 0.2, &|s| if s.side % 2 == 1 && (s.m == -4) { blue.seam(0.4) } else { blue.seam(s.y.min(25 - s.y) as f32 * 0.5) });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, PILLAR, 24, 0.5, &|s| {
                let (m, y) = (s.m, s.y);
                let edge = s.edge();
                if edge < 1 || y < 2 { return blue.lit(0.6) }
                match s.side {
                    0 => {
                        // a cream plate, let in and screwed down: what has gone through her, whom to, and how one pays
                        let pl = (-9, 4, 19, 35);
                        if within(m, y, pl) {
                            let d = line(m, y, pl);
                            if matches!((m, y), (-8, 5) | (8, 5) | (-8, 37) | (8, 37)) { return black }
                            if within(m, y, (-8, 7, 17, 7)) {
                                let n = format!("{:04}", q.seed % 10000);
                                return if within(m, y, (4, 7, 5, 7)) { if shell::written(&n[3..], m - 5, y - 8) { white } else { Ink::new(Rgb::hex(0xB02A24), Stuff::Enamel) } } else if shell::written(&n[..3], m + 7, y - 8) { white } else { black };
                            }
                            if within(m, y, (-7, 17, 8, 8)) {
                                // hold it here
                                let r = ((m as f32 + 7.0).powi(2) + (y as f32 - 24.5).powi(2)).sqrt();
                                return if (r - 1.0).abs() < 0.7 || (r - 3.6).abs() < 0.6 || (r - 6.2).abs() < 0.6 { black } else { cream };
                            }
                            if within(m, y, (-7, 28, 9, 2)) { return if m == -7 || m == 1 { cream.lit(-2.0) } else { black } }
                            if within(m, y, (-7, 32, 8, 5)) { return if shell::written("KW", m + 7, y - 32) { Ink::new(t.shell, Stuff::Enamel) } else { cream } }
                            return cream.seam(d + 0.1);
                        }
                        // and what everybody knows who has ever touched one
                        let (dx, dy) = (m - 5, y - 40);
                        if (0..7).contains(&dy) && dx.abs() <= dy / 2 + 1 { return if dx.abs() == dy / 2 + 1 || dy == 6 { black } else if (dy == 2 || dy == 3) && dx == 0 || dy == 4 && dx == -1 { black } else { sun } }
                        blue
                    }
                    2 => {
                        if within(m, y, (-6, 14, 12, 8)) && y % 2 == 0 { return black }
                        for (i, w) in ["MIND", "THE", "CABLE"].into_iter().enumerate() {
                            if shell::written(w, m + shell::long(w) / 2, y - 26 - i as i32 * 6) { return white }
                        }
                        blue.seam(line(m, y, (-10, 4, 20, 41)) + 0.1)
                    }
                    _ => {
                        if within(m, y, (-5, 24, 10, 14)) && y % 3 != 0 { return if y % 3 == 1 { black } else { blue.lit(1.0) } }
                        if m == 0 && y < 20 && y > 12 { blue.seam(0.3) } else { blue }
                    }
                }
            });
            field(c, q, SKIRT, 0.8, false, &|x, y| {
                // yellow and black round the hem of it, for whoever is not looking
                if y >= 7 { return if (x + y).rem_euclid(8) < 4 { sun } else { black } }
                if y == 6 { return blue.seam(0.2) }
                if x % 14 == 0 { blue.seam(0.4) } else { blue }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            swatches(c, q, seat, 1, &[(0xC8281E, Stuff::Plastic)]);
        }
        Seat::ArmL | Seat::ArmR => {
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            // it is braided: orange, with a black thread in it
            let (x, y) = bank(seat);
            field(c, q, (x + 40, y, 8, 8), 0.4, true, &|x, y| { let i = Ink::new(t.trim, Stuff::Cloth); if (x + y) % 5 == 0 && (x - y).rem_euclid(5) == 0 || (x + y) % 8 == 0 { i.lit(-2.0) } else if (x - y).rem_euclid(4) == 0 { i.lit(-0.6) } else { i.lit(0.3) } });
        }
        _ => {}
    }
    tones(c, q, seat, 0, 0xC89848);
}

/// Two holes and an earth. There are shutters behind the holes, as the law requires, and a screw over each to keep the plate
/// on; it takes very little of any of them to make a face, and people have always seen one there.
pub(super) fn plug_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let cream = m.tints().second;
    visage::ground(&mut c, m, cream.scale(if m.on { 1.0 } else { 0.86 }), 0.016);
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let (dark, light) = (cream.scale(0.60), cream.mix(Rgb::WHITE, 0.6));
    // the edge of the moulding
    for i in 2..50 {
        for (x, y, up) in [(i, 2, true), (2, i, true), (i, 49, false), (49, i, false)] {
            c.over(x, y, if up { light } else { dark }, 0.55);
        }
    }
    // what a bad connection does
    let burnt = (0.22 * (m.age() - 1.0)).clamp(0.0, 0.8).max(if how == Feel::Hurt { 0.65 } else if how == Feel::Angry { 0.35 } else { 0.0 });
    let holes = [(15.5f32, 22.5f32), (36.5, 22.5)];
    for (cx, cy) in holes {
        disc(&mut c, (cx, cy + 1.0), (11.5, 11.0), &mut |c, x, y, d| if m.h(x as i64 / 2, y as i64 / 2) > d - 0.25 { c.over(x, y, Rgb::hex(0x2A1C14), burnt * (1.0 - d) * 1.1) });
        if st.blush > 0.1 {
            disc(&mut c, (cx, cy + 13.0), (5.0, 3.0), &mut |c, x, y, d| c.over(x, y, Rgb::hex(0xE0604A), 0.6 * st.blush * (1.0 - 0.5 * d)));
        }
    }
    for (i, (cx, cy)) in holes.into_iter().enumerate() {
        let side = i as f32 * 2.0 - 1.0;
        let gone = st.ruined[i] > 0.35;
        let lid = if gone { 1.0 } else { lid * awake(m, st) };
        let shut = lid < 0.12;
        let top = |px: f32| -7.0 + 14.0 * (1.0 - lid.min(1.0)) - slant * side * px * 0.62 + slant.abs() * 2.2;
        let low = 7.0 - 6.4 * ((st.squint[0] + st.squint[1]) * 0.5);
        disc(&mut c, (cx, cy), (8.2, 8.2), &mut |c, x, y, d| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if d > 0.86 { c.set(x, y, if px + py < -1.0 { dark } else { light }); return }
            let seen = !shut && py >= top(px) && py <= low;
            if !seen {
                // the shutter: grey, and a little further in than the plate
                let edge = !shut && (py - top(px)).abs() < 1.0 || shut && (py - 1.0).abs() < 0.8;
                c.set(x, y, if edge { cream.scale(0.34) } else if d > 0.74 && px + py < 0.0 { cream.scale(0.56) } else { cream.scale(0.80) });
                return;
            }
            let mut col = Rgb::hex(0x0E0C10).lerp(Rgb::hex(0x2A2226), (py + 7.0).max(0.0) / 26.0);
            // what is right at the back of it: a brass cheek on either side, and between them what she looks with
            let (qx, qy) = (px - g[0] * 2.6, py + g[1] * 2.6);
            if qx.abs() > 2.2 && qx.abs() < 3.8 && qy.abs() < 3.4 { col = m.tints().joint.scale(if qx < 0.0 { 0.80 } else { 0.52 }) }
            c.set(x, y, col);
            if gone { if m.h(x as i64, y as i64) < 0.2 { c.set(x, y, Rgb::hex(0x6A4A2A)) } } else if m.on && qx.abs() < 1.2 && qy.abs() < 1.8 { lamp(c, x, y, Rgb::hex(0x10201A).lerp(Rgb::hex(0xC8FFE0), glow)) }
        });
        // a screw over each, that turns with what she thinks
        let (sx, sy) = (cx + side * 0.6, 8.0 - 2.2 * st.brow[i]);
        disc(&mut c, (sx, sy), (3.0, 3.0), &mut |c, x, y, d| c.set(x, y, m.tints().joint.scale(if d > 0.78 { 0.52 } else if (x + y) % 5 == 0 { 1.10 } else { 0.94 })));
        let a = slant * side * -0.85 + if slant.abs() < 0.08 { side * 0.12 } else { 0.0 };
        stroke(&mut c, (sx - a.cos() * 4.4, sy - a.sin() * 4.4), (sx + a.cos() * 4.4, sy + a.sin() * 4.4), 1.8, Rgb::hex(0x2A2220));
        if m.on && st.tears > 0.05 {
            // it has got into her, as it gets into everything
            let far = (6.0 + 14.0 * st.tears) as i32;
            for j in 0..far {
                c.over((cx + side * 3.0) as i32, cy as i32 + 7 + j, Rgb::hex(0x6AAAD0), 0.72);
                c.over((cx + side * 3.0) as i32 + 1, cy as i32 + 7 + j, Rgb::hex(0xC8ECFA), 0.60);
            }
            let y = cy as i32 + 7 + (st.clock * 13.0) as i32 % far;
            lamp(&mut c, (cx + side * 3.0) as i32, y, Rgb::hex(0xE8FAFF));
        }
    }
    // the earth: round below when all is well, and round above when it is not
    let smile = if m.on { (st.smile + 0.16).min(1.0) } else { 0.1 };
    let (w, h) = (4.6 + 2.6 * st.wide + 1.4 * smile.max(0.0) - 1.6 * st.open * (1.0 - st.wide), 2.4 + 5.0 * st.open + 1.4 * smile.abs());
    let cy = 39.5;
    for y in (cy - h - 3.0) as i32..=(cy + h + 3.0) as i32 {
        for x in (26.0 - w - 2.0) as i32..=(26.0 + w + 2.0) as i32 {
            let (px, py) = ((x as f32 + 0.5 - 26.0) / w, (y as f32 + 0.5 - cy) / h);
            let flat = (1.0 - px * px).max(0.0).sqrt();
            let k = smile.clamp(-1.0, 1.0) * (1.0 - st.open);
            let (t, b) = (-flat * (1.0 - k.max(0.0) * 1.25), flat * (1.0 + k.min(0.0) * 1.25));
            let inside = px.abs() < 1.0 && py > t && py < b;
            let near = px.abs() < 1.0 + 1.2 / w && py > t - 1.3 / h && py < b + 1.3 / h;
            if inside {
                let teeth = st.teeth > 0.45 && m.on;
                c.set(x, y, if teeth && (x + if py > 0.0 { 1 } else { 0 }) % 3 == 0 { m.tints().joint } else { Rgb::hex(0x141014) });
            } else if near {
                c.set(x, y, if py < 0.0 { dark } else { light });
            }
        }
    }
    // the sign for it, and a neon that says there is something there
    for (y, w) in [(47, 4), (48, 2), (49, 1)] {
        for x in 26 - w..26 + w { c.over(x, y, dark, 0.8) }
    }
    for y in 6..10 {
        for x in 24..28 {
            if glow > 0.1 && (x > 24 && x < 27 || y > 6 && y < 9) { lamp(&mut c, x, y, Rgb::hex(0x3A1A10).lerp(Rgb::hex(0xFF8A4A), glow)) } else { c.set(x, y, Rgb::hex(0x4A2A20)) }
        }
    }
    if how == Feel::Hurt && m.on {
        // and that is what it looks like from outside
        let mut last = (22.0f32, 22.0f32);
        for i in 1..=6 {
            let to = (22.0 + 8.0 * i as f32 / 6.0, 22.0 + 7.0 * (m.h(i, (st.clock * 8.0) as i64) - 0.5));
            let n = 5;
            for j in 0..=n {
                let f = j as f32 / n as f32;
                lamp(&mut c, (last.0 + (to.0 - last.0) * f) as i32, (last.1 + (to.1 - last.1) * f) as i32, Rgb::hex(0xE8F4FF));
            }
            last = to;
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    c
}

// ------------------------------------------------------------------------------------------------ 4 bead

/// Next to nothing, as high up as somebody's face.
pub(super) static FLOAT: Mould = Mould {
    torso: &[[0.0, 2.6, 2.6, 2.6], [2.0, 4.0, 4.0, 4.0], [6.0, 9.6, 9.2, 9.2], [12.0, 9.6, 9.2, 9.2], [14.0, 4.0, 4.0, 4.0], [20.0, 2.6, 2.6, 2.6]],
    leg: &[[0.0, 0.6, 0.6, 0.6, 3.4], [26.0, 0.6, 0.6, 0.6, 3.4]],
    head: [8.8, 9.2, 8.8], shoulder: 43.5, hip: 40.0, crotch: 38.6, knee: 37.6, ankle: 36.4, joint: 1.6, reach: 5.6, foot: [9.0, 2.0], neck: 1.4, ..PLAIN
};
const DUCT: [(f32, f32); 4] = [(-6.7, -6.2), (6.7, -6.2), (-6.7, 6.2), (6.7, 6.2)];
const CAN: Unwrap = Unwrap { x: 0.0, y: 0.0, front: 14.0, side: 8.0 };
const BLUR: Cut = (0, 20, 14, 14);

pub(super) fn bead(k: &mut Kit) {
    match k.seat { Seat::Head => eye(k), Seat::Torso => frame(k), _ => {} }
}

fn eye(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let c = p(0.0, 7.0, 0.0);
    // a ball, in the colours of nothing in particular
    let r = 6.0;
    let prof: Vec<(f32, f32)> = (0..=8).map(|i| { let a = (i as f32 / 8.0 - 0.5) * PI * 0.96; (-a.sin() * r * g, a.cos() * r * g) }).collect();
    k.turned(c, Quat::IDENTITY, &prof, 16, (0.0, 46.0), 52.0, 13.0, 1.0, HEAD);
    if shell::open(&k.l) {
        k.ball(c, Vec3::splat(4.9 * g), Dab::Black, HEAD);
        k.cog(p(0.0, 7.0, 2.6), Vec3::Z, 3.6 * g, 0.7 * g, 9, Dab::Joint, HEAD);
        k.block(p(0.0, 9.6, 1.4), Vec3::new(5.0, 2.4, 4.4) * g, Quat::IDENTITY, 0.3 * g, Dab::Bone, HEAD);
        k.cable(&[p(-3.0, 9.0, -1.0), p(-4.6, 7.4, 1.4), p(-3.0, 4.6, 2.6)], 0.4 * g, 0, &|_| HEAD);
    }
    // the barrel, and the glass: it is nearly all of it glass
    hoop(k, p(0.0, 7.0, -4.6), Vec3::NEG_Z, &[(2.3 * g, 3.9 * g), (2.2 * g, 4.5 * g), (1.0 * g, 4.7 * g), (-0.4 * g, 5.0 * g), (-0.6 * g, 3.9 * g)], 16, Dab::Black, HEAD);
    ring(k, p(0.0, 7.0, -5.0), Vec3::NEG_Z, 4.95 * g, 0.4 * g, 0.5 * g, 16, Dab::Trim, HEAD);
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        k.plate(p(a.sin() * 4.72, 7.0 + a.cos() * 4.72, -6.0), Vec3::new(0.7, 0.42, 1.1) * g, Quat::from_rotation_z(-a), Dab::JointDark, HEAD);
    }
    dial(k, p(0.0, 7.0, -6.2), Vec2::splat(3.95 * g), 0.75 * g, 16);
    // a lid that does not shut, to keep the sun out of it
    for i in 0..7 {
        let t = |i: i32| (i as f32 / 7.0 - 0.5) * 2.5;
        let (a, b) = (t(i), t(i + 1));
        let m = (a + b) * 0.5;
        k.plate(p(m.sin() * 5.05, 7.0 + m.cos() * 5.05, -6.0), Vec3::new(2.05, 0.42, 3.6 - 1.4 * m * m) * g, Quat::from_rotation_z(-m) * rx(5.0), Dab::Shell, HEAD);
    }
    // what it turns in: two pins and a yoke
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 6.1, 7.0, 0.4), Vec3::X, 1.7 * g, 1.0 * g, 10, Dab::JointDark, Dab::Joint, HEAD);
        let y = [p(s * 6.9, 8.0, 0.4), p(s * 6.9, 4.4, 0.4), p(s * 5.2, 1.6, 0.4), p(s * 1.8, 0.5, 0.4)];
        for v in y.windows(2) {
            strap(k, v[0], v[1], Vec3::X * s + Vec3::NEG_Y * if v[1].y < y0 + 2.0 * g { 1.4 } else { 0.0 }, 1.9 * g, 0.55 * g, Dab::Second, HEAD);
        }
        k.lamp(p(s * 7.2, 7.0, 0.4), Vec3::X * s, 0.9 * g, HEAD);
    }
    k.hub(p(0.0, 0.3, 0.4), Vec3::Y, 2.5 * g, 1.1 * g, 12, Dab::Black, Dab::Black, HEAD);
    // two short ears
    for s in [1.0f32, -1.0] {
        if !lost(k, 3 + s as i64, 2.2) {
            k.rod(p(s * 2.9, 15.6, 6.2), p(s * 1.9, 12.2, 2.0), 0.18 * g, Dab::Black, HEAD);
            k.ball(p(s * 2.9, 15.6, 6.2), Vec3::splat(0.38 * g), Dab::Trim, HEAD);
        }
    }
}

fn frame(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let q = |y: f32, r: f32| slice(y * u, r * u, r * u, r * u, r * 0.58 * u);
    // ---- a flat can with a cell in it
    let (top, low) = (q(43.4, 2.7), q(39.6, 2.6));
    cased(k, CAN, &[(0.0, top), (2.0, q(42.7, 3.6)), (14.0, q(40.9, 3.8)), (20.0, low)], CHEST);
    k.lid_of(&top, 0.0, true, Dab::ShellLight, CHEST);
    k.lid_of(&low, 0.0, false, Dab::ShellDark, CHEST);
    k.block(p(0.0, 41.6, 4.4), Vec3::new(4.0, 2.6, 2.6) * u, Quat::IDENTITY, 0.4 * u, Dab::SecondDark, CHEST);
    for i in 0..4 {
        k.plate(p(-1.2 + 0.8 * i as f32, 42.2, 5.75), Vec3::new(0.5, 0.5, 0.1) * u, Quat::IDENTITY, if i < 3 { Dab::Glow } else { Dab::Glass }, CHEST);
    }
    // ---- four arms, and a fan in a hoop at the end of each
    for (i, (x, z)) in DUCT.into_iter().enumerate() {
        let c = p(x, 42.0, z);
        let d = v3(x, 0.0, z).normalize();
        strap(k, p(0.0, 41.9, 0.0) + d * 3.2 * u, c - d * 2.9 * u, Vec3::Y, 1.5 * u, 0.7 * u, Dab::Black, CHEST);
        let o = v3(d.z, 0.0, -d.x) * 0.45 * u + Vec3::Y * 0.45 * u;
        k.cable(&[p(0.0, 41.9, 0.0) + d * 3.4 * u + o, p(0.0, 42.1, 0.0) + d * 4.8 * u + o * 1.4, c - d * 2.9 * u + o], 0.18 * u, i % 3, &|_| CHEST);
        let from = k.b.v.len();
        // (tipped outward, all four of them: that is what keeps it upright)
        let lean = Quat::from_axis_angle(v3(z, 0.0, -x).normalize(), 0.26);
        hoop(k, c, Vec3::Y, &[(0.95 * u, 2.78 * u), (0.98 * u, 3.12 * u), (0.60 * u, 3.32 * u), (-0.75 * u, 2.98 * u), (-0.85 * u, 2.62 * u)], 14, Dab::Second, CHEST);
        ring(k, c - Vec3::Y * 0.25 * u, Vec3::Y, 3.14 * u, 0.26 * u, 0.42 * u, 14, if i < 2 { Dab::Trim } else { Dab::ShellDark }, CHEST);
        if lost(k, 10 + i as i64, 2.7) {
            // (three will do, if one does not mind going round)
            k.hub(c, Vec3::Y, 0.8 * u, 1.6 * u, 8, Dab::Rust, Dab::Rust, CHEST);
            turn(k, from, c, lean);
            continue;
        }
        // too quick to be seen: only that there is something there
        for j in 0..7 {
            let at = |j: i32, r: f32| { let a = j as f32 / 14.0 * TAU; (c + v3(a.sin() * r * u, 0.35 * u, -a.cos() * r * u), Vec2::new(BLUR.0 as f32 + 7.0 + a.sin() * r / 2.8 * 6.9, BLUR.1 as f32 + 7.0 - a.cos() * r / 2.8 * 6.9)) };
            let (a, b, e, m) = (at(j * 2, 2.75), at(j * 2 + 1, 2.75), at(j * 2 + 2, 2.75), at(0, 0.0));
            k.flat([m.0, a.0, b.0, e.0], [m.1, a.1, b.1, e.1], Vec3::Y, CHEST, WHITE);
        }
        k.cone(c + Vec3::Y * 0.7 * u, c - Vec3::Y * 0.8 * u, 0.55 * u, 0.85 * u, 8, Dab::JointDark, Dab::Joint, CHEST);
        // the guard over it, for fingers
        ring(k, c + Vec3::Y * 0.90 * u, Vec3::Y, 1.75 * u, 0.16 * u, 0.16 * u, 12, Dab::Black, CHEST);
        for j in 0..4 {
            let a = (j as f32 + 0.5) / 4.0 * PI;
            k.plate(c + Vec3::Y * 0.90 * u, Vec3::new(0.16, 0.16, 5.8) * u, Quat::from_rotation_y(a), Dab::Black, CHEST);
        }
        // port and starboard
        let s = x.signum();
        let at = c + v3(s * 3.2, 0.15, 0.0) * u;
        let n = k.b.v.len();
        k.block(at, Vec3::new(0.6, 0.6, 1.2) * u, Quat::IDENTITY, 0.2 * u, Dab::Glow, CHEST);
        recut(k, n, Dab::Glow, if s > 0.0 { 1 } else { 0 });
        turn(k, from, c, lean);
    }
    // ---- what hangs under it: something to stand on, a lamp, and a horn to tell people to stand still with
    for s in [1.0f32, -1.0] {
        rail(k, &[p(s * 2.4, 40.0, -1.8), p(s * 4.2, 36.2, -4.0), p(s * 4.2, 36.2, 4.0), p(s * 2.4, 40.0, 1.8)], 0.26 * u, Dab::JointDark, LEVEL);
        for z in [-4.0f32, 4.0] {
            k.hub(p(s * 4.2, 36.2, z), Vec3::Z, 0.44 * u, 1.3 * u, 8, Dab::Rubber, Dab::Rubber, LEVEL);
        }
    }
    let o = v3(0.0, -0.55, -0.84);
    k.cone(p(0.0, 38.6, -1.6) + o * 1.9 * u, p(0.0, 38.6, -1.6), 1.5 * u, 0.9 * u, 10, Dab::Shell, Dab::Black, LEVEL);
    let from = k.b.v.len();
    k.hub(p(0.0, 38.6, -1.6) + o * 1.95 * u, o, 1.15 * u, 0.2 * u, 10, Dab::Glow, Dab::Glow, LEVEL);
    recut(k, from, Dab::Glow, 2);
    k.cone(p(0.0, 38.6, 1.4) - o * 1.4 * u * v3(1.0, -1.0, 1.0), p(0.0, 39.2, 0.6), 1.3 * u, 0.6 * u, 8, Dab::Trim, Dab::Black, LEVEL);
    // ---- the cup the eye sits in
    let y = k.s.chin;
    if k.bare[0] {
        k.socket(p(0.0, 43.4, 0.2), Vec3::Y, 1.6 * u, CHEST);
    } else {
        k.cone(v3(0.0, y + 0.3 * u, 0.2 * u), p(0.0, 43.2, 0.2), 1.5 * u, 2.2 * u, 12, Dab::Rubber, Dab::Rubber, W::one(B::Neck));
    }
    shoulders(k, 3.7 * u, 1.0 * u, Dab::Second, CHEST);
}

pub(super) fn bead_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (dark, white) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Enamel));
    match seat {
        Seat::Head => {
            field(c, q, (0, 46, 52, 13), 0.2, false, &|x, y| {
                // front is at either end of the picture, and the back in the middle of it
                let mut i = if (9..=16).contains(&y) { white } else { dark };
                if y == 8 || y == 17 { i = dark.seam(0.3) }
                if y == 5 { i = Ink::new(t.trim, Stuff::Enamel) }
                if (9..=16).contains(&y) {
                    if x % 26 == 13 { i = i.seam(0.3) }
                    for (w, at) in [("FOR YOUR", 52), ("SAFETY", 52)] {
                        let row = if w == "SAFETY" { 0 } else { 100 };
                        if row == 0 && shell::written(w, x - at + shell::long(w) / 2, y - 11) { i = dark }
                    }
                }
                if y > 19 && (x / 2 + y) % 5 == 0 && !(20..84).contains(&x) { i.lit(-1.2) } else { i }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, CAN, 20, 0.4, &|s| {
                if s.y < 5 || s.y > 30 { return dark }
                if s.y == 5 || s.y == 30 { return dark.seam(0.4) }
                if s.side == 0 && (10..24).contains(&s.y) { let w = format!("{:02}", q.seed % 100); if shell::written(&w, (s.m + 7) / 2, (s.y - 12) / 2) { return white } }
                if s.side == 2 && s.y % 4 < 2 && s.m.abs() < 9 { return dark.lit(-2.6) }
                dark
            });
            field(c, q, BLUR, 0.0, true, &|x, y| {
                let (dx, dy) = (x as f32 - 13.5, y as f32 - 13.5);
                let (r, a) = (dx.hypot(dy), dy.atan2(dx));
                let s = (a * 3.0 + r * 0.42).sin();
                Ink::new(Rgb::hex(if r < 4.0 { 0x3A3E44 } else if s > 0.72 { 0x9AA0A6 } else if s > 0.2 { 0x5C6066 } else { 0x2A2D32 }), Stuff::Plastic).lit(if r > 12.0 { 1.0 } else { 0.0 })
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            swatches(c, q, seat, 0, &[(0xFF3A2E, Stuff::Lamp), (0x4AF07A, Stuff::Lamp), (0xFFF2D0, Stuff::Lamp)]);
        }
        _ => {}
    }
}

/// One eye, and nothing else to say it with: how wide the iris is, how the two shutters stand, and a ring of lamps round it
/// that go when it speaks.
pub(super) fn bead_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x0E0F12));
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let hue = match how { Feel::Angry | Feel::Hurt => Rgb::hex(0xFF2A1E), Feel::Afraid | Feel::Startled => Rgb::hex(0xFFF0C8), Feel::Sad | Feel::Weeping => Rgb::hex(0x7A9CFF), Feel::Glad | Feel::Fond => Rgb::hex(0xFFB84E), _ => m.tints().glow };
    let (cx, cy) = (26.0 + g[0] * 3.4, 26.0 - g[1] * 3.4);
    // the hole: small when it is frightened, whatever the light, and wide when there is something it would like to see
    let wide = match how { Feel::Afraid | Feel::Startled => 4.8 + 1.0 * (st.clock * 13.0).sin(), Feel::Glad | Feel::Fond => 12.6, Feel::Hurt => 4.4, Feel::Angry => 9.0, _ => 7.4 + 4.6 * st.pupil[0].clamp(0.0, 1.0) };
    let wide = if m.on { wide } else { 0.0 };
    // (`a` as the tube goes round: nought to their left, a quarter turn at the bottom)
    let ring = |a: f32| if !m.on { 0.0 } else { match how { Feel::Calm | Feel::Tired => 0.0, Feel::Sad | Feel::Weeping => (a.sin() * 1.6).clamp(0.0, 0.9), Feel::Glad | Feel::Fond => 0.9, Feel::Afraid | Feel::Startled => if ((a * 3.0 + st.clock * 21.0).sin()) > -0.2 { 1.0 } else { 0.25 }, Feel::Angry => 1.0, Feel::Hurt => if m.h((a * 4.0) as i64, (st.clock * 9.0) as i64) < 0.6 { 1.0 } else { 0.1 } } };
    let gone = st.ruined[0].max(st.ruined[1]) > 0.35;
    disc(&mut c, (26.0, 26.0), (26.0, 26.0), &mut |c, x, y, _| {
        let (px, py) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
        let r = px.hypot(py);
        if r > 21.0 {
            // black, and how far it is to whatever it is looking at, engraved round it; and in the black a tube, that nobody
            // sees until there is something the matter
            let a = py.atan2(px);
            if (21.4..23.4).contains(&r) && ring(a) > 0.05 { lamp(c, x, y, Rgb::hex(0x1A1416).lerp(hue, ring(a) * glow)); return }
            let tick = (a / TAU * 48.0).rem_euclid(1.0) < 0.36 && r > 23.0;
            c.set(x, y, if r > 25.0 { Rgb::hex(0x2A2C32) } else if tick { Rgb::hex(0xB8BCC2) } else { Rgb::hex(0x15161A) });
            return;
        }
        // glass, with what it is coated with showing on it like petrol on water
        let q = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
        let mut col = Rgb::hex(0x10131C).lerp(Rgb::hex(0x2C3350), (1.0 - r / 21.0).powi(2));
        if r > 17.4 { col = col.lerp(Rgb::hex(0x5A3A86), 0.55) } else if r > 15.6 { col = col.lerp(Rgb::hex(0x1E6A62), 0.50) }
        // seven blades
        let a = (y as f32 + 0.5 - cy).atan2(x as f32 + 0.5 - cx) + 0.4 + wide * 0.05;
        let seg = TAU / 7.0;
        let f = (a.rem_euclid(seg) - seg * 0.5).cos();
        let hole = wide * (seg * 0.5).cos() / f;
        if q < 14.6 {
            if q < hole {
                let k = (1.0 - q / hole.max(0.1)).clamp(0.0, 1.0);
                col = Rgb::hex(0x12060A).lerp(hue, (0.42 + 0.58 * k) * glow);
                if q < hole * 0.34 { col = col.lerp(Rgb::hex(0xFFF4E4), 0.55 * glow) }
                if glow > 0.05 && !gone { lamp(c, x, y, col); return }
                col = Rgb::hex(0x08080A);
            } else {
                let lead = ((a + q * 0.055).rem_euclid(seg) / seg - 0.5).abs() > 0.43;
                col = Rgb::hex(0x4A4E58).scale(if lead { 0.45 } else { 0.72 + 0.30 * ((a * 2.0).sin() * 0.5 + 0.5) });
            }
        }
        c.set(x, y, col);
    });
    // light on it, from a window that is not there
    if !gone {
        for (x, y, k) in [(17, 14, 0.9f32), (18, 14, 0.9), (16, 15, 0.9), (17, 15, 1.0), (18, 15, 0.8), (15, 16, 0.7), (16, 16, 0.9), (17, 16, 0.6), (35, 36, 0.5), (36, 36, 0.5), (35, 37, 0.4)] {
            c.over(x, y, Rgb::hex(0xF4F8FF), k * if m.on { 1.0 } else { 0.4 });
        }
    } else {
        visage::within(&mut c, m, &|x, y| 13.0 - (x - 26.0).hypot(y - 26.0));
    }
    // two shutters. One cannot frown with one eye; but they can be let down crooked
    let shell = m.tints().second;
    let lid = lid * awake(m, st);
    let squint = (st.squint[0] + st.squint[1]) * 0.5;
    let shut = lid < 0.12;
    for y in 3..49 {
        for x in 3..49 {
            let (px, py) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
            if px.hypot(py) > 21.2 { continue }
            let bow = 1.0 - (px / 21.0).powi(2);
            // down in the middle when it is angry, down at the ends when it is sad
            let top = -21.5 + 24.0 * (1.0 - lid.min(1.0)) + if slant > 0.0 { slant * (9.0 * (1.0 - (px.abs() / 21.0)) + 3.0) } else { -slant * (11.0 * (px.abs() / 21.0).powi(2) + 1.0) };
            let low = 21.5 - squint * (12.0 + 5.0 * bow * st.smile.max(0.0)) - if st.smile > 0.4 { 5.0 * bow } else { 0.0 } - (-st.smile).max(0.0) * 3.0;
            let (top, low) = if shut { (2.5 + if st.smile > 0.4 { -6.0 * bow } else { 1.6 * bow }, -30.0) } else { (top, low) };
            let (over, under) = (py < top, py > low || shut && py >= top);
            if over || under {
                let e = if over { top - py } else if shut { py - top } else { py - low };
                let mut col = shell.scale(if over { 0.92 } else { 0.76 });
                if e < 1.0 { col = Rgb::hex(0x16161A) } else if e < 2.0 { col = col.scale(1.08) } else if (e as i32) % 6 == 5 { col = col.scale(0.80) }
                if px.hypot(py) > 19.8 { col = col.scale(0.60) }
                c.set(x, y, col);
            }
        }
    }
    // the ring of lamps: so many of them are lit as there is left in the cell, and all of them run when it talks
    if m.on {
        let n = 24;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * TAU;
            let (x, y) = ((26.0 + a.sin() * 22.0) as i32, (26.0 - a.cos() * 22.0) as i32);
            let full = i as f32 / (n as f32) < m.charge.max(0.05);
            let loud = st.open * (0.5 + 0.5 * (i as f32 * 1.7 + st.clock * 23.0).sin());
            let v = if st.open > 0.06 { loud } else if full { 0.34 } else { 0.0 };
            if v > 0.05 { lamp(&mut c, x, y, Rgb::hex(0x201418).lerp(hue, v.min(1.0) * glow)); if v > 0.4 { lamp(&mut c, x + 1, y, Rgb::hex(0x201418).lerp(hue, v * 0.8 * glow)) } }
        }
        if st.tears > 0.05 {
            for j in 0..(8.0 + 12.0 * st.tears) as i32 {
                let y = 34 + j;
                c.over(26, y, Rgb::hex(0x8AC8F0), 0.8);
                if j == (st.clock * 14.0) as i32 % 16 { for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { c.set(26 + dx, y + dy, Rgb::hex(0xE4F8FF)) } }
            }
        }
    }
    if m.age() > 1.9 {
        for i in 0..(m.age() * 1.6) as i64 {
            let a = m.h(i, 5) * TAU;
            visage::crack(&mut c, m, (31.0, 20.0), (31.0 + a.cos() * 22.0, 20.0 + a.sin() * 22.0), 40 + i * 17, 0.9);
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ------------------------------------------------------------------------------------------------ binny

/// Wider at the top than at the bottom, so that whatever is in it comes out again when it is turned over.
pub(super) static BIN: Mould = Mould {
    torso: &[[0.0, 10.2, 10.2, 9.6], [1.4, 9.8, 9.6, 9.2], [17.0, 7.3, 7.0, 6.8], [20.0, 6.6, 6.2, 6.0]],
    arm: &[[0.0, 1.5, 2.2], [9.0, 1.4, 1.9], [10.0, 1.3, 1.7], [20.0, 1.1, 1.4]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 9.6], [12.5, 1.0, 1.0, 1.0, 9.6], [24.0, 1.0, 1.0, 1.0, 4.4], [26.0, 1.0, 1.0, 1.0, 4.4]],
    head: [17.4, 15.9, 17.0], shoulder: 36.6, hip: 9.0, crotch: 6.0, knee: 5.4, ankle: 6.8, joint: 4.4, elbow: 14.0, wrist: 24.4, hand: 3.4, reach: 12.6, foot: [18.2, 4.0], neck: 2.0,
};
const DRUM: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 16.0, side: 14.0 };
const LID: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 14.0, side: 12.0 };

pub(super) fn binny(k: &mut Kit) {
    match k.seat { Seat::Head => maw(k), Seat::Torso => bin(k), Seat::ArmL | Seat::ArmR => fork(k), _ => {} }
}

/// The lid of it, which is also the mouth of it: never quite shut, and there is always something still in there.
fn maw(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hf: f32, hb: f32, ch: f32| slice(y0 + y * g, hw * g, hf * g, hb * g, ch * g);
    // ---- the lower lip: a rim that goes over the edge of a bin, or stands by itself on a shelf
    let low = q(-0.5, 7.9, 7.9, 7.4, 1.3);
    k.band(&q(0.45, 7.9, 7.9, 7.4, 1.3), 0.0, 2.0 * g, Dab::Shell, HEAD);
    k.band(&q(1.3, 7.9, 7.9, 7.4, 1.3), 0.28 * g, 0.5 * g, Dab::ShellLight, HEAD);
    k.lid_of(&low, 0.0, false, Dab::Black, HEAD);
    k.hub(p(0.0, -0.5, 0.2), Vec3::Y, 2.9 * g, 0.9 * g, 10, Dab::JointDark, Dab::JointDark, HEAD);
    k.hub(p(0.0, -0.8, 0.2), Vec3::Y, 2.1 * g, 0.5 * g, 10, Dab::Rubber, Dab::Black, HEAD);
    // what is behind it: dark, with the living picture of a mouth across the front
    k.hull(p(0.0, 0.0, 0.0), Quat::IDENTITY, &[[6.4 * g, 6.6 * g, 5.4 * g, 0.0, 0.9 * g], [1.2 * g, 7.4 * g, 6.9 * g, 0.0, 0.0]], 0.22, Dab::Black, &|_| HEAD);
    let e = |x: f32, y: f32| p(x, y, -7.0 + (y - 1.2) * 0.28);
    k.screen([e(6.7, 5.9), e(-6.7, 5.9), e(-7.2, 1.2), e(7.2, 1.2)], [0.0, 1.0], [0.53, 0.90]);
    // ---- and the upper one, hung at the back and held up in front
    let from = k.b.v.len();
    let c = |y: f32| y;
    cased(k, LID, &[(0.0, q(c(9.6), 4.6, 3.4, 4.6, 1.4)), (2.6, q(c(8.9), 6.6, 5.6, 6.2, 1.6)), (5.4, q(c(7.3), 7.8, 7.4, 7.2, 1.5)), (11.6, q(c(3.4), 8.2, 8.3, 7.7, 1.4)), (13.0, q(c(2.6), 8.4, 8.5, 7.8, 1.4))], HEAD);
    k.lid_of(&q(9.6, 4.6, 3.4, 4.6, 1.4), 0.0, true, Dab::ShellLight, HEAD);
    k.lid_of(&q(2.7, 8.3, 8.4, 7.7, 1.4), 0.0, false, Dab::Black, HEAD);
    k.band(&q(3.0, 8.4, 8.5, 7.8, 1.4), 0.24 * g, 0.8 * g, Dab::ShellLight, HEAD);
    let w = |x: f32, y: f32| p(x, y, -8.30 - (3.4 - y) * 0.02 + (y - 3.4) * 0.235 - 0.12);
    let n = k.f.v.len();
    k.screen([w(6.5, 7.25), w(-6.5, 7.25), w(-6.9, 3.5), w(6.9, 3.5)], [0.0, 1.0], [0.06, 0.40]);
    // a bar along the front of it to lift it by
    for s in [1.0f32, -1.0] {
        k.block(p(s * 5.6, 8.0, -7.3), Vec3::new(0.9, 0.9, 1.6) * g, Quat::IDENTITY, 0.2 * g, Dab::JointDark, HEAD);
    }
    k.rod(p(-5.8, 8.1, -8.1), p(5.8, 8.1, -8.1), 0.42 * g, Dab::JointDark, HEAD);
    let hinge = p(0.0, 2.4, 7.2);
    let open = rx(17.0);
    turn(k, from, hinge, open);
    k.f.v[n..].iter_mut().for_each(|v| v.p = hinge + open * (v.p - hinge));
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 5.0, 2.2, 7.9), Vec3::X, 0.8 * g, 3.2 * g, 8, Dab::JointDark, Dab::Joint, HEAD);
    }
    // ---- and when nobody has washed it for a year
    if shell::age(&k.l) > 1.5 {
        let n = (shell::age(&k.l) * 2.4) as usize;
        for i in 0..n {
            let a = i as f32 * 2.4 + k.r.f32();
            let b = [B::Ahoge, B::LockL2, B::LockR2, B::Tail2][i % 4];
            let at = p(a.sin() * (6.0 + 2.5 * k.r.f32()), 10.5 + 3.0 * k.r.f32(), a.cos() * 6.0);
            k.plate(at, Vec3::new(0.46, 0.40, 0.70) * g, ry(a * 57.0), Dab::Black, W::one(b));
            for s in [1.0f32, -1.0] {
                k.plate(at + v3(s * 0.40, 0.26, 0.0) * g, Vec3::new(0.62, 0.08, 0.36) * g, ry(a * 57.0) * rz(s * 24.0), Dab::SecondDark, W::one(b));
            }
        }
    }
}

fn bin(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let q = |y: f32, hw: f32, hf: f32, hb: f32, ch: f32| slice(y * u, hw * u, hf * u, hb * u, ch * u);
    // ---- two wheels as on any dustbin, two small ones to steer by, and two behind that nobody notices
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, SHIN);
        wheel(k, c, s, c.y, 2.2 * u, Hub::Disc(5), (Dab::Rubber, Dab::SecondDark, Dab::Joint), w);
        let (c, w) = axle(k, s, TOE);
        castor(k, c, 6.6 * u, c.y, 1.4 * u, Dab::JointDark, w);
        castor(k, p(s * 4.4, 2.0, 6.4), 6.6 * u, 2.0 * u, 1.4 * u, Dab::JointDark, LEVEL);
        strap(k, p(s * 7.7, 9.6, 1.8), p(s * 7.7, 4.6, 0.0), Vec3::X, 2.6 * u, 0.6 * u, Dab::JointDark, LEVEL);
    }
    k.rod(p(-9.4, 5.4, 0.0), p(9.4, 5.4, 0.0), 0.7 * u, Dab::JointDark, LEVEL);
    k.block(p(0.0, 5.9, 0.0), Vec3::new(11.0, 0.9, 15.0) * u, Quat::IDENTITY, 0.2 * u, Dab::JointDark, LEVEL);
    // a bar to put one's foot on
    rail(k, &[p(4.6, 6.0, -6.4), p(4.6, 5.2, -9.0), p(-4.6, 5.2, -9.0), p(-4.6, 6.0, -6.4)], 0.42 * u, Dab::JointDark, LEVEL);
    // ---- the bin, with ribs down it, and a comb along the front for whatever tips it
    if shell::open(&k.l) {
        cage(k, (6.6 * u, 6.4 * u, 6.2 * u), (7.0 * u, 33.0 * u), 0.7 * u, CHEST);
        for (x, y, z, r, d) in [(-2.0f32, 11.0f32, 0.0f32, 4.6f32, Dab::Black), (2.6, 14.0, -1.6, 4.2, Dab::Rubber), (-1.4, 19.0, 1.0, 5.0, Dab::Black), (2.0, 24.0, 0.8, 4.8, Dab::Rubber)] {
            k.ball(p(x, y, z), Vec3::new(r, r * 0.8, r) * u, d, CHEST);
        }
    }
    let rim = q(36.6, 10.4, 10.3, 9.8, 1.7);
    cased(k, DRUM, &[(0.0, rim), (1.0, q(35.2, 10.4, 10.3, 9.8, 1.7)), (1.3, q(34.8, 9.7, 9.5, 9.1, 1.6)), (13.0, q(21.0, 8.4, 8.1, 7.8, 1.5)), (25.0, q(7.4, 7.1, 6.7, 6.5, 1.3)), (26.0, q(6.4, 6.3, 5.9, 5.8, 1.2))], CHEST);
    k.lid_of(&q(6.4, 6.3, 5.9, 5.8, 1.2), 0.0, false, Dab::ShellDark, CHEST);
    k.band(&q(35.9, 10.4, 10.3, 9.8, 1.7), 0.30 * u, 0.8 * u, Dab::ShellLight, CHEST);
    for x in [-6.6f32, -3.3, 0.0, 3.3, 6.6] {
        k.wedge(p(x, 33.9, -10.2), Vec3::new(0.7, 2.0, 1.7) * u, Quat::IDENTITY, Vec2::new(1.0, 0.2), Dab::ShellDark, CHEST);
    }
    for s in [1.0f32, -1.0] {
        for (z, d) in [(-4.4f32, 0.0f32), (4.4, 0.0)] {
            strap(k, p(s * 9.75, 34.4, z + d), p(s * 7.4, 9.4, z * 0.8), Vec3::X * s, 1.1 * u, 0.7 * u, Dab::Shell, CHEST);
        }
    }
    // the bar at the back that it was wheeled about by, in the days when somebody wheeled it
    for s in [1.0f32, -1.0] {
        k.block(p(s * 5.0, 34.0, 10.6), Vec3::new(1.2, 1.6, 3.2) * u, Quat::IDENTITY, 0.3 * u, Dab::Shell, CHEST);
    }
    k.rod(p(-5.4, 34.0, 11.8), p(5.4, 34.0, 11.8), 0.6 * u, Dab::Black, CHEST);
    // ---- and what is in it. Whoever's head stands on this stands in that
    rubbish(k, &p, u);
    let y = k.s.chin;
    if k.bare[0] {
        k.hub(p(0.0, 33.4, 0.2), Vec3::Y, 2.4 * u, 3.6 * u, 10, Dab::JointDark, Dab::JointDark, CHEST);
        k.socket(p(0.0, 35.2, 0.2), Vec3::Y, 2.1 * u, CHEST);
    } else {
        k.hub(v3(0.0, (y + 32.0 * u) * 0.5 + 0.3 * u, 0.2 * u), Vec3::Y, 1.9 * u, y - 32.0 * u + 0.6 * u, 10, Dab::JointDark, Dab::JointDark, W::one(B::Neck));
        k.hub(p(0.0, 34.2, 0.2), Vec3::Y, 2.5 * u, 1.6 * u, 10, Dab::Black, Dab::Black, CHEST);
    }
    shoulders(k, 9.4 * u, 2.2 * u, Dab::Joint, CHEST);
}
/// Sacks, tins, a bottle, yesterday's paper; and in one of three old ones, a hand.
fn rubbish(k: &mut Kit, p: &dyn Fn(f32, f32, f32) -> Vec3, u: f32) {
    let heap = k.b.v.len();
    k.plate(p(0.0, 32.2, 0.0), Vec3::new(17.6, 0.8, 17.0) * u, Quat::IDENTITY, Dab::Black, CHEST);
    for (i, (x, z, r, d)) in [(-5.4f32, -4.6f32, 3.8f32, Dab::Black), (5.2, -5.0, 3.4, Dab::Rubber), (5.4, 4.2, 3.9, Dab::Black), (-5.0, 4.8, 3.6, Dab::Rubber), (0.4, 6.0, 2.8, Dab::Black)].into_iter().enumerate() {
        let from = k.b.v.len();
        let c = p(x, 33.2, z);
        k.dome(c, Vec3::new(r, r * 0.78, r * 0.92) * u, Quat::IDENTITY, -0.2, 0.92, 3, 8, d, CHEST);
        k.cone(c + v3(0.0, r * 1.02, 0.0) * u, c + v3(0.0, r * 0.62, 0.0) * u, 0.9 * u, 0.4 * u, 6, d, d, CHEST);
        turn(k, from, c, ry(i as f32 * 47.0) * rx(9.0));
    }
    k.hub(p(1.8, 35.2, -6.6), v3(0.8, 0.45, 0.3), 1.2 * u, 3.0 * u, 10, Dab::Joint, Dab::JointDark, CHEST);
    let from = k.b.v.len();
    k.lathe(p(-1.8, 34.4, -5.6), rz(38.0) * rx(20.0), &[(5.2, 0.42), (3.6, 0.42), (2.6, 1.1), (0.0, 1.1)].map(|(y, r)| (y * u, r * u)), 8, Dab::Shell, CHEST);
    recut(k, from, Dab::Shell, 0);
    let from = k.b.v.len();
    for (x, z, a) in [(-7.4f32, 0.2f32, 12.0f32), (7.6, -0.6, -20.0)] {
        k.plate(p(x, 35.0, z), Vec3::new(3.4, 0.5, 5.2) * u, ry(a) * rz(x * -5.0), Dab::Second, CHEST);
    }
    recut(k, from, Dab::Second, 1);
    if shell::age(&k.l) > 0.8 && crate::rng::hash01(k.l.seed as u64, &[7]) < 0.4 {
        // (it does not move; whoever had it has another by now, or does without)
        let from = k.b.v.len();
        let c = p(-3.4, 35.4, 1.6);
        k.block(c, Vec3::new(1.5, 2.6, 1.0) * u, Quat::IDENTITY, 0.25 * u, Dab::Second, CHEST);
        for (i, (h, a)) in [(2.0f32, 8.0f32), (2.4, 2.0), (2.2, -4.0), (1.6, -12.0)].into_iter().enumerate() {
            let b = c + v3(-0.60 + 0.40 * i as f32, 1.2, 0.0) * u;
            k.block(b + v3(-a * 0.02, h * 0.5, 0.0) * u, Vec3::new(0.34, h, 0.44) * u, rz(a) * rx(-14.0), 0.1 * u, Dab::Second, CHEST);
        }
        k.block(c + v3(0.95, 0.9, 0.0) * u, Vec3::new(0.4, 1.5, 0.44) * u, rz(-42.0), 0.1 * u, Dab::Second, CHEST);
        recut(k, from, Dab::Second, 2);
        turn(k, from, c, rz(16.0) * ry(30.0));
    }
    // (it is always a little too full)
    k.b.v[heap..].iter_mut().for_each(|v| v.p.y += 1.3 * u);
}

/// Half of a fork-lift: a beam with a ram along it, an upright, and a tine to put under things.
fn fork(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, _, th] = a.upper;
    let x = Vec3::X * side;
    let (c, e, w) = (a.shoulder, a.elbow, a.wrist);
    k.knuckle(c, Vec3::X, 1.9 * u, 3.4 * u, W::one(up));
    strap(k, c + x * 0.9 * u, e + x * 0.9 * u, x, 2.5 * u, 0.9 * u, Dab::Joint, W::one(up));
    strap(k, c - x * 0.7 * u, e - x * 0.7 * u, x, 2.1 * u, 0.6 * u, Dab::JointDark, W::one(up));
    k.piston(c + v3(0.0, -1.6, 1.8) * u, e + v3(0.0, 2.2, 1.6) * u, 0.75 * u, W::one(up), W::one(fo));
    cord(k, &[c + v3(0.0, 0.4, 1.9) * u, c + v3(side * 1.4, -2.0, 2.9) * u, c + v3(side * 0.8, -4.4, 2.4) * u, c + v3(0.0, -5.4, 1.9) * u], 0.32 * u, 5, Dab::Rubber, &|_| W::one(up));
    k.knuckle(e, Vec3::X, 1.5 * u, 3.2 * u, W::one(fo));
    // the upright, painted so that people see it coming
    let g = a.hand / 3.4;
    k.block((e + w) * 0.5 - Vec3::Y * 0.4 * u, Vec3::new(1.5 * u, (e.y - w.y) - 0.6 * u, 2.2 * u), Quat::IDENTITY, 0.25 * u, Dab::Trim, W::one(fo));
    for i in 0..4 {
        let y = e.y + (w.y - e.y) * (0.26 + 0.17 * i as f32);
        for s in [1.0f32, -1.0] {
            k.plate(v3(e.x + s * 0.78 * u, y, 0.0), Vec3::new(0.06, 0.95, 2.9) * u, rx(s * side * 34.0), Dab::Black, W::one(fo));
        }
        k.plate(v3(e.x, y, -1.13 * u), Vec3::new(1.5, 0.9, 0.06) * u, Quat::IDENTITY, Dab::Black, W::one(fo));
    }
    k.hub(w, Vec3::X, 1.15 * g, 2.0 * g, 10, Dab::JointDark, Dab::Joint, W::one(ha));
    // a left one on the right points the same way: forward is forward
    let hw = W::one(ha);
    k.block(w - Vec3::Y * 1.5 * g, Vec3::new(2.3, 2.4, 1.6) * g, Quat::IDENTITY, 0.25 * g, Dab::Joint, hw);
    k.hull(w - Vec3::Y * 2.7 * g, rx(90.0), &[[0.9 * g, 1.15 * g, 0.42 * g, 0.0, 0.0], [-4.0 * g, 1.15 * g, 0.40 * g, 0.0, 0.0], [-8.0 * g, 0.95 * g, 0.26 * g, 0.0, 0.10 * g]], 0.24, Dab::JointDark, &|_| hw);
    k.hull(w - Vec3::Y * 2.7 * g, rx(90.0), &[[-7.9 * g, 0.97 * g, 0.27 * g, 0.0, 0.10 * g], [-9.6 * g, 0.55 * g, 0.12 * g, 0.0, 0.20 * g]], 0.24, Dab::Joint, &|_| hw);
    // a catch, so that what has been picked up stays picked up
    k.block(w + v3(0.0, -1.3 * g, -1.5 * g), Vec3::new(0.7, 1.7, 0.6) * g, rx(24.0), 0.15 * g, Dab::JointDark, W::one(th));
}

pub(super) fn binny_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (green, cream) = (Ink::new(t.shell, Stuff::Plastic), Ink::new(t.second, Stuff::Enamel));
    let gold = Ink::new(Rgb::hex(0xD8A93A), Stuff::Enamel);
    let red = Ink::new(Rgb::hex(0xA8302A), Stuff::Enamel);
    let old = shell::age(q.l);
    let n = |a: i32, b: i32| crate::rng::hash01(q.seed ^ 0xB1, &[a as i64, b as i64]);
    // whatever has run down it, from wherever somebody missed
    let run = |x: i32, y: i32, i: Ink| -> Ink {
        let (l, h) = (n(x / 2, 1), n(x / 2, 2));
        let (from, far) = ((h * 6.0) as i32, (l * 30.0 * (0.3 + 0.35 * old)) as i32);
        if old > 0.3 && l < 0.10 + 0.07 * old && y > from && y < from + far { Ink { c: i.c.mix(Rgb::hex([0x4A3A22, 0x6A5A2A, 0x3A2A1E][(h * 2.99) as usize]), 0.55), ..i } } else { i }
    };
    match seat {
        Seat::Head => {
            round(c, q, LID, 13, 0.4, &|s| {
                if s.y > 23 { return green.lit(-0.8) }
                if s.side == 2 && shell::written("NO 14", s.m + 10, s.y - 13) { return cream }
                let i = if s.side % 2 == 1 && s.m.rem_euclid(6) == 0 && s.y > 5 { green.lit(-1.4) } else if s.side % 2 == 1 && s.m.rem_euclid(6) == 1 && s.y > 5 { green.lit(0.9) } else { green };
                run(s.m + 40 * s.side as i32, s.y, i)
            });
            q.dabs(c, seat, Stuff::Plastic, t.trim);
        }
        Seat::Torso => {
            round(c, q, DRUM, 26, 0.7, &|s| {
                let (m, y) = (s.m, s.y);
                let mut i = green;
                if y < 3 { return green.lit(0.5) }
                if y == 3 { return green.lit(-1.8) }
                if s.side == 0 {
                    // the arms of the borough: an anchor, for a river that was put in a pipe
                    if within(m, y, (-6, 9, 13, 16)) {
                        let (dx, dy) = (m, y - 9);
                        let half = if dy < 9 { 6 } else { 6 - (dy - 9) * 6 / 7 };
                        if dx.abs() <= half {
                            i = if dx.abs() == half || dy == 0 || dy == 15 { gold } else if dy < 4 { red } else if shell::badge(Badge::Anchor, 0, dx + 3, dy - 5) > 0 { gold } else { cream };
                            if dy < 4 && dy > 0 && dx.rem_euclid(3) == 1 && dy == 2 { i = gold }
                        }
                    }
                    for (j, w) in ["NO HOT", "ASHES"].into_iter().enumerate() {
                        if shell::written(w, m + shell::long(w) / 2, y - 31 - j as i32 * 7) { i = cream }
                    }
                } else if s.side == 2 {
                    if within(m, y, (-9, 16, 18, 12)) { i = if line(m, y, (-9, 16, 18, 12)) < 0.3 { green.lit(-1.6) } else if shell::written(&format!("{:04}", q.seed % 10000), m + 7, y - 19) { cream } else { green } }
                }
                // one panel of it came off another, some time ago
                if old > 1.6 && s.side == 3 && within(m, y, (-9, 30, 18, 14)) { i = Ink::new(Rgb::hex(0x7A6A4A), Stuff::Plastic).seam(line(m, y, (-9, 30, 18, 14))) }
                run(m + 40 * s.side as i32, y - 4, i)
            });
            q.dabs(c, seat, Stuff::Plastic, t.trim);
            swatches(c, q, seat, 0, &[(0x3E6A4A, Stuff::Glass), (0xD8D4C4, Stuff::Cloth), (0xD9D6D5, Stuff::Porcelain)]);
        }
        Seat::ArmL | Seat::ArmR => q.dabs(c, seat, Stuff::Enamel, t.trim),
        _ => {}
    }
}

/// Two lamps on a lid, and the dark under it.
pub(super) fn binny_face(m: &Mask, st: &FaceState) -> Canvas {
    let t = m.tints();
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, t.shell, 0.024);
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * awake(m, st);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        // off a bicycle, both of them, and not the same one
        let (cx, cy) = (26.0 + side * 12.0, 12.0);
        let gone = st.ruined[i] > 0.35 || m.age() > 3.3 && i == (m.seed % 2) as usize;
        let shut = lid < 0.12;
        let sq = (st.squint[0] + st.squint[1]) * 0.5;
        // (the picture is stretched across, so that what is round on the lid is narrow here)
        disc(&mut c, (cx, cy), (7.6, 8.6), &mut |c, x, y, d| {
            let (px, py) = ((x as f32 + 0.5 - cx) * 1.13, y as f32 + 0.5 - cy);
            if d > 0.84 { c.set(x, y, t.joint.scale(if px + py < -2.0 { 1.10 } else if px + py > 5.0 { 0.50 } else { 0.76 })); return }
            let top = -7.4 + 14.8 * (1.0 - lid.min(1.0)) - slant * side * px * 0.66 + slant.abs() * 2.4;
            let low = 7.4 - 6.4 * sq;
            let lie = if st.smile > 0.4 { px * px * 0.07 - 1.6 } else { 1.0 };
            if shut || py < top || py > low {
                let edge = if shut { (py - lie).abs() < 0.9 } else { (py - top).abs() < 1.1 || (py - low).abs() < 0.9 };
                c.set(x, y, if edge { t.shell.scale(0.30) } else { t.shell.scale(if py < top { 1.22 } else { 0.92 }) });
                return;
            }
            let (qx, qy) = (px - g[0] * 2.8, py + g[1] * 2.8);
            // ribbed glass
            let rib = if (px as i32).rem_euclid(3) == 0 { 0.86 } else { 1.0 };
            let col = Rgb::hex(0x3A342A).lerp(Rgb::hex(if i == 0 { 0xFFD890 } else { 0xFFC070 }), if gone { 0.0 } else { glow }).scale(rib * (1.0 - 0.22 * d));
            if gone { c.set(x, y, if m.h(x as i64 / 2, y as i64 / 2) < 0.4 { Rgb::hex(0x9A9A90) } else { Rgb::hex(0x14120E) }) }
            else if m.on && qx.hypot(qy) < 2.9 + 0.8 * st.pupil[i] { c.set(x, y, if qx < -0.8 && qy < -0.8 && qx > -2.2 { Rgb::hex(0xFFF8E8) } else { Rgb::hex(0x16120E) }) }
            else if glow > 0.05 { lamp(c, x, y, col) } else { c.set(x, y, Rgb::hex(0x6E6A5C).scale(rib)) }
        });
        if m.on && st.tears > 0.05 {
            for j in 0..(9.0 * st.tears.min(1.0)) as i32 { c.over((cx + side * 3.0) as i32, 19 + j, Rgb::hex(0xA8A060), 0.8); }
        }
    }
    // ---- the mouth: what one sees between two lips, and it is not empty
    let black = Rgb::hex(0x0E0D0C);
    let smile = if m.on { st.smile + 0.10 } else { -0.05 };
    let open = if m.on { st.open } else { 0.0 };
    for y in 26..48 {
        for x in 0..FACE {
            let u = (x as f32 + 0.5 - 26.0) / 26.0;
            let (py, bow) = (y as f32 + 0.5 - 37.0, 1.0 - u * u);
            // the corners go up, or down
            let lift = smile * 7.0 * (u * u - 0.35);
            let (hi, lo) = (-3.6 - 5.4 * open * bow - lift - 1.2 * st.wide * bow, 3.4 + 4.6 * open * bow - lift + if smile < -0.2 { 0.6 } else { 0.0 });
            let near = u.abs() > 0.95;
            if near || py < hi || py > lo {
                // (it is dark behind the lips as well)
                let e = if py < hi { hi - py } else { py - lo };
                c.set(x, y, if !near && e < 1.6 { t.shell.scale(1.30) } else if !near && e < 3.0 { t.shell.scale(0.80) } else { Rgb::hex(0x141814) });
                continue;
            }
            let mut col = black;
            // what has not gone down yet: a tin, a crust, the news
            let bed = lo - 2.0 - 1.6 * (u * 9.0 + 1.0).sin().abs() - 1.4 * m.h((x / 4) as i64, 11);
            if py > bed { col = [Rgb::hex(0x8A8F92), Rgb::hex(0xB8A67A), Rgb::hex(0x6A3A2A), Rgb::hex(0xD8D2C0), Rgb::hex(0x44603C)][(m.h((x / 4) as i64, 12) * 4.99) as usize].scale(if py < bed + 1.0 { 0.95 } else { 0.62 }) }
            if st.teeth > 0.45 && m.on && (py < hi + 2.6 || py > lo - 2.6) && x % 5 != 0 { col = t.joint.scale(if py < hi + 2.6 { 1.0 } else { 0.8 }) }
            c.set(x, y, col);
        }
    }
    if how == Feel::Glad && m.on || open > 0.3 {
        // yesterday's paper makes as good a tongue as any
        disc(&mut c, (27.0, 41.0 + 2.0 * open), (8.0, 2.8), &mut |c, x, y, d| c.set(x, y, if d > 0.8 { Rgb::hex(0x9A9484) } else if y % 2 == 0 && x % 4 != 0 { Rgb::hex(0x8A8678) } else { Rgb::hex(0xDDD8C8) }));
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ------------------------------------------------------------------------------------------------ sandwich

/// Hardly anybody, between two boards.
pub(super) static BOARDS: Mould = Mould {
    torso: &[[0.0, 5.0, 3.6, 3.6], [1.0, 7.2, 5.0, 5.0], [18.0, 7.3, 6.4, 6.4], [20.0, 4.6, 3.4, 3.4]],
    arm: &[[0.0, 1.05, 1.15], [3.0, 1.15, 1.25], [9.0, 1.0, 1.1], [11.0, 1.05, 1.15], [18.0, 0.95, 1.05], [20.0, 0.9, 1.0]],
    leg: &[
        [0.0, 1.5, 1.7, 1.7, 2.7], [2.0, 1.6, 1.8, 1.8, 2.7], [11.0, 1.35, 1.45, 1.45, 2.7], [12.5, 1.2, 1.2, 1.2, 2.7],
        [14.0, 1.35, 1.4, 1.5, 2.7], [18.0, 1.55, 1.6, 1.8, 2.7], [23.5, 1.7, 1.8, 1.9, 2.7], [24.5, 1.0, 1.0, 1.0, 2.7], [26.0, 1.0, 1.0, 1.0, 2.7],
    ],
    head: [12.8, 12.6, 13.6], shoulder: 39.8, hip: 22.6, crotch: 20.6, knee: 12.4, ankle: 2.8, joint: 1.9, elbow: 11.4, wrist: 19.8, hand: 4.3, reach: 8.9, foot: [9.2, 4.0], neck: 1.3,
};
/// The two bills, laid on their sides: thirty texels long and twenty-one wide.
const BILLS: [(i32, i32); 2] = [(68, 25), (98, 25)];
const PLY: Unwrap = Unwrap { x: 0.0, y: 0.0, front: 13.0, side: 1.0 };
const AMP: Unwrap = Unwrap { x: 28.0, y: 0.0, front: 5.0, side: 3.0 };
const HORN: (f32, f32) = (0.0, 46.0);

pub(super) fn sandwich(k: &mut Kit) {
    match k.seat { Seat::Head => horn(k), Seat::Torso => boards(k), Seat::ArmL | Seat::ArmR => sleeve(k), Seat::LegL | Seat::LegR => trouser(k) }
}

/// A loudhailer. There is nothing to it but the mouth, a grip to hold it up by, and two lamps to say that it is on.
fn horn(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let o = p(0.0, 7.0, 0.0);
    let back = along(Vec3::Z);
    k.turned(o, back, &[(3.0 * g, 1.75 * g), (1.4 * g, 1.85 * g), (-0.6 * g, 2.35 * g), (-2.6 * g, 3.30 * g), (-4.4 * g, 4.75 * g), (-5.6 * g, 6.05 * g)], 14, HORN, 52.0, 13.0, 1.0, HEAD);
    // rolled over at the edge, and a rubber on it for when it is put down hard
    hoop(k, o, Vec3::NEG_Z, &[(6.4 * g, 5.95 * g), (6.3 * g, 6.45 * g), (5.5 * g, 6.50 * g), (5.3 * g, 5.95 * g)], 14, Dab::Trim, HEAD);
    // what one sees down the throat of it, and something dark at the back of that
    dial(k, o - Vec3::Z * 5.7 * g, Vec2::splat(5.98 * g), -3.0 * g, 14);
    hoop(k, o, Vec3::NEG_Z, &[(5.5 * g, 5.80 * g), (3.1 * g, 3.10 * g), (2.1 * g, 0.1 * g), (3.1 * g, 3.10 * g)], 14, Dab::Black, HEAD);
    // the works, behind: a drum, a knob, and a button that is only for emergencies
    k.lathe(o, back, &[(6.4, 1.5), (6.2, 2.4), (5.2, 2.9), (3.2, 2.9), (2.8, 2.0)].map(|(y, r)| (y * g, r * g)), 12, Dab::Shell, HEAD);
    k.hub(o + v3(0.0, 0.0, 6.5) * g, Vec3::Z, 0.95 * g, 0.7 * g, 10, Dab::Black, Dab::Joint, HEAD);
    for s in [1.0f32, -1.0] {
        k.hub(o + v3(s * 2.8, 0.6, 4.2) * g, Vec3::X, 0.7 * g, 0.7 * g, 8, if s > 0.0 { Dab::Trim } else { Dab::Black }, if s > 0.0 { Dab::Trim } else { Dab::Joint }, HEAD);
    }
    // a strap over the top, that somebody ought to have had round their neck
    let strap_at = [p(0.0, 9.7, 5.0), p(0.0, 11.9, 4.0), p(0.0, 12.9, 0.8), p(0.0, 13.1, -2.4), p(0.0, 12.4, -4.5)];
    for v in strap_at.windows(2) {
        strap(k, v[0], v[1], Vec3::Y, 1.1 * g, 0.24 * g, Dab::Own, HEAD);
    }
    k.hub(p(0.0, 12.3, -4.6), Vec3::X, 0.4 * g, 1.6 * g, 8, Dab::Joint, Dab::Joint, HEAD);
    // the grip that he stands on
    let q = [p(0.0, 4.9, 4.4), p(0.0, 2.6, 2.6), p(0.0, 0.0, 0.6)];
    for (v, t) in q.windows(2).zip([2.4f32, 2.6]) {
        k.block((v[0] + v[1]) * 0.5, Vec3::new(2.0 * g, (v[0] - v[1]).length() * 1.16, t * g), facing(v[0] - v[1], Vec3::NEG_Z), 0.4 * g, Dab::Black, HEAD);
    }
    k.block(p(0.0, 3.1, 1.2), Vec3::new(0.9, 2.2, 0.8) * g, rx(-38.0), 0.2 * g, Dab::Trim, HEAD);
    cord(k, &[p(0.6, 1.2, 1.9), p(2.0, 1.8, 3.6), p(2.6, 4.0, 4.6), p(2.0, 6.0, 4.6)], 0.24 * g, 5, Dab::Rubber, &|_| HEAD);
    k.hub(p(0.0, 0.0, 0.3), Vec3::Y, 2.0 * g, 0.9 * g, 10, Dab::Joint, Dab::Black, HEAD);
}

fn boards(k: &mut Kit) {
    let u = k.k;
    // (everything hangs from the shoulders, wherever those are)
    let top = k.s.shoulder;
    let p = |x: f32, y: f32, z: f32| v3(x * u, top + (y - 39.8) * u, z * u);
    let (hips, old) = (W::one(B::Pelvis), shell::age(&k.l));
    // ---- what there is of him: a pipe for a back, a box for a chest, a bar for hips
    let sp = k.rest.at(B::Spine).y;
    k.rod(p(0.0, 33.0, 0.2), v3(0.0, sp, 0.2 * u), 0.95 * u, Dab::JointDark, CHEST);
    k.rod(v3(0.0, sp, 0.2 * u), p(0.0, 22.4, 0.2), 0.95 * u, Dab::JointDark, hips);
    k.bellows(p(0.0, 31.6, 0.2), p(0.0, 25.6, 0.2), 1.7 * u, 0.3 * u, 5, &|t| W::mix(B::Chest, B::Pelvis, t));
    k.block(p(0.0, 23.2, 0.0), Vec3::new(6.6, 3.4, 4.0) * u, Quat::IDENTITY, 0.6 * u, Dab::Shell, hips);
    let q = |y: f32, hw: f32, hd: f32| Sec { y: top + (y - 39.8) * u, ..slice(0.0, hw * u, hd * u, hd * u, 0.6 * u) };
    cased(k, AMP, &[(0.0, q(38.8, 3.2, 1.9)), (1.0, q(38.2, 3.8, 2.4)), (9.0, q(32.4, 3.8, 2.4)), (10.0, q(31.8, 3.2, 1.9))], CHEST);
    k.lid_of(&q(38.8, 3.2, 1.9), 0.0, true, Dab::ShellLight, CHEST);
    k.lid_of(&q(31.8, 3.2, 1.9), 0.0, false, Dab::ShellDark, CHEST);
    k.hub(p(0.0, 37.4, 0.0), Vec3::X, 0.85 * u, 14.6 * u, 8, Dab::JointDark, Dab::JointDark, CHEST);
    // ---- the boards, one before him and one behind, and the straps they hang by
    for (n, z) in [-1.0f32, 1.0].into_iter().enumerate() {
        let from = k.b.v.len();
        let c = p(0.0, 25.8, z * 5.2);
        let at = |x: f32, y: f32, o: f32| c + v3(x, y, z * o) * u;
        // plywood, five thin sheets of it, and a painted frame round that
        let s = |y: f32| Sec { cz: c.z, y: c.y + y * u, ..slice(0.0, 7.0 * u, 0.45 * u, 0.45 * u, 0.05 * u) };
        cased(k, PLY, &[(0.0, s(13.8)), (20.0, s(-13.8))], CHEST);
        let gone = old > 1.2;
        for (x, y, w, h) in [(0.0f32, 13.6f32, 14.6f32, 1.1f32), (0.0, -13.6, 14.6, 1.1), (6.8, 0.0, 1.1, 28.0), (-6.8, 0.0, 1.1, 28.0)] {
            k.block(at(x, y, 0.35), Vec3::new(w, h, 1.3) * u, Quat::IDENTITY, 0.18 * u, Dab::Second, CHEST);
        }
        // the bill
        let (bx, by) = BILLS[n];
        let v = |x: f32, y: f32| Vec2::new(bx as f32 + 0.02 + y * 29.96, by as f32 + 0.02 + x * 20.96);
        let r = Vec3::X * z * u; // right, as whoever reads it has it
        let e = |x: f32, y: f32| at(0.0, y, 0.52) + r * x;
        k.flat([e(-6.3, 13.0), e(-6.3, -13.0), e(6.3, -13.0), e(6.3, 13.0)], [v(0.0, 0.0), v(0.0, 1.0), v(1.0, 1.0), v(1.0, 0.0)], Vec3::Z * z, CHEST, WHITE);
        if gone {
            // it has begun to come away at one corner, and there is another underneath
            let d = |x: f32, y: f32, o: f32| at(0.0, y, o) + r * x;
            let uv = k.dab(Dab::SecondDark);
            k.flat([d(6.3, 13.0, 1.7), d(2.6, 13.0, 0.56), d(6.3, 8.0, 0.56), d(6.3, 13.0, 1.7)], [uv + Vec2::splat(1.0), uv + Vec2::splat(3.0), uv + Vec2::splat(5.0), uv + Vec2::splat(1.0)], Vec3::Z * z + r, CHEST, WHITE);
        }
        for (x, y) in [(6.8f32, 13.6f32), (-6.8, 13.6), (6.8, -13.6), (-6.8, -13.6)] {
            k.block(at(x, y, 0.5), Vec3::new(1.7, 1.7, 1.3) * u, Quat::IDENTITY, 0.2 * u, Dab::JointDark, CHEST);
        }
        // battens, on the side nobody reads
        for y in [8.0f32, -8.0] {
            k.plate(at(0.0, y, -0.75), Vec3::new(12.6, 1.6, 0.7) * u, Quat::IDENTITY, Dab::Second, CHEST);
        }
        turn(k, from, p(0.0, 39.4, z * 5.2), rx(z * -4.0));
        // a lamp over the front one, for the evenings
        if n == 0 && !lost(k, 3, 2.0) {
            for s in [1.0f32, -1.0] {
                k.block(p(s * 2.4, 39.9, -5.6), Vec3::new(0.8, 1.2, 1.4) * u, Quat::IDENTITY, 0.2 * u, Dab::JointDark, CHEST);
                k.rod(p(s * 2.4, 40.0, -5.6), p(s * 2.4, 40.3, -7.2), 0.30 * u, Dab::JointDark, CHEST);
            }
            k.hub(p(0.0, 40.1, -7.2), Vec3::X, 0.66 * u, 6.0 * u, 8, Dab::JointDark, Dab::Joint, CHEST);
            k.plate(p(0.0, 39.55, -7.1), Vec3::new(5.4, 0.3, 0.7) * u, Quat::IDENTITY, Dab::Glow, CHEST);
        }
        for s in [1.0f32, -1.0] {
            let v = [p(s * 4.6, 38.6, z * 5.3), p(s * 4.6, 40.6, z * 3.6), p(s * 4.6, 41.0, 0.0)];
            for w in v.windows(2) {
                strap(k, w[0], w[1], Vec3::Y + Vec3::Z * z * 0.3, 1.6 * u, 0.34 * u, Dab::Own, CHEST);
            }
            k.block(p(s * 4.6, 38.4, z * 5.9), Vec3::new(2.0, 1.4, 0.5) * u, Quat::IDENTITY, 0.12 * u, Dab::Joint, CHEST);
        }
    }
    // ---- where the rest of him goes
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let c = v3(side * 7.3 * u, k.s.arm_at(side).joint, 0.0);
        k.hub(c, Vec3::X, 1.3 * u, 0.9 * u, 10, Dab::Rubber, Dab::Black, CHEST);
        if k.bare[1 + i] {
            k.socket(c + Vec3::X * side * 0.3 * u, Vec3::X * side, 1.1 * u, CHEST);
        }
        let h = v3(side * k.s.leg_at(side).x, top - 18.0 * u, 0.0);
        k.hub(h, Vec3::Y, 1.6 * u, 1.0 * u, 10, Dab::Rubber, Dab::Black, hips);
        if k.bare[3 + i] {
            k.socket(h, Vec3::NEG_Y, 1.3 * u, hips);
        }
    }
    let y = k.s.chin;
    k.cone(p(0.0, 39.8, 0.2), p(0.0, 38.6, 0.2), 1.6 * u, 2.4 * u, 10, Dab::JointDark, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 39.8, 0.2), Vec3::Y, 1.5 * u, CHEST);
    } else {
        k.hub(v3(0.0, (y + top) * 0.5, 0.2 * u), Vec3::Y, 1.15 * u, y - top + 1.6 * u, 10, Dab::Rubber, Dab::Rubber, W::one(B::Neck));
    }
}

/// A sleeve, a cuff and a glove, all of them painted on; and on the left one a tin that is supposed to have leaflets in it.
fn sleeve(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let part = Part::Arm(side as i8);
    let [_, up, fo, ..] = a.upper;
    if shell::open(&k.l) {
        prop(k, a.shoulder, a.elbow, 0.40 * u, W::one(up));
        prop(k, a.elbow, a.wrist, 0.36 * u, W::one(fo));
    }
    k.knuckle(a.shoulder, Vec3::X, 1.25 * u, 2.6 * u, W::one(up));
    for (r0, r1, w) in [(1.6f32, 8.8f32, up), (10.4, 18.2, fo)] {
        cloth(k, part, (r0, r1), 0.42, W::one(w));
        k.lid_of(&Kit::cast(k.s.arm(side, r1), 0.42, 0.0), 0.0, false, Dab::ShellDark, W::one(w));
    }
    k.knuckle(a.elbow, Vec3::X, 1.0 * u, 2.4 * u, W::one(fo));
    // frayed, and turned once already
    k.cone(a.wrist + Vec3::Y * 1.5 * u, a.wrist + Vec3::Y * 0.2 * u, 1.15 * u, 1.35 * u, 10, Dab::Second, Dab::Black, W::one(fo));
    k.ball(a.wrist + v3(side * 1.25, 0.8 * u, 0.0) * v3(u, 1.0, 1.0), Vec3::splat(0.26 * u), Dab::Joint, W::one(fo));
    super::nan::hand(k, a.wrist + Vec3::Y * 0.3 * u, a.hand, u, Dab::Second, Dab::SecondDark);
    if k.made() < 0.0 {
        let c = a.elbow.lerp(a.wrist, 0.50) + Vec3::X * side * 1.8 * u;
        k.block(c, Vec3::new(1.7, 5.2, 3.6) * u, Quat::IDENTITY, 0.25 * u, Dab::Trim, W::one(fo));
        k.plate(c - Vec3::Y * 2.62 * u, Vec3::new(1.0, 0.1, 2.9) * u, Quat::IDENTITY, Dab::Black, W::one(fo));
        if !lost(k, 4, 1.0) {
            k.plate(c - Vec3::Y * 3.5 * u, Vec3::new(0.18, 2.6, 2.6) * u, rz(side * 5.0) * rx(6.0), Dab::Second, W::one(fo));
        }
        k.stencil("TAKE", c + Vec3::X * side * 0.87 * u + Vec3::Y * 0.9 * u, v3(0.0, 0.0, -side), Vec3::Y, 0.9 * u, Dab::Second, W::one(fo));
        k.stencil("ONE", c + Vec3::X * side * 0.87 * u - Vec3::Y * 0.5 * u, v3(0.0, 0.0, -side), Vec3::Y, 0.9 * u, Dab::Second, W::one(fo));
    }
}

/// Pinstripes, down to a pair of shoes that have gone further than any others in the town.
fn trouser(k: &mut Kit) {
    let l = k.leg();
    let (u, side) = (k.k, k.side());
    let part = Part::Leg(side as i8);
    let [th, sh, ft, toe] = l.bones;
    let ax = |r: f32, v: Vec3| v3(k.s.leg(side, r).cx, v.y, 0.0);
    let (hip, knee, an) = (ax(1.0, l.hip), ax(12.5, l.knee), ax(24.0, l.ankle));
    if shell::open(&k.l) {
        prop(k, hip, knee, 0.52 * u, W::one(th));
        prop(k, knee, an, 0.46 * u, W::one(sh));
    }
    k.knuckle(hip, Vec3::X, 1.35 * u, 2.9 * u, W::one(th));
    for (r0, r1, w) in [(1.6f32, 11.6f32, th), (13.6, 24.0, sh)] {
        cloth(k, part, (r0, r1), 0.42, W::one(w));
        k.lid_of(&Kit::cast(k.s.leg(side, r1), 0.42, 0.0), 0.0, false, Dab::Black, W::one(w));
    }
    k.knuckle(knee, Vec3::X, 1.25 * u, 3.0 * u, W::one(sh));
    // the shoes: spats, buttons, and hardly anything left to walk on
    let on = |p: Vec3| W::mix(ft, toe, ((k.rest.at(toe).z - p.z) / (1.2 * k.k) + 0.5).clamp(0.0, 1.0));
    let (c, long, wide) = (v3(an.x, l.sole, 0.0), l.foot, l.wide);
    let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let cut = |z: f32, w: f32, top: f32, low: f32| [z * long, w * wide * 0.5, (top - low) * 0.5, 0.0, -(top + low) * 0.5];
    let rests = [cut(0.24, 0.62, 2.2 * u, 0.3 * u), cut(0.16, 0.80, 2.5 * u, 0.3 * u), cut(-0.16, 0.84, 2.1 * u, 0.3 * u), cut(-0.42, 1.0, 1.5 * u, 0.3 * u), cut(-0.60, 0.92, 1.3 * u, 0.3 * u), cut(-0.70, 0.60, 0.9 * u, 0.3 * u)];
    let mut kit = std::mem::take(k.b);
    kit.slices(c, lie, &rests, 0.42, k.dab(Dab::Own), WHITE, &on);
    kit.slices(c, lie, &[cut(0.26, 0.66, 0.42 * u, 0.0), cut(-0.42, 1.06, 0.36 * u, 0.0), cut(-0.72, 0.66, 0.36 * u, 0.0)], 0.40, k.dab(Dab::Black), WHITE, &on);
    *k.b = kit;
    k.hull(an, Quat::IDENTITY, &[[1.5 * u, 1.55 * u, 1.7 * u, 0.0, 0.0], [0.2 * u, 1.70 * u, 1.95 * u, 0.0, 0.0], [-1.0 * u, 1.75 * u, 2.5 * u, 0.0, -0.5 * u]], 0.40, Dab::Second, &|_| W::one(ft));
    for i in 0..3 {
        k.ball(an + v3(side * 1.75, 0.9 - 0.75 * i as f32, -0.5) * u, Vec3::splat(0.24 * u), Dab::Black, W::one(ft));
    }
}

/// A letter so many times as large.
fn great(s: &str, x: i32, y: i32, n: i32) -> bool {
    x >= 0 && y >= 0 && shell::written(s, x / n, y / n)
}
/// What the boards say. The one in front has promised the same thing since before he was sent out; the one behind has been
/// true every day for nine years.
fn bill(n: usize, x: i32, y: i32, q: &Coat) -> Ink {
    let ink = |c: u32| Ink::new(Rgb::hex(c), Stuff::Plastic);
    let mid = |s: &str, k: i32| 21 - (shell::long(s) * k) / 2;
    let (paper, navy, red) = (ink(0xEFE4C6), ink(0x22345E), ink(0xC43A2C));
    let edge = x < 1 || y < 1 || x > 40 || y > 58;
    if edge { return paper.lit(-0.8) }
    if n == 0 {
        if shell::written("SEE THE", x - mid("SEE THE", 1), y - 3) { return navy }
        if great("SEA", x - mid("SEA", 3), y - 10, 3) { return red }
        if great("SEA", x - mid("SEA", 3) - 1, y - 11, 3) { return navy }
        if y >= 45 { return if shell::written("TRAINS", x - mid("TRAINS", 1), y - 46) || shell::written("DAILY", x - mid("DAILY", 1), y - 52) { paper } else { navy } }
        if y >= 27 {
            // a low sun, a sail, and more water than anybody here has seen
            let (dx, dy) = (x as f32 - 27.0, y as f32 - 38.0);
            let r = dx.hypot(dy);
            if y >= 38 {
                let glint = (dx.abs() < 7.0 - (y - 38) as f32 * 0.4) && (x + y * 3) % 5 < 3;
                return if glint { ink(0xFFD070) } else if (x * 2 + y * 5) % 11 == 0 { ink(0x8AC0D0) } else if y > 41 { ink(0x1E5A7E) } else { ink(0x2E7A9A) };
            }
            let (sx, sy) = (x - 10, 37 - y);
            if (0..9).contains(&sy) && sx >= 0 && sx < (9 - sy) * 2 / 3 + 1 || sy == 0 && (-2..8).contains(&sx) { return if sy == 0 { navy } else { ink(0xFBF6E8) } }
            if r < 7.4 { return ink(0xF2B03A) }
            if r < 13.0 && ((dy.atan2(dx) * 9.0).sin() > 0.0) { return ink(0xF4CF88) }
            return if y < 31 { ink(0xF0B27A) } else { ink(0xF3C795) };
        }
        paper
    } else {
        if shell::written("EVERYTHING", x - mid("EVERYTHING", 1), y - 4) { return navy }
        if great("MUST", x - mid("MUST", 2), y - 12, 2) { return red }
        if great("GO", x - mid("GO", 4), y - 24, 4) { return red }
        if great("GO", x - mid("GO", 4) - 1, y - 25, 4) { return navy }
        // pasted across it, a little crooked, and never taken off again
        let s = y - 47 - x / 14;
        if (0..9).contains(&s) { return if s == 0 || s == 8 { ink(0xC89A20) } else if shell::written("LAST DAY", x - mid("LAST DAY", 1), s - 2) { ink(0x2A221C) } else { ink(0xF2CB3C) } }
        let _ = q;
        paper
    }
}

pub(super) fn sandwich_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let cream = Ink::new(t.second, Stuff::Enamel);
    let cloth = |x: i32| { let i = Ink::new(t.shell, Stuff::Enamel); if x.rem_euclid(5) == 2 { Ink { c: i.c.mix(Rgb::hex(0xC8CCD4), 0.34), ..i } } else { i } };
    let sd = seat.side() as i8;
    match seat {
        Seat::Head => {
            field(c, q, (0, 46, 52, 13), 0.3, false, &|x, y| {
                // (from the driver at the top of the picture to the rim at the bottom of it)
                let i = cream;
                if (20..=22).contains(&y) { return Ink::new(t.trim, Stuff::Enamel) }
                if y == 19 || y == 23 { return i.seam(0.4) }
                if x % 26 == 13 { return i.seam(0.4) }
                i.lit(if y < 5 { -0.8 } else { 0.0 })
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0x6A4428), Stuff::Cloth);
        }
        Seat::Torso => {
            // plywood, that has been rained on
            round(c, q, PLY, 20, 0.5, &|s| Ink::new(Rgb::hex(0xB08E5C), Stuff::Timber).lit(if s.y > 32 { -1.2 } else { -0.2 }));
            round(c, q, AMP, 10, 0.3, &|s| {
                let i = Ink::new(Rgb::hex(0x4A4E54), Stuff::Enamel);
                if s.side % 2 == 1 && within(s.m, s.y, (-2, 5, 4, 10)) && s.y % 2 == 1 { i.lit(-2.6) } else if s.y == 4 { i.seam(0.4) } else { i }
            });
            // the bills lie on their sides: across is down, and down is across
            let old = shell::age(q.l);
            for (n, (bx, by)) in BILLS.into_iter().enumerate() {
                field(c, q, (bx, by, 30, 21), 0.2, true, &|x, y| {
                    let (px, py) = (y, x);
                    let i = bill(n, px, py, q);
                    // nine summers: the reds go first
                    let fade = (0.10 + 0.13 * old).min(0.62);
                    let [l, a, b] = i.c.lab();
                    let i = Ink { c: Rgb::from_lab([l + (0.86 - l) * fade * 0.45, a * (1.0 - fade), b * (1.0 - fade * 0.4)]), ..i };
                    // where the paste has dried in folds, and where it has come off
                    let k = |j: i64| crate::rng::hash01(q.seed ^ 0xB111, &[n as i64, j]);
                    let fold = (py as f32 - 12.0 - 30.0 * k(1) - (px as f32 * 0.21 + k(2) * 6.0).sin() * 1.4).abs();
                    let tear = crate::noise::tile_value(q.seed ^ 0x7EA2 ^ n as u64, (px / 2) as f32 / 4.0, (py / 2) as f32 / 5.0, 64);
                    if old > 0.8 && tear < 0.05 + 0.075 * old {
                        return if tear < 0.02 + 0.05 * old { Ink::new(Rgb::hex(0xA8854F), Stuff::Timber) } else { Ink::new(Rgb::hex(if (px + py) % 7 < 3 { 0x8A3A34 } else { 0xD8CDB0 }), Stuff::Plastic) };
                    }
                    if fold < 0.7 { i.lit(-0.9) } else { i }
                });
            }
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0x6A4428), Stuff::Cloth);
        }
        Seat::ArmL | Seat::ArmR => {
            q.part(c, Part::Arm(sd), &|x| cloth(x.gx * 2 + x.sub[0]).seam(if x.row == 0 { 0.6 } else { 9.0 }));
            q.part(c, Part::Hand(sd), &|_| cream);
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::LegL | Seat::LegR => {
            q.part(c, Part::Leg(sd), &|x| cloth(x.gx * 2 + x.sub[0]));
            q.part(c, Part::Foot(sd), &|_| cream);
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0x3A2A22), Stuff::Enamel);
        }
    }
}

/// Down a horn: rings, one inside the other, and at the end of them the only thing he has ever been asked for.
pub(super) fn sandwich_face(m: &Mask, st: &FaceState) -> Canvas {
    let t = m.tints();
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x2A1614));
    let glow = bright(m, st);
    let how = feel(st);
    let red = t.trim.mix(Rgb::hex(0x7A2A20), 0.35).scale(if m.on { 1.0 } else { 0.74 });
    let (mx, my) = (26.0, 31.0);
    let loud = st.open * if m.on { 1.0 } else { 0.0 };
    for y in 0..FACE { for x in 0..FACE {
        let (px, py) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
        let r = px.hypot(py);
        // darker the further down it goes; and when he shouts one can see it go by
        let ring = (r / 4.4).floor();
        let wave = (0.5 + 0.5 * (r * 0.9 - st.clock * 26.0).sin()) * loud;
        let k = 0.50 + 0.022 * r + if (ring as i32) % 2 == 0 { 0.05 } else { 0.0 } + if py < 0.0 { -0.05 } else { 0.06 } + 0.30 * wave;
        c.set(x, y, red.scale(k.min(1.25)));
        if (r / 4.4).fract() < 0.18 { c.over(x, y, Rgb::hex(0x2A0E0C), 0.35) }
    } }
    // two lamps: the one says that it is on, the other that somebody is listening
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * 0.86 * awake(m, st);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (cx, cy) = (26.0 + side * 10.4, 14.4 - 1.4 * st.brow[i]);
        let gone = st.ruined[i] > 0.35;
        let shut = lid < 0.12;
        let sq = (st.squint[0] + st.squint[1]) * 0.5;
        disc(&mut c, (cx, cy), (6.4, 6.4), &mut |c, x, y, d| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if d > 0.80 { c.set(x, y, t.second.scale(if px + py < 0.0 { 1.0 } else { 0.55 })); return }
            let top = -5.0 + 10.0 * (1.0 - lid.min(1.0)) - slant * side * px * 0.72 + slant.abs() * 1.7;
            let low = 5.0 - 4.4 * sq;
            let lie = if st.smile > 0.4 { px * px * 0.10 - 1.2 } else { 0.8 };
            if shut || py < top || py > low {
                let e = if shut { (py - lie).abs() < 0.8 } else { (py - top).abs() < 0.9 };
                c.set(x, y, if e { Rgb::hex(0x241210) } else { red.scale(0.92) });
                return;
            }
            let q = (px - g[0] * 1.8).hypot(py + g[1] * 1.8);
            if gone || glow < 0.05 { c.set(x, y, Rgb::hex(0x3A332C)); return }
            if q < 1.8 + 0.5 * st.pupil[i] { c.set(x, y, Rgb::hex(0x1E1410)) } else { lamp(c, x, y, Rgb::hex(0x4A3018).lerp(if i == 0 { t.glow } else { t.glow.mix(Rgb::hex(0xA8F07A), 0.35) }, glow * (1.0 - 0.25 * d))) }
        });
        if m.on && st.tears > 0.05 {
            for j in 0..(5.0 + 14.0 * st.tears) as i32 { c.over((cx + side * 2.0) as i32, cy as i32 + 5 + j, Rgb::hex(0xA8D8E8), 0.7); }
        }
    }
    // ---- the mouth
    let smile = if m.on { (st.smile + 0.05).min(1.0) } else { 0.0 };
    let (w, h) = (8.4 + 4.6 * st.wide + 2.6 * smile.max(0.0) - 3.4 * st.open * (1.0 - st.wide), 2.4 + 8.4 * st.open + 1.4 * smile.abs());
    for y in 12..50 { for x in 6..46 {
        let (px, py) = ((x as f32 + 0.5 - mx) / w, y as f32 + 0.5 - my);
        if px.abs() > 1.24 { continue }
        let mid = smile * 6.0 * (0.36 - px * px);
        let f = (1.0 - (px * px).min(1.0)).sqrt();
        let (tp, lo) = (mid - h * f * 0.62, mid + h * f);
        let lip = 1.9 + 0.5 * f;
        if px.abs() < 1.0 && py > tp && py < lo {
            let teeth = st.teeth > 0.45 && m.on;
            // behind it there is a cone, and that is what does the talking
            let col = if teeth { if (x + (py > mid) as i32) % 4 == 0 { Rgb::hex(0x2A1A18) } else { Rgb::hex(0xE6DCC6) } } else if py > lo - h * 0.42 && st.open > 0.25 { Rgb::hex(0xA83A38) } else { Rgb::hex(0x120A0A) };
            c.set(x, y, col);
        } else if py > tp - lip && py < lo + lip && px.abs() < 1.0 + 1.4 / w {
            c.set(x, y, if py < mid { red.scale(0.46) } else { t.trim.scale(if py > lo + lip - 1.2 { 0.62 } else { 1.22 }) });
        }
    } }
    if how == Feel::Fond || st.blush > 0.4 {
        for side in [-1.0f32, 1.0] { disc(&mut c, (26.0 + side * 16.0, 25.0), (4.0, 2.4), &mut |c, x, y, _| c.over(x, y, Rgb::hex(0xF08A70), 0.4)) }
    }
    visage::wear(&mut c, m, st, false);
    c
}
