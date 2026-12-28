//! What there is in the works where androids are made and mended, and in the yard they come to afterwards.
//!
//! Steel, rubber and hoses, and a great deal of light on whatever is on the bench. Where an arm, a leg or a body is hung
//! up to be taken down again there is a peg for it, and round the peg its outline, so that anybody can see what is
//! missing; the pegs are in tables beside the shapes, and `world/berths.rs` reads them. Machines turn over by themselves
//! for as long as nobody has put them off: `fill` under a half is off, or, for a while, somebody working at one.

use super::heads::Seat;
use super::limbs::{self, Bit, Make, RUB};
use super::*;
use crate::world::props::GOING;

const fn peg(x: f32, y: f32, z: f32) -> Seat {
    Seat { at: [x, y, z], turn: [0.0; 3] }
}
/// Where the shoulder of an arm goes on a rack of them, and it hangs from there.
pub const ARMS: [Seat; 4] = [peg(-26.0, 62.0, 0.2), peg(-5.6, 62.0, 0.2), peg(5.6, 62.0, 0.2), peg(26.0, 62.0, 0.2)];
/// The hip of a leg.
pub const LEGS: [Seat; 3] = [peg(-24.0, 60.0, 0.0), peg(0.0, 60.0, 0.0), peg(24.0, 60.0, 0.0)];
/// The ring of a body that a head goes on.
pub const TRUNKS: [Seat; 2] = [peg(-28.0, 57.0, 0.0), peg(10.0, 57.0, 0.0)];
/// Where somebody's soles go, or, of a trunk in straps, the underside of the hips.
pub const PLINTH_AT: Seat = peg(0.0, 8.4, 0.0);
pub const POST_AT: Seat = peg(0.0, 1.8, -3.0);
pub const FRAME_AT: Seat = peg(0.0, 3.0, 0.0);
pub const CASE_AT: Seat = peg(0.0, 3.4, -1.0);
pub const RIG_AT: Seat = Seat { at: [0.0, 16.2, -7.6], turn: [14.0, 0.0, 0.0] };

/// Is a machine going? They go by themselves, and while somebody is at them; not when they have been put off.
fn going(f: f32) -> bool {
    f > 0.5 || f == GOING
}
/// The coat of paint this works gives its machines, and the steel under it.
fn coat(s: &Look) -> (&'static str, Rgb) {
    match (s.culture, s.tier) {
        (_, 0) => ("rust_plate", W),
        (3, _) => ("cladding_black", W),
        (_, 1) => ("plastic", s.one(710, &[hx(0x7E8E70), hx(0x8C8478)])),
        (_, 2) => ("plastic", s.one(710, &[hx(0x5E8078), hx(0xC89A3C), hx(0x64788E)])),
        _ => ("cladding_white", W),
    }
}
/// The dark shape of something on a white board, so that one can see that it is not there.
fn outline(m: &mut M, x: f32, y: f32, z: f32, parts: &[(f32, f32, f32, f32)], c: Rgb) {
    for (dx, dy, w, h) in parts {
        m.t(x + dx, y + dy - h, z, *w, *h, 0.3, "plastic", c);
    }
}

/// A wheel that rolls to the front and to the back: tyre, rim, and four spokes.
fn rolling(m: &mut M, [x, y, z]: [f32; 3], r: f32, wide: f32) {
    let n = 10;
    let side = 2.0 * r * (std::f32::consts::PI / n as f32).tan() + 0.8;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * 360.0;
        let (s, c) = a.to_radians().sin_cos();
        m.r(x + (i % 2) as f32 * 0.04, y + c * r, z + s * r, wide, 2.2, side, [a, 0.0, 0.0], "rubber", RUB);
    }
    for i in 0..2 {
        m.r(x, y, z, wide * 0.6, r * 2.0, 1.1, [i as f32 * 90.0 + 20.0, 0.0, 0.0], "brushed", W);
    }
    m.b(x, y - 1.2, z, wide * 1.4, 2.4, 2.4, "steel_dark");
}

/// The bench somebody lies on to be put right. It has arms of its own, for what one person's hands are too slow for.
pub fn assembly_bench(m: &mut M, s: &Look, f: f32) {
    let busy = f < 0.5;
    let (t, c) = coat(s);
    m.b(0.0, 0.0, 1.0, 44.0, 2.4, 26.0, "steel_dark");
    m.t(0.0, 2.4, 1.0, 30.0, 20.0, 18.0, t, c);
    m.b(0.0, 6.0, -8.3, 24.0, 12.0, 0.8, "vent");
    m.b(0.0, 22.4, 0.0, 62.0, 2.6, 25.0, "steel_dark");
    m.t(0.0, 25.0, 0.0, 60.0, 1.8, 23.0, "rubber", RUB);
    for q in LR {
        m.b(0.0, 25.0, q * 12.0, 61.0, 2.4, 1.2, "brushed");
    }
    // a hollow for the head at one end, and cuffs: two for the wrists, two for the ankles, one across the middle
    m.b(-25.4, 26.8, 0.0, 8.4, 1.4, 11.0, "steel_dark");
    for q in LR {
        m.t(-25.4, 28.2, q * 5.6, 8.0, 2.6, 1.4, "rubber", RUB);
    }
    for (x, z) in [(-9.0, 9.6), (-9.0, -9.6), (22.0, 5.0), (22.0, -5.0)] {
        m.b(x, 26.8, z, 3.0, 0.9, 6.0, "steel_dark");
        for q in LR {
            m.b(x, 27.4, z + q * 2.8, 2.4, if busy { 3.4 } else { 2.0 }, 0.9, "brushed");
        }
        if busy {
            m.b(x, 30.6, z, 2.4, 0.9, 6.4, "brushed");
        }
    }
    if s.tier <= 1 {
        m.r(4.0, 27.0, 2.0, 8.0, 0.5, 6.0, [0.0, 20.0, 0.0], "patchwork", hx(0x8A8070));
        m.r(0.0, 10.0, -8.9, 9.0, 5.0, 0.4, [0.0, 0.0, 4.0], "crate", W);
    }
    // a rail behind, on two posts, and the arms on the rail
    for q in LR {
        m.b(q * 29.0, 0.0, 14.6, 3.0, 66.0, 3.0, "steel_dark");
        m.b(q * 29.0, 0.0, 14.6, 5.4, 1.6, 7.4, "steel_dark");
    }
    m.b(0.0, 62.0, 14.6, 62.0, 3.4, 4.0, if s.tier == 0 { "rust_plate" } else { "steel" });
    m.b(0.0, 60.6, 14.6, 56.0, 1.4, 2.0, "brushed");
    let n = if s.tier == 0 { 1 } else { 2 };
    for i in 0..n {
        let q = if i == 0 { -1.0f32 } else { 1.0 };
        let x = q * 13.0;
        m.quick(Motion::Swing { axis: Vec3::Y, by: if busy { 26.0 } else { 9.0 }, every: (if busy { 2.6 } else { 9.0 }) + i as f32 * 0.7 }, [x, 60.0, 14.6], |m| {
            m.b(x, 55.4, 14.6, 6.0, 5.2, 6.0, "steel_dark");
            m.t(x, 56.4, 11.4, 3.0, 3.0, 0.8, "plastic", hx(0xE0A030));
            m.bar([x, 57.4, 14.0], [x - q * 5.0, 54.0, 2.4], 2.6, t, c);
            m.b(x - q * 5.0, 52.2, 2.4, 3.8, 3.8, 3.8, "steel_dark");
            m.quick(Motion::Swing { axis: Vec3::X, by: if busy { 12.0 } else { 3.0 }, every: if busy { 1.1 } else { 6.0 } }, [x - q * 5.0, 54.0, 2.4], |m| {
                m.bar([x - q * 5.0, 54.0, 2.4], [x - q * 4.0, 42.0, -3.0], 2.0, t, c);
                m.b(x - q * 4.0, 39.4, -3.0, 2.8, 3.2, 2.8, "steel_dark");
                if i == 0 {
                    // a hand that was never on anybody
                    for a in [-1.0f32, 0.0, 1.0] {
                        m.bar([x - q * 4.0 + a, 39.6, -3.0], [x - q * 4.0 + a * 1.9, 35.6, -3.4], 0.7, "brushed", W);
                    }
                } else {
                    m.b(x - q * 4.0, 34.6, -3.0, 0.9, 5.0, 0.9, "copper");
                    if busy {
                        m.quick(Motion::Flicker { on: 0.4 }, [x - q * 4.0, 34.0, -3.0], |m| m.glow(x - q * 4.0, 33.2, -3.0, 1.8, 1.8, 1.8, "lamp_white", hx(0xC8E8FF)));
                    }
                }
            });
        });
        m.swag([x + q * 4.0, 62.0, 16.0], [x - q * 5.0, 55.6, 4.0], 3.0, 1.0, "rubber", RUB);
    }
    // a lamp like the ones they have for people
    m.bar([0.0, 63.0, 13.4], [0.0, 68.6, 0.0], 1.4, "brushed", W);
    m.drum(0.0, 65.6, 0.0, 7.0, 2.0, "steel_dark", "cladding_white", W);
    m.glow(0.0, 65.2, 0.0, 9.4, 0.5, 9.4, "lamp_white", if s.culture == 3 { hx(0xD0ECFF) } else { W });
    // what is wrong with whoever it is, in green
    m.b(24.0, 45.0, 12.6, 13.0, 10.4, 1.4, "steel_dark");
    m.lit(24.0, 45.9, 11.86, 11.4, 8.6, [0.0; 3], if busy { "screen" } else { "oled" }, W);
    m.b(-20.0, 27.0, 14.0, 13.0, 1.2, 7.0, "steel_dark");
    for i in 0..4 {
        m.r(-24.6 + i as f32 * 3.2, 28.6, 14.0, 0.9, 0.8, 5.6 - (i % 2) as f32 * 1.6, [0.0, s.h(40 + i) * 16.0 - 8.0, 0.0], ["brushed", "fruit_red", "fruit_yellow", "brushed"][i as usize], W);
    }
    m.b(-20.0, 0.0, 14.6, 1.6, 27.0, 1.6, "steel_dark");
}

const ARM_SHAPE: [(f32, f32, f32, f32); 5] = [(0.0, 1.9, 4.8, 4.0), (0.0, -1.6, 4.0, 8.0), (0.0, -9.0, 3.6, 8.6), (0.0, -17.6, 3.0, 3.8), (0.4, -21.0, 2.4, 3.6)];
const LEG_SHAPE: [(f32, f32, f32, f32); 4] = [(0.0, 2.2, 6.0, 13.0), (0.0, -10.8, 4.6, 5.0), (0.0, -15.6, 5.0, 11.4), (0.0, -27.0, 4.8, 3.2)];

/// Arms, lefts to the left. The white board has been painted with what ought to be hanging there.
pub fn arm_rack(m: &mut M, s: &Look, f: f32) {
    let metal = if s.tier == 0 { "rust_plate" } else { "steel" };
    for q in LR {
        m.b(q * 31.4, 0.0, 3.6, 2.4, 72.0, 3.0, metal);
        m.b(q * 31.4, 0.0, 1.4, 3.4, 1.6, 10.0, "steel_dark");
    }
    m.b(0.0, 30.0, 4.4, 60.4, 40.0, 0.9, if s.tier == 0 { "crate" } else { "panel_white" });
    m.b(0.0, 69.4, 3.0, 65.0, 2.6, 4.4, metal);
    // blue is left and red is right, here as anywhere
    for q in LR {
        m.t(q * 15.2, 66.4, 3.7, 29.0, 2.2, 0.5, "plastic", if q < 0.0 { hx(0x2E5AA8) } else { hx(0xB83A30) });
        m.b(q * 15.2, 5.0, 3.0, 28.0, 1.4, 1.6, metal);
        // somebody's fingers got into the one that is not even on
        m.t(q * 28.0, 31.6, 3.7, 3.0, 5.0, 0.4, "plastic", if q < 0.0 { hx(0x2E5AA8) } else { hx(0xB83A30) });
    }
    let dark = hx(0x4A5058);
    for x in ARMS.iter().map(|p| p.at[0]).chain([-15.8, 15.8]) {
        outline(m, x, 62.0, 3.8, &ARM_SHAPE, dark);
        m.b(x, 63.4, 2.4, 1.4, 1.4, 4.6, "brushed");
        m.b(x, 63.6, 0.0, 1.8, 2.4, 0.9, "brushed");
        m.b(x, 31.0, 3.8, 6.4, 2.0, 0.4, "paper");
    }
    // the ones nobody has asked for
    for (i, x) in [-15.8f32, 15.8].into_iter().enumerate() {
        let k = Make::of(s, 300 + i as i64);
        limbs::arm(m, Bit::at([x, 61.6, 0.2], [0.0, if x < 0.0 { 12.0 } else { -12.0 }, 0.0]), &k, 6.0 + s.h(50 + i as i64) * 16.0, s.h(52 + i as i64) * 0.6);
    }
    // and under them a trough for what has come off
    m.b(0.0, 6.4, -0.4, 60.0, 1.2, 9.0, metal);
    m.b(0.0, 7.6, -4.6, 60.0, 5.0, 0.9, metal);
    for i in 0..if f < 0.5 { 2 } else { 5 } {
        let h = |n: i64| s.h(330 + i * 6 + n);
        let k = Make::of(s, 310 + i);
        limbs::hand(m, Bit::at([-23.0 + i as f32 * 11.0 + h(0) * 4.0, 8.3 + h(1) * 0.5, -0.6], [78.0 + h(2) * 30.0, h(3) * 360.0, 0.0]), &k, h(4) * 0.8);
    }
}

/// Legs in pairs, if there were ever pairs of them. They hang so that the soles are clear of the floor.
pub fn leg_rack(m: &mut M, s: &Look, f: f32) {
    let metal = if s.tier == 0 { "rust_plate" } else { "steel" };
    for q in LR {
        m.bar([q * 31.0, 0.6, -9.0], [q * 31.0, 65.0, 1.0], 2.2, metal, W);
        m.bar([q * 31.0, 0.6, 9.0], [q * 31.0, 65.0, 0.0], 2.2, metal, W);
        m.b(q * 31.0, 0.0, 0.0, 3.0, 1.2, 21.0, "steel_dark");
        m.b(q * 31.0, 28.0, 0.0, 1.8, 1.8, 11.0, metal);
    }
    m.b(0.0, 64.4, 0.4, 66.0, 2.8, 3.4, metal);
    m.b(0.0, 27.0, 5.0, 60.8, 1.8, 1.8, metal);
    m.b(0.0, 27.6, 6.4, 60.0, 37.0, 0.8, if s.tier == 0 { "crate" } else { "panel_white" });
    for x in [-24.0f32, -12.0, 0.0, 12.0, 24.0] {
        outline(m, x, 59.4, 5.8, &LEG_SHAPE, hx(0x4A5058));
    }
    // plates for the feet, with the size on them, and the print of a sole
    m.r(0.0, 5.4, 1.0, 60.4, 1.2, 14.0, [16.0, 0.0, 0.0], "steel_dark", W);
    for x in [-24.0f32, -12.0, 0.0, 12.0, 24.0] {
        m.r(x, 6.3, 0.8, 5.4, 0.6, 9.6, [16.0, 0.0, 0.0], "rubber", RUB);
        m.b(x, 61.0, 0.4, 1.4, 3.6, 1.4, "brushed");
        m.b(x, 60.0, -0.2, 3.4, 1.2, 2.4, "brushed");
        m.b(x, 66.0, -1.6, 7.4, 3.0, 0.4, "paper");
        m.t(x, 66.6, -1.9, 1.2, 1.8, 0.2, "plastic", if x as i32 % 24 == 0 { hx(0x2E5AA8) } else { hx(0xB83A30) });
    }
    for (i, x) in [-12.0f32, 12.0].into_iter().enumerate() {
        if i == 1 && f < 0.5 {
            continue;
        }
        limbs::leg(m, Bit::at([x, 58.4, 0.0], [0.0, 0.0, 0.0]), &Make::of(s, 340 + i as i64), 3.0 + s.h(60 + i as i64) * 7.0);
    }
}

/// Bodies on hooks. The numbers on the rail are so that nobody has to look at the bodies.
pub fn trunk_rail(m: &mut M, s: &Look, _: f32) {
    let metal = if s.tier == 0 { "rust_plate" } else { "steel" };
    for q in LR {
        for z in LR {
            m.bar([q * 42.0, 0.6, z * 11.0], [q * 41.0, 70.0, 0.0], 2.2, metal, W);
            m.t(q * 42.0, 0.0, z * 11.0, 3.4, 1.4, 3.4, "rubber", RUB);
        }
        m.b(q * 41.6, 22.0, 0.0, 1.6, 1.6, 16.0, metal);
    }
    m.b(0.0, 69.4, 0.0, 88.0, 3.4, 2.6, metal);
    m.b(0.0, 68.0, 0.0, 84.0, 1.4, 4.4, "steel_dark");
    m.b(0.0, 72.8, 0.0, 86.0, 1.0, 4.4, "steel_dark");
    for (i, x) in [-28.0f32, -9.0, 10.0, 29.0].into_iter().enumerate() {
        m.b(x, 66.0, 0.0, 3.4, 2.0, 5.4, "brushed");
        m.b(x, 60.0, 0.0, 1.2, 6.2, 1.2, "brushed");
        m.b(x, 58.2, 0.0, 7.4, 1.6, 1.4, "brushed");
        m.b(x, 73.8, -1.0, 5.4, 3.4, 0.6, "paper");
        for k in 0..=i {
            m.b(x - 1.6 + k as f32 * 1.1, 74.6, -1.4, 0.5, 1.8, 0.2, "steel_dark");
        }
    }
    for (i, x) in [-9.0f32, 29.0].into_iter().enumerate() {
        let k = Make::of(s, 350 + i as i64);
        let q = Bit::at([x, 57.0, 0.0], [0.0, (s.h(70 + i as i64) - 0.5) * 40.0, 0.0]);
        limbs::trunk(m, q, &k);
        if i == 0 && s.tier >= 2 {
            // (this one is as good as new, and has a sheet over it)
            q.b(m, [0.0, -9.4, 0.0], [15.6, 21.0, 10.4], "ice", hx(0xE4ECF2));
        } else if i == 1 && s.tier <= 2 {
            limbs::arm(m, q.on([if k.kind == 3 { 9.0 } else { 7.2 }, -3.4, 0.0], [0.0, 0.0, 5.0]), &k, 10.0, 0.4);
        }
    }
}

/// A sack-truck with a seat to it and six straps, for bringing somebody in who cannot walk, or is not to.
pub fn strapped_rig(m: &mut M, s: &Look, f: f32) {
    let shut = f > 0.5;
    let metal = if s.tier <= 1 { "rust_plate" } else { "steel" };
    let lean = Bit::at([0.0, 15.0, -3.0], [14.0, 0.0, 0.0]);
    for q in LR {
        // rails that go up into handles
        lean.b(m, [q * 10.6, 20.0, 2.6], [1.8, 52.0, 1.8], metal, W);
        lean.b(m, [q * 10.6, 46.0, 4.6], [1.9, 1.9, 6.0], metal, W);
        lean.b(m, [q * 10.6, 46.0, 7.4], [2.6, 2.6, 5.0], "rubber", RUB);
        rolling(m, [q * 12.4, 6.2, 3.6], 5.0, 2.0);
    }
    for (i, y) in [-3.0f32, 12.0, 27.0, 40.0].into_iter().enumerate() {
        lean.b(m, [0.0, y, 2.6], [20.0, 1.6, 1.4], metal, W);
        if i > 0 {
            lean.b(m, [0.0, y - 4.6, 1.4], [17.0, 7.8, 1.2], "leather", hx(0x6A5A4C));
        }
    }
    m.tube([-12.4, 6.2, 3.6], [12.4, 6.2, 3.6], 0.9, "steel_dark", "steel_dark", W);
    for q in LR {
        m.bar([q * 9.0, 6.2, 3.6], [q * 10.0, 13.0, -1.0], 1.5, metal, W);
    }
    // the seat, and a foot to stand it on
    lean.b(m, [0.0, 0.0, -4.2], [18.0, 1.6, 13.0], metal, W);
    lean.b(m, [0.0, 1.1, -4.2], [16.4, 1.0, 11.6], "leather", hx(0x6A5A4C));
    for q in LR {
        lean.b(m, [q * 8.6, 2.4, -4.2], [1.0, 3.4, 11.0], "leather", hx(0x5A4A3E));
        m.bar([q * 8.0, 15.0, -13.6], [q * 8.6, 0.6, -16.0], 1.4, metal, W);
    }
    m.b(0.0, 0.0, -16.0, 21.0, 1.4, 3.4, metal);
    for y in [10.0, 19.0, 28.0] {
        if shut {
            lean.b(m, [0.0, y, -8.0], [18.0, 2.2, 0.7], "leather", W);
            lean.b(m, [3.0, y, -8.6], [2.4, 2.8, 0.6], "brushed", W);
            for q in LR {
                lean.b(m, [q * 9.2, y, -3.0], [0.8, 2.2, 10.6], "leather", W);
            }
        } else {
            for q in LR {
                lean.on([q * 10.4, y, 1.4], [0.0, 0.0, q * 20.0]).b(m, [q * 1.0, -4.0, 0.0], [2.0, 9.0, 0.7], "leather", W);
            }
        }
    }
}

/// One stands with one's back to it, and it hums. A night of it is a day and a half.
pub fn charging_post(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let (t, c) = coat(s);
    let l = if s.culture == 3 { s.one(711, &["neon_bar_cyan", "neon_bar_violet", "neon_bar_pink"]) } else { "neon_bar_green" };
    m.b(0.0, 0.0, 0.0, 26.0, 1.6, 26.0, "steel_dark");
    m.b(0.0, 1.6, -3.0, 21.0, 0.4, 16.0, "tread_plate");
    // where the feet go
    for q in LR {
        m.t(q * 4.4, 1.95, -3.0, 4.4, 0.3, 9.4, "rubber", RUB);
    }
    m.t(0.0, 1.6, 9.0, 16.0, 78.0, 6.4, t, c);
    m.b(0.0, 79.6, 6.4, 18.0, 2.4, 13.0, "steel_dark");
    if on {
        m.glow(0.0, 79.0, 2.8, 14.0, 0.7, 4.0, l, W);
    } else {
        m.b(0.0, 79.0, 2.8, 14.0, 0.7, 4.0, "glass_dark");
    }
    // the pads it feeds one by, on a spring at the small of the back
    m.t(0.0, 34.0, 5.4, 7.4, 9.4, 1.4, "rubber", RUB);
    for q in LR {
        m.b(q * 1.9, 35.0, 4.3, 1.8, 7.4, 1.0, "copper");
    }
    for q in LR {
        m.b(q * 8.4, 6.0, 6.0, 0.9, 70.0, 0.9, "steel_dark");
        if on {
            m.quick(Motion::Run { by: Vec3::new(0.0, 62.0, 0.0), every: 3.4 }, [q * 8.4, 7.0, 5.4], |m| m.glow(q * 8.4, 7.0, 5.35, 1.3, 7.0, 0.5, l, W));
        }
    }
    m.b(0.0, 52.0, 5.5, 9.0, 11.0, 0.6, "steel_dark");
    if on { m.lit(0.0, 52.8, 5.16, 7.8, 9.4, [0.0; 3], "oled", W) } else { m.pic(0.0, 52.8, 5.16, 7.8, 9.4, [0.0; 3], "glass_dark", W) }
    m.b(0.0, 22.0, 5.4, 5.4, 6.0, 1.0, "hazard");
    // a cable for whoever has to have it in by hand
    m.swag([9.0, 30.0, 8.0], [10.6, 12.0, 4.0], 6.0, 1.3, "rubber", RUB);
    m.b(10.6, 9.4, 4.0, 2.4, 4.4, 2.4, "steel_dark");
    if s.tier == 0 {
        m.r(0.0, 65.0, 5.5, 10.0, 4.0, 0.4, [0.0, 0.0, -5.0], "paper", W);
        m.bar([-8.3, 60.0, 9.0], [-8.3, 34.0, 11.6], 1.0, "copper", W);
    }
}

/// What they stand on to be looked at. The ticket is on a post of its own, so that it is not on them.
pub fn plinth(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let rich = s.tier >= 3;
    let kuro = s.culture == 3;
    m.drum(0.0, 0.0, 0.0, 19.0, 2.4, "steel_dark", "steel_dark", W);
    m.drum(0.0, 2.4, 0.0, 18.0, 4.4, if kuro { "black_marble" } else if rich { "marble" } else { "cladding_white" }, if kuro { "cladding_black" } else if rich { "marble" } else { "cladding_white" }, W);
    m.drum(0.0, 6.8, 0.0, 19.0, 1.4, if kuro { "black_marble" } else { "tile_white" }, if rich { "brass" } else { "brushed" }, W);
    if on {
        m.ring(16, 18.7, |m, x, z, a| {
            let g = std::mem::replace(&mut m.glow, true);
            m.r(x, 3.2, z, 7.6, 1.0, 0.6, [0.0, a, 0.0], if kuro { "neon_bar_cyan" } else { "lamp_white" }, W);
            m.glow = g;
        });
        m.ring(8, 14.6, |m, x, z, _| m.glow(x, 8.1, z, 1.6, 0.3, 1.6, "lamp_white", if kuro { hx(0x90F0FF) } else { W }));
    }
    m.b(14.8, 0.0, -14.8, 4.4, 1.0, 4.4, "steel_dark");
    m.b(14.8, 1.0, -14.8, 0.9, 25.0, 0.9, if rich { "brass" } else { "brushed" });
    m.r(14.8, 28.4, -15.2, 9.0, 6.4, 0.6, [-18.0, 0.0, 0.0], if kuro { "cladding_black" } else { "paper" }, W);
    let g = std::mem::replace(&mut m.glow, kuro && on);
    m.r(14.0, 29.4, -15.95, 5.0, 1.2, 0.2, [-18.0, 0.0, 0.0], if kuro { "neon_bar_pink" } else { "steel_dark" }, W);
    m.r(14.8, 27.2, -15.35, 6.4, 0.7, 0.2, [-18.0, 0.0, 0.0], if kuro { "neon_bar_cyan" } else { "steel_dark" }, W);
    m.glow = g;
}

/// What lies on a belt: one thing to every metre and a half, and it goes by without looking up.
fn on_the_belt(m: &mut M, s: &Look, q: Bit, i: i64) {
    let k = Make::of(s, 370 + i);
    let h = |n: i64| s.h(380 + i * 5 + n);
    let turn = h(1) * 40.0 - 20.0;
    match (h(0) * 5.0) as i32 {
        0 | 1 => limbs::arm(m, q.on([11.0, 1.9, 0.0], [0.0, turn, -90.0]), &k, 8.0 + h(2) * 30.0, h(3)),
        2 | 3 => limbs::leg(m, q.on([14.0, 2.6, 0.0], [0.0, turn * 0.6, -90.0]), &k, 4.0 + h(2) * 16.0),
        _ => limbs::head(m, q.on([-4.0, 6.0, 0.0], [0.0, turn, -90.0]), &k),
    }
}
/// Three metres of belt. Any number of them make one, for they are all driven off one shaft.
pub fn conveyor(m: &mut M, s: &Look, f: f32) {
    let on = going(f);
    let (t, c) = coat(s);
    for x in [-38.0f32, 0.0, 38.0] {
        for z in LR {
            m.b(x, 0.0, z * 10.0, 2.4, 17.0, 2.4, "steel_dark");
            m.t(x, 0.0, z * 10.0, 4.4, 0.9, 4.4, "rubber", RUB);
        }
        m.b(x, 6.0, 0.0, 1.6, 1.6, 19.0, "steel_dark");
    }
    for z in LR {
        m.t(0.0, 17.0, z * 12.0, 96.0, 6.4, 1.8, t, c);
        m.b(0.0, 23.4, z * 12.0, 96.0, 0.9, 2.4, "brushed");
        m.across(8, 96.0, |m, _, x| m.b(x, 19.0, z * 13.2, 2.4, 2.4, 0.7, "steel_dark"));
    }
    m.t(0.0, 19.6, 0.0, 96.0, 1.4, 22.0, "rubber", RUB);
    m.b(0.0, 17.1, 0.0, 95.6, 0.8, 22.4, "steel_dark");
    for i in 0..8 {
        let x = -48.0 + i as f32 * 12.0;
        m.moves(on, Motion::Run { by: Vec3::new(12.0, 0.0, 0.0), every: 2.0 }, [x, 21.0, 0.0], |m| m.b(x + 0.6, 20.9, 0.0, 1.2, 0.5, 21.0, "steel_dark"));
    }
    for i in 0..2i64 {
        let x = -48.0 + i as f32 * 48.0 + 10.0;
        m.moves(on, Motion::Run { by: Vec3::new(48.0, 0.0, 0.0), every: 8.0 }, [x, 21.0, 0.0], |m| on_the_belt(m, s, Bit::at([x, 21.2, 0.0], [0.0; 3]), 0));
        let _ = i;
    }
    m.b(30.0, 9.2, -12.6, 9.0, 8.0, 3.4, "steel_dark");
    m.b(28.0, 12.0, -14.6, 2.6, 2.6, 0.9, "fruit_red");
    m.glow(32.4, 12.6, -14.4, 1.4, 1.4, 0.4, "lamp_white", if on { hx(0x60FF90) } else { hx(0xFF5038) });
}
/// The same going uphill, to wherever it is tipped in: from knee height at one end to over a man's head at the other.
pub fn climbing_belt(m: &mut M, s: &Look, f: f32) {
    let on = going(f);
    let (t, c) = coat(s);
    let a = 29.0f32;
    let q = Bit::at([0.0, 34.0, 0.0], [0.0, 0.0, a]);
    let long = 104.0;
    q.b(m, [0.0, 0.0, 0.0], [long, 1.4, 20.0], "rubber", RUB);
    q.b(m, [0.0, -2.6, 0.0], [long - 2.0, 0.8, 19.0], "steel_dark", W);
    for z in LR {
        q.b(m, [0.0, -0.6, z * 11.0], [long, 6.0, 1.6], t, c);
        for x in [-40.0f32, -13.0, 14.0, 41.0] {
            let top = q.p([x, -3.0, z * 10.4]);
            m.bar(top, [top[0], 0.5, z * 12.0], 2.2, "steel_dark", W);
            m.t(top[0], 0.0, z * 12.0, 4.4, 1.0, 4.4, "rubber", RUB);
        }
        // braced, because it shakes
        let (p, r) = (q.p([14.0, -3.4, z * 10.4]), q.p([41.0, -3.4, z * 10.4]));
        m.bar([p[0], 1.0, z * 11.8], [r[0], r[1] - 3.0, r[2]], 1.2, "steel_dark", W);
    }
    for i in 0..8 {
        let x = -long * 0.5 + i as f32 * 13.0;
        let by = q.q * Vec3::new(13.0, 0.0, 0.0);
        m.moves(on, Motion::Run { by, every: 2.17 }, q.p([x, 1.0, 0.0]), |m| q.b(m, [x + 0.8, 1.4, 0.0], [1.4, 1.8, 19.4], "steel_dark", W));
    }
    for i in 0..2i64 {
        let x = -long * 0.5 + i as f32 * 52.0 + 8.0;
        let by = q.q * Vec3::new(52.0 - if i == 1 { 12.0 } else { 0.0 }, 0.0, 0.0);
        m.moves(on, Motion::Run { by, every: 8.67 }, q.p([x, 1.0, 0.0]), |m| on_the_belt(m, s, q.on([x, 1.0, 0.0], [0.0; 3]), i));
    }
    let e = q.p([long * 0.5, 0.0, 0.0]);
    m.tube([e[0], e[1] - 1.0, -10.6], [e[0], e[1] - 1.0, 10.6], 2.6, "steel_dark", "steel_dark", W);
    let e = q.p([-long * 0.5, 0.0, 0.0]);
    m.tube([e[0], e[1] - 1.0, -10.6], [e[0], e[1] - 1.0, 10.6], 2.6, "steel_dark", "steel_dark", W);
    // a plate across the foot of it, for what is round and would sooner not
    m.t(-46.4, 3.0, 0.0, 1.6, 17.0, 23.0, t, c);
    m.b(-47.4, 14.0, 0.0, 0.7, 2.6, 21.0, "hazard");
    // what drives it
    m.b(-30.0, 0.0, -14.0, 12.0, 9.0, 8.0, "steel_dark");
    m.t(-30.0, 9.0, -14.0, 9.0, 3.0, 6.0, t, c);
}

/// It takes whatever there is of anybody, and gives back three sorts of gravel. It was made with the mouth at the height
/// of a man's chest, and then they built the belt, so that nobody had to stand there.
pub fn crusher(m: &mut M, s: &Look, f: f32) {
    let on = going(f);
    let hard = f < 0.5 && on;
    let (t, c) = coat(s);
    m.b(0.0, 0.0, 2.0, 74.0, 8.0, 52.0, "steel_dark");
    m.b(0.0, 2.0, -24.4, 72.0, 4.4, 0.8, "hazard");
    m.t(0.0, 8.0, 10.0, 60.0, 46.0, 34.0, t, c);
    for q in LR {
        // cheeks round the window, bolted on
        m.t(q * 26.4, 8.0, -14.6, 8.4, 46.0, 17.0, t, c);
        for i in 0..4 {
            m.b(q * 26.4, 14.0 + i as f32 * 10.6, -23.4, 2.4, 2.4, 0.9, "brushed");
        }
        m.b(q * 31.0, 8.0, 6.0, 1.8, 47.0, 4.0, "steel_dark");
    }
    m.t(0.0, 46.0, -14.6, 45.0, 8.0, 17.0, t, c);
    m.b(0.0, 47.4, -23.4, 30.0, 5.4, 0.7, "hazard");
    m.b(0.0, 8.0, -14.6, 45.0, 9.0, 17.0, "steel_dark");
    m.b(0.0, 17.0, -7.0, 45.0, 29.0, 1.0, "rust_heavy");
    // two rollers with teeth, turning towards one another
    for (i, (y, way)) in [(25.0f32, 1.0f32), (37.0, -1.0)].into_iter().enumerate() {
        m.moves(on, Motion::Spin { axis: Vec3::X, rate: way * if hard { 0.62 } else { 0.24 } }, [0.0, y, -14.4], |m| {
            m.tube([-22.0, y, -14.4], [22.0, y, -14.4], 3.8, "steel_dark", "steel_dark", W);
            for k in 0..9 {
                let x = -19.6 + k as f32 * 4.9;
                let a = (k * 47 + i * 30) as f32;
                m.r(x, y, -14.4, 1.7, 12.0, 3.0, [a, 0.0, 0.0], if k % 3 == 1 { "rust_plate" } else { "brushed" }, W);
                m.r(x, y, -14.4, 1.6, 3.0, 12.0, [a, 0.0, 0.0], "steel", W);
            }
        });
    }
    for x in [-15.0f32, -5.0, 5.0, 15.0] {
        m.b(x, 17.0, -22.6, 0.9, 29.0, 0.9, "steel_dark");
    }
    // the mouth
    for (x, z, w, d, e) in [(0.0f32, -20.0f32, 66.0f32, 1.8f32, [24.0f32, 0.0f32, 0.0f32]), (0.0, 26.0, 66.0, 1.8, [-24.0, 0.0, 0.0]), (-33.0, 3.0, 1.8, 46.0, [0.0, 0.0, 22.0]), (33.0, 3.0, 1.8, 46.0, [0.0, 0.0, -22.0])] {
        m.r(x, 66.0, z, w, 27.0, d, e, if s.tier <= 1 { "rust_plate" } else { "steel" }, W);
    }
    m.b(0.0, 53.6, 3.0, 56.0, 1.6, 34.0, "asphalt");
    // the flywheel, that does not stop when one lets go of the button
    m.t(37.0, 10.0, 16.0, 11.0, 18.0, 16.0, t, c.scale(0.8));
    m.quick(Motion::Spin { axis: Vec3::X, rate: if !on { 0.02 } else if hard { 1.4 } else { 0.5 } }, [35.6, 38.0, 16.0], |m| {
        for a in 0..4 {
            m.r(35.6, 38.0, 16.0, 2.6, 21.0, 4.0, [a as f32 * 45.0, 0.0, 0.0], "steel_dark", W);
        }
        for a in 0..8 {
            let (n, k) = (a as f32 * 45.0 + 22.5).to_radians().sin_cos();
            m.r(35.6, 38.0 + k * 10.6, 16.0 + n * 10.6, 3.4, 9.0, 2.2, [90.0 + (a as f32 * 45.0 + 22.5), 0.0, 0.0], if a == 0 { "hazard" } else { "steel" }, W);
        }
    });
    // and out below: shell, wire, and the rest
    m.r(0.0, 12.0, -27.0, 30.0, 1.4, 14.0, [-34.0, 0.0, 0.0], "steel", W);
    m.b(0.0, 0.0, -31.0, 34.0, 3.4, 9.0, "steel_dark");
    for i in 0..9 {
        let h = |n: i64| s.h(420 + i * 5 + n);
        let k = Make::of(s, 430 + i);
        m.r(-13.0 + i as f32 * 3.2, 3.8 + h(0) * 0.5, -31.0 + (h(1) - 0.5) * 5.0, 2.0 + h(2) * 2.4, 1.4, 1.6 + h(3) * 1.6, [h(0) * 50.0, h(1) * 180.0, h(2) * 40.0], k.shell, k.tint);
        if on && i % 3 == 0 {
            let x = -9.0 + i as f32 * 3.0;
            m.quick(Motion::Fall { by: 9.0, every: 0.9 + h(3), at: h(2) }, [x, 13.0, -28.0], |m| m.r(x, 13.0, -28.0, 1.6, 1.0, 1.4, [20.0, 40.0, 10.0], k.shell, k.tint));
        }
    }
    // the button, on a post of its own, and a lamp for when it is going
    m.b(-38.6, 0.0, -20.0, 2.4, 34.0, 2.4, "steel_dark");
    m.b(-38.6, 34.0, -20.0, 8.0, 9.4, 6.0, "fruit_yellow");
    m.b(-38.6, 37.4, -23.6, 4.0, 4.0, 1.8, "fruit_red");
    m.b(-38.6, 43.4, -20.0, 1.2, 4.0, 1.2, "brushed");
    if on {
        m.quick(Motion::Flicker { on: 0.55 }, [-38.6, 48.0, -20.0], |m| m.glow(-38.6, 47.4, -20.0, 3.0, 3.0, 3.0, "lamp_warm", hx(0xFFB040)));
    } else {
        m.b(-38.6, 47.4, -20.0, 3.0, 3.0, 3.0, "glass_dark");
    }
}

/// A bridge on two trestles with a hoist that goes to and fro along it, for lifting what two people cannot.
pub fn gantry(m: &mut M, s: &Look, f: f32) {
    let on = going(f);
    let (t, c) = coat(s);
    for q in LR {
        for z in LR {
            m.bar([q * 71.0, 0.6, z * 14.0], [q * 69.0, 112.0, z * 2.0], 3.0, t, c);
            m.b(q * 71.0, 0.0, z * 14.0, 5.4, 1.8, 5.4, "steel_dark");
        }
        m.b(q * 70.4, 34.0, 0.0, 2.4, 2.4, 20.0, "steel_dark");
        m.b(q * 69.8, 74.0, 0.0, 2.2, 2.2, 11.4, "steel_dark");
        m.b(q * 71.0, 20.0, 0.0, 4.4, 8.0, 24.0, "hazard");
    }
    m.t(0.0, 111.0, 0.0, 146.0, 1.8, 8.0, t, c);
    m.t(0.0, 112.8, 0.0, 146.0, 7.0, 2.2, t, c);
    m.t(0.0, 119.8, 0.0, 146.0, 1.8, 8.0, t, c);
    m.b(0.0, 114.6, -1.5, 18.0, 4.0, 0.9, "paper");
    let k = Make::of(s, 440);
    let low = if f < 0.5 && on { 12.0 } else { 0.0 };
    m.moves(on, Motion::Bob { to: Vec3::new(72.0, 0.0, 0.0), every: 26.0 }, [-36.0, 110.0, 0.0], |m| {
        m.b(-36.0, 105.0, 0.0, 14.0, 5.4, 10.0, "steel_dark");
        for q in LR {
            m.b(-36.0 + q * 4.6, 109.6, 4.8, 3.0, 3.0, 1.4, "brushed");
            m.b(-36.0 + q * 4.6, 109.6, -4.8, 3.0, 3.0, 1.4, "brushed");
        }
        m.t(-28.0, 104.4, 0.0, 5.0, 6.4, 7.0, t, c);
        m.links(-36.0, 74.0 - low, 0.0, 31.4 + low);
        m.b(-36.0, 69.0 - low, 0.0, 4.4, 5.4, 3.4, "fruit_yellow");
        m.b(-36.0, 65.4 - low, 0.0, 1.8, 4.0, 1.8, "steel_dark");
        m.b(-36.0, 63.6 - low, 0.0, 7.4, 1.8, 1.8, "steel_dark");
        m.quick(Motion::Swing { axis: Vec3::Z, by: 2.6, every: 5.2 }, [-36.0, 66.0 - low, 0.0], |m| limbs::trunk(m, Bit::at([-36.0, 62.4 - low, 0.0], [0.0, 18.0, 0.0]), &k));
        m.swag([-31.0, 104.6, 2.0], [-29.0, 50.0, 3.0], 4.0, 0.9, "rubber", RUB);
        m.b(-29.0, 44.0, 3.0, 2.6, 6.4, 1.8, "fruit_yellow");
        m.b(-29.0, 47.4, 1.9, 1.2, 1.2, 0.6, "fruit_red");
    });
}

/// Whatever colour somebody was, they come out of here another. It does not reach the inside of the elbows.
pub fn paint_booth(m: &mut M, s: &Look, f: f32) {
    let on = going(f);
    let hard = f < 0.5 && on;
    let metal = if s.tier == 0 { "corrugated_rust" } else { "corrugated" };
    let dye = |i: i64| hx([0xC8503C, 0x3E7AA0, 0xE0B030, 0x5E9A70, 0xE8E4DC, 0x8A5AA0, 0xE08098][(s.h(450 + i) * 7.0) as usize % 7]);
    m.b(0.0, 0.0, 0.0, 60.0, 2.0, 46.0, "steel_dark");
    m.b(0.0, 2.0, -1.0, 55.0, 0.5, 40.0, "grate");
    m.b(0.0, 2.0, 21.4, 58.0, 78.0, 2.0, metal);
    for q in LR {
        m.b(q * 28.6, 2.0, 0.0, 2.0, 78.0, 44.0, metal);
        m.b(q * 28.6, 2.0, -22.4, 3.4, 80.0, 1.8, "steel_dark");
    }
    m.b(0.0, 80.0, 0.0, 60.0, 3.4, 46.0, "steel_dark");
    // the filters at the back have had some of everybody
    for i in 0..3 {
        let x = -17.6 + i as f32 * 17.6;
        m.b(x, 12.0, 19.8, 15.6, 54.0, 1.2, "vent");
        for k in 0..3 {
            let h = |n: i64| s.h(470 + i as i64 * 12 + k * 4 + n);
            m.t(x + (h(0) - 0.5) * 6.0, 20.0 + h(1) * 32.0, 19.1 - k as f32 * 0.1, 5.0 + h(2) * 6.0, 7.0 + h(3) * 11.0, 0.3, "plastic", dye(i as i64 * 3 + k).mix(hx(0x808488), 0.45));
        }
    }
    for x in [-20.0f32, 20.0] {
        m.glow(x, 78.8, -8.0, 3.0, 1.0, 22.0, "lamp_tube", W);
    }
    // one of them, half done
    let new = dye(20);
    m.b(6.0, 76.4, 2.0, 40.0, 1.6, 2.0, "brushed");
    for x in [-9.0f32, 21.0] {
        m.b(x, 77.8, 2.0, 1.2, 2.4, 1.2, "brushed");
    }
    m.links(6.0, 65.6, 2.0, 10.8);
    m.b(6.0, 64.4, 2.0, 7.0, 1.4, 1.4, "brushed");
    let k = Make::kind(s, 460, if s.h(5) < 0.5 { 0 } else { 3 }).whole();
    limbs::trunk(m, Bit::at([6.0, 63.2, 2.0], [0.0, 10.0, 0.0]), &k.sprayed(new));
    m.quick(Motion::Swing { axis: Vec3::Y, by: 16.0, every: 6.0 }, [20.0, 74.0, 2.0], |m| {
        m.b(20.0, 69.6, 2.0, 0.9, 6.8, 0.9, "brushed");
        limbs::arm(m, Bit::at([20.0, 68.0, 2.0], [0.0; 3]), &k.sprayed(new), 6.0, 0.2);
    });
    // the sprayer, up and down its pole
    m.b(-21.0, 2.0, 4.0, 2.4, 76.0, 2.4, "brushed");
    m.moves(on, Motion::Bob { to: Vec3::new(0.0, 32.0, 0.0), every: if hard { 3.4 } else { 11.0 } }, [-21.0, 30.0, 4.0], |m| {
        m.b(-21.0, 28.0, 4.0, 5.4, 5.4, 5.4, "steel_dark");
        m.bar([-20.0, 30.6, 3.4], [-8.0, 31.6, 1.6], 1.5, "brushed", W);
        m.b(-7.6, 30.4, 1.6, 2.4, 2.8, 2.4, "steel_dark");
        m.b(-6.0, 31.2, 1.6, 1.4, 1.2, 1.2, "copper");
        if hard {
            for i in 0..3 {
                m.quick(Motion::Run { by: Vec3::new(9.0, 0.0, 0.0), every: 0.5 + 0.1 * i as f32 }, [-4.6, 31.6, 1.6], |m| m.t(-4.6, 30.8 + i as f32 * 0.5, 1.2 + i as f32 * 0.5, 1.6, 1.6, 1.6, "steam", new));
            }
        }
    });
    m.swag([-21.0, 78.0, 8.0], [-21.0, 34.0, 7.0], 5.0, 1.0, "rubber", RUB);
    // strips in the doorway, that one goes through with one's eyes shut
    for i in 0..8 {
        let x = -25.0 + (i % 4) as f32 * 5.0 + if i > 3 { 35.0 } else { 0.0 };
        let l = 72.0 - s.h(490 + i) * 9.0;
        m.quick(Motion::Swing { axis: Vec3::X, by: 1.6, every: 3.0 + s.h(495 + i) * 2.0 }, [x, 80.0, -21.4], |m| m.t(x, 80.0 - l, -21.4 - (i % 2) as f32 * 0.6, 4.8, l, 0.4, "ice", hx(0xD8E4E0)));
    }
    // a fan on the roof, and the tins outside
    m.drum(0.0, 83.4, 6.0, 9.0, 5.0, "grate", "steel_dark", W);
    m.moves(on, Motion::Spin { axis: Vec3::Y, rate: 1.6 }, [0.0, 87.0, 6.0], |m| {
        for a in 0..2 {
            m.r(0.0, 87.4, 6.0, 15.0, 0.5, 3.0, [0.0, a as f32 * 90.0, 0.0], "brushed", W);
        }
    });
    for i in 0..3 {
        let z = -14.0 + i as f32 * 8.0;
        m.drum(32.6, 0.0, z, 3.0, 6.4, "tin", "tin", W);
        m.drum(32.6, 6.4, z, 2.5, 0.4, "plastic", "plastic", dye(20 + i));
        m.t(32.6, 2.0 + s.h(480 + i) * 2.0, z - 3.0, 1.6, 3.4, 0.5, "plastic", dye(20 + i));
    }
}

/// One stands in it, and a ring goes down over one and up again, and it says what will go next.
pub fn diagnostic_frame(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let (t, c) = coat(s);
    let l = if s.culture == 3 { "neon_bar_cyan" } else { "lamp_white" };
    m.drum(0.0, 0.0, 0.0, 19.0, 2.2, "tread_plate", "steel_dark", W);
    m.ring(12, 16.6, |m, x, z, a| m.r(x, 2.4, z, 5.4, 0.5, 1.4, [0.0, a, 0.0], "hazard", W));
    for q in LR {
        m.t(q * 21.0, 0.0, 3.0, 3.6, 88.0, 5.4, t, c);
        m.b(q * 21.0, 0.0, 3.0, 6.0, 1.8, 11.0, "steel_dark");
        m.b(q * 19.0, 4.0, 3.0, 0.7, 80.0, 1.6, "brushed");
    }
    m.t(0.0, 86.0, 3.0, 46.0, 4.4, 8.0, t, c);
    m.b(0.0, 84.6, 3.0, 9.0, 1.6, 7.0, "steel_dark");
    m.moves(on || f == GOING, Motion::Bob { to: Vec3::new(0.0, 66.0, 0.0), every: if f < 0.5 { 5.0 } else { 14.0 } }, [0.0, 10.0, 0.0], |m| {
        for q in LR {
            m.b(q * 18.6, 8.4, 2.6, 2.4, 4.4, 4.4, "steel_dark");
        }
        m.ring(8, 16.4, |m, x, z, a| m.r(x, 10.6, z, 14.2, 2.4, 1.6, [0.0, a, 0.0], "steel_dark", W));
        let g = std::mem::replace(&mut m.glow, on);
        m.ring(8, 15.5, |m, x, z, a| m.r(x, 10.6, z, 12.0, 0.9, 0.5, [0.0, a, 0.0], if on { l } else { "glass_dark" }, W));
        m.glow = g;
    });
    // what it finds, drawn at the side
    m.bar([21.0, 58.0, 0.6], [26.0, 60.0, -8.0], 1.6, "brushed", W);
    m.r(26.4, 60.0, -9.0, 1.4, 22.0, 13.0, [0.0, -16.0, 0.0], "steel_dark", W);
    if on {
        m.lit(25.2, 50.0, -9.4, 11.4, 20.0, [0.0, 74.0, 0.0], "oled", W);
    }
    for (i, y) in [54.0f32, 58.0, 63.0, 66.0].into_iter().enumerate() {
        // a small figure, and which bits of it are red
        let g = std::mem::replace(&mut m.glow, on);
        m.r(25.6 + (i as f32 - 1.5) * 0.33, y, -9.25 - (i as f32 - 1.5) * 1.15, 0.3, if i == 3 { 2.0 } else { 3.6 }, 1.8, [0.0, -16.0, 0.0], if on { "lamp_white" } else { "glass_dark" }, if s.h(500 + i as i64) < 0.4 { hx(0xFF5040) } else { hx(0x70FFC0) });
        m.glow = g;
    }
}

/// Four drawers of tools, all of them on wheels, so that they can be borrowed.
pub fn tool_trolley(m: &mut M, s: &Look, f: f32) {
    let c = if s.tier == 0 { hx(0x8A5A44) } else { s.one(3, &[hx(0xC03A2C), hx(0x2E5AA8), hx(0x3A6E54)]) };
    for q in LR {
        for z in LR {
            m.t(q * 11.6, 0.0, z * 6.6, 1.6, 4.0, 3.4, "rubber", RUB);
        }
    }
    m.t(0.0, 4.0, 0.0, 27.0, 24.0, 17.0, "plastic", c);
    let open = f < 0.5;
    for i in 0..4 {
        let (y, out) = (5.4 + i as f32 * 5.6, if open && i == 2 { 8.0 } else { 0.0 });
        m.t(0.0, y, -8.8 - out, 24.6, 4.8, 0.9, "plastic", c.scale(1.12));
        m.b(0.0, y + 3.0, -9.7 - out, 18.0, 0.9, 1.0, "brushed");
        if out > 0.0 {
            m.b(0.0, y + 0.4, -9.0 - out * 0.5 + 0.6, 23.0, 1.2, out + 1.0, "steel_dark");
            for k in 0..5 {
                m.r(-8.4 + k as f32 * 4.2, y + 2.0, -12.4, 1.0, 0.8, 6.0 - (k % 2) as f32 * 2.0, [0.0, (k as f32 - 2.0) * 3.0, 0.0], if k % 2 == 0 { "brushed" } else { "fruit_yellow" }, W);
            }
        }
    }
    m.t(0.0, 28.0, 0.0, 28.4, 1.0, 18.4, "rubber", RUB);
    for q in LR {
        m.b(0.0, 29.0, q * 8.8, 28.4, 2.0, 0.8, "steel_dark");
        m.b(q * 13.8, 29.0, 0.0, 0.8, 2.0, 17.0, "steel_dark");
    }
    m.b(14.6, 24.0, 0.0, 1.6, 1.6, 15.0, "brushed");
    // on top: a spanner, a mallet, wire, and a finger
    m.r(-7.0, 29.6, 2.0, 11.0, 0.8, 1.6, [0.0, 24.0, 0.0], "brushed", W);
    m.r(-2.0, 29.7, -4.0, 9.0, 1.0, 1.0, [0.0, -12.0, 0.0], s.wood2, W);
    m.r(-6.8, 30.6, -5.0, 2.8, 3.0, 4.4, [0.0, -12.0, 0.0], "rubber", RUB);
    m.drum(8.0, 29.0, 3.0, 3.0, 2.8, "copper", "copper", W);
    m.r(6.4, 29.6, -4.4, 3.4, 1.1, 1.1, [0.0, 40.0, 0.0], "porcelain", W);
    m.r(8.0, 29.6, -5.8, 0.9, 0.8, 0.8, [0.0, 40.0, 0.0], "brushed", W);
}

/// Thirty-five drawers: screws by length, springs by weight, eyes by colour. One has been left out.
pub fn parts_cabinet(m: &mut M, s: &Look, f: f32) {
    let wood = s.tier <= 1;
    let t = if wood { s.wood } else { "steel_dark" };
    m.b(0.0, 0.0, 0.6, 44.0, 3.0, 14.0, "steel_dark");
    m.b(0.0, 3.0, 1.4, 44.0, 55.0, 12.4, t);
    m.b(0.0, 58.0, 0.6, 46.0, 1.8, 15.0, if wood { s.wood2 } else { "brushed" });
    let open = (s.h(510) * 35.0) as i32;
    for r in 0..7 {
        for i in 0..5 {
            let (x, y) = (-17.2 + i as f32 * 8.6, 4.4 + r as f32 * 7.6);
            let out = if r * 5 + i == open || f < 0.5 && r == 4 { 5.4 } else { 0.0 };
            m.b(x, y, -5.2 - out, 7.8, 6.6, 0.8, if wood { s.wood2 } else { "steel" });
            m.b(x, y + 4.0, -5.9 - out, 4.4, 1.8, 0.4, "paper");
            m.b(x, y + 1.4, -6.2 - out, 1.8, 1.2, 1.0, "brass");
            if out > 0.0 {
                m.b(x, y + 0.4, -5.0 - out * 0.5 + 0.2, 7.0, 0.9, out + 0.8, t);
                for q in LR {
                    m.b(x + q * 3.5, y + 0.6, -5.0 - out * 0.5 + 0.2, 0.6, 4.4, out + 0.6, t);
                    // it is this drawer
                    m.b(x + q * 1.5, y + 1.3, -7.4, 1.9, 1.7, 1.9, "milk");
                    m.t(x + q * 1.5, y + 2.9, -7.5, 1.0, 0.4, 1.0, "glass_dark", hx(0x7090E0));
                }
            }
        }
    }
    for i in 0..3 {
        let x = -14.0 + i as f32 * 12.0 + s.h(520 + i) * 4.0;
        match i {
            0 => m.jar(x, 59.8, 1.0, 5.4, 7.0, "brushed", W, "tin"),
            1 => { m.b(x, 59.8, 1.0, 8.0, 5.0, 6.0, "crate"); m.b(x, 62.0, -2.2, 5.0, 2.0, 0.4, "paper") }
            _ => m.drum(x, 59.8, 1.0, 3.4, 3.0, "copper", "copper", W),
        }
    }
}

/// For the joints. There is another drum behind it, for the ones who like it warm.
pub fn oil_pump(m: &mut M, s: &Look, f: f32) {
    let c = s.one(4, &[hx(0x3E6A5A), hx(0x2E4A7A), hx(0x8A3A2C)]);
    let t = if s.tier == 0 { "rust_heavy" } else { "tin" };
    m.b(0.0, 0.0, 0.0, 24.0, 1.4, 26.0, "steel_dark");
    m.drum(0.0, 1.4, 2.0, 9.4, 28.0, "steel_dark", t, if s.tier == 0 { W } else { c });
    for y in [10.0, 20.0] {
        m.drum(0.0, y, 2.0, 9.8, 1.2, t, t, if s.tier == 0 { W } else { c.scale(0.8) });
    }
    m.b(0.0, 14.0, -7.8, 7.4, 6.0, 0.6, "hazard");
    m.b(0.0, 29.4, 2.0, 2.4, 11.0, 2.4, "steel_dark");
    m.b(0.0, 38.0, 2.0, 5.4, 4.4, 5.4, if s.tier >= 3 { "brass" } else { "steel" });
    m.moves(f < 0.5, Motion::Spin { axis: Vec3::Z, rate: 0.5 }, [0.0, 40.2, -1.4], |m| {
        m.b(0.0, 39.4, -1.6, 1.6, 1.6, 2.2, "brushed");
        m.r(2.6, 40.2, -3.0, 6.6, 1.1, 1.0, [0.0, 0.0, 0.0], "brushed", W);
        m.b(5.4, 39.2, -4.4, 1.4, 1.4, 3.4, "dark_planks");
    });
    m.bar([-2.0, 40.6, 2.0], [-7.0, 40.0, -2.0], 1.4, "brushed", W);
    m.swag([-7.0, 40.0, -2.0], [-8.0, 8.0, -9.0], 4.0, 1.3, "rubber", RUB);
    m.r(-8.0, 6.6, -9.4, 1.2, 4.0, 1.2, [20.0, 0.0, 0.0], "brass", W);
    m.b(-4.0, 1.4, -9.0, 13.0, 1.0, 7.0, "steel_dark");
    m.b(-4.0, 1.9, -9.0, 11.0, 0.7, 5.4, "asphalt");
    m.quick(Motion::Fall { by: 2.6, every: 3.1, at: 0.4 }, [-8.4, 4.6, -10.0], |m| m.t(-8.4, 4.4, -10.0, 0.6, 1.0, 0.6, "ice", hx(0x4A3418)));
}

/// What the place is short of, with what it will give, and little drawings for those who would rather not read.
pub fn wanted_board(m: &mut M, s: &Look, _: f32) {
    let wood = if s.culture == 3 { "steel_dark" } else { s.wood };
    for q in LR {
        m.b(q * 21.0, 0.0, 1.0, 2.4, 66.0, 2.4, wood);
        m.b(q * 21.0, 0.0, 0.6, 3.4, 1.6, 9.0, "steel_dark");
    }
    m.b(0.0, 20.0, 1.0, 40.4, 42.0, 1.6, if s.culture == 3 { "cladding_black" } else { "cork" });
    m.b(0.0, 62.0, 0.6, 46.0, 2.0, 5.0, wood);
    if s.culture == 3 {
        m.glow(0.0, 61.2, -1.4, 38.0, 0.8, 0.8, "neon_bar_pink", W);
    }
    m.b(0.0, 56.0, -0.2, 30.0, 4.4, 0.6, "hazard");
    for i in 0..6 {
        let h = |n: i64| s.h(530 + i * 6 + n);
        let (x, y) = (-12.4 + (i % 3) as f32 * 12.4 + (h(0) - 0.5) * 2.0, 22.4 + (i / 3) as f32 * 16.4 + (h(1) - 0.5) * 2.0);
        let e = [0.0, 0.0, (h(2) - 0.5) * 9.0];
        m.r(x, y + 7.0, 0.05 - i as f32 * 0.02, 10.4, 14.0, 0.3, e, if h(3) < 0.3 { "ledger_page" } else { "paper" }, W);
        // an arm, a leg, a hand, a body or a head
        let c = hx(0x2A2C34);
        let mut draw = |a: &[(f32, f32, f32, f32)]| for (dx, dy, w, k) in a { m.r(x + dx, y + dy, -0.18 - i as f32 * 0.02, *w, *k, 0.2, e, "plastic", c) };
        match (h(4) * 5.0) as i32 {
            0 => draw(&[(-1.0, 11.0, 2.0, 4.0), (0.0, 8.0, 3.0, 1.8), (1.4, 6.4, 1.6, 3.4)]),
            1 => draw(&[(0.0, 10.4, 2.4, 4.6), (0.0, 6.4, 1.8, 3.6), (0.8, 4.6, 3.0, 1.0)]),
            2 => draw(&[(0.0, 9.0, 5.0, 4.6), (0.0, 5.8, 3.4, 1.8)]),
            3 => draw(&[(0.0, 9.0, 4.4, 4.4), (0.0, 6.2, 1.4, 1.2)]),
            _ => draw(&[(0.0, 7.0, 3.0, 2.6), (-0.9, 9.4, 0.6, 2.2), (0.0, 9.6, 0.6, 2.6), (0.9, 9.4, 0.6, 2.2)]),
        }
        m.r(x, y + 2.4, -0.18 - i as f32 * 0.02, 6.4, 1.6, 0.2, e, "plastic", if h(5) < 0.5 { hx(0xB83A30) } else { hx(0x2E5AA8) });
        m.b(x, y + 12.6, -0.4, 0.8, 0.8, 0.5, "brass");
    }
}

/// So much a kilo, whoever it was.
pub fn part_scale(m: &mut M, s: &Look, f: f32) {
    let (t, c) = coat(s);
    m.b(0.0, 0.0, -2.0, 33.0, 3.0, 28.0, "steel_dark");
    m.moves(f < 0.5, Motion::Bob { to: Vec3::new(0.0, -0.8, 0.0), every: 1.6 }, [0.0, 3.0, -4.0], |m| m.b(0.0, 3.2, -4.0, 30.0, 1.6, 23.0, if s.tier == 0 { "rust_plate" } else { "tread_plate" }));
    m.t(0.0, 3.0, 10.4, 7.0, 34.0, 5.0, t, c);
    m.t(0.0, 37.0, 9.4, 20.0, 20.0, 5.4, t, c);
    m.drum(0.0, 56.0, 9.4, 3.0, 1.4, "steel_dark", "steel_dark", W);
    m.wheel([0.0, 47.0, 6.4], 8.2, 12, 1.2, 1.2, 0, "brushed");
    m.pic(0.0, 39.4, 6.5, 15.0, 15.0, [0.0; 3], "dial", W);
    m.moves(f < 0.5, Motion::Swing { axis: Vec3::Z, by: 34.0, every: 1.9 }, [0.0, 47.0, 6.3], |m| m.r(1.6, 49.4, 6.3, 0.9, 6.4, 0.3, [0.0, 0.0, -34.0], "fruit_red", W));
    m.b(0.0, 46.4, 6.2, 1.6, 1.6, 0.9, "steel_dark");
    m.b(0.0, 30.0, 7.6, 8.4, 4.4, 0.6, "paper");
    // the last one is still on it
    if s.h(540) < 0.6 {
        let k = Make::of(s, 541);
        limbs::arm(m, Bit::at([9.0, 7.0, -4.0], [0.0, 14.0, -90.0]), &k, 20.0, 0.5);
    }
}

/// What the magnet did not want and the bench did not want. It has a very small window.
pub fn melter(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    m.b(0.0, 0.0, 1.0, 46.0, 5.0, 42.0, "steel_dark");
    m.drum(0.0, 5.0, 2.0, 19.6, 36.0, "steel_dark", if s.tier <= 1 { "rust_heavy" } else { "dark_brick" }, W);
    for y in [9.0, 22.0, 35.0] {
        m.drum(0.0, y, 2.0, 20.6, 2.0, "steel_dark", "steel_dark", W);
    }
    m.drum(0.0, 41.0, 2.0, 15.0, 6.0, "steel_dark", "rust_plate", W);
    m.drum(0.0, 47.0, 2.0, 5.4, 64.0, "steel_dark", "rust_plate", W);
    for y in [66.0, 90.0] {
        m.drum(0.0, y, 2.0, 6.2, 1.8, "steel_dark", "steel_dark", W);
    }
    // the door, on two hinges as thick as a wrist
    m.b(0.0, 13.0, -18.6, 20.0, 18.0, 2.4, "steel_dark");
    m.b(-11.4, 16.0, -19.4, 3.0, 3.4, 3.4, "brushed");
    m.b(-11.4, 25.0, -19.4, 3.0, 3.4, 3.4, "brushed");
    m.b(8.0, 20.4, -20.8, 2.0, 4.4, 2.4, "brushed");
    if on {
        m.glow(0.0, 18.0, -20.0, 9.0, 7.4, 0.5, "ember", W);
        m.quick(Motion::Flicker { on: 0.7 }, [0.0, 21.0, -20.6], |m| m.glow(0.0, 19.0, -20.4, 6.0, 5.0, 0.3, "lamp_warm", hx(0xFFC060)));
    } else {
        m.b(0.0, 18.0, -20.0, 9.0, 7.4, 0.5, "glass_dark");
    }
    // where it runs out, and the bricks it is let set in
    m.r(0.0, 9.6, -22.0, 5.4, 1.6, 9.0, [-22.0, 0.0, 0.0], "steel_dark", W);
    if on {
        m.glow = true;
        m.r(0.0, 10.7, -22.0, 3.0, 0.7, 8.4, [-22.0, 0.0, 0.0], "ember", W);
        m.glow = false;
    }
    for i in 0..3 {
        m.b(-12.0 + i as f32 * 12.0, 0.0, -25.0, 10.0, 4.4, 6.0, "steel_dark");
        let hot = on && i == 1;
        if hot { m.glow(-12.0 + i as f32 * 12.0, 4.2, -25.0, 7.4, 0.5, 4.0, "ember", W) } else { m.b(-12.0 + i as f32 * 12.0, 4.2, -25.0, 7.4, 0.5, 4.0, "brushed") }
    }
    m.b(17.0, 28.0, -16.0, 5.4, 5.4, 1.2, "dial");
    m.bar([17.0, 30.0, -15.0], [14.0, 34.0, -8.0], 1.2, "copper", W);
}

/// How they come from the works, and how some of them go back: on their feet, with straw in the gaps.
pub fn packing_case(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "birch_planks" } else { "crate" };
    m.b(0.0, 0.0, 0.0, 36.0, 3.0, 28.0, t);
    m.b(0.0, 3.0, 12.6, 36.0, 80.0, 1.8, t);
    for q in LR {
        m.b(q * 17.0, 3.0, -0.4, 1.8, 80.0, 25.0, t);
        for y in [6.0, 42.0, 76.0] {
            m.b(q * 18.3, y, -0.4, 0.9, 4.4, 27.0, s.wood);
        }
    }
    m.b(0.0, 83.0, 0.0, 37.0, 1.8, 28.0, t);
    // the shape somebody has to have to go in it, cut out of something soft
    let foam = hx(0xD8CFA8);
    for q in LR {
        m.t(q * 13.4, 3.0, 3.0, 5.4, 33.0, 16.0, "fleece", foam);
        m.t(q * 14.8, 36.0, 3.0, 2.6, 28.0, 16.0, "fleece", foam);
        m.t(q * 12.6, 64.0, 3.0, 7.0, 19.0, 16.0, "fleece", foam);
    }
    m.t(0.0, 3.0, 11.0, 24.0, 80.0, 1.4, "fleece", foam.scale(0.86));
    if f < 0.5 {
        // the straps have been cut
        m.r(-9.0, 34.6, -5.2, 9.0, 2.0, 0.7, [0.0, 20.0, -40.0], "leather", W);
        m.r(9.0, 34.0, -5.2, 9.0, 2.0, 0.7, [0.0, -20.0, 40.0], "leather", W);
    } else {
        for y in [26.0, 54.0] {
            for q in LR {
                m.b(q * 14.0, y, -9.6, 5.0, 2.2, 0.8, "leather");
                m.b(q * 11.2, y - 0.3, -9.8, 1.4, 2.8, 0.9, "brass");
            }
        }
    }
    for i in 0..9 {
        let h = |n: i64| s.h(550 + i * 4 + n);
        m.r((h(0) - 0.5) * 26.0, 3.5 + h(1) * 1.4, -9.0 + h(2) * 9.0, 7.0, 0.8, 1.2, [0.0, h(3) * 180.0, h(1) * 14.0], "hay", W);
    }
    m.b(-6.0, 84.8, -4.0, 14.0, 0.4, 9.0, "paper");
    m.pic(-18.9, 30.0, 0.0, 14.0, 14.0, [0.0, 90.0, 0.0], "label", W);
}

/// A wall of cells, taking turns. When somebody has been standing in the road for two days this is what they need.
pub fn cell_rack(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let metal = if s.tier == 0 { "rust_plate" } else { "steel_dark" };
    for q in LR {
        m.b(q * 20.0, 0.0, 0.0, 1.8, 68.0, 13.0, metal);
    }
    m.b(0.0, 0.0, 6.0, 38.4, 68.0, 0.9, metal);
    for r in 0..5 {
        let y = 1.0 + r as f32 * 13.2;
        m.b(0.0, y, 0.0, 38.4, 1.2, 12.0, metal);
        for i in 0..4 {
            let x = -14.4 + i as f32 * 9.6;
            let k = s.h(560 + r as i64 * 4 + i as i64);
            // (somebody has been to it already today)
            if k < 0.16 {
                continue;
            }
            m.t(x, y + 1.2, -0.6, 7.4, 8.6, 8.6, "plastic", if s.culture == 3 { hx(0x24262C) } else { hx(0x4A5A50) });
            m.b(x, y + 9.8, -0.6, 4.4, 0.9, 3.0, "copper");
            m.b(x, y + 4.0, -5.1, 5.4, 3.0, 0.5, "steel_dark");
            let c = if k > 0.72 { hx(0xFF5038) } else { hx(0x60FF90) };
            let light = |m: &mut M| m.glow(x - 1.6 + 1.6 * (k * 7.0).fract() * 2.0, y + 5.0, -5.45, 1.1, 1.1, 0.3, "lamp_white", c);
            if !on {
                m.b(x, y + 5.0, -5.45, 1.1, 1.1, 0.3, "glass_dark");
            } else if i % 2 == 0 && r % 2 == 0 {
                m.quick(Motion::Flicker { on: 0.4 + k * 0.4 }, [x, y + 5.0, -5.4], light);
            } else {
                light(m);
            }
        }
    }
    m.b(0.0, 67.0, 0.0, 42.0, 1.8, 14.0, metal);
    m.swag([-12.0, 67.6, 3.0], [16.0, 67.6, 3.0], -3.0, 1.0, "rubber", RUB);
}

/// One of them taken apart and hung up again in the right order, with a hand's breadth between one part and the next, so
/// that people can see that there is nothing in it. Children ask what is in the gaps.
pub fn showpiece(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let kuro = s.culture == 3;
    m.drum(0.0, 0.0, 0.0, 17.0, 2.0, "steel_dark", "steel_dark", W);
    m.drum(0.0, 2.0, 0.0, 16.0, 1.6, if kuro { "black_marble" } else { "tile_white" }, if s.tier >= 3 { "brass" } else { "brushed" }, W);
    if on {
        m.ring(12, 16.6, |m, x, z, a| {
            let g = std::mem::replace(&mut m.glow, true);
            m.r(x, 1.2, z, 8.4, 0.8, 0.5, [0.0, a, 0.0], if kuro { "neon_bar_cyan" } else { "lamp_white" }, W);
            m.glow = g;
        });
    }
    // two rods it all hangs from
    for q in LR {
        m.b(q * 3.0, 3.0, 9.0, 1.0, 93.0, 1.0, "brushed");
        m.bar([q * 3.0, 4.0, 9.0], [q * 9.0, 3.4, 9.0], 1.0, "brushed", W);
    }
    m.b(0.0, 95.4, 9.0, 9.0, 1.2, 1.6, "brushed");
    let k = Make::kind(s, 580, s.one(581, &[1u8, 2, 2, 0])).whole();
    let hold = |m: &mut M, x: f32, y: f32, z: f32| m.bar([if x.abs() < 0.1 { 3.0 } else { 3.0 * x.signum() }, y, 9.0], [x, y, z], 0.5, "brushed", W);
    let far = if on { 1.0 } else { 0.0 };
    // from the top: the crown, the head, the ring, and so on down to the soles
    limbs::head(m, Bit::at([0.0, 80.0, 0.0], [0.0; 3]), &k);
    hold(m, 0.0, 86.0, 4.6);
    m.drum(0.0, 76.6, 0.0, 3.4, 0.9, "copper", "steel_dark", W);
    m.b(0.0, 76.8, 4.6, 0.6, 0.6, 9.0, "brushed");
    m.b(1.5, 76.8, 9.0, 4.0, 0.6, 0.8, "brushed");
    limbs::trunk(m, Bit::at([0.0, 72.0, 0.0], [0.0; 3]), &k);
    hold(m, 0.0, 66.0, 3.0);
    for q in LR {
        let x = q * (9.0 + 3.6 * far);
        limbs::arm(m, Bit::at([x, 68.6, 0.0], [0.0, 0.0, q * 4.0]), &k, 5.0, 0.2);
        hold(m, x, 68.6, 1.0);
        m.b(q * (6.6 + 1.6 * far), 67.6, 0.0, 0.9, 2.0, 2.0, "copper");
        hold(m, q * (6.6 + 1.6 * far), 68.6, 0.6);
        let (x, y) = (q * (3.4 + 1.2 * far), 47.4 - 3.0 * far);
        limbs::leg(m, Bit::at([x, y, 0.0], [0.0; 3]), &k, 2.0);
        hold(m, x, y, 1.6);
        hold(m, x, y - 20.0, 1.6);
    }
    // and a line from each to what it is called
    for (i, (x, y)) in [(12.4f32, 86.0f32), (-14.4, 74.0), (15.0, 60.0), (-14.0, 34.0)].into_iter().enumerate() {
        let q = x.signum();
        m.bar([3.0 * q, y, 9.4], [x, y, 9.4], 0.35, "steel_dark", W);
        m.r(x + q * 2.6, y, 9.2, 5.6, 3.0, 0.3, [0.0; 3], "paper", W);
        m.b(x + q * 2.6, y + 0.3, 8.9, 4.0 - (i % 2) as f32, 0.5, 0.2, "steel_dark");
    }
}
