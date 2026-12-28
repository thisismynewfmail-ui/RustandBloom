//! Two go in, and one comes out.
//!
//! It is a pair of hands. They stand on their cuffs, on a slab, as large as somebody, and look as if they were about to be folded; and in the hollow of each
//! somebody is held by the neck. They are good hands. They bring the two together, forehead to forehead, and leave them like that for as long as they have
//! something to say to each other, and do not listen. Then they turn their backs on us, and one sees that each of them has a door there.
//!
//! What is in there comes out at the tips of the fingers, on threads, one colour for each of the two, and over the kettle it is woven into one band. Nobody
//! can say afterwards which thread was whose. It is put into one of them, and shut in, and sewn up, and something out of the kettle goes over the seam. The light
//! in the other one has been burning lower all the time. When it is out that hand closes, as one closes somebody's eyes, and when it opens again there is a shell in it.
//!
//! What is left over is let down on two threads of its own, and turns round as it goes. Under the slab is a shelf, where they stand with their faces to the wall. From
//! behind one can see into them.
//!
//! What there is to be afraid of is that it is kindly meant. Somebody has put flowers there. And when all of it is done the hands come together once more, as they did
//! at the beginning, and wait for the one that is left to say something to the one who is not there.

use super::shapes::{Skin, IVORY, OILED};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, GOING};
use crate::world::rig::*;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats: there are two of them, and then one
const MEET: u8 = 1;
const TALK: u8 = 2;
const AGAIN: u8 = 3;
const PART: u8 = 4;
const OPEN: u8 = 5;
const SPIN: u8 = 6;
const WEAVE: u8 = 7;
const SNAP: u8 = 8;
const SHEAR: u8 = 9;
const LAY: u8 = 10;
const SHUT: u8 = 11;
const SEW: u8 = 12;
const SET: u8 = 13;
const DARK: u8 = 14;
const TURN: u8 = 15;
const DOWN: u8 = 16;
const ASK: u8 = 17;
/// (and if there was nobody in there: it looks, and is sorry)
const LOOK: u8 = 18;
const DONE: u8 = 19;
// ---- and each says something in the voice of the other
const COME: u8 = 20;
const CHIN: u8 = 21;
const TAKE: u8 = 22;
const HEAR: u8 = 23;
const CROSS: u8 = 24;
const GIVE: u8 = 25;
const SPEAK: u8 = 26;
const REST: u8 = 27;

// ---- the joints
const HAND: [u8; 2] = [1, 2];
/// four to a hand, the one next to the thumb first
const FINGER: [u8; 2] = [10, 14];
const TIP: [u8; 2] = [20, 24];
const THUMB: [u8; 2] = [30, 31];
/// the two leaves of the door in the back of each, the one on the side of the thumb first
const LEAF: [[u8; 2]; 2] = [[32, 33], [34, 35]];
const LAMP: [u8; 2] = [36, 37];
const ARM: [[u8; 3]; 2] = [[40, 41, 42], [43, 44, 45]];
const TONGS: [u8; 2] = [46, 47];
/// three from the one, and three from the other
const THREAD: u8 = 50;
const BAND: u8 = 56;
const COMB: u8 = 57;
const SHELL: u8 = 58;
const VOICE: [u8; 2] = [60, 61];

/// Where the ends of their necks are, to both sides of the middle; and so many degrees they are turned to each other.
const SEAT: [f32; 2] = [36.0, 48.0];
const TURNED: f32 = 26.0;
/// How high the slab is, and how far behind somebody's neck the wrist that holds them stands on it.
const SLAB: f32 = 27.0;
const WRIST: f32 = 14.0;
/// The way a wrist goes over the slab, as far to the outside and as far to the back; and how far it has turned to the middle by then. It ends with its back to us. (The
/// first of them is as it is drawn, and the one in the middle is where two foreheads touch.)
const TRACK: [[f32; 3]; 7] = [[42.137, 12.583, TURNED], [35.2, 8.8, 40.0], [28.8, 4.8, 48.0], [22.8, 1.6, 60.0], [22.0, -5.4, 110.0], [23.2, -11.0, 163.0], [28.0, -12.4, 192.0]];
/// The fingers: how far to the outside, how high, how long as far as the middle joint, from there on, and how thick. As they are drawn they lean back a little, and are bent.
const KNUCKLE: [[f32; 5]; 4] = [[7.6, 20.4, 16.0, 15.0, 2.9], [2.9, 22.4, 17.4, 16.4, 3.1], [-2.0, 21.6, 16.6, 15.6, 2.9], [-6.8, 18.6, 13.4, 12.6, 2.5]];
const LEANT: f32 = -5.0;
const BENT: f32 = 38.0;
/// The door in the back of a hand: half as broad, from there to there, and how far behind the neck.
const DOOR: [f32; 4] = [7.8, -3.4, 17.6, 15.2];
/// How far behind the neck the two leaves of it meet.
const SEAM: f32 = 18.5;
/// The middle of what is behind it.
const HOLLOW: [f32; 3] = [0.0, 7.4, 14.6];
/// Where a voice sits.
const THROAT: [f32; 3] = [0.0, -2.4, -3.6];
/// The bar the band hangs from; and how long that gets.
const BAR: Vec3 = Vec3::new(0.0, 104.0, 3.0);
const BANDED: f32 = 23.0;
/// What the comb turns about, and how long the arms of it are.
const RAIL: Vec3 = Vec3::new(0.0, 90.0, 25.0);
const COMBED: f32 = 23.0;
/// The two arms in front: the shoulder, the elbow and the wrist of the one on the left. (Both lengths of it are the same, or it would turn over whenever it is folded.)
const SHOULDER: Vec3 = Vec3::new(8.0, 22.0, -28.0);
const ELBOW: Vec3 = Vec3::new(34.2, 31.0, -31.0);
const HOLDS: Vec3 = Vec3::new(11.6, 44.0, -38.0);
/// How far it is from there to the points of the tongs, and to the other end.
const NIP: f32 = 10.0;
const POINT: f32 = 10.6;
/// The middle of the kettle, as high as what is in it.
const KETTLE: Vec3 = Vec3::new(0.0, 38.6, 1.0);
/// The hole in the slab; and under it, where the last one stands.
const HOLE: Vec3 = Vec3::new(49.0, SLAB, -13.0);
const LAST: Vec3 = Vec3::new(49.0, 2.6, -13.0);
/// How high the eye in the crown of it is, by which it is let down.
const EYE: f32 = 13.6;

/// What it is made of: skin, what is behind the doors, what it is edged with, the slab, and what is left of somebody; and the two colours.
#[derive(Clone, Copy)]
struct Coat {
    skin: (&'static str, Rgb),
    dark: (&'static str, Rgb),
    trim: (&'static str, Rgb),
    slab: (&'static str, Rgb),
    shell: (&'static str, Rgb),
    ghost: [Rgb; 2],
}
impl Coat {
    fn of(k: &Skin) -> Coat {
        let (skin, dark, trim, slab) = match (k.tier, k.kuro) {
            (0, _) => (("rust_plate", hx(0xD8C8B8)), ("rust_heavy", hx(0x907868)), ("rust_plate", W), ("rust_heavy", W)),
            (1, false) => (("tin", hx(0xD0CCB8)), ("cast_black", W), ("copper", W), ("slate_rock", W)),
            (2, false) => (("ceramic", hx(0xE2D8C0)), ("cast_black", W), ("brass", OILED), ("black_marble", hx(0xE0D8D0))),
            (3, false) => (("ceramic", hx(0xF4ECDC)), ("cast_black", W), ("brass", W), ("black_marble", W)),
            (_, false) => (("ceramic", W), ("cast_black", W), ("gold", W), ("black_marble", W)),
            (1, true) => (("steel_dark", W), ("cast_black", W), ("brushed", W), ("slate_rock", hx(0xA0A0B0))),
            (2, true) => (("cladding_black", W), ("red_lacquer", hx(0x906868)), ("brushed", W), ("black_marble", hx(0xA0A0B8))),
            (3, true) => (("cladding_black", W), ("red_lacquer", hx(0xB08080)), ("gold", W), ("black_marble", W)),
            (_, true) => (("lacquer_gold", W), ("red_lacquer", hx(0xC08080)), ("gold", W), ("cladding_black", W)),
        };
        // (where they are black they put a white face on whoever is dead)
        let shell = match (k.tier, k.kuro) { (0, _) | (_, false) => skin, (1, _) => ("brushed", hx(0xC8C8D0)), _ => ("ceramic", hx(0xF0E8E4)) };
        Coat { skin, dark, trim, slab, shell, ghost: if k.kuro { [hx(0xFF7AB8), hx(0x7AE8FF)] } else { [hx(0xFFB860), hx(0x9CC4FF)] } }
    }
}

/// Which side a place is on: the first is to the right of whoever stands before it.
fn side(i: usize) -> f32 {
    LR[i.min(1)]
}
/// How a hand is turned as it is drawn; and a place on it: so far to the outside, so high, and so far behind the end of the neck it holds.
fn drawn(q: f32) -> Quat {
    Quat::from_rotation_y((q * TURNED).to_radians())
}
fn on(q: f32, [o, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(q * SEAT[0], SEAT[1], 0.0) + drawn(q) * Vec3::new(q * o, y, z)
}
/// A finger as it is drawn: its root, its middle joint, where it bends a little more, and the end of it.
fn finger(q: f32, n: usize) -> [Vec3; 4] {
    let [o, y, l1, l2, _] = KNUCKLE[n];
    let bend = |a: f32, wide: f32| { let (s, c) = a.to_radians().sin_cos(); (drawn(q) * Vec3::new(q * o * wide, c, -s)).normalize() };
    let a = on(q, [o, y, WRIST]);
    let b = a + bend(LEANT, 0.012) * l1;
    let c = b + bend(BENT, 0.007) * l2 * 0.5;
    [a, b, c, c + bend(BENT + 7.0, 0.007) * l2 * 0.56]
}
fn way(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}

/// The way round that it is seen from the other side of `from`.
fn facing(q: [Vec3; 4], from: Vec3) -> [Vec3; 4] {
    let n = (q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2]);
    if n.dot((q[0] + q[1] + q[2] + q[3]) * 0.25 - from) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }
}
/// Faces over so many points each way, that all look away from `from`.
fn sheet(m: &mut M, rows: &[Vec<Vec3>], from: Vec3, t: &str, c: Rgb) {
    let mut v = vec![];
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for r in rows.windows(2) {
        for i in 0..r[0].len() - 1 {
            // (where they come together in a point it is the point that they begin with, or there would be no saying which way they look)
            let q = if r[1][i].distance(r[1][i + 1]) < 1e-3 { [r[1][i], r[0][i], r[0][i + 1], r[1][i + 1]] } else { [r[0][i], r[1][i], r[1][i + 1], r[0][i + 1]] };
            for x in q {
                (lo, hi) = (lo.min(x), hi.max(x));
            }
            v.push((facing(q, from), 0.0));
        }
    }
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
}
/// A pipe with `n` sides that has no ends, because they are inside something else.
fn tube(m: &mut M, p: &[Vec3], r: &[f32], n: usize, t: &str, c: Rgb) {
    let last = p.len() - 1;
    let thick = |i: usize| r[i.min(r.len() - 1)];
    let along = |i: usize| (p[(i + 1).min(last)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    // (carried along, so that it does not twist where it bends)
    let mut x = Quat::from_rotation_arc(Vec3::Y, along(0)) * Vec3::X;
    let mut rings: Vec<Vec<Vec3>> = vec![];
    for (i, o) in p.iter().enumerate() {
        x = x.reject_from(along(i)).normalize_or(along(i).any_orthonormal_vector());
        let z = x.cross(along(i));
        rings.push((0..=n).map(|k| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); *o + (x * c + z * s) * thick(i) }).collect());
    }
    let mut from = 0.0;
    for i in 0..last {
        let (mid, l) = ((p[i] + p[i + 1]) * 0.5, p[i + 1] - p[i]);
        let w = thick(i).max(thick(i + 1));
        let v: Vec<_> = (0..n).map(|k| (facing([rings[i + 1][k], rings[i][k], rings[i][k + 1], rings[i + 1][k + 1]], mid), from)).collect();
        m.faces(mid, Vec3::new(w, l.length() * 0.5, w) * 0.96, Quat::from_rotation_arc(Vec3::Y, l.normalize_or(Vec3::Y)), t, c, v);
        from += l.length();
    }
}
/// A spike: four faces, and what it stands on is not drawn.
fn thorn(m: &mut M, root: Vec3, tip: Vec3, x: Vec3, z: Vec3, t: &str, c: Rgb) {
    let f = [root - x, root + z, root + x, root - z];
    m.faces((root + tip) * 0.5, ((tip - root).abs() * 0.5).max(Vec3::splat(0.3)), Quat::IDENTITY, t, c, (0..4).map(|i| (facing([tip, f[i], f[(i + 1) % 4], tip], root), 0.0)));
}
/// Something flat and round with a picture on it, the whole of it.
fn disc(m: &mut M, o: Vec3, out: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::NEG_Z);
    let x = up.cross(out);
    let at = |k: usize| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); o + (x * c + up * s) * r };
    let from = m.q.len();
    m.faces(o, Vec3::splat(r * 0.7), Quat::IDENTITY, t, c, (0..n).step_by(2).map(|k| (facing([o, at(k + 2), at(k + 1), at(k)], o - out), 0.0)));
    for q in &mut m.q[from..] {
        q.uv = q.p.map(|v| Vec2::new(0.5 - (v - o).dot(x) / r * 0.44, 0.5 - (v - o).dot(up) / r * 0.44));
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let u = Coat::of(&k);
    // (it is lit as well while somebody has it going)
    let lit = f > 0.5 || f == GOING;
    slab(m, &u);
    crypt(m, &k, &u);
    for i in 0..2 {
        hand(m, &k, &u, i, lit);
    }
    loom(m, &k, &u, lit);
    kettle(m, &k, &u, lit);
    for i in 0..2 {
        arm(m, &k, &u, i);
    }
    things(m, &u, lit);
}

/// What the hands stand on.
fn slab(m: &mut M, u: &Coat) {
    let (lo, hi) = (SLAB - 4.4, SLAB);
    // ---- there is a hole in it
    let mut slab = |x0: f32, x1: f32, z0: f32, z1: f32| m.t((x0 + x1) * 0.5, lo, (z0 + z1) * 0.5, x1 - x0, hi - lo, z1 - z0, u.slab.0, u.slab.1);
    let (x0, x1, z0, z1) = (HOLE.x - 7.4, HOLE.x + 7.4, HOLE.z - 7.4, HOLE.z + 7.4);
    slab(-62.0, x0, -25.0, 36.0);
    slab(x0, x1, z1, 36.0);
    slab(x0, x1, -25.0, z0);
    slab(x1, 62.0, -25.0, 36.0);
    m.lathe(HOLE.into(), [0.0, 1.0, 0.0], &[[7.4, -4.4], [7.4, 0.9], [9.6, 0.7], [10.4, 0.0]], 10, u.trim.0, u.trim.1);
    // ---- and a groove, for each of the wrists: from its place to the middle, and out again to the front
    for q in LR {
        for (wide, up, t, c) in [(5.0f32, 0.10f32, u.trim.0, u.trim.1), (3.2, 0.20, "cast_black", hx(0x605860))] {
            let edge = |s: f32| (0..=6).map(|i| { let at = |i: usize| Vec3::new(q * TRACK[i][0], hi, TRACK[i][1]); let d = (at((i + 1).min(6)) - at(i.saturating_sub(1))).normalize(); at(i) + d.cross(Vec3::Y) * s * wide * 0.5 + Vec3::Y * up }).collect::<Vec<_>>();
            sheet(m, &[edge(-1.0), edge(1.0)], Vec3::Y * -90.0, t, c);
        }
    }
}

/// One of the two: a cuff, a wrist, a palm with somebody in the hollow of it, four fingers and a thumb; and a door in the back.
fn hand(m: &mut M, k: &Skin, u: &Coat, i: usize, lit: bool) {
    let q = side(i);
    let at = |o: f32, y: f32, z: f32| on(q, [o, y, z]);
    let p = |o: f32, y: f32, z: f32| on(q, [o, y, z]).to_array();
    let (skin, tint) = u.skin;
    let out = drawn(q) * Vec3::Z;
    let across = drawn(q) * Vec3::new(q, 0.0, 0.0);
    m.joint(HAND[i], p(0.0, 0.0, 0.0), |m| {
        // ---- a cuff, with a stud in it, and what comes out of that
        m.lathe(p(0.0, SLAB - SEAT[1], WRIST), [0.0, 1.0, 0.0], &[[8.6, 0.3], [9.4, 7.4], [8.7, 8.2], [6.4, 7.2]], 8, skin, tint.scale(0.95));
        thorn(m, at(0.0, -16.6, WRIST + 8.4), at(0.0, -16.6, WRIST + 10.4), across * 1.5, Vec3::Y * 1.5, u.trim.0, u.trim.1);
        tube(m, &[at(0.0, -20.0, WRIST), at(0.0, -13.0, WRIST), at(0.0, -7.0, WRIST - 0.4)], &[6.2, 5.6, 7.0], 8, skin, tint);
        // the ball of the thumb, the edge of the hand, and the row of knuckles
        tube(m, &[at(3.0, -13.0, WRIST), at(8.4, -5.0, WRIST - 1.4), at(10.0, 4.0, WRIST - 1.0), at(9.4, 13.0, WRIST - 0.2), at(7.6, 20.4, WRIST)], &[4.0, 4.4, 3.4, 2.9, 3.2], 6, skin, tint);
        tube(m, &[at(-3.0, -13.0, WRIST), at(-8.0, -5.0, WRIST - 0.6), at(-9.4, 4.0, WRIST - 0.6), at(-8.8, 12.0, WRIST - 0.2), at(-6.8, 18.6, WRIST)], &[4.0, 3.8, 3.2, 2.8, 2.9], 6, skin, tint);
        tube(m, &[at(8.4, 19.4, WRIST), at(2.9, 21.6, WRIST + 0.4), at(-2.0, 20.8, WRIST + 0.4), at(-7.4, 17.8, WRIST)], &[2.9, 3.3, 3.2, 2.7], 6, skin, tint);
        // ---- what somebody sits in: a dish, on what is left of a wrist bone
        tube(m, &[at(0.0, -9.0, WRIST - 3.0), at(0.0, -4.6, 7.0), at(0.0, -1.6, 1.0)], &[2.0, 1.4, 2.0], 5, k.bone, k.tint);
        m.lathe(p(0.0, 0.0, 0.0), [0.0, 1.0, 0.0], &[[1.6, -2.6], [4.9, -1.3], [4.7, -0.2], [0.0, -0.6]], 8, u.trim.0, u.trim.1);
        // ---- the hollow of it: a pad, and in the middle of that a glass, that sees what somebody looks like from behind
        m.lathe(p(0.0, 7.4, 11.0), (-out).to_array(), &[[8.8, -1.6], [8.0, 0.7], [3.6, 0.7], [2.9, 0.2]], 8, "leather", hx(0xA08478));
        disc(m, at(0.0, 7.4, 10.7), -out, 3.2, 8, "lens", W);
        // ---- the back of it, when that is open: one sees into somebody. There are the backs of the eyes
        let ring = |w: f32, h: f32, z: f32| (0..=8).map(|n| { let (s, c) = (n as f32 / 8.0 * TAU).sin_cos(); at(HOLLOW[0] + s * w, HOLLOW[1] + c * h, z) }).collect::<Vec<_>>();
        sheet(m, &[ring(7.0, 9.4, 15.0), ring(4.6, 6.6, 11.8), ring(0.0, 0.0, 11.6)], at(0.0, 7.4, 60.0), u.dark.0, u.dark.1.scale(0.7));
        sheet(m, &[ring(8.4, 10.8, 14.6), ring(7.0, 9.4, 15.0)], at(0.0, 7.4, 4.0), k.bone, k.tint);
        for x in LR {
            m.lathe(p(x * 2.7, 9.4, 11.6), out.to_array(), &[[1.7, 0.0], [1.3, 1.2], [0.0, 1.7]], 5, "wax", hx(0xF0E8E0));
            tube(m, &[at(x * 2.7, 9.4, 13.0), at(x * 1.8, 6.6, 13.6), at(x * 0.6, 1.0, 13.0)], &[0.5, 0.4, 0.4], 3, "cable_red", W);
        }
        m.joint(LAMP[i], p(HOLLOW[0], HOLLOW[1], HOLLOW[2]), |m| {
            m.glow = lit;
            // (it is wound up like wool, and there is more of it than one would think)
            for (a, r, y) in [(0.0f32, 3.9f32, 1.2f32), (60.0, 3.6, -1.4), (120.0, 3.3, 0.4)] {
                let d = Quat::from_axis_angle(out, a.to_radians()) * Vec3::Y;
                m.lathe(p(0.0, HOLLOW[1] + y, HOLLOW[2]), d.to_array(), &[[r * 0.4, -r], [r, -r * 0.3], [r, r * 0.3], [r * 0.4, r]], 6, "hair", u.ghost[i].scale(1.0 - a * 0.002));
            }
            m.glow = false;
        });
        let [w, y0, y1, z] = DOOR;
        for (n, x) in [1.0f32, -1.0].into_iter().enumerate() {
            // two leaves, that meet in the middle; and clasps on the one of them
            m.joint(LEAF[i][n], p(x * (w + 0.8), 7.0, z), |m| {
                let line = |y: f32, h: f32| vec![at(x * (w + 0.8), y, z), at(x * w * 0.62, y + h * 0.4, z + 2.4), at(x * 0.1, y + h, SEAM)];
                let rows = [line(y0, -1.6), line((y0 + y1) * 0.5, 0.0), line(y1, 1.8)];
                sheet(m, &rows, at(0.0, 7.0, 0.0), skin, tint.scale(1.0 - 0.03 * n as f32));
                sheet(m, &rows.clone().map(|r| r.iter().map(|v| *v - out * 0.7).collect()), at(0.0, 7.0, 60.0), u.dark.0, u.dark.1);
                m.taper(p(x * (w + 0.8), y0 + 1.0, z + 0.2), p(x * (w + 0.8), y1 - 1.0, z + 0.2), [1.4, 1.4], [1.4, 1.4], 45.0, u.trim.0, u.trim.1);
                if n == 0 {
                    for y in CLASP {
                        m.taper(p(2.2, y, SEAM - 0.1), p(-1.7, y + 0.5, SEAM + 0.2), [1.3, 0.9], [0.8, 0.8], 0.0, u.trim.0, u.trim.1);
                    }
                }
            });
        }
        // ---- fingers, and on the end of each a thimble, that has a hole
        for n in 0..4 {
            let r = KNUCKLE[n][4];
            let [a, b, c, e] = finger(q, n);
            m.joint(FINGER[i] + n as u8, a.into(), |m| {
                tube(m, &[a.lerp(b, -0.06), a.lerp(b, 0.62), b], &[r, r * 0.80, r * 0.92], 6, skin, tint);
                m.joint(TIP[i] + n as u8, b.into(), |m| {
                    // (a pin through it, to turn on)
                    m.taper((b - across * r * 1.08).into(), (b + across * r * 1.08).into(), [2.0, 2.0], [2.0, 2.0], 45.0, u.trim.0, u.trim.1);
                    tube(m, &[b.lerp(c, -0.06), b.lerp(c, 0.5), c, c.lerp(e, 0.5)], &[r * 0.90, r * 0.76, r * 0.82, r * 0.68], 6, skin, tint);
                    tube(m, &[c.lerp(e, 0.42), c.lerp(e, 0.80), e], &[r * 0.76, r * 0.64, r * 0.16], 5, u.trim.0, u.trim.1);
                });
                if n == 2 {
                    // (each of them wears a ring)
                    m.lathe(a.lerp(b, 0.34).into(), (b - a).to_array(), &[[r * 0.90, -0.9], [r * 1.12, 0.0], [r * 0.86, 0.9]], 6, "gold", W);
                }
            });
        }
        // ---- and a thumb: along the jaw, and round to the front, under the chin
        m.joint(THUMB[i], p(9.6, -4.4, WRIST - 3.0), |m| {
            tube(m, &[at(8.6, -6.0, WRIST - 1.0), at(11.0, -4.4, WRIST - 7.0), at(11.4, -3.8, 1.0)], &[3.7, 3.0, 2.6], 6, skin, tint);
            m.taper(p(8.8, -3.8, 0.8), p(14.0, -3.8, 0.8), [2.0, 2.0], [2.0, 2.0], 45.0, u.trim.0, u.trim.1);
            tube(m, &[at(11.4, -3.8, 1.8), at(10.8, -3.4, -4.4), at(8.8, -3.2, -9.0), at(7.2, -3.2, -11.0)], &[2.6, 2.3, 2.3, 1.9], 6, skin, tint);
            tube(m, &[at(7.9, -3.2, -10.2), at(6.2, -3.2, -12.0), at(5.0, -3.2, -12.9)], &[2.2, 1.8, 0.4], 5, u.trim.0, u.trim.1);
        });
    });
}
/// How high the clasps are on a door.
const CLASP: [f32; 3] = [-0.6, 6.6, 13.8];

/// What is over them: two ribs that come up from behind and lean forward, a bar, the band that hangs from it, and what beats that home.
fn loom(m: &mut M, k: &Skin, u: &Coat, lit: bool) {
    let v = Vec3::new;
    for q in LR {
        tube(m, &[v(q * 23.0, SLAB - 1.0, 31.0), v(q * 21.6, 46.0, 34.0), v(q * 17.0, 68.0, 33.0), v(q * 11.0, RAIL.y, RAIL.z), v(q * 7.0, 101.6, 11.0), v(q * 6.0, BAR.y, BAR.z)], &[4.2, 2.6, 2.3, 2.1, 1.7, 2.0], 5, k.bone, k.tint);
        tube(m, &[v(q * 21.0, 47.0, 33.4), v(q * 12.0, 56.0, 34.0), v(0.0, 64.0, 33.0)], &[1.8, 1.3, 1.7], 5, k.bone, k.tint.scale(0.95));
    }
    m.round([-12.4, RAIL.y, RAIL.z], [12.4, RAIL.y, RAIL.z], 1.3, 1.3, 6, u.trim.0, u.trim.1);
    m.round([-9.0, BAR.y, BAR.z], [9.0, BAR.y, BAR.z], 1.7, 1.7, 6, u.trim.0, u.trim.1);
    m.joint(BAND, (BAR - Vec3::Y).into(), |m| {
        m.glow = lit;
        for n in 0..6 {
            // by turns the one's and the other's
            let (x0, x1) = (-3.9 + 1.3 * n as f32, -2.6 + 1.3 * n as f32);
            let bow = |x: f32| BAR.z + 0.05 * x * x;
            m.film([[x1, BAR.y - 1.0, bow(x1)], [x1, BAR.y - 1.0 - BANDED, bow(x1)], [x0, BAR.y - 1.0 - BANDED, bow(x0)], [x0, BAR.y - 1.0, bow(x0)]], "knit", u.ghost[n % 2]);
        }
        m.glow = false;
    });
    m.joint(COMB, RAIL.into(), |m| {
        // (it goes up and down about the bar behind it)
        for q in LR {
            m.taper([q * 7.0, RAIL.y, RAIL.z], [q * 6.4, RAIL.y, RAIL.z - COMBED + 4.0], [1.6, 2.2], [1.1, 1.5], 0.0, k.bone, k.tint);
        }
        m.taper([-7.2, RAIL.y, RAIL.z - COMBED + 3.6], [7.2, RAIL.y, RAIL.z - COMBED + 3.6], [1.6, 1.5], [1.6, 1.5], 0.0, u.trim.0, u.trim.1);
        for i in 0..7 {
            let o = v(-4.8 + 1.6 * i as f32, RAIL.y, RAIL.z - COMBED + 3.0);
            thorn(m, o, o - v(0.0, 0.6, 5.0), Vec3::X * 0.36, Vec3::Y * 0.6, "brushed", W);
        }
    });
}

/// Something that sets. It has to be kept warm, and stirred.
fn kettle(m: &mut M, k: &Skin, u: &Coat, lit: bool) {
    let o = KETTLE;
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.6, -6.8], [5.8, -5.8], [7.2, -2.4], [6.4, 1.4], [7.2, 2.2], [6.4, 2.6], [5.6, 0.0]], 8, u.trim.0, u.trim.1.scale(0.86));
    m.glow = lit;
    disc(m, o + Vec3::Y * 0.1, Vec3::Y, 5.9, 8, "beer", hx(0xC08850));
    m.glow = false;
    // three legs, and a fire
    for i in 0..3 {
        let d = way(60.0 + 120.0 * i as f32);
        tube(m, &[o + d * 5.6 - Vec3::Y * 4.4, o + d * 7.8 - Vec3::Y * 8.0, o + d * 7.0 - Vec3::Y * 11.6], &[1.2, 0.9, 1.1], 4, k.bone, k.tint);
    }
    m.glow = lit;
    for i in 0..5 {
        let d = way(i as f32 * 72.0);
        let r = o + d * 2.4 - Vec3::Y * 11.4;
        thorn(m, r, r + Vec3::Y * (3.4 + 1.6 * m.s.h(40 + i)) - d * 0.6, d.cross(Vec3::Y) * 0.9, d * 0.9, if lit { "lamp_warm" } else { "cast_black" }, if lit { hx(0xFFB050) } else { W });
    }
    m.glow = false;
    m.taper([o.x, SLAB, o.z], [o.x, SLAB + 0.9, o.z], [8.6, 8.6], [7.8, 7.8], 45.0, "cast_black", W);
}

/// Two thin arms in front, for whatever is too fine for hands of that size: tongs on the end of each, and on the other end of the one a needle, and of the other an iron.
fn arm(m: &mut M, k: &Skin, u: &Coat, i: usize) {
    let q = side(i);
    let v = |v: Vec3| Vec3::new(v.x * q, v.y, v.z);
    let (a, b, c) = (v(SHOULDER), v(ELBOW), v(HOLDS));
    tube(m, &[a + Vec3::new(-q * 3.0, 2.0, 5.0), a + Vec3::new(-q * 1.0, 0.6, 2.0), a], &[2.6, 1.8, 2.2], 5, k.bone, k.tint);
    let side = (b - a).cross(c - b).normalize_or(Vec3::X);
    let pin = |m: &mut M, o: Vec3, r: f32| m.taper((o - side * r).into(), (o + side * r).into(), [r * 1.5; 2], [r * 1.5; 2], 45.0, u.trim.0, u.trim.1);
    let [i0, i1, i2] = ARM[i];
    m.joint(i0, a.into(), |m| {
        pin(m, a, 2.2);
        let d = (b - a).normalize();
        tube(m, &[a, a.lerp(b, 0.14), a.lerp(b, 0.56), a.lerp(b, 0.92), b], &[1.2, 1.8, 1.0, 1.5, 1.1], 5, k.bone, k.tint);
        let o = side.cross(d);
        tube(m, &[a + d * 2.0 + o * 1.4, a.lerp(b, 0.42) + o * 2.1, b - d + o * 1.1], &[0.5, 0.9, 0.4], 4, "bio_sinew", hx(0x9A8A8A));
        m.joint(i1, b.into(), |m| {
            pin(m, b, 1.8);
            for s in LR {
                tube(m, &[b + side * s * 0.8, b.lerp(c, 0.5) + side * s * 1.0, c + side * s * 0.4], &[0.95, 0.6, 0.7], 4, k.bone, k.tint.scale(1.04));
            }
            m.joint(i2, c.into(), |m| tool(m, k, u, i, c));
        });
    });
}
/// Which way the tongs point as they are drawn, and which way is across from the one leg of them to the other.
fn tongs(i: usize) -> [Vec3; 2] {
    let q = side(i);
    let f = Vec3::new(-q * 0.42, 0.70, 0.58).normalize();
    [f, Vec3::new(q * 0.9, 0.42, 0.1).reject_from(f).normalize()]
}
fn tool(m: &mut M, k: &Skin, u: &Coat, i: usize, c: Vec3) {
    let [f, n] = tongs(i);
    let s = f.cross(n);
    let at = |a: f32, b: f32, h: f32| c + f * a + s * b + n * h;
    tube(m, &[at(-2.8, 0.0, 0.0), at(0.0, 0.0, 0.0), at(2.6, 0.0, 0.0)], &[0.8, 1.6, 1.0], 5, u.trim.0, u.trim.1);
    tube(m, &[at(1.6, 0.0, -0.6), at(5.6, 0.0, -1.5), at(NIP + 0.3, 0.0, -0.2)], &[0.7, 0.6, 0.16], 4, "brushed", W);
    m.joint(TONGS[i], at(1.8, 0.0, 0.5).into(), |m| tube(m, &[at(1.6, 0.0, 0.6), at(5.6, 0.0, 1.5), at(NIP + 0.3, 0.0, 0.2)], &[0.7, 0.6, 0.16], 4, "brushed", W));
    if i == 0 {
        thorn(m, at(-2.4, 0.0, 0.0), at(-POINT, 0.0, 0.0), s * 0.42, n * 0.42, "brushed", IVORY);
    } else {
        // a small iron, that has been lying in the kettle: it takes some of that up, and lays it on, and goes over it until it is flat
        tube(m, &[at(-2.4, 0.0, 0.0), at(-6.6, 0.0, 0.0)], &[0.5, 0.8], 4, k.bone, k.tint);
        m.taper(at(-6.0, 0.0, 0.0).into(), at(-8.4, 0.0, 0.0).into(), [1.6, 1.6], [3.6, 1.8], if side(i) > 0.0 { 0.0 } else { 90.0 }, "copper", W);
        m.taper(at(-8.4, 0.0, 0.0).into(), at(-POINT, 0.0, 0.0).into(), [3.6, 1.8], [2.6, 0.5], 0.0, "copper", W);
    }
}

/// A head with nobody in it and no hair on it, that somebody has opened from behind and not shut again: a mask, with ears. (Said from the end of the neck, looking to -z.)
fn husk(m: &mut M, u: &Coat, o: Vec3, turn: Quat, c: Rgb, face: bool) {
    // half of what one sees of it from the front, from the crown to the chin
    const LINE: [[f32; 2]; 5] = [[0.0, 13.0], [3.9, 11.8], [5.3, 8.4], [4.8, 4.4], [2.4, 1.0]];
    let at = |x: f32, y: f32, z: f32| o + turn * Vec3::new(x, y, z);
    let ring = |k: f32, z: f32| (0..=9).map(|n| { let [x, y] = LINE[if n < 5 { n } else { 9 - n }]; at(if n < 5 { x } else { -x } * k, 6.8 + (y - 6.8) * k, z) }).collect::<Vec<_>>();
    let mid = at(0.0, 6.6, 0.0);
    let mut rows = vec![ring(0.90, 3.8), ring(1.0, 0.4), ring(0.84, -4.0)];
    if face {
        rows.extend([ring(0.52, -5.1), ring(0.0, -5.5)]);
    }
    sheet(m, &rows, mid, u.shell.0, c);
    // one looks into it, and it is somebody's face from the inside
    sheet(m, &[ring(0.90, 3.8), ring(0.80, -2.4), ring(0.0, -4.4)], at(0.0, 6.6, 60.0), u.shell.0, c.scale(0.52));
    m.taper(at(0.0, -0.6, 0.2).into(), at(0.0, 1.8, 0.2).into(), [4.4, 4.4], [5.0, 5.4], 0.0, "cast_black", W);
    for x in LR {
        thorn(m, at(x * 4.9, 7.0, 0.8), at(x * 6.0, 7.5, 1.9), turn * Vec3::Y * 1.9, turn * Vec3::Z * 0.8, u.shell.0, c.scale(0.94));
        // (nothing is left of whoever it looked like)
        let mut hole = |z0: f32, z1: f32, from: Vec3| sheet(m, &[vec![at(x * 0.9, 7.7, z0), at(x * 3.2, 7.6, z1)], vec![at(x * 0.9, 6.0, z0), at(x * 3.2, 6.0, z1)]], from, "cast_black", hx(0x383038));
        hole(-3.9, -2.5, at(0.0, 6.6, 60.0));
        if face {
            hole(-5.66, -4.95, mid);
        }
    }
    if face {
        thorn(m, at(0.0, 5.4, -5.0), at(0.0, 4.6, -6.6), turn * Vec3::X * 0.8, turn * Vec3::Y * 1.4, u.shell.0, c);
    }
}

/// Under the slab: a floor, a wall, legs that are bones, and arches between them; and there they stand, with their faces to the wall.
fn crypt(m: &mut M, k: &Skin, u: &Coat) {
    let v = Vec3::new;
    m.t(0.0, 0.0, 2.0, 118.0, 2.0, 46.0, k.plate, k.coat);
    m.t(0.0, 2.0, 14.0, 114.0, SLAB - 6.4, 1.6, "cast_black", hx(0xB0A8A8));
    for x in [-58.5f32, -19.0, 19.0, 58.5] {
        tube(m, &[v(x, 0.5, -22.0), v(x, 5.0, -22.6), v(x, 13.0, -22.0), v(x, 20.0, -22.6), v(x, SLAB - 3.0, -22.0)], &[4.0, 2.4, 1.9, 2.4, 3.8], 5, k.bone, k.tint);
        if x.abs() > 40.0 {
            tube(m, &[v(x, 0.5, 31.0), v(x, 12.0, 31.6), v(x, SLAB - 3.0, 31.0)], &[4.0, 2.2, 3.8], 5, k.bone, k.tint.scale(0.95));
        }
    }
    for (x, w) in [(-38.75f32, 18.6f32), (0.0, 17.8), (38.75, 18.6)] {
        for q in LR {
            tube(m, &[v(x + q * w, 8.0, -21.6), v(x + q * (w - 1.4), 14.6, -23.0), v(x + q * 10.0, 20.6, -23.8), v(x + q * 0.4, SLAB - 3.4, -24.0)], &[0.8, 1.7, 1.6, 1.1], 4, k.bone, k.tint);
        }
    }
    // (each of them a little different from the next)
    let round = Quat::from_rotation_y(PI);
    for (n, (x, z)) in [(-49.0f32, -4.0f32), (-32.0, -1.0), (-9.0, -4.0), (8.0, 0.0), (30.0, -2.0)].into_iter().enumerate() {
        let h = |i: i64| m.s.h(60 + n as i64 * 4 + i) - 0.5;
        let c = u.shell.1.scale([0.84, 0.70, 0.92, 0.62, 0.78][n]);
        let turn = Quat::from_rotation_y(h(0) * 0.5) * round * Quat::from_rotation_z(h(1) * 0.16);
        husk(m, u, Vec3::new(x, 2.8, z), turn, c, false);
    }
    m.joint(SHELL, LAST.into(), |m| {
        husk(m, u, LAST, round, u.shell.1.scale(0.9), true);
        // (the eye in the crown of it, that it is let down by)
        m.taper((LAST + Vec3::Y * 12.4).into(), (LAST + Vec3::Y * EYE).into(), [1.5, 0.8], [1.2, 0.6], 0.0, u.trim.0, u.trim.1);
    });
}

fn things(m: &mut M, u: &Coat, lit: bool) {
    // ---- what has been brought: flowers in paper; two of them in one frame; and candles
    let o = Vec3::new(-10.0, SLAB, -18.0);
    let d = Vec3::new(0.86, 0.16, -0.3).normalize();
    tube(m, &[o + Vec3::Y * 0.9 - d * 5.0, o + Vec3::Y * 1.4, o + Vec3::Y * 2.0 + d * 5.0], &[0.9, 1.3, 2.6], 5, "paper", W);
    for i in 0..5 {
        let h = |n: i64| m.s.h(90 + i * 3 + n) - 0.5;
        let c = o + Vec3::Y * 2.2 + d * (6.0 + h(0) * 2.0) + Vec3::new(0.0, h(1) * 3.0, h(2) * 5.0);
        thorn(m, c + d * 1.4, c - d * 0.8, Vec3::Z * 1.3, Vec3::Y * 1.3, "paper", hx([0xF0E4D8, 0xE8B0A8, 0xF4ECDC, 0xD8A0A8, 0xF0E0D0][i as usize]));
    }
    let o = Vec3::new(12.0, SLAB, -17.4);
    m.r(o.x, o.y + 3.4, o.z + 0.4, 9.6, 6.6, 0.8, [-14.0, -8.0, 0.0], u.trim.0, u.trim.1);
    for q in LR {
        m.pic(o.x + q * 2.2, o.y + 1.0, o.z - 0.16 + q * 0.3, 4.0, 4.9, [-14.0, -8.0, 0.0], "art_face", if q > 0.0 { W } else { hx(0xC8D0E0) });
    }
    // (and two cups. One of them has been turned over)
    for (x, z, up) in [(-43.0f32, -19.6f32, 1.0f32), (-50.0, -16.6, -1.0)] {
        let o = Vec3::new(x, SLAB + 2.4, z);
        m.lathe(o.into(), [0.0, up, 0.0], &[[1.3, -2.4], [2.1, -1.4], [2.6, 2.3], [2.2, 2.3], [1.6, -0.6]], 7, "porcelain", W);
        if up > 0.0 {
            disc(m, o + Vec3::Y * 1.3, Vec3::Y, 2.3, 6, "beer", hx(0x704020));
        }
    }
    for (x, z, h) in [(-54.0f32, 29.0f32, 9.0f32), (54.0, 29.0, 6.4)] {
        m.candle(x, SLAB, z, 3.0, h, lit);
    }
    // ---- threads, and what is in a throat
    for n in 0..6 {
        m.joint(THREAD + n, TIED.into(), |m| {
            m.glow = lit;
            tube(m, &[TIED, TIED + Vec3::Y * 10.0], &[0.28], 4, "wax", u.ghost[(n / 3) as usize]);
            m.glow = false;
        });
    }
    for i in 0..2 {
        let o = on(side(i), THROAT);
        m.joint(VOICE[i], o.into(), |m| {
            // a ring, two reeds in it, and a small bag that was full of air
            m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.0, 0.9], [2.8, 1.2], [2.8, 2.3], [2.0, 2.6]], 6, u.trim.0, u.trim.1);
            for x in LR {
                thorn(m, o + Vec3::new(x * 1.5, 1.2, 0.0), o + Vec3::new(x * 0.3, 4.1, 0.0), Vec3::X * 0.3, Vec3::Z * 1.2, "brushed", W);
            }
            m.glow = lit;
            tube(m, &[o + Vec3::Y * 1.4, o - Vec3::Y * 1.0, o - Vec3::Y * 4.2], &[1.6, 2.7, 0.2], 6, "wax", u.ghost[i]);
            m.glow = false;
        });
    }
}
/// Where the threads are drawn.
const TIED: Vec3 = Vec3::new(0.0, 90.0, 3.0);

// ---------------------------------------------------------------------------------------- who is in it

/// One of the two, as far as that matters to it.
#[derive(Clone, Copy)]
struct Guest {
    here: bool,
    awake: bool,
    /// how frightened, from where it begins to be worth doing something about it
    fear: f32,
    voice: f32,
}
/// What it is given is whoever came first; and that may be somebody in the other one, if there is nobody in this.
fn other_one(c: &Cue) -> bool {
    !c.seats[0].here && c.load.is_some_and(|l| l.to == 1)
}
fn guest(c: &Cue, i: usize) -> Guest {
    let s = &c.seats[i];
    let (here, awake, fear, voice) = match c.load.filter(|_| i == other_one(c) as usize) {
        Some(l) => (true, l.soul && l.awake, l.fear, c.voice.max(s.voice)),
        None => (s.here || i > 0 && c.has(i as u8), s.awake > 0.5, s.fear, s.voice),
    };
    let here = here && !(i == 1 && alone(c));
    Guest { here, awake, fear: if awake { ease(((fear - 0.3) / 0.6).clamp(0.0, 1.0)) } else { 0.0 }, voice: voice.clamp(0.0, 1.0) }
}
/// Is there anybody in the first of them, or is that only a head, or nothing at all? (Somebody may set it going for the sake of it. Then it goes through all of that
/// with nothing between its fingers.)
fn soul(c: &Cue) -> bool {
    c.load.map_or(c.seats[0].here, |l| l.soul && !other_one(c))
}
/// Whoever stands there and looks on, by how near they are: nothing at all from five metres.
fn near(c: &Cue) -> f32 {
    c.eye.map_or(0.0, |e| 1.0 - ease(((e.x.hypot(e.z) - 92.0) / 70.0).clamp(0.0, 1.0)))
}
/// From when on there is only one of them. (If somebody still sits in the other one then nothing has been done to them, and it was all for show.)
fn alone(c: &Cue) -> bool {
    c.way == 0 && soul(c) && !c.has(1) && match c.beat.what { DARK => c.done(), TURN | DOWN | ASK | DONE => true, _ => false }
}

// ---------------------------------------------------------------------------------------- how it stands

/// Whatever can go from one way of standing to another.
trait Goes: Copy {
    fn to(self, o: Self, k: f32) -> Self;
}
impl Goes for f32 {
    fn to(self, o: f32, k: f32) -> f32 { self + (o - self) * k }
}
impl<T: Goes, const N: usize> Goes for [T; N] {
    fn to(self, o: [T; N], k: f32) -> [T; N] { std::array::from_fn(|i| self[i].to(o[i], k)) }
}
/// From wherever the beat before has left it to there, between two moments of this one. So nothing needs to know what came before it.
fn go<T: Goes>(c: &Cue, part: fn(&Cue) -> T, to: T, a: f32, b: f32) -> T {
    let k = c.from(a, b);
    if k >= 1.0 { to } else { was(c, part).to(to, k) }
}
/// How that stood at the end of the beat before.
fn was<T: Goes>(c: &Cue, part: fn(&Cue) -> T) -> T {
    part(&Cue { beat: c.was, was: Beat::new(IDLE, 6.0), k: 1.0, ..*c })
}

/// One of the great hands: how far along its groove, 0 where it rests, 1 where the two of them meet, 2 with its back to us, and so much farther from the middle than
/// that; and how many degrees it is turned to the middle, leans over whoever it holds, and leans to the outside, over and above that.
#[derive(Clone, Copy)]
struct Stand {
    s: f32,
    gap: f32,
    turn: f32,
    lean: f32,
    side: f32,
}
impl Goes for Stand {
    fn to(self, o: Stand, k: f32) -> Stand {
        Stand { s: self.s.to(o.s, k), gap: self.gap.to(o.gap, k), turn: self.turn.to(o.turn, k), lean: self.lean.to(o.lean, k), side: self.side.to(o.side, k) }
    }
}
impl Stand {
    fn at(s: f32, lean: f32) -> Stand {
        Stand { s, gap: 0.0, turn: 0.0, lean, side: 0.0 }
    }
}
/// Where in its groove that is: to the outside, to the back, and turned.
fn track(s: f32) -> [f32; 3] {
    let x = (s * 3.0).clamp(0.0, 6.0);
    let i = (x as usize).min(5);
    let k = x - i as f32;
    let [a, b, c, d] = [i.saturating_sub(1), i, i + 1, (i + 2).min(6)].map(|i| TRACK[i]);
    std::array::from_fn(|n| 0.5 * (2.0 * b[n] + (c[n] - a[n]) * k + (2.0 * a[n] - 5.0 * b[n] + 4.0 * c[n] - d[n]) * k * k + (3.0 * b[n] - a[n] - 3.0 * c[n] + d[n]) * k * k * k))
}
/// Where the neck is that a hand holds, and how whoever that is is turned. (It leans about its cuff, and that stays where it is.)
fn seat(c: &Cue, i: usize) -> Affine3A {
    let (q, h) = (side(i), stands(c)[i]);
    let [x, z, yaw] = track(h.s);
    let turn = Quat::from_rotation_y((q * (yaw + h.turn)).to_radians()) * Quat::from_rotation_z((-q * h.side).to_radians()) * Quat::from_rotation_x(-h.lean.to_radians());
    place(Vec3::new(q * (x + h.gap), SLAB, z) + turn * Vec3::new(0.0, SEAT[1] - SLAB, -WRIST), turn)
}
/// A place on a hand, said as in `on`, as it stands now; and a direction.
fn upon(c: &Cue, i: usize, [o, y, z]: [f32; 3]) -> Vec3 {
    seat(c, i).transform_point3(Vec3::new(side(i) * o, y, z))
}
fn toward(c: &Cue, i: usize, [o, y, z]: [f32; 3]) -> Vec3 {
    seat(c, i).transform_vector3(Vec3::new(side(i) * o, y, z)).normalize_or(Vec3::Y)
}
fn resting(c: &Cue, i: usize) -> Stand {
    let (g, o) = (guest(c, i), guest(c, 1 - i));
    let late = 0.45 * i as f32;
    let breath = c.sway(0.15, late);
    // which way one stands from there who has come to look
    let to = c.eye.map_or(0.0, |e| { let d = e - on(side(i), [0.0; 3]); ((-side(i) * d.x).atan2(-d.z).to_degrees() - TURNED).clamp(-24.0, 34.0) });
    let k = near(c);
    if !g.here {
        // an empty hand, held out to whoever comes
        let calm = Stand { turn: 3.0 * c.sway(0.031, late), side: 1.6 * c.sway(0.043, late), ..Stand::at(0.0, 3.0 + 1.3 * breath) };
        return calm.to(Stand { turn: to, side: -1.0 + 1.2 * c.sway(0.09, 0.0), ..Stand::at(0.0, 8.0 + 1.6 * c.sway(0.21, late)) }, k);
    }
    if !g.awake {
        // it rocks them
        return Stand { side: 2.6 * c.sway(0.10, late), ..Stand::at(0.0, -3.0 + 0.8 * breath) };
    }
    // every now and then it turns them round to each other, so that they see that there is somebody. (If there is nobody it does that as well)
    let wave = ease((0.5 + 0.9 * c.sway(0.024, 0.0)).clamp(0.0, 1.0)) * if o.here { 24.0 } else { 14.0 };
    Stand { turn: wave.to(to * 0.86 + 2.0 * c.sway(0.05, late), k), side: 0.8 * c.sway(0.07, late), ..Stand::at(0.0, 0.9 * breath + 5.0 * g.fear - 0.5 * g.voice) }
}
/// So many strokes of the comb it is into that: eight, or five if it does it in three goes. (`heard` counts along.)
fn stroke(c: &Cue) -> f32 {
    c.k * if c.beat.arg >> 5 & 3 > 1 { 5.0 } else { 8.0 }
}
fn stands(c: &Cue) -> [Stand; 2] {
    // (somebody with a deeper head needs more room)
    let gap = (c.load.map_or(6.0, |l| l.half.z) - 6.2).clamp(0.0, 3.0);
    let meet = Stand { gap, ..Stand::at(1.0, 6.0) };
    let away = Stand::at(2.0, 0.0);
    let all = |f: fn(&Cue, usize) -> Stand| [f(c, 0), f(c, 1)];
    match c.beat.what {
        IDLE => all(resting),
        MEET => {
            // one of them is a little shy; and the last of it is very slow
            let from = was(c, stands);
            [0, 1].map(|i| { let a = if i as u8 == c.beat.arg & 1 { 0.13 } else { 0.03 }; from[i].to(meet, 1.0 - (1.0 - c.from(a, 0.96)).powf(1.4)) })
        }
        TALK => {
            let v = go(c, stands, [meet; 2], 0.0, 0.2);
            let k = c.over(0.0, 0.15, 0.85, 1.0);
            [0, 1].map(|i| match c.beat.arg {
                // (asleep: to and fro, both together)
                2 => Stand { side: 4.0 * k * (c.since() * 1.25).sin(), ..v[i] },
                1 => Stand { lean: v[i].lean + 0.8 * k + 0.12 * k * (c.since() * 31.0 + i as f32).sin(), ..v[i] },
                _ => Stand { lean: v[i].lean + 0.7 * k * (c.since() * 1.1 + 1.7 * i as f32).sin(), side: 0.8 * k * (c.since() * 0.7).sin(), ..v[i] },
            })
        }
        AGAIN => {
            // it has begun to part them, and they had not finished
            let k = c.over(0.0, 0.34, 0.56, 0.98);
            [Stand { s: 1.0 - 0.17 * k, lean: 6.0 - 4.0 * k, ..meet }; 2]
        }
        PART => {
            let from = was(c, stands);
            [0, 1].map(|i| from[i].to(away, c.from(0.03 + 0.05 * i as f32, 0.97)))
        }
        OPEN => {
            let v = go(c, stands, [away; 2], 0.0, 0.3);
            [0, 1].map(|i| Stand { lean: v[i].lean - 3.0 * hump(c.from(0.34 + 0.08 * i as f32, 0.9)), ..v[i] })
        }
        SPIN => go(c, stands, [Stand { turn: 4.0, ..Stand::at(2.0, 3.0) }; 2], 0.0, 0.8),
        WEAVE | SNAP => {
            // they play, and it is not clear what
            let k = c.over(0.0, 0.12, 0.88, 1.0) * if c.is(SNAP) { 0.0 } else { 1.0 };
            let a = stroke(c) * PI;
            let mut v = go(c, stands, [Stand { turn: 4.0, ..Stand::at(2.0, 3.0) }; 2], 0.0, 0.2);
            for (i, v) in v.iter_mut().enumerate() {
                let s = [1.0, -1.0][i] * a.cos();
                let (lean, turn, gap) = match c.beat.arg & 7 { 0 => (2.6 * s, 2.0 * s, 0.0), 1 => (1.2 * s, 3.0 * (a * 0.5).cos(), 0.0), _ => (1.0 * s, 0.0, -2.2 * (a * 0.5).sin().abs()) };
                (v.lean, v.turn, v.gap) = (v.lean + lean * k, v.turn + turn * k, v.gap + gap * k);
            }
            if c.is(SNAP) {
                // it has got a fright, and holds still
                v[((c.beat.arg & 7) / 3 & 1) as usize].lean -= 5.0 * c.from(0.10, 0.15) * (1.0 - c.from(0.42, 0.7));
            }
            v
        }
        SHEAR => go(c, stands, [Stand::at(2.0, 1.0); 2], 0.0, 0.6),
        // the one that is to have it bows, so that it lies in there as in a drawer
        LAY => go(c, stands, [Stand { turn: 2.0, ..Stand::at(2.0, 7.0) }, Stand::at(2.0, -1.0)], 0.0, 0.5),
        SHUT => go(c, stands, [Stand::at(2.0, 1.5), Stand::at(2.0, -1.0)], 0.0, 0.9),
        SEW => { let mut v = go(c, stands, [Stand { turn: 3.0, ..Stand::at(2.0, 1.5) }, Stand::at(2.0, -1.0)], 0.0, 0.3); v[0].lean += 0.5 * (c.k * STITCHES as f32 * TAU).sin(); v }
        SET => go(c, stands, [Stand { turn: 1.0, ..Stand::at(2.0, 3.0) }, Stand::at(2.0, -1.0)], 0.0, 0.3),
        // it bends down over whoever it has
        DARK => go(c, stands, [Stand::at(2.0, 2.0), Stand { turn: -4.0, ..Stand::at(2.0, 6.0) }], 0.06, 0.62),
        TURN => { let from = was(c, stands); [from[0].to(Stand::at(2.0, 0.6 * c.sway(0.2, 0.0)), c.k), from[1].to(Stand { turn: -6.0, ..Stand::at(0.0, 4.0) }, c.from(0.0, 0.70))] }
        DOWN => { let mut v = go(c, stands, [Stand::at(2.0, 0.6 * c.sway(0.2, 0.0)), Stand { turn: -6.0, ..Stand::at(0.0, 4.0) }], 0.0, 0.2); v[1] = v[1].to(Stand::at(0.0, 1.0), c.from(0.42, 0.9)); v }
        ASK => {
            // together again. There is only one of them; and it waits for what they will say
            let from = was(c, stands);
            let mut v = [0, 1].map(|i| from[i].to(meet, 1.0 - (1.0 - c.from([0.0, 0.05][i], 0.52)).powf(1.3)));
            v[1].lean -= 3.0 * c.from(0.80, 1.0);
            v
        }
        LOOK => go(c, stands, [Stand { turn: 3.0, ..Stand::at(2.0, 5.0) }, Stand::at(2.0, 2.0)], 0.0, 0.5),
        // ---- the voices
        COME => go(c, stands, [Stand { turn: -4.0, ..Stand::at(0.0, 1.0) }; 2], 0.0, 0.9),
        CHIN => go(c, stands, [Stand { turn: -5.0, ..Stand::at(0.0, -9.0) }; 2], 0.0, 0.85),
        TAKE => {
            let mut v = go(c, stands, [Stand { turn: -5.0, ..Stand::at(0.0, -9.0) }; 2], 0.0, 0.2);
            // (it comes out with a jerk)
            for (i, v) in v.iter_mut().enumerate() { v.lean += 5.0 * c.over(0.50 + 0.05 * i as f32, 0.60, 0.62, 0.95); }
            v
        }
        // they bend over to it, both of them, with a hand behind the ear
        HEAR => { let v = go(c, stands, [Stand { turn: 14.0, ..Stand::at(0.12, 5.0) }; 2], 0.0, 0.34); [0, 1].map(|i| Stand { side: 1.4 * (c.since() * 2.0 + i as f32).sin() * c.from(0.2, 0.5), ..v[i] }) }
        CROSS | GIVE => go(c, stands, [Stand { turn: -5.0, ..Stand::at(0.0, -8.0) }; 2], 0.0, 0.5),
        SPEAK => {
            let who = (c.beat.arg & 1) as usize;
            let mut v = go(c, stands, [Stand { turn: 16.0, ..Stand::at(0.0, 0.0) }; 2], 0.0, 0.3);
            if c.beat.arg & ASLEEP == 0 {
                // a word; and it was not they who said it
                v[who].lean += 3.0 * c.over(0.24, 0.34, 0.40, 0.44) - 9.0 * c.over(0.42, 0.49, 0.60, 1.0);
                v[1 - who].lean -= 5.0 * c.over(0.47, 0.55, 0.62, 1.0);
            } else {
                v[who].lean += 2.0 * c.over(0.3, 0.5, 0.6, 0.9);
            }
            v
        }
        _ => go(c, stands, all(resting), 0.02, 0.94),
    }
}
/// (`SPEAK`: they go on sleeping, and only turn over.)
const ASLEEP: u8 = 2;

/// The fingers of one of them, the one next to the thumb first: how far each leans over at the root, and from the middle joint on, degrees from upright; how far to the
/// outside; and the thumb, how far away from whoever it holds, and how far up.
#[derive(Clone, Copy)]
struct Fingers {
    root: [f32; 4],
    tip: [f32; 4],
    wide: [f32; 4],
    thumb: [f32; 2],
}
impl Goes for Fingers {
    fn to(self, o: Fingers, k: f32) -> Fingers {
        Fingers { root: self.root.to(o.root, k), tip: self.tip.to(o.tip, k), wide: self.wide.to(o.wide, k), thumb: self.thumb.to(o.thumb, k) }
    }
}
impl Fingers {
    fn all(root: f32, tip: f32) -> Fingers {
        Fingers { root: [root; 4], tip: [tip; 4], wide: [0.0; 4], thumb: [0.0; 2] }
    }
    fn thumb(self, open: f32, up: f32) -> Fingers {
        Fingers { thumb: [open, up], ..self }
    }
    /// Spread, so many degrees from each to the next.
    fn wide(self, by: f32) -> Fingers {
        Fingers { wide: std::array::from_fn(|n| by * (1.5 - n as f32)), ..self }
    }
    /// The end of each of them there: said as in `on`.
    fn there(at: [[f32; 3]; 4]) -> Fingers {
        Fingers::bent(std::array::from_fn(|n| bent(n, at[n])))
    }
    fn bent(v: [[f32; 3]; 4]) -> Fingers {
        Fingers { root: v.map(|v| v[0]), tip: v.map(|v| v[1]), wide: v.map(|v| v[2]), thumb: [0.0; 2] }
    }
}
/// How a finger has to be bent for the end of it to be there: at its root, from the middle joint on, and to the outside.
fn bent(n: usize, [o, y, z]: [f32; 3]) -> [f32; 3] {
    let [o0, y0, l1, l2, _] = KNUCKLE[n];
    let l2 = l2 * 1.058;
    let (ahead, up) = (WRIST - z, y - y0);
    let far = ahead.hypot(up);
    let d = far.clamp((l1 - l2).abs() + 0.3, l1 + l2 - 0.1);
    let a = ahead.atan2(up);
    let x = ((d * d + l1 * l1 - l2 * l2) / (2.0 * d * l1)).clamp(-1.0, 1.0).acos();
    let w = ((d * d + l2 * l2 - l1 * l1) / (2.0 * d * l2)).clamp(-1.0, 1.0).acos();
    [(a - x).to_degrees(), (a + w).to_degrees() - 3.7, (o - o0).atan2(far.max(4.0)).to_degrees()]
}
/// How a finger of that hand has to be bent to touch something, wherever that is.
fn touching(c: &Cue, i: usize, n: usize, at: Vec3) -> [f32; 3] {
    let p = seat(c, i).inverse().transform_point3(at);
    bent(n, [side(i) * p.x, p.y, p.z])
}
/// All of them come together at the tips with those of the other: a roof over the two, so much lower than it might be. `lift`: and so far from each other.
fn roof(c: &Cue, i: usize, low: f32, lift: [f32; 4]) -> Fingers {
    let v: [[f32; 3]; 4] = std::array::from_fn(|n| touching(c, i, n, Vec3::new(side(i) * (1.1 + lift[n]), [94.6, 98.6, 97.0, 87.0][n] - low + 0.5 * lift[n], -2.0 - KNUCKLE[n][0] * 1.10)));
    Fingers::bent(v)
}
/// Shut over the face of whoever it is. The thumb goes over their mouth.
fn fist() -> Fingers {
    Fingers::there(std::array::from_fn(|n| [KNUCKLE[n][0] * 0.74, [10.6, 9.4, 9.8, 11.4][n], -10.4])).thumb(-7.0, 27.0)
}
/// Like a hand behind an ear.
fn cupped() -> Fingers {
    Fingers::all(14.0, 62.0).wide(1.5).thumb(10.0, 3.0)
}
fn at_rest(c: &Cue, i: usize) -> Fingers {
    let g = guest(c, i);
    let late = 0.45 * i as f32;
    let k = near(c);
    // (one after another, like weed)
    let wave = |n: usize, hz: f32| c.sway(hz, late - n as f32 * 0.11);
    let mut v = if !g.here {
        // half shut, as a hand is in which there is nothing; and if somebody comes it opens, and beckons, beginning with the little finger
        let calm = Fingers::all(12.0, 68.0).thumb(-4.0, 6.0);
        let want = Fingers::all(-2.0, 24.0).wide(3.0).thumb(20.0, -3.0);
        let mut v = calm.to(want, k);
        for n in 0..4 {
            let call = (0.5 + 0.5 * c.sway(0.42, n as f32 * 0.13)).powi(2) * k * ease((0.5 + 1.4 * c.sway(0.07, late)).clamp(0.0, 1.0));
            v.root[n] += 16.0 * call;
            v.tip[n] += 62.0 * call;
        }
        v
    } else if !g.awake {
        // a roof, against the light
        Fingers::there(std::array::from_fn(|n| [KNUCKLE[n][0] * 0.9, 25.6, -11.0])).thumb(0.0, 2.0)
    } else {
        let calm = Fingers::all(-4.0, 36.0).wide(0.8);
        // the more they are afraid the more it is shut round them. It leaves them something to see by
        let held = Fingers::there(std::array::from_fn(|n| [KNUCKLE[n][0] * 0.86, 19.4, -9.6])).thumb(-3.0, 3.0);
        let v = calm.to(held, g.fear);
        Fingers { tip: v.tip.map(|t| t - 5.0 * g.voice), ..v }
    };
    for n in 0..4 {
        v.root[n] += 1.6 * wave(n, 0.15);
        v.tip[n] += 4.0 * wave(n, 0.15);
    }
    v.thumb[1] += 0.8 * wave(0, 0.13);
    v
}
fn fingers(c: &Cue) -> [Fingers; 2] {
    let all = |f: &dyn Fn(usize) -> Fingers| [f(0), f(1)];
    // (one of the thumbs lies on the other, as they do)
    let cross = |i: usize| [6.5, -5.0][i];
    match c.beat.what {
        IDLE => all(&|i| at_rest(c, i)),
        MEET => {
            let v = go(c, fingers, all(&|i| Fingers::all(-8.0, 16.0).wide(3.0).thumb(26.0, cross(i))), 0.0, 0.5);
            v.to(all(&|i| roof(c, i, 0.0, [1.4; 4]).thumb(10.0, cross(i))), c.from(0.5, 0.98))
        }
        TALK => {
            // they lie against each other at the tips, and give a little when one of the two says something. When it takes longer they drum
            let low = [0.0, 6.0, 2.0][(c.beat.arg % 3) as usize] * c.from(0.0, 0.3);
            let speaks = guest(c, 0).voice.max(guest(c, 1).voice);
            let drum = |n: usize| 0.5 * speaks + if c.beat.arg == 0 { let k = (c.since() * 0.42).fract() * 6.0 - n as f32 * 0.55; 2.6 * hump(k) * c.over(0.22, 0.3, 0.9, 0.96) } else { 0.0 };
            all(&|i| roof(c, i, low, std::array::from_fn(|n| 1.4 * (1.0 - c.from(0.0, 0.12)) + drum(n))).thumb(10.0, cross(i)))
        }
        AGAIN => { let k = c.over(0.0, 0.34, 0.56, 0.98); all(&|i| roof(c, i, 0.0, [5.0 * k; 4]).thumb(10.0 + 8.0 * k, cross(i))) }
        PART => {
            let v = go(c, fingers, all(&|i| Fingers::all(-8.0, 14.0).wide(3.0).thumb(40.0, cross(i))), 0.0, 0.34);
            v.to([Fingers::all(2.0, 34.0).thumb(0.0, 0.0); 2], c.from(0.55, 1.0))
        }
        OPEN => {
            // spread, as if it had been touched there
            let v = go(c, fingers, [Fingers::all(-9.0, 8.0).wide(5.0).thumb(12.0, 0.0); 2], 0.26, 0.5);
            v.to([Fingers::all(-2.0, 26.0).wide(2.0); 2], c.from(0.62, 1.0))
        }
        SPIN => {
            // as one holds them if somebody else winds the wool
            go(c, fingers, [Fingers { wide: [16.0, 11.0, 6.0, 0.0], ..Fingers::all(-4.0, 22.0) }; 2], 0.0, 0.5)
        }
        WEAVE | SNAP => {
            let k = c.over(0.0, 0.12, 0.88, 1.0) * if c.is(SNAP) { 0.0 } else { 1.0 };
            let a = stroke(c) * PI;
            let mut v = go(c, fingers, [Fingers { wide: [16.0, 11.0, 6.0, 0.0], ..Fingers::all(-4.0, 22.0) }; 2], 0.0, 0.2);
            for (i, v) in v.iter_mut().enumerate() {
                for n in 0..4 {
                    let s = match c.beat.arg & 7 { 0 => a.cos() * [1.0, -1.0][(n + i) % 2], 1 => (a - n as f32 * 0.9 + i as f32 * PI).cos(), _ => (a + i as f32 * PI).cos() * [1.0, 0.5, -0.5, -1.0][n] };
                    v.root[n] += 8.0 * s * k;
                    v.tip[n] += 17.0 * s * k;
                    v.wide[n] += 4.0 * (a * 0.5 + n as f32).sin() * k;
                }
            }
            if c.is(SNAP) {
                // that one springs back; and goes and gets the end of it, and puts it to the other
                let (i, n) = (((c.beat.arg & 7) / 3 & 1) as usize, ((c.beat.arg & 7) % 3) as usize);
                let (shot, dip) = (c.from(0.09, 0.14) * (1.0 - c.from(0.40, 0.54)), c.over(0.40, 0.62, 0.74, 0.98));
                v[i].root[n] += -14.0 * shot + 26.0 * dip;
                v[i].tip[n] += -16.0 * shot + 34.0 * dip;
                v[i].wide[n] += 9.0 * dip;
            }
            v
        }
        SHEAR => go(c, fingers, [Fingers::all(-6.0, 14.0).wide(3.0); 2], 0.0, 0.4),
        LAY | SHUT | SEW | SET => {
            let mut v = go(c, fingers, [Fingers::all(4.0, 40.0), Fingers::all(8.0, 58.0)], 0.0, 0.4);
            if c.is(SEW) {
                // (they feel every one of them)
                for n in 0..4 { v[0].tip[n] -= 9.0 * hump((c.k * STITCHES as f32 + n as f32 * 0.06).fract() * 2.0); }
            }
            v
        }
        DARK => {
            // one closes. It is done as it is done with somebody's eyes, and the last of them is the one next to the thumb
            let mut v = go(c, fingers, [Fingers::all(4.0, 40.0), fist()], 0.0, 0.5);
            let (from, to) = (was(c, fingers)[1], fist());
            for n in 0..4 {
                let k = c.from(0.05 * (3 - n) as f32, 0.30 + 0.06 * (3 - n) as f32);
                (v[1].root[n], v[1].tip[n], v[1].wide[n]) = (from.root[n].to(to.root[n], k), from.tip[n].to(to.tip[n], ease(k)), from.wide[n].to(to.wide[n], k));
            }
            v
        }
        TURN => {
            // it comes round shut; and then there is that in it
            let open = Fingers::all(-6.0, 26.0).wide(2.0).thumb(8.0, -2.0);
            let mut v = go(c, fingers, [Fingers::all(4.0, 40.0), open], 0.0, 1.0);
            let from = was(c, fingers)[1];
            for n in 0..4 {
                let k = c.from(0.62 + 0.05 * (3 - n) as f32, 0.84 + 0.05 * (3 - n) as f32);
                (v[1].root[n], v[1].tip[n], v[1].wide[n]) = (from.root[n].to(open.root[n], k), from.tip[n].to(open.tip[n], k), from.wide[n].to(open.wide[n], k));
            }
            v[1].thumb = from.thumb.to(open.thumb, c.from(0.58, 0.80));
            v
        }
        DOWN => go(c, fingers, [Fingers::all(2.0, 36.0), Fingers::all(-8.0, 12.0).wide(3.0).thumb(34.0, -6.0)], 0.0, 0.26).to([Fingers::all(2.0, 36.0), Fingers::all(10.0, 60.0).thumb(0.0, 4.0)], c.from(0.5, 0.95)),
        ASK => {
            let v = go(c, fingers, all(&|i| Fingers::all(-8.0, 18.0).wide(3.0).thumb(26.0, cross(i))), 0.0, 0.28);
            // (it drums once)
            let drum = |n: usize| 2.6 * hump(c.k * 11.0 - 6.6 - n as f32 * 0.4);
            let mut v = v.to(all(&|i| roof(c, i, 0.0, std::array::from_fn(|n| 1.4 * (1.0 - c.from(0.5, 0.56)) + drum(n))).thumb(10.0, cross(i))), c.from(0.26, 0.54));
            // and the empty one goes over their forehead, with one finger
            if c.beat.arg == 1 {
                let k = c.over(0.70, 0.80, 0.93, 1.0);
                let there = touching(c, 1, 0, upon(c, 0, [1.4, 11.6 + 1.5 * (c.since() * 3.2).sin(), -7.8]));
                (v[1].root[0], v[1].tip[0], v[1].wide[0]) = (v[1].root[0].to(there[0], k), v[1].tip[0].to(there[1], k), v[1].wide[0].to(there[2], k));
            }
            v
        }
        LOOK => go(c, fingers, [Fingers::all(8.0, 54.0); 2], 0.0, 0.5),
        COME => go(c, fingers, [Fingers::all(-4.0, 34.0).thumb(8.0, -4.0); 2], 0.0, 0.8),
        CHIN | TAKE | CROSS | GIVE => {
            // the thumb under the chin, and it lifts that; and the others round the back of their head
            let v = go(c, fingers, [Fingers::all(8.0, 50.0).wide(-0.5).thumb(-1.0, 8.0); 2], 0.0, 0.7);
            let k = if c.is(CHIN) && c.beat.arg == 1 { hump(c.k * 2.0 - 0.6) + hump(c.k * 2.0 - 1.1) } else { 0.0 };
            v.map(|v| Fingers { thumb: [v.thumb[0] + 5.0 * k, v.thumb[1] - 2.0 * k], ..v })
        }
        HEAR => { let v = go(c, fingers, [cupped(); 2], 0.0, 0.4); [0, 1].map(|i| { let mut v = v[i]; for n in 0..4 { v.tip[n] += 3.0 * (c.since() * 2.6 + n as f32 * 0.7 + i as f32).sin() * c.from(0.3, 0.5); } v }) }
        SPEAK => {
            let who = (c.beat.arg & 1) as usize;
            let mut v = go(c, fingers, [Fingers::all(0.0, 34.0).thumb(6.0, 0.0); 2], 0.0, 0.3);
            if c.beat.arg & ASLEEP == 0 {
                // it has nearly let go of them
                let shock = Fingers::all(-14.0, 0.0).wide(6.0).thumb(20.0, -6.0);
                v[who] = v[who].to(shock, c.over(0.42, 0.50, 0.62, 1.0));
                v[1 - who] = v[1 - who].to(shock, 0.6 * c.over(0.47, 0.56, 0.62, 1.0));
            }
            v
        }
        _ => go(c, fingers, all(&|i| at_rest(c, i)), 0.04, 0.94),
    }
}

/// The door in the back of each, how far open: the leaf on the side of the thumb, that has the clasps, and the other.
fn doors(c: &Cue) -> [[f32; 2]; 2] {
    let some = |k: [f32; 2]| k.map(|k| ease(k.clamp(0.0, 1.0)));
    match c.beat.what {
        OPEN => {
            // (it sticks a little, and then it is open)
            let one = |late: f32| { let k = ((c.k - late) / 0.5).clamp(0.0, 1.0); 0.10 * ease((k * 4.0).min(1.0)) + 0.90 * thud(((k - 0.32) / 0.68).max(0.0)) };
            [[one(0.36), one(0.44)], [one(0.42), one(0.50)]]
        }
        SPIN | WEAVE | SNAP | SHEAR | LAY | LOOK => { let v = 1.0 + 0.012 * c.sway(0.3, 0.0); [[v; 2]; 2] }
        SHUT => {
            let own = some([1.0 - (c.k - 0.30) / 0.52, 1.0 - c.k / 0.5]);
            [own, if soul(c) { [1.0; 2] } else { own }]
        }
        SEW | SET if soul(c) => [[0.0; 2], [1.0 - 0.10 * if c.is(SET) { 1.0 } else { c.from(0.4, 0.9) }; 2]],
        // nobody shuts that one. It falls to
        DARK if soul(c) => [[0.0; 2], some([1.0 - (c.k - 0.62) / 0.34, 1.0 - (c.k - 0.56) / 0.34]).map(|k| 0.9 * k)],
        _ => [[0.0; 2]; 2],
    }
}
/// How much there is on the balls of wool in there.
fn lamps(c: &Cue) -> [f32; 2] {
    let k = woven(c);
    if !soul(c) {
        // (in a head with nobody in it there is none, and one sees that when it is open)
        let k = match c.beat.what { OPEN => c.from(0.34, 0.95), SPIN | WEAVE | SNAP | SHEAR | LAY | LOOK => 1.0, SHUT => 1.0 - c.from(0.5, 1.0), _ => 0.0 };
        return [0.001, if guest(c, 1).here { 0.55.to(0.95, k) } else { 0.001 }];
    }
    match c.beat.what {
        OPEN => go(c, lamps, [1.0; 2], 0.34, 0.95),
        SPIN => [1.0 - 0.06 * c.k; 2],
        // (there was a little more in the second of them than would go in)
        WEAVE | SNAP => [0.94.to(0.12, k), 0.94.to(0.26, k)],
        SHEAR => [0.12.to(0.001, c.from(0.1, 0.5)), 0.26],
        LAY | SHUT | SEW | SET => [0.001, 0.26 * (0.94 + 0.06 * c.sway(3.1, 0.0))],
        DARK => { let k = c.from(0.0, c.beat.when); let q = (c.since() * 23.0).sin() * (c.since() * 7.0).sin(); [0.001, (0.26 * (1.0 - 0.5 * k) * (1.0 + 0.3 * k * q) * (1.0 - c.from(c.beat.when - 0.05, c.beat.when))).max(0.001)] }
        TURN | DOWN | ASK => [0.001; 2],
        _ => [0.55; 2],
    }
}
/// How much of the band there is by now: `WEAVE` says which of how many times it is, and `SNAP` after which of them it comes.
fn woven(c: &Cue) -> f32 {
    if !soul(c) { return 0.0 }
    let of = |k: f32| ((c.beat.arg >> 3 & 3) as f32 + k) / ((c.beat.arg >> 5 & 3) as f32 + 1.0);
    match c.beat.what { WEAVE => of(c.from(0.04, 0.98)), SNAP => of(1.0), SHEAR | LAY | SHUT => 1.0, _ => 0.0 }
}

/// The band: the upper end of it, how it is turned, how long it hangs, and if there is any.
#[derive(Clone, Copy)]
struct Band {
    at: Vec3,
    turn: f32,
    long: f32,
    big: f32,
}
impl Goes for Band {
    fn to(self, o: Band, k: f32) -> Band {
        Band { at: self.at.lerp(o.at, k), turn: self.turn.to(o.turn, k), long: self.long.to(o.long, k), big: self.big.to(o.big, k) }
    }
}
const STUMP: f32 = 0.07;
/// Where it is caught.
const CAUGHT: Vec3 = Vec3::new(-2.0, 67.0, -3.0);
fn band(c: &Cue) -> Band {
    let tied = Band { at: BAR - Vec3::Y, turn: 0.0, long: STUMP, big: 1.0 };
    let k = woven(c);
    let inside = Band { at: upon(c, 0, [0.0, 13.6, 13.0]), turn: -(track(stands(c)[0].s)[2] + stands(c)[0].turn - 180.0), long: 0.56, big: 1.0 };
    match c.beat.what {
        WEAVE | SNAP => Band { long: STUMP.to(1.0, k), ..tied },
        SHEAR if soul(c) => { let k = c.from(0.44, 0.94); Band { at: tied.at.lerp(CAUGHT, k) + Vec3::NEG_Z * 3.0 * hump(k), long: 1.0, ..tied } }
        LAY if soul(c) => {
            // over to the door, in at the top, and let down in folds
            let from = was(c, band);
            let before = Band { at: upon(c, 0, [0.0, 26.0, 27.0]), long: 1.0, ..inside };
            let over = from.to(before, c.from(0.04, 0.46));
            let over = Band { at: over.at + Vec3::NEG_Z * 5.0 * hump(c.from(0.04, 0.46)), ..over };
            over.to(Band { at: upon(c, 0, [0.0, 19.5, 14.4]), long: 0.84, ..inside }, c.from(0.44, 0.66)).to(inside, c.from(0.64, 0.86))
        }
        SHUT if soul(c) => Band { big: 1.0 - 0.999 * c.from(0.86, 0.99), ..inside },
        SEW if soul(c) => Band { big: 0.001, ..go(c, band, tied, 0.0, 0.9) },
        SET | DARK | TURN | DOWN | ASK if soul(c) => Band { big: 0.001, ..tied },
        DONE if soul(c) => Band { big: c.from(0.3, 1.0).max(0.001), ..tied },
        _ => tied,
    }
}
/// How far up the comb is, degrees: up and out of the way, or where the end of the band is.
fn comb(c: &Cue) -> f32 {
    const AWAY: f32 = 57.0;
    let at = |k: f32| ((BAR.y - 2.0 - BANDED * STUMP.to(1.0, k) - RAIL.y) / COMBED).clamp(-0.9, 0.9).asin().to_degrees();
    let k = woven(c);
    match c.beat.what {
        SPIN => go(c, comb, at(0.0) - 15.0, 0.4, 1.0),
        WEAVE => {
            // it falls, and is beaten home
            let s = stroke(c).fract();
            let up = if s < 0.55 { 1.0 - ease(s / 0.55) } else { slam((s - 0.62).max(0.0) / 0.38) };
            at(k) - 15.0 * (1.0 - up * c.over(0.02, 0.08, 0.94, 1.0))
        }
        SNAP => at(k) - 15.0,
        SHEAR => go(c, comb, AWAY, 0.12, 0.7),
        _ => AWAY + 1.4 * c.sway(0.08, 0.0),
    }
}

/// One of the thin arms: the wrist, how that is turned against how it is drawn, and how far the tongs are shut.
#[derive(Clone, Copy)]
struct Palm {
    at: Vec3,
    turn: Quat,
    grip: f32,
}
impl Goes for Palm {
    fn to(self, o: Palm, k: f32) -> Palm {
        Palm { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), grip: self.grip.to(o.grip, k) }
    }
}
impl Palm {
    /// The points of the tongs there, looking that way, and `n` across from the one of them to the other.
    fn nips(i: usize, tip: Vec3, f: Vec3, n: Vec3, grip: f32) -> Palm {
        let [f0, n0] = tongs(i);
        Palm { at: tip - f.normalize_or(Vec3::Y) * NIP, turn: both(f0, n0, f, n), grip }
    }
    /// And with the other end of it there, going in that way.
    fn ends(i: usize, tip: Vec3, into: Vec3, n: Vec3) -> Palm {
        let [f0, n0] = tongs(i);
        Palm { at: tip - into.normalize_or(Vec3::NEG_Y) * POINT, turn: both(f0, n0, -into, n), grip: 0.9 }
    }
    /// Where the points of the tongs are, or the other end.
    fn tip(self, i: usize) -> Vec3 {
        self.at + self.turn * tongs(i)[0] * NIP
    }
    fn end(self, i: usize) -> Vec3 {
        self.at - self.turn * tongs(i)[0] * POINT
    }
    /// To there, by way of a hand that hangs loose if that is nearly the other way up, or it would not know which way to turn.
    fn round(self, i: usize, o: Palm, k: f32) -> Palm {
        let straight = self.to(o, k);
        let far = soft(self.turn.angle_between(o.turn).to_degrees(), 105.0, 160.0);
        let q = side(i);
        let [f0, n0] = tongs(i);
        let loose = both(f0, n0, Vec3::new(-q * 0.2, 0.25, 0.95), Vec3::new(q, 0.1, 0.0));
        Palm { turn: straight.turn.slerp(self.turn.slerp(loose, k).slerp(loose.slerp(o.turn, k), k), far).normalize(), ..straight }
    }
    fn up(self, by: Vec3) -> Palm {
        Palm { at: self.at + by, ..self }
    }
    fn with(self, grip: f32) -> Palm {
        Palm { grip, ..self }
    }
}
/// How far something is on the way from the one to the other, softly.
fn soft(x: f32, a: f32, b: f32) -> f32 {
    ease(((x - a) / (b - a)).clamp(0.0, 1.0))
}
/// At its side, and ready. Now and then it tries whether they shut.
fn aside(c: &Cue, i: usize) -> Palm {
    let q = side(i);
    let click = hump(((c.t * 0.13 + 0.4 * i as f32).fract() * 14.0).min(1.0));
    Palm { at: Vec3::new(q * HOLDS.x, HOLDS.y, HOLDS.z) + Vec3::new(0.6 * c.sway(0.11, 0.3 * i as f32), 0.8 * c.sway(0.17, 0.4 * i as f32), 0.0), turn: Quat::from_rotation_y((3.0 * c.sway(0.09, 0.25 * i as f32)).to_radians()), grip: 0.45 + 0.4 * click }
}
/// Folded, as the great ones are: they lie one over the other, and look at the floor.
fn folded(c: &Cue, i: usize) -> Palm {
    let q = side(i);
    let [f, n] = tongs(i);
    Palm { at: Vec3::new(q * 8.6, 31.6 + 0.4 * c.sway(0.13, 0.0), -36.6 - 1.6 * i as f32), turn: both(f, n, Vec3::new(-q * 0.93, [0.30, 0.16][i], 0.0), Vec3::new(0.0, 1.0, 0.0)), grip: 1.0 }
}
/// In the kettle, round and round.
fn stirs(c: &Cue) -> Palm {
    let (s, o) = (c.t * 0.19 * TAU).sin_cos();
    Palm::ends(1, KETTLE + Vec3::new(2.6 * o, -1.5, 2.6 * s), Vec3::new(-0.16 * o + 0.10, -1.0, 0.12 - 0.16 * s), Vec3::new(0.3, 0.0, 1.0))
}
/// So many stitches there are to that seam; and where they go.
const STITCHES: usize = 4;
fn stitch(n: f32) -> f32 {
    2.2 + 3.7 * n
}
/// What it takes the shell by.
fn crown(c: &Cue) -> Vec3 {
    let p = shell(c);
    p.at + p.turn * Vec3::Y * (EYE - 0.4)
}
/// From wherever they were to there, between two moments.
fn swing(c: &Cue, to: [Palm; 2], a: f32, b: f32) -> [Palm; 2] {
    let k = c.from(a, b);
    let from = was(c, tools);
    [0, 1].map(|i| if k >= 1.0 { to[i] } else { from[i].round(i, to[i], k) })
}
fn tools(c: &Cue) -> [Palm; 2] {
    let rest = [aside(c, 0), aside(c, 1)];
    let work = [rest[0], stirs(c)];
    match c.beat.what {
        IDLE => work,
        // (out of the way: they are to be by themselves)
        TALK | AGAIN | ASK => swing(c, [folded(c, 0), folded(c, 1)], 0.0, 0.3),
        MEET | COME => {
            let mut v = swing(c, if c.is(MEET) { [folded(c, 0), folded(c, 1)] } else { rest }, 0.0, 0.42);
            // it lifts it out of there first
            v[1].at += Vec3::Y * 7.0 * hump(c.k / 0.42);
            v
        }
        OPEN => {
            // the clasps, one after another, from above
            let k = c.from(0.10, 0.36) * 2.0;
            let y = if k < 1.0 { CLASP[2].to(CLASP[1], k) } else { CLASP[1].to(CLASP[0], k - 1.0) };
            let nod = (k * PI).cos().abs();
            let at = [0, 1].map(|i| Palm::nips(i, upon(c, i, [2.4, y + 0.4, SEAM + 1.4 + 2.2 * (1.0 - nod)]), toward(c, i, [0.10, 0.42, -0.9]), toward(c, i, [1.0, 0.0, 0.0]), nod));
            let v = swing(c, at, 0.0, 0.10);
            let k = c.from(0.38, 0.74);
            [0, 1].map(|i| { let mut p = v[i].round(i, rest[i], k); p.at += Vec3::new(0.0, -3.0, -7.0) * hump(k); p })
        }
        SPIN => { let mut v = swing(c, work, 0.1, 0.8); v[1].at += Vec3::Y * 8.0 * hump(c.from(0.1, 0.8)); v }
        WEAVE | SNAP => swing(c, work, 0.0, 0.3),
        SHEAR => {
            // it holds up its hand for it
            let up = Palm::nips(0, CAUGHT, Vec3::new(0.16, 0.86, 0.48), Vec3::new(1.0, 0.0, 0.1), 0.0);
            let v = swing(c, [up, work[1]], 0.06, 0.52);
            [v[0].with(v[0].grip * (1.0 - c.from(0.0, 0.3)) + c.from(0.90, 1.0)), v[1]]
        }
        LAY if soul(c) => {
            let b = band(c).at;
            let held = Palm::nips(0, b, Vec3::new(0.16, 0.86, 0.48).lerp(toward(c, 0, [0.05, 0.62, -0.78]), c.from(0.0, 0.5)), Vec3::X, 1.0);
            let k = c.from(0.86, 1.0);
            [Palm { at: held.at + toward(c, 0, [0.2, 0.1, 1.0]) * 6.0 * k, grip: 1.0 - k, ..held }, stirs(c)]
        }
        SHUT => {
            // (it smooths that down at the top, and takes itself out of there)
            let ready = Palm::ends(0, upon(c, 0, [4.0, stitch(-0.4), SEAM + 9.0]), toward(c, 0, [-0.3, 0.05, -0.9]), Vec3::Y);
            swing(c, if soul(c) { [ready, work[1]] } else { rest }, 0.04, 0.96)
        }
        SEW if soul(c) => {
            // in on the one side and out on the other, and then the thread is drawn after it
            let u = (((c.k - 0.05) / 0.90).clamp(0.0, 1.0)) * STITCHES as f32;
            let (s, o) = (u * TAU - 0.5).sin_cos();
            let y = stitch(if c.beat.arg == 0 { u - 0.5 } else { STITCHES as f32 - 0.5 - u });
            let far = 3.0 - 3.8 * s;
            let at = Palm::ends(0, upon(c, 0, [2.6 * o, y, SEAM + far]), toward(c, 0, [-0.30 * o, 0.12, -0.92]), Vec3::Y);
            swing(c, [at, stirs(c)], 0.0, 0.05)
        }
        SET if soul(c) => {
            // up and down, up and down, and then once more over the whole of it
            let v = swing(c, [rest[0], stirs(c)], 0.0, 0.3);
            let run = 0.5 - 0.5 * (((c.k - 0.32) / 0.50).clamp(0.0, 1.0) * TAU * 1.5).cos();
            let press = 0.35 * (c.since() * 9.0).sin();
            let on = Palm::ends(1, upon(c, 0, [0.4, (-1.0).to(16.4, run), SEAM + 0.7 + press * 0.3]), toward(c, 0, [-0.66, -0.20, -0.72]), toward(c, 0, [1.0, 0.0, 0.0]));
            let k = c.from(0.06, 0.32);
            let mut p = v[1].round(1, on, k);
            p.at += Vec3::new(0.0, 7.0, -4.0) * hump(k);
            let k = c.from(0.82, 1.0);
            p = p.round(1, rest[1], k);
            p.at += Vec3::NEG_Z * 6.0 * hump(k);
            [v[0], p]
        }
        DOWN if alone(c) => {
            // by the eye in the crown of it: up, and over the hole; and there it lets it down, and has time
            let q = Vec3::new(0.84, 0.34, 0.42);
            let at = Palm::nips(1, crown(c) + Vec3::Y * 0.8, q, Vec3::new(-0.3, 0.1, 1.0), 0.0);
            let v = swing(c, [rest[0], at], 0.0, 0.20);
            let mut p = v[1].with(c.from(0.20, 0.25) * (1.0 - c.from(0.88, 0.92)) + v[1].grip * (1.0 - c.from(0.0, 0.2)));
            if c.k > 0.25 { p.at = lifted(c) - q.normalize() * NIP }
            [v[0], p.round(1, rest[1], c.from(0.90, 1.0) * 0.6)]
        }
        LOOK => {
            // it looks in there with the tongs. It takes them out again, and there is nothing in them, and it shows us
            let into = Palm::nips(0, upon(c, 0, [2.0 * (c.since() * 2.4).sin(), 7.0 + 3.0 * (c.since() * 1.7).sin(), 14.6]), toward(c, 0, [0.15, 0.30, -0.94]), Vec3::X, 0.3 + 0.3 * (c.since() * 5.0).sin());
            let none = Palm::nips(0, Vec3::new(-12.0, 62.0, -40.0), Vec3::new(0.1, 0.95, 0.1), Vec3::X, 0.0);
            let v = swing(c, [into, rest[1]], 0.0, 0.26);
            [v[0].round(0, none, c.from(0.58, 0.84)), v[1]]
        }
        // ---- the voices
        CHIN => {
            let at = [0, 1].map(|i| Palm::nips(i, upon(c, i, [-4.0, -5.0, -17.0]), toward(c, i, [0.22, 0.34, 0.9]), toward(c, i, [1.0, 0.0, 0.0]), 0.1));
            swing(c, at, 0.1, 0.9)
        }
        TAKE | GIVE => {
            let give = c.is(GIVE);
            // whose throat it is at; in, and out of there
            let who = |i: usize| if give { 1 - i } else { i };
            let v = [0, 1].map(|i| {
                let w = who(i);
                let late = 0.05 * i as f32;
                let (go_in, out) = (c.from(0.04 + late, 0.38 + late), c.from(0.50 + late, 0.84 + late * 0.5));
                let deep = go_in - out;
                let at = upon(c, w, [-3.4 * (1.0 - deep), (-3.4).to(THROAT[1] + 1.6, deep), (-15.0).to(THROAT[2], deep)]);
                let grip = if give { 1.0 - c.from(0.42 + late, 0.48 + late) } else { 0.1 + 0.9 * c.from(0.40 + late, 0.46 + late) };
                Palm::nips(i, at, toward(c, w, [0.22, 0.34, 0.9]), toward(c, w, [1.0, 0.0, 0.0]), grip)
            });
            swing(c, v, 0.0, 0.10)
        }
        HEAR => {
            // side by side, and by turns nearer to the one and to the other
            let at = [0, 1].map(|i| { let q = side(i); let sings = singing(c, i); Palm::nips(i, Vec3::new(q * 6.0, 61.0 + 2.0 * sings, -27.0) + Vec3::new(1.0, 0.0, 0.4) * 0.16 * sings * (c.since() * 71.0).sin(), Vec3::new(-q * 0.30, 0.86, 0.40), Vec3::new(1.0, 0.0, 0.0), 1.0) });
            swing(c, at, 0.0, 0.32)
        }
        CROSS => {
            // each to the other side. One of them goes over, and one under
            let from = was(c, tools);
            let k = c.from(0.04, 0.94);
            [0, 1].map(|i| {
                let w = 1 - i;
                let to = Palm::nips(i, upon(c, w, [-3.4, -3.4, -15.0]), toward(c, w, [0.22, 0.34, 0.9]), toward(c, w, [1.0, 0.0, 0.0]), 1.0);
                let over = if i as u8 == c.beat.arg & 1 { Vec3::new(0.0, 9.0, 5.0) } else { Vec3::new(0.0, -5.0, -8.0) };
                from[i].round(i, to, k).up(over * hump(k))
            })
        }
        SPEAK => swing(c, rest, 0.0, 0.42),
        REST => {
            let v = swing(c, rest, 0.0, 0.45);
            let k = c.from(0.48, 1.0);
            [v[0], v[1].round(1, stirs(c), k).up(Vec3::Y * 8.0 * hump(k))]
        }
        // (that one is put back into the kettle from above; and not before there is nobody in the way any more)
        DONE => { let a = if soul(c) { 0.2 } else { 0.62 }; let mut v = swing(c, [rest[0], stirs(c)], a, 1.0); v[1].at += Vec3::Y * 8.0 * hump(c.from(a, 1.0)); v }
        _ => swing(c, rest, 0.0, 0.6),
    }
}
/// Which of the two voices is to be heard while they are held side by side, and how loud.
fn singing(c: &Cue, i: usize) -> f32 {
    let first = i as u8 == c.beat.arg & 1;
    if first { c.over(0.34, 0.40, 0.56, 0.62) } else { c.over(0.64, 0.70, 0.88, 0.94) }
}
/// Which way the elbow of each of them goes.
fn elbows(c: &Cue) -> [Vec3; 2] {
    LR.map(|q| Vec3::new(q, 0.05, -0.35)).map(|v| if matches!(c.beat.what, SHEAR | LAY) { Vec3::new(v.x, -0.1, -0.7) } else { v })
}

/// The shell: the end of its neck, how it is turned against how it is drawn, and if there is one.
#[derive(Clone, Copy)]
struct Put {
    at: Vec3,
    turn: Quat,
    big: f32,
}
impl Goes for Put {
    fn to(self, o: Put, k: f32) -> Put {
        Put { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), big: self.big.to(o.big, k) }
    }
}
/// How high it is lifted over the hole; and where the eye of it is on the way there.
const OVER: Vec3 = Vec3::new(HOLE.x, 67.0, HOLE.z);
fn lifted(c: &Cue) -> Vec3 {
    let from = upon(c, 1, [0.0, EYE + 0.4, 0.0]);
    let (up, over) = (c.from(0.25, 0.38), c.from(0.31, 0.50));
    Vec3::new(from.x.to(OVER.x, over), from.y.to(OVER.y, up), from.z.to(OVER.z, over))
}
fn shell(c: &Cue) -> Put {
    let stands = Put { at: LAST, turn: Quat::IDENTITY, big: 1.0 };
    if !soul(c) || c.way != 0 { return stands }
    // (there is one there already from the last time. It makes room)
    let back = Put { at: LAST + Vec3::new(-7.0, 0.0, 17.0), turn: Quat::IDENTITY, big: 0.001 };
    let held = || { let s = seat(c, 1); Put { at: s.translation.into(), turn: Quat::from_mat3a(&s.matrix3).normalize() * Quat::from_rotation_y(PI), big: 1.0 } };
    match c.beat.what {
        MEET => { let k = c.from(0.04, 0.60); Put { at: stands.at.lerp(back.at, k), big: 1.0 - 0.999 * c.from(0.34, 0.60), ..stands } }
        TALK | AGAIN | PART | OPEN | SPIN | WEAVE | SNAP | SHEAR | LAY | SHUT | SEW => back,
        SET => Put { big: 0.001, ..back.to(held(), c.from(0.05, 0.95)) },
        DARK | TURN => Put { big: if alone(c) { 1.0 } else { 0.001 }, ..held() },
        DOWN if !alone(c) => Put { big: 0.001, ..held() },
        DOWN => {
            let h = held();
            if c.k < 0.25 { return h }
            let eye = lifted(c);
            let down = c.from(0.46, 0.86);
            // (it turns on its threads, the one way or the other, and is in no hurry; and swings a little)
            let yaw = PI + (side(1) * TURNED).to_radians();
            let to = if c.beat.arg == 0 { TAU } else { 0.0 };
            let turn = h.turn.slerp(Quat::from_rotation_y(yaw), c.from(0.25, 0.34));
            let turn = if c.k > 0.40 { Quat::from_rotation_y(yaw.to(to, c.from(0.40, 0.88))) } else { turn };
            let hang = eye - Vec3::Y * (EYE + 0.4) + Vec3::new((c.since() * 3.1).sin(), 0.0, (c.since() * 2.3).cos()) * 0.8 * c.over(0.30, 0.44, 0.50, 0.62);
            Put { at: Vec3::new(hang.x, hang.y.to(LAST.y, down), hang.z), turn, big: 1.0 }
        }
        // (nobody has been put there. So it is the old one that comes forward again)
        ASK if !alone(c) => back,
        DONE if !alone(c) => { let k = c.from(0.3, 0.9); Put { at: back.at.lerp(stands.at, k), big: k.max(0.001), ..stands } }
        _ => stands,
    }
}
/// What is in a throat, wherever that is just now.
fn voices(c: &Cue) -> [Put; 2] {
    let t = tools(c);
    [0, 1].map(|i| {
        let own = |w: usize| Put { at: upon(c, w, THROAT), turn: Quat::from_mat3a(&seat(c, w).matrix3).normalize() * drawn(side(i)).inverse(), big: 0.001 };
        // (the ring of it is between the tongs, and the rest hangs)
        let held = Put { at: t[i].tip(i) - Vec3::Y * 1.7, turn: Quat::IDENTITY, big: 1.0 };
        let late = 0.05 * i as f32;
        match c.beat.what {
            TAKE => if c.k < 0.44 + late { own(i) } else { own(i).to(held, c.from(0.44 + late, 0.58 + late)) },
            HEAR => { let k = singing(c, i); Put { big: 1.0 + 0.10 * k * (c.since() * 38.0).sin(), ..held } }
            CROSS => held,
            GIVE => held.to(own(1 - i), c.from(0.38 + late, 0.50 + late)),
            // (it finds its way back while nobody can see it)
            SPEAK if c.was.what == GIVE => own(1 - i).to(own(i), c.k),
            _ => own(i),
        }
    })
}

/// One line of light: from there to there, and how thick.
type Line = (Vec3, Vec3, f32);
fn span(j: &mut Joints, id: u8, (a, b, thick): Line) {
    let l = (b - a).length();
    if l < 0.05 || thick < 0.01 {
        j.slide(id, a - TIED).size(id, Vec3::splat(0.001));
        return;
    }
    j.slide(id, a - TIED).aim(id, Vec3::Y, b, 1.0).size(id, Vec3::new(thick, l / 10.0, thick));
}
/// Which threads it sews with, and which it lets the shell down by.
const SEWN: [usize; STITCHES] = [0, 3, 1, 4];
const HUNG: [usize; 2] = [2, 5];
fn threads(c: &Cue, j: &Joints) -> [Line; 6] {
    let b = band(c);
    let end = b.at - Vec3::Y * (BANDED * b.long - 0.4);
    let tip = |n: usize| j.point(TIP[n / 3] + (n % 3) as u8, finger(side(n / 3), n % 3)[3].to_array());
    // (each goes to a stripe of its own colour)
    let tied = |n: usize| end + Vec3::new([3.25, 0.65, -1.95][n % 3] * side(n / 3), 0.0, 0.0);
    let mut v: [Line; 6] = std::array::from_fn(|n| (tip(n), tip(n), 0.0));
    match c.beat.what {
        SPIN if soul(c) => for n in 0..6 {
            // out of one finger after another, and over
            let a = 0.10 + 0.13 * (n % 3) as f32;
            let far = c.from(a, a + 0.42);
            let (p, q) = (tip(n), tied(n));
            v[n] = (p, p.lerp(q, far) - Vec3::Y * 7.0 * hump(far), c.from(a, a + 0.03));
        },
        WEAVE if soul(c) => for n in 0..6 { v[n] = (tip(n), tied(n), 1.0) },
        SNAP if soul(c) => for n in 0..6 {
            let (p, q) = (tip(n), tied(n));
            v[n] = (p, q, 1.0);
            if n == (c.beat.arg & 7) as usize {
                // the end of it whips, and hangs; and then it is found, and is put to the other
                let (off, on) = (c.from(0.09, 0.16), c.from(0.56, 0.72));
                let loose = p + Vec3::new(2.0 * (c.since() * 9.0).sin() * (1.0 - c.from(0.12, 0.4)), -13.0, -2.0);
                v[n] = (p, q.lerp(loose, off).lerp(q, on), 1.0);
            }
        },
        SHEAR if soul(c) => for n in 0..6 {
            // cut at the band, and drawn in
            let far = 1.0 - c.from(0.10 + 0.04 * (n % 3) as f32, 0.40 + 0.04 * (n % 3) as f32);
            let (p, q) = (tip(n), BAR - Vec3::Y * (BANDED + 0.6) + Vec3::X * 2.0 * side(n / 3));
            v[n] = (p, p.lerp(q, far) - Vec3::Y * 9.0 * hump(1.0 - far), 1.0 - c.from(0.40, 0.46));
        },
        SEW | SET | DARK | TURN | DOWN | ASK | DONE if soul(c) => {
            let u = if c.is(SEW) { ((c.k - 0.05) / 0.90) * STITCHES as f32 } else { 9.0 };
            let gone = if c.is(DONE) { 1.0 - c.from(0.1, 0.5) } else { 1.0 };
            for (at, id) in SEWN.into_iter().enumerate() {
                // (from below, or from above)
                let n = if c.is(SEW) && c.beat.arg == 1 { STITCHES - 1 - at } else { at };
                let (y, on) = (stitch(at as f32), ease((u - n as f32 - 0.55).clamp(0.0, 0.4) / 0.4));
                let (p, q) = (upon(c, 0, [2.0, y - 0.5, SEAM - 0.1]), upon(c, 0, [-2.0, y + 0.5, SEAM - 0.1]));
                // (they were at the tips of the fingers. Nobody sees them come down from there)
                let from = tip(id).lerp(p, if c.is(SEW) { c.from(0.0, 0.10 + 0.2 * n as f32) } else { 1.0 });
                let home = if c.is(DONE) { c.from(0.5, 1.0) } else { 0.0 };
                v[id] = (from.lerp(tip(id), home), from.lerp(q, on).lerp(tip(id), home), if on > 0.01 { 1.7 * gone } else { 0.0 });
            }
            if c.is(SEW) {
                // from the last of them to the eye of the needle
                let n = (u.max(0.0) as usize).min(STITCHES - 1) as f32;
                let y = stitch(if c.beat.arg == 0 { n } else { STITCHES as f32 - 1.0 - n } - if c.beat.arg == 0 { 0.5 } else { -0.5 });
                let eye = tools(c)[0];
                v[5] = (upon(c, 0, [1.0, y, SEAM]), eye.end(0).lerp(eye.at, 0.7), c.over(0.06, 0.10, 0.93, 0.97) * 0.8);
            }
            if c.is(DOWN) && alone(c) {
                let (from, to) = (tools(c)[1].tip(1), crown(c));
                let off = Vec3::new(0.7, 0.0, 0.0);
                let k = c.from(0.86, 0.92);
                for (s, id) in LR.into_iter().zip(HUNG) {
                    v[id] = (from + off * s, to.lerp(from, k) + off * s, c.from(0.24, 0.28) * (1.0 - c.from(0.90, 0.94)));
                }
            }
        }
        _ => {}
    }
    v
}

fn pose(c: &Cue, j: &mut Joints) {
    let (f, d, l) = (fingers(c), doors(c), lamps(c));
    for i in 0..2 {
        // ---- a great hand: the cuff, the fingers, the thumb, the door in its back, and what is behind that
        let q = side(i);
        let s = seat(c, i);
        let still = drawn(q);
        j.slide(HAND[i], Vec3::from(s.translation) - on(q, [0.0; 3]));
        j.face(HAND[i], (Quat::from_mat3a(&s.matrix3).normalize() * still.inverse()).normalize(), 1.0);
        let fold = still * Vec3::NEG_X;
        for n in 0..4 {
            let (root, tip) = (f[i].root[n], f[i].tip[n]);
            // (to the outside of wherever it points)
            let (sn, cs) = ((root + tip) * 0.5).to_radians().sin_cos();
            let wide = (still * Vec3::new(0.0, cs, -sn)).cross(still * Vec3::X * q);
            j.turn(FINGER[i] + n as u8, wide, f[i].wide[n]).turn(FINGER[i] + n as u8, fold, root - LEANT);
            j.turn(TIP[i] + n as u8, fold, (tip - BENT) - (root - LEANT));
        }
        j.turn(THUMB[i], Vec3::Y, -q * f[i].thumb[0]).turn(THUMB[i], still * Vec3::X, f[i].thumb[1]);
        for (n, x) in [1.0f32, -1.0].into_iter().enumerate() {
            j.turn(LEAF[i][n], Vec3::Y, q * x * 122.0 * d[i][n]);
        }
        j.size(LAMP[i], Vec3::splat(l[i].max(0.001))).turn(LAMP[i], still * Vec3::Z, c.t * 100.0 * q);
    }

    // ---- the loom
    let b = band(c);
    j.slide(BAND, b.at - (BAR - Vec3::Y)).turn(BAND, Vec3::Y, b.turn).size(BAND, Vec3::new(b.big, (b.long * b.big).max(0.001), b.big));
    j.turn(COMB, Vec3::X, comb(c));

    // ---- the thin arms
    let (t, e) = (tools(c), elbows(c));
    for i in 0..2 {
        j.reach(ARM[i], t[i].at, e[i]);
        j.face(ARM[i][2], t[i].turn, 1.0);
        let [f, n] = tongs(i);
        j.turn(TONGS[i], f.cross(n), -15.0 * (1.0 - t[i].grip));
    }

    // ---- what they have in them
    let p = shell(c);
    j.slide(SHELL, p.at - LAST).face(SHELL, p.turn, 1.0).size(SHELL, Vec3::splat(p.big.max(0.001)));
    for (i, p) in voices(c).into_iter().enumerate() {
        j.slide(VOICE[i], p.at - on(side(i), THROAT)).face(VOICE[i], p.turn, 1.0).size(VOICE[i], Vec3::splat(p.big.max(0.001)));
    }
    for (n, l) in threads(c, j).into_iter().enumerate() {
        span(j, THREAD + n as u8, l);
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    if hand > 1 || hand == 1 && alone(c) {
        return None;
    }
    Some(Grip::new(j.grip(HAND[hand as usize]) * Affine3A::from_quat(drawn(side(hand as usize)))))
}

// ---------------------------------------------------------------------------------------- what it does

/// Heads. It has no use for anything else.
fn fits(l: &Cargo) -> bool {
    l.sort == Sort::Head
}
/// `WEAVE`: how they play, and which of how many times that is; `SNAP`: which of the threads, and after which of them.
fn weave(how: u8, i: u8, n: u8) -> u8 {
    how | i << 3 | (n - 1) << 5
}
fn join(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let shy = r.below(2) as u8;
    if !l.soul {
        // one of them has nothing to say. It waits; and then it looks
        return vec![Beat::of(MEET, shy, r.range(3.4, 4.0)), Beat::of(TALK, 0, r.range(3.0, 5.0)), Beat::new(PART, r.range(2.8, 3.3)), Beat::new(OPEN, r.range(2.4, 3.0)), Beat::of(LOOK, r.below(3) as u8, r.range(3.4, 4.4)), Beat::new(SHUT, r.range(1.7, 2.2)), Beat::new(DONE, r.range(3.0, 3.6))];
    }
    let mut v = vec![Beat::of(MEET, shy, r.range(3.8, 4.6))];
    if !l.awake {
        v.push(Beat::of(TALK, 2, r.range(4.8, 6.2)));
    } else {
        v.push(Beat::of(TALK, (l.fear > 0.55) as u8, r.range(6.6, 9.0)));
        if r.chance(0.6) {
            // had they finished? They had not
            v.push(Beat::new(AGAIN, r.range(2.0, 2.6)));
            v.push(Beat::of(TALK, (l.fear > 0.55) as u8, r.range(2.6, 4.0)));
        }
    }
    v.push(Beat::new(PART, r.range(3.0, 3.6)));
    v.push(Beat::new(OPEN, r.range(2.8, 3.4)));
    v.push(Beat::new(SPIN, r.range(2.0, 2.5)));
    let n = 2 + r.below(2) as u8;
    let mut how = r.below(3) as u8;
    let snaps = r.chance(0.6).then(|| r.below(n as usize - 1) as u8);
    for i in 0..n {
        v.push(Beat::of(WEAVE, weave(how, i, n), r.range(9.0, 11.0) / n as f32));
        if snaps == Some(i) {
            v.push(Beat::of(SNAP, weave(r.below(6) as u8, i, n), r.range(1.8, 2.3)));
        }
        how = (how + 1 + r.below(2) as u8) % 3;
    }
    v.push(Beat::new(SHEAR, r.range(2.0, 2.4)));
    v.push(Beat::new(LAY, r.range(3.4, 4.0)));
    v.push(Beat::new(SHUT, r.range(1.8, 2.2)));
    v.push(Beat::of(SEW, r.below(2) as u8, r.range(4.4, 5.4)));
    v.push(Beat::new(SET, r.range(3.8, 4.6)));
    v.push(Beat::new(DARK, r.range(3.2, 3.8)).does(Does::Joins(1)).at(0.54));
    v.push(Beat::new(TURN, r.range(3.0, 3.6)));
    v.push(Beat::of(DOWN, r.below(2) as u8, r.range(5.0, 6.0)));
    v.push(Beat::of(ASK, r.below(2) as u8, r.range(5.6, 6.6)));
    v.push(Beat::new(DONE, r.range(3.0, 3.6)));
    v
}
fn change(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let there = l.soul && l.awake;
    let hush = there && l.fear > 0.55 && r.chance(0.8);
    let mut v = vec![Beat::new(COME, r.range(1.3, 1.7)), Beat::of(CHIN, hush as u8, r.range(1.5, 1.9) + 0.8 * hush as u8 as f32), Beat::new(TAKE, r.range(2.5, 3.1))];
    let first = r.below(2) as u8;
    v.push(Beat::of(HEAR, first, r.range(3.2, 4.2)));
    if r.chance(0.4) {
        // once more: it has not decided yet
        v.push(Beat::of(HEAR, 1 - first, r.range(2.8, 3.4)));
    }
    v.push(Beat::of(CROSS, r.below(2) as u8, r.range(2.0, 2.6)));
    v.push(Beat::new(GIVE, r.range(2.5, 3.0)).does(Does::Own(1)).at(0.52));
    if l.soul {
        let who = r.below(2) as u8;
        let how = if there { 0 } else { ASLEEP };
        v.push(Beat::of(SPEAK, who | how, r.range(2.2, 2.7)));
        v.push(Beat::of(SPEAK, 1 - who | how, r.range(2.0, 2.5)));
    }
    v.push(Beat::new(REST, r.range(2.0, 2.6)));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        COME => Touch::Taken,
        MEET | PART => Touch::Carried,
        // (it is each other that they look at)
        TALK | CHIN => Touch::Looked,
        AGAIN | SNAP | LOOK | ASK => Touch::Waits,
        OPEN => Touch::Opened,
        SPIN | WEAVE | TAKE => Touch::Drawn,
        SEW => Touch::Mended,
        SET => Touch::Painted,
        // the first word they say with that is as good as somebody else in there. (From `TAKE` to `GIVE` they cannot say anything)
        LAY | DARK | SPEAK => Touch::Joined,
        DONE | REST => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- what flies off it, and what one hears

const FIRE: u32 = 0xFF9A48;
const GHOST: [u32; 2] = [0xFFAC74, 0x92CCFF];
fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    if c.full <= 0.0 { return }
    let mut push = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| if much > 0.02 { out.push(Fx { what, at, way, much, hue }) };
    // ---- the fire, that is never out; and over it whatever comes up out of the kettle. When they are together over that it is all the light there is on them
    let close = match c.beat.what { MEET => c.from(0.5, 1.0), TALK | AGAIN => 1.0, PART => 1.0 - c.from(0.1, 0.5), ASK => c.from(0.3, 0.55), _ => 0.0 };
    let lick = 0.86 + 0.14 * (c.t * 9.0).sin() * (c.t * 5.3).sin();
    push(Stuff::Glow, KETTLE - Vec3::Y * 9.0, Vec3::X * 44.0, 0.55 * lick, FIRE);
    push(Stuff::Glow, KETTLE + Vec3::new(0.0, 7.0, -7.0), Vec3::X * 46.0, (0.30 + 0.50 * close) * lick, FIRE);
    push(Stuff::Steam, KETTLE + Vec3::Y * 2.0, Vec3::new(1.0, 13.0, 2.0), 0.10 * (1.0 - close) + if c.is(SET) { 0.2 * (1.0 - c.from(0.0, 0.3)) } else { 0.0 }, 0xE8DCC8);
    // ---- what is behind the doors
    let (d, l) = (doors(c), lamps(c));
    for i in 0..2 {
        let open = (d[i][0] + d[i][1]).min(2.0) * 0.5;
        push(Stuff::Glow, upon(c, i, [0.0, HOLLOW[1], SEAM + 4.0]), Vec3::X * 46.0, 1.1 * open * l[i].min(1.0), GHOST[i]);
    }
    // ---- and the band, wherever that is
    let b = band(c);
    if b.big > 0.5 && b.long > 0.2 {
        let mid = b.at - Vec3::Y * BANDED * b.long * 0.5 + Vec3::NEG_Z * 4.0;
        let shut = if c.is(SHUT) { d[0][0].min(1.0) } else { 1.0 };
        for (i, q) in LR.into_iter().enumerate() {
            push(Stuff::Glow, mid + Vec3::X * 5.0 * q, Vec3::X * (30.0 + 16.0 * b.long), 0.7 * b.long.min(1.0) * shut, GHOST[i]);
        }
    }
    let tip = |n: usize| j.point(TIP[n / 3] + (n % 3) as u8, finger(side(n / 3), n % 3)[3].to_array());
    match c.beat.what {
        SPIN | WEAVE if soul(c) => for i in 0..2 { push(Stuff::Glow, tip(i * 3 + 1), Vec3::X * 26.0, 0.45 * if c.is(SPIN) { c.from(0.2, 0.6) } else { 1.0 }, GHOST[i]) },
        SNAP if soul(c) => {
            let n = ((c.beat.arg & 7) as usize).min(5);
            let k = (c.k - 0.09) * 9.0;
            if (0.0..1.0).contains(&k) { push(Stuff::Sparks, tip(n) - Vec3::Y * 3.0, Vec3::new(-side(n / 3) * 10.0, 9.0, -6.0), 0.3 * (1.0 - k), GHOST[n / 3]) }
            // (and a small one where it is put together again)
            push(Stuff::Glow, b.at - Vec3::Y * (BANDED * b.long + 1.0), Vec3::X * 24.0, 0.9 * c.over(0.66, 0.72, 0.76, 0.95), 0xFFF0D8);
        }
        SHEAR if soul(c) => push(Stuff::Embers, BAR - Vec3::Y * (BANDED + 2.0), Vec3::new(0.0, -6.0, -3.0), 0.12 * c.over(0.08, 0.12, 0.3, 0.44), 0xFFE0C0),
        SET if soul(c) => {
            // it hisses wherever that goes
            let p = tools(c)[1].end(1);
            let on = c.over(0.30, 0.36, 0.80, 0.86);
            push(Stuff::Steam, p, Vec3::new(2.0, 9.0, -7.0), 0.34 * on, 0xE8DCC8);
            push(Stuff::Glow, p + Vec3::NEG_Z * 2.0, Vec3::X * 24.0, 0.5 * on, FIRE);
        }
        // the seam goes on smoking for a while; and out of the other one comes the last of whoever that was
        DARK if soul(c) => {
            push(Stuff::Steam, upon(c, 0, [0.0, 12.0, SEAM + 1.0]), Vec3::new(0.0, 9.0, -3.0), 0.16 * (1.0 - c.k), 0xE8DCC8);
            push(Stuff::Smoke, upon(c, 1, [0.0, 12.0, SEAM]), Vec3::new(1.0, 14.0, -3.0), 0.34 * c.over(c.beat.when, c.beat.when + 0.08, 0.72, 0.98), 0xC8D0DC);
        }
        HEAR | CROSS | TAKE | GIVE => {
            for (i, p) in voices(c).into_iter().enumerate() {
                let sings = if c.is(HEAR) { singing(c, i) } else { 0.0 };
                push(Stuff::Glow, p.at + Vec3::NEG_Z * 3.0, Vec3::X * (26.0 + 12.0 * sings), (0.45 + 0.6 * sings) * p.big.min(1.0), GHOST[i]);
            }
        }
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        MEET => &[Heard(0.03, "stone_slide", 0.35), Heard(0.46, "stone_slide", 0.25), Heard(0.70, "vertebra", 0.12), Heard(0.95, "porcelain", 0.15)],
        TALK if b.arg == 0 => &[Heard(0.30, "drum_fingers", 0.14), Heard(0.62, "drum_fingers", 0.12)],
        TALK if b.arg == 1 => &[Heard(0.05, "vertebra", 0.15), Heard(0.40, "breath", 0.15)],
        TALK => &[Heard(0.15, "creak_brass", 0.10), Heard(0.50, "creak_brass", 0.10), Heard(0.82, "breath", 0.12)],
        AGAIN => &[Heard(0.03, "stone_slide", 0.22), Heard(0.56, "stone_slide", 0.22), Heard(0.96, "porcelain", 0.12)],
        PART => &[Heard(0.02, "porcelain", 0.15), Heard(0.06, "stone_slide", 0.35), Heard(0.50, "stone_slide", 0.30)],
        OPEN => &[Heard(0.11, "button", 0.30), Heard(0.23, "button", 0.30), Heard(0.35, "button", 0.30), Heard(0.50, "creak_lid", 0.30), Heard(0.58, "creak_lid", 0.25)],
        SPIN => &[Heard(0.10, "one_thread", 0.25), Heard(0.23, "one_thread", 0.25), Heard(0.36, "one_thread", 0.25), Heard(0.50, "wire_run", 0.15)],
        // (as often as the comb comes up: `stroke`)
        WEAVE if b.arg >> 5 & 3 > 1 => &[Heard(0.19, "beat_home", 0.30), Heard(0.39, "beat_home", 0.28), Heard(0.59, "beat_home", 0.32), Heard(0.79, "beat_home", 0.28), Heard(0.98, "beat_home", 0.30)],
        WEAVE => &[Heard(0.12, "beat_home", 0.30), Heard(0.245, "beat_home", 0.26), Heard(0.37, "beat_home", 0.32), Heard(0.495, "beat_home", 0.28), Heard(0.62, "beat_home", 0.30), Heard(0.745, "beat_home", 0.26), Heard(0.87, "beat_home", 0.32), Heard(0.99, "beat_home", 0.28)],
        SNAP => &[Heard(0.09, "thread_goes", 0.40), Heard(0.44, "vertebra", 0.12), Heard(0.70, "one_thread", 0.25)],
        SHEAR => &[Heard(0.10, "snip", 0.30), Heard(0.17, "snip", 0.25), Heard(0.44, "silk", 0.20), Heard(0.92, "clink", 0.12)],
        LAY => &[Heard(0.06, "silk", 0.15), Heard(0.50, "silk", 0.25), Heard(0.70, "silk", 0.20)],
        SHUT => &[Heard(0.02, "creak_lid", 0.20), Heard(0.48, "button", 0.25), Heard(0.80, "clunk", 0.30)],
        SEW => &[Heard(0.11, "needle", 0.20), Heard(0.21, "laces", 0.15), Heard(0.33, "needle", 0.20), Heard(0.43, "laces", 0.15), Heard(0.56, "needle", 0.20), Heard(0.66, "laces", 0.15), Heard(0.78, "needle", 0.20), Heard(0.88, "laces", 0.15)],
        SET => &[Heard(0.10, "bubbles", 0.20), Heard(0.34, "quench_hiss", 0.15), Heard(0.50, "brush_stroke", 0.15), Heard(0.66, "brush_stroke", 0.15)],
        DARK => &[Heard(0.04, "vertebra", 0.20), Heard(0.12, "vertebra", 0.20), Heard(0.20, "vertebra", 0.20), Heard(0.28, "vertebra", 0.20), Heard(0.50, "light_out", 0.40), Heard(0.92, "clunk", 0.20)],
        TURN => &[Heard(0.02, "stone_slide", 0.30), Heard(0.40, "stone_slide", 0.25), Heard(0.64, "vertebra", 0.15), Heard(0.72, "vertebra", 0.15), Heard(0.80, "vertebra", 0.15)],
        DOWN => &[Heard(0.21, "clink", 0.25), Heard(0.46, "wire_run", 0.25), Heard(0.66, "wire_run", 0.18), Heard(0.86, "porcelain", 0.35)],
        ASK if b.arg == 0 => &[Heard(0.02, "stone_slide", 0.30), Heard(0.52, "porcelain", 0.15), Heard(0.61, "drum_fingers", 0.14)],
        ASK => &[Heard(0.02, "stone_slide", 0.30), Heard(0.52, "porcelain", 0.15), Heard(0.61, "drum_fingers", 0.14), Heard(0.82, "silk", 0.10)],
        LOOK => &[Heard(0.26, "clink", 0.15), Heard(0.48, "clink", 0.12), Heard(0.70, "reach", 0.15)],
        DONE => &[Heard(0.05, "stone_slide", 0.30), Heard(0.50, "stone_slide", 0.20), Heard(0.95, "bubbles", 0.12)],
        COME => &[Heard(0.05, "reach", 0.20), Heard(0.70, "clink", 0.12)],
        CHIN => &[Heard(0.15, "vertebra", 0.15), Heard(0.72, "porcelain", 0.12)],
        TAKE => &[Heard(0.08, "reach", 0.15), Heard(0.42, "clink", 0.20), Heard(0.52, "wet_pull", 0.25), Heard(0.64, "breath", 0.20)],
        HEAR => &[Heard(0.34, "reed_voice", 0.35), Heard(0.64, "reed_voice", 0.35)],
        CROSS => &[Heard(0.06, "reach", 0.20), Heard(0.48, "reach", 0.15)],
        GIVE => &[Heard(0.10, "reach", 0.15), Heard(0.47, "clunk", 0.20), Heard(0.60, "breath", 0.20)],
        // (that they draw in their breath after it belongs to the word)
        SPEAK if b.arg & ASLEEP == 0 => &[Heard(0.26, "wrong_word", 0.40), Heard(0.46, "vertebra", 0.20)],
        SPEAK => &[Heard(0.30, "breath", 0.20)],
        REST => &[Heard(0.10, "vertebra", 0.12), Heard(0.95, "bubbles", 0.12)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::SPLICER,
    draw: frame,
    calls: "the splice",
    says: "A pair of hands, as large as somebody. They bring two together, and let them talk, and make one of them; and one is left over.",
    ways: &[
        Way { calls: "two into one", says: "Both of them are in there afterwards, and nobody can say which of them says it. The other one is empty, and goes on the shelf.", plan: join },
        Way { calls: "change voices", says: "It takes the voice out of each of them, listens to both, and gives each the other's. The first word is the worst.", plan: change },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("fire", 0.15)),
    places: 2,
    ports: &[],
    solid: &[[-62.0, 0.0, -26.0, 62.0, 110.0, 36.0], [-36.0, 14.0, -40.0, 36.0, 46.0, -26.0]],
}];
