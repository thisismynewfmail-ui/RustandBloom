//! Larger things to build with, out of the solids in `kit.rs`: bolts and gears, blades and hooks, girders and railings; and what makes these
//! machines look as if they had grown rather than been drawn: spines, ribs, gullets, tendons.

use crate::kit::{across, v, Bench, Cast, P3, TEXEL};
use crate::paint::Stuff;
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::TAU;

/// Standing at a point with its own -y along a direction: for whatever sits on a face, or hangs from it.
pub fn seat(at: Vec3, out: Vec3) -> Affine3A {
    let (r, u, d) = across(out);
    // y along `out`
    Affine3A::from_mat3_translation(Mat3::from_cols(r, d, r.cross(d).normalize_or(u)), at)
}

impl Bench {
    // ------------------------------------------------------------- iron

    /// The head of a bolt on a face that looks `out`.
    pub fn bolt(&mut self, at: P3, out: P3, r: f32, m: Stuff) {
        let x = seat(v(at), v(out));
        self.within(x, |k| { k.tube([0.0, -0.01, 0.0], [0.0, r * 0.7, 0.0], r, 6, m); });
    }
    /// A flange: a collar round a pipe at a point, with bolts through it.
    pub fn flange(&mut self, at: P3, way: P3, r: f32, bolts: usize, m: Stuff) {
        let x = seat(v(at), v(way));
        let n = if r > 0.3 { 12 } else { 8 };
        self.within(x, |k| {
            k.tube([0.0, -0.035, 0.0], [0.0, 0.035, 0.0], r * 1.36, n, m);
            let b = k.cast(|k| { k.tube([0.0, -0.06, 0.0], [0.0, 0.06, 0.0], (r * 0.10).clamp(0.012, 0.03), 5, S::STEEL); });
            for i in 0..bolts {
                let a = i as f32 / bolts as f32 * TAU;
                k.put_at(&b, [a.cos() * r * 1.19, 0.0, a.sin() * r * 1.19], [0.0; 3]);
            }
        });
    }
    /// A pipe through some points, with flanges at both ends and where it bends.
    pub fn main_pipe(&mut self, path: &[P3], r: f32, m: Stuff) {
        let n = if r > 0.3 { 12 } else { 8 };
        self.pipe(path, r, n, m);
        let l = path.len();
        for i in 0..l {
            let d = v(path[(i + 1).min(l - 1)]) - v(path[i.saturating_sub(1)]);
            if i == 0 || i + 1 == l {
                self.flange(path[i], d.into(), r, if r > 0.3 { 10 } else { 6 }, m);
            }
        }
    }
    /// Girder with a flange above and below its web.
    pub fn ibeam(&mut self, a: P3, b: P3, w: f32, h: f32, m: Stuff) {
        let t = (h * 0.12).max(TEXEL);
        let (p, q) = (v(a), v(b));
        let (_, u, _) = across(q - p);
        for s in [-1.0, 1.0] {
            let o = u * (h * 0.5 - t * 0.5) * s;
            self.beam((p + o).into(), (q + o).into(), w, t, m);
        }
        self.beam(a, b, t, h - t * 2.0, m);
    }
    /// A lattice: four chords, and bars to and fro between them.
    pub fn girder(&mut self, a: P3, b: P3, w: f32, bar: f32, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let (r, u, d) = across(q - p);
        let long = (q - p).length();
        let k = w * 0.5 - bar * 0.5;
        let at = |s: f32, t: f32, z: f32| p + r * k * s + u * k * t + d * z;
        for (s, t) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.beam(at(s, t, 0.0).into(), at(s, t, long).into(), bar, bar, m);
        }
        let n = (long / w).round().max(1.0) as usize;
        let step = long / n as f32;
        for i in 0..n {
            let (z0, z1) = (i as f32 * step, (i + 1) as f32 * step);
            let f = if i & 1 == 0 { 1.0 } else { -1.0 };
            for (s0, t0, s1, t1) in [(-1.0, -f, -1.0, f), (1.0, f, 1.0, -f), (-f, -1.0, f, -1.0), (f, 1.0, -f, 1.0)] {
                self.beam(at(s0, t0, z0).into(), at(s1, t1, z1).into(), bar * 0.6, bar * 0.6, m);
            }
        }
    }
    /// A rail to hold on to, along a line: posts so far apart, two bars.
    pub fn railing(&mut self, a: P3, b: P3, high: f32, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let long = (q - p).length();
        let n = (long / 1.4).ceil().max(1.0) as usize;
        for i in 0..=n {
            let c = p.lerp(q, i as f32 / n as f32);
            self.beam(c.into(), (c + Vec3::Y * high).into(), 0.05, 0.05, m);
        }
        for h in [high, high * 0.55] {
            self.beam((p + Vec3::Y * h).into(), (q + Vec3::Y * h).into(), 0.045, 0.045, m);
        }
    }
    /// A ladder from a foot up; it looks along `out`.
    pub fn ladder(&mut self, foot: P3, high: f32, wide: f32, out: P3, m: Stuff) {
        let x = v(out).normalize_or(Vec3::NEG_Z).cross(Vec3::Y).normalize_or(Vec3::X) * wide * 0.5;
        let f = v(foot);
        for s in [-1.0, 1.0] {
            self.beam((f + x * s).into(), (f + x * s + Vec3::Y * high).into(), 0.04, 0.04, m);
        }
        let n = (high / 0.3) as usize;
        for i in 0..n {
            let y = Vec3::Y * (0.2 + i as f32 * 0.3);
            self.beam((f - x + y).into(), (f + x + y).into(), 0.03, 0.03, m);
        }
    }

    // ------------------------------------------------------------- what turns

    /// A gear in the plane across `way`: its middle, how large, how many teeth, how deep they are, how thick it is.
    #[allow(clippy::too_many_arguments)]
    pub fn gear(&mut self, at: P3, way: P3, r: f32, teeth: usize, deep: f32, thick: f32, m: Stuff) {
        let (x, y, d) = across(v(way));
        let xf = Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), v(at));
        let _ = d;
        let mut ring = vec![];
        for i in 0..teeth {
            for (q, e) in [(0.02, 0.0), (0.24, 1.0), (0.50, 1.0), (0.72, 0.0)] {
                let a = (i as f32 + q) / teeth as f32 * TAU;
                let k = r - deep + deep * e;
                ring.push([a.cos() * k, a.sin() * k]);
            }
        }
        self.within(xf, |k| {
            k.plate([0.0; 3], &ring, thick, m);
            k.tube([0.0, 0.0, -thick * 0.95], [0.0, 0.0, thick * 0.95], r * 0.26, 8, S::STEEL);
        });
    }
    /// A saw blade: teeth that lean the way it turns, slots, and a hub.
    pub fn saw(&mut self, at: P3, way: P3, r: f32, teeth: usize, thick: f32, m: Stuff) {
        let (x, y, _) = across(v(way));
        let xf = Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), v(at));
        let mut ring = vec![];
        for i in 0..teeth {
            for (q, e) in [(0.0, 0.84), (0.62, 0.95), (0.70, 1.0)] {
                let a = (i as f32 + q) / teeth as f32 * TAU;
                ring.push([a.cos() * r * e, a.sin() * r * e]);
            }
        }
        self.within(xf, |k| {
            k.plate([0.0; 3], &ring, thick, m);
            k.tube([0.0, 0.0, -thick * 1.8], [0.0, 0.0, thick * 1.8], r * 0.24, 8, S::IRON);
        });
    }
    /// A worm: a thread wound round a shaft.
    pub fn worm(&mut self, a: P3, b: P3, r: f32, turns: f32, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let (x, y, d) = across(q - p);
        self.tube(a, b, r * 0.32, 6, S::IRON);
        let long = (q - p).length();
        let n = (turns * 8.0).ceil() as usize;
        let at = |i: usize, k: f32| { let t = i as f32 / n as f32; let w = t * turns * TAU; p + d * (t * long) + (x * w.cos() + y * w.sin()) * k };
        for i in 0..n {
            let (c0, c1, e0, e1) = (at(i, r * 0.26), at(i + 1, r * 0.26), at(i, r), at(i + 1, r));
            self.quad([c0, e0, e1, c1], None, m);
        }
    }
    /// A roller with a shaft that sticks out at both ends.
    pub fn roller(&mut self, a: P3, b: P3, r: f32, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let d = (q - p).normalize_or(Vec3::X);
        self.tube(a, b, r, 8, m);
        self.tube((p - d * 0.06).into(), (q + d * 0.06).into(), r * 0.34, 6, S::STEEL);
    }

    // ------------------------------------------------------------- what holds and tears

    /// A hook that hangs from a point: `size` from there to the inside of its bend. It opens towards -z.
    pub fn hook(&mut self, at: P3, size: f32, m: Stuff) {
        let r = size * 0.42;
        let c = v(at) - Vec3::Y * size;
        let mut path = vec![(v(at), size * 0.09), (c + Vec3::new(0.0, r * 0.9, r), size * 0.10)];
        for i in 0..=7 {
            let a = (i as f32 / 7.0) * 1.36 * std::f32::consts::PI;
            path.push((c + Vec3::new(0.0, -a.sin() * r, a.cos() * r), size * (0.115 - 0.095 * (i as f32 / 7.0).powi(2))));
        }
        self.gut(&path, 6, m);
        let b = v(at);
        self.tube([b.x, b.y - size * 0.03, b.z], [b.x, b.y + size * 0.12, b.z], size * 0.15, 6, S::IRON);
    }
    /// A talon: from its root, the way it reaches, the way it bends to, how long.
    pub fn talon(&mut self, root: P3, reach: P3, bend: P3, long: f32, r: f32, m: Stuff) {
        let (o, d, b) = (v(root), v(reach).normalize_or(Vec3::NEG_Y), v(bend).normalize_or(Vec3::Z));
        let path: Vec<(Vec3, f32)> = (0..6).map(|i| { let t = i as f32 / 5.0; let a = t * 1.25; (o + d * long * a.sin() / 1.0 * 0.95 + b * long * (1.0 - a.cos()) * 0.95, r * (1.0 - t * 0.88)) }).collect();
        self.gut(&path, 6, m);
    }
    /// A square mouth above and a smaller one below: sheet, so thick, open at both ends.
    pub fn funnel(&mut self, top: P3, ts: [f32; 2], foot: P3, fs: [f32; 2], m: Stuff, inside: Stuff) {
        let (a, b) = (v(top), v(foot));
        let end = |c: Vec3, s: [f32; 2]| [c + Vec3::new(-s[0], 0.0, -s[1]) * 0.5, c + Vec3::new(s[0], 0.0, -s[1]) * 0.5, c + Vec3::new(s[0], 0.0, s[1]) * 0.5, c + Vec3::new(-s[0], 0.0, s[1]) * 0.5];
        let (t, f) = (end(a, ts), end(b, fs));
        let w = 0.05;
        let (ti, fi) = (end(a, [ts[0] - w, ts[1] - w]), end(b, [fs[0] - w, fs[1] - w]));
        for i in 0..4 {
            let k = (i + 1) % 4;
            self.wall([t[i], f[i], f[k], t[k]], (t[i] + t[k]) * 0.5 - a, m);
            self.wall([ti[k], fi[k], fi[i], ti[i]], a - (t[i] + t[k]) * 0.5, inside);
            self.wall([ti[i], t[i], t[k], ti[k]], Vec3::Y, m);
            // a rolled rim
            self.beam(t[i].into(), t[k].into(), 0.07, 0.07, m);
        }
        for i in 0..4 {
            let k = (i + 1) % 4;
            self.beam(f[i].into(), f[k].into(), 0.06, 0.06, m);
        }
    }
    fn wall(&mut self, c: [Vec3; 4], out: Vec3, m: Stuff) {
        self.quad(c, Some(out), m);
    }

    // ------------------------------------------------------------- what has grown

    /// One vertebra, a hand high in its own measure (1): a body, a spur at the back (+z), a wing on either side.
    pub fn vertebra(&mut self, m: Stuff) -> Cast {
        self.cast(|k| {
            k.loft(&[([0.0, -0.40, 0.0], [0.86, 0.80], 2.6), ([0.0, -0.16, 0.0], [0.66, 0.62], 2.4), ([0.0, 0.16, 0.0], [0.66, 0.62], 2.4), ([0.0, 0.40, 0.0], [0.86, 0.80], 2.6)], [0.0, 1.0, 0.0], 8, m);
            k.gut(&[(Vec3::new(0.0, 0.05, 0.28), 0.17), (Vec3::new(0.0, -0.06, 0.62), 0.12), (Vec3::new(0.0, -0.30, 0.98), 0.05)], 5, m);
            for s in [-1.0, 1.0] {
                k.gut(&[(Vec3::new(s * 0.30, 0.05, 0.10), 0.15), (Vec3::new(s * 0.62, 0.10, 0.22), 0.10), (Vec3::new(s * 0.86, -0.02, 0.30), 0.05)], 5, m);
            }
        })
    }
    /// A spine through some points, its spurs towards `back`: so wide at each end, with something dark between the bones.
    pub fn spine(&mut self, path: &[P3], back: P3, from: f32, to: f32, m: Stuff) {
        let one = self.vertebra(m);
        let pts: Vec<Vec3> = path.iter().map(|p| v(*p)).collect();
        let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let mut s = 0.0;
        while s < long {
            let q = s / long;
            let w = from + (to - from) * q;
            let (c, d) = along(&pts, s + w * 0.42);
            let b = v(back);
            let z = (b - d * b.dot(d)).normalize_or(across(d).0);
            let x = d.cross(z);
            self.put(&one, Affine3A::from_mat3_translation(Mat3::from_cols(x, d, z) * Mat3::from_diagonal(Vec3::new(w, w * 0.86, w)), c));
            s += w * 0.84;
        }
        self.pipe(path, from.min(to) * 0.24, 6, S::SINEW_DARK);
    }
    /// Ribs: pairs of them from a spine that runs from `a` to `b`, round a room so wide and deep in front of it (towards -`back`).
    /// They do not quite meet.
    #[allow(clippy::too_many_arguments)]
    pub fn ribs(&mut self, a: P3, b: P3, back: P3, n: usize, wide: f32, deep: f32, r: f32, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let d = (q - p).normalize_or(Vec3::Y);
        let z = { let z = v(back); (z - d * z.dot(d)).normalize_or(Vec3::Z) };
        let x = d.cross(z);
        for i in 0..n {
            let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
            // widest a little above the middle
            let k = 0.72 + 0.28 * (1.0 - ((t - 0.58) / 0.58).powi(2)).max(0.0).sqrt();
            let c = p.lerp(q, t);
            for s in [-1.0, 1.0] {
                let path: Vec<(Vec3, f32)> = (0..9).map(|j| {
                    let u = j as f32 / 8.0;
                    let w = u * 2.75;
                    (c + x * s * w.sin().max(0.0).powf(0.8) * wide * 0.5 * k - z * (1.0 - w.cos()) * 0.5 * deep * k - d * (u * u * deep * 0.22), r * (1.0 - 0.55 * u))
                }).collect();
                self.gut(&path, 5, m);
            }
        }
    }
    /// A hose that lies still, through some points: rings of two sizes by turns.
    pub fn hose_still(&mut self, path: &[P3], r: f32, m: Stuff) {
        let pts: Vec<Vec3> = curve(&path.iter().map(|p| v(*p)).collect::<Vec<_>>(), 6);
        let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let step = (r * 0.62).max(TEXEL);
        let n = ((long / step) as usize).clamp(2, 90);
        let line: Vec<(Vec3, f32)> = (0..=n).map(|i| (along(&pts, long * i as f32 / n as f32).0, if i & 1 == 0 { r } else { r * 0.78 })).collect();
        self.gut(&line, 8, m);
    }
    /// Tendons that fan out from one place to a line.
    pub fn tendons(&mut self, from: P3, a: P3, b: P3, n: usize, r: f32, m: Stuff) {
        for i in 0..n {
            let q = v(a).lerp(v(b), if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 });
            let p = v(from);
            let mid = (p + q) * 0.5;
            self.gut(&[(p, r * 0.7), (mid, r * 1.35), (q, r * 0.55)], 5, m);
        }
    }
    /// A jaw: teeth along a line, looking along `out`.
    pub fn teeth(&mut self, a: P3, b: P3, out: P3, n: usize, long: f32, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let w = (q - p).length() / n as f32;
        for i in 0..n {
            let c = p.lerp(q, (i as f32 + 0.5) / n as f32);
            let l = long * (0.8 + 0.4 * self.dice.f());
            self.cone((c - v(out) * 0.02).into(), (c + v(out).normalize_or(Vec3::Y) * l).into(), w * 0.52, w * 0.10, 5, m);
        }
    }
    /// A dial on a face: brass round it, a pale card, marks; its needle is a part of its own (`turn` about z of the part).
    pub fn dial(&mut self, name: &str, at: P3, out: P3, r: f32) -> crate::kit::Id {
        let x = seat(v(at), v(out));
        // z along out
        self.within(x, |k| {
            k.tube([0.0, -0.02, 0.0], [0.0, 0.035, 0.0], r, 10, S::BRASS);
            k.tube([0.0, 0.0, 0.0], [0.0, 0.04, 0.0], r * 0.82, 10, S::ENAMEL.rust(0.05, 3.0)).draw(crate::kit::F::Ends, |t, _| {
                let c = (t.w / 2, t.h / 2);
                for i in 0..9 {
                    let a = (i as f32 / 8.0 * 270.0 - 225.0).to_radians();
                    let q = t.w as f32 * 0.40;
                    let red = i > 6;
                    t.put(c.0 + (a.cos() * q) as i32, c.1 + (a.sin() * q) as i32, if red { [170, 26, 18, 255] } else { [24, 22, 20, 255] });
                }
            });
            let b = k.bone_r(name, [0.0, 0.045, 0.0], [-90.0, 0.0, 0.0]);
            k.on(b, |k| { k.cube([0.0, r * 0.26, 0.0], [r * 0.09, r * 0.78, 0.012], S::ENAMEL_RED); k.tube([0.0, 0.0, -0.012], [0.0, 0.0, 0.012], r * 0.12, 6, S::BRASS); });
            b
        })
    }
    /// Rivets in a row along a line on a face.
    pub fn rivets(&mut self, a: P3, b: P3, out: P3, n: usize, r: f32, m: Stuff) {
        let one = self.cast(|k| { k.cone([0.0, -0.01, 0.0], [0.0, r * 0.8, 0.0], r, r * 0.55, 5, m); });
        for i in 0..n {
            let c = v(a).lerp(v(b), if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 });
            self.put(&one, seat(c, v(out)));
        }
    }
    /// A cage lamp: a bulb behind bars, hanging down or standing out along `out`. It gives light.
    pub fn cage_lamp(&mut self, at: P3, out: P3, r: f32, bulb: Stuff, rgb: [f32; 3], reach: f32) {
        let x = seat(v(at), v(out));
        self.within(x, |k| {
            k.tube([0.0, -0.02, 0.0], [0.0, r * 0.7, 0.0], r * 0.9, 8, S::IRON);
            k.lathe([0.0, r * 0.6, 0.0], [0.0, 1.0, 0.0], &[[r * 0.42, 0.0], [r * 0.62, r * 0.6], [r * 0.50, r * 1.2], [r * 0.2, r * 1.5]], 6, bulb);
            for i in 0..4 {
                let a = i as f32 / 4.0 * TAU;
                let (c, s) = (a.cos() * r * 0.86, a.sin() * r * 0.86);
                k.beam([c, r * 0.6, s], [c * 0.8, r * 2.1, s * 0.8], 0.016, 0.016, S::IRON);
            }
            k.tube([0.0, r * 2.08, 0.0], [0.0, r * 2.16, 0.0], r * 0.80, 8, S::IRON);
            k.lamp([0.0, r * 1.2, 0.0], rgb, reach);
        });
    }
}

/// A point so far along a row of points, and which way it goes there.
pub fn along(p: &[Vec3], s: f32) -> (Vec3, Vec3) {
    let mut left = s.max(0.0);
    for w in p.windows(2) {
        let l = (w[1] - w[0]).length();
        if left <= l || l < 1e-6 && left <= 0.0 {
            return (w[0].lerp(w[1], if l > 1e-6 { left / l } else { 0.0 }), (w[1] - w[0]).normalize_or(Vec3::Y));
        }
        left -= l;
    }
    let n = p.len();
    (p[n - 1], (p[n - 1] - p[n - 2]).normalize_or(Vec3::Y))
}
/// A soft line through some points: `n` pieces to each stretch.
pub fn curve(p: &[Vec3], n: usize) -> Vec<Vec3> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let g = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        for j in 0..n {
            let t = j as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(0.5 * (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2 + (b * 3.0 - a - c * 3.0 + d) * t3));
        }
    }
    out.push(p[p.len() - 1]);
    out
}

/// For whoever turns something by hand: about an axis, so many degrees.
pub fn about(axis: Vec3, deg: f32) -> Quat {
    Quat::from_axis_angle(axis.normalize_or(Vec3::Y), deg.to_radians())
}

