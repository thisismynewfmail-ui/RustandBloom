//! Where they are taken off somebody: arms, legs, one after another.
//!
//! It stands behind whoever is brought to it, and closes round them from there. A ring for the neck; four long arms, each with a clamp for a
//! wrist or an ankle, that have all the time there is; and then two more come down off the rail above, one with three fingers and one with a
//! tool on the end of it that turns. Between them hangs a lens on a stalk. Nobody could say what it is for: the machine knows where the bolts
//! are. It looks at the face.
//!
//! The order is not always the same. Sometimes it stops. Sometimes it holds up what it has just taken, where they can see it; and then it lays that
//! on the belt, and puts it straight, and the belt takes it past under the feet of the next.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const TAKE: u8 = 1;
const CLOSE: u8 = 2;
const SPREAD: u8 = 3;
const LOOK: u8 = 4;
const FETCH: u8 = 5;
const TURN: u8 = 6;
const SLIP: u8 = 7;
const WAIT: u8 = 8;
const PULL: u8 = 9;
const SHOW: u8 = 10;
const LAY: u8 = 11;
const LET: u8 = 12;

// ---- the joints
const YOKE: u8 = 1;
const JAW: [u8; 2] = [2, 3];
/// wrists and ankles, in the order of `Seat::LIMBS`: shoulder, elbow, clamp, and the two halves of that
const HOLD: [[u8; 5]; 4] = [[10, 11, 12, 13, 14], [15, 16, 17, 18, 19], [20, 21, 22, 23, 24], [25, 26, 27, 28, 29]];
const CAR: u8 = 30;
const HAND: [u8; 3] = [31, 32, 33];
const FINGER: [u8; 3] = [34, 35, 36];
const CAR2: u8 = 40;
const TOOL: [u8; 3] = [41, 42, 43];
const TURRET: u8 = 44;
const DRIVER: u8 = 45;
const SAW: u8 = 46;
const STALK: [u8; 3] = [50, 51, 52];
const LID: [u8; 2] = [53, 54];
const COG: [u8; 3] = [55, 56, 57];
const LUNG: u8 = 58;
/// (and the one behind it, 59) What the ring is on the end of: it comes out of the spine, as far as whoever is hanging there.
const NECKED: u8 = 60;
/// A mast that slides down through the carriage of the hand, for the belt is further than it can reach.
const MAST: u8 = 61;

/// The end of the neck of whoever is in it, if they are of the usual length; and where they hang when they are brought.
const NECK: Vec3 = Vec3::new(0.0, 74.0, -8.0);
const RAILED: Vec3 = Vec3::new(0.0, 90.0, -42.0);
/// Where on the belt it lays what it has taken off.
const BELT: Vec3 = Vec3::new(-30.0, 29.0, -42.0);
/// Where the four arms begin: from the pillars down to the wrists, and up from the foot of them to the ankles.
const FROM: [[f32; 3]; 4] = [[-46.0, 118.0, 12.0], [46.0, 118.0, 12.0], [-42.0, 20.0, 14.0], [42.0, 20.0, 14.0]];
const RAIL: f32 = 146.0;

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // ---- the floor of it: a tray with a drain, for it runs down
    m.b(0.0, 0.0, 9.0, 112.0, 3.0, 66.0, "steel_dark");
    m.b(0.0, 3.0, 9.0, 104.0, 2.0, 60.0, if s.tier == 0 { "rust_plate" } else { "scorched" });
    m.b(0.0, 5.0, -5.0, 40.0, 0.7, 26.0, "bio_grate");
    for q in LR {
        m.b(0.0, 5.0, -5.0 + q * 14.4, 44.0, 1.5, 2.4, k.joint);
        m.b(q * 21.6, 5.0, -5.0, 2.4, 1.5, 31.0, k.joint);
    }
    m.b(0.0, 1.0, -24.6, 100.0, 3.4, 0.9, "hazard");
    // ---- what it stands up by: a spine, bowed back, and ribs that come round from behind it
    m.taper([0.0, 4.0, 31.0], [0.0, 30.0, 33.0], [34.0, 14.0], [15.0, 11.0], 0.0, k.plate, k.coat);
    m.spine([0.0, 22.0, 30.0], [0.0, 142.0, 27.0], 14, 9.0, [0.0, 0.0, 1.0], 9.0, k.bone, k.tint);
    for i in 0..6 {
        let y = 52.0 + i as f32 * 13.0;
        let (w, d) = ([20.0, 25.0, 28.0, 29.0, 27.0, 21.0][i], [22.0, 27.0, 30.0, 30.0, 27.0, 20.0][i]);
        m.rib([0.0, y, 31.0 + (i as f32 * 0.52).sin() * 5.0], w, d, 9.0 - i as f32, 2.1, 64.0, k.bone, k.tint.scale(0.94 + 0.02 * i as f32));
    }
    for q in LR {
        // pillars, each a leg that has been stood on its foot
        let x = q * 50.0;
        m.taper([x, 4.0, 20.0], [x, 16.0, 20.0], [17.0, 24.0], [9.0, 12.0], 0.0, k.plate, k.coat);
        m.bone([x, 14.0, 20.0], [x * 0.98, 84.0, 21.0], 5.6, k.bone, k.tint);
        m.bone([x * 0.98, 82.0, 21.0], [x * 0.92, 144.0, 18.0], 5.0, k.bone, k.tint);
        m.taper([x * 1.02, 60.0, 16.0], [x * 1.0, 118.0, 15.0], [10.0, 4.0], [6.0, 3.0], 0.0, k.plate, k.coat);
        m.bolts([x * 1.02, 64.0, 13.6], [x * 1.0, 112.0, 13.2], 5, 1.5, [0.0, 0.0, -1.0]);
        // what feeds it: out of the floor, up behind, and in at every joint
        m.gut(&[[x * 1.1, 5.0, 28.0], [x * 1.16, 40.0, 31.0], [x * 1.04, 84.0, 30.0], [x * 1.1, 120.0, 27.0], [x * 0.84, 146.0, 24.0]], 2.5, k.hose, RUB);
        m.gut(&[[x * 0.6, 5.0, 31.0], [x * 0.5, 40.0, 36.0], [q * 7.0, 70.0, 41.0], [q * 9.0, 112.0, 40.0], [x * 0.4, 142.0, 30.0]], 1.8, "bio_conduit", W);
        m.hose([x, 118.0, 15.0], [q * 10.0, 126.0, 34.0], 12.0, 1.5, k.hose, RUB);
        for (i, a) in FROM.iter().enumerate().filter(|a| (a.1[0] > 0.0) == (q > 0.0)) {
            // the cup that an arm turns in
            m.horn(&[[x, a[1], 19.0], [a[0], a[1], 18.0], [a[0], a[1], a[2] + 2.0]], &[6.4, 6.0, 5.4], 8, k.joint, W);
            let _ = i;
        }
        // a wheel at the back that takes up the slack
        m.joint(COG[(q > 0.0) as usize], [q * 24.0, 128.0, 34.0], |m| m.cog([q * 24.0, 128.0, 34.0], [0.0, 0.0, 1.0], 8.6, 3.4, 13, "brass", OILED));
        m.horn(&[[q * 24.0, 128.0, 26.0], [q * 24.0, 128.0, 40.0]], &[2.2], 6, k.joint, W);
        m.horn(&[[q * 24.0, 128.0, 27.0], [q * 8.0, 128.0, 31.0]], &[2.4, 3.0], 6, k.bone, k.tint);
    }
    m.joint(COG[2], [0.0, 116.0, 47.0], |m| m.cog([0.0, 116.0, 47.0], [0.0, 0.0, 1.0], 11.0, 3.4, 17, "steel", W));
    m.horn(&[[0.0, 116.0, 36.0], [0.0, 116.0, 50.0]], &[3.0], 6, k.joint, W);
    // ---- over the top of it, from one pillar to the other, and a rail under that
    m.horn(&[[-46.0, 142.0, 18.0], [-34.0, 156.0, 10.0], [-14.0, 163.0, 4.0], [0.0, 165.0, 2.0], [14.0, 163.0, 4.0], [34.0, 156.0, 10.0], [46.0, 142.0, 18.0]], &[5.4, 5.0, 4.6, 5.2, 4.6, 5.0, 5.4], 8, k.bone, k.tint);
    m.spine([-40.0, 151.0, 15.0], [40.0, 151.0, 15.0], 10, 5.0, [0.0, 1.0, 0.0], 15.0, k.bone, k.tint.scale(0.9));
    m.b(0.0, RAIL, -2.0, 92.0, 3.4, 4.4, k.joint);
    m.b(0.0, RAIL + 3.4, -2.0, 92.0, 0.9, 7.0, "brushed");
    for x in [-40.0f32, -20.0, 0.0, 20.0, 40.0] {
        m.horn(&[[x, RAIL + 4.0, -2.0], [x * 0.98, RAIL + 15.0 - x.abs() * 0.28, 3.0]], &[1.6, 2.4], 5, k.bone, k.tint);
    }
    // two lungs, for what the clamps are driven by
    for q in LR {
        m.joint(LUNG + (q > 0.0) as u8, [q * 17.0, 40.0, 40.0], |m| {
            m.horn(&[[q * 17.0, 28.0, 40.0], [q * 18.5, 34.0, 41.0], [q * 18.5, 44.0, 41.0], [q * 16.0, 52.0, 40.0]], &[3.4, 6.2, 5.8, 2.6], 7, "bio_sac", hx(0x8A7068));
        });
        m.horn(&[[q * 16.0, 50.0, 40.0], [q * 9.0, 62.0, 38.0]], &[1.8], 6, "bio_conduit", W);
        m.horn(&[[q * 17.0, 29.0, 40.0], [q * 15.0, 22.0, 35.0]], &[2.0], 6, "bio_conduit", W);
    }

    // ---- the ring for the neck, on a slide that goes up and down the spine, and on a rod that comes out of it
    m.joint(YOKE, [NECK.x, NECK.y, NECK.z], |m| {
        let [x, y, z] = NECK.to_array();
        m.taper([x, y - 1.0, z + 39.0], [x, y - 1.0, z + 24.0], [17.0, 13.0], [11.0, 10.0], 0.0, k.plate, k.coat);
        m.horn(&[[x, y, z + 58.0], [x, y, z + 22.0]], &[4.2], 8, k.joint, W);
        m.horn(&[[x, y, z + 25.0], [x, y, z + 21.0]], &[5.2], 8, k.plate, k.coat);
        for q in LR {
            m.bone([x + q * 6.6, y + 3.0, z + 40.0], [x + q * 5.0, y + 1.0, z + 22.0], 1.7, k.bone, k.tint);
        }
        m.joint(NECKED, [x, y, z + 6.0], |m| {
            m.horn(&[[x, y, z + 56.0], [x, y, z + 8.0]], &[2.6, 2.4], 7, "brushed", W);
            m.horn(&[[x, y - 3.4, z + 6.0], [x, y + 2.4, z + 6.0]], &[3.2, 2.6], 6, k.joint, W);
            for (i, q) in LR.into_iter().enumerate() {
                m.joint(JAW[i], [x + q * 1.2, y - 0.8, z + 5.4], |m| {
                    m.horn(&[[x + q * 1.2, y - 0.8, z + 5.4], [x + q * 4.4, y - 0.8, z + 3.6], [x + q * 5.0, y - 0.8, z - 0.6], [x + q * 3.4, y - 0.8, z - 3.8], [x + q * 0.5, y - 0.8, z - 4.8]], &[1.5, 1.6, 1.4, 1.2, 0.7], 6, "brushed", W);
                    m.teeth([x + q * 4.2, y - 0.2, z + 2.0], [x + q * 3.2, y - 0.2, z - 3.0], 4, 1.4, 0.7, [-q, 0.3, 0.0], "brushed", IVORY);
                });
            }
            if on {
                m.glow(x, y - 4.0, z + 3.9, 2.4, 0.9, 0.5, "lamp_white", hx(0xFF4030));
            }
        });
    });

    // ---- the four that hold
    for (i, q) in Seat::LIMBS.into_iter().enumerate() {
        let side = q.side();
        let a = FROM[i];
        let up = i < 2;
        let (b, c) = if up { ([a[0] + side * 5.0, a[1] - 15.0, a[2] - 21.0], [a[0] - side * 12.0, a[1] - 34.0, a[2] - 24.0]) } else { ([a[0] + side * 6.0, a[1] + 11.0, a[2] - 18.0], [a[0] - side * 16.0, a[1] + 8.0, a[2] - 24.0]) };
        let [i0, i1, i2, l, r] = HOLD[i];
        m.limbed([i0, i1, i2], [a, b, c], 4.0, &k, |m| {
            // a cuff in two halves, that shuts on whatever is put into it
            m.horn(&[c, [c[0] - side * 3.4, c[1], c[2]]], &[2.2, 1.7], 6, k.joint, W);
            for (id, z) in [(l, -1.0f32), (r, 1.0)] {
                let o = [c[0] - side * 3.0, c[1], c[2] + z * 1.0];
                m.joint(id, o, |m| {
                    let x = |d: f32| c[0] - side * d;
                    m.horn(&[o, [x(4.6), c[1], c[2] + z * 3.2], [x(7.4), c[1], c[2] + z * 3.0], [x(9.4), c[1], c[2] + z * 0.8]], &[1.1, 1.3, 1.1, 0.5], 6, "brushed", W);
                    m.b(x(6.0), c[1] - 1.5, c[2] + z * 2.6, 3.0, 3.0, 0.9, "leather");
                });
            }
            if on {
                m.glow(c[0] - side * 1.8, c[1] + 2.1, c[2], 1.0, 0.5, 1.0, "lamp_white", k.eye);
            }
        });
    }

    // ---- the one with the fingers
    let top = [-17.0, RAIL - 2.0, -2.0];
    m.joint(CAR, top, |m| {
        let [x, y, z] = top;
        m.b(x, y - 1.0, z, 13.0, 6.0, 9.4, k.joint);
        m.t(x, y - 6.0, z, 9.0, 5.4, 8.0, k.plate, k.coat);
        m.bolts([x - 4.4, y + 2.0, z - 4.8], [x + 4.4, y + 2.0, z - 4.8], 3, 1.3, [0.0, 0.0, -1.0]);
        m.joint(MAST, [x, y - 7.0, z], |m| {
            m.truss([x, y - 7.0, z], [x, y + 60.0, z], 4.6, 1.1, k.joint, W);
            m.taper([x, y - 6.0, z], [x, y + 60.0, z], [1.6, 1.6], [1.6, 1.6], 0.0, "ribbed", W);
            m.round([x, y - 5.0, z], [x, y - 9.0, z], 4.4, 3.8, 8, k.plate, k.coat);
            let (a, b, c) = ([x, y - 8.0, z], [x - 9.0, y - 28.0, z - 16.0], [x + 2.0, y - 52.0, z - 13.0]);
            m.limbed(HAND, [a, b, c], 3.9, &k, |m| {
                m.round(c, [c[0], c[1] - 4.0, c[2]], 3.0, 3.6, 8, k.plate, k.coat);
                for (i, id) in FINGER.into_iter().enumerate() {
                    let (n, q) = (i as f32 * std::f32::consts::TAU / 3.0 + 0.5).sin_cos();
                    let at = |r: f32, d: f32| [c[0] + n * r, c[1] - d, c[2] + q * r];
                    m.joint(id, at(2.6, 4.2), |m| {
                        m.horn(&[at(2.6, 3.6), at(5.2, 7.0), at(5.6, 11.0), at(3.0, 15.0), at(1.2, 16.4)], &[1.3, 1.2, 1.0, 0.7, 0.2], 6, "brushed", OILED);
                        m.horn(&[at(3.6, 5.4), at(6.4, 7.4)], &[1.0, 0.6], 5, k.joint, W);
                        m.taper(at(4.6, 9.4), at(2.6, 14.4), [1.7, 1.0], [1.2, 0.6], 0.0, "rubber", RUB);
                    });
                }
            });
        });
    });

    // ---- and the one that turns
    let top = [17.0, RAIL - 2.0, -2.0];
    m.joint(CAR2, top, |m| {
        let [x, y, z] = top;
        m.b(x, y - 1.0, z, 13.0, 6.0, 9.4, k.joint);
        m.t(x, y - 6.0, z, 9.0, 5.4, 8.0, k.plate, k.coat);
        m.bolts([x - 4.4, y + 2.0, z - 4.8], [x + 4.4, y + 2.0, z - 4.8], 3, 1.3, [0.0, 0.0, -1.0]);
        let (a, b, c) = ([x, y - 8.0, z], [x + 9.0, y - 27.0, z - 16.0], [x - 2.0, y - 50.0, z - 14.0]);
        m.limbed(TOOL, [a, b, c], 3.7, &k, |m| {
            m.round([c[0], c[1] + 1.0, c[2]], [c[0], c[1] - 3.0, c[2]], 3.4, 4.0, 8, k.plate, k.coat);
            let o = [c[0], c[1] - 4.6, c[2]];
            m.joint(TURRET, o, |m| {
                m.horn(&[[o[0], o[1], o[2] - 3.6], [o[0], o[1], o[2] + 3.6]], &[3.5], 9, k.joint, W);
                m.horn(&[[o[0], o[1], o[2] - 4.4], [o[0], o[1], o[2] + 4.4]], &[1.3], 6, "brass", W);
                // straight down, a driver; to one side of it a wheel with teeth; to the other, something hot
                m.joint(DRIVER, [o[0], o[1] - 3.0, o[2]], |m| {
                    m.round([o[0], o[1] - 2.8, o[2]], [o[0], o[1] - 7.0, o[2]], 2.0, 1.3, 8, "brushed", W);
                    m.round([o[0], o[1] - 7.0, o[2]], [o[0], o[1] - 12.4, o[2]], 0.8, 0.7, 6, "brushed", OILED);
                    m.b(o[0], o[1] - 13.6, o[2], 2.4, 1.4, 0.9, "brushed");
                    m.b(o[0], o[1] - 13.5, o[2], 0.9, 1.3, 2.4, "brushed");
                });
                m.horn(&[[o[0] + 2.6, o[1] + 1.4, o[2]], [o[0] + 8.6, o[1] + 4.6, o[2]]], &[1.3, 1.0], 6, k.joint, W);
                m.joint(SAW, [o[0] + 9.6, o[1] + 5.2, o[2]], |m| m.cog([o[0] + 9.6, o[1] + 5.2, o[2]], [0.0, 0.0, 1.0], 4.6, 0.6, 18, "brushed", W));
                m.horn(&[[o[0] - 2.6, o[1] + 1.4, o[2]], [o[0] - 7.0, o[1] + 3.8, o[2]], [o[0] - 10.6, o[1] + 3.0, o[2]]], &[1.3, 0.9, 0.5], 6, "copper", W);
            });
        });
    });

    // ---- what it looks with
    let a = [0.0, RAIL + 6.0, -1.0];
    let (b, c) = ([0.0, RAIL - 12.0, -30.0], [0.0, RAIL - 36.0, -40.0]);
    m.joint(STALK[0], a, |m| {
        m.horn(&[[-3.0, a[1], a[2]], [3.0, a[1], a[2]]], &[2.6], 8, k.joint, W);
        m.spine(a, b, 6, 2.8, [0.0, 1.0, -0.4], 2.0, k.bone, k.tint);
        m.joint(STALK[1], b, |m| {
            m.horn(&[[-2.2, b[1], b[2]], [2.2, b[1], b[2]]], &[2.0], 8, k.joint, W);
            m.spine(b, c, 5, 2.4, [0.0, 0.3, -1.0], 1.0, k.bone, k.tint);
            m.joint(STALK[2], c, |m| {
                // a lamp that goes all round, so that there is no shadow anywhere on what it looks at, and in the middle of the lamp an eye
                let [x, y, z] = c;
                m.round([x, y, z - 3.4], [x, y, z + 1.4], 4.2, 5.2, 10, k.plate, k.coat);
                m.round([x, y, z + 1.4], [x, y, z + 4.0], 7.4, 6.6, 12, k.joint, W);
                m.ring_of(12, 6.0, [x, y, z + 4.2], |m, at| if on { m.glow(at[0], at[1] - 0.6, at[2], 1.5, 1.2, 0.5, "lamp_white", if k.kuro { hx(0xC8F4FF) } else { hx(0xFFE8C0) }) } else { m.b(at[0], at[1] - 0.6, at[2], 1.5, 1.2, 0.5, "glass_dark") });
                m.b(x, y - 2.6, z + 4.4, 5.2, 5.2, 0.7, "bio_eye");
                for (i, q) in LR.into_iter().enumerate() {
                    m.joint(LID[i], [x, y + q * 3.0, z + 4.6], |m| m.taper([x, y + q * 3.4, z + 4.9], [x, y + q * 2.7, z + 5.5], [6.4, 1.0], [6.0, 0.7], 0.0, "bio_plate", W));
                }
            });
        });
    });
    // whatever drips, for as long as it stands there
    if on {
        m.quick(Motion::Fall { by: 34.0, every: 3.7, at: 0.2 }, [4.0, 40.0, -8.0], |m| m.t(4.0, 40.0, -8.0, 0.5, 1.1, 0.5, "asphalt", hx(0x3A2A20)));
        m.caged([-46.0, 153.0, 12.0], 3.2, hx(0xFF6030), true);
        m.caged([46.0, 153.0, 12.0], 3.2, hx(0xFF6030), true);
    } else {
        m.caged([-46.0, 153.0, 12.0], 3.2, W, false);
        m.caged([46.0, 153.0, 12.0], 3.2, W, false);
    }
}

/// Everything off, one after another. `slow` is how much of it is done for its own sake.
fn taking(load: &Cargo, r: &mut Rng, which: impl Fn(Seat) -> bool, slow: f32) -> Vec<Beat> {
    let mut v = vec![Beat::new(TAKE, r.range(2.6, 3.4)), Beat::of(CLOSE, r.below(4) as u8, r.range(2.3, 3.1)), Beat::new(SPREAD, r.range(1.4, 2.2))];
    let watched = load.awake;
    if r.chance(if watched { 0.85 } else { 0.3 }) {
        v.push(Beat::of(LOOK, r.below(3) as u8, r.range(1.8, 4.2)));
    }
    let mut left: Vec<Seat> = load.limbs().filter(|s| which(*s)).collect();
    // (most of the time the arms first, because arms get in the way)
    let arms = r.chance(0.6);
    while !left.is_empty() {
        let some: Vec<usize> = (0..left.len()).filter(|i| !arms || left[*i].arm() || !left.iter().any(|s| s.arm())).collect();
        let s = left.remove(some[r.below(some.len())]);
        let i = s.i() as u8;
        v.push(Beat::of(FETCH, i, r.range(0.8, 1.2)));
        v.push(Beat::of(TURN, i, r.range(1.6, 3.4) * (1.0 + 0.6 * slow)));
        if r.chance(0.28 + 0.3 * slow) {
            v.push(Beat::of(SLIP, i, r.range(0.7, 1.1)));
            v.push(Beat::of(TURN, i, r.range(0.9, 1.6)));
        }
        if watched && r.chance(0.35 + 0.6 * slow) {
            v.push(Beat::of(WAIT, i, r.range(1.2, 2.6) * (1.0 + slow)));
        }
        v.push(Beat::of(PULL, i, r.range(1.5, 2.3)).does(Does::Takes(s, 1)).at(0.60));
        if watched && r.chance(0.5 + 0.5 * slow) {
            v.push(Beat::of(SHOW, i, r.range(1.8, 3.0) * (1.0 + 0.7 * slow)));
        }
        v.push(Beat::of(LAY, i, r.range(2.0, 2.8)).does(Does::Gives(1, 1)).at(0.80));
        if slow > 0.5 && watched && !left.is_empty() && r.chance(0.5) {
            v.push(Beat::of(LOOK, r.below(3) as u8, r.range(2.0, 4.0)));
        }
    }
    v.push(Beat::new(LET, r.range(2.8, 3.6)).does(Does::Gives(0, 2)).at(0.80));
    v
}
fn all_of_it(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    taking(load, r, |_| true, 0.0)
}
fn the_arms(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    taking(load, r, |s| s.arm(), 0.2)
}
fn slowly(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    taking(load, r, |_| true, 1.0)
}
fn feels(b: &Beat) -> Touch {
    let s = seat(b.arg);
    match b.what {
        TAKE => Touch::Taken,
        CLOSE | SPREAD => Touch::Held,
        LOOK => Touch::Looked,
        TURN => Touch::Cut(s),
        SLIP => Touch::Slipped(s),
        WAIT => Touch::Waits,
        PULL => Touch::Torn(s),
        SHOW => Touch::Shown(s),
        LET => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// The end of their neck. (Whoever is longer than the usual is held up higher, so that nobody's feet are on the ground.)
fn neck(l: &Cargo) -> Vec3 {
    NECK + Vec3::Y * (l.long() - 52.0).max(0.0)
}
/// Where the ring is: out to where they hang, and back in with them; and at the end the same way out again.
fn ring(c: &Cue, l: &Cargo) -> Vec3 {
    let at = neck(l);
    match c.beat.what {
        IDLE => at + Vec3::Y * 5.0 * c.sway(0.05, 0.3),
        TAKE if c.k < 0.52 => (at + Vec3::Y * 5.0 * c.sway(0.05, 0.3)).lerp(railed(l), c.from(0.04, 0.36)),
        TAKE => railed(l).lerp(at, c.from(0.55, 1.0)),
        LET if c.k < 0.92 => at.lerp(railed(l), c.from(0.28, 0.76)),
        LET => railed(l).lerp(at, c.from(0.92, 1.0) * 0.4),
        _ => at,
    }
}
/// And where they are: on their hook until it has them, and again when it has let go.
fn whom(c: &Cue, l: &Cargo) -> Vec3 {
    match c.beat.what { TAKE if c.k < 0.52 => railed(l), LET if c.k >= 0.80 => railed(l), _ => ring(c, l) }
}
fn railed(l: &Cargo) -> Vec3 {
    RAILED + Vec3::Y * l.lift()
}
fn seat(i: u8) -> Seat {
    Seat::ALL[(i as usize).min(5)]
}
/// Which way a limb is pulled, once it is held: out and up, or out and down.
fn pulled(s: Seat, dice: f32) -> Vec3 {
    (if s.arm() { Vec3::new(s.side(), 0.42 + 0.5 * dice, -0.10) } else { Vec3::new(s.side() * (0.34 + 0.2 * dice), -1.0, -0.06) }).normalize()
}
/// Where the wrist or the ankle is, from the machine: hanging there, or pulled out so far.
fn cuff(c: &Cue, l: &Cargo, s: Seat, out: f32) -> Vec3 {
    let long = if s.arm() { l.arm } else { l.leg } * 0.965;
    let hang = Vec3::new(s.side() * 0.12, -1.0, -0.06).normalize();
    let way = hang.lerp(pulled(s, c.die(s.i() as i64)), out).normalize();
    neck(l) + l.socket(s) + way * long
}
/// How the hand takes hold of a limb: where the middle of that is and how it is turned, just before it comes off; and how the wrist is turned to it. From
/// then on they go together.
struct Grasp {
    mid: Vec3,
    lie: Quat,
    wrist: Quat,
}
/// Where the wrist of the hand is as it is drawn, and so far from there to whatever is between the fingers.
const WRIST: Vec3 = Vec3::new(-15.0, RAIL - 54.0, -15.0);
const PALM: f32 = 8.0;
fn grasp(c: &Cue, l: &Cargo, s: Seat) -> Grasp {
    let way = pulled(s, c.die(s.i() as i64));
    let limb = if s.arm() { l.arm } else { l.leg };
    // (an arm it takes from above, and a leg from in front)
    let fingers = if s.arm() { Vec3::new(0.0, -0.93, -0.2) } else { Vec3::new(-0.3 * s.side(), -0.25, 0.92) };
    let lie = Quat::from_rotation_arc(Vec3::NEG_Y, way);
    Grasp { mid: neck(l) + l.socket(s) + way * (limb * 0.5 + 1.0), lie, wrist: both(Vec3::NEG_Z, Vec3::NEG_Y, way, fingers) }
}
impl Grasp {
    /// Where the wrist has to be, and how it is turned, for the limb to be there, and turned like that.
    fn by(&self, mid: Vec3, turn: Quat) -> (Vec3, Quat) {
        let w = (turn * self.lie.inverse() * self.wrist).normalize();
        (mid + w * Vec3::Y * PALM, w)
    }
    /// And lying along the belt, with the fingers over it.
    fn flat(&self, s: Seat) -> Quat {
        let fingers = self.lie.inverse() * self.wrist * Vec3::NEG_Y;
        both(Vec3::NEG_Y, fingers, Vec3::X * s.side(), Vec3::NEG_Y)
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, ..Cargo::somebody() });
    let b = c.beat;
    let at = neck(&l);
    let busy = !c.is(IDLE);
    // ---- it breathes, whatever else it does
    let pant = 0.5 + 0.5 * c.sway(if busy { 0.62 } else { 0.16 }, 0.0);
    for i in 0..2 {
        j.size(LUNG + i, Vec3::new(1.0, 1.0, 1.0) * (0.88 + 0.22 * if i == 0 { pant } else { 1.0 - pant }));
    }
    let went = c.t * if busy { 46.0 } else { 7.0 };
    j.turn(COG[0], Vec3::Z, went * 1.3).turn(COG[1], Vec3::Z, -went * 1.3 + 9.0).turn(COG[2], Vec3::Z, went);

    // ---- the ring. It is open and waits, comes to where the neck is, and shuts
    let shut = match b.what { IDLE => 0.0, TAKE => c.from(0.36, 0.52), LET => 1.0 - c.from(0.80, 0.92), _ => 1.0 };
    let ring = ring(c, &l);
    j.slide(YOKE, Vec3::Y * (ring.y - NECK.y));
    j.slide(NECKED, Vec3::Z * (ring.z - NECK.z));
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(JAW[i], Vec3::Y, q * (62.0 * (1.0 - shut) + 1.2 * c.sway(0.9, i as f32 * 0.4)));
    }

    // ---- the four that hold: folded away, down to where the wrists hang, shut, and then they pull
    for (i, s) in Seat::LIMBS.into_iter().enumerate() {
        let [a, e, w, f1, f2] = HOLD[i];
        let side = s.side();
        let away = Vec3::from(FROM[i]) + if i < 2 { Vec3::new(-side * 4.0, -13.0, -31.0) } else { Vec3::new(-side * 5.0, 16.0, -27.0) };
        // (one after another, and not always the same one first)
        let late = 0.16 * ((i as u8 ^ b.arg) & 3) as f32;
        let (here, out, grip) = match b.what {
            IDLE | TAKE => (0.0, 0.0, 0.0),
            CLOSE => { let k = c.from(late, late + 0.42); (k, 0.0, c.from(late + 0.38, late + 0.52)) }
            SPREAD => (1.0, thud(c.k * 1.05), 1.0),
            LET => { let k = c.from(0.0, 0.3); (1.0 - k, 1.0 - k, 1.0 - k) }
            // the clamp on what is being taken lets go when the other hand has it
            PULL if b.arg == s.i() as u8 => { let k = c.from(0.34, 0.5); (1.0 - k, 1.0, 1.0 - k) }
            _ => (1.0, 1.0, 1.0),
        };
        let here = if l.has(s) || b.what == PULL && b.arg == s.i() as u8 { here } else { 0.0 };
        // they are never quite done pulling
        let strain = if here > 0.9 && out > 0.9 { 0.35 * c.sway(3.1, i as f32 * 0.27) * (0.3 + l.fear) } else { 0.0 };
        let want = cuff(c, &l, s, out) + pulled(s, 0.5) * strain;
        let idle = away + Vec3::new(1.6 * c.sway(0.09, i as f32 * 0.31), 2.4 * c.sway(0.07, i as f32 * 0.17), 0.0);
        // (the cuff is some way before the wrist of the arm that carries it)
        let hand = want + Vec3::new(side * 6.0, 0.0, 0.0);
        j.reach([a, e, w], idle.lerp(hand, here), Vec3::new(side * 1.0, if i < 2 { 0.6 } else { -0.2 }, -0.8));
        j.face(w, Quat::from_rotation_y(0.0), 1.0);
        let open = 46.0 * (1.0 - if here > 0.05 { grip } else { 0.0 });
        j.turn(f1, Vec3::Y, side * open).turn(f2, Vec3::Y, -side * open);
    }

    // ---- the two on the rail
    let s = seat(b.arg);
    let root = at + l.socket(s);
    let way = pulled(s, c.die(s.i() as i64));
    let rest1 = Vec3::new(-31.0 + 3.0 * c.sway(0.06, 0.1), 97.0 + 2.5 * c.sway(0.11, 0.0), -26.0);
    let rest2 = Vec3::new(31.0 + 3.0 * c.sway(0.05, 0.6), 99.0 + 2.5 * c.sway(0.10, 0.4), -26.0);
    let show = at + Vec3::new(0.0, 5.0, -25.0);
    // the hand
    let g = grasp(c, &l, s);
    let (grab, held) = g.by(g.mid, g.lie);
    let easy = Quat::from_rotation_x(0.3);
    // (it gives a little, and a little more, and then it is off)
    let off = g.mid + way * 14.0;
    let up = Quat::from_rotation_y(-0.5 * s.side());
    let (hand, wrist, wrap) = match b.what {
        FETCH => (rest1.lerp(grab - held * Vec3::NEG_Y * 14.0, 0.7 * c.from(0.2, 1.0)), easy.slerp(held, c.from(0.3, 1.0)), 0.0),
        TURN | SLIP | WAIT => (grab - held * Vec3::NEG_Y * (9.0 + 2.0 * c.sway(0.3, 0.2)) + Vec3::X * 1.5 * c.sway(0.4, 0.0), held, 0.15 + 0.15 * c.sway(0.8, 0.0)),
        PULL => {
            let on = c.from(0.0, 0.22);
            let tug = if c.done() { 2.2 + 11.8 * thud((c.k - b.when) / (1.0 - b.when)) } else { 1.6 * (c.since() * 21.0).sin().max(0.0) * c.over(0.3, 0.5, b.when - 0.04, b.when) + 2.2 * c.from(0.3, b.when) };
            ((grab - held * Vec3::NEG_Y * 9.0).lerp(grab + way * tug, on), held, c.from(0.16, 0.32))
        }
        SHOW => {
            // round to where they can see it, and there it is turned, once to each side
            let k = c.from(0.0, 0.42);
            let turn = up * Quat::from_rotation_y(0.7 * (c.from(0.45, 1.0) * std::f32::consts::TAU).sin());
            let (p, q) = g.by(off.lerp(show + Vec3::new(3.0 * c.sway(0.35, 0.0), 1.5 * c.sway(0.5, 0.3), 0.0), k), g.lie.slerp(turn, k));
            (p, q, 1.0)
        }
        LAY => {
            // down to the belt with it, and let go; and one of the fingers puts it straight
            let from = if c.was.what == SHOW { (show, up) } else { (off, g.lie) };
            let k = c.from(0.0, 0.70);
            let after = c.from(0.86, 1.0);
            let (p, q) = g.by(from.0.lerp(BELT, k) + Vec3::new(0.0, 14.0, -6.0) * hump(k), from.1.slerp(g.flat(s), c.from(0.1, 0.62)));
            (p + Vec3::new(5.0 * hump(c.from(0.82, 0.95)), 6.0 * after, 0.0), q, 1.0 - 0.7 * c.from(0.74, 0.84))
        }
        LET => (rest1.lerp(at + Vec3::new(-9.0, 34.0, -6.0), 0.5 * hump(c.k)), easy, 0.0),
        _ => (rest1, easy, 0.1 + 0.1 * c.sway(0.21, 0.0)),
    };
    let x = (hand.x * 0.55).clamp(-34.0, 24.0);
    j.slide(CAR, Vec3::X * (x + 17.0));
    j.slide(MAST, Vec3::Y * (hand.y - 101.0).clamp(-66.0, 0.0));
    j.reach(HAND, hand, Vec3::new(-0.7, 0.2, -1.0));
    j.face(HAND[2], wrist, 1.0);
    for (i, f) in FINGER.into_iter().enumerate() {
        let (n, k) = (i as f32 * std::f32::consts::TAU / 3.0 + 0.5).sin_cos();
        j.turn(f, Vec3::new(k, 0.0, -n), 30.0 * (1.0 - wrap) - 9.0 * wrap + 1.5 * c.sway(1.1, i as f32 * 0.33));
    }

    // the tool
    let tip = root + way * 1.5 + Vec3::new(0.0, 0.0, -1.0);
    let into = Vec3::new(s.side() * 0.45, if s.arm() { 0.7 } else { 0.35 }, -0.9).normalize();
    let (tool, spin, what) = match b.what {
        FETCH => { let k = c.from(0.15, 0.95); (rest2.lerp(tip + into * 26.0, k), 0.15, 1.0) }
        TURN => {
            // in, and it bites, and works itself deeper; now and then it comes out a little and looks for a better hold
            let deep = 2.0 * c.from(0.0, 1.0) - 1.2 * (c.since() * 1.7).sin().max(0.0).powi(6);
            (tip + into * (17.6 - deep) + Vec3::new((c.t * 91.0).sin(), (c.t * 77.0).cos(), 0.0) * 0.16, 1.0, 1.0)
        }
        SLIP => { let k = c.from(0.0, 0.25); (tip + into * (17.0 + 5.0 * k) + Vec3::new(s.side() * 7.0, -5.0, 0.0) * k * (1.0 - c.from(0.5, 1.0)), 0.6 * (1.0 - k), 1.0) }
        WAIT => (tip + into * (23.0 + 1.0 * c.sway(0.5, 0.0)), 0.08, 1.0),
        PULL => (tip + into * (18.0 + 20.0 * c.from(0.25, 0.6)), 0.5 * (1.0 - c.from(0.0, 0.3)), 1.0),
        SHOW | LAY => ((tip + into * 38.0).lerp(rest2, c.from(0.0, 0.8)), 0.0, 0.0),
        _ => (rest2, 0.0, 0.0),
    };
    let x = (tool.x * 0.55).clamp(-24.0, 34.0);
    j.slide(CAR2, Vec3::X * (x - 17.0));
    j.reach(TOOL, tool, Vec3::new(0.7, 0.2, -1.0));
    let down = Quat::from_rotation_arc(Vec3::NEG_Y, -into);
    j.face(TOOL[2], if what > 0.5 { down } else { Quat::from_rotation_x(0.35) }, 1.0);
    j.turn(TURRET, Vec3::Z, 118.0 * (1.0 - what) + 3.0 * c.sway(0.2, 0.0));
    j.turn(DRIVER, Vec3::Y, c.t * 900.0 * spin);
    j.turn(SAW, Vec3::Z, c.t * if what < 0.5 { 260.0 } else { 40.0 });

    // ---- and the eye. It looks at the work, and at the face; and at whoever has come in
    let face = at + Vec3::Y * l.head[0] * 0.5 + Vec3::NEG_Z * l.head[1] * 0.5;
    let (from, onto) = match b.what {
        IDLE => (Vec3::new(9.0 * c.sway(0.05, 0.0), 104.0 + 5.0 * c.sway(0.08, 0.2), -40.0), c.eye.unwrap_or(Vec3::new(40.0 * c.sway(0.045, 0.3), 56.0, -150.0))),
        LOOK => {
            // right up to it, first from one side and then from the other
            let k = c.k * std::f32::consts::TAU * (0.5 + 0.5 * b.arg as f32);
            (face + Vec3::new(15.0 * k.sin(), 5.0 + 4.0 * k.cos(), -22.0 + 6.0 * hump(c.k)), face)
        }
        WAIT => (face + Vec3::new(2.0 * c.sway(0.4, 0.0), 2.0, -15.0), face),
        SHOW => (face + Vec3::new(16.0, 14.0, -24.0), if c.k < 0.5 { show } else { face }),
        TAKE | CLOSE | SPREAD | LET => (Vec3::new(5.0 * c.sway(0.3, 0.0), at.y + 34.0, -42.0), at + Vec3::Y * 4.0),
        // (every now and then, in the middle of it, up at the face)
        _ => { let up = (c.t * 0.55 + c.die(7) * 6.0).sin().max(0.0).powi(10).min(1.0); (Vec3::new(-s.side() * 12.0, at.y + 26.0, -40.0), root.lerp(face, ease((up * 3.0).min(1.0)))) }
    };
    j.reach(STALK, from, Vec3::new(0.2, 1.0, -0.6));
    let look = (onto - j.pivot(STALK[2])).normalize_or(Vec3::Z);
    j.face(STALK[2], Quat::from_rotation_arc(Vec3::Z, look), 1.0);
    let blink = (c.now * 0.31 + c.die(3)).fract();
    let lid = if blink > 0.965 { 1.0 } else if matches!(b.what, WAIT | LOOK) { 0.0 } else { 0.35 };
    for (i, q) in LR.into_iter().enumerate() {
        j.slide(LID[i], Vec3::Y * -q * 2.3 * lid);
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    match hand {
        0 => {
            let here = place(whom(c, &l), Quat::IDENTITY);
            let back = here.inverse();
            let shut = match c.beat.what { IDLE | TAKE => 0.0, CLOSE => c.k, LET => 1.0 - c.from(0.0, 0.2), _ => 1.0 };
            let mut h = Held::hung();
            for (i, s) in Seat::LIMBS.into_iter().enumerate() {
                let going = c.is(PULL) && c.beat.arg == s.i() as u8;
                if !l.has(s) {
                    continue;
                }
                let late = 0.16 * ((i as u8 ^ c.beat.arg) & 3) as f32;
                if going && c.k > 0.34 {
                    // the other hand has it now, and pulls
                    let way = pulled(s, c.die(s.i() as i64));
                    let limb = if s.arm() { l.arm } else { l.leg };
                    h.at[i] = Some(back.transform_point3(j.at(HAND[2]).transform_point3(WRIST + Vec3::NEG_Y * PALM) + way * limb * 0.48));
                } else if shut >= 1.0 || shut > late + 0.50 {
                    h.at[i] = Some(back.transform_point3(j.pivot(HOLD[i][2]) - Vec3::X * s.side() * 6.0));
                }
            }
            h.shake = match c.beat.what { TURN => 0.35, SLIP => 0.6 * hump(c.k), PULL => 0.5 * c.over(0.3, 0.55, 0.62, 0.8), _ => 0.0 };
            Some(Grip { at: here, held: h })
        }
        1 => {
            let b = c.beat;
            if !matches!(b.what, PULL | SHOW | LAY) || b.what == PULL && !c.done() || b.what == LAY && c.done() {
                return None;
            }
            // (between the fingers, turned to them as it was when they took it)
            let g = grasp(c, &Cargo { has: 63, ..l }, seat(b.arg));
            let m = j.at(HAND[2]);
            let q = Quat::from_mat3a(&m.matrix3).normalize();
            Some(Grip::new(place(m.transform_point3(WRIST + Vec3::NEG_Y * PALM), (q * g.wrist.inverse() * g.lie).normalize())))
        }
        _ => None,
    }
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let Some(l) = c.load else { return };
    let s = seat(c.beat.arg);
    let root = neck(&l) + l.socket(s);
    match c.beat.what {
        TURN => {
            let bite = 0.6 + 0.4 * (c.t * 11.0).sin();
            out.push(Fx { what: Stuff::Sparks, at: root + Vec3::NEG_Z * 2.0, way: Vec3::new(s.side() * 26.0, 22.0, -44.0), much: bite, hue: 0xFFC060 });
            out.push(Fx { what: Stuff::Glow, at: root + Vec3::NEG_Z * 5.0, way: Vec3::X * 110.0, much: 0.6 * bite, hue: 0xFFB060 });
        }
        SLIP if c.k < 0.3 => out.push(Fx { what: Stuff::Sparks, at: root + Vec3::NEG_Z * 2.0, way: Vec3::new(s.side() * 60.0, -10.0, -50.0), much: 1.6, hue: 0xFFE0A0 }),
        PULL if c.done() && c.k < c.beat.when + 0.22 => {
            let k = 1.0 - (c.k - c.beat.when) / 0.22;
            out.push(Fx { what: Stuff::Arc, at: root, way: j.pivot(HAND[2]) - root, much: k, hue: 0x9AD0FF });
            out.push(Fx { what: Stuff::Shards, at: root, way: pulled(s, 0.5) * 50.0, much: k, hue: 0x9A9488 });
            out.push(Fx { what: Stuff::Glow, at: root + Vec3::NEG_Z * 4.0, way: Vec3::X * 140.0, much: k, hue: 0xA8D8FF });
        }
        SPREAD if c.k > 0.75 => for q in LR {
            out.push(Fx { what: Stuff::Steam, at: Vec3::new(q * 47.0, 118.0, 8.0), way: Vec3::new(q * 22.0, 10.0, -16.0), much: 1.0 - (c.k - 0.75) * 4.0, hue: 0xE0E0E0 });
        },
        _ => {}
    }
    // what is open runs
    for s in Seat::LIMBS.into_iter().filter(|s| !l.has(*s)) {
        out.push(Fx { what: Stuff::Drip, at: neck(&l) + l.socket(s), way: Vec3::NEG_Y * 20.0, much: 0.35, hue: 0x1A1210 });
    }
    let eye = j.pivot(STALK[2]);
    out.push(Fx { what: Stuff::Glow, at: eye, way: Vec3::X * 90.0, much: 0.45, hue: 0xFFE8C8 });
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.06, "servo", 0.5), Heard(0.44, "clamp", 0.7), Heard(0.60, "servo", 0.5)],
        CLOSE => &[Heard(0.36, "clamp", 0.5), Heard(0.52, "clamp", 0.5), Heard(0.68, "clamp", 0.5), Heard(0.84, "clamp", 0.5)],
        SPREAD => &[Heard(0.05, "hydraulic", 0.7), Heard(0.60, "strain", 0.6)],
        LOOK => &[Heard(0.05, "servo", 0.4), Heard(0.6, "aperture", 0.4)],
        FETCH => &[Heard(0.05, "servo", 0.5)],
        TURN => &[Heard(0.04, "driver", 0.8), Heard(0.5, "driver", 0.7)],
        SLIP => &[Heard(0.02, "screech", 0.7)],
        PULL => &[Heard(0.30, "strain", 0.7), Heard(0.60, "tear", 0.9), Heard(0.62, "arc_snap", 0.6)],
        SHOW => &[Heard(0.05, "servo", 0.4)],
        LAY => &[Heard(0.05, "servo", 0.4), Heard(0.80, "drop_in", 0.6)],
        LET => &[Heard(0.05, "clamp", 0.6), Heard(0.30, "servo", 0.5), Heard(0.82, "clamp", 0.6)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::SPREAD,
    draw: frame,
    calls: "the spread",
    says: "It holds them by the wrists and the ankles, and takes off one after another.",
    ways: &[
        Way { calls: "take apart", says: "Arms and legs, one after another, in whatever order it likes. The rest goes on.", plan: all_of_it },
        Way { calls: "only the arms", says: "They keep their legs. There are reasons to want that.", plan: the_arms },
        Way { calls: "slowly", says: "The same, and it takes its time, and lets them see. Nothing is gained by it.", plan: slowly },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("winch", 0.35)),
    places: 0,
    ports: &[Port { at: [0.0, 90.0, -42.0], way: [0.0, 0.0, 1.0] }, Port { at: [-30.0, 29.0, -42.0], way: [-1.0, 0.0, 0.0] }, Port { at: [0.0, 90.0, -42.0], way: [0.0, 0.0, -1.0] }],
    solid: &[[-56.0, 0.0, 6.0, 56.0, 150.0, 46.0], [-56.0, 0.0, -34.0, 56.0, 5.0, 6.0]],
}];
