//! Service machines on four legs: a window cleaner, a guard dog, a mule.
//!
//! They are drawn standing up, like everybody else, because that is how the bones lie: the arms are the front legs, the
//! back is behind and the belly before. When one goes down on all fours its trunk is tipped forward by a right angle and
//! neck and head are brought up again, and then what was behind it is above. A foot is drawn flat under a straight leg,
//! before as well as behind: the hand stays as level as the foot does.

use super::book::*;
use super::kit::*;
use super::misc::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---------------------------------------------------------------- 5 Pane
// All legs, and a sink plunger at the end of every one. A pail on its back, a rope that is meant to be tied to something, and
// a globe of soapy water in front with two fishing floats in it.
pub const PANE: f32 = 33.0;
pub static PANE_CAST: Mould = { const G: f32 = 53.0 / PANE; Mould {
    torso: &[[0.0, 1.8 * G, 1.2 * G, 1.2 * G], [3.0, 2.7 * G, 1.7 * G, 1.6 * G], [10.0, 2.9 * G, 1.9 * G, 1.7 * G], [17.0, 2.6 * G, 1.7 * G, 1.6 * G], [20.0, 1.8 * G, 1.2 * G, 1.2 * G]],
    arm: &[[0.0, 0.8 * G, 0.8 * G], [20.0, 0.5 * G, 0.5 * G]], leg: &[[0.0, 0.8 * G, 0.8 * G, 0.8 * G, 3.3 * G], [26.0, 0.5 * G, 0.5 * G, 0.5 * G, 3.3 * G]],
    head: [7.6 * G, 8.0 * G, 7.6 * G], shoulder: 23.2 * G, hip: 13.6 * G, crotch: 12.6 * G, knee: 7.6 * G, ankle: 1.9 * G, joint: 1.3 * G, elbow: 7.2 * G, wrist: 12.9 * G, hand: 2.0 * G, reach: 3.6 * G, foot: [4.4 * G, 4.4 * G], neck: 0.7 * G,
} };
const FLOAT: Skin = Skin { x: 0, y: 0, front: 11, side: 7, rows: 12 };
const PAIL: Skin = Skin { x: 0, y: 12, front: 9, side: 9, rows: 6 };

pub fn pane(k: &mut Kit) {
    match k.seat { Seat::Head => pane_head(k), Seat::Torso => pane_body(k), Seat::ArmL | Seat::ArmR => pane_fore(k), _ => pane_hind(k) }
}
fn pane_body(k: &mut Kit) {
    let u = unit(k, PANE);
    let (y0, no) = (k.s.shoulder - 23.2 * u, Quat::IDENTITY);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let on = W::one(B::Spine);
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    if shell::open(&k.l) {
        guts(k, v(0.0, 17.9, -0.1), Vec3::new(3.8, 6.4, 2.0) * u, on);
    }
    // ---- a shell like a swimming float, with a white belly
    let lift = |c: [Cut; 6]| cuts(u, c).map(|mut c| { c[1] += y0; c });
    wall(k, FLOAT, &lift([[0.0, 23.4, 1.5, 1.0, 1.0, 0.4], [1.2, 22.6, 2.5, 1.7, 1.6, 0.7], [4.0, 20.4, 2.9, 2.0, 1.9, 0.8], [8.0, 15.6, 2.9, 2.0, 1.9, 0.8], [10.6, 13.2, 2.4, 1.6, 1.6, 0.7], [11.9, 12.4, 1.5, 1.0, 1.0, 0.4]]), [Some(Dab::ShellLight), Some(Dab::ShellDark)], on);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
        k.boss(v(side * 2.8, 21.9, 0.0), Vec3::X * side, 2.2 * u, 2.4 * u, 0.5 * u, 0.2 * u, Dab::Second, on);
        k.boss(v(side * 2.7, 13.9, 0.0), Vec3::X * side, 2.2 * u, 2.4 * u, 0.5 * u, 0.2 * u, Dab::Second, on);
        if k.bare[1 + i] { k.socket(Vec3::new(side * 3.0 * u, a.joint, 0.0), Vec3::X * side, 0.8 * u, on); }
        if k.bare[3 + i] { k.socket(Vec3::new(side * 2.9 * u, l.hip, 0.0), Vec3::X * side, 0.8 * u, on); }
    }
    // ---- the pail, standing on its back in a ring, with a cloth over the edge and the suds up over the brim
    set(k, v(0.0, 18.6, 1.8), rx(90.0), |k| {
        let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
        hoop(k, d(0.0, 1.1, 0.0), Vec3::Y, 2.95 * u, 0.4 * u, 0.5 * u, 14, Dab::Joint, on);
        for g in [45.0f32, 135.0, 225.0, 315.0] { let q = ry(g); k.rod(q * d(0.0, 1.0, -2.7), q * d(0.0, 0.0, -2.0), 0.18 * u, Dab::Joint, on); }
        spun(k, Vec3::ZERO, no, PAIL, &r(&[(4.3, 3.15), (4.0, 3.15), (0.2, 2.35), (0.0, 1.9)]), 14, on);
        hoop(k, d(0.0, 4.35, 0.0), Vec3::Y, 3.30 * u, 0.34 * u, 0.34 * u, 14, Dab::Shell, on);
        let whole = shell::age(&k.l) < 3.3;
        if whole { k.hub(d(0.0, 3.7, 0.0), Vec3::Y, 2.95 * u, 0.2 * u, 14, Dab::Glass, Dab::ShellLight, on); }
        if whole && there(k, 3, 0.9) {
            for i in 0..13 {
                let (g, f) = (i as f32 * 2.4, (i as f32 / 13.0).sqrt());
                let s = 0.62 + 0.34 * (i as f32 * 1.7).sin();
                k.dome(d(g.sin() * f * 2.3, 4.0 + 0.7 * (1.0 - f) + 0.25 * (i % 3) as f32, g.cos() * f * 2.3), Vec3::splat(s * u), ry(g * 30.0), -0.3, 1.0, 2, 6, Dab::Second, on);
            }
        }
        // the bail, that has dropped over to one side
        wire(k, &(0..=8).map(|i| { let g = i as f32 / 8.0 * TAU * 0.5; rx(62.0) * d(g.cos() * 3.3, g.sin() * 3.6, 0.0) + d(0.0, 4.0, 0.0) }).collect::<Vec<_>>(), 0.14 * u, false, Dab::Joint, &|_| on);
        if there(k, 4, 0.8) {
            k.wedge(d(3.05, 3.0, 0.6), d(0.28, 3.2, 2.6), rz(-7.0), Vec2::new(1.0, 1.15), Dab::Trim, on);
            k.wedge(d(2.4, 4.62, 0.6), d(1.7, 0.26, 2.5), rz(4.0), Vec2::ONE, Dab::Trim, on);
        }
    });
    // ---- the rope, coiled, and its hook. There is a ring in every roof for it
    if there(k, 5, 0.7) {
        for i in 0..4 {
            let c = v(-3.35 - 0.28 * i as f32, 17.4 + 0.1 * (i % 2) as f32, 0.2);
            wire(k, &(0..12).map(|j| { let g = j as f32 / 12.0 * TAU; c + Vec3::new(0.0, g.sin() * 1.75, g.cos() * (1.15 + 0.08 * i as f32)) * u }).collect::<Vec<_>>(), 0.19 * u, true, Dab::Own, &|_| on);
        }
        k.plate(v(-3.8, 17.4, 1.3), Vec3::new(1.5, 0.7, 0.5) * u, no, Dab::Rubber, on);
        links(k, &[v(-3.9, 16.0, -0.8), v(-4.0, 15.4, -1.5), v(-4.0, 14.6, -1.9)], 0.62 * u, Dab::Joint, on);
    }
    // ---- a bottle of blue, with a trigger to it
    k.lathe(v(3.5, 17.2, 0.6), no, &r(&[(2.0, 0.32), (1.4, 0.42), (1.0, 0.85), (-1.3, 0.9), (-1.5, 0.7)]), 8, Dab::ShellLight, on);
    k.block(v(3.5, 19.6, 0.4), Vec3::new(0.6, 0.7, 1.5) * u, no, 0.14 * u, Dab::Trim, on);
    k.wedge(v(3.5, 19.0, -0.1), Vec3::new(0.3, 1.0, 0.36) * u, rx(-20.0), Vec2::ONE, Dab::Rubber, on);
    // ---- a crooked neck of blue pipe
    let w = nape(B::Spine, 22.4 * u + y0, 24.4 * u + y0);
    let top = k.s.chin;
    let p = [v(0.0, 22.6, 0.0), v(0.0, 24.0, 0.1), Vec3::new(0.0, top - 0.2 * u, 0.3 * u)];
    let (a, b) = (p[0].y, p[2].y);
    k.hose(&p, 0.72 * u, Dab::Rubber, &|t| w(a + (b - a) * t));
    for t in [0.25f32, 0.55, 0.85] { k.collar(p[0].lerp(p[2], t), Vec3::Y, 0.92 * u, 0.26 * u, Dab::Joint, w(a + (b - a) * t)); }
    scruff(k, 0.8 * u);
}

/// A plunger, standing on the ground at `c`.
fn plunger(k: &mut Kit, c: Vec3, u: f32, w: W) {
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    k.lathe(c, Quat::IDENTITY, &r(&[(2.0, 0.42), (1.75, 0.95), (1.15, 1.15), (0.85, 1.75), (0.32, 2.15), (0.0, 2.20)]), 12, Dab::Rubber, w);
    k.hub(c + Vec3::Y * 1.95 * u, Vec3::Y, 0.55 * u, 0.4 * u, 8, Dab::Joint, Dab::Joint, w);
}
fn pane_fore(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (unit(k, PANE), k.side());
    let [_, up, fo, ha, fi, _] = a.upper;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.ball(a.shoulder, Vec3::splat(1.15 * u), Dab::Shell, W::one(up));
    k.cone(a.shoulder, a.elbow, 0.46 * u, 0.40 * u, 8, Dab::Second, Dab::Second, W::one(up));
    k.collar(a.shoulder.lerp(a.elbow, 0.34), Vec3::Y, 0.60 * u, 0.5 * u, Dab::Shell, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 0.66 * u, 1.6 * u, W::one(fo));
    k.cone(a.elbow, a.wrist, 0.40 * u, 0.34 * u, 8, Dab::Second, Dab::Second, W::one(fo));
    // the air is let in and out by this
    k.cable(&[a.shoulder + d(0.0, -0.8, 0.7), a.elbow + d(side * 0.3, 0.4, 1.3), a.elbow.lerp(a.wrist, 0.5) + d(0.0, 0.0, 0.7), a.wrist + d(0.0, 0.1, 0.5)], 0.13 * u, 1, &|t| if t < 0.45 { W::one(up) } else { W::one(fo) });
    k.ball(a.wrist, Vec3::splat(0.58 * u), Dab::Shell, W::one(ha));
    plunger(k, a.wrist - Vec3::Y * a.hand, u, W::one(ha));
    // on their right a blade of rubber in a brass channel, on their left a bar in a sleeve of wool, held up off the ground
    let bar = a.wrist + d(0.0, 1.5, -1.9);
    k.hose(&[a.wrist + d(0.0, 0.2, -0.3), a.wrist + d(0.0, 0.5, -1.4), bar], 0.24 * u, Dab::Joint, &|_| W::one(ha));
    if k.made() > 0.0 {
        k.block(bar, d(5.4, 0.72, 0.62), rx(-20.0), 0.14 * u, Dab::Trim, W::one(fi));
        k.plate(bar + d(0.0, 0.62, -0.24), d(5.6, 0.82, 0.16), rx(-20.0), Dab::Black, W::one(fi));
        k.block(bar + d(0.0, -0.1, 0.1), d(1.0, 1.0, 0.9), rx(-20.0), 0.2 * u, Dab::Joint, W::one(fi));
    } else {
        for i in -3i32..=3 { k.hub(bar + d(i as f32 * 0.74, 0.12 * (i % 2) as f32, 0.0), Vec3::X, (0.86 + 0.07 * (i % 2) as f32) * u, 0.78 * u, 8, Dab::Own, Dab::Own, W::one(fi)); }
        for x in [-2.75f32, 2.75] { k.hub(bar + d(x, 0.0, 0.0), Vec3::X, 0.5 * u, 0.3 * u, 8, Dab::Shell, Dab::Shell, W::one(fi)); }
    }
}
fn pane_hind(k: &mut Kit) {
    let l = k.leg();
    let (u, side) = (unit(k, PANE), k.side());
    let [th, sh, ft, _] = l.bones;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
    let (hip, knee, ankle) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
    k.ball(hip, Vec3::splat(1.15 * u), Dab::Shell, W::one(th));
    k.cone(hip, knee, 0.46 * u, 0.40 * u, 8, Dab::Second, Dab::Second, W::one(th));
    k.collar(hip.lerp(knee, 0.34), Vec3::Y, 0.60 * u, 0.5 * u, Dab::Shell, W::one(th));
    k.knuckle(knee, Vec3::X, 0.66 * u, 1.6 * u, W::one(sh));
    k.cone(knee, ankle, 0.40 * u, 0.34 * u, 8, Dab::Second, Dab::Second, W::one(sh));
    k.cable(&[hip + d(0.0, -0.8, -0.7), knee + d(side * 0.3, 0.4, -1.3), knee.lerp(ankle, 0.5) + d(0.0, 0.0, -0.7), ankle + d(0.0, 0.1, -0.5)], 0.13 * u, 1, &|t| if t < 0.45 { W::one(th) } else { W::one(sh) });
    k.ball(ankle, Vec3::splat(0.58 * u), Dab::Shell, W::one(ft));
    plunger(k, Vec3::new(ankle.x, l.sole, 0.0), u, W::one(ft));
}

/// A globe of glass in a blue ring, a cork in the top of it.
fn pane_head(k: &mut Kit) {
    let u = unit(k, 8.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.3 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let r = |p: &[(f32, f32)]| p.iter().map(|q| (q.0 * u, q.1 * u)).collect::<Vec<_>>();
    cuff(k, 0.98 * u, 0.6 * u, Dab::Joint);
    k.lathe(o, no, &r(&[(1.5, 2.45), (1.15, 2.75), (0.75, 2.6), (0.3, 1.5), (0.1, 1.2)]), 12, Dab::Shell, h);
    for i in 0..4 { let g = (i as f32 + 0.5) / 4.0 * TAU; k.block(v(g.sin() * 2.62, 1.55, -g.cos() * 2.62), Vec3::new(0.7, 0.9, 0.3) * u, Quat::from_rotation_y(-g), 0.1 * u, Dab::Joint, h); }
    // (what is painted on the front of it is painted all through it: seen from behind there is as much water, and nobody)
    let (c, rad) = (v(0.0, 4.35, 0.0), 3.55f32);
    let (rows, cols) = (8usize, 14usize);
    let at = |i: usize, j: usize| { let (a, g) = (i as f32 / rows as f32 * 0.5 * TAU, (j as f32 / cols as f32 - 0.25) * TAU); Vec3::new(-a.sin() * g.cos(), a.cos(), a.sin() * g.sin()) };
    let n = crate::body::face::FACE as f32;
    for i in 0..rows {
        for j in 0..cols {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let m = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            let uv = q.map(|p| Vec2::new((if m.z < 0.05 { 0.5 - p.x * 0.5 } else { 0.062 + 0.058 * p.x }).clamp(0.002, 0.998) * n, (0.5 - p.y * 0.5).clamp(0.002, 0.998) * n));
            let p = q.map(|p| c + p * rad * u);
            let s = [0, 1, 2, 3].map(|e| V { p: p[e], uv: uv[e], w: h, c: WHITE });
            if (p[2] - p[0]).cross(p[3] - p[1]).dot(m) >= 0.0 { k.f.quad(s[0], s[1], s[2], s[3]) } else { k.f.quad(s[3], s[2], s[1], s[0]) }
        }
    }
    // the brass round its neck, the cork, and a hook to hang it up by, from when there was only the one
    hoop(k, v(0.0, 7.75, 0.0), Vec3::Y, 1.15 * u, 0.3 * u, 0.4 * u, 10, Dab::Trim, h);
    k.lathe(v(0.0, 7.75, 0.0), no, &r(&[(0.85, 0.75), (0.8, 0.82), (-0.2, 0.7)]), 8, Dab::Own, h);
    wire(k, &(0..=6).map(|i| { let g = i as f32 / 6.0 * TAU * 0.5; v(g.cos() * 0.62, 8.5 + g.sin() * 0.85, 0.0) }).collect::<Vec<_>>(), 0.10 * u, false, Dab::Joint, &|_| h);
}

pub fn pane_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let blue = Ink::new(t.shell, Stuff::Plastic);
    let white = Ink::new(t.second, Stuff::Plastic);
    match seat {
        Seat::Torso => {
            plot(c, q, FLOAT, 0.35, &|o| {
                if o.face == 0 { return Some(white.seam((o.y - 6.0).abs() + 0.4)) }
                if o.face == 2 { return Some(blue.seam((o.x.abs() - 3.6).abs() + 0.3)) }
                Some(patched(q, o, FLOAT.rows, blue.seam((o.half - o.x.abs()) + 0.4)))
            });
            plot(c, q, PAIL, 0.5, &|o| {
                // enamel: white, a blue band, and chipped at the foot
                let i = if (1.0..2.0).contains(&o.y) { blue } else { white };
                Some(if o.y > 4.8 && hash01(q.seed ^ 0x9A, &[o.gx as i64 / 2, o.py as i64]) < 0.30 { Ink::new(Rgb::hex(0x3A3C40), Stuff::Metal) } else { i }.seam((o.y - 5.6).abs() + 0.3))
            });
            q.dabs(c, seat, Stuff::Plastic, Rgb::hex(0xD87830));
        }
        Seat::Head => {
            q.dabs(c, seat, Stuff::Plastic, Rgb::hex(0xB08A5E));
        }
        // (the wool)
        _ => q.dabs(c, seat, Stuff::Plastic, Rgb::hex(0xE4CF86)),
    }
}

/// Two floats, red above and white below, on the water; and how much water there is under them is how it is. Glad, it is
/// nearly up to the cork. It does not know that one can see this.
pub fn pane_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let old = m.age();
    let leak = if old > 3.0 { 6.0 * (old - 3.0) } else { 0.0 };
    let fear = ((d.lid[0] + d.lid[1]) * 0.5 - 1.05).max(0.0) * 5.0;
    let rage = d.slant.max(0.0);
    let level = (25.0 - d.smile * 10.5 - 4.0 * d.blush + fear * 6.0 + 3.0 * (1.0 - d.power) + leak).clamp(11.0, 39.0);
    let level = if m.on { level } else { 29.0 + leak };
    // how the top of it lies: up at the rim when it is glad, down when not; aslant in a temper, and it shivers
    let top = |x: f32| {
        let u = (x - 26.0) / 26.0;
        level - d.smile * 3.4 * u * u + if m.on { rage * u * 6.5 + fear * (x * 1.35).sin() * 1.6 } else { 0.0 }
    };
    let deep = Rgb::hex(0x2E6E9E);
    let pale = Rgb::hex(0xA8E2EE);
    let murk = Rgb::hex(0x5E6A62);
    let cloud = ((1.0 - d.power) * 0.75 + 0.10 * old).clamp(0.0, 0.85);
    all(|x, y, fx, fy| {
        let r = (fx - 26.0).hypot(fy - 26.0) / 26.0;
        let s = fy - top(fx);
        if s < 0.0 {
            // nothing, but for the light on the glass: a window in it, that is somebody else's
            let pane_ = (8.0..19.0).contains(&fx) && (7.0..19.0).contains(&fy) && (fx + fy * 0.22 - 15.4).abs() > 0.9 && (fy - 13.0).abs() > 0.8 && (0.62..0.93).contains(&r);
            // (of the back of it there are six columns, and so one of them is a broad light already)
            let behind = r > 1.02 && x == 4 && (3..10).contains(&y) && y != 6;
            if pane_ { c.put(x, y, [236, 250, 255, 255]) } else if r < 0.985 && r > 0.93 && fy < 13.0 && (y + x / 2) % 7 < 5 || behind { c.put(x, y, [198, 226, 234, 255]) } else { c.put(x, y, [200, 226, 232, 1]) }
            return;
        }
        // water, lighter where the lamp in the foot of it is, and a skin of soap on top
        let v = ((fy - level) / (50.0 - level).max(6.0)).clamp(0.0, 1.0);
        let col = pale.lerp(deep, (v * 1.5).min(1.0)).lerp(Rgb::hex(0x7CD0E8), ((v - 0.62) * 1.7 * d.power).clamp(0.0, 0.8));
        let col = col.lerp(murk, cloud).mix(Rgb::hex(0xB87A80), rage * 0.35);
        let col = if m.h(x as i64 / 3, y as i64 / 2) < 0.12 { col.scale(1.07) } else { col };
        if m.on && v > 0.72 { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
        if r > 0.93 { c.over(x, y, Rgb::hex(0x1E4A6A), 0.45) }
        if (fx - 41.0).hypot(fy - 39.0) < 2.2 && r < 0.9 { c.over(x, y, Rgb::hex(0xF0FCFF), 0.62) }
    });
    // the suds, more of them the more it is stirred
    let n = (7.0 + 9.0 * rage + 5.0 * d.smile.max(0.0)) as i64;
    for i in 0..n {
        let x = 3.0 + 46.0 * m.h(i, 801);
        let r = 1.1 + 1.7 * m.h(i, 802) + 1.2 * rage;
        let y = top(x) - r * 0.35 - 2.4 * rage * m.h(i, 803);
        if (x - 26.0).hypot(y - 26.0) < 24.6 { c.disc(x, y, r, Rgb::hex(0xEEF8FA)); c.disc(x + 0.5, y + 0.5, (r - 1.0).max(0.0), Rgb::hex(0xCDE6EE)); }
    }
    // the floats
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let cx = 26.0 + out * 10.4;
        let cy = (top(cx) + 0.8 - 1.2 * d.brow).clamp(13.0, 39.5);
        let rad = 8.2;
        let lid = d.lid[i];
        for y in (cy - rad - 1.0) as i32..=(cy + rad + 1.0) as i32 {
            for x in (cx - rad - 1.0) as i32..=(cx + rad + 1.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let r = px.hypot(py) / rad;
                if r > 1.0 || (px + cx - 26.0).hypot(py + cy - 26.0) > 25.0 { continue }
                let inn = -px * out / rad;
                // the red half of it comes down over the white; and off, it has rolled over
                let red = if m.on { py < -3.4 + 9.6 * (1.0 - lid.min(1.0)) * 1.05 - (lid - 1.0).max(0.0) * 9.0 + d.slant * inn * 4.0 } else { py + px * 0.5 * out > -1.0 };
                let red = if d.merry { py < -4.2 } else { red };
                let mut col = if red { Rgb::hex(0xD2402E) } else { Rgb::hex(0xF4F2EA) };
                if m.on && !red {
                    let (gx, gy) = (px - d.gaze[0] * 2.7, py - 0.9 + d.gaze[1] * 2.4);
                    let e = gx.hypot(gy);
                    // (the hole the line goes through, with a brass eye let into it)
                    let hole = 1.3 + 1.7 * d.pupil;
                    if d.merry { if (py - 0.4 - 0.085 * px * px + 1.6).abs() < 1.1 && px.abs() < 5.6 { col = Rgb::hex(0x16202A) } }
                    else if e < hole { col = Rgb::hex(0x0E1218) } else if e < hole + 1.25 { col = Rgb::hex(if gy < 0.0 { 0xD8B060 } else { 0x8E6A2E }) }
                    if py > 7.8 * (1.0 - d.squint) + 0.6 { col = deep.lerp(pale, 0.5) }
                }
                let shade = 1.0 - 0.34 * ((px * 0.5 + py) / rad).max(0.0).powi(2) + if (px + 3.2).hypot(py + 5.0) < 1.6 { 0.16 } else { 0.0 };
                let mut col = col.scale(shade.min(1.16));
                if r > 0.88 { col = col.scale(0.70) }
                // (half of it is under water)
                if py + cy > top(px + cx) + 5.6 { col = col.lerp(deep, 0.42) }
                c.set(x, y, col);
            }
        }
    }
    // a string of bubbles for a mouth, and when it speaks a large one
    let my = (top(26.0) + 13.0).min(45.0);
    let half = 7.0 + 2.6 * d.wide + 1.5 * d.smile.abs();
    if d.power > 0.0 {
        let open = d.open * 4.6;
        if open > 0.8 {
            for y in (my - open - 1.0) as i32..=(my + open + 1.0) as i32 {
                for x in (26.0 - half) as i32..=(26.0 + half) as i32 {
                    let e = visage::oval(x as f32 + 0.5 - 26.0, y as f32 + 0.5 - my, half * 0.72, open, 2.0);
                    if e < 0.72 { c.set(x, y, Rgb::hex(0x163A56)) } else if e < 1.0 { c.set(x, y, Rgb::hex(0xEAF9FC)) }
                }
            }
        } else {
            let n = 5;
            for i in 0..n {
                let v = (i as f32 / (n - 1) as f32) * 2.0 - 1.0;
                let y = my + d.smile * 6.0 * (0.42 - v * v) + if d.teeth { if i % 2 == 0 { 1.8 } else { -1.8 } } else { 0.0 };
                let (x, r) = (26.0 + v * (half + 1.0), 2.1 - 0.45 * v.abs());
                c.disc(x, y, r, Rgb::hex(0xDDF3F8));
                c.disc(x + 0.2, y + 0.2, r - 0.95, deep.lerp(pale, 0.45));
                c.set((x - 1.0) as i32, (y - 1.0) as i32, Rgb::WHITE);
            }
        }
        // and some that go up
        for i in 0..4i64 {
            let (x, y) = (8.0 + 36.0 * m.h(i, 811), level + 6.0 + (44.0 - level) * m.h(i, 812));
            if (x - 26.0).hypot(y - 26.0) < 22.0 { c.over(x as i32, y as i32, Rgb::hex(0xE4F8FC), 0.8); }
        }
    }
    // it comes out as damp, on the outside
    if d.tears > 0.05 {
        for i in 0..4 {
            let x = [9, 17, 34, 43][i];
            let q = ((st.clock * 0.4 + i as f32 * 0.27).fract() * 20.0) as i32;
            for y in 8..(9.0 + 26.0 * d.tears) as i32 { if y % 5 != 4 { c.over(x, y, Rgb::hex(0xDCF2F8), 0.70) } }
            for (dx, dy) in [(0, 0), (-1, 1), (0, 1), (1, 1), (-1, 2), (0, 2), (1, 2), (0, 3)] { c.set(x + dx, 10 + q + dy, Rgb::hex(if dx < 0 { 0xFFFFFF } else { 0xC4E8F2 })) }
        }
    }
    let clear: Vec<bool> = c.px.iter().map(|p| p[3] < 8).collect();
    visage::wear(&mut c, m, st, old > 1.4);
    // (nothing sticks to a place where there is nothing; but a crack is a crack)
    for (p, e) in c.px.iter_mut().zip(clear) { if e && old < 3.0 && p[3] > 8 && (p[0] as i32 + p[1] as i32 + p[2] as i32) > 200 { *p = [200, 226, 232, 1] } }
    c
}

// ---------------------------------------------------------------- 6 Mutt
// Boiler plate, and springs where a dog has muscle. It is drawn standing up, as they all are, so its back is behind it and
// its belly before; when it goes down on all fours the one is over it and the other under.
pub static MUTT_CAST: Mould = Mould {
    torso: &[[0.0, 2.8, 2.6, 2.6], [1.6, 4.0, 4.4, 3.5], [5.0, 4.4, 5.4, 3.8], [9.0, 3.9, 4.8, 3.6], [10.4, 3.0, 3.4, 3.0], [10.8, 2.2, 2.2, 2.2], [14.0, 2.2, 2.0, 2.2], [14.4, 3.0, 2.8, 3.0], [16.4, 3.6, 3.0, 3.6], [20.0, 2.8, 2.0, 2.9]],
    arm: &[[0.0, 1.7, 1.9], [4.0, 1.5, 1.7], [9.5, 1.1, 1.3], [13.0, 1.3, 1.5], [18.0, 1.0, 1.1], [20.0, 0.9, 1.0]],
    leg: &[[0.0, 1.8, 2.6, 2.8, 3.9], [5.0, 1.7, 2.3, 2.6, 3.9], [12.5, 1.2, 1.5, 1.5, 3.9], [18.0, 1.0, 1.2, 1.3, 3.9], [26.0, 0.8, 0.9, 0.9, 3.9]],
    head: [9.0, 10.5, 12.0], shoulder: 38.0, hip: 19.0, crotch: 17.4, knee: 12.6, ankle: 6.0, joint: 2.2, elbow: 10.4, wrist: 17.8, hand: 3.2, reach: 5.0, foot: [5.2, 3.2], neck: 2.0,
};
const HIDE: Skin = Skin { x: 0, y: 0, front: 7, side: 15, rows: 12 };
const RUMP: Skin = Skin { x: 0, y: 12, front: 7, side: 15, rows: 8 };
const SKULL: Skin = Skin { x: 0, y: 46, front: 12, side: 12, rows: 9 };

pub fn mutt(k: &mut Kit) {
    match k.seat { Seat::Head => mutt_head(k), Seat::Torso => mutt_body(k), Seat::ArmL | Seat::ArmR => mutt_fore(k), _ => mutt_hind(k) }
}
fn mutt_body(k: &mut Kit) {
    let u = k.k;
    let (y0, no) = (k.s.shoulder - 38.0 * u, Quat::IDENTITY);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let (ch, pe) = (W::one(B::Chest), W::one(B::Pelvis));
    let open = shell::open(&k.l);
    if open {
        guts(k, v(0.0, 32.4, -0.4), Vec3::new(5.4, 7.6, 5.4) * u, ch);
        guts(k, v(0.0, 20.0, 0.4), Vec3::new(4.4, 3.6, 3.6) * u, pe);
    }
    // ---- the chest, deep and riveted; and the rump, which is a smaller one of the same
    let lift = |c: [Cut; 6]| cuts(u, c).map(|mut c| { c[1] += y0; c });
    wall(k, HIDE, &lift([[0.0, 38.4, 2.4, 2.2, 2.2, 0.7], [1.0, 37.6, 3.6, 3.6, 3.2, 1.0], [3.4, 35.2, 4.3, 5.0, 3.8, 1.2], [6.6, 32.0, 4.5, 5.5, 3.9, 1.2], [10.6, 28.4, 3.9, 4.6, 3.6, 1.1], [11.9, 27.6, 3.0, 3.6, 3.0, 0.9]]), [Some(Dab::ShellLight), Some(Dab::Black)], ch);
    wall(k, RUMP, &lift([[0.0, 23.2, 2.5, 2.3, 2.6, 0.7], [1.0, 22.6, 3.3, 3.0, 3.4, 1.0], [3.2, 20.6, 3.7, 3.2, 3.8, 1.1], [5.6, 18.4, 3.6, 2.8, 3.7, 1.1], [7.0, 17.0, 3.0, 2.2, 3.2, 0.9], [7.9, 16.4, 2.0, 1.4, 2.4, 0.6]]), [Some(Dab::Black), Some(Dab::ShellDark)], pe);
    // ---- between them it bends: pleated rubber, a spring down either side, and the ridge of its back in five plates
    let (a, b) = (v(0.0, 28.4, 0.1), v(0.0, 22.4, 0.2));
    let mid = |t: f32| W::mix(B::Chest, B::Pelvis, t * t * (3.0 - 2.0 * t));
    k.bellows(a, b, 2.35 * u, 0.36 * u, 7, &|t| mid(t));
    for side in [-1.0f32, 1.0] {
        spring(k, v(side * 2.7, 28.6, -1.2), v(side * 2.5, 22.2, -0.6), 0.55 * u, 7.0, 0.15 * u, Dab::Bone, ch, pe);
    }
    for i in 0..6 {
        let (y, w) = (35.6 - 2.95 * i as f32, if i < 3 { ch } else if i == 3 { mid(0.55) } else { pe });
        let z = [4.0f32, 4.2, 4.0, 3.2, 3.7, 4.1][i];
        if !there(k, 10 + i as i64, 0.55) { continue }
        k.hull(v(0.0, y, z), rx(90.0) * rx(-9.0), &[[0.85, 0.24, 0.9, 0.0, 0.3], [0.2, 0.8, 1.45, 0.0, 0.0], [-0.4, 1.05, 1.55, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.4, if i == 3 { Dab::Second } else { Dab::ShellDark }, &|_| w);
    }
    // bolts along the seams, where a hand would stroke it
    for side in [-1.0f32, 1.0] {
        for y in [36.6f32, 34.0, 31.4, 28.9] { k.bolt(v(side * (4.05 - (y - 32.4).abs() * 0.10), y, 2.9), Vec3::new(side, 0.0, 0.5), 0.30 * u, Dab::Joint, ch); }
        k.boss(v(side * 3.9, 35.8, 0.2), Vec3::X * side, 4.4 * u, 4.6 * u, 0.7 * u, 0.3 * u, Dab::Second, ch);
        k.boss(v(side * 3.2, 19.2, 0.4), Vec3::X * side, 3.8 * u, 4.4 * u, 0.7 * u, 0.3 * u, Dab::Second, pe);
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
        if k.bare[1 + i] { k.socket(Vec3::new(side * 4.2 * u, a.joint, 0.0), Vec3::X * side, 1.2 * u, ch); }
        if k.bare[3 + i] { k.socket(Vec3::new(side * 3.5 * u, l.hip, 0.2 * u), Vec3::X * side, 1.2 * u, pe); }
    }
    // ---- what is left of a tail
    if !k.free {
        let p = [v(0.0, 17.2, 2.4), v(0.0, 15.4, 3.2), v(0.0, 14.4, 4.7), v(0.0, 14.2, 6.2)];
        k.hose(&p, 0.40 * u, Dab::Rubber, &|_| pe);
        k.hub(p[3], Vec3::Z, 0.56 * u, 0.7 * u, 8, Dab::Joint, Dab::Joint, pe);
    }
    // ---- the neck: a spring round a hose; and the collar, with as much of its chain as was not cut
    let (low, high) = (37.4 * u + y0, k.s.chin);
    let w = nape(B::Chest, low - 1.2 * u, low + 2.4 * u);
    let top = Vec3::new(0.0, high + 0.2 * u, 0.4 * u);
    k.bellows(top, v(0.0, 37.2, 0.3), 1.75 * u, 0.30 * u, 6, &|t| w(top.y + (37.2 * u + y0 - top.y) * t));
    let (q, m) = (along(top - v(0.0, 37.2, 0.3)), 26);
    let s: Vec<Vec3> = (0..=m).map(|i| { let t = i as f32 / m as f32; let g = t * 3.2 * TAU; v(0.0, 37.6, 0.3).lerp(top, t) + q * Vec3::new(g.sin() * 2.2 * u, 0.0, g.cos() * 2.2 * u) }).collect();
    wire(k, &s, 0.26 * u, false, Dab::Bone, &|t| w(low + (top.y - low) * t));
    let c = v(0.0, 39.3, 0.3);
    if k.free {
        scruff(k, 1.5 * u);
        return;
    }
    hoop(k, c, Vec3::new(0.0, 1.0, -0.10), 3.0 * u, 0.42 * u, 1.3 * u, 14, Dab::Trim, W::one(B::Neck));
    for i in 0..7 { let g = (i as f32 + 0.5) / 7.0 * TAU; k.bolt(c + Vec3::new(g.sin() * 3.0, 0.0, -g.cos() * 3.0) * u, Vec3::new(g.sin(), 0.0, -g.cos()), 0.42 * u, Dab::Joint, W::one(B::Neck)); }
    k.block(c + Vec3::new(0.0, -0.1, -3.2) * u, Vec3::new(1.3, 1.5, 0.4) * u, no, 0.1 * u, Dab::Joint, W::one(B::Neck));
    links(k, &[c + Vec3::new(0.0, -0.4, -3.5) * u, c + Vec3::new(0.15, -1.4, -4.2) * u, c + Vec3::new(0.0, -2.0, -5.0) * u, c + Vec3::new(0.2, -2.3, -6.1) * u], 0.95 * u, Dab::JointDark, W::one(B::Neck));
    scruff(k, 1.5 * u);
}

/// A leg in front: a disc at the shoulder, a strut in a spring, a guard down the shin, and four claws.
fn mutt_fore(k: &mut Kit) {
    let a = k.arm();
    let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
    let [_, up, fo, ha, fi, _] = a.upper;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.lathe(a.shoulder + d(side * 0.2, 0.0, 0.0), rz(-90.0 * side), &[(1.0 * u, 1.5 * u), (0.7 * u, 2.3 * u), (-0.6 * u, 2.4 * u)], 10, Dab::Shell, W::one(up));
    k.hub(a.shoulder + d(side * 1.25, 0.0, 0.0), Vec3::X, 0.62 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, W::one(up));
    let (p, q) = (a.shoulder - d(0.0, 1.6, 0.0), a.elbow + d(0.0, 0.8, 0.0));
    k.piston(p, q, 0.62 * u, W::one(up), W::one(up));
    spring(k, p - d(0.0, 0.2, 0.0), q, 1.15 * u, 4.5, 0.22 * u, Dab::Bone, W::one(up), W::one(up));
    k.wedge(a.shoulder.lerp(a.elbow, 0.52) + d(side * 1.45, 0.0, 0.0), Vec3::new(0.34 * u, (p.y - q.y) * 0.92, 2.6 * u), no, Vec2::new(1.0, 0.66), Dab::Shell, W::one(up));
    k.knuckle(a.elbow, Vec3::X, 1.05 * u, 2.5 * u, W::one(fo));
    k.hull(a.elbow + d(0.0, 0.1, 1.2), rx(-20.0), &[[0.9, 0.3, 0.3, 0.0, 0.0], [0.0, 0.7, 0.8, 0.0, 0.0], [-1.0, 0.5, 0.5, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.4, Dab::ShellDark, &|_| W::one(fo));
    let long = a.elbow.y - a.wrist.y;
    let m = a.wrist + d(0.0, 0.2, 0.0);
    k.cone(a.elbow - d(0.0, 0.7, 0.0), m, 0.52 * u, 0.46 * u, 8, Dab::JointDark, Dab::JointDark, W::one(fo));
    k.hull(m, no, &[[long * 0.78 / u, 1.05, 1.15, 0.0, -0.25], [long * 0.62 / u, 1.35, 1.40, 0.0, -0.35], [long * 0.16 / u, 1.10, 1.15, 0.0, -0.30], [0.35, 0.90, 0.95, 0.0, -0.20]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| W::one(fo));
    for y in [0.66f32, 0.24] { k.bolt(m + d(0.0, long * y / u, -1.55), Vec3::NEG_Z, 0.26 * u, Dab::Joint, W::one(fo)); }
    k.hub(a.wrist, Vec3::X, 0.78 * u, 1.9 * u, 8, Dab::Rubber, Dab::JointDark, W::one(ha));
    paw(k, a.wrist - Vec3::Y * a.hand, a.hand, W::one(ha), W::one(fi));
}
/// An iron foot, standing at `c`: a pad, a block over it, four toes and what is at the end of a toe.
fn paw(k: &mut Kit, c: Vec3, high: f32, w: W, toes: W) {
    let u = k.k;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    k.hull(c, Quat::IDENTITY, &[[high / u - 0.3, 0.8, 0.9, 0.0, 0.2], [1.5, 1.35, 1.6, 0.0, -0.3], [0.5, 1.5, 2.0, 0.0, -0.5]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| w);
    k.hull(c, Quat::IDENTITY, &[[0.5, 1.55, 2.0, 0.0, -0.5], [0.0, 1.45, 1.9, 0.0, -0.5]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Rubber, &|_| w);
    for x in [-1.08f32, -0.36, 0.36, 1.08] {
        let z = -2.6 + x.abs() * 0.35;
        k.block(c + d(x, 0.75, z), d(0.62, 1.2, 1.5), rx(8.0), 0.16 * u, Dab::ShellDark, toes);
        k.wedge(c + d(x, 0.42, z - 1.05), d(0.30, 1.0, 0.34), rx(58.0), Vec2::new(0.25, 0.25), Dab::Joint, toes);
    }
}
fn mutt_hind(k: &mut Kit) {
    let l = k.leg();
    let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
    let [th, sh, ft, to] = l.bones;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
    let (hip, knee, hock) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
    // the haunch, that everything it does when it goes for somebody comes out of
    k.lathe(hip + d(side * 0.4, 0.0, 0.0), rz(-90.0 * side), &[(1.0 * u, 1.7 * u), (0.7 * u, 2.6 * u), (-0.7 * u, 2.7 * u)], 10, Dab::Shell, W::one(th));
    k.hub(hip + d(side * 1.45, 0.0, 0.0), Vec3::X, 0.66 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, W::one(th));
    let long = hip.y - knee.y;
    k.hull(knee, no, &[[long * 0.92 / u, 1.0, 2.0, side * 0.2, 0.2], [long * 0.60 / u, 1.25, 2.1, side * 0.3, 0.1], [long * 0.22 / u, 1.0, 1.4, side * 0.1, -0.1], [0.5, 0.7, 0.9, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Shell, &|_| W::one(th));
    k.knuckle(knee, Vec3::X, 1.0 * u, 2.4 * u, W::one(sh));
    let low = knee.y - hock.y;
    k.piston(knee - d(0.0, 0.7, 0.0), hock, 0.56 * u, W::one(sh), W::one(sh));
    spring(k, knee + d(0.0, 0.2, 1.6), hock + d(0.0, 0.6, 1.1), 0.62 * u, 5.5, 0.18 * u, Dab::Bone, W::one(sh), W::one(sh));
    k.wedge(knee.lerp(hock, 0.48) + d(side * 0.85, 0.0, -0.2), Vec3::new(0.30 * u, low * 0.72, 2.0 * u), no, Vec2::new(1.0, 0.6), Dab::ShellDark, W::one(sh));
    k.hub(hock, Vec3::X, 0.86 * u, 1.8 * u, 10, Dab::Rubber, Dab::JointDark, W::one(ft));
    k.wedge(hock + d(0.0, 0.1, 1.1), d(0.7, 1.1, 1.2), rx(24.0), Vec2::new(1.0, 0.5), Dab::ShellDark, W::one(ft));
    let sole = Vec3::new(k.s.leg(side, 26.0).cx, l.sole, 0.0);
    let post = hock.y - l.sole;
    k.hull(sole, no, &[[post / u - 0.7, 0.75, 0.75, 0.0, 0.0], [2.4, 0.95, 0.95, 0.0, -0.1]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.4, Dab::Shell, &|_| W::one(ft));
    paw(k, sole, 2.9 * u, W::one(ft), W::one(to));
}

/// A skull of plate with a jaw on a hinge, two ears that somebody cropped, one of them twice, and a siren between them.
fn mutt_head(k: &mut Kit) {
    let u = unit(k, 10.5);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.4 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    gimbal(k, 1.75 * u, Dab::JointDark);
    if shell::open(&k.l) {
        k.block(v(0.0, 5.4, 0.8), d(5.0, 4.6, 4.4), no, 0.5 * u, Dab::Black, h);
        k.cog(v(1.8, 5.6, 1.4), Vec3::X, 1.7 * u, 0.4 * u, 9, Dab::Joint, h);
        k.cog(v(-1.8, 4.6, 0.4), Vec3::X, 1.5 * u, 0.4 * u, 8, Dab::Rust, h);
        for (i, x) in [-1.5f32, 0.2, 1.6].into_iter().enumerate() { k.cable(&[v(x, 7.2, -0.6), v(x * 1.4, 6.6, 2.2), v(x * 0.8, 4.0, 3.2), v(x * 0.4, 1.4, 1.4)], 0.18 * u, i, &|_| h); }
    }
    // ---- the box of the skull, and the brow, that leans out over the eyes
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, SKULL, &[cut(0.0, 9.0, 2.6, 1.0, 2.6, 0.8), cut(1.4, 8.4, 3.6, 2.2, 3.6, 1.0), cut(4.0, 6.2, 4.0, 2.6, 4.0, 1.0), cut(6.6, 3.6, 3.7, 2.6, 3.6, 1.0), cut(8.9, 1.2, 2.6, 1.6, 2.6, 0.8)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    let brow = [v(3.45, 8.75, -2.05), v(-3.45, 8.75, -2.05), v(-3.45, 5.0, -2.95), v(3.45, 5.0, -2.95)];
    k.hull(v(0.0, 6.85, -2.3), rx(13.5) * rx(90.0), &[[0.5, 3.75, 2.15, 0.0, 0.0], [-0.02, 3.75, 2.15, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.30, Dab::ShellDark, &|_| h);
    k.screen(brow.map(|p| p + d(0.0, 0.0, -0.10)), [0.0, 1.0], [0.0, 0.48]);
    for side in [-1.0f32, 1.0] {
        k.hull(v(side * 1.98, 8.95, -2.55), rz(side * 3.0) * rx(12.0), &[[0.36, 1.5, 0.5, 0.0, 0.3], [0.05, 1.9, 0.85, 0.0, 0.0], [-0.34, 1.85, 0.7, 0.0, 0.1]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.35, Dab::Shell, &|_| h);
    }
    // ---- the muzzle, open below; what is on the sides of it and at the end is alive
    k.hull(v(0.0, 4.35, -2.3), rx(-94.0), &[[6.3, 1.5, 0.60, 0.0, 0.0], [5.6, 2.05, 0.95, 0.0, 0.0], [0.0, 2.85, 1.35, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| h);
    k.hull(v(0.0, 3.2, -2.4), rx(-90.0), &[[5.7, 2.0, 1.35, 0.0, -0.1], [0.0, 2.7, 1.8, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.18, Dab::Black, &|_| h);
    let (r0, r1, f0) = (v(2.92, 4.6, -2.5), v(2.92, 1.0, -2.5), v(2.18, 4.15, -8.25));
    let f1 = v(2.18, 1.35, -8.25);
    let mir = |p: Vec3| Vec3::new(-p.x, p.y, p.z);
    k.screen([r0, f0, f1, r1], [0.0, 0.38], [0.5, 1.0]);
    k.screen([f0, mir(f0), mir(f1), f1], [0.38, 0.62], [0.5, 1.0]);
    k.screen([mir(f0), mir(r0), mir(r1), mir(f1)], [0.62, 1.0], [0.5, 1.0]);
    k.block(v(0.0, 4.75, -8.05), d(2.1, 1.1, 1.3), rx(6.0), 0.3 * u, Dab::Black, h);
    // the jaw, on its pin, and the springs that shut it
    set(k, v(0.0, 1.85, -0.9), rx(-6.0), |k| {
        k.hull(d(0.0, -0.75, -0.6), rx(-90.0), &[[6.9, 1.3, 0.40, 0.0, 0.25], [6.2, 1.95, 0.66, 0.0, 0.1], [1.4, 2.65, 0.75, 0.0, 0.0], [-0.4, 2.5, 0.6, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.34, Dab::Shell, &|_| h);
        for side in [-1.0f32, 1.0] {
            for i in 0..5 {
                if there(k, 40 + i + if side > 0.0 { 10 } else { 0 }, 0.7) { let t = i as f32 / 4.0; k.wedge(d(side * (2.35 - 0.62 * t), 0.35, -2.5 - 4.4 * t), d(0.26, if i == 4 { 1.7 } else { 1.0 }, 0.80), rx(180.0), Vec2::new(0.4, 0.15), Dab::Joint, h); }
            }
        }
        for x in [-0.7f32, 0.7] { k.wedge(d(x, 0.25, -7.2), d(0.6, 0.8, 0.24), rx(180.0), Vec2::new(0.2, 0.4), Dab::Joint, h); }
    });
    for side in [-1.0f32, 1.0] {
        k.hub(v(side * 3.75, 2.1, -0.7), Vec3::X, 0.95 * u, 0.6 * u, 8, Dab::JointDark, Dab::Joint, h);
        spring(k, v(side * 3.85, 5.4, 0.6), v(side * 3.2, 1.5, -3.4), 0.40 * u, 7.0, 0.13 * u, Dab::Bone, h, h);
        // ears: plate, folded once along the front edge
        let whole = side > 0.0;
        let tall = if whole { 3.6 } else { 2.4 };
        k.hull(v(side * 3.1, 8.7, 0.9), rz(-side * 14.0) * rx(10.0), &[[tall, if whole { 0.16 } else { 0.7 }, 0.12, side * if whole { 0.35 } else { 0.1 }, 0.3], [tall * 0.55, 0.85, 0.24, side * 0.1, 0.1], [-0.4, 1.25, 0.4, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.3, Dab::ShellDark, &|_| h);
    }
    // ---- the siren
    if there(k, 60, 0.6) {
        k.hub(v(0.0, 9.35, 1.0), Vec3::Y, 1.55 * u, 1.5 * u, 10, Dab::Second, Dab::JointDark, h);
        for i in 0..8 { let g = (i as f32 + 0.5) / 8.0 * TAU; k.plate(v(g.sin() * 1.50, 9.45, 1.0 - g.cos() * 1.50), d(0.62, 0.95, 0.12), Quat::from_rotation_y(-g), Dab::Black, h); }
        k.lathe(v(0.0, 10.15, 1.0), no, &[(1.5 * u, 0.45 * u), (1.2 * u, 0.9 * u), (0.0, 1.05 * u)], 8, Dab::Trim, h);
        for q in [0.0f32, 90.0] { wire(k, &(0..=8).map(|i| { let g = i as f32 / 8.0 * TAU * 0.5; v(0.0, 10.1, 1.0) + ry(q) * d(g.cos() * 1.3, g.sin() * 1.75, 0.0) }).collect::<Vec<_>>(), 0.10 * u, false, Dab::Joint, &|_| h); }
    }
}

pub fn mutt_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let plate = Ink::new(t.shell, Stuff::Metal).lit(0.2);
    let rivet = |x: i32, y: i32, i: Ink| if x.rem_euclid(5) == 2 && y == 0 { i.lit(1.6) } else if x.rem_euclid(5) == 2 && y == 1 { i.lit(-1.6) } else { i };
    let num = number(q.l.seed, 3);
    match seat {
        Seat::Head => {
            plot(c, q, SKULL, 0.4, &|o| {
                let i = plate.seam((o.y - 3.0).abs() + 0.3).seam(if o.face == 2 { o.x.abs() + 0.3 } else { 9.0 });
                Some(rivet(o.gx, o.py - 7, i))
            });
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        Seat::Torso => {
            for (s, body) in [(HIDE, true), (RUMP, false)] {
                plot(c, q, s, 0.55, &|o| {
                    // the number it was given instead of a name, on a patch of white so that it can be read from a car
                    if body && o.face % 2 == 1 {
                        let (x, y) = o.flank(8.3);
                        if (-6..7).contains(&x) && (-5..5).contains(&y) {
                            if shell::written(&num, x + 5, y + 3) { return Some(Ink::new(Rgb::hex(0x1C1B1A), Stuff::Enamel)) }
                            return Some(Ink::new(Rgb::hex(0xCFCBBE), Stuff::Enamel).seam((6.5 - (x as f32 + 0.5).abs()).min(5.0 - (y as f32 + 0.5).abs()) * 0.5 + 0.2));
                        }
                    }
                    let i = plate.lit(if o.face == 0 { -1.0 } else { 0.0 }).seam((o.y - if body { 2.2 } else { 1.6 }).abs() + 0.3).seam((o.y - if body { 10.6 } else { 6.2 }).abs() + 0.3);
                    let i = if body && o.face == 2 { i.seam(o.x.abs() + 0.2) } else { i };
                    Some(patched(q, o, s.rows, rivet(o.gx, o.py - if body { 5 } else { 4 }, rivet(o.gx + 2, o.py - if body { 22 } else { 13 }, i))))
                });
            }
            q.dabs(c, seat, Stuff::Metal, t.trim);
        }
        _ => q.dabs(c, seat, Stuff::Metal, t.trim),
    }
}

/// Two slits in a plate, and along the muzzle a row of teeth behind a lip that lifts. There is very little to go by, and it
/// is enough.
pub fn mutt_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    let glow = t.glow;
    let rage = d.slant.max(0.0);
    visage::ground(&mut c, m, t.shell.scale(0.94), 0.05);
    let edge = |c: &mut Canvas, x: i32, y: i32, k: f32| { let p = c.rgb(x, y); c.set(x, y, p.scale(k)) };
    for x in 0..FACE { for y in [0, 1, 24, 25] { edge(&mut c, x, y, if y % 24 == 0 { 0.6 } else { 0.82 }) } }
    for y in 0..25 { edge(&mut c, 25, y, 0.62); edge(&mut c, 26, y, 1.16) }
    for (x, y) in [(2, 3), (49, 3), (2, 20), (49, 20)] { c.set(x, y, t.joint); c.set(x, y + 1, t.shell.scale(0.5)) }
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 13.0;
        let (cx, cy) = (home + d.gaze[0] * 3.6, 9.6 - d.gaze[1] * 2.0);
        let lid = d.lid[i];
        for y in 2..24 {
            for x in (home - 10.0) as i32..(home + 10.0) as i32 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let inn = -(fx - home) * out / 9.0; // -1 the outer end .. 1 the inner
                if inn.abs() > 1.0 { continue }
                // it is cut slanting, and what is over it slants more
                let (hole0, hole1) = (2.6 + 0.8 * inn, 16.4 + 0.6 * inn - 3.0 * inn * inn);
                if fy < hole0 || fy > hole1 { if fy > hole0 - 1.1 && fy < hole1 + 1.1 { c.set(x, y, t.shell.scale(0.45)) } continue }
                let top = 4.6 + 0.8 * inn + 12.4 * (1.0 - lid.min(1.0)) + d.slant * inn * 6.4 + rage * 1.8 - d.brow - (lid - 1.0).max(0.0) * 8.0;
                let low = hole1 - d.squint * 5.0 - if d.merry { 0.0 } else { d.smile.max(0.0) * 2.0 };
                let (top, low) = if d.merry { (7.4 + 1.6 * inn * inn, 12.2 - 1.4 * inn * inn) } else { (top, low) };
                if m.on && (fy < top || fy > low) { c.set(x, y, t.shell.scale(if fy < top && fy > top - 1.2 { 1.25 } else { 0.74 })); continue }
                if !m.on { c.set(x, y, Rgb::hex(0x121214)); continue }
                let e = (fx - cx).hypot((fy - cy) * 1.15);
                let hot = glow.mix(Rgb::hex(0xFF2A18), rage * 0.6);
                let small = 1.5 + 2.4 * d.pupil;
                let col = if e < small { Rgb::hex(0xFFF0D8) } else if e < small + 1.6 { hot.mix(Rgb::hex(0xFFE0A0), 0.4) } else { hot.scale((1.02 - 0.075 * (e - small)).max(0.30)) };
                lit(&mut c, x, y, col.scale(0.30 + 0.70 * d.power));
            }
        }
    }
    // ---- the muzzle, unrolled: their right side of it, its end from 20 to 32, and their left
    let bare = (if d.teeth { 1.0 } else { 0.0f32 }).max(rage * 0.9).max((-d.smile - 0.55).max(0.0));
    let open = d.open * 9.0;
    let iron = Rgb::hex(0xD8D4C8);
    for x in 0..FACE {
        let fx = x as f32 + 0.5;
        let back = ((fx - 26.0).abs() - 6.0).max(0.0) / 20.0; // 0 the end of it .. 1 the corner of the jaw
        let y = 41.0 - d.smile * 6.5 * back * back + 1.2 * (1.0 - back);
        let lift = bare * (6.4 - 2.4 * back) + open * 0.45;
        let drop = bare * 3.2 + open * 0.75;
        let (a, b) = ((y - lift).round() as i32, (y + drop).round() as i32);
        for yy in a..=b.max(a) { c.set(x, yy, if m.on && (d.open > 0.2 || rage > 0.6) && yy > a + 3 && yy < b - 1 { glow.scale(0.34 * d.power) } else { Rgb::hex(0x100E0E) }) }
        c.over(x, a - 1, Rgb::hex(0xB8BEC2), 0.55);
        c.over(x, b + 1, Rgb::hex(0x1C1E20), 0.65);
        if lift + drop > 2.6 {
            // (a long one near the front on either side)
            let p = (x - 26).abs();
            let fang = (6..9).contains(&p);
            let n = if fang { [1, 0, 1][(p - 6) as usize] } else { [0, 1, 0, 2][(p % 4) as usize] };
            let long = (if fang { 6.0 } else { 3.4 }) * ((lift + drop) / 9.0).min(1.0);
            for j in 0..(long as i32 - n).max(0) { c.set(x, a + j, iron.scale(1.0 - 0.10 * j as f32)) }
            for j in 0..(long as i32 - 1 - (2 - n).abs()).max(0) { c.set(x, b - j, iron.scale(0.86 - 0.08 * j as f32)) }
        } else if x.rem_euclid(6) == 3 {
            c.set(x, a - 3, t.joint);
        }
    }
    for x in [22, 23, 28, 29] { for y in 29..32 { c.set(x, y, Rgb::hex(0x0C0C0E)) } }
    // it has nothing to weep with but grease
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 8 } else { 43 };
            for y in 17..(18.0 + 7.0 * d.tears) as i32 { c.over(x, y, Rgb::hex(0x141210), 0.92); c.over(x + 1, y, Rgb::hex(0x141210), 0.75) }
            let q = 17 + ((st.clock * 0.5 + i as f32 * 0.4).fract() * 7.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { c.set(x + dx, q + dy, Rgb::hex(0x9AA8B0)) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ---------------------------------------------------------------- 9 Burro
// Everything on it is somebody else's. Two baskets, two cans, a roll of canvas over a pair of wooden crosses; and a long
// face between two loops of wire, by which it hears the weather before anybody else does.
pub static BURRO_CAST: Mould = Mould {
    torso: &[[0.0, 2.6, 2.4, 2.4], [2.0, 4.0, 4.4, 3.6], [8.0, 4.7, 5.2, 4.0], [14.0, 4.6, 4.9, 4.0], [18.0, 4.0, 3.8, 3.8], [20.0, 2.8, 2.6, 2.8]],
    arm: &[[0.0, 1.6, 1.8], [4.0, 1.4, 1.6], [9.5, 1.1, 1.2], [13.0, 0.9, 1.0], [20.0, 0.8, 0.9]],
    leg: &[[0.0, 1.8, 2.4, 2.8, 3.5], [5.0, 1.6, 2.0, 2.4, 3.5], [12.5, 1.1, 1.3, 1.4, 3.5], [18.0, 0.9, 1.0, 1.1, 3.5], [26.0, 0.8, 0.8, 0.8, 3.5]],
    head: [8.6, 11.0, 12.0], shoulder: 36.6, hip: 19.6, crotch: 18.0, knee: 12.4, ankle: 5.2, joint: 2.2, elbow: 9.8, wrist: 17.4, hand: 4.2, reach: 4.2, foot: [3.6, 3.0], neck: 2.2,
};
const BARREL: Skin = Skin { x: 0, y: 0, front: 11, side: 11, rows: 10 };
const BASKET: Skin = Skin { x: 0, y: 10, front: 12, side: 10, rows: 10 };
const ROLL: Skin = Skin { x: 68, y: 25, front: 5, side: 5, rows: 14 };
const JERRY: Skin = Skin { x: 88, y: 25, front: 7, side: 3, rows: 10 };
const RUG: (i32, i32, i32, i32) = (108, 25, 20, 14);

pub fn burro(k: &mut Kit) {
    match k.seat { Seat::Head => burro_head(k), Seat::Torso => burro_body(k), _ => burro_leg(k) }
}
fn burro_body(k: &mut Kit) {
    let u = k.k;
    let (y0, no) = (k.s.shoulder - 36.6 * u, Quat::IDENTITY);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let on = W::one(B::Spine);
    if shell::open(&k.l) {
        guts(k, v(0.0, 27.4, -0.4), Vec3::new(5.8, 11.0, 5.4) * u, on);
    }
    // ---- the barrel of it. (Up, when it is at work, is out of its back)
    wall(k, BARREL, &cuts(u, [[0.0, 37.0, 2.2, 2.0, 2.0, 0.7], [0.9, 36.2, 3.5, 3.4, 3.0, 1.2], [2.6, 33.6, 4.3, 4.6, 3.7, 1.5], [5.0, 28.0, 4.7, 5.1, 3.8, 1.6], [7.6, 21.8, 4.3, 4.2, 3.8, 1.5], [9.0, 18.6, 3.5, 3.0, 3.4, 1.2], [9.9, 17.6, 2.2, 1.8, 2.2, 0.7]]).map(|mut c| { c[1] += y0; c }), [Some(Dab::ShellLight), Some(Dab::ShellDark)], on);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
        if k.bare[1 + i] { k.socket(Vec3::new(side * 3.9 * u, a.joint, 0.0), Vec3::X * side, 1.0 * u, on); }
        if k.bare[3 + i] { k.socket(Vec3::new(side * 3.7 * u, l.hip, 0.0), Vec3::X * side, 1.0 * u, on); }
    }
    if k.free { return pack(k, on) }
    // a blanket under the load, that somebody wove
    let turn = [(-78.0f32, 4.55f32, -0.4f32, 3.6f32), (-38.0, 3.6, 3.1, 3.4), (0.0, 0.0, 4.35, 4.6), (38.0, -3.6, 3.1, 3.4), (78.0, -4.55, -0.4, 3.6)];
    for (i, (g, x, z, wide)) in turn.into_iter().enumerate() {
        let q = ry(-g);
        let at = (RUG.0 + 4 * i as i32, RUG.1, 4, RUG.3);
        board(k, v(x, 27.6, z) + q * d(0.0, 0.0, 0.25), q * Vec3::X, Vec3::Y, Vec2::new(wide, 11.4) * u, 0.24 * u, at, Dab::Trim, on);
    }
    // ---- the saddle: two crosses of ash, a rail along either side, and a girth
    for y in [31.6f32, 23.8] {
        for side in [-1.0f32, 1.0] { k.block(v(side * 0.55, y, 5.6), d(0.95, 0.8, 6.4), ry(side * 33.0), 0.18 * u, Dab::Own, on); }
        k.bolt(v(0.0, y + 0.45, 6.4), Vec3::Y, 0.34 * u, Dab::Joint, on);
    }
    for side in [-1.0f32, 1.0] { k.rod(v(side * 2.5, 32.4, 3.9), v(side * 2.5, 23.0, 3.9), 0.46 * u, Dab::Own, on); }
    for (y, hw, hf, hb) in [(30.6f32, 4.51f32, 4.87f32, 3.75f32), (24.6, 4.48, 4.60, 3.80)] {
        k.band(&crate::body::shape::Sec { y: y0 + y * u, cx: 0.0, cz: 0.0, hw: hw * u, hf: hf * u, hb: hb * u, ch: 1.55 * u, bu: 0.0 }, 0.16 * u, 1.0 * u, Dab::Trim, on);
    }
    let whole = shell::age(&k.l) < 3.3;
    // ---- a basket at either side, with a lid and two straps
    for side in [-1.0f32, 1.0] {
        // (toward the end there is one basket, and what is left of that)
        if !there(k, 10 + side as i64, 0.35) || !whole && side > 0.0 { continue }
        basket(k, side, on);
    }
    // ---- the canvas, rolled, across the two crosses, and strapped to them
    if whole { set(k, v(0.0, 27.7, 7.3), rz(90.0), |k| {
        spun(k, Vec3::ZERO, no, ROLL, &[(6.4 * u, 0.5 * u), (6.35 * u, 1.85 * u), (6.1 * u, 2.0 * u), (-6.1 * u, 2.05 * u), (-6.35 * u, 1.85 * u), (-6.4 * u, 0.5 * u)], 10, on);
        for y in [-3.4f32, 3.4] { k.hub(d(0.0, y, 0.0), Vec3::Y, 2.16 * u, 0.7 * u, 10, Dab::Trim, Dab::Trim, on); k.block(d(-2.2, y, 0.3), d(0.24, 1.0, 1.0), no, 0.06 * u, Dab::Glass, on); }
    }) }
    // ---- water, in two cans, behind; and a mug, that is the only thing on it that is its own
    for (i, x) in [-2.05f32, 2.05].into_iter().enumerate() {
        if !there(k, 14 + i as i64, 0.6) || !whole { continue }
        set(k, v(x, 20.4, 3.6), rx(90.0), |k| {
            wall(k, JERRY, &cuts(u, [[0.0, 6.4, 1.4, 0.7, 0.7, 0.3], [0.8, 6.0, 1.85, 1.0, 1.0, 0.35], [9.0, 0.6, 1.85, 1.0, 1.0, 0.35], [9.9, 0.2, 1.6, 0.8, 0.8, 0.3]]), [Some(Dab::Second), Some(Dab::SecondDark)], on);
            for z in [-0.4f32, 0.4] { k.hose(&[d(-1.1, 6.2, z), d(-0.9, 7.0, z), d(0.6, 7.0, z), d(0.8, 6.2, z)], 0.16 * u, Dab::JointDark, &|_| on); }
            k.hub(d(1.35, 6.6, 0.0), Vec3::new(0.35, 1.0, 0.0), 0.5 * u, 0.7 * u, 8, Dab::JointDark, Dab::Joint, on);
        });
    }
    if there(k, 17, 0.9) {
        let c = v(-4.6, 21.0, 1.7);
        k.rod(c + d(0.0, 0.0, 1.4), c + d(0.0, 0.0, 0.5), 0.10 * u, Dab::Joint, on);
        k.lathe(c, rx(68.0), &[(0.9 * u, 0.80 * u), (0.8 * u, 0.86 * u), (-0.8 * u, 0.70 * u)], 8, Dab::Second, on);
        hoop(k, c + d(-0.95, 0.0, 0.0), Vec3::Y, 0.52 * u, 0.16 * u, 0.2 * u, 8, Dab::Second, on);
    }
    // ---- a tail of rope
    let p = [v(0.0, 18.4, 2.6), v(0.2, 16.2, 3.6), v(0.4, 14.6, 2.0), v(0.3, 14.2, -1.6), v(0.6, 14.0, -4.4)];
    k.hose(&p, 0.34 * u, Dab::Own, &|_| on);
    k.lathe(p[4] + d(0.0, 0.0, 0.2), rx(90.0), &[(0.6 * u, 0.45 * u), (0.3 * u, 0.7 * u), (-1.6 * u, 0.9 * u), (-2.0 * u, 0.5 * u)], 7, Dab::Own, on);
    burro_neck(k, on);
}
/// Stood on its own feet, as it was packed, and leaning a little outward.
fn basket(k: &mut Kit, side: f32, on: W) {
    let u = k.k;
    let (y0, no) = (k.s.shoulder - 36.6 * u, Quat::IDENTITY);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    set(k, Vec3::new(side * 6.9 * u, y0 + 27.7 * u, -0.6 * u), rx(90.0) * rz(-side * 3.0), |k| {
        wall(k, BASKET, &cuts(u, [[0.0, 3.6, 1.7, 4.4, 4.4, 0.4], [0.9, 3.2, 1.95, 4.8, 4.8, 0.5], [8.6, -4.0, 1.65, 4.2, 4.2, 0.5], [9.9, -4.4, 1.4, 3.8, 3.8, 0.4]]), [Some(Dab::Own), Some(Dab::Trim)], on);
        k.block(d(0.0, 3.75, 0.0), d(4.3, 0.5, 10.0), no, 0.18 * u, Dab::Trim, on);
        for z in [-2.4f32, 2.4] {
            k.plate(d(side * 2.0, 1.0, z), d(0.16, 6.4, 0.8), rz(side * 2.4), Dab::Trim, on);
            k.plate(d(0.0, 4.06, z), d(4.0, 0.16, 0.8), no, Dab::Trim, on);
            k.block(d(side * 2.14, 1.6, z), d(0.24, 0.9, 1.1), rz(side * 2.4), 0.06 * u, Dab::Glass, on);
        }
    });
}
/// Of somebody who has been made into it: two girths, two irons across the back, and on them the two baskets. What the irons lie on is hung there by whoever draws the rest of them (`wrought::borne`).
fn pack(k: &mut Kit, on: W) {
    let u = k.k;
    let y0 = k.s.shoulder - 36.6 * u;
    for (y, hw, hf, hb) in [(30.6f32, 4.51f32, 4.87f32, 3.75f32), (24.6, 4.48, 4.60, 3.80)] {
        k.band(&crate::body::shape::Sec { y: y0 + y * u, cx: 0.0, cz: 0.0, hw: hw * u, hf: hf * u, hb: hb * u, ch: 1.55 * u, bu: 0.0 }, 0.16 * u, 1.0 * u, Dab::JointDark, on);
        let p = [(-6.2f32, 2.6f32), (-4.7, 4.6), (-2.4, 6.0), (2.4, 6.0), (4.7, 4.6), (6.2, 2.6)].map(|(x, z)| Vec3::new(x * u, y0 + (y + 0.3) * u, z * u));
        for q in p.windows(2) { k.rod(q[0], q[1], 0.42 * u, Dab::JointDark, on); }
        for x in [-2.4f32, 2.4] { k.bolt(Vec3::new(x * u, y0 + (y + 0.3) * u, 6.4 * u), Vec3::Z, 0.40 * u, Dab::Joint, on); }
    }
    for side in [-1.0f32, 1.0] { basket(k, side, on) }
    burro_neck(k, on);
}
/// The neck: canvas in folds, a collar stuffed with straw, a bell; and a mane that is a brush.
fn burro_neck(k: &mut Kit, on: W) {
    let u = k.k;
    let y0 = k.s.shoulder - 36.6 * u;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let no = Quat::IDENTITY;
    let (low, high) = (36.0 * u + y0, k.s.chin);
    let w = nape(B::Chest, low - 0.6 * u, low + 3.4 * u);
    let top = Vec3::new(0.0, high + 0.3 * u, 0.5 * u);
    let base = v(0.0, 35.6, 0.4);
    k.bellows(top, base, 2.0 * u, 0.26 * u, 7, &|t| w(top.y + (base.y - top.y) * t));
    if k.free {
        scruff(k, 1.4 * u);
        return;
    }
    let n = 7;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = base.lerp(top, t) + d(0.0, 0.0, 2.3);
        k.wedge(c, d(0.75, (top.y - base.y) / u / n as f32 * 0.92, 1.9 - 0.4 * t), no, Vec2::new(1.0, 1.0), if i % 2 == 0 { Dab::Black } else { Dab::Rubber }, w(c.y));
    }
    let c = v(0.0, 37.2, 0.3);
    let q = rx(-14.0);
    for i in 0..12 {
        let g = (i as f32 + 0.5) / 12.0 * TAU;
        let r = 3.05 + 0.55 * g.cos().max(0.0) * 0.4;
        k.block(c + q * d(g.sin() * r, 0.0, -g.cos() * r), d(1.75, 1.5, 1.45), q * Quat::from_rotation_y(-g), 0.42 * u, Dab::Trim, w(c.y));
    }
    let b = c + q * d(0.0, -0.4, -4.3);
    k.block(b + d(0.0, 0.5, 0.2), d(0.5, 0.9, 0.4), no, 0.08 * u, Dab::Black, w(c.y));
    // (it hangs down out of its chest when it is at work, and so it is drawn hanging forward)
    k.lathe(b + d(0.0, 0.1, -0.5), rx(90.0), &[(0.6 * u, 0.35 * u), (0.4 * u, 0.7 * u), (-0.5 * u, 0.85 * u), (-1.0 * u, 1.2 * u)], 8, Dab::Glass, w(c.y));
    k.ball(b + d(0.0, 0.1, -1.6), Vec3::splat(0.32 * u), Dab::JointDark, w(c.y));
    // its own leading-rope, coiled, on a hook where anybody could reach it
    for i in 0..3 {
        let c = v(4.9 + 0.25 * i as f32, 34.6, 2.4 - 0.15 * i as f32);
        wire(k, &(0..11).map(|j| { let g = j as f32 / 11.0 * TAU; c + d(0.12 * g.sin(), g.sin() * 1.1, g.cos() * 1.75) }).collect::<Vec<_>>(), 0.20 * u, true, Dab::Second, &|_| on);
    }
    k.hub(v(4.8, 34.6, 4.1), Vec3::X, 0.3 * u, 1.4 * u, 6, Dab::Joint, Dab::Joint, on);
    scruff(k, 1.4 * u);
}

/// A leg, before or behind: brown tube, brass where it bends, a leather boot, and iron at the end of it.
fn burro_leg(k: &mut Kit) {
    let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let hoof = |k: &mut Kit, c: Vec3, w: W| {
        k.hull(c, no, &[[2.3, 0.85, 0.95, 0.0, 0.1], [0.55, 1.25, 1.45, 0.0, -0.15]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Black, &|_| w);
        k.hull(c, no, &[[0.55, 1.35, 1.55, 0.0, -0.15], [0.0, 1.35, 1.55, 0.0, -0.15]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Bone, &|_| w);
        k.hull(c, no, &[[3.1, 0.95, 1.05, 0.0, 0.1], [2.8, 1.15, 1.25, 0.0, 0.1], [2.2, 1.05, 1.15, 0.0, 0.1]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Trim, &|_| w);
    };
    if k.seat.arm() {
        let a = k.arm();
        let [_, up, fo, ha, ..] = a.upper;
        k.lathe(a.shoulder, rz(-90.0 * side), &[(0.9 * u, 1.3 * u), (0.6 * u, 2.0 * u), (-0.8 * u, 2.1 * u)], 10, Dab::Shell, W::one(up));
        k.bolt(a.shoulder + d(side * 0.95, 0.0, 0.0), Vec3::X * side, 0.55 * u, Dab::Glass, W::one(up));
        let long = a.shoulder.y - a.elbow.y;
        k.hull(a.elbow, no, &[[long * 0.92 / u, 1.15, 1.6, 0.0, 0.0], [long * 0.5 / u, 1.15, 1.35, 0.0, 0.0], [0.5, 0.8, 0.95, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| W::one(up));
        k.knuckle(a.elbow, Vec3::X, 1.05 * u, 2.2 * u, W::one(fo));
        let fore = a.elbow.y - a.wrist.y;
        k.cone(a.elbow - d(0.0, 0.6, 0.0), a.wrist, 0.66 * u, 0.56 * u, 8, Dab::Shell, Dab::Shell, W::one(fo));
        k.piston(a.elbow + d(0.0, -0.4, 1.0), a.wrist + d(0.0, 0.3, 0.75), 0.26 * u, W::one(fo), W::one(fo));
        k.lathe(a.wrist, no, &[(fore * 0.46, 0.80 * u), (fore * 0.40, 1.0 * u), (fore * 0.10, 0.95 * u), (0.2 * u, 0.80 * u)], 8, Dab::Trim, W::one(fo));
        for t in [0.34f32, 0.18] { k.collar(a.wrist + Vec3::Y * fore * t, Vec3::Y, 1.08 * u, 0.3 * u, Dab::Glass, W::one(fo)); }
        k.hub(a.wrist, Vec3::X, 0.80 * u, 1.7 * u, 8, Dab::JointDark, Dab::Glass, W::one(ha));
        k.cone(a.wrist, a.wrist - Vec3::Y * (a.hand - 2.6 * u), 0.62 * u, 0.80 * u, 8, Dab::Shell, Dab::Shell, W::one(ha));
        hoof(k, a.wrist - Vec3::Y * a.hand, W::one(ha));
    } else {
        let l = k.leg();
        let [th, sh, ft, _] = l.bones;
        let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
        let (hip, knee, hock) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
        let sole = Vec3::new(k.s.leg(side, 26.0).cx, l.sole, 0.0);
        k.lathe(hip + d(side * 0.3, 0.0, 0.0), rz(-90.0 * side), &[(0.9 * u, 1.5 * u), (0.6 * u, 2.3 * u), (-0.8 * u, 2.4 * u)], 10, Dab::Shell, W::one(th));
        k.bolt(hip + d(side * 1.25, 0.0, 0.0), Vec3::X * side, 0.55 * u, Dab::Glass, W::one(th));
        let long = hip.y - knee.y;
        k.hull(knee, no, &[[long * 0.90 / u, 1.15, 1.9, 0.0, 0.2], [long * 0.55 / u, 1.2, 1.7, 0.0, 0.1], [0.5, 0.85, 1.0, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.42, Dab::Shell, &|_| W::one(th));
        k.knuckle(knee, Vec3::X, 1.0 * u, 2.2 * u, W::one(sh));
        k.cone(knee - d(0.0, 0.6, 0.0), hock, 0.74 * u, 0.60 * u, 8, Dab::Shell, Dab::Shell, W::one(sh));
        k.piston(knee + d(0.0, -0.4, 1.1), hock + d(0.0, 0.3, 0.95), 0.26 * u, W::one(sh), W::one(sh));
        k.hub(hock, Vec3::X, 0.92 * u, 1.7 * u, 8, Dab::JointDark, Dab::Glass, W::one(ft));
        let post = hock.y - l.sole;
        k.lathe(sole, no, &[(post * 0.92, 0.70 * u), (post * 0.84, 0.95 * u), (post * 0.60, 0.92 * u), (post * 0.52, 0.72 * u)], 8, Dab::Trim, W::one(ft));
        hoof(k, sole, W::one(ft));
    }
}

/// A long face, two loops of wire on porcelain, and a dial between the eyes where some of them have a star.
fn burro_head(k: &mut Kit) {
    let u = unit(k, 11.0);
    let (h, no) = (W::one(B::Head), Quat::IDENTITY);
    let o = Vec3::new(0.0, k.s.chin, 0.5 * u);
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z) * u;
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    gimbal(k, 1.7 * u, Dab::Trim);
    if shell::open(&k.l) {
        k.block(v(0.0, 6.0, 0.3), d(5.2, 5.0, 4.2), no, 0.5 * u, Dab::Black, h);
        for (i, x) in [-1.4f32, 0.3, 1.5].into_iter().enumerate() {
            k.hub(v(x, 5.6 + 0.7 * i as f32, 1.8), Vec3::Y, 0.55 * u, 2.2 * u, 8, Dab::Glow, Dab::Joint, h);
            k.cable(&[v(x, 8.0, -0.4), v(x * 1.5, 7.4, 2.2), v(x * 0.8, 4.4, 2.9), v(x * 0.4, 1.6, 1.4)], 0.18 * u, i, &|_| h);
        }
    }
    // the back of the skull, round; then all of the front of it one long slope, and a pale nose at the end of that
    let cut = |r: f32, y: f32, hw: f32, f: f32, b: f32, ch: f32| [r, o.y + y * u, hw * u, f * u, b * u, ch * u];
    set(k, Vec3::new(0.0, 0.0, o.z), no, |k| wall(k, SKULL, &[cut(0.0, 10.6, 2.6, 0.6, 2.2, 0.8), cut(1.2, 9.9, 3.5, 1.6, 3.2, 1.1), cut(4.2, 7.0, 3.8, 2.4, 3.6, 1.2), cut(7.0, 3.8, 3.3, 2.4, 3.2, 1.1), cut(8.9, 1.6, 2.2, 1.4, 2.4, 0.8)], [Some(Dab::ShellLight), Some(Dab::ShellDark)], h));
    let face = [v(3.7, 10.1, -1.75), v(-3.7, 10.1, -1.75), v(-3.15, 4.6, -3.7), v(3.15, 4.6, -3.7)];
    k.hull(v(0.0, 7.35, -2.55), rx(19.5) * rx(90.0), &[[0.7, 3.7, 3.0, 0.0, 0.0], [-0.02, 3.75, 3.0, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.30, Dab::Shell, &|_| h);
    k.screen(face.map(|p| p + d(0.0, 0.05, -0.14)), [0.0, 1.0], [0.0, 0.62]);
    k.hull(v(0.0, 4.4, -2.4), rx(-118.0), &[[6.2, 1.95, 1.85, 0.0, 0.0], [3.4, 2.05, 1.75, 0.0, 0.0], [0.0, 2.75, 2.0, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| h);
    let q = rx(-14.0);
    let nose = v(0.0, 1.75, -8.0);
    k.hull(nose, q * rx(-90.0), &[[1.45, 2.05, 1.65, 0.0, 0.0], [0.9, 2.45, 2.0, 0.0, 0.0], [-1.2, 2.35, 1.95, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.38, Dab::Second, &|_| h);
    let p = |x: f32, y: f32| nose + q * d(x, y, -1.50);
    k.screen([p(2.1, 1.7), p(-2.1, 1.7), p(-2.1, -1.7), p(2.1, -1.7)], [0.10, 0.90], [0.64, 1.0]);
    // the harness: a band round the nose, one up each cheek, one over the brow, and rings for a rope to go through
    let (nq, nc) = (rx(-28.0), v(0.0, 3.35, -5.3));
    for side in [-1.0f32, 1.0] {
        strap(k, nc + nq * d(side * 2.42, -1.95, 0.0), nc + nq * d(side * 2.42, 1.95, 0.0), Vec3::X * side, 0.8 * u, 0.22 * u, Dab::Trim, h);
        strap(k, nc + nq * d(-2.45, side * 1.98, 0.0), nc + nq * d(2.45, side * 1.98, 0.0), nq * Vec3::Y * side, 0.8 * u, 0.22 * u, Dab::Trim, h);
        let (p, q) = (nc + d(side * 2.5, 0.3, 0.3), v(side * 3.95, 6.6, 0.4));
        strap(k, p, q, Vec3::new(side, 0.0, -0.25), 0.8 * u, 0.22 * u, Dab::Trim, h);
        strap(k, q, v(side * 3.62, 9.7, 0.7), Vec3::X * side, 0.7 * u, 0.22 * u, Dab::Trim, h);
        for c in [p, q] { k.hub(c, Vec3::X, 0.72 * u, 0.34 * u, 8, Dab::Glass, Dab::Glass, h); }
        hoop(k, nc + d(side * 2.75, -1.3, 0.2), Vec3::X, 0.72 * u, 0.18 * u, 0.22 * u, 8, Dab::Glass, h);
        // the ears
        k.lathe(v(side * 2.35, 10.2, 0.6), rz(-side * 14.0), &[(1.3 * u, 0.42 * u), (1.1 * u, 0.62 * u), (0.8 * u, 0.42 * u), (0.6 * u, 0.70 * u), (0.0, 0.85 * u)], 8, Dab::Second, h);
        let ear = [if side > 0.0 { B::LockR1 } else { B::LockL1 }, B::Head];
        let base = v(side * 2.65, 11.4, 0.6);
        let lean = rz(-side * if side > 0.0 { 13.0 } else { 24.0 }) * rx(if side > 0.0 { 6.0 } else { 16.0 });
        let long = 8.6;
        let loop_ = |g: f32| { let (s, c) = (g.sin(), g.cos()); base + lean * d(s * 1.35 * (1.0 - 0.35 * c) * (0.6 + 0.4 * (1.0 - c)), (1.0 - c) * 0.5 * long, -0.35 * s.abs()) };
        // (they give a little, as hair does, but they are wire)
        let sway = |p: Vec3| W::mix(ear[1], ear[0], 0.34 * ((p.y - base.y) / (long * u)).clamp(0.0, 1.0));
        let pts: Vec<Vec3> = (0..18).map(|i| loop_(i as f32 / 18.0 * TAU)).collect();
        for i in 0..18 { let (a, b) = (pts[i], pts[(i + 1) % 18]); wire(k, &[a, b], 0.20 * u, false, Dab::Joint, &|t| sway(a.lerp(b, t))); }
        for t in [0.22f32, 0.40, 0.58, 0.76] {
            if !there(k, 40 + (t * 10.0) as i64 + if side > 0.0 { 10 } else { 0 }, 0.9) { continue }
            let g = (1.0 - 2.0 * t).acos();
            let (a, b) = (loop_(g), loop_(TAU - g));
            wire(k, &[a, b], 0.09 * u, false, Dab::JointDark, &|t| sway(a.lerp(b, t)));
        }
        wire(k, &[base, loop_(TAU * 0.5)], 0.11 * u, false, Dab::JointDark, &|t| W::mix(ear[1], ear[0], 0.34 * t));
    }
    // a forelock, of the same brush as the mane
    for i in 0..3 { k.wedge(v(-0.9 + 0.9 * i as f32, 10.6, -1.5 - 0.15 * (i % 2) as f32), d(0.8, 1.9 - 0.4 * (i % 2) as f32, 0.7), rx(-24.0) * rz(-8.0 + 8.0 * i as f32), Vec2::new(0.6, 0.6), if i == 1 { Dab::Rubber } else { Dab::Black }, h); }
}

pub fn burro_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let ink = |h: u32, s: Stuff| Ink::new(Rgb::hex(h), s);
    let n = |x: i32, y: i32, k: i64| hash01(q.seed ^ 0xB0A5, &[x as i64, y as i64, k]);
    match seat {
        Seat::Head => {
            plot(c, q, SKULL, 0.3, &|o| Some(Ink::new(t.shell, Stuff::Enamel).seam((o.y - 4.2).abs() + 0.4)));
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            plot(c, q, BARREL, 0.4, &|o| {
                // brown above, pale below, as they are; and a cross along the back, as they have
                let i = if o.face == 0 { Ink::new(t.second, Stuff::Enamel) } else if o.face == 2 && o.x.abs() < 0.8 || o.face != 0 && (1.6..2.6).contains(&o.y) { Ink::new(t.shell.scale(0.55), Stuff::Enamel) } else { Ink::new(t.shell, Stuff::Enamel) };
                Some(patched(q, o, BARREL.rows, i.seam((o.y - 5.0).abs() + 0.4)))
            });
            // wicker: over one and under the next
            plot(c, q, BASKET, 0.5, &|o| {
                let (a, b) = (o.gx.div_euclid(3), o.py.div_euclid(2));
                let up = if (a + b) % 2 == 0 { 0.7 } else { -0.9 } + if o.gx.rem_euclid(3) == 2 { -1.0 } else { 0.0 } + (n(a, b, 1) - 0.5) * 1.2;
                let i = ink(0xB08A52, Stuff::Cloth).lit(up);
                Some(if (3.6..4.6).contains(&o.y) { Ink { c: Rgb::hex(0x7E4A2E), ..i } } else { i })
            });
            // canvas; its ends show how often it has been rolled up
            plot(c, q, ROLL, 0.4, &|o| {
                let end = o.y < 1.3 || o.y > 12.7;
                let i = ink(0x5E6A42, Stuff::Cloth);
                Some(if end { i.lit(if o.py % 2 == 0 { -1.4 } else { 0.4 }) } else if o.gx == 9 { i.lit(-1.6) } else { i.lit((n(o.gx / 2, o.py / 5, 2) - 0.5) * 1.2) })
            });
            plot(c, q, JERRY, 0.6, &|o| {
                // pressed with a cross, so that it can bulge; and what is in it, in white
                let i = ink(0x33597E, Stuff::Enamel);
                if o.face % 2 == 0 && o.says("H2O", 0.0, 6.2) { return Some(ink(0xE4E0D4, Stuff::Enamel)) }
                let x = (o.x.abs() * 1.05 - (o.y - 4.0).abs() * 0.9).abs();
                Some(if o.face % 2 == 0 && x < 0.34 && (2.0..6.0).contains(&o.y) { i.lit(-1.5) } else { i }.seam((o.y - 0.8).abs() + 0.4))
            });
            scene(c, q, RUG, 0.4, &|x, y| {
                let bar = [0xA83E2A, 0xA83E2A, 0xD0A24A, 0x3E2E28, 0xD8C8A0, 0x3E2E28, 0xD0A24A, 0xA83E2A][(y.div_euclid(2) % 8) as usize];
                let i = ink(bar, Stuff::Cloth);
                Some(if y.div_euclid(2) % 8 == 4 && (x / 2) % 3 == 1 { ink(0x2E5A62, Stuff::Cloth) } else { i.lit(if x % 2 == 0 { 0.3 } else { -0.3 }) })
            });
            q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xB09060));
        }
        _ => q.dabs(c, seat, Stuff::Enamel, Rgb::hex(0xB09060)),
    }
    // (straps are leather, wherever they are)
    let (x, y) = bank(seat);
    swatch(c, q, (x + 40, y), Ink::new(t.trim, Stuff::Cloth));
    // (and there is nothing about it that is made of glass; it has brass instead)
    swatch(c, q, (x + 32, y + 8), Ink::new(Rgb::hex(0xC29A48), Stuff::Metal));
}

/// Two dark eyes in pale rings, with lids that are never quite up. It is not asleep; it is waiting until one has finished.
pub fn burro_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let d = mood(m, st);
    let t = m.tints();
    visage::ground(&mut c, m, t.shell, 0.022);
    let pale = t.second;
    // ---- down the front of it, and round the eyes, it is the colour of oatmeal
    all(|x, y, fx, fy| {
        if y >= 32 { c.set(x, y, pale.scale(1.02 - 0.16 * ((fx - 26.0).abs() / 26.0).powi(3) - if y == 32 { 0.12 } else { 0.0 })); return }
        for s in [-1.0f32, 1.0] {
            let e = visage::oval(fx - 26.0 - s * 15.2, fy - 17.6, 11.4, 11.8, 2.2);
            if e < 1.0 { c.set(x, y, if e > 0.88 && (x + y) % 2 == 0 { pale.lerp(t.shell, 0.5) } else { pale }) }
        }
    });
    let glow = t.glow;
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let home = 26.0 + out * 15.2;
        let (cx, cy) = (home + d.gaze[0] * 2.4, 17.6 - d.gaze[1] * 2.2);
        // (as far open as it cares to have them)
        let lid = if m.on { (d.lid[i] * 0.70 + if d.lid[i] > 1.02 { 0.42 } else { 0.0 }).min(1.15) } else { 0.10 };
        for y in 5..31 {
            for x in (home - 10.0) as i32..(home + 10.0) as i32 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = visage::oval(fx - home, fy - 17.6, 8.6, 9.6, 2.2);
                if e > 1.0 { continue }
                let u = (fx - home) / 8.6;
                let inn = -u * out;
                if d.merry {
                    // (shut, and pushed up from below, as when one has been scratched where one cannot reach)
                    let a = fy - 14.6 - 6.4 * u * u;
                    c.set(x, y, if a.abs() < 1.6 { Rgb::hex(0x1E1814) } else if a < 0.0 { t.shell.scale(0.92) } else if a < 2.8 { pale.scale(0.80) } else { pale });
                    continue;
                }
                let top = 8.0 + 18.6 * (1.0 - lid) + 1.8 * u * u + d.slant * inn * 4.6 - d.brow * 1.6;
                let low = 27.4 - d.squint * 6.5 - d.smile.max(0.0) * 2.6;
                if fy < top || fy > low {
                    let k = top - fy;
                    let col = t.shell.scale(0.92);
                    // the crease in the lid, and at the edge of it the lashes, which are bristle
                    c.set(x, y, if fy > low { pale.scale(0.88) } else if k < 1.3 { Rgb::hex(0x1E1814) } else if (3.6..4.8).contains(&k) { col.scale(0.74) } else { col });
                    continue;
                }
                let p = (fx - cx).hypot((fy - cy) * 0.94);
                let slot = visage::oval(fx - cx, fy - cy, 3.6 + 1.6 * d.pupil, 1.5 + 1.2 * d.pupil, 2.6);
                // brown, and very deep; what light there is in it lies along the bottom
                let v = ((fy - 9.0) / 18.0).clamp(0.0, 1.0);
                let mut col = Rgb::hex(0x2A170E).lerp(Rgb::hex(0x6E3E1C), v * v * 0.9);
                let mut live = false;
                if m.on && (5.0..7.4).contains(&p) && fy > cy { col = glow.scale((0.30 + 0.70 * d.power) * (0.70 + 0.05 * p)); live = true }
                if slot < 1.0 { col = Rgb::hex(0x0C0806); live = false }
                if m.on && (fx - cx + 2.8).hypot(fy - cy + 3.2) < 1.7 { col = Rgb::hex(0xFFF6E4); live = true }
                if m.on && (fx - cx - 2.6).hypot(fy - cy - 3.4) < 0.9 { col = Rgb::hex(0xF0D8B0) }
                if e > 0.90 { col = col.scale(0.55); live = false }
                if live { lit(&mut c, x, y, col) } else { c.set(x, y, col) }
            }
        }
        // lashes, past the edge of it
        if !d.merry && lid > 0.05 {
            let y = (8.0 + 18.6 * (1.0 - lid) + 1.8 - d.slant * 4.0 - d.brow * 1.6).round() as i32;
            for j in 0..3 { let x = (home + out * (8.4 + j as f32)).floor() as i32; c.set(x, y + j / 2, Rgb::hex(0x1E1814)); }
        }
    }
    // ---- the dial: a wheel of figures behind glass, lit, and it is always tuned to something
    let (dx, dy, dr) = (26.0f32, 7.6f32, 5.8f32);
    let tone = (0.5 + d.smile * 0.36 - d.slant.max(0.0) * 0.3).clamp(0.06, 0.94);
    all(|x, y, fx, fy| {
        let r = (fx - dx).hypot(fy - dy) / dr;
        if r > 1.0 { return }
        let a = ((fx - dx).atan2(dy - fy) / TAU + 0.5).rem_euclid(1.0);
        if r > 0.80 { c.set(x, y, t.joint.scale(if fy < dy { 1.0 } else { 0.62 })); return }
        let hand = (a - (0.14 + 0.72 * tone)).abs() * r * 5.8 < 0.17;
        let tick = r > 0.52 && ((a * 16.0) as i32) % 2 == 0;
        let col = if hand { Rgb::hex(0x5A1E10) } else if tick { Rgb::hex(0x7A4A1C) } else { glow.mix(Rgb::hex(0xFFE8B0), 0.55) };
        if d.power > 0.0 { lit(&mut c, x, y, col.scale(0.30 + 0.70 * d.power)) } else { c.set(x, y, Rgb::hex(if hand || tick { 0x3A342C } else { 0x8A8472 })) }
    });
    // ---- the end of its nose
    for s in [-1.0f32, 1.0] {
        let flare = 1.0 + 0.35 * d.slant.max(0.0) + 0.25 * (d.lid[0] - 1.0).max(0.0) * 4.0;
        all(|x, y, fx, fy| {
            let e = visage::oval(fx - 26.0 - s * 9.5 - s * (fy - 38.0) * 0.35, fy - 38.6, 3.1 * flare, 2.3 * flare, 2.0);
            if y > 33 && e < 1.0 { c.set(x, y, Rgb::hex(0x2A1C16)) } else if y > 33 && e < 1.5 { c.over(x, y, Rgb::hex(0xB49A84), 0.6) }
        });
    }
    let half = 12.5 + 2.0 * d.wide;
    for x in (26.0 - half) as i32..(26.0 + half) as i32 {
        let v = (x as f32 + 0.5 - 26.0) / half;
        let y = 45.6 + d.smile * 4.2 * (0.45 - v * v);
        let open = (1.0 - v * v).max(0.0).sqrt() * d.open * 3.4;
        let (a, b) = ((y - open * 0.5).round() as i32, (y + open).round() as i32);
        for yy in a..=b { c.set(x, yy, Rgb::hex(0x2A1A16)) }
        // (large, square and yellow, and only when it cannot be helped)
        if d.teeth || open > 1.6 { for yy in a..=(a + if d.teeth { 2 } else { 1 }) { c.set(x, yy, if x % 4 == 0 { Rgb::hex(0x8A7248) } else { Rgb::hex(0xDCCB98) }) } if d.teeth { c.set(x, a + 3, Rgb::hex(0x2A1A16)) } }
        c.over(x, b + 1 + d.teeth as i32 * 3, Rgb::hex(0xA88E78), 0.55);
    }
    if d.tears > 0.05 {
        for i in 0..2 {
            let x = if i == 0 { 14 } else { 37 };
            for y in 27..32 { c.over(x, y, Rgb::hex(0x9AD0E0), 0.75); c.over(x + 1, y, Rgb::hex(0xDCF4FA), 0.6) }
            let q = 24 + ((st.clock * 0.45 + i as f32 * 0.4).fract() * 7.0) as i32;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] { if q + dy < 32 { c.set(x + dx, q + dy, Rgb::hex(0xE4FAFF)) } }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}
