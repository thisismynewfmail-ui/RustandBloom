//! What lies underfoot and what stands out of it: turf, earth, sand, broken stone, and the rock in the mountain.
//! Drawn as one would by hand: the tone of the whole first, then lump upon lump with its light and its shadow, and the few
//! flecks last. A mass of rock is not a wall: its cracks stop somewhere.

use super::cut::Pieces;
use super::*;

/// A picture that has tones and no colours yet: for every texel a step of the ramp, and eight times which stuff it is.
pub(super) struct Draft(Vec<i32>);

impl Draft {
    pub fn at(&self, x: i32, y: i32) -> i32 {
        self.0[(wrap(y) * N + wrap(x)) as usize]
    }
    pub fn put(&mut self, x: i32, y: i32, t: i32) {
        self.0[(wrap(y) * N + wrap(x)) as usize] = t;
    }
    /// Some texels in a row, from here to the right.
    pub fn dash(&mut self, x: i32, y: i32, w: i32, t: i32) {
        (0..w).for_each(|k| self.put(x + k, y, t));
    }
    /// A lump lies down on what is there, `half` its size to either side: light on its back and its left, dark on the other
    /// side, and `under` it, to the right and below, what it throws on the first stuff (less than nought: nothing).
    pub fn lump(&mut self, p: &P, i: i32, at: (f32, f32), half: (f32, f32), stuff: i32, tone: i32, under: i32) {
        let (x0, y0) = (at.0.floor() as i32, at.1.floor() as i32);
        let on = |dx: i32, dy: i32| {
            let (u, v) = (((x0 + dx) as f32 + 0.5 - at.0) / half.0, ((y0 + dy) as f32 + 0.5 - at.1) / half.1);
            u.abs().powf(2.4) + v.abs().powf(2.4) < 1.0 + (p.h(i * 61 + dx, dy, 77) - 0.5) * 0.6
        };
        let (mx, my) = (half.0.ceil() as i32 + 1, half.1.ceil() as i32 + 1);
        for dy in -my..=my + 1 {
            for dx in -mx..=mx + 1 {
                let (l, u) = (on(dx - 1, dy), on(dx, dy - 1));
                if on(dx, dy) {
                    let (r, d) = (on(dx + 1, dy), on(dx, dy + 1));
                    let t = match ((!l) as i32 + (!u) as i32, (!r) as i32 + (!d) as i32) { (a, 0) => a, (0, b) => -b, _ => 0 };
                    self.put(x0 + dx, y0 + dy, stuff * 8 + (tone + t).clamp(1, 6));
                } else if under >= 0 && (u || l) {
                    self.put(x0 + dx, y0 + dy, if u { under } else { under + 1 });
                }
            }
        }
    }
}

impl Pieces {
    /// How many steps this way until one is out of the piece, `most` at the most.
    pub fn reach(&self, x: i32, y: i32, dx: i32, dy: i32, most: i32) -> i32 {
        let own = self.at(x, y);
        (1..most).find(|k| self.at(x + dx * k, y + dy * k) != own).unwrap_or(most)
    }
}

impl P {
    pub(super) fn draft(&self, f: impl Fn(&P, i32, i32) -> i32) -> Draft {
        Draft((0..N * N).map(|i| f(self, i % N, i / N)).collect())
    }
    pub(super) fn colour(&mut self, d: &Draft, rs: &[Ramp]) {
        self.paint(|_, x, y| rs[(d.at(x, y) / 8) as usize].at(d.at(x, y) % 8));
    }
    /// Tiling noise with so many cells across and so many down.
    pub(super) fn nn(&self, x: i32, y: i32, nx: i32, ny: i32, k: i64) -> f32 {
        let (u, v) = ((x as f32 + 0.5) * nx as f32 / N as f32, (y as f32 + 0.5) * ny as f32 / N as f32);
        let (i, j) = (u.floor(), v.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let g = |a: i32, b: i32| self.h((i as i32 + a).rem_euclid(nx), (j as i32 + b).rem_euclid(ny), k);
        let l = |p: f32, q: f32, t: f32| p + (q - p) * t;
        l(l(g(0, 0), g(1, 0), s(u - i)), l(g(0, 1), g(1, 1), s(u - i)), s(v - j))
    }
    /// Every row is cut into dashes of `a` to `b` texels, no two rows alike: which one is this? (A number for `h`.)
    pub(super) fn dash(&self, x: i32, y: i32, a: i32, b: i32, k: i64) -> i32 {
        let at = wrap(x + (self.h(y, 0, k) * N as f32) as i32);
        let (mut i, mut end) = (0, 0);
        loop {
            end += a + (self.h(y, i + 1, k) * (b - a + 1) as f32) as i32;
            // (what is left over at the end belongs to the last)
            if at < end || end + a > N { return y * 20 + i }
            i += 1;
        }
    }
    /// What a dash is worth: a step darker, a step lighter, mostly nothing.
    pub(super) fn streak(&self, x: i32, y: i32, k: i64, dark: f32, light: f32) -> i32 {
        let v = self.h(self.dash(x, y, 2, 5, k), 7, k + 1);
        if v < dark { -1 } else if v > 1.0 - light { 1 } else { 0 }
    }

    /// Turf from above: blades lying over one another, most of them alike, tufts with the sun on them, and beside each a
    /// glimpse of the dark. Grey: the climate gives it its green.
    pub(super) fn turf(&mut self) {
        let mut d = self.draft(|p, x, y| {
            let v = p.h(p.dash(x, y, 2, 5, 1), 0, 2) + (p.nn(x, y, 4, 5, 3) - 0.5) * 0.42;
            if v < 0.15 { 2 } else if v > 0.78 { 4 } else { 3 }
        });
        let mut q = Rng::new(self.s);
        for i in 0..68 {
            let (x, y) = (q.int(0, 31), q.int(0, 31));
            if i < 12 {
                d.dash(x, y, q.int(1, 2), 1);
            } else {
                // (never two rows of light one upon the other, that makes a blot)
                if d.at(x, y - 1) > 4 || d.at(x + 1, y - 1) > 4 || d.at(x, y + 1) > 4 || d.at(x + 1, y + 1) > 4 { continue }
                d.dash(x, y, q.int(2, 3), if q.chance(0.55) { 6 } else { 5 });
                if q.chance(0.22) { d.put(x + q.int(0, 1), y + 1, 1) }
            }
        }
        let r = green();
        self.each(|_, x, y| r.at(d.at(x, y)).a(TINT));
    }
    /// The turf hangs over the edge of what is painted: light where it bends, dark where it ends, long blades here and there,
    /// and its shadow on the earth.
    pub(super) fn overhang(&mut self) {
        let r = green();
        for x in 0..N {
            let long = self.h(x, 1, 31) < 0.20;
            let d = 5 + (self.h(x / 3, 2, 31) * 3.6) as i32 + (self.h(x, 3, 31) * 2.4) as i32 + if long { 3 } else { 0 };
            let own = match self.h(x, 4, 31) { v if v < 0.26 => -1, v if v > 0.76 => 1, _ => 0 };
            for y in 0..d {
                let t = if y == 0 { 5 } else if y == d - 1 && !long { 1 } else if y * 3 < d { 4 + own.min(0) } else if y * 3 < d * 2 { 3 + own } else { 2 + own.max(0) + long as i32 };
                self.c.put(x, y, r.at(t).a(TINT));
            }
            for (k, v) in [0.40, 0.58, 0.80].iter().enumerate() {
                let c = self.c.rgb(x, d + k as i32);
                self.c.set(x, d + k as i32, c.scale(*v));
            }
        }
    }

    /// Loose stuff. What holds together lies in crumbs, and there are `pebbles` in it; what is fine (little `contrast`) is even,
    /// but for a few dashes and single grains.
    pub(super) fn soil(&mut self, base: Rgb, contrast: f32, pebbles: f32) {
        if contrast < 0.66 {
            let r = tones(base, 0.26 + contrast * 0.50);
            return self.paint(|p, x, y| {
                let g = p.h(x, y, 4);
                r.at(3 + if g < pebbles * 0.35 { -2 } else if g > 1.0 - pebbles * 0.35 { 2 } else { p.streak(x, y, 1, 0.17, 0.13) })
            });
        }
        self.crumbs(base, base.shift(0.03, 1.0, 0.0), 0.48 + 0.40 * contrast, 15, (pebbles * 70.0) as i32);
    }
    /// Earth, with grey stones in it.
    pub(super) fn earth(&mut self, base: Rgb, contrast: f32, stones: i32) {
        self.crumbs(base, base.shift(0.065, 0.48, 0.0), 0.48 + 0.40 * contrast, 15, stones);
    }
    pub(super) fn crumbs(&mut self, base: Rgb, grit: Rgb, punch: f32, crumbs: i32, stones: i32) {
        let rs = [tones(base, punch), tones(grit, punch)];
        let mut d = self.draft(|p, x, y| {
            let deep = p.nn(x, y, 5, 7, 3) + (p.h(p.dash(x, y, 2, 4, 5), 1, 5) - 0.5) * 0.5 < 0.34;
            (3 - deep as i32 + p.streak(x, y, 1, 0.16, if deep { 0.0 } else { 0.14 })).max(1)
        });
        let mut q = Rng::new(self.s);
        for (i, at) in spread(&mut q, crumbs).into_iter().enumerate() {
            let a = q.range(1.4, 3.2);
            let tone = if q.chance(0.30) { 2 } else { 3 };
            d.lump(self, i as i32, at, (a, (a * q.range(0.50, 0.78)).max(1.1)), 0, tone, if q.chance(0.4) { 0 } else { 1 });
        }
        for i in 0..stones {
            let at = (q.f32() * 32.0, q.f32() * 32.0);
            d.lump(self, 90 + i, at, (q.range(1.0, 1.9), q.range(0.9, 1.3)), 1, 4, 0);
        }
        self.colour(&d, &rs);
    }
    /// Fine stuff that wind or water has gone over: long low ripples, light on this side and dark on that, and single grains.
    pub(super) fn drift(&mut self, base: Rgb, punch: f32, waves: i32, grains: i32) {
        let r = tones(base, punch);
        let mut d = self.draft(|p, x, y| 3 + p.streak(x, y, 1, 0.10, 0.08));
        let mut q = Rng::new(self.s);
        for i in 0..waves {
            let (x, mut y, l) = (q.int(0, 31), i * N / waves + q.int(0, 1), q.int(8, 17));
            for k in 0..l {
                if k > 1 && k < l - 2 && q.chance(0.22) { y += if q.chance(0.5) { 1 } else { -1 } }
                d.put(x + k, y, 4);
                // (it is thin at both ends)
                if k > 0 && k < l - 1 { d.put(x + k, y + 1, 2) }
            }
        }
        for _ in 0..grains {
            d.put(q.int(0, 31), q.int(0, 31), if q.chance(0.6) { 1 } else { 5 });
        }
        self.colour(&d, &[r]);
    }
    /// Ground that has dried and parted: stones of earth, dark cracks between them, each lit from the left and falling away to
    /// the right in ragged steps. Cobbles are nothing else, only rounder.
    pub(super) fn clods(&mut self, r: &Ramp, joint: Rgb, n: i32, sq: f32, gap: f32) {
        let ids = self.strewn(n, sq, gap);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                // where the crack is wide one sees its bottom
                let open = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(a, b)| ids.at(x + a, y + b) < 0).count();
                return if open > 2 { joint.shift(0.055, 1.1, 0.0) } else { joint };
            }
            let lit = ids.reach(x, y, -1, 0, 5).min(ids.reach(x, y, 0, -1, 5)).min(ids.reach(x, y, -1, -1, 5));
            let dim = ids.reach(x, y, 1, 0, 5).min(ids.reach(x, y, 0, 1, 5)).min(ids.reach(x, y, 1, 1, 5));
            let q = p.h(p.dash(x, y, 1, 3, 6), 0, 6);
            let own = match p.h(id, 0, 3) { v if v < 0.24 => -1, v if v > 0.86 => 1, _ => 0 };
            let t = if lit < dim {
                match lit { 1 => 5, 2 if q < 0.55 => 5, 2 => 4, 3 if q < 0.6 => 4, _ => 3 + own }
            } else if dim < lit {
                match dim { 1 if q < 0.45 => 1, 1 => 2, 2 if q < 0.65 => 2, _ => 3 + own }
            } else {
                3 + own
            };
            r.at((t + if (3..5).contains(&t) { p.streak(x, y, 8, 0.10, 0.07) } else { 0 }).max(1))
        });
    }
    pub(super) fn cobble(&mut self, base: Rgb, mortar: Rgb, n: i32) {
        let r = tones(base, 0.68);
        self.clods(&r, tones(base, 1.0).at(0).mix(mortar, 0.15).scale(0.88), n, 0.40, if n > 5 { 0.16 } else { 0.125 });
    }
    /// Small stones of several kinds, heaped as they fell on dark ground, with holes where there are none.
    pub(super) fn scree(&mut self, kinds: &[u32], ground: Rgb, n: i32) {
        let mut rs = vec![tones(ground, 0.55)];
        rs.extend(kinds.iter().map(|k| tones(hx(*k), 0.75)));
        let mut d = self.draft(|p, x, y| if p.h(p.dash(x, y, 2, 5, 1), 0, 1) < 0.32 { 1 } else { 3 });
        let mut q = Rng::new(self.s);
        for (i, at) in spread(&mut q, n).into_iter().enumerate() {
            let a = q.range(1.5, 3.3);
            d.lump(self, i as i32, at, (a, (a * q.range(0.55, 0.9)).max(1.2)), 1 + q.int(0, kinds.len() as i32 - 1), 3 - q.int(0, 2) / 2, 0);
        }
        // a stone is not of one tone either
        let d = self.draft(|p, x, y| { let v = d.at(x, y); if v < 8 { v } else { v / 8 * 8 + (v % 8 + p.streak(x, y, 3, 0.18, 0.14)).clamp(1, 6) } });
        self.colour(&d, &rs);
    }

    /// Pieces as rock breaks, so many across and so many down, angular and leaning a little: how near a texel is to the edge of
    /// one, and which it is.
    fn shard(&self, x: i32, y: i32, nx: i32, ny: i32) -> (f32, i32) {
        let (wx, wy) = (N as f32 / nx as f32, N as f32 / ny as f32);
        let (px, py) = ((x as f32 + 0.5) / wx, (y as f32 + 0.5) / wy);
        let (ix, iy) = (px.floor() as i32, py.floor() as i32);
        let (mut a, mut b, mut id) = (99.0f32, 99.0f32, 0);
        for dy in -2..=2 {
            for dx in -2..=2 {
                let (gx, gy) = ((ix + dx).rem_euclid(nx), (iy + dy).rem_euclid(ny));
                let ey = (py - (iy + dy) as f32 - 0.5 - (self.h(gx, gy, 52) - 0.5) * 0.9) * wy;
                let ex = (px - (ix + dx) as f32 - 0.5 - (self.h(gx, gy, 51) - 0.5) * 0.9) * wx + ey * 0.4;
                let (ex, ey) = (ex.abs() * wy / wx * 1.25, ey.abs());
                let d = ex.max(ey).max((ex + ey) * 0.74);
                if d < a { b = a; a = d; id = gy * nx + gx } else if d < b { b = d }
            }
        }
        (b - a, id)
    }
    /// Rock as it stands in the mountain: broken faces, each of one tone, lit where it comes forward and dark where it goes back.
    /// A crack runs between some of them, and stops.
    pub(super) fn crag(&mut self, base: Rgb, contrast: f32, across: i32, down: i32, cracks: f32) {
        let r = tones(base, 0.42 + 0.50 * contrast);
        let ids = self.pieces(|p, x, y| p.shard(x, y, across, down).1);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            let q = p.h(p.dash(x, y, 1, 4, 4), 0, 4);
            let (l, u, rr, d) = (ids.at(x - 1, y) != id, ids.at(x, y - 1) != id, ids.at(x + 1, y) != id, ids.at(x, y + 1) != id);
            if (rr || d) && p.nn(x, y, 3, 4, 5) > 1.0 - cracks {
                return r.at((q < 0.30) as i32);
            }
            let own = match p.h(id, 0, 3) { v if v < 0.30 => -1, v if v > 0.74 => 1, _ => 0 };
            let t = match ((l || u), (rr || d)) {
                (true, false) => if l && u || q < 0.35 { 2 } else { 1 },
                (false, true) => if q < 0.35 { -2 } else { -1 },
                _ => p.streak(x, y, 6, 0.14, 0.09),
            };
            r.at((3 + own + t).clamp(1, 5))
        });
    }
    /// Rock that was laid down, bed over bed: each has a lit lip and a dark foot, none is quite level, and here and there one has
    /// parted. `high` says how thick they are (32 together), `rs` of what in turn.
    pub(super) fn beds(&mut self, rs: &[Ramp], high: &[i32], wave: f32, parted: f32) {
        let n = high.len() as i32;
        let top = |p: &P, i: i32, x: i32| {
            let q = p.nn(x, 0, 3, 1, 9) * wave + p.nn(x, 0, 6, 1, 20 + i.rem_euclid(n) as i64) * 2.4;
            high.iter().take(i.rem_euclid(n) as usize).sum::<i32>() + i.div_euclid(n) * N + (q - wave * 0.5 - 1.2).round() as i32
        };
        self.paint(|p, x, y| {
            let i = (-n..n * 2).rev().find(|i| top(p, *i, x) <= y).unwrap_or(0);
            let (a, b, own) = (y - top(p, i, x), top(p, i + 1, x) - 1 - y, i.rem_euclid(n));
            let r = &rs[own as usize % rs.len()];
            let v = p.h(p.dash(x, y, 2, 6, 1), own, 2);
            let part = (p.h(own, 5, 3) * 32.0) as i32;
            if p.h(own, 6, 3) < parted && a > 0 {
                if x == part { return r.at(if b == 0 { 0 } else { 1 }) }
                if x == wrap(part + 1) { return r.at(4) }
            }
            let shade = if p.h(own, 7, 3) < 0.3 { -1 } else { 0 };
            r.at((if b == 0 { if v < 0.7 { 1 } else { 2 } } else if a == 0 { if v < 0.75 { 5 } else { 4 } } else if b == 1 && v < 0.5 { 2 } else if a == 1 && v > 0.6 { 4 } else { 3 + shade + if v < 0.14 { -1 } else if v > 0.90 { 1 } else { 0 } }).max(0))
        });
    }
}

/// So many places, strewn evenly: one in every field of a grid, but not in its middle, and in no order.
fn spread(q: &mut Rng, n: i32) -> Vec<(f32, f32)> {
    let nx = (n as f32).sqrt().ceil() as i32;
    let ny = (n + nx - 1) / nx;
    let mut v: Vec<(f32, f32)> = (0..n).map(|i| (((i % nx) as f32 + q.range(-0.1, 1.1)) * 32.0 / nx as f32, ((i / nx) as f32 + q.range(-0.1, 1.1)) * 32.0 / ny as f32)).collect();
    q.shuffle(&mut v);
    v
}

/// Grey that will be green: a little yellower than the climate has it where the light is, a little colder where it is not.
fn green() -> Ramp {
    let r = tones(hx(0xB4B4B4), 1.05);
    Ramp(std::array::from_fn(|i| {
        let (c, [a, b]) = (r.0[i], [[0.86, 0.96], [0.88, 0.97], [0.94, 0.98], [1.0, 1.0], [1.03, 0.94], [1.10, 0.86], [1.16, 0.80]][i]);
        Rgb((c.0 as f32 * a).min(255.0) as u8, c.1, (c.2 as f32 * b) as u8)
    }))
}
impl P {
    /// What has settled on it in patches: moss, lichen, frost. Where one ends it stands up a little, light above, dark below.
    pub(super) fn grown(&mut self, r: &Ramp, share: f32, n: i32, k: i64) {
        let least = 0.5 + (0.5 - share) * 0.75;
        let on = self.draft(|p, x, y| (p.nn(x, y, n, n + 1, k) * 0.70 + p.h(p.dash(x, y, 2, 4, k + 1), 0, k) * 0.30 > least) as i32);
        self.over(|p, x, y, c| {
            if on.at(x, y) == 0 {
                return if on.at(x, y - 1) == 1 { c.scale(0.60) } else { c };
            }
            let (u, l, d) = (on.at(x, y - 1) == 0, on.at(x - 1, y) == 0, on.at(x, y + 1) == 0);
            r.at(3 + if d { -1 } else if u || l { 1 } else { p.streak(x, y, k + 2, 0.24, 0.16) })
        });
    }
    /// Something strewn over what is there: `n` lumps of these sizes, `flat` how much lower than broad, of the stuffs in turn.
    pub(super) fn strew(&mut self, n: i32, size: (f32, f32), flat: f32, rs: &[Ramp]) {
        let (mut d, mut q) = (self.draft(|_, _, _| 0), Rng::new(self.s ^ 0x57));
        for (i, at) in spread(&mut q, n).into_iter().enumerate() {
            let a = q.range(size.0, size.1);
            d.lump(self, i as i32, at, (a, (a * flat).max(1.0)), 1 + i as i32 % rs.len() as i32, 3, -1);
        }
        self.over(|_, x, y, c| match d.at(x, y) {
            // (each has a line of shadow under it)
            0 => if d.at(x, y - 1) > 0 { c.scale(0.62) } else { c },
            v => rs[(v / 8 - 1) as usize].at(v % 8),
        });
    }
    /// Flat chips of two or three texels, a corner off here and there.
    pub(super) fn chips(&mut self, n: i32, kinds: &[u32]) {
        let mut q = Rng::new(self.s ^ 0xC41);
        for (i, (x, y)) in spread(&mut q, n).into_iter().enumerate() {
            let (w, h, off) = (q.int(1, 3), q.int(1, 2), q.int(0, 7));
            for k in (0..w * h).filter(|k| w * h < 4 || *k != off) {
                self.c.set(wrap(x as i32 + k % w), wrap(y as i32 + k / w), hx(kinds[i % kinds.len()]));
            }
        }
    }
    /// Leaves that have come down, one upon another, each of its own colour, one half in the light and one not, the dark between.
    pub(super) fn fallen(&mut self, kinds: &[u32], under: Rgb, n: i32) {
        let mut rs = vec![tones(under, 0.9)];
        rs.extend(kinds.iter().map(|k| tones(hx(*k), 0.95)));
        let mut d = self.draft(|p, x, y| (p.h(p.dash(x, y, 2, 4, 1), 0, 1) < 0.6) as i32 * 2);
        let mut q = Rng::new(self.s);
        for (cx, cy) in spread(&mut q, n) {
            let (l, w) = (q.range(2.5, 4.0), q.range(1.2, 1.9));
            let ((s, c), stuff, own) = (q.range(0.0, std::f32::consts::PI).sin_cos(), q.int(1, kinds.len() as i32), q.int(-1, 1));
            for dy in -5..=5 {
                for dx in -5..=5 {
                    let (x, y) = ((cx.floor() as i32 + dx) as f32 + 0.5 - cx, (cy.floor() as i32 + dy) as f32 + 0.5 - cy);
                    let (u, v) = (x * c + y * s, (y * c - x * s) * (s - c).signum());
                    if u.abs() < l && v.abs() < w * (1.0 - (u / l).powi(2)) + 0.15 {
                        let t = 3 + own + if v > 0.35 { 1 } else if v < -0.45 { -1 } else { 0 };
                        d.put(cx.floor() as i32 + dx, cy.floor() as i32 + dy, stuff * 8 + t.clamp(1, 6));
                    }
                }
            }
        }
        self.colour(&d, &rs);
    }
    /// Crystals standing side by side: each has a light face and a dark one and a bright edge where they meet.
    pub(super) fn gems(&mut self, base: Rgb, n: i32, glow: f32) {
        let r = tones(base, 1.25);
        self.each(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, n, 0.85);
            if e < 0.08 { return r.at((p.h(x, y, 6) < 0.4) as i32).a(255) }
            let (q, own) = (ox * 0.8 + oy * 0.35 + (p.h((id * 9973.0) as i32, 1, 5) - 0.5) * 0.3, (id * 997.0) as i32 % 3 - 1);
            let t = if q.abs() < 0.07 { 6 } else if q < 0.0 { 4 + own.max(0) } else { 2 + own.min(0) + (oy < -0.15) as i32 };
            r.at(if e < 0.16 { t - 1 } else { t }).a(if id > 1.0 - glow { GLOW } else { 255 })
        });
    }
}
