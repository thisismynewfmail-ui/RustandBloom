//! What such machines are put together from, over and above boxes: whatever narrows, bends, is ribbed, or looks as if it had been
//! grown on somebody.
//!
//! The Husbandry never made anything square that it could help. Whoever built these copied what they found under the foundations,
//! in the only thing they had, which was steel. So a hose has rings like a windpipe, a strut has the ends of a bone, and what holds
//! an arm up is a row of vertebrae; and underneath it is all bolted to a frame made of girders.

use crate::color::Rgb;
use crate::world::goods::{hx, LR, M, W};
use glam::{Quat, Vec3};

/// Black rubber, and what it looks like where it has been handled.
pub(crate) const RUB: Rgb = Rgb(40, 41, 46);
/// Old ivory, and steel that has been in oil for years.
pub(crate) const IVORY: Rgb = Rgb(0xD8, 0xC8, 0xA6);
pub(crate) const OILED: Rgb = Rgb(0x9A, 0x92, 0x86);

/// What a yard of that people and that purse builds its machines in.
#[derive(Clone, Copy)]
pub(crate) struct Skin {
    /// what holds it up; what covers that; what turns in what; what runs from one to the other
    pub bone: &'static str,
    pub tint: Rgb,
    pub plate: &'static str,
    pub coat: Rgb,
    pub joint: &'static str,
    pub hose: &'static str,
    /// what shines on it
    pub eye: Rgb,
    pub kuro: bool,
    pub tier: u8,
}
impl Skin {
    pub fn of(s: &crate::world::props::Look) -> Skin {
        let kuro = s.culture == 3;
        let (bone, tint, plate, coat) = match (s.tier, kuro) {
            (0, _) => ("rust_heavy", W, "rust_plate", W),
            (1, false) => ("cast_iron", hx(0xF0E4D8), "rust_plate", hx(0xC8BCB0)),
            (1, true) => ("cast_black", hx(0xF0F0FF), "steel_dark", W),
            (2, false) => ("cast_bone", hx(0xD8CCBC), "steel_dark", W),
            (2, true) => ("bio_plate", hx(0xD0D0E0), "cladding_black", W),
            (_, false) => ("cast_bone", W, "cast_black", W),
            (_, true) => ("bio_plate", W, "cladding_black", W),
        };
        Skin { bone, tint, plate, coat, joint: if s.tier == 0 { "rust_plate" } else { "steel_dark" }, hose: "windpipe", eye: if kuro { hx(0x60F0FF) } else { hx(0xFFB050) }, kuro, tier: s.tier }
    }
}

fn basis(way: Vec3, turn: f32) -> (Vec3, Vec3) {
    let y = way.normalize_or(Vec3::Y);
    let q = Quat::from_rotation_arc(Vec3::Y, y);
    let t = Quat::from_axis_angle(y, turn.to_radians());
    (t * q * Vec3::X, t * q * Vec3::Z)
}

impl M {
    /// A length of something with two ends that are not the same: from `a` to `b`, so wide and so deep at each. `turn` turns it about itself.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn taper(&mut self, a: [f32; 3], b: [f32; 3], wa: [f32; 2], wb: [f32; 2], turn: f32, t: &str, c: Rgb) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let (x, z) = basis(b - a, turn);
        let at = |o: Vec3, w: [f32; 2], i: usize| o + x * w[0] * 0.5 * [-1.0, 1.0, 1.0, -1.0][i] + z * w[1] * 0.5 * [-1.0, -1.0, 1.0, 1.0][i];
        let mut v = vec![];
        for i in 0..4 {
            // (seen from outside, with the end at `b` up)
            let j = (i + 1) % 4;
            v.push(([at(b, wb, j), at(a, wa, j), at(a, wa, i), at(b, wb, i)], 0.0));
        }
        v.push(([at(b, wb, 0), at(b, wb, 3), at(b, wb, 2), at(b, wb, 1)], 0.0));
        v.push(([at(a, wa, 1), at(a, wa, 2), at(a, wa, 3), at(a, wa, 0)], 0.0));
        let l = (b - a).length();
        let half = Vec3::new(wa[0].max(wb[0]) * 0.5, l * 0.5, wa[1].max(wb[1]) * 0.5);
        self.faces((a + b) * 0.5, half, Quat::from_mat3(&glam::Mat3::from_cols(x, (b - a).normalize_or(Vec3::Y), -x.cross((b - a).normalize_or(Vec3::Y)) * -1.0)).normalize(), t, c, v.into_iter().map(flip));
    }
    /// A pipe with `n` sides through so many points, as thick at each as is said there: a hose, a horn, a rib, a gut.
    pub(crate) fn horn(&mut self, pts: &[[f32; 3]], r: &[f32], n: usize, t: &str, c: Rgb) {
        let p: Vec<Vec3> = pts.iter().map(|p| Vec3::from(*p)).collect();
        if p.len() < 2 {
            return;
        }
        let way = |i: usize| (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        // (carried along, so that it does not twist where it bends)
        let mut x = basis(way(0), 0.0).0;
        let mut rings: Vec<Vec<Vec3>> = vec![];
        for (i, at) in p.iter().enumerate() {
            let w = way(i);
            x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
            let z = x.cross(w);
            let r = r[i.min(r.len() - 1)];
            rings.push((0..n).map(|k| { let (s, c) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); *at + (x * c + z * s) * r }).collect());
        }
        let mut from = 0.0;
        for i in 0..p.len() - 1 {
            let (a, b) = (&rings[i], &rings[i + 1]);
            let l = (p[i + 1] - p[i]).length();
            let mut v: Vec<([Vec3; 4], f32)> = (0..n).map(|k| { let j = (k + 1) % n; ([b[k], a[k], a[j], b[j]], from) }).collect();
            for (end, ring, o) in [(i == 0, a, p[i]), (i + 2 == p.len(), b, p[i + 1])] {
                if end {
                    // a cap, in halves of a square each
                    for k in (0..n).step_by(2) {
                        let (q, s, u) = (ring[k], ring[(k + 1) % n], ring[(k + 2) % n]);
                        v.push((if i == 0 && std::ptr::eq(ring, a) { [o, u, s, q] } else { [o, q, s, u] }, 0.0));
                    }
                }
            }
            let w = (p[i + 1] - p[i]).normalize_or(Vec3::Y);
            let most = r[i.min(r.len() - 1)].max(r[(i + 1).min(r.len() - 1)]);
            self.faces((p[i] + p[i + 1]) * 0.5, Vec3::new(most, l * 0.5, most) * 0.96, Quat::from_rotation_arc(Vec3::Y, w), t, c, outward(v, (p[i] + p[i + 1]) * 0.5));
            from += l;
        }
    }
    /// The way a rope hangs between two points: so many of them along it, `sag` texels under the straight line in the middle.
    pub(crate) fn slack(a: [f32; 3], b: [f32; 3], sag: f32, n: usize) -> Vec<[f32; 3]> {
        (0..=n).map(|i| { let k = i as f32 / n as f32; let p = Vec3::from(a).lerp(b.into(), k); [p.x, p.y - sag * 4.0 * k * (1.0 - k), p.z] }).collect()
    }
    /// A hose, let hang between two places. (`windpipe` and `cable_black` are made for it: the rings are painted, and need not be drawn.)
    pub(crate) fn hose(&mut self, a: [f32; 3], b: [f32; 3], sag: f32, r: f32, t: &str, c: Rgb) {
        let far = (Vec3::from(a) - Vec3::from(b)).length() + sag.abs() * 2.0;
        let n = ((far / (r * 5.0)) as usize).clamp(3, 9);
        self.horn(&M::slack(a, b, sag, n), &[r], 5, t, c);
    }
    /// The same through any points, smoothly: what comes out of the floor here and goes into the back of something there.
    pub(crate) fn gut(&mut self, through: &[[f32; 3]], r: f32, t: &str, c: Rgb) {
        let p: Vec<Vec3> = through.iter().map(|p| Vec3::from(*p)).collect();
        let mut pts = vec![];
        for i in 0..p.len() - 1 {
            let (a, b, c2, d) = (p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(p.len() - 1)]);
            let n = (((c2 - b).length() / (r * 4.0)) as usize).clamp(2, 6);
            for k in 0..n {
                let t = k as f32 / n as f32;
                let q = 0.5 * ((2.0 * b) + (c2 - a) * t + (2.0 * a - 5.0 * b + 4.0 * c2 - d) * t * t + (3.0 * b - a - 3.0 * c2 + d) * t * t * t);
                pts.push(q.to_array());
            }
        }
        pts.push(p[p.len() - 1].to_array());
        self.horn(&pts, &[r], 5, t, c);
    }
    /// A row of vertebrae from one place to another, bowed by `bow` towards `out`: a body, two wings and a spike to each. Whatever is to be held
    /// up by it is held up by the spikes.
    pub(crate) fn spine(&mut self, a: [f32; 3], b: [f32; 3], n: usize, big: f32, out: [f32; 3], bow: f32, t: &str, c: Rgb) {
        let (a, b, out) = (Vec3::from(a), Vec3::from(b), Vec3::from(out).normalize_or(Vec3::Z));
        let at = |k: f32| a.lerp(b, k) + out * (k * std::f32::consts::PI).sin() * bow;
        let step = (b - a).length() / n as f32;
        for i in 0..n {
            let k = (i as f32 + 0.5) / n as f32;
            let (p, w) = (at(k), (at((k + 0.02).min(1.0)) - at((k - 0.02).max(0.0))).normalize_or(Vec3::Y));
            let side = w.cross(out).normalize_or(Vec3::X);
            let o = side.cross(w).normalize_or(out);
            // (they get smaller towards one end, as they do)
            let s = big * (1.0 - 0.28 * k);
            let (lo, hi) = (p - w * step * 0.42, p + w * step * 0.36);
            self.taper(lo.into(), hi.into(), [s * 1.25, s * 1.05], [s * 1.0, s * 0.85], turn_to(w, side), t, c);
            for q in LR {
                self.taper((p + side * q * s * 0.4).into(), (p + side * q * s * 1.25 - w * s * 0.35).into(), [s * 0.55, s * 0.5], [s * 0.2, s * 0.22], 0.0, t, c.scale(0.94));
            }
            self.taper((p + o * s * 0.3).into(), (p + o * s * 1.45 - w * s * 0.55).into(), [s * 0.5, s * 0.55], [s * 0.14, s * 0.2], 0.0, t, c.scale(0.9));
        }
        self.horn(&(0..=6).map(|i| (at(i as f32 / 6.0) - out * big * 0.1).to_array()).collect::<Vec<_>>(), &[big * 0.34], 5, "rubber", RUB);
    }
    /// A pair of ribs round something: from behind it at `at`, out to `wide`, round to the front, not quite meeting. `down` is how far they droop.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn rib(&mut self, at: [f32; 3], wide: f32, deep: f32, down: f32, r: f32, open: f32, t: &str, c: Rgb) {
        for q in LR {
            let pts: Vec<[f32; 3]> = (0..=6).map(|i| {
                let k = i as f32 / 6.0;
                let a = k * (std::f32::consts::PI - open.to_radians());
                [at[0] + q * a.sin() * wide, at[1] - down * k * k, at[2] - (1.0 - a.cos()) * 0.5 * deep]
            }).collect();
            self.horn(&pts, &[r * 0.8, r * 1.1, r, r * 0.95, r * 0.8, r * 0.6, r * 0.28], 5, t, c);
        }
    }
    /// Teeth along a line: so many, so long, all of them looking `out`; every other one a little shorter.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn teeth(&mut self, a: [f32; 3], b: [f32; 3], n: usize, long: f32, thick: f32, out: [f32; 3], t: &str, c: Rgb) {
        let (a, b, out) = (Vec3::from(a), Vec3::from(b), Vec3::from(out).normalize_or(Vec3::Y));
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            let l = long * if i % 2 == 0 { 1.0 } else { 0.72 } * (0.86 + 0.28 * self.s.h(4100 + i as i64 + n as i64));
            self.taper((p - out * thick * 0.4).into(), (p + out * l).into(), [thick, thick], [thick * 0.16, thick * 0.16], 45.0, t, c);
        }
    }
    /// A round thing with `n` sides, its axis any way one likes: a drum, a wheel, a flange, a roller. `r` at one end and `s` at the other.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn round(&mut self, a: [f32; 3], b: [f32; 3], r: f32, s: f32, n: usize, t: &str, c: Rgb) {
        self.horn(&[a, b], &[r, s], n, t, c);
    }
    /// A wheel with teeth on it, about an axis.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cog(&mut self, at: [f32; 3], axis: [f32; 3], r: f32, wide: f32, n: usize, t: &str, c: Rgb) {
        let (o, w) = (Vec3::from(at), Vec3::from(axis).normalize_or(Vec3::Z));
        let (x, z) = basis(w, 0.0);
        self.horn(&[(o - w * wide * 0.5).into(), (o + w * wide * 0.5).into()], &[r], 12, t, c);
        self.horn(&[(o - w * wide * 0.8).into(), (o + w * wide * 0.8).into()], &[r * 0.34], 8, "steel_dark", W);
        for i in 0..n {
            let (s, k) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            let d = x * k + z * s;
            let side = w.cross(d);
            self.taper((o + d * r * 0.93).into(), (o + d * r * 1.2).into(), [wide * 0.94, std::f32::consts::TAU * r / n as f32 * 0.62], [wide * 0.8, std::f32::consts::TAU * r / n as f32 * 0.30], turn_to(d, w), t, c.scale(1.05));
            let _ = side;
        }
    }
    /// So many things in a ring that stands upright and looks to the back or the front: where each of them is.
    pub(crate) fn ring_of(&mut self, n: usize, r: f32, at: [f32; 3], mut f: impl FnMut(&mut M, [f32; 3])) {
        for i in 0..n {
            let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            f(self, [at[0] + s * r, at[1] + c * r, at[2]]);
        }
    }
    /// Links of a chain from one place to another, whichever way that is.
    pub(crate) fn chain(&mut self, a: [f32; 3], b: [f32; 3], big: f32, c: Rgb) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let l = (b - a).length();
        let n = ((l / (big * 1.5)).round() as usize).max(1);
        let w = (b - a).normalize_or(Vec3::Y);
        let (x, z) = basis(w, 0.0);
        self.horn(&[a.into(), b.into()], &[big * 0.16], 4, "steel_dark", W);
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            let (u, v) = if i % 2 == 0 { (x, z) } else { (z, x) };
            for q in LR {
                self.taper((p - w * big * 0.85 + u * q * big * 0.38).into(), (p + w * big * 0.85 + u * q * big * 0.38).into(), [big * 0.26, big * 0.3], [big * 0.26, big * 0.3], turn_to(w, v), "brushed", c);
            }
            self.taper((p - u * big * 0.4 + w * big * 0.8).into(), (p + u * big * 0.4 + w * big * 0.8).into(), [big * 0.26, big * 0.26], [big * 0.26, big * 0.26], 0.0, "brushed", c);
        }
    }
    /// Heads of bolts along a line, looking `out`.
    pub(crate) fn bolts(&mut self, a: [f32; 3], b: [f32; 3], n: usize, big: f32, out: [f32; 3]) {
        let (a, b, o) = (Vec3::from(a), Vec3::from(b), Vec3::from(out).normalize_or(Vec3::NEG_Z));
        for i in 0..n {
            let p = if n > 1 { a.lerp(b, i as f32 / (n - 1) as f32) } else { a };
            self.horn(&[(p - o * big * 0.3).into(), (p + o * big * 0.45).into()], &[big * 0.6, big * 0.5], 6, "brushed", OILED);
        }
    }
    /// A sheet between four corners, seen from both sides: cloth, skin, a panel of wire.
    pub(crate) fn film(&mut self, p: [[f32; 3]; 4], t: &str, c: Rgb) {
        let p = p.map(Vec3::from);
        let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        let half = p.iter().map(|q| (*q - mid).abs()).fold(Vec3::splat(0.2), Vec3::max);
        // (as thin as it is there is something between the two sides of it, or each would shine through the other)
        let thin = (p[1] - p[0]).cross(p[2] - p[1]).normalize_or(Vec3::Z) * 0.02;
        self.faces(mid, half, Quat::IDENTITY, t, c, [([p[0], p[1], p[2], p[3]].map(|q| q + thin), 0.0), ([p[3], p[2], p[1], p[0]].map(|q| q - thin), 0.0)]);
    }
    /// A whole picture between four corners, however large they are: top left, bottom left, bottom right, top right, as one sees it. From behind there is nothing.
    pub(crate) fn decal(&mut self, p: [[f32; 3]; 4], t: &str, c: Rgb) {
        let from = self.q.len();
        self.film(p, t, c);
        self.q.truncate(from + 1);
        if let Some(q) = self.q.get_mut(from) {
            q.uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]].map(glam::Vec2::from);
        }
    }
    /// A bone, or a strut that has been made to look like one: thick at both ends, with a knuckle on each side of them.
    pub(crate) fn bone(&mut self, a: [f32; 3], b: [f32; 3], r: f32, t: &str, c: Rgb) {
        let (p, q) = (Vec3::from(a), Vec3::from(b));
        let at = |k: f32| p.lerp(q, k).to_array();
        self.horn(&[at(0.0), at(0.10), at(0.24), at(0.5), at(0.76), at(0.90), at(1.0)], &[r * 0.9, r * 1.25, r * 0.78, r * 0.62, r * 0.78, r * 1.2, r * 0.9], 6, t, c);
        let (x, _) = basis(q - p, 0.0);
        for k in [0.05, 0.95] {
            for s in LR {
                let m = Vec3::from(at(k)) + x * s * r * 0.72;
                let w = (q - p).normalize_or(Vec3::Y);
                self.horn(&[(m - w * r * 0.7).into(), (m + w * r * 0.7).into()], &[r * 0.7, r * 0.6], 5, t, c.scale(0.96));
            }
        }
    }
    /// A ram: a thick sleeve and a bright rod in it, both drawn so that a pair of joints can take an end each (`Joints::ram`).
    pub(crate) fn ram(&mut self, sleeve: u8, rod: u8, a: [f32; 3], b: [f32; 3], r: f32, t: &str, c: Rgb) {
        let (p, q) = (Vec3::from(a), Vec3::from(b));
        let at = |k: f32| p.lerp(q, k).to_array();
        self.joint(sleeve, a, |m| {
            m.horn(&[at(0.0), at(0.60)], &[r], 8, t, c);
            m.horn(&[at(0.55), at(0.62)], &[r * 1.22], 8, "steel_dark", W);
            m.horn(&[at(-0.02), at(0.06)], &[r * 1.18], 8, "steel_dark", W);
        });
        self.joint(rod, b, |m| {
            m.horn(&[at(0.12), at(1.0)], &[r * 0.52], 6, "brushed", W);
            m.horn(&[at(0.95), at(1.03)], &[r * 0.9], 8, "steel_dark", W);
        });
    }
    /// An arm of two lengths on three joints: a ball in a cup at the shoulder, one long bone, a knuckle with a pin through it, two thin ones side by side, and
    /// a wrist; with a hose that is let hang from the one to the other. `hand` is built where the wrist is.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn limbed(&mut self, [a, b, c]: [u8; 3], [p, q, r]: [[f32; 3]; 3], big: f32, k: &Skin, hand: impl FnOnce(&mut M)) {
        let k = *k;
        let (vp, vq, vr) = (Vec3::from(p), Vec3::from(q), Vec3::from(r));
        let side = (vq - vp).cross(vr - vq).normalize_or((vq - vp).any_orthonormal_vector());
        let off = |v: Vec3, d: Vec3, l: f32| (v + d * l).to_array();
        self.joint(a, p, |m| {
            m.horn(&[off(vp, side, -big * 1.05), off(vp, side, big * 1.05)], &[big * 0.92], 8, k.joint, W);
            m.horn(&[off(vp, side, -big * 1.3), off(vp, side, big * 1.3)], &[big * 0.42], 6, "brushed", W);
            m.bone(p, q, big * 0.78, k.bone, k.tint);
            // (a plate over the outside of it, and a pipe behind)
            let d = (vq - vp).normalize_or(Vec3::Y);
            let out = side.cross(d);
            m.taper((vp + d * big * 1.1 + out * big * 0.5).into(), (vq - d * big * 1.6 + out * big * 0.45).into(), [big * 1.3, big * 0.5], [big * 0.8, big * 0.36], turn_to(d, side), k.plate, k.coat);
            m.hose(off(vp, side, big * 0.8), off(vq, side, big * 0.7), big * 0.9, big * 0.26, k.hose, RUB);
            m.joint(b, q, |m| {
                m.horn(&[off(vq, side, -big * 0.95), off(vq, side, big * 0.95)], &[big * 0.74], 8, k.joint, W);
                m.horn(&[off(vq, side, -big * 1.12), off(vq, side, big * 1.12)], &[big * 0.34], 6, "brass", W);
                for s in LR {
                    m.bone(off(vq, side, s * big * 0.42), off(vr, side, s * big * 0.26), big * 0.40, k.bone, k.tint.scale(1.04));
                }
                let d = (vr - vq).normalize_or(Vec3::Y);
                m.horn(&[(vq + d * big).into(), (vq + (vr - vq) * 0.72).into()], &[big * 0.22, big * 0.16], 5, "copper", W);
                m.hose(off(vq, side, -big * 0.7), off(vr, side, -big * 0.4), big * 0.8, big * 0.2, k.hose, RUB);
                m.joint(c, r, |m| {
                    m.horn(&[off(vr, d, -big * 0.35), off(vr, d, big * 0.3)], &[big * 0.62, big * 0.5], 8, k.joint, W);
                    hand(m);
                });
            });
        });
    }
    /// Turned on a lathe, about any axis: how far out it is and how far along, point by point. Where the points go forward one sees the outside of it and
    /// where they come back the inside, so that a bowl is one line down its outside and up its inside.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lathe(&mut self, at: [f32; 3], axis: [f32; 3], line: &[[f32; 2]], n: usize, t: &str, c: Rgb) {
        let (o, w) = (Vec3::from(at), Vec3::from(axis).normalize_or(Vec3::Y));
        let (x, z) = basis(w, 0.0);
        let ring = |[r, h]: [f32; 2], k: usize| { let (s, c) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); o + w * h + (x * c + z * s) * r };
        let mut from = 0.0;
        let mut v = vec![];
        for p in line.windows(2) {
            let (a, b) = (p[0], p[1]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            for k in 0..n {
                let j = (k + 1) % n;
                let q = [ring(b, k), ring(a, k), ring(a, j), ring(b, j)];
                // out, for whatever goes up; and that turned by as much as the line is
                let mid = (k as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
                let out = (x * mid.cos() + z * mid.sin()) * (b[1] - a[1]) - w * (b[0] - a[0]);
                // (by its two diagonals: in the middle of a lid two of the corners are one)
                let face = (q[2] - q[0]).cross(q[3] - q[1]);
                v.push((if face.dot(out) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }, from));
            }
            from += l;
        }
        let (r, lo, hi) = line.iter().fold((0.5f32, f32::MAX, f32::MIN), |(r, lo, hi), p| (r.max(p[0]), lo.min(p[1]), hi.max(p[1])));
        self.faces(o + w * (lo + hi) * 0.5, Vec3::new(r, ((hi - lo) * 0.5).max(0.4), r) * 0.96, Quat::from_rotation_arc(Vec3::Y, w), t, c, v);
    }
    /// A funnel of sheet iron, four-cornered, open above and below, with a rim to it: so wide and so deep at the top (at `y`) and at the bottom.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn funnel(&mut self, [x, y, z]: [f32; 3], top: [f32; 2], low: [f32; 2], h: f32, t: &str, c: Rgb) {
        let at = |w: [f32; 2], y: f32, i: usize| [x + w[0] * 0.5 * [-1.0, 1.0, 1.0, -1.0][i], y, z + w[1] * 0.5 * [-1.0, -1.0, 1.0, 1.0][i]];
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.film([at(top, y, j), at(low, y - h, j), at(low, y - h, i), at(top, y, i)], t, c);
            let (a, b) = (at(top, y, i), at(top, y, j));
            self.taper(a, b, [2.0, 2.0], [2.0, 2.0], 0.0, "steel_dark", W);
        }
    }
    /// A girder of lattice between two points: four thin ones and what goes to and fro between them. Whatever it is, one sees through it.
    pub(crate) fn truss(&mut self, a: [f32; 3], b: [f32; 3], wide: f32, thick: f32, t: &str, c: Rgb) {
        let (p, q) = (Vec3::from(a), Vec3::from(b));
        let w = (q - p).normalize_or(Vec3::Y);
        // (its sides are upright, or square with the wall, and not on their corners)
        let x = w.cross(if w.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize_or(Vec3::X);
        let z = x.cross(w);
        let l = (q - p).length();
        let h = wide * 0.5;
        let at = |d: f32, i: usize| p + w * d + x * h * [-1.0, 1.0, 1.0, -1.0][i] + z * h * [-1.0, -1.0, 1.0, 1.0][i];
        for i in 0..4 {
            self.taper(at(0.0, i).into(), at(l, i).into(), [thick, thick], [thick, thick], turn_to(w, x), t, c);
        }
        let n = ((l / (wide * 1.1)).round() as usize).max(1);
        for k in 0..n {
            let (d0, d1) = (l * k as f32 / n as f32, l * (k + 1) as f32 / n as f32);
            for i in 0..4 {
                let j = (i + 1) % 4;
                let (a, b) = if (k + i) % 2 == 0 { (at(d0, i), at(d1, j)) } else { (at(d0, j), at(d1, i)) };
                self.taper(a.into(), b.into(), [thick * 0.6, thick * 0.6], [thick * 0.6, thick * 0.6], 0.0, t, c.scale(0.9));
            }
        }
    }
    /// A screw: a shaft and a blade that goes round it, `turns` times from one end to the other.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn auger(&mut self, a: [f32; 3], b: [f32; 3], r: f32, turns: f32, t: &str, c: Rgb) {
        let (p, q) = (Vec3::from(a), Vec3::from(b));
        let (x, z) = basis(q - p, 0.0);
        self.horn(&[a, b], &[r * 0.28], 6, "steel_dark", W);
        let n = (turns * 9.0).ceil().max(4.0) as usize;
        let at = |k: usize, r: f32| { let k = k as f32 / n as f32; let (s, o) = (k * turns * std::f32::consts::TAU).sin_cos(); (p.lerp(q, k) + (x * o + z * s) * r).to_array() };
        for k in 0..n {
            self.film([at(k, r), at(k, r * 0.2), at(k + 1, r * 0.2), at(k + 1, r)], t, c);
        }
    }
    /// A wheel with spokes, that takes a while to stop.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn flywheel(&mut self, at: [f32; 3], axis: [f32; 3], r: f32, wide: f32, spokes: usize, t: &str, c: Rgb) {
        let (o, w) = (Vec3::from(at), Vec3::from(axis).normalize_or(Vec3::Z));
        let (x, z) = basis(w, 0.0);
        let h = wide * 0.5;
        self.lathe(at, w.into(), &[[r, -h], [r, h], [r * 0.84, h], [r * 0.84, -h], [r, -h]], 18, t, c);
        self.horn(&[(o - w * wide * 0.8).into(), (o + w * wide * 0.8).into()], &[r * 0.17], 8, "steel_dark", W);
        for i in 0..spokes {
            let (s, k) = (i as f32 / spokes as f32 * std::f32::consts::TAU).sin_cos();
            let d = x * k + z * s;
            self.taper((o + d * r * 0.12).into(), (o + d * r * 0.86).into(), [wide * 0.6, r * 0.16], [wide * 0.5, r * 0.09], turn_to(d, w), t, c.scale(0.94));
        }
    }
    /// Something round with a glass and figures on it, that looks `out`; and the needle on a joint of its own, which points straight up as it is drawn.
    pub(crate) fn gauge(&mut self, at: [f32; 3], out: [f32; 3], r: f32, id: u8) {
        let (o, w) = (Vec3::from(at), Vec3::from(out).normalize_or(Vec3::NEG_Z));
        let up = (Vec3::Y - w * w.y).normalize_or(Vec3::Y);
        let x = up.cross(w);
        self.horn(&[(o - w * r * 0.4).into(), (o + w * r * 0.12).into()], &[r * 1.14, r * 1.06], 10, "brass", OILED);
        let c = |a: f32, b: f32| (o + w * r * 0.16 + x * a * r + up * b * r).to_array();
        self.decal([c(-0.86, 0.86), c(-0.86, -0.86), c(0.86, -0.86), c(0.86, 0.86)], "gauge_face", W);
        self.joint(id, (o + w * r * 0.26).to_array(), |m| {
            let p = o + w * r * 0.26;
            m.taper((p - up * r * 0.2).into(), (p + up * r * 0.78).into(), [r * 0.13, r * 0.06], [r * 0.05, r * 0.05], turn_to(up, x), "tin", hx(0xB02A1E));
        });
    }
    /// A face that has been pressed, or cast, or taken off somebody and is only a cover now: no eyes in it, and never lit. It looks to -z, turned by so much.
    pub(crate) fn mask(&mut self, at: [f32; 3], turn: Quat, big: f32, t: &str, c: Rgb) {
        let o = Vec3::from(at);
        let p = |x: f32, y: f32, z: f32| (o + turn * (Vec3::new(x, y, z) * big)).to_array();
        // brow, cheeks, chin; a nose; and two holes and a slit that are only dark
        self.taper(p(0.0, 0.05, 0.0), p(0.0, 0.62, 0.06), [big * 0.92, big * 0.34], [big * 0.66, big * 0.30], 0.0, t, c);
        self.taper(p(0.0, 0.08, 0.0), p(0.0, -0.58, 0.05), [big * 0.92, big * 0.34], [big * 0.44, big * 0.24], 0.0, t, c.scale(0.96));
        self.taper(p(0.0, 0.16, -0.16), p(0.0, -0.14, -0.27), [big * 0.10, big * 0.08], [big * 0.19, big * 0.12], 0.0, t, c.scale(1.06));
        let mut hole = |x: f32, y: f32, w: f32, h: f32| self.film([p(x + w, y + h, -0.186), p(x + w, y - h, -0.186), p(x - w, y - h, -0.186), p(x - w, y + h, -0.186)], "cast_black", hx(0x383038));
        hole(-0.22, 0.10, 0.13, 0.075);
        hole(0.22, 0.10, 0.13, 0.075);
        hole(0.0, -0.32, 0.15, 0.035);
    }
    /// A small lamp that says something: lit, or not.
    pub(crate) fn pilot(&mut self, [x, y, z]: [f32; 3], r: f32, c: Rgb, on: bool) {
        self.b(x, y - r * 0.9, z, r * 2.0, r * 1.8, r * 1.2, "steel_dark");
        if on { self.glow(x, y - r * 0.6, z - r * 0.4, r * 1.3, r * 1.2, r * 1.3, "lamp_white", c) } else { self.t(x, y - r * 0.6, z - r * 0.4, r * 1.3, r * 1.2, r * 1.3, "glass_dark", c.scale(0.5)) }
    }
    /// A lamp in a cage, that burns.
    pub(crate) fn caged(&mut self, at: [f32; 3], r: f32, c: Rgb, on: bool) {
        let [x, y, z] = at;
        if on { self.glow(x, y - r * 0.8, z, r * 1.3, r * 1.6, r * 1.3, "lamp_warm", c) } else { self.b(x, y - r * 0.8, z, r * 1.3, r * 1.6, r * 1.3, "glass_dark") }
        for a in 0..4 {
            let (s, k) = (a as f32 * 90.0f32).to_radians().sin_cos();
            self.horn(&[[x, y + r * 1.2, z], [x + s * r, y + r * 0.6, z + k * r], [x + s * r, y - r * 0.6, z + k * r], [x, y - r * 1.15, z]], &[r * 0.09], 4, "steel_dark", W);
        }
        self.horn(&[[x, y + r * 1.0, z], [x, y + r * 1.5, z]], &[r * 0.6, r * 0.45], 6, "steel_dark", W);
    }
    /// What gets on everything there: a run of something black, down a wall.
    pub(crate) fn weep(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, n: i64) {
        for i in 0..3 {
            let k = self.s.h(4300 + n * 5 + i);
            self.t(x + (i as f32 - 1.0) * w * 0.3 + (k - 0.5) * w * 0.2, y - h * (0.4 + 0.6 * k), z - 0.03 * i as f32, w * (0.12 + 0.16 * k), h * (0.4 + 0.6 * k), 0.24, "asphalt", hx(0x4A3A30));
        }
    }
}

/// How far `basis` has to be turned so that what is broad lies along `side`.
pub(crate) fn turn_to(way: Vec3, side: Vec3) -> f32 {
    let (x, z) = basis(way, 0.0);
    let s = side - way * side.dot(way);
    // (basis turns about the way itself)
    (-s.dot(z)).atan2(s.dot(x)).to_degrees()
}
fn flip((p, u): ([Vec3; 4], f32)) -> ([Vec3; 4], f32) {
    (p, u)
}
/// Every face the way round that it is seen from outside.
fn outward(v: Vec<([Vec3; 4], f32)>, mid: Vec3) -> Vec<([Vec3; 4], f32)> {
    v.into_iter().map(|(p, u)| {
        let n = (p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2]);
        let c = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        if n.dot(c - mid) < 0.0 { ([p[3], p[2], p[1], p[0]], u) } else { (p, u) }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is bent, tapered or toothed: all of its faces look outward, and there is no hole in it to be seen through.
    #[test]
    fn it_has_an_outside() {
        let mut m = M::fresh(2, 2, 3);
        m.taper([0.0; 3], [4.0, 18.0, -3.0], [6.0, 4.0], [2.0, 3.0], 20.0, "steel", W);
        let closed = |m: &M, from: usize, mid: Vec3, what: &str| {
            for q in &m.q[from..] {
                let c = (q.p[0] + q.p[1] + q.p[2] + q.p[3]) * 0.25;
                assert!(q.n.dot(c - mid) > -0.02, "a face of the {what} looks inward: {:?}", q.p);
                let n = (q.p[1] - q.p[0]).cross(q.p[2] - q.p[1]);
                assert!(n.dot(q.n) >= -1e-3, "and one is wound the wrong way");
            }
        };
        closed(&m, 0, Vec3::new(2.0, 9.0, -1.5), "taper");
        assert_eq!(m.q.len(), 6);
        let n = m.q.len();
        m.round([3.0, 4.0, 5.0], [3.0, 14.0, 5.0], 4.0, 2.0, 8, "steel", W);
        closed(&m, n, Vec3::new(3.0, 9.0, 5.0), "drum");
        // as much of its skin looks one way as the other: it is shut
        for a in [Vec3::X, Vec3::Y, Vec3::Z] {
            let sum: f32 = m.q[n..].iter().map(|q| { let area = ((q.p[1] - q.p[0]).cross(q.p[2] - q.p[0]).length() + (q.p[2] - q.p[0]).cross(q.p[3] - q.p[0]).length()) * 0.5; q.n.dot(a) * area }).sum();
            assert!(sum.abs() < 0.8, "{sum} along {a}");
        }
        // a bowl: down the outside of it and up the inside, and it is shut too
        let n = m.q.len();
        m.lathe([0.0, 3.0, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [6.0, 0.0], [8.0, 7.0], [7.0, 7.0], [5.0, 1.0], [0.0, 1.0]], 10, "steel", W);
        assert!(m.q[n..].iter().any(|q| q.n.y > 0.9) && m.q[n..].iter().any(|q| q.n.y < -0.9));
        for a in [Vec3::X, Vec3::Y, Vec3::Z] {
            let sum: f32 = m.q[n..].iter().map(|q| { let area = ((q.p[1] - q.p[0]).cross(q.p[2] - q.p[0]).length() + (q.p[2] - q.p[0]).cross(q.p[3] - q.p[0]).length()) * 0.5; q.n.dot(a) * area }).sum();
            assert!(sum.abs() < 1.5, "the bowl: {sum} along {a}");
        }
    }
}
