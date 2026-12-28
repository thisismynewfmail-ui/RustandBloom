//! The box. They go into it as somebody and come out of it as a cube with an edge as long as a forearm, and they are still that person.
//!
//! It squats on four legs, and has wing cases like a beetle. It opens them, and takes whoever hangs over it by the ribs, with both hands, and lets
//! them down inside, and folds them up: carefully, for nothing is to stick out. The front of it is bars, as thick as a wrist; they are worn bright
//! at one height. One can see out through them, and in. Then it bows over the lids with the whole weight of its head, and the walls come. One from above, one from the
//! side, one from behind, each with a pump and a dial of its own, and between them it stops, and lets out air, and there is room again, a finger's breadth.
//!
//! That is what there is to be afraid of: that there is room, and then there is less of it, and that it takes its time over the difference. And that afterwards a
//! small arm comes, and turns the cube until the face looks up, and wipes it, and somebody looks out of it.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Mat3, Quat, Vec3};

// ---- the beats
const OPEN: u8 = 1;
const TAKE: u8 = 2;
const LOWER: u8 = 3;
const FOLD: u8 = 4;
const TUCK: u8 = 5;
const SHUT: u8 = 6;
const LOOK: u8 = 7;
const BOW: u8 = 8;
const PUSH: u8 = 9;
const EASE: u8 = 10;
const WAIT: u8 = 11;
const CRUSH: u8 = 12;
const HUSH: u8 = 13;
const RISE: u8 = 14;
const OUT: u8 = 15;
const TURN: u8 = 16;
const WIPE: u8 = 17;
const GIVE: u8 = 18;
const CUP: u8 = 19;
const DOWN: u8 = 20;
const RESTS: u8 = 21;

// ---- the joints
const LID: [u8; 2] = [1, 2];
const ROOF: [u8; 2] = [3, 4];
const PINION: [u8; 2] = [6, 7];
const LONGROD: u8 = 10;
const LONGSLEEVE: u8 = 11;
const LONG: u8 = 12;
const BACKROD: u8 = 13;
const BACK: u8 = 14;
const NECK: u8 = 20;
const HEAD: u8 = 21;
const FOOT: u8 = 22;
const SHANK: u8 = 23;
const DOG: [u8; 4] = [24, 25, 26, 27];
const CORD: [u8; 2] = [28, 29];
/// shoulder, elbow, wrist; three fingers and a thumb
const HAND: [[u8; 7]; 2] = [[30, 31, 32, 33, 34, 35, 36], [37, 38, 39, 40, 41, 42, 43]];
/// the small one, in front: shoulder, elbow, wrist; its two fingers, and what it wipes with
const PALP: [u8; 3] = [50, 51, 52];
const TIP: [u8; 2] = [53, 54];
const PAD: u8 = 55;
const SLAT: [u8; 4] = [56, 57, 58, 59];
const TONGUE: u8 = 61;
const THROAT: u8 = 60;
const NEEDLE: [u8; 3] = [62, 63, 64];
const LUNG: [u8; 3] = [65, 66, 67];
const WHEEL: u8 = 68;
const MUG: u8 = 69;

/// The room there is in it, as long as nothing has moved. Everything is pushed into one corner of that: down, to its left, and to the front, where it can be seen.
const LOW: Vec3 = Vec3::new(-29.0, 12.0, -23.0);
const HIGH: Vec3 = Vec3::new(29.0, 70.0, 23.0);
/// Where they hang when they are brought, and where it puts down what has become of them; and the middle of the tongue that brings that up to there.
const RAILED: Vec3 = Vec3::new(0.0, 140.0, 0.0);
const BELT: Vec3 = Vec3::new(98.0, 26.0, 0.0);
const PLATE: Vec3 = Vec3::new(56.0, 12.0, -9.0);
const UP: f32 = 14.0;
/// Where the lids are hung; what the head bows from, and where the end of its neck is as it is drawn; and the middle of it, as it hangs behind the box.
const HINGE: [f32; 2] = [32.0, 74.5];
const HIP: Vec3 = Vec3::new(0.0, 96.0, 46.0);
const NAPE: Vec3 = Vec3::new(0.0, 153.8, 62.0);
const SKULL: Vec3 = Vec3::new(0.0, 112.0, 42.0);
/// So many degrees forward it goes for that to be over the middle of the box, and so much lower it is then.
const BOWS: f32 = 41.2;
const SINKS: f32 = 3.7;
/// The arms that let them down, and the small one.
const ARM: [[f32; 3]; 3] = [[50.0, 104.0, 42.0], [60.0, 148.0, 26.0], [23.0, 116.0, 28.0]];
const FEELER: [[f32; 3]; 3] = [[45.0, 66.0, -33.0], [66.0, 46.0, -54.0], [32.0, 48.0, -50.0]];

/// A plate that is bent two ways: `at` says where the corners of it are, `out` on which side of it one sees it, and it is so thick.
#[allow(clippy::too_many_arguments)]
fn shell(m: &mut M, [nu, nv]: [usize; 2], at: impl Fn(usize, usize) -> Vec3, out: Vec3, thick: f32, t: &str, under: &str, c: Rgb) {
    let p: Vec<Vec<Vec3>> = (0..=nu).map(|u| (0..=nv).map(|v| at(u, v)).collect()).collect();
    let (lo, hi) = p.iter().flatten().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, q| (a.0.min(*q), a.1.max(*q)));
    let d = out * thick;
    let round = |q: [Vec3; 4], o: Vec3| if ((q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2])).dot(o) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
    let (mut top, mut low) = (vec![], vec![]);
    for u in 0..nu {
        for v in 0..nv {
            let q = [p[u][v], p[u][v + 1], p[u + 1][v + 1], p[u + 1][v]];
            top.push((round(q, out), (v * 7 + u * 11) as f32));
            low.push((round(q.map(|x| x - d), -out), (v * 5 + u * 9) as f32));
        }
    }
    let mid = (lo + hi) * 0.5;
    let mut rim = |a: Vec3, b: Vec3| top.push((round([a, a - d, b - d, b], (a + b) * 0.5 - mid), 0.0));
    for u in 0..nu {
        rim(p[u][0], p[u + 1][0]);
        rim(p[u][nv], p[u + 1][nv]);
    }
    for v in 0..nv {
        rim(p[0][v], p[0][v + 1]);
        rim(p[nu][v], p[nu][v + 1]);
    }
    let half = ((hi - lo) * 0.5).max(Vec3::splat(0.4));
    m.faces(mid, half, Quat::IDENTITY, t, c, top);
    m.faces(mid - d, half, Quat::IDENTITY, under, W, low);
}
/// A bellows: so many folds between two heights, about an upright axis.
#[allow(clippy::too_many_arguments)]
fn folds(m: &mut M, x: f32, z: f32, y: [f32; 2], r: f32, n: usize, t: &str, c: Rgb) {
    let pts: Vec<[f32; 3]> = (0..=n * 2).map(|i| [x, y[0] + (y[1] - y[0]) * i as f32 / (n * 2) as f32, z]).collect();
    let rs: Vec<f32> = (0..=n * 2).map(|i| if i % 2 == 0 { r * 0.74 } else { r }).collect();
    m.horn(&pts, &rs, 8, t, c);
}

/// A dial, that looks `out`, with its needle on a joint: that points straight up as it is drawn.
fn dial(m: &mut M, at: [f32; 3], out: [f32; 3], r: f32, id: u8) {
    let (o, w) = (Vec3::from(at), Vec3::from(out).normalize_or(Vec3::NEG_Z));
    let up = (Vec3::Y - w * w.y).normalize_or(Vec3::Y);
    let x = up.cross(w);
    let c = |a: f32, b: f32, d: f32| (o + (w * d + x * a + up * b) * r).to_array();
    m.horn(&[c(0.0, 0.0, -0.5), c(0.0, 0.0, 0.12)], &[r * 1.2, r * 1.08], 10, "brass", OILED);
    m.horn(&[c(0.0, 0.0, 0.06), c(0.0, 0.0, 0.16)], &[r * 0.94], 10, "ceramic", hx(0xE8DCC0));
    for i in 0..7 {
        let (s, k) = (i as f32 * 39.0 - 117.0).to_radians().sin_cos();
        let p = |a: f32, b: f32| c(a * k + b * s, b * k - a * s, 0.18);
        let hot = i > 4;
        m.decal([p(-0.05, 0.84), p(-0.05, if hot { 0.50 } else { 0.62 }), p(0.05, if hot { 0.50 } else { 0.62 }), p(0.05, 0.84)], "plastic", if hot { hx(0xB02A1E) } else { hx(0x302A28) });
    }
    m.joint(id, c(0.0, 0.0, 0.26), |m| m.raw(c(0.0, 0.28, 0.26).into(), Vec3::new(r * 0.12, r * 0.96, r * 0.06), Quat::from_mat3(&Mat3::from_cols(x, up, w)).normalize(), ["plastic"; 3], hx(0xB02A1E)));
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // what its wings are made of: steel that has been hot, and shines like a beetle
    let (wing, sheen) = match (k.tier, k.kuro) { (0, _) => ("rust_heavy", W), (_, false) => ("blued", hx(0xB8B0B8)), (_, true) => ("blued", hx(0x8890B0)) };
    // ---- what it stands on
    m.b(0.0, 0.0, 4.0, 88.0, 4.0, 82.0, "steel_dark");
    m.b(0.0, 1.0, -37.4, 86.0, 2.6, 0.9, "hazard");
    m.b(-63.0, 0.0, -15.0, 46.0, 2.6, 34.0, k.joint);
    m.b(63.0, 0.0, 4.0, 46.0, 2.6, 62.0, k.joint);
    // four legs, bent, and bolted down by the feet: it squats there
    for q in LR {
        for (i, (z, zz)) in [(-24.0f32, -46.0f32), (2.0, 4.0), (30.0, 50.0)].into_iter().enumerate() {
            if q > 0.0 && i == 1 || q < 0.0 && i == 0 {
                continue;
            }
            let (a, b, c) = ([q * 36.0, 12.0, z], [q * 49.0, 31.0, (z + zz) * 0.5], [q * 58.0, 4.0, zz]);
            m.bone(a, b, 4.0, k.bone, k.tint);
            m.horn(&[b, [q * 57.0, 14.0, (z + zz * 3.0) * 0.25], c, [q * 60.0, 0.6, zz * 1.02]], &[4.2, 3.0, 2.0, 0.8], 6, k.bone, k.tint);
            m.horn(&[[b[0], b[1] - 0.4, b[2] - 4.0], [b[0], b[1] - 0.4, b[2] + 4.0]], &[3.4], 7, k.joint, W);
            m.b(c[0], 0.0, c[2], 13.0, 1.8, 10.0, k.plate);
        }
    }
    // ---- the box
    m.b(0.0, 4.0, 0.0, 72.0, 7.0, 60.0, k.plate);
    m.b(0.0, 11.0, 0.0, 66.0, 1.0, 54.0, "scorched");
    for (x, z) in [(-12.0f32, -12.0f32), (12.0, -12.0), (0.0, 8.0)] {
        m.b(x, 11.7, z, 16.0, 0.5, 9.0, "bio_grate");
    }
    for q in LR {
        for z in LR {
            let (x, z) = (q * 33.6, z * 27.6);
            m.b(x, 11.0, z, 7.0, 60.0, 7.0, k.joint);
            m.bone([x + q * 2.6, 8.0, z + z.signum() * 2.8], [x + q * 2.2, 74.0, z + z.signum() * 2.4], 4.0, k.bone, k.tint);
        }
        // the rim the lids lie on
        m.b(q * 33.4, 70.0, 0.0, 7.4, 3.4, 48.4, k.joint);
        m.horn(&[[q * HINGE[0], HINGE[1], -29.0], [q * HINGE[0], HINGE[1], 28.0]], &[1.7], 6, "brushed", W);
        // it is lit inside, so that one can see
        if on { m.glow(q * 29.2, 30.0, -25.6, 1.2, 34.0, 1.6, "lamp_tube", hx(0xE8F0E0)) } else { m.b(q * 29.2, 30.0, -25.6, 1.2, 34.0, 1.6, "glass_dark") }
    }
    m.b(0.0, 70.0, -27.4, 60.4, 5.0, 6.6, k.joint);
    m.b(0.0, 70.0, 27.4, 60.4, 5.0, 6.6, k.joint);
    // two of its walls stand; behind the others there is only what pushes them
    m.b(-36.0, 11.0, 0.0, 2.6, 59.0, 48.4, "cast_black");
    m.b(0.0, 11.0, 29.6, 60.4, 59.0, 2.6, "cast_black");
    m.b(31.6, 53.0, -9.5, 4.8, 17.0, 27.6, "cast_black");
    m.b(31.6, 12.0, 14.4, 4.8, 58.0, 20.0, "cast_black");
    // ribs round that, from behind to the front
    for i in 0..3 {
        let y = 64.0 - i as f32 * 12.0;
        m.horn(&[[-36.4, y, 25.0], [-41.6, y - 0.6, 12.0], [-42.8, y - 2.2, -4.0], [-37.6, y - 5.0, -23.0]], &[2.4, 2.2, 1.7, 0.9], 6, k.bone, k.tint);
        m.horn(&[[3.0, y - 2.0, 33.6], [-13.0, y - 2.6, 35.0], [-27.0, y - 5.0, 34.0], [-34.0, y - 9.0, 30.6]], &[2.2, 2.0, 1.6, 0.9], 6, k.bone, k.tint);
        m.horn(&[[-2.0, y - 2.0, 33.6], [13.0, y - 2.6, 35.0], [27.0, y - 5.0, 34.0], [34.0, y - 9.0, 30.6]], &[2.2, 2.0, 1.6, 0.9], 6, k.bone, k.tint);
        m.horn(&[[33.6, y + 1.0, 25.0], [37.8, y + 0.4, 17.0], [38.4, y - 1.0, 11.0], [34.0, y - 2.6, 6.8]], &[2.2, 2.0, 1.5, 0.8], 6, k.bone, k.tint);
    }
    // (somebody has counted something there, on the inside, with whatever they had)
    m.decal([[29.1, 60.0, 5.0], [29.1, 42.0, 5.0], [29.1, 42.0, 23.0], [29.1, 60.0, 23.0]], "tally", hx(0xB8B0A8));
    for z in [-24.4f32, 5.4] {
        m.b(34.8, 12.0, z, 2.6, 42.0, 2.2, "brushed");
    }
    // ---- the front of it: bars as thick as a wrist, and a brow over them
    m.b(0.0, 11.0, -27.0, 60.4, 3.0, 5.6, "brushed");
    for x in [-24.0f32, -14.4, -4.8, 4.8, 14.4, 24.0] {
        m.horn(&[[x, 12.0, -26.4], [x, 26.0, -28.4], [x * 1.01, 42.0, -29.2], [x, 58.0, -28.4], [x, 72.0, -26.4]], &[2.3, 1.8, 1.7, 1.8, 2.3], 6, k.bone, k.tint);
        // (worn bright at one height)
        m.horn(&[[x, 37.0, -29.0], [x, 48.0, -29.0]], &[1.86], 6, "brushed", W);
    }
    for y in [25.0f32, 57.0] {
        m.b(0.0, y, -27.2, 60.4, 2.0, 1.4, "brushed");
    }
    m.horn(&[[-37.0, 66.0, -30.0], [-22.0, 74.0, -34.0], [0.0, 77.0, -35.5], [22.0, 74.0, -34.0], [37.0, 66.0, -30.0]], &[3.2, 3.6, 4.0, 3.6, 3.2], 7, k.bone, k.tint);
    // a gutter under them, for what falls out: a comb, a ring, buttons, a glass out of somebody's eye
    m.b(0.0, 4.0, -33.6, 60.0, 1.4, 7.0, k.joint);
    m.b(0.0, 5.0, -36.6, 60.0, 3.0, 1.0, "brushed");
    m.b(-17.0, 5.4, -33.8, 4.4, 0.6, 1.2, "bio_bone");
    m.r(8.0, 5.8, -34.2, 1.6, 1.6, 0.5, [70.0, 0.0, 0.0], "brass", W);
    m.r(-3.0, 6.0, -32.8, 2.0, 2.0, 1.4, [40.0, 20.0, 0.0], "lens", W);
    for (x, z) in [(-23.0f32, -34.6f32), (-9.0, -33.0), (13.0, -33.4), (16.0, -35.0), (22.0, -32.6)] {
        m.r(x, 5.7, z, 1.1, 0.5, 1.1, [0.0, x * 9.0, 0.0], ["brass", "copper", "wax"][x.abs() as usize % 3], W);
    }

    // ---- the lids: a beetle's
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(LID[i], [q * HINGE[0], HINGE[1], 0.0], |m| {
            const Z: [f32; 9] = [-25.6, -21.0, -14.0, -8.0, 0.0, 8.0, 14.0, 20.0, 25.0];
            let seam = |v: usize| [0.4f32, 0.4, 0.4, 5.6, 9.0, 5.6, 0.4, 0.4, 0.4][v];
            let at = move |u: usize, v: usize| {
                let (a, z) = ([0.0f32, 0.30, 0.68, 1.0][u], Z[v]);
                let x = 32.6 + (seam(v) - 32.6) * a;
                let end = (z.abs() / 26.0).powi(4);
                Vec3::new(q * x, [73.2f32, 76.6, 77.6, 76.8][u] - end * [0.0f32, 1.4, 1.8, 1.6][u], z * (1.0 - 0.07 * end * (1.0 - a)))
            };
            shell(m, [3, 8], at, Vec3::Y, 1.2, wing, "cast_black", sheen);
            // the lines along it that a beetle has
            for u in 1..3 {
                for d in [-0.10f32, 0.12] {
                    let pts: Vec<[f32; 3]> = (0..=4).map(|n| { let v = n * 2; let p = at(u, v).lerp(at(if d > 0.0 { u + 1 } else { u - 1 }, v), d.abs() * 1.6); [p.x, p.y + 0.1, p.z] }).collect();
                    m.horn(&pts, &[0.3, 0.45, 0.5, 0.45, 0.3], 4, wing, sheen.scale(0.7));
                }
            }
            // and what stiffens it underneath
            for z in [-19.0f32, 19.0] {
                m.horn(&[[q * 32.0, 73.0, z], [q * 22.0, 74.4, z], [q * 10.0, 74.9, z], [q * 1.4, 74.4, z]], &[1.4, 1.2, 1.0, 0.7], 5, k.bone, k.tint);
            }
            m.cog([q * HINGE[0], HINGE[1], -33.0], [0.0, 0.0, 1.0], 5.0, 2.4, 11, "brass", OILED);
            m.joint(ROOF[i], [q * 14.6, 71.0, 0.0], |m| {
                m.b(q * 14.6, 70.8, 0.0, 28.4, 1.6, 45.2, k.joint);
                for z in [-17.0f32, -5.8, 5.8, 17.0] {
                    m.b(q * 14.6, 70.0, z, 27.6, 1.0, 10.0, if z.abs() > 10.0 { "scorched" } else { "steel" });
                }
                for z in [-15.0f32, 15.0] {
                    m.b(q * 15.6, 72.2, z, 24.0, 1.2, 1.6, k.joint);
                }
                // (dents, each as large as the crown of a head)
                for (x, z) in [(6.0f32, -9.0f32), (9.0, -11.0), (13.6, -6.4), (4.8, 4.0)] {
                    m.horn(&[[q * x, 70.4, z], [q * x, 69.88, z]], &[3.0, 3.6], 8, "cast_black", hx(0xC0B8B0));
                }
            });
        });
        m.joint(PINION[i], [q * 38.4, 69.2, -33.0], |m| m.cog([q * 38.4, 69.2, -33.0], [0.0, 0.0, 1.0], 3.0, 2.4, 7, "steel", W));
        m.horn(&[[q * 38.4, 69.2, -35.0], [q * 38.4, 69.2, -28.0]], &[1.0], 6, k.joint, W);
    }
    // four hooks at the corners of it, that take hold of the head when it has come down
    for (i, id) in DOG.into_iter().enumerate() {
        let (x, z) = ([-1.0f32, 1.0, -1.0, 1.0][i], [-1.0f32, -1.0, 1.0, 1.0][i]);
        let o = [x * 39.0, 72.0, z * 29.5];
        m.joint(id, o, |m| {
            let at = |out: f32, y: f32| [o[0] + x * out * 0.80, o[1] + y, o[2] + z * out * 0.60];
            m.horn(&[at(0.6, 1.0), at(-3.0, -11.9), at(-1.1, -25.9), at(8.7, -35.0), at(18.6, -33.8)], &[2.8, 2.5, 2.6, 2.0, 0.9], 6, k.bone, k.tint);
            m.taper(at(-0.4, -9.0), at(1.6, -24.0), [3.4, 3.4], [2.8, 2.4], 0.0, k.plate, k.coat);
        });
        m.horn(&[[o[0] - z * 2.6, o[1], o[2] + x * 2.6], [o[0] + z * 2.6, o[1], o[2] - x * 2.6]], &[1.9], 6, "brushed", W);
    }

    // ---- the long one, from the right as one stands before it: a body on its side
    let (y, z) = (19.0, -15.0);
    m.horn(&[[-37.0, y, z], [-42.0, y, z], [-42.0, y, z], [-78.0, y, z], [-78.0, y, z], [-83.0, y, z]], &[14.6, 14.6, 12.0, 12.4, 14.4, 14.4], 12, k.plate, k.coat);
    m.lathe([-83.0, y, z], [-1.0, 0.0, 0.0], &[[12.8, 0.0], [11.4, 2.4], [7.0, 4.4], [0.0, 5.2]], 12, k.bone, k.tint);
    for i in 0..4 {
        let x = -46.6 - i as f32 * 8.6;
        m.rib([x, y, z + 12.6], 13.6, 27.0, 0.0, 1.7, 50.0, k.bone, k.tint);
    }
    for (a, b) in [(0.7f32, 0.7f32), (0.7, -0.7), (-0.7, 0.7), (-0.7, -0.7)] {
        m.horn(&[[-37.0, y + a * 18.4, z + b * 18.4], [-86.0, y + a * 18.4, z + b * 18.4]], &[1.2], 6, "brushed", W);
    }
    // its pump, on its back; and the mug of whoever minds it
    m.b(-60.0, 30.4, z, 15.0, 2.6, 13.0, k.joint);
    m.joint(LUNG[1], [-60.0, 33.0, z], |m| {
        folds(m, -60.0, z, [33.0, 45.0], 6.0, 3, "rubber", RUB);
        m.round([-60.0, 45.0, z], [-60.0, 46.6, z], 5.4, 5.0, 8, k.joint, W);
    });
    m.joint(MUG, [-73.0, 31.2, z - 3.0], |m| {
        m.round([-73.0, 31.0, z - 3.0], [-73.0, 35.0, z - 3.0], 1.7, 1.9, 7, "ceramic", hx(0xC8C0B0));
        m.b(-75.3, 32.0, z - 3.0, 1.2, 2.0, 0.6, "ceramic");
    });
    dial(m, [-49.0, 38.6, z - 9.0], [0.0, 0.16, -1.0], 5.0, NEEDLE[1]);
    m.horn(&[[-49.0, 29.0, z - 4.0], [-49.0, 38.6, z - 7.4]], &[1.2], 6, "brass", OILED);
    m.joint(LONGROD, [-31.0, 16.0, -16.0], |m| {
        for z in [-19.0f32, -12.6] {
            m.horn(&[[-31.0, 15.4, z], [-79.0, 15.4, z]], &[2.1], 6, "brushed", W);
        }
        // (the wall it pushes: plates that slide under one another, for it has to be as low as whatever there is above it)
        m.joint(LONG, [-29.0, LOW.y, LOW.z], |m| {
            m.b(-31.2, 12.0, 0.0, 2.8, 57.6, 45.4, "cast_black");
            for i in 0..6 {
                m.taper([-29.6, 12.6 + i as f32 * 9.6, 0.0], [-29.4, 21.6 + i as f32 * 9.6, 0.0], [1.2, 45.0], [0.5, 45.0], 0.0, "steel", hx(0xB0A8A0));
            }
        });
    });
    m.joint(LONGSLEEVE, [-34.0, 16.0, -16.0], |m| {
        for z in [-19.0f32, -12.6] {
            m.horn(&[[-34.4, 15.4, z], [-80.0, 15.4, z]], &[2.9], 6, "steel_dark", W);
        }
    });
    // three bottles behind it: each of the three has its own
    for (i, (x, h)) in [(-50.0f32, 66.0f32), (-65.0, 80.0), (-80.0, 58.0)].into_iter().enumerate() {
        let z = 24.0;
        m.lathe([x, 2.0, z], [0.0, 1.0, 0.0], &[[5.0, 0.0], [6.8, 2.0], [6.8, h - 8.0], [5.4, h - 3.0], [2.2, h], [2.2, h + 3.0], [0.0, h + 3.0]], 9, k.plate, k.coat);
        m.rib([x, h * 0.62, z + 7.4], 7.6, 15.0, 1.0, 1.1, 60.0, k.bone, k.tint);
        m.gut(&[[x, h + 4.0, z], [x + 1.0, h + 11.0, z + 2.0], [x + 6.0, h + 10.0, z + 8.0], [x + 9.0, h - 10.0, z + 10.0], [-44.0, 60.0 - i as f32 * 12.0, 30.0], [-34.0, 50.0 - i as f32 * 14.0, 33.0]], 1.5, k.hose, RUB);
    }
    m.b(-65.0, 34.0, 32.6, 46.0, 4.0, 2.0, k.joint);

    // ---- the short one, from behind
    let (x, y) = (22.0, 19.0);
    m.horn(&[[x, y, 30.0], [x, y, 34.0], [x, y, 34.0], [x, y, 56.0], [x, y, 56.0], [x, y, 60.0]], &[11.0, 11.0, 8.6, 8.6, 10.6, 10.6], 10, k.plate, k.coat);
    m.lathe([x, y, 60.0], [0.0, 0.0, 1.0], &[[9.0, 0.0], [7.0, 2.6], [0.0, 4.0]], 10, k.bone, k.tint);
    m.joint(LUNG[2], [x, 28.0, 45.0], |m| {
        folds(m, x, 45.0, [28.0, 39.0], 5.4, 3, "rubber", RUB);
        m.round([x, 39.0, 45.0], [x, 40.6, 45.0], 4.8, 4.4, 8, k.joint, W);
    });
    m.joint(BACKROD, [x, y, 27.0], |m| {
        for x in [19.4f32, 26.0] {
            m.horn(&[[x, 15.4, 26.0], [x, 15.4, 57.0]], &[2.1], 6, "brushed", W);
        }
        m.joint(BACK, [HIGH.x, LOW.y, 23.0], |m| {
            m.b(0.0, 12.0, 25.6, 57.6, 57.6, 2.8, "cast_black");
            for i in 0..6 {
                m.taper([0.0, 12.6 + i as f32 * 9.6, 24.2], [0.0, 21.6 + i as f32 * 9.6, 23.8], [57.2, 1.2], [57.2, 0.5], 0.0, "steel", hx(0xB0A8A0));
            }
        });
    });
    dial(m, [40.6, 62.0, -20.0], [0.5, 0.1, -1.0], 4.2, NEEDLE[2]);
    m.horn(&[[36.0, 58.0, -20.0], [40.0, 61.0, -18.6]], &[1.3], 6, "brass", OILED);

    // ---- the door at the side of it: slats, that go up behind one another like an eyelid
    for (i, id) in SLAT.into_iter().enumerate() {
        let (y, x) = (12.0 + (3 - i) as f32 * 10.3, 29.6 + i as f32 * 1.2);
        m.joint(id, [x, y, -9.5], |m| {
            m.taper([x + 0.7, y, -9.5], [x + 0.2, y + 11.0, -9.5], [1.3, 27.4], [0.7, 27.4], 0.0, if i == 3 { "rubber" } else { k.plate }, if i == 3 { hx(0x707078) } else { k.coat });
        });
    }
    // ---- and what comes out to it: a tongue, on a throat that lifts it as high as the belt
    m.joint(THROAT, [PLATE.x, 2.6, PLATE.z], |m| folds(m, PLATE.x, PLATE.z, [2.6, 9.4], 9.4, 4, "rubber", RUB));
    m.joint(TONGUE, PLATE.into(), |m| {
        let at = |u: usize, v: usize| {
            let (a, b) = (u as f32 / 6.0, v as f32 / 4.0 * 2.0 - 1.0);
            // (blunt in front, and broadest a little before that)
            let wide = [13.0f32, 13.4, 13.8, 14.0, 13.6, 12.0, 7.6][u];
            Vec3::new(PLATE.x - 19.0 + a * 36.0, PLATE.y - 0.1 + 0.9 * b.abs().powi(3) - [0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 1.2][u], PLATE.z + b * wide)
        };
        shell(m, [6, 4], at, Vec3::Y, 2.2, "windpipe", "rubber", hx(0x8A7078));
        m.round([PLATE.x, 8.6, PLATE.z], [PLATE.x, 10.4, PLATE.z], 8.0, 9.0, 8, k.joint, W);
    });

    // ---- a wheel, that keeps the oil going
    let o = [68.0, 27.0, 33.0];
    m.joint(WHEEL, o, |m| m.flywheel(o, [0.0, 0.0, 1.0], 21.0, 5.0, 6, k.bone, k.tint));
    m.horn(&[[o[0], o[1], 24.0], [o[0], o[1], 46.0]], &[2.2], 6, "brushed", W);
    for z in [25.0f32, 43.0] {
        m.taper([o[0], 2.4, z], [o[0], o[1] + 2.0, z], [15.0, 4.0], [6.0, 3.4], 0.0, k.plate, k.coat);
    }
    m.b(52.0, 2.4, 43.0, 18.0, 15.0, 13.0, "greeble_dark");
    m.gut(&[[44.0, 12.0, 43.0], [36.0, 20.0, 50.0], [22.0, 30.0, 56.0], [22.0, 27.0, 50.0]], 1.7, k.hose, RUB);

    // ---- what it bows from: two legs behind the box, and a girdle across
    for q in LR {
        m.taper([q * 41.0, 2.0, 51.0], [q * 40.0, 24.0, 50.0], [15.0, 17.0], [9.0, 11.0], 0.0, k.plate, k.coat);
        m.bone([q * 40.0, 22.0, 50.0], [q * 38.0, 96.0, 47.0], 6.4, k.bone, k.tint);
        m.taper([q * 43.4, 30.0, 50.0], [q * 42.0, 84.0, 48.0], [3.0, 11.0], [2.0, 7.0], 0.0, k.plate, k.coat);
        m.horn(&[[q * 21.0, HIP.y, HIP.z], [q * 34.0, HIP.y, HIP.z]], &[7.0, 6.4], 9, k.joint, W);
        m.horn(&[[q * 36.0, 96.0, 46.0], [q * 50.0, 104.0, 42.0]], &[6.6, 5.0], 8, k.bone, k.tint);
        // the masts that the cords go over
        m.truss([q * 44.0, 98.0, 56.0], [q * 41.0, 168.0, 57.0], 7.6, 1.4, k.joint, W);
        m.b(q * 41.0, 161.0, 57.0, 10.6, 2.4, 10.6, k.joint);
        m.b(q * 41.0, 167.4, 57.0, 9.6, 2.0, 9.6, k.joint);
        m.caged([q * 41.0, 172.6, 57.0], 2.8, hx(0xFF6030), on);
        m.horn(&[[q * 13.0 - 1.6, 167.0, 57.0], [q * 13.0, 167.0, 57.0], [q * 13.0 + 1.6, 167.0, 57.0]], &[5.4, 4.4, 5.4], 9, "steel", W);
        m.round([q * 18.0, 166.8, 57.0], [q * 22.4, 166.4, 57.0], 3.9, 3.7, 7, k.joint, W);
    }
    m.horn(&[[-44.0, 163.0, 57.0], [-20.0, 167.0, 57.0], [0.0, 168.0, 57.0], [20.0, 167.0, 57.0], [44.0, 163.0, 57.0]], &[2.6, 3.0, 2.8, 3.0, 2.6], 7, k.bone, k.tint);
    m.spine([0.0, 30.0, 56.0], [0.0, 98.0, 56.0], 7, 6.6, [0.0, 0.0, 1.0], 1.0, k.bone, k.tint);
    m.horn(&[[-24.0, 94.0, 47.0], [0.0, 90.0, 55.0], [24.0, 94.0, 47.0]], &[5.0, 5.4, 5.0], 8, k.bone, k.tint);
    // ---- and what bows
    m.joint(NECK, HIP.into(), |m| {
        for q in LR {
            m.bone([q * 27.0, HIP.y, HIP.z], [q * 27.0, NAPE.y, NAPE.z], 5.4, k.bone, k.tint);
            m.taper([q * 30.6, HIP.y + 8.0, HIP.z + 2.0], [q * 30.0, NAPE.y - 8.0, NAPE.z - 2.0], [2.6, 10.0], [2.0, 6.0], 0.0, k.plate, k.coat);
            m.hose([q * 22.0, HIP.y + 4.0, HIP.z + 3.0], [q * 20.0, NAPE.y - 3.0, NAPE.z - 2.0], 5.0, 1.5, k.hose, RUB);
        }
        m.horn(&[[-32.0, NAPE.y, NAPE.z], [32.0, NAPE.y, NAPE.z]], &[4.0], 8, k.joint, W);
        m.joint(HEAD, NAPE.into(), |m| {
            let [x, y, z] = SKULL.to_array();
            // a neck of three pieces, and the long skull that has the ram in it
            m.spine([x, y + 20.0, z + 5.0], [x, NAPE.y + 1.0, NAPE.z], 3, 8.0, [0.0, 0.4, 1.0], 0.0, k.bone, k.tint);
            for q in LR {
                m.taper([x + q * 9.0, NAPE.y, NAPE.z], [x + q * 9.4, y + 14.0, z + 8.0], [5.0, 8.0], [4.0, 11.0], 0.0, k.bone, k.tint);
            }
            m.lathe([x, y, z], [0.0, 1.0, 0.0], &[[9.4, -22.0], [16.4, -21.6], [16.4, -17.4], [13.0, -16.0], [14.4, 8.0], [12.6, 16.0], [7.0, 21.4], [0.0, 23.0]], 12, k.plate, k.coat);
            for i in 0..4 {
                m.rib([x, y - 11.0 + i as f32 * 7.0, z + 14.2], 15.0 - i as f32 * 0.5, 30.0 - i as f32 * 0.6, 3.6, 1.8, 58.0, k.bone, k.tint);
            }
            // where one would look for a face there is a dial
            dial(m, [x, y + 3.0, z - 15.2], [0.0, -0.10, -1.0], 6.4, NEEDLE[0]);
            m.joint(LUNG[0], [x, y - 14.0, z], |m| {
                for q in LR {
                    folds(m, x + q * 17.4, z + 3.0, [y - 14.0, y + 1.0], 4.4, 4, "rubber", RUB);
                }
            });
            for q in LR {
                m.b(x + q * 16.6, y - 17.0, z + 3.0, 9.0, 3.0, 8.0, k.joint);
                m.gut(&[[x + q * 17.4, y + 2.0, z + 3.0], [x + q * 18.0, y + 14.0, z + 4.0], [x + q * 13.0, y + 27.0, z + 9.0], [x + q * 10.0, NAPE.y + 2.0, NAPE.z + 5.0]], 1.6, k.hose, RUB);
            }
            m.joint(SHANK, [x, y - 20.0, z], |m| m.horn(&[[x, y - 22.6, z], [x, y + 18.0, z]], &[6.0], 9, "brushed", OILED));
            m.joint(FOOT, [x, y - 22.0, z], |m| {
                m.horn(&[[x, y - 23.0, z], [x, y + 17.0, z]], &[4.2], 8, "brushed", W);
                m.round([x, y - 26.0, z], [x, y - 22.6, z], 7.4, 6.4, 9, k.joint, W);
            });
        });
    });
    for (i, q) in LR.into_iter().enumerate() {
        let a = [q * 13.0, 161.6, 57.0];
        m.joint(CORD[i], a, |m| m.horn(&[a, [a[0], a[1] - 30.0, a[2]]], &[0.8], 5, "cable_black", W));
    }

    // ---- the two that let them down
    for (i, q) in LR.into_iter().enumerate() {
        let [a, b, c] = ARM.map(|p| [p[0] * q, p[1], p[2]]);
        let [i0, i1, i2, f0, f1, f2, th] = HAND[i];
        m.limbed([i0, i1, i2], [a, b, c], 4.6, &k, |m| {
            let at = |x: f32, y: f32, z: f32| [c[0] + q * x, c[1] + y, c[2] + z];
            m.taper(at(0.0, -0.6, 0.0), at(0.0, -9.0, 0.0), [4.6, 6.4], [3.4, 10.0], 0.0, k.plate, k.coat);
            // (padded: nobody is to be scratched)
            m.taper(at(-2.0, -1.8, 0.0), at(-1.8, -8.8, 0.0), [1.8, 5.6], [1.6, 9.0], 0.0, "leather", hx(0xA89888));
            for (n, id) in [f0, f1, f2].into_iter().enumerate() {
                let z = (n as f32 - 1.0) * 3.5;
                m.joint(id, at(0.0, -9.0, z), |m| {
                    m.horn(&[at(0.0, -8.4, z), at(1.4, -13.0, z * 1.1), at(0.9, -17.0, z * 1.1), at(-1.6, -21.0, z), at(-3.4, -22.8, z * 0.9)], &[1.5, 1.2, 1.35, 0.95, 0.35], 6, k.bone, k.tint);
                    m.taper(at(-0.4, -12.0, z * 1.1), at(-0.9, -19.0, z), [1.3, 1.9], [1.0, 1.4], 0.0, "rubber", RUB);
                });
            }
            m.joint(th, at(0.4, -3.6, -4.0), |m| m.horn(&[at(0.4, -3.6, -3.6), at(0.0, -6.0, -7.6), at(-1.4, -10.0, -8.8), at(-3.4, -13.0, -8.0)], &[1.5, 1.3, 1.1, 0.4], 6, k.bone, k.tint));
        });
    }

    // ---- and the small one in front, that looks, and wipes
    let [a, b, c] = FEELER;
    m.b(41.0, 63.0, -32.6, 8.0, 6.0, 5.0, k.joint);
    m.limbed(PALP, [a, b, c], 2.5, &k, |m| {
        let at = |x: f32, y: f32, z: f32| [c[0] + x, c[1] + y, c[2] + z];
        m.round(at(0.0, 0.6, 0.0), at(0.0, -4.0, 0.0), 2.6, 3.8, 9, k.plate, k.coat);
        m.decal([at(2.8, -4.2, -2.8), at(-2.8, -4.2, -2.8), at(-2.8, -4.2, 2.8), at(2.8, -4.2, 2.8)], "lens", W);
        for i in 0..6 {
            let (n, r) = (i as f32 / 6.0 * std::f32::consts::TAU).sin_cos();
            let q = at(n * 3.9, -4.2, r * 3.9);
            if on { m.glow(q[0], q[1], q[2], 1.1, 0.7, 1.1, "lamp_white", if k.kuro { hx(0xC8F4FF) } else { hx(0xFFE8C0) }) } else { m.b(q[0], q[1], q[2], 1.1, 0.7, 1.1, "glass_dark") }
        }
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(TIP[i], at(q * 3.4, -1.0, 0.0), |m| {
                m.horn(&[at(q * 3.0, -1.0, 0.0), at(q * 6.4, -4.6, 0.0), at(q * 6.8, -9.0, 0.0), at(q * 5.4, -13.0, 0.0)], &[1.2, 1.0, 0.9, 0.7], 5, k.bone, k.tint);
                m.horn(&[at(q * 5.9, -13.0, 0.0), at(q * 4.7, -13.0, 0.0)], &[1.5], 7, "rubber", RUB);
            });
        }
        // a pad of leather, dark in the middle
        m.joint(PAD, at(0.0, -1.0, 3.0), |m| {
            m.horn(&[at(0.0, -1.0, 2.6), at(0.0, -1.6, 7.0)], &[0.9], 5, "brass", OILED);
            m.b(c[0], c[1] - 4.0, c[2] + 8.0, 8.0, 5.0, 2.4, "apron");
        });
    });
}

// ---------------------------------------------------------------------------------------- how far the walls have come

/// Which of the three it is (in what order they come is not always the same), for which time, and how the way is shared out between the times.
/// All of that is in the number of a beat: there is nothing else to know it by.
#[derive(Clone, Copy)]
struct Step {
    n: usize,
    round: usize,
    table: usize,
    other: bool,
}
/// How much of the way there is left after each time: 1 is all of the room, and 0 is none but what they take up.
const LEFT: [&[f32]; 5] = [&[1.0, 0.44, 0.20], &[1.0, 0.56, 0.32, 0.18], &[1.0, 0.66, 0.20], &[1.0, 0.66, 0.40, 0.18], &[1.0, 0.24]];
impl Step {
    fn arg(self) -> u8 {
        (self.n | self.round << 2 | self.table << 4) as u8 | (self.other as u8) << 7
    }
    fn of(a: u8) -> Step {
        let table = (a >> 4 & 7) as usize % LEFT.len();
        Step { n: (a & 3).min(2) as usize, round: ((a >> 2 & 3) as usize).min(LEFT[table].len() - 2), table, other: a >> 7 == 1 }
    }
    /// From above, along, from behind: 0, 1, 2.
    fn ram(self) -> usize {
        if self.round > 0 && self.other { [1, 2, 0][self.n] } else { self.n }
    }
    /// How far each of them has come before that, and after.
    fn left(self, after: bool) -> [f32; 3] {
        std::array::from_fn(|r| {
            let at = (0..3).find(|n| Step { n: *n, ..self }.ram() == r).unwrap_or(0);
            LEFT[self.table][self.round + (at < self.n || after && at == self.n) as usize]
        })
    }
}
/// How each of them goes about it: the one from above in long breaths, the long one without a stop, and the one from behind in jerks.
fn stroke(ram: usize, k: f32) -> f32 {
    let steps = |n: f32, k: f32| ((k * n).floor() + ease(((k * n).fract() * 1.35).min(1.0))) / n;
    match ram { 0 => steps(3.0, k), 1 => 0.3 * k + 0.7 * ease(k), _ => steps(5.0, k) }.min(1.0)
}
/// And how far all three of them have come now.
fn left(c: &Cue) -> [f32; 3] {
    let b = c.beat;
    let q = Step::of(b.arg);
    match b.what {
        PUSH | DOWN => {
            let (from, to) = (q.left(false), q.left(true));
            // (it stops when somebody speaks, as far as it can, and then it makes up for that)
            let k = stroke(q.ram(), ((c.k - 0.06) / 0.88).clamp(0.0, 1.0));
            std::array::from_fn(|i| from[i] + (to[i] - from[i]) * k)
        }
        EASE => { let mut v = q.left(true); v[q.ram()] += 0.05 * c.over(0.04, 0.22, 0.62, 0.98); v }
        WAIT => q.left(true),
        // all of them together, and three times over
        CRUSH => { let k = ((c.k - 0.04) / 0.80).clamp(0.0, 1.0); q.left(true).map(|v| v * (1.0 - 0.40 * ease((k * 3.4).min(1.0)) - 0.34 * ease(((k - 0.32) * 3.6).clamp(0.0, 1.0)) - 0.26 * ease(((k - 0.66) * 3.0).clamp(0.0, 1.0)))) }
        HUSH | RISE | OUT | TURN | WIPE | GIVE => [0.0; 3],
        _ => [1.0; 3],
    }
}
/// How long an edge of the cube is; and when it has been given away nobody knows that any more, but the number of the beat. (And whether they took any trouble over it.)
fn edge(c: &Cue, l: &Cargo) -> f32 {
    if matches!(c.beat.what, GIVE | RESTS) { (c.beat.arg & 127) as f32 * 0.25 } else if l.sort == Sort::Cube { l.half.x * 2.0 } else { l.edge() }
}
fn gives(l: &Cargo) -> u8 {
    (l.edge() * 4.0).round().min(127.0) as u8 | (!l.soul as u8) << 7
}
fn rough(c: &Cue) -> bool {
    c.beat.arg >= 128
}
/// So wide, so high and so deep is what is left of the room, if that is how far they have come.
fn room(e: f32, left: [f32; 3]) -> Vec3 {
    let all = HIGH - LOW;
    Vec3::new(e + (all.x - e) * left[1], e + (all.y - e) * left[0], e + (all.z - e) * left[2])
}

/// Where whoever is in it is; which way round, how far folded, and squeezed how much.
#[derive(Clone, Copy)]
struct Whom {
    at: Vec3,
    turn: Quat,
    curl: f32,
    size: Vec3,
}
impl Whom {
    fn to(self, o: Whom, k: f32) -> Whom {
        Whom { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k), curl: self.curl + (o.curl - self.curl) * k, size: self.size.lerp(o.size, k) }
    }
}
fn railed(l: &Cargo) -> Whom {
    Whom { at: RAILED + Vec3::Y * l.lift(), turn: Quat::IDENTITY, curl: 0.0, size: Vec3::ONE }
}
/// With the soles just over the floor of it, and the face over the rim.
fn mouth(l: &Cargo) -> Whom {
    let y = LOW.y + if l.sort == Sort::Body { l.long().max(48.0) } else { 50.0 };
    Whom { at: Vec3::new(0.0, y, 0.4 * within(l, HIGH - LOW, false).at.z), turn: Quat::IDENTITY, curl: 0.10, size: Vec3::ONE }
}
/// How somebody fits into a room of that size: as near to the bars as they can get, folded as far as they have to be, and the rest is done to them. If the
/// head is to be `free`, it is only the rest of them that has to fit.
fn within(l: &Cargo, r: Vec3, free: bool) -> Whom {
    let s = l.arm / 17.5;
    let body = l.sort == Sort::Body;
    let legs = l.has(Seat::LegL) || l.has(Seat::LegR);
    let up = if free { 0.0 } else if !body && l.sort != Sort::Head { l.half.y } else if l.has(Seat::Head) { l.head[0] + 0.8 } else { 2.0 };
    // from the end of the neck to the lowest of them, as they crouch, and folded up as small as they go; and the same to the front
    let (low, least) = if !body { let y = if l.sort == Sort::Head { 0.3 } else { l.half.y }; (y, y) } else if legs { (l.long() + 1.0, 0.84 * l.hip[1] + 0.16 * l.leg + 4.4 * s) } else { (l.hip[1] + 4.0, 0.84 * l.hip[1] + 3.0) };
    let curl = if !body { 0.0 } else { ((up + low - r.y) / (low - least).max(0.5)).clamp(0.5, 1.0) };
    let down = low + (least - low) * curl;
    let half = if body { l.shoulder[0] + 3.2 * s } else if l.sort == Sort::Head { l.head[1] * 0.5 + 0.8 } else { l.half.x };
    let front = if !body { if l.sort == Sort::Head { l.head[1] * 0.5 + 1.4 } else { l.half.z } } else if legs { 5.0 * s + (0.30 * l.hip[1] + 0.56 * l.leg) * curl } else { 7.0 * s + 0.3 * l.hip[1] * curl };
    let back = if body { l.half.z + 0.6 } else { front };
    let size = Vec3::new(r.x / (half * 2.0), r.y / (up + down), r.z / (front + back)).clamp(Vec3::splat(if free { 0.86 } else { 0.0 }), Vec3::ONE);
    let x = (HIGH.x - r.x + half * size.x).max(0.0).min(HIGH.x - half * size.x);
    // (the more there is on it, the lower they hang it)
    Whom { at: Vec3::new(x, LOW.y + (down * size.y).min(r.y - up * size.y).max(1.0), LOW.z + front * size.z), turn: Quat::from_rotation_x(-0.10 - 0.16 * (1.0 - size.y)), curl: if body { 0.10 + 0.84 * curl } else { 0.0 }, size }
}
/// Is this the way in which the head is left out of it?
fn out(c: &Cue) -> bool {
    c.way == 1
}
fn whom(c: &Cue, l: &Cargo) -> Whom {
    let seat = || within(l, HIGH - LOW, out(c));
    match c.beat.what {
        IDLE | OPEN | TAKE => railed(l),
        LOWER => railed(l).to(mouth(l), c.from(0.06, 1.0)),
        FOLD => mouth(l).to(seat(), c.from(0.04, 0.70)),
        CUP | TUCK | SHUT | LOOK | BOW => seat(),
        _ => {
            let r = room(edge(c, l), left(c));
            let w = within(l, r, out(c));
            // (just before it, the end of their neck is where the middle of the cube is going to be)
            let mid = Whom { at: Vec3::new(HIGH.x - r.x * 0.5, LOW.y + r.y * 0.5, LOW.z + r.z * 0.5), ..w };
            if c.is(CRUSH) { w.to(mid, c.from(c.beat.when - 0.16, c.beat.when)) } else { w }
        }
    }
}
/// Where the cube is, which way round, and how much larger than it is going to be.
fn cube(c: &Cue, l: &Cargo) -> Whom {
    let h = edge(c, l) * 0.5;
    let still = |at: Vec3, turn: Quat| Whom { at, turn, curl: 0.0, size: Vec3::ONE };
    let corner = Vec3::new(HIGH.x - h, LOW.y + h, LOW.z + h);
    let (low, high) = (Vec3::new(PLATE.x, LOW.y + h, corner.z), Vec3::new(PLATE.x, BELT.y + h, PLATE.z));
    // round, till the face looks up; if the head is on top of it, only till it looks at whoever stands there
    let round = |k: f32| if out(c) { Quat::from_rotation_y(0.55 * if c.die(5) < 0.5 { -1.0 } else { 1.0 } * k) } else { Quat::from_rotation_x(k * std::f32::consts::FRAC_PI_2) };
    match c.beat.what {
        OUT => { let k = c.from(0.34, 0.94); still(corner.lerp(low, k + 0.012 * (k * 40.0).sin() * hump(k)), Quat::IDENTITY) }
        TURN => {
            let k = c.from(0.44, 0.80);
            let up = Vec3::Y * UP * c.from(0.0, 0.26);
            still((low + up).lerp(high, k) + Vec3::Y * (h * 0.45 + 3.0) * hump(k), round(k))
        }
        WIPE => still(high, round(1.0)),
        GIVE => {
            // (nobody has turned a husk, or wiped it)
            let rough = rough(c);
            let from = if rough { low + Vec3::Y * UP * c.from(0.0, 0.18) } else { high };
            let k = c.from(0.20, 0.78);
            // (it is let go of a little over the belt if it is small. Whoever weighs as much as a horse goes down a little into it)
            still(from.lerp(Vec3::new(BELT.x, (BELT.y + h).clamp(30.6, 35.4), BELT.z), k) + Vec3::Y * (h * 0.45 + 5.0) * hump(k), round(if rough { 0.0 } else { 1.0 - c.from(0.22, 0.66) }))
        }
        RESTS => still(Vec3::new(BELT.x, (BELT.y + h).clamp(30.6, 35.4), BELT.z), Quat::IDENTITY),
        CRUSH => { let r = room(h * 2.0, left(c)); Whom { at: Vec3::new(HIGH.x - r.x * 0.5, LOW.y + r.y * 0.5, LOW.z + r.z * 0.5), size: r / (h * 2.0), ..still(Vec3::ZERO, Quat::IDENTITY) } }
        _ => still(corner, Quat::IDENTITY),
    }
}

// ---------------------------------------------------------------------------------------- what it does, and in what order

/// Up to where the walls come.
fn getting_in(l: &Cargo, r: &mut Rng, out: bool) -> Vec<Beat> {
    let slow: f32 = if l.soul { 1.0 } else { 0.62 };
    let mut v = vec![Beat::new(OPEN, r.range(1.9, 2.6) * slow), Beat::new(TAKE, r.range(1.7, 2.4) * slow), Beat::new(LOWER, r.range(2.6, 3.4) * slow)];
    // (now and then a foot has gone out between the bars, and is put in again)
    let legs: Vec<u8> = [Seat::LegL, Seat::LegR].into_iter().enumerate().filter(|s| l.has(s.1)).map(|s| s.0 as u8).collect();
    let foot = if l.sort == Sort::Body && !legs.is_empty() && r.chance(if l.soul { 0.7 } else { 0.4 }) { 1 + legs[r.below(legs.len())] } else { 0 };
    v.push(Beat::of(FOLD, foot, r.range(2.5, 3.2) * slow.max(0.94)));
    if out {
        v.push(Beat::new(CUP, r.range(1.8, 2.6)));
    }
    if foot > 0 {
        v.push(Beat::of(TUCK, foot, r.range(3.0, 3.8) * slow.max(0.9)));
    }
    if !out {
        v.push(Beat::new(SHUT, r.range(1.7, 2.3) * slow));
    }
    if l.awake && r.chance(0.8) {
        v.push(Beat::of(LOOK, r.below(3) as u8, r.range(2.0, 4.0)));
    }
    if !out {
        v.push(Beat::new(BOW, r.range(2.3, 2.9) * slow));
    }
    v
}
/// The walls: time after time, and then all of it.
fn pressing(l: &Cargo, r: &mut Rng, table: usize, v: &mut Vec<Beat>) {
    let slow = if l.soul { 1.0 } else { 0.6 };
    let mut q = Step { n: 0, round: 0, table, other: r.chance(0.5) };
    for round in 0..LEFT[table].len() - 1 {
        for n in 0..3 {
            q = Step { n, round, ..q };
            v.push(Beat::of(PUSH, q.arg(), [r.range(2.3, 3.2), r.range(2.4, 3.4), r.range(1.6, 2.3)][q.ram()] * slow));
            if r.chance(if l.soul { 0.6 } else { 0.2 }) {
                v.push(Beat::of(EASE, q.arg(), r.range(1.0, 1.7) * slow));
            }
            if l.awake && n < 2 && r.chance(0.16) {
                v.push(Beat::of(WAIT, q.arg(), r.range(1.6, 3.4)));
            }
        }
        if round == 0 && (table == 2 || table == 3) {
            // that was a third of it. And now it does nothing
            v.push(Beat::of(EASE, q.arg(), r.range(1.4, 2.0)));
            v.push(Beat::of(WAIT, q.arg(), if l.soul { r.range(7.0, 13.0) } else { r.range(2.0, 4.0) }));
        }
    }
    v.push(Beat::of(CRUSH, q.arg(), r.range(3.2, 4.0) * slow.max(0.8)).does(Does::Cubes).at(0.52));
    v.push(Beat::new(HUSH, if l.soul { r.range(2.4, 4.4) } else { 1.2 }));
}
fn getting_out(l: &Cargo, r: &mut Rng, out: bool, v: &mut Vec<Beat>) {
    let slow = if l.soul { 1.0 } else { 0.7 };
    if !out {
        v.push(Beat::new(RISE, r.range(2.2, 2.8) * slow));
    }
    v.push(Beat::new(OUT, r.range(2.8, 3.6) * slow));
    if l.soul {
        v.push(Beat::new(TURN, r.range(2.8, 3.6)));
        v.push(Beat::of(WIPE, 2 + r.below(3) as u8, r.range(2.4, 4.2)));
    }
    v.push(Beat::of(GIVE, gives(l), r.range(2.8, 3.4) * slow).does(Does::Gives(0, 1)).at(0.82));
    v.push(Beat::of(RESTS, gives(l), r.range(1.6, 2.4)));
}
fn a_cube(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    // (what is a cube already is as small as it gets)
    if matches!(l.sort, Sort::Cube | Sort::Metal) {
        return vec![];
    }
    let mut v = getting_in(l, r, false);
    let table = if l.soul { r.below(2) } else { [0, 4][r.below(2)] };
    pressing(l, r, table, &mut v);
    getting_out(l, r, false, &mut v);
    v
}
fn but_the_head(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    // (that is only for whoever has both: a head, and something under it)
    if l.sort != Sort::Body || !l.has(Seat::Head) {
        return vec![];
    }
    let mut v = getting_in(l, r, true);
    let from = v.len();
    let table = r.below(2);
    pressing(l, r, table, &mut v);
    // the ram that comes from above does not come: that is done with the hands. And whoever keeps the books is told
    v[from..].iter_mut().filter(|b| b.what == PUSH && Step::of(b.arg).ram() == 0).for_each(|b| b.what = DOWN);
    v[from] = v[from].does(Does::Own(1));
    getting_out(l, r, true, &mut v);
    v
}
fn with_time(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Cube | Sort::Metal) {
        return vec![];
    }
    let mut v = getting_in(l, r, false);
    let table = 2 + r.below(2);
    pressing(l, r, table, &mut v);
    getting_out(l, r, false, &mut v);
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        OPEN | WAIT | EASE | BOW => Touch::Waits,
        TAKE => Touch::Taken,
        LOWER | OUT | TURN => Touch::Carried,
        FOLD | TUCK | SHUT | CUP => Touch::Held,
        LOOK => Touch::Looked,
        PUSH | DOWN | CRUSH => Touch::Pressed,
        WIPE => Touch::Washed,
        GIVE => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How far the lids are open, degrees.
fn lids(c: &Cue) -> f32 {
    const WIDE: f32 = 134.0;
    match c.beat.what {
        // a crack first, and light comes out of it
        OPEN => 9.0 * c.from(0.02, 0.18) + (WIDE - 9.0) * c.from(0.34, 0.96),
        TAKE | LOWER | FOLD | CUP | TUCK => WIDE,
        // (they fall the last of the way, and jump once)
        SHUT => WIDE * (1.0 - c.from(0.16, 0.76)) + 4.0 * hump((c.k - 0.76) / 0.12) + 1.2 * hump((c.k - 0.88) / 0.08),
        GIVE if out(c) => WIDE * (1.0 - c.from(0.45, 1.0)),
        IDLE => 0.4 + 0.4 * c.sway(0.13, 0.0),
        RESTS => (0.4 + 0.4 * c.sway(0.13, 0.0)) * c.k,
        BOW => 0.4 * (1.0 - c.from(0.0, 0.3)),
        _ if out(c) => WIDE,
        _ => 0.0,
    }
}
/// How far it has bowed, and how far the hooks have hold of it.
fn bowed(c: &Cue) -> (f32, f32) {
    if out(c) {
        return (0.0, 0.0);
    }
    match c.beat.what {
        BOW => (c.from(0.06, 0.72), c.k),
        PUSH | EASE | WAIT | CRUSH | HUSH => (1.0, 1.0),
        RISE => (1.0 - c.from(0.36, 1.0), 1.0 - c.from(0.0, 0.3)),
        _ => (0.0, 0.0),
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, soul: false, ..Cargo::somebody() });
    let b = c.beat;
    let e = edge(c, &l);
    let left = left(c);
    let r = room(e, left);
    let cube = cube(c, &l);
    // ---- the lids, and the wheels they are turned by
    let open = lids(c);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(LID[i], Vec3::Z, -q * open);
        j.turn(PINION[i], Vec3::Z, q * open * 1.6 + 14.0);
    }
    // ---- the head: it bows from the hip, and holds itself upright
    let (bow, hook) = bowed(c);
    let nod = 1.6 * c.sway(0.09, 0.2) * (1.0 - bow);
    j.turn(NECK, Vec3::X, -BOWS * bow + nod);
    j.turn(HEAD, Vec3::X, BOWS * bow - nod * 0.4 + 11.0 * hump(bow));
    for (i, q) in LR.into_iter().enumerate() {
        let lug = j.point(HEAD, [q * 9.0, 136.0, 48.0]);
        let from = j.pivot(CORD[i]);
        j.size(CORD[i], Vec3::new(1.0, (lug - from).length() / 30.0, 1.0));
        j.aim(CORD[i], Vec3::NEG_Y, lug, 1.0);
    }
    for (i, id) in DOG.into_iter().enumerate() {
        // (one after another)
        let k = match b.what { BOW => c.from(0.68 + 0.05 * i as f32, 0.82 + 0.05 * i as f32), _ => hook };
        let (x, z) = ([-1.0f32, 1.0, -1.0, 1.0][i], [-1.0f32, -1.0, 1.0, 1.0][i]);
        // out, over, and on to the rim of it
        j.turn(id, Vec3::new(-z * 0.6, 0.0, x * 0.8), 210.0 * k + 3.0 * c.sway(0.11, i as f32 * 0.23) * (1.0 - k));
    }
    // ---- the three of them. The one from above goes through a hole in the lids, and takes the roof down with it
    let roof = if out(c) { HIGH.y } else if b.what == RISE { LOW.y + e + (HIGH.y - LOW.y - e) * c.from(0.0, 0.5) } else if matches!(b.what, OUT | TURN | WIPE | GIVE) { HIGH.y } else { LOW.y + r.y };
    let tremble = match b.what { PUSH | CRUSH => 0.16 * (c.t * 61.0).sin() * (1.0 + 3.0 * c.jam), _ => 0.0 };
    for id in ROOF {
        j.slide(id, Vec3::Y * (roof - HIGH.y + tremble));
    }
    let foot = 112.0 - 26.0 - SINKS;
    let reach = (foot - roof - 2.4) * match b.what { BOW => c.from(0.72, 0.94), RISE => 1.0 - c.from(0.42, 0.5), _ if bow > 0.99 => 1.0, _ => 0.0 };
    j.slide(FOOT, Vec3::Y * (-reach + tremble));
    j.slide(SHANK, Vec3::NEG_Y * (reach - 22.0).max(0.0));
    // the long one goes on, and pushes out of the door what there is; and whatever stands against a wall is as high as the roof lets it be
    let (mut plate, mut wide, mut high, mut deep, mut back) = (HIGH.x - r.x, r.x, r.y, r.z, LOW.z + r.z);
    match b.what {
        OUT => plate = cube.at.x - e * 0.5,
        TURN => {
            let (k, u) = (c.from(0.0, 0.42), c.from(0.44, 0.9));
            plate = (PLATE.x - e * 0.5) * (1.0 - k) + LOW.x * k;
            back = LOW.z + e + (HIGH.z - LOW.z - e) * k;
            (wide, high, deep) = (e + (HIGH.x - LOW.x - e) * u, e + (HIGH.y - LOW.y - e) * u, e + (HIGH.z - LOW.z - e) * u);
        }
        GIVE if rough(c) => {
            let (k, u) = (c.from(0.0, 0.42), c.from(0.44, 0.9));
            plate = (PLATE.x - e * 0.5) * (1.0 - k) + LOW.x * k;
            back = LOW.z + e + (HIGH.z - LOW.z - e) * k;
            (wide, high, deep) = (e + (HIGH.x - LOW.x - e) * u, e + (HIGH.y - LOW.y - e) * u, e + (HIGH.z - LOW.z - e) * u);
        }
        WIPE | GIVE => (plate, back, wide, high, deep) = (LOW.x, HIGH.z, HIGH.x - LOW.x, HIGH.y - LOW.y, HIGH.z - LOW.z),
        _ => {}
    }
    if out(c) && matches!(b.what, PUSH | DOWN | EASE | WAIT | CRUSH) {
        // (nothing holds them down from above: so these stand as high as the shoulders)
        high = high.max(e);
    }
    let all = HIGH - LOW;
    let far = plate - LOW.x;
    j.slide(LONGROD, Vec3::X * (far + tremble));
    j.slide(LONGSLEEVE, Vec3::X * (far - 34.0).max(0.0));
    j.size(LONG, Vec3::new(1.0, high / all.y, deep / all.z));
    j.slide(BACKROD, Vec3::Z * (back - HIGH.z + tremble));
    j.size(BACK, Vec3::new(wide / all.x, high / all.y, 1.0));
    // ---- the door, and the tongue
    let up = 41.2 * match b.what { OUT => c.from(0.04, 0.32), TURN => 1.0 - c.from(0.46, 0.78), GIVE if rough(c) => 1.0 - c.from(0.46, 0.78), _ => 0.0 };
    for (i, id) in SLAT.into_iter().enumerate() {
        j.slide(id, Vec3::Y * (up - (3 - i) as f32 * 10.3).max(0.0));
    }
    let lift = match b.what { TURN => c.from(0.0, 0.26), WIPE => 1.0, GIVE => { let k = c.from(0.0, 0.18); (if rough(c) { k } else { 1.0 }) * (1.0 - c.from(0.84, 1.0)) } _ => 0.0 };
    // (at rest it licks its lips, so to speak)
    let lick = (0.35 + 0.35 * c.sway(0.11, 0.4)) * match b.what { IDLE => 1.0, RESTS => c.k, _ => 0.0 };
    j.slide(TONGUE, Vec3::Y * (UP * lift + lick));
    j.size(THROAT, Vec3::new(1.0, (6.8 + UP * lift + lick) / 6.8, 1.0));
    // ---- what drives it: a pump to each, and a dial
    let q = Step::of(b.arg);
    for i in 0..3 {
        let mine = b.what == PUSH && q.ram() == i || b.what == CRUSH;
        j.size(LUNG[i], Vec3::new(1.0, breath(c, i), 1.0));
        let done = |s: [f32; 3]| 0.25 + 0.5 * (1.0 - s[i]);
        let much = match b.what {
            PUSH if mine => { let (x, y) = (done(q.left(false)), done(q.left(true))); x * (1.0 - c.k) + (y + 0.12) * c.k + 0.03 * c.sway(7.3, 0.0) }
            EASE if q.ram() == i => done(q.left(true)) - 0.22 * c.over(0.02, 0.2, 0.7, 1.0),
            PUSH | DOWN => done(q.left(false)),
            EASE | WAIT => done(q.left(true)) - if b.what == WAIT { 0.03 * c.sway(0.23, i as f32 * 0.3) } else { 0.0 },
            CRUSH => 0.7 + 0.3 * c.from(0.0, 0.7) + 0.02 * c.sway(9.1, i as f32 * 0.3),
            HUSH => 1.0 - 0.85 * c.from(0.05 + 0.1 * i as f32, 0.8),
            _ => 0.06 + 0.02 * c.sway(0.3, i as f32 * 0.4),
        };
        let much = if i == 0 && out(c) { 0.06 + 0.02 * c.sway(0.3, 0.0) } else { much };
        let out = [Vec3::new(0.0, -0.10, -1.0), Vec3::new(0.0, 0.16, -1.0), Vec3::new(0.5, 0.1, -1.0)][i];
        j.turn(NEEDLE[i], out, 118.0 - 236.0 * much.clamp(0.0, 1.0));
    }
    // (whole turns more while it works, so that it is never anywhere from one moment to the next)
    let more = match b.what { PUSH => (b.secs * 0.7).round() * 360.0 * ease(c.k), CRUSH => (b.secs * 1.2).round() * 360.0 * ease(c.k), _ => 0.0 };
    j.turn(WHEEL, Vec3::Z, c.t * 31.0 + more);
    let shiver = match b.what { PUSH if q.ram() == 1 => 0.5, CRUSH => 1.0, _ => 0.0 };
    j.slide(MUG, Vec3::new((c.t * 47.0).sin(), 0.8 * (c.t * 61.0).sin().abs(), (c.t * 39.0).cos()) * 0.34 * shiver).turn(MUG, Vec3::Y, 24.0 * c.sway(0.011, 0.3) + 6.0 * shiver * (c.t * 5.0).sin());

    // ---- the two that let them down
    let w = whom(c, &l);
    for (i, q) in LR.into_iter().enumerate() {
        let g = hands(c, &l, &w, i);
        let [i0, i1, i2, f0, f1, f2, th] = HAND[i];
        // (never quite as far as it goes)
        let from = Vec3::from(ARM[0]) * Vec3::new(q, 1.0, 1.0);
        // (its elbows are up in the air, like the knees of something that sits on a ceiling: down into the box there is only that way, over the lids)
        j.reach([i0, i1, i2], from + (g.at - from).clamp_length_max(94.5), Vec3::new(q * 0.35, 1.0, 0.0));
        j.face(i2, both(Vec3::NEG_Y, Vec3::X * -q, g.dir, g.palm), 1.0);
        for (n, id) in [f0, f1, f2].into_iter().enumerate() {
            // at rest they drum on the rim, one after another
            let drum = if b.what == IDLE || b.what == WAIT { 11.0 * hump((c.t * 0.31).fract() * 9.0 - n as f32 * 0.5 - i as f32 * 2.0) } else { 0.0 };
            j.turn(id, Vec3::Z, -q * (64.0 * g.shut - 26.0) + q * drum + 1.4 * c.sway(0.4, n as f32 * 0.3 + i as f32 * 0.5));
        }
        j.turn(th, Vec3::Y, q * (24.0 * g.shut - 10.0));
    }
    // ---- and the small one
    let (at, turn, gap, pad) = feeler(c, &l, &w, &cube);
    let from = Vec3::from(FEELER[0]);
    j.reach(PALP, from + (at - from).clamp_length_max(67.4), Vec3::new(0.9, -0.2, -0.8));
    j.face(PALP[2], turn, 1.0);
    // (its fingers are twelve long, and as they are drawn their pads are so far from the middle)
    let spread = ((gap - 1.2) / 12.4).clamp(-0.3, 0.95).asin().to_degrees() - 16.0;
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(TIP[i], Vec3::Z, q * spread);
    }
    j.turn(PAD, Vec3::X, 90.0 * pad);
}

/// A hand of it: where the wrist is, which way its fingers point and which way the palm of it looks, and how far it is closed.
#[derive(Clone, Copy)]
struct Grab {
    at: Vec3,
    dir: Vec3,
    palm: Vec3,
    shut: f32,
}
impl Grab {
    fn to(self, o: Grab, k: f32) -> Grab {
        Grab { at: self.at.lerp(o.at, k), dir: self.dir.lerp(o.dir, k).normalize_or(Vec3::NEG_Y), palm: self.palm.lerp(o.palm, k).normalize_or(Vec3::Z), shut: self.shut + (o.shut - self.shut) * k }
    }
}
fn hands(c: &Cue, l: &Cargo, w: &Whom, i: usize) -> Grab {
    let q = LR[i];
    let s = l.arm / 17.5;
    // ---- the places there are for it: on the rim of the box, behind; held out, waiting; and on the bellows at the side of its own head
    let rest = Grab { at: Vec3::new(q * 21.0, 95.0 + 0.8 * c.sway(0.13, 0.1), 34.0), dir: Vec3::new(-q * 0.10, -0.90, -0.42), palm: Vec3::new(-q * 0.4, -0.3, -0.86), shut: 0.1 };
    let wait = Grab { at: Vec3::new(q * (31.0 + 1.6 * c.sway(0.21, 0.0)), 117.0, 25.0), dir: Vec3::new(-q * 0.30, 0.05, -0.95), palm: Vec3::new(-q * 0.9, -0.2, -0.3), shut: 0.0 };
    let pump = Grab { at: Vec3::new(q * 19.0, 98.6 + 15.0 * breath(c, 0), 12.0), dir: Vec3::new(-q * 0.12, -0.18, -0.97), palm: Vec3::new(0.0, -1.0, 0.1), shut: 0.35 };
    // by the ribs, from both sides, with their arms inside
    let (wide, low) = match l.sort { Sort::Body => (l.shoulder[0] + 3.0 * s, l.shoulder[1] + 5.4 * s), Sort::Head => (l.head[1] * 0.5 + 0.8, -l.head[0] * 0.45), _ => (l.half.x + 0.8, 0.0) };
    let dir = Vec3::new(0.0, -0.44, -0.90);
    let side = |g: f32| Grab { at: w.at + Vec3::new(q * (wide + 2.9 + 5.0 * (1.0 - g)), -low, 1.0) - dir * 8.4, dir, palm: Vec3::X * -q, shut: g };
    // the left one is at the nape, and the right one has gone round to the knees
    let bent = if l.sort != Sort::Body { side(1.0) } else if q < 0.0 {
        let dir = Vec3::new(0.25, -0.88, -0.40).normalize();
        Grab { at: w.at + Vec3::new(-3.0, 4.0, 7.0 * s) - dir * 8.0, dir, palm: Vec3::new(0.1, 0.35, -0.93), shut: 0.35 }
    } else {
        let dir = Vec3::new(-0.35, -0.92, 0.10).normalize();
        Grab { at: w.at + Vec3::new(5.0, -9.0 * s - 5.0, -13.0 * s) - dir * 8.0, dir, palm: Vec3::new(-0.2, 0.1, 0.97), shut: 0.45 }
    };
    // and round the head, if that is to be left alone. (The left one is not long enough for that to the end)
    let cup = {
        let dir = Vec3::new(-q * 0.08, -0.93, -0.36).normalize();
        let far = if q < 0.0 { ease(((w.at.x - 3.0) / 8.0).clamp(0.0, 1.0)) } else { 0.0 };
        Grab { at: w.at + Vec3::new(q * (l.head[1] * 0.5 + 3.2), l.head[0] * 0.42, 1.5) - dir * 9.0, dir, palm: Vec3::X * -q, shut: 0.55 }.to(rest, far)
    };
    match c.beat.what {
        OPEN => rest.to(wait, c.from(0.05, 0.9)),
        TAKE => wait.to(side(0.0), c.from(0.04 + 0.06 * i as f32, 0.74)).to(side(1.0), c.from(0.72, 0.94)),
        LOWER => side(1.0),
        FOLD => side(1.0).to(bent, c.from(0.02, 0.32)).to(wait, c.from(0.40, 1.0)),
        CUP => wait.to(cup, c.from(0.05, 0.86)),
        TUCK if !out(c) => wait,
        // it closes them with its own hands
        SHUT => wait.to(rest, c.from(0.1, 0.8)),
        TUCK | LOOK | PUSH | DOWN | EASE | WAIT | CRUSH | HUSH if out(c) => cup,
        OUT if out(c) => cup.to(rest, c.from(0.0, 0.5)),
        // and it works the first of the pumps by hand
        BOW => rest.to(pump, c.from(0.34, 0.94)),
        PUSH | EASE | WAIT | CRUSH | HUSH => pump,
        RISE => pump.to(rest, c.from(0.0, 0.52)),
        _ => rest,
    }
}
/// How full each of the three pumps is.
fn breath(c: &Cue, i: usize) -> f32 {
    let mine = c.is(PUSH) && Step::of(c.beat.arg).ram() == i || c.is(CRUSH);
    if mine { 0.83 + 0.21 * c.sway([1.0, 1.7, 2.6][i], 0.0) } else { 0.91 + 0.05 * c.sway([0.12, 0.15, 0.19][i], i as f32 * 0.3) }
}

/// Where the small one is, how it is turned, how far apart its fingers are, and whether the pad is in front.
fn feeler(c: &Cue, l: &Cargo, w: &Whom, cube: &Whom) -> (Vec3, Quat, f32, f32) {
    let h = edge(c, l) * 0.5;
    let face = w.at + Vec3::new(0.0, l.head[0] * 0.5 * w.size.y, -l.head[1] * 0.5);
    let see = |from: Vec3, at: Vec3| Quat::from_rotation_arc(Vec3::NEG_Y, (at - from).normalize_or(Vec3::Z));
    let down = Quat::IDENTITY;
    // (from what is in front of it to what is behind it: by way of the floor, or it would not know round which side)
    let round = |a: Vec3, b: Vec3, k: f32| see(Vec3::ZERO, a.lerp(b, k) - Vec3::Y * 1.3 * hump(k));
    let b = c.beat;
    let before = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // ---- in front of the bars, and what it looks at from there. When whoever is in it speaks, it comes nearer
    let near = 7.0 * ease((c.voice * 2.5).min(1.0));
    let watch = before(33.0 + 2.0 * c.sway(0.07, 0.0) - 1.6 * near, 59.0 + 2.0 * c.sway(0.11, 0.3) - near, -51.0 + 0.6 * near);
    let glance = (c.t * 0.23 + c.die(6)).fract();
    let idle = {
        // it looks round; it looks at whoever stands there; and now and then it wipes one of the bars, where it is worn
        let (t, n) = ((c.t * 0.062).fract(), (c.t * 0.062).floor() as usize);
        let from = before(16.0 + 11.0 * c.sway(0.045, 0.1), 50.0 + 5.0 * c.sway(0.06, 0.4), -53.0);
        let to = c.eye.unwrap_or(Vec3::new(70.0 * c.sway(0.037, 0.0), 60.0, -160.0));
        let k = ease(((t - 0.54) / 0.13).clamp(0.0, 1.0)) * (1.0 - ease(((t - 0.86) / 0.13).clamp(0.0, 1.0)));
        let bar = before([14.4, 4.8, 24.0][n % 3], 42.0 + 6.0 * (c.t * 3.1).sin(), -39.4);
        (from.lerp(bar, k), round((to - from).normalize_or(Vec3::Z), Vec3::Z, k), 5.0, k)
    };
    // by the two sides of the cube, from above; or from in front, if there is a head on it
    let pinch = |g: f32| {
        let gap = h + 0.3 + 4.0 * (1.0 - g);
        let long = (1.0 - ((gap - 1.2) / 12.4).clamp(-0.3, 0.95).powi(2)).sqrt() * 12.4 + 1.2;
        if out(c) { (cube.at + Vec3::NEG_Z * long, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), gap, 0.0) } else { (cube.at + Vec3::Y * long, down, gap, 0.0) }
    };
    let mix = |a: (Vec3, Quat, f32, f32), b: (Vec3, Quat, f32, f32), k: f32| (a.0.lerp(b.0, k), a.1.slerp(b.1, k), a.2 + (b.2 - a.2) * k, a.3 + (b.3 - a.3) * k);
    let swing = |a: (Vec3, Quat, f32, f32), b: (Vec3, Quat, f32, f32), k: f32| (a.0.lerp(b.0, k), round(a.1 * Vec3::NEG_Y, b.1 * Vec3::NEG_Y, k), a.2 + (b.2 - a.2) * k, a.3 + (b.3 - a.3) * k);
    let looks = |from: Vec3, at: Vec3| (from, see(from, at), 5.0, 0.0);
    let ready = { let p = before(PLATE.x - 2.0, 48.0, -34.0); looks(p, Vec3::new(PLATE.x - 12.0, 18.0, -14.0)) };
    // (after it, for a moment)
    let away = looks(before(62.0, 58.0, -40.0), Vec3::new(98.0, 30.0, 0.0));
    match b.what {
        IDLE => idle,
        RESTS => swing(away, idle, c.from(0.12, 1.0)),
        // at whoever it is, from a little below, and down with them
        OPEN | TAKE | LOWER => { let p = before(27.0, (face.y - 26.0).clamp(56.0, 104.0), -44.0 + 2.0 * c.sway(0.3, 0.0)); let up = looks(p, face); if b.what == OPEN { swing(idle, up, c.from(0.0, 0.7)) } else { up } }
        TUCK => {
            // round the ankle, and in again with it
            let at = ankle(c, l, b.arg);
            let hold = (at + Vec3::new(1.0, 11.6, -3.0), Quat::from_rotation_x(-0.25), 3.2 + 3.4 * (1.0 - c.over(0.26, 0.36, 0.74, 0.82)), 0.0);
            let far = looks(watch, face);
            mix(mix(far, hold, c.from(0.0, 0.28)), far, c.from(0.74, 1.0))
        }
        LOOK => {
            let k = c.k * std::f32::consts::TAU;
            let p = match b.arg {
                0 => face + Vec3::new(9.0 * k.sin(), 2.0, 0.0),
                1 => face + Vec3::new(4.0 * k.sin(), -10.0 + 12.0 * ease(c.k), 0.0),
                // (it taps against a bar, twice, as one does with a tank of fish)
                _ => face + Vec3::new(4.0, 1.0, 0.0),
            };
            let tap = if b.arg == 2 { 1.4 * ((c.k - 0.4) * 26.0).sin().max(0.0) * c.over(0.4, 0.42, 0.62, 0.64) } else { 0.0 };
            looks(before(p.x, p.y, -43.0 - 4.0 * (1.0 - hump(c.k)) + tap), face)
        }
        WAIT => { let p = before(face.x + 3.0 * c.sway(0.13, 0.0), face.y + 1.0, -42.0); (p, see(p, face) * Quat::from_rotation_y(0.5 * c.sway(0.09, 0.2)), 5.0, 0.0) }
        EASE => looks(watch.lerp(before(face.x, face.y, -43.0), 0.7 * hump(c.k)), face),
        // it does not look on. (With a husk it does)
        CRUSH if l.soul => { let p = watch.lerp(before(34.0, 58.0, -50.0), c.from(0.04, 0.3)); (p, see(watch, face).slerp(see(p, Vec3::new(90.0, 20.0, -90.0)), c.from(0.10, 0.34)), 4.0, 0.0) }
        CRUSH => looks(watch, cube.at),
        HUSH => { let p = before(34.0, 58.0, -50.0).lerp(before(cube.at.x - 4.0, 34.0, -45.0), c.from(0.35, 0.85)); (p, see(before(34.0, 58.0, -50.0), Vec3::new(90.0, 20.0, -90.0)).slerp(see(p, cube.at), c.from(0.30, 0.8)), 4.0, 0.0) }
        RISE => mix(looks(before(cube.at.x - 4.0, 34.0, -45.0), cube.at), ready, c.from(0.2, 1.0)),
        OUT => mix(ready, looks(ready.0 + Vec3::new(0.0, 1.0 * c.sway(0.5, 0.0), 0.0), cube.at), c.from(0.0, 0.3)),
        TURN => {
            let from = looks(ready.0, cube.at);
            let up = pinch(1.0);
            mix(mix(mix(from, pinch(0.0), c.from(0.04, 0.32)), up, c.from(0.34, 0.43)), (up.0 + if out(c) { Vec3::NEG_Z } else { Vec3::Y } * 9.0, up.1, 9.0, 0.0), c.from(0.84, 1.0))
        }
        WIPE => {
            // to and fro, gently, and then once across; and between the strokes it lifts the pad off and looks whether that is clean
            let n = b.arg.max(1) as f32;
            let (a, u) = ((c.k * n).floor(), (c.k * n).fract());
            let on = ease((u / 0.16).min(1.0)) * (1.0 - ease(((u - 0.80) / 0.2).clamp(0.0, 1.0)));
            let run = (u * std::f32::consts::TAU * 1.5).sin() * h * 0.62;
            // (every stroke begins and ends in the middle)
            let along = 0.5 * h * (u - 0.5) * hump(u);
            let (x, z) = if a as i32 % 2 == 0 { (run, along) } else { (along, run) };
            if out(c) {
                // the head is on top of it: from in front
                let turn = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                (cube.at + Vec3::new(x * 0.8, h + 1.0 + l.head[0] * 0.5 + z * 0.8, -l.head[1] * 0.5 - 8.4 - 6.0 * (1.0 - on)), turn, 9.0, on.max(0.6))
            } else {
                (cube.at + Vec3::new(x, h + 7.9 + 6.0 * (1.0 - on), z - 2.5), down, (h + 3.0).max(7.0), on.max(0.6))
            }
        }
        GIVE => {
            let from = if rough(c) { looks(ready.0, cube.at) } else { (cube.at + if out(c) { Vec3::new(0.0, 4.0, -24.0) } else { Vec3::Y * (h + 14.0) }, pinch(1.0).1, 9.0, 0.6 * (1.0 - c.from(0.0, 0.1))) };
            let on = mix(mix(from, pinch(0.0), c.from(0.0, 0.12)), pinch(1.0), c.from(0.12, 0.19));
            let off = pinch(0.0);
            mix(mix(on, off, c.from(0.82, 0.88)), away, c.from(0.86, 1.0))
        }
        // the rest of the time it stands in front of the bars and looks on, and now and then at the dial of it
        _ => {
            let onto = if glance > 0.86 { ease(((glance - 0.86) / 0.03).min(1.0)) * (1.0 - ease(((glance - 0.97) / 0.03).clamp(0.0, 1.0))) } else { 0.0 };
            let gauge = [Vec3::new(0.0, 112.0, -14.0), Vec3::new(-49.0, 38.0, -26.0), Vec3::new(40.0, 62.0, -24.0)][Step::of(b.arg).ram()];
            looks(watch, face.lerp(gauge, onto))
        }
    }
}
/// The ankle that has gone out between the bars: from where it hangs, out, and in again.
fn ankle(c: &Cue, l: &Cargo, arg: u8) -> Vec3 {
    let q = if arg == 1 { -1.0 } else { 1.0 };
    let w = whom(c, l);
    let hang = w.at + Vec3::new(q * (l.hip[0] + 0.6), -(l.hip[1] * 0.9 + l.leg * 0.55), -0.10 * l.leg);
    let k = match c.beat.what { FOLD => c.from(0.40, 0.88), TUCK => 1.0 - c.from(0.40, 0.74), _ => 0.0 };
    // (through the gap, and then a little down)
    let out = Vec3::new(q * 9.6, 21.0 + 1.2 * c.sway(1.3, 0.0) * l.fear, -34.0);
    let gap = Vec3::new(q * 9.6, 25.0, -20.0);
    let (a, b) = (hang.lerp(gap, k), gap.lerp(out, k));
    a.lerp(b, k)
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if l.sort == Sort::Cube {
        let q = cube(c, &l);
        return match hand {
            0 => Some(Grip { at: place(q.at, q.turn), held: Held { size: q.size, ..Held::hung() } }),
            // (and if the head was left out of it, this is where the end of the neck is: on top)
            1 if out(c) => Some(Grip::new(place(q.at + Vec3::Y * edge(c, &l) * 0.5 * q.size.y, q.turn))),
            _ => None,
        };
    }
    if hand != 0 {
        return None;
    }
    let w = whom(c, &l);
    let here = place(w.at, w.turn);
    let back = here.inverse();
    // (whatever is said here of a wrist is squeezed along with the rest of them)
    let at = |p: Vec3| back.transform_point3(p) / w.size;
    let mut h = Held { curl: w.curl, size: w.size, ..Held::hung() };
    let what = c.beat.what;
    if l.sort == Sort::Body {
        // ---- both hands round the bars, beside the face: for as long as they have hands, and there is anybody in there
        let on = match what { FOLD => c.from(0.70, 1.0), IDLE | OPEN | TAKE | LOWER => 0.0, _ => 1.0 };
        for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate() {
            if !l.awake || !l.has(s) || on <= 0.0 {
                continue;
            }
            // along the bars it goes hand over hand
            let u = w.at.x / 9.6;
            let bar = (u.floor() + ease(((u.fract() - 0.36) / 0.28).clamp(0.0, 1.0))) * 9.6 + s.side() * 4.8 * if l.shoulder[0] > 9.0 { 3.0 } else { 1.0 };
            let hug = w.at + Vec3::new(s.side() * l.shoulder[0] * 0.8, -l.shoulder[1] - l.arm * 0.7, -l.arm * 0.5);
            let grip = Vec3::new(bar.clamp(-24.0, 24.0), w.at.y - (1.0 + 2.0 * i as f32) * w.size.y + 0.8 * c.sway(0.31, i as f32 * 0.4), LOW.z - 1.2);
            h.at[i] = Some(at(hug.lerp(grip, on)));
        }
        // ---- a foot
        let foot = matches!(what, FOLD | TUCK) && c.beat.arg > 0;
        if foot && (what == TUCK && c.k < 0.86 || what == FOLD && c.k > 0.40) {
            h.at[1 + c.beat.arg.min(2) as usize] = Some(at(ankle(c, &l, c.beat.arg)));
        }
        h.shake = match what { PUSH | DOWN => 0.10 + 0.22 * c.k * (1.0 - w.size.min_element()), CRUSH => 0.5, _ => 0.0 };
        h.slack = match what { CRUSH => 0.5 * c.k, _ => 0.0 };
        h.sway = match what { LOWER => [3.0 * c.sway(0.4, 0.0) * hump(c.k), 2.0 * c.sway(0.3, 0.2) * hump(c.k)], _ => [0.0; 2] };
    }
    Some(Grip { at: here, held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let eye = j.pivot(PALP[2]);
    out.push(Fx { what: Stuff::Glow, at: eye, way: Vec3::X * 74.0, much: 0.45, hue: 0xFFE8C8 });
    let Some(l) = c.load else { return };
    let mut puff = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| if much > 0.01 { out.push(Fx { what, at, way, much, hue }) };
    // ---- it is light in there; and when it opens that comes up at them from below
    let lit = match c.beat.what { IDLE => 0.15, OPEN => 0.2 + 0.7 * c.from(0.04, 0.6), TAKE | LOWER | FOLD => 0.9, CRUSH => 0.3, GIVE => 0.2, _ => 0.55 };
    puff(Stuff::Glow, Vec3::new(0.0, 34.0, -10.0), Vec3::Y * if lids(c) > 20.0 { 120.0 } else { 74.0 }, lit, 0xF0F2D8);
    let valve = [Vec3::new(17.0, 98.0, -3.0), Vec3::new(-60.0, 46.0, -16.0), Vec3::new(22.0, 40.0, 45.0)];
    let way = [Vec3::new(34.0, 10.0, -12.0), Vec3::new(-6.0, 40.0, -14.0), Vec3::new(20.0, 38.0, 6.0)];
    let q = Step::of(c.beat.arg);
    let w = whom(c, &l);
    let r = room(edge(c, &l), left(c));
    let mid = Vec3::new(HIGH.x - r.x * 0.5, LOW.y + r.y * 0.5, LOW.z + r.z * 0.5);
    match c.beat.what {
        OPEN => puff(Stuff::Steam, Vec3::new(0.0, 80.0, 0.0), Vec3::Y * 40.0, 1.0 - c.from(0.2, 0.9), 0xC8C8C0),
        BOW if c.k > 0.70 => puff(Stuff::Steam, Vec3::new(0.0, 82.0, 0.0), Vec3::new(0.0, 6.0, -52.0), 1.2 * (1.0 - c.k) / 0.3, 0xD0D0D0),
        PUSH => {
            // something in there gives, now and then
            let snap = ((c.t * 1.9 + c.die(8)).fract() - 0.93).max(0.0) * 14.0 * (1.0 - w.size.min_element());
            puff(Stuff::Arc, mid + Vec3::new(-3.0, 4.0, 2.0), Vec3::new(7.0, -9.0, -5.0), snap, 0x9AD0FF);
            puff(Stuff::Glow, mid, Vec3::X * 90.0, snap, 0x9AD0FF);
            puff(Stuff::Drip, Vec3::new(mid.x, 11.0, -29.0), Vec3::NEG_Y * 6.0, 0.5 * (1.0 - w.size.min_element()), 0x1A1210);
        }
        EASE => for (n, m) in [(0.0f32, 1.0f32), (0.3, 0.5)] {
            let u = ((c.k - 0.04 - n) / 0.5).clamp(0.0, 1.0);
            puff(Stuff::Steam, valve[q.ram()], way[q.ram()], m * 1.5 * hump(u), 0xE0E0E0);
            if q.ram() == 0 {
                puff(Stuff::Steam, valve[0] * Vec3::new(-1.0, 1.0, 1.0), way[0] * Vec3::new(-1.0, 1.0, 1.0), m * 1.5 * hump(u), 0xE0E0E0);
            }
        },
        CRUSH => {
            let k = c.over(0.10, 0.46, 0.80, 1.0);
            for x in [-14.0f32, 4.0, 22.0] {
                puff(Stuff::Steam, Vec3::new(x, 26.0, -28.0), Vec3::new(x * 0.4, 24.0, -46.0), 2.2 * k, 0xE8E8E8);
            }
            puff(Stuff::Steam, mid, Vec3::Y * 26.0, 3.0 * k, 0xF0F0F0);
            puff(Stuff::Steam, Vec3::new(0.0, 80.0, 0.0), Vec3::Y * 50.0, 1.4 * k, 0xE0E0E0);
            let flash = (0.5 + 0.5 * (c.t * 31.0).sin()) * c.over(0.22, 0.36, 0.56, 0.62);
            puff(Stuff::Arc, mid + Vec3::new(-6.0, 5.0, 3.0), Vec3::new(13.0, -8.0, -8.0), flash, 0x9AD0FF);
            puff(Stuff::Glow, mid, Vec3::X * 150.0, 1.4 * flash, 0xA8D8FF);
            puff(Stuff::Shards, Vec3::new(mid.x, 20.0, -28.0), Vec3::new(-6.0, 12.0, -34.0), 1.2 * c.over(0.36, 0.44, 0.56, 0.66), 0x9A9488);
        }
        HUSH => {
            puff(Stuff::Steam, Vec3::new(10.0, 20.0, -28.0), Vec3::new(0.0, 34.0, -22.0), 1.3 * (1.0 - c.k), 0xE0E0E0);
            puff(Stuff::Drip, Vec3::new(mid.x, 11.0, -29.0), Vec3::NEG_Y * 6.0, 0.8, 0x1A1210);
        }
        RISE => puff(Stuff::Steam, Vec3::new(0.0, 78.0, 0.0), Vec3::Y * 34.0, 0.9 * (1.0 - c.k), 0xE0E0E0),
        OUT => puff(Stuff::Steam, Vec3::new(38.0, 24.0, -10.0), Vec3::new(26.0, 18.0, -6.0), 0.8 * c.over(0.1, 0.3, 0.6, 1.0), 0xE0E0E0),
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        OPEN => &[Heard(0.02, "ratchet", 0.4), Heard(0.06, "steam", 0.4), Heard(0.36, "hydraulic", 0.6), Heard(0.92, "clash", 0.35)],
        TAKE => &[Heard(0.05, "servo", 0.5), Heard(0.80, "clamp", 0.4)],
        LOWER => &[Heard(0.05, "servo", 0.5), Heard(0.50, "servo", 0.4), Heard(0.96, "bump", 0.4)],
        FOLD => &[Heard(0.08, "servo", 0.4), Heard(0.45, "strain", 0.3), Heard(0.80, "bump", 0.4)],
        CUP => &[Heard(0.05, "servo", 0.4), Heard(0.74, "cloth", 0.4)],
        TUCK => &[Heard(0.04, "servo", 0.35), Heard(0.30, "click", 0.4), Heard(0.70, "bump", 0.3)],
        SHUT => &[Heard(0.20, "hydraulic", 0.5), Heard(0.52, "hatch", 0.8), Heard(0.70, "clamp", 0.5)],
        LOOK if b.arg == 2 => &[Heard(0.04, "servo", 0.3), Heard(0.44, "tick", 0.7), Heard(0.54, "tick", 0.7)],
        LOOK => &[Heard(0.04, "servo", 0.3), Heard(0.5, "aperture", 0.4)],
        BOW => &[Heard(0.04, "hydraulic", 0.6), Heard(0.70, "press_slam", 0.6), Heard(0.80, "hook_on", 0.5), Heard(0.85, "hook_on", 0.5), Heard(0.90, "hook_on", 0.5), Heard(0.95, "hook_on", 0.5)],
        PUSH => match Step::of(b.arg).ram() {
            0 => &[Heard(0.04, "press_groan", 0.8), Heard(0.36, "press_groan", 0.8), Heard(0.70, "press_groan", 0.9), Heard(0.88, "shell_crack", 0.6)],
            1 => &[Heard(0.03, "hydraulic", 0.8), Heard(0.40, "strain", 0.8), Heard(0.80, "crunch", 0.7)],
            _ => &[Heard(0.05, "ratchet", 0.6), Heard(0.24, "bump", 0.6), Heard(0.43, "bump", 0.6), Heard(0.62, "bump", 0.7), Heard(0.80, "shell_crack", 0.5)],
        },
        DOWN => &[Heard(0.05, "servo", 0.6), Heard(0.40, "strain", 0.5), Heard(0.86, "shell_crack", 0.5)],
        EASE => &[Heard(0.04, "steam_burst", 0.7), Heard(0.55, "click", 0.3)],
        WAIT => &[Heard(0.20, "tick", 0.3), Heard(0.60, "tick", 0.3)],
        CRUSH => &[Heard(0.03, "press_groan", 1.0), Heard(0.14, "steam_burst", 0.9), Heard(0.30, "deep_crunch", 1.0), Heard(0.40, "arc_snap", 0.7), Heard(0.52, "deep_crunch", 1.0), Heard(0.82, "press_slam", 1.0)],
        HUSH => &[Heard(0.10, "steam", 0.5), Heard(0.50, "tick", 0.3), Heard(0.72, "tick", 0.25), Heard(0.9, "tick", 0.2)],
        RISE => &[Heard(0.04, "clamp", 0.6), Heard(0.14, "clamp", 0.5), Heard(0.36, "hydraulic", 0.6), Heard(0.95, "bump", 0.4)],
        OUT => &[Heard(0.04, "hatch", 0.7), Heard(0.34, "scrape", 0.8), Heard(0.94, "bump", 0.5)],
        TURN => &[Heard(0.03, "hydraulic", 0.4), Heard(0.40, "clamp", 0.3), Heard(0.50, "servo", 0.4), Heard(0.46, "hatch", 0.4), Heard(0.82, "bump", 0.4)],
        WIPE => &[Heard(0.05, "cloth", 0.5), Heard(0.35, "cloth", 0.5), Heard(0.65, "cloth", 0.5)],
        GIVE => &[Heard(0.16, "clamp", 0.3), Heard(0.30, "servo", 0.4), Heard(0.82, "drop_in", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::BOX_PRESS,
    draw: frame,
    calls: "the box",
    says: "Whoever goes into it comes out as a cube, and is still whoever that was. The bars in front are worn bright at the height of a hand.",
    ways: &[
        Way { calls: "a cube", says: "From above, from the side and from behind, by turns, until there is only as much room as they need.", plan: a_cube },
        Way { calls: "leave the head out", says: "The lids stay open. It holds the head in both hands while the rest is pressed, and then that is what the head stands on.", plan: but_the_head },
        Way { calls: "take its time", says: "A third of it, and then nothing, for as long as it likes. Then the rest.", plan: with_time },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("engine_breath", 0.4)),
    places: 0,
    ports: &[Port { at: [0.0, 140.0, 0.0], way: [0.0, 0.0, 1.0] }, Port { at: [98.0, 33.0, 0.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-42.0, 0.0, -38.0, 42.0, 80.0, 62.0], [-88.0, 0.0, -32.0, -42.0, 48.0, 36.0], [42.0, 0.0, -26.0, 76.0, 26.0, 10.0], [44.0, 0.0, -54.0, 66.0, 30.0, -26.0], [44.0, 0.0, 22.0, 90.0, 48.0, 50.0]],
}];
