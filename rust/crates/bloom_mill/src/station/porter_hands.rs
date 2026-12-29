//! The porter's arms: eight of them, that did not grow on one person, and the gloves on them. How they are made; how a glove is shut, finger by finger; and how a thing lies in it,
//! whatever it is, from a needle to a sack.
//!
//! A glove is measured from its wrist: its fingers go down (-y), its palm looks to the front (-z), its thumb is at the side of whoever's hand it was. How it stands in the room does
//! not depend on where its shoulder is (`Rig::shortest`): so whoever writes a score can say beforehand how a thing will lie in it, and lay it down as it ought to lie.

use super::*;
use crate::kit::{Id, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::Arm;
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};

const COTTON: Ramp = [0x5C574E, 0x8A857B, 0xB0ABA1, 0xCDC9BF, 0xE2DFD7, 0xF4F2EC];
const GRIME: Ramp = [0x2E2A24, 0x474138, 0x635B4F, 0x807768, 0x9C9282, 0xB5AC9B];
const CLOTH: Ramp = [0x1C0A0C, 0x320F12, 0x4F171A, 0x6E2223, 0x8E3230, 0xAC4B43];
const SERGE: Ramp = [0x0C0D12, 0x14161D, 0x1F222B, 0x2D313B, 0x3D424D, 0x545A66];
const TICKING: Ramp = [0x1B2430, 0x2C3A4C, 0x46586E, 0x667B93, 0x8FA2B6, 0xB9C6D2];
const DRILL: Ramp = [0x2A2A1E, 0x40402E, 0x5A5A42, 0x757458, 0x918F70, 0xAEAB8C];
const INK: Stuff = Stuff::new([0x0E1830, 0x162648, 0x203764, 0x2C4C84, 0x4069A8, 0x6890C4], Weave::Cast).run(0.0).polish(0.1);
const PRINT: Ramp = [0x2B1A24, 0x452A3A, 0x634055, 0x845A73, 0xA67C93, 0xC7A3B5];

const fn cloth(r: Ramp) -> Stuff {
    Stuff::new(r, Weave::Cast).run(0.1).polish(0.03).edge(0.4).grain(0.55)
}
/// What a glove is made of: it was white once.
pub fn cotton(black: bool) -> Stuff {
    Stuff::new(COTTON, Weave::Cast).into(GRIME, if black { 0.16 } else { 0.08 }, 3.0).run(0.12).polish(0.05).edge(0.45).grain(0.35)
}
fn soiled() -> Stuff {
    Stuff::new(COTTON, Weave::Cast).into(GRIME, 0.46, 2.5).run(0.1).polish(0.05).edge(0.3).grain(0.4)
}
/// The cloth his tunic is of, and his sleeves.
pub fn livery(s: &Spec) -> Stuff {
    if s.house == 1 { cloth(SERGE).polish(0.12) } else { [cloth(CLOTH), cloth([0x0E1712, 0x17261D, 0x24392C, 0x35503F, 0x4B6A56, 0x688872]), cloth([0x0E1220, 0x18203A, 0x26315A, 0x384778, 0x506096, 0x7080B2])][s.variant as usize % 3] }
}

/// Whose arm it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// his own: the tunic's sleeve all the way down, with braid
    His,
    /// somebody's who served at table: a black sleeve, puffed at the shoulder, and a starched cuff
    Maid,
    /// somebody's who lifted things: iron, and thick
    Docker,
    /// somebody's who sat at a desk: pinstripe, a garter, a link in the cuff
    Clerk,
    /// somebody's who sang: a sleeve with flowers on it, faded
    Singer,
    /// somebody's who had been at sea: rings of blue and white
    Sailor,
    /// somebody's of whom there was no more left than that: rods and cords
    Nobody,
}

/// How long each is, from shoulder to elbow and from there to the wrist; and how far from the wrist it takes hold.
pub const RING: [f32; 2] = [1.09, 1.04];
pub const OWN: [f32; 2] = [1.24, 1.20];
pub const HOLD: f32 = 0.13;

/// The names of its fingers: the first beside the thumb, then on to the little one, the thumb last.
pub fn finger(name: &str, i: usize) -> [String; 2] {
    [format!("{name}.f{i}"), format!("{name}.f{i}a")]
}

/// An arm on whatever is being made just now, its shoulder here, hanging from it (or standing on it, as `deg` says). `right`: it was somebody's right. Says which arm it is.
#[allow(clippy::too_many_arguments)]
pub fn arm(k: &mut Bench, s: &Spec, name: &str, at: P3, deg: P3, long: [f32; 2], whose: Whose, right: bool) -> usize {
    let (l1, l2) = (long[0], long[1]);
    let (lift, lead) = (0.07, 0.01);
    let side = if right { 1.0 } else { -1.0 };
    let foot = k.bone_r(&format!("{name}.foot"), at, deg);
    let part = |k: &mut Bench, on: Id, what: &str, at: P3| k.on(on, |k| k.bone(&format!("{name}.{what}"), at));
    let upper = part(k, foot, "upper", [0.0, lift, -lead]);
    let fore = part(k, upper, "fore", [0.0, l1, 0.0]);
    let wrist = part(k, fore, "wrist", [0.0, l2, 0.0]);
    let tool = part(k, wrist, "tool", [0.0; 3]);
    let black = s.house == 1;
    let (brass, bone) = if black { (S::STEEL, S::BLACK_IRON) } else { (S::BRASS, S::BONE) };
    k.on(foot, |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.030, -0.035], [0.052, -0.015], [0.052, 0.018], [0.034, 0.034]], 8, S::IRON);
        for x in [-1.0f32, 1.0] { k.cube([x * 0.044, 0.050, -lead], [0.020, 0.075, 0.058], brass); }
    });
    k.on(upper, |k| over(k, l1, whose, s, brass, bone));
    k.on(fore, |k| under(k, l2, whose, s, brass, bone));
    k.on(wrist, |k| { k.lathe([0.0, 0.030, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.031, 0.012], [0.031, 0.044], [0.022, 0.058]], 7, S::IRON); });
    let big = match whose { Whose::Docker => 1.24, Whose::Maid | Whose::Singer => 0.94, Whose::His => 1.10, _ => 1.0 };
    glove(k, name, tool, side, big, black, whose);
    let all = l1 + l2;
    let hangs = k.rest_of(foot).transform_vector3(Vec3::Y).y < -0.5;
    let home = if hangs { (Vec3::new(0.0, all * 0.84, 0.26), Vec3::new(0.0, 1.0, 0.06).normalize()) } else { (Vec3::new(0.0, -all * 0.62, -0.45), Vec3::new(0.0, -1.0, -0.12).normalize()) };
    k.arms.push(Arm { name: name.into(), foot, upper, fore, wrist, tool, lift, lead, l1, l2, l3: HOLD * big, bend: 1.0, fingers: vec![], home, free: false });
    k.shortest.push(k.arms.len() - 1);
    k.arms.len() - 1
}

/// Rings of brass where one arm ends and what it has been made longer with begins, and what draws it.
fn splint(k: &mut Bench, a: f32, b: f32, r: f32, brass: Stuff, bone: Stuff) {
    k.tube([0.0, a, 0.0], [0.0, b, 0.0], r * 0.52, 6, S::ROD);
    k.lathe([0.0, a - 0.012, 0.0], [0.0, 1.0, 0.0], &[[r * 1.06, 0.0], [r * 1.18, 0.014], [r * 1.18, 0.044], [r * 0.70, 0.062]], 8, brass);
    k.lathe([0.0, b + 0.012, 0.0], [0.0, -1.0, 0.0], &[[r * 1.06, 0.0], [r * 1.18, 0.014], [r * 1.18, 0.044], [r * 0.70, 0.062]], 8, brass);
    for i in 0..3 {
        let q = i as f32 / 3.0 * std::f32::consts::TAU + 0.6;
        let p = |y: f32, f: f32| Vec3::new(q.cos() * r * f, y, q.sin() * r * f);
        k.gut(&[(p(a + 0.03, 1.0), 0.006), (p(a + (b - a) * 0.45, 1.30), 0.012), (p(b - 0.03, 1.0), 0.006)], 5, if i == 0 { bone } else { S::SINEW });
    }
}
/// The elbow, or the shoulder: a ball with a pin through it.
fn ball(k: &mut Bench, y: f32, r: f32, m: Stuff) {
    k.lathe([0.0, y - r, 0.0], [0.0, 1.0, 0.0], &[[r * 0.45, 0.0], [r * 0.92, r * 0.5], [r, r], [r * 0.92, r * 1.5], [r * 0.45, r * 2.0]], 8, m);
    k.tube([-r * 1.10, y, 0.0], [r * 1.10, y, 0.0], r * 0.38, 6, S::STEEL);
}
/// Shoulder to elbow.
fn over(k: &mut Bench, l: f32, whose: Whose, s: &Spec, brass: Stuff, bone: Stuff) {
    let shell = S::SHELL.run(0.3);
    let loft = |k: &mut Bench, v: &[(f32, f32, f32)], m: Stuff| { let q: Vec<(P3, [f32; 2], f32)> = v.iter().map(|(y, w, d)| ([0.0, *y, 0.0], [*w, *d], 2.4)).collect(); k.loft(&q, [0.0, 1.0, 0.0], 8, m); };
    match whose {
        Whose::His => {
            let m = livery(s);
            loft(k, &[(-0.05, 0.10, 0.11), (0.02, 0.165, 0.165), (0.12, 0.170, 0.165), (0.34, 0.135, 0.130), (0.66, 0.112, 0.108), (l - 0.10, 0.104, 0.104), (l - 0.02, 0.120, 0.112)], m);
            // (a crease on the outside, where it has been ironed for years)
            k.gut(&[(Vec3::new(0.0, 0.10, 0.080), 0.004), (Vec3::new(0.0, 0.50, 0.062), 0.005), (Vec3::new(0.0, l - 0.08, 0.052), 0.004)], 4, m.lit(1.35));
        }
        Whose::Maid => {
            let m = cloth(SERGE);
            ball(k, 0.0, 0.040, S::IRON);
            loft(k, &[(0.0, 0.070, 0.070), (0.05, 0.170, 0.170), (0.12, 0.185, 0.185), (0.20, 0.120, 0.120), (0.30, 0.092, 0.092), (0.46, 0.082, 0.082)], m);
            k.lathe([0.0, 0.445, 0.0], [0.0, 1.0, 0.0], &[[0.043, 0.0], [0.050, 0.006], [0.050, 0.034], [0.040, 0.040]], 9, cotton(false));
            loft(k, &[(0.46, 0.062, 0.062), (0.60, 0.056, 0.056)], shell);
            splint(k, 0.60, l - 0.04, 0.030, brass, bone);
        }
        Whose::Docker => {
            ball(k, 0.0, 0.056, S::BLACK_IRON);
            loft(k, &[(0.03, 0.110, 0.120), (0.12, 0.165, 0.165), (0.40, 0.150, 0.150), (0.58, 0.112, 0.118)], S::WARNING.rust(0.34, 6.0));
            k.tube([0.062, 0.08, 0.045], [0.046, 0.72, 0.040], 0.016, 6, S::ROD);
            k.tube([0.062, 0.08, 0.045], [0.052, 0.42, 0.042], 0.024, 6, S::IRON);
            loft(k, &[(0.58, 0.085, 0.090), (l - 0.03, 0.078, 0.080)], S::BLACK_IRON);
        }
        Whose::Clerk => {
            let m = cloth([0x15161A, 0x212329, 0x30333B, 0x43474F, 0x595D66, 0x767B84]).weave(Weave::Ribs(3));
            ball(k, 0.0, 0.040, S::IRON);
            loft(k, &[(0.0, 0.085, 0.090), (0.06, 0.145, 0.140), (0.30, 0.120, 0.116), (0.64, 0.100, 0.098)], m);
            // a garter, so that the cuff should not get into the ink
            k.lathe([0.0, 0.50, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.060, 0.008], [0.060, 0.026], [0.055, 0.034]], 9, S::ENAMEL_RED);
            splint(k, 0.64, l - 0.04, 0.032, brass, bone);
        }
        Whose::Singer => {
            let m = cloth(PRINT);
            ball(k, 0.0, 0.040, S::IRON);
            loft(k, &[(0.0, 0.075, 0.075), (0.07, 0.150, 0.150), (0.26, 0.125, 0.125), (0.36, 0.150, 0.150), (0.39, 0.165, 0.165)], m);
            loft(k, &[(0.34, 0.066, 0.066), (0.70, 0.056, 0.056)], shell);
            splint(k, 0.70, l - 0.04, 0.029, brass, bone);
        }
        Whose::Sailor => {
            ball(k, 0.0, 0.042, S::IRON);
            let m = cloth(TICKING);
            for i in 0..6 { let y = 0.02 + 0.085 * i as f32; let w = 0.138 - 0.006 * i as f32; loft(k, &[(y, w, w), (y + 0.085, w - 0.006, w - 0.006)], if i % 2 == 0 { m } else { cotton(false).lit(0.8) }); }
            splint(k, 0.53, l - 0.04, 0.036, brass, bone);
        }
        Whose::Nobody => {
            ball(k, 0.0, 0.040, S::BLACK_IRON);
            k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.040), (Vec3::new(0.0, 0.16, 0.0), 0.030), (Vec3::new(0.0, 0.50, 0.012), 0.021), (Vec3::new(0.0, l - 0.05, 0.0), 0.034)], 7, bone);
            for (x, z) in [(0.030f32, 0.026f32), (-0.034, 0.018), (0.004, -0.036)] { k.gut(&[(Vec3::new(x, 0.05, z), 0.006), (Vec3::new(x * 1.6, l * 0.42, z * 1.6), 0.013), (Vec3::new(x, l - 0.06, z), 0.005)], 5, S::SINEW); }
            k.gut(&[(Vec3::new(0.046, 0.10, -0.02), 0.007), (Vec3::new(0.060, l * 0.5, -0.03), 0.007), (Vec3::new(0.040, l - 0.08, -0.02), 0.007)], 5, S::COPPER);
        }
    }
    ball(k, l, if whose == Whose::Docker { 0.062 } else { 0.044 }, if whose == Whose::Docker { S::BLACK_IRON } else { S::IRON });
}
/// Elbow to wrist.
fn under(k: &mut Bench, l: f32, whose: Whose, s: &Spec, brass: Stuff, bone: Stuff) {
    let shell = S::SHELL.run(0.3);
    let loft = |k: &mut Bench, v: &[(f32, f32, f32)], m: Stuff| { let q: Vec<(P3, [f32; 2], f32)> = v.iter().map(|(y, w, d)| ([0.0, *y, 0.0], [*w, *d], 2.4)).collect(); k.loft(&q, [0.0, 1.0, 0.0], 8, m); };
    let cuff = |k: &mut Bench, y: f32, r: f32, m: Stuff| { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[r * 0.92, 0.0], [r * 1.08, 0.008], [r, 0.082], [r * 0.90, 0.088]], 9, m); };
    match whose {
        Whose::His => {
            let m = livery(s);
            loft(k, &[(0.02, 0.112, 0.108), (0.20, 0.100, 0.098), (0.70, 0.088, 0.086), (l - 0.17, 0.086, 0.084)], m);
            // the cuff of it, turned back; three buttons, and braid
            k.lathe([0.0, l - 0.20, 0.0], [0.0, 1.0, 0.0], &[[0.046, 0.0], [0.058, 0.006], [0.055, 0.13], [0.046, 0.14]], 10, m.lit(0.72));
            for y in [l - 0.185, l - 0.085] { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.061, 0.004], [0.060, 0.013], [0.054, 0.017]], 10, brass); }
            for i in 0..3 { k.lathe([0.0, l - 0.165 + 0.034 * i as f32, 0.052], [0.0, 0.0, 1.0], &[[0.012, 0.0], [0.013, 0.008], [0.004, 0.014]], 6, brass); }
            cuff(k, l - 0.085, 0.040, cotton(false));
        }
        Whose::Maid => {
            splint(k, 0.05, 0.46, 0.028, brass, bone);
            loft(k, &[(0.46, 0.056, 0.056), (0.62, 0.062, 0.062), (l - 0.04, 0.048, 0.048)], shell);
            cuff(k, l - 0.16, 0.040, cotton(false));
            k.lathe([0.030, l - 0.12, 0.034], [0.6, 0.0, 0.7], &[[0.007, 0.0], [0.008, 0.008], [0.003, 0.012]], 5, S::BONE);
        }
        Whose::Docker => {
            loft(k, &[(0.05, 0.100, 0.104), (0.22, 0.140, 0.142), (0.60, 0.118, 0.120), (l - 0.05, 0.090, 0.090)], S::BLACK_IRON);
            loft(k, &[(0.26, 0.152, 0.152), (0.40, 0.146, 0.146)], S::HAZARD);
            for x in [-1.0f32, 1.0] { k.tube([x * 0.050, 0.08, -0.05], [x * 0.040, 0.74, -0.045], 0.013, 6, S::ROD); }
            k.lathe([0.0, l - 0.13, 0.0], [0.0, 1.0, 0.0], &[[0.048, 0.0], [0.058, 0.010], [0.058, 0.060], [0.044, 0.070]], 8, S::STEEL);
        }
        Whose::Clerk => {
            splint(k, 0.05, 0.40, 0.030, brass, bone);
            let m = cloth([0x15161A, 0x212329, 0x30333B, 0x43474F, 0x595D66, 0x767B84]).weave(Weave::Ribs(3));
            loft(k, &[(0.40, 0.092, 0.090), (0.70, 0.086, 0.084), (l - 0.14, 0.082, 0.080)], m);
            cuff(k, l - 0.17, 0.038, cotton(false));
            k.lathe([0.036, l - 0.13, 0.0], [1.0, 0.0, 0.0], &[[0.009, 0.0], [0.011, 0.007], [0.005, 0.011]], 6, brass);
        }
        Whose::Singer => {
            splint(k, 0.05, 0.42, 0.028, brass, bone);
            loft(k, &[(0.42, 0.056, 0.056), (0.60, 0.060, 0.060), (l - 0.03, 0.046, 0.046)], shell);
            // a bracelet nobody has thought of taking off
            for i in 0..8 { let a = i as f32 / 8.0 * std::f32::consts::TAU; k.lathe([a.cos() * 0.031, l - 0.155 + 0.006 * (i % 3) as f32, a.sin() * 0.031], [a.cos(), 0.0, a.sin()], &[[0.009, -0.002], [0.011, 0.004], [0.004, 0.010]], 5, if i % 2 == 0 { S::ENAMEL_GREEN } else { brass }); }
        }
        Whose::Sailor => {
            loft(k, &[(0.05, 0.066, 0.066), (0.20, 0.090, 0.088), (0.44, 0.076, 0.074)], shell);
            // what was painted on it: an anchor
            for (a, b) in [([0.0f32, 0.19f32], [0.0f32, 0.32f32]), ([-0.022, 0.30], [0.022, 0.30]), ([-0.024, 0.205], [0.0, 0.185]), ([0.024, 0.205], [0.0, 0.185])] { k.beam([a[0], a[1], 0.0445], [b[0], b[1], 0.0445], 0.008, 0.008, INK); }
            splint(k, 0.44, l - 0.06, 0.034, brass, bone);
        }
        Whose::Nobody => {
            for x in [-0.014f32, 0.014] { k.gut(&[(Vec3::new(x, 0.03, 0.0), 0.020), (Vec3::new(x * 1.3, l * 0.30, 0.004), 0.013), (Vec3::new(x * 1.2, l * 0.70, 0.0), 0.012), (Vec3::new(x, l - 0.03, 0.0), 0.016)], 6, bone); }
            for (x, z) in [(0.030f32, 0.016f32), (-0.030, 0.020), (0.0, -0.030), (0.016, -0.024)] { k.gut(&[(Vec3::new(x, 0.05, z), 0.005), (Vec3::new(x * 1.7, l * 0.36, z * 1.7), 0.011), (Vec3::new(x * 0.8, l - 0.05, z * 0.8), 0.004)], 5, S::SINEW); }
            k.lathe([0.0, l * 0.52, 0.0], [0.0, 1.0, 0.0], &[[0.024, 0.0], [0.030, 0.006], [0.030, 0.020], [0.024, 0.026]], 7, brass);
        }
    }
}

/// The glove itself, on its wrist. `side` 1: a right one.
fn glove(k: &mut Bench, name: &str, tool: Id, side: f32, g: f32, black: bool, whose: Whose) {
    let m = cotton(black);
    let tip = soiled();
    k.on(tool, |k| {
        // the hem, turned down; and a button on the inside of the wrist
        k.lathe([0.0, 0.040 * g, 0.0], [0.0, -1.0, 0.0], &[[0.034 * g, 0.0], [0.045 * g, 0.004], [0.045 * g, 0.016], [0.036 * g, 0.022], [0.034 * g, 0.056 * g]], 9, m);
        k.lathe([0.0, 0.006, -0.032 * g], [0.0, 0.0, -1.0], &[[0.007, -0.004], [0.008, 0.003], [0.003, 0.006]], 5, S::BONE);
        // the palm
        k.loft(&[([0.0, 0.006 * g, 0.0], [0.066 * g, 0.056 * g], 2.2), ([0.0, -0.035 * g, 0.0], [0.090 * g, 0.050 * g], 2.6), ([0.0, -0.085 * g, 0.0], [0.100 * g, 0.042 * g], 2.9), ([0.0, -0.116 * g, 0.0], [0.096 * g, 0.032 * g], 3.0)], [0.0, -1.0, 0.0], 10, m);
        // three darts on the back of it
        for x in [-0.026f32, 0.0, 0.026] { k.gut(&[(Vec3::new(x * 0.8, -0.030, 0.0235) * g, 0.0022 * g), (Vec3::new(x, -0.070, 0.0225) * g, 0.0036 * g), (Vec3::new(x * 1.05, -0.104, 0.0170) * g, 0.0022 * g)], 4, tip.lit(0.72)); }
        // the ball of the thumb
        k.gut(&[(Vec3::new(side * 0.018, -0.016, -0.012) * g, 0.020 * g), (Vec3::new(side * 0.040, -0.046, -0.014) * g, 0.021 * g)], 7, m);
    });
    for i in 0..4 {
        // (the first is at the side of the thumb)
        let x = side * (0.036 - 0.024 * i as f32) * g;
        let (long, r) = ([0.096f32, 0.106, 0.099, 0.080][i] * g, [0.0128f32, 0.0130, 0.0126, 0.0114][i] * g);
        let [a, b] = finger(name, i);
        // (somebody lost the end of one of them, and nobody has taken the glove in)
        let short = whose == Whose::Sailor && i == 2;
        let f = k.on(tool, |k| k.part(&a, [x, -0.110 * g, 0.0], |k| { k.gut(&[(Vec3::Y * r * 0.6, r * 0.92), (Vec3::NEG_Y * long * 0.24, r), (Vec3::NEG_Y * long * 0.48, r * 0.96)], 5, m); }));
        k.on(f, |k| { k.part(&b, [0.0, -long * 0.48, 0.0], |k| {
            if short { k.gut(&[(Vec3::Y * r * 0.4, r * 0.90), (Vec3::new(0.0, -long * 0.12, 0.0), r * 0.80), (Vec3::new(0.003, -long * 0.34, 0.010), r * 0.52), (Vec3::new(0.006, -long * 0.44, 0.022), r * 0.36)], 5, tip); }
            else { k.gut(&[(Vec3::Y * r * 0.4, r * 0.92), (Vec3::new(0.0, -long * 0.26, -r * 0.10), r * 0.92), (Vec3::new(0.0, -long * 0.46, -r * 0.42), r * 0.82), (Vec3::new(0.0, -long * 0.53, -r * 0.62), r * 0.40)], 5, tip); }
        }); });
    }
    // the thumb comes round to meet them: about an axis of its own
    let from = Vec3::new(side * 0.62, -0.74, -0.24).normalize();
    let to = Vec3::new(-side * 0.16, -0.70, -0.70).normalize();
    let n = (to - from * from.dot(to)).normalize();
    let q = Mat3::from_cols(from.cross(n), -from, -n);
    let [a, b] = finger(name, 4);
    let (long, r) = (0.092 * g, 0.0150 * g);
    let f = k.on(tool, |k| k.within(Affine3A::from_mat3_translation(q, Vec3::new(side * 0.040, -0.046, -0.014) * g), |k| k.part(&a, [0.0; 3], |k| { k.gut(&[(Vec3::Y * r * 0.4, r), (Vec3::NEG_Y * long * 0.26, r * 0.98), (Vec3::NEG_Y * long * 0.52, r * 0.90)], 6, m); })));
    k.on(f, |k| { k.part(&b, [0.0, -long * 0.52, 0.0], |k| { k.gut(&[(Vec3::Y * r * 0.4, r * 0.88), (Vec3::new(0.0, -long * 0.24, -r * 0.10), r * 0.88), (Vec3::new(0.0, -long * 0.42, -r * 0.40), r * 0.72), (Vec3::new(0.0, -long * 0.48, -r * 0.52), r * 0.36)], 6, tip); }); });
}

// ------------------------------------------------------------------------------------------------ how a glove is shut

/// How far each finger is bent, at its root and in the middle, in degrees; the first is the one beside the thumb, the last the thumb.
pub type Shape = [[f32; 2]; 5];
pub const FLAT: Shape = [[2.0, 3.0], [0.0, 2.0], [2.0, 3.0], [5.0, 5.0], [4.0, 2.0]];
/// As it hangs when nothing is asked of it.
pub const REST: Shape = [[14.0, 20.0], [20.0, 26.0], [25.0, 30.0], [30.0, 34.0], [16.0, 14.0]];
pub const FIST: Shape = [[78.0, 98.0], [80.0, 100.0], [80.0, 98.0], [78.0, 94.0], [74.0, 44.0]];
/// Wide open: about to have something.
pub const WIDE: Shape = [[-14.0, 6.0], [-10.0, 6.0], [-8.0, 6.0], [-8.0, 10.0], [-18.0, 0.0]];
/// Round a strap, or a handle.
pub const HOOKED: Shape = [[34.0, 104.0], [34.0, 106.0], [36.0, 104.0], [38.0, 100.0], [20.0, 20.0]];
/// A saucer: for whatever is laid in it.
pub const SAUCER: Shape = [[12.0, 14.0], [10.0, 14.0], [12.0, 16.0], [16.0, 20.0], [2.0, 8.0]];
/// One finger, and the others have nothing to do with it.
pub const POINTS: Shape = [[2.0, 4.0], [68.0, 90.0], [76.0, 94.0], [78.0, 92.0], [66.0, 40.0]];
/// Two fingers and a thumb, and the little one stays away from it: how thick what they have is.
pub fn pinch(thick: f32) -> Shape {
    let k = (thick / 0.05).clamp(0.0, 1.0);
    [[54.0 - 14.0 * k, 54.0 - 10.0 * k], [54.0 - 12.0 * k, 52.0 - 10.0 * k], [34.0, 34.0], [10.0, 14.0], [56.0 - 20.0 * k, 26.0]]
}
/// All of them round something, from above: how wide it is.
pub fn claw(wide: f32) -> Shape {
    const T: [[f32; 5]; 6] = [[0.02, 66.0, 50.0, 82.0, 40.0], [0.05, 48.0, 58.0, 72.0, 34.0], [0.08, 30.0, 68.0, 54.0, 26.0], [0.11, 14.0, 72.0, 30.0, 20.0], [0.15, 8.0, 56.0, 10.0, 16.0], [0.20, 2.0, 38.0, 0.0, 12.0]];
    let i = T.iter().position(|q| q[0] >= wide).unwrap_or(T.len() - 1).max(1);
    let (a, b) = (T[i - 1], T[i]);
    let k = ((wide - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let v = |n: usize| a[n] + (b[n] - a[n]) * k;
    [[v(1), v(2)], [v(1) - 1.0, v(2) + 2.0], [v(1) + 1.0, v(2)], [v(1) + 4.0, v(2) - 3.0], [v(3), v(4)]]
}

// ------------------------------------------------------------------------------------------------ how a thing lies in it

/// A thing as it lies on a table by itself: how it is turned for that, and how high it is then. What is long and would fall over lies on its side.
pub fn laid(q: &Thing) -> (Quat, f32) {
    let s = q.size;
    let falls = !matches!(q.sort, sort::BOTTLE | sort::STUFF | sort::BAG | sort::SOMEBODY | sort::FOOD) && s[1] > 1.5 * s[0].max(s[2]);
    if !falls { (Quat::IDENTITY, s[1]) } else if s[2] <= s[0] { (Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), s[2]) } else { (Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), s[0]) }
}
/// How it is held up to be seen: on edge, if it is flat; else as it stands.
pub fn upright(q: &Thing) -> Quat {
    if is_flat(q) { Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY }
}
fn is_flat(q: &Thing) -> bool {
    let s = q.size;
    s[1] <= 0.055 && s[1] < 0.35 * s[0].min(s[2])
}
/// Which way a glove has hold of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way_ {
    /// by its edge, between two fingers and the thumb; it hangs from them
    Edge,
    /// from above, all the fingers round it
    Over,
    /// by the middle, for whatever is long: it lies across the palm
    Bar,
    /// by what it is carried by
    Handle,
}
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub way: Way_,
    /// how the thing lies, measured from the glove
    pub lies: Affine3A,
    /// the glove when it has it, and just before
    pub shut: Shape,
    pub open: Shape,
}
/// How a glove takes hold of that. `side` 1: a right one; `big`: how large a glove. `turn`: from which side, in quarters of a turn about what is upright in it (an edge has two sides only).
pub fn grip(q: &Thing, side: f32, big: f32, turn: usize) -> Grip {
    use std::f32::consts::{FRAC_PI_2, PI};
    let s = Vec3::from(q.size).max(Vec3::splat(0.004));
    let thin = s.x.min(s.z);
    let long = s.y > 0.30 && s.y > 2.0 * s.x.max(s.z) && !matches!(q.sort, sort::BOTTLE | sort::STUFF | sort::BAG);
    let half = if turn % 2 == 1 { PI } else { 0.0 };
    if q.sort == sort::BAG {
        let r = Quat::from_rotation_y(FRAC_PI_2 * turn as f32);
        return Grip { way: Way_::Handle, lies: Affine3A::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2) * r, Vec3::new(0.0, -0.125, -0.052 - s.y * 0.5) * Vec3::new(1.0, big, 1.0)), shut: HOOKED, open: claw(0.11) };
    }
    if long && thin > 0.05 {
        // its own length across the palm, and what is thinnest of it between the palm and the fingers
        let m = if s.z <= s.x { Mat3::from_cols(Vec3::NEG_Y, Vec3::X, Vec3::Z) } else { Mat3::from_cols(Vec3::Z, Vec3::X, Vec3::Y) };
        let r = Quat::from_rotation_z(half) * Quat::from_mat3(&m);
        let w = thin.min(0.12);
        return Grip { way: Way_::Bar, lies: Affine3A::from_rotation_translation(r, Vec3::new(0.0, -0.105 * big, -0.026 * big - thin * 0.5)), shut: claw(w), open: claw((w + 0.07).min(0.20)) };
    }
    if thin <= 0.052 || is_flat(q) {
        let (d, high, thick) = if is_flat(q) { (Quat::from_rotation_x(FRAC_PI_2), s.z, s.y) } else if s.z <= s.x { (Quat::IDENTITY, s.y, s.z) } else { (Quat::from_rotation_y(-FRAC_PI_2), s.y, s.x) };
        let over = (high * 0.42).min(0.038);
        return Grip { way: Way_::Edge, lies: Affine3A::from_rotation_translation(Quat::from_rotation_y(half) * d, Vec3::new(side * 0.026 * big, -0.122 * big - high * 0.5 + over, -0.076 * big)), shut: pinch(thick), open: pinch(thick + 0.05).map(|f| [f[0] - 14.0, f[1] - 8.0]) };
    }
    // (what is wider than a hand is had by what sticks out at the top of it)
    let wide = if thin > 0.17 { 0.09 } else { thin };
    let r = Quat::from_rotation_y(FRAC_PI_2 * turn as f32 + if s.x < s.z { FRAC_PI_2 } else { 0.0 });
    let deep = if thin > 0.17 { -0.030 } else { 0.0 };
    Grip { way: Way_::Over, lies: Affine3A::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2) * r, Vec3::new(0.0, -0.106 * big, -0.026 * big - s.y * 0.5 - deep)), shut: claw(wide), open: claw((wide + 0.06).min(0.20)) }
}

// ------------------------------------------------------------------------------------------------ how it stands in the room

/// Which way a glove points that stands like that, and how far it has to be turned about it (`Rig::shortest`).
pub fn aim(q: Quat) -> (Vec3, f32) {
    let d = (q * Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
    let plain = Mat3::from_quat(Quat::from_rotation_arc(Vec3::NEG_Z, d)) * Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y);
    let (p, x) = (plain * Vec3::X, q * Vec3::X);
    (d, p.cross(x).dot(d).atan2(p.dot(x)).to_degrees())
}
/// A glove whose fingers go that way and whose palm looks as nearly as it can that way.
pub fn stands(fingers: Vec3, palm: Vec3) -> Quat {
    let y = -fingers.normalize_or(Vec3::NEG_Y);
    let z = -(palm - y * palm.dot(y)).normalize_or(if y.y.abs() < 0.9 { Vec3::NEG_Y } else { Vec3::NEG_Z });
    let x = y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}
