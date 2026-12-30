//! The Customer. A lay figure of black iron with an egg of smooth steel for a head, a felt hat, a good coat, grey gloves. It stands in the machines in which something is tried that has been made of somebody, and tries it: it
//! goes up the stair with the stick, it loses the thimble, it rings at the door. It says nothing. It is quiet, correct and never tired, and it has all the time in the world. When it has done, a card rises out of its
//! breast pocket: THANK YOU, or AGAIN.
//!
//! It is a part of whatever machine it stands in ([`build`], [`habit`]), and in a score it is told where to put its feet ([`Acts::goes`]), where its hands are, measured from its chest ([`Acts::glove`]), and what the egg is
//! turned to. Its legs are worked out foot by foot: a foot that is down stays where it is, and the rest of it comes after. By itself it does not move at all, but that the egg follows whoever comes past.

use super::customer_hands::{self as gloves, Glove, Stretch};
use super::porter_hands as hands;
use super::*;
use crate::kit::{Id, P3};
use crate::paint::{Rgba, Stuff, Weave};
use crate::rig::Spot;
use crate::score::{Dof, Ease, Hand};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::PI;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// How high its hips are, and how long it is from there to the knee and on to the ankle; how high that is over the sole.
const HIP: f32 = 0.92;
const THIGH: f32 = 0.44;
const SHIN: f32 = 0.42;
const ANKLE: f32 = 0.075;
/// Half as far apart as its hips are, and as its feet are.
const APART: f32 = 0.094;
/// The chest, over the hips; the shoulders on that; where the neck begins.
const CHEST: f32 = 0.10;
const SHOULDER: P3 = [0.196, 0.400, 0.0];
const NECK: f32 = 0.515;
/// Where the egg begins, over the chest.
pub const EGG: f32 = NECK - 0.03 + 0.066;
const ARMS: [f32; 2] = [0.300, 0.285];
/// The breast pocket, on the chest, and how far the card comes out of it.
const POCKET: P3 = [-0.112, 0.318, -0.1335];
const RISES: f32 = 0.066;

const LODEN: [u32; 6] = [0x15181A, 0x202427, 0x2F3437, 0x40464A, 0x555C60, 0x727A7E];
const SABLE: [u32; 6] = [0x0B0B0D, 0x131316, 0x1D1D21, 0x292A2F, 0x383A40, 0x4F5158];
const FELT: [u32; 6] = [0x17130F, 0x241E19, 0x342C25, 0x463C33, 0x5B4F44, 0x776A5C];
const GREY: [u32; 6] = [0x35383B, 0x4A4E52, 0x63686C, 0x7D8286, 0x979CA0, 0xB4B8BB];
const LINEN: [u32; 6] = [0x8A877E, 0xA9A69C, 0xC4C1B7, 0xD8D5CC, 0xE7E5DD, 0xF5F4EF];
const fn cloth(r: [u32; 6]) -> Stuff {
    Stuff::new(r, Weave::Cast).run(0.05).polish(0.03).edge(0.45).grain(0.45)
}

/// Put it into a machine: standing there, looking to -z. Its parts are called `cust.*`.
pub fn build(k: &mut Bench, s: &Spec, at: P3) {
    let black = s.house == 1;
    let coat = cloth(if black { SABLE } else { LODEN });
    let iron = S::BLACK_IRON.rust(0.0, 4.0).run(0.1).polish(0.45);
    let root = k.bone("cust", [at[0], at[1] + HIP, at[2]]);
    k.on(root, |k| {
        k.loft(&[([0.0, -0.10, 0.0], [0.20, 0.14], 2.6), ([0.0, 0.04, 0.0], [0.26, 0.18], 2.6), ([0.0, 0.14, 0.0], [0.20, 0.15], 2.4)], [0.0, 1.0, 0.0], 8, iron);
        // ---- the coat below the waist: all the way round behind; in front two halves, each on its own hinge, so that it can go upstairs in it
        let hem = |a: f32, u: f32| { let (sn, c) = a.to_radians().sin_cos(); let f = 1.0 + 0.030 * (a * 0.105).sin() * u; V(sn * (0.176 + 0.078 * u) * f, 0.135 - 0.600 * u, c * (0.134 + 0.086 * u) * f) };
        let shell = |k: &mut Bench, from: f32, to: f32, n: usize, o: Vec3| for i in 0..n {
            let (a, b) = (from + (to - from) * i as f32 / n as f32, from + (to - from) * (i + 1) as f32 / n as f32);
            for r in 0..3 { let (u, w) = (r as f32 / 3.0, (r + 1) as f32 / 3.0); k.quad([hem(a, u) - o, hem(a, w) - o, hem(b, w) - o, hem(b, u) - o], None, coat); }
        };
        shell(k, -104.0, 104.0, 8, Vec3::ZERO);
        // (a belt behind, with two buttons, that holds nothing)
        k.gut(&[(hem(-46.0, 0.10) * 1.02, 0.012), (hem(-18.0, 0.10) * 1.03, 0.018), (hem(18.0, 0.10) * 1.03, 0.018), (hem(46.0, 0.10) * 1.02, 0.012)], 5, coat.lit(0.85));
        for (n, x) in [("cust.skirt.l", -1.0f32), ("cust.skirt.r", 1.0)] {
            let o = V(x * 0.085, 0.105, -0.095);
            k.part(n, o.into(), |k| {
                shell(k, x * 100.0, x * 176.0, 3, o);
                // (the one laps over the other)
                if x < 0.0 { for r in 0..3 { let (u, w) = (r as f32 / 3.0, (r + 1) as f32 / 3.0); let q = |u: f32, d: f32| hem(-176.0, u) + V(d, 0.0, -0.010) - o; k.quad([q(u, 0.0), q(w, 0.0), q(w, 0.055), q(u, 0.055)], None, coat.lit(1.08)); } }
            });
        }
        legs(k, coat, iron);
        let chest = k.bone("cust.chest", [0.0, CHEST, 0.0]);
        k.on(chest, |k| chest_of(k, s, coat, iron));
    });
}
fn legs(k: &mut Bench, coat: Stuff, iron: Stuff) {
    let cloth = coat.lit(0.72);
    for (n, x) in [("l", -1.0f32), ("r", 1.0)] {
        let hip = k.part(&format!("cust.hip.{n}"), [x * APART, 0.0, 0.0], |k| {
            k.loft(&[([0.0, 0.03, 0.0], [0.13, 0.15], 2.4), ([0.0, -0.20, 0.0], [0.125, 0.140], 2.4), ([0.0, -THIGH + 0.02, 0.0], [0.105, 0.115], 2.4), ([0.0, -THIGH - 0.02, 0.0], [0.100, 0.108], 2.4)], [0.0, -1.0, 0.0], 8, cloth);
        });
        let knee = k.on(hip, |k| k.part(&format!("cust.knee.{n}"), [0.0, -THIGH, 0.0], |k| {
            k.loft(&[([0.0, 0.03, 0.0], [0.100, 0.108], 2.4), ([0.0, -0.16, 0.004], [0.105, 0.112], 2.4), ([0.0, -SHIN + 0.055, 0.004], [0.112, 0.126], 2.6), ([0.0, -SHIN + 0.035, 0.004], [0.106, 0.120], 2.6)], [0.0, -1.0, 0.0], 8, cloth);
            // (a crease, as sharp as on the first day)
            k.gut(&[(V(0.0, 0.0, -0.056), 0.003), (V(0.0, -0.20, -0.054), 0.004), (V(0.0, -SHIN + 0.05, -0.062), 0.003)], 4, cloth.lit(1.35));
            k.lathe([0.0, -SHIN + 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.032, 0.0], [0.030, 0.05]], 7, iron);
        }));
        k.on(knee, |k| k.part(&format!("cust.foot.{n}"), [0.0, -SHIN, 0.0], |k| {
            let shoe = S::OIL.lit(1.25);
            k.loft(&[([0.0, -0.045, 0.075], [0.070, 0.050], 2.8), ([0.0, -0.035, 0.030], [0.086, 0.072], 2.8), ([0.0, -0.038, -0.050], [0.090, 0.064], 2.8), ([0.0, -0.048, -0.130], [0.098, 0.046], 2.8), ([0.0, -0.054, -0.185], [0.070, 0.030], 2.6)], [0.0, 0.0, -1.0], 8, shoe);
            k.cube([0.0, -ANKLE + 0.006, -0.055], [0.086, 0.012, 0.255], S::HIDE.lit(0.5));
            k.cube([0.0, -ANKLE + 0.012, 0.050], [0.074, 0.024, 0.060], S::HIDE.lit(0.4));
        }));
    }
}
fn chest_of(k: &mut Bench, s: &Spec, coat: Stuff, iron: Stuff) {
    let black = s.house == 1;
    k.loft(&[([0.0, -0.02, 0.0], [0.350, 0.262], 2.5), ([0.0, 0.10, 0.0], [0.345, 0.262], 2.5), ([0.0, 0.26, 0.0], [0.390, 0.272], 2.5), ([0.0, 0.38, 0.0], [0.415, 0.250], 2.6), ([0.0, 0.445, 0.002], [0.360, 0.200], 2.5), ([0.0, 0.485, 0.004], [0.210, 0.150], 2.2)], [0.0, 1.0, 0.0], 12, coat);
    // ---- what one sees of a shirt, a tie; the collar of the coat, of velvet; three buttons, and the pocket
    let n = |x: f32, y: f32, z: f32| V(x, y, z);
    k.quad([n(0.062, 0.462, -0.112), n(0.004, 0.265, -0.1385), n(-0.004, 0.265, -0.1385), n(-0.062, 0.462, -0.112)], Some(Vec3::NEG_Z), cloth(LINEN));
    k.quad([n(0.018, 0.470, -0.117), n(0.013, 0.275, -0.1415), n(-0.013, 0.275, -0.1415), n(-0.018, 0.470, -0.117)], Some(Vec3::NEG_Z), if black { S::ENAMEL_RED.lit(0.6) } else { cloth(SABLE) });
    k.cube([0.0, 0.468, -0.118], [0.034, 0.026, 0.014], if black { S::ENAMEL_RED.lit(0.6) } else { cloth(SABLE) });
    for x in [-1.0f32, 1.0] {
        k.quad([n(x * 0.064, 0.475, -0.108), n(x * 0.006, 0.250, -0.1420), n(x * 0.075, 0.330, -0.1430), n(x * 0.128, 0.450, -0.112)], Some(Vec3::NEG_Z), cloth(SABLE));
    }
    k.gut(&[(n(-0.085, 0.455, -0.095), 0.016), (n(-0.108, 0.485, 0.0), 0.024), (n(-0.062, 0.505, 0.080), 0.024), (n(0.062, 0.505, 0.080), 0.024), (n(0.108, 0.485, 0.0), 0.024), (n(0.085, 0.455, -0.095), 0.016)], 6, cloth(SABLE));
    for i in 0..3 { k.lathe([0.020, 0.225 - 0.105 * i as f32, -0.1335], [0.0, 0.0, -1.0], &[[0.013, 0.0], [0.013, 0.006], [0.005, 0.008]], 7, S::BONE.lit(0.7)); }
    k.cube([POCKET[0], POCKET[1] + 0.004, POCKET[2] + 0.001], [0.096, 0.016, 0.008], coat.lit(0.8));
    // ---- the two cards that are in it. Only one of them is ever seen
    for (name, text) in [("cust.card.a", ["THANK", "YOU"]), ("cust.card.b", ["AGAIN", ""])] {
        k.part(name, [POCKET[0], POCKET[1], POCKET[2] + 0.0035], |k| {
            cradle::fine(k, [V(0.042, 0.004, 0.0), V(0.042, -0.064, 0.0), V(-0.042, -0.064, 0.0), V(-0.042, 0.004, 0.0)], Vec3::NEG_Z, 28, 22, cloth(LINEN), |t| {
                let (paper, ink): (Rgba, Rgba) = ([232, 228, 214, 255], if black { [168, 24, 18, 255] } else { [28, 28, 32, 255] });
                for y in 0..t.h { for x in 0..t.w { let e = x == 1 && y > 0 || x == t.w - 2 && y > 0 || y == 1 && x > 0 && x < t.w - 1; t.put(x, y, if e { [150, 144, 128, 255] } else { paper }); } }
                for (i, w) in text.iter().enumerate() { let wide = w.len() as i32 * 4 - 1; t.write((t.w - wide) / 2, if text[1].is_empty() { 8 } else { 5 + 7 * i as i32 }, w, 1, ink); }
            });
            k.cube([0.0, -0.030, 0.0020], [0.084, 0.068, 0.0015], cloth(LINEN));
        });
    }
    // ---- a neck of three rings, the egg, and the hat
    let neck = k.part("cust.neck", [0.0, NECK - 0.03, 0.004], |k| {
        k.lathe([0.0, -0.04, 0.0], [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.064, 0.012], [0.062, 0.052], [0.050, 0.058]], 12, cloth(LINEN));
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.042, 0.012], [0.032, 0.024], [0.040, 0.036], [0.030, 0.048], [0.038, 0.060], [0.026, 0.074]], 9, iron);
    });
    let head = k.on(neck, |k| k.part("cust.head", [0.0, 0.066, 0.0], |k| {
        let egg = S::STEEL.weave(Weave::Cast).rust(0.0, 3.0).run(0.0).polish(1.0).edge(0.25).grain(0.06).dyed(0x9DB4CE, 0.7).lit(1.10);
        k.loft(&[([0.0, 0.000, 0.006], [0.060, 0.070], 2.0), ([0.0, 0.018, 0.000], [0.124, 0.146], 2.0), ([0.0, 0.060, -0.004], [0.168, 0.200], 2.0), ([0.0, 0.112, -0.004], [0.190, 0.226], 2.0), ([0.0, 0.165, 0.000], [0.180, 0.214], 2.0), ([0.0, 0.215, 0.004], [0.140, 0.168], 2.0), ([0.0, 0.245, 0.006], [0.070, 0.084], 2.0)], [0.0, 1.0, 0.0], 16, egg);
    }));
    k.on(head, |k| k.part("cust.hat", [0.0, 0.168, 0.0], |k| {
        let m = cloth(if black { SABLE } else { FELT });
        // (a little lower in front)
        k.turned([0.0; 3], [-4.0, 0.0, 0.0], |k| {
            k.loft(&[([0.0, -0.006, -0.004], [0.200, 0.236], 2.0), ([0.0, 0.004, -0.004], [0.326, 0.372], 2.0), ([0.0, 0.016, -0.004], [0.330, 0.376], 2.0), ([0.0, 0.018, 0.000], [0.212, 0.248], 2.0), ([0.0, 0.080, 0.004], [0.196, 0.236], 2.0), ([0.0, 0.122, 0.006], [0.170, 0.214], 2.0), ([0.0, 0.114, 0.006], [0.110, 0.160], 2.0)], [0.0, 1.0, 0.0], 14, m);
            k.loft(&[([0.0, 0.018, 0.000], [0.218, 0.254], 2.0), ([0.0, 0.046, 0.002], [0.210, 0.247], 2.0)], [0.0, 1.0, 0.0], 14, cloth(SABLE).polish(0.3));
        });
    }));
    // ---- two arms in the sleeves of it
    for (name, x, right) in [("cust.arm.l", -1.0f32, false), ("cust.arm.r", 1.0, true)] {
        gloves::arm(k, name, [x * SHOULDER[0], SHOULDER[1], SHOULDER[2]], [180.0, 0.0, 0.0], ARMS, BIG, right, Some(cloth(GREY).polish(0.12)), black, &|k, what, l| {
            let loft = |k: &mut Bench, v: &[(f32, f32, f32)], m: Stuff| { let q: Vec<(P3, [f32; 2], f32)> = v.iter().map(|(y, w, d)| ([0.0, *y, 0.0], [*w, *d], 2.3)).collect(); k.loft(&q, [0.0, 1.0, 0.0], 9, m); };
            match what {
                Stretch::Over => loft(k, &[(-0.055, 0.080, 0.090), (-0.02, 0.140, 0.150), (0.05, 0.146, 0.150), (0.18, 0.120, 0.124), (l, 0.108, 0.112), (l + 0.02, 0.098, 0.100)], coat),
                Stretch::Under => { loft(k, &[(-0.02, 0.106, 0.110), (0.10, 0.104, 0.106), (l - 0.050, 0.094, 0.094), (l - 0.030, 0.092, 0.092)], coat); k.lathe([0.0, l - 0.035, 0.0], [0.0, 1.0, 0.0], &[[0.036, 0.0], [0.039, 0.004], [0.038, 0.022], [0.030, 0.026]], 9, cloth(LINEN)); }
                Stretch::Wrist => { k.tube([0.0, 0.03, 0.0], [0.0, -0.02, 0.0], 0.022, 6, iron); }
            }
        });
        // (its elbows go down, out and back, as anybody's do who has a coat on: the axle of the shoulder points there)
        let a = &k.arms[k.arms.len() - 1];
        let (foot, lift) = (a.foot as usize, a.lift);
        let way = V(x * ELBOWS[0], ELBOWS[1], ELBOWS[2]).normalize();
        k.bones[foot].rest = Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, way), Vec3::from(k.bones[foot].rest.translation) + (Vec3::NEG_Y - way) * lift);
    }
}
const BIG: f32 = 1.06;
const ELBOWS: P3 = [0.62, -0.55, 0.55];

/// How its hands are when it waits: one over the other before the coat, as one waits at a counter; its left, its right; measured from its chest.
pub fn folded(right: bool) -> Affine3A {
    if right { gloves::wrist([0.118, 0.045, -0.178], [-0.88, -0.44, -0.02], [-0.05, 0.10, 1.0]) } else { gloves::wrist([-0.112, 0.010, -0.156], [0.88, -0.44, -0.02], [0.05, 0.10, 1.0]) }
}
/// And as they hang when it goes somewhere; `swing`: so far forward.
pub fn hanging(right: bool, swing: f32) -> Affine3A {
    let x = if right { 1.0 } else { -1.0 };
    gloves::wrist([x * 0.262, -0.140 + swing.abs() * 0.10, -0.035 - swing], [x * 0.03, -1.0, -swing * 0.9], [-x, 0.0, 0.15])
}

/// By itself it does nothing. Only the egg turns, slowly, after whoever goes past; and it is never seen to begin. `yaw`: how it stands by itself, in degrees.
pub fn habit(rig: &Rig, p: &mut Pose, n: &Now, yaw: f32) {
    let b = |x: &str| rig.bone(x);
    let root = b("cust");
    p.turn(root, Vec3::Y, yaw);
    // (it stands with its knees a little bent, as those stand who have learnt it)
    for q in ["l", "r"] { let (h, k, _) = leg(V(0.0, HIP - ANKLE - 0.004, 0.0)); p.turn(b(&format!("cust.hip.{q}")), Vec3::X, h); p.turn(b(&format!("cust.knee.{q}")), Vec3::X, k); p.turn(b(&format!("cust.foot.{q}")), Vec3::X, -h - k); }
    for c in ["cust.card.a", "cust.card.b"] { p.slide(b(c), Vec3::Z * 0.0); }
    let chest = b("cust.chest");
    let turn = Quat::from_rotation_y(yaw.to_radians());
    for (name, right) in [("cust.arm.l", false), ("cust.arm.r", true)] { let g = Glove::of(rig, name, BIG, right); g.hangs(p, g.rest(chest, turn, folded(right)), &LAID); }
    let near = since(n.clocks.near, 2.6, 4.0) * idle(n);
    if near > 0.0 {
        let at = crate::phrases::made_at(rig, root);
        let you = turn.inverse() * (n.eyes.unwrap_or(V(0.0, 1.6, -4.0)) - Vec3::from(at.translation) - Vec3::Y * 0.75);
        let (ry, rx) = faces(you);
        p.turn(b("cust.neck"), Vec3::Y, ry.clamp(-76.0, 76.0) * near);
        p.turn(b("cust.head"), Vec3::X, rx.clamp(-24.0, 30.0) * near);
        p.turn(b("cust.head"), Vec3::Z, -ry.clamp(-76.0, 76.0) * 0.08 * near);
    }
}
/// Laid one over the other.
const LAID: hands::Shape = [[10.0, 12.0], [12.0, 14.0], [14.0, 16.0], [18.0, 20.0], [6.0, 8.0]];

/// So far a head has to turn (about y) and nod (about x), in degrees, to look along that, if it looks along -z by itself.
fn faces(d: Vec3) -> (f32, f32) {
    ((-d.x).atan2(-d.z).to_degrees(), d.y.atan2(d.x.hypot(d.z)).to_degrees())
}
/// The angles of hip and knee, in degrees about x, and of the hip about z, for an ankle that is so far from the hip: down is y, given above nought, in front is -z, and x is to its right.
fn leg(d: Vec3) -> (f32, f32, f32) {
    let l = d.y.hypot(d.z).clamp(0.30, THIGH + SHIN - 0.004);
    let phi = (-d.z).atan2(d.y);
    let (mut h, mut k, mut out) = (0.0f32, 0.0f32, 0.0f32);
    for _ in 0..4 {
        // (as long as each of the two looks from the side, leaning out like that)
        let (t, s) = (THIGH * out.cos(), SHIN * (k.cos() * out.cos()).hypot(k.sin()));
        h = phi + ((t * t + l * l - s * s) / (2.0 * t * l)).clamp(-1.0, 1.0).acos();
        let q = PI - ((t * t + s * s - l * l) / (2.0 * t * s)).clamp(-1.0, 1.0).acos();
        k = (q.sin() * out.cos()).atan2(q.cos());
        out = (d.x / (THIGH + SHIN * k.cos())).clamp(-0.5, 0.5).asin();
    }
    (h.to_degrees(), -k.to_degrees(), out.to_degrees())
}

// ------------------------------------------------------------------------------------------------ in a score

/// What a score has of it.
pub struct Acts<'a> {
    pub rig: &'a Rig,
    root: Id,
    pub chest: Id,
    neck: Id,
    head: Id,
    hat: Id,
    legs: [[Id; 3]; 2],
    skirts: [Id; 2],
    cards: [Id; 2],
    /// its left and its right
    pub g: [Glove; 2],
    pub h: [Hand; 2],
    /// where they were told to be last, on the chest; and whether they swing when it goes
    pub wrists: [Affine3A; 2],
    pub free: [bool; 2],
    /// where it was made, and how it stands there by itself
    made: Vec3,
    home: f32,
    /// the ground under it, and which way it looks (0: to -z), in degrees; and the same under each foot
    pub at: Vec3,
    pub yaw: f32,
    feet: [(Vec3, f32); 2],
    /// the next foot (0 its left)
    pub next: usize,
    /// until when it has something to do
    pub busy: f32,
    /// how much lower than upright its hips are; and how its chest is turned on them: forward, about its own height, to the left
    low: f32,
    bent: [f32; 3],
}
impl<'a> Acts<'a> {
    /// It belongs to the score from now on, and is where its habit has it.
    pub fn begins(rig: &'a Rig, s: &mut Score, yaw: f32) -> Acts<'a> {
        let b = |n: &str| rig.bone(n);
        let made: Vec3 = crate::phrases::made_at(rig, b("cust")).translation.into();
        let g = [Glove::of(rig, "cust.arm.l", BIG, false), Glove::of(rig, "cust.arm.r", BIG, true)];
        let at = made - Vec3::Y * HIP;
        let legs = ["l", "r"].map(|q| [b(&format!("cust.hip.{q}")), b(&format!("cust.knee.{q}")), b(&format!("cust.foot.{q}"))]);
        let a = Acts { rig, root: b("cust"), chest: b("cust.chest"), neck: b("cust.neck"), head: b("cust.head"), hat: b("cust.hat"), legs, skirts: [b("cust.skirt.l"), b("cust.skirt.r")], cards: [b("cust.card.a"), b("cust.card.b")], h: [s.hand(g[0].arm), s.hand(g[1].arm)], g, wrists: [folded(false), folded(true)], free: [true; 2], made, home: yaw, at, yaw, feet: [(at, yaw); 2], next: s.dice.below(2), busy: 0.0, low: 0.0, bent: [0.0; 3] };
        for q in [a.root, a.chest, a.hat].into_iter().chain(a.legs.into_iter().flatten()).chain(a.skirts).chain(a.cards) { s.mine(q); }
        for q in [a.neck, a.head] { s.over_from(q, 0.0, 0.9); }
        s.set(a.root, Dof::RY, yaw);
        let (h, k, _) = leg(V(0.0, HIP - ANKLE - 0.004, 0.0));
        for l in a.legs { s.set(l[0], Dof::RX, h); s.set(l[1], Dof::RX, k); s.set(l[2], Dof::RX, -h - k); }
        for i in 0..2 { let r = a.g[i].rest(a.chest, a.turn(), a.wrists[i]); a.g[i].begins(s, r, &LAID); }
        a
    }
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw.to_radians())
    }
    /// How its chest stands in the room just now.
    pub fn trunk(&self) -> Affine3A {
        let [x, y, z] = self.bent.map(f32::to_radians);
        Affine3A::from_rotation_translation(self.turn() * Quat::from_rotation_y(y) * Quat::from_rotation_x(-x) * Quat::from_rotation_z(z), self.at + Vec3::Y * (HIP - self.low) + self.turn() * V(0.0, CHEST, 0.0))
    }
    /// A place that is measured from its chest, in the room, as it stands just now.
    pub fn there(&self, p: Vec3) -> Vec3 {
        self.trunk().transform_point3(p)
    }
    /// And how a glove stands on its chest whose wrist is like that in the room.
    pub fn on_chest(&self, wrist: Affine3A) -> Affine3A {
        self.trunk().inverse() * wrist
    }

    // ------------------------------------------------------------- on its feet

    /// One foot: it is put down there, turned like that, and all the rest comes after, as far as half way between the two. The other one stays where it is. `rests`: it comes to stand beside it, and nothing swings any more.
    /// Says when it is down and has the weight.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, s: &mut Score, t0: f32, to: Vec3, yaw: f32, one: f32, rests: bool, sound: &'static str) -> f32 {
        const N: usize = 8;
        let i = self.next;
        self.next = 1 - i;
        let (from, was) = self.feet[i];
        let (other, oyaw) = self.feet[1 - i];
        // (the other way round is never the shorter one)
        let near = |a: f32, b: f32| a + (b - a + 180.0).rem_euclid(360.0) - 180.0;
        let (was, oyaw) = (near(self.yaw, was), near(self.yaw, oyaw));
        let yaw = near(was, yaw);
        let high = 0.050 + (to.y - from.y).max(0.0) * 0.30 + (from.y - to.y).max(0.0) * 0.25;
        let c0 = self.at;
        let c1 = (to + other) * 0.5;
        let (body0, body1) = (self.yaw, near(self.yaw, (yaw + oyaw) * 0.5));
        for n in 1..=N {
            let u = n as f32 / N as f32;
            let w = Ease::Soft.at((u / 0.86).min(1.0));
            let rise = if to.y > from.y + 0.02 { Ease::Out.at((u / 0.6).min(1.0)) } else if to.y < from.y - 0.02 { Ease::In.at((u / 0.86).min(1.0)) } else { w };
            let p = from.lerp(to, w).with_y(from.y + (to.y - from.y) * rise) + Vec3::Y * high * (PI * w).sin();
            let c = c0.lerp(c1, u);
            let toe = 16.0 * (PI * w).sin() * if u < 0.45 { -1.0 } else { 0.7 };
            let mut feet = [(Vec3::ZERO, 0.0, 0.0); 2];
            feet[i] = (p, was + (yaw - was) * w, toe);
            feet[1 - i] = (other, oyaw, 0.0);
            self.stance(s, t0 + one * (n - 1) as f32 / N as f32, one / N as f32, c, body0 + (body1 - body0) * u, feet);
        }
        self.feet[i] = (to, yaw);
        let pitch = 0.94 + 0.05 * s.dice.below(3) as f32;
        s.sound(t0 + one * 0.86, sound, Spot::At(to), 0.24, pitch);
        // ---- what is above goes with it: a shoulder against the hip, and whichever hand is free
        let x = if i == 0 { -1.0 } else { 1.0 };
        let far = if rests { 0.0 } else { (from.distance(to) / 0.6).min(1.0) };
        s.go(self.chest, Dof::RY, t0, one, -x * 3.0 * far, Ease::Soft);
        s.go(self.chest, Dof::RZ, t0, one, x * 0.8 * far, Ease::Soft);
        self.bent = [self.bent[0], -x * 3.0 * far, x * 0.8 * far];
        let is = self.yaw;
        (self.at, self.yaw) = (c1, body1);
        for a in 0..2 {
            let swing = if a == i { -0.055 } else { 0.075 } * far;
            if self.free[a] { let q = hanging(a == 1, swing); self.glove(s, a, t0 + one, one, q, Ease::Soft); }
            // (whatever it holds it goes on holding as it did, though it has turned)
            else if (is - body1).abs() > 0.5 {
                let r = self.g[a].rest(self.chest, self.turn(), self.wrists[a]).2;
                let h = Hand { t: t0, ..self.h[a] };
                let was = s.rolled_to(h.arm);
                s.roll(&h, was + (r - was + 180.0).rem_euclid(360.0) - 180.0, one, Ease::Line);
            }
        }
        t0 + one
    }
    /// Foot by foot: the ground on which it is to stand after each step, and which way it looks then. A foot that is down stays; the other goes over it, and at the end comes up beside it. `one`: seconds to a step. Says when it
    /// stands.
    pub fn goes(&mut self, s: &mut Score, t: f32, falls: &[(Vec3, f32)], one: f32, sound: &'static str) -> f32 {
        let mut t = t;
        for (to, yaw) in falls { t = self.step(s, t, *to, *yaw, one, false, sound); }
        self.stands(s, t, one, sound)
    }
    /// The one foot comes up beside the other.
    pub fn stands(&mut self, s: &mut Score, t: f32, one: f32, sound: &'static str) -> f32 {
        let (to, yaw) = self.feet[1 - self.next];
        let (from, was) = self.feet[self.next];
        if from.distance(to) < 0.02 && ((yaw - was + 180.0).rem_euclid(360.0) - 180.0).abs() < 2.0 { return t; }
        self.step(s, t, to, yaw, one, true, sound)
    }
    /// All of it at a moment: where the middle of it is over the ground, how it is turned, and where each foot is.
    fn stance(&self, s: &mut Score, t: f32, dt: f32, c: Vec3, yaw: f32, feet: [(Vec3, f32, f32); 2]) {
        let turn = Quat::from_rotation_y(yaw.to_radians());
        let hip = |i: usize| c.with_y(0.0) + turn * V(if i == 0 { -APART } else { APART }, 0.0, 0.0);
        let ankle = |i: usize| { let (p, y, _) = feet[i]; p + Quat::from_rotation_y(y.to_radians()) * V(if i == 0 { -APART } else { APART }, ANKLE, 0.0) };
        // (as high as both legs let it be)
        let high = (0..2).map(|i| { let a = ankle(i); let far = (a - hip(i)).with_y(0.0).length().min(0.75); a.y + ((THIGH + SHIN - 0.010).powi(2) - far * far).sqrt() }).fold(f32::MAX, f32::min);
        let mut go = |b: Id, d: Dof, v: f32| { s.go(b, d, t, dt, v, Ease::Line); };
        go(self.root, Dof::X, c.x - self.made.x);
        go(self.root, Dof::Z, c.z - self.made.z);
        let high = high - self.low;
        go(self.root, Dof::Y, high - self.made.y);
        go(self.root, Dof::RY, yaw);
        for i in 0..2 {
            let d = turn.inverse() * (hip(i).with_y(high) - ankle(i));
            let (h, k, out) = leg(V(-d.x, d.y, -d.z));
            go(self.legs[i][0], Dof::RX, h);
            go(self.legs[i][1], Dof::RX, k);
            go(self.legs[i][2], Dof::RX, -h - k + feet[i].2);
            // (and aside, or it would slide whenever it goes another way than it looks)
            go(self.legs[i][0], Dof::RZ, out);
            go(self.legs[i][2], Dof::RZ, -out);
            // (the coat gives way to a knee)
            go(self.skirts[i], Dof::RX, (h - 16.0).max(0.0) * 0.92);
        }
    }
    /// It walks there, straight, and looks that way when it has come: turning first, if it is not for so small a turn.
    pub fn walks(&mut self, s: &mut Score, t: f32, to: Vec3, yaw: f32) -> f32 {
        let d = (to - self.at).with_y(0.0);
        let far = d.length();
        if far < 0.05 { return self.turns(s, t, yaw); }
        let way = (-d.x).atan2(-d.z).to_degrees();
        // (a step or two backwards or aside it takes without turning round)
        if far < 0.62 {
            // (with the foot that is on that side)
            let x = (self.turn().inverse() * d).x;
            if x.abs() > 0.10 { self.next = (x > 0.0) as usize; }
            let one = 0.62 * s.dice.range(0.90, 1.0);
            return self.goes(s, t, &[(to, yaw)], one, "arm.mill.sole");
        }
        let off = (way - self.yaw + 180.0).rem_euclid(360.0) - 180.0;
        let mut v = vec![];
        if off.abs() > 60.0 { v.push((self.at + d * 0.05, self.yaw + off * 0.5)); }
        let n = (far / 0.44).ceil().max(2.0) as usize;
        for i in 1..=n { let u = i as f32 / n as f32; v.push((self.at + d * u, if i == n { yaw } else if i + 1 == n { way + ((yaw - way + 180.0).rem_euclid(360.0) - 180.0) * 0.45 } else { way })); }
        // (it is never late; but it does not go like a clock either)
        let one = 0.56 * s.dice.range(0.92, 1.0);
        self.goes(s, t, &v, one, "arm.mill.sole")
    }
    /// It turns where it stands, in as many small steps as that takes.
    pub fn turns(&mut self, s: &mut Score, t: f32, yaw: f32) -> f32 {
        let off = (yaw - self.yaw + 180.0).rem_euclid(360.0) - 180.0;
        if off.abs() < 4.0 { return t; }
        let n = (off.abs() / 52.0).ceil() as usize;
        let v: Vec<(Vec3, f32)> = (1..=n).map(|i| (self.at, self.yaw + off * i as f32 / n as f32)).collect();
        let one = 0.48 * s.dice.range(0.92, 1.0);
        self.goes(s, t, &v, one, "arm.mill.sole")
    }

    // ------------------------------------------------------------- hands, egg, hat, card

    /// A glove (0 its left, 1 its right) is there at that second, its wrist standing like that, measured from the chest.
    pub fn glove(&mut self, s: &mut Score, side: usize, t: f32, long: f32, wrist: Affine3A, e: Ease) {
        let (at, way, roll) = self.g[side].rest(self.chest, self.trunk().to_scale_rotation_translation().1, wrist);
        let h = &mut self.h[side];
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.06);
        s.point(h, way, long * 0.92);
        let was = s.rolled_to(h.arm);
        s.roll(h, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.92, Ease::Soft);
        s.to(h, at, long, e);
        self.wrists[side] = wrist;
    }
    /// The same, measured in the room; and it stays there on its chest if it goes on.
    pub fn reaches(&mut self, s: &mut Score, side: usize, t: f32, long: f32, wrist: Affine3A, e: Ease) {
        let w = self.on_chest(wrist);
        self.glove(s, side, t, long, w, e);
    }
    /// What it has in that hand is there in the room at that second.
    #[allow(clippy::too_many_arguments)]
    pub fn brings(&mut self, s: &mut Score, side: usize, t: f32, long: f32, lies: Affine3A, thing: Affine3A, e: Ease) {
        self.reaches(s, side, t, long, thing * lies.inverse(), e);
    }
    /// The same, but it goes over something on the way: so high.
    #[allow(clippy::too_many_arguments)]
    pub fn lifts(&mut self, s: &mut Score, side: usize, t: f32, long: f32, lies: Affine3A, thing: Affine3A, high: f32) {
        let wrist = self.on_chest(thing * lies.inverse());
        let (at, way, roll) = self.g[side].rest(self.chest, self.trunk().to_scale_rotation_translation().1, wrist);
        let mut h = self.h[side];
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.06);
        s.point(&h, way, long * 0.92);
        let was = s.rolled_to(h.arm);
        s.roll(&h, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.92, Ease::Soft);
        s.over(&mut h, at, long, Ease::Soft, [0.0, high, 0.0]);
        self.h[side] = h;
        self.wrists[side] = wrist;
    }
    pub fn shape(&self, s: &mut Score, side: usize, t: f32, long: f32, to: &hands::Shape) {
        self.g[side].shape(s, t, long, to, Ease::Soft);
    }
    /// It leans forward so far, in degrees.
    pub fn leans(&mut self, s: &mut Score, t: f32, long: f32, fore: f32) {
        s.go(self.chest, Dof::RX, t, long, -fore, Ease::Soft);
        self.bent[0] = fore;
    }
    /// It goes down on its knees, so many metres, without a foot leaving its place; and leans forward as far. (0, 0: it stands up.)
    pub fn stoops(&mut self, s: &mut Score, t: f32, long: f32, low: f32, fore: f32) -> f32 {
        const N: usize = 6;
        let was = self.low;
        for n in 1..=N {
            self.low = was + (low - was) * Ease::Soft.at(n as f32 / N as f32);
            let feet = self.feet.map(|(p, y)| (p, y, 0.0));
            self.stance(s, t + long * (n - 1) as f32 / N as f32, long / N as f32, self.at, self.yaw, feet);
        }
        self.leans(s, t, long, fore);
        t + long
    }
    /// The foot that came down last goes that far over the ground, and the rest of it with it, so much lower and leaning so far back; the other foot stays where it is. (Back the same way, and up: what it did is undone.)
    pub fn slips(&mut self, s: &mut Score, t: f32, long: f32, out: Vec3, low: f32, back: f32) -> f32 {
        const N: usize = 6;
        let i = 1 - self.next;
        let (from, yaw) = self.feet[i];
        let (c0, low0) = (self.at, self.low);
        for n in 1..=N {
            let u = Ease::Soft.at(n as f32 / N as f32);
            let mut feet = self.feet.map(|(p, y)| (p, y, 0.0));
            feet[i] = (from + out * u, yaw, if low > low0 { 30.0 * u } else { 30.0 * (1.0 - u) });
            self.low = low0 + (low - low0) * u;
            self.stance(s, t + long * (n - 1) as f32 / N as f32, long / N as f32, c0 + out * 0.42 * u, self.yaw, feet);
        }
        self.feet[i] = (from + out, yaw);
        self.at = c0 + out * 0.42;
        self.leans(s, t, long, -back);
        t + long
    }
    /// It is somewhere in the air, with nothing under its feet: so much of its weight is off them that its legs hang.
    pub fn floats(&mut self, s: &mut Score, t: f32, long: f32, way: &dyn Fn(f32) -> (Vec3, f32)) -> f32 {
        const N: usize = 14;
        for n in 1..=N {
            let u = n as f32 / N as f32;
            let (c, yaw) = way(u);
            // (one foot a little before the other, the toes down)
            let hang = (PI * u.min(0.999)).sin().sqrt();
            let turn = Quat::from_rotation_y(yaw.to_radians());
            let feet = [(c + turn * V(0.0, -0.030 * hang, -0.07 * hang), yaw, -26.0 * hang), (c + turn * V(0.0, 0.0, 0.05 * hang), yaw, -30.0 * hang)];
            self.stance(s, t + long * (n - 1) as f32 / N as f32, long / N as f32, c, yaw, feet);
        }
        let (c, yaw) = way(1.0);
        (self.at, self.yaw) = (c, yaw);
        self.feet = [(c, yaw); 2];
        t + long
    }
    /// The egg is turned to a place in the room, and held a little to one side, as somebody does who is listening.
    pub fn looks(&self, s: &mut Score, t: f32, long: f32, to: Vec3, tilt: f32) {
        let d = self.trunk().inverse().transform_vector3(to - self.there(V(0.0, NECK + 0.17, 0.0)));
        let (ry, rx) = faces(d);
        s.go(self.neck, Dof::RY, t, long, ry.clamp(-82.0, 82.0), Ease::Soft);
        s.go(self.head, Dof::RX, t, long, rx.clamp(-34.0, 34.0), Ease::Soft);
        s.go(self.head, Dof::RZ, t, long, tilt, Ease::Soft);
    }
    pub fn looks_ahead(&self, s: &mut Score, t: f32, long: f32) {
        for (b, d) in [(self.neck, Dof::RY), (self.head, Dof::RX), (self.head, Dof::RZ)] { s.go(b, d, t, long, 0.0, Ease::Soft); }
    }
    /// Its hands are laid one over the other again, or hang.
    pub fn folds(&mut self, s: &mut Score, t: f32, long: f32) {
        for i in 0..2 { if self.free[i] { let w = folded(i == 1); self.glove(s, i, t + long, long, w, Ease::Soft); self.shape(s, i, t, long * 0.7, &LAID); } }
    }
    /// It lifts its hat: two fingers and a thumb at the brim, up, a moment, and back. Says when it has it on again. (With its right hand, unless that has something in it.)
    pub fn tips_hat(&mut self, s: &mut Score, t: f32) -> f32 {
        let i = if self.free[1] { 1 } else { 0 };
        let x = if i == 1 { 1.0 } else { -1.0 };
        // (where the brim is, on its chest, while it looks ahead)
        let brim = V(x * 0.108, NECK + 0.066 + 0.168 + 0.012 - 0.03, -0.128);
        let hold = |up: Vec3, deg: f32| { let q = Quat::from_rotation_x(deg.to_radians()); Affine3A::from_translation(brim + up) * Affine3A::from_quat(q) * gloves::wrist([x * 0.050, -0.060, -0.100], [-x * 0.36, 0.72, 0.59], [-x * 0.10, 0.60, 0.79]) };
        self.shape(s, i, t, 0.4, &hands::pinch(0.045));
        self.glove(s, i, t + 0.62, 0.62, hold(Vec3::ZERO, 0.0), Ease::Soft);
        self.shape(s, i, t + 0.56, 0.12, &hands::pinch(0.012));
        s.sound(t + 0.64, "arm.mill.hat", Spot::On(self.hat, Vec3::ZERO), 0.4, 1.0);
        // (the hat goes with the hand)
        s.go(self.hat, Dof::Y, t + 0.70, 0.40, 0.105, Ease::Soft);
        s.go(self.hat, Dof::Z, t + 0.70, 0.40, -0.050, Ease::Soft);
        s.go(self.hat, Dof::RX, t + 0.70, 0.40, 14.0, Ease::Soft);
        self.glove(s, i, t + 1.10, 0.40, hold(V(0.0, 0.105, -0.050), 14.0), Ease::Soft);
        let back = t + 1.10 + 0.55;
        for d in [Dof::Y, Dof::Z, Dof::RX] { s.go(self.hat, d, back, 0.42, 0.0, Ease::Soft); }
        self.glove(s, i, back + 0.42, 0.42, hold(Vec3::ZERO, 0.0), Ease::Soft);
        s.sound(back + 0.40, "arm.mill.hat", Spot::On(self.hat, Vec3::ZERO), 0.3, 0.85);
        self.shape(s, i, back + 0.45, 0.15, &hands::pinch(0.05));
        self.h[i].t = self.h[i].t.max(back + 0.50);
        let w = hanging(i == 1, 0.0);
        self.glove(s, i, back + 1.05, 0.55, w, Ease::Soft);
        back + 0.5
    }
    /// How a hand has the hat by its brim, on its chest, while it looks ahead: that much higher, and tilted so far. `side`: 0 its left.
    fn brim(&self, side: usize, up: Vec3, deg: f32) -> Affine3A {
        let x = if side == 1 { 1.0 } else { -1.0 };
        Affine3A::from_translation(V(x * 0.108, NECK + 0.066 + 0.168 + 0.012 - 0.03, -0.128) + up) * Affine3A::from_quat(Quat::from_rotation_x(deg.to_radians())) * gloves::wrist([x * 0.050, -0.060, -0.100], [-x * 0.36, 0.72, 0.59], [-x * 0.10, 0.60, 0.79])
    }
    /// It takes its hat off with its left hand, and has it before its chest from then on. Says when it is there.
    pub fn takes_hat_off(&mut self, s: &mut Score, t: f32) -> f32 {
        self.free[0] = false;
        self.looks_ahead(s, t - 0.2, 0.5);
        self.shape(s, 0, t, 0.4, &hands::pinch(0.045));
        let w = self.brim(0, Vec3::ZERO, 0.0);
        self.glove(s, 0, t + 0.62, 0.62, w, Ease::Soft);
        self.shape(s, 0, t + 0.56, 0.12, &hands::pinch(0.012));
        s.sound(t + 0.64, "arm.mill.hat", Spot::On(self.hat, Vec3::ZERO), 0.4, 1.0);
        // (from here on it lies in the hand: where it was made is on its head, and the hand is where that is)
        let hat = Affine3A::from_translation(V(0.0, EGG + 0.168, 0.004));
        self.g[0].has(s, self.rig, self.hat, w.inverse() * hat, t + 0.66);
        let up = self.brim(0, V(-0.02, 0.12, -0.05), 14.0);
        self.glove(s, 0, t + 1.05, 0.38, up, Ease::Soft);
        let held = gloves::wrist([-0.10, 0.10, -0.30], [0.62, 0.30, 0.10], [0.0, -0.35, 0.94]);
        self.glove(s, 0, t + 1.85, 0.75, held, Ease::Soft);
        t + 1.85
    }
    /// And puts it on again.
    pub fn puts_hat_on(&mut self, s: &mut Score, t: f32) -> f32 {
        self.looks_ahead(s, t - 0.2, 0.5);
        let up = self.brim(0, V(-0.02, 0.12, -0.05), 14.0);
        self.glove(s, 0, t + 0.80, 0.80, up, Ease::Soft);
        let w = self.brim(0, Vec3::ZERO, 0.0);
        self.glove(s, 0, t + 1.20, 0.38, w, Ease::Soft);
        s.returns(self.rig, self.hat, t + 1.20, 0.05, Ease::Line, [0.0; 3]);
        s.sound(t + 1.20, "arm.mill.hat", Spot::On(self.hat, Vec3::ZERO), 0.35, 0.85);
        self.shape(s, 0, t + 1.24, 0.15, &hands::pinch(0.05));
        self.h[0].t = self.h[0].t.max(t + 1.30);
        self.free[0] = true;
        let w = hanging(false, 0.0);
        self.glove(s, 0, t + 1.90, 0.6, w, Ease::Soft);
        t + 1.35
    }
    /// It has slipped forward: one hand goes up and puts it straight.
    pub fn straightens_hat(&mut self, s: &mut Score, t: f32) -> f32 {
        let i = if self.free[1] { 1 } else { 0 };
        self.looks_ahead(s, t - 0.3, 0.5);
        self.shape(s, i, t, 0.4, &hands::pinch(0.045));
        let low = self.brim(i, V(0.0, -0.012, -0.020), -13.0);
        self.glove(s, i, t + 0.75, 0.75, low, Ease::Soft);
        self.shape(s, i, t + 0.70, 0.12, &hands::pinch(0.012));
        let w = self.brim(i, Vec3::ZERO, 0.0);
        self.glove(s, i, t + 1.20, 0.38, w, Ease::Soft);
        for d in [Dof::Z, Dof::RX] { s.go(self.hat, d, t + 0.82, 0.38, 0.0, Ease::Soft); }
        s.sound(t + 1.18, "arm.mill.hat", Spot::On(self.hat, Vec3::ZERO), 0.35, 0.9);
        self.shape(s, i, t + 1.24, 0.15, &hands::pinch(0.05));
        self.h[i].t = self.h[i].t.max(t + 1.30);
        let w = hanging(i == 1, 0.0);
        self.glove(s, i, t + 1.90, 0.6, w, Ease::Soft);
        t + 1.35
    }
    /// The card comes out of its breast pocket, stays long enough to be read by whoever is slow, and goes in again.
    pub fn card(&self, s: &mut Score, t: f32, again: bool, stays: f32) {
        let b = self.cards[again as usize];
        s.sound(t, "arm.mill.card", Spot::On(self.chest, POCKET.into()), 0.5, if again { 0.85 } else { 1.0 });
        s.go(b, Dof::Y, t, 0.55, RISES, Ease::Oil);
        s.go(b, Dof::Y, t + 0.55 + stays, 0.45, 0.0, Ease::Soft);
    }
    /// It is where it is by itself, its hands folded, and looks nowhere: what it does last. Says when.
    pub fn home(&mut self, s: &mut Score, t: f32) -> f32 {
        self.free = [true; 2];
        if self.low > 0.0 || self.bent[0] != 0.0 { self.stoops(s, t, 0.5, 0.0, 0.0); }
        self.looks_ahead(s, t, 0.7);
        let (at, yaw) = (self.made - Vec3::Y * HIP, self.home);
        let t = if (self.at - at).length() < 0.05 { self.turns(s, t, yaw) } else { self.walks(s, t, at, yaw) };
        self.folds(s, t, 0.7);
        // (and on its two feet as it stood)
        let (h, k, _) = leg(V(0.0, HIP - ANKLE - 0.004, 0.0));
        s.go(self.root, Dof::Y, t, 0.3, 0.0, Ease::Soft);
        for l in self.legs { s.go(l[0], Dof::RX, t, 0.3, h, Ease::Soft); s.go(l[1], Dof::RX, t, 0.3, k, Ease::Soft); s.go(l[2], Dof::RX, t, 0.3, -h - k, Ease::Soft); for q in [l[0], l[2]] { s.go(q, Dof::RZ, t, 0.3, 0.0, Ease::Soft); } }
        for q in self.skirts { s.go(q, Dof::RX, t, 0.3, 0.0, Ease::Soft); }
        t + 0.75
    }
    /// It has a thing in that hand from that second on, lying in it like that.
    pub fn takes(&mut self, s: &mut Score, side: usize, i: u8, lies: Affine3A, t: f32) {
        self.g[side].takes(s, i, lies, t);
        self.free[side] = false;
    }
    /// Where the pocket is, for whoever looks at the card.
    pub fn pocket(&self) -> Spot {
        Spot::On(self.chest, Vec3::from(POCKET) + V(0.0, 0.04, -0.01))
    }
}
