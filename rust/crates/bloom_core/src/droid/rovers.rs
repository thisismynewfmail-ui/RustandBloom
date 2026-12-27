//! Service machines that go about on wheels, or on belts, out of doors and in: a street sweeper, a vacuum cleaner, an
//! explorer, a gardener. What they share is in `droid/misc.rs`, and so is the list of them.
//!
//! The leg bones carry the wheels. `Shin` and `Foot` hang straight under the hips and only `Toe` stands before them or
//! behind, so one axle is always at nought; a foot of less than no length puts the other one behind it. Whatever lies
//! between two axles of one height goes round with a share of either.

use super::book::*;
use super::kit::*;
use super::misc::*;
use super::shell::{self, Coat, Ink, Stuff, FINE};
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{W, WHITE};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---------------------------------------------------------------- 1 Gutterbrush
// Measured off the picture: a yellow bonnet between two long low tracks, a hopper behind the neck, a post at either
// shoulder. Thirty texels and a half high, of which the head is nine.
pub const GUTTER: f32 = 30.7;
pub static GUTTER_CAST: Mould = { const G: f32 = 53.0 / GUTTER; Mould {
    torso: &[[0.0, 5.4 * G, 2.9 * G, 11.6 * G], [1.5, 6.3 * G, 4.1 * G, 12.6 * G], [12.0, 6.6 * G, 5.7 * G, 13.2 * G], [20.0, 6.4 * G, 6.5 * G, 13.1 * G]],
    arm: &[[0.0, 1.2 * G, 1.2 * G], [20.0, 0.9 * G, 0.9 * G]], leg: &[[0.0, 1.7 * G, 3.2 * G, 3.2 * G, 8.6 * G], [26.0, 1.7 * G, 3.2 * G, 3.2 * G, 8.6 * G]],
    head: [9.2 * G, 9.2 * G, 9.2 * G], shoulder: 11.9 * G, hip: 4.6 * G, crotch: 2.2 * G, knee: 3.2 * G, ankle: 10.67 * G,
    joint: 2.1 * G, elbow: 6.5 * G, wrist: 10.0 * G, hand: 2.4 * G, reach: 8.2 * G, foot: [-19.05 * G, 3.4 * G], neck: 1.3 * G,
} };
const HULL: Skin = Skin { x: 0, y: 0, front: 8, side: 14, rows: 11 };
const TUB: Skin = Skin { x: 0, y: 11, front: 10, side: 12, rows: 6 };
const LAMP: Skin = Skin { x: 0, y: 46, front: 14, side: 12, rows: 13 };

pub fn gutter(k: &mut Kit) {
    match k.seat { Seat::Head => gutter_head(k), Seat::Torso => gutter_body(k), _ => stock(k) }
}
fn gutter_body(k: &mut Kit) {
    let u = unit(k, GUTTER);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let on = W::one(B::Pelvis);
    let no = Quat::IDENTITY;
    // ---- what it goes on: two belts, and four wheels in each. The two at the ends are boxed in behind a white plate;
    // the two between are what one sees go round
    for side in [-1.0f32, 1.0] {
        let level = W::one(B::leg(side)[0]);
        // (what lies between two axles that go round alike goes round with a share of either)
        let turn = |z: f32| W::mix(B::leg(side)[1], B::leg(side)[3], z / 8.0);
        let x = side * 8.6;
        belt(k, x * u, &[[-5.2, 3.2, 2.65], [13.6, 3.2, 2.65]].map(|q| q.map(|n| n * u)), 3.35 * u, 0.5 * u, 48, level);
        for z in [-5.2f32, 13.6] {
            disc(k, v(x + side * 0.1, 3.2, z), side, 2.6 * u, 3.3 * u, Dab::Second, 0, level);
        }
        for (i, z) in [1.07f32, 7.33].into_iter().enumerate() {
            if there(k, 40 + i as i64 + if side > 0.0 { 5 } else { 0 }, 0.5) {
                disc(k, v(x - side * 0.05, 3.1, z), side, 2.55 * u, 2.7 * u, Dab::Rubber, 5, turn(z));
            }
        }
        // what holds them: a beam along the inside, and rusty links between one hub and the next
        k.plate(v(x - side * 1.2, 3.2, 4.2), v(0.5, 1.5, 19.0), no, Dab::Black, level);
        for (z, long) in [(-2.1f32, 2.4f32), (10.5, 2.4), (4.2, 1.4)] {
            k.block(v(x + side * 1.3, 3.1, z), v(0.4, 0.95, long), no, 0.12 * u, Dab::Rust, level);
        }
        k.block(v(x + side * 1.0, 3.2, 4.2), v(0.5, 3.9, 0.95), no, 0.12 * u, Dab::Rust, level);
    }
    for z in [-5.2f32, 13.6] {
        k.rod(v(-7.6, 3.2, z), v(7.6, 3.2, z), 0.6 * u, Dab::JointDark, W::one(B::ThighR));
    }
    // ---- the bonnet
    if shell::open(&k.l) {
        guts(k, v(0.0, 6.6, 3.8), v(9.6, 6.8, 14.0), on);
    }
    wall(k, HULL, &cuts(u, [[0.0, 11.9, 5.4, 2.9, 11.6, 0.8], [1.3, 11.2, 6.3, 4.1, 12.6, 1.1], [5.6, 7.4, 6.6, 5.7, 13.2, 1.1], [8.6, 4.4, 6.85, 7.0, 13.5, 1.1], [9.6, 3.4, 6.85, 7.2, 13.5, 1.1], [10.9, 2.4, 6.4, 6.5, 13.1, 1.0]]), [Some(Dab::ShellLight), Some(Dab::SecondDark)], on);
    let nose = |x: f32, y: f32, out: f32| v(x, y, -(5.6 + (7.4 - y) * 0.467) - out);
    for x in [-5.1f32, 5.1] {
        if there(k, 3 + (x > 0.0) as i64, 0.7) {
            let (c, out) = (nose(x, 6.0, 0.05), Vec3::new(0.0, 0.16, -1.0));
            k.hub(c, out, 0.98 * u, 1.0 * u, 12, Dab::JointDark, Dab::JointDark, on);
            k.hub(c + v(0.0, 0.05, -0.46), out, 0.70 * u, 0.3 * u, 10, Dab::Glow, Dab::Glow, on);
        }
    }
    // ---- a post at either shoulder, with a black cap on it, and the pins that arms would go on
    for side in [-1.0f32, 1.0] {
        k.hull(v(side * 6.4, 8.0, 0.4), no, &[[1.7, 1.0, 1.4, 0.0, 0.0], [1.0, 1.4, 2.0, 0.0, 0.0], [-0.9, 1.5, 2.2, 0.0, 0.0], [-1.6, 1.2, 1.9, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| on);
        k.cone(v(side * 5.9, 17.4, 0.4), v(side * 6.6, 6.6, 0.4), 1.42 * u, 1.46 * u, 8, Dab::Shell, Dab::ShellLight, on);
        if there(k, 7 + (side > 0.0) as i64, 0.6) {
            k.lathe(v(side * 5.88, 17.6, 0.4), ry(22.5), &[(1.45 * u, 0.32 * u), (1.18 * u, 0.98 * u), (0.44 * u, 1.54 * u), (-0.40 * u, 1.62 * u), (-0.90 * u, 1.46 * u)], 8, Dab::Black, on);
        }
        shoulder(k, side, 6.8 * u, 1.12 * u, on);
    }
    // ---- the hopper, which tips over backward, and the fork it is lifted by
    set(k, v(0.0, 0.0, 8.3), no, |k| {
        if shell::open(&k.l) {
            k.plate(v(0.0, 13.6, 0.0), v(8.2, 2.6, 7.4), no, Dab::Own, on);
        }
        wall(k, TUB, &cuts(u, [[0.0, 16.3, 5.0, 4.3, 4.0, 0.9], [0.8, 16.0, 5.8, 5.0, 4.7, 1.2], [1.6, 15.2, 6.0, 5.2, 4.9, 1.2], [4.9, 12.7, 5.4, 4.5, 4.3, 1.0], [5.9, 11.7, 4.9, 4.0, 3.9, 0.9]]), [Some(Dab::SecondDark), Some(Dab::SecondDark)], on);
    });
    for side in [-1.0f32, 1.0] {
        k.block(v(side * 2.3, 14.2, 1.2), v(1.4, 1.35, 5.0), no, 0.36 * u, Dab::Second, on);
        // two doors in the top of it, on hinges
        if !there(k, 9 + (side > 0.0) as i64, 0.9) { continue }
        k.block(v(side * 2.1, 16.42, 7.4), v(3.8, 0.36, 5.8), no, 0.14 * u, Dab::Second, on);
        for z in [5.6f32, 9.2] {
            k.hub(v(side * 4.05, 16.5, z), Vec3::Z, 0.26 * u, 0.9 * u, 6, Dab::JointDark, Dab::JointDark, on);
        }
        k.plate(v(side * 0.8, 16.72, 7.4), v(0.26, 0.34, 1.5), no, Dab::JointDark, on);
    }
    if there(k, 11, 0.8) {
        k.hub(v(4.3, 16.4, 11.6), Vec3::Y, 1.2 * u, 0.6 * u, 10, Dab::Black, Dab::Black, on);
        k.lathe(v(4.3, 16.7, 11.6), no, &[(1.95 * u, 0.46 * u), (1.66 * u, 0.90 * u), (0.0, 1.02 * u)], 8, Dab::Glow, on);
    }
    // ---- what it sweeps with: a brush at the end of either arm, and two brooms behind them that reach under the belts
    for side in [-1.0f32, 1.0] {
        let (a, b) = (v(side * 3.2, 3.3, -6.4), v(side * 4.8, 2.7, -11.6));
        k.cone(b, a, 0.58 * u, 0.62 * u, 8, Dab::Rubber, Dab::Black, on);
        if there(k, 14 + (side > 0.0) as i64, 0.9) {
            let c = v(side * 5.1, 0.05, -12.5);
            k.rod(v(side * 4.9, 2.7, -12.0), v(side * 5.1, 1.9, -12.5), 0.42 * u, Dab::JointDark, on);
            dipped(k, Seat::LegL, |k| mop(k, c, 3.3 * u, 2.2 * u, Dab::Glass, [Dab::Shell, Dab::Second], on));
        }
        if there(k, 16 + (side > 0.0) as i64, 0.6) {
            dipped(k, Seat::LegL, |k| {
                k.block(v(side * 5.0, 2.9, -6.0), v(0.76, 1.7, 0.76), no, 0.1 * u, Dab::Trim, on);
                k.block(v(side * 5.0, 1.95, -6.0), v(3.2, 0.62, 1.25), no, 0.14 * u, Dab::Trim, on);
                for i in -2i32..=2 {
                    k.wedge(v(side * 5.0 + i as f32 * 0.63, 0.92, -6.0 + 0.06 * (i % 2) as f32), v(0.60, 1.7, 0.95), no, Vec2::new(1.12, 1.25), if i % 2 == 0 { Dab::Own } else { Dab::SecondDark }, on);
                }
            });
        }
    }
    // ---- behind: the pipe that lifts the dirt, a step to stand on, two red lamps
    k.bellows(v(-3.4, 13.4, 14.0), v(-3.4, 3.4, 14.5), 1.15 * u, 0.24 * u, 11, &|_| on);
    k.hub(v(-3.4, 13.8, 13.4), Vec3::new(0.0, 0.5, 1.0), 1.3 * u, 1.4 * u, 10, Dab::Black, Dab::Black, on);
    k.block(v(-3.4, 2.9, 14.0), v(3.0, 1.4, 1.8), no, 0.3 * u, Dab::Black, on);
    for (x, w, h) in [(4.9f32, 1.9f32, 3.2f32)] {
        for (dx, dy, sx, sy) in [(-w * 0.5, 0.0, 0.42, h), (w * 0.5, 0.0, 0.42, h), (0.0, h * 0.5, w + 0.4, 0.42), (0.0, 0.0, w, 0.42), (0.0, -h * 0.5, w + 0.4, 0.42)] {
            k.plate(v(x + dx, 8.2 + dy, 14.3), v(sx, sy, 0.42), no, Dab::JointDark, on);
        }
        for dy in [-1.0f32, 1.0] {
            k.plate(v(x, 8.2 + dy * 1.2, 13.7), v(0.5, 0.42, 1.2), no, Dab::JointDark, on);
        }
    }
    // ---- the neck: a boot, a black pipe, pleats round the top of it, and two cables up the outside
    let (low, high) = (11.8 * u, k.s.chin);
    let w = nape(B::Pelvis, low, low + 0.7 * (high - low));
    let at = |t: f32, x: f32, z: f32| Vec3::new(x * u, low + (high - low) * t, (0.4 + 0.2 * (1.0 - t)) * u + z * u);
    k.cone2(at(0.15, 0.0, 0.0), at(0.0, 0.0, 0.0), 1.42 * u, 2.45 * u, 8, Dab::Black, Dab::Black, w(low), on);
    k.cone2(at(0.60, 0.0, 0.0), at(0.10, 0.0, 0.0), 1.36 * u, 1.44 * u, 8, Dab::Black, Dab::Black, w(low + 0.6 * (high - low)), w(low + 0.1 * (high - low)));
    let (a, b) = (at(0.97, 0.0, 0.0), at(0.58, 0.0, 0.0));
    k.bellows(a, b, 1.76 * u, 0.22 * u, 6, &|t| w(a.y + (b.y - a.y) * t));
    k.hub(at(0.98, 0.0, 0.0), Vec3::Y, 1.50 * u, 0.7 * u, 10, Dab::Black, Dab::Joint, W::one(B::Neck));
    for (n, x, z, t) in [(0usize, 0.30f32, -1.86f32, 0.28f32), (1, 0.80, -1.72, 0.56)] {
        let p = [at(0.90, x - 0.25, z + 0.30), at(0.84, x, z), at(0.62, x + 0.1, z - 0.05), at(t, x + 0.05, z + 0.40)];
        let (y0, y1) = (p[0].y, p[3].y);
        k.cable(&p, 0.19 * u, n, &|t| w(y0 + (y1 - y0) * t));
        k.plate(p[3], v(0.44, 0.40, 0.44), no, Dab::Trim, w(y1));
    }
    scruff(k, 1.6 * u);
}

/// A lamp in a box, with a hood over it and a guard before it, hung in a fork so that it can look up.
fn gutter_head(k: &mut Kit) {
    let u = unit(k, 9.2);
    let h = W::one(B::Head);
    let no = Quat::IDENTITY;
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    cuff(k, 1.62 * u, 0.9 * u, Dab::Joint);
    // the fork
    k.block(v(0.0, 0.62, 0.0), v(9.0, 0.7, 2.0) - o, no, 0.2 * u, Dab::Black, h);
    for side in [-1.0f32, 1.0] {
        k.block(v(side * 4.85, 2.6, 0.0), v(0.6, 4.6, 1.7) - o, no, 0.18 * u, Dab::Black, h);
        k.hub(v(side * 5.05, 4.1, 0.0), Vec3::X, 1.05 * u, 0.8 * u, 10, Dab::JointDark, Dab::Joint, h);
        k.plate(v(side * 5.5, 4.1, 0.0), v(0.14, 0.30, 1.5) - o, rx(35.0), Dab::Black, h);
    }
    // the box, lower behind than in front, and what lets the heat out
    let open = shell::open(&k.l);
    if open {
        k.block(v(0.0, 4.2, 0.4), v(5.0, 4.4, 3.6) - o, no, 0.5 * u, Dab::Black, h);
        k.hub(v(0.0, 4.2, -0.6), Vec3::Z, 1.9 * u, 2.6 * u, 10, Dab::JointDark, Dab::Joint, h);
        for (i, x) in [-1.4f32, 0.2, 1.6].into_iter().enumerate() {
            k.cable(&[v(x, 5.6, -0.6), v(x * 1.5, 6.4, 0.9), v(x * 0.8, 4.6, 2.4), v(x * 0.4, 2.0, 1.8)], 0.2 * u, i, &|_| h);
        }
    }
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, LAMP, &[cut(0.0, 7.7, 2.9, 2.4, 1.8, 0.5), cut(1.6, 7.1, 4.1, 3.2, 2.8, 0.8), cut(3.0, 6.3, 4.3, 3.3, 3.1, 0.8), cut(10.2, 2.0, 4.2, 3.3, 2.9, 0.8), cut(12.9, 1.1, 3.5, 2.7, 2.2, 0.7)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    k.lathe(v(0.0, 7.6, -0.2), no, &[(1.6 * u, 0.5 * u), (1.35 * u, 1.55 * u), (1.0 * u, 1.7 * u), (0.98 * u, 1.05 * u), (-0.1 * u, 1.15 * u)], 8, Dab::Black, h);
    // the glass, in a black frame
    let front = -3.32f32;
    k.hull(v(0.0, 4.15, front), rx(90.0), &[[0.30, 3.85, 2.95, 0.0, 0.0], [-0.30, 3.85, 2.95, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.34, Dab::Black, &|_| h);
    k.bulge(v(0.0, 4.15, front - 0.24), Vec2::new(7.0, 5.3) * u, 0.75 * u, 6);
    // the hood: deep over the glass, and cut away toward the ends
    let n = 9;
    for i in 0..n {
        let a = |j: f32| (j / n as f32 - 0.5) * 3.7;
        let rim = |t: f32| { let (s, c) = (t.sin(), t.cos()); Vec2::new((s.abs().powf(0.72) * s.signum()) * 4.25, 4.0 + c.abs().powf(0.72) * c.signum() * 3.35) };
        let deep = |t: f32| 1.0 + 2.9 * (0.5 + 0.5 * (t * 0.86).cos()).powf(0.8);
        let (t0, t1) = (a(i as f32), a(i as f32 + 1.0));
        let (p, q) = (rim(t0), rim(t1));
        let at = |p: Vec2, t: f32, f: f32| v(p.x, p.y - 0.10 * f * deep(t), front + 0.3 - f * deep(t));
        let out = |t: f32| { let d = (rim(t + 0.05) - rim(t - 0.05)).perp().normalize_or(Vec2::Y); let d = if d.dot(rim(t) - Vec2::new(0.0, 4.0)) < 0.0 { -d } else { d }; Vec3::new(d.x, d.y, 0.0) };
        let o3 = (out(t0) + out(t1)).normalize_or(Vec3::Y);
        let (e, f, uv, ub) = (out(t0) * 0.30 * u, out(t1) * 0.30 * u, k.dab(Dab::Shell), k.dab(Dab::Black));
        let c = [Vec2::new(0.5, 0.5), Vec2::new(0.5, 6.0), Vec2::new(4.0, 6.0), Vec2::new(4.0, 0.5)];
        let (a0, a1, b1, b0) = (at(p, t0, 0.0), at(p, t0, 1.0), at(q, t1, 1.0), at(q, t1, 0.0));
        k.flat([a0 + e, a1 + e, b1 + f, b0 + f], c.map(|q| uv + q), o3, h, WHITE);
        k.flat([a0, a1, b1, b0], c.map(|q| ub + q), -o3, h, WHITE);
        k.flat([a1, a1 + e, b1 + f, b1], c.map(|q| uv + q * 0.4), Vec3::NEG_Z, h, WHITE);
        if i == 0 || i == n - 1 {
            let (s, e, e0) = if i == 0 { ((a0, a1), e, -1.0) } else { ((b0, b1), f, 1.0) };
            k.flat([s.0, s.0 + e, s.1 + e, s.1], c.map(|q| uv + q * 0.4), Vec3::new(e0, -1.0, 0.0), h, WHITE);
        }
    }
    // the guard: wires that stand off the glass, held at top and bottom
    for x in [-2.55f32, 0.0, 2.55] {
        if there(k, 20 + x as i64, 0.8) {
            let d = 1.62 - 0.055 * x * x;
            k.hose(&[v(x, 6.8, front - 0.2), v(x, 6.2, front - d * 0.72), v(x, 4.1, front - d), v(x, 2.0, front - d * 0.72), v(x, 1.4, front - 0.2)], 0.12 * u, Dab::JointDark, &|_| h);
        }
    }
    k.hose(&[v(-3.7, 3.35, front - 0.2), v(-3.2, 3.35, front - 1.0), v(0.0, 3.35, front - 1.66), v(3.2, 3.35, front - 1.0), v(3.7, 3.35, front - 0.2)], 0.12 * u, Dab::JointDark, &|_| h);
}

pub fn gutter_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let yellow = |up: f32| Ink::new(t.shell, Stuff::Enamel).lit(up);
    let black = Ink::new(Rgb::hex(0x26241C), Stuff::Plastic);
    match seat {
        Seat::Head => {
            plot(c, q, LAMP, 0.35, &|o| {
                // slots at the sides, for the heat; a plate with its number on the back
                if o.face % 2 == 1 && o.within(1.2, 6.0, 5.0, 4.0) > 0.0 && o.py % 3 == 0 { return Some(black) }
                if o.face == 2 {
                    let d = o.within(0.0, 6.0, 7.0, 3.6);
                    if o.says(&number(q.l.seed, 4), 0.0, 4.8) { return Some(black) }
                    if d > 0.0 { return Some(Ink::new(t.second, Stuff::Enamel).seam(d + 0.4)) }
                }
                Some(yellow(0.0).seam((o.y - 1.6).abs() + 0.5).seam((o.y - 10.4).abs() + 0.5))
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, HULL, 0.45, &|o| {
                let side = o.face % 2 == 1;
                // (how far toward the front one is, along a side)
                let fore = if o.face == 3 { o.x } else { -o.x };
                if side && (-3.8..1.0).contains(&fore) && (2.5..7.5).contains(&o.y) && o.py % 2 == 1 { return Some(Ink::new(Rgb::hex(0x484022), Stuff::Enamel)) }
                // the strip along the front that something catches on
                if o.face == 0 && (8.6..9.6).contains(&o.y) { return Some(if (o.px / 2) % 2 == 0 { Ink::new(Rgb::hex(0x23473B), Stuff::Enamel) } else { black }) }
                let i = yellow(if o.y > 9.6 { -1.2 } else { 0.0 });
                let door = o.within(0.0, 5.0, 11.0, 6.6);
                Some(patched(q, o, HULL.rows, if o.face == 2 { i.seam(door.abs() + 0.2) } else if side { i.seam((fore - 2.6).abs() + 0.2) } else { i }))
            });
            plot(c, q, TUB, 0.4, &|o| {
                let i = Ink::new(t.second, Stuff::Enamel).seam((o.y - 0.9).abs() + 0.5);
                if o.face == 2 {
                    // the flap it is emptied by
                    let d = o.within(0.0, 3.0, 7.4, 2.8);
                    if o.within(0.0, 3.0, 1.6, 0.8) > 0.0 { return Some(Ink::new(t.joint.scale(0.5), Stuff::Metal)) }
                    return Some(i.seam(d.abs() + 0.2));
                }
                Some(i)
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x5A4A3A));
            paints(c, q, Seat::LegL, Stuff::Cloth, Paint { shell: 0xDCD5BA, second: 0x9A8A78, trim: 0x8A5C3C, ..q.l.model().paint }, 0xB08A44);
            let (x0, y0) = bank(Seat::LegL);
            swatch(c, q, (x0 + 32, y0 + 8), Ink::new(Rgb::hex(0xE2E0DA), Stuff::Plastic));
        }
        _ => stock_paint(c, q, seat),
    }
}

/// Two coils stand up in the lamp and a wire lies under them, and they are what it looks at one with.
pub fn gutter_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let hot = m.tints().glow;
    // ribbed glass before a bowl of grey tin: lighter toward the middle, and warm with something burning in it
    let tin = Rgb::hex(0x34332F).lerp(Rgb::hex(0x7A4A1C), d.power * 0.70);
    all(|x, y, fx, fy| {
        let r = visage::oval(fx - 26.0, fy - 26.0, 28.0, 27.0, 2.6);
        let ring = [1.0f32, 0.86, 1.06, 0.92][((r * 9.0) as usize) % 4];
        c.set(x, y, tin.scale((1.12 - 0.72 * r * r).max(0.26) * ring));
    });
    let core = Rgb::hex(0xFFF2C8);
    let burn = |c: &mut Canvas, x: i32, y: i32, white: bool, k: f32| {
        if k < 0.05 { c.set(x, y, Rgb::hex(if white { 0x8A847A } else { 0x5E584E })) } else { lit(c, x, y, Rgb::hex(0xA83A18).lerp(if white { core } else { hot }, ((k - 0.2) * 1.4).clamp(0.0, 1.0))) }
    };
    let halo = |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, k: f32| {
        all(|x, y, fx, fy| {
            let e = (x0 - fx).max(fx - x1).max(0.0).hypot((y0 - fy).max(fy - y1).max(0.0));
            if e > 0.0 && e < 6.0 { c.over(x, y, hot, k * 0.50 * (1.0 - e / 6.0).powi(2)); }
        });
    };
    let dead = |i: usize| m.age() > 3.2 && i == (m.seed % 2) as usize;
    let post = Rgb::hex(0x9A9284);
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 11.0;
        let (cx, cy) = (home + d.gaze[0] * 3.0, 21.5 - d.gaze[1] * 2.6);
        let k = if dead(i) { 0.0 } else { d.power };
        let lid = d.lid[i];
        let (up, low) = (10.0 * lid.min(1.25) - 0.6, 7.4 * (1.0 - 0.8 * d.squint) * lid.min(1.0));
        // the pins that hold it
        for (x, y0, y1) in [(home - 6.5, 3, 12), (home + 5.5, 3, 12), (home, cy as i32 + 6, 33)] {
            for y in y0..y1 { c.over(x as i32, y, post, 0.55); }
        }
        let edge = |dx: i32| {
            let inn = -(dx as f32 + 0.5) * out / 5.0; // -1 the outer end .. 1 the inner
            if d.merry { let a = cy - 3.0 + (dx as f32 + 0.5).abs() * 1.15; return (a, a + 3.0); }
            if lid < 0.10 { return (cy + 2.0, cy + 4.0); }
            let a = (cy - up + d.slant * inn * 5.4 - d.brow * 1.6).min(cy + low - 1.5);
            (a + if dx.abs() == 5 || dx == 4 { 1.0 } else { 0.0 }, cy + low - if dx == -5 || dx == 4 { 1.0 } else { 0.0 })
        };
        if k > 0.05 { let (a, b) = edge(0); halo(&mut c, cx - 5.0, a, cx + 5.0, b, k); }
        for dx in -5i32..5 {
            let (a, b) = edge(dx);
            let (a, b) = (a.round() as i32, b.round() as i32);
            for y in a..b {
                // it is wound: every third turn of it is darker, and the ends of a turn are
                burn(&mut c, cx as i32 + dx, y, (-4..=3).contains(&dx) && (y - a) % 3 != 2 && b - a > 3, k);
            }
        }
    }
    // the one that lies: between two pins, and it sags or springs up
    let n = (9.0 + 4.0 * d.wide + 2.0 * d.smile.abs()) as i32;
    let open = (d.open * 5.0).round() as i32;
    let at = |x: i32| { let t = (x as f32 + 0.5) / n as f32; let y = 42.0 + d.smile * 5.6 * (0.42 - t * t); if d.teeth { y + if x.rem_euclid(4) < 2 { 1.6 } else { -1.6 } } else { y } };
    if d.power > 0.05 { halo(&mut c, 26.0 - n as f32, 42.0 - open as f32, 26.0 + n as f32, 43.0 + open as f32, d.power * 0.8); }
    for x in -n..n {
        let (y, next) = (at(x).round() as i32, at((x + 1).min(n - 1)).round() as i32);
        let t = (x as f32 + 0.5) / n as f32;
        let gap = ((1.0 - t * t).max(0.0).sqrt() * open as f32).round() as i32;
        for yy in y.min(next)..=y.max(next) + 1 {
            burn(&mut c, 26 + x, yy - gap, x.abs() < n - 2 && x % 3 != 0, d.power);
            if gap > 0 { burn(&mut c, 26 + x, yy + gap, x % 3 != 0, d.power); }
        }
    }
    for x in [25 - n, 26 + n] {
        for y in at(n).round() as i32 - 1..FACE { c.over(x, y, post, 0.8); }
    }
    // water gets into it, and runs down the inside of the glass
    if d.tears > 0.05 {
        for i in 0..2 {
            let (x, long) = (if i == 0 { 12 } else { 38 }, 5.0 + 16.0 * d.tears);
            for y in 0..long as i32 { c.over(x, 30 + y, Rgb::hex(0xBFE6F6), 0.80); c.over(x + 1, 30 + y, Rgb::hex(0xE8F8FF), 0.50); }
            let q = 30 + ((st.clock * 0.5 + i as f32 * 0.4).fract() * long) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, q + dy, Rgb::hex(0xE4FAFF)); }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.0 {
        // the glass has been put in, on one side
        let left = m.seed % 2 == 1;
        visage::within(&mut c, m, &|x, y| { let x = if left { x } else { 52.0 - x }; 9.0 + 5.0 * (m.age() - 3.0) - (x - 3.0).hypot(y - 46.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5 });
    }
    c
}

// ---------------------------------------------------------------- 2 Skimmer
// A disc one could put a dinner on, eight texels and a half to the top of its head. The dust goes round in a drum of glass
// behind the head on their right, a fan under a grating on their left; the wand is folded over the back of it like the tail
// of something that stings.
pub const SKIM: f32 = 8.6;
pub static SKIM_CAST: Mould = { const G: f32 = 53.0 / SKIM; Mould {
    torso: &[[0.0, 5.0 * G, 5.0 * G, 5.0 * G], [4.0, 6.2 * G, 6.2 * G, 6.2 * G], [20.0, 6.2 * G, 6.2 * G, 6.2 * G]], arm: &[[0.0, 0.8 * G, 0.8 * G], [20.0, 0.6 * G, 0.6 * G]],
    leg: &[[0.0, 0.6 * G, 1.6 * G, 1.6 * G, 5.6 * G], [24.0, 0.6 * G, 1.6 * G, 1.6 * G, 5.6 * G], [26.0, 0.6 * G, 1.6 * G, 1.6 * G, 3.3 * G]],
    head: [6.2 * G, 3.9 * G, 6.2 * G], shoulder: 3.3 * G, hip: 1.4 * G, crotch: 0.7 * G, knee: 1.6 * G, ankle: 5.0 * G,
    joint: 0.9 * G, elbow: 3.4 * G, wrist: 5.6 * G, hand: 1.6 * G, reach: 7.2 * G, foot: [-7.4 * G, 1.4 * G], neck: 0.9 * G,
} };
const DECK: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 10 };
const JAR: Skin = Skin { x: 0, y: 20, front: 4, side: 4, rows: 6 };
const TURRET: Skin = Skin { x: 0, y: 46, front: 8, side: 8, rows: 9 };

pub fn skim(k: &mut Kit) {
    match k.seat { Seat::Head => skim_head(k), Seat::Torso => skim_body(k), _ => stock(k) }
}
fn skim_body(k: &mut Kit) {
    let u = unit(k, SKIM);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    // ---- the deck, a plate with a rolled edge, and under it a skirt of bristles, two wheels and not much daylight
    if shell::open(&k.l) {
        guts(k, v(0.0, 2.0, -0.6), v(6.4, 1.9, 7.4), on);
        k.cone(v(0.0, 0.9, 0.0), v(0.0, 0.7, 0.0), 5.6 * u, 5.6 * u, 16, Dab::Black, Dab::Black, on);
    }
    spun(k, v(0.0, 0.0, 0.0), no, DECK, &r(&[(3.34, 0.05), (3.30, 4.6), (3.05, 5.6), (2.55, 6.15), (1.30, 6.2), (0.95, 5.9)]), 20, on);
    k.cone(v(0.0, 0.98, 0.0), v(0.0, 0.80, 0.0), 5.9 * u, 5.5 * u, 20, Dab::Black, Dab::Black, on);
    for j in 0..26 {
        let dir = |j: usize| { let t = j as f32 / 26.0 * TAU; Vec3::new(t.sin(), 0.0, -t.cos()) };
        let (a, b) = (dir(j), dir(j + 1));
        let uv = k.dab(if j % 2 == 0 { Dab::Own } else { Dab::Black });
        let low = v(0.0, if j % 3 == 1 { 0.16 } else { 0.03 }, 0.0);
        k.flat([a * 5.5 * u + v(0.0, 0.98, 0.0), a * 5.9 * u + low, b * 5.9 * u + low, b * 5.5 * u + v(0.0, 0.98, 0.0)], [uv, uv + Vec2::new(0.0, 5.0), uv + Vec2::new(2.0, 5.0), uv + Vec2::new(2.0, 0.0)], a + b, on, WHITE);
    }
    for side in [-1.0f32, 1.0] {
        disc(k, v(side * 5.6, 1.6, 0.0), side, 1.55 * u, 1.1 * u, Dab::Rubber, 6, W::one(B::leg(side)[1]));
        k.hull(v(side * 5.95, 2.3, 0.0), no, &[[1.05, 0.5, 1.4, 0.0, 0.0], [0.55, 0.85, 2.0, 0.0, 0.0], [-0.55, 0.9, 2.3, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Shell, &|_| on);
        shoulder(k, side, 6.2 * u, 0.62 * u, on);
    }
    // ---- the bumper: a rubber tyre all round, held off the body by springs, so that it can say sorry to the furniture
    let gone = !there(k, 30, 0.8);
    for i in 0..20 {
        let t = |j: usize| (j as f32 / 20.0) * TAU;
        let (a, b) = (t(i), t(i + 1));
        let mid = (a + b) * 0.5;
        if mid.cos() < -0.92 || gone && (2.6..4.4).contains(&mid) { continue }
        let c = Vec3::new(mid.sin(), 0.0, -mid.cos());
        let q = Quat::from_rotation_y(-mid);
        k.block(c * 7.0 * u + v(0.0, 1.62, 0.0), v(2.28, 0.95, 0.62), q, 0.2 * u, Dab::Rubber, on);
        k.plate(c * 7.31 * u + v(0.0, 1.66, 0.0), v(2.2, 0.26, 0.08), q, Dab::Trim, on);
        if i % 5 == 2 { k.coil(c * 6.1 * u + v(0.0, 1.7, 0.0), c * 6.8 * u + v(0.0, 1.7, 0.0), 0.30 * u, 2.0, 0.11 * u, Dab::JointDark, on); }
    }
    // ---- in front, the lip it eats with, and the bar it is picked up by
    k.hull(v(0.0, 1.0, -5.2), no, &[[0.45, 2.7, 0.7, 0.0, 0.0], [0.1, 3.1, 1.1, 0.0, 0.0], [-0.42, 3.3, 1.2, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.3, Dab::Joint, &|_| on);
    k.hose(&[v(-2.2, 3.2, -4.3), v(-1.9, 4.05, -4.9), v(0.0, 4.35, -5.2), v(1.9, 4.05, -4.9), v(2.2, 3.2, -4.3)], 0.20 * u, Dab::Joint, &|_| on);
    for side in [-1.0f32, 1.0] {
        k.hub(v(side * 2.2, 3.4, -4.35), Vec3::Y, 0.42 * u, 0.3 * u, 8, Dab::Black, Dab::Black, on);
    }
    // ---- the drum of glass, let into the deck, and what goes round in it. It slides down out of the way of a larger head
    // than it was sold with
    let large = k.s.head_w > 8.0 * u;
    let (jar, turn, tall) = (v(3.3, 3.3, 3.2), W::one(B::ToeR), if large { 1.3 } else { 3.3 });
    k.lathe(jar + v(0.0, tall, 0.0), no, &r(&[(0.72, 0.5), (0.64, 1.5), (0.34, 2.10), (-0.05, 2.14)]), 12, Dab::Joint, on);
    k.lathe(jar, no, &r(&[(0.32, 2.10), (0.12, 2.36), (-0.2, 2.36)]), 12, Dab::Joint, on);
    k.plate(jar + v(0.0, tall + 0.82, 0.0), v(0.5, 0.34, 2.0), ry(38.0), Dab::Trim, on);
    k.turned(jar, no, &r(&[(tall, 1.98), (0.3, 1.98)]), 12, (JAR.x as f32, JAR.y as f32), 16.0, JAR.rows as f32, 1.0, on);
    for i in 0..3 {
        let g = (i as f32 / 3.0 + 0.09) * TAU;
        k.rod(jar + v(g.sin() * 2.12, tall, g.cos() * 2.12), jar + v(g.sin() * 2.12, 0.1, g.cos() * 2.12), 0.10 * u, Dab::Joint, on);
    }
    k.cone(jar + v(0.0, tall, 0.0), jar + v(0.0, 0.2, 0.0), 0.42 * u, 0.20 * u, 6, Dab::JointDark, Dab::JointDark, on);
    dipped(k, Seat::LegL, |k| {
        // fluff, and what was in the fluff: a button, a key, and somebody's ring
        let up = tall / 3.3;
        for i in 0..13 {
            let (t, h) = (i as f32 * 2.17, (0.42 + (i as f32 * 0.19).powf(1.5) % 2.3) * up);
            let far = 1.45 - (i as f32 * 0.53) % 0.75;
            let s = 0.30 + (i as f32 * 0.29) % 0.24;
            k.block(jar + v(t.sin() * far, h, t.cos() * far), v(s * 1.5, s, s), Quat::from_rotation_y(t) * rz(t * 40.0), s * 0.25 * u, [Dab::Second, Dab::SecondDark, Dab::Own][i % 3], turn);
        }
        k.hub(jar + v(1.35, 1.7 * up, 0.5), Vec3::new(1.0, 0.3, 0.4), 0.36 * u, 0.14 * u, 8, Dab::Trim, Dab::Trim, turn);
        hoop(k, jar + v(-0.75, 2.05 * up, -1.25), Vec3::new(0.35, 0.5, -1.0), 0.46 * u, 0.13 * u, 0.17 * u, 10, Dab::Shell, turn);
        let q = ry(70.0) * rz(35.0);
        let key = jar + v(-1.0, 1.35 * up, 1.1);
        k.plate(key, v(1.1, 0.13, 0.13), q, Dab::Joint, turn);
        hoop(k, key + q * v(-0.7, 0.0, 0.0), q * Vec3::Z, 0.28 * u, 0.12 * u, 0.13 * u, 6, Dab::Joint, turn);
    });
    // ---- the fan, under a grating
    let (fan, spin) = (v(-3.3, 3.32, 3.1), W::one(B::ToeL));
    k.lathe(fan, no, &r(&[(0.34, 1.62), (0.30, 1.98), (-0.02, 2.12)]), 12, Dab::Joint, on);
    k.hub(fan + v(0.0, 0.32, 0.0), Vec3::Y, 1.60 * u, 0.06 * u, 12, Dab::Black, Dab::Black, on);
    for i in 0..5 {
        let q = Quat::from_rotation_y(i as f32 / 5.0 * TAU);
        k.plate(fan + q * v(0.0, 0.40, 0.85), v(0.72, 0.07, 1.3), q * rz(16.0), Dab::Trim, spin);
    }
    k.hub(fan + v(0.0, 0.46, 0.0), Vec3::Y, 0.36 * u, 0.2 * u, 8, Dab::Joint, Dab::Joint, spin);
    for i in 0..3 {
        k.plate(fan + v(0.0, 0.60, 0.0), v(3.5, 0.10, 0.16), ry(60.0 * i as f32), Dab::JointDark, on);
    }
    // ---- the wand: two lengths of pipe with a knuckle between them and a flat mouth at the end. Over a head of its own it
    // is folded; whoever has been given a larger one has it trailing behind
    if there(k, 33, 0.5) {
        let (sp, ch) = (W::one(B::Spine), W::one(B::Chest));
        let (a, b, c) = if large { (v(0.0, 3.9, 5.0), v(0.0, 5.0, 8.6), v(0.0, 1.9, 12.6)) } else { (v(0.0, 3.9, 5.2), v(0.0, 8.4, 8.0), v(0.0, 11.5, 3.0)) };
        k.hub(a - v(0.0, 0.45, 0.0), Vec3::Y, 0.95 * u, 0.6 * u, 10, Dab::Joint, Dab::Joint, on);
        k.ball(a, Vec3::splat(0.70 * u), Dab::Black, on);
        k.cone(b, a, 0.42 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, sp);
        k.collar(a.lerp(b, 0.5), b - a, 0.60 * u, 0.7 * u, Dab::Shell, sp);
        k.hub(b, Vec3::X, 0.78 * u, 1.3 * u, 10, Dab::Black, Dab::Trim, sp);
        k.cone(c, b, 0.36 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, ch);
        k.collar(b.lerp(c, 0.42), c - b, 0.54 * u, 1.1 * u, Dab::Shell, ch);
        // the flat mouth, with a strip of bristle to it
        let (d, tip) = if large { (Vec3::new(0.0, -1.0, 0.45).normalize(), c) } else { (Vec3::new(0.0, -0.40, -1.0).normalize(), c) };
        let q = facing(-d, if large { Vec3::Y } else { Vec3::new(0.0, 1.0, -0.4) });
        k.ball(tip, Vec3::splat(0.52 * u), Dab::Black, ch);
        set(k, tip + d * 1.05 * u, q, |k| {
            k.hull(Vec3::ZERO, no, &[[0.8, 0.6, 0.5, 0.0, 0.0], [0.3, 1.5, 0.62, 0.0, 0.0], [-0.5, 2.7, 0.56, 0.0, 0.0], [-0.8, 2.75, 0.46, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| ch);
            k.plate(v(0.0, -0.88, 0.0), v(5.2, 0.16, 0.6), no, Dab::Joint, ch);
            for i in 0..7 { k.plate(v(-2.25 + 0.75 * i as f32, -1.12, 0.0), v(0.62, 0.42, 0.34), no, if i % 2 == 0 { Dab::Own } else { Dab::Black }, ch); }
        });
        // the hose, from the foot of it to the drum
        k.hose(&[v(0.6, 3.6, 5.2), v(1.4, 4.7, 6.2), v(2.9, tall + 4.6, 5.3), v(3.3, tall + 4.0, 3.6)], 0.34 * u, Dab::Rubber, &|_| on);
    }
    // ---- a stalk with a ball on it for a neck, and the pedal it is switched off with, which it does not care for
    k.lathe(v(0.0, 3.3, 0.35), no, &r(&[(0.42, 1.0), (0.30, 1.75), (0.0, 1.95)]), 12, Dab::Joint, on);
    let w = nape(B::Pelvis, 3.4 * u, k.s.chin);
    let top = k.s.chin - 0.1 * u;
    k.bellows(Vec3::new(0.0, top, 0.4 * u), v(0.0, 3.5, 0.4), 0.95 * u, 0.16 * u, 3, &|t| w(top + (3.5 * u - top) * t));
    k.hub(v(-3.9, 3.35, -2.0), Vec3::Y, 0.95 * u, 0.4 * u, 10, Dab::Joint, Dab::Trim, on);
    scruff(k, 0.95 * u);
}

/// A turret with one wide lens in it, a lip over that, and a feeler on top by which it knows what it will go under.
fn skim_head(k: &mut Kit) {
    let u = unit(k, 3.9);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.2 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    cuff(k, 1.05 * u, 0.5 * u, Dab::Joint);
    if shell::open(&k.l) {
        k.hub(v(0.0, 1.9, 0.3), Vec3::Y, 1.6 * u, 2.2 * u, 10, Dab::Black, Dab::JointDark, h);
        k.cog(v(0.0, 2.9, 0.4), Vec3::Y, 1.8 * u, 0.24 * u, 10, Dab::Joint, h);
        k.cable(&[v(-1.6, 1.0, -0.6), v(-2.1, 2.4, 0.6), v(0.6, 2.9, 1.8), v(1.9, 1.2, 1.0)], 0.13 * u, 0, &|_| h);
        k.cable(&[v(1.6, 1.0, -0.8), v(2.0, 2.6, 0.2), v(-0.4, 2.7, 2.0), v(-1.7, 0.9, 1.4)], 0.13 * u, 1, &|_| h);
    }
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    spun(k, v(0.0, 0.0, 0.0), no, TURRET, &r(&[(3.72, 1.7), (3.40, 2.45), (2.35, 3.0), (1.05, 3.05), (0.45, 2.55), (0.10, 1.6)]), 16, h);
    if shell::age(&k.l) < 3.3 {
        k.hub(v(0.0, 3.70, 0.0), Vec3::Y, 1.72 * u, 0.12 * u, 16, Dab::ShellLight, Dab::ShellLight, h);
    }
    k.hub(v(0.0, 0.12, 0.0), Vec3::Y, 1.62 * u, 0.16 * u, 12, Dab::Black, Dab::Black, h);
    k.lathe(v(0.0, 3.76, 0.5), no, &r(&[(0.36, 0.5), (0.28, 0.9), (0.0, 1.0)]), 10, Dab::Trim, h);
    // the eye: a wide frame of bright metal, a black gasket, the glass, and a lip over it like the peak of a cap
    set(k, v(0.0, 1.98, -2.75), no, |k| {
        let stad = |w: f32, h_: f32, a: f32, b: f32| [[a * u, w * u, h_ * u, 0.0, 0.0], [b * u, w * u, h_ * u, 0.0, 0.0]];
        k.hull(Vec3::ZERO, rx(90.0), &stad(2.75, 1.36, 0.9, -0.42), 0.62, Dab::Joint, &|_| h);
        k.hull(d(0.0, 0.0, -0.06), rx(90.0), &stad(2.50, 1.14, 0.5, -0.44), 0.62, Dab::Black, &|_| h);
        k.bulge(d(0.0, 0.0, -0.51), Vec2::new(4.70, 2.06) * u, 0.34 * u, 6);
        k.hull(d(0.0, 1.22, -0.40), rx(-7.0), &[[0.16, 2.2, 0.5, 0.0, 0.0], [0.02, 2.65, 0.78, 0.0, 0.0], [-0.16, 2.75, 0.82, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.55, Dab::Shell, &|_| h);
    });
    for side in [-1.0f32, 1.0] {
        k.boss(v(side * 3.0, 1.9, 0.6), Vec3::X * side, 1.5 * u, 1.9 * u, 0.36 * u, 0.2 * u, Dab::Joint, h);
        k.slots(v(side * 3.2, 1.9, 0.6), Vec3::Z * -side, Vec3::Y, 1.2 * u, 1.0 * u, 3, Dab::Black, h);
    }
    // (it bends when something is lower than it thought; it leans out, so as to be the first to know)
    if there(k, 5, 0.9) {
        let w = W::one(B::Ahoge);
        let a = v(-2.35, 3.05, -0.4);
        let lean = Vec3::new(-0.52, 1.0, -0.10).normalize();
        k.coil(a + lean * 0.8 * u, a, 0.17 * u, 3.0, 0.08 * u, Dab::Joint, h);
        k.hose(&[a + lean * 0.6 * u, a + lean * 1.9 * u, a + lean * 3.0 * u + d(0.0, 0.0, 0.5)], 0.07 * u, Dab::Black, &|_| w);
        k.ball(a + lean * 3.1 * u + d(0.0, 0.0, 0.55), Vec3::splat(0.24 * u), Dab::Trim, w);
    }
}

pub fn skim_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let mint = Ink::new(t.shell, Stuff::Enamel);
    let cream = Ink::new(t.second, Stuff::Enamel);
    match seat {
        Seat::Head => {
            plot(c, q, TURRET, 0.3, &|o| {
                // two tones, and a bright line between them
                Some(if (3.8..4.6).contains(&o.y) { Ink::new(t.joint, Stuff::Metal).lit(1.0) } else if o.y >= 4.6 { cream.seam(o.y - 4.4) } else { mint.seam((o.y - 1.6).abs() + 0.5) })
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, DECK, 0.35, &|o| {
                let a = o.gx as f32 / 88.0; // 0 the front .. 0.5 the back .. 1
                // the deck is divided like a cake: four seams, and a ring where the edge is rolled
                let rad = [0.13f32, 0.37, 0.63, 0.87].iter().map(|s| (a - s).abs() * 88.0 / 2.0).fold(9.0f32, f32::min);
                if o.y > 6.9 { return Some(cream.seam((o.y - 7.0).abs() + 0.3)) }
                if (6.2..=6.9).contains(&o.y) { return Some(Ink::new(t.joint, Stuff::Metal).lit(1.0)) }
                Some(patched(q, o, 7, mint.seam(if o.y > 1.6 && o.y < 5.4 { rad + 0.2 } else { 9.0 }).seam((o.y - 4.6).abs() + 0.45)))
            });
            // glass: nothing at all, but for the light on it, and a tide mark where the dust has been
            glass(c, q, JAR, 0xC4E4DE, 9);
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xC8B98E));
            paints(c, q, Seat::LegL, Stuff::Metal, Paint { shell: 0xE0B040, second: 0x9C958A, trim: 0xC8483A, joint: 0xB8BEC4, ..q.l.model().paint }, 0x6E6258);
        }
        _ => stock_paint(c, q, seat),
    }
}

/// One wide eye behind one wide glass, with a shutter above it and another below, and a row of little lamps that say how
/// full it is and, when it forgets itself, how it feels.
pub fn skim_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let glow = t.glow;
    let lid = (d.lid[0] + d.lid[1]) * 0.5;
    let (cx, cy) = (26.0 + d.gaze[0] * 8.0, 23.0 - d.gaze[1] * 4.0);
    let shade = t.shell.mix(Rgb::hex(0x3A4A48), 0.25);
    let ring = glow.mix(Rgb::hex(0x0E3A40), 0.45);
    // (glad, the lower one comes up in a bow; sorry, the upper one hangs down at its ends; angry, in the middle)
    let top = |x: f32| { let v = ((x - 26.0) / 26.0).abs(); 1.5 + 41.5 * (1.0 - lid.min(1.0)).powf(1.25) + d.slant.max(0.0) * (1.0 - v) * 15.0 - d.slant.min(0.0) * v * v * 24.0 - d.brow * 2.0 };
    let low = |x: f32| { let v = ((x - 26.0) / 26.0).abs(); 42.0 - d.squint * 11.0 - if d.merry { 24.0 * (1.0 - v * v * 1.1) } else { d.smile.max(0.0) * 9.0 * (1.0 - v * v) } };
    all(|x, y, fx, fy| {
        let (tp, lw) = (if d.merry { 10.0 } else { top(fx) }, low(fx));
        let up = fy < tp;
        if (up || fy > lw) && m.on || !m.on && !(20.0..=24.0).contains(&fy) {
            if fy > 42.0 {
                c.set(x, y, Rgb::hex(0x14181A));
                return;
            }
            // the shutters: pressed out of the same plate as the rest, with a rib across and a lip of rubber
            let edge = if m.on { if up { tp - fy } else { fy - lw } } else if fy < 20.0 { 20.0 - fy } else { fy - 24.0 };
            let col = if edge < 1.3 { Rgb::hex(0x1E2224) } else if edge < 2.6 { shade.scale(1.22) } else if (edge as i32) % 6 == 5 { shade.scale(0.80) } else { shade };
            c.set(x, y, col);
            return;
        }
        // the glass, and what is a long way behind it
        let r = visage::oval(fx - 26.0, fy - 22.0, 27.0, 21.0, 2.2);
        c.set(x, y, Rgb::hex(0x0C1214).lerp(Rgb::hex(0x1E3034), (1.0 - r).clamp(0.0, 1.0) * (0.4 + 0.6 * d.power)));
        if !m.on { return }
        let e = visage::oval(fx - cx, fy - cy, 17.5 + 2.0 * (lid - 1.0).max(0.0) * 4.0, 15.0, 2.3);
        if e < 1.0 {
            let blade = ((fy - cy).atan2(fx - cx) * 9.0 / TAU + e * 0.6).rem_euclid(1.0) < 0.14;
            let mut col = if e > 0.88 { ring } else if e > 0.72 { glow.scale(0.74) } else { glow };
            if blade && e < 0.88 { col = col.scale(0.78) }
            // the pupil lies on its side, as wide as it is dark
            let p = visage::oval(fx - cx, fy - cy, 4.0 + 7.5 * d.pupil, 4.6 + 3.0 * d.pupil, 2.0);
            if p < 1.0 { col = Rgb::hex(0x061418) } else if p < 1.25 { col = glow.mix(Rgb::WHITE, 0.45) }
            let col = col.scale(0.25 + 0.75 * d.power);
            if p < 1.0 { c.set(x, y, col) } else { lit(&mut c, x, y, col) }
        }
        // light on the front of it
        if visage::oval(fx - 12.0, fy - 10.0, 5.0, 2.6, 2.0) < 1.0 || visage::oval(fx - cx - 5.0, fy - cy - 5.0, 2.4, 1.8, 2.0) < 1.0 && e < 0.9 { c.over(x, y, Rgb::hex(0xF4FFFE), 0.88) }
    });
    // the little lamps: nine of them under the glass
    for i in -4i32..=4 {
        let v = i as f32 / 4.0;
        let y = 47.0 + (d.smile * 5.6 * (0.45 - v * v)) + if d.teeth { if i % 2 == 0 { 1.5 } else { -1.5 } } else { 0.0 };
        let tall = 1 + (d.open * 3.0 * (1.0 - v * v)).round() as i32;
        for dy in -tall..=tall {
            for dx in 0..4 {
                let (px, py) = (24 + i * 5 + dx, y as i32 + dy);
                if d.power > 0.08 { lit(&mut c, px, py, t.trim.mix(Rgb::hex(0xFFD8A0), 0.35).scale(0.35 + 0.65 * d.power)) } else { c.set(px, py, Rgb::hex(0x3A3230)) }
            }
        }
    }
    if d.tears > 0.05 {
        // it has nothing to cry with but what it has mopped up
        for i in 0..2 {
            let x = if i == 0 { 9 } else { 41 };
            for y in 26..(27.0 + 15.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0xA8DCE8), 0.85); c.over(x + 1, y, Rgb::hex(0xE4FAFF), 0.65); }
            let y = 28 + ((st.clock * 0.5 + i as f32 * 0.45).fract() * 13.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, y + dy, Rgb::hex(0xE4FAFF)); }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.0 {
        visage::within(&mut c, m, &|x, y| 8.0 + 6.0 * (m.age() - 3.0) - (x - if m.seed % 2 == 0 { 46.0 } else { 5.0 }).hypot(y - 8.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5);
    }
    c
}

// ---------------------------------------------------------------- 3 Pathfinder
// Six wheels on two bent legs a side, a box in gold foil under a table of glass, and at the front of it a mast with two eyes
// on. It was built for a place where there is nobody, and it carries that place about with it in the treads.
pub const PATH: f32 = 31.0;
pub static PATH_CAST: Mould = { const G: f32 = 53.0 / PATH; Mould {
    torso: &[[0.0, 5.0 * G, 1.4 * G, 15.0 * G], [10.0, 4.8 * G, 1.4 * G, 14.6 * G], [20.0, 4.2 * G, 1.0 * G, 14.0 * G]], arm: &[[0.0, 1.0 * G, 1.0 * G], [20.0, 0.8 * G, 0.8 * G]],
    leg: &[[0.0, 1.3 * G, 2.9 * G, 2.9 * G, 7.5 * G], [26.0, 1.3 * G, 2.9 * G, 2.9 * G, 7.5 * G]],
    head: [11.0 * G, 6.4 * G, 6.6 * G], shoulder: 11.6 * G, hip: 6.4 * G, crotch: 5.6 * G, knee: 2.9 * G, ankle: 9.667 * G,
    joint: 2.6 * G, elbow: 7.0 * G, wrist: 11.0 * G, hand: 2.6 * G, reach: 6.2 * G, foot: [-35.0 * G, 2.6 * G], neck: 1.0 * G,
} };
const FOIL: Skin = Skin { x: 0, y: 0, front: 9, side: 13, rows: 8 };
const TABLE: (i32, i32, i32, i32) = (0, 20, 12, 16);
const WING: [(i32, i32, i32, i32); 2] = [(12, 20, 6, 13), (18, 20, 6, 13)];
const EYES: Skin = Skin { x: 0, y: 46, front: 14, side: 10, rows: 9 };
const RED: u32 = 0xA85A38;

pub fn path(k: &mut Kit) {
    match k.seat { Seat::Head => path_head(k), Seat::Torso => path_body(k), _ => stock(k) }
}
/// A wheel to go where there are no roads: a hoop of tin with bars across it, on bent spokes. One can see through it.
fn tin_wheel(k: &mut Kit, c: Vec3, out: f32, r: f32, wide: f32, w: W) {
    hoop(k, c, Vec3::X, r * 0.95, r * 0.12, wide, 16, Dab::Joint, w);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        let q = Quat::from_rotation_x(a);
        // (set aslant, one way on this half of it and the other way on that)
        for s in [-1.0f32, 1.0] {
            k.plate(c + q * Vec3::new(s * wide * 0.25, r * 0.965, 0.0), Vec3::new(wide * 0.52, r * 0.085, r * 0.085), q * Quat::from_rotation_y(s * 0.34), Dab::JointDark, w);
        }
    }
    for i in 0..5 {
        let q = Quat::from_rotation_x((i as f32 + 0.5) / 5.0 * TAU);
        let x = out * wide * 0.16;
        k.plate(c + q * Vec3::new(x, r * 0.36, r * 0.07), Vec3::new(wide * 0.30, r * 0.44, r * 0.11), q * Quat::from_rotation_x(0.30), Dab::Bone, w);
        k.plate(c + q * Vec3::new(x, r * 0.68, r * 0.02), Vec3::new(wide * 0.30, r * 0.42, r * 0.11), q * Quat::from_rotation_x(-0.34), Dab::Bone, w);
    }
    k.hub(c + Vec3::X * out * wide * 0.12, Vec3::X, r * 0.27, wide * 0.62, 8, Dab::Second, Dab::JointDark, w);
}
fn path_body(k: &mut Kit) {
    let u = unit(k, PATH);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, no) = (W::one(B::Pelvis), Quat::IDENTITY);
    // ---- wheels, and the legs they stand on: a long one that rocks about the middle of the body, and a short one that
    // rocks about the end of that
    for side in [-1.0f32, 1.0] {
        let [thigh, shin, _, toe] = B::leg(side);
        let level = W::one(thigh);
        let x = side * 7.5;
        for (i, z) in [0.0f32, 7.35, 14.7].into_iter().enumerate() {
            if there(k, 40 + i as i64 + if side > 0.0 { 5 } else { 0 }, 0.35) {
                dipped(k, Seat::LegL, |k| tin_wheel(k, v(x, 2.9, z), side, 2.9 * u, 2.6 * u, W::mix(shin, toe, z / 14.7)));
            }
            // the fork that carries it, from the motor that steers it down the inside to the hub
            k.block(v(x - side * 1.55, 4.7, z), v(0.42, 4.4, 1.0), no, 0.1 * u, Dab::Shell, level);
            k.block(v(x - side * 0.8, 6.8, z), v(1.9, 0.44, 1.0), no, 0.1 * u, Dab::Shell, level);
            k.hub(v(x - side * 0.3, 7.4, z), Vec3::Y, 0.62 * u, 1.2 * u, 8, Dab::Rubber, Dab::Joint, level);
        }
        let rock = v(side * 5.6, 9.0, 4.4);
        let rear = v(side * 6.6, 7.9, 10.6);
        for (a, b, r) in [(v(x - side * 0.3, 7.9, 0.0), v(side * 6.4, 9.4, 2.2), 0.42f32), (v(side * 6.4, 9.4, 2.2), rock, 0.46), (rock, v(side * 6.4, 9.3, 7.4), 0.46), (v(side * 6.4, 9.3, 7.4), rear, 0.42), (rear, v(x - side * 0.3, 7.9, 7.35), 0.38), (rear, v(x - side * 0.3, 7.9, 14.7), 0.38)] {
            k.cone(a, b, r * u, r * u, 6, Dab::Shell, Dab::ShellDark, level);
        }
        k.knuckle(rock, Vec3::X, 0.95 * u, 1.9 * u, level);
        k.knuckle(rear, Vec3::X, 0.72 * u, 1.5 * u, level);
        k.ball(v(side * 6.4, 9.4, 2.2), Vec3::splat(0.56 * u), Dab::Joint, level);
        shoulder(k, side, 4.8 * u, 0.80 * u, on);
    }
    k.rod(v(-5.6, 9.0, 4.4), v(5.6, 9.0, 4.4), 0.45 * u, Dab::JointDark, W::one(B::ThighR));
    // ---- the box, wrapped against the cold
    if shell::open(&k.l) {
        guts(k, v(0.0, 8.6, 6.8), v(7.2, 3.8, 12.6), on);
    }
    wall(k, FOIL, &cuts(u, [[0.0, 10.9, 4.6, 0.8, 14.4, 0.5], [0.8, 10.7, 5.0, 1.2, 14.8, 0.7], [4.0, 8.6, 5.1, 1.5, 14.9, 0.8], [6.6, 7.0, 4.6, 1.2, 14.4, 0.9], [7.9, 6.3, 3.8, 0.4, 13.6, 0.8]]), [Some(Dab::SecondDark), Some(Dab::SecondDark)], on);
    // ---- the table: cells of blue glass in a frame, and a leaf at either side that stands up a little
    let far = Vec3::new(0.0, 0.0, -1.0);
    dipped(k, Seat::LegL, |k| {
        board(k, v(0.0, 11.75, 7.6), Vec3::X, far, Vec2::new(11.4, 14.4) * u, 0.5 * u, TABLE, Dab::Joint, on);
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            if !there(k, 50 + i as i64, 0.8) { continue }
            let lean = side * 14.0;
            let r = rz(lean) * Vec3::X;
            board(k, v(side * 5.95, 11.8, 7.9) + r * side * 2.1 * u, r, far, Vec2::new(4.2, 11.6) * u, 0.36 * u, WING[i], Dab::Joint, on);
            for z in [3.6f32, 8.0, 12.2] { k.hub(v(side * 5.85, 11.75, z), Vec3::Z, 0.30 * u, 1.1 * u, 6, Dab::JointDark, Dab::JointDark, on); }
        }
    });
    // ---- on it: a dish that looks for whoever sent it, a whip, a rack of what it has found, and a dial that tells the time by
    // the shadow of a pin
    if there(k, 52, 0.7) {
        let c = v(-3.2, 14.6, 11.6);
        k.cone(c, v(-3.2, 11.7, 11.6), 0.34 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, on);
        k.ball(c, Vec3::splat(0.52 * u), Dab::Rubber, on);
        let n = Vec3::new(-0.35, 0.80, 0.50).normalize();
        k.lathe(c + n * 0.55 * u, along(n), &[(0.62 * u, 2.5 * u), (0.42 * u, 2.55 * u), (0.0, 0.8 * u)], 6, Dab::Shell, on);
        k.lathe(c + n * 1.18 * u, along(n), &[(0.04 * u, 2.2 * u), (0.0, 2.2 * u)], 6, Dab::Second, on);
        k.rod(c + n * 2.6 * u, c + n * 1.0 * u, 0.14 * u, Dab::Joint, on);
        k.hub(c + n * 2.7 * u, n, 0.36 * u, 0.24 * u, 6, Dab::Trim, Dab::Trim, on);
    }
    if there(k, 53, 0.8) {
        let s = W::one(B::Chest);
        k.hub(v(4.6, 12.2, 13.8), Vec3::Y, 0.4 * u, 1.0 * u, 8, Dab::Rubber, Dab::Joint, on);
        k.hose(&[v(4.6, 12.6, 13.8), v(4.7, 17.0, 14.2), v(4.9, 21.4, 15.3)], 0.09 * u, Dab::Black, &|t| if t < 0.4 { on } else { s });
        k.wedge(v(4.86, 20.8, 15.9), v(0.10, 1.2, 1.9), rx(-8.0), Vec2::new(1.0, 0.8), Dab::Trim, s);
    }
    k.block(v(3.3, 12.3, 10.6), v(3.4, 0.9, 1.6), no, 0.16 * u, Dab::Shell, on);
    for i in 0..4 {
        let c = v(2.1 + 0.8 * i as f32, 13.2, 10.6);
        if i != 2 || there(k, 54, 0.9) {
            k.hub(c, Vec3::Y, 0.26 * u, 1.3 * u, 6, if i % 2 == 0 { Dab::Rust } else { Dab::Own }, Dab::Joint, on);
            k.hub(c + v(0.0, 0.75, 0.0), Vec3::Y, 0.32 * u, 0.3 * u, 6, Dab::Trim, Dab::Trim, on);
        }
    }
    k.hub(v(3.6, 11.95, 3.4), Vec3::Y, 0.95 * u, 0.3 * u, 10, Dab::ShellLight, Dab::ShellLight, on);
    k.wedge(v(3.6, 12.6, 3.4), v(0.12, 1.1, 0.8), no, Vec2::new(1.0, 1.7), Dab::Trim, on);
    // ---- the arm it picks things up with, held out in front as somebody holds out a hand to an animal
    let (a, b, c, d) = (v(-3.6, 8.4, -1.5), v(-4.6, 10.2, -6.2), v(-3.2, 6.0, -10.0), v(-3.0, 3.9, -10.3));
    k.block(v(-3.6, 8.4, -1.6), v(1.9, 1.9, 1.1), no, 0.3 * u, Dab::Shell, on);
    k.knuckle(a + v(0.0, 0.0, -0.7), Vec3::X, 0.72 * u, 1.7 * u, on);
    k.cone(b, a + v(0.0, 0.0, -0.7), 0.42 * u, 0.50 * u, 6, Dab::Shell, Dab::Shell, on);
    k.knuckle(b, Vec3::X, 0.66 * u, 1.5 * u, on);
    k.cone(c, b, 0.36 * u, 0.42 * u, 6, Dab::Shell, Dab::Shell, on);
    k.cable(&[a + v(0.7, 0.4, -0.8), a.lerp(b, 0.5) + v(0.5, 0.8, 0.0), b + v(0.6, 0.8, 0.0), b.lerp(c, 0.5) + v(0.5, 0.6, -0.4), c + v(0.3, 0.4, 0.0)], 0.14 * u, 2, &|_| on);
    if there(k, 55, 0.6) {
        k.hub(c.lerp(d, 0.45), Vec3::Y, 0.95 * u, 1.5 * u, 8, Dab::Second, Dab::JointDark, on);
        // four tools on it: a drill, a brush, a scoop, a glass to look through
        k.cone(d, d - v(0.0, 2.6, 0.0), 0.34 * u, 0.06 * u, 6, Dab::Joint, Dab::Joint, on);
        k.collar(d - v(0.0, 0.7, 0.0), Vec3::Y, 0.44 * u, 0.24 * u, Dab::JointDark, on);
        let e = c.lerp(d, 0.45);
        k.hub(e + v(1.2, 0.0, 0.0), Vec3::X, 0.46 * u, 0.9 * u, 8, Dab::Rubber, Dab::Own, on);
        k.hub(e + v(0.0, 0.0, -1.25), Vec3::Z, 0.52 * u, 1.0 * u, 8, Dab::JointDark, Dab::Glow, on);
        k.wedge(e + v(-1.4, -0.3, 0.0), v(1.1, 0.8, 1.2), rz(-30.0), Vec2::new(0.6, 1.0), Dab::Joint, on);
    }
    // ---- the mast, with its cables wound round it
    let (low, high) = (11.9 * u, k.s.chin);
    let w = nape(B::Pelvis, low, low + 0.8 * (high - low));
    let at = |t: f32, x: f32, z: f32| Vec3::new(x * u, low + (high - low) * t, (0.4 + 0.5 * (1.0 - t)) * u + z * u);
    k.hub(v(0.0, 12.2, 0.9), Vec3::Y, 1.7 * u, 0.7 * u, 10, Dab::Joint, Dab::JointDark, on);
    k.hub(at(0.12, 0.0, 0.0), Vec3::Y, 1.2 * u, 1.5 * u, 8, Dab::Rubber, Dab::Rubber, w(low));
    let n = 5;
    for i in 0..n {
        let t = |i: usize| 0.16 + 0.72 * i as f32 / n as f32;
        k.cone2(at(t(i + 1), 0.0, 0.0), at(t(i), 0.0, 0.0), 0.66 * u, 0.70 * u, 8, Dab::Shell, Dab::Shell, w(at(t(i + 1), 0.0, 0.0).y), w(at(t(i), 0.0, 0.0).y));
    }
    let wind: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; let g = t * 5.0 * TAU * 0.5; at(0.16 + 0.70 * t, g.sin() * 0.86, -g.cos() * 0.86) }).collect();
    k.cable(&wind, 0.15 * u, 0, &|t| w(low + (high - low) * (0.16 + 0.70 * t)));
    k.cable(&wind.iter().map(|p| Vec3::new(-p.x, p.y + 0.3 * u, 0.8 * u - p.z)).collect::<Vec<_>>(), 0.13 * u, 1, &|t| w(low + (high - low) * (0.16 + 0.70 * t)));
    k.knuckle(at(0.93, 0.0, 0.0), Vec3::X, 1.0 * u, 2.5 * u, W::one(B::Neck));
    scruff(k, 1.0 * u);
}

/// Two eyes on a bar, one for far and one for near, and under them a strip of glass with a line on it.
fn path_head(k: &mut Kit) {
    let u = unit(k, 6.4);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    cuff(k, 1.1 * u, 0.8 * u, Dab::Joint);
    k.hub(v(0.0, 0.75, 0.0), Vec3::Y, 1.5 * u, 0.7 * u, 10, Dab::Rubber, Dab::Rubber, h);
    if shell::open(&k.l) {
        k.block(v(0.0, 3.5, 0.8), d(6.6, 2.6, 2.6), no, 0.3 * u, Dab::Black, h);
        for (i, x) in [-2.6f32, 0.0, 2.6].into_iter().enumerate() {
            k.cog(v(x, 3.6, 1.0), Vec3::Z, 1.1 * u, 0.4 * u, 8, if i == 1 { Dab::Joint } else { Dab::Rust }, h);
            k.cable(&[v(x, 4.6, 0.0), v(x * 0.6, 5.0, 1.6), v(x * 1.2, 3.0, 2.3), v(x * 0.7, 1.7, 1.2)], 0.14 * u, i, &|_| h);
        }
    }
    // the bar: a flat box, wrapped at the back, with a plate over it to keep the sun off
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, EYES, &[cut(0.0, 5.4, 4.5, 1.2, 2.4, 0.5), cut(0.9, 5.1, 4.9, 1.6, 2.8, 0.6), cut(7.4, 1.7, 4.9, 1.6, 2.8, 0.6), cut(8.9, 1.1, 4.3, 1.1, 2.2, 0.6)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    k.block(v(0.0, 5.75, -0.5), d(10.4, 0.34, 5.0), rx(5.0), 0.12 * u, Dab::Shell, h);
    k.block(v(0.0, 6.2, 0.9), d(2.2, 0.9, 2.4), no, 0.24 * u, Dab::Second, h);
    k.hub(v(0.0, 6.2, -0.5), Vec3::Z, 0.40 * u, 0.7 * u, 8, Dab::JointDark, Dab::Trim, h);
    // an eye for far, long and narrow, and one for near, short and broad: a tube each, with a round glass at the end of it
    for (i, (x, y, wide, high, long)) in [(2.95f32, 4.05f32, 3.2f32, 3.0f32, 2.3f32), (-2.30, 3.75, 4.7, 4.1, 0.0)].into_iter().enumerate() {
        if i == 1 && !there(k, 3, 0.35) { continue }
        let front = -3.4 - long;
        k.block(v(x, y, -1.4), d(wide + 0.3, high + 0.2, 1.6), no, 0.3 * u, Dab::Shell, h);
        if long > 0.0 {
            k.cone(v(x, y, -1.8), v(x, y, front), 1.50 * u, 1.50 * u, 10, Dab::Shell, Dab::Shell, h);
            k.collar(v(x, y, front + 1.5), Vec3::Z, 1.66 * u, 0.5 * u, Dab::Trim, h);
        } else {
            k.block(v(x, y, -2.6), d(wide, high, 1.9), no, 0.5 * u, Dab::Shell, h);
        }
        let (gx, gy) = (wide * 0.5 - 0.42, high * 0.5 - 0.38);
        k.hull(v(x, y, front), rx(90.0), &[[0.5, gx + 0.30, gy + 0.26, 0.0, 0.0], [-0.16, gx + 0.40, gy + 0.34, 0.0, 0.0], [-0.34, gx + 0.20, gy + 0.16, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), if i == 0 { 0.56 } else { 0.40 }, Dab::Black, &|_| h);
        // (their right is the left of the picture)
        let (u0, u1) = if i == 0 { (0.0, 0.5) } else { (0.5, 1.0) };
        let n = 5;
        let at = |a: f32, b: f32| { let (p, q) = (a * 2.0 - 1.0, b * 2.0 - 1.0); v(x - p * gx, y - q * gy, front - 0.37 - 0.36 * (1.0 - p * p) * (1.0 - q * q)) };
        for a in 0..n {
            for b in 0..n {
                let (a0, a1, b0, b1) = (a as f32 / n as f32, (a + 1) as f32 / n as f32, b as f32 / n as f32, (b + 1) as f32 / n as f32);
                k.screen([at(a0, b0), at(a1, b0), at(a1, b1), at(a0, b1)], [u0 + (u1 - u0) * a0, u0 + (u1 - u0) * a1], [b0 * 0.62, b1 * 0.62]);
            }
        }
        // a flap over the broad one, that it was given against the light and has learnt to use
        if i == 1 { k.block(v(x, y + high * 0.5 + 0.12, front - 0.35), d(wide * 0.98, 0.26, 1.6), rx(-10.0), 0.08 * u, Dab::Second, h); }
    }
    // the strip
    k.block(v(0.0, 1.05, -1.75), d(7.6, 1.55, 0.8), no, 0.2 * u, Dab::Black, h);
    let p = |x: f32, y: f32| v(x, 1.05 + y, -2.18);
    k.screen([p(3.5, 0.60), p(-3.5, 0.60), p(-3.5, -0.60), p(3.5, -0.60)], [0.0, 1.0], [0.66, 1.0]);
    // what it hears with
    for side in [-1.0f32, 1.0] {
        k.hub(v(side * 5.05, 3.4, 0.5), Vec3::X, 0.85 * u, 0.5 * u, 8, Dab::JointDark, Dab::Joint, h);
        k.rod(v(side * 5.2, 3.4, 0.5), v(side * 6.0, 4.4, 1.2), 0.12 * u, Dab::Joint, h);
        k.ball(v(side * 6.0, 4.5, 1.2), Vec3::splat(0.30 * u), Dab::Rubber, h);
    }
}

pub fn path_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let red = Rgb::hex(RED);
    let old = shell::age(q.l);
    // foil, that has been crumpled once and will never lie flat again
    let foil = |x: i32, y: i32| {
        let (a, b) = ((x + y).div_euclid(3), (x - y).div_euclid(4));
        let n = hash01(q.seed ^ 0xF01, &[a as i64, b as i64]);
        Ink::new(t.second, Stuff::Metal).lit((n - 0.45) * 3.0 + if (x + y).rem_euclid(3) == 0 { 0.5 } else { 0.0 })
    };
    match seat {
        Seat::Head => {
            plot(c, q, EYES, 0.3, &|o| {
                let i = if o.face == 2 || o.y > 7.4 { foil(o.gx, o.py) } else { Ink::new(t.shell, Stuff::Enamel).seam((o.y - 0.9).abs() + 0.5) };
                if o.face % 2 == 1 && o.within(0.0, 4.0, 4.0, 1.0) > 0.0 { return Some(Ink::new(t.trim, Stuff::Enamel)) }
                Some(dusty(q, i, red, o.gx, o.py, 0.10 + 0.05 * old))
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, FOIL, 0.4, &|o| {
                // it has kept count, with the point of its own drill, along the side nobody looks at
                let (x, y) = (o.px - 3, o.py - 4);
                if o.face == 1 && (0..20).contains(&x) && (0..8).contains(&y) && y % 4 < 3 && x / 7 + y / 4 * 3 < 5 {
                    let (gx, gy) = (x % 7, y % 4);
                    if gx < 5 && (gx % 2 == 0 && gx < 7 || gy == 2 - gx / 2) { return Some(Ink::new(Rgb::hex(0x4A2E14), Stuff::Metal)) }
                }
                Some(dusty(q, foil(o.gx, o.py), red, o.gx, o.py, 0.14 + 0.05 * o.y + 0.05 * old))
            });
            // cells, with silver between them, and a gold line down each; the dust lies where the wind left it
            let cell = |x: i32, y: i32, w: i32, h: i32, k: f32| {
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                let i = if edge { Ink::new(t.joint, Stuff::Metal) } else if (x - 1) % 6 == 5 || (y - 1) % 6 == 5 { Ink::new(Rgb::hex(0x8E98AC), Stuff::Metal) } else {
                    let n = hash01(q.seed, &[(x as i64 - 1) / 6, (y as i64 - 1) / 6, w as i64]);
                    Ink::new(Rgb::hex(if (x - 1) % 6 == 2 { 0x4A6296 } else { 0x23346A }), Stuff::Glass).lit((n - 0.5) * 1.6)
                };
                dusty(q, i, red, x + w * 3, y, k + 0.30 * ((y as f32 / h as f32) - 0.35).max(0.0) + 0.05 * old)
            };
            scene(c, q, TABLE, 0.3, &|x, y| Some(cell(x, y, TABLE.2 * FINE, TABLE.3 * FINE, 0.16)));
            for r in WING { scene(c, q, r, 0.3, &|x, y| Some(cell(x, y, r.2 * FINE, r.3 * FINE, 0.12))) }
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xC8A070));
            paints(c, q, Seat::LegL, Stuff::Glass, Paint { shell: 0x23346A, second: 0xA85A38, trim: 0xD8D2C4, ..q.l.model().paint }, RED);
            // (the treads are the colour of where it has been)
            let (x, y) = bank(Seat::LegL);
            swatch(c, q, (x + 56, y), Ink::new(t.joint.scale(0.52).mix(red, 0.62), Stuff::Metal));
        }
        _ => stock_paint(c, q, seat),
    }
}

/// Two lenses with a leaf that comes down over each, and a line on a strip of glass: it goes along level when nothing is the
/// matter, as such lines do, and it is the only mouth it has.
pub fn path_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let glow = t.glow;
    let leaf = t.shell.mix(Rgb::hex(0x5A5A58), 0.35);
    all(|x, y, fx, fy| {
        if y >= 33 { c.set(x, y, Rgb::hex(0x10141A)); return }
        let i = (x >= 26) as usize;
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (hx, hy) = (13.0 + 26.0 * i as f32, 16.0);
        let (cx, cy) = (hx + d.gaze[0] * 3.4, hy - d.gaze[1] * 3.2);
        let r = visage::oval(fx - hx, fy - hy, 13.0, 16.0, 2.3);
        let lid = d.lid[i];
        let inn = -(fx - hx) * out / 13.0; // -1 the outer edge .. 1 the inner
        let top = 0.5 + 21.0 * (1.0 - lid.min(1.0)) * 1.35 + d.slant * (inn + 0.3 * d.slant.max(0.0)) * 7.0 - d.brow * 1.5;
        let low = 32.5 - d.squint * 9.0 - if d.merry { 15.0 - 0.09 * (fx - hx).powi(2) } else { d.smile.max(0.0) * 4.0 };
        let top = if d.merry { 2.0 } else { top };
        if m.on && (fy < top || fy > low) || !m.on && fy < 18.0 {
            let e = if fy > low { fy - low } else if m.on { top - fy } else { 18.0 - fy };
            c.set(x, y, if e < 1.2 { Rgb::hex(0x24262A) } else if e < 2.4 { leaf.scale(1.18) } else if (e as i32) % 5 == 4 { leaf.scale(0.84) } else { leaf });
            return;
        }
        // rings of brass and black, one inside the other, and coated glass at the bottom of them
        let mut col = if r > 1.0 { Rgb::hex(0x1A1C20) } else if r > 0.90 { t.second.scale(0.72) } else if r > 0.84 { Rgb::hex(0x16181C) } else { Rgb::hex(0x141A30).lerp(Rgb::hex(0x3A2A58), ((fy - 6.0) / 24.0).clamp(0.0, 1.0)) };
        let e = visage::oval(fx - cx, fy - cy, 7.6, 9.4, 2.1);
        let hole = 0.24 + 0.42 * d.pupil;
        if r <= 0.84 && e < 1.0 && m.on {
            let blade = ((fy - cy).atan2(fx - cx) * 6.0 / TAU + e * 0.8).rem_euclid(1.0);
            col = if e < hole { Rgb::hex(0x05070C) } else if e < hole + 0.13 { Rgb::WHITE.mix(glow, 0.3) } else if e > 0.90 { glow.scale(0.55) } else { glow.scale(if blade < 0.16 { 0.58 } else { 0.90 }) }.scale(0.25 + 0.75 * d.power);
            if e >= hole { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
        } else {
            c.set(x, y, col);
        }
        if r < 0.84 && ((fx - hx + 5.0).hypot((fy - hy + 7.0) * 0.8) < 2.1 || (fx - hx - 5.2).hypot((fy - hy - 7.4) * 0.8) < 1.2) { c.over(x, y, Rgb::hex(0xF2FAFF), 0.90) }
    });
    // the line
    let line = Rgb::hex(0xFF9A4A);
    for x in 0..FACE { if x % 6 == 0 { for y in (34..FACE).step_by(3) { c.over(x, y, Rgb::hex(0x3A4654), 0.6) } } }
    if m.on && m.charge < 0.10 {
        // what it said when it was last out there, and says again whenever it is
        visage::say(&mut c, "DARK", 27, 40, line.scale(0.55 + 4.0 * m.charge));
    } else if d.power > 0.0 {
        let mut was = None;
        for x in 2..FACE - 2 {
            let v = (x as f32 - 25.5) / 24.0;
            let env = (1.0 - v * v).max(0.0);
            let beat = if (x + 40) % 24 == 0 { -3.0 } else if (x + 40) % 24 == 1 { 2.0 } else { 0.0 };
            let y = 42.5 + d.smile * 8.0 * (0.42 - v * v) + if d.open > 0.08 { (x as f32 * 1.15).sin() * 7.0 * d.open * env } else if d.teeth { if x % 4 < 2 { 4.0 } else { -4.0 } } else { beat };
            let y = y.round().clamp(34.0, 50.0) as i32;
            let (a, b) = was.map_or((y, y), |w: i32| (w.min(y), w.max(y)));
            for yy in a..=b { lit(&mut c, x, yy, line.scale(0.35 + 0.65 * d.power)); c.over(x, yy + 1, line, 0.35); }
            was = Some(y);
        }
    }
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 6 } else { 45 };
            for y in 20..(21.0 + 11.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0xA8DCE8), 0.85); c.over(x + 1, y, Rgb::hex(0xE4FAFF), 0.65) }
            let y = 20 + ((st.clock * 0.5 + i as f32 * 0.45).fract() * 9.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { lit(&mut c, x + dx, y + dy, Rgb::hex(0xE4FAFF)); }
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    if m.age() > 3.0 {
        visage::within(&mut c, m, &|x, y| 7.0 + 6.0 * (m.age() - 3.0) - (x - if m.seed % 2 == 0 { 48.0 } else { 3.0 }).hypot(y - 24.0) + 3.0 * m.h((x / 4.0) as i64, (y / 3.0) as i64) - 1.5);
    }
    c
}

// ---------------------------------------------------------------- 4 Topiary
// A scarecrow's crossbeam on a mower. The handle is still on it that somebody used to push; the tank is full of rain; and
// what it thinks with is a flowerpot with a cage on, up which the ivy has gone.
pub const TOPI: f32 = 44.0;
pub static TOPI_CAST: Mould = { const G: f32 = 53.0 / TOPI; Mould {
    torso: &[[0.0, 2.6 * G, 2.0 * G, 2.0 * G], [2.0, 3.8 * G, 3.8 * G, 3.8 * G], [14.0, 4.2 * G, 4.2 * G, 4.2 * G], [20.0, 2.4 * G, 2.4 * G, 2.4 * G]],
    arm: &[[0.0, 1.0 * G, 1.0 * G], [9.5, 0.9 * G, 0.9 * G], [20.0, 0.8 * G, 0.8 * G]], leg: &[[0.0, 0.6 * G, 6.2 * G, 6.2 * G, 6.0 * G], [26.0, 0.6 * G, 6.2 * G, 6.2 * G, 6.0 * G]],
    head: [9.6 * G, 12.0 * G, 9.6 * G], shoulder: 27.0 * G, hip: 8.6 * G, crotch: 12.0 * G, knee: 6.2 * G, ankle: 10.0 * G,
    joint: 1.8 * G, elbow: 10.0 * G, wrist: 17.4 * G, hand: 7.6 * G, reach: 8.8 * G, foot: [9.3 * G, 1.2 * G], neck: 1.0 * G,
} };
const TANK: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 14 };
const POT: Skin = Skin { x: 0, y: 46, front: 8, side: 8, rows: 5 };

pub fn topi(k: &mut Kit) {
    match k.seat { Seat::Head => topi_head(k), Seat::Torso => topi_body(k), Seat::ArmL | Seat::ArmR => topi_arm(k), _ => stock(k) }
}
fn topi_body(k: &mut Kit) {
    let u = unit(k, TOPI);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (on, level, no) = (W::one(B::Pelvis), W::one(B::ThighR), Quat::IDENTITY);
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    // ---- the mower: two iron wheels, and a reel between them that goes round faster than they do
    for side in [-1.0f32, 1.0] {
        let w = W::one(B::leg(side)[1]);
        spoked(k, v(side * 6.0, 6.2, 0.0), side, 6.2 * u, 1.15 * u, 7, 0.16, [Dab::Shell, Dab::Shell, Dab::Trim], w);
        for i in 0..16 {
            let q = Quat::from_rotation_x((i as f32 + 0.5) / 16.0 * TAU);
            k.plate(v(side * 6.0, 6.2, 0.0) + q * v(0.0, 6.18, 0.0), v(1.1, 0.22, 0.5), q, Dab::ShellDark, w);
        }
        // the cheeks of it, cast in one with a name on them that has been painted over
        k.hull(v(side * 4.95, 4.6, -1.2), rz(90.0), &[[0.24, 2.6, 4.2, 0.0, 0.0], [-0.24, 2.6, 4.2, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.62, Dab::Shell, &|_| level);
        k.bolt(v(side * 5.25, 5.8, -1.2), Vec3::X * side, 0.36 * u, Dab::Trim, level);
    }
    k.rod(v(-6.0, 6.2, 0.0), v(6.0, 6.2, 0.0), 0.52 * u, Dab::JointDark, level);
    let (reel, turn) = (v(0.0, 3.0, -3.9), W::one(B::ToeR));
    for b in 0..5 {
        let at = |i: usize, r: f32| { let t = i as f32 / 7.0; let a = (b as f32 / 5.0 + t * 0.34) * TAU; reel + v((t - 0.5) * 9.2, a.cos() * r, a.sin() * r) };
        for i in 0..7 {
            let uv = k.dab(Dab::Joint) + Vec2::new(0.5, (i % 3) as f32 * 2.0);
            let c = [Vec2::ZERO, Vec2::new(0.0, 1.8), Vec2::new(5.8, 1.8), Vec2::new(5.8, 0.0)].map(|q| uv + q);
            let p = [at(i, 1.85), at(i + 1, 1.85), at(i + 1, 2.72), at(i, 2.72)];
            let out = (p[2] - p[0]).cross(p[3] - p[1]);
            k.flat(p, c, out, turn, WHITE);
        }
    }
    for x in [-4.5f32, -1.5, 1.5, 4.5] {
        k.hub(reel + v(x, 0.0, 0.0), Vec3::X, 0.62 * u, 0.42 * u, 8, Dab::ShellDark, Dab::ShellDark, turn);
        for i in 0..5 { let q = Quat::from_rotation_x((i as f32 / 5.0 + ((x / 9.2 + 0.5) * 0.34)) * TAU); k.plate(reel + v(x, 0.0, 0.0) + q * v(0.0, 1.2, 0.0), v(0.3, 1.7, 0.4), q, Dab::ShellDark, turn); }
    }
    k.rod(reel - v(4.9, 0.0, 0.0), reel + v(4.9, 0.0, 0.0), 0.28 * u, Dab::Joint, turn);
    k.plate(v(0.0, 0.62, -2.4), v(9.6, 0.24, 1.6), rx(10.0), Dab::Joint, level);
    // behind it a roller that lays the grass in stripes, and a basket for what comes off
    k.hub(v(0.0, 1.3, 5.6), Vec3::X, 1.25 * u, 8.8 * u, 10, Dab::Own, Dab::JointDark, level);
    for side in [-1.0f32, 1.0] { k.plate(v(side * 4.7, 2.7, 3.4), v(0.4, 0.7, 6.0), rx(-28.0), Dab::ShellDark, level); }
    if there(k, 9, 0.8) {
        k.hull(v(0.0, 4.6, 3.1), no, &[[1.9, 4.3, 2.2, 0.0, 0.0], [1.5, 4.5, 2.4, 0.0, 0.0], [-1.5, 3.9, 1.7, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.24, Dab::SecondDark, &|_| on);
        dipped(k, Seat::LegL, |k| for i in 0..12 { let t = i as f32; leaf(k, v((t * 2.7) % 7.4 - 3.7, 6.5, 1.4 + (t * 1.9) % 3.4), Vec3::new((t * 2.0).sin(), 0.5, (t * 3.1).cos()), Vec3::Y, 1.25 * u, if i % 3 == 0 { Dab::ShellLight } else { Dab::Shell }, on) });
    }
    // ---- the handle, for whoever it was: two rods, and a bar of ash that is worn thin in two places
    for side in [-1.0f32, 1.0] {
        k.cone(v(side * 3.4, 20.6, 13.0), v(side * 4.6, 6.8, 1.0), 0.30 * u, 0.36 * u, 6, Dab::Shell, Dab::Shell, on);
        k.cone(v(side * 5.6, 21.0, 13.4), v(side * 4.0, 21.0, 13.4), 0.52 * u, 0.40 * u, 8, Dab::Own, Dab::Own, on);
        k.cone(v(side * 4.0, 21.0, 13.4), v(side * 1.6, 21.0, 13.4), 0.40 * u, 0.56 * u, 8, Dab::Own, Dab::Own, on);
    }
    k.rod(v(-1.6, 21.0, 13.4), v(1.6, 21.0, 13.4), 0.56 * u, Dab::Own, on);
    k.rod(v(-3.7, 16.2, 9.2), v(3.7, 16.2, 9.2), 0.26 * u, Dab::Shell, on);
    // ---- the stem, with a scroll on either side of it
    k.cone(v(0.0, 13.2, 0.3), v(0.0, 5.6, 0.0), 0.82 * u, 1.05 * u, 8, Dab::Shell, Dab::Shell, on);
    for side in [-1.0f32, 1.0] {
        let p: Vec<Vec3> = (0..=13).map(|i| { let t = i as f32 / 13.0; let a = t * 1.45 * TAU; let q = 0.5 + 1.75 * (1.0 - t); v(side * (2.75 - a.cos() * q), 10.0 + a.sin() * q, 0.1) }).collect();
        wire(k, &p, 0.30 * u, false, Dab::Shell, &|_| on);
    }
    // ---- the tank: zinc, hooped, with a glass on the front that says how much rain there has been
    let dented = shell::open(&k.l);
    if dented {
        guts(k, v(0.0, 18.4, 0.3), v(4.6, 8.4, 4.6), on);
    }
    spun(k, v(0.0, 0.0, 0.3), no, TANK, &r(&[(25.6, 1.4), (25.0, 3.4), (24.2, 3.9), (14.2, 4.25), (13.3, 3.7), (13.0, 1.4)]), 14, on);
    for y in [23.6f32, 18.8, 14.8] { k.hub(v(0.0, y, 0.3), Vec3::Y, (4.02 + (24.2 - y) * 0.032) * u, 0.42 * u, 14, Dab::JointDark, Dab::JointDark, on); }
    dipped(k, Seat::LegL, |k| {
        k.hub(v(0.0, 18.9, -4.15), Vec3::Y, 0.34 * u, 6.0 * u, 6, Dab::Glass, Dab::Glass, on);
        k.hub(v(0.0, 17.8, -4.17), Vec3::Y, 0.36 * u, 3.6 * u, 6, Dab::Second, Dab::Second, on);
    });
    for y in [22.0f32, 15.8] { k.block(v(0.0, y, -4.1), v(1.1, 0.7, 1.0), no, 0.14 * u, Dab::Trim, on); }
    // the spout, that comes up from the foot of it and ends in a rose
    k.hose(&[v(2.2, 15.0, -2.8), v(3.0, 15.6, -5.2), v(3.2, 18.6, -7.6), v(3.3, 21.2, -9.4)], 0.46 * u, Dab::Second, &|_| on);
    k.cone(v(3.34, 22.3, -10.5), v(3.3, 21.0, -9.2), 1.25 * u, 0.5 * u, 10, Dab::Trim, Dab::Trim, on);
    k.wedge(v(2.8, 19.2, -5.6), v(0.3, 0.34, 4.6), rx(28.0), Vec2::ONE, Dab::Trim, on);
    // ---- the beam its arms hang from, tied on with wire
    k.block(v(0.0, 26.0, 0.0), v(16.4, 1.7, 1.9), rz(1.2), 0.3 * u, Dab::Own, W::one(B::Chest));
    for x in [-1.6f32, 1.6] { k.hub(v(x, 26.0, 0.0), Vec3::X, 1.32 * u, 0.5 * u, 8, Dab::Joint, Dab::Joint, W::one(B::Chest)); }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.hub(v(side * 7.5, 26.0 + side * 0.15, 0.0), Vec3::X, 1.24 * u, 0.9 * u, 8, Dab::JointDark, Dab::JointDark, W::one(B::Chest));
        if k.bare[1 + i] { let a = k.s.arm_at(side); k.socket(Vec3::new(side * (a.x - 0.4 * u), a.joint, 0.0), Vec3::new(side, -0.4, 0.0), 0.9 * u, W::one(B::Chest)); }
    }
    // ---- its own plant, that it is bringing on: a geranium in a pot, on a shelf behind, out of the wind
    if there(k, 12, 0.7) {
        k.block(v(0.0, 15.2, 6.2), v(3.6, 0.4, 3.6), no, 0.1 * u, Dab::Own, on);
        dipped(k, Seat::LegL, |k| {
            k.lathe(v(0.0, 15.4, 6.3), no, &r(&[(2.5, 1.0), (2.4, 1.4), (1.9, 1.42), (1.85, 1.18), (0.0, 0.85)]), 8, Dab::Trim, on);
            for i in 0..9 { let a = i as f32 * 2.4; let q = Vec3::new(a.sin(), 0.7 + 0.12 * i as f32, a.cos()); leaf(k, v(0.0, 17.7, 6.3) + q * 0.5 * u, q, Vec3::Y, 1.5 * u, if i % 2 == 0 { Dab::Shell } else { Dab::ShellLight }, on); }
            wire(k, &[v(0.0, 17.6, 6.3), v(0.3, 19.6, 6.5), v(0.2, 21.2, 6.6)], 0.10 * u, false, Dab::ShellDark, &|_| on);
            for i in 0..6 { let a = i as f32 * 1.05; k.block(v(0.2 + a.sin() * 0.55, 21.3 + (i % 2) as f32 * 0.4, 6.6 + a.cos() * 0.55), v(0.62, 0.55, 0.62), ry(i as f32 * 25.0), 0.1 * u, Dab::Own, on); }
        });
    }
    // ---- the neck: a wooden stake
    let w = nape(B::Chest, 26.6 * u, k.s.chin);
    let top = Vec3::new(0.0, k.s.chin - 0.1 * u, 0.4 * u);
    k.cone2(top, v(0.0, 26.6, 0.2), 0.86 * u, 1.05 * u, 8, Dab::Own, Dab::Own, w(top.y), w(26.6 * u));
    k.collar(v(0.0, 27.2, 0.2), Vec3::Y, 1.25 * u, 0.5 * u, Dab::JointDark, w(27.2 * u));
    scruff(k, 1.0 * u);
}

/// On their right a pair of hedge shears, on their left a claw, and either of them hangs from two straps and a spring.
fn topi_arm(k: &mut Kit) {
    let a = k.arm();
    let u = unit(k, TOPI);
    let [_, up, fo, ha, fi, _] = a.upper;
    let side = k.side();
    let no = Quat::IDENTITY;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.knuckle(a.shoulder, Vec3::X, 1.05 * u, 2.4 * u, W::one(up));
    let long = a.shoulder.y - a.elbow.y;
    for x in [-0.62f32, 0.62] {
        if x < 0.0 || there(k, 3, 0.6) { k.block((a.shoulder + a.elbow) * 0.5 + d(x, 0.0, 0.0), Vec3::new(0.34 * u, long - 0.4 * u, 1.15 * u), no, 0.10 * u, Dab::Shell, W::one(up)); }
    }
    k.coil(a.shoulder - Vec3::Y * long * 0.20, a.shoulder - Vec3::Y * long * 0.72, 0.40 * u, 7.0, 0.14 * u, Dab::Joint, W::one(up));
    k.rod(a.shoulder - Vec3::Y * long * 0.70, a.elbow, 0.20 * u, Dab::Joint, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 0.92 * u, 2.2 * u, W::one(fo));
    // the lower half is a tool's handle, of ash, turned, with a ferrule at either end
    let fore = a.elbow.y - a.wrist.y;
    let at = |t: f32| a.elbow - Vec3::Y * fore * t;
    k.lathe(at(1.0), no, &[(fore * 0.86, 0.52 * u), (fore * 0.70, 0.80 * u), (fore * 0.45, 0.66 * u), (fore * 0.22, 0.86 * u), (fore * 0.10, 0.70 * u)], 8, Dab::Own, W::one(fo));
    k.collar(at(0.12), Vec3::Y, 0.66 * u, 0.7 * u, Dab::Trim, W::one(fo));
    k.collar(at(0.92), Vec3::Y, 0.80 * u, 0.9 * u, Dab::Trim, W::one(fo));
    k.ball(a.wrist, Vec3::splat(0.62 * u), Dab::JointDark, W::one(ha));
    let hinge = a.wrist - Vec3::Y * a.hand * 0.5; // where a hand's fingers begin, and so what a fist will shut
    if k.made() > 0.0 {
        // the blades are longer than a hand, and lie the way a hand shuts: one of them is the hand, the other the fingers
        for (w, lean, s) in [(W::one(ha), -9.0f32, 1.0f32), (W::one(fi), 15.0, -1.0)] {
            let q = rz(side * lean);
            let z = s * 0.16;
            k.rod(hinge + q * d(side * s * -0.5, 0.0, z), a.wrist + d(side * s * 0.35, -0.3, z), 0.30 * u, Dab::Shell, w);
            set(k, hinge + d(0.0, 0.0, z), q, |k| {
                k.hull(d(0.0, -3.4, 0.0), no, &[[4.0, 0.42, 0.11, side * s * 0.2, 0.0], [2.8, 0.78, 0.13, side * s * 0.25, 0.0], [-0.8, 0.62, 0.11, side * s * 0.05, 0.0], [-3.8, 0.10, 0.05, side * s * -0.35, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.3, Dab::Joint, &|_| w);
            });
        }
        k.bolt(hinge + d(0.0, 0.0, -0.36), Vec3::NEG_Z, 0.46 * u, Dab::Trim, W::one(ha));
        k.bolt(hinge + d(0.0, 0.0, 0.36), Vec3::Z, 0.46 * u, Dab::Trim, W::one(ha));
    } else {
        k.cone(a.wrist - d(0.0, 0.2, 0.0), hinge, 0.42 * u, 0.62 * u, 8, Dab::Joint, Dab::Joint, W::one(ha));
        k.block(hinge, d(0.9, 0.7, 2.9), no, 0.16 * u, Dab::Joint, W::one(ha));
        for z in [-1.15f32, 0.0, 1.15] {
            k.hose(&[hinge + d(0.0, -0.2, z * 0.9), hinge + d(side * 0.35, -2.2, z * 1.2), hinge + d(side * 0.05, -4.0, z * 1.3), hinge + d(-side * 1.5, -4.9, z * 1.35)], 0.20 * u, Dab::Joint, &|_| W::one(fi));
        }
        // string, for tying things up kindly
        k.hub(at(0.52), Vec3::Y, 1.12 * u, 1.5 * u, 8, Dab::Second, Dab::SecondDark, W::one(fo));
        wire(k, &[at(0.5) + d(side * 1.1, 0.0, 0.0), at(0.7) + d(side * 1.35, 0.0, 0.3), at(1.0) + d(side * 1.0, -1.2, 0.2)], 0.09 * u, false, Dab::Second, &|_| W::one(fo));
    }
}

/// A flowerpot with a cage on it, and what lives in the cage.
fn topi_head(k: &mut Kit) {
    let u = unit(k, 12.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 1.15 * u, 0.8 * u, Dab::JointDark);
    spun(k, o, no, POT, &r(&[(2.9, 3.25), (2.7, 3.5), (1.8, 3.5), (1.75, 3.05), (0.3, 2.35), (0.15, 1.2)]), 12, h);
    k.hub(v(0.0, 2.75, 0.0), Vec3::Y, 3.15 * u, 0.2 * u, 12, Dab::Black, Dab::Black, h);
    if shell::open(&k.l) {
        // (what is in a pot when the pot has gone)
        k.lathe(o, no, &r(&[(2.7, 2.7), (1.4, 2.5), (0.2, 1.5)]), 9, Dab::Rust, h);
        for i in 0..7 { let g = i as f32 * 2.4; k.hose(&[v(g.sin() * 2.5, 2.2, g.cos() * 2.5), v(g.sin() * 2.7, 1.2, g.cos() * 2.4), v((g + 0.7).sin() * 1.6, 0.1, (g + 0.7).cos() * 1.6)], 0.12 * u, Dab::Own, &|_| h); }
    }
    // ---- the cage: eight ribs, three hoops, and a knob on the top to lift it by
    let egg = |t: f32, g: f32, k_: f32| { let (s, c) = ((t * 0.5 * TAU).sin(), (t * 0.5 * TAU).cos()); v(g.sin() * 4.55 * k_ * s.max(0.0).powf(0.8), 7.0 + c * 4.55 * k_, -g.cos() * 4.55 * k_ * s.max(0.0).powf(0.8)) };
    for i in 0..8 {
        let g = i as f32 / 8.0 * TAU;
        if i > 1 && i != 7 && !there(k, 20 + i as i64, 0.5) { continue }
        wire(k, &(0..=9).map(|j| egg(0.02 + 0.84 * j as f32 / 9.0, g, 1.0)).collect::<Vec<_>>(), 0.13 * u, false, Dab::JointDark, &|_| h);
    }
    for t in [0.24f32, 0.585, 0.79] {
        wire(k, &(0..16).map(|j| egg(t, j as f32 / 16.0 * TAU, 1.012)).collect::<Vec<_>>(), 0.13 * u, true, Dab::JointDark, &|_| h);
    }
    k.lathe(v(0.0, 11.4, 0.0), no, &r(&[(0.75, 0.12), (0.5, 0.42), (0.2, 0.42), (0.0, 0.8), (-0.2, 0.8)]), 8, Dab::Trim, h);
    // ---- inside it, as dark as the inside of a hedge; and in front of that, looking out, whoever it is
    let old = shell::age(&k.l);
    k.dome(v(0.0, 6.9, 0.5), Vec3::new(3.3, 3.8, 3.1) * u, no, -0.98, 0.98, 4, 8, Dab::Black, h);
    k.bulge(v(0.0, 6.55, -2.55), Vec2::new(7.3, 7.3) * u, 1.0 * u, 6);
    // ---- the ivy: up the ribs and through them, thickest at the back, and hanging down where nobody has cut it
    let keep = 1.0 - ((old - 1.6) * 0.30).clamp(0.0, 0.84);
    let green = [Dab::Shell, Dab::ShellDark, Dab::Shell, Dab::ShellLight, Dab::ShellDark];
    let n = 92;
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let (y, g) = (1.0 - 2.0 * f * 0.92, i as f32 * 2.39996);
        let s = (1.0 - y * y).max(0.0).sqrt();
        let q = Vec3::new(g.sin() * s, y, -g.cos() * s);
        // (it leaves itself a window)
        if q.z < -0.30 && (q.x * 1.02).hypot((q.y + 0.10) * 1.06) < 0.80 || hash01(k.l.seed as u64, &[i as i64, 7]) > keep { continue }
        let j = |m: i64| hash01(k.l.seed as u64 ^ 0x1EAF, &[i as i64, m]) - 0.5;
        let c = v(0.0, 7.0, 0.0) + q * (4.45 + 0.7 * j(1)) * u;
        let tip = Vec3::new(q.x * 0.55 + j(2) * 1.1, -0.85, q.z * 0.55 + j(3) * 1.1);
        leaf(k, c + Vec3::Y * 0.5 * u, tip, q + Vec3::Y * 0.35, (1.75 + 0.8 * j(4)) * u, green[i % 5], h);
    }
    // trailers: one behind and one at either side, that swing as hair does
    let trail = |k: &mut Kit, p: &[Vec3], w: &dyn Fn(f32) -> W, m: usize, off: i64| {
        wire(k, p, 0.12 * u, false, Dab::Rust, w);
        for i in 0..m {
            if hash01(k.l.seed as u64, &[off, i as i64]) > keep { continue }
            let t = (i as f32 + 0.6) / m as f32;
            let x = t * (p.len() - 1) as f32;
            let j = (x as usize).min(p.len() - 2);
            let c = p[j].lerp(p[j + 1], x - j as f32);
            let g = i as f32 * 2.2 + off as f32;
            let out = Vec3::new(g.sin(), 0.25, g.cos());
            leaf(k, c, Vec3::new(g.sin() * 0.8, -0.7, g.cos() * 0.8), out, (1.75 - 0.65 * t) * u, green[(i + off as usize) % 5], w(t));
        }
    };
    let rest = |b: B| k.rest.at(b);
    let (t1, t4) = (rest(B::Tail1), rest(B::Tail4));
    trail(k, &[v(0.4, 4.4, 4.1), Vec3::new(0.3 * u, t1.y, t1.z), Vec3::new(-0.4 * u, (t1.y + t4.y) * 0.5, t4.z + 0.3 * u), Vec3::new(0.2 * u, t4.y, t4.z)], &|t| { let x = t * 3.0; let b = [B::Head, B::Tail1, B::Tail2, B::Tail3]; let i = (x as usize).min(2); W::mix(b[i], b[i + 1], x - i as f32) }, 9, 1);
    for side in [-1.0f32, 1.0] {
        let [a, b] = if side > 0.0 { [B::LockR1, B::LockR2] } else { [B::LockL1, B::LockL2] };
        let low = if side > 0.0 { -3.4 } else { -0.8 };
        trail(k, &[v(side * 4.2, 6.2, 0.6), v(side * 4.7, 3.4, 0.4), v(side * 4.5, 0.6, 0.7), v(side * 4.9, low, 0.5)], &|t| if t < 0.4 { W::mix(B::Head, a, t / 0.4) } else { W::mix(a, b, (t - 0.4) / 0.4) }, if side > 0.0 { 8 } else { 6 }, 3 + side as i64);
    }
}

pub fn topi_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let old = shell::age(q.l);
    let n = |x: i32, y: i32, k: i64| hash01(q.seed ^ 0x70B1, &[x as i64, y as i64, k]);
    let clay = Rgb::hex(0xA85C3C);
    match seat {
        Seat::Head => {
            plot(c, q, POT, 0.5, &|o| {
                // clay, with a white bloom on it, and moss on the side that is always wet
                let i = Ink::new(clay, Stuff::Plastic).seam((o.y - 1.9).abs() + 0.4);
                Some(if n(o.gx / 2, o.py / 2, 1) < 0.10 { Ink { c: clay.mix(Rgb::hex(0xD8CFC0), 0.45), ..i } } else if o.gx > 20 && o.gx < 42 && n(o.gx / 2, o.py, 2) < 0.28 { Ink { c: Rgb::hex(0x5E7238), s: Stuff::Cloth, ..i } } else { i })
            });
            q.dabs(c, seat, Stuff::Cloth, clay);
            // (the ivy turns as it is neglected: a leaf at a time, and then all of it)
            let (x, y) = bank(seat);
            for (i, (g, d)) in [(0x4E7A34u32, 0x8A8A34u32), (0x33562A, 0x7A5A28), (0x7AA04A, 0xA8883A)].into_iter().enumerate() {
                swatch(c, q, (x + 8 * i as i32, y), Ink::new(Rgb::hex(g).mix(Rgb::hex(d), ((old - 1.2) * 0.34).clamp(0.0, 0.92)), Stuff::Cloth));
            }
        }
        Seat::Torso => {
            plot(c, q, TANK, 0.35, &|o| {
                // zinc has a grain like frost on a window
                let (a, b) = (o.gx / 3 + (o.py / 4) % 2, o.py / 4);
                let i = Ink::new(t.second, Stuff::Metal).lit((n(a, b, 3) - 0.5) * 1.5 + if o.gx % 44 == 21 { -1.0 } else { 0.0 });
                let front = (o.gx + 44) % 88 - 44;
                if shell::written("RAIN", front + 7 - 17, o.py - 13) { return Some(Ink::new(t.shell.scale(0.8), Stuff::Enamel)) }
                // and where it has stood, green to a line
                Some(if o.y > 11.0 && n(o.gx / 2, o.py, 4) < 0.10 + 0.22 * (o.y - 11.0) { Ink::new(Rgb::hex(0x64783C), Stuff::Cloth) } else { patched(q, o, TANK.rows, i) })
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x9A7448));
            q.own(c, seat, Rgb::hex(0x9A7448), Stuff::Timber);
            paints(c, q, Seat::LegL, Stuff::Cloth, Paint { shell: 0x5A8A38, second: 0x5E8E9A, trim: 0xB4643E, ..q.l.model().paint }, 0xB43A3A);
        }
        Seat::ArmL | Seat::ArmR => {
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0x9A7448));
            q.own(c, seat, Rgb::hex(0xA47C4C), Stuff::Timber);
            // (string)
            let (x, y) = bank(seat);
            for (i, up) in [(3, 0.0f32), (4, -1.4)] { swatch(c, q, (x + 8 * i, y), Ink::new(Rgb::hex(0xB8A070), Stuff::Cloth).lit(up)); }
        }
        _ => stock_paint(c, q, seat),
    }
}

/// Two lamps a long way back in a hedge. The leaves are its lids and its brows; where they part it smiles; when it is glad
/// there are flowers on it, and when it is not they are brown at the edges.
pub fn topi_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let glow = m.tints().glow;
    let old = m.age();
    // how it is doing, 0 in full leaf .. 1 dead
    let sere = ((old - 1.4) * 0.26 + (0.5 - 2.6 * m.charge).max(0.0) + (-d.smile).max(0.0) * 0.30 + 0.25 * m.dread + if m.on { 0.0 } else { 0.35 }).clamp(0.0, 1.0);
    let rage = d.slant.max(0.0) * (0.4 + 0.6 * (-d.smile).max(0.0));
    let n = |x: i32, y: i32, k: i64| m.h(x as i64 * 64 + y as i64, 700 + k);
    let dark = Rgb::hex(0x0E140C);
    all(|x, y, fx, fy| {
        // (a hedge has no edge: a leaf sticks out here, and there one is missing)
        if visage::oval(fx - 26.0, fy - 26.0, 24.0, 24.0, 2.5) < 0.94 + 0.12 * (n(x / 4, y / 4, 5) - 0.3) { c.set(x, y, dark) } else { c.put(x, y, [16, 22, 12, 1]) }
    });
    // one leaf over another, from the ground up, each hanging as it will, with a rib down it and a shadow under it
    for row in (0..10).rev() {
        for col in 0..8 {
            let j = |k: i64| n(col, row, k) - 0.5;
            let (bx, by) = (col as f32 * 7.2 - 1.0 + 3.6 * (row % 2) as f32 + j(1) * 3.6, row as f32 * 5.6 - 3.0 + j(2) * 3.0);
            let (long, a) = (9.4 + 3.4 * j(3), 1.57 + j(4) * 1.5);
            if visage::oval(bx - 26.0, by + 3.0 - 26.0, 25.0, 25.0, 2.6) > 0.98 { continue }
            let (ca, sa) = (a.cos(), a.sin());
            let base = [Rgb::hex(0x47782F), Rgb::hex(0x34602A), Rgb::hex(0x5E9240), Rgb::hex(0x3C6A2C)][(n(col, row, 6) * 3.99) as usize];
            let base = base.mix([Rgb::hex(0xA88E34), Rgb::hex(0x80592A), Rgb::hex(0x614429)][(n(col, row, 7) * 2.99) as usize], if n(col, row, 8) < sere * 1.15 { 0.9 } else { 0.12 * sere }).mix(Rgb::hex(0x8E3222), rage * 0.66 * n(col, row, 9));
            for y in (by - 6.0) as i32..(by + 14.0) as i32 {
                for x in (bx - 11.0) as i32..(bx + 12.0) as i32 {
                    let shape = |px: f32, py: f32| {
                        let (dx, dy) = (px - bx, py - by);
                        let (u, v) = ((dx * ca + dy * sa) / long, (dy * ca - dx * sa) / long);
                        if !(0.0..1.0).contains(&u) { return (-1.0, v) }
                        // (broad where it hangs, with a lobe at either side, and then to a point)
                        let w = if u < 0.30 { 0.22 + 0.9 * u } else if u < 0.44 { 0.49 - 1.5 * (u - 0.30) } else { 0.36 * (1.0 - u) / 0.56 };
                        (w - v.abs(), v)
                    };
                    let (f, v) = shape(x as f32 + 0.5, y as f32 + 0.5);
                    if f > 0.0 {
                        let col = if v.abs() < 0.055 { base.scale(1.34) } else if f < 0.09 { base.scale(0.74) } else if v < 0.0 { base.scale(1.10) } else { base.scale(0.92) };
                        c.set(x, y, col);
                    } else if shape(x as f32 - 0.7, y as f32 - 0.9).0 > 0.0 && c.get(x, y)[3] > 1 {
                        c.over(x, y, dark, 0.62);
                    }
                }
            }
        }
    }
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 10.6;
        let (cx, cy) = (home + d.gaze[0] * 2.6, 21.5 - d.gaze[1] * 2.4);
        let lid = if m.on { d.lid[i] } else { 0.86 };
        for y in 6..38 {
            for x in (home - 11.0) as i32..(home + 11.0) as i32 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = visage::oval(fx - home, fy - 21.5, 9.6, 10.4, 2.1);
                if e > 1.0 { continue }
                let inn = -(fx - home) * out / 9.6;
                // (the leaves over it have a ragged edge, the same one always)
                let rag = [0.0f32, 1.6, 2.6, 1.4, 0.2, 1.0, 2.2, 0.8][(x.rem_euclid(8)) as usize];
                let top = 11.0 + 21.0 * (1.0 - lid.min(1.0)) - 2.5 * (lid - 1.0).max(0.0) * 4.0 + d.slant * inn * 6.4 - d.brow * 1.5 + rag * (0.4 + 0.6 * (1.0 - lid).clamp(0.0, 1.0));
                let low = 31.6 - d.squint * 7.5 - if d.merry { 9.5 - 0.10 * (fx - home).powi(2) } else { d.smile.max(0.0) * 2.4 } - rag * 0.5;
                if (if d.merry { fy < 12.0 } else { fy < top }) || fy > low || lid < 0.08 && !d.merry { continue }
                let p = visage::oval(fx - cx, fy - cy, 6.4, 7.6, 2.0);
                let hole = 0.22 + 0.40 * d.pupil;
                if p >= 1.0 { c.set(x, y, dark); continue }
                // (two bulbs of old glass, with nothing behind them)
                if !m.on { c.set(x, y, if (fx - cx + 2.4).hypot(fy - cy + 3.0) < 1.4 { Rgb::hex(0x8E978A) } else if p > 0.80 { Rgb::hex(0x4E564C) } else { Rgb::hex(0x343B32) }); continue }
                let col = if p < hole { Rgb::hex(0x121A0A) } else if p < hole + 0.16 { glow.mix(Rgb::WHITE, 0.55) } else if p > 0.82 { glow.scale(0.62) } else { glow };
                let col = col.scale(0.28 + 0.72 * d.power);
                if p < hole { c.set(x, y, col) } else { lit(&mut c, x, y, col) }
                if (fx - cx + 2.6).hypot(fy - cy + 3.2) < 1.3 { lit(&mut c, x, y, Rgb::hex(0xFBFFE8)) }
            }
        }
    }
    // where they part
    let half = 8.5 + 3.0 * d.wide + 1.5 * d.smile.abs();
    for x in (26.0 - half) as i32..(26.0 + half) as i32 {
        let v = (x as f32 + 0.5 - 26.0) / half;
        let y = 40.0 + d.smile * 8.0 * (0.42 - v * v) + [0.0f32, 0.6, -0.4][(x.rem_euclid(3)) as usize];
        let open = (1.0 - v * v).max(0.0).sqrt() * (1.0 + d.open * 4.6 + if d.teeth { 1.8 } else { 0.0 });
        for yy in (y - open).round() as i32..=(y + open * 0.8).round() as i32 { c.set(x, yy, dark) }
        for (e, k) in [((y - open).round() as i32 - 1, 0.55), ((y + open * 0.8).round() as i32 + 1, 0.80)] { c.over(x, e, Rgb::hex(0xA6D468).mix(Rgb::hex(0x9A7A3A), sere), k) }
        // thorns, that nobody sees until it is hurt
        if (d.teeth || rage > 0.5) && x % 4 == 1 { for dy in 0..2 { c.set(x, (y - open).round() as i32 + dy, Rgb::hex(0xD8CC9A)); c.set(x + 1, (y + open * 0.8).round() as i32 - dy, Rgb::hex(0xC8B884)) } }
    }
    // flowers
    let glad = if m.on { ((d.smile - 0.30) * 1.7).max(d.blush).clamp(0.0, 1.0) * (1.0 - sere) } else { 0.0 };
    for (i, (x, y)) in [(7i32, 34i32), (44, 36), (40, 7), (11, 9), (26, 6), (17, 46), (36, 47)].into_iter().enumerate() {
        if glad * 7.4 <= i as f32 { continue }
        for p in 0..5 { let a = (p as f32 / 5.0 + i as f32 * 0.13) * TAU; c.disc(x as f32 + 0.5 + a.sin() * 2.2, y as f32 + 0.5 - a.cos() * 2.2, 1.55, if p % 2 == 0 { Rgb::hex(0xF8F0F4) } else { Rgb::hex(0xF0D2E0) }) }
        c.disc(x as f32 + 0.5, y as f32 + 0.5, 1.2, Rgb::hex(0xF0C040));
    }
    // dew
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 13 } else { 38 };
            let q = ((st.clock * 0.5 + i as f32 * 0.45).fract() * 15.0) as i32;
            for y in 30..(31.0 + 13.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0xB4DCE4), 0.55) }
            for (dx, dy) in [(0, 0), (-1, 1), (0, 1), (1, 1), (-1, 2), (0, 2), (1, 2), (0, 3)] { lit(&mut c, x + dx, 30 + q + dy, if dx < 0 { Rgb::WHITE } else { Rgb::hex(0xC8EEF6) }) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}
