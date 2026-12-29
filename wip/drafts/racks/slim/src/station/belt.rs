//! A length of belt: slats on two chains over rollers, between cheeks like ribs. As long as it is asked to be. It runs from +z to -z, and its slats go
//! as far as it has run. Its origin is the floor under its middle.

use super::*;
use crate::kit::{F, P3};
use crate::score::{Hum, Ease};
use crate::rig::Spot;
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "belt",
    name: "a belt",
    sort: Sort::Track,
    room: [1.3, 6.0, 1.1],
    options: &[Choice { id: "run", name: "Run", about: "It runs.", takes: takes::NOTHING }],
    build,
    habit,
    score,
    view: [0.7, 40.0, 18.0, 6.5],
};
/// How high its bed is, how wide, and how far apart its slats.
pub const BED: f32 = 0.86;
pub const WIDE: f32 = 0.92;
pub const PITCH: f32 = 0.25;
const DRUM: f32 = 0.17;

fn build(k: &mut Bench, s: &Spec) {
    let l = s.long.max(1.5);
    let h = l * 0.5;
    let bone = if s.house == 1 { S::PLATE_DARK } else { S::BONE };
    let w = WIDE * 0.5;
    // ---- cheeks, and legs like shins
    k.both(|k| {
        k.beam([w + 0.06, BED - 0.03, -h + 0.05], [w + 0.06, BED - 0.03, h - 0.05], 0.07, 0.22, S::PLATE_DARK).band(F::Sides, 0.0, 0.03, S::STEEL);
        let n = (l / 1.8).ceil().max(2.0) as usize;
        k.row([w + 0.05, 0.0, -h + 0.35], [w + 0.05, 0.0, h - 0.35], n, |k, _| {
            k.gut(&[(Vec3::new(0.05, 0.02, 0.0), 0.075), (Vec3::new(0.02, 0.16, 0.0), 0.040), (Vec3::new(0.0, 0.48, 0.0), 0.036), (Vec3::new(0.0, BED - 0.12, 0.0), 0.062)], 6, bone);
            k.cube([0.05, 0.02, 0.0], [0.20, 0.04, 0.20], S::IRON);
            k.gut(&[(Vec3::new(0.0, BED - 0.20, 0.0), 0.030), (Vec3::new(-0.24, BED - 0.36, 0.0), 0.024), (Vec3::new(-w - 0.05, BED - 0.42, 0.0), 0.026)], 5, bone);
            // a rib that stands up beside the bed, so that nothing rolls off
            k.gut(&[(Vec3::new(0.03, BED + 0.02, 0.0), 0.032), (Vec3::new(0.09, BED + 0.16, 0.0), 0.024), (Vec3::new(0.05, BED + 0.30, 0.0), 0.010)], 5, bone);
        });
        k.hose_still(&[[w + 0.12, BED - 0.10, -h + 0.2], [w + 0.15, BED - 0.24, -h * 0.4], [w + 0.13, BED - 0.12, 0.1], [w + 0.16, BED - 0.26, h * 0.5], [w + 0.12, BED - 0.10, h - 0.2]], 0.026, S::HOSE);
    });
    k.cube([0.0, BED - 0.09, 0.0], [WIDE - 0.02, 0.05, l - DRUM * 2.2], S::BLACK_IRON);
    // ---- the drums at its ends, and rollers between
    for (n, z) in [("drum.a", -h + DRUM), ("drum.b", h - DRUM)] {
        k.part(n, [0.0, BED - DRUM, z], |k| {
            k.roller([-w, 0.0, 0.0], [w, 0.0, 0.0], DRUM - 0.025, S::IRON);
            for i in 0..5 { let a = i as f32 / 5.0 * std::f32::consts::TAU; k.turned([0.0; 3], [a.to_degrees(), 0.0, 0.0], |k| { k.cube([0.0, DRUM - 0.012, 0.0], [WIDE - 0.04, 0.030, 0.13], S::RUBBER); }); }
        });
    }
    // ---- the slats: all of them slide a slat's breadth and are where they were
    let slat = k.cast(|k| {
        k.cube([0.0, -0.012, 0.0], [WIDE - 0.02, 0.026, PITCH - 0.022], S::BELT);
        k.cube([0.0, 0.010, -PITCH * 0.32], [WIDE - 0.16, 0.022, 0.030], S::STEEL.into(crate::paint::DARK_RUST, 0.35, 5.0));
    });
    let n = ((l - DRUM * 2.0) / PITCH).floor() as i32;
    k.part("lane", [0.0, BED, 0.0], |k| {
        for i in 0..n { k.put_at(&slat, [0.0, 0.0, (i as f32 - (n - 1) as f32 * 0.5) * PITCH], [0.0; 3]); }
    });
    k.part("under", [0.0, BED - DRUM * 2.0 - 0.02, 0.0], |k| {
        for i in 0..n { k.put_at(&slat, [0.0, 0.0, (i as f32 - (n - 1) as f32 * 0.5) * PITCH], [0.0, 0.0, 180.0]); }
    });
    // ---- the motor, on one side
    k.stand([w + 0.36, 0.0, h - 0.6], [0.36, 0.42, 0.52], S::PLATE_RUST);
    k.lathe([w + 0.36, 0.42, h - 0.6], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.17, 0.26], [0.10, 0.34]], 8, S::IRON);
    k.beam([w + 0.20, 0.60, h - 0.6], [w + 0.08, BED - DRUM, h - DRUM], 0.05, 0.09, S::IRON);
    k.block([0.0, 0.0, 0.0], [WIDE + 0.30, BED, l]);
}
/// Where something lies on it that has gone so far from its beginning, in the belt's own room.
pub fn on_it(long: f32, s: f32) -> P3 {
    [0.0, BED + 0.02, long * 0.5 - s]
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let by = n.run.rem_euclid(PITCH);
    p.slide(rig.bone("lane"), Vec3::new(0.0, crate::dice::stir(n.clock * 13.0, n.seed as u64) * 0.0015 * n.rate, -by));
    p.slide(rig.bone("under"), Vec3::Z * by);
    let q = -(n.run / DRUM).to_degrees().rem_euclid(360.0);
    p.turn(rig.bone("drum.a"), Vec3::X, q);
    p.turn(rig.bone("drum.b"), Vec3::X, q);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    s.hums.push(Hum { t: 0.0, long: 60.0, name: "arm.on.mill.belt", at: Spot::on(0, [0.0, BED, 0.0]), loud: [0.5; 2], pitch: [1.0; 2] });
    let _ = Ease::Line;
    s.end(60.0);
    s.done()
}

