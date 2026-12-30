//! The Foreman, from outside. The cabin on stilts in the middle of the nave is he: six windows with lids of iron, a mouth of speaking tubes under the two in front, two crane arms at his shoulders, and four
//! legs like those of something that is getting up. His head is in the ceiling over the master desk (`control`), and whoever sits at that sits in him. He shuts five windows to see better with one. He holds
//! a frame over the ladle while he thinks about it aloud. He says which lever he would take, and writes down which one was taken. He wants the books to balance.
//!
//! The house builds the cabin and its legs out of blocks (`civ/own/great/hall.rs`): twelve metres by twelve, seven high, two windows to a wall, four metres by three. This is what lies round that. Its origin is
//! the middle of his floor; it looks (-z) at the street. It is no station: what he is about just now is said in every picture ([`About`]).

use super::foundry::lamp_on;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Reach, Spot, Way};
use crate::score::Ease;
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "foreman",
    name: "the Foreman",
    sort: Sort::Fitting,
    room: [16.0, 16.0, 30.0],
    options: &[
        Choice { id: "look", name: "Look at something", about: "Five windows shut, and he sees better with the sixth.", takes: takes::NOTHING },
        Choice { id: "think", name: "Think it over", about: "He holds a frame over the ladle while he does.", takes: takes::NOTHING },
        Choice { id: "tell", name: "Say which lever", about: "Quietly, by all the tubes at once.", takes: takes::NOTHING },
        Choice { id: "weigh", name: "Weigh one wall against the other", about: "An arm to the left and an arm to the right. One of them sinks.", takes: takes::NOTHING },
        Choice { id: "shut", name: "Shut his eyes", about: "All six. It is quite dark in there, then, and quite quiet out here.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [-6.0, 24.0, -10.0, 46.0],
};

/// His six windows: the middle of each, on his floor, and which way it looks, degrees (nought: to the street; to his left as he looks there: +).
pub const EYES: [(P3, f32); 6] = [([-3.0, 2.5, -6.0], 0.0), ([3.0, 2.5, -6.0], 0.0), ([-6.0, 2.5, -3.0], 90.0), ([-6.0, 2.5, 3.0], 90.0), ([6.0, 2.5, -3.0], -90.0), ([6.0, 2.5, 3.0], -90.0)];
/// A window is so wide and so high.
const WIDE: f32 = 4.0;
const HIGH: f32 = 3.0;
/// So many plates to a lid, upper and lower.
const PLATES: usize = 4;
const TUBES: usize = 9;
/// Where his legs are, and how far down the floor of the hall is.
pub const LEGS: [[f32; 2]; 4] = [[-4.5, -4.5], [4.5, -4.5], [-4.5, 4.5], [4.5, 4.5]];
const FLOOR: f32 = -21.0;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let plate = if black { S::PLATE_DARK } else { S::PLATE_RUST };
    // ------------------------------------------------------------------ six windows, and before each two lids of plates that slide over one another, as an armadillo is made
    for (i, (at, deg)) in EYES.into_iter().enumerate() {
        k.turned([0.0; 3], [0.0, deg, 0.0], |k| {
            // (from here on the window looks to -z, and its middle is where it is when one turns the cabin round)
            let c = Quat::from_rotation_y(-deg.to_radians()) * Vec3::from(at);
            k.moved(c.into(), |k| {
                // the brow, and what he has cried out of the corners in all that time
                k.gut(&(0..=14).map(|q| { let a = (q as f32 / 14.0 - 0.5) * 2.5; (Vec3::new(a.sin() * 2.55, a.cos() * 2.05 - 0.10, -0.22 - 0.42 * a.cos()), 0.15 + 0.07 * a.cos()) }).collect::<Vec<_>>(), 7, bone);
                k.gut(&(0..=12).map(|q| { let a = (q as f32 / 12.0 - 0.5) * 2.2; (Vec3::new(a.sin() * 2.40, -a.cos() * 1.78 - 0.06, -0.18 - 0.22 * a.cos()), 0.10 + 0.05 * a.cos()) }).collect::<Vec<_>>(), 6, bone);
                for x in [-1.0f32, 1.0] { k.lathe([x * 2.22, 0.0, -0.05], [x, 0.0, 0.0], &[[0.30, 0.0], [0.34, 0.06], [0.22, 0.12], [0.10, 0.16]], 12, S::IRON); }
                // (a small red lamp over it; and on two of them a wiper, for the soot)
                k.part(&format!("glow.{i}"), [0.0, 2.02, -0.86], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.13, 0.04], [0.09, 0.12]], 9, S::LAMP_RED); k.lamp([0.0, 0.0, -0.3], [1.0, 0.14, 0.07], 5.0); });
                if i % 3 == 1 { k.part(&format!("wiper.{i}"), [-0.6, -1.36, -0.18], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 1.9, 0.0], 0.026, 5, S::STEEL); k.cube([0.0, 1.35, 0.03], [0.05, 1.5, 0.05], S::RUBBER); k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.09, 0.0], [0.07, 0.07]], 8, S::IRON); }); }
                for (lid, up) in [("upper", 1.0f32), ("lower", -1.0)] {
                    for q in 0..PLATES {
                        // (each is a slice of a drum that lies across the window; when he shuts it the slices come out from behind one another)
                        let r = 1.78 - 0.045 * q as f32;
                        k.part(&format!("{lid}.{i}.{q}"), [0.0, 0.0, 0.05], |k| {
                            let deep = 0.62;
                            let arc = |a: f32, r: f32| Vec3::new(0.0, a.sin() * r * up, -a.cos() * r * deep);
                            let n = 3;
                            // (made shut: the first covers from the middle of the window to a quarter of the way up)
                            let (a0, a1) = (0.0 + 0.395 * q as f32, 0.0 + 0.395 * (q + 1) as f32 + 0.06);
                            for j in 0..n {
                                let (u, w) = (a0 + (a1 - a0) * j as f32 / n as f32, a0 + (a1 - a0) * (j + 1) as f32 / n as f32);
                                let x = WIDE * 0.5 + 0.10 - 0.02 * q as f32;
                                let (p, o) = (arc(u, r), arc(w, r));
                                let (pi, oi) = (arc(u, r - 0.05), arc(w, r - 0.05));
                                let c = |x: f32, v: Vec3| [x, v.y, v.z];
                                let (lo, hi, loi, hii) = if up > 0.0 { (p, o, pi, oi) } else { (o, p, oi, pi) };
                                k.hull([c(-x, lo), c(x, lo), c(x, loi), c(-x, loi), c(-x, hi), c(x, hi), c(x, hii), c(-x, hii)], if q == 2 && i == 4 { S::RUSTED } else { plate });
                            }
                            if q == 0 { let e = arc(0.0, r + 0.01); k.gut(&[(Vec3::new(-2.05, e.y, e.z), 0.045), (Vec3::new(0.0, e.y, e.z - 0.02), 0.060), (Vec3::new(2.05, e.y, e.z), 0.045)], 6, bone); for x in 0..9 { let x = -1.76 + 0.44 * x as f32; k.cone([x, e.y - 0.01 * up, e.z - 0.03], [x * 1.03, e.y + 0.05 * up, e.z - 0.34], 0.026, 0.006, 5, S::BLACK_IRON); } }
                            k.rivets(arc(a1 - 0.08, r + 0.006).with_x(-1.7).into(), arc(a1 - 0.08, r + 0.006).with_x(1.7).into(), arc(a1 - 0.08, 1.0).into(), 9, 0.026, S::STEEL);
                        });
                    }
                }
            });
        });
    }
    // ------------------------------------------------------------------ what all of that is hung on: a harness of iron round the cabin, two girths and a strap down each corner and between every two windows
    for y in [0.42f32, 4.72] { for (a, b) in [([-6.08f32, -6.08f32], [6.08f32, -6.08f32]), ([6.08, -6.08], [6.08, 6.08]), ([6.08, 6.08], [-6.08, 6.08]), ([-6.08, 6.08], [-6.08, -6.08])] { k.beam([a[0], y, a[1]], [b[0], y, b[1]], 0.24, 0.12, S::BLACK_IRON); } }
    for (x, z) in [(-6.08f32, -6.08f32), (6.08, -6.08), (-6.08, 6.08), (6.08, 6.08), (0.0, -6.08), (-6.08, 0.0), (6.08, 0.0), (0.0, 6.08), (-5.30, -6.08), (5.30, -6.08), (-0.70, -6.08), (0.70, -6.08), (-6.08, -5.30), (-6.08, 5.30), (-6.08, -0.70), (-6.08, 0.70), (6.08, -5.30), (6.08, 5.30), (6.08, -0.70), (6.08, 0.70)] { k.beam([x, 0.42, z], [x, 4.72, z], 0.16, 0.12, S::BLACK_IRON); }
    // ------------------------------------------------------------------ his mouth: nine speaking tubes under the front, each with a flap; what he says comes out of all of them, and never at quite the same moment
    for i in 0..TUBES {
        let u = i as f32 / (TUBES - 1) as f32 * 2.0 - 1.0;
        let (x, y) = (u * 1.95, -0.10 - 0.62 * (1.0 - u * u) - 0.10 * (i % 2) as f32);
        let e = 0.62 + 0.30 * ((i * 4) % 5) as f32 / 4.0;
        k.main_pipe(&[[x * 0.55, 0.50, -6.02], [x * 0.75, 0.10, -6.25], [x * 0.95, y + 0.10, -6.36], [x, y, -6.50]], 0.075 * e + 0.02, if i % 3 == 2 { S::COPPER_PIPE } else { S::IRON });
        k.lathe([x, y, -6.50], [u * 0.25, -0.22, -1.0], &[[0.09 * e, 0.0], [0.11 * e, 0.10 * e], [0.18 * e, 0.24 * e], [0.31 * e, 0.36 * e], [0.35 * e, 0.40 * e], [0.30 * e, 0.38 * e], [0.13 * e, 0.20 * e]], 12, if i % 3 == 2 { S::COPPER } else { bright });
        k.part_r(&format!("flap.{i}"), [x + u * 0.09 * e, y - 0.085 * e + 0.34 * e, -6.50 - 0.40 * e], [-12.0, -u * 14.0, 0.0], |k| { k.tube([0.0, -0.34 * e, -0.012], [0.0, -0.34 * e, 0.012], 0.33 * e, 12, plate); k.tube([-0.10, 0.0, 0.0], [0.10, 0.0, 0.0], 0.022, 6, S::STEEL); });
    }
    k.gut(&[(Vec3::new(-2.5, 0.30, -6.18), 0.10), (Vec3::new(-1.3, -0.70, -6.30), 0.12), (Vec3::new(0.0, -1.02, -6.36), 0.13), (Vec3::new(1.3, -0.70, -6.30), 0.12), (Vec3::new(2.5, 0.30, -6.18), 0.10)], 7, bone);
    // ------------------------------------------------------------------ under him: a belly. Ribs from leg to leg, and in them what digests: three boilers in hammocks of chain
    k.spine(&[[0.0, -1.25, 5.4], [0.0, -1.55, 2.0], [0.0, -1.60, -2.0], [0.0, -1.20, -5.4]], [0.0, 1.0, 0.0], 0.55, 0.42, bone);
    for i in 0..7 { let z = -4.4 + 1.46 * i as f32; let d = 1.75 - 0.75 * (z / 5.0).powi(2); k.both(|k| { k.gut(&[(Vec3::new(5.6, -1.05, z), 0.13), (Vec3::new(4.5, -1.35 - d * 0.7, z), 0.12), (Vec3::new(2.4, -1.70 - d, z), 0.10), (Vec3::new(0.55, -1.75 - d * 0.75, z), 0.055)], 6, bone); }); }
    k.part("belly", [0.0, -2.05, 0.0], |k| {
        for (x, z, r, l) in [(-1.7f32, -0.6f32, 0.80f32, 3.0f32), (1.5, 0.4, 0.95, 3.4), (0.0, 2.6, 0.62, 2.2)] { k.lathe([x, -0.45, z - l * 0.5], [0.0, 0.0, 1.0], &[[r * 0.35, 0.0], [r * 0.85, 0.22], [r, 0.55], [r, l - 0.55], [r * 0.85, l - 0.22], [r * 0.35, l]], 14, if r > 0.9 { S::TANK } else { plate }); }
        k.main_pipe(&[[-1.7, -1.1, 0.4], [-0.6, -1.7, 0.9], [0.7, -1.6, 0.2], [1.5, -1.3, -0.6]], 0.19, S::COPPER_PIPE);
        k.part("glow.belly", [0.7, -1.72, 0.2], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.26, 0.05], [0.24, 0.12], [0.10, 0.16]], 10, S::EMBER); k.lamp([0.0, -0.5, 0.0], [1.0, 0.40, 0.14], 11.0); });
    });
    for (i, (a, b)) in [([-4.6f32, -1.1f32, -3.6f32], [-1.7f32, -2.6f32, -1.6f32]), ([4.6, -1.1, -3.6], [1.5, -2.7, -1.0]), ([-4.6, -1.1, 3.6], [-0.4, -2.5, 3.0]), ([4.6, -1.1, 3.6], [1.6, -2.7, 1.8]), ([-3.2, -1.1, 0.0], [-1.9, -2.9, 0.4])].into_iter().enumerate() { let belly = id(k, "belly"); k.hose(&format!("gut.{i}"), (crate::kit::BASE, a, [0.0, -1.0, 0.0]), (belly, [b[0], b[1] + 2.05, b[2]], [0.0, 0.3, 0.0]), 5.4 + 0.5 * i as f32, 0.15, S::HOSE); }
    // ------------------------------------------------------------------ four legs: over the posts of the house a thigh, a knee, a shin and a foot with three toes, all of them turned outwards, as of something that is getting up
    for (i, [x, z]) in LEGS.into_iter().enumerate() {
        let deg = (-x).atan2(-z).to_degrees();
        k.within(glam::Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()), Vec3::new(x, 0.0, z)), |k| {
            // (from here on out is -z)
            for q in 0..6 { let (sn, c) = ((q as f32 + 0.5) / 6.0 * TAU).sin_cos(); let w = |r: f32, y: f32, z: f32| Vec3::new(sn * r, y, -c * r + z); k.gut(&[(w(1.15, -1.0, 0.0), 0.16), (w(1.05, -3.5, -0.20), 0.25), (w(0.92, -6.5, -0.42), 0.20), (w(0.86, -9.0, -0.62), 0.13)], 6, bone); k.gut(&[(w(0.86, -11.4, -0.60), 0.13), (w(0.96, -13.2, 0.06), 0.24), (w(0.82, -16.0, 0.14), 0.17), (w(0.78, -19.2, 0.0), 0.12)], 6, bone); }
            for a in [-0.55f32, 0.0, 0.55] { k.gut(&[(Vec3::new(a * 1.6, -1.4, 1.15), 0.05), (Vec3::new(a * 1.5, -6.0, 1.28), 0.13), (Vec3::new(a, -10.0, 0.95), 0.06), (Vec3::new(a * 0.8, -14.0, 1.10), 0.11), (Vec3::new(a * 0.6, -19.6, 0.85), 0.05)], 5, if black { S::SINEW_DARK } else { S::SINEW }); }
            // (what holds the thigh and the shin together: a drum across, two rings into which the bones go, and a pin through all of it)
            k.tube([-1.25, -10.2, -0.60], [1.25, -10.2, -0.60], 0.62, 14, S::BLACK_IRON);
            for x in [-1.32f32, 1.32] { k.lathe([x, -10.2, -0.60], [x.signum(), 0.0, 0.0], &[[0.80, 0.0], [0.86, 0.08], [0.50, 0.16], [0.22, 0.30]], 12, bright); }
            for (y, z) in [(-9.05f32, -0.62f32), (-11.35, -0.60)] { k.gut(&(0..=12).map(|q| { let (sn, c) = (q as f32 / 12.0 * TAU).sin_cos(); (Vec3::new(sn * 0.90, y, -c * 0.90 + z), 0.17) }).collect::<Vec<_>>(), 6, S::IRON); for x in [-0.62f32, 0.62] { k.beam([x, y, z], [x, -10.2, -0.60], 0.26, 0.40, S::BLACK_IRON); } }
            k.part(&format!("knee.{i}"), [0.0, -10.2, -0.95], |k| { k.loft(&[([0.0, 1.05, 0.10], [0.80, 0.30], 2.4), ([0.0, 0.35, -0.24], [1.50, 0.62], 2.6), ([0.0, -0.45, -0.22], [1.36, 0.58], 2.6), ([0.0, -1.10, 0.12], [0.70, 0.26], 2.4)], [0.0, 1.0, 0.0], 10, plate); k.bolt([0.0, 0.0, -0.52], [0.0, 0.0, -1.0], 0.14, S::STEEL); });
            for s_ in [-1.0f32, 1.0] { k.main_pipe(&[[s_ * 0.98, -2.0, 0.30], [s_ * 1.20, -7.5, 0.10], [s_ * 1.02, -10.4, -0.20], [s_ * 1.10, -14.0, 0.20], [s_ * 0.90, -19.4, 0.10]], 0.075, if s_ > 0.0 { S::COPPER_PIPE } else { S::IRON }); }
            // the foot
            k.lathe([0.0, FLOOR + 1.35, 0.0], [0.0, -1.0, 0.0], &[[0.95, 0.0], [1.05, 0.10], [0.98, 0.42], [1.30, 0.95], [1.42, 1.30]], 14, S::BLACK_IRON).band(F::Skin, 1.02, 0.16, S::HAZARD);
            for (t, a) in [-44.0f32, 0.0, 44.0].into_iter().enumerate() {
                let (sn, c) = a.to_radians().sin_cos();
                k.part_r(&format!("toe.{i}.{t}"), [sn * 1.10, FLOOR + 0.62, -c * 1.10], [0.0, -a, 0.0], |k| {
                    k.tube([-0.30, 0.0, 0.0], [0.30, 0.0, 0.0], 0.24, 9, S::STEEL);
                    k.gut(&[(Vec3::ZERO, 0.27), (Vec3::new(0.0, 0.12, -0.42), 0.24), (Vec3::new(0.0, -0.06, -0.82), 0.20)], 7, bone);
                    k.part(&format!("claw.{i}.{t}"), [0.0, -0.08, -0.86], |k| { k.tube([-0.20, 0.0, 0.0], [0.20, 0.0, 0.0], 0.17, 8, S::STEEL); k.gut(&[(Vec3::ZERO, 0.19), (Vec3::new(0.0, -0.10, -0.34), 0.15), (Vec3::new(0.0, -0.38, -0.60), 0.07), (Vec3::new(0.0, -0.53, -0.66), 0.018)], 7, if black { S::STEEL } else { S::BLADE }); });
                });
            }
        });
    }
    // ------------------------------------------------------------------ two arms, each as long as the hall is wide to one side of him; they hang from his shoulders, folded, like those of a mantis
    k.bare = true;
    for (n, x) in [("left", -1.0f32), ("right", 1.0)] {
        k.lathe([x * 5.9, 6.3, 2.6], [x, 0.10, 0.0], &[[1.05, 0.0], [1.15, 0.20], [0.85, 0.62], [0.50, 0.80]], 14, S::BLACK_IRON).band(F::Skin, 0.04, 0.12, S::HAZARD);
        k.arm(n, [x * 6.55, 6.4, 2.6], [0.0, 0.0, -x * 62.0], Size { upper: 7.6, fore: 8.2, heft: 0.62 }, if black { Look::Insect } else { Look::Bone }, Tool::Claw(4, 1.15));
    }
    k.bare = false;
    for a in 0..2 { let (f, u) = (k.arms[a].foot, k.arms[a].upper); let x = if a == 0 { -1.0f32 } else { 1.0 }; let _ = x; k.ram_between(&format!("ram.{a}"), f, [0.0, 0.35, 0.62], u, [0.0, 4.6, 0.36], 0.13, 3.9); }
    // (from each hangs a hook on four chains: that is where he holds a frame by)
    for (a, n) in [(0usize, "left"), (1, "right")] { let t = k.arms[a].tool; k.on(t, |k| k.part(&format!("hook.{n}"), [0.0, -1.35, 0.0], |k| { k.lathe([0.0, 0.20, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.13, 0.06], [0.13, 0.22], [0.06, 0.30]], 9, S::IRON); k.hook([0.0, -0.02, 0.0], 0.42, S::STEEL); })); }
    // ------------------------------------------------------------------ on his roof: a crown of small red lamps that goes round, and a hat of plate that somebody has given him
    // (it turns on a collar round the mast, that goes up through the middle of him)
    k.collar([0.0, 6.22, 0.0], &[[1.34, 0.0], [1.34, 0.16], [1.18, 0.22], [1.18, 1.15], [1.26, 1.20], [1.06, 1.20], [1.06, 0.0]], 16, S::BLACK_IRON);
    // (two straps go over the roof, from corner to corner, and hold it)
    for (x, z) in [(-6.08f32, -6.08f32), (6.08, -6.08), (-6.08, 6.08), (6.08, 6.08)] { k.beam([x, 4.60, z], [x, 6.32, z], 0.24, 0.24, S::BLACK_IRON); k.beam([x, 6.29, z], [x * 0.14, 6.29, z * 0.14], 0.26, 0.10, S::BLACK_IRON); k.bolt([x * 0.55, 6.34, z * 0.55], [0.0, 1.0, 0.0], 0.07, S::STEEL); }
    k.part("crown", [0.0, 7.45, 0.0], |k| {
        k.gut(&(0..=20).map(|i| { let (sn, c) = (i as f32 / 20.0 * TAU).sin_cos(); (Vec3::new(sn * 1.16, -0.02, -c * 1.16), 0.085) }).collect::<Vec<_>>(), 6, S::STEEL);
        for i in 0..8 { let (sn, c) = (i as f32 / 8.0 * TAU).sin_cos(); k.beam([sn * 1.14, -0.03, -c * 1.14], [sn * 4.40, -0.04, -c * 4.40], 0.07, 0.09, S::IRON); }
        for i in 0..16 { let (sn, c) = (i as f32 / 16.0 * TAU).sin_cos(); k.lathe([sn * 4.4, -0.05, -c * 4.4], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.13, 0.04], [0.08, 0.16]], 8, if i % 4 == 0 { S::LAMP_AMBER } else { S::LAMP_RED }); }
        k.gut(&(0..=32).map(|i| { let (sn, c) = (i as f32 / 32.0 * TAU).sin_cos(); (Vec3::new(sn * 4.4, -0.04, -c * 4.4), 0.055) }).collect::<Vec<_>>(), 5, S::IRON);
        for i in 0..4 { let (sn, c) = (i as f32 / 4.0 * TAU).sin_cos(); k.lamp([sn * 4.4, 0.4, -c * 4.4], [1.0, 0.20, 0.10], 6.0); }
    });
}
fn id(k: &Bench, name: &str) -> Id {
    k.bones.iter().position(|b| b.name == name).unwrap_or(0) as Id
}

/// What he is about just now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct About {
    /// how far each of his windows is shut, 0 open .. 1
    pub lids: [f32; 6],
    /// where his two hands are, in his own room, and how much of that is meant (0: they hang folded at his sides); how far they are open
    pub hands: [(Vec3, f32, f32); 2],
    /// how loudly he is saying something, 0 .. 1
    pub speaks: f32,
    /// how much is on his mind: his knees and toes say so
    pub tense: f32,
    pub clock: f32,
    pub beat: f32,
}
impl Default for About {
    fn default() -> About {
        About { lids: [0.0; 6], hands: [(Vec3::ZERO, 0.0, 0.3); 2], speaks: 0.0, tense: 0.0, clock: 0.0, beat: 0.0 }
    }
}
fn s01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// With which of his windows he sees a place best.
pub fn eye_for(to: Vec3) -> usize {
    (0..6).max_by(|a, b| { let v = |i: usize| { let (at, deg) = EYES[i]; let d = to - Vec3::from(at); let (sn, c) = deg.to_radians().sin_cos(); d.normalize_or_zero().dot(Vec3::new(-sn, 0.0, -c)) }; v(*a).total_cmp(&v(*b)) }).unwrap_or(0)
}
/// So he looks at something: five are shut, one after the other, and the sixth narrows a little. `u`: seconds since he began; `long`: for how long.
pub fn looks(to: Vec3, u: f32, long: f32) -> [f32; 6] {
    let best = eye_for(to);
    let mut v = [0.0; 6];
    let mut n = 0.0;
    for (i, l) in v.iter_mut().enumerate() {
        if i == best { *l = 0.22 * s01((u - 1.4) / 0.8) * (1.0 - s01((u - long + 0.8) / 0.8)); continue; }
        *l = s01((u - 0.20 * n) / 0.45) * (1.0 - s01((u - long + 1.2 - 0.16 * n) / 0.9));
        n += 1.0;
    }
    v
}
/// Where a hand of his hangs when he wants nothing.
fn folded(x: f32) -> (Vec3, Vec3) {
    (Vec3::new(x * 8.4, -3.2, -1.6), Vec3::new(-x * 0.10, -1.0, -0.15).normalize())
}
/// He stands so.
pub fn stands(rig: &Rig, p: &mut Pose, q: &About) {
    let c = q.clock;
    for i in 0..6 {
        // (each blinks by itself, now and then; never all of them at once)
        let k = (c / 7.3 + i as f32 * 0.37).fract() * 7.3;
        let blink = s01(k / 0.10) * (1.0 - s01((k - 0.16) / 0.16)) * if (c / 7.3 + i as f32 * 0.37).floor() as i64 % 3 == 0 { 1.0 } else { 0.0 };
        let shut = q.lids[i].max(blink * (1.0 - q.lids[i])).clamp(0.0, 1.0);
        for (lid, up, share) in [("upper", 1.0f32, 1.0f32), ("lower", -1.0, 0.86)] {
            for n in 0..PLATES {
                // (open, all four lie behind the last, over the brow; and the further one has to come the later it sets out)
                let far = (PLATES - n) as f32 * 0.395 + 0.12;
                let open = 1.0 - shut * share;
                p.turn(rig.bone(&format!("{lid}.{i}.{n}")), Vec3::X, up * (far * open).to_degrees());
            }
        }
        p.lamp[lamp_on(rig, &format!("glow.{i}"))] *= 0.30 + 0.9 * (1.0 - shut) * (0.8 + 0.2 * stir(c * 2.0, 60 + i as u64));
        if let Some(w) = rig.has(&format!("wiper.{i}")) { let u = (c / 23.0 + i as f32 * 0.21).fract() * 23.0; let v = if u < 5.2 { (u / 5.2 * TAU * 2.0).cos() } else { 1.0 }; p.turn(w, Vec3::Z, -46.0 + 46.0 * (1.0 - v)); }
    }
    for i in 0..TUBES { let v = (0.5 + 0.5 * stir(c * 6.5 + i as f32 * 0.31, 80 + i as u64)) * q.speaks; p.turn(rig.bone(&format!("flap.{i}")), Vec3::X, 7.0 * (0.5 + 0.5 * stir(c * 0.7, 90 + i as u64)) + 58.0 * v); }
    // ---- it goes to and fro in him; his knees give a little, his toes take hold of the floor
    let b = (q.beat / 8.0).rem_euclid(1.0) * TAU;
    p.slide(rig.bone("belly"), Vec3::new(0.05 * stir(c * 0.2, 5), -0.10 * b.sin(), 0.0));
    p.lamp[lamp_on(rig, "glow.belly")] *= 0.75 + 0.35 * b.sin();
    for i in 0..4 {
        let own = stir(c * 0.13, 30 + i as u64);
        let much = (0.35 + 0.65 * q.tense) * (0.5 + 0.5 * own);
        p.slide(rig.bone(&format!("knee.{i}")), Vec3::new(0.0, 0.16 * own, -0.10 * much));
        for t in 0..3 {
            let g = (0.5 + 0.5 * stir(c * 0.31 + t as f32 * 0.7, 40 + 3 * i as u64 + t as u64)) * (0.4 + 0.6 * q.tense);
            p.turn(rig.bone(&format!("toe.{i}.{t}")), Vec3::X, 13.0 * g);
            p.turn(rig.bone(&format!("claw.{i}.{t}")), Vec3::X, -16.0 * g);
        }
    }
    p.turn(rig.bone("crown"), Vec3::Y, -(q.beat * 5.625).rem_euclid(360.0));
    // ---- two arms
    for (a, (n, x)) in [("left", -1.0f32), ("right", 1.0)].into_iter().enumerate() {
        let (at, much, open) = q.hands[a];
        let (rest, way) = folded(x);
        let rest = rest + Vec3::new(0.0, 0.10, 0.16) * stir(c * 0.21, 70 + a as u64);
        let k = s01(much);
        // (it does not go there straight: out first, clear of him, and then over)
        let out = Vec3::new(x * 3.0, 2.2, 0.0) * (4.0 * k * (1.0 - k));
        let tip = rest.lerp(at, k) + out + Vec3::Y * 0.12 * stir(c * 0.4, 75 + a as u64) * k;
        let w = Way::Dir(way.lerp(Vec3::NEG_Y, k).normalize_or(Vec3::NEG_Y));
        let s = Spot::At(tip);
        p.reach[rig.arm(n)] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.18 + (open - 0.18) * k, shake: Vec3::ZERO });
        p.turn(rig.bone(&format!("hook.{n}")), Vec3::Z, 4.0 * stir(c * 0.37, 77 + a as u64));
    }
}
/// By himself, for whoever draws him into the hall: he goes from window to window, by the clock; at whatever is before him (`at`, in his own room) he looks for a while with one of them, and then not; and when
/// somebody is loose (`hunts`) all six are open, and he does not blink. `thinks`: somebody is over the ladle, for so many seconds; then he has a hand there, and thinks about it aloud, and everything else has to wait.
pub fn watches(rig: &Rig, p: &mut Pose, at: Option<Vec3>, hunts: bool, thinks: Option<f32>, clock: f32) {
    let mut q = About { clock, beat: clock / 1.165, tense: if hunts { 1.0 } else { 0.3 }, ..Default::default() };
    let slot = (clock / 23.0).floor();
    let u = clock - slot * 23.0;
    if let Some(t) = thinks.filter(|_| !hunts) {
        thinks_about_it(&mut q, t);
    } else if !hunts {
        // (one time in three it is whoever stands there. Else it is somebody at whom nobody else is looking)
        let whom = match at { Some(a) if slot as i64 % 3 == 1 => a, _ => { let i = (crate::dice::mix(slot as u64 ^ 0xF0E) % 6) as usize; let (e, deg) = EYES[i]; let (sn, c) = deg.to_radians().sin_cos(); Vec3::from(e) + Vec3::new(-sn, -0.2, -c) * 9.0 } };
        if u < 11.0 { q.lids = looks(whom, u, 10.0); }
        // (and in between he sees how the two walls stand)
        if (12.0..21.0).contains(&u) && slot as i64 % 2 == 0 { q.hands = weighs(stir(clock * 0.21, 91), s01((u - 12.0) / 2.0) * (1.0 - s01((u - 18.5) / 2.0))); }
        q.speaks = (0.5 * stir(clock * 0.09, 92)).max(0.0);
    } else { q.speaks = 0.8; }
    stands(rig, p, &q);
}
/// A hand over the ladle, all his windows shut but the one through which he sees it; and one hears him think.
fn thinks_about_it(q: &mut About, t: f32) {
    let k = s01((t - 0.5) / 3.0) * (1.0 - s01((t - 12.0) / 2.5));
    q.hands[1] = (LADLE.into(), k, 0.05);
    (q.tense, q.speaks) = (0.8, 0.4 * k);
    q.lids = looks(LADLE.into(), t, 15.0);
}
/// The one wall against the other: his two hands as pans, the heavier one lower. `less`: how much heavier the left one is, -1 .. 1; `u`: how far he has them out, 0 .. 1.
pub fn weighs(less: f32, u: f32) -> [(Vec3, f32, f32); 2] {
    let d = 1.7 * less.clamp(-1.0, 1.0);
    [(Vec3::new(-13.2, 2.6 - d, -3.2), u, 0.55), (Vec3::new(13.2, 2.6 + d, -3.2), u, 0.55)]
}
/// Over the ladle, in his own room, by which hand: there he holds a frame while he thinks.
pub const LADLE: P3 = [6.5, -2.2, 15.2];

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let c = n.clock;
    let t = n.t.unwrap_or(0.0);
    let mut q = About { clock: c, beat: super::tower_kit::beat(n), tense: 0.3, ..Default::default() };
    // (for whoever tries it out: `state` .1 looks, .3 thinks, .5 tells, .7 weighs, .9 shuts them all)
    match (n.state * 5.0) as i32 {
        _ if n.t.is_none() => { if let Some(e) = n.eyes { if n.clocks.near >= 0.0 { q.lids = looks(e, n.clocks.near, 9e9); } } }
        1 => thinks_about_it(&mut q, t),
        2 => { q.speaks = s01(t - 0.5) * (1.0 - s01((t - 6.0) / 1.0)); q.lids = [0.35; 6]; }
        3 => { q.hands = weighs((c * 0.35).sin() * 0.7, s01(t / 3.0) * (1.0 - s01((t - 12.0) / 2.5))); }
        4 => { for (i, l) in q.lids.iter_mut().enumerate() { *l = s01((t - 0.3 - 0.22 * i as f32) / 0.7) * (1.0 - s01((t - 10.0 - 0.1 * i as f32) / 0.8)); } }
        _ => q.lids = looks(Vec3::new(-20.0, 4.0, -9.0), t, 13.0),
    }
    stands(rig, p, &q);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let _ = Ease::Line;
    s.end(15.0);
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever he looks at, five of his windows are shut, and the one that is not is on that side of him.
    #[test]
    fn he_looks_with_the_one_that_sees_it_best() {
        for (to, side) in [(Vec3::new(-20.0, 3.0, -3.0), 2usize), (Vec3::new(20.0, 3.0, 3.0), 5), (Vec3::new(-2.0, 0.0, -30.0), 0), (Vec3::new(2.5, 0.0, -30.0), 1)] {
            let v = looks(to, 4.0, 10.0);
            assert_eq!(eye_for(to), side, "{to:?}");
            assert!(v.iter().filter(|l| **l > 0.95).count() == 5 && v[side] < 0.4, "{v:?}");
            assert!(looks(to, 10.0, 10.0).iter().all(|l| *l < 0.05));
        }
    }
    /// His hands get as far as the ladle, and to either side as far as he wants to weigh; and folded they are clear of his own wall.
    #[test]
    fn his_hands_reach_what_he_wants() {
        let rig = MAKE.bones(&Spec::default());
        for (hands, at) in [([(Vec3::ZERO, 0.0, 0.3), (Vec3::from(LADLE), 1.0, 0.1)], [None, Some(Vec3::from(LADLE))]), (weighs(0.8, 1.0), [Some(weighs(0.8, 1.0)[0].0), Some(weighs(0.8, 1.0)[1].0)]), (weighs(-1.0, 1.0), [Some(weighs(-1.0, 1.0)[0].0), Some(weighs(-1.0, 1.0)[1].0)])] {
            let mut p = rig.still();
            stands(&rig, &mut p, &About { hands, clock: 2.0, ..Default::default() });
            let f = rig.solve(&p, &[]);
            for a in 0..2 {
                let tip = f.bones[rig.arms[a].tool as usize].transform_point3(Vec3::NEG_Y * rig.arms[a].l3);
                match at[a] { Some(at) => assert!(tip.distance(at) < 0.6, "{a}: {tip:?} {at:?}"), None => assert!(tip.x.abs() > 7.4, "{tip:?}") }
            }
        }
    }
}
