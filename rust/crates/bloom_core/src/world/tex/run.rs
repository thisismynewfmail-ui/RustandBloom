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

    /// Rust: it begins in spots, eats its way in, and weeps downward. `amount` 0..1 of it.
    pub(super) fn rusted(&mut self, amount: f32) {
        let weep = self.veins(31, Way { n: 3 + (amount * 9.0) as usize, long: 9 + (amount * 9.0) as i32, wide: 1.3, bend: 0.15, fork: 0.04, lean: Some((std::f32::consts::FRAC_PI_2, 0.6)) });
        let r = Ramp::new(hx(0x8A4A26), 0.060, 0.45);
        self.over(|p, x, y, c| {
            let v = p.n(x, y, 5, 21) * 0.46 + p.n(x, y, 11, 22) * 0.30 + p.h(x / 2, y / 2, 25) * 0.24;
            let eaten = amount * 1.05 - v + weep[(y * N + x) as usize] * 0.16;
            if eaten < -0.06 {
                return c;
            }
            // a pale edge first, then orange, then the deep brown where it has been longest
            if eaten < 0.02 {
                return c.mix(hx(0xA8683A), 0.45);
            }
            let deep = (eaten * 7.0).min(3.0) + (p.h(x, y, 26) - 0.5) * 1.6 + (p.h(x / 2, y / 2, 27) - 0.5) * 1.4;
            r.at((4.6 - deep).round() as i32)
        });
    }

    /// Moss: in the joints first, then over the edges, thickest where water stands. `joint` says how near
    /// a texel is to one, 0..1.
    pub(super) fn mossed(&mut self, amount: f32, joint: impl Fn(&P, i32, i32) -> f32) {
        let r = Ramp::new(hx(0x66823A), 0.066, 0.35);
        let j: Vec<f32> = (0..N * N).map(|i| joint(self, i % N, i / N)).collect();
        self.over(|p, x, y, c| {
            let v = p.n(x, y, 4, 41) * 0.42 + p.n(x, y, 9, 42) * 0.26 + p.h(x / 2, y / 2, 43) * 0.32;
            let on = amount - v + j[(y * N + x) as usize] * 0.30;
            if on > 0.07 {
                r.at((2.2 + on * 5.0 + (p.h(x, y / 2, 44) - 0.5) * 2.4).round() as i32)
            } else if on > 0.0 {
                c.mix(hx(0x4E6230), 0.55)
            } else {
                c
            }
        });
    }

    /// Living meat: fibres under a skin that is wet in places, and the vessels in it. `veins` is how many
    /// and how thick.
    pub(super) fn quick(&mut self, base: Rgb, veins: f32) {
        let r = Ramp::new(base, 0.044, 0.35);
        self.paint(|p, x, y| {
            let sag = ((y as f32 / N as f32 * std::f32::consts::TAU).sin() * 2.0) as i32;
            let v = p.n(x, y, 4, 1) * 0.50 + p.n(x + sag, y / 3, 13, 2) * 0.32 + p.h(x / 2, y / 2, 3) * 0.18;
            r.at((3.0 + (v - 0.5) * 6.4).round() as i32)
        });
        if veins <= 0.0 {
            return;
        }
        // thin ones lie under the skin, dark; thick ones stand out of it and catch the light
        let thick = veins > 1.6;
        self.run(51, Way { n: (1.6 * veins).ceil() as usize, long: 30, wide: 0.55 + 0.50 * veins, bend: 0.34, fork: 0.10, lean: None }, |p, x, y, c, d| {
            if thick {
                if d > 0.66 { base.mix(hx(0xD07A8A), 0.55 + 0.2 * p.h(x, y, 52)) } else if d > 0.36 { base.mix(hx(0x9A4A6A), 0.6) } else if d > 0.10 { hx(0x3E1220) } else { c.scale(0.80) }
            } else if d > 0.55 { hx(0x54182A).mix(hx(0x7A2438), p.h(x, y, 52)) } else if d > 0.22 { hx(0x86303E) } else { c.scale(0.86) }
        });
        self.run(53, Way { n: 3, long: 16, wide: 0.35, bend: 0.5, fork: 0.12, lean: None }, |_, _, _, c, d| if d > 0.2 { c.mix(hx(0x7C2A3C), 0.6) } else { c });
        // where it is wet a window shows in it, two texels and the corner of a third
        let s = self.s;
        for i in 0..5 {
            let (x, y) = ((hash01(s, &[i, 71]) * 31.0) as i32, (hash01(s, &[i, 72]) * 31.0) as i32);
            for (dx, dy, k) in [(0, 0, 0.62), (1, 0, 0.45), (0, 1, 0.30)] {
                let c = self.c.rgb(wrap(x + dx), wrap(y + dy)).mix(hx(0xFFE9E0), k);
                self.c.set(wrap(x + dx), wrap(y + dy), c);
            }
        }
    }
}
