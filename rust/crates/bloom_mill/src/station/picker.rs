//! What sees to the pegs. Four wheels in two slots of the ceiling, a box between them, a spine that it lets down and takes in again bone by bone, and a hand of three long fingers at the end of that. It has an
//! arm off its peg, by the joint, and lays it on the belt; it hangs up what comes off the washing line; and when there is nothing to do it feels after whoever is down there, and does not quite reach them. Its
//! origin is the ceiling over the middle of its bay. Nobody pulls a lever for it: where it has got to is said in every picture (`Reach`; `works_ways.rs` in the bridge).

use super::*;
use crate::dice::stir;
use crate::kit::F;
use crate::stuff as S;
use glam::Affine3A;

pub const MAKE: Make = Make {
    id: "picker",
    name: "the hand over the pegs",
    sort: Sort::Carrier,
    room: [2.0, 2.0, 5.2],
    options: &[Choice { id: "wait", name: "Wait", about: "It has nothing to do, and feels after whoever is down there.", takes: takes::NOTHING }],
    build,
    habit,
    score,
    view: [-1.7, 30.0, 4.0, 5.0],
};
/// So high over the floor of a bay that ceiling is.
pub const CEILING: f32 = 5.95;
/// So far under its palm the joint is of whatever it holds.
pub const GRIP: f32 = 0.13;
const BONES: usize = 13;

fn build(k: &mut Bench, s: &Spec) {
    let cast = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    // (where what it lives on comes out of the ceiling)
    k.cube([0.0, 0.02, 0.0], [0.30, 0.06, 0.30], S::IRON);
    let b = k.bone("box", [0.0, 0.0, 0.0]);
    k.on(b, |k| {
        k.cube([0.0, -0.20, 0.0], [0.24, 0.22, 0.44], S::IRON).panel(F::Sides, 0.03);
        k.both(|k| {
            k.cube([0.17, -0.13, 0.0], [0.05, 0.16, 0.56], S::IRON);
            for z in [-0.20, 0.20] { k.tube([0.13, -0.05, z], [0.21, -0.05, z], 0.065, 8, S::STEEL); }
            k.hose_still(&[[0.12, -0.22, 0.20], [0.24, -0.34, 0.10], [0.10, -0.46, 0.05]], 0.020, S::HOSE);
        });
        // ribs under it, that the spine comes out from between
        k.ribs([0.0, -0.32, 0.20], [0.0, -0.32, -0.20], [0.0, 1.0, 0.0], 4, 0.46, 0.30, 0.020, cast);
        k.cube([0.0, -0.22, -0.24], [0.06, 0.06, 0.05], S::IRON);
        k.cube([0.0, -0.22, -0.275], [0.045, 0.045, 0.02], S::LAMP_AMBER);
        k.lamp([0.0, -0.24, -0.34], [1.0, 0.55, 0.20], 2.6);
    });
    // ---- the spine: each bone has a length of the rope with it that goes up through the next
    let one = k.vertebra(cast);
    for i in 0..BONES {
        let w = 0.155 - 0.045 * i as f32 / BONES as f32;
        k.on(b, |k| k.part(&format!("v{i}"), [0.0, -0.30, 0.0], |k| {
            k.put(&one, Affine3A::from_scale(Vec3::new(w, w * 0.9, w)));
            k.tube([0.0, -0.02, 0.0], [0.0, 0.40, 0.0], 0.017, 5, S::SINEW_DARK);
            if i % 3 == 1 { k.tube([0.030, -0.02, 0.028], [0.030, 0.40, 0.028], 0.007, 4, S::STEEL); }
        }));
    }
    // ---- the hand: a wrist, a palm, three fingers of three bones
    let h = k.on(b, |k| k.bone("hand", [0.0, -0.40, 0.0]));
    k.on(h, |k| {
        k.lathe([0.0, 0.17, 0.0], [0.0, -1.0, 0.0], &[[0.034, 0.0], [0.052, 0.04], [0.040, 0.09], [0.070, 0.13], [0.082, 0.16], [0.050, 0.185]], 9, cast);
        k.tendons([0.0, 0.16, 0.05], [-0.05, 0.02, 0.05], [0.05, 0.02, 0.05], 3, 0.008, S::SINEW_DARK);
    });
    for (i, deg) in [62.0f32, -62.0, 180.0].into_iter().enumerate() {
        let (sn, c) = deg.to_radians().sin_cos();
        let f = k.on(h, |k| k.part_r(&format!("f{i}"), [sn * 0.066, 0.015, c * 0.066], [0.0, deg, 0.0], |k| {
            k.tube([-0.024, 0.0, 0.0], [0.024, 0.0, 0.0], 0.019, 6, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.021), (Vec3::new(0.0, -0.05, 0.045), 0.016), (Vec3::new(0.0, -0.12, 0.072), 0.017), (Vec3::new(0.0, -0.16, 0.075), 0.021)], 6, cast);
        }));
        let m = k.on(f, |k| k.part(&format!("m{i}"), [0.0, -0.165, 0.075], |k| {
            k.tube([-0.020, 0.0, 0.0], [0.020, 0.0, 0.0], 0.015, 6, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(0.0, -0.06, -0.004), 0.012), (Vec3::new(0.0, -0.115, -0.022), 0.015)], 6, cast);
        }));
        k.on(m, |k| k.part(&format!("t{i}"), [0.0, -0.12, -0.024], |k| {
            k.tube([-0.016, 0.0, 0.0], [0.016, 0.0, 0.0], 0.011, 5, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.013), (Vec3::new(0.0, -0.05, -0.022), 0.010), (Vec3::new(0.0, -0.10, -0.062), 0.006), (Vec3::new(0.0, -0.118, -0.095), 0.002)], 5, S::BONE);
        }));
    }
}

/// Where it has got to: its palm, from the middle of the ceiling, which way that is turned, how far its fingers are open (0 round a joint, 1 as wide as they go), and what time it is, for whatever it does by itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reach { pub palm: Vec3, pub yaw: f32, pub open: f32, pub clock: f32, pub idle: f32 }

pub fn reaches(rig: &Rig, p: &mut Pose, q: &Reach) {
    let b = |n: &str| rig.bone(n);
    p.slide(b("box"), Vec3::new(q.palm.x, 0.0, q.palm.z));
    // ---- so much of the spine is out: the bones hang as far from one another as they have to
    let long = (-q.palm.y - 0.30 - 0.17).max(0.12);
    for i in 0..BONES {
        let v = b(&format!("v{i}"));
        let t = (i as f32 + 0.6) / BONES as f32;
        p.slide(v, Vec3::NEG_Y * long * t);
        p.turn(v, Vec3::Y, q.yaw * t + stir(q.clock * 0.6, 40 + i as u64) * 5.0);
    }
    let h = b("hand");
    p.slide(h, Vec3::Y * (q.palm.y + 0.40));
    p.turn(h, Vec3::Y, q.yaw);
    // ---- its fingers are never quite still, and least of all when there is nothing in them
    for i in 0..3 {
        let own = |n: u64, a: f32| stir(q.clock * (0.9 + 0.23 * i as f32), 7 * n + i as u64) * a * q.idle;
        p.turn(b(&format!("f{i}")), Vec3::X, -44.0 * q.open + own(1, 9.0));
        p.turn(b(&format!("m{i}")), Vec3::X, -16.0 * q.open + own(2, 11.0));
        p.turn(b(&format!("t{i}")), Vec3::X, 10.0 - 26.0 * q.open + own(3, 14.0));
    }
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == b("box")) { p.lamp[l] = 0.75 + 0.25 * stir(q.clock * 3.0, 91); }
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let c = n.clock;
    reaches(rig, p, &Reach { palm: Vec3::new(stir(c * 0.13, s) * 0.8, -2.2 + stir(c * 0.21, s ^ 5) * 0.35, stir(c * 0.11, s ^ 9) * 0.8), yaw: stir(c * 0.17, s ^ 3) * 60.0, open: 0.6 + 0.4 * stir(c * 0.3, s ^ 8), clock: c, idle: 1.0 });
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    s.end(60.0);
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever its palm is wanted there it is, from the ceiling to a hand's breadth over the floor, and all of its spine hangs between that and the box.
    #[test]
    fn it_reaches_where_it_is_told() {
        let sp = Spec { variant: 0, house: 0, long: 1.0 };
        let rig = MAKE.rig(&sp);
        for (x, y, z) in [(0.0, -0.95, 0.0), (1.4, -2.75, -0.7), (-2.0, -5.05, 1.9)] {
            let mut p = rig.still();
            reaches(&rig, &mut p, &Reach { palm: Vec3::new(x, y, z), yaw: 30.0, open: 0.4, clock: 7.0, idle: 1.0 });
            let f = rig.solve(&p, &[]);
            let at = |n: &str| Vec3::from(f.bones[rig.bone(n) as usize].translation);
            assert!(at("hand").distance(Vec3::new(x, y, z)) < 1e-3, "{:?}", at("hand"));
            let spine: Vec<f32> = (0..BONES).map(|i| at(&format!("v{i}")).y).collect();
            assert!(spine.windows(2).all(|w| w[1] < w[0] && w[0] - w[1] < 0.41) && spine[0] < -0.28 && spine[BONES - 1] > y + 0.05, "{spine:?}");
        }
    }
}
