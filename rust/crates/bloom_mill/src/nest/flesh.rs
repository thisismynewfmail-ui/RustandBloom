//! Shapes that things in a nest are put together from, besides what is on the bench already: feelers, bundles of them, eyes that shine, slits with a light behind them, webs, sacks, and the
//! pattern that goes over their floors.

use super::stuff as N;
use crate::kit::{across, Bench, Cut, F, P3, TEXEL};
use crate::paint::{shine, Stuff, Tile};
use crate::shapes::curve;
use glam::{Affine3A, Mat3, Quat, Vec3};

fn v(p: P3) -> Vec3 {
    Vec3::from(p)
}
/// 0 .. 1, always the same for the same two numbers.
pub fn roll(seed: u64, a: i64, b: i64) -> f32 {
    crate::dice::at(a as i32, b as i32, seed)
}

/// How somebody bends a row of points out of line, the same way every time: so far, and by whose dice.
pub fn wander(path: &[P3], by: f32, seed: u32) -> Vec<P3> {
    let n = path.len();
    path.iter().enumerate().map(|(i, p)| {
        if i == 0 || i + 1 == n { return *p; }
        let h = |k: i64| roll(seed as u64 ^ 0xF1E5, i as i64, k) - 0.5;
        [p[0] + h(1) * by * 2.0, p[1] + h(2) * by * 2.0, p[2] + h(3) * by * 2.0]
    }).collect()
}

impl Bench {
    /// Something long that tapers and never lies quite straight: through these points, smoothly, so thick at its root and at its tip.
    pub fn feeler(&mut self, path: &[P3], from: f32, to: f32, n: usize, m: Stuff) -> Cut<'_> {
        let pts = curve(&path.iter().map(|p| v(*p)).collect::<Vec<_>>(), 5);
        let l = (pts.len() - 1).max(1) as f32;
        let line: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(i, p)| { let t = i as f32 / l; (*p, from + (to - from) * t.powf(0.85)) }).collect();
        self.gut(&line, n, m)
    }
    /// The same with rings that stand out all along it: a hose that has grown.
    pub fn ringed(&mut self, path: &[P3], from: f32, to: f32, step: f32, n: usize, m: Stuff) {
        let pts = curve(&path.iter().map(|p| v(*p)).collect::<Vec<_>>(), 6);
        let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let k = ((long / step) as usize).clamp(3, 120);
        let line: Vec<(Vec3, f32)> = (0..=k).map(|i| { let t = i as f32 / k as f32; let r = from + (to - from) * t; (crate::shapes::along(&pts, long * t).0, if i & 1 == 0 { r } else { r * 0.80 }) }).collect();
        self.gut(&line, n, m);
    }
    /// So many of them side by side from one place to another, each on a way of its own.
    #[allow(clippy::too_many_arguments)]
    pub fn bundle(&mut self, a: P3, b: P3, n: usize, spread: f32, r: f32, sag: P3, m: Stuff) {
        let (p, q) = (v(a), v(b));
        let (x, y, _) = across(q - p);
        for i in 0..n {
            let t = i as f32 * 2.399;
            let far = spread * ((i as f32 + 0.5) / n as f32).sqrt();
            let o = (x * t.cos() + y * t.sin()) * far;
            let k = 0.55 + 0.9 * self.dice.f();
            let mid = (p + q) * 0.5 + v(sag) * k + o * (1.3 + 0.8 * self.dice.f());
            let r = r * (0.7 + 0.6 * self.dice.f());
            self.feeler(&[(p + o * 0.7).into(), ((p + mid) * 0.5 + o * 0.3).into(), mid.into(), ((q + mid) * 0.5 + o * 0.3).into(), (q + o * 0.7).into()], r, r * 0.85, 5, m);
        }
    }
    /// An eye: a socket that stands out a little, and something in it that shines.
    pub fn eye(&mut self, at: P3, out: P3, r: f32, rim: Stuff, light: Stuff) {
        let (c, d) = (v(at), v(out).normalize_or(Vec3::NEG_Z));
        self.lathe((c - d * r * 0.9).into(), d.into(), &[[r * 1.35, 0.0], [r * 1.42, r * 0.7], [r * 1.05, r * 1.15]], 8, rim);
        self.lathe((c + d * r * 0.10).into(), d.into(), &[[r * 0.92, 0.0], [r * 0.80, r * 0.32], [r * 0.34, r * 0.52]], 8, light);
    }
    /// A slit in something, long along `up`, with a light in it; its lips stand out.
    pub fn slit(&mut self, at: P3, out: P3, up: P3, long: f32, wide: f32, lips: Stuff, light: Stuff) {
        let z = v(out).normalize_or(Vec3::NEG_Z);
        let y = { let u = v(up); (u - z * u.dot(z)).normalize_or(across(z).1) };
        let x = y.cross(z);
        self.within(Affine3A::from_mat3_translation(Mat3::from_cols(x, y, z), v(at)), |k| {
            k.cube([0.0, 0.0, 0.004], [wide, long, 0.012], light);
            for s in [-1.0, 1.0] {
                let n = 5;
                let line: Vec<(Vec3, f32)> = (0..=n).map(|i| { let t = i as f32 / n as f32 * 2.0 - 1.0; (Vec3::new(s * (wide * 0.5 + wide * 0.35 * (1.0 - t * t)), t * long * 0.54, 0.006), wide * (0.30 + 0.20 * (1.0 - t * t))) }).collect();
                k.gut(&line, 5, lips);
            }
        });
    }
    /// What has been spun from one edge to another: strands that branch, with holes between them. (`a` to `b` is where it hangs, `down` how far and which way.)
    pub fn web(&mut self, a: P3, b: P3, down: P3, n: usize, r: f32, m: Stuff) {
        let (p, q, d) = (v(a), v(b), v(down));
        let mut last: Option<Vec3> = None;
        for i in 0..n {
            let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
            let c = p.lerp(q, t);
            let l = 0.45 + 0.55 * self.dice.f();
            let end = c + d * l + (q - p) * (self.dice.f() - 0.5) * 0.10;
            let mid = (c + end) * 0.5 + (q - p) * (self.dice.f() - 0.5) * 0.08;
            self.feeler(&[c.into(), mid.into(), end.into()], r * 1.5, r * 0.35, 4, m);
            if let Some(o) = last { if self.dice.f() < 0.8 { self.feeler(&[o.into(), ((o + mid) * 0.5 + d * 0.06).into(), mid.into()], r * 0.7, r * 0.6, 4, m); } }
            last = Some(mid);
        }
    }
    /// A sack: something that hangs full, broad below, with folds from where it is gathered. `r` is how wide it is at its widest.
    pub fn sack(&mut self, top: P3, long: f32, r: f32, m: Stuff) -> Cut<'_> {
        let c = v(top);
        let line = [[0.16, 0.0], [0.30, 0.06], [0.55, 0.22], [0.84, 0.46], [1.0, 0.68], [0.92, 0.84], [0.60, 0.96], [0.12, 1.0]];
        let rings: Vec<Vec<Vec3>> = line.iter().map(|q| Bench::round(c - Vec3::Y * q[1] * long, Vec3::NEG_Y, r * q[0], 10)).collect();
        self.skin(&rings, [true, true], m)
    }
    /// A slab with their pattern on it: lines that turn at right angles into one another, over and over, sunk into the face or standing out of it.
    pub fn patterned(&mut self, c: P3, s: P3, deg: P3, m: Stuff, on: F, light: Option<Stuff>) {
        self.cube_r(c, s, deg, m).draw(on, |t, d| meander(t, 8, light, d.f()));
    }
}

/// Their pattern, laid over a painting: a key that winds into itself and out again, in squares of `step`; if there is a light in it, here and there it shines.
pub fn meander(t: &mut Tile, step: i32, light: Option<Stuff>, lit: f32) {
    // one square of it, eight by eight: where the groove runs
    const KEY: [&[u8; 8]; 8] = [b"#######.", b"#.....#.", b"#.###.#.", b"#.#.#.#.", b"#.#...#.", b"#.#####.", b"#.......", b"########"];
    for v in 0..t.h {
        for u in 0..t.w {
            let (x, y) = (u.rem_euclid(step * 2) * 4 / step, v.rem_euclid(step * 2) * 4 / step);
            // (every other square is turned over, so that the line goes on from one into the next)
            let flip = (u.div_euclid(step * 2) + v.div_euclid(step * 2)) & 1 == 1;
            let (a, b) = if flip { (7 - x, y) } else { (x, y) };
            let groove = KEY[(b.clamp(0, 7)) as usize][(a.clamp(0, 7)) as usize] == b'#';
            if groove {
                t.lift(u, v, -1.7);
                if let Some(l) = light {
                    let h = roll(0x3E4D, (u.div_euclid(step * 2)) as i64, (v.div_euclid(step * 2)) as i64 + (lit * 977.0) as i64);
                    if h < 0.34 { let c = l.ramp[(2.0 + 3.0 * roll(0x3E4E, u as i64, v as i64)) as usize]; t.put(u, v, [(c >> 16) as u8, (c >> 8) as u8, c as u8, shine(l.glow * (0.55 + 0.45 * h / 0.34))]); }
                }
            } else if v > 0 {
                t.lift(u, v, 0.4);
            }
        }
    }
}

/// Signs of theirs in a row on a face, `size` squares to a stroke: five by five, the same on both sides of its middle.
pub fn runes(t: &mut Tile, at: (i32, i32), n: i32, size: i32, down: bool, light: Stuff, seed: u64) {
    for i in 0..n {
        let (u0, v0) = if down { (at.0, at.1 + i * 7 * size) } else { (at.0 + i * 7 * size, at.1) };
        for y in 0..5 {
            for x in 0..5i32 {
                let c = (x - 2).abs() as i64;
                let on = roll(seed ^ 0x51C9, i as i64 * 31 + y as i64, c) > if c == 0 { 0.30 } else { 0.50 };
                if on {
                    let c = light.ramp[4];
                    t.rect(u0 + x * size, v0 + y * size, size, size, [(c >> 16) as u8, (c >> 8) as u8, c as u8, shine(light.glow)]);
                }
            }
        }
    }
}

/// So many squares of paint to so many metres.
pub fn sq(m: f32) -> i32 {
    (m / TEXEL).round() as i32
}
/// Turned about y, and then about x: for things that stand round something.
pub fn facing(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(pitch.to_radians())
}
/// (the stuffs that shine, by number: 0 the green of the slits, 1 the red of eyes, 2 the violet of signs, 3 what holds)
pub fn glow(i: usize) -> Stuff {
    N::GLOWS[i % 4]
}
