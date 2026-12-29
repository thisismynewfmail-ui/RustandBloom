//! The harp. A post of vertebrae, and out of the top of it a neck like a swan's, with a hundred pegs along it, that ends in a small head with a ring in its bill; under the neck an arm that bends, and in
//! the crook of it what it is at. Two hands with four fingers of bone each, eight in all. One of the pegs is a tap.
//!
//! It strings what is to be ridden and what is to be swung: a wire comes out of the collar of what sits at the table, up through the ring in that bill and down to the hub of a wheel, and is set in, spoke by
//! spoke, thirty-six of them ([`SPOKES`]), each at a pitch of its own ([`pitch`]); plucked, tightened, plucked. As long as it is out of tune it hurts, for it is still hers. The music of the house leaves it those
//! beats. What it does with somebody is in `harp_score.rs`, what is said there in `harp_lines.rs`.

use super::cradle;
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{Hers, Id, P3};
use crate::paint::{Stuff, Weave};
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Dof, Ease, Fx};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "harp",
    name: "the harp",
    sort: Sort::Station,
    room: [5.4, 4.4, 5.8],
    options: &[
        Choice { id: "wheel", name: "Two wheels", about: "Thirty-six spokes each, out of her own wire. She says when.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "lash", name: "Fourteen on a cord", about: "Bone after bone, and then it is drawn up until they click.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "true", name: "Tuned again", about: "For one that has been ridden for long.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score: super::harp_score::score,
    view: [2.10, 14.0, 3.0, 6.4],
};
pub use super::harp_lines::LINES;

// ------------------------------------------------------------------------------------------------ where everything is

/// The hub of what is in the crook of its arm, how large that is, and so many spokes it has.
pub const HUB: P3 = [0.02, 1.96, 0.20];
pub const RIM: f32 = 0.338;
pub const SPOKES: usize = 36;
const NAVE: f32 = 0.030;
/// The post, the neck out of the top of it, the ring in the bill at its end.
const POST: P3 = [1.02, 0.0, 0.86];
const NECK: [P3; 7] = [[1.02, 3.86, 0.86], [0.86, 4.08, 0.84], [0.46, 3.98, 0.80], [0.02, 3.62, 0.76], [-0.42, 3.50, 0.72], [-0.82, 3.62, 0.66], [-1.02, 3.52, 0.50]];
pub const RING: P3 = [-0.94, 3.03, 0.10];
/// The arm: shoulder, elbow, and where its hand is.
const ARM: [P3; 3] = [[-0.70, 3.46, 0.74], [-1.12, 1.86, 0.80], [0.02, 1.42, 0.52]];
/// Two hands, four fingers each, so long.
const SIZE: Size = Size { upper: 1.34, fore: 1.30, heft: 0.080 };
const PALM: f32 = 0.115;
pub const REACH: f32 = 0.30;
const FEET: [P3; 2] = [[-0.52, 2.86, 0.62], [0.78, 2.98, 0.66]];
/// Hoops hang here before they are wheels; and there when they are.
pub const HOOPS: P3 = [1.86, 1.36, 1.16];
pub const DONE: P3 = [-1.80, 2.06, 1.24];
/// Bones on a cord: so many, how long each of them is, and where the cord hangs that they are strung on.
pub const BONES: usize = 14;
pub const BONE: f32 = 0.058;
pub const STRUNG: P3 = [0.02, 1.32, 0.20];
/// A dish for whatever is loose.
pub const DISH: P3 = [0.62, 1.34, 0.42];

/// Where its hands are when nobody wants anything of them: in its own strings.
fn at_rest(x: f32) -> (Vec3, Vec3) {
    (Vec3::new(x * 0.34 - 0.06, 2.64 + x * 0.12, 0.50), Vec3::new(-x * 0.62, -0.42, 0.40).normalize())
}
/// The pitch of a string or a spoke, by number: they go up and come back by the steps that all the tunes of the house are made of.
pub fn pitch(n: usize) -> f32 {
    const STEPS: [f32; 8] = [0.0, 3.0, 5.0, 7.0, 8.0, 12.0, 15.0, 10.0];
    2f32.powf((STEPS[n % 8] + [0.0, -5.0, 2.0, 0.0, -3.0][n / 8 % 5]) / 12.0)
}
/// Where a spoke begins at the hub and where it ends in the rim, in the space of the wheel (which stands across x and y, and looks to the hall).
pub fn spoke(n: usize) -> (Vec3, Vec3) {
    let a = n as f32 / SPOKES as f32 * TAU;
    let side = if n % 2 == 0 { -0.024f32 } else { 0.024 };
    // (they lean, two this way and two that way, as they do in every wheel)
    let lean = if n / 2 % 2 == 0 { 0.52f32 } else { -0.52 };
    (Vec3::new((a + lean).sin() * NAVE, (a + lean).cos() * NAVE, side), Vec3::new(a.sin() * (RIM - 0.008), a.cos() * (RIM - 0.008), side * 0.15))
}

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.05, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.35);
    idle::build(k);
    cradle::build(k, s);
    // ---- boards under it, as on a platform; iron where the table stands
    k.stand([0.0, 0.0, 0.02], [5.26, 0.022, 4.26], S::PLATE_DARK.rust(0.10, 9.0));
    k.stand([0.0, 0.0, -0.90], [2.36, 0.030, 1.62], S::TREAD.lit(0.75));
    let board = Stuff::new([0x1E130C, 0x2E1E13, 0x402B1C, 0x553B27, 0x6C4D34, 0x876446], Weave::Brushed).run(0.2).polish(0.35).grain(0.7);
    for i in 0..7 { k.cube([-1.62 + 0.54 * i as f32, 0.060, 0.98], [0.52, 0.076, 1.70], if i % 2 == 0 { board } else { board.lit(0.85) }); }
    k.cube([0.0, 0.072, 0.125], [3.80, 0.104, 0.030], brass);
    k.block([0.0, 0.0, 1.0], [3.8, 0.10, 1.7]);
    post(k, bone, iron, brass, black);
    let eye = neck(k, bone, brass, black, s.variant);
    crook(k, bone, iron, brass);
    drum(k, brass, black);
    // (what a hand carries has to be made after the hand; what it reaches for, before it)
    hands(k, bone, brass);
    wheels(k, eye, iron, brass, black);
    strung(k, brass, black);
}

/// The post: a foot like the root of a tree, and vertebrae as large as heads.
fn post(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let [x, _, z] = POST;
    let v = |a: f32, y: f32, c: f32| Vec3::new(x + a, y, z + c);
    for (a, far) in [(0.3f32, 0.50f32), (1.7, 0.44), (3.1, 0.52), (4.5, 0.46), (5.6, 0.42)] { let d = v(a.cos(), 0.0, a.sin()) - v(0.0, 0.0, 0.0); k.gut(&[(v(0.0, 0.46, 0.0), 0.100), (v(0.0, 0.26, 0.0) + d * far * 0.42, 0.074), (v(0.0, 0.135, 0.0) + d * far * 0.80, 0.044), (v(0.0, 0.105, 0.0) + d * far, 0.012)], 7, iron); }
    k.lathe([x, 0.36, z], [0.0, 1.0, 0.0], &[[0.150, 0.0], [0.176, 0.030], [0.150, 0.075], [0.120, 0.110]], 12, brass);
    k.gut(&[(v(0.0, 0.44, 0.0), 0.092), (v(0.03, 1.60, 0.02), 0.070), (v(-0.02, 2.80, 0.0), 0.066), (v(0.0, 3.86, 0.0), 0.078)], 9, S::GULLET);
    k.spine(&[v(0.0, 0.52, 0.0).into(), v(0.03, 1.60, 0.02).into(), v(-0.02, 2.80, 0.0).into(), v(0.0, 3.80, 0.0).into()], [0.6, 0.0, 0.8], 0.30, 0.22, bone);
    for d in [-0.10f32, 0.10] { k.gut(&[(v(d, 0.60, -0.08), 0.010), (v(d * 1.3, 1.60, -0.10), 0.020), (v(d, 2.80, -0.09), 0.018), (v(d * 0.8, 3.70, -0.06), 0.008)], 5, if black { S::SINEW_DARK } else { S::SINEW }); }
    k.block([x, 0.0, z], [0.55, 3.9, 0.55]);
    // ---- a book on it, open, with a clip: so many turns to every spoke
    k.beam(v(-0.12, 1.62, -0.10).into(), v(-0.26, 1.66, -0.34).into(), 0.022, 0.022, iron);
    k.cube_r(v(-0.27, 1.72, -0.36).into(), [0.26, 0.19, 0.014], [28.0, 0.0, 0.0], S::ENAMEL).draw(crate::kit::F::Front, |t, _| { let ink = [34, 30, 28, 255]; for r in 0..5 { let y = 3 + r * 3; if y < t.h { for a in 2..t.w - 2 { if (a * 7 + r * 5) % 11 > 2 { t.put(a, y, ink); } } } } });
}

/// The neck, a hundred pegs on it in two rows, and at the end a small head that looks down at what it is at, with a ring in its bill.
fn neck(k: &mut Bench, bone: Stuff, brass: Stuff, black: bool, variant: u8) -> Id {
    let path: Vec<Vec3> = crate::shapes::curve(&NECK.map(Vec3::from), 22);
    let n = path.len();
    let thick = |i: usize| { let u = i as f32 / (n - 1) as f32; 0.105 - 0.052 * u + 0.030 * (u * std::f32::consts::PI).sin() };
    k.gut(&path.iter().enumerate().map(|(i, p)| (*p, thick(i))).collect::<Vec<_>>(), 9, bone);
    // ---- behind it a row of spurs, as vertebrae have them, that get smaller
    for i in (1..n - 2).step_by(2) { let up = (Vec3::Y - (path[i + 1] - path[i - 1]).normalize() * (path[i + 1] - path[i - 1]).normalize().y).normalize(); let r = thick(i); k.gut(&[(path[i] + up * r * 0.6, 0.028), (path[i] + up * (r + 0.05), 0.020), (path[i] + up * (r + 0.095) + Vec3::Z * 0.03, 0.005)], 5, bone); }
    // ---- a hundred of them. One is a tap
    let total = 46usize;
    for row in 0..2 { for j in 0..total {
        let s = 0.05 + 0.86 * j as f32 / (total - 1) as f32;
        let f = s * (n - 1) as f32;
        let (i, u) = (f as usize, f.fract());
        let p = path[i].lerp(path[(i + 1).min(n - 1)], u);
        let along = (path[(i + 1).min(n - 1)] - path[i]).normalize();
        let up = (Vec3::Y - along * along.y).normalize();
        let r = thick(i);
        let at = p + up * (0.030 - 0.055 * row as f32) - Vec3::Z * r * 0.86;
        if (row, j) == (1, 30) {
            // (it drips, now and then)
            k.gut(&[(at, 0.011), (at - Vec3::Z * 0.050, 0.011), (at - Vec3::Z * 0.074 - Vec3::Y * 0.010, 0.012), (at - Vec3::Z * 0.080 - Vec3::Y * 0.034, 0.010)], 6, S::BRASS);
            k.tube((at - Vec3::Z * 0.034).into(), (at - Vec3::Z * 0.034 + Vec3::Y * 0.030).into(), 0.006, 5, S::BRASS);
            k.beam((at - Vec3::Z * 0.034 + Vec3::Y * 0.032 - Vec3::X * 0.028).into(), (at - Vec3::Z * 0.034 + Vec3::Y * 0.032 + Vec3::X * 0.028).into(), 0.011, 0.009, if variant == 1 { S::ENAMEL_RED } else { S::ENAMEL });
            continue;
        }
        // (eight that it turns while it is at work)
        if row == 0 && j >= 14 && j < 14 + 16 && j % 2 == 0 { k.part(&format!("peg{}", (j - 14) / 2), at.into(), |k| peg(k, brass, true)); continue; }
        k.moved(at.into(), |k| peg(k, if (j * 5 + row * 3) % 7 == 0 { S::STEEL } else { brass }, false));
    } }
    // ---- the head: it looks at what is in the crook of its arm
    let tip = path[n - 1];
    let q = k.bone("swan", tip.into());
    let mut eye = q;
    k.on(q, |k| {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let to = Vec3::from(RING) - tip;
        let d = to.normalize();
        let x = Vec3::Y.cross(d).normalize();
        let up = d.cross(x);
        let p = |a: f32, b: f32, c: f32| x * a + up * b + d * c;
        k.gut(&[(v(0.0, 0.0, 0.0), 0.053), (p(0.0, 0.03, 0.10), 0.062), (p(0.0, 0.035, 0.18), 0.066), (p(0.0, 0.015, 0.27), 0.042), (p(0.0, 0.0, 0.34), 0.026)], 9, bone);
        k.gut(&[(p(0.0, 0.012, 0.31), 0.027), (p(0.0, 0.006, 0.42), 0.019), (p(0.0, -0.004, 0.52), 0.010)], 6, if black { S::STEEL } else { S::BLACK_IRON });
        for s in [-1.0f32, 1.0] { k.lathe(p(s * 0.050, 0.045, 0.17).into(), (x * s).into(), &[[0.022, 0.0], [0.024, 0.006], [0.015, 0.010]], 9, brass); k.lathe(p(s * 0.058, 0.045, 0.17).into(), (x * s).into(), &[[0.013, 0.0], [0.006, 0.007]], 7, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); }
        // the ring, and the lamp over the work: it is the only one there is
        eye = k.part("eye", to.into(), |k| { let r: Vec<P3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; [a.cos() * 0.024, a.sin() * 0.024, 0.0] }).collect(); k.pipe(&r, 0.006, 5, S::STEEL); });
        k.gut(&[(p(0.0, 0.085, 0.10), 0.012), (p(0.02, 0.150, 0.16), 0.010), (p(0.04, 0.150, 0.26), 0.012)], 5, S::IRON);
        k.lathe(p(0.045, 0.142, 0.27).into(), (d * 0.6 - up * 0.8).into(), &[[0.020, 0.0], [0.058, 0.040], [0.064, 0.066]], 10, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        k.lathe((p(0.045, 0.142, 0.27) + (d * 0.6 - up * 0.8) * 0.040).into(), (d * 0.6 - up * 0.8).into(), &[[0.034, 0.0], [0.028, 0.026], [0.008, 0.036]], 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE2B4, 0.7).lit(1.2) });
        k.lamp((p(0.045, 0.142, 0.27) + (d * 0.6 - up * 0.8) * 0.16).into(), if black { [0.62, 0.82, 1.0] } else { [1.0, 0.78, 0.48] }, 3.6);
    });
    eye
}
fn peg(k: &mut Bench, m: Stuff, large: bool) {
    let g = if large { 1.35f32 } else { 1.0 };
    k.tube([0.0, 0.0, 0.012], [0.0, 0.0, -0.034 * g], 0.0055 * g, 5, S::STEEL);
    k.cube([0.0, 0.0, -0.040 * g], [0.011 * g, 0.030 * g, 0.014], m);
}

/// The arm: from under the neck down and round; in the crook of it, on a stub of steel, turns what it is at. And its own strings, behind that.
fn crook(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let [s, e, h] = ARM.map(Vec3::from);
    k.gut(&[(s + v(0.05, 0.10, 0.0), 0.120), (s, 0.112), (s.lerp(e, 0.30) + v(-0.10, 0.0, 0.0), 0.094), (s.lerp(e, 0.72) + v(-0.09, 0.0, 0.0), 0.080), (e, 0.115)], 10, bone);
    k.gut(&[(s + v(0.10, 0.0, -0.05), 0.014), (s.lerp(e, 0.35) + v(0.04, 0.0, -0.06), 0.040), (s.lerp(e, 0.75) + v(0.02, 0.0, -0.05), 0.030), (e + v(0.07, 0.05, -0.05), 0.012)], 6, S::SINEW);
    k.tube((e - v(0.0, 0.0, 0.12)).into(), (e + v(0.0, 0.0, 0.12)).into(), 0.082, 12, S::STEEL);
    k.gut(&[(e, 0.100), (e.lerp(h, 0.30) + v(0.0, -0.09, 0.0), 0.082), (e.lerp(h, 0.75) + v(0.0, -0.07, 0.0), 0.058), (h, 0.066)], 10, bone);
    k.gut(&[(e + v(0.10, 0.02, -0.06), 0.012), (e.lerp(h, 0.45) + v(0.0, 0.0, -0.07), 0.030), (h + v(-0.05, 0.04, -0.03), 0.010)], 5, S::SINEW);
    // ---- its hand: two fingers and a thumb that go up behind the wheel and have the stub between them
    let hub = Vec3::from(HUB);
    for (x, m) in [(-0.055f32, 0.030f32), (0.055, 0.030)] { k.gut(&[(h + v(x * 0.5, 0.0, 0.0), 0.044), (h + v(x * 1.5, 0.18, 0.04), 0.036), (hub + v(x * 1.2, -0.16, 0.26), m), (hub + v(x * 0.4, -0.02, 0.18), 0.018)], 7, bone); }
    k.tube((hub + v(0.0, 0.0, 0.24)).into(), (hub + v(0.0, 0.0, 0.050)).into(), 0.017, 8, S::ROD);
    k.lathe((hub + v(0.0, 0.0, 0.25)).into(), [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.040, 0.012], [0.040, 0.046], [0.026, 0.060]], 9, brass);
    // ---- twelve strings of its own. They go on for a while when something else has been plucked
    let path: Vec<Vec3> = crate::shapes::curve(&NECK.map(Vec3::from), 22);
    for i in 0..12 {
        let u = 0.20 + 0.60 * i as f32 / 11.0;
        let (a, _) = crate::shapes::along(&path, u * path.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>());
        let b = e.lerp(h, (1.0 - i as f32 / 11.0) * 0.92 + 0.02) + v(0.0, 0.0, 0.02);
        let r = 0.0056 - 0.0024 * i as f32 / 11.0;
        k.part(&format!("string{i}"), a.into(), |k| { k.tube([0.0, 0.0, -0.02], (b - a).into(), r, 4, if i % 4 == 1 { S::COPPER } else { S::STEEL.lit(1.15) }); });
    }
    k.block([-1.1, 0.0, 0.8], [0.35, 2.0, 0.4]);
    let _ = iron;
}

/// Behind what is in the crook a drum, with a lamp in it: against a lit skin one sees whether a wheel runs true, and how each wire goes.
fn drum(k: &mut Bench, brass: Stuff, black: bool) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let c = Vec3::from(HUB) + v(0.0, 0.0, 0.165);
    let round = 0.405f32;
    let skin = Stuff::new(if black { [0x26323C, 0x384854, 0x4E616E, 0x687D8A, 0x889CA8, 0xACBEC8] } else { [0x4C2E18, 0x6E4626, 0x906238, 0xAE7F4C, 0xC89B66, 0xDDB886] }, Weave::Cast).run(0.25).grain(0.5).edge(0.0).polish(0.1).glow(0.34);
    k.lathe(c.into(), [0.0, 0.0, -1.0], &[[round - 0.008, -0.010], [round - 0.010, 0.0], [0.034, 0.003]], 20, skin);
    k.lathe((c + v(0.0, 0.0, 0.110)).into(), [0.0, 0.0, -1.0], &[[round - 0.030, 0.0], [round + 0.006, 0.006], [round + 0.010, 0.100], [round + 0.014, 0.116], [round - 0.012, 0.120]], 20, if black { S::PLATE_DARK } else { Stuff::new([0x2A1710, 0x40251A, 0x5A3726, 0x754B34, 0x8F6246, 0xAA7E5C], Weave::Brushed).run(0.2).polish(0.3) });
    k.lathe((c + v(0.0, 0.0, 0.112)).into(), [0.0, 0.0, 1.0], &[[round - 0.030, 0.0], [round * 0.50, 0.030], [0.05, 0.036]], 14, S::SOOTED);
    // (it is drawn tight by twelve screws, and there is a ring where the stub goes through)
    for i in 0..12 { let a = (i as f32 + 0.5) / 12.0 * TAU; let d = v(a.sin(), a.cos(), 0.0); k.tube((c + d * (round + 0.018) + v(0.0, 0.0, 0.085)).into(), (c + d * (round + 0.018) - v(0.0, 0.0, 0.004)).into(), 0.0065, 5, S::STEEL); k.cube_r((c + d * (round + 0.012) - v(0.0, 0.0, 0.004)).into(), [0.022, 0.030, 0.010], [0.0, 0.0, -a.to_degrees()], brass); }
    k.lathe((c - v(0.0, 0.0, 0.001)).into(), [0.0, 0.0, -1.0], &[[0.024, 0.0], [0.042, 0.002], [0.040, 0.010], [0.022, 0.012]], 10, brass);
    k.lamp((c - v(0.0, 0.0, 0.14)).into(), if black { [0.55, 0.76, 0.92] } else { [1.0, 0.70, 0.36] }, 2.3);
}

/// A wheel that is being made: hoop, nave and thirty-six spokes that are parts of their own; the same twice more, whole; two racks for them; and the wire.
fn wheels(k: &mut Bench, eye: Id, iron: Stuff, brass: Stuff, black: bool) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let round = |k: &mut Bench, r: f32, thick: f32, z: f32, m: Stuff| { let p: Vec<P3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; [a.sin() * r, a.cos() * r, z] }).collect(); k.pipe(&p, thick, 6, m); };
    let nave = |k: &mut Bench| { k.lathe([0.0, 0.0, 0.050], [0.0, 0.0, -1.0], &[[0.014, 0.0], [0.034, 0.012], [0.034, 0.022], [0.016, 0.028], [0.016, 0.072], [0.034, 0.078], [0.034, 0.088], [0.014, 0.100]], 10, S::STEEL); };
    let copper = if black { S::COPPER.dyed(0x9FB0BA, 0.45) } else { S::COPPER };
    let hoop = |k: &mut Bench| { round(k, RIM, 0.0115, 0.0, S::STEEL); round(k, RIM + 0.004, 0.0065, -0.010, brass); };
    // ---- two racks. On the one hang hoops that nobody has strung yet, and over them two that somebody has ridden; the other is for the one that is done
    for (x, z, high) in [(HOOPS[0], HOOPS[2] + 0.40, 2.70f32), (DONE[0], DONE[2] + 0.40, 2.62)] {
        k.tube([x, 0.05, z], [x, high, z], 0.027, 8, iron);
        k.lathe([x, high, z], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.044, 0.026], [0.012, 0.060]], 8, brass);
        for (a, b) in [(0.50f32, 0.09f32), (0.09, 0.50)] { k.cube([x, 0.045, z], [a, 0.050, b], iron); }
        k.block([x, 0.0, z], [0.50, 2.6, 0.50]);
    }
    let rode = [HOOPS[0], HOOPS[1] + 0.80, HOOPS[2]];
    for (p, n) in [(HOOPS, 3usize), (DONE, 0), (rode, 0)] {
        let c = Vec3::from(p) + v(0.0, RIM, 0.0);
        k.gut(&[(c + v(0.0, 0.10, 0.36), 0.026), (c + v(0.0, 0.06, 0.14), 0.020), (c + v(0.0, -0.012, 0.02), 0.013), (c + v(0.0, -0.022, -0.05), 0.012), (c + v(0.0, 0.016, -0.075), 0.006)], 6, iron);
        for i in 1..n { k.moved([p[0] + 0.012 * i as f32, p[1] - 0.004, p[2] + 0.030 * i as f32], |k| round(k, RIM, 0.0115, 0.0, S::STEEL.lit(0.8))); }
    }
    k.within(Affine3A::from_rotation_translation(Quat::from_rotation_z(0.14), Vec3::from(rode)), |k| {
        // (it has met something; and there is hair in it)
        let p: Vec<P3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; let r = RIM * (1.0 - 0.075 * (-((a - 3.4) / 0.42).powi(2)).exp()); [a.sin() * r, a.cos() * r, 0.012 * (a * 2.0).sin()] }).collect();
        k.pipe(&p, 0.0115, 6, S::RUSTED);
        nave(k);
        for j in 0..SPOKES { if [3usize, 4, 11, 17, 18, 19, 20, 29].contains(&j) { continue; } let (a, b) = spoke(j); k.tube(a.into(), (b * if (16..23).contains(&j) { 0.93 } else { 1.0 }).into(), 0.0030, 4, copper.lit(0.6)); }
    });
    k.part("hoop", HOOPS, |k| { hoop(k); });
    k.part("nave", HUB, |k| { nave(k); });
    let at = Vec3::from(HUB);
    let w = k.bone("wheel", at.into());
    k.on(w, |k| for i in 0..SPOKES {
        let (a, b) = spoke(i);
        let q = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
        k.within(Affine3A::from_rotation_translation(q, a), |k| k.part(&format!("spoke{i}"), [0.0; 3], |k| { k.tube([0.0; 3], [0.0, (b - a).length(), 0.0], 0.0036, 4, copper.lit(1.2)); }));
    });
    for i in 0..2 {
        k.part(&format!("done{i}"), DONE, |k| {
            hoop(k);
            nave(k);
            for j in 0..SPOKES { let (a, b) = spoke(j); k.tube(a.into(), b.into(), 0.0034, 4, copper.lit(1.1)); }
        });
    }
    // ---- the wire: out of the collar, up through the ring, and down to the nave
    let root = k.part("wire.root", [0.52, 1.16, -0.90], |k| { k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.010, 0.0], [0.013, 0.006], [0.013, 0.018], [0.006, 0.026]], 7, S::STEEL); });
    let end = k.part("wire.end", HUB, |k| { k.tube([0.0, -0.004, -0.002], [0.0, 0.010, 0.0], 0.0045, 5, S::STEEL); });
    for (n, a, b, long, links) in [("wire.a", (root, Vec3::new(0.0, 0.014, 0.0)), (eye, Vec3::ZERO), 2.70f32, 14usize), ("wire.b", (eye, Vec3::ZERO), (end, Vec3::ZERO), 1.60, 9)] {
        let one = long / links as f32;
        let ids: Vec<Id> = (0..links).map(|i| { let q = k.free_bone(format!("{n}.{i}")); k.on(q, |k| { k.tube([0.0, -one * 0.53, 0.0], [0.0, one * 0.53, 0.0], 0.0046, 4, copper.lit(1.2)); }); q }).collect();
        k.joins.push(Join::Cord(Cord { links: ids, a: (a.0, a.1, Vec3::Y), b: (b.0, b.1, Vec3::Y), long, stiff: 0.0, hang: 0.25, chain: false, live: 0.003 }));
    }
}

/// Fourteen bones, a dish they lie in, the cord they are strung on; and the same as one thing that one can swing.
fn strung(k: &mut Bench, brass: Stuff, black: bool) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let [x, y, z] = DISH;
    k.gut(&[(v(1.02, 1.28, 0.80), 0.032), (v(0.84, 1.22, 0.62), 0.026), (v(x, y - 0.07, z), 0.030)], 6, S::IRON);
    k.vessel([x, y - 0.050, z], &[[0.090, 0.0], [0.165, 0.022], [0.190, 0.070]], 0.010, 12, S::ENAMEL, S::ENAMEL.lit(0.8));
    let one = |k: &mut Bench, g: f32| {
        k.loft(&[([0.0, -BONE * 0.46, 0.0], [0.052 * g, 0.046 * g], 2.4), ([0.0, 0.0, 0.0], [0.036 * g, 0.034 * g], 2.2), ([0.0, BONE * 0.46, 0.0], [0.050 * g, 0.044 * g], 2.4)], [0.0, 1.0, 0.0], 8, S::SHELL);
        k.gut(&[(v(0.0, 0.006, 0.014 * g), 0.0105 * g), (v(0.0, -0.004, 0.040 * g), 0.0075 * g), (v(0.0, -0.018, 0.060 * g), 0.0025)], 5, S::SHELL.lit(0.95));
        for s in [-1.0f32, 1.0] { k.gut(&[(v(s * 0.016 * g, 0.006, 0.0), 0.0095 * g), (v(s * 0.044 * g, -0.004, 0.006), 0.0060 * g), (v(s * 0.060 * g, -0.016, 0.010), 0.0020)], 5, S::SHELL.lit(0.95)); }
    };
    for i in 0..BONES { let g = 1.0 - 0.030 * i as f32; let b = k.part(&format!("bone{i}"), [x + 0.05 * (i % 3) as f32 - 0.05, y, z], |k| one(k, g)); k.hers(b, Hers::Shell); }
    // ---- the cord, and at the lower end of it what keeps them on it; at the upper one the ball of a shoulder, for a hand
    let wire = if black { S::COPPER.dyed(0x9FB0BA, 0.45) } else { S::COPPER };
    k.part("cord", STRUNG, |k| { k.tube([0.0, 0.0, 0.0], [0.0, 1.62, 0.0], 0.0065, 6, wire); });
    let tip = k.part("lash.tip", STRUNG, |k| { k.lathe([0.0, -0.040, 0.0], [0.0, 1.0, 0.0], &[[0.004, 0.0], [0.010, 0.012], [0.013, 0.030], [0.017, 0.044], [0.010, 0.052]], 8, brass); });
    let grip = k.part("lash.grip", [STRUNG[0], STRUNG[1] + BONES as f32 * BONE, STRUNG[2]], |k| {
        k.gut(&[(v(0.0, 0.0, 0.0), 0.019), (v(0.0, 0.05, 0.0), 0.021), (v(0.0, 0.17, 0.0), 0.019)], 8, S::HIDE);
        k.lathe([0.0, 0.165, 0.0], [0.0, 1.0, 0.0], &[[0.018, 0.0], [0.040, 0.014], [0.046, 0.040], [0.036, 0.066], [0.012, 0.080]], 10, S::STEEL);
    });
    let ids: Vec<Id> = (0..BONES).map(|i| { let g = 1.0 - 0.030 * i as f32; let q = k.free_bone(format!("lash.{i}")); k.on(q, |k| { k.tube([0.0, -BONE * 0.6, 0.0], [0.0, BONE * 0.6, 0.0], 0.0065, 5, wire); one(k, g); }); k.hers(q, Hers::Shell); q }).collect();
    k.joins.push(Join::Cord(Cord { links: ids, a: (grip, Vec3::ZERO, Vec3::NEG_Y), b: (tip, v(0.0, 0.012, 0.0), Vec3::NEG_Y), long: BONES as f32 * BONE, stiff: 0.25, hang: 0.6, chain: false, live: 0.002 }));
}

/// Two arms, and on each four fingers of bone with a nail of steel.
fn hands(k: &mut Bench, bone: Stuff, brass: Stuff) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.bare = true;
    // ---- where they are hung: from the neck, and from the post
    for (i, f) in FEET.into_iter().enumerate() {
        let f = Vec3::from(f);
        let from = [v(-0.46, 3.46, 0.74), v(1.00, 3.10, 0.84)][i];
        k.gut(&[(from, 0.060), (from.lerp(f, 0.5) + v(0.0, 0.05, 0.0), 0.046), (f + v(0.0, 0.05, 0.02), 0.062)], 8, bone);
    }
    for (i, (n, x)) in [("l", -1.0f32), ("r", 1.0)].into_iter().enumerate() {
        let a = k.arm(n, FEET[i], [180.0, 0.0, 0.0], SIZE, Manner::Bone, Tool::Bare(REACH));
        let tool = k.arms[a].tool;
        k.on(tool, |k| {
            k.loft(&[([0.0, 0.020, 0.0], [0.060, 0.055], 2.2), ([0.0, -0.045, 0.0], [0.088, 0.052], 2.6), ([0.0, -PALM, 0.0], [0.142, 0.050], 3.2)], [0.0, -1.0, 0.0], 9, bone);
            k.tube([-0.078, -PALM, 0.0], [0.078, -PALM, 0.0], 0.017, 7, S::STEEL);
            for j in 0..4 {
                let fx = -0.054 + 0.036 * j as f32;
                let l = [0.178f32, 0.196, 0.192, 0.170][j];
                k.part(&format!("{n}f{j}"), [fx, -PALM, 0.0], |k| {
                    k.tube([-0.013, 0.0, 0.0], [0.013, 0.0, 0.0], 0.0145, 6, brass);
                    k.gut(&[(Vec3::ZERO, 0.0125), (v(0.0, -l * 0.46, -0.030), 0.0100), (v(0.0, -l * 0.78, -0.022), 0.0085), (v(0.0, -l * 0.96, 0.004), 0.0060)], 6, bone);
                    k.gut(&[(v(0.0, -l * 0.94, 0.000), 0.0055), (v(0.0, -l * 1.04, 0.022), 0.0016)], 4, S::BLADE);
                });
            }
        });
        let (at, way) = at_rest(x);
        let inv = k.rest_of(k.arms[a].foot).inverse();
        k.at_home(a, inv.transform_point3(at).into(), inv.transform_vector3(way).into());
    }
    k.bare = false;
}

// ------------------------------------------------------------------------------------------------ what it does by itself

const REACHES: [P3; 2] = [[-1.8, 0.9, -1.8], [1.8, 3.2, 0.3]];
const ACT: f32 = 22.0;
/// The parts that are there only while something is being strung.
pub fn hidden(rig: &Rig) -> Vec<Id> {
    let mut v: Vec<Id> = ["nave", "done0", "done1", "wire.root", "wire.end", "cord", "lash.tip", "lash.grip"].iter().map(|n| rig.bone(n)).collect();
    v.extend((0..SPOKES).map(|i| rig.bone(&format!("spoke{i}"))));
    v.extend((0..BONES).flat_map(|i| [rig.bone(&format!("bone{i}")), rig.bone(&format!("lash.{i}"))]));
    v.extend((0..14).map(|i| rig.bone(&format!("wire.a.{i}"))));
    v.extend((0..9).map(|i| rig.bone(&format!("wire.b.{i}"))));
    v
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, REACHES);
    let b = |x: &str| rig.bone(x);
    let s = n.seed as u64;
    let (c, own) = (n.clock, idle(n));
    let breath = (n.run * TAU / 8.8).sin();
    // ---- its head hangs over what it is at, and listens: a little this way, a little that way
    p.turn(b("swan"), Vec3::X, 2.4 * breath + 3.0 * stir(c * 0.19, s ^ 2) * own);
    p.turn(b("swan"), Vec3::Z, 3.0 * stir(c * 0.15, s ^ 3) * own);
    p.turn(b("swan"), Vec3::Y, 5.0 * stir(c * 0.13, s ^ 4) * own);
    for i in hidden(rig) { p.grow[i as usize] = Vec3::splat(GONE); }
    // ---- its strings are never quite still: whatever is played in the hall goes over them
    for i in 0..12 { let q = s ^ (i as u64 + 41); p.turn(b(&format!("string{i}")), Vec3::Y, 0.05 * stir(c * 9.0, q)); p.slide(b(&format!("string{i}")), Vec3::X * 0.0022 * stir(c * (6.0 + 0.5 * i as f32), q ^ 1)); }
    // ---- eight fingers lie in them, and one after another they lift and lie down again
    for (h, x) in [("l", -1.0f32), ("r", 1.0)] {
        for j in 0..4 { let u = (c * 0.42 + j as f32 * 0.23 + if x > 0.0 { 0.5 } else { 0.0 }).rem_euclid(1.0); let lifts = if u < 0.16 { (u / 0.16 * std::f32::consts::PI).sin() } else { 0.0 }; p.turn(b(&format!("{h}f{j}")), Vec3::X, (14.0 - 16.0 * lifts) * own + 6.0 * (1.0 - own)); }
        let (at, way) = at_rest(x);
        let at = at + Vec3::new(0.012 * stir(c * 0.3, s ^ 12), 0.020 * breath * x + 0.015 * stir(c * 0.23, s ^ 13), 0.0);
        let (a, w) = (Spot::At(at), Way::Dir(way));
        p.reach[rig.arm(h)] = Some(Reach { from: a, to: a, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: x * 90.0, open: 0.0, shake: Vec3::ZERO });
    }
    super::porter_idle::plays(rig, spec, p, n, "harp", ACT, &|q, i| practises(rig, q, i), &|q| notices(rig, q));
    cradle::habit(rig, p, n);
}

/// A finger plucks: it draws back, and lets go at `t`.
pub(super) fn plucks(s: &mut Score, rig: &Rig, left: bool, finger: usize, t: f32, much: f32) {
    let b = rig.bone(&format!("{}f{}", if left { "l" } else { "r" }, finger % 4));
    s.go(b, Dof::RX, t - 0.10, 0.09, 13.0 * much, Ease::Soft);
    s.go(b, Dof::RX, t, 0.05, -20.0 * much, Ease::Out);
    s.go(b, Dof::RX, t + 0.08, 0.22, 0.0, Ease::Soft);
}
/// All four of a hand shut, or open: 0 .. 1.
pub(super) fn closes(s: &mut Score, rig: &Rig, left: bool, t: f32, long: f32, much: f32, e: Ease) {
    for j in 0..4 { s.go(rig.bone(&format!("{}f{j}", if left { "l" } else { "r" })), Dof::RX, t + 0.02 * j as f32, long, 62.0 * much - 24.0 * (1.0 - much), e); }
}
/// What it does to pass the time: it tunes itself, one string after another; plays eight notes, and leaves out the last; takes a hoop off its hook, spins it, and hangs it back; turns the tap.
fn practises(rig: &Rig, s: &mut Score, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")));
    let beat = crate::score::BEAT;
    match (s.dice.below(97) as u64 + i) % 4 {
        0 => {
            // ---- one string after another: plucked, a peg, plucked
            for n in 0..6usize {
                let t = beat * (2.0 + 2.5 * n as f32);
                let q = rig.bone(&format!("string{}", 2 + n));
                let peg = rig.bone(&format!("peg{}", n));
                s.by(&mut r, t, 0.9, Spot::On(q, Vec3::new(0.0, -1.35, -0.05)), Ease::Soft, [0.0, 0.05, -0.06]);
                plucks(s, rig, false, n, t, 1.0);
                s.sound(t, "arm.mill.spoke", Spot::On(q, Vec3::NEG_Y), 0.22, pitch(n) * 0.955);
                s.point(&l, Way::Dir(Vec3::new(0.2, 0.62, 0.72).normalize()), 0.8);
                s.by(&mut l, t + 0.6, 0.9, Spot::On(peg, Vec3::new(0.0, -0.01, -0.05)), Ease::Soft, [0.0, 0.0, -0.06]);
                s.go(peg, Dof::RZ, t + 0.65, 0.35, 34.0, Ease::Oil);
                s.sound(t + 0.8, "arm.mill.squeak", Spot::On(peg, Vec3::ZERO), 0.10, 1.6);
                plucks(s, rig, false, n, t + 1.3, 1.0);
                s.sound(t + 1.3, "arm.mill.spoke", Spot::On(q, Vec3::NEG_Y), 0.24, pitch(n));
            }
            s.home(&mut l, 2.0);
            s.home(&mut r, 2.0);
        }
        1 => {
            // ---- eight notes. The last is left out, and it waits for it
            let first = s.dice.int(0, 4) as usize;
            for n in 0..7usize {
                let t = beat * (3.0 + [0.0f32, 0.5, 1.0, 2.0, 2.5, 3.0, 4.0][n]);
                let q = rig.bone(&format!("string{}", (first + n * 5) % 12));
                plucks(s, rig, n % 2 == 0, n / 2, t, 1.0);
                s.sound(t, "arm.mill.spoke", Spot::On(q, Vec3::NEG_Y), 0.26, pitch(first + n * 3));
            }
            let e = beat * 8.0;
            s.go(rig.bone("rf2"), Dof::RX, e - 0.3, 0.3, 16.0, Ease::Soft);
            s.go(rig.bone("swan"), Dof::RZ, e - 0.2, 0.8, 9.0, Ease::Soft);
            s.go(rig.bone("rf2"), Dof::RX, e + beat * 3.0, 1.2, 0.0, Ease::Soft);
            s.go(rig.bone("swan"), Dof::RZ, e + beat * 3.0, 1.4, 0.0, Ease::Soft);
        }
        2 => {
            // ---- a hoop is held up, spun on one finger, and hung back
            let h = rig.bone("hoop");
            let was = crate::phrases::made_at(rig, h);
            let lies = crate::phrases::lies_in(REACH * 0.92, Vec3::new(0.0, RIM, 0.0), Vec3::new(-0.30, -0.10, 0.95).normalize(), Vec3::X);
            closes(s, rig, false, 1.2, 0.5, 0.0, Ease::Soft);
            s.fetches(rig, &mut r, h, lies, was, 3.2, 2.4, "arm.mill.ring1");
            closes(s, rig, false, 3.1, 0.15, 0.75, Ease::Hit);
            let up = Affine3A::from_translation(Vec3::new(0.52, 2.10, -0.10));
            s.carries(rig, &mut r, lies, up, 6.0, 2.2, Ease::Soft, [0.0, 0.2, -0.3]);
            for n in 0..5 { let t = beat * (6.0 + n as f32); plucks(s, rig, false, n, t, 0.5); s.sound(t, "arm.mill.ring3", Spot::On(h, Vec3::ZERO), 0.12, 1.3 + 0.08 * n as f32); }
            s.puts_back(rig, &mut r, h, lies, was, 15.4, 2.8, "arm.mill.ring1");
            closes(s, rig, false, 15.4, 0.3, 0.0, Ease::Out);
            s.home(&mut r, 2.2);
            closes(s, rig, false, 16.6, 0.8, 0.40, Ease::Soft);
        }
        _ => {
            // ---- the tap: a quarter to the left. One drop. It listens after it
            let p = crate::shapes::curve(&NECK.map(Vec3::from), 22);
            let at = p[13] + Vec3::new(0.0, 0.0, -0.16);
            s.point(&l, Way::Dir(Vec3::new(0.1, 0.70, 0.70).normalize()), 1.2);
            s.by(&mut l, 3.0, 2.0, Spot::At(at), Ease::Soft, [0.0, 0.0, -0.2]);
            for (t, d) in [(3.4f32, 60.0f32), (5.0, 0.0)] { l.t = l.t.max(t); s.roll(&l, -90.0 + d, 0.5, Ease::Soft); s.sound(t + 0.2, "arm.mill.squeak", Spot::At(at), 0.14, 1.2); }
            s.fx(4.0, 0.3, Fx::Water, Spot::At(at - Vec3::Y * 0.05), [0.0, -1.0, 0.0], 0.25);
            s.sound(4.9, "arm.mill.drip_big", Spot::At(Vec3::new(at.x, 0.1, at.z)), 0.30, 1.3);
            s.go(rig.bone("swan"), Dof::RX, 4.8, 0.4, 12.0, Ease::Soft);
            s.go(rig.bone("swan"), Dof::RX, 7.0, 1.2, 0.0, Ease::Soft);
            l.t = l.t.max(6.4);
            s.home(&mut l, 2.0);
        }
    }
}
/// Somebody comes: eight fingers lie flat on the strings, and there is no sound any more. The head comes round.
fn notices(rig: &Rig, s: &mut Score) {
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    for (h, x) in [("l", -1.0f32), ("r", 1.0)] {
        let mut a = s.hand(rig.arm(h));
        s.leaves(a.arm, 0.4);
        let (at, way) = at_rest(x);
        s.point(&a, Way::Dir(way), 0.3);
        s.by(&mut a, 0.5, 0.4, Spot::At(at + Vec3::Z * 0.06), Ease::Snap, [0.0; 3]);
        for j in 0..4 { s.go(rig.bone(&format!("{h}f{j}")), Dof::RX, 0.1 + 0.02 * j as f32, 0.25, 18.0, Ease::Snap); }
        a.t = 6.0;
        s.by(&mut a, 7.4, 1.2, Spot::At(at), Ease::Soft, [0.0; 3]);
    }
    s.sound(0.4, "arm.mill.felt", Spot::At(Vec3::new(0.0, 2.4, 0.6)), 0.20, 1.2);
    s.heeds(rig.bone("swan"), 1.2, 1.4, Some(you), 52.0, 20.0);
    s.end(12.0);
}
