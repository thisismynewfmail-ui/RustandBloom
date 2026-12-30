//! The hat. It sits on the throat of the old lady, high over the roofs: a brim one can walk on, a crown of plate with two wings for a lid, a ribbon of warning paint, four bent pipes for feathers, and for a pin a
//! flare that burns day and night. The skip comes up to it over the ridge, once in a while, with somebody in the frame; and they see the whole town. Then they are let down into the crown, and it shuts; and only
//! when it has shut does what they stand on open. Never both, or she would blow out. (+62, or as high as the house has her; nobody runs it.)
//!
//! `in`: the end of the skip, before it: they come up looking at her; `out.0`: the frame, to their left, and back down.
//!
//! What it does (`Deed`): `lid`: `Frame(0)`, `Melt(1)`: they are in her from then on (`old.rs`); `turn`: `Pass(0)`.

use super::foundry::lamp_on;
use super::tower_kit::*;
use super::*;
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "hat",
    name: "the hat",
    sort: Sort::Station,
    room: [6.0, 6.0, 5.0],
    options: &[
        Choice { id: "lid", name: "Shut one, open the other", about: "Never both. Or she would blow out.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "turn", name: "Not today", about: "The lid does not open. Up, and down again. It has happened.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.8, 30.0, -8.0, 12.0],
};
use Temper::*;
use Voice::{Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "town", Any, "One can see the whole town. That's our roof. That's our roof, with the chimney."),
    l(Victim, "town", Talks, "There's washing out. Somebody has washing out, in this. She ought to take that in."),
    l(Victim, "town", Pleads, "Look up! Somebody look up! It's only a street, it's only over there, look up!"),
    l(Victim, "town", Proud, "It is the best view in the town, I should think. One ought to charge for it."),
    l(Victim, "town", Bargains, "I could wave. If somebody waves back, does that count for anything?"),
    l(Victim, "town", Fights, "I can see where I live, and I'm going back there! Turn it round!"),
    l(Victim, "town", Warns, "If anybody can see me: don't come here. Whatever they pay you, don't come here."),
    l(Victim, "town", Numb, "So that's where the smoke comes from. We used to say, it's going to rain."),
    l(Victim, "warm", Any, "It's warm. The floor's warm. Why is the floor warm?"),
    l(Victim, "warm", Pleads, "I won't stand on that. I'll hold on to the frame. Please, I'm holding on to the frame."),
    l(Victim, "warm", Numb, "It's like a stove one has been sitting beside."),
    l(Victim, "warm", Fights, "Let go of my feet. I'll climb. I'll climb down by myself."),
    l(Victim, "dark", Any, "There goes the sky."),
    l(Victim, "dark", Talks, "It's only shut. It's only shut for a moment. Then it's going to—"),
    l(Victim, "dark", Pleads, "Not dark. Not dark as well."),
    l(Victim, "dark", Numb, "Good night, then."),
    l(Victim, "stuck", Any, "It doesn't open. It doesn't open! What does that mean, that it doesn't open?"),
    l(Victim, "stuck", Fights, "Ha! Stuck! Even she has had enough for today!"),
    l(Victim, "stuck", Numb, "Then it's all the way down again. And up again, another day."),
    l(Watcher, "gone", Any, "You see that flame? It stood up, just then. That was somebody."),
    l(Watcher, "gone", Talks, "It goes up like that nine or ten times in an evening. We used to count them for the lottery."),
];

/// How high the rail is that comes up to it, and how high it has climbed where it goes over the crown: whoever hangs there comes over the lid with their feet clear of it, shut or not. How high the rim
/// is, and the floor in it that opens.
const RAIL: f32 = 5.0;
const HIGH: f32 = 6.25;
const RIM: f32 = 2.62;
const LID: f32 = 0.62;
const WIDE: f32 = 1.16;
/// So far the frame has to come down for whoever is in it to stand on that floor.
fn down(tall: f32) -> f32 {
    let feet = HIGH - super::hanger::SEAT - (tall / 1.65 - 1.0) * 0.26 - 0.772 * tall / 1.65;
    feet - LID - 0.02
}
/// The way in, up over the edge, and the way out again, as the frame goes that hangs over the middle of the crown.
const COMES: [P3; 5] = [[0.0, RAIL - HIGH, -3.8], [0.0, RAIL - HIGH + 0.08, -3.55], [0.0, -0.10, -2.05], [0.0, 0.0, -1.80], [0.0, 0.0, 0.0]];
const GOES: [P3; 5] = [[0.0, 0.0, 0.0], [0.95, 0.0, 0.05], [1.25, -0.06, 0.07], [3.35, RAIL - HIGH + 0.08, 0.19], [3.6, RAIL - HIGH, 0.2]];
/// Something at such an angle from the front (to its left, +x, is more), so far out and so high.
fn at(deg: f32, r: f32, y: f32) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [s * r, y, -c * r]
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    let felt = if black { S::PLATE_DARK } else { S::PLATE };
    let bright = if black { S::STEEL } else { S::BRASS };
    idle::build(k);
    // ------------------------------------------------------------------ the throat, as it comes up out of the masonry; and the brim, that has been trodden down on one side
    // (all of it is open in the middle: one looks down through it, and goes down through it)
    k.collar([0.0, 0.0, 0.0], &[[2.34, 0.0], [2.34, 0.10], [2.10, 0.16], [1.72, 0.62], [1.66, 1.10], [1.40, 1.10], [1.40, 0.0]], 24, S::BLACK_IRON);
    k.turned([0.0, 1.06, 0.0], [1.1, 0.0, -3.4], |k| { k.collar([0.0, 1.06, 0.0], &[[1.46, 0.0], [2.86, 0.02], [2.92, 0.05], [2.92, 0.12], [2.84, 0.15], [1.46, 0.15]], 28, felt); });
    for i in 0..12 { let deg = i as f32 * 30.0 + 8.0; k.beam(at(deg, 1.68, 0.60), at(deg, 2.74, 1.06), 0.09, 0.12, S::IRON); }
    k.collar([0.0, 1.20, 0.0], &[[1.44, 0.0], [2.70, 0.0], [2.70, 0.025], [1.44, 0.025]], 28, S::TREAD);
    // (a rail round the brim: open in front, where the skip comes in, and on its left, where the frame goes out)
    let mut was: Option<P3> = None;
    for i in 0..=30 {
        let deg = 28.0 + i as f32 * 10.4;
        if (70.0..112.0).contains(&deg) || deg > 332.0 { was = None; continue; }
        let q = at(deg, 2.78, 1.24);
        if i % 2 == 0 { k.beam(q, [q[0], q[1] + 1.0, q[2]], 0.045, 0.045, S::WARNING); }
        if let Some(p) = was { for h in [1.0f32, 0.55] { k.beam([p[0], p[1] + h, p[2]], [q[0], q[1] + h, q[2]], 0.04, 0.04, S::WARNING); } }
        was = Some(q);
    }
    // ------------------------------------------------------------------ the crown: a drum, wider above than below, with a ribbon round it
    k.vessel([0.0, 0.26, 0.0], &[[1.58, 0.0], [1.56, 0.40], [1.50, 0.94], [1.46, 1.08], [1.40, 1.64], [1.44, 2.04], [1.56, RIM - 0.36], [1.56, RIM - 0.26]], 0.22, 24, felt, S::SOOTED);
    k.collar([0.0, 1.42, 0.0], &[[1.36, 0.0], [1.47, 0.0], [1.50, 0.02], [1.49, 0.24], [1.46, 0.26], [1.36, 0.26]], 24, S::HAZARD);
    for i in 0..14 { let deg = i as f32 * 360.0 / 14.0; let q = at(deg, 1.49, 2.30); k.bolt(q, at(deg, 1.0, 0.0), 0.045, S::STEEL); }
    // ---- the floor in it: two halves on a ledge, that fall open; below that there is nothing but her. One sees by the seam, and round the edge, what there is
    k.collar([0.0, 0.50, 0.0], &[[1.10, 0.0], [1.42, 0.0], [1.42, 0.06], [1.10, 0.06]], 20, S::IRON);
    k.tube([0.0, 0.485, 0.0], [0.0, 0.505, 0.0], 1.30, 20, S::EMBER);
    k.part("glow.throat", [0.0, 0.40, 0.0], |k| { k.tube([0.0, 0.10, 0.0], [0.0, 0.115, 0.0], 0.70, 14, S::MOLTEN); k.lamp([0.0, 0.55, 0.0], [1.0, 0.50, 0.16], 5.0); });
    for (n, o) in [("trap.l", 1.0f32), ("trap.r", -1.0)] {
        k.part(n, [o * WIDE, LID - 0.05, 0.0], |k| {
            let v: Vec<[f32; 2]> = (0..=9).map(|i| { let a = (i as f32 / 9.0 - 0.5) * PI; [-o * (WIDE - 0.03) + o * a.cos() * (WIDE - 0.05), a.sin() * (WIDE - 0.02)] }).collect();
            k.within(glam::Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2), |k| { k.plate([0.0; 3], &v, 0.07, S::SOOTED); });
            for z in [-0.55f32, 0.0, 0.55] { k.beam([-o * 0.10, 0.045, z], [-o * (WIDE - 0.06), 0.045, z], 0.10, 0.05, S::RUSTED); }
            k.tube([0.0, 0.0, -0.50], [0.0, 0.0, 0.50], 0.06, 8, S::STEEL);
        });
    }
    // ---- the lid: two wings, as a beetle has. They lie on the rim, and meet in the middle; one has a patch
    for (i, (n, o)) in [("wing.l", 1.0f32), ("wing.r", -1.0)].into_iter().enumerate() {
        k.part(n, [o * 1.46, RIM - 0.02, 0.0], |k| {
            let ring = |r: f32, y: f32| -> Vec<Vec3> { (0..=10).map(|j| { let a = (j as f32 / 10.0 - 0.5) * PI; Vec3::new(o * (a.cos() * r - 1.46), y, a.sin() * r) }).collect() };
            let rings = [(1.55f32, 0.0f32), (1.50, 0.14), (1.24, 0.34), (0.78, 0.49), (0.05, 0.55)].map(|(r, y)| ring(r, y));
            for w in rings.windows(2) { for j in 0..10 {
                let (a, b, c, d) = (w[0][j], w[0][j + 1], w[1][j + 1], w[1][j]);
                let mid = (a + b + c + d) * 0.25 - Vec3::new(-o * 1.46, 0.0, 0.0);
                let out = Vec3::new(mid.x, 0.9, mid.z);
                k.quad([d, a, b, c], Some(out), felt);
                // (and its lining, black from what comes up)
                let [d, a, b, c] = [d, a, b, c].map(|q| q - out.normalize() * 0.045);
                k.quad([c, b, a, d], Some(-out), S::SOOTED);
            } }
            for j in [1usize, 4, 6, 9] { let p: Vec<(Vec3, f32)> = rings.iter().enumerate().map(|(n, r)| (r[j] + Vec3::Y * 0.03, 0.055 - 0.008 * n as f32)).collect(); k.gut(&p, 6, bone); }
            k.beam([-o * 1.42, 0.50, 0.0], [-o * 1.44, 0.02, -1.48], 0.05, 0.08, S::IRON);
            k.beam([-o * 1.42, 0.50, 0.0], [-o * 1.44, 0.02, 1.48], 0.05, 0.08, S::IRON);
            k.tube([o * 0.06, 0.0, -0.42], [o * 0.06, 0.0, 0.42], 0.085, 9, S::STEEL);
            if i == 1 { k.cube_r([-o * 0.45, 0.42, -0.62], [0.56, 0.03, 0.44], [20.0, 12.0, o * -24.0], S::TANK); }
            // (the arm by which it is lifted: with a weight at its end, that goes down when it goes up)
            grown(k, &[([o * 0.02, 0.05, 0.62], 0.075), ([o * 0.50, 0.42, 0.70], 0.085), ([o * 1.02, 0.52, 0.72], 0.070)], 7, bone);
            k.tube([o * 1.02, 0.36, 0.52], [o * 1.02, 0.36, 0.92], 0.24, 11, if i == 0 { S::BLACK_IRON } else { S::RUSTED });
        });
    }
    // ------------------------------------------------------------------ the feathers: pipes, up out of the brim, bent back, and all into one. The first of the four stood in the way of whoever goes out: it has been
    // cut off, and has a cowl from another roof. (Nothing comes out of it: it would stand between her and whoever looks)
    {
        let (x, z) = (at(46.0, 2.16, 0.0)[0], at(46.0, 2.16, 0.0)[2]);
        grown_soft(k, &[([x, 1.20, z], 0.20), ([x + 0.02, 1.90, z - 0.02], 0.19), ([x - 0.03, 2.62, z + 0.02], 0.18)], 2, 10, S::PLATE);
        k.flange([x, 1.32, z], [0.0, 1.0, 0.0], 0.20, 8, S::IRON);
        k.lathe([x - 0.03, 2.56, z + 0.02], [-0.10, 1.0, 0.06], &[[0.19, 0.0], [0.23, 0.02], [0.23, 0.10], [0.16, 0.12], [0.16, 0.22], [0.36, 0.26], [0.31, 0.36], [0.08, 0.48], [0.03, 0.56]], 12, S::TANK);
    }
    for (i, deg) in [46.0f32, 140.0, -138.0, -48.0].into_iter().enumerate().skip(1) {
        let (r, h) = (2.16f32, [4.15f32, 4.70, 4.55, 4.30][i]);
        let p = at(deg, r, 1.20);
        let m = [S::PLATE, S::PLATE_DARK, S::RUSTED, S::PLATE][i];
        grown_soft(k, &[(p, 0.20), (at(deg, r + 0.05, 2.30), 0.19), (at(deg, r - 0.05, h - 0.50), 0.18), (at(deg + (180.0 - deg.rem_euclid(360.0)) * 0.35, r - 0.35, h + 0.10), 0.18), ([p[0] * 0.30, h - 0.05, 2.10], 0.17), ([0.0, h - 0.30 - 0.2 * (i % 2) as f32, 2.42], 0.16)], 3, 10, m);
        k.flange([p[0], 1.32, p[2]], [0.0, 1.0, 0.0], 0.20, 8, S::IRON);
    }
    k.lathe([0.0, 1.20, 2.46], [0.0, 1.0, 0.0], &[[0.34, 0.0], [0.30, 0.10], [0.27, 2.40], [0.31, 3.30], [0.34, 3.60], [0.20, 3.95], [0.17, 6.20], [0.24, 6.26], [0.24, 6.40], [0.15, 6.42]], 12, S::SOOTED);
    for (x, y) in [(0.44f32, 6.40f32), (-0.44, 6.55)] { k.beam([x, y, 1.40], [x * 0.40, y + 0.35, 2.40], 0.05, 0.05, S::IRON); }
    // ---- the pin: and what burns on it
    k.part("glow.flare", [0.0, 7.60, 2.46], |k| {
        k.part("flame", [0.0; 3], |k| {
            k.gut(&[(Vec3::ZERO, 0.13), (Vec3::new(0.03, 0.30, 0.02), 0.24), (Vec3::new(-0.05, 0.75, 0.06), 0.20), (Vec3::new(0.05, 1.20, 0.12), 0.10), (Vec3::new(0.0, 1.55, 0.18), 0.02)], 8, S::EMBER);
            k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.09), (Vec3::new(0.02, 0.28, 0.0), 0.14), (Vec3::new(0.0, 0.70, 0.03), 0.05)], 7, S::MOLTEN);
        });
        k.lamp([0.0, 0.7, -0.2], [1.0, 0.56, 0.20], 14.0);
        k.socket("air.smoke", [0.0, 1.5, 0.2], [0.0, 1.0, 0.3]);
    });
    // ------------------------------------------------------------------ a gallows over it: behind it two posts, a beam to the front, and under that the last of the rail; and what lets it down
    for x in [-0.82f32, 0.82] { k.ibeam([x, 1.20, 1.86], [x * 0.55, HIGH + 0.62, 1.30], 0.20, 0.26, S::BLACK_IRON); }
    k.ibeam([0.0, HIGH + 0.66, 1.60], [0.0, HIGH + 0.66, -3.95], 0.26, 0.34, S::BLACK_IRON);
    k.beam([-0.62, HIGH + 0.50, 1.32], [0.62, HIGH + 0.50, 1.32], 0.20, 0.24, S::IRON);
    for (z, y) in [(-3.70f32, RAIL + 0.03f32), (-2.80, 5.64), (-1.90, HIGH - 0.02), (-0.70, HIGH)] { k.beam([0.0, HIGH + 0.50, z], [0.0, y + 0.08, z], 0.10, 0.10, S::IRON); }
    for (y, w, h) in [(0.09f32, 0.17f32, 0.035f32), (0.0, 0.035, 0.15), (-0.075, 0.17, 0.035)] {
        let m = if y < 0.0 { S::STEEL } else { S::IRON };
        // (it stops before the middle: the piece over that goes down with whoever hangs from it)
        for (way, z, x) in [(&COMES, -0.64f32, None), (&GOES, 0.0, Some(0.62f32))] {
            for q in way.windows(2) {
                let (mut a, mut b) = (q[0], q[1]);
                match x { None => b[2] = b[2].min(z), Some(x) => a[0] = a[0].max(x) }
                k.beam([a[0], HIGH + a[1] + y, a[2]], [b[0], HIGH + b[1] + y, b[2]], w, h, m);
            }
        }
    }
    k.ibeam([0.0, HIGH + 0.66, 0.10], [3.62, HIGH + 0.66, 0.24], 0.18, 0.24, S::BLACK_IRON);
    for (x, y) in [(0.9f32, HIGH), (2.2, 5.77), (3.5, RAIL + 0.03)] { k.beam([x, HIGH + 0.56, 0.12], [x, y + 0.08, 0.10 + 0.03 * x], 0.08, 0.08, S::IRON); }
    let piece = berth(k, s, [0.0, HIGH, 0.0], 0.52);
    k.lathe([-0.42, HIGH + 0.92, 0.0], [1.0, 0.0, 0.0], &[[0.10, 0.0], [0.20, 0.02], [0.17, 0.05], [0.17, 0.79], [0.20, 0.82], [0.10, 0.84]], 12, S::STEEL);
    for x in [-0.46f32, 0.46] { k.cube([x, HIGH + 0.90, 0.0], [0.08, 0.40, 0.30], S::IRON); }
    for (n, x) in [("fall.l", -0.30f32), ("fall.r", 0.30)] { k.cable(n, (crate::kit::BASE, [x, HIGH + 0.76, 0.0]), (piece, [x, 0.10, 0.0]), 2.4, 0.016, S::STEEL); super::foundry::taut(k); }
    // ------------------------------------------------------------------ two levers of its own, that say what is shut; a ladder; a lamp by the hatch, for whoever comes up there on foot
    k.stand([-1.95, 1.22, -1.55], [0.34, 0.70, 0.34], S::PLATE_DARK);
    for (n, x) in [("tell.u", -2.03f32), ("tell.d", -1.87)] { k.part(n, [x, 1.92, -1.55], |k| { k.beam([0.0, 0.0, 0.0], [0.0, 0.34, 0.0], 0.022, 0.034, S::STEEL); k.tube([0.0, 0.32, 0.0], [0.0, 0.40, 0.0], 0.026, 6, if x < -1.95 { bright } else { S::ENAMEL_RED }); }); }
    k.cube([-1.95, 1.62, -1.735], [0.28, 0.16, 0.02], if black { S::PLATE_DARK } else { S::ENAMEL }).kept(F::Front, "NEVER BOTH", 1, if black { 0xB02418 } else { 0x8A2018 });
    k.ladder([-2.55, 0.0, 1.15], 2.10, 0.42, [-1.0, 0.0, 0.4], S::WARNING);
    k.part("glow.hatch", [-2.30, 2.36, 1.30], |k| k.cage_lamp([0.0; 3], [0.6, -0.4, -0.4], 0.07, if black { S::LAMP_COLD } else { S::LAMP_AMBER }, if black { [0.66, 0.84, 1.0] } else { [1.0, 0.70, 0.36] }, 3.0));
    k.beam([-2.30, 1.24, 1.32], [-2.30, 2.36, 1.32], 0.04, 0.04, S::IRON);
    k.block([0.0, 0.0, 0.0], [3.0, 2.8, 3.0]);
    k.socket("in", [0.0, RAIL, -3.8], [0.0, 0.0, 1.0]);
    k.socket("out.0", [3.6, RAIL, 0.2], [1.0, 0.0, 0.05]);
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    idle::knows(rig, p, n, [[-1.0, 1.0, -2.0], [1.0, 3.0, 1.0]]);
    // ---- the wind is always up here: the flame lies over, and stands up again
    let f = rig.bone("flame");
    let (a, b) = (stir(c * 1.9, s ^ 1), stir(c * 1.4, s ^ 2));
    p.turn(f, Vec3::X, 16.0 + 12.0 * a);
    p.turn(f, Vec3::Z, 14.0 * b);
    p.grow[f as usize] = Vec3::new(1.0 + 0.16 * stir(c * 7.0, s ^ 3), 1.0 + 0.24 * stir(c * 4.3, s ^ 4), 1.0 + 0.16 * stir(c * 6.1, s ^ 5));
    p.lamp[lamp_on(rig, "glow.flare")] *= 0.80 + 0.20 * stir(c * 5.0, s ^ 6);
    // ---- she breathes below; the lids lift with it by a hair, and rattle
    let q = 0.5 - 0.5 * (beat(n) * TAU / 8.0).cos();
    let rattle = |i: u64| (0.7 * q + 0.5 * stir(c * 9.0, s ^ (10 + i)).max(0.0) * q).max(0.0);
    p.turn(rig.bone("wing.l"), Vec3::NEG_Z, rattle(0));
    p.turn(rig.bone("wing.r"), Vec3::Z, rattle(1));
    p.lamp[lamp_on(rig, "glow.throat")] *= 0.30 + 0.30 * q;
    for (i, t) in ["tell.u", "tell.d"].into_iter().enumerate() { p.turn(rig.bone(t), Vec3::X, 14.0 + 0.8 * stir(c * 0.9, s ^ (20 + i as u64))); }
    berth_lives(rig, p, n);
}

/// The two wings go up or come down together: 0 shut .. 1 open.
fn wings(s: &mut Score, rig: &Rig, t: f32, long: f32, open: f32, e: Ease) -> f32 {
    s.go(rig.bone("wing.l"), Dof::RZ, t, long, -74.0 * open, e);
    s.go(rig.bone("wing.r"), Dof::RZ, t, long, 74.0 * open, e);
    s.go(rig.bone("tell.u"), Dof::RX, t, long, -28.0 * open, e);
    t + long
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = Berth::of(rig);
    if j.has & Part::Torso.bit() == 0 { d.none(&mut s); s.end(4.0); return s.done(); }
    let talks = j.awake && j.has & Part::Head.bit() != 0;
    // ---- up over the edge, looking at her; and there they are turned round, to the town
    let t = d.comes(&mut s, rig, j, secs(3.0), &COMES, [180.0, 0.0], Ease::Oil);
    d.sways(&mut s, t, 6.0);
    s.sees(0, 0.0, Some(Spot::at([0.0, 6.4, 2.4])));
    s.sees(0, t - 0.8, Some(Spot::at([-30.0, -22.0, -60.0])));
    s.hum(0.0, secs(8.0), "arm.on.mill.fan", Spot::at([0.0, 7.4, 2.4]), 0.35, 0.6);
    if talks { s.say(t + 0.3, Voice::Victim, "town"); }
    if j.option == 1 { not_today(&mut s, rig, &d, t, talks); return s.done(); }
    let (piece, traps) = (d.piece, [(rig.bone("trap.l"), 1.0f32), (rig.bone("trap.r"), -1.0)]);
    // (it stands open before they are over the edge)
    let e = wings(&mut s, rig, t - secs(2.7), secs(1.5), 1.0, Ease::Oil);
    s.sound(t - secs(2.7), "arm.mill.lid", Spot::at([0.0, RIM, 0.0]), 0.7, 0.6);
    s.hum(t - secs(2.7), secs(1.5), "arm.on.mill.winch", Spot::at([0.0, RIM, 0.5]), 0.5, 0.8);
    s.fx(t - secs(2.3), 2.6, Fx::Smoke, Spot::at([0.0, RIM + 0.1, 0.0]), [0.0, 1.0, 0.3], 1.1);
    s.lamp(lamp_on(rig, "glow.throat"), t - secs(2.4), 1.2, 1.8);
    // ---- down, till they stand on it
    let g = secs(6.0);
    s.go(piece, Dof::Y, g.max(e), secs(3.5), -down(j.tall), Ease::Oil);
    let low = g.max(e) + secs(3.5);
    s.hum(low - secs(3.5), secs(3.5), "arm.on.mill.winch", Spot::at([0.0, HIGH + 0.9, 0.0]), 0.6, 0.9);
    s.sees(0, low - secs(2.4), Some(Spot::at([0.0, LID, -0.2])));
    if talks { s.say(low - secs(1.6), Voice::Victim, "warm"); }
    s.sound(low, "arm.mill.set", Spot::at([0.0, LID, 0.0]), 0.5, 0.8);
    // ---- let go of: they stand by themselves. The frame goes up without them, and home
    let k = j.tall / 1.65;
    let deep = match rig.at("dock.seat") { Spot::On(_, at) => at.z, _ => 0.0 };
    let stand = Spot::at([0.0, LID + 0.772 * k + 0.02, deep]);
    let mut t = low + 0.2;
    s.floor(0, low, Some(Spot::at([0.0, LID, 0.0])));
    for (w, p) in [(J::AnkleL, Part::LegL), (J::AnkleR, Part::LegR), (J::WristL, Part::ArmL), (J::WristR, Part::ArmR)] {
        if j.has & p.bit() != 0 { d.lets_go(&mut s, 0, w, t); }
        if matches!(w, J::AnkleL | J::AnkleR) && j.has & p.bit() != 0 { let x = if w == J::AnkleL { -0.09 } else { 0.09 }; s.pin(0, w, t + 0.2, 0.35, Spot::at([x * k, LID + 0.085 * k, deep]), 1.0, Ease::Soft); }
        t += 0.26;
    }
    s.seat(0, low + 0.4, 0.9, stand, Quat::IDENTITY, Ease::Soft);
    // (it rolls back a little first, on its piece of the rail, or it would go up through them)
    s.go(d.frame, Dof::Z, t + 0.1, 0.7, 0.50, Ease::Soft);
    let up = t + 0.75;
    s.go(d.frame, Dof::Z, up + secs(2.6), 0.6, 0.0, Ease::Soft);
    s.go(piece, Dof::Y, up, secs(2.5), 0.0, Ease::Oil);
    s.hum(up, secs(2.5), "arm.on.mill.winch", Spot::at([0.0, HIGH + 0.9, 0.0]), 0.5, 1.1);
    s.sees(0, up + 0.4, Some(Spot::on(d.frame, [0.0, -1.0, 0.0])));
    s.fight(0, up, 0.8, if j.awake { 0.35 + 0.5 * j.fight } else { 0.0 });
    // ---- the one: on the beat, when there is nothing between its two halves any more. Then the frame can go home, over it
    let shut = next(j, up + secs(4.0), 4.0, 0.0);
    let o = d.rolls(&mut s, shut + secs(0.5), secs(3.0), &GOES, [0.0, -92.0], Ease::In);
    d.is_sent_off(&mut s, o);
    // (whoever is taller than it is high in there goes down on their heels before the lid comes)
    let stoops = ((j.tall - 2.0) / 0.9).clamp(0.0, 1.0);
    if stoops > 0.0 {
        s.fold(0, shut - secs(2.4), secs(1.0), 0.30 + 0.55 * stoops, Ease::Soft);
        s.seat(0, shut - secs(2.4), secs(1.0), Spot::at([0.0, LID + 0.772 * k * (1.0 - 0.62 * stoops) + 0.02, deep + 0.10 * stoops]), Quat::IDENTITY, Ease::Soft);
    }
    s.sees(0, shut - secs(1.2), Some(Spot::at([0.0, 9.0, -2.0])));
    if talks { s.say(shut - secs(1.3), Voice::Victim, "dark"); }
    s.cue(shut - secs(1.0), What::Dread(1.0));
    wings(&mut s, rig, shut - secs(1.4), secs(1.4), 0.0, Ease::In);
    if s.dice.chance(0.45) {
        // (it jumps up once more by a hand's breadth)
        wings(&mut s, rig, shut, 0.10, 0.07, Ease::Out);
        wings(&mut s, rig, shut + 0.10, 0.12, 0.0, Ease::In);
        s.sound(shut + 0.22, "arm.mill.lid", Spot::at([0.0, RIM + 0.2, 0.0]), 0.6, 0.8);
    }
    s.sound(shut, "arm.mill.door_steel", Spot::at([0.0, RIM + 0.2, 0.0]), 1.0, 0.7);
    s.cue(shut, What::Jolt(0.3));
    s.fx(shut, 0.6, Fx::Dust, Spot::at([0.0, RIM + 0.1, -1.4]), [0.0, 0.3, -1.0], 1.2);
    // ---- and then the other
    let open = shut + secs(2.0);
    for (i, h) in [0.35f32, 0.9, 1.3].into_iter().enumerate() { if j.awake && s.dice.chance(0.3 + 0.7 * j.fight) { s.sound(shut + secs(h), "arm.mill.knock", Spot::at([0.2, 2.0, -1.2]), 0.5, 0.8 + 0.1 * i as f32); } }
    // (its two halves do not always let go together: then whoever stands there has one foot on nothing first)
    let (sticks, late) = (s.dice.int(0, 1) as usize, if s.dice.chance(0.45) { s.dice.range(0.22, 0.34) } else { 0.0 });
    for (i, (b, o)) in traps.into_iter().enumerate() { s.go(b, Dof::RZ, open + if i == sticks { late } else { 0.0 }, 0.22, o * 86.0, Ease::Drop); s.go(b, Dof::RZ, open + secs(2.0), secs(1.4), 0.0, Ease::Oil); }
    if late > 0.0 { s.sound(open + late, "arm.mill.flapdown", Spot::at([0.0, LID, 0.0]), 0.6, 0.75); }
    s.go(rig.bone("tell.d"), Dof::RX, open - 0.1, 0.2, -28.0, Ease::Hit);
    s.go(rig.bone("tell.d"), Dof::RX, open + secs(3.3), 0.2, 0.0, Ease::Hit);
    s.sound(open, "arm.mill.clang", Spot::at([0.0, LID, 0.0]), 0.8, 0.6);
    for (i, (w, p)) in [(J::AnkleR, Part::LegR), (J::AnkleL, Part::LegL)].into_iter().enumerate() { if j.has & p.bit() != 0 { s.pin(0, w, open + if i == sticks { late } else { 0.0 }, 0.05, Spot::at([0.0, LID, 0.0]), 0.0, Ease::Line); } }
    s.floor(0, open + late, None);
    s.seat(0, open + late + 0.05, 0.50, Spot::at([0.0, -1.6, deep]), Quat::IDENTITY, Ease::Drop);
    s.deed(open + late + 0.40, Deed::Melt(1.0));
    s.sound(open + late + 0.55, "arm.mill.far.fall", Spot::at([0.0, -2.0, 0.0]), 0.7, 0.8);
    // ---- it is seen from the street: the flame stands up
    let (flame, flare) = (rig.bone("flame"), lamp_on(rig, "glow.flare"));
    let f = open + secs(1.0);
    let high = s.dice.range(1.2, 1.8);
    s.go(flame, Dof::Long, f, 0.35, high, Ease::Out);
    s.go(flame, Dof::Wide, f, 0.35, 0.7, Ease::Out);
    s.go(flame, Dof::Long, f + 1.8, 2.6, 0.0, Ease::Soft);
    s.go(flame, Dof::Wide, f + 1.8, 2.6, 0.0, Ease::Soft);
    s.lamp(flare, f, 0.3, 1.9);
    s.lamp(flare, f + 1.8, 2.6, 1.0);
    s.sound(f, "arm.mill.roar", Spot::at([0.0, 7.9, 2.4]), 0.9, 1.1);
    s.fx(f, 2.4, Fx::Fire, Spot::at([0.0, 7.8, 2.46]), [0.0, 1.0, 0.2], 1.6);
    for (i, w) in [("wing.l", -1.0f32), ("wing.r", 1.0)].into_iter().enumerate() { let b = rig.bone(w.0); for k in 0..4 { s.go(b, Dof::RZ, f + 0.18 * k as f32 + 0.05 * i as f32, 0.09, w.1 * (4.0 - k as f32), Ease::Out); s.go(b, Dof::RZ, f + 0.18 * k as f32 + 0.05 * i as f32 + 0.09, 0.08, 0.0, Ease::In); } }
    s.sound(f + 0.1, "arm.mill.chatter", Spot::at([0.0, RIM + 0.2, 0.0]), 0.6, 0.6);
    s.say(f + 1.0, Voice::Watcher, "gone");
    s.lamp(lamp_on(rig, "glow.throat"), open + secs(3.0), 1.5, 1.0);
    s.sound(open + secs(3.4), "arm.mill.latch", Spot::at([0.0, LID, 0.0]), 0.6, 0.7);
    s.end((open + secs(5.0)).max(secs(28.0)));
    s.done()
}
/// The lid lifts by a hand's breadth and stops. Twice; and then it is told that there is somebody whom she does not take.
fn not_today(s: &mut Score, rig: &Rig, d: &Berth, t: f32, talks: bool) {
    let mut q = t + 0.2;
    for i in 0..s.dice.int(2, 4) as usize {
        let v = [0.10f32, 0.07, 0.05, 0.03][i];
        q = wings(s, rig, q, 0.5, v, Ease::Notch(2));
        s.sound(q - 0.1, "arm.mill.stall", Spot::at([0.0, RIM, 0.0]), 0.6, 0.8 + 0.1 * i as f32);
        s.fx(q, 0.7, Fx::Smoke, Spot::at([0.4, RIM + 0.1, -1.0]), [0.2, 0.7, -0.6], 0.6);
        q = wings(s, rig, q + 0.35, 0.18, 0.0, Ease::In);
        s.sound(q, "arm.mill.lid", Spot::at([0.0, RIM, 0.0]), 0.45, 0.8);
        q += 0.5 + 0.4 * i as f32;
        if i == 1 && talks { s.say(q - 0.3, Voice::Victim, "stuck"); }
    }
    s.sees(0, t + 1.2, Some(Spot::at([0.0, RIM, -0.4])));
    s.sound(q + 0.4, "arm.mill.bell_line", Spot::at([-1.9, 2.2, -1.5]), 0.5, 1.1);
    let g = (q + 0.9).max(secs(14.0));
    s.sees(0, g, Some(Spot::at([20.0, 0.0, -30.0])));
    let e = d.rolls(s, g, secs(3.6), &GOES, [0.0, -92.0], Ease::In);
    d.takes_away(s, rig, e);
    s.end(secs(20.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As long as the lid over somebody is not shut, what they stand on does not open. While it opens and while it shuts there is nothing between its halves; and the frame goes home over it, when it is shut.
    #[test]
    fn never_are_both_of_them_open() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        for (seed, tall) in [(1u64, 1.65f32), (2, 1.9), (3, 1.5), (4, 1.75)] {
            let s = score(&rig, &spec, &Job { seed, has: 63, tall, awake: true, ..Default::default() });
            let at = |d: Deed| s.cues.iter().find(|c| c.what == What::Deed(d)).expect("it is done").t;
            assert!(at(Deed::Melt(1.0)) < at(Deed::Frame(0)));
            let (wing, trap, d) = (rig.bone("wing.l"), rig.bone("trap.l"), Berth::of(&rig));
            let mut t = 0.0;
            while t < s.long {
                let (a, b) = (s.now(wing, Dof::RZ, t).abs(), s.now(trap, Dof::RZ, t).abs());
                assert!(a < 5.5 || b < 0.5, "{seed}: at {t} both are open: {a} {b}");
                let (up, out) = (s.now(d.piece, Dof::Y, t), s.now(d.frame, Dof::X, t));
                assert!(!(5.5..73.5).contains(&a) || up > -0.02, "{seed}: at {t} the lid moves, and they are {up} below the rail");
                assert!(out < 0.3 || a < 5.5, "{seed}: at {t} the frame goes away through the lid: {a}");
                t += 0.1;
            }
        }
    }
}
