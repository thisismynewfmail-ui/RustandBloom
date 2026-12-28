//! The cage in which one goes up and down in a works who hangs on nothing. It is as wide as two people, it goes by itself, and it has never waited for anybody: whoever built it had seen what else goes up
//! and down there, and has given it ribs.
//!
//! Where its well is, at which floors it stops, and where it is at such a time says the house (`bloom_core`, `civ/own/mill/numbers.rs`); here is what it looks like ([`cage`]), and what it hangs from
//! ([`gallows`]).

use crate::kit::Bench;
use crate::rig::Rig;
use crate::stuff as S;
use glam::Vec3;

/// Half as wide as it is; how high one can be in it; where the rope is made fast; and how far each half of its gate turns, degrees.
pub const HALF: f32 = 0.92;
pub const HIGH: f32 = 3.0;
pub const EYE: f32 = 3.34;
pub const TURNS: f32 = 82.0;

/// The cage. Its own room begins in the middle of its floor, and its gate is at -z. What moves on it: `gate.l` and `gate.r`, about y; and `rope`, a metre of it from [`EYE`] on up, that is drawn out to as
/// much as there is of it.
pub fn cage(house: u8) -> Rig {
    let black = house == 1;
    let mut k = Bench::new(0xCA6E + house as u64);
    let (bone, iron) = if black { (S::BLACK_IRON, S::IRON) } else { (S::BONE.soot(0.26), S::RUSTED) };
    let h = HALF;
    // ---- what one stands on: plate, worn through to the metal in the middle, on two girders
    k.cube([0.0, -0.045, 0.0], [h * 2.0, 0.05, h * 2.0], S::PLATE_DARK);
    for x in [-0.55f32, 0.55] { k.ibeam([x, -0.14, -h], [x, -0.14, h], 0.12, 0.15, iron); }
    for (a, b) in [([-h, -0.05, -h], [h, -0.05, -h]), ([h, -0.05, -h], [h, -0.05, h]), ([h, -0.05, h], [-h, -0.05, h]), ([-h, -0.05, h], [-h, -0.05, -h])] { k.beam(a, b, 0.07, 0.11, iron); }
    // ---- four ribs from its corners up to where they meet
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        k.gut(&[(Vec3::new(x * h * 0.97, -0.05, z * h * 0.97), 0.060), (Vec3::new(x * h, 0.9, z * h), 0.046), (Vec3::new(x * h * 1.02, 1.9, z * h * 1.02), 0.050), (Vec3::new(x * h * 0.86, 2.62, z * h * 0.86), 0.044), (Vec3::new(x * 0.40, 3.02, z * 0.40), 0.038), (Vec3::new(x * 0.10, 3.16, z * 0.10), 0.034)], 6, bone);
    }
    // ---- thinner ones between them on three sides, and what one holds on to
    for i in 0..5 {
        let u = -0.62 + i as f32 * 0.31;
        for (a, b) in [(Vec3::new(u, 0.0, h), Vec3::Z), (Vec3::new(h, 0.0, u), Vec3::X), (Vec3::new(-h, 0.0, u), Vec3::NEG_X)] {
            let bow = 0.03 + 0.02 * k.dice.f();
            k.gut(&[(a * 0.99, 0.024), (a + b * bow + Vec3::Y * 1.1, 0.021), (a + b * bow * 0.6 + Vec3::Y * 2.1, 0.022), (a * 0.80 + Vec3::Y * 2.74, 0.019), (a * 0.30 + Vec3::Y * 3.06, 0.015)], 5, bone);
        }
    }
    for y in [0.14f32, 1.04, 2.16] { k.pipe(&[[-h * 0.98, y, -h * 0.96], [-h * 1.0, y, h * 0.98], [h * 1.0, y, h * 0.98], [h * 0.98, y, -h * 0.96]], if y == 1.04 { 0.026 } else { 0.016 }, 5, if y == 1.04 { S::BRASS } else { iron }); }
    // rags round it where they all hold on
    for z in [-0.2f32, 0.35] { k.gut(&[(Vec3::new(h, 1.04, z - 0.10), 0.030), (Vec3::new(h, 1.04, z), 0.046), (Vec3::new(h, 1.04, z + 0.10), 0.032)], 6, S::HIDE.soot(0.2)); }
    // ---- the crown it hangs by, and the lamp under that
    k.lathe([0.0, 3.06, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.23, 0.04], [0.25, 0.13], [0.12, 0.20], [0.07, 0.24]], 10, iron);
    k.hook([0.0, EYE + 0.06, 0.0], 0.09, S::IRON);
    k.cage_lamp([0.0, 3.05, 0.0], [0.0, -1.0, 0.0], 0.075, if black { S::LAMP_RED } else { S::LAMP_AMBER }, if black { [1.0, 0.12, 0.05] } else { [1.0, 0.50, 0.16] }, 5.0);
    // ---- the gate: two halves, ribs again, that meet like fingers
    for (name, s) in [("gate.l", -1.0f32), ("gate.r", 1.0)] {
        k.part(name, [s * h * 0.92, 0.0, -h * 0.98], |k| {
            for i in 0..4 {
                let u = -s * (0.05 + i as f32 * 0.245);
                k.gut(&[(Vec3::new(u, 0.05, 0.0), 0.022), (Vec3::new(u, 0.8, -0.05), 0.024), (Vec3::new(u - s * 0.02, 1.6, -0.05), 0.022), (Vec3::new(u - s * 0.05, 2.28 - 0.05 * i as f32, 0.0), 0.012)], 5, bone);
            }
            for y in [0.30f32, 1.12, 1.98] { k.beam([0.0, y, 0.012], [-s * 0.82, y, 0.012], 0.035, 0.012, iron); }
        });
    }
    k.part("rope", [0.0, EYE, 0.0], |k| { k.beam([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.045, 0.045, S::SINEW_DARK); });
    Rig::of(k)
}

/// What it hangs from: two rails that go down the well with it, `long` metres, a frame over the top of them, and the wheel that lets the rope out (`wheel`, about z). Its own room begins at the axle of that.
pub fn gallows(house: u8, long: f32) -> Rig {
    let mut k = Bench::new(0x6A11 + house as u64);
    let iron = if house == 1 { S::BLACK_IRON } else { S::RUSTED };
    for s in [-1.0f32, 1.0] {
        k.beam([s * 0.985, 0.5, 0.0], [s * 0.985, -long, 0.0], 0.05, 0.10, iron);
        k.beam([s * 0.985, 0.45, 0.0], [s * 0.30, 0.45, 0.0], 0.10, 0.12, iron);
        k.beam([s * 0.985, -0.35, 0.0], [s * 0.34, 0.42, 0.0], 0.06, 0.06, iron);
        k.beam([s * 0.30, 0.45, 0.0], [s * 0.12, 0.0, 0.12 * s], 0.07, 0.05, S::IRON);
        // (every few metres it is made fast to whatever is behind it)
        for i in 1..(long / 3.5) as i32 { let y = -3.5 * i as f32; k.beam([s * 0.985, y, 0.0], [s * 1.10, y, 0.0], 0.06, 0.16, S::IRON); }
    }
    k.part("wheel", [0.0, 0.0, 0.0], |k| {
        k.lathe([0.0, 0.0, -0.05], [0.0, 0.0, 1.0], &[[0.36, 0.0], [0.40, 0.01], [0.34, 0.04], [0.34, 0.06], [0.40, 0.09], [0.36, 0.10]], 18, S::IRON);
        for i in 0..5 { let a = i as f32 / 5.0 * std::f32::consts::TAU; k.beam([a.cos() * 0.05, a.sin() * 0.05, 0.0], [a.cos() * 0.36, a.sin() * 0.36, 0.0], 0.05, 0.05, iron); }
        k.tube([0.0, 0.0, -0.16], [0.0, 0.0, 0.16], 0.06, 8, S::BRASS);
    });
    Rig::of(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two people have room in it, its gate is where it says, and it is made in a moment.
    #[test]
    fn two_people_have_room_in_the_cage() {
        for house in 0..2 {
            let r = cage(house);
            for n in ["gate.l", "gate.r", "rope"] { assert!(r.has(n).is_some(), "{n}"); }
            let (lo, hi) = r.bounds();
            assert!(lo.x > -1.02 && hi.x < 1.02 && lo.z > -1.05 && hi.z < 1.02 && lo.y > -0.3 && hi.y < EYE + 1.3, "{lo} {hi}");
            assert!(r.lumps.iter().filter(|l| l.lo.y > 0.4 && l.hi.y < 1.6).all(|l| l.lo.x.abs().max(l.hi.x.abs()) > 0.6 || l.lo.z.abs().max(l.hi.z.abs()) > 0.6), "something stands in the middle of it");
            assert!(gallows(house, 50.0).has("wheel").is_some());
        }
    }
}
