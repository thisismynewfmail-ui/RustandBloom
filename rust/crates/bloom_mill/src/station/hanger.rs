//! A suspension frame: what whoever is whole hangs in, from the moment they leave the floor to the moment something else has hold of them. It runs on
//! the rail over their heads. Its origin is the rail; it looks the way it goes.

use super::*;
use crate::body::J;
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::rig::Spot;
use crate::score::{Dof, Ease};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "hanger",
    name: "a frame on the line",
    sort: Sort::Carrier,
    room: [1.5, 1.2, 0.4],
    options: &[
        Choice { id: "hang", name: "Hang", about: "Under the arms, wrists up.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "empty", name: "Empty", about: "Nobody in it.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [-1.4, 32.0, 4.0, 4.4],
};
/// From the rail down to where the bottom of their spine is.
pub const SEAT: f32 = 1.86;
/// So far to either side of the middle their ankles are held.
pub const ANKLE: f32 = 0.064;

fn build(k: &mut Bench, s: &Spec) {
    frame(k, s, "");
}
/// The frame itself, its rail at the origin, looking to -z. A station that takes whole people has one of its own (`dock.rs`), with other names.
pub fn frame(k: &mut Bench, s: &Spec, pre: &str) {
    let cast = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    // ---- on the rail: a trolley, four wheels, a dog that the chain takes hold of
    k.cube([0.0, -0.16, 0.0], [0.10, 0.24, 0.42], S::IRON).panel(F::Sides, 0.03);
    k.both(|k| {
        k.cube([0.10, -0.06, 0.0], [0.03, 0.26, 0.36], S::IRON);
        k.cube([0.075, -0.17, 0.0], [0.06, 0.05, 0.30], S::IRON);
    });
    for (i, (x, z)) in [(-0.075, -0.12), (0.075, -0.12), (-0.075, 0.12), (0.075, 0.12)].into_iter().enumerate() {
        k.part(&format!("{pre}wheel{i}"), [x, 0.015, z], |k| { k.tube([-0.018, 0.0, 0.0], [0.018, 0.0, 0.0], 0.055, 8, S::STEEL); k.tube([-0.03, 0.0, 0.0], [0.03, 0.0, 0.0], 0.018, 5, S::IRON); });
    }
    k.tube([0.0, -0.36, 0.0], [0.0, -0.24, 0.0], 0.055, 8, S::STEEL);
    // ---- all the rest swings
    let swing = k.bone(&format!("{pre}swing"), [0.0, -0.32, 0.0]);
    k.on(swing, |k| {
        k.lathe([0.0, 0.04, 0.0], [0.0, -1.0, 0.0], &[[0.035, 0.0], [0.075, 0.05], [0.075, 0.12], [0.04, 0.17]], 8, S::IRON);
        // a collar bone, and a spine that hangs from it
        k.gut(&[(Vec3::new(-0.52, -0.22, 0.02), 0.030), (Vec3::new(-0.40, -0.19, 0.04), 0.045), (Vec3::new(-0.16, -0.14, 0.06), 0.052), (Vec3::new(0.0, -0.13, 0.06), 0.064), (Vec3::new(0.16, -0.14, 0.06), 0.052), (Vec3::new(0.40, -0.19, 0.04), 0.045), (Vec3::new(0.52, -0.22, 0.02), 0.030)], 7, cast);
        k.tendons([0.0, 0.0, 0.03], [-0.40, -0.18, 0.04], [0.40, -0.18, 0.04], 4, 0.014, S::SINEW_DARK);
        k.spine(&[[0.0, -0.16, 0.10], [0.0, -0.62, 0.21], [0.0, -1.10, 0.20], [0.0, -1.54, 0.17]], [0.0, 0.0, 1.0], 0.135, 0.095, cast);
        k.hose_still(&[[0.07, -0.18, 0.12], [0.13, -0.60, 0.28], [0.09, -1.10, 0.27], [0.05, -1.42, 0.20]], 0.022, S::HOSE);
        // where the hips are held
        k.ribs([0.0, -1.44, 0.15], [0.0, -1.56, 0.15], [0.0, 0.0, 1.0], 2, 0.42, 0.30, 0.022, S::STEEL);
        // under the arms: two padded hooks
        k.both(|k| {
            k.gut(&[(Vec3::new(0.22, -0.16, 0.06), 0.028), (Vec3::new(0.27, -0.36, 0.13), 0.026), (Vec3::new(0.26, -0.58, 0.08), 0.030), (Vec3::new(0.24, -0.62, -0.06), 0.034), (Vec3::new(0.24, -0.56, -0.15), 0.022)], 6, S::IRON);
            k.tube([0.24, -0.62, -0.07], [0.255, -0.60, 0.07], 0.046, 7, S::RUBBER);
        });
        k.cube([0.0, -0.30, 0.17], [0.16, 0.10, 0.02], S::ENAMEL).draw(F::Back, |t, d| { let n = d.int(1000, 9999); t.write(1, 0, &n.to_string()[..1], 1, [30, 26, 24, 255]); });
        // the wrists: cuffs on short chains from the ends of the collar bone
        k.socket(&format!("{pre}seat"), [0.0, -(SEAT - 0.32), 0.0], [0.0, 1.0, 0.0]);
    });
    for (n, x) in [("cuff.l", -0.38f32), ("cuff.r", 0.38)] {
        let n = &format!("{pre}{n}");
        let c = k.on(swing, |k| k.part(n, [x, -0.80, -0.06], |k| {
            k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.066, 0.025], [0.066, 0.085], [0.054, 0.10]], 8, S::IRON);
            k.tube([-0.075, 0.0, 0.0], [0.075, 0.0, 0.0], 0.016, 5, S::STEEL);
        }));
        k.chain(&format!("{n}.chain"), (swing, [x * 1.25, -0.22, 0.02]), (c, [0.0, 0.05, 0.0]), 0.56, 0.020, S::STEEL);
    }
    // (ankles together, as one ties up whatever is to be carried)
    for (n, x) in [("loop.l", -ANKLE), ("loop.r", ANKLE)] {
        let n = &format!("{pre}{n}");
        let c = k.on(swing, |k| k.part(n, [x, -2.12, 0.10], |k| { k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.054, 0.0], [0.063, 0.02], [0.063, 0.06], [0.054, 0.08]], 8, S::HIDE); }));
        k.chain(&format!("{n}.chain"), (swing, [x * 1.5, -1.52, 0.16]), (c, [0.0, 0.02, 0.0]), 0.62, 0.016, S::IRON);
    }
    // the number it goes by, and a lamp that says somebody is in it
    k.on(swing, |k| { k.cube([0.30, -0.10, 0.05], [0.05, 0.05, 0.05], S::IRON); k.cube([0.30, -0.14, 0.05], [0.035, 0.035, 0.035], S::LAMP_RED); k.lamp([0.30, -0.16, 0.05], [1.0, 0.15, 0.08], 1.2); });
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    lives(rig, "", p, n);
}
/// What a frame does by itself, whoever's it is.
pub fn lives(rig: &Rig, pre: &str, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let named = |x: &str| rig.bone(&format!("{pre}{x}"));
    let w = named("swing");
    // it swings as whoever is in it moves, and as the rail jolts it
    p.turn(w, Vec3::X, n.lean[0] + stir(n.clock * 0.33, s) * 1.6);
    p.turn(w, Vec3::Z, n.lean[1] + stir(n.clock * 0.27, s ^ 5) * 1.9);
    p.turn(w, Vec3::Y, stir(n.clock * 0.11, s ^ 9) * 7.0);
    for i in 0..4 { p.turn(named(["wheel0", "wheel1", "wheel2", "wheel3"][i]), Vec3::X, -(n.run / 0.055).to_degrees().rem_euclid(360.0)); }
    for (i, c) in ["cuff.l", "cuff.r", "loop.l", "loop.r"].into_iter().enumerate() {
        let b = named(c);
        p.turn(b, Vec3::X, stir(n.clock * 0.9, s ^ (20 + i as u64)) * 7.0);
        p.turn(b, Vec3::Z, stir(n.clock * 0.8, s ^ (30 + i as u64)) * 7.0);
    }
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == w) { p.lamp[l] = if n.awake > 0.1 { 0.55 + 0.45 * ((n.clock * 1.3 + (s % 7) as f32).sin() > 0.0) as u8 as f32 } else { 0.1 }; }
}

/// It holds them for as long as it is asked: this goes round every so many seconds, and nobody sees where.
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    if j.option == 1 {
        s.end(60.0);
        return s.done();
    }
    let on = |k: &str, p: P3| Spot::on(rig.bone(k), p);
    // (they are as long as they are: the hooks come under the arms of everybody)
    let up = (j.tall / 1.65 - 1.0) * 0.26;
    s.seat(0, 0.0, 0.0, rig.at("seat").off([0.0, -up, 0.0]), Quat::IDENTITY, Ease::Line);
    s.pin(0, J::WristL, 0.0, 0.0, on("cuff.l", [0.0, 0.0, 0.0]), 1.0, Ease::Line);
    s.pin(0, J::WristR, 0.0, 0.0, on("cuff.r", [0.0, 0.0, 0.0]), 1.0, Ease::Line);
    s.pin(0, J::AnkleL, 0.0, 0.0, on("loop.l", [0.0, 0.0, 0.0]), 0.7, Ease::Line);
    s.pin(0, J::AnkleR, 0.0, 0.0, on("loop.r", [0.0, 0.0, 0.0]), 0.7, Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight);
    // whoever fights, pulls: now one cuff, now the other
    let mut t = s.dice.range(0.5, 2.0);
    while t < 60.0 && j.awake {
        let hard = j.fight * s.dice.range(0.4, 1.0);
        let c = *s.dice.pick(&["cuff.l", "cuff.r"]);
        let b = rig.bone(c);
        let (dy, dz) = (-0.05 * hard, s.dice.range(-0.10, 0.05) * hard);
        s.go(b, Dof::Y, t, 0.18, dy, Ease::Out);
        s.go(b, Dof::Z, t, 0.18, dz, Ease::Out);
        s.go(b, Dof::Y, t + 0.32, 0.5, 0.0, Ease::Soft);
        s.go(b, Dof::Z, t + 0.32, 0.5, 0.0, Ease::Soft);
        if hard > 0.35 { s.sound(t + 0.05, "arm.mill.chain", Spot::On(b, Vec3::ZERO), 0.3 + hard * 0.4, 1.0); }
        t += s.dice.range(0.9, 6.0) / (0.4 + j.fight);
    }
    s.end(60.0);
    s.done()
}
