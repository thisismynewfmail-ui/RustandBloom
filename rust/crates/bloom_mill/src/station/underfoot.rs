//! Underfoot. Flat as a tray, on wheels, on two rails under the plate of a gallery; two ears that lie close to it, like the fins of a ray; and twelve fingers as long as the floor is thick, that come up through
//! slits in it. It goes a step behind whoever walks up there, and taps their own steps back at them from below. Whoever stands still too long feels a finger at the sole of the shoe. Whoever is loose is held
//! by the heel, until somebody comes. There is nobody in it, it has no eyes, and nothing under a floor ever has. It wants somebody who stays.
//!
//! Its origin is the plate one walks on, over the middle of it; it looks (-z) the way it goes. `Spec::long`: how thick the floor is (nought: a metre). What it is about is said in every picture ([`Under`]);
//! what it does with somebody's steps, [`after_them`] says, out of where those were and how long ago.

use super::*;
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::rig::Spot;
use crate::score::Ease;
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "underfoot",
    name: "Underfoot",
    sort: Sort::Carrier,
    room: [1.4, 2.2, 1.4],
    options: &[
        Choice { id: "taps", name: "Tap their steps", about: "One step behind, from below.", takes: takes::NOTHING },
        Choice { id: "feels", name: "Feel the shoe", about: "They have stood still for too long.", takes: takes::NOTHING },
        Choice { id: "holds", name: "Hold the heel", about: "Until somebody comes for them.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [-0.7, 40.0, -16.0, 4.2],
};

pub const FINGERS: usize = 12;
/// So far apart are the slits, across and along. Whoever puts it somewhere puts it on whole numbers of these: then it goes, and the slits stay where they are.
pub const APART: [f32; 2] = [0.27, 0.25];
/// Where a finger comes up: six pairs, a hand's length apart.
pub fn slit(i: usize) -> [f32; 2] {
    [if i % 2 == 0 { -0.5 } else { 0.5 } * APART[0], (-2.5 + (i / 2) as f32) * APART[1]]
}
/// So long is what comes up: two joints and a nail.
const REACH: f32 = 0.30;
fn thick(s: &Spec) -> f32 {
    if s.long > 0.05 { s.long } else { 1.0 }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let deep = thick(s);
    // ------------------------------------------------------------------ the tray, under the floor: a spine, ribs to either side, and hide between them
    let body = k.part("body", [0.0, -deep - 0.115, 0.0], |k| {
        k.hull([[-0.36, -0.035, -0.86], [0.36, -0.035, -0.86], [0.44, -0.035, 0.80], [-0.44, -0.035, 0.80], [-0.32, 0.030, -0.80], [0.32, 0.030, -0.80], [0.40, 0.030, 0.74], [-0.40, 0.030, 0.74]], S::PLATE_DARK).clad(F::Under, if black { S::HOSE } else { S::HIDE }).band(F::Sides, 0.0, 0.02, S::HAZARD);
        k.spine(&[[0.0, -0.055, -0.80], [0.0, -0.070, -0.20], [0.0, -0.066, 0.40], [0.0, -0.045, 0.86], [0.03, -0.040, 1.14], [0.10, -0.045, 1.36]], [0.0, -1.0, 0.0], 0.085, 0.030, bone);
        for i in 0..9 {
            let z = -0.70 + 0.18 * i as f32;
            let w = 0.50 - 0.16 * ((z + 0.05) / 0.95).powi(2);
            k.both(|k| { k.gut(&[(Vec3::new(0.03, -0.062, z), 0.017), (Vec3::new(w * 0.6, -0.074, z + 0.03), 0.016), (Vec3::new(w, -0.030, z + 0.08), 0.012), (Vec3::new(w + 0.035, 0.035, z + 0.11), 0.006)], 5, bone); });
        }
        for (x, z) in [(-0.47f32, -0.55f32), (0.47, -0.55), (-0.47, 0.05), (0.47, 0.05), (-0.47, 0.62), (0.47, 0.62)] { k.beam([x * 0.75, 0.010, z], [x, 0.010, z], 0.03, 0.03, S::IRON); }
        k.hose_still(&[[0.13, -0.05, 0.66], [0.24, -0.10, 0.30], [0.16, -0.10, -0.20], [0.22, -0.06, -0.62]], 0.018, S::HOSE);
        // what it beats: a felt hammer in a cage, by which one hears it from two floors down
        k.lathe([-0.20, -0.060, 0.42], [0.0, -1.0, 0.0], &[[0.085, 0.0], [0.090, 0.018], [0.060, 0.030]], 11, bright);
    });
    for (i, (x, z)) in [(-0.50f32, -0.55f32), (0.50, -0.55), (-0.50, 0.05), (0.50, 0.05), (-0.50, 0.62), (0.50, 0.62)].into_iter().enumerate() { k.on(body, |k| k.part(&format!("wheel{i}"), [x, 0.010, z], |k| { k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.055, 9, S::STEEL); k.beam([0.0, -0.044, 0.0], [0.0, 0.044, 0.0], 0.046, 0.014, S::IRON); })); }
    // the ears: flat, wide, pressed against the floor; they lift a little, first the one and then the other
    k.both_named(body, black, bright);
    k.on(body, |k| k.part("glow", [0.0, -0.075, -0.90], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.020, 0.0], [0.026, 0.01], [0.018, 0.022]], 7, S::LAMP_RED); k.lamp([0.0, -0.02, -0.05], [1.0, 0.16, 0.08], 1.4); }));
    // the two rails that it goes on, as far as one sees them past it
    for x in [-0.50f32, 0.50] { k.beam([x, -deep - 0.170, -0.86], [x, -deep - 0.170, 0.92], 0.030, 0.024, S::STEEL); }
    // ------------------------------------------------------------------ twelve fingers: a rod through the floor, and on it two joints of bone and a cap of steel
    for i in 0..FINGERS {
        let [x, z] = slit(i);
        // (the slit, as one sees it from above: a rim of bright iron, let into the plate. It is only there while something is coming out of it)
        k.part(&format!("slit.{i}"), [x, 0.0, z], |k| { k.cube([0.0, 0.0015, 0.0], [0.078, 0.003, 0.170], S::BLACK_IRON.lit(0.8)).inlay(F::Top, 0.009, S::BLACK_IRON.lit(0.12)); });
        let r = k.part(&format!("rod.{i}"), [x, -0.02, z], |k| {
            k.tube([0.0, -deep - 0.06, 0.0], [0.0, 0.0, 0.0], 0.014, 6, S::STEEL);
            k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.021, 8, S::IRON);
        });
        let a = k.on(r, |k| k.part(&format!("f.{i}"), [0.0; 3], |k| { k.gut(&[(Vec3::ZERO, 0.0215), (Vec3::new(0.0, 0.07, 0.006), 0.0160), (Vec3::new(0.0, 0.135, 0.0), 0.0200)], 7, if i == 5 && s.variant != 0 { S::BRASS } else { bone }); k.gut(&[(Vec3::new(0.0, 0.01, 0.014), 0.004), (Vec3::new(0.0, 0.075, 0.020), 0.005), (Vec3::new(0.0, 0.13, 0.013), 0.003)], 4, if black { S::SINEW_DARK } else { S::SINEW }); }));
        k.on(a, |k| k.part(&format!("n.{i}"), [0.0, 0.140, 0.0], |k| {
            k.tube([-0.021, 0.0, 0.0], [0.021, 0.0, 0.0], 0.0200, 8, S::IRON);
            k.gut(&[(Vec3::ZERO, 0.0175), (Vec3::new(0.0, 0.055, 0.004), 0.0140), (Vec3::new(0.0, 0.100, -0.002), 0.0160)], 7, bone);
            k.lathe([0.0, 0.098, -0.002], [0.0, 1.0, -0.15], &[[0.0180, 0.0], [0.0180, 0.012], [0.0085, 0.020]], 8, S::STEEL);
        }));
    }
}
impl Bench {
    /// Its two ears, one on either side, each a part of its own.
    fn both_named(&mut self, body: crate::kit::Id, black: bool, bright: crate::paint::Stuff) {
        for (n, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] {
            self.on(body, |k| k.part_r(n, [x * 0.26, -0.030, -0.72], [0.0, x * 26.0, 0.0], |k| {
                let ring = |a: f32, b: f32, y: f32, z: f32| -> Vec<Vec3> { (0..16).map(|i| { let (sn, c) = (i as f32 / 16.0 * TAU).sin_cos(); Vec3::new(sn * a + x * 0.10, y, -c * b + z) }).collect() };
                k.skin(&[ring(0.045, 0.045, -0.040, 0.0), ring(0.115, 0.165, -0.050, -0.16), ring(0.205, 0.270, -0.020, -0.24), ring(0.215, 0.285, 0.012, -0.25)], [true, false], if black { S::BLACK_IRON.lit(0.6) } else { bright });
                k.skin(&[ring(0.205, 0.275, 0.012, -0.25), ring(0.105, 0.150, -0.030, -0.16), ring(0.030, 0.030, -0.034, -0.02)], [false, true], if black { S::ENAMEL_RED } else { S::HIDE });
            }));
        }
    }
}

/// What it is about just now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Under {
    /// how far each finger is up, 0 gone .. 1 as far as it goes, and how far it is bent forward (towards -z) and to its left, degrees
    pub up: [f32; FINGERS],
    pub bent: [[f32; 2]; FINGERS],
    /// how it listens: the one ear, the other
    pub ears: [f32; 2],
    /// how far it has rolled; what time it is
    pub run: f32,
    pub clock: f32,
}
impl Default for Under {
    fn default() -> Under {
        Under { up: [0.0; FINGERS], bent: [[0.0; 2]; FINGERS], ears: [0.0; 2], run: 0.0, clock: 0.0 }
    }
}
/// One of their steps, as it hears it: where the sole was, in its own room, and how long ago, seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trod {
    pub at: Vec3,
    pub ago: f32,
}
/// How long after a step its answer comes: a little less than one takes for the next.
pub const LATE: f32 = 0.42;
fn s01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// What it does with somebody's steps. `still`: for how long they have stood there, seconds; and where the soles are then. `holds`: how far it has them by the heel, 0 .. 1.
pub fn after_them(trod: &[Trod], still: Option<(f32, [Vec3; 2])>, holds: f32, clock: f32) -> Under {
    let mut q = Under { clock, ..Default::default() };
    let near = |p: Vec3, but: Option<usize>| (0..FINGERS).filter(|i| Some(*i) != but).map(|i| { let s = slit(i); ((s[0] - p.x).hypot(s[1] - p.z), i) }).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < 0.34).map(|n| n.1);
    // ---- where a foot was a moment ago something knocks from below: two fingers, the one a hair after the other
    for t in trod {
        let u = t.ago - LATE;
        if !(-0.10..0.62).contains(&u) { continue; }
        let Some(i) = near(t.at, None) else { continue };
        let j = near(t.at, Some(i));
        for (k, i, high) in [(0, Some(i), 0.46f32), (1, j, 0.36)] {
            let Some(i) = i else { continue };
            let v = u - 0.055 * k as f32;
            // (it comes up, bends, and the nail falls on the plate on the moment itself; and it is gone)
            let up = high * s01((v + 0.10) / 0.09) * (1.0 - s01((v - 0.24) / 0.30));
            q.up[i] = q.up[i].max(up);
            q.bent[i] = [if v < 0.0 { -12.0 } else { 74.0 * (1.0 - s01((v - 0.05) / 0.25)) }, 0.0];
        }
        q.ears[(t.at.x > 0.0) as usize] = q.ears[(t.at.x > 0.0) as usize].max(1.0 - s01(u.abs() / 0.5));
    }
    // ---- they stand. After a while one finger comes up beside the sole, and goes along its edge
    if let Some((long, soles)) = still {
        for (n, sole) in soles.into_iter().enumerate() {
            let from = 6.0 + 2.5 * n as f32;
            if long < from { continue; }
            let Some(i) = near(sole + Vec3::new(0.0, 0.0, 0.10), None) else { continue };
            let u = long - from;
            let s = slit(i);
            let side = (sole.x - s[0]).clamp(-0.1, 0.1) / 0.1;
            q.up[i] = q.up[i].max(0.52 * s01(u / 2.2));
            q.bent[i] = [22.0 * stir(clock * 0.5, 7 + n as u64) + 14.0, -side * 34.0 * s01((u - 1.8) / 1.0) + 7.0 * stir(clock * 0.8, 17 + n as u64)];
        }
        for (n, e) in q.ears.iter_mut().enumerate() { *e = e.max(s01((long - 2.0 - n as f32) / 1.5)); }
        // ---- and by the heel: three of them, from behind and from both sides
        if holds > 0.0 {
            let heel = soles[0] + Vec3::new(0.0, 0.0, 0.12);
            let mut v: Vec<(f32, usize)> = (0..FINGERS).map(|i| { let s = slit(i); ((s[0] - heel.x).hypot(s[1] - heel.z), i) }).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (n, (far, i)) in v.into_iter().take(4).enumerate() {
                if far > 0.40 { continue; }
                let s = slit(i);
                let k = s01((holds * 4.0 - 0.6 * n as f32) / 1.4);
                let to = Vec3::new(heel.x - s[0], 0.0, heel.z - s[1]).normalize_or(Vec3::NEG_Z);
                q.up[i] = q.up[i].max(0.86 * k);
                q.bent[i] = [-to.z * 58.0 * k, to.x * 58.0 * k];
            }
        }
    }
    q
}
/// It lies so.
pub fn lies(rig: &Rig, p: &mut Pose, q: &Under) {
    let c = q.clock;
    p.slide(rig.bone("body"), Vec3::new(0.0, 0.004 * stir(c * 0.7, 3), 0.0));
    for i in 0..6 { p.turn(rig.bone(&format!("wheel{i}")), Vec3::X, -(q.run / 0.055).to_degrees().rem_euclid(360.0)); }
    for (n, e) in ["ear.l", "ear.r"].into_iter().zip(q.ears) { let b = rig.bone(n); p.turn(b, Vec3::X, -9.0 * e + 2.0 * stir(c * 0.6, 21)); p.turn(b, Vec3::Y, 7.0 * stir(c * 0.4, 22) * (1.0 - e)); p.slide(b, Vec3::Y * 0.016 * e); }
    for i in 0..FINGERS {
        let (r, f, n) = (rig.bone(&format!("rod.{i}")), rig.bone(&format!("f.{i}")), rig.bone(&format!("n.{i}")));
        let up = q.up[i].clamp(0.0, 1.0);
        p.grow[rig.bone(&format!("slit.{i}")) as usize] = Vec3::new(s01(up / 0.06).max(GONE), 1.0, if up > 0.0 { 1.0 } else { GONE });
        // (when it is down the nail is a finger's breadth under the plate; and the whole of it goes into the floor)
        p.slide(r, Vec3::Y * (-(REACH - 0.012) + REACH * up));
        let k = s01(up / 0.35);
        let [x, z] = q.bent[i];
        for (b, much) in [(f, 0.42f32), (n, 0.72)] { p.turn[b as usize] = Quat::from_rotation_x((-x * much * k).to_radians()) * Quat::from_rotation_z((-z * much * k).to_radians()); }
    }
    if let Some(l) = p.lamp.first_mut() { *l *= 0.5 + 0.5 * q.ears[0].max(q.ears[1]); }
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    // (for whoever tries it out: somebody walks on the spot over it, or stands there, or is held. `state`: 0, .4, .8)
    let c = n.t.unwrap_or(n.clock);
    let sole = |i: i32| Vec3::new(if i % 2 == 0 { -0.10 } else { 0.10 }, 0.0, 0.12);
    let q = if n.state < 0.2 {
        let trod: Vec<Trod> = (0..4).map(|k| { let i = (c / 0.55).floor() as i32 - k; Trod { at: sole(i) + Vec3::Z * (0.25 * ((i.rem_euclid(5)) as f32 - 2.0)), ago: c - i as f32 * 0.55 } }).collect();
        after_them(&trod, None, 0.0, n.clock)
    } else {
        after_them(&[], Some((c + 4.0, [sole(0), sole(1) - Vec3::Z * 0.08])), if n.state > 0.6 { s01((c - 2.0) / 1.2) } else { 0.0 }, n.clock)
    };
    lies(rig, p, &Under { run: n.run * 0.6, ..q });
}
/// Somebody stands on the plate over it: for trying it out.
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let up = 0.77 * j.tall.max(1.0) / 1.65;
    s.seat(0, 0.0, 0.0, Spot::at([0.0, up, 0.05]), Quat::IDENTITY, Ease::Line);
    for (j, x) in [(crate::body::J::AnkleL, -0.10f32), (crate::body::J::AnkleR, 0.10)] { s.pin(0, j, 0.0, 0.0, Spot::at([x, 0.08, 0.08]), 1.0, Ease::Line); }
    s.end(12.0);
    s.done()
}
/// So thin a thing one lays on somebody's sole: the shape of a finger's end, for whoever wants to know what is up just now.
pub fn tips(rig: &Rig, f: &crate::rig::Frame) -> Vec<P3> {
    (0..FINGERS).map(|i| f.bones[rig.bone(&format!("n.{i}")) as usize].transform_point3(Vec3::new(0.0, 0.118, -0.004)).into()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stands(q: &Under) -> Vec<Vec3> {
        let rig = MAKE.bones(&Spec::default());
        let mut p = rig.still();
        lies(&rig, &mut p, q);
        let f = rig.solve(&p, &[]);
        tips(&rig, &f).into_iter().map(Vec3::from).collect()
    }
    /// Nobody walks there: then there is nothing to be seen of it, but slits.
    #[test]
    fn with_nobody_there_no_finger_is_up() {
        for y in stands(&Under::default()).into_iter().map(|p| p.y) { assert!((-0.03..=0.0).contains(&y), "{y}"); }
    }
    /// A step is answered where it was, a moment after it, and then it is quiet again; and nothing comes up under a foot that is still there.
    #[test]
    fn a_step_is_answered_from_below_where_it_was() {
        let at = Vec3::new(0.12, 0.0, 0.10);
        let up = |ago: f32| stands(&after_them(&[Trod { at, ago }], None, 0.0, 3.0)).into_iter().filter(|p| p.y > 0.02).collect::<Vec<_>>();
        assert!(up(0.10).is_empty() && up(1.6).is_empty());
        let v = up(LATE + 0.03);
        assert!(!v.is_empty() && v.iter().all(|p| (p.x - at.x).hypot(p.z - at.z) < 0.45), "{v:?}");
    }
    /// It never comes higher than an ankle, whatever it is about: it has shoes, and wants nothing else.
    #[test]
    fn it_never_comes_higher_than_a_shoe() {
        for i in 0..400 {
            let c = i as f32 * 0.07;
            let q = after_them(&[Trod { at: Vec3::new(-0.1, 0.0, 0.3), ago: c % 1.2 }], Some((c, [Vec3::new(-0.1, 0.0, 0.1), Vec3::new(0.1, 0.0, 0.05)])), s01((c - 14.0) / 2.0), c);
            for p in stands(&q) { assert!(p.y < 0.27, "{p:?} at {c}"); }
        }
    }
}
