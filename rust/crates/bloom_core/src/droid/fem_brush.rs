//! What `fem_art` and `fem_work` are done with: a few brushes for whatever is painted on a fembot, and pieces that more than one
//! of them has fitted to her: skirts, flaps, ruffs, petals, cards with writing on, and the places on her to put them.

use super::fem::*;
use super::kit::{self, *};
use super::shell::{written, Coat, Ink, Stuff};
use super::Seat;
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::skeleton::B;
use crate::color::Rgb;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};

pub fn hx(c: u32) -> Ink {
    Ink::new(Rgb::hex(c), Stuff::Enamel)
}
pub fn of(c: Rgb) -> Ink {
    Ink::new(c, Stuff::Enamel)
}
/// The light on something that has been sprayed and waxed: a streak down whatever faces her right, and a thinner one beside it.
pub fn sheen(a: &At, i: Ink, k: f32) -> Ink {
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
pub fn says(s: &str, x: f32, y: f32) -> bool {
    x >= 0.0 && y >= 0.0 && written(s, (x * 2.0) as i32, (y * 2.0) as i32)
}
/// Which texel of the torso's picture a corner of its cross-section is at (`fem::groove`), from the middle of the front.
pub fn texel(c: f32) -> f32 {
    const T: [f32; 7] = [0.0, 6.5, 7.5, 11.0, 14.5, 15.5, 22.0];
    let c = c.abs().min(6.0);
    let i = (c as usize).min(5);
    T[i] + (T[i + 1] - T[i]) * (c - i as f32)
}
/// How far down a line goes at so many texels from the middle of the front: so that what is painted ends under what is laid on
/// over the edge of it, and there are no steps to be seen.
pub fn under(line: &[(f32, f32)], x: f32) -> f32 {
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
pub fn beyond(line: &[(f32, f32)], y: f32) -> f32 {
    let i = line.windows(2).position(|w| y <= w[1].1).unwrap_or(line.len().saturating_sub(2));
    let (a, b) = (line[i], line[i + 1]);
    texel(a.0 + (b.0 - a.0) * ((y - a.1) / (b.1 - a.1).max(1e-3)).clamp(0.0, 1.0))
}
/// Piping, or a ribbon, along a line on both sides of her body, standing a little off it.
pub fn piping(k: &mut Kit, line: &[(f32, f32)], wide: f32, d: Dab, out: f32) {
    let o = out * k.k;
    let u = k.k;
    grooves(k, Part::Torso, line, wide * u, d, &|q, r| { let q = cut(q, r); crate::body::shape::Sec { hw: q.hw + o, hf: q.hf + o, hb: q.hb + o, ..q } });
}
/// A place on her trunk, said as the lines are (`fem::groove`): where it is, and which way it looks.
pub fn skin(k: &Kit, c: f32, r: f32) -> (Vec3, Vec3) {
    let at = |c: f32, r: f32| { let v = cut(k.s.torso(r), r).ring(0.0); let i = (c + 1.0).rem_euclid(12.0); v[(i as usize) % 12].lerp(v[(i as usize + 1) % 12], i.fract()) };
    let p = at(c, r);
    let n = (at(c + 0.05, r) - at(c - 0.05, r)).cross(at(c, r + 0.1) - at(c, r - 0.1)).normalize_or(Vec3::NEG_Z);
    (p, if n.dot(Vec3::new(p.x, 0.0, p.z)) < 0.0 { -n } else { n })
}
/// The same, said in texels round from the middle of the front of her: more than nought is toward their left.
pub fn round(k: &Kit, s: f32, r: f32) -> (Vec3, Vec3) {
    let v = cut(k.s.torso(r), r).ring(0.0);
    let (mut left, mut c) = (s.abs() * k.k, 0.0f32);
    for i in 0..6 {
        let e = if s < 0.0 { [v[(13 - i) % 12], v[(12 - i) % 12]] } else { [v[1 + i], v[(2 + i) % 12]] };
        let long = (e[1] - e[0]).length().max(1e-4);
        c += (left / long).min(1.0);
        left -= long;
        if left <= 0.0 { break }
    }
    skin(k, c * s.signum(), r)
}
/// A skirt, or some of one: rubber, cast over her hips from one corner of them to another and let hang so far below them. Her
/// legs push it before them.
#[allow(clippy::too_many_arguments)]
pub fn skirt(k: &mut Kit, (c0, c1): (f32, f32), from: f32, drop: f32, flare: f32, out: f32, [face, lining]: [Dab; 2], hem: Option<Dab>) {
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
            // (whatever hangs over a thigh goes where the thigh goes, or it would come through)
            let r = (0.5 + p.x / (3.0 * u)).clamp(0.0, 1.0);
            let s = 1.0 - (1.0 - g).powf(2.4);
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
pub fn petal(k: &mut Kit, root: Vec3, dir: Vec3, up: Vec3, long: f32, wide: f32, fold: f32, uv: Vec2, [dark, light]: [u8; 2], w: W) {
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
pub fn dyed(down: f32) -> Vec2 {
    let (x, y) = crate::body::paint::Layer::Bottom.at();
    let h = crate::body::paint::HAIR;
    Vec2::new((x + h.0) as f32 + 4.0, (y + h.1) as f32 + 0.6 + down)
}
/// Noise in squares, 0..1: whatever has got on her, and has an edge.
pub fn blots(q: &Coat, a: &At, w: f32, h: f32, k: u64) -> f32 {
    let (x, y) = (a.x + 40.0, a.y);
    tile_value(q.seed ^ k, x / w, y / h, 64) * 0.86 + hash01(q.seed ^ k, &[(x * 2.0) as i64, (y * 2.0) as i64]) * 0.14
}

/// At a grade of 1 and 2 she has lost some of it: the same things, every time she is looked at.
pub fn kept(k: &Kit, n: i64) -> bool {
    hash01(k.l.seed as u64 ^ 0x4E97, &[n]) < match k.l.grade { 0 | 1 => 0.34, 2 => 0.72, _ => 1.0 }
}
/// How much further down a hat sits when there is no hair left under it, in thirteenths of the head.
pub fn sunk(k: &Kit) -> f32 {
    if k.l.grade < 2 { 1.0 } else { 0.0 }
}
/// Is this a head, and nothing else?
pub fn alone(k: &Kit) -> bool {
    k.s.hip == 0.0
}
/// On the front of her, so far to her right, at a row, and so far off it; and on the back.
pub fn front(k: &Kit, x: f32, r: f32, z: f32) -> Vec3 {
    let q = k.s.torso(r);
    Vec3::new(x * k.k, q.y, -q.hf - z * k.k)
}
pub fn rear(k: &Kit, x: f32, r: f32, z: f32) -> Vec3 {
    let q = k.s.torso(r);
    Vec3::new(x * k.k, q.y, q.hb + z * k.k)
}
/// A place on the front of her to screw something to: its middle, and the way it lies there.
pub fn seat(k: &Kit, x: f32, r0: f32, r1: f32) -> (Vec3, Quat) {
    let (a, b) = (front(k, x, r0, 0.0), front(k, x, r1, 0.0));
    let up = (a - b).normalize_or(Vec3::Y);
    ((a + b) * 0.5, facing(up, Vec3::NEG_Z))
}
/// The outer side of a limb at a row: where that is, `fore` texels nearer the front than the middle of it.
pub fn beside(k: &Kit, r: f32, fore: f32, out: f32) -> Vec3 {
    let side = k.side();
    let q = if k.seat.leg() { leg_cut(k.s.leg(side, r), r) } else { arm_cut(k.s.arm(side, r), r) };
    Vec3::new(q.cx + side * (q.hw + out * k.k), q.y, (q.hb - q.hf) * 0.5 - fore * k.k)
}
/// Which way one reads on the outside of a limb, or of anything else that is on that side of her.
pub fn reads(side: f32) -> Vec3 {
    Vec3::new(0.0, 0.0, -side)
}
/// A piece of the part's own sheet, `r` its corner and its size there in texels, laid on four places: upper left, upper right,
/// lower right, lower left, as whoever looks at it from `out` sees them.
pub fn picture(k: &mut Kit, p: [Vec3; 4], r: [f32; 4], out: Vec3, w: W) {
    let (x, y, ..) = kit::sheet(k.seat);
    let (x, y) = (x as f32 + r[0] + 0.02, y as f32 + r[1] + 0.02);
    let (wide, high) = (r[2] - 0.04, r[3] - 0.04);
    k.flat(p, [Vec2::new(x, y), Vec2::new(x + wide, y), Vec2::new(x + wide, y + high), Vec2::new(x, y + high)], out, w, WHITE);
}
/// The same on something flat: its middle, which way one reads along it, and its size.
pub fn card(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, (wide, high): (f32, f32), r: [f32; 4], w: W) {
    let (x, y) = (right.normalize_or(Vec3::X) * wide * 0.5, up.normalize_or(Vec3::Y) * high * 0.5);
    picture(k, [c - x + y, c + x + y, c + x - y, c - x - y], r, x.cross(y), w);
}
/// A rod along some places.
pub fn rail(k: &mut Kit, p: &[Vec3], r: f32, d: Dab, w: W, closed: bool) {
    let n = p.len();
    for i in 0..if closed { n } else { n - 1 } {
        k.rod(p[i], p[(i + 1) % n], r, d, w);
    }
}
/// Something cut from a sheet that hangs: along places down the middle of it, each with how wide it is there, half; which way
/// its face looks, how thick it is, and what carries it at each of them.
pub fn flap(k: &mut Kit, p: &[(Vec3, f32)], out: Vec3, thick: f32, [face, back]: [Dab; 2], w: &dyn Fn(usize) -> W) {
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
pub fn ruff(k: &mut Kit, c: Vec3, (a0, a1): (f32, f32), n: usize, low: [f32; 3], top: &dyn Fn(f32) -> [f32; 3], thick: f32, [out, inn]: [Dab; 2], w: W) {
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
pub fn throat(k: &Kit, y: f32) -> Vec3 {
    Vec3::new(0.0, k.s.shoulder + y * k.k, 0.35 * k.k)
}
/// Whatever was laid on since `from`, coloured from a dab in place of what it was coloured from.
pub fn recolour(k: &mut Kit, from: usize, d: Dab) {
    let uv = k.dab(d);
    for v in &mut k.b.v[from..] {
        v.uv = uv + Vec2::new((v.uv.x * 0.73).rem_euclid(6.4), (v.uv.y * 0.61).rem_euclid(6.4));
    }
}
/// Whatever somebody had to hand, round a tail of hair: where, how thick, and what from.
pub fn tie(k: &mut Kit, at: [f32; 3], along: Vec3, r: f32, d: Dab, w: W) {
    let (c, hk) = (k.head(at[0], at[1], at[2]), k.hk());
    k.collar(c, along, r * hk, 0.62 * hk, d, w);
}
pub const HEAD: W = W([(B::Head as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
pub const CHEST: W = W([(B::Chest as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
pub const PELVIS: W = W([(B::Pelvis as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);

