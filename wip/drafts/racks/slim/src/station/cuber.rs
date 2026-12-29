//! The cube. Four columns, a crown, a ram as thick as a tree; ribs for a gate, so that one can see. What is lowered into it at the top comes out in front, half
//! a metre each way, wired and numbered, and it is still whoever it was.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::Quat;

const ANY: u8 = takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD;
pub const MAKE: Make = Make {
    id: "cuber",
    name: "the cube",
    sort: Sort::Station,
    room: [5.4, 5.0, 6.6],
    options: &[
        Choice { id: "cube", name: "Cube", about: "Folded, pressed three ways, wired. The face to the front, if there is one.", takes: ANY },
        Choice { id: "slow", name: "By stages", about: "A hand's breadth at a time, with a look in between. For whoever is to understand it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "twice", name: "Twice over", about: "Pressed, let go, turned and pressed again: a third smaller, and nothing in it moves any more.", takes: ANY },
        Choice { id: "blind", name: "Face inward", about: "The face goes to the middle. It keeps the paint better.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.0, 24.0, 8.0, 7.6],
};

/// The middle of the chamber when it is shut, and half its size when it is open.
const MID: P3 = [0.0, 0.98, 0.10];
const OPEN: P3 = [0.80, 1.55, 0.78];

fn build(k: &mut Bench, s: &Spec) {
    let bone = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    let col = if s.house == 1 { S::PLATE_DARK } else { S::PLATE_RUST };
    // ---- the bed, sunk into a frame, with a channel round it for what runs out
    k.stand([0.0, 0.0, 0.1], [3.5, 0.40, 3.0], S::PLATE_DARK).band(F::Sides, 0.05, 0.16, S::HAZARD);
    k.stand([0.0, 0.40, 0.10], [1.72, 0.08, 1.66], S::STEEL).draw(F::Top, |t, d| { for _ in 0..26 { let (u, v) = (d.int(2, t.w - 3), d.int(2, t.h - 3)); for i in 0..d.int(3, 14) { t.lift(u + i, v + i / 3, -1.3); } } });
    k.both(|k| { k.beam([0.98, 0.42, -0.9], [0.98, 0.42, 1.0], 0.16, 0.05, S::OIL); });
    k.beam([-1.0, 0.42, -0.86], [1.0, 0.42, -0.86], 0.05, 0.12, S::OIL);
    k.hose_still(&[[1.2, 0.36, -0.9], [1.7, 0.16, -1.15], [2.0, 0.08, -0.7], [2.2, 0.05, 0.3]], 0.07, S::HOSE);
    // ---- four columns like shins, spines outside them, ribs that keep them apart
    k.both(|k| {
        for z in [-1.05, 1.25] {
            k.taper([1.45, 0.40, z], [0.56, 0.52], [1.40, 1.5, z], [0.40, 0.42], col);
            k.taper([1.40, 1.5, z], [0.40, 0.42], [1.45, 4.35, z], [0.54, 0.54], col);
            k.tube([1.42, 1.5, z - 0.25], [1.42, 1.5, z + 0.25], 0.18, 8, S::IRON);
            k.spine(&[[1.74, 0.5, z], [1.80, 1.9, z], [1.76, 4.2, z]], [1.0, 0.0, 0.0], 0.24, 0.17, bone);
        }
        k.ribs([1.30, 2.3, 0.1], [1.35, 4.1, 0.1], [1.0, 0.0, 0.0], 4, 2.0, 0.55, 0.055, bone);
        k.block([1.46, 0.0, -1.05], [0.6, 2.2, 0.56]);
        k.block([1.46, 0.0, 1.25], [0.6, 2.2, 0.56]);
    });
    k.block([0.0, 0.0, 0.1], [3.5, 0.48, 3.0]);
    // ---- the crown, and what has been written on it
    k.stand([0.0, 4.35, 0.1], [3.6, 0.88, 2.8], col).panel(F::Sides, 0.12).sign(F::Front, "MIND YOUR HANDS", 2, 0xC9A227);
    k.taper([0.0, 5.23, 0.1], [2.6, 2.1], [0.0, 5.9, 0.1], [1.5, 1.4], S::PLATE_DARK);
    k.main_pipe(&[[0.9, 5.4, 0.7], [1.5, 5.85, 1.1], [2.15, 5.0, 1.5], [2.15, 0.5, 1.5]], 0.16, S::RUSTED);
    k.main_pipe(&[[-0.9, 5.4, 0.7], [-1.5, 6.05, 1.1], [-2.2, 5.2, 1.45], [-2.2, 0.4, 1.45]], 0.21, S::COPPER_PIPE);
    k.cage_lamp([1.15, 4.35, -1.18], [0.0, -1.0, -0.2], 0.14, S::LAMP_AMBER, [1.0, 0.6, 0.2], 6.0);
    let _ = k.dial("dial", [-1.05, 4.98, -1.33], [0.0, 0.2, -1.0], 0.20);
    let _ = k.dial("dial2", [-0.55, 4.98, -1.33], [0.0, 0.2, -1.0], 0.14);
    // ---- the great ram: a foot with a row of molars, three rods into the crown
    k.part("top", [0.0, 3.62, 0.10], |k| {
        k.stand([0.0, -0.10, 0.0], [1.50, 0.50, 1.46], S::BLACK_IRON).band(F::Sides, 0.0, 0.10, S::STEEL).band(F::Sides, 0.40, 0.10, S::HAZARD);
        k.stand([0.0, -0.16, 0.0], [1.44, 0.07, 1.40], S::STEEL);
        k.tube([0.0, 0.36, 0.0], [0.0, 2.3, 0.0], 0.34, 12, S::ROD);
        k.both(|k| { k.tube([0.54, 0.36, 0.0], [0.54, 2.3, 0.0], 0.13, 8, S::ROD); });
        k.tendons([0.0, 0.9, 0.40], [-0.6, 0.40, 0.60], [0.6, 0.40, 0.60], 5, 0.03, S::SINEW_DARK);
    });
    // ---- from both sides
    for (n, x) in [("side.l", -1.0f32), ("side.r", 1.0)] {
        k.part(n, [x * 0.80, MID[1], 0.10], |k| {
            k.cube([x * 0.10, 0.0, 0.0], [0.20, 0.96, 1.44], S::STEEL);
            k.cube([x * 0.23, 0.0, 0.0], [0.08, 0.62, 0.9], S::IRON);
            k.tube([x * 0.20, 0.0, 0.0], [x * 1.6, 0.0, 0.0], 0.24, 10, S::ROD);
        });
        k.tube([x * 1.72, MID[1], 0.10], [x * 2.55, MID[1], 0.10], 0.40, 12, col);
        k.flange([x * 1.75, MID[1], 0.10], [1.0, 0.0, 0.0], 0.36, 10, S::IRON);
        k.stand([x * 2.15, 0.0, 0.10], [0.7, 0.70, 0.7], S::PLATE_DARK);
    }
    // ---- and from behind: this one also throws out what is done
    k.part("back", [0.0, MID[1], 0.88], |k| {
        k.cube([0.0, 0.0, 0.10], [1.40, 0.96, 0.20], S::STEEL);
        k.both(|k| { k.tube([0.42, 0.0, 0.20], [0.42, 0.0, 2.0], 0.12, 8, S::ROD); });
        k.cube([0.0, 0.0, 0.24], [1.1, 0.5, 0.10], S::IRON);
    });
    k.stand([0.0, 0.40, 1.95], [1.5, 1.15, 0.55], S::PLATE_DARK).panel(F::Sides, 0.08);
    // ---- the gate: ribs that swing down from both columns and close like the fingers of two hands
    for (n, x) in [("gate.l", -1.0f32), ("gate.r", 1.0)] {
        k.part(n, [x * 1.16, 1.0, -0.90], |k| {
            k.tube([0.0, -0.62, 0.0], [0.0, 1.25, 0.0], 0.065, 8, S::STEEL);
            for i in 0..5 {
                let y = -0.48 + i as f32 * 0.36 + if x > 0.0 { 0.18 } else { 0.0 };
                k.gut(&[(Vec3::new(0.0, y, 0.0), 0.060), (Vec3::new(-x * 0.40, y + 0.03, -0.17), 0.052), (Vec3::new(-x * 0.86, y + 0.02, -0.19), 0.042), (Vec3::new(-x * 1.28, y - 0.03, -0.06), 0.022)], 6, bone);
            }
        });
    }
    // ---- a table of rollers in front, that carries it off to the side
    k.both(|k| { k.beam([1.9, 0.30, -1.62], [-1.9, 0.30, -1.62], 0.10, 0.16, S::PLATE_DARK); });
    k.beam([-1.9, 0.30, -2.30], [1.9, 0.30, -2.30], 0.10, 0.16, S::PLATE_DARK);
    for i in 0..13 { let x = -1.8 + i as f32 * 0.30; k.part(&format!("roll{i}"), [x, 0.36, -1.96], |k| { k.roller([0.0, 0.0, -0.33], [0.0, 0.0, 0.33], 0.085, S::STEEL); }); }
    for x in [-1.8, 0.0, 1.8] { k.taper([x, 0.0, -1.96], [0.34, 0.8], [x, 0.24, -1.96], [0.16, 0.66], S::BLACK_IRON); }
    // ---- what feeds it
    k.hose("feed.l", (0, [1.0, 5.3, -0.8], [0.4, 0.6, -0.8]), (0, [2.35, 1.38, -0.2], [0.2, 1.0, -0.5]), 4.9, 0.075, S::HOSE);
    k.hose("feed.r", (0, [-1.0, 5.3, -0.8], [-0.4, 0.6, -0.8]), (0, [-2.35, 1.38, -0.2], [-0.2, 1.0, -0.5]), 5.2, 0.075, S::HOSE);
    k.hose("feed.t", (0, [0.5, 5.9, -0.2], [0.2, 1.0, -0.6]), (0, [1.3, 5.2, -1.25], [0.2, 0.3, -1.0]), 1.9, 0.06, S::SINEW);
    // ---- its hands: one that pushes in what sticks out, one that wires and numbers, and an eye that has to see everything
    k.arm("picker", [-1.0, 4.35, -1.15], [180.0, 0.0, 0.0], Size { upper: 1.55, fore: 1.50, heft: 0.20 }, Look::Bone, Tool::Tongs(0.38));
    k.arm("tagger", [1.95, 0.0, -1.35], [0.0, 40.0, 0.0], Size { upper: 1.05, fore: 1.0, heft: 0.16 }, Look::Mill, Tool::Stamp(0.28));
    k.arm("eye", [-1.95, 0.0, -1.55], [0.0, -30.0, 0.0], Size { upper: 1.15, fore: 1.05, heft: 0.13 }, Look::Insect, Tool::Eye(0.24));
    k.socket("in", [0.0, 2.64, 0.10], [0.0, 1.0, 0.0]);
    k.socket("out.0", [2.2, 0.72, -1.96], [1.0, 0.0, 0.0]);
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    // the needles never quite rest, and there is always a little weight on the ram
    p.turn(rig.bone("dial"), Vec3::Z, 100.0 - 24.0 * (0.5 + 0.5 * stir(n.clock * 0.8, 3 ^ s)));
    p.turn(rig.bone("dial2"), Vec3::Z, 100.0 - 60.0 * n.rate - 10.0 * stir(n.clock * 2.3, 4 ^ s));
    p.slide(rig.bone("top"), Vec3::NEG_Y * (0.012 + 0.010 * (n.clock * 0.55).sin()) * n.rate);
    for i in 0..13 { p.turn(rig.bone(ROLL[i]), Vec3::Z, -(n.run * 0.35 / 0.085).to_degrees().rem_euclid(360.0) * 0.0); }
    for g in ["gate.l", "gate.r"] { p.turn(rig.bone(g), Vec3::Y, stir(n.clock * 0.4, s ^ 8) * 0.7); }
    p.lamp[0] = if stir(n.clock * 6.0, s ^ 5) > 0.9 { 0.35 } else { 1.0 };
}
const ROLL: [&str; 13] = ["roll0", "roll1", "roll2", "roll3", "roll4", "roll5", "roll6", "roll7", "roll8", "roll9", "roll10", "roll11", "roll12"];

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let worn = s.dice.range(0.1, 0.5);
    let slow = j.option == 1;
    let m = Hands::new(j.cruel, worn, if slow { 0.75 } else { 1.05 });
    let (top, back) = (rig.bone("top"), rig.bone("back"));
    let sides = [(rig.bone("side.l"), -1.0f32), (rig.bone("side.r"), 1.0)];
    let gates = [(rig.bone("gate.l"), 1.0f32), (rig.bone("gate.r"), -1.0)];
    let whole = j.has & 2 != 0;
    // how large it is going to be
    let half = if j.tall > 2.3 { 0.5 } else if j.tall > 1.95 || j.option == 0 && j.tall > 1.85 { 0.375 } else { 0.25 } * if j.option == 2 { 0.88 } else { 1.0 };
    let floor = 0.48;
    let mid = floor + half;
    // ---- the gate is open, the rams are out of the way; somebody is let down into it
    for (g, d) in gates { s.set(g, Dof::RY, d * 78.0); }
    for (b, x) in sides { s.set(b, Dof::X, x * 0.02); }
    let turn = if j.option == 3 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
    s.seat(0, 0.0, 0.0, rig.at("in"), turn, Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight);
    s.sees(0, 0.0, Some(Spot::On(top, Vec3::ZERO)));
    let down = m.secsish(1.6);
    // (they stand on the bed as long as they can)
    let stand = floor + j.tall * 0.468;
    let t = s.seat(0, 0.3, down, Spot::at([0.0, if whole { stand } else { floor + 0.12 }, MID[2] - 0.05]), turn, Ease::Oil);
    s.sound(t, "arm.mill.hook_home", Spot::at([0.0, 2.6, 0.1]), 0.6, 1.0);
    // ---- the gate shuts: one hand, then the other between its fingers
    let first = s.dice.below(2);
    let mut shut = t + s.dice.range(0.0, 0.5);
    for i in [first, 1 - first] {
        let long = s.dice.range(0.55, 0.95);
        let e = *s.dice.pick(&[Ease::Hit, Ease::Oil, Ease::Snap]);
        s.go(gates[i].0, Dof::RY, shut, long, 0.0, e);
        s.sound(shut + long, "arm.mill.latch", Spot::at([gates[i].1 * -0.6, 1.4, -1.0]), 0.8, 1.0);
        shut += long * s.dice.range(0.5, 1.0);
    }
    let mut eye = s.hand_at(rig.arm("eye"), t * 0.5);
    let mut pick = s.hand_at(rig.arm("picker"), t * 0.6);
    let mut tag = s.hand_at(rig.arm("tagger"), 0.0);
    s.point(&eye, Way::To(Spot::Limb(J::Face, Vec3::ZERO)), 0.5);
    s.to(&mut eye, Spot::at([-0.55, 1.75, -1.75]), 1.1, Ease::Stalk);
    if j.awake { s.say(shut, Voice::Victim, "press"); s.say(t * 0.6, Voice::Head, "cube"); }
    // ---- down comes the ram, and stops where they can reach it
    let mut t = shut + 0.4 + j.cruel * s.dice.range(0.4, 1.8);
    s.sound(t - 0.3, "arm.mill.valve", Spot::on(top, [0.0; 3]), 0.7, 1.0);
    // the underside of the ram, measured up from the middle of the chamber as it will be: that is what the chamber's upper wall does
    let room = Spot::at([0.0, mid, MID[2]]);
    s.chamber(0, t, room, Quat::IDENTITY, [OPEN[0], 3.46 - mid, OPEN[2]]);
    let under = |half_up: f32| (mid + half_up) - 3.46;
    let goes = |s: &mut Score, t: f32, long: f32, up: f32, e: Ease| { s.go(top, Dof::Y, t, long, under(up), e); s.wall(0, 1, t, long, up, e); s.hum_to(t, long, "arm.on.mill.ram", Spot::on(top, [0.0; 3]), [0.5, 0.8], [1.0, 0.8]); t + long };
    let head = if whole { j.tall + 0.04 } else { 0.9 };
    t = goes(&mut s, t, m.secsish(1.5), floor + head - mid, Ease::Oil);
    s.cue(t, What::Dread(0.6));
    s.sound(t, "arm.mill.press", Spot::on(top, [0.0; 3]), 0.5, 1.2);
    let wait = 0.35 + j.cruel * s.dice.range(0.5, 2.6);
    s.fight(0, t, 0.3, (j.fight + 0.35).min(1.0));
    // while it rests on them, a hand comes through the gate, if one of theirs is outside it
    if s.dice.chance(0.4 + 0.4 * j.fight) && j.has & 4 != 0 {
        pick.t = pick.t.max(t - 0.8);
        let w = Spot::limb(J::WristL, [0.0; 3]);
        s.pin(0, J::WristL, t - 0.6, 0.4, Spot::at([-0.24, floor + j.tall * 0.62, -0.42]), 1.0, Ease::Snap);
        s.point(&pick, Way::To(w), 0.5);
        s.comes_near(&mut pick, &m, w, Vec3::new(-0.2, 0.3, -1.0), 0.35);
        s.grips(&mut pick, &m, w);
        s.sound(pick.t, "arm.mill.clamp", w, 0.5, 1.0);
        s.pin(0, J::WristL, pick.t, 0.5, Spot::at([-0.26, floor + j.tall * 0.50, -0.20]), 1.0, Ease::Oil);
        s.to(&mut pick, Spot::at([-0.30, floor + j.tall * 0.56, -0.62]), 0.5, Ease::Oil);
        s.open(&pick, 1.0, 0.2, Ease::Snap);
        s.wait(&mut pick, 0.25);
        s.pin(0, J::WristL, pick.t + 0.1, 0.4, Spot::at([-0.26, floor + j.tall * 0.50, -0.20]), 0.0, Ease::Out);
    }
    s.home(&mut pick, 0.9);
    t = (t + wait).max(pick.t - 0.8);
    // ---- they fold
    let steps = if slow { 5 } else { 1 };
    let (from, to) = (floor + head - mid, half * 1.32);
    s.fold(0, t, if slow { 7.5 } else { m.secsish(2.6) }, 1.0, Ease::Soft);
    let fold_at = floor + 0.30;
    s.seat(0, t, if slow { 7.0 } else { m.secsish(2.5) }, Spot::at([0.0, fold_at, MID[2] + 0.10]), turn, Ease::Soft);
    for i in 0..steps {
        let k = (i + 1) as f32 / steps as f32;
        t = goes(&mut s, t, if slow { 1.0 } else { m.secsish(2.6) }, from + (to - from) * k, if slow { Ease::Notch(2) } else { Ease::Oil });
        s.cue(t - 0.3, What::Hurt(0.5 / steps as f32));
        s.sound(t - 0.5, "arm.mill.strain", Spot::at([0.0, 1.0, 0.0]), 0.7, s.dice.clone().range(0.8, 1.1));
        if slow && i + 1 < steps {
            // the eye comes to look, and takes its time
            eye.t = eye.t.max(t);
            s.to(&mut eye, Spot::at([s.dice.clone().range(-0.5, 0.4), 1.2, -1.40]), 0.5, Ease::Snap);
            s.wait(&mut eye, 0.4 + j.cruel);
            t = eye.t;
        }
    }
    s.fx(t - 0.6, 1.2, Fx::Oil, Spot::at([0.4, 0.55, -0.78]), [0.0, -0.2, -1.0], 1.0);
    // ---- the sides, one a little after the other; then what is behind
    let lag = s.dice.range(0.1, 0.7);
    let long = m.secsish(1.9);
    let (a, b) = if s.dice.chance(0.5) { (0, 1) } else { (1, 0) };
    let ends = |x: f32| x * (half - 0.80);
    s.go(sides[a].0, Dof::X, t, long, ends(sides[a].1), Ease::Oil);
    s.go(sides[b].0, Dof::X, t + lag, long, ends(sides[b].1), Ease::Oil);
    s.wall(0, 0, t + lag * 0.5, long, half, Ease::Oil);
    s.hum(t, long + lag, "arm.on.mill.ram", Spot::at([1.6, 1.0, 0.1]), 0.6, 0.9);
    t += long + lag;
    s.fx(t - 0.9, 0.9, Fx::Gush, Spot::at([s.dice.clone().range(-0.4, 0.4), 0.62, -0.85]), [0.0, 0.1, -1.0], 1.0);
    let long = m.secsish(1.5);
    s.go(back, Dof::Z, t, long, -(0.88 - (MID[2] + half)), Ease::Oil);
    s.wall(0, 2, t, long, half, Ease::Oil);
    t = goes(&mut s, t + long * 0.4, long, half, Ease::Oil).max(t + long);
    // ---- everything there is, for as long as it takes
    let hold = if slow { 3.4 } else { s.dice.range(1.2, 2.2) };
    s.drives(0, t, hold * 0.8, 1.0, Ease::Oil);
    s.hum_to(t, hold, "arm.on.mill.strain", Spot::at([0.0, 1.0, 0.0]), [0.6, 1.0], [0.9, 1.12]);
    s.cue(t + hold * 0.5, What::Jolt(0.7));
    s.sound(t + hold * 0.5, "arm.mill.press_home", Spot::at([0.0, 1.0, 0.0]), 1.0, 1.0);
    s.cue(t + 0.2, What::Hurt(1.0));
    s.fx(t + 0.1, hold, Fx::Steam, Spot::at([1.0, 1.1, -0.8]), [0.7, 0.3, -0.7], 0.7);
    s.fx(t + 0.3, hold, Fx::Steam, Spot::at([-1.0, 1.4, -0.8]), [-0.7, 0.3, -0.7], 0.5);
    s.fx(t + hold * 0.45, 0.7, Fx::Gush, Spot::at([0.0, 0.55, -0.88]), [0.0, 0.0, -1.0], 1.4);
    s.fx(t + hold * 0.5, 0.3, Fx::Crackle, Spot::at([0.1, 1.0, -0.35]), [0.0, 0.0, -1.0], 1.0);
    s.deed(t + hold * 0.9, Deed::Crush(1.0));
    s.fight(0, t + hold * 0.4, 0.4, 0.0);
    t += hold;
    if j.option == 2 {
        // ---- let go, and once more, from the other side
        for (axis, b, d) in [(0usize, sides[0].0, Dof::X), (0, sides[1].0, Dof::X)] { let _ = axis; let was = s.now(b, d, t); s.go(b, d, t, 0.5, was * 0.6, Ease::Oil); s.go(b, d, t + 0.9, 1.1, was, Ease::Oil); }
        s.go(top, Dof::Y, t, 0.7, under(half + 0.35), Ease::Oil);
        s.go(top, Dof::Y, t + 0.9, 0.5, under(half), Ease::Hit);
        s.cue(t + 1.4, What::Jolt(1.0));
        s.sound(t + 1.4, "arm.mill.press_home", Spot::at([0.0, 1.0, 0.0]), 1.0, 0.85);
        s.fx(t + 1.4, 0.4, Fx::Shards, Spot::at([0.0, 0.9, -0.6]), [0.0, 0.3, -1.0], 1.0);
        t += 2.2;
    }
    // ---- it lets go: the ram first; then the ribs open, and one sees who it is
    s.go(top, Dof::Y, t, m.secsish(1.6), 0.0, Ease::Oil);
    s.sound(t, "arm.mill.vent", Spot::on(top, [0.0; 3]), 0.8, 0.9);
    s.fx(t, 1.0, Fx::Steam, Spot::at([0.0, 1.5, -0.5]), [0.0, 0.4, -1.0], 1.2);
    for (b, x) in sides { s.go(b, Dof::X, t + 0.5, 1.2, x * 0.02, Ease::Oil); }
    let mut open = t + 0.9;
    for i in [1 - first, first] {
        let long = s.dice.range(0.6, 1.0);
        s.go(gates[i].0, Dof::RY, open, long, gates[i].1 * 78.0, Ease::Soft);
        s.sound(open, "arm.mill.unlatch", Spot::at([0.0, 1.4, -1.0]), 0.6, 1.0);
        open += 0.35;
    }
    t = open + 0.7;
    // ---- out it goes, with a push from behind, onto the rollers
    let cube = |z: f32| Spot::at([0.0, mid - if z < -1.0 { 0.04 } else { 0.0 }, z]);
    let far = -1.96 - MID[2];
    let push = m.secsish(1.7);
    let was = s.now(back, Dof::Z, t);
    s.go(back, Dof::Z, t, push, was + far + 0.02, Ease::Oil);
    s.moves_room(0, t, push, cube(-1.96), Quat::IDENTITY, Ease::Oil);
    s.sound(t + push * 0.3, "arm.mill.cube_out", cube(-0.9), 0.8, 1.0);
    s.go(back, Dof::Z, t + push + 0.1, 1.4, 0.0, Ease::Oil);
    t += push;
    s.cue(t, What::Jolt(0.3));
    // the eye has to see it, and what it sees looks back
    eye.t = eye.t.max(t - 0.4);
    s.point(&eye, Way::To(cube(-1.96)), 0.4);
    s.to(&mut eye, Spot::at([-0.55, mid + 0.35, -2.55]), 0.7, Ease::Stalk);
    s.fight(0, t, 0.5, 0.25);
    s.sees(0, t, Some(Spot::On(rig.arms[eye.arm].tool, Vec3::ZERO)));
    if j.awake { s.say(t + 0.5, Voice::Victim, "cube"); }
    // ---- wired and numbered
    tag.t = tag.t.max(t - 0.6);
    let on = Spot::at([0.12, mid + half, -1.96]);
    s.point(&tag, Way::DOWN, 0.4);
    s.comes_near(&mut tag, &m, on, Vec3::Y, 0.30);
    for i in 0..s.dice.int(1, 2) {
        s.to(&mut tag, on, 0.16, Ease::Hit);
        s.sound(tag.t, "arm.mill.stamp", on, 0.9, 1.0 + i as f32 * 0.05);
        s.cue(tag.t, What::Jolt(0.1));
        s.fx(tag.t, 0.12, Fx::Dust, on, [0.0, 1.0, 0.0], 0.8);
        s.to(&mut tag, on.off([0.0, 0.22, 0.0]), 0.3, Ease::Out);
    }
    s.deed(tag.t - 0.4, Deed::Stamp);
    s.home(&mut tag, 0.8);
    let look = 0.3 + j.cruel * 1.2;
    s.wait(&mut eye, look);
    s.home(&mut eye, 1.0);
    t = tag.t - 0.5;
    // ---- and away on the rollers
    let away = 2.4;
    for r in ROLL { s.spin(rig.bone(r), Vec3::Z, t, 0.3, -1.7); s.spin(rig.bone(r), Vec3::Z, t + away, 0.4, 0.0); }
    s.hum(t, away, "arm.on.mill.belt", cube(-1.96), 0.4, 0.8);
    let out = rig.socket("out.0").at;
    s.moves_room(0, t + 0.15, away, Spot::at([out.x, mid - 0.04, out.z]), Quat::IDENTITY, Ease::Line);
    s.deed(t + away + 0.1, Deed::Pass(0));
    s.end(t + away + 0.3);
    s.done()
}

