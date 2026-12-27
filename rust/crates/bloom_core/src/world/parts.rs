//! A piece of somebody, as a thing.
//!
//! What an arm looks like that nobody is using is worked out where whole bodies are drawn (`droid::form::loose`). This is the
//! rest of it: its picture in a square of the bag, how low it really lies, how it hangs on a peg, how one takes hold of it, and
//! how much of what has been painted there is any use for. All of it goes by the box it fills, hanging as it does on a body with
//! the middle of it at nought, and so it is right for whatever anybody may yet draw.

use super::berths;
use super::things::outline;
use crate::body::mesh::Surf;
use crate::color::Canvas;
use crate::droid::form::Loose;
use crate::droid::{Lump, Seat};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

// ------------------------------------------------------------------ its picture

/// How it is turned in a picture so wide and so high: from in front and a little from one side, and what is a good deal longer
/// than it is broad across the corner of a square, or along anything wider.
pub fn posed(size: Vec3, w: i32, h: i32) -> Mat3 {
    use std::f32::consts::PI;
    let long = size.y > 1.7 * size.x.max(size.z);
    let roll = match (long, w < h * 3 / 2) { (false, _) => 0.0, (true, true) => -44.0f32, (true, false) => -86.0 };
    // (the side of an arm says more than the front of it)
    Mat3::from_rotation_z(roll.to_radians()) * Mat3::from_rotation_x(if long { 0.06 } else { 0.16 }) * Mat3::from_rotation_y(PI - if long { 0.85 } else { 0.55 })
}

struct Easel {
    c: Canvas,
    z: Vec<f32>,
}
impl Easel {
    /// One triangle, `p` in points of the picture and the third how far off: whatever `shade` says there is at each.
    fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3], shade: impl Fn(Vec2) -> Option<[u8; 4]>) {
        let (w, h) = (self.c.w, self.c.h);
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
        if area.abs() < 1e-6 {
            return;
        }
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in (lo.y.floor().max(0.0) as i32)..=(hi.y.ceil().min(h as f32 - 1.0) as i32) {
            for x in (lo.x.floor().max(0.0) as i32)..=(hi.x.ceil().min(w as f32 - 1.0) as i32) {
                let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let k = |a: Vec3, b: Vec3| ((b.x - a.x) * (q.y - a.y) - (q.x - a.x) * (b.y - a.y)) / area;
                let (a, b, c) = (k(p[1], p[2]), k(p[2], p[0]), k(p[0], p[1]));
                if a < -1e-4 || b < -1e-4 || c < -1e-4 {
                    continue;
                }
                let (z, i) = (p[0].z * a + p[1].z * b + p[2].z * c, (y * w + x) as usize);
                if z >= self.z[i] {
                    continue;
                }
                if let Some(px) = shade(uv[0] * a + uv[1] * b + uv[2] * c) {
                    (self.z[i], self.c.px[i]) = (z, px);
                }
            }
        }
    }
}

/// A picture of it, as large as it will go in so many points across and down. It is drawn twice as large and brought down, or
/// a cable would be a row of teeth.
pub fn drawn(q: &Loose, w: i32, h: i32) -> Canvas {
    const K: i32 = 2;
    let (bw, bh) = (w * K, h * K);
    let m = posed(q.hi - q.lo, w, h);
    let mut e = Easel { c: Canvas::new(bw, bh), z: vec![f32::MAX; (bw * bh) as usize] };
    // what there is of it, seen from there
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let turned = |s: &Surf| -> Vec<Vec3> { s.pos.iter().map(|p| m * Vec3::from(*p)).collect() };
    let (body, face) = (turned(&q.body), turned(&q.face));
    for p in body.iter().chain(&face) {
        (lo, hi) = (lo.min(*p), hi.max(*p));
    }
    let span = hi - lo;
    if !(span.x > 0.0 && span.y > 0.0) {
        return Canvas::new(w, h);
    }
    let rim = 1.6 * K as f32;
    let k = ((bw as f32 - 2.0 * rim) / span.x).min((bh as f32 - 2.0 * rim) / span.y);
    let mid = (lo + hi) * 0.5;
    let sun = Vec3::new(-0.35, 0.8, 0.6).normalize();
    for (s, pos, paint) in [(&q.body, &body, &q.atlas), (&q.face, &face, &q.mien)] {
        for t in s.idx.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| pos[t[i] as usize]);
            let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
            let n = if n.z < 0.0 { -n } else { n };
            let light = 0.64 + 0.42 * n.dot(sun).max(0.0) + 0.06 * n.y;
            let p = v.map(|v| { let v = (v - mid) * k; Vec3::new(bw as f32 * 0.5 + v.x, bh as f32 * 0.5 - v.y, -v.z) });
            e.tri(p, [0, 1, 2].map(|i| Vec2::from(s.uv[t[i] as usize])), |uv| {
                let c = paint.get(((uv.x * paint.w as f32) as i32).clamp(0, paint.w - 1), ((uv.y * paint.h as f32) as i32).clamp(0, paint.h - 1));
                // (holes are holes, and what shines shines: `person.gdshader`)
                let light = match c[3] { 0..=127 => return None, 230..=251 => 1.2, 204..=229 => light.max(0.95), _ => light };
                Some([(c[0] as f32 * light).min(255.0) as u8, (c[1] as f32 * light).min(255.0) as u8, (c[2] as f32 * light).min(255.0) as u8, 255])
            });
        }
    }
    let mut out = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (mut sum, mut n) = ([0u32; 3], 0);
            for i in 0..K * K {
                let p = e.c.get(x * K + i % K, y * K + i / K);
                if p[3] > 0 {
                    n += 1;
                    (0..3).for_each(|t| sum[t] += p[t] as u32);
                }
            }
            if n * 2 >= (K * K) as u32 {
                out.put(x, y, [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
            }
        }
    }
    outline(&mut out);
    out
}

/// As much of what is painted for a whole body as a mesh has any use for; and the mesh is told where everything has gone. (A head
/// by itself uses a quarter of it, an arm less, and there may be a hundred of them in one yard.) Nothing, if there is little to
/// be saved.
pub fn cropped(sheet: &Canvas, s: &mut Surf) -> Option<Canvas> {
    // (smaller pictures are made of it, and those run over an edge that is not a whole tile)
    const TILE: i32 = 8;
    // (whatever is narrower than that is taken for a face: `person.gdshader`)
    const LEAST: i32 = 128;
    if s.uv.is_empty() {
        return None;
    }
    let all = Vec2::new(sheet.w as f32, sheet.h as f32);
    let (lo, hi) = s.uv.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), uv| { let p = Vec2::from(*uv) * all; (a.min(p), b.max(p)) });
    let cut = |lo: f32, hi: f32, all: i32| {
        let (a, b) = (((lo.floor() as i32 - TILE).max(0)) / TILE * TILE, ((hi.ceil() as i32 + 2 * TILE - 1) / TILE * TILE).min(all));
        let wide = (b - a).max(LEAST).min(all);
        (a.min(all - wide), wide)
    };
    let ((x0, w), (y0, h)) = (cut(lo.x, hi.x, sheet.w), cut(lo.y, hi.y, sheet.h));
    if w * h * 10 > sheet.w * sheet.h * 7 {
        return None;
    }
    let mut out = Canvas::new(w, h);
    for y in 0..h {
        let (a, b) = (((y0 + y) * sheet.w + x0) as usize, (y * w) as usize);
        out.px[b..b + w as usize].copy_from_slice(&sheet.px[a..a + w as usize]);
    }
    let (from, size) = (Vec2::new(x0 as f32, y0 as f32), Vec2::new(w as f32, h as f32));
    for uv in &mut s.uv {
        *uv = ((Vec2::from(*uv) * all - from) / size).into();
    }
    Some(out)
}

// ------------------------------------------------------------------ where it is

fn corners(lo: Vec3, hi: Vec3) -> impl Iterator<Item = Vec3> {
    (0..8).map(move |i| Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z }))
}

/// How something lies goes by a table of sizes (`Lump::bulk`), for that is asked many times a second. Once it has been drawn one
/// knows how large it is to the thickness of its paint: as low as that, then, over a ground at such a height.
pub fn settled(at: &Affine3A, lo: Vec3, hi: Vec3, ground: f32) -> Affine3A {
    let low = corners(lo, hi).map(|p| at.transform_point3(p).y).fold(f32::MAX, f32::min);
    Affine3A::from_translation(Vec3::Y * (ground + 0.004 - low)) * *at
}

/// How it hangs on a peg of a rack, from its own space to that of the furniture, metres: by its first joint, straight down, and
/// its front to the room.
pub fn hung(kind: u16, peg: u8, hi: Vec3) -> Affine3A {
    // (a socket is a hand's breadth under the top of whatever goes into it, and the hook goes through that)
    berths::peg_at(kind, peg) * Affine3A::from_translation(Vec3::Y * (0.02 - hi.y))
}

/// What hangs on one piece of furniture, out of all there is to hang up anywhere (`prop`, `peg` and what it is): one thing on a peg, and
/// nothing on a peg that is not there. Whatever comes too late for its peg stays in the box, and is not to be seen.
pub fn on_pegs<'a>(kind: u16, prop: u32, all: impl Iterator<Item = (u32, u8, &'a Lump)>) -> Vec<(u8, Lump)> {
    let mut v: Vec<(u8, Lump)> = vec![];
    for (_, peg, l) in all.filter(|q| q.0 == prop) {
        if (peg as usize) < berths::pegs(kind) && v.iter().all(|(i, _)| *i != peg) {
            v.push((peg, *l));
        }
    }
    v
}

/// Does it take both hands? What is a body or a head, what weighs as much as a sack of flour, and what no hand goes round.
pub fn both_hands(l: &Lump) -> bool {
    let (lo, hi) = l.bulk();
    let size = hi - lo;
    matches!(l.seat(), Seat::Head | Seat::Torso) || l.mass() > 11.0 || size.x.min(size.z) > 0.24
}
/// In one fist: from its own space, metres, to that of somebody's hand (`Animator::grip`), texels. An arm is held by the end that
/// was in the shoulder, and its hand is uppermost; a leg by the ankle.
pub fn in_fist(seat: Seat, lo: Vec3, hi: Vec3) -> Affine3A {
    let long = hi.y - lo.y;
    // along the thumb, as anything is that one holds upright
    let up = Affine3A::from_quat(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)) * Affine3A::from_scale(Vec3::splat(32.0));
    if seat.leg() {
        up * Affine3A::from_translation(Vec3::Y * -(lo.y + 0.17 * long))
    } else {
        up * Affine3A::from_quat(Quat::from_rotation_x(std::f32::consts::PI)) * Affine3A::from_translation(Vec3::Y * -(hi.y - 0.20 * long))
    }
}
/// Between two hands, the left one at `a` and the right at `b`: a body or an empty head upright, and looking at whoever has it (who
/// is at `eye`); anything long along the line from the one to the other. All in one space, whatever that is measured in: `k` is
/// how much of it goes to the metre.
pub fn in_both(seat: Seat, a: Vec3, b: Vec3, eye: Vec3, k: f32) -> Affine3A {
    let mid = (a + b) * 0.5;
    let size = Affine3A::from_scale(Vec3::splat(k));
    let to = eye - mid;
    let z = -Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z);
    let q = if matches!(seat, Seat::Head | Seat::Torso) {
        Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(z).normalize_or(Vec3::X), Vec3::Y, z))
    } else {
        // the end that was fitted to somebody in the right hand, and the outside of it toward one
        let y = (b - a).normalize_or(Vec3::X);
        let z = (z - y * z.dot(y)).normalize_or(Vec3::Z);
        Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
    };
    Affine3A::from_rotation_translation(q, mid) * size
}

#[cfg(test)]
mod tests {
    use super::super::props::{p, DEFS};
    use super::*;
    use crate::droid::form::loose;
    use crate::droid::{book, Class, Droid, Limb};
    use crate::rng::Rng;

    /// One of each: a head, a body with nothing on it and one with everything, an arm and a leg, of every class that has them.
    fn some() -> Vec<Lump> {
        let mut r = Rng::new(6);
        let mut v = vec![];
        for c in Class::ALL {
            let mut d = Droid::new(c, r.below(book::models(c).len()) as u8, &mut r);
            v.extend(Seat::ALL.iter().filter_map(|s| d.limb(*s)).map(|l| Lump::from(*l)));
            v.extend(d.take(Seat::Torso));
        }
        v
    }

    /// There is a picture of each, it fills its square one way or the other, and no two look the same.
    #[test]
    fn a_picture_of_everything() {
        let mut had = std::collections::BTreeSet::new();
        for l in some() {
            let q = loose(&l);
            for (w, h) in [(64, 64), (240, 90)] {
                let c = drawn(&q, w, h);
                let on = |x: i32, y: i32| c.get(x, y)[3] > 0;
                let (cols, rows) = ((0..w).filter(|x| (0..h).any(|y| on(*x, y))).count() as i32, (0..h).filter(|y| (0..w).any(|x| on(x, *y))).count() as i32);
                assert!(cols > w - 6 || rows > h - 6, "{}: {cols} by {rows} of {w} by {h}", l.label());
                let full = c.px.iter().filter(|p| p[3] > 0).count() as i32;
                assert!(full * 9 > cols * rows, "{}: hardly anything of it is there", l.label());
                assert!(had.insert(c.px.clone()), "{} looks like another", l.label());
            }
        }
    }

    /// Only what it uses is kept of the painting, and it looks no different for that.
    #[test]
    fn nobody_carries_a_whole_wardrobe_about() {
        let (mut was, mut is) = (0, 0);
        for l in some() {
            let mut q = loose(&l);
            let before = drawn(&q, 96, 96);
            was += q.atlas.px.len();
            if let Some(c) = cropped(&q.atlas, &mut q.body) {
                assert!(c.w >= 128 && c.w % 8 == 0 && c.h % 8 == 0);
                q.atlas = c;
            }
            is += q.atlas.px.len();
            assert!(q.body.uv.iter().all(|uv| uv.iter().all(|v| (-1e-3..=1.001).contains(v))), "{}", l.label());
            let after = drawn(&q, 96, 96);
            let off = before.px.iter().zip(&after.px).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 24)).count();
            assert!(off < 40, "{}: {off} points of it have changed", l.label());
        }
        assert!(is * 10 < was * 6, "{is} of {was}");
    }

    /// Every peg has one thing on it at most, and each thing one peg, however many are to be hung up and wherever they say they belong.
    #[test]
    fn nothing_hangs_twice() {
        let mut r = Rng::new(9);
        let arms: Vec<Lump> = (0..40).map(|i| Lump::from(Limb::new(Class::ALL[i % 5], 0, Seat::ArmL, i as u32))).collect();
        for kind in [p::ARM_RACK, p::LEG_RACK, p::TRUNK_RAIL, p::HEAD_SHELF] {
            let n = berths::pegs(kind);
            let all: Vec<(u32, u8, &Lump)> = arms.iter().map(|l| (r.below(3) as u32, r.below(n + 4) as u8, l)).collect();
            let mut had = std::collections::BTreeSet::new();
            let mut up = 0;
            for prop in 0..3 {
                let v = on_pegs(kind, prop, all.iter().copied());
                let pegs: std::collections::BTreeSet<u8> = v.iter().map(|q| q.0).collect();
                assert!(pegs.len() == v.len() && pegs.iter().all(|i| (*i as usize) < n));
                assert!(v.iter().all(|q| had.insert(q.1.limb.seed)), "the same arm on two pegs");
                // whatever could hang does: a peg somebody asked for is not empty
                assert!(all.iter().filter(|q| q.0 == prop && (q.1 as usize) < n).all(|q| pegs.contains(&q.1)));
                up += v.len();
            }
            assert!(up <= arms.len() && (up > 0) == (n > 0), "{}: {up}", DEFS[kind as usize].name);
        }
    }

    /// It lies on the ground and not in it, whatever the table said; it hangs from the peg, and under it; and it is held where
    /// there is something to take hold of.
    #[test]
    fn it_lies_hangs_and_is_held() {
        for l in some() {
            let q = loose(&l);
            for at in [Affine3A::from_translation(Vec3::new(3.0, 70.0, 2.0)), Affine3A::from_rotation_translation(Quat::from_rotation_z(1.57), Vec3::new(0.0, 64.3, 0.0))] {
                let m = settled(&at, q.lo, q.hi, 64.0);
                let low = q.body.pos.iter().map(|p| m.transform_point3(Vec3::from(*p)).y).fold(f32::MAX, f32::min);
                assert!((63.999..64.05).contains(&low), "{} at {low}", l.label());
            }
            for k in [p::ARM_RACK, p::LEG_RACK, p::TRUNK_RAIL] {
                if berths::hangs(k).is_none_or(|s| s.kind() != l.seat().kind()) {
                    continue;
                }
                for i in 0..berths::pegs(k) as u8 {
                    let (m, peg) = (hung(k, i, q.hi), berths::peg_at(k, i).translation);
                    let top = m.transform_point3(Vec3::new(0.0, q.hi.y, 0.0));
                    assert!((top.y - peg.y - 0.02).abs() < 1e-3 && (top - Vec3::from(peg)).length() < 0.05, "{} on the {}", l.label(), DEFS[k as usize].name);
                }
            }
            if !both_hands(&l) {
                let m = in_fist(l.seat(), q.lo, q.hi);
                let ends = [m.transform_point3(Vec3::Y * q.lo.y), m.transform_point3(Vec3::Y * q.hi.y)];
                // (forward along the thumb is -z in a hand)
                let (near, far) = (ends[0].z.max(ends[1].z), ends[0].z.min(ends[1].z));
                assert!(near > 0.0 && near < 8.0 && far < -8.0, "{}: {ends:?}", l.label());
            }
            let m = in_both(l.seat(), Vec3::new(-0.2, 1.1, -0.5), Vec3::new(0.2, 1.1, -0.5), Vec3::new(0.0, 1.6, 0.0), 1.0);
            assert!(m.is_finite() && (m.transform_point3(Vec3::ZERO) - Vec3::new(0.0, 1.1, -0.5)).length() < 1e-4 && m.matrix3.determinant() > 0.99);
        }
        let light = Lump::from(Limb::new(Class::Nandroid, 0, Seat::ArmL, 4));
        let heavy = Lump::from(Limb::new(Class::Labor, 0, Seat::LegL, 4));
        assert!(!both_hands(&light) && both_hands(&heavy), "{} kg and {} kg", light.mass(), heavy.mass());
    }
}
