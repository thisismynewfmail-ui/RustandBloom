//! The claw. It hangs under the ceiling with its eight fingers folded, like a spider that has died; and if one stands still under it for a while it is found to have come over.
//!
//! What the carts have brought is tipped in a heap, and it picks out of that whatever is on top. It comes down open, and settles, and feels about: over the hair, round the jaw, under the chin. It closes.
//! Something slips; it lets go, and takes a better hold. It has never been known to lose its temper. Then they are drawn up out of the others, by the scruff, and hang there inside the cage of its
//! fingers, with a lens over them, and it waits until they have stopped swinging.
//!
//! There is a scarf round one of the fingers. It has been there since before anybody can remember, and nobody has a ladder that is long enough. Round another there is a hand. Whoever that belonged to
//! held on; the hand still does. In three of the knuckles there is hair, and it is not all of one colour. What there is to be afraid of is how patient it is with things that slip.

use super::shapes::{Skin, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

// ---- the beats
const COME: u8 = 1;
const FEEL: u8 = 2;
const CLOSE: u8 = 3;
const TUG: u8 = 4;
const SLIP: u8 = 5;
const MEND: u8 = 6;
const PULL: u8 = 7;
const STILL: u8 = 8;
const LOOK: u8 = 9;
const RAISE: u8 = 10;
const CROSS: u8 = 11;
const LET: u8 = 12;
const DROP: u8 = 13;
const AGAIN: u8 = 14;
const HOME: u8 = 15;

// ---- the joints
const BRIDGE: u8 = 1;
const CAR: u8 = 2;
const SWING: u8 = 3;
const ROPE: u8 = 4;
const HUB: u8 = 5;
const DRUM: u8 = 6;
const WHEEL: [u8; 4] = [7, 8, 9, 10];
const LID: [u8; 2] = [11, 12];
const SCARF: u8 = 13;
const COG: u8 = 14;
const LAMP: u8 = 15;
/// what has caught in its knuckles: which finger, what colour, and how long
const HAIR: [u8; 3] = [16, 17, 18];
const LOCKS: [(usize, u32, f32); 3] = [(0, 0xE8C878, 19.0), (3, 0x30282C, 23.0), (6, 0xB0482C, 14.0)];
/// the first length of every finger, and the second
const FINGER: [[u8; 2]; 8] = [[20, 21], [22, 23], [24, 25], [26, 27], [28, 29], [30, 31], [32, 33], [34, 35]];

/// What the ropes hang from, and how high the middle of the hand is when nobody wants anything of it.
const TOP: f32 = 204.0;
const REST: f32 = 184.0;
/// The top of the heap, and over the hopper of the next.
const HEAP: Vec3 = Vec3::new(-70.0, 14.0, 0.0);
const HOPPER: Vec3 = Vec3::new(70.0, 140.0, 0.0);
/// A finger: how far out it begins and how far under the middle of the hand, and how long the two lengths of it are; and how each of them points as it is drawn, degrees out from straight down.
const ROOT: [f32; 2] = [7.4, -2.6];
const LONG: [f32; 2] = [22.0, 25.0];
const DRAWN: [f32; 2] = [104.0, -24.0];

/// Which way out finger `i` is.
fn out(i: usize) -> Vec3 {
    let (s, c) = ((i as f32 + 0.5) / 8.0 * TAU).sin_cos();
    Vec3::new(s, 0.0, c)
}
/// Where the knuckle and the tip of it are, from the middle of the hand: how far out, and how high.
fn bones(a: f32, b: f32) -> [[f32; 2]; 2] {
    let (s, c) = a.to_radians().sin_cos();
    let k = [ROOT[0] + LONG[0] * s, ROOT[1] - LONG[0] * c];
    let (s, c) = b.to_radians().sin_cos();
    [k, [k[0] + LONG[1] * s, k[1] - LONG[1] * c]]
}
/// How far each of them has to be turned for the tip to be there, the knuckle outward.
fn bent(r: f32, y: f32) -> [f32; 2] {
    let (dx, dy) = (r - ROOT[0], y - ROOT[1]);
    let d = dx.hypot(dy).clamp(4.0, LONG[0] + LONG[1] - 0.3);
    let way = dx.atan2(-dy);
    let side = |a: f32, b: f32| ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0).acos();
    [(way + side(LONG[0], LONG[1])).to_degrees(), (way - side(LONG[1], LONG[0])).to_degrees()]
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // ---- two rails under the ceiling, and each of them a backbone
    for z in LR {
        let o = z * 46.0;
        m.b(0.0, 216.8, o, 200.0, 2.8, 8.0, k.joint);
        m.b(0.0, 208.6, o, 200.0, 8.4, 2.2, k.joint);
        m.t(0.0, 206.4, o, 200.0, 2.2, 8.0, "brushed", hx(0xA8A6A8));
        m.spine([-98.0, 212.4, o + z * 3.0], [98.0, 212.4, o + z * 3.0], 13, 5.4, [0.0, 0.0, z], 0.0, k.bone, k.tint);
        for x in [-84.0f32, -42.0, 0.0, 42.0, 84.0] {
            // what holds it up to the roof
            m.horn(&[[x - 5.0, 219.6, o - z * 7.0], [x - 2.0, 216.0, o - z * 5.4], [x, 211.0, o - z * 1.4]], &[2.4, 1.9, 1.5], 6, k.bone, k.tint);
            m.horn(&[[x + 5.0, 219.6, o - z * 7.0], [x + 2.0, 216.0, o - z * 5.4], [x, 211.0, o - z * 1.4]], &[2.4, 1.9, 1.5], 6, k.bone, k.tint);
        }
        for x in LR {
            m.b(x * 98.0, 204.0, o, 4.0, 14.0, 11.0, k.plate);
            m.horn(&[[x * 96.4, 209.0, o - z * 7.0], [x * 92.6, 209.0, o - z * 7.0]], &[2.8, 2.4], 8, "rubber", RUB);
            m.b(x * 97.0, 206.0, o - z * 6.4, 3.0, 6.0, 4.0, k.joint);
        }
    }
    for x in LR {
        // across, at both ends, so that they do not come apart
        m.horn(&[[x * 97.6, 211.0, -44.0], [x * 97.6, 214.6, -30.0], [x * 97.6, 216.4, -15.0], [x * 97.6, 216.8, 0.0], [x * 97.6, 216.4, 15.0], [x * 97.6, 214.6, 30.0], [x * 97.6, 211.0, 44.0]], &[3.2, 2.9, 2.7, 2.7, 2.7, 2.9, 3.2], 7, k.bone, k.tint);
        for z in [-30.0f32, -15.0, 0.0, 15.0, 30.0] {
            let y = 216.8 - (z.abs() / 44.0).powi(2) * 5.0;
            m.horn(&[[x * 97.6, y, z - 1.4], [x * 97.6, y, z + 1.4]], &[3.7], 7, k.joint, W);
        }
    }
    // the cable that feeds it, in loops along the back
    m.b(0.0, 204.0, 53.0, 196.0, 1.4, 1.6, "steel");
    for x in [-90.0f32, -45.0, 0.0, 45.0, 90.0] {
        m.b(x, 204.4, 51.0, 2.4, 3.0, 5.0, k.joint);
    }
    for i in 0..6 {
        let (a, b) = (-94.0 + i as f32 * 31.0, -94.0 + (i + 1) as f32 * 31.0);
        m.hose([a, 203.6, 53.0], [b, 203.6, 53.0], 13.0 + 4.0 * s.h(40 + i), 1.2, "cable_black", W);
        m.b(b, 202.6, 53.0, 2.0, 2.2, 3.4, "brass");
    }

    // ---- the bridge
    m.joint(BRIDGE, [0.0, 202.0, 0.0], |m| {
        for q in LR {
            m.b(q * 13.0, 198.4, 0.0, 3.6, 8.0, 84.0, k.joint);
            m.b(q * 13.0, 197.6, 0.0, 6.0, 1.2, 84.0, k.plate);
            m.bolts([q * 14.8, 202.4, -36.0], [q * 14.8, 202.4, 36.0], 6, 1.9, [q, 0.0, 0.0]);
            // (it is lashed to the rail by a rib at each end)
            for z in LR {
                m.horn(&[[q * 13.0, 199.0, z * 40.0], [q * 15.0, 196.0, z * 46.0], [q * 15.0, 199.6, z * 51.4], [q * 14.0, 207.0, z * 52.4], [q * 13.0, 211.6, z * 50.6]], &[2.8, 2.6, 2.3, 1.9, 1.2], 6, k.bone, k.tint);
                let o = [q * 13.0, 211.2, z * 43.0];
                m.joint(WHEEL[(q > 0.0) as usize * 2 + (z > 0.0) as usize], o, |m| {
                    m.horn(&[[o[0], o[1], o[2] - 1.2], [o[0], o[1], o[2] + 1.2]], &[2.7], 9, "steel", W);
                    m.b(o[0] - 0.5, o[1] - 2.0, o[2] - z * 1.3, 1.0, 4.0, 0.6, "brass");
                });
                m.taper([q * 13.0, 205.6, z * 40.4], [q * 13.0, 212.6, z * 40.6], [6.0, 2.4], [4.0, 1.8], 0.0, k.plate, k.coat);
            }
        }
        for z in [-34.0f32, 34.0] {
            m.b(0.0, 199.0, z, 23.0, 6.0, 4.0, k.joint);
        }
        m.joint(LAMP, [13.0, 197.0, -36.0], |m| m.caged([13.0, 193.4, -36.0], 2.8, hx(0xFF7030), on));
        // ---- and on that a carriage, low, with the belly of what this once was: a drum, wound with rope
        m.joint(CAR, [0.0, 206.0, 0.0], |m| {
            m.b(0.0, 206.2, 0.0, 32.0, 2.6, 30.0, k.joint);
            for q in LR {
                m.taper([0.0, 207.4, q * 13.0], [0.0, 219.0, q * 13.0], [20.0, 2.2], [10.0, 2.0], 0.0, k.plate, k.coat);
                m.rib([0.0, 218.0, q * 8.0 + 6.0], 9.0, 11.0, 9.0, 1.5, 96.0, k.bone, k.tint);
                m.horn(&[[q * 14.4, 209.0, -8.0], [q * 15.6, 211.4, 0.0], [q * 14.4, 209.0, 8.0]], &[2.2, 3.2, 2.2], 7, k.plate, k.coat);
            }
            m.joint(DRUM, [0.0, 212.6, 0.0], |m| {
                m.horn(&[[0.0, 212.6, -11.6], [0.0, 212.6, 11.6]], &[5.8], 10, "cable_black", W);
                m.horn(&[[0.0, 212.6, -14.6], [0.0, 212.6, 14.6]], &[1.7], 6, "brass", OILED);
                m.b(4.8, 212.0, -14.4, 6.0, 1.2, 0.8, "brushed");
            });
            m.joint(COG, [9.4, 209.8, 15.4], |m| m.cog([9.4, 209.8, 15.4], [0.0, 0.0, 1.0], 4.6, 1.8, 9, "brass", OILED));
            m.horn(&[[9.4, 209.8, 13.0], [9.4, 209.8, 17.4]], &[1.2], 6, k.joint, W);

            // ---- what hangs on it. It hangs as a weight does
            m.joint(SWING, [0.0, TOP, 0.0], |m| {
                m.b(0.0, TOP - 0.8, 0.0, 10.0, 2.4, 10.0, k.plate);
                m.joint(ROPE, [0.0, TOP, 0.0], |m| {
                    for x in LR {
                        for z in LR {
                            m.horn(&[[x * 3.4, TOP, z * 3.4], [x * 3.4, REST + 10.4, z * 3.4]], &[0.84], 5, "cable_black", W);
                        }
                    }
                    m.horn(&[[0.0, TOP, 0.0], [0.0, REST + 10.4, 0.0]], &[1.0], 5, "cable_red", W);
                });
                m.joint(HUB, [0.0, REST, 0.0], |m| hand(m, &k, on));
            });
        });
    });
}

/// The hand of it: a body with a neck, a lens in the palm, and the fingers.
fn hand(m: &mut M, k: &Skin, on: bool) {
    let y = REST;
    m.b(0.0, y + 9.0, 0.0, 9.6, 2.2, 9.6, k.joint);
    m.spine([0.0, y + 3.0, 0.0], [0.0, y + 10.0, 0.0], 2, 4.6, [0.0, 0.0, 1.0], 0.0, k.bone, k.tint);
    m.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.0, -6.4], [6.4, -6.4], [10.0, -3.4], [10.6, 0.4], [8.4, 4.4], [4.4, 6.6], [0.0, 7.0]], 12, k.plate, k.coat);
    for i in 0..4 {
        let d = out(i * 2) * Vec3::new(1.0, 0.0, 1.0);
        let e = out(i * 2 + 1);
        let mid = ((d + e) * 0.5).normalize();
        m.horn(&[[mid.x * 3.6, y + 7.4, mid.z * 3.6], [mid.x * 8.6, y + 5.6, mid.z * 8.6], [mid.x * 11.4, y + 0.6, mid.z * 11.4], [mid.x * 10.0, y - 4.4, mid.z * 10.0]], &[1.5, 1.6, 1.3, 0.6], 6, k.bone, k.tint);
    }
    // the palm: what it looks with, and lamps round that, so that there is no shadow in there
    m.round([0.0, y - 6.0, 0.0], [0.0, y - 8.6, 0.0], 5.2, 4.8, 10, "brass", OILED);
    m.decal([[3.6, y - 8.7, -3.6], [-3.6, y - 8.7, -3.6], [-3.6, y - 8.7, 3.6], [3.6, y - 8.7, 3.6]], "lens", W);
    for i in 0..8 {
        let d = out(i) * 6.2;
        if on { m.glow(d.x, y - 8.0, d.z, 1.3, 1.0, 1.3, "lamp_white", if k.kuro { hx(0xC8F4FF) } else { hx(0xFFECD0) }) } else { m.b(d.x, y - 8.0, d.z, 1.3, 1.0, 1.3, "glass_dark") }
    }
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(LID[i], [q * 5.4, y - 8.9, 0.0], |m| m.taper([q * 5.4, y - 9.0, 0.0], [q * 0.2, y - 9.2, 0.0], [0.5, 9.0], [0.4, 9.0], 0.0, "bio_plate", W));
    }
    for (i, [a, b]) in FINGER.into_iter().enumerate() {
        let d = out(i);
        let at = |[r, h]: [f32; 2]| [d.x * r, y + h, d.z * r];
        let t = Vec3::new(-d.z, 0.0, d.x);
        let [n, tip] = bones(DRAWN[0], DRAWN[1]);
        let on_it = |p: [f32; 2], q: [f32; 2], u: f32, off: f32| {
            let (p, q) = (Vec3::from(at(p)), Vec3::from(at(q)));
            let w = (q - p).normalize_or(Vec3::NEG_Y);
            (p.lerp(q, u) + w.cross(t) * off).to_array()
        };
        m.joint(a, at(ROOT), |m| {
            let pin = |m: &mut M, c: [f32; 3], l: f32, r: f32, w: &str| m.horn(&[(Vec3::from(c) - t * l).into(), (Vec3::from(c) + t * l).into()], &[r], 7, w, W);
            pin(m, at(ROOT), 2.4, 2.4, k.joint);
            m.horn(&[at(ROOT), on_it(ROOT, n, 0.16, 0.0), on_it(ROOT, n, 0.5, 0.3), on_it(ROOT, n, 0.84, 0.0), at(n)], &[2.1, 2.9, 1.9, 2.5, 2.1], 7, k.bone, k.tint);
            m.taper(on_it(ROOT, n, 0.14, -2.3), on_it(ROOT, n, 0.82, -2.0), [3.8, 1.3], [2.4, 0.9], 0.0, k.plate, k.coat);
            // a sinew along the inside, that pulls it shut
            m.horn(&[on_it(ROOT, n, 0.04, 2.8), on_it(ROOT, n, 0.5, 3.4), on_it(ROOT, n, 0.98, 2.5)], &[0.55], 5, "cable_red", W);
            if i == 2 {
                // this one was broken, and has been set
                for q in LR {
                    let o = t * q * 2.6;
                    let (u, v) = (Vec3::from(on_it(ROOT, n, 0.22, 0.4)) + o, Vec3::from(on_it(ROOT, n, 0.80, 0.4)) + o);
                    m.horn(&[u.into(), v.into()], &[0.6], 5, "birch_planks", W);
                }
                for u in [0.30f32, 0.52, 0.72] {
                    m.horn(&[on_it(ROOT, n, u - 0.04, 0.2), on_it(ROOT, n, u + 0.04, 0.2)], &[3.5], 7, "rope_bale", W);
                }
            }
            for (id, (_, hue, long)) in HAIR.into_iter().zip(LOCKS).filter(|q| q.1.0 == i) {
                // it was somebody's, and they were pulled away from it
                let c = Vec3::from(at(n)) + t * 2.7;
                m.joint(id, c.into(), |m| {
                    m.horn(&[(c - Vec3::Y * 1.0).into(), (c + Vec3::Y * 1.0).into()], &[0.9], 5, "hair", hx(hue));
                    for (n, (x, z, l)) in [(0.5f32, 0.7f32, 1.0f32), (1.5, -0.5, 0.72), (-0.7, 0.3, 0.86), (0.2, -1.3, 0.5)].into_iter().enumerate() {
                        let curl = if n % 2 == 0 { 0.9 } else { -0.8 };
                        let p = |u: f32, o: f32| (c + Vec3::new(x * (0.3 + u) + o, -long * l * u, z * (0.3 + u) - o * 0.6)).to_array();
                        m.horn(&[p(0.0, 0.0), p(0.36, curl), p(0.72, -curl * 0.5), p(1.0, curl * 0.4)], &[0.55, 0.62, 0.46, 0.1], 4, "hair", hx(hue));
                    }
                });
            }
            m.joint(b, at(n), |m| {
                pin(m, at(n), 2.6, 2.7, k.joint);
                pin(m, at(n), 3.1, 1.1, "brass");
                m.horn(&[at(n), on_it(n, tip, 0.12, 0.0), on_it(n, tip, 0.45, -0.5), on_it(n, tip, 0.78, 0.0), at(tip)], &[1.9, 2.4, 1.7, 1.25, 0.35], 7, k.bone, k.tint);
                // worn, on the inside, as a hand is; and a nail
                m.taper(on_it(n, tip, 0.42, 1.2), on_it(n, tip, 0.86, 0.9), [2.8, 1.0], [1.6, 0.8], 0.0, "leather", hx(0x887868));
                m.horn(&[on_it(n, tip, 0.78, -1.1), on_it(n, tip, 0.95, -0.8), on_it(n, tip, 1.06, 0.5)], &[1.0, 0.75, 0.12], 5, "brushed", OILED);
                if i == 1 {
                    let w = (Vec3::from(at(tip)) - Vec3::from(at(n))).normalize_or(Vec3::NEG_Y);
                    clinging(m, k, on_it(n, tip, 0.36, -0.4).into(), [w, t, w.cross(t)]);
                }
                if i == 5 {
                    // somebody's
                    let c = on_it(n, tip, 0.34, 0.0);
                    m.horn(&[on_it(n, tip, 0.29, -0.2), on_it(n, tip, 0.40, -0.3)], &[2.8], 7, "knit", hx(0x9A3A34));
                    m.joint(SCARF, c, |m| {
                        m.taper([c[0], c[1] + 0.6, c[2]], [c[0] + 0.6, c[1] - 9.0, c[2]], [2.6, 1.2], [3.6, 0.6], 0.0, "knit", hx(0x9A3A34));
                        m.taper([c[0] + 1.0, c[1] + 0.4, c[2] + 0.6], [c[0] + 2.0, c[1] - 6.6, c[2] + 0.9], [2.4, 1.0], [3.4, 0.5], 0.0, "knit", hx(0x8A322E));
                    });
                }
            });
        });
    }
}

/// A hand that has closed round one of its fingers, and has not let go since, with what is left of a wrist. Along the finger is `by[0]`, to the side of it `by[1]`, and inward `by[2]`.
fn clinging(m: &mut M, k: &Skin, c: Vec3, by: [Vec3; 3]) {
    let p = |a: f32, b: f32, d: f32| (c + by[0] * a + by[1] * b + by[2] * d).to_array();
    let white = hx(0xF0E6DC);
    m.taper(p(-2.1, 2.6, 0.1), p(2.1, 2.7, 0.1), [1.4, 3.5], [1.4, 3.3], 0.0, "porcelain", white);
    for (i, long) in [0.9f32, 1.0, 0.94, 0.8].into_iter().enumerate() {
        let a = i as f32 * 1.12 - 1.7;
        m.horn(&[p(a, 2.6, -1.6), p(a - 0.1, 0.9, -2.7), p(a - 0.1, -1.6, -2.3), p(a, -2.5 * long, 0.2), p(a + 0.1, -1.7 * long, 2.0 * long)], &[0.62, 0.6, 0.56, 0.54, 0.4], 5, "porcelain", white);
        m.horn(&[p(a - 0.1, -1.2, -2.5), p(a - 0.1, -2.0, -2.0)], &[0.66], 5, k.joint, W);
    }
    m.horn(&[p(-1.3, 2.7, 1.5), p(-1.9, 1.5, 2.6), p(-2.1, -0.4, 2.7)], &[0.75, 0.68, 0.45], 5, "porcelain", white);
    // the wrist; and there it ends
    m.horn(&[p(1.8, 3.0, 0.4), p(3.6, 3.7, 0.7)], &[1.05], 6, k.joint, W);
    m.horn(&[p(3.2, 3.6, 0.6), p(5.0, 4.3, 0.9), p(7.4, 5.0, 1.1)], &[1.35, 1.7, 1.55], 7, "porcelain", white);
    m.horn(&[p(6.8, 4.9, 1.0), p(8.4, 5.3, 1.2)], &[0.7], 5, "steel", W);
    for (x, z, l, t) in [(-0.8f32, 0.5f32, 4.6f32, "cable_red"), (0.7, 0.6, 3.2, "cable_black"), (0.2, -0.9, 5.4, "cable_red")] {
        m.horn(&[p(7.0, 5.0 + x, 1.1 + z), p(7.4 + l * 0.5, 5.2 + x * 1.9, 1.2 + z * 1.6), p(7.4 + l, 5.0 + x * 1.5, 1.2 + z * 2.6)], &[0.34, 0.32, 0.16], 4, t, W);
    }
}

// ---------------------------------------------------------------------------------------- what it does, and in what order

fn pulls(l: &Cargo) -> bool {
    !matches!(l.sort, Sort::Loose | Sort::Metal)
}
/// Down to it, and as many tries as it takes.
fn getting_hold(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng, tries: usize) {
    let slow = if l.soul { 1.0 } else { 0.7 };
    for n in 0..tries + 1 {
        if l.soul || r.chance(0.5) {
            v.push(Beat::of(FEEL, r.below(3) as u8, r.range(2.2, 4.0) * slow));
        }
        v.push(Beat::of(CLOSE, 0, r.range(1.3, 1.9) * slow));
        v.push(Beat::of(TUG, r.below(2) as u8, r.range(1.0, 1.6) * slow));
        if n < tries {
            v.push(Beat::of(SLIP, r.below(3) as u8, r.range(1.3, 1.8)));
        }
    }
    if r.chance(0.5) {
        v.push(Beat::of(MEND, r.below(8) as u8, r.range(1.6, 2.4) * slow));
    }
}
fn lift(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !pulls(l) {
        return vec![];
    }
    let slow = if l.soul { 1.0 } else { 0.78 };
    let mut v = vec![Beat::of(COME, 0, r.range(4.6, 5.8) * slow)];
    let tries = r.below(3);
    getting_hold(&mut v, l, r, tries);
    v.push(Beat::new(PULL, r.range(3.4, 4.6) * slow));
    v.push(Beat::of(STILL, 0, r.range(2.0, 4.0) * slow));
    if l.awake && r.chance(0.8) {
        v.push(Beat::of(LOOK, r.below(2) as u8, r.range(2.4, 4.6)));
    }
    v.push(Beat::new(RAISE, r.range(1.8, 2.4)));
    v.push(Beat::new(CROSS, r.range(4.6, 6.0) * slow.max(0.85)));
    v.push(Beat::of(STILL, 1, if l.soul { r.range(4.6, 7.0) } else { 3.4 }));
    let high = tells(HOPPER.y + l.lift() + grasp(l).over);
    v.push(Beat::of(LET, high, r.range(2.0, 2.6)).does(Does::Gives(0, 1)).at(OPENS));
    v.push(Beat::of(HOME, high, r.range(3.0, 4.0)));
    v
}
fn drop_again(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !pulls(l) {
        return vec![];
    }
    let slow = if l.soul { 1.0 } else { 0.78 };
    let mut v = vec![Beat::of(COME, 0, r.range(4.6, 5.8) * slow)];
    let times = if l.awake { 1 + r.below(3) } else { 1 };
    for n in 0..times {
        if n > 0 {
            v.push(Beat::new(AGAIN, r.range(2.6, 3.6)));
        }
        let tries = r.below(2);
        getting_hold(&mut v, l, r, tries);
        v.push(Beat::new(PULL, r.range(3.0, 4.2) * slow));
        v.push(Beat::of(STILL, 0, r.range(1.4, 3.6)));
        if l.awake && r.chance(0.6) {
            v.push(Beat::of(LOOK, r.below(2) as u8, r.range(2.0, 4.0)));
        }
        // and it opens its hand, and looks after them
        let b = Beat::of(DROP, tells(clear(l) + grasp(l).over), r.range(2.8, 3.6));
        v.push(if n + 1 == times { b.does(Does::Gives(0, 0)).at(0.86) } else { b });
    }
    v.push(Beat::of(HOME, tells(clear(l) + grasp(l).over), r.range(3.4, 4.4)));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        COME | STILL | AGAIN => Touch::Waits,
        FEEL | MEND => Touch::Held,
        CLOSE => Touch::Taken,
        SLIP | LET | DROP => Touch::LetGo,
        TUG | PULL | RAISE | CROSS => Touch::Carried,
        LOOK => Touch::Looked,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How high the hand is when it opens; that goes into the number of the beat, and into that of the next. For when they are gone it has nothing else to go by.
fn tells(y: f32) -> u8 {
    ((y - 78.0) * 2.0).round().clamp(0.0, 255.0) as u8
}
fn told(b: u8) -> f32 {
    78.0 + b as f32 * 0.5
}

/// How it takes hold of that: how far over it the middle of the hand is, and where the tips of the fingers go: how far out, and how high from the hand.
struct Grasp {
    over: f32,
    out: f32,
    low: f32,
}
fn grasp(l: &Cargo) -> Grasp {
    match l.sort {
        // by the scruff, with their head inside the cage of its fingers
        Sort::Body => { let big = (l.head[0] / 12.6).max(1.0); Grasp { over: 33.0 + 3.0 * big, out: 3.0 + 0.14 * l.shoulder[0], low: -34.0 - 3.0 * big } }
        Sort::Head => Grasp { over: 32.0, out: 0.30 * l.head[1], low: -32.4 },
        Sort::Cube => Grasp { over: 24.0, out: 1.12 * l.half.x + 0.6, low: -24.0 - 0.55 * l.half.y },
        _ => Grasp { over: 32.0 + 0.3 * l.half.y, out: l.half.x.max(l.half.z) + 0.4, low: -32.0 },
    }
}
/// So high they are when nothing of them is in the heap any more.
fn clear(l: &Cargo) -> f32 {
    HEAP.y + 9.0 + if l.sort == Sort::Body { l.drop().max(38.0) } else { 44.0 }
}
/// Everything about the hand at one moment: where it would hang if it were still, and how far it is out of that, degrees, to the side and to the front.
#[derive(Clone, Copy)]
struct Hang {
    at: Vec3,
    swing: [f32; 2],
}
/// How it goes to and fro by itself, so long after somebody has let it: by the length of the rope.
fn swings(l: f32, t: f32) -> f32 {
    let w = (313.0 / l.max(16.0)).sqrt();
    (-0.55 * t).exp() * (w * t).cos()
}
fn hang(c: &Cue, l: &Cargo) -> Hang {
    let b = c.beat;
    let g = grasp(l);
    let on = HEAP + Vec3::Y * g.over;
    let up = Vec3::new(HEAP.x, clear(l) + g.over, 0.0);
    let far = HOPPER + Vec3::Y * (g.over + l.lift());
    let high = Vec3::new(HEAP.x, far.y, 0.0);
    let t = c.since();
    let still = |at: Vec3| Hang { at, swing: [0.4 * c.sway(0.23, 0.0), 0.4 * c.sway(0.19, 0.3)] };
    let near = |at: Vec3, a: f32| { let s = swings(TOP - at.y, t); Hang { at, swing: [a * s, 0.35 * a * swings(TOP - at.y, t + 0.7)] } };
    // (before it takes hold of anything it hangs quite still)
    let quiet = |at: Vec3, k: f32| Hang { at, swing: [0.4 * c.sway(0.23, 0.0) * k, 0.4 * c.sway(0.19, 0.3) * k] };
    match b.what {
        IDLE => idle(c),
        COME => {
            // along, and down, and it has to wait for itself
            let from = idle(c);
            let at = Vec3::new(from.at.x + (on.x - from.at.x) * c.from(0.02, 0.46), 0.0, from.at.z * (1.0 - c.from(0.02, 0.46)));
            let y = from.at.y + (on.y + 7.0 - from.at.y) * c.from(0.34, 0.94);
            let lag = (from.at.x - on.x).signum() * 7.0;
            let s = lag * hump((c.k - 0.02) / 0.22) - 0.8 * lag * c.from(0.24, 0.46) * swings(TOP - y, (t - 0.46 * b.secs).max(0.0)) * (1.0 - c.from(0.8, 1.0));
            Hang { at: Vec3::new(at.x, y, at.z), swing: [s, 0.0] }
        }
        FEEL => quiet(on + Vec3::new(1.2 * c.sway(0.31, 0.0), 7.0 - 2.4 * hump(c.k), 1.0 * c.sway(0.27, 0.2)) * Vec3::new(c.over(0.0, 0.2, 0.8, 1.0), 1.0, c.over(0.0, 0.2, 0.8, 1.0)), 0.0),
        CLOSE => quiet(on + Vec3::Y * 7.0 * (1.0 - c.from(0.0, 0.55)), 0.0),
        TUG => quiet(on + Vec3::Y * tug(c), 0.0),
        SLIP => quiet(on + Vec3::Y * (TUGS + (7.0 - TUGS) * c.from(0.42, 0.9) + 5.0 * hump((c.k - 0.06) / 0.4)), 0.0),
        MEND => quiet(on + Vec3::Y * TUGS, 0.0),
        PULL => {
            // slowly, and by fits, as long as the others hold them; and the last of it at once
            let k = c.k;
            let y = 0.42 * ease((k / 0.62).min(1.0)) + 0.03 * (k * 40.0).sin() * hump(k / 0.62) + 0.58 * ease(((k - 0.58) / 0.42).clamp(0.0, 1.0));
            let from = on + Vec3::Y * TUGS;
            Hang { at: from.lerp(up, y), swing: [6.0 * c.from(0.62, 1.0), 2.1 * c.from(0.62, 1.0)] }
        }
        STILL if b.arg == 0 => near(up, 6.0),
        STILL => near(far, -8.0),
        LOOK => still(up),
        RAISE => still(up.lerp(high, c.from(0.0, 1.0))),
        CROSS => {
            // it hangs back when that sets off, and runs on when it stops
            let k = c.from(0.05, 0.93);
            let back = 9.0 * hump((c.k - 0.03) / 0.40) - 8.0 * c.from(0.55, 1.0);
            Hang { at: high.lerp(far, k), swing: [back, 1.6 * c.sway(0.21, 0.0) * hump(c.k)] }
        }
        LET => still(Vec3::new(HOPPER.x, told(b.arg) + 3.0 * c.from(OPENS, 0.62), 0.0)),
        DROP => still(Vec3::new(HEAP.x, told(b.arg) + 4.0 * hump((c.k - 0.14) / 0.3), 0.0)),
        AGAIN => { let q = still(up.lerp(on + Vec3::Y * 7.0, c.from(0.10, 0.94))); Hang { swing: [q.swing[0] * (1.0 - c.k), q.swing[1] * (1.0 - c.k)], ..q } }
        HOME => {
            // (over the hopper it is never so low, and over the heap never so high)
            let y = told(b.arg);
            let from = if y > 152.0 { Vec3::new(HOPPER.x, y + 3.0, 0.0) } else { Vec3::new(HEAP.x, y, 0.0) };
            let to = idle(c);
            let at = Vec3::new(from.x + (to.at.x - from.x) * c.from(0.20, 1.0), from.y + (to.at.y - from.y) * c.from(0.0, 0.7), to.at.z * c.k);
            Hang { at, swing: [to.swing[0] * c.k + 5.0 * (from.x - to.at.x).signum() * hump((c.k - 0.2) / 0.5), to.swing[1] * c.k] }
        }
        _ => idle(c),
    }
}
/// When nobody wants anything of it, it is over whoever stands there. It takes its time over that, and it is never seen to arrive.
fn idle(c: &Cue) -> Hang {
    let roam = 58.0 * c.sway(0.013, 0.2);
    let x = c.eye.map_or(roam, |e| e.x.clamp(-78.0, 78.0) + 3.0 * c.sway(0.05, 0.0));
    let low = if c.eye.is_some() { 5.0 } else { 0.0 };
    Hang { at: Vec3::new(x, REST - low + 1.6 * c.sway(0.09, 0.0), 3.0 * c.sway(0.031, 0.4)), swing: [1.3 * c.sway(0.21, 0.0), 1.0 * c.sway(0.17, 0.35)] }
}
/// How far it draws at them before it is sure, and how far they come.
const TUGS: f32 = 4.0;
fn tug(c: &Cue) -> f32 {
    let twice = c.beat.arg == 1;
    let k = if twice { 0.7 * hump(c.k / 0.42) * (1.0 - c.from(0.40, 0.44)) + c.from(0.5, 0.94) } else { c.from(0.08, 0.94) };
    TUGS * k + 0.22 * (c.t * 34.0).sin() * hump(c.k)
}
/// How long it takes to fall that far, seconds.
fn falls(far: f32) -> f32 {
    (2.0 * far / 313.0).sqrt()
}
/// When in the beat its fingers open. (It may have to stand there with them until there is room for them below: so not a finger moves before.)
const OPENS: f32 = 0.30;
/// Is it between its fingers now?
fn has(c: &Cue) -> bool {
    match c.beat.what { TUG | MEND | PULL | STILL | LOOK | RAISE | CROSS => true, SLIP => c.k < 0.10, LET => c.k < OPENS, DROP => c.k < 0.16, _ => false }
}

const LOOSE: [f32; 2] = [5.0, -36.0];
/// Where the tip of finger `i` is: how far out, and how high, from the middle of the hand; and how far it is bent.
fn tip(c: &Cue, l: &Cargo, i: usize) -> [f32; 2] {
    let g = grasp(l);
    let b = c.beat;
    let f = i as f32;
    let mix = |a: [f32; 2], b: [f32; 2], k: f32| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
    // folded, as something folds that has given up; one of them twitches
    let twitch = 4.0 * hump(((c.t * 0.13 + f * 0.377).fract() - 0.90) / 0.06);
    let dead = [4.0 + 1.2 * c.sway(0.11, f * 0.13) + twitch, -13.0 - 1.4 * (f * 2.4).sin() - twitch * 0.8];
    // (over somebody it has uncurled a little)
    let over = [13.0 + 1.6 * c.sway(0.13, f * 0.21) + twitch, -23.0 + 1.6 * c.sway(0.10, f * 0.37)];
    let idle = if c.eye.is_some() { over } else { dead };
    let wide = [33.0 + 1.6 * c.sway(0.4, f * 0.17), -25.0 + 1.4 * c.sway(0.33, f * 0.31)];
    let shut = [g.out, g.low + 0.5 * (f * 1.7).sin()];
    // (it holds them a little less hard for as long as they are speaking)
    let hard = [shut[0] - 0.3 + 0.7 * ease((c.voice * 2.0).min(1.0)), shut[1]];
    match b.what {
        IDLE => idle,
        COME => mix(idle, wide, c.from(0.30 + 0.02 * f, 0.62 + 0.02 * f)),
        AGAIN => wide,
        FEEL => {
            let on = c.over(0.0, 0.22, 0.80, 1.0);
            // each by itself, here and there: on the crown, down the cheek, under the jaw. Or all of them at once, as one drums; or one alone
            let (r, h) = match b.arg {
                0 => { let u = (c.t * 0.9 + f * 0.31).fract(); (g.out + 7.0 + 5.0 * (c.t * 1.1 + f * 1.9).sin(), g.low + 9.0 + 7.0 * (c.t * 0.8 + f * 2.7).sin() + 2.6 * hump(u / 0.4)) }
                1 => { let u = (c.t * 0.8 - f / 8.0).rem_euclid(1.0); (g.out + 9.0 - 3.4 * hump(u / 0.3), g.low + 5.0) }
                _ => if i == 7 { (g.out + 5.4 + 2.0 * (c.t * 1.7).sin(), g.low + 12.0 + 8.0 * (c.t * 1.2).cos()) } else { (g.out + 15.0 + 1.5 * c.sway(0.3, f * 0.2), g.low + 8.0) },
            };
            mix(wide, [r, h], on)
        }
        CLOSE => mix(wide, shut, c.from(0.12 + 0.035 * ((i * 3) % 8) as f32, 0.62 + 0.04 * ((i * 3) % 8) as f32)),
        // up over the chin, and off
        SLIP => { let k = ease(((c.k - 0.04 - 0.012 * f) / 0.12).clamp(0.0, 1.0)); mix(mix(hard, [g.out + 5.5 + 2.5 * (f * 2.1).sin(), g.low + 12.0], k), wide, c.from(0.44, 0.92)) }
        MEND => {
            // one after another they let go, and take hold a little further round
            let mine = ((i + b.arg as usize) % 8) as f32 / 8.0;
            let k = hump((c.k - mine * 0.80) / 0.20);
            [hard[0] + 6.0 * k, hard[1] - 2.0 * k]
        }
        TUG | PULL | STILL | RAISE | CROSS => hard,
        LOOK if b.arg == 1 && i == 7 => { let k = c.over(0.12, 0.32, 0.70, 0.92); [hard[0] + 4.6 * k + 0.8 * k * (c.t * 2.2).sin(), hard[1] + 13.0 * k + 3.0 * k * (c.t * 1.3).sin()] }
        LOOK => hard,
        // (how hard it held them it does not know any more a moment later: so it is the same for everybody by then)
        LET => mix(mix(hard, LOOSE, c.from(0.0, OPENS * 0.8)), wide, c.from(OPENS + 0.01 * f, 0.62)),
        DROP => mix(hard, wide, ease(((c.k - 0.10 - 0.004 * f) / 0.14).clamp(0.0, 1.0))),
        HOME => mix(wide, idle, c.from(0.10 + 0.04 * f, 0.6 + 0.05 * f)),
        _ => idle,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.filter(pulls).unwrap_or(Cargo::only_head());
    let b = c.beat;
    let h = hang(c, &l);
    // ---- the bridge and the carriage; and what is on the rope hangs, and swings
    j.slide(BRIDGE, Vec3::X * h.at.x);
    for id in WHEEL {
        j.turn(id, Vec3::Z, -(h.at.x / 2.7).to_degrees());
    }
    j.slide(CAR, Vec3::Z * h.at.z);
    j.turn(SWING, Vec3::Z, h.swing[0]).turn(SWING, Vec3::X, h.swing[1]);
    let down = REST - h.at.y;
    j.size(ROPE, Vec3::new(1.0, (TOP - REST - 10.4 + down) / (TOP - REST - 10.4), 1.0));
    j.slide(HUB, Vec3::NEG_Y * down);
    // (what hangs on the end of a rope is always a little behind the rope)
    j.turn(HUB, Vec3::Z, -0.35 * h.swing[0]).turn(HUB, Vec3::X, -0.35 * h.swing[1]);
    let free = match b.what { IDLE => 1.0, COME => 1.0 - c.from(0.0, 0.42), HOME => c.from(0.3, 1.0), _ => 0.0 };
    if free > 0.0 {
        j.turn(HUB, Vec3::Y, 40.0 * c.sway(0.017, 0.3) * free);
        if let Some(e) = c.eye {
            j.aim(HUB, Vec3::NEG_Y, e, 0.30 * free);
        }
    }
    j.turn(DRUM, Vec3::Z, (down / 5.8).to_degrees()).turn(COG, Vec3::Z, -(down / 4.6).to_degrees());
    j.turn(LAMP, Vec3::Y, c.t * 190.0);
    // ---- the fingers, each by itself
    for (i, [a, z]) in FINGER.into_iter().enumerate() {
        let d = out(i);
        let axis = Vec3::new(-d.z, 0.0, d.x);
        let [r, y] = tip(c, &l, i);
        let [u, v] = bent(r, y);
        let (u, v) = (u - DRAWN[0], v - DRAWN[1]);
        j.turn(a, axis, u).turn(z, axis, v - u);
    }
    j.face(SCARF, Quat::from_rotation_x(0.10 * c.sway(0.31, 0.0)) * Quat::from_rotation_z(0.14 * c.sway(0.23, 0.2) - 0.02 * h.swing[0]), 1.0);
    for (i, id) in HAIR.into_iter().enumerate() {
        let f = i as f32 * 0.31;
        j.face(id, Quat::from_rotation_x(0.09 * c.sway(0.27, f) + 0.02 * h.swing[1]) * Quat::from_rotation_z(0.10 * c.sway(0.21, f + 0.2) - 0.03 * h.swing[0]), 1.0);
    }
    // ---- the lens in the palm: it blinks, and when it has let go of somebody it is wide open
    let shut = hump(((c.t * 0.21).fract() - 0.95) / 0.05);
    let rest = if c.eye.is_none() { 0.74 } else { 0.30 };
    let lid = match b.what { IDLE => rest, COME => rest + (0.30 - rest) * c.from(0.0, 0.3), HOME => 0.30 + (rest - 0.30) * c.k, LOOK | DROP => 0.0, _ => 0.30 };
    let lid = lid * (1.0 - ease((c.voice * 2.0).min(1.0)));
    let lid = lid + (1.0 - lid) * shut;
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(LID[i], Vec3::Z, q * 104.0 * (1.0 - lid));
    }
}

/// Where whoever it is is, and which way they hang: in the heap up to the neck, or between its fingers, or on the way down again.
fn whom(c: &Cue, j: &Joints, l: &Cargo) -> (Vec3, Quat) {
    let g = grasp(l);
    let b = c.beat;
    if has(c) {
        let m = j.at(HUB);
        return (m.transform_point3(Vec3::new(0.0, REST - g.over, 0.0)), Quat::from_mat3a(&m.matrix3).normalize());
    }
    match b.what {
        // it has gone out of its fingers, and falls the little way it had come
        SLIP => (HEAP + Vec3::Y * TUGS * (1.0 - ((c.k - 0.10) * b.secs / falls(TUGS)).min(1.0).powi(2)), Quat::IDENTITY),
        DROP => {
            let from = clear(l) + 0.6;
            let t = (c.k - 0.16) * b.secs;
            (Vec3::new(HEAP.x, (from - 156.5 * t * t).max(HEAP.y), 0.0), Quat::IDENTITY)
        }
        LET => (HOPPER + Vec3::Y * l.lift(), Quat::IDENTITY),
        HOME if told(b.arg) > 152.0 => (HOPPER + Vec3::Y * l.lift(), Quat::IDENTITY),
        _ => (HEAP, Quat::IDENTITY),
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(pulls)?;
    if hand != 0 {
        return None;
    }
    let (at, turn) = whom(c, j, &l);
    let b = c.beat;
    let h = hang(c, &l);
    let held = has(c);
    let sway = if held { [-0.9 * h.swing[1], 1.3 * h.swing[0]] } else { [0.0; 2] };
    let shake = match b.what { TUG => 0.25 * hump(c.k), PULL => 0.18 * c.over(0.0, 0.1, 0.5, 0.7), DROP => 0.5 * hump((c.k - 0.16) / 0.4), _ => 0.0 };
    let mut g = Grip { at: place(at, turn), held: Held { sway, shake, ..Held::hung() } };
    // whoever is afraid and has hands has them on the fingers of it
    if l.sort == Sort::Body && l.awake && matches!(b.what, STILL | LOOK | RAISE | CROSS) {
        let k = if b.what == STILL && b.arg == 0 { c.from(0.1, 0.4) } else { 1.0 };
        for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|s| l.has(s.1)) {
            let low = Vec3::new(s.side() * (l.shoulder[0] + 1.6), -l.shoulder[1] - l.arm * 0.94, 0.0);
            let up = Vec3::new(s.side() * 6.6, 7.0 + 0.6 * c.sway(0.4, i as f32 * 0.4), -4.6);
            g.held.at[i] = Some(low.lerp(up, k) + Vec3::new(s.side() * 5.0, 0.0, -5.0) * hump(k));
        }
    }
    Some(g)
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let palm = j.point(HUB, [0.0, REST - 14.0, 0.0]);
    let busy = !c.is(IDLE);
    out.push(Fx { what: Stuff::Glow, at: palm, way: Vec3::X * if busy { 84.0 } else { 70.0 }, much: if busy { 0.75 } else { 0.4 }, hue: 0xFFF0D8 });
    let lamp = j.pivot(LAMP) - Vec3::Y * 4.0;
    out.push(Fx { what: Stuff::Glow, at: lamp, way: Vec3::X * 90.0, much: if busy { 0.35 + 0.25 * (c.t * 6.6).sin() } else { 0.2 }, hue: 0xFF7038 });
    let Some(l) = c.load.filter(pulls) else { return };
    let b = c.beat;
    let mut puff = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| if much > 0.01 { out.push(Fx { what, at, way, much, hue }) };
    let heap = HEAP - Vec3::Y * 8.0;
    match b.what {
        CLOSE => puff(Stuff::Dust, heap, Vec3::Y * 12.0, 0.5 * hump(c.k), 0x8A8078),
        // small stuff runs down after them
        TUG | PULL => {
            let k = if b.what == TUG { 0.4 * hump(c.k) } else { c.over(0.0, 0.1, 0.55, 0.75) };
            puff(Stuff::Dust, heap, Vec3::Y * 18.0, 0.8 * k, 0x8A8078);
            puff(Stuff::Shards, heap + Vec3::Y * 6.0, Vec3::new(14.0, 4.0, -20.0), k, 0x9A9488);
        }
        SLIP if c.k > 0.08 => puff(Stuff::Dust, heap, Vec3::new(0.0, 16.0, -8.0), 1.0 - c.k, 0x8A8078),
        DROP => {
            let u = (c.k - 0.16) * b.secs - falls(clear(&l) - HEAP.y);
            if (0.0..0.9).contains(&u) {
                puff(Stuff::Dust, heap, Vec3::Y * 34.0, 2.2 * (1.0 - u / 0.9), 0x8A8078);
                puff(Stuff::Shards, heap + Vec3::Y * 6.0, Vec3::new(6.0, 30.0, -26.0), 1.4 * (1.0 - u / 0.9), 0x9A9488);
            }
        }
        STILL | LOOK | RAISE | CROSS => puff(Stuff::Drip, whom(c, j, &l).0 - Vec3::Y * if l.sort == Sort::Body { l.drop() } else { 8.0 }, Vec3::NEG_Y * 40.0, 0.2, 0x1A1210),
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME => &[Heard(0.02, "trolley", 0.6), Heard(0.34, "rumble", 0.4), Heard(0.46, "bump", 0.4), Heard(0.48, "chain_taut", 0.3), Heard(0.94, "click", 0.3)],
        FEEL => match b.arg { 1 => &[Heard(0.24, "tick", 0.4), Heard(0.34, "tick", 0.4), Heard(0.44, "tick", 0.4), Heard(0.54, "tick", 0.4), Heard(0.64, "tick", 0.4), Heard(0.74, "tick", 0.4)], _ => &[Heard(0.15, "servo", 0.3), Heard(0.40, "cloth", 0.4), Heard(0.70, "cloth", 0.3)] },
        CLOSE => &[Heard(0.10, "hydraulic", 0.5), Heard(0.70, "clamp", 0.6), Heard(0.80, "clamp", 0.5), Heard(0.90, "clamp", 0.5)],
        TUG => &[Heard(0.10, "chain_taut", 0.6), Heard(0.50, "strain", 0.5)],
        SLIP => &[Heard(0.06, "screech", 0.4), Heard(0.16, "bump", 0.5), Heard(0.20, "gravel", 0.4), Heard(0.50, "servo", 0.4)],
        MEND => &[Heard(0.10, "click", 0.4), Heard(0.24, "click", 0.4), Heard(0.38, "click", 0.4), Heard(0.52, "click", 0.4), Heard(0.66, "click", 0.4), Heard(0.80, "click", 0.4)],
        PULL => &[Heard(0.03, "rumble", 0.4), Heard(0.20, "strain", 0.6), Heard(0.40, "gravel", 0.5), Heard(0.60, "pop", 0.5), Heard(0.66, "gravel", 0.4)],
        STILL => &[Heard(0.08, "chain_taut", 0.3), Heard(0.40, "chain_taut", 0.2), Heard(0.72, "tick", 0.2)],
        LOOK => &[Heard(0.05, "aperture", 0.5), Heard(0.85, "aperture", 0.4)],
        RAISE => &[Heard(0.03, "rumble", 0.4), Heard(0.95, "bump", 0.3)],
        CROSS => &[Heard(0.03, "trolley", 0.7), Heard(0.93, "bump", 0.5), Heard(0.95, "chain_taut", 0.4)],
        LET => &[Heard(0.28, "clamp", 0.6), Heard(0.32, "hydraulic", 0.4)],
        DROP => &[Heard(0.10, "clamp", 0.7), Heard(0.40, "drop_in", 0.8), Heard(0.43, "gravel", 0.7), Heard(0.70, "aperture", 0.4)],
        AGAIN => &[Heard(0.08, "rumble", 0.4), Heard(0.94, "click", 0.3)],
        HOME => &[Heard(0.04, "rumble", 0.35), Heard(0.22, "trolley", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::MAGNET,
    draw: frame,
    calls: "the claw",
    says: "It picks them out of the heap, one at a time, and if one slips it tries again. There is a scarf on it that nobody has been able to reach.",
    ways: &[
        Way { calls: "lift", says: "Out of the heap by the scruff, across, and over the hopper of the next. It waits until they hang still.", plan: lift },
        Way { calls: "drop it again", says: "It draws them half way up, and holds them there, and opens its hand. It may do that more than once.", plan: drop_again },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("hum_coil", 0.2)),
    places: 0,
    ports: &[Port { at: [-70.0, 14.0, 0.0], way: [0.0, 1.0, 0.0] }, Port { at: [70.0, 140.0, 0.0], way: [1.0, 0.0, 0.0] }],
    solid: &[],
}];
