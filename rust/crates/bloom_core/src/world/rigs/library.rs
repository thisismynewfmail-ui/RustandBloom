//! Where the arms and legs are kept.
//!
//! They hang on hooks like coats in a cloakroom, three rows of them, twelve to a row, each under its number and with a lamp over it, and behind those there are more,
//! and behind those, and nobody has been right to the back. All of the hands are at the same height. Now and then one of them moves.
//!
//! In front goes a gate on a rail, and from the gate hangs a neck, and on the end of that is a brass rule with a hand at either end of it. Somebody has given them
//! gloves. It takes what comes off the belt, stands it up, turns it round, goes over the fingers one by one, reads the stamp, and hangs it
//! where it belongs. When there is nothing to do it goes along the rows and lets its fingers run over them, as one does in passing; and if one hangs crooked it
//! puts it straight. If somebody stands there and watches, then at the end of a row it turns round, holds up the rule, and sees how long their arms are.
//!
//! What there is to be afraid of is how tidy it is.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const COME: u8 = 1;
const TAKE: u8 = 2;
const READ: u8 = 3;
const CARRY: u8 = 4;
const HANG: u8 = 5;
const PAT: u8 = 6;
const HOME: u8 = 7;
const REFUSE: u8 = 8;
const DUST: u8 = 9;
const GO: u8 = 10;
const UNHOOK: u8 = 11;
const LAY: u8 = 12;
const MATCH: u8 = 13;
const BACK: u8 = 14;

// ---- the joints
const GATE: u8 = 1;
const CAR: u8 = 2;
const WEIGHT: u8 = 3;
const NECK: [u8; 3] = [5, 6, 7];
const HAND: [u8; 2] = [8, 9];
/// three fingers and a thumb to a hand, and each of them has a joint in it
const FINGER: [[[u8; 2]; 4]; 2] = [[[10, 11], [12, 13], [14, 15], [16, 17]], [[18, 19], [20, 21], [22, 23], [24, 25]]];
const EYE: u8 = 26;
const WHEEL: [u8; 2] = [27, 28];
const LID: u8 = 30;
const DRAWER: [u8; 3] = [33, 34, 35];

/// From one hook to the next, from one row to the next, and how high the lowest of them are.
const APART: f32 = 13.4;
const ROW: f32 = 46.0;
const LOW: f32 = 84.0;
/// So far under its hook is the middle of whatever hangs there.
const DROP: f32 = 12.8;
/// Of the number that goes with a beat: that it is a leg.
const LEG: u8 = 64;
/// Where on the belt they come, and the mouth for what is not worth a hook.
const PORT: Vec3 = Vec3::new(0.0, 29.0, -54.0);
const MOUTH: Vec3 = Vec3::new(-84.0, 12.0, -20.0);
/// How far forward the gate goes along, and the shoulder of the neck and the middle of the rule as they are drawn.
const LINE: f32 = -28.0;
const CAR0: f32 = 100.0;
const RULE: Vec3 = Vec3::new(0.0, 78.0, -20.0);

fn hook(i: usize) -> Vec3 {
    Vec3::new(((i % 12) as f32 - 5.5) * APART, LOW + ROW * (i / 12).min(2) as f32, 0.0)
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let warm = if k.kuro { hx(0xB8E0F0) } else { hx(0xF0D8A8) };
    // ---- the floor of it, with a gutter
    m.b(0.0, 0.0, 14.0, 172.0, 3.0, 46.0, "steel_dark");
    m.b(7.0, 0.0, -20.0, 150.0, 1.4, 25.0, if s.tier == 0 { "rust_plate" } else { "scorched" });
    // ---- it is a chest that lies on its side: a spine along the top, ribs down the back, and shorter ones that come forward
    m.spine([-84.0, 194.0, 6.0], [84.0, 194.0, 6.0], 10, 9.0, [0.0, 1.0, 0.0], 1.5, k.bone, k.tint);
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 27.4;
        let t = k.tint.scale(0.92 + 0.03 * (i % 3) as f32);
        m.horn(&[[x, 192.0, 9.0], [x, 191.0, 22.0], [x, 170.0, 32.0], [x, 100.0, 35.4], [x, 30.0, 35.0], [x, 0.0, 33.0]], &[3.6, 3.6, 3.0, 2.5, 2.7, 3.4], 5, k.bone, t);
        m.horn(&[[x, 195.0, 2.0], [x, 201.4, -10.0], [x, 200.0, LINE + 1.0]], &[3.2, 2.7, 2.2], 6, k.bone, t);
        // what the lower rail stands on: a bone each, out from the drawers
        if i > 0 {
            m.horn(&[[x, 46.0, -4.0], [x, 41.0, -14.0], [x, 38.4, LINE + 1.0]], &[2.6, 1.8, 2.2], 5, k.bone, t);
        }
    }
    for i in 0..6 {
        // (black plates between them, one over the next)
        let x = (i as f32 - 2.5) * 27.4;
        for (n, y) in [12.0f32, 72.0, 132.0].into_iter().enumerate() {
            m.taper([x, y - 8.0, 35.6 - n as f32 * 0.5], [x, y + 58.0, 33.6 - n as f32 * 1.0], [25.0, 1.6], [23.6, 1.6], 0.0, if s.tier == 0 { "rust_plate" } else { "bio_plate" }, k.coat);
        }
    }
    for q in LR {
        // both ends of it are shut, and one sees from outside how it is made
        m.b(q * 84.4, 3.0, 20.0, 1.8, 188.0, 30.0, if s.tier == 0 { "rust_plate" } else { "cast_black" });
        for (n, z) in [8.0f32, 20.0, 31.6].into_iter().enumerate() {
            m.horn(&[[q * 85.4, 2.0, z], [q * 86.4, 60.0 + n as f32 * 9.0, z + 1.0], [q * 86.2, 130.0 - n as f32 * 7.0, z], [q * 85.0, 190.0, z * 0.7 + 3.0]], &[2.6, 1.7, 1.8, 2.6], 5, k.bone, k.tint);
        }
        m.horn(&[[q * 85.6, 46.0, 7.0], [q * 86.0, 72.0, 15.0], [q * 86.0, 104.0, 25.0], [q * 85.6, 140.0, 33.0]], &[1.4], 5, k.hose, RUB);
    }
    // the rail over it, and the one below
    m.t(0.0, 196.0, LINE, 172.0, 3.0, 5.0, "ribbed", hx(0xD8D0C4));
    m.b(0.0, 194.6, LINE, 172.0, 1.6, 2.4, k.joint);
    m.t(6.0, 38.0, LINE, 160.0, 2.4, 5.4, "ribbed", hx(0xD8D0C4));
    m.b(6.0, 36.0, LINE, 160.0, 2.2, 2.4, k.joint);

    rows(m, s, &k, on, warm);
    deep(m, s, &k, on, warm);
    drawers(m, s, &k);
    mouth(m, &k);
    m.joint(GATE, [0.0, 0.0, LINE], |m| gate(m, &k, on, warm));
}

/// The hooks and the numbers; and over every three of them an arch with a lamp in it.
fn rows(m: &mut M, s: &Look, k: &Skin, on: bool, warm: Rgb) {
    let bay = |i: f32| (i - 2.0) * APART * 3.0;
    for i in 0..5 {
        let x = bay(i as f32);
        // (the first has nothing under it but the floor)
        m.horn(&[[x, if i == 0 { 2.6 } else { 46.0 }, 12.0], [x, 96.0, 11.0], [x, 146.0, 11.0], [x, 192.0, 8.0]], &[2.6, 1.9, 1.9, 2.8], 5, k.bone, k.tint);
        for y in [96.0f32, 146.0] {
            m.taper([x, y - 3.4, 11.0], [x, y + 3.0, 11.0], [5.6, 5.0], [4.4, 4.2], 0.0, k.bone, k.tint.scale(1.05));
        }
    }
    for r in 0..3 {
        let y = LOW + ROW * r as f32;
        m.round([-87.0, y + 4.6, 13.0], [87.0, y + 4.6, 13.0], 2.0, 2.0, 6, k.joint, W);
        for i in 0..12 {
            let x = hook(i).x;
            let h = |n: usize| s.h((40 + n * 50 + r * 12 + i) as i64);
            // it comes round over the pipe like a finger, and has a claw on the end, and that goes in where the shoulder was
            m.horn(&[[x, y + 2.0, 15.6], [x, y + 8.0, 13.6], [x, y + 5.6, 8.4], [x, y - 0.2, 4.6]], &[1.7, 2.7, 2.9, 1.6], 4, k.bone, k.tint.scale(0.9 + 0.14 * h(0)));
            m.horn(&[[x, y + 0.8, 5.0], [x, y - 4.2, 1.4], [x, y - 3.0, -3.2], [x, y + 1.2, -4.6]], &[1.3, 1.2, 0.9, 0.2], 4, if h(1) < 0.15 { "brushed" } else { "cast_iron" }, W);
            // whose place it is
            m.pic(x, y + 7.2, 10.2, 6.4, 4.3, [14.0, 0.0, (h(2) - 0.5) * 9.0], "label", hx(0xE0D4B8));
        }
        for i in 0..4 {
            let x = bay(i as f32 + 0.5);
            for q in LR {
                m.horn(&[[x + q * 19.4, y + 5.0, 11.4], [x + q * 13.4, y + 15.4, 5.0], [x, y + 19.6, -1.6]], &[2.0, 1.6, 2.0], 4, k.bone, k.tint.scale(0.96));
            }
            let (y, z) = (y + 15.8, -4.0);
            m.taper([x, y + 1.4, z], [x, y + 4.8, z + 2.0], [21.0, 5.0], [6.0, 2.4], 0.0, k.plate, k.coat);
            let bad = s.h((200 + r * 4 + i) as i64);
            if !on || bad < 0.10 {
                m.b(x, y + 0.2, z, 18.0, 1.2, 2.0, "glass_dark");
            } else if bad < 0.24 {
                // (that one has been going to be seen to for years)
                m.quick(Motion::Flicker { on: 0.8 }, [x, y, z], |m| m.glow(x, y + 0.2, z, 18.0, 1.2, 2.0, "lamp_white", warm));
            } else {
                m.glow(x, y + 0.2, z, 18.0, 1.2, 2.0, "lamp_white", warm);
            }
        }
    }
}

/// What is behind them: more of them, in bags, and further off than there is room for.
fn deep(m: &mut M, s: &Look, k: &Skin, on: bool, warm: Rgb) {
    for (n, (z, small, dim)) in [(18.4f32, 0.86f32, 0.56f32), (24.0, 0.72, 0.36), (28.6, 0.58, 0.22)].into_iter().enumerate() {
        let far = |x: f32, y: f32| (x * small, 112.0 + (y - 112.0) * small);
        let count = [13, 13, 14][n];
        for r in 0..3 {
            let y = LOW + ROW * r as f32;
            let (_, top) = far(0.0, y + 3.0);
            m.b(0.0, top, z + 0.8, 168.4, 1.4 * small, 0.8, k.joint);
            for i in 0..count {
                let h = |n2: i64| s.h(600 + (n * 200 + r * 40 + i) as i64 * 5 + n2);
                let (x, _) = far((i as f32 - (count - 1) as f32 * 0.5) * APART * 0.98 + (h(0) - 0.5) * 2.0, 0.0);
                let long = (21.0 + 8.0 * h(1)) * small;
                let c = hx([0xB8AC94, 0xA09888, 0xC0B498][(h(2) * 3.0) as usize % 3]).scale(dim * (0.85 + 0.3 * h(3)));
                let bend = (h(4) - 0.5) * 3.0 * small;
                let hang = |m: &mut M| {
                    let w = 2.7 * small;
                    match n {
                        0 => m.horn(&[[x, top, z], [x + bend * 0.4, top - long * 0.4, z - 0.6], [x - bend, top - long, z - 0.4]], &[1.5, w, 1.6], 4, "sailcloth", c),
                        1 => m.taper([x, top, z], [x - bend, top - long, z], [w * 1.7, w], [w * 1.2, w * 0.8], 0.0, "sailcloth", c),
                        _ => m.film([[x + w, top, z], [x + w * 0.8 - bend, top - long, z], [x - w * 0.8 - bend, top - long, z], [x - w, top, z]], "sailcloth", c),
                    }
                };
                // (there are two that are not quite still)
                if (n, r, i) == (0, 1, 8) || (n, r, i) == (1, 0, 4) {
                    m.quick(Motion::Swing { axis: Vec3::Z, by: 3.4, every: 5.3 + n as f32 }, [x, top, z], |m| hang(m));
                } else {
                    hang(m);
                }
            }
        }
        // the ribs go on as well, and the lamps
        for i in 0..5 {
            let ((x, y1), w, z) = (far((i as f32 - 2.0) * APART * 3.0, 190.0), 1.4 * small, z + 1.3);
            let from = m.q.len();
            m.film([[x + w, y1, z], [x + w, 40.0, z], [x - w, 40.0, z], [x - w, y1, z]], k.bone, k.tint.scale(dim * 1.3));
            m.q.truncate(from + 1);
            for r in 0..if on && i < 4 { 3 } else { 0 } {
                let (x, y) = far((i as f32 - 1.5) * APART * 3.0, LOW + ROW * r as f32 + 17.0);
                m.lit(x, y, z - 2.4, 15.0 * small, 1.1 * small, [0.0; 3], "lamp_white", warm.scale([0.62, 0.42, 0.26][n]));
            }
        }
    }
    m.t(0.0, 40.0, 30.6, 168.6, 152.0, 0.8, "cast_black", hx(0x181418));
    m.t(-78.4, 3.0, 28.0, 15.6, 45.0, 0.8, "cast_black", hx(0x201C20));
}

/// Under the rows: a drawer to every one of them, with a card in it. One stands open. That is where the fingers are, by length.
fn drawers(m: &mut M, s: &Look, k: &Skin) {
    m.b(8.0, 3.0, 14.0, 156.0, 43.0, 34.0, "steel_dark");
    m.b(8.0, 46.0, 13.0, 158.0, 1.8, 38.0, k.plate);
    let front = |m: &mut M, i: usize, r: usize, out: f32| {
        let (x, y) = (-63.5 + i as f32 * 13.0, 5.0 + r as f32 * 13.6);
        let z = -3.4 - out;
        m.b(x, y, z, 12.0, 12.4, 1.6, match s.tier { 0 => "rust_plate", 1 | 2 => "cast_iron", _ => k.plate });
        m.pic(x, y + 6.6, z - 0.9, 6.4, 4.2, [0.0; 3], if s.h((300 + r * 12 + i) as i64) < 0.3 { "bio_tag" } else { "label" }, hx(0xD8CCB0));
        m.r(x, y + 4.4, z - 1.2, 4.6, 1.2, 1.4, [18.0, 0.0, 0.0], "brass", OILED);
    };
    for (r, id) in DRAWER.into_iter().enumerate() {
        for i in 0..12 {
            match (i, r) {
                (4, 1) | (7, 2) | (9, 0) => {
                    let (x, y) = (-63.5 + i as f32 * 13.0, 5.0 + r as f32 * 13.6);
                    m.joint(id, [x, y, -2.0], |m| {
                        front(m, i, r, 0.2);
                        // (cards, and what is on them is numbers)
                        m.b(x, y + 1.0, 3.4, 11.0, 0.8, 12.0, "steel_dark");
                        for n in 0..5 {
                            m.r(x, y + 5.4, 0.4 + n as f32 * 1.9, 9.6, 8.0 - 0.3 * (n % 2) as f32, 0.4, [-6.0, 0.0, 0.0], "ledger_page", hx(0xE8DCC0));
                        }
                    });
                }
                (2, 2) => {
                    front(m, i, r, 9.0);
                    let (x, y) = (-63.5 + i as f32 * 13.0, 5.0 + r as f32 * 13.6);
                    m.t(x, y + 1.0, -7.2, 11.0, 10.0, 9.0, "velvet", hx(0x7A2A34));
                    for n in 0..5 {
                        // (they stand in it, and look up)
                        let l = 3.4 + 0.8 * n as f32;
                        let at = |up: f32, z: f32| [x - 4.2 + n as f32 * 2.1, y + 10.6 + up, -8.6 + z];
                        m.horn(&[at(0.0, 0.0), at(l * 0.5, 0.3), at(l, -0.5)], &[0.8, 0.75, 0.4], 5, "porcelain", [W, IVORY, hx(0xE0B8A0), hx(0x9A6A50), hx(0xC8CCD8)][n]);
                    }
                }
                _ => front(m, i, r, 0.0),
            }
        }
    }
}

/// At the end on the left, low down: it stands there like one of those flowers that things fall into, and it is wet inside.
fn mouth(m: &mut M, k: &Skin) {
    let [x, z] = [-81.4f32, MOUTH.z];
    m.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[4.4, 0.0], [6.4, 3.6], [6.5, 8.4], [4.7, 12.6], [5.2, 15.0], [6.6, 16.8]], 10, k.plate, k.coat);
    m.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[6.6, 16.8], [5.2, 16.0], [3.9, 12.8], [4.8, 6.0], [0.0, 2.0]], 10, "bio_flesh", hx(0x9A6058));
    for i in 0..8 {
        let a = (i as f32 * 45.0 + 20.0).to_radians();
        let at = |r: f32, y: f32| [x + a.sin() * r, y, z + a.cos() * r];
        m.taper(at(6.3, 16.6), at(3.2, 15.2), [1.7, 1.2], [0.3, 0.3], 0.0, "brushed", IVORY);
        m.horn(&[at(5.2, 0.0), at(7.1, 5.6), at(5.4, 12.6), at(7.2, 17.4)], &[1.4, 1.0, 0.8, 1.0], 4, k.bone, k.tint);
    }
    m.joint(LID, [x - 5.6, 17.6, z], |m| {
        m.horn(&[[x - 5.6, 17.6, z - 3.0], [x - 5.6, 17.6, z + 3.0]], &[1.2], 6, k.joint, W);
        // (the lid is a tongue)
        m.taper([x - 5.4, 18.4, z], [x + 1.0, 19.2, z], [11.0, 1.6], [12.0, 1.8], 0.0, k.plate, k.coat);
        m.taper([x + 1.0, 19.2, z], [x + 7.4, 17.8, z], [12.0, 1.8], [5.0, 1.0], 0.0, k.plate, k.coat);
        m.taper([x - 4.6, 17.5, z], [x + 5.6, 17.3, z], [8.4, 0.9], [4.4, 0.6], 0.0, "bio_flesh", hx(0xA86860));
        m.spine([x - 4.6, 19.4, z], [x + 5.6, 19.0, z], 3, 1.9, [0.0, 1.0, 0.0], 0.8, k.bone, k.tint);
    });
    m.gut(&[[x + 4.0, 3.0, z + 4.0], [x + 9.0, 2.4, z + 10.0], [x + 14.0, 5.0, z + 15.0]], 1.6, k.hose, RUB);
}

/// What goes along in front: two masts on a rail, a beam between them that goes up and down, and what hangs from that.
fn gate(m: &mut M, k: &Skin, on: bool, warm: Rgb) {
    let z = LINE;
    for (i, q) in LR.into_iter().enumerate() {
        let x = q * 12.0;
        m.horn(&[[x, 44.0, z], [x, 60.0, z], [x, 118.0, z], [x, 176.0, z], [x, 192.0, z]], &[2.3, 1.5, 1.7, 1.5, 2.2], 6, k.bone, k.tint);
        for n in 0..9 {
            let y = 58.0 + n as f32 * 15.0;
            m.taper([x, y + 1.8, z], [x, y - 1.8, z], [4.4, 4.0], [3.6, 3.2], 0.0, k.bone, k.tint.scale(0.94));
            m.taper([x + q * 0.4, y + 0.4, z - 1.2], [x + q * 1.6, y - 2.6, z - 4.6], [1.5, 1.5], [0.4, 0.4], 0.0, k.bone, k.tint.scale(0.9));
        }
        m.joint(WHEEL[i], [q * 9.0, 42.6, z], |m| {
            m.round([q * 9.0, 42.6, z - 2.4], [q * 9.0, 42.6, z + 2.4], 2.4, 2.4, 9, k.joint, W);
            m.round([q * 9.0, 42.6, z - 2.8], [q * 9.0, 42.6, z + 2.8], 0.8, 0.8, 5, "brass", W);
        });
        m.round([q * 7.0, 192.0, z - 3.0], [q * 7.0, 192.0, z + 3.0], 2.0, 2.0, 8, "brushed", OILED);
    }
    m.taper([-15.0, 45.0, z], [15.0, 45.0, z], [4.4, 4.6], [4.4, 4.6], 0.0, k.plate, k.coat);
    m.taper([-15.0, 191.0, z], [15.0, 191.0, z], [3.6, 4.0], [3.6, 4.0], 0.0, k.plate, k.coat);
    m.bolts([-9.0, 45.0, z - 2.4], [9.0, 45.0, z - 2.4], 3, 1.2, [0.0, 0.0, -1.0]);
    m.round([-4.0, 48.6, z + 0.4], [4.0, 48.6, z + 0.4], 2.6, 2.6, 8, "greeble_dark", W);
    m.bar([-9.4, 48.0, z + 1.6], [-9.4, 191.0, z + 1.6], 0.7, "cable_black", W);
    m.bar([9.4, 48.0, z + 1.6], [9.4, 191.0, z + 1.6], 0.7, "cable_black", W);
    m.joint(WEIGHT, [-12.0, 112.0, z - 3.4], |m| {
        let at = |y: f32| [-12.0, y, z - 2.6];
        m.horn(&[at(122.0), at(119.0), at(112.0), at(104.0), at(100.0)], &[0.6, 1.9, 2.7, 2.2, 0.7], 6, "ribbed", hx(0xC8B8A8));
    });
    m.joint(CAR, [0.0, CAR0, z], |m| {
        let y = CAR0;
        for q in LR {
            m.horn(&[[q * 13.6, y + 5.0, z], [q * 9.0, y + 7.0, z - 0.6], [q * 4.0, y + 4.6, z], [0.0, y + 3.4, z]], &[3.0, 2.0, 2.1, 3.2], 6, k.bone, k.tint);
            m.taper([q * 14.6, y + 5.0, z], [q * 9.6, y + 5.0, z], [8.8, 5.4], [6.0, 5.0], 0.0, k.plate, k.coat);
            m.round([q * 12.0, y + 0.6, z - 3.2], [q * 12.0, y + 0.6, z + 3.2], 1.6, 1.6, 7, "brushed", W);
            m.round([q * 12.0, y + 8.8, z - 3.2], [q * 12.0, y + 8.8, z + 3.2], 1.6, 1.6, 7, "brushed", W);
        }
        m.round([-5.0, y + 9.4, z], [5.0, y + 9.4, z], 2.8, 2.8, 9, "greeble_dark", W);
        if on {
            m.glow(12.0, y + 4.0, z - 2.8, 1.4, 1.4, 0.5, "lamp_white", k.eye);
        }
        // ---- the neck
        let (a, b, c) = ([0.0, y, z], [21.5, 89.0, -24.0], RULE.to_array());
        m.limbed(NECK, [a, b, c], 2.4, k, |m| rule(m, k, on, warm));
    });
}

/// The rule, a hand on it above and one below, and on the top end what it looks with.
fn rule(m: &mut M, k: &Skin, on: bool, warm: Rgb) {
    let [x, y, z] = RULE.to_array();
    m.b(x, y - 15.0, z, 2.2, 30.0, 0.9, "brass");
    for i in 0..15 {
        let up = y - 14.0 + i as f32 * 2.0;
        m.b(x + 0.6, up, z + 0.5, if i % 5 == 2 { 1.0 } else { 0.5 }, 0.24, 0.24, "steel_dark");
    }
    m.taper([x, y, z - 0.4], [x, y, z - 3.0], [4.0, 6.4], [2.6, 3.4], 0.0, k.bone, k.tint);
    for q in LR {
        m.b(x, y + q * 15.0 - 0.7, z, 3.0, 1.4, 1.8, k.joint);
    }
    // (gloves. They are washed, and not often enough)
    let glove = hx(0xF0ECE0);
    for (h, q) in [(0usize, 1.0f32), (1, -1.0)] {
        let o = Vec3::new(x, y + q * 7.0, z);
        m.joint(HAND[h], o.to_array(), |m| {
            m.b(o.x, o.y - 1.8, o.z, 3.4, 3.6, 2.0, "brass");
            let at = |a: f32, b: f32, c: f32| [o.x + a, o.y + b, o.z + c];
            m.horn(&[at(0.0, 0.0, 0.6), at(0.0, 0.0, 3.0)], &[1.2, 1.3], 6, k.bone, k.tint);
            m.horn(&[at(0.0, 0.0, 1.0), at(0.0, 0.0, 2.8)], &[2.7, 2.1], 8, "cloth", glove);
            m.taper(at(0.0, 0.0, 2.4), at(0.0, 0.0, 5.8), [3.4, 4.2], [4.6, 6.4], 0.0, "cloth", glove.scale(0.97));
            for f in 0..4 {
                let thumb = f == 3;
                let side = if thumb { -q } else { q };
                let up = if thumb { q * 1.6 } else { (f as f32 - 1.0) * 2.1 };
                let long = if thumb { 0.88 } else { [1.0, 1.08, 0.94][f] };
                let (a, b) = (at(side * 1.7, up, 5.2), at(side * 4.5 * long, up, 5.2 + 3.9 * long));
                let [i, j] = FINGER[h][f];
                m.joint(i, a, |m| {
                    m.horn(&[a, b], &[1.2, 0.98], 5, "cloth", glove);
                    m.joint(j, b, |m| {
                        m.horn(&[at(side * 4.5 * long, up, 4.9 + 3.9 * long), at(side * 3.8 * long, up, 5.2 + 6.6 * long), at(side * 1.0, up, 5.2 + 8.8 * long)], &[1.08, 0.9, 0.5], 5, "cloth", glove.scale(0.88));
                    });
                });
            }
        });
    }
    // what it looks with, under a hood
    let e = [x, y + 17.4, z + 1.6];
    m.horn(&[[x, y + 14.6, z], [x, y + 16.6, z - 1.2], e], &[1.0, 0.9, 1.1], 5, k.hose, RUB);
    m.joint(EYE, e, |m| {
        let at = |a: f32, b: f32| [e[0], e[1] + a, e[2] + b];
        m.horn(&[at(0.6, -2.2), at(0.9, 0.4), at(0.6, 3.0)], &[1.2, 2.7, 2.9], 8, k.plate, k.coat);
        m.round(at(0.0, 2.4), at(0.0, 3.4), 2.3, 2.1, 9, "brass", OILED);
        m.pic(e[0], e[1] - 1.6, e[2] + 3.5, 3.2, 3.2, [0.0, 180.0, 0.0], "lens", W);
        if on {
            m.glow(e[0], e[1] - 3.2, e[2] + 2.6, 1.6, 0.9, 0.9, "lamp_white", warm);
        }
    });
}

// ---------------------------------------------------------------------------------------- how they hang

/// One time along a row, seconds; and how much of that goes by before it sets out, while it stops on the way, and until it has come to the end. The rest
/// of it, it stands there.
const PASS: f32 = 28.0;
const RISE: f32 = 0.10;
const STOP: f32 = 0.21;
const END: f32 = 0.74;
/// Which row, which way, and at which of them it stops.
fn pass(n: i64) -> (usize, bool, usize) {
    ([0usize, 1, 2, 1][n.rem_euclid(4) as usize], n.rem_euclid(2) == 0, 2 + (hash01(n as u64, &[3]) * 8.0) as usize)
}
fn share(n: i64, i: usize) -> f32 {
    let (_, right, _) = pass(n);
    if right { i as f32 / 11.0 } else { 1.0 - i as f32 / 11.0 }
}
/// How far along the row that one is, and when it gets there.
fn halt(n: i64) -> (f32, f32) {
    let s = share(n, pass(n).2);
    (s, RISE + (END - RISE - STOP) * s)
}
/// How far along the row it is, 0..1, so far through that time.
fn gone(n: i64, k: f32) -> f32 {
    let (s, k1) = halt(n);
    if k < k1 { s * ease(((k - RISE) / (k1 - RISE)).clamp(0.0, 1.0)) } else { s + (1.0 - s) * ease(((k - k1 - STOP) / (END - k1 - STOP)).clamp(0.0, 1.0)) }
}
/// And the other way about: when it comes by the one at that place, in seconds.
fn comes_by(n: i64, i: usize) -> f32 {
    let ((s, k1), x) = (halt(n), share(n, i));
    let back = |y: f32| 0.5 - (((1.0 - 2.0 * y.clamp(0.0, 1.0)).asin()) / 3.0).sin();
    let k = if x < s { RISE + (k1 - RISE) * back(x / s) } else { k1 + STOP + (END - k1 - STOP) * back((x - s) / (1.0 - s).max(1e-3)) };
    (n as f32 + k) * PASS
}
/// Which hook it is about, and what it has in its hands. (When it has let go of that nobody tells it any more, so whatever comes after that says it itself.)
fn knows(c: &Cue) -> (usize, Cargo) {
    let told = matches!(c.beat.what, HANG | PAT | HOME | LAY | REFUSE | DUST);
    let l = c.load.unwrap_or(Cargo::a_limb(told && c.beat.arg & LEG != 0));
    ((if told { c.beat.arg & 63 } else { l.to }).min(35) as usize, l)
}
/// How each of them hangs: swinging a little after it has been touched; and one of them turns, by itself and very slowly, until it is put straight.
fn hangs(c: &Cue, i: usize) -> (Vec3, Quat) {
    let h = hook(i);
    let (r, x) = (i / 12, i % 12);
    let n = (c.t / PASS).floor() as i64;
    let (t0, t1) = (c.t - c.since(), c.t + (1.0 - c.k) * c.beat.secs);
    let (mut swing, mut turn) = (0.0, 0.0);
    // (only what has been touched swings. While it is busy elsewhere nobody touches them)
    let (until, much) = match c.beat.what {
        IDLE => (c.t, 1.0),
        COME | GO => (t0, 1.0),
        HOME => (t1, ease(c.k)),
        _ => (c.t, 0.0),
    };
    for m in n - 1..=n {
        let (row, right, stop) = pass(m);
        let at = comes_by(m, x);
        if row == r && x != stop && at < until.min(c.t) {
            let d = c.t - at;
            swing += much * 9.0 * if right { 1.0 } else { -1.0 } * (-d * 0.62).exp() * (d * 5.4).sin();
        }
    }
    for m in n..=n + 2 {
        let (row, _, stop) = pass(m);
        if row == r && x == stop {
            let from = m as f32 * PASS;
            let k1 = halt(m).1;
            let side = if hash01(m as u64, &[4]) < 0.5 { -1.0 } else { 1.0 };
            let put = ((c.t - from - (k1 + STOP * 0.40) * PASS) / 1.1).clamp(0.0, 1.0);
            turn += side * 24.0 * ease(((c.t - from + 30.0) / 22.0).clamp(0.0, 1.0)) * (1.0 - ease(put));
        }
    }
    // whoever hangs something up, or takes it down, brushes against what hangs beside it
    if matches!(c.beat.what, HANG | UNHOOK) {
        let to = knows(c).0;
        if to / 12 == r && to.abs_diff(i) == 1 {
            let d = (c.k - 0.25).max(0.0) * c.beat.secs;
            swing += 6.0 * if i > to { 1.0 } else { -1.0 } * (-d * 0.9).exp() * (d * 5.0).sin() * (1.0 - c.from(0.9, 1.0));
        }
    }
    let q = Quat::from_rotation_z(swing.to_radians()) * Quat::from_rotation_y(turn.to_radians());
    (h + q * Vec3::NEG_Y * DROP, q)
}

// ---------------------------------------------------------------------------------------- how it stands

/// Where the gate is, how high the beam, and what the rule and the two hands are doing.
#[derive(Clone, Copy)]
struct Reach {
    x: f32,
    car: f32,
    /// the middle of the rule, how it is turned (as it is drawn it is upright, and the palms look to the rows), and which way the neck bends
    at: Vec3,
    turn: Quat,
    elbow: Vec3,
    /// how far from the middle each hand is, how far they are shut, and how far down along it the middle of the limb is
    hands: [f32; 2],
    shut: [f32; 2],
}
impl Reach {
    fn to(self, o: Reach, k: f32) -> Reach {
        let l = |a: f32, b: f32| a + (b - a) * k;
        Reach { x: l(self.x, o.x), car: l(self.car, o.car), at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), elbow: self.elbow.lerp(o.elbow, k), hands: [0, 1].map(|i| l(self.hands[i], o.hands[i])), shut: [0, 1].map(|i| l(self.shut[i], o.shut[i])) }
    }
}
const FRONT: Vec3 = Vec3::new(0.0, 0.25, -1.0);
/// The beam is so high over the rule that the neck hangs down from it almost straight; and no higher than it goes.
fn beam(y: f32) -> f32 {
    (y + 42.0).min(184.0)
}
/// From the rule to the middle of what is in the hands.
fn palm(l: &Cargo) -> f32 {
    5.6 + l.half.z * 0.9
}
/// Lying on the belt: which way it is turned.
fn flat() -> Quat {
    both(Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y)
}
/// Round, so that the palms look into the room.
fn about(by: f32) -> Quat {
    Quat::from_rotation_y(by.to_radians())
}
/// On the belt it takes them by the tips of its fingers, for there is something under them; and only then as one takes hold of a thing.
fn tips(c: &Cue) -> f32 {
    match c.beat.what { TAKE => 2.6 * (1.0 - c.from(0.58, 0.72)), LAY => 2.6 * c.from(0.26, 0.42), _ => 0.0 }
}
fn grips(l: &Cargo) -> [f32; 2] {
    [l.half.y * 0.52, -l.half.y * 0.50]
}
/// The gate goes no further than the rail does: for the last hook in a row the neck has to lean.
fn within(x: f32) -> f32 {
    x.clamp(-71.0, 71.0)
}
/// The limb is there and turned like that, and the hands have it.
fn having(l: &Cargo, mid: Vec3, turn: Quat, shut: f32) -> Reach {
    let at = mid - turn * Vec3::Z * palm(l);
    Reach { x: within(mid.x), car: beam(at.y), at, turn, elbow: FRONT, hands: grips(l), shut: [shut; 2] }
}
/// Over the belt, `up` over whatever lies there.
fn at_belt(l: &Cargo, up: f32, shut: f32) -> Reach {
    let h = having(l, PORT + Vec3::Y * up, flat(), shut);
    Reach { car: h.at.y + 34.0, ..h }
}
/// In front of the gate, upright, where one can see it.
fn shown(l: &Cargo) -> Reach {
    having(l, Vec3::new(0.0, 69.0, -48.0), about(180.0), 1.0)
}
/// In front of a hook; and so far out from it, and so high over where it will hang.
fn by_hook(c: &Cue, l: &Cargo, i: usize, out: f32, up: f32, shut: f32) -> Reach {
    let (mid, turn) = hangs(c, i);
    having(l, mid + Vec3::new(0.0, up, -out), turn, shut)
}
/// Over the mouth: held by the top end, and let down.
fn at_mouth(l: &Cargo, up: f32, shut: f32) -> Reach {
    let turn = about(-90.0);
    let low = 17.0;
    let at = MOUTH + Vec3::Y * (up + low) - turn * Vec3::Z * palm(l);
    let g = grips(l);
    Reach { x: MOUTH.x + 21.0, car: at.y + 40.0, at, turn, elbow: Vec3::new(1.0, 0.0, 0.4), hands: [(g[0] + 3.0 - low).max(-13.0), (g[0] - 2.4 - low).max(-14.4)], shut: [shut; 2] }
}

/// Nothing to do: along the rows, and what it does on the way.
fn stroll(c: &Cue, t: f32) -> Reach {
    let n = (t / PASS).floor() as i64;
    let k = t / PASS - n as f32;
    let (row, right, stop) = pass(n);
    let (was, _, _) = pass(n - 1);
    let y = |r: usize| LOW + ROW * r as f32 - DROP;
    let s = gone(n, k);
    let x = (if right { s } else { 1.0 - s } * 11.0 - 5.5) * APART;
    let up = y(was) + (y(row) - y(was)) * ease((k / RISE).min(1.0));
    // it runs its fingers along them, the lower hand a little ahead
    let ahead = if right { 1.0 } else { -1.0 } * (2.0 * ease((k / RISE).min(1.0)) - 1.0);
    let along = Reach {
        x: within(x - ahead * 5.0),
        car: beam(up),
        at: Vec3::new(x - ahead * 5.0, up - 1.0, -17.6 + 0.6 * (t * 0.7).sin()),
        turn: about(ahead * 24.0) * Quat::from_rotation_z((ahead * 5.0f32).to_radians()),
        elbow: FRONT,
        hands: [8.0 + 0.8 * (t * 0.5).sin(), -4.0 + 1.6 * (t * 0.9).sin()],
        shut: [0.35, -0.5],
    };
    // and there it stops. One does not hang as it should
    let u = ((k - halt(n).1) / STOP).clamp(0.0, 1.0);
    let i = row * 12 + stop;
    let l = Cargo::a_limb(false);
    let near = by_hook(&Cue { t, beat: Beat::new(IDLE, 6.0), ..*c }, &l, i, 0.0, 0.0, 0.0);
    let grip = ease(((u - 0.22) / 0.12).clamp(0.0, 1.0)) * (1.0 - ease(((u - 0.66) / 0.10).clamp(0.0, 1.0)));
    let back = Vec3::NEG_Z * (5.0 * (1.0 - ease(((u - 0.08) / 0.16).clamp(0.0, 1.0))) + 5.0 * ease(((u - 0.70) / 0.12).clamp(0.0, 1.0)));
    let fix = Reach { at: near.at + back, shut: [grip; 2], ..near };
    along.to(fix, ease((u / 0.14).min(1.0)) * (1.0 - ease(((u - 0.86) / 0.14).clamp(0.0, 1.0))))
}
/// At the end of a row it stands still for a while: how far it is from what it did before, how much of that is for whoever stands there (every other time it is
/// for nobody), and how far through it.
fn stands(c: &Cue, t: f32) -> (f32, f32, f32) {
    let n = (t / PASS).floor();
    let k = ((t / PASS - n - END) / (1.0 - END)).clamp(0.0, 1.0);
    let near = if (n as i64).rem_euclid(2) == 1 { 0.0 } else { c.eye.map_or(0.0, |e| 1.0 - ease(((e.length() - 100.0) / 210.0).clamp(0.0, 1.0))) };
    (ease((k / 0.16).min(1.0)) * (1.0 - ease(((k - 0.86) / 0.14).clamp(0.0, 1.0))), near, k)
}
/// (`heed`: how much of it still is, or already is, for whoever stands there: it lets go of that before it goes to work, and does not take it up before it is back.)
fn idle(c: &Cue, t: f32, heed: f32) -> Reach {
    let h = stroll(c, t);
    let (still, near, k) = stands(c, t);
    let near = near * heed;
    // it folds its hands, and waits, as somebody does who has been told that he will be sent for
    let rub = 0.7 * (t * 2.1).sin() * still;
    let folded = Reach { car: (h.car + 4.0).min(184.0), at: h.at + Vec3::new(0.0, 4.0, -1.0), turn: Quat::from_rotation_z(0.05), hands: [2.7 + rub, -2.7 + rub * 0.6], shut: [0.25, 0.15], ..h };
    let h = h.to(folded, still * (1.0 - near));
    let much = still * near;
    let Some(e) = c.eye.filter(|_| much > 0.0) else { return h };
    // or it takes somebody's measure: as long as an arm; and across, from one shoulder to the other; and once more, for one does not want to have to do it again
    let d = Vec3::new(e.x - h.x, 0.0, (e.z - LINE).min(-20.0));
    let round = 180.0 + (-d.x).atan2(-d.z).to_degrees().clamp(-50.0, 50.0);
    let roll = 90.0 * ease(((k - 0.44) / 0.10).clamp(0.0, 1.0)) * (1.0 - ease(((k - 0.72) / 0.10).clamp(0.0, 1.0)));
    let long = 3.0 + 5.8 * ease(((k - 0.22) / 0.12).clamp(0.0, 1.0)) - 2.4 * ease(((k - 0.52) / 0.10).clamp(0.0, 1.0)) + 2.4 * ease(((k - 0.76) / 0.06).clamp(0.0, 1.0));
    let y = (e.y - 8.0).clamp(66.0, 150.0);
    // (the turn is made here and not left to chance, for it is half a turn, and there are two ways to make that)
    let x = h.x.clamp(-62.0, 62.0);
    let up = h.at.lerp(Vec3::new(x, y, LINE + 8.0), much);
    Reach { x: h.x + (x - h.x) * much, car: h.car + (beam(up.y) - h.car) * much, at: up, turn: h.turn.slerp(Quat::IDENTITY, (much * 3.0).min(1.0)) * about(round * much) * Quat::from_rotation_z((roll * much).to_radians()), hands: [h.hands[0] + (long - h.hands[0]) * much, h.hands[1] + (-long - h.hands[1]) * much], shut: h.shut.map(|v| v + (-0.3 - v) * much), ..h }
}

/// How the limb is turned over in the hands while it is looked at, degrees about its own length.
fn twist(c: &Cue) -> f32 {
    match c.beat.what {
        READ if c.beat.arg == 0 => 170.0 * c.from(0.06, 0.42) - 170.0 * c.from(0.58, 0.94),
        READ if c.beat.arg == 1 => 26.0 * hump(c.k),
        MATCH => 40.0 * c.over(0.34, 0.46, 0.60, 0.72),
        _ => 0.0,
    }
}
fn held(c: &Cue) -> Reach {
    let (to, l) = knows(c);
    let b = c.beat;
    let (t0, t1) = (c.t - c.since(), c.t + (1.0 - c.k) * b.secs);
    // from in front of the gate to behind it, with half a turn on the way; `k` of it
    let through = |x: f32, y: f32, z: f32, k: f32| {
        let turn = 180.0 * (1.0 - k);
        having(&l, Vec3::new(x + 3.6 * hump(k), y, z), about(turn), 1.0)
    };
    match b.what {
        COME => idle(c, t0, 1.0 - c.from(0.0, 0.42)).to(at_belt(&l, 18.0, 0.0), c.from(0.20, 0.96)),
        TAKE => {
            let h = at_belt(&l, 18.0, 0.0).to(at_belt(&l, 0.0, 0.0), c.from(0.0, 0.34));
            let hard = 0.62 + 0.38 * c.from(0.60, 0.72);
            let h = Reach { shut: [hard * c.from(0.34, 0.46), hard * c.from(0.38, 0.50)], ..h };
            let h = h.to(at_belt(&l, 16.0, 1.0), c.from(0.52, 0.72)).to(shown(&l), c.from(0.64, 1.0));
            Reach { at: h.at - h.turn * Vec3::Z * tips(c), ..h }
        }
        READ => {
            let h = shown(&l);
            // one hand holds it, and the other goes down it, and tries whatever there is on the end
            let down = c.over(0.08, 0.30, 0.76, 0.94);
            let lean = Quat::from_rotation_z((if b.arg == 2 { 24.0 } else { 9.0 } * hump(c.k)).to_radians());
            let hands = if b.arg == 1 { [h.hands[0], h.hands[1] - (l.half.y * 0.46) * down] } else { h.hands };
            let shut = if b.arg == 1 { [1.0, 1.0 - 0.6 * down] } else { [1.0; 2] };
            Reach { at: h.at + Vec3::Y * 4.0 * hump(c.k), turn: h.turn * lean, hands, shut, ..h }
        }
        CARRY => {
            let (mid, _) = hangs(c, to);
            let (a, z) = (Vec3::new(0.0, 69.0, -48.0), -13.5);
            let k = c.from(0.0, 0.40);
            // (upright through the gate, and then along the row to where it belongs, and past its neighbours, near enough to touch)
            let (x, y) = (a.x + (mid.x - a.x) * c.from(0.30, 0.98), a.y + (mid.y + 4.0 - a.y) * c.from(0.26, 0.90));
            let h = through(x, y, a.z + (z - a.z) * k, k);
            h.to(by_hook(c, &l, to, 13.5, 4.0, 1.0), c.from(0.86, 1.0))
        }
        HANG => {
            let h = by_hook(c, &l, to, 13.5, 4.0, 1.0).to(by_hook(c, &l, to, 0.0, 4.0, 1.0), c.from(0.0, 0.36));
            let h = h.to(by_hook(c, &l, to, 0.0, 0.0, 1.0), thud(c.from(0.40, 0.56)));
            Reach { shut: [1.0 - c.from(0.68, 0.80); 2], ..h }.to(by_hook(c, &l, to, 8.0, 0.0, 0.0), c.from(0.78, 1.0))
        }
        PAT => {
            // it stands back, looks at it, and puts two fingers to it, though there was nothing wrong
            let h = by_hook(c, &l, to, 8.0, 0.0, 0.0);
            let touch = c.over(0.30, 0.42, 0.74, 0.88);
            Reach { at: h.at + Vec3::new(0.0, 0.0, 6.0 * touch - 2.0 * c.over(0.0, 0.2, 0.3, 0.4)), turn: h.turn * Quat::from_rotation_z((4.0 * (c.k * 14.0).sin() * touch).to_radians()), hands: [h.hands[0], h.hands[1] + 3.0 * touch * (c.k * 11.0).sin()], shut: [-0.2, 0.2 * touch], ..h }
        }
        HOME => {
            let from = match c.was.what {
                LAY => at_belt(&l, 18.0, 0.0),
                REFUSE | DUST => wiped(&l, 1.0),
                _ => by_hook(c, &l, to, 8.0, 0.0, 0.0),
            };
            from.to(idle(c, t1, c.from(0.60, 1.0)), c.from(0.02, 0.82))
        }
        REFUSE => {
            // through the gate with it, to the end on the left, and down
            let a = Vec3::new(0.0, 69.0, -48.0);
            let k = c.from(0.0, 0.26);
            let h = through(a.x - 40.0 * c.from(0.12, 0.44), a.y, a.z + 34.0 * k, k);
            let h = h.to(at_mouth(&l, 34.0, 1.0), c.from(0.24, 0.52)).to(at_mouth(&l, 0.0, 1.0), slam(c.from(0.52, 0.72)));
            Reach { shut: [1.0 - c.from(0.74, 0.79); 2], ..h }.to(wiped(&l, 0.0), c.from(0.80, 1.0))
        }
        DUST => {
            let h = wiped(&l, c.from(0.0, 0.2));
            // (one hand against the other, twice, thrice)
            let rub = c.over(0.12, 0.28, 0.78, 0.92);
            Reach { hands: [2.6 + 4.0 * (1.0 - rub) + 1.0 * rub * (c.since() * 9.0).sin(), -2.6 - 4.0 * (1.0 - rub) + 1.0 * rub * (c.since() * 9.0).sin()], ..h }
        }
        GO => idle(c, t0, 1.0 - c.from(0.0, 0.42)).to(by_hook(c, &l, to, 8.0, 0.0, 0.0), c.from(0.20, 0.96)),
        UNHOOK => {
            let h = by_hook(c, &l, to, 8.0, 0.0, 0.0).to(by_hook(c, &l, to, 0.0, 0.0, 0.0), c.from(0.0, 0.26));
            let h = Reach { shut: [c.from(0.26, 0.38), c.from(0.30, 0.42)], ..h };
            h.to(by_hook(c, &l, to, 0.0, 4.0, 1.0), slam(c.from(0.44, 0.60))).to(by_hook(c, &l, to, 13.5, 4.0, 1.0), c.from(0.64, 1.0))
        }
        BACK => {
            // out from between the rows into the light with it
            let (mid, _) = hangs(c, to);
            let k = c.from(0.36, 0.92);
            let (x, y) = (mid.x + (0.0 - mid.x) * c.from(0.0, 0.70), mid.y + 4.0 + (69.0 - mid.y - 4.0) * c.from(0.08, 0.76));
            by_hook(c, &l, to, 13.5, 4.0, 1.0).to(through(x, y, -13.5 - 34.5 * k, 1.0 - k), c.from(0.0, 0.12))
        }
        LAY => {
            let h = shown(&l).to(at_belt(&l, 16.0, 1.0), c.from(0.0, 0.40)).to(at_belt(&l, 0.0, 1.0), c.from(0.34, 0.58));
            let hard = 1.0 - 0.38 * c.from(0.26, 0.42);
            let h = Reach { shut: [hard * (1.0 - c.from(0.62, 0.72)), hard * (1.0 - c.from(0.66, 0.76))], ..h }.to(at_belt(&l, 18.0, 0.0), c.from(0.80, 1.0));
            Reach { at: h.at - h.turn * Vec3::Z * tips(c), ..h }
        }
        MATCH => {
            // next to another one, to see whether they were ever a pair; and back
            let o = other(to, b.arg);
            let from = by_hook(c, &l, to, 13.5, 4.0, 1.0);
            let beside = hangs(c, o).0 + Vec3::new(-6.7, 0.0, -11.0);
            let there = having(&l, beside, about(0.0), 1.0);
            let h = from.to(there, c.over(0.02, 0.30, 0.74, 1.0));
            Reach { at: h.at + Vec3::Y * 1.6 * (c.since() * 2.6).sin() * c.over(0.30, 0.40, 0.60, 0.72), ..h }
        }
        _ => idle(c, c.t, 1.0),
    }
}
/// The hands over the mouth when it has shut: a little way up, and together.
fn wiped(l: &Cargo, k: f32) -> Reach {
    let h = at_mouth(l, 34.0, 0.0);
    let at = h.at + Vec3::new(9.0 * k, 14.0 * k, 0.0);
    Reach { at, car: beam(at.y), hands: [2.6 + 4.0, -2.6 - 4.0], shut: [-0.3; 2], ..h }
}
/// Which other one it holds it against: in the same row, a few hooks on.
fn other(to: usize, arg: u8) -> usize {
    let (r, i) = (to / 12, to % 12);
    r * 12 + (i + 2 + arg as usize % 6) % 12
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let h = held(c);
    j.slide(GATE, Vec3::X * h.x);
    j.slide(CAR, Vec3::Y * (h.car - CAR0));
    j.slide(WEIGHT, Vec3::Y * (CAR0 - h.car) * 0.62);
    for w in WHEEL {
        j.turn(w, Vec3::NEG_Z, h.x / 2.4 * 57.3);
    }
    // (it is never quite still, like anybody who holds something up)
    let at = h.at + Vec3::new(0.0, 0.35 * c.sway(0.31, 0.0), 0.0);
    j.reach(NECK, at, h.elbow);
    j.face(NECK[2], h.turn, 1.0);

    // ---- the hands along the rule, and the fingers
    let busy = b.what != IDLE;
    let much = if busy { 0.0 } else { let (still, near, _) = stands(c, c.t); still * near };
    for i in 0..2 {
        j.slide(HAND[i], Vec3::Y * (h.hands[i] - [7.0, -7.0][i]));
        for (f, [root, knuckle]) in FINGER[i].into_iter().enumerate() {
            let side = if (f == 3) == (i == 0) { -1.0 } else { 1.0 };
            let shut = h.shut[i];
            // less than nothing is stretched out; each of them has a will of its own
            let own = c.sway(0.43, f as f32 * 0.23 + i as f32 * 0.5);
            let tries = if b.what == READ && b.arg == 1 && i == 1 { c.over(0.26, 0.34, 0.70, 0.78) * ((c.since() * 7.0 - f as f32 * 0.9).sin().max(0.0)) } else { 0.0 };
            let pats = if b.what == PAT && i == 1 { 14.0 * (c.since() * 8.0).sin().max(0.0) * c.over(0.4, 0.5, 0.66, 0.74) } else { 0.0 };
            let open = 34.0 * (1.0 - shut.max(0.0)) - 40.0 * (-shut).max(0.0) + 4.0 * own * (1.0 - shut.max(0.0)) - pats;
            let tip = 20.0 * (1.0 - shut.max(0.0)) + 40.0 * (-shut).max(0.0) + 6.0 * own * (1.0 - shut.max(0.0)) - 38.0 * tries;
            j.turn(root, Vec3::Y, side * open).turn(knuckle, Vec3::Y, side * tip);
        }
    }

    // ---- what it looks with: at what it has in its hands, at the stamp, at the number over the hook; and at whoever is there
    let (to, l) = knows(c);
    let mid = at + h.turn * Vec3::Z * palm(&l);
    let glance = c.eye.map_or(0.0, |_| ease(((c.t * 0.29).sin() * 3.0 - 2.0).clamp(0.0, 1.0)));
    let look = match b.what {
        IDLE => mid.lerp(c.eye.unwrap_or(mid), much.max(glance)),
        READ => mid + h.turn * Vec3::Y * l.half.y * match b.arg { 0 => (c.k * 7.0).sin() * 0.8, 1 => -0.9 * c.over(0.1, 0.3, 0.8, 0.95), _ => 0.7 },
        CARRY | GO => mid.lerp(hook(to) + Vec3::Y * 8.0, c.from(0.3, 0.6)),
        PAT => mid + Vec3::Y * 12.0 * (c.k * 6.0).cos(),
        MATCH => mid + Vec3::X * 7.0 * c.sway(0.5, 0.0),
        _ => mid,
    };
    let e = j.pivot(EYE);
    let gaze = (look - e).normalize_or(Vec3::Z);
    j.face(EYE, both(Vec3::Z, Vec3::Y, gaze, h.turn * Vec3::Y), 1.0);

    // ---- the mouth at the side: it is open when it is wanted, and otherwise only sometimes
    let open = match b.what {
        REFUSE => 104.0 * c.from(0.18, 0.40) * (1.0 - slam(c.from(0.84, 0.96))),
        _ => 7.0 * (c.sway(0.045, 0.0) * 3.0 - 2.0).max(0.0),
    };
    j.turn(LID, Vec3::Z, open);
    // ---- and a drawer, for the card
    for (i, d) in DRAWER.into_iter().enumerate() {
        let out = match b.what {
            HANG | LAY | REFUSE if to % 3 == i => 9.0 * c.over(0.10, 0.34, 0.66, 0.74),
            IDLE => 4.0 * ((c.t * 0.07 + i as f32 * 2.1).sin() * 6.0 - 5.0).max(0.0),
            _ => 0.0,
        };
        j.slide(d, Vec3::NEG_Z * out);
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let hung = |i: usize| { let (p, q) = hangs(c, i); Some(Grip::new(place(p, q))) };
    if let Some(l) = c.load.filter(|_| hand == 0) {
        let to = l.to.min(35) as usize;
        let lies = Some(Grip::new(place(PORT, flat())));
        let held = || {
            let m = j.at(NECK[2]);
            let q = Quat::from_mat3a(&m.matrix3).normalize();
            let low = if c.is(REFUSE) { 17.0 * c.from(0.24, 0.52) } else { 0.0 };
            let turn = q * Quat::from_rotation_y(twist(c).to_radians());
            Some(Grip::new(place(m.transform_point3(RULE) + q * Vec3::new(0.0, -low, palm(&l) + tips(c)), turn.normalize())))
        };
        return match c.beat.what {
            COME => lies,
            TAKE if c.k < 0.51 => lies,
            LAY if c.k > 0.60 => lies,
            REFUSE if c.k > 0.73 => Some(Grip::new(place(MOUTH, about(-90.0)))),
            HANG if c.k > 0.58 => hung(to),
            UNHOOK if c.k < 0.43 => hung(to),
            GO | PAT => hung(to),
            HOME | DUST if c.was.what != LAY => hung(to),
            IDLE => hung(to),
            HOME => lies,
            _ => held(),
        };
    }
    if hand < 36 { hung(hand as usize) } else { None }
}

// ---------------------------------------------------------------------------------------- what it does

/// What a beat has to know that goes on when there is nothing in its hands any more.
fn tells(l: &Cargo) -> u8 {
    l.to.min(35) | if l.half.y > 12.4 { LEG } else { 0 }
}
fn reads(r: &mut Rng, v: &mut Vec<Beat>, n: usize) {
    let mut left = vec![0u8, 1, 2];
    for _ in 0..n.min(3) {
        let what = left.remove(r.below(left.len()));
        v.push(Beat::of(READ, what, r.range(2.8, 4.6)).does(if what == 2 { Does::Books } else { Does::Nothing }).at(0.7));
    }
}
fn put_away(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if load.sort != Sort::Limb {
        return vec![];
    }
    let mut v = vec![Beat::of(COME, r.below(3) as u8, r.range(3.4, 4.6)), Beat::new(TAKE, r.range(3.2, 4.2))];
    let n = 1 + r.below(3);
    reads(r, &mut v, n);
    if load.to == 255 {
        v.push(Beat::of(REFUSE, tells(load), r.range(6.0, 7.6)).does(Does::Gives(0, 2)).at(0.76));
        if r.chance(0.8) {
            v.push(Beat::of(DUST, tells(load), r.range(2.2, 3.2)));
        }
    } else {
        v.push(Beat::new(CARRY, r.range(5.0, 7.0)));
        if r.chance(0.3) {
            v.push(Beat::of(MATCH, r.below(6) as u8, r.range(4.6, 6.4)));
        }
        v.push(Beat::of(HANG, tells(load), r.range(3.4, 4.4)).does(Does::Own(1)).at(0.62));
        for _ in 0..r.below(3) {
            v.push(Beat::of(PAT, tells(load), r.range(2.2, 3.4)));
        }
    }
    v.push(Beat::of(HOME, tells(load), r.range(4.0, 5.4)));
    v
}
fn fetch(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if load.sort != Sort::Limb {
        return vec![];
    }
    let mut v = vec![Beat::of(GO, r.below(3) as u8, r.range(3.8, 5.0)), Beat::of(UNHOOK, r.below(2) as u8, r.range(3.0, 4.0))];
    if r.chance(0.25) {
        v.push(Beat::of(MATCH, r.below(6) as u8, r.range(4.4, 6.0)));
    }
    v.push(Beat::new(BACK, r.range(5.0, 6.6)));
    let n = r.below(3);
    reads(r, &mut v, n);
    v.push(Beat::of(LAY, tells(load), r.range(3.8, 4.8)).does(Does::Gives(0, 1)).at(0.74));
    v.push(Beat::of(HOME, tells(load), r.range(4.0, 5.4)));
    v
}
fn turn_over(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if load.sort != Sort::Limb {
        return vec![];
    }
    let mut v = vec![Beat::of(GO, r.below(3) as u8, r.range(3.8, 5.0)), Beat::of(UNHOOK, r.below(2) as u8, r.range(3.0, 4.0))];
    if r.chance(0.7) {
        v.push(Beat::new(BACK, r.range(5.0, 6.6)));
        let n = 1 + r.below(3);
        reads(r, &mut v, n);
        v.push(Beat::new(CARRY, r.range(5.0, 7.0)));
    }
    for _ in 0..1 + r.below(2) {
        v.push(Beat::of(MATCH, r.below(6) as u8, r.range(4.6, 6.4)));
    }
    v.push(Beat::of(HANG, tells(load), r.range(3.4, 4.4)).does(Does::Own(1)).at(0.62));
    for _ in 0..1 + r.below(2) {
        v.push(Beat::of(PAT, tells(load), r.range(2.2, 3.4)));
    }
    v.push(Beat::of(HOME, tells(load), r.range(4.0, 5.4)));
    v
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // the lamps are brightest where it is at work
    let x = j.pivot(CAR).x;
    for y in [LOW + 14.0, LOW + ROW + 14.0] {
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(x * 0.7, y, -20.0), way: Vec3::X * 96.0, much: 0.42, hue: 0xFFE0B8 });
    }
    let e = j.pivot(EYE);
    let gaze = Quat::from_mat3a(&j.at(EYE).matrix3) * Vec3::Z;
    let flash = if c.is(READ) && c.beat.arg == 2 { 1.6 * c.over(0.66, 0.68, 0.72, 0.80) } else { 0.0 };
    out.push(Fx { what: Stuff::Glow, at: e + gaze * 6.0, way: Vec3::X * 56.0, much: 0.45 + flash, hue: 0xFFF0D8 });
    if c.is(REFUSE) && (0.76..0.9).contains(&c.k) {
        out.push(Fx { what: Stuff::Dust, at: MOUTH + Vec3::Y * 8.0, way: Vec3::Y * 22.0, much: 1.0 - (c.k - 0.76) / 0.14, hue: 0x8A8078 });
    }
}

fn feels(_: &Beat) -> Touch {
    // (nobody is in an arm)
    Touch::Nothing
}
fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME | GO | HOME => &[Heard(0.02, "trolley", 0.5), Heard(0.90, "clamp", 0.3)],
        TAKE => &[Heard(0.05, "servo", 0.4), Heard(0.44, "click", 0.4), Heard(0.60, "servo", 0.4)],
        READ => match b.arg {
            0 => &[Heard(0.10, "ratchet", 0.3), Heard(0.62, "ratchet", 0.3)],
            1 => &[Heard(0.34, "tick", 0.5), Heard(0.44, "tick", 0.5), Heard(0.54, "tick", 0.5), Heard(0.64, "tick", 0.5)],
            _ => &[Heard(0.40, "aperture", 0.4), Heard(0.70, "stamp", 0.4)],
        },
        CARRY | BACK => &[Heard(0.05, "servo", 0.4), Heard(0.30, "trolley", 0.6), Heard(0.96, "clamp", 0.3)],
        MATCH => &[Heard(0.06, "trolley", 0.4), Heard(0.40, "servo", 0.3), Heard(0.76, "trolley", 0.4)],
        HANG => &[Heard(0.20, "drawer", 0.4), Heard(0.44, "hook_on", 0.7), Heard(0.72, "drawer", 0.5)],
        UNHOOK => &[Heard(0.30, "click", 0.4), Heard(0.56, "hook_on", 0.6)],
        PAT => &[Heard(0.46, "cloth", 0.4), Heard(0.58, "cloth", 0.4)],
        LAY => &[Heard(0.05, "servo", 0.4), Heard(0.20, "drawer", 0.4), Heard(0.56, "drop_in", 0.6)],
        REFUSE => &[Heard(0.04, "servo", 0.4), Heard(0.14, "trolley", 0.6), Heard(0.70, "drop_in", 0.6), Heard(0.94, "hatch", 0.7)],
        DUST => &[Heard(0.24, "cloth", 0.5), Heard(0.44, "cloth", 0.5), Heard(0.64, "cloth", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::LIBRARY,
    draw: frame,
    calls: "the library",
    says: "Arms and legs, on hooks, by number. It puts them away and it finds them again.",
    ways: &[
        Way { calls: "put away", says: "One off the belt, looked at, and hung where it belongs. What is not worth a hook goes in at the side.", plan: put_away },
        Way { calls: "fetch", says: "One is wanted. It goes out on the belt.", plan: fetch },
        Way { calls: "turn over", says: "It takes one down, holds it against another, thinks about it, and hangs it up again.", plan: turn_over },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("hangers", 0.4)),
    places: 36,
    ports: &[Port { at: [0.0, 29.0, -54.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 29.0, -54.0], way: [1.0, 0.0, 0.0] }, Port { at: [-84.0, 12.0, -20.0], way: [0.0, -1.0, 0.0] }],
    solid: &[[-88.0, 0.0, -8.0, 88.0, 204.0, 38.0], [-88.0, 0.0, -34.0, 88.0, 50.0, -8.0]],
}];
