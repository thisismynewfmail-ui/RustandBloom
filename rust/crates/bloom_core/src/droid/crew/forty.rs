//! Forty, who minds the rail, and keeps count.
//!
//! Its head was the weight on the scale at the door, and it hangs where weights hang: from a length of the rail, that comes up out of its left shoulder and goes over. What it
//! weighs was cut out of the front of it, and somebody looks out through the four and through the nought. Its ribs are wires, and what it counts on is eyes: there are thirty-nine.
//! There is one place empty, and the wire there is quite bright from being felt for.

use super::deacon::{finger, grow, grown, stained, thorn};
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::misc::nape;
use crate::droid::shell::{self, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

pub static MOULD: Mould = Mould {
    torso: &[
        [0.0, 5.40, 2.60, 3.20], [2.4, 6.60, 3.80, 3.40], [9.0, 6.20, 3.80, 2.40], [12.0, 3.40, 2.80, 1.30], [13.4, 3.10, 2.70, 1.40], [15.0, 3.30, 2.30, 2.30], [18.4, 2.80, 2.00, 2.20], [20.0, 2.40, 1.80, 2.00],
    ],
    arm: &[[0.0, 0.80, 1.50], [3.0, 0.80, 1.62], [8.0, 0.72, 1.40], [9.5, 0.80, 1.20], [11.0, 0.78, 1.45], [14.0, 0.78, 1.50], [18.8, 0.66, 1.15], [20.0, 0.70, 0.90]],
    leg: &[
        [0.0, 0.95, 0.90, 0.90, 2.35], [2.0, 1.15, 0.95, 0.95, 2.35], [6.0, 1.20, 0.95, 0.95, 2.35], [11.2, 0.95, 0.85, 0.85, 2.35], [12.5, 0.95, 0.95, 0.95, 2.35],
        [14.6, 1.10, 0.85, 1.05, 2.35], [18.0, 1.20, 0.90, 1.15, 2.35], [23.4, 0.80, 0.75, 0.90, 2.35], [24.6, 0.75, 0.75, 0.75, 2.35], [26.0, 0.75, 0.75, 0.75, 2.35],
    ],
    head: [7.0, 9.4, 7.0], shoulder: 36.2, hip: 23.4, crotch: 21.6, knee: 12.8, ankle: 2.6, joint: 1.60, elbow: 11.6, wrist: 20.6, hand: 5.6, reach: 7.90, foot: [8.4, 3.6], neck: 1.50,
};

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => weight(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => arm(k),
        Seat::LegL | Seat::LegR => leg(k),
    }
}

/// How far out the iron goes at every height, in thirteenths of the head.
const IRON: [(f32, f32); 8] = [(13.3, 1.4), (12.8, 3.1), (12.0, 4.5), (11.4, 4.85), (5.0, 4.95), (1.1, 4.75), (0.3, 4.1), (-0.1, 3.0)];
/// The hole in the front of it: from where to where, and how many of the twenty staves it is round are gone to either side.
const HOLE: (f32, f32, i32) = (11.4, 1.1, 3);
/// Where the middle of the living picture is, and how many points of it go to a thirteenth of the head.
const SCALE: (f32, f32) = (26.0, 4.77);
/// The two figures, as whoever stands before it sees them: from the middle of each, in pieces with four corners.
const FOUR: [[[f32; 2]; 4]; 7] = [
    [[0.92, 2.95], [1.66, 2.95], [1.66, -2.95], [0.92, -2.95]], [[-2.20, -1.05], [-0.60, -1.05], [-0.60, -1.82], [-2.20, -1.82]], [[-0.60, -1.05], [0.92, -1.05], [0.92, -1.82], [-0.60, -1.82]], [[1.66, -1.05], [2.10, -1.05], [2.10, -1.82], [1.66, -1.82]],
    [[-0.42, 1.66], [0.16, 1.18], [-1.30, -1.05], [-2.20, -1.05]], [[-0.42, 1.66], [0.44, 2.95], [0.92, 2.34], [0.16, 1.18]], [[0.44, 2.95], [0.92, 2.95], [0.92, 2.34], [0.92, 2.34]],
];

fn weight(k: &mut Kit) {
    let h = head_at(k);
    let w = h.w;
    // (the ring is not in the middle of what hangs on it. It has its head on one side because of that, and seems to listen)
    let s = h.to([0.0, 14.3, 0.0]).turn(0.0, 0.0, -8.0).to([0.0, -14.3, 0.0]);
    const N: i32 = 20;
    let place = |j: i32, y: f32, r: f32| { let (a, b) = (j as f32 / N as f32 * TAU).sin_cos(); s.p([-a * r, y, -b * r]) };
    // ---- cast in one piece, and then somebody has been at the front of it
    let (top, low, gone) = HOLE;
    for v in IRON.windows(2) {
        for j in 0..N {
            if (j < gone || j >= N - gone) && v[0].0 <= top && v[1].0 >= low { continue }
            let uv = |j: i32, y: f32| Vec2::new((j as f32 * 52.0 / N as f32).clamp(0.03, 51.97), 46.0 + ((13.3 - y) / 13.4 * 13.0).clamp(0.03, 12.97));
            let q = [place(j, v[0].0, v[0].1), place(j, v[1].0, v[1].1), place(j + 1, v[1].0, v[1].1), place(j + 1, v[0].0, v[0].1)];
            let out = (q[0] + q[1] + q[2] + q[3]) * 0.25 - s.p([0.0, (v[0].0 + v[1].0) * 0.5 - 0.6 * (v[0].1 - v[1].1).clamp(-1.0, 1.0), 0.0]);
            k.flat(q, [uv(j, v[0].0), uv(j, v[1].0), uv(j + 1, v[1].0), uv(j + 1, v[0].0)], out, w, WHITE);
        }
    }
    s.hub(k, [0.0, 13.3, 0.0], [0.0, 1.0, 0.0], 1.4, 0.5, 8, Dab::ShellDark, Dab::ShellDark);
    h.eye(k, [0.0, 14.3, 0.0], [0.0, 0.0, 1.0], 1.15, 0.55, 8, Dab::Bone);
    // underneath it is open, and what comes out of there goes down to the rest of it
    s.hub(k, [0.0, -0.1, 0.0], [0.0, 1.0, 0.0], 2.9, 0.4, 10, Dab::Rubber, Dab::Black);
    k.hub(h.p([0.0, -0.6, 0.2]), Vec3::Y, 1.8 * h.u, 0.8 * h.u, 10, Dab::Bone, Dab::JointDark, w);
    // ---- who is in it, and over and under them the iron, that is as thick as a hand
    let n = FACE as f32;
    let pane = |k: &mut Kit, [x, y, z]: P, [wide, high]: [f32; 2], [u0, v0, u1, v1]: [f32; 4]| {
        let v = |i: f32, j: f32| V { p: s.p([x + (0.5 - i) * wide, y + (0.5 - j) * high, z]), uv: Vec2::new((u0 + (u1 - u0) * i).clamp(0.03, n - 0.03), (v0 + (v1 - v0) * j).clamp(0.03, n - 0.03)), w, c: WHITE };
        k.f.quad(v(0.0, 0.0), v(0.0, 1.0), v(1.0, 1.0), v(1.0, 0.0));
    };
    pane(k, [0.0, 0.5 * (top + low), -2.80], [8.1, 10.9], [SCALE.0 - 4.05 * SCALE.1, 0.0, SCALE.0 + 4.05 * SCALE.1, n]);
    for (y, up) in [(top, -1.0f32), (low, 1.0)] {
        let r = if y > 6.0 { 4.85 } else { 4.75 };
        for j in -gone..gone {
            let back = |j: i32| { let (a, _) = (j as f32 / N as f32 * TAU).sin_cos(); s.p([-a * r, y, -2.70]) };
            let uv = k.dab(Dab::Black);
            k.flat([place(j, y, r), back(j), back(j + 1), place(j + 1, y, r)], [uv, uv + Vec2::Y * 3.0, uv + Vec2::splat(3.0), uv + Vec2::X * 3.0], Vec3::Y * up, w, WHITE);
        }
    }
    // ---- what it weighs, as thick as the rest of it, standing on a bar
    let on = |x: f32, y: f32, r: f32| { let (a, b) = (x / 4.9).sin_cos(); s.p([-a * r, y, -b * r]) };
    let piece = |k: &mut Kit, q: [[f32; 2]; 4], walls: [bool; 4]| {
        let c = [0, 1].map(|i| (q[0][i] + q[1][i] + q[2][i] + q[3][i]) * 0.25);
        let uv = k.dab(Dab::Own) + Vec2::new(3.4, 3.4);
        let tx = |p: [f32; 2]| uv + Vec2::new(p[0] - 2.2 * p[0].signum(), (8.1 - p[1]) * 1.05).clamp(Vec2::splat(-3.2), Vec2::splat(3.2));
        k.flat(q.map(|p| on(p[0], p[1], 5.10)), q.map(tx), on(c[0], c[1], 6.0) - on(c[0], c[1], 5.0), w, WHITE);
        for i in (0..4).filter(|i| walls[*i]) {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            let m = on((a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, 4.7) - on(c[0], c[1], 4.7);
            k.flat([on(a[0], a[1], 5.10), on(a[0], a[1], 4.20), on(b[0], b[1], 4.20), on(b[0], b[1], 5.10)], [tx(a), tx(a), tx(b), tx(b)], m, w, [112, 108, 104, 255]);
        }
    };
    square(k, 1, |k| {
        for q in FOUR { piece(k, q.map(|p| [p[0] - 2.12, p[1] + 8.1]), [true; 4]) }
        for i in 0..14 {
            let p = |i: usize, x: f32, y: f32| { let (a, b) = (i as f32 / 14.0 * TAU).sin_cos(); [2.12 + a * x, 8.1 + b * y] };
            piece(k, [p(i, 1.88, 2.95), p(i + 1, 1.88, 2.95), p(i + 1, 1.12, 2.14), p(i, 1.12, 2.14)], [true, false, true, false]);
        }
        for x in [-0.90f32, 2.12] { piece(k, [[x - 0.26, 11.5], [x + 0.26, 11.5], [x + 0.26, 11.0], [x - 0.26, 11.0]], [false, true, false, true]) }
    });
    let bar: Vec<(Vec3, f32)> = (-3..=3).map(|j| (place(j, 4.86, 4.72), 0.40 * h.u)).collect();
    grow(k, &bar, &|q| q - s.p([0.0, 4.86, 0.0]), grown(4, 1, 0.9, 0.5, Dab::ShellDark), &|_| w);
    // ---- over its brow, a small counter, off some machine or other. It goes down
    s.block(k, [-3.15, 12.9, -3.05], [3.9, 2.3, 1.7], 0.24, Dab::JointDark);
    for (i, x) in [-2.33f32, -3.97].into_iter().enumerate() {
        s.slab(k, [x, 12.9, -3.90], [1.50, 1.86, 0.16], Dab::Black);
        pane(k, [x, 12.9, -4.02], [1.30, 1.70], [0.0, 10.0 * i as f32, 5.0, 10.0 * i as f32 + 8.0]);
    }
    // two hoops, shrunk on when it first cracked
    let o = s.p([0.0, 6.0, 0.0]);
    for (y, e, r) in [(12.0f32, 4.5f32, 0.42f32), (0.75, 4.55, 0.40)] {
        let hoop: Vec<(Vec3, f32)> = (0..=14).map(|i| { let (a, b) = (i as f32 / 14.0 * TAU).sin_cos(); (s.p([a * e, y, -b * e]), r * h.u) }).collect();
        grow(k, &hoop, &|q| q - o, grown(4, 1, 0.8, 0.5, Dab::JointDark), &|_| w);
    }
    // it has a number itself, in its right ear, as everybody has who came in by that door
    let (l1, l2) = (B::LockR1, B::LockR2);
    if kept(k, 5) {
        s.eye(k, [5.15, 6.2, 0.4], [0.0, 0.0, 1.0], 0.62, 0.22, 6, Dab::Bone);
        s.on(l1).rod(k, [5.45, 5.7, 0.4], [5.55, 2.2, 0.4], 0.10, Dab::JointDark);
        let t = s.to([5.6, 0.4, 0.4]).turn(0.0, 62.0, 0.0).on(l2);
        square(k, 0, |k| t.slab(k, [0.0; 3], [2.3, 3.6, 0.20], Dab::Own));
        for (f, z) in [(On::Front, -0.12f32), (On::Back, 0.12)] { t.say(k, "40", [0.0, -0.3, z], f, 1.5, Dab::Black) }
    }
}

/// What is on the wires. No two of them are off one person. Whoever stands before it is looked at by as many of them as can.
fn bead(k: &mut Kit, c: Vec3, along_: Vec3, out: Vec3, n: usize, w: W) {
    let u = k.k;
    let q = along(along_);
    let h = |j: i64| hash01(6, &[n as i64, j]);
    let from = k.b.v.len();
    let v = [(-0.80f32, 0.16f32), (-0.56, 0.58), (0.0, 0.80), (0.56, 0.58), (0.80, 0.16)].map(|a| (c + q * Vec3::Y * a.0 * u, a.1 * u));
    square(k, 0, |k| grow(k, &v, &|_| out, grown(5, 1, 1.0, 0.40, Dab::Own), &|_| w));
    let t = 236.0 - 46.0 * h(3);
    stained(k, from, [t as u8, (t * 0.94) as u8, (t * 0.84) as u8]);
    let look = (out + Vec3::new((h(4) - 0.5) * 0.5, (h(1) - 0.4) * 0.5, -0.75)).normalize_or(Vec3::NEG_Z);
    let look = if out.z > 0.45 { out } else { look };
    let up = Vec3::Y - look * look.y;
    // (one in seven has shut, and one in seven has clouded over)
    let sort = match n % 7 { 3 => 5, 5 => 4, i => (i + n / 7) as i32 % 4 };
    let at = [[45, 28], [54, 28], [63, 28], [79, 12], [79, 21], [79, 30]][sort as usize];
    At::new(c + look * 0.66 * u, u, 1.0, B::Chest).lay(k, [0.0; 3], up.cross(look).normalize_or(Vec3::X), up.normalize_or(Vec3::Y), 1.14, [at[0], at[1], 9, 9]);
}

fn trunk(k: &mut Kit) {
    let u = k.k;
    let [c, _] = trunk_at(k, 14.0);
    let p = At { w: W::one(B::Pelvis), ..c };
    let by = |k: &Kit, y: f32| k.w_torso(c.p([0.0, y, 0.0]));
    let out = |q: Vec3| Vec3::new(q.x, 0.0, q.z);
    // ---- a back of counting wheels, the lowest for the ones. What it says can be read from behind
    let (x0, y0, ..) = sheet(k.seat);
    const SAYS: [usize; 9] = [0, 1, 4, 6, 0, 9, 5, 3, 9];
    for (i, n) in SAYS.into_iter().enumerate() {
        let y = -1.0 - 1.40 * i as f32;
        let z = [1.8f32, 2.1, 2.3, 2.3, 2.1, 1.8, 1.4, 1.1, 1.0][i];
        let w = by(k, y);
        let s = At { w, ..c.to([0.0, y, z]).turn([10.0f32, 6.0, 2.0, -3.0, -8.0, -12.0, -10.0, -4.0, 4.0][i], 0.0, 0.0) };
        // (every one of them has all ten figures on it, and has been stopped at one)
        let q = s.q * Quat::from_rotation_y((5.0 - n as f32 + 0.5) * TAU / 10.0);
        k.turned(s.o, q, &[(0.60 * u, 1.30 * u), (-0.60 * u, 1.30 * u)], 10, (x0 as f32, y0 as f32), 40.0, 5.0, 1.0, w);
        s.hub(k, [0.0; 3], [0.0, 1.0, 0.0], 1.12, 1.36, 8, Dab::Black, Dab::JointDark);
        for m in [-1.0f32, 1.0] { thorn(k, s.p([1.0 * m, 0.0, 0.2]), s.p([2.1 * m, 0.3, 1.2]), 0.40 * u, Dab::Bone, w) }
    }
    // ---- the bar its shoulders are: bent like the thing one hangs a coat on, and its arms are hooked over the ends of it
    let line = [[-8.6f32, -2.0, 0.0], [-5.6, -0.9, 0.5], [-1.8, 0.0, 0.9], [1.8, 0.0, 0.9], [5.6, -0.9, 0.5], [8.6, -2.0, 0.0]].map(|q| (c.p(q), 0.74 * u));
    grow(k, &line, &|_| Vec3::Y, grown(6, 1, 0.8, 0.4, Dab::ShellLight).shut(), &|_| c.w);
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (s, a) = (c.flip(m), k.s.arm_at(m));
        // (two stays, from the ends of it in to the back)
        grow(k, &[(s.p([6.6, -1.5, 0.4]), 0.34 * u), (s.p([3.4, -2.6, 1.9]), 0.26 * u), (s.p([0.8, -4.6, 2.4]), 0.40 * u)], &out, grown(4, 2, 0.7, 0.5, Dab::Bone), &|_| c.w);
        s.block(k, [6.5, -1.25, 0.3], [0.7, 2.0, 2.0], 0.16, Dab::JointDark);
        if k.bare[1 + i] { k.socket(Vec3::new(m * (a.x - 0.4 * u), a.joint, 0.0), Vec3::X * m, 0.95 * u, c.w) }
    }
    // ---- a board down the front of it, and the wires that go round from the one to the other
    let keel = c.to([0.0, -5.6, -4.0]).turn(3.0, 0.0, 0.0);
    keel.hull(k, [0.0; 3], &[[4.7, 0.7, 0.34, 0.0, 0.5], [4.0, 0.95, 0.38, 0.0, 0.0], [-3.4, 0.80, 0.34, 0.0, 0.0], [-4.9, 0.30, 0.28, 0.0, 0.3]], 0.30, Dab::Shell);
    // (and on that a slate, that hung straight as long as there were two wires to it. It is all there: seven times five, and four)
    let slate = c.to([0.30, -3.1, -4.70]).turn(3.0, 0.0, -6.0);
    c.rod(k, [2.2, -1.3, -4.55], [0.1, 0.1, -3.3], 0.08, Dab::Bone);
    slate.slab(k, [0.0; 3], [6.9, 4.7, 0.24], Dab::Black);
    slate.decal(k, [0.0, 0.0, -0.14], On::Front, 6.7, [0, 12, 44, 30]);
    square(k, 3, |k| {
        for m in [-1.0f32, 1.0] { slate.slab(k, [3.45 * m, 0.0, 0.0], [0.46, 5.1, 0.44], Dab::Own); slate.slab(k, [0.0, 2.36 * m, 0.0], [7.4, 0.44, 0.44], Dab::Own) }
    });
    grow(k, &[(c.p([0.0, -0.1, 0.4]), 0.6 * u), (c.p([0.0, -0.2, -2.6]), 0.44 * u), (c.p([0.0, -1.4, -3.9]), 0.6 * u)], &|_| Vec3::Y, grown(4, 2, 0.8, 0.5, Dab::ShellDark), &|_| c.w);
    // (how many of the four are pushed to the front, and how far to the front that is, for the slate is in the way; and the one place where there is none)
    const PUSHED: [[usize; 2]; 5] = [[4, 1], [1, 4], [3, 2], [4, 3], [3, 4]];
    const AHEAD: [f32; 5] = [0.70, 0.71, 0.74, 0.885, 0.90];
    let mut n = 0;
    for (i, row) in PUSHED.into_iter().enumerate() {
        for (j, m) in [-1.0f32, 1.0].into_iter().enumerate() {
            let s = c.flip(m);
            let y = -2.0 - 1.86 * i as f32;
            let x = [6.1f32, 6.9, 7.0, 6.4, 5.3][i];
            let line = [[0.8f32, y + 0.5, 2.1], [0.70 * x, y + 0.45, 2.8], [x, y, -0.4], [0.72 * x, y - 0.35, -3.3], [0.6, y - 0.45, -4.0]].map(|q| s.p(q));
            let empty = i == 3 && j == 1;
            grow(k, &line.map(|q| (q, 0.19 * u)), &out, grown(3, 2, 1.0, 0.8, if empty { Dab::Joint } else { Dab::Bone }), &|_| c.w);
            // (as a bead slides: so far along from the one end or the other)
            let t = |t: f32| { let x = t.clamp(0.0, 0.999) * 4.0; let (a, f) = (x as usize, x.fract()); let g = |i: i64| line[i.clamp(0, 4) as usize]; let (p, q, r, e) = (g(a as i64 - 1), g(a as i64), g(a as i64 + 1), g(a as i64 + 2)); ((q * 2.0) + (r - p) * f + (p * 2.0 - q * 5.0 + r * 4.0 - e) * f * f + (q * 3.0 - p - r * 3.0 + e) * f * f * f) * 0.5 };
            for b in 0..4 {
                let at = if b < row[j] { AHEAD[i] - 0.088 * b as f32 } else { 0.10 + 0.088 * (3 - b) as f32 };
                n += 1;
                if empty && b == row[j] || !kept(k, 40 + n as i64) { continue }
                let (q, d) = (t(at), (t(at + 0.02) - t(at - 0.02)).normalize_or(Vec3::Y));
                let look = out(q).normalize_or(Vec3::NEG_Z);
                let look = (look - d * look.dot(d)).normalize_or(Vec3::Y);
                bead(k, q, d, look, n, c.w);
            }
            // (where it ought to be the wire is thin and bright from being felt for)
            if empty { let e = t(0.61); k.hub(e, t(0.63) - t(0.59), 0.26 * u, 1.5 * u, 6, Dab::Joint, Dab::Joint, c.w) }
        }
    }
    // ---- hardly any hips: a casting that two legs can hang from, scratched all over
    case(k, Part::Torso, [15.0, 18.2], cut(0.30, [0.4, 0.5], [0.8, 0.7]), &same, p.w, [Dab::ShellDark; 2]);
    let sp = by(k, -10.6);
    grow(k, &[(c.p([0.0, -9.6, 0.9]), 0.6 * u), (c.p([0.0, -10.8, 0.5]), 1.35 * u)], &|_| Vec3::Z, grown(8, 1, 1.0, 0.5, Dab::Rubber), &|t| blend(sp, p.w, t));
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let l = k.s.leg_at(m);
        let j = Vec3::new(m * l.x, l.hip, 0.0);
        k.hub(j - Vec3::X * m * 0.9 * u, Vec3::X, 1.0 * u, 1.4 * u, 8, Dab::Rubber, Dab::Black, p.w);
        if k.bare[3 + i] { k.socket(j, Vec3::X * m, 0.95 * u, p.w) }
    }
    // ---- what comes down out of the head is slack: nothing holds that up from below
    let (low, top) = (c.p([0.0, 0.0, 0.8]), Vec3::new(0.0, k.s.chin - 0.7 * u, 0.3 * u));
    let nk = nape(B::Chest, low.y, top.y);
    for (x, z, r, sag, d) in [(-1.0f32, -0.7f32, 0.32f32, 1.4f32, Dab::Rubber), (1.0, -0.8, 0.24, 1.8, Dab::Rubber), (0.7, 0.7, 0.36, 1.0, Dab::Rubber), (-0.7, 0.8, 0.20, 1.6, Dab::Bone), (0.0, 0.0, 0.22, 0.2, Dab::Black)] {
        let v = [low + Vec3::new(x * 1.7, -0.2, z * 0.9) * u, low.lerp(top, 0.35) + Vec3::new(x * (1.0 + sag), -0.4 * sag, z * (1.0 + sag)) * u, low.lerp(top, 0.7) + Vec3::new(x * (0.8 + 0.6 * sag), 0.0, z * (0.8 + 0.5 * sag)) * u, top + Vec3::new(x * 0.6, 0.0, z * 0.6) * u];
        grow(k, &v.map(|q| (q, r * u)), &|_| Vec3::NEG_Z, grown(4, 2, 1.0, 0.6, d), &|t| nk(low.y + (top.y - low.y) * t));
    }
    if k.bare[0] { k.socket(c.p([0.0, 0.5, 0.8]), Vec3::Y, 1.0 * u, c.w) }
    gibbet(k, &c);
    cords(k, &p);
}

/// A length of the rail it minds. It has it on its back, and its own head goes on it like everybody else's.
fn gibbet(k: &mut Kit, c: &At) {
    let u = k.k;
    let line: [P; 7] = [[-2.6, -5.6, 3.3], [-5.2, -1.0, 3.9], [-6.6, 5.4, 3.5], [-6.0, 11.4, 2.3], [-3.4, 14.9, 0.7], [1.2, 15.6, 0.0], [8.6, 14.9, -0.4]];
    // (two flanges and a web between them, as rails are; the wheels go on the lower one)
    let side = |q: Vec3| { let q = (q - c.o) / u; if q.y > 13.0 { Vec3::new(-0.4 + 0.10 * q.x, 1.0, 0.0) } else { Vec3::new(-1.0, ((q.y - 8.0) * 0.16).max(0.0), 0.0) } };
    square(k, 1, |k| for (off, r, flat) in [(0.58f32, 0.84f32, 0.24f32), (-0.58, 0.84, 0.24), (0.0, 0.62, 0.30)] {
        let v: Vec<(Vec3, f32)> = line.iter().map(|q| { let q = c.p(*q); (q + side(q).normalize_or(Vec3::Y) * off * u, r * u) }).collect();
        if off == 0.0 { grow(k, &v, &|_| Vec3::Z, grown(4, 2, flat, 0.45, Dab::Own), &|_| c.w) } else { grow(k, &v, &side, grown(4, 2, flat, 0.45, Dab::Own), &|_| c.w) }
    });
    // what holds the foot of it: two straps, and the bolts have been done up more than once
    for (y, x) in [(-3.2f32, -3.9f32), (-0.9, -5.2)] { c.to([x, y, 3.6]).turn(0.0, 0.0, 26.0).slab(k, [0.0; 3], [2.5, 0.7, 2.3], Dab::JointDark) }
    grow(k, &[(c.p([-0.9, -3.2, 2.6]), 0.7 * u), (c.p([-4.2, -2.6, 3.4]), 0.5 * u)], &|_| Vec3::Y, grown(4, 1, 0.6, 0.5, Dab::Bone), &|_| c.w);
    // the stop at the end of it
    c.to([8.7, 14.85, -0.4]).turn(0.0, 0.0, -6.0).slab(k, [0.0; 3], [0.5, 2.4, 2.2], Dab::JointDark);
    // ---- a carriage: a cheek to either side of the rail, the ends of four axles, and a strap down from the middle
    let t = c.to([0.0, 14.9, 0.0]);
    for z in [-1.05f32, 1.05] {
        t.sheet(k, [0.0, 0.0, z], &[[-1.9, 1.5], [1.9, 1.5], [1.9, 0.3], [0.7, -0.5], [0.5, -1.9], [-0.5, -1.9], [-0.7, -0.5], [-1.9, 0.3]], 0.24, 0.0, Dab::ShellDark);
        for x in [-1.25f32, 1.25] { t.bolt(k, [x, 0.85, z * 1.12], [0.0, 0.0, z], 0.36, Dab::Joint) }
    }
    t.hub(k, [0.0, -1.55, 0.0], [0.0, 0.0, 1.0], 0.36, 2.5, 6, Dab::Joint, Dab::Joint);
    // (its own head is a good fit. Anybody else's only stands there, and the hook is over it with nothing on it)
    let own = own_head(k) && !k.bare[0];
    let ring = if own { (k.s.chin + 14.3 * k.s.head_h / 13.0 - c.o.y) / u } else { 12.4 };
    let at = |f: f32| if own { W::mix(B::Chest, B::Head, f) } else { c.w };
    let (a, b) = (t.p([0.0, -1.5, 0.0]), c.p([0.0, ring + 0.9, 0.0]));
    k.plate((a + b) * 0.5, Vec3::new(0.5 * u, (a.y - b.y).max(0.3 * u) + 0.5 * u, 0.5 * u), Quat::IDENTITY, Dab::JointDark, at(0.35));
    At { w: at(0.85), ..c.to([0.0, ring + 0.15, 0.0]) }.arc(k, [0.0; 3], [1.0, 0.0, 0.0], 0.90, 0.44, 8, -0.02, 0.76, Dab::Bone);
    // ---- and on what is left of the rail, some numbers that nobody has come back for
    for (i, (x, long, turn, n)) in [(5.0f32, 1.2f32, 14.0f32, 0i32), (6.3, 2.7, -20.0, 1), (7.7, 1.7, 34.0, 2)].into_iter().enumerate() {
        if !kept(k, 30 + i as i64) { continue }
        c.rod(k, [x, 14.6, -0.2], [x, 14.6 - long, -0.2], 0.08, Dab::JointDark);
        let s = c.to([x, 14.6 - long - 1.2, -0.2]).turn(0.0, turn, 6.0 * (i as f32 - 1.0));
        s.slab(k, [0.0; 3], [1.7, 2.4, 0.12], Dab::Bone);
        for f in [On::Front, On::Back] { s.decal(k, [0.0, 0.0, if f == On::Front { -0.08 } else { 0.08 }], f, 1.65, [45 + n * 11, 12, 11, 15]) }
    }
}
/// What one counts on when one has no paper: a cord for each of them, a knot for every day. They are their own cords. All of them had good hair.
fn cords(k: &mut Kit, p: &At) {
    let u = k.k;
    const HAIR: [[u8; 3]; 6] = [[142, 116, 74], [70, 48, 36], [96, 48, 34], [38, 32, 33], [158, 148, 132], [92, 70, 52]];
    let half = |b: B| W::mix(B::Pelvis, b, 0.55);
    let on = [half(B::Sash1), half(B::FlapF), half(B::FlapB), W::mix(B::Pelvis, B::ThighR, 0.4), W::mix(B::Pelvis, B::ThighL, 0.4)];
    let sway = [half(B::Sash2), on[1], on[2], on[3], on[4]];
    const CORD: [(f32, f32, usize); 21] = [
        (-74.0, 10.5, 0), (-60.0, 15.5, 0), (-47.0, 8.0, 0), (-34.0, 13.0, 0), (-21.0, 17.0, 1), (-8.0, 9.0, 1), (4.0, 14.0, 1), (17.0, 7.0, 1), (30.0, 11.5, 1), (48.0, 15.0, 3), (66.0, 9.0, 3), (86.0, 13.0, 3), (108.0, 7.5, 3),
        (134.0, 14.6, 2), (152.0, 9.0, 2), (168.0, 17.5, 2), (-175.0, 11.0, 2), (-157.0, 15.0, 2), (-138.0, 8.4, 2), (-116.0, 13.5, 4), (-95.0, 9.8, 4),
    ];
    for (i, (g, long, of)) in CORD.into_iter().enumerate() {
        if !kept(k, 90 + i as i64) { continue }
        let a = g.to_radians();
        let h = |j: i64| hash01(71, &[i as i64, j]);
        let m = (long / 2.3) as usize * 2 + 1;
        let v: Vec<(Vec3, f32)> = (0..=m).map(|j| {
            let t = j as f32 / m as f32;
            let off = (h(j as i64) - 0.5) * 0.35;
            (p.p([a.sin() * (3.3 + 0.7 * t) + off, -10.4 - long * t, 0.1 - a.cos() * (2.5 + 0.7 * t) + off * 0.5]), if j == m { 0.10 } else if j % 2 == 1 { 0.46 } else { 0.21 } * u)
        }).collect();
        let from = k.b.v.len();
        square(k, 2, |k| grow(k, &v, &|_| Vec3::new(a.sin(), 0.0, -a.cos()), grown(3, 1, 1.0, 0.5, Dab::Own), &|t| if t < 0.45 { on[of] } else { sway[of] }));
        stained(k, from, HAIR[(i * 5 + 2) % 6]);
    }
    // (they hang from a strap, and that is somebody's too)
    let hoop: Vec<(Vec3, f32)> = (0..=10).map(|i| { let g = i as f32 / 10.0 * TAU; (p.p([g.sin() * 3.35, -10.3, 0.1 - g.cos() * 2.6]), 0.42 * u) }).collect();
    grow(k, &hoop, &|q| Vec3::new(q.x, 0.0, q.z), grown(4, 1, 0.4, 0.5, Dab::Second), &|_| p.w);
}

fn arm(k: &mut Kit) {
    let u = k.k;
    let [sh, el, wr, ha] = arm_at(k);
    let right = k.made() > 0.0;
    let (a, b) = ((sh.o.y - el.o.y) / u, (el.o.y - wr.o.y) / u);
    if shell::open(&k.l) { arm_bones(k, Works::Box) }
    let part = Part::Arm(k.side() as i8);
    let out = |_: Vec3| sh.d([1.0, 0.0, -0.3]);
    // ---- a hook, that goes over the bar, and a stick that hangs on it, notched all the way down
    let hook: Vec<(Vec3, f32)> = (0..=6).map(|i| { let g = (-150.0 + 245.0 * i as f32 / 6.0f32).to_radians(); (sh.p([0.0, g.cos() * 1.35, g.sin() * 1.35]), if i == 0 { 0.16 } else { 0.46 } * u) }).chain([(sh.p([0.0, -2.4, 0.55]), 0.52 * u), (sh.p([0.0, -3.4, 0.0]), 0.60 * u)]).collect();
    grow(k, &hook, &|q| Vec3::new(0.0, q.y - sh.o.y, q.z), grown(5, 1, 0.9, 0.6, Dab::Bone).shut(), &|_| sh.w);
    k.hub(sh.o, Vec3::X, 0.80 * u, 1.7 * u, 8, Dab::Rubber, Dab::Black, sh.w);
    case(k, part, [3.4, 8.5], cut(0.30, [0.4, 0.4], [0.4, 0.35]), &same, sh.w, LIDS);
    for y in [0.36f32, 0.74] { sh.bolt(k, [0.86, -y * a, 0.0], [1.0, 0.0, 0.0], 0.42, Dab::Joint) }
    grow(k, &[(sh.p([0.0, 1.9 - a, 0.0]), 0.62 * u), (sh.p([0.0, 0.3 - a, 0.0]), 0.86 * u)], &out, grown(6, 1, 0.9, 0.5, Dab::Bone), &|_| sh.w);
    ram(k, sh.p([-0.3, -2.0, 1.5]), el.p([-0.2, 0.2, 1.1]), 0.34 * u, Dab::JointDark, sh.w, el.w);
    drum(k, el.o, 0.95 * u, 2.3 * u, el.w);
    if right {
        grow(k, &[(el.o, 0.70 * u), (el.p([0.0, -0.5 * b, 0.2]), 0.50 * u), (el.p([0.0, -b, 0.0]), 0.74 * u)], &out, grown(6, 1, 0.9, 0.5, Dab::Bone), &|_| el.w);
        case(k, part, [11.4, 18.0], cut(0.30, [0.5, 0.4], [0.9, 0.4]), &same, el.w, LIDS);
        punch(k, &el, &ha, b);
        return;
    }
    // ---- on the left it has done without a forearm, and has put in three more wires
    for y in [-1.2f32, 0.8 - b] { el.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], 1.30, 0.42, 10, Dab::ShellLight, Dab::ShellDark) }
    for i in 0..3 {
        let g = i as f32 / 3.0 * TAU + 0.5;
        let (x, z) = (g.sin() * 0.98, g.cos() * 0.98);
        el.rod(k, [x, -1.2, z], [x, 0.8 - b, z], 0.15, Dab::Joint);
        for j in 0..3 {
            let y = if j < i { -1.9 - 0.80 * j as f32 } else { 1.4 - b + 0.80 * (2 - j) as f32 };
            let from = k.b.v.len();
            grow(k, &[(el.p([x, y + 0.36, z]), 0.26 * u), (el.p([x, y, z]), 0.54 * u), (el.p([x, y - 0.36, z]), 0.26 * u)], &out, grown(5, 1, 1.0, 0.5, Dab::Own), &|_| el.w);
            stained(k, from, [[226, 214, 194], [58, 50, 48], [176, 158, 132]][(i + j) % 3]);
        }
    }
    k.hub(wr.o, Vec3::Y, 0.62 * u, 1.3 * u, 8, Dab::Joint, Dab::JointDark, ha.w);
    count(k, &ha);
}
/// A hand to count on: ten to the one hand, so that the other is free. They are all fingers, and it asked for each of them.
fn count(k: &mut Kit, ha: &At) {
    let fore = k.side() * k.made();
    let [.., fi, _] = k.arm().upper;
    let h = ha.to([0.0, -0.4, 0.0]);
    h.hull(k, [0.0, -1.0, 0.0], &[[1.0, 0.45, 0.7, 0.0, 0.0], [0.2, 0.55, 1.8, 0.0, 0.0], [-0.9, 0.52, 3.0, 0.0, 0.0], [-1.4, 0.36, 2.9, 0.0, 0.0]], 0.40, Dab::Shell);
    let f = h.on(fi);
    const WHOSE: [([u8; 3], f32, f32); 10] = [
        ([222, 212, 194], 1.70, 0.36), ([84, 82, 84], 2.05, 0.42), ([186, 150, 126], 1.95, 0.32), ([70, 52, 42], 2.30, 0.38), ([230, 224, 214], 2.20, 0.33),
        ([58, 54, 54], 2.35, 0.40), ([204, 186, 158], 2.05, 0.35), ([120, 116, 110], 2.20, 0.44), ([214, 194, 178], 1.85, 0.31), ([150, 142, 130], 1.50, 0.37),
    ];
    for (i, (c, long, r)) in WHOSE.into_iter().enumerate() {
        let n = i as f32 - 4.5;
        let root = f.to([0.05 + 0.14 * (i % 2) as f32, -2.35, n * 0.62 * fore]).turn(-9.0 * n * fore, 0.0, 0.0);
        let from = k.b.v.len();
        // (one of them is shut: that is as far as it has got)
        let bend = if i == 8 { 58.0 } else { 3.0 + 6.0 * hash01(8, &[i as i64, 1]) };
        let e = finger(k, root, r, &[(long, bend), (long * 0.80, bend + 6.0), (long * 0.60, bend + 5.0)], Dab::Own);
        thorn(k, e.p([0.0, 0.15, 0.0]), e.p([0.0, -0.55, 0.0]), r * 0.78 * k.k, Dab::Own, e.w);
        stained(k, from, c);
    }
}
/// And on the right what it does with whoever has been counted: a punch, as conductors have. What it takes out it puts on a spike.
fn punch(k: &mut Kit, el: &At, ha: &At, b: f32) {
    let u = k.k;
    let [.., fi, _] = k.arm().upper;
    el.hub(k, [0.0, 0.6 - b, 0.0], [0.0, 1.0, 0.0], 0.95, 1.2, 8, Dab::Rubber, Dab::Black);
    let h = ha.to([0.0, -0.4, 0.0]);
    // the jaw that stays: it reaches in under, with a die in the end of it
    h.hull(k, [0.0, -0.9, 0.0], &[[1.1, 0.7, 0.9, 0.0, 0.0], [0.4, 0.95, 1.2, 0.0, 0.0], [-1.2, 1.05, 1.3, 0.0, 0.0]], 0.4, Dab::Shell);
    h.hub(k, [0.35, -2.1, 0.0], [0.0, 0.0, 1.0], 1.05, 2.9, 10, Dab::Joint, Dab::JointDark);
    grow(k, &[(h.p([0.2, -1.4, 0.0]), 1.10 * u), (h.p([-1.5, -2.5, 0.0]), 0.92 * u), (h.p([-4.0, -3.0, 0.0]), 0.66 * u), (h.p([-6.0, -2.5, 0.0]), 0.60 * u)], &|_| Vec3::Y, grown(6, 1, 0.70, 0.5, Dab::Shell).shut(), &|_| h.w);
    h.to([-5.7, -2.2, 0.0]).turn(0.0, 0.0, 14.0).hub(k, [0.0; 3], [0.0, 1.0, 0.0], 0.80, 1.0, 8, Dab::Joint, Dab::Black);
    // (a row of teeth, so that nobody slips out while it is making up its mind)
    for i in 0..5 { let x = -1.7 - 0.72 * i as f32; thorn(k, h.p([x, -2.2 - 0.06 * i as f32, 0.0]), h.p([x - 0.1, -1.4 - 0.1 * i as f32, 0.0]), 0.30 * u, Dab::Joint, h.w) }
    // and the one that comes down on it
    let f = h.on(fi);
    grow(k, &[(f.p([0.6, -1.5, 0.0]), 0.95 * u), (f.p([1.6, -3.4, 0.0]), 0.90 * u), (f.p([1.3, -5.8, 0.0]), 0.66 * u), (f.p([-0.2, -7.8, 0.0]), 0.56 * u)], &|_| f.d([1.0, 0.0, 0.0]), grown(6, 1, 0.78, 0.5, Dab::ShellLight).shut(), &|_| f.w);
    let e = f.to([-0.35, -7.6, 0.0]).turn(0.0, 0.0, -52.0);
    e.hub(k, [0.0; 3], [1.0, 0.0, 0.0], 0.66, 0.9, 8, Dab::JointDark, Dab::JointDark);
    thorn(k, e.p([-0.3, 0.0, 0.0]), e.p([-2.4, 0.0, 0.0]), 0.46 * u, Dab::Joint, e.w);
    ram(k, h.p([1.05, 0.2, 0.0]), f.p([2.1, -3.7, 0.0]), 0.32 * u, Dab::JointDark, h.w, f.w);
    // ---- the spike
    if !kept(k, 3) { return }
    let s = el.to([1.0, -0.52 * b, 0.0]);
    s.slab(k, [0.2, -2.2, 0.0], [1.0, 0.6, 1.3], Dab::JointDark);
    s.rod(k, [0.6, -2.2, 0.0], [0.6, 2.6, 0.0], 0.11, Dab::Joint);
    thorn(k, s.p([0.6, 2.5, 0.0]), s.p([0.6, 3.9, 0.0]), 0.14 * u, Dab::Joint, s.w);
    const OF: [[u8; 3]; 9] = [[222, 212, 196], [170, 136, 112], [84, 82, 84], [226, 218, 204], [58, 46, 42], [124, 120, 112], [214, 200, 180], [96, 40, 36], [186, 164, 136]];
    for (i, c) in OF.into_iter().enumerate() {
        let from = k.b.v.len();
        let h = |j: i64| hash01(19, &[i as i64, j]) - 0.5;
        s.to([0.6 + 0.16 * h(1), -1.7 + 0.40 * i as f32, 0.16 * h(2)]).turn(16.0 * h(3), 0.0, 16.0 * h(4)).hub(k, [0.0; 3], [0.0, 1.0, 0.0], 0.72, 0.18, 6, Dab::Own, Dab::Own);
        stained(k, from, c);
    }
}

fn leg(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    let right = k.made() > 0.0;
    let (a, b) = ((hi.o.y - kn.o.y) / u, (kn.o.y - an.o.y) / u);
    if shell::open(&k.l) { leg_bones(k, Works::Box) }
    let part = Part::Leg(k.side() as i8);
    let front = |_: Vec3| Vec3::NEG_Z;
    // ---- a stick to the knee, and the iron it is bolted on
    k.hub(hi.o, Vec3::X, 1.05 * u, 2.0 * u, 8, Dab::Rubber, Dab::Black, hi.w);
    grow(k, &[(hi.p([0.0, 0.2, 0.3]), 0.95 * u), (hi.p([0.0, -2.6, 0.6]), 0.62 * u), (hi.p([0.0, -0.62 * a, 0.7]), 0.52 * u), (hi.p([0.0, 0.2 - a, 0.1]), 0.95 * u)], &front, grown(6, 1, 0.9, 0.45, Dab::Bone), &|_| hi.w);
    case(k, part, [2.2, 10.9], cut(0.30, [0.5, 0.4], [0.8, 0.5]), &|q: Sec, _| Sec { cz: q.cz - 0.35 * u, ..q }, hi.w, LIDS);
    ram(k, hi.p([0.3, -1.4, 1.6]), kn.p([0.2, 0.3, 1.3]), 0.36 * u, Dab::JointDark, hi.w, kn.w);
    drum(k, kn.o, 0.95 * u, 2.3 * u, kn.w);
    if kept(k, 1) { kn.slack(k, 1).hull(k, [0.0, 0.0, -1.15], &[[1.7, 0.4, 0.25, 0.0, 0.2], [0.8, 0.92, 0.45, 0.0, 0.0], [-0.7, 0.88, 0.45, 0.0, 0.0], [-1.9, 0.25, 0.2, 0.0, 0.2]], 0.42, Dab::ShellLight) }
    if right {
        grow(k, &[(kn.p([0.0, -0.8, 0.3]), 0.62 * u), (kn.p([0.0, -0.45 * b, 1.3]), 0.56 * u), (an.p([0.0, 0.2, 0.2]), 0.62 * u)], &|_| Vec3::Z, grown(6, 2, 0.9, 0.45, Dab::Bone), &|_| kn.w);
        case(k, part, [14.8, 23.2], cut(0.30, [0.5, 0.4], [1.2, 0.4]), &|q: Sec, _| Sec { cz: q.cz - 0.2 * u, ..q }, kn.w, LIDS);
        foot(k, 8.4, 3.4, 1.4, [2.4, 1.6, 2.6], Dab::Shell);
        return;
    }
    // ---- the left is what keeps it from going over: a rod, and on it as many weights as it took
    k.cone(kn.o, an.o, 0.60 * u, 0.60 * u, 8, Dab::Joint, Dab::JointDark, kn.w);
    const PUT_ON: [(f32, f32, f32); 6] = [(1.8, 1.15, 0.50), (2.6, 1.45, 0.72), (3.6, 1.30, 0.50), (5.2, 1.75, 0.90), (6.4, 1.95, 0.78), (7.4, 1.60, 0.56)];
    for (i, (y, r, long)) in PUT_ON.into_iter().enumerate() {
        let h = |j: i64| hash01(33, &[i as i64, j]) - 0.5;
        if !kept(k, 20 + i as i64) || y > b - 1.0 { continue }
        let s = kn.to([0.14 * h(1), -y, 0.14 * h(2)]).turn(5.0 * h(4), 360.0 * h(3), 5.0 * h(5));
        s.hub(k, [0.0; 3], [0.0, 1.0, 0.0], r, long, 12, if i % 3 == 1 { Dab::ShellLight } else { Dab::Shell }, Dab::ShellDark);
        // (the slot they are put on by)
        s.slab(k, [0.0, 0.0, -r * 0.62], [0.40, long * 1.04, r * 0.80], Dab::Black);
    }
    foot(k, 8.0, 3.8, 1.2, [2.2, 1.7, 2.4], Dab::ShellDark);
    // and a wheel of the old kind for an ankle. It does not turn any more
    ft.hub(k, [1.35, 2.2, 0.2], [1.0, 0.0, 0.0], 1.70, 0.45, 12, Dab::Joint, Dab::JointDark);
    ft.hub(k, [1.66, 2.2, 0.2], [1.0, 0.0, 0.0], 1.15, 0.5, 8, Dab::JointDark, Dab::Bone);
}

/// Four strokes and one across: is a point of a plate on any of them, in the scratch or on the edge of it? They are in rows, and now and then one was not finished.
fn tally(seed: u64, x: i32, y: i32) -> Option<bool> {
    const H: i32 = 10;
    let row = y.div_euclid(H);
    let x = x + (hash01(seed, &[row as i64, 1]) * 9.0) as i32;
    let (cell, i, j) = (x.div_euclid(16), x.rem_euclid(16), y.rem_euclid(H));
    let r = |k: i64| hash01(seed ^ 0x7A11, &[cell as i64, row as i64, k]);
    if r(1) < 0.10 { return None }
    let many = if r(2) < 0.18 { 1 + (r(3) * 3.0) as i32 } else { 5 };
    // (the one across goes over the others)
    let over = |i: i32| 7 - i * 6 / 11;
    if many == 5 && (0..12).contains(&i) { if j == over(i) { return Some(true) } else if j == over(i) + 1 { return Some(false) } }
    let n = i / 3;
    let from = 1 + (r(4 + n as i64) * 1.6) as i32;
    let to = 8 - (r(8 + n as i64) * 1.8) as i32;
    if n > 3 || n >= many || !(from..=to).contains(&j) { return None }
    match i % 3 { 1 => Some(true), 2 => Some(false), _ => None }
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let bare = t.shell.mix(Rgb::hex(0xC8CCC0), 0.55);
    let scored = |i: Ink, x: i32, y: i32| match tally(seed, x, y) { Some(true) => Ink { c: bare, ..i }, Some(false) => i.lit(-0.9), None => i };
    // (its limbs are sticks one keeps a tally on: a notch for each, and after five of them a gap. They are black from being felt)
    let made = if q.l.seat.arm() == seat.arm() && q.l.seat.leg() == seat.leg() { q.l.seat } else { seat };
    let notch = |p: Pt| { let n = (p.y + 2).div_euclid(3); (p.y + 2).rem_euclid(3) == 0 && n.rem_euclid(6) != 5 && p.e() < if hash01(seed, &[n as i64, p.f as i64]) < 0.5 { 2 } else { 3 } };
    let stick = |p: Pt| {
        let own = Ink::new(t.trim.mix(Rgb::hex(0x5A4630), (0.10 + 0.55 * (tile_value(seed ^ 0xB0, p.g as f32 / 3.0, p.y as f32 / 15.0, 64) - 0.3)).clamp(0.0, 0.5)), Stuff::Plastic);
        if notch(p) { ink(0x1E1814, Stuff::Rubber) } else { own.lit(if p.e() < 1 { -0.8 } else { 0.0 }) }
    };
    let body = |part: Part, p: Pt| -> Ink {
        let iron = Ink::new(t.shell, Stuff::Enamel);
        match part {
            // the weight: it has been counted on, too, all the way round
            Part::Head => {
                let iron = Ink::new(t.shell.mix(Rgb::hex(0x2A2C2C), 0.55), Stuff::Metal);
                if p.f < 4 && p.y > 5 { scored(iron, p.g, p.y) } else { iron }
            }
            // (some of them are of bone, and some it has had to replace)
            Part::Arm(_) if (made == Seat::ArmL) == (p.y < 20) => stick(p),
            Part::Leg(_) if made == Seat::LegR => stick(p),
            Part::Leg(_) | Part::Arm(_) => if notch(p) { Ink { c: bare, ..iron } } else { iron },
            Part::Torso => scored(iron, p.g, p.y),
            _ => iron,
        }
    };
    let ivory = Rgb::hex(0xD2C8B4);
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        if y < 10 {
            // ten figures, once round a wheel
            if x >= 80 { return None }
            let (n, i) = (x / 8, x % 8);
            let i0 = Ink::new(ivory, Stuff::Porcelain);
            if y == 0 || y == 9 { return Some(i0.lit(-1.6)) }
            if i == 0 { return Some(i0.lit(-1.0)) }
            return Some(if shell::written(&n.to_string(), i - 2, y - 2) { ink(0x1E1C1A, Stuff::Porcelain) } else { i0 });
        }
        let (x1, y1) = (x, y - 12);
        if y1 < 0 { return None }
        if x1 < 44 {
            // chalk, three fives to a line. There is room for one more
            let slate = ink(0x23272A, Stuff::Metal).lit(if patch(seed, x1, y1, 9.0, 0.42) { 0.9 } else { 0.0 });
            let (row, i, j) = ((y1 - 1).div_euclid(10), x1 - 2, (y1 - 1).rem_euclid(10));
            let (cell, i) = (i.div_euclid(14), i.rem_euclid(14));
            let n = row * 3 + cell;
            let chalk = |k: f32| Some(Ink { c: Rgb::hex(0x23272A).mix(Rgb::hex(0xDEDED2), k * (0.70 + 0.30 * hash01(seed, &[x1 as i64, y1 as i64, 4]))), ..slate });
            if !(0..8).contains(&n) || i > 12 { return Some(slate) }
            if i < 11 && i % 3 == 1 && (1..8).contains(&j) { return chalk(0.95) }
            if n < 7 && j == 7 - i * 6 / 12 { return chalk(1.0) }
            return Some(slate);
        }
        if (45..78).contains(&x1) && y1 < 15 {
            let (n, x) = ((x1 - 45) / 11, (x1 - 45) % 11);
            let plate = |c: u32| Some(ink(c, Stuff::Metal));
            if x == 0 || x == 10 || y1 == 0 || y1 == 14 { return plate(0x3A3A38) }
            if (4..7).contains(&x) && (1..4).contains(&y1) { return plate(0x141414) }
            return plate(if shell::written(["11", "12", "39"][n as usize], x - 2, y1 - 7) { 0x1C1A1A } else { [0x8A7A52, 0x7E7C74, 0x6E6C66][n as usize] });
        }
        // four sorts of eyes; one that has clouded over; and one that is shut
        for (n, (ex, ey)) in [(45, 28), (54, 28), (63, 28), (79, 12), (79, 21), (79, 30)].into_iter().enumerate() {
            let (dx, dy) = (x - ex - 4, y - ey - 4);
            let d = dx * dx + dy * dy;
            if dx.abs() > 4 || dy.abs() > 4 || d > 20 { continue }
            let white = Rgb::hex(0xCFC8B6).mix(Rgb::hex(0x7A3A30), if d > 12 && (dx * 3 + dy * 5).rem_euclid(7) == 0 { 0.5 } else { 0.0 });
            if n == 5 { return Some(Ink::new(if dy == 1 && dx.abs() < 4 || dy == 0 && dx.abs() == 4 { Rgb::hex(0x2A1E1A) } else { Rgb::hex(0xB29A84) }, Stuff::Porcelain).lit(if dy < -1 { 0.6 } else { -0.6 })) }
            if n == 4 { return Some(Ink::new(if d < 12 { Rgb::hex(0xB4BCB4) } else { white }, Stuff::Glass)) }
            let col = [0x4E7C9C, 0x5E7E46, 0x7E5026, 0x7C8488][n];
            let glint = (dx, dy) == (-1, -2);
            return Some(Ink::new(if glint { Rgb::hex(0xF4F6F0) } else if d < 4 { Rgb::hex(0x08080A) } else if d < 11 { Rgb::hex(col) } else if d < 14 { Rgb::hex(col).scale(0.42) } else { white }, Stuff::Glass));
        }
        None
    };
    let cloth = |n: usize, x: i32, y: i32| Some(match (seat, n) {
        (Seat::Head, 0) => ink(0xA8935A, Stuff::Metal),
        // the figures were white, and have been looked out of for a long time
        (Seat::Head, _) => if patch(seed, x, y, 3.6, 0.30) { ink(0x5E4430, Stuff::Metal) } else { ink(0xC4BCA6, Stuff::Enamel).lit(if patch(seed ^ 3, x, y, 2.4, 0.36) { -1.2 } else { 0.4 }) },
        // the rail was yellow, for whoever does not look up
        (Seat::Torso, 1) => if patch(seed, x, y, 5.0, 0.40) { ink(0x4A4038, Stuff::Metal) } else { ink(0x8E7630, Stuff::Enamel) },
        (Seat::Torso, 2) => ink(0xF0ECE4, Stuff::Cloth).lit(if (x + 2 * y) % 5 < 2 { -1.6 } else { 0.3 }),
        (Seat::Torso, 3) => ink(0x5A4028, Stuff::Timber),
        _ => ink(0xF2ECE2, Stuff::Porcelain),
    });
    coat(c, q, seat, Stuff::Enamel, (0xF2ECE2, Stuff::Porcelain), &body, &pics, &cloth);
}

/// How many there are left. It goes down by one, and by one. And once in every eight it goes up again by one, for as long as it takes somebody to see it; and then down, as if nothing had been.
fn left(clock: f32, seed: u64) -> (i64, i64, f32) {
    let t = clock.max(0.0) / 2.4 + (seed % 23) as f32;
    let at = |n: i64| 40 - (n.div_euclid(8) * 6 + [0, 1, 2, 3, 4, 3, 4, 5][n.rem_euclid(8) as usize]).rem_euclid(41);
    let n = t as i64;
    (at(n), at(n + 1), ((t.fract() - 0.88) / 0.12).clamp(0.0, 1.0))
}

/// It is dark behind the number. There is somebody, and what one sees of them is one eye to each figure; they do not match. Under that is a wire from the one side to the other, and six teeth on it
/// that slide. When it is pleased they run together in the middle, and when it is not they fall away to the ends. When there is nothing else to do it moves one over.
/// In the first columns of the picture, where one does not see it from here, is the counter that sits on its brow.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let t = m.tints();
    let mut c = dark(m, 0x100E0D);
    let n = |x: f32, y: f32, k: u64| tile_value(m.seed ^ k, x + 30.0, y + 30.0, 64);
    let lid = (l.lid[0] + l.lid[1]) * 0.5;
    let (glad, sorry, ire) = (l.smile.max(0.0), (-l.smile).max(0.0), ((l.slant[0] + l.slant[1]) * 0.5).max(0.0));
    // (eyes that are wide open may be so for two reasons. It is the brows that say which)
    let woe = l.slant[0] + l.slant[1] < -0.4 || l.smile < -0.08;
    let fear = if woe { l.fear } else { 0.0 };
    let keen = if woe { 0.0 } else { ((lid - 1.04) * 9.0).clamp(0.0, 1.0) * (1.0 - glad) };
    let idle = ((0.92 - lid) * 6.0).clamp(0.0, 1.0) * (1.0 - 2.2 * glad.max(sorry).max(ire)).clamp(0.0, 1.0);
    let lit = 0.36 + 0.64 * l.power;
    // (one would not see through so small a hole that they are shut for joy. So they are not: they are only narrow)
    let l = Look { lid: l.lid.map(|v| if glad > 0.45 && v > 0.0 || l.smile > 0.95 { v.max(0.74) } else { v * if woe { 1.0 } else { 0.92 + 0.08 * keen } }), ..l };
    // ---- it has been counting in there as well
    for (x, y) in (6..46).flat_map(|x| (0..FACE).map(move |y| (x, y))) {
        let dim = 1.0 - ((x as f32 - 26.0) / 26.0).powi(2) - 0.4 * ((y as f32 - 18.0) / 34.0).powi(2);
        let col = match tally(m.seed ^ 0x40, x + 2, y + 3) { Some(true) => Rgb::hex(0x4E463C), Some(false) => Rgb::hex(0x070606), None => Rgb::hex(0x171311) };
        c.set(x, y, col.scale((dim * (0.8 + 0.4 * n(x as f32 / 5.0, y as f32 / 5.0, 0x21))).max(0.2)));
    }
    // ---- the eyes
    let shake = if fear > 0.0 { (l.clock * 25.0).sin() * 0.8 * fear } else { 0.0 };
    for (i, (ox, own, iris)) in [(17.2f32, 0.96f32, Rgb::hex(0xB07C3C)), (35.3, 1.16, Rgb::hex(0x7CA89C).mix(t.glow, 0.25))].into_iter().enumerate() {
        // (they come up close to see something new, and then only one of them can)
        let size = own * (1.0 + 0.16 * glad + 0.08 * ire - 0.42 * fear - 0.10 * idle + if i == 1 { 0.62 * keen } else { -0.30 * keen });
        let (rx, ry) = (7.4 * size, 6.0 * size);
        let (gx, gy) = (l.gaze[0] * 2.4 * size + idle * 1.6 * (l.clock * 0.5).sin(), -l.gaze[1] * 2.2 * size - 1.6 * idle);
        for (x, y) in (6..46).flat_map(|x| (2..34).map(move |y| (x, y))) {
            let (dx, dy) = (x as f32 + 0.5 - ox - shake, y as f32 + 0.5 - 17.2);
            let far = (dx / (rx + 2.2)).hypot(dy / (ry + 2.6));
            if far > 1.0 || (x < 26) != (i == 0) { continue }
            let near = (1.0 - 0.30 * fear) * lit;
            if l.gone(m) == i as i32 { c.set(x, y, Rgb::hex(0x060505)); continue }
            match slit(&l, i, dx / rx, dy / ry, 2.0).filter(|_| l.on) {
                Some(d) => {
                    let (ix, iy) = ((dx - gx) / size, (dy - gy) / size);
                    let e = ix.hypot(iy);
                    let hole = 1.05 + 1.2 * (st.pupil[0] + st.pupil[1]) * 0.5 - 0.6 * fear + 0.35 * glad;
                    let spoke = ((iy.atan2(ix) * 8.0).sin() > 0.2) as i32 as f32;
                    let vein = (n(dx / 1.8, dy / 2.4, 0x34 + i as u64) - 0.5).abs() < 0.04 && e > 4.0;
                    let col = if d < 0.05 { Rgb::hex(0x160E0C) } else if (ix + 1.2).hypot(iy + 1.4) < 0.72 { Rgb::hex(0xFFFFF6) } else if e < hole { Rgb::hex(0x040404) } else if e < 3.3 { iris.scale(0.62 + 0.16 * (e - hole) + 0.14 * spoke) } else if e < 3.9 { iris.scale(0.22) } else { Rgb::hex(if vein { 0x9A4A3C } else { 0xC2BCA8 }).scale(0.46 + 0.62 * d) };
                    if e < hole || d < 0.05 { c.set(x, y, col) } else { light(&mut c, x, y, col.scale(1.0 - 0.15 * fear), Rgb::hex(0x1A1614), near) }
                }
                None => {
                    // (a lid, and what is round it: it has not been washed)
                    let crease = far > 0.80 && far < 0.88 || (dx / rx).hypot(dy / ry) < 1.0 && (dy / ry - 0.62).abs() < 0.10;
                    let col = Rgb::hex(0x6A584A).scale((0.92 - 0.55 * far) * if crease { 0.45 } else { 1.0 } * (1.0 - 0.5 * fear) * if l.on { 1.0 } else { 0.5 });
                    c.set(x, y, col);
                }
            }
            if l.tears > 0.05 && (dx - 1.5).abs() < 1.0 && dy > ry * 0.6 { c.set(x, y, Rgb::hex(0x7A4A2E)) }
        }
        if l.tears > 0.05 { visage::run_down(&mut c, m, ox as i32 + 1, 22, 6 + (l.tears * 14.0 * (0.6 + 0.4 * (l.clock * 0.3 + i as f32 * 0.4).fract())) as i32, Rgb::hex(0x8A4E2C), 90 + i as i64) }
    }
    // ---- the wire. It hangs down in the middle when it is pleased, and the other way when it is not
    let bow = 7.5 * l.smile.clamp(-1.0, 1.0) - 1.0;
    let wire = |x: f32| { let u = (x - 26.0) / 19.0; 42.6 + bow * (0.40 - u * u) };
    for x in 6..46 {
        let y = wire(x as f32 + 0.5);
        for d in if l.open > 0.25 { [-2.6 * l.open, 2.6 * l.open] } else { [0.0; 2] } { let y = (y + d) as i32; if (35..FACE).contains(&y) { c.set(x, y, Rgb::hex(0xB4B6AC).scale(0.35 + 0.65 * lit)); if y + 1 < FACE { c.over(x, y + 1, Rgb::BLACK, 0.5) } } }
    }
    // ---- and the six: pushed to either end, or run together
    let ease = |t: f32| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let together = ease(glad * 1.35).max(ease(l.teeth * 1.2));
    let over = { let q = (l.clock / 5.2).fract(); if q < 0.5 { ease(q * 9.0) } else { 1.0 - ease((q - 0.5) * 9.0) } };
    for i in 0..6usize {
        // (when it is old there are some it cannot find)
        if m.h(i as i64, 71) < (l.age - 2.4) * 0.26 { continue }
        let f = i as f32;
        let (a, b) = (10.0 + 5.0 * f, 42.0 - 5.0 * (5.0 - f));
        let apart = if fear > 0.0 { a } else if keen > 0.4 { if i < 3 { a - 0.5 } else if i == 3 { 27.5 } else { b + 0.5 } } else if i < 2 { a } else if i > 2 { b } else { a + (b - a) * if idle > 0.4 { 0.5 + 0.5 * (l.clock * 0.7).sin() } else { over } };
        let x0 = apart + (26.0 + 5.0 * (f - 2.5) - apart) * together;
        let rattle = if fear > 0.0 { (l.clock * 31.0 + f * 2.1).sin() * 1.4 * fear } else if l.pain > 0.1 { (l.clock * 19.0 + f * 1.7).sin() * 0.7 } else { 0.0 };
        let y0 = wire(x0) + if i % 2 == 0 { -2.6 } else { 2.6 } * if l.open > 0.25 { l.open } else { 0.0 } + rattle;
        // (each of them with its root, as it came out: that is what the wire goes through)
        let (crown, root) = ([4, 5, 5, 4, 5, 4][i], [4, 5, 4, 5, 3, 5][i]);
        for (x, y) in (0..5).flat_map(|x| (-root..=crown).map(move |y| (x, y))) {
            let (px, py) = ((x0 - 2.0).round() as i32 + x, y0.round() as i32 + y);
            // (some had one root, and some two)
            let inside = x < 4 && if i % 2 == 0 { y >= 0 || (1..3).contains(&x) && !(y == -root && x == 1) } else { (-1..crown).contains(&y) || y < 0 && (x == 0 || x == 3) && !(y == -root && x == 3) || y == crown && x != 1 };
            if !(6..46).contains(&px) || !(35..FACE).contains(&py) { continue }
            if !inside { if y >= 0 || y > -root { c.over(px, py, Rgb::hex(0x060504), 0.7) } continue }
            // (one is gold)
            let own = if i == 4 { Rgb::hex(0x9A7834) } else { [Rgb::hex(0xD2C8AA), Rgb::hex(0xC0B08C)][i % 2] };
            let col = if y < 0 { own.lerp(Rgb::hex(0x5A4434), 0.62) } else { own.lerp(Rgb::hex(0x8A7252), if y < 1 { 0.55 } else if y < 2 { 0.25 } else { 0.0 }) }.scale([0.96, 1.0, 0.90, 0.70][x.min(3) as usize]);
            if l.on { light(&mut c, px, py, col, Rgb::hex(0x1E1A16), lit) } else { c.set(px, py, col.scale(0.5)) }
        }
    }
    // (nothing flakes off in there. What the years do to it they do to the iron)
    // ---- how many there are left
    let (now, next, roll) = left(l.clock, m.seed);
    for (i, ten) in [10i64, 1].into_iter().enumerate() {
        let (a, b) = (now / ten % 10, next / ten % 10);
        let off = if a == b { 0 } else { (roll * 9.0) as i32 };
        for (x, y) in (0..5).flat_map(|x| (0..8).map(move |y| (x, y))) {
            let on = shell::written(&a.to_string(), x - 1, y - 1 - off) || off > 0 && shell::written(&b.to_string(), x - 1, y + 8 - off);
            if on && l.on { light(&mut c, x, 10 * i as i32 + y, t.glow.lerp(Rgb::hex(0xFFE8B0), 0.5), Rgb::hex(0x3A362C), lit) } else { c.set(x, 10 * i as i32 + y, Rgb::hex(if on { 0x4A443A } else { 0x0E0C0B })) }
        }
    }
    c
}
