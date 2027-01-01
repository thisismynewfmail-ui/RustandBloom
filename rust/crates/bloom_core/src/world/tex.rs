//! Block and prop textures, painted procedurally at 32 texels per block.
//!
//! Alpha carries meaning: 0 hole, `TINT` takes the biome or dye colour, `GLOW`
//! emits light, 255 plain. Everything is painted in a handful of flat tones that are well apart, texel
//! by texel, with hard edges: nothing is blurred into anything else (`tex/cut.rs` has the means for it).

use crate::color::{Canvas, Ramp, Rgb};
use crate::noise::tile_value;
use crate::rng::{hash01, hash_str, Rng};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

mod build;
mod cut;
mod ground;
mod run;
mod paper;
mod nest;
mod soot;
mod wild;
use cut::{ramp, ramp_hard, ramp_soft, tones};
use run::Way;

pub const N: i32 = 32;
pub const TINT: u8 = 200;
pub const GLOW: u8 = 245;

/// Across a tram rail, a texel at a time from one side of the block to the other.
fn tram_rail(q: i32, h: f32, c: Rgb) -> Rgb {
    match q {
        11 | 21 => c.scale(0.45),
        12..=14 => hx(if q == 12 { 0xDDE0E3 } else if h < 0.3 { 0xA9ADB3 } else { 0xC4C8CC }),
        15..=17 => hx(0x15161A),
        18 | 19 => hx(if h < 0.35 { 0x74787F } else { 0x8E9298 }),
        20 => hx(0x5A4636),
        _ => c,
    }
}
fn hx(v: u32) -> Rgb {
    Rgb::hex(v)
}
/// Seven tones of something that is red all through, clay or paint: in the light it is brighter and no more orange than it was.
fn fired(base: Rgb, punch: f32) -> Ramp {
    let (r, [_, a, b]) = (tones(base, punch), base.lab());
    let (c, h) = (a.hypot(b), b.atan2(a));
    Ramp(std::array::from_fn(|i| {
        let k = i as f32 - 3.0;
        if k <= 0.0 { r.0[i] } else { let (c, h) = (c * (1.0 + 0.03 * k), h + 0.055 * k); Rgb::from_lab([r.0[i].lab()[0], c * h.cos(), c * h.sin()]) }
    }))
}
/// The tones of whatever is painted: red as above, anything else as it comes.
fn coat(base: Rgb, punch: f32) -> Ramp {
    if base.0 as i32 * 5 > base.1 as i32 * 8 && base.2 as i32 * 3 > base.1 as i32 * 2 { fired(base, punch) } else { tones(base, punch) }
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

    // ---- masonry ----------------------------------------------------------
    fn brick(&mut self, base: Rgb, mortar: Rgb, h: i32, w: i32, vary: f32) {
        let rows: Vec<(i32, i32)> = (0..(N + h - 1) / h).map(|i| (h.min(N - i * h), i % 2 * w / 2)).collect();
        self.courses(base, mortar, &rows, w, vary);
    }
    /// Five courses to the block, so that the wall goes on over its edge, and no joint stands over another.
    fn bond(&mut self, base: Rgb, mortar: Rgb, vary: f32) {
        self.courses(base, mortar, &[(6, 0), (7, 8), (6, 3), (7, 11), (6, 6)], 16, vary);
    }
    /// Bricks in courses: how high each lies, its joint with it, and how far it is set off.
    fn courses(&mut self, base: Rgb, mortar: Rgb, rows: &[(i32, i32)], w: i32, vary: f32) {
        // (what is pale needs less)
        let r = tones(base, if base.lab()[0] > 0.80 { 0.70 } else { 0.95 });
        let ids = self.pieces(|_, x, y| {
            let (mut row, mut top) = (0, 0);
            while y >= top + rows[row].0 {
                top += rows[row].0;
                row += 1;
            }
            let xx = wrap(x + rows[row].1);
            if y == top + rows[row].0 - 1 && rows[row].0 > 2 || xx % w == w - 1 { -1 } else { row as i32 * 8 + xx / w }
        });
        // (the mortar is what the soot of a hundred years has made of it)
        let joint = r.at(0).mix(mortar, 0.14);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                return if p.h(x / 2, y, 9) < 0.25 { joint.scale(0.8) } else { joint };
            }
            // one in five has been nearer the fire, one in six further from it
            let own = match p.h(id, 1, 3) { v if v < 0.20 * vary.min(1.0) => -1, v if v > 1.0 - 0.17 * vary => 1, _ => 0 };
            let (l, u, rr, d) = (ids.at(x - 1, y) != id, ids.at(x, y - 1) != id, ids.at(x + 1, y) != id, ids.at(x, y + 1) != id);
            let q = p.h(p.dash(x, y, 1, 4, 4), 0, 4);
            let t = if u { if q < 0.72 { 5 } else { 4 } } else if d { if q < 0.40 { 1 } else { 2 } } else if l { 4 } else if rr { 2 } else { 3 + p.streak(x, y, 2, 0.17, 0.11) };
            r.at((t + own).max(1))
        });
    }
    /// Dressed blocks: a dark joint, one lit texel along the top and a ragged two on the left, the other sides dark, the face flat
    /// but for the places where the chisel has slipped. What is pale has narrower edges, or it looks like cushions.
    fn ashlar(&mut self, base: Rgb, seam: Rgb, big: i32) {
        let rows: &[(i32, [i32; 2])] = match big {
            32 => &[(32, [31, 31])],
            16 => &[(16, [19, 31]), (16, [7, 25])],
            _ => &[(11, [17, 31]), (11, [6, 22]), (10, [11, 27])],
        };
        let ids = self.pieces(|_, x, y| {
            let (mut row, mut top) = (0, 0);
            while y >= top + rows[row].0 {
                top += rows[row].0;
                row += 1;
            }
            let (h, [a, b]) = rows[row];
            if y == top + h - 1 || x == a || x == b { -1 } else { row as i32 * 2 + (a < x && x < b) as i32 }
        });
        let pale = base.lab()[0] > 0.80;
        let r = tones(base, if pale { 0.72 } else { 0.92 });
        let joint = r.at(0).mix(seam, if pale { 0.40 } else { 0.10 });
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                return if p.h(x / 2, y / 2, 9) < 0.22 { joint.scale(0.82) } else { joint };
            }
            let to = |dx: i32, dy: i32| ids.reach(x, y, dx, dy, 4);
            let (l, u, rr, d) = (to(-1, 0), to(0, -1), to(1, 0), to(0, 1));
            // how ragged: along the edge, two or three texels at a time
            let (qx, qy) = (p.h(p.dash(x, y, 2, 4, 5), 0, 5), p.h(y / 2 + id * 16, x, 6));
            let worn = p.nn(x, y, 4, 11, 3) * 0.55 + p.h(p.dash(x, y, 2, 6, 4), 0, 4) * 0.45;
            let t = if u == 1 {
                if qx < 0.80 { 5 } else { 4 }
            } else if l == 1 {
                5
            } else if d == 1 {
                if qx < 0.55 { 1 } else { 2 }
            } else if rr == 1 {
                if qy < 0.60 { 1 } else { 2 }
            } else if !pale && l == 2 && qy < 0.66 {
                4
            } else if !pale && (rr == 2 && qy < 0.50 || d == 2 && qx < 0.30) {
                2
            } else if worn < if pale { 0.25 } else { 0.31 } {
                2
            } else {
                3 + (worn > 0.73) as i32
            };
            // one in three is of a darker bed, by half a step
            if p.h(id, 0, 1) < 0.34 { r.at(t).mix(r.at((t - 1).max(0)), 0.5) } else { r.at(t) }
        });
    }
    fn tiles(&mut self, base: Rgb, grout: Rgb, n: i32, vary: f32, shine: bool) {
        let r = tones(base, 0.80);
        // (as many as go into a block, the first a little larger if need be)
        let many = N / n + (N % n * 2 > n) as i32;
        let ids = self.pieces(|_, x, y| {
            let (a, b) = (x * many / N, y * many / N);
            if (x + 1) * many / N != a || (y + 1) * many / N != b { -1 } else { b * 9 + a }
        });
        let joint = r.at(0).mix(grout, 0.30);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                return joint;
            }
            let (lx, ly) = (x % n, y % n);
            let glint = shine && (lx + ly == n / 2 || lx + ly == n / 2 + 1 && n > 8) && lx > 0 && ly > 0;
            r.at((3 + ((p.h(id, 0, 1) - 0.5) * 2.2 * vary).round() as i32 + ids.edge(x, y, 1) + if glint { 2 } else if shine { 0 } else { p.streak(x, y, 2, 0.13, 0.08) }).max(1))
        });
    }
    /// Laid on by hand: even, with here and there the stroke of the float, a step lighter or darker, and where it is `rough` a pit
    /// or two with a lit lip. No clouds in it: they look like damp.
    fn plaster(&mut self, base: Rgb, rough: f32) {
        let r = tones(base, 0.20 + 0.20 * rough);
        self.paint(|p, x, y| {
            let pit = |x: i32, y: i32| rough > 0.75 && p.h(wrap(x), wrap(y), 8) < 0.0045 * rough;
            if pit(x, y) { return r.at(1) }
            if pit(x, y - 1) { return r.at(5) }
            let q = 0.035 + 0.05 * rough;
            r.at(3 + p.streak(x, y, 3, q, q))
        });
        if rough > 1.3 {
            self.run(61, Way { n: 2, long: 11, wide: 0.3, bend: 0.5, fork: 0.1, lean: Some((1.2, 0.2)) }, |_, _, _, c, d| if d > 0.3 { r.at(1).mix(c, 0.35) } else { c });
        }
    }

    // ---- wood -------------------------------------------------------------
    /// The grain of wood along `a`: strokes six texels long or so, a step darker, now and then one lighter.
    pub(super) fn stroke(&self, a: i32, b: i32, k: i64, share: f32) -> i32 {
        let w = 5 + (self.h(b, 0, k) * 7.0) as i32;
        let v = self.h(wrap(a + (self.h(b, 1, k) * 32.0) as i32) / w, b, k + 1);
        if v < share * 0.7 { -1 } else if v > 1.0 - share * 0.3 { 1 } else { 0 }
    }
    /// Boards, sawn and nailed: each of one tone, light along its upper edge, a few strokes of grain in it, and the joint
    /// nearly black. They run on into the next block; where one ends another begins.
    fn planks(&mut self, base: Rgb, n: i32, vary: f32) {
        let r = tones(base, 1.0);
        self.paint(|p, x, y| {
            let row = y * n / N;
            let (top, end) = ((row * N + n - 1) / n, ((row + 1) * N + n - 1) / n);
            let (h, ly) = (end - top, y - top);
            // one board to a course, or two of unequal length
            let a = (row * 13 + 5 + (p.h(row, 0, 5) * 5.0) as i32) % N;
            let two = n > 1 && p.h(row, 1, 5) < 0.4;
            let b = wrap(a + 14 + (p.h(row, 2, 5) * 5.0) as i32);
            let along = |j: i32| wrap(x - j);
            let second = two && along(a) >= wrap(b - a);
            if ly == h - 1 || n > 1 && (x == a || two && x == b) {
                return r.at(if ly == 0 { 1 } else { 0 });
            }
            let piece = row * 2 + second as i32;
            let k = p.h(piece, 1, 1);
            let own = if k < 0.24 * vary { -1 } else if k > 1.0 - 0.26 * vary { 1 } else { 0 };
            let mut t = 3 + own + p.stroke(x, y, 2, 0.34);
            if ly == 0 {
                t = 5 + own.min(0);
            } else if ly == h - 2 {
                t = 2 + own.min(0);
            }
            if n > 1 {
                // its ends, and a nail in each
                let (l, q) = (along(a).min(if two { along(b) } else { N }), wrap(a - x).min(if two { wrap(b - x) } else { N }));
                if q == 1 { t -= 1 }
                if h > 4 && (l == 2 || q == 2) && ly == h / 2 - 1 {
                    return r.at(0);
                }
            }
            // one in five has had a branch there: the grain goes round it
            if h >= 7 && p.h(piece, 7, 1) < 0.20 {
                let (kx, ky) = (wrap(x - a - if second { wrap(b - a) + 5 } else { 5 } + (p.h(piece, 8, 1) * -3.0) as i32), ly - h / 2);
                match (kx, ky) {
                    (1 | 2, 0) => t = 0,
                    (0 | 3, 0) | (1 | 2, -1 | 1) => t = 1,
                    (-1..=4, -1 | 1) | (4, 0) => t = 4,
                    _ => {}
                }
            }
            r.at(t.max(1 - (t == 0) as i32))
        });
    }
    /// Ridges that lean and lap over one another: the light down the left flank of each, tone by tone darker across it, and at
    /// its foot to the right the dark between it and the next.
    fn bark(&mut self, base: Rgb, dark: Rgb, ridged: f32) {
        let r = tones(base, 0.90 + 0.22 * ridged);
        let deep = r.at(0).mix(dark.scale(0.42), 0.45);
        // (what the light falls on is dry and a little grey)
        let r = Ramp(std::array::from_fn(|i| if i > 3 { r.0[i].shift(0.004 * i as f32, 0.90, -0.05) } else { r.0[i] }));
        let ids = self.pieces(|p, x, y| (p.lap(x, y, 5, 3) * 9973.0) as i32);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            let run = |dx: i32, dy: i32| (1..12).find(|k| ids.at(x + dx * k, y + dy * k) != id).unwrap_or(12);
            let (l, q, u) = (run(-1, 0), run(1, 0), run(0, -1));
            let w = l + q - 1;
            // the dark comes and goes, broad here and thin there
            let gap = p.h(id, (y + id) / 4, 6);
            if q <= 1 + (gap < 0.17 * ridged) as i32 && w > 3 && gap < 0.16 + 0.24 * ridged {
                return if q == 2 && p.h(id, y / 2, 8) < 0.4 { r.at(1) } else { deep };
            }
            if w < 4 {
                return r.at(if l == 1 { 4 } else if q == 1 { 1 } else { 2 });
            }
            if q == 1 || u == 1 && l > 2 {
                return if u == 1 && p.h(id, 5, 6) < 0.25 { deep } else { r.at(1) };
            }
            // light, then the wood itself, then its shade; the steps slip a texel up or down as the ridge does
            let slip = (p.h(id, y / 3, 4) * 3.0) as i32 - 1;
            let t = if l * 7 <= w * 2 + slip { 5 + (p.h(id, y / 5, 9) < 0.22) as i32 } else if l * 5 <= w * 3 + slip { 4 } else if q > 2 { 3 } else { 2 };
            let own = p.h(id, 0, 2);
            r.at((t - (own < 0.36 * ridged) as i32 - (own < 0.14 * ridged) as i32).max(1))
        });
    }
    /// Which ridge of the bark a texel belongs to: they lie `nx` round the trunk and `ny` up it, leaning, one over another.
    fn lap(&self, x: i32, y: i32, nx: i32, ny: i32) -> f32 {
        let (px, py) = ((x as f32 + 0.5) * nx as f32 / N as f32, (y as f32 + 0.5) * ny as f32 / N as f32);
        let (ix, iy) = (px.floor() as i32, py.floor() as i32);
        let (mut near, mut id) = (9.0f32, 0.0);
        for dy in -1..=1 {
            for dx in -3..=3 {
                let (gx, gy) = ((ix + dx).rem_euclid(nx), (iy + dy).rem_euclid(ny));
                // no two columns begin at one height, or they would end in rows
                let cx = (ix + dx) as f32 + 0.5 + (self.h(gx, gy, 21) - 0.5) * 0.7;
                let cy = (iy + dy) as f32 + 0.5 + (self.h(gx, 77, 22) - 0.5) * 0.9 + (self.h(gx, gy, 23) - 0.5) * 0.4;
                // (what leans is the ridge, not the trunk)
                let (ey, ex) = ((py - cy).abs(), (px - cx + (py - cy) * 0.72).abs());
                let d = ex + (ey - 0.26).max(0.0) * 0.80;
                if d < near {
                    near = d;
                    id = self.h(gx, gy, 24);
                }
            }
        }
        id
    }
    /// Cells drawn out along the trunk: how near the edge of one, and which.
    fn ridge(&self, x: i32, y: i32, nx: i32, ny: i32) -> (f32, f32) {
        let (px, py) = ((x as f32 + 0.5) * nx as f32 / N as f32, (y as f32 + 0.5) * ny as f32 / N as f32);
        let (ix, iy) = (px.floor() as i32, py.floor() as i32);
        let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
        for dy in -1..=1 {
            for dx in -2..=2 {
                let (gx, gy) = ((ix + dx).rem_euclid(nx), (iy + dy).rem_euclid(ny));
                // every other column stands half a ridge higher, or they would end in rows
                let cx = (ix + dx) as f32 + 0.5 + (self.h(gx, gy, 21) - 0.5) * 0.7;
                let cy = (iy + dy) as f32 + 0.5 + (self.h(gx, 77, 22) - 0.5) * 0.9 + (self.h(gx, gy, 23) - 0.5) * 0.3;
                // (what leans is the ridge, not the trunk)
                let (ey, ex) = ((py - cy).abs(), (px - cx + (py - cy) * 0.9).abs());
                let d = ex + (ey - 0.18).max(0.0) * 0.95;
                if d < a { b = a; a = d; id = self.h(gx, gy, 24) } else if d < b { b = d }
            }
        }
        (b - a, id)
    }
    /// Moss where it has found a hold: a few dashes of it close together, in `n` places.
    fn specks(&mut self, n: i32, moss: Rgb) {
        let r = tones(moss, 0.9);
        for i in 0..n {
            let (x, y) = ((self.h(i, 1, 61) * 32.0) as i32, ((i as f32 + self.h(i, 2, 61) * 0.8) * 32.0 / n as f32) as i32);
            for k in 0..3 + (self.h(i, 3, 61) * 3.0) as i32 {
                let (dx, w) = ((self.h(i, k, 62) * 6.0) as i32 - 2, 1 + (self.h(i, k, 63) * 2.8) as i32);
                let c = r.at(1 + (self.h(i, k, 64) * 4.0) as i32);
                for a in 0..w {
                    self.c.set(wrap(x + dx + a), wrap(y + k), c);
                }
            }
        }
    }
    /// The end of a log: ochre wood, dark ring in ring, a crack from the heart with a light lip, a black line and the bark
    /// round it.
    fn rings(&mut self, base: Rgb, bark: Rgb) {
        let (r, b) = (tones(base, 1.05), tones(bark, 1.0));
        let a = 2.25 + (self.h(0, 0, 9) - 0.5) * 0.5;
        self.paint(|p, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.hypot(dy) * 0.98 - (dx.abs().min(dy.abs()) - 5.0).max(0.0) * 0.10 + (p.n(x, y, 3, 2) - 0.5) * 1.3;
            if d > 14.6 {
                // bark seen from above: scales of it lying round the wood
                let (u, v) = if dx.abs() > dy.abs() { (x / 2, y / 4) } else { (x / 4, y / 2) };
                let k = p.h(u, v, 1);
                return if k < 0.30 { b.at(0).scale(0.8) } else { b.at(if k < 0.62 { 1 } else if k < 0.88 { 2 } else if k < 0.96 { 3 } else { 5 }) };
            }
            if d > 13.5 {
                return b.at(0).scale(0.72);
            }
            let (u, v) = (dx * a.cos() + dy * a.sin(), -dx * a.sin() + dy * a.cos());
            if u > 1.0 && d < 12.2 && (-1.4 - u * 0.03..0.1).contains(&v) {
                return b.at(0);
            }
            if u > 1.6 && d < 12.2 && (0.1..1.9).contains(&v) {
                return r.at(5);
            }
            // a ring is not whole all the way round
            let part = ((dy.atan2(dx) / std::f32::consts::TAU + 0.5) * 13.0) as i32;
            let ring = |at: f32, k: i32| (d - at).abs() < 0.60 && p.h(part, k, 6) > 0.10;
            r.at(if d < 0.9 { 0 } else if d < 2.4 { 1 } else if ring(4.6, 1) && part % 4 != 1 { 2 } else if ring(7.2, 2) { 1 } else if ring(10.5, 3) { 2 } else if d > 11.9 { 4 + (p.h(part, 4, 6) < 0.4) as i32 } else { 3 + p.fleck(x, y, 4, 0.20).max(0) })
        });
    }
    /// Joinery: a frame, a groove cut round inside it, and the panel standing up in that.
    fn panel(&mut self, base: Rgb, nx: i32, ny: i32) {
        let r = tones(base, 0.92);
        let (w, h) = (N / nx, N / ny);
        self.paint(|p, x, y| {
            let (lx, ly) = (x % w, y % h);
            let (l, u, q, d) = (lx, ly, w - 1 - lx, h - 1 - ly);
            let e = l.min(u).min(q).min(d);
            // the side the light comes from, and the other
            let lit = l.min(u) <= q.min(d);
            // stiles stand, rails lie between them
            let stile = l.min(q) < 5;
            r.at(match e {
                0 => if lit { 1 } else { 0 },
                1 => if lit { 5 } else { 2 },
                2 | 3 => 3 + if stile { p.stroke(y, x, 2, 0.16) } else { p.stroke(x, y, 3, 0.16) } - (stile && (u == 4 || d == 4)) as i32,
                4 => if lit { 0 } else { 5 },
                5 => if lit { 1 } else { 4 },
                6 => 2,
                7 => if lit { 5 } else { 1 },
                _ => 3 + p.stroke(y, x, 4, 0.18),
            })
        });
    }

    // ---- roofing ----------------------------------------------------------
    /// Courses one over another: the lower edge of each in the light, and under it the dark line it throws on the next.
    fn shingle(&mut self, base: Rgb, h: i32, w: i32, round: bool) {
        let r = tones(base, 0.95);
        self.paint(|p, x, y| {
            let row = y / h;
            let xx = wrap(x + if row % 2 == 0 { 0 } else { w / 2 });
            let (lx, ly) = (xx % w, y % h);
            let id = p.h(xx / w, row, 1);
            // (the last of a course is what is left over)
            let w = w.min(N - xx / w * w);
            if ly == 0 {
                return r.at(0);
            }
            if lx == w - 1 || round && ly == h - 1 && (lx == 0 || lx == w - 2) {
                return r.at(if ly == h - 1 { 0 } else { 1 });
            }
            let mut t = 3 + if id < 0.30 { -1 } else if id > 0.72 { 1 } else { 0 };
            if h > 5 { t += p.stroke(y, x, 2, 0.20).min(0) }
            if ly == 1 { t -= 1 } else if ly == h - 1 { t += 2 }
            if lx == 0 && ly > 1 { t += 1 }
            r.at(t.max(1))
        });
    }
    /// Slates: long, thin, all but one colour; what one sees of them from the ground is the line under every course.
    fn slates(&mut self, base: Rgb) {
        let r = tones(base, 0.92);
        self.paint(|p, x, y| {
            let (row, ly) = (y / 8, y % 8);
            // two or three to a course, no two courses alike
            let xx = wrap(x + row * 7 + (p.h(row, 0, 5) * 4.0) as i32);
            let cut = [[13, 32, 32], [10, 21, 32], [17, 32, 32], [11, 23, 32]][row as usize];
            let k = cut.iter().position(|c| xx < *c).unwrap_or(2);
            let from = if k == 0 { 0 } else { cut[k - 1] };
            let lx = xx - from;
            if ly == 0 {
                return r.at(0);
            }
            let id = p.h(k as i32, row, 1);
            let own = if id < 0.26 { -1 } else if id > 0.78 { 1 } else { 0 };
            if xx == cut[k] - 1 {
                return r.at(if ly > 5 { 0 } else if ly > 2 { 1 } else { 2 });
            }
            // (split stone: the odd flake off its lower edge)
            if ly == 7 {
                return r.at(if p.h(x / 2, row, 6) < 0.16 { 2 } else { 4 + own.max(0) });
            }
            r.at((3 + own - (ly == 1) as i32 + (lx == 0) as i32 + p.fleck(x, y, 2, 0.16)).max(1))
        });
    }
    /// Flat tiles of burnt clay, each out of another corner of the kiln: a light lip at the foot and to the left, a dark line
    /// under every course, and one here and there that has slipped.
    fn clay_tile(&mut self, base: Rgb, vary: f32) {
        let r = fired(base, 1.0);
        self.paint(|p, x, y| {
            // from the lowest course up: whatever hangs over covers what is under it
            let at = |row: i32| {
                let xx = wrap(x + if row.rem_euclid(2) == 0 { 0 } else { 4 });
                let id = p.h(xx / 8, row.rem_euclid(4), 1);
                let low = (p.h(xx / 8, row.rem_euclid(4), 2) < 0.22) as i32;
                (xx % 8, y - row * 8 - low, id)
            };
            let mut row = y.div_euclid(8);
            if at(row).1 < 0 {
                row -= 1;
            }
            let (lx, ly, id) = at(row);
            if ly == 0 {
                return r.at(0);
            }
            if lx == 7 {
                return r.at(if ly > 5 { 0 } else { 1 });
            }
            let own = if id < 0.28 * vary { -1 } else if id > 1.0 - 0.34 * vary { 1 } else { 0 };
            r.at((3 + own + if ly == 1 { -1 } else if ly >= 7 { 2 } else if ly == 6 && lx < 2 || lx == 0 && ly > 3 { 1 } else if lx == 6 { -1 } else { 0 }).max(1))
        });
    }
    /// Straw. On a roof it hangs in courses, every one cut off ragged over the next; in a bale it lies, with cords round it.
    fn straw(&mut self, base: Rgb, up: bool) {
        let r = tones(base, 1.0);
        self.paint(|p, x, y| {
            if up {
                let hang = |row: i32| row * 8 + (p.h(x, row.rem_euclid(4), 3) * 3.4) as i32;
                let row = (0..=1).map(|k| y / 8 - k).find(|r| y >= hang(*r)).unwrap_or(-1);
                let (ly, long) = (y - hang(row), hang(row + 1) - hang(row));
                let strand = p.h(x, row.rem_euclid(4), 1);
                let t = if strand < 0.22 { 2 } else if strand > 0.76 { 4 } else { 3 };
                return r.at(match ly { 0 => 0, 1 => t - 1, _ if ly == long - 1 => t + 2, _ if ly == long - 2 => t + 1, _ => t });
            }
            let c = y % 16;
            let cord = x % 16;
            if cord < 2 {
                return hx(if cord == 1 { 0x5A2E1A } else if (y / 2) % 2 == 0 { 0xA8683C } else { 0x8A5230 });
            }
            // it is drawn in beside the cord
            let near = (cord == 2 || cord == 15) as i32;
            let w = 4 + (p.h(y, 0, 3) * 6.0) as i32;
            let s = p.h(wrap(x + (p.h(y, 1, 3) * 32.0) as i32) / w, y, 1);
            r.at(if s < 0.10 { 0 } else if s < 0.30 { 2 } else if s > 0.80 { 5 } else if s > 0.56 { 4 } else { 3 } - near - (c == 15) as i32)
        });
    }

    // ---- metal ------------------------------------------------------------
    /// Sheet metal, one flat tone and a few marks of the rolls across it. In plates of `seams` it has a turned edge, light above
    /// and dark below, and a rivet in every corner.
    fn metal(&mut self, base: Rgb, rivets: bool, seams: i32) {
        let r = tones(base, 0.95);
        self.paint(|p, x, y| {
            if seams == 0 {
                // brushed: every line of it has a tone of its own, and strokes of the next
                let row = p.h(y, 3, 2);
                return r.at(3 + if row < 0.22 { -1 } else if row > 0.76 { 1 } else { 0 } + p.stroke(x, y, 4, 0.26));
            }
            let (lx, ly) = (x % seams, y % seams);
            let (q, d) = (seams - 2 - lx, seams - 2 - ly);
            if q < 0 || d < 0 {
                return r.at(0);
            }
            if lx == 0 || ly == 0 {
                return r.at(if q == 0 || d == 0 { 3 } else { 5 });
            }
            if q == 0 || d == 0 {
                return r.at(1);
            }
            if rivets {
                // two by two: a glint, its round, and the dark under it
                let (a, b) = (if lx * 2 < seams { lx - 2 } else { lx - (seams - 5) }, if ly * 2 < seams { ly - 2 } else { ly - (seams - 5) });
                match (a, b) {
                    (0, 0) => return r.at(6),
                    (0 | 1, 0 | 1) => return r.at(4),
                    (1 | 2, 2) | (2, 1) => return r.at(1),
                    _ => {}
                }
            }
            r.at((3 + (lx == 1 || ly == 1) as i32 - (q == 1 || d == 1) as i32 + p.stroke(x, y, 4, 0.20)).max(1))
        });
    }
    fn grate(&mut self, base: Rgb, step: i32) {
        let r = tones(base, 1.25);
        self.each(|_, x, y| {
            let (lx, ly) = (x % step, y % step);
            if lx < 2 || ly < 2 {
                // bar over bar, and the light on the upper edge of each
                let t = if ly == 0 { 5 } else if ly == 1 { if lx == 0 { 3 } else { 1 } } else if lx == 0 { if ly == 2 { 2 } else { 4 } } else { 1 };
                r.at(t).a(255)
            } else {
                [0; 4]
            }
        });
    }
    /// Waves of sheet iron: light on one flank, dark in the hollow, and where one sheet laps over the next a line and a row of nails.
    fn corrugated(&mut self, base: Rgb) {
        let r = tones(base, 1.0);
        self.paint(|p, x, y| {
            let l = x % 8;
            let t = [5, 5, 4, 3, 2, 0, 1, 3][l as usize];
            if y == 31 { return r.at(if l == 5 { 0 } else { (t - 2).max(0) }) }
            if y == 0 { return r.at(t + 1) }
            if y == 3 && l == 1 { return r.at(0) }
            r.at((t + if l == 5 { 0 } else { p.stroke(y, x, 1, 0.14) }).max(0))
        });
    }

    // ---- foliage ----------------------------------------------------------
    /// Grey-green clumps; the biome supplies the hue.
    fn leaves(&mut self, holes: f32, tint: Option<Rgb>, blossom: Option<Rgb>) {
        self.bough(tint, 4, holes, 0, blossom.map(|b| (b, 0.34)));
    }
    /// Upright blades for a crossed billboard: two or three texels broad and straight, square at the top and of very different heights,
    /// each in whole steps from a light tip to a dark foot, one side of it in the light. Those behind are a tone darker.
    fn blades(&mut self, n: usize, h0: f32, h1: f32, base: Rgb, tint: bool, lean: f32) {
        let mut r = Rng::new(self.s);
        let ramp = tones(base, 1.12);
        let a = if tint { TINT } else { 255 };
        for (many, own, tall) in [(n * 2 / 3, -1, 1.0), (n * 3 / 4, 0, 0.94)] {
            let room = 32.0 / many as f32;
            for i in 0..many {
                // high ones and low ones by turns, or they would stand like a hedge
                let h = ((h0 + (h1 - h0) * ((i * 3 % 5) as f32 * 0.17 + r.f32() * 0.32)) * tall).round();
                let w = if h < 7.0 { 1 + r.chance(0.5) as i32 } else if r.chance(0.5) { 3 } else { 2 };
                let x0 = ((i as f32 + 0.5 + r.range(-0.2, 0.2)) * room - w as f32 * 0.5).round();
                // (it bends once or twice on its way up, not at every texel)
                let (l, bend) = (r.range(-lean, lean), r.range(1.4, 2.4));
                // where one tone ends and the next begins is not the same in any two
                let step: [f32; 4] = std::array::from_fn(|k| [0.10, 0.34, 0.62, 0.86][k] + r.range(-0.10, 0.10));
                let own = own + (i % 4 == 1) as i32 - (i % 5 == 3) as i32;
                let cut = r.chance(0.5);
                for k in 0..h as i32 {
                    let t = k as f32 / h;
                    let x = (x0 + l * t.powf(bend)).round() as i32;
                    let c = 1 + step.iter().filter(|s| t > **s).count() as i32 + own;
                    let w = if k == h as i32 - 1 && h > 7.0 && cut { w - 1 } else { w };
                    // (its shadow on the one behind it)
                    if self.c.get(x + w, 31 - k)[3] > 0 { self.c.put(x + w, 31 - k, ramp.at((c - 3).clamp(0, 1)).a(a)) }
                    for q in 0..w { self.c.put(x + q, 31 - k, ramp.at((c + (q == 0) as i32 - (q == 2) as i32).clamp(1, 6)).a(a)); }
                }
            }
        }
    }
    /// Set texel by texel, as on squared paper, the upper left corner at `x`, `y`: 0 to 6 are the tones of the first ink, a to g those of
    /// the second, A to G of the third; a point is nothing, a stroke begins the next row.
    fn stamp(&mut self, x: i32, y: i32, art: &str, inks: &[&Ramp]) {
        for (dy, row) in art.split('/').enumerate() {
            for (dx, c) in row.bytes().enumerate() {
                let (ink, tone) = match c { b'0'..=b'6' => (0, c - b'0'), b'a'..=b'g' => (1, c - b'a'), b'A'..=b'G' => (2, c - b'A'), _ => continue };
                self.c.set(wrap(x + dx as i32), wrap(y + dy as i32), inks[ink % inks.len()].at(tone as i32));
            }
        }
    }
    /// A round bush: leaf over leaf, dark at the foot and to the right.
    fn shrub(&mut self, green: Rgb) {
        let r = tones(green, 1.25);
        let mut q = Rng::new(self.s ^ 0xB5);
        for k in 0..9 { self.c.set(14 + k % 3, 31 - k / 3, r.at(0)); }
        for (many, tone, size, by) in [(90, 0, 1.0, 0.8), (64, 2, 1.0, 0.0), (52, 3, 0.92, -0.8), (34, 4, 0.76, -2.2), (14, 5, 0.58, -4.0)] {
            for _ in 0..many {
                let (a, l) = (q.f32() * std::f32::consts::TAU, q.f32().sqrt() * size);
                let (x, y) = ((15.0 + a.cos() * l * 12.0 + by) as i32, (19.0 + a.sin() * l * 10.0 + by) as i32);
                let art = ["54/43", "554/.43", ".5/54", "45."][q.int(0, 3) as usize];
                for (dy, row) in art.split('/').enumerate() {
                    for (dx, c) in row.bytes().enumerate().filter(|c| c.1 != b'.') {
                        let (x, y) = (x + dx as i32, y + dy as i32);
                        if tone > 1 && self.c.get(x + 1, y + 1)[3] > 0 { self.c.set(x + 1, y + 1, r.at((tone - 3).max(0))) }
                        self.c.set(x, y, r.at((tone + (c == b'5') as i32 - (c == b'3') as i32).max(0)));
                    }
                }
            }
        }
    }
    /// Two texels, one in the light and one not, and leaves folded along the middle.
    fn stalk(&mut self, x: i32, h: i32, green: Rgb, leaf: bool) {
        let r = tones(green, 1.15);
        for k in 0..h {
            let foot = (k < 3) as i32;
            self.c.set(x, 31 - k, r.at(4 - foot));
            self.c.set(x + 1, 31 - k, r.at(2 - foot));
        }
        if leaf {
            self.stamp(x - 5, 21, "55..../.443../.3344./..2333/...122", &[&r]);
            self.stamp(x + 2, 18, "....55/..5543/.54332/44321./221...", &[&r]);
        }
    }
    /// A small open flower, seen a little from above: `r` texels from the eye to the tip.
    fn bloom(&mut self, x: i32, y: i32, petal: Rgb, eye: Rgb, r: i32) {
        let (p, e) = (tones(petal, 1.15), tones(eye, 1.0));
        match r {
            0..=2 => self.stamp(x - 2, y - 2, ".554./554A3/54432/.321.", &[&p, &p, &e]),
            3 => self.stamp(x - 3, y - 3, "..545../.55344./554E433/535DB32/4435322/.44322./..322..", &[&p, &p, &e]),
            4 => self.stamp(x - 4, y - 4, "..5554.../.555544../5554444.3/555ED4432/554DCB332/44334B322/.44332221/..433221./...322...", &[&p, &p, &e]),
            _ => {
                // twelve petals round a broad heart, and as many behind them
                for dy in -r + 1..r { for dx in -r + 1..r { if ((dx as f32 + 0.5).hypot(dy as f32 + 0.5) - 5.0).abs() < 1.6 { self.c.set(x + dx, y + dy, p.at(if dx + dy < 1 { 2 } else { 1 })); } } }
                for i in 0..12 {
                    let a = i as f32 * std::f32::consts::TAU / 12.0 + 0.13;
                    let (s, c) = a.sin_cos();
                    let lit = (3.4 - (s + c) * 1.3).round() as i32;
                    for k in 3..=r {
                        for (side, dim) in [(0.0f32, 0), (0.9, 1)] {
                            if k == r && side > 0.0 { continue }
                            let (px, py) = (x as f32 + 0.5 + c * k as f32 - s * side, y as f32 + 0.5 + s * k as f32 + c * side);
                            self.c.set(px.floor() as i32, py.floor() as i32, p.at((lit + (k == r) as i32 - dim - (k == 3) as i32).max(1)));
                        }
                    }
                }
                self.stamp(x - 3, y - 3, "..DDD../.DECEC./DECECBB/DCEBCBA/DECBBBA/.CBBAA./..BAA..", &[&p, &p, &e]);
            }
        }
    }

    // ---- glass and light --------------------------------------------------
    /// Panes in a frame, and across each of them the sky once: a broad streak and a thin one beside it.
    fn glass(&mut self, frame: Rgb, nx: i32, ny: i32, tint: Rgb, a: u8, fw: i32) {
        let (w, h) = (N / nx, N / ny);
        let r = tones(frame, 1.1);
        let (glint, faint) = (tint.mix(Rgb::WHITE, 0.55), tint.mix(Rgb::WHITE, 0.28));
        self.each(|_, x, y| {
            let (lx, ly) = (x % w, y % h);
            if lx < fw || ly < fw || lx > w - fw || ly > h - fw {
                return r.at(if lx == 0 || ly == 0 { 4 } else { 1 }).a(255);
            }
            let (s, at) = (lx + ly, (w + h) * 3 / 8);
            let broad = 1 + w.min(h) / 12;
            if (at..at + broad).contains(&s) { glint.a(a.saturating_add(50)) } else if s == at + broad + 2 || s == at + broad + 3 && w > 16 { faint.a(a.saturating_add(30)) } else { tint.a(a) }
        });
    }
    fn lamp(&mut self, core: Rgb, frame: Rgb, cell: i32) {
        let r = tones(frame, 1.15);
        self.each(|_, x, y| {
            let (lx, ly) = (x % cell, y % cell);
            let (near, far) = (lx.min(ly), (cell - 1 - lx).min(cell - 1 - ly));
            match near.min(far) {
                0 => r.at(if near <= far { 5 } else { 1 }).a(255),
                1 => r.at(if near <= far { 2 } else { 3 }).a(255),
                // brightest in the middle, in three steps
                2 | 3 => core.scale(0.88).a(GLOW),
                4..=8 => core.a(GLOW),
                _ => core.mix(Rgb::WHITE, 0.22).a(GLOW),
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
                _ => back.scale(1.0 + 0.16 * p.fleck(x, y, 1, 0.12) as f32).a(255),
            }
        });
    }

    // ---- fabric -----------------------------------------------------------
    /// Neutral weave, dyed by the vertex colour. A step between one thread and the next, and no more: it is to look like cloth
    /// from near by and like its colour from across the room.
    fn weave(&mut self, k: i32) {
        let r = tones(hx(0xE2E2E2), if k == 0 { 0.42 } else { 0.58 });
        self.paint(|p, x, y| {
            r.at(match k {
                // over and under, two texels to a stitch, and a thicker thread here and there
                0 => 3 + ((x / 2 + y) % 2 == 0) as i32 - (p.h(x / 2, 0, 1) < 0.14 || p.h(0, y, 2) < 0.14) as i32,
                1 => [4, 3, 3, 2][((x + y) % 4) as usize],
                _ => [1, 4, 4, 3][(x % 4) as usize] - (x % 4 == 2 && p.stroke(y, x, 1, 0.2) != 0) as i32,
            })
        });
    }
    fn gingham(&mut self, a: Rgb, b: Rgb, n: i32) {
        self.paint(|_, x, y| {
            let c = match (x / n) % 2 + (y / n) % 2 {
                0 => b,
                // where one runs over the other they show by turns
                1 => a.mix(b, if (x + y) % 2 == 0 { 0.34 } else { 0.52 }),
                _ => a,
            };
            if x % n == n - 1 || y % n == n - 1 { c.scale(0.94) } else { c }
        });
    }
    /// A pattern of lozenges, each outlined; the pile lies in slanting rows, a step darker every fourth.
    fn carpet(&mut self, a: Rgb, b: Rgb, gold: Rgb) {
        let (r, q, g) = (tones(a, 0.45), ramp_soft(b), tones(gold, 0.80));
        self.paint(|_, x, y| {
            let (u, v) = (x % 16 - 8, y % 16 - 8);
            let pile = -(((x + 2 * y) % 4 == 0) as i32);
            match u.abs() + v.abs() {
                0 => g.at(4),
                1 | 2 => q.at(3),
                3 => q.at(1),
                6 => g.at(if u + v < 0 { 4 } else { 2 }),
                8 => q.at(2),
                _ => r.at(3 + pile),
            }
        });
    }

    // ---- goods ------------------------------------------------------------
    /// A sheet of something thin: even, but for a fibre here and there.
    fn sheet(&mut self, base: Rgb) {
        let r = tones(base, 0.34);
        self.paint(|p, x, y| r.at(3 + p.fleck(x, y, 3, 0.13)));
    }
    /// How a thing that is used wears: whole dashes of it a shade off, never a cloud.
    fn worn(&self, x: i32, y: i32) -> f32 {
        [0.89, 1.0, 1.08][(self.fleck(x, y, 77, 0.26) + 1) as usize]
    }
    /// What is drunk: flat, with a few bright lines where it moves.
    fn drink(&mut self, base: Rgb) {
        let r = tones(base, 0.62);
        self.paint(|p, x, y| r.at(if p.h(x / 2, y / 2, 5) < 0.018 { 6 } else { 3 + p.fleck(x, y, 3, 0.24) }));
    }
    /// The skin of a fruit: streaked from stalk to flower, freckled, and here and there a dent.
    fn fruit(&mut self, base: Rgb) {
        let r = tones(base, 0.95);
        self.paint(|p, x, y| {
            let v = p.h(x, wrap(y + (p.h(x, 0, 2) * 9.0) as i32) / 4, 3);
            let g = p.h(x, y, 4);
            r.at(if g < 0.022 { 1 } else if g > 0.955 { 5 } else if v < 0.15 { 2 } else if v > 0.84 { 4 } else { 3 })
        });
    }
    /// Meat, in fibres that all run one way, darker where they part.
    fn grain(&mut self, base: Rgb, punch: f32) -> Ramp {
        let r = tones(base, punch);
        self.paint(|p, x, y| {
            // (slanting: one down for every four across)
            let row = wrap(y + x / 4);
            let v = p.h(wrap(x + (p.h(row, 0, 2) * 32.0) as i32) / 5, row, 3);
            r.at(if v < 0.10 { 1 } else if v < 0.32 { 2 } else if v > 0.84 { 4 } else if v > 0.95 { 5 } else { 3 })
        });
        r
    }

    // ---- the Husbandry ----------------------------------------------------
    /// Ribs of polished bone lying side by side, a glint along each, wet dark in the valleys and a sinew across now and then.
    fn ribs(&mut self, base: Rgb, wet: Rgb, step: i32, vertical: bool) {
        let (r, w) = (tones(base, 1.30), tones(wet, 1.2));
        self.paint(|p, x, y| {
            let (a, b) = if vertical { (x, y) } else { (y, x) };
            let bow = ((b as f32 / N as f32 * std::f32::consts::TAU).sin() * 1.7).round() as i32;
            let l = wrap(a + bow) % step;
            let rib = wrap(a + bow) / step;
            let run = wrap(b + (p.h(rib, 0, 4) * 32.0) as i32);
            if l >= step - 2 {
                return if run % 11 == 4 { w.at(if l == step - 2 { 5 } else { 4 }) } else { w.at(if l == step - 1 { 1 } else { 0 }) };
            }
            // a knuckle in every one of them
            if run % 16 < 2 && l > 0 { return r.at(if run % 16 == 0 { 0 } else { 5 - l * 4 / step }) }
            let t = [4, 5, 4, 3, 2, 1][(l * 6 / (step - 2)).min(5) as usize];
            r.at(if l == 1 && run % 16 > 3 && run % 16 < 12 { 6 } else { t + if l > 1 { p.fleck(b, a, 3, 0.16).min(0) } else { 0 } })
        });
    }
    /// Tubes of every bore, black and shining, some of them ringed like a windpipe.
    fn conduit(&mut self, base: Rgb) {
        let r = tones(base, 1.40);
        const BORE: [(i32, bool); 6] = [(8, true), (4, false), (5, false), (7, true), (3, false), (5, false)];
        self.paint(|p, x, y| {
            let sway = ((y as f32 / N as f32 * std::f32::consts::TAU).sin() * 1.2).round() as i32;
            let (mut l, mut k) = (wrap(x + sway), 0);
            while l >= BORE[k].0 { l -= BORE[k].0; k += 1; }
            let (w, ringed) = BORE[k];
            if l == w - 1 { return r.at(0) }
            let v = l * 6 / (w - 1).max(1);
            let t = [3, 5, 4, 3, 2, 1, 1][v as usize];
            if ringed {
                return r.at(match (y + (v - 2).abs() / 2) % 4 { 0 => 0, 1 => t + 1, 2 => t, _ => t - 1 });
            }
            // a sleeve where two lengths of it meet
            let s = wrap(y + (p.h(k as i32, 0, 1) * 32.0) as i32) % 32;
            r.at(if s < 4 { [0, t + 2, t + 1, 0][s as usize] } else if v == 1 && s % 9 != 0 { 6 } else { t })
        });
    }
    /// Black plates, lapped like the back of an insect, with something red under them.
    fn carapace(&mut self, base: Rgb, under: Rgb) {
        let (r, u) = (tones(base, 1.35), tones(under, 1.1));
        let ids = self.pieces(|_, x, y| {
            let (row, ly) = (y / 16, y % 16);
            let xx = wrap(x + row * 8) % 16;
            let end = 14 - [3, 2, 1, 1, 0, 0, 0, 0][xx.min(15 - xx) as usize];
            if ly > end || xx == 15 && ly > 2 { -1 } else { row * 2 + wrap(x + row * 8) / 16 }
        });
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                return u.at(if ids.at(x, y - 1) >= 0 { 0 } else if p.h(x / 2, y, 5) < 0.35 { 4 } else { 2 });
            }
            let (lx, ly) = (wrap(x + y / 16 * 8) % 16, y % 16);
            // the light lies on it in one long stroke
            if ly == 3 && (2..9).contains(&lx) || ly == 4 && lx == 2 || ly == 2 && (10..12).contains(&lx) { return r.at(6) }
            let ridge = (lx == 7) as i32 - (lx == 8) as i32;
            r.at((3 + ids.edge(x, y, 3) + ridge - (ly > 10) as i32 - (ly == 0) as i32 * 2 + p.fleck(x, y, 3, 0.12)).max(if ly == 0 { 0 } else { 1 }))
        });
    }
    /// Cords drawn tight side by side, thick and thin, wet along the top of each.
    fn sinew(&mut self, base: Rgb) {
        let r = tones(base, 1.30);
        const CORD: [i32; 7] = [5, 4, 6, 3, 5, 4, 5];
        self.paint(|p, x, y| {
            // (each bends at a height of its own)
            let sway = (((y as f32 + x as f32) / N as f32 * std::f32::consts::TAU).sin() * 1.7).round() as i32;
            let (mut l, mut k) = (wrap(x + sway), 0);
            while l >= CORD[k] { l -= CORD[k]; k += 1; }
            let w = CORD[k];
            if l == w - 1 { return r.at(0) }
            let own = [0, -1, 1, -1, 0, 1, 0][k];
            let run = wrap(y + (p.h(k as i32, 0, 1) * 32.0) as i32);
            // it thins out and lets a strand go
            if w > 4 && l == w / 2 && run % 16 > 6 { return r.at(1) }
            let wet = l == 0 && run % 32 < 7;
            r.at((if wet { 6 } else { [4, 4, 3, 2, 2][l as usize] } + own - (l == 1 && p.h(x, y / 5, 2) < 0.2) as i32).clamp(1, 6))
        });
    }
    /// Stacked vertebrae down the middle of a field of tendon.
    fn spine(&mut self, bone: Rgb, flesh: Rgb) {
        self.sinew(flesh);
        let (b, f) = (tones(bone, 1.20), tones(flesh, 1.1));
        for k in 0..4 {
            // (its shadow first)
            for (y, w) in [(1, 6), (2, 9), (3, 13), (4, 14), (5, 12), (6, 6), (7, 5)] { for x in 16 - w..16 + w { let c = self.c.rgb(x, wrap(k * 8 + y)); self.c.set(x, wrap(k * 8 + y), c.scale(0.45)); } }
            self.stamp(3, k * 8, ".........35666542........./.......5545665443332...../.55555554456654443333332../4444333354555443322222221./.2221111135443332211111.../........24333322211......./.........dccbbbaa........./.........1dcbbaa1.........", &[&b, &f]);
        }
    }
    /// Living muscle: bundles that lap over one another, a dark line round each, wet where the light falls.
    fn quick(&mut self, base: Rgb, veins: f32) {
        let r = tones(base, 1.02);
        let ids = self.pieces(|p, x, y| {
            let (e, id) = p.ridge(wrap(x + ((y as f32 / N as f32 * std::f32::consts::TAU).sin() * 2.0).round() as i32), y, 6, 3);
            if e < 0.085 { -1 } else { (id * 9973.0) as i32 }
        });
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 { return r.at(if p.h(x, y / 3, 9) < 0.35 { 1 } else { 0 }) }
            let own = ((p.h(id, 0, 2) - 0.5) * 1.8).round() as i32;
            let light = if ids.at(x - 1, y) != id { 1 } else if ids.at(x + 1, y) != id { -1 } else { 0 };
            let run = p.h(x, wrap(y + (p.h(x, 0, 5) * 8.0) as i32) / 5, 4);
            if light == 1 && run > 0.88 { return r.at(6) }
            r.at((3 + own + light + if run > 0.80 { 1 } else if run < 0.22 { -1 } else { 0 }).clamp(1, 5))
        });
        if veins <= 0.0 {
            return;
        }
        // vessels: round, lit along one side, and their shadow on the meat
        let thick = veins > 1.6;
        let v = tones(if thick { base.mix(hx(0xC0607E), 0.55) } else { hx(0x7E2038) }, 1.15);
        let f = self.veins(51, Way { n: (1.5 * veins).ceil() as usize, long: 30, wide: 0.45 + 0.42 * veins, bend: 0.30, fork: 0.10, lean: None });
        let on = |x: i32, y: i32| f[(wrap(y) * N + wrap(x)) as usize] > 0.34;
        self.over(|p, x, y, c| {
            if on(x, y) {
                v.at(if !on(x - 1, y - 1) { 5 } else if !on(x + 1, y + 1) { 1 } else { 3 } - (p.h(x / 2, y / 2, 52) < 0.15) as i32)
            } else if on(x - 1, y - 1) { c.scale(0.42) } else { c }
        });
    }
    /// Faces under the surface.
    fn choir(&mut self, base: Rgb) {
        self.quick(base, 0.0);
        let (f, d) = (tones(base.mix(hx(0xD2BCA0), 0.62), 1.15), tones(hx(0x2A1016), 1.0));
        const FACE: [&str; 3] = [
            "...455543.../..45565443../.4556554433./.4433443322./.4AAB44AAB2./.4AAA55AAA2./.3BAA54AAB1./..444543321./..34BA3322../...3443321../...2AAAA21../...3AAAA21../...2AAAA1.../...3BAAB1.../....2221....",
            "....45543.../...4556543../..455555443./..344433333./.4AAB4 4AAB2/.4AAA54AAA2./.3AAA54AAB1./.34445443321./..344BA3321./..34433321../..34333221../..3AAAAAB1../...3BAAB2.../....3221..../............",
            "...45543..../..4556543.../.455565443../.434443333../4AAB45AAB2../4AAA54AAA2../3BAB54ABB1../.4445543321./.3454BA3321./..3433332.../..2AAAB21.../..3AAAA21.../..2AAAA21.../..3AAAA21.../...2BB21....",
        ];
        for (i, (x, y)) in [(1, 0), (17, 1), (9, 16), (25, 17)].into_iter().enumerate() {
            // it presses through: dark round it, and a fold above
            for dy in -1..17i32 { for dx in -2..14i32 {
                let e = ((dx as f32 - 5.6) / 7.2).powi(2) + ((dy as f32 - 7.6) / 8.8).powi(2);
                if e < 1.0 { let c = self.c.rgb(wrap(x + dx), wrap(y + dy)); self.c.set(wrap(x + dx), wrap(y + dy), c.scale(if e > 0.80 { 0.72 } else { 0.46 })); }
            } }
            self.stamp(x, y, FACE[i % 3], &[&f, &f, &d]);
        }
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
    "grass_top" => |p| p.turf();
    "grass_side" => |p| { p.earth(hx(0x6A472D), 1.0, 3); p.overhang() };
    "dirt" => |p| p.earth(hx(0x6A472D), 1.0, 3);
    "coarse_dirt" => |p| p.earth(hx(0x74583E), 1.1, 11);
    "mud" => |p| p.earth(hx(0x4C4038), 0.8, 1);
    "farmland" => |p| { p.earth(hx(0x5E4430), 0.9, 2); p.over(|_, _, y, c| match y % 8 { 0 => c.scale(0.50), 1 => c.scale(0.72), 3 => c.shift(0.055, 1.0, 0.0), _ => c }) };
    "path_top" => |p| p.clods(&tones(hx(0xB4824A), 1.0), hx(0x3A2213), 4, 0.22, 0.105);
    "sand" => |p| p.drift(hx(0xDDCB98), 0.55, 7, 12);
    "red_sand" => |p| p.drift(hx(0xBE7443), 0.55, 7, 12);
    "gravel" => |p| p.scree(&[0x8E7C66, 0x76716B, 0x9A8669, 0x8E5B39, 0x7E6A54, 0x9A6A44, 0x6A645E], hx(0x54473A), 62);
    "clay" => |p| p.soil(hx(0x9BA3AE), 0.45, 0.0);
    "moss" => |p| p.crumbs(hx(0x647A35), hx(0x647A35), 0.88, 22, 0);
    "snow" => |p| p.drift(hx(0xF1F6FA), 0.36, 5, 3);
    "ice" => |p| {
        // flat panes of three blues, and cracks that have frozen again: deep ones dim, fresh ones white
        let r = tones(hx(0x9CC6EA), 0.45);
        p.paint(|p, x, y| { let v = p.nn(x + y, y, 3, 4, 1) * 0.72 + p.h(p.dash(x, y, 3, 7, 2), 0, 2) * 0.28; r.at(if v < 0.38 { 2 } else if v > 0.61 { 4 } else { 3 }) });
        p.run(3, Way { n: 3, long: 30, wide: 0.6, bend: 0.30, fork: 0.10, lean: None }, |_, _, _, c, d| if d > 0.3 { hx(0x6E9ECC) } else { c });
        p.run(4, Way { n: 2, long: 26, wide: 0.45, bend: 0.55, fork: 0.14, lean: None }, |_, _, _, c, d| if d > 0.25 { hx(0xF2FAFF) } else { c });
        for q in &mut p.c.px { q[3] = 215 }
    };
    "packed_ice" => |p| p.crag(hx(0x92B8E2), 0.70, 3, 6, 0.40);
    "water" => |p| { p.drift(hx(0xBAC5D1), 0.72, 8, 0); for q in &mut p.c.px { q[3] = 150 } };
    "ichor" => |p| p.each(|p, x, y| { let v = p.nn(x, y, 3, 7, 1) * 0.64 + p.h(p.dash(x, y, 3, 8, 2), 0, 2) * 0.36; let c = hx([0x2A080E, 0x3E0E16, 0x58141E, 0x741A24, 0x8E222A][((v * 7.0 - 1.0) as i32).clamp(0, 4) as usize]); [c.0, c.1, c.2, 235] });
    "lava" => |p| p.each(|p, x, y| {
        // it runs under a skin that is always tearing: plates of crust, and the light between them
        let (e, id, ox, oy) = p.cell(x, y, 3, 0.15);
        let v = p.n(x, y, 5, 1) * 0.55 + p.n(x, y, 11, 2) * 0.30 + p.h(x / 2, y / 2, 3) * 0.15;
        let ragged = 0.16 + 0.22 * p.n(x, y, 9, 4) + 0.08 * p.h(x / 2, y / 2, 5);
        if id > 0.30 && e > ragged {
            return ramp(hx(0x4E2018), 0.048, 0.4).at((3.4 - (ox + oy) * 2.2 + (p.h(x / 2, y / 2, 6) - 0.5) * 2.4 - if e < ragged + 0.07 { 1.2 } else { 0.0 }) as i32).a(255);
        }
        hx([0xB82E0A, 0xDC4A10, 0xF26A1A, 0xFB8E28, 0xFFB63E, 0xFFD868][((v * 9.0 - 2.2) as i32).clamp(0, 5) as usize]).a(GLOW)
    });
    // ---- rock
    "stone" => |p| p.crag(hx(0x7F8084), 0.80, 3, 5, 0.45);
    "deepstone" => |p| p.crag(hx(0x464953), 0.85, 3, 6, 0.55);
    "granite" => |p| {
        // three minerals, in chips of some texels: dark, pale, and the pink they lie in
        p.crag(hx(0x9C7466), 0.40, 3, 4, 0.35);
        let (a, b) = (tones(hx(0x5A4644), 0.8), tones(hx(0xC8A294), 0.7));
        p.over(|p, x, y, c| { let (e, id, ox, oy) = p.cell(x, y, 8, 0.7); let t = if ox + oy < 0.0 { 4 } else { 2 }; if e < 0.16 { c } else if id < 0.20 { a.at(t) } else if id > 0.76 { b.at(t) } else { c } })
    };
    "basalt" => |p| { let r = ramp(hx(0x47454A), 0.055, 0.2); p.paint(|p, x, y| { let l = wrap(x + (p.h(0, y / 11, 3) * 2.0) as i32) % 8; r.at(([0, 5, 4, 3, 3, 2, 2, 1][l as usize]) + (p.n(x, y, 7, 1) > 0.6) as i32 - (y % 16 == (x / 8) * 5 % 16) as i32 * 2) }) };
    "limestone" => |p| p.crag(hx(0xBAAE90), 0.55, 3, 6, 0.42);
    "sandstone" => |p| p.beds(&[tones(hx(0xD8C492), 0.75)], &[5, 4, 7, 3, 6, 4, 3], 2.0, 0.5);
    "red_sandstone" => |p| p.beds(&[tones(hx(0xB86C3E), 0.85)], &[4, 6, 3, 7, 5, 3, 4], 2.4, 0.4);
    "marble" => |p| {
        p.plaster(hx(0xE8E6E3), 0.5);
        p.run(3, Way { n: 2, long: 40, wide: 1.6, bend: 0.16, fork: 0.03, lean: Some((0.9, 0.05)) }, |p, x, y, c, d| if d + p.h(p.dash(x, y, 2, 4, 7), 0, 7) * 0.3 > 0.45 { hx(0xD3D1D4) } else { c });
        p.run(4, Way { n: 3, long: 34, wide: 0.40, bend: 0.30, fork: 0.09, lean: Some((0.9, 0.05)) }, |p, x, y, c, d| if d > 0.25 { if p.h(x / 2, y / 2, 5) < 0.6 { hx(0x8E8C98) } else { hx(0xB2B0B8) } } else { c });
    };
    "black_marble" => |p| {
        p.plaster(hx(0x2A292F), 0.9);
        p.run(3, Way { n: 2, long: 36, wide: 1.3, bend: 0.2, fork: 0.04, lean: Some((2.3, 0.05)) }, |p, x, y, c, d| if d + p.h(p.dash(x, y, 2, 4, 7), 0, 7) * 0.3 > 0.45 { hx(0x3C3A43) } else { c });
        p.run(17, Way { n: 3, long: 30, wide: 0.35, bend: 0.22, fork: 0.10, lean: Some((2.3, 0.08)) }, |p, x, y, c, d| if d > 0.25 { hx(if p.h(x / 3, y / 3, 5) < 0.55 { 0xC9BEA4 } else { 0x7E7668 }) } else { c });
    };
    "chalk" => |p| p.crag(hx(0xE2DFD4), 0.40, 3, 5, 0.34);
    "cobble" => |p| p.cobble(hx(0x86868A), hx(0x55555A), 4);
    "mossy_cobble" => |p| { p.cobble(hx(0x85877F), hx(0x4A5246), 4); p.mossed(0.40, |p, x, y| 1.0 - (p.cell(x, y, 4, 0.40).0 * 4.0).min(1.0)) };
    "deep_cobble" => |p| p.cobble(hx(0x565862), hx(0x2F3038), 4);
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
        p.crag(hx(0x4C464A), 0.8, 3, 5, 0.55);
        p.run(6, Way { n: 3, long: 24, wide: 1.9, bend: 0.40, fork: 0.10, lean: None }, |p, x, y, c, d| if d > 0.72 { hx(if p.h(x / 2, y, 7) < 0.35 { 0xC23A3E } else { 0x8E262E }) } else if d > 0.34 { hx(if p.h(x / 2, y / 2, 8) < 0.35 { 0xB8A07C } else { 0xDCC8A4 }) } else if d > 0.12 { hx(0x42201F) } else { c });
    };
    "crystal" => |p| p.gems(hx(0x9A6AD8), 4, 0.2);
    // ---- brick and dressed stone
    "stone_brick" => |p| p.ashlar(hx(0x8A8A8C), hx(0x5C5C60), 16);
    "mossy_brick" => |p| { p.ashlar(hx(0x84877E), hx(0x4E5449), 16); p.mossed(0.37, |_, _, y| { let l = y % 16; if l >= 14 { 1.0 } else { (l as f32 - 7.0).max(0.0) / 11.0 } }) };
    "cracked_brick" => |p| { p.ashlar(hx(0x828284), hx(0x545458), 16); p.run(8, Way { n: 3, long: 26, wide: 0.45, bend: 0.65, fork: 0.12, lean: None }, |_, _, _, c, d| if d > 0.3 { hx(0x26262A) } else { c }) };
    "gothic_brick" => |p| p.ashlar(hx(0x5E6069), hx(0x34353D), 11);
    "gothic_trim" => |p| { p.ashlar(hx(0x777A84), hx(0x41434C), 32); p.over(|_, x, y, c| { let e = x.min(31 - x).min(y).min(31 - y); if e == 4 { c.scale(0.6) } else if e == 5 { c.shift(0.08, 1.0, 0.0) } else { c } }) };
    "marble_brick" => |p| p.ashlar(hx(0xE4E0DA), hx(0xB6B0A8), 16);
    "limestone_brick" => |p| p.ashlar(hx(0xD2C6A6), hx(0xA0957A), 11);
    "sandstone_brick" => |p| p.ashlar(hx(0xDCC68E), hx(0xA88E5C), 11);
    "sandstone_glyph" => |p| {
        p.ashlar(hx(0xDCC68E), hx(0xA88E5C), 32);
        // signs cut into it: dark in the cut, light on its lower lip
        let on = p.draft(|p, x, y| { let (gx, gy) = (x / 8, y / 8); let (lx, ly) = (x % 8, y % 8); let k = p.h(gx, gy, 3); ((1..7).contains(&lx) && (1..7).contains(&ly) && match (k * 5.0) as i32 { 0 => lx == 3 || (ly == 2 && lx < 6), 1 => (lx - 3).abs() + (ly - 3).abs() == 2, 2 => ly % 2 == 1 && lx > 1, 3 => lx == ly || lx == 6 - ly, _ => (lx == 2 || lx == 5) && ly > 1 }) as i32 });
        p.over(|_, x, y, c| if on.at(x, y) == 1 { hx(0x7A5E34) } else if on.at(x - 1, y - 1) == 1 { hx(0xF2E2B4) } else { c })
    };
    "bone_brick" => |p| p.ashlar(hx(0xDDD2B8), hx(0x9A8A70), 16);
    "red_brick" => |p| p.bond(hx(0x9C4A38), hx(MORTAR), 1.0);
    "dark_brick" => |p| p.bond(hx(0x5C3630), hx(0x6E6660), 0.9);
    "brown_brick" => |p| p.bond(hx(0x7A5646), hx(0xB0A492), 0.8);
    "white_brick" => |p| p.bond(hx(0xDCD6CC), hx(0xB4ADA2), 0.5);
    "yellow_brick" => |p| p.bond(hx(0xD2B26A), hx(0xA89468), 0.6);
    "blue_brick" => |p| p.bond(hx(0x4E72A8), hx(0x8492A8), 0.6);
    "black_brick" => |p| p.bond(hx(0x2E2E35), hx(0x1C1C21), 0.7);
    "stone_trim" => |p| { p.plaster(hx(0xCFC8BA), 0.8); p.over(|_, _, y, c| match y { 0 => c.shift(0.09, 1.0, 0.0), 1 => c.shift(0.05, 1.0, 0.0), 6 | 22 => c.scale(0.56), 7 | 23 => c.shift(0.07, 1.0, 0.0), 5 | 21 | 29 => c.scale(0.88), 30 => c.scale(0.70), 31 => c.scale(0.48), _ => c }) };
    "column" => |p| { p.plaster(hx(0xDAD3C6), 0.6); p.over(|_, x, _, c| match x % 8 { 0 => c.scale(0.55), 1 => c.scale(0.80), 3 => c.shift(0.07, 1.0, 0.0), 4 => c.shift(0.04, 1.0, 0.0), 6 => c.scale(0.92), 7 => c.scale(0.76), _ => c }) };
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
        let r = tones(hx(0x7A5236), 0.95);
        p.over(|p, x, y, c| {
            if y < 17 { return c }
            // a line of paint above the rail, the rail, and panels under it
            if y == 17 { return hx(0xA8785A) }
            if y == 18 { return c }
            let g = p.streak(x, y, 6, 0.24, 0.14);
            if y < 22 { return r.at([5, 3 + g, 0][(y - 19) as usize]) }
            let (lx, v) = (x % 16, y - 22);
            if lx == 0 { return r.at(0) }
            // sunk in: dark under the upper edge, light on the lower one
            if !((3..13).contains(&lx) && (2..8).contains(&v)) { return r.at(if lx == 1 { 5 } else if lx == 15 || v == 9 { 2 } else { 3 + g }) }
            r.at(if lx == 3 || v == 2 { 0 } else if lx == 12 || v == 7 { 5 } else { 2 + g.min(0) })
        })
    };
    "frame_plain" => |p| timber(p, 0, 3);
    "frame_cross" => |p| timber(p, 1, 3);
    "frame_diag" => |p| timber(p, 2, 3);
    "shoji" => |p| { let (w, r) = (tones(hx(0x4A3326), 1.0), tones(hx(0xEFE5CE), 0.35)); p.each(|p, x, y| { let (lx, ly) = (x % 8, y % 8); if lx == 0 || ly == 0 || x == 31 || y == 31 { w.at(if x == 0 || y == 0 { 5 } else { 3 }).a(255) } else { r.at(if lx == 1 || ly == 1 { 1 } else { 3 + p.streak(y, x, 1, 0.12, 0.12) }).a(GLOW) } }) };
    "red_lacquer" => |p| {
        // coat upon coat, rubbed down between: hardly any grain, a sheen along it, and at the joint a dark line
        let r = tones(hx(0xAE302A), 0.70);
        p.paint(|p, x, y| {
            let (l, v) = (y % 16, p.h(p.dash(x, y, 4, 9, 1), 0, 2));
            r.at(match l { 15 => 0, 0 => 5, 14 => 1, 13 if v < 0.6 => 2, 3 if v < 0.75 => 5, 4 if v < 0.8 => 4, _ => 3 + if v < 0.10 { -1 } else { 0 } })
        })
    };
    // ---- concrete and city
    "concrete" => |p| p.plaster(hx(0xA6A8AA), 1.1);
    "concrete_dark" => |p| p.plaster(hx(0x4C4F55), 1.2);
    "concrete_white" => |p| p.plaster(hx(0xE2E4E6), 0.6);
    "concrete_panel" => |p| { p.plaster(hx(0xB6B8BA), 0.9); p.over(|_, x, y, c| if x == 0 || y == 0 { c.scale(0.45) } else if x == 31 || y == 31 { c.scale(0.80) } else if (x == 6 || x == 25) && (y == 6 || y == 25) { c.scale(0.42) } else if (x == 7 || x == 26) && (y == 7 || y == 26) || y == 1 || x == 1 { c.shift(0.07, 1.0, 0.0) } else { c }) };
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
    "tactile" => |p| { p.plaster(hx(0xD9B02E), 0.7); p.over(|_, x, y, c| match (x % 8, y % 32) { (_, 0) => c.scale(0.50), (1, _) => c.shift(0.10, 1.0, 0.0), (2, _) => c.shift(0.05, 1.0, 0.0), (4, _) => c.scale(0.56), (3, _) => c.scale(0.88), _ => c }) };
    "curb" => |p| { p.plaster(hx(0x9C9EA2), 1.0); p.over(|_, x, y, c| if x == 0 || y == 31 { c.scale(0.45) } else if y == 0 { c.shift(0.10, 1.0, 0.0) } else if y == 1 || x == 1 { c.shift(0.05, 1.0, 0.0) } else if x == 31 || y == 30 { c.scale(0.74) } else { c }) };
    "plaza" => |p| { p.tiles(hx(0xCDBFA2), hx(0x978A70), 16, 0.8, false); let r = tones(hx(0x9A5E48), 0.9); p.over(|_, x, y, c| { let (a, b) = (x % 16 - 7, y % 16 - 7); let d = a.abs() + b.abs(); if d == 4 { r.at(0) } else if d == 3 { r.at(if a + b < 0 { 5 } else { 2 }) } else if d < 3 { r.at(3) } else { c } }) };
    // ---- interior floors
    "tile_check" => |p| {
        let r = [tones(hx(0x2A2A30), 1.0), tones(hx(0xE6E0D4), 0.62)];
        p.paint(|p, x, y| {
            let (a, b, r) = (x % 16, y % 16, &r[((x / 16 + y / 16) % 2) as usize]);
            if a == 15 || b == 15 { hx(0x54504A) } else { r.at(if a == 0 || b == 0 { 5 } else if a == 14 || b == 14 { 2 } else { 3 + p.streak(x, y, 1, 0.09, 0.08) }) }
        })
    };
    "tile_white" => |p| p.tiles(hx(0xE8EDEE), hx(0xAEB8BC), 8, 0.4, true);
    "tile_teal" => |p| p.tiles(hx(0x4FA6A0), hx(0x2E6A68), 8, 0.7, true);
    "tile_mosaic" => |p| { let cs = [0xB2483A, 0xD8A84A, 0xE8D8B4, 0x7E3A34].map(|c| tones(hx(c), 0.8)); p.paint(|p, x, y| { let (a, b) = (x % 4, y % 4); if a == 3 || b == 3 { return hx(0xA8957A) } let d = (x / 4 + y / 4) % 4; cs[((d + (p.h(x / 4, y / 4, 1) * 1.3) as i32) % 4) as usize].at(match a + b { 0 => 4, 4 => 2, _ => 3 }) }) };
    "terrazzo" => |p| {
        // chips of marble in it, ground flat: no light on them, no shade
        let r = tones(hx(0xDAD6CC), 0.30);
        p.paint(|p, x, y| r.at(3 + p.streak(x, y, 1, 0.06, 0.06)));
        p.chips(30, &[0xA89C8C, 0x8E979A, 0xB8805E, 0xF2EFE8, 0x6E6A66]);
    };
    "parquet" => |p| {
        let r = tones(hx(0xB98A54), 0.85);
        p.paint(|p, x, y| {
            let (gx, gy) = (x / 16, y / 16);
            // two boards one way, two the other
            let v = (gx + gy) % 2 == 0;
            let (a, b) = if v { (x % 16, y % 16) } else { (y % 16, x % 16) };
            if a % 8 == 7 || b == 15 { return r.at(0) }
            let own = ((p.h(gx * 2 + a / 8, gy, 1) - 0.5) * 2.8).round() as i32;
            let g = if v { p.streak(y, x, 2, 0.26, 0.16) } else { p.streak(x, y, 2, 0.26, 0.16) };
            r.at((3 + own + if a % 8 == 0 || b == 0 { 1 } else if a % 8 == 6 || b == 14 { -1 } else { g }).max(1))
        })
    };
    "tatami" => |p| { let (r, e) = (tones(hx(0xB9AE6E), 0.60), tones(hx(0x2F4A3A), 1.0)); p.paint(|p, x, y| match x { 0 | 31 => e.at(if y % 4 == 0 { 5 } else { 3 }), 1 | 30 => e.at(if y % 4 == 2 { 5 } else { 2 }), 2 => r.at(1), _ => r.at(if y % 2 == 0 { 4 } else { 2 } + p.streak(x, y, 1, 0.22, 0.10)) }) };
    "carpet_red" => |p| p.carpet(hx(0x8E2A30), hx(0x5E1A24), hx(0xC8983E));
    "carpet_blue" => |p| p.carpet(hx(0x2E4A7A), hx(0x1C2E54), hx(0xC8B06A));
    "carpet_brown" => |p| p.carpet(hx(0x6E3A2E), hx(0x4A2622), hx(0x8E5A3E));
    "carpet_office" => |p| { let r = tones(hx(0x5A6270), 0.55); p.paint(|p, x, y| r.at(3 + p.streak(y, x, 1, 0.22, 0.16))) };
    // ---- wood
    "oak_planks" => |p| p.planks(hx(0xB08A54), 4, 0.8);
    "birch_planks" => |p| p.planks(hx(0xD8C290), 4, 0.6);
    "spruce_planks" => |p| p.planks(hx(0x7C5838), 4, 0.8);
    "dark_planks" => |p| p.planks(hx(0x4A3122), 4, 0.9);
    "cherry_planks" => |p| p.planks(hx(0xC28274), 4, 0.6);
    "grey_planks" => |p| p.planks(hx(0x8C867C), 4, 1.2);
    "teak_planks" => |p| p.planks(hx(0x94603A), 4, 0.8);
    "oak_log" => |p| { p.bark(hx(0x70513B), hx(0x3E2C22), 1.0); p.specks(4, hx(0x7E8C50)) };
    "birch_log" => |p| {
        // paper-white, in thin sheets that end somewhere, with short slits lying across it and here and there an eye
        let r = tones(hx(0xDEDACE), 0.62);
        p.paint(|p, x, y| r.at(3 + p.stroke(x, y, 9, 0.16)));
        let s = p.s;
        for i in 0..21 {
            let (x, y, w) = ((hash01(s, &[i, 1]) * 32.0) as i32, (hash01(s, &[i, 2]) * 32.0) as i32, 2 + (hash01(s, &[i, 3]) * 5.0) as i32);
            for d in 0..w {
                p.c.set(wrap(x + d), y, hx(if w > 3 && (d == 0 || d == w - 1) { 0x857C70 } else { 0x3E3732 }));
            }
            // the skin curls up under it
            for d in 1..w {
                p.c.set(wrap(x + d), wrap(y + 1), r.at(if d == 1 { 5 } else { 2 }));
            }
        }
        // where a twig has been
        for (dy, a, b) in [(-1, 1, 3), (0, 0, 4), (1, 1, 3)] {
            for dx in a..=b { p.c.set(17 + dx, 21 + dy, hx(if dy == 0 && (1..4).contains(&dx) { 0x2E2825 } else if dy < 0 { 0x5A5148 } else { 0x857C70 })); }
        }
    };
    "spruce_log" => |p| p.bark(hx(0x6A4E36), hx(0x38281C), 1.0);
    "dark_log" => |p| p.bark(hx(0x5C4638), hx(0x30241C), 1.0);
    "cherry_log" => |p| p.bark(hx(0x76484A), hx(0x42262A), 0.8);
    "palm_log" => |p| {
        // rings where leaves have been, ragged, one above another, and fibres down between them
        let r = tones(hx(0xA08256), 1.0);
        p.paint(|p, x, y| {
            let yy = wrap(y + (p.h(x / 3, 0, 7) * 3.0) as i32);
            let k = p.h(x, yy / 8, 1);
            r.at(match yy % 8 { 7 => 0, 0 => 5, 1 => 4, 6 => 2, _ => 3 } + if yy % 8 == 7 { 0 } else if k < 0.24 { -1 } else if k > 0.84 { 1 } else { 0 })
        })
    };
    "dead_log" => |p| p.bark(hx(0x7F766D), hx(0x4E4640), 1.2);
    "log_top" => |p| p.rings(hx(0xB6864A), hx(0x5C4430));
    "dark_top" => |p| p.rings(hx(0x80552E), hx(0x3A2A20));
    "beam" => |p| { p.bark(hx(0x5E4028), hx(0x34221A), 0.5); };
    "door_oak" => |p| p.door(hx(0xB0844F), 1, false);
    "door_dark" => |p| p.door(hx(0x4E3424), 2, false);
    "door_red" => |p| p.door(hx(0x972F2A), 1, false);
    "door_green" => |p| p.door(hx(0x427057), 1, false);
    "panel_oak" => |p| p.panel(hx(0x9C7244), 1, 1);
    "panel_dark" => |p| p.panel(hx(0x5A3A28), 1, 1);
    "panel_white" => |p| p.panel(hx(0xDAD5CB), 1, 1);
    // ---- roofs
    "roof_red" => |p| p.clay_tile(hx(0xB04430), 1.0);
    "roof_rust" => |p| { p.clay_tile(hx(0x8E4C34), 1.3); p.specks(3, hx(0x6E7440)) };
    "roof_brown" => |p| p.shingle(hx(0x7A5236), 8, 11, false);
    "roof_slate" => |p| p.slates(hx(0x565C68));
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
    "rust_heavy" => |p| { p.metal(hx(0x74665C), true, 16); p.rusted(0.86); p.over(|_, x, y, c| match (x % 16, y % 16) { (15, _) | (_, 15) => hx(0x2A140C), (0, _) | (_, 0) => c.shift(0.07, 1.0, 0.0), (14, _) | (_, 14) => c.scale(0.72), _ => c }) };
    "copper" => |p| p.metal(hx(0xCC7B51), true, 16);
    "verdigris" => |p| {
        // green all over in the end; copper shows where hands and rain have rubbed: along the edges of the plates
        p.metal(hx(0x68B89C), true, 16);
        p.over(|p, x, y, c| {
            let g = p.stroke(y, x, 7, 0.30);
            let e = (x % 16).min(14 - x % 16).min(y % 16).min(14 - y % 16);
            if e == 0 && p.h(x / 3, y / 3, 8) < 0.42 { hx(0xB06A3C).scale(if y % 16 == 0 || x % 16 == 0 { 1.12 } else { 0.72 }) } else if e == 1 && p.h(x / 3, y / 3, 8) < 0.16 { hx(0x9A5A34) } else if g < 0 { c.mix(hx(0x2E7464), 0.45) } else if g > 0 { c.mix(hx(0xA6E0C8), 0.35) } else { c }
        });
    };
    "brass" => |p| p.metal(hx(0xD6AB4F), true, 16);
    "gold" => |p| p.metal(hx(0xF0C23A), false, 16);
    "grate" => |p| p.grate(hx(0x5E646E), 8);
    "bars" => |p| p.each(|_, x, y| { let l = x % 8; let r = tones(hx(0x6E747E), 1.2); if (3..5).contains(&l) { r.at(if l == 3 { if y % 16 == 2 { 2 } else { 5 } } else { 1 }).a(255) } else if y % 16 < 2 { r.at(if y % 16 == 0 { 4 } else { 1 }).a(255) } else { [0; 4] } });
    "vent" => |p| { p.metal(hx(0x8A9098), true, 32); let r = tones(hx(0x8A9098), 1.15); p.over(|_, x, y, c| { let (u, v) = (x - 6, y - 6); if !(-1..20).contains(&u) || !(-1..20).contains(&v) { c } else if u < 0 || v < 0 { r.at(1) } else if u > 18 || v > 18 { r.at(5) } else { r.at([5, 3, 0, 0][(v % 4) as usize]) } }) };
    "pipes" => |p| { let r = tones(hx(0x7C828A), 1.15); p.paint(|p, x, y| { let (l, k) = (x % 11, y % 16); if l > 8 { return r.at(0).scale(0.55) } let t = [2, 4, 5, 4, 3, 3, 2, 1, 0][l as usize]; if k == 0 { r.at(t + 1) } else if k == 3 { r.at(0) } else if k < 3 { r.at((t - 1).max(0)) } else { r.at((t + if l < 7 { p.stroke(y, x, 1, 0.10) } else { 0 }).max(0)) } }) };
    "circuit" => |p| p.each(|p, x, y| { let (gx, gy) = (x / 8, y / 8); let (lx, ly) = (x % 8, y % 8); let k = p.h(gx, gy, 1); let on = if k < 0.4 { lx == 3 } else if k < 0.7 { ly == 3 } else { (lx == 3 && ly >= 3) || (ly == 3 && lx >= 3) }; if on { hx(0x3EE8D0).a(GLOW) } else { hx(if p.fleck(x, y, 2, 0.14) > 0 { 0x26303A } else if lx == 7 || ly == 7 { 0x11161C } else { 0x1A2028 }).a(255) } });
    "hazard" => |p| { let (g, k) = (tones(hx(0xE4B024), 0.9), tones(hx(0x26262C), 1.0)); p.paint(|p, x, y| { let l = (x + y) % 16; let r = if l < 8 { &g } else { &k }; r.at(match l % 8 { 0 => 4, 7 => 2, _ => 3 } + p.fleck(x, y, 1, 0.10)) }) };
    "chain" => |p| p.each(|_, x, y| { let r = tones(hx(0x7C828C), 1.25); let l = y % 8; let side = (13..19).contains(&x); let hole = (15..17).contains(&x) && (2..5).contains(&l); if side && !hole && l < 7 && !((x == 13 || x == 18) && (l == 0 || l == 6)) { r.at(if l == 0 { 6 } else if l == 6 { 1 } else if x < 15 { if x == 13 { 4 } else { 5 } } else if x == 18 { 1 } else { 3 }).a(255) } else if (15..17).contains(&x) && !hole { r.at(if x == 15 { 3 } else { 0 }).a(255) } else { [0; 4] } });
    // ---- glass and light
    "glass" => |p| p.glass(hx(0xD6E2E6), 1, 1, hx(0xC8E2EE), 46, 1);
    "glass_pane" => |p| p.glass(hx(0xE8E4DA), 2, 2, hx(0xB6D6E6), 56, 2);
    "glass_dark" => |p| p.glass(hx(0x2A3038), 1, 1, hx(0x35506A), 190, 2);
    "glass_curtain" => |p| p.glass(hx(0x8A97A4), 2, 1, hx(0x4A7CA4), 205, 1);
    "glass_lattice" => |p| p.each(|_, x, y| { let e = x.min(y).min(31 - x).min(31 - y); if e < 2 { hx(if e == 0 && x.min(y) == 0 { 0x5E606A } else { 0x33343A }).a(255) } else if (x + y) % 8 == 0 || (x - y).rem_euclid(8) == 0 { hx(0x3A3A40).a(255) } else if (x + y) % 8 == 1 && (x - y).rem_euclid(8) < 4 { hx(0xE6F4E4).a(120) } else { hx(0xC2D8C0).a(84) } });
    "glass_stained" => |p| { let cs = [0xB0283A, 0x2A52A8, 0xD8A62C, 0x2E8A54, 0x7A3AA0].map(|c| tones(hx(c), 0.9)); let ids = p.strewn(5, 0.3, 0.12); p.each(|p, x, y| { let id = ids.at(x, y); if id < 0 { hx(0x1A1A20).a(255) } else { cs[(p.h(id, 0, 1) * 5.0) as usize % 5].at(3 + ids.edge(x, y, 1) + p.fleck(x, y, 2, 0.10)).a(196) } }) };
    "lamp_white" => |p| p.lamp(hx(0xFFF6DC), hx(0xC8C4B8), 32);
    "lamp_warm" => |p| p.lamp(hx(0xFFC978), hx(0x5A4028), 32);
    "lamp_tube" => |p| { let r = tones(hx(0xB2B6BA), 0.9); p.each(|_, x, y| if (11..21).contains(&y) && (3..29).contains(&x) { hx(if y == 20 { 0xD8E6F0 } else { 0xF6FBFF }).a(GLOW) } else if (10..22).contains(&y) && (1..31).contains(&x) { r.at(if x < 3 || x > 28 { 1 } else if y == 10 { 0 } else { 5 }).a(255) } else { r.at(match y { 0 => 5, 31 => 1, _ => 3 }).a(255) }) };
    "lamp_street" => |p| p.lamp(hx(0xFFF2D2), hx(0x30343C), 32);
    "ember" => |p| { let k = tones(hx(0x3E201A), 1.1); let ids = p.strewn(6, 0.3, 0.17); p.each(|p, x, y| { let id = ids.at(x, y); if id < 0 || p.h(id, 1, 2) < 0.24 { let v = p.n(x, y, 7, 1); hx(if v > 0.62 { 0xFFE08A } else if v > 0.44 { 0xFFB044 } else { 0xF47A22 }).a(GLOW) } else { k.at((3 + ids.edge(x, y, 1) + p.fleck(x, y, 3, 0.3)).max(1)).a(255) } }) };
    "fire" => |p| p.each(|p, x, y| { let h = p.n(x, 0, 7, 1) * 20.0 + 8.0; let d = (31 - y) as f32; if d > h || x < 3 || x > 28 { return [0; 4] } let t = d / h + (p.h(x / 2, y / 3, 2) - 0.5) * 0.24; hx(if t < 0.24 { 0xFFF2A8 } else if t < 0.46 { 0xFFD25A } else if t < 0.68 { 0xFFA034 } else if t < 0.86 { 0xF46E22 } else { 0xD8401A }).a(GLOW) });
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
    "gingham" => |p| { p.gingham(hx(0xB02A30), hx(0xF0E6D8), 4); };
    "awning_red" => |p| { let (a, b) = (coat(hx(0xB8322E), 0.80), tones(hx(0xEFE6D6), 0.55)); p.paint(|p, x, y| { let l = x % 16; let r = if l < 8 { &a } else { &b }; r.at(match l % 8 { 0 => 4, 7 => 2, _ => 3 } + p.stroke(y, x, 1, 0.10)) }) };
    "awning_indigo" => |p| { let (a, b) = (tones(hx(0x2C3F6E), 0.8), tones(hx(0xE8E4D8), 0.6)); p.paint(|p, x, y| { let (u, v) = (x % 16 - 8, y % 16 - 8); if u.pow(2) + v.pow(2) < 14 { b.at(if u + v < -3 { 4 } else if u + v > 3 { 2 } else { 3 }) } else { a.at(3 + p.fleck(x, y, 1, 0.14) - ((u - 1).pow(2) + (v - 1).pow(2) < 14) as i32 * 2) } }) };
    "awning_ochre" => |p| { let (a, b) = (coat(hx(0xC08A34), 0.80), tones(hx(0x5E3A2A), 0.55)); p.paint(|p, x, y| { let l = x % 16; let r = if l < 8 { &a } else { &b }; r.at(match l % 8 { 0 => 4, 7 => 2, _ => 3 } + p.stroke(y, x, 1, 0.10)) }) };
    "awning_green" => |p| { let (a, b) = (coat(hx(0x3E7A4E), 0.80), tones(hx(0xEFE6D6), 0.55)); p.paint(|p, x, y| { let l = x % 16; let r = if l < 8 { &a } else { &b }; r.at(match l % 8 { 0 => 4, 7 => 2, _ => 3 } + p.stroke(y, x, 1, 0.10)) }) };
    "sluice" => |p| {
        let (w, i, rust) = (tones(hx(0x86603C), 1.0), tones(hx(0x565C68), 1.2), tones(hx(0x8A4A28), 1.0));
        p.paint(|p, x, y| {
            let l = x % 8;
            // iron straps, bolted, weeping rust
            let s = if (4..=8).contains(&y) { y - 4 } else if (23..=27).contains(&y) { y - 23 } else { -1 };
            if s >= 0 { return i.at(match (l, s) { (3, 1) => 6, (3 | 4, 1 | 2) => 4, (3..=5, 3) | (5, 1..=3) => 1, _ => [5, 3, 3, 2, 0][s as usize] }) }
            if y == 9 || y == 28 { return w.at(0) }
            let k = p.h(x / 8, 0, 3);
            let t = match l { 7 => 0, 0 => 5, 6 => 2, _ => 3 + if k < 0.3 { -1 } else if k > 0.75 { 1 } else { 0 } + p.stroke(y, x, 7, 0.32) };
            let weep = (l == 3 || l == 4) && ((9..=15).contains(&y) && p.h(x, 1, 9) > 0.3 || y > 28 && p.h(x, 2, 9) > 0.3);
            if weep { rust.at(if l == 3 { 3 } else { 2 }) } else { w.at(t.max((l != 7) as i32)) }
        });
    };
    "fur" => |p| { let r = tones(hx(0xDADADA), 0.62); p.paint(|p, x, y| { let l = wrap(y + (p.h(x, 0, 5) * 32.0) as i32) % 8; let k = p.h(x, wrap(y + (p.h(x, 0, 5) * 32.0) as i32) / 8, 11); r.at(match l { 0 => 2, 6 => 4, 7 => 5, _ => 3 } - (k < 0.22) as i32) }) };
    "fleece" => |p| { let r = tones(hx(0xE8E8E8), 0.55); let ids = p.strewn(6, 0.0, 0.09); p.paint(|p, x, y| { let id = ids.at(x, y); if id < 0 { return r.at(2) } let (_, _, ox, oy) = p.cell(x, y, 6, 0.0); let d = ox.hypot(oy); r.at(if (0.16..0.34).contains(&d) && ox < 0.12 { 2 } else { 3 + ids.edge(x, y, 1).max(0) * 2 - (ids.edge(x, y, 1) < 0) as i32 }) }) };
    "plume" => |p| { p.scales(&[hx(0xE7E7E7)], |_, _, _| 0); p.over(|_, x, y, c| c.mix(hx(0xE0E0E0), if (x + y / 8 * 4) % 8 == 3 && y % 8 > 2 { 0.10 } else { 0.42 })) };
    "leather" => |p| { let r = tones(hx(0x7E4E30), 0.72); let ids = p.strewn(9, 0.0, 0.09); p.paint(|p, x, y| { let id = ids.at(x, y); r.at(if id < 0 { 2 } else { 3 + (ids.at(x - 1, y) < 0 && p.h(id, 0, 1) > 0.45) as i32 }) }); p.run(5, Way { n: 2, long: 15, wide: 0.3, bend: 0.4, fork: 0.1, lean: None }, |_, _, _, c, d| if d > 0.3 { r.at(1) } else { c }) };
    "wax" => |p| { let r = tones(hx(0xF0E2B8), 0.45); p.paint(|p, x, y| r.at(3 + p.stroke(y, x, 1, 0.16))) };
    "wool" => |p| { let r = tones(hx(0xDEDEDE), 0.62); let ids = p.strewn(8, 0.0, 0.10); p.paint(|p, x, y| { let id = ids.at(x, y); r.at(if id < 0 { 2 - (p.h(x, y, 2) < 0.2) as i32 } else { (3 + ids.edge(x, y, 1)).clamp(3, 5) }) }) };
    // ---- goods and faces for props
    "books" => |p| books(p);
    "paper" => |p| { p.sheet(hx(0xEDE3C8)); p.over(|p, x, y, c| if y % 4 == 2 && x > 3 && x < 4 + (p.h(y / 4, 0, 1) * 24.0) as i32 + 2 && p.h(x / 3, y, 5) > 0.14 { hx(0x5A4E42) } else { c }) };
    "map" => |p| { p.sheet(hx(0xDDC898)); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 2); let (land, sea) = (p.worn(x, y), (y % 4 == 1 && p.h(x / 3, y, 6) > 0.45) as i32); if v > 0.58 { hx(0x76984E).scale(land) } else if (v - 0.58).abs() < 0.03 { hx(0x4A3626) } else if v < 0.32 { if sea == 1 { hx(0x5A86A0) } else { hx(0x7CA4BA) } } else { c } }) };
    "menu" => |p| {
        p.sheet(hx(0x24342E));
        let r = tones(hx(0x8A6238), 1.1);
        p.over(|p, x, y, c| {
            if let Some(k) = rail(x, y, 2) { return r.at(k) }
            if x == 2 || y == 2 { return c.scale(0.55) }
            if y % 5 == 3 && (5..9 + (p.h(y, 0, 1) * 17.0) as i32).contains(&x) && p.h(x / 3, y, 4) > 0.12 { hx(0xE6E2D6) } else { c }
        })
    };
    "sign" => |p| { p.planks(hx(0xB08A54), 2, 0.5); let r = tones(hx(0x6A4426), 1.1); p.over(|_, x, y, c| if let Some(k) = rail(x, y, 2) { r.at(k) } else if x == 2 || y == 2 { c.scale(0.62) } else { c }) };
    "art_land" => |p| art(p, 0);
    "art_face" => |p| art(p, 1);
    "art_abstract" => |p| art(p, 2);
    "art_sea" => |p| art(p, 3);
    "clock" => |p| {
        p.planks(hx(0x6A4426), 1, 0.3);
        let g = tones(hx(0xC89A38), 1.1);
        p.over(|p, x, y, c| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.hypot(dy);
            if d > 14.6 { return if d < 15.8 { c.scale(0.55) } else { c } }
            // brass round it, the light going over from one side to the other
            if d > 12.4 { return g.at(if (dx + dy) * if d > 13.5 { 1.0 } else { -1.0 } < 0.0 { 5 } else { 2 }) }
            let hour = (0..12).any(|k| { let (s, c) = (k as f32 * std::f32::consts::TAU / 12.0).sin_cos(); (dx - s * 10.6).hypot(dy - c * 10.6) < if k % 3 == 0 { 1.1 } else { 0.6 } });
            if hour || dx.abs() < 1.0 && (-9.0..1.0).contains(&dy) || dy.abs() < 1.0 && (-1.0..7.0).contains(&dx) { return hx(0x241E1C) }
            // (the hands throw a shadow)
            if (dx - 1.0).abs() < 1.0 && (-8.0..2.0).contains(&dy) || (dy - 1.0).abs() < 1.0 && (0.0..8.0).contains(&dx) { return hx(0xC4B89E) }
            if d > 11.4 && dx + dy < 0.0 { hx(0xCEC2A8) } else { hx(0xF0E8D6).scale(p.worn(x, y).max(0.96).min(1.0)) }
        })
    };
    "keys" => |p| { let r = tones(hx(0xCCC8BC), 0.9); p.paint(|p, x, y| { let (lx, ly) = (x % 4, y % 5); if lx == 3 || ly == 4 { return hx(0x1E2026) } let own = (p.h(x / 4, y / 5, 1) > 0.86) as i32 * 2; r.at(if ly == 3 { 1 } else if ly == 0 || lx == 0 { 5 } else if lx == 1 && ly == 1 { 2 } else { 4 } - own) }) };
    "piano" => |p| p.paint(|_, x, y| {
        let (l, k) = (x % 4, (x / 4) % 7);
        // two black, three black, and each has a light front edge
        let black = [1, 2, 4, 5, 6].contains(&k);
        if y < 20 && (black && l == 3 || l == 0 && x % 28 != 0 && black) { return hx(if y == 18 { 0x5A5A62 } else if y > 18 { 0x0C0C10 } else if l == 3 { 0x2E2E36 } else { 0x16161A }) }
        if y == 20 && (black && l == 3 || l == 0 && x % 28 != 0 && black) { return hx(0x8E887C) }
        if l == 3 { hx(0x9A948A) } else if y > 29 { hx(0xC4BCAC) } else { hx(if l == 0 { 0xFBF8F0 } else { 0xF0EADC }) }
    });
    "ceramic" => |p| { let r = tones(hx(0xECE9E4), 0.45); p.paint(|p, x, y| r.at(if (x + y) % 16 == 5 && p.h(x / 4, y / 4, 2) > 0.5 { 6 } else { 3 + p.fleck(x, y, 3, 0.12) })) };
    "terracotta" => |p| { let r = tones(hx(0xB8623A), 0.72); p.paint(|p, x, y| { let turned = p.h(0, y, 5); r.at(if p.h(x, y, 8) < 0.02 { 0 } else { 3 + if turned < 0.16 { -1 } else if turned > 0.86 { 1 } else { 0 } + p.fleck(x, y, 3, 0.26) }) }) };
    "coffee" => |p| {
        // black, with a few bubbles and the brown rim of one that has burst
        let (r, f) = (tones(hx(0x4A2814), 0.95), tones(hx(0x9A6434), 1.0));
        p.paint(|p, x, y| {
            let (_, id, ox, oy) = p.cell(x, y, 4, 0.0);
            let (d, big) = (ox.hypot(oy), 0.10 + 0.24 * p.h((id * 999.0) as i32, 0, 6));
            if id > 0.34 && d < big { if d > big - 0.09 { f.at(if ox + oy < 0.0 { 5 } else { 2 }) } else { r.at(4) } } else { r.at(3 + p.fleck(x, y, 3, 0.34)) }
        });
    };
    "tea" => |p| p.drink(hx(0xB05C1E));
    "beer" => |p| p.drink(hx(0xDE9420));
    "wine" => |p| p.drink(hx(0x641228));
    "milk" => |p| p.sheet(hx(0xF2EDE2));
    "crust" => |p| {
        // baked: a brown skin, blistered, that has torn here and there as it rose, and the pale of the loaf in the tears
        let r = tones(hx(0xBE7E34), 1.0);
        p.paint(|p, x, y| {
            let (_, id, ox, oy) = p.cell(x, y, 6, 0.0);
            let blister = id > 0.62 && ox.hypot(oy) < 0.27;
            r.at(3 + p.patch(x, y, 4, 2, 0.30) + if blister { if ox + oy < 0.0 { 2 } else { -1 } } else { p.fleck(x, y, 5, 0.34) })
        });
        let tear = p.veins(6, Way { n: 3, long: 11, wide: 1.5, bend: 0.10, fork: 0.0, lean: Some((0.75, 0.3)) });
        let on = |x: i32, y: i32| tear[(wrap(y) * N + wrap(x)) as usize] > 0.30;
        p.over(|_, x, y, c| if on(x, y) { hx(if !on(x - 1, y - 1) { 0xD0A05C } else { 0xF2D8A2 }) } else if on(x + 1, y + 1) || on(x, y + 1) { r.at(5) } else if on(x - 1, y - 1) || on(x, y - 1) { r.at(1) } else { c });
    };
    "crumb" => |p| {
        // full of holes, each dark above and light below
        let r = tones(hx(0xEAD09A), 0.95);
        let hole = |p: &P, x: i32, y: i32| { let (_, id, ox, oy) = p.cell(wrap(x), wrap(y), 8, 0.2); id > 0.34 && ox.hypot(oy) < 0.10 + 0.26 * (id - 0.34) };
        p.paint(|p, x, y| r.at(if hole(p, x, y) { if hole(p, x, y - 1) { 2 } else { 1 } } else if hole(p, x, y - 1) { 5 } else { 3 + p.fleck(x, y, 3, 0.18) }));
    };
    "cake" => |p| {
        let (i, c, s) = (tones(hx(0xF0B4C2), 0.85), tones(hx(0xF0E4CC), 0.8), tones(hx(0x8E5230), 1.0));
        p.paint(|p, x, y| {
            // icing that has run down in tongues, a sponge, cream, and more sponge
            let run = |x: i32| 9 + (p.h(wrap(x) / 3, 0, 1) * 6.0) as i32;
            let d = run(x);
            if y < d { return i.at(if y == 0 { 5 } else if y == d - 1 { 2 } else if x % 3 == 0 && y > 6 { 5 } else if x % 3 == 2 && y > 8 { 3 } else { 4 }) }
            if y < d + 2 { return s.at(y - d) }
            if (18..22).contains(&y) { return c.at([5, 4, 3, 1][(y - 18) as usize]) }
            if y == 22 { return s.at(1) }
            s.at(if p.h(x, y, 4) < 0.07 { 1 } else { 3 + p.fleck(x, y, 3, 0.34) })
        });
    };
    "cheese" => |p| {
        let r = tones(hx(0xEAB838), 0.95);
        let hole = |p: &P, x: i32, y: i32| { let (_, id, ox, oy) = p.cell(wrap(x), wrap(y), 4, 0.0); id > 0.30 && ox.hypot(oy) < 0.14 + 0.20 * id };
        p.paint(|p, x, y| if hole(p, x, y) { r.at(if !hole(p, x - 1, y - 1) { 0 } else if !hole(p, x + 1, y + 1) { 3 } else { 1 }) } else { r.at(if hole(p, x - 1, y - 1) && !hole(p, x, y) { 5 } else { 3 + p.fleck(x, y, 3, 0.16) }) });
    };
    "meat" => |p| {
        p.grain(hx(0xBC3A38), 0.95);
        // fat between the muscles, thick here and thin there, with a dark line under it
        let fat = p.veins(8, Way { n: 4, long: 24, wide: 0.95, bend: 0.22, fork: 0.05, lean: Some((0.5, 0.10)) });
        let on = |x: i32, y: i32| fat[(wrap(y) * N + wrap(x)) as usize] > 0.36;
        let f = tones(hx(0xE8C8B4), 0.8);
        p.over(|p, x, y, c| if on(x, y) { f.at(if !on(x, y - 1) { 5 } else if !on(x, y + 1) { 2 } else { 3 + p.fleck(x, y, 9, 0.3) }) } else if on(x, y - 1) { hx(0x6A1620) } else { c });
    };
    "cooked" => |p| {
        // off the grill: brown, shining with its own fat, and barred where the iron was
        let r = p.grain(hx(0x96562A), 1.0);
        p.over(|p, x, y, c| {
            let l = (x + y) % 16;
            if l < 3 { r.at([1, 0, 0][l as usize]) } else if l == 3 { r.at(4) } else if p.h(x / 2, y, 7) > 0.955 { r.at(6) } else { c }
        });
    };
    "fish" => |p| p.shingle(hx(0x8FA8B4), 4, 4, true);
    "fruit_red" => |p| p.fruit(hx(0xC41F2C));
    "fruit_green" => |p| p.fruit(hx(0x68A62C));
    "fruit_orange" => |p| p.fruit(hx(0xEA8420));
    "fruit_yellow" => |p| p.fruit(hx(0xEAC62C));
    "fruit_purple" => |p| p.fruit(hx(0x6C3488));
    "veg_leaf" => |p| p.bough(Some(hx(0x6AA034)), 4, 0.0, 3, None);
    "plastic" => |p| p.each(|p, x, y| { let v = [226, 237, 250][(p.fleck(x, y, 3, 0.10) + 1) as usize]; [v, v, v, 255] });
    "burner" => |p| {
        // four rings on a black plate: a bright rim, and the coil wound up inside it
        let (r, rim) = (tones(hx(0x34353C), 1.2), tones(hx(0x868C96), 1.1));
        p.paint(|p, x, y| {
            let (u, v) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5);
            let (d, lit) = (u.hypot(v), if u + v < -1.5 { 1 } else if u + v > 1.5 { -1 } else { 0 });
            if d > 7.4 { r.at(2 + p.fleck(x, y, 3, 0.2)) } else if d > 6.3 { rim.at(3 + lit * 2) } else if d > 5.4 || (2.5..3.4).contains(&d) { hx(0x0E0E12) } else if d < 1.3 { rim.at(3 + lit) } else { r.at(4 + lit) }
        });
    };
    "dial" => |p| {
        p.metal(hx(0x9AA0A8), false, 0);
        let r = tones(hx(0x868C96), 1.1);
        p.over(|p, x, y, c| {
            let (u, v) = ((x % 11) as f32 - 5.0, y as f32 - 10.0);
            let d = u.hypot(v);
            if d > 5.2 || x > 32 { return if d < 6.2 && u + v > 0.0 { c.scale(0.62) } else { c } }
            if d > 4.2 { return r.at(if u + v < 0.0 { 6 } else { 1 }) }
            // a hand on each, and none points where the next one does
            let a = -2.2 + p.h(x / 11, 0, 7) * 4.4;
            let (s, k) = a.sin_cos();
            if (u * k + v * s).abs() < 0.6 && u * s - v * k > -0.4 && d < 3.6 { return hx(0xE8402E) }
            if d > 3.1 && (v < 1.6) && (u as i32 + v as i32).rem_euclid(2) == 0 { return hx(0xE4E6E8) }
            hx(0x1C1E24)
        });
    };
    "coin" => |p| {
        // a heap of them, each with a raised rim and something struck on it
        let r = tones(hx(0xE4B434), 1.15);
        p.paint(|p, x, y| {
            let row = y / 8;
            let xx = wrap(x + row % 2 * 4);
            let (u, v) = ((xx % 8) as f32 - 3.5, (y % 8) as f32 - 3.5);
            let (d, lit) = (u.hypot(v), u + v < 0.0);
            if d > 4.1 { r.at(if p.h(x, y, 2) < 0.4 { 1 } else { 0 }) } else if d > 3.0 { r.at(if lit { 6 } else { 1 }) } else if d > 2.2 { r.at(if lit { 2 } else { 4 }) } else { r.at(if u.abs() < 1.0 { 5 } else { 3 }) }
        });
    };
    // ---- for furniture: cloth first (pale, to be dyed), then what is pictured whole
    "velvet" => |p| {
        // pile: short strokes all one way, and long soft folds where a hand went over it the other way
        let r = tones(hx(0xDEDEDE), 0.62);
        p.paint(|p, x, y| {
            let comb = wrap(y + (p.h(x, 0, 4) * 32.0) as i32) / 4;
            let v = p.h(x, comb, 2);
            let fold = wrap(x + y / 2 * 2 + ((p.h(x / 2, 0, 5)) * 3.0) as i32) % 16;
            r.at(3 + match fold { 0..=2 => 1, 8..=11 => -1, _ => 0 } + if v < 0.22 { -1 } else if v > 0.80 { 1 } else { 0 })
        });
    };
    "damask" => |p| {
        // the pattern lies on the ground like a leaf, with an edge to it
        let r = tones(hx(0xD2D2D2), 0.60);
        let on = |x: i32, y: i32| { let (u, v) = ((wrap(x) % 16) as f32 - 7.5, (wrap(y) % 16) as f32 - 7.5); u.hypot(v) * (1.0 + 0.34 * (v.atan2(u) * 4.0).cos()) < 4.6 || (u.abs() + v.abs() - 12.6).abs() < 1.2 };
        p.paint(|_, x, y| r.at(if on(x, y) { if !on(x + 1, y + 1) { 4 } else { 6 } } else if on(x - 1, y - 1) { 1 } else if (x + y) % 2 == 0 { 2 } else { 3 }));
    };
    "ticking" => |p| p.each(|p, x, y| { let l = x % 8; let c = match l { 1 => hx(0x4A6284), 3 => hx(0x5E7698), 2 => hx(0xD4CAB0), _ => hx(0xEAE0C8) }; c.scale(if p.fleck(x, y, 3, 0.16) < 0 { 0.92 } else { 1.0 }).a(255) });
    "sackcloth" => |p| {
        // coarse thread over coarse thread, a hole at the crossings, and a knot where it was joined
        let r = tones(hx(0xC6A46C), 0.95);
        p.paint(|p, x, y| {
            let (gx, gy) = (x / 2, y / 2);
            let over = (gx + gy) % 2 == 0;
            let own = if over { p.h(gx, 0, 1) } else { p.h(0, gy, 2) };
            let (a, b) = if over { (x % 2, y % 2) } else { (y % 2, x % 2) };
            if a == 1 && b == 1 && p.h(gx, gy, 3) < 0.55 { return r.at(0) }
            r.at((3 + (own > 0.80) as i32 - (own < 0.24) as i32 + if a == 0 { 1 } else { -1 } + (p.h(gx, gy, 4) > 0.94) as i32 * 2 - (!over) as i32).clamp(1, 6))
        });
    };
    "patchwork" => |p| p.each(|p, x, y| {
        let (gx, gy, lx, ly) = (x / 8, y / 8, x % 8, y % 8);
        let r = tones(hx([0xA83E34, 0xCC9438, 0x567A44, 0x587AA0, 0xE0CCA0, 0x844460][(p.h(gx, gy, 1) * 6.0) as usize % 6]), 1.0);
        // the seam, and a stitch over it at every other texel
        if lx == 7 || ly == 7 { return if (lx + ly) % 2 == 0 && lx != ly { hx(0xE8DCC0) } else { r.at(0) }.a(255) }
        let e = if lx == 0 || ly == 0 { 1 } else if lx == 6 || ly == 6 { -1 } else { 0 };
        let (what, two) = (p.h(gx, gy, 3), lx + ly > 6);
        let t = if what > 0.66 { if two { -1 } else { 2 } } else if what > 0.40 { if (lx + ly) % 3 == 0 { -2 } else { 0 } } else if what > 0.22 { if lx % 3 == 1 && ly % 3 == 1 { 3 } else { 0 } } else { 0 };
        r.at((3 + t + e).clamp(1, 6)).a(255)
    });
    "knit" => |p| {
        // stitch in stitch down every wale: the left leg of each in the light, the right one not, and the dark between them
        let r = tones(hx(0xECECEC), 0.80);
        p.paint(|_, x, y| {
            let l = x % 8;
            if l == 7 { return r.at(if y % 4 == 0 { 2 } else { 1 }) }
            if l < 4 { r.at([5, 4, 3, 1][(y - l).rem_euclid(4) as usize]) } else { r.at([4, 3, 2, 0][(y + l - 6).rem_euclid(4) as usize]) }
        });
    };
    "wicker" => |p| {
        // rods, over one stake and under the next
        let r = tones(hx(0xC49652), 1.1);
        p.paint(|p, x, y| {
            let (row, ly) = (y / 4, y % 4);
            let xx = wrap(x + row % 2 * 4) % 8;
            let own = (p.h(row, x / 8, 1) > 0.7) as i32 - (p.h(row, x / 8, 1) < 0.25) as i32;
            // behind the stake it goes into the dark
            if xx >= 6 { return r.at(if ly == 3 { 0 } else if xx == 6 { 3 } else { 1 }) }
            if ly == 3 { return r.at(0) }
            r.at((match ly { 0 => 5, 1 => 4, _ => 2 } + own - (xx == 0 || xx == 5) as i32 * 2).clamp(1, 6))
        });
    };
    "rush" => |p| {
        let r = tones(hx(0xC8A456), 1.0);
        p.paint(|p, x, y| {
            let (u, v) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs());
            let k = if u > v { y } else { x };
            if (u - v).abs() < 0.8 { return r.at(0) }
            let l = if u > v { x } else { y };
            r.at((match k % 4 { 0 => 5, 1 => 3, 2 => 2, _ => 0 } + if k % 4 == 3 { 0 } else { p.fleck(l, k, 1, 0.34) }).max(0))
        });
    };
    "rope" => |p| { let r = tones(hx(0xB88E4C), 1.1); p.paint(|p, x, y| { let l = (x + y) % 8; let hair = p.h(x, y, 3) > 0.95; r.at([0, 2, 4, 5, 4, 3, 2, 1][l as usize] + if hair { 1 } else { 0 } - (p.h((x - y).rem_euclid(32) / 3, (x + y) % 32 / 8, 4) < 0.20) as i32) }) };
    "hair" => |p| {
        // locks that wave together, a dark parting between them and a shine across
        let r = tones(hx(0xD6D6D6), 0.95);
        p.paint(|p, x, y| {
            let sway = (y as f32 / N as f32 * std::f32::consts::TAU).sin() * 2.0;
            let w = wrap(x + sway.round() as i32);
            let (lock, l) = (w / 4, w % 4);
            let own = ((p.h(lock, 0, 1) - 0.5) * 2.6).round() as i32;
            let run = wrap(y + (p.h(w, 0, 2) * 32.0) as i32) / 8;
            let v = p.h(w, run, 3);
            r.at((match l { 0 => 1, 1 => 4, 2 => 4, _ => 3 } + own + if v < 0.28 { -1 } else if v > 0.76 { 1 } else { 0 }).clamp(0, 6))
        });
    };
    "peel" => |p| { p.planks(hx(0x9A8468), 4, 0.8); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 7) * 0.65 + p.n(x, y, 11, 8) * 0.35; if v > 0.46 { hx(0xE6E2D4).scale(p.worn(x, y).max(0.93)) } else if v > 0.42 { c.scale(0.46) } else { c } }) };
    "crackle" => |p| p.each(|p, x, y| { let (e, id, ..) = p.cell(x, y, 5, 0.4); hx(0xFFFFFF).scale(if e < 0.06 { 0.58 } else { [0.86, 0.92, 0.97][(id * 3.0) as usize % 3] }).a(255) });
    "porcelain" => |p| {
        p.sheet(hx(0xF0F0F0));
        p.over(|p, x, y, c| {
            let (u, v) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5);
            let r = u.hypot(v);
            let a = v.atan2(u) + p.h(x / 16, y / 16, 1) * 6.0;
            let w = (a * 3.0 + r * 0.5).sin();
            if r < 1.4 { hx(0xE0B040) } else if r < 2.4 || r < 6.8 && w > 0.55 { hx(if w > 0.86 { 0x4E7AC8 } else { 0x24469A }) } else if y % 16 == 15 { hx(0x24469A) } else if y % 16 == 13 { hx(0x7E9AD4) } else { c }
        })
    };
    "delft" => |p| p.each(|p, x, y| { let (lx, ly) = (x % 16, y % 16); if lx == 15 || ly == 15 { return hx(0x7E786C).a(255) } let (u, v) = (lx as f32 - 7.0, ly as f32 - 7.0); let c = (u.abs() + v.abs() > 11.4) as i32; let k = p.h(x / 16, y / 16, 2); let fig = if k < 0.34 { u.abs() < 1.2 && (-4.0..4.0).contains(&v) || v > 1.0 && u.abs() < v } else if k < 0.67 { (u * u + (v + 1.0).powi(2)).sqrt() < 3.4 || u.abs() < 0.8 && v > 0.0 && v < 5.0 } else { (v - (u * 0.8).sin() * 1.6).abs() < 0.9 && u.abs() < 5.5 }; (if fig || c == 1 { hx(0x3A62A8) } else { hx(0xEDEFEE) }).scale(if lx == 0 || ly == 0 { 1.05 } else if lx == 14 || ly == 14 { 0.82 } else { p.worn(x, y).max(0.95) }).a(255) });
    "zellige" => |p| p.each(|p, x, y| { let (u, v) = (((x % 16) as f32 - 7.5).abs(), ((y % 16) as f32 - 7.5).abs()); let (d, m) = (u + v, u.max(v)); let c = if m < 2.4 && d < 3.4 { hx(0xE8C860) } else if m < 5.0 && d < 7.2 || d < 5.6 { hx(0x2A7E8A) } else if (m - 5.6).abs() < 0.8 || (d - 8.4).abs() < 0.7 { hx(0xF0E6CC) } else if d > 12.2 { hx(0xB04A30) } else { hx(0x24507A) }; c.scale(p.worn(x, y)).a(255) });
    "inlay" => |p| p.each(|p, x, y| { let (u, v) = (x % 8, y % 8); let up = u + v < 8; let k = (x / 8 + y / 8) % 2 == 0; let c = match (up, k) { (true, true) => hx(0xEADFC2), (false, true) => hx(0x3A241A), (true, false) => hx(0x8A5230), _ => hx(0xEADFC2) }; (if u == 0 || v == 0 { hx(0x2E1A10) } else { c }).scale(if u == 1 && v > 0 || v == 1 && u > 0 { 1.10 } else { p.worn(x, y) }).a(255) });
    "lacquer_gold" => |p| { p.sheet(hx(0x231A1C)); p.over(|p, x, y, c| { let b = ((x as f32 * 0.33).sin() * 4.0 + 16.0 - y as f32).abs() < 0.9 && x > 3; let (e, id, ox, oy) = p.cell(x, y, 5, 0.0); if b { hx(0xB8893A) } else if id > 0.62 && ox.hypot(oy) < 0.22 && e > 0.05 { hx(0xE0B450) } else { c } }) };
    "tin" => |p| { let r = tones(hx(0xAAB4BC), 0.95); p.paint(|p, x, y| r.at([5, 4, 2, 1][(y % 4) as usize] + p.fleck(x, y, 1, 0.22).max(if y % 4 == 3 { 0 } else { -1 }))) };
    "label" => |p| p.each(|p, x, y| { let k = if y % 16 < 3 || y % 16 > 12 { 0.72 } else if (4..12).contains(&(x % 16)) && (5..10).contains(&(y % 16)) && p.h(x / 2, y / 2, 1) > 0.35 { 0.42 } else { 1.0 }; hx(0xFFFFFF).scale(k).a(255) });
    "cork" => |p| {
        // pressed crumbs, light and dark, and the odd black one
        let r = tones(hx(0xB88450), 0.95);
        let ids = p.strewn(13, 0.2, 0.0);
        p.paint(|p, x, y| { let k = p.h(ids.at(x, y), 0, 1); r.at(if k < 0.05 { 0 } else if k < 0.24 { 2 } else if k > 0.88 { 5 } else { 3 + (k > 0.64) as i32 }) });
    };
    "steam" => |p| p.each(|p, x, y| { let v = p.n(x, y, 4, 1) * 0.8 + p.h(x / 2, y / 2, 2) * 0.2; hx(if v > 0.6 { 0xFFFFFF } else { 0xF0F2F4 }).a(if v > 0.62 { 136 } else if v > 0.46 { 108 } else { 80 }) });
    "holo" => |p| p.each(|p, x, y| { let on = x % 8 == 0 || y % 8 == 0; (if on { hx(0x9AFFF4) } else { hx(0x2AB8D0) }).a(if on { 190 } else { 40 + (40.0 * p.h(0, y, 1)) as u8 }) });
    "ledger_page" => |p| { p.sheet(hx(0xE9DFC4)); p.over(|p, x, y, c| if x == 5 || x == 22 { hx(0xB05A4A) } else if y % 4 == 3 { hx(0x9AA8B8) } else if y % 4 == 2 && ((6..7 + (p.h(y / 4, 1, 1) * 13.0) as i32).contains(&x) || (24..29).contains(&x) && p.h(x, y, 2) > 0.3) { hx(0x3A3236) } else { c }) };
    "stave" => |p| { p.sheet(hx(0xEFE6CE)); p.over(|p, x, y, c| { let l = y % 11; if !(2..30).contains(&x) { c } else if x % 3 == 0 && p.h(x, y / 11, 1) > 0.4 && l == 1 + (p.h(x, y / 11, 2) * 7.0) as i32 { hx(0x1E1A1C) } else if l % 2 == 1 && l < 9 { hx(0x8A7E70) } else { c } }) };
    "sampler" => |p| { p.sheet(hx(0xE6DABA)); p.over(|p, x, y, c| { let e = x.min(31 - x).min(y).min(31 - y); let red = hx(0xA83A34); if e == 1 && (x + y) % 2 == 0 || e == 2 && (x / 2 + y / 2) % 2 == 0 { return red } if (5..9).contains(&y) && (4..28).contains(&x) && x % 3 != 0 && p.h(x, y, 1) > 0.45 { return hx(0x3E5A86) } let (u, v) = (x - 16, y - 21); if (-5..5).contains(&u) && (-1..5).contains(&v) { return if (-1..1).contains(&u) && v > 1 { hx(0x5A3A24) } else { red } } if v < -1 && v > -6 && u.abs() < 6 + v { return hx(0x4E6A44) } if u.abs() > 7 && u.abs() < 11 && v > -4 && v < 4 && (u + v) % 2 == 0 { return hx(0x4E7A44) } if y == 27 && x % 2 == 0 && e > 3 { return hx(0x4E7A44) } c }) };
    "tapestry" => |p| { p.each(|p, x, y| { let e = x.min(31 - x).min(y).min(31 - y); if e < 3 { return hx(if e == 1 { 0xC8A04A } else { 0x6A2A2E }).a(255) } let base = hx(0x1E463C).scale(if y % 2 == 0 { p.worn(x, y) } else { p.worn(x, y) * 0.88 }); let (u, v) = (x as f32 - 15.5, y as f32 - 17.0); let body = (u / 6.0).powi(2) + (v / 2.8).powi(2) < 1.0; let neck = (-7.6..-4.6).contains(&u) && (-6.0..0.0).contains(&v); let head = (-10.4..-6.0).contains(&u) && (-7.6..-5.0).contains(&v); let leg = v > 0.0 && v < 7.0 && [-5.0, -3.0, 3.0, 5.0].iter().any(|l| (u - l).abs() < 0.6); let horn = u < -8.0 && v < -7.4 && (u + 10.0 - (v + 7.6) * -0.3).abs() < 0.9; (if horn { hx(0xE8C860) } else if body || neck || head || leg { hx(0xEDE2CC) } else { let (_, id, ox, oy) = p.cell(x, y, 7, 0.0); if id > 0.55 && ox.hypot(oy) < 0.26 { hx([0xC84A3E, 0xE0B450, 0xD88AA0, 0xE8E0D0][(id * 91.0) as usize % 4]) } else { base } }).a(255) }) };
    "hanging" => |p| { p.each(|p, x, y| { let (u, v) = ((x as f32 - 15.5).abs(), y as f32); let c = hx(0x8E3A1C).scale(if y % 2 == 0 { p.worn(x, y) } else { p.worn(x, y) * 0.90 }); let head = (u / 7.2).powi(2) + ((v - 13.0) / 5.2).powi(2) < 1.0; let ear = u > 3.0 && u < 7.5 && v > 3.0 && v < 10.0 && (u - 3.0) * 1.2 < v - 2.0; let jaw = v > 16.0 && v < 27.0 && u < 5.6 - (v - 16.0) * 0.42; let eye = (u - 3.4).abs() < 1.3 && (v - 12.0).abs() < 1.2; let mouth = (18.0..19.4).contains(&v) && u < 3.2 && (x % 2 == 0); (if eye || mouth { c.scale(0.45) } else if head || ear || jaw { hx(0xE4A428).scale(if x > 18 { 0.80 } else if x < 13 { 1.08 } else { 1.0 }) } else { c }).a(255) }) };
    "scroll_ink" => |p| { p.sheet(hx(0xE8DEC6)); p.over(|p, x, y, c| { let (u, v) = (x as f32, y as f32); let ridge = |a: f32, b: f32, h: f32| b - h * (1.0 - ((u - a) / 9.0).powi(2)).max(0.0); let far = v > ridge(9.0, 17.0, 9.0) && v < 18.0; let near = v > ridge(23.0, 23.0, 8.0) && v < 24.0; if (u - 23.0).hypot(v - 6.0) < 3.0 { hx(0xC8483A) } else if near { hx(0x34363C).mix(c, ((v - 15.0) / 3.0).floor().clamp(0.0, 3.0) * 0.28) } else if far { hx(0x6E7680).mix(c, ((v - 8.0) / 3.0).floor().clamp(0.0, 3.0) * 0.29) } else if (4..7).contains(&x) && (25..29).contains(&y) { hx(0xB83028) } else if y > 25 && p.h(x / 3, y, 3) > 0.72 && x > 9 { hx(0x9AA0A4) } else { c } }) };
    "scroll_word" => |p| { p.sheet(hx(0xEAE0C8)); p.over(|_, x, y, c| { let ink = [(10, 4, 13, 2), (15, 3, 3, 12), (7, 10, 18, 2), (8, 17, 3, 7), (12, 16, 10, 2), (21, 17, 3, 8), (9, 24, 14, 2), (15, 18, 2, 8)].iter().any(|(a, b, w, h)| (*a..a + w).contains(&x) && (*b..b + h).contains(&y)); if ink { hx(0x1C1A1E) } else if (24..28).contains(&x) && (26..30).contains(&y) { hx(0xB83028) } else { c } }) };
    "saint" => |p| p.each(|p, x, y| { let (u, v) = (x as f32 - 15.5, y as f32 - 12.0); let e = x.min(31 - x).min(y).min(31 - y); let g = hx(0xD8A430).scale(p.worn(x, y)); let r = u.hypot(v); (if e < 2 { hx(0x6E4420) } else if (u / 3.2).powi(2) + ((v + 0.4) / 4.0).powi(2) < 1.0 { if (v + 0.4).abs() < 0.8 && (u.abs() - 1.5).abs() < 0.7 { hx(0x2A1A14) } else if (1.6..2.4).contains(&v) && u.abs() < 1.0 { hx(0x7A3428) } else { hx(0xC89A74) } } else if r < 5.2 && v < 3.0 { hx(0x4A2C1C) } else if (r - 7.6).abs() < 0.8 { hx(0x8A2A24) } else if r < 7.4 { hx(0xF2CC5A) } else if v > 3.4 && u.abs() < 4.0 + v * 0.55 { if (u - v * 0.3).abs() < 1.2 { hx(0xE0B450) } else { hx(0x7A2430) } } else { g }).a(255) });
    "seachart" => |p| { p.sheet(hx(0xE0CFA0)); p.over(|p, x, y, c| { let v = p.n(x, y, 4, 2) * 0.7 + p.n(x, y, 9, 3) * 0.3; let (u, w) = (x as f32 - 23.0, y as f32 - 23.0); let r = u.hypot(w); if r < 5.4 && (u.abs() < 0.7 || w.abs() < 0.7 || (u.abs() - w.abs()).abs() < 0.6 && r < 3.6) { hx(0x8E2A26) } else if (r - 5.4).abs() < 0.5 { hx(0x5A4632) } else if (v - 0.60).abs() < 0.022 { hx(0x4A3626) } else if v > 0.60 { hx(0xC4A868) } else if (x * 2 + y) % 21 == 0 || (x - 2 * y).rem_euclid(23) == 0 { c.scale(0.84) } else { c } }) };
    "goban" => |p| { p.planks(hx(0xD8A450), 1, 0.3); p.over(|_, x, y, c| if !(1..31).contains(&x) || !(1..31).contains(&y) { c } else if (x - 1) % 3 == 0 || (y - 1) % 3 == 0 { hx(0x4A3018) } else { c }) };
    "reel" => |p| p.each(|p, x, y| { let r = (x as f32 - 15.5).hypot(y as f32 - 15.5); (if r > 15.6 { return [0; 4] } else if r < 1.4 { hx(0xE8E4DA) } else if r < 5.0 { hx(0xC23A2E) } else { hx(0x1E1E22).scale(if (r * 1.4) as i32 % 2 == 0 { 1.3 } else { 0.9 } + if ((y as f32 - 15.5).atan2(x as f32 - 15.5) * 2.0).cos() > 0.93 { 0.7 } else { 0.0 } + 0.1 * p.h(x, y, 1)) }).a(255) });
    "oled" => |p| p.each(|p, x, y| { let e = x.min(31 - x).min(y).min(31 - y); if e < 1 { return hx(0x2A2C34).a(255) } let bar = y < 5; let g = (p.h(x / 7, y / 6, 1) * 5.0) as i32; let c = if bar { hx(0x2A3A5A) } else if x > 21 && y % 4 != 0 { if ((x - 21) as f32) < p.h(y / 4, 3, 2) * 11.0 { hx(0xFF5A9A) } else { hx(0x1A1E2C) } } else if (y - 18 - ((x as f32 * 0.6).sin() * 5.0 * p.h(x / 5, 0, 4)) as i32).abs() < 1 { hx(0x5AF0D8) } else if g == 0 && x % 7 > 1 && y % 6 > 2 { hx(0x3A6AC8) } else { hx(0x10141E) }; c.a(GLOW) });
    "poster_neon" => |p| p.each(|p, x, y| { let (u, v) = (x as f32 - 15.5, y as f32 - 14.0); let band = hx(0x2A1040).mix(hx(0xE03A7A), ((y / 4 * 4) as f32 / 28.0).powi(2)); let face = (u / 6.0).powi(2) + (v / 7.6).powi(2) < 1.0; let visor = (v + 1.6).abs() < 1.8 && u.abs() < 6.8; (if visor { hx(0x3AF0E8) } else if face { hx(0xD8C0C8) } else if (u / 8.0).powi(2) + ((v + 1.5) / 8.6).powi(2) < 1.0 && v < 4.0 { hx(0x14101C) } else if y > 24 && y < 30 && (3..29).contains(&x) && p.h(x / 2, y / 2, 3) > 0.4 { hx(0xF8E84A) } else { band }).a(if visor { GLOW } else { 255 }) });
    "playbill" => |p| { p.sheet(hx(0xDCCBA0)); p.over(|p, x, y, c| { let l = [(3, 3, 26), (7, 2, 18), (11, 5, 24), (18, 2, 20), (21, 1, 24), (24, 2, 14), (28, 1, 22)].iter().find(|(a, h, _)| (*a..a + h).contains(&y)); match l { Some((a, _, w)) if (16 - w / 2..16 + w / 2).contains(&x) && p.h(x / if *a == 11 { 3 } else { 2 }, *a, 1) > 0.22 => hx(if *a == 11 { 0x9A2A22 } else { 0x2E2420 }), _ => c } }) };
    "kilim" => |p| p.each(|p, x, y| { let b = y % 16; let u = (x % 8 - 4).abs(); let c = match b { 0 | 15 => hx(0xE4D4AC), 1 | 2 => if x % 4 < 2 { hx(0x2A3E62) } else { hx(0xC8983E) }, 3 | 12 => hx(0x7E2A26), 13 | 14 => if x % 4 < 2 { hx(0xC8983E) } else { hx(0x2A3E62) }, _ => if u + (b - 8).abs() < 4 { hx(0xE4D4AC) } else if u + (b - 8).abs() < 6 { hx(0x2A5E62) } else { hx(0xA83A2C) } }; c.scale(if y % 2 == 0 { 1.0 } else { 0.90 } * p.worn(x, y)).a(255) });
    "medallion" => |p| p.each(|p, x, y| { let (u, v) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs()); let e = x.min(31 - x).min(y).min(31 - y); let (d, r) = (u + v, u.hypot(v)); let c = if e == 0 { hx(0xE0C88C) } else if e < 5 { if e == 1 || e == 4 { hx(0x1E2C4C) } else if (x + y) % 4 < 2 { hx(0xC89A48) } else { hx(0x8E2A2A) } } else if r < 2.6 { hx(0xE8D49A) } else if d < 6.0 { hx(0x1E3A5A) } else if d < 8.0 { hx(0xD8B060) } else if r < 9.6 && ((v.atan2(u) * 6.0).cos() > 0.0) { hx(0x24507A) } else if d > 17.6 { hx(0x24406A) } else { hx(0x9A2C2C) }; c.scale(if y % 2 == 0 { 1.0 } else { 0.90 } * p.worn(x, y)).a(255) });
    "barrel" => |p| {
        // staves, each rounded a little, and iron round them with its shadow on the wood
        let (r, i) = (tones(hx(0x96622E), 1.12), tones(hx(0x5E646E), 1.15));
        p.paint(|p, x, y| {
            let h = y % 16;
            if h < 3 { return i.at(if h == 0 { 5 } else if h == 2 { 1 } else if x % 8 == 4 { 6 } else if x % 8 == 5 { 0 } else { 3 + p.fleck(x, y, 5, 0.2) }) }
            let (stave, l) = (x / 8, x % 8);
            if l == 7 { return r.at(0) }
            let own = ((p.h(stave, 0, 1) - 0.5) * 2.4).round() as i32;
            let v = p.h(x, wrap(y + (p.h(x, 1, 2) * 32.0) as i32) / 6, 3);
            r.at((3 + own + [1, 1, 0, 0, 0, -1, -1][l as usize] + if v < 0.20 { -1 } else if v > 0.84 { 1 } else { 0 } - if h == 3 { 2 } else { 0 }).clamp(1, 6))
        });
    };
    "crate" => |p| {
        // boards in a frame, a brace across them, nails at the ends of it
        p.planks(hx(0xB0803E), 4, 0.8);
        let r = tones(hx(0x92642C), 1.12);
        p.over(|p, x, y, c| {
            let e = x.min(31 - x).min(y).min(31 - y);
            let (near, d) = (x == e || y == e, x - y);
            let grain = if x == e || 31 - x == e { p.fleck(y, x, 5, 0.3) } else { p.fleck(x, y, 5, 0.3) };
            if e < 5 {
                if [(2, 2), (29, 2), (2, 29), (29, 29)].contains(&(x, y)) { return hx(0x2A2420) }
                return r.at(match e { 0 => if near { 6 } else { 1 }, 4 => if near { 1 } else { 4 }, _ => 3 + grain })
            }
            if e == 5 && near { return c.scale(0.60) }
            match d { -2 => r.at(1), -1..=1 => r.at(3 + p.fleck((x + y) / 2, d, 6, 0.3)), 2 => r.at(5), -3 => c.scale(0.58), _ => c }
        });
    };
    // ---- plants (crossed billboards)
    "short_grass" => |p| p.blades(13, 7.0, 20.0, hx(0xA8A8A8), true, 1.2);
    "tall_grass" => |p| p.blades(13, 15.0, 34.0, hx(0xA8A8A8), true, 1.2);
    "dry_grass" => |p| p.blades(13, 9.0, 27.0, hx(0xC49C40), false, 2.2);
    "fern" => |p| {
        // fronds from one root, bowing outward: a dark rib, one side in the light, and the edge cut like a comb
        let r = tones(hx(0xA2A2A2), 1.20);
        for (a, long, own) in [(-1.30f32, 15, -1), (1.32, 15, -1), (-0.34, 23, -1), (0.42, 22, -1), (-0.95, 19, 0), (1.0, 18, 0), (0.05, 21, 0), (-0.60, 18, 1), (0.64, 17, 1)] {
            let (mut x, mut y, mut a) = (15.5f32, 31.0f32, a * 0.55);
            for k in 0..long {
                let wide = if k < 4 { 0 } else { ((long - k + 2) / 3).clamp(1, 4) - (k % 3 == 2) as i32 };
                let tone = 2 + k * 3 / long + own;
                for j in 1..=wide {
                    // (a leaflet hangs a little lower at its end)
                    let yy = y as i32 + j / 2;
                    p.c.put(x as i32 - j, yy, r.at((tone + 1 - (j == wide && wide > 2) as i32).clamp(1, 6)).a(TINT));
                    p.c.put(x as i32 + j, yy, r.at((tone - 1).clamp(1, 5)).a(TINT));
                }
                p.c.put(x as i32, y as i32, r.at(if k < 4 { 1 } else { (tone - 2).max(0) }).a(TINT));
                a *= 1.052;
                x += a.sin();
                y -= a.cos();
            }
        }
    };
    "reed" => |p| {
        p.blades(8, 21.0, 31.0, hx(0x7E9A42), false, 1.6);
        let (r, g) = (tones(hx(0x7A4A26), 1.15), tones(hx(0x7E9A42), 1.0));
        for (x, y) in [(5, 3), (14, 0), (23, 5)] {
            for k in y + 12..32 { p.c.set(x + 1, k, g.at(4)); p.c.set(x + 2, k, g.at(2)); }
            p.stamp(x, y, ".b../.c../.54./5431/5431/4321/5431/5431/4321/5431/.21.", &[&r, &g]);
        }
    };
    "dead_bush" => |p| {
        let r = tones(hx(0x86603A), 1.15);
        let mut q = Rng::new(p.s);
        // from one root, and every branch forks
        let mut open: Vec<(f32, f32, f32, i32)> = [-0.75f32, -0.3, 0.1, 0.5, 0.9].iter().map(|a| (15.5, 31.0, *a, q.int(13, 20))).collect();
        while let Some((mut x, mut y, d, long)) = open.pop() {
            for k in 0..long {
                p.c.set(x as i32, y as i32, r.at(if k % 4 == 3 { 5 } else { 4 }));
                if long > 9 && k < long - 5 && p.c.get(x as i32 + 1, y as i32)[3] == 0 { p.c.set(x as i32 + 1, y as i32, r.at(1)) }
                x += d;
                y -= 1.0;
                if k > 3 && k % 4 == 1 && long > 8 { open.push((x, y, d + if q.chance(0.5) { 0.8 } else { -0.8 }, (long - k) / 2 + 1)) }
            }
        }
    };
    "lavender" => |p| {
        let (r, g) = (tones(hx(0x8468D2), 1.15), hx(0x5E8A4C));
        for (x, h, t) in [(9, 15, 5), (17, 20, 0), (25, 13, 7)] {
            p.stalk(x, h, g, false);
            p.stamp(x - 2, t, "..5.../.543../.442../54.32./554321/.4421./54.32./554321/.4321./54.32./544321/.332../..21..", &[&r]);
        }
        p.stamp(4, 25, "5..../54.../.43../..43./...32", &[&tones(g, 1.1)]);
        p.stamp(19, 23, "....5/...54/..43./.432./.32..", &[&tones(g, 1.1)]);
    };
    "poppy" => |p| {
        let (r, g, e) = (tones(hx(0xD2202E), 1.2), tones(hx(0x4C8430), 1.15), tones(hx(0x3A2430), 1.0));
        p.stalk(15, 19, hx(0x4C8430), true);
        // another behind it, half open, and one that is still to come
        for k in 0..13 { p.c.set(6 + k / 8, 31 - k, g.at(3)); p.c.set(26 - k / 7, 31 - k, g.at(2)); }
        p.stamp(4, 13, ".5543./555432/544332/443321/.3321./..cb..", &[&r, &g]);
        p.stamp(23, 15, ".54./.432/edcb/dccb/.ba.", &[&r, &g]);
        p.stamp(10, 5, "...5554..../.455554433./45555444333/5554BAB4332/555BCAAB322/444ABAB3322/34443443221/.334322221./...12221...", &[&r, &g, &e]);
    };
    "daisy" => |p| {
        let (w, e) = (tones(hx(0xDEDAE4), 0.95), tones(hx(0xE8AC24), 1.1));
        p.stalk(8, 12, hx(0x4C8430), false);
        p.stalk(21, 18, hx(0x4C8430), true);
        for (x, y) in [(4, 13), (17, 6), (25, 19)] {
            if x == 25 { p.stalk(27, 8, hx(0x4C8430), false) }
            let small = x == 25;
            p.stamp(x, y, if small { ".5.5./555.4/5FD44/4DC43/.443./.3.2." } else { "..5.55.../.55555.4./55.55544./.55FFD443/555FEC33./.44DCB443/5444344.2/.4.43333./...3.2..." }, &[&w, &w, &e]);
        }
    };
    "cornflower" => |p| {
        let (r, e) = (tones(hx(0x3C5EDC), 1.2), tones(hx(0x54308C), 1.0));
        p.stalk(9, 13, hx(0x5A8448), false);
        p.stalk(20, 19, hx(0x5A8448), true);
        for (x, y) in [(5, 12), (16, 5)] { p.stamp(x, y, "..5..5.4./5.55.54../.555544.4/..45ED443/5555DCB32/.544CB33./4.43433.2/..3.32.../.4..3.2..", &[&r, &r, &e]) }
        p.stamp(9, 21, "..bcb/.aba./", &[&r, &tones(hx(0x5A8448), 1.1)]);
    };
    "tulip" => |p| {
        let r = tones(hx(0xE43A6E), 1.2);
        p.stalk(15, 18, hx(0x4E8A3C), false);
        p.stamp(7, 14, "5....../55...../.44..../.544.../.5443../..443../..5433./..4433./...4333/...4432/...3332/....322/....321/.....21", &[&tones(hx(0x4E8A3C), 1.15)]);
        p.stamp(17, 11, ".....55/....554/....543/...5543/...5433/...5432/..5443./..5432./..4432./.44321./.44321./.43321./.4321../33221../3221...", &[&tones(hx(0x4E8A3C), 1.15)]);
        p.stamp(11, 3, "....5...../.5.555.43./.55555443./5556554432/5556554432/5556544432/5556544322/4555443322/.455443321/..44433221/...333221./.....22...", &[&r]);
    };
    "sunflower" => |p| {
        p.stalk(15, 21, hx(0x4C8430), false);
        let g = tones(hx(0x4C8430), 1.15);
        p.stamp(6, 18, "..554..../.55444.../5544443../444433333/.33332221/..221....", &[&g]);
        p.stamp(17, 21, "...5554../..554443./.55443333/443332222/3222221../.11......", &[&g]);
        p.bloom(15, 9, hx(0xF2B81C), hx(0x6E4220), 8);
    };
    "goldenrod" => |p| {
        let r = tones(hx(0xE8AC1C), 1.2);
        p.stalk(9, 17, hx(0x5C8A34), false);
        p.stalk(20, 22, hx(0x5C8A34), true);
        // plumes that bow outward, bead by bead
        for (x, y, to) in [(10, 14, -1), (9, 11, 1), (10, 8, -1), (20, 4, 1), (21, 8, 1), (20, 11, -1), (19, 6, -1)] {
            for k in 0..5 {
                let (px, py) = (x + to * k * 2, y + k * k / 4 + (k % 2) * 2 - 1);
                p.stamp(px, py, if k % 2 == 0 { "54/42" } else { "43/31" }, &[&r]);
                if k < 4 { p.stamp(px + to, py - 1, "5", &[&r]) }
            }
        }
        for (x, y) in [(9, 5), (20, 0)] { p.stamp(x, y, ".5/54/42/.5/53/42", &[&r]) }
    };
    "mushroom_red" => |p| {
        let (c, s) = (tones(hx(0xC02029), 1.2), tones(hx(0xD8CCB4), 0.95));
        p.stamp(12, 19, "aabbba/bfeeca/.fedb./.fedb./.fedb./.fedb./.fedb./ffedcb/feedcb/feedcb/eddcba/.dcba.", &[&c, &s]);
        p.stamp(4, 6, "........4554......../.....555ff4444...../....555fffd444ff.../...ff554dd4444fed../..fffe5544444433c3../..ffd55544ff4443322./.55c5554fffd44433322/5554555ffffd443ff322/555ff544feed33ffd322/54fffe444cc3333dd221/44ffed4433333333222./.33dc333322222221111/..11111111111111111.", &[&c, &s]);
    };
    "mushroom_glow" => |p| {
        let (s, c) = (tones(hx(0x7E8EA4), 1.1), tones(hx(0x3CC4C8), 0.95));
        let cap = [".....6666...../...66655544.../..6665554443../.665655544443./66566555444433/56555554444333/.443333332222."];
        for (cx, top) in [(9, 13), (22, 6)] {
            for y in top + 7..32 { for (dx, k) in [(-1, 5), (0, 3), (1, 1)] { p.c.set(cx + dx, y, s.at(k - (y > 29) as i32)); } }
            p.stamp(cx - 7, top, cap[0], &[&c]);
            for y in top..top + 7 { for dx in -7..7 { let q = p.c.get(cx + dx, y); if q[3] > 0 { p.c.put(cx + dx, y, [q[0], q[1], q[2], GLOW]); } } }
        }
    };
    "berry_bush" => |p| {
        p.shrub(hx(0x4C8230));
        let r = tones(hx(0xCC2434), 1.2);
        for (x, y) in [(8, 13), (15, 10), (22, 14), (11, 19), (19, 20), (6, 23), (25, 22), (15, 25)] { p.stamp(x, y, "54./433/.21", &[&r]) }
    };
    "vine" => |p| {
        // ivy: strings that wander, a leaf with three points at every bend, and its shadow
        let r = tones(hx(0xCACACA), 1.10);
        let mut q = Rng::new(p.s);
        let mut leaves = vec![];
        for i in 0..6 {
            let mut x = i as f32 * 5.4 + q.range(0.0, 2.0);
            let turn = q.range(0.0, 6.0);
            for y in 0..N {
                x += ((y as f32 * std::f32::consts::TAU / 16.0 + turn).cos() * 0.45).clamp(-0.5, 0.5);
                p.c.put(wrap(x as i32), y, r.at(1).a(TINT));
                if (y + i * 3) % 5 == 0 { leaves.push((x as i32 + if (y / 5 + i) % 2 == 0 { -4 } else { 1 }, y - 1, q.int(-1, 0))) }
            }
        }
        for (x, y, own) in leaves {
            for (dy, row) in ["..5..", "55443", ".5432", "..32."].iter().enumerate() {
                for (dx, c) in row.bytes().enumerate().filter(|c| c.1 != b'.') { p.c.put(wrap(x + dx as i32), wrap(y + dy as i32), r.at((c - b'0') as i32 + own).a(TINT)); }
            }
        }
    };
    "lily" => |p| p.each(|p, x, y| {
        // a round leaf with a slit, veins from the middle, the rim turned up
        let r = tones(hx(0x468A38), 1.1);
        let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
        let d = dx.hypot(dy) + (p.h(x / 3, y / 3, 1) - 0.5) * 0.9;
        if d > 13.6 || dx > 0.0 && dy.abs() < dx * 0.34 { return [0; 4] }
        let vein = d > 2.0 && (dx.atan2(dy) * 7.0).sin() > 0.82;
        let rim = if d > 12.2 { if dx + dy < 0.0 { 2 } else { -2 } } else { 0 };
        r.at(3 + rim + if vein && rim == 0 { 2 } else { 0 } + if rim == 0 && !vein { p.fleck(x, y, 3, 0.35) } else { 0 }).a(255)
    });
    "sapling" => |p| {
        let (w, g) = (tones(hx(0x7A5230), 1.15), tones(hx(0x5A9434), 1.2));
        for k in 0..16 { p.c.set(15, 31 - k, w.at(4)); p.c.set(16, 31 - k, w.at(2)); }
        for (x, y, to) in [(15, 21, -1), (16, 18, 1), (15, 15, -1)] { for k in 0..5 { p.c.set(x + to * k, y - k, w.at(3)); } }
        for (x, y) in [(6, 13), (20, 11), (8, 7), (17, 5), (13, 10), (12, 2), (22, 16)] { p.stamp(x, y, "..554../.55443./5554433/5443332/.433221/..2211.", &[&g]) }
    };
    "wheat_0" => |p| p.blades(10, 5.0, 9.0, hx(0x74A43C), false, 1.4);
    "wheat_1" => |p| p.blades(12, 11.0, 19.0, hx(0x92AC3C), false, 1.8);
    "wheat_2" => |p| {
        p.blades(10, 15.0, 22.0, hx(0xC29A3C), false, 1.2);
        let (r, s) = (tones(hx(0xDCAA38), 1.25), p.s);
        for i in 0..8 {
            // an ear: grain beside grain, and the beard on it
            let (x, t) = (i * 4, 3 + (hash01(s, &[i as i64, 9]) * 6.0) as i32);
            for y in t + 10..t + 15 { p.c.set(x + 1, y, r.at(4)); p.c.set(x + 2, y, r.at(1)); }
            p.stamp(x, t - 3, "5..5/.4.4/.55./5542/.541/5542/.541/5542/.541/5542/.541/5431/.31.", &[&r]);
        }
    };
    "leafcrop_0" => |p| p.blades(6, 5.0, 9.0, hx(0x5E9A34), false, 4.0);
    "leafcrop_1" => |p| p.blades(10, 9.0, 17.0, hx(0x549030), false, 7.0);
    "leafcrop_2" => |p| {
        p.blades(10, 14.0, 22.0, hx(0x48842C), false, 8.0);
        let r = tones(hx(0xE87A20), 1.2);
        for x in [5, 14, 23] { p.stamp(x, 25, ".554./55432/44321/55432/54431/44332/.4321", &[&r]) }
    };
    "corn_2" => |p| {
        p.blades(8, 25.0, 32.0, hx(0x5E9A34), false, 4.5);
        let (r, g) = (tones(hx(0xE8B428), 1.2), tones(hx(0x6EA43C), 1.15));
        for (x, y) in [(7, 9), (19, 12)] { p.stamp(x, y, "..55../.5453./.4542./554532/f45431/f54542/fe4531/fee54b/.fedcb/.fedcb/..edb./..dcb.", &[&r, &g]) }
    };
    "vinecrop_2" => |p| {
        p.blades(9, 17.0, 29.0, hx(0x528C30), false, 5.0);
        let (r, g) = (tones(hx(0xCE1E30), 1.2), tones(hx(0x5A9434), 1.1));
        for (x, y) in [(4, 11), (12, 19), (21, 9), (18, 23), (6, 24)] { p.stamp(x, y, "..e../.5f4./56543/55432/44321/.321.", &[&r, &g]) }
    };
    // ---- leaves
    "leaves_oak" => |p| p.bough(None, 4, 0.13, 0, None);
    "leaves_birch" => |p| p.bough(None, 5, 0.24, 0, None);
    "leaves_spruce" => |p| p.bough(Some(hx(0x468658)), 4, 0.13, 1, None);
    "leaves_cherry" => |p| p.bough(Some(hx(0xE68CB4)), 4, 0.09, 0, Some((hx(0xF6C8DC), 0.45)));
    "leaves_maple" => |p| p.bough(Some(hx(0xD8641C)), 4, 0.11, 0, Some((hx(0xEBA630), 0.28)));
    "leaves_palm" => |p| p.bough(None, 3, 0.12, 4, None);
    "hedge" => |p| p.leaves(0.0, None, None);
    "flower_box" => |p| p.leaves(0.05, Some(hx(0x5E8E3A)), Some(hx(0xE8485A)));
    // ---- the Husbandry
    "bio_rib" => |p| p.ribs(hx(0x7C766C), hx(0x3A1A20), 8, false);
    "bio_conduit" => |p| p.conduit(hx(0x4A4C56));
    "bio_spine" => |p| p.spine(hx(0xC4B28A), hx(0x5E2C32));
    "bio_plate" => |p| p.carapace(hx(0x3E414C), hx(0x6E1E2C));
    "bio_sinew" => |p| p.sinew(hx(0x984350));
    "bio_flesh" => |p| p.quick(hx(0xAC5452), 1.0);
    "bio_vein" => |p| p.quick(hx(0x84323E), 2.2);
    "bio_bone" => |p| {
        // rubbed smooth, with the pores open where it was thin and cracks no wider than a hair
        let r = tones(hx(0xCDBB92), 0.95);
        let pore = |p: &P, x: i32, y: i32| p.n(x, y, 4, 6) > 0.52 && p.h(wrap(x), wrap(y), 5) < 0.14;
        p.paint(|p, x, y| if pore(p, x, y) { r.at((p.h(x, y, 7) < 0.5) as i32) } else if pore(p, x, y - 1) { r.at(5) } else { r.at(3 + p.fleck(x, y, 3, 0.24)) });
        let crack = p.veins(9, Way { n: 3, long: 17, wide: 0.30, bend: 0.45, fork: 0.10, lean: Some((1.1, 0.2)) });
        let on = |x: i32, y: i32| crack[(wrap(y) * N + wrap(x)) as usize] > 0.25;
        p.over(|_, x, y, c| if on(x, y) { r.at(1) } else if on(x - 1, y) { r.at(5) } else { c });
    };
    "bio_choir" => |p| p.choir(hx(0x8A4A48));
    "bio_eye" => |p| {
        p.quick(hx(0x7A2C38), 0.0);
        let s = p.c.clone();
        let (w, i, l) = (tones(hx(0xDCCDB4), 1.0), tones(hx(0xE8901E), 1.15), tones(hx(0x9A4048), 1.2));
        p.each(|_, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let (d, lit, a) = (dx.hypot(dy * 1.25), dx + dy < 0.0, dy.atan2(dx));
            // lids, white with a net of red in it, a ring of fire with spokes, and the hole
            if d > 14.6 { return s.get(x, y) }
            if d > 12.8 { return l.at(if d > 13.7 { if lit { 5 } else { 1 } } else if lit { 2 } else { 4 }).a(255) }
            if d > 11.9 { return l.at(0).a(255) }
            if (x == 12 || x == 13) && y == 12 || x == 12 && y == 13 { return hx(0xFFF6DC).a(GLOW) }
            if d < 2.2 || dx.abs() < 1.6 && dy.abs() < 5.0 { return hx(0x0C0508).a(255) }
            if d < 7.4 { return if d > 6.4 { i.at(1) } else if (a * 8.0).sin() > 0.3 { i.at(5) } else if d < 4.4 { i.at(4) } else { i.at(2) }.a(GLOW) }
            if d < 8.2 { return hx(0x3A1410).a(255) }
            let red = (a * 7.0 + (d * 1.4).sin()).sin() > 0.90 && d > 9.0;
            (if red { hx(0xB04A44) } else { w.at(if d > 11.0 { if lit { 2 } else { 1 } } else if lit { 5 } else { 3 }) }).a(255)
        })
    };
    "bio_sac" => |p| {
        // amber, lit from within, every one with something curled up in it
        let r = tones(hx(0xD87A24), 1.25);
        p.each(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, 4, 0.0);
            let d = (ox + 0.07).hypot(oy + 0.07);
            if e < 0.10 { return hx(if e < 0.05 { 0x2E100E } else { 0x64281E }).a(255) }
            let curl = (ox.hypot(oy) - 0.17).abs() < 0.055 && (oy.atan2(ox) + id * 6.0).sin() > -0.5;
            r.at(if curl { 1 } else if d < 0.10 { 6 } else if d < 0.22 { 5 } else if d < 0.36 { 4 } else if d < 0.56 || ox + oy < 0.0 { 3 } else { 2 }).a(GLOW)
        });
    };
    "bio_grate" => |p| {
        // bone and iron, a knuckle at every crossing
        let r = tones(hx(0x5E5650), 1.35);
        p.each(|_, x, y| {
            let (lx, ly) = (x % 8, y % 8);
            if lx >= 2 && ly >= 2 { return [0; 4] }
            r.at(if lx < 2 && ly < 2 { [[6, 4], [4, 1]][ly as usize][lx as usize] } else if lx == 0 || ly == 0 { if lx == 2 || ly == 2 { 2 } else { 4 } } else if lx == 7 || ly == 7 { 0 } else { 1 }).a(255)
        });
    };
    "bio_teeth" => |p| {
        p.quick(hx(0x742832), 0.0);
        let (t, g) = (tones(hx(0xE2D2A8), 1.05), tones(hx(0xA8424E), 1.15));
        p.over(|p, x, y, c| {
            const WIDE: [i32; 6] = [6, 5, 6, 5, 5, 5];
            for (row, up) in [(0, true), (1, false)] {
                // the lower ones stand between the upper
                let (mut l, mut k) = (wrap(x + row * 3), 0);
                while l >= WIDE[k] { l -= WIDE[k]; k += 1; }
                let (w, long) = (WIDE[k], 9 + (p.h(k as i32, row, 1) * 5.0) as i32);
                let at = if up { y } else { 31 - y };
                if at < 2 { return g.at(if at == 1 { if up { 1 } else { 5 } } else { 3 }) }
                let round = (at > long - 2) as i32 + (at > long - 1) as i32;
                if at > long { if at == long + 1 && up { return c.scale(0.40) } continue }
                if l == w - 1 { return hx(0x2A0C12) }
                if l < round || l > w - 2 - round { return c.scale(0.40) }
                // brown at the root, and worn at the edge
                let root = if at < 4 { -1 } else { 0 };
                return t.at(([5, 4, 3, 2, 1][(l + (w == 5) as i32 * (l > 1) as i32).min(4) as usize] + root + (l == 1 && (5..10).contains(&at)) as i32 * 2).clamp(0, 6));
            }
            c
        })
    };
    "bio_membrane" => |p| {
        let r = tones(hx(0xBC6052), 0.95);
        let v = p.veins(5, Way { n: 3, long: 26, wide: 0.8, bend: 0.38, fork: 0.13, lean: None });
        p.each(|p, x, y| {
            let d = v[(y * N + x) as usize];
            if d > 0.25 { return hx(if d > 0.6 { 0x701828 } else { 0x9A3440 }).a(235) }
            r.at(3 + p.patch(x, y, 5, 1, 0.4) + p.fleck(x, y, 2, 0.16)).a(150)
        });
    };
    "bio_tag" => |p| { p.sheet(hx(0xD8D2BE)); p.over(|p, x, y, c| if (4..28).contains(&x) && (8..20).contains(&y) && p.h(x, 0, 1) < 0.5 { hx(0x1C1C20) } else if (22..25).contains(&y) && (6..26).contains(&x) && x % 3 != 0 { hx(0x9A1A22) } else if y == 5 && (4..28).contains(&x) && p.h(x / 2, 1, 2) > 0.3 { hx(0x4A4642) } else { c }) };
    "hide" => |p| {
        // more than one of them, sewn together: the seam, the thread over it, and the skin drawn up on both sides
        let rs = [0xE4B89C, 0xCC9070, 0xEAC8B0, 0xB67C5E, 0xD6A48C].map(|c| tones(hx(c), 0.85));
        let ids = p.strewn(3, 0.5, 0.055);
        p.paint(|p, x, y| {
            let id = ids.at(x, y);
            let (e, _, ox, oy) = p.cell(x, y, 3, 0.5);
            let thread = e < 0.17 && (ox.atan2(oy) * 9.0).sin() > 0.45;
            if thread { return hx(if e < 0.055 { 0x54382C } else { 0x2C1A16 }) }
            if id < 0 { return hx(0x4E2A22) }
            let r = &rs[(p.h(id, 0, 6) * 5.0) as usize % 5];
            r.at((3 + ids.edge(x, y, 1) - (e < 0.17) as i32 + p.fleck(x, y, 3, 0.20) - (p.h(x, y, 4) < 0.012) as i32 * 2).clamp(1, 6))
        });
        p.run(9, Way { n: 2, long: 16, wide: 0.30, bend: 0.4, fork: 0.10, lean: None }, |_, _, _, c, d| if d > 0.3 { c.mix(hx(0x8A3A56), 0.42) } else { c });
    };
    "skull" => |p| {
        // heaped to the ceiling, one looking over the other
        let (r, d) = (tones(hx(0xC2AE84), 1.05), tones(hx(0x54402F), 1.0));
        p.paint(|p, x, y| d.at(1 + p.fleck(x, y, 3, 0.4)));
        const HEAD: [&str; 3] = [
            "...45543.../.455665443./.555665544./45555554433/4AAA55AAA33/4AAB45AAB32/3BAA44BA322/.4444AA332./..344BB32../..4A5A4A3../..3A4A3A2../...22221...",
            "...45554.../..4566544../.455665443./45555554433/4445555AAB3/4AAB455AAA2/4AAA454BAA2/.3A44BA432./..3334433../..4A4A4A2../..2333221../...........",
            "....4554.../..4556654../.45556655 4/.44555555443/.AAB4555443/.AAA44AAA33/.BA4B4AAB32/..44A4AB32./..334443321/...A5A4A32./...A4A3A21./....2222...",
        ];
        for (i, (x, y)) in [(1, 0), (12, 2), (22, -1), (6, 10), (17, 11), (28, 10), (0, 21), (11, 22), (22, 20)].into_iter().enumerate() {
            for dy in 0..13 { for dx in 0..12 { if (dx - 5i32).pow(2) + (dy - 6i32).pow(2) < 40 { p.c.set(wrap(x + dx), wrap(y + dy), d.at(0)); } } }
            p.stamp(x, y, HEAD[(i * 2) % 3], &[&r, &r, &d]);
        }
    };
    // ---- carts and bicycles
    "rubber" => |p| p.each(|p, x, y| {
        // cleats that meet in the middle, each with a lit edge and the mud line under it
        let k = (x + if y % 8 < 4 { y % 4 } else { 3 - y % 4 }) % 8;
        let v = match k { 0 => 118, 1 => 168, 2 => 252, 6 | 7 => 214, _ => if p.h(x, y, 1) < 0.08 { 214 } else { 234 } };
        [v, v, v, 255]
    });
}

fn ore(p: &mut P, a: Rgb, b: Rgb) {
    p.crag(hx(0x85868A), 0.72, 3, 5, 0.45);
    // nuggets sitting in the rock, the dark of the hole round each, light on its back
    let (r, q) = (tones(a, 1.25), tones(b, 1.15));
    let mut d = p.draft(|_, _, _| 0);
    let mut k = Rng::new(p.s ^ 0x0E);
    for i in 0..9 {
        let at = ((i % 3) as f32 * 10.67 + k.range(2.0, 9.0), (i / 3) as f32 * 10.67 + k.range(2.0, 9.0));
        if k.chance(0.14) { continue }
        let (w, h) = (k.range(1.7, 2.7), k.range(1.4, 2.1));
        d.lump(p, i, at, (w + 0.9, h + 0.9), 1, 0, -1);
        d.lump(p, i + 20, (at.0 + k.range(-4.0, 4.0), at.1 + k.range(-3.0, 3.0)), (1.1, 1.1), if k.chance(0.5) { 2 } else { 3 }, 4, -1);
        d.lump(p, i + 40, at, (w, h), if k.chance(0.68) { 2 } else { 3 }, 4, -1);
    }
    let hole = hx(0x2C2C31);
    p.over(|_, x, y, c| match (d.at(x, y) / 8, d.at(x, y) % 8) {
        (0, _) => c,
        (1, _) => hole,
        (2, t) => r.at(t),
        (_, t) => q.at(t),
    });
}

/// A panel between posts and beams `w` texels broad (the other half is the next block's), with a brace across it or two. The
/// timber is hewn: lit along the top and the left, dark on the other side, and it throws a line of shadow on the plaster.
fn timber(p: &mut P, k: i32, w: i32) {
    p.plaster(hx(0xE8DCC0), 1.0);
    let (r, shade) = (tones(hx(0x5E4028), 1.05), tones(hx(0xE8DCC0), 0.9).at(1));
    let (far, last) = (N - w, w * 2 - 1);
    p.over(|p, x, y, c| {
        // the grain of a post runs down, that of a beam across
        let post = !(w..far).contains(&x);
        let g = if post { p.streak(y, x, 5, 0.26, 0.16) } else { p.streak(x, y, 5, 0.26, 0.16) };
        if post || !(w..far).contains(&y) {
            // a post goes through from block to block, the beams are let into it, with a peg in each
            let e = if post { wrap(x + w) } else { wrap(y + w) };
            if !post && (x == w || x == far - 1) { return r.at(1) }
            if post && (e == w - 1 || e == w) && wrap(y + 1) < 2 { return r.at(if e < w && y == 31 { 5 } else { 0 }) }
            return r.at(if e == 0 { 5 } else if e == last { 0 } else if e == last - 1 { 2 } else { 3 + g });
        }
        // the first one falls from the left above to the right below, the second the other way
        let (a, b) = (y - x, x + y - 31);
        for (on, d) in [(k == 1, b), (k > 0, a)] {
            if on && d.abs() < 3 { return r.at(match d { -2 => 5, 2 => 0, _ => 3 + g }) }
        }
        if x == w || y == w || k > 0 && a == 3 || k == 1 && b == 3 { shade } else { c }
    });
}

fn frame(p: &mut P, k: i32) {
    timber(p, k, 4);
}

fn books(p: &mut P) {
    let cs = [0x9A2428, 0x244A88, 0x34703E, 0xC88A28, 0x60307A, 0x34343E, 0xB0562A, 0x227680];
    let s = p.s;
    let wood = tones(hx(0x8E6034), 1.15);
    p.paint(|p, x, y| {
        let (shelf, ly) = (y / 16, y % 16);
        if ly >= 13 {
            return wood.at([5, 3, 1][(ly - 13) as usize] + if ly == 14 { p.fleck(x, y, 4, 0.3) } else { 0 });
        }
        // walk along the shelf laying books of random width
        let (mut i, mut at) = (0i64, 0);
        loop {
            let w = (3 + (hash01(s, &[shelf as i64, i, 1]) * 2.6) as i32).min(N - at);
            if x < at + w {
                let h = 8 + (hash01(s, &[shelf as i64, i, 2]) * 4.6) as i32;
                let (up, lx) = (12 - ly, x - at);
                // (the one next to it is higher: its shadow)
                if up >= h {
                    return hx(if ly == 0 { 0x0E0806 } else { 0x1E120C });
                }
                let r = tones(hx(cs[(hash01(s, &[shelf as i64, i, 3]) * 8.0) as usize % 8]), 1.2);
                let gold = up == h - 3 || up == 2 && i % 2 == 0;
                return if lx == w - 1 { r.at(0) } else if up == h - 1 { r.at(5 - lx) } else if gold { hx(if lx == 0 { 0xF0CC6A } else { 0xB8862E }) } else { r.at(if lx == 0 { 5 } else if lx == w - 2 { 2 } else { 3 }) };
            }
            at += w;
            i += 1;
        }
    });
}

fn art(p: &mut P, k: i32) {
    let gilt = tones(hx(0xB4883A), 1.2);
    p.each(|p, x, y| {
        if let Some(t) = rail(x, y, 3) {
            return gilt.at(t).a(255);
        }
        if x == 3 || y == 3 {
            return hx(0x2E2018).a(255);
        }
        let (u, v) = ((x - 3) as f32 / 25.0, (y - 3) as f32 / 25.0);
        let c = match k {
            // hills behind hills, a sun, a tree on the nearest
            0 => {
                let (far, mid, near) = (0.50 - 0.10 * (u * 7.0 + 0.6).sin(), 0.60 + 0.07 * (u * 5.0 + 2.6).sin(), 0.80 - 0.08 * (u * 4.0).sin());
                if (u - 0.24).hypot((v - 0.52) * 1.2) < 0.115 { hx(if u + v < 0.72 { 0x5E9240 } else { 0x3A6A2C }) } else if (u - 0.25).abs() < 0.025 && v > 0.6 && v < near + 0.03 { hx(0x4A3020) } else if v > near { hx(if v < near + 0.05 { 0x86AC44 } else { 0x5C8A34 }) } else if v > mid { hx(if v < mid + 0.05 { 0x9CB468 } else { 0x7A9A52 }) } else if v > far { hx(0x7A98A0) } else if (u - 0.74).hypot(v - 0.22) < 0.1 { hx(0xF8DC80) } else { hx([0x7CB0D8, 0x90BEDC, 0xACCCDC, 0xD0D8CC, 0xE8D8B4][((v * 9.0) as usize).min(4)]) }
            }
            // somebody's grandmother
            1 => {
                let (a, w) = ((u - 0.5) / 0.2, (v - 0.42) / 0.26);
                if a.hypot(w) < 1.0 && v > 0.3 { if (v - 0.42).abs() < 0.03 && ((u - 0.5).abs() - 0.08).abs() < 0.03 { hx(0x2A1E1A) } else if (v - 0.56).abs() < 0.02 && (u - 0.5).abs() < 0.05 { hx(0x9A4A40) } else if a > 0.45 { hx(0xC0906E) } else { hx(0xE8C4A4) } } else if a * a + w * w < 1.7 && v < 0.62 { hx(if a + w < -0.9 { 0x6E4630 } else { 0x442A1E }) } else if v > 0.7 && (u - 0.5).abs() < 0.36 { if (u - 0.5).abs() < 0.07 && v < 0.82 { hx(0xE8E0D0) } else { hx(if u < 0.42 { 0x8E2C38 } else { 0x661E2A }) } } else { hx(if p.fleck(x, y, 3, 0.4) > 0 { 0x5A6852 } else { 0x465242 }) }
            }
            2 => { let (gx, gy) = ((u * 4.0) as i32, (v * 3.0) as i32); if (u * 25.0) as i32 % 6 == 5 || (v * 25.0) as i32 % 8 == 7 { hx(0x1E1C20) } else { hx([0xCC3A28, 0xECBE3A, 0x2458A0, 0xEDE6D6, 0xEDE6D6][(p.h(gx, gy, 1) * 5.0) as usize % 5]) } }
            // a sail, and what it goes over
            _ => {
                let wave = (x + (y / 2) * 3) % 7;
                if v > 0.6 { hx(if wave < 2 { 0x8EB8C4 } else if wave == 2 { 0x4A86A4 } else if v > 0.8 { 0x1E4A6C } else { 0x2C6286 }) } else if v > 0.54 && (u - 0.52).abs() < 0.2 { hx(0x5E3A22) } else if (u - 0.5).abs() < 0.03 && v > 0.2 { hx(0x4A3220) } else if v > 0.24 && v < 0.52 && u > 0.53 && u < 0.53 + (v - 0.2) { hx(0xF6EEDC) } else if v > 0.28 && v < 0.52 && u < 0.47 && u > 0.47 - (v - 0.24) * 0.7 { hx(0xD0C4AC) } else { hx([0xC8B088, 0xDCC49C, 0xEAD8B8][((v * 5.0) as usize).min(2)]) }
            }
        };
        c.a(255)
    });
}

/// A frame `w` texels broad round a picture, lit above and to the left: the tone of a texel of it. Nothing inside it.
fn rail(x: i32, y: i32, w: i32) -> Option<i32> {
    let e = x.min(N - 1 - x).min(y).min(N - 1 - y);
    let up = x == e || y == e;
    (e < w).then_some(if e == 0 { if up { 5 } else { 1 } } else if e == w - 1 { if up { 1 } else { 5 } } else { 4 })
}

/// Every painting there is: the first ones here, then what is built with and what grows.
fn every() -> impl Iterator<Item = &'static (&'static str, Paint)> {
    LIST.iter().chain(build::LIST).chain(wild::LIST).chain(paper::LIST).chain(soot::LIST).chain(nest::LIST)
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

/// Pictures without joints or grain running through them: neighbouring blocks may show different
/// parts of one, and then nothing repeats across a hillside or a long wall.
pub fn shuffles(layer: u16) -> bool {
    static M: OnceLock<Vec<bool>> = OnceLock::new();
    M.get_or_init(|| {
        let set = [
            "grass_top", "grass_side", "dirt", "coarse_dirt", "gravel", "mud", "sand", "red_sand", "clay", "moss", "snow", "stone", "deepstone", "granite", "basalt", "limestone",
            "chalk", "marble", "black_marble", "slate_rock", "moss_rock", "lichen_rock", "obsidian", "cinder", "cinder_red", "magma", "ash", "salt_crust", "cracked_earth", "peat", "podzol", "litter",
            "needles", "glacier", "frost_soil", "glow_moss", "mycelium", "green_wall", "concrete", "concrete_dark", "concrete_white", "asphalt", "terrazzo", "carpet_office", "hedge", "bio_flesh", "bio_vein", "bio_bone",
            "umber", "hide_black",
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
        // whatever can be asked of a picture can be asked of all of them, with a name or without
        for k in 0..a.len() as u16 {
            let _ = (marks(k), shuffles(k), mean(k), out(k));
        }
    }
}
