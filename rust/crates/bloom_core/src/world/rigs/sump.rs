//! What was here before the building.
//!
//! They came on it when they dug for the lowest floor. It was in the wall of the pit, and it took the slag; so nobody asked, and they built round it,
//! and whatever stands upstairs was copied from it by people who had looked at it for too long: the ribs, the clamps, the row of vertebrae that holds an
//! arm up. It is no machine. The Husbandry left it in the ground, and forgot about it, or did not.
//!
//! It does not grab. It holds out its hands, both of them, palms up, and that is how it stands all night: like somebody who has been told that they will be
//! given something to hold. What is put into them it looks at. Then it opens, and a tongue of plates comes out like a drawer, and whoever it is is laid
//! down on that, as one lays down somebody who is asleep. There is a skin to one side of the mouth that one can see through when there is light behind it.
//! There is light behind it afterwards, for a while; and a hand goes over there and lies on it, and pats it, if there is knocking.
//!
//! What nobody is in it takes as well. It does not look at that; it looks at whoever brought it, and has its hands out again before it has swallowed.
//!
//! It knows some of them. It is not said anywhere from where.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const TAKE: u8 = 1;
const EYE: u8 = 2;
const OPEN: u8 = 3;
const LAY: u8 = 4;
const FOLD: u8 = 5;
const KNOW: u8 = 6;
const DRAW: u8 = 7;
const STAY: u8 = 8;
const SHUT: u8 = 9;
const PASS: u8 = 10;
const BROOD: u8 = 11;
const KNOCK: u8 = 12;
const SINK: u8 = 13;
const SIGH: u8 = 14;
const TAG: u8 = 15;
const NEAR: u8 = 16;
const WORD: u8 = 17;
const WAIT: u8 = 18;
const BACK: u8 = 19;
/// What a beat remembers of those before it, beside its own small number: it is only talking to them; its mouth is open; their hands have been laid together; it knows
/// them. And whether there is anybody in it at all: for the rest of it, it does not trouble itself.
const TALKS: u8 = 4;
const GAPES: u8 = 8;
const FOLDED: u8 = 16;
const KNOWN: u8 = 32;
const CARES: u8 = 64;

// ---- the joints
const RIB: u8 = 1;
const JAWS: u8 = 9;
const LID: [u8; 3] = [10, 11, 12];
const LIP: [u8; 2] = [13, 14];
const COMB: u8 = 19;
const RING: u8 = 15;
const TONGUE: u8 = 20;
const FACE: u8 = 26;
const ARM: [[u8; 3]; 2] = [[40, 41, 42], [43, 44, 45]];
const FINGER: u8 = 50;
const BALL: u8 = 70;
const OVER: u8 = 75;
const UNDER: u8 = 80;
const SAC: u8 = 85;
const GUT: u8 = 91;
const SKIN: u8 = 101;
const PALM: u8 = 102;
const TAGGED: u8 = 104;
const NEEDLE: u8 = 105;
const PAIL: u8 = 106;

/// Where whatever it is given is given to it.
const GIVEN: Vec3 = Vec3::new(0.0, 40.0, -54.0);
/// The middle of the mouth; half its width; and how far it stands out, all the way round.
const MOUTH: Vec3 = Vec3::new(0.0, 50.0, -8.0);
const WIDE: f32 = 38.0;
const ROUND: f32 = 28.0;
/// The middle of what lies behind the skin.
const CROP: Vec3 = Vec3::new(63.0, 62.0, -8.0);
/// Where its arms begin, on the side to the right of whoever is given to it. The other is the same the other way round.
const SHOULDER: Vec3 = Vec3::new(39.0, 92.0, -15.0);
const ELBOW: Vec3 = Vec3::new(54.0, 54.0, -33.0);
const WRIST: Vec3 = Vec3::new(14.0, 35.0, -41.0);
/// How far the middle of the palm is from the wrist.
const REACH: f32 = 5.6;
const EYES: [([f32; 3], f32); 5] = [([22.0, 100.0, -22.0], 4.8), ([-19.0, 95.0, -23.0], 3.9), ([-53.0, 88.0, -13.0], 5.4), ([47.0, 117.0, -14.0], 3.6), ([-51.0, 15.0, -15.0], 3.4)];
/// What the crew hang whatever it gives back in.
const BUCKET: Vec3 = Vec3::new(-54.0, 40.0, -45.0);

/// Old bone, and what is stretched over it: more grey than anything that was ever warm.
const BONE: Rgb = Rgb(0xA8, 0xA6, 0xB0);
const MEAT: Rgb = Rgb(0x62, 0x92, 0x88);
const DARK: Rgb = Rgb(0x50, 0x78, 0x74);

/// A sheet of so many squares each way through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at the outside of it, and from
/// below upwards. The picture on it goes on from one square to the next.
fn sheet(m: &mut M, [nu, nv]: [usize; 2], big: [f32; 2], t: &str, c: Rgb, f: impl Fn(f32, f32) -> Vec3) {
    let at = |i: usize, j: usize| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (mut v, mut uv) = (vec![], vec![]);
    for j in 0..nv {
        for i in 0..nu {
            let p = [at(i, j + 1), at(i, j), at(i + 1, j), at(i + 1, j + 1)];
            if ((p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2])).length_squared() < 1e-6 {
                continue;
            }
            for q in p {
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            let (a, b) = ([i as f32, i as f32 + 1.0].map(|k| k / nu as f32 * big[0] / 32.0), [(nv - j - 1) as f32, (nv - j) as f32].map(|k| k / nv as f32 * big[1] / 32.0));
            uv.push([[a[0], b[0]], [a[0], b[1]], [a[1], b[1]], [a[1], b[0]]].map(Vec2::from));
            v.push((p, 0.0));
        }
    }
    let from = m.q.len();
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
    for (q, uv) in m.q[from..].iter_mut().zip(uv) {
        q.uv = uv;
    }
}
/// Something flat and round that looks to the front.
fn disc(m: &mut M, o: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    let at = |k: usize| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); o + Vec3::new(c, s, 0.0) * r };
    m.faces(o, Vec3::new(r, r, 0.2), Quat::IDENTITY, t, c, (0..n).step_by(2).map(|k| ([o, at(k + 2), at(k + 1), at(k)], 0.0)));
}
/// On the outside of the mouth: so far across, -1..1, so many degrees up from the front of it, and so far out from its middle.
fn lens(u: f32, deg: f32, r: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    let k = (1.0 - u * u).max(0.0).sqrt();
    MOUTH + Vec3::new(u * WIDE, s * r * k, -c * r * k)
}
/// How high the back of it is there: a row of vertebrae, from one side to the other.
fn arch(x: f32) -> Vec3 {
    let s = ((x + 98.0) / 196.0 * PI).sin();
    Vec3::new(x, 100.0 + 44.6 * s, -4.0 - 11.2 * s)
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    stone(m);
    // ---- the back of it, that everything else hangs from
    back(m);
    flesh(m);
    ribs(m);
    mouth(m);
    crop(m);
    for (i, q) in LR.into_iter().enumerate() {
        arm(m, i, q);
    }
    for (i, (at, r)) in EYES.into_iter().enumerate() {
        eye(m, i as u8, at.into(), r);
    }
    crew(m, &k, on);
}

/// The ground it is in: as much of it as came away with the shovels, and no more.
fn stone(m: &mut M) {
    let c = hx(0xB0A098);
    const N: usize = 28;
    let hash: Vec<f32> = (0..(N + 1) * 6).map(|i| m.s.h(700 + i as i64)).collect();
    let k = |u: f32, v: f32| hash[((u * N as f32).round() as usize).min(N) * 6 + (v * 5.0).round() as usize];
    // round the outside of it from its left foot to its right one, and out to where the wall begins; and back into that
    let within = |u: f32| match u { u if u < 0.22 => Vec3::new(97.0, 98.0 * u / 0.22, -4.0), u if u > 0.78 => Vec3::new(-97.0, 98.0 * (1.0 - u) / 0.22, -4.0), u => arch(97.0 - 194.0 * (u - 0.22) / 0.56) + Vec3::Y * 5.0 };
    let without = |u: f32| match u { u if u < 0.28 => Vec3::new(101.0, 171.0 * u / 0.28, 0.0), u if u > 0.72 => Vec3::new(-101.0, 171.0 * (1.0 - u) / 0.28, 0.0), u => Vec3::new(101.0 - 202.0 * (u - 0.28) / 0.44, 171.0, 0.0) };
    sheet(m, [N, 5], [520.0, 64.0], "slate_rock", c, |u, v| {
        let (a, b) = (within(u), without(u));
        let q = (v / 0.8).min(1.0);
        let p = a.lerp(b, q);
        let out = if v > 0.9 { 48.0 } else { -9.0 - 13.0 * (q * PI).sin() * (0.5 + k(u, v)) + 14.0 * q * q + 7.0 * (k(u, v) - 0.5) };
        Vec3::new(p.x, (p.y + if v > 0.05 && v < 0.75 { (k(u, v) - 0.5) * 7.0 } else { 0.0 }).max(0.0), out)
    });
    m.t(0.0, 0.0, 46.6, 201.0, 171.0, 1.8, "slate_rock", c.scale(0.7));
    for i in 0..9 {
        // what fell down when they did
        let k = |n: i64| m.s.h(800 + i * 7 + n);
        let x = if i % 2 == 0 { 1.0 } else { -1.0 } * (80.0 + 12.0 * k(0));
        let b = 5.0 + 7.0 * k(1);
        let (w, h, d, e) = (b * 1.4, b, b * 1.1, [k(3) * 50.0, k(4) * 90.0, k(5) * 40.0]);
        // (so high that it lies on the ground, whichever way round it lies)
        let q = turned(e[0], e[1], e[2]);
        let y = ((q * Vec3::X * w).y.abs() + (q * Vec3::Y * h).y.abs() + (q * Vec3::Z * d).y.abs()) * 0.5 - 0.7;
        m.r(x, y, -12.0 - 22.0 * k(2), w, h, d, e, if i % 3 == 0 { "clinker" } else { "slate_rock" }, c.scale(0.7 + 0.3 * k(6)));
    }
}

/// What is between the bones.
fn flesh(m: &mut M) {
    // round the mouth, and out to the ribs beside it
    let n = 18;
    let round = |u: f32, v: f32| {
        let (s, c) = (u * TAU).sin_cos();
        // (from the left of whoever looks, over the top)
        let inner = Vec3::new(c * (WIDE + 1.5), MOUTH.y + s * (ROUND + 2.5), -10.0);
        let k = 1.0 / (c.abs().powi(4) + s.abs().powi(4)).powf(0.25);
        let outer = Vec3::new(c * k * 50.0, MOUTH.y + if s > 0.0 { s * k * 46.0 } else { s * k * 50.0 }, 2.0);
        inner.lerp(outer, v) + Vec3::NEG_Z * (v * PI).sin() * 9.0
    };
    sheet(m, [n, 3], [200.0, 26.0], "bio_sinew", MEAT, round);
    for i in 0..16 {
        // what draws it shut: a bone and a pipe by turns
        let u = (i as f32 + 0.5) / 16.0;
        let pts = [0.04, 0.3, 0.6, 0.88].map(|v| (round(u, v) + Vec3::NEG_Z * 1.4).to_array());
        if i % 2 == 0 { m.horn(&pts, &[1.0, 2.6, 1.8, 2.6], 5, "bio_bone", BONE.scale(0.9)) } else { m.horn(&pts, &[2.0], 5, "bio_conduit", W) }
    }
    // over that, up to the back
    sheet(m, [10, 5], [96.0, 60.0], "bio_vein", DARK, |u, v| {
        let x = 48.0 - 96.0 * u;
        let top = arch(x);
        Vec3::new(x, 92.0 + (top.y + 2.0 - 92.0) * v, 2.0 + (top.z + 4.0 - 2.0) * v * v)
    });
    // to the left of whoever is given to it
    sheet(m, [6, 9], [56.0, 130.0], "bio_sinew", MEAT.scale(0.86), |u, v| {
        let x = -42.0 - 56.0 * u;
        let top = arch(x);
        Vec3::new(x, top.y * v, 2.0 + 5.0 * (x * 0.21).sin() * (v * PI).sin() + (top.z + 4.0 - 2.0) * v * v * v)
    });
    // and to the right, round the skin
    sheet(m, [18, 2], [190.0, 24.0], "bio_sinew", MEAT.scale(0.9), |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let inner = CROP + Vec3::new(c * 17.5, s * 36.0, 0.0);
        let k = 1.0 / (c.abs().powi(6) + s.abs().powi(6)).powf(1.0 / 6.0);
        let x = CROP.x + 7.5 + c * k * 28.5;
        let y = if s > 0.0 { CROP.y + s * k * (arch(x).y - CROP.y) } else { CROP.y * (1.0 + s * k) };
        inner.lerp(Vec3::new(x, y, 4.0), v)
    });
}

/// Seventeen of them, each with its lip over the next, from one side of the pit to the other; and two pipes that go through every one.
fn back(m: &mut M) {
    const N: usize = 17;
    for i in 0..N {
        let x = -96.0 + 192.0 * i as f32 / (N - 1) as f32;
        let (p, d) = (arch(x), (arch(x + 1.0) - arch(x - 1.0)).normalize());
        let up = Vec3::NEG_Z.cross(d).normalize() * -1.0;
        let up = if up.y < 0.0 { -up } else { up };
        let big = 1.0 - 0.22 * (x / 96.0).powi(2) - 0.06 * (i % 3) as f32;
        let at = |a: f32, b: f32, c: f32| (p + d * a * big + up * b * big + Vec3::NEG_Z * c * big).to_array();
        // the body of it, the spike over its back, a wing down to where the rib begins, and a knuckle at each end that the next one sits on
        m.horn(&[at(-5.6, 0.0, 0.0), at(-3.4, 0.6, 1.0), at(2.6, 0.4, 1.0), at(5.4, 0.0, 0.0)], &[7.4 * big, 6.0 * big, 5.8 * big, 7.0 * big], 7, "bio_bone", BONE.scale(0.96));
        m.taper(at(-1.0, 4.0, 3.0), at(4.4, 13.0, 1.0), [6.6 * big, 3.4 * big], [2.2 * big, 1.6 * big], 0.0, "bio_bone", BONE.scale(0.88));
        m.taper(at(0.0, 0.0, 5.0), at(-2.6, -5.0, 14.0), [5.6 * big, 4.4 * big], [2.6 * big, 2.0 * big], 0.0, "bio_bone", BONE.scale(1.04));
        for q in LR {
            m.horn(&[at(q * 5.0, -2.0, 5.6), at(q * 7.6, -3.6, 7.6)], &[2.2 * big, 1.6 * big], 5, "bio_bone", BONE);
        }
    }
    for (y, z, r) in [(-7.0f32, -4.0f32, 2.6f32), (3.0, -9.0, 2.0)] {
        let pts: Vec<[f32; 3]> = (0..=16).map(|i| (arch(-98.0 + 196.0 * i as f32 / 16.0) + Vec3::new(0.0, y + 1.4 * (i as f32 * 1.7).sin(), z)).to_array()).collect();
        m.horn(&pts, &[r], 5, "bio_conduit", W);
    }
    // down from the middle of that to the mouth, like the bridge of a nose
    m.spine([0.0, 139.0, -16.0], [0.0, 84.0, -20.0], 6, 5.4, [0.0, 0.0, -1.0], 4.0, "bio_bone", BONE);
}

/// Six that hang down on both sides, and one that is broken.
fn ribs(m: &mut M) {
    for (i, x) in [-91.0f32, -76.0, -60.0, -46.0, 46.0, 80.0, 92.0].into_iter().enumerate() {
        let a = arch(x) + Vec3::new(0.0, -4.0, -6.0);
        let big = 1.0 - 0.16 * (i as f32 * 1.9).sin().abs();
        m.joint(RIB + i as u8, a.into(), |m| {
            let pts: Vec<[f32; 3]> = [(1.0f32, 0.0f32), (0.93, 9.0), (0.82, 17.0), (0.66, 22.0), (0.48, 21.5), (0.30, 16.0), (0.14, 8.0), (0.022, 1.0)].iter().map(|(h, out)| [x * (1.0 + 0.00012 * out * out), a.y * h, a.z.max(-15.0) * h.powf(0.3) - out * big]).collect();
            m.horn(&pts, &[3.0, 4.2, 3.4, 2.9, 3.1, 2.6, 2.3, 2.9].map(|r| r * big), 6, "bio_bone", BONE.scale(0.88 + 0.12 * big));
            // (a hook on each, as birds have, over the next one)
            let y = a.y * 0.58;
            let z = -12.5 - 21.6 * big;
            m.taper([x, y, z], [x - x.signum() * 9.0, y + 10.0, z + 4.0], [4.4, 2.6], [1.4, 1.0], 0.0, "bio_bone", BONE.scale(0.84));
            // and what pulls it
            m.horn(&[[x + 1.6, a.y - 2.0, a.z + 2.0], [x + 3.0, a.y * 0.72, z + 6.0], [x + 2.6, a.y * 0.40, z + 5.0], [x + 1.4, a.y * 0.16, z + 14.0]], &[1.2, 2.2, 1.7, 0.8], 5, "bio_sinew", MEAT);
        });
    }
    for (a, b, c) in [([62.0, 121.0, -12.0], [63.0, 112.0, -23.0], [63.5, 104.0, -28.0]), ([62.0, 2.0, -9.0], [63.0, 11.0, -18.0], [63.0, 21.0, -25.0])] {
        m.horn(&[a, b, c], &[3.4, 3.6, 3.2], 6, "bio_bone", BONE);
        for i in 0..3 {
            let w = (Vec3::from(c) - Vec3::from(b)).normalize();
            let o = Vec3::from(c) + Vec3::new((i as f32 - 1.0) * 1.7, 0.0, 0.6 * (i as f32 * 2.3).sin());
            m.taper((o - w).into(), (o + w * (2.0 + 1.6 * (i as f32 * 1.7).sin().abs())).into(), [1.8, 2.2], [0.5, 0.4], 20.0 * i as f32, "bio_bone", BONE.scale(1.06));
        }
    }
}

fn mouth(m: &mut M) {
    m.joint(JAWS, MOUTH.into(), |m| {
        // what it comes out on, if it comes nearer
        sheet(m, [18, 1], [200.0, 18.0], "bio_rib", DARK, |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            Vec3::new(c * (WIDE + 0.6), MOUTH.y + s * (ROUND + 1.6), 9.0 - 18.0 * (1.0 - v))
        });
        // ---- the lids: three from above and three from below, every one under the next
        let lid = |m: &mut M, a: f32, b: f32, r: f32, dark: f32| sheet(m, [10, 2], [84.0, 20.0], "bio_plate", W.scale(dark), |u, v| lens(1.0 - 2.0 * u, a + (b - a) * v, r));
        let rim = |m: &mut M, a: f32, r: f32| {
            let pts: Vec<[f32; 3]> = (0..=8).map(|i| lens((1.0 - 0.25 * i as f32) * 0.985, a, r).to_array()).collect();
            m.horn(&pts, &[0.7, 1.2, 1.5, 1.7, 1.8, 1.7, 1.5, 1.2, 0.7], 5, "bio_flesh", MEAT);
        };
        lid(m, 70.0, 106.0, 27.4, 1.0);
        lid(m, -98.0, -70.0, 27.4, 0.9);
        for (id, a, b, r) in [(LID[0], 0.0, 40.0, 25.4), (LID[1], 36.0, 74.0, 26.4), (LIP[0], -40.0, 0.0, 25.4), (LIP[1], -74.0, -36.0, 26.4)] {
            m.joint(id, MOUTH.into(), |m| {
                lid(m, a, b, r, 0.8 + 0.1 * (r - 25.4));
                if a == 0.0 || b == 0.0 {
                    rim(m, 0.0, r);
                }
            });
        }
        // ---- over them two combs, the one from above in between the one from below: like the fingers of somebody who is waiting to hear something
        for (id, n, way) in [(LID[2], 11usize, -1.0f32), (COMB, 10, 1.0)] {
            m.joint(id, MOUTH.into(), |m| {
                for i in 0..n {
                    let u = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * 0.93;
                    let k = (1.0 - u * u).sqrt();
                    let j = m.s.h(900 + i as i64 + n as i64);
                    // (past the middle, and not all of them equally far)
                    let tip = 17.0 + 13.0 * j;
                    let at = |a: f32, r: f32| lens(u, -way * a, r).to_array();
                    m.horn(&[at(66.0, 27.6), at(46.0, 29.4), at(24.0, 30.0), at(4.0, 29.4), at(-tip * 0.6, 28.6), at(-tip, 27.4)], &[1.3, 2.3, 1.7, 1.5, 1.0, 0.24].map(|r| r * (0.72 + 0.36 * k)), 5, "bio_bone", BONE.scale(0.9 + 0.16 * j));
                }
            });
        }
        // the knuckles they turn on
        for q in LR {
            m.horn(&[[q * 34.0, MOUTH.y, MOUTH.z], [q * 38.0, MOUTH.y, MOUTH.z], [q * 43.0, MOUTH.y, MOUTH.z]], &[3.0, 6.4, 3.4], 7, "bio_bone", BONE);
        }
        throat(m);
        tongue(m);
    });
}
/// What is behind the teeth. There are five of them in there, in the wall, and it is not said who.
fn throat(m: &mut M) {
    let at = |a: f32, z: f32| {
        // (it narrows)
        let k = ((z + 8.0) / 52.0).clamp(0.0, 1.0);
        let (s, c) = a.sin_cos();
        Vec3::new(c * (WIDE - 1.0 - 22.0 * k), MOUTH.y + 2.0 * k + s * (ROUND - 1.0 - 14.0 * k), z)
    };
    sheet(m, [16, 4], [190.0, 54.0], "bio_vein", DARK, |u, v| at((1.0 - u) * TAU, 44.0 - 52.0 * (1.0 - v)));
    for i in 0..4u8 {
        let z = -1.0 + 12.0 * i as f32;
        m.joint(RING + i, [0.0, MOUTH.y, z], |m| {
            let pts: Vec<[f32; 3]> = (0..=14).map(|j| at(j as f32 / 14.0 * TAU + 0.3, z).to_array()).collect();
            m.horn(&pts, &[2.6 - 0.3 * i as f32], 5, "bio_rib", BONE.scale(0.9 - 0.12 * i as f32));
        });
    }
    for (x, y, z, r) in [(-3.0f32, 55.0f32, 40.0f32, 8.0f32), (7.0, 49.0, 42.0, 6.4), (-9.0, 45.0, 42.0, 5.0), (1.0, 42.0, 43.0, 4.4), (6.0, 60.0, 43.0, 4.0)] {
        m.lathe([x, y, z], [-x * 0.03, (50.0 - y) * 0.03, -1.0], &[[r, -r * 0.4], [r * 0.9, r * 0.3], [r * 0.5, r * 0.75], [0.0, r * 0.9]], 8, "bio_sac", hx(0xD8A080));
    }
    for (i, (a, z, lean)) in [(90.0f32, 9.0f32, -5.0f32), (32.0, 4.0, 7.0), (150.0, 5.0, 3.0), (-22.0, 7.0, -8.0), (201.0, 6.0, 6.0)].into_iter().enumerate() {
        let o = at(a.to_radians(), z);
        let o = Vec3::new(o.x * 0.82, MOUTH.y + (o.y - MOUTH.y) * 0.80, z);
        face(m, FACE + i as u8, o, turned(if a == 90.0 { -16.0 } else { 0.0 }, o.x * 0.8, lean), 11.5);
    }
}
/// Somebody's, once: a brow, two hollows with nothing in them, a nose, cheeks that have fallen in. The jaw is on a joint.
fn face(m: &mut M, id: u8, o: Vec3, turn: Quat, big: f32) {
    let p = |x: f32, y: f32, z: f32| (o + turn * (Vec3::new(x, y, z) * big)).to_array();
    // (none of this is its own. It is what is left of them, and it is smoother than anything else in there)
    let (t, c) = ("wax", hx(0xB8A690));
    // over the crown, down to the brow; and from the cheekbones to where the teeth are
    m.horn(&[p(0.0, 0.78, 0.34), p(0.0, 0.62, 0.10), p(0.0, 0.40, -0.02), p(0.0, 0.20, 0.0)], &[big * 0.20, big * 0.36, big * 0.44, big * 0.42], 8, t, c);
    m.taper(p(0.0, 0.13, 0.04), p(0.0, 0.25, -0.02), [big * 0.80, big * 0.62], [big * 0.84, big * 0.70], 0.0, t, c.scale(1.04));
    m.taper(p(0.0, 0.14, 0.04), p(0.0, -0.26, 0.02), [big * 0.84, big * 0.62], [big * 0.50, big * 0.52], 0.0, t, c.scale(0.94));
    m.taper(p(0.0, 0.18, -0.30), p(0.0, -0.10, -0.42), [big * 0.09, big * 0.10], [big * 0.17, big * 0.12], 0.0, t, c.scale(1.08));
    for q in LR {
        m.taper(p(q * 0.24, 0.02, -0.24), p(q * 0.34, -0.05, -0.16), [big * 0.22, big * 0.10], [big * 0.10, big * 0.12], 0.0, t, c.scale(1.05));
        // grown over, at the edges
        m.horn(&[p(q * 0.62, 0.66, 0.30), p(q * 0.44, 0.24, 0.02), p(q * 0.38, -0.30, 0.05), p(q * 0.6, -0.8, 0.30)], &[big * 0.12, big * 0.09, big * 0.07, big * 0.12], 5, "bio_sinew", MEAT);
    }
    let mut hole = |x: f32, y: f32, z: f32, w: f32, h: f32| m.film([p(x + w, y + h, z), p(x + w * 0.8, y - h, z), p(x - w * 0.8, y - h, z), p(x - w, y + h, z)], "cast_black", hx(0x181216));
    hole(-0.20, 0.10, -0.325, 0.135, 0.085);
    hole(0.20, 0.10, -0.325, 0.135, 0.085);
    hole(0.0, -0.36, -0.14, 0.18, 0.17);
    m.joint(id, p(0.0, -0.06, 0.12), |m| m.taper(p(0.0, -0.22, 0.02), p(0.0, -0.58, -0.04), [big * 0.54, big * 0.52], [big * 0.30, big * 0.34], 0.0, t, c.scale(0.98)));
}
/// Six plates, and it lies folded up in there like a drawer in a drawer. Each is fixed to the one before it.
fn tongue(m: &mut M) {
    fn plate(m: &mut M, i: u8) {
        let y = 27.0 + 0.5 * i as f32;
        let (w, z) = (13.6 - 0.7 * i as f32, 8.0);
        m.joint(TONGUE + i, [0.0, y, z], |m| {
            let at = |u: f32, v: f32| Vec3::new(w * (1.0 - 2.0 * u), y + 0.4 + 3.4 * (1.0 - 2.0 * u).powi(2), z - 14.5 * (1.0 - v) + 0.6);
            sheet(m, [6, 1], [w * 2.0, 15.0], "bio_plate", hx(0xE0C8C8), |u, v| at(u, v) + Vec3::Y * 0.4);
            sheet(m, [6, 1], [w * 2.0, 15.0], "bio_sinew", MEAT, |u, v| at(1.0 - u, v) - Vec3::Y * 1.2);
            sheet(m, [1, 1], [8.0, 15.0], "bio_spine", BONE, |u, v| Vec3::new(4.0 - 8.0 * u, y + 1.5, z - 14.6 * (1.0 - v) + 0.4) + Vec3::Y * 0.2);
            let edge: Vec<[f32; 3]> = (0..=6).map(|k| (at(k as f32 / 6.0, 0.0) - Vec3::Y * 0.2).to_array()).collect();
            m.horn(&edge, &[0.9, 1.1, 1.3, 1.5, 1.3, 1.1, 0.9], 5, "bio_bone", BONE);
            for q in LR {
                m.horn(&[[q * w, y + 3.6, z], [q * w, y + 3.6, z - 14.0]], &[1.1], 5, "bio_bone", BONE.scale(0.94));
                for k in 0..3 {
                    let z = z - 2.4 - 4.4 * k as f32;
                    m.taper([q * w, y + 3.4, z], [q * (w - 1.0), y + 7.4, z - 1.6], [1.5, 1.3], [0.3, 0.3], 0.0, "bio_bone", hx(0xF0E6D0));
                }
            }
            if i < 5 {
                plate(m, i + 1);
            }
        });
    }
    plate(m, 0);
}

/// To the right of the mouth: what it has, and whoever is in there with that.
fn crop(m: &mut M) {
    // a hollow
    sheet(m, [10, 8], [60.0, 90.0], "bio_vein", DARK, |u, v| {
        let (a, b) = ((u - 0.5) * PI, (v - 0.5) * PI);
        CROP + Vec3::new(-a.sin() * b.cos() * 20.0, b.sin() * 38.0, a.cos() * b.cos() * 38.0)
    });
    for (i, (x, y, z, r)) in [(0.0f32, 8.0f32, 27.0f32, 11.0f32), (-8.0, -14.0, 22.0, 9.0), (8.0, -10.0, 24.0, 8.0), (4.0, 24.0, 20.0, 8.0), (-9.0, 20.0, 18.0, 6.5)].into_iter().enumerate() {
        let o = CROP + Vec3::new(x, y, z);
        m.joint(SAC + i as u8, o.into(), |m| m.lathe(o.into(), [0.0, 0.2, -1.0], &[[0.0, -r * 0.8], [r * 0.8, -r * 0.5], [r, r * 0.1], [r * 0.7, r * 0.8], [0.0, r]], 8, "bio_sac", hx(0xE0B090)));
    }
    // its rim, and the skin over it
    let rim: Vec<[f32; 3]> = (0..=18).map(|i| { let (s, c) = (i as f32 / 18.0 * TAU).sin_cos(); (CROP + Vec3::new(c * 17.6, s * 36.2, -1.0 - 1.5 * s)).to_array() }).collect();
    m.horn(&rim, &[2.5], 5, "bio_bone", BONE.scale(0.9));
    m.joint(SKIN, CROP.into(), |m| {
        sheet(m, [6, 8], [36.0, 74.0], "bio_membrane", W, |u, v| {
            let (x, y) = (1.0 - 2.0 * u, 2.0 * v - 1.0);
            // (a square, made round)
            let (x, y) = (x * (1.0 - y * y * 0.5).sqrt(), y * (1.0 - x * x * 0.5).sqrt());
            CROP + Vec3::new(x * 17.4, y * 36.0, -8.0 * (1.0 - x * x - y * y).max(0.0).sqrt() - 0.6)
        });
        for (a, b, c) in [([-13.0, 25.0, -3.0], [-4.0, 5.0, -9.0], [-9.0, -24.0, -4.5]), ([12.0, 26.0, -3.0], [9.0, 0.0, -7.6], [13.0, -20.0, -4.0]), ([-4.0, 5.0, -9.0], [6.0, -12.0, -8.4], [2.0, -31.0, -4.4])] {
            m.horn(&[(CROP + Vec3::from(a)).into(), (CROP + Vec3::from(b)).into(), (CROP + Vec3::from(c)).into()], &[1.0, 0.8, 0.5], 4, "bio_sinew", hx(0x9A6A6A));
        }
    });
    // the shape of a hand, for whoever has one, and puts it against the skin
    let o = CROP + Vec3::new(0.0, 0.0, 16.0);
    m.joint(PALM, o.into(), |m| {
        m.taper((o + Vec3::new(0.0, -3.4, 0.0)).into(), (o + Vec3::new(0.0, 2.6, -0.4)).into(), [5.4, 2.4], [6.6, 2.4], 0.0, "bio_flesh", hx(0xB08074));
        for i in 0..5 {
            let a = (i as f32 - 2.0) * 13.0 - 4.0;
            let (s, c) = a.to_radians().sin_cos();
            let (from, long) = if i == 0 { (Vec3::new(-3.0, -1.6, 0.0), 4.6) } else { (Vec3::new((i as f32 - 2.5) * 1.8, 2.2, 0.0), 5.6 - (i as f32 - 2.4).abs() * 0.6) };
            let w = if i == 0 { Vec3::new(-0.86, 0.5, 0.0) } else { Vec3::new(s, c, 0.0) };
            m.horn(&[(o + from).into(), (o + from + w * long).into()], &[1.1, 0.7], 5, "bio_flesh", hx(0xB88878));
        }
    });
    // ---- and what goes on from there, on the other side, down into the floor
    let way: Vec<Vec3> = [[-48.0, 97.0, -4.0], [-64.0, 91.0, -9.0], [-82.0, 80.0, -13.0], [-84.0, 66.0, -15.0], [-68.0, 59.0, -17.0], [-53.0, 52.0, -14.0], [-55.0, 39.0, -14.0], [-70.0, 34.0, -16.0], [-86.0, 27.0, -14.0], [-83.0, 15.0, -13.0], [-79.0, 5.4, -12.0]].map(Vec3::from).to_vec();
    for i in 0..10 {
        let (a, b) = (way[i], way[i + 1]);
        let (o, w) = ((a + b) * 0.5, (b - a).normalize());
        m.joint(GUT + i as u8, o.into(), |m| m.horn(&[(a - w * 2.4).into(), a.lerp(b, 0.25).into(), a.lerp(b, 0.75).into(), (b + w * 2.4).into()], &[5.2, 6.6, 6.6, 5.2], 7, "bio_rib", hx(0xA08C84)));
    }
    // pipes, that were pipes before anybody had the idea
    for (x, z, r) in [(-37.0f32, 8.0f32, 3.2f32), (-26.0, 10.0, 2.4), (-9.0, 12.0, 3.6), (7.0, 11.0, 2.8), (24.0, 10.0, 3.8), (35.0, 9.0, 2.6)] {
        let a = arch(x);
        m.gut(&[[x * 0.7, 104.0, -4.0], [x * 1.05, a.y - 10.0, a.z + 1.0], [x * 1.1, a.y + 6.0, z - 12.0], [x * 1.3, 170.0, z]], r, "bio_conduit", W);
    }
    for q in LR {
        m.gut(&[[q * 47.0, 0.4, -6.0], [q * 52.0, 30.0, -12.0], [q * 45.0, 62.0, -15.0], [q * 50.0, 90.0, -10.0], [q * 40.0, 112.0, -10.0]], 2.6, "bio_conduit", W);
        m.gut(&[[q * 30.0, 1.4, -10.0], [q * 40.0, 14.0, -16.0], [q * 60.0, 12.0, -14.0], [q * 74.0, 2.0, -8.0]], 2.2, "bio_conduit", W);
    }
}

/// An arm of its own, and what is on the end of that. (It is drawn as it lies over the mouth.)
fn arm(m: &mut M, i: usize, q: f32) {
    let on = |v: Vec3| Vec3::new(v.x * q, v.y, v.z);
    let (a, b, c) = (on(SHOULDER), on(ELBOW), on(WRIST));
    let [s, e, w] = ARM[i];
    m.horn(&[(a + Vec3::new(-q * 9.0, 7.0, 7.0)).into(), (a + Vec3::new(-q * 2.0, 3.0, 2.0)).into(), a.into()], &[6.0, 7.4, 5.0], 7, "bio_bone", BONE);
    m.joint(s, a.into(), |m| {
        let d = (b - a).normalize();
        m.horn(&[(a - d * 3.0).into(), (a + d * 2.0).into(), (a + d * 7.0).into(), (a + d * 24.0).into(), (b - d * 5.0).into(), b.into()], &[3.0, 4.6, 3.2, 2.5, 3.2, 3.8], 6, "bio_bone", BONE);
        let out = Vec3::new(q * 0.5, 0.2, -0.8).normalize();
        m.horn(&[(a + out * 2.6).into(), (a + d * 14.0 + out * 4.6).into(), (a + d * 32.0 + out * 3.4).into(), (b + out * 2.4).into()], &[1.0, 2.0, 1.4, 0.8], 5, "bio_sinew", MEAT);
        m.horn(&[(a - out * 2.4).into(), (a + d * 20.0 - out * 4.4).into(), (b - out * 2.0).into()], &[1.3, 1.5, 1.2], 5, "bio_conduit", W);
        m.joint(e, b.into(), |m| {
            let d = (c - b).normalize();
            let up = d.cross(Vec3::new(0.0, 0.0, q)).normalize();
            m.horn(&[(b - d * 5.5).into(), (b - d * 1.0).into(), (b + d * 3.0).into()], &[1.2, 3.4, 2.6], 6, "bio_bone", BONE.scale(0.95));
            m.horn(&[(b + up * 1.6).into(), (b + d * 20.0 + up * 2.2).into(), (c + up * 0.9).into()], &[2.1, 1.3, 1.7], 5, "bio_bone", BONE);
            m.horn(&[(b - up * 1.6).into(), (b + d * 20.0 - up * 2.6).into(), (c - up * 0.9).into()], &[1.7, 1.1, 1.5], 5, "bio_bone", BONE.scale(0.96));
            m.horn(&[(b + d * 3.0).into(), (b + d * 13.0 - up * 0.6).into(), (c - d * 4.0).into()], &[1.6, 2.4, 0.7], 5, "bio_sinew", MEAT);
            m.joint(w, c.into(), |m| hand(m, i, q, c));
        });
    });
}
/// Drawn with the fingers up and the palm to the wall; the thumb is on the outside. (`x` to the side of that, `y` out of the palm, `z` along the fingers.)
fn hand(m: &mut M, i: usize, q: f32, c: Vec3) {
    let at = |x: f32, y: f32, z: f32| (c + Vec3::new(x * q, z, y)).to_array();
    m.horn(&[at(0.0, 0.0, -1.6), at(0.0, 0.0, 1.6)], &[2.0, 2.3], 6, "bio_bone", BONE);
    m.taper(at(0.0, 0.0, 1.0), at(0.0, 0.3, 8.6), [4.4, 2.4], [8.4, 2.0], 0.0, "bio_flesh", MEAT);
    for k in 0..3 {
        // what the fingers are pulled by, over the back of it
        let x = (k as f32 - 1.0) * 2.8;
        m.horn(&[at(x * 0.4, -1.2, 1.0), at(x, -1.3, 8.2)], &[0.6, 0.8], 4, "bio_bone", BONE);
    }
    for k in 0..4u8 {
        let id = FINGER + i as u8 * 8 + k * 2;
        let (o, w, l) = if k == 3 { (Vec3::new(3.0, 0.2, 2.6), Vec3::new(0.82, 0.10, 0.56).normalize(), 5.6) } else { let x = k as f32 - 1.0; (Vec3::new(x * 2.9, 0.2, 8.4 + 0.6 * (1.0 - x.abs())), Vec3::new(x * 0.10, 0.0, 1.0).normalize(), 7.4 - 0.7 * x.abs()) };
        let p = |d: f32, y: f32| at(o.x + w.x * d, o.y + w.y * d + y, o.z + w.z * d);
        m.joint(id, p(0.0, 0.0), |m| {
            m.horn(&[p(-0.8, 0.0), p(0.6, 0.0), p(l * 0.55, -0.1), p(l, 0.0)], &[1.1, 1.35, 0.8, 1.1], 5, "bio_bone", BONE);
            m.joint(id + 1, p(l, 0.0), |m| {
                m.horn(&[p(l - 0.4, 0.0), p(l + 3.0, -0.1), p(l * 1.8, 0.1)], &[1.05, 0.72, 0.5], 5, "bio_bone", BONE.scale(1.04));
                m.taper(p(l * 1.45, 0.35), p(l * 1.86, 0.3), [1.7, 0.9], [1.3, 0.8], 0.0, "bio_flesh", hx(0xC09890));
            });
        });
    }
}

/// An eye, with whatever shuts over it. It is alive, and so it may shine.
fn eye(m: &mut M, i: u8, o: Vec3, r: f32) {
    let ring: Vec<[f32; 3]> = (0..=10).map(|k| { let (s, c) = (k as f32 / 10.0 * TAU).sin_cos(); (o + Vec3::new(c * r * 1.42, s * r * 1.25, r * 0.25)).to_array() }).collect();
    m.horn(&ring, &[r * 0.46, r * 0.36, r * 0.5, r * 0.38, r * 0.44], 5, "bio_flesh", MEAT);
    m.horn(&[(o + Vec3::Z * (r * 3.4 + 4.0)).into(), (o + Vec3::Z * r * 0.4).into()], &[r * 1.0, r * 1.3], 6, "bio_sinew", MEAT);
    m.joint(BALL + i, o.into(), |m| {
        m.lathe(o.into(), [0.0, 0.0, 1.0], &[[0.0, -r * 0.8], [r * 0.80, -r * 0.62], [r * 0.99, -r * 0.1], [r * 0.8, r * 0.6]], 8, "bio_flesh", hx(0x7A7068));
        // (the middle of the picture, cut out round)
        let p = |k: usize| { let (s, c) = ((k as f32 + 0.5) * TAU / 8.0).sin_cos(); Vec2::new(c, s) * 0.80 * r };
        let from = m.q.len();
        m.faces(o - Vec3::Z * r * 0.9, Vec3::new(r * 0.6, r * 0.6, 0.2), Quat::IDENTITY, "bio_eye", W, [[3, 4, 7, 0], [3, 0, 1, 2], [7, 4, 5, 6]].map(|n| {
            let v = n.map(|k| { let v = p(k % 8); o + Vec3::new(v.x, v.y, -r * 0.84) });
            (if (v[1] - v[0]).cross(v[2] - v[1]).z > 0.0 { [v[3], v[2], v[1], v[0]] } else { v }, 0.0)
        }));
        for q in &mut m.q[from..] {
            q.uv = q.p.map(|v| Vec2::new(0.5 - (v.x - o.x) / r * 0.36, 0.5 - (v.y - o.y) / r * 0.36));
        }
    });
    for (id, up) in [(OVER + i, 1.0f32), (UNDER + i, -1.0)] {
        m.joint(id, o.into(), |m| {
            let at = |u: f32, deg: f32| { let k = (1.0 - (1.0 - 2.0 * u).powi(2)).max(0.0).sqrt(); let (s, c) = deg.to_radians().sin_cos(); o + Vec3::new((1.0 - 2.0 * u) * r * 1.16, s * r * 1.12 * k, -c * r * 1.14 * k) };
            sheet(m, [5, 2], [r * 3.0, r * 2.0], "bio_flesh", MEAT.scale(0.9), |u, v| if up > 0.0 { at(u, 96.0 * v - 2.0) } else { at(u, -96.0 * (1.0 - v) - 2.0) });
        });
    }
}

/// What people have put there since.
fn crew(m: &mut M, k: &Skin, on: bool) {
    // a grating for whatever runs out, and planks to stand on beside it
    m.b(0.0, 0.0, -36.0, 66.0, 1.0, 23.0, "cast_black");
    m.b(0.0, 1.0, -36.0, 62.0, 0.8, 19.0, "grate");
    for q in LR {
        m.b(q * 32.0, 0.0, -36.0, 2.6, 2.2, 23.6, k.joint);
        for i in 0..3 {
            let z = -44.0 + i as f32 * 7.6;
            let j = m.s.h(980 + i as i64 + q as i64 * 9);
            m.r(q * (57.0 + 3.0 * j), 1.1, z, 44.0 - 6.0 * j, 1.8, 6.8, [0.0, (j - 0.5) * 5.0, 0.0], "grey_planks", hx(0xB8A898).scale(0.8 + 0.2 * j));
        }
    }
    m.b(0.0, 0.0, -47.2, 66.8, 2.2, 1.6, k.joint);
    // ---- a bracket, a hook and a bucket. It has learnt where that is
    let b = BUCKET;
    m.bar([b.x, 70.0, -10.0], [b.x, 70.0, b.z - 1.0], 2.2, k.joint, W);
    m.bar([b.x, 56.0, -14.0], [b.x, 69.0, b.z + 8.0], 1.6, k.joint, W);
    m.b(b.x, 66.0, -18.0, 9.0, 8.0, 3.0, k.plate);
    m.joint(PAIL, [b.x, 69.0, b.z], |m| {
        m.horn(&[[b.x, 69.4, b.z], [b.x + 1.4, 66.0, b.z], [b.x, 64.0, b.z]], &[0.6], 4, "brushed", OILED);
        for q in LR {
            m.bar([b.x, 64.6, b.z], [b.x + q * 6.0, b.y + 8.0, b.z], 0.5, "steel_dark", W);
        }
        m.lathe([b.x, b.y - 4.0, b.z], [0.0, 1.0, 0.0], &[[0.0, 0.0], [5.0, 0.0], [6.8, 12.4], [6.2, 12.4], [4.8, 3.0], [0.0, 3.0]], 9, "tin", hx(0xA8A49C));
        for i in 0..6 {
            let j = |n: i64| m.s.h(990 + i * 5 + n) - 0.5;
            let (x, z, a, e) = (j(0) * 6.0, j(1) * 6.0, j(2) * 60.0, j(3) * 180.0);
            m.r(b.x + x, b.y + 1.2 + 0.4 * i as f32, b.z + z, 4.6, 0.3, 2.8, [a, e, 0.0], "bio_tag", W);
        }
    });
    // one more, that is not in there yet
    m.joint(TAGGED, [b.x, b.y - 0.6, b.z], |m| {
        m.b(b.x, b.y - 0.75, b.z, 6.0, 0.3, 4.4, "brushed");
        for q in LR {
            let y = b.y - 0.6 + q * 0.2;
            m.decal(if q > 0.0 { [[b.x + 2.7, y, b.z + 1.9], [b.x + 2.7, y, b.z - 1.9], [b.x - 2.7, y, b.z - 1.9], [b.x - 2.7, y, b.z + 1.9]] } else { [[b.x + 2.7, y, b.z - 1.9], [b.x + 2.7, y, b.z + 1.9], [b.x - 2.7, y, b.z + 1.9], [b.x - 2.7, y, b.z - 1.9]] }, "bio_tag", W);
        }
    });
    // ---- a trough, from when it was only somewhere to put the slag. There is a little in it still
    let (a, e) = (Vec3::new(-97.0, 150.0, -24.0), Vec3::new(-62.0, 113.0, -27.0));
    for (x, y) in [(-1.0f32, 5.0f32), (0.0, 0.0), (1.0, 5.0)] {
        let z = Vec3::Z * x * 6.4;
        let y = Vec3::new(0.72, 0.69, 0.0) * y * 0.6;
        m.taper((a + z + y).into(), (e + z + y).into(), if x == 0.0 { [12.6, 1.2] } else { [7.4, 1.3] }, if x == 0.0 { [12.6, 1.2] } else { [6.0, 1.3] }, if x == 0.0 { 90.0 } else { 0.0 }, "rust_heavy", hx(0xC8B0A0));
    }
    m.taper((a + Vec3::Y * 1.6).into(), (e + Vec3::Y * 1.4 + (e - a).normalize() * 2.0).into(), [9.0, 1.6], [6.0, 1.4], 90.0, "slag", W);
    for (h, up) in [(0.18f32, 26.0f32), (0.78, 44.0)] {
        let o = a.lerp(e, h);
        for q in LR {
            m.horn(&[(o + Vec3::new(0.0, 4.0, q * 6.8)).into(), (o + Vec3::new(1.0, up * 0.6, q * 3.0 + 4.0)).into(), (o + Vec3::new(0.0, up, 12.0)).into()], &[0.6], 4, "steel_dark", W);
        }
    }
    // ---- a shelf, and what has been left on it, by whoever works down here at night and does not talk about it
    let (x, y, z) = (-83.0, 50.0, -37.0);
    m.b(x, y, z, 26.0, 1.4, 8.6, "grey_planks");
    for q in LR {
        m.bar([x + q * 7.6, y + 0.4, z + 3.0], [x + q * 7.6, y + 9.0, z + 8.6], 0.5, "steel_dark", W);
    }
    m.candle(x - 9.6, y + 1.4, z - 0.6, 2.0, 3.6, on);
    m.candle(x - 6.4, y + 1.4, z + 1.6, 1.8, 1.7, false);
    m.candle(x + 10.0, y + 1.4, z + 0.8, 2.2, 5.0, on);
    m.vessel(x + 5.4, y + 1.4, z - 1.2, 1.8, 3.4, "tin", W, "steel_dark", 0.5);
    m.bottle(x + 1.6, y + 1.4, z + 1.4, 6.4, hx(0x5A7A5A), false);
    m.horn(&[[x + 1.6, y + 7.0, z + 1.4], [x + 1.9, y + 10.4, z + 1.0], [x + 3.4, y + 11.8, z - 0.4]], &[0.2], 4, "bio_sinew", hx(0x608060));
    for i in 0..4 {
        m.drum(x - 2.4 + 0.2 * (i % 2) as f32, y + 1.4 + 0.42 * i as f32, z - 1.0, 1.1, 0.4, "brass", "brass", W);
    }
    // ---- how it is with it today
    let (gx, gy, gz) = (-57.0, 104.0, -31.0);
    m.horn(&[[gx, gy, gz + 2.0], [gx, gy, gz - 0.6]], &[5.7, 5.4], 10, "brass", OILED);
    disc(m, Vec3::new(gx, gy, gz - 0.8), 4.7, 10, "plaster_cream", hx(0xE0D8C0));
    for i in 0..7 {
        let (s, c) = (-120.0 + 40.0 * i as f32).to_radians().sin_cos();
        m.taper([gx - s * 3.3, gy + c * 3.3, gz - 0.8], [gx - s * 4.3, gy + c * 4.3, gz - 0.8], [0.5, 0.3], [0.5, 0.3], 0.0, "cast_black", if i > 4 { hx(0xFF6050) } else { W });
    }
    m.joint(NEEDLE, [gx, gy, gz - 1.3], |m| m.taper([gx, gy - 1.0, gz - 1.3], [gx, gy + 3.9, gz - 1.3], [0.9, 0.3], [0.3, 0.3], 0.0, "cast_black", W));
    m.gut(&[[gx, gy, gz + 1.0], [gx + 3.0, gy + 1.0, gz + 9.0], [gx + 9.0, gy - 4.0, gz + 20.0]], 1.0, "copper", W);
    m.horn(&[[gx - 6.6, gy + 2.0, gz + 3.6], [gx + 6.6, gy - 2.0, gz + 3.6]], &[0.9], 5, k.joint, W);
    // ---- a band round one of the ribs, where it was cracked
    let r = |y: f32| Vec3::new(46.2, y, -34.0);
    for (y, big) in [(62.0f32, 4.6f32), (69.0, 4.8)] {
        m.horn(&[(r(y) - Vec3::Y * 1.3).into(), (r(y) + Vec3::Y * 1.3).into()], &[big], 8, k.joint, W);
        m.bolts([42.4, y, -38.0], [49.6, y, -38.0], 2, 1.5, [0.0, 0.0, -1.0]);
    }
    m.taper([46.2, 59.0, -38.4], [46.2, 72.0, -38.6], [3.0, 0.9], [3.0, 0.9], 0.0, k.plate, k.coat);
    // ---- somebody has put a chair there. It looks at the skin
    let (x, z) = (66.0, -37.0);
    for q in LR {
        m.bar([x + q * 5.4, 0.0, z - 6.4], [x + q * 5.0, 30.0, z - 7.4], 1.3, "steel_dark", W);
        m.bar([x + q * 5.4, 0.0, z + 5.4], [x + q * 5.0, 14.0, z + 4.8], 1.3, "steel_dark", W);
        m.bar([x + q * 5.4, 5.0, z - 6.4], [x + q * 5.4, 5.0, z + 5.2], 0.9, "steel_dark", W);
    }
    m.r(x, 14.6, z - 0.8, 12.6, 1.5, 12.8, [2.0, 0.0, 0.0], "leather", hx(0x9A8A78));
    m.r(x, 26.0, z - 7.4, 11.6, 8.0, 1.4, [4.0, 0.0, 0.0], "leather", hx(0x9A8A78));
    // what they wear when they go home, over the back of it; and on the seat what they write down, and a pencil
    let coat = m.s.cloth.lerp(hx(0x4A4A50), 0.55);
    m.r(x - 1.0, 24.4, z - 8.7, 9.4, 13.0, 1.1, [4.0, 0.0, 2.0], "cloth_twill", coat);
    m.r(x - 1.0, 30.4, z - 7.6, 9.8, 1.4, 3.4, [4.0, 0.0, 2.0], "cloth_twill", coat.scale(0.85));
    m.r(x + 0.6, 15.9, z - 0.2, 5.6, 0.7, 7.4, [2.0, 16.0, 0.0], "paper", hx(0xD8CCB0));
    m.r(x - 3.0, 15.8, z + 0.6, 0.5, 0.5, 5.0, [2.0, -24.0, 0.0], "brass", W);
    m.vessel(x + 10.4, 2.0, z + 1.0, 1.9, 3.8, "tin", W, "steel_dark", 0.7);
    // (it has got hold of the leg of that. It has taken its time over it)
    let (lx, lz) = (x + 5.4, z + 5.4);
    m.gut(&[[60.0, 1.0, -12.0], [68.0, 2.4, -20.0], [lx - 1.6, 2.6, lz + 3.6], [lx + 1.6, 3.4, lz + 0.6], [lx - 0.4, 4.6, lz - 1.7], [lx - 1.6, 6.2, lz + 0.4], [lx + 0.6, 7.6, lz + 1.4], [lx + 1.1, 9.4, lz - 0.6]], 0.8, "bio_sinew", MEAT.scale(1.3));
    // a tally, wired to two of the ribs. Nobody has asked what is being counted
    m.r(86.0, 57.0, -40.0, 17.0, 14.0, 1.0, [-3.0, 0.0, 2.0], "dark_planks", W);
    m.decal([[93.6, 63.6, -40.9], [93.2, 50.7, -40.3], [78.6, 50.2, -40.3], [79.0, 63.1, -40.9]], "tally", W);
    for (a, b) in [(80.0, 84.4), (92.6, 96.4)] {
        m.bar([a, 63.4, -39.8], [b, 71.0, -33.8], 0.4, "steel_dark", W);
    }
    // and the piece that is missing, in the corner, with a number on it
    m.horn(&[[97.0, 1.0, -44.0], [98.0, 14.0, -40.0], [96.6, 30.0, -33.0], [94.0, 40.0, -26.0]], &[3.0, 3.4, 3.3, 3.0], 6, "bio_bone", BONE);
    m.r(97.4, 21.0, -41.0, 2.8, 4.6, 0.3, [18.0, 0.0, 6.0], "bio_tag", W);
    // ---- a light, on a bracket of its own, for whoever has to go there
    let o = [-40.0, 126.0, -34.0];
    m.bar([o[0], o[1] + 5.4, o[2]], [o[0], o[1] + 8.0, -14.0], 1.3, k.joint, W);
    m.caged(o, 3.2, if k.kuro { hx(0xA0F0FF) } else { hx(0xFFB060) }, on);
    m.gut(&[[o[0], o[1] + 5.0, o[2]], [o[0] - 6.0, o[1] + 1.0, o[2] + 8.0], [o[0] - 22.0, o[1] - 6.0, o[2] + 6.0], [-84.0, 108.0, -26.0], [-98.0, 70.0, -18.0], [-99.0, 0.4, -14.0]], 0.6, "rubber", RUB);
    if on {
        m.quick(Motion::Fall { by: 24.0, every: 4.3, at: 0.3 }, [12.0, 26.0, -36.0], |m| m.t(12.0, 26.0, -36.0, 0.5, 1.2, 0.5, "asphalt", hx(0x3A2A20)));
    }
}

// ---------------------------------------------------------------------------------------- what it does

/// Is it somebody, or what is left of them, with a trunk to it? Those it lays down. Anything else it only puts down.
fn body(l: &Cargo) -> bool {
    l.sort == Sort::Body
}

fn feed(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let who = l.soul && matches!(l.sort, Sort::Body | Sort::Head);
    let watched = who && l.awake;
    if !who {
        // nobody is in it. It is taken in as one takes in the washing
        let mut v = vec![Beat::of(TAKE, r.below(4) as u8, r.range(1.8, 2.4)), Beat::of(OPEN, r.below(4) as u8, r.range(1.6, 2.2)), Beat::of(LAY, r.below(4) as u8, r.range(2.0, 2.6))];
        v.push(Beat::of(DRAW, 0, r.range(1.8, 2.6)));
        v.push(Beat::of(SHUT, 0, r.range(1.7, 2.3)).does(Does::Own(1)).at(0.93));
        v.push(Beat::of(PASS, 0, r.range(2.2, 3.0)));
        v.push(Beat::of(BROOD, r.below(3) as u8, r.range(3.0, 5.5)));
        v.push(Beat::of(SINK, r.below(4) as u8, r.range(3.2, 4.4)).does(Does::Melts).at(0.88));
        v.push(Beat::of(SIGH, r.below(4) as u8, r.range(3.2, 4.4)));
        return v;
    }
    let mut v = vec![Beat::of(TAKE, r.below(4) as u8, r.range(2.8, 3.6))];
    let arms = [Seat::ArmL, Seat::ArmR].into_iter().filter(|s| l.has(*s)).count();
    // (whether it has seen them before is their own dice, and it is not often)
    let known = if r.chance(0.28) { KNOWN } else { 0 };
    let first = r.chance(0.5);
    if first {
        v.push(Beat::of(EYE, r.below(4) as u8, r.range(2.6, 4.2)));
    }
    v.push(Beat::of(OPEN, r.below(4) as u8, r.range(2.8, 3.8)));
    if !first && r.chance(0.6) {
        v.push(Beat::of(EYE, r.below(4) as u8 | GAPES, r.range(2.4, 3.6)));
    }
    v.push(Beat::of(LAY, r.below(4) as u8, r.range(3.4, 4.4)));
    let folded = if body(l) && arms == 2 && r.chance(if watched { 0.8 } else { 0.95 }) {
        v.push(Beat::of(FOLD, r.below(4) as u8, r.range(2.8, 3.8)));
        FOLDED
    } else {
        0
    };
    if known > 0 {
        v.push(Beat::of(KNOW, r.below(3) as u8 | folded | known, r.range(4.0, 6.0)));
    }
    let with = folded | known;
    if r.chance(if watched { 0.55 } else { 0.2 }) {
        // it stops, with only the face out
        v.push(Beat::of(DRAW, 1 | with, r.range(1.9, 2.6)));
        v.push(Beat::of(STAY, r.below(4) as u8 | with, r.range(2.2, 4.4)));
        v.push(Beat::of(DRAW, 2 | with, r.range(1.8, 2.6)));
    } else {
        v.push(Beat::of(DRAW, with, r.range(3.4, 4.6)));
    }
    v.push(Beat::of(SHUT, with, r.range(2.6, 3.4)).does(Does::Own(1)).at(0.93));
    v.push(Beat::of(PASS, with, r.range(2.8, 3.6)));
    v.push(Beat::of(BROOD, r.below(4) as u8 | with, r.range(4.0, 6.5)));
    if watched && (arms > 0 || !body(l)) && r.chance(0.7) {
        if arms > 0 && body(l) {
            v.push(Beat::of(KNOCK, r.below(8) as u8 | with, r.range(2.8, 3.6)));
        } else {
            v.push(Beat::of(BROOD, 4 | with, r.range(2.4, 3.4)));
        }
        v.push(Beat::of(BROOD, r.below(4) as u8 | with, r.range(3.0, 5.0)));
    }
    v.push(Beat::of(SINK, with, r.range(4.0, 5.4)).does(Does::Melts).at(0.88));
    v.push(Beat::of(SIGH, r.below(4) as u8, r.range(3.4, 4.6)));
    // what has a number on it, it gives back; if it did not know them
    if known == 0 && r.chance(0.7) {
        v.push(Beat::of(TAG, r.below(4) as u8, r.range(4.2, 5.4)));
    }
    cared(v)
}
fn cared(v: Vec<Beat>) -> Vec<Beat> {
    v.into_iter().map(|b| Beat { arg: b.arg | CARES, ..b }).collect()
}
/// Nothing goes in. There has to be somebody there, to hear it.
fn listen(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !l.soul || !matches!(l.sort, Sort::Body | Sort::Head) {
        return vec![];
    }
    let mut v = vec![Beat::of(TAKE, 4 + r.below(4) as u8, r.range(3.0, 4.0)), Beat::of(NEAR, r.below(4) as u8, r.range(4.0, 5.4))];
    let word = r.below(5) as u8;
    for i in 0..2 + r.below(2) {
        v.push(Beat::of(WORD, if r.chance(0.7) { word } else { r.below(5) as u8 }, r.range(2.6, 3.8)));
        v.push(Beat::of(WAIT, r.below(4) as u8, r.range(1.8, 3.6)));
        if i == 0 && r.chance(0.6) {
            v.push(Beat::of(EYE, r.below(3) as u8 | TALKS, r.range(2.8, 4.0)));
        }
    }
    // (it has to know what it had, for as long as it takes to let go of it)
    let had = if !body(l) { 4 } else if l.shoulder[0] > 9.0 { 8 } else { 0 };
    v.push(Beat::of(BACK, r.below(4) as u8 | had, r.range(3.6, 4.6)).does(Does::Gives(0, 1)).at(0.80));
    cared(v)
}
/// What it has, or had just now, or nothing in particular.
fn load(c: &Cue) -> Cargo {
    let b = Cargo::somebody();
    c.load.unwrap_or(match c.beat.arg & 12 {
        4 if c.is(BACK) => Cargo::only_head(),
        8 if c.is(BACK) => Cargo { half: Vec3::new(16.0, 42.0, 11.0), shoulder: [12.0, 6.0], hip: [5.0, 32.0], arm: 34.0, leg: 40.0, ..b },
        _ => Cargo { has: 0, soul: false, awake: false, ..b },
    })
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        EYE | NEAR | KNOW => Touch::Looked,
        LAY => Touch::Carried,
        FOLD => Touch::Held,
        DRAW => Touch::Carried,
        STAY | WAIT | OPEN => Touch::Waits,
        SHUT | PASS | KNOCK => Touch::Pressed,
        // (there is somebody in there already)
        BROOD => Touch::Joined,
        SINK => Touch::Burnt,
        WORD => Touch::Read,
        BACK => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- where they are

/// Whoever it has: the hips of somebody, the end of the neck of a head, the middle of anything else. How far they lean back, which way they are turned, how far
/// they are folded up; and how far the feet are over the hips, in front of them, and to one side.
#[derive(Clone, Copy)]
struct Lie {
    at: Vec3,
    back: f32,
    yaw: f32,
    roll: f32,
    curl: f32,
    feet: [f32; 3],
}
impl Lie {
    fn to(self, o: Lie, k: f32) -> Lie {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Lie { at: self.at.lerp(o.at, k), back: f(self.back, o.back), yaw: f(self.yaw, o.yaw), roll: f(self.roll, o.roll), curl: f(self.curl, o.curl), feet: [0, 1, 2].map(|i| f(self.feet[i], o.feet[i])) }
    }
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw.to_radians()) * Quat::from_rotation_x(self.back.to_radians()) * Quat::from_rotation_z(self.roll.to_radians())
    }
}
/// As it was given to it: on their knees, with their back to it, as deep as they have to be. A head is only a head, and is held out.
fn given(l: &Cargo) -> Lie {
    let at = if body(l) { GIVEN - Vec3::Y * l.hip[1] } else { GIVEN };
    Lie { at, back: 0.0, yaw: 0.0, roll: 0.0, curl: 0.22, feet: [4.5 - at.y, -0.24 * l.leg, 0.0] }
}
/// On the tongue.
fn laid(l: &Cargo) -> Lie {
    let high = match l.sort { Sort::Head => 0.5, Sort::Limb => l.half.x, _ => l.half.y };
    let roll = if l.sort == Sort::Limb { 90.0 } else { 0.0 };
    if body(l) { Lie { at: Vec3::new(0.0, 17.5, -50.0), back: 46.0, yaw: 0.0, roll, curl: 0.05, feet: [-0.6, 0.95 * l.leg, 3.6] } } else { Lie { at: Vec3::new(0.0, 31.0 + high, -50.0), back: if l.sort == Sort::Head { 14.0 } else { 0.0 }, roll, ..given(l) } }
}
/// Behind the teeth.
fn inside(l: &Cargo) -> Lie {
    let o = laid(l);
    if body(l) { Lie { at: Vec3::new(0.0, 32.0, 9.0), back: 38.0, curl: 0.7, feet: [2.4, 0.40 * l.leg, 0.30 * l.leg], ..o } } else { Lie { at: Vec3::new(0.0, o.at.y + 2.0, 8.0), ..o } }
}
/// And behind the skin, where there is no up or down worth speaking of.
fn kept(c: &Cue, l: &Cargo) -> Lie {
    let drift = Vec3::new(1.6 * c.sway(0.11, 0.1), 2.4 * c.sway(0.071, 0.0), 1.5 * c.sway(0.05, 0.4));
    let low = if body(l) { 0.5 * (l.head[0] - l.hip[1]) - 1.0 } else { -4.0 };
    Lie { at: CROP + Vec3::new(0.0, low, 14.0) + drift, back: 16.0 + 5.0 * c.sway(0.06, 0.3), yaw: 14.0 * c.sway(0.043, 0.2), roll: 8.0 * c.sway(0.052, 0.7), curl: 1.0, feet: [-0.10 * l.leg, 0.28 * l.leg, 0.16 * l.leg] }
}
/// Where they are at that moment. Nothing, when there is no more of them.
fn whom(c: &Cue, l: &Cargo) -> Option<Lie> {
    let limb = l.sort == Sort::Limb;
    let flat = Lie { roll: laid(l).roll, ..given(l) };
    Some(match c.beat.what {
        TAKE if limb => given(l).to(flat, c.from(0.35, 0.95)),
        TAKE | OPEN => flat,
        EYE => near(c, l),
        LAY if body(l) => {
            // up, from under the arms; the feet go forward; and down and back
            let up = Lie { at: Vec3::new(0.0, (40.0 - l.hip[1]).max(26.0), -58.0), back: 6.0, curl: 0.1, ..flat };
            let a = flat.to(up, c.from(0.04, 0.34)).to(laid(l), c.from(0.52, 0.94));
            let k = c.from(0.22, 0.66);
            Lie { feet: flat.to(laid(l), k).feet, ..a }
        }
        LAY => flat.to(laid(l), c.from(0.30, 0.90)),
        FOLD | KNOW => laid(l),
        DRAW => drawn(l, match c.beat.arg & 3 { 1 => 0.55 * c.from(0.0, 1.0), 2 => 0.55 + 0.45 * c.from(0.0, 1.0), _ => c.from(0.0, 1.0) }),
        STAY => drawn(l, 0.55),
        SHUT => drawn(l, 1.0),
        PASS => {
            let k = c.from(0.05, 0.95);
            let a = inside(l).to(kept(c, l), k);
            Lie { at: a.at + Vec3::Z * 9.0 * hump(k), ..a }
        }
        BROOD | KNOCK => kept(c, l),
        SINK if !c.done() => {
            let k = kept(c, l);
            Lie { at: k.at - Vec3::Y * 92.0 * slam(c.k / c.beat.when).max(0.12 * c.from(0.0, c.beat.when)), roll: k.roll + 24.0 * c.from(0.1, 0.9), ..k }
        }
        SINK | SIGH | TAG => return None,
        NEAR | WORD | WAIT | BACK => near(c, l),
        _ => given(l),
    })
}
/// From the tongue to behind the teeth: up over the lip of it first.
fn drawn(l: &Cargo, k: f32) -> Lie {
    let a = laid(l).to(inside(l), k);
    let up = ease((k / 0.5).min(1.0));
    let (lo, hi) = (laid(l).at.y, inside(l).at.y + 1.5 * hump(k));
    Lie { at: Vec3::new(a.at.x, lo + (hi - lo) * up, a.at.z), back: a.back + 6.0 * hump(k), ..a }
}
/// When it only has something to say to them they stay where they are; and a head is lifted, and turned round, so that it can see who it is.
fn near(c: &Cue, l: &Cargo) -> Lie {
    let k = match c.beat.what { NEAR => c.from(0.1, 0.8), WORD | WAIT => 1.0, EYE if c.beat.arg & TALKS > 0 => 1.0, BACK => 1.0 - c.from(0.12, 0.72), _ => 0.0 };
    let a = given(l);
    if body(l) { Lie { roll: laid(l).roll, ..a } } else { Lie { at: a.at + Vec3::new(0.0, 4.0 * k, -3.0 * k), yaw: 168.0 * k, back: -6.0 * k, roll: laid(l).roll, ..a } }
}
/// The end of the neck, or the middle, and how it is turned.
fn seated(l: &Cargo, a: &Lie) -> (Vec3, Quat) {
    let q = a.turn();
    (if body(l) { a.at + q * Vec3::Y * l.hip[1] } else { a.at }, q)
}

/// How far what it is doing with their hands has got.
fn folded(c: &Cue) -> f32 {
    match c.beat.what { FOLD => c.from(0.22, 0.74), _ => (c.beat.arg & FOLDED > 0 && matches!(c.beat.what, KNOW | DRAW | STAY | SHUT | PASS | BROOD | KNOCK | SINK)) as u8 as f32 }
}
/// Where a wrist of theirs is, said from the end of the neck: hanging, and laid on the chest, the one over the other.
fn wrist(l: &Cargo, i: usize, k: f32) -> Vec3 {
    let s = Seat::LIMBS[i];
    let hang = l.socket(s) + Vec3::new(s.side() * 0.16, -1.0, -0.12).normalize() * l.arm * 0.95;
    let on = Vec3::new(-s.side() * 0.9, -l.shoulder[1] - 0.36 * l.arm - 1.2 * i as f32, -l.half.z.min(12.0) * 0.86 - 2.4 - 0.9 * i as f32);
    hang.lerp(on, k) + Vec3::NEG_Z * 5.0 * hump(k)
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|_| hand == 0)?;
    let a = whom(c, &l)?;
    let (at, q) = seated(&l, &a);
    let here = place(at, q);
    let mut h = Held { curl: a.curl, laid: ((a.back - 10.0) / 36.0).clamp(0.0, 1.0) * 0.6, ..Held::default() };
    if body(&l) {
        let back = here.inverse();
        for (i, s) in Seat::LIMBS.into_iter().enumerate().filter(|(_, s)| l.has(*s)) {
            if s.leg() {
                // (they never hang: they are knelt on, or they lie on something, or they are drawn up)
                let p = a.at + Quat::from_rotation_y(a.yaw.to_radians()) * Vec3::new(s.side() * (l.hip[0] + 0.7) * (1.0 - 0.10 * a.feet[2].min(5.0)) + a.feet[2], a.feet[0], -a.feet[1]);
                h.at[i] = Some(back.transform_point3(p));
            } else if folded(c) > 0.0 {
                h.at[i] = Some(wrist(&l, i, folded(c)));
            }
        }
        // whoever is in there has not much to do any more
        h.slack = match c.beat.what { SINK => c.from(0.0, 0.6), BROOD => 0.45, _ => 0.0 };
    }
    Some(Grip { at: here, held: h })
}

// ---------------------------------------------------------------------------------------- how it stands

/// What it says. When, and how loud: there are five, and whoever has sat there long enough says that they know one of them.
const WORDS: [&[[f32; 2]]; 5] = [&[[0.18, 1.0], [0.46, 0.6], [0.70, 0.9]], &[[0.22, 0.7], [0.58, 1.0]], &[[0.12, 0.6], [0.32, 1.0], [0.52, 0.5], [0.78, 0.8]], &[[0.30, 1.0], [0.44, 0.7], [0.74, 0.35]], &[[0.16, 0.8], [0.40, 0.8], [0.66, 1.0]]];
fn says(c: &Cue) -> f32 {
    let at = |v: &[[f32; 2]], k: f32| v.iter().map(|[t, l]| l * hump((k - t) / 0.17 + 0.5)).fold(0.0, f32::max);
    match c.beat.what { WORD => at(WORDS[(c.beat.arg & 7).min(4) as usize], c.k), KNOW => 0.8 * at(WORDS[0], (c.k - 0.45) * 2.4), _ => 0.0 }
}
/// In quickly, out slowly, and then nothing for a while: four times a minute, if nobody disturbs it.
fn breath(c: &Cue) -> f32 {
    let k = (c.t * 0.067 + 0.2).fract();
    if k < 0.28 { ease(k / 0.28) } else if k < 0.80 { 1.0 - ease((k - 0.28) / 0.52) } else { 0.0 }
}
/// How far it is open.
fn gape(c: &Cue) -> f32 {
    match c.beat.what {
        OPEN => 0.03 + 0.20 * c.from(0.08, 0.34) + 0.77 * c.from(0.46, 0.98),
        LAY | FOLD | DRAW => 1.0 - 0.03 * breath(c),
        KNOW => 1.0 - 0.14 * says(c),
        STAY => 1.0 - 0.42 * c.over(0.04, 0.34, 0.78, 1.0),
        SHUT => 1.0 - 0.86 * c.from(0.04, 0.52) - 0.14 * c.from(0.66, 0.90),
        NEAR => 0.03 + 0.13 * c.from(0.4, 1.0),
        WORD => 0.16 + 0.20 * says(c),
        WAIT => 0.16 + 0.02 * breath(c),
        EYE if c.beat.arg & TALKS > 0 => 0.16,
        EYE if c.beat.arg & GAPES > 0 => 1.0 - 0.03 * breath(c),
        BACK => 0.16 - 0.13 * c.from(0.05, 0.4),
        SIGH => 0.03 + 0.12 * c.over(0.12, 0.34, 0.5, 0.9),
        _ => 0.03 * breath(c),
    }
}
/// How much light there is behind the skin. It has always eaten something.
fn light(c: &Cue) -> f32 {
    let low = 0.12 + 0.22 * c.full;
    let beat = 0.94 + 0.06 * c.sway(0.8, 0.0);
    match c.beat.what { PASS => low + (1.0 - low) * c.from(0.55, 1.0), BROOD | KNOCK => beat, SINK => 1.0 + (low - 1.0) * c.from(0.45, 1.0), _ => low * beat }
}

/// A hand of its own: where the middle of the palm is, how it is turned, and how far the fingers are bent.
#[derive(Clone, Copy)]
struct Palm {
    at: Vec3,
    turn: Quat,
    bent: f32,
}
impl Palm {
    /// Which way the fingers go, and which way the palm looks.
    fn of(at: Vec3, f: Vec3, p: Vec3, bent: f32) -> Palm {
        Palm { at, turn: both(Vec3::Y, Vec3::Z, f, p), bent }
    }
    fn to(self, o: Palm, k: f32) -> Palm {
        Palm { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), bent: self.bent + (o.bent - self.bent) * k }
    }
    /// The same by a way that goes round through the open: so far to the front in the middle of it.
    fn by(self, o: Palm, k: f32, out: f32) -> Palm {
        let a = self.to(o, k);
        Palm { at: a.at + Vec3::NEG_Z * out * hump(k), ..a }
    }
}
/// Held out, and nothing in it.
fn out(c: &Cue, q: f32) -> Palm {
    let b = breath(c);
    Palm::of(Vec3::new(q * (11.5 + 0.8 * c.sway(0.05, q * 0.2)), 34.0 + 1.6 * b + 0.8 * c.sway(0.09, q * 0.3), -50.0), Vec3::new(-q * 0.32, 0.10, -1.0), Vec3::new(-q * 0.34, 1.0, 0.12), 20.0 + 7.0 * c.sway(0.075, 0.3 + q * 0.13))
}
/// Hanging beside the mouth, when it has something else to do.
fn beside(c: &Cue, q: f32) -> Palm {
    Palm::of(Vec3::new(q * 35.0, 40.0 + 1.4 * c.sway(0.08, q * 0.2), -48.0), Vec3::new(-q * 0.42, -0.62, -0.5), Vec3::new(-q * 0.7, 0.1, 0.7), 34.0)
}
/// Laid over the mouth, the one on the other.
fn over(c: &Cue, q: f32) -> Palm {
    let first = q < 0.0;
    Palm::of(Vec3::new(q * 7.5, if first { 46.0 } else { 51.0 } + 0.5 * c.sway(0.1, q), if first { -42.6 } else { -46.0 }), Vec3::new(-q * 0.93, 0.34, 0.08), Vec3::new(0.0, 0.05, 1.0), 12.0)
}
/// On the skin.
fn upon(c: &Cue, y: f32) -> Palm {
    Palm::of(Vec3::new(CROP.x - 1.0 + 3.0 * c.sway(0.09, 0.0), y, -19.6 - 1.0 * breath(c)), Vec3::new(-0.30, 0.95, 0.0), Vec3::new(0.0, 0.0, 1.0), 7.0)
}
/// On whoever it has: on the shoulders of somebody, as one stands behind a friend; on both cheeks of a head; under everything else.
fn clasp(l: &Cargo, a: &Lie, q: f32) -> Palm {
    let (at, turn) = seated(l, a);
    let yaw = Quat::from_rotation_y(a.yaw.to_radians());
    match l.sort {
        Sort::Body => Palm::of(at + turn * Vec3::new(q * (l.shoulder[0] + 1.6), 1.6 - l.shoulder[1], 5.6 + 0.3 * l.half.z), turn * Vec3::new(q * 0.05, -0.10, -1.0), turn * Vec3::new(-q * 0.62, -0.78, 0.0), 21.0),
        Sort::Head => Palm::of(at + turn * Vec3::new(q * (l.half.x + 0.2), 1.4, 0.8), turn * Vec3::new(-q * 0.06, 0.92, 0.10), turn * Vec3::new(-q, 0.30, -0.05), 15.0),
        Sort::Limb => {
            let k = a.roll / 90.0;
            Palm::of(at + turn * Vec3::new(0.0, -q * l.half.y * 0.52, 0.0) + Vec3::new(q * 2.4 * (1.0 - k), -(l.half.x + 1.6) * k, 0.8), Vec3::new(-q * 0.1, 0.0, -1.0), Vec3::new(-q * (1.0 - k), k, 0.0), 40.0)
        }
        _ => Palm::of(at + yaw * Vec3::new(q * (l.half.x * 0.5).max(5.0), -l.half.y - 1.6, 0.6), yaw * Vec3::new(-q * 0.08, 0.0, -1.0), Vec3::Y, 16.0),
    }
}
/// To lift somebody: by the upper arms, from outside.
fn lift(l: &Cargo, a: &Lie, q: f32) -> Palm {
    if !body(l) {
        return clasp(l, a, q);
    }
    let (at, turn) = seated(l, a);
    Palm::of(at + turn * Vec3::new(q * (l.shoulder[0] + 3.0), -l.shoulder[1] - 4.6, 1.6), turn * Vec3::new(-q * 0.14, 0.86, -0.5), turn * Vec3::new(-q, 0.0, -0.08), 18.0)
}
/// At their cheek; and so far down it.
fn cheek(l: &Cargo, a: &Lie, q: f32, down: f32) -> Palm {
    let (at, turn) = seated(l, a);
    let [h, w] = l.head;
    // (the fingers go up past the ears, and the thumb is all there is of it in front)
    Palm::of(at + turn * Vec3::new(q * (w * 0.5 + 1.9), h * 0.30 - down, -0.8), turn * Vec3::new(-q * 0.10, 1.0, 0.30), turn * Vec3::new(-q, 0.0, -0.10), 12.0)
}
/// Where the hand on that side is.
fn palm(c: &Cue, l: &Cargo, i: usize) -> Palm {
    let q = LR[i];
    let right = i == 1;
    let (known, cares) = (c.beat.arg & KNOWN > 0, c.beat.arg & CARES > 0);
    // what is only a thing is taken in, and that is all; the hands are out again before it is down
    if !cares && matches!(c.beat.what, SHUT | PASS | BROOD | SINK | SIGH) {
        return if c.is(SHUT) { beside(c, q).by(out(c, q), c.from(0.34, 0.96), 5.0) } else { out(c, q) };
    }
    let has = whom(c, l).map(|a| (clasp(l, &a, q), a));
    let Some((held, a)) = has else {
        // ---- there is nobody any more
        return match c.beat.what {
            SINK => if right { upon(c, 40.0) } else { over(c, q) },
            SIGH => if right { upon(c, 40.0).by(out(c, q), c.from(0.30, 0.95), 16.0) } else { over(c, q).by(out(c, q), c.from(0.22, 0.80), 8.0) },
            TAG if !right => {
                // between the teeth at that corner, and out with it; it is held up, for whoever wants to know; and over the bucket
                let lip = Palm::of(Vec3::new(-23.0, 47.0, -37.0), Vec3::new(0.55, 0.1, 0.8), Vec3::new(0.6, -0.3, -0.5), 30.0);
                let look = Palm::of(Vec3::new(-19.0, 60.0, -50.0), Vec3::new(0.12, 0.95, -0.20), Vec3::new(0.22, 0.12, -1.0), 30.0);
                let pail = Palm::of(BUCKET + Vec3::new(5.0, 19.0, 0.0), Vec3::new(-0.75, -0.55, 0.0), Vec3::new(-0.3, -1.0, 0.0), 40.0);
                let a = out(c, q).to(lip, c.from(0.0, 0.18)).by(look, c.from(0.26, 0.40), 4.0).by(pail, c.from(0.56, 0.70), 5.0).by(out(c, q), c.from(0.82, 1.0), 6.0);
                Palm { bent: a.bent - 26.0 * c.over(0.74, 0.78, 0.86, 0.96), ..a }
            }
            _ => out(c, q),
        };
    };
    let face = |down: f32| cheek(l, &a, q, down);
    match c.beat.what {
        TAKE => out(c, q).to(held, c.from(0.03, if body(l) { 0.42 } else { 0.20 })),
        EYE => {
            // down the cheek with one of them, or with the other, or with both; or it only looks
            let mine = match c.beat.arg & 3 { 0 => right, 1 => !right, 2 => true, _ => false };
            let k = c.over(0.12, 0.36, 0.78, 0.96);
            if mine && l.sort != Sort::Limb { held.to(face(4.2 * c.from(0.40, 0.74)), k) } else { held }
        }
        LAY => held.to(lift(l, &a, q), c.over(0.0, 0.10, 0.90, 1.0)),
        FOLD => {
            let (at, turn) = seated(l, &a);
            let w = at + turn * (wrist(l, i, folded(c)) + Vec3::new(q * 0.4, 1.0, -2.6));
            let lead = Palm::of(w, turn * Vec3::new(-q * 0.8, -0.35, -0.2), turn * Vec3::new(-q * 0.1, -0.2, 1.0), 30.0);
            held.to(lead, c.over(0.02, 0.22, 0.80, 0.98))
        }
        KNOW => held.to(face(1.2 * c.sway(0.3, 0.0)), c.over(0.14, 0.38, 0.84, 1.0)),
        DRAW | STAY => {
            // as far as the teeth; and if it knows them, one of them is not let go
            let k = match (c.beat.what, c.beat.arg & 3) { (STAY, _) => 0.55, (_, 1) => 0.55 * c.from(0.0, 1.0), (_, 2) => 0.55 + 0.45 * c.from(0.0, 1.0), _ => c.from(0.0, 1.0) };
            let off = ease(((k - 0.26) / 0.30).clamp(0.0, 1.0));
            if known && right {
                let (at, turn) = seated(l, &a);
                let w = at + turn * if body(l) { wrist(l, 1, 1.0) + Vec3::new(1.0, 1.0, -2.0) } else { Vec3::new(3.0, 1.0, -7.0) };
                let theirs = Palm::of(w, Vec3::new(-0.7, 0.1, 0.5), Vec3::new(-0.2, -0.7, 0.6), 38.0);
                held.to(theirs, ease((k / 0.3).min(1.0))).to(beside(c, q), ease(((k - 0.74) / 0.26).clamp(0.0, 1.0)))
            } else {
                held.by(beside(c, q), off, 7.0)
            }
        }
        SHUT => beside(c, q).by(over(c, q), c.from(if right { 0.46 } else { 0.34 }, 0.96), 5.0),
        PASS if right => over(c, q).by(upon(c, 53.0), c.from(0.12, 0.90), 12.0),
        BROOD | KNOCK if right => {
            let pat = if c.is(KNOCK) { (0..3).map(|n| hump((c.k - knock(c, n) - 0.07) / 0.10 + 0.5)).fold(0.0, f32::max) } else { 0.0 };
            let y = 53.0 + 6.0 * c.sway(0.17, 0.0) * if c.is(KNOCK) { 0.2 } else { 1.0 };
            let a = upon(c, y);
            Palm { at: a.at + Vec3::NEG_Z * 4.5 * pat, ..a }
        }
        SINK if right => upon(c, 53.0 - 13.0 * c.from(0.2, 0.88)),
        PASS | BROOD | KNOCK | SINK => over(c, q),
        BACK => held.to(out(c, q), c.from(0.82, 1.0)),
        OPEN | NEAR | WORD | WAIT => held,
        _ => out(c, q),
    }
}
/// When whoever is in there knocks: three times, and not quite evenly.
fn knock(c: &Cue, n: usize) -> f32 {
    [0.16, 0.40, 0.62][n] + 0.07 * c.die(20 + n as i64)
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = load(c);
    let b = breath(c);
    let a = c.load.and_then(|l| whom(c, &l));
    // ---- it breathes. The ribs go one after another, and the skin with them
    for i in 0..7u8 {
        j.turn(RIB + i, Vec3::X, 3.4 * b * (1.0 - 0.07 * i as f32) + 0.5 * c.sway(0.13, i as f32 * 0.17));
    }
    j.size(SKIN, Vec3::new(1.0, 1.0, 0.86 + 0.34 * b + 0.10 * c.sway(0.8, 0.1) * light(c)));
    // ---- the mouth
    let g = gape(c);
    let near = match c.beat.what { NEAR => c.from(0.05, 0.85), WORD | WAIT => 1.0, EYE if c.beat.arg & TALKS > 0 => 1.0, BACK => 1.0 - c.from(0.1, 0.7), OPEN => 0.25 * c.from(0.0, 0.4), EYE if c.beat.arg & GAPES > 0 => 0.25, LAY | FOLD | KNOW | DRAW | STAY => 0.25, SHUT => 0.25 * (1.0 - c.from(0.3, 1.0)), _ => 0.10 * b };
    j.slide(JAWS, Vec3::NEG_Z * (7.5 * near + 1.2 * says(c)));
    j.turn(LID[0], Vec3::X, 64.0 * g).turn(LID[1], Vec3::X, 32.0 * g);
    j.turn(LIP[0], Vec3::X, -52.0 * g).turn(LIP[1], Vec3::X, -16.0 * g);
    // (the bones go before the lids do, and shut after them)
    let comb = (g * 1.25).min(1.0);
    j.turn(LID[2], Vec3::X, 92.0 * comb).turn(COMB, Vec3::X, -80.0 * comb);
    // what goes down there is helped along
    let gulp = match c.beat.what { DRAW => c.k * 5.0 - 0.8, SHUT => c.k * 6.0 - 0.6, _ => -9.0 };
    for i in 0..4u8 {
        let k = (1.0 - (gulp - i as f32).abs()).max(0.0);
        j.size(RING + i, Vec3::new(1.0, 1.0, 1.0) * (1.0 - 0.10 * ease(k) + 0.02 * c.sway(0.4, i as f32 * 0.2) - 0.05 * says(c)));
    }
    for i in 0..5u8 {
        // they say it too; and whatever whoever is out there says, they say that after them, without a sound
        let after = 0.7 * c.voice.clamp(0.0, 1.0) * ((g - 0.1) * 3.0).clamp(0.0, 1.0);
        let k = says(c).max(after) * (0.7 + 0.3 * c.die(30 + i as i64)) + 0.05 * (1.0 + c.sway(0.3, i as f32 * 0.31));
        j.turn(FACE + i, Vec3::X, -16.0 * k).slide(FACE + i, Vec3::new(0.0, -1.7 * k, -0.4 * k));
    }
    lick(c, &l, a, j);

    // ---- behind the skin
    let lit = light(c);
    for i in 0..5u8 {
        j.size(SAC + i, Vec3::ONE * (0.34 + 0.72 * lit * (0.94 + 0.06 * c.sway(0.8, i as f32 * 0.09))));
    }
    if c.is(KNOCK) {
        let n = (0..3).min_by(|x, y| (c.k - knock(c, *x) - 0.03).abs().total_cmp(&(c.k - knock(c, *y) - 0.03).abs())).unwrap_or(0);
        let push = hump((c.k - knock(c, n)) / 0.13 + 0.5);
        // (in another place every time)
        let to = |n: usize| Vec3::new(9.0 * (c.die(40 + n as i64) - 0.5) - 3.0, 20.0 * (c.die(50 + n as i64) - 0.5) + 4.0, 0.0);
        let at = to(0).lerp(to(1), c.from(knock(c, 0) + 0.08, knock(c, 1) - 0.07)).lerp(to(2), c.from(knock(c, 1) + 0.08, knock(c, 2) - 0.07));
        j.slide(PALM, at * c.from(0.0, 0.08) + Vec3::NEG_Z * (17.0 * c.over(0.0, 0.1, 0.86, 1.0) + 8.6 * push));
        j.turn(PALM, Vec3::Z, 40.0 * (c.die(60 + n as i64) - 0.5) * push);
    }
    // the rest of them goes on, by the other side
    let lump = match c.beat.what { SINK => -2.0 + 6.0 * c.from(0.5, 1.0), SIGH => 4.0 + 9.0 * c.k, _ => -3.0 };
    for i in 0..10u8 {
        let k = (1.0 - ((lump - i as f32) / 1.7).abs()).max(0.0);
        j.size(GUT + i, Vec3::ONE * (1.0 + 0.36 * ease(k) + 0.04 * c.sway(0.21, -0.13 * i as f32)));
    }

    // ---- the arms
    for (i, q) in LR.into_iter().enumerate() {
        let h = palm(c, &l, i);
        let to = h.at - h.turn * Vec3::new(0.0, REACH, 1.4);
        // (the elbow goes out, and to the front of the ribs)
        j.reach(ARM[i], to, Vec3::new(q, -0.1 - 0.4 * ease(((h.at.y - 46.0) / 20.0).clamp(0.0, 1.0)), -0.35));
        j.face(ARM[i][2], h.turn, 1.0);
        for k in 0..4u8 {
            let id = FINGER + i as u8 * 8 + k * 2;
            // one after another, like weed
            let w = 5.0 * c.sway(0.12, 0.13 * k as f32 + 0.3 * i as f32);
            let axis = if k == 3 { Vec3::new(0.4, -q * 0.9, 0.0) } else { Vec3::X };
            let bent = if k == 3 { 0.7 } else { 1.0 };
            j.turn(id, axis, h.bent * bent + w).turn(id + 1, axis, h.bent * 0.9 * bent + w * 0.8);
        }
    }

    // ---- what it sees
    let who = a.map(|a| { let (at, q) = seated(&l, &a); if matches!(l.sort, Sort::Body | Sort::Head) { at + q * Vec3::new(0.0, l.head[0] * 0.5, -3.0) } else { at } });
    let skin = CROP + Vec3::new(0.0, 4.0, -12.0);
    for (i, (o, _)) in EYES.into_iter().enumerate() {
        let o = Vec3::from(o);
        let wander = Vec3::new(60.0 * c.sway(0.031, i as f32 * 0.23), 50.0 + 20.0 * c.sway(0.047, i as f32 * 0.4), -150.0);
        let you = c.eye.unwrap_or(wander);
        // (two of them never leave whoever is looking on)
        let onto = match c.beat.what {
            _ if i == 2 || i == 4 => you,
            IDLE | SIGH => you,
            // (it does not even look, after the first moment)
            TAKE if c.beat.arg & CARES == 0 => who.unwrap_or(you).lerp(you, c.from(0.4, 0.8)),
            _ if c.beat.arg & CARES == 0 => you,
            TAG => j.pivot(TAGGED).lerp(you, c.from(0.80, 0.95)),
            SHUT => who.unwrap_or(you).lerp(MOUTH + Vec3::NEG_Z * 60.0, c.k),
            PASS | BROOD | KNOCK | SINK => skin,
            _ => who.unwrap_or(you),
        };
        // it can roll them only so far
        let d = (onto - o).normalize_or(Vec3::NEG_Z);
        let d = Vec3::new(d.x, d.y, d.z.min(-0.42)).normalize();
        j.aim(BALL + i as u8, Vec3::NEG_Z, o + d * 40.0, 1.0);
        let far = c.eye.map_or(400.0, |e| (e - Vec3::new(0.0, 50.0, -30.0)).length());
        let open = match c.beat.what {
            // shut, unless there is somebody; and then not all of them at once
            IDLE => (0.18 + 0.85 * ease(((230.0 - 16.0 * i as f32 - far) / 90.0).clamp(0.0, 1.0))).min(0.8) * if c.eye.is_none() { ease(((c.t * 0.05 + i as f32 * 0.37).fract() * 4.0).min(1.0)) } else { 1.0 },
            KNOW => 0.75 + 0.35 * c.from(0.05, 0.3),
            TAKE | EYE | NEAR | WORD | WAIT => 0.92,
            BROOD | SINK if i < 2 => 0.34,
            KNOCK if i < 2 => 0.8,
            SHUT => 0.92 - 0.5 * c.k,
            _ => 0.74,
        };
        let open = open + 0.12 * c.voice.min(1.0);
        let wink = ((c.now * (0.13 + 0.02 * i as f32) + 0.37 * i as f32).fract() - 0.975).max(0.0) * 40.0;
        let open = open * (1.0 - hump(wink));
        let pitch = d.y.asin().to_degrees();
        j.turn(OVER + i as u8, Vec3::X, 66.0 * open + pitch * 0.4 * open).turn(UNDER + i as u8, Vec3::X, -46.0 * open + pitch * 0.4 * open);
    }

    // ---- what it gives back is nowhere, until it has it between its fingers; and then it falls
    let own = |j: &Joints| j.at(ARM[0][2]).transform_point3(Vec3::new(-WRIST.x, WRIST.y, WRIST.z) + Vec3::new(0.4, 14.6, 7.6));
    let rest = Vec3::new(BUCKET.x, BUCKET.y - 0.6, BUCKET.z);
    if c.is(TAG) {
        let from = own(j);
        let fall = slam((c.k - 0.76) / 0.055);
        let at = if c.k < 0.76 { from } else { from.lerp(rest + Vec3::Y * 2.0, fall).lerp(rest, c.from(0.84, 0.95)) };
        j.slide(TAGGED, at - rest).size(TAGGED, Vec3::ONE * (c.from(0.18, 0.24) * (1.0 - c.from(0.90, 0.97))).max(0.001));
        let h = palm(c, &l, 0).turn;
        j.face(TAGGED, both(Vec3::Y, Vec3::X, h * Vec3::Z, h * Vec3::NEG_X).slerp(Quat::IDENTITY, fall), 1.0);
    } else {
        j.size(TAGGED, Vec3::ONE * 0.001);
    }
    // ---- and what hangs there
    j.turn(NEEDLE, Vec3::Z, 96.0 - 150.0 * (0.18 + 0.52 * light(c) + 0.10 * b + 0.16 * (gulp > -1.0) as u8 as f32 * hump(c.k)) + 1.6 * c.sway(2.3, 0.0));
    j.turn(PAIL, Vec3::X, 1.2 * c.sway(0.31, 0.0) + if c.is(TAG) { 7.0 * (c.since() * 6.0).sin() * c.over(0.78, 0.80, 0.86, 1.0) } else { 0.0 });
    j.turn(PAIL, Vec3::Z, 1.6 * c.sway(0.23, 0.4));
}

/// The tongue: how far out, and in what shape, for whoever is to lie on it. It goes down over the lip to wherever they sit, and is flat under their legs.
fn lick(c: &Cue, l: &Cargo, a: Option<Lie>, j: &mut Joints) {
    let Some(a) = a else { return };
    let o = match c.beat.what { OPEN => 0.06 * c.from(0.7, 1.0), LAY => 0.06 + 0.94 * c.from(0.24, 0.62), FOLD | KNOW | DRAW | STAY => 1.0, SHUT => 1.0, _ => return };
    let lies = if matches!(c.beat.what, OPEN | LAY) { laid(l) } else { a };
    let under = match l.sort { Sort::Body => 4.4, Sort::Head => 1.4, Sort::Limb => l.half.x + 1.0, _ => l.half.y + 1.0 };
    // where the hinge of the fifth plate has to be
    let to = [8.0 - (lies.at.z + 4.5), 29.0 - (lies.at.y - under)];
    let (mut e, mut dip) = (0.0f32, 0.0f32);
    for _ in 0..5 {
        e = (to[0] / (33.0 + 25.0 * dip.cos())).clamp(0.0, 1.12);
        dip = (to[1] / (25.0 * e.max(0.3))).clamp(-0.7, 0.86).asin();
    }
    let e = e * o;
    j.slide(TONGUE, Vec3::NEG_Z * 8.0 * e);
    for i in 1..6u8 {
        j.slide(TONGUE + i, Vec3::NEG_Z * 12.5 * e);
    }
    let dip = dip.to_degrees();
    // (the end of it looks up a little, and feels about before there is anybody on it)
    let feel = 6.0 * c.sway(0.7, 0.0) * if c.is(LAY) { 1.0 - c.from(0.5, 0.7) } else { 0.0 };
    j.turn(TONGUE + 2, Vec3::X, -dip).turn(TONGUE + 4, Vec3::X, dip).turn(TONGUE + 5, Vec3::X, 7.0 * e + feel);
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let (lit, g) = (light(c), gape(c));
    out.push(Fx { what: Stuff::Glow, at: CROP + Vec3::new(0.0, 4.0, -13.0), way: Vec3::X * (70.0 + 60.0 * lit), much: 0.15 + 0.85 * lit, hue: 0xFF8A3A });
    if g > 0.06 {
        out.push(Fx { what: Stuff::Glow, at: MOUTH + Vec3::new(0.0, 2.0, 8.0), way: Vec3::X * 90.0, much: 0.75 * g.min(1.0) * (0.9 + 0.1 * c.sway(0.8, 0.0)) + 0.5 * says(c), hue: 0xFFA050 });
    }
    // what it breathes out goes along the floor
    let k = (c.t * 0.067 + 0.2).fract();
    let blow = hump(((k - 0.28) / 0.40).clamp(0.0, 1.0));
    if blow > 0.04 && !matches!(c.beat.what, KNOW | WAIT) {
        for q in LR {
            out.push(Fx { what: Stuff::Steam, at: Vec3::new(q * 33.0, 44.0, -20.0), way: Vec3::new(q * 10.0, -10.0, -26.0), much: 0.22 * blow, hue: 0xB8B0A8 });
        }
    }
    match c.beat.what {
        OPEN => out.push(Fx { what: Stuff::Steam, at: MOUTH + Vec3::NEG_Z * 14.0, way: Vec3::new(0.0, 6.0, -44.0), much: 0.8 * c.over(0.40, 0.6, 0.8, 1.0), hue: 0xC0B0A0 }),
        SIGH => out.push(Fx { what: Stuff::Steam, at: MOUTH + Vec3::new(0.0, -4.0, -22.0), way: Vec3::new(0.0, -16.0, -52.0), much: 1.1 * c.over(0.14, 0.34, 0.5, 0.86), hue: 0xB8A898 }),
        WORD => out.push(Fx { what: Stuff::Steam, at: j.pivot(JAWS) + Vec3::NEG_Z * 28.0, way: Vec3::new(0.0, 2.0, -14.0), much: 0.4 * says(c), hue: 0xC8B8A8 }),
        // bits of light come off whoever is in there, and go up
        BROOD | KNOCK | SINK => out.push(Fx { what: Stuff::Embers, at: CROP + Vec3::new(0.0, -16.0, 10.0), way: Vec3::new(0.0, 34.0, 0.0), much: if c.is(SINK) { 0.10 + 0.4 * c.over(0.1, 0.4, 0.8, 1.0) } else { 0.08 }, hue: 0xFFB060 }),
        _ => {}
    }
    if g > 0.5 {
        for (i, x) in [-14.0f32, 9.0].into_iter().enumerate() {
            out.push(Fx { what: Stuff::Drip, at: lens(x / WIDE, 60.0 - 6.0 * i as f32, 26.0), way: Vec3::NEG_Y * 40.0, much: 0.22, hue: 0x2A1814 });
        }
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.04, "vertebra", 0.4), Heard(0.34, "cloth", 0.3), Heard(0.60, "breath", 0.3)],
        EYE => &[Heard(0.08, "iris", 0.25), Heard(0.44, "cloth", 0.2)],
        OPEN => &[Heard(0.02, "bone_fan", 0.7), Heard(0.30, "old_breath", 0.8), Heard(0.52, "wet_pull", 0.5), Heard(0.64, "groan", 0.35)],
        LAY => &[Heard(0.22, "tongue", 0.6), Heard(0.56, "cloth", 0.4), Heard(0.90, "vertebra", 0.3)],
        FOLD => &[Heard(0.26, "cloth", 0.3), Heard(0.72, "cloth", 0.2)],
        KNOW => &[Heard(0.04, "old_breath", 0.5), Heard(0.16, "iris", 0.4), Heard(0.48, "old_word", 0.6)],
        DRAW => &[Heard(0.04, "tongue", 0.7), Heard(0.56, "wet_pull", 0.4)],
        STAY => &[Heard(0.10, "vertebra", 0.4), Heard(0.46, "pulse", 0.4), Heard(0.86, "vertebra", 0.3)],
        SHUT => &[Heard(0.10, "wet_pull", 0.5), Heard(0.66, "bone_fan", 0.8), Heard(0.90, "thud", 0.6)],
        PASS => &[Heard(0.10, "wet_pull", 0.8), Heard(0.44, "tongue", 0.4), Heard(0.80, "bubbles", 0.4)],
        BROOD => &[Heard(0.08, "pulse", 0.6), Heard(0.34, "pulse", 0.6), Heard(0.60, "pulse", 0.6), Heard(0.86, "pulse", 0.6)],
        KNOCK => &[Heard(0.20, "thud", 0.6), Heard(0.28, "cloth", 0.4), Heard(0.44, "thud", 0.6), Heard(0.52, "cloth", 0.4), Heard(0.66, "thud", 0.5), Heard(0.74, "cloth", 0.4)],
        SINK => &[Heard(0.10, "bubbles", 0.5), Heard(0.44, "wet_pull", 0.5), Heard(0.80, "bubbles", 0.4)],
        SIGH => &[Heard(0.06, "tongue", 0.3), Heard(0.16, "old_breath", 1.0), Heard(0.30, "steam", 0.3)],
        TAG => &[Heard(0.20, "vertebra", 0.3), Heard(0.80, "coin", 0.5)],
        NEAR => &[Heard(0.05, "vertebra", 0.5), Heard(0.24, "tongue", 0.4), Heard(0.52, "old_breath", 0.5)],
        WORD => &[Heard(0.06, "old_word", 0.9)],
        WAIT => &[Heard(0.20, "pulse", 0.4), Heard(0.60, "pulse", 0.4)],
        BACK => &[Heard(0.08, "vertebra", 0.4), Heard(0.84, "cloth", 0.3)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::SUMP,
    draw: frame,
    calls: "the old one",
    says: "It was here before the building. It holds out its hands, and takes whatever is put into them.",
    ways: &[
        Way { calls: "feed it", says: "It will take them out of your hands. What comes of it goes up the pipes like anything else.", plan: feed },
        Way { calls: "listen", says: "Nothing goes in. It comes a little nearer to them, and says something. They are given back.", plan: listen },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("engine_breath", 0.4)),
    places: 0,
    ports: &[Port { at: [0.0, 40.0, -54.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 40.0, -54.0], way: [0.0, 0.0, -1.0] }],
    solid: &[[-100.0, 0.0, -16.0, 100.0, 170.0, 48.0], [-100.0, 0.0, -36.0, -43.0, 112.0, -16.0], [43.0, 0.0, -36.0, 100.0, 112.0, -16.0], [-38.0, 20.0, -40.0, 38.0, 82.0, -16.0], [58.0, 0.0, -46.0, 74.0, 30.0, -30.0], [90.0, 0.0, -48.0, 100.0, 44.0, -16.0]],
}];
