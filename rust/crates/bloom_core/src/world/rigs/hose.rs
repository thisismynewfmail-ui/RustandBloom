//! Where they are washed.
//!
//! The rail goes in at one side of it and out at the other. In between stands a mouth, lying on its side: long ribs hang from the roof of it and short
//! ones stand along the floor, and when somebody hangs between them they come together, one after another, and fit. Behind is a wall of white tiles.
//! There are two bottle brushes as long as a leg, a ring of nozzles, a pair of lungs that has been hung up under the roof to blow them dry, and a hand
//! in a rubber glove.
//!
//! It has no eye. It is the only thing in the place that has none, and it does not need one: it feels for the face, with two fingers, from the brow
//! down, as the blind do; and when it has found the chin it holds it, not hard, because the next thing is the eyes, and one is not to move for that.
//!
//! What comes off them goes down a gutter and through a sieve. Somebody is meant to empty the sieve.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const FEEL: u8 = 1;
const SHUT: u8 = 2;
const WET: u8 = 3;
const SCRUB: u8 = 4;
const SOLES: u8 = 5;
const FACE: u8 = 6;
const EYES: u8 = 7;
const MOUTH: u8 = 8;
const HALT: u8 = 9;
const BOIL: u8 = 10;
const RINSE: u8 = 11;
const BLOW: u8 = 12;
const AGAIN: u8 = 13;
const SMOOTH: u8 = 14;
const OPEN: u8 = 15;

// ---- the joints
/// The ribs that hang, and the ones that stand between them.
const UPPER: [u8; 6] = [1, 2, 3, 4, 5, 6];
const LOWER: [u8; 7] = [7, 8, 9, 10, 11, 12, 13];
const SHAFT: [u8; 2] = [14, 15];
const LUNG: [u8; 2] = [16, 17];
const LIFT: u8 = 18;
const HALF: [u8; 2] = [19, 20];
/// The two with the bottle brushes: what goes up and down the wall, shoulder, elbow, wrist, and the brush.
const CAR: [u8; 2] = [21, 31];
const ARM: [[u8; 3]; 2] = [[22, 23, 24], [32, 33, 34]];
const BRUSH: [u8; 2] = [25, 35];
const HAND: [u8; 3] = [40, 41, 42];
const FINGER: [[u8; 2]; 2] = [[43, 44], [45, 46]];
const SMALL: [u8; 3] = [50, 51, 52];
const NAIL: u8 = 53;
/// The hose that follows the ring about.
const HOSE: [u8; 3] = [26, 27, 28];
const WATER: u8 = 60;
const HEART: [u8; 2] = [61, 62];
const NEEDLE: u8 = 63;
const RAKE: u8 = 65;
const WHEEL: u8 = 66;

/// Where the ribs begin: in the roof, and along the edge of the trough.
const ROOF: [f32; 2] = [140.0, -21.0];
const FOOT: [f32; 2] = [9.0, -38.0];
const RIBS: [f32; 6] = [-30.0, -18.0, -6.0, 6.0, 18.0, 30.0];
const STUBS: [f32; 7] = [-36.0, -24.0, -12.0, 0.0, 12.0, 24.0, 36.0];
/// How far out the ring is, to the sides and to the front; and how high it is drawn.
const RING: [f32; 2] = [21.0, 17.0];
const LOW: f32 = 34.0;
/// How far out it has a wrist, in the crook there is for that; and how far from the wrist of a brush the middle of the brush is.
const CROOK: f32 = 14.9;
const REACH: f32 = 20.0;
/// The shape of half of it: how far out and how far back it is, so far round (0 at the back .. 1 in front), at that share of its width.
fn round(a: f32, r: f32) -> [f32; 2] {
    let (s, c) = (a * PI).sin_cos();
    [2.0 * (1.0 - a) + s * (RING[0] - 1.0) * r, 3.5 + c * (RING[1] + 3.5) * r]
}
/// Where on each half of it there is a nozzle: 0 at the back .. 1 in front.
const NOZZLE: [f32; 5] = [0.12, 0.28, 0.42, 0.72, 0.90];

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let old = |i: i64| 0.68 + 0.30 * s.h(700 + i);
    let brass = if s.tier == 0 { ("rust_plate", W) } else { ("brass", OILED) };
    let pipe = if s.tier == 0 { ("rust_heavy", W) } else { ("copper", hx(0xC8B0A0)) };
    // (a public bath, as one remembers it: white above, and green as high as a shoulder)
    let (white, green) = if k.kuro { (hx(0x98A0B4), hx(0x4C5468)) } else { (W, hx(0xA2BCA6)) };
    // ---- a trough the length of it, tiled, with a grating down the middle, and under that what has run off everybody
    m.b(0.0, 0.0, 0.0, 106.0, 1.0, 104.0, "steel_dark");
    m.t(0.0, 1.0, 0.0, 104.0, 0.4, 28.0, "asphalt", hx(0x302C2C));
    m.joint(WATER, [0.0, 1.4, 0.0], |m| m.t(0.0, 1.4, 0.0, 104.0, 0.3, 27.0, "water", hx(0x3A4048)));
    m.b(0.0, 2.2, 0.0, 104.0, 0.4, 26.0, "bio_grate");
    for (n, q) in LR.into_iter().enumerate() {
        for i in 0..6 {
            m.t(-43.3 + i as f32 * 17.3, 1.0, q * 25.0, 17.3, 1.7, 24.0, "wash_tile", white.scale(0.74 * old(i + 10 * n as i64)));
        }
        m.b(0.0, 1.0, q * 13.4, 104.0, 2.0, 1.2, k.joint);
    }
    // the edge of it: glazed bricks, and not all of them are the ones that were there first. Along the outside a gutter, that runs to a sieve
    for i in 0..10 {
        let x = -46.8 + i as f32 * 10.4;
        let h = 6.4 + 1.1 * s.h(720 + i as i64);
        m.r(x, 2.6 + h * 0.5, -41.8, 10.1, h, 5.0, [0.0, 1.6 * (s.h(740 + i as i64) - 0.5), 0.0], if i == 6 { "red_brick" } else { "wash_tile" }, green.scale(old(40 + i as i64)));
        if i != 6 {
            m.t(x, 0.0, -51.6, 10.2, 7.6, 2.6, if i == 2 { "red_brick" } else { "wash_tile" }, green.scale(0.86 * old(60 + i as i64)));
            m.b(x, 7.4, -51.6, 10.4, 0.9, 3.4, k.joint);
        }
    }
    m.b(0.0, 1.0, -47.4, 104.0, 3.6, 6.4, "steel_dark");
    m.t(0.0, 4.6, -47.4, 104.0, 0.4, 5.8, "asphalt", hx(0x302C2C));
    // (from both ends of it, to the sieve)
    for (from, by, n) in [(-49.0f32, 14.0f32, 4), (49.0, -14.0, 2)] {
        m.quick(Motion::Run { by: Vec3::X * by, every: 4.6 }, [from, 5.0, -47.4], |m| {
            for i in 0..n {
                let x = from + by * i as f32;
                m.t(x, 5.0, -47.4, 7.4, 0.25, 4.8, "water", hx(0x5A6068));
                m.t(x + by * 0.42, 5.0, -48.4, 3.0, 0.25, 1.6, "water", hx(0x787E86));
            }
        });
    }
    // ---- the wall behind: a shell of tiles that leans over whoever is there, and on the back of it iron
    const SHELL: [[f32; 2]; 7] = [[2.6, 36.0], [22.0, 43.0], [43.0, 45.0], [62.0, 45.5], [94.0, 43.0], [122.0, 33.0], [139.0, 20.0]];
    let mut far = 0.0;
    for (j, w) in SHELL.windows(2).enumerate() {
        let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        for i in 0..6 {
            let (x0, x1) = (-44.0 + i as f32 * 14.667, -44.0 + (i + 1) as f32 * 14.667);
            let c = if j < 3 { green } else { white }.scale(old(100 + (j * 6 + i) as i64) * (0.80 + 0.05 * j as f32));
            sheet(m, [[x1, w[1][0], w[1][1]], [x1, w[0][0], w[0][1]], [x0, w[0][0], w[0][1]], [x0, w[1][0], w[1][1]]], [i as f32 * 14.667, far], "wash_tile", c);
            sheet(m, [[x0, w[1][0], w[1][1] + 1.6], [x0, w[0][0], w[0][1] + 1.6], [x1, w[0][0], w[0][1] + 1.6], [x1, w[1][0], w[1][1] + 1.6]], [i as f32 * 14.667, far], k.plate, k.coat.scale(0.9));
        }
        far += l;
    }
    for q in LR {
        m.horn(&SHELL.map(|[y, z]| [q * 44.0, y, z + 0.8]), &[1.5], 5, k.joint, W);
    }
    m.horn(&[[-44.0, 62.6, 45.0], [44.0, 62.6, 45.0]], &[1.0], 5, "steel_dark", W);
    // it has been wet for as long as it has stood there
    for (i, (x, y, w)) in [(-33.0f32, 118.0f32, 5.0f32), (-25.0, 92.0, 3.0), (-15.0, 128.0, 4.0), (13.0, 116.0, 3.4), (23.0, 124.0, 6.0), (31.0, 88.0, 3.0), (38.0, 108.0, 4.0)].into_iter().enumerate() {
        let at = |y: f32| { let j = SHELL.iter().rposition(|p| p[0] <= y).unwrap_or(0).min(5); let (a, b) = (SHELL[j], SHELL[j + 1]); a[1] + (b[1] - a[1]) * ((y - a[0]) / (b[0] - a[0])) - 0.25 };
        let stops: Vec<f32> = [y, 122.0, 94.0, 62.0, 43.0, 22.0].into_iter().filter(|v| *v <= y).collect();
        for (n, v) in stops.windows(2).take(2 + i % 3).enumerate() {
            let (a, b) = (w * (0.5 - 0.09 * n as f32), w * (0.5 - 0.09 * (n + 1) as f32));
            m.film([[x + a, v[0], at(v[0])], [x + b, v[1], at(v[1])], [x - b, v[1], at(v[1])], [x - a, v[0], at(v[0])]], "water", hx(0x4A3020));
        }
    }
    // ---- the back of it: ribs, for it is heavy; the copper where the water is made hot; and a pump, for which there is no better shape
    for x in [-36.0f32, -13.0, 13.0, 36.0] {
        m.horn(&[[x, 2.0, 42.0], [x, 22.0, 47.6], [x, 62.0, 50.4], [x, 94.0, 47.8], [x, 122.0, 37.8], [x, 141.0, 22.0]], &[3.6, 3.0, 2.8, 2.8, 2.6, 2.4], 6, k.bone, k.tint.scale(0.92));
    }
    m.lathe([-40.0, 126.0, 46.0], [1.0, 0.0, 0.0], &[[0.0, -3.0], [5.6, -2.0], [9.4, 2.0], [9.8, 8.0], [9.8, 50.0], [9.4, 56.0], [5.6, 60.0], [0.0, 61.0]], 12, pipe.0, pipe.1.scale(0.86));
    for x in [-30.0f32, -12.0, 8.0] {
        m.lathe([x, 126.0, 46.0], [1.0, 0.0, 0.0], &[[10.3, -1.1], [10.3, 1.1]], 12, k.joint, W);
        m.horn(&[[x, 114.0, 42.0], [x, 119.0, 52.0], [x, 126.0, 56.4]], &[1.3], 5, k.joint, W);
    }
    for i in 0..6 {
        let x = -31.0 + i as f32 * 8.0;
        m.horn(&[[x, 110.0, 47.0], [x, 113.0, 47.0]], &[1.0, 1.6], 6, "steel_dark", W);
        if on {
            m.glow(x, 113.2, 47.0, 1.3, 2.2, 1.3, "lamp_white", hx(0x5AA8FF));
        }
    }
    m.horn(&[[-36.0, 109.6, 47.0], [14.0, 109.6, 47.0]], &[1.1], 6, "steel_dark", W);
    m.horn(&[[-20.0, 134.0, 46.0], [-20.0, 143.0, 44.0]], &[1.8, 1.4], 7, brass.0, brass.1);
    // up out of the one chamber, over, and into the boiler; down out of it into the wall; and out of the trough into the other
    m.gut(&[[-3.4, 62.0, 51.0], [-4.0, 74.0, 52.4], [1.0, 81.0, 53.0], [6.0, 76.0, 52.6], [7.4, 88.0, 51.6], [5.0, 106.0, 49.0], [2.0, 119.0, 50.0]], 2.4, pipe.0, pipe.1);
    m.gut(&[[18.0, 126.0, 46.0], [26.0, 121.0, 47.6], [25.4, 102.0, 50.0], [24.0, 84.0, 50.4], [24.0, 72.0, 47.0]], 2.0, pipe.0, pipe.1);
    m.gut(&[[4.6, 42.0, 51.6], [7.0, 30.0, 52.0], [3.0, 16.0, 51.4], [-2.0, 6.0, 48.0], [-2.0, 2.0, 42.0]], 2.2, k.hose, hx(0x70727C));
    m.gut(&[[-7.0, 48.0, 52.0], [-14.0, 40.0, 54.6], [-24.0, 22.0, 51.0], [-25.0, 4.0, 46.0]], 1.5, "bio_conduit", W);
    m.gut(&[[9.0, 53.0, 52.0], [16.0, 60.0, 54.6], [25.0, 52.0, 51.4], [31.0, 26.0, 50.4], [30.0, 4.0, 45.0]], 1.3, "cable_red", W);
    for (y, b) in [(41.0f32, 3.0f32), (60.0, -2.0)] {
        m.horn(&[[-13.0, y + b, 49.0], [-9.0, y, 55.4], [0.0, y - 1.0, 57.0], [9.0, y, 55.4], [13.0, y + b, 49.0]], &[1.0], 5, k.joint, W);
    }
    for (i, (x, y, r, c)) in [(-2.8f32, 53.0f32, 7.0f32, 0xB4685C), (4.4, 47.0, 5.8, 0x985650)].into_iter().enumerate() {
        m.joint(HEART[i], [x, y, 50.4], |m| {
            m.horn(&[[x - 0.4, y + r * 1.3, 50.4], [x, y + r * 0.72, 50.4], [x, y - r * 0.1, 50.8], [x + 0.8, y - r * 0.9, 50.4], [x + 1.6, y - r * 1.4, 50.2]], &[r * 0.36, r * 0.84, r * 0.95, r * 0.62, r * 0.18], 8, "leather", hx(c));
            m.lathe([x, y + r * 0.1, 50.6], [0.1, 1.0, 0.0], &[[r * 0.99, -0.7], [r * 0.99, 0.7]], 8, brass.0, brass.1);
        });
    }
    // ---- what holds all of it up: a hoop at each end, that they are carried in through and out through; and inside each of them a lip
    for (n, q) in LR.into_iter().enumerate() {
        let x = q * 47.0;
        let half = [[4.0, 43.0], [22.0, 49.6], [52.0, 53.0], [84.0, 52.0], [112.0, 45.0], [135.0, 30.5], [148.6, 15.0]];
        let mut pts: Vec<[f32; 3]> = half.iter().map(|[y, z]| [x, *y, -z]).collect();
        pts.push([x, 151.0, 0.0]);
        pts.extend(half.iter().rev().map(|[y, z]| [x, *y, *z]));
        m.horn(&pts, &[4.4, 3.4, 3.0, 3.1, 2.9, 2.8, 2.6, 3.0, 2.6, 2.8, 2.9, 3.1, 3.0, 3.4, 4.4], 7, k.bone, k.tint);
        for z in LR {
            let lip = [[10.0, 38.0], [24.0, 43.8], [52.0, 46.8], [83.0, 46.0], [109.0, 39.8], [129.0, 26.0], [138.6, 17.6]];
            m.horn(&lip.map(|[y, d]| [x - q * 0.6, y, z * d]), &[2.6, 3.0, 2.8, 3.0, 2.8, 2.8, 1.2], 7, k.hose, hx(0x70727C));
            // (it has scales on its back, where people walk past with trolleys)
            for (i, w) in half.windows(2).enumerate().skip(1).take(5) {
                let (a, b) = ([w[0][0] + 2.0 + 0.4 * i as f32, w[0][1] + 2.3], [w[1][0] + 5.0, w[1][1] + 2.9 - 0.4 * i as f32]);
                m.taper([x, a[0], z * a[1]], [x, b[0], z * b[1]], [7.2, 2.2], [6.4, 1.4], 0.0, k.plate, k.coat.scale(1.0 - 0.06 * (i % 2) as f32));
            }
            m.taper([x, 0.0, z * 42.0], [x, 11.0, z * 45.0], [14.0, 15.0], [9.0, 11.0], 0.0, k.plate, k.coat);
            m.bolts([x - 4.0, 5.0, z * 50.2], [x + 4.0, 5.0, z * 50.2], 2, 1.8, [0.0, 0.3, z]);
            for [y, a, b] in [[38.0f32, 53.4, 43.0], [68.0, 55.0, 44.4], [98.0, 50.6, 41.4], [123.0, 39.6, 29.4]] {
                let lean = (y - 60.0) * 0.12;
                m.taper([x, y + lean * 0.5, z * a], [x, y - lean, z * b], [4.0, 5.4], [5.2, 3.4], 0.0, k.joint, W);
            }
            // what hangs from it, as from the jaw of a whale: whatever is on somebody when they come in, some of it stays here
            m.quick(Motion::Swing { axis: Vec3::new(1.0, 0.0, 0.3), by: 2.4, every: 5.0 + n as f32 + z }, [x, 134.0, z * 28.0], |m| {
                for i in 0..10 {
                    let t = i as f32 / 9.0;
                    let (y, zz) = (138.0 - 30.0 * t * t - 6.0 * t, z * (18.4 + 20.0 * t));
                    let l = 13.0 + 13.0 * s.h(760 + i + 20 * n as i64 + 9 * (z > 0.0) as i64) - 3.0 * t;
                    m.film([[x + 0.4, y, zz - 1.4], [x + 0.4, y - l, zz - 0.4], [x - 0.4, y - l * 0.96, zz + 0.4], [x - 0.4, y, zz + 1.4]], "cable_black", hx(0xB8B0A0));
                }
            });
        }
    }
    // ---- the beam the ribs hang on, the one they stand on, and what turns those: a shaft of cams, so that they come one after another
    for (i, [y, z]) in [ROOF, FOOT].into_iter().enumerate() {
        m.horn(&[[-48.0, y, z], [48.0, y, z]], &[2.3], 8, k.joint, W);
        let (cy, cz) = if i == 0 { (y + 6.6, z - 4.6) } else { (y - 4.6, z + 3.0) };
        m.joint(SHAFT[i], [0.0, cy, cz], |m| {
            m.horn(&[[-50.0, cy, cz], [51.0, cy, cz]], &[1.1], 6, "brushed", W);
            // (the lower one has its cams inside)
            for (j, x) in RIBS.into_iter().enumerate().filter(|_| i == 0) {
                let (a, b) = (j as f32 * 0.42).sin_cos();
                m.round([x - 1.3, cy + b * 1.1, cz + a * 1.1], [x + 1.3, cy + b * 1.1, cz + a * 1.1], 2.8, 2.8, 8, brass.0, brass.1);
            }
            m.cog([50.4, cy, cz], [1.0, 0.0, 0.0], 4.0, 1.6, 9, brass.0, brass.1);
        });
    }
    m.chain([50.4, 142.0, -26.4], [50.4, 9.0, -34.2], 2.0, OILED);
    // over that a brow, of plates that lap
    for x in [-44.5f32, -24.0, 0.0, 24.0, 44.5] {
        m.taper([x, 139.0, -20.0], [x, 150.4, -25.4], [3.4, 5.6], [2.6, 4.0], 0.0, k.plate, k.coat);
    }
    for i in 0..5 {
        let x = -38.4 + i as f32 * 19.2;
        let c = k.coat.scale(0.96 - 0.07 * (i % 2) as f32);
        m.r(x, 151.0 + 0.4 * (i % 2) as f32, -24.6, 20.6, 1.2, 9.6, [-14.0, 0.0, 1.4], k.plate, c);
        m.r(x, 149.0 + 0.4 * (i % 2) as f32, -31.0, 20.2, 1.1, 6.0, [-50.0, 0.0, 1.4], k.plate, c.scale(0.9));
    }
    // ---- the ribs that hang
    for (i, id) in UPPER.into_iter().enumerate() {
        let x = RIBS[i];
        m.joint(id, [x, ROOF[0], ROOF[1]], |m| {
            m.horn(&[[x - 2.6, ROOF[0], ROOF[1]], [x + 2.6, ROOF[0], ROOF[1]]], &[3.7], 8, k.plate, k.coat);
            blade(m, x, &[[142.0, -19.0], [138.0, -32.0], [126.5, -41.4], [110.0, -46.0], [93.0, -45.4], [77.0, -41.0]], &[1.9, 1.9, 1.7, 1.5, 1.4, 1.3], &[2.6, 3.4, 3.3, 3.0, 2.7, 2.2], k.bone, k.tint.scale(1.0 - 0.08 * s.h(800 + i as i64)));
            // a claw in the end of it, a sinew down the back, and rubber where it might touch somebody
            m.horn(&[[x, 81.0, -42.6], [x, 75.0, -40.0]], &[2.3, 2.1], 7, k.joint, W);
            blade(m, x, &[[77.0, -41.0], [68.0, -36.8], [60.5, -30.4], [57.0, -25.0]], &[1.3, 1.1, 0.7, 0.1], &[1.9, 1.7, 1.1, 0.15], "brushed", hx(0xA8A6A2));
            m.horn(&[[x, 145.0, -24.0], [x, 140.0, -36.0], [x, 127.0, -45.4], [x, 109.4, -49.6], [x, 94.0, -48.2]], &[0.7, 0.8, 0.8, 0.7, 0.4], 4, "cable_black", W);
            m.taper([x, 110.0, -42.6], [x, 84.0, -40.4], [1.6, 1.8], [1.5, 1.4], 0.0, "rubber", RUB);
        });
    }
    for (i, id) in LOWER.into_iter().enumerate() {
        let x = STUBS[i];
        m.joint(id, [x, FOOT[0], FOOT[1]], |m| {
            m.horn(&[[x - 2.4, FOOT[0], FOOT[1]], [x + 2.4, FOOT[0], FOOT[1]]], &[3.3], 8, k.plate, k.coat);
            blade(m, x, &[[7.0, -36.0], [16.0, -43.6], [29.0, -46.8], [42.0, -46.0], [53.0, -42.0]], &[1.8, 1.9, 1.7, 1.5, 1.3], &[2.4, 3.2, 3.0, 2.6, 2.1], k.bone, k.tint.scale(0.94 - 0.08 * s.h(810 + i as i64)));
            m.horn(&[[x, 50.0, -43.2], [x, 55.0, -41.0]], &[2.3, 2.1], 7, k.joint, W);
            blade(m, x, &[[53.0, -42.0], [60.0, -37.4], [65.0, -31.0], [66.6, -26.6]], &[1.2, 1.0, 0.6, 0.1], &[1.8, 1.5, 0.9, 0.15], "brushed", hx(0xA8A6A2));
        });
    }
    // ---- the lungs, under the roof, one to each side of the gullet. There is a lamp in each, so that one sees whether they are sound
    for (i, q) in LR.into_iter().enumerate() {
        let x = q * 19.0;
        m.joint(LUNG[i], [x, 139.0, -26.4], |m| {
            // (and in there a tree, upside down)
            m.horn(&[[x - q * 6.0, 139.0, -26.4], [x, 129.0, -26.4], [x + q * 3.0, 115.0, -27.0]], &[1.7, 1.3, 0.5], 5, "cable_red", W);
            for (a, b, c) in [(128.0f32, 8.0f32, -30.0f32), (124.0, -6.0, -22.6), (120.0, 8.0, -23.6), (122.0, -5.0, -31.0), (116.0, -4.0, -25.0)] {
                m.horn(&[[x + q * 0.8, a + 3.0, -26.4], [x + q * b, a - 5.0, c]], &[0.8, 0.2], 4, "cable_red", W);
            }
            if on {
                m.glow(x + q * 1.0, 130.0, -26.4, 1.8, 2.6, 1.8, "lamp_warm", hx(0xFFB070));
            }
            m.horn(&[[x - q * 3.0, 139.6, -26.4], [x, 135.0, -26.0], [x + q * 2.0, 126.0, -26.8], [x + q * 2.0, 115.0, -27.0], [x - q * 1.0, 106.0, -26.4]], &[2.8, 7.4, 10.4, 10.8, 4.8], 9, "ice", hx(0xE8A080));
            for (y, r) in [(131.5, 9.6), (120.5, 11.2), (110.5, 8.6)] {
                m.lathe([x + q * 1.6, y, -26.8], [0.0, 1.0, 0.0], &[[r, -0.7], [r, 0.7]], 10, "leather", hx(0x7A6050));
            }
            // where it comes out: two horns that look down at whoever is there
            for (d, z) in [(-7.0f32, -21.4f32), (5.0, -22.4)] {
                m.horn(&[[x + q * (d + 3.0), 107.0, -26.0], [x + q * d, 102.0, -24.0], [x + q * d * 0.9, 100.0, z - 0.8], [x + q * d * 0.8, 98.4, z]], &[1.6, 1.3, 2.0, 3.6], 8, brass.0, brass.1);
            }
        });
        m.gut(&[[x - q * 6.0, 138.6, -26.4], [q * 9.0, 146.0, -25.0], [q * 3.0, 149.0, -18.0], [q * 2.4, 150.5, 0.0], [q * 3.4, 148.5, 20.0], [q * 8.0, 140.0, 34.0], [q * 9.0, 134.0, 40.0]], 1.9, k.hose, RUB);
    }
    // ---- up the middle of the wall: a spine, two rods, and what goes up and down on them with the ring
    m.spine([0.0, 24.0, 42.6], [0.0, 126.0, 35.0], 12, 5.4, [0.0, 0.0, -1.0], -3.0, k.bone, k.tint);
    for q in LR {
        m.horn(&[[q * 6.4, 5.0, 35.0], [q * 6.4, 130.0, 33.0]], &[0.9], 6, "brushed", W);
        for y in [8.0, 66.0, 126.0] {
            m.horn(&[[q * 6.4, y, 34.6 - 0.016 * y], [q * 9.0, y, 41.0]], &[1.0, 1.4], 5, k.joint, W);
        }
    }
    let (a, b, c) = ([24.0, 72.0, 43.0], [33.0, 47.2, 36.2], [9.0, 35.0, 34.0]);
    m.round([24.0, 72.0, 46.0], [24.0, 72.0, 42.0], 3.6, 3.0, 8, brass.0, brass.1);
    m.joint(HOSE[0], a, |m| {
        m.horn(&[a, [26.0, 66.0, 39.4], [31.0, 55.0, 37.0], b], &[1.7], 6, k.hose, hx(0x70727C));
        m.joint(HOSE[1], b, |m| {
            m.horn(&[[b[0], b[1] + 1.4, b[2]], [b[0] - 1.0, b[1] - 1.8, b[2]]], &[2.1], 7, brass.0, brass.1);
            m.horn(&[b, [30.0, 39.6, 35.0], [19.0, 35.0, 34.0], c], &[1.7], 6, k.hose, hx(0x70727C));
            m.joint(HOSE[2], c, |m| m.horn(&[[c[0] + 1.6, c[1], c[2]], [c[0] - 2.4, c[1], c[2]]], &[2.2, 1.9], 7, brass.0, brass.1));
        });
    });
    m.joint(LIFT, [0.0, LOW, 30.0], |m| {
        m.taper([0.0, LOW - 5.0, 31.4], [0.0, LOW + 5.0, 31.4], [17.0, 5.0], [14.0, 4.4], 0.0, k.plate, k.coat);
        for q in LR {
            m.round([q * 6.4, LOW - 6.4, 34.4], [q * 6.4, LOW + 6.4, 34.4], 2.2, 2.2, 7, k.joint, W);
        }
        m.horn(&[[0.0, LOW - 3.0, 28.0], [0.0, LOW + 3.0, 28.0]], &[2.4], 8, "brushed", W);
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(HALF[i], [q * 2.0, LOW, 24.0], |m| {
                let at = |a: f32, r: f32, y: f32| { let o = round(a, r); [q * o[0], LOW + y, o[1]] };
                m.horn(&[at(0.0, 1.0, 0.0), at(0.16, 1.0, 0.0), at(0.33, 1.0, 0.0), at(0.5, 1.0, 0.0), at(0.66, 1.0, 0.0), at(0.83, 1.0, 0.0), at(1.0, 1.0, 0.0)], &[1.7, 1.5, 1.4, 1.4, 1.4, 1.4, 1.4], 6, pipe.0, pipe.1);
                m.round(at(0.965, 1.0, 0.0), at(1.004, 1.0, 0.0), 2.0, 2.0, 7, brass.0, brass.1);
                m.round([q * 2.0, LOW - 2.6, 24.0], [q * 2.0, LOW + 2.6, 24.0], 2.1, 2.1, 7, k.joint, W);
                for (j, a) in NOZZLE.into_iter().enumerate() {
                    let up = if j % 2 == 0 { 1.4 } else { -1.4 };
                    m.horn(&[at(a, 1.0, 0.0), at(a, 0.93, up * 0.4), at(a, 0.86, up)], &[1.5, 1.0, 0.6], 6, brass.0, brass.1);
                }
                // and a crook to each side, padded, for a wrist
                let o = at(0.57, 1.0, 0.0);
                m.horn(&[o, [o[0] - q * 3.0, o[1] - 0.6, o[2]], [o[0] - q * 5.6, o[1] + 0.6, o[2]], [o[0] - q * 6.6, o[1] + 3.4, o[2]]], &[0.9, 1.1, 1.1, 0.7], 6, "leather", hx(0xC8A088));
            });
        }
    });
    // ---- the two with the brushes, each on a post of its own
    for (i, q) in LR.into_iter().enumerate() {
        let x = q * 41.0;
        m.taper([x, 12.0, 39.0], [x, 118.0, 37.0], [5.0, 2.2], [5.0, 2.2], 0.0, k.joint, W);
        m.teeth([x + q * 1.6, 16.0, 37.8], [x + q * 1.6, 114.0, 36.0], 20, 1.4, 1.8, [0.0, 0.0, -1.0], "brushed", OILED);
        let (a, b, c) = ([x, 84.0, 30.0], [q * 46.0, 106.0, 10.0], [q * 26.0, 88.0, -4.0]);
        m.joint(CAR[i], a, |m| {
            m.taper([x, 77.0, 34.6], [x, 91.0, 34.2], [11.0, 6.0], [8.0, 5.0], 0.0, k.plate, k.coat);
            m.bolts([x - 3.6, 79.6, 31.4], [x + 3.6, 79.6, 31.4], 3, 1.2, [0.0, 0.0, -1.0]);
            m.cog([x + q * 1.6, 88.0, 34.6], [1.0, 0.0, 0.0], 2.6, 1.8, 9, brass.0, brass.1);
            sleeved(m, ARM[i], [a, b, c], 3.5, &k, |m| {
                m.round([c[0], c[1] + 2.0, c[2]], [c[0], c[1] - 3.6, c[2]], 3.6, 3.0, 8, k.plate, k.coat);
                m.horn(&[[c[0], c[1] + 1.4, c[2]], [c[0], c[1] + 4.6, c[2]]], &[2.0, 1.2], 6, brass.0, brass.1);
                m.joint(BRUSH[i], [c[0], c[1] - 4.0, c[2]], |m| bottle(m, [c[0], c[1] - 3.6, c[2]], [0.0, -1.0, 0.0], 30.0, 6.6, if i == 0 { hx(0xF0E6D0) } else { hx(0xB0A494) }));
            });
        });
    }
    // ---- the sieve, and what combs the gutter towards it. It has not been emptied today
    let x = 15.6;
    for (a, b) in [([x - 6.6, 7.8, -50.0], [x - 6.6, 7.0, -57.0]), ([x - 6.6, 7.0, -57.0], [x + 6.6, 7.0, -57.0]), ([x + 6.6, 7.0, -57.0], [x + 6.6, 7.8, -50.0])] {
        m.taper(a, b, [1.2, 1.2], [1.2, 1.2], 0.0, "brushed", OILED);
    }
    m.film([[x + 6.4, 7.0, -56.6], [x + 6.0, 1.0, -54.6], [x - 6.0, 1.0, -54.6], [x - 6.4, 7.0, -56.6]], "bio_grate", W);
    for q in LR {
        m.film([[x + q * 6.4, 7.4, -50.2], [x + q * 6.0, 1.0, -50.6], [x + q * 6.0, 1.0, -54.6], [x + q * 6.4, 7.0, -56.6]], "bio_grate", W);
    }
    m.b(x, 0.4, -52.4, 12.0, 0.8, 4.6, "bio_grate");
    // (hair; spectacles; a button; the tip of a finger; and a ribbon, that one could still wear)
    for i in 0..7 {
        let h = |n: i64| s.h(840 + i * 4 + n);
        m.horn(&[[x - 5.0 + 9.0 * h(0), 5.6 + 1.6 * h(1), -51.4], [x - 5.0 + 10.0 * h(2), 3.4 + 2.0 * h(3), -53.0 - h(1)], [x - 5.6 + 10.0 * h(1), 1.8 + 2.4 * h(0), -54.4]], &[0.7, 0.9, 0.3], 4, "cable_black", hx([0xC08050, 0x504038, 0xE0C070, 0x403838][i as usize % 4]));
    }
    for q in LR {
        m.lathe([x - 1.0 + q * 1.5, 6.6, -53.4], [0.2, 0.9, -0.5], &[[1.3, -0.15], [1.3, 0.15], [1.0, 0.15], [1.0, -0.15], [1.3, -0.15]], 7, "brass", W);
    }
    m.horn(&[[x + 3.4, 5.8, -54.4], [x + 4.4, 6.5, -53.2], [x + 4.8, 6.3, -51.8]], &[0.75, 0.8, 0.5], 6, "plaster_cream", W);
    m.round([x - 4.4, 5.4, -55.0], [x - 4.4, 5.7, -54.9], 0.9, 0.9, 7, "bone_brick", W);
    m.film([[x + 1.0, 7.3, -56.9], [x + 1.6, 4.4, -57.7], [x + 0.5, 4.0, -57.7], [x - 0.2, 7.3, -56.9]], "velvet", hx(0x5A7AB0));
    m.horn(&[[-50.0, 9.0, -51.6], [9.0, 9.0, -51.6]], &[0.6], 5, "brushed", W);
    m.joint(RAKE, [-20.0, 9.0, -51.6], |m| {
        m.t(-20.0, 7.9, -51.6, 5.0, 2.4, 2.8, k.plate, k.coat);
        m.horn(&[[-20.0, 9.6, -51.6], [-20.0, 11.6, -49.6], [-20.0, 9.0, -47.4]], &[0.6], 5, "brushed", W);
        m.t(-20.0, 8.2, -47.4, 1.0, 1.0, 5.2, "strips", hx(0xC0A890));
        m.teeth([-20.0, 8.4, -49.8], [-20.0, 8.4, -45.0], 5, 3.4, 0.6, [0.0, -1.0, 0.0], "brushed", OILED);
    });
    // on the edge: soap, a brush nobody uses any more, a cloth, folded in four
    m.r(-42.0, 10.2, -43.0, 5.0, 1.8, 3.2, [0.0, 14.0, 3.0], "wax", hx(0xF0D8C0));
    m.r(-30.6, 10.4, -42.6, 7.0, 1.2, 3.0, [0.0, -9.0, 0.0], "strips", hx(0xD8C0A0));
    m.r(-30.6, 11.6, -42.6, 6.4, 1.4, 2.6, [0.0, -9.0, 0.0], "cloth_rib", hx(0x9C8A70));
    m.t(30.0, 9.6, -42.4, 8.0, 1.0, 4.6, "cloth_twill", hx(0xB8CCD8));
    m.t(30.4, 10.6, -42.2, 7.6, 0.9, 4.4, "cloth_twill", hx(0xC8D8E0));
    // on the hoops, where whoever works it stands: how hard it presses, a wheel to shut it off, an apron, how many it was, and what they were called
    dial(m, [-47.0, 76.0, -56.0], 4.5, NEEDLE, brass);
    m.horn(&[[-47.0, 71.0, -55.6], [-47.0, 62.0, -56.0], [-46.0, 52.0, -53.6]], &[0.9], 5, pipe.0, pipe.1);
    m.r(-47.6, 58.0, -56.8, 10.6, 11.0, 0.8, [0.0, 0.0, 2.6], "strips", hx(0xA08870));
    m.decal([[-42.9, 63.0, -57.4], [-43.3, 53.4, -57.4], [-52.0, 53.0, -57.4], [-51.8, 62.6, -57.4]], "tally", W);
    m.horn(&[[47.0, 81.0, -54.0], [47.0, 81.0, -57.4]], &[1.3], 6, k.joint, W);
    m.joint(WHEEL, [47.0, 81.0, -56.9], |m| {
        m.lathe([47.0, 81.0, -57.0], [0.0, 0.0, -1.0], &[[4.6, -0.6], [4.9, 0.0], [4.6, 0.6], [4.0, 0.6], [4.0, -0.6], [4.6, -0.6]], 10, "plaster_red", W);
        for i in 0..5 {
            let (a, b) = (i as f32 / 5.0 * TAU).sin_cos();
            m.taper([47.0, 81.0, -57.0], [47.0 + a * 4.2, 81.0 + b * 4.2, -57.2], [1.0, 0.7], [0.8, 0.6], 0.0, "plaster_red", hx(0xD0C0C0));
        }
    });
    m.horn(&[[47.0, 72.0, -55.4], [47.0, 72.4, -57.0], [47.0, 73.6, -57.5]], &[0.6], 5, "brushed", W);
    m.quick(Motion::Swing { axis: Vec3::Z, by: 1.4, every: 6.4 }, [47.0, 72.6, -57.4], |m| {
        // (a bib, a waist, and three folds under that)
        let hide = hx(0x8A7060);
        for q in LR {
            m.horn(&[[47.0 + q * 2.4, 67.2, -57.2], [47.0 + q * 1.4, 71.0, -57.4], [47.0, 72.8, -57.4]], &[0.4], 4, "leather", hide);
        }
        const ROWS: [[f32; 2]; 4] = [[67.6, 2.8], [58.0, 4.6], [53.0, 5.4], [39.0, 6.0]];
        for (n, w) in ROWS.windows(2).enumerate() {
            for i in 0..3 {
                let at = |r: [f32; 2], i: usize| [47.0 - r[1] + r[1] * 2.0 / 3.0 * i as f32, r[0] - if n == 2 && r[0] < 40.0 { 0.9 * (i % 2) as f32 } else { 0.0 }, -57.3 - if i % 2 == 1 { 0.55 } else { 0.0 }];
                m.film([at(w[0], i + 1), at(w[1], i + 1), at(w[1], i), at(w[0], i)], "leather", hide.scale(0.98 - 0.13 * (i % 2) as f32));
            }
        }
        m.film([[50.0, 61.0, -58.0], [49.4, 45.0, -58.0], [45.0, 43.0, -58.0], [46.2, 59.0, -58.0]], "water", hx(0x20140F));
    });
    m.horn(&[[42.6, 98.4, -55.6], [51.4, 97.6, -55.6]], &[0.5], 5, "brushed", W);
    for i in 0..5 {
        let (x, y, h) = (43.4 + i as f32 * 1.75, 98.0 - 0.16 * i as f32, 5.0 + 1.6 * s.h(870 + i as i64));
        m.decal([[x + 0.75, y - 0.4, -56.2], [x + 0.75, y - h, -56.4], [x - 0.75, y - h, -56.4], [x - 0.75, y - 0.4, -56.2]], "bio_tag", W.scale(0.74 + 0.05 * i as f32));
    }
    // light that has no colour, from under the roof of it
    for q in LR {
        m.horn(&[[q * 38.0, 121.4, 31.6], [q * 10.0, 121.4, 31.6]], &[1.9], 6, "steel_dark", W);
        if on {
            m.glow(q * 24.0, 118.8, 30.6, 25.0, 1.5, 1.7, "lamp_white", if k.kuro { hx(0xB8E8FF) } else { hx(0xE8FFF0) });
        } else {
            m.t(q * 24.0, 118.8, 30.6, 25.0, 1.5, 1.7, "glass_dark", W);
        }
    }
    // ---- the hand. It is in a glove, and the glove has been mended at the thumb
    let (a, b, c) = ([43.0, 105.0, -24.0], [36.0, 79.0, -31.0], [21.0, 99.2, -19.2]);
    m.taper([47.0, 105.0, -46.0], [43.0, 105.0, -25.0], [5.0, 6.0], [3.4, 4.4], 0.0, k.plate, k.coat);
    sleeved(m, HAND, [a, b, c], 2.7, &k, |m| {
        let [x, y, z] = c;
        const GLOVE: Rgb = Rgb(0xF4, 0xE4, 0xDC);
        let t = "plaster_pink";
        m.horn(&[[x, y + 2.4, z], [x, y - 0.4, z], [x, y - 3.2, z]], &[3.2, 2.2, 2.5], 8, t, GLOVE.scale(0.80));
        m.taper([x, y - 2.4, z], [x, y - 7.4, z], [4.4, 3.4], [7.4, 3.8], 0.0, t, GLOVE);
        m.taper([x, y - 7.0, z], [x, y - 8.8, z], [7.4, 3.8], [5.6, 2.8], 0.0, t, GLOVE.scale(0.92));
        for (i, q) in LR.into_iter().enumerate() {
            let (r, l) = if i == 0 { (1.6, 0.96) } else { (1.3, 1.16) };
            let (o, e) = ([x + q * 3.2, y - 7.4, z], [x + q * 6.6, y - 7.4 - 6.6 * l, z]);
            m.joint(FINGER[i][0], o, |m| {
                m.horn(&[o, [(o[0] + e[0]) * 0.5 + q * 0.3, (o[1] + e[1]) * 0.5, z], e], &[r * 1.2, r * 0.94, r * 1.12], 7, t, GLOVE);
                m.joint(FINGER[i][1], e, |m| {
                    let p = |a: f32, d: f32| [e[0] - q * a, e[1] - d * l, z];
                    m.horn(&[e, p(0.6, 2.6), p(1.5, 5.4), p(2.7, 7.6), p(3.3, 8.6)], &[r * 1.12, r * 0.90, r * 1.0, r * 0.88, r * 0.4], 7, t, GLOVE.scale(1.04));
                    if i == 0 {
                        m.horn(&[p(0.7, 3.0), p(1.3, 4.8)], &[r * 1.14, r * 1.16], 7, "plaster_cream", W);
                    }
                });
            });
        }
    });
    // ---- and what it does the face with: no larger than a nail brush, and it is one
    let (a, b, c) = ([-43.0, 107.0, -24.0], [-37.0, 81.0, -31.0], [-21.0, 100.2, -19.3]);
    m.taper([-47.0, 107.0, -46.0], [-43.0, 107.0, -25.0], [5.0, 6.0], [3.4, 4.4], 0.0, k.plate, k.coat);
    sleeved(m, SMALL, [a, b, c], 2.3, &k, |m| {
        let [x, y, z] = c;
        m.horn(&[[x, y, z], [x, y - 4.0, z]], &[1.5, 1.1], 6, "brushed", W);
        m.joint(NAIL, [x, y - 4.4, z], |m| {
            m.horn(&[[x - 1.4, y - 4.4, z], [x + 1.4, y - 4.4, z]], &[1.5], 7, k.joint, W);
            m.taper([x, y - 5.0, z], [x, y - 7.0, z], [9.0, 4.0], [8.0, 3.4], 0.0, "wax", IVORY);
            for i in 0..4 {
                for j in 0..2 {
                    let (px, pz) = (x - 3.0 + i as f32 * 2.0, z - 0.9 + j as f32 * 1.8);
                    m.taper([px, y - 6.8, pz], [px + 0.2 * (i as f32 - 1.5), y - 9.6 + 0.3 * ((i + j) % 2) as f32, pz], [1.5, 1.5], [1.9, 1.7], 0.0, "cloth_rib", hx(0xE8DCC0));
                }
            }
        });
    });
}

/// One side of a wall between four corners, as `M::faces` has them, and which part of the picture its top left corner is.
fn sheet(m: &mut M, c: [[f32; 3]; 4], from: [f32; 2], t: &str, tint: Rgb) {
    let v = c.map(Vec3::from);
    let mid = (v[0] + v[1] + v[2] + v[3]) * 0.25;
    let half = v.iter().map(|q| (*q - mid).abs()).fold(Vec3::splat(0.2), Vec3::max);
    let n = m.q.len();
    m.faces(mid, half, Quat::IDENTITY, t, tint, [(v, 0.0)]);
    if let Some(q) = m.q.get_mut(n) {
        let (w, l) = ((v[3] - v[0]).length(), (v[1] - v[0]).length());
        q.uv = [[from[0], from[1] + l], [from[0], from[1]], [from[0] + w, from[1]], [from[0] + w, from[1] + l]].map(|[a, b]| glam::Vec2::new(a, -b) / 32.0);
    }
}

/// Something round with an enamel face and a pointer, that says how hard the water presses: it looks to the front, and the pointer goes straight up as it is drawn.
fn dial(m: &mut M, [x, y, z]: [f32; 3], r: f32, needle: u8, brass: (&str, Rgb)) {
    m.horn(&[[x, y, z + r * 0.4], [x, y, z - r * 0.16]], &[r * 1.12, r * 1.06], 10, brass.0, brass.1);
    m.horn(&[[x, y, z], [x, y, z - r * 0.2]], &[r * 0.9], 10, "plaster_white", hx(0xF0E8D8));
    for i in 0..9 {
        let a = (i as f32 * 30.0 - 120.0f32).to_radians();
        let at = |d: f32| [x - a.sin() * r * d, y + a.cos() * r * d, z - r * 0.21];
        m.taper(at(0.62), at(0.82), [r * 0.07, r * 0.05], [r * 0.07, r * 0.05], 0.0, if i > 6 { "plaster_red" } else { "steel_dark" }, W);
    }
    m.joint(needle, [x, y, z - r * 0.26], |m| {
        m.taper([x, y - r * 0.2, z - r * 0.26], [x, y + r * 0.74, z - r * 0.26], [r * 0.14, r * 0.06], [r * 0.05, r * 0.05], 0.0, "plaster_red", W);
        m.round([x, y, z - r * 0.18], [x, y, z - r * 0.32], r * 0.13, r * 0.10, 6, brass.0, brass.1);
    });
}
/// A rib: a good deal deeper than it is wide, with an edge along the back of it. The points lie in a plane across the rail: how high, and how far back.
fn blade(m: &mut M, x: f32, line: &[[f32; 2]], wide: &[f32], deep: &[f32], t: &str, c: Rgb) {
    let p: Vec<Vec3> = line.iter().map(|[y, z]| Vec3::new(x, *y, *z)).collect();
    let n = p.len();
    let rings: Vec<[Vec3; 6]> = (0..n).map(|i| {
        let w = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let o = w.cross(Vec3::X);
        // (the edge is outward: away from whoever is in there)
        let o = if o.dot(p[i] - Vec3::new(x, 80.0, 0.0)) < 0.0 { -o } else { o };
        [[0.0, 1.0], [1.0, 0.3], [0.8, -0.7], [0.0, -1.0], [-0.8, -0.7], [-1.0, 0.3]].map(|[a, b]: [f32; 2]| p[i] + Vec3::X * a * wide[i] + o * b * deep[i])
    }).collect();
    let mut from = 0.0;
    for i in 0..n - 1 {
        let (a, b, mid) = (&rings[i], &rings[i + 1], (p[i] + p[i + 1]) * 0.5);
        let mut v: Vec<([Vec3; 4], f32)> = (0..6).map(|k| ([b[k], a[k], a[(k + 1) % 6], b[(k + 1) % 6]], from)).collect();
        for (end, r) in [(i == 0, a), (i + 2 == n, b)] {
            if end {
                v.extend([([r[0], r[1], r[2], r[3]], 0.0), ([r[3], r[4], r[5], r[0]], 0.0)]);
            }
        }
        let v = v.into_iter().map(|(q, u)| if (q[1] - q[0]).cross(q[2] - q[1]).dot(q[0] + q[1] + q[2] + q[3] - mid * 4.0) < 0.0 { ([q[3], q[2], q[1], q[0]], u) } else { (q, u) });
        m.faces(mid, Vec3::new(wide[i], (p[i + 1] - p[i]).length() * 0.5, deep[i]), Quat::from_rotation_arc(Vec3::Y, (p[i + 1] - p[i]).normalize_or(Vec3::Y)), t, c, v);
        from += (p[i + 1] - p[i]).length();
    }
}
/// An arm in a black rubber sleeve, pleated where it bends, as divers wear them: `hand` is built where the wrist is.
fn sleeved(m: &mut M, [a, b, c]: [u8; 3], [p, q, r]: [[f32; 3]; 3], big: f32, k: &Skin, hand: impl FnOnce(&mut M)) {
    let (vp, vq, vr) = (Vec3::from(p), Vec3::from(q), Vec3::from(r));
    let side = (vq - vp).cross(vr - vq).normalize_or((vq - vp).any_orthonormal_vector());
    let along = |a: Vec3, b: Vec3, line: &[[f32; 2]]| -> (Vec<[f32; 3]>, Vec<f32>) { line.iter().map(|[d, r]| (a.lerp(b, *d).to_array(), r * big)).unzip() };
    let off = |v: Vec3, l: f32| (v + side * l).to_array();
    const SLEEVE: Rgb = Rgb(0x90, 0x92, 0x9C);
    m.joint(a, p, |m| {
        m.horn(&[off(vp, -big * 1.15), off(vp, big * 1.15)], &[big * 0.95], 8, k.joint, W);
        m.horn(&[off(vp, -big * 1.4), off(vp, big * 1.4)], &[big * 0.4], 6, "brushed", W);
        let (pts, r) = along(vp, vq, &[[0.03, 0.80], [0.10, 1.06], [0.16, 0.82], [0.22, 1.0], [0.29, 0.78], [0.55, 0.70], [0.72, 0.76], [0.79, 1.0], [0.85, 0.80], [0.92, 0.98], [1.0, 0.72]]);
        m.horn(&pts, &r, 7, "windpipe", SLEEVE);
        // (a strap round it, for it is not the first sleeve this arm has had)
        let (pts, r) = along(vp, vq, &[[0.40, 0.84], [0.48, 0.84]]);
        m.horn(&pts, &r, 7, "leather", hx(0xB89880));
        m.joint(b, q, |m| {
            m.horn(&[off(vq, -big * 1.0), off(vq, big * 1.0)], &[big * 0.62], 8, k.joint, W);
            m.horn(&[off(vq, -big * 1.2), off(vq, big * 1.2)], &[big * 0.3], 6, "brass", W);
            let (pts, r) = along(vq, vr, &[[0.0, 0.70], [0.07, 0.95], [0.13, 0.74], [0.20, 0.88], [0.27, 0.68], [0.60, 0.60], [0.80, 0.62], [0.93, 0.70]]);
            m.horn(&pts, &r, 7, "windpipe", SLEEVE);
            m.joint(c, vr.to_array(), |m| {
                let d = (vr - vq).normalize_or(Vec3::NEG_Y);
                m.horn(&[(vr - d * big * 0.55).into(), (vr + d * big * 0.05).into()], &[big * 0.86, big * 0.80], 8, "brushed", OILED);
                hand(m);
            });
        });
    });
}
/// A brush for bottles, only that it is as long as a leg: a twisted wire, and bristles all the way round it, a little thinner towards the end.
fn bottle(m: &mut M, at: [f32; 3], way: [f32; 3], long: f32, r: f32, c: Rgb) {
    let (o, w) = (Vec3::from(at), Vec3::from(way).normalize_or(Vec3::NEG_Y));
    let x = w.any_orthonormal_vector();
    let z = w.cross(x);
    m.horn(&[o.into(), (o + w * long).into()], &[0.9, 0.6], 5, "brushed", W);
    const ROWS: usize = 12;
    for i in 0..ROWS {
        let k = i as f32 / (ROWS - 1) as f32;
        let (d, r) = (4.0 + (long - 5.5) * k, r * (1.0 - 0.34 * k * k) * if i == 0 { 0.8 } else { 1.0 });
        for j in 0..9 {
            let a = (j as f32 + (i % 3) as f32 / 3.0) / 9.0 * TAU;
            let (s, n) = a.sin_cos();
            let (out, side) = (x * n + z * s, z * n - x * s);
            let (p, e) = (o + w * d, o + w * (d + 1.3) + out * r);
            m.film([(e + side * r * 0.24).into(), (p + side * 0.35).into(), (p - side * 0.35).into(), (e - side * r * 0.24).into()], "cloth_rib", c.scale(0.80 + 0.20 * (j % 2) as f32));
        }
    }
    m.horn(&[(o + w * long).into(), (o + w * (long + 1.6)).into()], &[1.1, 0.5], 6, "brass", W);
}

// ---------------------------------------------------------------------------------------- what it does

/// The face, as well as it can be done: `v` gets what there is to that. The eyes are never left out.
fn the_face(r: &mut Rng, v: &mut Vec<Beat>) {
    v.push(Beat::of(FACE, r.below(4) as u8, r.range(3.4, 4.8)));
    if r.chance(0.45) {
        v.push(Beat::of(HALT, 0, r.range(1.4, 2.8)));
    }
    v.push(Beat::of(EYES, r.below(2) as u8, r.range(4.6, 6.4)));
    if r.chance(0.7) {
        v.push(Beat::of(MOUTH, r.below(2) as u8, r.range(2.2, 3.4)));
    }
}
/// Before this stroke the brushes hung on the wall, and have to come out first.
const OUT: u8 = 4;
fn washing(l: &Cargo, r: &mut Rng, hot: bool) -> Vec<Beat> {
    if matches!(l.sort, Sort::Cube | Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let (body, legs) = (l.sort == Sort::Body, l.has(Seat::LegL) || l.has(Seat::LegR));
    // (it cannot see whether there is anybody in there: it goes by whether they flinch. What does not is only got clean, and quickly)
    let live = l.soul && l.awake;
    let face = live && l.has(Seat::Head);
    let mut v = vec![];
    if face {
        v.push(Beat::of(FEEL, r.below(3) as u8, r.range(3.0, 4.2)));
    }
    let brisk = if live { 1.0 } else { 0.62 };
    v.push(Beat::of(SHUT, r.below(4) as u8, r.range(2.5, 3.2) * brisk));
    let first = face && r.chance(0.35);
    if first {
        the_face(r, &mut v);
    }
    v.push(Beat::of(WET, r.below(2) as u8, r.range(2.8, 3.8) * brisk));
    if hot {
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(BOIL, r.below(3) as u8, r.range(5.0, 7.0)));
        }
    }
    if body || !face {
        // up one side and down the other; across; and never the same way twice running
        let mut how = r.below(4) as u8;
        for i in 0..if live && body { 2 + r.below(3) } else { 1 + r.below(2) } {
            v.push(Beat::of(SCRUB, how | if i == 0 { OUT } else { 0 }, r.range(3.0, 4.2) * brisk));
            how = (how + 1 + r.below(3) as u8) % 4;
            if i == 0 && face && r.chance(0.4) {
                v.push(Beat::of(HALT, 1, r.range(1.6, 3.2)));
            }
        }
        if legs && r.chance(if live { 0.7 } else { 0.3 }) {
            v.push(Beat::of(SOLES, r.below(2) as u8, r.range(2.0, 2.8) * brisk));
        }
    }
    v.push(Beat::of(RINSE, r.below(2) as u8, r.range(2.8, 3.8) * brisk).does(Does::Washes).at(0.9));
    if face && !first {
        the_face(r, &mut v);
    }
    let n = if live { 2 + r.below(2) as u8 } else { 1 };
    v.push(Beat::of(BLOW, n, n as f32 * r.range(2.3, 2.9)));
    if face && r.chance(0.55) {
        // it goes over them once more with its fingers, and there is a place
        v.push(Beat::of(AGAIN, r.below(4) as u8, r.range(2.8, 3.8)));
    }
    if face {
        v.push(Beat::of(SMOOTH, r.below(2) as u8, r.range(2.4, 3.4)));
    }
    v.push(Beat::of(OPEN, r.below(4) as u8, r.range(2.6, 3.2)).does(Does::Gives(0, 1)).at(0.92));
    v
}
fn wash(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    washing(l, r, false)
}
fn scald(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    washing(l, r, true)
}
fn rinse(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Cube | Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let mut v = vec![Beat::of(SHUT, r.below(4) as u8, r.range(1.8, 2.3)), Beat::of(WET, r.below(2) as u8, r.range(2.2, 3.0))];
    if r.chance(0.4) {
        v.push(Beat::of(SCRUB, r.below(4) as u8 | OUT, r.range(2.4, 3.2)));
    }
    v.push(Beat::of(RINSE, r.below(2) as u8, r.range(2.2, 3.0)).does(Does::Washes).at(0.9));
    v.push(Beat::of(BLOW, 1, r.range(2.4, 3.2)));
    v.push(Beat::of(OPEN, r.below(4) as u8, r.range(2.3, 2.8)).does(Does::Gives(0, 1)).at(0.92));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        FEEL => Touch::Taken,
        SHUT => Touch::Pressed,
        WET | SCRUB | SOLES | EYES | MOUTH | RINSE | AGAIN => Touch::Washed,
        FACE => Touch::Held,
        HALT => Touch::Waits,
        BOIL => Touch::Burnt,
        SMOOTH => Touch::Looked,
        OPEN => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// The end of their neck. They stay on the rail, and it is the machine that moves.
fn neck(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, 90.0 + l.lift(), 0.0)
}
/// From there: how far down there is anything of them, and how far up.
fn span(l: &Cargo) -> [f32; 2] {
    match l.sort { Sort::Body => [-l.drop(), l.head[0]], Sort::Head => [0.0, l.head[0]], _ => [-l.half.y, l.half.y] }
}
/// Where a wrist hangs, if nobody has it.
fn hanging(l: &Cargo, side: f32) -> Vec3 {
    neck(l) + Vec3::new(side * l.shoulder[0], -l.shoulder[1], 0.0) + Vec3::new(side * 0.17, -1.0, -0.10).normalize() * l.arm * 0.96
}
/// How far up the ring goes, and how far down: as high as their arms are long, for it takes those along.
fn highest(l: &Cargo) -> f32 {
    let top = if l.has(Seat::ArmL) || l.has(Seat::ArmR) { ((l.arm * 0.95).powi(2) - (CROOK - l.shoulder[0]).powi(2)).max(1.0).sqrt() - l.shoulder[1] } else { span(l)[1] + 2.0 };
    (neck(l).y + top).min(122.0)
}
fn lowest(l: &Cargo) -> f32 {
    (neck(l).y + span(l)[0] - 4.0).max(23.0)
}
/// How high the ring is, how far it is shut, and how much comes out of it.
fn ring(c: &Cue, l: &Cargo) -> [f32; 3] {
    let (lo, hi) = (lowest(l), highest(l));
    let up = |k: f32| lo + (hi - lo) * k;
    match c.beat.what {
        IDLE | FEEL => [LOW, 0.0, 0.0],
        SHUT => [LOW + (lo - LOW) * c.from(0.1, 0.5), c.from(0.45, 0.95), 0.0],
        WET => [up(c.from(0.06, 0.94)), 1.0, c.from(0.0, 0.05) * (1.0 - c.from(0.95, 1.0))],
        SCRUB | SOLES => [hi, 1.0, 0.0],
        HALT => [if c.beat.arg == 1 { hi } else { lo }, 1.0, 0.0],
        BOIL => [up(1.0 - 0.8 * (0.5 - 0.5 * (c.from(0.05, 0.95) * TAU * (1 + c.beat.arg % 2) as f32).cos())), 1.0, c.from(0.0, 0.08) * (1.0 - c.from(0.94, 1.0))],
        RINSE => [up(1.0 - c.from(0.06, 0.92)), 1.0, c.from(0.0, 0.05) * (1.0 - c.from(0.93, 1.0))],
        OPEN => [lo + (LOW - lo) * c.from(0.4, 0.8), 1.0 - c.from(0.0, 0.42), 0.0],
        _ => [lo, 1.0, 0.0],
    }
}
/// How much it minds whoever stands there and looks on: when it has nobody, and as soon as it has let go of somebody.
fn heeds(c: &Cue) -> f32 {
    match c.beat.what { IDLE => 1.0, OPEN => c.from(0.84, 1.0), _ => 0.0 }
}
/// How far each of the ribs has shut. They go one after another, from one end or from the other, or from both, or out from the middle.
fn shut(c: &Cue, i: usize, n: usize) -> f32 {
    let x = i as f32 / (n - 1) as f32;
    let late = match c.beat.arg & 3 { 0 => x, 1 => 1.0 - x, 2 => 1.0 - (2.0 * x - 1.0).abs(), _ => (2.0 * x - 1.0).abs() } * 0.5;
    match c.beat.what {
        IDLE | FEEL => 0.0,
        SHUT => thud((c.k * 1.06 - late - 0.02) / 0.46),
        OPEN => 1.0 - c.from(0.36 + late * 0.6, 0.66 + late * 0.6),
        _ => 1.0,
    }
}
/// How far they have been turned about by what is done to them, degrees; and pushed.
fn swung(c: &Cue) -> (f32, Vec3) {
    let soft = hump(c.k).max(0.0).sqrt();
    match c.beat.what {
        SCRUB => (9.0 * soft * (c.since() * 2.3).sin(), Vec3::new(1.2 * (c.since() * 3.1).sin(), 0.0, 0.8 * (c.since() * 2.0).cos()) * soft),
        SOLES => (5.0 * soft * (c.since() * 2.9).sin(), Vec3::ZERO),
        WET | RINSE => (4.0 * soft * (c.since() * 1.3).sin(), Vec3::ZERO),
        BOIL => (6.0 * soft * (c.since() * 3.1).sin(), Vec3::X * soft * (c.since() * 4.3).sin()),
        BLOW => (3.0 * soft * (c.since() * 1.1).sin(), Vec3::Z * 1.6 * gust(c)),
        _ => (0.0, Vec3::ZERO),
    }
}
/// How full the lungs are, 0..1, and how hard they blow.
fn breath(c: &Cue) -> [f32; 2] {
    if !c.is(BLOW) {
        // (slower, when it has nobody to do it for)
        let calm = if c.is(OPEN) { c.from(0.5, 1.0) } else { heeds(c) };
        let slow = 0.5 + 0.5 * (c.sway(0.24, 0.2) * (1.0 - calm) + c.sway(0.13, 0.2) * calm);
        return [0.30 + 0.24 * slow, 0.0];
    }
    let k = c.k * c.beat.arg.max(1) as f32;
    let k = if c.k >= 1.0 { 1.0 } else { k.fract() };
    // in, for a long time; it holds it; and out
    let full = 0.42 + if k < 0.52 { 0.58 * ease(k / 0.52) } else if k < 0.6 { 0.58 } else { 0.58 - 1.0 * ease(((k - 0.6) / 0.28).min(1.0)) + 0.42 * ease(((k - 0.88) / 0.12).max(0.0)) };
    [full, hump((k - 0.6) / 0.34)]
}
fn gust(c: &Cue) -> f32 {
    breath(c)[1]
}
/// The middle of a face, as near as a finger can tell: on the front of it, between the eyes and the mouth.
fn face(l: &Cargo) -> Vec3 {
    neck(l) + Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.52)
}

/// Where the wrist of a brush is, which way the brush points from there, and whether the arm is out (1) or folded away (0).
fn brushing(c: &Cue, b: &Beat, k: f32, i: usize, l: &Cargo) -> (Vec3, Vec3, f32) {
    let own = Cue { beat: *b, k, ..*c };
    let q = LR[i];
    let at = neck(l);
    let [lo, _] = span(l);
    let (wide, deep) = (l.half.x.max(6.0), l.half.z.max(4.0));
    let (top, low) = (highest(l) - 25.0, at.y + lo + 9.0);
    let near = (Vec3::new(q * (wide + 17.0), (top + low) * 0.5 + REACH, 8.0), Vec3::NEG_Y);
    let first = (b.arg & 1) as usize == i;
    let t = own.since();
    // (in, along, and out again; and if they come from the wall, they come round to the side of whoever it is first)
    let late = if b.arg & OUT != 0 { 0.24 } else { 0.0 };
    let on = if b.what == SOLES { own.over(0.0, 0.3, 0.72, 1.0) } else { own.over(late, late + 0.2, 0.85, 1.0) };
    let along = own.from(late + 0.16, 0.88);
    match b.what {
        SCRUB if b.arg & 2 == 0 => {
            let y = if first { low + (top - low) * along } else { top + (low - top) * along };
            let press = 0.7 * (t * 5.0 + i as f32).sin();
            let to = Vec3::new(q * (wide + 5.2 + press), y + REACH, 2.6 * (t * 2.6 + i as f32 * 2.0).sin());
            (near.0.lerp(to, on), Vec3::new(-q * 0.08, -1.0, 0.0), 1.0)
        }
        SCRUB => {
            // the one across the front of them and down, and the other across the back and up. Whoever does not flinch gets it across the face as well
            let z = if first { -(deep + 7.0).min(17.2) } else { deep + 7.0 };
            let over = if l.awake { 12.0 } else { (at.y + l.head[0] * 0.3 - top).max(12.0) };
            let y = if first { top + over + (low - top + 6.0 - over) * along } else { low + 4.0 + (top - low + 4.0) * along };
            let to = Vec3::new(q * (REACH - 1.0 + 3.0 * (t * 2.8).sin()), y, z);
            // (first round to that side of them, and only then across)
            (near.0.lerp(to, on) + Vec3::Z * z.signum() * 9.0 * hump(on), near.1.lerp(Vec3::new(-q, -0.06, 0.0), ease((on * 2.0 - 1.0).max(0.0))), 1.0)
        }
        SOLES => {
            let to = Vec3::new(q * (REACH + 1.0), at.y + lo - 6.5 - 3.0 * (!first as u8 as f32), 4.5 * (t * 5.2 + i as f32 * PI).sin());
            (near.0.lerp(to, on), near.1.lerp(Vec3::new(-q, 0.04, 0.0), on), 1.0)
        }
        HALT if b.arg == 1 => (near.0 + Vec3::new(q * 2.0, c.sway(0.3, 0.0), 0.0), near.1, 1.0),
        _ => (Vec3::new(q * (34.0 + c.sway(0.07, i as f32 * 0.4)), 94.0 + 1.6 * c.sway(0.09, i as f32 * 0.3), 26.0), Vec3::new(q * 0.10, -1.0, 0.16).normalize(), 0.0),
    }
}

/// Where the wrist of the glove is, which way its fingers go, how far apart they are (degrees), and whether there is something between them (1).
#[derive(Clone, Copy)]
struct Glove {
    at: Vec3,
    way: Vec3,
    open: f32,
    firm: f32,
}
/// It knows where the face is because it has felt for it.
fn gloved(c: &Cue, b: &Beat, k: f32, l: &Cargo) -> Glove {
    let own = Cue { beat: *b, k, ..*c };
    let at = neck(l);
    let (mug, half) = (face(l), l.head[1] * 0.5);
    let easy = Vec3::new(-0.30, -0.86, 0.02).normalize();
    let rest = Vec3::new(31.0 + 1.5 * c.sway(0.08, 0.1), 86.0 + 1.5 * c.sway(0.10, 0.4), -23.0);
    // in from where it hangs, to where the tips of it are at `tip`, and back; in front of them, and not through their shoulder
    let to = |tip: Vec3, from: Vec3, long: f32, k: f32, open: f32| Glove { at: rest.lerp(tip - from * long, k) - Vec3::Z * 9.0 * hump(k), way: easy.lerp(from, k), open, firm: 0.0 };
    match b.what {
        IDLE | OPEN => match c.eye {
            // towards whoever is there: it holds out two fingers, and waits for a face to come between them
            Some(e) => {
                let way = (e + Vec3::Y * 4.0 - rest).normalize_or(easy);
                let near = (1.0 - ((e - rest).length() - 40.0) / 130.0).clamp(0.0, 1.0) * ((-e.z - 40.0) / 24.0).clamp(0.0, 1.0) * heeds(&own);
                Glove { at: rest + (way * 14.0 + Vec3::new(1.5 * c.sway(0.21, 0.0), 2.0 * c.sway(0.17, 0.3), 0.0)) * near, way: easy.lerp(way, 0.85 * ease(near)), open: 8.0 + 9.0 * near, firm: 0.0 }
            }
            None => Glove { at: rest, way: easy, open: 6.0, firm: 0.0 },
        },
        FEEL => {
            // the brow, an eye, a cheek, the chin
            let from = Vec3::new(-0.50, -0.06, 0.86).normalize();
            let line = [[1.2, 5.2], [3.2, 2.4], [2.6, 0.2], [3.6, -2.4], [0.6, -4.6]];
            let u = own.from(0.26, 0.86) * 3.999;
            let (a, z, v) = (line[u as usize], line[(u as usize + 1).min(4)], ease(u.fract()));
            let side = if b.arg == 1 { -1.0 } else { 1.0 };
            let tip = mug + Vec3::new(side * (a[0] + (z[0] - a[0]) * v), a[1] + (z[1] - a[1]) * v, -2.0 - 1.4 * hump(u.fract()));
            let k = own.over(0.0, 0.26, 0.88, 1.0);
            to(tip, from, 23.0, k, 9.0 - 6.0 * k)
        }
        // the chin between them, from in front and from below, so that the face is free
        FACE | EYES | MOUTH | HALT if b.what != HALT || b.arg == 0 => {
            let jaw = Vec3::new(-0.42, 0.60, 0.68).normalize();
            let still = if b.what == HALT { 0.3 * c.sway(0.4, 0.0) } else { 0.0 };
            Glove { at: at + Vec3::new(0.0, l.head[0] * 0.28 + still, -1.6) - jaw * 21.0, way: jaw, open: ((half - 1.9) / 15.6).clamp(-0.4, 0.9).asin().to_degrees(), firm: 1.0 }
        }
        AGAIN => {
            // down the other side of the head, behind the ear, along the neck
            let tip = mug + Vec3::new(half + 1.4, l.head[0] * 0.42 - 8.0 * own.from(0.2, 0.75), 4.0 + 3.0 * (own.since() * 1.7).cos());
            to(tip, Vec3::new(-0.72, -0.62, 0.30).normalize(), 22.0, own.over(0.0, 0.24, 0.84, 1.0), 4.0)
        }
        SMOOTH => {
            // from the forehead back, twice; it is not for the hair
            let u = (own.from(0.16, 0.86) * 1.999).fract();
            let (along, over) = if u < 0.66 { (ease(u / 0.66), 0.0) } else { (1.0 - ease((u - 0.66) / 0.34), hump((u - 0.66) / 0.34)) };
            let tip = mug + Vec3::new(1.5, l.head[0] * 0.5 + 2.6 + 1.2 * hump(along) + 5.0 * over, 1.0 + 9.0 * along);
            to(tip, Vec3::new(-0.55, -0.74, 0.40).normalize(), 22.0, own.over(0.0, 0.22, 0.84, 1.0), 2.0)
        }
        _ => Glove { at: rest, way: easy, open: 6.0, firm: 0.0 },
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, fear: 0.0, ..Cargo::somebody() });
    let b = c.beat;
    let idle = c.is(IDLE);
    // ---- the mouth. It is never quite still, and it opens a little further in front of whoever stands before it
    let calls = c.voice * 1.4;
    for (i, id) in UPPER.into_iter().enumerate() {
        let to = c.eye.map_or(0.0, |e| (1.0 - (e - Vec3::new(RIBS[i], 60.0, -40.0)).length() / 130.0).max(0.0) * (1.0 - (e.x - RIBS[i]).abs() / 90.0).max(0.0)) * heeds(c);
        let open = 40.0 + 1.8 * c.sway(0.11, i as f32 * 0.09) + 9.0 * to;
        j.turn(id, Vec3::X, open * (1.0 - shut(c, i, 6)) + 0.5 * c.sway(0.24, i as f32 * 0.13) - calls * 0.4);
    }
    for (i, id) in LOWER.into_iter().enumerate() {
        let open = 13.0 + 1.0 * c.sway(0.11, 0.3 + i as f32 * 0.09);
        j.turn(id, Vec3::X, -open * (1.0 - shut(c, i, 7)) + 0.4 * c.sway(0.24, 0.5 + i as f32 * 0.13));
    }
    let mean = (0..6).map(|i| shut(c, i, 6)).sum::<f32>() / 6.0;
    j.turn(SHAFT[0], Vec3::X, 170.0 * mean + 2.0 * c.sway(0.11, 0.0)).turn(SHAFT[1], Vec3::X, -170.0 * mean);
    // ---- the water: how high it stands, how hard it presses, and what combs the hair out of it
    j.slide(WATER, Vec3::Y * (0.2 * c.sway(0.3, 0.0) + 0.5 * c.full));
    let hot = if c.is(BOIL) { hump(c.k).max(0.0).sqrt() } else { 0.0 };
    let press = ring(c, &l)[2] * 0.55 + 0.45 * hot + 0.2 * c.heat;
    j.turn(NEEDLE, Vec3::Z, 118.0 - 210.0 * press.min(1.05) + 2.5 * c.sway(1.7, 0.0) * (0.2 + press));
    j.turn(WHEEL, Vec3::Z, 250.0 * ring(c, &l)[2] + 3.0 * c.sway(0.05, 0.0));
    let there = c.sway(0.045, 0.3);
    j.slide(RAKE, Vec3::X * (1.0 + 25.0 * there));
    // ---- the lungs
    let [full, _] = breath(c);
    for (i, q) in LR.into_iter().enumerate() {
        let one = full + 0.04 * c.sway(0.5, i as f32 * 0.4);
        j.size(LUNG[i], Vec3::new(0.78 + 0.34 * one, 0.92 + 0.13 * one, 0.80 + 0.32 * one));
        j.turn(LUNG[i], Vec3::Z, q * 2.0 * one);
    }
    // ---- the ring: it comes round them from behind, in halves, and meets in front
    let [y, closed, _] = ring(c, &l);
    j.slide(LIFT, Vec3::Y * (y - LOW));
    j.reach(HOSE, Vec3::new(9.0, y - 1.0, 32.0), Vec3::new(1.0, -0.2, -0.5));
    j.face(HOSE[2], Quat::IDENTITY, 1.0);
    // ---- the pump: one chamber and then the other
    let beat = |late: f32| { let x = (c.t * 1.15 + late).rem_euclid(1.0); (1.0 - (x - 0.2).abs() / 0.2).max(0.0) };
    for (i, id) in HEART.into_iter().enumerate() {
        j.size(id, Vec3::splat(1.0 - 0.13 * ease(beat(i as f32 * 0.72))));
    }
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(HALF[i], Vec3::Y, -q * 88.0 * (1.0 - closed));
    }

    // ---- the brushes: from where they were to where they are wanted
    // (not back to where they rest: that is seen to for all of it at once, `Rig::posed`)
    let share = if idle { 1.0 } else { c.from(0.0, (1.1 / b.secs).min(0.5)) };
    for (i, q) in LR.into_iter().enumerate() {
        let (mut hand, mut way, mut out) = brushing(c, &b, c.k, i, &l);
        if share < 1.0 && c.was != b {
            // (from one stroke to the next they are at the side of whoever it is, and need not be brought there)
            let was = brushing(c, &c.was, 1.0, i, &l);
            if was.2 != out {
                (hand, way, out) = (was.0.lerp(hand, share), was.1.lerp(way, share), was.2 + (out - was.2) * share);
            }
        }
        // (with nothing to do they are folded flat against the wall, for others go by on the rail)
        let y = hand.y - 44.0 * (1.0 - out) + 3.0 * out;
        j.slide(CAR[i], Vec3::Y * (y.clamp(36.0, 106.0) - 84.0));
        j.reach(ARM[i], hand, Vec3::new(-q, 0.1, 0.16).lerp(Vec3::new(q, 0.75, 0.1), out) + Vec3::NEG_Z * hump(out));
        j.face(ARM[i][2], Quat::from_rotation_arc(Vec3::NEG_Y, way.normalize_or(Vec3::NEG_Y)), 1.0);
        let spins = matches!(b.what, SCRUB | SOLES);
        j.turn(BRUSH[i], Vec3::Y, q * if spins { c.t * 620.0 } else { 14.0 * c.sway(0.06, 0.0) });
    }

    // ---- the hand, from where it was to where it is wanted, and round them, not through
    let mut g = gloved(c, &b, c.k, &l);
    let share = if idle { 1.0 } else { c.from(0.0, (1.1 / b.secs).min(0.4)) };
    if share < 1.0 && c.was != b {
        let was = gloved(c, &c.was, 1.0, &l);
        let far = ((was.at - g.at).length() / 30.0).min(1.0);
        g = Glove { at: was.at.lerp(g.at, share) - Vec3::Z * (13.0 + 0.7 * (l.half.z - 5.0).max(0.0)) * far * hump(share), way: was.way.lerp(g.way, share), open: was.open + (g.open - was.open) * share, firm: was.firm + (g.firm - was.firm) * share };
    }
    // (and when it has nobody it keeps out of the way of whoever goes by on the rail)
    let hand = if idle { g.at.with_z(g.at.z.min(-21.0)) } else { g.at };
    j.reach(HAND, hand, Vec3::new(0.0, -1.0, -0.55));
    j.face(HAND[2], both(Vec3::NEG_Y, Vec3::X, g.way.normalize_or(Vec3::NEG_Y), Vec3::new(1.0, 0.0, 0.25)), 1.0);
    for (i, q) in LR.into_iter().enumerate() {
        // (it is always feeling for something, except when it has it; and then it feels them speak)
        let play = (5.0 * c.sway(0.55, i as f32 * 0.37) + 3.0 * c.sway(0.9, i as f32 * 0.78)) * (1.0 - g.firm);
        j.turn(FINGER[i][0], Vec3::Z, q * (g.open + play * 0.7 - 1.2 * c.voice * g.firm));
        j.turn(FINGER[i][1], Vec3::Z, -q * (6.0 - 4.0 * g.firm + play.max(-4.0)));
    }

    // ---- and the small brush, that does not hurry
    let (mug, half) = (face(&l), l.head[1] * 0.5);
    let rest = Vec3::new(-31.0 + 1.5 * c.sway(0.07, 0.6), 88.0 + 1.5 * c.sway(0.09, 0.8), -23.0);
    let idly = Vec3::new(0.3, -0.75, -0.2).normalize();
    let from = Vec3::new(0.40, -0.16, 0.90).normalize();
    let ring = |hz: f32, r: f32| { let (s, k) = (c.since() * hz * TAU).sin_cos(); Vec3::new(k * r, s * r, 0.0) };
    let stop = c.voice * 3.0;
    // (where the bristles are, how far it has come out for that, and whether it comes at them from the side)
    let (tip, on, aside) = match b.what {
        FACE => {
            // the forehead, one cheek, the other cheek, and behind the ear
            let spots = [Vec3::new(0.0, 4.6, 0.0), Vec3::new(-3.4, -1.0, 0.0), Vec3::new(3.4, -1.4, 0.0), Vec3::new(-half - 0.8, 0.8, 4.6)];
            let k = c.from(0.12, 0.90) * 3.999;
            let n = |i: usize| (i * if b.arg & 1 == 0 { 1 } else { 3 } + b.arg as usize) & 3;
            let (a, z, u) = (n(k as usize), n(k as usize + 1), ease(((k.fract() - 0.72) / 0.28).max(0.0)));
            let ear = |i: usize| (i == 3) as u8 as f32;
            // (round the corner of the jaw and not through it)
            let round = if ear(a) + ear(z) > 0.0 { Vec3::new(-6.0, 0.0, -4.0) } else { Vec3::Z * -2.4 };
            (mug + spots[a].lerp(spots[z], u) + round * hump(u) + ring(1.5, 1.4) - Vec3::Z * 0.5, c.over(0.0, 0.14, 0.92, 1.0), ear(a) + (ear(z) - ear(a)) * u)
        }
        EYES => {
            // one, all the way round, and again; it lifts; the other
            let side = if b.arg == 0 { -1.0 } else { 1.0 };
            let over = c.from(0.46, 0.58);
            (mug + Vec3::new(side * 2.7 * (1.0 - 2.0 * over), 1.3, -0.3 - 3.4 * hump(over)) + ring(0.7, 1.0), c.over(0.0, 0.14, 0.90, 1.0), 0.0)
        }
        MOUTH => (mug + Vec3::new(2.4 * (c.since() * 5.0).sin(), -3.4, -0.2), c.over(0.0, 0.2, 0.86, 1.0), 0.0),
        AGAIN => {
            // where: the ear, the temple, under the chin, the nape
            let spot = [Vec3::new(-half - 0.6, 1.0, 5.0), Vec3::new(-half - 0.6, 4.0, 2.4), Vec3::new(-1.6, -4.8, -0.8), Vec3::new(-half - 0.4, -3.6, 8.0)][b.arg as usize & 3];
            (mug + spot + ring(2.6, 0.8), c.over(0.38, 0.54, 0.86, 1.0), (b.arg & 3 != 2) as u8 as f32)
        }
        HALT if b.arg == 0 => (mug + Vec3::new(-2.0, 1.0, -6.0 + 0.4 * c.sway(0.6, 0.0)), 1.0, 0.0),
        _ => (rest + idly * 9.4, 0.0, 0.0),
    };
    let way = idly.lerp(from.lerp(Vec3::new(0.96, -0.10, 0.24), aside), on).normalize_or(from);
    let tip = (rest + idly * 9.4).lerp(tip - Vec3::Z * stop, on) - Vec3::Z * 5.0 * hump(on);
    j.reach(SMALL, tip - way * 9.4, Vec3::new(0.0, -1.0, -0.55));
    j.face(SMALL[2], both(Vec3::NEG_Y, Vec3::X, way, Vec3::X.lerp(Vec3::NEG_Z, aside * on)), 1.0);
    j.turn(NAIL, Vec3::Z, 6.0 * c.sway(0.31, 0.2) * (1.0 - on));
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|_| hand == 0)?;
    let (turn, push) = swung(c);
    let here = place(neck(&l) + push, Quat::from_rotation_y(turn.to_radians()));
    let back = here.inverse();
    let mut h = Held::hung();
    let [y, closed, _] = ring(c, &l);
    for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate() {
        let low = hanging(&l, s.side());
        // (when it comes up past their hands the crooks take them along, and when it goes down again they are let go where they were)
        let up = y - 2.0 - low.y;
        if l.has(s) && l.sort == Sort::Body && closed >= 1.0 && up > 0.0 {
            let k = ease((up / 11.0).min(1.0));
            h.at[i] = Some(back.transform_point3(Vec3::new(low.x + (s.side() * CROOK - low.x) * k, low.y + up, low.z * (1.0 - k) - 1.0 * k)));
        }
    }
    let live = if l.awake { 1.0 } else { 0.0 };
    h.shake = match c.beat.what { SCRUB => 0.22, SOLES => 0.3, BOIL => 0.4 * hump(c.k), FACE | EYES | MOUTH => 0.0, _ => 0.0 };
    h.curl = if c.is(SOLES) { live * 0.16 * hump(c.k) * (0.6 + 0.4 * (c.since() * 4.0).sin()) } else { 0.0 };
    // (somebody whose chin is held does not struggle much)
    h.slack = if matches!(c.beat.what, FACE | EYES | MOUTH) { 0.45 } else { 0.0 };
    h.sway = match c.beat.what { BLOW => [-16.0 * gust(c), 3.0 * c.sway(0.7, 0.0) * gust(c)], SCRUB => [0.0, 6.0 * hump(c.k) * (c.since() * 2.3).cos()], _ => [0.0; 2] };
    Some(Grip { at: here, held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // (what light there is comes from behind whoever hangs there)
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 114.0, 22.0), way: Vec3::X * 120.0, much: 0.8 * (0.3 + 0.7 * c.run), hue: 0xD8F0E4 });
    for (i, q) in LR.into_iter().enumerate() {
        out.push(Fx { what: Stuff::Glow, at: j.point(LUNG[i], [q * 20.0, 124.0, -26.4]), way: Vec3::X * 60.0, much: 0.35 + 0.3 * breath(c)[0], hue: 0xFFA060 });
    }
    let Some(l) = c.load else { return };
    let at = neck(&l);
    let [y, _, wet] = ring(c, &l);
    let hot = c.is(BOIL);
    if wet > 0.02 {
        for i in 0..2 {
            for (n, a) in NOZZLE.into_iter().enumerate() {
                let (q, r) = (LR[i], round(a, 0.86));
                let o = j.point(HALF[i], [q * r[0], LOW + if n % 2 == 0 { 1.4 } else { -1.4 }, r[1]]);
                let to = Vec3::new(0.0, y + if n % 2 == 0 { 4.0 } else { -5.0 }, 0.0);
                out.push(Fx { what: Stuff::Jet, at: o, way: (to - o) * 0.9, much: wet * 0.8, hue: if hot { 0xF4F0EC } else { 0xC8D8E0 } });
                if hot && n % 2 == 0 {
                    out.push(Fx { what: Stuff::Steam, at: to, way: Vec3::new(q * 10.0, 34.0, -12.0 + 6.0 * n as f32), much: 1.8 * wet, hue: 0xF0ECE8 });
                }
            }
        }
    }
    if matches!(c.beat.what, SCRUB | SOLES) {
        // suds, where the brushes are, and what runs down from there
        for i in 0..2 {
            let m = j.grip(ARM[i][2]);
            let o = m.transform_point3(Vec3::NEG_Y * REACH);
            let much = c.over(0.12, 0.2, 0.84, 0.92);
            out.push(Fx { what: Stuff::Steam, at: o.lerp(Vec3::new(0.0, o.y, 0.0), 0.35), way: Vec3::new(LR[i] * 7.0, -9.0, -5.0), much: 0.9 * much, hue: 0xF8F8F4 });
            out.push(Fx { what: Stuff::Drip, at: o, way: Vec3::NEG_Y * 30.0, much, hue: 0xC8CCC8 });
        }
    }
    match c.beat.what {
        // (one sees very little of them for as long as that lasts)
        BOIL => for q in LR {
            out.push(Fx { what: Stuff::Steam, at: Vec3::new(q * 14.0, 10.0, -6.0), way: Vec3::new(q * 6.0, 84.0, -14.0), much: 2.2 * hump(c.k).max(0.0), hue: 0xF4F0EC });
        },
        WET | RINSE | SCRUB => out.push(Fx { what: Stuff::Steam, at: Vec3::new(0.0, 14.0, 0.0), way: Vec3::new(10.0, 40.0, -6.0), much: 0.5, hue: 0xD8D8D4 }),
        BLOW => {
            let g = gust(c);
            if g > 0.05 {
                for (i, q) in LR.into_iter().enumerate() {
                    for d in [-7.0f32, 5.0] {
                        let o = j.point(LUNG[i], [q * 19.0 + q * d * 0.8, 99.0, -22.0]);
                        out.push(Fx { what: Stuff::Steam, at: o, way: (at + Vec3::new(q * d, -12.0, 4.0) - o) * 1.4, much: g, hue: 0xDCD8D0 });
                    }
                }
            }
        }
        _ => {}
    }
    // whoever has been wetted drips for as long as they are there
    if !matches!(c.beat.what, FEEL | SHUT) {
        out.push(Fx { what: Stuff::Drip, at: at + Vec3::Y * (span(&l)[0] + 1.0), way: Vec3::NEG_Y * 24.0, much: 0.7, hue: 0x586064 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        FEEL => &[Heard(0.04, "servo", 0.3), Heard(0.30, "cloth", 0.3), Heard(0.62, "cloth", 0.3)],
        SHUT => &[Heard(0.02, "ratchet", 0.6), Heard(0.30, "clamp", 0.4), Heard(0.44, "clamp", 0.4), Heard(0.58, "clamp", 0.4), Heard(0.74, "clamp", 0.5), Heard(0.95, "click", 0.5)],
        WET => &[Heard(0.0, "splash", 0.7), Heard(0.10, "steam", 0.4), Heard(0.50, "splash", 0.4)],
        SCRUB => &[Heard(0.12, "scrub", 0.7), Heard(0.36, "scrub", 0.6), Heard(0.60, "scrub", 0.7), Heard(0.80, "splash", 0.3)],
        SOLES => &[Heard(0.12, "scrub", 0.6), Heard(0.50, "scrub", 0.6)],
        FACE => &[Heard(0.10, "scrub", 0.3), Heard(0.40, "scrub", 0.3), Heard(0.70, "scrub", 0.3)],
        EYES => &[Heard(0.14, "scrub", 0.2), Heard(0.60, "scrub", 0.2)],
        MOUTH => &[Heard(0.16, "scrub", 0.3), Heard(0.50, "bubbles", 0.4)],
        HALT => &[Heard(0.02, "click", 0.4)],
        BOIL => &[Heard(0.0, "steam_burst", 0.8), Heard(0.34, "groan", 0.4), Heard(0.55, "steam_burst", 0.6)],
        RINSE => &[Heard(0.0, "splash", 0.6), Heard(0.40, "pour", 0.6), Heard(0.90, "bubbles", 0.5)],
        BLOW => &[Heard(0.02, "breath", 0.7), Heard(0.34, "breath", 0.7), Heard(0.67, "breath", 0.7)],
        AGAIN => &[Heard(0.20, "cloth", 0.3), Heard(0.46, "scrub", 0.4), Heard(0.66, "scrub", 0.4)],
        SMOOTH => &[Heard(0.18, "cloth", 0.3), Heard(0.55, "cloth", 0.3)],
        OPEN => &[Heard(0.02, "click", 0.5), Heard(0.36, "ratchet", 0.6), Heard(0.90, "bump", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::HOSE_CAGE,
    draw: frame,
    calls: "the wash",
    says: "It shuts, and washes them all over, and does the eyes last. It has none itself: it goes by touch.",
    ways: &[
        Way { calls: "wash", says: "Water, two brushes, a third for the face, and a pair of lungs to dry them. It is thorough.", plan: wash },
        Way { calls: "scald", says: "The same with boiling water, for what has got into the joints. It takes longer, and one cannot see much for the steam.", plan: scald },
        Way { calls: "rinse", says: "Up once and down once, and out. For whoever has been here before.", plan: rinse },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("jets", 0.35)),
    places: 0,
    ports: &[Port { at: [0.0, 90.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [0.0, 90.0, 0.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-54.0, 0.0, -56.0, 54.0, 12.0, -39.0], [-54.0, 0.0, 38.0, 54.0, 144.0, 56.0], [-54.0, 0.0, -57.0, -41.0, 120.0, -40.0], [41.0, 0.0, -57.0, 54.0, 120.0, -40.0]],
}];
