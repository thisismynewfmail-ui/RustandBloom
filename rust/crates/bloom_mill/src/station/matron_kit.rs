//! What all those have in common who ride there: a carriage under a rail in the ceiling, a spine that is let out of it and taken in again bone by bone, and at the end of that whoever they are. They do not
//! walk, they open no door, and nothing stands in their way.
//!
//! The origin of a rider is the rail over them; they look (-z) at whoever they are about just now. Where they are on their rail the game says ([`Rides`], in `Now::rides`), and whom they are about: how high
//! that one's face is, and how far off. So a rider goes along with somebody who is being carried past, and what their hands do is done where that somebody really is.

use super::*;
use crate::body::J;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Cord, Join, Rests, Spot, Way};
use crate::score::Ease;
use crate::stuff as S;
use glam::{Affine3A, Quat};

/// Nobody has said whom they are about: then it is somebody who hangs there, so.
pub const FACE: P3 = [0.0, -3.05, -1.02];
/// A face comes no nearer to a face than this, metres.
pub const APART: f32 = 0.78;

/// So far is something of the way, softly.
pub fn s01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Degrees about y and about x for something at `from` that looks along -z to look at `to`.
pub fn towards(from: Vec3, to: Vec3) -> [f32; 2] {
    let v = to - from;
    [(-v.x).atan2(-v.z).to_degrees(), v.y.atan2(Vec3::new(v.x, 0.0, v.z).length().max(1e-3)).to_degrees()]
}

/// The carriage: two pairs of cheeks with four wheels each on the lower flange of the rail (`line.rs` draws the same one), a cradle between them, and the drum the spine comes off. `long`: from the one pair
/// to the other. The parts are called `truck`, `wheel0` .. `wheel7`, `car`, `car.drum`.
pub fn carriage(k: &mut Bench, s: &Spec, long: f32, heavy: f32) -> Id {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let h = heavy;
    let mut n = 0;
    // (what has hold of the rail goes as the rail does)
    let truck = k.bone("truck", [0.0; 3]);
    let ring = |r: f32, y: f32, t: f32| -> Vec<(Vec3, f32)> { (0..=20).map(|i| { let (sn, c) = (i as f32 / 20.0 * std::f32::consts::TAU).sin_cos(); (Vec3::new(sn * r, y, c * r), t) }).collect() };
    k.on(truck, |k| {
        for e in [-1.0f32, 1.0] {
            let z = e * long * 0.5;
            k.both(|k| {
                k.hull([[0.10, -0.24 * h, z - 0.20 * h], [0.15, -0.24 * h, z - 0.20 * h], [0.15, -0.24 * h, z + 0.20 * h], [0.10, -0.24 * h, z + 0.20 * h], [0.10, 0.07, z - 0.14 * h], [0.145, 0.07, z - 0.14 * h], [0.145, 0.07, z + 0.14 * h], [0.10, 0.07, z + 0.14 * h]], S::BLACK_IRON);
                k.bolt([0.15, -0.03, z - 0.09 * h], [1.0, 0.0, 0.0], 0.020, S::STEEL);
                k.bolt([0.15, -0.03, z + 0.09 * h], [1.0, 0.0, 0.0], 0.020, S::STEEL);
            });
            k.cube([0.0, -0.26 * h, z], [0.30, 0.08 * h, 0.36 * h], S::BLACK_IRON);
            for (x, dz) in [(-0.078f32, -0.09f32), (0.078, -0.09), (-0.078, 0.09), (0.078, 0.09)] {
                k.part(&format!("wheel{n}"), [x, 0.008, z + dz * h], |k| { k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.062, 9, S::STEEL); k.beam([0.0, -0.05, 0.0], [0.0, 0.05, 0.0], 0.048, 0.016, S::IRON); });
                n += 1;
            }
            for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.10, -0.27 * h, z), 0.036 * h), (Vec3::new(x * 0.17 * h, -0.31 * h, z - e * 0.10), 0.030 * h), (Vec3::new(x * 0.20 * h, -0.30 * h, e * 0.22 * h), 0.028 * h)], 7, bone); }
        }
        k.gut(&ring(0.30 * h, -0.30 * h, 0.022 * h), 6, S::STEEL);
    });
    // (and under it a ring, on which everything else turns with them: whom they look at the rail does not ask)
    let car = k.bone("car", [0.0; 3]);
    k.on(car, |k| {
        k.gut(&ring(0.30 * h, -0.345 * h, 0.024 * h), 6, S::IRON);
        for x in [-1.0f32, 1.0] { k.beam([x * 0.30 * h, -0.345 * h, 0.0], [x * 0.19 * h, -0.36 * h, 0.0], 0.060 * h, 0.060 * h, S::IRON); }
        k.tube([-0.24 * h, -0.36 * h, 0.0], [0.24 * h, -0.36 * h, 0.0], 0.030, 8, S::STEEL);
        k.part("car.drum", [0.0, -0.36 * h, 0.0], |k| {
            k.lathe([-0.15 * h, 0.0, 0.0], [1.0, 0.0, 0.0], &[[0.17 * h, 0.0], [0.17 * h, 0.03], [0.10 * h, 0.035], [0.10 * h, 0.27 * h], [0.17 * h, 0.275 * h], [0.17 * h, 0.30 * h]], 12, S::IRON);
            for a in 0..3 { k.turned([0.0; 3], [a as f32 * 60.0, 0.0, 0.0], |k| { k.beam([0.152 * h, -0.14 * h, 0.0], [0.152 * h, 0.14 * h, 0.0], 0.026, 0.014, S::STEEL); k.beam([-0.152 * h, -0.14 * h, 0.0], [-0.152 * h, 0.14 * h, 0.0], 0.026, 0.014, S::STEEL); }); }
        });
        k.hose_still(&[[0.21 * h, -0.35 * h, 0.21 * h], [0.32 * h, -0.46 * h, 0.17 * h], [0.17 * h, -0.62 * h, 0.07], [0.05, -0.50 * h, 0.02]], 0.022 * h, S::HOSE);
    });
    car
}
/// A spine between two parts, called `name.0` ..: `n` bones, so wide at the one end and at the other. As much of it as there is room for hangs between the two; the rest is on the drum.
#[allow(clippy::too_many_arguments)]
pub fn backbone(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), n: usize, pitch: f32, thick: [f32; 2], cast: crate::paint::Stuff) {
    let one = super::throat::vertebra(k, cast);
    let links = (0..n).map(|i| {
        let q = k.free_bone(format!("{name}.{i}"));
        let w = thick[0] + (thick[1] - thick[0]) * i as f32 / n as f32;
        k.on(q, |k| {
            k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, pitch * 0.86, w), Quat::from_rotation_y(std::f32::consts::PI), Vec3::ZERO));
            k.tube([0.0, -pitch * 0.56, 0.0], [0.0, pitch * 0.56, 0.0], w * 0.20, 5, S::SINEW_DARK);
            if i % 3 == 1 { k.tube([w * 0.30, -pitch * 0.56, w * 0.26], [w * 0.30, pitch * 0.56, w * 0.26], w * 0.075, 4, S::STEEL); }
        });
        q
    }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long: pitch * n as f32, stiff: 3.0, hang: 0.0, chain: false, live: 0.0 }));
}
/// The carriage goes: its wheels turn as far as it has run, and its spine is as long as it has to be.
pub fn runs(rig: &Rig, p: &mut Pose, n: &Now, cord: &str) {
    let r = n.rides.unwrap_or_default();
    for i in 0..8 { if let Some(b) = rig.has(&format!("wheel{i}")) { p.turn(b, Vec3::X, -(r.run / 0.062).to_degrees().rem_euclid(360.0)); } }
    // (it trembles while it goes, and stands with a small jerk)
    let go = (r.speed.abs() * 1.6).min(1.0);
    for b in ["truck", "car"] { p.slide(rig.bone(b), Vec3::new(0.0, 0.003 * go * stir(n.clock * 23.0, 3), 0.0)); }
    p.turn(rig.bone("truck"), Vec3::X, 0.5 * go * stir(n.clock * 17.0, 4));
    p.turn(rig.bone("truck"), Vec3::Y, r.along);
    if let Some(c) = has_cord(rig, cord) { p.cords[c].long = Some(0.0); }
}
/// The cord whose links are called so.
pub fn has_cord(rig: &Rig, name: &str) -> Option<usize> {
    let first = rig.has(&format!("{name}.0"))?;
    rig.joins.iter().position(|j| matches!(j, Join::Cord(c) if c.links.first() == Some(&first)))
}
/// The face of whoever they are about, in their own room; and is there anybody?
pub fn whom(n: &Now) -> (Vec3, bool) {
    match n.rides.and_then(|r| r.whom) { Some(w) => (w, true), None => (FACE.into(), false) }
}

/// Where the face is that a job is about, in the room of whoever rides: as the game says it; and where nobody has said it (or somebody only says where they stand who look on), before them.
pub fn face_of(j: &Job) -> Vec3 {
    if (-5.4..-1.4).contains(&j.at.y) && j.at.with_y(0.0).length() < 3.8 { j.at } else { FACE.into() }
}
/// A hand that lies here when they have let themselves down, and there when they are drawn up: `u` of the way from the one to the other. What it lies on, where on that, and which way it points.
#[allow(clippy::too_many_arguments)]
pub fn hand_goes(rig: &Rig, p: &mut Pose, arm: &str, (on, at, way): (Id, P3, P3), (on2, at2, way2): (Id, P3, P3), u: f32, roll: f32, open: f32, c: f32, seed: u64) {
    hand_lies(rig, p, arm, on, at, way, roll, open, c, seed);
    if let Some(r) = p.reach[rig.arm(arm)].as_mut().filter(|_| u > 0.0) {
        r.to = Spot::On(on2, Vec3::from(at2) + Vec3::new(stir(c * 0.41, seed), stir(c * 0.37, seed ^ 3), stir(c * 0.33, seed ^ 5)) * 0.010);
        r.mix = u;
        r.way = (r.way.0, Way::With(on2, Vec3::from(way2).normalize_or(Vec3::NEG_Y)), u);
        r.roll = roll * (1.0 - u);
    }
}
/// Somebody hangs before them as they hang in a frame, their face at `face`: for trying a rider out. In the game they hang where they hang, and the hands go by that.
pub fn hangs_there(s: &mut Score, j: &Job, face: Vec3) {
    // (from the bottom of the spine up to between the eyes, for whoever is 1.65 m tall)
    let up = 0.68 * j.tall.max(1.0) / 1.65;
    let seat = face + Vec3::new(0.0, -up, -0.19);
    let half = Quat::from_rotation_y(std::f32::consts::PI);
    s.seat(0, 0.0, 0.0, Spot::At(seat), half, Ease::Line);
    let q = |x: f32, y: f32, z: f32| Spot::At(face + Vec3::new(x, y, z - 0.19));
    // (they look at the rider: their left is on its right)
    s.pin(0, J::WristL, 0.0, 0.0, q(0.38, 0.06, 0.05), 1.0, Ease::Line);
    s.pin(0, J::WristR, 0.0, 0.0, q(-0.38, 0.06, 0.05), 1.0, Ease::Line);
    s.pin(0, J::AnkleL, 0.0, 0.0, q(0.064, -1.36, -0.12), 0.7, Ease::Line);
    s.pin(0, J::AnkleR, 0.0, 0.0, q(-0.064, -1.36, -0.12), 0.7, Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight * 0.5);
}
/// A part that lies in somebody's hand, or on something, from the beginning.
pub fn lies(p: &mut Pose, b: Id, at: Spot, turn: Quat) {
    let r = Rests { from: (at, turn), to: (at, turn), mix: 1.0, arc: Vec3::ZERO, grow: 1.0 };
    p.rides.retain(|q| q.0 != b);
    p.rides.push((b, r));
}
/// A line of zinc tags along something: so many of them, each a part of its own (`name.0` ..), with a number punched into it.
pub fn tags(k: &mut Bench, name: &str, n: usize, at: impl Fn(usize) -> (P3, f32), size: f32, black: bool) {
    for i in 0..n {
        let (p, deg) = at(i);
        k.part_r(&format!("{name}.{i}"), p, [0.0, deg, 0.0], |k| {
            k.tube([0.0, 0.0, 0.0], [0.0, -size * 0.55, 0.0], 0.0035, 4, S::STEEL);
            k.cube([0.0, -size * 1.05, 0.0], [size * 0.78, size, 0.006], if black { S::PLATE_DARK } else { S::STEEL.lit(0.8) }).draw(F::Front, |t, d| { let _ = d.f(); let c = [40, 36, 34, 255]; for x in 0..t.w.min(3) { t.put(x + (t.w - t.w.min(3)) / 2, t.h / 2, c); } });
        });
    }
}
/// They hang, and what goes by moves them: the i-th of them, about x and about z, degrees.
pub fn tag_sways(rig: &Rig, p: &mut Pose, name: &str, n: usize, c: f32, stirred: f32) {
    for i in 0..n {
        let Some(b) = rig.has(&format!("{name}.{i}")) else { return };
        let s = i as u64 * 13 + 5;
        p.turn(b, Vec3::X, (3.0 + 16.0 * stirred) * stir(c * 1.7, s));
        p.turn(b, Vec3::Z, (2.0 + 12.0 * stirred) * stir(c * 1.4, s ^ 7));
    }
}
/// A thin arm as those have it who ride: what it is made of in the one house and in the other.
pub fn look(house: u8, clinic: bool) -> crate::arm::Make {
    match (house, clinic) { (1, _) => crate::arm::Make::Insect, (_, true) => crate::arm::Make::Clinic, _ => crate::arm::Make::Bone }
}
/// A hand that has nothing to do lies there, and is never quite still.
#[allow(clippy::too_many_arguments)]
pub fn hand_lies(rig: &Rig, p: &mut Pose, arm: &str, on: Id, at: P3, way: P3, roll: f32, open: f32, c: f32, seed: u64) {
    let i = rig.arm(arm);
    let q = Vec3::from(at) + Vec3::new(stir(c * 0.41, seed), stir(c * 0.37, seed ^ 3), stir(c * 0.33, seed ^ 5)) * 0.016;
    let spot = Spot::On(on, q);
    let w = Way::With(on, Vec3::from(way).normalize_or(Vec3::NEG_Y));
    p.reach[i] = Some(crate::rig::Reach { from: spot, to: spot, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: roll + 4.0 * stir(c * 0.29, seed ^ 9), open: (open + 0.10 * stir(c * 0.5, seed ^ 11)).clamp(0.0, 1.0), shake: Vec3::ZERO });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lowest that anything of one of them is, as they hang or travel: every solid of theirs, by the corners of the box round it.
    fn lowest(m: &Make, house: u8, clock: f32, r: Rides) -> f32 {
        let sp = Spec { house, long: 1.0, ..Default::default() };
        let rig = m.bones(&sp);
        let mut p = rig.still();
        (m.habit)(&rig, &sp, &mut p, &Now { clock, beat: clock as f64 / 1.165, rides: Some(r), ..Default::default() });
        let f = rig.solve(&p, &[]);
        let mut low = (0.0f32, String::new());
        for l in &rig.lumps {
            let x = f.bones[l.bone as usize];
            for i in 0..8 { let q = x.transform_point3(Vec3::new(if i & 1 == 0 { l.lo.x } else { l.hi.x }, if i & 2 == 0 { l.lo.y } else { l.hi.y }, if i & 4 == 0 { l.lo.z } else { l.hi.z })).y; if q < low.0 { low = (q, rig.bones[l.bone as usize].name.clone()); } }
        }
        println!("{} {house} at {clock}: {:.2} ({})", m.id, low.0, low.1);
        low.0
    }
    /// Under the ceiling of a great house much else goes by. Whoever rides draws themselves up before they set out, and then nothing of them hangs lower than somebody's arm is long, twice; and when they are there they reach whoever hangs
    /// there.
    #[test]
    fn drawn_up_they_hang_over_nobodys_head() {
        for house in [0u8, 1] {
            for clock in [2.0f32, 11.0, 47.0] {
                let far = Rides { speed: 0.95, run: 12.0, down: 0.0, whom: Some(Vec3::new(0.3, -3.1, -9.0)), along: 0.0 };
                assert!(lowest(&super::super::matron::MAKE, house, clock, far) > -1.80);
                assert!(lowest(&super::super::tailor::MAKE, house, clock, far) > -1.75);
                assert!(lowest(&super::super::tuner::MAKE, house, clock, far) > -1.85);
                let there = Rides { down: 1.0, whom: Some(Vec3::new(0.0, -3.1, -1.0)), ..Default::default() };
                assert!(lowest(&super::super::matron::MAKE, house, clock, there) < -3.4 && lowest(&super::super::tailor::MAKE, house, clock, there) < -3.4);
            }
        }
    }
    /// Whoever they look at, their truck stays on the rail as the rail lies.
    #[test]
    fn the_truck_goes_as_the_rail_does() {
        for m in [&super::super::matron::MAKE, &super::super::tailor::MAKE] {
            let sp = Spec::default();
            let rig = m.bones(&sp);
            for along in [0.0f32, 35.0, -90.0] {
                let mut p = rig.still();
                (m.habit)(&rig, &sp, &mut p, &Now { clock: 5.0, rides: Some(Rides { down: 1.0, along, ..Default::default() }), ..Default::default() });
                let f = rig.solve(&p, &[]);
                let z = f.bones[rig.bone("truck") as usize].transform_vector3(Vec3::Z);
                let want = Vec3::new(along.to_radians().sin(), 0.0, along.to_radians().cos());
                assert!(z.dot(want) > 0.999, "{} {along}: {z:?}", m.id);
            }
        }
    }
}
