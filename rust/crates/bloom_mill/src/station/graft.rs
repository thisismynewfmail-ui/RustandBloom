//! A glasshouse, and in it a gardener's bench that has taken root. Over it hang, like baskets of flowers, the things that heads are wanted for: a till, a lantern, a signal, a lock for a
//! door, a question post, a terminal, a bell. Two hands of cream enamel take one down, pull five roots out of somebody's neck, plant them in it, pour the pitch round them, and
//! press it down with the thumbs. With every root that takes, the thing jerks. On the sill stand cuttings. (-28; runs it: staff)
//!
//! `Job::kind`: 0 till, 1 lamp, 2 signal, 3 door box, 4 post, 5 terminal, 6 bell. Who 0 is the head, by the robin; for `out` who 0 comes in along the bench, in the thing.
//!
//! * `pot`: into what has been ordered: `Fit(0)`, and away along the bench: `Pass(1)`.
//! * `works`: into an iron fist of the house's own: `Fit(1)`, `Pass(1)`. Thing 0 is an arm that lies there: the first turn is made on somebody.
//! * `two`: two things on the same roots, the one that has been ordered and a lamp (a bell, if it was a lamp): `Fit(2)`, `Pass(1)`.
//! * `out`: pitch off, roots out, all but one: `Serve(0)`, and by the robin: `Pass(0)`.
//!
//! `out.0`: the ring of cups; `out.1`: the finished thing, along the bench at -x: to the Store. `done.0` .. `done.2`: pots on the sill where finished ones may wait and talk, if the house has any
//! (where their necks end).

use super::vault::{cord, hand, idles, lamp_of, left_alone, limb, soft, toss, turn_of};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Rig, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "graft",
    name: "the potting shed",
    sort: Sort::Station,
    room: [5.8, 4.8, 5.0],
    options: &[
        Choice { id: "pot", name: "Pot", about: "Into what has been ordered. With every root the thing jerks.", takes: takes::HEAD },
        Choice { id: "works", name: "For the house", about: "Into one of our own. The first turn is made on somebody.", takes: takes::HEAD },
        Choice { id: "two", name: "Two pots", about: "Two machines on the same roots: when the one is asked, the other answers.", takes: takes::HEAD },
        Choice { id: "out", name: "Take out", about: "Pitch chipped off, roots pulled. One stays behind.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [1.9, 20.0, 7.0, 6.6],
};

/// The top of the bench, the middle of the round table on it, how high a thing is that stands there, and where the neck ends of whoever has been planted in it.
const TOP: f32 = 0.88;
const TABLE: P3 = [0.0, 0.91, 0.12];
const HIGH: f32 = 0.40;
const NECK: f32 = HIGH + 0.225;
/// Where the robin has its middle, and where a neck ends there.
const ROBIN: P3 = [1.78, 0.95, -1.02];
const CUP: P3 = [ROBIN[0], ROBIN[1] + robin::NECK, ROBIN[2] - robin::R];
/// Where the things hang: the upper end of the hook, and how far below it a thing has its foot.
const HANGS: [[f32; 4]; 7] = [[-1.98, 3.62, 1.10, 1.52], [-1.30, 3.86, 1.34, 1.44], [-0.62, 3.70, 1.02, 1.20], [0.70, 3.90, 1.36, 1.55], [1.34, 3.68, 1.04, 1.28], [2.02, 3.84, 1.30, 1.60], [0.04, 3.98, 1.52, 1.42]];
/// So many roots, so many links to each.
const ROOTS: usize = 6;
const LINKS: usize = 6;
/// Where they go in, round the rim of a thing.
fn port(i: usize) -> Vec3 {
    let a = (i as f32 + 0.5) / ROOTS as f32 * TAU;
    Vec3::new(a.sin() * 0.115, HIGH + 0.012, -a.cos() * 0.115)
}
/// And how they hang from a neck.
fn hangs(i: usize) -> Vec3 {
    let a = (i as f32 + 0.5) / ROOTS as f32 * TAU;
    Vec3::new(a.sin() * 0.075, -0.50 - 0.035 * ((i * 5) % 4) as f32, -a.cos() * 0.075)
}

// ------------------------------------------------------------------------------------------------ building it

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let sky = if black { ([0.95, 0.20, 0.12], [0.45, 0.62, 0.95]) } else { ([0.46, 0.62, 0.40], [0.50, 0.66, 0.52]) };
    let mut d = k.dice.fork("glass");
    // ---- a glasshouse that leans against the wall: iron bars, and between them panes nobody has cleaned
    let bow = [[0.35f32, 2.30f32], [1.15, 2.30], [2.0, 2.30], [2.85, 2.24], [3.55, 2.04], [4.12, 1.62], [4.50, 1.02], [4.70, 0.32], [4.66, -0.42]];
    k.stand([0.0, 0.0, 2.32], [5.7, 0.35, 0.24], S::FIREBRICK.lit(0.8));
    for i in 0..5 {
        let x = -2.76 + 1.38 * i as f32;
        for w in bow.windows(2) { k.beam([x, w[0][0], w[0][1]], [x, w[1][0], w[1][1]], if i % 4 == 0 { 0.09 } else { 0.06 }, 0.10, S::BLACK_IRON); }
        k.talon([x, bow[8][0], bow[8][1]], [0.0, -0.35, -1.0], [0.0, -1.0, 0.1], 0.46, 0.05, S::BLACK_IRON);
    }
    for (i, q) in bow.iter().enumerate() { k.beam([-2.76, q[0], q[1]], [2.76, q[0], q[1]], 0.045, 0.045, if i == 5 { S::RUSTED } else { S::BLACK_IRON }); }
    for i in 0..4 { for (j, w) in bow.windows(2).enumerate() {
        let (x0, x1) = (-2.76 + 1.38 * i as f32 + 0.03, -2.76 + 1.38 * (i + 1) as f32 - 0.03);
        let out = Vec3::new(0.0, -(w[1][1] - w[0][1]).abs() - 0.1, -1.0);
        let what = d.f();
        // (some are gone, one or two have been boarded up)
        if what < 0.10 + 0.05 * s.variant as f32 && j > 1 { continue; }
        let m = if what > 0.93 { S::PLATE_RUST } else { let g = if j < 2 { 0.05 } else { d.range(0.10, 0.30) }; S::GLASS.dyed(if black { if d.chance(0.3) { 0x7A1C12 } else { 0x24405C } } else { 0x5E7A4A }, 0.45).lit(d.range(0.55, 1.0)).run(0.7).glow(g) };
        let q = |x: f32, p: [f32; 2]| Vec3::new(x, p[0], p[1] + 0.02);
        // two panes, one over the other half of it
        let mid = (x0 + x1) * 0.5;
        k.quad([q(x0, w[1]), q(x0, w[0]), q(mid - 0.012, w[0]), q(mid - 0.012, w[1])], Some(out), m);
        if !(what > 0.80 && what < 0.86) { k.quad([q(mid + 0.012, w[1]), q(mid + 0.012, w[0]), q(x1, w[0]), q(x1, w[1])], Some(out), m); }
    } }
    k.lamp([-1.4, 3.3, 1.4], sky.0, 3.6);
    k.lamp([1.5, 2.6, 1.7], sky.1, 3.2);
    // ---- what has grown up the bars
    for (x, w, far) in [(-2.72f32, 0.05f32, 8usize), (2.70, 0.06, 7), (-1.36, 0.032, 5), (1.40, 0.030, 6), (0.02, 0.026, 4)] {
        let path: Vec<(Vec3, f32)> = (0..=far).map(|i| { let q = bow[i]; let u = i as f32 / far as f32; (Vec3::new(x + 0.10 * (i as f32 * 2.1 + x).sin(), if i == 0 { 0.0 } else { q[0] }, q[1] - 0.10 - 0.05 * (i as f32 * 1.7).cos()), w * (1.0 - 0.75 * u)) }).collect();
        k.gut(&path, 6, bone);
        for i in 2..far { let p = path[i].0; k.gut(&[(p, w * 0.45), (p + Vec3::new(0.22 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.16, -0.05), w * 0.30), (p + Vec3::new(0.40 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.12, -0.16), w * 0.10)], 5, bone); }
    }
    // ---- the bench: hide nailed over planks, and legs that went down into the floor a long time ago and came up again
    k.stand([0.0, TOP - 0.11, 0.27], [3.7, 0.07, 1.26], S::PLATE_DARK);
    k.stand([0.0, TOP - 0.04, 0.27], [3.66, 0.04, 1.22], S::HIDE).draw(F::Top, |t, d| { for _ in 0..60 { let (u, v) = (d.int(2, t.w - 3), d.int(2, t.h - 3)); let r = d.int(1, 3); for a in 0..r { for b in 0..r { t.lift(u + a, v + b, -1.6); } } } });
    k.beam([-1.83, TOP - 0.06, -0.355], [1.83, TOP - 0.06, -0.355], 0.035, 0.09, S::BRASS);
    for i in 0..11 {
        let x = -1.6 + 0.32 * i as f32 + d.range(-0.06, 0.06);
        let z = if i % 2 == 0 { -0.18 } else { 0.62 };
        let (ox, oz) = (d.range(-0.35, 0.35), if i % 2 == 0 { d.range(-0.55, -0.10) } else { d.range(0.0, 0.45) });
        let w = d.range(0.045, 0.085);
        k.gut(&[(Vec3::new(x, TOP - 0.08, z), w * 1.25), (Vec3::new(x + ox * 0.1, 0.62, z + oz * 0.05), w * 0.85), (Vec3::new(x + ox * 0.35, 0.33, z + oz * 0.25), w * 0.95), (Vec3::new(x + ox * 0.7, 0.10, z + oz * 0.6), w * 0.8), (Vec3::new(x + ox * 1.2, 0.035, z + oz), w * 0.6), (Vec3::new(x + ox * 1.9, 0.03, z + oz * 1.5), w * 0.35), (Vec3::new(x + ox * 2.4, 0.0, z + oz * 1.8), w * 0.12)], 6, if i % 4 == 3 { S::SINEW_DARK } else { bone });
    }
    k.tendons([0.0, TOP - 0.10, 0.30], [-1.2, 0.02, 0.9], [1.2, 0.02, 0.9], 7, 0.020, S::SINEW);
    k.block([0.0, 0.0, 0.27], [3.7, 1.0, 1.26]);
    k.block([0.0, 0.0, 2.2], [5.7, 1.4, 0.5]);
    // ---- the sill, and what is being raised on it
    k.stand([0.0, 1.28, 2.02], [5.4, 0.05, 0.40], S::PLATE_DARK);
    for x in [-2.5f32, -0.9, 0.9, 2.5] { k.gut(&[(Vec3::new(x, 1.27, 1.90), 0.035), (Vec3::new(x, 1.05, 2.02), 0.028), (Vec3::new(x, 0.85, 2.22), 0.040)], 6, bone); }
    let small = k.cast(|k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.078, 0.10], [0.090, 0.105], [0.090, 0.135], [0.074, 0.135], [0.070, 0.115]], 8, S::RUSTED.lit(1.25)); k.tube([0.0, 0.10, 0.0], [0.0, 0.118, 0.0], 0.072, 8, S::OIL); });
    for (i, x) in [-2.0f32, -1.55, -1.08, -0.62, -0.14, 0.40, 0.84, 1.22].into_iter().enumerate() { k.put_at(&small, [x, 1.305, 2.0 + 0.03 * (i % 3) as f32 - 0.03], [0.0, i as f32 * 37.0, 0.0]); if i % 3 == 1 { k.cube([x + 0.03, 1.35, 1.90], [0.05, 0.09, 0.008], S::ENAMEL); } }
    for (i, x) in [-1.55f32, -0.62, 0.84].into_iter().enumerate() {
        // (cuttings: they have taken)
        let palm = k.part(&format!("sprout{i}"), [x, 1.41, 2.0 + 0.03 * ((i * 2 + 1) % 3) as f32 - 0.03], |k| { k.loft(&[([0.0, 0.0, 0.0], [0.045, 0.045], 2.2), ([0.0, 0.06, 0.0], [0.080, 0.040], 2.8), ([0.0, 0.105, 0.0], [0.088, 0.036], 3.2)], [0.0, 1.0, 0.0], 7, S::SHELL).band(F::Skin, -0.03, 0.03, S::OIL); });
        k.on(palm, |k| { k.part(&format!("sprout{i}.f"), [0.0, 0.10, 0.0], |k| { for (j, l) in [0.050f32, 0.064, 0.060, 0.046].into_iter().enumerate() { let x = -0.033 + 0.022 * j as f32; k.gut(&[(Vec3::new(x, 0.0, 0.0), 0.0105), (Vec3::new(x * 1.1, l * 0.55, -0.006), 0.0100), (Vec3::new(x * 1.15, l, -0.022), 0.0088), (Vec3::new(x * 1.15, l * 1.22, -0.044), 0.005)], 5, S::SHELL); } }); });
    }
    for (i, p) in DONE.into_iter().enumerate() {
        k.stand([p[0], 1.305, p[2]], [0.34, 0.16, 0.30], [S::ENAMEL_GREEN, S::PLATE_DARK, S::ENAMEL_RED][i]);
        k.lathe([p[0], 1.46, p[2]], [0.0, 1.0, 0.0], &[[0.12, 0.0], [0.155, 0.13], [0.17, 0.135], [0.17, 0.17], [0.145, 0.17], [0.14, 0.15]], 9, S::RUSTED.lit(1.25));
        k.tube([p[0], 1.58, p[2]], [p[0], p[1] - 0.012, p[2]], 0.142, 9, S::OIL);
        k.socket(&format!("done.{i}"), p, [0.0, 1.0, 0.0]);
    }
    // ---- a board with switches: what is asked of them, and a bell and a lamp to answer with
    k.cube([-1.30, 1.90, 2.16], [0.92, 0.58, 0.08], S::ENAMEL).panel(F::Front, 0.03).draw(F::Front, |t, _| { t.write(3, 2, "LEFT RIGHT", 1, [60, 40, 30, 255]); });
    for i in 0..5 { k.part(&format!("switch{i}"), [-1.62 + 0.16 * i as f32, 1.84, 2.11], |k| { k.cube([0.0, 0.0, 0.0], [0.05, 0.09, 0.02], S::IRON); k.gut(&[(Vec3::new(0.0, 0.0, -0.01), 0.014), (Vec3::new(0.0, 0.055, -0.065), 0.011), (Vec3::new(0.0, 0.075, -0.085), 0.017)], 5, S::BRASS); }); }
    // ---- the stove: pitch, kept warm
    k.moved(STOVE.into(), |k| {
        for a in [0.4f32, 2.5, 4.6] { k.gut(&[(Vec3::new(a.sin() * 0.13, 0.0, a.cos() * 0.13), 0.020), (Vec3::new(a.sin() * 0.20, -0.35, a.cos() * 0.20), 0.016), (Vec3::new(a.sin() * 0.24, -STOVE[1], a.cos() * 0.24), 0.020)], 5, S::BLACK_IRON); }
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.06, 0.0], [0.15, 0.02], [0.15, 0.05], [0.10, 0.055]], 9, S::IRON);
        for i in 0..7 { let a = i as f32 / 7.0 * TAU; k.cone([a.sin() * 0.095, 0.0, a.cos() * 0.095], [a.sin() * 0.085, 0.045, a.cos() * 0.085], 0.014, 0.003, 4, S::LAMP_COLD); }
        k.lamp([0.0, 0.03, -0.05], [0.30, 0.55, 1.0], 1.1);
    });
    k.part("kettle", [STOVE[0], STOVE[1] + 0.045, STOVE[2]], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.12, 0.0], [0.165, 0.05], [0.170, 0.13], [0.150, 0.20], [0.150, 0.215], [0.130, 0.215], [0.125, 0.19]], 10, S::SOOTED);
        k.tube([0.0, 0.17, 0.0], [0.0, 0.192, 0.0], 0.128, 10, S::OIL);
        k.gut(&[(Vec3::new(0.14, 0.13, 0.0), 0.030), (Vec3::new(0.22, 0.19, 0.0), 0.022), (Vec3::new(0.27, 0.22, 0.0), 0.017)], 6, S::SOOTED);
        k.gut(&[(Vec3::new(0.0, 0.205, 0.145), 0.011), (Vec3::new(0.0, 0.33, 0.105), 0.010), (Vec3::new(0.0, 0.365, 0.0), 0.013), (Vec3::new(0.0, 0.33, -0.105), 0.010), (Vec3::new(0.0, 0.205, -0.145), 0.011)], 5, S::IRON);
        k.socket("spout", [0.28, 0.22, 0.0], [0.6, -0.8, 0.0]);
    });
    // ---- the round table, and on it a flowerpot in two halves
    let table = k.part("table", TABLE, |k| {
        k.lathe([0.0, -0.03, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.44, 0.0], [0.47, 0.012], [0.47, 0.03], [0.0, 0.034]], 16, S::STEEL).clad(F::Top, S::TREAD);
        for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.bolt([a.sin() * 0.42, 0.0, a.cos() * 0.42], [0.0, 1.0, 0.0], 0.016, S::BRASS); }
    });
    // ---- a rail along the ridge, and the things that hang from it, each on a hook and three chains
    k.beam([-2.70, 4.02, 1.28], [2.70, 4.02, 1.28], 0.07, 0.09, S::RUSTED);
    for x in [-2.6f32, 0.0, 2.6] { k.beam([x, 4.02, 1.28], [x, 4.30, 1.45], 0.05, 0.05, S::BLACK_IRON); }
    for (i, h) in HANGS.into_iter().enumerate() {
        k.beam([h[0], h[1] - 0.01, h[2]], [h[0], 4.0, 1.28], 0.022, 0.022, S::IRON);
        let hang = k.part(&format!("hang{i}"), [h[0], h[1], h[2]], |k| {
            let y = -(h[3] - HIGH - 0.02);
            k.tube([0.0, 0.03, 0.0], [0.0, -0.10, 0.0], 0.012, 5, S::STEEL);
            for j in 0..3 { let a = j as f32 / 3.0 * TAU + 0.5; k.beam([0.0, -0.08, 0.0], [a.sin() * 0.17, y, a.cos() * 0.17], 0.010, 0.010, S::STEEL); }
            // (a tag: who has ordered it)
            k.cube([0.03, -0.17, -0.02], [0.07, 0.10, 0.006], S::ENAMEL);
        });
        k.on(hang, |k| { let b = k.bone(&format!("fit{i}"), [0.0, -h[3], 0.0]); k.on(b, |k| fitting(k, i, black)); });
    }
    let own = k.bone("fit7", [1.24, TOP, 0.10]);
    k.on(own, |k| fitting(k, 7, black));
    k.on(table, |k| {
        for (n, x) in [("half.l", -1.0f32), ("half.r", 1.0)] {
            k.part(n, [0.0, 0.006, 0.0], |k| {
                // five staves of a shell, open at the middle
                for i in 0..5 {
                    let (a, b) = ((i as f32 / 5.0 * PI) + 0.02, ((i + 1) as f32 / 5.0 * PI) - 0.02);
                    let p = |a: f32, r: f32, y: f32| [x * a.sin() * r, y, -a.cos() * r];
                    let c = [p(a, 0.150, 0.0), p(b, 0.150, 0.0), p(b, 0.176, 0.0), p(a, 0.176, 0.0), p(a, 0.178, 0.20), p(b, 0.178, 0.20), p(b, 0.204, 0.20), p(a, 0.204, 0.20)];
                    k.hull(c, S::RUSTED.lit(1.35));
                    let c = [p(a, 0.176, 0.175), p(b, 0.176, 0.175), p(b, 0.222, 0.175), p(a, 0.222, 0.175), p(a, 0.178, 0.215), p(b, 0.178, 0.215), p(b, 0.224, 0.215), p(a, 0.224, 0.215)];
                    k.hull(c, S::RUSTED.lit(1.5));
                }
                k.gut(&[(Vec3::new(x * 0.20, 0.09, 0.03), 0.018), (Vec3::new(x * 0.26, 0.12, 0.0), 0.016), (Vec3::new(x * 0.20, 0.14, -0.04), 0.014)], 5, S::IRON);
            });
        }
        k.part("pitch", [0.0, 0.006, 0.0], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.145, 0.0], [0.172, 0.150], [0.165, 0.170], [0.100, 0.186], [0.0, 0.190]], 10, S::OIL); for (a, r) in [(0.7f32, 0.11f32), (2.9, 0.13), (4.4, 0.10)] { k.lathe([a.sin() * r, 0.170, a.cos() * r], [0.0, 1.0, 0.0], &[[0.026, 0.0], [0.020, 0.013], [0.0, 0.017]], 6, S::OIL); } });
    });
    // ---- whatever is held up by its head, and what hangs out of its neck
    let bulb = k.bone("bulb", CUP);
    for i in 0..ROOTS {
        let q = hangs(i);
        let plug = k.on(bulb, |k| k.part(&format!("plug{i}"), q.into(), |k| { k.lathe([0.0, 0.040, 0.0], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.017, 0.010], [0.017, 0.032], [0.010, 0.040], [0.008, 0.066], [0.002, 0.074]], 6, S::BRASS); k.tube([0.0, 0.028, 0.0], [0.0, 0.020, 0.0], 0.0185, 6, [S::ENAMEL_RED, S::BLACK_IRON, S::WARNING, S::ENAMEL_GREEN, S::SHELL, S::COPPER][i]); }));
        cord(k, &format!("root{i}"), (bulb, [q.x * 0.45, 0.02, q.z * 0.45], [q.x * 0.5, -1.0, q.z * 0.5]), (plug, [0.0, 0.038, 0.0], [0.0, 1.0, 0.0]), 0.56, [0.0125, 0.0085], LINKS, 0.35, if i % 3 == 2 { S::COPPER } else if i % 2 == 0 { S::SINEW } else { S::SINEW_DARK });
    }
    // ---- a lamp over the work
    k.beam([0.34, 4.66, -0.44], [0.34, 4.68, 0.30], 0.06, 0.06, S::BLACK_IRON);
    let shade = k.part("shade", [0.34, 3.42, -0.46], |k| {
        k.lathe([0.0, 0.16, 0.0], [0.0, -1.0, 0.0], &[[0.035, 0.0], [0.06, 0.05], [0.10, 0.09], [0.30, 0.22], [0.315, 0.26]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        k.tube([0.0, -0.075, 0.0], [0.0, -0.13, 0.0], 0.17, 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER }.lit(1.1));
        k.lamp([0.0, -0.20, 0.0], if black { [0.62, 0.76, 0.95] } else { [0.92, 0.72, 0.46] }, 4.6);
    });
    k.cable("shade.wire", (0, [0.34, 4.64, -0.42]), (shade, [0.0, 0.15, 0.0]), 1.10, 0.012, S::HOSE);
    // ---- the hands. One holds by the crown, as one holds a seedling; the other does everything else
    limb(k, "hold", [1.36, TOP, 0.70], [0.0; 3], Size { upper: 1.16, fore: 1.16, heft: 0.135 }, Look::Clinic, Tool::Claw(4, 0.30), [0.62, 1.96, -0.05], [0.0, -1.0, -0.15]);
    limb(k, "plant", [-1.36, TOP, 0.70], [0.0; 3], Size { upper: 1.08, fore: 1.04, heft: 0.125 }, Look::Clinic, Tool::Hand(0.27), [-0.62, 1.62, -0.18], [0.35, -1.0, -0.25]);
    k.bare = true;
    k.beam([-0.42, 2.86, 2.28], [-0.42, 3.0, 1.34], 0.09, 0.09, S::BLACK_IRON);
    limb(k, "comb", [-0.42, 2.94, 1.30], [180.0, 0.0, 0.0], Size { upper: 0.86, fore: 0.84, heft: 0.085 }, Look::Insect, Tool::Brush(0.13), [-0.50, 2.05, 0.78], [0.2, -1.0, -0.35]);
    k.bare = false;
    robin::build(k, s, ROBIN);
    k.socket("out.1", [-2.86, TABLE[1], TABLE[2]], [-1.0, 0.0, 0.0]);
}
const DONE: [P3; 3] = [[-2.36, 1.625, 1.98], [2.34, 1.625, 1.98], [1.76, 1.625, 1.98]];
const STOVE: P3 = [-0.66, 1.02, 1.16];

/// Something a head is wanted for, from its foot up to the hole at the top, and what it has for limbs: `.a` and `.b` ([`STIRS`]).
fn fitting(k: &mut Bench, kind: usize, black: bool) {
    let name = |p: &str| format!("fit{kind}.{p}");
    let enamel = if black { S::PLATE_DARK } else { S::ENAMEL_GREEN };
    let rim = |k: &mut Bench| { k.lathe([0.0, HIGH - 0.05, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.165, 0.02], [0.165, 0.05], [0.0, 0.052]], 10, S::BRASS); };
    match kind {
        0 => {
            // a till
            k.stand([0.0, 0.0, 0.0], [0.46, 0.14, 0.40], enamel).panel(F::Sides, 0.02);
            k.taper([0.0, 0.14, 0.02], [0.44, 0.36], [0.0, 0.36, 0.07], [0.36, 0.22], enamel);
            for r in 0..3 { for c in 0..5 { k.tube([-0.14 + 0.07 * c as f32, 0.185 + 0.05 * r as f32, -0.140 + 0.030 * r as f32], [-0.14 + 0.07 * c as f32, 0.195 + 0.05 * r as f32, -0.168 + 0.030 * r as f32], 0.018, 6, S::ENAMEL); } }
            k.part(&name("a"), [0.0, 0.065, -0.02], |k| { k.cube([0.0, 0.0, 0.0], [0.40, 0.09, 0.33], S::IRON).clad(F::Top, S::HIDE); k.cube([0.0, 0.0, -0.178], [0.44, 0.115, 0.022], S::BRASS); k.tube([0.0, 0.0, -0.19], [0.0, 0.0, -0.215], 0.020, 6, S::STEEL); });
            k.part(&name("b"), [0.0, 0.35, 0.10], |k| { for (x, m) in [(-0.09f32, S::ENAMEL), (0.03, S::ENAMEL_RED)] { k.cube([x, 0.0, 0.0], [0.10, 0.11, 0.012], m); } });
        }
        1 => {
            // the top of a street lamp
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.16, 0.03], [0.075, 0.07], [0.060, 0.22], [0.095, 0.26], [0.095, 0.36]], 9, S::BLACK_IRON);
            for i in 0..4 { let a = i as f32 / 4.0 * TAU + PI * 0.25; let (sn, c) = a.sin_cos(); k.gut(&[(Vec3::new(sn * 0.07, 0.15, c * 0.07), 0.018), (Vec3::new(sn * 0.20, 0.20, c * 0.20), 0.014), (Vec3::new(sn * 0.21, 0.36, c * 0.21), 0.011), (Vec3::new(sn * 0.15, 0.40, c * 0.15), 0.008)], 5, S::BLACK_IRON); }
            k.part(&name("a"), [0.0, 0.23, -0.20], |k| { k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.02, 0.0], [0.09, 0.04], [0.10, 0.06]], 9, enamel); k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.055, 0.03], [0.025, 0.07]], 8, S::LAMP_AMBER); k.lamp([0.0, -0.05, -0.02], [1.0, 0.76, 0.42], 2.4); });
            k.part(&name("b"), [0.17, 0.17, 0.0], |k| { k.beam([0.0; 3], [0.02, -0.15, 0.0], 0.008, 0.008, S::STEEL); k.lathe([0.02, -0.15, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.018, 0.01], [0.012, 0.03]], 6, S::BRASS); });
        }
        2 => {
            // a signal
            k.stand([0.0, 0.0, 0.0], [0.26, 0.05, 0.26], S::PLATE_DARK);
            k.stand([0.0, 0.05, 0.02], [0.12, 0.32, 0.12], S::HAZARD);
            for (p, x) in [("a", -1.0f32), ("b", 1.0)] { k.part(&name(p), [x * 0.075, 0.27, -0.06], |k| { k.tube([0.0, 0.0, -0.03], [0.0, 0.0, 0.03], 0.034, 7, S::STEEL); k.taper([0.0, 0.02, -0.015], [0.055, 0.016], [0.0, -0.36, -0.015], [0.095, 0.016], S::ENAMEL_RED).band(F::Front, 0.10, 0.06, S::ENAMEL); k.cube([0.0, -0.33, -0.028], [0.03, 0.03, 0.02], S::LAMP_RED); }); }
        }
        3 => {
            // a box beside a door, that says who may come in
            k.stand([0.0, 0.0, 0.02], [0.42, 0.36, 0.24], S::PLATE_DARK).panel(F::Sides, 0.03).vents(F::Front, [0.06, 0.20], [0.12, 0.03], [0.0, 0.05], [1, 3], [8, 8, 9, 255]);
            k.both(|k| { k.gut(&[(Vec3::new(0.21, 0.03, -0.08), 0.014), (Vec3::new(0.245, 0.18, -0.12), 0.013), (Vec3::new(0.20, 0.34, -0.09), 0.010)], 5, S::BONE); });
            k.part(&name("a"), [0.02, 0.10, -0.115], |k| { k.tube([-0.06, 0.0, 0.0], [0.25, 0.0, 0.0], 0.022, 6, S::ROD); k.gut(&[(Vec3::new(0.02, 0.0, 0.0), 0.013), (Vec3::new(0.02, 0.01, -0.05), 0.012), (Vec3::new(0.02, 0.03, -0.075), 0.016)], 5, S::STEEL); });
            k.part(&name("b"), [0.08, 0.30, -0.105], |k| { k.cube([0.0, -0.035, 0.0], [0.15, 0.07, 0.012], S::BRASS); });
        }
        4 => {
            // a post that knows the way
            k.stand([0.0, 0.0, 0.0], [0.30, 0.04, 0.30], S::BLACK_IRON);
            k.taper([0.0, 0.04, 0.0], [0.24, 0.24], [0.0, 0.36, 0.0], [0.20, 0.20], S::BLACK_IRON);
            k.cube([0.0, 0.20, -0.118], [0.17, 0.22, 0.012], S::ENAMEL).draw(F::Front, |t, _| t.write(1, 1, "?", 1, [40, 26, 20, 255]));
            k.part(&name("a"), [-0.11, 0.29, -0.03], |k| { k.tube([0.0, 0.0, -0.03], [0.0, 0.0, 0.03], 0.030, 6, S::STEEL); k.gut(&[(Vec3::ZERO, 0.022), (Vec3::new(-0.02, -0.17, 0.0), 0.016), (Vec3::new(-0.02, -0.18, 0.0), 0.019), (Vec3::new(-0.01, -0.32, 0.0), 0.011), (Vec3::new(0.0, -0.36, 0.0), 0.004)], 5, S::BONE); });
            k.part(&name("b"), [0.0, 0.20, -0.130], |k| { k.cube([0.0, 0.035, 0.0], [0.008, 0.09, 0.008], S::ENAMEL_RED); });
        }
        5 => {
            // a terminal
            k.stand([0.0, 0.0, 0.02], [0.44, 0.10, 0.38], S::ENAMEL);
            k.stand([0.0, 0.10, 0.08], [0.40, 0.26, 0.22], S::ENAMEL).panel(F::Sides, 0.02);
            k.cube([-0.04, 0.24, -0.034], [0.26, 0.17, 0.014], if black { S::SCREEN_AMBER } else { S::SCREEN });
            k.part(&name("a"), [0.0, 0.105, -0.11], |k| { for r in 0..2 { for c in 0..8 { k.cube([-0.16 + 0.046 * c as f32, 0.010, -0.03 + 0.05 * r as f32], [0.034, 0.022, 0.034], S::BONE); } } });
            k.part(&name("b"), [0.13, 0.33, 0.06], |k| { k.cube([0.0, 0.05, 0.0], [0.11, 0.13, 0.006], S::ENAMEL).draw(F::Front, |t, _| for y in 1..t.h { for x in 0..t.w { if (x * 7 + y * 3) % 5 < 2 && y % 2 == 0 { t.lift(x, y, -2.5); } } }); });
        }
        6 => {
            // a bell, and what strikes it
            k.stand([0.0, 0.0, 0.0], [0.34, 0.05, 0.24], S::BLACK_IRON);
            k.both(|k| { k.gut(&[(Vec3::new(0.15, 0.04, 0.0), 0.022), (Vec3::new(0.17, 0.20, 0.0), 0.017), (Vec3::new(0.12, 0.33, 0.0), 0.018), (Vec3::new(0.0, 0.36, 0.0), 0.020)], 6, S::BLACK_IRON); });
            k.part(&name("a"), [0.0, 0.335, 0.0], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.045, 0.02], [0.062, 0.10], [0.078, 0.17], [0.110, 0.215], [0.112, 0.225]], 10, S::BRASS); k.tube([0.0, -0.10, 0.0], [0.0, -0.25, 0.0], 0.009, 5, S::IRON); k.lathe([0.0, -0.235, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.024, 0.015], [0.006, 0.035]], 6, S::STEEL); });
            k.part(&name("b"), [0.16, 0.24, -0.02], |k| { k.beam([0.0; 3], [0.02, 0.0, -0.13], 0.012, 0.012, S::STEEL); k.tube([0.05, 0.0, -0.13], [-0.03, 0.0, -0.13], 0.018, 6, S::IRON); });
        }
        _ => {
            // one of the house's own: a fist
            k.stand([0.0, 0.0, 0.04], [0.50, 0.12, 0.42], S::PLATE_DARK).band(F::Sides, 0.02, 0.05, S::HAZARD);
            k.taper([0.0, 0.12, 0.08], [0.42, 0.32], [0.0, 0.36, 0.06], [0.34, 0.26], S::PLATE_DARK).panel(F::Sides, 0.03);
            k.both(|k| { k.tube([0.16, 0.20, -0.13], [0.16, 0.20, 0.10], 0.05, 8, S::ROD); });
            for (p, x) in [("a", -1.0f32), ("b", 1.0)] {
                k.part(&name(p), [x * 0.19, 0.22, -0.17], |k| {
                    k.tube([0.0, 0.0, -0.06], [0.0, 0.0, 0.05], 0.052, 8, S::STEEL);
                    k.gut(&[(Vec3::ZERO, 0.046), (Vec3::new(x * 0.10, -0.03, -0.10), 0.044), (Vec3::new(x * 0.10, -0.05, -0.22), 0.040), (Vec3::new(-x * 0.02, -0.05, -0.33), 0.034), (Vec3::new(-x * 0.10, -0.05, -0.34), 0.012)], 6, S::BLACK_IRON);
                    k.teeth([x * 0.055, -0.05, -0.12], [x * 0.03, -0.05, -0.27], [-x, 0.0, 0.0], 4, 0.05, S::STEEL);
                });
            }
        }
    }
    rim(k);
}
/// What each thing does with its two limbs when it does anything: which way, how far, and how that sounds.
const STIRS: [[(Dof, f32, &str); 2]; 8] = [
    [(Dof::Z, -0.21, "arm.mill.drawer"), (Dof::Y, 0.060, "arm.mill.bell_one")],
    [(Dof::RX, 26.0, "arm.mill.relay"), (Dof::RZ, 38.0, "arm.mill.chain")],
    [(Dof::RZ, -96.0, "arm.mill.semaphore"), (Dof::RZ, 96.0, "arm.mill.semaphore")],
    [(Dof::X, 0.135, "arm.mill.latch"), (Dof::RX, 74.0, "arm.mill.unlatch")],
    [(Dof::RZ, -112.0, "arm.mill.clamp"), (Dof::RZ, 70.0, "arm.mill.tap")],
    [(Dof::Y, -0.012, "arm.mill.type"), (Dof::Y, 0.095, "arm.mill.paper")],
    [(Dof::RZ, 27.0, "arm.mill.bell_one"), (Dof::RX, -34.0, "arm.mill.tap")],
    [(Dof::RY, -30.0, "arm.mill.clamp"), (Dof::RY, 30.0, "arm.mill.clamp")],
];

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let b = |x: &str| rig.bone(x);
    let (c, seed) = (n.clock, n.seed as u64 ^ 0x6A);
    let alone = left_alone(n);
    let near = since(n.clocks.near, 1.4, 2.2);
    let eyes = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -4.0));
    // ---- the baskets hang and turn a little; whoever comes near is their sun: one after another they turn their faces to it
    for i in 0..7 {
        let h = HANGS[i];
        let q = b(HANG[i]);
        p.turn(q, Vec3::X, stir(c * 0.31, seed ^ i as u64) * 3.2);
        p.turn(q, Vec3::Z, stir(c * 0.27, seed ^ (10 + i as u64)) * 3.6);
        let lag = (h[0] + 2.0) * 0.22;
        let k = if n.clocks.near >= 0.0 { soft((n.clocks.near - lag) / 0.7) } else { near };
        let to = (eyes.x - h[0]).atan2(-(eyes.z - h[2])).to_degrees();
        let own = stir(c * 0.07, seed ^ (20 + i as u64)) * 34.0 + (i as f32 * 47.0) % 60.0 - 30.0;
        p.turn(q, Vec3::Y, own * (1.0 - k) - to * k);
        // (and every now and then one of them does the thing it is there for, though there is nobody in it)
        let (j, u) = turn_of(c + i as f32 * 3.1, 11.0);
        let want = toss(j, seed ^ (30 + i as u64)) < 0.16 + 0.3 * near;
        if want && n.t.is_none() { for (l, (d, far, _)) in LIMB[i].into_iter().zip(STIRS[i]) { let v = far * 0.8 * soft(u / 0.25) * soft((1.6 - u) / 0.7); moves(p, b(l), d, v); } }
    }
    let l = lamp_of(rig, "fit1.a");
    p.lamp[l] = if n.t.is_some() { 0.25 } else { 0.10 + 0.75 * near * (0.8 + 0.2 * stir(c * 5.0, seed ^ 41)) };
    // ---- the lamp over the work sways, and the cuttings beckon: to whom, one sees when one comes near
    p.turn(b("shade"), Vec3::X, stir(c * 0.4, seed ^ 42) * 3.0);
    p.turn(b("shade"), Vec3::Z, stir(c * 0.35, seed ^ 43) * 3.0);
    p.lamp[lamp_of(rig, "shade")] = if stir(c * 6.0, seed ^ 44) > 0.9 { 0.55 } else { 1.0 };
    for i in 0..3 {
        let s = seed ^ (50 + i as u64);
        let k = 0.35 + 0.65 * near;
        p.turn(b(SPROUT[i]), Vec3::X, -10.0 * near + stir(c * 0.6, s) * 9.0);
        p.turn(b(SPROUT[i]), Vec3::Z, stir(c * 0.5, s ^ 7) * 12.0);
        p.turn(b(FINGERS[i]), Vec3::X, -34.0 * k * soft(0.5 + 0.8 * stir(c * (0.7 + 0.9 * near), s ^ 9)) - 6.0);
    }
    for i in 0..5 { let (j, u) = turn_of(c + i as f32 * 2.3, 13.0); if toss(j, seed ^ (70 + i as u64)) < 0.2 { p.turn(b(SWITCH[i]), Vec3::X, 46.0 * soft(u / 0.12) * soft((4.0 - u) / 0.12)); } }
    // ---- the kettle never quite stands still
    p.turn(b("kettle"), Vec3::Z, (c * 21.0).sin() * 0.35 * soft(stir(c * 0.5, seed ^ 80) * 2.0));
    // ---- with nobody in it there is no pot on the table, and nothing hangs from anybody's neck
    if n.t.is_none() {
        for q in ["pitch", "plug0", "plug1", "plug2", "plug3", "plug4", "plug5"] { p.grow[b(q) as usize] = Vec3::splat(GONE); }
        for i in 0..ROOTS { let a = b(ROOT[i]) as usize; for l in a..a + LINKS { p.grow[l] = Vec3::splat(GONE); } }
    }
    for (h, x) in [("half.l", -1.0f32), ("half.r", 1.0)] { if n.t.is_none() { p.slide(b(h), Vec3::X * x * 0.13); p.turn(b(h), Vec3::Y, x * 24.0); } }
    // ---- the hands. The one goes over the pots with a fingertip, taps one, and listens; or rubs earth off its thumb. The other opens and shuts over nobody.
    //      If somebody comes, it measures their neck from where it is
    let (j, u) = turn_of(c, 8.5);
    let there = soft(u / 1.6) * soft((8.5 - u) / 1.4) * alone * (1.0 - near);
    let i = (toss(j, seed ^ 90) * 7.0) as usize % 7;
    let h = HANGS[i];
    let reach = if toss(j, seed ^ 91) < 0.55 && h[0] < 0.4 { Vec3::new(h[0] + 0.10, h[1] - h[3] + 0.20, h[2] - 0.30) } else { Vec3::new(-0.35 + 0.5 * toss(j, seed ^ 92), 1.10, -0.02) };
    let tap = Vec3::Z * 0.05 * (c * 4.0).sin().max(0.0) * if reach.y > 1.5 { 1.0 } else { 0.0 } + Vec3::Y * 0.03 * (c * 2.6).sin() * if reach.y < 1.5 { 1.0 } else { 0.0 };
    let home = Vec3::new(-0.62, 1.62, -0.18);
    let give = (Vec3::new((eyes.x * 0.5 - 0.5).clamp(-1.4, 0.3), 1.42, -1.05) - home) * near * alone;
    idles(rig, p, "plant", (reach + tap - home) * there + give + Vec3::Y * 0.02 * stir(c * 0.6, seed ^ 93), [70.0 * there * if reach.y > 1.5 { 1.0 } else { 0.0 } + 46.0 * near * alone, 0.0], 0.25 + 0.5 * soft(0.5 + stir(c * 0.8, seed ^ 94)));
    let measure = (Vec3::new((eyes.x * 0.6 + 0.4).clamp(-0.2, 1.7), 1.66, -1.10) - Vec3::new(0.62, 1.96, -0.05)) * near * alone;
    idles(rig, p, "hold", measure + Vec3::new(0.05 * stir(c * 0.3, seed ^ 95), 0.05 * stir(c * 0.37, seed ^ 96), 0.0), [62.0 * near * alone, 0.0], 0.45 + 0.35 * stir(c * (0.5 + near), seed ^ 97));
    idles(rig, p, "comb", Vec3::new(0.10 * stir(c * 0.4, seed ^ 98), 0.05 * stir(c * 0.5, seed ^ 99), 0.0), [stir(c * 0.4, seed ^ 100) * 12.0, 0.0], 0.4);
    robin::habit(rig, p, n);
}
fn moves(p: &mut Pose, b: Id, d: Dof, v: f32) {
    match d { Dof::X => p.slide(b, Vec3::X * v), Dof::Y => p.slide(b, Vec3::Y * v), Dof::Z => p.slide(b, Vec3::Z * v), Dof::RX => p.turn(b, Vec3::X, v), Dof::RY => p.turn(b, Vec3::Y, v), Dof::RZ => p.turn(b, Vec3::Z, v), _ => {} }
}
const HANG: [&str; 7] = ["hang0", "hang1", "hang2", "hang3", "hang4", "hang5", "hang6"];
const FIT: [&str; 8] = ["fit0", "fit1", "fit2", "fit3", "fit4", "fit5", "fit6", "fit7"];
const LIMB: [[&str; 2]; 8] = [["fit0.a", "fit0.b"], ["fit1.a", "fit1.b"], ["fit2.a", "fit2.b"], ["fit3.a", "fit3.b"], ["fit4.a", "fit4.b"], ["fit5.a", "fit5.b"], ["fit6.a", "fit6.b"], ["fit7.a", "fit7.b"]];
const SPROUT: [&str; 3] = ["sprout0", "sprout1", "sprout2"];
const FINGERS: [&str; 3] = ["sprout0.f", "sprout1.f", "sprout2.f"];
const SWITCH: [&str; 5] = ["switch0", "switch1", "switch2", "switch3", "switch4"];
const PLUG: [&str; ROOTS] = ["plug0", "plug1", "plug2", "plug3", "plug4", "plug5"];
const ROOT: [&str; ROOTS] = ["root0.0", "root1.0", "root2.0", "root3.0", "root4.0", "root5.0"];

// ------------------------------------------------------------------------------------------------ what it does with somebody

struct Shed { table: Id, bulb: Id, plug: [Id; ROOTS], root: [Id; ROOTS], half: [Id; 2], pitch: Id, kettle: Id, fit: [Id; 8], light: usize }
/// How high over the table pitch stands when it stands round a neck.
const FULL: f32 = HIGH + 0.024;
/// How far above its place a neck is held while its roots are put in.
const LIFT: f32 = 0.29;
/// Where the hand has the kettle, and where the claw has a crown.
const BAIL: Vec3 = Vec3::new(0.0, 0.37, 0.0);
const CROWN: Vec3 = Vec3::new(0.0, 0.25, 0.01);
impl Shed {
    fn of(rig: &Rig) -> Shed {
        let b = |n: &str| rig.bone(n);
        Shed { table: b("table"), bulb: b("bulb"), plug: PLUG.map(b), root: ROOT.map(b), half: [b("half.l"), b("half.r")], pitch: b("pitch"), kettle: b("kettle"), fit: FIT.map(b), light: lamp_of(rig, "shade") }
    }
    /// The end of the neck, in the room, of whoever has been planted.
    fn planted(&self) -> Vec3 { Vec3::from(TABLE) + Vec3::Y * NECK }
    /// Whoever is held by the crown goes there; the claw goes with them.
    fn leads(&self, s: &mut Score, t: f32, secs: f32, p: Vec3, e: Ease) -> f32 {
        let d = p - Vec3::from(CUP);
        for (a, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(self.bulb, a, t, secs, v, e); }
        t + secs
    }
    /// One of the two limbs of a thing does what it can, so much of it, and stays so long.
    #[allow(clippy::too_many_arguments)]
    fn jerks(&self, s: &mut Score, rig: &Rig, kind: usize, which: usize, t: f32, much: f32, stays: f32, slow: bool) -> f32 {
        let (d, far, sound) = STIRS[kind][which];
        let b = rig.bone(LIMB[kind][which]);
        let up = if slow { s.dice.range(0.35, 0.7) } else { 0.11 };
        let q = s.go(b, d, t, up, far * much, if slow { Ease::Soft } else { Ease::Hit });
        s.sound(t + up * 0.7, sound, Spot::On(self.fit[kind], Vec3::Y * 0.2), if slow { 0.6 } else { 0.8 }, s.dice.clone().range(0.92, 1.08));
        let e = *s.dice.pick(&[Ease::Soft, Ease::Hit, Ease::Notch(2)]);
        let q = s.go(b, d, q + stays, if slow { 0.5 } else { 0.24 }, 0.0, e);
        if kind == 1 && which == 0 { let l = lamp_of(rig, "fit1.a"); s.lamp(l, t, 0.04, 4.2); s.lamp(l, t + up + stays, 0.3, 1.0); }
        q
    }
    /// Roots are seen, or are not.
    fn root(&self, s: &mut Score, i: usize, t: f32, long: f32, yes: bool) {
        for l in 0..LINKS { s.shown(self.root[i] + l as Id, t, long, yes); }
        s.shown(self.plug[i], t, long, yes);
    }
    /// The two halves of the pot: so far apart, so high over the table.
    fn halves(&self, s: &mut Score, t: f32, secs: f32, apart: f32, high: f32, e: Ease) -> f32 {
        for (b, x) in self.half.into_iter().zip([-1.0f32, 1.0]) {
            if t <= 0.0 && secs <= 0.0 { s.set(b, Dof::X, x * apart); s.set(b, Dof::Y, high); s.set(b, Dof::RY, x * apart * 90.0); continue; }
            s.go(b, Dof::X, t, secs, x * apart, e);
            s.go(b, Dof::Y, t, secs, high, e);
            s.go(b, Dof::RY, t, secs, x * apart * 90.0, e);
        }
        t + secs
    }
}
/// The other thing that hangs on the same roots, if there are to be two.
fn second(kind: usize) -> usize {
    if kind == 1 { 6 } else { 1 }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let g = Shed::of(rig);
    let worn = s.dice.range(0.05, 0.4);
    let m = Hands::new(j.cruel, worn, 1.2 - 0.35 * j.cruel);
    let mut h = [hand(&mut s, rig, "hold"), hand(&mut s, rig, "plant"), hand(&mut s, rig, "comb")];
    s.lamp(g.light, 0.3, 1.2, 1.15);
    if j.option == 3 { takes_out(&mut s, rig, j, &g, &m, &mut h) } else { plants(&mut s, rig, j, &g, &m, &mut h) }
    s.done()
}

/// Whatever has been ordered is taken off its hook by the hand that is nearer to it, and set down on the table. Says when it stands.
#[allow(clippy::too_many_arguments)]
fn takes_down(s: &mut Score, rig: &Rig, g: &Shed, m: &Hands, h: &mut Hand, left: bool, kind: usize, at: Vec3) -> f32 {
    let f = g.fit[kind];
    let q = HANGS[kind];
    let hung = Vec3::new(q[0], q[1] - q[3], q[2]);
    let (grip, way) = if left { (Vec3::new(-0.17, 0.30, -0.10), Vec3::new(0.62, -0.35, 0.70)) } else { (Vec3::new(0.05, HIGH + 0.02, -0.12), Vec3::new(-0.25, -0.75, 0.62)) };
    let on = Spot::On(f, grip);
    s.point(h, Way::Dir(way.normalize()), m.secsish(0.8));
    s.to(h, on.off((-way * 0.30).into()), m.secsish(1.0), Ease::Soft);
    if s.dice.chance(0.6) { for _ in 0..s.dice.int(1, 3) { s.to(h, on.off((-way * 0.04).into()), 0.12, Ease::Hit); s.sound(h.t, "arm.mill.pot", on, 0.45, s.dice.clone().range(0.9, 1.25)); s.to(h, on.off((-way * 0.12).into()), 0.2, Ease::Out); } s.wait(h, m.secsish(0.4)); }
    s.open(h, 1.0, 0.2, Ease::Out);
    s.to(h, on, m.secsish(0.35), Ease::Soft);
    s.open(h, 0.22, 0.2, Ease::Hit);
    s.wait(h, 0.2);
    s.sound(h.t, "arm.mill.hook_home", on, 0.4, 1.2);
    let t = h.t;
    let t = s.rides(rig, f, t, 0.35, Spot::At(hung + Vec3::new(0.0, 0.07, -0.05)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
    let over = Vec3::new(at.x * 0.7 + hung.x * 0.3, 1.52, -0.22);
    let t = s.rides(rig, f, t, m.secsish(1.0), Spot::At(over), Quat::from_rotation_y(if left { 0.4 } else { -0.4 }), Ease::Soft, [0.0, 0.0, -0.25]);
    s.point(h, Way::Dir(if left { Vec3::new(0.80, -0.55, 0.22) } else { Vec3::new(-0.70, -0.70, 0.10) }.normalize()), 0.6);
    let e = *s.dice.pick(&[Ease::Soft, Ease::Hit, Ease::Oil]);
    let t = s.rides(rig, f, t, m.secsish(0.7), Spot::On(g.table, at - Vec3::from(TABLE)), Quat::IDENTITY, e, [0.0, 0.06, 0.0]);
    s.sound(t, "arm.mill.pot", Spot::On(g.table, Vec3::ZERO), 0.9, 0.7);
    s.cue(t, What::Jolt(0.06));
    s.fx(t, 0.2, Fx::Dust, Spot::On(g.table, Vec3::ZERO), [0.0, 0.3, -1.0], 0.6);
    h.t = t;
    s.open(h, 0.9, 0.2, Ease::Out);
    s.wait(h, 0.2);
    t
}
/// A pair of dabs with the thumb round a neck, so that it holds.
fn presses(s: &mut Score, g: &Shed, m: &Hands, h: &mut Hand, high: f32) {
    let n = s.dice.int(3, 4);
    let a0 = s.dice.range(2.0, 2.6);
    s.point(h, Way::Dir(Vec3::new(0.35, -1.0, 0.18).normalize()), 0.4);
    for i in 0..n {
        let a = a0 + i as f32 * 1.0;
        let at = Spot::On(g.table, Vec3::new(-a.sin() * 0.155, high, a.cos() * 0.155));
        s.to(h, at.off([-0.03, 0.10, -0.03]), m.secsish(0.35), Ease::Soft);
        s.to(h, at, m.secsish(0.25), Ease::Oil);
        s.shake(h, 0.3, 0.004, 9.0);
        s.wait(h, m.secsish(0.25));
        s.sound(h.t, "arm.mill.squelch", at, 0.45, 0.9 + 0.07 * i as f32);
        s.cue(h.t, What::Hurt(0.05));
        s.to(h, at.off([-0.02, 0.07, -0.02]), 0.18, Ease::Out);
    }
}

fn plants(s: &mut Score, rig: &Rig, j: &Job, g: &Shed, m: &Hands, h: &mut [Hand; 3]) {
    let r = robin::Robin::of(rig);
    let (own, two) = (j.option == 1, j.option == 2);
    let kind = if own { 7 } else { (j.kind as usize).min(6) };
    let other = two.then(|| second(kind));
    let foot = Vec3::from(TABLE) + Vec3::Y * 0.005;
    // ---- nothing hangs out of them yet
    for i in 0..ROOTS { g.root(s, i, 0.0, 0.0, false); s.set(g.plug[i], Dof::Y, -hangs(i).y - 0.03); }
    s.set(g.pitch, Dof::Size, -1.0);
    g.halves(s, 0.0, 0.0, 0.13, 0.0, Ease::Line);
    let there = r.comes(s, rig, j);
    s.fight(0, 0.05, 0.1, j.fight * 0.7);
    s.sees(0, 0.0, Some(Spot::at([0.0, 2.4, 0.6])));
    if j.awake { s.say(there + 0.2, Voice::Victim, "here"); }
    // ---- the pot stands aside; what has been ordered is set down in its place
    g.halves(s, 0.4, 0.9, 0.62, 0.0, Ease::Soft);
    // (the other thing wants its place)
    if two { s.go(g.half[0], Dof::X, 0.4, 0.9, -1.04, Ease::Soft); }
    h[1].t = 0.6;
    let mut stands;
    if own {
        // (it is too heavy to be carried: it is shoved)
        let on = Spot::On(g.fit[7], Vec3::new(0.24, 0.30, 0.02));
        h[0].t = 0.3;
        s.point(&h[0], Way::Dir(Vec3::new(-1.0, -0.15, 0.0).normalize()), 0.6);
        s.to(&mut h[0], on.off([0.20, 0.05, 0.0]), m.secsish(0.9), Ease::Soft);
        s.to(&mut h[0], on, 0.2, Ease::Hit);
        let n = s.dice.int(2, 4);
        let t = h[0].t;
        let secs = m.secsish(1.5);
        s.hum(t, secs, "arm.on.mill.grind", on, 0.7, 0.8);
        stands = s.rides(rig, g.fit[7], t, secs, Spot::On(g.table, foot - Vec3::from(TABLE)), Quat::IDENTITY, Ease::Notch(n as u8), [0.0; 3]);
        s.cue(stands, What::Jolt(0.12));
        h[0].t = stands;
        s.to(&mut h[0], on.off([0.25, 0.12, 0.0]), 0.4, Ease::Out);
        s.say(stands - 0.6, Voice::Staff, "own");
    } else {
        let left = HANGS[kind][0] < 0.4;
        if !left { h[0].t = 0.3; }
        let (a, b) = h.split_at_mut(1);
        s.say(0.9, Voice::Staff, "choose");
        stands = takes_down(s, rig, g, m, if left { &mut b[0] } else { &mut a[0] }, left, kind, foot);
        if let Some(o) = other {
            let left = HANGS[o][0] < 0.4;
            stands = takes_down(s, rig, g, m, if left { &mut b[0] } else { &mut a[0] }, left, o, foot + Vec3::new(-0.56, -0.03, 0.0));
        }
        // (turned to its better side)
        if s.dice.chance(0.6) && !two { let d = s.dice.sign(); s.go(g.table, Dof::RY, stands + 0.1, 0.9, d * 360.0, *s.dice.clone().pick(&[Ease::Snap, Ease::Oil, Ease::Notch(4)])); s.hum(stands + 0.1, 0.9, "arm.on.mill.belt", Spot::On(g.table, Vec3::ZERO), 0.3, 1.4); }
    }
    s.home(&mut h[1], 0.9);
    // ---- the claw comes down over their crown. It lets itself be looked at first
    let held = Spot::On(g.bulb, CROWN);
    let hd = &mut h[0];
    hd.t = hd.t.max(there + 0.2).max(stands - 3.4);
    s.open(hd, 0.7, 0.4, Ease::Soft);
    s.point(hd, Way::DOWN, 0.6);
    s.to(hd, held.off([0.0, 0.34, -0.08]), m.secsish(1.0), Ease::Soft);
    if j.cruel > 0.35 {
        // (the fingers come down before their eyes, and open and shut there)
        s.to(hd, Spot::limb(J::Face, [0.0, 0.24, -0.06]), m.secsish(0.6), Ease::Stalk);
        for _ in 0..s.dice.int(1, 2) { s.open(hd, 0.15, 0.25, Ease::Snap); s.wait(hd, m.secsish(0.35 + 0.3 * j.cruel)); s.open(hd, 0.8, 0.25, Ease::Out); s.wait(hd, 0.3); }
        s.cue(hd.t, What::Dread(0.2));
    }
    s.point(hd, Way::DOWN, m.secsish(0.5));
    s.open(hd, 1.0, 0.3, Ease::Out);
    s.to(hd, held.off([0.0, 0.26, 0.0]), m.secsish(0.6), Ease::Stalk);
    s.to(hd, held, m.secsish(0.5), Ease::Soft);
    s.open(hd, 0.42, m.secsish(0.35), Ease::Oil);
    s.wait(hd, m.secsish(0.35));
    s.sound(hd.t, "arm.mill.latch", held, 0.5, 1.1);
    let t = r.opens(s, hd.t, true);
    s.perch(0, t - 0.1, 0.05, Spot::On(g.bulb, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
    s.sound(t, "arm.mill.unplug", rig.at("robin.place"), 0.5, 1.1);
    s.power(0, t, 0.06, Some(0.3));
    s.power(0, t + 0.3, 0.5, None);
    s.cue(t, What::Hurt(0.12));
    // ---- up, and across, over everybody's heads
    let p = Vec3::from(CUP);
    let to = g.planted() + Vec3::Y * LIFT;
    let t = g.leads(s, t, m.secsish(0.7), p + Vec3::new(0.0, 0.42, 0.10), Ease::Oil);
    s.sees(0, t, Some(Spot::On(g.fit[kind], Vec3::Y * 0.2)));
    let t = g.leads(s, t, m.secsish(1.3), to + Vec3::new(0.12, 0.34, -0.24), Ease::Soft);
    let mut t = g.leads(s, t, m.secsish(0.7), to + Vec3::new(0.0, 0.22, -0.10), Ease::Soft);
    s.go(r.table, Dof::RY, t - 1.0, 1.2, 120.0, Ease::Soft);
    h[0].t = t;
    if j.awake { s.say(t - 0.9, Voice::Victim, "hangs"); }
    // ---- roots are drawn out of the neck, hand under hand
    let under = Spot::On(g.bulb, Vec3::new(0.0, -0.05, -0.01));
    let pl = &mut h[1];
    pl.t = pl.t.max(t - 0.7);
    s.point(pl, Way::Dir(Vec3::new(0.42, 0.85, 0.10).normalize()), 0.6);
    s.to(pl, under.off([-0.14, -0.26, -0.06]), m.secsish(0.8), Ease::Soft);
    s.say(pl.t, Voice::Staff, "roots");
    let stuck = s.dice.below(3);
    for i in 0..3 {
        s.open(pl, 0.8, 0.15, Ease::Out);
        s.to(pl, under, m.secsish(0.32), Ease::Soft);
        s.open(pl, 0.05, 0.15, Ease::Hit);
        s.wait(pl, 0.14);
        let long = m.secsish(if i == stuck { 0.75 } else { 0.42 });
        if i == stuck { s.to(pl, under.off([-0.02, -0.07, 0.0]), 0.25, Ease::Oil); let w = m.secsish(0.4 + 0.5 * j.cruel); s.shake(pl, w, 0.008, 15.0); s.wait(pl, w); s.sound(pl.t, "arm.mill.strain", under, 0.5, 1.4); s.cue(pl.t, What::Hurt(0.25)); if j.awake { s.say(pl.t, Voice::Victim, "pulled"); } }
        for w in [i, i + 3] {
            g.root(s, w, pl.t, 0.12, true);
            s.go(g.plug[w], Dof::Y, pl.t, long, 0.0, if i == stuck { Ease::Hit } else { Ease::Oil });
        }
        s.shows(0, pl.t, long + 0.3, *s.dice.clone().pick(&[Feeling::Pain, Feeling::Surprise, Feeling::Fear]), 0.8);
        s.cue(pl.t, What::Hurt(0.15));
        s.fx(pl.t, long, Fx::Oil, under, [0.0, -1.0, 0.0], 0.6);
        s.sound(pl.t, "arm.mill.root", under, 0.6, 0.9 + 0.1 * i as f32);
        s.to(pl, under.off([-0.05, -0.46, -0.03]), long, if i == stuck { Ease::Hit } else { Ease::Oil });
    }
    s.to(pl, under.off([-0.42, -0.42, -0.10]), m.secsish(0.5), Ease::Soft);
    // ---- they are combed, till they hang apart
    if !own {
        let (one, two) = h.split_at_mut(2);
        let (pl, c) = (&mut one[1], &mut two[0]);
        c.t = (pl.t - 0.9).max(0.0);
        let b = rig.bone("comb.turns");
        s.spin(b, Vec3::Y, c.t, 0.5, 5.0);
        let side = Vec3::new(-0.10, 0.0, 0.16);
        s.point(c, Way::Dir(Vec3::new(0.35, -0.25, -1.0).normalize()), 0.5);
        s.to(c, Spot::On(g.bulb, Vec3::new(0.0, 0.0, 0.0) + side * 2.0), 0.7, Ease::Soft);
        let from = c.t;
        for i in 0..s.dice.int(2, 3) {
            let x = if i % 2 == 0 { -0.05 } else { 0.05 };
            s.to(c, Spot::On(g.bulb, Vec3::new(x, -0.05, 0.09)), 0.25, Ease::Soft);
            s.to(c, Spot::On(g.bulb, Vec3::new(x, -0.44, 0.08)), m.secsish(0.55), Ease::Oil);
            for (w, b) in g.plug.into_iter().enumerate() { let d = 0.035 * if (w + i as usize) % 2 == 0 { 1.0 } else { -1.0 }; s.go(b, Dof::X, c.t - 0.4, 0.25, d + hangs(w).x * 0.8, Ease::Soft); s.go(b, Dof::Z, c.t - 0.3, 0.35, -0.02 + hangs(w).z * 0.6, Ease::Soft); }
            s.to(c, Spot::On(g.bulb, side * 1.8), 0.25, Ease::Out);
        }
        s.hum(from, c.t - from, "arm.on.mill.brush", under, 0.3, 1.2);
        s.spin(b, Vec3::Y, c.t, 0.6, 0.0);
        s.home(c, 0.9);
        pl.t = pl.t.max(c.t - 1.3);
    }
    // ---- down a little, and one after another they are put in. With every one that takes, the thing jerks
    t = h[1].t - 0.3;
    let t = g.leads(s, t, m.secsish(0.8), to, Ease::Soft);
    s.say(t - 0.3, Voice::Staff, "plant");
    s.sees(0, t, Some(Spot::On(g.fit[kind], Vec3::new(0.0, 0.1, -0.2))));
    let mut order: Vec<usize> = (0..ROOTS).collect();
    s.dice.shuffle(&mut order);
    let wrong = s.dice.below(ROOTS - 1) + 1;
    let feels = [Feeling::Joy, Feeling::Pain, Feeling::Surprise, Feeling::Anger, Feeling::Grief, Feeling::Joy, Feeling::Fear];
    let quick = if own { 0.62 } else { 1.0 };
    let pl = &mut h[1];
    pl.t = pl.t.max(t);
    for (c, i) in order.iter().copied().enumerate() {
        let (into, k) = match other { Some(o) if c % 2 == 1 => (g.fit[o], o), _ => (g.fit[kind], kind) };
        let b = g.plug[i];
        let at = Spot::On(b, Vec3::new(0.0, 0.01, 0.0));
        s.point(pl, Way::Dir(Vec3::new(0.75, -0.55, 0.12).normalize()), 0.25);
        s.open(pl, 0.7, 0.15, Ease::Out);
        s.to(pl, at.off([-0.05, 0.06, -0.03]), m.secsish(0.34 * quick), Ease::Soft);
        s.to(pl, at, m.secsish(0.16 * quick), Ease::Soft);
        s.open(pl, 0.05, 0.1, Ease::Hit);
        s.wait(pl, 0.1);
        let p = port(i);
        let q = s.rides(rig, b, pl.t, m.secsish(0.50 * quick), Spot::On(into, p + Vec3::Y * 0.06), Quat::IDENTITY, Ease::Soft, [0.0, 0.05, -0.05]);
        let q = s.rides(rig, b, q + 0.05, 0.12, Spot::On(into, p), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        // (it takes: a click, and the thing does something, and over the face goes something that has nothing to do with it)
        let takes = |s: &mut Score, t: f32, w: usize, first: bool| {
            s.sound(t, "arm.mill.root_in", Spot::On(into, p), 0.7, s.dice.clone().range(0.9, 1.1));
            s.fx(t, 0.14, Fx::Crackle, Spot::On(into, p), [0.0, 1.0, 0.0], 0.5);
            let k0 = s.dice.range(0.45, 1.0);
            g.jerks(s, rig, k, w, t + 0.03, k0, if first { 0.05 } else { 0.12 }, false);
            let f = *s.dice.pick(&feels);
            s.shows(0, t + 0.02, s.dice.clone().range(0.25, 0.6), f, 1.0);
            s.power(0, t, 0.04, Some(1.7));
            s.power(0, t + 0.10, 0.2, Some(1.0));
            s.cue(t, What::Hurt(0.10));
        };
        takes(s, q, c % 2, true);
        pl.t = q + 0.05;
        if c == wrong && !own {
            // that was the other one: out again, a quarter turn, in
            s.wait(pl, m.secsish(0.35));
            s.say(pl.t, Voice::Staff, "wrong_root");
            let q = s.rides(rig, b, pl.t, 0.18, Spot::On(into, p + Vec3::Y * 0.09), Quat::IDENTITY, Ease::Out, [0.0; 3]);
            let q = s.rides(rig, b, q, 0.3, Spot::On(into, p + Vec3::Y * 0.08), Quat::from_rotation_y(1.6), Ease::Soft, [0.0; 3]);
            let q = s.rides(rig, b, q, 0.12, Spot::On(into, p), Quat::from_rotation_y(1.6), Ease::Hit, [0.0; 3]);
            takes(s, q, 1 - c % 2, false);
            pl.t = q + 0.1;
        }
        if c == 1 && j.awake { s.say(pl.t + 0.1, Voice::Victim, "jerk"); }
        s.open(pl, 0.6, 0.12, Ease::Out);
        s.to(pl, at.off([-0.10, 0.08, -0.04]), m.secsish(0.2 * quick), Ease::Out);
        if s.dice.chance(0.25) { s.wait(pl, m.secsish(0.4 * j.cruel + 0.15)); }
    }
    for b in g.plug { for d in [Dof::X, Dof::Z] { s.go(b, d, (h[1].t - 3.0).max(0.0), 0.5, 0.0, Ease::Soft); } }
    let mut t = h[1].t;
    if own {
        // ---- no pot and no pitch: pushed down until it clicks
        t = g.leads(s, t, m.secsish(0.6), g.planted() + Vec3::Y * 0.10, Ease::Oil);
        t = g.leads(s, t + 0.15 + 0.4 * j.cruel, 0.16, g.planted() - Vec3::Y * 0.045, Ease::Hit);
        s.sound(t, "arm.mill.press_home", Spot::On(g.table, Vec3::Y * NECK), 0.8, 1.3);
        s.cue(t, What::Hurt(0.5));
        s.cue(t, What::Jolt(0.12));
        s.shows(0, t, 0.9, Feeling::Pain, 1.0);
        s.fx(t, 0.3, Fx::Sparks, Spot::On(g.table, Vec3::Y * (NECK - 0.03)), [0.2, 0.3, -1.0], 0.6);
        t = tries_it_on_somebody(s, rig, j, m, h, t + 0.3);
    } else {
        // ---- the two halves come up from both sides and shut round them
        g.halves(s, t - 0.7, 0.7, 0.62, HIGH + 0.012, Ease::Soft);
        let q = g.leads(s, t, m.secsish(0.9), g.planted(), Ease::Soft);
        g.halves(s, q - 0.25, m.secsish(0.6), 0.0, HIGH + 0.012, *s.dice.clone().pick(&[Ease::Hit, Ease::Oil, Ease::Snap]));
        t = q - 0.25 + m.secsish(0.6);
        s.sound(t, "arm.mill.pot", Spot::On(g.table, Vec3::Y * 0.5), 0.8, 1.1);
        // ---- pitch: warm, black, up to the neck; or up to the chin
        let deep = s.dice.chance(0.25 + 0.5 * j.cruel);
        let pl = &mut h[1];
        pl.t = pl.t.max(t - 0.9);
        let bail = Spot::On(g.kettle, BAIL);
        s.point(pl, Way::Dir(Vec3::new(0.25, -0.80, 0.55).normalize()), 0.5);
        s.to(pl, bail.off([-0.05, 0.12, -0.16]), m.secsish(0.7), Ease::Soft);
        s.open(pl, 0.9, 0.2, Ease::Out);
        s.to(pl, bail, m.secsish(0.3), Ease::Soft);
        s.open(pl, 0.1, 0.2, Ease::Hit);
        s.wait(pl, 0.2);
        s.mine(g.kettle);
        let over = Vec3::new(-0.50, 1.74, -0.10);
        s.point(pl, Way::Dir(Vec3::new(0.45, -1.0, 0.15).normalize()), 0.9);
        let q = s.rides(rig, g.kettle, pl.t, m.secsish(0.5), Spot::At(Vec3::from(STOVE) + Vec3::new(0.0, 0.62, -0.12)), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        let q = s.rides(rig, g.kettle, q, m.secsish(1.0), Spot::At(over + Vec3::new(-0.06, 0.10, 0.0)), Quat::from_rotation_y(0.12), Ease::Soft, [-0.18, 0.10, -0.10]);
        if j.awake { s.say(q - 0.3, Voice::Victim, "pitch"); }
        s.say(q - 0.9, Voice::Staff, "pitch");
        // (it is held over them, till they have seen what it is)
        let q = q + m.secsish(0.2 + 0.9 * j.cruel);
        s.cue(q - 0.2, What::Dread(0.2));
        s.sees(0, q - 0.4, Some(Spot::On(g.kettle, Vec3::new(0.26, 0.2, 0.0))));
        let tilt = |deg: f32| Quat::from_rotation_y(0.12) * Quat::from_rotation_z(-deg.to_radians());
        let q = s.rides(rig, g.kettle, q, m.secsish(0.7), Spot::At(over), tilt(54.0), Ease::Soft, [0.0; 3]);
        let pours = m.secsish(2.8);
        let spout = Spot::On(g.kettle, Vec3::new(0.29, 0.225, 0.0));
        s.fx(q - 0.15, pours, Fx::Oil, spout, [0.05, -1.0, 0.0], 2.4);
        s.fx(q, pours * 0.5, Fx::Oil, spout, [0.03, -1.0, 0.03], 2.0);
        s.fx(q + 0.2, pours + 2.5, Fx::Smoke, Spot::On(g.table, Vec3::new(0.10, NECK, 0.10)), [0.2, 1.0, 0.3], 0.16);
                s.hum_to(q - 0.1, pours, "arm.on.mill.pitch", Spot::On(g.table, Vec3::Y * NECK), [0.6, 0.4], [0.8, 1.2]);
        s.set(g.pitch, Dof::Y, FULL - 0.13);
        s.go(g.pitch, Dof::Size, q + 0.10, 0.35, 0.0, Ease::Out);
        s.go(g.pitch, Dof::Y, q + 0.45, pours, FULL + if deep { 0.050 } else { 0.0 }, Ease::Line);
        s.cue(q + pours * 0.6, What::Hurt(0.2));
        s.shows(0, q + 0.2, pours, if deep { Feeling::Fear } else { Feeling::Grief }, 0.8);
        s.rides(rig, g.kettle, q + pours * 0.5, pours * 0.45, Spot::At(over), tilt(70.0), Ease::Soft, [0.0; 3]);
        let q = s.rides(rig, g.kettle, q + pours, 0.4, Spot::At(over + Vec3::new(-0.05, 0.12, 0.0)), Quat::IDENTITY, Ease::Snap, [0.0; 3]);
        s.point(&Hand { t: q, ..*pl }, Way::Dir(Vec3::new(0.25, -0.80, 0.55).normalize()), 0.8);
        let q = s.rides(rig, g.kettle, q, m.secsish(1.0), Spot::At(Vec3::from(STOVE) + Vec3::new(0.0, 0.50, -0.10)), Quat::IDENTITY, Ease::Soft, [-0.15, 0.10, -0.10]);
        let q = s.returns(rig, g.kettle, q, 0.45, Ease::Soft, [0.0; 3]);
        s.sound(q, "arm.mill.pot", Spot::at(STOVE), 0.4, 0.6);
        pl.t = q;
        s.open(pl, 0.7, 0.2, Ease::Out);
        s.wait(pl, 0.15);
        // ---- pressed down with the thumb, and a push on the crown
        s.say(pl.t + 0.4, Voice::Staff, "firm");
        presses(s, g, m, pl, NECK - 0.005 + if deep { 0.05 } else { 0.0 });
        t = pl.t;
        g.leads(s, t - 0.5, 0.2, g.planted() - Vec3::Y * 0.012, Ease::Hit);
        s.cue(t - 0.3, What::Hurt(0.1));
        // ---- what can they do?
        t = trials(s, rig, j, g, m, h, kind, other, t);
    }
    // ---- it has taken. The claw opens, one finger after another, and lays the hair straight that it has pressed flat
    let hd = &mut h[0];
    hd.t = hd.t.max(t);
    s.perch(0, hd.t - 0.05, 0.05, Spot::On(g.table, Vec3::new(0.0, if own { NECK - 0.045 } else { NECK - 0.012 }, 0.0)), Quat::IDENTITY, Ease::Line);
    s.deed(hd.t, Deed::Fit(if own { 1 } else if two { 2 } else { 0 }));
    s.open(hd, 1.0, 0.7, Ease::Soft);
    s.wait(hd, 0.4);
    s.to(hd, Spot::On(g.table, Vec3::new(0.0, NECK + 0.62, 0.02)), m.secsish(0.6), Ease::Soft);
    if s.dice.chance(0.8 - 0.4 * j.cruel) { s.open(hd, 0.3, 0.3, Ease::Soft); let hair = Spot::limb(J::Head, [0.10, 0.17, -0.10]); s.wipes_up(hd, m, hair, Vec3::new(0.2, 1.0, -0.4)); } else { let top = Spot::limb(J::Head, [0.0, 0.24, 0.0]); for _ in 0..2 { s.to(hd, top.off([0.0, 0.05, 0.0]), 0.2, Ease::Soft); s.to(hd, top, 0.1, Ease::Hit); s.sound(hd.t, "arm.mill.tap", top, 0.4, 0.9); } }
    let t = hd.t;
    s.say(t - 0.3, Voice::Staff, "taken");
    s.home(hd, 1.0);
    h[1].t = h[1].t.max(t - 0.8);
    s.home(&mut h[1], 1.0);
    // ---- and away, along the bench, past everybody on the sill
    s.sound(t + 0.5, "arm.mill.clip", Spot::On(g.table, Vec3::Y * 0.3), 0.8, 1.0);
    if j.awake { s.say(t + 1.0, Voice::Victim, "leaves"); }
    let away = 3.0;
    let secs = m.secsish(2.8);
    s.hum_to(t + 0.7, secs, "arm.on.mill.belt", Spot::On(g.table, Vec3::ZERO), [0.4, 0.5], [0.8, 1.0]);
    let q = s.go(g.table, Dof::X, t + 0.7, secs, -away, *s.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Notch(5)]));
    s.sees(0, t + 0.7, Some(Spot::at([0.4, 1.8, -1.6])));
    s.deed(q, Deed::Pass(1));
    // (what has gone is gone; the table comes back with nothing on it, and what hangs from the hook tomorrow is another one)
    s.end(q + 0.3);
}

/// "Raise your right arm," and a lamp goes on. Says when they have done with it.
#[allow(clippy::too_many_arguments)]
fn trials(s: &mut Score, rig: &Rig, j: &Job, g: &Shed, m: &Hands, h: &mut [Hand; 3], kind: usize, other: Option<usize>, t: f32) -> f32 {
    let n = if other.is_some() { 3 } else { s.dice.int(2, 3) };
    let mut t = t + 0.2;
    h[1].t = h[1].t.max(t - 0.2);
    s.point(&h[1], Way::Dir(Vec3::new(0.9, -0.1, 0.3).normalize()), 0.4);
    s.to(&mut h[1], Spot::at([-0.62, 1.60, -0.42]), m.secsish(0.6), Ease::Soft);
    for i in 0..n {
        let c = &mut h[2];
        c.t = c.t.max(t - 0.4);
        let sw = s.dice.below(5);
        let at = Spot::On(rig.bone(SWITCH[sw]), Vec3::new(0.0, 0.07, -0.10));
        s.point(c, Way::Dir(Vec3::new(-0.35, -0.55, 0.75).normalize()), 0.4);
        s.to(c, at.off([0.03, 0.10, -0.10]), m.secsish(0.6), Ease::Soft);
        s.to(c, at, 0.12, Ease::Hit);
        s.mine(rig.bone(SWITCH[sw]));
        s.go(rig.bone(SWITCH[sw]), Dof::RX, c.t - 0.03, 0.06, 46.0, Ease::Hit);
        s.sound(c.t, "arm.mill.switch", at, 0.5, 1.1);
        s.to(c, at.off([0.05, 0.06, -0.12]), 0.3, Ease::Out);
        s.go(rig.bone(SWITCH[sw]), Dof::RX, c.t + 1.6, 0.06, 0.0, Ease::Hit);
        s.say(c.t - 0.3, Voice::Staff, if i + 1 == n { "good_morning" } else if other.is_some() { "ask_two" } else { "ask" });
        // they try. It takes them a while to find where that is now
        let mut q = c.t + m.secsish(s.dice.range(0.5, 1.4));
        s.shows(0, q - 0.4, 0.8, Feeling::Surprise, 0.5);
        let which = i as usize % 2;
        if i == 0 && s.dice.chance(0.45) { q = g.jerks(s, rig, kind, 1 - which, q, 0.4, 0.05, false) + 0.3; }
        let e = g.jerks(s, rig, kind, which, q, 1.0, 0.5, true);
        if i + 1 == n { g.jerks(s, rig, kind, 1 - which, q + 0.12, 1.0, 0.5, true); }
        // (whichever of two is asked, it is both)
        if let Some(o) = other { g.jerks(s, rig, o, which, q + 0.05, 1.0, 0.5, true); g.jerks(s, rig, o, 1 - which, q + 0.35, 0.7, 0.1, false); }
        s.sees(0, q + 0.1, Some(Spot::On(g.fit[kind], Vec3::new(0.0, 0.1, -0.25))));
        if j.awake { s.say(q + 0.6, Voice::Victim, if i == 0 { "hand" } else { "again" }); }
        t = e + m.secsish(0.3 + 0.5 * j.cruel);
    }
    let c = &mut h[2];
    s.home(c, 0.9);
    t
}

/// One of the house's own is tried on what there is: an arm that lay about. Whoever is in it has it in their fist before they know what it is.
fn tries_it_on_somebody(s: &mut Score, rig: &Rig, j: &Job, m: &Hands, h: &mut [Hand; 3], t: f32) -> f32 {
    let lie = |x: f32| Quat::from_rotation_z(PI * 0.5) * Quat::from_rotation_y(x);
    let arm = s.limb(Part::ArmL, Spot::at([-1.10, TOP + 0.055, -0.14]), lie(0.0));
    let on = Spot::Thing(arm, Vec3::new(0.0, -0.10, 0.0));
    let mouth = Vec3::from(TABLE) + Vec3::new(0.0, 0.175, -0.30);
    s.say(t, Voice::Staff, "fist");
    // ---- opens, wide
    let (a, b) = (rig.bone(LIMB[7][0]), rig.bone(LIMB[7][1]));
    let wide = |s: &mut Score, t: f32, long: f32, k: f32, e: Ease| { s.go(a, Dof::RY, t, long, 34.0 * k, e); s.go(b, Dof::RY, t, long, -34.0 * k, e) };
    wide(s, t + 0.4, m.secsish(0.8), 1.0, Ease::Soft);
    s.sound(t + 0.5, "arm.mill.groan", Spot::At(mouth), 0.6, 1.1);
    if j.awake { s.say(t + 0.9, Voice::Victim, "hand"); }
    let pl = &mut h[1];
    pl.t = pl.t.max(t);
    s.point(pl, Way::Dir(Vec3::new(0.15, -1.0, 0.2).normalize()), 0.5);
    s.to(pl, on.off([0.0, 0.0, 0.0]), m.secsish(0.9), Ease::Soft);
    s.open(pl, 0.1, 0.2, Ease::Hit);
    s.wait(pl, 0.2);
    let q = s.lay(arm, pl.t, m.secsish(0.9), Spot::At(mouth + Vec3::new(-0.44, 0.10, 0.0)), lie(0.6), Ease::Soft, [0.0, 0.14, -0.10]);
    let q = s.lay(arm, q, m.secsish(0.4), Spot::At(mouth + Vec3::new(-0.40, 0.0, 0.0)), lie(0.6), Ease::Soft, [0.0; 3]);
    s.sees(0, q, Some(Spot::At(mouth)));
    // (it is held there. "Make a fist." They do as they are told: one does, with a new hand)
    let q = q + m.secsish(0.6 + 0.9 * j.cruel);
    s.cue(q - 0.3, What::Dread(0.3));
    s.shows(0, q - 0.3, 0.5, Feeling::Surprise, 0.6);
    let shut = wide(s, q, 0.16, -0.16, Ease::Hit);
    let at = Spot::At(mouth);
    s.sound(shut, "arm.mill.crack", at, 1.0, 0.8);
    s.cue(shut, What::Jolt(0.15));
    s.fx(shut - 0.02, 0.3, Fx::Shards, at, [0.0, 0.5, -1.0], 1.4);
    s.fx(shut, 0.4, Fx::Gush, at, [0.0, -0.1, -1.0], 0.9);
    s.fx(shut + 0.1, 0.35, Fx::Crackle, at, [0.0, 1.0, 0.0], 1.0);
    s.fx(shut + 0.4, 3.0, Fx::Oil, at, [0.0, -1.0, 0.0], 0.6);
    s.lay(arm, shut, 0.12, Spot::At(mouth + Vec3::new(-0.40, -0.03, 0.0)), Quat::from_rotation_z(PI * 0.5 - 0.10) * Quat::from_rotation_y(0.6), Ease::Hit, [0.0; 3]);
    s.shows(0, shut + 0.1, 1.6, Feeling::Fear, 1.0);
    if j.awake { s.say(shut + 0.7, Voice::Victim, "holds"); }
    s.say(shut + 1.6 + j.cruel, Voice::Staff, "somebody");
    // again, since it goes so well
    let mut q = shut + 0.9 + j.cruel * 0.8;
    for _ in 0..if s.dice.chance(0.3 + 0.5 * j.cruel) { 2 } else { 0 } { q = wide(s, q, 0.35, 0.35, Ease::Soft); q = wide(s, q + 0.1, 0.13, -0.18, Ease::Hit); s.sound(q, "arm.mill.crack", at, 0.8, 1.0); s.fx(q, 0.2, Fx::Shards, at, [0.0, 0.4, -1.0], 0.8); }
    let q = q + 0.6;
    // ---- they let go. It is laid back where it was; there will be another one tomorrow
    let q = wide(s, q, m.secsish(0.7), 0.8, Ease::Soft);
    let pl = &mut h[1];
    pl.t = q;
    let q = s.lay(arm, q, m.secsish(0.5), Spot::At(mouth + Vec3::new(-0.52, 0.16, -0.04)), lie(0.4), Ease::Soft, [0.0; 3]);
    let q = s.lay(arm, q, m.secsish(0.9), Spot::at([-1.05, TOP + 0.05, 0.60]), lie(-0.4), Ease::Soft, [0.0, 0.10, 0.0]);
    s.sound(q, "arm.mill.drop", Spot::at([-1.05, TOP, 0.60]), 0.5, 1.1);
    pl.t = q;
    s.open(pl, 0.9, 0.2, Ease::Out);
    s.wait(pl, 0.2);
    s.to(pl, Spot::at([-0.9, 1.5, 0.1]), 0.5, Ease::Soft);
    wide(s, q - 0.6, 1.0, 0.0, Ease::Soft);
    q
}

/// The other way about: knocked out of its pot, and pulled up by the roots.
fn takes_out(s: &mut Score, rig: &Rig, j: &Job, g: &Shed, m: &Hands, h: &mut [Hand; 3]) {
    let r = robin::Robin::of(rig);
    let kind = (j.kind as usize).min(6);
    let f = g.fit[kind];
    let far = -2.9f32;
    // ---- it comes in along the bench, and is somebody
    s.set(g.table, Dof::X, far);
    s.rides(rig, f, 0.0, 0.0, Spot::On(g.table, Vec3::Y * 0.005), Quat::IDENTITY, Ease::Line, [0.0; 3]);
    for i in 0..ROOTS { s.rides(rig, g.plug[i], 0.0, 0.0, Spot::On(f, port(i)), Quat::IDENTITY, Ease::Line, [0.0; 3]); }
    g.halves(s, 0.0, 0.0, 0.0, HIGH + 0.012, Ease::Line);
    s.set(g.pitch, Dof::Y, FULL);
    let d = g.planted() - Vec3::from(CUP);
    for (a, v) in [(Dof::X, d.x + far), (Dof::Y, d.y), (Dof::Z, d.z)] { s.set(g.bulb, a, v); }
    let secs = m.secsish(2.6);
    for (b, v) in [(g.table, 0.0), (g.bulb, d.x)] { s.go(b, Dof::X, 0.2, secs, v, Ease::Oil); }
    s.hum_to(0.2, secs, "arm.on.mill.belt", Spot::On(g.table, Vec3::ZERO), [0.5, 0.4], [1.0, 0.8]);
    let sits = Spot::On(g.table, Vec3::Y * NECK);
    s.perch(0, 0.0, 0.0, sits, Quat::IDENTITY, Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight * 0.7);
    s.sees(0, 0.0, Some(Spot::at([0.3, 1.7, -1.2])));
    r.opens(s, 0.4, true);
    let mut t = 0.2 + secs;
    s.cue(t, What::Jolt(0.05));
    if j.awake { s.say(t, Voice::Victim, "out"); }
    s.say(t + 1.2, Voice::Staff, "out");
    t += m.secsish(0.9 + 0.8 * j.cruel);
    // (out of habit they do what they do: good morning)
    t = g.jerks(s, rig, kind, 0, t + 0.3, 1.0, 0.4, true);
    // ---- held by the crown, and knocked with the knuckles all round, till it sounds hollow
    let (one, two) = h.split_at_mut(1);
    let (hd, pl) = (&mut one[0], &mut two[0]);
    hd.t = t - 1.6;
    s.point(hd, Way::DOWN, 0.6);
    s.open(hd, 1.0, 0.3, Ease::Out);
    let held = Spot::On(g.bulb, CROWN);
    s.to(hd, held.off([0.0, 0.30, 0.0]), m.secsish(1.0), Ease::Soft);
    s.to(hd, held, m.secsish(0.5), Ease::Soft);
    s.open(hd, 0.42, 0.3, Ease::Oil);
    s.wait(hd, 0.3);
    pl.t = hd.t - 0.8;
    let knocks = s.dice.int(5, 8);
    s.point(pl, Way::Dir(Vec3::new(0.85, -0.45, 0.25).normalize()), 0.5);
    s.open(pl, 0.0, 0.2, Ease::Soft);
    for i in 0..knocks {
        let a = 2.0 + 0.55 * (i % 4) as f32;
        let at = Spot::On(g.table, Vec3::new(-a.sin() * 0.215, HIGH + 0.12 + 0.02 * (i % 3) as f32, a.cos() * 0.215));
        s.to(pl, at.off([-0.12, 0.05, -0.05]), m.secsish(0.26), Ease::Soft);
        s.to(pl, at, 0.09, Ease::Hit);
        s.sound(pl.t, "arm.mill.pot", at, 0.8, 1.2 - 0.08 * i as f32);
        s.cue(pl.t, What::Hurt(0.12));
        s.fx(pl.t, 0.14, Fx::Shards, at, [-0.5, 0.4, -0.6], 0.6 + 0.1 * i as f32);
        s.shows(0, pl.t, 0.25, Feeling::Pain, 0.7);
        // (every blow opens it a hair)
        g.halves(s, pl.t, 0.06, 0.012 * (i + 1) as f32, HIGH + 0.012, Ease::Hit);
        s.go(g.pitch, Dof::Size, pl.t, 0.06, -0.035 * (i + 1) as f32, Ease::Hit);
        if s.dice.chance(0.3) { g.jerks(s, rig, kind, (i % 2) as usize, pl.t + 0.08, 0.3, 0.03, false); }
        // (it listens: is it hollow yet?)
        if i % 3 == 2 { s.to(pl, at.off([-0.10, 0.04, -0.05]), 0.25, Ease::Soft); s.wait(pl, m.secsish(0.5 + 0.7 * j.cruel)); }
    }
    t = pl.t + 0.2;
    g.halves(s, t, m.secsish(0.7), 0.40, HIGH + 0.012, Ease::Soft);
    s.sound(t + 0.1, "arm.mill.crack", Spot::On(g.table, Vec3::Y * HIGH), 0.7, 1.2);
    // (and what was round their neck comes away in one piece, with the shape of it inside)
    let q = s.go(g.pitch, Dof::Y, t + 0.3, m.secsish(0.6), FULL + 0.03, Ease::Out);
    s.go(g.pitch, Dof::Z, t + 0.5, m.secsish(0.5), -0.24, Ease::Soft);
    s.go(g.pitch, Dof::Y, q + 0.2, 0.35, 0.0, Ease::Drop);
    s.go(g.pitch, Dof::Size, q + 0.5, 0.15, -1.0, Ease::Line);
    s.fx(q + 0.5, 0.25, Fx::Shards, Spot::On(g.table, Vec3::new(0.0, 0.0, -0.30)), [0.0, 0.7, -1.0], 1.4);
    s.sound(q + 0.5, "arm.mill.crumble", Spot::On(g.table, Vec3::new(0.0, 0.0, -0.3)), 0.7, 1.0);
    g.halves(s, q + 0.4, 0.8, 0.62, 0.0, Ease::Soft);
    t = q + 0.3;
    // ---- up a little, and the roots, one after another. The last does not come
    let lifted = g.planted() + Vec3::Y * 0.24;
    s.perch(0, t, 0.05, Spot::On(g.bulb, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
    t = g.leads(s, t + 0.05, m.secsish(0.8), lifted, Ease::Oil);
    let mut order: Vec<usize> = (0..ROOTS).collect();
    s.dice.shuffle(&mut order);
    let pl = &mut h[1];
    pl.t = pl.t.max(t - 0.3);
    s.point(pl, Way::Dir(Vec3::new(0.75, -0.55, 0.12).normalize()), 0.3);
    for (c, i) in order.iter().copied().enumerate() {
        let b = g.plug[i];
        let last = c + 1 == ROOTS;
        let at = Spot::On(b, Vec3::new(0.0, 0.02, 0.0));
        s.open(pl, 0.7, 0.12, Ease::Out);
        s.to(pl, at.off([-0.06, 0.05, -0.03]), m.secsish(0.3), Ease::Soft);
        s.to(pl, at, m.secsish(0.15), Ease::Soft);
        s.open(pl, 0.05, 0.1, Ease::Hit);
        s.wait(pl, 0.1);
        if last {
            // ---- pulls; and pulls; and it tears, and what is in there stays in there
            for _ in 0..s.dice.int(2, 3) {
                let q = s.rides(rig, b, pl.t, 0.10, Spot::On(f, port(i) + Vec3::Y * 0.022), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
                g.jerks(s, rig, kind, c % 2, q, 0.9, 0.15, false);
                s.shows(0, q, 0.5, Feeling::Pain, 1.0);
                s.cue(q, What::Hurt(0.3));
                s.sound(q, "arm.mill.strain", at, 0.6, 1.3);
                pl.t = s.rides(rig, b, q + 0.1 + 0.3 * j.cruel, 0.2, Spot::On(f, port(i)), Quat::IDENTITY, Ease::Soft, [0.0; 3]) + 0.12;
            }
            s.say(pl.t - 0.2, Voice::Staff, "stays");
            s.sound(pl.t + 0.3, "arm.mill.cut", at, 0.7, 1.2);
            for l in 0..LINKS { s.shown(g.root[i] + l as Id, pl.t + 0.3, 0.08, false); }
            s.fx(pl.t + 0.3, 0.3, Fx::Gush, Spot::On(g.bulb, Vec3::Y * -0.04), [0.0, -1.0, 0.0], 0.5);
            s.cue(pl.t + 0.3, What::Hurt(0.6));
            s.shows(0, pl.t + 0.3, 1.0, Feeling::Pain, 1.0);
            s.to(pl, at.off([-0.20, 0.18, -0.10]), 0.25, Ease::Hit);
        } else {
            let q = s.rides(rig, b, pl.t, m.secsish(0.22), Spot::On(f, port(i) + Vec3::Y * 0.10), Quat::IDENTITY, *s.dice.clone().pick(&[Ease::Hit, Ease::Out, Ease::Oil]), [0.0; 3]);
            s.sound(q - 0.1, "arm.mill.root", at, 0.6, 1.1);
            g.jerks(s, rig, kind, c % 2, q - 0.12, 0.7, 0.05, false);
            let w = *s.dice.pick(&[Feeling::Joy, Feeling::Pain, Feeling::Surprise, Feeling::Grief]);
            s.shows(0, q - 0.1, 0.4, w, 1.0);
            s.cue(q, What::Hurt(0.12));
            s.fx(q - 0.1, 0.3, Fx::Oil, at, [0.0, -1.0, 0.0], 0.5);
            // (it swings back under the neck it came out of)
            s.rides(rig, b, q, 0.45, Spot::On(g.bulb, hangs(i)), Quat::IDENTITY, Ease::Snap, [0.0, 0.0, -0.05]);
            pl.t = q + 0.05;
            s.open(pl, 0.5, 0.1, Ease::Out);
            // (between one and the next it looks what that was, and what it did)
            s.to(pl, at.off([-0.16, 0.02, -0.12]), m.secsish(0.3), Ease::Soft);
            let look = m.secsish(0.25 + s.dice.range(0.1, 0.8) * (0.4 + j.cruel));
            s.wait(pl, look);
            if c == 1 && j.awake { s.say(pl.t - 0.2, Voice::Victim, "less"); }
        }
    }
    // ---- they are held up over it; it is asked once more, and answers without her
    let left = order[ROOTS - 1];
    let t = g.leads(s, h[1].t, m.secsish(0.8), lifted + Vec3::new(0.05, 0.30, -0.16), Ease::Soft);
    s.sees(0, t, Some(Spot::On(f, Vec3::new(0.0, 0.2, -0.2))));
    if j.awake { s.say(t + 0.2, Voice::Victim, "root"); }
    let q = g.jerks(s, rig, kind, 0, t + 0.6, 1.0, 0.5, true);
    s.shows(0, t + 0.9, 0.8, Feeling::Grief, 0.7);
    for (c, i) in order.iter().copied().filter(|i| *i != left).enumerate() {
        // (tucked in again)
        let t = q + 0.10 * c as f32;
        s.rides(rig, g.plug[i], t, 0.4, Spot::On(g.bulb, Vec3::new(hangs(i).x * 0.3, -0.02, hangs(i).z * 0.3)), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        g.root(s, i, t + 0.25, 0.2, false);
    }
    s.deed(q + 0.5, Deed::Serve(0));
    let p = Vec3::from(CUP);
    let t = g.leads(s, q + 0.6, m.secsish(1.4), p + Vec3::new(-0.05, 0.40, 0.12), Ease::Soft);
    let t = g.leads(s, t, m.secsish(0.7), p, Ease::Soft);
    s.sound(t, "arm.mill.latch", rig.at("robin.place"), 0.6, 1.0);
    s.perch(0, t, 0.05, rig.at("robin.neck"), Quat::IDENTITY, Ease::Line);
    s.power(0, t + 0.05, 0.05, Some(1.8));
    s.power(0, t + 0.2, 0.3, None);
    r.opens(s, t + 0.1, false);
    let hd = &mut h[0];
    hd.t = t + 0.3;
    s.open(hd, 1.0, 0.4, Ease::Out);
    s.wait(hd, 0.3);
    s.to(hd, Spot::At(p + Vec3::new(0.0, 0.62, 0.05)), m.secsish(0.5), Ease::Soft);
    s.home(hd, 1.0);
    // ---- the thing goes back on its hook, a drawer the richer
    let pl = &mut h[1];
    s.home(pl, 0.9);
    s.returns(rig, f, t - 0.6, m.secsish(1.8), Ease::Soft, [0.0, 0.2, -0.5]);
    s.sound(t - 0.6 + m.secsish(1.8), "arm.mill.hook_home", Spot::On(f, Vec3::Y * HIGH), 0.5, 1.1);
    for (b, x) in g.half.into_iter().zip([-1.0f32, 1.0]) { s.go(b, Dof::X, t, 0.8, x * 0.13, Ease::Soft); s.go(b, Dof::RY, t, 0.8, x * 11.7, Ease::Soft); }
    s.shown(g.plug[left], t - 0.7, 0.05, false);
    s.sound(t + 1.4, "arm.mill.clip", rig.at("robin.place"), 0.8, 1.0);
    if j.awake { s.say(t + 0.9, Voice::Victim, "drawer"); }
    let e = r.goes(s, (t + 1.8).max(h[0].t - 0.4));
    s.end(e);
}

use Temper::*;
const fn says(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever has the levers
    says(Voice::Staff, "choose", Any, "Now then. What has the street been wanting."),
    says(Voice::Staff, "choose", Fond, "I have just the thing for you. It has been empty since the frost."),
    says(Voice::Staff, "choose", Keen, "You will never have to walk again. Think of it like that."),
    says(Voice::Staff, "choose", Sour, "That one. Whoever ordered it can come and dust it."),
    says(Voice::Staff, "own", Any, "This one stays in the house. We always need hands."),
    says(Voice::Staff, "own", Fond, "You are to be one of us. Mind the paint."),
    says(Voice::Staff, "roots", Any, "Let us see what you have got in there."),
    says(Voice::Staff, "roots", Fond, "Oh, those are good roots. Somebody has looked after you."),
    says(Voice::Staff, "roots", Exact, "Six. There ought to be six. Yes."),
    says(Voice::Staff, "roots", Soft, "I am sorry. It is like a hair being pulled. It is like six hairs."),
    says(Voice::Staff, "plant", Any, "Do not try and help. You only move the wrong thing."),
    says(Voice::Staff, "plant", Keen, "You will take. I can always tell by the ears."),
    says(Voice::Staff, "wrong_root", Any, "No, that is the left. Everybody's left is somewhere else."),
    says(Voice::Staff, "wrong_root", Exact, "Four goes where five was. My mistake. It will not be written down."),
    says(Voice::Staff, "pitch", Any, "It is only warm. It sets while one is still thinking about it."),
    says(Voice::Staff, "pitch", Fond, "Chin up, my dear. Higher. There, now it has come to you."),
    says(Voice::Staff, "firm", Any, "And firm it down, so that nobody pulls you up again by the hair."),
    says(Voice::Staff, "firm", Soft, "I shall press very gently. I am told one feels it all the same."),
    says(Voice::Staff, "ask", Any, "Raise your right arm, please."),
    says(Voice::Staff, "ask", Any, "Shut your left hand."),
    says(Voice::Staff, "ask", Exact, "Swallow. Again. Now as if you meant it."),
    says(Voice::Staff, "ask", Keen, "Wave to me! Go on, wave to me!"),
    says(Voice::Staff, "ask_two", Any, "Only the one. Do try and move only the one."),
    says(Voice::Staff, "good_morning", Any, "Now say good morning. With all of it."),
    says(Voice::Staff, "good_morning", Fond, "And good morning, everybody! Isn't that nice? People will come in just for that."),
    says(Voice::Staff, "taken", Any, "It has taken. Water it once a week, and do not stand it in the sun."),
    says(Voice::Staff, "taken", Sour, "There. Next."),
    says(Voice::Staff, "taken", Soft, "It gets quieter after the first winter. They all say that."),
    says(Voice::Staff, "fist", Any, "Now make a fist for me."),
    says(Voice::Staff, "fist", Keen, "First thing it does is always the best. Make a fist!"),
    says(Voice::Staff, "somebody", Any, "That was somebody's, yes. Did you feel how well it closes?"),
    says(Voice::Staff, "somebody", Exact, "Four hundred and ten kilos. The last one never got over three."),
    says(Voice::Staff, "somebody", Soft, "They did not feel it. Not that one. It was only the arm."),
    says(Voice::Staff, "out", Any, "Somebody wants you back without the furniture."),
    says(Voice::Staff, "out", Sour, "Potted in March and out again in June. I should like to know what for."),
    says(Voice::Staff, "stays", Any, "That one has grown in. It will have to stay where it is."),
    says(Voice::Staff, "stays", Exact, "Five of six. I shall put it down as six."),
    // ---- whoever is planted
    says(Voice::Victim, "here", Pleads, "I am good with people. I am good with stairs. Please, I am good with stairs."),
    says(Voice::Victim, "here", Talks, "What a lovely lot of pots. Is it always so warm in here?"),
    says(Voice::Victim, "here", Proud, "I ran a house with eleven rooms."),
    says(Voice::Victim, "here", Numb, "Which one is mine?"),
    says(Voice::Victim, "hangs", Any, "I can see it from here. It has got a drawer. Why has it got a drawer?"),
    says(Voice::Victim, "hangs", Bargains, "Not the bell. I will be anything you like, only not the bell."),
    says(Voice::Victim, "pulled", Any, "That is not loose. That is not loose, that is me."),
    says(Voice::Victim, "pulled", Fights, "Let go of it. Let go of it!"),
    says(Voice::Victim, "jerk", Any, "Was that me? Something moved. Was that me?"),
    says(Voice::Victim, "jerk", Talks, "I only wanted to scratch my nose."),
    says(Voice::Victim, "pitch", Pleads, "Not over my mouth. Please. I will not say anything, only not over my mouth."),
    says(Voice::Victim, "pitch", Warns, "It does not come off. She told me. She said it does not come off."),
    says(Voice::Victim, "hand", Any, "I am. I am raising it. It is right up."),
    says(Voice::Victim, "hand", Any, "Where is my hand? I can feel it. It is cold, and there is money in it."),
    says(Voice::Victim, "hand", Proud, "I know perfectly well where my hand is."),
    says(Voice::Victim, "again", Any, "I did not do that. I did something else."),
    says(Voice::Victim, "again", Numb, "Good morning."),
    says(Voice::Victim, "holds", Any, "What have I got hold of? What is it? It is holding on to me."),
    says(Voice::Victim, "holds", Pleads, "Take it away. I can feel its fingers. Take it out of my hand."),
    says(Voice::Victim, "leaves", Any, "Who will turn my head, if I want to look at something?"),
    says(Voice::Victim, "leaves", Talks, "Will there be a window? I should be quite all right, with a window."),
    says(Voice::Victim, "leaves", Warns, "You on the shelf! Do not let them see your fingers move."),
    says(Voice::Victim, "out", Pleads, "Is it true? You are taking me out? All of me?"),
    says(Voice::Victim, "out", Numb, "Good morning. That will be four and six. Good morning."),
    says(Voice::Victim, "less", Any, "I have lost the drawer. It is gone. It is like a tooth."),
    says(Voice::Victim, "root", Any, "It is still doing it. I am here, and it is still doing it."),
    says(Voice::Victim, "root", Talks, "Look, it is waving. Somebody ought to tell it."),
    says(Voice::Victim, "drawer", Any, "When I want to point, something opens. Over there. I can hear it."),
];
