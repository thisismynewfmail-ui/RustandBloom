//! Where the heads are kept.
//!
//! Forty of them, in five rings of eight, round a column as thick as a tree, and most of them are on. There is nothing else to be done with them until
//! somebody wants one. The rings turn, and so slowly that nobody sees it: one only notices, after a time, that a face is not there any more that was looking
//! at one just now, and that there is another. Behind them a small arm goes from neck to neck, all day, and gives each of them what it needs for the next half minute.
//!
//! Round the outside of it, on a rail, goes a mast, and on that is a hand that is strung like a cat's cradle, for one does not like to put marks on them.
//! It brings the new ones. Before it puts one in its place it carries it past the others, close to, with its face to theirs, so that they
//! know each other. Nobody has told it to do that.
//!
//! What there is to be afraid of is that they have had time to get to know each other.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats: one is brought
const COME: u8 = 1;
const TAKE: u8 = 2;
const LOOK: u8 = 3;
const CARRY: u8 = 4;
const MEET: u8 = 5;
const SET: u8 = 6;
const AGAIN: u8 = 7;
const STRAIGHT: u8 = 8;
const FEED: u8 = 9;
const OFF: u8 = 10;
const STROKE: u8 = 11;
const HOME: u8 = 12;
// ---- one is fetched
const GO: u8 = 13;
const GRIP: u8 = 14;
const PULL: u8 = 15;
const OUT: u8 = 16;
const PART: u8 = 17;
const DOWN: u8 = 18;
const GIVE: u8 = 19;
const LEAVE: u8 = 20;
// ---- and they are told to be quiet
const HUSH: u8 = 21;
const DARK: u8 = 22;
const KNOCK: u8 = 23;
const RISE: u8 = 24;

// ---- the joints
const RING: [u8; 5] = [1, 2, 3, 4, 5];
/// three bands to a ring, one behind another when they are up; the last of them goes down furthest
const LID: [[u8; 3]; 5] = [[10, 11, 12], [13, 14, 15], [16, 17, 18], [19, 20, 21], [22, 23, 24]];
const LAMP: [u8; 5] = [30, 31, 32, 33, 34];
/// what goes from neck to neck behind them, and what it puts in there
const NURSE: [u8; 5] = [40, 41, 42, 43, 44];
const TEAT: [u8; 5] = [45, 46, 47, 48, 49];
const PINION: u8 = 50;
/// two bags, that swell and sink; and the hands of two dials
const LUNG: [u8; 2] = [52, 53];
const NEEDLE: [u8; 2] = [54, 55];
const MAST: u8 = 60;
const CAR: u8 = 61;
const WEIGHT: u8 = 62;
const ARM: [u8; 3] = [63, 64, 65];
/// the hoop, that turns in the hand; its two halves; and a finger on each for the temples
const HOOP: u8 = 66;
const HALF: [u8; 2] = [67, 68];
const PAD: [u8; 2] = [69, 70];
const EYE: u8 = 71;
const BRUSH: [u8; 3] = [72, 73, 74];
const WHEEL: [u8; 2] = [75, 76];

/// How far out they sit; how high the ends of the lowest necks are, and so much higher from one ring to the next.
const SEAT: f32 = 35.0;
const LOW: f32 = 30.0;
const STEP: f32 = 34.5;
/// How far out the mast goes round.
const TRACK: f32 = 57.0;
/// Where one stands on the belt.
const PORT: Vec3 = Vec3::new(0.0, 28.0, -78.0);
/// So far from the wrist to the middle of the hoop, and so much over the end of a neck; and how wide the hoop is.
const PALM: f32 = 12.5;
const NECKED: f32 = 1.2;
const WIDE: f32 = 9.6;
/// The carriage as it is drawn.
const CAR0: f32 = 100.0;

fn height(ring: usize) -> f32 {
    LOW + STEP * ring as f32
}
/// So many degrees to the right of the front, seen from above; and which way it goes on from there.
fn way(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}
fn along(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(c, 0.0, s)
}
fn spot(a: f32, out: f32, y: f32) -> [f32; 3] {
    (way(a) * out + Vec3::Y * y).to_array()
}
/// The same as the mast has it, where it stands when it is drawn, at the back: so far along the way it goes, so high, so far out.
fn aft(on: f32, y: f32, out: f32) -> [f32; 3] {
    [-on, y, out]
}
/// The nearest way round.
fn wrap(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
/// So many whole turns more, and the way from there to here is the shorter one.
fn whole(from: f32, to: f32) -> f32 {
    wrap(to - from) - (to - from)
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let warm = if k.kuro { hx(0x9CCCE8) } else { hx(0xE0B880) };
    // ---- the foot of it, and a rail round that
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[62.4, 0.0], [62.4, 2.6], [60.6, 4.4], [52.6, 4.4], [50.0, 9.0], [44.0, 11.0], [24.0, 14.0], [19.0, 24.0]], 24, k.plate, k.coat);
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[58.6, 4.0], [58.6, 7.0], [55.4, 7.0], [55.4, 4.0]], 24, "brushed", OILED);
    m.ring(10, 56.9, |m, x, z, a| m.r(x, 5.4, z, 4.0, 2.6, 5.6, [0.0, a, 0.0], k.joint, W));
    // it has roots: every other one of them bone
    for i in 0..8 {
        let a = i as f32 * 45.0 + 22.5;
        m.horn(&[spot(a, 14.0, 23.0), spot(a, 23.0, 19.4), spot(a, 36.0, 17.6), spot(a, 47.0, 12.4), spot(a, 52.4, 4.6)], &[4.0, 3.2, 2.6, 2.4, 1.8], 5, k.bone, k.tint);
        let (b, r) = (a + 16.0 + 14.0 * s.h(20 + i), 1.7 + 1.1 * s.h(30 + i));
        m.horn(&[spot(b - 9.0, 13.0, 22.0), spot(b - 4.0, 24.0, 17.2), spot(b + 5.0, 37.0, 14.4), spot(b + 3.0, 47.6, 8.0)], &[r * 1.2, r, r, r], 5, if i % 3 == 0 { "bio_conduit" } else { k.hose }, if i % 3 == 0 { W } else { hx(0x5A5A62) });
    }

    // ---- the tree: three rows of vertebrae back to back, and what runs up between them
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[13.0, 18.0], [13.0, 200.0]], 9, "bio_conduit", W);
    for i in 0..3 {
        let a = i as f32 * 120.0;
        m.spine(spot(a, 13.0, 20.0), spot(a, 13.0, 200.0), 17, 5.9, way(a).to_array(), 0.0, k.bone, k.tint);
        for q in LR {
            let b = a + 60.0 + q * 17.0;
            m.horn(&[spot(b, 14.0, 18.0), spot(b + q * 8.0, 15.4, 50.0), spot(b + q * 3.0, 15.8, 82.0), spot(b - q * 5.0, 15.0, 112.0), spot(b + q * 4.0, 15.8, 146.0), spot(b + q * 8.0, 15.2, 172.0), spot(b, 14.0, 200.0)], &[2.1], 5, k.hose, RUB);
        }
        // something in there is lit, and it is not the lamps
        for r in 0..5 {
            let y = height(r) + 9.0;
            m.horn(&[spot(a + 60.0, 13.4, y - 9.0), spot(a + 60.0, 15.4, y - 1.0), spot(a + 60.0, 13.4, y + 11.0)], &[0.8, 2.4, 0.7], 5, if on { "bio_sac" } else { "bio_vein" }, hx(0x5A3028));
        }
    }

    // ---- the rings
    for r in 0..5 {
        ring(m, s, &k, r, on, warm);
    }

    // ---- what is over it: a cap, ribs like those of an umbrella, and the other rail
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[14.0, 196.0], [22.0, 200.5], [19.0, 205.0], [9.0, 208.0], [0.0, 208.0]], 12, k.plate, k.coat);
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[58.6, 201.0], [58.6, 204.0], [55.4, 204.0], [55.4, 201.0], [58.6, 201.0]], 24, "brushed", OILED);
    for i in 0..8 {
        let a = 22.5 + i as f32 * 45.0;
        m.horn(&[spot(a, 14.0, 199.0), spot(a, 28.0, 205.4), spot(a, 44.0, 206.0), spot(a, 57.0, 203.0)], &[3.4, 2.5, 2.0, 2.4], 6, k.bone, k.tint);
        m.horn(&[spot(a, 30.0, 205.0), spot(a, 26.0, 200.0), spot(a, 17.0, 192.0)], &[1.0, 1.4, 1.0], 5, k.joint, W);
        if i % 2 == 0 {
            m.hose(spot(a + 4.0, 20.0, 204.0), spot(a + 41.0, 53.0, 202.0), 5.0 + 5.0 * s.h(40 + i), 1.1, k.hose, RUB);
        }
    }

    // ---- what makes it turn: a wheel lying on its side under the lowest ring, and one that drives it
    let at = Vec3::from(spot(152.0, 45.0, 0.0));
    m.round([at.x, 9.0, at.z], [at.x, 15.0, at.z], 5.6, 5.0, 9, "greeble_dark", W);
    m.joint(PINION, [at.x, 22.0, at.z], |m| {
        m.round([at.x, 14.0, at.z], [at.x, 24.6, at.z], 1.4, 1.4, 6, "brushed", W);
        m.cog([at.x, 22.0, at.z], [0.0, 1.0, 0.0], 5.0, 3.0, 9, "brass", OILED);
    });

    // ---- the mast, that goes round
    m.joint(MAST, [0.0; 3], |m| mast(m, &k, on, warm));
    corners(m, s, &k, on);
}

/// One ring: a vertebra with eight wings, a cup on the end of each; ribs between them, and over their heads a lamp that goes all the way round, and what comes down.
fn ring(m: &mut M, s: &Look, k: &Skin, r: usize, on: bool, warm: Rgb) {
    let y = height(r);
    m.joint(RING[r], [0.0, y, 0.0], |m| {
        m.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[17.0, -9.0], [24.0, -8.4], [26.4, -5.4], [24.0, -2.4], [17.0, -2.0]], 10, k.bone, k.tint);
        if r == 0 {
            // (the lowest is turned, and takes the others with it)
            m.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[33.6, -9.4], [39.0, -9.4], [39.0, -6.6], [33.6, -6.6], [33.6, -9.4]], 16, "brass", OILED);
            for i in 0..24 {
                let a = i as f32 * 15.0;
                m.taper(spot(a, 38.6, y - 8.0), spot(a, 41.8, y - 8.0), [4.4, 2.6], [2.4, 2.2], 0.0, "brass", OILED);
            }
        }
        for i in 0..8 {
            let a = i as f32 * 45.0;
            // the wing, and the cup
            m.horn(&[spot(a, 23.0, y - 5.4), spot(a, 29.0, y - 6.6), spot(a, SEAT, y - 4.0)], &[2.7, 1.9, 2.8], 5, k.bone, k.tint);
            m.round(spot(a, SEAT, y - 4.4), spot(a, SEAT, y - 0.2), 2.8, 4.4, 6, k.joint, W);
            let c = Vec3::from(spot(a, SEAT, y - 0.12));
            m.mat(c.x, c.y, c.z, 4.6, 4.6, -a, "copper", W);
            // what it is fed by, let hang
            m.horn(&[spot(a - 5.0, 34.0, y - 3.6), spot(a - 7.0, 31.0, y - 9.6), spot(a - 6.0, 24.6, y - 7.0)], &[0.8], 3, "cable_black", W);
            // a rib to each side of them, that does not touch
            // (one of them has been broken, and somebody has put in a length of pipe)
            let b = a + 22.5;
            let pipe = s.h(500 + (r * 8 + i) as i64) < 0.07;
            m.horn(&[spot(b, 23.0, y - 6.0), spot(b, 34.0, y - 7.4), spot(b, 42.0, y - 2.0), spot(b, 43.4, y + 9.0), spot(b, 41.8, y + 21.6)], &if pipe { [1.4; 5] } else { [2.3, 2.0, 1.8, 1.4, 1.0] }, 4, if pipe { "brushed" } else { k.bone }, if pipe { OILED } else { k.tint.scale(0.95) });
        }
        // ---- over them
        m.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[39.4, 24.0], [39.4, 21.4], [43.8, 21.4], [43.8, 31.0]], 16, k.joint, W);
        m.joint(LAMP[r], [0.0, y + 22.0, 0.0], |m| {
            for n in 0..16 {
                // (nobody has got round to those two)
                let lit = on && s.h(400 + (r * 16 + n) as i64) > 0.14;
                let at = |a: usize, r: f32, h: f32| Vec3::from(spot(a as f32 * 22.5, r, y + h));
                m.glow = lit;
                let v = [[at(n + 1, 42.6, 21.8), at(n + 1, 42.0, 20.7), at(n, 42.0, 20.7), at(n, 42.6, 21.8)], [at(n + 1, 42.0, 20.7), at(n + 1, 40.4, 20.9), at(n, 40.4, 20.9), at(n, 42.0, 20.7)]];
                m.faces((at(n, 41.4, 21.2) + at(n + 1, 41.4, 21.2)) * 0.5, Vec3::new(5.0, 0.6, 5.0), Quat::IDENTITY, if lit { "lamp_white" } else { "glass_dark" }, if lit { warm } else { W }, v.map(|p| (p, 0.0)));
                m.glow = false;
            }
        });
        for (i, id) in LID[r].into_iter().enumerate() {
            m.joint(id, [0.0, y, 0.0], |m| {
                scales(m, y, 48.6 - i as f32 * 1.2, 23.6 - i as f32 * 1.1, if s.tier == 0 { "rust_plate" } else { "bio_plate" }, if s.tier == 0 { hx(0x9A8878) } else { hx(0xD0C8C8) }.scale(1.0 - 0.14 * i as f32));
                if i == 0 {
                    // whose place it is
                    for n in 0..8 {
                        let a = n as f32 * 45.0;
                        let c = Vec3::from(spot(a, 48.0, y + 25.2));
                        m.pic(c.x, c.y, c.z, 6.6, 4.4, [21.6, -a, 0.0], if s.h(60 + (r * 8 + n) as i64) < 0.2 { "paper" } else { "label" }, hx(0xD8CCB0));
                    }
                }
            });
        }
        // ---- the small one behind them: it bends over them from the back, and has a light on its brow
        m.joint(NURSE[r], [0.0, y, 0.0], |m| {
            m.taper(spot(0.0, 21.0, y - 1.7), spot(0.0, 28.6, y - 1.7), [6.4, 2.0], [4.4, 1.4], 0.0, "brass", OILED);
            m.horn(&[spot(0.0, 25.0, y - 1.4), spot(-8.0, 23.0, y + 6.0), spot(-6.0, 22.4, y + 13.0), spot(0.0, 24.0, y + 17.6)], &[1.6, 1.2, 1.0, 1.8], 4, "cast_black", W);
            m.joint(TEAT[r], spot(0.0, 24.0, y + 17.6), |m| {
                m.horn(&[spot(0.0, 22.0, y + 18.0), spot(0.0, 26.8, y + 17.0), spot(0.0, 28.2, y + 9.0), spot(0.0, 29.0, y + 2.6)], &[1.0, 1.8, 0.8, 0.25], 4, "brushed", OILED);
                let c = spot(0.0, 28.0, y + 17.8);
                if on { m.glow(c[0], c[1] - 0.5, c[2], 1.6, 1.1, 1.6, "lamp_white", k.eye) } else { m.b(c[0], c[1] - 0.5, c[2], 1.6, 1.1, 1.6, "glass_dark") }
            });
        });
    });
}

/// Eight scales side by side all the way round, each with a keel down the middle of it that hangs a little lower than its edges.
fn scales(m: &mut M, y: f32, out: f32, low: f32, t: &str, c: Rgb) {
    let at = |a: f32, r: f32, h: f32| Vec3::from(spot(a, r, y + h));
    let mut v = vec![];
    for i in 0..16 {
        let (a, b) = (i as f32 * 22.5, (i + 1) as f32 * 22.5);
        // (every other corner is a keel)
        let foot = |n: usize, a: f32| if n & 1 == 0 { at(a, out + 1.0, low - 1.6) } else { at(a, out - 0.8, low + 0.6) };
        let head = |n: usize, a: f32| if n & 1 == 0 { at(a, out - 3.2, low + 9.0) } else { at(a, out - 4.0, low + 9.0) };
        let (p, q) = (foot(i + 1, b), foot(i, a));
        v.push(([head(i + 1, b), p, q, head(i, a)], 0.0));
        let back = |p: Vec3| p - Vec3::new(p.x, 0.0, p.z).normalize_or(Vec3::X) * 2.2 + Vec3::Y * 0.5;
        v.push(([p, back(p), back(q), q], 0.0));
    }
    m.faces(Vec3::Y * (y + low + 4.0), Vec3::new(out, 5.0, out), Quat::IDENTITY, t, c, v);
}

/// What goes round on the two rails: two rods with bones between them, a carriage, and all that is on it.
fn mast(m: &mut M, k: &Skin, on: bool, warm: Rgb) {
    for q in LR {
        m.horn(&[aft(q * 4.0, 8.0, TRACK), aft(q * 3.6, 30.0, TRACK), aft(q * 3.6, 104.0, TRACK), aft(q * 3.6, 178.0, TRACK), aft(q * 4.0, 200.0, TRACK)], &[2.4, 1.5, 1.7, 1.5, 2.2], 6, k.bone, k.tint);
        m.joint(WHEEL[(q > 0.0) as usize], aft(q * 6.0, 9.6, TRACK), |m| {
            m.round(aft(q * 6.0, 9.6, TRACK - 2.2), aft(q * 6.0, 9.6, TRACK + 2.2), 2.7, 2.7, 9, k.joint, W);
            m.round(aft(q * 6.0, 9.6, TRACK - 2.6), aft(q * 6.0, 9.6, TRACK + 2.6), 0.9, 0.9, 5, "brass", W);
        });
    }
    m.taper(aft(0.0, 9.0, TRACK), aft(0.0, 18.0, TRACK), [18.0, 6.0], [10.0, 5.0], 0.0, k.plate, k.coat);
    m.taper(aft(0.0, 201.4, TRACK), aft(0.0, 192.0, TRACK), [14.0, 5.4], [9.0, 4.6], 0.0, k.plate, k.coat);
    for i in 0..12 {
        let y = 26.0 + i as f32 * 14.0;
        m.taper(aft(-4.2, y, TRACK), aft(4.2, y, TRACK), [2.6, 2.0], [2.6, 2.0], 0.0, k.bone, k.tint.scale(0.92));
        m.taper(aft(0.0, y + 0.6, TRACK + 0.8), aft(0.0, y - 2.6, TRACK + 4.4), [2.0, 2.0], [0.5, 0.5], 0.0, k.bone, k.tint.scale(0.88));
    }
    // a motor, and a rope that goes up over a wheel and down again to the weight
    m.round(aft(-1.0, 14.0, TRACK + 1.0), aft(-10.0, 14.0, TRACK + 1.0), 3.6, 3.2, 8, "greeble_dark", W);
    m.bar(aft(1.2, 16.0, TRACK - 0.4), aft(1.2, 196.0, TRACK - 0.4), 0.8, "cable_black", W);
    m.bar(aft(-1.4, 16.0, TRACK + 1.4), aft(-1.4, 196.0, TRACK + 1.4), 0.8, "cable_black", W);
    m.joint(WEIGHT, aft(-0.4, 108.0, TRACK + 3.0), |m| {
        // (it looks like something that is going to hatch)
        let at = |y: f32| aft(-0.4, y, TRACK + 2.4);
        m.horn(&[at(120.0), at(117.0), at(110.0), at(101.0), at(96.0)], &[0.7, 2.2, 3.2, 2.7, 0.8], 7, "ribbed", hx(0xC8B8A8));
    });
    m.joint(CAR, aft(0.0, CAR0, TRACK), |m| {
        let y = CAR0;
        m.taper(aft(0.0, y - 9.0, TRACK - 1.4), aft(0.0, y + 9.0, TRACK - 1.4), [13.0, 5.0], [11.0, 5.6], 0.0, k.plate, k.coat);
        m.bolts(aft(-4.6, y - 6.6, TRACK - 4.0), aft(4.6, y - 6.6, TRACK - 4.0), 3, 1.2, [0.0, 0.0, -1.0]);
        m.round(aft(-7.0, y + 6.6, TRACK), aft(7.0, y + 6.6, TRACK), 1.9, 1.9, 7, "brushed", W);
        m.horn(&[aft(4.0, y, TRACK), aft(8.4, y, TRACK)], &[4.2, 3.4], 8, k.joint, W);
        // ---- the arm, and the hand
        let (a, b, c) = (aft(8.4, y, TRACK), aft(9.6, y + 19.6, TRACK + 3.6), aft(12.0, y + NECKED, TRACK + 5.0));
        m.limbed(ARM, [a, b, c], 2.5, k, |m| hand(m, k, c));
        // ---- what it looks with: a lamp with a lens in the middle of it
        let e = aft(-1.0, y + 14.0, TRACK - 3.0);
        m.horn(&[aft(1.0, y + 7.0, TRACK - 1.0), aft(1.4, y + 12.0, TRACK + 1.4), e], &[1.4, 1.1, 1.2], 5, k.hose, RUB);
        m.joint(EYE, e, |m| {
            let at = |z: f32| [e[0], e[1], e[2] + z];
            m.round(at(1.6), at(-2.0), 1.8, 2.9, 8, k.plate, k.coat);
            m.round(at(-1.8), at(-2.8), 3.4, 3.2, 10, "brass", OILED);
            if on {
                m.ring_of(6, 2.4, at(-3.0), |m, p| m.glow(p[0], p[1] - 0.4, p[2], 0.9, 0.8, 0.4, "lamp_white", warm));
            }
            m.pic(e[0], e[1] - 1.7, e[2] - 3.1, 3.4, 3.4, [0.0; 3], "lens", W);
        });
        // ---- and a brush, for whoever has got dusty
        let (a, b, c) = (aft(-6.0, y + 3.0, TRACK - 2.0), aft(-8.0, y + 16.4, TRACK - 1.0), aft(-4.0, y + 28.0, TRACK - 9.0));
        m.horn(&[aft(-4.0, y + 3.0, TRACK), a], &[2.0, 1.7], 6, k.joint, W);
        m.joint(BRUSH[0], a, |m| {
            m.horn(&[a, b], &[1.4, 0.9], 5, k.bone, k.tint);
            m.joint(BRUSH[1], b, |m| {
                m.horn(&[aft(-9.2, y + 16.4, TRACK - 1.0), aft(-6.8, y + 16.4, TRACK - 1.0)], &[1.3], 6, "brass", W);
                m.horn(&[b, c], &[0.9, 0.6], 5, k.bone, k.tint);
                m.joint(BRUSH[2], c, |m| {
                    let at = |z: f32| [c[0], c[1], c[2] + z];
                    m.round(at(1.4), at(-1.4), 0.9, 1.3, 6, "brass", OILED);
                    m.horn(&[at(-1.2), at(-3.6), at(-5.4)], &[1.2, 2.1, 1.2], 7, "hair", IVORY);
                });
            });
        });
    });
}

/// The hand: a hoop in two halves, and strings across it, that end round a neck. It is only strings that touch anybody.
fn hand(m: &mut M, k: &Skin, c: [f32; 3]) {
    let o = Vec3::new(c[0], c[1] - NECKED, c[2] - PALM);
    m.horn(&[[c[0], c[1], c[2] + 0.6], [c[0], c[1], c[2] - 2.0]], &[1.9, 1.5], 7, k.joint, W);
    m.round([c[0], c[1] - 1.5, c[2] - 1.6], [c[0], c[1] + 1.9, c[2] - 1.6], 1.4, 1.4, 7, "brass", W);
    m.joint(HOOP, o.to_array(), |m| {
        let at = |a: f32, r: f32, y: f32| { let (s, c) = a.to_radians().sin_cos(); [o.x + s * r, o.y + y, o.z - c * r] };
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(HALF[i], o.to_array(), |m| {
                m.horn(&(0..=6).map(|n| at(q * (2.0 + n as f32 * 176.0 / 6.0), WIDE, NECKED)).collect::<Vec<_>>(), &[0.95, 0.75, 0.75, 0.95, 0.75, 0.75, 0.95], 5, k.joint, W);
                m.horn(&(0..=4).map(|n| at(q * (8.0 + n as f32 * 41.0), 3.5, 0.9)).collect::<Vec<_>>(), &[0.55, 0.6, 0.6, 0.6, 0.55], 4, "leather", hx(0xB09A88));
                // to and fro between the two, and each of them past the next
                for n in 0..8 {
                    let a = 12.0 + n as f32 * 22.0;
                    m.bar(at(q * a, WIDE, NECKED), at(q * (a + if n % 2 == 0 { 34.0 } else { -34.0 }).clamp(8.0, 172.0), 3.5, 0.9), 0.24, "rope", IVORY);
                }
                m.joint(PAD[i], at(q * 90.0, WIDE, NECKED), |m| {
                    let up = |x: f32, y: f32, z: f32| [o.x + q * x, o.y + y, o.z + z];
                    m.horn(&[up(WIDE, 1.2, 0.0), up(WIDE + 0.8, 4.4, 0.4), up(8.6, 8.2, 0.2), up(7.0, 9.0, 0.0)], &[0.9, 0.7, 0.6, 0.5], 5, k.bone, k.tint);
                    m.r(o.x + q * 6.6, o.y + 8.8, o.z, 0.9, 3.0, 2.6, [0.0, 0.0, 0.0], "leather", hx(0xC0A890));
                    for z in LR {
                        m.bar(up(8.6, 8.2, 0.2), at(q * (90.0 - z * 42.0), WIDE, NECKED), 0.22, "rope", IVORY);
                    }
                });
            });
        }
    });
}

/// What stands in the corners, where the mast does not come: what they are fed with, a board with everybody on it, and a chair.
fn corners(m: &mut M, s: &Look, k: &Skin, on: bool) {
    // ---- at the back on the left, a stand with two bags on it, one of them nearly empty
    let [x, z] = [-58.0f32, 57.0f32];
    for a in [20.0f32, 140.0, 260.0] {
        let d = way(a);
        m.horn(&[[x, 6.0, z], [x + d.x * 6.0, 4.0, z + d.z * 6.0], [x + d.x * 10.0, 0.4, z + d.z * 10.0]], &[2.2, 1.6, 1.3], 5, k.bone, k.tint);
    }
    m.spine([x, 4.0, z], [x + 1.0, 50.0, z], 8, 3.2, [0.0, 0.0, 1.0], 2.0, k.bone, k.tint);
    for (i, q) in LR.into_iter().enumerate() {
        let (h, r) = ([15.0f32, 12.0][i], [4.6f32, 2.7][i]);
        let (cx, top) = (x + 0.8 + q * 7.4, 48.0 + q * 1.6);
        m.horn(&[[x + 1.0, 49.0, z], [x + 0.9 + q * 4.0, top + 4.4, z], [cx, top + 3.4, z], [cx + q * 1.2, top + 1.0, z]], &[1.5, 1.2, 1.0, 0.6], 5, k.bone, k.tint);
        m.joint(LUNG[i], [cx, top, z], |m| {
            m.horn(&[[cx, top + 1.0, z], [cx, top - h * 0.3, z], [cx, top - h * 0.75, z], [cx, top - h, z]], &[0.8, r * 0.86, r, 1.0], 7, "bio_sac", hx(0x6A4640));
            m.b(cx, top - h * 0.62, z - r * 0.9 - 0.3, 3.4, 3.0, 0.5, "paper");
        });
        // (it drips into a glass first, so that one sees that it does)
        let low = top - h - 6.0;
        m.horn(&[[cx, top - h + 0.4, z], [cx, low + 4.0, z]], &[0.7], 5, "cable_red", W);
        m.b(cx, low, z, 2.2, 4.4, 2.2, "glass");
        m.horn(&[[cx, low + 0.4, z], [cx - q * 0.8, low - 8.0, z - 1.0], [x + 4.0 + q, 9.0, z - 4.0], [x + 12.0 + q * 1.2, 3.0, z - 11.0], [x + 19.0 + q * 1.4, 4.4, z - 17.0], [x + 25.0 + q, 9.6, z - 24.0]], &[0.8, 0.8, 0.9, 1.0, 1.1, 1.2], 5, "cable_red", W);
        if on {
            m.quick(Motion::Fall { by: 3.0, every: 1.3 + 0.8 * i as f32, at: 0.4 * i as f32 }, [cx, low + 3.6, z], |m| m.glow(cx, low + 3.2, z, 0.6, 0.8, 0.6, "lamp_warm", hx(0xFF9040)));
        }
    }

    // ---- at the front on the left, a board with a lamp for each of them, and what one listens with
    let [x, z] = [-60.0f32, -53.0f32];
    m.taper([x, 0.0, z], [x, 4.0, z], [12.0, 12.0], [9.0, 9.0], 0.0, k.plate, k.coat);
    m.spine([x, 3.0, z], [x, 34.0, z], 5, 3.4, [1.0, 0.0, 0.0], 1.0, k.bone, k.tint);
    m.round([x, 31.0, z], [x - 0.4, 37.4, z], 1.8, 2.4, 6, k.joint, W);
    m.r(x - 0.6, 37.0, z, 10.0, 3.0, 14.0, [0.0, 0.0, 32.0], k.plate, k.coat);
    let up = Quat::from_rotation_z(32f32.to_radians());
    for r in 0..5 {
        for i in 0..8 {
            let v = Vec3::new(x - 0.6, 37.0, z) + up * Vec3::new(3.6 - r as f32 * 1.8, 1.6, -5.4 + i as f32 * 1.55);
            let lit = on && s.h(200 + (r * 8 + i) as i64) < 0.86;
            m.glow = lit;
            m.r(v.x, v.y, v.z, 0.8, 0.4, 0.8, [0.0, 0.0, 32.0], if lit { "lamp_white" } else { "glass_dark" }, if lit { k.eye } else { W });
            m.glow = false;
        }
    }
    for (i, id) in NEEDLE.into_iter().enumerate() {
        let (x, y) = (x - 4.6, 26.0 - i as f32 * 7.0);
        m.b(x + 3.4, y - 0.8, z, 5.0, 1.6, 1.8, k.joint);
        m.round([x + 2.0, y, z], [x - 0.4, y, z], 3.3, 3.1, 10, "brass", OILED);
        m.pic(x - 0.5, y - 2.4, z, 4.8, 4.8, [0.0, 90.0, 0.0], "dial", W);
        m.joint(id, [x - 0.8, y, z], |m| m.taper([x - 0.8, y - 0.6, z], [x - 0.8, y + 2.2, z], [0.5, 0.3], [0.2, 0.2], 0.0, "fruit_red", W));
    }
    m.horn(&[[x, 33.0, z + 6.8], [x, 31.0, z + 9.4]], &[0.7, 0.5], 5, "brushed", W);
    // (two shells of leather on a band, worn by somebody with large ears, and a wire)
    for q in LR {
        m.round([x + q * 2.6, 26.4, z + 9.0], [x + q * 1.4, 26.4, z + 9.0], 2.2, 1.7, 7, "leather", hx(0x8A7060));
        m.horn(&[[x + q * 2.6, 27.6, z + 9.0], [x + q * 2.2, 31.0, z + 9.0], [x, 32.0, z + 9.0]], &[0.4], 4, "brushed", W);
    }
    m.gut(&[[x + 2.6, 24.6, z + 9.0], [x + 6.0, 13.0, z + 10.0], [x + 12.0, 10.0, z + 9.0], [x + 17.0, 6.0, z + 11.0]], 0.5, "cable_black", W);

    // ---- at the front on the right a basket, for whatever they had on their heads
    let [x, z] = [60.0f32, -54.0f32];
    m.t(x, 0.0, z, 13.0, 8.4, 9.6, "wicker", hx(0xB8A080));
    for (i, (a, b, c)) in [(-3.0f32, 1.0f32, 0x7A2E34u32), (2.6, -1.4, 0x2E3A5A), (3.0, 2.2, 0xB89A60)].into_iter().enumerate() {
        m.r(x + a, 8.6 + 0.6 * i as f32, z + b, 5.4, 2.2, 4.6, [8.0 - 7.0 * i as f32, 30.0 * i as f32, 6.0], ["cloth", "knit", "rush"][i], hx(c));
    }

    // ---- at the back on the right somebody sits, of an evening, under a horn that everything runs together in that they say
    let [x, z] = [55.0f32, 55.0f32];
    let turn = Quat::from_rotation_y(45f32.to_radians());
    let at = |a: f32, y: f32, b: f32| (Vec3::new(x, y, z) + turn * Vec3::new(a, 0.0, b)).to_array();
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        m.horn(&[at(a * 6.0, 0.0, b * 6.0), at(a * 4.8, 13.6, b * 4.8), at(a * 4.8, if b > 0.0 { 33.0 } else { 14.4 }, b * (4.8 + if b > 0.0 { 1.4 } else { 0.0 }))], &[1.0, 0.9, 0.7], 5, k.joint, W);
    }
    let [cx, cy, cz] = at(0.0, 14.6, 0.0);
    m.r(cx, cy, cz, 12.0, 2.0, 12.0, [0.0, 45.0, 0.0], "leather", hx(0xA08070));
    m.r(cx, cy + 1.2, cz, 9.0, 0.8, 9.0, [0.0, 47.0, 0.0], "leather", hx(0x806050));
    let [bx, by, bz] = at(0.0, 27.0, 5.8);
    m.r(bx, by, bz, 11.0, 9.0, 1.4, [6.0, 45.0, 0.0], "leather", hx(0xA08070));
    // (a hairbrush, with hair in it, and not all of it of one colour)
    let [bx, by, bz] = at(1.6, 17.0, -1.0);
    m.r(bx, by, bz, 4.4, 0.7, 2.0, [0.0, 72.0, 0.0], "leather", hx(0x5A2E28));
    m.r(bx, by + 0.6, bz, 3.8, 0.7, 1.5, [0.0, 72.0, 0.0], "hair", hx(0xC89858));
    let [gx, gy, gz] = at(1.4, 16.8, -4.6);
    m.r(gx, gy, gz, 0.8, 0.6, 3.6, [0.0, 80.0, 0.0], "leather", hx(0x5A2E28));
    // (and a mug, that has been there for some time)
    let [ux, uy, uz] = at(-9.4, 0.0, -1.0);
    m.drum(ux, uy, uz, 1.7, 3.6, "coffee", "ceramic", hx(0xB8B4A8));
    // the horn, on a stem of bone, and what comes together in it
    m.horn(&[at(12.0, 0.0, 4.0), at(12.6, 22.0, 6.0), at(12.0, 44.0, 7.0), at(8.6, 52.0, 5.6), at(6.2, 49.0, 4.0)], &[2.4, 1.6, 1.4, 1.5, 1.7], 6, k.bone, k.tint);
    for v in [at(12.6, 22.0, 6.0), at(12.0, 44.0, 7.0), at(8.6, 52.0, 5.6)] {
        m.round([v[0], v[1] - 1.4, v[2]], [v[0], v[1] + 1.4, v[2]], 2.0, 2.0, 6, k.bone, k.tint);
    }
    m.lathe(at(6.2, 49.6, 4.0), (turn * Vec3::new(-0.40, -1.0, -0.14)).to_array(), &[[1.5, 0.0], [2.0, 3.0], [3.6, 6.4], [6.6, 9.0], [6.2, 9.2], [3.2, 6.6], [1.2, 3.4]], 10, "brass", OILED);
    m.gut(&[at(12.0, 4.0, 3.0), at(6.0, 1.6, -10.0), at(0.0, 2.0, -18.0), at(-1.0, 8.0, -27.0)], 1.2, k.hose, RUB);
}

// ---------------------------------------------------------------------------------------- where everything is

/// How far round a ring has got, degrees. All of them go the same way and as slowly; and now and then one of them, by itself, turns a little further, until
/// one of its faces is opposite whoever stands there; and after a while goes back.
fn turned_by(c: &Cue, r: usize) -> f32 {
    turns(c.t, r) + looks(c, r) - 1.6 * c.voice.max(if r == 0 { c.seats.iter().map(|s| s.voice).fold(0.0, f32::max) } else { 0.0 }).min(1.0)
}
/// By the clock alone. (Every other one stands half a place on, so that everybody has a gap before them and not a neighbour's chin.)
fn turns(t: f32, r: usize) -> f32 {
    t * 1.5 + 22.5 * (r % 2) as f32 + 5.0 * (t * 0.021 + r as f32 * 1.7).sin()
}
/// And for the sake of whoever stands there. The ring that somebody is being put in, or taken from, keeps still for that long.
fn looks(c: &Cue, r: usize) -> f32 {
    let Some(e) = c.eye else { return 0.0 };
    let (n, k) = ((c.t / 11.0).floor(), c.t / 11.0 - (c.t / 11.0).floor());
    if (hash01(n as i64 as u64, &[7]) * 5.0) as usize != r {
        return 0.0;
    }
    let near = 1.0 - ease(((e.length() - 150.0) / 110.0).clamp(0.0, 1.0));
    let u = (e.x.atan2(-e.z).to_degrees() - turns(c.t, r) + 22.5).rem_euclid(45.0) / 22.5 - 1.0;
    let free = if !at_work(c) || place_of(c).0 != r { 1.0 } else { match c.beat.what { COME | GO => 1.0 - c.from(0.0, 0.4), HOME | LEAVE => c.from(0.6, 1.0), _ => 0.0 } };
    // (half way between two of them it cannot make up its mind)
    near * free * u * 22.5 * (1.0 - u.abs().powi(3)) * ease((k / 0.16).min(1.0)) * (1.0 - ease(((k - 0.84) / 0.16).clamp(0.0, 1.0)))
}
/// The place it is about: which ring, and which in that. (When it has let go of somebody nobody tells it any more whom that was, so whatever comes after that
/// says it itself.)
fn place_of(c: &Cue) -> (usize, usize) {
    let to = if matches!(c.beat.what, OFF | STROKE | HOME | GIVE | LEAVE) { c.beat.arg } else { c.load.map_or(0, |l| l.to) }.min(39) as usize;
    (to / 8, to % 8)
}
/// Is it about one of them, or about nobody?
fn at_work(c: &Cue) -> bool {
    !matches!(c.beat.what, IDLE | HUSH | DARK | KNOCK | RISE)
}

/// How the mast stands and what the hand is doing, as the mast has it: degrees from where it stands, and texels along, up and out.
#[derive(Clone, Copy)]
struct Hold {
    mast: f32,
    car: f32,
    /// the end of a neck in the middle of the hoop
    at: Vec3,
    /// which way the hand points, and which way whoever is in it looks: 0 is out, 90 along, 180 in at the others
    hand: f32,
    face: f32,
    open: f32,
    /// where the two halves hang together: 0 behind the neck .. 1 under the chin
    chin: f32,
    pads: f32,
    /// 0 it holds the hoop level .. 1 it has let it hang, flat against the mast, so that there is room for whoever goes by
    hang: f32,
}
impl Hold {
    fn to(self, o: Hold, k: f32) -> Hold {
        let l = |a: f32, b: f32| a + (b - a) * k;
        Hold { mast: l(self.mast, o.mast), car: l(self.car, o.car), at: self.at.lerp(o.at, k), hand: l(self.hand, o.hand), face: l(self.face, o.face), open: l(self.open, o.open), chin: l(self.chin, o.chin), pads: l(self.pads, o.pads), hang: l(self.hang, o.hang) }
    }
    /// The same place, and the mast the nearest way round from there.
    fn near(self, from: f32) -> Hold {
        Hold { mast: self.mast + whole(from, self.mast), ..self }
    }
}
/// How far on from the mast the belt is, a place, and whoever is carried along in front of the others.
const PORT_AT: f32 = 18.0;
const SEAT_AT: f32 = 24.0;
const HELD_AT: f32 = 26.0;
const BRUSH_AT: f32 = 22.0;
fn polar(a: f32, out: f32, y: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s * out, y, c * out)
}
/// The carriage stands so much higher than the hand, or the arm would have to be folded up smaller than it goes; and not into the roof.
fn car(y: f32) -> f32 {
    (y + 26.0).min(179.0)
}
/// At the belt: so far back from whoever stands there, and so high over it.
fn at_port(back: f32, up: f32, open: f32) -> Hold {
    Hold { mast: -PORT_AT, car: car(PORT.y + up), at: polar(PORT_AT, -PORT.z - back, PORT.y + up), hand: PORT_AT, face: PORT_AT, open, chin: 0.0, pads: 1.0 - open, hang: 0.0 }
}
/// Held out along the way the mast goes, in front of that place, looking in at it.
fn before(a: f32, y: f32) -> Hold {
    Hold { mast: a - HELD_AT, car: car(y), at: polar(HELD_AT, 61.0, y), hand: 90.0, face: HELD_AT + 180.0, open: 0.0, chin: 1.0, pads: 1.0, hang: 0.0 }
}
/// The same with nobody in it any more, or yet.
fn empty(a: f32, y: f32) -> Hold {
    Hold { open: 0.4, face: 270.0, pads: 0.2, ..before(a, y + 2.0) }
}
/// In it, or so far out in front of it, and so high over it.
fn in_place(a: f32, y: f32, out: f32, up: f32, open: f32) -> Hold {
    Hold { mast: a - SEAT_AT, car: car(y - 2.0), at: polar(SEAT_AT, SEAT + out, y + up), hand: SEAT_AT + 180.0, face: SEAT_AT + 360.0, open, chin: 1.0, pads: 1.0 - open, hang: 0.0 }
}
/// Next to it, on the other side, where the brush comes at it; the hand is let hang.
fn beside(a: f32, y: f32) -> Hold {
    let up = car(y);
    Hold { mast: a + BRUSH_AT, car: up, at: Vec3::new(16.6, up - 22.0, 55.2), hand: 90.0, face: 90.0, open: 0.0, chin: 1.0, pads: 0.0, hang: 1.0 }
}
/// Nobody wants anything of it: it goes from one to another, and stops in front of them, and looks.
fn round(c: &Cue, t: f32) -> (Hold, usize, usize, f32) {
    const EVERY: f32 = 9.0;
    let c = Cue { t, ..*c };
    let n = (t / EVERY).floor() as i64;
    let k = t / EVERY - n as f32;
    let stop = |n: i64| ([0usize, 1, 2, 3, 4, 3, 2, 1][n.rem_euclid(8) as usize], ((n * 3 + (hash01(n as u64, &[5]) * 2.0) as i64).rem_euclid(8)) as usize);
    let stand = |c: &Cue, (r, i): (usize, usize)| beside(turns(c.t, r) + i as f32 * 45.0, height(r));
    let (a, b) = (stop(n), stop(n + 1));
    let go = ease(((k - 0.58) / 0.42).clamp(0.0, 1.0));
    // (the way round is settled when it sets out, or it would change its mind on the way)
    let then = Cue { t: (n as f32 + 0.58) * EVERY, ..c };
    let (x, y) = (stand(&then, a).mast, stand(&then, b).mast);
    let turns = x + wrap(y - x) - y;
    let (p, mut q) = (stand(&c, a), stand(&c, b));
    q.mast += turns;
    (p.to(q, go), a.0, a.1, ((k - 0.06) / 0.5).clamp(0.0, 1.0))
}

/// What it does with its hand from one moment to the next.
fn held(c: &Cue) -> Hold {
    let b = c.beat;
    let (r, i) = place_of(c);
    let y = height(r);
    // when this beat began, and when it will be over
    let (t0, t1) = (c.t - c.since(), c.t + (1.0 - c.k) * b.secs);
    let a = turned_by(c, r) + i as f32 * 45.0;
    // (which way round it goes is settled when it sets out, and by the clock alone, or it would turn back half way because somebody has taken a step)
    let then = |t: f32| turns(t, r) + i as f32 * 45.0;
    let side = if c.die(1) < 0.5 { -1.0 } else { 1.0 };
    // so many places further on; and in it, or so far out in front of it, and so high over it
    let by = |n: f32| before(a + side * n * 45.0, y);
    let seat = |out: f32, up: f32, open: f32| in_place(a, y, out, up, open);
    match b.what {
        COME => {
            let from = round(c, t0).0;
            let to = at_port(17.0, 1.0, 1.0).near(from.mast);
            Hold { car: from.car + (to.car - from.car) * c.from(0.1, 0.9), ..from.to(to, c.from(0.0, 0.94)) }
        }
        TAKE => {
            let on = at_port(17.0, 1.0, 1.0).to(at_port(0.0, 0.0, 1.0), c.from(0.0, 0.42));
            let shut = Hold { open: 1.0 - c.from(0.44, 0.58), pads: c.from(0.54, 0.68), ..on };
            shut.to(at_port(0.0, 11.0, 0.0), c.from(0.70, 1.0))
        }
        LOOK => {
            // up, and round a little to one side and to the other, as one does with a thing one may buy
            let h = at_port(0.0, 11.0, 0.0);
            Hold { face: h.face + 34.0 * (c.k * std::f32::consts::TAU).sin() * if b.arg & 1 == 0 { 1.0 } else { -1.0 }, at: h.at + Vec3::Y * 3.0 * hump(c.k), ..h }
        }
        CARRY => {
            let n = b.arg as f32;
            let to = by(n);
            let to = Hold { mast: to.mast + whole(-PORT_AT, before(then(t0) + side * n * 45.0, y).mast), ..to };
            let from = at_port(0.0, 11.0, 0.0);
            // in from over the belt first, and then round, and up
            let mut h = from.to(to, c.from(0.0, 0.34));
            h.mast = from.mast + (to.mast - from.mast) * c.from(0.10, 1.0);
            let up = c.from(0.12, 0.92);
            (h.car, h.at.y) = (from.car + (to.car - from.car) * up, from.at.y + (to.at.y - from.at.y) * up);
            h.face = from.face + (to.face - from.face) * c.from(0.24, 0.82);
            h
        }
        MEET => {
            // past one after another of them, and it stops at each
            let n = b.arg as f32;
            let k = c.k * n;
            let gone = k.floor() + ease(((k.fract() - 0.58) / 0.42).clamp(0.0, 1.0));
            let h = by(n - gone.min(n));
            Hold { at: h.at + Vec3::new(0.0, 1.0 * (c.t * 0.9).sin(), -2.0 * hump((k.fract() / 0.58).min(1.0))), ..h }
        }
        SET => {
            let from = by(0.0);
            let h = from.to(seat(15.0, 2.4, 0.0), c.from(0.0, 0.46));
            h.to(seat(0.0, 2.4, 0.0), c.from(0.36, 0.76)).to(seat(0.0, 0.0, 0.0), thud(c.from(0.78, 0.90)))
        }
        AGAIN => { let h = seat(0.0, 2.6 * c.over(0.0, 0.3, 0.62, 0.84), 0.0); Hold { face: h.face + 13.0 * hump(c.from(0.2, 0.75)) * if b.arg & 1 == 0 { 1.0 } else { -1.0 }, ..h } }
        STRAIGHT | FEED | PULL => seat(0.0, 0.0, 0.0),
        OFF => {
            let h = seat(0.0, 0.0, c.from(0.06, 0.30)).to(seat(17.0, 0.8, 1.0), c.from(0.34, 0.72));
            h.to(empty(a, y), c.from(0.66, 1.0))
        }
        STROKE => empty(a, y).to(beside(a, y), c.from(0.0, 0.36)),
        HOME => {
            let stood = |a: f32| if c.was.what == STROKE { beside(a, y) } else { empty(a, y) };
            stood(a).to(round(c, t1).0.near(stood(then(t1)).mast), c.from(0.05, 1.0))
        }
        // ---- the other way about
        GO => {
            let from = round(c, t0).0;
            let to = empty(a, y);
            from.to(Hold { mast: to.mast + whole(from.mast, empty(then(t0), y).mast), ..to }, c.from(0.0, 0.96))
        }
        GRIP => {
            let h = empty(a, y).to(seat(17.0, 0.8, 1.0), c.from(0.0, 0.40)).to(seat(0.0, 0.0, 1.0), c.from(0.34, 0.74));
            Hold { open: h.open * (1.0 - c.from(0.76, 0.90)), pads: c.from(0.84, 1.0), ..h }
        }
        OUT => {
            let h = seat(0.0, 0.0, 0.0).to(seat(0.0, 2.6, 0.0), slam(c.from(0.0, 0.22))).to(seat(15.0, 2.4, 0.0), c.from(0.24, 0.62));
            h.to(by(0.0), c.from(0.54, 1.0))
        }
        PART => { let h = by(0.0); let to = by(b.arg as f32 * 0.5); h.to(to, c.over(0.10, 0.34, 0.66, 0.90)) }
        DOWN => {
            let from = by(0.0);
            let to = at_port(0.0, 11.0, 0.0).near(before(then(t0), y).mast);
            let mut h = from.to(to, c.from(0.62, 1.0));
            h.mast = from.mast + (to.mast - from.mast) * c.from(0.0, 0.9);
            let up = c.from(0.06, 0.9);
            (h.car, h.at.y) = (from.car + (to.car - from.car) * up, from.at.y + (to.at.y - from.at.y) * up);
            h.face = from.face + (to.face - from.face) * c.from(0.2, 0.86);
            h
        }
        GIVE => {
            let h = at_port(0.0, 11.0, 0.0).to(at_port(0.0, 0.0, 0.0), c.from(0.0, 0.46));
            let h = Hold { pads: 1.0 - c.from(0.50, 0.60), open: c.from(0.62, 0.74), ..h };
            h.to(at_port(17.0, 1.0, 1.0), c.from(0.74, 1.0))
        }
        LEAVE => {
            let from = at_port(17.0, 1.0, 1.0);
            from.to(round(c, t1).0.near(from.mast), c.from(0.04, 1.0))
        }
        _ => round(c, c.t).0,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let (mine, at) = place_of(c);
    for (r, id) in RING.into_iter().enumerate() {
        j.turn(id, Vec3::NEG_Y, turned_by(c, r));
    }
    j.turn(PINION, Vec3::Y, turned_by(c, 0) * 8.0);
    for (i, q) in LR.into_iter().enumerate() {
        let full = 0.96 + 0.06 * q * c.sway(0.13, 0.0);
        j.size(LUNG[i], Vec3::new(full, 1.0, full)).turn(LUNG[i], Vec3::Z, 1.6 * c.sway(0.17, 0.3 * i as f32));
        // (how many there are; and how loud they are)
        j.turn(NEEDLE[i], Vec3::NEG_X, if i == 0 { -60.0 + 120.0 * c.full.clamp(0.0, 1.0) + 3.0 * c.sway(0.4, 0.0) } else { -50.0 + 16.0 * c.sway(0.21, 0.3) + 9.0 * c.sway(0.77, 0.0) + 60.0 * c.voice.min(1.0) });
    }

    // ---- the lamps go out, ring after ring, and what comes down comes down after them
    for (r, lids) in LID.into_iter().enumerate() {
        let (dark, shut) = hush(c, r);
        // (a lamp that is out is not there)
        j.size(LAMP[r], Vec3::splat(1.0 - 0.98 * dark));
        for (i, id) in lids.into_iter().enumerate() {
            j.slide(id, Vec3::NEG_Y * shut * 7.4 * (i + 1) as f32);
        }
    }

    // ---- the small ones behind them, each at its own round
    for r in 0..5 {
        let cycle = |t: f32| { let t = t / 3.6 + r as f32 * 0.37; let (n, k) = (t.floor(), t - t.floor()); (45.0 * (n % 8.0 + ease((k / 0.26).min(1.0))), ease(((k - 0.32) / 0.12).clamp(0.0, 1.0)) * (1.0 - ease(((k - 0.86) / 0.10).clamp(0.0, 1.0)))) };
        let (mut a, mut k) = cycle(c.t);
        if r == mine && at_work(c) {
            // (it is not to be in the way; and then it is wanted)
            let there = at as f32 * 45.0;
            let (t0, t1) = (c.t - c.since(), c.t + (1.0 - c.k) * b.secs);
            let off = there + 135.0;
            let go = |from: f32, to: f32, k: f32| from + wrap(to - from) * k;
            (a, k) = match b.what {
                CARRY | GO => { let (x, p) = cycle(t0); (go(x, off, c.from(0.2, 0.6)), p * (1.0 - c.from(0.0, 0.15))) }
                MEET | SET | AGAIN | STRAIGHT | OUT | PART => (off, 0.0),
                GRIP => (go(off, there, c.from(0.3, 0.8)), c.from(0.85, 1.0)),
                PULL => (there, 1.0 - c.from(0.45, 0.62)),
                FEED => (go(off, there, c.from(0.0, 0.42)), c.from(0.48, 0.66)),
                OFF | STROKE => (there, 1.0),
                HOME => { let (x, p) = cycle(t1); (go(there, x, c.from(0.3, 0.9)), 1.0 - c.from(0.05, 0.25) + p * c.from(0.92, 1.0)) }
                DOWN => { let (x, p) = cycle(t1); (go(off, x, c.from(0.3, 0.9)), p * c.from(0.92, 1.0)) }
                _ => (a, k),
            };
        }
        j.turn(NURSE[r], Vec3::NEG_Y, a);
        // (it bends down to the neck, and draws its head in again before it goes on)
        j.turn(TEAT[r], along(0.0), -25.0 * (1.0 - k));
    }

    // ---- the mast, the carriage and the hand
    let mut h = held(c);
    h.mast -= 1.2 * c.voice;
    j.turn(MAST, Vec3::NEG_Y, h.mast - 180.0);
    j.slide(CAR, Vec3::Y * (h.car - CAR0));
    j.slide(WEIGHT, Vec3::Y * (CAR0 - h.car) * 0.9);
    for w in WHEEL {
        j.turn(w, Vec3::Z, h.mast * 21.0);
    }
    let o = way(h.mast) * h.at.z + along(h.mast) * h.at.x + Vec3::Y * h.at.y;
    let level = Quat::from_rotation_y(-(h.mast + h.hand).to_radians());
    let down = both(Vec3::NEG_Z, Vec3::Y, Vec3::NEG_Y, way(h.mast));
    let turn = level.slerp(down, h.hang).normalize();
    // (the elbow goes out, away from whoever is carried; and in over the hand, when there is nobody)
    let elbow = (Vec3::Y + way(h.mast) * 0.4).lerp(Vec3::Y + along(h.mast) - way(h.mast) * 0.25, h.hang);
    j.reach(ARM, o + turn * Vec3::new(0.0, NECKED, PALM), elbow);
    j.face(ARM[2], turn, 1.0);
    // it sees to it that they stand straight
    let lean = if b.what == STRAIGHT { 5.0 * (c.k * 9.0).sin() * (1.0 - c.k) } else if b.what == LOOK { 6.0 * hump(c.k) } else { 0.0 } + 4.0 * c.voice.min(1.0);
    let twist = Quat::from_rotation_y(((h.hand - h.face) * (1.0 - h.hang)).to_radians()) * Quat::from_rotation_z(lean.to_radians());
    j.face(HOOP, (turn * twist).normalize(), 1.0);
    let broad = c.load.map_or(5.5, |l| l.head[1] * 0.5);
    for (i, q) in LR.into_iter().enumerate() {
        // each half about the end where they hang together
        let end = Vec3::new(0.0, 0.0, WIDE * (1.0 - 2.0 * h.chin));
        let turn = -q * 17.0 * h.open * (1.0 - 2.0 * h.chin);
        j.slide(HALF[i], end - Quat::from_rotation_y(turn.to_radians()) * end).turn(HALF[i], Vec3::Y, turn);
        j.turn(PAD[i], Vec3::NEG_Z, q * (24.0 * (1.0 - h.pads) * (1.0 - h.hang) - (6.0 - broad) * 5.0 * h.pads - 82.0 * h.hang));
    }

    // ---- what it looks with, and what it brushes with
    let (_, r0, i0, rest) = round(c, c.t);
    let there = |r: usize, i: usize, out: f32, up: f32| { let a = turned_by(c, r) + i as f32 * 45.0; way(a) * out + Vec3::Y * (height(r) + up) };
    let look = if at_work(c) {
        match b.what { COME | GO if c.k < 0.6 => there(r0, i0, 41.0, 7.0).lerp(o + Vec3::Y * 7.0, c.from(0.2, 0.6)), HOME | LEAVE => (o + Vec3::Y * 7.0).lerp(there(r0, i0, 41.0, 7.0), c.from(0.2, 0.9)), _ => o + Vec3::Y * 7.0 }
    } else {
        // (whoever has come in is looked at as well, but not for long)
        let glance = c.eye.map_or(0.0, |_| ease(((c.t * 0.23).sin() * 2.4 - 1.2).clamp(0.0, 1.0)));
        let at = there(r0, i0, 41.0, 7.0).lerp(c.eye.unwrap_or(Vec3::ZERO), glance);
        // (and into the ring that has been opened, to see whether they are quiet)
        if b.what == KNOCK { at.lerp(way(h.mast + 5.0) * 41.0 + Vec3::Y * (height((b.arg as usize).min(4)) + 5.0), c.over(0.02, 0.2, 0.74, 0.95)) } else { at }
    };
    let gaze = (look - j.pivot(EYE)).normalize_or(Vec3::NEG_Z);
    j.face(EYE, Quat::from_rotation_arc(Vec3::NEG_Z, gaze), 1.0);
    let folded = way(h.mast) * 55.0 + along(h.mast) * -11.0 + Vec3::Y * (h.car + 9.0);
    // from the crown down over the brow, and again, and a little further round each time
    let stroke = Vec3::Y * 3.4 * c.sway(0.42, 0.0) + along(h.mast) * 3.0 * c.sway(0.11, 0.2);
    let (tip, on) = match b.what {
        STROKE => (there(mine, at, 42.6, 11.0) + stroke, c.over(0.34, 0.54, 0.74, 0.98)),
        IDLE if r0 == 0 && c.seats[i0].here => (there(r0, i0, 42.6, 11.0) + stroke, hump(rest)),
        IDLE => (there(r0, i0, 48.0, 11.0) + stroke, 0.6 * hump(rest)),
        _ => (folded, 0.0),
    };
    let from = folded + Vec3::Y * 1.2 * c.sway(0.19, 0.4);
    let to = from.lerp(tip + way(h.mast) * 5.0, on);
    j.reach(BRUSH, to, Vec3::Y - along(h.mast) * 0.7 - way(h.mast) * 0.12);
    let point = (tip - to).normalize_or(-way(h.mast));
    j.face(BRUSH[2], Quat::from_rotation_arc(Vec3::NEG_Z, (-way(h.mast)).lerp(point, on).normalize_or(point)), 1.0);
}

/// How dark it is in a ring, and how far down that is which comes down over it.
fn hush(c: &Cue, r: usize) -> (f32, f32) {
    let r = r as f32;
    let blink = |k: f32| if k >= 1.0 || k > 0.0 && (k * 23.0).sin() > 0.35 - k { 1.0 } else { 0.0 };
    match c.beat.what {
        HUSH => { let at = 0.04 + r * 0.17; (blink((c.k - at) / 0.06), thud(((c.k - at - 0.07) / 0.17).clamp(0.0, 1.0)).min(1.0)) }
        DARK => (1.0, 1.0),
        // (one of the rings is opened a little way, and shut again. They are to be asleep)
        KNOCK => (1.0, if r as u8 == c.beat.arg { 1.0 - 0.42 * c.from(0.06, 0.34) * (1.0 - thud(c.from(0.70, 0.94)).min(1.0)) } else { 1.0 }),
        RISE => { let at = 0.04 + if c.beat.arg == 0 { r } else { 4.0 - r } * 0.15; (1.0 - blink((c.k - at - 0.16) / 0.10), 1.0 - c.from(at, at + 0.2)) }
        _ => (0.0, 0.0),
    }
}

/// How much of a murmur there is among them: when the lamps are out in a ring that ring is quiet.
pub fn murmurs(c: &Cue) -> f32 {
    1.0 - (0..5).map(|r| hush(c, r).0).sum::<f32>() * 0.19
}

/// The place of the one who sits there, whoever it is.
fn sits(j: &Joints, i: usize) -> Grip {
    let (r, a) = ((i / 8).min(4), (i % 8) as f32 * 45.0);
    let m = j.at(RING[r]);
    Grip::new(place(m.transform_point3(spot(a, SEAT, height(r)).into()), (Quat::from_mat3a(&m.matrix3) * Quat::from_rotation_y(-a.to_radians())).normalize()))
}
fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    if let Some(l) = c.load.filter(|_| hand == 0) {
        let there = sits(j, l.to.min(39) as usize);
        let belt = Grip::new(place(PORT, Quat::IDENTITY));
        let carried = Grip::new(j.grip(HOOP));
        return Some(match c.beat.what {
            COME => belt,
            TAKE if c.k < 0.68 => belt,
            GIVE if c.k > 0.48 => belt,
            LEAVE => belt,
            TAKE | LOOK | CARRY | MEET | SET | AGAIN | STRAIGHT | FEED | OUT | PART | DOWN | GIVE => carried,
            OFF if c.k < 0.04 => carried,
            PULL => carried,
            _ => there,
        });
    }
    (hand < 40).then(|| sits(j, hand as usize))
}

// ---------------------------------------------------------------------------------------- what it does

fn put_away(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if load.sort != Sort::Head {
        return vec![];
    }
    let mut v = vec![Beat::of(COME, r.below(3) as u8, r.range(4.2, 5.4)), Beat::new(TAKE, r.range(3.0, 3.8))];
    if !load.soul {
        // nobody is in there. It is put in a gap, so that there is no gap
        v.push(Beat::of(CARRY, 0, r.range(4.4, 5.6)));
        v.push(Beat::new(SET, r.range(2.8, 3.4)));
        if r.chance(0.5) {
            v.push(Beat::of(AGAIN, r.below(2) as u8, r.range(0.9, 1.3)));
        }
        v.push(Beat::of(OFF, load.to, r.range(2.2, 2.8)).does(Does::Own(1)).at(0.18));
        v.push(Beat::of(HOME, load.to, r.range(4.0, 5.0)));
        return v;
    }
    if r.chance(0.8) {
        v.push(Beat::of(LOOK, r.below(2) as u8, r.range(3.0, 5.0)));
    }
    let past = if load.awake { 1 + r.below(3) as u8 } else { 0 };
    v.push(Beat::of(CARRY, past, r.range(5.6, 7.2)));
    if past > 0 {
        v.push(Beat::of(MEET, past, r.range(2.6, 3.8) * past as f32));
    }
    v.push(Beat::new(SET, r.range(4.0, 5.2)));
    for _ in 0..r.below(3) {
        v.push(Beat::of(AGAIN, r.below(2) as u8, r.range(1.3, 1.9)));
    }
    if r.chance(0.7) {
        v.push(Beat::new(STRAIGHT, r.range(1.6, 2.4)));
    }
    v.push(Beat::new(FEED, r.range(2.6, 3.4)));
    v.push(Beat::of(OFF, load.to, r.range(2.8, 3.6)).does(Does::Own(1)).at(0.18));
    if load.awake && r.chance(0.75) {
        v.push(Beat::of(STROKE, load.to, r.range(3.4, 5.0)));
    }
    v.push(Beat::of(HOME, load.to, r.range(4.4, 5.6)));
    v
}
fn fetch(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if load.sort != Sort::Head {
        return vec![];
    }
    let kind = load.soul && load.awake;
    let mut v = vec![Beat::of(GO, r.below(3) as u8, r.range(4.4, 5.6)), Beat::new(GRIP, r.range(3.2, 4.2)), Beat::of(PULL, r.below(3) as u8, r.range(1.6, 2.4))];
    v.push(Beat::new(OUT, r.range(3.2, 4.2)));
    if kind && r.chance(0.85) {
        v.push(Beat::of(PART, r.below(4) as u8, r.range(3.4, 5.6)));
    }
    v.push(Beat::new(DOWN, r.range(5.4, 7.0)));
    if kind && r.chance(0.6) {
        v.push(Beat::of(LOOK, r.below(2) as u8, r.range(3.0, 4.4)));
    }
    v.push(Beat::of(GIVE, load.to, r.range(3.2, 4.2)).does(Does::Gives(0, 1)).at(0.60));
    v.push(Beat::of(LEAVE, load.to, r.range(4.0, 5.2)));
    v
}
fn quiet(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![Beat::new(HUSH, r.range(9.0, 12.0)).does(Does::Own(2))];
    for _ in 0..1 + r.below(3) {
        v.push(Beat::of(DARK, r.below(4) as u8, r.range(3.0, 9.0)));
        if r.chance(0.6) {
            v.push(Beat::of(KNOCK, r.below(5) as u8, r.range(2.6, 4.0)));
        }
    }
    v.push(Beat::of(RISE, r.below(2) as u8, r.range(8.0, 11.0)).does(Does::Own(3)));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE | GRIP => Touch::Taken,
        LOOK => Touch::Looked,
        CARRY | DOWN | SET | OUT => Touch::Carried,
        MEET | PART | DARK => Touch::Waits,
        PULL | GIVE | OFF => Touch::LetGo,
        FEED => Touch::Charged,
        AGAIN | STRAIGHT => Touch::Held,
        _ => Touch::Nothing,
    }
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // the lamps are brighter on the side where somebody stands: it wants them to be seen
    let a = c.eye.map_or(0.0, |e| e.x.atan2(-e.z).to_degrees());
    for r in [0usize, 2, 4] {
        let (dark, _) = hush(c, r);
        let voice = if r == 0 { c.seats.iter().map(|s| s.voice).fold(0.0, f32::max) } else { 0.0 };
        if dark < 0.5 {
            out.push(Fx { what: Stuff::Glow, at: way(a) * 58.0 + Vec3::Y * (height(r) + 20.0), way: Vec3::X * 88.0, much: 0.42 + 0.3 * voice, hue: 0xFFD8A8 });
        }
    }
    let e = j.pivot(EYE);
    let gaze = Quat::from_mat3a(&j.at(EYE).matrix3) * Vec3::NEG_Z;
    out.push(Fx { what: Stuff::Glow, at: e + gaze * 6.0, way: Vec3::X * 60.0, much: 0.4, hue: 0xFFF0D8 });
    if c.beat.what == FEED && (0.62..0.72).contains(&c.k) {
        let (r, i) = place_of(c);
        let at = way(turned_by(c, r) + i as f32 * 45.0) * 29.0 + Vec3::Y * (height(r) + 1.6);
        out.push(Fx { what: Stuff::Arc, at, way: way(a) * 3.0 + Vec3::Y * 2.0, much: 1.0, hue: 0x9AD0FF });
        out.push(Fx { what: Stuff::Glow, at, way: Vec3::X * 60.0, much: 0.8, hue: 0xA8D8FF });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME | GO => &[Heard(0.02, "trolley", 0.5), Heard(0.86, "clamp", 0.35)],
        TAKE => &[Heard(0.05, "servo", 0.4), Heard(0.50, "iris", 0.4), Heard(0.70, "servo", 0.4)],
        LOOK => &[Heard(0.10, "aperture", 0.4), Heard(0.55, "servo", 0.3)],
        CARRY | DOWN => &[Heard(0.06, "trolley", 0.6), Heard(0.88, "clamp", 0.3)],
        MEET => &[Heard(0.02, "ratchet", 0.3)],
        SET => &[Heard(0.05, "servo", 0.4), Heard(0.82, "click", 0.6), Heard(0.86, "clamp", 0.5)],
        AGAIN => &[Heard(0.05, "click", 0.4), Heard(0.80, "clamp", 0.5)],
        FEED => &[Heard(0.05, "servo", 0.3), Heard(0.64, "zap", 0.35), Heard(0.70, "tick", 0.5)],
        OFF | GRIP => &[Heard(0.08, "iris", 0.4), Heard(0.80, "servo", 0.3)],
        PULL => &[Heard(0.50, "pop", 0.6), Heard(0.54, "arc_snap", 0.3)],
        OUT => &[Heard(0.14, "click", 0.6), Heard(0.30, "servo", 0.4)],
        GIVE => &[Heard(0.44, "drop_in", 0.4), Heard(0.62, "iris", 0.4)],
        HOME | LEAVE => &[Heard(0.05, "trolley", 0.5)],
        HUSH => &[Heard(0.05, "click", 0.5), Heard(0.25, "hatch", 0.5), Heard(0.42, "hatch", 0.5), Heard(0.59, "hatch", 0.5), Heard(0.76, "hatch", 0.5), Heard(0.93, "hatch", 0.6)],
        RISE => &[Heard(0.06, "ratchet", 0.5), Heard(0.36, "ratchet", 0.5), Heard(0.66, "ratchet", 0.5)],
        KNOCK => &[Heard(0.05, "ratchet", 0.3), Heard(0.88, "hatch", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::CHOIR,
    draw: frame,
    calls: "the choir",
    says: "Forty heads, and most of them are on. They are kept here until somebody has a use for them.",
    ways: &[
        Way { calls: "put away", says: "A head off the belt, into a place that is free. It is shown to the others first.", plan: put_away },
        Way { calls: "fetch down", says: "One of them is wanted. It goes out on the belt.", plan: fetch },
        Way { calls: "hush", says: "Lamps out, lids down. It is quiet for a while, and then they come up again.", plan: quiet },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("murmur", 0.4)),
    places: 40,
    ports: &[Port { at: [0.0, 28.0, -78.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 28.0, -78.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-62.0, 0.0, -26.0, 62.0, 208.0, 26.0], [-26.0, 0.0, -62.0, 26.0, 208.0, 62.0], [-46.0, 0.0, -46.0, 46.0, 208.0, 46.0], [-66.0, 0.0, -60.0, -54.0, 42.0, -46.0], [-69.0, 0.0, 46.0, -48.0, 42.0, 68.0], [51.0, 0.0, 51.0, 63.0, 32.0, 63.0], [54.0, 0.0, -59.0, 66.0, 10.0, -49.0]],
}];
