//! Gutterwork: pipe, plate and whatever the last one was made of. (`concept_pistol_scrap_00`, `_01`,
//! `concept_rifle_scrap_00`, `concept_spear_scrap_00`.)

use super::*;
use crate::kit::{Bone, F};
use crate::look::PITCH;

/// A lump of iron with a barrel in it.
pub fn lump(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.4, 3.6], [3.8, 6.0, 9.4], l.dark).print(F::Sides, 2, 0, &["45", "34", "33"]);
    b.cube([0.0, 0.4, 9.2], [3.0, 3.6, 2.6], l.dark);
    // the slide rides on top
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 2.9, 3.4], [2.4, 1.0, 8.6], l.dark);
        b.cube([0.0, 3.7, 6.0], [1.6, 0.8, 2.0], l.dark);
        b.at.bolt = Some([0.0, 3.4, 7.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    b.on(Bone::Hammer, |b| { b.cube_r([0.0, 2.0, 10.8], [1.4, 1.2, 2.4], [38.0, 0.0, 0.0], l.dark); });
    b.swings(Bone::Hammer, [0.0, 1.0, 9.8], [1.0, 0.0, 0.0], 40.0);
    b.gem(1.9, -2.2, 2.6, 1.4, 0.4, PITCH);
    b.cube([0.0, -1.4, -1.6], [3.4, 5.4, 1.6], l.dark);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.4, 2.4, &["2", "1"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -3.4, 2.4], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, -3.4, 3.4, &["...2", "...1", "...2", "1211"], l.dark);
    *s = Seat { nose: -1.6, face: -1.6, chin: [-2.2, -1.7], tail: [10.4, 0.4, 3.6], hand: [5.6, -3.2], well: [0.4, -3.6], crown: [7.6, -1.0, 3.4], flank: [1.9, 0.4, 5.0], wide: 3.8, port: [2.0, 1.2, 1.0], bore: 3.0 };
}

pub fn pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long;
    b.bar([0.0, 0.0], 3.0, s.nose, end, l.metal).bore(1);
    b.bar([0.0, 0.0], 3.6, end + 2.4, end + 0.4, l.dark);
    s.nose = end;
    b.at.muzzle = [0.0, 0.0, end].into();
}

/// Pale bronze, as long as the rest of it, and stuffed with rag.
pub fn silencer(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 4.6, z, z - 8.8, l.trim).draw(F::Front, |t, _| { let c = l.dark.at(1); t.rect(1, 1, t.w - 2, t.h - 2, c) });
    b.bar([0.0, 0.0], 2.8, z - 8.8, z - 10.4, l.dark);
    b.bar([0.0, 0.0], 3.8, z - 10.4, z - 11.8, l.dark).bore(1);
    b.plate(0.0, -1.6, z - 3.2, &["3", "2", "1"], l.trim);
    s.nose = z - 11.8;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

pub fn strapped_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-20.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.7, z], [3.0, 7.6, 4.4], l.wrap).print(F::Sides, 0, 0, &["g", "h", "g", "g", "i", "g", "g"]);
        b.cube([0.0, y - 8.0, z], [3.4, 1.6, 4.8], l.dark);
        b.at.grip = b.spot([0.0, y - 3.2, z]);
        // the foot of the grip is the foot of the magazine, with a ring to pull it out by
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 5.0, z], [2.0, 7.0, 3.0], l.metal);
            b.cube([0.0, y - 9.0, z], [2.6, 0.7, 3.8], l.metal);
            b.plate(0.0, y - 9.2, z + 2.2, &["2..1", "2111"], l.dark);
            b.at.mag = Some(b.spot([0.0, y - 9.6, z]));
        });
        let (sn, cs) = 20f32.to_radians().sin_cos();
        b.slides(Bone::Mag, [0.0, -12.0 * cs, 12.0 * sn]);
    });
    b.at.rake = 20.0;
}

pub fn ladder_rail(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.face + 0.6;
    let n = ((z - s.nose) as i32).clamp(6, 14);
    let rows: Vec<String> = [0, 1, 2].iter().map(|r| (0..n).map(|u| if *r == 0 || u == n - 1 { '1' } else if u % 2 == 1 { '2' } else { '.' }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, 3.8, z, &rows, l.dark);
    b.cube([0.0, 3.6, z - n as f32 * 0.5], [1.4, 0.8, n as f32], l.dark);
    b.cube([0.0, 4.4, z - n as f32 + 0.8], [0.8, 0.8, 0.8], l.dark);
    b.at.eye = [0.0, 5.0, s.crown[0]].into();
}

pub fn slip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    b.cube([0.0, y - 1.1, z - 2.6], [2.6, 2.2, 5.2], l.wood);
    b.cube([0.0, y - 1.1, z - 5.8], [3.0, 2.8, 1.8], l.dark);
}
