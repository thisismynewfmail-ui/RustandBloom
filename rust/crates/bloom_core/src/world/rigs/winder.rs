//! Where the wire is drawn out of them.
//!
//! The shell is worth little and what is in it a good deal: some hundred and fifty metres to each, red, black, yellow and blue. This gets it out in
//! one piece. It is a chest, as large as a room is high, with a drum in it where another would have a heart, and it takes them to that with
//! both arms: it turns them round to itself first, lays them against the leather, and feels down their back with its thumbs for the place where
//! they open. They look over its shoulder. What they see there is a comb, and what is coming through the comb.
//!
//! It is all one wire. The end of it is tied to the end of whoever was there before them, and on the drum nobody could say any more where the
//! one stops and the other begins. When it is done it closes them up, and pats them on the back, three times.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the joints
const DRUM: u8 = 1;
const SPOOL: [u8; 2] = [2, 3];
const ROD: u8 = 4;
const CROSS: u8 = 5;
const PAWL: u8 = 6;
const SHOE: [u8; 2] = [7, 8];
const BREAST: u8 = 10;
const HUG: [[u8; 3]; 2] = [[11, 12, 13], [14, 15, 16]];
const THUMB: [u8; 2] = [17, 18];
const MITT: [u8; 2] = [19, 20];
const DRAWER: u8 = 21;
const RISER: u8 = 22;
const COLLAR: u8 = 23;
const JAW: [u8; 2] = [24, 25];
const ROLL: [u8; 3] = [26, 27, 28];
const HOIST: u8 = 29;
const NAPE: [u8; 3] = [31, 32, 33];
const HOOKED: [u8; 3] = [36, 37, 38];
const WHEEL: [u8; 3] = [39, 48, 49];
const BARB: u8 = 40;
const KNIFE: u8 = 41;
const TONGS: [u8; 3] = [43, 44, 45];
const PINCH: [u8; 2] = [46, 47];
const ROPE: [u8; 4] = [51, 52, 53, 54];
const FAN: [u8; 4] = [55, 56, 57, 58];
const TAIL: u8 = 61;
const HATCH: u8 = 63;
const LEAF: [u8; 2] = [64, 65];
const CELL: u8 = 66;
const SPARE: u8 = 62;
const MARK: u8 = 67;
const NEEDLE: [u8; 2] = [68, 69];

/// Where the end of the neck is of somebody of the usual size when it has them; and where they are brought, and laid down, and where the cell goes.
const NECK: Vec3 = Vec3::new(0.0, 90.0, -21.0);
/// The middle of the drum, how far out its rims are, and how thick it is wound when it is empty and when it is not.
const AXLE: Vec3 = Vec3::new(0.0, 46.0, 13.0);
const RIM: f32 = 26.0;
const SHOULDER: Vec3 = Vec3::new(40.0, 94.0, -4.0);
/// The three wheels the wire goes over: on the arm with the hook, over their head, and over its own shoulder. And the comb.
const OVER: [Vec3; 3] = [Vec3::new(-26.0, 95.0, -6.0), Vec3::new(6.0, 122.0, -24.0), Vec3::new(8.0, 125.0, -3.0)];
const COMB: Vec3 = Vec3::new(8.0, 101.0, -0.5);
/// What it is that comes out: red, black, yellow, blue. And what lies on the drum besides.
const HUES: [u32; 4] = [0xC63A2C, 0x30303A, 0xE4B030, 0x4478C8];
const COILS: [u32; 6] = [0xE84A38, 0xF4C43C, 0x4A4A56, 0x5C96F0, 0xF0E8DC, 0xE84A38];

fn at(q: f32, x: f32, y: f32, z: f32) -> [f32; 3] {
    [q * x, y, z]
}
/// Four of them twisted together, from there to there.
fn twist(m: &mut M, a: Vec3, b: Vec3, round: f32, r: f32) {
    let w = (b - a).normalize_or(Vec3::Y);
    let x = w.any_orthonormal_vector();
    let z = w.cross(x);
    for (s, c) in HUES.into_iter().enumerate() {
        let pts: Vec<[f32; 3]> = (0..=6).map(|i| { let k = i as f32 / 6.0; let (n, o) = ((s as f32 * 0.25 + k * round) * TAU).sin_cos(); (a.lerp(b, k) + (x * o + z * n) * r).to_array() }).collect();
        m.horn(&pts, &[r * 0.52], 3, "rubber", hx(c));
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    chest(m, &k);
    works(m, &k, on);
    // ---- the drum, on its axle: two bays, one of them full already
    m.joint(DRUM, AXLE.into(), |m| {
        let [_, y, z] = AXLE.to_array();
        m.round([-34.0, y, z], [36.0, y, z], 2.6, 2.6, 8, "brushed", W);
        for x in [-24.0f32, 24.0] {
            m.flywheel([x, y, z], [1.0, 0.0, 0.0], RIM, 2.8, 7, k.bone, k.tint);
        }
        m.lathe([-7.0, y, z], [1.0, 0.0, 0.0], &[[3.0, -1.0], [22.0, -0.7], [22.0, 0.7], [3.0, 1.0]], 14, k.joint, W);
        m.round([-22.0, y, z], [22.0, y, z], 8.0, 8.0, 8, "dark_planks", W);
        for (i, (a, b, n)) in [(-6.0f32, 22.6f32, 7), (-22.6, -8.0, 4)].into_iter().enumerate() {
            m.joint(SPOOL[i], AXLE.into(), |m| {
                let w = (b - a) / n as f32;
                for t in 0..n {
                    let x = a + w * (t as f32 + 0.5);
                    let r = 15.0 + 1.3 * (m.s.h(600 + (i * 10 + t) as i64) - 0.5);
                    let nest = (t + i) % 3 == 1;
                    m.lathe([x, y, z], [1.0, 0.0, 0.0], &[[r - 1.6, -w * 0.5], [r, -w * 0.3], [r, w * 0.3], [r - 1.6, w * 0.5]], 11, if nest { "nest" } else { "board_concrete" }, if nest { W } else { hx(COILS[(t + 2 * i) % 6]) });
                }
            });
        }
        // the crank it is turned by, and on the other side the wheel that does not let it go back
        m.round([-34.6, y, z], [-32.0, y, z], 9.4, 9.4, 12, k.joint, W);
        m.round([-37.6, y + 6.8, z], [-34.0, y + 6.8, z], 1.7, 1.7, 7, "brass", W);
        m.taper([-34.0, y - 8.0, z], [-34.0, y - 2.0, z], [2.0, 9.0], [2.0, 5.0], 0.0, k.plate, k.coat);
        m.cog([33.0, y, z], [1.0, 0.0, 0.0], 9.0, 2.6, 13, "brass", OILED);
    });

    // ---- the leather they are laid against. It breathes
    m.joint(BREAST, [0.0, 68.0, -9.0], |m| {
        m.taper([0.0, 51.0, -8.4], [0.0, 85.0, -8.4], [22.0, 3.0], [24.0, 3.0], 0.0, k.joint, W);
        for i in 0..5 {
            let y = 54.6 + i as f32 * 6.7;
            let w = [10.4, 12.0, 12.8, 13.0, 11.6][i];
            let r = [3.3, 3.7, 3.8, 3.7, 3.2][i];
            // (worn, in the middle, by one and all)
            m.horn(&[[-w, y, -10.6], [-w * 0.7, y, -11.4], [-w * 0.3, y - 0.3, -11.8 + 0.5]], &[r * 0.62, r, r * 1.02], 7, "leather", hx(0xA87C62));
            m.horn(&[[-w * 0.3, y - 0.3, -11.3], [w * 0.3, y - 0.3, -11.3]], &[r * 0.98], 7, "leather", hx(0x6A4838));
            m.horn(&[[w * 0.3, y - 0.3, -11.3], [w * 0.7, y, -11.4], [w, y, -10.6]], &[r * 1.02, r, r * 0.62], 7, "leather", hx(0xA87C62));
        }
        for q in LR {
            m.taper(at(q, 8.6, 84.0, -8.6), at(q, 9.6, 97.0, 2.0), [3.4, 0.8], [2.8, 0.8], 0.0, "leather", hx(0x8A6450));
            m.b(q * 8.6, 83.6, -9.8, 4.2, 2.4, 1.2, "brass");
            // (and springs, down to the ribs)
            m.horn(&[at(q, 10.0, 56.0, -8.6), at(q, 17.0, 54.0, -10.0), at(q, 23.0, 53.4, -12.0)], &[1.1], 5, "ribbed", W);
        }
    });
    collar(m, &k, on);

    // ---- both arms, held open
    for (i, q) in LR.into_iter().enumerate() {
        let w = at(q, 33.0, 63.0, -27.0);
        m.limbed(HUG[i], [at(q, SHOULDER.x, SHOULDER.y, SHOULDER.z), at(q, 50.0, 73.0, -15.0), w], 4.3, &k, |m| hand(m, &k, i, q, w));
    }
    head(m, &k, on);

    // ---- one that goes in after the end of it: a wheel for the wire to run on, a hook, and a blade
    m.limbed(HOOKED, [[-31.0, 108.0, 6.0], [-44.0, 116.0, -23.0], OVER[0].to_array()], 2.6, &k, |m| {
        let [x, y, z] = OVER[0].to_array();
        for q in LR {
            m.taper([x + q * 1.7, y + 1.4, z], [x + q * 1.7, y - 6.6, z], [0.6, 3.6], [0.6, 2.4], 0.0, k.joint, W);
        }
        m.joint(WHEEL[0], [x, y - 4.6, z], |m| sheave(m, [x, y - 4.6, z], 3.2));
        m.joint(BARB, [x, y - 7.0, z], |m| {
            m.horn(&[[x, y - 6.0, z], [x, y - 10.0, z], [x + 0.2, y - 13.6, z]], &[0.7, 0.55, 0.45], 5, "brushed", W);
            m.horn(&[[x + 0.2, y - 13.6, z], [x + 0.2, y - 15.0, z - 0.6], [x + 0.2, y - 14.8, z - 2.0], [x + 0.2, y - 13.4, z - 2.2]], &[0.45, 0.42, 0.36, 0.12], 5, "brushed", W);
        });
        m.joint(KNIFE, [x - 2.2, y - 6.0, z], |m| {
            m.round([x - 2.8, y - 6.0, z], [x - 1.6, y - 6.0, z], 1.0, 1.0, 6, "brass", W);
            m.taper([x - 2.2, y - 5.6, z + 0.4], [x - 2.2, y - 5.0, z + 8.0], [0.4, 2.0], [0.24, 0.5], 0.0, "brushed", W);
        });
    });
    // ---- and one for the cell, from below
    let w = [34.0, 60.0, -26.0];
    m.limbed(TONGS, [[47.0, 62.0, -6.0], [52.0, 41.0, -24.0], w], 2.5, &k, |m| {
        let [x, y, z] = w;
        m.round([x, y, z], [x, y - 2.6, z], 1.9, 1.7, 7, k.joint, W);
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(PINCH[i], [x + q * 1.2, y - 2.6, z], |m| {
                m.horn(&[[x + q * 1.2, y - 2.6, z], [x + q * 3.6, y - 5.2, z], [x + q * 3.4, y - 9.0, z], [x + q * 2.6, y - 11.4, z]], &[0.9, 0.85, 0.7, 0.5], 5, "blued", W);
                m.taper([x + q * 2.9, y - 8.6, z], [x + q * 2.5, y - 11.6, z], [0.7, 2.6], [0.6, 2.2], 0.0, "rubber", RUB);
            });
        }
    });

    // ---- the wire, over their head and its own shoulder, through the comb, and on to the drum
    m.joint(ROPE[0], [0.0, 82.0, -30.0], |m| twist(m, Vec3::new(0.0, 82.0, -30.0), Vec3::new(0.0, 92.0, -30.0), 1.0, 0.8));
    let (a, b) = (OVER[0] + Vec3::new(0.0, -4.6, -3.2), OVER[1] + Vec3::new(0.0, 0.0, -4.0));
    m.joint(ROPE[1], a.into(), |m| twist(m, a, b, 4.0, 0.8));
    let (a, b) = (OVER[1] + Vec3::Y * 4.0, OVER[2] + Vec3::Y * 4.0);
    m.joint(ROPE[2], a.into(), |m| twist(m, a, b, 2.0, 0.8));
    let (a, b) = (OVER[2] + Vec3::Z * 4.0, COMB);
    m.joint(ROPE[3], a.into(), |m| twist(m, a, b, 2.0, 0.8));
    for (i, id) in FAN.into_iter().enumerate() {
        let o = COMB + Vec3::X * (i as f32 - 1.5) * 2.0;
        m.joint(id, o.into(), |m| m.horn(&[o.into(), (o - Vec3::Y * 38.0).into()], &[0.42], 4, "rubber", hx(HUES[i])));
    }
    let t = OVER[0] + Vec3::new(0.0, -7.6, -1.6);
    m.joint(TAIL, t.into(), |m| {
        twist(m, t, t - Vec3::Y * 7.0, 0.6, 0.7);
        m.round((t - Vec3::Y * 6.6).into(), (t - Vec3::Y * 8.6).into(), 1.3, 1.0, 6, "brass", W);
    });

    // ---- what they have in the small of their back, all of them: it is drawn against the leather, and is seen when it is theirs
    let o = Vec3::new(0.0, 74.0, -15.4);
    m.joint(HATCH, o.into(), |m| {
        let [x, y, z] = o.to_array();
        for q in LR {
            m.t(x + q * 3.5, y - 4.6, z, 0.9, 9.2, 1.6, "brushed", W);
            m.t(x, y + q * 4.2 - 0.4, z, 7.6, 0.9, 1.6, "brushed", W);
        }
        m.pic(x, y - 4.0, z + 0.3, 6.6, 8.0, [0.0; 3], "nest", W);
        m.glow(x - 2.2, y - 3.6, z + 0.1, 0.8, 0.8, 0.5, "lamp_white", hx(0x60FF90));
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(LEAF[i], [x + q * 3.3, y, z - 0.6], |m| {
                m.t(x + q * 1.65, y - 4.0, z - 0.8, 3.2, 8.0, 0.5, "steel", W);
                m.b(x + q * 1.5, y - 2.8, z - 1.1, 1.6, 0.4, 0.3, "steel_dark");
                m.b(x + q * 1.5, y + 2.0, z - 1.1, 1.6, 0.4, 0.3, "steel_dark");
            });
        }
    });
    for (id, o) in [(CELL, Vec3::new(34.0, 49.0, -26.0)), (SPARE, SHELF)] {
        m.joint(id, o.into(), |m| cell(m, &k, o, if id == CELL { 0x60FF90 } else { 0xFFC040 }));
    }
}

/// What they go by, as large as a fist, with a lamp on it that says how much is left.
fn cell(m: &mut M, k: &Skin, o: Vec3, lamp: u32) {
    let [x, y, z] = o.to_array();
    m.t(x, y - 2.6, z, 4.4, 5.0, 3.0, "plastic", if k.kuro { hx(0x24262C) } else { hx(0x4A5A50) });
    m.b(x, y + 2.4, z, 2.6, 0.6, 1.6, "copper");
    m.b(x, y - 1.0, z - 1.6, 3.2, 1.8, 0.4, "steel_dark");
    m.glow(x - 0.8, y - 0.5, z - 1.9, 0.8, 0.8, 0.3, "lamp_white", hx(lamp));
}
/// A wheel with a groove in it, on its side.
fn sheave(m: &mut M, at: [f32; 3], r: f32) {
    m.lathe(at, [1.0, 0.0, 0.0], &[[0.0, -1.1], [r, -1.1], [r * 0.8, -0.2], [r * 0.8, 0.2], [r, 1.1], [0.0, 1.1]], 9, "brass", OILED);
    m.round([at[0] - 1.7, at[1], at[2]], [at[0] + 1.7, at[1], at[2]], r * 0.3, r * 0.3, 6, "steel_dark", W);
    m.b(at[0], at[1] - r * 0.62, at[2], 2.5, r * 1.24, 0.6, "steel_dark");
}

/// The hand of one of the two large arms: broad, and padded, with a thumb.
fn hand(m: &mut M, k: &Skin, i: usize, q: f32, [x, y, z]: [f32; 3]) {
    m.taper([x + q * 1.0, y, z], [x - q * 6.6, y, z - 0.4], [3.0, 6.6], [2.6, 8.4], 90.0, k.plate, k.coat);
    m.taper([x - q * 0.6, y, z + 1.6], [x - q * 7.4, y, z + 1.4], [1.6, 6.0], [1.4, 7.4], 90.0, "leather", hx(0x9A7258));
    m.joint(MITT[i], [x - q * 6.6, y, z], |m| {
        for n in 0..3 {
            let d = (n as f32 - 1.0) * 2.7;
            m.horn(&[[x - q * 6.4, y + d, z], [x - q * 9.8, y + d * 1.1, z - 0.8], [x - q * 13.0, y + d * 1.06, z + 0.4], [x - q * 15.4, y + d, z + 2.4]], &[1.5, 1.35, 1.2, 0.8], 6, k.bone, k.tint);
            m.round([x - q * 9.8, y + d * 1.1 - 1.2, z - 0.8], [x - q * 9.8, y + d * 1.1 + 1.2, z - 0.8], 1.5, 1.5, 6, k.joint, W);
        }
    });
    // (it is on the wrong side. That is where it was wanted)
    m.joint(THUMB[i], [x - q * 4.4, y - 4.0, z], |m| {
        m.horn(&[[x - q * 4.4, y - 3.6, z], [x - q * 7.6, y - 7.0, z - 1.0], [x - q * 10.4, y - 8.8, z - 0.4], [x - q * 12.6, y - 9.2, z + 1.6]], &[1.9, 1.6, 1.5, 1.1], 6, k.bone, k.tint);
        m.round([x - q * 11.8, y - 9.2, z + 0.6], [x - q * 13.0, y - 9.3, z + 2.4], 1.5, 1.3, 7, "leather", hx(0x7A5A48));
        m.round([x - q * 7.6, y - 8.6, z - 1.0], [x - q * 7.6, y - 5.4, z - 1.0], 1.7, 1.7, 6, k.joint, W);
    });
}

/// What it looks with: a hood, and in the hood a lens, and next to that a lamp. It looks over their shoulder at what its hands are doing.
fn head(m: &mut M, k: &Skin, on: bool) {
    let (a, b, c) = (Vec3::new(-4.0, 110.0, 20.0), Vec3::new(-13.0, 121.0, 0.0), Vec3::new(-14.0, 110.0, -18.0));
    m.joint(NAPE[0], a.into(), |m| {
        m.round((a - Vec3::X * 3.2).into(), (a + Vec3::X * 3.2).into(), 3.0, 3.0, 8, k.joint, W);
        m.spine(a.into(), b.into(), 6, 3.4, [0.0, 1.0, 0.4], 2.4, k.bone, k.tint);
        m.joint(NAPE[1], b.into(), |m| {
            m.round((b - Vec3::X * 2.6).into(), (b + Vec3::X * 2.6).into(), 2.4, 2.4, 8, k.joint, W);
            m.spine(b.into(), c.into(), 5, 2.9, [0.0, 1.0, -0.6], 2.0, k.bone, k.tint);
            m.hose((b + Vec3::new(1.6, 0.0, 1.0)).into(), (c + Vec3::new(1.0, 1.4, 4.0)).into(), 3.0, 0.7, k.hose, RUB);
            m.joint(NAPE[2], c.into(), |m| {
                let [x, y, z] = c.to_array();
                // (drawn looking to the front)
                m.lathe([x, y, z + 4.6], [0.0, 0.0, -1.0], &[[0.0, 0.0], [3.4, 0.6], [5.6, 3.6], [6.6, 8.0], [7.0, 12.0], [6.2, 12.2], [5.2, 7.0], [0.0, 6.0]], 9, k.plate, k.coat);
                m.taper([x, y + 6.0, z + 1.0], [x, y + 7.4, z - 9.4], [11.0, 1.2], [8.0, 0.8], 0.0, k.plate, k.coat.scale(0.9));
                m.round([x, y - 0.6, z - 1.0], [x, y - 0.6, z - 3.0], 3.7, 3.3, 9, "brass", W);
                m.decal([[x + 2.7, y + 2.1, z - 3.1], [x + 2.7, y - 3.3, z - 3.1], [x - 2.7, y - 3.3, z - 3.1], [x - 2.7, y + 2.1, z - 3.1]], "lens", W);
                for q in LR {
                    let at = [x + q * 4.0, y + 2.4, z - 2.6];
                    if on { m.glow(at[0], at[1], at[2], 1.4, 1.4, 1.0, "lamp_warm", hx(0xFFE0B0)) } else { m.b(at[0], at[1], at[2], 1.4, 1.4, 1.0, "glass_dark") }
                }
            });
        });
    });
}

/// A drawer that they are pulled in on: two rods, a bar between them, and on that a post with a collar.
fn collar(m: &mut M, k: &Skin, on: bool) {
    let n = NECK;
    let z = -8.0;
    m.joint(DRAWER, [0.0, 90.0, z], |m| {
        for q in LR {
            m.round(at(q, 27.0, 90.0, z - 2.0), at(q, 27.0, 90.0, 34.0), 2.0, 2.0, 7, "brushed", W);
            m.round(at(q, 27.0, 90.0, z - 2.6), at(q, 27.0, 90.0, z + 1.6), 3.0, 3.0, 8, k.joint, W);
        }
        m.round([-27.0, 90.0, z], [27.0, 90.0, z], 1.7, 1.7, 7, k.bone, k.tint);
        m.round([-16.5, 68.0, z], [-16.5, 90.0, z], 2.7, 2.7, 8, k.plate, k.coat);
        m.round([-16.5, 87.0, z], [-16.5, 93.0, z], 3.6, 3.6, 8, k.joint, W);
        m.joint(RISER, [-16.5, 90.0, z], |m| {
            m.round([-16.5, 69.0, z], [-16.5, 95.0, z], 1.7, 1.7, 7, "brushed", W);
            m.horn(&[[-16.5, 93.0, z], [-16.0, 95.0, z - 2.0], [-12.0, 94.0, z - 6.0], [-9.6, 91.0, z - 8.6]], &[2.3, 2.1, 1.9, 1.7], 6, k.bone, k.tint);
            m.round([-10.6, 93.6, z - 8.0], [-8.4, 88.0, z - 9.4], 1.3, 1.3, 6, "brass", W);
        });
    });
    // (the rope is there from the start, and not to be seen)
    m.joint(HOIST, [-9.0, 91.0, -17.0], |m| m.horn(&[[-9.0, 91.0, -17.0], [-9.0, 81.0, -17.0]], &[0.7], 5, "cable_black", W));
    m.joint(COLLAR, n.into(), |m| {
        let [x, y, z] = n.to_array();
        let y = y - 1.4;
        m.horn(&[[x - 9.2, y, z + 4.0], [x - 6.0, y, z + 6.4], [x, y, z + 7.2], [x + 5.0, y, z + 6.4]], &[1.5, 1.6, 1.6, 1.3], 6, k.joint, W);
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(JAW[i], [x + q * 5.0, y, z + 6.0], |m| {
                m.horn(&[[x + q * 5.0, y, z + 6.0], [x + q * 7.0, y, z + 1.6], [x + q * 6.4, y, z - 3.6], [x + q * 3.0, y, z - 6.8], [x + q * 0.6, y, z - 7.2]], &[1.4, 1.9, 1.9, 1.6, 0.9], 7, "leather", hx(0x8A6450));
                m.round([x + q * 5.0, y - 1.8, z + 6.0], [x + q * 5.0, y + 1.8, z + 6.0], 1.5, 1.5, 6, "brass", W);
                m.horn(&[[x + q * 7.8, y, z + 4.0], [x + q * 8.8, y, z - 1.0], [x + q * 6.6, y, z - 6.0]], &[0.5], 4, "brass", W);
            });
        }
        // rollers, on the inside of it: they turn, and whoever is in it goes round
        for (i, a) in [0.0f32, 120.0, 240.0].into_iter().enumerate() {
            let (s, c) = a.to_radians().sin_cos();
            let o = [x + s * 4.4, y, z + c * 4.4];
            m.joint(ROLL[i], o, |m| {
                m.round([o[0], y - 1.5, o[2]], [o[0], y + 1.5, o[2]], 1.2, 1.2, 6, "rubber", hx(0x50525A));
                m.b(o[0] + 0.9, y - 1.0, o[2], 0.6, 2.0, 0.6, "brass");
            });
        }
        if on {
            m.glow(x, y + 1.7, z + 7.2, 1.6, 0.7, 1.0, "lamp_white", hx(0xFF4030));
        }
    });
}

/// A backbone, and ribs round the drum, and what the arms hang from.
fn chest(m: &mut M, k: &Skin) {
    m.taper([0.0, 0.0, 12.0], [0.0, 3.4, 12.0], [110.0, 76.0], [104.0, 70.0], 0.0, "steel_dark", W);
    m.b(0.0, 3.4, 12.0, 98.0, 0.8, 64.0, if k.tier == 0 { "rust_plate" } else { "scorched" });
    m.b(0.0, 1.0, -25.4, 96.0, 1.9, 0.9, "hazard");
    m.b(0.0, 4.2, -15.0, 34.0, 0.5, 14.0, "bio_grate");
    for q in LR {
        m.b(0.0, 4.2, -15.0 + q * 8.0, 38.0, 1.3, 2.0, k.joint);
        m.b(q * 18.0, 4.2, -15.0, 2.0, 1.3, 14.0, k.joint);
    }
    m.taper([0.0, 3.8, 38.0], [0.0, 16.0, 38.0], [30.0, 18.0], [14.0, 10.0], 0.0, k.plate, k.coat);
    // (the further in the darker, and what comes round to the front has worn bright: or nobody could tell its arms from its ribs)
    let (inner, side) = (k.tint.mul(hx(0x94806E)), k.tint.mul(hx(0xC4B4A4)));
    m.spine([0.0, 12.0, 38.0], [0.0, 106.0, 34.0], 12, 7.4, [0.0, 0.0, 1.0], 1.6, k.bone, inner);
    // (they come round further the higher they are: below them it is open, and one sees what is in there)
    let open = [62.0f32, 52.0, 43.0, 34.0, 26.0, 21.0];
    let (wide, deep) = ([37.0f32, 41.0, 44.0, 45.0, 44.0, 41.0], [56.0f32, 57.0, 58.0, 58.0, 57.0, 55.0]);
    let ends: Vec<[f32; 3]> = (0..6).map(|i| { let a = open[i].to_radians(); [a.sin() * wide[i], 17.0 + i as f32 * 12.2, 39.0 - (1.0 + a.cos()) * 0.5 * deep[i]] }).collect();
    for i in 0..6 {
        let y = 24.0 + i as f32 * 11.6;
        m.rib([0.0, y, 39.0], wide[i], deep[i], y - ends[i][1], 2.8, open[i], k.bone, inner.scale(0.92 + 0.02 * i as f32));
    }
    for q in LR {
        // ---- what the ribs end in, from the lowest of them up to the collarbone
        let mut edge: Vec<[f32; 3]> = ends.iter().map(|e| [q * e[0], e[1], e[2]]).collect();
        edge.insert(0, [q * 33.0, 11.0, 3.0]);
        edge.push([q * 11.0, 88.0, -9.0]);
        edge.push([q * 9.0, 99.0, 4.0]);
        m.horn(&edge, &[1.2, 2.2, 2.4, 2.5, 2.6, 2.8, 3.0, 2.8, 2.2], 7, k.bone, k.tint.scale(1.06));
        for e in &ends {
            m.round([q * e[0], e[1] - 2.2, e[2] - 0.6], [q * e[0], e[1] + 2.2, e[2] - 0.6], 3.2, 3.2, 7, k.joint, W);
            m.bolts([q * e[0], e[1], e[2] - 3.4], [q * e[0], e[1], e[2] - 3.4], 1, 1.8, [0.0, 0.0, -1.0]);
        }
        // ---- collarbones, and the sockets of the arms
        m.horn(&[[q * 2.0, 104.0, 35.0], [q * 18.0, 106.0, 28.0], [q * 32.0, 104.0, 14.0], [q * 39.0, 97.0, 0.0]], &[4.2, 3.6, 3.8, 4.8], 7, k.bone, side);
        // (three plates over the shoulder, each a little under the one before)
        for (i, (a, b)) in [(132.0f32, 78.0f32), (92.0, 38.0), (52.0, -4.0)].into_iter().enumerate() {
            let r = 9.4 - 0.7 * i as f32;
            let on = |d: f32, r: f32| at(q, SHOULDER.x + d.to_radians().cos() * r, SHOULDER.y + d.to_radians().sin() * r, SHOULDER.z + 1.0 - i as f32);
            m.taper(on(a, r), on(b, r + 0.9), [1.7, 17.0 - 2.0 * i as f32], [1.3, 14.0 - 2.4 * i as f32], 0.0, k.plate, k.coat.scale(1.0 - 0.06 * i as f32));
        }
        m.round(at(q, 34.6, 94.0, -4.0), at(q, 37.0, 94.0, -4.0), 5.0, 5.0, 9, k.joint, W);
        // ---- it stands on two feet, like anybody
        m.bone(at(q, 44.0, 6.0, 4.0), at(q, 45.0, 50.0, 12.0), 4.2, k.bone, side);
        m.bone(at(q, 45.0, 50.0, 12.0), at(q, 39.0, 94.0, 2.0), 3.8, k.bone, side);
        m.round(at(q, 42.0, 50.0, 12.0), at(q, 48.6, 50.0, 12.0), 4.4, 4.4, 8, k.joint, W);
        m.taper(at(q, 44.0, 3.8, 2.0), at(q, 44.0, 11.0, 4.0), [13.0, 22.0], [8.0, 9.0], 0.0, k.joint, W);
        m.taper(at(q, 47.6, 16.0, 3.0), at(q, 48.6, 44.0, 8.0), [2.0, 7.0], [1.6, 5.0], 0.0, k.plate, k.coat);
        m.gut(&[at(q, 30.0, 4.0, 42.0), at(q, 34.0, 30.0, 45.0), at(q, 26.0, 60.0, 45.0), at(q, 12.0, 88.0, 43.0), at(q, 8.0, 104.0, 36.0)], 1.8, k.hose, RUB);
        // ---- the sleeves of the drawer
        m.round(at(q, 27.0, 90.0, 36.0), at(q, 27.0, 90.0, -4.0), 3.1, 3.1, 8, k.plate, k.coat);
        m.round(at(q, 27.0, 90.0, -1.0), at(q, 27.0, 90.0, -5.0), 3.9, 3.9, 8, k.joint, W);
        m.bone(at(q, 28.0, 92.0, 20.0), at(q, 25.0, 103.0, 21.0), 2.0, k.bone, inner);
        m.bone(at(q, 28.0, 90.0, 0.0), at(q, 36.0, 96.0, 4.0), 2.0, k.bone, inner);
        // ---- and where the axle turns
        m.taper(at(q, 28.6, 3.8, 13.0), at(q, 28.6, 42.0, 13.0), [4.6, 22.0], [3.6, 8.0], 0.0, k.joint, W);
        m.round(at(q, 27.0, 46.0, 13.0), at(q, 30.6, 46.0, 13.0), 5.4, 5.4, 9, k.plate, k.coat);
        m.bolts(at(q, 31.0, 20.0, 8.0), at(q, 31.0, 20.0, 18.0), 2, 1.5, [q, 0.0, 0.0]);
    }
    // ---- over the top of it, what the wire goes over
    m.horn(&[[7.0, 103.0, 30.0], [7.0, 118.0, 22.0], [7.4, 128.4, 8.0], [7.4, 130.6, -6.0], [6.6, 129.6, -18.0], [6.0, 127.0, -26.0]], &[3.0, 2.6, 2.4, 2.2, 2.0, 1.4], 7, k.bone, k.tint);
    for (i, o) in OVER.into_iter().enumerate().skip(1) {
        for q in LR {
            m.taper([o.x + q * 1.9, o.y + 6.0, o.z], [o.x + q * 1.9, o.y - 1.4, o.z], [0.7, 4.0], [0.7, 2.6], 0.0, k.joint, W);
        }
        m.joint(WHEEL[i], o.into(), |m| sheave(m, o.into(), 4.0));
    }
    // a comb, for it is to lie side by side
    let c = COMB;
    m.horn(&[[c.x + 10.0, c.y + 1.2, c.z + 0.4], [c.x + 13.0, c.y + 3.0, 6.0], [c.x + 12.0, c.y + 4.0, 24.0]], &[1.3, 1.4, 1.6], 6, k.bone, k.tint);
    m.taper([c.x - 9.0, c.y + 1.4, c.z], [c.x + 11.0, c.y + 1.4, c.z], [2.0, 1.6], [2.0, 1.6], 0.0, "bio_bone", W);
    for i in 0..11 {
        let x = c.x - 8.0 + i as f32 * 1.6;
        m.taper([x, c.y + 1.0, c.z], [x, c.y - 5.0, c.z - 0.6], [0.6, 1.0], [0.3, 0.4], 0.0, "bio_bone", IVORY);
    }
}

/// What it is driven by, what it counts with, and what has been left there.
fn works(m: &mut M, k: &Skin, on: bool) {
    let [_, y, z] = AXLE.to_array();
    // ---- an engine, standing, no larger than it has to be: a cylinder, a rod out of it, and another from that to the crank
    m.taper([-38.0, 3.8, z], [-38.0, 7.0, z], [13.0, 15.0], [11.0, 13.0], 0.0, k.joint, W);
    m.round([-38.0, 6.0, z], [-38.0, 20.0, z], 5.4, 5.4, 10, k.plate, k.coat);
    m.round([-38.0, 18.6, z], [-38.0, 21.0, z], 6.2, 6.2, 10, "brass", OILED);
    m.gut(&[[-43.0, 10.0, z + 2.0], [-47.0, 14.0, z + 10.0], [-44.0, 22.0, z + 20.0], [-32.0, 24.0, z + 30.0]], 1.5, "copper", W);
    let h = y + 6.8 - CONROD;
    m.joint(CROSS, [-38.0, h, z], |m| {
        m.round([-38.0, 20.0, z], [-38.0, h, z], 1.3, 1.3, 6, "brushed", W);
        m.round([-39.8, h, z], [-35.6, h, z], 1.8, 1.8, 7, "brass", W);
    });
    m.joint(ROD, [-37.0, h, z], |m| {
        m.taper([-37.0, h, z], [-37.0, h + CONROD, z], [1.2, 2.2], [1.2, 2.8], 0.0, "brushed", W);
        m.round([-38.0, h + CONROD, z], [-36.0, h + CONROD, z], 2.5, 2.5, 8, k.joint, W);
    });
    // ---- shoes for the rims of it, and a dog for the cog
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(SHOE[i], at(q, 24.0, 9.0, 0.0), |m| {
            let on = |a: f32, r: f32| at(q, 24.0, y + r * a.to_radians().sin(), z - r * a.to_radians().cos());
            m.round(at(q, 21.6, 9.0, 0.0), at(q, 26.4, 9.0, 0.0), 2.0, 2.0, 7, "brass", W);
            m.horn(&[at(q, 24.0, 9.0, 0.0), at(q, 24.0, 13.0, -9.0), on(-46.0, 31.0), on(-22.0, 31.0), on(-4.0, 30.6)], &[1.8, 1.7, 1.6, 1.4, 1.0], 6, k.joint, W);
            for a in [-50.0f32, -36.0, -22.0] {
                m.taper(on(a, 28.2), on(a + 12.0, 28.2), [2.0, 3.4], [2.0, 3.4], 0.0, "leather", hx(0x5A4438));
            }
        });
        m.taper(at(q, 24.0, 3.8, 0.0), at(q, 24.0, 9.0, 0.0), [6.0, 6.0], [3.4, 3.4], 0.0, k.joint, W);
    }
    m.joint(PAWL, [35.0, y + 16.0, z - 10.0], |m| {
        m.taper([33.0, y + 16.0, z - 10.0], [33.0, y + 8.6, z - 3.4], [1.8, 2.6], [1.4, 1.0], 0.0, "blued", W);
        m.round([31.0, y + 16.0, z - 10.0], [37.0, y + 16.0, z - 10.0], 1.1, 1.1, 6, "brass", W);
    });
    m.taper([36.0, y + 16.0, z - 10.0], [43.0, y + 8.0, z - 2.0], [2.0, 2.0], [2.4, 2.4], 0.0, k.joint, W);
    // ---- the measure: a rule as tall as somebody, and a pointer that goes up it. Above eight there is not much
    let x = 51.0;
    m.taper([x, 3.8, -14.0], [x, 9.0, -14.0], [9.0, 9.0], [5.0, 5.0], 0.0, k.joint, W);
    m.taper([x, 8.0, -13.0], [x, 98.0, -13.0], [3.6, 1.2], [3.6, 1.2], 0.0, "plaster_cream", hx(0xE0D4B8));
    for q in LR {
        m.b(x + q * 2.2, 8.0, -13.0, 0.9, 90.0, 1.8, "brass");
    }
    for i in 0..21 {
        let y = 14.0 + i as f32 * 4.0;
        m.t(x + 0.9, y - 0.2, -13.7, if i % 10 == 0 { 3.0 } else if i % 2 == 0 { 1.8 } else { 1.0 }, 0.45, 0.2, "cast_black", W);
    }
    for i in 0..7 {
        // (whoever got further than the others has a name on it)
        let y = 58.0 + 36.0 * m.s.h(640 + i);
        m.r(x - 3.2, y, -13.9, 3.4, 1.4, 0.2, [0.0, 0.0, 24.0 * (m.s.h(650 + i) - 0.5)], "paper", W);
    }
    m.taper([x - 2.6, 97.0, -13.0], [x + 2.6, 97.0, -13.0], [2.4, 2.4], [2.4, 2.4], 0.0, "brass", W);
    m.joint(MARK, [x, 14.0, -14.6], |m| {
        m.taper([x + 5.0, 14.0, -14.6], [x - 1.8, 14.0, -14.8], [3.4, 0.8], [0.4, 0.5], 0.0, "plaster_red", hx(0xE04030));
        m.round([x + 3.6, 14.0, -15.4], [x + 3.6, 14.0, -13.0], 1.3, 1.3, 6, "brass", W);
    });
    // a dial with two hands, one for the metres and one for the hundreds
    let g = Vec3::new(x, 103.0, -14.0);
    m.round((g + Vec3::Z * 1.6).into(), (g - Vec3::Z * 0.6).into(), 5.4, 5.2, 11, "brass", OILED);
    m.decal([[x + 4.0, 107.0, -14.7], [x + 4.0, 99.0, -14.7], [x - 4.0, 99.0, -14.7], [x - 4.0, 107.0, -14.7]], "gauges", W);
    if let Some(q) = m.q.last_mut() {
        q.uv = q.uv.map(|v| (v * 13.0 + 2.0) / 32.0);
    }
    for (i, long) in [3.6f32, 2.3].into_iter().enumerate() {
        let z = -15.0 - 0.3 * i as f32;
        m.joint(NEEDLE[i], [x, 103.0, z], |m| m.taper([x, 102.2, z], [x, 103.0 + long, z], [0.6, 0.2], [0.24, 0.2], 0.0, "steel_dark", if i == 0 { hx(0x303038) } else { hx(0xC03020) }));
    }
    // ---- a shelf, for one that has been somebody's and will be somebody's again
    m.taper([SHELF.x, 3.8, SHELF.z], [SHELF.x, SHELF.y - 3.4, SHELF.z], [5.0, 5.0], [3.0, 3.0], 0.0, k.bone, k.tint);
    m.taper([SHELF.x, SHELF.y - 3.8, SHELF.z], [SHELF.x, SHELF.y - 2.6, SHELF.z], [7.4, 6.0], [8.4, 7.0], 0.0, "brass", OILED);
    // ---- the post the arm with the tongs is on
    m.bone([46.0, 9.0, 0.0], [47.6, 58.0, -5.0], 2.8, k.bone, k.tint);
    m.round([44.6, 62.0, -6.0], [49.6, 62.0, -6.0], 3.2, 3.2, 8, k.joint, W);
    // ---- and what has been left there: a basket with what was too short for the drum, wound up into balls; and what somebody has begun to knit of it
    let b = Vec3::new(-44.0, 3.8, -15.0);
    m.lathe(b.into(), [0.0, 1.0, 0.0], &[[0.0, 0.0], [5.4, 0.0], [8.0, 8.0], [8.4, 9.0], [7.4, 9.0], [6.4, 4.0], [0.0, 4.0]], 10, "sackcloth", hx(0xC8A070));
    for (i, (x, z, c)) in [(-3.0f32, 1.4f32, 0usize), (3.2, 2.2, 2), (0.6, -3.4, 3), (0.4, 0.6, 1)].into_iter().enumerate() {
        let (r, o) = (3.4 - 0.2 * i as f32, b + Vec3::new(x, 8.0 + if i == 3 { 3.4 } else { 0.0 }, z));
        m.lathe(o.into(), [0.3, 1.0, 0.4 - 0.3 * i as f32], &[[0.0, -r], [r * 0.7, -r * 0.7], [r, 0.0], [r * 0.7, r * 0.7], [0.0, r]], 8, "ribbed", hx(HUES[c]).mix(W, 0.2));
    }
    // (two needles, a row on one of them, and the rest of it hanging down)
    let n = Vec3::new(-29.0, 57.0, -18.0);
    m.taper((n + Vec3::new(-7.0, 1.6, -0.6)).into(), (n + Vec3::new(7.4, 0.6, 0.4)).into(), [0.6, 0.6], [0.5, 0.5], 0.0, "bio_bone", IVORY);
    m.taper((n + Vec3::new(-5.0, -3.6, -1.2)).into(), (n + Vec3::new(7.0, 3.6, 0.0)).into(), [0.6, 0.6], [0.5, 0.5], 0.0, "bio_bone", IVORY);
    m.film([(n + Vec3::new(5.0, 0.8, -0.2)).into(), (n + Vec3::new(5.6, -13.0, 0.6)).into(), (n + Vec3::new(-4.4, -15.0, -0.4)).into(), (n + Vec3::new(-5.0, 1.4, -0.4)).into()], "cable_red", W);
    m.gut(&[(n + Vec3::new(-4.4, -15.0, -0.4)).into(), (n + Vec3::new(-7.0, -24.0, -1.0)).into(), (n + Vec3::new(-9.0, -34.0, 0.0)).into(), (b + Vec3::new(3.0, 10.0, 2.0)).into()], 0.4, "rubber", hx(HUES[0]));
    for q in LR {
        // (it has light in it, so that whoever looks can see how much there is by now)
        m.horn(&[at(q, 2.0, 93.0, 34.0), at(q, 12.0, 91.0, 27.0), at(q, 15.0, 85.0, 14.0), at(q, 15.0, 80.0, 7.0)], &[1.0], 5, k.joint, W);
        m.caged(at(q, 15.0, 77.0, 7.0), 2.8, hx(0xFFB060), on);
    }
    m.round([7.2, 129.0, -13.0], [7.0, 124.0, -13.0], 0.6, 0.6, 5, "steel_dark", W);
    if on {
        m.caged([7.0, 121.0, -13.0], 2.6, hx(0xFF9050), true);
        m.caged([-46.0, 84.0, 8.0], 2.4, hx(0xFF6030), true);
        m.quick(Motion::Fall { by: 60.0, every: 3.3, at: 0.1 }, [2.0, 66.0, -20.0], |m| m.t(2.0, 66.0, -20.0, 0.45, 1.0, 0.45, "asphalt", hx(0x3A2A20)));
    } else {
        m.caged([7.0, 121.0, -13.0], 2.6, W, false);
        m.caged([-46.0, 84.0, 8.0], 2.4, W, false);
    }
}
/// How long the rod is from the crosshead to the crank.
const CONROD: f32 = 16.0;

// ---- the beats
const TAKE: u8 = 1;
const TURN: u8 = 2;
const EMBRACE: u8 = 3;
const FACE: u8 = 4;
const SEAM: u8 = 5;
const OPEN: u8 = 6;
const DARK: u8 = 7;
const FETCH: u8 = 8;
const WARM: u8 = 9;
const PUT: u8 = 10;
const FISH: u8 = 11;
const DRAW: u8 = 12;
const STICK: u8 = 13;
const HAUL: u8 = 14;
const BRAKE: u8 = 15;
const CUT: u8 = 16;
const SHUT: u8 = 17;
const PAT: u8 = 18;
const LOOSE: u8 = 19;
const LET: u8 = 20;
const LAY: u8 = 21;
const FEED: u8 = 22;
const STOCK: u8 = 23;
/// What stands in `Beat::arg` of whatever has to do with the wire: which length of it this is (two bits), whether there are four of those or three,
/// and which limb it was in that comes out just now (two bits). And that there is somebody there
const FOUR: u8 = 4;
const SOUL: u8 = 128;
/// So often the drum goes round for all of it. (A whole number: then it stands as it stood.)
const TURNS: f32 = 12.0;

/// So many lengths of wire, with whatever comes between them.
fn lengths(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng, what: u8, slow: f32) {
    let who = if l.awake { SOUL } else { 0 };
    let four = r.chance(0.5);
    let n = if four { 4 } else { 3 };
    let flag = who | if four { FOUR } else { 0 };
    for i in 0..n {
        let limb = (r.below(4) as u8) << 3;
        v.push(Beat::of(what, flag | limb | i, r.range(4.2, 6.6) * slow));
        if i + 1 < n && r.chance(if l.soul { 0.62 } else { 0.35 }) {
            // it sticks. It lets go a little, and then it pulls harder
            v.push(Beat::of(STICK, flag | limb | (i + 1), r.range(1.2, 2.4) * slow));
            v.push(Beat::of(HAUL, flag | limb | (i + 1), r.range(1.0, 1.4)));
            if r.chance(0.25) {
                v.push(Beat::of(HAUL, flag | limb | (i + 1), r.range(0.9, 1.2)));
            }
        }
    }
}
/// Nobody is in a trunk that has no head on it, whatever its papers say.
fn seen(l: &Cargo) -> Cargo {
    let there = l.soul && l.has(Seat::Head);
    Cargo { soul: there, awake: l.awake && there, ..*l }
}
fn begin(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let who = if l.awake { SOUL } else { 0 };
    if !l.soul {
        // a thing: round with it, and open
        return vec![Beat::new(TAKE, r.range(2.0, 2.6)), Beat::of(TURN, r.below(2) as u8, r.range(1.1, 1.5)), Beat::new(EMBRACE, r.range(1.1, 1.5)), Beat::new(OPEN, r.range(0.9, 1.2))];
    }
    let mut v = vec![Beat::of(TAKE, who, r.range(2.8, 3.5)), Beat::of(TURN, who | r.below(2) as u8, r.range(2.4, 3.2)), Beat::of(EMBRACE, who, r.range(2.4, 3.2))];
    if l.awake && r.chance(0.8) {
        v.push(Beat::of(FACE, who | r.below(2) as u8, r.range(2.2, 3.8)));
    }
    v.push(Beat::of(SEAM, who | r.below(4) as u8, r.range(2.6, 3.8)));
    v.push(Beat::of(OPEN, who, r.range(1.7, 2.4)));
    v
}
fn end(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng) {
    let who = if l.awake { SOUL } else { 0 };
    if l.soul {
        v.push(Beat::of(SHUT, who, r.range(1.6, 2.2)));
        v.push(Beat::of(PAT, who | r.below(2) as u8, r.range(1.8, 2.4)));
        v.push(Beat::of(LOOSE, who | r.below(2) as u8, r.range(2.4, 3.0)));
    } else {
        v.push(Beat::new(SHUT, r.range(0.6, 0.8)));
        v.push(Beat::of(LOOSE, r.below(2) as u8, r.range(1.5, 1.9)));
    }
    v.push(if l.to == 2 { Beat::of(LAY, who, r.range(3.8, 4.6)).does(Does::Gives(0, 2)).at(0.80) } else { Beat::of(LET, who, r.range(3.0, 3.6)).does(Does::Gives(0, 1)).at(0.56) });
}
fn the_cell(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng) {
    let who = if l.awake { SOUL } else { 0 };
    let slow = if l.soul { 1.0 } else { 0.6 };
    v.push(Beat::of(FETCH, who, r.range(2.4, 3.2) * slow).does(Does::Cell(1)).at(0.56));
    if l.soul && r.chance(0.8) {
        v.push(Beat::of(WARM, who, r.range(2.2, 3.4)));
    }
    v.push(Beat::of(PUT, who, r.range(1.9, 2.4)).does(Does::Gives(1, 3)).at(0.72));
}
fn all_of_it(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if l.sort != Sort::Body {
        return vec![];
    }
    let l = &seen(l);
    let who = if l.awake { SOUL } else { 0 };
    let slow = if l.soul { 1.0 } else { 0.55 };
    let mut v = begin(l, r);
    the_cell(&mut v, l, r);
    v.push(Beat::of(FISH, who | r.below(2) as u8, r.range(3.0, 4.0) * slow));
    lengths(&mut v, l, r, DRAW, slow);
    v.push(Beat::of(BRAKE, who, r.range(1.5, 2.1) * slow.max(0.8)));
    v.push(Beat::of(CUT, who, r.range(1.3, 1.7) * slow.max(0.8)).does(Does::Wire).at(0.46));
    end(&mut v, l, r);
    v
}
fn only_the_cell(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if l.sort != Sort::Body {
        return vec![];
    }
    let l = &seen(l);
    let mut v = begin(l, r);
    if l.awake {
        v.push(Beat::of(DARK, SOUL, r.range(1.8, 2.6)).does(Does::Sleeps(0)).at(0.60));
    }
    let off = Cargo { awake: false, ..*l };
    the_cell(&mut v, &off, r);
    end(&mut v, &off, r);
    v
}
fn back_in(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if l.sort != Sort::Body {
        return vec![];
    }
    let l = &seen(l);
    let who = if l.awake { SOUL } else { 0 };
    let slow = if l.soul { 0.9 } else { 0.7 };
    let mut v = begin(l, r);
    v.push(Beat::of(FISH, who | r.below(2) as u8, r.range(3.0, 4.0) * slow));
    lengths(&mut v, l, r, FEED, slow);
    if let Some(b) = v.last_mut() {
        *b = b.does(Does::Mends(Seat::Torso)).at(0.96);
    }
    v.push(Beat::of(CUT, who, r.range(1.3, 1.7)));
    v.push(Beat::of(STOCK, who, r.range(4.8, 5.6)).does(Does::Charges).at(0.74));
    if l.soul && !l.awake {
        v.push(Beat::of(FACE, SOUL | r.below(2) as u8, r.range(2.0, 2.8)).does(Does::Wakes(0)).at(0.4));
    }
    end(&mut v, l, r);
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        TURN | LOOSE => Touch::Carried,
        EMBRACE => Touch::Held,
        FACE => Touch::Looked,
        SEAM => Touch::Judged,
        OPEN | FETCH | FISH => Touch::Opened,
        DRAW | HAUL | BRAKE => Touch::Drawn,
        STICK | WARM => Touch::Waits,
        FEED | STOCK | SHUT => Touch::Mended,
        PAT => Touch::Held,
        LET | LAY => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How far under the end of the neck the place is that it is after, and how far behind.
fn small(l: &Cargo) -> f32 {
    l.hip[1] * 0.80
}
fn thick(l: &Cargo) -> f32 {
    l.half.z * 0.78
}
/// Where it has them. The small of everybody's back is at the same height, wherever that leaves their feet.
fn held(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, 74.0 + small(l), NECK.z - 0.35 * (l.half.z - 5.0).max(0.0))
}
fn railed(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, 90.0 + l.lift(), -46.0)
}
/// When it pulls, all of them comes a little way along.
fn tug(c: &Cue) -> f32 {
    match c.beat.what {
        STICK => 0.8 * c.from(0.1, 0.8) + 0.12 * (c.t * 60.0).sin(),
        HAUL => { let t = (c.k - 0.56) * c.beat.secs; 0.8 * (1.0 - c.from(0.0, 0.3)) + if t > 0.0 { 3.0 * (-4.0 * t).exp() * (t * 17.0).sin().max(-0.4) } else { 0.0 } }
        DRAW => 0.35 + 0.25 * (c.t * 23.0).sin() * (c.t * 7.1).sin(),
        FEED => -0.2 + 0.2 * (c.t * 19.0).sin(),
        _ => 0.0,
    }
}
const BELT: Vec3 = Vec3::new(-36.0, 33.0, -46.0);
/// The collar, and how it is turned: it goes out for them, and in with them.
fn ring(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let (a, b) = (railed(l), held(l));
    let rest = NECK + Vec3::new(0.0, 0.8 * c.sway(0.07, 0.2), 0.6 * c.sway(0.05, 0.0));
    let on = Vec3::Y * 1.8;
    let flat = |p: Vec3| (p, Quat::IDENTITY);
    match c.beat.what {
        IDLE => flat(rest),
        TAKE if c.k < 0.5 => flat(rest.lerp(Vec3::new(rest.x, a.y, rest.z), c.from(0.02, 0.24)).lerp(a, c.from(0.12, 0.40))),
        TAKE => flat(a.lerp(a + on, c.from(0.52, 0.60)).lerp(b, c.from(0.60, 0.95))),
        LET if c.k < 0.60 => flat(b.lerp(a + on, c.from(0.03, 0.40)).lerp(a, c.from(0.42, 0.50))),
        LET => flat(a.lerp(rest, c.from(0.64, 0.98))),
        LAY => {
            // out over the belt, and down on a rope; and when their feet are on it they lie down by themselves
            let drop = l.drop();
            let out = Vec3::new(-15.0, b.y.max(38.0 + drop), -46.0);
            if c.k < 0.86 {
                let y = out.y + (BELT.y - out.y) * c.from(0.30, 0.78);
                let s = 1.0 - ((y - BELT.y) / drop).clamp(0.0, 1.0);
                let p = b.lerp(out, c.from(0.02, 0.30));
                let x = p.x + (BELT.x - out.x) * c.from(0.26, 0.70);
                (Vec3::new(x, if c.k < 0.30 { p.y } else { y }, p.z), Quat::from_rotation_z((1.0 - s).acos()))
            } else {
                let k = c.from(0.86, 1.0);
                (BELT.lerp(rest, k) + Vec3::new(0.0, 10.0, 4.0) * hump(k), Quat::from_rotation_z(PI * 0.5 * (1.0 - k)))
            }
        }
        _ => flat(b - Vec3::Z * tug(c)),
    }
}
/// Which way they look: 0 to the rail, as they came, 1 to it.
fn round(c: &Cue) -> f32 {
    match c.beat.what { IDLE | TAKE | LET | LAY => 0.0, TURN => c.from(0.08, 0.88), LOOSE => 1.0 - c.from(0.34, 0.92), _ => 1.0 }
}
fn whom(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let (at, tip) = if c.is(TAKE) && c.k < 0.5 { (railed(l), Quat::IDENTITY) } else { ring(c, l) };
    let way = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
    let yaw = if c.is(LAY) { -PI * 0.5 * c.from(0.04, 0.34) } else { way * PI * round(c) };
    (at, tip * Quat::from_rotation_y(yaw))
}
/// How much of it has come out of them (or, less than nothing, gone back in): 0 .. 1.
fn wound(c: &Cue) -> f32 {
    let i = (c.beat.arg & 3) as f32;
    let n = if c.beat.arg & FOUR != 0 { 4.0 } else { 3.0 };
    // (it takes a moment to get going, and to stop)
    let soft = c.k - 0.7 * (c.k * TAU).sin() / TAU;
    match c.beat.what {
        DRAW => (i + soft) / n,
        STICK => (i - 0.010 * (c.k * 40.0).sin().max(0.0) * c.from(0.0, 0.2) * (1.0 - c.from(0.8, 1.0))) / n,
        HAUL => (i - 0.10 * c.over(0.04, 0.44, 0.50, 0.57)) / n,
        BRAKE => 1.0,
        FEED => -(i + soft) / n,
        CUT | SHUT | PAT | LOOSE => 1.0,
        _ => 0.0,
    }
}
/// The place in the small of their back, and which way that looks.
fn hatch(c: &Cue, l: &Cargo) -> Vec3 {
    held(l) + Vec3::new(0.0, -small(l), -thick(l) - tug(c))
}

type Hand = (Vec3, Quat);
fn mix(a: Hand, b: Hand, k: f32) -> Hand {
    (a.0.lerp(b.0, k), a.1.slerp(b.1, k))
}
/// One of the large hands: where the wrist is, and how it is turned; how far bent the fingers are, and where the thumb is, up and in.
fn arm(c: &Cue, l: &Cargo, i: usize) -> (Hand, f32, [f32; 2]) {
    let q = if i == 0 { -1.0f32 } else { 1.0 };
    let n = i as f32;
    // open, and it waits. If somebody comes near, the fingers move
    let near = c.eye.map_or(0.0, |e| 1.0 - ((e - Vec3::new(0.0, 60.0, -20.0)).length() / 170.0).min(1.0));
    let beckon = near * (0.5 + 0.5 * c.sway(0.23, 0.5 * n)).powi(3);
    let turn = |fingers: Vec3, palm: Vec3| both(Vec3::new(-q, 0.0, 0.0), Vec3::Z, fingers, palm);
    let rest = (Vec3::new(q * (35.0 + 1.6 * c.sway(0.05, 0.2 + 0.3 * n)), 62.0 + 2.0 * c.sway(0.07, 0.4 * n) + 2.0 * near, -13.0), turn(Vec3::new(-q * 0.42, 0.05 + 0.1 * near, -0.9), Vec3::new(-q * 0.5, 0.85, 0.0)));
    let h = hatch(c, l);
    let on = |x: f32, y: f32, off: f32| (h + Vec3::new(q * x, y, -2.4 - off), turn(Vec3::new(-q, 0.10, 0.12), Vec3::new(0.0, 0.0, 1.0)));
    let wide = 13.6 + 0.35 * (l.half.x - 9.0);
    let back = on(wide, 8.6 + 1.2 * q, 0.0);
    let b = c.beat;
    let (hand, bend, thumb): (Hand, f32, [f32; 2]) = match b.what {
        IDLE | TAKE | LAY => (rest, 8.0 + 26.0 * beckon, [0.0, 0.0]),
        TURN => (rest, 8.0, [0.0, 0.0]),
        EMBRACE => {
            // round them, one a little after the other, and close
            let t = 0.10 * if (b.arg & 1) as usize == i { 1.0 } else { 0.0 };
            let wide = (Vec3::new(q * 30.0, 78.0, h.z - 9.0), turn(Vec3::new(-q * 0.9, 0.1, 0.3), Vec3::new(-q * 0.3, 0.0, 0.9)));
            let a = mix(rest, wide, c.from(t, 0.46 + t));
            (mix(a, back, c.from(0.44 + t, 0.80 + t)), 8.0 + 10.0 * c.from(0.6, 0.9), [0.0, 0.0])
        }
        FACE if !waking(c) => ((back.0 + Vec3::Y * 0.5 * c.sway(0.3, 0.5 * n), back.1), 18.0, [0.0, 0.0]),
        SEAM => {
            // up and down with the thumbs, beside each other, and once more where there was something
            let x = c.from(0.04, 0.74);
            let y = 4.6 * (x * TAU * (1.0 + 0.5 * (b.arg & 3) as f32)).cos() * (1.0 - c.from(0.62, 0.80));
            let press = c.over(0.80, 0.88, 0.94, 1.0);
            (mix(back, (back.0 + Vec3::Y * y * 0.35, back.1), 1.0), 16.0, [y * 2.6, -7.0 * press])
        }
        OPEN => (mix(back, on(wide + 1.6, 8.6 + 1.2 * q, 0.6), c.from(0.2, 0.9)), 14.0, [0.0, -6.0 + 22.0 * c.from(0.24, 0.92)]),
        DARK => (on(wide + 1.6, 8.6 + 1.2 * q, 0.6), 14.0, [0.0, 16.0 - if i == 1 { 24.0 * c.over(0.30, 0.52, 0.66, 0.9) } else { 0.0 }]),
        FACE | FETCH | WARM | PUT | FISH | DRAW | STICK | HAUL | BRAKE | CUT | FEED | STOCK => {
            let grip = match b.what { STICK | HAUL => 1.0, DRAW | FEED => 0.4, _ => 0.0 };
            let a = on(wide + 1.6, 8.6 + 1.2 * q, 0.6);
            ((a.0 + Vec3::new(0.0, 0.3 * c.sway(0.4, n * 0.3), 0.0), a.1), 14.0 + 6.0 * grip, [0.0, 16.0])
        }
        SHUT => (mix(on(wide + 1.6, 8.6 + 1.2 * q, 0.6), back, c.from(0.1, 0.7)), 14.0, [0.0, 16.0 - 24.0 * c.from(0.10, 0.62) + 8.0 * c.from(0.8, 1.0)]),
        PAT => {
            // three times, with the flat of the one, and the other stays where it is
            let mine = (b.arg & 1) as usize == i;
            let x = ((c.k - 0.10) / 0.72).clamp(0.0, 1.0) * 3.0;
            let off = if mine { 7.0 * hump(x.fract()).powf(0.8) * if x >= 3.0 { 0.0 } else { 1.0 } } else { 0.0 };
            let to = on(wide - 2.0, 11.0, off);
            (if mine { mix(back, to, c.over(0.0, 0.1, 0.88, 1.0)) } else { back }, 14.0, [0.0, 0.0])
        }
        LOOSE => {
            let wide = (Vec3::new(q * 32.0, 76.0, h.z - 8.0), turn(Vec3::new(-q * 0.9, 0.1, 0.3), Vec3::new(-q * 0.3, 0.0, 0.9)));
            (mix(mix(back, wide, c.from(0.0, 0.26)), rest, c.from(0.24, 0.8)), 14.0 - 6.0 * c.k, [0.0, 0.0])
        }
        _ => (rest, 8.0 + 26.0 * beckon * (b.what == LET) as u8 as f32, [0.0, 0.0]),
    };
    (hand, bend, thumb)
}
/// Where the hood is when there is nothing to look at closely: outside of the wire, or that would run right across its eye.
const HOME: Vec3 = Vec3::new(-23.0, 117.0, -14.0);
/// The hood: where it is, and what it looks at.
fn looks(c: &Cue, l: &Cargo) -> (Vec3, Vec3) {
    let n = held(l);
    let h = hatch(c, l);
    let eye = c.eye.unwrap_or(Vec3::new(60.0 * c.sway(0.031, 0.1), 52.0, -140.0));
    let rest = (HOME + Vec3::new(2.6 * c.sway(0.047, 0.0), 1.6 * c.sway(0.08, 0.3), 1.5 * c.sway(0.06, 0.0)), eye);
    let face = n + Vec3::new(0.0, l.head[0] * 0.5, l.head[1] * 0.4);
    // over their shoulder: not always the same one
    let side = if c.die(4) < 0.5 { 1.0f32 } else { -1.0 };
    let past = l.head[1] * 0.5 + 7.6;
    let over = (n + if side > 0.0 { Vec3::new(past, 16.0, 1.0) } else { Vec3::new(-9.0 - past, 30.0, 1.0) } + Vec3::Y * 1.2 * c.sway(0.11, 0.0), h);
    let m = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k));
    // (the wire hangs between the one side and the other: if it has to go across, it goes round behind that)
    let across = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32, s: f32| { let q = m(a, b, k); (q.0 + Vec3::Z * if side == s { 17.0 * hump(k.powf(0.6)) } else { 0.0 }, q.1) };
    match c.beat.what {
        IDLE => rest,
        TAKE => m(rest, (HOME, ring(c, l).0 + Vec3::Y * 4.0), c.from(0.1, 0.6)),
        TURN => (HOME, face),
        EMBRACE => across((HOME, face), over, c.from(0.4, 1.0), 1.0),
        FACE => {
            // round in front of them, close to; first a little to one side and then to the other
            let s = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
            let close = (face + Vec3::new(-10.0 + 1.6 * s * (c.k * 7.0).sin(), 8.0 + 1.2 * (c.k * 5.0).cos(), 10.5 - 2.5 * hump(c.k)), face);
            across(over, close, c.over(0.04, 0.32, 0.74, 1.0), -1.0)
        }
        WARM => across(over, (n + Vec3::new(12.0, 21.0, 4.0), LIT - Vec3::Y * 1.0), c.over(0.04, 0.34, 0.66, 1.0), -1.0),
        DRAW | FEED => {
            // it watches it go by; and now and then the face, to see how they take it
            let up = (c.t * 0.42 + c.die(7) * 6.0).sin().max(0.0).powi(8);
            let up = ease((up * 3.0).min(1.0));
            let q = m(over, (over.0 + if side > 0.0 { Vec3::new(0.0, 3.0, 5.0) } else { Vec3::new(3.0, -3.0, 5.0) }, face), up);
            (q.0 + Vec3::new(0.0, 0.5 * c.voice, 0.0), q.1)
        }
        LOOSE => across(over, (HOME, face), c.from(0.0, 0.6), 1.0),
        LET | LAY => m((HOME, ring(c, l).0), rest, c.from(0.5, 1.0)),
        _ => over,
    }
}
/// Where the cell is held up to the light.
const LIT: Vec3 = Vec3::new(17.0, 101.0, -32.0);
/// Where one is kept for whoever is to have one again; and where on the belt they go.
const SHELF: Vec3 = Vec3::new(37.0, 17.0, -19.5);
const PORT: Vec3 = Vec3::new(36.0, 29.0, -46.0);
/// The tongs: what is between them (or would be), which way they point, how far open they are.
fn tongs(c: &Cue, l: &Cargo) -> (Vec3, Vec3, f32) {
    let h = hatch(c, l);
    let rest = (Vec3::new(35.0 + 1.2 * c.sway(0.06, 0.1), 48.0 + 1.6 * c.sway(0.09, 0.0), -24.0), Vec3::new(-0.1, -1.0, -0.1).normalize(), 0.35 + 0.2 * c.sway(0.14, 0.0));
    let into = Vec3::new(-0.30, 0.05, 0.95).normalize();
    let (off, on, out) = ((h - into * 11.0, into, 1.0), (h + Vec3::Z * 1.0, into, 0.0), (h - Vec3::new(-2.0, 0.0, 12.0), into, 0.0));
    let up = (LIT, Vec3::Y, 0.0);
    let down = (PORT, Vec3::NEG_Y, 0.0);
    type T = (Vec3, Vec3, f32);
    let m = |a: T, b: T, k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k).normalize_or(Vec3::NEG_Y), a.2 + (b.2 - a.2) * k);
    match c.beat.what {
        FETCH => {
            // in with them, open; shut; and it does not want to, and then it does
            let a = m(m(rest, off, c.from(0.0, 0.32)), (on.0, on.1, 1.0), c.from(0.30, 0.42));
            let pull = 1.4 * (c.since() * 17.0).sin().max(0.0) * c.over(0.46, 0.5, 0.53, 0.56) + 12.0 * c.from(0.56, 0.70);
            if c.k < 0.42 { a } else { m((on.0 - Vec3::Z * pull, on.1, 1.0 - c.from(0.42, 0.48)), out, c.from(0.66, 0.90)) }
        }
        WARM => { let a = m(out, up, c.from(0.0, 0.36)); (a.0 + Vec3::new(0.0, 0.8 * c.sway(0.4, 0.0), 0.0), a.1, a.2) }
        PUT => {
            let k = c.from(0.0, 0.68);
            let from = if c.was.what == WARM { up } else { out };
            // (from above to below it is turned over forwards)
            let (s, o) = (PI * (0.5 - k)).sin_cos();
            let way = if c.was.what == WARM { Vec3::new(0.12 * o, s, -o).normalize() } else { m(from, down, k).1 };
            let a = (from.0.lerp(down.0, k) + Vec3::new(9.0, 0.0, -3.0) * hump(k), way, c.from(0.72, 0.80));
            m(a, rest, c.from(0.80, 1.0))
        }
        STOCK => {
            // off the shelf with one that somebody else had, and in
            let shelf = (SHELF + Vec3::Y * 1.0, Vec3::new(-0.2, -0.95, 0.2).normalize(), 0.0);
            // (round in front of its own shoulder, and not past it)
            let round = |a: T, k: f32| (a.0 + Vec3::new(0.0, 0.0, -5.0) * hump(k), a.1, a.2);
            let a = round(m(rest, (shelf.0 + Vec3::Y * 0.5, shelf.1, 1.0), c.from(0.0, 0.26)), c.from(0.0, 0.26));
            let b = round(m((shelf.0, shelf.1, 1.0 - c.from(0.26, 0.31)), (h - into * 12.0, into, 0.0), c.from(0.32, 0.60)), c.from(0.32, 0.60));
            let d = m(b, (on.0, on.1, c.from(0.74, 0.78)), c.from(0.58, 0.72));
            if c.k < 0.26 { a } else { m(d, rest, c.from(0.80, 1.0)) }
        }
        _ => rest,
    }
}
/// The hook: where the wrist is of the arm that has it, and how it is turned: as it is drawn everything on it points down.
fn hooked(c: &Cue, l: &Cargo) -> (Hand, f32, f32) {
    let h = hatch(c, l);
    let rest = (OVER[0] + Vec3::new(1.5 * c.sway(0.06, 0.0), 1.5 * c.sway(0.08, 0.5), 0.0), Quat::from_rotation_z(0.05 * c.sway(0.09, 0.0)));
    let down = Quat::from_rotation_arc(Vec3::NEG_Y, Vec3::Z);
    // (a little to its own side, and no further out than its arm is long)
    let (off, on) = ((h + Vec3::new(-5.0, 3.0, -18.0), down), (h - Vec3::Z * 11.4, down));
    let runs = (h + Vec3::new(0.8, 9.0, -13.0), Quat::IDENTITY);
    match c.beat.what {
        FISH => {
            // in, and it feels about for the end of it; there; and out with that, and tied to what was there before
            let a = mix(rest, off, c.from(0.0, 0.24));
            let feel = Vec3::new(1.5 * (c.since() * 3.1).sin(), 1.8 * (c.since() * 2.3).cos(), 1.4 * (c.since() * 4.4).sin()) * c.over(0.30, 0.36, 0.52, 0.58);
            let b = mix(a, (on.0 + feel, on.1), c.from(0.22, 0.34));
            let d = mix(b, off, c.from(0.58, 0.70));
            (mix(d, runs, c.from(0.70, 0.92)), 0.0, 0.0)
        }
        DRAW | STICK | HAUL | BRAKE | FEED => {
            let w = match c.beat.what { STICK => 1.2 * c.from(0.1, 0.6), HAUL => -2.4 * tug(c), _ => 0.0 };
            ((runs.0 + Vec3::new(0.14 * (c.t * 41.0).sin(), 0.2 * (c.t * 37.0).sin() + w, 0.0), runs.1), 0.0, 0.0)
        }
        CUT => (mix(runs, rest, c.from(0.62, 1.0)), 0.0, c.over(0.06, 0.34, 0.60, 0.80)),
        _ => (rest, 0.0, 0.0),
    }
}
/// Where the cell is: in them, between the tongs, or nowhere.
fn kept(c: &Cue, l: &Cargo) -> Option<Vec3> {
    let h = hatch(c, l) + Vec3::Z * 1.0;
    match c.beat.what {
        OPEN | DARK => Some(h),
        FETCH if c.k < 0.46 => Some(h),
        FETCH | WARM => Some(tongs(c, l).0),
        PUT if !c.done() => Some(tongs(c, l).0),
        _ => None,
    }
}

/// It looks them in the face before it has opened them; or it is waiting for them to come round, and they are open still.
fn waking(c: &Cue) -> bool {
    c.is(FACE) && c.beat.does != Does::Nothing
}
/// Something drawn from one point to another, between two others.
fn span(j: &mut Joints, id: u8, was: [Vec3; 2], now: [Vec3; 2], spin: f32) {
    let (d0, d1) = (was[1] - was[0], now[1] - now[0]);
    let k = d1.length() / d0.length();
    // (what is drawn upright is drawn out along itself. Whatever is drawn aslant is never much longer or shorter than that)
    let up = d0.normalize_or(Vec3::Y).y.abs() > 0.999;
    // (and what is as good as nothing is not to be seen from the end, either)
    let thick = if up && k > 0.03 { 1.0 } else { k.max(0.01) };
    j.slide(id, now[0] - was[0]).size(id, Vec3::new(thick, k.max(0.01), thick));
    j.face(id, Quat::from_axis_angle(d1.normalize_or(Vec3::Y), spin) * Quat::from_rotation_arc(d0.normalize_or(Vec3::Y), d1.normalize_or(Vec3::Y)), 1.0);
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, ..Cargo::somebody() });
    let what = c.beat.what;
    let w = wound(c);
    // ---- it breathes, and the leather with it; and it gives, to whoever is broader
    let pant = c.sway(if what == IDLE { 0.10 } else { 0.21 }, 0.0);
    let lies = match what { EMBRACE => c.from(0.5, 0.9), IDLE | TAKE | TURN | LET | LAY => 0.0, LOOSE => 1.0 - c.from(0.0, 0.3), _ => 1.0 };
    let front = held(&l).z + l.half.z;
    let room = (front + 15.6).max(0.0);
    let from = match what { IDLE | LET | LAY => 0.0, TAKE => c.from(0.4, 0.7), _ => 1.0 };
    j.slide(BREAST, Vec3::Z * (room * from + (front + 15.2 - room) * lies - 0.7 * pant));
    j.size(BREAST, Vec3::new(1.0 + 0.012 * pant, 1.0 + 0.016 * pant, 1.0));

    // ---- the drum
    let rock = 3.0 * c.sway(0.045, 0.0) * if matches!(what, IDLE | TAKE | TURN | LET | LAY) { 1.0 } else { 0.0 };
    j.turn(DRUM, Vec3::X, -360.0 * TURNS * w + rock);
    let done = match c.way { 0 => 1.0, 2 => -1.0, _ => 0.0 };
    let grown = match what { LET | LAY => done * (1.0 - c.from(0.0, 1.0)), CUT | SHUT | PAT | LOOSE => done, _ => w };
    j.size(SPOOL[0], Vec3::new(1.0, 1.0 + 0.24 * grown, 1.0 + 0.24 * grown));
    let full = 0.90 + 0.28 * c.full.clamp(0.0, 1.0);
    j.size(SPOOL[1], Vec3::new(1.0, full, full));
    // what turns it: the pin goes round, and pulls the rod up and down
    let pin = j.point(DRUM, [-37.0, AXLE.y + 6.8, AXLE.z]);
    let foot = Vec3::new(-37.0, pin.y - (CONROD * CONROD - (pin.z - AXLE.z).powi(2)).max(1.0).sqrt(), AXLE.z);
    j.slide(CROSS, Vec3::Y * (foot.y - 36.8));
    j.slide(ROD, foot - Vec3::new(-37.0, 36.8, AXLE.z)).aim(ROD, Vec3::Y, pin, 1.0);
    let brake = match what { BRAKE => c.from(0.05, 0.30), CUT => 1.0 - c.from(0.7, 1.0), STICK | HAUL => 0.0, _ => 0.0 };
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(SHOE[i], Vec3::X, -4.0 * (1.0 - brake) + 0.5 * brake * (c.t * 90.0 + q).sin() * (1.0 - c.from(0.5, 1.0)));
    }
    let tooth = (w.abs() * TURNS * 13.0).fract();
    j.turn(PAWL, Vec3::X, if what == FEED { -24.0 } else { -7.0 * tooth });

    // ---- the collar, the drawer, the rope
    let (n, tip) = ring(c, &l);
    let laid = what == LAY;
    let on_it = if laid { let k = if c.k < 0.86 { c.from(0.02, 0.30) } else { 1.0 - c.from(0.86, 1.0) }; Vec3::new(-10.0 * k, 0.0, n.z) } else { Vec3::new(0.0, 0.0, n.z) };
    j.slide(DRAWER, Vec3::new(0.0, 0.0, on_it.z - NECK.z));
    let high = if laid { held(&l).y.max(38.0 + l.drop()) } else { n.y };
    j.slide(RISER, Vec3::new(on_it.x, high.min(114.0) - NECK.y, 0.0));
    j.slide(COLLAR, n - NECK).face(COLLAR, tip, 1.0);
    let fork = j.point(RISER, [-9.0, 91.0, -17.0]);
    let lug = j.point(COLLAR, [-9.0, 91.0, -17.0]);
    let gap = fork.distance(lug);
    let far = Vec3::new(-9.0, 91.0, -17.0);
    span(j, HOIST, [far, far - Vec3::Y * 10.0], if laid && gap > 0.6 { [fork, lug] } else { [fork, fork - Vec3::Y * 0.1] }, 0.0);
    let shut = match what { IDLE => 0.0, TAKE => c.from(0.40, 0.50), LET => 1.0 - c.from(0.51, 0.56), LAY => 1.0 - c.from(0.79, 0.85), _ => 1.0 };
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(JAW[i], Vec3::Y, q * (-64.0 * (1.0 - shut) - 2.0 * c.sway(0.5, 0.5 * i as f32) * (1.0 - shut)));
    }
    let way = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
    for r in ROLL {
        j.turn(r, Vec3::Y, -way * 1440.0 * round(c) + 20.0 * c.sway(0.1, 0.0));
    }

    // ---- both arms
    for (i, q) in LR.into_iter().enumerate() {
        let (h, bend, [up, side]) = arm(c, &l, i);
        j.reach(HUG[i], h.0, Vec3::new(q, -0.35, -0.55));
        j.face(HUG[i][2], h.1, 1.0);
        // (the fingers go round to the leather side of the hand)
        j.turn(MITT[i], Vec3::Y, q * bend);
        j.turn(THUMB[i], Vec3::Z, q * -up).turn(THUMB[i], Vec3::Y, q * side);
    }

    // ---- the hood
    let (h, onto) = looks(c, &l);
    j.reach(NAPE, h, Vec3::new(-0.35, 1.0, 0.1));
    let way = (onto - j.pivot(NAPE[2])).normalize_or(Vec3::NEG_Z);
    let lean = if c.voice > 0.05 { 0.22 * c.voice } else { 0.0 } + 0.05 * c.sway(0.07, 0.3);
    j.face(NAPE[2], both(Vec3::NEG_Z, Vec3::Y, way, Vec3::new(lean, 1.0, 0.3)), 1.0);

    // ---- the tongs, and what is in them
    let (at, dir, open) = tongs(c, &l);
    // (the elbow hangs; only when the hand is right under the shoulder it has to go somewhere else)
    let wrist = at - dir * 11.0;
    let under = ease(((-(wrist - j.pivot(TONGS[0])).normalize_or(Vec3::Z).y - 0.45) / 0.35).clamp(0.0, 1.0));
    j.reach(TONGS, wrist, Vec3::new(0.25, -1.0, -0.35).lerp(Vec3::new(0.4, 0.0, -1.0), under));
    j.face(TONGS[2], both(Vec3::NEG_Y, Vec3::X, dir, Vec3::X), 1.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(PINCH[i], Vec3::Z, q * (22.0 * open - 3.0));
    }
    let store = Vec3::new(34.0, 49.0, -26.0);
    match kept(c, &l) {
        Some(p) => { j.slide(CELL, p - store); if what == WARM { j.turn(CELL, Vec3::Y, 60.0 * (c.k * 6.0).sin()); } if what == OPEN { j.size(CELL, Vec3::splat(c.from(0.1, 0.4).max(0.01))); } }
        None => { let q = tongs(c, &l).0; j.slide(CELL, q - store).size(CELL, Vec3::splat(0.01)); }
    }

    // (and the other one, that stands on its shelf until somebody is to have it)
    let (p, big) = match what {
        STOCK if c.k > 0.28 => (if c.k < 0.74 { tongs(c, &l).0 } else { hatch(c, &l) + Vec3::Z }, 1.0),
        FACE | SHUT | PAT | LOOSE if what != FACE && c.way == 2 || waking(c) => (hatch(c, &l).lerp(SHELF, if what == LOOSE { c.k } else { 0.0 }), if matches!(what, SHUT | FACE) { 1.0 } else { 0.01 }),
        LET | LAY if c.way == 2 => (SHELF, c.from(0.5, 0.9).max(0.01)),
        _ => (SHELF, 1.0),
    };
    j.slide(SPARE, p - SHELF).size(SPARE, Vec3::splat(big));

    // ---- what opens in their back
    let h0 = Vec3::new(0.0, 74.0, -15.4);
    let seen = match what { IDLE | TAKE | TURN | LET | LAY => 0.0, EMBRACE => 0.0, FACE if !waking(c) => 0.0, SEAM => c.from(0.74, 0.86), LOOSE => 1.0 - c.from(0.0, 0.16), OPEN if !l.soul => c.from(0.0, 0.2), _ => 1.0 };
    let gape = match what { OPEN => c.from(0.24, 0.92), SHUT => 1.0 - thud(((c.k - 0.12) / 0.7).clamp(0.0, 1.0)), SEAM | PAT | LOOSE | EMBRACE => 0.0, FACE if !waking(c) => 0.0, IDLE | TAKE | TURN | LET | LAY => 0.0, _ => 1.0 };
    let size = (l.half.x / 9.0).clamp(0.85, 1.4);
    j.slide(HATCH, hatch(c, &l) + Vec3::Z * 0.6 - h0).size(HATCH, Vec3::splat((seen * size).max(0.01)));
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(LEAF[i], Vec3::Y, q * -118.0 * gape.max(0.0));
    }

    // ---- and the wire
    let (h, _, cut) = hooked(c, &l);
    j.reach(HOOKED, h.0, Vec3::new(-0.8, 0.9, -0.5));
    j.face(HOOKED[2], h.1, 1.0);
    j.turn(BARB, Vec3::X, 152.0 * match what { FISH => 1.0 - c.over(0.02, 0.18, 0.74, 0.90), CUT => 1.0, _ => 1.0 });
    j.turn(KNIFE, Vec3::X, -84.0 * (1.0 - cut) + 26.0 * hump(c.from(0.34, 0.52)) * (what == CUT) as u8 as f32);
    for (i, r) in [3.2f32, 4.0, 4.0].into_iter().enumerate() {
        j.turn(WHEEL[i], Vec3::X, if i == 0 { 1.0 } else { -1.0 } * 360.0 * TURNS * (18.0 / r).round() * w);
    }
    let spin = -TAU * TURNS * 3.0 * w;
    let hum = match what { STICK | HAUL => 0.22 * (c.t * 170.0).sin(), DRAW | FEED => 0.22 * (c.t * 61.0).sin(), _ => 0.0 };
    let under = j.point(HOOKED[2], (OVER[0] + Vec3::new(0.0, -7.6, 0.6)).into());
    let before = j.point(HOOKED[2], (OVER[0] + Vec3::new(0.0, -4.6, -3.2)).into());
    let deep = hatch(c, &l) + Vec3::Z * 2.0;
    let out = match what { FISH => c.from(0.58, 0.70), DRAW | STICK | HAUL | BRAKE | FEED => 1.0, CUT => 1.0 - c.from(0.44, 0.56), _ => 0.0 };
    // (until it is over the wheel it hangs on the hook; and when it is cut it goes back in)
    let end = if what == FISH && c.k < 0.86 { j.point(BARB, (OVER[0] + Vec3::new(0.2, -14.4, -1.0)).into()).lerp(under, c.from(0.74, 0.86)) } else { under };
    let first = [Vec3::new(0.0, 82.0, -30.0), Vec3::new(0.0, 92.0, -30.0)];
    span(j, ROPE[0], first, [deep, deep.lerp(end + Vec3::X * hum, out) - Vec3::Z * 0.05], spin);
    let (a, b) = (OVER[0] + Vec3::new(0.0, -4.6, -3.2), OVER[1] + Vec3::new(0.0, 0.0, -4.0));
    span(j, ROPE[1], [a, b], [before, b + Vec3::X * hum * 0.5], spin);
    for (id, a, b) in [(ROPE[2], OVER[1] + Vec3::Y * 4.0, OVER[2] + Vec3::Y * 4.0), (ROPE[3], OVER[2] + Vec3::Z * 4.0, COMB)] {
        j.face(id, Quat::from_axis_angle((b - a).normalize(), spin), 1.0);
    }
    // from the comb it goes to wherever the drum is just now: to one side, and back, and always next to itself
    let tri = |x: f32| 1.0 - 4.0 * ((x + 0.25).rem_euclid(1.0) - 0.5).abs();
    let x = 8.3 + 11.4 * tri(w * 3.0);
    let r = 15.0 * (1.0 + 0.24 * grown);
    for (i, id) in FAN.into_iter().enumerate() {
        let o = COMB + Vec3::X * (i as f32 - 1.5) * 2.0;
        span(j, id, [o, o - Vec3::Y * 38.0], [o, Vec3::new(x + (i as f32 - 1.5) * 1.1, AXLE.y + 1.0, AXLE.z - r)], 0.0);
    }
    // the end of it, with what the next one is tied to it by. When it is tied it goes over the wheels with the rest, and on to the drum
    let t0 = OVER[0] + Vec3::new(0.0, -7.6, -1.6);
    let home = j.point(HOOKED[2], t0.into());
    let path = [home, before, b, OVER[1] + Vec3::Y * 4.0, OVER[2] + Vec3::Y * 4.0, OVER[2] + Vec3::Z * 4.0, COMB, Vec3::new(8.0, AXLE.y, AXLE.z - r)];
    let along = |k: f32| { let x = k.clamp(0.0, 0.999) * 7.0; path[x as usize].lerp(path[x as usize + 1], x.fract()) };
    let first = what == DRAW && c.beat.arg & 3 == 0;
    let (p, big) = match what {
        DRAW if first => (along(c.from(0.10, 0.62)), if c.k < 0.62 { 1.0 } else { 0.01 }),
        DRAW | STICK | HAUL => (along(1.0), 0.01),
        BRAKE => (along(1.0 - c.k), 0.01),
        FEED => (home, 0.01),
        CUT => (home, c.from(0.46, 0.56).max(0.01)),
        _ => (home, 1.0),
    };
    j.slide(TAIL, p - t0).size(TAIL, Vec3::splat(big));
    j.face(TAIL, Quat::from_rotation_x(0.12 * c.sway(0.35, 0.2) + if first { 2.6 * c.from(0.08, 0.16) } else { 0.0 }) * Quat::from_rotation_z(0.10 * c.sway(0.31, 0.0)), 1.0);

    // ---- how much of it there is
    let share = 0.34 + 0.11 * l.limbs().count() as f32 + if l.has(Seat::Head) { 0.16 } else { 0.0 };
    let told = match what { LOOSE => 1.0 - c.from(0.3, 1.0), LET | LAY => 0.0, SHUT | PAT | CUT if c.way == 1 => 0.0, _ => w.abs() };
    j.slide(MARK, Vec3::Y * 80.0 * share * told);
    j.turn(NEEDLE[0], Vec3::Z, 3600.0 * w.abs()).turn(NEEDLE[1], Vec3::Z, 360.0 * share * told);
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    match hand {
        0 => {
            if matches!(c.beat.what, LET | LAY) && c.done() {
                return None;
            }
            let (p, q) = whom(c, &l);
            let mut h = Held::hung();
            let b = c.beat;
            let w = wound(c);
            h.shake = match b.what { DRAW => 0.22 + 0.2 * (c.t * 3.1).sin().max(0.0), STICK => 0.18, HAUL => 0.8 * c.over(0.55, 0.58, 0.62, 0.95), FEED => 0.14, FETCH => 0.5 * c.over(0.45, 0.5, 0.56, 0.7), DARK => 0.5 * c.over(0.52, 0.58, 0.60, 0.7), _ => 0.0 };
            h.sway = match b.what {
                TAKE => [15.0 * c.over(0.60, 0.72, 0.74, 0.88) - 7.0 * c.over(0.86, 0.93, 0.94, 1.0), 0.0],
                LET => [-11.0 * c.over(0.08, 0.2, 0.26, 0.42), 0.0],
                TURN => [3.0 * hump(c.k), 13.0 * hump(c.from(0.1, 0.9)) * if b.arg & 1 == 0 { 1.0 } else { -1.0 } - 5.0 * c.over(0.86, 0.92, 0.93, 1.0)],
                DRAW | HAUL | STICK => [-3.0 * tug(c), 0.0],
                _ => [0.0; 2],
            };
            h.laid = if b.what == LAY { c.from(0.4, 0.8) } else { 0.0 };
            // whatever has gone out of them they cannot use any more
            h.slack = match b.what { DRAW | STICK | HAUL | BRAKE => 0.86 * w, CUT | SHUT | PAT | LOOSE | LET | LAY if c.way == 0 => 0.86, FEED => 0.86 * (1.0 + w), _ => 0.0 };
            // ---- and what it was tied to goes along with it, until it is out of there
            if matches!(b.what, DRAW | FEED) {
                let i = (b.arg >> 3 & 3) as usize;
                let s = Seat::LIMBS[i];
                let up = c.over(0.14, 0.40, 0.60, 0.80) * (1.0 + 0.05 * (c.t * 29.0).sin());
                if l.has(s) && up > 0.0 {
                    let side = s.side();
                    let (hang, to) = if s.arm() {
                        (Vec3::new(side * 0.12, -1.0, -0.06).normalize() * l.arm * 0.965, Vec3::new(side * 0.86, 0.34, -0.22).normalize() * l.arm * 0.94)
                    } else {
                        (Vec3::new(side * 0.05, -1.0, 0.0).normalize() * l.leg * 0.98, Vec3::new(side * 0.26, -0.42, 0.66) * l.leg)
                    };
                    h.at[i] = Some(l.socket(s) + hang.lerp(to, up) + Vec3::new(side * 3.0, 0.0, 0.0) * hump(up.min(1.0)));
                }
            }
            Some(Grip { at: place(p, q), held: h })
        }
        1 if c.has(1) => kept(c, &l).map(|p| Grip::new(place(p, Quat::IDENTITY))),
        _ => None,
    }
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let eye = j.point(NAPE[2], [-14.0, 109.0, -26.0]);
    out.push(Fx { what: Stuff::Glow, at: eye, way: Vec3::X * 74.0, much: 0.45, hue: 0xFFDCB0 });
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 70.0, 2.0), way: Vec3::X * 64.0, much: 0.75 + 0.1 * c.sway(0.21, 0.0), hue: 0xFFA050 });
    let Some(l) = c.load else { return };
    let h = hatch(c, &l);
    let w = wound(c);
    let what = c.beat.what;
    // the engine: a breath for every time the rod comes down
    if matches!(what, DRAW | HAUL | FEED) {
        let x = (w.abs() * TURNS).fract();
        if x < 0.35 {
            out.push(Fx { what: Stuff::Steam, at: Vec3::new(-45.0, 16.0, 12.0), way: Vec3::new(-20.0, 10.0, -12.0), much: 0.9 * (1.0 - x / 0.35), hue: 0xE0DCD4 });
        }
        out.push(Fx { what: Stuff::Sparks, at: h - Vec3::Z * 1.0, way: Vec3::new(4.0, 8.0, -20.0), much: 0.10 + 0.10 * (c.t * 5.0).sin().max(0.0), hue: 0xFFC890 });
        out.push(Fx { what: Stuff::Dust, at: COMB - Vec3::Y * 4.0, way: Vec3::new(0.0, -14.0, -6.0), much: 0.16, hue: 0x9A8A70 });
    }
    if (matches!(what, OPEN) && c.k > 0.3) || matches!(what, DARK | FETCH) && c.k < 0.56 {
        out.push(Fx { what: Stuff::Glow, at: h - Vec3::Z * 3.0, way: Vec3::X * 60.0, much: 0.7, hue: 0xFFA050 });
    }
    match what {
        OPEN if c.k > 0.5 => out.push(Fx { what: Stuff::Steam, at: h, way: Vec3::new(0.0, 18.0, -12.0), much: 0.7 * (1.0 - c.k), hue: 0xE0E0E0 }),
        FETCH if c.k > 0.54 && c.k < 0.68 => {
            let k = 1.0 - (c.k - 0.54) / 0.14;
            let p = tongs(c, &l).0;
            out.push(Fx { what: Stuff::Arc, at: h, way: p - h, much: k, hue: 0x9AD0FF });
            out.push(Fx { what: Stuff::Glow, at: p, way: Vec3::X * 110.0, much: k, hue: 0xA8D8FF });
        }
        WARM => out.push(Fx { what: Stuff::Glow, at: LIT, way: Vec3::X * 36.0, much: 0.4 * hump(c.k), hue: 0xA0FFC0 }),
        HAUL if c.k > 0.56 && c.k < 0.74 => {
            let k = 1.0 - (c.k - 0.56) / 0.18;
            out.push(Fx { what: Stuff::Sparks, at: h - Vec3::Z * 1.0, way: Vec3::new(6.0, 4.0, -40.0), much: 0.9 * k, hue: 0xFFE0A0 });
            out.push(Fx { what: Stuff::Glow, at: h - Vec3::Z * 4.0, way: Vec3::X * 90.0, much: 0.8 * k, hue: 0xFFD8A0 });
        }
        BRAKE => for q in LR {
            let k = c.over(0.12, 0.25, 0.5, 0.9);
            out.push(Fx { what: Stuff::Smoke, at: Vec3::new(q * 24.0, 42.0, -14.0), way: Vec3::new(q * 6.0, 30.0, -8.0), much: 0.8 * k, hue: 0x8A8078 });
            out.push(Fx { what: Stuff::Sparks, at: Vec3::new(q * 24.0, 34.0, -14.0), way: Vec3::new(q * 4.0, -16.0, -18.0), much: 0.5 * k, hue: 0xFFB050 });
        },
        CUT if c.k > 0.42 && c.k < 0.56 => out.push(Fx { what: Stuff::Arc, at: h - Vec3::Z * 6.0, way: Vec3::new(0.0, 4.0, -5.0), much: 1.0 - (c.k - 0.42) / 0.14, hue: 0x9AD0FF }),
        _ => {}
    }
    if matches!(what, FETCH | WARM | PUT | FISH | DRAW | STICK | HAUL | BRAKE | CUT) {
        out.push(Fx { what: Stuff::Drip, at: h - Vec3::new(0.0, 5.0, 0.6), way: Vec3::NEG_Y * 40.0, much: 0.3, hue: 0x1A1210 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.04, "servo", 0.5), Heard(0.42, "clamp", 0.6), Heard(0.60, "servo", 0.5)],
        TURN => &[Heard(0.08, "servo", 0.4), Heard(0.86, "thud", 0.3)],
        EMBRACE => &[Heard(0.02, "groan", 0.4), Heard(0.82, "thud", 0.4), Heard(0.88, "breath", 0.4)],
        FACE => &[Heard(0.04, "servo", 0.25), Heard(0.40, "aperture", 0.4)],
        SEAM => &[Heard(0.10, "cloth", 0.4), Heard(0.44, "cloth", 0.4), Heard(0.86, "click", 0.7)],
        OPEN => &[Heard(0.24, "hatch", 0.7), Heard(0.40, "steam", 0.25)],
        DARK => &[Heard(0.58, "click", 0.7), Heard(0.62, "pulse", 0.3)],
        FETCH => &[Heard(0.04, "servo", 0.4), Heard(0.44, "clamp", 0.4), Heard(0.56, "arc_snap", 0.6)],
        WARM => &[Heard(0.04, "servo", 0.3), Heard(0.40, "aperture", 0.3)],
        PUT => &[Heard(0.04, "servo", 0.3), Heard(0.72, "drop_in", 0.5)],
        FISH => &[Heard(0.05, "servo", 0.3), Heard(0.34, "rattle", 0.3), Heard(0.58, "hook_on", 0.6), Heard(0.88, "ratchet", 0.5)],
        DRAW => &[Heard(0.02, "wire_run", 0.8), Heard(0.36, "wire_run", 0.8), Heard(0.68, "wire_run", 0.7)],
        FEED => &[Heard(0.02, "wire_run", 0.6), Heard(0.36, "wire_run", 0.6), Heard(0.68, "wire_run", 0.6)],
        STICK => &[Heard(0.02, "wire_taut", 0.8), Heard(0.40, "strain", 0.6)],
        HAUL => &[Heard(0.06, "chain", 0.3), Heard(0.56, "tear", 0.7), Heard(0.58, "thud", 0.6)],
        BRAKE => &[Heard(0.10, "screech", 0.5), Heard(0.70, "clash", 0.5), Heard(0.86, "bell", 0.5)],
        CUT => &[Heard(0.44, "snip", 0.8)],
        SHUT => &[Heard(0.30, "hatch", 0.5), Heard(0.66, "click", 0.6)],
        PAT => &[Heard(0.32, "thud", 0.35), Heard(0.56, "thud", 0.35), Heard(0.80, "thud", 0.3)],
        LOOSE => &[Heard(0.02, "breath", 0.4), Heard(0.34, "servo", 0.4)],
        LET => &[Heard(0.04, "servo", 0.5), Heard(0.50, "hook_on", 0.5), Heard(0.54, "clamp", 0.5)],
        LAY => &[Heard(0.04, "servo", 0.4), Heard(0.30, "chain", 0.5), Heard(0.72, "drop_in", 0.6), Heard(0.80, "clamp", 0.5)],
        STOCK => &[Heard(0.04, "servo", 0.4), Heard(0.28, "clamp", 0.4), Heard(0.72, "click", 0.7)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::WINDER,
    draw: frame,
    calls: "the winder",
    says: "It takes them in its arms, opens them in the small of the back, and winds what is in there on to a drum: some hundred and fifty metres to each.",
    ways: &[
        Way { calls: "draw the wire", says: "The cell first, and then all of the wire, by the one end of it.", plan: all_of_it },
        Way { calls: "only the cell", says: "It puts them out and takes the cell. The wire stays where it is.", plan: only_the_cell },
        Way { calls: "wind it back in", says: "The other way round. It is wire, and it fits; and a cell that somebody else had.", plan: back_in },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("winch", 0.35)),
    places: 0,
    ports: &[Port { at: [0.0, 90.0, -46.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 90.0, -46.0], way: [0.0, 0.0, -1.0] }, Port { at: [-36.0, 33.0, -46.0], way: [1.0, 0.0, 0.0] }, Port { at: [36.0, 29.0, -46.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-55.0, 0.0, -26.0, 55.0, 4.4, 50.0], [-50.0, 0.0, -10.0, 50.0, 112.0, 50.0], [-22.0, 0.0, -16.0, 22.0, 86.0, -10.0], [46.0, 0.0, -18.0, 56.0, 108.0, -10.0], [-53.0, 0.0, -24.0, -35.0, 14.0, -10.0]],
}];
