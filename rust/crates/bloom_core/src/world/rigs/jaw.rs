//! Where they are broken: a mouth, seen from above, and it is not quick.
//!
//! Two plates of ribbed steel as high as a door. One of them stands, and is made of bars; the other hangs on a shaft that is not quite in the middle of
//! itself, and every time that goes round there is a bite. It takes a deal of strength, more than there is, and so it is saved up: two wheels, taller than a
//! person, are run up until the needle is at the mark. Then it bites, and has no breath left, and has to fetch it again. That is what the pauses are.
//! Nobody has thought of a way to do it without them.
//!
//! It sits over that with a chest full of leather and one arm. (There was another. The plate over the shoulder is bolted down.) The arm is not needed for the
//! work. It sets them straight, and puts their hands on the two grips on the lip, for then they go in as they should; and if one of them slips off it puts it
//! back. There is a window in the front of it, as high as a face. It likes to look in there too, and then it looks round at whoever is standing beside it.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const RUN: u8 = 1;
const GLANCE: u8 = 2;
const DROP: u8 = 3;
const SET: u8 = 4;
const BITE: u8 = 5;
const REST: u8 = 6;
const HELP: u8 = 7;
const WAIT: u8 = 8;
const PRESS: u8 = 9;
const PEER: u8 = 10;
const STALL: u8 = 11;
const LAST: u8 = 12;
const CHEW: u8 = 13;
const TONGUE: u8 = 14;
const WIPE: u8 = 15;
const SEVER: u8 = 16;
const LIFT: u8 = 17;
const LEG: u8 = 18;

// ---- the joints
const SWING: u8 = 1;
const SHAFT: u8 = 2;
const WHEEL: [u8; 2] = [3, 4];
const PULLEY: [u8; 2] = [5, 6];
const TOGGLE: u8 = 7;
const SPRING: u8 = 8;
const BOOT: u8 = 9;
const LUNG: [u8; 2] = [10, 11];
const LICK: u8 = 12;
const TIP: u8 = 13;
const ARM: [u8; 3] = [14, 15, 16];
const FINGER: [[u8; 2]; 3] = [[17, 18], [19, 20], [21, 22]];
const THUMB: [u8; 2] = [23, 24];
const STALK: [u8; 3] = [25, 26, 27];
const LID: u8 = 28;
const NEEDLE: u8 = 29;
const ROLL: u8 = 30;
const DRIVE: u8 = 31;
const RUBS: u8 = 32;
const PUSH: [u8; 2] = [33, 34];
const LAMP: [u8; 2] = [35, 36];
const TUBES: [u8; 2] = [37, 38];
const FLAP: [u8; 2] = [40, 50];
const CURTAIN: u8 = 60;

/// The lip; where the plates come together under it; and where one has gone as far as there is anything of one to be seen.
const LIP: f32 = 75.0;
const NIP: f32 = 32.0;
const GONE: f32 = 33.0;
/// The shaft with the wheels on it, and the one at the top of the plate that swings, which is so far out of its own middle.
const AXLE: Vec3 = Vec3::new(0.0, 40.0, 29.0);
const CRANK: Vec3 = Vec3::new(0.0, 104.0, 37.0);
const THROW: f32 = 4.5;
/// Where they hang when they are brought.
const HUNG: Vec3 = Vec3::new(0.0, 140.0, 0.0);
/// Where a wrist is that has hold of one of the grips on the lip: on the one side, and the same on the other.
const GRIP: Vec3 = Vec3::new(9.2, 77.8, -11.6);
/// The shoulder it still has, the elbow and the wrist, as they are drawn; and where the stalk begins that it looks with.
const SHOULDER: Vec3 = Vec3::new(41.0, 163.0, 28.0);
const ELBOW: Vec3 = Vec3::new(61.0, 130.0, 60.0);
const WRIST: Vec3 = Vec3::new(50.0, 96.0, 27.0);
const POST: Vec3 = Vec3::new(-40.0, 78.0, -27.0);
/// So many flaps to a lip, and so broad.
const FLAPS: usize = 8;
const FLAP_W: f32 = 7.7;

/// How far to the front the face of the plate that stands is, so high up; and of the one that swings, as it is drawn: half way between open and shut.
fn stands(y: f32) -> f32 {
    -3.0 - (y - NIP) * 0.256
}
fn swings(y: f32) -> f32 {
    0.5 + (y - NIP) * 0.326
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    seat_of_it(m, &k);
    front(m, &k, on);
    lips(m, &k);
    plate(m, &k);
    wheels(m, &k);
    chest(m, &k, on);
    tongue(m, &k);
    arm(m, &k);
    eye(m, &k, on);
    left_there(m, on);
}

/// What it sits on, and the cheeks that hold both shafts.
fn seat_of_it(m: &mut M, k: &Skin) {
    m.b(0.0, 0.0, 6.0, 64.0, 2.2, 104.0, if k.tier == 0 { "rust_plate" } else { "scorched" });
    for q in LR {
        // two girders, and at the front end of each a foot
        m.b(q * 40.0, 0.0, 6.0, 14.0, 2.6, 114.0, "steel_dark");
        m.b(q * 40.0, 2.6, 6.0, 5.0, 5.4, 112.0, k.joint);
        m.b(q * 40.0, 8.0, 6.0, 14.0, 2.4, 114.0, k.joint);
        for z in [-30.0f32, 0.0, 34.0] {
            m.b(q * 40.0, 2.6, z, 12.0, 5.4, 1.6, k.joint);
        }
        for (i, a) in [-0.42f32, 0.0, 0.42].into_iter().enumerate() {
            let (n, c) = a.sin_cos();
            let at = |d: f32, y: f32| [q * 40.0 + n * d, y, -45.0 - c * d];
            m.horn(&[at(-3.0, 8.0), at(6.0, 10.0), at(12.0, 6.8), at(17.0, 0.4)], &[4.6, 3.9, 2.8, 0.4], 6, k.bone, k.tint.scale(1.0 - 0.03 * i as f32));
        }
        // ---- a cheek: low in front, where they are let in over it, and high behind
        let x = q * 35.4;
        m.taper([x, 9.0, 8.0], [x, 74.0, 6.0], [6.0, 62.0], [6.0, 49.0], 0.0, k.plate, k.coat);
        m.taper([x, 73.0, 30.6], [x, 106.0, 37.0], [6.6, 27.0], [6.6, 21.0], 0.0, k.plate, k.coat);
        for z in [-15.0f32, -4.0] {
            m.taper([q * 38.8, 12.0, z - 2.0], [q * 38.8, 70.0, z], [2.6, 3.6], [2.0, 3.0], 0.0, k.joint, W);
        }
        m.horn(&[[q * 32.2, LIP - 1.6, -17.0], [q * 32.2, LIP - 1.6, 14.0]], &[2.4], 6, "brushed", OILED);
        // (what turns in it turns in this)
        for (c, r, out) in [(AXLE, 10.0, 46.0), (CRANK, 9.0, 45.0)] {
            m.round([q * 31.6, c.y, c.z], [q * 40.4, c.y, c.z], r + 1.6, r, 10, k.joint, W);
            m.round([q * 40.0, c.y, c.z], [q * out, c.y, c.z], r * 0.72, r * 0.62, 8, k.bone, k.tint);
        }
        // a thigh, from the one shaft to the other, and what lies along it
        m.bone([q * 41.0, 47.0, 30.0], [q * 41.0, 96.5, 36.2], 4.6, k.bone, k.tint);
        m.horn(&[[q * 40.0, 34.0, 25.0], [q * 41.4, 24.0, 6.0], [q * 40.4, 12.0, -18.0]], &[4.6, 2.8, 4.4], 6, k.bone, k.tint.scale(0.95));
        let run = [[q * 40.0, 10.0, 51.0], [q * 43.0, 34.0, 50.0], [q * 42.0, 62.0, 47.0], [q * 41.0, 88.0, 49.0], [q * 35.0, 114.0, 48.0]];
        m.horn(&run, &[2.0], 5, "bio_conduit", W);
        for a in &run[1..4] {
            m.round([a[0], a[1] - 1.4, a[2]], [a[0], a[1] + 1.4, a[2]], 2.9, 2.9, 7, k.joint, W);
        }
    }
    for z in [-38.0f32, 50.0] {
        m.b(0.0, 2.2, z, 68.0, 7.0, 7.0, k.joint);
    }
}

/// The front of it: a jawbone, and another over it, ribs; behind them the plate that stands; and the window.
fn front(m: &mut M, k: &Skin, on: bool) {
    // ---- two bones with a gap between them. What comes out, comes out there
    for q in LR {
        m.horn(&[[q * 37.6, 52.0, 9.0], [q * 38.6, 35.0, -4.0], [q * 36.0, 22.0, -20.0], [q * 27.0, 15.4, -35.0], [q * 13.0, 11.6, -45.0], [0.0, 10.4, -48.0]], &[5.2, 7.0, 8.0, 7.6, 6.8, 6.4], 8, k.bone, k.tint);
        m.horn(&[[q * 36.6, 47.0, -4.0], [q * 34.0, 41.6, -20.0], [q * 24.6, 37.0, -32.6], [q * 12.0, 34.4, -39.6], [0.0, 33.6, -42.0]], &[4.6, 5.4, 5.8, 5.4, 5.2], 7, k.bone, k.tint.scale(1.04));
        // (what is left of the teeth. They were for show)
        for (i, (x, z, l)) in [(18.6f32, -42.0f32, 6.4f32), (24.0, -37.6, 7.4), (29.4, -31.0, 6.0)].into_iter().enumerate() {
            let brass = q > 0.0 && i == 1;
            m.taper([q * x, 18.0 + i as f32 * 1.2, z], [q * (x - 0.6), 18.0 + i as f32 * 1.2 + l, z + 0.6], [4.6, 4.2], [2.8, 2.4], 0.0, if brass { "brass" } else { k.bone }, if brass { W } else { IVORY });
            if q < 0.0 || i != 2 {
                m.taper([q * (x + 2.6), 34.0 + i as f32 * 1.4, z + 4.6], [q * (x + 2.2), 34.0 + i as f32 * 1.4 - l, z + 4.0], [4.4, 4.0], [2.4, 2.2], 0.0, k.bone, IVORY.scale(0.94));
            }
        }
        m.b(q * 25.0, 10.0, -23.0, 21.0, 34.0, 4.0, "cast_black");
        // ---- ribs, from the breastbone round to the cheek
        for i in 0..4 {
            let y = 46.0 + i as f32 * 7.4;
            m.horn(&[[q * 8.6, y + 1.0, -38.0], [q * 14.0, y + 1.9, -38.6], [q * 22.0, y + 1.0, -35.6], [q * 30.0, y - 1.2, -28.6], [q * 35.6, y - 3.6, -18.0], [q * 37.2, y - 5.0, -8.0]], &[2.2, 2.6, 2.4, 2.2, 2.0, 1.6], 6, k.bone, k.tint.scale(0.90 + 0.04 * i as f32));
        }
        // ---- the plate that stands: bars, with a finger's breadth between them, and worn to a ridge where they work
        for i in 0..4 {
            let x = q * (10.4 + 6.4 * i as f32);
            m.taper([x, 28.0, stands(28.0) - 7.6], [x, LIP - 1.4, stands(LIP) - 6.6], [3.6, 7.4], [3.6, 6.0], 0.0, "cast_black", W);
            ridge(m, x, |y| stands(y) - 2.8, 28.0, 54.0, LIP - 1.4);
        }
        ridge(m, q * 3.4, |y| stands(y) - 2.8, 28.0, 41.0, 44.0);
        m.horn(&[[q * 13.0, 37.0, -32.0], [q * 18.0, 50.0, -31.0], [q * 16.0, 62.0, -29.0], [q * 25.0, 72.0, -23.0]], &[1.6], 5, k.hose, RUB);
        // ---- what it breathes out through
        m.horn(&[[q * 38.0, 66.0, -10.0], [q * 38.5, 71.0, -21.0], [q * 34.0, 73.6, -29.0], [q * 30.0, 74.0, -34.0]], &[2.6, 2.9, 3.1, 3.6], 7, k.hose, RUB);
        m.round([q * 30.6, 74.0, -33.0], [q * 29.4, 74.0, -35.4], 4.0, 3.4, 8, k.joint, W);
        m.round([q * 29.7, 74.0, -34.9], [q * 29.2, 74.0, -35.8], 2.2, 2.2, 7, "asphalt", hx(0x201A18));
    }
    m.b(0.0, 29.0, -15.0, 34.0, 16.0, 5.0, "cast_black");
    // ---- the window. The glass lies against the bars, and is as thick as a hand is broad
    let (lo, hi) = (46.0, 71.0);
    for q in LR {
        m.horn(&[[q * 9.6, lo - 9.0, -40.0], [q * 9.5, lo - 4.0, -39.4], [q * 9.2, lo + 7.0, -38.0], [q * 9.1, hi - 6.0, -36.4], [q * 9.2, hi + 1.0, -35.2]], &[3.6, 3.1, 2.2, 2.3, 3.0], 6, k.bone, k.tint.scale(1.05));
        let (a, b) = (pane(lo) - 1.0, pane(hi) - 1.0);
        m.taper([q * 8.0, lo - 1.0, (a - 38.0) * 0.5], [q * 8.0, hi, (b - 35.0) * 0.5], [0.8, a + 38.0], [0.8, b + 35.0], 0.0, "cast_black", W);
        // (tubes let into each side of it, for whoever wants to see. What is lit of them can go out: then it is drawn in)
        let tubes = [(48.0f32, -26.0f32), (59.0, -28.5)];
        for (y, z) in tubes {
            m.b(q * 7.9, y, z, 0.8, 9.0, 1.6, "glass_dark");
        }
        m.joint(TUBES[(q > 0.0) as usize], [q * 8.8, 58.0, -27.2], |m| for (y, z) in tubes {
            if on {
                m.glow(q * 7.8, y - 0.1, z, 0.9, 9.2, 1.8, "lamp_tube", if k.kuro { hx(0xB8F0FF) } else { hx(0xD8F0D0) });
            }
        });
    }
    m.taper([0.0, lo - 3.6, -41.0], [0.0, lo - 1.6, -10.0], [18.0, 4.0], [16.0, 3.0], 0.0, k.joint, W);
    m.horn(&[[-9.6, hi - 0.4, -35.4], [-5.4, hi + 3.0, -36.4], [0.0, hi + 4.2, -37.0], [5.4, hi + 3.0, -36.4], [9.6, hi - 0.4, -35.4]], &[2.0, 2.4, 2.6, 2.4, 2.0], 6, k.bone, k.tint.scale(1.05));
    m.b(0.0, hi, -27.0, 18.0, 2.4, 18.0, "cast_black");
    m.taper([0.0, lo - 1.0, pane(lo - 1.0) - 1.6], [0.0, hi + 0.4, pane(hi) - 1.6], [14.6, 2.6], [14.6, 2.6], 0.0, "glass", hx(0x64766A));
    // (a fan, that keeps it from steaming up; and a rag, for the outside)
    m.round([0.0, hi + 2.2, -27.0], [0.0, hi + 4.4, -27.0], 5.4, 4.8, 10, k.joint, W);
    m.round([0.0, hi + 4.2, -27.0], [0.0, hi + 4.9, -27.0], 3.9, 3.9, 10, "bio_grate", W);
    m.horn(&[[5.0, hi + 3.2, -27.0], [12.0, hi + 3.0, -26.0], [18.0, hi + 1.0, -22.0]], &[1.3], 5, k.hose, RUB);
    m.taper([-14.8, 71.8, -41.7], [-14.4, 73.2, -37.0], [5.2, 0.8], [4.6, 0.8], 0.0, "cloth", hx(0x8AA0B4));
    m.taper([-15.4, 61.8, -42.4], [-14.8, 72.0, -41.7], [6.0, 0.5], [5.2, 0.8], 0.0, "cloth", hx(0x7C94AA));
    // (from the inside, where nobody can reach to polish it)
    for (i, (x, y, l)) in [(-2.9f32, 49.0f32, 3.6f32), (-2.3, 49.5, 4.4), (-1.6, 49.2, 3.9), (3.4, 47.0, 2.6)].into_iter().enumerate() {
        m.bar([x, y - l * 0.5, pane(y) + 0.1], [x + 0.35 - 0.1 * i as f32, y + l * 0.5, pane(y + l) + 0.1], 0.14, "brushed", hx(0xC8D0C8));
    }
    // ---- what it has in it, for whoever works it. Something has been painted on the rim, at the mark
    let g = Vec3::new(23.0, 60.0, -41.4);
    m.horn(&[[22.0, 60.0, -33.0], [g.x, g.y, g.z + 1.0]], &[2.6, 2.0], 6, k.joint, W);
    dial(m, g, 6.2);
}
/// Where the glass is, so high up: a little behind the ridges of the plate that stands.
fn pane(y: f32) -> f32 {
    stands(y) - 2.4
}
/// How far the needle has to go round before it can bite, from straight up.
const MARK: f32 = 74.0;
/// The dial that goes by, and the needle on a joint of its own, straight up. The mark has been painted on the rim by hand, and painted over, further round.
fn dial(m: &mut M, o: Vec3, r: f32) {
    m.round([o.x, o.y, o.z + 2.4], [o.x, o.y, o.z - 0.8], r * 1.16, r * 1.06, 14, "brass", OILED);
    m.round([o.x, o.y, o.z - 0.6], [o.x, o.y, o.z - 1.0], r * 0.94, r * 0.94, 14, "paper", hx(0xE8DCC0));
    let at = |a: f32, d: f32, z: f32| { let (s, c) = a.to_radians().sin_cos(); [o.x - s * d * r, o.y + c * d * r, o.z - z] };
    for i in 0..9 {
        let a = -100.0 + i as f32 * 25.0;
        m.bar(at(a, 0.70, 1.1), at(a, 0.88, 1.1), if i % 2 == 0 { 0.5 } else { 0.3 }, "asphalt", hx(0x302824));
    }
    m.bar(at(MARK, 0.82, 1.2), at(MARK, 1.18, 1.0), 1.3, "plaster_white", hx(0xC02A1C));
    m.bar(at(MARK - 26.0, 0.92, 1.1), at(MARK - 26.0, 1.16, 0.9), 0.9, "plaster_white", hx(0x7A4034));
    m.joint(NEEDLE, [o.x, o.y, o.z - 1.6], |m| {
        m.taper([o.x, o.y - r * 0.26, o.z - 1.6], [o.x, o.y + r * 0.80, o.z - 1.6], [1.0, 0.4], [0.35, 0.3], 0.0, "asphalt", hx(0x241C1A));
        m.round([o.x, o.y, o.z - 1.2], [o.x, o.y, o.z - 2.1], 1.0, 0.8, 7, "brass", W);
    });
}

/// A ridge along a plate, between two heights: bright as far up as it has been at work, and as it was cast above that.
fn ridge(m: &mut M, x: f32, z: impl Fn(f32) -> f32, lo: f32, worn: f32, hi: f32) {
    let at = |y: f32| [x, y, z(y)];
    m.taper(at(lo), at(worn), [3.9, 3.9], [4.1, 4.1], 45.0, "brushed", hx(0xD4CCC0));
    m.taper(at(worn), at(hi), [4.1, 4.1], [4.3, 4.3], 45.0, "cast_iron", OILED);
}

/// The lip, what turns on it, the two grips; and the flaps, that close over whatever has gone in.
fn lips(m: &mut M, k: &Skin) {
    m.horn(&[[-34.0, 71.4, -17.0], [-20.0, 71.8, -20.0], [0.0, 72.0, -21.0], [20.0, 71.8, -20.0], [34.0, 71.4, -17.0]], &[3.6], 7, k.joint, W);
    m.joint(ROLL, [0.0, 73.8, -15.6], |m| {
        m.round([-29.0, 73.8, -15.6], [29.0, 73.8, -15.6], 2.3, 2.3, 8, "rubber", hx(0x504C4A));
        for x in [-22.0f32, -9.5, 9.5, 22.0] {
            m.round([x - 1.2, 73.8, -15.6], [x + 1.2, 73.8, -15.6], 2.5, 2.5, 8, "brushed", OILED);
        }
    });
    for q in LR {
        m.round([q * 29.0, 73.8, -15.6], [q * 33.0, 73.8, -15.6], 1.2, 2.4, 7, "steel_dark", W);
        // the grips. Somebody has put new leather round them
        let x = |d: f32| q * d;
        m.horn(&[[x(5.6), 72.6, -19.6], [x(5.8), 77.4, -18.2], [x(6.8), 78.5, -16.7], [x(12.2), 78.5, -16.7], [x(13.2), 77.4, -18.2], [x(13.4), 72.6, -19.6]], &[0.95], 6, "brushed", W);
        m.horn(&[[x(7.0), 78.5, -16.7], [x(12.0), 78.5, -16.7]], &[1.5], 7, "leather", if q > 0.0 { W } else { hx(0xB8A898) });
    }
    // the ones in front, on the lip; those behind are on the plate and go with it
    for i in 0..FLAPS {
        flap(m, FLAP[0] + i as u8, Vec3::new(lies(i), LIP - 1.6, -13.4), -1.0, 15.0);
    }
}
/// Where across the mouth one of the flaps is.
fn lies(i: usize) -> f32 {
    (i as f32 - (FLAPS as f32 - 1.0) * 0.5) * FLAP_W
}
/// One of them: thick at the root and thin at the edge, and it has been cut back a little where it was torn. Drawn lying flat, `side` of the mouth.
fn flap(m: &mut M, id: u8, at: Vec3, side: f32, long: f32) {
    let c = hx([0x6A6460, 0x58534F, 0x78706A][id as usize % 3]);
    let cut = [0.0, 1.6, 0.4, 0.0, 2.4, 0.8, 0.0, 1.2][id as usize % 8];
    m.joint(id, at.into(), |m| {
        let p = |d: f32, y: f32| [at.x, at.y + y, at.z - side * d];
        m.round([at.x - FLAP_W * 0.46, at.y, at.z], [at.x + FLAP_W * 0.46, at.y, at.z], 1.1, 1.1, 6, "steel_dark", W);
        m.taper(p(0.0, 0.0), p(long * 0.55, 0.3), [FLAP_W * 0.95, 1.9], [FLAP_W * 0.95, 1.3], 0.0, "strips", c);
        m.taper(p(long * 0.54, 0.3), p(long - cut - 1.6, -0.4), [FLAP_W * 0.95, 1.3], [FLAP_W * 0.84, 0.9], 0.0, "strips", c.scale(1.25));
        m.taper(p(long - cut - 1.8, -0.4), p(long - cut, -0.7), [FLAP_W * 0.84, 1.0], [FLAP_W * 0.74, 0.5], 0.0, "rubber", hx(0x8A8078));
    });
}

/// The plate that swings, with everything behind it that pushes: the shaft it hangs on, a strut to the foot of it, and a spring that pulls it back.
fn plate(m: &mut M, k: &Skin) {
    m.joint(SHAFT, CRANK.into(), |m| {
        let [_, y, z] = CRANK.to_array();
        m.round([-66.0, y, z], [66.0, y, z], 3.4, 3.4, 8, "brushed", W);
        for q in LR {
            // (out of its own middle by so much: that is all there is to it)
            m.round([q * 29.6, y, z + THROW], [q * 31.4, y, z + THROW], 8.0, 8.0, 10, "brushed", OILED);
            m.bolts([q * 31.4, y, z + THROW + 5.0], [q * 31.4, y, z + THROW + 5.0], 1, 2.2, [q, 0.0, 0.0]);
        }
    });
    m.joint(SWING, CRANK.into(), |m| {
        let [_, y, z] = CRANK.to_array();
        m.round([-28.6, y, z], [28.6, y, z], 9.4, 9.4, 12, k.bone, k.tint);
        for x in [-28.0f32, -9.0, 9.0, 28.0] {
            m.round([x - 1.3, y, z], [x + 1.3, y, z], 10.8, 10.8, 12, k.joint, W);
        }
        // the back of it, and two keels like a shoulder blade
        let back = |y: f32, d: f32| [0.0, y - d * 0.310, swings(y) + d * 0.951];
        m.taper(back(29.0, 7.4), back(97.0, 7.4), [60.0, 7.0], [60.0, 8.4], 0.0, "cast_black", W);
        for q in LR {
            m.taper([q * 15.0, 98.0, z + 1.0], [q * 12.0, 30.0, 15.0], [5.0, 18.0], [5.0, 8.0], 0.0, k.bone, k.tint.scale(0.93));
            m.taper([q * 27.6, 97.0, z - 4.0], [q * 27.0, 30.0, 11.0], [4.4, 12.0], [4.4, 7.0], 0.0, k.bone, k.tint.scale(0.9));
        }
        m.round([-13.0, 33.0, 16.0], [13.0, 33.0, 16.0], 3.6, 3.6, 8, k.joint, W);
        // the face of it
        for i in 0..9 {
            ridge(m, (i as f32 - 4.0) * 6.5, |y| swings(y) + 2.8, 28.4, 54.0, 95.0);
        }
        m.bolts([-22.8, 91.0, swings(91.0) + 3.6], [22.8, 91.0, swings(91.0) + 3.6], 8, 1.7, [0.0, 0.28, -0.96]);
        for i in 0..FLAPS {
            flap(m, FLAP[1] + i as u8, Vec3::new(lies(i), LIP - 1.4, swings(LIP) + 0.2), 1.0, 17.0);
        }
    });
    // ---- a strut from the wall to the foot of it. It is meant to go before anything else does, and has a spare
    m.joint(TOGGLE, [0.0, 14.0, 42.0], |m| {
        m.taper([0.0, 14.0, 42.0], [0.0, 32.0, 19.6], [24.0, 5.0], [24.0, 4.0], 0.0, k.plate, k.coat);
        m.round([-12.6, 14.0, 42.0], [12.6, 14.0, 42.0], 3.2, 3.2, 8, k.joint, W);
    });
    m.b(0.0, 2.2, 45.0, 30.0, 14.0, 10.0, k.joint);
    m.r(20.0, 19.0, 52.5, 24.0, 5.0, 28.0, [68.0, 0.0, 0.0], k.plate, k.coat.scale(0.9));
    m.joint(SPRING, [0.0, 24.0, 52.0], |m| {
        for x in [-19.0f32, 19.0] {
            m.horn(&[[x, 24.0, 52.0], [x, 30.0, 16.0]], &[1.2], 6, "brushed", W);
            coil(m, [x, 24.6, 48.0], [x, 27.6, 30.0], 3.4, 5, 0.8);
            m.round([x, 24.4, 49.6], [x, 24.6, 48.0], 4.2, 4.2, 8, k.joint, W);
            m.round([x, 27.6, 30.0], [x, 27.9, 28.4], 4.2, 4.2, 8, k.joint, W);
        }
    });
    m.b(0.0, 14.0, 54.0, 46.0, 14.0, 5.0, k.joint);
}
/// A spring: a wire that goes round and round from one place to another.
fn coil(m: &mut M, a: [f32; 3], b: [f32; 3], r: f32, turns: usize, wire: f32) {
    let (a, b) = (Vec3::from(a), Vec3::from(b));
    let w = (b - a).normalize_or(Vec3::Y);
    let x = w.any_orthonormal_vector();
    let z = x.cross(w);
    let n = turns * 5;
    let pts: Vec<[f32; 3]> = (0..=n).map(|i| { let (s, c) = (i as f32 / 5.0 * std::f32::consts::TAU).sin_cos(); (a.lerp(b, i as f32 / n as f32) + (x * c + z * s) * r).to_array() }).collect();
    m.horn(&pts, &[wire], 4, "steel", OILED);
}

/// The wheels, what turns them, and the belts from them up to the shaft that bites.
fn wheels(m: &mut M, k: &Skin) {
    const R: f32 = 38.0;
    let l = (CRANK - AXLE).length();
    m.round([-66.0, AXLE.y, AXLE.z], [66.0, AXLE.y, AXLE.z], 3.0, 3.0, 8, "steel_dark", W);
    for (i, q) in LR.into_iter().enumerate() {
        let o = Vec3::new(q * 52.0, AXLE.y, AXLE.z);
        let at = |x: f32, a: f32, r: f32| { let (s, c) = a.to_radians().sin_cos(); [o.x + x, o.y + c * r, o.z + s * r] };
        m.joint(WHEEL[i], o.into(), |m| {
            m.lathe(o.into(), [1.0, 0.0, 0.0], &[[R, -5.0], [R, 5.0], [R * 0.93, 5.4], [R * 0.79, 4.4], [R * 0.76, 0.0], [R * 0.79, -4.4], [R * 0.93, -5.4], [R, -5.0]], 20, k.plate, k.coat);
            m.lathe(o.into(), [1.0, 0.0, 0.0], &[[R + 0.3, -3.2], [R + 0.3, 3.2]], 20, "brushed", OILED);
            m.round([o.x - 6.4, o.y, o.z], [o.x + 6.4, o.y, o.z], 8.0, 8.0, 10, k.joint, W);
            for n in 0..6 {
                let a = n as f32 * 60.0;
                m.horn(&[at(0.0, a, 6.0), at(0.0, a + 9.0, 14.0), at(0.0, a + 8.0, 22.0), at(0.0, a, R * 0.79)], &[3.9, 2.8, 2.5, 3.6], 6, k.bone, k.tint);
            }
            // (one side of it is heavier than the other, and somebody has marked where it is to stop)
            for n in 0..4 {
                let a = 72.0 + n as f32 * 12.0;
                m.taper(at(0.0, a, R * 0.56), at(0.0, a, R * 0.80), [10.4, 6.6], [10.4, 7.0], 0.0, k.joint, W);
            }
            for x in LR {
                m.taper(at(x * 5.0, 0.0, R * 0.80), at(x * 5.3, 0.0, R * 0.99), [0.7, 1.8], [0.7, 2.6], 0.0, "plaster_white", hx(0xD8C8A0));
            }
            // the small one on the same shaft, with the belt on it
            m.round([o.x + q * 7.6, o.y, o.z], [o.x + q * 13.2, o.y, o.z], 9.6, 9.6, 12, "cast_iron", W);
            for n in 0..3 {
                let a = 40.0 + n as f32 * 120.0;
                m.taper(at(q * 13.4, a, 2.0), at(q * 13.4, a, 8.4), [1.0, 2.6], [1.0, 2.0], 0.0, "steel_dark", W);
            }
        });
        let u = Vec3::new(q * 62.4, CRANK.y, CRANK.z);
        m.joint(PULLEY[i], u.into(), |m| {
            m.round([u.x - 2.8, u.y, u.z], [u.x + 2.8, u.y, u.z], 9.6, 9.6, 12, "cast_iron", W);
            for n in 0..3 {
                let a = (40.0 + n as f32 * 120.0f32).to_radians();
                m.taper([u.x + q * 3.0, u.y + a.cos() * 3.6, u.z + a.sin() * 3.6], [u.x + q * 3.0, u.y + a.cos() * 8.6, u.z + a.sin() * 8.6], [1.0, 2.6], [1.0, 2.0], 0.0, "steel_dark", W);
            }
        });
        // ---- the belt: once round both
        let along = (CRANK - AXLE) / l;
        let out = Vec3::new(0.0, -along.z, along.y);
        let mut pts: Vec<Vec3> = vec![];
        for n in 0..=6 {
            let (s, c) = (n as f32 / 6.0 * std::f32::consts::PI).sin_cos();
            pts.push(AXLE + (out * c - along * s) * 10.2);
        }
        for n in 0..=6 {
            let (s, c) = (n as f32 / 6.0 * std::f32::consts::PI).sin_cos();
            pts.push(CRANK + (-out * c + along * s) * 10.2);
        }
        for n in 0..pts.len() {
            let (a, b) = (pts[n], pts[(n + 1) % pts.len()]);
            let x = q * 62.4;
            m.taper([x, a.y, a.z], [x, b.y, b.z], [4.4, 1.1], [4.4, 1.1], 0.0, "leather", hx(0x9A8272));
        }
        // a guard over the front of the wheel, for the sake of whoever walks past
        for x in [46.0f32, 58.0] {
            let bar: Vec<[f32; 3]> = (0..=6).map(|n| { let a = (196.0 + n as f32 * 17.0f32).to_radians(); [q * x, AXLE.y + a.cos() * 41.6, AXLE.z + a.sin() * 41.6] }).collect();
            m.horn(&bar, &[1.0], 5, if q > 0.0 { "hazard" } else { "rust_plate" }, W);
        }
        for n in [0.0f32, 2.0, 4.0, 6.0] {
            let a = (196.0 + n * 17.0).to_radians();
            let (y, z) = (AXLE.y + a.cos() * 41.6, AXLE.z + a.sin() * 41.6);
            m.bar([q * 46.0, y, z], [q * 58.0, y, z], 1.2, "steel_dark", W);
        }
        m.bar([q * 46.0, AXLE.y + 298.0f32.to_radians().cos() * 41.6, AXLE.z + 298.0f32.to_radians().sin() * 41.6], [q * 37.0, 56.0, -10.0], 1.6, "steel_dark", W);
        m.bar([q * 46.0, AXLE.y + 230.0f32.to_radians().cos() * 41.6, AXLE.z + 230.0f32.to_radians().sin() * 41.6], [q * 42.0, 9.0, -4.0], 1.6, "steel_dark", W);
    }
    // ---- what runs them up: a motor on an arm, with a wheel of rubber on it, that is let down on the rim and burns a little every time
    let (a, b) = (Vec3::new(-43.0, 104.0, 52.0), Vec3::new(-52.0, 81.4, 48.6));
    m.horn(&[[-36.0, 108.0, 50.0], [-45.0, 104.0, 52.0]], &[4.0, 4.6], 8, k.joint, W);
    m.joint(DRIVE, a.into(), |m| {
        m.round([-47.0, a.y, a.z], [-40.0, a.y, a.z], 3.4, 3.4, 8, k.joint, W);
        m.taper([-43.6, 104.0, 52.0], [-43.6, 83.0, 49.0], [4.0, 7.0], [4.0, 6.0], 0.0, k.plate, k.coat);
        m.round([-46.0, b.y, b.z], [-34.6, b.y, b.z], 5.6, 5.0, 10, k.joint, W);
        for x in [-44.0f32, -41.6, -39.2, -36.8] {
            m.round([x - 0.4, b.y, b.z], [x + 0.4, b.y, b.z], 6.5, 6.5, 10, "fin_steel", W);
        }
        m.hose([-35.0, b.y + 2.0, b.z], [-36.0, 112.0, 53.0], 6.0, 1.1, "cable_red", W);
        m.joint(RUBS, b.into(), |m| {
            m.round([-56.0, b.y, b.z], [-48.0, b.y, b.z], 6.0, 6.0, 12, "rubber", hx(0x3A3634));
            m.round([-57.0, b.y, b.z], [-46.0, b.y, b.z], 2.0, 2.0, 7, "brushed", W);
            for n in 0..3 {
                let a = (n as f32 * 120.0f32).to_radians();
                m.bolts([-56.0, b.y + a.cos() * 3.8, b.z + a.sin() * 3.8], [-56.0, b.y + a.cos() * 3.8, b.z + a.sin() * 3.8], 1, 1.3, [-1.0, 0.0, 0.0]);
            }
        });
    });
    m.ram(PUSH[0], PUSH[1], [-42.0, 120.0, 56.0], [-43.6, 94.0, 53.8], 1.9, k.joint, W);
    m.horn(&[[-34.0, 122.0, 52.0], [-44.0, 120.0, 56.0]], &[2.4, 2.8], 6, k.bone, k.tint);
}

/// What it breathes with, and what holds up the rail.
fn chest(m: &mut M, k: &Skin, on: bool) {
    m.spine([0.0, 12.0, 53.4], [0.0, 186.0, 50.0], 15, 7.4, [0.0, 0.0, 1.0], 0.0, k.bone, k.tint);
    m.bar([0.0, 8.0, 54.6], [0.0, 188.0, 51.0], 1.6, "steel_dark", W);
    m.taper([0.0, 2.0, 56.0], [0.0, 16.0, 55.0], [30.0, 14.0], [13.0, 10.0], 0.0, k.plate, k.coat);
    for i in 0..5 {
        let y = 128.0 + i as f32 * 9.4;
        let (w, d) = ([25.0, 30.0, 33.0, 33.0, 29.0][i], [36.0, 42.0, 45.0, 45.0, 40.0][i]);
        m.rib([0.0, y + 4.0, 55.0], w, d, 10.0 - i as f32, 2.3, 58.0, k.bone, k.tint.scale(0.92 + 0.025 * i as f32));
    }
    for q in LR {
        // up from the cheeks, on the outside of the ribs, and over the rail with it
        m.horn(&[[q * 36.4, 106.0, 40.0], [q * 36.6, 114.0, 39.6], [q * 37.6, 130.0, 38.0], [q * 38.0, 148.0, 36.6], [q * 38.0, 160.0, 35.6]], &[6.0, 5.0, 3.4, 3.8, 5.6], 7, k.bone, k.tint);
        m.taper([q * 40.4, 118.0, 33.0], [q * 40.6, 150.0, 31.0], [3.0, 10.0], [3.0, 7.0], 0.0, k.plate, k.coat);
        m.horn(&[[0.0, 176.0, 50.0], [q * 16.0, 180.0, 46.0], [q * 31.0, 175.0, 37.0], [q * 39.0, 165.0, 30.0]], &[4.6, 4.2, 4.8, 5.4], 8, k.bone, k.tint);
        m.horn(&[[q * 34.0, 170.0, 36.0], [q * 36.0, 184.0, 26.0], [q * 35.0, 192.0, 10.0], [q * 33.0, 193.4, -6.0], [q * 30.0, 188.0, -21.0], [q * 27.0, 178.0, -31.0]], &[4.8, 4.0, 3.2, 2.8, 2.3, 1.5], 7, k.bone, k.tint);
        m.taper([q * 35.0, 192.0, 0.0], [q * 35.0, 185.4, 0.0], [4.0, 7.0], [3.0, 5.0], 0.0, "steel_dark", W);
        m.joint(LAMP[(q > 0.0) as usize], [q * 27.0, 177.0, -31.0], |m| {
            m.horn(&[[q * 27.0, 178.0, -31.0], [q * 27.0, 168.0, -31.0]], &[0.5], 4, "steel_dark", W);
            m.lathe([q * 27.0, 160.0, -31.0], [0.0, 1.0, 0.0], &[[7.0, 0.6], [7.0, 0.0], [4.6, 5.0], [1.6, 8.6], [0.4, 9.0]], 9, k.plate, k.coat);
            m.lathe([q * 27.0, 160.0, -31.0], [0.0, 1.0, 0.0], &[[4.4, 4.6], [6.8, 0.1]], 9, "brushed", hx(0xF0E8D8));
            if on { m.glow(q * 27.0, 160.4, -31.0, 3.4, 3.4, 3.4, "lamp_warm", if k.kuro { hx(0xC0F0FF) } else { hx(0xFFC890) }) } else { m.b(q * 27.0, 160.4, -31.0, 3.4, 3.4, 3.4, "glass_dark") }
        });
        // ---- a lung. It is leather, with hoops in it, and it is patched
        let at = [q * 13.4, 128.0, 41.0];
        m.joint(LUNG[(q > 0.0) as usize], [at[0], 150.0, at[2]], |m| {
            m.lathe(at, [0.0, 1.0, 0.0], &[[0.6, 0.0], [6.0, 1.6], [8.0, 5.0], [7.0, 7.4], [9.6, 11.0], [8.4, 13.6], [10.6, 18.0], [9.2, 20.6], [10.8, 25.0], [9.0, 27.6], [9.8, 31.4], [7.6, 34.0], [7.4, 37.0], [4.0, 40.0], [0.6, 40.6]], 9, "leather", if q > 0.0 { hx(0xA87868) } else { hx(0x987060) });
            for (y, r) in [(7.4f32, 7.5f32), (13.6, 8.9), (20.6, 9.7), (27.6, 9.5), (34.0, 8.1)] {
                m.lathe([at[0], at[1] + y, at[2]], [0.0, 1.0, 0.0], &[[r, -0.7], [r + 0.5, 0.0], [r, 0.7]], 9, "steel_dark", W);
            }
            if q > 0.0 {
                m.r(at[0] + 3.0, at[1] + 17.0, at[2] - 10.6, 6.0, 5.0, 0.8, [0.0, -14.0, 8.0], "leather", hx(0xD0A080));
            }
        });
        // what comes and goes from it: down to the throat, and round to the front
        m.horn(&[[q * 13.0, 130.0, 41.0], [q * 10.6, 124.6, 41.6], [q * 5.6, 123.6, 41.4], [q * 2.0, 128.0, 40.6], [0.0, 134.0, 40.0]], &[2.4], 6, k.hose, RUB);
        m.horn(&[[q * 14.0, 166.0, 42.0], [q * 17.0, 171.0, 45.0], [q * 25.0, 170.0, 47.6], [q * 31.0, 160.0, 48.0], [q * 36.0, 140.0, 47.6], [q * 40.0, 118.0, 47.0], [q * 43.4, 98.0, 42.0], [q * 44.4, 84.0, 30.0], [q * 43.0, 74.0, 14.0], [q * 41.0, 68.0, 1.0], [q * 38.2, 66.0, -10.0]], &[2.2], 6, k.hose, RUB);
        for (a, b) in [([36.0f32, 140.0f32, 47.6f32], [37.8f32, 138.6f32, 37.0f32]), ([40.0, 118.0, 47.0], [37.0, 116.6, 39.0])] {
            m.round([q * a[0], a[1] - 1.2, a[2]], [q * a[0], a[1] + 1.2, a[2]], 2.9, 2.9, 7, k.joint, W);
            m.bar([q * a[0], a[1], a[2]], [q * b[0], b[1], b[2]], 1.6, "steel_dark", W);
        }
    }
    // ---- the throat: a boot of rubber round the rod that works them, from the shaft that bites. The one goes with the other
    m.round([0.0, 142.0, 39.0], [0.0, 133.0, 39.0], 4.4, 5.6, 9, k.joint, W);
    m.horn(&[[0.0, 140.0, 40.0], [0.0, 142.0, 52.0]], &[3.0], 6, k.joint, W);
    m.joint(BOOT, [0.0, 134.0, 38.0], |m| {
        let mut line = vec![[4.6, 0.0]];
        for i in 0..5 {
            line.push([6.6 - 0.2 * i as f32, -2.0 - i as f32 * 4.0]);
            line.push([4.4, -4.0 - i as f32 * 4.0]);
        }
        line.reverse();
        m.lathe([0.0, 134.0, 38.0], [0.0, 1.0, 0.0], &line, 9, "rubber", hx(0x5C5654));
        m.round([0.0, 134.0, 38.0], [0.0, 112.0, 38.0], 2.2, 2.2, 6, "brushed", W);
    });
    // ---- there was another arm here
    let [x, y, z] = [-SHOULDER.x, SHOULDER.y, SHOULDER.z];
    m.round([x + 6.0, y, z], [x - 3.0, y, z], 6.4, 5.8, 9, k.joint, W);
    m.round([x - 2.8, y, z], [x - 4.4, y, z], 6.6, 6.2, 9, "rust_plate", W);
    for n in 0..6 {
        let a = (n as f32 * 60.0f32).to_radians();
        m.bolts([x - 4.4, y + a.cos() * 4.6, z + a.sin() * 4.6], [x - 4.4, y + a.cos() * 4.6, z + a.sin() * 4.6], 1, 1.4, [-1.0, 0.0, 0.0]);
    }
    for (i, l) in [15.0f32, 24.0, 10.0].into_iter().enumerate() {
        let d = i as f32 * 2.4 - 2.4;
        m.horn(&[[x - 3.0, y - 4.4, z + d], [x - 5.4, y - 6.4, z + d], [x - 5.4, y - 7.0 - l * 0.5, z + d * 1.3], [x - 4.6, y - 7.0 - l, z + d * 1.5]], &[1.1, 1.0, 0.9, 0.9], 5, ["cable_red", "cable_black", "windpipe"][i], W);
        m.b(x - 5.4, y - 8.2, z + d, 2.2, 1.4, 2.2, "steel_dark");
        m.b(x - 5.4, y - 7.7 - l * 0.5, z + d * 1.3, 2.1, 1.4, 2.1, "steel_dark");
        m.b(x - 4.6, y - 8.6 - l, z + d * 1.5, 1.7, 2.2, 1.7, "plaster_yellow");
    }
}

/// Where what is left comes out.
fn tongue(m: &mut M, k: &Skin) {
    let bright = hx(0xD8D0C8);
    m.joint(LICK, [0.0, 16.0, -20.0], |m| {
        let y = |z: f32| 18.0 + (z + 42.0) * 0.05;
        for (a, b, w, v) in [(2.0f32, -16.0f32, 20.0f32, 23.0f32), (-15.0, -32.0, 23.0, 24.0), (-31.0, -47.0, 24.0, 23.0)] {
            m.taper([0.0, y(a) - 1.2, a], [0.0, y(b) - 1.2, b], [w, 2.4], [v, 2.4], 0.0, "brushed", bright);
        }
        for q in LR {
            m.horn(&[[q * 10.0, y(2.0) + 0.4, 2.0], [q * 11.6, y(-16.0) + 0.8, -16.0], [q * 12.0, y(-32.0) + 0.8, -32.0], [q * 11.4, y(-47.0) + 0.6, -47.0]], &[1.5], 6, "brushed", bright.scale(0.9));
            m.b(q * 6.0, 13.0, -20.0, 2.0, 4.0, 44.0, "steel_dark");
        }
        for z in [-10.0f32, -24.0, -38.0] {
            m.taper([-0.6, y(z) + 0.1, z], [-0.6, y(z - 11.0) + 0.1, z - 11.0], [1.4, 0.5], [0.8, 0.5], 0.0, "steel_dark", W);
        }
        m.joint(TIP, [0.0, y(-46.0) - 1.0, -46.0], |m| {
            m.taper([0.0, y(-46.0) - 1.1, -46.0], [0.0, y(-46.0) - 1.4, -52.0], [23.0, 2.2], [18.0, 1.8], 0.0, "brushed", bright);
            m.taper([0.0, y(-46.0) - 1.4, -51.8], [0.0, y(-46.0) - 2.0, -56.0], [18.0, 1.8], [8.0, 1.0], 0.0, "brushed", bright);
        });
    });
    for q in LR {
        m.b(q * 13.6, 9.0, -20.0, 3.0, 5.0, 40.0, k.joint);
    }
    // (and what hangs in front of it)
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 5.4;
        m.joint(CURTAIN + i as u8, [x, 25.0, -44.4], |m| {
            m.taper([x, 25.4, -44.4], [x, 11.0 + (i % 2) as f32 * 1.3, -44.0], [5.2, 1.0], [5.0, 0.7], 0.0, "strips", hx([0x7A6E66, 0x685E58, 0x8A7C72][i % 3]));
        });
    }
}

/// The arm it still has. The hand hangs as it is drawn: the fingers down, the inside of it to the front, and the thumb towards the middle of the machine.
fn arm(m: &mut M, k: &Skin) {
    m.round([34.0, SHOULDER.y, SHOULDER.z], [SHOULDER.x - 3.0, SHOULDER.y, SHOULDER.z], 6.4, 6.0, 9, k.joint, W);
    m.limbed(ARM, [SHOULDER.into(), ELBOW.into(), WRIST.into()], 4.4, k, |m| {
        let [x, y, z] = WRIST.to_array();
        m.taper([x, y - 0.6, z + 0.4], [x, y - 9.4, z + 0.4], [5.0, 3.0], [8.6, 2.6], 0.0, k.plate, k.coat);
        m.taper([x, y - 1.8, z - 1.4], [x, y - 9.0, z - 1.3], [4.4, 1.3], [7.8, 1.3], 0.0, "leather", hx(0xC8A890));
        for (i, [a, b]) in FINGER.into_iter().enumerate() {
            let x = x + (i as f32 - 1.0) * 3.0;
            let long = [6.0, 6.8, 6.2][i];
            let (y0, y1) = (y - 9.6, y - 9.6 - long);
            m.joint(a, [x, y0, z], |m| {
                m.round([x - 1.35, y0, z], [x + 1.35, y0, z], 1.5, 1.5, 7, "brushed", OILED);
                m.horn(&[[x, y0, z + 0.1], [x, (y0 + y1) * 0.5, z + 0.3], [x, y1, z]], &[1.25, 0.95, 1.1], 6, k.bone, k.tint);
                m.taper([x, y0 - 1.6, z - 0.8], [x, y1 + 0.8, z - 0.8], [2.0, 0.9], [1.8, 0.9], 0.0, "leather", hx(0xC8A890));
                m.joint(b, [x, y1, z], |m| {
                    m.round([x - 1.15, y1, z], [x + 1.15, y1, z], 1.25, 1.25, 7, "brushed", OILED);
                    m.horn(&[[x, y1, z + 0.1], [x, y1 - 3.2, z + 0.2], [x, y1 - 6.0, z - 0.3], [x, y1 - 6.8, z - 0.5]], &[1.05, 0.9, 0.75, 0.35], 6, k.bone, k.tint);
                    m.taper([x, y1 - 1.6, z - 0.7], [x, y1 - 6.0, z - 1.0], [1.8, 0.9], [1.4, 0.8], 0.0, "leather", hx(0xD8B8A0));
                });
            });
        }
        let (a, b, c) = ([x - 3.4, y - 3.6, z - 0.4], [x - 6.8, y - 8.4, z - 1.2], [x - 7.4, y - 13.8, z - 2.0]);
        m.joint(THUMB[0], a, |m| {
            m.round([a[0] - 0.8, a[1] - 0.6, a[2] - 1.4], [a[0] + 0.8, a[1] + 0.6, a[2] + 1.4], 1.7, 1.7, 7, "brushed", OILED);
            m.horn(&[a, b], &[1.4, 1.15], 6, k.bone, k.tint);
            m.joint(THUMB[1], b, |m| {
                m.round([b[0], b[1], b[2] - 1.2], [b[0], b[1], b[2] + 1.2], 1.25, 1.25, 7, "brushed", OILED);
                m.horn(&[b, c, [c[0] + 0.2, c[1] - 1.0, c[2] - 0.2]], &[1.1, 0.85, 0.4], 6, k.bone, k.tint);
                m.taper([b[0] + 0.5, b[1] - 1.0, b[2] - 0.6], [c[0] + 0.5, c[1], c[2] - 0.5], [1.5, 1.4], [1.2, 1.2], 0.0, "leather", hx(0xD8B8A0));
            });
        });
    });
}

/// What it looks with: a long skull on a stalk, and where the nose would be a slit, and behind that a light. It looks to the front as it is drawn.
fn eye(m: &mut M, k: &Skin, on: bool) {
    let (a, b, c) = (POST.to_array(), [-45.0, 101.0, -38.0], [-33.0, 122.0, -45.0]);
    m.horn(&[[-38.0, 56.0, -17.0], [-41.6, 66.0, -24.0], [a[0], a[1] - 1.0, a[2]]], &[3.4, 2.8, 3.4], 6, k.bone, k.tint);
    m.joint(STALK[0], a, |m| {
        m.horn(&[[a[0] - 3.4, a[1], a[2]], [a[0] + 3.4, a[1], a[2]]], &[3.0], 8, k.joint, W);
        m.spine(a, b, 6, 2.9, [-0.6, 0.2, 0.4], 1.6, k.bone, k.tint);
        m.joint(STALK[1], b, |m| {
            m.horn(&[[b[0] - 2.4, b[1], b[2]], [b[0] + 2.4, b[1], b[2]]], &[2.2], 8, k.joint, W);
            m.spine(b, c, 6, 2.4, [-0.4, 0.4, 0.4], 1.4, k.bone, k.tint);
            m.joint(STALK[2], c, |m| {
                let [x, y, z] = c;
                m.round([x - 2.2, y, z], [x + 2.2, y, z], 2.3, 2.3, 8, k.joint, W);
                m.taper([x, y + 0.6, z + 6.0], [x, y + 1.8, z - 2.4], [4.2, 4.6], [7.6, 9.0], 0.0, k.bone, k.tint);
                m.taper([x, y + 1.8, z - 2.2], [x, y + 0.6, z - 10.4], [7.6, 9.0], [5.4, 7.6], 0.0, k.plate, k.coat);
                // a brow, that comes down over it on both sides
                m.horn(&[[x - 4.6, y - 0.4, z - 5.0], [x - 4.2, y + 4.0, z - 9.0], [x - 2.0, y + 6.4, z - 12.8], [x, y + 6.8, z - 13.8], [x + 2.0, y + 6.4, z - 12.8], [x + 4.2, y + 4.0, z - 9.0], [x + 4.6, y - 0.4, z - 5.0]], &[0.6, 1.2, 1.4, 1.5, 1.4, 1.2, 0.6], 6, k.bone, k.tint.scale(1.05));
                m.taper([x, y + 6.4, z + 2.0], [x, y + 7.6, z - 13.0], [2.6, 1.6], [1.2, 1.2], 0.0, k.bone, k.tint);
                for q in LR {
                    // and two that come forward from under it, and nearly meet
                    m.horn(&[[x + q * 3.6, y - 1.0, z + 1.0], [x + q * 4.6, y - 2.6, z - 5.6], [x + q * 3.4, y - 5.0, z - 12.0], [x + q * 1.1, y - 6.2, z - 15.4]], &[1.2, 1.3, 1.0, 0.3], 6, k.bone, k.tint.scale(0.94));
                    m.horn(&[[x + q * 1.4, y - 3.0, z + 5.0], [x + q * 1.8, y - 5.0, z - 2.0], [x + q * 1.2, y - 3.6, z - 9.6]], &[0.6], 5, "cable_red", W);
                }
                m.b(x, y - 3.0, z - 10.6, 4.4, 7.4, 0.5, "cast_black");
                if on { m.glow(x, y - 2.6, z - 11.1, 1.3, 6.4, 0.5, "lamp_white", if k.kuro { hx(0xD0F6FF) } else { hx(0xFFF0D0) }) } else { m.b(x, y - 2.6, z - 11.1, 1.3, 6.4, 0.5, "glass_dark") }
                // (the lid is up under the brow until it is wanted)
                m.joint(LID, [x, y + 7.4, z - 11.0], |m| m.taper([x, y + 11.0, z - 11.4], [x, y + 3.9, z - 11.9], [4.4, 0.6], [4.8, 0.7], 0.0, "bio_plate", W));
            });
        });
    });
}

/// Whatever somebody has hung on it, screwed to it or put down there.
fn left_there(m: &mut M, on: bool) {
    // whoever minds it keeps the plates with the numbers on, and screws them to the bone. Here and there one has come off again
    for n in 0..11 {
        let x = -3.0 - n as f32 * 2.5;
        let (z, y) = (-46.6 + (x * x) * 0.0142, 31.0 + x.abs() * 0.18 + if n % 2 == 0 { 0.0 } else { 2.6 });
        if n != 4 {
            m.r(x, y, z, 2.2, 1.5, 0.6, [-10.0, x * -1.5, (n % 3) as f32 * 5.0 - 5.0], if n < 2 { "brass" } else { "brushed" }, if n < 2 { W } else { IVORY.scale(0.8) });
        }
    }
    // a slate, for how many bites. They bet on it
    m.r(47.0, 52.0, -16.0, 1.0, 13.0, 11.0, [0.0, -20.0, 0.0], "dark_planks", W);
    let q = turned(0.0, -20.0, 0.0);
    let at = |x: f32, y: f32, z: f32| (Vec3::new(47.0, 52.0, -16.0) + q * Vec3::new(x, y, z)).to_array();
    m.decal([at(0.6, 5.6, -4.6), at(0.6, -5.6, -4.6), at(0.6, -5.6, 4.6), at(0.6, 5.6, 4.6)], "tally", W);
    m.bar(at(0.0, 6.0, 0.0), [40.0, 66.0, -12.0], 0.5, "steel_dark", W);
    // somewhere to sit, that folds down
    m.b(47.0, 26.0, -28.0, 12.0, 1.6, 12.0, "leather");
    m.b(47.0, 24.6, -28.0, 12.6, 1.4, 12.6, "steel_dark");
    m.bar([42.0, 24.6, -32.0], [38.0, 13.0, -26.0], 1.1, "steel_dark", W);
    m.bar([42.0, 24.6, -23.0], [38.0, 13.0, -20.0], 1.1, "steel_dark", W);
    m.b(40.0, 23.0, -28.0, 3.0, 3.4, 12.0, "steel_dark");
    m.drum(50.0, 27.6, -31.0, 1.6, 4.0, "coffee", "ceramic", hx(0xB8C0C0));
    if on {
        m.quick(Motion::Fall { by: 20.0, every: 4.3, at: 0.4 }, [6.0, 24.0, -47.0], |m| m.t(6.0, 24.0, -47.0, 0.5, 1.2, 0.5, "asphalt", hx(0x3A2A20)));
    }
}

// ---------------------------------------------------------------------------------------- what it does

/// So far down a thing falls before the plates have it: by the feet, or by whatever there is of it that is broad enough. The end of the neck, or the middle.
fn caught(l: &Cargo) -> f32 {
    let at = |broad: f32| NIP + (broad - 8.0).max(0.0) * 1.72;
    match l.sort {
        Sort::Body if l.has(Seat::LegL) || l.has(Seat::LegR) => at(6.0 + 0.72 * l.half.z) + l.long(),
        Sort::Body => at(l.half.z * 2.0) + l.drop(),
        // (it comes to lie askew, with its face to the glass)
        Sort::Head => 47.0,
        _ => at(l.half.x.min(l.half.z) * 2.0) + l.half.y,
    }
}
/// From there it goes down in fifteen steps, and a bite is one of them, or two, or three.
fn depth(l: &Cargo, level: f32) -> f32 {
    let from = caught(l);
    from + (GONE - from) * level / 15.0
}
/// The step on which the hips of whoever it is are between the plates: that is as far as they go who are to keep the rest.
fn hips(l: &Cargo) -> u8 {
    ((caught(l) - NIP - 5.0 - l.hip[1]) / (caught(l) - GONE) * 15.0).round().clamp(2.0, 13.0) as u8
}
/// Is there somebody who takes hold of what there is to take hold of?
fn clings(l: &Cargo) -> bool {
    l.sort == Sort::Body && l.soul && l.awake && (l.has(Seat::ArmL) || l.has(Seat::ArmR))
}
/// All the way down, bite by bite: from which step to which.
fn way_down(l: &Cargo, r: &mut Rng) -> Vec<(u8, u8)> {
    let n = ((caught(l) - GONE) / 7.0).round() as i32 + r.int(-1, 1);
    let n = n.clamp(if l.sort == Sort::Body { 3 } else { 2 }, 9);
    let mut at = vec![0];
    for i in 1..n {
        let (lo, hi) = (at[i as usize - 1] + 1, 15 - (n - i));
        at.push(((15.0 * i as f32 / n as f32 + r.range(-0.8, 0.8)).round() as i32).clamp(lo, hi));
    }
    at.push(15);
    at.windows(2).map(|w| (w[0] as u8, w[1] as u8)).collect()
}

/// It has been at it for years, and nobody has told it to hurry. `slow` is how much of that is for its own sake.
fn breaking(l: &Cargo, r: &mut Rng, slow: f32) -> Vec<Beat> {
    if matches!(l.sort, Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let on = l.soul && l.awake;
    let long = (if on { 1.0 } else { 0.72 }) * (1.0 + 0.45 * slow);
    let mut v = vec![Beat::of(RUN, r.below(3) as u8, r.range(3.0, 4.2) * (0.6 + 0.4 * long))];
    if on && r.chance(0.65 + 0.35 * slow) {
        v.push(Beat::of(GLANCE, r.below(3) as u8, r.range(1.8, 3.2) * long));
    }
    v.push(Beat::of(DROP, (r.below(4) as u8) << 4, r.range(1.7, 2.3)));
    if clings(l) {
        v.push(Beat::of(SET, (r.below(3) as u8) << 4, r.range(2.8, 3.8) * long));
    }
    let bites = way_down(l, r);
    let (mut helped, mut pressed) = (0, false);
    for (i, (a, b)) in bites.iter().copied().enumerate() {
        let (from, to) = (depth(l, a as f32), depth(l, b as f32));
        if i + 1 == bites.len() {
            v.push(Beat::of(LAST, a << 4 | l.soul as u8, r.range(2.8, 3.8) * long).does(Does::Shreds).at(CRACK));
            break;
        }
        // now and then there is something in it that will not go
        if r.chance(0.15) {
            v.push(Beat::of(STALL, a, r.range(1.7, 2.4)));
            v.push(Beat::of(REST, (r.below(3) as u8) << 4 | a, r.range(1.8, 2.6) * long));
        }
        // the bite that takes them under. It lays its hand on them for that
        let crown = if l.has(Seat::Head) { l.head[0] } else { 0.0 };
        if l.sort == Sort::Body && !pressed && to + crown < LIP + 2.0 && from + crown > LIP - 4.0 && r.chance(if on { 0.9 } else { 0.35 }) {
            pressed = true;
            v.push(Beat::of(PRESS, a << 4 | b, r.range(3.6, 4.6) * long).does(Does::Bites).at(LAID + (1.0 - LAID) * CRACK));
        } else {
            v.push(Beat::of(BITE, a << 4 | b, r.range(2.1, 2.9) * long).does(Does::Bites).at(CRACK));
        }
        // ---- and then it has to rest
        let window = to > 37.0 && to < 63.0 && (l.sort == Sort::Head || l.sort == Sort::Body && l.has(Seat::Head));
        if clings(l) && helped < 2 && to > lets_go(l) + 1.5 && (to + crown < 97.0 || l.has(Seat::ArmR) && l.shoulder[0] < 11.0) && r.chance(0.55 + 0.2 * slow) {
            helped += 1;
            // (round somebody who stands as high as that it does not reach)
            let q = if !l.has(Seat::ArmL) || to + crown > 97.0 { 1 } else if !l.has(Seat::ArmR) { 0 } else { r.below(2) as u8 };
            v.push(Beat::of(HELP, q << 4 | b, r.range(4.2, 5.4) * (0.7 + 0.3 * long)));
        } else if on && window && r.chance(0.6 + 0.3 * slow) {
            v.push(Beat::of(PEER, (r.below(3) as u8) << 4 | b, r.range(3.8, 5.2) * long));
        } else {
            v.push(Beat::of(REST, (r.below(3) as u8) << 4 | b, r.range(1.7, 2.8) * long));
        }
        if on && r.chance(0.22 + 0.5 * slow) {
            v.push(Beat::of(WAIT, (r.below(3) as u8) << 4 | b, r.range(1.2, 2.4) * long));
        }
    }
    // (by then nobody can tell from what is left whether there was somebody in it, and it matters to it)
    let who = l.soul as u8;
    v.push(Beat::of(CHEW, (r.below(3) as u8) << 1 | who, r.range(2.0, 2.8)));
    v.push(Beat::of(TONGUE, (r.below(2) as u8) << 1 | who, r.range(3.0, 3.8)).does(Does::Gives(0, 1)).at(0.72));
    v.push(Beat::of(WIPE, (r.below(2) as u8) << 1 | who, r.range(3.4, 4.4)));
    v
}
fn all_of_it(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    breaking(l, r, 0.0)
}
fn slowly(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    breaking(l, r, 1.0)
}
/// As far as the hips; and then they are lifted out, and the legs come after, one by one, by the other way.
fn the_legs(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let legs: Vec<Seat> = l.limbs().filter(|s| !s.arm()).collect();
    if l.sort != Sort::Body || legs.is_empty() {
        return vec![];
    }
    let on = l.soul && l.awake;
    let (h, long) = (hips(l), if on { 1.0 } else { 0.75 });
    let mut v = vec![Beat::of(RUN, r.below(3) as u8, r.range(3.0, 4.0) * long)];
    if on && r.chance(0.6) {
        v.push(Beat::of(GLANCE, r.below(3) as u8, r.range(1.6, 2.6)));
    }
    v.push(Beat::of(DROP, (r.below(4) as u8) << 4, r.range(1.7, 2.2)));
    if clings(l) {
        v.push(Beat::of(SET, (r.below(3) as u8) << 4, r.range(2.8, 3.6)));
    }
    let half = (h as i32 / 2 + r.int(-1, 1)).clamp(1, h as i32 - 1) as u8;
    v.push(Beat::of(BITE, half, r.range(2.2, 2.8)).does(Does::Bites).at(CRACK));
    v.push(Beat::of(REST, (r.below(3) as u8) << 4 | half, r.range(1.8, 2.8) * long));
    v.push(Beat::of(BITE, half << 4 | h, r.range(2.2, 2.8)).does(Does::Bites).at(CRACK));
    v.push(Beat::of(REST, (r.below(3) as u8) << 4 | h, r.range(1.8, 2.8) * long));
    let mut order = legs;
    r.shuffle(&mut order);
    for s in &order {
        v.push(Beat::of(SEVER, s.i() as u8, r.range(1.5, 2.1)).does(Does::Takes(*s, leg_hand(*s))).at(CRACK));
    }
    if on && r.chance(0.5) {
        v.push(Beat::of(WAIT, 3 << 4 | h, r.range(1.4, 2.4)));
    }
    v.push(Beat::of(LIFT, h, r.range(5.8, 6.8) + l.lift() * 0.05).does(Does::Gives(0, 2)).at(0.72));
    for s in &order {
        v.push(Beat::of(LEG, s.i() as u8, r.range(2.4, 3.2)).does(Does::Gives(leg_hand(*s), 1)).at(0.72));
    }
    v.push(Beat::of(WIPE, r.below(2) as u8, r.range(3.2, 4.2)));
    v
}
fn leg_hand(s: Seat) -> u8 {
    if s == Seat::LegL { 1 } else { 2 }
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        RUN | WAIT => Touch::Waits,
        GLANCE | PEER => Touch::Looked,
        DROP => Touch::Taken,
        SET | HELP => Touch::Held,
        BITE | STALL => Touch::Bitten,
        PRESS | LAST => Touch::Pressed,
        REST => Touch::Waits,
        SEVER => Touch::Torn(seat(b.arg)),
        LEG => Touch::Shown(seat(b.arg)),
        LIFT => Touch::Carried,
        _ => Touch::Nothing,
    }
}
fn seat(i: u8) -> Seat {
    Seat::ALL[(i as usize).min(5)]
}

// ---------------------------------------------------------------------------------------- how it stands

/// At which moment of a bite whatever it is gives; and how much of the bite with its hand in it is gone before the plates begin to move.
const CRACK: f32 = 0.58;
const LAID: f32 = 0.30;
/// When the yoke lets go of them.
const LOOSE: f32 = 0.30;
/// How fast the wheels go when nobody needs them, when they have just bitten, and when they are ready to: degrees a second.
const SLOW: f32 = 14.0;
const TIRED: f32 = 120.0;
const FAST: f32 = 300.0;

/// How far through a bite it is, if this is one.
fn biting(c: &Cue) -> Option<f32> {
    match c.beat.what {
        BITE | LAST | SEVER => Some(c.k),
        PRESS => Some(((c.k - LAID) / (1.0 - LAID)).max(0.0)),
        _ => None,
    }
}
fn soft(k: f32, a: f32, b: f32) -> f32 {
    ease(((k - a) / (b - a)).clamp(0.0, 1.0))
}
/// How far round the shaft is that bites, degrees: at nought the mouth is open, and half way round it is shut. It goes until it meets with something, and works
/// itself further; and then that gives, all at once.
fn crank(c: &Cue) -> f32 {
    let judder = |a: f32, b: f32, k: f32| 2.2 * (c.since() * 37.0).sin() * soft(k, a, a + 0.1) * (1.0 - soft(k, b - 0.04, b));
    if let Some(k) = biting(c) {
        return 88.0 * soft(k, 0.02, 0.24) + 58.0 * soft(k, 0.18, CRACK) + 74.0 * soft(k, CRACK - 0.02, CRACK + 0.05) + 140.0 * soft(k, 0.66, 0.96) + judder(0.22, CRACK, k);
    }
    match c.beat.what {
        STALL => 88.0 * soft(c.k, 0.02, 0.22) + 36.0 * soft(c.k, 0.2, 0.55) - 124.0 * soft(c.k, 0.66, 0.96) + 1.4 * judder(0.24, 0.64, c.k),
        CHEW => 1080.0 * ease(c.k),
        IDLE => 30.0 * c.jam * (1.0 + 0.1 * c.sway(3.0, 0.0)) + 9.0 * hump(now_and_then(c, 31.0, 4.0, 0.2)),
        _ => 0.0,
    }
}
/// What it does now and then when it has nothing to do: how far through that it is; every so many seconds, for so long.
fn now_and_then(c: &Cue, every: f32, long: f32, late: f32) -> f32 {
    (((c.t / every + late).rem_euclid(1.0)) * every / long).min(1.0)
}
/// How much breath it has, 0..1. At one it can bite, and the needle is on the mark.
fn breath(c: &Cue) -> f32 {
    let k = c.k;
    if let Some(k) = biting(c) {
        return 1.0 - 0.92 * soft(k, 0.10, 0.64);
    }
    match c.beat.what {
        RUN => 0.14 + 0.86 * soft(k, 0.18, 0.95),
        GLANCE | DROP | SET | WAIT => 1.0 + 0.012 * c.sway(2.3, 0.0),
        REST | HELP | PEER => 0.08 + 0.92 * soft(k, 0.10, 0.95),
        STALL => 1.0 - 0.92 * soft(k, 0.10, 0.70),
        CHEW => 0.08 + 0.20 * soft(k, 0.0, 1.0) + 0.05 * hump((k * 3.0).fract()),
        LIFT => 0.08 + 0.30 * k,
        TONGUE | LEG => 0.28 + 0.1 * c.sway(0.4, 0.0),
        WIPE => 0.28 - 0.14 * soft(k, 0.0, 1.0),
        _ => 0.14 + 0.05 * c.sway(0.13, 0.0),
    }
}
/// How far round the wheels are, degrees. They are run up, and every bite costs them some of that, and they have it back before the next one. However long a
/// beat is, it ends where they would have been without it: so nobody sees where one ends and another begins.
fn wheels_at(c: &Cue) -> f32 {
    let at = |w: f32, t: f32| ((w as f64 * t as f64).rem_euclid(360.0)) as f32;
    let after = |what: u8| match what { IDLE | WIPE => SLOW, BITE | PRESS | STALL | SEVER | LAST => TIRED, _ => FAST };
    let place = |v: f32, t: f32| if v == SLOW { at(SLOW, t) } else { at(FAST, t) };
    if c.is(IDLE) {
        return at(SLOW, c.t);
    }
    let secs = c.beat.secs;
    let t = c.t - c.since();
    let (v0, v1) = (after(c.was.what), after(c.beat.what));
    let (a, b) = (place(v0, t), place(v1, t + secs));
    let about = secs * (v0 + v1) * 0.5;
    let far = about + (b - a - about + 180.0).rem_euclid(360.0) - 180.0;
    let k = c.k;
    a + far * k * k * (3.0 - 2.0 * k) + secs * (v0 * k * (1.0 - k) * (1.0 - k) - v1 * k * k * (1.0 - k))
}

/// How low the end of their neck is, or their middle, once it has them.
fn sunk(c: &Cue, l: &Cargo) -> f32 {
    let (a, b) = ((c.beat.arg >> 4) as f32, (c.beat.arg & 15) as f32);
    match c.beat.what {
        DROP => {
            // they fall as anything does
            let (from, to) = (HUNG.y + l.lift(), caught(l));
            let s = c.since() - LOOSE * c.beat.secs;
            let y = from - 157.0 * s.max(0.0).powi(2);
            if y > to { y } else { let s = s - ((from - to) / 157.0).sqrt(); to - 1.6 * (-7.0 * s).exp() * (s * 26.0).sin() }
        }
        LAST => depth(l, a + (15.0 - a) * soft(c.k, 0.06, CRACK - 0.03)),
        BITE | PRESS => {
            let k = biting(c).unwrap_or(1.0);
            // some of it goes with the plate, and the rest of it when that lets go
            depth(l, a + (b - a) * (0.34 * soft(k, 0.16, CRACK) + 0.66 * thud((k - 0.70) / 0.26)))
        }
        SEVER | LIFT => depth(l, hips(l) as f32),
        CHEW | TONGUE | LEG | WIPE => GONE,
        _ => depth(l, b),
    }
}
/// The same for whoever only looks on: it does not start when they slip.
fn sinks(c: &Cue, l: &Cargo) -> f32 {
    let (a, b) = ((c.beat.arg >> 4) as f32, (c.beat.arg & 15) as f32);
    match c.beat.what {
        DROP => HUNG.y + (caught(l) - HUNG.y) * c.from(0.20, 1.0),
        BITE | PRESS => depth(l, a + (b - a) * c.from(0.0, 1.0)),
        LAST => depth(l, a + (15.0 - a) * c.from(0.0, CRACK - 0.03)),
        IDLE | RUN | GLANCE => HUNG.y,
        _ => sunk(c, l),
    }
}
/// The same load with its legs on: what it goes by who does not want to start when they are gone.
fn before(c: &Cue, l: &Cargo) -> Cargo {
    if c.way == 2 { Cargo { has: l.has | 0b11_0000, ..*l } } else { *l }
}
/// Where they are, and how they are turned.
fn whom(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let up = HUNG + Vec3::Y * l.lift();
    let b = c.beat;
    // (nobody comes down quite straight, and whoever has hands is set straight then)
    let askew = turned(0.0, 26.0 * (c.die(11) - 0.5), 9.0 * (c.die(12) - 0.5)) * if l.sort == Sort::Head { turned(-6.0, 20.0 * (c.die(13) - 0.5), 15.0 * (c.die(14) - 0.5)) } else { Quat::IDENTITY };
    let stays = if clings(l) { 0.0 } else { 1.0 };
    let (y, off) = match b.what {
        IDLE | RUN | GLANCE => return (up, Quat::IDENTITY),
        DROP => (sunk(c, l), soft(c.k, LOOSE, 0.62)),
        SET => (sunk(c, l), 1.0 - (1.0 - stays) * c.from(0.42, 0.74)),
        LIFT => { let k = c.from(0.25, 0.68); (sunk(c, l) + (up.y - sunk(c, l)) * k, stays * (1.0 - k)) }
        LEG | WIPE if c.way == 2 => return (up, Quat::IDENTITY),
        _ => (sunk(c, l), stays),
    };
    // the plate leans on them, and they give way to the front
    let lean = if l.sort == Sort::Body { 1.6 * shut(c) } else { 0.8 * shut(c) };
    (Vec3::new(0.0, y, -lean), Quat::IDENTITY.slerp(askew, off))
}
/// 0 the mouth is open .. 1 it is shut.
fn shut(c: &Cue) -> f32 {
    0.5 - 0.5 * crank(c).to_radians().cos()
}
/// The place on the lip for that hand. (Whoever is broader than the grips are apart has to take hold of the lip beside them.)
fn grips(l: &Cargo, q: f32) -> Vec3 {
    Vec3::new(q * GRIP.x.max(l.shoulder[0].min(26.0)), GRIP.y, GRIP.z.min(-l.half.z - 2.5))
}
/// Below this they cannot reach it any more.
fn lets_go(l: &Cargo) -> f32 {
    let (far, g) = (l.arm * 0.96, grips(l, 1.0));
    g.y + l.shoulder[1] - (far * far - (g.x - l.shoulder[0]).powi(2) - g.z * g.z).max(0.0).sqrt()
}
/// Where one of their hands is when the end of their neck is so high up: on the grip, for as long as it reaches that; then on the edge of a flap; and then on the glass.
fn hangs_on(l: &Cargo, y: f32, q: f32) -> Vec3 {
    let root = Vec3::new(q * l.shoulder[0], y - l.shoulder[1], 0.0);
    let far = l.arm * 0.96;
    let grip = grips(l, q);
    let edge = Vec3::new(q * 7.0, LIP - 2.4, -4.0);
    // (beside the face; and when that has gone down past the sill they are still there)
    let up = (y + 1.6).max(47.4);
    let glass = Vec3::new(q * 5.4, up, pane(up) + 2.0);
    let least = |p: Vec3| p.y + l.shoulder[1] - (far * far - (p.x - root.x).powi(2) - p.z * p.z).max(0.0).sqrt();
    let on = |p: Vec3, over: f32| ease(((y - least(p)) / over).clamp(0.0, 1.0));
    let p = glass.lerp(edge, on(edge, 4.0)).lerp(grip, on(grip, 1.6));
    root + (p - root).clamp_length_max(far)
}
/// And in the middle of whatever is being done to them. Nothing, if that hand holds on to nothing.
fn hand_at(c: &Cue, l: &Cargo, i: usize) -> Option<Vec3> {
    let s = Seat::LIMBS[i];
    if !clings(l) || !l.has(s) || matches!(c.beat.what, IDLE | RUN | GLANCE | LEG | WIPE) {
        return None;
    }
    let q = s.side();
    let y = whom(c, l).0.y;
    let at = hangs_on(l, y, q);
    let limp = Vec3::new(q * (l.shoulder[0] + 2.4), y - l.shoulder[1] - l.arm * 0.93, -1.0);
    let mine = i as u8 == c.beat.arg >> 4;
    Some(match c.beat.what {
        // they have put them out before they know what for; and then they find the grips, one and then the other
        DROP if c.k < 0.62 => return None,
        DROP => limp.lerp(at + Vec3::new(q * 3.0, -5.0, 3.0), c.from(0.62, 1.0)),
        SET => {
            let late = 0.12 * (i as u8 ^ c.beat.arg >> 4 & 1) as f32;
            (at + Vec3::new(q * 3.0, -5.0, 3.0)).lerp(at, c.from(0.06 + late, 0.30 + late))
        }
        // one slips off. It is fetched back
        HELP if mine => {
            let slipped = at + Vec3::new(q * -0.6, -7.5, 3.6);
            let k = c.from(FOUND, PUT);
            at.lerp(slipped, thud(c.k / 0.13)).lerp(at, k) + Vec3::new(q * 1.0, 4.0, -2.0) * hump(k)
        }
        LIFT => at.lerp(limp, c.from(0.24, 0.42)),
        _ => at,
    })
}
/// The moments at which its fingers are round a wrist that has slipped, and at which that is back where it belongs.
const FOUND: f32 = 0.44;
const PUT: f32 = 0.66;

/// How broad they are and how deep, halves, so far over the end of their neck, or under it.
fn girth(l: &Cargo, h: f32) -> [f32; 2] {
    let on = |lo: f32, hi: f32, w: f32, d: f32| { let k = soft(h, lo - 1.5, lo + 1.5) * (1.0 - soft(h, hi - 1.5, hi + 1.5)); [w * k, d * k] };
    let most = |a: [f32; 2], b: [f32; 2]| [a[0].max(b[0]), a[1].max(b[1])];
    match l.sort {
        Sort::Head => on(0.0, l.head[0], l.head[1] * 0.55, l.head[1] * 0.55),
        Sort::Body => {
            let head = if l.has(Seat::Head) { on(0.0, l.head[0], l.head[1] * 0.5, l.head[1] * 0.5) } else { [0.0; 2] };
            let trunk = on(-l.hip[1] - 3.0, 0.0, l.shoulder[0] + 2.6, l.half.z);
            most(head, most(trunk, on(-l.drop(), -l.hip[1], l.hip[0] + 3.4, 3.8)))
        }
        _ => on(-l.half.y, l.half.y, l.half.x, l.half.z),
    }
}

/// What it does with its hand: where the wrist is, how that is turned against how it is drawn, how far each finger is bent at the root and in the middle, and the thumb.
struct Reach {
    at: Vec3,
    turn: Quat,
    bend: [f32; 2],
    thumb: f32,
    each: f32,
}
/// Which way the fingers point and which way the inside of the hand looks.
fn palm(fingers: Vec3, inside: Vec3) -> Quat {
    both(Vec3::NEG_Y, Vec3::NEG_Z, fingers, inside)
}
impl Reach {
    fn to(self, o: Reach, k: f32) -> Reach {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        Reach { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k), bend: [mix(self.bend[0], o.bend[0]), mix(self.bend[1], o.bend[1])], thumb: mix(self.thumb, o.thumb), each: mix(self.each, o.each) }
    }
    /// The wrist has to be there for that place on the hand to be here.
    fn with(place: Vec3, on: Vec3, turn: Quat, bend: [f32; 2], thumb: f32) -> Reach {
        Reach { at: on - turn * place, turn, bend, thumb, each: 0.0 }
    }
}
/// Between the tips of the fingers and the thumb; and the middle of the palm: from the wrist, as they are drawn.
const TIPS: Vec3 = Vec3::new(-2.6, -15.0, -3.4);
const HEEL: Vec3 = Vec3::new(0.0, -6.0, -2.4);

fn reach(c: &Cue, l: &Cargo) -> Reach {
    // when there is nothing to do it hangs at its side, and the wheel runs past under its fingers
    let idle = Reach { at: WRIST + Vec3::new(0.6 * c.sway(0.07, 0.1), 1.2 + 1.2 * c.sway(0.11, 0.0) + 5.0 * hump(now_and_then(c, 19.0, 3.0, 0.4)), 0.8 * c.sway(0.09, 0.4)), turn: Quat::from_rotation_x(0.10 * c.sway(0.08, 0.7)), bend: [9.0, 14.0], thumb: 6.0, each: 5.0 };
    // and when there is it is held ready, over the corner of the mouth
    let ready = || Reach { at: Vec3::new(39.0 + 1.2 * c.sway(0.21, 0.3), 111.0 + 1.6 * c.sway(0.17, 0.0), 2.0 + 1.4 * c.sway(0.13, 0.6)), turn: palm(Vec3::new(-0.55, -0.80, -0.22), Vec3::new(-0.60, 0.30, -0.70)), bend: [16.0 + 5.0 * c.sway(0.3, 0.0), 24.0], thumb: 8.0, each: 6.0 };
    let (whose, turn) = whom(c, l);
    let crown = whose + turn * Vec3::Y * (if l.has(Seat::Head) && l.sort == Sort::Body { l.head[0] } else { 1.0 } + 0.3);
    // over the crown from behind, with the fingers down over the eyes; or, if they are to see it, only as far as the brow
    let over = |up: f32| {
        let turn = palm(Vec3::new(-0.10, -0.12, -1.0), Vec3::new(0.0, -1.0, 0.10));
        let blind = if c.way == 1 { [12.0, 22.0] } else { [31.0, 46.0] };
        Reach::with(HEEL, crown + Vec3::new(0.0, up, 0.6), turn, blind, 9.0)
    };
    match c.beat.what {
        IDLE | RUN => idle,
        GLANCE => idle.to(ready(), 0.0),
        DROP => idle.to(ready(), c.from(0.0, 0.8)),
        SET => {
            // it takes them by the head, quite lightly, and sets that straight
            let k = c.from(0.12, 0.42) * (1.0 - c.from(0.78, 1.0));
            let light = Reach { bend: [22.0, 30.0], ..over(1.2 + 10.0 * (1.0 - c.from(0.24, 0.42)) + 8.0 * c.from(0.78, 0.92)) };
            ready().to(light, k)
        }
        HELP => {
            let i = (c.beat.arg >> 4 & 1) as usize;
            let q = Seat::LIMBS[i].side();
            let Some(wrist) = hand_at(c, l, i) else { return ready() };
            let turn = if q > 0.0 { palm(Vec3::new(-0.44, -0.84, 0.32), Vec3::new(-0.80, 0.50, 0.20)) } else { palm(Vec3::new(-0.26, -0.78, 0.57), Vec3::new(-0.90, 0.40, 0.0)) };
            let on = c.from(0.36, FOUND) * (1.0 - c.from(PUT + 0.02, PUT + 0.08));
            // (and when it is back, twice, with the flat of the fingers)
            let pat = 2.6 * hump(((c.k - PUT - 0.10) / 0.07).clamp(0.0, 1.0)) + 2.0 * hump(((c.k - PUT - 0.18) / 0.06).clamp(0.0, 1.0));
            let clear = 7.0 * (1.0 - c.from(0.30, FOUND - 0.02)) + 4.0 * c.from(PUT + 0.02, PUT + 0.10) - pat;
            let there = Reach::with(TIPS, wrist - turn * Vec3::NEG_Y * clear, turn, [12.0 + 26.0 * on, 16.0 + 28.0 * on], 6.0 + 30.0 * on);
            // (round in front of them, and not through)
            let k = c.from(0.12, 0.36) * (1.0 - c.from(0.88, 1.0));
            let mut r = ready().to(there, k);
            r.at += Vec3::new(if q > 0.0 { 9.0 } else { 0.0 }, 9.0, -13.0) * hump(k);
            r
        }
        PRESS => {
            let k = c.from(0.0, 0.20) * (1.0 - c.from(0.88, 1.0));
            let lifted = 9.0 * (1.0 - c.from(0.14, 0.25)) + 13.0 * c.from(0.76, 0.90);
            let r = over(lifted);
            let loose = 1.0 - c.from(0.18, 0.30) + c.from(0.72, 0.82);
            ready().to(Reach { bend: [r.bend[0] * (1.0 - 0.6 * loose), r.bend[1] * (1.0 - 0.7 * loose)], thumb: 9.0 - 4.0 * loose, ..r }, k)
        }
        LIFT => {
            let on = c.from(0.12, 0.24) * (1.0 - c.from(0.73, 0.78));
            let r = over(8.0 * (1.0 - c.from(0.10, 0.20)) + 8.0 * c.from(0.75, 0.88));
            let k = c.from(0.0, 0.14) * (1.0 - c.from(0.75, 1.0));
            ready().to(Reach { bend: [14.0 + 18.0 * on, 16.0 + 32.0 * on], thumb: 4.0 + 7.0 * on, ..r }, k)
        }
        CHEW => {
            // on the lip, and there it drums with its fingers for as long as that takes
            let turn = palm(Vec3::new(-0.55, -0.72, -0.42), Vec3::new(-0.20, -0.62, 0.76));
            let r = Reach { each: 16.0, ..Reach::with(TIPS, Vec3::new(20.0, LIP + 4.6, -17.0), turn, [14.0, 26.0], 14.0) };
            ready().to(r, c.from(0.0, 0.30) * (1.0 - c.from(0.88, 1.0)))
        }
        WIPE if c.way != 2 && !nobody_in(c, l) => {
            // along the lip with it, from the one end to the other, and back to its side
            let turn = palm(Vec3::new(-0.62, -0.56, -0.55), Vec3::new(-0.10, -0.80, 0.60));
            let x = 24.0 - 46.0 * c.from(0.18, 0.58);
            let r = Reach::with(TIPS, Vec3::new(x, LIP + 3.0 + 2.6 * hump(((x.abs() - 9.5).abs() / 4.0 - 1.0).abs().min(1.0) * 0.5 + 0.5), -17.6), turn, [18.0, 20.0], 8.0);
            ready().to(r, c.from(0.0, 0.16)).to(idle, c.from(0.60, 1.0))
        }
        WIPE => ready().to(idle, c.from(0.1, 0.9)),
        _ => ready(),
    }
}

/// Is it only a shell? Nobody asks it to be careful with those.
fn nobody_in(c: &Cue, l: &Cargo) -> bool {
    match c.beat.what { LAST | CHEW | TONGUE => c.beat.arg & 1 == 0, WIPE | LEG => c.way != 2 && c.beat.arg & 1 == 0, _ => !l.soul }
}
/// Where it looks from and at what; and which way it holds its head.
fn looks(c: &Cue, l: &Cargo) -> (Vec3, Vec3, f32) {
    let b = c.beat;
    let (whose, turn) = whom(c, l);
    let face = if matches!(l.sort, Sort::Body | Sort::Head) { whose + turn * Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.4) } else { whose };
    // over the lip, for as long as there is a face there; then down in front of the window
    let low = 1.0 - soft(sinks(c, l), 48.0, 68.0);
    let near = Vec3::new(-23.0 + 1.4 * c.sway(0.19, 0.0), 99.0 + 1.2 * c.sway(0.23, 0.4), -35.0).lerp(Vec3::new(-17.0, 57.0 + 1.0 * c.sway(0.21, 0.1), -57.0), low);
    let gauge = Vec3::new(23.0, 60.0, -42.0);
    let there = c.eye.unwrap_or(Vec3::new(-30.0, 52.0, -130.0));
    let tilt = 15.0 * c.voice.clamp(0.0, 1.0);
    let away = Vec3::new(-36.0 + 6.0 * c.sway(0.043, 0.0), 112.0 + 5.0 * c.sway(0.061, 0.2), -45.0 + 2.0 * c.sway(0.05, 0.5));
    let round = c.eye.unwrap_or(Vec3::new(70.0 * c.sway(0.037, 0.3), 60.0 + 30.0 * c.sway(0.051, 0.0), -150.0));
    match b.what {
        IDLE => (away, round, 6.0 * c.sway(0.03, 0.0)),
        // (where nobody is in there is nothing to see. It looks about, and at whoever has come to see it)
        _ if nobody_in(c, l) => (away, round.lerp(gauge, 0.3 + 0.3 * c.sway(0.11, 0.2)), 0.0),
        // from the soles up
        RUN | GLANCE => {
            let k = if b.what == RUN { 0.35 * c.from(0.2, 1.0) } else { 0.35 + 0.65 * c.from(0.0, 0.6) };
            let feet = whose - Vec3::Y * if l.sort == Sort::Body { l.drop() } else { 0.0 };
            (Vec3::new(-24.0 + 6.0 * k + 5.0 * (b.arg as f32 - 1.0) * hump(c.k), 104.0 + 17.0 * k, -40.0 + 4.0 * k), feet.lerp(face, k), tilt + 5.0 * hump(c.k))
        }
        DROP => (Vec3::new(-26.0, 110.0, -40.0).lerp(near + Vec3::new(-4.0, 6.0, -6.0), c.from(0.4, 1.0)), face, 0.0),
        SET | HELP | PRESS => (near + Vec3::new(-2.0, 3.0, -3.0), face.lerp(Vec3::new(face.x, LIP, -8.0), 0.3), tilt),
        STALL => (near, Vec3::new(0.0, 40.0, -4.0), -9.0 * hump(c.k)),
        WAIT => (near.lerp(face + (near - face).normalize_or(Vec3::NEG_Z) * if low > 0.5 { 44.0 } else { 24.0 }, 0.8 * hump(c.k)), face, tilt + 8.0 * hump(c.k)),
        PEER => {
            // in through the glass; and then round, at whoever is standing there; and in again
            let k = c.from(0.20, 0.50) * (1.0 - c.from(0.64, 0.94));
            (near + Vec3::new(-3.0 * k, 3.0 * k, -5.0 * k), face.lerp(there, k), tilt + 12.0 * hump(c.k) * if b.arg >> 4 == 1 { -1.0 } else { 1.0 })
        }
        // (it knows as well as anybody what the needle says)
        REST => { let k = c.over(0.30, 0.42, 0.62, 0.76) * if b.arg >> 4 == 0 { 0.0 } else { 1.0 }; (near, face.lerp(gauge, k), tilt) }
        LAST => (near, face.lerp(Vec3::new(0.0, 48.0, -10.0), c.k), 10.0 * hump(c.k)),
        CHEW => (near + Vec3::new(0.0, 6.0 * c.from(0.0, 1.0), 0.0), Vec3::new(0.0, 40.0, -20.0), 0.0),
        TONGUE | LEG => (if c.was.what == LIFT { Vec3::new(-22.0, 118.0, -40.0) } else { near }.lerp(Vec3::new(-19.0, 50.0, -63.0), c.from(0.0, 0.5)), Vec3::new(0.0, 40.0, -20.0).lerp(Vec3::new(0.0, 22.0, -50.0 - 22.0 * c.from(0.1, 0.55)), c.from(0.0, 0.35)), 14.0 * hump(c.from(0.4, 1.0))),
        LIFT => (near.lerp(Vec3::new(-22.0, 118.0, -40.0), c.from(0.2, 0.8)), face, tilt),
        WIPE => (Vec3::new(-19.0, 50.0, -63.0).lerp(Vec3::new(-36.0, 112.0, -45.0), c.from(0.0, 0.6)), Vec3::new(0.0, 22.0, -72.0).lerp(there, c.from(0.1, 0.5)), 0.0),
        _ => (near, Vec3::new(0.0, 45.0, -4.0).lerp(face, 0.5 + 0.5 * c.sway(0.3, 0.0)), 0.0),
    }
}
/// How far the tongue is out: texels, and less than nothing when it is drawn in to have something put on it.
fn out(c: &Cue) -> f32 {
    match c.beat.what {
        IDLE => 5.0 * hump(now_and_then(c, 27.0, 2.6, 0.7)),
        CHEW => -14.0 * c.from(0.0, 0.3),
        // (the first of them that comes off has it come in)
        SEVER => if c.was.what == SEVER { -14.0 } else { -14.0 * c.from(0.0, 0.4) },
        WAIT | LIFT if c.way == 2 && c.hands > 0 => -14.0,
        TONGUE => -14.0 + 44.0 * thud(c.from(0.04, 0.46)).min(1.0) - 9.0 * c.from(0.86, 1.0),
        LEG if c.was.what == LEG => 30.0 - 9.0 * hump(c.from(0.0, 0.4)) - 9.0 * c.from(0.86, 1.0) * if c.hands > 1 { 0.0 } else { 1.0 },
        LEG => -14.0 + 44.0 * c.from(0.04, 0.50) - 9.0 * c.from(0.86, 1.0) * if c.hands > 1 { 0.0 } else { 1.0 },
        WIPE => 21.0 * (1.0 - c.from(0.0, 0.5)),
        _ => 0.0,
    }
}
/// How bright it is in there, 0..1. The light is on the same wire as the motor: it goes down with every bite, and out for a moment when something gives; and with the
/// last of them it goes out altogether.
fn lit(c: &Cue) -> f32 {
    let dim = biting(c).map_or(1.0, |k| 1.0 - 0.45 * soft(k, 0.16, 0.30) * (1.0 - soft(k, CRACK, 0.8)));
    let out = since_crack(c).map_or(1.0, |s| if s < 0.09 || (0.16..0.21).contains(&s) { 0.0 } else { 1.0 });
    match c.beat.what { LAST => 1.0 - c.from(0.34, 0.54), CHEW => 0.25 * (c.t * 31.0).sin().max(0.0), TONGUE => c.from(0.0, 0.3), IDLE => 0.55, _ => dim * out }
}
/// Seconds since something in it gave, if it did in this beat.
fn since_crack(c: &Cue) -> Option<f32> {
    let k = biting(c)?;
    let share = if c.is(PRESS) { 1.0 - LAID } else { 1.0 };
    (k > CRACK).then_some((k - CRACK) * share * c.beat.secs)
}

fn pose(c: &Cue, j: &mut Joints) {
    let nobody = Cargo { has: 0, awake: false, soul: false, sort: Sort::Loose, ..Cargo::somebody() };
    let now = c.load.unwrap_or(nobody);
    let l = before(c, &now);
    let b = c.beat;

    // ---- the wheels, and what goes round with them
    let round = wheels_at(c);
    for i in 0..2 {
        j.turn(WHEEL[i], Vec3::X, round).turn(PULLEY[i], Vec3::X, round);
    }
    // the motor is let down on the rim whenever they have to be brought up to speed
    let down = match b.what { RUN => c.from(0.04, 0.16) * (1.0 - c.from(0.92, 1.0)), REST | HELP | PEER => c.from(0.04, 0.16) * (1.0 - c.from(0.80, 0.94)), _ => 0.0 };
    j.turn(DRIVE, Vec3::X, -9.0 * (1.0 - down) + 0.5 * down * (c.t * 71.0).sin());
    j.turn(RUBS, Vec3::X, -6.0 * round);
    let (a, z) = (Vec3::new(-42.0, 120.0, 56.0), j.point(DRIVE, [-43.6, 94.0, 53.8]));
    j.ram(PUSH[0], PUSH[1], Vec3::new(-1.6, -26.0, -2.2).normalize(), a, z);

    // ---- the plate, on a shaft that is out of its own middle, and whatever pushes against that
    let turn = crank(c);
    let (sin, cos) = turn.to_radians().sin_cos();
    j.turn(SHAFT, Vec3::X, turn);
    j.slide(SWING, Vec3::new(0.0, -THROW * sin, THROW * cos));
    let gapes = match b.what { DROP => 2.6 * c.over(0.06, 0.24, 0.52, 0.66), LIFT => 3.4 * c.over(0.06, 0.2, 0.72, 1.0), _ => 0.0 };
    j.turn(SWING, Vec3::X, -2.64 * (0.5 - 0.5 * cos) + 2.07 * sin - gapes);
    let foot = j.point(SWING, [0.0, 33.0, 16.0]);
    j.aim(TOGGLE, Vec3::new(0.0, 18.0, -22.4), foot, 1.0);
    let far = (j.point(SWING, [19.0, 31.0, 15.0]) - Vec3::new(19.0, 24.0, 52.0)).length() / 36.6;
    j.size(SPRING, Vec3::new(1.0, 1.0, far));

    // ---- what it breathes with. It pants when it has bitten
    let air = breath(c);
    let pant = match b.what { REST | HELP | PEER => 0.075 * c.sway(0.9, 0.0) * (1.0 - 0.7 * c.k), CHEW => 0.05 * c.sway(1.3, 0.0), IDLE => 0.05 * c.sway(0.13, 0.0), _ => 0.012 * c.sway(0.3, 0.0) };
    let give = since_crack(c).map_or(0.0, |s| (-3.4 * s).exp() * (s * 15.0).sin());
    for (id, own) in LUNG.into_iter().zip([1.0, 0.86]) {
        let big = 0.84 + 0.22 * air + pant * own + 0.03 * give;
        j.size(id, Vec3::new(big, 0.5 + 0.5 * big, big));
    }
    let strap = j.point(SWING, [0.0, CRANK.y + 8.6, 38.0]);
    let throat = Vec3::new(0.0, 134.0, 38.0);
    j.aim(BOOT, Vec3::NEG_Y, strap, 1.0).size(BOOT, Vec3::new(1.0 + 0.12 * hump(shut(c)), (strap - throat).length() / 21.4, 1.0 + 0.12 * hump(shut(c))));
    j.turn(NEEDLE, Vec3::Z, -78.0 + (MARK + 78.0) * air + if air > 0.97 { 1.6 * (c.t * 23.0).sin() } else { 0.0 } + 5.0 * give);

    // ---- the lips. They lie over whatever is between them, open for whatever is to go in, and close over it
    let (whose, _) = whom(c, &l);
    let open = match b.what { DROP => c.over(0.02, LOOSE - 0.04, 0.46, 0.80), LIFT => c.over(0.02, 0.16, 0.46, 0.70), _ => 0.0 };
    let draught = match b.what { IDLE | RUN => 3.5 * c.sway(0.13, 0.0), REST | HELP | PEER => 6.0 * c.sway(0.9, 0.1) * (1.0 - 0.8 * c.k), CHEW => 5.0 * c.sway(1.3, 0.2), _ => 1.2 * c.sway(0.4, 0.0) };
    let gone = matches!(b.what, IDLE | CHEW | TONGUE | WIPE | LEG) || now.sort == Sort::Loose;
    let mid = 0.5 * (LIP - 2.0 - whose.y) + 0.5 * (LIP - 5.0 - whose.y);
    let [wide, deep] = if gone { [0.0; 2] } else { girth(&now, mid) };
    for (row, (rest, long, root)) in [(21.0f32, 15.0f32, 13.4f32), (18.0, 17.0, 15.6)].into_iter().enumerate() {
        for i in 0..FLAPS {
            let side = if row == 0 { 1.0 } else { -1.0 };
            let in_way = soft(wide + 4.6 - lies(i).abs(), 0.0, 4.0) * (deep / 3.0).min(1.0);
            // (as far down as it takes for the edge of it to lie against them)
            let against = ((root - deep) / long).clamp(0.0, 0.995).acos().to_degrees().max(rest);
            let a = rest + (against + 4.0 - rest) * in_way;
            let a = a + (72.0 - a) * open + draught * (1.0 - in_way) * (0.8 + 0.4 * (i as f32 * 1.7 + row as f32).sin()) + 5.0 * give * (i as f32 * 2.1).cos();
            j.turn(FLAP[row] + i as u8, Vec3::X, side * a);
        }
    }
    j.turn(ROLL, Vec3::X, if gone { 0.0 } else { -(whose.y - 60.0) * 22.0 });

    // ---- the tongue, and what hangs in front of it
    let far = out(c);
    let load = matches!(b.what, TONGUE | LEG);
    j.slide(LICK, Vec3::NEG_Z * far + Vec3::Y * if load { 0.35 * (c.t * 60.0).sin() * hump(c.from(0.1, 0.7)) } else { 0.0 });
    j.turn(TIP, Vec3::X, -9.0 + 16.0 * (far / 30.0).clamp(0.0, 1.0) + 3.0 * c.sway(0.2, 0.0));
    let lifted = 57.0 * soft(far, 1.0, 9.0) + 22.0 * if load { c.over(0.12, 0.24, 0.40, 0.56) } else { 0.0 };
    for i in 0..5 {
        j.turn(CURTAIN + i as u8, Vec3::X, lifted * (1.0 + 0.08 * (i as f32 * 2.0).sin()) + 1.5 * c.sway(0.5, i as f32 * 0.2));
    }

    // ---- the hand
    let r = reach(c, &l);
    let shy = 1.6 * give;
    j.reach(ARM, r.at + Vec3::Y * shy, Vec3::new(0.46, -0.16, 0.88));
    j.face(ARM[2], r.turn, 1.0);
    for (i, [x, y]) in FINGER.into_iter().enumerate() {
        let own = r.each * c.sway(if b.what == CHEW { 1.9 } else { 0.27 }, i as f32 * 0.21).max(-0.3);
        j.turn(x, Vec3::X, r.bend[0] + own).turn(y, Vec3::X, r.bend[1] + own * 0.6);
    }
    let in_ = Vec3::new(0.63, -0.31, 0.68);
    j.turn(THUMB[0], in_, r.thumb * 0.7).turn(THUMB[1], in_, r.thumb * 0.6);

    // ---- and what it looks with
    let (from, onto, tilt) = looks(c, &l);
    j.reach(STALK, from, Vec3::new(-0.9, 0.35, 0.1));
    let way = (onto - j.pivot(STALK[2])).normalize_or(Vec3::NEG_Z);
    let yaw = (-way.x).atan2(-way.z);
    j.face(STALK[2], Quat::from_rotation_y(yaw) * Quat::from_rotation_x(way.y.clamp(-1.0, 1.0).asin()) * Quat::from_rotation_z(tilt.to_radians()), 1.0);
    // (it shuts it for the last of them)
    let blink = hump(((c.now * 0.23 + c.die(3)).fract() - 0.94) / 0.06);
    let lid = match b.what { LAST if !nobody_in(c, &l) => c.from(0.30, 0.52), CHEW if !nobody_in(c, &l) => 1.0 - c.from(0.3, 0.8), _ => 0.12 + 0.88 * blink };
    j.slide(LID, Vec3::new(0.0, -7.6, 0.0) * lid);

    let bright = if lit(c) > 0.2 { 1.0 } else { 0.02 };
    for id in TUBES {
        j.size(id, Vec3::new(bright, 1.0, bright));
    }

    // ---- every bite goes through all of it
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(LAMP[i], Vec3::X, 1.6 * c.sway(0.24, i as f32 * 0.3) + 9.0 * give).turn(LAMP[i], Vec3::Z, q * 1.2 * c.sway(0.19, 0.1));
    }
}

/// How large a heap there is of what is left, halves.
fn heap(l: &Cargo) -> Vec3 {
    Vec3::new(8.6, 3.8, 8.0) * (l.kilos / 62.0).cbrt().clamp(0.55, 1.35)
}
/// Where on the tongue something lies: that goes with it.
const LIES: Vec3 = Vec3::new(0.0, 22.0, -42.0);

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let now = c.load?;
    let l = before(c, &now);
    if hand > 2 || hand > 0 && !c.has(hand) {
        return None;
    }
    if hand > 0 {
        // ---- a leg: it falls through, and lies on the tongue until that comes out with it
        let (s, q) = if hand == 1 { (Seat::LegL, -1.0) } else { (Seat::LegR, 1.0) };
        let mine = c.beat.arg == s.i() as u8;
        let off = depth(&l, hips(&l) as f32) - l.hip[1] - l.leg * 0.5 - 1.0;
        let first = c.is(LEG) && c.hands >> 1 & 3 == 3;
        let across = match c.beat.what {
            LEG if mine => 1.0 - c.from(0.1, 0.6),
            LEG if first => 1.0 + 0.4 * c.from(0.1, 0.6),
            LEG => 1.4,
            _ => 1.0,
        };
        let across = if c.is(LEG) && mine && c.was.what == LEG { 1.4 * (1.0 - c.from(0.1, 0.6)) } else { across };
        let bed = j.point(LICK, LIES.to_array()) + Vec3::X * q * 5.6 * across;
        let flat = both(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::new(0.12 * q * across, 0.0, -1.0), Vec3::Y);
        let k = if c.is(SEVER) && mine { soft(c.k, c.beat.when, 1.0) } else { 1.0 };
        let from = Vec3::new(q * l.hip[0], off, 0.0);
        return Some(Grip::new(place(from.lerp(bed, k), Quat::IDENTITY.slerp(flat, k))));
    }
    if now.sort == Sort::Loose {
        // ---- what is left of all the rest
        let bed = j.point(LICK, LIES.to_array());
        let k = match c.beat.what { LAST => 0.0, CHEW => c.from(0.25, 1.0), _ => 1.0 };
        let at = Vec3::new(0.0, GONE - 6.0 * if c.is(LAST) { c.from(CRACK, 1.0) } else { 1.0 }, 0.0).lerp(bed, k);
        return Some(Grip { at: place(at, Quat::IDENTITY), held: Held { size: heap(&l) / l.half.max(Vec3::splat(0.5)), ..Held::default() } });
    }
    let (at, turn) = whom(c, &l);
    let here = place(at, turn);
    let mut h = Held::hung();
    if l.sort == Sort::Body {
        let back = here.inverse();
        for i in 0..2 {
            h.at[i] = hand_at(c, &l, i).map(|p| back.transform_point3(p));
            // (the plates have them by the feet)
            let s = Seat::LIMBS[2 + i];
            if now.has(s) && (matches!(c.beat.what, SET | BITE | REST | HELP | WAIT | PRESS | PEER | STALL | LAST | SEVER) || c.is(DROP) && c.k > 0.7) {
                h.at[2 + i] = Some(Vec3::new(s.side() * (l.hip[0] + 0.6), -l.hip[1] - l.leg * 0.975, -0.6));
            }
        }
        h.slack = if !l.soul || !l.awake { 1.0 } else { 0.35 * soft(-at.y, -48.0, -36.0) };
    }
    let hard = biting(c).map_or(0.0, |k| soft(k, 0.16, 0.30) * (1.0 - soft(k, CRACK + 0.04, 0.80)));
    h.shake = match c.beat.what { STALL => 0.7 * c.over(0.2, 0.3, 0.6, 0.72), _ => 0.65 * hard + 0.5 * since_crack(c).map_or(0.0, |s| (-6.0 * s).exp()) };
    if c.is(DROP) {
        h.sway = [12.0 * c.over(LOOSE, 0.45, 0.5, 0.8), 0.0];
    }
    Some(Grip { at: here, held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let mut add = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| if much > 0.02 { out.push(Fx { what, at, way, much, hue }) };
    let b = c.beat;
    // ---- the light in there
    let lit = lit(c);
    let y = c.load.map_or(56.0, |l| whom(c, &before(c, &l)).0.y + 8.0).clamp(50.0, 80.0);
    add(Stuff::Glow, Vec3::new(0.0, y, -13.0), Vec3::X * 52.0, 1.1 * lit, 0xD8F4D8);
    add(Stuff::Glow, j.pivot(STALK[2]) + (j.at(STALK[2]).transform_vector3(Vec3::NEG_Z)) * 13.0, Vec3::X * 74.0, 0.5, 0xFFF0D0);
    for i in 0..2 {
        add(Stuff::Glow, j.point(LAMP[i], [LR[i] * 27.0, 158.0, -31.0]), Vec3::X * 120.0, 0.45 + 0.10 * lit, 0xFFC890);
    }
    // ---- where the rubber is on the rim
    let down = match b.what { RUN => c.over(0.10, 0.20, 0.80, 0.94), REST | HELP | PEER => 0.7 * c.over(0.08, 0.16, 0.5, 0.86), _ => 0.0 };
    let rim = Vec3::new(-52.0, 74.4, 45.0);
    add(Stuff::Smoke, rim, Vec3::new(-6.0, 34.0, 12.0), 0.8 * down, 0x6A6460);
    add(Stuff::Sparks, rim, Vec3::new(-4.0, 8.0, -34.0), 0.5 * down * (0.5 + 0.5 * (c.t * 17.0).sin()), 0xFFA040);
    // ---- it breathes out when it has bitten, through both of them
    let puff = since_crack(c).map_or(0.0, |s| soft(s, 0.05, 0.25) * (-1.3 * (s - 0.25).max(0.0)).exp()) + if matches!(b.what, REST | HELP | PEER) { 0.6 * c.sway(0.9, 0.0).max(0.0) * (1.0 - c.from(0.2, 0.9)) } else if c.is(IDLE) { 0.22 * c.sway(0.13, 0.25).max(0.0) } else { 0.0 };
    for q in LR {
        add(Stuff::Steam, Vec3::new(q * 29.0, 74.0, -36.0), Vec3::new(q * -6.0, 5.0, -30.0), puff, 0xE4E0D8);
    }
    if let Some(s) = since_crack(c) {
        // ---- what gave
        let flash = (-9.0 * s).exp();
        let low = Vec3::new(0.0, NIP + 6.0, -4.0);
        add(Stuff::Sparks, low, Vec3::new(4.0, 26.0, -10.0), 1.2 * flash, 0xC8E0FF);
        add(Stuff::Arc, low + Vec3::new(-14.0, 0.0, 0.0), Vec3::new(27.0, 6.0, -4.0), 1.2 * flash, 0xA8D0FF);
        add(Stuff::Glow, low + Vec3::Y * 8.0, Vec3::X * 90.0, 1.6 * flash, 0xB8D8FF);
        add(Stuff::Shards, low, Vec3::new(0.0, 22.0, -6.0), 0.8 * flash, 0xA09888);
        add(Stuff::Dust, Vec3::new(0.0, LIP - 4.0, 0.0), Vec3::new(0.0, 24.0, -4.0), 0.9 * (-1.8 * s).exp(), 0x9A8E80);
    }
    if matches!(b.what, CHEW) {
        let hump = (c.k * 3.0).fract();
        add(Stuff::Dust, Vec3::new(0.0, LIP - 4.0, 0.0), Vec3::new(2.0, 20.0, -4.0), 0.5 * hump, 0x9A8E80);
        add(Stuff::Shards, Vec3::new(0.0, NIP, -8.0), Vec3::new(0.0, -12.0, -20.0), 1.0, 0xB0A898);
    }
    if matches!(b.what, TONGUE | LEG) && c.k < 0.7 {
        add(Stuff::Dust, j.point(LICK, LIES.to_array()), Vec3::new(0.0, 7.0, -14.0), 0.35, 0x9A8E80);
    }
    // ---- and what runs down
    let wet = match b.what { IDLE => 0.10, BITE | REST | PRESS | HELP | PEER | WAIT | STALL | SEVER => 0.4, LAST | CHEW | TONGUE | LEG | WIPE => 0.7, _ => 0.0 };
    add(Stuff::Drip, Vec3::new(-7.0, 28.0, -46.0), Vec3::NEG_Y * 20.0, wet, 0x1A1210);
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        RUN => &[Heard(0.02, "clamp", 0.6), Heard(0.08, "screech", 0.5), Heard(0.16, "rumble", 0.7), Heard(0.60, "strain", 0.4), Heard(0.93, "clamp", 0.4)],
        GLANCE => &[Heard(0.05, "servo", 0.4), Heard(0.60, "aperture", 0.3)],
        DROP => &[Heard(0.03, "hydraulic", 0.5), Heard(LOOSE, "hook_on", 0.7), Heard(0.60, "thud", 0.9), Heard(0.61, "drop_in", 0.7), Heard(0.66, "chain_taut", 0.4)],
        SET => &[Heard(0.14, "servo", 0.4), Heard(0.44, "servo", 0.3), Heard(0.80, "servo", 0.3)],
        BITE | SEVER => &[Heard(0.02, "clamp", 0.7), Heard(0.16, "press_groan", 0.8), Heard(0.40, "strain", 0.7), Heard(CRACK, "deep_crunch", 1.0), Heard(CRACK + 0.02, "arc_snap", 0.5), Heard(0.64, "steam_burst", 0.7), Heard(0.80, "thud", 0.6)],
        PRESS => &[Heard(0.03, "servo", 0.4), Heard(0.32, "clamp", 0.7), Heard(0.42, "press_groan", 0.8), Heard(0.58, "strain", 0.7), Heard(LAID + (1.0 - LAID) * CRACK, "deep_crunch", 1.0), Heard(0.76, "steam_burst", 0.7), Heard(0.88, "thud", 0.5)],
        STALL => &[Heard(0.02, "clamp", 0.7), Heard(0.20, "press_groan", 1.0), Heard(0.46, "screech", 0.6), Heard(0.68, "steam_burst", 0.6)],
        REST => &[Heard(0.02, "breath", 0.8), Heard(0.08, "screech", 0.3), Heard(0.36, "breath", 0.6), Heard(0.92, "tick", 0.6)],
        HELP => &[Heard(0.02, "wet_pull", 0.4), Heard(0.10, "breath", 0.7), Heard(0.16, "servo", 0.5), Heard(0.42, "click", 0.4), Heard(0.48, "servo", 0.4), Heard(0.93, "tick", 0.6)],
        PEER => &[Heard(0.02, "breath", 0.7), Heard(0.10, "servo", 0.4), Heard(0.40, "servo", 0.4), Heard(0.52, "aperture", 0.5), Heard(0.74, "servo", 0.4), Heard(0.93, "tick", 0.6)],
        WAIT => &[Heard(0.05, "tick", 0.6), Heard(0.35, "tick", 0.5), Heard(0.65, "tick", 0.5)],
        LAST => &[Heard(0.02, "clamp", 0.7), Heard(0.14, "press_groan", 1.0), Heard(0.40, "strain", 0.9), Heard(CRACK, "shell_crack", 1.0), Heard(CRACK + 0.03, "deep_crunch", 1.0), Heard(0.70, "steam_burst", 0.8)],
        CHEW => &[Heard(0.02, "gravel", 0.8), Heard(0.20, "deep_crunch", 0.6), Heard(0.45, "deep_crunch", 0.5), Heard(0.70, "deep_crunch", 0.4), Heard(0.80, "gravel", 0.7)],
        TONGUE => &[Heard(0.04, "servo", 0.5), Heard(0.10, "gravel", 0.7), Heard(0.44, "clamp", 0.5), Heard(0.72, "gravel", 0.6)],
        LEG => &[Heard(0.04, "servo", 0.5), Heard(0.10, "rattle", 0.5), Heard(0.46, "clamp", 0.4), Heard(0.72, "drop_in", 0.6)],
        LIFT => &[Heard(0.04, "servo", 0.5), Heard(0.18, "clamp", 0.6), Heard(0.28, "hydraulic", 0.6), Heard(0.50, "strain", 0.4), Heard(0.72, "hook_on", 0.7)],
        WIPE => &[Heard(0.10, "servo", 0.4), Heard(0.20, "cloth", 0.5), Heard(0.60, "breath", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::JAW,
    draw: frame,
    calls: "the jaw",
    says: "Whatever is to be broken is let down into it. It bites, and then it has to rest, and one can see on the dial for how long.",
    ways: &[
        Way { calls: "break", says: "All of them, from the feet up, bite by bite. What is left comes out in front, on the tongue.", plan: all_of_it },
        Way { calls: "slowly", says: "The same, with longer rests. And it does not cover their eyes.", plan: slowly },
        Way { calls: "only the legs", says: "As far as the hips. Then it opens, and lifts them out again by the head.", plan: the_legs },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("engine_breath", 0.6)),
    places: 0,
    ports: &[Port { at: [0.0, 140.0, 0.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 22.0, -72.0], way: [0.0, 0.0, -1.0] }, Port { at: [0.0, 140.0, 0.0], way: [0.0, 0.0, -1.0] }],
    solid: &[[-64.0, 0.0, -52.0, 64.0, 74.0, 62.0], [-42.0, 74.0, 16.0, 42.0, 190.0, 62.0]],
}];
