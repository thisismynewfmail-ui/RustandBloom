//! Where somebody is made out of what there is.
//!
//! An operating theatre, with tiles, and a good light. In the middle of it lies a hand, open, as long as a man, and in that they are put
//! together. The head comes first, and it is on. It is taken up on a stalk, in a horseshoe of lamps, so that it can see everything; and what it
//! sees is a trunk being fetched out of the cold, and that it is for it. The strings are drawn up into its neck and tied, one by one. Then arms.
//! Two needles go round the shoulder, with little jerks, and bite off the thread. It lifts the hand by a finger and lets it go, to see.
//!
//! Nothing here is cruel. The work is good, it is better than it has to be, and when it is done they are stood on their feet and held until they
//! can do that by themselves. Then it steps back and looks at them, and at whoever is watching, and at them again. It would like to be told
//! that it has done well. And they look at their hands.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the joints
const TRUCK: u8 = 1;
const PALM: [u8; 3] = [2, 3, 4];
const DIGIT: [u8; 5] = [5, 6, 7, 8, 9];
const NAIL: [u8; 5] = [10, 11, 12, 13, 14];
const LUNGE: [u8; 2] = [15, 16];
const STALK: [u8; 3] = [20, 21, 22];
const HALO: u8 = 23;
const PIN: [u8; 4] = [24, 25, 26, 27];
const LAMP: [u8; 3] = [30, 31, 32];
const IRIS: [u8; 2] = [33, 34];
const CARRIAGE: u8 = 40;
const CLAW: [u8; 3] = [41, 42, 43];
const TALON: [u8; 3] = [44, 45, 46];
const STRIP: [u8; 6] = [47, 48, 49, 50, 51, 52];
const SEWS: [[u8; 3]; 2] = [[60, 61, 62], [65, 66, 67]];
const NEEDLE: [u8; 2] = [63, 68];
const JAWS: [u8; 2] = [64, 69];
const THREAD: [u8; 2] = [70, 71];
const CORD: [u8; 5] = [75, 76, 77, 78, 79];
const SEAM: u8 = 80;
const STEP: u8 = 85;
const TREAD: u8 = 86;
const REEL: [u8; 2] = [87, 88];
const PUMP: u8 = 89;

/// The arm the hand is on, as it is drawn: on its truck, behind it, and at the heel of the hand.
const HEEL: [Vec3; 3] = [Vec3::new(0.0, 28.0, 20.0), Vec3::new(0.0, 47.0, 48.0), Vec3::new(0.0, 52.0, 14.0)];
/// The stalk, as it is drawn: out of the floor, and up to the lamps. And the middle of those.
const ROOT: [Vec3; 3] = [Vec3::new(-50.0, 12.0, 10.0), Vec3::new(-76.0, 65.0, 18.0), Vec3::new(-40.0, 111.0, 6.0)];
const RING: Vec3 = Vec3::new(-40.0, 95.0, 4.0);
/// The rail runs round behind it. Where its middle is, how far out, how high.
const RAIL: Vec3 = Vec3::new(4.0, 126.0, -2.0);
const ROUND: f32 = 52.0;
/// Where the carriage is as it is drawn, degrees from the back.
const PARKED: f32 = 34.0;
/// The two that sew: as the one on the right is drawn.
const SEWER: [Vec3; 3] = [Vec3::new(34.0, 47.0, -22.0), Vec3::new(47.0, 72.0, -28.0), Vec3::new(29.0, 84.0, -12.0)];
/// Its eye.
const HUNG: [Vec3; 3] = [Vec3::new(4.0, 137.0, 14.0), Vec3::new(20.0, 131.0, -6.0), Vec3::new(26.0, 116.0, -26.0)];

/// Where the strings and the seam lie as they are drawn: in the palm of it.
const KNOT: Vec3 = Vec3::new(0.0, 55.2, 8.0);

fn at(q: f32, v: Vec3) -> [f32; 3] {
    [q * v.x, v.y, v.z]
}
/// A place on the rail, so many degrees round from the back.
fn on_rail(deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    RAIL + Vec3::new(s, 0.0, c) * ROUND
}
/// A plate between four corners, so thick: top left, bottom left, bottom right, top right, as one sees it.
fn slab(m: &mut M, p: [[f32; 3]; 4], thick: f32, t: &str, c: Rgb) {
    let p = p.map(Vec3::from);
    let n = ((p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2])).normalize_or(Vec3::Z) * thick * 0.5;
    let (f, b) = (p.map(|v| v + n), p.map(|v| v - n));
    let mut v = vec![(f, 0.0), ([b[3], b[2], b[1], b[0]], 0.0)];
    v.extend((0..4).map(|i| { let j = (i + 1) % 4; ([f[j], f[i], b[i], b[j]], 0.0) }));
    let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
    let half = f.iter().chain(&b).map(|q| (*q - mid).abs()).fold(Vec3::splat(0.2), Vec3::max);
    m.faces(mid, half, Quat::IDENTITY, t, c, v);
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    theatre(m, &k);
    cold_store(m, &k, on);
    spares(m, &k);
    trays(m);
    palm(m, &k, on);
    stalk(m, &k, on);
    eye(m, &k, on);
    claw(m, &k);
    needles(m, &k, on);
    // ---- what holds them together until it has grown on, and it does not show for long: all of it lies in the hand as it is drawn
    let o = KNOT;
    for (i, id) in CORD.into_iter().enumerate() {
        let o = o + Vec3::X * (i as f32 - 2.0) * 1.4;
        m.joint(id, o.into(), |m| m.horn(&[o.into(), (o + Vec3::Y * 5.0).into(), (o + Vec3::Y * 10.0).into()], &[0.55, 0.45, 0.3], 4, if i % 2 == 0 { "cable_red" } else { "bio_sinew" }, W));
    }
    m.joint(SEAM, o.into(), |m| {
        // a seam: stitch by stitch, all the way round something as thick as an arm
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            let (s, c) = a.sin_cos();
            let (s2, c2) = (a + 0.34).sin_cos();
            m.taper([o.x + s * 3.6, o.y - 0.9, o.z + c * 3.6], [o.x + s2 * 3.6, o.y + 0.9, o.z + c2 * 3.6], [0.5, 0.5], [0.4, 0.4], 0.0, "rubber", hx(0x201C20));
        }
        m.horn(&(0..=8).map(|i| { let (s, c) = (i as f32 / 8.0 * TAU).sin_cos(); [o.x + s * 3.5, o.y, o.z + c * 3.5] }).collect::<Vec<_>>(), &[0.26], 3, "rubber", hx(0x7A2A28));
    });
    // ---- a step for them to stand on, that comes out from under it
    m.joint(STEP, [0.0, 4.0, -44.0], |m| {
        for q in LR {
            m.b(q * 8.8, 3.9, -30.6, 1.6, 1.5, 44.0, "brushed");
        }
        m.joint(TREAD, [0.0, 6.0, -44.0], |m| {
            m.taper([0.0, 5.0, -44.0], [0.0, 7.0, -44.0], [20.0, 15.0], [22.0, 17.0], 0.0, k.joint, W);
            m.b(0.0, 7.0, -44.0, 20.0, 0.6, 15.0, "tread_plate");
            m.b(0.0, 5.4, -52.4, 20.0, 1.2, 0.5, "hazard");
        });
    });
}

/// The floor, four ribs that come up round it and meet overhead, and the rail.
fn theatre(m: &mut M, k: &Skin) {
    let tile = if k.tier == 0 { hx(0xB0A088) } else { W };
    m.taper([11.0, 0.0, 0.0], [11.0, 3.0, 0.0], [138.0, 110.0], [134.0, 106.0], 0.0, "steel_dark", W);
    m.b(11.0, 3.0, 0.0, 130.0, 0.6, 102.0, "wash_tile");
    m.taper([-68.0, 0.0, 21.0], [-68.0, 3.0, 21.0], [22.0, 66.0], [19.0, 63.0], 0.0, "steel_dark", W);
    m.t(-68.0, 2.9, 21.0, 17.0, 0.7, 60.0, "wash_tile", tile);
    m.b(2.0, 1.0, -54.0, 108.0, 1.6, 0.8, "hazard");
    // it runs down here, too
    m.b(0.0, 3.6, -16.0, 16.0, 0.5, 26.0, "bio_grate");
    for q in LR {
        m.b(q * 11.0, 3.6, -4.0, 3.0, 2.0, 88.0, k.joint);
        m.b(q * 11.0, 5.6, -4.0, 1.4, 0.7, 86.0, "brushed");
        m.b(0.0, 3.6, -16.0 + q * 14.0, 19.0, 1.4, 2.2, k.joint);
    }
    // ---- the ribs. They look as if something had closed round the light
    let hub = Vec3::new(4.0, 139.0, 14.0);
    for (i, deg) in [-86.0f32, -33.0, 33.0, 80.0].into_iter().enumerate() {
        let p = on_rail(deg);
        let d = Vec3::new(p.x - RAIL.x, 0.0, p.z - RAIL.z).normalize();
        let foot = RAIL + d * (ROUND + if i == 0 { 14.0 } else { 0.5 }) - Vec3::Y * RAIL.y;
        let foot = Vec3::new(foot.x.clamp(-74.0, 74.0), 3.0, foot.z.clamp(-20.0, 50.0));
        let q = |r: f32, y: f32| { let v = RAIL + d * r; [v.x, y, v.z.min(51.0)] };
        m.taper(foot.into(), [foot.x, 12.0, foot.z], [13.0, 13.0], [7.0, 7.0], i as f32 * 30.0, k.joint, W);
        m.horn(&[[foot.x, 8.0, foot.z], q(ROUND + 6.0, 34.0), q(ROUND + 5.0, 66.0), q(ROUND + 4.6, 98.0), q(ROUND + 3.4, 122.0), q(ROUND * 0.70, 137.0), q(ROUND * 0.36, 141.0), hub.into()], &[3.4, 4.6, 3.6, 3.4, 4.2, 3.2, 2.8, 3.6], 7, k.bone, k.tint.scale(0.94 + 0.02 * i as f32));
        m.horn(&[q(ROUND + 4.0, 126.0), q(ROUND - 1.0, RAIL.y)], &[2.2, 1.6], 6, k.joint, W);
        m.gut(&[[foot.x + 3.0, 4.0, foot.z.min(48.0) + 2.0], q(ROUND + 1.6, 40.0), q(ROUND + 1.0, 80.0), q(ROUND + 0.4, 118.0)], 1.3, if i % 2 == 0 { "cable_black" } else { k.hose }, if i % 2 == 0 { W } else { RUB });
    }
    m.lathe([hub.x, hub.y - 3.0, hub.z], [0.0, 1.0, 0.0], &[[0.0, 0.0], [5.0, 0.0], [7.4, 2.4], [7.0, 5.0], [4.0, 7.0], [0.0, 7.4]], 10, k.plate, k.coat);
    // ---- the rail, from one side of it round behind to the other, and in at the back of the cold store
    let arc: Vec<[f32; 3]> = (0..=15).map(|i| on_rail(-88.0 + i as f32 * 12.0).to_array()).collect();
    m.horn(&arc, &[1.5], 5, "brushed", W);
    let over: Vec<[f32; 3]> = (0..=10).map(|i| (on_rail(-88.0 + i as f32 * 18.0) + Vec3::Y * 2.4).to_array()).collect();
    m.horn(&over, &[1.3], 4, k.joint, W);
}

/// A white cupboard, as tall as the rail and open behind, with a window in the front of it and rime on that.
fn cold_store(m: &mut M, k: &Skin, on: bool) {
    let shell = if k.tier == 0 { "rust_plate" } else if k.kuro { "cladding_black" } else { "cladding_white" };
    // (cream above and green below, as it was done in every hospital once)
    let (tint, low) = if k.kuro { (W, hx(0xC8B0B4)) } else if k.tier < 3 { (hx(0xCCC8B6), hx(0x7E988A)) } else { (hx(0xE8E8E4), hx(0xA0C0B4)) };
    let (x0, x1, z0, z1) = (42.0f32, 78.0f32, -25.0f32, 19.0f32);
    let mid = (x0 + x1) * 0.5;
    let iron = if k.tier == 0 { "rust_plate" } else { "brushed" };
    m.b(mid, 3.0, (z0 + z1) * 0.5, x1 - x0 + 1.0, 5.0, z1 - z0 + 1.0, k.joint);
    for q in LR {
        // (it stands on two paws)
        m.lathe([mid + q * 13.0, 3.4, z0 - 0.6], [0.0, 1.0, 0.0], &[[3.0, 0.0], [3.4, 2.0], [2.0, 4.6], [0.0, 5.0]], 8, k.bone, k.tint);
    }
    // walls, and nothing between them: something is to go in and out
    let high = 96.0;
    for (y, h, c) in [(8.0f32, 36.0f32, low), (44.0, high - 36.0, tint)] {
        m.t(mid, y, z0 + 1.0, x1 - x0, h, 2.0, shell, c);
        for x in [x0 + 1.0, x1 - 1.0] {
            m.t(x, y, (z0 + z1) * 0.5 + 0.2, 2.0, h, z1 - z0 - 0.4, shell, c);
        }
    }
    m.t(mid, 43.2, (z0 + z1) * 0.5 + 0.4, x1 - x0 + 0.8, 1.5, z1 - z0, iron, W);
    // shoulders to it, a neck, and on that what makes it cold
    let top = 8.0 + high;
    m.taper([mid, top - 0.2, (z0 + z1) * 0.5], [mid, top + 7.0, (z0 + z1) * 0.5 - 1.0], [x1 - x0, z1 - z0], [x1 - x0 - 9.0, z1 - z0 - 8.0], 0.0, shell, tint.scale(0.97));
    m.taper([mid, top + 6.8, (z0 + z1) * 0.5 - 1.0], [mid, top + 10.0, (z0 + z1) * 0.5 - 1.0], [x1 - x0 - 9.0, z1 - z0 - 8.0], [x1 - x0 - 20.0, z1 - z0 - 18.0], 0.0, shell, tint.scale(0.92));
    m.lathe([mid + 2.0, top + 9.0, z0 + 13.0], [0.0, 1.0, 0.0], &[[7.6, 0.0], [8.0, 2.0], [7.6, 6.0], [5.0, 9.0], [0.0, 10.0]], 10, k.plate, k.coat);
    m.gut(&[[mid + 9.0, top + 11.0, z0 + 13.0], [mid + 14.0, top + 12.0, z0 + 18.0], [mid + 15.0, top + 4.0, z0 + 26.0], [x1 + 0.6, top - 8.0, 6.0]], 1.0, "copper", W);
    m.gut(&[[mid - 5.0, top + 12.0, z0 + 13.0], [mid - 11.0, top + 13.0, z0 + 14.0], [mid - 13.0, top + 6.0, z0 + 8.0], [mid - 12.4, top - 2.0, z0 + 1.0]], 0.8, "copper", W);
    // the door in front, that nobody uses: raised, with a rim to it, hinges like two hands, and a handle to lean on
    m.t(mid, 13.0, z0 - 0.8, 29.0, 31.0, 1.8, shell, low.scale(0.95));
    m.t(mid, 44.0, z0 - 0.8, 29.0, 55.0, 1.8, shell, tint.scale(0.95));
    for q in LR {
        m.t(mid + q * 13.4, 13.4, z0 - 1.9, 2.0, 30.0, 1.4, shell, low.scale(0.86));
        m.t(mid + q * 13.4, 44.6, z0 - 1.9, 2.0, 54.0, 1.4, shell, tint.scale(0.86));
        m.t(mid, 56.0 + q * 42.0, z0 - 1.9, 28.8, 2.0, 1.4, shell, if q < 0.0 { low } else { tint }.scale(0.86));
    }
    m.t(mid, 68.0, z0 - 1.9, 24.8, 1.6, 1.0, shell, tint.scale(0.86));
    m.t(mid, 43.2, z0 - 1.6, 29.6, 1.5, 1.6, iron, W);
    for y in [24.0f32, 58.0, 90.0] {
        m.round([mid - 15.4, y - 4.0, z0 - 1.6], [mid - 15.4, y + 4.0, z0 - 1.6], 1.7, 1.7, 7, iron, W);
        for d in [-2.4f32, 0.0, 2.4] {
            m.horn(&[[mid - 15.0, y + d * 0.6, z0 - 2.4], [mid - 10.0, y + d, z0 - 3.4], [mid - 5.4 - d.abs(), y + d * 1.3, z0 - 2.4]], &[0.9, 0.75, 0.3], 5, iron, W);
        }
        for i in 0..3 {
            let h = m.s.h(600 + i + y as i64);
            m.t(mid - 14.0 + i as f32 * 3.0 + h, y - 6.0 - 11.0 * h, z0 - 1.8, 0.7 + 0.6 * h, 5.0 + 11.0 * h, 0.3, "rust_heavy", hx(0xC0A890));
        }
    }
    // (rime, where it does not shut any more)
    for i in 0..9 {
        let (h, side) = (m.s.h(590 + i), i % 2 == 0);
        let y = 18.0 + i as f32 * 8.6;
        m.t(mid + if side { 14.6 } else { -13.0 + 26.0 * h }, if side { y } else if i % 4 == 1 { 98.6 } else { 11.4 }, z0 - 2.3, if side { 1.4 } else { 6.0 + 5.0 * h }, if side { 5.0 + 5.0 * h } else { 1.8 }, 0.8, "ice", hx(0xE0F0F8));
    }
    m.horn(&[[mid + 10.6, 44.0, z0 - 1.6], [mid + 10.6, 46.0, z0 - 5.0], [mid + 10.6, 62.0, z0 - 5.0], [mid + 10.6, 64.0, z0 - 1.6]], &[1.3, 1.1, 1.1, 1.3], 6, "brass", OILED);
    m.lathe([mid + 0.6, 83.0, z0 - 1.6], [0.0, 0.0, -1.0], &[[10.6, 0.0], [10.6, 1.6], [8.4, 2.0], [8.4, 0.2]], 14, "brass", OILED);
    let g = |a: f32, b: f32| [mid + 0.6 - a, 83.0 + b, z0 - 2.0];
    if on { m.glow = true }
    m.decal([g(-6.6, 6.6), g(-6.6, -6.6), g(6.6, -6.6), g(6.6, 6.6)], "glass_frost", if on { hx(0x7FA8B8) } else { hx(0x5A6468) });
    m.glow = false;
    // (whatever hangs next to it leans on the glass)
    for (i, y) in [78.0f32, 80.4, 82.0, 81.2].into_iter().enumerate() {
        m.t(mid - 3.4 + i as f32 * 2.0, y, z0 - 2.5, 1.3, 5.0 - (i as f32 - 1.6).abs(), 0.4, "bio_bone", hx(0x586870));
    }
    m.t(mid - 0.4, 75.4, z0 - 2.5, 7.0, 3.6, 0.4, "bio_bone", hx(0x586870));
    m.pic(mid + 3.0, 30.0, z0 - 2.0, 9.0, 11.0, [0.0, 0.0, 3.0], "ledger_page", W);
    m.round([mid + 9.0, 72.6, z0 - 1.6], [mid + 9.0, 72.6, z0 - 3.4], 2.9, 2.7, 9, "brass", OILED);
    m.decal([[mid + 11.0, 74.6, z0 - 3.5], [mid + 11.0, 70.6, z0 - 3.5], [mid + 7.0, 70.6, z0 - 3.5], [mid + 7.0, 74.6, z0 - 3.5]], "gauges", W);
    if let Some(q) = m.q.last_mut() {
        q.uv = q.uv.map(|v| (v * 13.0 + 2.0) / 32.0);
    }
    // what makes it cold, on the side of it, and what comes off that
    m.t(x1 + 0.6, 22.0, 2.0, 1.8, 34.0, 26.0, "fin_steel", W);
    m.gut(&[[x1 - 0.6, 60.0, 8.0], [x1 + 1.2, 68.0, 9.0], [x1 + 0.6, 80.0, 0.0], [x1 + 1.0, 96.0, -8.0], [x1 - 0.6, 104.0, -8.0]], 1.0, "copper", W);
    for i in 0..5 {
        let x = x0 + 5.0 + i as f32 * 6.8;
        m.taper([x, 7.0 - (i % 2) as f32 * 2.0, z0 - 1.2], [x, 14.0, z0 - 1.6], [0.3, 0.3], [1.6, 1.4], 0.0, "ice", hx(0xD0E8F0));
    }
    // ---- behind, strips to keep the cold in: whatever goes through them they close after
    for (i, id) in STRIP.into_iter().enumerate() {
        let x = x0 + 5.0 + i as f32 * 5.2;
        m.joint(id, [x, 103.0, z1], |m| m.taper([x, 103.0, z1], [x, 30.0, z1 + 0.4], [4.8, 0.5], [4.9, 0.5], 0.0, "strips", hx(0xC8D0C8)));
    }
    m.b(mid, 102.0, z1, x1 - x0 - 2.0, 2.0, 1.6, "brushed");
    if on {
        m.caged([mid - 12.0, top + 12.4, z0 + 9.0], 2.2, hx(0x90D8FF), true);
    } else {
        m.caged([mid - 12.0, top + 12.4, z0 + 9.0], 2.2, W, false);
    }
}

/// An arm or a leg that nobody is on the other end of: as much of it as one sees from a few steps away.
fn spare(m: &mut M, o: [f32; 3], leg: bool, turn: f32, c: Rgb) {
    let [x, y, z] = o;
    let e = |a: f32| { let (s, c) = turn.to_radians().sin_cos(); (s * a, c * a) };
    let p = |f: f32, y1: f32| { let (dx, dz) = e(f); [x + dx, y - y1, z - dz] };
    m.horn(&[[x, y + 6.0, z], [x, y + 3.4, z + 0.8], [x, y + 1.0, z]], &[0.5, 0.5, 0.4], 4, "steel_dark", W);
    m.round(p(0.0, -1.4), p(0.0, 1.2), 1.4, 2.4, 7, "steel_dark", W);
    if leg {
        m.horn(&[p(0.0, 1.0), p(0.3, 6.0), p(0.6, 12.0)], &[3.0, 2.9, 2.1], 7, "plaster_white", c);
        m.round(p(0.6, 11.4), p(0.9, 14.0), 1.8, 1.8, 6, "rubber", RUB);
        m.horn(&[p(0.9, 13.4), p(0.2, 18.0), p(-0.2, 24.4)], &[2.2, 2.3, 1.3], 7, "plaster_white", c);
        m.taper(p(-0.8, 25.4), p(4.4, 27.6), [2.6, 2.0], [2.4, 1.0], turn, "rubber", c.scale(0.55));
    } else {
        m.horn(&[p(0.0, 1.0), p(0.2, 5.0), p(0.2, 8.6)], &[2.1, 1.9, 1.5], 7, "plaster_white", c);
        m.round(p(0.2, 8.2), p(0.5, 10.4), 1.4, 1.4, 6, "rubber", RUB);
        m.horn(&[p(0.6, 10.0), p(1.4, 13.0), p(2.2, 16.4)], &[1.7, 1.6, 1.0], 7, "plaster_white", c);
        // (the fingers are a little bent, as they are when nobody is holding on to anything)
        let h = p(2.4, 16.2);
        m.taper(h, p(3.0, 19.0), [2.4, 1.0], [2.6, 1.0], turn, "plaster_white", c.scale(0.96));
        for i in 0..4 {
            let (s, k) = (turn + 90.0).to_radians().sin_cos();
            let d = (i as f32 - 1.5) * 0.62;
            let (a, b) = (p(3.0, 18.8), p(4.1, 21.0 - 0.3 * (i as f32 - 1.4).abs()));
            m.taper([a[0] + s * d, a[1], a[2] - k * d], [b[0] + s * d, b[1], b[2] - k * d], [0.56, 0.56], [0.4, 0.4], 0.0, "plaster_white", c.scale(0.92));
        }
    }
}
/// What there is of it that is not in the cold: along the rail behind, each on a hook with a number on it.
fn spares(m: &mut M, k: &Skin) {
    let c = [0xE8DCC8u32, 0x4A5C80, 0xD8763A, 0xE0A8A0, 0x8A9A7A, 0xC8C8D0, 0x8A3A44, 0xD8B848];
    for (i, (deg, leg)) in [(-65.0f32, false), (-58.0, false), (-51.0, true), (-44.0, false), (-37.0, true), (42.0, false), (49.0, true), (56.0, false)].into_iter().enumerate() {
        let d = (on_rail(deg) - RAIL).normalize();
        let q = RAIL + d * (ROUND + 8.0);
        let turn = deg + 180.0 + 40.0 * (m.s.h(500 + i as i64) - 0.5);
        m.horn(&[(RAIL + d * (ROUND + 1.0) + Vec3::Y * 2.6).into(), (q + Vec3::Y * 3.0).into(), (q - Vec3::Y * 2.0).into()], &[0.8, 0.8, 0.6], 5, "steel_dark", W);
        spare(m, [q.x, 118.0, q.z], leg, turn, hx(c[(i * 5 + 2) % 8]));
        m.r(q.x + 1.4, 121.0, q.z - 0.6, 2.2, 3.0, 0.2, [0.0, deg, 12.0 * (m.s.h(520 + i as i64) - 0.5)], "paper", W);
    }
    // and one trunk, in the corner, that has been there for a long time
    let o = Vec3::new(-68.0, 74.0, 40.0);
    m.horn(&[[o.x, 128.0, o.z], [o.x, o.y + 10.0, o.z]], &[0.7, 0.6], 5, "steel_dark", W);
    m.horn(&[(o + Vec3::Y * 12.0).into(), (o + Vec3::Y * 9.0).into(), (o + Vec3::Y * 2.0).into(), (o - Vec3::Y * 6.0).into(), (o - Vec3::Y * 12.0).into()], &[1.6, 6.4, 7.0, 4.8, 5.8], 8, "plaster_white", hx(0xB8A890));
    for q in LR {
        m.round([o.x + q * 5.4, o.y + 7.0, o.z], [o.x + q * 8.0, o.y + 7.4, o.z], 1.9, 1.7, 7, "steel_dark", W);
        m.round([o.x + q * 2.8, o.y - 11.0, o.z], [o.x + q * 3.2, o.y - 14.0, o.z], 1.8, 1.5, 7, "steel_dark", W);
    }
    m.r(o.x + 1.0, o.y + 2.0, o.z - 6.8, 5.0, 3.6, 0.5, [0.0, 0.0, -4.0], "tally", W);
    m.truss([-74.0, 3.0, 46.0], [-73.0, 124.0, 45.0], 4.6, 1.2, k.joint, W);
    m.horn(&[[-73.0, 123.0, 45.0], [-68.0, 128.0, 40.0], [-56.0, 129.4, 30.0], [-48.0, 128.4, 19.0]], &[2.2, 1.8, 1.6, 1.4], 6, k.joint, W);
}

/// Tables at both sides of it, with what it wants within reach. Somebody else keeps those in order.
fn trays(m: &mut M) {
    let y = 34.0;
    let o = Vec3::new(-28.0, y, 24.0);
    // ---- needles in a cushion, a saucer of buttons, thread, a jar
    m.b(o.x, y, o.z, 22.0, 1.2, 14.0, "brushed");
    m.four(9.0, 5.0, |m, x, z| m.b(o.x + x, 3.4, o.z + z, 1.4, y - 3.4, 1.4, "brushed"));
    m.b(o.x, 14.0, o.z, 20.0, 1.0, 12.0, "brushed");
    m.round([o.x - 6.0, y + 1.2, o.z - 2.0], [o.x - 6.0, y + 4.0, o.z - 2.0], 3.6, 2.6, 8, "cloth", hx(0x9A2A34));
    for i in 0..7 {
        let (a, b) = (m.s.h(540 + i) * 4.4 - 2.2, m.s.h(550 + i) * 4.4 - 2.2);
        m.taper([o.x - 6.0 + a * 0.7, y + 3.2, o.z - 2.0 + b * 0.7], [o.x - 6.0 + a * 1.3, y + 8.0 + 2.0 * m.s.h(560 + i), o.z - 2.0 + b * 1.3], [0.24, 0.24], [0.3, 0.3], 0.0, "brushed", W);
    }
    for (i, c) in [0x201C20u32, 0xB03028, 0xD8D0C0].into_iter().enumerate() {
        let x = o.x + 1.4 + i as f32 * 3.4;
        m.round([x, y + 1.2, o.z + 3.0], [x, y + 5.0, o.z + 3.0], 1.4, 1.4, 7, "ribbed", hx(c).lerp(W, 0.2));
        m.round([x, y + 5.0, o.z + 3.0], [x, y + 5.5, o.z + 3.0], 1.7, 1.7, 7, "crate", W);
    }
    m.lathe([o.x + 5.0, y + 1.2, o.z - 3.4], [0.0, 1.0, 0.0], &[[0.0, 0.0], [2.0, 0.0], [3.4, 1.4], [3.0, 1.4], [1.8, 0.5], [0.0, 0.5]], 9, "plaster_white", W);
    // (a hand, on the shelf below, that was not wanted after all; and it is holding a pencil)
    m.taper([o.x - 4.0, 16.0, o.z], [o.x + 1.0, 16.2, o.z - 1.0], [2.0, 2.4], [1.4, 3.2], 90.0, "plaster_white", hx(0xE8D8C8));
    for i in 0..4 {
        let z = o.z - 2.4 + i as f32 * 0.85;
        m.horn(&[[o.x + 0.8, 16.2, z], [o.x + 2.8, 17.4, z - 0.1], [o.x + 4.0, 16.0, z - 0.1]], &[0.42, 0.38, 0.26], 4, "plaster_white", hx(0xE8D8C8));
    }
    m.taper([o.x + 1.6, 15.4, o.z - 4.0], [o.x + 4.4, 20.4, o.z + 2.0], [0.5, 0.5], [0.4, 0.4], 0.0, "crate", hx(0xE0B030));
    // ---- the other: sleeves, of every colour, folded; and a mirror, turned to the wall
    let o = Vec3::new(33.0, 30.0, 2.0);
    m.b(o.x, 30.0, o.z, 13.0, 1.2, 18.0, "brushed");
    m.four(5.0, 7.4, |m, x, z| m.b(o.x + x, 3.4, o.z + z, 1.4, 26.6, 1.4, "brushed"));
    for (i, c) in [0x4A5A78u32, 0xB84A3A, 0xE0D8C8, 0x5A6A4A].into_iter().enumerate() {
        m.r(o.x - 0.6 + 0.6 * m.s.h(570 + i as i64), 31.8 + i as f32 * 1.25, o.z - 3.0, 8.4, 1.1, 7.0, [0.0, 9.0 * (m.s.h(575 + i as i64) - 0.5), 0.0], "cloth", hx(c));
    }
    m.lathe([o.x + 1.0, 31.2, o.z + 5.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [2.4, 0.0], [2.6, 6.0], [1.6, 7.0], [1.6, 8.0], [0.0, 8.0]], 8, "glass_green", W);
}

/// The hand. It is what the bed would be in another theatre.
fn palm(m: &mut M, k: &Skin, on: bool) {
    let [a, b, c] = HEEL;
    m.joint(TRUCK, [0.0, 6.0, 20.0], |m| {
        // it goes to and fro on rails, for it has to put down what it holds
        m.taper([0.0, 7.6, 20.0], [0.0, 13.0, 20.0], [27.0, 30.0], [22.0, 24.0], 0.0, k.joint, W);
        m.taper([0.0, 13.0, 20.0], [0.0, 25.0, 20.0], [17.0, 19.0], [11.0, 12.0], 0.0, k.plate, k.coat);
        m.b(0.0, 9.0, 4.6, 24.0, 2.6, 0.7, "hazard");
        for q in LR {
            for z in LR {
                m.round([q * 9.8, 7.8, 20.0 + z * 10.0], [q * 12.2, 7.8, 20.0 + z * 10.0], 2.6, 2.6, 9, "brushed", OILED);
            }
            m.taper([q * 7.4, 18.0, 20.0], [q * 7.4, 33.0, 20.0], [2.6, 11.0], [2.2, 8.0], 0.0, k.joint, W);
            m.gut(&[[q * 6.0, 12.0, 32.0], [q * 9.0, 20.0, 38.0], [q * 7.0, 32.0, 40.0], [q * 4.6, 42.0, 44.0]], 1.5, k.hose, RUB);
        }
        // what lifts it
        m.joint(PUMP, [0.0, 14.0, 33.0], |m| {
            m.lathe([0.0, 13.0, 33.0], [0.0, 1.0, 0.0], &[[4.4, 0.0], [6.0, 2.0], [4.4, 4.0], [6.0, 6.0], [4.4, 8.0], [5.4, 10.0], [0.0, 11.0]], 8, "leather", hx(0x6A5A50));
        });
        m.limbed(PALM, [a.into(), b.into(), c.into()], 5.4, k, |m| {
            let y = c.y;
            m.round([-6.4, y, c.z], [6.4, y, c.z], 3.8, 3.8, 9, k.joint, W);
            // ---- the heel of it, four long bones that spread, and plates of leather over those
            slab(m, [[7.6, y - 0.6, 14.0], [7.6, y - 0.6, 3.0], [-7.6, y - 0.6, 3.0], [-7.6, y - 0.6, 14.0]], 4.6, k.plate, k.coat);
            slab(m, [[7.6, y - 1.0, 5.0], [13.4, y - 1.2, -14.0], [-13.4, y - 1.2, -14.0], [-7.6, y - 1.0, 5.0]], 2.4, k.plate, k.coat.scale(0.9));
            for i in 0..4 {
                let x = -10.5 + 7.0 * i as f32;
                m.bone([x * 0.36, y - 2.4, 11.0], [x, y - 2.2, -14.6], 2.3, k.bone, k.tint);
                m.horn(&[[x * 0.5, y - 5.2, 9.0], [x * 0.9, y - 5.4, -4.0], [x, y - 4.2, -14.0]], &[0.8], 5, "cable_black", W);
            }
            for (x, z, w, d) in [(0.0f32, 7.0f32, 13.0f32, 8.6f32), (-6.2, -5.0, 11.4, 12.0), (6.2, -5.0, 11.4, 12.0)] {
                m.taper([x, y + 0.6, z], [x, y + 2.8, z], [w, d], [w - 3.0, d - 3.0], 0.0, "leather", hx(0x9A6E58));
                m.taper([x, y + 2.7, z], [x, y + 3.5, z], [w - 3.0, d - 3.0], [w - 6.4, d - 6.4], 0.0, "leather", hx(0x7A5244));
            }
            // (lines on it, as there are on any)
            m.b(-3.0, y + 2.9, -11.4, 17.0, 0.5, 0.6, "cast_black");
            if on {
                for q in LR {
                    m.glow(q * 13.6, y - 0.4, -8.0, 0.9, 0.9, 5.0, "lamp_tube", hx(0xBFE8FF));
                }
            }
            for i in 0..5 {
                let (root, mid, tip, r) = digit(i);
                let side = if i < 4 { Vec3::X } else { Vec3::new(0.35, 0.0, 1.0).normalize() };
                let up = Vec3::Y;
                m.joint(DIGIT[i], root.into(), |m| {
                    m.round((root - side * r * 1.25).into(), (root + side * r * 1.25).into(), r * 1.2, r * 1.2, 8, "blued", W);
                    m.horn(&[root.into(), root.lerp(mid, 0.3).into(), root.lerp(mid, 0.72).into(), mid.into()], &[r, r * 1.04, r * 0.8, r * 0.98], 6, k.bone, k.tint);
                    let p = root.lerp(mid, 0.5);
                    m.taper((root.lerp(mid, 0.18) + up * r * 0.8).into(), (root.lerp(mid, 0.84) + up * r * 0.75).into(), [r * 1.7, 1.1], [r * 1.4, 0.9], 0.0, "leather", hx(0x9A6E58));
                    m.horn(&[(root - up * r * 1.3).into(), (p - up * r * 1.5).into(), (mid - up * r * 1.25).into()], &[0.55], 4, "copper", W);
                    m.joint(NAIL[i], mid.into(), |m| {
                        m.round((mid - side * r * 1.15).into(), (mid + side * r * 1.15).into(), r * 1.05, r * 1.05, 8, "blued", W);
                        m.horn(&[mid.into(), mid.lerp(tip, 0.34).into(), mid.lerp(tip, 0.8).into(), tip.into()], &[r * 0.92, r * 0.9, r * 0.72, r * 0.36], 6, k.bone, k.tint.scale(1.04));
                        m.taper((mid.lerp(tip, 0.24) + up * r * 0.7).into(), (mid.lerp(tip, 0.92) + up * r * 0.5).into(), [r * 1.5, 1.0], [r * 0.9, 0.7], 0.0, "leather", hx(0x8A5E4C));
                    });
                });
            }
        });
    });
    // the ram behind it, that the elbow is held up by
    m.ram(LUNGE[0], LUNGE[1], LUNGED[0], LUNGED[1], 2.4, k.plate, k.coat);
}
/// Root, knuckle and tip of each of its fingers, as it lies open; and how thick they are. The last of them is the thumb.
fn digit(i: usize) -> (Vec3, Vec3, Vec3, f32) {
    let y = HEEL[2].y;
    if i == 4 {
        return (Vec3::new(13.6, y, 1.0), Vec3::new(23.0, y + 1.0, -8.0), Vec3::new(26.4, y + 2.4, -19.0), 2.5);
    }
    let x = -10.5 + 7.0 * i as f32;
    let l = [12.0, 13.4, 13.0, 11.4][i];
    (Vec3::new(x, y - 0.6, -15.6), Vec3::new(x * 1.06, y - 0.2, -15.6 - l), Vec3::new(x * 1.04, y + 0.8, -15.6 - l * 1.94), 2.3)
}
const LUNGED: [[f32; 3]; 2] = [[0.0, 16.0, 30.0], [0.0, 40.0, 44.0]];

/// What the head sits on the end of: a stem, twice as long as anybody's arm, and a horseshoe of lamps.
fn stalk(m: &mut M, k: &Skin, on: bool) {
    let [a, b, c] = ROOT;
    m.taper([a.x, 3.4, a.z], [a.x, 8.0, a.z], [17.0, 17.0], [10.0, 10.0], 0.0, k.joint, W);
    m.lathe([a.x, 7.6, a.z], [0.0, 1.0, 0.0], &[[7.0, 0.0], [6.0, 2.0], [4.6, 3.0], [0.0, 3.0]], 10, k.plate, k.coat);
    for i in 0..5 {
        let (s, o) = (i as f32 * 72.0f32 + 10.0).to_radians().sin_cos();
        m.horn(&[[a.x + s * 4.0, 9.0, a.z + o * 4.0], [a.x + s * 9.0, 7.6, a.z + o * 9.0], [a.x + s * 13.0, 3.6, a.z + o * 13.0]], &[1.8, 1.5, 0.7], 5, k.bone, k.tint);
    }
    let out = Vec3::new(-1.0, 0.2, 0.0);
    m.joint(STALK[0], a.into(), |m| {
        m.round((a - Vec3::Z * 3.6).into(), (a + Vec3::Z * 3.6).into(), 4.0, 4.0, 9, k.joint, W);
        m.spine(a.into(), b.into(), 8, 4.6, out.into(), 4.0, k.bone, k.tint);
        m.hose((a + Vec3::new(3.0, 2.0, 0.0)).into(), (b + Vec3::new(3.0, -2.0, 0.0)).into(), 3.0, 1.1, k.hose, RUB);
        m.joint(STALK[1], b.into(), |m| {
            m.round((b - Vec3::Z * 3.2).into(), (b + Vec3::Z * 3.2).into(), 3.4, 3.4, 9, k.joint, W);
            m.round((b - Vec3::Z * 4.0).into(), (b + Vec3::Z * 4.0).into(), 1.5, 1.5, 6, "brass", W);
            m.spine(b.into(), c.into(), 8, 3.9, [-0.8, 0.6, 0.0], 5.0, k.bone, k.tint);
            m.hose((b + Vec3::new(2.4, 0.0, 1.0)).into(), (c + Vec3::new(1.0, -2.0, 1.0)).into(), 5.0, 0.9, k.hose, RUB);
            m.joint(STALK[2], c.into(), |m| {
                m.round((c - Vec3::X * 2.8).into(), (c + Vec3::X * 2.8).into(), 2.4, 2.4, 8, k.joint, W);
                // a clamp, that the horseshoe slides through
                m.horn(&[c.into(), (c - Vec3::Y * 2.4).into()], &[2.2, 1.8], 7, k.plate, k.coat);
                m.b(c.x, RING.y + 11.4, RING.z, 5.0, 3.4, 4.6, "brass");
                m.joint(HALO, RING.into(), |m| {
                    let p = |a: f32, r: f32, z: f32| { let (s, o) = a.to_radians().sin_cos(); [RING.x + s * r, RING.y + o * r, RING.z + z] };
                    m.horn(&(0..=12).map(|i| p(-126.0 + i as f32 * 21.0, 13.0, 0.6)).collect::<Vec<_>>(), &[1.0, 1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.0], 6, k.plate, k.coat);
                    for i in 0..11 {
                        let [x, y, z] = p(-115.0 + i as f32 * 23.0, 13.0, -1.6);
                        if on { m.glow(x, y - 1.2, z, 2.6, 2.4, 0.9, "lamp_white", if k.kuro { hx(0xD0F4FF) } else { hx(0xFFF0D0) }) } else { m.b(x, y - 1.2, z, 2.6, 2.4, 0.9, "glass_dark") }
                    }
                    for (i, a) in PINNED.into_iter().enumerate() {
                        m.joint(PIN[i], p(a, 12.0, 0.6), |m| {
                            m.horn(&[p(a, 15.6, 0.6), p(a, 7.6, 0.6)], &[0.8, 0.6], 6, "brushed", W);
                            m.round(p(a, 8.0, 0.6), p(a, 6.8, 0.6), 0.9, 1.4, 7, "rubber", RUB);
                            m.round(p(a, 15.4, 0.6), p(a, 16.8, 0.6), 1.3, 1.3, 6, "brass", W);
                        });
                    }
                });
            });
        });
    });
}
/// Where round the head the four pins are: over each ear, and two on the crown.
const PINNED: [f32; 4] = [-88.0, 88.0, -34.0, 34.0];

/// Its eye, and its best lamp: a dish with six lights in it and one lens.
fn eye(m: &mut M, k: &Skin, on: bool) {
    let [a, b, c] = HUNG;
    m.joint(LAMP[0], a.into(), |m| {
        m.round((a - Vec3::X * 3.0).into(), (a + Vec3::X * 3.0).into(), 3.0, 3.0, 8, k.joint, W);
        m.spine(a.into(), b.into(), 5, 3.4, [0.0, 1.0, 0.0], 2.0, k.bone, k.tint);
        m.joint(LAMP[1], b.into(), |m| {
            m.round((b - Vec3::X * 2.6).into(), (b + Vec3::X * 2.6).into(), 2.6, 2.6, 8, k.joint, W);
            m.spine(b.into(), c.into(), 5, 3.0, [0.4, 1.0, -0.4], 2.4, k.bone, k.tint);
            m.hose((b + Vec3::Z * 1.6).into(), (c + Vec3::new(0.0, 3.0, 2.0)).into(), 3.0, 0.8, k.hose, RUB);
            m.joint(LAMP[2], c.into(), |m| {
                // (drawn looking straight down)
                m.lathe(c.into(), [0.0, -1.0, 0.0], &[[0.0, -2.4], [3.4, -2.0], [8.0, 0.6], [12.6, 3.0], [13.4, 5.0], [12.4, 5.4], [9.0, 3.6], [0.0, 3.2]], 14, k.plate, k.coat);
                for i in 0..6 {
                    let (s, o) = (i as f32 * 60.0f32).to_radians().sin_cos();
                    let p = |y: f32, r: f32| [c.x + s * r, c.y - y, c.z + o * r];
                    m.round(p(2.6, 8.4), p(5.0, 8.2), 2.8, 3.1, 8, "brass", OILED);
                    if on { m.glow = true }
                    m.round(p(4.8, 8.2), p(5.4, 8.2), 2.3, 2.3, 8, if on { "lamp_white" } else { "glass_dark" }, if on { hx(0xFFF4DC) } else { W });
                    m.glow = false;
                }
                m.lathe([c.x, c.y - 3.0, c.z], [0.0, -1.0, 0.0], &[[4.4, 0.0], [4.6, 2.6], [3.4, 2.8], [3.4, 1.8]], 10, "blued", W);
                m.decal([[c.x - 3.2, c.y - 5.2, c.z - 3.2], [c.x - 3.2, c.y - 5.2, c.z + 3.2], [c.x + 3.2, c.y - 5.2, c.z + 3.2], [c.x + 3.2, c.y - 5.2, c.z - 3.2]], "lens", W);
                for (i, q) in LR.into_iter().enumerate() {
                    m.joint(IRIS[i], [c.x, c.y - 5.6, c.z + q * 4.6], |m| slab(m, [[c.x + 4.2, c.y - 5.7, c.z + q * 4.8], [c.x + 3.4, c.y - 5.7, c.z + q * 3.2], [c.x - 3.4, c.y - 5.7, c.z + q * 3.2], [c.x - 4.2, c.y - 5.7, c.z + q * 4.8]], 0.5, "blued", W));
                }
            });
        });
    });
}

/// What fetches: a carriage on the rail, a column under it, and an arm with three talons.
fn claw(m: &mut M, k: &Skin) {
    let p = on_rail(PARKED);
    let (s, o) = PARKED.to_radians().sin_cos();
    let (to, side) = (-Vec3::new(s, 0.0, o), Vec3::new(o, 0.0, -s));
    m.joint(CARRIAGE, RAIL.into(), |m| {
        for q in LR {
            m.round((p + side * q * 4.0 + Vec3::Y * 1.0 - to * 1.8).into(), (p + side * q * 4.0 + Vec3::Y * 1.0 + to * 1.8).into(), 2.4, 2.4, 9, "brushed", OILED);
        }
        m.taper((p + Vec3::Y * 2.2).into(), (p - Vec3::Y * 5.0).into(), [12.0, 5.6], [8.0, 5.0], PARKED, k.joint, W);
        m.truss((p - Vec3::Y * 4.0).into(), (p - Vec3::Y * 34.0).into(), 4.4, 1.1, k.joint, W);
        m.round((p - Vec3::Y * 32.0).into(), (p - Vec3::Y * 37.0).into(), 3.6, 3.2, 8, k.plate, k.coat);
        let (a, w) = (p - Vec3::Y * 36.0, p + to * 24.0 - Vec3::Y * 48.0);
        let mid = (a + w) * 0.5;
        // (39 to each length of it)
        let b = mid + (Vec3::Y * 0.8 + side * 0.9).normalize() * (39.0f32 * 39.0 - (w - a).length_squared() * 0.25).sqrt();
        m.limbed(CLAW, [a.into(), b.into(), w.into()], 3.4, k, |m| {
            m.round(w.into(), (w - Vec3::Y * 4.0).into(), 2.8, 3.2, 8, k.plate, k.coat);
            for (i, id) in TALON.into_iter().enumerate() {
                let (n, q) = (i as f32 * TAU / 3.0 + 0.4).sin_cos();
                let at = |r: f32, d: f32| [w.x + n * r, w.y - d, w.z + q * r];
                m.joint(id, at(2.4, 4.2), |m| {
                    m.horn(&[at(2.4, 3.6), at(5.0, 6.4), at(5.6, 9.6), at(3.4, 13.0), at(1.6, 14.2)], &[1.2, 1.1, 0.95, 0.7, 0.3], 6, "brushed", OILED);
                    m.taper(at(4.6, 8.2), at(3.0, 12.4), [1.6, 1.0], [1.2, 0.6], 0.0, "rubber", RUB);
                });
            }
        });
    });
}

/// An arm like the others, and thinner: one length of bone, and two rods side by side.
fn slender(m: &mut M, [a, b, c]: [u8; 3], [p, q, r]: [Vec3; 3], big: f32, k: &Skin, hand: impl FnOnce(&mut M)) {
    let side = (q - p).cross(r - q).normalize_or(Vec3::Z);
    m.joint(a, p.into(), |m| {
        m.round((p - side * big * 1.2).into(), (p + side * big * 1.2).into(), big, big, 8, k.joint, W);
        let at = |x: f32| p.lerp(q, x).to_array();
        m.horn(&[at(0.0), at(0.14), at(0.5), at(0.88), at(1.0)], &[big * 0.8, big * 0.95, big * 0.5, big * 0.8, big * 0.7], 6, k.bone, k.tint);
        m.hose((p + side * big * 0.9).into(), (q + side * big * 0.8).into(), big * 0.8, big * 0.24, k.hose, RUB);
        m.joint(b, q.into(), |m| {
            m.round((q - side * big).into(), (q + side * big).into(), big * 0.8, big * 0.8, 8, k.joint, W);
            m.round((q - side * big * 1.2).into(), (q + side * big * 1.2).into(), big * 0.36, big * 0.36, 6, "brass", W);
            for s in LR {
                m.horn(&[(q + side * s * big * 0.44).into(), q.lerp(r, 0.5).into(), (r + side * s * big * 0.30).into()], &[big * 0.46, big * 0.26, big * 0.36], 5, k.bone, k.tint.scale(1.04));
            }
            m.horn(&[(q + (r - q) * 0.08 + Vec3::Y * big * 0.5).into(), (q + (r - q) * 0.7 + Vec3::Y * big * 0.3).into()], &[big * 0.2], 4, "copper", W);
            m.joint(c, r.into(), hand);
        });
    });
}
/// The two that sew. Each has four joints, a needle as long as a forearm, its own thread, and at the root of the needle something to bite it off with.
fn needles(m: &mut M, k: &Skin, on: bool) {
    let [a, b, w] = SEWER;
    for (i, q) in LR.into_iter().enumerate() {
        m.taper([q * a.x, 3.4, a.z], [q * a.x, 9.0, a.z], [12.0, 12.0], [6.0, 6.0], 0.0, k.joint, W);
        m.bone([q * a.x, 8.0, a.z], [q * a.x, 43.0, a.z], 3.2, k.bone, k.tint);
        m.taper([q * (a.x + 1.0), 14.0, a.z - 3.0], [q * (a.x + 0.6), 36.0, a.z - 2.8], [6.0, 1.6], [4.4, 1.2], 0.0, k.plate, k.coat);
        m.gut(&[[q * a.x, 4.0, a.z + 6.0], [q * (a.x + 5.0), 18.0, a.z + 6.0], [q * (a.x + 3.0), 36.0, a.z + 4.0], [q * a.x, 45.0, a.z + 2.0]], 1.1, k.hose, RUB);
        let c = Vec3::new(q * w.x, w.y, w.z);
        slender(m, SEWS[i], [at(q, a).into(), at(q, b).into(), c], 2.5, k, |m| {
            m.round((c - Vec3::X * 2.0).into(), (c + Vec3::X * 2.0).into(), 1.7, 1.7, 7, "blued", W);
            m.joint(NEEDLE[i], c.into(), |m| {
                m.horn(&[c.into(), (c - Vec3::Y * 3.0).into()], &[1.6, 1.2], 7, k.plate, k.coat);
                m.horn(&[(c - Vec3::Y * 2.6).into(), (c + Vec3::new(0.0, -9.0, 0.5)).into(), (c + Vec3::new(0.0, -14.0, 0.2)).into(), (c + Vec3::new(0.0, -NEEDLED, -0.6)).into()], &[0.62, 0.5, 0.36, 0.06], 5, "brushed", W);
                m.joint(JAWS[i], (c + Vec3::new(0.0, -3.0, -1.4)).into(), |m| {
                    m.taper((c + Vec3::new(0.0, -2.6, -1.4)).into(), (c + Vec3::new(0.0, -6.4, -1.0)).into(), [1.5, 0.9], [0.9, 0.5], 0.0, "brass", W);
                });
                m.taper((c + Vec3::new(0.0, -2.6, 1.5)).into(), (c + Vec3::new(0.0, -6.2, 1.1)).into(), [1.5, 0.9], [0.9, 0.5], 0.0, "brass", W);
                if on {
                    m.glow(c.x, c.y - 3.4, c.z - 2.4, 0.9, 0.9, 0.6, "lamp_white", hx(0xFFE8C0));
                }
            });
            m.joint(REEL[i], (c + Vec3::new(q * 3.4, 1.4, 1.0)).into(), |m| {
                let r = c + Vec3::new(q * 3.4, 1.4, 1.0);
                m.round((r - Vec3::X * 1.5).into(), (r + Vec3::X * 1.5).into(), 1.8, 1.8, 7, "ribbed", if i == 0 { hx(0xE05A4C) } else { hx(0x8A8A94) });
                for d in [-1.7f32, 1.7] {
                    m.round((r + Vec3::X * (d - 0.2)).into(), (r + Vec3::X * (d + 0.2)).into(), 2.3, 2.3, 7, "brass", W);
                }
            });
        });
        let t = c - Vec3::Y * NEEDLED;
        m.joint(THREAD[i], t.into(), |m| m.horn(&[t.into(), (t + Vec3::Y * 10.0).into()], &[0.2], 3, "rubber", if i == 0 { hx(0xD04438) } else { hx(0x303036) }));
    }
}
/// So long is a needle, from the last joint to its point.
const NEEDLED: f32 = 17.0;

// ---- the beats
const LIFT: u8 = 1;
const WATCH: u8 = 2;
const DOWN: u8 = 3;
const FETCH: u8 = 4;
const INTO: u8 = 5;
const JOIN: u8 = 6;
const COMPARE: u8 = 7;
const OFFER: u8 = 8;
const SEW: u8 = 9;
const TRY: u8 = 10;
const SPARK: u8 = 11;
const HANDS: u8 = 12;
const RISE: u8 = 13;
const STEADY: u8 = 14;
const PROUD: u8 = 15;
const GIVE: u8 = 16;
/// `Beat::arg`: which part this is about (three bits), which is fetched meanwhile (three more, or none), and whether there is somebody watching
const NONE: u8 = 7;
const SOUL: u8 = 128;
fn seat(i: u8) -> Option<Seat> {
    Seat::ALL.get((i & 7) as usize).copied()
}
fn about(s: Seat, next: Option<Seat>) -> u8 {
    s.i() as u8 | next.map_or(NONE, |n| n.i() as u8) << 3
}

/// Out of what there is: whatever is missing, one after another. `odd`: nothing goes with anything, and it thinks that over.
fn making(l: &Cargo, r: &mut Rng, odd: bool) -> Vec<Beat> {
    if !l.has(Seat::Head) || !matches!(l.sort, Sort::Head | Sort::Body) {
        return vec![];
    }
    let mut left: Vec<Seat> = Seat::LIMBS.into_iter().filter(|s| !l.has(*s)).collect();
    if left.is_empty() && l.has(Seat::Torso) {
        return sewing(l, r);
    }
    let who = if l.awake { SOUL } else { 0 };
    let slow = if l.soul { 1.0 } else { 0.62 };
    let mut v = vec![Beat::of(LIFT, who, r.range(3.0, 3.8) * slow)];
    if l.awake && r.chance(0.75) {
        v.push(Beat::of(WATCH, who | r.below(2) as u8, r.range(2.0, 3.2)));
    }
    if l.has(Seat::Torso) {
        v.push(Beat::of(DOWN, who, r.range(3.2, 4.0) * slow));
    } else {
        let t = about(Seat::Torso, None) | who;
        v.push(Beat::of(FETCH, t, r.range(3.8, 4.6) * slow.max(0.8)).does(Does::Fetches(Seat::Torso, 1)).at(0.42));
        if l.awake && r.chance(if odd { 0.9 } else { 0.4 }) {
            v.push(Beat::of(COMPARE, t, r.range(1.8, 2.8)));
        }
        v.push(Beat::of(INTO, t, r.range(2.0, 2.6) * slow));
        v.push(Beat::of(JOIN, t, r.range(5.0, 6.4) * slow).does(Does::Fits(Seat::Torso, 1)).at(0.90));
    }
    // (arms first, as a rule: then they have something to hold on with)
    let arms = r.chance(0.6);
    let mut order = vec![];
    while !left.is_empty() {
        let some: Vec<usize> = (0..left.len()).filter(|i| !arms || left[*i].arm() || !left.iter().any(|s| s.arm())).collect();
        order.push(left.remove(some[r.below(some.len())]));
    }
    // what is fetched for that place: and there are more left arms about than right ones
    let part = |s: Seat| match s { Seat::ArmR if odd => Seat::ArmL, s => s };
    if let Some(s) = order.first() {
        v.push(Beat::of(FETCH, about(*s, None) | who, r.range(3.2, 4.0) * slow.max(0.9)).does(Does::Fetches(part(*s), 1)).at(0.42));
    }
    for (i, s) in order.iter().enumerate() {
        let next = order.get(i + 1).copied();
        let (now, then) = (about(*s, None) | who, about(*s, next) | who);
        if l.soul && r.chance(if odd { 0.7 } else { 0.22 }) {
            v.push(Beat::of(COMPARE, now, r.range(1.5, 2.4)));
        }
        // (to their other side it has further to go)
        let far = if s.side() < 0.0 { slow.max(0.9) } else { slow };
        v.push(Beat::of(OFFER, now, r.range(1.9, 2.5) * far).does(Does::Fits(*s, 1)).at(0.74));
        let sew = Beat::of(SEW, then, r.range(3.4, 4.4) * slow.max(0.8));
        v.push(match next { Some(n) => sew.does(Does::Fetches(part(n), 1)).at(0.58), None => sew });
        if l.soul {
            v.push(Beat::of(TRY, then, r.range(2.4, 3.2)));
        } else if next.is_some() {
            v.push(Beat::of(TRY, then, r.range(1.9, 2.3)));
        }
    }
    finish(&mut v, l, r);
    v
}
/// On their feet, and looked at.
fn finish(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng) {
    let who = if l.awake { SOUL } else { 0 };
    let slow = if l.soul { 1.0 } else { 0.7 };
    if l.soul && !l.awake {
        v.push(Beat::of(SPARK, SOUL, r.range(2.4, 3.2)).does(Does::Wakes(0)).at(0.55));
    }
    if l.soul && r.chance(0.8) {
        v.push(Beat::of(HANDS, SOUL, r.range(3.4, 4.8)));
    }
    v.push(Beat::of(RISE, who, r.range(3.2, 4.0) * slow));
    v.push(Beat::of(STEADY, who | r.below(3) as u8, r.range(2.2, 3.4) * slow));
    if l.soul {
        v.push(Beat::of(PROUD, SOUL | r.below(2) as u8, r.range(3.4, 5.0)));
    }
    v.push(Beat::of(GIVE, who, r.range(2.8, 3.4)).does(Does::Gives(0, 1)).at(0.40));
}
/// Somebody who is whole, and has come apart a little: every seam once more.
fn sewing(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !l.has(Seat::Head) || !l.has(Seat::Torso) || l.sort != Sort::Body {
        return vec![];
    }
    let who = if l.awake { SOUL } else { 0 };
    let slow = if l.soul { 1.0 } else { 0.65 };
    let mut v = vec![Beat::of(LIFT, who, r.range(3.0, 3.8) * slow)];
    if l.awake && r.chance(0.7) {
        v.push(Beat::of(WATCH, who | r.below(2) as u8, r.range(2.0, 3.0)));
    }
    v.push(Beat::of(DOWN, who, r.range(3.2, 4.0) * slow));
    let mut left: Vec<Seat> = l.limbs().chain([Seat::Head]).collect();
    while !left.is_empty() {
        let s = left.remove(r.below(left.len()));
        v.push(Beat::of(SEW, about(s, None) | who, r.range(3.6, 5.2) * slow.max(0.85)).does(Does::Mends(s)).at(0.92));
        if l.soul && s != Seat::Head && r.chance(0.75) {
            v.push(Beat::of(TRY, about(s, None) | who, r.range(2.4, 3.2)));
        }
    }
    finish(&mut v, l, r);
    v
}
fn together(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    making(l, r, false)
}
fn of_what_there_is(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    making(l, r, true)
}
fn feels(b: &Beat) -> Touch {
    let s = seat(b.arg).unwrap_or(Seat::Torso);
    match b.what {
        LIFT => Touch::Taken,
        WATCH | PROUD => Touch::Looked,
        DOWN | RISE => Touch::Carried,
        FETCH | INTO => Touch::Waits,
        COMPARE => Touch::Shown(s),
        JOIN | OFFER => Touch::Fitted(s),
        SEW => Touch::Mended,
        TRY | STEADY => Touch::Held,
        SPARK => Touch::Charged,
        HANDS => Touch::Shown(Seat::ArmR),
        GIVE => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// What it goes by. Nobody can say of a head how long the arms are going to be, so it takes them as they mostly are.
fn usual(l: &Cargo) -> Cargo {
    if l.hip[1] > 8.0 && l.arm > 3.0 { *l } else { Cargo { half: Vec3::new(9.0, 21.0, 4.8), shoulder: [6.7, 3.2], hip: [2.9, 17.6], arm: 15.6, leg: 21.6, ..*l } }
}
fn thick(l: &Cargo) -> f32 {
    if l.half.y < 9.0 { 4.0 } else { (l.half.z * 0.82).min(9.0) }
}
/// Where they are brought; where the head waits, and looks on; where they lie, and how far back they lean there; and where they stand in the end.
const BROUGHT: Vec3 = Vec3::new(-66.0, 28.0, -40.0);
const ABOVE: Vec3 = Vec3::new(0.0, 103.0, 6.0);
const LIES: Vec3 = Vec3::new(0.0, 76.0, 2.0);
const LEAN: f32 = 38.0;
const STANDS: Vec3 = Vec3::new(0.0, 52.0, -66.0);
fn lean(deg: f32) -> Quat {
    Quat::from_rotation_x(deg.to_radians())
}
type Stood = (Vec3, Quat);
fn mix(a: Stood, b: Stood, k: f32) -> Stood {
    (a.0.lerp(b.0, k), a.1.slerp(b.1, k))
}
/// The end of the neck of whoever it is, all the way through.
fn whom(c: &Cue, l: &Cargo) -> Stood {
    let body = l.has(Seat::Torso);
    let brought = if body { (BROUGHT + Vec3::Y * 2.0, both(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y)) } else { (BROUGHT, Quat::IDENTITY) };
    // (looking down on it, a little to one side and then to the other)
    let above = (ABOVE + Vec3::new(1.2 * c.sway(0.06, 0.0), 0.8 * c.sway(0.08, 0.3), 0.0), Quat::from_rotation_y(0.16 * c.sway(0.05, 0.1)) * lean(-30.0));
    let u = lean(LEAN) * Vec3::Y;
    let lies = (LIES, lean(LEAN));
    // whoever has something under them already is lifted as high as they are long, and hangs
    let up = (Vec3::new(-62.0, (34.0 + l.drop()).clamp(78.0, 92.0), -44.0), Quat::IDENTITY);
    let first = |k: f32| -> Stood {
        if body {
            let (a, b) = (ease(((k - 0.40) / 0.46).clamp(0.0, 1.0)), ease(((k - 0.44) / 0.5).clamp(0.0, 1.0)));
            (brought.0.lerp(up.0, a), brought.1.slerp(up.1, b))
        } else {
            let q = ease(((k - 0.42) / 0.56).clamp(0.0, 1.0));
            let p = mix(brought, above, q);
            (p.0 + Vec3::new(-4.0, 16.0, -16.0) * hump(q), p.1)
        }
    };
    match c.beat.what {
        LIFT => first(c.k),
        WATCH if body => up,
        DOWN => {
            let k = c.from(0.02, 0.86);
            let p = mix(up, lies, k);
            (p.0 + Vec3::new(0.0, 12.0, -16.0) * hump(k), up.1.slerp(lies.1, c.from(0.34, 0.9)))
        }
        WATCH | FETCH | INTO if !body => above,
        COMPARE if !body => above,
        JOIN => {
            // back over it, and then down on to what has been drawn up out of there
            let over = (LIES + u * 17.0, lean(LEAN));
            if c.k < 0.34 { mix(above, over, c.from(0.0, 0.32)) } else { (LIES + u * 17.0 * (1.0 - c.from(0.44, 0.88)), over.1) }
        }
        RISE => {
            let k = c.from(0.10, 0.94);
            let p = mix(lies, (STANDS, Quat::IDENTITY), k);
            (p.0 + Vec3::new(0.0, 5.0, 6.0) * hump(k), lies.1.slerp(Quat::IDENTITY, c.from(0.04, 0.84)))
        }
        STEADY => {
            // the knees do not hold yet; it has them; and once more
            let dip = 2.2 * c.over(0.10, 0.22, 0.26, 0.42) + 1.0 * c.over(0.52, 0.60, 0.62, 0.74);
            (STANDS - Vec3::Y * dip, Quat::from_rotation_z(0.05 * (c.k * 9.0).sin() * (1.0 - c.k)) * lean(-4.0 * c.over(0.10, 0.24, 0.28, 0.46)))
        }
        PROUD | GIVE => (STANDS, Quat::IDENTITY),
        _ => lies,
    }
}
/// Which way a part lies that is on, from where it is on: as they lie there with it.
fn lying(s: Seat) -> Vec3 {
    let q = s.side();
    match s {
        Seat::ArmL => Vec3::new(-0.62, -0.75, 0.10),
        Seat::ArmR => Vec3::new(0.40, -0.75, 0.10),
        _ => Vec3::new(q * if q < 0.0 { 0.10 } else { 0.16 }, -1.0, 0.04),
    }.normalize()
}
/// The middle of a part when it is where it belongs, and how it is turned. (A trunk hangs from its neck.)
fn placed(at: Stood, l: &Cargo, s: Seat) -> Stood {
    if s == Seat::Torso {
        return (at.0 - at.1 * Vec3::Y * TRUNK, at.1);
    }
    let way = lying(s);
    let long = if s.arm() { l.arm * 0.47 } else { l.leg * 0.5 + 0.8 };
    (at.0 + at.1 * (l.socket(s) + way * long), at.1 * Quat::from_rotation_arc(Vec3::NEG_Y, way))
}
/// From the neck to the middle of a trunk that has nothing on it.
const TRUNK: f32 = 11.0;

/// Whatever it has fetched is held here, for everybody to see, before it goes where it goes; and this is where it hangs in the cold.
const SHOWN: Vec3 = Vec3::new(25.0, 92.0, -6.0);
const COLD: Vec3 = Vec3::new(60.0, 64.0, 2.0);
/// Where the carriage stands while there is work, degrees; and how far round it goes for their left side.
const AT_WORK: f32 = 40.0;
const BEHIND: f32 = 65.0;
struct Fetch {
    /// where the carriage is, degrees; the middle of what is in the claw, and how that is turned
    round: f32,
    part: Stood,
    /// the wrist of it, which way is up for that, how far it is turned about itself, and how far open it is
    wrist: Vec3,
    up: Vec3,
    yaw: f32,
    open: f32,
}
/// From the first of four places to the last, by way of the others, and round the corners.
fn along(p: [Vec3; 4], k: f32) -> Vec3 {
    let x = (k * 3.0).clamp(0.0, 2.999);
    let (i, t) = (x as usize, x.fract());
    let (a, b, c, d) = (p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(3)]);
    0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
}
fn fetching(c: &Cue, l: &Cargo) -> Fetch {
    let b = c.beat;
    let idle = 6.0 + 34.0 * c.sway(0.0105, 0.05);
    let home = |deg: f32| { let p = on_rail(deg); Vec3::new(p.x, 78.0 + 1.5 * c.sway(0.12, 0.0), p.z).lerp(Vec3::new(RAIL.x, 78.0, RAIL.z), 0.34) };
    let s = carried(c);
    let trunk = s == Some(Seat::Torso);
    // (a trunk it has by the neck, and everything else by the middle)
    let far = if trunk { TRUNK + 12.6 } else { 9.6 };
    let hangs = Quat::from_rotation_y(0.10 * c.sway(0.23, 0.0)) * Quat::from_rotation_x(0.05 * c.sway(0.31, 0.2));
    let by = |part: Stood, open: f32| { let up = if trunk { part.1 * Vec3::Y } else { Vec3::Y }; Fetch { round: AT_WORK, part, wrist: part.0 + up * far, up, yaw: 0.0, open } };
    let free = |round: f32, wrist: Vec3| Fetch { round, part: (wrist - Vec3::Y * 9.6, Quat::IDENTITY), wrist, up: Vec3::Y, yaw: 0.0, open: 0.45 + 0.1 * c.sway(0.15, 0.0) };
    // where it waits, with nothing in it; and the way in there and out again, for its wrist: round behind the wall, and through the strips
    let waits = Vec3::new(30.0, 106.0, 0.0);
    let way = |k: f32, a: Vec3| along([a, Vec3::new(41.0, 97.0, 18.0), Vec3::new(54.0, 91.0, 32.0), COLD + Vec3::Y * far], k);
    let into = |k: f32| Fetch { open: 0.8, ..free(AT_WORK, way(ease(k), waits)) };
    let out = |k: f32| by((way(1.0 - ease(k), SHOWN + hangs * Vec3::Y * far) - hangs * Vec3::Y * far, hangs), 0.0);
    let grab = |k: f32| by((COLD, hangs), 0.8 * (1.0 - k));
    match b.what {
        IDLE => free(idle, home(idle)),
        LIFT => { let a = idle + (AT_WORK - idle) * c.from(0.1, 1.0); free(a, home(a).lerp(waits, c.from(0.3, 1.0))) }
        FETCH => if c.k < 0.38 { into(c.k / 0.38) } else if c.k < 0.46 { grab(c.from(0.38, 0.42)) } else { out((c.k - 0.46) / 0.54) },
        COMPARE => {
            // a little nearer; turned over; and back
            let yaw = 1.5 * (c.from(0.15, 0.9) * TAU).sin();
            Fetch { yaw, ..by((SHOWN + Vec3::new(-7.0, -4.0, -3.0) * c.over(0.0, 0.3, 0.7, 1.0), Quat::from_rotation_y(yaw) * hangs), 0.0) }
        }
        INTO | OFFER => {
            let s = s.unwrap_or(Seat::Torso);
            let to = placed((LIES, lean(LEAN)), l, s);
            let (t0, t1) = if b.what == INTO { (0.66, 0.74) } else { (0.74, 0.80) };
            let k = c.from(0.02, t0 - 0.04);
            // (a trunk from above. Everything else goes by in front of their eyes, and in from the outside. And the last of it with a push)
            let round = to.0 + if trunk { Vec3::new(20.0, 38.0, -18.0) } else { Vec3::new(s.side() * 6.0, 17.0, if s.arm() { -28.0 } else { -18.0 }) };
            let p = SHOWN.lerp(round, k).lerp(round.lerp(to.0, k), k) - lean(LEAN) * Vec3::Y * 1.2 * c.over(t0 - 0.14, t0 - 0.08, t0 - 0.05, t0);
            let f = by((p, hangs.slerp(to.1, k)), 0.9 * c.from(t0 + 0.01, t1));
            let gone = c.from(t1 - 0.01, 1.0);
            // (for what belongs on their other side the carriage goes round behind them, or it would have its elbow in their hair)
            let other = !trunk && s.side() < 0.0;
            let round = AT_WORK - if other { BEHIND * c.over(0.04, t0 - 0.10, t1 - 0.02, 1.10) } else { 0.0 };
            let over = if other { Vec3::new(0.0, 16.0, -14.0) } else { Vec3::new(0.0, 5.0, -4.0) };
            Fetch { round, wrist: f.wrist.lerp(waits, gone) + over * hump(gone), up: f.up.lerp(Vec3::Y, gone).normalize_or(Vec3::Y), ..f }
        }
        // it goes for the next one while the needles are still at the last
        SEW if s.is_some() => if c.k < 0.52 { into(c.from(0.04, 0.52)) } else if c.k < 0.62 { grab(c.from(0.52, 0.57)) } else { out(0.45 * (c.k - 0.62) / 0.38) },
        TRY if s.is_some() => out(0.45 + 0.55 * c.from(0.0, 0.75)),
        RISE | STEADY | PROUD => free(AT_WORK, waits.lerp(home(AT_WORK), if b.what == RISE { c.from(0.0, 0.6) } else { 1.0 })),
        GIVE => { let a = AT_WORK + (idle - AT_WORK) * c.from(0.2, 1.0); free(a, home(a)) }
        _ => free(AT_WORK, waits),
    }
}
/// What is in the claw just now, if anything is.
fn carried(c: &Cue) -> Option<Seat> {
    match c.beat.what { FETCH | COMPARE | INTO | OFFER | JOIN => seat(c.beat.arg), SEW | TRY => seat(c.beat.arg >> 3), _ => None }
}

/// So much higher it has them when they stand than when they lie: its fingers are longer than their legs.
const RAISED: f32 = 7.0;
/// The hand they lie in: as if it held somebody there, leaning back so far; how far the fingers are bent, and the thumb.
fn bed(c: &Cue, l: &Cargo) -> (Vec3, f32, f32, f32) {
    let empty = (Vec3::new(0.0, 61.0 + 1.2 * c.sway(0.07, 0.0), 15.0), 78.0 + 2.0 * c.sway(0.05, 0.2), 7.0 + 5.0 * c.sway(0.09, 0.0), 4.0 + 6.0 * c.sway(0.08, 0.4));
    let has = (LIES, LEAN, 9.0, 62.0);
    let ready = (LIES - lean(LEAN) * Vec3::new(0.0, 0.0, -4.0), LEAN + 6.0, 3.0, 0.0);
    type B = (Vec3, f32, f32, f32);
    let m = |a: B, b: B, k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k, a.3 + (b.3 - a.3) * k);
    let (n, q) = whom(c, l);
    let deg = 2.0 * q.x.atan2(q.w).to_degrees();
    let near = c.eye.map_or(0.0, |e| 1.0 - ((e - Vec3::new(0.0, 60.0, -30.0)).length() / 180.0).min(1.0));
    let aside = (STANDS + Vec3::new(0.0, RAISED + 1.0, 9.0), 7.0, 0.0, 0.0);
    match c.beat.what {
        // (when somebody comes near it beckons, with the last finger first)
        IDLE => (empty.0, empty.1, empty.2 + 10.0 * near, empty.3),
        LIFT | WATCH if !l.has(Seat::Torso) => m(empty, ready, if c.is(WATCH) { 1.0 } else { c.from(0.3, 1.0) }),
        LIFT => m(empty, ready, c.from(0.4, 1.0)),
        WATCH | FETCH | COMPARE if !l.has(Seat::Torso) => ready,
        DOWN => m(ready, has, c.from(0.62, 0.98)),
        INTO => m(ready, has, c.from(0.50, 0.92)),
        // (on the way it slides up behind them, or it would have its fingers in the floor)
        RISE => (n + q * Vec3::Y * RAISED * c.from(0.2, 0.8), deg, 9.0 + 4.0 * hump(c.k), 62.0),
        STEADY => (n + q * Vec3::Y * RAISED + Vec3::Z * 0.4, deg, 12.0 - 8.0 * c.from(0.5, 1.0), 62.0 - 40.0 * c.over(0.0, 0.08, 0.12, 0.2) - 30.0 * c.from(0.76, 1.0)),
        PROUD => m((STANDS + Vec3::Y * RAISED, 0.0, 4.0, 32.0), aside, c.from(0.0, 0.3)),
        GIVE => {
            let from = if c.beat.arg & SOUL != 0 { aside } else { (STANDS + Vec3::Y * RAISED, 0.0, 4.0, 32.0) };
            let away = (STANDS + Vec3::new(0.0, RAISED + 4.0, 16.0), 10.0, 0.0, 0.0);
            let a = m(from, away, c.from(0.0, 0.32));
            let k = c.from(0.40, 0.98);
            let p = m(a, empty, k);
            (p.0 + Vec3::new(0.0, 6.0, 4.0) * hump(k), p.1, p.2, p.3)
        }
        _ => has,
    }
}

/// One of the two that sew: where the point is, and which way it looks; and whether there is a thread from there to somewhere.
fn sewer(c: &Cue, l: &Cargo, i: usize) -> (Vec3, Vec3, Option<Vec3>) {
    let q = if i == 0 { -1.0f32 } else { 1.0 };
    let n = i as f32;
    // they are never quite still, those two: now and then the points touch, as if they were knitting
    let x = (c.t / 13.0 + 0.2).fract();
    let knit = ease(((x - 0.55) / 0.08).clamp(0.0, 1.0)) * (1.0 - ease(((x - 0.90) / 0.08).clamp(0.0, 1.0)));
    let rest = (Vec3::new(q * (22.0 + 1.2 * c.sway(0.07, 0.3 * n)), 66.0 + 1.6 * c.sway(0.09, 0.5 * n), -26.0), Vec3::new(-q * 0.42, -0.86, 0.20).normalize());
    let click = 0.5 + 0.5 * (c.t * 7.0 + PI * n).sin();
    let idle = (Vec3::new(q * (0.8 + 0.9 * click), 84.0 + 1.6 * (c.t * 7.0).cos() * q, -22.0), Vec3::new(-q * 0.80, 0.42, 0.10).normalize());
    let m = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k).normalize_or(Vec3::NEG_Y));
    let (at, r) = whom(c, l);
    let b = c.beat;
    // round a joint, half of it each: in, and through, and drawn tight, and on
    let stitch = |s: Seat, k: f32, pace: f32| -> ((Vec3, Vec3), Option<Vec3>) {
        let (o, way, wide) = if s == Seat::Head { (at + r * Vec3::NEG_Y * 0.6, Vec3::Y, 3.0) } else { (at + r * l.socket(s), lying(s), if s.arm() { 3.4 } else { 3.9 }) };
        let way = r * way;
        let side = (r * Vec3::X * q - way * way.dot(r * Vec3::X * q)).normalize_or(Vec3::X * q);
        let front = r * Vec3::NEG_Z;
        // (when it has bitten it off the needle comes away as it is)
        let p = (c.since().min(c.beat.secs * 0.76) * pace + 0.5 * n).fract();
        // (from the back of it, over the front, to the back: and the other one the other half)
        let a = PI * (0.10 + 0.80 * ((k * 5.0).floor() + ease((k * 5.0).fract())) / 5.0);
        let on = o + (side * a.sin() + front * a.cos() * if i == 0 { 1.0 } else { -0.35 }).normalize_or(side) * wide;
        let out = (on - o).normalize_or(side);
        // (down at the hip of somebody long it comes from above, or it would have its own shoulder in the way)
        let low = ((62.0 - o.y) / 12.0).clamp(0.0, 1.0);
        let from = (Vec3::new(q * 0.72, 0.25 + 1.1 * low, -0.62) + out * 0.5).normalize();
        let deep = -1.4 * hump((p / 0.36).min(1.0)) + 9.0 * hump(((p - 0.36) / 0.5).clamp(0.0, 1.0));
        ((on + from * (0.7 + deep) + way * 0.6 * (p * TAU).sin(), -from), Some(on))
    };
    let (go, thread): ((Vec3, Vec3), Option<Vec3>) = match b.what {
        IDLE => (m(rest, idle, knit), None),
        JOIN => {
            // they knot what comes up out of there, string by string
            let ((p, w), t) = stitch(Seat::Head, c.from(0.34, 0.72), 1.5);
            let on = c.over(0.18, 0.36, 0.66, 0.86);
            let g = m(rest, (p + r * Vec3::NEG_Y * 8.6 * (1.0 - c.from(0.44, 0.88)), w), on);
            (g, t.filter(|_| on > 0.98))
        }
        SEW => {
            let s = seat(b.arg).unwrap_or(Seat::ArmL);
            let ((p, w), t) = stitch(s, c.from(0.15, 0.76), 1.35);
            let on = c.over(0.0, 0.16, 0.82, 1.0);
            // (and at the end it bites it off, close)
            let tight = c.over(0.76, 0.79, 0.81, 0.84);
            (m(rest, (p + w * 2.0 * tight, w), on), t.filter(|_| on > 0.98 && c.k < 0.80))
        }
        TRY => {
            // the one on that side lifts it, by a finger, and takes the finger away; or knocks under the knee
            let s = seat(b.arg).unwrap_or(Seat::ArmL);
            if s == Seat::Head || (s.side() > 0.0) != (i == 1) {
                (rest, None)
            } else if s.arm() {
                let w = at + r * limb_at(c, l, s);
                let under = (w + r * Vec3::new(0.0, 0.4, 2.4), (r * Vec3::new(-q * 0.62, 0.1, -0.62)).normalize());
                (m(rest, (under.0 - under.1 * 5.0 * c.from(0.46, 0.52), under.1), c.over(0.02, 0.20, 0.50, 0.70)), None)
            } else {
                let knee = at + r * (l.socket(s) + lying(s) * l.leg * 0.50 + Vec3::NEG_Z * 3.0);
                let way = (r * Vec3::new(-q * 0.5, -0.2, 0.84)).normalize();
                let tap = 7.0 - 7.0 * (c.over(0.26, 0.32, 0.33, 0.40) + c.over(0.50, 0.56, 0.57, 0.64)) + 9.0 * c.from(0.33, 0.42) * (1.0 - c.from(0.44, 0.52));
                (m(rest, (knee - way * tap, way), c.over(0.0, 0.16, 0.70, 0.88)), None)
            }
        }
        SPARK => {
            let p = at + r * Vec3::new(q * (l.head[1] * 0.5 + 0.6), l.head[0] * 0.55, -0.5);
            let way = (r * Vec3::new(-q * 0.9, 0.0, 0.42)).normalize();
            (m(rest, (p - way * 3.4 * (1.0 - c.over(0.46, 0.52, 0.60, 0.68)), way), c.over(0.0, 0.30, 0.74, 1.0)), None)
        }
        HANDS => {
            let s = if i == 0 { Seat::ArmL } else { Seat::ArmR };
            if !l.has(s) { (rest, None) } else {
                // (whoever has arms as long as that is met half way, or it would be in its own)
                let met = if l.arm > 22.0 { Cue { k: c.k.clamp(0.46, 0.80), ..*c } } else { *c };
                let w = at + r * limb_at(&met, l, s);
                (m(rest, (w + r * Vec3::new(q * 1.0, -1.6, 1.2), (r * Vec3::new(-q * 0.55, 0.66, -0.1)).normalize()), c.over(0.03, 0.30, 0.80, 1.0)), None)
            }
        }
        PROUD => {
            // the one puts the collar straight, and the other takes something off the shoulder that was not there
            let mine = (b.arg & 1) as usize == i;
            let p = if mine { at + Vec3::new(q * 3.4, -1.6 + 0.5 * (c.t * 5.0).sin(), -l.half.z.min(6.0) + 1.0) } else { at + Vec3::new(q * (l.shoulder[0] + 1.0 + 1.6 * (c.t * 6.0).sin()), -0.8, 0.0) };
            let way = if mine { Vec3::new(-q * 0.62, -0.10, -0.55) } else { Vec3::new(-q * 0.52, -0.62, -0.45) }.normalize();
            let on = if mine { c.over(0.30, 0.42, 0.58, 0.68) } else { c.over(0.36, 0.46, 0.54, 0.64) };
            (m(rest, (p, way), on), None)
        }
        _ => (rest, None),
    };
    (go.0, go.1, thread)
}
/// Where a wrist or an ankle is while it is tried, from the end of their neck: it is lifted, let go of, and then it does something by itself.
fn limb_at(c: &Cue, l: &Cargo, s: Seat) -> Vec3 {
    let q = s.side();
    let root = l.socket(s);
    let long = if s.arm() { l.arm } else { l.leg };
    let lie = lying(s) * long * 0.96;
    let there = c.beat.arg & SOUL != 0;
    match c.beat.what {
        TRY if s.arm() => {
            let up = Vec3::new(q * 0.34, -0.12, -0.93).normalize() * long * 0.95;
            // (whoever is not there drops it; whoever is keeps it up, and looks what it can do)
            let falls = c.from(0.48, 0.58) * if there { 0.45 } else { 1.0 };
            let own = if there { c.over(0.58, 0.66, 0.82, 0.94) } else { 0.0 };
            let k = c.from(0.20, 0.44) * (1.0 - falls) * (1.0 - c.from(0.84, 0.99)) + 0.22 * own;
            root + lie.lerp(up, k) + Vec3::new(1.5 * (c.since() * 4.1).sin(), 1.2 * (c.since() * 5.3).cos(), 0.0) * own + Vec3::NEG_Z * 2.0 * hump(k)
        }
        TRY => {
            let up = Vec3::new(q * 0.12, -0.80, -0.56).normalize() * long * 0.94;
            let k = c.over(0.33, 0.40, 0.41, 0.50) + 0.7 * c.over(0.57, 0.63, 0.64, 0.74);
            root + lie.lerp(up, k * if there { 1.0 } else { 0.5 })
        }
        HANDS => {
            // up in front of their face, both of them; turned; and one of them is not the size of the other
            let to = Vec3::new(q * 5.4, -6.4 + 0.5 * c.sway(0.4, 0.2 * q), -13.4);
            root + (lie.lerp(to - root, c.from(0.28, 0.48) * (1.0 - c.from(0.80, 0.96))) + Vec3::NEG_Z * 4.0 * hump(c.from(0.28, 0.48)))
        }
        _ => root + lie,
    }
}

/// The eye, and what it is on.
fn looks(c: &Cue, l: &Cargo) -> (Vec3, Vec3) {
    let (at, r) = whom(c, l);
    let face = at + r * Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.45);
    let near = c.eye.unwrap_or(Vec3::new(70.0 * c.sway(0.027, 0.0), 52.0, -150.0));
    let rest = (Vec3::new(18.0 + 5.0 * c.sway(0.05, 0.0), 116.0 + 2.0 * c.sway(0.07, 0.4), -20.0), near);
    let work = (Vec3::new(23.0 + 1.5 * c.sway(0.10, 0.0), 114.0, -24.0), LIES + Vec3::new(0.0, -8.0, -6.0));
    // (when something is being shown it goes up out of the way, for everybody wants to see that)
    let high = Vec3::new(5.0 + 1.5 * c.sway(0.10, 0.0), 128.0, -24.0);
    let m = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k));
    let on = |s: Seat| (Vec3::new(20.0 + 3.0 * s.side(), 108.0 + 1.2 * c.sway(0.13, 0.0), -27.0), at + r * l.socket(if s == Seat::Head || s == Seat::Torso { Seat::ArmR } else { s }));
    match c.beat.what {
        IDLE => rest,
        LIFT => m(rest, (Vec3::new(22.0, 114.0, -24.0), face), c.from(0.2, 0.8)),
        // close to, and round it
        WATCH => { let k = c.k * TAU * 0.5 + (c.beat.arg & 1) as f32 * PI; m((Vec3::new(22.0, 114.0, -24.0), face), (Vec3::new(face.x + 25.0 + 3.0 * k.cos(), face.y + 4.0 + 4.0 * k.sin(), face.z - 15.0), face), c.over(0.0, 0.32, 0.72, 1.0)) }
        FETCH => m(work, (high, fetching(c, l).part.0), c.from(0.10, 0.56)),
        INTO => m((high, fetching(c, l).part.0), work, c.from(0.50, 1.0)),
        // from the one to the other, and back, and to the one
        COMPARE => m((high, fetching(c, l).part.0), (high, if l.has(Seat::Torso) { LIES + Vec3::new(0.0, -6.0, -4.0) } else { face }), c.over(0.18, 0.34, 0.48, 0.62)),
        OFFER => m((high, fetching(c, l).part.0), seat(c.beat.arg).map_or(work, on), c.from(0.3, 0.76)),
        SEW => {
            let s = seat(c.beat.arg).unwrap_or(Seat::ArmL);
            // (and now and then up at the face)
            let up = ease(((c.t * 0.5 + c.die(6) * 6.0).sin().powi(9) * 3.0).clamp(0.0, 1.0));
            m(on(s), (on(s).0, face), up)
        }
        TRY => { let s = seat(c.beat.arg).unwrap_or(Seat::ArmL); m(on(s), (on(s).0, if s == Seat::Head { face } else { at + r * limb_at(c, l, s) }), 0.8) }
        SPARK | HANDS => m(work, (Vec3::new(15.0, 108.0, -30.0), face), c.from(0.0, 0.3)),
        RISE => m(work, (Vec3::new(20.0, 114.0, -30.0), at + r * Vec3::new(0.0, -14.0, 0.0)), c.from(0.0, 0.5)),
        STEADY => (Vec3::new(20.0, 114.0, -30.0), at - Vec3::Y * 30.0 * c.from(0.0, 0.3) * (1.0 - c.from(0.6, 0.9))),
        PROUD => {
            // from their feet to their face; and then at whoever is there, whether they have seen it; and at them again
            let them = STANDS + Vec3::Y * (-34.0 + 40.0 * c.from(0.0, 0.34));
            let to = m((Vec3::new(20.0, 114.0, -30.0), them), (Vec3::new(14.0, 116.0, -28.0), near), c.over(0.60, 0.70, 0.86, 0.96));
            (to.0 + Vec3::new(0.0, 1.6 * c.over(0.70, 0.74, 0.78, 0.84), 0.0), to.1)
        }
        GIVE => m((Vec3::new(20.0, 114.0, -30.0), STANDS + Vec3::Y * 6.0), rest, c.from(0.6, 1.0)),
        _ => work,
    }
}

/// Something drawn as a thread ten texels long and upright, from there to there.
fn thread(j: &mut Joints, id: u8, drawn: Vec3, a: Vec3, b: Vec3, r: f32) {
    let d = b - a;
    j.slide(id, a - drawn).size(id, Vec3::new(r, (d.length() / 10.0).max(0.01), r));
    j.face(id, Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)), 1.0);
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = usual(&c.load.unwrap_or(Cargo { awake: false, ..Cargo::only_head() }));
    let what = c.beat.what;
    let busy = what != IDLE;
    j.size(PUMP, Vec3::new(1.0, 0.92 + 0.14 * c.sway(if busy { 0.33 } else { 0.10 }, 0.0), 1.0));

    // ---- the hand. The truck goes only as far as it has to
    let (n, deg, bend, thumb) = bed(c, &l);
    let q = lean(deg - 90.0);
    let wrist = n - q * Vec3::new(0.0, 5.0 + thick(&l), -3.0);
    let on = (wrist.z + 40.0).min(HEEL[0].z);
    j.slide(TRUCK, Vec3::Z * (on - HEEL[0].z));
    j.reach(PALM, wrist, Vec3::new(0.0, 0.25, 1.0));
    j.face(PALM[2], q, 1.0);
    for i in 0..4 {
        // (one after another, as fingers do)
        let w = 3.0 * c.sway(if busy { 0.05 } else { 0.11 }, i as f32 * 0.13);
        let own = if what == IDLE { bend * (0.7 + 0.9 * c.sway(0.12, 0.42 - i as f32 * 0.12).max(0.0)) } else { bend };
        j.turn(DIGIT[i], Vec3::X, own + w * 0.4).turn(NAIL[i], Vec3::X, own * 1.5 + w * 0.8);
    }
    j.turn(DIGIT[4], Vec3::Z, thumb + 2.0 * c.sway(0.09, 0.0)).turn(NAIL[4], Vec3::Z, thumb * 1.05);
    let (a, b) = (j.point(TRUCK, LUNGED[0]), j.point(PALM[0], LUNGED[1]));
    j.ram(LUNGE[0], LUNGE[1], (Vec3::from(LUNGED[1]) - Vec3::from(LUNGED[0])).normalize(), a, b);

    // ---- the stalk: a ring of lamps round whoever it is, and nobody in it when it waits
    let (at, r) = whom(c, &l);
    let free = (Vec3::new(-41.0 + 2.0 * c.sway(0.05, 0.0), 92.0 + 2.0 * c.sway(0.07, 0.3), -8.0), Quat::IDENTITY);
    let to = c.eye.unwrap_or(Vec3::new(-30.0 + 60.0 * c.sway(0.03, 0.2), 60.0, -140.0));
    let free = (free.0, both(Vec3::NEG_Z, Vec3::Y, (to - free.0).normalize_or(Vec3::NEG_Z), Vec3::Y));
    let mid = |s: Stood| (s.0 + s.1 * Vec3::new(0.0, l.head[0] * 0.5 + 0.3, 1.0), s.1);
    let body = l.has(Seat::Torso);
    let down = mid(whom(&Cue { beat: Beat { what: LIFT, ..c.beat }, k: 0.0, ..*c }, &l));
    // (round to the side of the head with the clamp, as soon as there is room there)
    let back = (Vec3::new(-14.0, 112.0, 14.0), lean(-14.0));
    let (ring, round, shut) = match what {
        IDLE => (free, 0.0, 0.0),
        LIFT if c.k < 0.40 => (mix((free.0 + Vec3::new(-6.0, 4.0, -10.0) * hump(c.from(0.0, 0.30)), free.1), down, c.from(0.0, 0.30)), 0.0, c.from(0.30, 0.40)),
        LIFT => (mid((at, r)), if body { 0.0 } else { c.from(0.60, 1.0) }, 1.0),
        WATCH | DOWN if body => (mid((at, r)), if what == DOWN { c.from(0.3, 0.9) } else { 0.0 }, 1.0 - if what == DOWN { c.from(0.90, 0.98) } else { 0.0 }),
        JOIN => (mid((at, r)), 1.0, 1.0 - c.from(0.92, 0.99)),
        WATCH | FETCH | INTO => (mid((at, r)), 1.0, if body { 0.0 } else { 1.0 }),
        COMPARE => (mid((at, r)), 1.0, if body { 0.0 } else { 1.0 }),
        RISE => (mix(mid((LIES, lean(LEAN))), back, c.from(0.0, 0.26)), 1.0, 0.0),
        STEADY | PROUD => (back, 1.0, 0.0),
        GIVE => (mix(back, free, c.from(0.1, 0.9)), 1.0 - c.from(0.2, 0.9), 0.0),
        _ => (mid((at, r)), 1.0, 0.0),
    };
    let turn = -PI * 0.5 * round;
    let grip = ring.1 * Quat::from_rotation_z(-turn);
    j.reach(STALK, ring.0 + grip * (ROOT[2] - RING), Vec3::new(-1.0, 0.1, 0.25));
    j.face(STALK[2], grip, 1.0);
    j.turn(HALO, Vec3::Z, turn.to_degrees());
    for (i, a) in PINNED.into_iter().enumerate() {
        let (s, o) = a.to_radians().sin_cos();
        // in as far as there is head: that is broader than it is high, or the other way round
        let far = 6.8 - ((l.head[1] * 0.5 * s).powi(2) + (l.head[0] * 0.5 * o).powi(2)).sqrt() + 0.5;
        j.slide(PIN[i], -Vec3::new(s, o, 0.0) * (far * shut - 2.6 * (1.0 - shut)));
    }

    // ---- the eye
    let (from, onto) = looks(c, &l);
    // (the higher it is the more it has its elbow out to the side: there is a ceiling)
    j.reach(LAMP, from, Vec3::new(0.7, 0.8 - 0.55 * ((from.y - 114.0) / 14.0).clamp(0.0, 1.0), 0.2));
    let way = (onto - j.pivot(LAMP[2])).normalize_or(Vec3::NEG_Y);
    j.face(LAMP[2], both(Vec3::NEG_Y, Vec3::NEG_Z, way, Vec3::new(0.12 * c.sway(0.06, 0.0) + 0.3 * c.voice, 0.5, -1.0)), 1.0);
    let blink = (c.now * 0.23 + c.die(3)).fract() > 0.972;
    let lid = if blink { 1.0 } else if matches!(what, SEW | WATCH) { 0.10 } else { 0.38 };
    for (i, q) in LR.into_iter().enumerate() {
        j.slide(IRIS[i], Vec3::Z * -q * 2.9 * lid);
    }

    // ---- the claw on the rail
    let g = fetching(c, &l);
    j.turn(CARRIAGE, Vec3::Y, g.round - PARKED);
    let far = ((AT_WORK - g.round) / BEHIND).clamp(0.0, 1.0) * if busy { 1.0 } else { 0.0 };
    j.reach(CLAW, g.wrist, Vec3::new(0.31 - 0.70 * far, 1.0, 0.19));
    j.face(CLAW[2], both(Vec3::NEG_Y, Vec3::X, -g.up, Quat::from_rotation_y(g.yaw) * Vec3::X), 1.0);
    for (i, id) in TALON.into_iter().enumerate() {
        let (n, q) = (i as f32 * TAU / 3.0 + 0.4).sin_cos();
        j.turn(id, Vec3::new(q, 0.0, -n), 34.0 * g.open - 4.0);
    }
    // what it goes through closes again after it: in, as it goes in, and out, as it comes out
    let through = (1.0 - ((g.wrist.z - 19.0) / 9.0).abs()).max(0.0) * (1.0 - ((g.wrist.x - 58.0) / 14.0).abs()).max(0.0);
    let inward = matches!(what, FETCH if c.k < 0.42) || matches!(what, SEW if c.k < 0.57);
    for (i, id) in STRIP.into_iter().enumerate() {
        let by = (1.0 - ((47.0 + i as f32 * 5.2 - g.wrist.x) / 11.0).abs()).max(0.0);
        j.turn(id, Vec3::X, through * by * if inward { 34.0 } else { -34.0 } + 1.4 * c.sway(0.31, i as f32 * 0.21));
    }

    // ---- the two that sew
    for (i, q) in LR.into_iter().enumerate() {
        let (tip, way, on) = sewer(c, &l, i);
        // (the wrist is behind it, and a little higher: what does the stitching is the last joint)
        let hand = way.lerp((way + Vec3::new(q * 0.25, 0.10, 0.0)).normalize(), 0.6).normalize();
        j.reach(SEWS[i], tip - hand * NEEDLED, Vec3::new(q, 0.35, -0.55));
        j.face(SEWS[i][2], both(Vec3::NEG_Y, Vec3::NEG_Z, hand, Vec3::new(0.0, 0.4, -1.0)), 1.0);
        j.aim(NEEDLE[i], Vec3::NEG_Y, tip, 1.0);
        let bite = if what == SEW { c.over(0.76, 0.79, 0.80, 0.83) } else { 0.0 };
        j.turn(JAWS[i], Vec3::X, -26.0 * (1.0 - bite) * if matches!(what, SEW | JOIN) { 1.0 } else { 0.3 });
        j.turn(REEL[i], Vec3::X, c.t * if on.is_some() { 260.0 } else { 0.0 } + 20.0 * c.sway(0.1, 0.0));
        let c0 = Vec3::new(q * SEWER[2].x, SEWER[2].y, SEWER[2].z);
        let eye = j.point(NEEDLE[i], (c0 - Vec3::Y * 12.0).into());
        thread(j, THREAD[i], c0 - Vec3::Y * NEEDLED, eye, on.unwrap_or(eye + Vec3::Y * 0.05), 1.0);
    }
    // what is left of that on them, until it has been drawn tight
    let o = KNOT;
    let (p, way, big) = match (what, seat(c.beat.arg)) {
        (SEW, Some(s)) => {
            let (from, way, big) = if s == Seat::Head { (Vec3::NEG_Y * 0.4, Vec3::NEG_Y, 0.8) } else { (l.socket(s) + lying(s) * 0.8, lying(s), if s.arm() { 0.95 } else { 1.05 }) };
            (at + r * from, r * way, big * c.from(0.10, 0.60) * (1.0 - c.from(0.78, 0.92)))
        }
        _ => (LIES - lean(LEAN) * Vec3::Y * 6.0, Vec3::NEG_Y, 0.0),
    };
    j.slide(SEAM, p - o).size(SEAM, Vec3::splat(big.max(0.01)));
    j.face(SEAM, Quat::from_rotation_arc(Vec3::NEG_Y, way), 1.0);

    // ---- five strings, out of the trunk and up into the head, one after another
    let root = |i: usize| LIES + lean(LEAN) * Vec3::new((i as f32 - 2.0) * 0.8, -0.6, if i % 2 == 0 { -0.8 } else { 0.8 });
    for (i, id) in CORD.into_iter().enumerate() {
        let drawn = o + Vec3::X * (i as f32 - 2.0) * 1.4;
        let a = root(i);
        let k = if what == JOIN { let t = 0.10 + 0.06 * [2, 0, 3, 1, 4][i] as f32; c.from(t, t + 0.12) * (1.0 - c.from(0.88, 0.90)) } else { 0.0 };
        // (they come up feeling about for it, and find it)
        let feel = Vec3::new((c.since() * 3.0 + i as f32).sin(), 0.0, (c.since() * 2.3 + i as f32 * 2.0).cos()) * 2.4 * (1.0 - k);
        let b = at + r * Vec3::new((i as f32 - 2.0) * 0.8, 0.6, if i % 2 == 0 { -0.8 } else { 0.8 });
        thread(j, id, drawn, a, a + (b + feel - a) * k + Vec3::Y * 0.02, if k > 0.01 { 1.0 } else { 0.05 });
    }

    // ---- and the step
    let out = match what { RISE => c.from(0.16, 0.60), STEADY | PROUD => 1.0, GIVE => 1.0 - c.from(0.62, 0.98), _ => 0.0 };
    j.slide(STEP, Vec3::Z * -23.0 * out);
    j.slide(TREAD, Vec3::Y * ((52.0 - l.long() - 7.6).clamp(-5.5, 24.0) * match what { RISE => c.from(0.5, 0.9), STEADY | PROUD => 1.0, GIVE => 1.0 - c.from(0.45, 0.70), _ => 0.0 }));
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = usual(&c.load?);
    match hand {
        0 => {
            if c.is(GIVE) && c.done() {
                return None;
            }
            let (at, r) = whom(c, &l);
            let mut h = Held::hung();
            let body = l.has(Seat::Torso);
            h.laid = match c.beat.what {
                _ if !body => 0.0,
                LIFT => 1.0 - c.from(0.44, 0.80),
                WATCH => 0.0,
                DOWN => c.from(0.55, 0.95),
                RISE => 1.0 - c.from(0.10, 0.70),
                STEADY | PROUD | GIVE => 0.0,
                _ => 1.0,
            };
            h.sway = if body { match c.beat.what { DOWN => [10.0 * hump(c.from(0.0, 0.5)), -8.0 * hump(c.from(0.05, 0.6))], LIFT => [0.0, 6.0 * c.over(0.6, 0.8, 0.86, 1.0)], _ => [0.0; 2] } } else { [0.0; 2] };
            h.shake = match c.beat.what { SPARK => c.over(0.50, 0.54, 0.60, 0.72), SEW => 0.10, OFFER => 0.3 * c.over(0.70, 0.74, 0.76, 0.84), _ => 0.0 };
            for (i, s) in Seat::LIMBS.into_iter().enumerate().filter(|x| l.has(x.1)) {
                let mine = match c.beat.what { TRY => seat(c.beat.arg) == Some(s) && (0.04..0.99).contains(&c.k), HANDS => s.arm() && (0.04..0.99).contains(&c.k), _ => false };
                if mine {
                    h.at[i] = Some(limb_at(c, &l, s));
                }
            }
            Some(Grip { at: place(at, r), held: h })
        }
        1 if c.has(1) => {
            let s = carried(c)?;
            if c.is(JOIN) {
                let (p, q) = placed((LIES, lean(LEAN)), &l, s);
                return Some(Grip::new(place(p, q)));
            }
            let g = fetching(c, &l);
            // (once it has let go of it, it lies where it was put)
            let (p, q) = if c.is(INTO) && c.k > 0.70 { placed((LIES, lean(LEAN)), &l, s) } else { g.part };
            Some(Grip::new(place(p, q)))
        }
        _ => None,
    }
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let l = usual(&c.load.unwrap_or(Cargo::only_head()));
    let eye = j.pivot(LAMP[2]);
    let (_, onto) = looks(c, &l);
    out.push(Fx { what: Stuff::Glow, at: eye + (onto - eye).normalize_or(Vec3::NEG_Y) * 9.0, way: Vec3::X * 120.0, much: 0.62, hue: 0xFFF4E0 });
    let ring = j.pivot(HALO);
    out.push(Fx { what: Stuff::Glow, at: ring - j.at(HALO).transform_vector3(Vec3::Z) * 9.0, way: Vec3::X * 60.0, much: if c.is(IDLE) { 0.25 } else { 0.5 }, hue: 0xFFF0D8 });
    // it is cold in there, and it comes out at the bottom
    let g = fetching(c, &l);
    let open = (1.0 - ((g.wrist.z - 16.0) / 20.0).abs()).max(0.0) * (g.wrist.x > 46.0) as u8 as f32;
    out.push(Fx { what: Stuff::Steam, at: Vec3::new(56.0, 12.0 + 26.0 * open, 20.0), way: Vec3::new(-12.0, -4.0, 14.0), much: 0.18 + 0.8 * open, hue: 0xC8DCE8 });
    if c.load.is_none() {
        return;
    }
    let (at, r) = whom(c, &l);
    match c.beat.what {
        SEW | JOIN => for i in 0..2 {
            let (tip, _, on) = sewer(c, &l, i);
            if on.is_some() && ((c.since() * 1.35 + 0.5 * i as f32).fract() - 0.30).abs() < 0.07 {
                out.push(Fx { what: Stuff::Sparks, at: tip, way: Vec3::new(if i == 0 { -8.0 } else { 8.0 }, 6.0, -14.0), much: 0.16, hue: 0xFFE0B0 });
            }
        },
        OFFER if c.k > 0.72 && c.k < 0.84 => {
            let k = 1.0 - (c.k - 0.72) / 0.12;
            let p = at + r * l.socket(seat(c.beat.arg).unwrap_or(Seat::ArmL));
            out.push(Fx { what: Stuff::Arc, at: p, way: r * Vec3::new(0.0, 4.0, -5.0), much: k, hue: 0x9AD0FF });
            out.push(Fx { what: Stuff::Glow, at: p + r * Vec3::NEG_Z * 4.0, way: Vec3::X * 70.0, much: 0.8 * k, hue: 0xA8D8FF });
        }
        SPARK if c.k > 0.50 && c.k < 0.70 => {
            let k = 1.0 - (c.k - 0.50) / 0.20;
            let side = |q: f32| at + r * Vec3::new(q * (l.head[1] * 0.5 + 0.4), l.head[0] * 0.55, -0.5);
            out.push(Fx { what: Stuff::Arc, at: side(-1.0), way: side(1.0) - side(-1.0) + r * Vec3::new(0.0, 3.0, -4.0), much: 1.4 * k, hue: 0xB0E0FF });
            out.push(Fx { what: Stuff::Glow, at: at + r * Vec3::new(0.0, 7.0, -8.0), way: Vec3::X * 130.0, much: 1.3 * k, hue: 0xA8D8FF });
        }
        RISE if c.k < 0.5 => for q in LR {
            out.push(Fx { what: Stuff::Steam, at: Vec3::new(q * 8.0, 14.0, 26.0), way: Vec3::new(q * 16.0, 6.0, 4.0), much: 0.7 * (1.0 - c.k * 2.0), hue: 0xE0E0E0 });
        },
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        LIFT => &[Heard(0.04, "servo", 0.4), Heard(0.34, "click", 0.4), Heard(0.40, "click", 0.4), Heard(0.46, "servo", 0.4)],
        WATCH => &[Heard(0.05, "servo", 0.3), Heard(0.40, "aperture", 0.4)],
        DOWN => &[Heard(0.05, "servo", 0.4), Heard(0.86, "thud", 0.4)],
        FETCH => &[Heard(0.03, "trolley", 0.5), Heard(0.30, "cloth", 0.4), Heard(0.40, "clamp", 0.5), Heard(0.50, "trolley", 0.5)],
        COMPARE => &[Heard(0.10, "servo", 0.3), Heard(0.40, "aperture", 0.3)],
        INTO => &[Heard(0.05, "servo", 0.4), Heard(0.70, "thud", 0.5)],
        JOIN => &[Heard(0.12, "wet_pull", 0.4), Heard(0.24, "wet_pull", 0.4), Heard(0.46, "ratchet", 0.4), Heard(0.88, "vertebra", 0.7), Heard(0.90, "clash", 0.4)],
        OFFER => &[Heard(0.05, "servo", 0.4), Heard(0.72, "thud", 0.6), Heard(0.74, "click", 0.7)],
        SEW => &[Heard(0.12, "needle", 0.6), Heard(0.30, "needle", 0.6), Heard(0.48, "needle", 0.6), Heard(0.64, "needle", 0.6), Heard(0.79, "snip", 0.5)],
        TRY => &[Heard(0.08, "tick", 0.3), Heard(0.33, "tick", 0.4), Heard(0.56, "servo", 0.3)],
        SPARK => &[Heard(0.30, "servo", 0.3), Heard(0.52, "arc_snap", 0.9), Heard(0.60, "gasp", 0.5)],
        HANDS => &[Heard(0.24, "servo", 0.3), Heard(0.80, "servo", 0.2)],
        RISE => &[Heard(0.02, "hydraulic", 0.7), Heard(0.16, "trolley", 0.4), Heard(0.90, "thud", 0.5)],
        STEADY => &[Heard(0.20, "bump", 0.4), Heard(0.30, "servo", 0.4)],
        PROUD => &[Heard(0.10, "servo", 0.2), Heard(0.44, "cloth", 0.4), Heard(0.70, "aperture", 0.4)],
        GIVE => &[Heard(0.04, "servo", 0.4), Heard(0.42, "hydraulic", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::STITCHER,
    draw: frame,
    calls: "the stitcher",
    says: "A head is put in, and somebody comes out on their own feet. What is between the two it takes from what there is.",
    ways: &[
        Way { calls: "put together", says: "A trunk, two arms and two legs, or whatever of that is missing. Each of them is sewn on, and tried.", plan: together },
        Way { calls: "from what there is", says: "The same, and nothing has to match. There are more left arms in stock than right ones.", plan: of_what_there_is },
        Way { calls: "sew up", says: "For whoever is whole and has come a little apart. Every seam once more.", plan: sewing },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("hum_coil", 0.3)),
    places: 0,
    ports: &[Port { at: [-66.0, 28.0, -40.0], way: [1.0, 0.0, 0.0] }, Port { at: [0.0, 52.0, -66.0], way: [0.0, 0.0, -1.0] }],
    solid: &[[-56.0, 0.0, -54.0, 80.0, 3.6, 54.0], [-78.0, 0.0, -12.0, -56.0, 3.6, 54.0], [41.0, 0.0, -28.0, 80.0, 126.0, 20.0], [-15.0, 0.0, -10.0, 15.0, 66.0, 40.0], [-40.0, 0.0, -28.0, -28.0, 50.0, -16.0], [28.0, 0.0, -28.0, 41.0, 50.0, -16.0], [-60.0, 0.0, 0.0, -40.0, 14.0, 20.0], [-40.0, 0.0, 16.0, -16.0, 42.0, 32.0]],
}];
