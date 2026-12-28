//! What grows, and what it grows on: rock in bands, burnt and frozen ground, caves, bark, leaves,
//! flowers, and a few things in the Blight that would like to be flowers.

use super::*;

impl P {
    /// Rock in broad folded bands of its own colours.
    fn bands(&mut self, cs: &[u32], wave: f32) {
        let rs: Vec<Ramp> = cs.iter().map(|c| tones(hx(*c), 0.72)).collect();
        // (as many as it takes for the colours to come out even)
        let high: &[i32] = if cs.len() == 3 { &[7, 4, 6, 5, 3, 7] } else { &[5, 3, 4, 4, 3, 5, 4, 4] };
        self.beds(&rs, high, wave, 0.25);
    }
    /// Facets, as rock breaks: each face lit on its own, a dark crack round it, a finer one across.
    pub(super) fn facets(&mut self, base: Rgb, n: i32, contrast: f32, seam: f32) {
        let r = tones(base, 0.50 + 0.42 * contrast);
        let ids = self.strewn(n, 0.75, seam + 0.04);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                // (a crack is not open all along)
                return r.at(if p.n(x, y, 6, 6) > 0.36 { (p.h(x, y, 7) < 0.35) as i32 } else { 2 });
            }
            let (e2, id2, ..) = p.cell(wrap(x + 11), wrap(y + 5), n * 2, 0.6);
            let own = ((p.h(id, 0, 3) - 0.5) * 2.6 * contrast.max(0.5)).round() as i32;
            let fine = if e2 < 0.06 { -1 } else if id2 > 0.82 { 1 } else { 0 };
            r.at((3 + own + ids.edge(x, y, 2) + fine + p.fleck(x, y, 5, 0.20)).max(1))
        });
    }
    /// A crown, clump by clump: each is a heap of single leaves with the sun on it above and to the left and its own dark below, and
    /// between them one looks deep into the tree, or right through it. `n` clumps to a side, `holes` the share one sees through.
    /// `shape`: 0 small round leaves, 1 needles, 2 strings that hang, 3 broad leaves, 4 palm, 5 bamboo.
    pub(super) fn bough(&mut self, base: Option<Rgb>, n: i32, holes: f32, shape: i32, spots: Option<(Rgb, f32)>) {
        // a leaf is two to five texels, all of one tone
        const LEAF: [&[(i32, i32)]; 6] = [&[(0, 0), (1, 0), (0, 1), (1, 1)], &[(0, 0), (1, 0), (2, 0), (1, 1)], &[(0, 0), (1, 0), (1, 1)], &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)], &[(1, 0), (0, 1), (1, 1)], &[(0, 0), (1, 0)]];
        let base_ = base.unwrap_or(hx(0xA6A6A6));
        let (mut r, deep) = (tones(base_, 1.34), tones(base_, 0.96));
        // (deep in the tree it is dark and still green: a wood of black holes is a wood after a fire)
        (r.0[0], r.0[1]) = (deep.0[0], deep.0[1]);
        let a = if base.is_some() { 255 } else { TINT };
        let mut q = Rng::new(self.s ^ 0x1EAF);
        // what lies deep: leaves too, but hardly to be seen
        let mut t: Vec<i32> = (0..N * N).map(|i| (self.h(i % N / 2, i / N, 31) < 0.30) as i32).collect();
        let mut top = vec![false; (N * N) as usize];
        let mut set = |x: i32, y: i32, k: i32, on: bool| {
            let i = (wrap(y) * N + wrap(x)) as usize;
            t[i] = k.clamp(0, 6);
            top[i] = on;
        };
        let d = N as f32 / n as f32;
        // each as far from the others as it can be, but never in rows; those lower down hang over those above
        let mut crown: Vec<(i32, i32, i32)> = vec![];
        let apart = |a: i32, b: i32| ((a - b).rem_euclid(N)).min((b - a).rem_euclid(N));
        for _ in 0..n * n {
            let far = |c: &(i32, i32)| crown.iter().map(|o| apart(o.0, c.0).pow(2) + apart(o.1, c.1).pow(2)).min().unwrap_or(0);
            let (x, y) = (0..12).map(|_| (q.int(0, N - 1), q.int(0, N - 1))).max_by_key(far).expect("twelve to choose from");
            crown.push((x, y, [0, 0, -1, 0, 1][q.int(0, 4) as usize]));
        }
        crown.sort_by_key(|c| c.1);
        for (i, (cx, cy, own)) in crown.iter().copied().enumerate() {
            let way = if i % 2 == 0 { 1 } else { -1 };
            match shape {
                // a tuft that droops to both sides: strokes a texel broad, falling away from the middle of it
                1 => {
                    for (tone, share, size, by) in [(0, 0.55, 1.1, 2.0), (2, 0.42, 1.0, 1.0), (3, 0.36, 0.9, 0.0), (4, 0.28, 0.75, -1.0), (5, 0.14, 0.55, -2.0)] {
                        for _ in 0..((d * d * 0.30 * share) as i32).max(1) {
                            let u = q.range(-1.0, 1.0) * size;
                            let (x, y) = (cx + (u * d * 0.74) as i32, cy + (u.abs() * d * 0.34 + q.range(-0.34, 0.30) * d * size + by) as i32);
                            let to = if u.abs() < 0.22 { 0.0 } else { u.signum() * 0.5 };
                            let long = 3 + q.int(0, 1);
                            if tone > 1 { for k in 0..long { set(x + 1 + (k as f32 * to) as i32, y + k + 1, (tone - 3).max(0), true) } }
                            for k in 0..long { set(x + (k as f32 * to) as i32, y + k, if tone > 1 { tone + own - (k > 2) as i32 } else { 0 }, tone > 0) }
                        }
                    }
                }
                // strings hanging down, two texels broad, a leaf standing off them now to one side, now to the other
                2 => {
                    let long = (d * q.range(1.7, 2.5)) as i32;
                    for k in 0..long {
                        let (x, y) = (cx + (k / 6) * way, cy - long / 2 + k);
                        let tone = 5 - k * 3 / long + own;
                        for (dx, dy, k) in [(2, 1, 0), (0, 0, tone), (1, 0, tone - 2)] { set(x + dx, y + dy, k, k > 0) }
                        if k % 4 == 1 { for (dx, dy, k) in [(-1, 0, tone), (-1, 1, tone - 1), (-2, 1, tone - 1)] { set(x + dx, y + dy, k, true) } }
                        if k % 4 == 3 { for (dx, dy, k) in [(2, 0, tone - 1), (2, 1, tone - 2), (3, 1, tone - 2)] { set(x + dx, y + dy, k.max(1), true) } }
                    }
                }
                // broad, pointed, folded along the rib: one half in the light, the other not, and its shadow on what is behind it
                3 => {
                    let turn = std::f32::consts::FRAC_PI_2 + [0.5, -0.9, 1.15, -0.35, 0.8, -1.2, 0.1][i % 7] + q.range(-0.15, 0.15);
                    let (sn, cs) = turn.sin_cos();
                    let (l, w) = (d * q.range(0.86, 1.05), d * q.range(0.36, 0.44));
                    let m = d as i32 + 2;
                    for (off, dark) in [(1, true), (0, false)] {
                        for dy in -m..=m {
                            for dx in -m..=m {
                                let (u, v) = (dx as f32 * cs + dy as f32 * sn, -(dx as f32) * sn + dy as f32 * cs);
                                let half = w * (1.0 - (u / l + 0.12).abs().powf(1.8));
                                if u.abs() > l || v.abs() > half + 0.2 { continue }
                                let up = if cs > 0.0 { -v } else { v };
                                let vein = (u - v.abs() * 0.8).rem_euclid(3.4) < 1.0;
                                let k = if v.abs() < 0.5 { 5 } else if up > 0.0 { 4 - vein as i32 } else if half - v.abs() < 0.8 { 1 } else { 3 - vein as i32 };
                                set(cx + dx + off, cy + dy + off, if dark { 0 } else { k + own }, !dark);
                            }
                        }
                    }
                }
                // fingers three texels broad, a bundle of them falling from one place: light, middle and dark side by side
                4 => {
                    for (j, to) in [-0.95f32, 0.9, -0.55, 0.5, -0.12].iter().enumerate() {
                        let long = d * q.range(1.25, 1.7);
                        for k in 0..long as i32 {
                            let f = k as f32 / long;
                            // it goes out first and bends down later
                            let (x, y) = (cx + (to * long * (f - f * f * 0.38)) as i32, cy - d as i32 / 2 + (long * (f * f * 0.62 + f * (0.62 - to.abs() * 0.42))) as i32);
                            let w = if f > 0.86 { 1 } else if f > 0.62 { 2 } else { 3 };
                            set(x + w, y + 1, 0, false);
                            for q in 0..w { set(x + q, y, [5, 4, 2][q as usize] - (f * 2.2) as i32 + own + (j == 4) as i32, true) }
                        }
                    }
                }
                // three at a time from one knot, pointing down
                5 => {
                    let long = (d * 0.95) as i32;
                    for (to, lit) in [(-1, 5), (1, 3), (0, 4)] {
                        for k in 0..long {
                            let (x, y) = (cx + to * (k * 2 / 3 + 1), cy - long / 2 + k - to.abs());
                            let w = if k == 0 || k > long - 3 { 1 } else { 2 };
                            set(x + w, y + 1, 0, false);
                            for j in 0..w { set(x + j, y, lit - j - k * 2 / long + own, true) }
                        }
                    }
                }
                _ => {
                    let (rx, ry) = (d * 0.60, d * 0.47);
                    let many = rx * ry;
                    for (tone, share, size, by) in [(0, 0.8, 1.05, 1.6), (2, 0.72, 1.0, 0.5), (3, 0.62, 0.94, -0.3), (4, 0.56, 0.80, -1.0), (5, 0.32, 0.62, -1.7)] {
                        for _ in 0..((many * share) as i32).max(1) {
                            let (w, l) = (q.f32() * std::f32::consts::TAU, q.f32().sqrt() * size);
                            let (x, y) = (cx + (w.cos() * l * rx + by * 0.8).round() as i32, cy + (w.sin() * l * ry + by).round() as i32);
                            let leaf = LEAF[q.int(0, 5) as usize];
                            // under each of them it is darker
                            if tone > 1 { for (dx, dy) in leaf { set(x + dx + 1, y + dy + 1, (tone - 3).max(0) + (tone == 5) as i32, true) } }
                            for (dx, dy) in leaf { set(x + dx, y + dy, if tone > 1 { tone + own } else { 0 }, tone > 0) }
                        }
                    }
                }
            }
        }
        // one sees through where it is deepest, a few texels at a time
        let mut deep: Vec<(i32, usize)> = (0..(N * N) as usize).filter(|i| !top[*i]).map(|i| { let (x, y) = (i as i32 % N, i as i32 / N); (((self.n(x, y, 7, 3) * 0.75 + self.h(x / 2, y / 2, 3) * 0.25) * 4096.0) as i32, i) }).collect();
        deep.sort_unstable();
        self.each(|_, x, y| r.at(t[(y * N + x) as usize]).a(a));
        for (_, i) in deep.iter().take((holes * (N * N) as f32) as usize) { self.c.px[*i] = [0; 4] }
        // blossom, or young leaves of another colour: on top of it all, where the sun is
        if let Some((c, share)) = spots {
            const PETALS: [&[(i32, i32, i32)]; 3] = [&[(0, 0, 5), (1, 0, 4), (0, 1, 4), (1, 1, 2)], &[(0, 0, 5), (1, 0, 5), (0, 1, 5), (1, 1, 3), (2, 1, 4), (0, 2, 4), (1, 2, 2)], &[(1, 0, 5), (2, 0, 4), (0, 1, 5), (1, 1, 4), (2, 1, 3), (1, 2, 2)]];
            let b = tones(c, 0.95);
            for (cx, cy, _) in crown {
                for _ in 0..(share * 4.0 + q.f32()) as i32 {
                    let (x, y) = (cx + (q.range(-0.60, 0.42) * d) as i32, cy + (q.range(-0.55, 0.25) * d) as i32);
                    let one = PETALS[q.int(0, 2) as usize];
                    for (dx, dy, _) in one { let c = self.c.rgb(wrap(x + dx + 1), wrap(y + dy + 1)); if self.c.get(wrap(x + dx + 1), wrap(y + dy + 1))[3] > 0 { self.c.put(wrap(x + dx + 1), wrap(y + dy + 1), c.scale(0.62).a(a)) } }
                    for (dx, dy, k) in one { self.c.set(wrap(x + dx), wrap(y + dy), b.at(*k)) }
                }
            }
        }
    }
    /// Flowers on stems: how many, how tall, what sort of head.
    fn posy(&mut self, stems: &[(i32, i32)], head: i32, petal: Rgb, eye: Rgb, leaf: Rgb) {
        let (r, e, g) = (tones(petal, 1.18), tones(eye, 1.0), tones(leaf, 1.15));
        for (i, (x, h)) in stems.iter().enumerate() {
            let (x, h) = (*x, *h);
            self.stalk(x, h, leaf, false);
            // long leaves from the ground, one to each side
            if h > 9 {
                let side = if i % 2 == 0 { -5 } else { 3 };
                self.stamp(x + side, 23, if side < 0 { "5..../54.../.43../.443./..43./..433/...32/...32" } else { "...5/..54/..53/.543/.43./542./43../32.." }, &[&g]);
            }
            let top = 31 - h;
            match head {
                // a spire of bells, buds above and open ones below, left and right by turns, with a dark mouth each
                1 => {
                    let rows = (h / 5).clamp(2, 4);
                    for y in top..top + rows * 4 { self.c.set(x, y, g.at(4)); self.c.set(x + 1, y, g.at(2)); }
                    self.stamp(x - 1, top - 5, ".5../.54./54../.543/542./..32", &[&r]);
                    for k in 0..rows {
                        self.stamp(x - 3, top + k * 4, ".55/554/543/EE.", &[&r, &r, &e]);
                        self.stamp(x + 2, top + k * 4 + 2, "54./443/432/.EE", &[&r, &r, &e]);
                    }
                }
                // a globe of many small ones
                2 => for dy in -5..=5i32 {
                    for dx in -5..=5i32 {
                        let d = ((dx * dx + dy * dy) as f32).sqrt();
                        if d > 5.3 { continue }
                        // each has four petals round an eye, and they stand in rows that are not quite rows
                        let (u, v) = ((dx + dy / 3 + 30) % 3, (dy + 30) % 3);
                        let lit = (3.6 - (dx + dy) as f32 * 0.32).round() as i32;
                        self.c.set(x + dx, top + dy, if u == 1 && v == 1 && d < 4.2 && self.h(x + dx, dy, 5) < 0.55 { e.at(4) } else { r.at((lit - if u == 2 && v == 2 { 2 } else if u == 2 || v == 2 { 1 } else { 0 }).clamp(1, 6)) });
                    }
                },
                // three petals up, three hanging, a beard on them
                3 => self.stamp(x - 4, top - 5, "....5...../...554..../.5.553.4../.554534433/.5543E4332/55554E43322/5544EDE4322/544.3E2.322/44..332..21/.3..321..1./....22.....", &[&r, &r, &e]),
                // a plume
                4 => for i in 0..17 {
                    let w: i32 = [0, 0, 1, 1, 2, 2, 2, 3, 3, 3, 3, 2, 3, 2, 2, 1, 1][i as usize];
                    for dx in -w..=w {
                        let ragged = dx == w || dx == -w;
                        if ragged && (i + dx) % 2 != 0 { continue }
                        let row = (i + dx.abs()) % 3;
                        self.c.set(x + dx, top - 7 + i, if row == 2 && (0..2).contains(&dx) { e.at(4) } else { r.at((4 - dx.signum() - (row == 0) as i32 * 2 + (row == 1) as i32).clamp(1, 5)) });
                    }
                },
                // six long points, open like a star, and what stands in the middle
                5 => self.stamp(x - 5, top - 5, ".....5....../5...554...4./554.554..443/.55455444433/..555443433./...55DE433../.5554ED43322/5554444333322/544..443..32/4...443...2./....4332..../.....32.....", &[&r, &r, &e]),
                // thin ones curling back, and long threads
                6 => self.stamp(x - 6, top - 6, "5....5..4...4/.D...55.4..D./..D..5544.D../5..D.554.D..4/55..D554D..44/.555.5544.443/..555544443../.554455443322/55..4.443..32/4..44.43.2..2/...4..33..2../..44..3...22./..3.......2..", &[&r, &r, &e]),
                // a thistle: the green cup, and the brush on it
                7 => self.stamp(x - 3, top - 5, "5.5.4.4./55554443/.5544433/.5544332/..54433./.cdcdcb./.dcdcbc./.cdcbcb./..cbcb..", &[&r, &g]),
                // a cup of petals that is only half open
                8 => self.stamp(x - 3, top - 5, "..5.4.../.55544../.555443./5554E443/554ED433/55444332/.443332./..4322../...cb...", &[&r, &g, &e]),
                // one that hangs its head
                9 => self.stamp(x - 2, top - 3, "..dc../.d..b./.cc.b./55542./55443./55443./.5.3../", &[&r, &g]),
                _ => self.bloom(x, top, petal, eye, 3),
            }
        }
    }
    /// Something soft that stands on the bottom of the sea.
    fn fan(&mut self, base: Rgb) {
        let r = tones(base, 1.2);
        let s = self.s;
        let mut tips = vec![(15.5f32, 31.0f32, 0.0f32, 0)];
        while let Some((x, y, a, gen)) = tips.pop() {
            let (mut x, mut y) = (x, y);
            let l = 8 - gen;
            for k in 0..l {
                // three texels at the root, two further up, one at the tips: light, middle and dark side by side
                let w = [3, 2, 2, 1, 1][gen as usize];
                for q in 0..w { self.c.set(x as i32 + q - w / 2, y as i32, r.at((3 + gen / 2 + (k % 3 == 1) as i32 - q * 2 + (w > 1) as i32).clamp(1, 6))) }
                if gen == 4 && k == l - 1 { for (dx, dy, t) in [(0, -1, 6), (-1, 0, 5), (1, 0, 4)] { self.c.set(x as i32 + dx, y as i32 + dy, r.at(t)) } }
                x += a.sin();
                y -= a.cos();
            }
            if gen < 4 && y > 3.0 {
                for q in [-1.0f32, 1.0] {
                    tips.push((x, y, a + q * (0.34 + 0.22 * hash01(s, &[x as i64, y as i64, q as i64])), gen + 1));
                }
            }
        }
    }
}

/// Is there anything here yet?
fn on(p: &P, x: i32, y: i32) -> bool {
    p.c.get(x, y)[3] > 0
}

#[rustfmt::skip]
pub(super) static LIST: &[(&str, Paint)] = &[
    // ---- rock
    ("slate_rock", |p| p.crag(hx(0x5A626C), 0.85, 2, 8, 0.50)),
    ("moss_rock", |p| { p.crag(hx(0x7E8078), 0.85, 3, 5, 0.52); p.grown(&tones(hx(0x5C7A30), 0.95), 0.30, 4, 8) }),
    ("lichen_rock", |p| {
        p.crag(hx(0x8A8A88), 0.80, 3, 5, 0.50);
        // round crusts of it, pale green and orange
        p.strew(17, (1.3, 3.1), 0.8, &[tones(hx(0xAEB98E), 0.62), tones(hx(0xAEB98E), 0.62), tones(hx(0xCC8A30), 0.80)]);
    }),
    ("mesa_red", |p| p.bands(&[0xB4552E, 0xC46A3A, 0xA8482A], 3.0)),
    ("mesa_cream", |p| p.bands(&[0xE2C79A, 0xD8B07A, 0xEAD6B4], 3.0)),
    ("mesa_violet", |p| p.bands(&[0x8E5A62, 0x7A4A58, 0xA06A62], 3.0)),
    ("mesa_ochre", |p| p.bands(&[0xD89A48, 0xC8843A, 0xE0AC5E], 3.0)),
    ("gneiss", |p| p.bands(&[0x74706E, 0x98928C, 0x5C5A5E, 0x8A8480], 9.0)),
    ("obsidian", |p| { p.facets(hx(0x25222F), 4, 1.4, 0.03); p.over(|p, x, y, c| { let (e, id, ox, oy) = p.cell(x, y, 4, 0.75); if e < 0.05 && id > 0.5 { hx(0x5A4A78) } else if (ox + oy + 0.35).abs() < 0.05 { hx(0x8A7AA8) } else if c.lum() < 0.05 { hx(0x0F0D17) } else { c } }) }),
    ("cinder", |p| p.clods(&tones(hx(0x3E3638), 1.05), hx(0x120F10), 6, 0.35, 0.16)),
    ("cinder_red", |p| p.clods(&tones(hx(0x7A3A2C), 1.05), hx(0x280F0B), 6, 0.35, 0.16)),
    ("magma", |p| { p.clods(&tones(hx(0x342A2C), 1.1), hx(0x342A2C), 5, 0.4, 0.13); let r = p.c.clone(); p.each(|p, x, y| { let e = p.cell(x, y, 5, 0.4).0; if e < 0.13 { hx(if e < 0.045 { 0xFFC04A } else if e < 0.09 { 0xF87A24 } else { 0xD8401A }).a(GLOW) } else { r.get(x, y) } }) }),
    ("ash", |p| p.drift(hx(0x5F5B5D), 0.95, 7, 22)),
    ("salt_crust", |p| { p.clods(&tones(hx(0xE4DDD0), 0.42), hx(0xFBF7F0), 4, 0.10, 0.10); p.over(|p, x, y, c| if (0.10..0.16).contains(&p.cell(x, y, 4, 0.10).0) { hx(0xBDB3A2) } else { c }) }),
    ("cracked_earth", |p| p.clods(&tones(hx(0xA88A62), 0.85), hx(0x3E2F20), 4, 0.18, 0.09)),
    ("peat", |p| { p.earth(hx(0x3A2C24), 1.0, 0); let r = tones(hx(0x6E5638), 0.9); p.over(|p, x, y, c| if p.h(p.dash(x, y, 2, 4, 6), 1, 6) > 0.95 { r.at(3) } else { c }) }),
    ("podzol", |p| { p.earth(hx(0x5E4630), 1.0, 2); p.strew(17, (1.1, 2.1), 0.7, &[tones(hx(0x9A6A34), 0.95), tones(hx(0x86552C), 0.95), tones(hx(0x4E6A2E), 0.95)]) }),
    ("litter", |p| p.fallen(&[0x8A5A30, 0xA0743A, 0x6E4426, 0x66502E, 0x94602E, 0x7A3C26, 0x5C4A30, 0xB06A30], hx(0x4A3423), 104)),
    ("needles", |p| {
        // needles lying as they fell, each three to six texels, mostly the same way
        p.earth(hx(0x5E4029), 0.9, 0);
        let (r, mut q) = (tones(hx(0x96693C), 0.95), Rng::new(p.s));
        for _ in 0..34 {
            let (x, y, l, up, t) = (q.int(0, 31), q.int(0, 31), q.int(3, 6), q.chance(0.72), q.int(2, 5));
            for k in 0..l { p.c.set(wrap(x + k), wrap(if up { y - k * 2 / 3 } else { y + k / 2 }), r.at(t)) }
        }
    }),
    ("glacier", |p| {
        // old ice, bed upon bed of blue, with white cracks and the deep blue beside them
        p.beds(&[tones(hx(0x8ACAE6), 0.62), tones(hx(0x6EB2DA), 0.62), tones(hx(0xA2D8EE), 0.55)], &[6, 5, 8, 4, 9], 7.0, 0.0);
        p.run(5, Way { n: 3, long: 22, wide: 0.42, bend: 0.40, fork: 0.045, lean: Some((2.2, 0.08)) }, |_, _, _, c, d| if d > 0.3 { hx(0xEAFAFF) } else if d > 0.0 { hx(0x3E80B0) } else { c });
    }),
    ("frost_soil", |p| { p.earth(hx(0x74695C), 0.8, 3); p.grown(&tones(hx(0xDCE6EE), 0.42), 0.47, 6, 8) }),
    // ---- under the ground
    ("dripstone", |p| {
        // what the water has left, running down: ridges side by side, each with its light and its dark side
        let r = tones(hx(0x9A7E66), 0.95);
        p.paint(|p, x, y| {
            let k = wrap(x + ((p.nn(0, y, 1, 4, 7) - 0.5) * 4.0).round() as i32);
            let ridge = [5, 4, 3, 2, 0, 4, 3, 1, 5, 4, 3, 3, 2, 1, 4, 3, 0, 5, 4, 3, 2, 1, 4, 3, 3, 2, 0, 5, 4, 3, 2, 1][k as usize];
            r.at((ridge + if (y + p.h(k / 4, 0, 3).mul_add(32.0, 0.0) as i32) % 16 == 0 && ridge > 1 { -1 } else if ridge > 0 { p.streak(y, x, 1, 0.16, 0.10) } else { 0 }).max(0))
        })
    }),
    ("glow_moss", |p| {
        // cushions of moss, and in it the beads that shine, each in its own dark
        p.crumbs(hx(0x2F665A), hx(0x2F665A), 0.92, 20, 0);
        let mut q = Rng::new(p.s ^ 6);
        for _ in 0..38 {
            let (x, y, big) = (q.int(0, 31), q.int(0, 31), q.chance(0.35));
            let w = if big { 3 } else { 2 };
            for dy in -1..=w { for dx in -1..=w { p.c.set(wrap(x + dx), wrap(y + dy), hx(0x143630)) } }
            for dy in 0..w { for dx in 0..w { if w == 3 && (dy == 2 || dx + dy == 2 && dy == 0) { continue } p.c.put(wrap(x + dx), wrap(y + dy), hx(if dx + dy < w - 1 { 0x7CFCD0 } else { 0x2AB890 }).a(GLOW)) } }
        }
    }),
    ("mycelium", |p| {
        p.earth(hx(0x6A5C6E), 0.8, 1);
        p.run(8, Way { n: 5, long: 28, wide: 0.55, bend: 0.45, fork: 0.20, lean: None }, |p, x, y, c, d| if d > 0.45 { hx(if p.h(x / 2, y / 2, 9) < 0.6 { 0xEADFEC } else { 0xCDBDD2 }) } else if d > 0.16 { hx(0x4A3E50) } else { c });
    }),
    ("shroom_red", |p| {
        let (r, v) = (tones(hx(0xB8242C), 0.95), tones(hx(0xEADFC8), 0.9));
        p.paint(|p, x, y| r.at(3 + p.patch(x, y, 4, 1, 0.3) + p.fleck(x, y, 2, 0.16)));
        // scraps of the veil it broke through, thick enough to have a side in the light and a shadow
        for (x, y, big) in [(2, 3, true), (14, 1, false), (22, 5, true), (9, 11, true), (28, 14, false), (18, 15, true), (2, 20, false), (11, 22, false), (24, 23, true), (5, 28, false), (17, 27, false)] {
            let art = if big { ".554./55443/54432/.331." } else { "54/42" };
            for (dy, row) in art.split('/').enumerate() { for (dx, c) in row.bytes().enumerate() { if c != b'.' { p.c.set(wrap(x + dx as i32 + 1), wrap(y + dy as i32 + 1), r.at(1)); } } }
            p.stamp(x, y, art, &[&v]);
        }
    }),
    ("shroom_blue", |p| {
        // lights sunk in the flesh of it, each in a dark ring
        let (r, l) = (tones(hx(0x2C4C86), 1.05), tones(hx(0x34B4E0), 1.0));
        p.each(|p, x, y| {
            let (_, id, ox, oy) = p.cell(x, y, 4, 0.0);
            let (d, big) = (ox.hypot(oy), 0.10 + id * 0.13);
            if id > 0.35 && d < big { return l.at(if d < big * 0.55 { 6 } else if ox + oy < 0.0 { 5 } else { 3 }).a(GLOW) }
            r.at(if id > 0.35 && d < big + 0.09 { if ox + oy < 0.0 { 0 } else { 5 } } else { 3 + p.patch(x, y, 5, 2, 0.35) + p.fleck(x, y, 3, 0.20) }).a(255)
        })
    }),
    ("shroom_stem", |p| {
        let r = tones(hx(0xD4C6A8), 0.95);
        p.paint(|p, x, y| {
            // fibres, two texels to each, and a torn skirt round it
            let skirt = (y + (p.h(x / 2, 0, 5) * 3.0) as i32) % 16;
            let v = p.h(x / 2, wrap(y + (p.h(x / 2, 0, 1) * 32.0) as i32) / 8, 2);
            r.at((3 + if v < 0.30 { -1 } else if v > 0.74 { 1 } else { 0 } - (x % 2) * (p.h(x / 2, 0, 3) > 0.5) as i32 + match skirt { 0 => 2, 1 => 1, 2 => -2, _ => 0 }).clamp(1, 6))
        })
    }),
    ("shroom_gill", |p| p.each(|p, x, y| { let l = x % 4; if l == 1 { hx(if p.h(x, y / 4, 2) < 0.2 { 0xE0BC7C } else { 0xF6E0AC }).a(GLOW) } else { hx([0xA88454, 0, 0xCCA872, 0x6A4A30][l as usize]).scale(if p.fleck(y, x, 1, 0.2) < 0 { 0.88 } else { 1.0 }).a(255) } })),
    ("crystal_blue", |p| { let r = ramp_hard(hx(0x3A8AD8)); p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.9); r.at((3.0 + (id - 0.5) * 4.0 - (ox - oy) * 3.0 + if e < 0.1 { 1.6 } else { 0.0 }) as i32).a(if id > 0.78 { GLOW } else { 255 }) }) }),
    ("crystal_green", |p| { let r = ramp_hard(hx(0x3AC07A)); p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.9); r.at((3.0 + (id - 0.5) * 4.0 - (ox - oy) * 3.0 + if e < 0.1 { 1.6 } else { 0.0 }) as i32).a(if id > 0.78 { GLOW } else { 255 }) }) }),
    // ---- bark
    ("redwood_log", |p| p.bark(hx(0x8A4A30), hx(0x46221A), 1.3)),
    ("pine_log", |p| p.bark(hx(0x9A6A4A), hx(0x4A3024), 0.9)),
    ("willow_log", |p| p.bark(hx(0x76705A), hx(0x3E3A2C), 1.2)),
    ("jungle_log", |p| { p.bark(hx(0x7E6A48), hx(0x44381F), 0.7); p.specks(4, hx(0x5E7A34)) }),
    ("mangrove_log", |p| p.bark(hx(0x6A4238), hx(0x34201C), 1.1)),
    ("acacia_log", |p| { p.bark(hx(0x8A8072), hx(0x4E463A), 1.0) }),
    ("jacaranda_log", |p| p.bark(hx(0x8E7E74), hx(0x524640), 0.8)),
    ("bamboo", |p| {
        // round canes: a stroke of light down each, a swollen joint with a dark line under it
        let r = tones(hx(0x7EA63C), 1.2);
        p.each(|p, x, y| {
            let (k, l) = (x / 8, x % 8);
            if !(1..6).contains(&l) { return [0; 4] }
            let node = (y + (p.h(k, 0, 1) * 16.0) as i32) % 16;
            let t = [0, 4, 6, 4, 3, 1][l as usize];
            r.at(match node { 0 => 1, 1 => t.min(5) + 1, 2 => 0, 15 => t - 1, _ => t - (node < 5 && l > 2) as i32 }.clamp(0, 6)).a(255)
        })
    }),
    ("cactus", |p| { let r = tones(hx(0x4A803C), 1.15); p.paint(|p, x, y| { let l = x % 8; if l == 4 && y % 6 == (x / 8) * 3 % 6 { hx(0xEEE4C0) } else { r.at([1, 2, 4, 5, 5, 4, 2, 0][l as usize] + (p.h(x / 2, y / 2, 1) > 0.8) as i32) } }) }),
    ("cactus_top", |p| {
        // ribs running to the middle, woolly there, a thorn on the back of each
        let r = tones(hx(0x4A803C), 1.1);
        p.paint(|_, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let (d, a) = (dx.hypot(dy), (dy.atan2(dx) / std::f32::consts::TAU + 1.0) * 12.0);
            if d < 2.6 { return hx(if dx + dy < 0.0 { 0xEDE4C2 } else { 0xC2B488 }) }
            let l = a.fract();
            if (l - 0.5).abs() < 0.14 && (d as i32) % 5 == 2 { return hx(0xF2EACC) }
            r.at(if l < 0.14 || l > 0.92 { 1 } else if l < 0.5 { 4 } else { 3 } + if d < 4.2 { -1 } else { 0 })
        })
    }),
    // ---- leaves. No colour of their own: the climate gives it
    ("leaves_willow", |p| p.bough(None, 5, 0.20, 2, None)),
    ("leaves_jungle", |p| p.bough(None, 5, 0.08, 3, None)),
    ("leaves_pine", |p| p.bough(Some(hx(0x5C8A54)), 4, 0.20, 1, None)),
    ("leaves_redwood", |p| p.bough(Some(hx(0x4A8248)), 5, 0.14, 1, None)),
    ("leaves_acacia", |p| p.bough(Some(hx(0x829638)), 5, 0.20, 0, None)),
    ("leaves_olive", |p| p.bough(Some(hx(0x7E8E5E)), 5, 0.20, 0, Some((hx(0xA4B086), 0.2)))),
    ("leaves_jacaranda", |p| p.bough(Some(hx(0x7C54C4)), 4, 0.14, 0, Some((hx(0xAC8CEC), 0.4)))),
    ("leaves_gold", |p| p.bough(Some(hx(0xDCA020)), 4, 0.13, 0, Some((hx(0xF2CC4C), 0.3)))),
    ("leaves_crimson", |p| p.bough(Some(hx(0xB02C1C)), 4, 0.13, 0, Some((hx(0xDC5A26), 0.3)))),
    ("leaves_bamboo", |p| p.bough(Some(hx(0x7AA63A)), 5, 0.28, 5, None)),
    ("leaves_mangrove", |p| p.bough(Some(hx(0x4C8234)), 6, 0.09, 3, None)),
    ("leaves_bloom", |p| p.bough(None, 4, 0.12, 0, Some((hx(0xEEE4E2), 0.75)))),
    // ---- what stands on the ground
    ("heather", |p| {
        p.blades(10, 9.0, 15.0, hx(0x5E703A), false, 3.0);
        // sprigs set with bells no bigger than a texel or two
        let (r, s) = (tones(hx(0xB0569C), 1.2), p.s);
        for i in 0..11i64 {
            let (x, y) = ((i * 3) as i32 - 1 + (hash01(s, &[i, 1]) * 2.0) as i32, 11 + (hash01(s, &[i, 2]) * 7.0) as i32);
            p.stamp(x, y, if i % 2 == 0 { ".5./.4./5.4/.53/4.2/.43/4.2/.32/3.1" } else { ".5/54/.3/54/42/.4/32/.2" }, &[&r]);
        }
    }),
    ("bluebell", |p| p.posy(&[(8, 15), (16, 20), (25, 14)], 1, hx(0x5266DC), hx(0x2A2E86), hx(0x4C8438))),
    ("foxglove", |p| p.posy(&[(9, 21), (21, 26)], 1, hx(0xD85AA2), hx(0x7A2456), hx(0x4C8034))),
    ("iris", |p| p.posy(&[(9, 16), (22, 21)], 3, hx(0x6440C0), hx(0xF0BC2C), hx(0x568C46))),
    ("lily_flower", |p| p.posy(&[(9, 16), (21, 23)], 5, hx(0xE4DCD6), hx(0xE09A2C), hx(0x4C8438))),
    ("spider_lily", |p| p.posy(&[(9, 17), (22, 23)], 6, hx(0xD0202A), hx(0xF0926A), hx(0x4C8438))),
    ("hydrangea", |p| p.posy(&[(7, 11), (17, 20), (26, 12)], 2, hx(0x7E9CEA), hx(0xDCE4F8), hx(0x3E7430))),
    ("peony", |p| p.posy(&[(9, 13), (22, 19)], 2, hx(0xEE8CB0), hx(0xF8DCE4), hx(0x3E7430))),
    ("wild_rose", |p| {
        p.shrub(hx(0x467A30));
        for (x, y) in [(8, 14), (17, 10), (25, 16), (13, 21), (22, 24)] { p.bloom(x, y, hx(0xE2587A), hx(0xF0C848), 3) }
    }),
    ("thistle", |p| p.posy(&[(9, 17), (22, 22)], 7, hx(0xA250C0), hx(0xD8A8E8), hx(0x6E8E60))),
    ("pampas", |p| { p.blades(10, 9.0, 18.0, hx(0xA69C50), false, 7.0); p.posy(&[(7, 20), (16, 24), (25, 19)], 4, hx(0xDCCBA4), hx(0xF2E8CE), hx(0xAA9E58)) }),
    ("clover", |p| {
        // three leaves to a stalk, a pale bow across each, and a few white heads
        let (g, w) = (tones(hx(0x528C34), 1.2), tones(hx(0xE4D4DE), 1.0));
        let s = p.s;
        for i in 0..14i64 {
            let (x, y) = ((i * 5 % 32) as i32 + (hash01(s, &[i, 1]) * 2.0) as i32 - 1, 22 + (hash01(s, &[i, 2]) * 6.0) as i32);
            for k in y + 2..32 { p.c.set(x + 2, k, g.at(1)); }
            p.stamp(x, y, if i % 2 == 0 { ".54../.532./54.54/53.42/.2..." } else { "..53./.542./453.4/43.42/.2.2." }, &[&g]);
        }
        for (x, y) in [(5, 18), (17, 16), (26, 19)] { for k in y + 3..30 { p.c.set(x + 1, k, g.at(3)); } p.stamp(x, y, ".5.4/5544/4433/.32.", &[&w]) }
    }),
    ("snowdrop", |p| p.posy(&[(6, 11), (13, 15), (20, 12), (27, 9)], 9, hx(0xE2E4EC), hx(0x8EB86A), hx(0x5A9250))),
    ("crocus", |p| p.posy(&[(7, 9), (16, 12), (25, 8)], 8, hx(0x8E5CD8), hx(0xF09C1C), hx(0x5A9240))),
    ("agave", |p| {
        // stiff leaves, broad at the foot, each with a dark thorn at its end; those at the side lie behind
        let r = tones(hx(0x74A084), 1.25);
        for (a, own) in [(-1.22f32, -1), (1.24, -1), (-1.0, 0), (1.0, -1), (-0.75, 0), (0.75, 0), (-0.45, 1), (0.48, 0), (-0.16, 1), (0.18, 0)] {
            for k in 0..21 {
                let q = k as f32;
                let (x, y) = (15.0 + a.sin() * q * 0.80, 31.0 - a.cos() * q * 1.05 + (a.abs() - 0.6).max(0.0) * q * q * 0.012);
                let w = if k < 9 { 3 } else if k < 16 { 2 } else { 1 };
                if a.abs() < 0.9 && on(p, x as i32 + w, y as i32) { p.c.set(x as i32 + w, y as i32, r.at(0)) }
                for d in 0..w { p.c.set(x as i32 + d, y as i32, if k > 18 { hx(0x4A2420) } else { r.at((4 - d + own - (k < 4) as i32).clamp(1, 6)) }); }
            }
        }
    }),
    ("aloe_bloom", |p| { p.blades(9, 9.0, 15.0, hx(0x648E54), false, 8.0); p.posy(&[(15, 23)], 4, hx(0xE4602A), hx(0xF8B83C), hx(0x7A8A50)) }),
    ("mushroom_brown", |p| {
        let (c, s) = (tones(hx(0x9A6236), 1.2), tones(hx(0xDACBAE), 1.0));
        for (x, top, w) in [(20, 17, 3), (8, 24, 2), (27, 27, 1)] { for y in top..32 { for k in 0..w { p.c.set(x + k, y, s.at((5 - k * 2 - (y == top) as i32 * 2).max(1))); } } }
        p.stamp(14, 10, ".....5554...../...555544443../..55554444333./.5555444443332/55544444333322/54444433333221/.edcdcdcbcbab.", &[&c, &s]);
        p.stamp(4, 19, "...554.../..5554443./.555444332/5544443322/.edcdcbcb.", &[&c, &s]);
        p.stamp(25, 24, ".554./55433/44332/.dcb.", &[&c, &s]);
    }),
    ("hanging_moss", |p| {
        // beards of it, two texels to a strand, the light ones in front
        let r = tones(hx(0xA8B684), 1.15);
        let s = p.s;
        for (n, own) in [(13i64, -1), (9, 1)] {
            for i in 0..n {
                let x0 = (i * 32 / n) as i32 + (hash01(s, &[i, n, 1]) * 2.0) as i32;
                let l = 8 + (hash01(s, &[i, n, 2]) * 22.0) as i32;
                for y in 0..l {
                    let x = x0 + ((y as f32 * 0.4 + i as f32 * 1.7).sin() * 0.9).round() as i32;
                    let tone = 4 - y * 3 / l + own + (hash01(s, &[i, y as i64 / 3, 3]) > 0.7) as i32;
                    p.c.set(wrap(x), y, r.at(tone.max(1)));
                    if y < l - 3 { p.c.set(wrap(x + 1), y, r.at((tone - 2).max(0))); }
                }
            }
        }
    }),
    ("glow_vine", |p| {
        let (g, f) = (tones(hx(0x568434), 1.2), tones(hx(0xF2AC38), 1.0));
        let s = p.s;
        for x in [4, 12, 20, 28] {
            let l = 19 + (hash01(s, &[x as i64, 1]) * 13.0) as i32;
            let bend = |y: i32| x + ((y as f32 * 0.5 + x as f32).sin() * 1.4) as i32;
            for y in 0..l { p.c.set(bend(y), y, g.at(3)); p.c.set(bend(y) + 1, y, g.at(1)); }
            for y in (1..l - 2).step_by(4) { if y % 8 == 1 { p.stamp(bend(y) - 3, y, "54./543/.32", &[&g]) } else { p.stamp(bend(y) + 1, y, ".54/443/32.", &[&g]) } }
            // lanterns
            for y in (5..l - 2).step_by(7) {
                p.stamp(bend(y) - 1, y, ".b../.54./6553/5542/.42.", &[&f, &g]);
                for dy in 1..5 { for dx in -1..3 { let q = p.c.get(bend(y) + dx, y + dy); if q[3] > 0 && q[0] > 200 { p.c.put(bend(y) + dx, y + dy, [q[0], q[1], q[2], GLOW]); } } }
            }
        }
    }),
    ("kelp", |p| {
        // a stalk that sways, and long leaves with a wavy edge off it, now left, now right
        let r = tones(hx(0x6E8A34), 1.25);
        for (i, x) in [6, 16, 26].into_iter().enumerate() {
            let bend = |y: i32| x + ((y as f32 * std::f32::consts::TAU / 32.0 + i as f32 * 2.0).sin() * 2.0).round() as i32;
            for y in 0..N { p.c.set(bend(y), y, r.at(3)); p.c.set(bend(y) + 1, y, r.at(1)); }
            for k in 0..5 {
                let y = (k * 6 + i as i32 * 2) % 32;
                if (k + i as i32) % 2 == 0 { p.stamp(bend(y) + 1, y, "...554/.55443/554432/43321.", &[&r]) } else { p.stamp(bend(y) - 5, y, "554.../555443/.44433/..2211", &[&r]) }
            }
        }
    }),
    ("seagrass", |p| p.blades(15, 12.0, 32.0, hx(0x3A8450), false, 2.0)),
    ("coral_rose", |p| p.fan(hx(0xE04A6E))),
    ("coral_flame", |p| p.fan(hx(0xE87A28))),
    ("coral_violet", |p| p.fan(hx(0x8E58D4))),
    ("bone_flower", |p| {
        // ribs for petals, a wet heart, and joints down the stem
        let (b, m) = (tones(hx(0xC8B890), 1.15), tones(hx(0x7E2430), 1.2));
        for y in 0..17 { let x = 15 + ((y as f32 * 0.4).sin() * 1.5) as i32; let joint = y % 4 == 0; for (dx, k) in [(-1, 5), (0, 4), (1, 2), (2, 1)] { if joint || (0..2).contains(&dx) { p.c.set(x + dx, 31 - y, b.at(k - (y % 4 == 3) as i32)); } } }
        for i in 0..9 {
            let a = -2.7f32 + i as f32 * 0.675;
            for k in 3..12 {
                let q = k as f32;
                let (x, y) = (15.0 + a.sin() * q, 12.0 - a.cos() * q * 0.95 + q * q * 0.03);
                let lit = if a.sin() + -a.cos() < 0.0 { 1 } else { 0 };
                p.c.set(x as i32 + 1, y as i32, b.at(1));
                p.c.set(x as i32, y as i32, if k == 11 { m.at(4) } else { b.at(4 + lit - (k < 5) as i32) });
            }
        }
        p.stamp(12, 9, "..443../.45443./456A432/44AA322/43A3221/.32221./..211..", &[&m, &m, &m]);
    }),
    ("eye_stalk", |p| {
        let (v, w, y) = (tones(hx(0x944048), 1.2), tones(hx(0xDCCEB8), 1.0), tones(hx(0xEE9C24), 1.0));
        for (x, h) in [(9i32, 14i32), (21, 20)] {
            let bend = |k: i32| x + ((k as f32 * 0.35 + x as f32).sin() * 1.6) as i32;
            for k in 0..h { for (dx, t) in [(0, 4), (1, 3), (2, 1)] { p.c.set(bend(k) + dx, 31 - k, v.at(t - (k % 3 == 0) as i32)); } }
            let (cx, cy) = (bend(h - 1) - 3, 31 - h - 7);
            p.stamp(cx, cy, "..5554../.555544./55b444a3/54CDDC43/44DAAC32/43CDCB22/.332221./..cccb..", &[&w, &v, &y]);
            for dy in 0..8 { for dx in 0..8 { let q = p.c.get(cx + dx, cy + dy); if q[3] > 0 && q[0] > 190 && q[2] < 90 { p.c.put(cx + dx, cy + dy, [q[0], q[1], q[2], GLOW]); } } }
            p.stamp(cx + 3, cy + 4, "AA", &[&tones(hx(0x201014), 1.0)]);
        }
    }),
];
