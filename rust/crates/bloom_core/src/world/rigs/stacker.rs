//! The stacker. It stands with a leg at each corner over what it has collected, as something stands over its eggs, and there are twenty-seven of them if it is full.
//!
//! What comes out of the box comes here: somebody, as large as a hat box. Two broad hands, padded, take that off the belt. The floors above the place it is meant for are hauled up on
//! ropes, with everybody who is on them, row over row of long teeth, as something opens its mouth; an arm goes in over the heads of the ones in front, sets it down, pats it straight, and comes out; and it
//! shuts again. It is put down so that whoever is in there looks out.
//!
//! So there is a wall, three by three, and every stone in it is awake. They cannot turn their heads, for there is nothing to turn. Out of the corner of an eye each of them sees the one
//! beside it. There is a mirror on a hook. The machine has got into the way of taking that, when there is nothing else to do, and holding it up in front of one of them for a while;
//! nobody has told it to. And over the front of it all there is a blind, on a roller, with its cord worn black: the crew pull it down when they go home.

use super::shapes::{Skin, OILED, RUB};
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ---- the beats
const COME: u8 = 1;
const GRIP: u8 = 2;
const LIFT: u8 = 3;
const OVER: u8 = 4;
const DOWN: u8 = 5;
const SET: u8 = 6;
const TAP: u8 = 7;
const UP: u8 = 8;
const LEAVE: u8 = 17;
const FETCH: u8 = 9;
const SHOW: u8 = 10;
const HANG: u8 = 11;
const HOME: u8 = 12;
const GO: u8 = 13;
const BACK: u8 = 14;
const LAY: u8 = 15;
const ROUND: u8 = 16;

// ---- the joints
const BRIDGE: u8 = 1;
const CAR: u8 = 2;
const MAST: [u8; 3] = [3, 4, 5];
/// (an arm that is drawn out like a telescope, either way)
const REACH: [u8; 5] = [6, 7, 34, 35, 36];
const WRIST: u8 = 8;
const HAND: [u8; 2] = [9, 10];
const FINGERS: [u8; 2] = [11, 12];
const GLASS: u8 = 13;
const WINCH: u8 = 14;
const WHEEL: [u8; 4] = [15, 16, 17, 18];
const CORD: u8 = 19;
/// one for every floor but the lowest, row by row, and from in front of the row and from behind
const COMB: [[[u8; 2]; 3]; 2] = [[[20, 21], [22, 23], [24, 25]], [[26, 27], [28, 29], [30, 31]]];
const LUNG: [u8; 2] = [32, 33];
/// the two upper floors, what each corner of them hangs by, and what winds that up
const TIER: [u8; 2] = [40, 41];
const ROPE: [u8; 4] = [42, 43, 44, 45];
const JACK: [u8; 4] = [46, 47, 48, 49];
/// what hangs from the front of those floors
const FANG: [u8; 2] = [37, 38];

/// How far apart they are, whichever way, and how high the lowest of them stand.
const STEP: f32 = 30.0;
const FLOOR: f32 = 4.0;
/// Where they lie on the belt that brings them. The crane does not go out over that: it comes down between the belt and the stack, and reaches.
const PORT: Vec3 = Vec3::new(0.0, 34.0, -78.0);
const LANE: f32 = -58.0;
const EDGE: f32 = -53.0;
/// How far the floors are hauled up, for the arm and what it has to go in between.
const GAPE: f32 = 38.0;
/// The middle of what is between its hands, as it is drawn: high enough to be carried over everybody. And the wrist is so far above that.
const HIGH: f32 = 108.0;
const ABOVE: f32 = 20.0;
/// Where the mirror is held by, when it hangs on its hook; and how far under that the middle of it is. (There is not much room before the stack, and others pass there.)
const HOOK: Vec3 = Vec3::new(-47.0, 101.0, -54.2);
const LOOKS: f32 = 14.0;

/// Where place `i` is: the middle of the floor of it. Which way whoever is in it looks: to the side they stand at; and whoever is in the middle, where nobody stands at any side, looks up if there is
/// nobody on top of them.
fn cell(i: usize) -> (Vec3, Quat) {
    let (a, b, up) = (i % 3, i / 3 % 3, i / 9);
    let at = Vec3::new((a as f32 - 1.0) * STEP, FLOOR + up as f32 * STEP, (b as f32 - 1.0) * STEP);
    let turn = match (a, b, up) { (_, 0, _) => 0.0, (_, 2, _) => PI, (0, _, _) => FRAC_PI_2, (2, _, _) => -FRAC_PI_2, (_, _, 2) => return (at, Quat::from_rotation_x(FRAC_PI_2)), _ => 0.0 };
    (at, Quat::from_rotation_y(turn))
}
/// How far its wrist is turned for that.
fn yaw(i: usize) -> f32 {
    match (i % 3, i / 3 % 3) { (_, 0) => 0.0, (_, 2) => 180.0, (0, _) => 90.0, (2, _) => -90.0, _ => 0.0 }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // ---- four legs, each with a knee, and a foot that is bolted down
    for q in LR {
        for z in LR {
            let (foot, knee, hip) = ([q * 61.0, 2.0, z * 53.0], [q * 65.0, 72.0, z * 51.0], [q * 57.0, 150.0, z * 50.0]);
            m.taper([q * 61.0, 0.0, z * 53.0], [q * 61.0, 5.0, z * 53.0], [16.0, 15.0], [10.0, 10.0], 0.0, k.plate, k.coat);
            m.bolts([q * 55.0, 1.8, z * 53.0 - 5.6], [q * 67.0, 1.8, z * 53.0 - 5.6], 2, 2.2, [0.0, 1.0, 0.0]);
            m.bone(foot, knee, 5.2, k.bone, k.tint);
            m.bone(knee, hip, 6.4, k.bone, k.tint);
            m.horn(&[[knee[0], knee[1], knee[2] - 6.6], [knee[0], knee[1], knee[2] + 6.6]], &[6.4], 9, k.joint, W);
            m.horn(&[[knee[0], knee[1], knee[2] - 7.6], [knee[0], knee[1], knee[2] + 7.6]], &[2.8], 6, "brass", OILED);
            m.taper([q * 66.4, 12.0, z * 53.0], [q * 69.4, 62.0, z * 51.2], [2.4, 9.0], [2.0, 6.0], 0.0, k.plate, k.coat);
            m.taper([q * 69.0, 84.0, z * 51.0], [q * 62.6, 138.0, z * 50.0], [2.4, 11.0], [2.0, 7.0], 0.0, k.plate, k.coat);
            m.gut(&[[q * 57.0, 3.0, z * 47.0], [q * 58.0, 40.0, z * 45.0], [q * 58.0, 76.0, z * 43.6], [q * 53.0, 112.0, z * 45.0], [q * 53.0, 148.0, z * 47.0]], 1.5, k.hose, RUB);
        }
        // ---- a back along each side, and on the inside of that a rail
        m.spine([q * 57.0, 153.0, -57.0], [q * 57.0, 153.0, 62.0], 9, 7.4, [0.0, 1.0, 0.0], 5.0, k.bone, k.tint);
        m.t(q * 50.4, 145.6, 2.0, 3.4, 3.4, 116.0, "brushed", hx(0xA8A6A8));
        for z in [-54.0f32, -18.0, 18.0, 56.0] {
            m.taper([q * 49.6, 145.0, z], [q * 57.0, 149.6, z], [5.0, 6.0], [7.0, 8.0], 0.0, k.joint, W);
        }
        // and two sacks, for the air in its hands
        m.b(q * 58.4, 149.0, 0.0, 4.4, 8.0, 5.4, k.joint);
        m.joint(LUNG[(q > 0.0) as usize], [q * 60.0, 132.0, 0.0], |m| {
            m.horn(&[[q * 58.4, 152.0, 0.0], [q * 59.0, 146.6, 0.0], [q * 60.4, 140.0, 0.0], [q * 61.0, 131.0, 0.0], [q * 60.4, 122.0, 0.0], [q * 59.4, 117.0, 0.0]], &[1.6, 1.8, 4.6, 5.8, 4.4, 1.6], 7, "ribbed", hx(0xA89890));
        });
        m.gut(&[[q * 59.4, 118.0, 0.0], [q * 58.0, 106.0, 4.0], [q * 57.0, 112.0, 20.0], [q * 55.0, 140.0, 30.0], [q * 55.0, 149.0, 34.0]], 1.3, k.hose, RUB);
    }
    for (z, y) in [(62.5f32, 156.0f32), (-61.6, 158.0)] {
        for q in LR {
            m.horn(&[[q * 60.0, y, z], [q * 49.0, y + 5.0, z], [q * 34.0, y + 9.0, z], [q * 17.0, y + 11.0, z], [0.0, y + 11.6, z]], &[4.8, 4.4, 4.0, 3.7, 3.6], 8, k.bone, k.tint);
        }
        for (x, u) in [(-49.0f32, 5.0f32), (-34.0, 9.0), (-17.0, 11.0), (0.0, 11.6), (17.0, 11.0), (34.0, 9.0), (49.0, 5.0)] {
            m.horn(&[[x - 1.6, y + u, z], [x + 1.6, y + u, z]], &[5.2], 8, k.joint, W);
        }
    }
    // ---- the blind, rolled up, and its cord
    m.horn(&[[-47.0, 156.0, -61.6], [-16.0, 155.4, -61.6], [16.0, 155.4, -61.6], [47.0, 156.0, -61.6]], &[3.9, 4.3, 4.3, 3.9], 9, "sailcloth", hx(0xB8AC98));
    m.horn(&[[-51.0, 156.0, -61.6], [51.0, 156.0, -61.6]], &[1.2], 6, "steel", W);
    m.b(0.0, 147.4, -62.4, 92.0, 5.0, 0.6, "sailcloth");
    m.b(0.0, 146.4, -62.4, 93.0, 1.4, 1.4, "grey_planks");
    for q in LR {
        m.taper([q * 50.0, 153.0, -61.6], [q * 50.0, 166.0, -61.6], [2.0, 5.0], [2.0, 3.0], 0.0, k.joint, W);
    }
    m.joint(CORD, [30.0, 147.0, -62.4], |m| {
        m.horn(&[[30.0, 147.0, -62.4], [30.0, 140.0, -62.4], [30.0, 133.0, -62.4], [30.0, 126.0, -62.4]], &[0.36], 4, "asphalt", W);
        m.horn(&[[30.0, 126.4, -62.4], [30.0, 124.4, -62.4], [30.0, 122.6, -62.4]], &[0.6, 1.4, 0.8], 7, "asphalt", hx(0xC0A888));
    });

    // ---- what they stand on: a pallet, and over that thin posts, with nothing between them but teeth
    for z in [-33.0f32, 0.0, 33.0] {
        m.b(0.0, 0.0, z, 92.0, 2.6, 7.0, "grey_planks");
    }
    for i in 0..9 {
        m.b((i as f32 - 4.0) * 10.6, 2.6, 0.0, 8.6, 1.4, 93.0, "grey_planks");
    }
    let post = |i: usize| [-45.8f32, -15.0, 15.0, 45.8][i];
    // (as high as a floor is, from `y`)
    let posts = |m: &mut M, y: f32, h: f32| for a in 0..4 {
        for b in 0..4 {
            m.b(post(a), y, post(b), 1.7, h, 1.7, k.joint);
        }
    };
    posts(m, 3.8, 28.4);
    gums(m, &k, FLOOR);
    for (up, rows) in COMB.iter().enumerate() {
        let y = FLOOR + (up + 1) as f32 * STEP;
        m.joint(TIER[up], [0.0, y, 0.0], |m| {
            posts(m, y - 1.8, 30.0);
            m.b(0.0, y - 1.5, -45.8, 92.8, 1.7, 1.5, k.joint);
            gums(m, &k, y);
            m.joint(FANG[up], [0.0, y - 3.2, -45.5], |m| fangs(m, &k, y - 3.2, 4 - up));
            for a in 0..4 {
                m.b(post(a), y - 2.6, 0.0, 2.0, 1.3, 93.0, k.joint);
            }
            if up == 1 {
                for a in 0..4 {
                    m.b(post(a), y + 27.6, 0.0, 2.2, 1.6, 93.6, k.joint);
                    m.b(0.0, y + 27.6, post(a), 93.6, 1.5, 2.2, k.joint);
                    m.horn(&[[post(a), y + 28.6, -45.8], [post(a), y + 31.6, -46.2], [post(a), y + 33.2, -47.4]], &[1.0, 0.8, 0.3], 5, k.bone, k.tint);
                }
                fangs(m, &k, y + 27.4, 9);
                for q in LR {
                    for z in LR {
                        m.horn(&[[q * 45.8, y + 28.0, z * 45.8], [q * 47.4, y + 30.0, z * 46.4], [q * 47.4, y + 33.0, z * 46.4]], &[1.6, 1.5, 1.0], 6, "brushed", OILED);
                    }
                }
            }
            for (b, pair) in rows.iter().enumerate() {
                let z = (b as f32 - 1.0) * STEP;
                for (i, q) in LR.into_iter().enumerate() {
                    let o = z + q * 14.2;
                    m.joint(pair[i], [0.0, y - 1.3, o], |m| {
                        m.horn(&[[-46.6, y - 1.3, o], [46.6, y - 1.3, o]], &[0.9], 5, "brushed", hx(0xA8A6A8));
                        for a in 0..3 {
                            for x in [-7.4f32, 0.0, 7.4] {
                                let x = (a as f32 - 1.0) * STEP + x;
                                m.taper([x, y - 1.2, o + q * 0.8], [x, y - 0.6, z + q * 1.2], [1.9, 2.2], [0.8, 0.9], 0.0, k.bone, k.tint);
                            }
                        }
                    });
                }
            }
        });
    }
    // ---- what those are hauled up by: a rope at every corner, and a drum for it on a hook out of the leg
    for i in 0..4 {
        let (q, z) = ([-1.0f32, 1.0, -1.0, 1.0][i], [-1.0f32, -1.0, 1.0, 1.0][i]);
        let o = [q * 47.4, 138.4, z * 46.4];
        m.horn(&[[q * 57.4, 144.0, z * 50.0], [q * 53.0, 142.6, z * 49.4], [q * 50.4, 138.4, z * 48.0]], &[2.8, 2.2, 1.7], 6, k.bone, k.tint);
        m.joint(JACK[i], [q * 50.4, 138.4, z * 46.4], |m| {
            m.horn(&[[q * 50.4, 138.4, z * 44.4], [q * 50.4, 138.4, z * 48.4]], &[3.0], 9, "cable_black", W);
            m.horn(&[[q * 50.4, 138.4, z * 43.6], [q * 50.4, 138.4, z * 49.2]], &[1.1], 6, "brass", OILED);
            m.b(q * 50.4, 140.6, z * 43.8, 1.0, 3.4, 0.7, "brushed");
        });
        m.joint(ROPE[i], o, |m| m.horn(&[o, [o[0], 113.0, o[2]], [o[0], FLOOR + 3.0 * STEP + 2.6, o[2]]], &[0.55], 5, "cable_black", W));
    }
    // on the leg in front: who is where. Somebody keeps that up to date
    m.b(61.0, 86.0, -59.4, 15.0, 19.0, 1.4, "grey_planks");
    for i in 0..9 {
        let (x, y) = (65.6 - (i % 3) as f32 * 4.6, 101.6 - (i / 3) as f32 * 6.0);
        m.b(x, y - 4.8, -60.4, 3.8, 4.6, 0.5, if i == 4 || i == 6 { "steel_dark" } else { "paper" });
    }

    // ---- the mirror, on its hook
    m.horn(&[[-60.0, 108.0, -52.0], [-53.0, 109.4, -54.0], [-47.0, 108.6, -54.2], [-46.4, 105.8, -54.2]], &[1.6, 1.2, 0.9, 0.5], 6, k.joint, W);
    m.joint(GLASS, HOOK.into(), |m| {
        let [x, y, z] = HOOK.to_array();
        m.horn(&[[x - 1.6, y + 5.0, z], [x, y + 7.0, z], [x + 1.6, y + 5.0, z]], &[0.5], 5, "brass", OILED);
        m.horn(&[[x, y + 5.4, z], [x, y + 2.0, z], [x, y - 4.0, z], [x, y - 7.0, z]], &[0.9, 1.5, 1.3, 0.8], 7, "ceramic", hx(0xD8CCB0));
        let y = y - LOOKS;
        for (n, (w, h)) in [(13.0f32, 9.0f32), (9.0, 13.6), (11.4, 11.6)].into_iter().enumerate() {
            m.t(x, y - h * 0.5, z - 0.2, w, h, 1.3 - 0.04 * n as f32, "brass", hx(0xB8A890));
            m.b(x, y - h * 0.5 + 0.7, z - 0.8, w - 1.4, h - 1.4, 0.5 - 0.02 * n as f32, "dark_planks");
            m.t(x, y - h * 0.5 + 0.8, z + 0.5, w - 1.6, h - 1.6, 0.5 - 0.02 * n as f32, "packed_ice", hx(0xE4F0F6));
        }
        // (it has a crack in it, that nobody will own to)
        m.r(x + 1.6, y + 2.2, z + 0.76, 0.3, 7.6, 0.1, [0.0, 0.0, 34.0], "steel_dark", W);
        m.r(x - 0.2, y + 1.6, z + 0.76, 0.24, 3.6, 0.1, [0.0, 0.0, -26.0], "steel_dark", W);
    });

    // ---- the crane: a bridge that goes to and fro on the rails
    m.joint(BRIDGE, [0.0, 150.0, 0.0], |m| {
        for z in LR {
            m.b(0.0, 143.4, z * 8.6, 93.0, 7.0, 2.6, k.joint);
            m.t(0.0, 150.2, z * 8.6, 95.0, 1.2, 5.0, "brushed", hx(0xA8A6A8));
            m.bolts([-42.0, 146.8, z * 10.0], [42.0, 146.8, z * 10.0], 7, 1.8, [0.0, 0.0, z]);
            for x in LR {
                let o = [x * 50.4, 152.2, z * 8.6];
                m.joint(WHEEL[(x > 0.0) as usize * 2 + (z > 0.0) as usize], o, |m| {
                    m.horn(&[[o[0] - 1.8, o[1], o[2]], [o[0] + 1.8, o[1], o[2]]], &[3.4], 9, "steel", W);
                    m.b(o[0] - x * 1.9, o[1] - 2.6, o[2], 0.6, 5.2, 1.0, "brass");
                });
                m.taper([x * 46.4, 149.0, z * 8.6], [x * 48.6, 154.0, z * 8.6], [5.0, 4.4], [1.8, 4.0], 0.0, k.plate, k.coat);
            }
        }
        for x in [-45.0f32, 45.0] {
            m.b(x, 144.0, 0.0, 3.0, 6.0, 15.0, k.plate);
        }
        // ---- a carriage on that: low, and humped, with a drum in it
        m.joint(CAR, [0.0, 152.0, 0.0], |m| {
            m.b(0.0, 151.4, 0.0, 26.0, 3.0, 25.0, k.joint);
            for q in LR {
                m.horn(&[[q * 9.0, 153.6, -11.0], [q * 12.0, 158.6, -8.0], [q * 12.6, 161.4, 0.0], [q * 12.0, 158.6, 8.0], [q * 9.0, 153.6, 11.0]], &[3.0, 4.0, 4.6, 4.0, 3.0], 7, k.plate, k.coat);
                m.rib([q * 12.4, 160.0, 8.6], 5.4, 17.0, 2.0, 1.2, 70.0, k.bone, k.tint);
                // lamps, that look down
                m.horn(&[[q * 12.0, 152.6, -9.0], [q * 14.0, 148.6, -9.6]], &[1.0], 5, k.joint, W);
                m.lathe([q * 14.0, 149.4, -9.6], [0.0, -1.0, 0.0], &[[1.2, -1.6], [2.0, 0.0], [4.4, 3.4], [4.0, 3.4], [1.6, 0.4], [0.0, 0.4]], 8, k.plate, k.coat);
                if on { m.glow(q * 14.0, 145.6, -9.6, 2.6, 2.0, 2.6, "lamp_white", hx(0xFFF0D8)) } else { m.b(q * 14.0, 145.6, -9.6, 2.6, 2.0, 2.6, "glass_dark") }
            }
            m.joint(WINCH, [0.0, 158.6, 9.0], |m| {
                m.horn(&[[-7.0, 158.6, 9.0], [7.0, 158.6, 9.0]], &[4.0], 8, "steel", W);
                m.cog([8.4, 158.6, 9.0], [1.0, 0.0, 0.0], 4.6, 1.6, 9, "brass", OILED);
            });
            // ---- and what comes down out of it, in three lengths, the last of them a neck
            let y = HIGH + ABOVE;
            m.joint(MAST[0], [0.0, y, 0.0], |m| {
                m.truss([0.0, y, 0.0], [0.0, y + 44.0, 0.0], 8.6, 1.3, k.joint, W);
                m.b(0.0, y + 0.4, 0.0, 10.6, 2.2, 10.6, k.plate);
                m.b(0.0, y + 41.6, 0.0, 10.4, 2.0, 10.4, k.plate);
                m.joint(MAST[1], [0.0, y, 0.0], |m| {
                    m.b(0.0, y + 0.8, 0.0, 5.8, 42.6, 5.8, "ribbed");
                    m.b(0.0, y - 0.8, 0.0, 7.4, 2.2, 7.4, k.joint);
                    m.joint(MAST[2], [0.0, y, 0.0], |m| {
                        m.spine([0.0, y - 1.0, 0.0], [0.0, y + 42.0, 0.0], 5, 3.4, [0.0, 0.0, 1.0], 0.0, k.bone, k.tint);
                        m.b(0.0, y - 2.6, 0.0, 6.0, 3.6, 8.0, k.joint);
                        // an arm across the end of it, in five lengths, that is drawn out to the belt, or in among them
                        arm(m, &k, y - 1.0, 0);
                    });
                });
            });
        });
    });
    // ---- two lamps on the legs in front, on the faces
    for q in LR {
        m.horn(&[[q * 61.0, 124.0, -50.0], [q * 57.0, 128.0, -57.0], [q * 52.0, 124.0, -60.0]], &[1.4, 1.1, 0.9], 6, k.joint, W);
        m.lathe([q * 51.0, 123.0, -60.0], [-q * 0.5, -0.7, 0.5], &[[1.4, -2.0], [2.4, 0.0], [5.0, 4.6], [4.6, 4.6], [2.0, 0.6], [0.0, 0.6]], 8, k.plate, k.coat);
        if on { m.glow(q * 49.6, 119.6, -58.6, 3.0, 2.4, 3.0, "lamp_white", if k.kuro { hx(0xC8F4FF) } else { hx(0xFFF4E0) }) } else { m.b(q * 49.6, 119.6, -58.6, 3.0, 2.4, 3.0, "glass_dark") }
    }
}

/// The teeth that hang down before the faces of whoever stands under that; the `mended`th of them somebody has put a new one in for.
fn fangs(m: &mut M, k: &Skin, y: f32, mended: usize) {
    m.horn(&[[-46.4, y, -45.5], [46.4, y, -45.5]], &[0.8], 5, k.joint, W);
    for i in 0..6 {
        let x = (i / 2) as f32 * STEP - STEP + LR[i % 2] * 9.0;
        let long = [12.4f32, 9.8, 13.6, 8.2, 11.6, 10.6][(i + mended) % 6];
        let (t, c) = if i == mended { ("brass", OILED) } else { (k.bone, k.tint) };
        m.b(x, y - 1.7, -45.6, 4.0, 2.7, 2.3, k.joint);
        m.horn(&[[x, y - 0.6, -45.6], [x + LR[i % 2] * 0.3, y - long * 0.55, -46.0], [x, y - long, -44.4]], &[1.8, 1.4, 0.3], 6, t, c);
    }
}
/// And those that stand up at the front of a floor. They have not all come in straight.
fn gums(m: &mut M, k: &Skin, y: f32) {
    for i in 0..12 {
        let x = (i / 4) as f32 * STEP - STEP + (i % 4) as f32 * 6.6 - 9.9;
        let (high, off) = ([3.2f32, 4.4, 2.6, 3.8, 4.8][i * 7 % 5], [0.4f32, -0.5, 0.0, 0.6, -0.3, -0.6, 0.2][i * 5 % 7]);
        m.taper([x, y - 0.3, -45.5], [x + off, y + high, -45.8 - off * 0.4], [2.7, 1.7], [0.9, 0.6], off * 9.0, k.bone, k.tint);
    }
}
/// One length of the arm, and in it the next; and on the last of them the wrist.
fn arm(m: &mut M, k: &Skin, y: f32, i: usize) {
    m.joint(REACH[i], [0.0, y, 0.0], |m| {
        if i == 4 {
            m.b(0.0, y - 1.6, 0.0, 3.4, 2.4, 7.0, k.joint);
            return m.joint(WRIST, [0.0, y - 1.0, 0.0], |m| wrist(m, k, y - 1.0));
        }
        let x = 4.4 - 0.8 * i as f32;
        for q in LR {
            m.t(q * x, y - 1.2, 0.0, 0.7, 2.2, 21.0, "brushed", hx(0xB0AEB0));
            m.b(0.0, y - 1.0, q * 9.8, x * 2.0 + 0.7, 1.7, 1.0, k.joint);
        }
        arm(m, k, y, i + 1);
    });
}
/// The wrist, a bar across it, and two broad hands that go in and out along that. They are drawn so far apart that a cube of the largest sort is between them.
fn wrist(m: &mut M, k: &Skin, y: f32) {
    m.round([0.0, y + 0.6, 0.0], [0.0, y - 3.4, 0.0], 3.6, 5.0, 9, k.plate, k.coat);
    m.t(0.0, y - 4.6, 0.0, 41.0, 2.6, 3.4, "brushed", hx(0x9C9A9E));
    let c = y + 2.0 - ABOVE;
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(HAND[i], [q * 13.4, c, 0.0], |m| {
            m.b(q * 15.0, y - 6.0, 0.0, 5.0, 5.4, 7.6, k.joint);
            m.horn(&[[q * 15.0, y - 5.0, -2.6], [q * 16.2, y - 8.0, -4.4], [q * 15.2, c + 6.0, -5.6]], &[1.5, 1.4, 1.2], 6, k.bone, k.tint);
            m.horn(&[[q * 15.0, y - 5.0, 2.6], [q * 16.2, y - 8.0, 4.4], [q * 15.2, c + 6.0, 5.6]], &[1.5, 1.4, 1.2], 6, k.bone, k.tint);
            // the back of it, and the pad
            m.taper([q * 15.0, c + 9.6, 0.0], [q * 14.7, c - 3.6, 0.0], [1.5, 14.0], [1.3, 18.4], 0.0, k.plate, k.coat);
            m.taper([q * 13.7, c + 8.8, 0.0], [q * 13.5, c - 3.2, 0.0], [1.5, 12.6], [1.3, 17.0], 0.0, "leather", hx(0x988678));
            m.joint(FINGERS[i], [q * 14.4, c - 3.4, 0.0], |m| {
                for n in 0..4 {
                    let z = (n as f32 - 1.5) * 4.6;
                    m.horn(&[[q * 14.5, c - 3.0, z], [q * 15.0, c - 6.6, z * 1.04], [q * 14.3, c - 9.6, z * 1.04], [q * 13.3, c - 11.4, z]], &[1.2, 1.1, 1.0, 0.5], 6, k.bone, k.tint);
                    m.taper([q * 13.8, c - 4.0, z], [q * 13.2, c - 10.4, z * 1.02], [0.9, 2.6], [0.7, 2.0], 0.0, "leather", hx(0x887868));
                }
            });
        });
    }
}

// ---------------------------------------------------------------------------------------- what it does, and in what order

/// Whatever it can take between its hands: a cube, or a head.
fn fits(l: &Cargo) -> bool {
    matches!(l.sort, Sort::Cube | Sort::Head)
}
/// Is there a floor over the place it is for? Then that has to be hauled up first, and it goes in from in front; otherwise it is let down from above.
fn under(l: &Cargo) -> bool {
    l.to.min(26) < 18
}
/// Into its place, and let go of; patted straight, more often than not; and the hands go up again, and out.
fn put_down(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng) {
    let slow = if l.soul { 1.0 } else { 0.7 };
    v.push(Beat::of(DOWN, 1, r.range(2.0, 2.8) * slow));
    let pats = if r.chance(if l.soul { 0.85 } else { 0.35 }) { 1 + r.below(3) as u8 } else { 0 };
    v.push(Beat::of(SET, pats, r.range(1.2, 1.7)).does(Does::Own(1)).at(0.5));
    if pats > 0 {
        v.push(Beat::of(TAP, pats, 0.7 + 0.55 * pats as f32));
    }
    v.push(Beat::of(UP, 0, r.range(1.5, 2.0) * slow));
    if under(l) {
        v.push(Beat::of(LEAVE, 0, r.range(3.0, 3.8) * slow.max(0.85)));
    }
}
fn and_the_mirror(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng, often: f32) {
    let to = l.to.min(26);
    // (only whoever stands in front can be shown one)
    if l.awake && matches!(to / 3 % 3, 0) && r.chance(often) {
        v.push(Beat::new(FETCH, r.range(2.8, 3.4)));
        v.push(Beat::of(SHOW, to, r.range(3.4, 6.0)));
        if r.chance(0.5) {
            // and the one beside them
            let a = to % 3;
            v.push(Beat::of(SHOW, to - a + if a == 1 { 2 * r.below(2) as u8 } else { 1 }, r.range(2.4, 4.0)));
        }
        v.push(Beat::new(HANG, r.range(2.6, 3.2)));
        v.push(Beat::of(HOME, 2, r.range(1.6, 2.2)));
    } else {
        v.push(Beat::of(HOME, 0, r.range(1.8, 2.6)));
    }
}
fn stack(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let slow = if l.soul { 1.0 } else { 0.72 };
    let mut v = vec![Beat::new(COME, r.range(3.2, 4.0) * slow), Beat::of(GRIP, 0, r.range(0.9, 1.4))];
    v.push(Beat::new(LIFT, r.range(2.8, 3.6) * slow));
    // on the way it stops with them before the others, or over them, so that they have seen one another
    v.push(Beat::of(OVER, if l.awake { r.below(3) as u8 } else { 0 } | (under(l) as u8) << 2, if under(l) { r.range(4.6, 5.6) } else { r.range(2.8, 3.6) } * if l.awake { 1.1 } else { slow }));
    put_down(&mut v, l, r);
    and_the_mirror(&mut v, l, r, 0.6);
    v
}
/// To where it is, and the hands round it, and up with it.
fn taken_out(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let slow = if l.soul { 1.0 } else { 0.75 };
    let mut v = vec![Beat::of(GO, under(l) as u8, if under(l) { r.range(5.0, 6.0) } else { r.range(2.4, 3.2) } * slow), Beat::of(DOWN, 0, r.range(1.8, 2.4) * slow)];
    // (it hesitates over them, as one does over chocolates)
    if l.awake && r.chance(0.5) {
        v.push(Beat::of(TAP, 8 + r.below(2) as u8, r.range(1.4, 2.0)));
    }
    v.push(Beat::of(GRIP, 1, r.range(0.9, 1.4)));
    v.push(Beat::of(UP, 1, r.range(1.8, 2.4) * slow));
    v
}
fn fetch(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let slow: f32 = if l.soul { 1.0 } else { 0.75 };
    let mut v = taken_out(l, r);
    v.push(Beat::of(BACK, under(l) as u8, if under(l) { r.range(4.0, 5.0) } else { r.range(2.6, 3.4) } * slow));
    if l.awake && r.chance(0.5) {
        v.push(Beat::of(ROUND, 4 + r.below(3) as u8, r.range(4.0, 6.0)));
    }
    v.push(Beat::new(LAY, r.range(3.4, 4.2) * slow.max(0.85)).does(Does::Gives(0, 1)).at(0.80));
    v.push(Beat::of(HOME, 1, r.range(2.2, 2.8)));
    v
}
fn turn_round(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let slow = if l.soul { 1.0 } else { 0.75 };
    let mut v = taken_out(l, r);
    for _ in 0..if l.awake { 1 + r.below(2) } else { 1 } {
        v.push(Beat::of(ROUND, r.below(3) as u8, r.range(5.0, 8.0) * slow));
    }
    put_down(&mut v, l, r);
    and_the_mirror(&mut v, l, r, 0.4);
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        COME | GO => Touch::Waits,
        GRIP => Touch::Taken,
        LIFT | OVER | BACK | ROUND => Touch::Carried,
        DOWN | UP | LAY if b.arg == 1 || b.what == LAY => Touch::Carried,
        SET => Touch::LetGo,
        TAP => Touch::Held,
        SHOW => Touch::Looked,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- where its hands are

/// The middle between its hands, how far the wrist is turned, how far each of them is from the middle, and how far the fingers are bent in.
#[derive(Clone, Copy)]
struct Hands {
    at: Vec3,
    yaw: f32,
    gap: f32,
    bent: f32,
}
impl Hands {
    fn to(self, o: Hands, k: f32) -> Hands {
        Hands { at: self.at.lerp(o.at, k), yaw: self.yaw + (o.yaw - self.yaw) * k, gap: self.gap + (o.gap - self.gap) * k, bent: self.bent + (o.bent - self.bent) * k }
    }
}
/// How high the middle of a load is over what it stands on; and over that is the middle between the hands, for the fingers are not to be under it.
fn stands(l: &Cargo) -> f32 {
    if l.sort == Sort::Head { l.head[0] * 0.5 + 0.4 } else { l.half.y }
}
fn over(l: &Cargo) -> f32 {
    (11.8 - stands(l)).max(0.0)
}
fn wide(l: &Cargo) -> f32 {
    if l.sort == Sort::Head { l.head[1] * 0.5 + 0.3 } else { l.half.x }
}
/// The middle of whatever is on the belt.
fn belted(l: &Cargo) -> Vec3 {
    if l.sort == Sort::Head { PORT + Vec3::Y * stands(l) } else { Vec3::new(PORT.x, (26.0 + stands(l)).clamp(31.8, 36.2), PORT.z) }
}
/// From one place to the next, and gently at each.
fn by(u: f32, v: &[(f32, Hands)]) -> Hands {
    let mut at = v[0].1;
    for w in v.windows(2) {
        if u >= w[0].0 {
            at = w[0].1.to(w[1].1, ease(((u - w[0].0) / (w[1].0 - w[0].0).max(1e-3)).clamp(0.0, 1.0)));
        }
    }
    at
}
/// What it does when nobody wants anything of it. For a while it hangs over them and moves about; and then it goes and fetches the mirror.
struct Idle {
    hands: Hands,
    /// is the mirror in them; and how far that is turned round there, degrees
    has: bool,
    spin: f32,
}
fn idle(c: &Cue) -> Idle {
    let t = c.t / 31.0 + c.die(2);
    let (u, n) = (t.fract(), t.floor() as i64);
    let roam = Hands { at: Vec3::new(24.0 * c.sway(0.031, 0.1), HIGH - 1.0 + 1.6 * c.sway(0.11, 0.0), 2.0 + 22.0 * c.sway(0.023, 0.4)), yaw: 14.0 * c.sway(0.04, 0.0), gap: 10.0 + 2.0 * c.sway(0.09, 0.2), bent: 0.4 + 0.3 * c.sway(0.13, 0.5) };
    let hook = Hands { at: HOOK, yaw: 0.0, gap: 5.0, bent: 0.0 };
    let took = Hands { gap: 1.7, bent: 0.3, ..hook };
    // before one of the faces, and then before whoever is standing there; and if nobody is, before another
    let place = |k: i64| { let i = (c.die(20 + n * 2 + k) * 9.0) as usize % 9; Hands { at: Vec3::new(cell(i % 3).0.x, FLOOR + (i / 3) as f32 * STEP + 12.0 + LOOKS, HOOK.z), ..took } };
    let a = place(0);
    let b = match c.eye { Some(e) => Hands { at: Vec3::new((e.x * 0.4).clamp(-34.0, 34.0), (e.y + 6.0).clamp(40.0, 84.0) + LOOKS * 0.5, HOOK.z), ..took }, None => place(1) };
    let still = |h: Hands| Hands { at: h.at + Vec3::new(0.7 * c.sway(0.27, 0.0), 0.8 * c.sway(0.19, 0.3), 0.0), ..h };
    let high = |h: Hands| Hands { at: Vec3::new(h.at.x, HIGH, h.at.z), ..h };
    let hands = by(u, &[(0.0, roam), (0.30, roam), (0.37, high(hook)), (0.41, hook), (0.43, took), (0.52, still(a)), (0.64, still(a)), (0.72, still(b)), (0.86, still(b)), (0.93, took), (0.95, hook), (0.965, high(hook)), (1.0, roam)]);
    // (for whoever stands there it is turned round, by the handle, between the palms)
    let k = ease(((u - 0.65) / 0.07).clamp(0.0, 1.0)) * (1.0 - ease(((u - 0.86) / 0.06).clamp(0.0, 1.0)));
    let spin = c.eye.map_or(0.0, |e| (180.0 - (e.x * 0.3).clamp(-34.0, 34.0)) * k);
    Idle { hands, has: (0.43..0.93).contains(&u), spin }
}
fn hands(c: &Cue, l: &Cargo) -> Hands {
    let to = l.to.min(26) as usize;
    let (floor, _) = cell(to);
    let b = c.beat;
    let (open, shut) = (wide(l) + 4.6, wide(l) + 0.2);
    let home = Hands { at: Vec3::new(0.0, HIGH, 2.0), yaw: 0.0, gap: 10.0, bent: 0.4 };
    let had = |h: Hands| Hands { gap: shut, bent: 0.6, ..h };
    let belt = Hands { at: belted(l) + Vec3::Y * over(l), yaw: 0.0, gap: open, bent: 0.0 };
    let lane = |h: Hands| Hands { at: Vec3::new(h.at.x, h.at.y, LANE), ..h };
    let top = Hands { at: Vec3::new(0.0, HIGH, LANE), yaw: 0.0, gap: open, bent: 0.0 };
    let low = under(l);
    // over its place: high up, or in the mouth of it, just over the heads of the others. And in front of that, where it goes in
    let above = Hands { at: if low { floor + Vec3::Y * (28.0 + stands(l) + over(l)) } else { Vec3::new(floor.x, HIGH, floor.z) }, yaw: yaw(to), gap: open, bent: 0.0 };
    let before = if low { Hands { at: Vec3::new(floor.x, above.at.y, -73.0), yaw: 0.0, ..above } } else { top };
    let there = Hands { at: floor + Vec3::Y * (stands(l) + over(l)), ..above };
    let hook = Hands { at: HOOK, yaw: 0.0, gap: 5.0, bent: 0.0 };
    let took = Hands { gap: 1.7, bent: 0.3, ..hook };
    let high = |h: Hands| Hands { at: Vec3::new(h.at.x, HIGH, h.at.z), ..h };
    let glass = |i: usize| { let f = cell(i).0; Hands { at: Vec3::new(f.x + 0.6 * c.sway(0.21, 0.0), f.y + 12.0 + LOOKS + 0.7 * c.sway(0.17, 0.2), HOOK.z), ..took } };
    // (from in front of the open floors one goes up before one goes anywhere else)
    let rises = |h: Hands| Hands { at: Vec3::new(h.at.x, HIGH, LANE), ..h };
    match b.what {
        IDLE => idle(c).hands,
        COME => by(c.k, &[(0.0, home), (0.34, top), (0.72, lane(belt)), (1.0, belt)]),
        GRIP => { let h = if b.arg == 0 { belt } else { there }; h.to(had(h), c.from(0.12, 0.72)) }
        LIFT if low => by(c.k, &[(0.0, had(belt)), (0.40, had(Hands { at: belt.at + Vec3::Y * 9.0, ..belt })), (0.94, had(Hands { at: Vec3::new(before.at.x, before.at.y.max(belt.at.y + 9.0), before.at.z), ..before }))]),
        LIFT => by(c.k, &[(0.0, had(belt)), (0.26, had(lane(belt))), (0.92, had(top))]),
        OVER if low => {
            // it waits in front until that is open; and it turns them this way and that before those who are going up past them
            let from = had(Hands { at: Vec3::new(before.at.x, before.at.y.max(belt.at.y + 9.0), before.at.z), ..before });
            let look = Hands { yaw: match b.arg & 3 { 0 => 0.0, 1 => 26.0, _ => -26.0 }, ..from };
            by(c.k, &[(0.0, from), (0.20, look), (0.40, from), (0.94, had(above))])
        }
        OVER => {
            // (over the front row it stops, and lets them hang there)
            let half = Hands { at: Vec3::new(floor.x * 0.6, HIGH, -34.0), ..had(top) };
            let look = Hands { at: half.at - Vec3::Y * 1.6, yaw: 16.0 * if b.arg == 1 { 1.0 } else { -1.0 }, ..half };
            if b.arg == 0 { had(top).to(had(above), c.from(0.04, 0.92)) } else { by(c.k, &[(0.0, had(top)), (0.28, half), (0.42, look), (0.56, half), (0.94, had(above))]) }
        }
        DOWN => { let (a, z) = if b.arg == 1 { (had(above), had(there)) } else { (above, there) }; a.to(z, c.from(0.06, 0.94)) }
        SET => had(there).to(there, c.from(0.36, 0.66)),
        TAP if b.arg >= 8 => {
            // up a little, and down again: shall it, or shall it not
            Hands { at: there.at + Vec3::Y * 7.0 * hump(c.k), yaw: there.yaw + 7.0 * (c.k * TAU).sin(), ..there }
        }
        TAP => there,
        UP => { let (a, z) = if b.arg == 1 { (had(there), had(above)) } else { (there, above) }; a.to(z, c.from(0.04, 0.88)) }
        LEAVE => by(c.k, &[(0.0, above), (0.50, before), (1.0, rises(before))]),
        FETCH => by(c.k, &[(0.0, if low { rises(before) } else { above }), (0.44, high(hook)), (0.72, hook), (0.86, hook), (1.0, took)]),
        SHOW => { let from = if c.was.what == SHOW { glass(c.was.arg.min(26) as usize) } else { took }; from.to(glass(b.arg.min(26) as usize), c.from(0.02, if c.was.what == SHOW { 0.30 } else { 0.42 })) }
        HANG => by(c.k, &[(0.0, glass(if c.was.what == SHOW { c.was.arg.min(26) as usize } else { to })), (0.56, took), (0.72, took), (0.84, hook), (1.0, Hands { at: hook.at + Vec3::Y * 5.0, ..hook })]),
        HOME => match b.arg { 0 => if low { rises(before) } else { above }.to(home, c.from(0.04, 0.94)), 1 => by(c.k, &[(0.0, belt), (0.24, lane(belt)), (0.66, top), (1.0, home)]), _ => by(c.k, &[(0.0, Hands { at: hook.at + Vec3::Y * 5.0, ..hook }), (0.24, high(hook)), (1.0, home)]) },
        GO if low => by(c.k, &[(0.0, home), (0.24, rises(before)), (0.58, before), (0.94, above)]),
        GO => home.to(above, c.from(0.04, 0.92)),
        BACK => if low { had(above).to(had(before), c.from(0.04, 0.56)) } else { had(above).to(had(top), c.from(0.04, 0.94)) },
        LAY => {
            let from = had(before);
            let over = if low { Hands { at: belt.at + Vec3::Y * 9.0, ..belt } } else { lane(belt) };
            let drop = by(c.k, &[(0.0, from), (0.44, had(over)), (0.74, had(belt))]);
            drop.to(belt, c.from(0.80, 0.92))
        }
        ROUND => {
            // (over its place, or in front of all of them, if it is on its way out)
            let on = had(if b.arg >= 4 { before } else { above });
            let turn = match b.arg & 3 {
                // a quarter at a time, with a pause at every one
                0 | 1 => { let x = c.k * 4.0; (x.floor() + ease((x.fract() / 0.62).min(1.0))) * 90.0 * if b.arg & 3 == 0 { 1.0 } else { -1.0 } }
                _ => 180.0 * c.over(0.06, 0.38, 0.62, 0.94),
            };
            // (when it has gone all the way round it is where it was)
            Hands { at: on.at + Vec3::Y * 1.4 * c.sway(0.2, 0.0) * hump(c.k), yaw: on.yaw + if c.k >= 1.0 { 0.0 } else { turn }, ..on }
        }
        _ => home,
    }
}

/// Where the load is, and which way round: the middle of it.
fn whom(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let b = c.beat;
    let to = l.to.min(26) as usize;
    let (floor, turn) = cell(to);
    let there = floor + Vec3::Y * stands(l);
    let h = hands(c, l);
    let had = |up: f32| {
        // (whoever is to look up is turned over between the hands)
        (h.at - Vec3::Y * over(l), Quat::from_rotation_y(h.yaw.to_radians()) * Quat::from_rotation_x(up * if yaw(to) == 0.0 && turn != Quat::IDENTITY { FRAC_PI_2 } else { 0.0 }))
    };
    // it has not been put down quite straight, if it is going to be patted
    let askew = |k: f32| (there + Vec3::new(1.1, 0.0, -0.5) * k, Quat::from_rotation_y(0.12 * k) * turn);
    match b.what {
        COME => (belted(l), Quat::IDENTITY),
        // (it has been given away)
        HOME if b.arg == 1 => (belted(l), Quat::IDENTITY),
        LAY if c.k > 0.80 => (belted(l), Quat::IDENTITY),
        GRIP => if b.arg == 0 { (belted(l), Quat::IDENTITY) } else { (there, turn) },
        LIFT | LAY => had(0.0),
        OVER => had(c.from(0.60, 0.94)),
        BACK => had(1.0 - c.from(0.04, 0.4)),
        ROUND => had(if b.arg >= 4 { 0.0 } else { 1.0 }),
        DOWN | UP if b.arg == 1 => had(1.0),
        SET => { let k = if b.arg > 0 { c.from(0.50, 0.62) } else { 0.0 }; askew(k) }
        TAP if b.arg < 8 => askew(1.0 - (0..b.arg).map(|n| pat(c, b.arg, n).1).sum::<f32>() / b.arg.max(1) as f32),
        _ => (there, turn),
    }
}
/// One pat of so many: how far the hand is out for it, and how much of it has had its effect.
fn pat(c: &Cue, of: u8, n: u8) -> (f32, f32) {
    let x = c.k * of as f32 - n as f32;
    (1.0 - ease(((x - 0.10) / 0.24).clamp(0.0, 1.0)) * (1.0 - ease(((x - 0.52) / 0.3).clamp(0.0, 1.0))), ease(((x - 0.28) / 0.12).clamp(0.0, 1.0)))
}

/// How far the floors above that place are hauled up.
fn open(c: &Cue, l: &Cargo) -> f32 {
    if !under(l) || !fits(l) {
        return 0.0;
    }
    match c.beat.what {
        OVER => c.from(0.02, 0.38),
        GO => c.from(0.26, 0.58),
        DOWN | SET | TAP | UP => 1.0,
        GRIP if c.beat.arg == 1 => 1.0,
        ROUND if c.beat.arg < 4 => 1.0,
        // (they come down as they fell, and once more a little)
        LEAVE | BACK => { let k = c.from(0.52, 0.92); 1.0 - k + 0.03 * hump((c.k - 0.92) / 0.08) }
        _ => 0.0,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo::only_head());
    let b = c.beat;
    let h = hands(c, &l);
    // ---- the crane. It does not go out over the belt: from its last place it reaches
    // (and in between the floors it goes the same way from there: nothing comes in from above)
    let inside = under(&l) && matches!(b.what, OVER | DOWN | SET | TAP | UP | LEAVE | GO | BACK | ROUND | GRIP);
    let z = if inside { EDGE + (h.at.z.max(EDGE) - EDGE) * if b.what == GO { 1.0 - c.from(0.0, 0.24) } else { 0.0 } } else { h.at.z.max(EDGE) };
    let reach = z - h.at.z;
    j.slide(BRIDGE, Vec3::Z * z).slide(CAR, Vec3::X * h.at.x);
    for id in WHEEL {
        j.turn(id, Vec3::X, (z / 3.4).to_degrees());
    }
    let down = HIGH - h.at.y;
    for id in MAST {
        j.slide(id, Vec3::NEG_Y * down / 3.0);
    }
    j.turn(WINCH, Vec3::X, (down / 4.0).to_degrees());
    for id in REACH {
        j.slide(id, Vec3::NEG_Z * reach / REACH.len() as f32);
    }
    j.turn(WRIST, Vec3::Y, h.yaw);
    for (i, q) in LR.into_iter().enumerate() {
        // (a pat is given with one of them, and with the flat of it)
        let gap = if b.what == TAP && b.arg < 8 && i == 0 { let out = (0..b.arg).map(|n| pat(c, b.arg, n).0).product::<f32>(); wide(&l) + 0.2 + 4.4 * out } else { h.gap };
        j.slide(HAND[i], Vec3::X * q * (gap - 12.9));
        // (when whoever is between them speaks, the fingers ease a little, so that it can be heard)
        j.turn(FINGERS[i], Vec3::Z, -q * (16.0 * h.bent - 9.0 - 6.0 * ease((c.voice * 2.0).min(1.0))) + 1.6 * c.sway(0.33, i as f32 * 0.4));
        let pant = 0.5 + 0.5 * c.sway(if matches!(b.what, GRIP | SET | LAY) { 1.4 } else { 0.17 }, i as f32 * 0.5);
        j.size(LUNG[i], Vec3::new(0.90 + 0.16 * pant, 1.0, 0.90 + 0.16 * pant));
    }
    // ---- the floors: whatever is over the place it is at goes up, with everybody on it
    let gape = open(c, &l);
    let to = l.to.min(26) as usize;
    let lift = [if to < 9 { gape } else { 0.0 }, gape].map(|k| GAPE * k + 0.10 * c.sway(3.7, 0.0) * hump(k));
    // (somebody who comes near enough makes it show its teeth)
    let near = c.eye.map_or(0.0, |e| ease(((112.0 - (e - Vec3::new(0.0, 50.0, -46.0)).length()) / 60.0).clamp(0.0, 1.0)));
    for (up, (id, by)) in TIER.into_iter().zip(lift).enumerate() {
        j.slide(id, Vec3::Y * by);
        // the lowest of what goes up swings its fangs out of the way; and before they have come down again they hang as they did
        let wide = if (up == 0) == (to < 9) { ease(((gape - 0.16) / 0.5).clamp(0.0, 1.0)) } else { 0.0 };
        j.turn(FANG[up], Vec3::X, 80.0 * wide + (1.0 - wide) * (12.0 * near + 1.2 * c.sway(0.10, up as f32 * 0.3)));
    }
    for (rope, jack) in ROPE.into_iter().zip(JACK) {
        j.size(rope, Vec3::new(1.0, (41.8 - lift[1]) / 41.8, 1.0));
        j.turn(jack, Vec3::Z, (lift[1] / 3.0).to_degrees());
    }
    // the teeth are never quite still: it breathes; and whoever has something to say, the teeth over them come down a little way to listen
    for (up, rows) in COMB.iter().enumerate() {
        for (row, pair) in rows.iter().enumerate() {
            let talk = if up == 0 { (0..3).filter_map(|a| c.seats.get(row * 3 + a)).fold(0.0f32, |v, s| v.max(s.voice)).min(1.0) } else { 0.0 };
            for (i, q) in LR.into_iter().enumerate() {
                j.turn(pair[i], Vec3::X, -q * (0.8 + 0.8 * c.sway(0.10, up as f32 * 0.21 + row as f32 * 0.13) + 9.0 * talk + 2.0 * hump(gape)));
            }
        }
    }
    // ---- the mirror: on its hook, or between its hands
    let has = match b.what { IDLE => idle(c).has, FETCH => c.k > 0.98, SHOW => true, HANG => c.k < 0.72, _ => false };
    if has {
        j.slide(GLASS, h.at - HOOK).turn(GLASS, Vec3::Y, if b.what == IDLE { idle(c).spin } else { 0.0 });
        // tilted a little, this way and that, as one does for somebody at a barber's
        j.turn(GLASS, Vec3::X, 7.0 * c.sway(0.12, 0.0) * if b.what == HANG { 1.0 - c.from(0.3, 0.6) } else { 1.0 });
    } else {
        j.turn(GLASS, Vec3::Z, 1.4 * c.sway(0.31, 0.0));
    }
    j.turn(CORD, Vec3::new(1.0, 0.0, 0.3), 2.4 * c.sway(0.24, 0.0));
}

/// Whoever is on a floor goes up with it.
fn raised(j: &Joints, i: usize, at: Vec3) -> Vec3 {
    if i < 9 { at } else { j.at(TIER[i / 9 - 1]).transform_point3(at) }
}
fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    if let Some(l) = c.load.filter(|l| hand == 0 && fits(l)) {
        let (mid, turn) = whom(c, &l);
        let mid = if c.is(IDLE) { raised(j, l.to.min(26) as usize, mid) } else { mid };
        // (a head is held by the end of its neck, as far as anybody asks)
        let at = if l.sort == Sort::Head { mid - turn * (Vec3::Y * stands(&l)) } else { mid };
        return Some(Grip::new(place(at, turn)));
    }
    // the middle of one of the largest sort; and whoever is in the first place while it has something in its hands can be asked for as the twenty-eighth
    let i = if hand == 27 { 0 } else { hand as usize };
    (i < 27).then(|| { let (floor, turn) = cell(i); Grip::new(place(raised(j, i, floor + Vec3::Y * 12.0), turn)) })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // light on the faces, and light from above, that goes about with the crane
    for q in LR {
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(q * 40.0, 92.0, -66.0), way: Vec3::X * 116.0, much: 0.85, hue: 0xFFF0DC });
    }
    out.push(Fx { what: Stuff::Glow, at: j.pivot(CAR) - Vec3::Y * 24.0, way: Vec3::X * 90.0, much: 0.45, hue: 0xFFECD0 });
    let Some(l) = c.load else { return };
    let w = j.pivot(WRIST);
    match c.beat.what {
        GRIP | SET => for q in LR {
            let k = if c.is(GRIP) { c.over(0.6, 0.7, 0.8, 1.0) } else { c.over(0.36, 0.44, 0.5, 0.8) };
            out.push(Fx { what: Stuff::Steam, at: w + Vec3::new(q * 14.0, -4.0, 0.0), way: Vec3::new(q * 16.0, 6.0, -8.0), much: 0.7 * k, hue: 0xE0E0E0 });
        },
        DOWN if c.k > 0.9 && c.beat.arg == 1 => out.push(Fx { what: Stuff::Dust, at: cell(l.to.min(26) as usize).0, way: Vec3::new(0.0, 4.0, -14.0), much: 0.5, hue: 0x9A9080 }),
        // (they come down on the posts under them, and what has settled there in the course of the years goes up)
        LEAVE | BACK if under(&l) && c.k > 0.90 => for x in [-30.0f32, 0.0, 30.0] {
            out.push(Fx { what: Stuff::Dust, at: Vec3::new(x, FLOOR + if l.to < 9 { STEP } else { 2.0 * STEP }, -46.0), way: Vec3::new(x * 0.2, -3.0, -12.0), much: 0.8 * (1.0 - c.from(0.94, 1.0)), hue: 0x9A9080 });
        },
        LIFT | OVER | ROUND => out.push(Fx { what: Stuff::Drip, at: whom(c, &l).0 - Vec3::Y * stands(&l), way: Vec3::NEG_Y * 60.0, much: 0.2, hue: 0x1A1210 }),
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME => &[Heard(0.03, "trolley", 0.5), Heard(0.36, "servo", 0.4), Heard(0.74, "servo", 0.4)],
        GRIP => &[Heard(0.20, "hydraulic", 0.3), Heard(0.68, "cloth", 0.6), Heard(0.74, "clamp", 0.3)],
        LIFT => &[Heard(0.04, "servo", 0.4), Heard(0.26, "servo", 0.5), Heard(0.90, "click", 0.4)],
        // the floors go up with everybody on them, tooth by tooth; and they come down again
        OVER if b.arg >= 4 => &[Heard(0.02, "chain_taut", 0.6), Heard(0.07, "ratchet", 0.7), Heard(0.16, "strain", 0.4), Heard(0.24, "ratchet", 0.6), Heard(0.38, "clash", 0.35), Heard(0.44, "servo", 0.5), Heard(0.92, "bump", 0.3)],
        GO if b.arg == 1 => &[Heard(0.03, "trolley", 0.6), Heard(0.26, "chain_taut", 0.6), Heard(0.31, "ratchet", 0.7), Heard(0.42, "ratchet", 0.6), Heard(0.58, "clash", 0.35), Heard(0.64, "servo", 0.5)],
        LEAVE | BACK if b.what == LEAVE || b.arg == 1 => &[Heard(0.04, "servo", 0.5), Heard(0.52, "chain", 0.6), Heard(0.68, "chain", 0.5), Heard(0.90, "clash", 0.7), Heard(0.92, "bump", 0.6), Heard(0.96, "rattle", 0.4)],
        OVER | BACK | GO => &[Heard(0.05, "trolley", 0.6), Heard(0.92, "bump", 0.3)],
        DOWN => &[Heard(0.02, "ratchet", 0.5), Heard(0.16, "servo", 0.5), Heard(0.94, "bump", 0.5)],
        SET => &[Heard(0.36, "hydraulic", 0.3), Heard(0.50, "bump", 0.4)],
        TAP if b.arg < 8 => match b.arg { 1 => &[Heard(0.30, "cloth", 0.7)], 2 => &[Heard(0.15, "cloth", 0.7), Heard(0.65, "cloth", 0.6)], _ => &[Heard(0.10, "cloth", 0.7), Heard(0.43, "cloth", 0.6), Heard(0.77, "cloth", 0.5)] },
        TAP => &[Heard(0.10, "servo", 0.3), Heard(0.55, "servo", 0.3)],
        UP => &[Heard(0.05, "servo", 0.5), Heard(0.84, "ratchet", 0.6)],
        FETCH => &[Heard(0.04, "trolley", 0.4), Heard(0.90, "glass", 0.3)],
        SHOW => &[Heard(0.04, "servo", 0.3), Heard(0.5, "servo", 0.15)],
        HANG => &[Heard(0.05, "servo", 0.3), Heard(0.72, "hook_on", 0.4), Heard(0.80, "glass", 0.2)],
        LAY => &[Heard(0.04, "servo", 0.5), Heard(0.46, "servo", 0.4), Heard(0.76, "drop_in", 0.4), Heard(0.82, "hydraulic", 0.3)],
        HOME => &[Heard(0.05, "trolley", 0.4), Heard(0.94, "bump", 0.3)],
        ROUND => &[Heard(0.03, "servo", 0.4), Heard(0.27, "servo", 0.4), Heard(0.52, "servo", 0.4), Heard(0.77, "servo", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::STACKER,
    draw: frame,
    calls: "the stacker",
    says: "Three by three by three, with their faces outward. There is a blind for the front, and somebody has worn out the cord.",
    ways: &[
        Way { calls: "stack", says: "Off the belt and into its place, and patted straight. Whoever stands in front may be shown a mirror.", plan: stack },
        Way { calls: "fetch", says: "Out of the stack again, and back on the belt.", plan: fetch },
        Way { calls: "turn them round", says: "It is lifted out, turned once all the way round over the others, and put back. After that they have something to think about.", plan: turn_round },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("winch", 0.18)),
    places: 27,
    ports: &[Port { at: [0.0, 34.0, -78.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 34.0, -78.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-48.0, 0.0, -48.0, 48.0, 96.0, 48.0], [-69.0, 0.0, -61.0, -53.0, 160.0, -45.0], [53.0, 0.0, -61.0, 69.0, 160.0, -45.0], [-69.0, 0.0, 45.0, -53.0, 160.0, 61.0], [53.0, 0.0, 45.0, 69.0, 160.0, 61.0]],
}];
