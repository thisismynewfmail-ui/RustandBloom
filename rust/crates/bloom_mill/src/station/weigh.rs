//! A balance as high as the hall. She has ribs with a dial in them, long arms of brass with hands of bone that hold the two pans on their fingers, and under a hood with a strip of hide
//! round it no head: the head sits below, at the pay desk between the pans, and has been a cashier for thirty years. Whoever is given up stands on the one pan and may hold on to the rails.
//! (street, Intake; runs it: a head; the Keeper, who was born, stands at the desk)
//!
//! `in`: the lane from the street door, at -x: they come up the ramp on their own feet, or are set down on the pan. `out.0`: backwards, on rollers, through the mouth in the back wall and down to
//! `receive`; heads and limbs that come alone go through the same mouth (`out.2`, `out.3`). `in.1`: whoever has been fetched comes up behind it, and out of it (`back`); `out.1`: down the ramp to
//! whoever has fetched them. `new`: whoever comes instead of the old one steps on to the other pan there, and off it (`trade`; who 1).
//! `much`: how many kilos, and how much money. `kind`, for `back`: 0 their number hangs on its nail, 1 the nail is empty. `at`: where the eyes of whoever brings them are.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Rgba, Stuff};
use crate::phrases::Hands;
use crate::rig::{Heeds, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "weigh",
    name: "the scales",
    sort: Sort::Station,
    room: [5.6, 3.0, 4.9],
    options: &[
        Choice { id: "sell", name: "Give up", about: "Weighed, numbered, paid for; the paper signed.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "trade", name: "The old for the new", about: "The new one stands on the other pan. The difference is paid.", takes: takes::BODY },
        Choice { id: "leave", name: "Leave it here", about: "No papers, no money, no questions.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "keep", name: "Keep it for me", about: "A K on the docket: so much a day, for a fortnight.", takes: takes::BODY | takes::TRUNK | takes::HEAD },
        Choice { id: "back", name: "Have it back", about: "The slip is looked for, and a hanger is called up.", takes: takes::NOTHING | takes::BODY | takes::TRUNK | takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.0, 24.0, 8.0, 7.0],
};

/// How far out the pans hang, how high the knife-edge is that it all hangs on, and how high the bed of a pan is as long as the beam is level.
const PX: f32 = 1.95;
const BEAM: f32 = 4.0;
const BED: f32 = 0.32;
/// Where the rollers end, at the wall.
const MOUTH: f32 = 1.66;
/// So many degrees and the pan is on its stops.
const STOP: f32 = 6.2;
/// Rollers in the pan, and behind it.
const ROLLS: [&str; 7] = ["roll0", "roll1", "roll2", "roll3", "roll4", "roll5", "roll6"];
const OUTS: [&str; 5] = ["away0", "away1", "away2", "away3", "away4"];
const ROLL: f32 = 0.05;
/// The wheels with figures on them over the cashier's head: how many figures to a wheel.
const WHEELS: [&str; 7] = ["fig0", "fig1", "fig2", "fig3", "fig4", "fig5", "fig6"];
const FIGS: usize = 4;
const COINS: [&str; 6] = ["coin0", "coin1", "coin2", "coin3", "coin4", "coin5"];
/// Where the fingers of the hands end, from the middle of a pan: x, z.
const FINGER: [(f32, f32); 4] = [(-0.34, -0.31), (0.34, -0.31), (-0.34, 0.31), (0.34, 0.31)];
/// Numbers that hang on nails: whoever is being kept.
const TAGS: [&str; 5] = ["tag0", "tag1", "tag2", "tag3", "tag4"];
const NAIL: [P3; 5] = [[-1.20, 2.86, 0.14], [-1.05, 2.86, 0.14], [-0.90, 2.86, 0.14], [-1.12, 2.60, 0.14], [-0.97, 2.60, 0.14]];

/// Something tight between two parts: the upper half of it has grown, the lower half was bought. They lie over one another in the middle.
fn rope(k: &mut Bench, name: &str, a: (Id, P3), b: (Id, P3), long: f32, r: f32, up: Stuff, low: Stuff) {
    let (x, y) = (k.free_bone(format!("{name}.up")), k.free_bone(format!("{name}.low")));
    k.on(x, |k| { k.gut(&[(Vec3::ZERO, r * 1.1), (Vec3::Y * long * 0.12, r * 2.5), (Vec3::Y * long * 0.30, r * 1.5), (Vec3::Y * long * 0.56, r * 0.8)], 5, up); });
    k.on(y, |k| { k.tube([0.0; 3], [0.0, long * 0.56, 0.0], r, 5, low); k.tube([0.0, long * 0.05, 0.0], [0.0, long * 0.09, 0.0], r * 2.0, 6, S::STEEL); });
    k.joins.push(Join::Ram { barrel: x, rod: y, a: (a.0, a.1.into()), b: (b.0, b.1.into()) });
}
/// A wheel with figures on its rim, on an axle along x; which of them looks out is said by [`shown`].
fn wheel(k: &mut Bench, name: &str, at: P3, r: f32, wide: f32, m: Stuff, ink: Rgba) -> Id {
    k.part(name, at, |k| {
        k.tube([-wide * 0.5, 0.0, 0.0], [wide * 0.5, 0.0, 0.0], r, 12, m).draw(F::Skin, |t, d| {
            // (round it runs u, from the back over the top to the front; along it v, to the right of whoever reads it)
            let one = t.w / FIGS as i32;
            for f in 0..FIGS as i32 {
                let c = b"0123456789"[d.below(10)] as char;
                let mut q = crate::paint::Tile::blank(3, 5, t.stuff);
                q.write(0, 0, &c.to_string(), 1, ink);
                for y in 0..5 { for x in 0..3 { let p = q.get(x, y); if p[3] > 0 { t.put(f * one + (one - 5) / 2 + y, (t.h - 3 + 1) / 2 + x, p); } } }
                for v in 0..t.h { t.lift(f * one, v, -1.6); }
            }
        });
        k.tube([-wide * 0.62, 0.0, 0.0], [wide * 0.62, 0.0, 0.0], r * 0.22, 6, S::STEEL);
    })
}
/// A dial that looks towards the gallery: `at` is the middle of its face, `r` how large that is. Its needle is a part of its own and stands upright; it says nothing at -132 degrees about z, and
/// everything at 132.
pub(super) fn scale(k: &mut Bench, name: &str, at: P3, r: f32, house: u8) {
    let brass = if house == 1 { S::STEEL } else { S::BRASS };
    let [x, y, z] = at;
    k.tube([x, y, z + 0.145], [x, y, z + 0.025], r * 1.16, 20, brass);
    k.tube([x, y, z + 0.045], [x, y, z], r, 20, if house == 1 { S::SHELL.lit(0.55) } else { S::ENAMEL.rust(0.02, 3.0).run(0.2) }).draw(F::Ends, |t, _| {
        // (kilos: from below on the one side over the top to below on the other; the last of it is red)
        let c = (t.w as f32 * 0.5 - 0.5, t.h as f32 * 0.5 - 0.5);
        let far = t.w as f32 * 0.5 - 1.2;
        for i in 0..25 {
            let a = (i as f32 / 24.0 * 264.0 - 132.0).to_radians();
            for q in 0..if i % 6 == 0 { 6 } else { 2 } { let r = far - q as f32; t.put((c.0 + a.sin() * r).round() as i32, (c.1 - a.cos() * r).round() as i32, if i > 18 { [150, 24, 16, 255] } else { [26, 22, 18, 255] }); }
        }
    });
    k.part(name, [x, y, z - 0.020], |k| {
        k.cube([0.0, r * 0.30, 0.0], [0.045, r * 1.16, 0.014], S::ENAMEL_RED);
        k.cube([0.0, r * -0.30, 0.0], [0.07, r * 0.23, 0.012], S::ENAMEL_RED);
        k.tube([0.0, 0.0, 0.01], [0.0, 0.0, -0.03], 0.055, 8, brass);
    });
}
/// How far such a wheel has to be turned that its n-th figure looks out.
fn shown(n: usize) -> f32 {
    ((n % FIGS) as f32 + 0.5) / FIGS as f32 * 360.0 + 15.0 - 180.0
}
/// A slip, with a little print on it.
fn slip(k: &mut Bench, name: &str, at: P3, c: u32) {
    k.part(name, at, |k| {
        k.sheet([-0.10, 0.0, 0.06], [0.20, 0.0, 0.0], [0.0, -0.004, -0.30], S::SHELL.dyed(c, 0.9).rust(0.02, 3.0)).draw(F::Skin, |t, d| {
            for v in (2..t.h - 1).step_by(2) { for u in 1..d.int(3, t.w - 1) { t.lift(u, v, -3.2); } }
        });
    });
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let (brass, paint, gut) = if black { (S::STEEL, S::PLATE_DARK, S::HOSE) } else { (S::BRASS, S::ENAMEL, S::GULLET) };
    let (lamp, warm) = if black { (S::LAMP_COLD, [0.62, 0.80, 1.0]) } else { (S::LAMP_AMBER, [1.0, 0.72, 0.38]) };
    let ink: Rgba = if black { [225, 60, 40, 200] } else { [34, 24, 18, 255] };
    idle::build(k);
    // ---- a step, a pelvis of black iron on it, hips of bone
    k.stand([0.0, 0.0, 0.20], [1.44, 0.10, 2.10], S::TREAD).band(F::Sides, 0.0, 0.03, S::STEEL);
    k.loft(&[([0.0, 0.08, 0.52], [1.16, 0.90], 3.2), ([0.0, 0.40, 0.54], [0.90, 0.72], 2.8), ([0.0, 0.92, 0.58], [0.44, 0.42], 2.4), ([0.0, 1.60, 0.60], [0.34, 0.34], 2.4), ([0.0, 2.20, 0.62], [0.46, 0.38], 2.6), ([0.0, 3.30, 0.64], [0.40, 0.34], 2.6), ([0.0, 3.86, 0.52], [0.30, 0.30], 2.4)], [0.0, 1.0, 0.0], 12, S::BLACK_IRON);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.12, 0.90, 0.72), 0.07), (Vec3::new(0.42, 1.06, 0.60), 0.085), (Vec3::new(0.66, 0.86, 0.40), 0.075), (Vec3::new(0.70, 0.52, 0.24), 0.060), (Vec3::new(0.58, 0.12, 0.20), 0.085)], 7, bone);
        k.gut(&[(Vec3::new(0.30, 1.00, 0.66), 0.05), (Vec3::new(0.34, 0.62, 0.34), 0.07), (Vec3::new(0.62, 0.16, 0.30), 0.05)], 6, bone);
        // collar bones, from the breast to the shoulders of the beam
        k.gut(&[(Vec3::new(0.05, 3.70, 0.40), 0.055), (Vec3::new(0.26, 3.78, 0.34), 0.042), (Vec3::new(0.46, 3.66, 0.44), 0.050), (Vec3::new(0.40, 3.40, 0.60), 0.045)], 6, bone);
    });
    k.spine(&[[0.0, 0.62, 0.90], [0.0, 1.60, 0.84], [0.0, 2.80, 0.92], [0.0, 3.70, 0.78], [0.0, 4.20, 0.72]], [0.0, 0.0, 1.0], 0.34, 0.24, bone);
    k.hose_still(&[[0.14, 0.4, 0.98], [0.24, 1.4, 0.92], [0.18, 2.5, 1.0], [0.20, 3.5, 0.84], [0.08, 4.3, 0.76]], 0.05, S::HOSE);
    k.hose_still(&[[-0.18, 0.4, 0.96], [-0.22, 1.7, 0.90], [-0.20, 2.9, 1.0], [-0.12, 3.8, 0.80]], 0.036, S::SINEW_DARK);
    k.block([0.0, 0.0, 0.32], [1.2, 2.2, 1.3]);
    // ---- what she sees with: a hood that hangs from a bent neck, and a strip of hide where eyes would be
    k.gut(&[(Vec3::new(0.0, 4.10, 0.74), 0.10), (Vec3::new(0.0, 4.50, 0.74), 0.085), (Vec3::new(0.0, 4.76, 0.52), 0.075), (Vec3::new(0.0, 4.82, 0.24), 0.060), (Vec3::new(0.0, 4.76, 0.04), 0.045)], 7, gut);
    let hood = k.part("hood", [0.0, 4.72, 0.02], |k| {
        k.lathe([0.0, 0.06, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.15, 0.05], [0.225, 0.18], [0.27, 0.36], [0.33, 0.52]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        k.lathe([0.0, -0.14, 0.0], [0.0, -1.0, 0.0], &[[0.236, 0.0], [0.262, 0.012], [0.284, 0.12], [0.262, 0.13]], 12, S::HIDE);
        k.sheet([-0.03, -0.16, 0.27], [-0.12, -0.02, 0.03], [-0.03, -0.44, 0.10], S::HIDE);
        k.sheet([0.10, -0.17, 0.255], [-0.11, 0.0, 0.02], [0.05, -0.34, 0.07], S::HIDE);
        k.lathe([0.0, -0.34, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.17, 0.05], [0.15, 0.13], [0.06, 0.18]], 9, lamp.lit(1.1));
        k.lamp([0.0, -0.58, 0.0], warm, 6.5);
    });
    let _ = hood;
    // ---- ribs, one half to a side: they breathe. The dial is what they are round
    for (n, x) in [("ribs.l", -1.0f32), ("ribs.r", 1.0)] {
        k.part(n, [x * 0.10, 2.74, 0.82], |k| for i in 0..5 {
            let q = i as f32 / 4.0;
            let (y, w, deep) = (0.90 - 1.30 * q, 0.62 + 0.16 * (q * PI * 0.9 + 0.2).sin(), 1.04 + 0.18 * (q * PI).sin());
            let p: Vec<(Vec3, f32)> = (0..9).map(|j| { let u = j as f32 / 8.0; let a = u * 2.45; (Vec3::new(x * a.sin().max(0.0).powf(0.8) * w, y + 0.05 * (u * 6.0).sin() * 0.4 - 0.26 * u * u, -(1.0 - a.cos()) * 0.5 * deep), 0.066 * (1.0 - 0.62 * u)) }).collect();
            k.gut(&p, 6, bone);
        });
    }
    k.tube([0.0, 2.74, 0.60], [0.0, 2.74, 0.20], 0.12, 8, S::IRON);
    scale(k, "needle", [0.0, 2.74, 0.075], 0.43, s.house);
    // (light in there, behind the ribs: her only colour)
    k.cube([0.0, 3.32, 0.44], [0.20, 0.05, 0.05], if black { S::LAMP_RED } else { S::LAMP_AMBER });
    k.lamp([0.0, 3.20, 0.36], if black { [1.0, 0.16, 0.08] } else { [1.0, 0.50, 0.18] }, 2.4);
    // ---- the beam on its edge: brass, a worm along the one arm with a poise on it, and at either end a hand
    k.gut(&[(Vec3::new(0.0, 3.62, 0.50), 0.12), (Vec3::new(0.0, 3.86, 0.36), 0.11), (Vec3::new(0.0, 3.98, 0.18), 0.09)], 7, bone);
    k.tube([0.0, BEAM, 0.24], [0.0, BEAM, -0.17], 0.052, 6, S::BLADE);
    let beam = k.part("beam", [0.0, BEAM, 0.0], |k| {
        k.plate([0.0; 3], &[[-1.84, -0.05], [0.0, -0.11], [1.84, -0.05], [1.84, 0.04], [0.0, 0.12], [-1.84, 0.04]], 0.075, brass);
        k.tube([0.0, 0.0, -0.075], [0.0, 0.0, 0.075], 0.14, 10, S::STEEL);
        k.tube([0.0, 0.0, -0.105], [0.0, 0.0, -0.07], 0.09, 8, brass);
        for i in 0..9 { let x = 0.30 + 0.17 * i as f32; k.cube([x, 0.125 - 0.0435 * x, 0.0], [0.022, 0.05, 0.095], S::STEEL); }
        k.worm([0.17, 0.0, -0.085], [1.70, 0.0, -0.085], 0.034, 16.0, S::STEEL);
        k.cube([1.72, 0.0, -0.075], [0.05, 0.11, 0.10], S::IRON);
        k.both(|k| {
            // upper arm, elbow, the two bones of a forearm; what the poise runs along is tied to them
            let g = |k: &mut Bench, p: &[(P3, f32)], n: usize, m: Stuff| { let v: Vec<(Vec3, f32)> = p.iter().map(|q| (Vec3::from(q.0), q.1)).collect(); k.gut(&v, n, m); };
            g(k, &[([0.20, -0.17, -0.07], 0.075), ([0.27, -0.21, -0.09], 0.100), ([0.38, -0.24, -0.11], 0.062), ([0.66, -0.29, -0.13], 0.050), ([0.92, -0.31, -0.13], 0.066), ([1.02, -0.30, -0.12], 0.088), ([1.09, -0.27, -0.11], 0.060)], 7, bone);
            g(k, &[([1.02, -0.31, -0.13], 0.055), ([1.16, -0.28, -0.14], 0.045), ([1.40, -0.19, -0.13], 0.032), ([1.62, -0.08, -0.09], 0.042), ([1.70, -0.04, -0.06], 0.050)], 6, bone);
            g(k, &[([1.04, -0.25, -0.06], 0.045), ([1.20, -0.19, -0.06], 0.032), ([1.44, -0.10, -0.05], 0.026), ([1.66, -0.02, -0.03], 0.044)], 6, bone);
            g(k, &[([0.26, -0.13, -0.13], 0.018), ([0.58, -0.22, -0.17], 0.036), ([0.96, -0.28, -0.18], 0.014)], 5, S::SINEW_DARK);
            g(k, &[([1.06, -0.32, -0.17], 0.014), ([1.26, -0.27, -0.18], 0.030), ([1.66, -0.06, -0.10], 0.012)], 5, S::SINEW_DARK);
            for (x, y) in [(0.54f32, -0.29f32), (0.74, -0.32), (1.32, -0.25), (1.50, -0.17)] {
                k.cube_r([x, (y + 0.09) * 0.5, -0.185], [0.062, 0.10 - y, 0.016], [0.0, 0.0, 6.0], S::HIDE);
                k.cube([x, 0.115, -0.07], [0.062, 0.016, 0.24], S::HIDE);
                k.cube([x, y - 0.075, -0.07], [0.062, 0.016, 0.24], S::HIDE);
                k.cube([x, (y + 0.09) * 0.5, 0.045], [0.062, 0.10 - y, 0.016], S::HIDE);
            }
            // a hand, held flat: on each finger hangs a corner of the pan
            for (dx, dz) in FINGER {
                let (x, z) = (PX + dx, dz);
                g(k, &[([1.68, -0.01, -0.02 + dz * 0.12], 0.046), ([1.76 + dx * 0.16, 0.05, dz * 0.34], 0.036), ([1.84 + dx * 0.34, 0.12, dz * 0.55], 0.047), ([1.90 + dx * 0.58, 0.13, dz * 0.74], 0.032), ([PX + dx * 0.84, 0.10, dz * 0.90], 0.041), ([x, 0.0, z], 0.027), ([x + dx * 0.02, -0.11, z], 0.031), ([x, -0.22, z], 0.012)], 6, bone);
                k.tube([x, -0.12, z - 0.040], [x, -0.12, z + 0.040], 0.024, 6, S::STEEL);
            }
        });
        // (a bulb on a wire hangs from the one hand, and none from the other)
        k.tube([-PX, 0.06, 0.0], [-PX, -0.62, 0.0], 0.010, 4, S::RUBBER);
        k.tube([-1.76, 0.03, 0.0], [-PX, 0.06, 0.0], 0.022, 5, bone);
        k.cage_lamp([-PX, -0.58, 0.0], [0.0, -1.0, 0.0], 0.085, lamp, warm, 3.6);
        if s.variant == 1 {
            // one forearm has been broken, and is in splints; two of the fingers are wire
            for (y, z) in [(-0.10f32, -0.185f32), (-0.26, -0.185)] { k.beam([-1.12, y, z], [-1.62, y + 0.13, z + 0.05], 0.045, 0.02, S::STEEL); }
            for x in [-1.18f32, -1.27, -1.38, -1.52, -1.60] { k.cube_r([x, -0.19 + (-1.18 - x) * 0.28, -0.13], [0.055, 0.21, 0.16], [0.0, 0.0, -14.0], S::WEBBING); }
            k.pipe(&[[-1.70, 0.02, 0.05], [-1.80, 0.20, 0.14], [-1.95, 0.24, 0.22], [-PX + 0.30, 0.02, 0.30]], 0.012, 5, S::COPPER);
            k.cube([0.92, 0.02, -0.055], [0.20, 0.22, 0.05], S::PLATE_RUST);
        }
        if s.variant == 2 {
            // what people have tied to it, for whoever they left here
            for (x, l, m) in [(-1.30f32, 0.26f32, S::WEBBING), (-1.18, 0.40, S::HIDE), (-0.92, 0.20, S::SHELL), (-0.70, 0.34, S::ENAMEL_RED)] { k.sheet([x, -0.10, -0.05], [0.05, 0.0, 0.0], [0.0, -l, 0.02], m); k.cube([x + 0.025, -0.10 - l, -0.05 + 0.02], [0.07, 0.05, 0.02], m); }
        }
    });
    k.on(beam, |k| k.part("poise", [0.26, 0.0, 0.0], |k| {
        k.loft(&[([0.0, 0.30, 0.0], [0.15, 0.15], 2.6), ([0.0, 0.24, 0.0], [0.27, 0.25], 3.0), ([0.0, 0.05, 0.0], [0.30, 0.28], 3.0), ([0.0, -0.09, 0.0], [0.24, 0.24], 2.8)], [0.0, 1.0, 0.0], 10, brass);
        k.gut(&[(Vec3::new(-0.06, 0.29, 0.0), 0.016), (Vec3::new(-0.05, 0.40, 0.0), 0.016), (Vec3::new(0.05, 0.40, 0.0), 0.016), (Vec3::new(0.06, 0.29, 0.0), 0.016)], 5, S::STEEL);
        // (it has feet)
        for z in [-1.0f32, 1.0] { for x in [-0.09f32, 0.09] { k.gut(&[(Vec3::new(x, 0.10, z * 0.11), 0.020), (Vec3::new(x * 1.9, 0.20, z * 0.18), 0.016), (Vec3::new(x * 2.5, 0.03, z * 0.13), 0.006)], 5, bone); } }
    }));
    // ---- the pan of whoever is given up: rollers in a frame, rails to hold on to, and two ribs behind that shut
    let old = k.part("pan.old", [-PX, BED, 0.0], |k| {
        k.both(|k| { k.beam([0.625, -0.045, -0.66], [0.625, -0.045, 0.66], 0.07, 0.12, S::BLACK_IRON).band(F::Sides, 0.0, 0.03, S::STEEL); });
        for z in [-0.64f32, 0.64] { k.beam([-0.62, -0.07, z], [0.62, -0.07, z], 0.06, 0.07, S::BLACK_IRON); }
        k.cube([0.0, -0.105, 0.0], [1.20, 0.03, 1.24], S::PLATE_DARK);
        for (x, z) in [(-0.60f32, -0.58f32), (0.60, -0.58), (-0.60, 0.58), (0.60, 0.58)] { k.stand([x, 0.0, z], [0.07, 0.05, 0.07], S::STEEL); }
        k.cube([0.0, -0.05, -0.690], [0.92, 0.10, 0.03], S::ENAMEL).sign(F::Front, "MIND", 1, 0x7A1710);
    });
    k.on(old, |k| {
        for (i, n) in ROLLS.iter().enumerate() { k.part(n, [0.0, -ROLL, -0.51 + 0.17 * i as f32], |k| { k.tube([-0.58, 0.0, 0.0], [0.58, 0.0, 0.0], ROLL, 7, S::STEEL); k.tube([-0.60, 0.0, 0.0], [0.60, 0.0, 0.0], 0.016, 5, S::IRON); }); }
        for (n, x) in [("rail.l", -1.0f32), ("rail.r", 1.0)] {
            k.part(n, [x * 0.63, 0.0, 0.0], |k| {
                for z in [-0.33f32, 0.33] { k.tube([0.0, -0.02, z], [0.0, 0.88, z], 0.019, 6, brass); k.tube([0.0, -0.02, z - 0.03], [0.0, -0.02, z + 0.03], 0.034, 6, S::IRON); }
                k.pipe(&[[0.0, 0.86, -0.33], [0.0, 0.93, -0.26], [0.0, 0.93, 0.26], [0.0, 0.86, 0.33]], 0.022, 6, brass);
                k.tube([0.0, 0.93, -0.18], [0.0, 0.93, 0.18], 0.033, 7, S::HIDE);
            });
        }
        for (n, x) in [("gate.l", -1.0f32), ("gate.r", 1.0)] {
            k.part(n, [x * 0.60, 0.0, 0.62], |k| {
                k.tube([0.0, -0.04, 0.0], [0.0, 1.30, 0.0], 0.030, 6, S::STEEL);
                for (i, y) in [0.34f32, 0.74, 1.14].into_iter().enumerate() { let q = 1.0 - 0.10 * i as f32; k.gut(&[(Vec3::new(0.0, y, 0.0), 0.034), (Vec3::new(-x * 0.20 * q, y + 0.04, 0.13), 0.030), (Vec3::new(-x * 0.42 * q, y + 0.02, 0.10), 0.022), (Vec3::new(-x * 0.56 * q, y - 0.03, -0.01), 0.010)], 6, bone); }
            });
        }
        // for a head: an iron collar that comes up between the rollers; for what comes by weight: a crate
        k.part("collar", [0.0, -0.16, 0.0], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.035, 0.05], [0.035, 0.10], [0.105, 0.14], [0.105, 0.17], [0.06, 0.165]], 8, S::IRON); });
        k.part("crate", [0.0, 0.0, 0.0], |k| {
            k.cube([0.0, 0.03, 0.0], [0.86, 0.05, 0.80], S::IRON);
            for (a, d) in [([-0.43f32, 0.50f32, -0.40f32], [0.86f32, 0.0f32, 0.0f32]), ([-0.43, 0.50, 0.40], [0.86, 0.0, 0.0]), ([-0.43, 0.50, -0.40], [0.0, 0.0, 0.80]), ([0.43, 0.50, -0.40], [0.0, 0.0, 0.80])] { k.sheet(a, d, [0.0, -0.46, 0.0], S::NETTING); k.beam(a, [a[0] + d[0], a[1], a[2] + d[2]], 0.035, 0.035, S::IRON); }
            for i in 0..11 { let (x, z, y) = (k.dice.range(-0.30, 0.30), k.dice.range(-0.28, 0.28), 0.10 + 0.035 * i as f32); let (a, b, c) = (k.dice.range(0.12, 0.34), k.dice.range(0.06, 0.14), k.dice.range(0.10, 0.26)); let q = [k.dice.range(-30.0, 30.0), k.dice.range(0.0, 180.0), k.dice.range(-30.0, 30.0)]; let m = *k.dice.pick(&[S::RUSTED, S::SHELL, S::NEST, S::COPPER_PIPE, S::IRON, S::STEEL]); k.cube_r([x, y, z], [a, b, c], q, m); }
        });
    });
    // ---- the other one: a plate, polished, with a rug on it
    let new = k.part("pan.new", [PX, BED, 0.0], |k| {
        k.cube([0.0, -0.03, 0.0], [1.28, 0.05, 1.28], S::STEEL).inlay(F::Top, 0.07, if black { S::RUBBER } else { S::ENAMEL_RED.run(0.0) });
        for z in [-0.64f32, 0.64] { k.beam([-0.64, -0.03, z], [0.64, -0.03, z], 0.05, 0.09, brass); }
        k.both(|k| { k.beam([0.64, -0.03, -0.64], [0.64, -0.03, 0.64], 0.05, 0.09, brass); });
        for (x, z) in [(-0.60f32, -0.58f32), (0.60, -0.58), (-0.60, 0.58), (0.60, 0.58)] { k.stand([x, 0.0, z], [0.07, 0.05, 0.07], brass); }
    });
    for (n, p, x) in [("old", old, -1.0f32), ("new", new, 1.0)] {
        for (i, (dx, dz)) in FINGER.into_iter().enumerate() {
            rope(k, &format!("{n}.{i}"), (beam, [x * PX + dx, -0.13, dz]), (p, [dx.signum() * 0.60, 0.03, dz.signum() * 0.58]), 3.55, 0.012, if black { S::SINEW_DARK } else { S::SINEW }, S::STEEL);
        }
    }
    // (what draws at the beam from the breast; one of them on each side)
    k.both(|k| { k.tube([0.17, 3.30, 0.52], [0.22, 3.30, 0.46], 0.05, 6, S::IRON); });
    rope(k, "draw.l", (0, [-0.20, 3.30, 0.48]), (beam, [-0.98, -0.28, -0.05]), 1.15, 0.022, S::SINEW, S::SINEW_DARK);
    rope(k, "draw.r", (0, [0.20, 3.30, 0.48]), (beam, [0.98, -0.28, -0.05]), 1.15, 0.022, S::SINEW, S::SINEW_DARK);
    // ---- the way up to it, worn by heels; and behind it rollers, as far as the wall
    let (a, b) = (-PX - 0.56, -PX + 0.56);
    k.hull([[a, 0.0, -1.62], [b, 0.0, -1.62], [b, 0.0, -0.74], [a, 0.0, -0.74], [a, 0.02, -1.62], [b, 0.02, -1.62], [b, 0.30, -0.74], [a, 0.30, -0.74]], S::PLATE_DARK).clad(F::Top, S::TREAD).draw(F::Top, |t, d| { for _ in 0..70 { let (u, v) = (t.w / 2 + d.int(-7, 6), d.int(1, t.h - 2)); for i in 0..d.int(1, 4) { t.lift(u, v + i, 1.3); } } });
    k.beam([a, 0.03, -1.62], [b, 0.03, -1.62], 0.06, 0.04, S::HAZARD);
    for x in [a - 0.02, b + 0.02] { k.beam([x, 0.22, 0.74], [x, 0.22, 1.56], 0.07, 0.14, S::BLACK_IRON); for z in [0.82f32, 1.46] { k.gut(&[(Vec3::new(x, 0.0, z), 0.055), (Vec3::new(x, 0.08, z), 0.035), (Vec3::new(x, 0.18, z), 0.045)], 6, bone); } }
    for (i, n) in OUTS.iter().enumerate() { k.part(n, [-PX, 0.25, 0.80 + 0.17 * i as f32], |k| { k.tube([-0.55, 0.0, 0.0], [0.55, 0.0, 0.0], ROLL, 7, S::STEEL); k.tube([-0.60, 0.0, 0.0], [0.60, 0.0, 0.0], 0.016, 5, S::IRON); }); }
    k.block([-PX, 0.0, -0.10], [1.36, 0.30, 3.0]);
    k.block([PX, 0.0, 0.0], [1.36, 0.36, 1.36]);
    // ---- the pay desk between them, and whoever sits in it
    k.stand([0.0, 0.10, -0.33], [1.10, 0.88, 0.78], if black { paint } else { S::ENAMEL.rust(0.09, 5.0) }).panel(F::Sides, 0.06).band(F::Sides, 0.0, 0.06, brass).draw(F::Front, |t, _| {
        let c = if black { [196, 40, 26, 210] } else { [62, 22, 14, 255] };
        t.write((t.w - 31) / 2, t.h - 12, "PAY DESK", 1, c);
        for u in 3..t.w - 3 { t.lift(u, t.h - 14, -1.4); t.lift(u, t.h - 5, -1.4); }
    });
    k.stand([0.0, 0.98, -0.35], [1.18, 0.05, 0.88], if black { S::STEEL } else { S::HIDE });
    k.lathe([0.0, 1.02, -0.37], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.12, 0.03], [0.085, 0.09], [0.062, 0.14]], 9, bone);
    throat::throat_in(k, 0, [0.0, 1.31, -0.37], true, s.house);
    // (a fan of ribs stands up behind her, like the back of a good chair)
    for i in 0..7 {
        let a = (i as f32 - 3.0) * 25.0f32.to_radians();
        let c = Vec3::new(0.0, 1.22, -0.03);
        let p = |r: f32, z: f32| c + Vec3::new(a.sin() * r, a.cos() * r, z);
        k.gut(&[(p(0.02, 0.02), 0.030), (p(0.22, 0.05), 0.026), (p(0.40, 0.02), 0.020), (p(0.52, -0.05), 0.007)], 6, bone);
    }
    k.gut(&[(Vec3::new(0.0, 1.0, -0.02), 0.07), (Vec3::new(0.0, 1.24, 0.0), 0.05)], 7, bone);
    // ---- over her head seven wheels with figures, lit from behind
    k.both(|k| { k.gut(&[(Vec3::new(0.50, 1.00, -0.06), 0.045), (Vec3::new(0.64, 1.40, 0.02), 0.030), (Vec3::new(0.60, 1.78, -0.10), 0.030), (Vec3::new(0.53, 2.00, -0.30), 0.040)], 6, bone); k.cube([0.515, 2.02, -0.36], [0.04, 0.34, 0.34], S::BLACK_IRON); });
    k.beam([-0.52, 2.185, -0.36], [0.52, 2.185, -0.36], 0.30, 0.035, S::BLACK_IRON);
    k.beam([-0.52, 1.855, -0.33], [0.52, 1.855, -0.33], 0.20, 0.025, S::BLACK_IRON);
    k.cube([0.0, 2.02, -0.215], [1.0, 0.30, 0.03], if black { S::LAMP_RED.lit(0.6) } else { S::LAMP_AMBER.lit(0.7) });
    k.lamp([0.0, 2.46, -0.80], if black { [0.34, 0.05, 0.025] } else { [0.34, 0.21, 0.09] }, 1.6);
    for (i, n) in WHEELS.iter().enumerate() { wheel(k, n, [0.42 - 0.14 * i as f32, 2.02, -0.37], 0.140, 0.125, if black { S::BLACK_IRON.rust(0.05, 4.0) } else { S::ENAMEL.rust(0.03, 4.0).run(0.1) }, ink); }
    // ---- the platen: it stands on two posts over a bed, and the slips come out from under it
    k.stand([0.0, 0.90, -0.88], [0.56, 0.045, 0.36], brass);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.22, 0.62, -0.70), 0.045), (Vec3::new(0.24, 0.78, -0.84), 0.034), (Vec3::new(0.23, 0.90, -0.92), 0.040)], 6, bone);
        k.tube([0.23, 0.94, -0.80], [0.23, 1.20, -0.80], 0.020, 6, S::ROD);
    });
    k.beam([-0.26, 1.21, -0.80], [0.26, 1.21, -0.80], 0.07, 0.035, S::IRON);
    k.part("platen", [0.0, 1.12, -0.80], |k| { k.cube([0.0, 0.0, 0.0], [0.42, 0.06, 0.20], S::BLACK_IRON); k.cube([0.0, -0.04, 0.0], [0.30, 0.03, 0.16], S::STEEL); k.both(|k| { k.tube([0.23, -0.04, 0.0], [0.23, 0.045, 0.0], 0.034, 6, S::STEEL); }); k.tube([0.0, 0.02, 0.0], [0.0, 0.17, 0.0], 0.026, 6, S::ROD); });
    slip(k, "slip.w", [0.0, 0.952, -0.50], 0xEFE8DC);
    slip(k, "slip.y", [0.0, 0.955, -0.50], 0xDCB040);
    slip(k, "slip.p", [0.0, 0.958, -0.50], 0xE09A98);
    for (i, (n, c)) in [("web.w", 0xE8E2D4u32), ("web.y", 0xD8B048), ("web.p", 0xD89490)].into_iter().enumerate() {
        let y = 0.34 + 0.21 * i as f32;
        k.part(n, [0.655, y, -0.40], |k| { k.tube([0.0, 0.0, -0.15], [0.0, 0.0, 0.15], 0.090 - 0.013 * i as f32, 9, S::SHELL.dyed(c, 0.8).weave(crate::paint::Weave::Rings(2))); k.tube([0.0, 0.0, -0.19], [0.0, 0.0, 0.19], 0.020, 5, S::STEEL); });
        for z in [-0.575f32, -0.225] { k.cube([0.60, y, z], [0.12, 0.05, 0.02], brass); }
    }
    // ---- money: a pillar of it, a chute, and a bowl
    k.tube([0.40, 1.02, -0.70], [0.40, 1.46, -0.70], 0.052, 8, brass);
    k.sheet([0.445, 1.10, -0.70], [-0.09, 0.0, 0.0], [0.0, -0.12, -0.17], brass);
    k.vessel([0.40, 0.935, -0.93], &[[0.05, 0.0], [0.10, 0.02], [0.125, 0.06]], 0.012, 9, brass, S::STEEL);
    k.cube([0.40, 0.915, -0.84], [0.10, 0.04, 0.24], brass);
    for n in COINS { k.part(n, [0.40, 1.16, -0.70], |k| { k.tube([0.0, -0.005, 0.0], [0.0, 0.005, 0.0], 0.030, 7, if black { S::STEEL } else { S::BRASS.lit(1.15) }); }); }
    // ---- a windpipe for the pink ones: up through the ceiling, and nobody knows who reads them
    let (tx, tz) = (0.50, 0.30);
    for i in 0..13 { let y = 1.10 + 0.30 * i as f32; k.lathe([tx, y, tz], [0.0, 1.0, 0.0], &[[0.080, -0.03], [0.092, 0.0], [0.080, 0.03]], 8, gut); }
    for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.5; k.tube([tx + a.cos() * 0.078, 1.05, tz + a.sin() * 0.078], [tx + a.cos() * 0.078, 4.80, tz + a.sin() * 0.078], 0.011, 4, brass); }
    k.stand([tx, 0.98, tz - 0.04], [0.24, 0.10, 0.24], S::IRON);
    k.part("shot", [tx, 1.16, tz], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.040, 0.0], [0.056, 0.02], [0.056, 0.17], [0.030, 0.20]], 7, S::SHELL.dyed(0xE09A98, 0.8)); });
    for y in [1.9f32, 3.4] { k.beam([0.10, y, 0.55], [tx - 0.06, y, tz], 0.04, 0.05, S::IRON); }
    // ---- a pot of type metal that is never let go cold, and a mould before it
    k.beam([-0.54, 0.98, -0.30], [-0.92, 0.98, -0.30], 0.16, 0.05, S::IRON);
    k.lathe([-0.79, 1.00, -0.30], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.12, 0.02], [0.11, 0.05]], 8, S::EMBER);
    k.part("pot", [-0.79, 1.24, -0.43], |k| {
        k.vessel([0.0, -0.17, 0.13], &[[0.08, 0.0], [0.125, 0.05], [0.140, 0.12], [0.130, 0.17]], 0.02, 10, S::SOOTED, S::SOOTED);
        k.tube([0.0, -0.045, 0.13], [0.0, -0.030, 0.13], 0.118, 10, S::MOLTEN);
        k.plate([0.0, -0.005, 0.0], &[[-0.035, 0.0], [0.035, 0.0], [0.0, -0.05]], 0.05, S::SOOTED);
        k.beam([-0.13, -0.05, 0.13], [-0.30, 0.02, 0.13], 0.025, 0.025, S::IRON);
        k.lamp([0.0, 0.16, 0.10], [0.70, 0.30, 0.07], 1.8);
    });
    k.gut(&[(Vec3::new(-0.79, 1.62, -0.28), 0.17), (Vec3::new(-0.78, 1.74, -0.22), 0.09), (Vec3::new(-0.62, 1.82, 0.04), 0.07), (Vec3::new(-0.36, 1.66, 0.34), 0.07), (Vec3::new(-0.14, 1.60, 0.52), 0.08)], 8, gut);
    k.part("pour", [-0.79, 1.17, -0.59], |k| { k.gut(&[(Vec3::new(0.0, 0.02, 0.03), 0.013), (Vec3::new(0.0, 0.0, 0.0), 0.012), (Vec3::new(0.0, -0.08, -0.03), 0.010), (Vec3::new(0.0, -0.20, -0.04), 0.012)], 5, S::MOLTEN); });
    k.cube([-0.79, 0.93, -0.64], [0.20, 0.06, 0.16], S::STEEL);
    k.beam([-0.60, 0.93, -0.50], [-0.79, 0.93, -0.62], 0.08, 0.05, S::IRON);
    k.part("slug", [-0.79, 0.975, -0.64], |k| { k.cube([0.0, 0.0, 0.0], [0.115, 0.03, 0.075], S::STEEL); });
    // ---- the numbers of whoever is being kept: on nails, over the head of whoever stands there
    k.cube([-1.05, 2.72, 0.22], [0.50, 0.52, 0.05], S::HIDE).band(F::Front, 0.0, 0.05, brass).band(F::Front, -0.05, 0.05, brass);
    k.cube([-1.05, 3.06, 0.20], [0.20, 0.20, 0.03], if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.03, 3.0) }).draw(F::Front, |t, _| { let c = if black { [220, 50, 34, 200] } else { [140, 26, 18, 255] }; t.write((t.w - 3) / 2, (t.h - 5) / 2, "K", 1, c); });
    for y in [2.62f32, 2.90] { k.beam([-0.84, y, 0.25], [-0.10, y + 0.02, 0.62], 0.05, 0.05, S::IRON); }
    for p in NAIL { k.tube([p[0], p[1] + 0.03, 0.24], [p[0], p[1] + 0.035, 0.12], 0.009, 5, S::STEEL); }
    for (i, n) in TAGS.iter().enumerate() { let p = NAIL[i]; k.part(n, [p[0], p[1] + 0.03, p[2]], |k| { k.beam([0.0, 0.01, 0.0], [0.0, -0.07, 0.0], 0.008, 0.008, S::IRON); k.cube([0.0, -0.105, 0.0], [0.105, 0.075, 0.030], S::STEEL.rust(0.10 + 0.05 * i as f32, 4.0)).draw(F::Front, |t, d| { for _ in 0..3 { let u = d.int(0, 2); t.lift(u, d.int(0, 1), -3.0); } }); }); }
    // ---- its hands: one that stamps, from her side; and a thin one with a pen
    let a = k.arm("stamp", [-0.20, 1.98, 0.56], [0.0, 0.0, 90.0], Size { upper: 1.10, fore: 1.02, heft: 0.15 }, if black { Look::Mill } else { Look::Clinic }, Tool::Stamp(0.24));
    k.at_home(a, [-0.52, 0.66, -0.26], [-1.0, 0.25, -0.15]);
    let tool = k.arms[a].tool;
    k.on(tool, |k| { k.part("die", [0.0, -0.24, 0.0], |k| { k.cube([0.0, -0.008, 0.0], [0.115, 0.034, 0.075], S::STEEL); }); });
    k.bare = true;
    let p = k.arm("pen", [-0.46, 0.80, -0.71], [-90.0, 0.0, 0.0], Size { upper: 0.56, fore: 0.54, heft: 0.080 }, if black { Look::Insect } else { Look::Bone }, Tool::Bare(0.02));
    k.bare = false;
    k.at_home(p, [0.12, 0.30, -0.10], [0.15, 0.2, -1.0]);
    let tool = k.arms[p].tool;
    k.on(tool, |k| {
        // (a quill: it is seen from the door)
        let q = |k: &mut Bench, a: P3, b: P3| { k.cone(a, b, 0.009, 0.007, 5, S::SHELL); };
        q(k, [0.0, -0.10, 0.0], [0.0, 0.10, 0.035]);
        q(k, [0.0, 0.10, 0.035], [0.0, 0.36, 0.13]);
        k.cone([0.0, -0.09, 0.0], [0.0, -0.155, 0.0], 0.009, 0.002, 5, S::OIL);
        for s in [-1.0f32, 1.0] { k.sheet([0.0, 0.38, 0.135], [s * 0.012, 0.03, 0.01], [s * 0.02, -0.10, -0.035], S::SHELL); k.sheet([s * 0.004, 0.34, 0.12], [s * 0.052, 0.015, 0.0], [s * 0.004, -0.20, -0.075], S::SHELL); }
        k.gut(&[(Vec3::new(0.0, 0.03, -0.035), 0.013), (Vec3::new(0.020, -0.04, -0.024), 0.012), (Vec3::new(0.006, -0.085, -0.002), 0.005)], 5, bone);
        k.gut(&[(Vec3::new(0.0, 0.03, 0.035), 0.013), (Vec3::new(-0.020, -0.04, 0.026), 0.012), (Vec3::new(-0.005, -0.080, 0.004), 0.005)], 5, bone);
    });
    k.vessel([-0.44, 1.025, -0.68], &[[0.045, 0.0], [0.050, 0.02], [0.034, 0.05], [0.038, 0.062]], 0.010, 7, S::GLASS, S::OIL);
    // ---- an apron, folded, for whoever comes instead: in a drawer at her other side
    k.part("drawer", [0.30, 0.76, -0.33], |k| { k.cube([0.0, 0.0, 0.0], [0.46, 0.05, 0.34], S::IRON); k.cube([0.235, 0.02, 0.0], [0.03, 0.13, 0.38], paint); k.tube([0.25, 0.02, -0.07], [0.25, 0.02, 0.07], 0.016, 5, brass); });
    k.part("apron", [0.32, 0.815, -0.33], |k| { k.cube([0.0, 0.0, 0.0], [0.30, 0.045, 0.24], S::SHELL.run(0.0)); k.cube([0.0, 0.028, 0.0], [0.05, 0.02, 0.25], S::SHELL.lit(0.8)); });
    // ----
    k.socket("in", [-PX, 0.0, -2.2], [0.0, 0.0, 1.0]);
    k.socket("in.1", [-PX, 0.30, MOUTH], [0.0, 0.0, -1.0]);
    k.socket("out.0", [-PX, 0.30, MOUTH], [0.0, 0.0, 1.0]);
    k.socket("out.1", [-PX, 0.0, -2.2], [0.0, 0.0, -1.0]);
    k.socket("out.2", [-PX - 0.20, 0.30, MOUTH], [0.0, 0.0, 1.0]);
    k.socket("out.3", [-PX + 0.20, 0.30, MOUTH], [0.0, 0.0, 1.0]);
    k.socket("new", [PX, 0.0, -2.0], [0.0, 0.0, 1.0]);
}

/// What moves together with the beam, by number.
struct Scales { beam: Id, needle: Id, old: Id, new: Id, poise: Id }
impl Scales {
    fn of(rig: &Rig) -> Scales {
        let b = |n: &str| rig.bone(n);
        Scales { beam: b("beam"), needle: b("needle"), old: b("pan.old"), new: b("pan.new"), poise: b("poise") }
    }
    /// The beam goes to so many degrees, more than nought the old one's pan down; and both pans go with it.
    fn tips(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        let y = PX * deg.to_radians().sin();
        s.go(self.old, Dof::Y, t, secs, -y, e);
        s.go(self.new, Dof::Y, t, secs, y, e);
        s.go(self.beam, Dof::RZ, t, secs, deg, e)
    }
    /// It swings about a place, less and less, `n` times, and comes to rest there. Whoever stands on it goes up and down with it.
    fn swings(&self, s: &mut Score, t: f32, about: f32, deg: f32, n: i32) -> f32 {
        let (mut t, mut d) = (t, deg);
        for i in 0..n {
            t = self.tips(s, t, 0.62 + 0.05 * i as f32, about + d, Ease::Soft);
            d *= -s.dice.range(0.50, 0.66);
        }
        self.tips(s, t, 0.6, about, Ease::Soft)
    }
    /// The needle goes to a share of what it can show.
    fn says(&self, s: &mut Score, t: f32, secs: f32, share: f32, e: Ease) -> f32 {
        s.go(self.needle, Dof::RZ, t, secs, -132.0 + 264.0 * share, e)
    }
}

/// Where the ink is.
const INK: P3 = [-0.44, 1.09, -0.68];
/// What the hands do while nobody stands there: one of these after another.
fn passes_time(s: &mut Score, rig: &Rig) {
    let at = |p: P3| Spot::at(p);
    let (mut pen, mut h) = (s.hand_at(rig.arm("pen"), 1.0), s.hand_at(rig.arm("stamp"), 1.0));
    // (the nib is so far beyond the hand)
    let ink = at(INK).off([0.0, 0.15, 0.0]);
    let bed = |x: f32, z: f32| at([x, 0.95 + 0.155, -0.98 + z]);
    match s.dice.below(5) {
        0 => {
            // the quill is dipped, twice, and the drop knocked off it
            s.point(&pen, Way::DOWN, 0.6);
            s.over(&mut pen, ink.off([0.0, 0.14, 0.0]), 1.2, Ease::Soft, [0.0, 0.1, -0.1]);
            for _ in 0..s.dice.int(1, 3) { s.to(&mut pen, ink.off([0.0, -0.02, 0.0]), 0.35, Ease::Soft); s.wait(&mut pen, 0.25); s.to(&mut pen, ink.off([0.0, 0.05, 0.0]), 0.3, Ease::Soft); }
            for _ in 0..2 { s.to(&mut pen, ink.off([0.035, 0.03, 0.0]), 0.09, Ease::Hit); s.to(&mut pen, ink.off([0.055, 0.06, 0.0]), 0.12, Ease::Out); }
            s.home(&mut pen, 1.2);
        }
        1 => {
            // it practises: somebody's name, over and over, on nothing
            s.point(&pen, Way::DOWN, 0.6);
            s.over(&mut pen, bed(0.10, 0.0).off([0.0, 0.08, 0.0]), 1.3, Ease::Soft, [0.0, 0.1, -0.15]);
            for _ in 0..s.dice.int(2, 3) {
                for i in 0..5 { let x = 0.09 - 0.035 * i as f32; let z = s.dice.range(0.012, 0.035); s.to(&mut pen, bed(x, z), 0.16, Ease::Soft); s.to(&mut pen, bed(x - 0.010, -z), 0.16, Ease::Soft); }
                s.to(&mut pen, bed(-0.10, 0.0).off([0.0, 0.07, 0.0]), 0.25, Ease::Soft);
                s.wait(&mut pen, 0.7);
            }
            s.home(&mut pen, 1.2);
        }
        2 | 3 => {
            // a number is lifted off its nail with one corner, read by the light, and let swing
            let i = s.dice.below(TAGS.len());
            let nail = Spot::At(Vec3::from(NAIL[i]) + Vec3::new(0.0, -0.075, -0.02));
            s.point(&h, Way::dir([0.0, 0.25, 1.0]), 0.9);
            s.to(&mut h, nail.off([0.0, 0.0, -0.22]), 1.5, Ease::Soft);
            s.to(&mut h, nail.off([0.0, -0.03, -0.04]), 0.6, Ease::Stalk);
            let b = rig.bone(TAGS[i]);
            s.go(b, Dof::RX, h.t, 0.3, 34.0, Ease::Soft);
            s.to(&mut h, nail.off([0.0, 0.02, -0.10]), 0.3, Ease::Soft);
            s.wait(&mut h, 1.2);
            let mut q = h.t;
            for v in [-18.0, 11.0, -6.0, 3.0, 0.0] { q = s.go(b, Dof::RX, q, 0.34, v, Ease::Soft); }
            s.to(&mut h, nail.off([0.0, 0.0, -0.24]), 0.4, Ease::Out);
            s.wait(&mut h, 0.8);
            s.home(&mut h, 1.5);
        }
        _ => {
            // the skin on the metal is broken, or it would set
            let pot = Spot::on(rig.bone("pot"), [0.0, 0.0, 0.13]);
            s.point(&h, Way::DOWN, 0.8);
            s.over(&mut h, pot.off([0.0, 0.26, 0.0]), 1.4, Ease::Soft, [0.0, 0.15, 0.0]);
            for _ in 0..s.dice.int(2, 3) { s.to(&mut h, pot.off([0.0, 0.03, 0.0]), 0.18, Ease::Hit); s.to(&mut h, pot.off([0.0, 0.16, 0.0]), 0.4, Ease::Out); }
            s.wait(&mut h, 0.6);
            s.home(&mut h, 1.4);
        }
    }
}
/// Somebody stands before her who has not brought anybody: they are weighed all the same, and the quill is held out to them.
fn offers(s: &mut Score, rig: &Rig) {
    let you = |d: P3| Spot::on(rig.bone("you.near"), d);
    let mut pen = s.hand_at(rig.arm("pen"), 1.5);
    s.point(&pen, Way::dir([-0.25, -0.30, 1.0]), 0.7);
    s.over(&mut pen, you([0.0; 3]), 1.1, Ease::Stalk, [0.0, 0.14, -0.05]);
    for _ in 0..3 {
        s.wait(&mut pen, 2.2);
        s.to(&mut pen, you([0.0, 0.02, 0.10]), 0.35, Ease::Soft);
        s.to(&mut pen, you([0.0, 0.03, -0.06]), 0.35, Ease::Snap);
        s.wait(&mut pen, 1.4);
        // (here)
        s.point(&pen, Way::DOWN, 0.4);
        s.to(&mut pen, Spot::at([0.03, 1.20, -1.0]), 0.6, Ease::Soft);
        for _ in 0..2 { s.to(&mut pen, Spot::at([0.03, 1.115, -1.0]), 0.12, Ease::Hit); s.to(&mut pen, Spot::at([0.03, 1.15, -1.0]), 0.2, Ease::Out); }
        s.point(&pen, Way::dir([-0.25, -0.30, 1.0]), 0.5);
        s.to(&mut pen, you([0.0; 3]), 0.8, Ease::Soft);
    }
    let mut h = s.hand_at(rig.arm("stamp"), 0.7);
    s.point(&h, Way::To(Spot::on(rig.bone("you"), [0.0; 3])), 0.6);
    s.to(&mut h, Spot::at([-0.98, 1.72, -0.30]), 0.9, Ease::Stalk);
    s.wait(&mut h, 14.0);
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    idle::knows(rig, p, n, [[-0.45, 1.06, -1.30], [0.22, 1.14, -1.14]]);
    idle::acts(rig, spec, p, n, "weigh", 12.0, &|s, _| passes_time(s, rig));
    if n.t.is_none() { idle::notices(rig, spec, p, n, "weigh", &|s| offers(s, rig)); }
    let q = Scales::of(rig);
    let (c, free) = (n.clock, idle(n));
    let near = since(n.clocks.near, 0.9, 2.2) * free;
    throat::alive(rig, p, n, 0);
    // ---- she is never quite level; now and then she finds forty grammes on an empty pan and looks for them
    let side = n.eyes.map_or(1.0, |e| if e.x < 0.0 { -1.0 } else { 1.0 });
    let seeks = { let x = (c + (s % 23) as f32).rem_euclid(31.0); since(x - 0.0, 1.0, 1.0) * since(9.0 - x, 2.0, 0.1) } * free * (1.0 - near);
    // (whoever comes near stands on it already, if you ask her: the pan on that side goes down)
    let deg = stir(c * 0.35, s) * 0.32 * free + seeks * (c * 1.1).sin() * 0.7 - side * near * (3.4 + 0.5 * (c * 2.6).sin() * (1.0 - since(n.clocks.near - 1.0, 3.0, 1.0)));
    let y = PX * deg.to_radians().sin();
    p.turn(q.beam, Vec3::Z, deg);
    p.slide(q.old, Vec3::NEG_Y * y);
    p.slide(q.new, Vec3::Y * y);
    p.slide(q.poise, Vec3::X * (seeks * 0.10 * (0.5 + 0.5 * (c * 0.8).sin())));
    if n.t.is_none() { p.turn(q.needle, Vec3::Z, -132.0); }
    p.turn(q.needle, Vec3::Z, stir(c * 2.1, s ^ 3) * 1.6 + seeks * 7.0 + near * 92.0);
    // ---- the hood hangs, and turns to where it hears somebody
    let hood = rig.bone("hood");
    p.turn(hood, Vec3::X, -5.0 + stir(c * 0.22, s ^ 5) * 4.0);
    p.turn(hood, Vec3::Z, stir(c * 0.19, s ^ 6) * 4.0);
    if let Some(e) = n.eyes { p.heeds.push(Heeds { bone: hood, from: Spot::At(e), to: Spot::At(e), mix: 1.0, turns: 60.0, leans: 24.0, much: since(n.clocks.near, 1.2, 2.5) }); }
    p.lamp[0] *= if stir(c * 5.5, s ^ 7) > 0.88 { 0.5 } else { 0.92 + 0.08 * stir(c * 2.0, s ^ 8) };
    // ---- her ribs breathe, and the light in them with it
    let b = (c * 1.05).sin() * 0.5 + 0.5;
    p.turn(rig.bone("ribs.l"), Vec3::Y, 3.6 * b * n.rate);
    p.turn(rig.bone("ribs.r"), Vec3::Y, -3.6 * b * n.rate);
    p.lamp[1] *= 0.55 + 0.45 * b;
    // ---- the metal in the pot heaves and pops
    let pot = rig.bone("pot");
    p.turn(pot, Vec3::Z, stir(c * 7.0, s ^ 9) * 0.6 * n.rate);
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == pot) { p.lamp[l] *= 0.80 + 0.20 * stir(c * 6.0, s ^ 10); }
    // ---- the wheels: when nobody wants anything of them they go back over an old number; near somebody they begin to count
    for (i, w) in WHEELS.iter().enumerate() {
        let at = (c * 0.030 + i as f32 * 0.013).fract();
        let again = { let x = at / 0.07; if x < 1.0 { x * x * (3.0 - 2.0 * x) } else { 1.0 } };
        let old = ((c * 0.030 + i as f32 * 0.013).floor() as i64 + i as i64) as usize;
        let v = shown(old) + 90.0 * (again - 1.0);
        if n.t.is_none() { p.turn(rig.bone(w), Vec3::X, v + near * 90.0 * (((c * (0.9 + 0.23 * i as f32)).floor()) + since((c * (0.9 + 0.23 * i as f32)).fract() - 0.7, 0.3, 0.01))); }
    }
    for (i, t) in TAGS.iter().enumerate() { p.turn(rig.bone(t), Vec3::Z, stir(c * 0.7, s ^ (20 + i as u64)) * 5.0); p.turn(rig.bone(t), Vec3::X, stir(c * 0.6, s ^ (30 + i as u64)) * 4.0); }
    // ---- a slip for whoever is near, with what they weigh on it: nobody asked for it
    let paper = since(n.clocks.near - 1.3, 0.5, 0.6) * free;
    p.slide(rig.bone("slip.w"), Vec3::new(0.0, 0.0, -0.40) * paper);
    p.turn(rig.bone("slip.w"), Vec3::X, -9.0 * paper + stir(c * 3.0, s ^ 12) * 2.0 * paper);
    p.slide(rig.bone("platen"), Vec3::NEG_Y * 0.10 * since((n.clocks.near - 1.2).min(1.45 - n.clocks.near), 0.12, 0.01) * free);
    // ---- the gate moves a little on its hinges, and the pen lies on the rail and taps
    p.turn(rig.bone("gate.l"), Vec3::Y, stir(c * 0.4, s ^ 14) * 1.4);
    p.turn(rig.bone("gate.r"), Vec3::Y, stir(c * 0.37, s ^ 15) * 1.4);
    if n.t.is_none() { for b in ["crate", "die", "slug", "pour"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); } }
}

/// Who or what stands on the pan.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Load { Feet, Seat, Neck, Block(f32), Bits(Part), Crate }
fn load(j: &Job) -> Load {
    let on = |p: Part| j.has & p.bit() != 0;
    if j.has == 0 { Load::Crate }
    else if j.tall < 1.06 && on(Part::Torso) { Load::Block(j.tall * 0.5) }
    else if on(Part::Torso) { if on(Part::LegL) || on(Part::LegR) { Load::Feet } else { Load::Seat } }
    else if on(Part::Head) { Load::Neck }
    else { Load::Bits(Part::LIMBS.into_iter().find(|p| on(*p)).unwrap_or(Part::ArmL)) }
}

/// All that a job here has to do with.
struct Work<'a> { rig: &'a Rig, j: &'a Job, q: Scales, m: Hands, what: Load, thing: Option<u8> }
impl Work<'_> {
    fn b(&self, n: &str) -> Id { self.rig.bone(n) }
    fn awake(&self) -> bool { self.j.awake && self.j.has & 1 != 0 }
    /// Is there anybody on the pan at all?
    fn somebody(&self) -> bool { !matches!(self.what, Load::Bits(_) | Load::Crate) }
    /// What they look at from then on; and what is seen on their face.
    fn eyes(&self, s: &mut Score, t: f32, at: Option<Spot>) { if self.somebody() { s.sees(0, t, at); } }
    fn shows(&self, s: &mut Score, t: f32, long: f32, what: Feeling, much: f32) { if self.somebody() { s.shows(0, t, long, what, much); } }
    /// Where whoever brought them is; or the door, if they have gone.
    fn owner(&self) -> Spot { if self.j.at.length() > 0.1 { Spot::At(self.j.at) } else { Spot::at([0.4, 1.5, -3.2]) } }
    /// Where the number goes: the nape; and the way there from it.
    fn nape(&self) -> (Spot, Vec3) {
        let k = self.j.tall / 1.65;
        match self.what {
            Load::Feet | Load::Seat if self.j.has & 1 != 0 => (Spot::limb(J::Neck, [0.0, 0.005 * k, 0.075 * k]), Vec3::new(0.0, 0.10, 1.0)),
            Load::Feet | Load::Seat => (Spot::limb(J::Chest, [0.0, 0.06 * k, 0.095 * k]), Vec3::new(0.0, 0.2, 1.0)),
            Load::Neck => (Spot::limb(J::Head, [0.05, 0.02, 0.17]), Vec3::new(0.35, 0.25, 1.0)),
            Load::Block(h) => (Spot::limb(J::Seat, [0.08, h, 0.0]), Vec3::Y),
            Load::Bits(_) => (Spot::thing(self.thing.unwrap_or(0)).off([0.0, -0.18, 0.0]), Vec3::new(0.0, 0.0, 1.0)),
            Load::Crate => (Spot::on(self.b("crate"), [0.0, 0.52, 0.0]), Vec3::Y),
        }
    }
    /// They come to stand on it (or are set down), and it goes down with them, on to its stops. Says when it has.
    fn comes(&mut self, s: &mut Score) -> f32 {
        let (j, k, old) = (self.j, self.j.tall / 1.65, self.q.old);
        let crate_ = self.b("crate");
        s.set(crate_, Dof::Size, if self.what == Load::Crate { 0.0 } else { -1.0 });
        for g in ["gate.l", "gate.r"] { s.set(self.b(g), Dof::RY, 0.0); }
        let on = |p: P3| Spot::on(old, p);
        let t = match self.what {
            Load::Feet => {
                let ramp = |z: f32| Spot::at([-PX, ((z + 1.62) / 0.88).clamp(0.0, 1.0) * 0.30, z]);
                let slow = 0.50 + 0.16 * (1.0 - j.fight) + s.dice.range(0.0, 0.12);
                s.stands(0, 0.0, 0.0, j.tall, ramp(-2.2), 180.0, 0.0, Ease::Line);
                s.fight(0, 0.0, 0.1, 0.10 + 0.2 * j.fight);
                self.eyes(s, 0.0, Some(Spot::on(self.q.beam, [0.0, 0.0, 0.0])));
                let turn = s.dice.sign();
                let t = s.walks(0, 0.0, j.tall, &[(ramp(-2.2), 180.0), (ramp(-1.86), 180.0), (ramp(-1.48), 180.0), (ramp(-1.12), 180.0)], slow);
                // (some stop at the foot of it, and look round)
                let doubt = s.dice.chance(0.25 + 0.5 * j.fight);
                let t = if doubt { self.eyes(s, t, Some(self.owner())); if self.awake() { s.say(t + 0.3, Voice::Victim, "here"); } t + s.dice.range(0.7, 1.6) } else { t };
                let step = t + slow * 0.8;
                let t = s.walks(0, t, j.tall, &[(ramp(-1.12), 180.0), (ramp(-0.80), 180.0), (on([0.0, 0.0, -0.42]), 180.0), (on([0.0, 0.0, -0.02]), 180.0)], slow);
                // it gives under the first foot
                self.q.tips(s, step + slow * 0.8, 0.34, STOP, Ease::Hit);
                s.sound(step + slow * 0.8 + 0.30, "arm.mill.set", on([0.0, -0.1, 0.0]), 0.8, 0.9);
                s.cue(step + slow * 0.8 + 0.30, What::Jolt(0.10));
                s.fight(0, step + slow * 0.8, 0.2, 0.45);
                s.fight(0, step + slow * 0.8 + 0.9, 0.6, 0.12 + 0.2 * j.fight);
                self.eyes(s, t - 0.3, Some(self.owner()));
                s.walks(0, t, j.tall, &[(on([0.0, 0.0, -0.02]), 180.0), (on([0.0, 0.0, 0.0]), 180.0 - 90.0 * turn), (on([0.0, 0.0, 0.0]), 0.0)], slow * 0.9)
            }
            _ => {
                // set down on it by whoever brought them
                let up = 0.42;
                let high = match self.what { Load::Seat => 0.085 * k, Load::Neck => 0.03, Load::Block(h) => h, _ => 0.0 };
                match self.what {
                    Load::Neck => { s.go(self.b("collar"), Dof::Y, 0.0, 0.5, 0.02, Ease::Snap); s.perch(0, 0.0, 0.0, on([0.0, high + up, 0.0]), Quat::IDENTITY, Ease::Line); s.perch(0, 0.45, 0.7, on([0.0, high, 0.0]), Quat::IDENTITY, Ease::Oil); }
                    Load::Block(h) => { s.block(0, h); s.seat(0, 0.0, 0.0, on([0.0, high + up, 0.0]), Quat::IDENTITY, Ease::Line); s.seat(0, 0.45, 0.7, on([0.0, high, 0.0]), Quat::IDENTITY, Ease::Oil); }
                    Load::Seat => {
                        s.seat(0, 0.0, 0.0, on([0.0, high + up, 0.14]), Quat::IDENTITY, Ease::Line);
                        s.seat(0, 0.45, 0.7, on([0.0, high, 0.18]), Quat::from_rotation_x(0.10), Ease::Oil);
                    }
                    Load::Bits(p) => { let g = s.limb(p, on([0.0, 0.05 + up, 0.24]), Quat::from_rotation_x(PI * 0.5)); s.lay(g, 0.45, 0.6, on([0.0, 0.055, 0.24]), Quat::from_rotation_x(PI * 0.5), Ease::Oil, [0.0; 3]); self.thing = Some(g); }
                    Load::Crate => { s.set(crate_, Dof::Y, up); s.go(crate_, Dof::Y, 0.45, 0.7, 0.0, Ease::Oil); }
                    Load::Feet => {}
                }
                if self.somebody() { s.fight(0, 0.0, 0.1, 0.10 + 0.4 * j.fight); self.eyes(s, 0.0, Some(self.owner())); }
                self.q.tips(s, 1.10, 0.34, STOP, Ease::Hit);
                s.sound(1.42, "arm.mill.set", on([0.0, -0.1, 0.0]), 0.8, 0.9);
                s.cue(1.42, What::Jolt(0.10));
                2.0
            }
        };
        // ---- the hood has heard somebody, and bends over to them
        self.bends(s, t - 1.6, Some(on([0.0, 1.6 * k, 0.0])));
        // ---- they hold on, as one is asked to
        if self.what == Load::Feet && k < 1.24 || self.what == Load::Seat {
            let y = if self.what == Load::Seat { 0.46 * k } else { 0.955 };
            let late = [s.dice.range(0.0, 0.5), s.dice.range(0.0, 0.5)];
            for (i, (w, b, x)) in [(J::WristL, "rail.l", 1.0f32), (J::WristR, "rail.r", -1.0)].into_iter().enumerate() { s.pin(0, w, t + late[i] - 0.4, 0.5, Spot::on(self.b(b), [x * 0.05, y, -0.06]), 0.96, Ease::Soft); }
        }
        t
    }
    /// The hood turns and leans to a place, or hangs as it hangs.
    fn bends(&self, s: &mut Score, t: f32, to: Option<Spot>) {
        s.heeds(self.b("hood"), t.max(0.0), 1.1, to, 78.0, 26.0);
    }
    /// The poise creeps out along the worm until she floats, and says what they come to. It may go too far. Says when she stands still.
    fn weighs(&self, s: &mut Score, t: f32) -> f32 {
        let (q, m) = (&self.q, &self.m);
        let share = (0.12 + 0.62 * self.j.much).clamp(0.1, 0.8);
        let far = 0.25 + 1.05 * share;
        let at = Spot::on(q.poise, [0.0; 3]);
        let secs = m.secsish(s.dice.range(2.3, 3.2));
        let past = s.dice.chance(0.16 + 0.34 * self.j.cruel);
        s.hum(t, secs, "arm.on.mill.screws", at, 0.45, 1.0);
        for i in 0..7 { s.sound(t + secs * (i as f32 + 0.45) / 7.0, "arm.mill.latch", at, 0.35, 0.94 + 0.03 * i as f32); }
        s.sound(t + 0.1, "arm.mill.poise", at, 0.5, 1.0);
        s.go(q.poise, Dof::X, t, secs, if past { far + 0.30 } else { far }, Ease::Notch(7));
        q.says(s, t + secs * 0.5, secs * 0.7, share, Ease::Snap);
        let up = t + secs * 0.80;
        if past {
            // too far: up they go, and she has to come back for them
            let e = q.tips(s, up, 0.55, -STOP, Ease::Hit);
            s.sound(e, "arm.mill.set", Spot::on(q.new, [0.0; 3]), 0.7, 1.0);
            s.cue(e, What::Jolt(0.08));
            if self.somebody() { s.fight(0, up, 0.2, 0.75); }
            let e = e + 0.3 + 0.9 * self.j.cruel;
            let mut e = e;
            for _ in 0..if self.j.cruel > 0.7 { s.dice.int(1, 2) } else { 0 } {
                // (it is let go once more, only to see them come down)
                s.go(q.poise, Dof::X, e, 0.35, far - 0.22, Ease::Snap);
                let d = q.tips(s, e + 0.25, 0.48, STOP, Ease::In);
                s.sound(d, "arm.mill.set", Spot::on(q.old, [0.0; 3]), 0.8, 0.85);
                s.cue(d, What::Jolt(0.10));
                s.cue(d, What::Dread(0.2));
                s.go(q.poise, Dof::X, d + 0.25, 0.4, far + 0.30, Ease::Snap);
                e = q.tips(s, d + 0.5, 0.7, -STOP, Ease::Oil) + 0.35;
            }
            s.go(q.poise, Dof::X, e, 0.7, far, Ease::Notch(2));
            s.sound(e + 0.2, "arm.mill.poise", at, 0.5, 0.9);
            s.sound(e + 0.55, "arm.mill.poise", at, 0.5, 0.86);
            if self.somebody() { s.fight(0, e + 0.6, 0.6, 0.15 + 0.2 * self.j.fight); }
            let n = s.dice.int(3, 4);
            q.swings(s, e + 0.35, 0.0, 3.6, n)
        } else {
            let (n, d) = (s.dice.int(3, 5), s.dice.range(2.6, 4.2));
            q.swings(s, up, 0.0, -d, n)
        }
    }
    /// The wheels over the cashier's head run, and stop one after another at a number.
    fn counts(&self, s: &mut Score, t: f32, secs: f32) -> f32 {
        let from_left = s.dice.chance(0.5);
        let at = Spot::at([0.0, 2.02, -0.4]);
        let mut end = t;
        for (i, w) in WHEELS.iter().enumerate() {
            let b = self.rig.bone(w);
            let k = if from_left { i } else { 6 - i } as f32 / 6.0;
            let stop = t + secs * (0.35 + 0.65 * k);
            let was = s.now(b, Dof::RX, t);
            // (so many whole turns, and on to whichever it is)
            let to = shown(s.dice.below(FIGS)) + 360.0 * ((was / 360.0).floor() + (stop - t) * 1.6).round();
            s.go(b, Dof::RX, t, stop - t, to, Ease::Snap);
            s.sound(stop - 0.05, "arm.mill.tick", at, 0.35, 0.9 + 0.05 * i as f32);
            end = f32::max(end, stop);
        }
        s.hum(t, secs, "arm.on.mill.drums", at, 0.4, 1.0);
        end
    }
    /// Their number is cast: the pot bows, the metal runs, the mould lies there red. Twice, if the first is no good. Says when it can be taken.
    fn casts(&self, s: &mut Score, t: f32) -> f32 {
        let (pot, slug) = (self.b("pot"), self.b("slug"));
        let mouth = Spot::at([-0.79, 1.19, -0.52]);
        let mut t = t;
        s.set(slug, Dof::Size, -1.0);
        for i in 0..if s.dice.chance(0.22) { 2 } else { 1 } {
            if i > 0 { s.go(slug, Dof::Size, t, 0.2, -1.0, Ease::Line); s.sound(t, "arm.mill.drop", Spot::on(slug, [0.0; 3]), 0.4, 1.4); }
            let e = s.go(pot, Dof::RX, t, 0.7, -46.0, Ease::Oil);
            s.go(self.b("pour"), Dof::Size, e - 0.12, 0.10, 0.0, Ease::Line);
            s.go(self.b("pour"), Dof::Size, e + 0.50, 0.14, -1.0, Ease::Line);
            s.fx(e, 0.6, Fx::Slag, Spot::at([-0.79, 1.0, -0.64]), [0.0, 1.0, -0.3], 0.35);
            s.fx(e - 0.1, 0.5, Fx::Embers, mouth, [0.0, 1.0, 0.0], 0.8);
            s.fx(e + 0.4, 1.3, Fx::Steam, Spot::at([-0.79, 1.0, -0.62]), [0.0, 1.0, 0.0], 0.5);
            s.sound(e - 0.1, "arm.mill.slag", Spot::at([-0.79, 1.0, -0.6]), 0.6, 1.0);
            s.go(slug, Dof::Size, e + 0.05, 0.4, 0.0, Ease::Out);
            s.go(slug, Dof::Heat, e, 0.05, 0.95, Ease::Line);
            s.go(slug, Dof::Heat, e + 0.6, 7.0, 0.30, Ease::Out);
            s.go(pot, Dof::RX, e + 0.55, 0.8, 0.0, Ease::Soft);
            t = e + 1.1;
        }
        t
    }
    /// White, yellow, pink: three blows, and each has its own way. Says when the white one lies there to be signed.
    fn prints(&self, s: &mut Score, t: f32, papers: &[usize]) -> f32 {
        let platen = self.b("platen");
        let bed = Spot::at([0.0, 0.96, -0.86]);
        let mut t = t;
        for (n, &i) in papers.iter().enumerate() {
            let sheet = self.b(["slip.w", "slip.y", "slip.p"][i]);
            s.spin(self.b(["web.w", "web.y", "web.p"][i]), Vec3::Z, t, 0.1, 1.5);
            s.spin(self.b(["web.w", "web.y", "web.p"][i]), Vec3::Z, t + 0.4, 0.2, 0.0);
            s.go(sheet, Dof::Z, t, 0.40, -0.30, Ease::Snap);
            s.sound(t, "arm.mill.leaf", bed, 0.4, 1.0 + 0.08 * n as f32);
            let e = s.go(platen, Dof::Y, t + 0.40, 0.20, -0.115, Ease::Hit);
            s.sound(e - 0.02, "arm.mill.platen", bed, 0.9, 1.0 - 0.05 * n as f32);
            s.cue(e, What::Jolt(0.05));
            let mut up = e + 0.1;
            // (one of them sticks to it, and has to be shaken off)
            if s.dice.chance(0.18) { up = s.go(platen, Dof::Y, up, 0.2, -0.06, Ease::Snap); s.go(sheet, Dof::Y, up - 0.2, 0.2, 0.05, Ease::Snap); for _ in 0..2 { up = s.go(platen, Dof::Y, up, 0.09, -0.02, Ease::Hit); up = s.go(platen, Dof::Y, up, 0.09, -0.06, Ease::Hit); s.sound(up, "arm.mill.tap", bed, 0.4, 1.3); } s.go(sheet, Dof::Y, up, 0.15, 0.0, Ease::Drop); }
            s.go(platen, Dof::Y, up, 0.32, 0.0, Ease::Soft);
            match i {
                0 => { s.go(sheet, Dof::Z, up + 0.15, 0.35, -0.42, Ease::Out); s.go(sheet, Dof::RX, up + 0.25, 0.3, -7.0, Ease::Soft); }
                // to the docket: across to the rail of the pan, where it hangs
                1 => { s.go(sheet, Dof::Y, up + 0.1, 0.3, 0.16, Ease::Out); s.go(sheet, Dof::Z, up + 0.4, 0.4, 0.0, Ease::In); s.go(sheet, Dof::Y, up + 0.8, 0.05, 0.0, Ease::Line); }
                // and up the windpipe
                _ => {
                    s.go(sheet, Dof::Z, up + 0.1, 0.3, 0.0, Ease::In);
                    let shot = self.b("shot");
                    s.sound(up + 0.5, "arm.mill.tube", Spot::on(shot, [0.0; 3]), 0.8, 1.0);
                    s.go(shot, Dof::Y, up + 0.5, 0.75, 3.75, Ease::In);
                    s.go(shot, Dof::Size, up + 1.25, 0.02, -1.0, Ease::Line);
                    s.go(shot, Dof::Y, up + 1.3, 0.02, -0.12, Ease::Line);
                    s.go(shot, Dof::Size, up + 1.4, 0.02, 0.0, Ease::Line);
                    s.go(shot, Dof::Y, up + 1.45, 0.4, 0.0, Ease::Soft);
                }
            }
            t = up + 0.28 + s.dice.range(0.0, 0.2);
        }
        t
    }
    /// The pen is held out to whoever is to sign; they take their time over it, or look away and it is done for them. The one on the pan watches the pen. Says when it is signed.
    fn signs(&self, s: &mut Score, t: f32) -> f32 {
        let j = self.j;
        let mut pen = s.hand_at(self.rig.arm("pen"), t);
        let paper = |x: f32, z: f32| Spot::at([x, 0.965, -1.02 + z]);
        let tip = Spot::on(self.rig.arms[pen.arm].tool, [0.0, -0.15, 0.0]);
        self.eyes(s, t + 0.2, Some(tip));
        s.say(t + 0.2, Voice::Head, "sign");
        // held out: its blunt end to them
        let owner = match self.owner() { Spot::At(p) => p, _ => Vec3::new(0.4, 1.5, -2.0) };
        let mid = Vec3::new(-0.05, 1.08, -0.98);
        let hold = mid + (Vec3::new(owner.x, 1.10, owner.z) - mid).with_y(0.0).normalize_or(Vec3::NEG_Z) * 0.24;
        s.point(&pen, Way::dir([-0.25, -0.25, 1.0]), 0.5);
        s.over(&mut pen, Spot::At(hold), self.m.secsish(1.0), Ease::Stalk, [0.0, 0.16, -0.05]);
        s.deed(pen.t, Deed::Ask);
        let mut wait = 0.5 + s.dice.range(0.3, 1.0) + j.cruel * s.dice.range(0.8, 2.4);
        let how = s.dice.weighted(&[1.0, 0.8, 0.45 + 0.4 * j.cruel]);
        if self.awake() { s.say(pen.t + 0.4, Voice::Victim, "pen"); s.say(pen.t + wait * 0.8 + 0.3, Voice::Watcher, "owner"); }
        self.shows(s, pen.t + 0.3, wait + 0.6, Feeling::Fear, 0.35);
        if how == 1 {
            // once more, nearer
            s.wait(&mut pen, wait * 0.5);
            s.to(&mut pen, Spot::At(hold + Vec3::new(0.0, 0.03, 0.10)), 0.35, Ease::Soft);
            s.wait(&mut pen, 0.25);
            s.to(&mut pen, Spot::At(hold + Vec3::new(0.02, 0.05, -0.10)), 0.3, Ease::Snap);
            wait *= 0.5;
        }
        s.wait(&mut pen, wait);
        if how == 2 { s.say(pen.t, Voice::Head, "allow"); s.to(&mut pen, Spot::At(hold + Vec3::new(0.0, 0.08, 0.05)), 0.25, Ease::Soft); }
        // ---- and it is written: up and down, a loop, a dash, a dot
        s.point(&pen, Way::dir([-0.25, -1.0, 0.45]), 0.35);
        s.to(&mut pen, paper(0.07, 0.03).off([0.0, 0.05, 0.0]), 0.4, Ease::Soft);
        let n = s.dice.int(4, 7);
        let quick = if how == 2 { 0.10 } else { s.dice.range(0.12, 0.20) };
        s.hum(pen.t + 0.1, n as f32 * quick * 2.0, "arm.on.mill.pen", paper(0.0, 0.0), 0.35, 1.0);
        for i in 0..n {
            let x = 0.07 - 0.14 * (i as f32 + 0.5) / n as f32;
            s.to(&mut pen, paper(x, 0.028 * s.dice.clone().range(0.6, 1.4)), quick, Ease::Soft);
            s.to(&mut pen, paper(x - 0.008, -0.020), quick, Ease::Soft);
            s.dice.next();
        }
        s.to(&mut pen, paper(-0.02, -0.035), 0.18, Ease::Out);
        s.to(&mut pen, paper(-0.05, 0.0).off([0.0, 0.06, 0.0]), 0.25, Ease::Soft);
        let dot = if j.cruel > 0.6 { 0.6 } else { 0.05 };
        s.wait(&mut pen, dot);
        s.to(&mut pen, paper(-0.05, 0.0), 0.10, Ease::Hit);
        s.sound(pen.t, "arm.mill.tap", paper(-0.05, 0.0), 0.35, 1.7);
        let done = pen.t;
        // the slip is drawn in: it is theirs no longer
        s.go(self.b("slip.w"), Dof::Z, done + 0.35, 0.5, 0.0, Ease::Snap);
        s.go(self.b("slip.w"), Dof::RX, done + 0.35, 0.3, 0.0, Ease::Soft);
        s.sound(done + 0.35, "arm.mill.leaf", paper(0.0, 0.0), 0.5, 0.8);
        s.home(&mut pen, 0.9);
        done
    }
    /// The number, still warm, goes on to the nape. Whoever is cruel shows it to them first; whoever is not touches the shoulder, so that they know. Says when it has let go; the slug is on it.
    fn stamps(&self, s: &mut Score, t: f32, cold: bool) -> Hand {
        let (rig, j, m) = (self.rig, self.j, &self.m);
        let mut h = s.hand_at(rig.arm("stamp"), t);
        let (die, slug) = (self.b("die"), self.b("slug"));
        s.set(die, Dof::Size, if cold { 0.0 } else { -1.0 });
        if !cold {
            let mould = Spot::on(slug, [0.0, 0.015, 0.0]);
            s.point(&h, Way::DOWN, 0.6);
            s.to(&mut h, mould.off([0.0, 0.22, 0.05]), m.secsish(0.8), Ease::Soft);
            s.to(&mut h, mould, m.secsish(0.35), Ease::Oil);
            s.sound(h.t, "arm.mill.clamp", mould, 0.5, 1.3);
            s.fx(h.t, 0.5, Fx::Steam, mould, [0.0, 1.0, 0.0], 0.5);
            s.go(die, Dof::Size, h.t, 0.01, 0.0, Ease::Line);
            s.go(die, Dof::Heat, h.t, 0.01, 0.80, Ease::Line);
            s.go(slug, Dof::Size, h.t, 0.01, -1.0, Ease::Line);
            s.wait(&mut h, 0.15);
            s.to(&mut h, mould.off([-0.10, 0.45, 0.10]), m.secsish(0.4), Ease::Soft);
        }
        self.bends(s, h.t, if j.cruel > 0.45 { Some(Spot::limb(J::Neck, [0.0, 0.0, 0.1])) } else { Some(Spot::at([1.6, 1.2, -1.4])) });
        let (at, way) = self.nape();
        let face = self.j.has & 1 != 0 && !matches!(self.what, Load::Block(_));
        let points = |at: Spot, way: Vec3| match at { Spot::Limb(q, _) => Way::Body(q, -way), _ => Way::Dir(-way) };
        if face && self.awake() && j.cruel > 0.55 && !cold {
            // ---- they are to see it: it stops before their face, glowing, and is turned so that it can be read
            // (measured from the neck: the face turns to it, and would drive it on before itself)
            let k = j.tall / 1.65;
            let before = Spot::limb(J::Neck, [0.03, 0.22 * k, -0.17 * k - 0.34]);
            s.point(&h, Way::Body(J::Neck, Vec3::new(-0.15, -0.10, 1.0)), 0.6);
            s.over(&mut h, before, m.secsish(1.0), Ease::Stalk, [0.0, 0.1, -0.25]);
            self.eyes(s, h.t - 0.5, Some(Spot::on(rig.arms[h.arm].tool, [0.0, -0.24, 0.0])));
            self.shows(s, h.t - 0.2, 2.2, Feeling::Fear, 0.9);
            s.roll(&h, 180.0, 0.6, Ease::Soft);
            let w = 0.8 + 1.4 * j.cruel;
            s.cue(h.t + 0.2, What::Dread(0.5));
            s.say(h.t + 0.3, Voice::Head, "show");
            s.wait(&mut h, w);
            s.roll(&h, 0.0, 0.5, Ease::Soft);
            s.over(&mut h, at.off((way.normalize() * 0.34 + Vec3::Y * 0.12).into()), m.secsish(0.9), Ease::Soft, [-0.2, 0.42, 0.0]);
            self.eyes(s, h.t - 0.5, Some(self.owner()));
        } else {
            s.over(&mut h, at.off((way.normalize() * 0.36 + Vec3::Y * 0.10).into()), m.secsish(1.1), Ease::Soft, [0.0, 0.30, 0.15]);
            if face && self.awake() && j.cruel < 0.35 {
                // ---- twice on the shoulder: that they know somebody is there
                let sh = Spot::limb(J::ShoulderL, [0.02, 0.06, 0.02]);
                s.point(&h, Way::DOWN, 0.3);
                s.to(&mut h, sh.off([0.0, 0.10, 0.04]), 0.35, Ease::Soft);
                for _ in 0..2 { s.to(&mut h, sh.off([0.0, 0.012, 0.0]), 0.14, Ease::Soft); s.sound(h.t, "arm.mill.tap", sh, 0.2, 0.8); s.to(&mut h, sh.off([0.0, 0.07, 0.0]), 0.16, Ease::Soft); }
                s.say(h.t, Voice::Head, "warm");
                s.to(&mut h, at.off((way.normalize() * 0.30 + Vec3::Y * 0.05).into()), 0.45, Ease::Soft);
            }
        }
        s.point(&h, points(at, way), 0.3);
        s.to(&mut h, at.off((way.normalize() * 0.16).into()), m.secsish(0.4), Ease::Stalk);
        let w = 0.15 + j.cruel * s.dice.range(0.1, 0.9);
        s.wait(&mut h, w);
        s.to(&mut h, at.off((way.normalize() * 0.012).into()), 0.13, Ease::Hit);
        let hit = h.t;
        s.deed(hit, Deed::Stamp);
        s.sound(hit, "arm.mill.stamp", at, 0.9, 1.0);
        s.cue(hit, What::Jolt(0.12));
        s.cue(hit, What::Hurt(if cold { 0.35 } else { 0.7 }));
        if !cold { s.sound(hit + 0.05, "arm.mill.solder", at, 0.6, 1.0); s.fx(hit, 1.1, Fx::Smoke, at, way.into(), 0.9); s.fx(hit, 0.6, Fx::Steam, at, way.into(), 0.6); }
        if self.somebody() {
            s.fight(0, hit, 0.08, 1.0);
            s.fight(0, hit + 0.5, 1.0, 0.35 + 0.35 * j.fight);
            self.shows(s, hit, 0.5, Feeling::Surprise, 1.0);
            self.shows(s, hit + 0.5, 1.4, Feeling::Pain, 0.9);
            self.shows(s, hit + 1.9, 6.0, if j.fight > 0.6 { Feeling::Anger } else { Feeling::Grief }, 0.8);
            self.eyes(s, hit + 0.9, Some(self.owner()));
            if self.awake() { s.say(hit + 0.9, Voice::Victim, "stamp"); }
        }
        // (the scales have felt it too: for a moment they weigh the blow)
        self.q.says(s, hit, 0.12, 0.97, Ease::Hit);
        self.q.says(s, hit + 0.16, 1.1, (0.12 + 0.62 * j.much).clamp(0.1, 0.8), Ease::Snap);
        self.q.swings(s, hit, 0.0, 1.6, 3);
        let stays = if cold { 0.15 } else { 0.35 + 0.5 * j.cruel };
        s.wait(&mut h, stays);
        s.to(&mut h, at.off((way.normalize() * 0.22 + Vec3::Y * 0.04).into()), m.secsish(0.35), Ease::Out);
        if face && j.cruel < 0.3 {
            // (and once more on the shoulder: it is over)
            let sh = Spot::limb(J::ShoulderL, [0.0, 0.06, 0.02]);
            s.point(&h, Way::DOWN, 0.3);
            s.to(&mut h, sh.off([0.0, 0.10, 0.05]), 0.4, Ease::Soft);
            s.to(&mut h, sh.off([0.0, 0.014, 0.0]), 0.25, Ease::Soft);
            s.wait(&mut h, 0.55);
            s.to(&mut h, sh.off([0.0, 0.16, 0.06]), 0.3, Ease::Soft);
        }
        if !cold { s.go(die, Dof::Heat, hit, 1.5, 0.35, Ease::Out); }
        h
    }
    /// The slug goes back into the pot: now the number is nowhere but on them.
    fn melts_it(&self, s: &mut Score, h: &mut Hand) {
        let die = self.b("die");
        let pot = Spot::on(self.b("pot"), [0.0, -0.03, 0.13]);
        s.point(h, Way::DOWN, 0.5);
        s.over(h, pot.off([0.0, 0.34, 0.0]), self.m.secsish(1.0), Ease::Soft, [0.0, 0.2, 0.0]);
        s.to(h, pot.off([0.0, 0.035, 0.0]), self.m.secsish(0.3), Ease::Oil);
        s.fx(h.t, 0.35, Fx::Slag, pot, [0.0, 1.0, 0.0], 1.0);
        s.fx(h.t, 0.9, Fx::Steam, pot, [0.0, 1.0, 0.0], 0.4);
        s.sound(h.t, "arm.mill.slag", pot, 0.4, 1.3);
        s.go(die, Dof::Size, h.t + 0.1, 0.25, -1.0, Ease::In);
        s.wait(h, 0.4);
        s.home(h, 1.0);
    }
    /// Money falls into the bowl, piece by piece. Says when the last has stopped.
    fn pays(&self, s: &mut Score, t: f32, what: u8) -> f32 {
        let n = (1.0 + self.j.much * 5.4).round().clamp(1.0, 6.0) as usize;
        let mut t = t;
        for (i, c) in COINS.iter().enumerate().take(n) {
            let b = self.rig.bone(c);
            let (x, z) = (s.dice.range(-0.05, 0.05), -0.23 + s.dice.range(-0.04, 0.04));
            let e = s.go(b, Dof::Z, t, 0.30, -0.16, Ease::In);
            s.go(b, Dof::Y, t, 0.30, -0.12, Ease::In);
            s.go(b, Dof::RX, t, 0.55, 360.0 + s.dice.clone().range(-18.0, 18.0), Ease::Line);
            s.go(b, Dof::X, e, 0.22, x, Ease::Line);
            s.go(b, Dof::Z, e, 0.22, z, Ease::Out);
            let y = -0.190 + 0.009 * i as f32;
            let e = s.go(b, Dof::Y, e, 0.14, y, Ease::Drop);
            s.go(b, Dof::Y, e, 0.05, y + 0.03, Ease::Out);
            s.go(b, Dof::Y, e + 0.05, 0.06, y, Ease::Drop);
            s.sound(e, "arm.mill.coin", Spot::at([0.40, 0.95, -0.93]), 0.5, s.dice.clone().range(0.9, 1.15));
            t += s.dice.range(0.16, 0.42);
        }
        s.deed(t + 0.25, Deed::Serve(what));
        // (whoever it belongs to has taken it by the time the next one stands there)
        for c in COINS.iter().take(n) { let b = self.rig.bone(c); s.go(b, Dof::Size, t + 3.0, 0.15, -1.0, Ease::Line); }
        t + 0.3
    }
    /// The rails fold away from under their hands, the ribs open, and the floor they stand on begins to turn: backwards, out of the light, with their face to whoever brought them.
    /// Says when they are off the pan, and when they are through the wall.
    fn goes(&self, s: &mut Score, t: f32) -> [f32; 2] {
        let (j, q) = (self.j, &self.q);
        // the beam is caught: it is level now, and stays so
        s.sound(t, "arm.mill.latch", Spot::on(q.beam, [0.0; 3]), 0.7, 0.9);
        let t = q.tips(s, t, 0.5, 0.0, Ease::Soft).max(t + 0.3);
        let kind = j.cruel < 0.3 && self.what == Load::Feet && self.awake();
        let first = s.dice.below(2);
        for (i, (b, w, d)) in [("rail.l", J::WristL, 104.0f32), ("rail.r", J::WristR, -104.0)].into_iter().enumerate() {
            let b = self.b(b);
            let t0 = t + if i == first { 0.0 } else { 0.35 };
            if let Some(at) = s.pinned(0, w) { s.pin(0, w, t0 + 0.18, 0.12, at, 0.0, Ease::Out); }
            s.go(b, Dof::RZ, t0, 0.9, d, Ease::Hit);
            s.sound(t0 + 0.05, "arm.mill.unlatch", Spot::on(b, [0.0; 3]), 0.6, 1.0);
            s.sound(t0 + 0.75, "arm.mill.tap", Spot::on(b, [0.0; 3]), 0.5, 0.7);
        }
        for (g, d) in [("gate.l", -112.0f32), ("gate.r", 112.0)] { let b = self.b(g); s.go(b, Dof::RY, t + 0.5, 0.8, d, Ease::Soft); s.sound(t + 0.5, "arm.mill.unlatch", Spot::on(b, [0.0; 3]), 0.4, 1.2); }
        let mut t = t + 1.0;
        s.say(t - 0.6, Voice::Head, "next");
        // ---- the floor
        let (z0, z1) = (0.0f32, MOUTH);
        let long = s.dice.range(3.0, 3.8) + 2.4 * j.cruel;
        let stop = (j.cruel > 0.5 && s.dice.chance(0.6)).then(|| s.dice.range(0.7, 1.8));
        let v = (z1 - z0) / long / (TAU * ROLL);
        let rolls = |s: &mut Score, a: f32, b: f32| for r in ROLLS.iter().chain(OUTS.iter()) { let r = self.rig.bone(r); s.spin(r, Vec3::X, a, 0.35, v); s.spin(r, Vec3::X, b, 0.4, 0.0); };
        let at = |z: f32, y: f32, x: f32| Spot::at([-PX + x, BED - 0.01 + y, z]);
        if kind {
            // (they are asked to turn round first: so they do not see who goes home without them)
            s.say(t - 0.3, Voice::Head, "turn");
            self.eyes(s, t - 0.1, None);
            t = s.walks(0, t, j.tall, &[(Spot::on(q.old, [0.0; 3]), 0.0), (Spot::on(q.old, [0.0, 0.0, 0.0]), 90.0), (Spot::on(q.old, [0.0, 0.0, 0.04]), 180.0)], 0.55);
            self.eyes(s, t - 0.4, Some(Spot::at([-PX, 1.7, 4.0])));
        } else { self.eyes(s, t, Some(self.owner())); }
        let legs = [(z0, z1 * 0.42), (z1 * 0.42, z1)];
        for (i, (a, b)) in legs.into_iter().enumerate() {
            let secs = long * (b - a) / (z1 - z0);
            if i == 1 { if let Some(w) = stop {
                // it stops: for as long as it takes to believe in it
                s.sound(t, "arm.mill.carrier_stop", at(0.6, 0.0, 0.0), 0.6, 1.0);
                self.shows(s, t + 0.2, w, Feeling::Joy, 0.5);
                s.say(t + 0.3, Voice::Victim, "stops");
                t += w;
            } }
            rolls(s, t, t + secs - 0.2);
            s.hum(t, secs, "arm.on.mill.rollers", at((a + b) * 0.5, 0.0, 0.0), 0.5, 0.9);
            self.rides(s, t, secs, a, b, if kind { 180.0 } else { 0.0 }, &at);
            t += secs;
        }
        if self.awake() { s.say(t - long * 0.62, Voice::Victim, "goes"); }
        // ---- nobody stands on it any more: up it goes, and the poise walks home; rails and ribs are as they were, for the next
        let off = t - long * 0.40;
        for (b, d) in [("rail.l", Dof::RZ), ("rail.r", Dof::RZ)] { s.go(self.b(b), d, off + 0.4, 0.9, 0.0, Ease::Oil); }
        for g in ["gate.l", "gate.r"] { s.go(self.b(g), Dof::RY, t - 0.5, 0.8, 0.0, Ease::Oil); }
        let e = q.tips(s, off, 0.42, -STOP, Ease::Hit);
        s.sound(e, "arm.mill.set", Spot::on(q.new, [0.0; 3]), 0.8, 0.8);
        s.cue(e, What::Jolt(0.10));
        q.says(s, off, 0.7, 0.0, Ease::Snap);
        let home = s.go(q.poise, Dof::X, e + 0.2, 1.5, 0.0, Ease::Oil);
        s.hum(e + 0.2, 1.5, "arm.on.mill.screws", Spot::on(q.poise, [0.0; 3]), 0.4, 1.4);
        q.swings(s, home - 0.5, 0.0, 1.8, 2);
        let clip = Spot::at([-PX, 1.0, 1.5]);
        // ---- and then she turns to whoever is still there: hood, hands and the empty pan
        if j.at.length() > 0.1 && s.dice.chance(0.45 + 0.45 * j.cruel) {
            let (mut a, mut b) = (s.hand_at(self.rig.arm("stamp"), off + 0.9), s.hand_at(self.rig.arm("pen"), off + 0.9));
            self.bends(s, off + 0.5, Some(self.owner()));
            s.turns_to_you(&mut [&mut a, &mut b], j.at);
            s.home(&mut a, 0.8);
            s.home(&mut b, 0.8);
            self.bends(s, off + 2.6, None);
        } else { self.bends(s, off, None); }
        s.sound(t - 0.4, "arm.mill.clip", clip, 0.8, 1.0);
        s.deed(t, Deed::Pass(0));
        [e, t]
    }
    /// Carried from one place to another by the rollers, whatever they are. Whoever fights walks against it, and gets nowhere.
    fn rides(&self, s: &mut Score, t: f32, secs: f32, a: f32, b: f32, deg: f32, at: &dyn Fn(f32, f32, f32) -> Spot) {
        let (j, k) = (self.j, self.j.tall / 1.65);
        let turn = Quat::from_rotation_y(deg.to_radians());
        match self.what {
            Load::Feet => {
                let high = 0.766 * k;
                if j.fight > 0.5 && deg == 0.0 {
                    let n = (secs / 0.42).round().max(2.0) as i32;
                    let one = secs / n as f32;
                    s.fight(0, t, 0.3, j.fight);
                    for i in 0..n {
                        let (z, z2) = (a + (b - a) * i as f32 / n as f32, a + (b - a) * (i + 1) as f32 / n as f32);
                        s.seat(0, t + one * i as f32, one, at(z2, high - 0.035 * k - 0.02 * (i % 2) as f32, 0.0), Quat::from_rotation_x(-0.10), Ease::Line);
                        for (w, x) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)] {
                            if (i % 2 == 0) == (x < 0.0) {
                                s.pin(0, w, t + one * i as f32, one * 0.5, at((z + z2) * 0.5 - 0.08, 0.17 * k, x * k), 1.0, Ease::Soft);
                                s.pin(0, w, t + one * (i as f32 + 0.5), one * 0.35, at(z2 - 0.20 * k, 0.081 * k, x * k), 1.0, Ease::In);
                            } else { s.pin(0, w, t + one * i as f32, one, at(z2 + 0.12 * k, 0.081 * k, x * k), 1.0, Ease::Line); }
                        }
                    }
                    s.stands(0, t + secs - 0.01, 0.02, j.tall, at(b, 0.0, 0.0), deg, 0.02, Ease::Line);
                } else {
                    s.seat(0, t, secs, at(b, high - 0.012 * k, 0.0), turn, Ease::Line);
                    for (w, x) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)] { let d = turn * Vec3::new(x * k, 0.0, 0.0); s.pin(0, w, t, secs, at(b, 0.081 * k, d.x), 1.0, Ease::Line); }
                    s.fight(0, t, 0.4, 0.30 + 0.3 * j.fight);
                }
            }
            Load::Seat => { s.seat(0, t, secs, at(b + 0.18, 0.085 * k, 0.0), Quat::from_rotation_x(0.10), Ease::Line); }
            Load::Neck => { if a < 0.1 { s.go(self.b("collar"), Dof::Y, t - 0.3, 0.3, 0.0, Ease::Soft); } s.perch(0, t, secs, at(b, 0.03, 0.0), Quat::IDENTITY, Ease::Line); }
            Load::Block(h) => { s.seat(0, t, secs, at(b, h, 0.0), Quat::IDENTITY, Ease::Line); }
            Load::Bits(_) => { if let Some(g) = self.thing { s.lay(g, t, secs, at(b + 0.24, 0.055, 0.0), Quat::from_rotation_x(PI * 0.5), Ease::Line, [0.0; 3]); if b > 1.0 { s.deed(t + secs, Deed::Out(g, 0)); } } }
            Load::Crate => { s.go(self.b("crate"), Dof::Z, t, secs, b, Ease::Line); }
        }
    }
    /// They turn round on the pan, from one side to another; whoever has no legs is turned.
    fn turns(&self, s: &mut Score, t: f32, from: f32, to: f32) -> f32 {
        let at = |p: P3| Spot::on(self.q.old, p);
        if self.what == Load::Feet { return s.walks(0, t, self.j.tall, &[(at([0.0; 3]), from), (at([0.0; 3]), from + (to - from) * 0.55), (at([0.0; 3]), to)], 0.48); }
        let k = self.j.tall / 1.65;
        s.seat(0, t, 0.9, at([0.0, 0.085 * k, 0.18]), Quat::from_rotation_y(to.to_radians()) * Quat::from_rotation_x(0.10), Ease::Oil)
    }
    /// She has a word for whoever stands before her, and looks at them, or at the one on the pan.
    fn looks(&self, s: &mut Score, t: f32, at: Spot) {
        s.heeds(self.b("seat0"), t, 0.6, Some(at), 34.0, 5.0);
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let worn = s.dice.range(0.1, 0.5);
    let mut w = Work { rig, j, q: Scales::of(rig), m: Hands::new(j.cruel, worn, 1.15 - 0.40 * j.cruel), what: load(j), thing: None };
    for b in ["die", "slug", "crate", "pour"] { s.set(w.b(b), Dof::Size, -1.0); }
    for b in TAGS { s.mine(w.b(b)); }
    w.q.says(&mut s, 0.0, 0.01, 0.0, Ease::Line);
    s.set(w.q.needle, Dof::RZ, -132.0);
    for (i, f) in WHEELS.iter().enumerate() { let n = s.dice.below(FIGS); s.set(rig.bone(f), Dof::RX, shown(n)); let _ = i; }
    if j.option == 4 { return back(s, &w); }
    let owner = w.owner();
    w.looks(&mut s, 0.0, owner);
    let t = w.comes(&mut s);
    if j.option == 1 { return trade(s, &w, t); }
    s.say(t * 0.4, Voice::Head, "greets");
    if w.awake() && w.what == Load::Feet { s.say(t + 0.2, Voice::Victim, "repair"); }
    let end = match j.option {
        2 => {
            // ---- no papers: the hood looks away, the light goes down, nothing is weighed, and nobody has seen who it was
            s.lamp(0, t - 1.5, 1.0, 0.35);
            s.say(t + 0.3, Voice::Head, "leave");
            w.looks(&mut s, t, Spot::at([-0.9, 1.2, -0.8]));
            if w.awake() { s.sees(0, t + 0.3, Some(owner)); s.say(t + 1.4, Voice::Victim, "leave"); }
            let slow = j.cruel * s.dice.range(0.3, 1.8);
            let mut h = w.stamps(&mut s, t + 0.2 + slow, true);
            s.go(w.b("die"), Dof::Size, h.t, 0.3, -1.0, Ease::Line);
            s.home(&mut h, 1.0);
            s.lamp(0, h.t + 0.5, 2.0, 1.0);
            w.goes(&mut s, h.t - 0.6)[1]
        }
        3 => {
            // ---- kept: a K on it, and the number is not melted but hung on a nail
            let e = w.weighs(&mut s, t);
            let c = w.casts(&mut s, t + 1.2);
            let p = w.prints(&mut s, e.max(c) - 1.0, &[0, 1]);
            w.looks(&mut s, p - 0.5, owner);
            let p = w.signs(&mut s, p);
            s.say(p + 0.3, Voice::Head, "keep");
            let mut h = w.stamps(&mut s, p - 0.2, false);
            if w.awake() { s.say(h.t + 0.6, Voice::Victim, "kept"); }
            // the empty nail, the last of them; it swings there, over their head
            let (die, tag) = (w.b("die"), w.b(TAGS[4]));
            s.set(tag, Dof::Size, -1.0);
            let nail = Spot::At(Vec3::from(NAIL[4]) + Vec3::new(0.0, -0.075, -0.02));
            s.point(&h, Way::dir([0.0, 0.25, 1.0]), 0.6);
            s.over(&mut h, nail.off([0.0, 0.03, -0.22]), w.m.secsish(1.2), Ease::Soft, [0.0, 0.0, -0.25]);
            s.to(&mut h, nail, w.m.secsish(0.4), Ease::Stalk);
            s.go(tag, Dof::Size, h.t, 0.01, 0.0, Ease::Line);
            s.go(tag, Dof::Heat, h.t, 0.01, 0.35, Ease::Line);
            s.go(tag, Dof::Heat, h.t + 0.1, 5.0, 0.0, Ease::Out);
            s.go(die, Dof::Size, h.t, 0.01, -1.0, Ease::Line);
            s.sound(h.t, "arm.mill.latch", nail, 0.4, 1.5);
            let mut q = h.t;
            for i in 0..5 { q = s.go(tag, Dof::RX, q, 0.32, [22.0, -13.0, 8.0, -4.0, 0.0][i], Ease::Soft); }
            s.deed(h.t + 0.2, Deed::Serve(1));
            s.home(&mut h, 1.0);
            w.eyes(&mut s, h.t - 1.4, Some(nail));
            w.goes(&mut s, h.t + 0.3)[1]
        }
        _ => {
            // ---- given up: what they weigh, a number, three papers, a name under it; then the number on the nape, and money
            let e = w.weighs(&mut s, t);
            s.say(e - 0.4, Voice::Head, "kilos");
            let n = w.counts(&mut s, t + 0.6, w.m.secsish(2.6));
            let c = w.casts(&mut s, n - 0.3);
            w.counts(&mut s, c - 1.3, 1.6);
            let p = w.prints(&mut s, e.max(c - 0.9), &[0, 1, 2]);
            w.looks(&mut s, p - 0.3, owner);
            let p = w.signs(&mut s, p - 0.5);
            let side = Spot::at([-PX, 1.7, 0.0]);
            w.looks(&mut s, p + 0.5, side);
            let mut h = w.stamps(&mut s, p - 0.3, false);
            let hit = h.t;
            w.melts_it(&mut s, &mut h);
            w.looks(&mut s, hit + 0.4, owner);
            s.say(hit + 0.9, Voice::Head, "pays");
            let c = w.pays(&mut s, hit + 0.5, 0);
            let slow = j.cruel * s.dice.range(0.0, 1.5);
            w.goes(&mut s, c.max(h.t - 1.0) + 0.3 + slow)[1]
        }
    };
    s.end(end + 0.4);
    s.done()
}

/// The old one for the new: they stand face to face, on the two pans, and go up and down until it is settled which is worth more.
fn trade(mut s: Score, w: &Work, t: f32) -> Score {
    let (j, q, k) = (w.j, &w.q, w.j.tall / 1.65);
    let on = |x: f32, y: f32, z: f32| Spot::on(q.new, [x, y, z]);
    // ---- the new one comes up too: it looks where the old one looks, and has been told nothing
    let from = Spot::at([PX, 0.0, -2.0]);
    s.stands(1, 0.0, 0.0, j.tall, from, 180.0, 0.0, Ease::Line);
    s.fight(1, 0.0, 0.1, 0.12);
    s.sees(1, 0.0, Some(Spot::on(q.beam, [0.0; 3])));
    let step = s.dice.range(0.46, 0.60);
    // (for the new one she kneels: that pan comes down to its foot, and the old one is lifted off the floor)
    let low = BED - PX * STOP.to_radians().sin();
    let come = t - 0.6;
    let e = q.tips(&mut s, come, 0.9, -STOP, Ease::Oil);
    let t1 = s.walks(1, come - 0.2, j.tall, &[(from, 180.0), (Spot::at([PX, 0.0, -1.62]), 180.0), (Spot::at([PX, 0.0, -1.24]), 180.0), (Spot::at([PX, 0.0, -0.88]), 180.0), (Spot::at([PX, low, -0.44]), 180.0), (on(0.0, 0.0, -0.06), 180.0), (on(0.0, 0.0, 0.0), 90.0)], step);
    s.sound(e, "arm.mill.set", on(0.0, 0.0, 0.0), 0.8, 1.0);
    s.cue(e, What::Jolt(0.08));
    s.fight(0, e - 0.4, 0.2, 0.7);
    s.fight(0, e + 0.7, 0.6, 0.15 + 0.2 * j.fight);
    // ---- they are asked to look at one another
    s.say(t1 - 0.3, Voice::Head, "face");
    let a = w.turns(&mut s, t1 - 0.2, 0.0, -90.0);
    for r in [J::WristL, J::WristR] { if let Some(at) = s.pinned(0, r) { s.pin(0, r, t1 - 0.4, 0.2, at, 0.0, Ease::Out); } }
    s.sees(0, a - 0.5, Some(Spot::Of(1, J::Face, Vec3::ZERO)));
    s.sees(1, a - 0.8, Some(Spot::Of(0, J::Face, Vec3::ZERO)));
    let n = s.dice.int(4, 6);
    let d = s.dice.range(4.0, 5.4);
    let secs = w.m.secsish(3.0);
    let e = t1 - 0.4;
    s.go(q.poise, Dof::X, e + 0.6, secs, 0.18 + 0.7 * j.much, Ease::Notch(5));
    for i in 0..5 { s.sound(e + 0.6 + secs * (i as f32 + 0.45) / 5.0, "arm.mill.latch", Spot::on(q.poise, [0.0; 3]), 0.35, 0.94 + 0.03 * i as f32); }
    s.sound(e + 0.7, "arm.mill.poise", Spot::on(q.poise, [0.0; 3]), 0.5, 1.0);
    q.says(&mut s, e + 0.6, 2.4, 0.35 + 0.3 * j.much, Ease::Snap);
    let still = q.swings(&mut s, e + 0.5, 0.0, d, n);
    w.counts(&mut s, e + 0.8, w.m.secsish(2.8));
    if w.awake() { s.say(a + 0.8, Voice::Victim, "other"); }
    s.say(a + 3.0, Voice::Second, "new");
    s.shows(0, a + 0.4, 3.5, Feeling::Surprise, 0.5);
    s.say(still - 0.6, Voice::Head, "difference");
    // ---- the papers, and the pen
    let c = w.casts(&mut s, still - 3.4);
    let p = w.prints(&mut s, c.max(still) - 0.6, &[0, 1, 2]);
    let p = w.signs(&mut s, p - 0.3);
    s.sees(0, p + 0.3, Some(Spot::Of(1, J::Face, Vec3::ZERO)));
    // ---- a drawer: the apron. It is the same size; it always is
    let (drawer, apron) = (w.b("drawer"), w.b("apron"));
    let out = p + 0.2;
    s.go(drawer, Dof::X, out, 0.5, 0.36, Ease::Snap);
    s.rides(w.rig, apron, out, 0.5, Spot::at([0.32 + 0.36, 0.815, -0.33]), Quat::IDENTITY, Ease::Snap, [0.0; 3]);
    s.sound(out, "arm.mill.drawer", Spot::on(drawer, [0.0; 3]), 0.6, 1.0);
    s.say(out + 0.3, Voice::Head, "apron");
    // (the new one looks down, reaches for it with both hands, and holds it before itself)
    s.sees(1, out + 0.5, Some(Spot::on(apron, [0.0; 3])));
    let reach = out + 1.0;
    s.seat(1, reach - 0.4, 0.6, on(-0.30, 0.72 * k, -0.10), Quat::from_rotation_y(1.35) * Quat::from_rotation_x(-0.55), Ease::Soft);
    for (h, z) in [(J::WristL, 0.13f32), (J::WristR, -0.13)] { s.pin(1, h, reach - 0.3, 0.6, Spot::on(apron, [0.16, 0.02, z]), 0.94, Ease::Soft); }
    let lift = reach + 0.45;
    // (from here on it is held against the breast, wherever they go with it)
    s.rides(w.rig, apron, lift, 0.8, Spot::Of(1, J::Chest, Vec3::new(0.0, -0.16, -0.27) * k), Quat::from_rotation_x(-0.25), Ease::Soft, [0.0, 0.05, 0.0]);
    for (h, x) in [(J::WristL, -0.13f32), (J::WristR, 0.13)] { s.pin(1, h, lift, 0.8, Spot::Of(1, J::Chest, Vec3::new(x, -0.17, -0.21) * k), 0.94, Ease::Soft); }
    s.seat(1, lift + 0.1, 0.9, on(0.0, 0.766 * k, 0.0), Quat::from_rotation_y(PI * 0.5), Ease::Soft);
    s.go(drawer, Dof::X, lift + 0.7, 0.4, 0.0, Ease::Hit);
    s.sees(1, lift + 1.0, Some(Spot::Of(0, J::Face, Vec3::ZERO)));
    if w.awake() { s.say(lift + 1.0, Voice::Victim, "apron"); }
    s.cue(lift + 1.0, What::Dread(0.4));
    // ---- the number, and what is owed
    let turned = w.turns(&mut s, lift + 1.4 + 1.5 * j.cruel, -90.0, 0.0);
    let mut h = w.stamps(&mut s, turned - 1.6, false);
    let hit = h.t;
    s.shows(1, hit - 0.4, 2.0, Feeling::Surprise, 0.8);
    w.melts_it(&mut s, &mut h);
    s.say(hit + 0.9, Voice::Head, "pays");
    let paid = w.pays(&mut s, hit + 0.5, 0);
    // ---- the new one steps down and stands by them; the old one goes the other way
    let away = paid.max(h.t - 1.2) + 0.2;
    let [off, end] = w.goes(&mut s, away);
    // (and once more she kneels for it)
    let down = off - 0.1;
    s.sees(1, down - 0.3, Some(w.owner()));
    let z = |z: f32| Spot::at([PX, 0.0, z]);
    let e = s.walks(1, down, j.tall, &[(on(0.0, 0.0, 0.0), 90.0), (on(0.0, 0.0, -0.05), 20.0), (Spot::at([PX, low, -0.44]), 0.0), (z(-0.86), 0.0), (z(-1.24), 0.0), (z(-1.62), 0.0), (z(-2.0), 0.0)], step);
    // (one of them looks back)
    if s.dice.chance(0.5) { s.sees(1, e - 0.8, Some(Spot::Of(0, J::Face, Vec3::ZERO))); }
    let end = end.max(e) + 0.4;
    s.shown(apron, end - 0.05, 0.02, false);
    s.end(end);
    s.done()
}

/// Somebody has come back for theirs: the wheels run backwards, and the hand goes along the nails.
fn back(mut s: Score, w: &Work) -> Score {
    let (j, m) = (w.j, &w.m);
    let owner = w.owner();
    let somebody = j.has & 3 != 0 && j.kind == 0;
    let k = j.tall / 1.65;
    // (they have come up with the lift, and stand behind the wall where it is dark; from the desk one sees their shoes)
    let there = |z: f32| Spot::at([-PX, BED - 0.01, z]);
    if somebody {
        match w.what {
            Load::Feet => { s.stands(0, 0.0, 0.0, j.tall, there(MOUTH), 0.0, 0.0, Ease::Line); }
            Load::Neck => { s.perch(0, 0.0, 0.0, there(MOUTH).off([0.0, 0.03, 0.0]), Quat::IDENTITY, Ease::Line); }
            Load::Block(h) => { s.block(0, h); s.seat(0, 0.0, 0.0, there(MOUTH).off([0.0, h, 0.0]), Quat::IDENTITY, Ease::Line); }
            _ => { s.seat(0, 0.0, 0.0, there(MOUTH).off([0.0, 0.085 * k, 0.0]), Quat::from_rotation_x(0.10), Ease::Line); }
        }
        s.fight(0, 0.0, 0.1, 0.14);
        s.sees(0, 0.0, Some(Spot::at([-PX, 0.6, -1.0])));
    }
    w.looks(&mut s, 0.0, owner);
    s.say(0.3, Voice::Head, "back");
    let paper = Spot::at([0.0, 0.96, -1.0]);
    // ---- their slip is drawn in and read: the wheels go back to it
    s.set(w.b("slip.w"), Dof::Z, -0.42);
    s.go(w.b("slip.w"), Dof::Z, 1.2, 0.8, 0.0, Ease::Oil);
    s.sound(1.2, "arm.mill.leaf", paper, 0.5, 0.9);
    let t = w.counts(&mut s, 2.0, m.secsish(2.6));
    let mut h = s.hand_at(w.rig.arm("stamp"), t - 1.6);
    s.say(t, Voice::Head, "seeks");
    // ---- along the nails, one after another: lifted, read by the light, let fall again
    let theirs = s.dice.below(TAGS.len());
    let mut order: Vec<usize> = (0..TAGS.len()).filter(|i| *i != theirs).collect();
    s.dice.shuffle(&mut order);
    let tries = s.dice.int(1, if somebody { 2 } else { 3 }) as usize;
    let at = |i: usize| Spot::At(Vec3::from(NAIL[i]) + Vec3::new(0.0, -0.075, -0.02));
    s.point(&h, Way::dir([0.0, 0.25, 1.0]), 0.7);
    if j.kind == 1 { s.set(w.b(TAGS[theirs]), Dof::Size, -1.0); }
    for i in order.into_iter().take(tries) {
        let b = w.b(TAGS[i]);
        s.to(&mut h, at(i).off([0.0, 0.0, -0.16]), m.secsish(0.7), Ease::Soft);
        s.to(&mut h, at(i).off([0.0, -0.03, -0.02]), m.secsish(0.25), Ease::Stalk);
        s.sound(h.t, "arm.mill.tap", at(i), 0.3, 1.5);
        let look = 0.35 + s.dice.range(0.1, 0.5) + 0.4 * j.cruel;
        s.go(b, Dof::RX, h.t, 0.25, 38.0, Ease::Soft);
        s.to(&mut h, at(i).off([0.0, 0.02, -0.09]), 0.25, Ease::Soft);
        s.wait(&mut h, look);
        let mut q = h.t;
        for v in [-20.0, 12.0, -6.0, 0.0] { q = s.go(b, Dof::RX, q, 0.3, v, Ease::Soft); }
        s.sound(h.t + 0.3, "arm.mill.latch", at(i), 0.25, 1.7);
        s.to(&mut h, at(i).off([0.0, 0.0, -0.16]), 0.2, Ease::Out);
    }
    s.to(&mut h, at(theirs).off([0.0, 0.0, -0.18]), m.secsish(0.7), Ease::Soft);
    let mouth = Spot::at([-1.30, 0.46, 0.92]);
    if j.kind == 1 {
        // ---- a nail with nothing on it. It is touched, twice, and the hood goes down; then it is shown where such things go
        for _ in 0..2 { s.to(&mut h, at(theirs).off([0.0, 0.07, -0.01]), 0.16, Ease::Hit); s.sound(h.t, "arm.mill.tap", at(theirs), 0.35, 1.9); s.to(&mut h, at(theirs).off([0.0, 0.06, -0.09]), 0.25, Ease::Soft); }
        s.wait(&mut h, 0.5 + j.cruel);
        s.go(w.b("hood"), Dof::RX, h.t, 1.4, -16.0, Ease::Soft);
        s.go(w.b("hood"), Dof::RX, h.t + 5.0, 1.6, 0.0, Ease::Soft);
        s.lamp(0, h.t, 1.2, 0.45);
        s.lamp(0, h.t + 5.0, 1.5, 1.0);
        s.say(h.t + 0.4, Voice::Head, "gone");
        s.cue(h.t + 0.4, What::Dread(0.6));
        let pot = Spot::on(w.b("pot"), [0.0, 0.0, 0.13]);
        s.point(&h, Way::To(pot), 0.7);
        s.over(&mut h, pot.off([-0.05, 0.42, 0.0]), m.secsish(1.3), Ease::Oil, [-0.1, 0.0, -0.2]);
        s.fx(h.t, 1.2, Fx::Embers, pot, [0.0, 1.0, 0.0], 0.8);
        s.wait(&mut h, 1.4);
        s.home(&mut h, 1.2);
        s.deed(h.t - 0.4, Deed::Serve(2));
        s.sound(h.t - 0.4, "arm.mill.clip", mouth, 0.6, 1.0);
        s.end(h.t + 0.3);
        return s.done();
    }
    // ---- there it is: off its nail, to the light; then to the mouth in the wall, and three knocks on the iron
    let tag = w.b(TAGS[theirs]);
    let die = w.b("die");
    s.to(&mut h, at(theirs), m.secsish(0.35), Ease::Stalk);
    s.sound(h.t, "arm.mill.clamp", at(theirs), 0.4, 1.4);
    s.go(tag, Dof::Size, h.t, 0.01, -1.0, Ease::Line);
    s.go(die, Dof::Size, h.t, 0.01, 0.0, Ease::Line);
    s.wait(&mut h, 0.2);
    s.point(&h, Way::To(owner), 0.6);
    s.over(&mut h, Spot::at([-0.95, 1.75, -0.75]), m.secsish(1.0), Ease::Soft, [-0.15, 0.0, -0.1]);
    s.say(h.t, Voice::Head, "found");
    s.roll(&h, 180.0, 0.7, Ease::Soft);
    s.wait(&mut h, 1.2 + 0.8 * j.cruel);
    s.roll(&h, 0.0, 0.5, Ease::Soft);
    s.point(&h, Way::DOWN, 0.6);
    s.over(&mut h, mouth.off([0.0, 0.40, 0.0]), m.secsish(1.2), Ease::Soft, [-0.35, 0.3, -0.1]);
    for i in 0..3 {
        s.to(&mut h, mouth.off([0.0, -0.10, 0.0]), 0.13, Ease::Hit);
        s.sound(h.t, "arm.mill.step", mouth, 0.9, 0.8);
        s.cue(h.t, What::Jolt(0.06));
        s.to(&mut h, mouth.off([0.0, 0.10, 0.0]), 0.24 + if i == 1 { 0.25 } else { 0.0 }, Ease::Out);
    }
    let knock = h.t;
    s.say(knock + 0.6, Voice::Head, "calls");
    s.sound(knock + 0.2, "arm.mill.bell", mouth, 0.8, 1.0);
    // ---- the ribs open, the rollers turn the other way; everybody looks at the hole in the wall
    for (g, d) in [("gate.l", -112.0f32), ("gate.r", 112.0)] { s.go(w.b(g), Dof::RY, knock + 0.8, 0.9, d, Ease::Oil); }
    for r in OUTS.iter().chain(ROLLS.iter()) { let r = w.b(r); s.spin(r, Vec3::X, knock + 1.2, 0.5, -1.1); s.spin(r, Vec3::X, knock + 6.0, 0.6, 0.0); }
    s.hum(knock + 1.2, 5.2, "arm.on.mill.rollers", mouth, 0.5, 1.0);
    w.looks(&mut s, knock + 1.0, Spot::at([-PX, 1.4, 1.6]));
    s.heeds(w.b("hood"), knock + 1.0, 1.2, Some(Spot::at([-PX, 1.6, 0.6])), 60.0, 20.0);
    s.fx(knock + 1.6, 3.0, Fx::Steam, Spot::at([-PX, 0.35, 1.5]), [0.0, 0.4, -1.0], 0.7);
    s.wait(&mut h, 0.4);
    // (the number is laid on the desk: whoever has it has them)
    s.over(&mut h, Spot::at([-0.42, 1.24, -0.62]), m.secsish(1.2), Ease::Soft, [-0.1, 0.5, 0.0]);
    s.to(&mut h, Spot::at([-0.42, 1.06, -0.62]), 0.35, Ease::Oil);
    s.sound(h.t, "arm.mill.tap", Spot::at([-0.42, 1.03, -0.62]), 0.5, 0.9);
    if somebody { return comes_out(s, w, h, knock + 1.2); }
    s.say(knock + 4.4, Voice::Head, "one");
    s.wait(&mut h, 0.6);
    s.go(die, Dof::Size, h.t + 0.3, 0.01, -1.0, Ease::Line);
    s.home(&mut h, 1.2);
    let t = (knock + 6.4).max(h.t);
    s.deed(t - 0.6, Deed::Serve(2));
    s.sound(t - 0.4, "arm.mill.clip", mouth, 0.7, 1.0);
    for g in ["gate.l", "gate.r"] { s.go(w.b(g), Dof::RY, t, 1.0, 0.0, Ease::Oil); }
    s.heeds(w.b("hood"), t, 1.0, None, 60.0, 20.0);
    s.end(t + 1.2);
    s.done()
}

/// Out of the dark, on the rollers, with their face to the light. They are weighed once more, and there is less of them than it says on the slip.
fn comes_out(mut s: Score, w: &Work, mut h: Hand, t: f32) -> Score {
    let (j, q, m) = (w.j, &w.q, &w.m);
    let k = j.tall / 1.65;
    let owner = w.owner();
    let there = |z: f32| Spot::at([-PX, BED - 0.01, z]);
    let secs = m.secsish(s.dice.range(3.4, 4.4)) + j.cruel;
    s.sees(0, t + 0.3, Some(owner));
    match w.what {
        Load::Feet => {
            s.seat(0, t, secs, there(0.0).off([0.0, 0.752 * k, 0.0]), Quat::IDENTITY, Ease::Oil);
            for (f, x) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)] { s.pin(0, f, t, secs, there(0.0).off([x * k, 0.081 * k, 0.0]), 1.0, Ease::Oil); }
        }
        Load::Neck => { s.perch(0, t, secs, there(0.0).off([0.0, 0.03, 0.0]), Quat::IDENTITY, Ease::Oil); }
        Load::Block(b) => { s.seat(0, t, secs, there(0.0).off([0.0, b, 0.0]), Quat::IDENTITY, Ease::Oil); }
        _ => { s.seat(0, t, secs, there(0.18).off([0.0, 0.085 * k, 0.0]), Quat::from_rotation_x(0.10), Ease::Oil); }
    }
    s.fight(0, t, 0.5, 0.30);
    s.shows(0, t + secs * 0.5, 4.0, Feeling::Surprise, 0.8);
    let t = t + secs;
    for r in OUTS.iter().chain(ROLLS.iter()) { s.spin(w.b(r), Vec3::X, t - 0.2, 0.3, 0.0); }
    for g in ["gate.l", "gate.r"] { s.go(w.b(g), Dof::RY, t + 0.1, 0.9, 0.0, Ease::Oil); }
    w.looks(&mut s, t - 0.6, Spot::limb(J::Neck, [0.0, 0.2, 0.0]));
    s.say(t - 0.3, Voice::Head, "one");
    s.deed(t + 0.6, Deed::Ask);
    if w.awake() { s.say(t + 0.9, Voice::Victim, "fetched"); }
    // ---- on the pan: it gives, as it gave the first time
    let on = |p: P3| Spot::on(q.old, p);
    if w.what == Load::Feet { s.stands(0, t, 0.1, j.tall, on([0.0; 3]), 0.0, 0.0, Ease::Line); }
    if w.what == Load::Seat { s.seat(0, t, 0.1, on([0.0, 0.085 * k, 0.18]), Quat::from_rotation_x(0.10), Ease::Line); }
    if w.what == Load::Neck { s.perch(0, t, 0.1, on([0.0, 0.03, 0.0]), Quat::IDENTITY, Ease::Line); }
    if let Load::Block(b) = w.what { s.seat(0, t, 0.1, on([0.0, b, 0.0]), Quat::IDENTITY, Ease::Line); }
    let e = q.tips(&mut s, t + 0.25, 0.4, STOP, Ease::Hit);
    s.sound(e, "arm.mill.set", on([0.0; 3]), 0.8, 0.9);
    s.cue(e, What::Jolt(0.08));
    s.fight(0, e - 0.2, 0.2, 0.6);
    s.fight(0, e + 0.6, 0.6, 0.15);
    if matches!(w.what, Load::Feet) && k < 1.24 { for (r, b, x) in [(J::WristL, "rail.l", 1.0f32), (J::WristR, "rail.r", -1.0)] { s.pin(0, r, e + 0.2, 0.6, Spot::on(w.b(b), [x * 0.05, 0.955, -0.06]), 0.96, Ease::Soft); } }
    // (the number is laid on the desk: whoever has it has them)
    h.t = h.t.max(t - 2.4);
    s.over(&mut h, Spot::at([-0.42, 1.24, -0.62]), m.secsish(1.0), Ease::Soft, [-0.1, 0.5, 0.0]);
    s.to(&mut h, Spot::at([-0.42, 1.06, -0.62]), 0.35, Ease::Oil);
    s.sound(h.t, "arm.mill.tap", Spot::at([-0.42, 1.03, -0.62]), 0.5, 0.9);
    let share = (0.12 + 0.62 * j.much).clamp(0.1, 0.8);
    let far = 0.25 + 1.05 * share;
    let secs = m.secsish(2.2);
    s.hum(e + 0.4, secs, "arm.on.mill.screws", Spot::on(q.poise, [0.0; 3]), 0.45, 1.0);
    s.sound(e + 0.5, "arm.mill.poise", Spot::on(q.poise, [0.0; 3]), 0.5, 1.0);
    s.go(q.poise, Dof::X, e + 0.4, secs, far, Ease::Notch(6));
    // (as far as it says on the slip: too far. A finger's breadth back)
    let less = s.dice.range(0.05, 0.13);
    q.says(&mut s, e + 0.4 + secs * 0.4, secs * 0.7, share, Ease::Snap);
    let d = e + 0.4 + secs;
    q.tips(&mut s, d - 0.4, 0.5, -2.4, Ease::Soft);
    s.go(q.poise, Dof::X, d + 0.7, 0.6, far - less * 1.6, Ease::Notch(2));
    s.sound(d + 0.9, "arm.mill.latch", Spot::on(q.poise, [0.0; 3]), 0.4, 0.8);
    s.sound(d + 1.2, "arm.mill.latch", Spot::on(q.poise, [0.0; 3]), 0.4, 0.75);
    q.says(&mut s, d + 0.8, 0.7, share - less, Ease::Snap);
    let still = q.swings(&mut s, d + 0.9, 0.0, 1.8, 3);
    w.counts(&mut s, d + 0.8, 1.4);
    w.looks(&mut s, d + 0.9, owner);
    s.say(d + 1.6, Voice::Head, "less");
    s.wait(&mut h, 0.4);
    s.go(w.b("die"), Dof::Size, h.t + 0.3, 0.01, -1.0, Ease::Line);
    s.home(&mut h, 1.2);
    // ---- the rails fold down for them too; and they go down the slope they came up by, if they can
    let t = still.max(h.t - 0.8);
    s.deed(t, Deed::Serve(2));
    for (b, r, a) in [("rail.l", J::WristL, 104.0f32), ("rail.r", J::WristR, -104.0)] {
        if let Some(at) = s.pinned(0, r) { s.pin(0, r, t + 0.1, 0.2, at, 0.0, Ease::Out); }
        s.go(w.b(b), Dof::RZ, t, 0.9, a, Ease::Soft);
        s.sound(t + 0.05, "arm.mill.unlatch", Spot::on(w.b(b), [0.0; 3]), 0.5, 1.0);
    }
    let end = if w.what == Load::Feet {
        let ramp = |z: f32| Spot::at([-PX, ((z + 1.62) / 0.88).clamp(0.0, 1.0) * 0.30, z]);
        // (some do not move until they are asked)
        let wait = s.dice.range(0.3, 1.1);
        let e = s.walks(0, t + 0.7 + wait, j.tall, &[(on([0.0; 3]), 0.0), (on([0.0, 0.0, -0.40]), 0.0), (ramp(-0.80), 0.0), (ramp(-1.14), 0.0), (ramp(-1.50), 0.0), (ramp(-1.86), 0.0), (ramp(-2.2), 0.0)], 0.62);
        q.tips(&mut s, e - 2.6, 0.5, -STOP, Ease::Hit);
        s.sound(e - 2.1, "arm.mill.set", Spot::on(q.new, [0.0; 3]), 0.7, 0.8);
        e
    } else { t + 1.6 };
    for b in ["rail.l", "rail.r"] { s.go(w.b(b), Dof::RZ, end - 0.6, 0.9, 0.0, Ease::Oil); }
    s.go(q.poise, Dof::X, end - 1.6, 1.4, 0.0, Ease::Oil);
    q.says(&mut s, end - 1.6, 0.9, 0.0, Ease::Snap);
    q.swings(&mut s, end - 0.7, 0.0, 1.4, 2);
    s.heeds(w.b("hood"), end - 1.0, 1.0, None, 60.0, 20.0);
    s.sound(end - 0.4, "arm.mill.clip", on([0.0, 0.9, -0.6]), 0.7, 1.0);
    s.deed(end, Deed::Pass(1));
    s.end(end + 0.9);
    s.done()
}

/// What is said at the scales. The cashier has said all of it ten thousand times, and means every word.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "greets", temper: Temper::Any, text: "Good evening. On the left, please. Do hold on to the rail." },
    Line { who: Voice::Head, about: "greets", temper: Temper::Exact, text: "One at a time. Up the slope, face to the front, and stand still for me." },
    Line { who: Voice::Head, about: "greets", temper: Temper::Fond, text: "Oh, you've brought them in yourselves. People don't always. Up you go, dear." },
    Line { who: Voice::Head, about: "greets", temper: Temper::Sour, text: "Left-hand pan. It gives a little. It gives with everybody." },
    Line { who: Voice::Head, about: "kilos", temper: Temper::Any, text: "Thank you. That is all of it, I think. Clothes are not deducted." },
    Line { who: Voice::Head, about: "kilos", temper: Temper::Exact, text: "Forty-one, six hundred. We pay by the hundred grammes. We round down." },
    Line { who: Voice::Head, about: "kilos", temper: Temper::Soft, text: "I'll say the figure quietly, if you don't mind. {name} can hear me." },
    Line { who: Voice::Head, about: "sign", temper: Temper::Any, text: "Sign here, please. And here is only so that you have read it." },
    Line { who: Voice::Head, about: "sign", temper: Temper::Exact, text: "Your name, and today's date. Theirs is not needed any more." },
    Line { who: Voice::Head, about: "sign", temper: Temper::Fond, text: "Take your time. Nobody has ever been hurried at this desk." },
    Line { who: Voice::Head, about: "allow", temper: Temper::Any, text: "Allow me. Looking away is as good as a signature; it says so on the back." },
    Line { who: Voice::Head, about: "warm", temper: Temper::Any, text: "This will be warm for a moment, {name}. Chin down. That's it." },
    Line { who: Voice::Head, about: "warm", temper: Temper::Soft, text: "I am going to touch your neck now. I always say so. I think one should." },
    Line { who: Voice::Head, about: "show", temper: Temper::Any, text: "That is you, look. From now on, if somebody calls, it will be that they call." },
    Line { who: Voice::Head, about: "show", temper: Temper::Fond, text: "You may read it, if you like. It is backwards now. It won't be on you." },
    Line { who: Voice::Head, about: "pays", temper: Temper::Any, text: "And that is yours. Do count it. We do not take them back for a mistake in the change." },
    Line { who: Voice::Head, about: "pays", temper: Temper::Sour, text: "Eleven forty. The tram stops across the road." },
    Line { who: Voice::Head, about: "turn", temper: Temper::Any, text: "Would you turn round for me, {name}? It is easier if you look where you are going." },
    Line { who: Voice::Head, about: "next", temper: Temper::Any, text: "Let go of the rail, please. Thank you. Next." },
    Line { who: Voice::Head, about: "next", temper: Temper::Exact, text: "You needn't walk. It walks for you." },
    Line { who: Voice::Head, about: "leave", temper: Temper::Any, text: "I have not seen you, and you have not seen me. Mind the step on the way out." },
    Line { who: Voice::Head, about: "leave", temper: Temper::Soft, text: "No name? No. Then I'll just put down that it was raining." },
    Line { who: Voice::Head, about: "keep", temper: Temper::Any, text: "A fortnight, at sixty a day. After that the letter comes off, and then it is nobody's." },
    Line { who: Voice::Head, about: "keep", temper: Temper::Fond, text: "There, on its own nail. I look at them every evening, before the lamps go down." },
    Line { who: Voice::Head, about: "face", temper: Temper::Any, text: "Would you look at one another, please? It weighs truer when they look at one another." },
    Line { who: Voice::Head, about: "difference", temper: Temper::Any, text: "The difference is nine hundred and twelve grammes. You would be surprised what it is, usually. It's the hands." },
    Line { who: Voice::Head, about: "difference", temper: Temper::Exact, text: "The new one is lighter. They are all lighter. It is what has not happened to them yet." },
    Line { who: Voice::Head, about: "apron", temper: Temper::Any, text: "And your apron, my dear. It has been washed." },
    Line { who: Voice::Head, about: "back", temper: Temper::Any, text: "Good evening. You have your slip? Good. I have only the one hand, so bear with me." },
    Line { who: Voice::Head, about: "seeks", temper: Temper::Any, text: "They are not in order. They are in the order in which people were sorry." },
    Line { who: Voice::Head, about: "found", temper: Temper::Any, text: "There. Is that your number? Then I'll have them called." },
    Line { who: Voice::Head, about: "calls", temper: Temper::Any, text: "It may be a minute. They have to be let down first, and find their feet." },
    Line { who: Voice::Head, about: "one", temper: Temper::Any, text: "Is this the one? Do look properly. People have gone home with the wrong one, and been very happy." },
    Line { who: Voice::Head, about: "less", temper: Temper::Any, text: "Nine hundred grammes under the slip. They do lose a little. We do not charge for that." },
    Line { who: Voice::Head, about: "less", temper: Temper::Exact, text: "It does not agree. It never agrees. I shall write that they were not hungry." },
    Line { who: Voice::Victim, about: "fetched", temper: Temper::Any, text: "You came. I counted. It's eleven days, I can tell you every one of them." },
    Line { who: Voice::Victim, about: "fetched", temper: Temper::Numb, text: "Hello. I don't think I can carry anything yet. Is that all right?" },
    Line { who: Voice::Victim, about: "fetched", temper: Temper::Fights, text: "Don't touch me. Not yet. Walk in front, where I can see you." },
    Line { who: Voice::Head, about: "gone", temper: Temper::Any, text: "It was a fortnight yesterday. I am so sorry. I can give you the weight." },
    Line { who: Voice::Head, about: "gone", temper: Temper::Soft, text: "I kept it up a day longer than I may. I did think you would come." },
    Line { who: Voice::Watcher, about: "owner", temper: Temper::Any, text: "It's only for a few days, {name}. They'll have a look at you." },
    Line { who: Voice::Watcher, about: "owner", temper: Temper::Sour, text: "Where do I sign? I'm on a double line out there." },
    Line { who: Voice::Watcher, about: "owner", temper: Temper::Soft, text: "Don't look at me like that. Please. I said don't." },
    Line { who: Voice::Watcher, about: "owner", temper: Temper::Fond, text: "She likes a lamp on at night. Is there somewhere I can write that down?" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "Is this the place for the hand? It is only the left hand." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Talks, text: "What a height it is. Is it always so quiet in here, before the holidays?" },
    Line { who: Voice::Victim, about: "repair", temper: Temper::Any, text: "I'll stand quite still. The sooner it's looked at, the sooner we're home." },
    Line { who: Voice::Victim, about: "repair", temper: Temper::Proud, text: "I have never needed a repair before. You may put that down." },
    Line { who: Voice::Victim, about: "repair", temper: Temper::Fights, text: "Why are there rollers? What does a repair want with rollers?" },
    Line { who: Voice::Victim, about: "pen", temper: Temper::Any, text: "What does it say? You usually ask me to read things for you." },
    Line { who: Voice::Victim, about: "pen", temper: Temper::Pleads, text: "Don't sign it yet. Just until I've understood it. Please." },
    Line { who: Voice::Victim, about: "pen", temper: Temper::Bargains, text: "I can do without the hand. Tell them I can do without the hand." },
    Line { who: Voice::Victim, about: "stamp", temper: Temper::Any, text: "That's not a repair. You don't put a number on a repair." },
    Line { who: Voice::Victim, about: "stamp", temper: Temper::Numb, text: "Oh. I see. Yes. I see." },
    Line { who: Voice::Victim, about: "stamp", temper: Temper::Fights, text: "Get it off. Get it off my neck. Look at me! What did you sign?" },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Any, text: "The soup is in the blue pan. You have to stir it. You have to stir it or it catches." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Pleads, text: "Wait, please, the floor is moving. Would you ask them to stop it? You're nearer." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Proud, text: "I should like to be told goodbye. It is usual." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Warns, text: "You, at the door! Take her home again. Don't let her stand on the left one." },
    Line { who: Voice::Victim, about: "stops", temper: Temper::Any, text: "There. It's stopped. You see? It was a mistake. I knew it was." },
    Line { who: Voice::Victim, about: "leave", temper: Temper::Any, text: "They've left the door open. They'll be back for the umbrella, at least." },
    Line { who: Voice::Victim, about: "kept", temper: Temper::Any, text: "A fortnight. That's fourteen. I'll count them. I'm good at that." },
    Line { who: Voice::Victim, about: "other", temper: Temper::Any, text: "She has my hair. Who is she? Why has she got my hair?" },
    Line { who: Voice::Victim, about: "other", temper: Temper::Proud, text: "Good evening. The second stair is loose. You'll want to know that." },
    Line { who: Voice::Victim, about: "apron", temper: Temper::Any, text: "The strings go twice round. If you only go once it slips when you lift him." },
    Line { who: Voice::Victim, about: "apron", temper: Temper::Fights, text: "That's mine. There's a burn on the hem, I did that. That is mine!" },
    Line { who: Voice::Second, about: "new", temper: Temper::Any, text: "Hello. I'm so pleased to meet you. Are you going on holiday?" },
    Line { who: Voice::Second, about: "new", temper: Temper::Fond, text: "Is there anything I should know about them? They only gave me a page." },
];
