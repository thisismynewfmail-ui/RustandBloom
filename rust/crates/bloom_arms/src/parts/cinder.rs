//! Out of the Cinderlock works: red brass, black iron, rings to keep it cool, and never quite enough
//! of them. (`concept_rifle_01`, `concept_shotgun_scrap_00`, `concept_minigun_00`, `concept_steampunk_00`.)

use super::*;
use crate::kit::{Bone, Joint, Palm, F};
use crate::look::{GOLD, STEEL};
use glam::Vec3;

/// Two steps of brass shut in by iron, with a rail along the top.
pub fn receiver(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.2, 3.0], [4.4, 6.4, 13.0], l.trim).print(F::Sides, 0, 0, &["l"]).print(F::Sides, -1, 0, &["h", "i", "h", "h", "g", "h"]);
    b.cube([0.0, -0.6, 11.0], [3.8, 4.6, 4.0], l.trim).print(F::Sides, 1, 1, &["ih", "hg"]);
    b.cube([0.0, -4.6, 2.2], [4.0, 1.2, 13.4], l.trim);
    b.cube([0.0, 2.4, 3.2], [2.6, 0.9, 14.6], l.dark);
    b.cube([0.0, 3.1, 4.6], [2.0, 0.7, 8.0], l.dark);
    b.gem(2.2, -1.0, 7.0, 3.4, 0.5, l.dark).print(F::Sides, 1, 1, &["4"]);
    // two canisters of something on each flank, and their taps
    b.both(|b| {
        for z in [2.2, -1.4] {
            b.cube([2.6, -1.4, z], [1.2, 5.6, 3.0], l.dark).print(F::R, 0, 1, &["132", "254", "121"]);
            b.cube_r([2.6, 2.2, z + 0.2], [0.8, 2.2, 1.0], [-18.0, 0.0, 0.0], l.dark);
            b.cube_r([2.6, 3.8, z - 0.4], [0.9, 1.8, 1.8], [24.0, 0.0, 0.0], l.dark);
        }
    });
    b.cube([0.0, -1.0, -4.7], [4.6, 6.6, 2.4], l.dark);
    // the bolt, and a handle on it that turns down
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 1.0], 1.6, 9.6, 1.0, l.metal);
        b.rod([1.6, 1.2, 6.4], [4.0, 0.2, 6.8], 1.0, false, l.metal);
        b.cube([4.3, 0.0, 6.8], [1.5, 1.5, 1.5], l.dark);
        b.at.bolt = Some([4.3, 0.0, 6.8].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 1.0, 6.0), axis: Vec3::NEG_Z, turn: -62.0, slide: Vec3::new(0.0, 0.0, 5.2), on: Bone::Body });
    // trigger, and the guard round it
    b.on(Bone::Trigger, |b| { b.plate(0.0, -5.0, 5.6, &["h", "g"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -5.0, 5.4], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, -5.2, 6.8, &["...h", "...i", "...h", "hihh", "...g"], l.dark);
    *s = Seat { nose: -5.9, face: -5.9, chin: [-5.9, -2.6], tail: [13.0, -1.6, 4.8], hand: [8.6, -5.0], well: [0.6, -5.2], crown: [8.8, 0.6, 3.4], flank: [2.2, -1.0, 7.0], wide: 4.4, port: [2.4, 0.8, -3.0], bore: 3.0 };
}

/// A thin barrel in five square rings.
pub fn ringed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(16.0);
    b.bar([0.0, 0.0], 3.0, s.nose, end, l.metal);
    let n = ((s.nose - end - 5.0) / 3.6) as i32;
    for i in 0..n {
        b.bar([0.0, 0.0], 5.2, s.nose - 1.2 - i as f32 * 3.6, s.nose - 3.0 - i as f32 * 3.6, l.metal);
    }
    // the band that everything underneath hangs from, and the front sight
    let z = s.nose - 1.2 - (n as f32 - 0.5) * 3.6;
    b.cube([0.0, -0.35, z + 1.6], [3.05, 7.4, 2.05], STEEL.toned(0.62, 0.9));
    b.cube([0.0, 4.4, z - 0.4], [0.8, 2.0, 0.9], l.dark);
    s.nose = end;
    s.bore = 3.0;
}

/// A cage for the flash, in a square brass collar.
pub fn caged(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.6;
    b.bar([0.0, 0.0], 3.6, z, z - 5.4, l.metal).vents(F::Upper, 1, 1, 3, 2, 9, 1, true).vents(F::Lower, 1, 1, 3, 2, 9, 1, true);
    b.bar([0.0, 0.0], 4.2, z - 5.2, z - 7.0, l.trim).bore(1);
    s.nose = z - 7.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Red wood narrowing to the wrist, in a sleeve that holds a row of cartridges.
pub fn sleeved_stock(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    b.taper([z + 11.0, y - 1.8, 3.4, 8.6], [z, y, 3.0, h], l.wood);
    b.cube([0.0, y - 1.8, z + 11.4], [3.8, 9.0, 1.0], l.dark);
    b.cube([0.0, y + 0.6, z + 6.4], [4.4, 5.4, 7.6], l.dark).draw(F::Sides, |t, _| for i in 0..3 { for v in 1..4 { let c = l.metal.at(4 - v / 2); t.put(1 + i * 2, v, c) } });
    b.gem(1.7, y - 4.0, z + 8.6, 2.0, 0.4, l.trim);
    b.at.butt = Some([0.0, y - 1.4, z + 12.0].into());
}

/// Chequered, with an iron strap up the back.
pub fn raked_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-17.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.8, z], [3.0, 7.6, 4.0], l.wrap).print(F::Sides, 0, 0, &["g", "h", "g", "g", "h", "g", "g"]);
        b.cube([0.0, y - 8.0, z], [3.4, 1.4, 4.4], l.dark);
        b.at.grip = b.spot([0.0, y - 3.2, z]);
    });
    b.at.rake = 17.0;
}

pub fn ribbed_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let h = 6.4 + k.load as f32 * 0.05;
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - h * 0.5 + 0.6, z], [3.4, h + 1.0, 5.6], l.dark).draw(F::Sides, |t, _| for v in 1..t.h { let c = t.mat.at(3); t.put(1, v, c); t.put(3, v, c) });
        b.cube([0.0, y - h - 0.6, z], [4.2, 1.8, 6.4], l.dark);
        b.at.mag = Some(b.spot([0.0, y - h + 0.6, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 6.0, 1.0]);
}

/// A long glass on two feet.
pub fn telescope(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let (mid, up) = ((a + z) * 0.5, y + 3.8);
    b.bar([0.0, up], 3.4, mid + 6.4, mid - 3.2, l.dark).band(4, 1, l.metal);
    b.bar([0.0, up], 4.2, mid - 3.0, mid - 6.4, l.dark).draw(F::Front, |t, _| { let c = GOLD.at(1); t.rect(1, 1, t.w - 2, t.h - 2, c) });
    b.bar([0.0, up], 4.0, mid + 7.6, mid + 6.0, l.dark);
    b.cube([0.0, up + 2.9, mid + 1.0], [1.2, 1.2, 1.2], l.dark);
    for q in [2.4, -2.4] {
        b.cube([0.0, y + 0.8, mid + q], [1.6, 2.6, 2.4], l.dark);
    }
    b.at.eye = [0.0, up, mid + 8.0].into();
}

/// Wood between iron caps, a rod under the barrel, and a long blade on the end of that.
pub fn capped_blade(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let ([z, y], long) = (s.chin, (s.chin[0] - s.nose).max(14.0));
    let y = y - 1.8;
    b.cube([0.0, y, z - 3.7], [3.6, 3.6, 9.0], l.wood).draw(F::Top, |t, _| for u in 0..t.w { for v in 0..t.h { let c = l.dark.at(1 + (u % 2)); t.put(u, v, c) } });
    b.cube([0.0, y, z - 8.5], [4.2, 4.6, 2.0], l.dark);
    let end = z - (long - 9.0).clamp(12.0, 19.0);
    b.bar([0.0, y], 2.0, z - 9.0, end, l.metal);
    b.bar([0.0, y], 2.8, z - 11.4, z - 13.2, l.metal);
    b.cube([0.0, y + 1.8, z - 12.2], [1.2, 3.0, 1.8], l.metal);
    b.plate(0.0, y + 0.8, end + 4.0, &["S1123233443542332210", "0010112211211001...", "..................."], l.blade);
    b.at.fore = Some(([0.0, y - 1.9, z - 3.9].into(), Palm::Under));
    b.at.edge = Some([[0.0, y, end].into(), [0.0, y, end - 16.0].into()]);
}
