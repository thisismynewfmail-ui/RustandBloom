//! The hammer. Two legs, and what hangs between them is of iron, and as large as a wardrobe.
//!
//! It is hauled up on a chain, tooth by tooth, and one can count along. Two arms have laid somebody on the anvil by then, and hold them by the wrists and the ankles, not
//! hard. There is a small cushion on the anvil, at the end where the head goes. Nobody has ever admitted to putting it there, and it is a new one every week.
//!
//! And then it hangs, and that is what there is to be afraid of. It does nothing. It could be a second, and it could be the whole afternoon. There is a slit in the front of it with a
//! lamp in it that goes to and fro, and stops over a face. Everybody on the anvil has looked up at the underside of it, and there is somebody in there: worn into the iron, bright, lying
//! just as they are lying.

use super::shapes::{Skin, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---- the beats
const TAKE: u8 = 1;
const CARRY: u8 = 2;
const PILLOW: u8 = 3;
const PIN: u8 = 4;
const LOOK: u8 = 5;
const HAUL: u8 = 6;
const HANG: u8 = 7;
const FALL: u8 = 8;
const NEAR: u8 = 9;
const FOLD: u8 = 10;
const OVER: u8 = 11;
const SQUARE: u8 = 12;
const SHOW: u8 = 13;
const OUT: u8 = 14;

// ---- the joints
const TUP: u8 = 1;
const EYE: u8 = 2;
const DRUM: u8 = 3;
const PAWL: u8 = 4;
const SHEAVE: u8 = 5;
const PINION: u8 = 6;
const CUSHION: u8 = 7;
const ROLLER: [u8; 4] = [8, 9, 10, 11];
/// two links to each of them, all the way from the hammer over the wheel and round the drum
const LINK: [u8; 14] = [20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33];
/// shoulder, elbow, wrist, and the two jaws
const ARM: [[u8; 5]; 2] = [[40, 41, 42, 43, 44], [45, 46, 47, 48, 49]];
const HUNG: [u8; 3] = [50, 51, 52];
const LAMP: [u8; 2] = [53, 54];

/// How high the underside of it hangs when nobody wants anything of it, how high it goes, and how high the anvil is.
const REST: f32 = 84.0;
const TOP: f32 = 128.0;
const FACE: f32 = 34.0;
/// Where they hang when they are brought, and where what has become of them goes out, and how high the belt is there.
const RAILED: Vec3 = Vec3::new(0.0, 140.0, -62.0);
const PORT: Vec3 = Vec3::new(76.0, 30.0, 0.0);
const BELT: f32 = 26.0;
/// From the underside of it to the ring the chain is in.
const RING: f32 = 61.0;
/// The wheel the chain goes over, and the drum it is wound on: the middle of each, and how large.
const WHEEL: [f32; 3] = [0.0, 194.0, 12.0];
const REEL: [f32; 3] = [0.0, 118.0, 32.0];
const BIG: f32 = 5.4;
const SHOULDER: [[f32; 3]; 3] = [[54.0, 104.0, -20.0], [68.0, 74.0, -40.0], [45.0, 45.0, -34.0]];

/// Where the chain is, so far along it from the ring, if the ring is at that height: over the wheel, down behind, and round the drum. And how far it has turned by
/// then from straight up.
fn along(ring: f32, s: f32) -> (Vec3, f32) {
    let up = WHEEL[1] - ring;
    let half = PI * WHEEL[2];
    let down = WHEEL[1] - REEL[1];
    if s < up {
        return (Vec3::new(0.0, ring + s, 0.0), 0.0);
    }
    let a = (s - up) / WHEEL[2];
    if a < PI {
        return (Vec3::new(0.0, WHEEL[1] + a.sin() * WHEEL[2], WHEEL[2] * (1.0 - a.cos())), a);
    }
    let s = s - up - half;
    if s < down {
        return (Vec3::new(0.0, WHEEL[1] - s, WHEEL[2] * 2.0), PI);
    }
    let a = (s - down) / 8.0;
    (Vec3::new(a / TAU * 6.4, REEL[1] - a.sin() * 8.0, REEL[2] - a.cos() * 8.0), PI - a)
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // what the hammer itself is of: it is as it came out of the sand
    let (iron, rough) = match (k.tier, k.kuro) { (0, _) => ("rust_heavy", hx(0xC8B0A0)), (1 | 2, false) => ("cast_iron", W), (_, false) => ("cast_black", W), (_, true) => ("cast_black", hx(0xD8D8F0)) };
    // ---- the floor under it, that has given way a little
    m.b(0.0, 0.0, 4.0, 134.0, 2.4, 82.0, "steel_dark");
    m.b(0.0, 2.4, 2.0, 92.0, 0.7, 58.0, "scorched");
    m.b(0.0, 0.6, -37.4, 92.0, 2.2, 0.9, "hazard");
    for q in LR {
        // ---- a leg on each side: two feet, a knee where they meet, and one bone up to the ceiling
        for z in LR {
            m.b(q * 57.0, 2.0, z * 29.0, 22.0, 3.0, 17.0, k.plate);
            m.bolts([q * 49.0, 5.0, z * 29.0 - 5.0], [q * 65.0, 5.0, z * 29.0 - 5.0], 3, 2.0, [0.0, 1.0, 0.0]);
            m.bone([q * 57.0, 4.0, z * 29.0], [q * 56.0, 72.0, z * 9.0], 8.4, k.bone, k.tint);
            m.taper([q * 61.6, 12.0, z * 27.0], [q * 60.4, 58.0, z * 13.0], [4.0, 14.0], [3.0, 10.0], 0.0, k.plate, k.coat);
        }
        m.horn(&[[q * 56.0, 72.0, -15.0], [q * 56.0, 72.0, 15.0]], &[9.6], 9, k.joint, W);
        m.horn(&[[q * 56.0, 72.0, -17.0], [q * 56.0, 72.0, 17.0]], &[3.6], 6, "brass", OILED);
        m.bone([q * 56.0, 74.0, 0.0], [q * 55.0, 190.0, 0.0], 10.4, k.bone, k.tint);
        m.taper([q * 62.0, 84.0, 0.0], [q * 61.0, 176.0, 0.0], [5.0, 17.0], [4.0, 12.0], 0.0, k.plate, k.coat);
        m.bolts([q * 64.6, 90.0, -5.0], [q * 63.4, 170.0, -4.0], 6, 2.0, [q, 0.0, 0.0]);
        m.bolts([q * 64.6, 90.0, 5.0], [q * 63.4, 170.0, 4.0], 6, 2.0, [q, 0.0, 0.0]);
        // what it slides on, polished by that
        m.t(q * 45.4, 42.0, 0.0, 3.6, 146.0, 9.0, "brushed", hx(0xA8A6A8));
        for y in [80.0f32, 108.0, 136.0, 164.0] {
            m.taper([q * 47.0, y, 0.0], [q * 53.0, y + 3.0, 0.0], [6.0, 10.0], [9.0, 13.0], 0.0, k.joint, W);
        }
        // and one more leg behind, for it wants to go over
        m.bone([q * 53.0, 176.0, 8.0], [q * 47.0, 92.0, 38.0], 5.4, k.bone, k.tint);
        m.bone([q * 47.0, 94.0, 37.4], [q * 44.0, 4.0, 52.0], 6.0, k.bone, k.tint);
        m.taper([q * 47.0, 86.0, 43.0], [q * 44.6, 14.0, 55.0], [8.0, 3.0], [6.0, 2.4], 0.0, k.plate, k.coat);
        m.b(q * 44.0, 0.0, 52.0, 15.0, 3.4, 12.0, k.plate);
        // a spine up the back of it, and what feeds that
        m.spine([q * 56.0, 76.0, 13.0], [q * 55.0, 188.0, 11.0], 9, 5.6, [0.0, 0.0, 1.0], 2.0, k.bone, k.tint.scale(0.92));
        m.gut(&[[q * 66.0, 2.0, 40.0], [q * 68.0, 40.0, 36.0], [q * 65.0, 84.0, 18.0], [q * 66.0, 130.0, 14.0], [q * 60.0, 176.0, 18.0], [q * 40.0, 194.0, 16.0]], 2.0, k.hose, RUB);
        m.taper([q * 57.0, 62.0, 13.0], [q * 66.0, 62.0, 27.0], [4.0, 3.0], [6.0, 3.0], 0.0, k.joint, W);
        for (y, z) in [(108.0f32, 15.6f32), (152.0, 15.4)] {
            m.b(q * 64.8, y, z, 7.0, 2.6, 6.4, k.joint);
        }
        // ---- over the top, towards the wheel in the middle
        m.horn(&[[q * 56.0, 186.0, 0.0], [q * 50.0, 197.0, 3.0], [q * 34.0, 203.0, 8.0], [q * 18.0, 203.0, 12.0], [q * 7.0, 198.0, 12.0]], &[9.0, 7.6, 6.4, 6.0, 5.0], 8, k.bone, k.tint);
        m.taper([q * 6.4, 180.0, 12.0], [q * 6.4, 210.0, 12.0], [2.6, 14.0], [2.6, 20.0], 0.0, k.plate, k.coat);
        m.b(q * 30.0, 184.0, 10.0, 46.0, 3.0, 5.0, k.joint);
        m.horn(&[[q * 33.0, 186.0, 10.0], [q * 33.0, 200.0, 8.0]], &[2.2], 6, k.joint, W);
    }
    m.horn(&[[-9.4, WHEEL[1], WHEEL[2]], [9.4, WHEEL[1], WHEEL[2]]], &[2.4], 8, "brass", W);
    m.joint(SHEAVE, WHEEL, |m| {
        let [_, y, z] = WHEEL;
        m.lathe([0.0, y, z], [1.0, 0.0, 0.0], &[[13.6, -3.2], [10.4, -1.2], [10.4, 1.2], [13.6, 3.2], [5.0, 3.2], [5.0, -3.2], [13.6, -3.2]], 14, "steel", W);
    });

    // ---- the winch, on a girder behind
    m.b(0.0, 96.0, 34.0, 108.0, 6.0, 9.0, k.joint);
    m.truss([-54.0, 92.0, 34.0], [54.0, 92.0, 34.0], 9.0, 1.4, k.joint, W);
    for q in LR {
        m.taper([q * 55.0, 98.0, 6.0], [q * 54.0, 98.0, 38.0], [9.0, 12.0], [9.0, 10.0], 0.0, k.plate, k.coat);
    }
    for x in [-9.0f32, 24.0] {
        m.taper([x, 101.0, REEL[2]], [x, 122.0, REEL[2]], [2.4, 20.0], [2.4, 9.0], 0.0, k.plate, k.coat);
    }
    m.joint(DRUM, REEL, |m| {
        let [_, y, z] = REEL;
        m.horn(&[[-8.0, y, z], [23.0, y, z]], &[6.2], 10, "steel", W);
        m.horn(&[[-13.0, y, z], [29.0, y, z]], &[2.2], 6, "brushed", W);
        m.horn(&[[21.0, y, z], [22.8, y, z]], &[11.4], 12, k.joint, W);
        m.cog([-15.0, y, z], [1.0, 0.0, 0.0], 13.0, 3.4, 17, "brass", OILED);
        // a wheel with crooked teeth, that only goes one way
        m.horn(&[[27.0, y, z], [29.4, y, z]], &[9.6], 12, "steel", W);
        for i in 0..12 {
            let (n, c) = (i as f32 / 12.0 * TAU).sin_cos();
            let (u, v) = ((i as f32 + 0.62) / 12.0 * TAU).sin_cos();
            m.taper([28.2, y + c * 9.0, z + n * 9.0], [28.2, y + v * 12.4, z + u * 12.4], [2.2, 4.6], [1.8, 1.0], 0.0, "steel", W);
        }
    });
    m.joint(PAWL, [28.2, 136.0, 24.0], |m| {
        m.horn(&[[25.6, 136.0, 24.0], [30.8, 136.0, 24.0]], &[1.8], 7, "brass", OILED);
        m.taper([28.2, 136.0, 24.0], [28.2, 129.6, 34.0], [2.6, 3.6], [2.0, 1.4], 0.0, "brushed", W);
        m.horn(&[[28.2, 136.0, 24.0], [28.2, 142.0, 16.0]], &[1.0, 0.8], 5, "brushed", W);
        m.horn(&[[28.2, 142.0, 16.0], [28.2, 143.6, 14.0]], &[2.0, 1.8], 7, "rubber", hx(0x7A2A20));
    });
    m.taper([28.2, 102.0, 20.0], [28.2, 137.0, 23.0], [2.0, 5.0], [2.0, 3.0], 0.0, k.joint, W);
    m.joint(PINION, [-15.0, 104.6, 22.6], |m| m.cog([-15.0, 104.6, 22.6], [1.0, 0.0, 0.0], 3.4, 3.4, 7, "steel", W));
    m.horn(&[[-15.0, 104.6, 22.6], [-24.0, 104.6, 22.6], [-24.0, 104.6, 22.6], [-42.0, 104.6, 22.6]], &[1.4, 1.4, 6.4, 6.4], 9, k.plate, k.coat);
    m.b(-33.0, 98.0, 24.0, 16.0, 3.0, 12.0, k.joint);

    // ---- the chain
    for (i, id) in LINK.into_iter().enumerate() {
        let (at, turn) = along(REST + RING, 4.0 + i as f32 * 3.0 * BIG);
        let way = Vec3::new(0.0, turn.cos(), turn.sin());
        let (a, b) = (at - way * BIG * 1.5, at + way * BIG * 1.5);
        m.joint(id, at.into(), |m| m.chain(a.into(), b.into(), BIG, if s.tier == 0 { hx(0xC08050) } else { hx(0xB8B4B0) }));
    }

    // ---- the hammer. A block with shoulders, that it hangs by, and a brow, and under the brow a slit
    m.joint(TUP, [0.0, REST, 0.0], |m| {
        let y = REST;
        m.t(0.0, y + 0.6, 0.0, 63.0, 7.6, 29.0, "blued", hx(0x8E868A));
        m.t(0.0, y + 0.3, 0.0, 63.6, 1.5, 29.6, "brushed", hx(0xB0ACA8));
        m.taper([0.0, y + 8.0, 0.0], [0.0, y + 16.0, 0.0], [66.0, 32.0], [68.0, 35.0], 0.0, iron, rough);
        m.taper([0.0, y + 16.0, 0.0], [0.0, y + 42.0, 0.0], [68.0, 35.0], [63.0, 34.0], 0.0, iron, rough);
        m.taper([0.0, y + 42.0, 0.0], [0.0, y + 52.0, 0.0], [63.0, 34.0], [30.0, 20.0], 0.0, iron, rough);
        m.horn(&[[-35.0, y + 27.0, -12.0], [-31.0, y + 30.0, -17.0], [-18.0, y + 32.0, -20.0], [0.0, y + 32.8, -21.6], [18.0, y + 32.0, -20.0], [31.0, y + 30.0, -17.0], [35.0, y + 27.0, -12.0]], &[3.0, 4.0, 4.6, 5.0, 4.6, 4.0, 3.0], 8, iron, rough);
        m.b(0.0, y + 20.0, -17.6, 48.0, 5.6, 1.6, "asphalt");
        m.b(0.0, y + 18.2, -18.2, 52.0, 1.8, 2.4, "brushed");
        m.joint(EYE, [0.0, y + 22.8, -18.4], |m| {
            m.b(0.0, y + 20.4, -18.2, 7.0, 4.8, 1.4, "steel_dark");
            if on { m.glow(0.0, y + 21.0, -18.9, 4.6, 3.4, 0.6, "lamp_warm", hx(0xFF9A60)) } else { m.b(0.0, y + 21.0, -18.9, 4.6, 3.4, 0.6, "glass_dark") }
        });
        // bands round it, for it has cracked once
        for x in [-24.0f32, 24.0] {
            m.b(x, y + 7.0, 0.0, 5.0, 37.0, 36.6, k.joint);
            m.bolts([x, y + 11.0, -18.6], [x, y + 15.0, -18.6], 2, 2.0, [0.0, 0.0, -1.0]);
            m.bolts([x, y + 38.0, -18.6], [x, y + 42.0, -18.6], 2, 2.0, [0.0, 0.0, -1.0]);
        }
        for q in LR {
            // what it is hung by, and what keeps it straight: a shoulder, and a hand on the rail
            m.horn(&[[q * 26.0, y + 41.0, 0.0], [q * 20.0, y + 52.0, 0.0], [q * 9.0, y + 58.0, 0.0], [q * 1.0, y + 59.0, 0.0]], &[4.4, 4.0, 3.2, 2.6], 7, k.bone, k.tint);
            for (h, l) in [(12.0f32, 6.0f32), (39.0, 5.0)] {
                m.taper([q * 30.0, y + h, 0.0], [q * 42.6, y + h, 0.0], [l * 1.7, 17.0], [l * 1.3, 13.0], 0.0, k.bone, k.tint);
                for z in LR {
                    m.b(q * 45.0, y + h - 5.0, z * 6.2, 6.0, 10.0, 3.0, k.joint);
                }
                m.b(q * 42.4, y + h - 5.0, 0.0, 2.2, 10.0, 14.0, "brass");
            }
        }
        m.horn(&[[0.0, RING + y - 4.0, -3.0], [0.0, RING + y - 1.0, -3.6], [0.0, RING + y + 2.0, 0.0], [0.0, RING + y - 1.0, 3.6], [0.0, RING + y - 4.0, 3.0]], &[1.7], 6, "brushed", W);
        // the underside of it. That is worn bright, and in the brightness there is somebody
        m.b(0.0, y, 0.0, 61.0, 0.9, 27.0, "scorched");
        let print = |m: &mut M, x: f32, z: f32, w: f32, d: f32, turn: f32| m.r(x, y + 0.1, z, w, 0.6, d, [0.0, turn, 0.0], "brushed", hx(0xF4F0E8));
        for (x, w, d) in [(-19.0f32, 9.8f32, 5.4f32), (-19.0, 5.8, 9.4), (-12.6, 4.0, 3.8), (-5.4, 11.0, 13.6), (3.0, 7.4, 9.0), (9.0, 6.0, 11.4)] {
            print(m, x, 0.0, w, d, 0.0);
        }
        for q in LR {
            print(m, -12.4, q * 9.4, 10.0, 3.2, q * 24.0);
            print(m, -20.6, q * 11.2, 8.6, 2.6, q * -4.0);
            print(m, 16.6, q * 3.8, 11.0, 4.6, q * -5.0);
            print(m, 25.4, q * 4.6, 8.6, 3.4, q * -5.0);
        }
    });

    // ---- the anvil: a foot, a waist, and a table with a horn to it, where the head goes
    m.taper([0.0, 2.6, 0.0], [0.0, 9.0, 0.0], [70.0, 42.0], [58.0, 34.0], 0.0, iron, rough);
    m.taper([0.0, 9.0, 0.0], [0.0, 19.0, 0.0], [52.0, 28.0], [40.0, 20.0], 0.0, iron, rough);
    m.taper([0.0, 19.0, 0.0], [0.0, 25.0, 0.0], [44.0, 20.0], [66.0, 27.0], 0.0, iron, rough);
    m.t(0.0, 25.0, 0.0, 68.0, 8.2, 28.0, "blued", hx(0x8E868A));
    m.t(0.0, 31.8, 0.0, 68.6, 1.5, 28.6, "brushed", hx(0xA8A4A0));
    m.b(0.0, 33.2, 0.0, 66.6, 0.8, 26.6, "scorched");
    // (and that is worn bright where they lie, and a little hollow)
    for (x, w, d) in [(-24.0f32, 12.0f32, 11.0f32), (-6.0, 26.0, 19.0), (17.0, 24.0, 14.0)] {
        m.t(x, 33.6, 0.0, w, 0.5, d, "brushed", hx(0xB8B4B0));
    }
    m.horn(&[[-33.6, 28.8, 0.0], [-39.0, 29.8, 0.0], [-44.0, 31.4, 0.0], [-47.0, 32.6, 0.0]], &[5.6, 4.2, 2.4, 0.7], 8, "steel", W);
    for q in LR {
        m.taper([q * 26.0, 3.0, -20.0], [q * 20.0, 22.0, -12.0], [7.0, 5.0], [5.0, 3.0], 0.0, iron, rough);
        m.taper([q * 26.0, 3.0, 20.0], [q * 20.0, 22.0, 12.0], [7.0, 5.0], [5.0, 3.0], 0.0, iron, rough);
        m.bolts([q * 30.0, 8.2, -17.6], [q * 30.0, 8.2, 17.6], 2, 3.0, [0.0, 1.0, 0.0]);
        // what drips off a table like that has a gutter
        m.b(0.0, 23.0, q * 15.6, 66.0, 1.0, 3.4, k.joint);
        m.weep(q * 12.0, 24.0, -14.4, 12.0, 17.0, 3 + q as i64);
    }
    m.joint(CUSHION, [-37.6, 34.8, 0.0], |m| {
        m.taper([-37.6, 34.0, 0.0], [-37.6, 36.2, 0.0], [7.4, 11.0], [6.0, 9.0], 0.0, "ticking", hx(0xD8CCB8));
        m.b(-37.6, 36.0, 0.0, 4.6, 0.5, 7.0, "sackcloth");
    });
    // ---- out on the other side: a slide, and rollers, under the leg and through
    m.taper([33.0, 31.0, 0.0], [50.0, 23.4, 0.0], [3.0, 30.0], [3.0, 34.0], 0.0, "brushed", hx(0x9A98A0));
    for q in LR {
        m.b(58.0, 20.4, q * 21.0, 26.0, 4.6, 2.0, k.joint);
        m.b(48.0, 2.4, q * 20.6, 3.0, 19.0, 3.0, k.joint);
        m.b(68.0, 2.4, q * 20.6, 3.0, 19.0, 3.0, k.joint);
    }
    for (i, id) in ROLLER.into_iter().enumerate() {
        let x = 50.0 + i as f32 * 6.0;
        m.joint(id, [x, 23.6, 0.0], |m| m.horn(&[[x, 23.6, -20.4], [x, 23.6, 20.4]], &[2.3], 7, "brushed", W));
    }

    // ---- two arms, one on each leg, with tongs for hands
    for (i, q) in LR.into_iter().enumerate() {
        let [a, b, c] = SHOULDER.map(|p| [p[0] * q, p[1], p[2]]);
        m.taper([q * 56.0, 104.0, -6.0], [q * 55.0, 104.0, -17.0], [15.0, 16.0], [11.0, 11.0], 0.0, k.plate, k.coat);
        let [i0, i1, i2, u, v] = ARM[i];
        m.limbed([i0, i1, i2], [a, b, c], 4.8, &k, |m| {
            let at = |x: f32, y: f32, z: f32| [c[0] + x, c[1] + y, c[2] + z];
            m.round(at(0.0, 0.0, 0.0), at(0.0, -5.0, 0.0), 3.4, 4.0, 8, k.plate, k.coat);
            m.horn(&[at(0.0, -5.4, -4.4), at(0.0, -5.4, 4.4)], &[2.4], 8, k.joint, W);
            for (id, w) in [(u, -1.0f32), (v, 1.0)] {
                m.joint(id, at(w * 0.8, -5.4, 0.0), |m| {
                    for z in LR {
                        m.horn(&[at(w * 0.8, -5.4, z * 2.6), at(w * 4.4, -9.4, z * 3.0), at(w * 4.6, -14.6, z * 3.0), at(w * 1.6, -19.0, z * 2.6)], &[1.6, 1.5, 1.3, 0.8], 6, "brushed", OILED);
                    }
                    m.taper(at(w * 4.8, -11.0, 0.0), at(w * 3.0, -17.0, 0.0), [1.4, 7.0], [1.0, 6.0], 0.0, "leather", hx(0xB0A090));
                });
            }
        });
    }

    // ---- a ladder up one leg, for whoever oils it, and a lamp on each
    for q in LR {
        m.horn(&[[-50.0 + q * 3.4, 74.0, 15.0], [-50.0 + q * 3.4, 186.0, 14.0]], &[0.7], 4, "steel", W);
        m.joint(LAMP[(q > 0.0) as usize], [q * 40.0, 199.0, -2.0], |m| {
            m.horn(&[[q * 40.0, 199.0, -2.0], [q * 40.0, 190.0, -8.0]], &[0.7], 5, "cable_black", W);
            m.lathe([q * 40.0, 190.6, -8.0], [0.0, -1.0, 0.0], &[[1.4, -2.0], [2.0, 0.0], [6.0, 4.0], [5.6, 4.0], [1.8, 0.4], [0.0, 0.4]], 9, k.plate, k.coat);
            if on { m.glow(q * 40.0, 186.4, -8.0, 3.0, 2.6, 3.0, "lamp_warm", hx(0xFFD090)) } else { m.b(q * 40.0, 186.4, -8.0, 3.0, 2.6, 3.0, "glass_dark") }
        });
    }
    for i in 0..13 {
        m.b(-50.0, 78.0 + i as f32 * 8.4, 14.6, 6.4, 0.9, 0.9, "steel");
    }
    // ---- what hangs on the other: tongs, a small hammer, somebody's gloves. All of it swings when the great one has fallen
    m.b(66.6, 66.0, -14.0, 2.0, 2.0, 24.0, k.joint);
    for z in [-22.0f32, -13.0, -4.6] {
        m.horn(&[[66.6, 67.0, z], [70.0, 67.4, z]], &[0.6], 5, "brushed", W);
    }
    m.joint(HUNG[0], [68.4, 67.0, -22.0], |m| {
        for q in LR {
            m.horn(&[[68.4, 67.6, -22.0 + q * 0.7], [68.5, 60.8, -22.0 + q * 1.1], [68.5, 54.0, -22.0 + q * 1.5], [68.6, 47.2, -22.0 + q * 1.6], [68.6, 43.4, -22.0 - q * 0.6], [68.6, 38.6, -22.0 - q * 2.0]], &[0.8, 0.8, 0.8, 0.9, 1.0, 0.5], 5, "blued", W);
        }
    });
    m.joint(HUNG[1], [68.4, 66.0, -13.0], |m| {
        m.b(68.4, 45.0, -13.0, 1.2, 21.4, 1.4, "birch_planks");
        m.b(68.6, 43.0, -13.0, 3.0, 4.0, 7.0, "steel");
    });
    m.joint(HUNG[2], [68.4, 66.0, -4.6], |m| {
        for q in LR {
            m.taper([68.4, 66.0, -4.6 + q * 1.3], [68.8, 58.6, -4.6 + q * 2.0], [1.0, 1.6], [1.4, 3.0], 0.0, "leather", hx(0x9A8A78));
            m.taper([68.8, 58.6, -4.6 + q * 2.0], [68.8, 54.4, -4.6 + q * 2.2], [1.4, 3.0], [0.8, 2.0], 0.0, "leather", hx(0x9A8A78));
        }
    });
    m.b(56.0, 112.0, -8.2, 13.0, 17.0, 2.0, "steel_dark");
    m.decal([[62.0, 128.4, -9.3], [62.0, 112.6, -9.3], [50.0, 112.6, -9.3], [50.0, 128.4, -9.3]], "tally", hx(0xC8C0B8));
    // scale: what comes off it lies about, and is swept into the corners
    for (x, z, w) in [(-36.0f32, -26.0f32, 9.0f32), (30.0, -28.0, 12.0), (-22.0, 30.0, 10.0), (38.0, 27.0, 7.0), (6.0, -31.0, 6.0)] {
        m.r(x, 3.4, z, w, 1.4, w * 0.6, [0.0, x * 3.0, 0.0], "clinker", W);
        m.r(x + w * 0.3, 4.0, z + 1.0, w * 0.4, 1.2, w * 0.4, [8.0, x * 5.0, 4.0], "clinker", W);
    }
}

// ---------------------------------------------------------------------------------------- how somebody lies there

/// Where whoever it is lies, which way round, how far folded and how flat; and how high that comes over the anvil.
#[derive(Clone, Copy)]
struct Lie {
    at: Vec3,
    turn: Quat,
    curl: f32,
    size: Vec3,
    high: f32,
}
impl Lie {
    fn to(self, o: Lie, k: f32) -> Lie {
        Lie { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k), curl: self.curl + (o.curl - self.curl) * k, size: self.size.lerp(o.size, k), high: self.high + (o.high - self.high) * k }
    }
}
/// What the number of a beat says: how many blows they have had, where the hammer is hauled up from, and whether they have been turned over. (Where nobody
/// can have been turned over yet, that says whether the cushion is under them. And but for the time in which it hangs, `how` says what they were when they came: a slab does not tell.)
#[derive(Clone, Copy)]
struct Nth {
    blows: usize,
    from: usize,
    over: bool,
    how: usize,
}
/// Is the cushion under them?
fn soft(l: &Cargo, n: Nth) -> bool {
    n.over && !(n.blows == 2 && was(l, n) == Sort::Body)
}
impl Nth {
    fn arg(self) -> u8 {
        (self.blows | self.from << 3 | (self.over as usize) << 5 | self.how << 6) as u8
    }
    fn of(a: u8) -> Nth {
        Nth { blows: (a & 7) as usize, from: (a >> 3 & 3) as usize, over: a >> 5 & 1 == 1, how: (a >> 6) as usize }
    }
}
/// After so many blows there is nothing left but a slab: once, if it is only to be one, and otherwise three.
fn enough(way: u8) -> usize {
    if way == 1 { 1 } else { 3 }
}
/// On their back, along the anvil, with the head at its horn; and on their face.
fn along_it(over: bool) -> Quat {
    Quat::from_rotation_x(if over { -FRAC_PI_2 } else { FRAC_PI_2 }) * Quat::from_rotation_z(FRAC_PI_2)
}
/// How deep they are, behind the end of their neck and before it, if they are folded so far.
fn deep(l: &Cargo, curl: f32) -> [f32; 2] {
    let s = l.arm / 17.5;
    let legs = l.has(Seat::LegL) || l.has(Seat::LegR);
    match l.sort {
        Sort::Body => [l.half.z + 0.4, (l.half.z + 1.2 * s).max(l.head[1] * 0.5) + if legs { 0.24 * l.hip[1] + 0.46 * l.leg } else { 0.3 * l.hip[1] } * curl],
        Sort::Head => [l.head[1] * 0.5 + 0.4; 2],
        _ => [l.half.z; 2],
    }
}
/// The slab there will be: half of it, across, up, and to the front.
fn slab(l: &Cargo) -> Vec3 {
    Vec3::new(1.3, 0.12, 0.8) * l.edge()
}
/// What it was, before it was a slab.
const CAME: [Sort; 4] = [Sort::Body, Sort::Cube, Sort::Head, Sort::Limb];
fn comes(l: &Cargo) -> usize {
    CAME.iter().position(|s| *s == l.sort).unwrap_or(3)
}
fn was(l: &Cargo, n: Nth) -> Sort {
    if l.sort == Sort::Cube { CAME[n.how & 3] } else { l.sort }
}
/// The end of the neck, so that the ankles are clear of the hammer; and the middle of what there is when they are folded.
fn neck_at(l: &Cargo, sort: Sort) -> f32 {
    match sort { Sort::Body => (33.0 - l.hip[1] - l.leg).clamp(-30.0, -12.0), Sort::Head => -9.0, _ => 0.0 }
}
fn middle(l: &Cargo, sort: Sort) -> f32 {
    neck_at(l, sort) + match sort { Sort::Body => (0.42 * l.hip[1] + 0.08 * l.leg + 2.0 - 0.5 * l.head[0]).max(0.0), Sort::Head => -0.5 * l.head[0], _ => 0.0 }
}
/// After so many blows, and whatever the arms have done to them since the last.
fn lying(c: &Cue, l: &Cargo, blows: usize, worked: bool, over: bool) -> Lie {
    let done = enough(c.way);
    if blows >= done {
        let m = (blows - done).min(3);
        let h = slab(l);
        let size = [Vec3::new(1.10, 1.8, 1.06), Vec3::new(1.05, 1.4, 1.03), Vec3::new(1.02, 1.18, 1.01), Vec3::ONE][m];
        // (a quarter turn after every one of them)
        let yaw = (m + worked as usize) as f32 * FRAC_PI_2;
        let x = if m == 0 && !worked { middle(l, was(l, Nth::of(c.beat.arg))) } else { 0.0 };
        return Lie { at: Vec3::new(x, FACE + h.y * size.y, 0.0), turn: Quat::from_rotation_y(yaw), curl: 0.0, size, high: h.y * 2.0 * size.y };
    }
    let body = l.sort == Sort::Body;
    let curl = if body && (c.way == 1 || blows > 1 || blows == 1 && worked) { 0.92 } else { 0.0 };
    let over = over && blows == 2 && worked && body;
    let flat = if body { [1.0, 0.54, 0.26] } else { [1.0, 0.72, 0.46] }[blows.min(2)];
    let [back, front] = deep(l, curl);
    let size = Vec3::new(1.0 + 0.05 * blows as f32, 1.0 + 0.015 * blows as f32, flat);
    Lie { at: Vec3::new(neck_at(l, l.sort), FACE + if over { front } else { back } * flat, 0.0), turn: along_it(over), curl, size, high: (back + front) * flat }
}
/// What a blow makes of that: the last moment in which it is still them, if it is the one that makes a slab of them.
fn struck(c: &Cue, l: &Cargo, n: Nth) -> Lie {
    let after = lying(c, l, n.blows + 1, false, n.over);
    if n.blows + 1 != enough(c.way) {
        return after;
    }
    let from = lying(c, l, n.blows, true, n.over);
    let [back, front] = deep(l, from.curl);
    Lie { at: Vec3::new(from.at.x, after.at.y, 0.0), turn: from.turn, curl: from.curl, size: Vec3::new(from.size.x, from.size.y, after.high / (back + front)), high: after.high }
}

// ---- the hammer itself
/// A second is so long on the way down: texels, for every second of it squared, and halved.
const FALLS: f32 = 156.0;
/// How long the beat is in which it falls, and when in that it is let go.
const DROP: f32 = 2.0;
const LET: f32 = 0.24;
/// How far through that beat it is there.
fn there(high: f32) -> f32 {
    (LET + ((TOP + 0.8 - FACE - high) / FALLS).sqrt()) / DROP
}
/// Tooth by tooth: up, a little too far, and back against the pawl.
fn teeth(k: f32, n: f32) -> f32 {
    let x = k.clamp(0.0, 1.0) * n;
    let u = x.fract();
    ((x.floor() + 1.10 * ease((u / 0.62).min(1.0)) - 0.10 * ease(((u - 0.62) / 0.2).clamp(0.0, 1.0))) / n).min(1.0)
}
/// From where it is hauled up.
fn hauled(c: &Cue, l: &Cargo, n: Nth) -> f32 {
    match n.from { 0 => REST, 1 => FACE + lying(c, l, n.blows, true, n.over).high + 1.4, 2 => 100.0, _ => FACE + lying(c, l, n.blows, false, n.over).high }
}
/// How high the underside of it is.
fn tup(c: &Cue, l: &Cargo) -> f32 {
    let b = c.beat;
    let n = Nth::of(b.arg);
    let creak = 0.25 * c.sway(0.7, 0.0) + 0.15 * c.sway(1.9, 0.3);
    let rests = 1.3 * c.sway(0.075, 0.0);
    match b.what {
        HAUL => { let from = hauled(c, l, n); from + (TOP - from) * teeth((c.k - 0.04) / 0.92, ((TOP - from) / 7.0).round().max(2.0)) }
        HANG => TOP + creak * c.over(0.0, 0.1, 0.9, 1.0) - match n.how { 1 => 7.0 * ease(((c.k - 0.52) / 0.03).clamp(0.0, 1.0)) * (1.0 - teeth((c.k - 0.70) / 0.12, 2.0)), _ => 0.0 },
        FALL => {
            let low = FACE + struck(c, l, n).high;
            let t = c.since();
            if t < LET {
                return TOP + 0.8 * ease((t / 0.14).min(1.0));
            }
            let far = FALLS * (t - LET).powi(2);
            let at = TOP + 0.8 - far;
            if at > low {
                return at;
            }
            // it jumps, and jumps once more, and lies there
            let u = t - there(low - FACE) * DROP;
            low + 5.0 * hump(u / 0.30) + 1.4 * hump((u - 0.30) / 0.16)
        }
        // down, as gently as it can, until there is a finger's breadth between
        NEAR => { let low = FACE + lying(c, l, n.blows, true, n.over).high + 1.4; TOP + (low - TOP) * c.from(0.0, 0.62) + 0.35 * c.sway(0.31, 0.0) * c.from(0.62, 0.72) * (1.0 - c.from(0.94, 1.0)) }
        FOLD | OVER | SQUARE => { let low = FACE + lying(c, l, n.blows, false, n.over).high; low + (100.0 - low) * teeth((c.k - 0.02) / 0.44, 8.0) }
        SHOW | OUT => {
            let low = FACE + lying(c, l, n.blows, false, false).high;
            let up = if n.from == 0 { REST } else { low + (REST - low) * teeth((c.k - 0.02) / 0.40, 7.0) };
            up + if b.what == OUT { rests * c.from(0.5, 1.0) } else { 0.0 }
        }
        LOOK => REST - 11.0 * c.over(0.0, 0.3, 0.75, 1.0),
        IDLE => REST + rests,
        _ => REST,
    }
}
/// How hard everything shakes: for a while after a blow.
fn quake(c: &Cue, l: &Cargo) -> f32 {
    if !c.is(FALL) {
        return 0.0;
    }
    let u = c.since() - there(struck(c, l, Nth::of(c.beat.arg)).high) * DROP;
    if u <= 0.0 { 0.0 } else { (-3.4 * u).exp() * (1.0 - c.from(0.9, 1.0)) }
}

fn railed(l: &Cargo) -> Vec3 {
    RAILED + Vec3::Y * l.lift()
}
/// Where whoever it is is now.
fn whom(c: &Cue, l: &Cargo) -> Lie {
    let b = c.beat;
    let n = Nth::of(b.arg);
    match b.what {
        IDLE | TAKE => Lie { at: railed(l), turn: Quat::IDENTITY, curl: 0.0, size: Vec3::ONE, high: 0.0 },
        CARRY => {
            // the feet go off to the side, and then the face comes round and looks up. They turn about their own middle
            let low = lying(c, l, 0, true, false);
            let half = match l.sort { Sort::Body => l.long() * 0.42, _ => 0.0 };
            let (u, v) = (c.from(0.06, 0.56), c.from(0.44, 0.90));
            let turn = Quat::from_rotation_x(FRAC_PI_2 * v) * Quat::from_rotation_z(FRAC_PI_2 * u);
            let (a, z) = (railed(l) - Vec3::Y * half, low.at + along_it(false) * (Vec3::NEG_Y * half));
            let k = c.from(0.05, 0.96);
            let mid = Vec3::new(0.0, 60.0, -50.0);
            let at = a.lerp(mid, k).lerp(mid.lerp(z, k), k);
            Lie { at: at + turn * (Vec3::Y * half), turn, curl: low.curl * c.from(0.3, 0.9), ..low }
        }
        // (the head is lifted, and lies a little higher after that)
        PILLOW => { let q = lying(c, l, 0, true, false); Lie { at: q.at + Vec3::Y * 2.2 * c.over(0.30, 0.42, 0.62, 0.74), ..q } }
        FOLD | OVER | SQUARE => {
            let (from, to) = (lying(c, l, n.blows, false, n.over), lying(c, l, n.blows, true, n.over));
            let k = c.from(0.45, if b.what == SQUARE { 0.74 } else { 0.82 });
            Lie { at: from.at.lerp(to.at, k) + Vec3::Y * if b.what == OVER { 12.0 } else if b.what == SQUARE { 2.0 } else { 0.0 } * hump(k), ..from.to(to, k) }
        }
        FALL => {
            let (from, to) = (lying(c, l, n.blows, true, n.over), struck(c, l, n));
            if n.blows + 1 == enough(c.way) && c.done() {
                // (the middle of a slab is not where the end of a neck is: under the iron it draws itself out to there)
                let u = ease(((c.since() - there(to.high) * DROP) / 0.34).clamp(0.0, 1.0));
                let z = lying(c, l, n.blows + 1, false, n.over);
                return Lie { at: Vec3::new(neck_at(l, was(l, n)) * (1.0 - u) + z.at.x * u, z.at.y, 0.0), ..z };
            }
            let h = tup(c, l) - FACE;
            let k = if c.since() > there(to.high) * DROP { 1.0 } else { ((from.high - h) / (from.high - to.high).max(0.1)).clamp(0.0, 1.0) };
            from.to(to, k)
        }
        SHOW => {
            // held up, like a picture, to the light
            let q = lying(c, l, n.blows, false, false);
            let k = c.over(0.42, 0.62, 0.84, 0.99);
            let h = slab(l) * q.size;
            let lift = Quat::from_rotation_x(-1.05 * k + 0.10 * k * c.sway(0.4, 0.0));
            Lie { at: q.at.lerp(Vec3::new(0.0, FACE + h.y + h.z.max(h.x * 0.8) * 0.95, -7.0), k), turn: lift * q.turn, ..q }
        }
        OUT => {
            let q = lying(c, l, n.blows, false, false);
            let h = slab(l).y;
            // it is turned the right way round, and then the rollers have it
            let yaw = (n.blows - enough(c.way).min(n.blows)).min(3) as f32 * FRAC_PI_2;
            let to = (yaw / TAU).round() * TAU;
            let (u, k) = (c.from(0.10, 0.34), ease(((c.k - 0.32) / 0.48).clamp(0.0, 1.0)));
            let size = q.size.lerp(Vec3::ONE, c.from(0.0, 0.3));
            let x = q.at.x * (1.0 - u) + (PORT.x - q.at.x * (1.0 - u)) * k;
            let y = [(30.0f32, FACE), (52.0, 27.0), (76.0, BELT)].windows(2).fold(FACE, |y, w| if x > w[0].0 { w[0].1 + (w[1].1 - w[0].1) * ((x - w[0].0) / (w[1].0 - w[0].0)).min(1.0) } else { y });
            // (over the edge it tips)
            let tip = -0.32 * hump((x - 14.0) / 44.0);
            Lie { at: Vec3::new(x, (y + h * size.y).max(27.7), 0.0), turn: Quat::from_rotation_z(tip) * Quat::from_rotation_y(yaw + (to - yaw) * u), size, ..q }
        }
        LOOK | PIN => lying(c, l, 0, true, false),
        _ => lying(c, l, n.blows, true, n.over),
    }
}
/// Both wrists together, over their head, where one tong holds them; and the ankles at the other end. (As long as they lie straight.)
fn pinned(l: &Cargo) -> [Vec3; 2] {
    [Vec3::new(-36.6, FACE + 3.0, 0.0), Vec3::new(neck_at(l, Sort::Body) + l.hip[1] + l.leg * 0.985, FACE + 3.4, 0.0)]
}

// ---------------------------------------------------------------------------------------- what it does, and in what order

fn blow(v: &mut Vec<Beat>, r: &mut Rng, l: &Cargo, way: u8, n: Nth, wait: [f32; 2]) {
    let slow = if l.soul { 1.0 } else { 0.55 };
    let teeth = [6.0, 12.0, 4.0, 13.0][n.from];
    v.push(Beat::of(HAUL, n.arg(), teeth * r.range(0.27, 0.35) * if l.soul { 1.0 } else { 0.72 }));
    // and this is all there is to it
    let long = r.range(wait[0], wait[1]) * slow;
    let how = r.below(4);
    v.push(Beat::of(HANG, Nth { how: if long < 1.3 { 0 } else { how }, ..n }.arg(), long.max(0.6)));
    let mut b = Beat::of(FALL, n.arg(), DROP);
    if n.blows + 1 == enough(way) {
        let c = Cue { way, load: Some(*l), beat: b, ..Cue::default() };
        b = b.does(Does::Flattens).at(there(struck(&c, l, n).high));
    }
    v.push(b);
}
/// Off the rail and on to it.
fn laying(l: &Cargo, r: &mut Rng, pillow: f32, pin: bool) -> (Vec<Beat>, bool) {
    let slow: f32 = if l.soul { 1.0 } else { 0.66 };
    let mut v = vec![Beat::new(TAKE, r.range(2.1, 2.7) * slow.max(0.84)), Beat::new(CARRY, r.range(3.4, 4.2) * slow)];
    if l.soul && matches!(l.sort, Sort::Body | Sort::Head) && l.has(Seat::Head) && r.chance(pillow) {
        v.push(Beat::new(PILLOW, r.range(2.4, 3.4)));
    }
    let soft = v.len() > 2;
    if pin && l.sort == Sort::Body {
        v.push(Beat::of(PIN, 4 * soft as u8, r.range(1.8, 2.6) * slow));
    }
    if l.awake && r.chance(0.8) {
        v.push(Beat::of(LOOK, r.below(3) as u8 + 4 * soft as u8, r.range(2.4, 4.4)));
    }
    (v, soft)
}
/// Fold them, or turn them over, or turn it by a quarter; and once more; until it is a slab, and as often as it likes after that.
fn the_rest(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng, soft: bool, more: usize, wait: [f32; 2]) {
    let slow = if l.soul { 1.0 } else { 0.7 };
    let body = l.sort == Sort::Body;
    let over = r.chance(0.6);
    for blows in 1..3 + more {
        let n = Nth { blows, from: 2, over: if body { over && blows == 2 || soft && blows == 1 } else { soft }, how: comes(l) };
        let what = if blows == 1 { if body { FOLD } else { 0 } } else if blows == 2 { if over { OVER } else { 0 } } else { SQUARE };
        let from = if what == 0 { 3 } else { 2 };
        if what != 0 {
            v.push(Beat::of(what, n.arg(), r.range(2.6, 3.4) * slow));
        }
        blow(v, r, l, 0, Nth { from, over: n.over && !(body && blows == 1), ..n }, wait);
    }
    getting_out(v, l, r, 3 + more, soft && !body);
}
fn getting_out(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng, blows: usize, soft: bool) {
    let n = Nth { blows, from: 3, over: soft, how: comes(l) };
    let show = l.soul && r.chance(0.85);
    if show {
        v.push(Beat::of(SHOW, n.arg(), r.range(4.0, 5.6)));
    }
    v.push(Beat::of(OUT, Nth { from: if show { 0 } else { 3 }, ..n }.arg(), r.range(3.4, 4.2) * if l.soul { 1.0 } else { 0.8 }).does(Does::Gives(0, 1)).at(0.86));
}
fn flatten(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let (mut v, soft) = laying(l, r, 0.6, true);
    let wait = if l.awake { [2.4, 6.0] } else { [0.8, 1.6] };
    blow(&mut v, r, l, 0, Nth { blows: 0, from: 0, over: soft, how: comes(l) }, wait);
    let more = r.below(4);
    the_rest(&mut v, l, r, soft, more, if l.awake { [0.9, 3.0] } else { [0.4, 1.0] });
    v
}
fn one_blow(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let (mut v, soft) = laying(l, r, 0.8, false);
    let n = Nth { blows: 0, from: 0, over: soft, how: comes(l) };
    blow(&mut v, r, l, 1, n, if l.awake { [5.0, 9.0] } else { [2.4, 5.0] });
    if r.chance(0.4) {
        // (it takes a second breath)
        let at = v.len() - 1;
        v.insert(at, Beat::of(HANG, Nth { how: r.below(4), ..n }.arg(), r.range(2.0, 3.4)));
    }
    getting_out(&mut v, l, r, 1, soft);
    v
}
fn let_it_hang(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let (mut v, soft) = laying(l, r, 0.9, true);
    let n = Nth { blows: 0, from: 0, over: soft, how: comes(l) };
    let long = if l.soul { 1.0 } else { 0.4 };
    v.push(Beat::of(HAUL, n.arg(), r.range(1.8, 2.4)));
    for _ in 0..2 + r.below(2) {
        v.push(Beat::of(HANG, Nth { how: r.below(4), ..n }.arg(), r.range(5.0, 9.0) * long));
    }
    // it is only being let down
    v.push(Beat::of(NEAR, n.arg(), r.range(8.0, 11.0) * long.max(0.6)));
    blow(&mut v, r, l, 0, Nth { from: 1, ..n }, [3.0, 7.0]);
    let more = r.below(2);
    the_rest(&mut v, l, r, soft, more, [0.9, 2.4]);
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        CARRY | OVER | SQUARE | OUT => Touch::Carried,
        PILLOW | PIN | FOLD => Touch::Held,
        LOOK | SHOW => Touch::Looked,
        HAUL | HANG | NEAR => Touch::Waits,
        FALL => Touch::Pressed,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// A pair of tongs: what is between them, which way they point and which way they open, and how far apart they are there.
#[derive(Clone, Copy)]
struct Tong {
    on: Vec3,
    dir: Vec3,
    wide: Vec3,
    gap: f32,
    /// (the elbow is up)
    up: f32,
}
impl Tong {
    fn to(self, o: Tong, k: f32) -> Tong {
        Tong { on: self.on.lerp(o.on, k), dir: self.dir.lerp(o.dir, k).normalize_or(Vec3::NEG_Y), wide: self.wide.lerp(o.wide, k).normalize_or(Vec3::Z), gap: self.gap + (o.gap - self.gap) * k, up: self.up + (o.up - self.up) * k }
    }
    fn lifted(self, by: f32) -> Tong {
        Tong { on: self.on + Vec3::Y * by, ..self }
    }
}
fn tongs(c: &Cue, l: &Cargo, w: &Lie, i: usize) -> Tong {
    let q = LR[i];
    let b = c.beat;
    let n = Nth::of(b.arg);
    let down = Vec3::new(0.0, -1.0, 0.0);
    let rest = Tong { on: Vec3::new(q * (45.0 + 1.0 * c.sway(0.06, 0.2 * i as f32)), 34.0 + 1.5 * c.sway(0.09, 0.3 * i as f32), -33.0), dir: down, wide: Vec3::Z, gap: 3.0 + 1.2 * c.sway(0.21, 0.4 * i as f32), up: 0.0 };
    let high = Tong { on: Vec3::new(q * 44.0, 66.0, -30.0), gap: 5.0, up: 0.2, ..rest };
    let idle = if i == 0 {
        // now and then it goes over to the cushion, and puts that straight
        let t = (c.t * 0.055).fract();
        let k = ease(((t - 0.50) / 0.10).clamp(0.0, 1.0)) * (1.0 - ease(((t - 0.86) / 0.10).clamp(0.0, 1.0)));
        rest.to(Tong { on: CUSHIONED + Vec3::new(0.0, 5.0 - 3.4 * hump((t - 0.64) / 0.05) - 3.4 * hump((t - 0.72) / 0.05), 0.0), dir: Vec3::new(0.3, -0.95, 0.0).normalize(), gap: 3.4, up: 0.5, ..rest }, k)
    } else {
        rest
    };
    let body = l.sort == Sort::Body;
    let legs = l.has(Seat::LegL) || l.has(Seat::LegR);
    let arms = l.has(Seat::ArmL) || l.has(Seat::ArmR);
    // by the neck, and by both ankles; or by whatever else there is at the two ends
    let on = |p: Vec3| w.at + w.turn * (p * w.size);
    let (hold, gap) = match (l.sort, i) {
        (Sort::Body, 0) => (on(Vec3::new(0.0, -1.0, 0.0)), 2.6),
        (Sort::Body, _) if legs => (on(Vec3::new(0.0, 1.0 - l.hip[1] - l.leg, 0.0).lerp(Vec3::new(0.0, -0.9 * l.hip[1] - 0.2 * l.leg, -0.42 * l.leg), w.curl)), l.hip[0] + 2.2),
        (Sort::Body, _) => (on(Vec3::new(0.0, -l.hip[1], 0.0)), l.hip[0] + 4.0),
        (Sort::Head, _) => (on(Vec3::new(q * -2.0, l.head[0] * 0.62, 0.0)), l.head[1] * 0.5 + 0.4),
        _ => (on(Vec3::new(0.0, l.half.y * 0.55 * -q, 0.0)), l.half.x.max(l.half.z) + 0.2),
    };
    let front = Tong { on: hold, dir: Vec3::new(0.0, -0.12, -1.0).normalize(), wide: Vec3::X, gap, up: 0.5 };
    let top = Tong { on: hold, dir: down, wide: Vec3::Z, gap, up: 0.5 };
    let [wrists, ankles] = pinned(l);
    // (a head is carried by one of them)
    let alone = l.sort == Sort::Head && i == 1;
    let pin = if i == 0 { if body && arms { Tong { on: wrists, gap: 2.6, ..top } } else { high } } else if body && legs { Tong { on: ankles, gap: l.hip[0] + 1.6, ..top } } else { high };
    // the two ends of a slab
    let h = slab(l) * w.size;
    let across = w.turn.inverse() * Vec3::X;
    let end = Tong { on: w.at + Vec3::X * q * (h.x * across.x.abs() + h.z * across.z.abs() - 1.0), dir: Vec3::new(-q * 0.55, -0.83, 0.0).normalize(), wide: Vec3::new(-q * 0.83, 0.55, 0.0).normalize(), gap: h.y + 0.5, up: 0.4 };
    // the cushion, back to its place; and it is patted twice, until it is as it was
    let put_back = |from: f32| {
        let pat = 3.6 * c.from(from + 0.22, from + 0.25) * (1.0 - hump((c.k - from - 0.26) / 0.05)) * (1.0 - hump((c.k - from - 0.32) / 0.05));
        Tong { on: cushion(c, l).0 + Vec3::Y * (1.0 + pat), dir: Vec3::new(0.30, -0.95, 0.0).normalize(), gap: 5.4, ..top }
    };
    match b.what {
        TAKE if !alone => high.to(Tong { on: hold + Vec3::Z * 9.0, gap: gap + 5.0, ..front }, c.from(0.0, 0.66)).to(Tong { gap: gap + 5.0, ..front }, c.from(0.60, 0.80)).to(front, c.from(0.80, 0.94)),
        CARRY if !alone => front.to(top, c.from(0.30, 0.86)),
        PILLOW if i == 0 => {
            // it lets go of the neck, fetches the cushion, and pushes it under; and then it pats it
            let pad = Tong { on: cushion(c, l).0 + Vec3::Y * 1.0, dir: Vec3::new(0.30, -0.95, 0.0).normalize(), gap: 5.8, ..top };
            let pat = Tong { on: pad.on + Vec3::new(-4.0, 6.0 - 5.0 * hump((c.k - 0.80) / 0.09) - 5.0 * hump((c.k - 0.90) / 0.09), 0.0), gap: 3.0, ..pad };
            top.to(pad.lifted(10.0), c.from(0.0, 0.16)).to(pad, c.from(0.16, 0.28)).to(pat, c.from(0.70, 0.80))
        }
        PILLOW if !alone => top,
        PIN => {
            let from = if i == 0 { let k = c.from(0.0, 0.26); top.lifted(9.0 * k).to(Tong { on: wrist(c, l, 0).lerp(wrist(c, l, 1), 0.5), gap: 5.0 - 2.4 * c.from(0.26, 0.4), ..top }, k) } else { top };
            if i == 0 && !arms { top.lifted(9.0).to(high, c.k) } else if i == 0 { from } else { top.to(pin, c.k) }
        }
        LOOK | HAUL | HANG | FALL | NEAR if n.blows == 0 => {
            if c.way == 1 || !body { if c.was.what == CARRY || c.was.what == PILLOW { top.lifted(6.0 * c.from(0.0, 0.2)).to(high, c.from(0.1, 1.0)) } else { high } } else { pin }
        }
        // the ankles are carried over, to where the chest is
        FOLD if i == 0 && soft(l, n) => pin.lifted(6.0 * c.from(0.0, 0.2)).to(put_back(0.60), c.from(0.2, 0.56)).to(high, c.from(0.94, 1.0) * 0.4),
        FOLD => if i == 1 && legs { pin.to(top, c.from(0.0, 0.40)).to(high, c.from(0.84, 1.0)) } else { pin.lifted(6.0 * c.from(0.0, 0.2)).to(high, c.from(0.1, 0.6)) },
        OVER => {
            let a = Tong { on: w.at + Vec3::new(if i == 0 { -7.0 } else { 0.62 * l.hip[1] + 6.0 }, 2.0, 0.0), gap: 7.0, dir: Vec3::new(-q * 0.4, -0.92, 0.0).normalize(), ..top };
            high.to(a.lifted(8.0), c.from(0.10, 0.34)).to(a, c.from(0.34, 0.44)).to(high, c.from(0.82, 1.0))
        }
        SQUARE => {
            // one of them holds it down in the middle, and the other takes a corner round
            let a = if i == 0 { Tong { on: w.at + Vec3::Y * 3.0, gap: 3.4, ..top } } else { Tong { on: w.at + w.turn * Vec3::new(h.x - 1.0, 0.0, 0.0), gap: h.y + 0.6, up: 0.25, ..end } };
            high.to(a.lifted(8.0), c.from(0.06, 0.34)).to(a, c.from(0.34, 0.44)).to(high, c.from(0.74, 1.0))
        }
        SHOW => high.to(Tong { gap: end.gap + 3.0, ..end }.lifted(4.0), c.from(0.06, 0.34)).to(end, c.from(0.34, 0.42)),
        OUT => {
            // pushed off the anvil; the rest it does by itself
            let from = if n.from == 0 { end } else { high };
            let push = Tong { on: Vec3::new((w.at.x - h.x * across.x.abs() - h.z * across.z.abs() - 1.5).min(8.0), FACE + 4.0, 0.0), dir: Vec3::new(0.35, -0.94, 0.0).normalize(), gap: 1.0, ..top };
            let home = |t: Tong, k: f32| t.to(idle, k).lifted(12.0 * hump(k));
            if i == 1 {
                home(from.to(high, c.from(0.08, 0.5)), c.from(0.56, 1.0))
            } else if soft(l, n) {
                home(from.to(push, c.from(0.04, 0.34)).to(put_back(0.58), c.from(0.44, 0.58)), c.from(0.90, 1.0))
            } else {
                home(from.to(push, c.from(0.04, 0.34)), c.from(0.58, 1.0))
            }
        }
        IDLE => idle,
        _ => high,
    }
}
const CUSHIONED: Vec3 = Vec3::new(-37.6, 34.8, 0.0);
/// The small cushion: at the end of the anvil, or under somebody's head, from when it was put there until it is put back. And how far it has been squashed.
fn cushion(c: &Cue, l: &Cargo) -> (Vec3, f32) {
    let home = CUSHIONED;
    let n = Nth::of(c.beat.arg);
    // (while it hangs the number says something else; but under a slab that is not somebody's there is only ever a head's)
    let whose = if c.is(HANG) && l.sort == Sort::Cube { Sort::Head } else { was(l, n) };
    let under = Vec3::new(neck_at(l, whose) - l.head[0] * 0.55, 34.8, 0.0);
    let flat = if n.blows > 0 { 0.6 } else { 0.0 };
    match c.beat.what {
        PILLOW => (home.lerp(under, c.from(0.32, 0.60)), 0.0),
        PIN | LOOK if c.beat.arg & 4 == 4 => (under, 0.0),
        PIN | LOOK | IDLE | TAKE | CARRY => (home, 0.0),
        _ if !soft(l, n) => (home, 0.0),
        // and it is put back, and patted
        FOLD => { let k = c.from(0.60, 0.82); (under.lerp(home, k) + Vec3::Y * 3.0 * hump(k), 0.6 * (1.0 - c.from(0.86, 0.94))) }
        OUT => { let k = c.from(0.58, 0.80); (under.lerp(home, k) + Vec3::Y * 3.0 * hump(k), 0.6 * (1.0 - c.from(0.86, 0.94))) }
        _ => (under, flat),
    }
}
/// Where a wrist of theirs is while it is brought up over their head, and held there after that.
fn wrist(c: &Cue, l: &Cargo, i: usize) -> Vec3 {
    let side = LR[i];
    let q = lying(c, l, 0, true, false);
    let from = q.at + q.turn * Vec3::new(side * (l.shoulder[0] + 1.5), -l.shoulder[1] - l.arm * 0.93, 0.0);
    let to = pinned(l)[0] + Vec3::Z * side * 2.0;
    let k = match c.beat.what { PIN => c.from(0.34, 0.92), _ => 1.0 };
    // (over the face, and not through it)
    from.lerp(to, k) + Vec3::Y * l.arm * 0.72 * hump(k)
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, soul: false, sort: Sort::Head, ..Cargo::somebody() });
    let b = c.beat;
    let w = whom(c, &l);
    let low = tup(c, &l);
    let shock = quake(c, &l);
    // ---- the hammer, and the chain all the way back to the drum
    j.slide(TUP, Vec3::Y * (low - REST));
    let ring = low + RING;
    for (i, id) in LINK.into_iter().enumerate() {
        let s = 4.0 + i as f32 * 3.0 * BIG;
        let ((a, u), (z, v)) = (along(REST + RING, s), along(ring, s));
        // (it is slack for a moment when the weight has gone out of it)
        let loose = if i < 5 { 1.6 * shock * (c.t * 37.0 + i as f32 * 1.9).sin() } else { 0.0 };
        j.slide(id, z - a + Vec3::X * loose).turn(id, Vec3::X, (v - u).to_degrees());
    }
    let went = ring - REST - RING;
    j.turn(DRUM, Vec3::X, -(went / 8.0).to_degrees());
    j.turn(PINION, Vec3::X, (went / 8.0 * 17.0 / 7.0).to_degrees());
    j.turn(SHEAVE, Vec3::X, (went / WHEEL[2]).to_degrees());
    // the pawl rides over every tooth and drops behind it; and it is lifted out when it is time
    let tooth = (went / 8.0 / TAU * 12.0).rem_euclid(1.0);
    let out = match b.what { FALL => 34.0 * c.over(0.01, 0.06, 0.70, 0.86), NEAR => 30.0 * c.over(0.0, 0.03, 0.62, 0.66), _ => 0.0 };
    j.turn(PAWL, Vec3::X, -(8.0 * tooth.powi(2)).max(out));
    // ---- what it looks with. It goes to and fro behind the slit, and stops over a face
    let face = if b.what == FALL { neck_at(&l, was(&l, Nth::of(b.arg))) } else { w.at.x } - if l.sort == Sort::Cube { 0.0 } else { 0.4 * l.head[0] * (1.0 - w.curl) };
    let free = c.eye.map_or(19.0 * c.sway(0.055, 0.0), |e| (e.x * 0.32).clamp(-20.0, 20.0) + 1.4 * c.sway(0.21, 0.0));
    let look = match b.what {
        IDLE => free,
        TAKE => 8.0 * c.sway(0.3, 0.0),
        LOOK => { let feet = face + l.long() * 0.8; let k = match b.arg & 3 { 0 => hump(c.k), 1 => 1.0 - c.from(0.1, 0.8), _ => 0.5 - 0.5 * (c.k * TAU * 1.5).cos() }; face + (feet - face) * k }
        HANG if Nth::of(b.arg).how == 2 => face + (20.0 - face) * c.over(0.12, 0.46, 0.54, 0.88),
        SHOW => 15.0 * c.sway(0.22, 0.0) * c.over(0.4, 0.6, 0.85, 1.0),
        OUT => { let x = w.at.x.clamp(-20.0, 20.0); x + (free - x) * c.from(0.80, 1.0) }
        _ => face + 0.9 * c.sway(0.5, 0.0),
    };
    j.slide(EYE, Vec3::X * look.clamp(-20.0, 20.0));
    // (when somebody speaks it opens a little further)
    j.size(EYE, Vec3::new(1.0, 1.0 + 0.28 * ease((c.voice * 2.0).min(1.0)), 1.0));
    // (the lamp goes out, and comes on again, and nobody knows what for)
    if b.what == HANG && Nth::of(b.arg).how == 3 {
        let dark = c.over(0.40, 0.42, 0.66, 0.68);
        j.size(EYE, Vec3::new(1.0, 1.0 - 0.94 * dark, 1.0));
    }
    // ---- the arms
    for (i, q) in LR.into_iter().enumerate() {
        let [a, e, h, u, v] = ARM[i];
        let g = tongs(c, &l, &w, i);
        let shake = Vec3::new((c.t * 83.0 + i as f32).sin(), (c.t * 97.0).cos(), 0.0) * 1.1 * shock;
        // (from the wrist to whatever is between the tips it is sixteen and a half)
        let from = Vec3::from(SHOULDER[0]) * Vec3::new(q, 1.0, 1.0);
        j.reach([a, e, h], from + (g.on - g.dir * 16.5 - from).clamp_length_max(74.0) + shake, Vec3::new(q * 1.0, -0.2, -0.3).lerp(Vec3::new(q * 0.8, 0.9, -0.2), g.up));
        j.face(h, both(Vec3::NEG_Y, Vec3::X, g.dir, g.wide), 1.0);
        let open = ((g.gap - 1.6) / 12.4).clamp(-0.12, 0.8).asin().to_degrees();
        j.turn(u, Vec3::Z, -open).turn(v, Vec3::Z, open);
    }
    let (pad, flat) = cushion(c, &l);
    j.slide(CUSHION, pad - CUSHIONED).size(CUSHION, Vec3::new(1.0 + 0.2 * flat, 1.0 - flat, 1.0 + 0.2 * flat));
    // ---- the rollers, and whatever hangs
    let far = if b.what == OUT { w.at.x } else { 0.0 };
    for id in ROLLER {
        // (five times round by the time it is out, so that they stand as they did)
        j.turn(id, Vec3::Z, -1800.0 * far / PORT.x);
    }
    for (i, id) in HUNG.into_iter().chain(LAMP).enumerate() {
        let f = i as f32;
        j.turn(id, if i < 3 { Vec3::X } else { Vec3::Z }, 1.0 * c.sway(0.27 + 0.05 * f, 0.2 * f) + 13.0 * shock * (c.since() * (8.0 + f)).sin());
    }
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if hand != 0 {
        return None;
    }
    let w = whom(c, &l);
    let here = place(w.at, w.turn);
    if l.sort == Sort::Cube {
        return Some(Grip { at: here, held: Held { size: w.size, ..Held::hung() } });
    }
    let b = c.beat;
    let n = Nth::of(b.arg);
    let mut h = Held { curl: w.curl, size: w.size, laid: match b.what { IDLE | TAKE => 0.0, CARRY => c.from(0.44, 0.9), _ => 1.0 }, ..Held::hung() };
    if l.sort == Sort::Body {
        let at = |p: Vec3| here.inverse().transform_point3(p) / w.size;
        // ---- by the ankles, as long as they are carried; and then by those and the wrists
        if b.what == CARRY || b.what == TAKE && c.k > 0.94 {
            for (i, s) in [Seat::LegL, Seat::LegR].into_iter().enumerate().filter(|s| l.has(s.1)) {
                let long = Vec3::new(s.side() * l.hip[0], -l.hip[1] - l.leg * 0.985, 0.0);
                h.at[2 + i] = Some(long.lerp(Vec3::new(s.side() * l.hip[0], -0.9 * l.hip[1] - 0.2 * l.leg, -0.42 * l.leg), w.curl));
            }
        }
        let up = c.way != 1 && (b.what == PIN || n.blows == 0 && matches!(b.what, LOOK | HAUL | HANG | NEAR | FALL));
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            if !l.has(s) || !up {
                continue;
            }
            if s.arm() {
                h.at[i] = Some(at(wrist(c, &l, i)));
            } else if b.what != PIN || c.k > 0.9 {
                h.at[i] = Some(at(pinned(&l)[1] + Vec3::Z * s.side() * l.hip[0]));
            }
        }
        h.shake = 0.9 * quake(c, &l);
        h.slack = if n.blows > 0 { 0.6 } else { 0.0 };
    }
    Some(Grip { at: here, held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let eye = j.point(EYE, [0.0, REST + 22.0, -22.0]);
    let b = c.beat;
    let dark = b.what == HANG && Nth::of(b.arg).how == 3 && c.k > 0.41 && c.k < 0.67;
    if !dark {
        out.push(Fx { what: Stuff::Glow, at: eye - Vec3::Y * 3.0, way: Vec3::X * 84.0, much: 0.75, hue: 0xFFA060 });
    }
    for id in LAMP {
        out.push(Fx { what: Stuff::Glow, at: j.pivot(id) - Vec3::new(0.0, 16.0, 6.0), way: Vec3::X * 190.0, much: 0.55, hue: 0xFFC890 });
    }
    let Some(l) = c.load else { return };
    let n = Nth::of(b.arg);
    let w = whom(c, &l);
    let top = FACE + w.high;
    if b.what == FALL {
        let u = c.since() - there(struck(c, &l, n).high) * DROP;
        if (0.0..0.62).contains(&u) {
            let k = 1.0 - u / 0.62;
            // ---- sparks along both edges, scale off the anvil, and the dust of years out of the roof
            for q in LR {
                for x in [-22.0f32, 0.0, 22.0] {
                    out.push(Fx { what: Stuff::Sparks, at: Vec3::new(x, top + 0.5, q * 13.0), way: Vec3::new(x * 1.3, 24.0, q * 54.0), much: 0.9 * k, hue: 0xFFB050 });
                }
                out.push(Fx { what: Stuff::Dust, at: Vec3::new(q * 40.0, 5.0, -8.0), way: Vec3::new(q * 30.0, 18.0, -20.0), much: k, hue: 0x9A8878 });
                out.push(Fx { what: Stuff::Dust, at: Vec3::new(q * 38.0, 196.0, 4.0), way: Vec3::new(0.0, -50.0, 0.0), much: 0.8 * k, hue: 0x8A7A68 });
            }
            if k > 0.5 {
                out.push(Fx { what: Stuff::Shards, at: Vec3::new(w.at.x + 8.0, top, 0.0), way: Vec3::new(10.0, 16.0, -60.0), much: k, hue: 0xB0A898 });
                out.push(Fx { what: Stuff::Arc, at: Vec3::new(w.at.x - 4.0, top, -10.0), way: Vec3::new(18.0, 1.0, -4.0), much: k, hue: 0x9AD0FF });
            }
            out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, top + 3.0, -22.0), way: Vec3::X * 170.0, much: 1.7 * k, hue: 0xFFC070 });
        }
    }
    // what drips off the table, and off the chain above them while it hangs there
    if n.blows > 0 && b.what != OUT {
        out.push(Fx { what: Stuff::Drip, at: Vec3::new(8.0, 23.0, -15.0), way: Vec3::NEG_Y * 19.0, much: 0.5, hue: 0x1A1210 });
    }
    if b.what == HANG && (c.t * 0.45).fract() < 0.3 {
        out.push(Fx { what: Stuff::Drip, at: Vec3::new(-20.0, TOP - 1.0, -4.0), way: Vec3::NEG_Y * (TOP - top - 2.0) * ((c.t * 0.45).fract() / 0.3), much: 0.1, hue: 0x2A2018 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.05, "servo", 0.5), Heard(0.84, "clamp", 0.7), Heard(0.90, "clamp", 0.6)],
        CARRY => &[Heard(0.04, "servo", 0.5), Heard(0.45, "servo", 0.4), Heard(0.94, "bump", 0.5)],
        PILLOW => &[Heard(0.05, "servo", 0.3), Heard(0.34, "cloth", 0.5), Heard(0.84, "cloth", 0.4), Heard(0.94, "cloth", 0.4)],
        PIN => &[Heard(0.24, "clamp", 0.5), Heard(0.45, "strain", 0.4), Heard(0.92, "clamp", 0.6)],
        LOOK => &[Heard(0.05, "ratchet", 0.3), Heard(0.4, "servo", 0.2)],
        // one can count them
        HAUL if Nth::of(b.arg).from % 2 == 1 => &[Heard(0.05, "chain", 0.6), Heard(0.08, "ratchet", 0.8), Heard(0.16, "ratchet", 0.8), Heard(0.24, "ratchet", 0.8), Heard(0.32, "ratchet", 0.8), Heard(0.40, "ratchet", 0.8), Heard(0.48, "ratchet", 0.8), Heard(0.56, "ratchet", 0.8), Heard(0.64, "ratchet", 0.8), Heard(0.72, "ratchet", 0.8), Heard(0.80, "ratchet", 0.8), Heard(0.88, "ratchet", 0.8), Heard(0.95, "ratchet", 0.9)],
        HAUL => &[Heard(0.05, "chain", 0.6), Heard(0.16, "ratchet", 0.8), Heard(0.32, "ratchet", 0.8), Heard(0.48, "ratchet", 0.8), Heard(0.64, "ratchet", 0.8), Heard(0.80, "ratchet", 0.8), Heard(0.95, "ratchet", 0.9)],
        HANG => match Nth::of(b.arg).how {
            1 => &[Heard(0.10, "chain_taut", 0.4), Heard(0.52, "clash", 0.5), Heard(0.55, "chain_taut", 0.8), Heard(0.75, "ratchet", 0.7), Heard(0.81, "ratchet", 0.7)],
            3 => &[Heard(0.10, "chain_taut", 0.4), Heard(0.40, "click", 0.4), Heard(0.66, "click", 0.4)],
            _ => &[Heard(0.10, "chain_taut", 0.4), Heard(0.60, "chain_taut", 0.3)],
        },
        NEAR => &[Heard(0.02, "clamp", 0.6), Heard(0.06, "chain", 0.5), Heard(0.34, "chain_taut", 0.4), Heard(0.62, "clamp", 0.5)],
        FALL => &[Heard(0.11, "clamp", 1.0), Heard(0.16, "chain", 0.9), Heard(0.48, "drop_hammer", 1.0), Heard(0.50, "deep_crunch", 0.8), Heard(0.66, "clash", 0.5), Heard(0.74, "gravel", 0.4)],
        FOLD => &[Heard(0.04, "chain", 0.5), Heard(0.12, "ratchet", 0.6), Heard(0.24, "ratchet", 0.6), Heard(0.36, "ratchet", 0.6), Heard(0.50, "strain", 0.6), Heard(0.78, "crunch", 0.6)],
        OVER | SQUARE => &[Heard(0.04, "chain", 0.5), Heard(0.12, "ratchet", 0.6), Heard(0.24, "ratchet", 0.6), Heard(0.36, "ratchet", 0.6), Heard(0.44, "clamp", 0.6), Heard(0.80, "metal", 0.7)],
        SHOW => &[Heard(0.04, "chain", 0.5), Heard(0.38, "clamp", 0.6), Heard(0.44, "tear", 0.5), Heard(0.98, "metal", 0.6)],
        OUT => &[Heard(0.32, "scrape", 0.7), Heard(0.60, "rumble", 0.5), Heard(0.86, "drop_in", 0.6)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::HAMMER,
    draw: frame,
    calls: "the hammer",
    says: "Two tons of iron on a chain, over an anvil with a cushion on it. It is hauled up quickly, and then it is in no hurry.",
    ways: &[
        Way { calls: "flatten", says: "Three blows at the least. In between they are folded, and turned over, the way it is done with a blank.", plan: flatten },
        Way { calls: "one blow", says: "They are laid down curled up, as one sleeps, and it is only let go once.", plan: one_blow },
        Way { calls: "let it hang", says: "It goes up and stays there. Then it is let down, as gently as can be, to a finger's breadth above them; and goes up again.", plan: let_it_hang },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("winch", 0.25)),
    places: 0,
    ports: &[Port { at: [0.0, 140.0, -62.0], way: [0.0, 0.0, 1.0] }, Port { at: [76.0, 30.0, 0.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-38.0, 0.0, -22.0, 36.0, 34.0, 22.0], [44.0, 0.0, -38.0, 70.0, 216.0, 38.0], [-70.0, 0.0, -38.0, -44.0, 216.0, 38.0], [36.0, 0.0, 38.0, 52.0, 90.0, 58.0], [-52.0, 0.0, 38.0, -36.0, 90.0, 58.0]],
}];
