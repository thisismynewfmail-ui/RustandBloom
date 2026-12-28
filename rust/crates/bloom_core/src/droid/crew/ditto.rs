//! Ditto, who fetches and carries, and has never said anything of its own.
//!
//! What it has for a head is a stand, and on that it keeps the faces of those it has liked. The one in front is whoever suits what it feels: it has somebody for everything,
//! and only the eyes behind the holes are always the same. It has nobody for being afraid. Their last words are on wax, in its chest, and come out of the horn exactly as
//! they went in.

use super::deacon::{finger, grow, grown, stained, thorn, vertebra};
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W};
use crate::body::paint::{Part, HEAD_BOT, HEAD_TOP};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::misc::nape;
use crate::droid::shell::{self, Coat, Ink, Stuff, FINE};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

pub static MOULD: Mould = Mould {
    torso: &[
        [0.0, 2.60, 1.80, 2.20], [1.4, 3.40, 2.60, 2.60], [6.0, 3.50, 3.00, 2.40], [11.0, 2.90, 2.80, 1.50], [13.0, 2.20, 2.30, 1.30], [15.0, 2.20, 1.90, 1.90], [18.0, 2.10, 1.70, 1.90], [20.0, 1.90, 1.50, 1.70],
    ],
    arm: &[[0.0, 0.85, 0.95], [3.0, 0.95, 1.05], [7.0, 0.90, 1.00], [9.5, 0.75, 0.85], [11.0, 0.80, 0.90], [14.0, 0.80, 0.90], [19.0, 0.65, 0.70], [20.0, 0.60, 0.65]],
    leg: &[
        [0.0, 1.05, 1.15, 1.25, 1.75], [2.0, 1.15, 1.25, 1.35, 1.75], [6.0, 1.15, 1.25, 1.30, 1.75], [11.2, 0.85, 0.95, 0.95, 1.75], [12.5, 0.80, 0.85, 0.85, 1.75],
        [14.6, 0.95, 0.95, 1.25, 1.75], [18.0, 0.95, 0.95, 1.30, 1.75], [23.4, 0.65, 0.70, 0.80, 1.75], [24.6, 0.60, 0.60, 0.60, 1.75], [26.0, 0.60, 0.60, 0.60, 1.75],
    ],
    head: [8.0, 10.6, 8.0], shoulder: 38.0, hip: 26.2, crotch: 24.6, knee: 14.2, ankle: 2.4, joint: 1.30, elbow: 12.4, wrist: 23.8, hand: 6.0, reach: 4.90, foot: [8.0, 3.6], neck: 1.20,
};

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => stand(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => arm(k),
        Seat::LegL | Seat::LegR => leg(k),
    }
}

// ---------------------------------------------------------------- faces

/// How far a face stands out at a place on it, against its depth: `x` from the middle to an ear, `y` from the chin (-1) to the hair (1).
fn relief(x: f32, y: f32) -> f32 {
    let soft = |dx: f32, dy: f32| (-(dx * dx + dy * dy)).exp();
    let ridge = if y > -0.16 { ((0.36 - y) / 0.50).clamp(0.0, 1.0) } else { ((y + 0.26) / 0.10).clamp(0.0, 1.0) };
    let a = x.abs();
    (1.0 - 0.80 * x * x - 0.30 * y * y).max(0.0) + 0.34 * ridge * soft(x / 0.15, 0.0) + 0.07 * soft(x / 0.7, (y - 0.42) / 0.12) - 0.17 * soft((a - 0.42) / 0.20, (y - 0.20) / 0.13) + 0.06 * soft((a - 0.52) / 0.2, (y + 0.10) / 0.14) + 0.10 * soft(x / 0.30, (y + 0.45) / 0.10) + 0.12 * soft(x / 0.26, (y + 0.80) / 0.14)
}
/// Where on a face the corners of it are: seven down from the ear to the ear, ten from the hair to the chin, closest together where there is most to see.
const ACROSS: [f32; 7] = [-1.0, -0.64, -0.30, 0.0, 0.30, 0.64, 1.0];
const DOWN: [f32; 10] = [1.0, 0.74, 0.44, 0.20, -0.04, -0.18, -0.34, -0.47, -0.74, -1.0];
/// Which rows of it are wanted: all of a face, or what is over the line of the mouth, or what is under that.
const WHOLE: [usize; 2] = [0, 9];
const BROW: [usize; 2] = [0, 7];
const JAW: [usize; 2] = [7, 9];
/// Where the picture of it is: on the living square, or a corner and a size on the skin layer, in texels.
#[derive(Clone, Copy)]
enum Of { Life, Sheet([f32; 4]) }
/// A face, and nothing behind it. It looks along `-z` of `s`, and is so wide and so high from the middle, and so deep.
fn mask(k: &mut Kit, s: &At, [w, h, deep]: [f32; 3], [from, to]: [usize; 2], of: Of, tint: [u8; 3]) {
    let at = |i: usize, j: usize| {
        let (a, b) = (ACROSS[i], DOWN[j]);
        let (x, y) = (a * (1.0 - 0.40 * b * b).sqrt() * (1.0 - 0.24 * (-b).max(0.0).powf(1.7)), b * (1.0 - 0.26 * a * a).sqrt());
        let (u, v) = ((1.0 - x) * 0.5, (1.0 - y) * 0.5);
        let uv = match of { Of::Life => Vec2::new(u.clamp(0.002, 0.998), v.clamp(0.002, 0.998)) * FACE as f32, Of::Sheet([x0, y0, wide, high]) => Vec2::new(x0 + 0.03 + u * (wide - 0.06), y0 + 0.03 + v * (high - 0.06)) };
        V { p: s.p([x * w * s.m, y * h, -deep * relief(x, y)]), uv, w: s.w, c: [tint[0], tint[1], tint[2], 255] }
    };
    let b = if matches!(of, Of::Life) { &mut *k.f } else { &mut *k.b };
    for (j, i) in (from..to).flat_map(|j| (0..6).map(move |i| (j, i))) {
        b.quad(at(i + 1, j), at(i + 1, j + 1), at(i, j + 1), at(i, j));
    }
}
/// Axes for something that looks along `out`, its head up as far as that can be, and turned about that by so many degrees.
fn looking(out: Vec3, roll: f32) -> Quat {
    let z = -out.normalize_or(Vec3::NEG_Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) * rz(roll)
}

/// One of those whose face it has. What is said of them here is all there is left to say.
struct Who { skin: u32, stuff: Stuff, lips: u32, brow: u32, hair: Option<u32>, smile: f32, eye: [f32; 3], mark: Mark }
#[derive(Clone, Copy, PartialEq)]
enum Mark { None, Tear, Crack, Slit, Grille, Beard, Freckles, Mole }
const WHO: [Who; 14] = [
    // a parlourmaid, whom nobody ever asked twice
    Who { skin: 0xCFC5B9, stuff: Stuff::Porcelain, lips: 0x8E3A36, brow: 0x5A3E30, hair: Some(0x8E6E3C), smile: 0.10, eye: [0.21, 0.13, 0.0], mark: Mark::None },
    // somebody from a front window, who smiled because it was what she was for
    Who { skin: 0xB08870, stuff: Stuff::Plastic, lips: 0x9A1E28, brow: 0x2A1A18, hair: Some(0x241A1C), smile: 0.62, eye: [0.23, 0.10, 0.16], mark: Mark::Mole },
    // an old porter. He laughed at everything, and it has made the laugh larger
    Who { skin: 0xBAA588, stuff: Stuff::Porcelain, lips: 0x7A3A30, brow: 0xC8C0B0, hair: None, smile: 1.0, eye: [0.22, 0.09, -0.10], mark: Mark::Slit },
    // one that had been painted sad, for a theatre
    Who { skin: 0xCECBC4, stuff: Stuff::Porcelain, lips: 0x6E3A48, brow: 0x24242A, hair: None, smile: -0.62, eye: [0.19, 0.12, -0.22], mark: Mark::Tear },
    // a doorkeeper, in iron
    Who { skin: 0x5A5E62, stuff: Stuff::Metal, lips: 0x2A2A2C, brow: 0x34363A, hair: None, smile: -0.45, eye: [0.24, 0.08, 0.30], mark: Mark::Grille },
    // two halves of two, who went through together
    Who { skin: 0xC6BBAE, stuff: Stuff::Porcelain, lips: 0x9A4A44, brow: 0x4A342C, hair: Some(0x7A3020), smile: -0.25, eye: [0.21, 0.12, 0.0], mark: Mark::Crack },
    // a clerk
    Who { skin: 0xAAA08F, stuff: Stuff::Enamel, lips: 0x8A5A50, brow: 0x3A2E28, hair: Some(0x3A2A22), smile: 0.05, eye: [0.17, 0.11, 0.0], mark: Mark::Beard },
    // somebody's gardener
    Who { skin: 0xB48C70, stuff: Stuff::Plastic, lips: 0xA85A4A, brow: 0x8A4A24, hair: Some(0x8A4A26), smile: 0.40, eye: [0.20, 0.13, -0.06], mark: Mark::Freckles },
    // and one in black lacquer, about whom it says nothing at all
    Who { skin: 0x2A2428, stuff: Stuff::Porcelain, lips: 0xA08040, brow: 0xA08040, hair: None, smile: 0.25, eye: [0.24, 0.09, 0.10], mark: Mark::None },
    // ---- those it does not put on any more, and will not give away. A cook, who talked all day
    Who { skin: 0xA87C64, stuff: Stuff::Plastic, lips: 0x94302C, brow: 0x2C201C, hair: Some(0x2A1E1C), smile: 0.52, eye: [0.21, 0.10, 0.12], mark: Mark::None },
    // one who took the tickets, and knew them by their hats
    Who { skin: 0xB48C70, stuff: Stuff::Plastic, lips: 0x9A4A3A, brow: 0x7A3E1C, hair: Some(0x8A4422), smile: 0.24, eye: [0.19, 0.12, -0.08], mark: Mark::Freckles },
    // a night nurse
    Who { skin: 0xA69C8C, stuff: Stuff::Enamel, lips: 0x7E4C44, brow: 0x4A4038, hair: Some(0x4C4642), smile: -0.12, eye: [0.18, 0.10, -0.14], mark: Mark::Mole },
    // a singer. It has her song as well
    Who { skin: 0xCBC7C0, stuff: Stuff::Porcelain, lips: 0x8A1C24, brow: 0x1C1618, hair: Some(0x1C1618), smile: 0.14, eye: [0.22, 0.10, 0.20], mark: Mark::None },
    // and a bride, out of a shop
    Who { skin: 0xCDC1B4, stuff: Stuff::Porcelain, lips: 0x9A5A54, brow: 0x7A5E3C, hair: Some(0x92743E), smile: 0.20, eye: [0.20, 0.12, -0.04], mark: Mark::None },
];
/// Does a crack run through a point? `px` is how far it is to the next: so none of them has gaps in it, however coarse the picture is.
fn cracked(seed: u64, x: f32, y: f32, px: f32) -> bool {
    let at = |x: f32, y: f32| tile_value(seed ^ 0xC4AC, x, y, 64) > 0.5;
    at(x, y) != at(x + px, y) || at(x, y) != at(x, y + px)
}
/// What there is at a point of somebody's face: a place one looks through (whose eye, and how far in from the edge of it), or a colour, how it takes the light, and how
/// much lighter or darker.
enum Spot { Eye(usize), Skin(Rgb, Stuff, f32) }
fn somebody(q: &Who, x: f32, y: f32, seed: u64, px: f32) -> Spot {
    let (a, i) = (x.abs(), (x < 0.0) as usize);
    let skin = Rgb::hex(q.skin);
    let grain = tile_value(seed ^ 0xFACE, x * 9.0 + 20.0, y * 9.0 + 20.0, 64);
    let broad = tile_value(seed ^ 0xFACF, x * 2.6 + 9.0, y * 3.4 + 9.0, 64);
    // (nobody has dusted them. It is in the corners, along the edge, and wherever a thumb took hold of one)
    let dirt = (0.55 * a.max(y.abs()).powi(4) + (broad - 0.42) * 0.9 + (grain - 0.5) * 0.35 + if (a - 0.44).abs() < 0.16 && (-0.16..0.10).contains(&y) { 0.16 } else { 0.0 }).clamp(0.0, 0.52);
    let grimy = |c: Rgb| c.mix(Rgb::hex(0x43352A), dirt);
    let skin = grimy(skin);
    let plain = |up: f32| Spot::Skin(skin, q.stuff, up);
    let paint = |c: u32| Spot::Skin(grimy(Rgb::hex(c)), Stuff::Enamel, 0.0);
    // ---- what somebody has cut out
    let (dx, dy) = (a - 0.42, y - 0.20 - q.eye[2] * (a - 0.42) * 1.1);
    let hole = (dx / q.eye[0]).hypot(dy / q.eye[1]);
    if hole < 1.0 { return Spot::Eye(i) }
    if q.stuff == Stuff::Porcelain && hole > 1.18 && broad > 0.40 && cracked(seed, x * 1.7 + 30.0, y * 1.7 + 30.0, px * 1.7) { return Spot::Skin(Rgb::hex(0x2E2522), Stuff::Enamel, 0.0) }
    if q.mark == Mark::Crack {
        // (two halves, and they never matched)
        let line = x - 0.10 * (y * 7.0).sin() - 0.08 * y;
        if line.abs() < 0.035 { return paint(0x141012) }
        if line < 0.0 && hole >= 1.18 && !(-0.62..-0.34).contains(&y) { return Spot::Skin(grimy(Rgb::hex(0x8A9894)), Stuff::Enamel, if y > 0.70 { -1.6 } else { (grain - 0.5) * 1.2 }) }
    }
    if hole < 1.18 { return Spot::Skin(skin.mix(Rgb::hex(0x2A1C1C), if dy > 0.0 { 0.75 } else { 0.45 }), q.stuff, 0.0) }
    if let Some(h) = q.hair { if y > 0.72 + 0.12 * (x * 5.0 + 1.0).sin() - 0.10 * a { return Spot::Skin(grimy(Rgb::hex(h)), Stuff::Cloth, if ((x * 26.0 + y * 5.0) as i32).rem_euclid(3) == 0 { -1.6 } else { 0.4 }) } }
    let brow = 0.42 + 0.05 * (a * 3.0).sin() + q.eye[2] * (a - 0.42) * 0.8;
    if (y - brow).abs() < 0.032 && (0.18..0.70).contains(&a) { return paint(q.brow) }
    // ---- a mouth
    let half = 0.24 + 0.16 * q.smile.max(0.0);
    let line = -0.46 + q.smile * 0.16 * ((a / half).powi(2) - 0.35);
    let u = a / half;
    if q.mark == Mark::Grille {
        if a < 0.40 && (y + 0.46).abs() < 0.16 { return if ((x + 1.0) * 26.0) as i32 % 3 == 0 { paint(0x7A7E82) } else { paint(0x0C0C0E) } }
    } else if u < 1.0 {
        if (y - line).abs() < 0.022 { return paint(0x1C1010) }
        if (y - line).abs() < 0.085 * (1.0 - u * u * 0.8) { return paint(q.lips) }
    } else if q.mark == Mark::Slit && a < 0.80 {
        // (it was not wide enough for what has to come out of it)
        let line = line + (a - half) * 0.62;
        if (y - line).abs() < 0.030 { return paint(0x160C0C) }
        if (y - line).abs() < 0.090 && ((a * 30.0) as i32) % 4 == 0 { return paint(0x2A2422) }
    }
    match q.mark {
        Mark::Tear if (x - 0.40).abs() < 0.045 && (-0.42..0.04).contains(&y) || (x - 0.40).hypot((y + 0.42) * 0.8) < 0.075 => return paint(0x2A3A5A),
        Mark::Beard if y < -0.24 && a < 0.62 && grain < 0.46 + 0.3 * (-y - 0.24) => return Spot::Skin(skin.mix(Rgb::hex(q.brow), 0.55), Stuff::Enamel, 0.0),
        Mark::Freckles if (-0.16..0.10).contains(&y) && a < 0.7 && grain > 0.70 => return Spot::Skin(skin.mix(Rgb::hex(0x7A3A1C), 0.5), q.stuff, 0.0),
        Mark::Mole if (x + 0.34).hypot(y + 0.30) < 0.035 => return paint(0x1C1212),
        _ => {}
    }
    if a < 0.06 && (-0.2..0.3).contains(&y) { return plain(0.8) }
    if (0.06..0.15).contains(&a) && (-0.22..-0.12).contains(&y) { return plain(-1.6) }
    if q.stuff == Stuff::Porcelain && q.skin != 0x2A2428 && (a - 0.52).hypot((y + 0.16) * 1.2) < 0.17 { return Spot::Skin(skin.mix(Rgb::hex(0xC46A5E), 0.34), q.stuff, 0.0) }
    plain(if a > 0.80 || y < -0.86 { -1.0 } else { 0.0 } + (grain - 0.5) * 0.8)
}
/// Paint one of them who is not in use: `at` its corner in texels, and so many across and down.
fn hung(c: &mut Canvas, q: &Coat, n: usize, at: [i32; 4]) {
    let [x0, y0, w, h] = at.map(|v| v * FINE);
    let who = &WHO[n % WHO.len()];
    for (i, j) in (0..h).flat_map(|j| (0..w).map(move |i| (i, j))) {
        let (x, y) = (1.0 - (i as f32 + 0.5) / w as f32 * 2.0, 1.0 - (j as f32 + 0.5) / h as f32 * 2.0);
        let ink = match somebody(who, x, y, q.seed + n as u64, 2.0 / h as f32) { Spot::Eye(_) => Ink::new(Rgb::hex(0x070608), Stuff::Rubber), Spot::Skin(c, s, up) => Ink { up, ..Ink::new(c, s) } };
        let px = q.weather(ink, 0.2, 0.3, x0 + i, y0 + j);
        c.put(x0 + i, y0 + j, if px[3] == 0 { ink.c.mix(Rgb::hex(0x3A2E26), 0.6).a(255) } else { px });
    }
}
/// The six places on a head's own plan where one can be kept: round it, and at both ends.
const HOOKS: [[i32; 4]; 6] = [[0, 46, 13, 13], [13, 46, 13, 13], [26, 46, 13, 13], [39, 46, 13, 13], [HEAD_TOP.0, HEAD_TOP.1, 13, 13], [HEAD_BOT.0, HEAD_BOT.1, 13, 13]];
/// Who hangs there.
const KEPT: [usize; 6] = [9, 10, 11, 8, 12, 13];

// ---------------------------------------------------------------- it

fn stand(k: &mut Kit) {
    let h = head_at(k);
    let w = h.w;
    neck_end(k, 2.0);
    // ---- what it is itself: a knob, that has been in the dark a long time, and the straps they are fastened by
    k.dome(h.p([0.0, 5.6, 0.4]), Vec3::new(3.0, 3.9, 3.1) * h.u, Quat::IDENTITY, -1.0, 1.0, 5, 8, Dab::Rubber, w);
    h.hub(k, [0.0, 1.4, 0.2], [0.0, 1.0, 0.0], 1.7, 1.8, 8, Dab::JointDark, Dab::JointDark);
    let o = h.p([0.0, 5.6, 0.4]);
    for (y, r, tip) in [(6.6f32, 3.35f32, 10.0f32), (4.6, 3.25, -14.0)] {
        let v: Vec<(Vec3, f32)> = (0..=8).map(|i| { let g = i as f32 / 8.0 * TAU; (h.p([g.sin() * r, y + (g - 1.0).sin() * tip * 0.06, 0.4 - g.cos() * r]), 0.36 * h.u) }).collect();
        grow(k, &v, &|q| q - o, grown(4, 1, 0.34, 0.6, Dab::Trim), &|_| w);
    }
    // ---- the one in front, and two more behind that, because it could not decide
    let front = h.to([0.0, 6.0, -3.5]);
    mask(k, &front, [4.4, 5.9, 2.3], WHOLE, Of::Life, [255; 3]);
    let sheet = |n: usize| Of::Sheet(HOOKS[n].map(|v| v as f32));
    for (i, (p, q, size, n, tint)) in [([-1.25f32, 1.1, 0.95], [0.10f32, 0.05, -1.0, 9.0], 1.02f32, 0usize, [214u8, 208, 202]), ([1.15, -0.55, 1.5], [-0.12, -0.05, -1.0, -11.0], 1.05, 2, [196, 190, 184])].into_iter().enumerate() {
        if !kept(k, 10 + i as i64) { continue }
        let s = At { q: looking(Vec3::new(q[0], q[1], q[2]), q[3]), ..front.to(p) };
        mask(k, &s, [4.3 * size, 5.7 * size, 2.0], WHOLE, sheet(n), tint);
    }
    // ---- and the others, on wires, each looking where it was turned the last time it was wanted: one always looks at whoever comes up from behind
    let nod = |t: f32| W::mix(B::Head, B::Ahoge, t);
    // (where, which way it looks and how it is turned, how large, who, what carries it, and how much light there is)
    type Kept = (P, [f32; 4], f32, usize, W, [u8; 3]);
    let far: [Kept; 8] = [
        ([-7.4, 6.2, 0.4], [-0.90, 0.04, -0.55, 9.0], 0.90, 1, w, [255; 3]),
        ([7.2, 7.8, 1.0], [0.92, 0.12, -0.40, -12.0], 0.94, 3, w, [255; 3]),
        ([5.6, 14.6, 0.8], [0.42, 0.30, -0.85, -27.0], 0.76, 4, nod(0.5), [255; 3]),
        ([-2.9, 16.2, 0.4], [-0.22, 0.26, -0.94, 13.0], 0.80, 5, nod(0.8), [255; 3]),
        ([-9.0, 12.6, 1.4], [-0.62, 0.22, -0.75, 34.0], 0.72, 2, nod(0.3), [232, 226, 220]),
        ([7.4, 0.4, 0.8], [0.84, -0.10, -0.55, -40.0], 0.68, 0, w, [226, 214, 206]),
        ([0.4, 5.0, 6.6], [0.10, 0.10, 1.0, 172.0], 0.98, 5, W::mix(B::Head, B::Tail1, 0.6), [232, 216, 204]),
        ([-6.2, -2.4, 1.6], [-0.80, -0.15, -0.60, 28.0], 0.76, 2, W::one(B::LockL2), [250, 236, 224]),
    ];
    for (i, (p, q, size, n, on, tint)) in far.into_iter().enumerate() {
        if !kept(k, 20 + i as i64) { continue }
        let out = Vec3::new(q[0], q[1], q[2]).normalize();
        let s = At { q: looking(out, q[3]), w: on, ..h.to(p) };
        mask(k, &s, [4.3 * size, 5.6 * size, 2.1 * size], WHOLE, sheet(n), tint);
        // (a stick to every one of them, and a dab of wax)
        let end = s.p([0.0, -0.6, 0.2]) - out * 0.5 * h.u;
        let root = o + (end - o).normalize_or(Vec3::Y) * 2.6 * h.u;
        let bow = Vec3::new(0.4, 0.8, 0.5) * h.u * if i % 2 == 0 { 1.0 } else { -1.0 };
        grow(k, &[(root, 0.24 * h.u), (root.lerp(end, 0.55) + bow, 0.18 * h.u), (end, 0.30 * h.u)], &|_| Vec3::Y, grown(4, 1, 1.0, 0.7, Dab::Joint), &|t| if t < 0.4 { w } else { on });
    }
    // the hair of the one behind was left on, and hangs
    let hair = |t: f32| if t < 0.25 { W::mix(B::Head, B::Tail1, 0.6) } else if t < 0.6 { W::one(B::Tail2) } else { W::one(B::Tail3) };
    if kept(k, 24) {
        for (i, (x, long, r)) in [(-1.9f32, 9.5f32, 0.75f32), (-0.7, 12.5, 0.95), (0.6, 11.0, 0.9), (1.8, 13.5, 0.7), (2.7, 8.0, 0.6)].into_iter().enumerate() {
            let z = 6.6 + 0.5 * (i % 2) as f32;
            let v = [([x + 0.2, 1.2, z - 0.4], r * 0.7), ([x, -1.4, z + 0.5], r), ([x * 1.15, 1.2 - long * 0.62, z], r * 0.8), ([x * 1.3, 1.2 - long, z + 0.6], r * 0.08)].map(|(q, r)| (h.p(q), r * h.u));
            grow(k, &v, &|_| Vec3::Z, grown(4, 1, 0.45, 0.5, Dab::Own), &hair);
        }
    }
    // ---- it holds the front one on with a hand it has for that. It is a small one, and it does not get tired
    let from = k.b.v.len();
    let v = |p: [f32; 3], r: f32| (h.p(p), r * h.u);
    grow(k, &[v([0.9, -0.3, -0.6], 0.60), v([2.6, -1.7, -1.8], 0.46), v([4.0, -2.2, -3.6], 0.58)], &|_| Vec3::Y, grown(5, 1, 1.0, 0.5, Dab::JointDark), &|_| w);
    grow(k, &[v([4.0, -2.2, -3.6], 0.60), v([2.6, -1.9, -5.2], 0.42), v([1.1, -1.5, -5.9], 0.46)], &|_| Vec3::Y, grown(5, 1, 1.0, 0.5, Dab::JointDark), &|_| w);
    let fingers = k.b.v.len();
    square(k, 0, |k| {
        grow(k, &[v([1.3, -1.5, -5.8], 0.62), v([0.7, -1.3, -6.0], 0.74)], &|_| Vec3::NEG_Z, grown(6, 1, 0.8, 0.6, Dab::Own).shut(), &|_| w);
        for i in 0..4 {
            let y = -0.75 - 0.46 * i as f32;
            grow(k, &[v([0.75, y, -6.3], 0.26), v([0.0, y + 0.05, -6.75], 0.25), v([-0.62, y + 0.05, -6.2], 0.23), v([-0.35, y, -5.7], 0.20)], &|_| Vec3::NEG_Z, grown(4, 1, 1.0, 0.6, Dab::Own), &|_| w);
        }
        grow(k, &[v([0.6, -0.9, -5.6], 0.28), v([-0.3, -0.5, -5.45], 0.26), v([-0.9, -0.15, -5.7], 0.20)], &|_| Vec3::NEG_Z, grown(4, 1, 1.0, 0.6, Dab::Own), &|_| w);
    });
    stained(k, fingers, [226, 210, 198]);
    stained(k, from, [240, 236, 236]);
    h.rod(k, [0.0, 1.0, -5.7], [0.0, -3.4, -6.1], 0.20, Dab::Trim);
}

fn trunk(k: &mut Kit) {
    let u = k.k;
    let [c, _] = trunk_at(k, 13.0);
    let p = At { w: W::one(B::Pelvis), ..c };
    let by = |k: &Kit, y: f32| k.w_torso(c.p([0.0, y, 0.0]));
    let out = |q: Vec3| Vec3::new(q.x, 0.0, q.z - 0.2);
    // ---- a thin back, and more of it above the shoulders than there ought to be
    const BACK: [[f32; 4]; 8] = [[-0.5, 1.4, 14.0, 0.50], [-1.9, 1.9, 8.0, 0.54], [-3.4, 2.1, 2.0, 0.58], [-4.9, 2.1, -4.0, 0.60], [-6.4, 1.8, -10.0, 0.62], [-7.9, 1.4, -10.0, 0.64], [-9.4, 1.0, -6.0, 0.66], [-10.9, 0.9, 2.0, 0.66]];
    for [y, z, lean, r] in BACK { let s = At { w: by(k, y), ..c.to([0.0, y, z]).turn(lean, 0.0, 0.0) }; vertebra(k, &s, r, 1.2, 0.9, Dab::JointDark) }
    let (low, top) = (c.p([0.0, 0.3, 1.0]), Vec3::new(0.0, k.s.chin - 0.5 * u, 0.35 * u));
    let on = nape(B::Chest, low.y, top.y);
    let n = ((top.y - low.y) / (0.86 * u)).round().max(1.0) as usize;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let q = low.lerp(top, t) + Vec3::new(0.25 * (t * 6.0).sin(), 0.0, 0.7 * (t * 3.1).sin()) * u;
        vertebra(k, &At { o: q, w: on(q.y), ..c }.turn(16.0 - 38.0 * t, 0.0, 0.0), 0.52, 0.70, 0.7, Dab::JointDark);
    }
    for (x, r, d) in [(0.7f32, 0.22f32, Dab::Rubber), (-0.8, 0.30, Dab::Rubber), (-0.4, 0.15, Dab::Wire)] {
        let v = [c.p([x * 2.0, -1.0, 0.4]), low.lerp(top, 0.35) + Vec3::new(x * 1.2, 0.0, -0.2) * u, top + Vec3::new(x * 0.6, 0.0, -0.2) * u].map(|q| (q, r * u));
        grow(k, &v, &|_| Vec3::NEG_Z, grown(4, 2, 1.0, 0.6, d), &|t| on(v[0].0.y + (v[2].0.y - v[0].0.y) * t));
    }
    if k.bare[0] { k.socket(top, Vec3::Y, 0.80 * u, W::one(B::Neck)) }
    // ---- ribs that are the rack for them: two shelves of rolls, and on every one of them is the last thing somebody said
    for y in [0.55f32, -2.50, -5.55] {
        let v = [[-3.2f32, 0.9], [-3.6, -0.6], [-2.7, -2.2], [0.0, -2.85], [2.7, -2.2], [3.6, -0.6], [3.2, 0.9]].map(|q| (c.p([q[0], y, q[1] + 0.35]), 0.62 * u));
        grow(k, &v, &|_| Vec3::Y, grown(4, 1, 0.22, 0.5, Dab::Second), &|_| c.w);
        // (a lath before each, so that nothing rolls out when it runs)
        for m in [-1.0f32, 1.0] { c.to([1.62 * m, y + 0.10, -2.62]).turn(0.0, -11.0 * m, 0.0).slab(k, [0.0; 3], [3.35, 0.74, 0.16], Dab::SecondDark) }
    }
    for (i, y) in [-0.8f32, -2.3, -3.8, -5.3, -6.8].into_iter().enumerate() {
        for m in [-1.0f32, 1.0] {
            if !kept(k, 20 + i as i64 * 2 + (m > 0.0) as i64) { continue }
            let q = |a: f32, b: f32, z: f32, r: f32| (c.p([a * m, y + b, z]), r * u);
            grow(k, &[q(0.3, 0.3, 1.8, 0.30), q(2.3, 0.4, 2.0, 0.28), q(3.7, 0.0, 0.4, 0.28), q(3.5, -0.5, -1.2, 0.20)], &out, grown(4, 1, 0.6, 0.45, Dab::Bone), &|_| c.w);
        }
    }
    let mut n = 0;
    for (row, y) in [-0.95f32, -4.0].into_iter().enumerate() {
        for (i, x) in [2.58f32, 0.86, -0.86, -2.58].into_iter().enumerate() {
            let s = c.to([x, y, -2.25 + 0.09 * x * x]).turn(0.0, 0.0, 3.0 * (hash01(12, &[row as i64, i as i64]) - 0.5));
            // (one place is empty. That one is on)
            if (row, i) == (1, 3) || !kept(k, 40 + (row * 4 + i) as i64) { s.hub(k, [0.0, -1.2, 0.0], [0.0, 1.0, 0.0], 0.62, 0.3, 8, Dab::JointDark, Dab::Black); continue }
            square(k, 2, |k| s.lathe(k, [0.0; 3], &[(1.32, 0.68), (1.16, 0.84), (-1.16, 0.84), (-1.32, 0.68)], 8, Dab::Own));
            s.hub(k, [0.0, 1.34, 0.0], [0.0, 1.0, 0.0], 0.42, 0.12, 6, Dab::Black, Dab::Black);
            s.turn(0.0, x * -9.0, 0.0).decal(k, [0.0, -0.1, -0.80], On::Front, 1.16, [n % 5 * 17, n / 5 * 13, 17, 13]);
            n += 1;
        }
    }
    // ---- under them what they are played on, with a handle, and a needle that goes along it
    let e = At { w: by(k, -7.2), ..c.to([0.0, -7.25, -1.3]) };
    e.slab(k, [0.0, -1.0, 0.1], [4.0, 0.34, 1.9], Dab::Second);
    for m in [-1.0f32, 1.0] { e.slab(k, [1.75 * m, -0.4, 0.0], [0.26, 1.5, 1.0], Dab::JointDark) }
    square(k, 2, |k| e.hub(k, [0.0; 3], [1.0, 0.0, 0.0], 0.84, 2.9, 10, Dab::Own, Dab::Own));
    square(k, 3, |k| {
        e.hub(k, [0.0; 3], [1.0, 0.0, 0.0], 0.26, 4.9, 6, Dab::Own, Dab::Own);
        e.rod(k, [2.45, 0.0, 0.0], [2.5, -1.5, -0.7], 0.17, Dab::Own);
        e.rod(k, [2.4, -1.5, -0.7], [3.6, -1.5, -0.7], 0.28, Dab::Own);
        e.hub(k, [-0.5, 1.15, -0.5], [0.15, 0.4, -1.0], 0.72, 0.30, 8, Dab::Own, Dab::Own);
    });
    thorn(k, e.p([-0.5, 1.0, -0.4]), e.p([-0.5, 0.55, -0.35]), 0.16 * u, Dab::Joint, e.w);
    // ---- the horn. It comes up beside the throat, and opens there like something in a hothouse
    let pipe = [[-0.5f32, -6.1, -1.9], [-2.5, -6.1, -2.5], [-3.9, -4.3, -2.3], [-4.2, -1.7, -2.2], [-4.0, 0.4, -2.3]].map(|q| (c.p(q), 0.26 * u));
    grow(k, &pipe, &|_| Vec3::X, grown(5, 2, 1.0, 0.6, Dab::Second), &|_| c.w);
    let bell = [([-4.0f32, 0.4, -2.3], 0.34f32), ([-4.05, 1.4, -2.55], 0.50), ([-4.05, 2.15, -3.05], 0.78), ([-4.0, 2.65, -3.75], 1.26), ([-3.95, 2.9, -4.5], 2.00), ([-3.95, 2.95, -4.8], 2.50)];
    grow(k, &bell.map(|(q, r)| (c.p(q), r * u)), &|_| Vec3::Y, grown(12, 1, 1.0, 0.55, Dab::Second), &|_| c.w);
    let lining = [([-4.05f32, 1.5, -2.62], 0.34f32), ([-4.05, 2.2, -3.13], 0.66), ([-4.0, 2.68, -3.83], 1.14), ([-3.95, 2.92, -4.54], 1.90), ([-3.95, 2.97, -4.83], 2.42)];
    let from = k.b.v.len();
    grow(k, &lining.map(|(q, r)| (c.p(q), r * u)), &|_| Vec3::Y, grown(12, 1, 1.0, 0.8, Dab::Trim), &|_| c.w);
    // (it is black at the bottom of it)
    let deep = c.p([-4.05, 1.5, -2.62]);
    for v in &mut k.b.v[from..] { let f = ((v.p.distance(deep) / u - 0.6) / 2.6).clamp(0.06, 1.0); v.c = v.c.map(|q| (q as f32 * f) as u8); v.c[3] = 255 }
    // ---- on its back a frame, and on that what it is taking to where it goes: two boxes for hats
    for m in [-1.0f32, 1.0] {
        let s = c.flip(m);
        grow(k, &[(s.p([1.7, 1.6, 2.6]), 0.30 * u), (s.p([1.9, -2.0, 3.0]), 0.32 * u), (s.p([1.8, -9.6, 2.7]), 0.32 * u), (s.p([1.8, -9.9, 4.6]), 0.28 * u), (s.p([1.8, -9.8, 9.0]), 0.24 * u)], &|_| s.d([1.0, 0.0, 0.0]), grown(5, 1, 1.0, 0.55, Dab::JointDark), &|_| c.w);
        s.strap(k, &[[1.8, -0.2, 2.8], [1.9, 0.75, 1.4], [2.0, 1.0, -0.6], [2.5, 0.7, -2.1], [3.3, -0.8, -2.3], [3.9, -4.0, -0.4], [2.6, -7.2, 2.4]], [1.0, 0.0, 0.35], 0.85, Dab::Trim);
    }
    for (i, (q, r, h, tip)) in [([0.15f32, -7.6, 6.0], 3.15f32, 3.9f32, 0.0f32), ([-0.35, -3.1, 5.9], 2.85, 3.6, 5.0)].into_iter().enumerate() {
        if !kept(k, 60 + i as i64) { continue }
        let s = c.to(q).turn(0.0, 40.0 * i as f32, tip);
        square(k, 0, |k| s.hub(k, [0.0; 3], [0.0, 1.0, 0.0], r, h, 12, Dab::Own, Dab::Black));
        // (the upper one does not shut)
        let lid = s.to([0.0, h * 0.5 - 0.1, 0.0]).turn(if i == 1 { 11.0 } else { 0.0 }, 0.0, 0.0);
        square(k, 1, |k| lid.hub(k, [0.0, 0.1, 0.0], [0.0, 1.0, 0.0], r * 1.06, 1.1, 12, Dab::Own, Dab::Own));
        let band: Vec<(Vec3, f32)> = [[-1.0f32, -1.06], [-1.06, 0.6], [-1.0, 1.35], [0.0, 1.42], [1.0, 1.35], [1.06, 0.6], [1.0, -1.06]].iter().map(|b| (s.p([b[0] * (r + 0.24), b[1] * h * 0.5, 0.0]), 0.34 * u)).collect();
        grow(k, &band, &|v| v - s.o, grown(4, 1, 0.26, 0.6, Dab::Trim), &|_| c.w);
    }
    if kept(k, 61) {
        for (i, (x, z, long)) in [(-2.7f32, 4.4f32, 5.2f32), (-3.3, 5.3, 8.0), (-3.2, 6.3, 6.4), (-2.6, 7.4, 9.0)].into_iter().enumerate() {
            let o = [x * 0.12, 0.0, (z - 5.9) * 0.1];
            let v = [([x * 0.7, -1.5, z], 0.35f32), ([x + o[0], -1.75, z + o[2]], 0.52), ([x * 1.10 + o[0], -1.6 - long * 0.5, z + o[2] * 2.0], 0.48), ([x * 1.06 + o[0], -1.6 - long, z + 0.3 * (i as f32 - 1.5)], 0.05)].map(|(q, r)| (c.p(q), r * u));
            grow(k, &v, &out, grown(4, 1, 0.5, 0.5, Dab::Own), &|_| c.w);
        }
    }
    // ---- hips there is hardly anything to
    let (a, b) = (by(k, -9.8), p.w);
    k.bellows(c.p([0.0, -9.8, 0.4]), c.p([0.0, -11.2, 0.3]), 1.25 * u, 0.30 * u, 2, &|t| blend(a, b, t));
    p.hull(k, [0.0, -11.7, 0.1], &[[0.7, 1.4, 1.2, 0.0, 0.1], [0.3, 2.0, 1.6, 0.0, 0.0], [-0.9, 1.7, 1.4, 0.0, 0.0], [-1.6, 0.8, 0.9, 0.0, 0.0]], 0.44, Dab::Second);
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (l, g) = (k.s.leg_at(m), k.s.arm_at(m));
        let j = Vec3::new(m * l.x, l.hip, 0.0);
        k.hub(j - Vec3::X * m * 0.6 * u, Vec3::X, 0.80 * u, 1.0 * u, 8, Dab::Rubber, Dab::Black, p.w);
        if k.bare[3 + i] { k.socket(j, Vec3::X * m, 0.80 * u, p.w) }
        let (s, x, y) = (c.flip(m), g.x / u, (g.joint - c.o.y) / u);
        grow(k, &[(s.p([0.4, -0.4, -1.3]), 0.34 * u), (s.p([2.2, 0.2, -1.2]), 0.28 * u), (s.p([x - 0.6, y + 0.5, -0.2]), 0.46 * u)], &|_| Vec3::Y, grown(5, 2, 0.8, 0.5, Dab::Bone), &|_| c.w);
        k.hub(s.p([x - 0.7, y, 0.0]), Vec3::X, 0.80 * u, 1.3 * u, 8, Dab::Rubber, Dab::Black, c.w);
        if k.bare[1 + i] { k.socket(s.p([x - 0.1, y, 0.0]), Vec3::X * m, 0.70 * u, c.w) }
    }
    // a ribbon off one of the boxes, tied round where a waist would be
    let hoop: Vec<(Vec3, f32)> = (0..=8).map(|i| { let g = i as f32 / 8.0 * TAU; (p.p([g.sin() * 2.1, -11.1, 0.1 - g.cos() * 1.75]), 0.40 * u) }).collect();
    grow(k, &hoop, &out, grown(4, 1, 0.3, 0.6, Dab::Trim), &|_| p.w);
    let half = |b: B| W::mix(B::Pelvis, b, 0.7);
    for (x, long, r) in [(-1.6f32, 9.5f32, 0.62f32), (-1.0, 6.4, 0.55)] {
        let v = [([x * 0.8, -11.1, -1.6], r * 0.6), ([x, -13.2, -2.2], r), ([x * 1.15, -11.1 - long * 0.7, -2.1], r * 0.9), ([x * 1.3, -11.1 - long, -2.5], r)].map(|(q, r)| (p.p(q), r * u));
        grow(k, &v, &|_| Vec3::NEG_Z, grown(4, 1, 0.16, 0.7, Dab::Trim), &|t| if t < 0.4 { half(B::Sash1) } else { half(B::Sash2) });
    }
}

fn arm(k: &mut Kit) {
    let u = k.k;
    let [sh, el, wr, ha] = arm_at(k);
    let right = k.made() > 0.0;
    let (a, b) = ((sh.o.y - el.o.y) / u, (el.o.y - wr.o.y) / u);
    if shell::open(&k.l) { arm_bones(k, Works::Scrap) }
    let out = |_: Vec3| sh.d([1.0, 0.0, -0.3]);
    let part = Part::Arm(k.side() as i8);
    // ---- the upper part was somebody's
    k.hub(sh.o, Vec3::X, 0.85 * u, 1.5 * u, 8, Dab::Rubber, Dab::Black, sh.w);
    grow(k, &[(sh.p([0.0, -0.4, 0.0]), 0.62 * u), (sh.p([0.0, -0.5 * a, 0.0]), 0.44 * u), (sh.p([0.0, 0.2 - a, 0.0]), 0.62 * u)], &out, grown(6, 1, 1.0, 0.5, Dab::JointDark), &|_| sh.w);
    case(k, part, [1.6, 7.6], cut(0.50, [0.5, 0.30], [0.4, 0.25]), &same, sh.w, [Dab::Shell, Dab::Black]);
    drum(k, el.o, 0.74 * u, 1.8 * u, el.w);
    // ---- and under that there is an elbow too many
    let j = el.p([0.95, -0.46 * b, 0.55]);
    let bone = |k: &mut Kit, p: Vec3, q: Vec3, r: f32| { let d = (q - p).cross(Vec3::X).normalize_or(Vec3::Z) * 0.34 * u; for (d, r) in [(d, r), (-d, r * 0.8)] { grow(k, &[(p + d * 0.7, r * 1.2 * u), (p.lerp(q, 0.5) + d * 1.3, r * 0.75 * u), (q + d * 0.7, r * 1.1 * u)], &out, grown(5, 1, 1.0, 0.5, Dab::JointDark), &|_| el.w) } };
    bone(k, el.p([0.0, -0.3, 0.0]), j, 0.34);
    bone(k, j, wr.o + Vec3::Y * 0.5 * u, 0.30);
    k.hub(j, Vec3::X, 0.62 * u, 1.5 * u, 8, Dab::Rubber, Dab::JointDark, el.w);
    k.hub(j, Vec3::X, 0.26 * u, 1.75 * u, 6, Dab::Joint, Dab::Joint, el.w);
    k.hub(wr.o, Vec3::Y, 0.48 * u, 0.9 * u, 8, Dab::Joint, Dab::JointDark, ha.w);
    let (x, y, ..) = sheet(k.seat);
    let face = Of::Sheet([x as f32, y as f32, 13.0, 10.0]);
    if right {
        // one on the shoulder, for whoever walks beside it
        if kept(k, 1) {
            let s = At { q: looking(sh.d([0.86, 0.34, -0.42]), -8.0 * k.side()), m: 1.0, ..sh.to([0.75, 0.0, -0.2]) };
            mask(k, &s, [1.95, 2.55, 1.0], WHOLE, face, [255; 3]);
        }
        hand(k, &ha);
    } else { mouth(k, &ha, face) }
}
/// Fingers as long as it takes to lift somebody out of a box without waking them. The rings are not its own.
fn hand(k: &mut Kit, ha: &At) {
    let u = k.k;
    let fore = k.side() * k.made();
    let [.., fi, th] = k.arm().upper;
    let h = ha.to([0.0, -0.4, 0.0]);
    square(k, 0, |k| {
        h.hull(k, [0.0, -0.6, 0.0], &[[0.6, 0.36, 0.5, 0.0, 0.0], [0.0, 0.46, 0.86, 0.0, 0.0], [-1.0, 0.36, 1.0, 0.0, 0.0]], 0.46, Dab::Own);
        let f = h.on(fi);
        for i in 0..4 {
            let z = (i as f32 - 1.5) * fore;
            grow(k, &[(h.p([0.05, -0.9, 0.46 * z]), 0.30 * u), (h.p([0.22, -1.7, 0.56 * z]), 0.21 * u), (h.p([0.06, -2.55, 0.68 * z]), 0.34 * u)], &|_| h.d([1.0, 0.0, 0.0]), grown(4, 1, 1.0, 0.6, Dab::Own), &|_| h.w);
            let g = [1.0f32, 1.12, 1.04, 0.86][i];
            let e = finger(k, f.to([0.05, -2.5, 0.70 * z]).turn(-5.0 * z, 0.0, 0.0), 0.32, &[(1.75 * g, 5.0), (1.55 * g, 11.0), (1.30 * g, 13.0)], Dab::Own);
            thorn(k, e.p([0.0, 0.15, 0.0]), e.p([0.0, -0.45, 0.0]), 0.24 * u, Dab::Own, e.w);
        }
        let e = finger(k, h.on(th).to([-0.1, -0.5, -0.8 * fore]).turn(42.0 * fore, 0.0, -6.0), 0.36, &[(1.6, 4.0), (1.35, 10.0), (1.0, 12.0)], Dab::Own);
        thorn(k, e.p([0.0, 0.15, 0.0]), e.p([0.0, -0.4, 0.0]), 0.26 * u, Dab::Own, e.w);
    });
    let f = h.on(fi);
    for (z, y) in [(-1.5f32, 3.5f32), (-0.5, 3.3), (-0.5, 3.75), (0.5, 3.4), (1.5, 3.2)] {
        f.to([0.05, -2.5, 0.70 * z * fore]).turn(-5.0 * z * fore, 0.0, -5.0).hub(k, [0.0, 2.5 - y, 0.0], [0.0, 1.0, 0.0], 0.34, 0.20, 6, Dab::Own, Dab::Own);
    }
}
/// What it has on its left hand is a face as well, and it can make that one speak: four fingers in the brow of it, and a thumb in the chin.
fn mouth(k: &mut Kit, ha: &At, face: Of) {
    let u = k.k;
    let [.., fi, _] = k.arm().upper;
    let h = ha.to([0.0, -0.4, 0.0]);
    let s = At { q: looking(h.d([0.62, -0.74, -0.22]), 0.0), m: 1.0, ..h.to([0.5, -3.5, -0.1]) };
    square(k, 0, |k| {
        h.hull(k, [0.0, -0.6, 0.0], &[[0.6, 0.36, 0.5, 0.0, 0.0], [0.0, 0.46, 0.92, 0.0, 0.0], [-1.1, 0.40, 1.0, 0.0, 0.0]], 0.46, Dab::Own);
        for i in 0..4 {
            let z = 0.52 * (i as f32 - 1.5);
            grow(k, &[(h.p([0.10, -1.3, z]), 0.30 * u), (h.p([0.95, -2.3, z * 1.2]), 0.28 * u), (h.p([1.55, -3.3, z * 1.4]), 0.22 * u)], &|_| h.d([1.0, 0.0, 0.0]), grown(4, 1, 1.0, 0.6, Dab::Own), &|_| h.w);
        }
        let f = h.on(fi);
        grow(k, &[(h.p([-0.3, -1.3, 0.0]), 0.36 * u), (f.p([-0.7, -2.5, 0.0]), 0.34 * u), (f.p([-0.55, -3.9, 0.0]), 0.28 * u)], &|_| h.d([-1.0, 0.0, 0.0]), grown(4, 1, 1.0, 0.6, Dab::Own), &|t| if t < 0.4 { h.w } else { f.w });
    });
    // (it is dark in it, and there are teeth that did not belong to her)
    s.to([0.0, -0.75, 0.55]).hub(k, [0.0; 3], [0.0, 0.0, 1.0], 1.35, 0.3, 8, Dab::Black, Dab::Black);
    mask(k, &s, [2.35, 3.05, 1.25], BROW, face, [255; 3]);
    let j = At { w: W::one(fi), ..s };
    mask(k, &j, [2.35, 3.05, 1.25], JAW, face, [255; 3]);
    // (a strip of rubber at either corner, so that it does not come off altogether when somebody shouts)
    for m in [-1.0f32, 1.0] {
        let v = [s.p([1.62 * m, -0.9, -0.15]), s.p([1.78 * m, -1.5, -0.05]), s.p([1.50 * m, -2.0, -0.10])].map(|q| (q, 0.24 * u));
        grow(k, &v, &|_| s.d([m, 0.0, 0.0]), grown(4, 1, 0.35, 0.7, Dab::Rubber), &|t| blend(s.w, j.w, t));
    }
    for (at, up) in [(&s, -1.0f32), (&j, 1.0)] {
        for i in 0..5 { let x = 0.30 * (i as f32 - 2.0); thorn(k, at.p([x, -1.43 - 0.10 * up, -1.05 + 0.5 * x * x]), at.p([x, -1.43 + 0.26 * up, -1.05 + 0.5 * x * x]), 0.14 * u, Dab::Bone, at.w) }
    }
}

fn leg(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    let right = k.made() > 0.0;
    let (a, b) = ((hi.o.y - kn.o.y) / u, (kn.o.y - an.o.y) / u);
    if shell::open(&k.l) { leg_bones(k, Works::Scrap) }
    let front = |_: Vec3| Vec3::NEG_Z;
    let part = Part::Leg(k.side() as i8);
    k.hub(hi.o, Vec3::X, 0.80 * u, 1.4 * u, 8, Dab::Rubber, Dab::Black, hi.w);
    grow(k, &[(hi.p([0.0; 3]), 0.72 * u), (hi.p([0.1, -0.5 * a, 0.1]), 0.50 * u), (hi.p([0.0, 0.2 - a, 0.0]), 0.74 * u)], &front, grown(6, 2, 1.0, 0.5, Dab::JointDark), &|_| hi.w);
    grow(k, &[(kn.o, 0.70 * u), (kn.p([0.0, -0.45 * b, 0.35]), 0.44 * u), (an.o, 0.56 * u)], &front, grown(6, 2, 1.0, 0.5, Dab::JointDark), &|_| kn.w);
    // (whoever had the one had it to the knee, and whoever had the other from there down)
    if right { case(k, part, [1.7, 10.8], cut(0.50, [0.6, 0.35], [0.5, 0.30]), &same, hi.w, [Dab::Shell, Dab::Black]) } else { case(k, part, [15.0, 23.4], cut(0.50, [0.5, 0.35], [0.6, 0.25]), &same, kn.w, [Dab::Shell, Dab::Black]) }
    let q = Kit::cast(k.s.leg(k.side(), if right { 9.8 } else { 15.6 }), 0.50, 0.0);
    k.band(&q, 0.10 * u, 0.7 * u, Dab::Trim, if right { hi.w } else { kn.w });
    ram(k, kn.p([0.0, -0.8, 1.1]), an.p([0.0, 0.4, 0.8]), 0.26 * u, Dab::JointDark, kn.w, kn.w);
    drum(k, kn.o, 0.80 * u, 1.9 * u, kn.w);
    // ---- what it kneels on
    let (x, y, ..) = sheet(k.seat);
    if kept(k, 1) {
        let s = At { q: looking(Vec3::new(0.12 * k.side(), 0.10, -1.0), 7.0 * k.side()), m: 1.0, ..kn.to([0.0, 0.1, -1.0]) };
        mask(k, &s, [1.75, 2.35, 0.95], WHOLE, Of::Sheet([x as f32, y as f32, 13.0, 16.0]), [255; 3]);
    }
    // ---- it goes on its hands. That is why nobody ever hears it
    let toe = ft.on(k.leg().bones[3]);
    let from = k.b.v.len();
    let skin = |k: &mut Kit, f: &dyn Fn(&mut Kit, Dab)| if right { square(k, 0, |k| f(k, Dab::Own)) } else { f(k, Dab::Own) };
    skin(k, &|k, d| {
        ft.hull(k, [0.0, 1.0, -0.2], &[[1.0, 0.55, 0.6, 0.0, 0.3], [0.4, 0.95, 1.25, 0.0, 0.1], [-0.3, 1.15, 1.7, 0.0, -0.1], [-0.95, 1.05, 1.5, 0.0, -0.1]], 0.46, d);
        for i in 0..4 {
            let n = i as f32 - 1.5;
            let long = [1.0f32, 1.14, 1.06, 0.86][i];
            let q = |x: f32, y: f32, z: f32, r: f32| (ft.p([x, y, z * long]), r * u);
            grow(k, &[q(0.50 * n, 1.0, -1.0, 0.40), q(0.62 * n, 1.55, -2.5, 0.34), q(0.80 * n, 1.75, -3.3, 0.38), q(0.98 * n, 1.05, -4.7, 0.27), q(1.08 * n, 0.24, -5.7, 0.24)], &|_| Vec3::Y, grown(5, 1, 1.0, 0.55, d), &|t| if t < 0.62 { ft.w } else { toe.w });
        }
        let q = |x: f32, y: f32, z: f32, r: f32| (ft.p([x, y, z]), r * u);
        grow(k, &[q(-0.7, 0.9, 0.2, 0.42), q(-1.9, 1.05, -0.7, 0.34), q(-2.5, 0.75, -1.7, 0.32), q(-2.7, 0.24, -2.6, 0.24)], &|_| Vec3::Y, grown(5, 1, 1.0, 0.55, d), &|_| ft.w);
        for i in 0..4 {
            let n = i as f32 - 1.5;
            let z = -5.7 * [1.0f32, 1.14, 1.06, 0.86][i];
            grow(k, &[(toe.p([1.08 * n, 0.40, z + 0.45]), 0.20 * u), (toe.p([1.12 * n, 0.16, z - 0.42]), 0.10 * u)], &|_| Vec3::Y, grown(4, 1, 0.6, 0.8, d), &|_| toe.w);
            let v = k.b.v.len() - 16;
            stained(k, v, [150, 60, 58]);
        }
    });
    if right { stained(k, from, [255, 244, 236]) }
    k.hub(an.o, Vec3::Y, 0.50 * u, 1.0 * u, 8, Dab::Joint, Dab::JointDark, ft.w);
}

/// What was said last, by those whose voices it has. It knows the rest of them by heart.
const SAID: [[&str; 2]; 9] = [["WAIT", ""], ["NOT", "YET"], ["TELL", "HER"], ["I AM", "HERE"], ["MY", "NAME"], ["LET", "ME"], ["IT IS", "COLD"], ["WHO", "IS IT"], ["NO", ""]];

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let body = |part: Part, p: Pt| -> Ink {
        let i = Ink::new(t.shell, Stuff::Porcelain);
        match part {
            // (it came off people who were looked at from near by. It has been dropped since)
            Part::Arm(_) | Part::Leg(_) => {
                let (x, y) = (p.g as f32, p.y as f32);
                if cracked(seed, x / 15.0, y / 12.0, 1.0 / 13.0) && tile_value(seed, x / 11.0, y / 9.0, 64) > 0.46 { return Ink::new(Rgb::hex(0x2E2522), Stuff::Enamel) }
                let much = (tile_value(seed ^ 0xD1, x / 8.0, y / 13.0, 64) - 0.42) * 0.9 + if p.e() < 1 { 0.18 } else { 0.0 };
                Ink { c: t.shell.mix(Rgb::hex(0x43352A), much.clamp(0.0, 0.55)), ..i }
            }
            _ => i,
        }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        let (n, i, j) = ((y / 13 * 5 + x / 17) as usize, x % 17, y % 13);
        let said = SAID.get(n).filter(|_| x < 85)?;
        // a gummed label, and somebody's good handwriting
        if i == 0 || i == 16 || j == 0 || j == 12 { return Some(ink(0x7A3A34, Stuff::Cloth)) }
        let paper = ink(0xD8CCB0, Stuff::Cloth);
        let two = !said[1].is_empty();
        let on = |s: &str, top: i32| shell::written(s, i - (17 - shell::long(s)) / 2, j - top);
        Some(if on(said[0], if two { 1 } else { 4 }) || two && on(said[1], 7) { ink(0x2A2024, Stuff::Cloth) } else { paper })
    };
    let hair = Rgb::hex(0x6E3422);
    let cloth = |n: usize, x: i32, y: i32| Some(match (seat, n) {
        (Seat::Head, 0) => ink(0xD8C8BA, Stuff::Porcelain),
        // striped, and it has been out in the rain
        (Seat::Torso, 0) => { let c = Rgb::hex(if x % 4 < 2 { 0x9A6E6C } else { 0xAFA392 }); Ink::new(if patch(seed, x, y, 5.0, 0.44) { c.mix(Rgb::hex(0x43352A), 0.42) } else { c }, Stuff::Cloth) },
        (Seat::Torso, 1) => ink(if patch(seed, x, y, 5.0, 0.40) { 0x5E4644 } else { 0x82585A }, Stuff::Cloth),
        (Seat::Torso, 2) => ink(0x6A4426, Stuff::Plastic).lit(if y % 2 == 0 { -1.1 } else { 0.4 }),
        (Seat::Torso, 3) => ink(0x927238, Stuff::Metal).lit(1.0 - y as f32 * 0.14),
        (Seat::ArmL | Seat::ArmR, _) => ink(0x4A464A, Stuff::Rubber),
        (Seat::LegL | Seat::LegR, 0) => ink(0x5A4640, Stuff::Rubber),
        _ => ink(0xB08A44, Stuff::Metal),
    });
    let own = match seat { Seat::Head | Seat::Torso => (0x6E3422, Stuff::Cloth), Seat::ArmL | Seat::ArmR => (0xB89040, Stuff::Metal), _ => (0xD0BCAC, Stuff::Porcelain) };
    coat(c, q, seat, Stuff::Porcelain, own, &body, &pics, &cloth);
    if matches!(seat, Seat::Head | Seat::Torso) {
        // hair, combed
        let (x0, y0) = bank(seat);
        for (i, j) in (0..16).flat_map(|j| (0..16).map(move |i| (i, j))) {
            let (x, y) = ((x0 + 56) * FINE + i, (y0 + 8) * FINE + j);
            c.put(x, y, q.weather(Ink::new(hair, Stuff::Cloth).lit(if i % 3 == 0 { -1.8 } else if i % 3 == 1 { 0.6 } else { 0.0 }), 0.0, 0.3, x, y));
        }
    }
    // ---- and the faces
    let made = if q.l.seat.arm() == seat.arm() && q.l.seat.leg() == seat.leg() { q.l.seat } else { seat };
    let (x, y, ..) = sheet(seat);
    match seat {
        Seat::Head => for (at, n) in HOOKS.into_iter().zip(KEPT) { hung(c, q, n, at) },
        Seat::ArmL | Seat::ArmR => hung(c, q, if made == Seat::ArmL { 9 } else { 8 }, [x, y, 13, 10]),
        Seat::LegL | Seat::LegR => hung(c, q, if made == Seat::LegL { 11 } else { 12 }, [x, y, 13, 16]),
        Seat::Torso => {}
    }
}

/// It puts on whoever suits. The parlourmaid is for when there is nothing the matter; there is somebody for being pleased, and an old man for laughing; one who was painted
/// sad; a doorkeeper; two halves, for when it hurts. In front of the holes it holds quite still, and looks out. And when it is frightened it is quicker than its hand is,
/// and one sees what they are all worn by.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = Canvas::new(FACE, FACE);
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let lid = (l.lid[0] + l.lid[1]) * 0.5;
    let n = |x: f32, y: f32, k: u64| tile_value(m.seed ^ k, x, y, 64);
    // (eyes may be wide for two reasons, and the brows say which. For the one it has a gardener, who looked at everything. For the other it has nobody)
    let woe = s < -0.2 || l.smile < -0.08;
    let who = if !l.on { Some(0) } else if l.fear > 0.30 && woe { None } else if l.pain > 0.2 { Some(5) } else if s > 0.35 { Some(4) } else if l.smile < -0.35 { Some(3) } else if l.smile > 0.88 { Some(2) } else if l.smile > 0.34 { Some(1) } else if lid > 1.08 { Some(7) } else if (0.2..0.90).contains(&lid) { Some(6) } else { Some(0) };
    let wide = 3.1 + 4.0 * (lid - 1.02).clamp(0.0, 0.2);
    let glow = m.tints().glow;
    let still = 0.88 + 0.12 * l.power;
    // ---- the eyes. Black all through, and in each a ring, as pale as paper
    let eye = |i: usize, dx: f32, dy: f32, r: f32| -> Option<(Rgb, f32)> {
        let e = (dx - l.gaze[0] * 3.4).hypot(dy + l.gaze[1] * 2.6);
        if l.gone(m) == i as i32 { return None }
        if e < r * 0.58 { Some((Rgb::hex(0x040304), 0.0)) } else if e < r { Some((glow.scale(0.80 + 0.20 * (e / r)), 1.0)) } else if e < r + 0.9 { Some((Rgb::hex(0x4A2422), 0.0)) } else { None }
    };
    // ---- and what is behind a mouth that is not its own: small teeth, a great many of them, and grey
    let teeth = |x: i32, v: f32, tall: f32| -> Rgb { if v.abs() > tall - 2.1 && (x + 1).rem_euclid(3) != 0 { Rgb::hex(if v < 0.0 { 0xB8AE9E } else { 0x9A9082 }) } else if v.abs() > tall - 2.1 { Rgb::hex(0x1A1012) } else { Rgb::hex(0x0C0608) } };
    for (px, py) in (0..FACE).flat_map(|y| (0..FACE).map(move |x| (x, y))) {
        let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
        let (x, y) = (1.0 - fx / 26.0, 1.0 - fy / 26.0);
        let i = (x < 0.0) as usize;
        let Some(w) = who else {
            // nobody. It is wet, and grooved like the roof of a mouth, and there is a small hole in it that opens and shuts
            let shake = (l.clock * 27.0 + i as f32).sin() * 0.9;
            let (dx, dy) = (fx - if i == 0 { 15.1 } else { 36.9 } - shake, fy - 20.6);
            let groove = ((fy + 0.022 * (fx - 26.0).powi(2)) * 1.1).sin();
            let col = Rgb::hex(0x1E1418).lerp(Rgb::hex(0x4A3036), (0.30 + 0.35 * groove + 0.4 * (n(fx / 5.0, fy / 6.0, 0x3E) - 0.5)).clamp(0.0, 1.0)).scale(1.15 - 0.8 * (fx / 26.0 - 1.0).powi(2));
            let mouth = (fx - 26.0 - shake).hypot((fy - 38.0) * 0.8);
            let wide = 3.4 + 2.6 * l.open + 0.8 * (l.clock * 9.0).sin();
            if (dx / 8.0).hypot(dy / 7.0) < 1.0 {
                match eye(i, dx, dy, 5.0) { Some((col, k)) if k > 0.0 => light(&mut c, px, py, col, Rgb::hex(0x2A2424), l.power), Some((col, _)) => c.set(px, py, col), None => c.set(px, py, Rgb::hex(0x080506)) }
            } else if mouth < wide { c.set(px, py, if mouth > wide - 1.6 && (px + py) % 3 != 0 { Rgb::hex(0xB8AE9E) } else { Rgb::hex(0x080304) }) } else if mouth < wide + 1.4 { c.set(px, py, Rgb::hex(0x7A3A40)) } else { c.set(px, py, col) }
            continue;
        };
        let q = &WHO[w];
        // (the lower part of it hangs down when somebody speaks through it, and what was cut wider opens all along)
        let a = x.abs();
        let half = 0.24 + 0.16 * q.smile.max(0.0);
        let line = if a < half || q.mark != Mark::Slit { -0.46 + q.smile * 0.16 * (((a / half).min(1.0)).powi(2) - 0.35) } else { -0.46 + q.smile * 0.104 + (a - half) * 0.62 };
        let reach = if q.mark == Mark::Slit { 0.80 } else { half * 1.25 };
        let drop = if a < reach { (0.26 * l.open + 0.05 * l.teeth + if q.mark == Mark::Slit { 0.13 * l.smile.max(0.0) } else { 0.0 }) * (1.0 - (a / reach).powi(4)) } else { 0.0 };
        if drop > 0.03 && y < line + drop * 0.35 && y > line - drop * 0.65 {
            let v = (line - drop * 0.15 - y) * 26.0;
            c.set(px, py, teeth(px, v, drop * 13.0).scale(still));
            continue;
        }
        let y = if a < reach * 1.1 { if y <= line - drop * 0.65 { y + drop * 0.65 } else if y >= line { (y - drop * 0.35).max(line) } else { y } } else { y };
        match somebody(q, x, y, m.seed + w as u64, 2.0 / FACE as f32) {
            Spot::Eye(i) => {
                let (rx, ry) = (q.eye[0] * 26.0, q.eye[1] * 26.0);
                let (dx, dy) = (fx - if i == 0 { 15.1 } else { 36.9 }, fy - 20.8);
                match slit(&l, i, dx / rx.max(1.0) * 0.96, dy / ry.max(1.0) * 0.96, 2.0) {
                    Some(_) if l.on => match eye(i, dx, dy, wide) { Some((col, k)) if k > 0.0 => light(&mut c, px, py, col, Rgb::hex(0x2A2424), l.power), Some((col, _)) => c.set(px, py, col), None => c.set(px, py, Rgb::hex(0x080506)) },
                    // (a lid, that is as black as the rest of it)
                    None if l.on && l.lid[i] < 0.8 => c.set(px, py, if (dy - 0.6).abs() < 0.6 { Rgb::hex(0x3A2A2C) } else { Rgb::hex(0x171012) }),
                    _ => c.set(px, py, Rgb::hex(0x080506)),
                }
            }
            Spot::Skin(col, _, up) => {
                let form = 1.08 - 0.34 * x * x - 0.10 * (y - 0.2).powi(2) - 0.05 * (n(fx / 4.0, fy / 4.0, 0x3F) - 0.5);
                c.set(px, py, col.shift(0.028 * up, 1.0, 0.0).scale(form.clamp(0.4, 1.08) * if l.on { still } else { 0.80 }));
            }
        }
    }
    // when they weep it is something of its own that runs out, and it is black
    if l.tears > 0.05 && l.on {
        for (i, x) in [13i32, 17, 35, 39].into_iter().enumerate() { visage::run_down(&mut c, m, x, 23, 5 + (l.tears * 14.0 * (0.5 + 0.5 * (l.clock * 0.3 + i as f32 * 0.4).fract())) as i32, Rgb::hex(0x140C0E), 80 + i as i64) }
    }
    visage::wear(&mut c, m, st, true);
    c
}
