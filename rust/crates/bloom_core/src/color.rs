//! Colour handling for the pixel-art pipeline.
//!
//! Ramps are built in OKLab with hue shifting: shadows drift cool, highlights
//! drift warm. That is what keeps procedurally coloured sprites from looking
//! like a brightness slider was dragged across them.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[inline]
fn to_lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
#[inline]
fn to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0 + 0.5) as u8
}

impl Rgb {
    pub const BLACK: Rgb = Rgb(0, 0, 0);
    pub const WHITE: Rgb = Rgb(255, 255, 255);

    pub const fn hex(v: u32) -> Rgb {
        Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    /// OKLab coordinates.
    pub fn lab(self) -> [f32; 3] {
        let (r, g, b) = (to_lin(self.0), to_lin(self.1), to_lin(self.2));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        ]
    }

    pub fn from_lab(c: [f32; 3]) -> Rgb {
        let l = (c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2]).powi(3);
        let m = (c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2]).powi(3);
        let s = (c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]).powi(3);
        Rgb(
            to_srgb(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
            to_srgb(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
            to_srgb(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        )
    }

    /// Perceptual mix.
    pub fn mix(self, o: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 {
            return self;
        }
        if t >= 1.0 {
            return o;
        }
        let (a, b) = (self.lab(), o.lab());
        Rgb::from_lab([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ])
    }

    /// Fast gamma-space mix for per-pixel work.
    #[inline]
    pub fn lerp(self, o: Rgb, t: f32) -> Rgb {
        let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t + 0.5) as u8;
        Rgb(f(self.0, o.0), f(self.1, o.1), f(self.2, o.2))
    }

    #[inline]
    pub fn scale(self, k: f32) -> Rgb {
        let f = |a: u8| (a as f32 * k).clamp(0.0, 255.0) as u8;
        Rgb(f(self.0), f(self.1), f(self.2))
    }

    #[inline]
    pub fn mul(self, o: Rgb) -> Rgb {
        let f = |a: u8, b: u8| (a as u16 * b as u16 / 255) as u8;
        Rgb(f(self.0, o.0), f(self.1, o.1), f(self.2, o.2))
    }

    /// Shift lightness, chroma and hue (radians) in OKLab.
    pub fn shift(self, dl: f32, chroma: f32, dh: f32) -> Rgb {
        let [l, a, b] = self.lab();
        let (c, h) = ((a * a + b * b).sqrt() * chroma, b.atan2(a) + dh);
        Rgb::from_lab([(l + dl).clamp(0.0, 1.0), c * h.cos(), c * h.sin()])
    }

    pub fn hsv(h: f32, s: f32, v: f32) -> Rgb {
        let h = h.rem_euclid(1.0) * 6.0;
        let c = v * s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = v - c;
        let f = |k: f32| ((k + m) * 255.0 + 0.5) as u8;
        Rgb(f(r), f(g), f(b))
    }

    pub fn lum(self) -> f32 {
        (0.2126 * self.0 as f32 + 0.7152 * self.1 as f32 + 0.0722 * self.2 as f32) / 255.0
    }

    pub fn a(self, a: u8) -> [u8; 4] {
        [self.0, self.1, self.2, a]
    }

    pub fn f(self) -> [f32; 3] {
        [self.0 as f32 / 255.0, self.1 as f32 / 255.0, self.2 as f32 / 255.0]
    }
}

/// Seven-step material ramp, index 3 being the base colour.
#[derive(Clone, Copy, Debug)]
pub struct Ramp(pub [Rgb; 7]);

impl Ramp {
    /// `spread` is the lightness distance per step, `warm` the hue drift.
    pub fn new(base: Rgb, spread: f32, warm: f32) -> Ramp {
        let mut out = [base; 7];
        let [l, a, b] = base.lab();
        let c = (a * a + b * b).sqrt();
        let h = b.atan2(a);
        for (i, o) in out.iter_mut().enumerate() {
            let k = i as f32 - 3.0;
            if k == 0.0 {
                continue;
            }
            // Highlights compress near white, shadows near black.
            let dl = k * spread * if k > 0.0 { (1.05 - l).clamp(0.25, 1.0) * 1.6 } else { (l + 0.25).min(1.0) };
            // Light drifts to yellow. Shadow drifts the short way to blue-violet:
            // oranges through red, but greens through teal, never through mustard.
            let hp = h.rem_euclid(std::f32::consts::TAU);
            let target = if k > 0.0 {
                1.75f32
            } else if (1.95..4.7).contains(&hp) {
                4.7
            } else {
                -0.9
            };
            let mut d = target - h;
            while d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            }
            while d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            let hh = h + d.clamp(-1.0, 1.0) * warm * k.abs() * 0.33;
            let cc = c * (1.0 - 0.05 * k.abs()) + 0.004 * k.abs() * warm;
            *o = Rgb::from_lab([(l + dl).clamp(0.02, 0.99), cc * hh.cos(), cc * hh.sin()]);
        }
        Ramp(out)
    }

    pub fn soft(base: Rgb) -> Ramp {
        Ramp::new(base, 0.045, 0.35)
    }
    pub fn hard(base: Rgb) -> Ramp {
        Ramp::new(base, 0.085, 0.55)
    }

    /// Step by index, clamped.
    #[inline]
    pub fn at(&self, i: i32) -> Rgb {
        self.0[i.clamp(0, 6) as usize]
    }

    /// Quantised lookup, `t` in `[0,1]`.
    #[inline]
    pub fn q(&self, t: f32) -> Rgb {
        self.0[((t * 7.0) as i32).clamp(0, 6) as usize]
    }
}

/// RGBA8 image with pixel-art helpers.
#[derive(Clone, Debug)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        Canvas { w, h, px: vec![[0; 4]; (w * h) as usize] }
    }
    pub fn filled(w: i32, h: i32, c: Rgb) -> Canvas {
        Canvas { w, h, px: vec![c.a(255); (w * h) as usize] }
    }
    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if self.inside(x, y) {
            self.px[(y * self.w + x) as usize]
        } else {
            [0; 4]
        }
    }
    #[inline]
    pub fn rgb(&self, x: i32, y: i32) -> Rgb {
        let p = self.get(x, y);
        Rgb(p[0], p[1], p[2])
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        self.put(x, y, c.a(255));
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if self.inside(x, y) {
            self.px[(y * self.w + x) as usize] = c;
        }
    }
    /// Alpha-over in gamma space.
    #[inline]
    pub fn over(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if !self.inside(x, y) || a <= 0.0 {
            return;
        }
        let i = (y * self.w + x) as usize;
        let d = self.px[i];
        if d[3] == 0 {
            if a > 0.5 {
                self.px[i] = c.a(255);
            }
            return;
        }
        let m = Rgb(d[0], d[1], d[2]).lerp(c, a.min(1.0));
        self.px[i] = [m.0, m.1, m.2, d[3]];
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, c);
            }
        }
    }
    pub fn clear_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for j in y..y + h {
            for i in x..x + w {
                self.put(i, j, [0; 4]);
            }
        }
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let (mut x, mut y, mut e) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x += sx;
            }
            if e2 <= dx {
                e += dx;
                y += sy;
            }
        }
    }
    /// Filled disc with a hard pixel edge.
    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= r * r {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub fn blit(&mut self, src: &Canvas, ox: i32, oy: i32) {
        for y in 0..src.h {
            for x in 0..src.w {
                let p = src.get(x, y);
                if p[3] > 0 {
                    self.put(ox + x, oy + y, p);
                }
            }
        }
    }
    /// One-pixel outline around opaque content.
    pub fn outline(&mut self, c: Rgb) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if src.get(x, y)[3] == 0 {
                    let n = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(a, b)| src.get(x + a, y + b)[3] > 0);
                    if n {
                        self.set(x, y, c);
                    }
                }
            }
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.px.iter().flat_map(|p| p.iter().copied()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lab_roundtrip() {
        for c in [Rgb(12, 200, 99), Rgb(255, 255, 255), Rgb(0, 0, 0), Rgb(214, 180, 164)] {
            let r = Rgb::from_lab(c.lab());
            assert!((r.0 as i32 - c.0 as i32).abs() <= 2, "{c:?} {r:?}");
            assert!((r.1 as i32 - c.1 as i32).abs() <= 2);
            assert!((r.2 as i32 - c.2 as i32).abs() <= 2);
        }
    }
    #[test]
    fn ramp_is_monotonic() {
        for c in [0xD2691E, 0x4E5639, 0x33271F, 0xECD2C4, 0x3355AA] {
            let r = Ramp::hard(Rgb::hex(c));
            for w in r.0.windows(2) {
                assert!(w[0].lab()[0] <= w[1].lab()[0] + 1e-3, "{c:x}");
            }
        }
    }
}
