//! Block and prop textures, painted procedurally at 32 texels per block.
//!
//! Alpha carries meaning: 0 hole, `TINT` takes the biome or dye colour, `GLOW`
//! emits light, 255 plain. Natural materials are painted in two-texel clusters so
//! they keep the chunky read of the references; masonry and joinery stay crisp.

use crate::color::{Canvas, Ramp, Rgb};
use crate::noise::tile_value;
use crate::rng::{hash01, hash_str, Rng};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

mod build;
mod run;
mod paper;
mod wild;
use run::Way;

pub const N: i32 = 32;
pub const TINT: u8 = 200;
pub const GLOW: u8 = 245;

/// Across a tram rail, a texel at a time from one side of the block to the other.
fn tram_rail(q: i32, h: f32, c: Rgb) -> Rgb {
    match q {
        11 | 21 => c.scale(0.55),
        12..=14 => hx(0xC4C8CC).scale(0.88 + h * 0.2),
        15..=17 => hx(0x15161A),
        18 | 19 => hx(0x8E9298).scale(0.85 + h * 0.2),
        20 => hx(0x5A4636),
        _ => c,
    }
}
fn hx(v: u32) -> Rgb {
    Rgb::hex(v)
}

struct P {
    c: Canvas,
    s: u64,
}

fn wrap(v: i32) -> i32 {
    v.rem_euclid(N)
}

impl P {
    fn new(name: &str) -> P {
        P { c: Canvas::new(N, N), s: hash_str(77, name) }
    }
    fn h(&self, a: i32, b: i32, k: i64) -> f32 {
        hash01(self.s, &[a as i64, b as i64, k])
    }
    /// Tiling noise, `n` cells across.
    fn n(&self, x: i32, y: i32, n: i32, k: u64) -> f32 {
        let f = n as f32 / N as f32;
        tile_value(self.s ^ k, (x as f32 + 0.5) * f, (y as f32 + 0.5) * f, n)
    }
    fn each(&mut self, f: impl Fn(&P, i32, i32) -> [u8; 4]) {
        let mut out = Canvas::new(N, N);
        for y in 0..N {
            for x in 0..N {
                out.put(x, y, f(self, x, y));
            }
        }
        self.c = out;
    }
    fn paint(&mut self, f: impl Fn(&P, i32, i32) -> Rgb) {
        self.each(|p, x, y| f(p, x, y).a(255));
    }
    /// Overlay that leaves alpha alone.
    fn over(&mut self, f: impl Fn(&P, i32, i32, Rgb) -> Rgb) {
        let src = self.c.clone();
        for y in 0..N {
            for x in 0..N {
                let p = src.get(x, y);
                let c = f(self, x, y, Rgb(p[0], p[1], p[2]));
                self.c.put(x, y, [c.0, c.1, c.2, p[3]]);
            }
        }
    }

    // ---- natural ----------------------------------------------------------
    fn soil(&mut self, base: Rgb, contrast: f32, pebbles: f32) {
        let r = Ramp::new(base, 0.050, 0.35);
        self.paint(|p, x, y| {
            let (cx, cy) = (x / 2, y / 2);
            let v = p.n(x, y, 6, 1) * 0.55 + p.n(x, y, 13, 2) * 0.45;
            let j = p.h(cx, cy, 3) - 0.5;
            let mut t = 3.0 + (v - 0.5) * 5.0 * contrast + j * 1.6 * contrast;
            if p.h(cx, cy, 4) < pebbles {
                t += 1.7;
            }
            r.at(t.round() as i32)
        });
    }
    fn stone(&mut self, base: Rgb, contrast: f32) {
        let r = Ramp::new(base, 0.045, 0.25);
        self.paint(|p, x, y| {
            // broad strata with ragged darker seams
            let v = p.n(x, y, 4, 1) * 0.6 + p.n(x, y * 2, 8, 2) * 0.4;
            let seam = (p.n(x, y, 5, 3) - 0.5).abs() < 0.035;
            let j = p.h(x / 2, y / 2, 4) - 0.5;
            let t = 3.0 + (v - 0.5) * 4.4 * contrast + j * 1.1 * contrast - if seam { 1.6 * contrast } else { 0.0 };
            r.at(t.round() as i32)
        });
    }
    /// Tiling Worley cells: (distance to edge, cell id hash, offset to centre)
    fn cell(&self, x: i32, y: i32, n: i32, sq: f32) -> (f32, f32, f32, f32) {
        let f = n as f32 / N as f32;
        let (px, py) = ((x as f32 + 0.5) * f, (y as f32 + 0.5) * f);
        let (ix, iy) = (px.floor() as i32, py.floor() as i32);
        let (mut a, mut b, mut id, mut ox, mut oy) = (9.0f32, 9.0f32, 0.0, 0.0, 0.0);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (gx, gy) = ((ix + dx).rem_euclid(n), (iy + dy).rem_euclid(n));
                let cx = (ix + dx) as f32 + 0.5 + (self.h(gx, gy, 11) - 0.5) * 0.85;
                let cy = (iy + dy) as f32 + 0.5 + (self.h(gx, gy, 12) - 0.5) * 0.85;
                let (ex, ey) = ((px - cx).abs(), (py - cy).abs());
                let d = ex.hypot(ey) * (1.0 - sq) + ex.max(ey) * sq;
                if d < a {
                    b = a;
                    a = d;
                    id = self.h(gx, gy, 13);
                    ox = px - cx;
                    oy = py - cy;
                } else if d < b {
                    b = d;
                }
            }
        }
        (b - a, id, ox, oy)
    }
    fn cobble(&mut self, base: Rgb, mortar: Rgb, n: i32) {
        let r = Ramp::new(base, 0.052, 0.3);
        self.paint(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, n, 0.55);
            if e < 0.15 {
                return if e < 0.07 { mortar.scale(0.8) } else { mortar };
            }
            let lit = -(ox + oy) * 2.2;
            let t = 3.0 + (id - 0.5) * 2.6 + lit + (p.h(x / 2, y / 2, 4) - 0.5) * 0.9;
            r.at(t.round() as i32)
        });
    }

    // ---- masonry ----------------------------------------------------------
    /// Running-bond brick. `h` course height, `w` brick length, both in texels.
    fn brick(&mut self, base: Rgb, mortar: Rgb, h: i32, w: i32, vary: f32) {
        let r = Ramp::new(base, 0.048, 0.35);
        self.paint(|p, x, y| {
            let row = y / h;
            let off = if row % 2 == 0 { 0 } else { w / 2 };
            let col = wrap(x + off) / w;
            let (lx, ly) = (wrap(x + off) % w, y % h);
            if ly == h - 1 || lx == w - 1 {
                return if p.h(x, y, 9) < 0.2 { mortar.scale(0.9) } else { mortar };
            }
            let id = p.h(col, row, 1);
            let mut t = 3.0 + (id - 0.5) * 4.0 * vary + (p.h(x / 2, y, 2) - 0.5) * 1.0;
            if ly == 0 {
                t += 0.9;
            }
            if ly == h - 2 || lx == w - 2 {
                t -= 0.9;
            }
            r.at(t.round() as i32)
        });
    }
    /// Dressed stone in two block sizes.
    fn ashlar(&mut self, base: Rgb, seam: Rgb, big: i32) {
        let r = Ramp::new(base, 0.038, 0.25);
        self.paint(|p, x, y| {
            let row = y / big;
            let w = if row % 2 == 0 { big * 2 } else { big + big / 2 };
            let w = w.min(N);
            let off = (p.h(row, 0, 7) * N as f32) as i32 / 2 * 2;
            let xx = wrap(x + off);
            let lx = xx % w;
            let ly = y % big;
            let last = (xx / w) * w + w > N; // the odd remainder joins its neighbour
            if ly == big - 1 || (lx == w - 1 && !last) || xx == N - 1 {
                return seam;
            }
            let id = p.h(xx / w, row, 1);
            let mut t = 3.0 + (id - 0.5) * 2.2 + (p.n(x, y, 8, 2) - 0.5) * 1.8;
            if ly == 0 || lx == 0 {
                t += 1.1;
            }
            if ly == big - 2 {
                t -= 1.0;
            }
            r.at(t.round() as i32)
        });
    }
    fn tiles(&mut self, base: Rgb, grout: Rgb, n: i32, vary: f32, shine: bool) {
        let r = Ramp::new(base, 0.040, 0.25);
        self.paint(|p, x, y| {
            let (lx, ly) = (x % n, y % n);
            if lx == n - 1 || ly == n - 1 {
                return grout;
            }
            let id = p.h(x / n, y / n, 1);
            let mut t = 3.0 + (id - 0.5) * 3.0 * vary + (p.n(x, y, 7, 2) - 0.5) * 1.0;
            if lx == 0 || ly == 0 {
                t += 0.8;
            }
            if lx == n - 2 || ly == n - 2 {
                t -= 0.7;
            }
            if shine && (lx + ly) == n / 2 {
                t += 1.2;
            }
            r.at(t.round() as i32)
        });
    }
    fn plaster(&mut self, base: Rgb, rough: f32) {
        let r = Ramp::new(base, 0.022, 0.25);
        self.paint(|p, x, y| {
            let v = p.n(x, y, 4, 1) * 0.6 + p.n(x, y, 9, 2) * 0.4;
            let t = 3.0 + (v - 0.5) * 4.0 * rough + (p.h(x / 2, y / 2, 3) - 0.5) * 1.2 * rough;
            r.at(t.round() as i32)
        });
    }

    // ---- wood -------------------------------------------------------------
    fn planks(&mut self, base: Rgb, n: i32, vary: f32) {
        let r = Ramp::new(base, 0.040, 0.4);
        let h = N / n;
        self.paint(|p, x, y| {
            let row = y / h;
            let ly = y % h;
            let joint = (p.h(row, 0, 5) * 28.0) as i32 + 2;
            if ly == h - 1 {
                return r.at(0);
            }
            if x == joint {
                return r.at(1);
            }
            let piece = row * 2 + (x > joint) as i32;
            let grain = p.n(x, y * 4 + piece * 9, 6, 2);
            let mut t = 3.0 + (p.h(piece, 1, 1) - 0.5) * 2.6 * vary + (grain - 0.5) * 2.6;
            if ly == 0 {
                t += 0.8;
            }
            if (x == joint + 2 || x == joint - 2) && (ly == h / 2) {
                t -= 2.4; // nail
            }
            // a knot in every third board, the grain running round it
            if p.h(piece, 7, 1) < 0.34 && h >= 6 {
                let k = ((p.h(piece, 8, 1) * 24.0) as i32 + 4, h / 2);
                let d = (((x - k.0) as f32) * 0.6).hypot((ly - k.1) as f32);
                t += if d < 1.0 { -2.6 } else if d < 2.0 { 0.9 } else if d < 2.8 { -0.9 } else { 0.0 };
            }
            r.at(t.round() as i32)
        });
    }
    fn bark(&mut self, base: Rgb, dark: Rgb, ridged: f32) {
        let r = Ramp::new(base, 0.045, 0.3);
        self.paint(|p, x, y| {
            let wob = ((p.n(x, y, 4, 7) - 0.5) * 4.0) as i32;
            let col = wrap(x + wob) / 3;
            let split = p.h(col, y / 7, 4) < 0.22;
            let v = p.n(x * 3, y, 9, 1);
            let t = 3.0 + (p.h(col, 0, 2) - 0.5) * 3.2 * ridged + (v - 0.5) * 2.2;
            if split && x % 3 == 0 { dark } else { r.at(t.round() as i32) }
        });
    }
    fn rings(&mut self, base: Rgb, bark: Rgb) {
        let r = Ramp::new(base, 0.045, 0.35);
        self.paint(|p, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.abs().max(dy.abs()) * 0.7 + dx.hypot(dy) * 0.3;
            if d > 13.6 {
                return if p.h(x / 2, y / 2, 1) < 0.4 { bark.scale(0.8) } else { bark };
            }
            let w = d + (p.n(x, y, 5, 2) - 0.5) * 2.2;
            r.at(if (w as i32) % 3 == 0 { 2 } else { 4 })
        });
    }
    /// Panelled joinery, for doors, wainscot and counters.
    fn panel(&mut self, base: Rgb, nx: i32, ny: i32) {
        self.planks(base, 1, 0.3);
        let r = Ramp::new(base, 0.055, 0.4);
        let (w, h) = (N / nx, N / ny);
        self.over(|_, x, y, c| {
            let (lx, ly) = (x % w, y % h);
            let (ex, ey) = (lx.min(w - 1 - lx), ly.min(h - 1 - ly));
            let e = ex.min(ey);
            let tl = lx + ly < (w + h) / 2;
            match e {
                2 => r.at(if tl { 0 } else { 5 }),
                3 => r.at(if tl { 1 } else { 4 }),
                5 => r.at(if tl { 5 } else { 1 }),
                _ => c,
            }
        });
    }

    // ---- roofing ----------------------------------------------------------
    fn shingle(&mut self, base: Rgb, h: i32, w: i32, round: bool) {
        let r = Ramp::new(base, 0.048, 0.4);
        self.paint(|p, x, y| {
            let row = y / h;
            let off = if row % 2 == 0 { 0 } else { w / 2 };
            let (lx, ly) = (wrap(x + off) % w, y % h);
            let id = p.h(wrap(x + off) / w, row, 1);
            let mut t = 3.4 + (id - 0.5) * 2.6 - ly as f32 * 0.18;
            if ly == 0 {
                t = 0.6; // shadow of the course above
            }
            if ly == h - 1 {
                t += 1.4;
            }
            if lx == w - 1 {
                t -= 1.8;
            }
            if round && ly == h - 1 && (lx == 0 || lx == w - 2) {
                t -= 2.6;
            }
            if round && lx == w / 3 {
                t += 0.9;
            }
            r.at(t.round() as i32)
        });
    }
    fn straw(&mut self, base: Rgb, up: bool) {
        let r = Ramp::new(base, 0.050, 0.4);
        self.paint(|p, x, y| {
            let (a, b) = if up { (x, y) } else { (y, x) };
            let strand = p.h(a, b / 9, 1);
            let tie = !up && b % 16 < 2;
            let t = 3.0 + (strand - 0.5) * 4.2 - if b % 9 == 8 { 1.4 } else { 0.0 };
            if tie { hx(0x7A4A2A) } else { r.at(t.round() as i32) }
        });
    }

    // ---- metal ------------------------------------------------------------
    fn metal(&mut self, base: Rgb, rivets: bool, seams: i32) {
        let r = Ramp::new(base, 0.042, 0.2);
        self.paint(|p, x, y| {
            let v = p.n(x, y * 3, 5, 1);
            let mut t = 3.0 + (v - 0.5) * 2.0 + (p.h(x / 3, y, 2) - 0.5) * 0.8;
            if seams > 0 {
                let (lx, ly) = (x % seams, y % seams);
                if lx == 0 || ly == 0 {
                    t += 1.6;
                }
                if lx == seams - 1 || ly == seams - 1 {
                    t -= 2.4;
                }
                if rivets && (lx == 3 || lx == seams - 4) && (ly == 3 || ly == seams - 4) {
                    t += 2.4;
                }
                if rivets && (lx == 4 || lx == seams - 3) && (ly == 4 || ly == seams - 3) {
                    t -= 1.6;
                }
            }
            r.at(t.round() as i32)
        });
    }
    fn grate(&mut self, base: Rgb, step: i32) {
        let r = Ramp::hard(base);
        self.each(|_, x, y| {
            let (lx, ly) = (x % step, y % step);
            if lx < 2 || ly < 2 {
                r.at(if lx == 0 || ly == 0 { 5 } else { 2 }).a(255)
            } else {
                [0; 4]
            }
        });
    }
    fn corrugated(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.05, 0.2);
        self.paint(|p, x, y| {
            let w = [5, 4, 3, 1, 0, 1, 3, 4][(x % 8) as usize];
            let t = w as f32 + (p.n(x, y, 6, 1) - 0.5) * 1.6;
            r.at(t.round() as i32)
        });
    }

    // ---- foliage ----------------------------------------------------------
    /// Grey-green clumps; the biome supplies the hue.
    fn leaves(&mut self, holes: f32, tint: Option<Rgb>, blossom: Option<Rgb>) {
        let base = tint.unwrap_or(hx(0xB4B4B4));
        let r = Ramp::new(base, 0.075, 0.45);
        let a = if tint.is_some() { 255 } else { TINT };
        self.each(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, 7, 0.4);
            let v = p.h(x / 2, y / 2, 3);
            if v < holes && e < 0.42 {
                return [0; 4];
            }
            if let Some(b) = blossom {
                if id > 0.72 && e > 0.2 {
                    return b.shift((v - 0.5) * 0.12, 1.0, 0.0).a(255);
                }
            }
            let t = 2.6 + (id - 0.5) * 3.2 - (ox + oy) * 2.6 + (v - 0.5) * 1.6;
            r.at(t.round() as i32).a(a)
        });
    }
    /// Upright blades for a crossed billboard.
    fn blades(&mut self, n: usize, h0: f32, h1: f32, base: Rgb, tint: bool, lean: f32) {
        let mut r = Rng::new(self.s);
        let ramp = Ramp::new(base, 0.07, 0.4);
        for i in 0..n {
            let x0 = (i as f32 + 0.5) / n as f32 * 30.0 + r.range(-1.5, 1.5) + 1.0;
            let h = r.range(h0, h1);
            let l = r.range(-lean, lean);
            let w = if r.chance(0.6) { 2 } else { 1 };
            let tone = r.int(-1, 1);
            for k in 0..h as i32 {
                let t = k as f32 / h;
                let x = x0 + l * t * t;
                let c = ramp.at(1 + tone + (t * 4.6) as i32);
                for q in 0..w {
                    if q == 1 && t > 0.8 {
                        continue;
                    }
                    self.c.put(x as i32 + q, 31 - k, c.a(if tint { TINT } else { 255 }));
                }
            }
        }
    }
    fn stem(&mut self, x: i32, h: i32, leaf: bool) {
        for k in 0..h {
            self.c.set(x, 31 - k, hx(if k % 5 < 3 { 0x4E7A36 } else { 0x3F6A30 }));
            if k % 2 == 0 {
                self.c.set(x + 1, 31 - k, hx(0x5C8A3E));
            }
        }
        if leaf {
            for (dx, y) in [(-1, 6), (-2, 7), (-3, 8), (2, 9), (3, 10), (4, 11)] {
                self.c.set(x + dx, 31 - y, hx(0x5C8A3E));
                self.c.set(x + dx, 32 - y, hx(0x47702F));
            }
        }
    }
    fn bloom(&mut self, x: i32, y: i32, petal: Rgb, eye: Rgb, r: i32) {
        let rp = Ramp::new(petal, 0.06, 0.3);
        for dy in -r..=r {
            for dx in -r..=r {
                let m = dx.abs() + dy.abs();
                if m <= r + r / 2 && dx.abs().max(dy.abs()) <= r {
                    let t = 3 - (dx + dy).signum() + if m == r { -1 } else { 0 };
                    self.c.set(x + dx, y + dy, rp.at(t));
                }
            }
        }
        for dy in 0..2.max(r / 2) {
            for dx in 0..2.max(r / 2) {
                self.c.set(x + dx - r / 4, y + dy - r / 4, eye);
            }
        }
    }

    // ---- glass and light --------------------------------------------------
    fn glass(&mut self, frame: Rgb, nx: i32, ny: i32, tint: Rgb, a: u8, fw: i32) {
        let (w, h) = (N / nx, N / ny);
        let r = Ramp::hard(frame);
        self.each(|_, x, y| {
            let (lx, ly) = (x % w, y % h);
            if lx < fw || ly < fw || lx > w - fw || ly > h - fw {
                return r.at(if lx == 0 || ly == 0 { 4 } else { 2 }).a(255);
            }
            let s = (lx + ly * 2) % (w + 5);
            if (4..6).contains(&s) || s == 8 { tint.mix(Rgb::WHITE, 0.55).a(a.saturating_add(50)) } else { tint.a(a) }
        });
    }
    fn lamp(&mut self, core: Rgb, frame: Rgb, cell: i32) {
        let r = Ramp::hard(frame);
        self.each(|p, x, y| {
            let (lx, ly) = (x % cell, y % cell);
            let e = lx.min(cell - 1 - lx).min(ly.min(cell - 1 - ly));
            if e < 2 {
                r.at(if lx + ly < cell { 4 } else { 1 }).a(255)
            } else {
                let v = if e == 2 { 0.12 } else { 0.0 } + (p.n(x, y, 4, 1) - 0.5) * 0.08;
                core.mix(core.scale(0.8), v.max(0.0) * 2.0).a(GLOW)
            }
        });
    }
    fn neon(&mut self, c: Rgb, back: Rgb, kind: i32) {
        let hot = c.mix(Rgb::WHITE, 0.55);
        self.each(|p, x, y| {
            let d = match kind {
                0 => (y - 15).abs().min((y - 16).abs()),
                1 => ((x - 5).abs().min((x - 26).abs())).min((y - 5).abs().min((y - 26).abs())) + if (3..=28).contains(&x) && (3..=28).contains(&y) { 0 } else { 9 },
                _ => {
                    // a glyph nobody can read but everybody recognises as a sign
                    let (gx, gy) = ((x - 4) / 4, (y - 4) / 4);
                    let (lx, ly) = ((x - 4).rem_euclid(4), (y - 4).rem_euclid(4));
                    if !(4..28).contains(&x) || !(4..28).contains(&y) {
                        9
                    } else {
                        let v = p.h(gx, gy, 5) < 0.55 && lx == 1;
                        let hh = p.h(gx, gy, 6) < 0.55 && ly == 1;
                        if v || hh { 0 } else if (p.h(gx, gy, 5) < 0.55 && (lx == 0 || lx == 2)) || (p.h(gx, gy, 6) < 0.55 && (ly == 0 || ly == 2)) { 1 } else { 9 }
                    }
                }
            };
            match d {
                0 => hot.a(GLOW),
                1 => c.a(GLOW),
                2 => back.mix(c, 0.45).a(255),
                _ => back.scale(0.9 + 0.2 * p.h(x / 2, y / 2, 1)).a(255),
            }
        });
    }

    // ---- fabric -----------------------------------------------------------
    /// Neutral weave, dyed by the vertex colour.
    fn weave(&mut self, k: i32) {
        self.each(|p, x, y| {
            let t = match k {
                // over and under, a texel to a thread, and no two threads quite as thick
                0 => 0.88 + if (x + y) % 2 == 0 { 0.055 } else { -0.03 } + (p.h(x, 0, 1) - 0.5) * 0.05 + (p.h(0, y, 2) - 0.5) * 0.05,
                1 => 0.84 + if (x / 2 + y / 2) % 2 == 0 { 0.10 } else { -0.04 },
                _ => 0.88 + if x % 4 == 0 { -0.12 } else { 0.0 } + (p.n(x, y, 4, 1) - 0.5) * 0.14,
            };
            let v = (t * 255.0).clamp(0.0, 255.0) as u8;
            [v, v, v, 255]
        });
    }
    fn gingham(&mut self, a: Rgb, b: Rgb, n: i32) {
        self.paint(|p, x, y| {
            let (u, v) = ((x / n) % 2, (y / n) % 2);
            let c = match u + v {
                0 => b,
                1 => a.mix(b, 0.45),
                _ => a,
            };
            c.scale(0.96 + 0.06 * p.h(x / 2, y / 2, 1))
        });
    }
    fn carpet(&mut self, a: Rgb, b: Rgb, gold: Rgb) {
        let r = Ramp::soft(a);
        self.paint(|p, x, y| {
            let (dx, dy) = ((x % 16 - 8).abs(), (y % 16 - 8).abs());
            let c = if dx + dy == 6 { gold } else if dx + dy < 3 { b } else if dx + dy == 8 { b.scale(0.8) } else { r.at(3) };
            if (x + y) % 2 == 0 { c.scale(0.93 + 0.05 * p.h(x, y, 1)) } else { c }
        });
    }

    // ---- the Husbandry ----------------------------------------------------
    /// Ribbed conduit: hard ridges, wet valleys.
    fn ribs(&mut self, base: Rgb, wet: Rgb, step: i32, vertical: bool) {
        let r = Ramp::new(base, 0.062, 0.3);
        self.paint(|p, x, y| {
            let (a, b) = if vertical { (x, y) } else { (y, x) };
            let bow = ((b as f32 / N as f32 * std::f32::consts::TAU).sin() * 1.6) as i32;
            let l = wrap(a + bow) % step;
            let k = l as f32 / (step - 1) as f32;
            let t = 5.6 - (k - 0.28).abs() * 8.5 + (p.n(x, y, 8, 1) - 0.5) * 1.2;
            if l >= step - 2 { wet.mix(Rgb::BLACK, 0.35 + 0.3 * p.h(x, y / 3, 2)) } else { r.at(t.round() as i32) }
        });
    }
    /// Stacked vertebrae down the middle of a tendon field.
    fn spine(&mut self, bone: Rgb, flesh: Rgb) {
        let (b, f) = (Ramp::new(bone, 0.055, 0.35), Ramp::new(flesh, 0.05, 0.3));
        self.paint(|p, x, y| {
            let ly = y % 8;
            let dx = (x as f32 - 15.5).abs();
            let w = [5.0, 7.5, 9.0, 9.0, 7.5, 5.0, 3.6, 3.6][ly as usize];
            let wing = (2..4).contains(&ly) && dx < 13.0;
            if dx < w || wing {
                let t = 5.4 - dx * 0.32 - ly as f32 * 0.34 + if dx < 1.0 { 0.8 } else { 0.0 };
                b.at(t.round() as i32)
            } else {
                let strand = p.h(x / 2, y / 11, 3);
                f.at((2.4 + (strand - 0.5) * 3.4) as i32)
            }
        });
    }
    fn flesh(&mut self, base: Rgb, veins: f32) {
        let r = Ramp::new(base, 0.050, 0.35);
        self.paint(|p, x, y| {
            let v = p.n(x, y, 5, 1) * 0.6 + p.n(x, y, 11, 2) * 0.4;
            let q = (p.n(x, y, 4, 5) - 0.5).abs();
            if q < 0.022 * veins {
                return hx(0x4A1626);
            }
            if q < 0.045 * veins {
                return hx(0x7C2A3C);
            }
            let wet = p.h(x / 2, y / 2, 7) > 0.955;
            if wet { base.mix(Rgb::WHITE, 0.6) } else { r.at((3.0 + (v - 0.5) * 5.2).round() as i32) }
        });
    }
    /// Faces under the surface.
    fn choir(&mut self, base: Rgb) {
        self.flesh(base, 0.6);
        let r = Ramp::new(base.mix(hx(0xCDB9A4), 0.45), 0.062, 0.4);
        self.over(|p, x, y, c| {
            let (gx, gy) = (x / 16, y / 16);
            let (lx, ly) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5);
            let tilt = (p.h(gx, gy, 1) - 0.5) * 0.5;
            let (u, v) = (lx + ly * tilt, ly - lx * tilt);
            let d = (u / 5.4).powi(2) + (v / 7.0).powi(2);
            if d > 1.0 {
                return c;
            }
            let eye = v > -3.2 && v < -0.8 && (u.abs() - 2.4).abs() < 1.3;
            let gape = 1.2 + 2.4 * p.h(gx, gy, 2);
            let mouth = u.abs() < 1.9 && v > 2.0 && v < 2.0 + gape;
            if eye || mouth {
                return hx(0x1C0A10);
            }
            let t = 4.8 - d * 3.4 - u * 0.12 + if u.abs() < 0.7 && v > -1.0 && v < 1.4 { 1.0 } else { 0.0 };
            r.at(t.round() as i32)
        });
    }
}

type Paint = fn(&mut P);

macro_rules! textures {
    ($($name:literal => |$p:ident| $body:expr;)*) => {
        static LIST: &[(&str, Paint)] = &[$(($name, |$p: &mut P| { $body; })),*];
    };
}

const MORTAR: u32 = 0x9A948A;

textures! {
    // ---- ground
    "grass_top" => |p| { let r = Ramp::new(hx(0xBDBDBD), 0.052, 0.0); p.each(|p, x, y| {
        let v = p.n(x, y, 7, 1) * 0.5 + p.h(x / 2, y / 2, 2) * 0.5; let b = p.h(x / 2, y / 3, 3);
        // tufts: short strokes standing in the lighter patches, a hollow here and there
        let tuft = p.h(x, y / 4, 5) > 0.80 && v > 0.46; let hollow = p.n(x, y, 9, 6) < 0.24;
        r.at((3.0 + (v - 0.5) * 5.0 + if tuft { 1.5 } else { 0.0 } - if hollow { 1.5 } else { 0.0 } + if b > 0.92 { 1.4 } else if b < 0.08 { -1.3 } else { 0.0 }).round() as i32).a(TINT) }) };
    "grass_side" => |p| { p.soil(hx(0x82603F), 1.0, 0.05); let r = Ramp::new(hx(0xBDBDBD), 0.055, 0.0); let s = p.s;
        for x in 0..N { let d = 5 + (hash01(s, &[(x / 2) as i64, 31]) * 6.0) as i32; for y in 0..d { let t = 4 - (y * 3 / d) + (hash01(s, &[(x / 2) as i64, (y / 2) as i64]) * 2.0) as i32 - 1; p.c.put(x, y, r.at(t).a(TINT)); } } };
    "dirt" => |p| p.soil(hx(0x82603F), 1.0, 0.05);
    "coarse_dirt" => |p| p.soil(hx(0x74583E), 1.1, 0.14);
    "mud" => |p| p.soil(hx(0x4C4038), 0.7, 0.02);
    "farmland" => |p| { p.soil(hx(0x5E4430), 0.9, 0.04); p.over(|_, _, y, c| match y % 8 { 0 => c.scale(0.62), 1 => c.scale(0.76), 3 | 4 => c.shift(0.045, 1.0, 0.0), _ => c }) };
    "path_top" => |p| p.soil(hx(0xA68A5C), 0.8, 0.10);
    "sand" => |p| p.soil(hx(0xDDCB98), 0.55, 0.04);
    "red_sand" => |p| p.soil(hx(0xBE7443), 0.6, 0.04);
    "gravel" => |p| p.cobble(hx(0x8C8782), hx(0x6E6965), 9);
    "clay" => |p| p.soil(hx(0x9BA3AE), 0.45, 0.0);
    "moss" => |p| p.soil(hx(0x647A35), 1.0, 0.10);
    "snow" => |p| p.soil(hx(0xF1F6FA), 0.30, 0.03);
    "ice" => |p| {
        p.paint(|p, x, y| Ramp::new(hx(0x9CC6EA), 0.030, 0.0).at((3.0 + (p.n(x, y, 4, 1) - 0.5) * 4.0 + (p.n(x, y, 9, 2) - 0.5) * 2.0).round() as i32));
        // cracks that have frozen again, deep ones dim and fresh ones white
        p.run(3, Way { n: 3, long: 30, wide: 0.9, bend: 0.30, fork: 0.10, lean: None }, |_, _, _, c, d| if d > 0.3 { c.mix(hx(0x6E9ECC), 0.45) } else { c });
        p.run(4, Way { n: 2, long: 26, wide: 0.45, bend: 0.55, fork: 0.14, lean: None }, |_, _, _, c, d| if d > 0.25 { hx(0xF2FAFF) } else { c.mix(hx(0xDCEFFC), 0.5) });
        for q in &mut p.c.px { q[3] = 215 }
    };
    "packed_ice" => |p| { p.stone(hx(0x92B8E2), 0.7); };
    "water" => |p| p.each(|p, x, y| { let v = p.n(x, y * 2, 6, 1) * 0.6 + p.n(x, y, 11, 2) * 0.4; let c = hx(0x9AA6B4).mix(hx(0xE2EAF2), ((v - 0.35) * 1.6).clamp(0.0, 1.0)); [c.0, c.1, c.2, 150] });
    "ichor" => |p| p.each(|p, x, y| { let v = p.n(x, y * 2, 5, 1) * 0.6 + p.n(x + 7, y * 2, 11, 2) * 0.4; let c = hx([0x2A080E, 0x3E0E16, 0x58141E, 0x741A24, 0x8E222A][((v * 7.0 - 1.0) as i32).clamp(0, 4) as usize]); [c.0, c.1, c.2, 235] });
    "lava" => |p| p.each(|p, x, y| {
        // it runs under a skin that is always tearing: plates of crust, and the light between them
        let (e, id, ox, oy) = p.cell(x, y, 3, 0.15);
        let v = p.n(x, y, 5, 1) * 0.55 + p.n(x, y, 11, 2) * 0.30 + p.h(x / 2, y / 2, 3) * 0.15;
        let ragged = 0.16 + 0.22 * p.n(x, y, 9, 4) + 0.08 * p.h(x / 2, y / 2, 5);
        if id > 0.30 && e > ragged {
            return Ramp::new(hx(0x4E2018), 0.048, 0.4).at((3.4 - (ox + oy) * 2.2 + (p.h(x / 2, y / 2, 6) - 0.5) * 2.4 - if e < ragged + 0.07 { 1.2 } else { 0.0 }) as i32).a(255);
        }
        hx([0xB82E0A, 0xDC4A10, 0xF26A1A, 0xFB8E28, 0xFFB63E, 0xFFD868][((v * 9.0 - 2.2) as i32).clamp(0, 5) as usize]).a(GLOW)
    });
    // ---- rock
    "stone" => |p| p.facets(hx(0x85868A), 4, 0.72, 0.055);
    "deepstone" => |p| { p.facets(hx(0x4A4D57), 5, 0.80, 0.06); p.over(|p, x, y, c| if (p.n(x, y * 2, 5, 7) - 0.5).abs() < 0.03 { c.scale(0.8) } else { c }) };
    "granite" => |p| { p.soil(hx(0x9C7466), 0.8, 0.10); };
    "basalt" => |p| { let r = Ramp::new(hx(0x47454A), 0.055, 0.2); p.paint(|p, x, y| { let l = wrap(x + (p.h(0, y / 11, 3) * 2.0) as i32) % 8; r.at(([0, 5, 4, 3, 3, 2, 2, 1][l as usize]) + (p.n(x, y, 7, 1) > 0.6) as i32 - (y % 16 == (x / 8) * 5 % 16) as i32 * 2) }) };
    "limestone" => |p| { p.facets(hx(0xC4B99E), 4, 0.42, 0.05); p.over(|p, x, y, c| if p.h(x / 2, y / 2, 9) > 0.975 { c.scale(0.80) } else { c }) };
    "sandstone" => |p| { p.stone(hx(0xD8C492), 0.6); p.over(|_, _, y, c| if y % 11 == 0 { c.scale(0.88) } else { c }) };
    "red_sandstone" => |p| { p.stone(hx(0xB86C3E), 0.7); p.over(|_, _, y, c| if y % 9 == 0 { c.scale(0.86) } else { c }) };
    "marble" => |p| {
        p.plaster(hx(0xE8E6E3), 0.55);
        p.run(3, Way { n: 2, long: 40, wide: 2.6, bend: 0.16, fork: 0.03, lean: Some((0.9, 0.05)) }, |_, _, _, c, d| c.mix(hx(0xC9C7CC), (d * 0.8).min(0.55)));
        p.run(4, Way { n: 3, long: 34, wide: 0.40, bend: 0.30, fork: 0.09, lean: Some((0.9, 0.05)) }, |p, x, y, c, d| if d > 0.25 { c.mix(hx(0x8E8C98), 0.45 + 0.3 * p.h(x, y, 5)) } else { c.scale(0.97) });
    };
    "black_marble" => |p| {
        p.plaster(hx(0x2A292F), 0.9);
        p.run(3, Way { n: 2, long: 36, wide: 1.8, bend: 0.2, fork: 0.04, lean: Some((2.3, 0.05)) }, |_, _, _, c, d| c.mix(hx(0x4A4852), (d * 0.8).min(0.6)));
        p.run(17, Way { n: 3, long: 30, wide: 0.35, bend: 0.22, fork: 0.10, lean: Some((2.3, 0.08)) }, |p, x, y, c, d| if d > 0.25 { hx(0xD8CDB2).mix(c, 0.65 * p.h(x / 3, y / 3, 5)) } else { c });
    };
    "chalk" => |p| p.facets(hx(0xE2DFD4), 5, 0.30, 0.04);
    "cobble" => |p| p.cobble(hx(0x88888A), hx(0x55555A), 5);
    "mossy_cobble" => |p| { p.cobble(hx(0x85877F), hx(0x4A5246), 5); p.mossed(0.40, |p, x, y| 1.0 - (p.cell(x, y, 5, 0.55).0 * 4.0).min(1.0)) };
    "deep_cobble" => |p| p.cobble(hx(0x565862), hx(0x2F3038), 5);
    "field_stone" => |p| p.cobble(hx(0x9A8E7C), hx(0x5E5548), 4);
    "ore_coal" => |p| ore(p, hx(0x2A2A2E), hx(0x46464C));
    "ore_copper" => |p| ore(p, hx(0xC87A4C), hx(0x5FAE90));
    "ore_iron" => |p| ore(p, hx(0xD0A88A), hx(0xA87A5C));
    "ore_silver" => |p| ore(p, hx(0xDDE4EA), hx(0xA8B4C0));
    "ore_gold" => |p| ore(p, hx(0xF6D24A), hx(0xC8942A));
    "ore_ruby" => |p| ore(p, hx(0xE2324A), hx(0x8E1630));
    "ore_sapphire" => |p| ore(p, hx(0x3C6CE0), hx(0x1E3A92));
    "ore_salt" => |p| ore(p, hx(0xF4EEE8), hx(0xD8C8C4));
    "ore_sulfur" => |p| ore(p, hx(0xE4D83E), hx(0xAEA024));
    "ore_marrow" => |p| {
        p.facets(hx(0x4C464A), 4, 0.8, 0.06);
        p.run(6, Way { n: 3, long: 24, wide: 1.9, bend: 0.40, fork: 0.10, lean: None }, |p, x, y, c, d| if d > 0.72 { hx(0x9A2A32).scale(0.9 + 0.3 * p.h(x, y, 7)) } else if d > 0.34 { hx(0xDCC8A4).scale(0.88 + 0.18 * p.h(x / 2, y / 2, 8)) } else if d > 0.12 { hx(0x5E3032) } else { c.scale(0.84) });
    };
    "crystal" => |p| { let r = Ramp::hard(hx(0x9A6AD8)); p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.9); r.at((3.0 + (id - 0.5) * 4.0 - (ox - oy) * 3.0 + if e < 0.1 { 1.6 } else { 0.0 }) as i32).a(if id > 0.8 { GLOW } else { 255 }) }) };
    // ---- brick and dressed stone
    "stone_brick" => |p| p.ashlar(hx(0x8A8A8C), hx(0x5C5C60), 16);
    "mossy_brick" => |p| { p.ashlar(hx(0x84877E), hx(0x4E5449), 16); p.mossed(0.37, |_, _, y| { let l = y % 16; if l >= 14 { 1.0 } else { (l as f32 - 7.0).max(0.0) / 11.0 } }) };
    "cracked_brick" => |p| { p.ashlar(hx(0x828284), hx(0x545458), 16); p.run(8, Way { n: 3, long: 26, wide: 0.55, bend: 0.65, fork: 0.12, lean: None }, |_, _, _, c, d| if d > 0.3 { hx(0x36363A) } else { c.shift(0.05, 1.0, 0.0) }) };
    "gothic_brick" => |p| p.ashlar(hx(0x5E6069), hx(0x34353D), 11);
    "gothic_trim" => |p| { p.ashlar(hx(0x777A84), hx(0x41434C), 32); p.over(|_, x, y, c| { let e = x.min(31 - x).min(y).min(31 - y); if e == 4 { c.scale(0.6) } else if e == 5 { c.shift(0.08, 1.0, 0.0) } else { c } }) };
    "marble_brick" => |p| p.ashlar(hx(0xE4E0DA), hx(0xB6B0A8), 16);
    "limestone_brick" => |p| p.ashlar(hx(0xD2C6A6), hx(0xA0957A), 11);
    "sandstone_brick" => |p| p.ashlar(hx(0xDCC68E), hx(0xA88E5C), 11);
    "sandstone_glyph" => |p| { p.ashlar(hx(0xDCC68E), hx(0xA88E5C), 32); p.over(|p, x, y, c| { let (gx, gy) = (x / 8, y / 8); let (lx, ly) = (x % 8, y % 8); let k = p.h(gx, gy, 3); let on = (1..7).contains(&lx) && (1..7).contains(&ly) && match (k * 5.0) as i32 { 0 => lx == 3 || (ly == 2 && lx < 6), 1 => (lx - 3).abs() + (ly - 3).abs() == 2, 2 => ly % 2 == 1 && lx > 1, 3 => lx == ly || lx == 6 - ly, _ => (lx == 2 || lx == 5) && ly > 1 }; if on { c.scale(0.58) } else { c } }) };
    "bone_brick" => |p| p.ashlar(hx(0xDDD2B8), hx(0x9A8A70), 16);
    "red_brick" => |p| p.brick(hx(0x9C4A38), hx(MORTAR), 6, 16, 1.0);
    "dark_brick" => |p| p.brick(hx(0x5C3630), hx(0x6E6660), 6, 16, 0.9);
    "brown_brick" => |p| p.brick(hx(0x7A5646), hx(0xB0A492), 6, 16, 0.8);
    "white_brick" => |p| p.brick(hx(0xDCD6CC), hx(0xB4ADA2), 6, 16, 0.5);
    "yellow_brick" => |p| p.brick(hx(0xD2B26A), hx(0xA89468), 6, 16, 0.6);
    "blue_brick" => |p| p.brick(hx(0x4E72A8), hx(0x8492A8), 6, 16, 0.6);
    "black_brick" => |p| p.brick(hx(0x2E2E35), hx(0x1C1C21), 6, 16, 0.7);
    "stone_trim" => |p| { p.plaster(hx(0xCFC8BA), 0.8); p.over(|_, _, y, c| match y { 0 | 1 => c.shift(0.06, 1.0, 0.0), 6 | 22 => c.scale(0.72), 7 | 23 => c.shift(0.05, 1.0, 0.0), 30 | 31 => c.scale(0.66), _ => c }) };
    "column" => |p| { p.plaster(hx(0xDAD3C6), 0.6); p.over(|_, x, _, c| match x % 8 { 0 => c.scale(0.66), 1 => c.scale(0.82), 4 | 5 => c.shift(0.05, 1.0, 0.0), _ => c }) };
    // ---- plaster, timber frame
    "plaster_white" => |p| p.plaster(hx(0xECE6DA), 1.0);
    "plaster_cream" => |p| p.plaster(hx(0xE4D3AE), 1.0);
    "plaster_yellow" => |p| p.plaster(hx(0xDDB45C), 1.0);
    "plaster_red" => |p| p.plaster(hx(0xA4503E), 1.0);
    "plaster_pink" => |p| p.plaster(hx(0xE0B2A0), 1.0);
    "plaster_green" => |p| p.plaster(hx(0x9CB08C), 1.0);
    "plaster_blue" => |p| p.plaster(hx(0x8CA8C0), 1.0);
    "plaster_teal" => |p| p.plaster(hx(0x4E9A9A), 1.2);
    "wainscot" => |p| {
        p.plaster(hx(0xE2CDB4), 0.6);
        let r = Ramp::new(hx(0x7A5236), 0.05, 0.4);
        p.over(|p, x, y, c| {
            if y < 17 { return c }
            // a line of paint above the rail, the rail, and panels under it
            if y == 17 { return hx(0xA8785A) }
            if y == 18 { return c }
            let grain = (p.n(x, y * 4, 6, 6) - 0.5) * 1.6;
            if y < 22 { return r.at([5, 4, 1][(y - 19) as usize] + grain as i32) }
            let lx = x % 16;
            let (inner, v) = ((3..13).contains(&lx) && (24..30).contains(&y), y - 22);
            r.at((if !inner { if lx == 0 { 1.0 } else { 3.4 } } else if lx == 3 || v == 2 { 0.8 } else if lx == 12 || v == 7 { 4.8 } else { 2.8 } + grain) as i32)
        })
    };
    "frame_plain" => |p| frame(p, 0);
    "frame_cross" => |p| frame(p, 1);
    "frame_diag" => |p| frame(p, 2);
    "shoji" => |p| p.each(|p, x, y| { let (lx, ly) = (x % 8, y % 8); if lx == 0 || ly == 0 || x == 31 || y == 31 { hx(0x4A3326).a(255) } else { hx(0xF3EBD8).mix(hx(0xE2D4B8), p.n(x, y, 5, 1) * 0.7).a(GLOW) } });
    "red_lacquer" => |p| {
        // coat upon coat, rubbed down between: hardly any grain, a sheen along it, and at the joint a dark line
        let r = Ramp::new(hx(0xB2322A), 0.026, 0.05);
        p.paint(|p, x, y| {
            let l = y % 16;
            if l == 15 { return hx(0x5A1816) }
            r.at((3.0 + (p.h(x / 5, y, 1) - 0.5) * 0.9 + (p.n(x, y * 3, 5, 2) - 0.5) * 1.6 + match l { 0 => 1.4, 3 | 4 => 1.8, 5 => 0.8, 13 => -0.8, 14 => -1.6, _ => 0.0 }).round() as i32)
        })
    };
    // ---- concrete and city
    "concrete" => |p| p.plaster(hx(0xA6A8AA), 1.1);
    "concrete_dark" => |p| p.plaster(hx(0x4C4F55), 1.2);
    "concrete_white" => |p| p.plaster(hx(0xE2E4E6), 0.6);
    "concrete_panel" => |p| { p.plaster(hx(0xB6B8BA), 0.9); p.over(|_, x, y, c| if x == 0 || y == 0 { c.scale(0.68) } else if (x == 6 || x == 25) && (y == 6 || y == 25) { c.scale(0.6) } else if y == 1 || x == 1 { c.shift(0.05, 1.0, 0.0) } else { c }) };
    "cladding_white" => |p| p.tiles(hx(0xE6E9EC), hx(0xB4BAC0), 16, 0.4, false);
    "cladding_blue" => |p| p.tiles(hx(0x3E6CB4), hx(0x2C4C86), 8, 0.6, true);
    "cladding_black" => |p| p.tiles(hx(0x2C2F36), hx(0x17181D), 16, 0.6, true);
    "cladding_red" => |p| p.tiles(hx(0xC8402E), hx(0x8A2418), 16, 0.4, true);
    "asphalt" => |p| p.soil(hx(0x46474B), 0.55, 0.06);
    "asphalt_line" => |p| { p.soil(hx(0x46474B), 0.55, 0.06); p.over(|p, x, y, c| if (13..19).contains(&x) && p.h(x / 2, y / 2, 5) > 0.08 { hx(0xE8E4D4) } else { c }) };
    "crosswalk" => |p| { p.soil(hx(0x46474B), 0.55, 0.06); p.over(|p, x, y, c| if x % 16 < 8 && p.h(x / 2, y / 2, 5) > 0.06 { hx(0xE6E4DC) } else { c }) };
    // a grooved rail let into the setts, worn bright on top and never quite dry in the groove
    "tram_rail_x" => |p| { p.tiles(hx(0x6A6A70), hx(0x424248), 8, 0.9, false); p.over(|p, x, y, c| tram_rail(y, p.h(x / 3, y, 7), c)) };
    "tram_rail_z" => |p| { p.tiles(hx(0x6A6A70), hx(0x424248), 8, 0.9, false); p.over(|p, x, y, c| tram_rail(x, p.h(y / 3, x, 7), c)) };
    "paver" => |p| p.tiles(hx(0xB9B6B0), hx(0x86837E), 11, 1.0, false);
    "paver_dark" => |p| p.tiles(hx(0x6A6A70), hx(0x424248), 16, 0.9, false);
    "paver_warm" => |p| p.brick(hx(0xB48C74), hx(0x8E7462), 8, 16, 0.9);
    "tactile" => |p| { p.plaster(hx(0xD9B02E), 0.7); p.over(|_, x, y, c| match x % 8 { 1 | 2 => c.shift(0.09, 1.0, 0.0), 3 => c.scale(0.7), _ => if y % 32 == 0 { c.scale(0.7) } else { c } }) };
    "curb" => |p| { p.plaster(hx(0x9C9EA2), 1.0); p.over(|_, x, y, c| if x == 0 || y == 31 { c.scale(0.7) } else if y == 0 { c.shift(0.07, 1.0, 0.0) } else { c }) };
    "plaza" => |p| { p.tiles(hx(0xCDBFA2), hx(0x978A70), 16, 0.8, false); p.over(|_, x, y, c| if ((x % 16) - 8).abs() + ((y % 16) - 8).abs() < 4 { c.mix(hx(0x8E5A48), 0.6) } else { c }) };
    // ---- interior floors
    "tile_check" => |p| p.paint(|p, x, y| { let b = (x / 16 + y / 16) % 2 == 0; let e = (x % 16).min(y % 16); let c = if b { hx(0x26262B) } else { hx(0xE9E4DA) }; let c = c.scale(0.95 + 0.07 * p.h(x / 3, y / 3, 1)); if e == 0 { c.mix(hx(0x88847C), 0.4) } else if e == 1 { c.shift(0.04, 1.0, 0.0) } else { c } });
    "tile_white" => |p| p.tiles(hx(0xE8EDEE), hx(0xAEB8BC), 8, 0.4, true);
    "tile_teal" => |p| p.tiles(hx(0x4FA6A0), hx(0x2E6A68), 8, 0.7, true);
    "tile_mosaic" => |p| { let cs = [0xB2483A, 0xD8A84A, 0xE8D8B4, 0x7E3A34]; p.paint(|p, x, y| { if x % 4 == 3 || y % 4 == 3 { hx(0xC9B79C) } else { let d = (x / 4 + y / 4) % 4; hx(cs[((d + (p.h(x / 4, y / 4, 1) * 1.3) as i32) % 4) as usize]) } }) };
    "terrazzo" => |p| p.paint(|p, x, y| { let b = hx(0xDAD6CC).scale(0.97 + 0.05 * p.h(x / 2, y / 2, 1)); let k = p.h(x / 2, y / 2, 5); if k < 0.05 { hx(0xB8AFA2) } else if k < 0.085 { hx(0x9FA6A8) } else if k < 0.10 { hx(0xC49A80) } else { b } });
    "parquet" => |p| { let r = Ramp::new(hx(0xB98A54), 0.045, 0.4); p.paint(|p, x, y| { let (gx, gy) = (x / 16, y / 16); let v = (gx + gy) % 2 == 0; let (a, b) = if v { (x % 16, y % 16) } else { (y % 16, x % 16) }; if a % 8 == 7 || b == 15 { return r.at(1); } r.at((3.0 + (p.h(gx * 2 + a / 8, gy, 1) - 0.5) * 2.6 + (p.n(if v { x } else { x * 4 }, if v { y * 4 } else { y }, 6, 2) - 0.5) * 1.6).round() as i32) }) };
    "tatami" => |p| { let r = Ramp::new(hx(0xB9AE6E), 0.035, 0.3); p.paint(|p, x, y| if x < 2 || x > 29 { hx(0x2F4A3A) } else { r.at((3.0 + if y % 2 == 0 { 0.8 } else { -0.6 } + (p.h(x / 3, y, 1) - 0.5) * 1.6) as i32) }) };
    "carpet_red" => |p| p.carpet(hx(0x8E2A30), hx(0x5E1A24), hx(0xC8983E));
    "carpet_blue" => |p| p.carpet(hx(0x2E4A7A), hx(0x1C2E54), hx(0xC8B06A));
    "carpet_brown" => |p| p.carpet(hx(0x6E3A2E), hx(0x4A2622), hx(0x8E5A3E));
    "carpet_office" => |p| p.paint(|p, x, y| hx(0x5A6270).scale(0.9 + 0.16 * p.h(x, y, 1)));
    // ---- wood
    "oak_planks" => |p| p.planks(hx(0xB08A54), 4, 0.8);
    "birch_planks" => |p| p.planks(hx(0xD8C290), 4, 0.6);
    "spruce_planks" => |p| p.planks(hx(0x7C5838), 4, 0.8);
    "dark_planks" => |p| p.planks(hx(0x4A3122), 4, 0.9);
    "cherry_planks" => |p| p.planks(hx(0xC28274), 4, 0.6);
    "grey_planks" => |p| p.planks(hx(0x8C867C), 4, 1.2);
    "teak_planks" => |p| p.planks(hx(0x94603A), 4, 0.8);
    "oak_log" => |p| p.bark(hx(0x705338), hx(0x3E2C1E), 1.0);
    "birch_log" => |p| {
        // paper-white, a little grey to one side, with short slits lying across it and here and there an eye
        p.plaster(hx(0xDEDACE), 0.7);
        p.over(|p, x, y, c| c.scale(1.02 - 0.10 * p.n(x, y / 6, 6, 9)));
        let s = p.s;
        for i in 0..23 {
            let (x, y, w) = ((hash01(s, &[i, 1]) * 32.0) as i32, (hash01(s, &[i, 2]) * 32.0) as i32, 2 + (hash01(s, &[i, 3]) * 5.0) as i32);
            for d in 0..w {
                let c = if d == 0 || d == w - 1 { hx(0x8E877C) } else { hx(0x57504A) };
                p.c.set(wrap(x + d), y, c);
            }
            p.c.set(wrap(x + w / 2), wrap(y + 1), hx(0xC4BEB2));
        }
        // where a twig has been
        for (dy, a, b) in [(-1, 1, 3), (0, 0, 4), (1, 1, 3)] {
            for dx in a..=b { p.c.set(17 + dx, 21 + dy, hx(if dx == 2 && dy == 0 { 0x38322E } else { 0x6E665C })); }
        }
    };
    "spruce_log" => |p| p.bark(hx(0x6A4E36), hx(0x38281C), 1.0);
    "dark_log" => |p| p.bark(hx(0x5C4638), hx(0x30241C), 1.0);
    "cherry_log" => |p| p.bark(hx(0x76484A), hx(0x42262A), 0.8);
    "palm_log" => |p| {
        // rings where leaves have been, ragged, one above another, and fibres down between them
        let r = Ramp::new(hx(0x9A7E58), 0.050, 0.4);
        p.paint(|p, x, y| {
            let l = wrap(y + ((p.n(x, 3, 7, 7) - 0.5) * 5.0) as i32) % 8;
            let t = 3.4 - l as f32 * 0.16 + (p.h(x, y / 5, 1) - 0.5) * 2.2;
            r.at(match l { 7 => 0.4, 0 => t + 1.4, _ => t }.round() as i32)
        })
    };
    "dead_log" => |p| p.bark(hx(0x8A8076), hx(0x4E4640), 1.2);
    "log_top" => |p| p.rings(hx(0xB8925C), hx(0x5C4430));
    "dark_top" => |p| p.rings(hx(0x7A5638), hx(0x33251C));
    "beam" => |p| { p.bark(hx(0x5E4028), hx(0x34221A), 0.5); };
    "door_oak" => |p| p.door(hx(0xA07848), 1, false);
    "door_dark" => |p| p.door(hx(0x4E3424), 2, false);
    "door_red" => |p| p.door(hx(0x8E2C28), 1, false);
    "door_green" => |p| p.door(hx(0x3E6A52), 1, false);
    "panel_oak" => |p| p.panel(hx(0x9C7244), 1, 1);
    "panel_dark" => |p| p.panel(hx(0x5A3A28), 1, 1);
    "panel_white" => |p| p.panel(hx(0xDAD5CB), 1, 1);
    // ---- roofs
    "roof_red" => |p| p.barrel_tile(hx(0xAE4632));
    "roof_rust" => |p| { p.barrel_tile(hx(0x8E4C34)); p.over(|p, x, y, c| if p.n(x, y, 5, 8) > 0.70 { c.mix(hx(0x5E5A3E), 0.45) } else { c }) };
    "roof_brown" => |p| p.shingle(hx(0x7A5236), 8, 11, false);
    "roof_slate" => |p| p.shingle(hx(0x565C68), 8, 11, false);
    "roof_blue" => |p| p.barrel_tile(hx(0x3A587E));
    "roof_black" => |p| p.barrel_tile(hx(0x34363F));
    "roof_copper" => |p| p.shingle(hx(0x5CA68E), 8, 16, false);
    "roof_gold" => |p| p.barrel_tile(hx(0xE0AE2E));
    "roof_wood" => |p| p.shingle(hx(0x8E7656), 8, 6, false);
    "thatch" => |p| p.straw(hx(0xC0A05A), true);
    "hay" => |p| p.straw(hx(0xD4B24C), false);
    "corrugated" => |p| { p.corrugated(hx(0x9AA2A8)); };
    "corrugated_rust" => |p| { p.corrugated(hx(0xA09A92)); p.rusted(0.52) };
    // ---- metal
    "iron" => |p| p.metal(hx(0xB8BCC2), true, 32);
    "steel" => |p| p.metal(hx(0x767C86), true, 16);
    "steel_dark" => |p| p.metal(hx(0x3E434C), true, 16);
    "brushed" => |p| p.metal(hx(0xAEB4BA), false, 0);
    "rust_plate" => |p| { p.metal(hx(0x8A8278), true, 16); p.rusted(0.50) };
    "rust_heavy" => |p| { p.metal(hx(0x74665C), true, 16); p.rusted(0.86) };
    "copper" => |p| p.metal(hx(0xC0744C), true, 16);
    "verdigris" => |p| {
        // green all over in the end; copper shows where hands and rain have rubbed: along the edges of the plates
        p.metal(hx(0x64AC94), true, 16);
        p.over(|p, x, y, c| c.mix(hx(0x8ACDB4), 0.55 * (p.n(x, y, 6, 4) - 0.35).max(0.0)).mix(hx(0x3E7E6E), 0.8 * (p.n(x + 9, y, 7, 5) - 0.60).max(0.0)));
        p.run(6, Way { n: 7, long: 12, wide: 0.7, bend: 0.12, fork: 0.0, lean: Some((std::f32::consts::FRAC_PI_2, 0.7)) }, |_, _, _, c, d| c.mix(hx(0xB4E0CC), (d * 0.6).min(0.4)));
        p.over(|p, x, y, c| { let e = (x % 16).min(15 - x % 16).min(y % 16).min(15 - y % 16); if e < 2 && p.n(x, y, 9, 8) > 0.50 + e as f32 * 0.10 { c.mix(hx(0xA8683E), 0.72) } else { c } });
    };
    "brass" => |p| p.metal(hx(0xC8A04A), true, 16);
    "gold" => |p| p.metal(hx(0xF0C23A), false, 16);
    "grate" => |p| p.grate(hx(0x5E646E), 8);
    "bars" => |p| p.each(|_, x, y| { let l = x % 8; if (3..5).contains(&l) { hx(if l == 3 { 0x8E949E } else { 0x4C525C }).a(255) } else if y % 16 < 2 { hx(0x6A707A).a(255) } else { [0; 4] } });
    "vent" => |p| { p.metal(hx(0x8A9098), true, 32); p.over(|_, x, y, c| if (5..27).contains(&x) && (5..27).contains(&y) { match y % 4 { 0 => hx(0x24272C), 1 => hx(0x3A3E46), 2 => c.shift(0.05, 1.0, 0.0), _ => c } } else { c }) };
    "pipes" => |p| { let r = Ramp::new(hx(0x7C828A), 0.06, 0.2); p.paint(|p, x, y| { let l = x % 11; if l > 8 { hx(0x1E2024) } else if y % 16 < 3 { hx(0x4E545C).scale(if l < 4 { 1.2 } else { 0.8 }) } else { r.at([1, 3, 5, 6, 4, 3, 2, 1, 0][l as usize]).scale(0.96 + 0.06 * p.h(l, y / 4, 1)) } }) };
    "circuit" => |p| p.each(|p, x, y| { let (gx, gy) = (x / 8, y / 8); let (lx, ly) = (x % 8, y % 8); let k = p.h(gx, gy, 1); let on = if k < 0.4 { lx == 3 } else if k < 0.7 { ly == 3 } else { (lx == 3 && ly >= 3) || (ly == 3 && lx >= 3) }; if on { hx(0x3EE8D0).a(GLOW) } else { hx(0x1A2028).scale(0.9 + 0.3 * p.h(x / 2, y / 2, 2)).a(255) } });
    "hazard" => |p| p.paint(|p, x, y| if (x + y) % 16 < 8 { hx(0xE0B028) } else { hx(0x24242A) }.scale(0.92 + 0.1 * p.h(x / 2, y / 2, 1)));
    "chain" => |p| p.each(|_, x, y| { let l = y % 8; let a = (13..19).contains(&x); let hole = (15..17).contains(&x) && (2..6).contains(&l); if (a && !hole && l < 7) || ((15..17).contains(&x) && l >= 6) { hx(if x < 15 { 0x9AA0AA } else { 0x5C626C }).a(255) } else { [0; 4] } });
    // ---- glass and light
    "glass" => |p| p.glass(hx(0xD6E2E6), 1, 1, hx(0xC8E2EE), 46, 1);
    "glass_pane" => |p| p.glass(hx(0xE8E4DA), 2, 2, hx(0xB6D6E6), 56, 2);
    "glass_dark" => |p| p.glass(hx(0x2A3038), 1, 1, hx(0x35506A), 190, 2);
    "glass_curtain" => |p| p.glass(hx(0x8A97A4), 2, 1, hx(0x4A7CA4), 205, 1);
    "glass_lattice" => |p| p.each(|_, x, y| if (x + y) % 8 == 0 || (x - y).rem_euclid(8) == 0 || x < 2 || x > 29 || y < 2 || y > 29 { hx(0x3A3A40).a(255) } else { hx(0xC2D8C0).a(84) });
    "glass_stained" => |p| { let cs = [0xB0283A, 0x2A52A8, 0xD8A62C, 0x2E8A54, 0x7A3AA0]; p.each(|p, x, y| { let (e, id, ..) = p.cell(x, y, 5, 0.3); if e < 0.1 { hx(0x1E1E24).a(255) } else { hx(cs[(id * 5.0) as usize % 5]).a(196) } }) };
    "lamp_white" => |p| p.lamp(hx(0xFFF6DC), hx(0xC8C4B8), 32);
    "lamp_warm" => |p| p.lamp(hx(0xFFC978), hx(0x5A4028), 32);
    "lamp_tube" => |p| p.each(|_, x, y| if (11..21).contains(&y) && (2..30).contains(&x) { hx(0xF6FBFF).a(GLOW) } else { hx(0xB6BABE).a(255) });
    "lamp_street" => |p| p.lamp(hx(0xFFF2D2), hx(0x30343C), 32);
    "ember" => |p| p.each(|p, x, y| { let v = p.n(x, y, 7, 1); if v > 0.52 { hx(0xFF8A2A).mix(hx(0xFFE08A), (v - 0.52) * 4.0).a(GLOW) } else { hx(0x3A1E18).a(255) } });
    "fire" => |p| p.each(|p, x, y| { let h = p.n(x, 0, 7, 1) * 20.0 + 8.0; let d = (31 - y) as f32; if d > h || (x < 3 || x > 28) { [0; 4] } else { let t = d / h; hx(0xFFF0A0).mix(hx(0xE8481A), t).a(GLOW) } });
    "screen" => |p| p.each(|p, x, y| if x < 2 || x > 29 || y < 2 || y > 25 { hx(0x1C1E22).a(255) } else { let l = p.h(y / 2, 0, 1); let on = (x - 4) as f32 / 24.0 < l && y % 2 == 0 && x > 3; (if on { hx(0x7CF0C0) } else { hx(0x123038) }).a(GLOW) });
    "neon_pink" => |p| p.neon(hx(0xFF3D91), hx(0x24161E), 2);
    "neon_cyan" => |p| p.neon(hx(0x2AE8E0), hx(0x141E24), 2);
    "neon_yellow" => |p| p.neon(hx(0xFFD23A), hx(0x221E14), 2);
    "neon_red" => |p| p.neon(hx(0xFF3A2E), hx(0x241414), 2);
    "neon_bar_pink" => |p| p.neon(hx(0xFF3D91), hx(0x24161E), 0);
    "neon_bar_cyan" => |p| p.neon(hx(0x2AE8E0), hx(0x141E24), 0);
    "neon_bar_violet" => |p| p.neon(hx(0x9A5AFF), hx(0x1A1626), 0);
    "neon_frame" => |p| p.neon(hx(0xB6F24A), hx(0x16201A), 1);
    "police_blue" => |p| p.lamp(hx(0x4A8CFF), hx(0x24324E), 32);
    // ---- cloth, dyed by vertex colour
    "cloth" => |p| p.weave(0);
    "cloth_twill" => |p| p.weave(1);
    "cloth_rib" => |p| p.weave(2);
    "gingham" => |p| p.gingham(hx(0xB02A30), hx(0xF0E6D8), 4);
    "awning_red" => |p| p.paint(|p, x, _| if x % 16 < 8 { hx(0xB8322E) } else { hx(0xEFE6D6) }.scale(0.95 + 0.06 * p.h(x / 2, 0, 1)));
    "awning_indigo" => |p| p.paint(|p, x, y| if (x % 16 - 8).pow(2) + (y % 16 - 8).pow(2) < 14 { hx(0xE8E4D8) } else { hx(0x2C3F6E) }.scale(0.94 + 0.08 * p.h(x / 2, y / 2, 1)));
    "awning_ochre" => |p| p.paint(|p, x, _| if x % 16 < 8 { hx(0xC08A34) } else { hx(0x5E3A2A) }.scale(0.94 + 0.08 * p.h(x / 2, 0, 1)));
    "awning_green" => |p| p.paint(|p, x, _| if x % 16 < 8 { hx(0x3E7A4E) } else { hx(0xEFE6D6) }.scale(0.95 + 0.06 * p.h(x / 2, 0, 1)));
    "sluice" => |p| p.each(|p, x, y| {
        let plank = x / 8;
        let mut k = 0.78 + (p.h(plank, 0, 3) - 0.5) * 0.18 + (p.n(x, y / 3, 4, 7) - 0.5) * 0.22;
        if x % 8 == 0 { k *= 0.5 }
        // iron straps, bolted, weeping rust
        let strap = matches!(y, 4..=8 | 23..=27);
        if strap { let bolt = x % 8 == 4 && matches!(y, 6 | 25); return hx(if bolt { 0xB8BEC8 } else { 0x4E5460 }).scale(0.9 + (p.h(x, y, 5) - 0.5) * 0.2).a(255) }
        let weep = matches!(y, 9..=14 | 28..=31) && p.h(x, 1, 9) > 0.6;
        if weep { hx(0x8A4A28).scale(k * 1.1).a(255) } else { hx(0x7A5A3C).scale(k * 1.15).a(255) }
    });
    "fur" => |p| p.each(|p, x, y| { let k = 0.84 + (p.n(x, y, 3, 5) - 0.5) * 0.22 + if p.h(x, y / 3, 11) > 0.72 { -0.10 } else { 0.0 } + if p.h(x, y / 2, 12) > 0.86 { 0.08 } else { 0.0 }; hx(0xFFFFFF).scale(k).a(255) });
    "fleece" => |p| p.each(|p, x, y| { let (a, b) = ((x as f32 * 0.9 + (y as f32 * 0.7).sin() * 1.6).sin(), (y as f32 * 0.95 + (x as f32 * 0.6).cos() * 1.5).sin()); hx(0xFFFFFF).scale(0.88 + 0.07 * a * b + (p.h(x, y, 3) - 0.5) * 0.07).a(255) });
    "plume" => |p| p.each(|p, x, y| { let r = y / 5; let o = if r % 2 == 0 { 0 } else { 3 }; let q = (x + o) % 6; let edge = y % 5 == 4 || (q == 0 && y % 5 > 1); hx(0xFFFFFF).scale(if edge { 0.70 } else { 0.92 + (p.h(x, y, 2) - 0.5) * 0.08 }).a(255) });
    "leather" => |p| { p.soil(hx(0x7A4E32), 0.5, 0.02); p.over(|p, x, y, c| if (p.n(x, y, 7, 4) - 0.5).abs() < 0.02 { c.scale(0.75) } else { c }) };
    "wax" => |p| p.plaster(hx(0xF0E2B8), 0.7);
    "wool" => |p| p.each(|p, x, y| { let (e, _, ox, oy) = p.cell(x, y, 8, 0.0); let v = ((0.86 - (ox + oy) * 0.12 - if e < 0.12 { 0.14 } else { 0.0 }) * 255.0) as u8; [v, v, v, 255] });
    // ---- goods and faces for props
    "books" => |p| books(p);
    "paper" => |p| { p.plaster(hx(0xEDE3C8), 0.7); p.over(|p, x, y, c| if y % 4 == 2 && x > 3 && x < 4 + (p.h(y / 4, 0, 1) * 24.0) as i32 + 2 { hx(0x6A5E50) } else { c }) };
    "map" => |p| { p.plaster(hx(0xDDC898), 0.8); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 2); if v > 0.58 { hx(0x7E9A5E) } else if (v - 0.58).abs() < 0.03 { hx(0x5A4632) } else if v < 0.32 { hx(0x86A6B4) } else { c } }) };
    "menu" => |p| { p.plaster(hx(0x2C3A34), 0.8); p.over(|p, x, y, c| if x < 2 || x > 29 || y < 2 || y > 29 { hx(0x8A6238) } else if y % 5 == 3 && (5..9 + (p.h(y, 0, 1) * 17.0) as i32).contains(&x) { hx(0xE6E2D6) } else { c }) };
    "sign" => |p| { p.planks(hx(0xB08A54), 2, 0.5); p.over(|_, x, y, c| if x < 2 || x > 29 || y < 2 || y > 29 { hx(0x5E4028) } else { c }) };
    "art_land" => |p| art(p, 0);
    "art_face" => |p| art(p, 1);
    "art_abstract" => |p| art(p, 2);
    "art_sea" => |p| art(p, 3);
    "clock" => |p| { p.plaster(hx(0xEFE8D8), 0.4); p.over(|_, x, y, c| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = dx.hypot(dy); if d > 14.5 { hx(0x5E4028) } else if d > 12.5 { hx(0xC8A04A) } else if (dx.abs() < 1.0 && (-9.0..1.0).contains(&dy)) || (dy.abs() < 1.0 && (-1.0..7.0).contains(&dx)) || (d > 10.5 && (dx.abs() < 1.0 || dy.abs() < 1.0)) { hx(0x2A2420) } else { c } }) };
    "keys" => |p| p.paint(|p, x, y| if x % 4 == 3 || y % 5 == 4 { hx(0x2A2C32) } else { hx(0xD6D4CC).scale(0.9 + 0.12 * p.h(x / 4, y / 5, 1)) });
    "piano" => |p| p.paint(|_, x, y| { let l = x % 4; let b = [1, 2, 4, 5, 6].contains(&((x / 4) % 7)) && l == 3 && y < 20; if b || (x % 4 == 0 && x % 28 != 0 && y < 20 && [1, 2, 4, 5, 6].contains(&((x / 4) % 7))) { hx(0x1C1C20) } else if l == 3 { hx(0xB8B4AA) } else { hx(0xF2EEE4) } });
    "ceramic" => |p| p.plaster(hx(0xF2EFEA), 0.4);
    "terracotta" => |p| p.plaster(hx(0xB66A44), 1.0);
    "coffee" => |p| p.paint(|p, x, y| hx(0x4A2A1A).mix(hx(0x8A5A3A), ((p.n(x, y, 4, 1) - 0.55) * 3.0).clamp(0.0, 1.0)));
    "tea" => |p| p.plaster(hx(0xA8602A), 0.6);
    "beer" => |p| p.plaster(hx(0xD8942A), 0.6);
    "wine" => |p| p.plaster(hx(0x5E1626), 0.6);
    "milk" => |p| p.plaster(hx(0xF6F2E8), 0.3);
    "crust" => |p| { p.soil(hx(0xC08A48), 0.7, 0.05); };
    "crumb" => |p| p.soil(hx(0xEED9A8), 0.5, 0.06);
    "cake" => |p| p.paint(|p, x, y| if y < 9 + (p.h(x / 3, 0, 1) * 5.0) as i32 { hx(0xF6D6DC) } else if (18..21).contains(&y) { hx(0xF2EAD6) } else { hx(0x8A5434) });
    "cheese" => |p| { p.plaster(hx(0xEBC14E), 0.6); p.over(|p, x, y, c| { let (_, id, ox, oy) = p.cell(x, y, 5, 0.0); if id > 0.45 && ox.hypot(oy) < 0.26 { c.scale(0.78) } else { c } }) };
    "meat" => |p| {
        p.quick(hx(0xB0443C), 0.0);
        p.run(8, Way { n: 5, long: 24, wide: 0.55, bend: 0.20, fork: 0.03, lean: Some((0.5, 0.10)) }, |p, x, y, c, d| if d > 0.32 { hx(0xEBCFBC).scale(0.92 + 0.1 * p.h(x, y, 9)) } else { c.mix(hx(0xE0A898), 0.5) });
    };
    "cooked" => |p| p.soil(hx(0x8A5230), 0.8, 0.04);
    "fish" => |p| p.shingle(hx(0x8FA8B4), 4, 4, true);
    "fruit_red" => |p| p.plaster(hx(0xC8302C), 0.9);
    "fruit_green" => |p| p.plaster(hx(0x6EA43A), 0.9);
    "fruit_orange" => |p| p.plaster(hx(0xE88A2A), 0.9);
    "fruit_yellow" => |p| p.plaster(hx(0xEBCB3E), 0.9);
    "fruit_purple" => |p| p.plaster(hx(0x6A3A82), 0.9);
    "veg_leaf" => |p| p.leaves(0.0, Some(hx(0x6E9A3C)), None);
    "plastic" => |p| p.each(|p, x, y| { let v = ((0.93 + (p.n(x, y, 3, 1) - 0.5) * 0.06) * 255.0) as u8; [v, v, v, 255] });
    "burner" => |p| p.paint(|_, x, y| { let (dx, dy) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let d = dx.hypot(dy); if (4.0..5.6).contains(&d) { hx(0x17171A) } else if d < 1.6 { hx(0x4A4A50) } else { hx(0x2C2D32) } });
    "dial" => |p| { p.metal(hx(0x9AA0A8), false, 0); p.over(|_, x, y, c| { let (dx, dy) = ((x % 11) as f32 - 5.0, y as f32 - 10.0); let d = dx.hypot(dy); if d < 3.6 { hx(0x24262C) } else if d < 4.4 { hx(0xD0D4DA) } else { c } }) };
    "coin" => |p| p.metal(hx(0xE8BE44), false, 8);
    // ---- for furniture: cloth first (pale, to be dyed), then what is pictured whole
    "velvet" => |p| p.each(|p, x, y| { let k = 0.80 + (p.n(x, y, 4, 1) - 0.5) * 0.30 + if p.h(x, y / 3, 2) > 0.80 { 0.06 } else { 0.0 }; hx(0xFFFFFF).scale(k).a(255) });
    "damask" => |p| p.each(|_, x, y| { let (u, v) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let r = u.hypot(v) * (1.0 + 0.34 * (v.atan2(u) * 4.0).cos()); let on = r < 4.6 || (u.abs() + v.abs() - 12.6).abs() < 1.2; hx(0xFFFFFF).scale(if on { 0.98 } else { 0.76 } + if (x + y) % 2 == 0 { 0.02 } else { 0.0 }).a(255) });
    "ticking" => |p| p.each(|p, x, y| { let l = x % 8; let c = if l == 1 || l == 3 { hx(0x5E7088) } else { hx(0xE6DCC4) }; c.scale(0.94 + 0.08 * p.h(x / 2, y / 2, 1)).a(255) });
    "sackcloth" => |p| p.each(|p, x, y| { let w = if (x / 2 + y / 2) % 2 == 0 { 1.0 } else { 0.84 }; hx(0xB49A6C).scale(w * (0.88 + 0.24 * p.n(x, y, 5, 1))).a(255) });
    "patchwork" => |p| p.each(|p, x, y| { let (gx, gy) = (x / 8, y / 8); let (lx, ly) = (x % 8, y % 8); let c = hx([0x9C4A3E, 0xC79A4E, 0x5A7050, 0x6A7E96, 0xE2D4B4, 0x7A4A56][(p.h(gx, gy, 1) * 6.0) as usize % 6]); if lx == 0 || ly == 0 { return hx(0x4A3A30).mix(c, 0.35).a(255) } let two = p.h(gx, gy, 2) > 0.6 && lx + ly > 8; (if two { c.shift(0.12, 0.8, 0.3) } else if p.h(gx, gy, 3) > 0.6 && (lx + ly) % 3 == 0 { c.scale(0.80) } else { c }).scale(0.94 + 0.1 * p.h(x, y, 4)).a(255) });
    "knit" => |p| p.each(|_, x, y| { let k = [0.98, 0.86, 0.70, 0.88][((x + if x % 8 < 4 { y } else { 32 - y }) % 4) as usize] - if x % 8 == 7 || x % 8 == 3 { 0.10 } else { 0.0 }; hx(0xFFFFFF).scale(k).a(255) });
    "wicker" => |p| p.each(|p, x, y| { let (gx, gy) = (x / 4, y / 4); let over = (gx + gy) % 2 == 0; let l = if over { y % 4 } else { x % 4 }; let k = [0.74, 1.0, 0.94, 0.62][l as usize]; hx(0xB98F54).scale(k * (0.88 + 0.22 * p.h(gx, gy, 1))).a(255) });
    "rush" => |p| p.each(|p, x, y| { let (u, v) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs()); let k = if u > v { y } else { x }; let e = (u - v).abs() < 0.8; hx(0xC2A25C).scale(if e { 0.60 } else { [0.98, 0.86, 0.72][(k % 3) as usize] } * (0.90 + 0.16 * p.h(k, (u > v) as i32, 1))).a(255) });
    "rope" => |p| p.each(|p, x, y| { let l = (x + y) % 6; hx(0xB89458).scale([0.58, 0.84, 1.0, 1.02, 0.92, 0.76][l as usize] * (0.92 + 0.14 * p.h((x + y) / 6, 0, 1))).a(255) });
    "hair" => |p| p.each(|p, x, y| { let w = x + ((y as f32 * 0.21 + p.h(x / 5, 0, 3) * 6.0).sin() * 1.5) as i32; hx(0xFFFFFF).scale(0.52 + 0.46 * p.h(wrap(w), y / 13, 1)).a(255) });
    "peel" => |p| { p.planks(hx(0x9A8468), 4, 0.8); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 7) * 0.65 + p.n(x, y, 11, 8) * 0.35; if v > 0.46 { hx(0xE4E0D4).scale(0.92 + 0.1 * p.h(x / 2, y / 2, 9)) } else if v > 0.43 { c.scale(0.62) } else { c } }) };
    "crackle" => |p| p.each(|p, x, y| { let (e, id, ..) = p.cell(x, y, 5, 0.4); hx(0xFFFFFF).scale(if e < 0.06 { 0.70 } else { 0.90 + 0.10 * id }).a(255) });
    "porcelain" => |p| { p.plaster(hx(0xF2F2F2), 0.3); p.over(|p, x, y, c| { let (u, v) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let r = u.hypot(v); let a = v.atan2(u) + p.h(x / 16, y / 16, 1) * 6.0; let leaf = r < 6.6 && (a * 3.0 + r * 0.5).sin() > 0.55 && r > 1.6; if leaf || r < 1.4 { hx(0x2E54A0) } else if y % 16 == 15 { hx(0x4A70B8) } else { c } }) };
    "delft" => |p| p.each(|p, x, y| { let (lx, ly) = (x % 16, y % 16); if lx == 15 || ly == 15 { return hx(0xA8A294).a(255) } let (u, v) = (lx as f32 - 7.0, ly as f32 - 7.0); let c = (u.abs() + v.abs() > 11.4) as i32; let k = p.h(x / 16, y / 16, 2); let fig = if k < 0.34 { u.abs() < 1.2 && (-4.0..4.0).contains(&v) || v > 1.0 && u.abs() < v } else if k < 0.67 { (u * u + (v + 1.0).powi(2)).sqrt() < 3.4 || u.abs() < 0.8 && v > 0.0 && v < 5.0 } else { (v - (u * 0.8).sin() * 1.6).abs() < 0.9 && u.abs() < 5.5 }; (if fig || c == 1 { hx(0x3A62A8) } else { hx(0xEDEFEE) }).scale(0.95 + 0.06 * p.h(x / 2, y / 2, 1)).a(255) });
    "zellige" => |p| p.each(|p, x, y| { let (u, v) = (((x % 16) as f32 - 7.5).abs(), ((y % 16) as f32 - 7.5).abs()); let (d, m) = (u + v, u.max(v)); let c = if m < 2.4 && d < 3.4 { hx(0xE8C860) } else if m < 5.0 && d < 7.2 || d < 5.6 { hx(0x2A7E8A) } else if (m - 5.6).abs() < 0.8 || (d - 8.4).abs() < 0.7 { hx(0xF0E6CC) } else if d > 12.2 { hx(0xB04A30) } else { hx(0x24507A) }; c.scale(0.93 + 0.12 * p.h(x / 2, y / 2, 1)).a(255) });
    "inlay" => |p| p.each(|p, x, y| { let (u, v) = (x % 8, y % 8); let up = u + v < 8; let k = (x / 8 + y / 8) % 2 == 0; let c = match (up, k) { (true, true) => hx(0xEADFC2), (false, true) => hx(0x3A241A), (true, false) => hx(0x8A5230), _ => hx(0xEADFC2) }; (if u == 0 || v == 0 { hx(0x54321E) } else { c }).scale(0.94 + 0.1 * p.h(x / 2, y / 2, 1)).a(255) });
    "lacquer_gold" => |p| { p.plaster(hx(0x231A1C), 0.5); p.over(|p, x, y, c| { let b = ((x as f32 * 0.33).sin() * 4.0 + 16.0 - y as f32).abs() < 0.9 && x > 3; let (e, id, ox, oy) = p.cell(x, y, 5, 0.0); if b { hx(0xB8893A) } else if id > 0.62 && ox.hypot(oy) < 0.22 && e > 0.05 { hx(0xE0B450) } else { c } }) };
    "tin" => |p| p.paint(|p, x, y| hx(0xB4BCC2).scale([1.06, 0.98, 0.80, 0.94][(y % 4) as usize] * (0.94 + 0.10 * p.n(x, y, 5, 1)))) ;
    "label" => |p| p.each(|p, x, y| { let k = if y % 16 < 3 || y % 16 > 12 { 0.72 } else if (4..12).contains(&(x % 16)) && (5..10).contains(&(y % 16)) && p.h(x / 2, y / 2, 1) > 0.35 { 0.42 } else { 1.0 }; hx(0xFFFFFF).scale(k).a(255) });
    "cork" => |p| p.soil(hx(0xB88A56), 0.8, 0.16);
    "steam" => |p| p.each(|p, x, y| hx(0xFFFFFF).scale(0.94 + 0.06 * p.h(x / 2, y / 2, 1)).a((70.0 + 70.0 * p.n(x, y, 4, 1)) as u8));
    "holo" => |p| p.each(|p, x, y| { let on = x % 8 == 0 || y % 8 == 0; (if on { hx(0x9AFFF4) } else { hx(0x2AB8D0) }).a(if on { 190 } else { 40 + (40.0 * p.h(0, y, 1)) as u8 }) });
    "ledger_page" => |p| { p.plaster(hx(0xE9DFC4), 0.5); p.over(|p, x, y, c| if x == 5 || x == 22 { hx(0xB05A4A) } else if y % 4 == 3 { hx(0x9AA8B8) } else if y % 4 == 2 && ((6..7 + (p.h(y / 4, 1, 1) * 13.0) as i32).contains(&x) || (24..29).contains(&x) && p.h(x, y, 2) > 0.3) { hx(0x3A3236) } else { c }) };
    "stave" => |p| { p.plaster(hx(0xEFE6CE), 0.5); p.over(|p, x, y, c| { let l = y % 11; if !(2..30).contains(&x) { c } else if x % 3 == 0 && p.h(x, y / 11, 1) > 0.4 && l == 1 + (p.h(x, y / 11, 2) * 7.0) as i32 { hx(0x1E1A1C) } else if l % 2 == 1 && l < 9 { hx(0x8A7E70) } else { c } }) };
    "sampler" => |p| { p.plaster(hx(0xE6DABA), 0.7); p.over(|p, x, y, c| { let e = x.min(31 - x).min(y).min(31 - y); let red = hx(0xA83A34); if e == 1 && (x + y) % 2 == 0 || e == 2 && (x / 2 + y / 2) % 2 == 0 { return red } if (5..9).contains(&y) && (4..28).contains(&x) && x % 3 != 0 && p.h(x, y, 1) > 0.45 { return hx(0x3E5A86) } let (u, v) = (x - 16, y - 21); if (-5..5).contains(&u) && (-1..5).contains(&v) { return if (-1..1).contains(&u) && v > 1 { hx(0x5A3A24) } else { red } } if v < -1 && v > -6 && u.abs() < 6 + v { return hx(0x4E6A44) } if u.abs() > 7 && u.abs() < 11 && v > -4 && v < 4 && (u + v) % 2 == 0 { return hx(0x4E7A44) } if y == 27 && x % 2 == 0 && e > 3 { return hx(0x4E7A44) } c }) };
    "tapestry" => |p| { p.each(|p, x, y| { let e = x.min(31 - x).min(y).min(31 - y); if e < 3 { return hx(if e == 1 { 0xC8A04A } else { 0x6A2A2E }).a(255) } let base = hx(0x24443E).scale(0.9 + 0.2 * p.h(x / 2, y / 2, 1)); let (u, v) = (x as f32 - 15.5, y as f32 - 17.0); let body = (u / 6.0).powi(2) + (v / 2.8).powi(2) < 1.0; let neck = (-7.6..-4.6).contains(&u) && (-6.0..0.0).contains(&v); let head = (-10.4..-6.0).contains(&u) && (-7.6..-5.0).contains(&v); let leg = v > 0.0 && v < 7.0 && [-5.0, -3.0, 3.0, 5.0].iter().any(|l| (u - l).abs() < 0.6); let horn = u < -8.0 && v < -7.4 && (u + 10.0 - (v + 7.6) * -0.3).abs() < 0.9; (if horn { hx(0xE8C860) } else if body || neck || head || leg { hx(0xEDE2CC) } else { let (_, id, ox, oy) = p.cell(x, y, 7, 0.0); if id > 0.55 && ox.hypot(oy) < 0.26 { hx([0xC84A3E, 0xE0B450, 0xD88AA0, 0xE8E0D0][(id * 91.0) as usize % 4]) } else { base } }).a(255) }) };
    "hanging" => |p| { p.each(|p, x, y| { let (u, v) = ((x as f32 - 15.5).abs(), y as f32); let c = hx(0x8A3E20).scale(0.94 + 0.1 * p.h(x / 2, y / 2, 1)); let head = (u / 7.2).powi(2) + ((v - 13.0) / 5.2).powi(2) < 1.0; let ear = u > 3.0 && u < 7.5 && v > 3.0 && v < 10.0 && (u - 3.0) * 1.2 < v - 2.0; let jaw = v > 16.0 && v < 27.0 && u < 5.6 - (v - 16.0) * 0.42; let eye = (u - 3.4).abs() < 1.3 && (v - 12.0).abs() < 1.2; let mouth = (18.0..19.4).contains(&v) && u < 3.2 && (x % 2 == 0); (if eye || mouth { c.scale(0.7) } else if head || ear || jaw { hx(0xE0A22C).scale(0.94 + 0.1 * p.h(x / 2, y / 2, 2)) } else { c }).a(255) }) };
    "scroll_ink" => |p| { p.plaster(hx(0xE8DEC6), 0.5); p.over(|p, x, y, c| { let (u, v) = (x as f32, y as f32); let ridge = |a: f32, b: f32, h: f32| b - h * (1.0 - ((u - a) / 9.0).powi(2)).max(0.0); let far = v > ridge(9.0, 17.0, 9.0) && v < 18.0; let near = v > ridge(23.0, 23.0, 8.0) && v < 24.0; if (u - 23.0).hypot(v - 6.0) < 3.0 { hx(0xC8483A) } else if near { hx(0x34363C).mix(c, ((v - 15.0) / 9.0).clamp(0.0, 0.85)) } else if far { hx(0x6E7680).mix(c, ((v - 8.0) / 10.0).clamp(0.0, 0.9)) } else if (4..7).contains(&x) && (25..29).contains(&y) { hx(0xB83028) } else if y > 25 && p.h(x / 3, y, 3) > 0.72 && x > 9 { hx(0x9AA0A4) } else { c } }) };
    "scroll_word" => |p| { p.plaster(hx(0xEAE0C8), 0.5); p.over(|_, x, y, c| { let ink = [(10, 4, 13, 2), (15, 3, 3, 12), (7, 10, 18, 2), (8, 17, 3, 7), (12, 16, 10, 2), (21, 17, 3, 8), (9, 24, 14, 2), (15, 18, 2, 8)].iter().any(|(a, b, w, h)| (*a..a + w).contains(&x) && (*b..b + h).contains(&y)); if ink { hx(0x1C1A1E) } else if (24..28).contains(&x) && (26..30).contains(&y) { hx(0xB83028) } else { c } }) };
    "saint" => |p| p.each(|p, x, y| { let (u, v) = (x as f32 - 15.5, y as f32 - 12.0); let e = x.min(31 - x).min(y).min(31 - y); let g = hx(0xD8A838).scale(0.92 + 0.14 * p.h(x / 2, y / 2, 1)); let r = u.hypot(v); (if e < 2 { hx(0x6E4420) } else if (u / 3.2).powi(2) + ((v + 0.4) / 4.0).powi(2) < 1.0 { if (v + 0.4).abs() < 0.8 && (u.abs() - 1.5).abs() < 0.7 { hx(0x2A1A14) } else if (1.6..2.4).contains(&v) && u.abs() < 1.0 { hx(0x7A3428) } else { hx(0xC89A74) } } else if r < 5.2 && v < 3.0 { hx(0x4A2C1C) } else if (r - 7.6).abs() < 0.8 { hx(0x8A2A24) } else if r < 7.4 { hx(0xF2CC5A) } else if v > 3.4 && u.abs() < 4.0 + v * 0.55 { if (u - v * 0.3).abs() < 1.2 { hx(0xE0B450) } else { hx(0x7A2430) } } else { g }).a(255) });
    "seachart" => |p| { p.plaster(hx(0xE0CFA0), 0.7); p.over(|p, x, y, c| { let v = p.n(x, y, 4, 2) * 0.7 + p.n(x, y, 9, 3) * 0.3; let (u, w) = (x as f32 - 23.0, y as f32 - 23.0); let r = u.hypot(w); if r < 5.4 && (u.abs() < 0.7 || w.abs() < 0.7 || (u.abs() - w.abs()).abs() < 0.6 && r < 3.6) { hx(0x8E2A26) } else if (r - 5.4).abs() < 0.5 { hx(0x5A4632) } else if (v - 0.60).abs() < 0.022 { hx(0x4A3626) } else if v > 0.60 { hx(0xC4A868) } else if (x * 2 + y) % 21 == 0 || (x - 2 * y).rem_euclid(23) == 0 { c.scale(0.84) } else { c } }) };
    "goban" => |p| { p.planks(hx(0xD8A85C), 1, 0.3); p.over(|_, x, y, c| if !(1..31).contains(&x) || !(1..31).contains(&y) { c } else if (x - 1) % 3 == 0 || (y - 1) % 3 == 0 { hx(0x4A3018) } else { c }) };
    "reel" => |p| p.each(|p, x, y| { let r = (x as f32 - 15.5).hypot(y as f32 - 15.5); (if r > 15.6 { return [0; 4] } else if r < 1.4 { hx(0xE8E4DA) } else if r < 5.0 { hx(0xC23A2E) } else { hx(0x1E1E22).scale(if (r * 1.4) as i32 % 2 == 0 { 1.3 } else { 0.9 } + if ((y as f32 - 15.5).atan2(x as f32 - 15.5) * 2.0).cos() > 0.93 { 0.7 } else { 0.0 } + 0.1 * p.h(x, y, 1)) }).a(255) });
    "oled" => |p| p.each(|p, x, y| { let e = x.min(31 - x).min(y).min(31 - y); if e < 1 { return hx(0x14151A).a(255) } let bar = y < 5; let g = (p.h(x / 7, y / 6, 1) * 5.0) as i32; let c = if bar { hx(0x2A3A5A) } else if x > 21 && y % 4 != 0 { if ((x - 21) as f32) < p.h(y / 4, 3, 2) * 11.0 { hx(0xFF5A9A) } else { hx(0x1A1E2C) } } else if (y - 18 - ((x as f32 * 0.6).sin() * 5.0 * p.h(x / 5, 0, 4)) as i32).abs() < 1 { hx(0x5AF0D8) } else if g == 0 && x % 7 > 1 && y % 6 > 2 { hx(0x3A6AC8) } else { hx(0x10141E) }; c.a(GLOW) });
    "poster_neon" => |p| p.each(|p, x, y| { let (u, v) = (x as f32 - 15.5, y as f32 - 14.0); let band = hx(0x2A1040).mix(hx(0xE03A7A), (y as f32 / 31.0).powi(2)); let face = (u / 6.0).powi(2) + (v / 7.6).powi(2) < 1.0; let visor = (v + 1.6).abs() < 1.8 && u.abs() < 6.8; (if visor { hx(0x3AF0E8) } else if face { hx(0xD8C0C8) } else if (u / 8.0).powi(2) + ((v + 1.5) / 8.6).powi(2) < 1.0 && v < 4.0 { hx(0x14101C) } else if y > 24 && y < 30 && (3..29).contains(&x) && p.h(x / 2, y / 2, 3) > 0.4 { hx(0xF8E84A) } else { band }).a(if visor { GLOW } else { 255 }) });
    "playbill" => |p| { p.plaster(hx(0xDCCBA0), 0.9); p.over(|p, x, y, c| { let l = [(3, 3, 26), (7, 2, 18), (11, 5, 24), (18, 2, 20), (21, 1, 24), (24, 2, 14), (28, 1, 22)].iter().find(|(a, h, _)| (*a..a + h).contains(&y)); match l { Some((a, _, w)) if (16 - w / 2..16 + w / 2).contains(&x) && p.h(x / if *a == 11 { 3 } else { 2 }, *a, 1) > 0.22 => hx(if *a == 11 { 0x9A2A22 } else { 0x2E2420 }), _ => c } }) };
    "kilim" => |p| p.each(|p, x, y| { let b = y % 16; let u = (x % 8 - 4).abs(); let c = match b { 0 | 15 => hx(0xE4D4AC), 1 | 2 => if x % 4 < 2 { hx(0x2A3E62) } else { hx(0xC8983E) }, 3 | 12 => hx(0x7E2A26), 13 | 14 => if x % 4 < 2 { hx(0xC8983E) } else { hx(0x2A3E62) }, _ => if u + (b - 8).abs() < 4 { hx(0xE4D4AC) } else if u + (b - 8).abs() < 6 { hx(0x2A5E62) } else { hx(0xA83A2C) } }; c.scale(0.90 + 0.14 * p.h(x, y, 1)).a(255) });
    "medallion" => |p| p.each(|p, x, y| { let (u, v) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs()); let e = x.min(31 - x).min(y).min(31 - y); let (d, r) = (u + v, u.hypot(v)); let c = if e == 0 { hx(0xE0C88C) } else if e < 5 { if e == 1 || e == 4 { hx(0x1E2C4C) } else if (x + y) % 4 < 2 { hx(0xC89A48) } else { hx(0x8E2A2A) } } else if r < 2.6 { hx(0xE8D49A) } else if d < 6.0 { hx(0x1E3A5A) } else if d < 8.0 { hx(0xD8B060) } else if r < 9.6 && ((v.atan2(u) * 6.0).cos() > 0.0) { hx(0x24507A) } else if d > 17.6 { hx(0x24406A) } else { hx(0x9A2C2C) }; c.scale(0.90 + 0.14 * p.h(x, y, 1)).a(255) });
    "barrel" => |p| { p.planks(hx(0x8E6438), 4, 0.6); let s = p.c.clone(); p.each(|_, x, y| { let q = s.get(y, x); if y % 16 < 3 { hx(if y % 16 == 0 { 0x8A9098 } else { 0x545A62 }).a(255) } else { q } }) };
    "crate" => |p| { p.planks(hx(0xA88452), 4, 0.8); p.over(|_, x, y, c| { let e = x.min(31 - x).min(y).min(31 - y); if e < 4 { hx(if e == 0 { 0x5E4428 } else { 0x86643A }) } else if (x - y).abs() < 3 { hx(0x86643A) } else { c } }) };
    // ---- plants (crossed billboards)
    "short_grass" => |p| p.blades(13, 9.0, 19.0, hx(0xB8B8B8), true, 5.0);
    "tall_grass" => |p| p.blades(14, 20.0, 31.0, hx(0xB8B8B8), true, 7.0);
    "dry_grass" => |p| p.blades(12, 12.0, 25.0, hx(0xC8A24A), false, 6.0);
    "fern" => |p| { p.blades(9, 8.0, 18.0, hx(0xB0B0B0), true, 11.0) };
    "reed" => |p| { p.blades(7, 24.0, 31.0, hx(0x8AA04E), false, 2.0); for x in [6, 15, 24] { for y in 2..9 { p.c.set(x, y, hx(0x6A4426)); p.c.set(x + 1, y, hx(0x7E5430)); } } };
    "dead_bush" => |p| { let mut r = Rng::new(p.s); for _ in 0..11 { let (mut x, mut y) = (15.0f32, 31.0f32); let d = r.range(-0.9, 0.9); for k in 0..r.int(9, 20) { p.c.set(x as i32, y as i32, hx(if k % 3 == 0 { 0x6A4A2C } else { 0x8A6438 })); x += d; y -= 1.0; } } };
    "lavender" => |p| { p.stem(9, 14, false); p.stem(17, 18, false); p.stem(25, 13, false); for (x, t) in [(9, 5), (17, 0), (25, 7)] { let r = Ramp::new(hx(0x8A78D0), 0.06, 0.3); for y in 0..15 { let w = if y < 3 { 1 } else if y < 11 { 3 } else { 2 }; for dx in -w..=w { if hash01(p.s, &[x as i64, y as i64, dx as i64]) > 0.18 { p.c.set(x + dx, t + y, r.at(3 - dx.signum() + (y % 3 == 0) as i32)); } } } } };
    "poppy" => |p| { p.stem(15, 16, true); p.bloom(15, 12, hx(0xD0342C), hx(0x241418), 4) };
    "daisy" => |p| { p.stem(10, 11, false); p.stem(21, 15, true); p.bloom(10, 18, hx(0xF4F2EC), hx(0xE8B42E), 3); p.bloom(21, 14, hx(0xF4F2EC), hx(0xE8B42E), 3) };
    "cornflower" => |p| { p.stem(9, 12, false); p.stem(20, 17, true); p.bloom(9, 17, hx(0x3E62D8), hx(0x1E2E80), 3); p.bloom(20, 12, hx(0x4A70E4), hx(0x1E2E80), 3) };
    "tulip" => |p| { p.stem(15, 15, true); let r = Ramp::new(hx(0xE8527A), 0.07, 0.3); for y in 6..17 { let w = if y < 8 { 2 } else if y < 14 { 4 } else { 2 }; for dx in -w..=w { if y > 8 || (dx + 8) % 3 != 1 { p.c.set(15 + dx, y, r.at(4 - dx.abs() / 2 - (y > 13) as i32)); } } } };
    "sunflower" => |p| { p.stem(15, 20, true); p.bloom(15, 8, hx(0xF2C22A), hx(0x5A3418), 7); p.c.disc(16.0, 8.5, 3.4, hx(0x5A3418)); };
    "goldenrod" => |p| { p.stem(10, 14, false); p.stem(20, 17, true); for (x, y) in [(10, 12), (8, 15), (13, 14), (20, 9), (18, 12), (23, 11), (21, 14)] { p.bloom(x, y, hx(0xF0C030), hx(0xC88A1E), 2); } };
    "mushroom_red" => |p| { for y in 20..32 { for x in 13..19 { p.c.set(x, y, hx(if x < 15 { 0xF0E6D4 } else { 0xC8BBA4 })); } } for y in 10..21 { let w = ((y - 8) as f32 * 1.1).min(10.0) as i32; for dx in -w..=w { p.c.set(16 + dx, y, if (dx * 3 + y * 5) % 11 < 2 { hx(0xF6EEE0) } else { hx(0xB82A24).scale(1.1 - 0.03 * (dx + w) as f32) }); } } };
    "mushroom_glow" => |p| { for (cx, top) in [(10, 14), (21, 8)] { for y in top + 6..32 { for x in cx - 1..cx + 2 { p.c.set(x, y, hx(0x9AA8B8)); } } for y in top..top + 7 { let w = (y - top + 2).min(6); for dx in -w..=w { p.c.put(cx + dx, y, hx(if dx < 0 { 0x7AF0E0 } else { 0x3EC0C8 }).a(GLOW)); } } } };
    "berry_bush" => |p| { let b = hx(0x4E7A34); for y in 8..32 { let w = 13 - ((y - 20i32).abs() / 2); for x in 16 - w..16 + w { if hash01(p.s, &[x as i64 / 2, y as i64 / 2]) > 0.16 { p.c.set(x, y, Ramp::hard(b).at(1 + (hash01(p.s, &[x as i64 / 2, y as i64 / 2, 1]) * 4.5) as i32)); } } } for i in 0..9 { let (x, y) = ((5.0 + 22.0 * hash01(p.s, &[i, 5])) as i32, (11.0 + 17.0 * hash01(p.s, &[i, 6])) as i32); p.c.rect(x, y, 2, 2, hx(0xC02A3A)); } };
    "vine" => |p| p.each(|p, x, y| { let (e, id, ..) = p.cell(x, y, 7, 0.4); if id > 0.42 && e > 0.08 { Ramp::hard(hx(0xA8A8A8)).at((1.0 + id * 4.5) as i32).a(TINT) } else { [0; 4] } });
    "lily" => |p| p.each(|p, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = dx.hypot(dy); if d < 13.5 && !(dx > 0.0 && dy.abs() < dx * 0.35) { hx(0x4E8A3E).scale(0.85 + 0.3 * p.n(x, y, 5, 1) - if (dx.atan2(dy) * 4.0).sin().abs() < 0.12 { 0.15 } else { 0.0 }).a(255) } else { [0; 4] } });
    "sapling" => |p| { for k in 0..14 { p.c.set(15, 31 - k, hx(0x6A4A2C)); p.c.set(16, 31 - k, hx(0x7E5A36)); } for i in 0..26 { let (x, y) = ((7.0 + 17.0 * hash01(p.s, &[i, 5])) as i32, (5.0 + 15.0 * hash01(p.s, &[i, 6])) as i32); p.c.rect(x, y, 3, 2, hx(if i % 3 == 0 { 0x7EA84A } else { 0x5C8A38 })); } };
    "wheat_0" => |p| p.blades(9, 4.0, 8.0, hx(0x7EA444), false, 1.0);
    "wheat_1" => |p| p.blades(11, 11.0, 18.0, hx(0x9AAE46), false, 2.0);
    "wheat_2" => |p| { p.blades(12, 20.0, 27.0, hx(0xD0AA48), false, 2.0); for i in 0..9 { let x = 2 + i * 3; let t = 2 + (hash01(p.s, &[i as i64, 9]) * 6.0) as i32; for y in t..t + 8 { p.c.set(x, y, hx(0xE8C860)); p.c.set(x + 1, y, hx(0xB88E34)); } } };
    "leafcrop_0" => |p| p.blades(5, 4.0, 8.0, hx(0x6E9A3C), false, 4.0);
    "leafcrop_1" => |p| p.blades(9, 9.0, 16.0, hx(0x5E8E36), false, 8.0);
    "leafcrop_2" => |p| { p.blades(11, 12.0, 20.0, hx(0x4E8232), false, 10.0); for x in [7, 15, 23] { p.c.rect(x, 26, 3, 5, hx(0xE0822E)); } };
    "corn_2" => |p| { p.blades(7, 26.0, 31.0, hx(0x6E9A3C), false, 6.0); for x in [9, 20] { p.c.rect(x, 12, 4, 9, hx(0xEBC43E)); p.c.rect(x + 3, 12, 1, 9, hx(0xB88E2A)); } };
    "vinecrop_2" => |p| { p.blades(10, 16.0, 28.0, hx(0x5A8A36), false, 6.0); for (x, y) in [(6, 14), (14, 20), (22, 12), (18, 25), (9, 24)] { p.c.rect(x, y, 4, 4, hx(0xD8382E)); p.c.set(x, y, hx(0xF08A78)); } };
    // ---- leaves
    "leaves_oak" => |p| p.bough(None, 7, 0.24, 0, None);
    "leaves_birch" => |p| p.bough(None, 8, 0.30, 0, None);
    "leaves_spruce" => |p| p.bough(Some(hx(0x477A60)), 8, 0.20, 1, Some((hx(0x74A884), 0.20)));
    "leaves_cherry" => |p| p.bough(Some(hx(0xEDA2C2)), 7, 0.20, 0, Some((hx(0xFCE6EF), 0.40)));
    "leaves_maple" => |p| p.bough(Some(hx(0xD26A26)), 7, 0.22, 0, Some((hx(0xEBB03A), 0.28)));
    "leaves_palm" => |p| p.bough(None, 6, 0.36, 2, None);
    "hedge" => |p| p.leaves(0.0, None, None);
    "flower_box" => |p| p.leaves(0.05, Some(hx(0x5E8E3A)), Some(hx(0xE8485A)));
    // ---- the Husbandry
    "bio_rib" => |p| p.ribs(hx(0x6E6A66), hx(0x2A1A1E), 8, false);
    "bio_conduit" => |p| p.ribs(hx(0x4C4E54), hx(0x14141A), 6, true);
    "bio_spine" => |p| p.spine(hx(0xC9B892), hx(0x4E2A2E));
    "bio_plate" => |p| { p.ribs(hx(0x3C3E45), hx(0x101014), 16, false); p.run(5, Way { n: 3, long: 20, wide: 0.6, bend: 0.35, fork: 0.10, lean: None }, |_, _, _, c, d| if d > 0.3 { hx(0x7E2E3A) } else { c.mix(hx(0x4A1E26), 0.5) }) };
    "bio_sinew" => |p| { let r = Ramp::new(hx(0x8E4A46), 0.055, 0.35); p.paint(|p, x, y| { let w = ((y as f32 * 0.196).sin() * 1.5) as i32; let k = wrap(x + w) / 3; r.at((3.0 + (p.h(k, 0, 1) - 0.5) * 4.6 + if wrap(x + w) % 3 == 0 { -1.4 } else { 0.6 }) as i32) }) };
    "bio_flesh" => |p| p.quick(hx(0xA85A58), 1.0);
    "bio_vein" => |p| p.quick(hx(0x82363F), 2.4);
    "bio_bone" => |p| { p.plaster(hx(0xCDBE9C), 1.6); p.over(|p, x, y, c| if p.h(x / 2, y / 2, 5) < 0.06 { hx(0x6E5C48) } else { c }) };
    "bio_choir" => |p| p.choir(hx(0x8E5450));
    "bio_eye" => |p| { p.flesh(hx(0x7E3440), 1.2); let s = p.c.clone(); p.each(|_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = dx.hypot(dy * 1.25); if d < 3.4 { hx(0x0E0608).a(255) } else if d < 7.4 { hx(0xE8B03A).mix(hx(0xC0401E), (d - 3.4) / 4.0).a(GLOW) } else if d < 11.0 { hx(0xE6D6C2).a(255) } else { s.get(x, y) } }) };
    "bio_sac" => |p| p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 4, 0.0); let d = ox.hypot(oy); if e < 0.12 { hx(0x5E2A26).a(255) } else { hx(0xFFB45A).mix(hx(0x9A3A20), (d * 1.5 + (id - 0.5) * 0.4).clamp(0.0, 1.0)).a(GLOW) } });
    "bio_grate" => |p| { p.grate(hx(0x4E4644), 8); };
    "bio_teeth" => |p| { p.flesh(hx(0x7A2E36), 0.6); p.over(|p, x, y, c| { let l = x % 6; let h = 9 + (p.h(x / 6, 0, 1) * 6.0) as i32; if l < 5 && (y < h || y > 31 - h) { let t = if y < h { y } else { 31 - y }; if t > h - 3 && (l == 0 || l == 4) { c } else { hx(0xE6D8B6).scale(1.0 - 0.12 * l as f32 * 0.6) } } else { c } }) };
    "bio_membrane" => |p| {
        p.each(|p, x, y| hx(0xD88A72).mix(hx(0xA8483E), p.n(x, y, 5, 1)).a(150));
        let v = p.veins(5, Way { n: 3, long: 26, wide: 0.8, bend: 0.38, fork: 0.13, lean: None });
        for (q, d) in p.c.px.iter_mut().zip(&v) { if *d > 0.25 { *q = hx(if *d > 0.6 { 0x7A2030 } else { 0x9A3A40 }).a(235) } }
    };
    "bio_tag" => |p| { p.plaster(hx(0xD8D2BE), 0.6); p.over(|p, x, y, c| if (4..28).contains(&x) && (8..20).contains(&y) && p.h(x, 0, 1) < 0.5 { hx(0x1C1C20) } else if (22..25).contains(&y) && (6..26).contains(&x) && x % 3 != 0 { hx(0x8E1E24) } else { c }) };
    "hide" => |p| {
        // more than one of them, sewn together
        p.paint(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 3, 0.5); let c = hx([0xDCB49C, 0xC8957A, 0xE6C6B2, 0xB07E66, 0xD2A48E][(id * 5.0) as usize % 5]); if e < 0.05 { c.scale(0.52) } else { c.scale(0.98 - (ox + oy) * 0.14 + (p.n(x, y, 7, 3) - 0.5) * 0.16 + (p.h(x / 2, y / 2, 4) - 0.5) * 0.05) } });
        p.over(|p, x, y, c| { let (e, _, ox, oy) = p.cell(x, y, 3, 0.5); if (0.05..0.15).contains(&e) && ((ox.atan2(oy) * 9.0).sin() > 0.35) { hx(0x33201C) } else { c } });
        p.run(9, Way { n: 2, long: 18, wide: 0.35, bend: 0.4, fork: 0.10, lean: None }, |_, _, _, c, d| if d > 0.2 { c.mix(hx(0x7A3A52), 0.35) } else { c });
    };
    "skull" => |p| { p.cobble(hx(0xCDBE9C), hx(0x3E322A), 3); p.over(|p, x, y, c| { let (_, _, ox, oy) = p.cell(x, y, 3, 0.55); if (oy + 0.02).abs() < 0.10 && (ox.abs() - 0.17).abs() < 0.085 { hx(0x1C1412) } else if (0.20..0.30).contains(&oy) && ox.abs() < 0.16 && x % 2 == 0 { hx(0x4A3A30) } else { c } }) };
    // ---- carts and bicycles
    "rubber" => |p| p.each(|p, x, y| { let k = (x + if y % 8 < 4 { y % 4 } else { 3 - y % 4 }) % 5; let v = ((if k == 0 { 0.62 } else { 0.90 + 0.08 * p.h(x, y, 1) }) * 255.0) as u8; [v, v, v, 255] });
}

fn ore(p: &mut P, a: Rgb, b: Rgb) {
    p.stone(hx(0x86868A), 1.0);
    let r = Ramp::hard(a);
    p.over(|p, x, y, c| {
        let (e, id, ox, oy) = p.cell(x, y, 6, 0.6);
        let d = ox.hypot(oy);
        if id > 0.52 && d < 0.40 && e > 0.05 {
            if d > 0.31 { hx(0x55555A) } else if id > 0.82 { b } else { r.at((4.0 - (ox + oy) * 6.0) as i32) }
        } else {
            c
        }
    });
}

fn frame(p: &mut P, k: i32) {
    p.plaster(hx(0xE6DCC4), 1.0);
    let r = Ramp::new(hx(0x5E4028), 0.045, 0.4);
    p.over(|p, x, y, c| {
        let e = x.min(31 - x).min(y).min(31 - y);
        let d1 = (x - y).abs();
        let d2 = (x + y - 31).abs();
        let on = e < 4 || (k == 1 && (d1 < 4 || d2 < 4)) || (k == 2 && d1 < 4);
        if on {
            r.at((3.0 + (p.n(x, y, 7, 3) - 0.5) * 2.4 + if e == 0 { 0.8 } else if e == 3 { -1.2 } else { 0.0 }) as i32)
        } else {
            c
        }
    });
}

fn books(p: &mut P) {
    let cs = [0x8E2A2E, 0x2E4A7A, 0x3E6A46, 0xC08A34, 0x5A3466, 0x3A3A44, 0xA85A34, 0x2E6E74];
    let s = p.s;
    p.paint(|_, x, y| {
        let shelf = y / 16;
        let ly = y % 16;
        if ly >= 14 {
            return hx(if ly == 14 { 0x8A6238 } else { 0x4E3420 });
        }
        // walk along the shelf laying books of random width
        let mut i = 0i64;
        let mut at = 0;
        loop {
            let w = 2 + (hash01(s, &[shelf as i64, i, 1]) * 3.4) as i32;
            if x < at + w {
                let h = 9 + (hash01(s, &[shelf as i64, i, 2]) * 5.0) as i32;
                if ly < 14 - h {
                    return hx(0x2A1C14);
                }
                let c = hx(cs[(hash01(s, &[shelf as i64, i, 3]) * 8.0) as usize % 8]);
                let lx = x - at;
                let band = ly == 14 - h + 2 || ly == 12;
                return if lx == w - 1 { c.scale(0.55) } else if band { hx(0xD8B45A) } else if lx == 0 { c.shift(0.07, 1.0, 0.0) } else { c };
            }
            at += w;
            i += 1;
        }
    });
}

fn art(p: &mut P, k: i32) {
    p.each(|p, x, y| {
        let e = x.min(31 - x).min(y).min(31 - y);
        if e < 3 {
            return hx([0x6E4A28, 0xC09A4A, 0x4A3220][e as usize]).a(255);
        }
        let (u, v) = ((x - 3) as f32 / 25.0, (y - 3) as f32 / 25.0);
        let c = match k {
            0 => {
                let hill = 0.52 + 0.14 * (u * 5.0).sin() * 0.7;
                if v > hill + 0.2 { hx(0x5E7E3E) } else if v > hill { hx(0x86A060) } else if (u - 0.74).hypot(v - 0.22) < 0.1 { hx(0xF4DA8A) } else { hx(0x9CC0D8).mix(hx(0xE8D2B4), v * 1.6) }
            }
            1 => {
                let d = ((u - 0.5) / 0.2).powi(2) + ((v - 0.42) / 0.26).powi(2);
                if d < 1.0 && v > 0.3 { if (v - 0.42).abs() < 0.03 && ((u - 0.5).abs() - 0.08).abs() < 0.03 { hx(0x2A1E1A) } else { hx(0xE6C6AE) } } else if d < 1.7 && v < 0.62 { hx(0x4A2E20) } else if v > 0.7 && (u - 0.5).abs() < 0.36 { hx(0x6E2430) } else { hx(0x4E5A4A) }
            }
            2 => hx([0xC8402E, 0xE8C04A, 0x2E5A94, 0xEDE6D6, 0x24242A][(p.h((u * 4.0) as i32, (v * 3.0) as i32, 1) * 5.0) as usize % 5]),
            _ => {
                if v > 0.6 { hx(0x2E5A7A).mix(hx(0x7AA6B8), ((u * 18.0 + v * 9.0).sin() * 0.5 + 0.5) * 0.5) } else if (u - 0.5).abs() < 0.03 && v > 0.2 { hx(0x4A3220) } else if v > 0.24 && v < 0.52 && u > 0.53 && u < 0.53 + (v - 0.2) { hx(0xF0E8D6) } else { hx(0xD8C6A8) }
            }
        };
        c.scale(0.95 + 0.08 * p.h(x / 2, y / 2, 3)).a(255)
    });
}

/// Every painting there is: the first ones here, then what is built with and what grows.
fn every() -> impl Iterator<Item = &'static (&'static str, Paint)> {
    LIST.iter().chain(build::LIST).chain(wild::LIST).chain(paper::LIST)
}

/// All textures in layer order. After the paintings come the lamps among them once more, as they look when they are out.
pub fn all() -> &'static Vec<Canvas> {
    static A: OnceLock<Vec<Canvas>> = OnceLock::new();
    A.get_or_init(|| {
        let mut v: Vec<Canvas> = every()
            .map(|(n, f)| {
                let mut p = P::new(n);
                f(&mut p);
                p.c
            })
            .collect();
        for l in lamps() {
            let mut c = v[*l as usize].clone();
            for p in c.px.iter_mut().filter(|p| p[3] == GLOW) {
                // grey glass, with a memory of its colour
                let q = Rgb(p[0], p[1], p[2]);
                let q = q.mix(Rgb::hex(0x8A8F96), 0.55).scale(0.16 + 0.30 * q.lum());
                *p = [q.0, q.1, q.2, 255];
            }
            v.push(c);
        }
        v
    })
}
/// Paintings that shine somewhere and belong to a lamp.
fn lamps() -> &'static Vec<u16> {
    static L: OnceLock<Vec<u16>> = OnceLock::new();
    L.get_or_init(|| {
        use super::block::{lamp, BLOCKS};
        // (the ironwork round the glass is the same either way)
        let glass = |n: &&str| !matches!(*n, "clad" | "cladding_black" | "steel_dark" | "oak_log" | "dark_planks" | "wax");
        let mut v: Vec<u16> = BLOCKS.iter().enumerate().filter(|b| lamp(b.0 as u16)).flat_map(|b| b.1.tex).filter(glass).map(id).collect();
        v.sort_unstable();
        v.dedup();
        v
    })
}
/// The picture of a lamp when it is out; of anything else, what it always looks like.
pub fn out(layer: u16) -> u16 {
    lamps().binary_search(&layer).map_or(layer, |k| (every().count() + k) as u16)
}

/// What a painted surface is like to touch: how deep its relief goes, how rough, how much metal.
/// Matched by name so that a new texture is something from the first day: rough and dull unless
/// it says otherwise.
fn feel(name: &str) -> (f32, f32, f32) {
    let is = |v: &[&str]| v.iter().any(|k| name.starts_with(k));
    if is(&["glass", "ice", "glacier", "water", "bio_membrane", "ichor"]) {
        (0.5, 0.10, 0.0)
    } else if is(&["gold", "gilt", "brass", "coin", "roof_gold", "pipes_brass", "frieze_gold", "capital_gold"]) {
        (1.3, 0.30, 1.0)
    } else if is(&["brushed", "steel", "iron", "copper", "dial", "burner", "bars", "grate", "chain", "ledger_brass", "fin_steel", "tread_plate", "wrought", "ac_unit"]) {
        (1.5, 0.44, 0.9)
    } else if is(&["verdigris", "roof_copper", "roof_patina", "corten", "greeble_rust", "riveted", "corrugated_rust", "rust_"]) {
        (1.9, 0.78, 0.35)
    } else if is(&["corrugated", "vent", "pipes", "hazard", "circuit", "screen", "cladding_black", "cladding_red", "greeble", "roller", "roof_zinc", "gauges", "cables", "led_", "glyph_", "ad_"]) {
        (1.7, 0.46, 0.55)
    } else if is(&["marble", "black_marble", "terrazzo", "tile_", "ceramic", "piano", "glaze", "solar", "obsidian", "salt_crust"]) && !name.ends_with("brick") {
        (0.8, 0.20, 0.0)
    } else if is(&["red_lacquer", "lacquer", "parquet", "herring_oak", "herring_dark", "bone_inlay", "coffer", "travertine", "cladding", "plastic", "wax", "wainscot", "panel_"]) {
        (1.2, 0.40, 0.0)
    } else if is(&["bio_", "meat", "hide", "skull", "ore_marrow"]) {
        (2.2, 0.34, 0.12)
    } else if is(&["crystal", "shroom_blue"]) {
        (2.4, 0.16, 0.2)
    } else if is(&["roof_", "leather", "terracotta", "door_"]) {
        (2.2, 0.62, 0.0)
    } else if is(&["cobble", "mossy_cobble", "deep_cobble", "field_stone", "gravel", "bark", "barnacles", "cinder", "moss_rock", "lichen_rock", "slate_rock", "cracked_earth", "rustic", "blind_arch", "quatrefoil"]) || name.ends_with("_log") {
        (2.6, 0.84, 0.0)
    } else if name.contains("brick") || is(&["paver", "plaza", "curb", "sandstone_glyph", "gothic_trim", "stone_trim", "column", "concrete_panel", "dressed", "dentil", "frieze", "capital", "medallion_dark", "stone_face", "baluster", "herring_", "namako", "concrete_rib", "board_concrete"]) {
        (2.2, 0.76, 0.0)
    } else if name.ends_with("_planks") || is(&["beam", "crate", "barrel", "frame", "sign", "books", "siding", "batten", "shutter", "tarred", "hull", "driftwood", "mashrab", "mine_timber", "fin_wood"]) {
        (1.8, 0.70, 0.0)
    } else if is(&["snow"]) {
        (0.7, 0.88, 0.0)
    } else if is(&["cloth", "wool", "fur", "fleece", "carpet", "gingham", "awning", "plume", "thatch", "roof_moss", "roof_sedum", "hay", "tatami", "reed_mat", "rug", "damask", "medallion", "kilim", "paper", "rope", "sailcloth", "leaves", "hedge", "moss", "green_wall", "litter", "needles"]) {
        (1.4, 0.97, 0.0)
    } else {
        (1.8, 0.92, 0.0)
    }
}

/// Pictures without joints or grain running through them: neighbouring blocks may show different
/// parts of one, and then nothing repeats across a hillside or a long wall.
pub fn shuffles(layer: u16) -> bool {
    static M: OnceLock<Vec<bool>> = OnceLock::new();
    M.get_or_init(|| {
        let set = [
            "grass_top", "grass_side", "dirt", "coarse_dirt", "mud", "sand", "red_sand", "clay", "moss", "snow", "stone", "deepstone", "granite", "basalt", "limestone",
            "chalk", "marble", "black_marble", "slate_rock", "moss_rock", "lichen_rock", "obsidian", "cinder", "cinder_red", "magma", "ash", "salt_crust", "cracked_earth", "peat", "podzol", "litter",
            "needles", "glacier", "frost_soil", "glow_moss", "mycelium", "green_wall", "concrete", "concrete_dark", "concrete_white", "asphalt", "terrazzo", "carpet_office", "hedge", "bio_flesh", "bio_vein", "bio_bone",
        ];
        names().map(|n| set.contains(&n) || n.starts_with("plaster_") || n.starts_with("leaves_") || n.starts_with("ore_")).collect()
    })
    .get(layer as usize)
    .is_some_and(|v| *v)
}

/// What the shader wants to know of a picture beside its texels: something in it shines, feet leave
/// their mark in it, it is snow itself, it burns, it is molten, it lies on a roof.
pub const SPARK: u8 = 1;
pub const TREAD: u8 = 2;
pub const SNOWY: u8 = 4;
pub const FLAME: u8 = 8;
pub const MOLTEN: u8 = 16;
pub const ROOFING: u8 = 32;
pub fn marks(layer: u16) -> u8 {
    static M: OnceLock<Vec<u8>> = OnceLock::new();
    M.get_or_init(|| {
        names()
            .zip(all())
            .map(|(n, c)| {
                let mut v = 0;
                if c.px.iter().any(|p| p[3] == GLOW) { v |= SPARK }
                if ["sand", "red_sand", "snow", "mud", "ash", "peat", "clay", "farmland", "frost_soil"].contains(&n) { v |= TREAD }
                if n == "snow" { v |= SNOWY }
                if n == "fire" { v |= FLAME }
                if ["lava", "magma", "ember"].contains(&n) { v |= MOLTEN }
                if n.starts_with("roof_") || n == "thatch" { v |= ROOFING }
                v
            })
            // (a lamp that is out neither shines nor burns)
            .chain(lamps().iter().map(|_| 0))
            .collect()
    })
    // (a lamp that is out has a layer of its own behind all the others, and nothing in it shines)
    .get(layer as usize)
    .copied()
    .unwrap_or(0)
}

/// The relief of every texture, layer for layer: which way each texel leans (right and down, 128
/// is level), how rough it is, how much of a metal. Read out of the painting itself: what is
/// painted lighter stands higher, which is how masonry, planks and tiles are painted here.
pub fn relief() -> Vec<Canvas> {
    let dim = lamps().iter().map(|l| every().nth(*l as usize).expect("a painting").0);
    every()
        .map(|n| n.0)
        .chain(dim)
        .zip(all())
        .map(|(name, c)| {
            let (deep, rough, metal) = feel(name);
            let lum = |x: i32, y: i32| {
                let p = c.get(wrap(x), wrap(y));
                if p[3] == 0 { return 0.0 }
                Rgb(p[0], p[1], p[2]).lum()
            };
            let mean = (0..N * N).map(|i| lum(i % N, i / N)).sum::<f32>() / (N * N) as f32;
            // half from the next texel, half from the one after: edges stay sharp, slopes read
            let tilt = |x: i32, y: i32| {
                let k = if c.get(x, y)[3] == GLOW { 0.0 } else { deep * 2.6 };
                let sx = (lum(x + 1, y) - lum(x - 1, y)) * 0.62 + (lum(x + 2, y) - lum(x - 2, y)) * 0.19;
                let sy = (lum(x, y + 1) - lum(x, y - 1)) * 0.62 + (lum(x, y + 2) - lum(x, y - 2)) * 0.19;
                ((-sx * k).clamp(-0.85, 0.85), (-sy * k).clamp(-0.85, 0.85))
            };
            // facets that all lean one way would tip a whole wall: the picture lies level on average
            let all = (0..N * N).map(|i| tilt(i % N, i / N)).fold((0.0, 0.0), |a, t| (a.0 + t.0, a.1 + t.1));
            let (mx, my) = (all.0 / (N * N) as f32, all.1 / (N * N) as f32);
            let mut out = Canvas::new(N, N);
            for y in 0..N {
                for x in 0..N {
                    let (sx, sy) = tilt(x, y);
                    let e = |v: f32| (128.0 + v.clamp(-0.92, 0.92) * 127.0) as u8;
                    // joints and hollows are where the dust lies
                    let low = (mean - lum(x, y)).max(0.0) * 1.8;
                    let r = (rough + low * (1.0 - rough)).clamp(0.03, 1.0);
                    let m = metal * (1.0 - (low * 0.8).min(0.7));
                    out.put(x, y, [e(sx - mx), e(sy - my), (r * 255.0) as u8, (m * 255.0) as u8]);
                }
            }
            out
        })
        .collect()
}

pub fn names() -> impl Iterator<Item = &'static str> {
    every().map(|x| x.0)
}

/// Layer index of a texture. Unknown names are a programming error.
pub fn id(name: &str) -> u16 {
    static M: OnceLock<FxHashMap<&'static str, u16>> = OnceLock::new();
    let m = M.get_or_init(|| every().enumerate().map(|(i, x)| (x.0, i as u16)).collect());
    *m.get(name).unwrap_or_else(|| panic!("no texture called {name:?}"))
}

/// Average opaque colour, for maps and distant terrain.
pub fn mean(layer: u16) -> Rgb {
    static M: OnceLock<Vec<Rgb>> = OnceLock::new();
    M.get_or_init(|| {
        all()
            .iter()
            .map(|c| {
                let (mut s, mut n) = ([0u32; 3], 0u32);
                for p in c.px.iter().filter(|p| p[3] > 40) {
                    for i in 0..3 {
                        s[i] += p[i] as u32;
                    }
                    n += 1;
                }
                let n = n.max(1);
                Rgb((s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8)
            })
            .collect()
    })[layer as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Whatever may be asked about a layer has an answer for every layer there is, those of the lamps that are out as well.
    #[test]
    fn every_layer_is_known() {
        assert!(all().len() > names().count(), "no lamp can go out");
        assert_eq!(all().len(), relief().len());
        for l in 0..all().len() as u16 {
            let _ = (shuffles(l), marks(l));
        }
    }

    #[test]
    fn painted_and_tiling() {
        let a = all();
        assert!(a.len() > 220, "{}", a.len());
        let mut seen = std::collections::HashSet::new();
        for (n, c) in names().zip(a) {
            assert!(seen.insert(n), "duplicate {n}");
            assert!(c.px.iter().any(|p| p[3] > 0), "{n} is empty");
        }
        // whatever has a picture has its marks, those of lamps that are out as well
        for l in 0..a.len() as u16 {
            assert!(marks(l) & SPARK == 0 || a[l as usize].px.iter().any(|p| p[3] == GLOW));
        }
        assert!(lamps().iter().all(|l| marks(*l) & SPARK != 0 && marks(out(*l)) == 0));
        // a relief for each, level on the whole
        let r = relief();
        assert_eq!(r.len(), a.len());
        for (n, c) in names().zip(&r) {
            let lean = c.px.iter().map(|p| p[0] as f32 - 128.0).sum::<f32>() / c.px.len() as f32;
            assert!(lean.abs() < 9.0, "{n} leans by {lean}");
        }
        // whatever can be asked of a picture can be asked of all of them, with a name or without
        for k in 0..a.len() as u16 {
            let _ = (marks(k), shuffles(k), mean(k), out(k));
        }
    }
}
