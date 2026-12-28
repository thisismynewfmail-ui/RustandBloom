//! What runs, creeps and cracks through a surface: veins, fissures, rust, verdigris, moss, crust.
//!
//! A line where some noise crosses a half goes round in rings and looks like wiring. These wander: they set
//! out somewhere, bend, fork, grow thin and stop, and what leaves the picture on one side comes in again on
//! the other.

use super::*;

/// How a set of lines wanders.
#[derive(Clone, Copy)]
pub(super) struct Way {
    /// how many set out, and how far each goes, in texels
    pub n: usize,
    pub long: i32,
    /// texels from the middle to the edge where it begins; it ends at a third of that
    pub wide: f32,
    /// how much it turns at each step, how often it forks
    pub bend: f32,
    pub fork: f32,
    /// the way it would rather go (nothing: wherever it likes), and how much it would
    pub lean: Option<(f32, f32)>,
}

impl P {
    /// For every texel how deep it lies in one of the lines: 0 beside them all, 1 in the middle of one.
    pub(super) fn veins(&self, k: u64, w: Way) -> Vec<f32> {
        let mut r = Rng::new(self.s ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut f = vec![0.0f32; (N * N) as usize];
        let mut open: Vec<(f32, f32, f32, f32, i32)> = (0..w.n)
            .map(|_| {
                let (x, y, a) = (r.f32(), r.f32(), r.f32());
                (x * N as f32, y * N as f32, w.lean.map_or(a * std::f32::consts::TAU, |l| l.0 + a - 0.5), w.wide, w.long)
            })
            .collect();
        while let Some((mut x, mut y, mut a, wide, long)) = open.pop() {
            for i in 0..long {
                let q = wide * (1.0 - 0.66 * i as f32 / long as f32);
                let m = q.ceil() as i32 + 1;
                let (cx, cy) = (x.floor() as i32, y.floor() as i32);
                for dy in -m..=m {
                    for dx in -m..=m {
                        let d = ((cx + dx) as f32 + 0.5 - x).hypot((cy + dy) as f32 + 0.5 - y);
                        let v = 1.0 - d / (q + 0.5);
                        let o = &mut f[(wrap(cy + dy) * N + wrap(cx + dx)) as usize];
                        *o = o.max(v);
                    }
                }
                a += r.range(-w.bend, w.bend);
                if let Some((to, by)) = w.lean {
                    a += ((to - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) * by;
                }
                x += a.cos();
                y += a.sin();
                if long - i > 6 && r.chance(w.fork) {
                    let side = if r.chance(0.5) { 1.0 } else { -1.0 };
                    open.push((x, y, a + side * r.range(0.5, 1.1), q * 0.72, (long - i) * 3 / 5));
                }
            }
        }
        f
    }
    /// Lay those lines over the picture: `f` is given what is there and how deep in a line it is.
    pub(super) fn run(&mut self, k: u64, w: Way, f: impl Fn(&P, i32, i32, Rgb, f32) -> Rgb) {
        let v = self.veins(k, w);
        self.over(|p, x, y, c| {
            let d = v[(y * N + x) as usize];
            if d > 0.0 { f(p, x, y, c, d) } else { c }
        });
    }

    /// Rust: it begins in spots, eats its way in, and weeps downward. `amount` 0..1 of it. A flake of it is a flake: bright along
    /// its upper edge, brown where it has been longest, and what it has not reached is as it was.
    pub(super) fn rusted(&mut self, amount: f32) {
        let weep = self.veins(31, Way { n: 3 + (amount * 9.0) as usize, long: 9 + (amount * 9.0) as i32, wide: 1.3, bend: 0.15, fork: 0.04, lean: Some((std::f32::consts::FRAC_PI_2, 0.6)) });
        let r = tones(hx(0x9A5228), 1.05);
        let deep: Vec<i32> = (0..N * N)
            .map(|i| {
                let (x, y) = (i % N, i / N);
                let v = self.n(x, y, 5, 21) * 0.50 + self.n(x, y, 9, 22) * 0.34 + self.h(x / 2, y / 2, 25) * 0.16;
                let eaten = amount * 1.05 - v + weep[i as usize] * 0.16;
                if eaten < 0.0 { 0 } else { 1 + (eaten * 9.0) as i32 }
            })
            .collect();
        let at = |x: i32, y: i32| deep[(wrap(y) * N + wrap(x)) as usize];
        self.over(|p, x, y, c| {
            let d = at(x, y);
            if d == 0 {
                // (the iron beside it is stained)
                return if at(x, y - 1) > 0 || at(x - 1, y) > 0 { c.mix(hx(0x5A3424), 0.40) } else { c };
            }
            let lip = (at(x, y - 1) < d) as i32 - (at(x, y + 1) < d) as i32;
            r.at(([4, 3, 2, 2, 1, 2, 3][d.min(7) as usize - 1] + lip + p.fleck(x, y, 26, 0.26)).clamp(1, 5))
        });
    }

    /// Moss: in the joints first, then over the edges, thickest where water stands. `joint` says how near
    /// a texel is to one, 0..1.
    pub(super) fn mossed(&mut self, amount: f32, joint: impl Fn(&P, i32, i32) -> f32) {
        let r = ramp(hx(0x66823A), 0.066, 0.35);
        let j: Vec<f32> = (0..N * N).map(|i| joint(self, i % N, i / N)).collect();
        self.over(|p, x, y, c| {
            let v = p.n(x, y, 4, 41) * 0.42 + p.n(x, y, 9, 42) * 0.26 + p.h(x / 2, y / 2, 43) * 0.32;
            let on = amount - v + j[(y * N + x) as usize] * 0.30;
            if on > 0.07 {
                r.at((2.4 + on * 4.0).round() as i32 + p.streak(x, y, 44, 0.22, 0.20))
            } else if on > 0.0 {
                c.mix(hx(0x333F1E), 0.60)
            } else {
                c
            }
        });
    }
}
