//! The uniform the works sends its nandroids out in, and anybody else may put on: a gown with puffed sleeves and
//! turned-back cuffs, a pinafore over it with ruffles on its straps and a bow behind, a skirt cut like a bell with lace
//! under the hem of it, a headpiece in five lobes and a pair of shoes with a heel.
//!
//! It is cut to whoever is in it, like everything else in the wardrobe (`wardrobe`, `build::wear`): the only thing about
//! it that is particular is how many pieces there are.

use super::build::{band, side_of, Ctx};
use super::drape::{row, Drape};
use super::mesh::*;
use super::paint::{Layer, Sw};
use super::shape::Shape;
use super::skeleton::B;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

const GILT: [u8; 4] = [255, 206, 96, 255];
fn grey(v: u8) -> [u8; 4] {
    [v, v, v, 255]
}

/// Everything there is to the gown but the gown.
pub(crate) fn pinafore(b: &mut Builder, cx: &Ctx, l: Layer, t: f32, gone: &dyn Fn(B) -> bool) {
    let s = cx.s;
    let k = s.s;
    let (white, dark) = (Sw::Second.uv(l), Sw::SecondDark.uv(l));
    for side in [1.0f32, -1.0] {
        let [_, up, fore, ..] = B::arm(side);
        if !gone(up) {
            puff(b, cx, l, side);
        }
        if !gone(fore) {
            cuff(b, cx, l, t, side);
        }
    }
    // the front of it: straps, ruffles, a collar in two points and two buttons under it
    let front = |r: f32, x: f32, out: f32| {
        let q = s.torso(r);
        // (the chest turns away toward the arms)
        let turn = ((x.abs() * k / q.hw) - 0.45).max(0.0).powi(2) * 1.6;
        Vec3::new(x * k, q.y, -(q.hf + t) * (1.0 - turn) - out * k)
    };
    let chest = |_: Vec3| W::one(B::Chest);
    for side in [1.0f32, -1.0] {
        ribbon(b, cx, false, &[(0.1, 3.55 * side), (2.0, 3.65 * side), (4.4, 3.75 * side)], 0.62, t + 0.14 * k, white, 246);
        for (i, r) in [0.95f32, 2.55, 4.15].into_iter().enumerate() {
            let c = front(r, side * (3.72 + 0.10 * i as f32), 0.42);
            let q = Quat::from_rotation_y(side * 0.42) * Quat::from_rotation_z(side * (0.34 - 0.06 * i as f32));
            b.slab(c, Vec3::new(1.72, 0.86, 0.62) * k, q, Vec2::new(0.94, 0.9), white, grey(252), &chest);
            b.slab(c + q * Vec3::new(side * 0.98, 0.16, 0.05) * k, Vec3::new(0.36, 0.46, 0.44) * k, q, Vec2::ONE, white, grey(230), &chest);
        }
        // a wing of the collar
        let (a, o) = (front(0.0, side * 0.14, 0.30), front(0.0, side * 1.95, 0.05));
        let (a, o) = (a + Vec3::Y * 0.62 * k, o + Vec3::new(0.0, 0.40, 0.25) * k);
        let tip = front(2.1, side * 1.16, 0.42);
        let inn = front(0.75, side * 0.10, 0.36);
        sheet(b, [a, o, tip, inn], 0.20 * k, side, white, 255, &chest);
    }
    for r in [0.95f32, 2.0] {
        b.slab(front(r, 0.0, 0.16), Vec3::new(0.50, 0.50, 0.28) * k, Quat::IDENTITY, Vec2::ONE, Sw::Black.uv(l), WHITE, &chest);
    }
    // the band the whole of it is tied with
    band(b, cx, 10.6, 12.4, t + 0.24 * k, white);
    // behind: two straps that come together, a bow, and its ends lying on the skirt
    for side in [1.0f32, -1.0] {
        ribbon(b, cx, true, &[(0.9, 2.45 * side), (4.0, 2.05 * side), (7.5, 1.45 * side), (10.8, 0.95 * side)], 0.52, t + 0.16 * k, white, 214);
    }
    let q = s.torso(11.4);
    let c = Vec3::new(0.0, q.y, q.hb + t + 0.55 * k);
    let w = |p: Vec3| cx.w_torso(p);
    for side in [1.0f32, -1.0] {
        // a loop: narrow at the knot, wide where it is folded over, and cut on the slant
        let at = |x: f32, y: f32, z: f32| c + Vec3::new(side * x, y, z) * k;
        let (p, r) = ([at(0.45, 0.72, 0.18), at(3.95, 2.05, -0.05), at(3.60, -1.85, -0.10), at(0.45, -0.72, 0.10)], side);
        sheet(b, p, 0.62 * k, r, white, 255, &w);
        sheet(b, [at(0.5, 0.40, 0.36), at(3.0, 0.85, 0.30), at(2.8, -0.55, 0.26), at(0.5, -0.34, 0.32)], 0.14 * k, r, dark, 250, &w);
    }
    b.slab(c + Vec3::Z * 0.12 * k, Vec3::new(1.36, 1.72, 0.92) * k, Quat::IDENTITY, Vec2::new(0.9, 1.0), white, WHITE, &w);
    if let Some(net) = &s.drape {
        for side in [1.0f32, -1.0] {
            tail(b, cx, net, side, t + 0.30 * k, white);
        }
    }
}

/// A sleeve gathered into a ball at the shoulder: ten gores of it, the light on every other one.
fn puff(b: &mut Builder, cx: &Ctx, l: Layer, side: f32) {
    let s = cx.s;
    let a = s.arm_at(side);
    let k = s.s.min(a.s * 1.15);
    let [_, up, ..] = B::arm(side);
    let q = s.arm(side, 2.4);
    let grow = (q.hw / (1.44 * k)).clamp(0.92, 1.6);
    let c = Vec3::new(side * (a.x + 0.55 * k), a.joint - 0.35 * k, 0.0);
    let (rx, ry, rz) = (2.86 * k * grow, 3.10 * k, 3.20 * k * grow);
    const N: usize = 10;
    // how high, and how far out
    let rows = [(0.93f32, 0.36f32), (0.70, 0.76), (0.14, 1.0), (-0.42, 0.94), (-0.86, 0.60), (-1.02, 0.44)];
    let at = |i: usize, j: usize| {
        let (h, r) = rows[i];
        let t = (j as f32 + 0.5) / N as f32 * TAU;
        // (every seam is drawn in a little)
        c + Vec3::new(t.sin() * r * rx, h * ry, -t.cos() * r * rz)
    };
    let w = |p: Vec3| W::mix(up, B::Chest, (0.30 * ((p.y - a.joint) / (2.0 * k))).clamp(0.0, 0.30));
    for i in 0..rows.len() - 1 {
        let sw = match i { 0 => Sw::MainLight, 4 => Sw::MainDark, _ => Sw::Main }.uv(l);
        for j in 0..N {
            let e = (j + 1) % N;
            // two strips to a gore, one of them in the shadow of the other
            let mid = |i: usize| (at(i, j) + at(i, e)) * 0.5;
            for (n, (p, r)) in [((at(i, j), mid(i)), (at(i + 1, j), mid(i + 1))), ((mid(i), at(i, e)), (mid(i + 1), at(i + 1, e)))].into_iter().enumerate() {
                let g = [[255u8, 214], [232, 252], [216, 246], [255, 206], [246, 226]][(j * 3 + i) % 5][n];
                let u = (n as f32 * 2.6 + (j % 2) as f32 * 1.2, (i % 3) as f32 * 1.7);
                let m = |p: Vec3, x: f32, y: f32| V { p, uv: sw + Vec2::new(u.0 + x, u.1 + y), w: w(p), c: grey(g) };
                b.quad(m(p.1, 2.4, 0.0), m(r.1, 2.4, 2.2), m(r.0, 0.0, 2.2), m(p.0, 0.0, 0.0));
            }
        }
    }
    let top: Vec<Vec3> = (0..N).map(|j| at(0, j)).collect();
    let mid = top.iter().copied().sum::<Vec3>() / N as f32 + Vec3::Y * 0.06 * k;
    let sw = Sw::MainLight.uv(l);
    let m = |p: Vec3, x: f32| V { p, uv: sw + Vec2::new(x, 2.0), w: w(p), c: WHITE };
    for j in (0..N).step_by(2) {
        b.quad(m(mid, 3.0), m(top[(j + 2) % N], 5.0), m(top[j + 1], 3.0), m(top[j], 1.0));
    }
}

/// A cuff, starched and turned back: wider at the elbow end, and a gilt stud to hold it.
fn cuff(b: &mut Builder, cx: &Ctx, l: Layer, t: f32, side: f32) {
    let s = cx.s;
    let a = s.arm_at(side);
    let k = a.s;
    let (r0, r1) = (13.0f32, 18.7f32);
    let sw = Sw::Second.uv(l);
    let u = Unwrap { x: sw.x, y: sw.y - r0, front: 1.75, side: 1.6 };
    let out = |r: f32| t * 0.72 + (0.72 - 0.56 * ((r - r0) / (r1 - r0)).clamp(0.0, 1.0)) * k;
    b.loft(&[r0, r0 + 0.9, 15.6, r1], &|r| s.arm(side, r), &out, &|r, _| cx.w_arm(side, r.max(13.0)), u, None);
    // its upper edge has a thickness, and one can see down inside it
    let q = s.arm(side, r0);
    let (o, i) = (q.ring(out(r0)), q.ring(t * 0.72 + 0.10 * k));
    for n in 0..12 {
        let e = (n + 1) % 12;
        let m = |p: Vec3, c: u8| V { p, uv: sw + Vec2::new(3.0, 3.0), w: cx.w_arm(side, r0), c: grey(c) };
        b.quad(m(i[n], 176), m(o[n], 236), m(o[e], 236), m(i[e], 176));
    }
    b.cap(&s.arm(side, r1), out(r1), false, cx.w_arm(side, r1 - 0.4), Sw::SecondDark.uv(l), Vec2::splat(6.0));
    let q = s.arm(side, 17.2);
    b.slab(Vec3::new(q.cx + side * 0.45 * q.hw, q.y, -(q.hf + out(17.2)) - 0.02 * k), Vec3::new(0.42, 0.42, 0.34) * k, Quat::IDENTITY, Vec2::ONE, Sw::MetalLight.uv(l), GILT, &|_| cx.w_arm(side, 17.2));
}

/// Four corners of something flat, `thick` through: the two at its root first and last. `side` says which way round it is.
fn sheet(b: &mut Builder, p: [Vec3; 4], thick: f32, side: f32, sw: Vec2, shade: u8, w: &dyn Fn(Vec3) -> W) {
    let n = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or(Vec3::Z) * side;
    let c = p.iter().copied().sum::<Vec3>() * 0.25;
    let (f, r) = (p.map(|v| v + n * thick * 0.5), p.map(|v| v - n * thick * 0.5));
    let mut face = |v: [Vec3; 4], g: f32| {
        let m = |p: Vec3, x: f32, y: f32| V { p, uv: sw + Vec2::new(x, y), w: w(p), c: grey((shade as f32 * g) as u8) };
        let q = [m(v[0], 0.4, 0.4), m(v[1], 6.0, 0.4), m(v[2], 6.0, 6.0), m(v[3], 0.4, 6.0)];
        let nn = (v[2] - v[0]).cross(v[3] - v[1]);
        let mid = (v[0] + v[1] + v[2] + v[3]) * 0.25;
        if nn.dot(mid - c) >= 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[3], q[2], q[1], q[0]) }
    };
    face(f, 1.0);
    face(r, 0.86);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face([f[i], f[j], r[j], r[i]], 0.90);
    }
}

/// A strap that lies on the front of the body or down the back of it and need not go straight: rows, and how far out.
#[allow(clippy::too_many_arguments)]
fn ribbon(b: &mut Builder, cx: &Ctx, back: bool, way: &[(f32, f32)], half: f32, t: f32, sw: Vec2, shade: u8) {
    let k = cx.s.s;
    let p = |r: f32, x: f32| {
        let q = cx.s.torso(r);
        let turn = ((x.abs() * k / q.hw) - 0.45).max(0.0).powi(2) * 1.6;
        Vec3::new(x * k, q.y, if back { (q.hb + t) * (1.0 - turn) } else { -(q.hf + t) * (1.0 - turn) })
    };
    let n = way.len() - 1;
    for i in 0..n {
        let ((r0, x0), (r1, x1)) = (way[i], way[i + 1]);
        let g = grey(shade - if i % 2 == 1 { 14 } else { 0 });
        let m = |v: Vec3, u: f32, y: f32| V { p: v, uv: sw + Vec2::new(u, y), w: cx.w_torso(v), c: g };
        let (l, r) = if back { (-half, half) } else { (half, -half) };
        b.quad(m(p(r0, x0 + l), 0.3, 0.3), m(p(r1, x1 + l), 0.3, 5.0), m(p(r1, x1 + r), 3.0, 5.0), m(p(r0, x0 + r), 3.0, 0.3));
    }
}

/// One end of the bow, that lies on the skirt and goes with it.
fn tail(b: &mut Builder, cx: &Ctx, net: &Drape, side: f32, t: f32, sw: Vec2) {
    let s = cx.s;
    let k = s.s;
    let r0 = (s.torso(net.from).y - s.torso(12.0).y).max(0.0) / row(s);
    let long = (6.4 * k / row(s)).min(net.len * 0.6);
    let at = |i: usize, e: f32| {
        let v = i as f32 / 4.0;
        let r = r0 + long * v;
        let q = net.ring(s, r, t);
        let x = side * (0.55 + 2.1 * v) * k + e * (0.62 + 0.24 * v) * k;
        let f = Drape::round(&q, x, true);
        let mut p = Drape::at(&q, f.rem_euclid(1.0));
        if i == 4 {
            // (cut on the slant)
            p.y -= side * e * 0.42 * k;
        }
        let (seam, mut v) = net.carry(s, f, p.y);
        if seam > 0.0 {
            v[0] = (B::Pelvis, seam);
            v[1].1 = 0.0;
        }
        (p, W::four(v))
    };
    for i in 0..4 {
        let m = |(p, w): (Vec3, W), u: f32, y: f32| V { p, uv: sw + Vec2::new(u, y), w, c: grey(if i % 2 == 0 { 252 } else { 236 }) };
        let y = i as f32 * 1.5;
        b.quad(m(at(i, -1.0), 0.4, y), m(at(i + 1, -1.0), 0.4, y + 1.4), m(at(i + 1, 1.0), 3.4, y + 1.4), m(at(i, 1.0), 3.4, y));
    }
}

/// The headpiece: five lobes on a band over the crown, the tallest in the middle.
pub(crate) fn lobes(b: &mut Builder, s: &Shape, sw: Vec2, dark: Vec2) {
    let k = s.head_h / 13.0;
    let w = |_: Vec3| W::one(B::Head);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x * s.head_w / 13.0, s.chin + y * k, (z - 0.35) * k);
    // where the middle of each is, how wide and how tall, and how far it leans
    for (x, y, half, tall, lean) in [(0.0f32, 19.4f32, 2.35f32, 4.1f32, 0.0f32), (5.5, 17.7, 2.05, 3.2, 0.42), (-5.5, 17.7, 2.05, 3.2, -0.42), (9.5, 12.2, 1.55, 2.25, 1.0), (-9.5, 12.2, 1.55, 2.25, -1.0)] {
        let c = at(x, y, -3.0 + 0.04 * (y - 12.0));
        let q = Quat::from_rotation_x(0.09) * Quat::from_rotation_z(-lean);
        lobe(b, c, q, half * k, tall * k, 0.62 * k, sw, dark, &w);
    }
    // the band, over the hair and down behind the ears
    let arc: Vec<Vec3> = (0..=10).map(|i| { let a = -1.72 + 3.44 * i as f32 / 10.0; at(a.sin() * 8.05, 7.4 + a.cos() * 7.7, -2.9) }).collect();
    for v in arc.windows(2) {
        let d = v[1] - v[0];
        let y = d.normalize_or(Vec3::X);
        let x = Vec3::Z;
        let q = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        b.slab((v[0] + v[1]) * 0.5, Vec3::new(1.35 * k, d.length() * 1.06, 0.55 * k), q, Vec2::ONE, sw, grey(238), &w);
    }
}

/// An egg cut out of something stiff, ten-sided, its rim broken.
#[allow(clippy::too_many_arguments)]
fn lobe(b: &mut Builder, c: Vec3, q: Quat, half: f32, tall: f32, thick: f32, sw: Vec2, dark: Vec2, w: &dyn Fn(Vec3) -> W) {
    const N: usize = 10;
    let ring = |z: f32, inn: f32| -> Vec<Vec3> {
        (0..N).map(|j| {
            let t = (j as f32 + 0.5) / N as f32 * TAU;
            // (fuller above than below)
            let e = 1.0 + 0.10 * t.cos();
            c + q * Vec3::new(t.sin() * half * inn * e, t.cos() * tall * inn, z)
        }).collect()
    };
    let d = thick * 0.5;
    let rs = [ring(-d, 0.80), ring(-d * 0.35, 1.0), ring(d * 0.35, 1.0), ring(d, 0.80)];
    let m = |p: Vec3, u: Vec2, x: f32, y: f32, g: u8| V { p, uv: u + Vec2::new(x, y), w: w(p), c: grey(g) };
    for i in 0..3 {
        for j in 0..N {
            let e = (j + 1) % N;
            let g = if (j + i) % 3 == 0 { 238 } else { 252 };
            let u = if j > 2 && j < 7 { dark } else { sw };
            b.quad(m(rs[i][j], u, 1.0, 1.0, g), m(rs[i][e], u, 4.0, 1.0, g), m(rs[i + 1][e], u, 4.0, 3.0, g), m(rs[i + 1][j], u, 1.0, 3.0, g));
        }
    }
    // the two flat sides, in strips from the top down: the starch has dried in streaks
    for (r, front) in [(&rs[0], true), (&rs[3], false)] {
        for j in 0..N / 2 - 1 {
            let (a, b0, c0, d0) = (r[j], r[j + 1], r[N - 2 - j], r[N - 1 - j]);
            let g = [252u8, 240, 250, 234][j % 4];
            let v = [m(a, sw, 5.6, j as f32, g), m(b0, sw, 5.6, j as f32 + 1.4, g), m(c0, sw, 0.6, j as f32 + 1.4, g), m(d0, sw, 0.6, j as f32, g)];
            if front { b.quad(v[0], v[1], v[2], v[3]) } else { b.quad(v[3], v[2], v[1], v[0]) }
        }
    }
}

/// A pair of shoes that come up over the ankle and stand on a heel.
pub(crate) fn court(b: &mut Builder, cx: &Ctx, l: Layer, t: f32, gone: &dyn Fn(B) -> bool) {
    for sd in [1i8, -1] {
        let side = side_of(sd);
        if !gone(B::leg(side)[2]) {
            shoe(b, cx.s, cx.rest, side, t, 21.6, [Sw::Main.uv(l), Sw::MainDark.uv(l), Sw::MainLight.uv(l)]);
        }
    }
}

/// One of them, `t` off the leg it is on and up to `from`, a row of that leg. `sw`: three swatches, plain, dark and light.
pub(crate) fn shoe(b: &mut Builder, s: &Shape, rest: &super::skeleton::Rest, side: f32, t: f32, from: f32, [main, dark, light]: [Vec2; 3]) {
    let [_, shin, foot, toe] = B::leg(side);
    let g = s.leg_at(side);
    let k = g.s;
    let z0 = rest.at(toe).z;
    let on = |p: Vec3| W::mix(foot, toe, ((z0 - p.z) / (1.2 * k) + 0.5).clamp(0.0, 1.0));
    let c = Vec3::new(s.leg(side, 25.0).cx, g.sole, 0.0);
    let (long, wide, high) = (g.foot_len / 6.6, g.foot_w * 0.5 + t * 0.55, g.ankle / 2.7);
    // slices from the heel to the toe: how far back, how wide, the top of it and the bottom
    let cut = |z: f32, w: f32, top: f32, low: f32| { let (top, low) = (top * high + t * 0.35, low * high); [z * long, w * wide, (top - low) * 0.5, 0.0, -(top + low) * 0.5] };
    let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    b.slices(c, lie, &[cut(1.62, 0.56, 2.9, 0.92), cut(1.10, 0.76, 3.1, 0.86), cut(0.10, 0.80, 3.1, 0.62)], 0.42, main, grey(232), &on);
    b.slices(c, lie, &[cut(0.10, 0.80, 3.1, 0.62), cut(-1.20, 0.86, 2.24, 0.30), cut(-2.50, 0.88, 1.50, 0.08)], 0.46, main, WHITE, &on);
    b.slices(c, lie, &[cut(-2.50, 0.88, 1.50, 0.08), cut(-3.80, 0.62, 0.98, 0.05), cut(-5.10, 0.17, 0.46, 0.10)], 0.46, light, WHITE, &on);
    // the sole, and the heel
    b.slices(c, lie, &[cut(-1.60, 0.78, 0.12, -0.02), cut(-2.60, 0.84, 0.10, -0.02), cut(-3.80, 0.58, 0.10, -0.02), cut(-4.96, 0.16, 0.16, 0.02)], 0.40, dark, grey(130), &on);
    b.slab(c + Vec3::new(0.0, 0.46 * high, 1.04 * long), Vec3::new(1.02 * wide, 0.96 * high, 1.0 * long), Quat::IDENTITY, Vec2::new(0.84, 0.82), dark, grey(214), &|_| W::one(foot));
    // the shaft, higher behind than in front: it opens in a point over the instep
    let rows = [(from, 0.13f32), (from + 0.9, 0.08), ((from + 24.4) * 0.5, 0.03), (24.4, 0.05), (25.9, 0.14)];
    // (how far down it is cut away at each of the twelve points round a leg, from the front of it)
    const NOTCH: [f32; 12] = [2.35, 3.70, 2.35, 1.20, 0.10, -0.55, -0.80, -0.80, -0.80, -0.55, 0.10, 1.20];
    let ring = |i: usize| {
        let (r, out) = rows[i];
        let mut v = s.leg(side, r).ring(t + out * k);
        if i < 2 {
            for (p, d) in v.iter_mut().zip(NOTCH) {
                p.y -= d * (1.0 - 0.16 * i as f32) * k;
            }
        }
        v
    };
    let low = s.leg(side, 25.4).y;
    for i in 0..rows.len() - 1 {
        let (p, q) = (ring(i), ring(i + 1));
        for j in 0..12 {
            let e = (j + 1) % 12;
            let g = if i == 0 { 206 } else if j % 3 == 1 { 236 } else { 252 };
            // (in front there is nothing between the edge of it and the instep)
            let at = |v: Vec3, u: Vec3| if v.y > u.y { Vec3::new(v.x, u.y, v.z) } else { v };
            let m = |v: Vec3, x: f32, y: f32| V { p: v, uv: if i == 0 { dark } else { main } + Vec2::new(x, y), w: W::mix(shin, foot, ((low + 1.6 * k - v.y) / (2.2 * k)).clamp(0.0, 1.0)), c: grey(g) };
            let x = (j % 6) as f32;
            b.quad(m(p[j], x, 0.4), m(at(q[j], p[j]), x, 3.0), m(at(q[e], p[e]), x + 1.0, 3.0), m(p[e], x + 1.0, 0.4));
        }
    }
    // (one can see down into it)
    let o = ring(0);
    let q = s.leg(side, from);
    let inn: Vec<Vec3> = q.ring(0.01 * k).iter().zip(&o).map(|(p, o)| Vec3::new(p.x, o.y - 0.28 * k, p.z)).collect();
    for j in 0..12 {
        let e = (j + 1) % 12;
        let m = |v: Vec3| V { p: v, uv: dark + Vec2::splat(2.0), w: W::one(shin), c: grey(140) };
        b.quad(m(inn[j]), m(o[j]), m(o[e]), m(inn[e]));
    }
}

/// What there is of the lace under the hem, on a picture `n` points to a texel: across, and down from where it begins.
/// 0 nothing, 1 thread, 2 a place one can nearly see through.
pub fn lace(x: i32, y: i32, n: i32) -> u8 {
    if n == 1 {
        return match y { 0 => 1, 1 => 1 + (x.rem_euclid(4) == 1) as u8, _ => (x.rem_euclid(4) != 3) as u8 };
    }
    let u = x.rem_euclid(8);
    match y {
        0..=1 => 1,
        2 => 1 + (u == 2) as u8,
        3 => (u != 7) as u8,
        4 => (u != 7 && u != 6) as u8,
        _ => (1..=4).contains(&u) as u8,
    }
}
