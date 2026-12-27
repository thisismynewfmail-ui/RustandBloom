//! What animals wear on their heads and necks: antlers, horns, ivory, manes, beards.
//!
//! Each sort hangs on one bone, so that a cow, a calf and a bull are the same mesh with that bone drawn
//! out as far as it has grown.

use super::four::{Four, FourForm, Horn, Mane};
use super::shop::*;
use glam::{Quat, Vec3};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A bent rod that thins from `r0` to `r1`.
pub fn beam(s: &mut Shop, reg: Reg, b: u8, p: &[Vec3], r0: f32, r1: f32) {
    let n = p.len() as f32 - 1.0;
    let r: Vec<Ring> = p.iter().enumerate().map(|(i, c)| { let r = r0 + (r1 - r0) * (i as f32 / n).powf(0.8); Ring::new(*c, r, r, r, 0.2, b) }).collect();
    s.tube(reg, v(0.05, 0.1, 1.0), &r, [None, Some(reg)]);
}

fn along(p: &[Vec3], t: f32) -> Vec3 {
    let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
    let i = (x as usize).min(p.len() - 2);
    p[i].lerp(p[i + 1], x - i as f32)
}

/// `hp` turns a place on the head (right, up, forward) into one on the animal.
pub fn grow(s: &mut Shop, q: &Four, b: u8, hp: &dyn Fn(f32, f32, f32) -> Vec3, tilt: Quat) {
    let (kind, h) = q.horn;
    if h <= 0.0 {
        return;
    }
    let [sw, sh, sl] = q.skull;
    let front = sl * 0.66;
    for x in [-1.0f32, 1.0] {
        let root = hp(x * sw * 0.22, sh * 0.46, sl * 0.06);
        // sideways, up, and back, in heights of the horn
        let path = |v3: &[[f32; 3]]| v3.iter().map(|p| root + v(x * p[0], p[1], p[2]) * h).collect::<Vec<_>>();
        match kind {
            Horn::None => {}
            Horn::Antler(n) => {
                let elk = h > 18.0;
                let p = if elk { path(&[[0.0, -0.02, 0.0], [0.12, 0.20, 0.12], [0.26, 0.44, 0.30], [0.36, 0.72, 0.46], [0.34, 1.0, 0.52], [0.26, 1.22, 0.50]]) } else { path(&[[0.0, -0.03, 0.0], [0.16, 0.24, 0.20], [0.42, 0.52, 0.24], [0.52, 0.82, 0.06], [0.42, 1.04, -0.14]]) };
                let r = (h * 0.052).max(0.55);
                beam(s, Reg::Horn, b, &p, r * 1.25, r * 0.45);
                for i in 0..n {
                    let t = if n == 1 { 0.4 } else { 0.05 + 0.80 * i as f32 / (n - 1) as f32 };
                    let c = along(&p, t);
                    let l = h * if elk { 0.38 } else { 0.32 } * (1.0 - 0.45 * t) * if i == 1 && elk { 0.8 } else { 1.0 };
                    let d = if elk { v(x * 0.10 + x * 0.25 * t, 0.42 + 0.50 * t, -0.95 + 0.60 * t) } else { v(-x * 0.10, 0.94, -0.30 + 0.1 * t) };
                    let e = c + d.normalize() * l;
                    beam(s, Reg::Horn, b, &[c, c.lerp(e, 0.55) - v(0.0, l * 0.05, 0.0), e], r * 0.85, r * 0.3);
                }
            }
            Horn::Palm => {
                let r = h * 0.055;
                beam(s, Reg::Horn, b, &path(&[[0.0, -0.02, 0.0], [0.20, 0.02, 0.05], [0.42, 0.08, 0.08]]), r * 1.3, r * 1.1);
                let c = |a: f32, y: f32, z: f32| root + v(x * a, y, z) * h;
                let g = |c: Vec3, w: f32| Ring::new(c, w * h, 0.5, 0.5, 0.2, b);
                // the hand: broad fore and aft, thin through
                let (o, up) = (v(x * 0.92, 0.40, 0.0).normalize(), v(-x * 0.40, 0.92, 0.0).normalize());
                let rings = [g(c(0.38, 0.06, 0.08), 0.08), g(c(0.58, 0.16, 0.08), 0.24), g(c(0.80, 0.30, 0.10), 0.32), g(c(0.96, 0.44, 0.10), 0.27)];
                let _ = o;
                s.tube(Reg::Horn, up, &rings, [Some(Reg::Horn), Some(Reg::Horn)]);
                for (i, (a, y, z, dx, dy, dz, l)) in [(0.56, 0.14, -0.14, 0.2, 0.6, -1.0, 0.26), (0.40, 0.08, -0.02, 0.0, 0.5, -1.0, 0.24), (0.76, 0.28, -0.20, 0.5, 0.9, -0.7, 0.24), (0.94, 0.42, -0.12, 0.8, 1.0, -0.3, 0.24), (0.99, 0.46, 0.02, 0.9, 1.0, 0.0, 0.22), (0.99, 0.46, 0.16, 0.9, 1.0, 0.3, 0.22), (0.92, 0.41, 0.30, 0.7, 0.9, 0.8, 0.20)].into_iter().enumerate() {
                    let p = c(a, y, z);
                    let d = v(x * dx, dy, dz).normalize() * l * h * (1.0 - 0.02 * i as f32);
                    beam(s, Reg::Horn, b, &[p, p + d * 0.6 + v(0.0, h * 0.01, 0.0), p + d], r * 0.75, r * 0.25);
                }
            }
            Horn::Rein => {
                let p = path(&[[0.0, -0.02, 0.0], [0.18, 0.22, 0.26], [0.34, 0.54, 0.40], [0.40, 0.88, 0.26], [0.34, 1.14, 0.02], [0.24, 1.28, -0.16]]);
                let r = (h * 0.040).max(0.5);
                beam(s, Reg::Horn, b, &p, r * 1.2, r * 0.6);
                let tine = |s: &mut Shop, t: f32, d: Vec3, l: f32| {
                    let c = along(&p, t);
                    beam(s, Reg::Horn, b, &[c, c + d.normalize() * l * h * 0.6, c + d.normalize() * l * h], r * 0.8, r * 0.3);
                };
                tine(s, 0.10, v(x * 0.2, 0.35, -1.0), if x > 0.0 { 0.30 } else { 0.18 });
                tine(s, 0.24, v(x * 0.35, 0.40, -1.0), 0.28);
                tine(s, 0.50, v(x * 0.1, 0.35, 1.0), 0.14);
                for (t, l) in [(0.74, 0.20), (0.86, 0.22), (0.97, 0.18)] {
                    tine(s, t, v(-x * 0.1, 1.0, 0.45), l);
                }
                // a shovel over the nose, for the snow
                if x > 0.0 {
                    let c = along(&p, 0.10) + v(0.2, 0.35, -1.0).normalize() * h * 0.28;
                    s.leaf(Reg::Horn, [c + v(0.0, -h * 0.07, 0.0), c + v(0.0, h * 0.08, 0.0), c + v(0.0, h * 0.11, -h * 0.10), c + v(0.0, -h * 0.08, -h * 0.09)], b, 1.0);
                }
            }
            Horn::Scimitar | Horn::Goat => {
                let (a, r) = if kind == Horn::Scimitar { (2.1f32, h * 0.085) } else { (1.35, h * 0.10) };
                let rad = h / a;
                let p: Vec<Vec3> = (0..7).map(|i| { let t = i as f32 / 6.0; let o = t * a; root + v(x * h * (0.02 + 0.14 * t * t), rad * o.sin(), rad * (1.0 - o.cos())) }).collect();
                let n = p.len() as f32 - 1.0;
                let rings: Vec<Ring> = p.iter().enumerate().map(|(i, c)| { let k = 1.0 - 0.80 * i as f32 / n; Ring::new(*c, r * k * 0.72, r * k * 1.1, r * k * 1.1, 0.16, b) }).collect();
                s.tube(Reg::Horn, Vec3::NEG_Z, &rings, [None, Some(Reg::Horn)]);
            }
            Horn::Hook => beam(s, Reg::Horn, b, &path(&[[0.0, -0.05, 0.0], [0.03, 0.44, -0.02], [0.06, 0.82, 0.0], [0.08, 1.0, 0.16], [0.09, 0.92, 0.34], [0.10, 0.74, 0.38]]), 0.62, 0.22),
            Horn::Lyre => beam(s, Reg::Horn, b, &path(&[[0.0, -0.05, 0.0], [0.08, 0.26, 0.12], [0.22, 0.52, 0.26], [0.26, 0.76, 0.26], [0.18, 0.92, 0.16], [0.12, 1.02, 0.06]]), 0.80, 0.24),
            Horn::Spear => beam(s, Reg::Horn, b, &path(&[[0.0, -0.03, 0.0], [0.05, 0.40, 0.30], [0.10, 0.82, 0.60]]), 0.86, 0.22),
            Horn::Bull => {
                let root = hp(x * sw * 0.40, sh * 0.34, sl * 0.02);
                let p: Vec<Vec3> = [[0.0f32, 0.0, 0.0], [0.42, 0.04, 0.02], [0.74, 0.20, -0.08], [0.82, 0.52, -0.22]].iter().map(|p| root + v(x * p[0], p[1], p[2]) * h).collect();
                beam(s, Reg::Horn, b, &p, h * 0.15, h * 0.05);
            }
            Horn::Sweep => {
                let root = hp(x * sw * 0.18, sh * 0.44, sl * 0.10);
                let p: Vec<Vec3> = [[0.0f32, 0.02, 0.0], [0.34, -0.02, 0.10], [0.70, -0.02, 0.26], [0.96, 0.14, 0.42], [0.98, 0.42, 0.50], [0.84, 0.60, 0.50]].iter().map(|p| root + v(x * p[0], p[1], p[2]) * h).collect();
                let n = p.len() as f32 - 1.0;
                let rings: Vec<Ring> = p.iter().enumerate().map(|(i, c)| { let k = 1.0 - 0.86 * i as f32 / n; Ring::new(*c, h * 0.15 * k + 0.2, h * 0.09 * k + 0.2, h * 0.09 * k + 0.2, 0.12, b) }).collect();
                s.tube(Reg::Horn, Vec3::Y, &rings, [None, Some(Reg::Horn)]);
            }
            Horn::Curl => {
                let c = root + v(x * h * 0.16, -h * 0.05, h * 0.20);
                let p: Vec<Vec3> = (0..9).map(|i| { let t = i as f32 / 8.0; let a = 1.9 - t * 5.0; let r = h * (0.36 - 0.10 * t); c + v(x * h * 0.34 * t, a.sin() * r, -a.cos() * r) }).collect();
                beam(s, Reg::Horn, b, &p, h * 0.115, h * 0.035);
            }
            Horn::Knob => {
                let e = root + v(x * h * 0.08, h, h * 0.18);
                beam(s, Reg::Head, b, &[root, root.lerp(e, 0.8)], 1.0, 0.9);
                s.block(Reg::Tuft, root.lerp(e, 0.9), v(2.3, 2.2, 2.3), Quat::IDENTITY, [1.0, 1.0], b);
            }
            Horn::Boar => {
                let [mw, mh, ml, drop] = q.snout;
                let root = hp(x * mw * 0.46, -sh * 0.12 - drop - mh * 0.44, front + ml * 0.52);
                let p: Vec<Vec3> = [[0.0f32, 0.0, 0.0], [0.42, 0.34, 0.02], [0.52, 0.74, 0.16], [0.36, 1.04, 0.34]].iter().map(|p| root + v(x * p[0], p[1], p[2]) * h).collect();
                beam(s, Reg::Tooth, b, &p, h * 0.13, h * 0.04);
            }
            Horn::Tusk(round) => {
                let root = hp(x * sw * 0.26, -sh * 0.34, front * 0.9);
                let pts: &[[f32; 3]] = if round { &[[0.0, 0.0, 0.0], [0.13, -0.26, -0.13], [0.27, -0.42, -0.38], [0.34, -0.40, -0.66], [0.31, -0.22, -0.88], [0.17, -0.02, -0.94], [0.02, 0.10, -0.86]] } else { &[[0.0, 0.0, 0.0], [0.06, -0.34, -0.26], [0.10, -0.50, -0.62], [0.08, -0.46, -0.98]] };
                let p: Vec<Vec3> = pts.iter().map(|p| root + v(x * p[0], p[1], p[2]) * h).collect();
                beam(s, Reg::Tooth, b, &p, if round { h * 0.052 } else { h * 0.085 }, if round { h * 0.018 } else { h * 0.028 });
            }
            Horn::Sabre => {
                let [mw, mh, ml, drop] = q.snout;
                let root = hp(x * mw * 0.36, -sh * 0.12 - drop - mh * 0.30, front + ml * 0.80);
                let p: Vec<Vec3> = [[0.0f32, 0.0, 0.0], [0.02, -0.5, 0.02], [0.02, -1.0, 0.16]].iter().map(|p| root + tilt * (v(x * p[0], p[1], p[2]) * h)).collect();
                beam(s, Reg::Tooth, b, &p, h * 0.12, h * 0.03);
            }
        }
    }
}

/// `line` is where the neck starts, which way it goes, and for how long.
pub fn mane(s: &mut Shop, q: &Four, f: &FourForm, line: (Vec3, Vec3, f32), hp: &dyn Fn(f32, f32, f32) -> Vec3, tilt: Quat) {
    let (kind, h) = q.mane;
    if h <= 0.0 {
        return;
    }
    let (n0, dir, nl) = line;
    let [sw, sh, sl] = q.skull;
    let [n1, n2] = f.neck;
    let up = Vec3::X.cross(dir).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 { -up } else { up };
    let depth = |t: f32| (q.neck[2] + (q.neck[3] - q.neck[2]) * t.max(0.0).powf(0.8)) * 0.5;
    // along the top of the neck: 0 at the withers, 1 behind the ears
    let bone = |t: f32| if t < 0.10 { (f.chest, n1, 0.5) } else if t < 0.45 { (n1, n1, 0.0) } else if t < 0.62 { (n1, n2, 0.5) } else if t < 0.94 { (n2, n2, 0.0) } else { (n2, f.head, 0.7) };
    let sag = |t: f32| v(0.0, -q.bow * (t * std::f32::consts::PI).sin(), 0.0);
    let crest = |t: f32, k: f32| n0 + dir * nl * t + sag(t) + up * (depth(t) * 0.96 + k);
    let belly = |t: f32, k: f32| n0 + dir * nl * t + sag(t) - up * (depth(t) * 0.90 + k);
    match kind {
        Mane::None => {}
        Mane::Crest => {
            let n = 6;
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let l = |t: f32| h * (0.62 + 0.38 * (t * 3.1).sin().max(0.0));
                s.sheet(Reg::Mane, [crest(a, 0.0), crest(b, 0.0), crest(b, l(b)), crest(a, l(a))], [bone(a), bone(b), bone(b), bone(a)], 1.6);
            }
            // and on down the back
            if q.hunts || q.horn.0 == Horn::Boar {
                let z = |t: f32| v(0.0, q.leg + q.deep + q.hump * (1.0 - t) - 0.3 - q.slope * t * 0.7, -q.long * 0.36 + q.long * 0.72 * t);
                for i in 0..5 {
                    let (a, b) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
                    let w = |t: f32| if t < 0.35 { f.chest } else { f.hips };
                    let l = |t: f32| v(0.0, h * (0.9 - 0.6 * t), h * 0.3);
                    s.sheet(Reg::Mane, [z(a), z(b), z(b) + l(b), z(a) + l(a)], [(w(a), w(a), 0.0), (w(b), w(b), 0.0), (w(b), w(b), 0.0), (w(a), w(a), 0.0)], 1.6);
                }
            }
        }
        Mane::Hang => {
            let n = 6;
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let out = |t: f32| crest(t, -0.4) + v(depth(t) * q.slim + 0.9, -h * (0.75 + 0.25 * (t * 9.0).sin()), 0.6);
                s.sheet(Reg::Mane, [crest(a, 0.2), crest(b, 0.2), out(b), out(a)], [bone(a), bone(b), bone(b), bone(a)], 2.4);
                s.sheet(Reg::Mane, [crest(a, 0.0), crest(b, 0.0), crest(b, 1.4), crest(a, 1.4)], [bone(a), bone(b), bone(b), bone(a)], 1.0);
            }
            let p = hp(0.0, sh * 0.52, sl * 0.02);
            s.leaf(Reg::Mane, [p + v(-1.6, 0.0, 0.0), p + v(1.6, 0.0, 0.0), hp(1.0, sh * 0.50, sl * 0.62), hp(-1.2, sh * 0.50, sl * 0.62)], f.head, 2.0);
        }
        Mane::Lion => {
            let g = |t: f32, k: f32| { let b = bone(t); Ring::new(n0 + dir * nl * t - up * h * 0.16, depth(t) * q.slim + h * k * 0.82, depth(t) + h * k * 0.62, depth(t) + h * k * 1.15, 0.34, b.0).on(b.0, b.1, b.2) };
            s.tube(Reg::Mane, Vec3::Y, &[g(0.02, 0.30), g(0.28, 0.86), g(0.62, 1.0), g(0.92, 0.92), g(1.06, 0.50)], [None, None]);
            // a wreath round the face, longer below
            let n = 12;
            for i in 0..n {
                let at = |k: f32| (k + 0.5) / n as f32 * std::f32::consts::TAU;
                let e = |a: f32, r: f32, z: f32| hp(a.sin() * (sw * 0.48 + r), a.cos() * (sh * 0.50 + r) - sh * 0.06, z);
                let long = |a: f32| h * (0.75 + 0.45 * (0.5 - 0.5 * a.cos()));
                let (a, b) = (at(i as f32 - 0.55), at(i as f32 + 0.55));
                s.leaf(Reg::Mane, [e(a, -0.5, sl * 0.16), e(b, -0.5, sl * 0.16), e(b, long(b), -sl * 0.16), e(a, long(a), -sl * 0.16)], f.head, 2.0);
            }
            let c = n0 - up * depth(0.0) * 0.5;
            s.leaf(Reg::Mane, [c + v(-h * 0.5, 0.0, 0.0), c + v(h * 0.5, 0.0, 0.0), c + v(h * 0.3, -h * 1.5, -1.0), c + v(-h * 0.3, -h * 1.5, -1.0)], f.chest, 3.0);
        }
        Mane::Ruff => {
            let g = |t: f32, k: f32| { let b = bone(t); Ring::new(n0 + dir * nl * t, depth(t) * q.slim + h * k, depth(t) + h * k * 0.6, depth(t) + h * k, 0.3, b.0).on(b.0, b.1, b.2) };
            s.tube(Reg::Mane, Vec3::Y, &[g(0.10, 0.05), g(0.40, 0.42), g(0.76, 0.46), g(1.0, 0.10)], [None, None]);
            for x in [-1.0f32, 1.0] {
                let p = |y: f32, z: f32, o: f32| hp(x * (sw * 0.46 + o), y * sh, z * sl);
                s.leaf(Reg::Mane, [p(0.12, 0.10, -0.2), p(-0.36, 0.16, -0.4), p(-0.62, -0.18, h * 0.62), p(-0.02, -0.26, h * 0.5)], f.head, 1.8);
            }
        }
        Mane::Beard => {
            let [_, mh, ml, drop] = q.snout;
            let front = sl * 0.66;
            let y = -sh * 0.12 - drop - mh * 0.62;
            let (a, b) = (hp(0.0, y, front + ml * 0.62), hp(0.0, y - 0.4, front - ml * 0.05));
            s.leaf(Reg::Mane, [a, b, b + v(0.0, -h * 0.92, 0.6), a + v(0.0, -h, 0.4)], f.jaw, 2.4);
            s.leaf(Reg::Mane, [a.lerp(b, 0.3) + v(-1.0, 0.0, 0.0), a.lerp(b, 0.3) + v(1.0, 0.0, 0.0), a.lerp(b, 0.4) + v(0.5, -h * 0.9, 0.3), a.lerp(b, 0.4) + v(-0.5, -h * 0.9, 0.3)], f.jaw, 2.0);
        }
        Mane::Bell => {
            let c = belly(0.80, -1.2);
            let r = |k: f32, w: f32| Ring::new(c + v(0.0, -h * k, 0.0), w * 0.6, w, w, 0.24, n2);
            s.tube(Reg::Mane, Vec3::NEG_Z, &[r(-0.1, 2.2), r(0.4, 1.5), r(1.0, 0.7)], [None, Some(Reg::Mane)]);
            shoulders(s, q, f, h * 0.22);
        }
        Mane::Throat => {
            let n = 5;
            for i in 0..n {
                let (a, b) = (0.02 + 0.92 * i as f32 / n as f32, 0.02 + 0.92 * (i + 1) as f32 / n as f32);
                let l = |t: f32| v(0.0, -h * (0.55 + 0.45 * (t * 3.1).sin()), 0.0);
                s.sheet(Reg::Mane, [belly(a, -0.8), belly(b, -0.8), belly(b, -0.8) + l(b), belly(a, -0.8) + l(a)], [bone(a), bone(b), bone(b), bone(a)], 2.6);
            }
            let g = |t: f32, k: f32| { let b = bone(t); Ring::new(n0 + dir * nl * t, depth(t) * q.slim + h * k * 0.5, depth(t) + h * k * 0.16, depth(t) + h * k * 0.5, 0.26, b.0).on(b.0, b.1, b.2) };
            s.tube(Reg::Mane, Vec3::Y, &[g(0.0, 0.1), g(0.35, 0.42), g(0.75, 0.34), g(1.0, 0.04)], [None, None]);
        }
        Mane::Shag => {
            shoulders(s, q, f, h * 0.30);
            let g = |t: f32, k: f32| { let b = bone(t); Ring::new(n0 + dir * nl * t, depth(t) * q.slim + h * k * 0.3, depth(t) + h * k * 0.3, depth(t) + h * k * 0.5, 0.24, b.0).on(b.0, b.1, b.2) };
            s.tube(Reg::Mane, Vec3::Y, &[g(-0.1, 0.2), g(0.3, 0.6), g(0.8, 0.6), g(1.08, 0.4)], [Some(Reg::Mane), Some(Reg::Mane)]);
            // a wig, a beard, and trousers on the front legs
            let top = hp(0.0, sh * 0.44, sl * 0.10);
            s.block(Reg::Mane, top, v(sw * 0.86, sh * 0.34, sl * 0.62), tilt, [0.8, 0.78], f.head);
            for x in [-0.32f32, 0.0, 0.32] {
                let c = hp(x * sw, -sh * 0.42, sl * 0.40);
                s.leaf(Reg::Mane, [c + v(0.0, 0.6, -3.4), c + v(0.0, 0.6, 3.4), c + v(x, -h * 1.05, 2.0), c + v(x, -h * 1.2, -1.8)], f.jaw, 3.2);
            }
            for l in &f.legs[..2] {
                for (dx, dz) in [(0.0f32, -1.0f32), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0)] {
                    let o = v(dx, 0.0, dz) * q.limb[0] * 0.44;
                    let w = v(dz, 0.0, dx) * q.limb[0] * 0.42;
                    let c = l.hip.lerp(l.knee, 0.52) + o;
                    s.leaf(Reg::Mane, [c - w, c + w, c + w * 0.8 - v(0.0, h * 0.62, 0.0), c - w * 0.8 - v(0.0, h * 0.62, 0.0)], l.up, 2.6);
                }
            }
        }
        Mane::Skirt => {
            shoulders(s, q, f, h * 0.10);
            // hair down to its knees, all round
            let (w, z0, z1) = (q.wide * 0.5, -q.long * 0.48, q.long * 0.50);
            for x in [-1.0f32, 1.0] {
                let n = 7;
                for i in 0..n {
                    let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                    let w3 = |t: f32| if t < 0.42 { f.chest } else { f.hips };
                    let edge = |t: f32| w * (0.80 + 0.22 * (t * std::f32::consts::PI).sin());
                    let p = |t: f32, y: f32, o: f32| v(x * (edge(t) + o), y, z0 + (z1 - z0) * t);
                    let lo = |t: f32| q.leg + q.deep * 0.26 - h * (0.94 + 0.10 * (t * 17.0).sin());
                    let hi = q.leg + q.deep * 0.42;
                    s.sheet(Reg::Mane, [p(a, hi, 0.2), p(b, hi, 0.2), p(b, lo(b), 0.9), p(a, lo(a), 0.9)], [(w3(a), w3(a), 0.0), (w3(b), w3(b), 0.0), (w3(b), w3(b), 0.0), (w3(a), w3(a), 0.0)], 4.0);
                }
            }
            for (z, b) in [(z0 - 0.4, f.chest), (z1 + 0.2, f.hips)] {
                s.leaf(Reg::Mane, [v(-w * 0.8, q.leg + q.deep * 0.44, z), v(w * 0.8, q.leg + q.deep * 0.44, z), v(w * 0.7, q.leg + q.deep * 0.3 - h * 0.9, z), v(-w * 0.7, q.leg + q.deep * 0.3 - h * 0.9, z)], b, 4.0);
            }
            // a dome of it on the crown, and cheeks
            s.block(Reg::Mane, hp(0.0, sh * 0.50, -sl * 0.02), v(sw * 0.72, sh * 0.46, sl * 0.66), tilt, [0.72, 0.62], f.head);
            for x in [-1.0f32, 1.0] {
                let p = |y: f32, z: f32, o: f32| hp(x * (sw * 0.47 + o), y * sh, z * sl);
                s.leaf(Reg::Mane, [p(-0.10, 0.34, 0.2), p(-0.10, -0.30, 0.2), p(-0.92, -0.30, 1.0), p(-0.84, 0.30, 1.0)], f.head, 3.0);
            }
        }
        Mane::Quill => {
            // rows of them, lying back, that the back bone of the mane can raise
            let y = q.leg + q.deep;
            for i in 0..8 {
                let t = i as f32 / 7.0;
                let z = -q.long * 0.30 + q.long * 0.74 * t;
                let b = if t < 0.4 { f.chest } else { f.hips };
                for k in -4..=4 {
                    let a = k as f32 * 0.32 + if i % 2 == 0 { 0.16 } else { 0.0 };
                    let j = ((i * 7 + k * 13) as f32 * 1.7).sin();
                    let c = v(a.sin() * q.wide * 0.46, q.leg + q.deep * 0.5 + a.cos() * q.deep * 0.44, z);
                    let l = h * (0.72 + 0.40 * (t * 2.6).sin() + 0.10 * j);
                    let d = v(a.sin() * 0.55 + 0.08 * j, a.cos() * 0.62 + 0.10, 0.95).normalize() * l;
                    let w = v(a.cos(), -a.sin(), 0.0) * 0.36;
                    s.leaf(Reg::Horn, [c - w, c + w, c + d + w * 0.3, c + d - w * 0.3], b, 0.0);
                }
            }
            let _ = y;
        }
    }
}

/// Longer hair over the shoulders and the front of the chest.
fn shoulders(s: &mut Shop, q: &Four, f: &FourForm, k: f32) {
    let top = q.leg + q.deep + q.hump;
    let y = q.leg + q.deep * 0.62;
    let z = |t: f32| q.long * (0.5 - t);
    let w = q.wide * 0.5;
    let r = |t: f32, up: f32, low: f32, w: f32| Ring::new(v(0.0, y, z(t)), w, up - y, y - low, 0.24, f.chest);
    s.tube(
        Reg::Mane,
        Vec3::Y,
        &[
            r(0.54, q.leg + q.deep + q.hump * 0.3, q.leg + q.deep * 0.10, w * 0.96).on(f.hips, f.chest, 0.7),
            r(0.66, top - q.hump * 0.2 + k, q.leg - k * 0.4, w + k * 0.7),
            r(0.80, top + k, q.leg - k * 1.1, w + k * 0.8),
            r(0.93, top - q.deep * 0.08 - q.hump * 0.3 + k, q.leg - k * 0.5, w * 0.86 + k * 0.7),
            r(1.02, top - q.deep * 0.28 - q.hump * 0.4, q.leg + q.deep * 0.18, w * 0.56),
        ],
        [None, Some(Reg::Mane)],
    );
}
