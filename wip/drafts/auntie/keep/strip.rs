//! Lost property. Coats hang in the dark on a wheel of bone, buttoned up over nobody, and go on one place at a time; behind them a wall of pigeon-holes with other people's things;
//! over a small round stage under the only honest lamp on the floor something like a crab climbs up and down a spine. It has the hands of a valet. Whoever stands there is helped
//! out of everything they have on or with them, piece by piece, most politely, and what was theirs goes up into the light on a wire, very fast; or it is hung on an empty hanger in the
//! order in which it was worn, and moves off beside them at their own height. (-7; runs it: staff, who call the list aloud)
//!
//! `out.0`: the rail. `out.1`: the wire, up to the Store. `Job.many`: what they have, a bit each, in the order of [`THINGS`]; 0: the dice say. They are let down until they stand.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::phrases::Hands;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "strip",
    name: "lost property",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.6],
    options: &[
        Choice { id: "list", name: "By the list", about: "Hat, bag, papers, coat, apron. Each thing is held up, named and weighed.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sack", name: "All in one", about: "Shears up the back seams, and into the sack.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "search", name: "Search", about: "Hands opened finger by finger, hems felt, seams tapped.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "keep", name: "One thing", about: "They may keep one thing, and have to say which.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "return", name: "Give back", about: "The sheet is shown, and the sack comes down.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 8.0, 3.0, 9.4],
};
pub const LINES: &[Line] = &[];

/// The stage they stand on; where the crab hangs when it has nothing to do; the wheel with the coats, how far out they hang and how high; and the end of the wire.
const STAGE: P3 = [0.0, 0.36, -0.75];
const CRAB: P3 = [0.0, 2.80, 1.02];
const WHEEL: P3 = [2.04, 0.0, 1.18];
const OUT: f32 = 1.04;
const HOOK: f32 = 2.04;
const PLACES: usize = 10;
/// The place on the wheel where an empty hanger stands ready, as degrees round it.
const FIRST: f32 = 47.0;
const TILL: P3 = [-2.02, 1.02, 0.44];
const WIRE: [P3; 2] = [[-2.30, 1.30, 0.62], [-2.12, 5.62, 1.72]];
/// What somebody may have with them, in the order in which it is taken; and up to which share of it all has gone with each ([`Deed::Strip`]).
pub const THINGS: [&str; 7] = ["bag", "paper", "hat", "coat", "apron", "shoes", "specs"];
const SHARE: [f32; 7] = [0.15, 0.30, 0.45, 0.60, 0.75, 0.90, 1.0];
const BAG: usize = 0;
const PAPER: usize = 1;
const HAT: usize = 2;
const COAT: usize = 3;
const APRON: usize = 4;
const SHOES: usize = 5;
const SPECS: usize = 6;
/// Parts that are only there when they are wanted.
const ITEM: [&str; 7] = ["it.bag", "it.paper", "it.hat", "it.coat", "it.apron", "it.shoes", "it.specs"];
const MORE: [&str; 6] = ["it.fold", "it.key", "it.sack", "it.half.l", "it.half.r", "it.tag"];
const COIN: [&str; 4] = ["coin0", "coin1", "coin2", "coin3"];
const HANG: [&str; PLACES] = ["hang0", "hang1", "hang2", "hang3", "hang4", "hang5", "hang6", "hang7", "hang8", "hang9"];
const BASKET: [&str; 2] = ["basket0", "basket1"];
const PALP: [&str; 4] = ["palp0", "palp1", "palp2", "palp3"];
const STALK: [&str; 2] = ["stalk.l", "stalk.r"];

// ------------------------------------------------------------------------------------------------ how it is made

/// Cloth: it drinks the light.
const fn cloth(r: Ramp) -> Stuff {
    Stuff::new(r, Weave::Cast).run(0.0).polish(0.03).edge(0.35).grain(0.55)
}
const CHARCOAL: Ramp = [0x131316, 0x1E1E22, 0x2B2B30, 0x3A3A40, 0x4B4B51, 0x626268];
const NAVY: Ramp = [0x0E121C, 0x171E2E, 0x222C42, 0x303D58, 0x425070, 0x5A698A];
const WINE: Ramp = [0x1C0C0E, 0x2E1416, 0x441E20, 0x5C2B2C, 0x763C3B, 0x925250];
const MOSS: Ramp = [0x12160F, 0x1E2419, 0x2C3525, 0x3D4833, 0x505D44, 0x69775A];
const CAMEL: Ramp = [0x2A1F13, 0x40301E, 0x5A452D, 0x755B3D, 0x907352, 0xAC8E6A];
const LINEN: Ramp = [0x4A4640, 0x6C675E, 0x8E887D, 0xAEA89B, 0xC8C2B5, 0xDEDACE];
const FELT: Ramp = [0x14100D, 0x211B16, 0x312821, 0x43382E, 0x584A3E, 0x716152];

/// A coat over nobody, hanging from the back of its collar, its front to -z. `n` changes how it is cut.
fn coat(k: &mut Bench, m: Stuff, n: usize) {
    let long = [1.02f32, 0.86, 1.10][n % 3];
    let (w, b) = ([0.46f32, 0.44, 0.50][n % 3], [0.0f32, 0.03, 0.05][n % 3]);
    k.loft(&[([0.0, 0.00, 0.015], [0.17, 0.15], 2.2), ([0.0, -0.075, 0.010], [w * 0.84, 0.17], 2.6), ([0.0, -0.17, 0.0], [w, 0.215], 2.9), ([0.0, -0.40, 0.0], [w * 0.90, 0.235], 2.8), ([0.0, -0.58, 0.0], [w * 0.80, 0.225], 2.7), ([0.0, -long, 0.0], [w * 1.12 + b, 0.33 + b], 2.6)], [0.0, 1.0, 0.0], 10, m);
    // (it is dark in there, where a neck would come out)
    k.lathe([0.0, 0.004, 0.015], [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.066, 0.004]], 8, S::OIL);
    k.both(|k| {
        k.gut(&[(Vec3::new(w * 0.40, -0.13, 0.0), 0.064), (Vec3::new(w * 0.53, -0.26, 0.004), 0.061), (Vec3::new(w * 0.57, -0.46, -0.008), 0.052), (Vec3::new(w * 0.58, -0.68, -0.050), 0.046)], 6, m);
        // the collar, turned down; and the lapels
        k.gut(&[(Vec3::new(0.0, 0.028, 0.088), 0.026), (Vec3::new(0.070, 0.022, 0.050), 0.024), (Vec3::new(0.088, -0.022, -0.036), 0.021), (Vec3::new(0.030, -0.125, -0.112), 0.010)], 5, m);
    });
    k.beam([0.012, -0.12, -0.116], [0.030, -long + 0.02, -0.170 - b * 0.5], 0.012, 0.010, S::OIL);
    for i in 0..4 { let y = -0.20 - 0.115 * i as f32; k.lathe([-0.030, y, -0.114 - 0.010 * (i as f32 - 1.5).abs() * 0.0], [0.0, 0.0, -1.0], &[[0.014, -0.012], [0.014, 0.006]], 5, if n == 2 { S::BRASS } else { S::BONE }); }
}
/// The piece of bone that a coat hangs on.
fn wishbone(k: &mut Bench, bone: Stuff, i: usize) {
    k.gut(&[(Vec3::new(0.0, 0.05, 0.0), 0.008), (Vec3::new(0.030, 0.015, 0.0), 0.009), (Vec3::new(0.022, -0.035, 0.0), 0.010), (Vec3::new(0.0, -0.075, 0.0), 0.014)], 5, S::STEEL);
    k.gut(&[(Vec3::new(-0.215, -0.170, 0.0), 0.010), (Vec3::new(-0.12, -0.115, 0.004), 0.020), (Vec3::new(0.0, -0.080, 0.008), 0.026), (Vec3::new(0.12, -0.115, 0.004), 0.020), (Vec3::new(0.215, -0.170, 0.0), 0.010)], 6, bone);
    // the number it goes by, on a string
    k.tube([0.05, -0.10, 0.0], [0.05, -0.165, -0.13], 0.004, 4, S::IRON);
    k.cube_r([0.05, -0.200, -0.135], [0.10, 0.075, 0.010], [-8.0, 0.0, 3.0 * (i % 3) as f32], S::BRASS);
}
/// What lies in the pigeon-holes: other people's things.
fn stray(k: &mut Bench, at: P3, n: usize) {
    k.moved(at, |k| match n % 9 {
        0 => { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.165, 0.012], [0.105, 0.02], [0.10, 0.10], [0.07, 0.125]], 9, cloth(FELT)); }
        1 => { k.cube([0.0, 0.10, 0.0], [0.28, 0.20, 0.10], S::HIDE); k.cube([0.0, 0.15, -0.056], [0.20, 0.09, 0.012], S::HIDE.lit(0.7)); }
        2 => { for i in 0..3 { k.cube_r([0.0, 0.03 + 0.05 * i as f32, 0.0], [0.30 - 0.02 * i as f32, 0.045, 0.22], [0.0, 6.0 * i as f32 - 5.0, 0.0], cloth([NAVY, LINEN, WINE][i])); } }
        3 => { for x in [-0.07f32, 0.07] { k.loft(&[([x, 0.0, -0.10], [0.05, 0.03], 2.4), ([x, 0.035, -0.02], [0.085, 0.06], 2.6), ([x, 0.05, 0.08], [0.075, 0.10], 2.6), ([x, 0.05, 0.12], [0.03, 0.06], 2.4)], [0.0, 0.0, 1.0], 7, S::HIDE.lit(0.6)); } }
        4 => { k.tube([0.0, 0.012, 0.0], [0.0, 0.10, 0.0], 0.055, 8, S::COPPER); k.tube([0.13, 0.0, 0.02], [0.13, 0.20, 0.02], 0.035, 7, S::GLASS); }
        5 => { k.cube([0.0, 0.03, 0.0], [0.24, 0.05, 0.17], S::ENAMEL_RED); k.cube([0.02, 0.075, 0.0], [0.20, 0.035, 0.15], S::HIDE); k.cube_r([-0.02, 0.11, 0.0], [0.17, 0.030, 0.13], [0.0, 14.0, 0.0], S::ENAMEL_GREEN); }
        6 => { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.07, 0.0], [0.095, 0.05], [0.075, 0.12], [0.03, 0.15], [0.035, 0.18]], 8, S::ENAMEL); }
        7 => { k.gut(&[(Vec3::new(-0.13, 0.03, 0.0), 0.030), (Vec3::new(-0.05, 0.035, -0.04), 0.034), (Vec3::new(0.06, 0.03, 0.03), 0.030), (Vec3::new(0.15, 0.03, -0.02), 0.022)], 6, cloth(WINE)); }
        _ => { k.cube([0.0, 0.11, 0.02], [0.18, 0.22, 0.02], S::BRASS).draw(F::Front, |t, _| { let (a, b) = (t.w, t.h); t.rect(1, 1, a - 2, b - 2, [70, 62, 52, 255]); t.rect(a / 2 - 1, 2, 2, 2, [190, 176, 146, 255]); }); }
    });
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let green = if black { S::PLATE_DARK } else { S::ENAMEL_GREEN };
    // ---- the wall behind it, ten holes wide and six high, and what is in them
    let (x0, x1, y0, y1, z) = (-3.28f32, 3.28f32, 0.16f32, 5.05f32, 2.34f32);
    k.cube([0.0, (y0 + y1) * 0.5, z + 0.30], [x1 - x0, y1 - y0, 0.06], S::PLATE_DARK);
    let (cols, rows) = (10usize, 7usize);
    let (dx, dy) = ((x1 - x0) / cols as f32, (y1 - y0) / rows as f32);
    for i in 0..=cols { let x = x0 + dx * i as f32; k.cube([x, (y0 + y1) * 0.5, z + 0.06], [0.055, y1 - y0 + 0.05, 0.44], green); }
    for j in 0..=rows { let y = y0 + dy * j as f32; k.cube([0.0, y, z + 0.055], [x1 - x0 + 0.05, 0.05, 0.42], green); }
    for i in 0..cols { for j in 0..rows {
        // (what the crab's back hides nobody has to see; and some are empty, which is worse)
        let n = mix((i * 31 + j * 7 + s.variant as usize * 101) as u64);
        if n % 10 < 3 || (i == 4 || i == 5) && (2..6).contains(&j) { continue; }
        stray(k, [x0 + dx * (i as f32 + 0.5) + ((n >> 8) % 9) as f32 * 0.01 - 0.04, y0 + dy * j as f32 + 0.025, z + 0.02], (n >> 16) as usize);
        // a slip with a number on every edge
        k.cube([x0 + dx * (i as f32 + 0.5), y0 + dy * j as f32, z - 0.165], [0.16, 0.045, 0.010], if (n >> 24) % 5 == 0 { S::WARNING } else { S::SHELL });
    } }
    k.stand([0.0, 0.0, 2.45], [6.7, 0.16, 0.62], S::PLATE_DARK);
    // ---- the stage, and the only honest lamp on this floor
    k.lathe([STAGE[0], 0.0, STAGE[2]], [0.0, 1.0, 0.0], &[[1.00, 0.0], [1.00, 0.10], [0.92, 0.12], [0.92, 0.22], [0.86, 0.24], [0.86, 0.30]], 20, S::PLATE_DARK);
    k.part("stage", STAGE, |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.80, 0.0], [0.83, 0.02], [0.82, 0.05]], 20, S::IRON).clad(F::Top, S::TREAD);
        k.ring([0.0, 0.005, 0.0], 14, 0.77, |k, _| k.bolt([0.0; 3], [0.0, 1.0, 0.0], 0.018, brass));
        // two soles painted on it, worn away where everybody stood
        for x in [-0.10f32, 0.10] { k.cube([x, 0.004, -0.02], [0.095, 0.006, 0.25], S::WARNING.rust(0.5, 3.0)); }
    });
    k.gear([STAGE[0], 0.275, STAGE[2]], [0.0, 1.0, 0.0], 0.90, 40, 0.035, 0.035, S::STEEL);
    k.tube([0.86, 0.05, -0.15], [0.86, 0.32, -0.15], 0.075, 7, S::IRON);
    // a drain, for whatever rolls that far
    k.lathe([0.72, 0.02, -1.95], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.02], [0.12, 0.022]], 10, S::STEEL);
    k.sheet([0.62, 0.05, -1.85], [0.2, 0.0, 0.0], [0.0, 0.0, -0.2], S::GRATE);
    k.block([0.0, 0.0, STAGE[2]], [1.7, 0.36, 1.7]);
    // ---- the spine the crab goes up and down on, and its two rods
    k.spine(&[[0.0, 0.14, 1.86], [0.0, 1.2, 1.80], [0.0, 2.6, 1.86], [0.0, 4.0, 1.78], [0.0, 5.0, 1.52]], [0.0, 0.0, 1.0], 0.34, 0.24, bone);
    for x in [-0.20f32, 0.20] { k.tube([x, 0.14, 1.52], [x, 4.72, 1.52], 0.030, 7, S::ROD); for y in [0.4f32, 1.9, 3.4, 4.7] { k.beam([x, y, 1.52], [x * 0.5, y, 1.80], 0.05, 0.05, S::IRON); } }
    k.block([0.0, 0.0, 1.8], [0.7, 2.3, 0.7]);
    k.gut(&[(Vec3::new(0.0, 4.95, 1.56), 0.12), (Vec3::new(0.0, 5.16, 0.95), 0.09), (Vec3::new(0.0, 5.10, 0.25), 0.07), (Vec3::new(0.0, 4.88, -0.02), 0.05)], 7, bone);
    k.part("hood", [0.0, 4.84, -0.04], |k| {
        k.turned([0.0; 3], [16.0, 0.0, 0.0], |k| {
            k.lathe([0.0, 0.04, 0.0], [0.0, -1.0, 0.0], &[[0.045, 0.0], [0.09, 0.08], [0.27, 0.26], [0.30, 0.34]], 12, if black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
            k.tube([0.0, -0.18, 0.0], [0.0, -0.27, 0.0], 0.20, 10, S::LAMP_AMBER.lit(1.25));
        });
        k.lamp([0.0, -0.55, -0.12], if black { [0.74, 0.86, 1.0] } else { [1.0, 0.86, 0.62] }, 5.6);
    });
    till(k, s, bone, brass, green);
    // (what things are carried by: nothing one sees. A hand follows it, and a thing lies on it)
    for n in CARRY { k.bone(n, [0.0; 3]); }
    k.bone("gaze", [0.0, 1.9, -2.6]);
    wheel(k, s, bone, green);
    crab(k, s, bone, brass);
    things(k, s, brass);
    dock::build(k, s);
}
/// What a hand carries: its own one each, and one for both.
const CARRY: [&str; 2] = ["carry.a", "carry.c"];

/// The counter at the end of the wire: a scale, two baskets, a bell to pull.
fn till(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff, green: Stuff) {
    k.stand([TILL[0], 0.0, TILL[2] + 0.06], [1.46, 0.92, 0.66], green).panel(F::Sides, 0.10);
    k.stand([TILL[0], 0.92, TILL[2] + 0.05], [1.56, 0.06, 0.76], S::HIDE);
    k.block([TILL[0], 0.0, TILL[2]], [1.5, 1.0, 0.7]);
    // the scale: a pan, and a hand on a dial that nobody reads
    k.stand([-1.50, 0.98, 0.52], [0.16, 0.20, 0.14], S::IRON);
    k.part("pan", [-1.50, 1.20, 0.50], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.03, 0.0], [0.13, 0.012], [0.155, 0.045]], 10, brass); k.tube([0.0, -0.06, 0.0], [0.0, 0.01, 0.0], 0.018, 6, S::STEEL); });
    k.beam([-1.50, 1.05, 0.60], [-1.50, 1.42, 0.66], 0.05, 0.04, S::IRON);
    let _ = k.dial("needle", [-1.50, 1.50, 0.62], [0.0, 0.12, -1.0], 0.12);
    // three wires up into the light, two of them with a basket
    let (a, b) = (Vec3::from(WIRE[0]), Vec3::from(WIRE[1]));
    for i in 0..3 { let o = Vec3::X * (0.24 * (i as f32 - 1.0)); k.tube((a + o - Vec3::new(0.02, 0.30, 0.08)).into(), (b + o).into(), 0.007, 4, S::STEEL); k.tube((a + o - Vec3::new(0.02, 0.32, 0.08)).into(), (a + o - Vec3::new(0.02, 0.22, 0.06)).into(), 0.035, 6, brass); }
    k.beam([WIRE[0][0] - 0.36, 0.98, 0.53], [WIRE[0][0] + 0.36, 0.98, 0.53], 0.07, 0.10, S::IRON);
    k.lathe([WIRE[1][0], WIRE[1][1] - 0.06, WIRE[1][2]], [0.0, 1.0, 0.0], &[[0.42, 0.0], [0.46, 0.05], [0.46, 0.10]], 12, S::IRON);
    k.part("above", [WIRE[1][0], WIRE[1][1] - 0.01, WIRE[1][2]], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.04, 0.0], 0.40, 12, S::LAMP_AMBER.lit(1.3)); k.lamp([0.0, -0.5, 0.0], [1.0, 0.90, 0.72], 2.6); });
    for (i, n) in BASKET.into_iter().enumerate() {
        let x = if i == 0 { -0.24 } else { 0.24 };
        k.part(n, [WIRE[0][0] + x, WIRE[0][1], WIRE[0][2]], |k| {
            k.tube([-0.05, 0.03, 0.0], [0.05, 0.03, 0.0], 0.030, 7, brass);
            k.beam([0.0, 0.03, 0.0], [0.0, -0.10, -0.02], 0.018, 0.018, brass);
            let net = Stuff { ramp: brass.ramp, ..S::NETTING }.weave(Weave::Links(3)).rust(0.05, 4.0);
            for q in 0..6 { let (u, v) = (q as f32 / 6.0 * TAU, (q + 1) as f32 / 6.0 * TAU); let p = |a: f32, r: f32, y: f32| Vec3::new(a.cos() * r, y, a.sin() * r); k.quad([p(u, 0.115, -0.10), p(u, 0.085, -0.27), p(v, 0.085, -0.27), p(v, 0.115, -0.10)], None, net); k.beam(p(u, 0.115, -0.10).into(), p(v, 0.115, -0.10).into(), 0.014, 0.014, brass); }
            k.tube([0.0, -0.275, 0.0], [0.0, -0.262, 0.0], 0.087, 6, S::HIDE);
            k.beam([-0.115, -0.10, 0.0], [0.115, -0.10, 0.0], 0.010, 0.010, brass);
        });
    }
    // the bell-pull: when it is pulled, whatever is in the basket is gone
    k.beam([-2.66, 0.98, 0.44], [-2.66, 1.74, 0.50], 0.04, 0.04, S::IRON);
    k.part("pull", [-2.66, 1.72, 0.42], |k| { k.beam([0.0, 0.0, 0.08], [0.0, 0.0, -0.10], 0.02, 0.02, brass); k.tube([0.0, 0.0, -0.09], [0.0, -0.30, -0.09], 0.007, 4, S::HIDE); k.lathe([0.0, -0.29, -0.09], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.028, 0.02], [0.022, 0.07]], 7, bone); });
    k.lathe([-2.66, 1.82, 0.50], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.055, 0.05], [0.0, 0.075]], 8, brass);
    // a spike with the lists of the day on it, and a lamp that somebody has given a shade of paper
    for i in 0..5 { k.cube_r([-1.82, 0.992 + 0.006 * i as f32, 0.30], [0.17, 0.004, 0.13], [0.0, 23.0 * i as f32, 0.0], S::SHELL.lit(0.95 - 0.04 * i as f32)); }
    k.tube([-1.82, 0.98, 0.30], [-1.82, 1.14, 0.30], 0.005, 4, S::STEEL);
    if s.variant == 1 { k.lathe([-1.30, 0.98, 0.36], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.055, 0.02], [0.02, 0.03], [0.018, 0.10], [0.045, 0.14], [0.05, 0.20]], 8, S::GLASS); }
    k.socket("out.1", [WIRE[1][0], WIRE[1][1], WIRE[1][2]], [0.0, 1.0, 0.0]);
}

/// The wheel: an umbrella of ribs on a stalk, and what hangs from it. Its first place is empty.
fn wheel(k: &mut Bench, s: &Spec, bone: Stuff, green: Stuff) {
    k.lathe([WHEEL[0], 0.0, WHEEL[2]], [0.0, 1.0, 0.0], &[[0.36, 0.0], [0.34, 0.06], [0.10, 0.12], [0.075, 0.9], [0.11, 1.0], [0.07, 1.1], [0.06, 1.95]], 9, S::IRON);
    k.block([WHEEL[0], 0.0, WHEEL[2]], [1.9, 1.9, 1.9]);
    // what they go through at the back: a cupboard with straps before it. What goes in with somebody's things on it comes out without them
    k.moved([WHEEL[0], 0.0, WHEEL[2] + OUT + 0.02], |k| {
        k.stand([0.0, 0.10, 0.20], [1.30, 0.10, 0.44], S::PLATE_DARK);
        for x in [-0.62f32, 0.62] { k.stand([x, 0.10, 0.10], [0.05, 2.05, 0.46], green); }
        k.stand([0.0, 2.12, 0.06], [1.30, 0.07, 0.56], green).sign(F::Front, "", 1, 0);
        for i in 0..9 { let x = -0.54 + 0.135 * i as f32; k.sheet([x, 2.12, -0.17 + 0.012 * (i % 3) as f32], [0.125, 0.0, 0.0], [0.0, -1.72 - 0.05 * ((i * 5) % 4) as f32, 0.02], S::RUBBER); }
    });
    let w = k.bone("wheel", [WHEEL[0], HOOK, WHEEL[2]]);
    k.on(w, |k| {
        k.lathe([0.0, -0.06, 0.0], [0.0, 1.0, 0.0], &[[0.09, 0.0], [0.17, 0.05], [0.13, 0.13], [0.05, 0.20], [0.0, 0.24]], 9, bone);
        let n = 24;
        for i in 0..n { let q = |i: usize| { let a = i as f32 / n as f32 * TAU; [a.sin() * OUT, 0.0, -a.cos() * OUT] }; k.beam(q(i), q(i + 1), 0.035, 0.05, S::STEEL); }
        for i in 0..PLACES {
            let deg = i as f32 * 360.0 / PLACES as f32 + FIRST;
            k.within(Affine3A::from_rotation_y(deg.to_radians()), |k| {
                // (made looking along -z: outwards)
                k.gut(&[(Vec3::new(0.0, 0.06, -0.10), 0.036), (Vec3::new(0.0, 0.13, -0.42), 0.026), (Vec3::new(0.0, 0.10, -0.80), 0.020), (Vec3::new(0.0, 0.02, -OUT), 0.016)], 6, bone);
                k.part(HANG[i], [0.0, -0.05, -OUT], |k| {
                    wishbone(k, bone, i);
                    if i == 0 { return; }
                    let v = s.variant as usize;
                    let m = [S::HIDE.lit(0.75), cloth(CHARCOAL), cloth(NAVY), cloth(CAMEL), cloth(CHARCOAL), cloth(MOSS), cloth(WINE), cloth(CHARCOAL), cloth(NAVY), cloth(MOSS)][(i * 7 + v * 3) % 10];
                    // (one place has only an apron on it)
                    if i == 4 + v { k.moved([0.0, -0.16, -0.02], |k| pinafore(k)); } else { k.moved([0.0, -0.13, 0.0], |k| coat(k, m, i + v)); }
                });
            });
        }
    });
}
/// An apron, by the middle of its band.
fn pinafore(k: &mut Bench) {
    let m = cloth(LINEN);
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (a, b, c, d) in [(-0.15f32, -0.05f32, -0.21f32, -0.08f32), (-0.05, 0.05, -0.08, 0.07), (0.05, 0.15, 0.07, 0.21)] { k.quad([p(a, 0.0, 0.0), p(c, -0.62, -0.02 - 0.05 * (1.0 - (c + d).abs() * 2.0)), p(d, -0.62, -0.02 - 0.05 * (1.0 - (c + d).abs() * 2.0)), p(b, 0.0, 0.0)], None, m); }
    k.beam([-0.17, 0.0, 0.0], [0.17, 0.0, 0.0], 0.012, 0.05, m);
    k.both(|k| { k.gut(&[(p(0.17, 0.0, 0.0), 0.010), (p(0.23, -0.12, 0.03), 0.008), (p(0.22, -0.34, 0.02), 0.007)], 4, m); });
}

/// What does the work: a shell, two eyes on stalks, something busy about the mouth, and four arms. Two of them end in hands.
fn crab(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let c = k.bone("crab", CRAB);
    k.on(c, |k| {
        let under = if s.house == 1 { S::HOSE } else { S::SINEW };
        k.loft(&[([0.0, -0.20, 0.02], [0.34, 0.24], 2.4), ([0.0, -0.09, 0.0], [0.92, 0.50], 2.5), ([0.0, 0.02, 0.0], [1.16, 0.62], 2.7), ([0.0, 0.13, 0.03], [0.96, 0.52], 2.5), ([0.0, 0.23, 0.06], [0.42, 0.26], 2.3)], [0.0, 1.0, 0.0], 14, if s.variant == 2 { S::ENAMEL_RED } else { bone });
        // its rim has thorns; two of them have been filed down and have buttons on them
        for i in 0..11 { let a = (i as f32 - 5.0) * 17.0; let (sn, cs) = a.to_radians().sin_cos(); let f = Vec3::new(sn * 0.55, 0.02, -cs * 0.29); let o = Vec3::new(sn, 0.25, -cs * 0.8); if i == 3 || i == 8 { k.lathe(f.into(), o.into(), &[[0.030, 0.0], [0.030, 0.05], [0.045, 0.055], [0.045, 0.07]], 6, brass); } else { k.cone(f.into(), (f + o * (0.10 + 0.04 * (i % 3) as f32)).into(), 0.040, 0.004, 5, bone); } }
        // what holds it on the rods, and four legs that have nothing to do but hold on
        k.cube([0.0, 0.02, 0.40], [0.56, 0.22, 0.20], S::BLACK_IRON);
        for x in [-0.20f32, 0.20] { k.tube([x, -0.12, 0.50], [x, 0.16, 0.50], 0.055, 7, S::IRON); }
        k.both(|k| for (y, z) in [(0.08f32, 0.12f32), (-0.05, 0.20)] { k.gut(&[(Vec3::new(0.44, y, z), 0.040), (Vec3::new(0.66, y + 0.20, z + 0.22), 0.030), (Vec3::new(0.46, y + 0.02, z + 0.56), 0.022), (Vec3::new(0.22, y - 0.10, z + 0.60), 0.008)], 5, bone); });
        k.gut(&[(Vec3::new(-0.10, -0.16, -0.05), 0.05), (Vec3::new(0.0, -0.24, 0.10), 0.08), (Vec3::new(0.08, -0.18, 0.26), 0.05)], 6, under);
        // ---- eyes
        for (i, x) in [-0.15f32, 0.15].into_iter().enumerate() {
            k.part(STALK[i], [x, 0.10, -0.24], |k| {
                k.gut(&[(Vec3::ZERO, 0.030), (Vec3::new(x * 0.25, 0.10, -0.05), 0.022), (Vec3::new(x * 0.4, 0.20, -0.07), 0.026)], 6, under);
                k.lathe([x * 0.4, 0.23, -0.03], [0.0, 0.0, -1.0], &[[0.02, -0.03], [0.055, 0.0], [0.060, 0.05], [0.045, 0.08]], 9, bone);
                k.tube([x * 0.4, 0.23, -0.10], [x * 0.4, 0.23, -0.125], 0.036, 8, if s.house == 1 { S::LAMP_RED } else { S::LAMP_AMBER });
                k.lamp([x * 0.4, 0.23, -0.20], if s.house == 1 { [1.0, 0.22, 0.12] } else { [1.0, 0.70, 0.30] }, 0.9);
            });
        }
        // ---- and what it has round its mouth is never still: it sorts pins
        for (i, n) in PALP.into_iter().enumerate() {
            let x = -0.10 + 0.066 * i as f32;
            k.part(n, [x, -0.10, -0.25], |k| { k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(-x * 0.2, -0.07, -0.05), 0.015), (Vec3::new(-x * 0.7, -0.14, -0.02), 0.011), (Vec3::new(-x * 0.9, -0.17, 0.02), 0.003)], 5, bone); });
        }
        for i in 0..4 { k.tube([-0.06 + 0.04 * i as f32, -0.19, -0.13], [-0.055 + 0.037 * i as f32, -0.25, -0.17], 0.004, 4, S::STEEL); }
        // where its hands are when they have nothing to do
        for (n, at, deg) in [(REST[0], [0.52f32, -0.62f32, -0.62f32], [18.0f32, 0.0f32, 14.0f32]), (REST[1], [-0.52, -0.62, -0.62], [18.0, 0.0, -14.0]), (REST[2], [0.24, 0.18, -0.86], [40.0, 0.0, 0.0]), (REST[3], [-0.24, 0.18, -0.86], [40.0, 0.0, 0.0])] { k.bone_r(n, at, deg); }
        k.bare = true;
        let size = Size { upper: 1.02, fore: 0.98, heft: 0.125 };
        k.arm("a", [0.46, -0.02, -0.06], [0.0, 0.0, -90.0], size, Look::Bone, Tool::Hand(0.25));
        k.arm("c", [-0.46, -0.02, -0.06], [0.0, 0.0, 90.0], size, Look::Bone, Tool::Hand(0.25));
        let thin = Size { upper: 0.98, fore: 0.94, heft: 0.095 };
        k.arm("b", [0.24, 0.12, -0.10], [-32.0, 0.0, 0.0], thin, Look::Insect, Tool::Brush(0.17));
        k.arm("d", [-0.24, 0.12, -0.10], [-32.0, 0.0, 0.0], thin, Look::Insect, Tool::Shears(0.22));
        k.bare = false;
    });
    // its own weight on a chain, that goes down as it goes up
    k.part("weight", [0.42, 2.4, 1.98], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.10, 0.04], [0.10, 0.30], [0.04, 0.36]], 8, S::IRON); });
    let w = k.bones.iter().position(|b| b.name == "weight").expect("it has just been made") as Id;
    k.strand("chain", (0, [0.42, 4.86, 1.90], [0.0, -1.0, 0.0]), (w, [0.0, 0.36, 0.0], [0.0, 1.0, 0.0]), 2.1, 7, 0.012, 4, false, [0.0, 0.1, 0.003], S::STEEL);
    k.beam([0.0, 4.86, 1.62], [0.46, 4.86, 1.90], 0.06, 0.07, S::IRON);
}
const REST: [&str; 4] = ["rest.a", "rest.c", "rest.b", "rest.d"];
const ARM: [&str; 4] = ["a", "c", "b", "d"];

/// Everything that may be taken from somebody, each about the place it is held by. None of it is there until it is taken.
fn things(k: &mut Bench, s: &Spec, brass: Stuff) {
    let v = s.variant as usize;
    // by its strap
    k.part(ITEM[BAG], [0.0; 3], |k| {
        let m = S::HIDE.lit(1.05);
        k.gut(&[(Vec3::new(-0.13, -0.42, 0.0), 0.010), (Vec3::new(-0.10, -0.14, 0.0), 0.011), (Vec3::new(0.0, 0.0, 0.0), 0.012), (Vec3::new(0.10, -0.14, 0.0), 0.011), (Vec3::new(0.13, -0.42, 0.0), 0.010)], 5, m);
        k.cube([0.0, -0.51, 0.0], [0.30, 0.21, 0.10], m);
        k.cube([0.0, -0.455, -0.056], [0.31, 0.12, 0.016], m.lit(0.8));
        k.cube([0.0, -0.515, -0.066], [0.035, 0.030, 0.012], brass);
    });
    // by its upper edge
    k.part(ITEM[PAPER], [0.0; 3], |k| {
        k.sheet([-0.085, 0.01, 0.0], [0.17, 0.0, 0.0], [0.0, -0.13, 0.012], S::SHELL).draw(F::Skin, |t, d| { for v in (1..t.h).step_by(2) { for u in 1..t.w - 1 { if d.chance(0.6) { t.put(u, v, [96, 84, 92, 255]); } } } });
        k.sheet([-0.085, -0.12, 0.012], [0.17, 0.0, 0.0], [0.0, -0.13, -0.012], S::SHELL.lit(0.93)).draw(F::Skin, |t, d| { for v in (0..t.h - 1).step_by(2) { for u in 1..t.w / 2 + 1 { if d.chance(0.6) { t.put(u, v, [96, 84, 92, 255]); } } } });
    });
    // by its crown
    k.part(ITEM[HAT], [0.0; 3], |k| {
        let m = cloth([FELT, NAVY, MOSS][v % 3]);
        k.lathe([0.0, -0.150, 0.0], [0.0, 1.0, 0.0], &[[0.215, 0.012], [0.220, 0.0], [0.135, 0.004], [0.140, 0.020], [0.132, 0.11], [0.100, 0.145], [0.03, 0.135]], 12, m);
        k.tube([0.0, -0.137, 0.0], [0.0, -0.105, 0.0], 0.1425, 12, cloth(WINE));
    });
    // by the back of its collar
    k.part(ITEM[COAT], [0.0; 3], |k| coat(k, cloth([CAMEL, CHARCOAL, NAVY][v % 3]), 2));
    k.part(ITEM[APRON], [0.0; 3], pinafore);
    // by the laces, both together
    k.part(ITEM[SHOES], [0.0; 3], |k| for x in [-0.055f32, 0.055] {
        k.gut(&[(Vec3::ZERO, 0.004), (Vec3::new(x * 0.6, -0.09, 0.0), 0.004), (Vec3::new(x, -0.17, -0.01), 0.005)], 4, S::RUBBER);
        k.moved([x, -0.285, 0.0], |k| { k.loft(&[([0.0, 0.0, -0.135], [0.05, 0.03], 2.4), ([0.0, 0.018, -0.07], [0.088, 0.065], 2.7), ([0.0, 0.045, 0.03], [0.080, 0.115], 2.7), ([0.0, 0.050, 0.085], [0.066, 0.125], 2.6)], [0.0, 0.0, 1.0], 8, S::HIDE.lit(0.55).polish(0.5)); k.cube([0.0, -0.030, -0.02], [0.080, 0.018, 0.21], S::OIL); });
    });
    // by the bridge
    k.part(ITEM[SPECS], [0.0; 3], |k| {
        for x in [-0.047f32, 0.047] { let ring: Vec<(Vec3, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; (Vec3::new(x + a.cos() * 0.038, a.sin() * 0.036, 0.0), 0.0055) }).collect(); k.gut(&ring, 4, brass); k.tube([x * 1.8, 0.004, 0.0], [x * 1.95, 0.006, 0.13], 0.004, 4, brass); }
        k.tube([-0.012, 0.006, 0.0], [0.012, 0.006, 0.0], 0.005, 4, brass);
    });
    // ---- and what else may be wanted: the apron folded, something small, the sack, the coat in two halves, a number on a string
    k.part(MORE[0], [0.0; 3], |k| { let m = cloth(LINEN); k.cube([0.0, -0.045, 0.0], [0.24, 0.045, 0.19], m); k.cube([0.004, -0.010, 0.003], [0.225, 0.028, 0.18], m.lit(0.95)); k.cube([0.0, -0.026, -0.094], [0.23, 0.006, 0.006], S::HIDE); });
    k.part(MORE[1], [0.0; 3], |k| { let ring: Vec<(Vec3, f32)> = (0..=7).map(|i| { let a = i as f32 / 7.0 * TAU; (Vec3::new(a.cos() * 0.022, -0.02 + a.sin() * 0.022, 0.0), 0.005) }).collect(); k.gut(&ring, 4, brass); k.tube([0.0, -0.042, 0.0], [0.0, -0.115, 0.0], 0.006, 5, brass); k.cube([0.014, -0.100, 0.0], [0.024, 0.024, 0.007], brass); });
    k.part(MORE[2], [0.0; 3], |k| { k.loft(&[([0.0, 0.03, 0.0], [0.15, 0.12], 2.2), ([0.0, -0.03, 0.0], [0.07, 0.07], 2.2), ([0.0, -0.13, 0.0], [0.30, 0.26], 2.3), ([0.0, -0.30, 0.01], [0.40, 0.34], 2.4), ([0.0, -0.46, 0.0], [0.30, 0.27], 2.6)], [0.0, 1.0, 0.0], 10, S::WEBBING.into(S::HIDE.ramp, 0.55, 8.0).weave(Weave::Cast)); k.tube([0.0, -0.045, 0.0], [0.0, -0.015, 0.0], 0.042, 7, S::HIDE); });
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(MORE[3 + i], [0.0; 3], |k| {
            let m = cloth([CAMEL, CHARCOAL, NAVY][v % 3]);
            k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.064), (Vec3::new(x * 0.06, -0.14, 0.0), 0.060), (Vec3::new(x * 0.08, -0.34, -0.01), 0.052), (Vec3::new(x * 0.08, -0.56, -0.04), 0.046)], 6, m);
            let p = |a: f32, b: f32, c: f32| Vec3::new(-x * a, b, c);
            k.quad([p(0.0, 0.05, -0.08), p(-0.06, -0.86, -0.15), p(0.20, -0.86, -0.17), p(0.19, 0.04, -0.09)], None, m);
            k.quad([p(0.0, 0.05, 0.09), p(-0.06, -0.86, 0.14), p(0.17, -0.90, 0.10), p(0.19, 0.03, 0.06)], None, m.lit(0.85));
            k.quad([p(-0.02, 0.03, -0.08), p(-0.08, -0.86, -0.14), p(-0.08, -0.86, 0.14), p(-0.02, 0.03, 0.09)], None, m.lit(0.9));
        });
    }
    k.part(MORE[5], [0.0; 3], |k| { let ring: Vec<(Vec3, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; (Vec3::new(a.cos() * 0.044, 0.02, a.sin() * 0.044), 0.0045) }).collect(); k.gut(&ring, 4, S::HIDE); k.tube([0.0, 0.02, -0.044], [0.0, -0.04, -0.062], 0.004, 4, S::HIDE); k.cube_r([0.0, -0.075, -0.066], [0.095, 0.070, 0.010], [-10.0, 0.0, 0.0], brass); });
    for n in COIN { k.part(n, [0.0; 3], |k| { k.tube([0.0, -0.0035, 0.0], [0.0, 0.0035, 0.0], 0.020, 8, brass); }); }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let seed = n.seed as u64;
    let c = n.clock;
    let own = idle(n);
    let near = since(n.clocks.near, 0.9, 1.6) * own;
    let eyes = n.eyes.unwrap_or(Vec3::new(0.4, 1.62, -4.4));
    for b in ITEM.into_iter().chain(MORE).chain(COIN) { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    // ---- the wheel goes on a place, thinks better of it, goes back one
    let step = |k: f32| [0.0f32, 1.0, 1.0, 2.0, 1.0, 0.0, -1.0, 0.0][(mix(k as i64 as u64 ^ seed << 9) % 8) as usize];
    let x = c / 11.0 + seed as f32 * 0.37;
    let (k, u) = (x.floor(), x.fract());
    let turned = (step(k) + (step(k + 1.0) - step(k)) * Ease::Soft.at(((u - 0.80) / 0.20).clamp(0.0, 1.0))) * 36.0 * own * (1.0 - near) * n.rate;
    // (somebody has come: the empty hanger is turned to the front, to stand where they can see that nobody hangs on it)
    let wheel = turned + near * (-FIRST + 12.0);
    p.turn(rig.bone("wheel"), Vec3::Y, wheel);
    let sway = ((u - 0.80) / 0.20).clamp(0.0, 1.0);
    for (i, h) in HANG.into_iter().enumerate() {
        let b = rig.bone(h);
        let w = i as u64 * 17 ^ seed;
        p.turn(b, Vec3::X, 1.6 * stir(c * 0.35, w) + 7.0 * (sway * TAU).sin() * (step(k + 1.0) - step(k)).abs().min(1.0) * own);
        p.turn(b, Vec3::Z, 1.8 * stir(c * 0.3, w ^ 3));
        // and all the others turn round on their hooks, buttoned up over nobody, and look at whoever it is
        let a = (i as f32 * 36.0 + FIRST + wheel).to_radians();
        let at = Vec3::from(WHEEL) + Vec3::new(-a.sin() * OUT, HOOK, -a.cos() * OUT);
        let d = eyes - at;
        let want = (-d.x).atan2(-d.z).to_degrees() - (i as f32 * 36.0 + FIRST + wheel);
        let want = want - 360.0 * (want / 360.0).round();
        let late = (near * 1.5 - 0.05 * i as f32).clamp(0.0, 1.0);
        p.turn(b, Vec3::Y, 5.0 * stir(c * 0.22, w ^ 5) * (1.0 - late) + want * late * late * (3.0 - 2.0 * late));
    }
    // ---- the crab breathes on its rods, and goes up a little and down a little to look for something
    let y = 0.16 * stir(c * 0.10, seed ^ 21) * own - 0.30 * near + 0.012 * (c * 1.1).sin();
    p.slide(rig.bone("crab"), Vec3::Y * y);
    p.slide(rig.bone("weight"), Vec3::NEG_Y * y * 0.8);
    p.turn(rig.bone("crab"), Vec3::Z, 2.2 * stir(c * 0.17, seed ^ 22) * own);
    p.turn(rig.bone("crab"), Vec3::X, 5.0 * near + 1.0 * (c * 0.55).sin());
    for (i, b) in PALP.into_iter().enumerate() { p.turn(rig.bone(b), Vec3::X, 13.0 * (c * (5.0 + 0.7 * i as f32) + i as f32 * 1.9).sin() * n.rate * (0.45 + 0.55 * (stir(c * 0.4, seed ^ 23) * 0.5 + 0.5))); }
    let from = Vec3::from(CRAB) + Vec3::Y * (y + 0.3);
    for (i, b) in STALK.into_iter().enumerate() {
        let b = rig.bone(b);
        let d = eyes - from;
        let (yaw, nod) = ((-d.x).atan2(-d.z).to_degrees(), d.y.atan2(d.x.hypot(d.z)).to_degrees());
        let w = seed ^ (31 + i as u64);
        p.turn(b, Vec3::X, nod.clamp(-40.0, 30.0) * near + (24.0 * stir(c * 0.31, w) - 14.0) * (1.0 - near));
        p.turn(b, Vec3::Y, yaw.clamp(-70.0, 70.0) * near + 34.0 * stir(c * 0.24, w ^ 6) * (1.0 - near));
    }
    p.turn(rig.bone("hood"), Vec3::X, 2.0 * stir(c * 0.23, seed ^ 41));
    p.turn(rig.bone("needle"), Vec3::Z, 104.0 + 3.0 * stir(c * 0.8, seed ^ 42));
    // ---- its hands: a button goes from the one to the other; a cloth is folded that is not there; the shears try the air
    for i in 0..4 {
        let (r, arm) = (rig.bone(REST[i]), rig.arm(ARM[i]));
        let w = |s: u64, f: f32| stir(c * f, seed ^ s ^ (i as u64) << 8);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        // (every so often the two of them come together before its mouth)
        let meet = (stir(c * 0.13, seed ^ 51) * 2.2 - 0.6).clamp(0.0, 1.0) * own * (1.0 - near);
        let small = if i < 2 { Vec3::new(-0.42 * side * meet, 0.34 * meet + 0.05 * (c * 1.7 + i as f32 * 3.1).sin() * meet, 0.14 * meet) } else { Vec3::ZERO };
        p.slide(r, (small + Vec3::new(w(1, 0.23), w(2, 0.27), w(3, 0.21)) * Vec3::new(0.10, 0.11, 0.09)) * own);
        p.turn(r, Vec3::Y, 20.0 * w(4, 0.3) * own);
        let s = Spot::On(r, Vec3::ZERO);
        let way = Way::With(r, Vec3::NEG_Y);
        let snap = if i == 3 { (stir(c * 1.1, seed ^ 61) * 5.0 - 2.6).clamp(0.0, 1.0) } else { 0.0 };
        let open = [0.45 + 0.5 * w(7, 0.6), 0.45 + 0.5 * w(7, 0.6), 0.2, 0.15 + 0.85 * snap][i];
        let mut q = Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 25.0 * w(6, 0.3) * own, open: open.clamp(0.0, 1.0), shake: Vec3::ZERO };
        if i < 2 && near > 0.0 {
            // ---- one hand points at what you have on your head; the other at the empty hanger; and then they change about
            let say = ((n.clocks.near.max(0.0) - 0.8) / 3.4).fract();
            let hers = (i == 1) == (say < 0.5);
            let to = if i == 1 { eyes + Vec3::Y * 0.16 } else { let a = (FIRST + wheel).to_radians(); Vec3::from(WHEEL) + Vec3::new(-a.sin() * OUT, HOOK - 0.22, -a.cos() * OUT) };
            let at = Vec3::from(CRAB) + Vec3::new(side * 0.42, y - 0.35, -0.75);
            let tip = at + (to - at).normalize_or(Vec3::NEG_Z) * if hers { 0.42 } else { 0.15 };
            q.to = Spot::At(tip);
            q.mix = near;
            q.way = (way, Way::To(Spot::At(to)), near);
            q.open = if hers { 0.12 } else { 0.7 };
        }
        p.reach[arm] = Some(q);
    }
    let _ = (Hands::default(), Dice::new(0), Feeling::Joy, Fx::Dust, Voice::Head, What::Jolt(0.0), Deed::Ask, SHARE, J::Seat);
    p.lamp[1] = 0.9 + 0.1 * stir(c * 3.0, seed ^ 71);
    dock::habit(rig, p, n);
}

// ------------------------------------------------------------------------------------------------ what it does with them

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let t = d.comes(&mut s, rig, j);
    let t = d.lowers(&mut s, t + 0.2, 2.2, dock::DROP);
    let _ = (Hand { arm: 0, t }, CARRY);
    d.goes(&mut s, t + 4.0);
    s.done()
}
