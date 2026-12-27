//! What each fembot has that no other has: what is painted on her, and what has been fitted to her for the work she does. The
//! order is that of the catalogue (`fem::MODELS`).
//!
//! A `coat` says what the shell is at one point of the picture; `bits` puts on whatever stands off it; a `sheet` is a picture
//! of her own that is laid on some of those. Where somebody has something on, whatever would come through it is left off.

use super::book::Badge;
use super::fem::*;
use super::fem_look::temper;
use super::fem_wig as wigs;
use super::kit::{self, *};
use super::shell::{self, badge, written, Coat, Ink, Stuff};
use super::wig;
use super::Seat;
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::skeleton::B;
use crate::color::Rgb;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------- a brush, and somewhere to put it

fn hx(c: u32) -> Ink {
    Ink::new(Rgb::hex(c), Stuff::Enamel)
}
fn of(c: Rgb) -> Ink {
    Ink::new(c, Stuff::Enamel)
}
/// The light on something that has been sprayed and waxed: a streak down whatever faces her right, and a thinner one beside it.
fn sheen(a: &At, i: Ink, k: f32) -> Ink {
    let (x, y) = (a.x, a.y);
    let on = match a.part {
        Part::Torso if y < 9.4 => (x + 4.4 - y * 0.12).abs() < 0.5 && (1.4..6.0).contains(&y) || (x + 3.2).abs() < 0.27 && (1.8..4.2).contains(&y),
        Part::Torso => (x + 4.4).abs() < 0.5 && (13.4..17.0).contains(&y) || (x + 3.4).abs() < 0.27 && (13.8..15.6).contains(&y),
        Part::Arm(_) => (x + 1.2).abs() < 0.3 && ((0.8..2.6).contains(&y) || (4.2..8.0).contains(&y) || (11.2..16.2).contains(&y)),
        Part::Leg(_) => (x + 1.8).abs() < 0.5 && ((2.4..9.6).contains(&y) || (14.6..20.4).contains(&y)) || (x + 0.9).abs() < 0.27 && ((3.2..6.8).contains(&y) || (15.2..17.6).contains(&y)),
        _ => false,
    };
    if on { i.lit(1.5 * k) } else { i }
}
/// A line of writing on the shell, `x` and `y` texels from the upper left of it. Each square of a letter is one point.
fn says(s: &str, x: f32, y: f32) -> bool {
    x >= 0.0 && y >= 0.0 && written(s, (x * 2.0) as i32, (y * 2.0) as i32)
}
/// Which texel of the torso's picture a corner of its cross-section is at (`fem::groove`), from the middle of the front.
fn texel(c: f32) -> f32 {
    const T: [f32; 7] = [0.0, 6.5, 7.5, 11.0, 14.5, 15.5, 22.0];
    let c = c.abs().min(6.0);
    let i = (c as usize).min(5);
    T[i] + (T[i + 1] - T[i]) * (c - i as f32)
}
/// How far down a line goes at so many texels from the middle of the front: so that what is painted ends under what is laid on
/// over the edge of it, and there are no steps to be seen.
fn under(line: &[(f32, f32)], x: f32) -> f32 {
    for w in line.windows(2) {
        let (a, b) = (texel(w[0].0), texel(w[1].0));
        if (a.min(b)..=a.max(b)).contains(&x) && (a - b).abs() > 1e-3 {
            return w[0].1 + (w[1].1 - w[0].1) * (x - a) / (b - a);
        }
    }
    let far = |p: &(f32, f32)| (texel(p.0) - x).abs();
    line.iter().min_by(|a, b| far(a).total_cmp(&far(b))).map_or(0.0, |p| p.1)
}
/// The same the other way about: how far from the middle of the front a line is at a row, in texels.
fn beyond(line: &[(f32, f32)], y: f32) -> f32 {
    let i = line.windows(2).position(|w| y <= w[1].1).unwrap_or(line.len().saturating_sub(2));
    let (a, b) = (line[i], line[i + 1]);
    texel(a.0 + (b.0 - a.0) * ((y - a.1) / (b.1 - a.1).max(1e-3)).clamp(0.0, 1.0))
}
/// Piping, or a ribbon, along a line on both sides of her body, standing a little off it.
fn piping(k: &mut Kit, line: &[(f32, f32)], wide: f32, d: Dab, out: f32) {
    let o = out * k.k;
    let u = k.k;
    grooves(k, Part::Torso, line, wide * u, d, &|q, r| { let q = cut(q, r); crate::body::shape::Sec { hw: q.hw + o, hf: q.hf + o, hb: q.hb + o, ..q } });
}
/// A place on her trunk, said as the lines are (`fem::groove`): where it is, and which way it looks.
fn skin(k: &Kit, c: f32, r: f32) -> (Vec3, Vec3) {
    let at = |c: f32, r: f32| { let v = cut(k.s.torso(r), r).ring(0.0); let i = (c + 1.0).rem_euclid(12.0); v[(i as usize) % 12].lerp(v[(i as usize + 1) % 12], i.fract()) };
    let p = at(c, r);
    let n = (at(c + 0.05, r) - at(c - 0.05, r)).cross(at(c, r + 0.1) - at(c, r - 0.1)).normalize_or(Vec3::NEG_Z);
    (p, if n.dot(Vec3::new(p.x, 0.0, p.z)) < 0.0 { -n } else { n })
}
/// A skirt, or some of one: rubber, cast over her hips from one corner of them to another and let hang so far below them. Her
/// legs push it before them.
#[allow(clippy::too_many_arguments)]
fn skirt(k: &mut Kit, (c0, c1): (f32, f32), from: f32, drop: f32, flare: f32, out: f32, [face, lining]: [Dab; 2], hem: Option<Dab>) {
    let u = k.k;
    let cols = (((c1 - c0) / 0.62).ceil() as usize).max(3);
    const HIP: f32 = 17.6;
    let (n0, n1) = (4usize, 5usize);
    let rows = n0 + n1;
    // (it is stiff enough to have a hem that stands)
    let at = |k: &Kit, i: usize, j: usize, t: f32| -> (Vec3, W) {
        let c = c0 + (c1 - c0) * j as f32 / cols as f32;
        if i <= n0 {
            let r = from + (HIP - from) * i as f32 / n0 as f32;
            let (p, n) = skin(k, c, r);
            let n = Vec3::new(n.x, 0.0, n.z).normalize_or(n);
            (p + n * (out + t) * u, k.w_torso(p))
        } else {
            let (p, n) = skin(k, c, HIP);
            let n = Vec3::new(n.x, 0.0, n.z).normalize_or(n);
            let g = (i - n0) as f32 / n1 as f32;
            let p = p + n * (out + t + flare * drop * g) * u - Vec3::Y * drop * g * u;
            let r = (0.5 + p.x / (3.6 * u)).clamp(0.0, 1.0);
            let s = 0.74 * g;
            (p, W::four([(B::Pelvis, 1.0 - s), (B::ThighR, s * r), (B::ThighL, s * (1.0 - r)), (B::Pelvis, 0.0)]))
        }
    };
    let (uf, ul) = (k.dab(face), k.dab(lining));
    let mut v: Vec<([V; 4], Vec3)> = vec![];
    for i in 0..rows {
        for j in 0..cols {
            for (t, uv, s) in [(0.0f32, uf, 1.0f32), (-0.16, ul, -1.0)] {
                let m = |i: usize, j: usize| { let (p, w) = at(k, i, j, t); V { p, uv: uv + Vec2::new((j % 4) as f32 * 1.6 + 0.4, (i as f32 * 0.72) % 6.0), w, c: WHITE } };
                let q = [m(i, j), m(i + 1, j), m(i + 1, j + 1), m(i, j + 1)];
                let o = (q[0].p + q[2].p) * 0.5;
                v.push((q, Vec3::new(o.x, 0.0, o.z) * s));
            }
        }
    }
    let edge = |a: (usize, usize), b: (usize, usize), o: Vec3, v: &mut Vec<([V; 4], Vec3)>, k: &Kit| {
        let m = |(i, j): (usize, usize), t: f32| { let (p, w) = at(k, i, j, t); V { p, uv: uf + Vec2::new(1.0, 1.0), w, c: [214, 214, 214, 255] } };
        v.push(([m(a, 0.0), m(b, 0.0), m(b, -0.16), m(a, -0.16)], o));
    };
    for j in 0..cols { edge((rows, j), (rows, j + 1), Vec3::NEG_Y, &mut v, k) }
    for i in 0..rows {
        edge((i, 0), (i + 1, 0), at(k, i, 0, 0.0).0 - at(k, i, 1, 0.0).0, &mut v, k);
        edge((i, cols), (i + 1, cols), at(k, i, cols, 0.0).0 - at(k, i, cols - 1, 0.0).0, &mut v, k);
    }
    if let Some(d) = hem {
        let uv = k.dab(d);
        for j in 0..cols {
            let m = |j: usize, up: f32| { let ((p, w), (q, _)) = (at(k, rows, j, 0.04), at(k, rows - 1, j, 0.04)); V { p: p.lerp(q, up), uv: uv + Vec2::new((j % 4) as f32 * 1.6 + 0.4, up * 3.0), w, c: WHITE } };
            let q = [m(j, 0.52), m(j, 0.02), m(j + 1, 0.02), m(j + 1, 0.52)];
            let o = q[0].p;
            v.push((q, Vec3::new(o.x, 0.0, o.z)));
        }
    }
    for (f, o) in v {
        if (f[2].p - f[0].p).cross(f[3].p - f[1].p).dot(o) >= 0.0 { k.b.quad(f[0], f[1], f[2], f[3]) } else { k.b.quad(f[3], f[2], f[1], f[0]) }
    }
}
/// A petal, or a leaf: from its root, which way it goes and which way its upper side looks, how long and how wide, and how far
/// it is folded along the middle. `uv`: what it is coloured from.
#[allow(clippy::too_many_arguments)]
fn petal(k: &mut Kit, root: Vec3, dir: Vec3, up: Vec3, long: f32, wide: f32, fold: f32, uv: Vec2, [dark, light]: [u8; 2], w: W) {
    let d = dir.normalize_or(Vec3::Y);
    let n = (up - d * up.dot(d)).normalize_or(Vec3::Z);
    let x = d.cross(n).normalize_or(Vec3::X);
    let mid = root + d * long * 0.52 - n * fold * wide;
    let (l, r) = (root + d * long * 0.55 - x * wide * 0.5, root + d * long * 0.55 + x * wide * 0.5);
    let (tip, a, b) = (root + d * long + n * fold * wide * 0.5, root - x * wide * 0.16, root + x * wide * 0.16);
    let c = |v: u8| [v, v, v, 255];
    let m = |p: Vec3, s: f32, t: f32, g: u8| V { p, uv: uv + Vec2::new(3.0 + s * 2.4, 0.4 + t * 5.6), w, c: c(g) };
    let half = ((dark as u16 + light as u16) / 2) as u8;
    for q in [
        [m(a, -0.3, 0.0, dark), m(l, -1.0, 0.55, half), m(mid, 0.0, 0.52, dark), m(root, 0.0, 0.0, dark)], [m(root, 0.0, 0.0, dark), m(mid, 0.0, 0.52, dark), m(r, 1.0, 0.55, half), m(b, 0.3, 0.0, dark)],
        [m(l, -1.0, 0.55, half), m(tip, 0.0, 1.0, light), m(tip, 0.0, 1.0, light), m(mid, 0.0, 0.52, half)], [m(mid, 0.0, 0.52, half), m(tip, 0.0, 1.0, light), m(tip, 0.0, 1.0, light), m(r, 1.0, 0.55, half)],
    ] {
        if (q[2].p - q[0].p).cross(q[3].p - q[1].p).dot(n) >= 0.0 { k.b.quad(q[0], q[1], q[2], q[3]) } else { k.b.quad(q[3], q[2], q[1], q[0]) }
    }
}
/// Where the hair's own colour is, for whatever is made of it that is not a lock: so far down it.
fn dyed(down: f32) -> Vec2 {
    let (x, y) = crate::body::paint::Layer::Bottom.at();
    let h = crate::body::paint::HAIR;
    Vec2::new((x + h.0) as f32 + 4.0, (y + h.1) as f32 + 0.6 + down)
}
/// Noise in squares, 0..1: whatever has got on her, and has an edge.
fn blots(q: &Coat, a: &At, w: f32, h: f32, k: u64) -> f32 {
    let (x, y) = (a.x + 40.0, a.y);
    tile_value(q.seed ^ k, x / w, y / h, 64) * 0.86 + hash01(q.seed ^ k, &[(x * 2.0) as i64, (y * 2.0) as i64]) * 0.14
}

/// At a grade of 1 and 2 she has lost some of it: the same things, every time she is looked at.
fn kept(k: &Kit, n: i64) -> bool {
    hash01(k.l.seed as u64 ^ 0x4E97, &[n]) < match k.l.grade { 0 | 1 => 0.34, 2 => 0.72, _ => 1.0 }
}
/// On the front of her, so far to her right, at a row, and so far off it; and on the back.
fn front(k: &Kit, x: f32, r: f32, z: f32) -> Vec3 {
    let q = k.s.torso(r);
    Vec3::new(x * k.k, q.y, -q.hf - z * k.k)
}
fn rear(k: &Kit, x: f32, r: f32, z: f32) -> Vec3 {
    let q = k.s.torso(r);
    Vec3::new(x * k.k, q.y, q.hb + z * k.k)
}
/// A place on the front of her to screw something to: its middle, and the way it lies there.
fn seat(k: &Kit, x: f32, r0: f32, r1: f32) -> (Vec3, Quat) {
    let (a, b) = (front(k, x, r0, 0.0), front(k, x, r1, 0.0));
    let up = (a - b).normalize_or(Vec3::Y);
    ((a + b) * 0.5, facing(up, Vec3::NEG_Z))
}
/// The outer side of a limb at a row: where that is, `fore` texels nearer the front than the middle of it.
fn beside(k: &Kit, r: f32, fore: f32, out: f32) -> Vec3 {
    let side = k.side();
    let q = if k.seat.leg() { leg_cut(k.s.leg(side, r), r) } else { arm_cut(k.s.arm(side, r), r) };
    Vec3::new(q.cx + side * (q.hw + out * k.k), q.y, (q.hb - q.hf) * 0.5 - fore * k.k)
}
/// Which way one reads on the outside of a limb, or of anything else that is on that side of her.
fn reads(side: f32) -> Vec3 {
    Vec3::new(0.0, 0.0, -side)
}
/// A piece of the part's own sheet, `r` its corner and its size there in texels, laid on four places: upper left, upper right,
/// lower right, lower left, as whoever looks at it from `out` sees them.
fn picture(k: &mut Kit, p: [Vec3; 4], r: [f32; 4], out: Vec3, w: W) {
    let (x, y, ..) = kit::sheet(k.seat);
    let (x, y) = (x as f32 + r[0] + 0.02, y as f32 + r[1] + 0.02);
    let (wide, high) = (r[2] - 0.04, r[3] - 0.04);
    k.flat(p, [Vec2::new(x, y), Vec2::new(x + wide, y), Vec2::new(x + wide, y + high), Vec2::new(x, y + high)], out, w, WHITE);
}
/// The same on something flat: its middle, which way one reads along it, and its size.
fn card(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, (wide, high): (f32, f32), r: [f32; 4], w: W) {
    let (x, y) = (right.normalize_or(Vec3::X) * wide * 0.5, up.normalize_or(Vec3::Y) * high * 0.5);
    picture(k, [c - x + y, c + x + y, c + x - y, c - x - y], r, x.cross(y), w);
}
/// A rod along some places.
fn rail(k: &mut Kit, p: &[Vec3], r: f32, d: Dab, w: W, closed: bool) {
    let n = p.len();
    for i in 0..if closed { n } else { n - 1 } {
        k.rod(p[i], p[(i + 1) % n], r, d, w);
    }
}
/// Something cut from a sheet that hangs: along places down the middle of it, each with how wide it is there, half; which way
/// its face looks, how thick it is, and what carries it at each of them.
fn flap(k: &mut Kit, p: &[(Vec3, f32)], out: Vec3, thick: f32, [face, back]: [Dab; 2], w: &dyn Fn(usize) -> W) {
    let (uf, ub) = (k.dab(face), k.dab(back));
    let n = p.len();
    let side = |i: usize| { let d = (p[(i + 1).min(n - 1)].0 - p[i.max(1) - 1].0).normalize_or(Vec3::NEG_Y); d.cross(out).normalize_or(Vec3::X) };
    let nrm = |i: usize| { let d = (p[(i + 1).min(n - 1)].0 - p[i.max(1) - 1].0).normalize_or(Vec3::NEG_Y); (out - d * out.dot(d)).normalize_or(out) };
    let at = |i: usize, s: f32, z: f32| p[i].0 + side(i) * s * p[i].1 + nrm(i) * z * thick * 0.5;
    let mk = |i: usize, s: f32, z: f32, uv: Vec2| V { p: at(i, s, z), uv: uv + Vec2::new(3.4 + s * 3.0, (i as f32 * 1.7) % 6.5), w: w(i), c: WHITE };
    let mut v = vec![];
    for i in 0..n - 1 {
        for (z, uv) in [(1.0f32, uf), (-1.0, ub)] {
            v.push(([mk(i, -1.0, z, uv), mk(i + 1, -1.0, z, uv), mk(i + 1, 1.0, z, uv), mk(i, 1.0, z, uv)], nrm(i) * z));
        }
        for s in [-1.0f32, 1.0] {
            v.push(([mk(i, s, -1.0, uf), mk(i + 1, s, -1.0, uf), mk(i + 1, s, 1.0, uf), mk(i, s, 1.0, uf)], side(i) * s));
        }
    }
    v.push(([mk(n - 1, -1.0, 1.0, uf), mk(n - 1, 1.0, 1.0, uf), mk(n - 1, 1.0, -1.0, uf), mk(n - 1, -1.0, -1.0, uf)], (p[n - 1].0 - p[n - 2].0).normalize_or(Vec3::NEG_Y)));
    v.push(([mk(0, -1.0, 1.0, uf), mk(0, 1.0, 1.0, uf), mk(0, 1.0, -1.0, uf), mk(0, -1.0, -1.0, uf)], (p[0].0 - p[1].0).normalize_or(Vec3::Y)));
    for (f, o) in v {
        if (f[2].p - f[0].p).cross(f[3].p - f[1].p).dot(o) >= 0.0 { k.b.quad(f[0], f[1], f[2], f[3]) } else { k.b.quad(f[3], f[2], f[1], f[0]) }
    }
}
/// Part of a ring that goes round something: from one angle to another (0 in front, more toward their left), its lower edge
/// and its upper so far out and so high, and how thick. For collars, caps and visors.
#[allow(clippy::too_many_arguments)]
fn ruff(k: &mut Kit, c: Vec3, (a0, a1): (f32, f32), n: usize, low: [f32; 3], top: &dyn Fn(f32) -> [f32; 3], thick: f32, [out, inn]: [Dab; 2], w: W) {
    // (a place on either edge: how far out at the side, how far out in front, how high)
    let at = |[rx, rz, y]: [f32; 3], a: f32, t: f32| c + Vec3::new(-a.sin() * (rx + t), y, -a.cos() * (rz + t));
    let (uo, ui) = (k.dab(out), k.dab(inn));
    let mut v: Vec<([Vec3; 4], [Vec2; 4], Vec3)> = vec![];
    for i in 0..n {
        let (a, b) = (a0 + (a1 - a0) * i as f32 / n as f32, a0 + (a1 - a0) * (i + 1) as f32 / n as f32);
        let (ta, tb) = (top((a - a0) / (a1 - a0)), top((b - a0) / (a1 - a0)));
        let mid = (a + b) * 0.5;
        let o = Vec3::new(-mid.sin(), 0.15, -mid.cos());
        let uv = |u: Vec2, x: f32| [u + Vec2::new(x, 0.4), u + Vec2::new(x + 1.4, 0.4), u + Vec2::new(x + 1.4, 5.6), u + Vec2::new(x, 5.6)];
        let x = (i % 4) as f32 * 1.3;
        let (h, z) = (thick * 0.5, -thick * 0.5);
        v.push(([at(ta, a, h), at(tb, b, h), at(low, b, h), at(low, a, h)], uv(uo, x), o));
        v.push(([at(ta, a, z), at(tb, b, z), at(low, b, z), at(low, a, z)], uv(ui, x), -o));
        v.push(([at(ta, a, h), at(tb, b, h), at(tb, b, z), at(ta, a, z)], uv(uo, x), Vec3::Y));
        v.push(([at(low, a, h), at(low, b, h), at(low, b, z), at(low, a, z)], uv(uo, x), Vec3::NEG_Y));
    }
    for (a, t) in [(a0, top(0.0)), (a1, top(1.0))] {
        let o = Vec3::new(-a.cos(), 0.0, a.sin()) * (a - (a0 + a1) * 0.5).signum();
        v.push(([at(t, a, thick * 0.5), at(t, a, -thick * 0.5), at(low, a, -thick * 0.5), at(low, a, thick * 0.5)], [uo + Vec2::splat(1.0); 4], o));
    }
    for (p, uv, o) in v {
        k.flat(p, uv, o, w, WHITE);
    }
}
/// The middle of her neck, so far over the top of her shoulders.
fn throat(k: &Kit, y: f32) -> Vec3 {
    Vec3::new(0.0, k.s.shoulder + y * k.k, 0.35 * k.k)
}
/// Whatever was laid on since `from`, coloured from a dab in place of what it was coloured from.
fn recolour(k: &mut Kit, from: usize, d: Dab) {
    let uv = k.dab(d);
    for v in &mut k.b.v[from..] {
        v.uv = uv + Vec2::new((v.uv.x * 0.73).rem_euclid(6.4), (v.uv.y * 0.61).rem_euclid(6.4));
    }
}
const HEAD: W = W([(B::Head as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
const CHEST: W = W([(B::Chest as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
const PELVIS: W = W([(B::Pelvis as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);

// ---------------------------------------------------------------- 1: hostess of a casino

/// Gold laid into every line of it, and rays that go out from the lamp.
pub static VESPER_CUTS: Cuts = Cuts {
    ribs: &[
        &[(0.0, 0.5), (0.0, 1.7)], &[(0.0, 5.7), (0.0, 9.7)], &[(0.35, 2.0), (1.0, 0.9)], &[(0.52, 2.8), (2.4, 1.5)], &[(0.56, 3.6), (3.0, 4.4), (3.6, 4.6)], &[(0.50, 4.6), (2.0, 7.2), (3.0, 9.7)], &[(0.26, 5.4), (0.9, 9.7)],
        &[(6.0, 0.8), (6.0, 9.7)], &[(6.0, 2.6), (4.6, 1.2)], &[(6.0, 4.4), (4.4, 4.2), (3.6, 4.6)], &[(6.0, 6.4), (4.6, 9.7)],
    ],
    hips: &[&[(0.0, 12.4), (0.0, 14.8)], &[(0.4, 12.4), (0.72, 18.6)], &[(0.9, 12.4), (1.7, 18.0)], &[(1.7, 12.4), (3.0, 17.8)], &[(6.0, 12.4), (6.0, 19.4)], &[(5.3, 12.4), (4.6, 18.2)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-6.0, 5.9), (6.0, 5.9)], &[(-6.0, 6.4), (6.0, 6.4)]],
    leg: &[&[(0.0, 5.0), (0.0, 5.4)], &[(0.0, 10.7), (0.0, 11.3)], &[(-6.0, 17.2), (6.0, 17.2)], &[(-6.0, 17.7), (6.0, 17.7)], &[(3.0, 13.5), (3.0, 17.0)]],
    wide: 0.17, dab: Dab::Trim,
};
pub fn vesper_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let lacquer = of(q.t.second);
    let i = match a.part {
        // fluted, from the lamp outward
        Part::Torso if a.y < 9.8 && a.face != 2 => { let t = (a.x).atan2(a.y - 3.6) / PI * 14.0; if (t.floor() as i32).rem_euclid(2) == 0 { i.lit(0.45) } else { i.lit(-0.55) } }
        Part::Torso => { let t = a.x.abs() * 0.75 - (a.y - 12.0) * 0.18; if (t.floor() as i32).rem_euclid(2) == 0 { i.lit(0.35) } else { i.lit(-0.35) } }
        // gloves to over the elbow, and spats
        Part::Arm(_) if a.y > 6.2 => lacquer.lit(if a.y > 9.5 { 0.3 } else { 0.0 }),
        Part::Leg(_) if a.y > 17.4 => lacquer,
        _ => i,
    };
    sheen(a, i, 1.0)
}
/// Smoked glass, with a lamp behind it; and a card.
pub fn vesper_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    match seat {
        Seat::Torso if x < 28 && y < 40 => {
            let (dx, dy) = ((x as f32 - 13.5) / 14.0, (y as f32 - 21.0) / 20.0);
            let d = dx.hypot(dy);
            let slat = y % 5 == 0;
            let c = q.t.glow;
            let v = if d < 0.24 { Some(c.mix(Rgb::hex(0xFFE8B0), 0.55)) } else if d < 0.46 { Some(c) } else if d < 0.68 { Some(c.scale(0.62)) } else { None };
            Some(match v {
                Some(v) if !slat => Ink::new(v, Stuff::Lamp),
                _ => Ink::new(Rgb::hex(if (x - y).rem_euclid(26) < 3 { 0x5A4A48 } else { 0x2C2022 }).mix(c, (0.9 - d).max(0.0) * 0.4), Stuff::Glass),
            })
        }
        Seat::ArmL | Seat::ArmR if q.l.seat == Seat::ArmL && x < 15 && y < 20 => {
            let red = Rgb::hex(0xB82A34);
            let edge = x == 0 || y == 0 || x == 14 || y == 19;
            let pip = ((x - 7).abs() + (y - 10).abs() < 5) || ((x - 2).abs() + (y - 3).abs() < 2) || ((x - 12).abs() + (y - 16).abs() < 2);
            Some(if edge { hx(0xB8AE9C) } else if pip { of(red) } else { hx(0xF0EADC) })
        }
        _ => None,
    }
}
const SUITS: [[&[u8; 5]; 5]; 4] = [[b"..1..", b".111.", b"11111", b"1.1.1", b"..1.."], [b".1.1.", b"11111", b"11111", b".111.", b"..1.."], [b".111.", b".111.", b"11111", b"11111", b"..1.."], [b"..1..", b".111.", b"11111", b".111.", b"..1.."]];
pub fn vesper(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            if !k.clad.chest && kept(k, 1) {
                // a pane at the breastbone, six-sided, in a gold frame
                let p = [(-0.55f32, 1.75f32), (0.55, 1.75), (1.35, 2.7), (1.35, 4.5), (0.45, 5.9), (-0.45, 5.9), (-1.35, 4.5), (-1.35, 2.7)];
                let at = |k: &Kit, i: usize, z: f32| front(k, -p[i].0, p[i].1, z);
                let r = |x0: f32, y0: f32, x1: f32, y1: f32| [x0, y0, x1 - x0, y1 - y0];
                for (q, rect) in [([0, 1, 2, 7], r(3.0, 0.0, 11.0, 4.6)), ([7, 2, 3, 6], r(0.0, 4.6, 14.0, 13.3)), ([6, 3, 4, 5], r(2.0, 13.3, 12.0, 20.0))] {
                    let v = q.map(|i| at(k, i, 0.14));
                    picture(k, v, rect, Vec3::NEG_Z, CHEST);
                }
                let v: Vec<Vec3> = (0..8).map(|i| at(k, i, 0.12)).collect();
                rail(k, &v, 0.15 * u, Dab::Trim, CHEST, true);
            }
            let r = k.s.neck_r;
            for (y, w) in [(0.52f32, 1.10f32), (0.88, 1.05)] {
                let c = throat(k, y);
                k.collar(c, Vec3::Y, r * w, 0.17 * u, Dab::Trim, W::one(B::Neck));
            }
        }
        Seat::Head => {
            let hk = k.hk();
            if !k.clad.hat && k.l.grade >= 2 {
                let from = k.b.v.len();
                wig::strands(k.b, k.s, &[wigs::VESPER_GOLD], false, &k.cast, k.l.seed as u64, 1.0, &|_| [255; 3]);
                recolour(k, from, Dab::Trim);
            }
            if kept(k, 2) {
                // one earring, on the side where there is an ear to see
                let (a, b) = (k.head(7.0, 5.0, 0.6), k.head(7.2, 3.2, 0.6));
                k.rod(a, b, 0.11 * hk, Dab::Trim, HEAD);
                let c = k.head(7.2, 2.0, 0.6);
                k.hull(c, Quat::IDENTITY, &[[1.2 * hk, 0.10 * hk, 0.10 * hk, 0.0, 0.0], [0.1 * hk, 0.24 * hk, 0.62 * hk, 0.0, 0.0], [-1.9 * hk, 0.08 * hk, 0.10 * hk, 0.0, 0.0]], 0.3, Dab::Trim, &|_| HEAD);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [_, _, fo, ..] = B::arm(k.side());
            if k.l.seat == Seat::ArmL && k.clad.sleeve < 16 && kept(k, 3) {
                // there is always one more up her sleeve
                let (a, b) = (beside(k, 16.0, 0.0, 0.10), beside(k, 19.4, 0.0, 0.34));
                k.plate(beside(k, 16.3, 0.0, 0.02), Vec3::new(0.16, 0.30, 1.9) * u, Quat::IDENTITY, Dab::Black, W::one(fo));
                card(k, (a + b) * 0.5, reads(k.side()), a - b, (1.5 * u, (a - b).length()), [0.0, 0.0, 7.5, 10.0], W::one(fo));
            }
        }
        _ => {
            // four of them down the side of either leg, in the order they are worth
            if (k.clad.legs as f32) < 5.0 && !k.clad.skirt {
                let [th, ..] = B::leg(k.side());
                for (i, m) in SUITS.iter().enumerate() {
                    let c = beside(k, 6.2 + 1.2 * i as f32, 0.0, 0.03);
                    k.cutout(c, reads(k.side()), Vec3::Y, 0.18 * u, (5, 5), &|x, y| (m[y as usize][x as usize] == b'1').then_some(Dab::Trim), W::one(th));
                }
            }
        }
    }
}

// ---------------------------------------------------------------- 2: airline cabin crew

pub static HALCYON_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 5.4), (0.0, 9.7)], &[(3.0, 4.2), (3.0, 9.7)], &[(5.2, 2.6), (6.8, 2.6), (6.8, 7.0), (5.2, 7.0), (5.2, 2.6)], &[(6.0, 7.0), (6.0, 9.7)]],
    hips: &[&[(0.5, 12.4), (0.5, 13.4)], &[(0.5, 16.2), (0.5, 19.2)], &[(6.0, 12.4), (6.0, 13.4)], &[(6.0, 16.2), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.0), (6.0, 3.0)], &[(-0.8, 11.0), (0.8, 11.0), (0.8, 15.0), (-0.8, 15.0), (-0.8, 11.0)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.10, dab: Dab::Trim,
};
/// The edge of her jacket, from the neck down.
const LAPEL: &[(f32, f32)] = &[(1.0, 0.7), (0.66, 2.6), (0.0, 5.4)];
pub fn halcyon_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (white, sky, navy) = (hx(0xEAF0F2), of(q.t.second), of(q.t.trim));
    let (x, y) = (a.x.abs(), a.y);
    let i = match a.part {
        Part::Torso if y < 9.9 => if a.face == 0 && y < under(LAPEL, x) { white.lit(0.4) } else { sky },
        // round her hips goes what goes round the aeroplane: a stripe, and a row of windows in it
        Part::Torso => match y {
            y if y < 13.4 => i,
            y if y < 13.9 || (15.8..16.3).contains(&y) => navy,
            y if y < 15.8 => if (14.4..15.4).contains(&y) && (a.x + 40.25).rem_euclid(2.0) < 1.0 { Ink::new(Rgb::hex(0x22304A), Stuff::Glass).lit(if y < 14.9 { 1.5 } else { 0.0 }) } else { sky },
            _ => i,
        },
        Part::Arm(_) => if (16.3..16.8).contains(&y) || (17.3..17.8).contains(&y) || (18.3..18.8).contains(&y) { hx(0xD8B050).lit(0.6) } else if y > 15.8 { navy } else { sky },
        Part::Leg(_) => if a.fore().abs() < 0.8 && y < 11.6 { sky } else if (1.0..1.5).contains(&a.fore().abs()) && y < 11.6 { navy } else { i },
        Part::Neck => white.lit(-0.3),
        _ => i,
    };
    let i = match a.part {
        Part::Torso if a.face == 2 && says("HB-172", a.b + 5.75, y - 3.5) => navy,
        Part::Arm(_) if says("NO", a.o + 1.75, y - 11.6) => navy,
        _ => i,
    };
    sheen(a, i, 0.6)
}
const WINGS: [&[u8; 15]; 6] = [b"11...........11", b"1111.......1111", b".11111.2.11111.", b"...11122211 1..", b".....12221.....", b".......2......."];
pub fn halcyon(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // a cap no larger than it need be, on one side
            let hk = k.hk();
            let (c, q) = (k.head(1.7, 14.2, -0.8), rz(-10.0) * rx(5.0));
            k.hull(c, q, &[[1.60 * hk, 3.3 * hk, 3.2 * hk, 0.0, 0.0], [1.35 * hk, 3.6 * hk, 3.5 * hk, 0.0, 0.0], [-0.50 * hk, 3.75 * hk, 3.65 * hk, 0.0, 0.0]], 0.56, Dab::Second, &|_| HEAD);
            k.hull(c, q, &[[-0.48 * hk, 3.90 * hk, 3.80 * hk, 0.0, 0.0], [-1.30 * hk, 3.94 * hk, 3.84 * hk, 0.0, 0.0]], 0.56, Dab::Trim, &|_| HEAD);
            let o = c + q * Vec3::new(0.0, 0.5, -3.72) * hk;
            k.cutout(o, q * Vec3::NEG_X, q * Vec3::Y, 0.30 * hk, (15, 6), &|x, y| match WINGS[y as usize][x as usize] { b'1' => Some(Dab::Own), b'2' => Some(Dab::Glow), _ => None }, HEAD);
        }
        _ => {}
    }
    match k.seat {
        Seat::Head if kept(k, 2) => {
            // she can be heard at the back
            let p = [k.head(-6.9, 6.2, 0.2), k.head(-7.3, 4.8, -2.8), k.head(-6.4, 3.4, -5.8), k.head(-4.4, 3.0, -7.4)];
            let hk = k.hk();
            k.hose(&p, 0.12 * hk, Dab::Black, &|_| HEAD);
            k.ball(p[3], Vec3::new(0.46, 0.36, 0.36) * hk, Dab::Rubber, HEAD);
        }
        Seat::Torso if !k.clad.chest => {
            piping(k, LAPEL, 0.30, Dab::Trim, 0.02);
            for (r, x) in [(6.4f32, 0.95f32), (8.2, 0.85)] {
                for s in [1.0f32, -1.0] {
                    let c = front(k, s * x, r, 0.02);
                    k.hub(c, Vec3::NEG_Z, 0.27 * u, 0.22 * u, 8, Dab::Own, Dab::Own, CHEST);
                }
            }
            // a scarf that was enamelled on with the rest, knotted at the side
            let r = k.s.neck_r;
            let c = throat(k, 0.0);
            k.hull(c, Quat::IDENTITY, &[[0.72 * u, r * 0.98, r * 0.98, 0.0, 0.0], [0.42 * u, r * 1.24, r * 1.24, 0.0, 0.0], [0.02 * u, r * 1.44, r * 1.40, 0.0, 0.0], [-0.42 * u, r * 1.30, r * 1.22, 0.0, 0.0]], 0.54, Dab::Second, &|_| CHEST);
            k.hull(c, Quat::IDENTITY, &[[0.30 * u, r * 1.36, r * 1.34, 0.0, 0.0], [0.12 * u, r * 1.47, r * 1.43, 0.0, 0.0]], 0.54, Dab::ShellLight, &|_| CHEST);
            let n = front(k, -1.25, 0.80, 0.34);
            k.block(n, Vec3::new(0.95, 0.86, 0.70) * u, rz(20.0), 0.20 * u, Dab::Trim, CHEST);
            for (d, p) in [(Dab::Trim, [(-1.15f32, 1.1f32, 0.16f32), (-0.85, 2.2, 0.50), (-0.72, 3.0, 0.56)]), (Dab::ShellLight, [(-1.4, 1.1, 0.22), (-1.9, 2.4, 0.56), (-2.2, 3.9, 0.66)])] {
                let v: Vec<(Vec3, f32)> = p.iter().map(|(x, r, w)| (front(k, *x, *r, 0.20), *w * u)).collect();
                flap(k, &v, Vec3::new(0.0, 0.2, -1.0), 0.14 * u, [d, Dab::Second], &|_| CHEST);
            }
            if kept(k, 3) {
                let c = front(k, 2.55, 3.1, 0.06);
                let up = (front(k, 2.5, 2.6, 0.0) - front(k, 2.5, 3.6, 0.0)).normalize_or(Vec3::Y);
                k.cutout(c, Vec3::NEG_X, up, 0.135 * u, (15, 6), &|x, y| match WINGS[y as usize][x as usize] { b'1' | b'2' => Some(Dab::Own), _ => None }, CHEST);
            }
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve == 0 && !k.clad.chest => {
            // three bars on the shoulder: there was nobody over her but the captain
            let [_, up, ..] = B::arm(k.side());
            let l = k.arm();
            let c = l.shoulder + Vec3::new(0.0, 1.16, 0.0) * u;
            k.block(c, Vec3::new(1.9, 0.20, 1.35) * u, rz(-k.side() * 10.0), 0.07 * u, Dab::Trim, W::one(up));
            for i in 0..3 {
                k.plate(c + rz(-k.side() * 10.0) * Vec3::new((i as f32 - 1.0) * 0.46, 0.13, 0.0) * u, Vec3::new(0.20, 0.08, 1.15) * u, rz(-k.side() * 10.0), Dab::Own, W::one(up));
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 3: typing pool

pub static ROSALIND_CUTS: Cuts = Cuts {
    ribs: &[&[(3.0, 4.6), (3.0, 9.7)], &[(2.4, 1.5), (1.2, 3.6), (0.9, 9.7)], &[(5.0, 1.2), (5.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.3, 18.4)], &[(4.6, 12.4), (4.6, 18.2)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.1), (6.0, 3.1)], &[(-0.9, 11.2), (0.9, 11.2), (0.9, 16.2), (-0.9, 16.2), (-0.9, 11.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.11, dab: Dab::Black,
};
pub fn rosalind_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (wine, cream) = (of(q.t.second), hx(0xE6DCC4));
    let (x, y) = (a.x.abs(), a.y);
    // (crackle: it was meant not to show fingermarks)
    let i = if hash01(q.seed, &[(a.x * 2.0) as i64, (y * 2.0) as i64, 5]) < 0.16 { i.lit(-0.6) } else { i };
    let i = match a.part {
        // a blouse, with a band down the front for the keys
        Part::Torso if y < 9.9 => if a.face == 0 && x < 1.25 { if x > 0.95 { cream } else { wine } } else { i },
        // and a skirt to the knee, as the regulations had it
        Part::Torso => wine,
        Part::Leg(_) => if y < 9.4 { wine } else { i },
        // what held her sleeves up
        Part::Arm(_) => if (5.6..6.6).contains(&y) { hx(0x2A262C).lit(if (a.x * 2.0) as i32 % 2 == 0 { 0.8 } else { 0.0 }) } else if y > 17.0 { wine } else if y > 16.5 { cream } else { i },
        _ => i,
    };
    // ink
    let hand = match a.part { Part::Arm(_) => ((y - 13.5) / 7.0).max(0.0), Part::Torso if a.face == 0 => ((y - 12.0) / 26.0).max(0.0) * (x > 3.0) as u8 as f32, _ => 0.0 };
    if hand > 0.0 && blots(q, a, 2.6, 2.2, 0x1A) < hand * 0.52 { return hx(0x2A2734); }
    sheen(a, i, 0.5)
}
/// The top of what she is taking down.
pub fn rosalind_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso || x >= 54 || y >= 42 {
        return None;
    }
    let h = |a: i32, b: i32| hash01(q.seed ^ 0x7E, &[a as i64, b as i64]);
    let (px, line) = (x - 6, (y - 12).div_euclid(3));
    let ink = if (4..9).contains(&y) { written("DEAR SIR", x - 6, y - 4) } else {
        // words, too small to read: she would like to know what they are
        y >= 12 && (y - 12) % 3 == 0 && (0..(42.0 - 16.0 * h(line, 9) * (line % 4 == 3) as u8 as f32) as i32).contains(&px) && h(line, px / 5 + 50) > 0.10 && px % 5 != 4 && h(line * 60 + px, 3) > 0.12
    };
    Some(Ink::new(Rgb::hex(if ink { 0x3A3640 } else { 0xEFE9DA }), Stuff::Cloth).lit(if x < 2 || x > 51 { -0.8 } else { 0.0 }))
}
pub fn rosalind(k: &mut Kit) {
    let u = k.k;
    if k.seat == Seat::Torso && !k.clad.hips && !k.clad.skirt && kept(k, 4) {
        // open behind, or she could not have got up from the desk
        skirt(k, (-5.86, 5.86), 12.5, 9.6, -0.02, 0.10, [Dab::Second, Dab::SecondDark], Some(Dab::ShellLight));
    }
    if k.seat != Seat::Torso || k.clad.chest {
        return;
    }
    // a round collar, cast in two halves
    let c = throat(k, 0.10);
    let r = k.s.neck_r;
    for s in [1.0f32, -1.0] {
        ruff(k, c, (s * 0.16, s * 2.96), 6, [r * 1.06, r * 1.06, 0.34 * u], &|t: f32| { let e = (t * 6.0).min(1.0); [(r * 1.06 + 1.24 * u * (0.55 + 0.45 * e)), (r * 1.06 + 1.30 * u * (0.55 + 0.45 * e)), -0.52 * u] }, 0.14 * u, [Dab::Second, Dab::SecondDark], CHEST);
    }
    // her buttons are off a machine: round, black, in a bright ring, and each has a letter
    for (i, r) in [2.5f32, 4.3, 6.1, 7.9, 9.3].into_iter().enumerate() {
        let c = front(k, 0.0, r, 0.02);
        let o = Vec3::new(0.0, if r < 4.0 { 0.35 } else { -0.18 }, -1.0);
        k.hub(c, o, 0.46 * u, 0.30 * u, 10, Dab::Joint, Dab::Joint, CHEST);
        k.hub(c + o.normalize() * 0.10 * u, o, 0.36 * u, 0.24 * u, 10, Dab::Black, Dab::Black, CHEST);
        let up = (Vec3::Y - o.normalize() * o.normalize().y).normalize();
        k.stencil(["P", "O", "O", "L", "4"][i], c + o.normalize() * 0.23 * u, Vec3::NEG_X, up, 0.40 * u, Dab::ShellLight, CHEST);
    }
    if !kept(k, 1) {
        return;
    }
    // the carriage, and the sheet that is in it
    let y = k.s.torso(2.0).y;
    let z = k.s.torso(2.0).hb + 0.98 * u;
    let at = |x: f32, dy: f32, dz: f32| Vec3::new(x * u, y + dy * u, z + dz * u);
    k.hub(at(0.0, 0.0, 0.0), Vec3::X, 0.80 * u, 8.6 * u, 12, Dab::Rubber, Dab::Black, CHEST);
    for s in [1.0f32, -1.0] {
        k.hub(at(s * 4.52, 0.0, 0.0), Vec3::X, 0.52 * u, 0.5 * u, 8, Dab::Joint, Dab::Joint, CHEST);
        k.hub(at(s * 5.06, 0.0, 0.0), Vec3::X, 1.02 * u, 0.62 * u, 12, Dab::Black, Dab::Black, CHEST);
        k.hub(at(s * 5.40, 0.0, 0.0), Vec3::X, 0.62 * u, 0.12 * u, 10, Dab::JointDark, Dab::JointDark, CHEST);
        // what it runs on
        k.block(at(s * 3.5, -0.35, -0.72), Vec3::new(0.7, 1.7, 0.9) * u, Quat::IDENTITY, 0.16 * u, Dab::Second, CHEST);
    }
    k.plate(at(0.0, 0.86, 0.56), Vec3::new(8.2, 0.18, 0.30) * u, rx(-30.0), Dab::Joint, CHEST);
    // the lever she throws at the end of a line
    let l = [at(-4.6, 0.3, 0.2), at(-5.6, 1.3, 0.5), at(-6.2, 2.6, 0.6)];
    rail(k, &l, 0.13 * u, Dab::Joint, CHEST, false);
    k.block(l[2], Vec3::new(0.34, 0.9, 0.5) * u, rz(20.0), 0.10 * u, Dab::Joint, CHEST);
    // it leans back, out of the way of her hair
    let p = [(0.42f32, 0.72f32), (1.7, 1.35), (3.6, 2.45), (5.6, 3.15), (7.2, 3.30)];
    let long: f32 = p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
    let mut gone = 0.0;
    for w in p.windows(2) {
        let step = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let (v0, v1) = (21.0 - gone / long * 21.0, 21.0 - (gone + step) / long * 21.0);
        gone += step;
        let q = |s: f32, i: usize, o: f32| at(s * 2.9, w[i].0, w[i].1 + o);
        // (read from behind)
        picture(k, [q(-1.0, 1, 0.03), q(1.0, 1, 0.03), q(1.0, 0, 0.03), q(-1.0, 0, 0.03)], [0.0, v1, 27.0, v0 - v1], Vec3::Z, CHEST);
        let uv = k.dab(Dab::ShellLight);
        k.flat([q(1.0, 1, -0.03), q(-1.0, 1, -0.03), q(-1.0, 0, -0.03), q(1.0, 0, -0.03)], [uv, uv + Vec2::new(6.0, 0.0), uv + Vec2::new(6.0, 4.0), uv + Vec2::new(0.0, 4.0)], Vec3::NEG_Z, CHEST, WHITE);
    }
}

// ---------------------------------------------------------------- 4: courier

pub static KESTREL_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 1.8)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.2, 1.4), (6.8, 1.4), (6.8, 4.4), (5.2, 4.4), (5.2, 1.4)], &[(0.0, 8.2), (0.0, 9.7)]],
    hips: &[&[(0.8, 12.4), (2.0, 15.4), (3.0, 17.8)], &[(4.8, 12.4), (4.8, 18.2)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-6.0, 7.4), (-3.0, 7.4), (0.0, 8.4), (3.0, 7.4), (6.0, 7.4)]],
    leg: &[&[(1.0, 4.6), (1.0, 11.3)], &[(-1.0, 4.6), (-1.0, 11.3)]],
    wide: 0.12, dab: Dab::Black,
};
/// Orange down to here, like the breast of a bird, and black under it.
const BREAST: &[(f32, f32)] = &[(0.0, 7.4), (1.0, 5.0), (2.0, 4.6), (3.0, 3.8), (4.0, 4.6), (5.0, 5.0), (6.0, 7.4)];
pub fn kestrel_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (dark, pale) = (of(q.t.second), of(q.t.trim));
    let (x, y) = (a.x.abs(), a.y);
    // what a lamp finds: woven, so that it does so from any side
    let strip = |d: f32| pale.lit(if ((a.x + d) * 2.0 + y * 2.0).rem_euclid(3.0) < 1.0 { -1.1 } else { 0.4 });
    let i = match a.part {
        Part::Torso if y < 9.9 => if y > under(BREAST, x) { dark } else { i },
        Part::Torso => if (13.4..14.4).contains(&y) { strip(1.0) } else { dark },
        Part::Arm(_) => if (11.6..13.0).contains(&y) { strip(0.5) } else if y > 9.5 { dark } else { i },
        Part::Leg(_) => if y < 12.0 { if a.fore().abs() < 1.5 { i } else if a.fore().abs() < 2.0 { pale } else { dark } } else if (19.6..20.8).contains(&y) { strip(0.5) } else { i },
        _ => i,
    };
    let i = if let Part::Torso = a.part { if a.face == 2 && says("07", a.b + 1.75, y - 1.7) { hx(0x2C2E34) } else { i } } else { i };
    // where she has come off at corners
    let hard = match a.part { Part::Arm(_) => (1.0 - (y - 10.0).abs() / 3.4).max((1.0 - (y - 1.6).abs() / 2.0) * 0.6), Part::Leg(_) => (1.0 - (y - 14.0).abs() / 3.0).max((y - 21.0) / 5.0), Part::Torso => (1.0 - (y - 16.4).abs() / 2.4) * 0.5 * (x > 5.0) as u8 as f32, _ => 0.0 };
    let n = tile_value(q.seed ^ 0x5C, (a.x + 40.0) / 2.6, y / 0.9, 64);
    if hard > 0.0 && n > 1.0 - 0.32 * hard { return Ink::new(q.t.primer, Stuff::Enamel).lit(0.6); }
    sheen(a, i, 0.7)
}
pub fn kestrel(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // pushed up out of the way, as she only needs it out of doors
            let hk = k.hk();
            let c = k.head(0.0, 0.0, 0.0);
            let (w, d) = (k.s.head_w / 13.0, k.s.head_d / 13.0);
            let n = 8;
            for (lo, hi, t, dabs) in [([7.5 * w, 8.3 * d, 12.2 * hk], [7.9 * w, 7.7 * d, 15.0 * hk], 0.20 * hk, [Dab::Own, Dab::Black]), ([7.5 * w, 8.35 * d, 11.7 * hk], [7.55 * w, 8.4 * d, 12.25 * hk], 0.46 * hk, [Dab::Black, Dab::Black]), ([7.9 * w, 7.7 * d, 14.9 * hk], [7.9 * w, 7.6 * d, 15.4 * hk], 0.46 * hk, [Dab::Black, Dab::Black])] {
                ruff(k, c, (-1.30, 1.30), n, lo, &|_| hi, t, dabs, HEAD);
            }
            // (it has had gravel in it)
            for (x, y, l) in [(1.4f32, 13.2f32, 1.6f32), (-3.2, 14.0, 1.0)] {
                k.plate(k.head(x, y, -8.2 + 0.10 * x * x), Vec3::new(l, 0.10, 0.06) * hk, rz(24.0) * ry(x * 7.0), Dab::ShellLight, HEAD);
            }
            for side in [1.0f32, -1.0] {
                let p = k.head(side * 7.6, 13.4, -1.6);
                k.hub(p, Vec3::X, 1.35 * hk, 0.62 * hk, 10, Dab::Black, Dab::Shell, HEAD);
                let q = [p, k.head(side * 7.9, 12.0, 3.2), k.head(side * 5.4, 10.8, 8.0), k.head(0.0, 10.4, 9.2)];
                k.hose(&q, 0.34 * hk, Dab::Black, &|_| HEAD);
            }
        }
        Seat::Torso if !k.clad.chest => {
            piping(k, BREAST, 1.00, Dab::Black, 0.01);
            piping(k, BREAST, 0.68, Dab::Trim, 0.05);
            // a strap from the shoulder to the hip, and what it holds
            for p in [&[(-1.5f32, 0.9f32), (0.0, 4.2), (2.0, 8.2), (2.6, 9.6)][..], &[(-4.5, 0.9), (-6.0, 4.4), (-8.0, 8.4), (-8.8, 9.6)][..]] {
                groove(k, Part::Torso, p, 0.92 * u, Dab::Black, &|q, r| { let q = cut(q, r); crate::body::shape::Sec { hw: q.hw + 0.10 * u, hf: q.hf + 0.10 * u, hb: q.hb + 0.10 * u, ..q } });
            }
            let c = front(k, 0.35, 3.7, 0.22);
            k.boss(c, Vec3::new(0.0, 0.2, -1.0), 0.95 * u, 1.20 * u, 0.24 * u, 0.08 * u, Dab::JointDark, CHEST);
            if kept(k, 2) {
                let c = rear(k, 0.0, 14.0, 0.62);
                k.block(c, Vec3::new(5.4, 2.7, 1.5) * u, rx(9.0), 0.36 * u, Dab::Second, PELVIS);
                k.block(c + Vec3::new(0.0, 0.70, 0.18) * u, Vec3::new(5.6, 1.4, 1.5) * u, rx(9.0), 0.30 * u, Dab::Shell, PELVIS);
                k.plate(c + Vec3::new(0.0, 0.05, 0.98) * u, Vec3::new(0.8, 0.6, 0.2) * u, rx(9.0), Dab::Joint, PELVIS);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 5: display model

pub static MIRAGE_CUTS: Cuts = Cuts {
    ribs: &[&[(1.0, 0.8), (2.4, 4.0), (2.0, 7.0), (1.2, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.2, 12.4), (2.4, 15.6), (3.0, 17.9)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.0), (6.0, 3.0)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.09, dab: Dab::Joint,
};
/// From petrol to violet, 0..1 down the whole of her.
fn shot(q: &Coat, t: f32) -> Rgb {
    let mid = Rgb::hex(0x2C54A8);
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { q.t.shell.mix(mid, t * 2.0) } else { mid.mix(q.t.second, t * 2.0 - 1.0) }
}
pub fn mirage_coat(q: &Coat, a: &At, _: Ink) -> Ink {
    let y = a.y;
    // (laid on with a gun in bands so narrow that one has to be told)
    let (t, mirror) = match a.part {
        Part::Head | Part::Neck => (0.0, 9.0),
        Part::Torso => (0.06 + y / 20.0 * 0.40, if y < 10.0 { 4.6 } else { 16.2 }),
        Part::Arm(_) => (0.08 + y / 20.0 * 0.62, if y < 9.5 { 5.4 } else { 13.8 }),
        Part::Leg(_) => (0.46 + y / 26.0 * 0.58, if y < 12.0 { 5.6 } else { 17.2 }),
        _ => (0.5, 9.0),
    };
    let band = ((a.x * 0.9 + 40.0).floor() as i32 % 2) as f32 * 0.012;
    let i = of(shot(q, t + band));
    // and polished until there is a street in it: sky, a hard edge, and the pavement
    let edge = mirror + (a.x * 0.8).sin() * 0.35;
    let i = if (edge - 2.6..edge).contains(&y) { i.lit(1.6) } else if (edge..edge + 0.55).contains(&y) { i.lit(-1.8) } else if (edge + 0.55..edge + 2.0).contains(&y) { i.lit(-0.7) } else { i };
    sheen(a, i, 1.2)
}
pub fn mirage_tint(y: f32) -> [u8; 3] {
    let t = ((13.6 - y) / 30.0).clamp(0.0, 1.0);
    let (a, b, c) = (Rgb::hex(0x2CC2BC), Rgb::hex(0x4A72D8), Rgb::hex(0x9048D0));
    let v = if t < 0.42 { a.mix(b, t / 0.42) } else { b.mix(c, (t - 0.42) / 0.58) };
    [v.0, v.1, v.2]
}
pub fn mirage_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if !seat.arm() || q.l.seat != Seat::ArmL || x >= 34 || y >= 20 {
        return None;
    }
    let ink = written("NOT FOR", x - 3, y - 4) || written("SALE", x - 9, y - 12);
    let hole = (x - 31).pow(2) + (y - 3).pow(2) < 3;
    Some(Ink::new(Rgb::hex(if hole { 0x2A2830 } else if ink { 0xB02838 } else if x == 0 || y == 0 || x == 33 || y == 19 { 0xC8BCA0 } else { 0xEFE8D4 }), Stuff::Cloth))
}
pub fn mirage(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // the front of it is alive, like her face: it is the same picture, further up
            let hk = k.hk();
            const N: usize = 10;
            let at = |k: &Kit, i: usize, y: f32, o: f32| { let a = (i as f32 / N as f32 - 0.5) * 2.0 * 1.32; k.head(-a.sin() * (7.5 + o), y, -a.cos() * (7.9 + o) + 0.1) };
            let f = crate::body::face::FACE as f32;
            for i in 0..N {
                let (u0, u1) = (i as f32 / N as f32 * f, (i + 1) as f32 / N as f32 * f);
                let m = |p: Vec3, u: f32, v: f32| V { p, uv: Vec2::new(u.clamp(0.1, f - 0.1), v), w: HEAD, c: WHITE };
                let (a, b, c, d) = (at(k, i, 12.7, 0.2), at(k, i, 10.0, 0.0), at(k, i + 1, 10.0, 0.0), at(k, i + 1, 12.7, 0.2));
                k.f.quad(m(a, u0, 0.05), m(b, u0, 10.95), m(c, u1, 10.95), m(d, u1, 0.05));
                for (y, o) in [(12.9f32, 0.2f32), (9.85, 0.0)] {
                    let (p, q) = (at(k, i, y, o), at(k, i + 1, y, o));
                    k.plate((p + q) * 0.5, Vec3::new((p - q).length() * 1.06, 0.34 * hk, 0.62 * hk), facing(Vec3::Y, Vec3::new((p.x + q.x) * 0.5, 0.0, (p.z + q.z) * 0.5)), Dab::Joint, HEAD);
                }
            }
            for side in [1.0f32, -1.0] {
                let p = k.head(side * 7.45, 11.35, -1.7);
                k.block(p, Vec3::new(0.9, 3.5, 1.5) * hk, Quat::IDENTITY, 0.24 * hk, Dab::Joint, HEAD);
            }
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmL && kept(k, 2) => {
            // it has been on her wrist since the day she was put in the window
            let [_, _, fo, ha, ..] = B::arm(k.side());
            let side = k.side();
            let a = beside(k, 19.2, 0.5, 0.05);
            let b = a + Vec3::new(side * 0.55, -1.5, -0.45) * u;
            k.hose(&[a, a + Vec3::new(side * 0.5, -0.5, -0.2) * u, b], 0.045 * u, Dab::ShellLight, &|t| if t < 0.4 { W::one(fo) } else { W::one(ha) });
            let (r, up) = (reads(side), Vec3::new(side * 0.10, 1.0, 0.24).normalize());
            let r = (r * 0.97 + Vec3::new(0.0, side * 0.24, 0.0)).normalize();
            let c = b - up * 0.95 * u - r * 1.0 * u;
            card(k, c + Vec3::X * side * 0.03 * u, r, up, (3.3 * u, 1.95 * u), [0.0, 0.0, 17.0, 10.0], W::one(ha));
            let uv = k.dab(Dab::ShellLight);
            let (x, y) = (r * 1.65 * u, up * 0.975 * u);
            k.flat([c + x + y, c - x + y, c - x - y, c + x - y], [uv; 4], -Vec3::X * side, W::one(ha), WHITE);
        }
        Seat::LegL | Seat::LegR if k.l.seat == Seat::LegL && k.clad.legs < 20 => {
            // what the rod went into, that held her up
            let [_, sh, ..] = B::leg(k.side());
            let q = k.s.leg(k.side(), 18.0);
            let c = Vec3::new(q.cx, q.y, q.hb + 0.05 * u);
            k.hub(c, Vec3::Z, 0.62 * u, 0.7 * u, 10, Dab::Joint, Dab::Black, W::one(sh));
            k.collar(c + Vec3::Z * 0.05 * u, Vec3::Z, 0.86 * u, 0.16 * u, Dab::Joint, W::one(sh));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 6: street kitchen

pub static SAFFRON_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 6.2)], &[(2.6, 3.3), (1.6, 5.4), (0.72, 6.3), (0.72, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(6.0, 16.8), (6.0, 19.4)], &[(0.7, 16.8), (0.9, 19.0)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(3.0, 13.6), (3.0, 20.8)]],
    wide: 0.13, dab: Dab::Black,
};
/// Tiles, three points square, and the grout round them: blue and white by turns, and here and there one with a flower on it.
fn tile(x: f32, y: f32, q: &Coat) -> Ink {
    let (i, j) = ((x * 2.0).floor() as i32, (y * 2.0).floor() as i32);
    let (tx, ty, px, py) = (i.div_euclid(4), j.div_euclid(4), i.rem_euclid(4), j.rem_euclid(4));
    if px == 3 || py == 3 { return hx(0x9C927C).lit(-0.8) }
    let h = hash01(q.seed, &[tx as i64, ty as i64, 9]);
    let blue = (tx + ty).rem_euclid(2) == 0;
    let mark = h < 0.14 && (px == 1 || py == 1);
    // (somebody has leant on them for years)
    if blue != mark { of(q.t.trim) } else { of(q.t.second) }.lit((h - 0.5) * 1.6)
}
pub fn saffron_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let iron = Ink::new(Rgb::hex(0x34302E), Stuff::Metal);
    let edge = of(q.t.trim);
    let i = match a.part {
        Part::Torso if (13.0..16.5).contains(&y) => tile(a.x + 60.0, y - 13.0, q),
        Part::Torso if (12.0..17.0).contains(&y) => edge,
        Part::Arm(_) if (4.5..8.0).contains(&y) => tile(a.o + 60.0, y - 4.5, q),
        Part::Arm(_) if (4.0..8.5).contains(&y) => edge,
        Part::Arm(_) if y > 9.5 => if (y * 2.0) as i32 % 8 == 5 && (a.x * 2.0).floor() as i32 % 4 == 0 { iron.lit(2.0) } else { iron },
        Part::Leg(_) if (21.0..24.5).contains(&y) => tile(a.x + 60.0, y - 21.0, q),
        Part::Leg(_) if y > 20.5 => edge,
        _ => i,
    };
    // it gets everywhere, but mostly under the pipe and over the door
    let soot = match a.part { Part::Torso if a.face == 0 => (1.0 - (y - 6.4).abs() / 2.4).max(0.0) * (1.0 - a.x.abs() / 6.0).max(0.0) * 0.9, Part::Torso => (1.0 - (a.b - 3.0).abs() / 5.0).max(0.0) * (1.0 - (y - 3.0) / 6.0).clamp(0.0, 1.0) * 0.8, Part::Arm(_) => (1.0 - (y - 9.0).abs() / 1.6).max(0.0) * 0.4, _ => 0.0 };
    if soot > 0.05 && blots(q, a, 2.2, 2.0, 0x50) < 0.16 + 0.5 * soot { return Ink { c: i.c.mix(Rgb::hex(0x1C1613), 0.45 + 0.4 * soot), ..i } }
    sheen(a, i, 0.8)
}
pub fn saffron(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            if !k.clad.chest {
                // the door of it, with a pane of mica, and one can see that it is lit
                let (c, q) = seat(k, 0.0, 6.7, 9.5);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, 0.0, 0.06), Vec3::new(4.7, 2.7, 0.60) * u, q, 0.20 * u, Dab::Own, CHEST);
                k.block(at(0.0, 0.05, 0.34), Vec3::new(3.9, 2.05, 0.36) * u, q, 0.14 * u, Dab::Own, CHEST);
                k.plate(at(0.0, 0.22, 0.52), Vec3::new(2.7, 1.0, 0.06) * u, q, Dab::Glow, CHEST);
                for i in 0..4 {
                    k.plate(at(-0.96 + 0.64 * i as f32, 0.22, 0.56), Vec3::new(0.15, 1.12, 0.08) * u, q, Dab::Own, CHEST);
                }
                for i in 0..5 {
                    k.plate(at(-0.9 + 0.45 * i as f32, -0.66, 0.53), Vec3::new(0.20, 0.34, 0.06) * u, q, Dab::Glow, CHEST);
                }
                for y in [0.66f32, -0.60] {
                    k.hub(at(1.98, y, 0.40), q * Vec3::Y, 0.17 * u, 0.56 * u, 6, Dab::Joint, Dab::Joint, CHEST);
                }
                rail(k, &[at(-1.72, 0.40, 0.55), at(-1.72, 0.40, 0.86), at(-1.72, -0.45, 0.86), at(-1.72, -0.45, 0.55)], 0.09 * u, Dab::Joint, CHEST, false);
                if kept(k, 1) {
                    // and it has to draw
                    let (a, b) = (rear(k, 2.9, 3.3, 0.0), rear(k, 4.1, 3.0, 0.85));
                    let c = b + Vec3::new(0.85, 6.3, 0.1) * u;
                    k.hub(a + Vec3::Z * 0.1 * u, Vec3::Z, 0.98 * u, 0.30 * u, 10, Dab::Own, Dab::Own, CHEST);
                    k.cone(b, a, 0.60 * u, 0.60 * u, 10, Dab::Own, Dab::Own, CHEST);
                    k.ball(b, Vec3::splat(0.66 * u), Dab::Own, CHEST);
                    k.cone(c, b, 0.56 * u, 0.60 * u, 10, Dab::Own, Dab::Black, CHEST);
                    k.collar(b.lerp(c, 0.34), c - b, 0.70 * u, 0.26 * u, Dab::JointDark, CHEST);
                    k.collar(b.lerp(c, 0.96), c - b, 0.68 * u, 0.20 * u, Dab::JointDark, CHEST);
                    let up = (c - b).normalize();
                    for i in 0..3 {
                        let t = i as f32 / 3.0 * TAU;
                        k.rod(c + along(up) * Vec3::new(t.sin(), 0.0, t.cos()) * 0.42 * u, c + up * 0.62 * u + along(up) * Vec3::new(t.sin(), 0.0, t.cos()) * 0.42 * u, 0.06 * u, Dab::Own, CHEST);
                    }
                    k.cone(c + up * 1.20 * u, c + up * 0.60 * u, 0.12 * u, 1.24 * u, 10, Dab::Own, Dab::Black, CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // what she needs, where she can reach it without looking
                let (a, b) = (rear(k, -3.2, 13.2, 0.42), rear(k, 3.2, 13.2, 0.42));
                k.rod(a, b, 0.10 * u, Dab::Joint, PELVIS);
                for x in [-3.0f32, 3.0] {
                    let p = rear(k, x, 13.2, 0.2);
                    k.hub(p, Vec3::Z, 0.24 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, PELVIS);
                }
                let hang = |k: &Kit, x: f32, d: f32, z: f32| rear(k, x, 13.2, 0.56 + z) - Vec3::Y * d * u;
                let (p, q) = (hang(k, -2.0, 0.0, 0.0), hang(k, -2.0, 3.4, 0.7));
                k.rod(p, q, 0.10 * u, Dab::Joint, PELVIS);
                k.dome(q - Vec3::Y * 0.1 * u, Vec3::new(0.66, 0.52, 0.66) * u, rx(-60.0), -1.0, 0.0, 3, 8, Dab::Joint, PELVIS);
                let (p, q) = (hang(k, -0.4, 0.0, 0.0), hang(k, -0.4, 2.8, 0.6));
                k.rod(p, q, 0.10 * u, Dab::Joint, PELVIS);
                k.plate(q - Vec3::Y * 0.7 * u + Vec3::Z * 0.12 * u, Vec3::new(1.0, 1.5, 0.10) * u, rx(12.0), Dab::Joint, PELVIS);
                // and a cloth
                let p = hang(k, 1.6, 0.0, 0.05);
                flap(k, &[(p + Vec3::Y * 0.1 * u, 0.72 * u), (p + Vec3::new(0.0, -1.6, 0.35) * u, 0.86 * u), (p + Vec3::new(0.1, -3.8, 0.72) * u, 0.92 * u)], Vec3::Z, 0.16 * u, [Dab::Second, Dab::Second], &|_| PELVIS);
                flap(k, &[(p + Vec3::new(0.08, -2.9, 0.62) * u, 0.92 * u), (p + Vec3::new(0.1, -3.3, 0.72) * u, 0.93 * u)], Vec3::Z, 0.24 * u, [Dab::Trim, Dab::Trim], &|_| PELVIS);
            }
        }
        Seat::Head if !k.clad.hat => {
            let hk = k.hk();
            if kept(k, 3) {
                for (a, b, d) in [([-4.4f32, 18.6f32, 2.4f32], [3.6f32, 14.6f32, 4.4f32], Dab::Trim), ([4.6, 18.2, 3.0], [-3.4, 14.7, 4.0], Dab::Second)] {
                    let (p, q) = (k.head(a[0], a[1], a[2]), k.head(b[0], b[1], b[2]));
                    k.rod(p, q, 0.14 * hk, Dab::Joint, HEAD);
                    k.ball(p, Vec3::splat(0.46 * hk), d, HEAD);
                }
            }
            // a cloth folded over her forehead, for the steam
            let (w, d) = (k.s.head_w / 13.0, k.s.head_d / 13.0);
            let c = k.head(0.0, 0.0, 0.0);
            ruff(k, c, (-1.7, 1.7), 10, [7.35 * w, 7.45 * d, 10.9 * hk], &|_| [7.3 * w, 7.2 * d, 12.5 * hk], 0.30 * hk, [Dab::Trim, Dab::Trim], HEAD);
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve < 10 => {
            let [_, _, fo, ..] = B::arm(k.side());
            for r in [10.6f32, 11.5, 12.4, 13.3] {
                let q = arm_cut(k.s.arm(k.side(), r), r);
                k.band(&q, 0.15 * u, 0.30 * u, Dab::Own, W::one(fo));
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 7: matron of a poor clinic

pub static JUNO_CUTS: Cuts = Cuts {
    ribs: &[&[(0.92, 1.2), (0.92, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.0, 1.2), (5.0, 9.7)]],
    hips: &[&[(4.6, 12.4), (4.6, 18.2)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.11, dab: Dab::ShellDark,
};
/// Five squares of red, `s` texels to each.
fn cross(x: f32, y: f32, s: f32) -> bool {
    let (x, y) = (x.abs() / s, y.abs() / s);
    x < 0.5 && y < 1.5 || y < 0.5 && x < 1.5
}
pub fn juno_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (white, red) = (of(q.t.second), of(q.t.trim));
    let (x, y) = (a.x.abs(), a.y);
    let i = match a.part {
        // the apron is cast on, bib and skirt
        Part::Torso if a.face == 0 && x < 6.0 && y > 1.2 && y < 9.9 => { let i = white.lit(0.3); if cross(a.x + 3.0, y - 3.9, 1.0) { red } else if x > 5.5 { i.lit(-1.2) } else { i } }
        Part::Torso if y > 12.2 && y < 13.2 => white,
        Part::Arm(_) => if (4.4..7.9).contains(&y) { if cross(a.o, y - 6.15, 1.0) { red } else { white } } else if y > 17.4 { white } else { i },
        Part::Leg(_) if y > 20.0 => white.lit(-0.2),
        _ => i,
    };
    sheen(a, i, 0.5)
}
pub fn juno(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // starched, folded in front, and it has frightened inspectors
            let hk = k.hk();
            let (w, d) = (k.s.head_w / 13.0, k.s.head_d / 13.0);
            let c = k.head(0.0, 0.0, 0.0);
            let top = move |t: f32| { let s = t * 2.0 - 1.0; [(8.6 + 0.9 * s * s) * w, (8.7 - 0.6 * s * s) * d, (17.4 - 1.9 * s * s) * hk] };
            ruff(k, c, (-1.52, 1.52), 10, [7.35 * w, 7.5 * d, 12.0 * hk], &top, 0.30 * hk, [Dab::Own, Dab::Own], HEAD);
            let edge = move |t: f32| { let [x, z, y] = top(t); [x + 0.02 * hk, z + 0.02 * hk, y + 0.05 * hk] };
            // (a line of mint along the top of it: she is a sister, and not a nurse)
            const N: usize = 10;
            for i in 0..N {
                let p = |i: usize| { let t = i as f32 / N as f32; let a = -1.52 + 3.04 * t; let [x, z, y] = edge(t); c + Vec3::new(-a.sin() * x, y, -a.cos() * z) };
                let (a, b) = (p(i), p(i + 1));
                k.plate((a + b) * 0.5, Vec3::new((a - b).length() * 1.05, 0.42 * hk, 0.44 * hk), facing(Vec3::Y, Vec3::new((a.x + b.x) * 0.5, 0.0, (a.z + b.z) * 0.5)), Dab::Shell, HEAD);
            }
            // the back of it, gathered over the crown
            let uv = k.dab(Dab::Own);
            for i in 0..N {
                let p = |i: usize| { let t = i as f32 / N as f32; let a = -1.52 + 3.04 * t; c + Vec3::new(-a.sin() * 7.5 * w, (14.9 - 0.5 * (t * 2.0 - 1.0).powi(2)) * hk, -a.cos() * 7.7 * d) };
                let m = [i, i + 1].map(|i| { let t = i as f32 / N as f32 * 2.0 - 1.0; k.head(-t * 5.2, 14.9 - 0.8 * t * t, 5.6 - 1.4 * t.abs()) });
                let v = [p(i), p(i + 1), m[1], m[0]];
                k.flat(v, [uv + Vec2::new(0.5, 0.5), uv + Vec2::new(3.0, 0.5), uv + Vec2::new(3.0, 6.0), uv + Vec2::new(0.5, 6.0)], Vec3::Y, HEAD, WHITE);
                let low = |p: Vec3| p + Vec3::new(0.0, -2.6, 0.7) * hk;
                k.flat([m[0], m[1], low(m[1]), low(m[0])], [uv + Vec2::new(0.5, 0.5), uv + Vec2::new(3.0, 0.5), uv + Vec2::new(3.0, 3.0), uv + Vec2::new(0.5, 3.0)], Vec3::Z, HEAD, [226, 226, 226, 255]);
            }
            let (a, b) = (c + Vec3::new(0.0, 13.0 * hk, -7.72 * d - 0.18 * hk), c + Vec3::new(0.0, 17.0 * hk, -8.64 * d - 0.18 * hk));
            k.cutout((a + b) * 0.5, Vec3::NEG_X, b - a, 0.80 * hk, (3, 3), &|x, y| (x == 1 || y == 1).then_some(Dab::Trim), HEAD);
        }
        Seat::Torso if !k.clad.hips && !k.clad.skirt && kept(k, 4) => {
            // it can be hosed down
            skirt(k, (-2.35, 2.35), 12.5, 8.2, 0.10, 0.10, [Dab::Second, Dab::SecondDark], Some(Dab::Shell));
            let (c, n) = skin(k, 0.0, 16.4);
            let c = c + n * 0.30 * u;
            for s in [1.0f32, -1.0] {
                let p = c + Vec3::X * s * 1.75 * u;
                k.block(p, Vec3::new(2.5, 2.3, 0.26) * u, Quat::IDENTITY, 0.10 * u, Dab::Second, PELVIS);
                k.plate(p + Vec3::new(0.0, 1.0, -0.12) * u, Vec3::new(2.5, 0.30, 0.10) * u, Quat::IDENTITY, Dab::Shell, PELVIS);
            }
            // a thermometer, and a pencil
            k.rod(c + Vec3::new(1.3, 2.0, -0.02) * u, c + Vec3::new(1.4, 0.4, 0.0) * u, 0.10 * u, Dab::Glass, PELVIS);
            k.rod(c + Vec3::new(2.1, 2.2, -0.02) * u, c + Vec3::new(2.0, 0.4, 0.0) * u, 0.11 * u, Dab::Trim, PELVIS);
        }
        _ => {}
    }
    match k.seat {
        Seat::Torso if !k.clad.chest && kept(k, 2) => {
            // pinned on upside down, so that she can read it with both hands full
            let (c, q) = seat(k, -2.5, 2.6, 4.6);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            k.plate(at(0.0, 0.72, 0.10), Vec3::new(1.05, 0.26, 0.20) * u, q, Dab::Joint, CHEST);
            k.plate(at(0.0, 0.26, 0.08), Vec3::new(0.62, 0.86, 0.10) * u, q, Dab::Trim, CHEST);
            k.hub(at(0.0, -0.58, 0.14), q * Vec3::NEG_Z, 0.66 * u, 0.30 * u, 10, Dab::Joint, Dab::Own, CHEST);
            k.plate(at(0.0, -0.40, 0.31), Vec3::new(0.10, 0.42, 0.04) * u, q, Dab::Black, CHEST);
            k.plate(at(0.16, -0.58, 0.31), Vec3::new(0.38, 0.10, 0.04) * u, q, Dab::Black, CHEST);
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmR && k.clad.sleeve < 12 && kept(k, 3) => {
            // it is always open: one gets tired of shutting it
            let [_, _, fo, ..] = B::arm(k.side());
            let (side, w) = (k.side(), W::one(fo));
            let c = beside(k, 13.9, 0.0, 0.0);
            let at = |x: f32, y: f32, z: f32| c + Vec3::new(side * x, y, z) * u;
            k.block(at(0.02, 0.0, 0.0), Vec3::new(0.30, 3.9, 2.5) * u, Quat::IDENTITY, 0.10 * u, Dab::Black, w);
            k.block(at(1.62, 0.0, 0.0), Vec3::new(0.30, 3.7, 2.3) * u, Quat::IDENTITY, 0.10 * u, Dab::Shell, w);
            k.plate(at(0.80, -1.62, 0.0), Vec3::new(1.6, 0.14, 2.0) * u, Quat::IDENTITY, Dab::Joint, w);
            for z in [1.0f32, -1.0] {
                k.plate(at(0.80, -0.62, z), Vec3::new(1.6, 2.1, 0.12) * u, Quat::IDENTITY, Dab::Joint, w);
            }
            k.hub(at(1.90, 0.3, 0.0), Vec3::X, 0.26 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, w);
            k.plate(at(1.79, -0.62, 0.0), Vec3::new(0.05, 0.66, 1.5) * u, Quat::IDENTITY, Dab::Own, w);
            // two rolls of gauze, something brown, something green, and the scissors
            k.hub(at(0.62, -1.02, -0.46), Vec3::X, 0.46 * u, 0.80 * u, 10, Dab::Own, Dab::Second, w);
            k.hub(at(0.66, -0.10, -0.42), Vec3::X, 0.42 * u, 0.70 * u, 10, Dab::Own, Dab::Second, w);
            for (z, y, d) in [(0.30f32, -0.70f32, Dab::Rust), (0.74, -0.80, Dab::Glow)] {
                k.hub(at(0.70, y, z), Vec3::Y, 0.20 * u, 1.5 * u, 8, d, Dab::ShellLight, w);
                k.hub(at(0.70, y + 0.86, z), Vec3::Y, 0.13 * u, 0.24 * u, 6, Dab::ShellLight, Dab::ShellLight, w);
            }
            k.plate(at(1.24, -0.2, 0.36), Vec3::new(0.08, 2.1, 0.20) * u, rx(9.0), Dab::Joint, w);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 8: hired mourner, and bodyguard

pub static ONYX_CUTS: Cuts = Cuts {
    ribs: &[&[(1.4, 0.9), (0.5, 5.0), (0.0, 9.7)], &[(2.9, 3.4), (1.7, 6.0), (1.0, 9.7)], &[(3.0, 5.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)], &[(4.6, 0.9), (5.3, 5.0), (5.0, 9.7)]],
    hips: &[&[(0.0, 12.4), (0.0, 14.2)], &[(0.6, 12.4), (1.6, 18.4)], &[(3.0, 12.4), (3.0, 17.8)]],
    arm: &[&[(-6.0, 3.6), (0.0, 2.8), (6.0, 3.6)], &[(1.4, 10.6), (1.0, 18.4)], &[(-1.4, 10.6), (-1.0, 18.4)]],
    leg: &[&[(0.0, 2.0), (0.0, 11.3)], &[(1.8, 13.7), (1.3, 24.2)], &[(-1.8, 13.7), (-1.3, 24.2)]],
    wide: 0.10, dab: Dab::Trim,
};
pub fn onyx_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    // (rubbed down with a cloth and never waxed: nothing on her is to catch the light but the silver)
    let i = Ink { s: Stuff::Plastic, ..i };
    let satin = |i: Ink| i.lit(if (y * 2.0) as i32 % 2 == 0 { 1.5 } else { 1.1 });
    match a.part {
        // lapels, and a stripe down the leg
        Part::Torso if a.face == 0 && y < 9.9 && x > under(&[(0.0, 0.0), (6.0, 0.0)], x) + (9.7 - y) * 0.30 && x < (9.9 - y) * 0.62 && y > 1.0 => satin(i),
        Part::Leg(_) if a.fore().abs() < 0.8 && y < 11.6 => satin(i),
        Part::Arm(_) if (6.0..8.0).contains(&y) => i.lit(-1.6),
        _ => { let _ = q; i }
    }
}
/// Net.
pub fn onyx_sheet(_: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Head || x >= 72 || y >= 28 {
        return None;
    }
    let hem = 19.0 + 6.0 * ((x as f32 - 10.0) / 52.0 * PI).sin();
    let (a, b) = ((x + y).rem_euclid(7), (x - y).rem_euclid(7));
    let knot = (x + y).div_euclid(7) + (x - y).div_euclid(7);
    let on = (y as f32) < hem && (a == 0 || b == 0) || (y as f32 - hem).abs() < 0.8 || a < 2 && b < 2 && knot % 3 == 0 && (y as f32) < hem;
    on.then(|| Ink::new(Rgb::hex(0x17161A), Stuff::Cloth))
}
pub fn onyx(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && !k.clad.face && kept(k, 1) => {
            // a saucer of a hat, and what hangs from it, over the side that people try to look at
            let hk = k.hk();
            let (c, q) = (k.head(3.4, 14.5, -3.2), rz(-24.0) * rx(12.0));
            k.hull(c, q, &[[0.42 * hk, 2.9 * hk, 2.9 * hk, 0.0, 0.0], [0.18 * hk, 3.7 * hk, 3.7 * hk, 0.0, 0.0], [-0.14 * hk, 3.5 * hk, 3.5 * hk, 0.0, 0.0]], 0.56, Dab::Shell, &|_| HEAD);
            k.hull(c, q, &[[0.20 * hk, 3.78 * hk, 3.78 * hk, 0.0, 0.0], [0.04 * hk, 3.78 * hk, 3.78 * hk, 0.0, 0.0]], 0.56, Dab::Trim, &|_| HEAD);
            k.ball(c + q * Vec3::new(0.0, 0.62, 0.0) * hk, Vec3::new(0.8, 0.44, 0.8) * hk, Dab::Trim, HEAD);
            const N: usize = 8;
            for i in 0..N {
                let p = |i: usize, y: f32, o: f32| { let a = -1.36 + 2.0 * i as f32 / N as f32; k.head(-a.sin() * (7.7 + o), y, -a.cos() * (8.5 + o)) };
                let (u0, w) = (i as f32 * 36.0 / N as f32, 36.0 / N as f32);
                picture(k, [p(i, 13.4, 0.0), p(i + 1, 13.4, 0.0), p(i + 1, 6.0, 0.5), p(i, 6.0, 0.5)], [u0, 0.0, w, 14.0], Vec3::NEG_Z, HEAD);
            }
        }
        Seat::Torso if !k.clad.chest && !k.clad.hips && !k.clad.skirt => {
            // the tails of a coat that has not got the rest of it
            for s in [1.0f32, -1.0] {
                if !kept(k, 2 + s as i64) {
                    continue;
                }
                let [th, ..] = B::leg(s);
                let lg = |k: &Kit, r: f32, x: f32, z: f32| { let q = k.s.leg(s, r); Vec3::new(s * x * u, q.y, q.hb + z * u) };
                let p = [
                    (rear(k, s * 1.10, 12.6, 0.16), 0.92 * u), (rear(k, s * 1.40, 14.6, 0.22), 1.26 * u), (rear(k, s * 1.62, 16.8, 0.26), 1.46 * u), (rear(k, s * 1.74, 19.2, 0.34), 1.54 * u),
                    (lg(k, 6.0, 1.86, 1.30), 1.56 * u), (lg(k, 9.4, 1.96, 1.50), 1.50 * u), (lg(k, 12.6, 2.04, 1.50), 1.36 * u), (lg(k, 14.6, 1.96, 1.24), 0.86 * u),
                ];
                let w = move |i: usize| if i < 3 { PELVIS } else { W::mix(B::Pelvis, th, (i - 2) as f32 * 0.13) };
                flap(k, &p, Vec3::Z, 0.20 * u, [Dab::Shell, Dab::Second], &w);
                // edged in silver, so that one sees her go
                for e in [1.0f32, -1.0] {
                    for i in 0..p.len() - 1 {
                        let a = p[i].0 + Vec3::X * e * p[i].1 + Vec3::Z * 0.10 * u;
                        let b = p[i + 1].0 + Vec3::X * e * p[i + 1].1 + Vec3::Z * 0.10 * u;
                        k.cone2(a, b, 0.075 * u, 0.075 * u, 4, Dab::Trim, Dab::Trim, w(i), w(i + 1));
                    }
                }
                let c = rear(k, s * 1.10, 13.2, 0.34);
                k.hub(c, Vec3::Z, 0.34 * u, 0.24 * u, 8, Dab::Trim, Dab::Trim, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if !k.clad.chest && k.clad.sleeve == 0 => {
            let l = k.arm();
            let side = k.side();
            let [_, up, fo, ..] = l.upper;
            // shoulders like the edge of a table
            let o = Vec3::new(side * 0.94, 0.34, 0.0).normalize();
            let c = l.shoulder + Vec3::new(side * 0.35, 1.02, 0.0) * u;
            k.hull(c, facing(o, Vec3::NEG_Z), &[[2.10 * u, 0.06 * u, 0.70 * u, 0.0, 0.0], [1.20 * u, 0.15 * u, 1.46 * u, 0.0, 0.0], [-1.30 * u, 0.20 * u, 1.76 * u, 0.0, 0.0]], 0.42, Dab::Shell, &|_| W::one(up));
            k.hull(c, facing(o, Vec3::NEG_Z), &[[2.16 * u, 0.09 * u, 0.74 * u, 0.0, 0.0], [1.96 * u, 0.11 * u, 0.92 * u, 0.0, 0.0]], 0.42, Dab::Trim, &|_| W::one(up));
            if k.l.seat == Seat::ArmL {
                let q = arm_cut(k.s.arm(side, 7.0), 7.0);
                k.band(&q, 0.05 * u, 0.12 * u, Dab::Trim, W::one(up));
            } else if kept(k, 5) {
                // it folds out. She has not had to do it twice to anybody
                let (a, b) = (beside(k, 10.4, 0.0, 0.26), beside(k, 18.6, 0.0, 0.30));
                k.hull((a + b) * 0.5, facing(a - b, Vec3::NEG_Z), &[[(a - b).length() * 0.5, 0.06 * u, 0.34 * u, 0.0, 0.0], [(a - b).length() * 0.36, 0.14 * u, 0.80 * u, 0.0, 0.0], [-(a - b).length() * 0.36, 0.14 * u, 0.70 * u, 0.0, 0.0], [-(a - b).length() * 0.54, 0.06 * u, 0.12 * u, 0.0, 0.0]], 0.4, Dab::Second, &|_| W::one(fo));
                k.rod(a - Vec3::Z * 0.78 * u - Vec3::Y * 1.0 * u, b - Vec3::Z * 0.66 * u + Vec3::Y * 1.0 * u, 0.07 * u, Dab::Trim, W::one(fo));
                for r in [12.0f32, 17.0] {
                    let c = beside(k, r, 0.0, 0.40);
                    k.hub(c, Vec3::X, 0.24 * u, 0.14 * u, 8, Dab::Trim, Dab::Trim, W::one(fo));
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 9: one of a dozen

pub static TALLOW_CUTS: Cuts = Cuts {
    // (none of them goes where the one on the next piece begins)
    ribs: &[&[(0.12, 0.6), (0.05, 5.0), (0.16, 9.7)], &[(2.5, 3.6), (1.9, 5.4), (0.9, 7.4), (0.12, 7.6)], &[(3.2, 4.6), (3.2, 9.7)], &[(5.8, 0.6), (5.9, 9.7)]],
    hips: &[&[(0.8, 12.4), (1.1, 14.4), (1.9, 16.9), (3.2, 17.2)], &[(6.2, 12.4), (6.1, 19.4)]],
    arm: &[&[(-6.0, 3.5), (0.0, 3.1), (6.0, 3.5)], &[(-0.6, 12.2), (1.0, 11.8), (1.0, 16.4), (-0.7, 16.8), (-0.6, 12.2)]],
    leg: &[&[(0.4, 4.6), (0.2, 11.3)], &[(-0.4, 13.6), (-1.4, 17.0), (-0.8, 24.2)]],
    wide: 0.14, dab: Dab::ShellDark,
};
pub fn tallow_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let col = (a.x * 2.0).floor() as i64;
    let h = |k: i64, n: i64| hash01(q.seed, &[k, n]);
    // the glaze ran before it set: a stripe that starts somewhere, and a bead where it stopped
    let mut i = i.lit((tile_value(q.seed ^ 0x7A, (a.x + 40.0) / 3.0, y / 9.0, 64) - 0.5) * 2.4);
    for n in 0..2 {
        let c = col - n;
        if h(c, 1) < 0.17 {
            let (from, long) = (h(c, 2) * 14.0, 2.0 + 9.0 * h(c, 3));
            let d = y - from;
            if (0.0..long).contains(&d) { i = if n == 0 { i.lit(1.3) } else { i.lit(-1.3) } } else if (long..long + 0.6).contains(&d) { i = if n == 0 { i.lit(2.2) } else { i.lit(-2.4) } }
        }
    }
    // and there was not enough of it to go right round
    let thin = match a.part { Part::Torso if a.face == 2 => 0.30, Part::Leg(_) if a.inner_side() => 0.34, Part::Arm(_) if a.inner_side() => 0.34, _ => 0.06 };
    if blots(q, a, 3.4, 5.0, 0x3E) < thin { i = Ink { c: i.c.mix(of(q.t.second).c, 0.55), ..i }.lit(-0.4) }
    i
}
/// A drop that did not fall.
fn drip(k: &mut Kit, p: Vec3, long: f32, r: f32, w: W) {
    let u = k.k;
    k.cone(p + Vec3::Y * 0.12 * u, p - Vec3::Y * long * u, r * u, r * 0.42 * u, 6, Dab::Shell, Dab::Shell, w);
    k.ball(p - Vec3::Y * (long + 0.05) * u, Vec3::new(r * 0.62, r * 0.80, r * 0.62) * u, Dab::ShellLight, w);
}
pub fn tallow(k: &mut Kit) {
    let u = k.k;
    // where it was poured: they are meant to be sawn off
    let stub = |k: &mut Kit, c: Vec3, o: Vec3, r: f32, long: f32, w: W| {
        let u = k.k;
        k.cone(c + o * long * u, c, r * 0.86 * u, r * u, 8, Dab::ShellDark, Dab::Second, w);
    };
    match k.seat {
        Seat::Torso => {
            if !k.clad.chest {
                // (the rest of the dozen are about somewhere)
                for (s, r) in [("NO 7", 2.2f32), ("OF 12", 3.35)] {
                    let (c, n) = skin(k, -0.40, r);
                    let up = (skin(k, -0.40, r - 0.4).0 - skin(k, -0.40, r + 0.4).0).normalize_or(Vec3::Y);
                    let q = Vec3::new(-0.98, -0.16, 0.0);
                    k.stencil(s, c + n * 0.12 * u, q, (up + q * 0.16).normalize(), 0.80 * u, Dab::Trim, CHEST);
                }
                for (x, z, l, r) in [(-2.1f32, 0.0f32, 0.62f32, 0.24f32), (-1.2, 0.0, 1.05, 0.28), (0.7, 0.0, 0.42, 0.20), (2.0, 0.0, 0.82, 0.24)] {
                    let p = front(k, x, 9.7, -0.10 + z);
                    drip(k, p, l, r, CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt {
                for (x, r, l) in [(-3.0f32, 18.7f32, 0.7f32), (0.5, 19.8, 0.9), (2.4, 18.9, 1.2), (3.6, 18.5, 0.5)] {
                    let p = front(k, x, r, -0.14);
                    drip(k, p, l, 0.26, PELVIS);
                }
                let q = k.s.torso(15.6);
                stub(k, Vec3::new(q.hw * 0.98, q.y, 0.2 * u), Vec3::X, 0.42, 0.7, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve == 0 => {
            let l = k.arm();
            let [_, up, fo, ha, ..] = l.upper;
            let side = k.side();
            stub(k, l.shoulder + Vec3::new(-side * 0.2, 1.1, 0.0) * u, Vec3::Y, 0.36, 0.62, W::one(up));
            for (r, f, d, w) in [(8.8f32, 0.6f32, 0.8f32, up), (8.8, -0.5, 0.45, up), (18.8, 0.3, 0.9, fo)] {
                let p = beside(k, r, f, -0.14);
                drip(k, p, d, 0.20, W::one(w));
            }
            let tip = l.wrist - Vec3::Y * (l.hand - 0.2 * u) - Vec3::X * side * 0.6 * u;
            drip(k, tip + Vec3::Z * 0.2 * u, 0.55, 0.13, W::one(ha));
            // what was squeezed out between the two halves of the mould, and never trimmed
            for (a, b, w) in [(4.0f32, 8.4f32, up), (10.6, 18.0, fo)] {
                let n = 6;
                let p: Vec<(Vec3, f32)> = (0..=n).map(|i| { let r = a + (b - a) * i as f32 / n as f32; (beside(k, r, 0.12, 0.05), (0.10 + 0.16 * hash01(k.l.seed as u64, &[i as i64, a as i64])) * u) }).collect();
                flap(k, &p, Vec3::Z, 0.07 * u, [Dab::ShellLight, Dab::ShellLight], &|_| W::one(w));
            }
        }
        Seat::LegL | Seat::LegR if !k.clad.skirt && k.clad.legs == 0 => {
            let [th, sh, ..] = B::leg(k.side());
            for (r, f, d, w) in [(11.4f32, 0.9f32, 0.9f32, th), (11.4, -0.4, 0.5, th), (24.3, 0.2, 0.5, sh)] {
                let p = beside(k, r, f, -0.16);
                drip(k, p, d, 0.22, W::one(w));
            }
            for (a, b, w) in [(4.8f32, 11.0f32, th), (13.9, 24.0, sh)] {
                let n = 7;
                let p: Vec<(Vec3, f32)> = (0..=n).map(|i| { let r = a + (b - a) * i as f32 / n as f32; (beside(k, r, 0.2, 0.05), (0.10 + 0.18 * hash01(k.l.seed as u64, &[i as i64, 7 + a as i64])) * u) }).collect();
                flap(k, &p, Vec3::Z, 0.07 * u, [Dab::ShellLight, Dab::ShellLight], &|_| W::one(w));
            }
        }
        Seat::Head => {
            let hk = k.hk();
            for (x, l) in [(-2.2f32, 0.9f32), (-0.6, 1.5), (1.9, 0.6)] {
                let p = k.head(x, 0.3, -5.3);
                k.cone(p + Vec3::Y * 0.2 * hk, p - Vec3::Y * l * hk, 0.34 * hk, 0.14 * hk, 6, Dab::Shell, Dab::Shell, HEAD);
                k.ball(p - Vec3::Y * l * hk, Vec3::new(0.22, 0.30, 0.22) * hk, Dab::ShellLight, HEAD);
            }
            if !k.clad.hat {
                let c = k.head(-1.8, 12.9, 1.6);
                k.cone(c + Vec3::Y * 0.95 * hk, c, 0.62 * hk, 0.76 * hk, 8, Dab::ShellDark, Dab::Second, HEAD);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 10: wireless, and opera

pub static ISOLDE_CUTS: Cuts = Cuts {
    ribs: &[&[(1.7, 0.9), (1.02, 3.0), (0.92, 7.0), (0.7, 9.7)], &[(3.0, 4.4), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)], &[(4.6, 1.0), (5.2, 9.7)]],
    hips: &[&[(0.35, 12.4), (0.62, 19.0)], &[(0.8, 12.4), (1.5, 18.4)], &[(1.6, 12.4), (2.5, 18.0)], &[(2.6, 12.4), (3.4, 17.8)], &[(5.2, 12.4), (4.6, 18.3)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.1), (6.0, 3.1)], &[(-6.0, 5.4), (6.0, 5.4)], &[(-3.0, 10.4), (-3.0, 18.6)]],
    leg: &[&[(0.0, 1.4), (0.0, 11.3)], &[(1.5, 1.4), (1.5, 11.3)], &[(-1.5, 1.4), (-1.5, 11.3)], &[(3.0, 2.4), (3.0, 11.3)], &[(0.0, 13.6), (0.0, 24.2)], &[(1.5, 13.6), (1.5, 24.2)], &[(-1.5, 13.6), (-1.5, 24.2)], &[(3.0, 13.6), (3.0, 24.2)]],
    wide: 0.12, dab: Dab::Trim,
};
pub fn isolde_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let brass = Ink::new(q.t.trim, Stuff::Metal);
    let wood = Ink::new(q.t.second, Stuff::Timber);
    let i = match a.part {
        // a cabinet: veneer at the sides of it, and a rail of brass round the foot
        Part::Torso if y < 9.9 => if x > 7.5 && x < 14.5 && y > 4.2 { wood } else if y > 9.2 { brass } else { i },
        // and from there down it falls in folds, like a curtain
        Part::Torso => { let t = (x * 0.62 - (y - 12.0) * 0.10).fract(); if y < 13.0 { brass } else if t < 0.40 { i.lit(-0.8) } else { i.lit(0.3) } }
        Part::Leg(_) => { let t = (a.fore().abs() * 0.62 + 0.2).fract(); if y > 23.6 { brass } else if t < 0.40 { i.lit(-0.8) } else { i.lit(0.3) } }
        // gloves
        Part::Arm(_) => if y > 5.6 { of(q.t.shell.mix(Rgb::hex(0xF6F0E0), 0.6)).lit(if (y * 2.0) as i32 % 5 == 0 { -0.7 } else { 0.0 }) } else { i },
        _ => i,
    };
    sheen(a, i, 0.6)
}
/// Cloth of gold, a fret over it cut like the sun coming up; and a dial.
pub fn isolde_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso {
        return None;
    }
    if x < 40 && y < 42 {
        let (dx, dy) = (x as f32 - 19.5, 41.0 - y as f32);
        let (d, t) = (dx.hypot(dy), dx.atan2(dy));
        let ray = ((t / 0.40 + 0.5).fract() - 0.5).abs() < 0.10 + 1.0 / d.max(4.0) * 0.5;
        let ring = (d - 9.0).abs() < 1.1;
        return Some(if ray && d > 9.0 || ring || d < 8.0 && (y + 1) % 4 < 2 { Ink::new(q.t.trim, Stuff::Metal).lit(if y % 2 == 0 { 0.8 } else { 0.0 }) } else if d < 17.0 && (x + y) % 2 == 0 { Ink::new(Rgb::hex(0xE09A40).scale(1.0 - d / 30.0), Stuff::Lamp) } else { Ink::new(Rgb::hex(if (x + y) % 2 == 0 { 0x6A4A2C } else { 0x4E3420 }), Stuff::Cloth) });
    }
    if (44..72).contains(&x) && y < 28 {
        let (dx, dy) = (x as f32 - 57.5, y as f32 - 13.5);
        let d = dx.hypot(dy);
        let t = dx.atan2(-dy);
        let needle = (dx * 0.80 + dy * 0.60).abs() < 0.8 && dx * 0.60 - dy * 0.80 > -3.0 && d < 10.0;
        let mark = (8.6..11.4).contains(&d) && ((t / 0.36).fract().abs() < 0.24) && t.abs() < 2.4;
        return Some(if d < 1.8 { hx(0x3A2820) } else if needle { hx(0xC03028) } else if mark { hx(0x4A3020) } else { Ink::new(Rgb::hex(0xF0CE84).scale(1.05 - 0.02 * d), Stuff::Lamp) });
    }
    None
}
pub fn isolde(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso if !k.clad.chest => {
            // what it comes out of: an arch, in strips, because she is not flat there
            const ARCH: [(f32, f32); 8] = [(0.42, 1.6), (1.18, 2.1), (1.72, 3.0), (1.95, 3.9), (1.95, 4.5), (1.95, 5.1), (1.95, 5.6), (1.95, 6.1)];
            let row = |r: f32| (r - 1.6) / 4.5 * 20.9;
            let (ox, oy, ..) = kit::sheet(k.seat);
            for w in ARCH.windows(2) {
                let ((x0, r0), (x1, r1)) = (w[0], w[1]);
                let uv = |x: f32, r: f32| Vec2::new(ox as f32 + 10.0 - x / 1.95 * 9.9, oy as f32 + row(r));
                let p = [(x0, r0), (-x0, r0), (-x1, r1), (x1, r1)];
                k.flat(p.map(|(x, r)| front(k, x, r, 0.10)), p.map(|(x, r)| uv(x, r)), Vec3::NEG_Z, CHEST, WHITE);
            }
            let v: Vec<Vec3> = ARCH.iter().rev().map(|(x, r)| front(k, *x, *r, 0.13)).chain(ARCH.iter().map(|(x, r)| front(k, -*x, *r, 0.13))).collect();
            rail(k, &v, 0.16 * u, Dab::Trim, CHEST, true);
            // and what it is found with
            let (c, r) = seat(k, 0.0, 7.0, 8.9);
            let at = |x: f32, y: f32, z: f32| c + r * Vec3::new(x, y, -z) * u;
            k.hub(at(0.0, 0.0, 0.04), r * Vec3::NEG_Z, 1.02 * u, 0.30 * u, 12, Dab::Joint, Dab::Joint, CHEST);
            card(k, at(0.0, 0.0, 0.21), Vec3::NEG_X, r * Vec3::Y, (1.36 * u, 1.36 * u), [22.0, 0.0, 14.0, 14.0], CHEST);
            for i in 0..8 {
                let (a, b) = (i as f32 / 8.0 * TAU, (i + 1) as f32 / 8.0 * TAU);
                let (p, q) = (at(a.sin() * 0.84, a.cos() * 0.84, 0.24), at(b.sin() * 0.84, b.cos() * 0.84, 0.24));
                k.rod(p, q, 0.12 * u, Dab::Joint, CHEST);
            }
            for s in [1.0f32, -1.0] {
                k.hub(at(s * 1.95, -0.1, 0.10), r * Vec3::NEG_Z, 0.46 * u, 0.62 * u, 10, Dab::Second, Dab::Second, CHEST);
                k.hub(at(s * 1.95, -0.1, 0.36), r * Vec3::NEG_Z, 0.24 * u, 0.20 * u, 8, Dab::Joint, Dab::Joint, CHEST);
            }
        }
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // hairpins, and an aerial: they are the same thing
            let hk = k.hk();
            for s in [1.0f32, -1.0] {
                let (a, b) = (k.head(s * 1.7, 14.6, 1.2), k.head(s * 6.6, 24.6, 3.4));
                for (i, (t0, t1, r)) in [(0.0f32, 0.42f32, 0.24f32), (0.40, 0.74, 0.17), (0.72, 1.0, 0.11)].into_iter().enumerate() {
                    k.cone(a.lerp(b, t1), a.lerp(b, t0), r * hk, r * hk, 6, Dab::Joint, Dab::Trim, HEAD);
                    let _ = i;
                }
                k.ball(b, Vec3::splat(0.34 * hk), Dab::Trim, HEAD);
                k.hub(a, b - a, 0.62 * hk, 0.7 * hk, 8, Dab::Trim, Dab::Trim, HEAD);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 11: arcade attendant

/// What is lit in her runs along here, and turns only at right angles.
pub static PIXEL_CUTS: Cuts = Cuts {
    ribs: &[&[(1.9, 1.0), (1.9, 3.0), (0.72, 3.0), (0.72, 7.0), (1.5, 7.0), (1.5, 9.7)], &[(3.0, 3.6), (3.0, 6.0), (2.3, 6.0), (2.3, 9.7)], &[(5.1, 1.2), (5.1, 8.0), (6.0, 8.0), (6.0, 9.7)]],
    hips: &[&[(1.5, 12.4), (1.5, 13.6), (2.5, 13.6), (2.5, 17.8)], &[(6.0, 12.4), (6.0, 14.0), (5.2, 14.0), (5.2, 18.4)]],
    arm: &[&[(0.0, 2.8), (0.0, 5.2), (0.9, 5.2), (0.9, 8.6)], &[(0.9, 10.6), (0.9, 13.0), (-0.6, 13.0), (-0.6, 18.4)]],
    leg: &[&[(0.0, 4.6), (0.0, 7.6), (1.0, 7.6), (1.0, 11.2)], &[(1.0, 13.7), (1.0, 16.6)]],
    wide: 0.15, dab: Dab::Glow,
};
pub fn pixel_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let i = Ink { s: Stuff::Plastic, ..i };
    let (x, y) = ((a.x * 2.0).floor() as i32, (a.y * 2.0).floor() as i32);
    // from black to violet, in the sixteen steps there were
    let t = match a.part { Part::Torso => if a.y < 10.0 { a.y / 22.0 } else { (20.0 - a.y) / 14.0 }, Part::Arm(_) => a.y / 20.0, Part::Leg(_) => a.y / 25.0, _ => 0.1 };
    const BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let i = if t * 15.0 > BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] as f32 + 0.5 { Ink { c: q.t.second, ..i } } else { i };
    // a row of squares round each arm and leg, that chase each other
    let lit = match a.part { Part::Arm(_) => y == 14 && x.rem_euclid(3) != 0, Part::Leg(_) => y == 33 && x.rem_euclid(3) != 0, _ => false };
    if lit { Ink::new(q.t.trim, Stuff::Lamp) } else { i }
}
pub fn pixel(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if kept(k, 1) => {
            // two tails, in cubes: whoever made them had only seen hair on a screen
            let hk = k.hk();
            for s in [1.0f32, -1.0] {
                let (l1, l2) = if s > 0.0 { (B::LockR1, B::LockR2) } else { (B::LockL1, B::LockL2) };
                const CUBE: [(f32, f32, f32, f32); 6] = [(8.9, 10.6, 1.2, 3.0), (11.0, 7.6, 1.6, 3.7), (11.6, 3.7, 1.8, 3.2), (11.0, 0.5, 1.8, 2.5), (10.2, -2.0, 1.7, 1.8), (10.6, -3.9, 1.6, 1.1)];
                for (i, (x, y, z, side)) in CUBE.into_iter().enumerate() {
                    let w = [HEAD, W::one(l1), W::one(l1), W::mix(l1, l2, 0.5), W::one(l2), W::one(l2)][i];
                    // (one colour to a cube, as it would have been)
                    let g = [204u8, 255, 224, 255, 214, 255][i];
                    k.b.block(k.head(s * x, y, z), Vec3::splat(side * hk), Quat::IDENTITY, Vec2::ONE, dyed(2.0 + 1.3 * i as f32), (0.45, 0.45, 0.45), [g, g, g, 255], &|_| w);
                    if (1..4).contains(&i) {
                        // (and a light in the joints)
                        let (x1, y1, z1, s1) = CUBE[i + 1];
                        let c = k.head(s * (x + x1) * 0.5, (y - side * 0.5 + y1 + s1 * 0.5) * 0.5, (z + z1) * 0.5);
                        k.plate(c, Vec3::new(1.3, 0.5, 1.3) * hk, Quat::IDENTITY, Dab::Glow, w);
                    }
                }
                k.plate(k.head(s * 7.2, 9.8, 1.6), Vec3::new(0.9, 1.7, 1.7) * hk, Quat::IDENTITY, Dab::Own, HEAD);
            }
        }
        Seat::Torso => {
            if !k.clad.chest {
                let (c, n) = skin(k, 0.0, 2.3);
                let up = (skin(k, 0.0, 1.6).0 - skin(k, 0.0, 3.0).0).normalize_or(Vec3::Y);
                k.stencil("P1", c + n * 0.06 * u, Vec3::NEG_X, up, 2.0 * u, Dab::Own, CHEST);
                for (s, r) in [("GAME", 3.0f32), ("OVER", 4.5)] {
                    let (c, n) = skin(k, 6.0, r);
                    k.stencil(s, c + n * 0.06 * u, Vec3::X, Vec3::Y, 1.0 * u, Dab::Glow, CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // where it goes in, and where it comes out again if she likes you
                let (c, n) = skin(k, 0.0, 14.6);
                let q = facing(Vec3::Y, n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, 0.0, 0.10), Vec3::new(3.5, 2.9, 0.42) * u, q, 0.14 * u, Dab::Black, PELVIS);
                for (x, y, w, h) in [(0.0f32, 1.32f32, 3.3f32, 0.13f32), (0.0, -1.32, 3.3, 0.13), (1.60, 0.0, 0.13, 2.7), (-1.60, 0.0, 0.13, 2.7)] {
                    k.plate(at(x, y, 0.30), Vec3::new(w, h, 0.10) * u, q, Dab::Glow, PELVIS);
                }
                k.plate(at(-0.7, 0.10, 0.34), Vec3::new(0.24, 1.4, 0.06) * u, q, Dab::Own, PELVIS);
                k.stencil("1", at(0.72, 0.38, 0.33), q * Vec3::NEG_X, q * Vec3::Y, 0.80 * u, Dab::Own, PELVIS);
                k.stencil("COIN", at(0.72, -0.62, 0.33), q * Vec3::NEG_X, q * Vec3::Y, 0.50 * u, Dab::Glow, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if !k.clad.chest && k.clad.sleeve == 0 => {
            let [_, up, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(up));
            let c = l.shoulder + Vec3::new(side * 0.10, 1.16, 0.0) * u;
            if k.l.seat == Seat::ArmL {
                // eight ways, and people cannot leave it alone
                k.hub(c, Vec3::Y, 1.12 * u, 0.46 * u, 8, Dab::Black, Dab::Black, w);
                k.hub(c + Vec3::Y * 0.26 * u, Vec3::Y, 0.62 * u, 0.26 * u, 8, Dab::Rubber, Dab::Rubber, w);
                let t = c + Vec3::new(side * 0.34, 1.75, -0.2) * u;
                k.rod(c, t, 0.15 * u, Dab::Joint, w);
                k.ball(t, Vec3::splat(0.60 * u), Dab::Trim, w);
            } else {
                k.block(c + Vec3::Y * 0.02 * u, Vec3::new(2.0, 0.42, 2.5) * u, rz(-side * 9.0), 0.12 * u, Dab::Black, w);
                for (x, z, d) in [(0.36f32, -0.62f32, Dab::Trim), (-0.40, -0.10, Dab::Glow), (0.36, 0.48, Dab::Own)] {
                    k.hub(c + Vec3::new(x * side, 0.30 - 0.12 * x, z) * u, Vec3::Y, 0.36 * u, 0.30 * u, 8, d, d, w);
                }
            }
        }
        Seat::LegL | Seat::LegR if !k.clad.shoes => {
            // the light in the sole
            let l = k.leg();
            let [_, _, ft, _] = l.bones;
            let c = Vec3::new(k.s.leg(k.side(), 25.0).cx, l.sole + 0.62 * u, -1.5 * u);
            k.plate(c, Vec3::new(l.wide * 0.93, 0.26 * u, l.foot * 0.74), Quat::IDENTITY, Dab::Glow, W::one(ft));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 12: hotel detective

pub static MARLOWE_CUTS: Cuts = Cuts {
    ribs: &[&[(0.42, 5.4), (0.42, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.0, 3.4), (6.0, 4.4), (7.0, 3.4)], &[(6.0, 4.4), (6.0, 9.7)]],
    hips: &[&[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-3.0, 3.4), (-3.0, 8.6)]],
    leg: &[&[(3.0, 1.4), (3.0, 11.3)], &[(3.0, 13.6), (3.0, 24.2)], &[(-3.0, 1.4), (-3.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.10, dab: Dab::SecondDark,
};
/// Where her collar opens.
const REVERS: &[(f32, f32)] = &[(1.3, 0.6), (0.86, 3.0), (0.2, 5.6), (0.0, 5.9)];
pub fn marlowe_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let brown = of(q.t.second);
    // twill, or the best that a spray gun can do
    let weave = |i: Ink| if ((a.x * 2.0).floor() as i32 + (y * 2.0).floor() as i32).rem_euclid(4) == 0 { i.lit(-0.55) } else { i };
    match a.part {
        Part::Torso if y < 9.9 => if a.face == 0 && y < under(REVERS, x) { if x < 0.9 + y * 0.06 { Ink::new(q.t.trim.mix(Rgb::hex(0x7A2A2A), 0.55), Stuff::Cloth).lit(if (y * 2.0) as i32 % 4 == 0 { 0.9 } else { 0.0 }) } else { hx(0xD8CEB8) } } else { weave(i) },
        Part::Torso => brown.lit(-0.6),
        Part::Leg(_) => sheen(a, brown.lit(-0.4), 0.3),
        Part::Arm(_) => if (16.0..17.4).contains(&y) { brown } else { weave(i) },
        _ => i,
    }
}
pub fn marlowe(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            if !k.clad.hips && !k.clad.skirt && kept(k, 1) {
                // it was cast from a coat that the manager had left behind
                skirt(k, (0.10, 5.92), 12.6, 6.4, 0.16, 0.12, [Dab::Shell, Dab::Second], None);
                skirt(k, (-5.92, 0.42), 12.6, 6.6, 0.17, 0.24, [Dab::Shell, Dab::Second], None);
            }
            if k.clad.chest {
                return;
            }
            piping(k, REVERS, 0.16, Dab::SecondDark, 0.02);
            // lapels
            for s in [1.0f32, -1.0] {
                let p = |k: &Kit, c: f32, r: f32| { let (p, n) = skin(k, -s * c, r); p + n * 0.13 * u };
                let v = [(p(k, 1.05, 1.2), 0.20 * u), (p(k, 1.30, 2.3), 0.92 * u), (p(k, 0.92, 3.6), 0.80 * u), (p(k, 0.48, 4.8), 0.46 * u), (p(k, 0.22, 5.8), 0.10 * u)];
                flap(k, &v, Vec3::new(0.0, 0.1, -1.0), 0.16 * u, [Dab::Shell, Dab::Second], &|_| CHEST);
            }
            for (x, r) in [(1.42f32, 6.7f32), (-0.75, 6.7), (1.36, 8.6), (-0.70, 8.6)] {
                let c = front(k, x, r, 0.03);
                k.hub(c, Vec3::new(0.0, -0.2, -1.0), 0.30 * u, 0.22 * u, 8, Dab::Second, Dab::Second, CHEST);
            }
            // turned up, indoors and out
            if kept(k, 2) {
                let r = k.s.neck_r;
                let c = throat(k, 0.0);
                ruff(k, c, (0.62, TAU - 0.62), 12, [r * 1.42, r * 1.46, -0.30 * u], &|t| { let e = (t * 2.0 - 1.0).abs(); [r * 1.72 + 0.35 * u * e, r * 1.86 + 0.75 * u * e, (2.35 + 0.35 * e * e) * u] }, 0.20 * u, [Dab::Shell, Dab::Second], CHEST);
            }
            // a belt, knotted and not buckled
            let q = cut(k.s.torso(11.2), 11.2);
            k.band(&q, 0.10 * u, 1.45 * u, Dab::Second, W::one(B::Spine));
            let c = Vec3::new(-1.0 * u, q.y, -q.hf - 0.34 * u);
            k.block(c, Vec3::new(1.1, 1.3, 0.62) * u, rz(10.0), 0.18 * u, Dab::Second, W::one(B::Spine));
            for (x, l) in [(0.55f32, 3.4f32), (-0.5, 2.6)] {
                flap(k, &[(c, 0.34 * u), (c + Vec3::new(-x, -l * 0.5, -0.30) * u, 0.42 * u), (c + Vec3::new(-x * 1.5, -l, -0.42) * u, 0.42 * u)], Vec3::NEG_Z, 0.12 * u, [Dab::Second, Dab::SecondDark], &|i| if i == 0 { W::one(B::Spine) } else { PELVIS });
            }
        }
        Seat::Head => {
            let hk = k.hk();
            let v = {
                use super::fem_face as f;
                let (cx, cy, r) = f::eye_at(&super::fem_look::MARLOWE, 1);
                // a barrel, and what is painted at that place on her face is what is in the end of it
                let (a, b) = (f::spot(k, cx, cy, -0.4), f::spot(k, cx, cy, 1.30));
                k.cone(b, a, (r * 0.25 + 0.30) * hk, (r * 0.25 + 0.52) * hk, 12, Dab::Black, Dab::Black, HEAD);
                let m = f::spot(k, cx, cy, 0.62);
                k.collar(m, Vec3::Z, (r * 0.25 + 0.56) * hk, 0.34 * hk, Dab::JointDark, HEAD);
                f::port(k, (cx, cy), r * 0.98, 1.36, 0.3);
                (a, b)
            };
            // the arm it swings on, and a screw to stop it
            let p = k.head(-6.8, 8.6, -4.2);
            k.plate((p + v.0) * 0.5 + Vec3::NEG_Z * 0.35 * hk, Vec3::new((p - v.0).length(), 0.70 * hk, 0.34 * hk), Quat::from_rotation_arc(Vec3::NEG_X, (p - v.0).normalize_or(Vec3::NEG_X)), Dab::JointDark, HEAD);
            k.hub(p, Vec3::X, 0.62 * hk, 0.9 * hk, 8, Dab::Joint, Dab::JointDark, HEAD);
            if !k.clad.hat && kept(k, 3) {
                // for corridors
                let c = k.head(7.9, 10.6, -3.0);
                let o = Vec3::new(0.24, 0.10, -1.0).normalize();
                k.cone(c + o * 1.15 * hk, c, 2.0 * hk, 0.62 * hk, 12, Dab::Joint, Dab::JointDark, HEAD);
                k.hub(c + o * 1.10 * hk, o, 1.72 * hk, 0.14 * hk, 12, Dab::ShellLight, Dab::ShellLight, HEAD);
                k.ball(c + o * 1.25 * hk, Vec3::splat(0.52 * hk), Dab::Glass, HEAD);
                k.hub(c - o * 0.5 * hk, o, 0.70 * hk, 1.2 * hk, 8, Dab::Black, Dab::Black, HEAD);
            }
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve < 16 => {
            let [_, _, fo, ..] = B::arm(k.side());
            let q = arm_cut(k.s.arm(k.side(), 16.7), 16.7);
            k.band(&q, 0.12 * u, 0.62 * u, Dab::Second, W::one(fo));
            let c = beside(k, 16.7, 0.4, 0.16);
            k.plate(c, Vec3::new(0.16, 0.95, 0.75) * u, Quat::IDENTITY, Dab::Joint, W::one(fo));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 13: pool and boats

pub static CALYPSO_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(2.4, 2.2), (1.9, 5.6), (1.6, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.0, 1.2), (5.3, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.6, 12.4), (1.9, 15.2), (2.2, 18.2)], &[(5.3, 12.4), (4.8, 15.2), (4.0, 18.0)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(3.0, 10.6), (3.0, 18.4)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(3.0, 13.6), (3.0, 24.2)]],
    wide: 0.15, dab: Dab::Trim,
};
pub fn calypso_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let green = of(q.t.second);
    // two colours, and a white line everywhere between them
    let within = |a: &[(f32, f32)], b: &[(f32, f32)]| x > beyond(a, y) && x < beyond(b, y);
    let i = match a.part {
        Part::Torso if y < 9.9 => if within(CALYPSO_CUTS.ribs[1], CALYPSO_CUTS.ribs[3]) { green } else { i },
        Part::Torso => if within(CALYPSO_CUTS.hips[0], CALYPSO_CUTS.hips[1]) { green } else { i },
        Part::Leg(_) => if a.fore().abs() < 2.4 && y < 11.8 { green } else if y > 20.4 { green } else { i },
        Part::Arm(_) => if (5.0..6.4).contains(&y) { of(q.t.trim) } else if y > 15.4 { green } else { i },
        _ => i,
    };
    // it dries on her every evening, and nobody rinses it off
    let salt = match a.part { Part::Leg(_) => (1.0 - (y - 12.0).abs() / 2.2).max(1.0 - (24.6 - y) / 3.0), Part::Torso => (1.0 - (y - 9.2).abs() / 1.6).max(1.0 - (y - 13.0).abs() / 1.4).max(1.0 - (19.8 - y) / 2.0), Part::Arm(_) => (1.0 - (y - 9.5).abs() / 1.8).max(1.0 - (19.0 - y) / 2.2), _ => 0.0 };
    if salt > 0.0 && blots(q, a, 1.8, 1.4, 0x5A) < 0.13 + 0.32 * salt { return Ink { c: i.c.mix(Rgb::hex(0xF0F2EA), 0.62), ..i } }
    sheen(a, i, 1.0)
}
/// What is behind the glass: how much of the sea there is in her goes by how long she has been at it.
pub fn calypso_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso || x >= 24 || y >= 24 {
        return None;
    }
    let old = shell::age(q.l);
    let level = 19.0 - 3.6 * old + if (x / 5) % 2 == 0 { 0.0 } else { 1.0 };
    let (fx, fy) = (x as f32, y as f32);
    let h = |k: i64| hash01(q.seed ^ 0x5EA, &[x as i64 / 2, y as i64 / 2, k]);
    let glare = (x - y + 4).rem_euclid(24) < 2 && y < 12;
    Some(if fy > level + 1.0 {
        let deep = (fy - level) / 20.0;
        let weed = old > 2.4 && (fx - 7.0 - (fy * 0.5).sin() * 1.6).abs() < 1.0 || old > 1.4 && (fx - 17.0 + (fy * 0.6).sin()).abs() < 0.8 && fy > 12.0;
        if weed { hx(0x2E4A22) } else if h(1) < 0.05 { hx(0xC8F4E4) } else { Ink::new(Rgb::hex(0x3AA898).mix(Rgb::hex(0x123E4A), 0.2 + deep), Stuff::Glass) }
    } else if fy > level {
        hx(0xD8FAEE).lit(0.6)
    } else if glare { hx(0x9FC0CC) } else { Ink::new(Rgb::hex(0x16262E), Stuff::Glass).lit(if y < 3 { 1.0 } else { 0.0 }) })
}
pub fn calypso(k: &mut Kit) {
    let u = k.k;
    // what has settled on her, and means to stay
    let old = shell::age(&k.l);
    if old > 1.4 && k.seat != Seat::Head {
        let n = (2.0 + (old - 1.4) * 5.0) as i64;
        let seed = k.l.seed as u64;
        for i in 0..n {
            let h = |j: i64| hash01(seed ^ 0xBA6, &[i, j]);
            let (c, o, w) = match k.seat {
                Seat::Torso => { if k.clad.hips { continue } let (c, n) = skin(k, h(1) * 11.0, 14.6 + 3.4 * h(2)); (c, n, PELVIS) }
                Seat::ArmL | Seat::ArmR => { if k.clad.sleeve > 8 { continue } let r = 12.0 + 6.0 * h(1); let side = k.side(); (beside(k, r, (h(2) - 0.5) * 1.6, 0.0), Vec3::X * side, k.w_arm(r)) }
                _ => { if k.clad.legs > 8 { continue } let r = 14.0 + 9.6 * h(1); let side = k.side(); (beside(k, r, (h(2) - 0.5) * 1.8, 0.0), Vec3::X * side, k.w_leg(r)) }
            };
            for j in 0..3 {
                let t = j as f32 / 3.0 * TAU + h(5) * 6.0;
                let s = (0.55 + 0.6 * h(6 + j)) * u;
                let p = c + along(o) * Vec3::new(t.sin(), 0.0, t.cos()) * 0.42 * u;
                k.cone(p + o * 0.38 * s, p - o * 0.05 * s, 0.24 * s, 0.50 * s, 6, Dab::Own, Dab::Black, w);
            }
        }
    }
    match k.seat {
        Seat::Torso if !k.clad.chest => {
            // the window in her side
            let (c, n) = skin(k, 1.16, 7.3);
            let q = facing(Vec3::Y, n);
            k.hub(c + n * 0.10 * u, n, 1.52 * u, 0.44 * u, 14, Dab::Joint, Dab::Joint, CHEST);
            let o = c + n * 0.35 * u;
            card(k, o, q * Vec3::NEG_X, q * Vec3::Y, (2.0 * u, 2.0 * u), [0.0, 0.0, 12.0, 12.0], CHEST);
            let v: Vec<Vec3> = (0..10).map(|i| { let t = i as f32 / 10.0 * TAU; o + q * Vec3::new(t.sin(), t.cos(), 0.0) * 1.22 * u }).collect();
            rail(k, &v, 0.20 * u, Dab::Joint, CHEST, true);
            for i in 0..6 {
                let t = (i as f32 + 0.5) / 6.0 * TAU;
                k.bolt(o + q * Vec3::new(t.sin(), t.cos(), 0.0) * 1.28 * u + n * 0.12 * u, n, 0.17 * u, Dab::JointDark, CHEST);
            }
            if kept(k, 1) {
                // to be blown three times
                for s in [1.0f32, -1.0] {
                    groove(k, Part::Torso, &[(s * 2.0, 0.7), (s * 0.7, 2.6), (0.0, 4.4)], 0.14 * u, Dab::Rubber, &|q, r| { let q = cut(q, r); crate::body::shape::Sec { hf: q.hf + 0.05 * u, hw: q.hw + 0.05 * u, ..q } });
                }
                let c = front(k, 0.0, 4.9, 0.36);
                k.hub(c, Vec3::X, 0.36 * u, 0.50 * u, 8, Dab::Trim, Dab::Trim, CHEST);
                k.block(c + Vec3::new(0.0, 0.26, -0.42) * u, Vec3::new(0.42, 0.26, 0.90) * u, rx(-14.0), 0.06 * u, Dab::Trim, CHEST);
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // twenty metres, coiled, on a cleat
                let (c, n) = skin(k, -4.6, 14.4);
                let q = facing(Vec3::Y, n);
                for (r, z) in [(1.30f32, 0.35f32), (1.12, 0.62), (1.36, 0.86)] {
                    let v: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0 * TAU; c + q * Vec3::new(t.sin() * r * 0.82, t.cos() * r * 1.12 - 0.7, -z) * u }).collect();
                    k.hose(&v, 0.17 * u, Dab::Trim, &|_| PELVIS);
                }
                k.block(c + q * Vec3::new(0.0, 0.62, -0.75) * u, Vec3::new(1.7, 0.36, 0.36) * u, q, 0.10 * u, Dab::Joint, PELVIS);
                k.hub(c + n * 0.3 * u + Vec3::Y * 0.55 * u, n, 0.30 * u, 0.9 * u, 8, Dab::Joint, Dab::Joint, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR | Seat::LegL | Seat::LegR => {
            // fins: along the back of the forearm, and the back of the calf
            let side = k.side();
            let arm = k.seat.arm();
            if arm && k.clad.sleeve > 10 || !arm && (k.clad.legs > 13 || k.clad.skirt) || !kept(k, 3) {
                return;
            }
            let rows: &[(f32, f32, f32)] = if arm { &[(11.0, 0.10, 0.0), (12.8, 0.52, 0.42), (15.0, 0.95, 0.92), (17.0, 1.25, 1.42), (18.1, 1.10, 2.05), (18.6, 0.34, 2.80)] } else { &[(15.0, 0.10, 0.0), (17.0, 0.62, 0.50), (19.4, 1.15, 1.10), (21.6, 1.55, 1.80), (22.8, 1.30, 2.60), (23.4, 0.36, 3.50)] };
            let sec = |k: &Kit, r: f32| if arm { arm_cut(k.s.arm(side, r), r) } else { leg_cut(k.s.leg(side, r), r) };
            let mid = sec(k, rows[2].0);
            let c = Vec3::new(mid.cx, mid.y, 0.0);
            let v: Vec<[f32; 5]> = rows.iter().map(|(r, hz, z)| { let q = sec(k, *r); [q.y - c.y, 0.10 * u + 0.03 * u * hz, hz * u, 0.0, q.hb - 0.25 * u + z * u] }).collect();
            let b = if arm { B::arm(side)[2] } else { B::leg(side)[1] };
            k.hull(c, Quat::IDENTITY, &v, 0.3, Dab::Second, &|_| W::one(b));
            // ribbed, so that it does not flap
            for (i, g) in rows.windows(2).enumerate().skip(1) {
                let (q, p) = (sec(k, g[0].0), sec(k, g[1].0));
                let a = Vec3::new(q.cx, q.y, q.hb - 0.2 * u);
                let e = Vec3::new(p.cx, p.y - 0.1 * u, p.hb - 0.25 * u + (g[1].2 + g[1].1 * 0.94) * u);
                if i < 5 { k.rod(a, e, 0.13 * u, Dab::SecondDark, W::one(b)) }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 14: florist

pub static DAHLIA_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(2.5, 3.0), (1.5, 5.2), (0.9, 7.4), (0.8, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(0.8, 12.4), (1.2, 14.6), (2.2, 16.6), (3.0, 17.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.12, dab: Dab::ShellDark,
};
pub fn dahlia_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let (px, py) = ((a.x * 2.0 + 100.0).floor() as i32, (y * 2.0).floor() as i32);
    // (a leaf, very faint, wherever the brush was wiped)
    let i = if blots(q, a, 1.6, 2.6, 0xF11) > 0.70 { i.lit(1.3) } else { i };
    // it is in every joint of her, and she has given up
    let soil = match a.part { Part::Leg(_) => (1.0 - (y - 13.6).abs() / 2.4).max(1.0 - (24.8 - y) / 2.4), Part::Arm(_) => ((y - 14.0) / 5.0).max(1.0 - (y - 9.6).abs() / 1.2), Part::Torso => (1.0 - (y - 9.6).abs() / 0.9).max(1.0 - (y - 12.6).abs() / 0.9), _ => 0.0 };
    if soil > 0.0 && blots(q, a, 1.9, 1.5, 0x50) < 0.10 + 0.46 * soil { return Ink::new(Rgb::hex(0x4A3423).lerp(Rgb::hex(0x6A4C34), hash01(q.seed, &[px as i64, py as i64])), Stuff::Cloth) }
    sheen(a, i, 0.9)
}
/// Painted by somebody who used to do pots: with a full brush, wherever there was room for one.
const BLOOM: [&[&[u8; 9]]; 3] = [
    &[b"...pp....", b".pppppp..", b".ppyypp..", b"..pyyp...", b".pppppp..", b"..pp.pp..", b"....s....", b".ll.s.ll.", b"..llsll..", b"....s...."],
    &[b".p.p.p...", b".pppppp..", b".pqppqp..", b"..pppp...", b"...pp....", b"...s.....", b".l.s..l..", b".lls.ll..", b"..lsl....", b"...s....."],
    &[b".pp......", b"pyyp..l..", b"pyyp.ll..", b".pps.l...", b"...ss....", b".ll.s.pp.", b"..llspyyp", b"....spyyp", b"....s.pp.", b"...s....."],
];
fn bloom(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, which: usize, main: Dab, w: W) {
    let m = BLOOM[which % 3];
    let px = 0.215 * k.k;
    k.cutout(c, right, up, px, (9, m.len() as i32), &|x, y| match m[y as usize][x as usize] { b'p' => Some(main), b'q' => Some(Dab::ShellDark), b'y' => Some(Dab::Joint), b'l' => Some(Dab::Own), b's' => Some(Dab::Own), _ => None }, w);
}
pub fn dahlia(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            for (i, (c, r, n, d)) in [(0.52f32, 2.5f32, 0usize, Dab::Second), (-0.56, 3.1, 1, Dab::Trim), (2.7, 5.6, 2, Dab::Second), (-0.50, 8.0, 2, Dab::Second), (0.62, 8.2, 1, Dab::Trim), (0.52, 14.4, 0, Dab::Second), (-0.60, 14.0, 1, Dab::Trim), (-2.6, 15.4, 2, Dab::Second), (5.3, 3.6, 0, Dab::Second), (-5.5, 7.0, 1, Dab::Trim), (5.4, 14.8, 2, Dab::Second)].into_iter().enumerate() {
                let hid = if r < 10.0 { k.clad.chest } else { k.clad.hips || k.clad.skirt };
                if hid || !kept(k, 40 + i as i64) {
                    continue;
                }
                let (p, o) = skin(k, c, r);
                let up = (skin(k, c, r - 0.4).0 - skin(k, c, r + 0.4).0).normalize_or(Vec3::Y);
                bloom(k, p + o * 0.10 * u, up.cross(o), up, n, d, if r < 10.0 { CHEST } else { PELVIS });
            }
        }
        // they climb up one arm, and up the other leg
        Seat::ArmL | Seat::ArmR | Seat::LegL | Seat::LegR => {
            let (side, arm) = (k.side(), k.seat.arm());
            let hid = if arm { k.clad.sleeve > 0 } else { k.clad.legs > 0 || k.clad.skirt };
            if hid || arm != (k.l.seat.side() < 0.0) {
                return;
            }
            let at: &[(f32, f32, usize, Dab)] = if arm { &[(5.6, 0.1, 0, Dab::Second), (12.0, 0.0, 1, Dab::Trim), (15.6, 0.0, 2, Dab::Second)] } else { &[(6.0, 0.3, 1, Dab::Trim), (9.0, -0.2, 0, Dab::Second), (15.6, 0.0, 2, Dab::Second), (18.6, 0.1, 1, Dab::Trim)] };
            for (i, (r, f, n, d)) in at.iter().enumerate() {
                if kept(k, 60 + i as i64) {
                    let w = if arm { k.w_arm(*r) } else { k.w_leg(*r) };
                    let c = beside(k, *r, *f, 0.10);
                    let up = (beside(k, r - 0.5, *f, 0.0) - beside(k, r + 0.5, *f, 0.0)).normalize_or(Vec3::Y);
                    bloom(k, c, reads(side), up, *n, *d, w);
                }
            }
        }
        _ => {}
    }
    match k.seat {
        Seat::Head if k.l.grade > 0 => {
            // the flower: seen from behind it is whole; from in front, she is what is in the middle of it
            let hk = k.hk();
            // z, how far out they are rooted, how many, how long, how wide, how far they lean back, and the first of them
            const RING: [(f32, f32, usize, f32, f32, f32, f32); 8] = [(-5.0, 5.9, 15, 2.6, 2.3, -0.62, 0.5), (-3.2, 6.3, 16, 3.6, 2.7, -0.22, 0.0), (-0.6, 6.6, 16, 4.2, 2.9, 0.06, 0.5), (2.0, 6.5, 16, 4.0, 2.9, 0.40, 0.0), (4.3, 5.7, 14, 3.6, 2.7, 0.85, 0.5), (6.2, 4.3, 12, 3.1, 2.4, 1.5, 0.0), (7.3, 2.7, 9, 2.6, 2.0, 2.5, 0.5), (7.9, 1.2, 6, 2.1, 1.6, 4.6, 0.0)];
            let keep = match k.l.grade { 0 | 1 => 0.22, 2 => 0.62, _ => 1.0 };
            for (n, (z, r, count, long, wide, back, first)) in RING.into_iter().enumerate() {
                for i in 0..count {
                    let t = (i as f32 + first) / count as f32 * TAU;
                    // (none under her chin)
                    let open = match n { 0 => t.cos() > 0.10, 1 => t.cos() > -0.16, 2 => t.cos() > -0.34, 3 => t.cos() > -0.46, _ => true };
                    let h = |j: i64| hash01(k.l.seed as u64 ^ 0xDA41, &[n as i64, i as i64, j]);
                    if !open || h(1) > keep || k.clad.hat && t.cos() > 0.2 && n < 5 {
                        continue;
                    }
                    let c = k.head(t.sin() * r, 7.8 + t.cos() * r * 0.92, z);
                    let o = Vec3::new(t.sin(), t.cos() + 0.06, back * (0.92 + 0.16 * h(2))).normalize();
                    let up = Vec3::new(-t.sin() * back, -t.cos() * back, 1.0) * if n < 3 { -1.0 } else { 1.0 };
                    let g = 0.92 + 0.16 * h(3);
                    let light = [236.0f32, 255.0, 240.0, 255.0, 236.0, 250.0, 226.0, 200.0][n] * g.min(1.0);
                    petal(k, c, o, up, long * (0.94 + 0.14 * h(4)) * hk, wide * hk, 0.20, dyed(1.0 + 3.0 * h(5)) + Vec2::new(h(6) * 24.0, 0.0), [(light * 0.52) as u8, light as u8], HEAD);
                }
            }
        }
        Seat::Torso => {
            if !k.clad.chest && kept(k, 1) {
                // a seedling. It is not a dahlia; she does not know what it is yet
                let g = k.dab(Dab::Own);
                let a = Vec3::new(-k.s.torso(1.6).hw * 0.96, k.s.torso(0.9).y, 0.3 * u);
                let v = [a, a + Vec3::new(-0.2, 0.9, 0.1) * u, a + Vec3::new(0.2, 1.8, -0.2) * u, a + Vec3::new(-0.1, 2.7, -0.4) * u];
                k.hose(&v, 0.11 * u, Dab::Own, &|_| CHEST);
                for (p, d, l) in [(v[2], Vec3::new(1.0, 0.5, -0.4), 1.5f32), (v[2], Vec3::new(-1.0, 0.6, 0.2), 1.3), (v[3], Vec3::new(-0.7, 0.8, -0.7), 1.2), (v[3], Vec3::new(0.6, 1.0, 0.5), 1.0)] {
                    petal(k, p, d, Vec3::Y, l * u, 0.80 * u, 0.16, g, [170, 255], CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // and what she does it with
                let (c, n) = skin(k, -4.7, 14.2);
                let q = facing(Vec3::new(0.12, 1.0, 0.0), n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, -0.8, 0.34), Vec3::new(1.5, 2.6, 0.62) * u, q, 0.18 * u, Dab::Rust, PELVIS);
                for s in [1.0f32, -1.0] {
                    rail(k, &[at(s * 0.12, 0.4, 0.44), at(s * 0.46, 1.3, 0.50), at(s * 0.40, 2.7, 0.50)], 0.16 * u, Dab::Trim, PELVIS, false);
                }
                k.hub(at(0.0, 0.55, 0.46), n, 0.26 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, PELVIS);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 15: foundry canteen

pub static EMBER_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 5.2)], &[(2.8, 5.2), (1.0, 5.2), (0.0, 5.2)], &[(3.0, 5.2), (3.0, 9.7)], &[(3.2, 5.2), (6.0, 5.2)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.4, 18.4)], &[(3.0, 12.4), (3.0, 17.8)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 5.0), (6.0, 5.0)], &[(-6.0, 14.4), (6.0, 14.4)]],
    leg: &[&[(-6.0, 5.4), (6.0, 5.4)], &[(0.0, 5.4), (0.0, 11.3)], &[(0.0, 13.6), (0.0, 18.0)]],
    wide: 0.14, dab: Dab::Black,
};
pub fn ember_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x, a.y);
    // how hot it has been there: she stands with her front to it, and holds things out
    let n = tile_value(q.seed ^ 0xE3B, (x + 40.0) / 5.2, y / 5.6, 64) - 0.5;
    let face = |b: f32| (1.0 - x.abs() / 14.0) * b;
    let t = match a.part {
        Part::Torso if y < 10.0 => face(0.55) + 0.36 * (1.0 - (y - 9.0).abs() / 6.0) + n * 0.62,
        Part::Torso => face(0.44) + 0.34 * (1.0 - (y - 12.0) / 5.0).max(-0.3) + n * 0.62,
        Part::Arm(_) => 0.02 + 0.058 * (y - 3.0) + n * 0.50 + 0.10 * (a.fore() / 5.0),
        Part::Leg(_) => face(0.50) + 0.24 * (1.0 - (y - 9.0).abs() / 8.0) + n * 0.60,
        Part::Head | Part::Neck => 0.30 + n * 0.8,
        _ => 0.2,
    };
    let i = Ink { c: temper(t), s: Stuff::Metal, ..i };
    // rivets, a hand apart, along every edge
    let edge = match a.part { Part::Torso => (y - 5.75).abs() < 0.26 || (y - 9.25).abs() < 0.26 || (y - 12.75).abs() < 0.26, Part::Arm(_) => (y - 5.75).abs() < 0.26 || (y - 13.75).abs() < 0.26 || (y - 18.25).abs() < 0.26, Part::Leg(_) => (y - 6.25).abs() < 0.26 || (y - 10.75).abs() < 0.26 || (y - 14.25).abs() < 0.26, _ => false };
    if edge && (x * 2.0 + 80.0).floor() as i32 % 4 == 0 { return Ink { c: Rgb::hex(0xD8D4CC), ..i }.lit(1.0) }
    sheen(a, i, 0.8)
}
pub fn ember_tint(y: f32) -> [u8; 3] {
    let t = ((y - 9.0) / 10.0).clamp(0.0, 1.0);
    let (a, b, c) = (Rgb::hex(0xB43A1A), Rgb::hex(0xF07A24), Rgb::hex(0xFFD860));
    let v = if t < 0.5 { a.mix(b, t * 2.0) } else { b.mix(c, t * 2.0 - 1.0) };
    [v.0, v.1, v.2]
}
pub fn ember(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::ArmL | Seat::ArmR if !k.clad.chest && k.clad.sleeve == 0 => {
            // she would not have lasted a week without them
            let [_, up, ..] = B::arm(k.side());
            let l = k.arm();
            let side = k.side();
            for i in 0..7 {
                if !kept(k, 20 + i) {
                    continue;
                }
                let y = 1.62 - 0.56 * i as f32;
                let r = [1.30f32, 1.78, 2.06, 2.16, 2.12, 1.96, 1.70][i as usize];
                k.hub(l.shoulder + Vec3::new(side * 0.10, y, 0.0) * u, Vec3::new(-side * 0.10, 1.0, 0.0), r * u, 0.20 * u, 12, Dab::JointDark, Dab::Joint, W::one(up));
            }
        }
        Seat::Torso => {
            if !k.clad.chest {
                // tea
                let (c, n) = skin(k, 0.72, 7.6);
                let q = facing(Vec3::Y, Vec3::new(n.x * 0.3, 0.0, -1.0));
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.hub(at(0.0, 0.0, 0.10), q * Vec3::NEG_Z, 0.72 * u, 0.30 * u, 10, Dab::Trim, Dab::Trim, CHEST);
                k.hub(at(0.0, 0.0, 0.62), q * Vec3::NEG_Z, 0.36 * u, 1.1 * u, 8, Dab::Trim, Dab::Trim, CHEST);
                k.cone(at(0.0, 0.20, 1.10), at(0.0, -1.15, 1.22), 0.42 * u, 0.28 * u, 8, Dab::Trim, Dab::Black, CHEST);
                k.rod(at(0.0, 0.2, 1.10), at(0.0, 0.85, 1.04), 0.14 * u, Dab::Joint, CHEST);
                k.block(at(0.0, 0.98, 1.02), Vec3::new(1.5, 0.36, 0.42) * u, q, 0.12 * u, Dab::Own, CHEST);
                // and how much there is
                let (c, n) = skin(k, -0.78, 7.4);
                let q = facing((skin(k, -0.78, 6.4).0 - skin(k, -0.78, 8.4).0).normalize_or(Vec3::Y), n);
                let at = |y: f32, z: f32| c + q * Vec3::new(0.0, y, -z) * u;
                k.hub(at(-0.30, 0.34), q * Vec3::Y, 0.21 * u, 2.2 * u, 8, Dab::Rust, Dab::Rust, CHEST);
                k.hub(at(1.12, 0.34), q * Vec3::Y, 0.21 * u, 0.66 * u, 8, Dab::Glass, Dab::Glass, CHEST);
                for y in [-1.52f32, 1.58] {
                    k.block(at(y, 0.26), Vec3::new(0.78, 0.44, 0.72) * u, q, 0.12 * u, Dab::Trim, CHEST);
                }
                k.stencil("TEA", c + n * 0.06 * u + q * Vec3::new(1.55, 0.5, 0.0) * u, q * Vec3::NEG_X, q * Vec3::Y, 0.62 * u, Dab::Black, CHEST);
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 1) {
                // six hooks, and somebody has always got the other five
                let (a, b) = (skin(k, 1.0, 13.6), skin(k, 2.3, 13.6));
                rail(k, &[a.0 + a.1 * 0.3 * u, b.0 + b.1 * 0.3 * u], 0.09 * u, Dab::Joint, PELVIS, false);
                for (i, (d, inn)) in [(Dab::Own, Dab::ShellLight), (Dab::ShellLight, Dab::ShellLight)].into_iter().enumerate() {
                    let t = 0.24 + 0.52 * i as f32;
                    let p = a.0.lerp(b.0, t) + a.1.lerp(b.1, t).normalize() * 0.92 * u - Vec3::Y * 1.1 * u;
                    let tilt = Vec3::new(-0.18, 1.0, 0.10).normalize();
                    k.cone(p + tilt * 0.62 * u, p - tilt * 0.62 * u, 0.70 * u, 0.58 * u, 10, d, inn, PELVIS);
                    k.hub(p + tilt * 0.60 * u, tilt, 0.60 * u, 0.12 * u, 10, Dab::Black, Dab::Black, PELVIS);
                    let o = Vec3::new(0.2, 0.0, 1.0).normalize();
                    rail(k, &[p + tilt * 0.40 * u + o * 0.55 * u, p + tilt * 0.36 * u + o * 1.05 * u, p - tilt * 0.26 * u + o * 1.05 * u, p - tilt * 0.36 * u + o * 0.50 * u], 0.10 * u, d, PELVIS, false);
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 16: collects for a chapel

pub static SERAPH_CUTS: Cuts = Cuts {
    // folds, as a mason would cut them
    ribs: &[&[(1.6, 0.9), (1.2, 4.0), (0.70, 6.0), (0.70, 9.7)], &[(2.8, 3.4), (2.0, 6.4), (1.5, 9.7)], &[(3.4, 4.4), (3.1, 9.7)], &[(4.8, 1.2), (5.3, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(0.24, 12.4), (0.30, 19.2)], &[(0.62, 12.4), (0.80, 18.8)], &[(1.1, 12.4), (1.6, 18.3)], &[(1.9, 12.4), (2.6, 17.9)], &[(3.0, 12.4), (3.4, 17.8)], &[(4.2, 12.4), (4.4, 18.2)], &[(5.2, 12.4), (5.2, 18.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(1.0, 1.6), (0.6, 8.6)], &[(-0.9, 1.6), (-1.3, 8.6)], &[(2.6, 2.6), (2.2, 8.6)]],
    leg: &[&[(0.0, 1.2), (0.0, 11.3)], &[(1.0, 1.2), (0.9, 11.3)], &[(-1.0, 1.2), (-0.9, 11.3)], &[(2.0, 1.4), (1.8, 11.3)], &[(-2.0, 1.4), (-1.8, 11.3)], &[(3.0, 2.0), (3.0, 11.3)], &[(0.0, 13.6), (0.0, 22.6)], &[(1.2, 13.6), (1.0, 22.6)], &[(-1.2, 13.6), (-1.0, 22.6)], &[(2.4, 13.6), (2.2, 22.6)]],
    wide: 0.13, dab: Dab::SecondDark,
};
pub fn seraph_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x + 60.0, a.y);
    let (lx, ly) = ((x / 3.5).floor(), (y / 3.0 + 0.5 * ((x / 3.5).floor() % 2.0)).floor());
    let leaf = hash01(q.seed ^ 0x1EAF, &[lx as i64, ly as i64]);
    // where people touch her there is none left: hands, shoulders, knees, and round the slot
    let touch = match a.part {
        Part::Torso => ((1.0 - (a.x.hypot((y - 3.9) * 1.1)) / 3.6).max(0.0) * 0.7).max((1.0 - (y - 16.6).abs() / 3.4).max(0.0) * 0.26 * (a.x.abs() > 5.0) as u8 as f32),
        Part::Arm(_) => ((y - 11.0) / 9.0).max(0.0) * 0.75 + (1.0 - y / 2.6).max(0.0) * 0.34,
        Part::Leg(_) => (1.0 - (y - 13.4).abs() / 3.6).max(0.0) * 0.55 + ((y - 20.0) / 6.0).max(0.0) * 0.40,
        Part::Head => 0.05,
        _ => 0.1,
    };
    let n = blots(q, a, 3.2, 3.0, 0x601D);
    let lim = 0.15 + touch;
    if n < lim { return Ink { c: q.t.second, ..i }.lit((leaf - 0.5) * 0.5) }
    let i = Ink { s: Stuff::Metal, ..i }.lit((leaf - 0.5) * 1.7);
    // the edge of a sheet, where it went over the one before
    if n < lim + 0.05 || (x / 3.5).fract() < 0.15 || ((y / 3.0 + 0.5 * (lx % 2.0)).fract()) < 0.17 { i.lit(1.0) } else { i }
}
pub fn seraph(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            if !k.clad.hat && kept(k, 1) {
                // for the wavelength that the chapel used to have
                let hk = k.hk();
                let bent = k.l.grade <= 2;
                let at = |k: &Kit, t: f32, r: f32| { let p = k.head(t.sin() * r, 8.8 + t.cos() * r * 0.92, 8.4 - 0.10 * t.cos() * r); if bent { p + Vec3::new(0.4, -0.7, 0.5) * hk * (t.sin() * 1.3).max(0.0) } else { p } };
                const N: usize = 24;
                let v: Vec<Vec3> = (0..N).map(|i| at(k, i as f32 / N as f32 * TAU, 9.0)).collect();
                rail(k, &v, 0.20 * hk, Dab::Trim, HEAD, true);
                let v: Vec<Vec3> = (0..N).map(|i| at(k, i as f32 / N as f32 * TAU, 7.9)).collect();
                rail(k, &v, 0.10 * hk, Dab::Joint, HEAD, true);
                for i in 0..12 {
                    let t = (i as f32 + 0.5) / 12.0 * TAU;
                    let (a, b) = (at(k, t, 7.9), at(k, t, if i % 3 == 1 { 10.6 } else { 9.7 }));
                    k.rod(a, b, 0.11 * hk, Dab::Trim, HEAD);
                }
                for t in [0.0f32, 2.2, -2.2] {
                    let (a, b) = (at(k, t, 7.9), k.head(t.sin() * 4.6, 8.4 + t.cos() * 4.2, 6.2));
                    k.rod(a, b, 0.16 * hk, Dab::Black, HEAD);
                    k.hub(a.lerp(b, 0.35), a - b, 0.42 * hk, 0.6 * hk, 8, Dab::ShellLight, Dab::ShellLight, HEAD);
                }
                let w = [at(k, 2.2, 7.9), k.head(5.4, 0.6, 7.4), k.head(2.4, -0.4, 4.0)];
                k.hose(&w, 0.12 * hk, Dab::Rust, &|_| HEAD);
            }
        }
        Seat::Torso if !k.clad.chest => {
            // it takes anything up to two inches
            let (c, q) = seat(k, 0.0, 2.7, 4.3);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            k.block(at(0.0, 0.0, 0.10), Vec3::new(2.5, 1.9, 0.30) * u, q, 0.12 * u, Dab::Trim, CHEST);
            k.plate(at(0.0, 0.18, 0.26), Vec3::new(1.55, 0.24, 0.06) * u, q, Dab::Black, CHEST);
            k.stencil("GIVE", at(0.0, -0.48, 0.27), q * Vec3::NEG_X, q * Vec3::Y, 0.42 * u, Dab::SecondDark, CHEST);
            for (x, y) in [(1.0f32, 0.70f32), (-1.0, 0.70), (1.0, -0.70), (-1.0, -0.70)] {
                k.bolt(at(x, y, 0.27), q * Vec3::NEG_Z, 0.11 * u, Dab::JointDark, CHEST);
            }
            // and is emptied on Mondays, by somebody with a key
            let (c, q) = seat(k, 0.0, 6.6, 9.3);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            let v = [at(-1.35, 1.10, 0.04), at(1.35, 1.10, 0.04), at(1.35, -1.10, 0.04), at(-1.35, -1.10, 0.04)];
            rail(k, &v, 0.075 * u, Dab::SecondDark, CHEST, true);
            for y in [0.62f32, -0.62] {
                k.hub(at(1.42, y, 0.10), q * Vec3::Y, 0.14 * u, 0.50 * u, 6, Dab::Joint, Dab::Joint, CHEST);
            }
            if kept(k, 2) {
                rail(k, &[at(-1.20, 0.02, 0.10), at(-1.20, 0.26, 0.40), at(-1.72, 0.26, 0.40), at(-1.72, 0.02, 0.10)], 0.08 * u, Dab::Joint, CHEST, false);
                k.block(at(-1.46, -0.32, 0.34), Vec3::new(0.86, 0.80, 0.42) * u, q, 0.12 * u, Dab::JointDark, CHEST);
            }
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmL && !k.clad.chest && k.clad.sleeve == 0 => {
            // people stand candles on her. She keeps that shoulder still
            let [_, up, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(up));
            let c = l.shoulder + Vec3::new(side * 0.05, 1.10, 0.0) * u;
            k.hub(c, Vec3::Y, 1.10 * u, 0.16 * u, 9, Dab::ShellLight, Dab::Own, w);
            for (x, z, h, lit) in [(0.30f32, -0.42f32, 1.9f32, true), (-0.36, 0.05, 1.25, true), (0.34, 0.55, 0.7, false)] {
                let p = c + Vec3::new(x, 0.0, z) * u;
                k.cone(p + Vec3::Y * h * u, p, 0.26 * u, 0.32 * u, 7, Dab::Own, Dab::Own, w);
                k.cone(p + Vec3::new(0.26, h * 0.94, -0.10) * u, p + Vec3::new(0.30, h * 0.36, -0.12) * u, 0.10 * u, 0.13 * u, 5, Dab::Own, Dab::Own, w);
                k.rod(p + Vec3::Y * h * u, p + Vec3::Y * (h + 0.22) * u, 0.04 * u, Dab::Black, w);
                if lit && k.l.grade > 1 {
                    k.hull(p + Vec3::Y * (h + 0.50) * u, Quat::IDENTITY, &[[0.42 * u, 0.02 * u, 0.02 * u, 0.0, 0.0], [-0.12 * u, 0.15 * u, 0.15 * u, 0.0, 0.0], [-0.34 * u, 0.05 * u, 0.05 * u, 0.0, 0.0]], 0.4, Dab::Glow, &|_| w);
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 17: tram conductor

pub static COBALT_CUTS: Cuts = Cuts {
    ribs: &[&[(3.0, 4.6), (3.0, 9.7)], &[(5.2, 6.0), (6.8, 6.0)], &[(6.0, 6.0), (6.0, 9.7)]],
    hips: &[&[(3.0, 12.4), (3.0, 17.8)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.8, 11.2), (0.8, 11.2), (0.8, 15.6), (-0.8, 15.6), (-0.8, 11.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.12, dab: Dab::Black,
};
pub fn cobalt_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let (cream, gold) = (of(q.t.second), of(q.t.trim));
    // blue over cream, a gold line where they meet, and another a hand's breadth inside it: as every car of the corporation is
    let i = match a.part {
        Part::Torso if y < 9.9 => if (7.5..8.0).contains(&y) { gold } else if y > 8.0 { cream } else if (6.5..7.0).contains(&y) { gold.lit(-0.6) } else { i },
        Part::Torso => if y < 13.0 { cream } else if (13.0..13.5).contains(&y) || (17.5..18.0).contains(&y) { gold } else { i },
        Part::Arm(_) => if y > 15.6 { cream } else if (15.0..15.6).contains(&y) || (4.0..4.5).contains(&y) { gold } else { i },
        Part::Leg(_) => if (a.fore().abs() - 1.6).abs() < 0.26 && (2.0..11.0).contains(&y) { gold } else if y > 18.0 { cream } else if (17.4..18.0).contains(&y) { gold } else { i },
        _ => i,
    };
    let i = match a.part {
        _ => i,
    };
    let _ = x;
    sheen(a, i, 1.0)
}
/// Where she is going.
pub fn cobalt_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso || x >= 52 || y >= 16 {
        return None;
    }
    let s = ["DEPOT", "PARK", "DOCKS", "NIGHT"][(q.l.seed % 4) as usize];
    let n = shell::long(s) * 2;
    let on = written(s, (x - (52 - n) / 2).div_euclid(2), (y - 3).div_euclid(2));
    Some(if on { Ink::new(q.t.glow, Stuff::Lamp) } else if y % 8 == 7 { hx(0x0E0F14) } else { hx(0x1C1E26) })
}
/// What she has in place of a thumb and a finger: it takes out a piece the shape of a star, and leaves the rest of you alone.
pub fn cobalt_punch(k: &mut Kit, wrist: Vec3, long: f32) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    let (g, side, fore) = (long / 4.7, k.side(), k.side() * k.made());
    let at = |x: f32, y: f32, z: f32| wrist + Vec3::new(-side * x, -y, -z * fore) * g;
    // the pivot, and the spring that opens it
    k.hub(at(0.05, 1.45, 1.10), Vec3::X, 0.50 * g, 0.86 * g, 10, Dab::JointDark, Dab::Joint, W::one(ha));
    k.coil(at(0.05, 1.8, 0.72), at(0.05, 1.9, 1.5), 0.24 * g, 3.0, 0.09 * g, Dab::Joint, W::one(ha));
    for (z0, z1, z2, w, d) in [(0.70f32, 0.55f32, 0.95f32, W::one(fi), Dab::Joint), (1.55, 1.90, 1.42, W::one(th), Dab::JointDark)] {
        let (a, b, c) = (at(0.05, 1.5, z0), at(0.05, 2.7, z1), at(0.05, 3.9, z2));
        for (p, q, r0, r1) in [(a, b, 0.30f32, 0.26f32), (b, c, 0.28, 0.24)] {
            k.hull((p + q) * 0.5, along(p - q), &[[(p - q).length() * 0.54, 0.34 * g, r0 * g, 0.0, 0.0], [-(p - q).length() * 0.54, 0.32 * g, r1 * g, 0.0, 0.0]], 0.34, d, &|_| w);
        }
        k.block(at(0.05, 4.15, z2 + if z2 < 1.0 { 0.02 } else { -0.02 }), Vec3::new(0.86, 0.72, 0.34) * g, Quat::IDENTITY, 0.10 * g, d, w);
    }
    k.hub(at(0.05, 4.18, 0.78), Vec3::Z, 0.20 * g, 0.40 * g, 6, Dab::Trim, Dab::Black, W::one(fi));
}
pub fn cobalt(k: &mut Kit) {
    let u = k.k;
    if k.seat != Seat::Torso {
        return;
    }
    if !k.clad.chest {
        // the blind: it is wound on by hand, and she cannot see what it says
        let p = |k: &Kit, x: f32, r: f32, z: f32| front(k, x, r, z);
        let (r0, r1) = (1.75f32, 3.65f32);
        let m = |k: &Kit, x: f32, t: f32, z: f32| p(k, x, r0, z).lerp(p(k, x, r1, z), t);
        let v = [m(k, 2.9, 0.0, 0.24), m(k, -2.9, 0.0, 0.24), m(k, -2.9, 1.0, 0.24), m(k, 2.9, 1.0, 0.24)];
        picture(k, v, [0.0, 0.0, 26.0, 8.0], Vec3::NEG_Z, CHEST);
        let up = (v[0] - v[3]).normalize_or(Vec3::Y);
        let q = facing(up, Vec3::NEG_Z);
        for (a, b) in [(v[0], v[1]), (v[3], v[2])] {
            k.block((a + b) * 0.5, Vec3::new((a - b).length() + 0.5 * u, 0.34 * u, 0.56 * u), q, 0.10 * u, Dab::Trim, CHEST);
        }
        for (a, b) in [(v[0], v[3]), (v[1], v[2])] {
            k.block((a + b) * 0.5, Vec3::new(0.34 * u, (a - b).length() + 0.3 * u, 0.56 * u), q, 0.10 * u, Dab::Trim, CHEST);
        }
        k.hub(v[0].lerp(v[3], 0.5) + Vec3::X * 0.42 * u, Vec3::X, 0.34 * u, 0.36 * u, 8, Dab::Joint, Dab::Joint, CHEST);
        // one lamp, in the middle, as they all have
        let (c, n) = skin(k, 0.0, 5.55);
        k.hub(c + n * 0.05 * u, n, 1.16 * u, 0.50 * u, 14, Dab::Trim, Dab::Trim, CHEST);
        k.hub(c + n * 0.28 * u, n, 0.88 * u, 0.20 * u, 12, Dab::Glow, Dab::Glow, CHEST);
        if kept(k, 1) {
            // the pole, tied down: she goes home by the same wire as the last car
            let a = rear(k, 0.0, 2.6, 0.45);
            k.block(a, Vec3::new(2.5, 1.7, 1.0) * u, Quat::IDENTITY, 0.22 * u, Dab::Black, CHEST);
            let b = a + Vec3::new(0.0, 16.8, 5.8) * u;
            let s = a + Vec3::new(0.0, 0.5, 0.45) * u;
            k.cone(b, s, 0.09 * u, 0.17 * u, 6, Dab::Joint, Dab::Joint, CHEST);
            for x in [0.62f32, -0.62] {
                k.coil(a + Vec3::new(x, 0.3, 0.4) * u, s.lerp(b, 0.16) + Vec3::X * x * 0.35 * u, 0.20 * u, 6.0, 0.08 * u, Dab::Joint, CHEST);
            }
            k.hub(b, Vec3::X, 0.62 * u, 0.32 * u, 10, Dab::Trim, Dab::Trim, CHEST);
            k.hub(b, Vec3::X, 0.40 * u, 0.44 * u, 8, Dab::Black, Dab::Black, CHEST);
        }
    }
    if !k.clad.hips && !k.clad.skirt {
        let (c, n) = skin(k, 0.0, 15.5);
        k.stencil("42", c + n * 0.04 * u + Vec3::new(-0.16, -0.16, 0.0) * u, Vec3::NEG_X, Vec3::Y, 2.3 * u, Dab::Black, PELVIS);
        k.stencil("42", c + n * 0.08 * u, Vec3::NEG_X, Vec3::Y, 2.3 * u, Dab::Trim, PELVIS);
        if kept(k, 2) {
            // pennies, threepences, sixpences, shillings
            let (c, n) = skin(k, 1.72, 14.7);
            let q = facing(Vec3::Y, n);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            k.block(at(0.0, 0.0, 0.30), Vec3::new(3.0, 2.5, 0.5) * u, q, 0.16 * u, Dab::Own, PELVIS);
            for i in 0..4 {
                let x = -1.02 + 0.68 * i as f32;
                k.hub(at(x, 0.12, 0.72), Vec3::Y, [0.33, 0.28, 0.25, 0.30][i] * u, 2.7 * u, 8, Dab::Joint, Dab::JointDark, PELVIS);
                k.plate(at(x, -1.42, 0.98), Vec3::new(0.34, 0.16, 0.62) * u, q, Dab::JointDark, PELVIS);
            }
        }
    }
}

// ---------------------------------------------------------------- 18: cleans offices at night

pub static NYX_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.8, 16.4), (3.0, 17.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.7, 10.8), (0.7, 10.8), (0.7, 13.6), (-0.7, 13.6), (-0.7, 10.8)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(3.0, 13.6), (3.0, 24.2)]],
    wide: 0.12, dab: Dab::Black,
};
pub fn nyx_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let dark = of(q.t.second);
    // a strip that throws back whatever is thrown at it: by day it is only grey
    let strip = |c: f32, along: f32| {
        let d = (c * 2.0).floor() as i32;
        if d.rem_euclid(4) == 0 || d.rem_euclid(4) == 3 { Ink::new(Rgb::hex(0xC8B848), Stuff::Cloth) } else { Ink::new(q.t.trim, Stuff::Cloth).lit(if (along * 2.0).floor() as i32 % 2 == 0 { 0.9 } else { -0.3 }) }
    };
    let i = match a.part {
        // braces, and a belt; and round each arm and leg
        Part::Torso if y < 9.9 && a.face != 1 && a.face != 3 && { let c = if a.face == 0 { x } else { a.b.abs() }; (3.0..5.0).contains(&c) } => { let c = if a.face == 0 { x } else { a.b.abs() }; strip(c - 3.0, y) }
        Part::Torso if (13.0..15.0).contains(&y) => strip(y - 13.0, a.x + 40.0),
        Part::Torso if y > 9.9 => i,
        Part::Arm(_) if (6.0..8.0).contains(&y) => strip(y - 6.0, a.x + 40.0),
        Part::Arm(_) if y > 9.5 => dark,
        Part::Leg(_) if (16.0..18.0).contains(&y) => strip(y - 16.0, a.x + 40.0),
        Part::Leg(_) if y > 12.0 => dark,
        _ => i,
    };
    // from being leant against things while nobody was there
    let rub = match a.part { Part::Torso if a.face == 2 => (1.0 - (y - 2.0).abs() / 2.6).max(1.0 - (y - 17.0).abs() / 2.0), Part::Leg(_) => 1.0 - (y - 14.0).abs() / 2.0, _ => 0.0 };
    if rub > 0.0 && blots(q, a, 3.0, 1.0, 0x9) < 0.20 + 0.22 * rub { return i.lit(1.3) }
    sheen(a, i, 0.35)
}
pub fn nyx(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmR && !k.clad.gloves => {
            // it shows her what other people cannot see that they have left
            let l = k.arm();
            let [_, _, _, ha, ..] = l.upper;
            let (g, side) = (l.hand / 4.7, k.side());
            let c = l.wrist + Vec3::new(-side * 0.36, -0.86, 0.0) * g;
            let o = Vec3::X * -side;
            k.hub(c, o, 0.66 * g, 0.26 * g, 10, Dab::JointDark, Dab::JointDark, W::one(ha));
            k.hub(c + o * 0.12 * g, o, 0.50 * g, 0.20 * g, 10, Dab::Glow, Dab::Glow, W::one(ha));
            // (and a lead to it, down the inside of her arm)
            let p = [beside(k, 13.6, 0.6, 0.05), beside(k, 17.0, 1.0, 0.05), beside(k, 19.2, 0.9, 0.02)];
            let [_, _, fo, ..] = B::arm(side);
            k.hose(&p, 0.10 * u, Dab::Black, &|_| W::one(fo));
        }
        Seat::Torso if !k.clad.hips && !k.clad.skirt => {
            if kept(k, 1) {
                // nine floors, and the one for the roof, that she is not supposed to have
                let (c, n) = skin(k, 1.7, 13.9);
                let q = facing(Vec3::Y, n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, 0.35, 0.22), Vec3::new(0.9, 0.9, 0.36) * u, q, 0.10 * u, Dab::Black, PELVIS);
                let v: Vec<Vec3> = (0..10).map(|i| { let t = i as f32 / 10.0 * TAU; at(t.sin() * 1.0, t.cos() * 1.0 - 0.9, 0.42) }).collect();
                rail(k, &v, 0.10 * u, Dab::Joint, PELVIS, true);
                for i in 0..6 {
                    let t = PI + (i as f32 - 2.5) * 0.34;
                    let p = at(t.sin() * 1.0, t.cos() * 1.0 - 0.9, 0.46 + 0.05 * (i % 2) as f32);
                    let d = rz((i as f32 - 2.5) * -9.0) * Vec3::NEG_Y;
                    let long = [1.5f32, 1.2, 1.7, 1.3, 1.5, 1.1][i];
                    k.hub(p + d * 0.25 * u, n, 0.30 * u, 0.09 * u, 8, if i % 2 == 0 { Dab::Joint } else { Dab::Trim }, Dab::Joint, PELVIS);
                    k.plate(p + d * (0.4 + long * 0.5) * u, Vec3::new(0.15, long, 0.09) * u, along(-d), if i % 2 == 0 { Dab::Joint } else { Dab::Trim }, PELVIS);
                    k.plate(p + d * (0.3 + long) * u + q * Vec3::X * 0.14 * u, Vec3::new(0.30, 0.26, 0.09) * u, along(-d), if i % 2 == 0 { Dab::Joint } else { Dab::Trim }, PELVIS);
                }
            }
            if kept(k, 2) {
                // the yellow one is for telephones
                let (c, n) = skin(k, -4.7, 13.3);
                let p = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, 0.0) * u + n * z * u;
                flap(k, &[(p(0.0, 0.5, 0.05), 0.5 * u), (p(0.1, -0.6, 0.35), 0.95 * u), (p(0.0, -2.2, 0.50), 1.10 * u), (p(0.2, -3.6, 0.52), 0.98 * u)], n, 0.20 * u, [Dab::Own, Dab::Own], &|_| PELVIS);
                flap(k, &[(p(0.7, 0.5, 0.25), 0.4 * u), (p(0.9, -1.0, 0.62), 0.70 * u), (p(1.2, -2.6, 0.70), 0.62 * u)], n, 0.16 * u, [Dab::Own, Dab::Own], &|_| PELVIS);
            }
            if kept(k, 3) {
                // and a bottle of something that ought to have a label
                let (c, n) = skin(k, -1.75, 14.0);
                let q = facing(Vec3::Y, n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.hub(at(0.0, -0.4, 0.66), Vec3::Y, 0.68 * u, 2.3 * u, 10, Dab::Glass, Dab::Glass, PELVIS);
                k.hub(at(0.0, -0.85, 0.66), Vec3::Y, 0.71 * u, 1.1 * u, 10, Dab::Second, Dab::Second, PELVIS);
                k.plate(at(0.0, -0.2, 1.36), Vec3::new(0.80, 0.70, 0.05) * u, q, Dab::Trim, PELVIS);
                k.hub(at(0.0, 0.92, 0.66), Vec3::Y, 0.30 * u, 0.5 * u, 8, Dab::Trim, Dab::Trim, PELVIS);
                k.block(at(0.0, 1.32, 0.86), Vec3::new(0.46, 0.46, 1.15) * u, q, 0.10 * u, Dab::Trim, PELVIS);
                k.plate(at(0.0, 0.98, 1.24), Vec3::new(0.18, 0.66, 0.16) * u, q * rx(24.0), Dab::Black, PELVIS);
                let r = cut(k.s.torso(13.9), 13.9);
                let _ = r;
                k.block(at(0.0, 0.10, 0.44), Vec3::new(1.7, 0.42, 1.0) * u, q, 0.10 * u, Dab::Black, PELVIS);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 19: dairy farm

pub static BRONWEN_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(2.5, 3.4), (1.8, 5.6), (1.2, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.6, 15.8), (3.0, 17.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.8, 11.8), (0.8, 11.8), (0.8, 16.4), (-0.8, 16.4), (-0.8, 11.8)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)]],
    wide: 0.12, dab: Dab::Black,
};
pub fn bronwen_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let part = match a.part { Part::Torso => 0.0, Part::Arm(s) => 20.0 + 9.0 * s as f32, Part::Leg(s) => 50.0 + 9.0 * s as f32, _ => 80.0 };
    // no two of them have it in the same places. It is how one tells them apart, across a field
    let n = tile_value(q.seed ^ 0xC0, (a.x + 40.0 + part) / 7.0, (y + part) / 6.4, 64) * 0.90 + tile_value(q.seed ^ 0xC1, (a.x + 40.0) / 2.0, y / 2.0, 64) * 0.10;
    let bare = a.face == 0 && y > 14.0 && a.x.abs() < 5.0 && matches!(a.part, Part::Torso);
    let i = if bare { i } else if n > 0.555 { of(q.t.second).lit(if (a.x * 2.0).floor() as i32 % 3 == 0 { -0.4 } else { 0.2 }) } else if n > 0.54 { of(q.t.second.mix(q.t.shell, 0.45)) } else { i };
    // and this goes over everything, as high as the gate
    let mud = match a.part { Part::Leg(_) => ((y - 6.0) / 9.0).max(0.0), Part::Arm(_) => ((y - 15.0) / 9.0).max(0.0), Part::Torso if a.face == 2 => ((y - 14.0) / 16.0).max(0.0), _ => 0.0 };
    let m = blots(q, a, 1.6, 2.4, 0x3D);
    if m < mud * 0.86 { return Ink::new(Rgb::hex(if m < mud * 0.55 { 0x54402A } else { 0x7A6242 }), Stuff::Cloth).lit(if m < mud * 0.3 { -0.8 } else { 0.0 }) }
    sheen(a, i, 0.5)
}
pub fn bronwen_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Head || x >= 20 || y >= 24 {
        return None;
    }
    let n = format!("{:03}", q.l.seed % 1000);
    let on = written(&n, (x - 4).div_euclid(1), y - 13) || (x - 10).pow(2) + (y - 4).pow(2) < 5;
    Some(if on { hx(0x1C1A18) } else if x == 0 || y == 0 || x == 19 || y == 23 { of(q.t.trim).lit(-1.6) } else { of(q.t.trim) })
}
pub fn bronwen(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if kept(k, 1) => {
            // through the ear, with the same pliers
            let hk = k.hk();
            let c = k.head(-8.9, 6.6, -2.6);
            k.hub(c + Vec3::new(0.35, 0.9, 0.1) * hk, Vec3::X, 0.62 * hk, 2.6 * hk, 8, Dab::Trim, Dab::Black, HEAD);
            let (r, up) = (Vec3::new(-0.86, -0.12, 0.50).normalize(), Vec3::new(-0.14, 0.98, 0.0).normalize());
            let m = c + Vec3::new(-0.35, -0.85, 0.0) * hk;
            card(k, m, r, up, (3.1 * hk, 3.7 * hk), [0.0, 0.0, 10.0, 12.0], HEAD);
            let uv = k.dab(Dab::Trim);
            let (x, y) = (r * 1.55 * hk, up * 1.85 * hk);
            let b = x.cross(y).normalize() * -0.10 * hk;
            k.flat([m + x + y + b, m - x + y + b, m - x - y + b, m + x - y + b], [uv; 4], b, HEAD, WHITE);
        }
        Seat::Torso => {
            if !k.clad.chest && kept(k, 2) {
                // they were all given one
                let r = k.s.neck_r;
                let c = throat(k, 0.10);
                k.hull(c, Quat::IDENTITY, &[[0.34 * u, r * 1.22, r * 1.20, 0.0, 0.0], [-0.34 * u, r * 1.40, r * 1.36, 0.0, 0.0]], 0.54, Dab::Rust, &|_| CHEST);
                let b = front(k, 0.0, 1.35, 0.55);
                k.cone(b + Vec3::Y * 0.42 * u, b - Vec3::Y * 0.62 * u, 0.40 * u, 0.72 * u, 6, Dab::Joint, Dab::Black, CHEST);
                k.ball(b - Vec3::Y * 0.72 * u, Vec3::splat(0.22 * u), Dab::JointDark, CHEST);
                k.hub(b + Vec3::Y * 0.52 * u, Vec3::X, 0.20 * u, 0.22 * u, 6, Dab::JointDark, Dab::JointDark, CHEST);
            }
            if !k.clad.chest && !k.clad.hips {
                // baler twine: it holds up most of the farm
                let q = cut(k.s.torso(11.4), 11.4);
                for (y, t) in [(0.30f32, 0.06f32), (-0.24, 0.09)] {
                    k.band(&crate::body::shape::Sec { y: q.y + y * u, ..q }, t * u, 0.32 * u, Dab::Own, W::one(B::Spine));
                }
                let c = Vec3::new(1.2 * u, q.y, -q.hf - 0.30 * u);
                k.block(c, Vec3::new(0.76, 0.80, 0.5) * u, rz(20.0), 0.16 * u, Dab::Own, W::one(B::Spine));
                for (x, l) in [(0.5f32, 3.0f32), (-0.3, 2.3)] {
                    let p = [c, c + Vec3::new(x * 0.5, -l * 0.45, -0.42) * u, c + Vec3::new(x, -l, -0.36) * u];
                    k.hose(&p, 0.12 * u, Dab::Own, &|t| if t < 0.3 { W::one(B::Spine) } else { PELVIS });
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 20: was a dummy in a fur shop

pub static SABLE_CUTS: Cuts = Cuts {
    // the seams of a dress form, in the thread it was sewn with
    ribs: &[&[(0.0, 0.7), (0.0, 9.7)], &[(1.5, 0.9), (0.92, 4.6), (0.62, 9.7)], &[(3.0, 3.8), (3.0, 9.7)], &[(3.0, 4.6), (1.5, 4.6), (0.0, 4.6)], &[(6.0, 0.7), (6.0, 9.7)], &[(4.6, 1.2), (5.2, 9.7)]],
    hips: &[&[(0.0, 12.4), (0.0, 18.8)], &[(0.62, 12.4), (0.92, 18.6)], &[(3.0, 12.4), (3.0, 17.8)], &[(5.2, 12.4), (4.8, 18.3)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-3.0, 1.6), (-3.0, 8.6)], &[(3.0, 1.6), (3.0, 8.6)]],
    leg: &[&[(0.0, 1.4), (0.0, 11.3)], &[(3.0, 1.4), (3.0, 11.3)], &[(-3.0, 1.4), (-3.0, 11.3)]],
    wide: 0.11, dab: Dab::Trim,
};
pub fn sable_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (px, py) = ((a.x * 2.0 + 100.0).floor() as i64, (a.y * 2.0).floor() as i64);
    let h = hash01(q.seed ^ 0xF10C, &[px, py]);
    let wood = Ink::new(q.t.second, Stuff::Timber);
    match a.part {
        // arms and legs she had made later, by somebody who did chairs
        Part::Arm(_) if a.y > 9.5 => if a.y > 18.0 { Ink::new(q.t.joint, Stuff::Metal) } else { wood },
        Part::Leg(_) if a.y > 12.5 => if (13.4..14.0).contains(&a.y) || (23.4..24.0).contains(&a.y) { Ink::new(q.t.joint, Stuff::Metal) } else { wood },
        Part::Neck => wood.lit(0.5),
        Part::Head => wood.lit(-0.6),
        _ => {
            // flock: it is darker one way than the other, and one can see where a hand has gone over it
            let nap = tile_value(q.seed ^ 0x4A9, (a.x + 40.0) / 5.0, a.y / 3.4, 64);
            let i = Ink { s: Stuff::Cloth, ..i }.lit((h - 0.5) * 1.1 + if nap > 0.60 { 1.3 } else if nap < 0.34 { -0.9 } else { 0.0 });
            // worn to the back, where coats hung from it
            let bald = match a.part { Part::Torso => (1.0 - a.y / 2.2).max(0.0) * 0.5, Part::Arm(_) => (1.0 - a.y / 2.0).max(0.0) * 0.4, _ => 0.0 };
            if bald > 0.0 && blots(q, a, 1.8, 1.2, 0xF0) < bald { Ink { c: Rgb::hex(0x8A7258), ..i } } else { i }
        }
    }
}
/// Inches, and a label.
pub fn sable_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso {
        return None;
    }
    if y < 8 {
        // (it runs along: a long mark at every inch and a short one between, and every third has its figure)
        let i = x.rem_euclid(5);
        let on = i == 0 && y < 5 || i == 2 && y < 3;
        let dot = x.rem_euclid(15) == 8 && (4..7).contains(&y) || x.rem_euclid(15) == 9 && (y == 4 || y == 6);
        return Some(Ink::new(Rgb::hex(if on || dot { 0x2A2420 } else if y == 0 || y == 7 { 0xB89620 } else { 0xE2C23C }), Stuff::Cloth));
    }
    if (10..24).contains(&y) && x < 30 {
        let on = written("MARTEN", x - 4, y - 11) || written("38", x - 11, y - 18);
        return Some(Ink::new(Rgb::hex(if on { 0x6A2028 } else if x == 0 || x == 29 || y == 10 || y == 23 { 0xB8A078 } else { 0xE8DCC0 }), Stuff::Cloth));
    }
    let _ = q;
    None
}
pub fn sable(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso if !k.clad.chest => {
            // the tape, round her neck and down in front: it is the only thing she has never lent
            for (s, end) in [(1.0f32, 9.4f32), (-1.0, 7.4)] {
                let mut p: Vec<(Vec3, Vec3)> = vec![];
                let r = k.s.neck_r;
                for t in [PI, 2.3, 1.6, 1.05] {
                    p.push((throat(k, 0.10 - 0.12 * (PI - t)) + Vec3::new(s * t.sin() * r * 1.30, 0.0, -t.cos() * r * 1.34), Vec3::Y * 0.62 + Vec3::new(s * t.sin(), 0.0, -t.cos()) * 0.78));
                }
                let n = 7;
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let (c, o) = skin(k, -s * (1.05 - 0.55 * t + 0.10 * (t * 5.0).sin()), 1.0 + (end - 1.0) * t);
                    p.push((c + o * (0.12 + 0.10 * t) * u, o));
                }
                let long: f32 = p.windows(2).map(|w| (w[1].0 - w[0].0).length()).sum();
                let (mut gone, half) = (0.0, 0.40 * u);
                let (ox, oy, ..) = kit::sheet(k.seat);
                for w in p.windows(2) {
                    let step = (w[1].0 - w[0].0).length();
                    let d = (w[1].0 - w[0].0).normalize_or(Vec3::NEG_Y);
                    let x = |o: Vec3| d.cross(o).normalize_or(Vec3::X) * half;
                    let (u0, u1) = (gone / long * 58.0, (gone + step) / long * 58.0);
                    gone += step;
                    let uv = |a: f32, b: f32| Vec2::new(ox as f32 + a * 0.5 * 2.0 * 0.5 + 0.1, oy as f32 + b);
                    let (a, b) = (x(w[0].1), x(w[1].1));
                    k.flat([w[0].0 - a, w[0].0 + a, w[1].0 + b, w[1].0 - b], [uv(u0, 0.05), uv(u0, 3.9), uv(u1, 3.9), uv(u1, 0.05)], w[0].1 + w[1].1, CHEST, WHITE);
                }
                let (c, o) = *p.last().expect("it has an end");
                k.plate(c, Vec3::new(0.86, 0.26, 0.14) * u, facing(Vec3::Y, o), Dab::Joint, CHEST);
            }
            // the size she is, and whose she was
            let (c, n) = skin(k, 6.0, 2.6);
            card(k, c + n * 0.06 * u, Vec3::X, Vec3::Y, (3.4 * u, 1.65 * u), [0.0, 5.0, 15.0, 7.0], CHEST);
            // where the pole came out of the top of her, before there was a head
            let r = k.s.neck_r;
            let c = throat(k, 0.0);
            k.lathe(c, Quat::IDENTITY, &[(0.66 * u, r * 0.98), (0.44 * u, r * 1.20), (0.26 * u, r * 1.06), (0.06 * u, r * 1.40), (-0.30 * u, r * 1.44)], 12, Dab::Second, CHEST);
        }
        _ => {}
    }
    match k.seat {
        Seat::Torso if !k.clad.hips && !k.clad.skirt && kept(k, 1) => {
            // reels, and a pair of scissors that nobody else may use for paper
            let (a, b) = (skin(k, -1.35, 13.4), skin(k, -2.35, 13.6));
            for (i, d) in [Dab::Trim, Dab::ShellLight, Dab::Own].into_iter().enumerate() {
                let t = i as f32 * 0.5;
                let n = a.1.lerp(b.1, t).normalize();
                let c = a.0.lerp(b.0, t) + n * 0.62 * u;
                k.hub(c, Vec3::Y, 0.36 * u, 1.05 * u, 8, d, d, PELVIS);
                for y in [0.58f32, -0.58] {
                    k.hub(c + Vec3::Y * y * u, Vec3::Y, 0.52 * u, 0.14 * u, 10, Dab::Second, Dab::Second, PELVIS);
                }
            }
            let (c, n) = skin(k, 1.8, 14.2);
            let q = facing(Vec3::new(0.10, 1.0, 0.0), n);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            for s in [1.0f32, -1.0] {
                k.plate(at(s * 0.12, -1.7, 0.34), Vec3::new(0.24, 2.9, 0.09) * u, q * rz(s * 3.0), Dab::Joint, PELVIS);
                let v: Vec<Vec3> = (0..8).map(|i| { let t = i as f32 / 8.0 * TAU; at(s * 0.52 + t.sin() * 0.42, 0.55 + t.cos() * 0.56, 0.36) }).collect();
                rail(k, &v, 0.10 * u, Dab::Black, PELVIS, true);
            }
            k.hub(at(0.0, -0.25, 0.38), n, 0.18 * u, 0.24 * u, 8, Dab::Trim, Dab::Trim, PELVIS);
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmR && !k.clad.chest && k.clad.sleeve == 0 => {
            // she was stuffed once. It is still a good place for pins
            let [_, up, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(up));
            let seed = k.l.seed as u64;
            for i in 0..17i64 {
                let h = |j: i64| hash01(seed ^ 0x91, &[i, j]);
                if !kept(k, 30 + i) {
                    continue;
                }
                let (t, e) = (h(1) * TAU, 0.24 + 0.90 * h(2));
                let o = Vec3::new(t.sin() * e.sin() + side * 0.34, e.cos(), t.cos() * e.sin()).normalize();
                let a = l.shoulder + Vec3::new(side * 0.05, 0.10, 0.0) * u + o * 1.30 * u;
                let b = a + o * (0.62 + 0.55 * h(3)) * u;
                k.rod(a, b, 0.035 * u, Dab::Joint, w);
                let d = [Dab::Trim, Dab::Own, Dab::ShellLight, Dab::Glow, Dab::Rust][(h(4) * 5.0) as usize % 5];
                k.plate(b, Vec3::splat(0.24 * u), along(o), d, w);
            }
        }
        _ => {}
    }
}
pub fn nothing(k: &mut Kit) {
    let _ = (k, flush as usize, hemmed as usize, off as usize, panel as usize, shut as usize, badge as usize, Badge::None, along_limb as usize, RIBS, HIPS);
}
