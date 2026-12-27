//! What grows, and what it grows on: rock in bands, burnt and frozen ground, caves, bark, leaves,
//! flowers, and a few things in the Blight that would like to be flowers.

use super::*;

impl P {
    /// Rock in broad folded bands of its own colours.
    fn bands(&mut self, cs: &[u32], wave: f32) {
        let rs: Vec<Ramp> = cs.iter().map(|c| Ramp::new(hx(*c), 0.040, 0.3)).collect();
        self.paint(|p, x, y| {
            let yy = y as f32 + ((x as f32 * 0.196).sin() * wave + (p.n(x, y, 4, 2) - 0.5) * 3.0);
            let k = (yy / 32.0 * cs.len() as f32).floor().rem_euclid(cs.len() as f32) as usize;
            let edge = (yy / 32.0 * cs.len() as f32).fract().abs() < 0.12;
            rs[k].at((3.0 + (p.n(x, y * 2, 7, 1) - 0.5) * 3.2 + (p.h(x / 2, y / 2, 4) - 0.5) - if edge { 1.6 } else { 0.0 }).round() as i32)
        });
    }
    /// Facets, as rock breaks: each face lit on its own, with cracks between.
    pub(super) fn facets(&mut self, base: Rgb, n: i32, contrast: f32, seam: f32) {
        let r = Ramp::new(base, 0.046, 0.28);
        self.paint(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, n, 0.75);
            let (e2, id2, ..) = p.cell(wrap(x + 11), wrap(y + 5), n * 2, 0.6);
            let t = 3.1 + (id - 0.5) * 3.4 * contrast - (ox * 1.1 + oy * 1.7) * 2.0 * contrast + (id2 - 0.5) * 1.1 - if e < seam { 2.2 * contrast } else { 0.0 } - if e2 < 0.05 { 0.7 } else { 0.0 } + (p.h(x / 2, y / 2, 4) - 0.5) * 0.7;
            r.at(t.round() as i32)
        });
    }
    /// A crown of small leaves in clumps, each clump lit from above and to the left, dark between.
    pub(super) fn bough(&mut self, base: Option<Rgb>, n: i32, holes: f32, shape: i32, spots: Option<(Rgb, f32)>) {
        let r = Ramp::new(base.unwrap_or(hx(0xB2B2B2)), 0.085, 0.5);
        let a = if base.is_some() { 255 } else { TINT };
        self.each(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, n, 0.2);
            let d = ox.hypot(oy);
            // the outline of a leaf cut into the edge of the clump
            let tooth = match shape {
                1 => ((x + y * 2) % 4 < 2) as i32 as f32 * 0.16,          // needles
                2 => ((x % 3 == 0) as i32 as f32) * 0.22 - oy * 0.10,     // hanging
                3 => ((ox * 9.0 + oy * 14.0).sin() * 0.5 + 0.5) * 0.18,   // broad
                _ => p.h(x / 2, y / 2, 9) * 0.18,
            };
            if e < holes * 0.5 + tooth * holes && p.h(x / 2, y / 2, 3) < 0.55 + holes {
                return [0; 4];
            }
            if let Some((c, share)) = spots {
                if id < share && d < 0.30 {
                    return c.shift((0.12 - d) * 0.4, 1.0, 0.0).a(255);
                }
            }
            let t = 3.0 + (id - 0.5) * 2.6 - (ox * 0.8 + oy * 1.4) * 3.2 - if e < 0.16 { 1.4 } else { 0.0 } + (p.h(x / 2, y / 2, 5) - 0.5) * 1.4 + if shape == 1 && (x + y) % 3 == 0 { 0.8 } else { 0.0 };
            r.at(t.round() as i32).a(a)
        });
    }
    /// Flowers on stems: how many, how tall, what sort of head.
    fn posy(&mut self, stems: &[(i32, i32)], head: i32, petal: Rgb, eye: Rgb, leaf: Rgb) {
        for (x, h) in stems {
            for k in 0..*h {
                self.c.set(*x, 31 - k, leaf.scale(if k % 5 < 3 { 1.0 } else { 0.84 }));
                if k % 3 != 0 { self.c.set(x + 1, 31 - k, leaf.scale(1.2)) }
            }
            for (dx, y) in [(-1, 5), (-2, 6), (-3, 7), (2, 8), (3, 9), (4, 10)] {
                if y + 2 < *h {
                    self.c.set(x + dx, 31 - y, leaf.scale(1.15));
                    self.c.set(x + dx, 32 - y, leaf.scale(0.85));
                }
            }
            let top = 31 - h;
            let r = Ramp::new(petal, 0.070, 0.35);
            match head {
                // a spire of bells
                1 => for i in 0..(h / 2).min(11) {
                    let w = 1 + (i / 3).min(2);
                    let y = top - 2 + i;
                    for dx in -w..=w {
                        if (dx + i) % 2 == 0 || dx == 0 { self.c.set(x + dx, y, r.at(4 - dx.signum() - (i % 3 == 2) as i32 * 2)) }
                    }
                },
                // a globe
                2 => for dy in -4..=4i32 {
                    for dx in -5..=5i32 {
                        let d = (dx * dx * 2 / 3 + dy * dy) as f32;
                        if d < 17.0 && hash01(self.s, &[(x + dx) as i64, dy as i64]) > 0.10 { self.c.set(x + dx, top + dy, if (dx * 3 + dy * 5).rem_euclid(7) == 0 { eye } else { r.at(4 - (dx + dy).signum() - (d > 11.0) as i32) }) }
                    }
                },
                // long petals curling back
                3 => for i in 0..10 {
                    let a = i as f32 / 10.0 * std::f32::consts::TAU;
                    for k in 0..7 {
                        let q = k as f32;
                        let (px, py) = (*x as f32 + a.cos() * q, top as f32 + a.sin() * q * 0.8 - (q - 3.0).max(0.0) * 0.8);
                        self.c.set(px.round() as i32, py.round() as i32, r.at(5 - k / 2));
                    }
                    self.c.set(*x, top, eye);
                },
                // a plume
                4 => for i in 0..13 {
                    let w = [1, 1, 2, 2, 3, 3, 3, 3, 2, 2, 2, 1, 1][i as usize];
                    for dx in -w..=w {
                        if hash01(self.s, &[*x as i64, i as i64, dx as i64]) > 0.22 { self.c.set(x + dx, top - 5 + i, r.at(4 - dx.signum() + (i % 2))) }
                    }
                },
                _ => self.bloom(*x, top, petal, eye, 3),
            }
        }
    }
    /// Something soft that stands on the bottom of the sea.
    fn fan(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.07, 0.4);
        let s = self.s;
        let mut tips = vec![(15.5f32, 31.0f32, 0.0f32, 0)];
        while let Some((x, y, a, gen)) = tips.pop() {
            let (mut x, mut y) = (x, y);
            let l = 8 - gen;
            for k in 0..l {
                self.c.set(x as i32, y as i32, r.at(2 + gen + k % 2));
                if gen < 2 { self.c.set(x as i32 + 1, y as i32, r.at(1 + gen)) }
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

#[rustfmt::skip]
pub(super) static LIST: &[(&str, Paint)] = &[
    // ---- rock
    ("slate_rock", |p| { p.facets(hx(0x5A626C), 5, 0.9, 0.07); p.over(|p, x, y, c| if (y + (p.n(x, y, 4, 7) * 5.0) as i32) % 6 == 0 { c.scale(0.80) } else { c }) }),
    ("moss_rock", |p| { p.facets(hx(0x7E8078), 4, 1.0, 0.09); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 8) * 0.65 + p.h(x / 2, y / 2, 9) * 0.35; if v > 0.55 { hx(0x5C7A30).scale(0.72 + 0.56 * p.h(x / 2, y / 2, 4)) } else { c } }) }),
    ("lichen_rock", |p| { p.facets(hx(0x8A8A88), 4, 0.9, 0.08); p.over(|p, x, y, c| { let v = p.n(x, y, 7, 8); if v > 0.74 { hx(0xD89A3A).mix(c, 0.25) } else if v < 0.22 { hx(0xC8D0B0).mix(c, 0.3) } else { c } }) }),
    ("mesa_red", |p| p.bands(&[0xB4552E, 0xC46A3A, 0xA8482A], 1.6)),
    ("mesa_cream", |p| p.bands(&[0xE2C79A, 0xD8B07A, 0xEAD6B4], 1.6)),
    ("mesa_violet", |p| p.bands(&[0x8E5A62, 0x7A4A58, 0xA06A62], 1.6)),
    ("mesa_ochre", |p| p.bands(&[0xD89A48, 0xC8843A, 0xE0AC5E], 1.6)),
    ("gneiss", |p| p.bands(&[0x74706E, 0x98928C, 0x5C5A5E, 0x8A8480], 2.6)),
    ("obsidian", |p| { p.facets(hx(0x1C1A24), 4, 1.5, 0.03); p.over(|p, x, y, c| { let (e, id, ox, oy) = p.cell(x, y, 4, 0.75); if e < 0.05 && id > 0.5 { hx(0x5A4A78) } else if (ox + oy + 0.35).abs() < 0.05 { hx(0x8A7AA8) } else { c } }) }),
    ("cinder", |p| p.facets(hx(0x3E3638), 7, 1.2, 0.12)),
    ("cinder_red", |p| p.facets(hx(0x7A3A2C), 7, 1.1, 0.12)),
    ("magma", |p| p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.5); if e < 0.13 { hx(0xFFB03A).mix(hx(0xE8481A), e * 7.0).a(GLOW) } else { Ramp::new(hx(0x342A2C), 0.05, 0.3).at((3.0 + (id - 0.5) * 2.0 - (ox + oy) * 2.6) as i32).a(255) } })),
    ("ash", |p| p.soil(hx(0x6E6A6C), 0.7, 0.03)),
    ("salt_crust", |p| p.paint(|p, x, y| { let (e, id, ..) = p.cell(x, y, 4, 0.1); if e < 0.07 { hx(0xFBF7F0) } else if e < 0.15 { hx(0xC8BFB0) } else { hx(0xE8E2D6).scale(0.95 + 0.06 * id + (p.h(x / 2, y / 2, 3) - 0.5) * 0.04) } })),
    ("cracked_earth", |p| p.paint(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.2); let r = Ramp::new(hx(0xA88A62), 0.045, 0.3); if e < 0.09 { hx(0x4A3A2A) } else { r.at((3.0 + (id - 0.5) * 1.8 - (ox + oy) * 1.8 + (p.h(x / 2, y / 2, 3) - 0.5)) as i32) } })),
    ("peat", |p| { p.soil(hx(0x3A2C24), 0.9, 0.03); p.over(|p, x, y, c| if p.h(x / 4, y, 6) > 0.94 { hx(0x6E5638) } else { c }) }),
    ("podzol", |p| { p.soil(hx(0x5E4630), 1.0, 0.06); p.over(|p, x, y, c| { let v = p.h(x / 3, y / 2, 6); if v > 0.88 { hx(0x9A6A34) } else if v < 0.08 { hx(0x4E6A2E) } else { c } }) }),
    ("litter", |p| p.paint(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 8, 0.4); let c = [0x8A5A30, 0xA0743A, 0x6E4426, 0x66502E, 0x94602E, 0x7A3C26, 0x5C4A30, 0xB06A30][(id * 8.0) as usize % 8]; if e < 0.06 { hx(0x3E2C1C) } else { hx(c).scale(1.02 - (ox + oy) * 0.7) } })),
    ("needles", |p| { p.soil(hx(0x6A4A30), 0.9, 0.03); p.over(|p, x, y, c| { let v = p.h((x + y) / 3, (x - y + 64) / 7, 6); if v > 0.74 { hx(0x9A6E40) } else if v < 0.12 { hx(0x44301E) } else { c } }) }),
    ("glacier", |p| p.paint(|p, x, y| { let v = p.n(x, y, 4, 1); let q = (p.n(x + y / 2, y, 5, 4) - 0.5).abs(); let c = hx(0x4E94C8).mix(hx(0xA8DCF0), v); if q < 0.025 { hx(0xEAFAFF) } else if q < 0.06 { hx(0x2E6EA0).mix(c, 0.4) } else { c.scale(0.96 + 0.07 * p.h(x / 2, y / 2, 3)) } })),
    ("frost_soil", |p| { p.soil(hx(0x74695C), 0.8, 0.05); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 8) * 0.45 + p.n(x, y, 11, 9) * 0.25 + p.h(x, y, 10) * 0.30; if v > 0.62 { hx(0xE6EEF4) } else if v > 0.50 { c.mix(hx(0xC8D4DE), 0.55) } else { c } }) }),
    // ---- under the ground
    ("dripstone", |p| { let r = Ramp::new(hx(0x9A7E66), 0.055, 0.35); p.paint(|p, x, y| { let k = wrap(x + ((p.n(x, y, 3, 7) - 0.5) * 5.0) as i32); r.at((3.0 + (p.h(k / 3, 0, 1) - 0.5) * 4.0 + (p.n(x * 3, y, 8, 2) - 0.5) * 2.0 - if k % 3 == 0 { 1.0 } else { 0.0 }) as i32) }) }),
    ("glow_moss", |p| p.each(|p, x, y| { let r = Ramp::new(hx(0x2A5A50), 0.055, 0.3); let v = p.h(x / 2, y / 2, 6); if v > 0.93 { hx(0x6AF8C8).a(GLOW) } else if v > 0.88 { hx(0x2AB890).a(GLOW) } else { r.at((3.0 + (p.n(x, y, 7, 1) - 0.5) * 5.0 + (v - 0.5)) as i32).a(255) } })),
    ("mycelium", |p| {
        p.soil(hx(0x6A5C6E), 0.8, 0.02);
        p.run(8, Way { n: 5, long: 28, wide: 0.55, bend: 0.45, fork: 0.20, lean: None }, |p, x, y, c, d| if d > 0.45 { hx(0xEADFEC).scale(0.9 + 0.12 * p.h(x, y, 9)) } else if d > 0.12 { c.mix(hx(0xB4A2BC), 0.6) } else { c });
    }),
    ("shroom_red", |p| {
        let r = Ramp::new(hx(0xB82E28), 0.026, 0.12);
        p.paint(|p, x, y| r.at((3.0 + (p.n(x, y, 4, 1) - 0.5) * 3.0 + (p.h(x / 2, y / 2, 2) - 0.5) * 1.2).round() as i32));
        // scraps of the veil it broke through, each with its own shadow
        let s = p.s;
        for i in 0..9 {
            let (cx, cy, q) = (hash01(s, &[i, 1]) * 32.0, hash01(s, &[i, 2]) * 32.0, 1.2 + hash01(s, &[i, 3]) * 1.7);
            for dy in -4..=4 { for dx in -4..=4 {
                let (x, y) = (cx as i32 + dx, cy as i32 + dy);
                let d = (dx as f32).hypot(dy as f32) + (hash01(s, &[i, x as i64, y as i64]) - 0.5) * 0.7;
                if d < q { p.c.set(wrap(x), wrap(y), hx(0xF6EEDC).scale(1.0 - ((dx + dy) as f32 * 0.05).max(0.0))); } else if d < q + 0.9 && dx + dy > 0 { let c = p.c.rgb(wrap(x), wrap(y)); p.c.set(wrap(x), wrap(y), c.scale(0.70)); }
            } }
        }
    }),
    ("shroom_blue", |p| p.each(|p, x, y| { let (_, id, ox, oy) = p.cell(x, y, 4, 0.0); let d = ox.hypot(oy); if id > 0.35 && d < 0.09 + id * 0.12 { hx(0x9AF4FF).mix(hx(0x2AA8D8), d * 4.0).a(GLOW) } else { hx(0x2E4A7A).scale(0.9 + 0.3 * p.n(x, y, 6, 2)).a(255) } })),
    ("shroom_stem", |p| { let r = Ramp::new(hx(0xD8CCB4), 0.045, 0.35); p.paint(|p, x, y| r.at((3.0 + (p.h(x / 2, 0, 1) - 0.5) * 3.0 + (p.n(x, y, 5, 2) - 0.5) * 2.0 - if (y + (p.n(x, y, 3, 5) * 6.0) as i32) % 14 == 0 { 1.6 } else { 0.0 }) as i32)) }),
    ("shroom_gill", |p| p.each(|p, x, y| { let l = x % 4; if l == 1 { hx(0xF0D8A8).a(GLOW) } else { hx([0xB89A70, 0xE0C898, 0xD0B484, 0x8A6E4C][l as usize]).scale(0.95 + 0.08 * p.h(x, y / 3, 1)).a(255) } })),
    ("crystal_blue", |p| { let r = Ramp::hard(hx(0x3A8AD8)); p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.9); r.at((3.0 + (id - 0.5) * 4.0 - (ox - oy) * 3.0 + if e < 0.1 { 1.6 } else { 0.0 }) as i32).a(if id > 0.78 { GLOW } else { 255 }) }) }),
    ("crystal_green", |p| { let r = Ramp::hard(hx(0x3AC07A)); p.each(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 5, 0.9); r.at((3.0 + (id - 0.5) * 4.0 - (ox - oy) * 3.0 + if e < 0.1 { 1.6 } else { 0.0 }) as i32).a(if id > 0.78 { GLOW } else { 255 }) }) }),
    // ---- bark
    ("redwood_log", |p| p.bark(hx(0x8A4A30), hx(0x46221A), 1.3)),
    ("pine_log", |p| { p.bark(hx(0x9A6A4A), hx(0x4A3024), 0.9); p.over(|p, x, y, c| { let (e, ..) = p.cell(x, y, 5, 0.6); if e < 0.08 { hx(0x4A3024) } else { c } }) }),
    ("willow_log", |p| p.bark(hx(0x76705A), hx(0x3E3A2C), 1.2)),
    ("jungle_log", |p| { p.bark(hx(0x7E6A48), hx(0x44381F), 0.7); p.over(|p, x, y, c| if p.n(x, y, 5, 8) > 0.64 { c.mix(hx(0x5E7A34), 0.6) } else { c }) }),
    ("mangrove_log", |p| p.bark(hx(0x6A4238), hx(0x34201C), 1.1)),
    ("acacia_log", |p| { p.bark(hx(0x8A8072), hx(0x4E463A), 1.0) }),
    ("jacaranda_log", |p| p.bark(hx(0x8E7E74), hx(0x524640), 0.8)),
    ("bamboo", |p| { let r = Ramp::new(hx(0x86A84A), 0.065, 0.4); p.each(|p, x, y| { let (k, l) = (x / 8, x % 8); if !(1..6).contains(&l) { return [0; 4] } let node = (y + (p.h(k, 0, 1) * 16.0) as i32) % 16; r.at(if node == 0 { 1 } else { [0, 3, 5, 5, 3, 1][l as usize] + (node == 1) as i32 }).a(255) }) }),
    ("cactus", |p| { let r = Ramp::new(hx(0x4E7E42), 0.060, 0.35); p.paint(|p, x, y| { let l = x % 8; if l == 4 && y % 6 == (x / 8) * 3 % 6 { hx(0xEEE4C0) } else { r.at([1, 2, 4, 5, 5, 4, 2, 0][l as usize] + (p.h(x / 2, y / 2, 1) > 0.8) as i32) } }) }),
    ("cactus_top", |p| { let r = Ramp::new(hx(0x5E8E4C), 0.055, 0.35); p.paint(|_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let a = (dy.atan2(dx) * 6.0).sin(); r.at((3.0 + a * 1.6 - dx.hypot(dy) * 0.08) as i32) }) }),
    // ---- leaves. No colour of their own: the climate gives it
    ("leaves_willow", |p| p.bough(None, 7, 0.36, 2, None)),
    ("leaves_jungle", |p| p.bough(None, 5, 0.22, 3, None)),
    ("leaves_pine", |p| p.bough(Some(hx(0x54795A)), 7, 0.26, 1, None)),
    ("leaves_redwood", |p| p.bough(Some(hx(0x46704E)), 8, 0.22, 1, Some((hx(0x74A066), 0.2)))),
    ("leaves_acacia", |p| p.bough(Some(hx(0x7E8E44)), 8, 0.34, 0, None)),
    ("leaves_olive", |p| p.bough(Some(hx(0x7E8A66)), 8, 0.30, 0, Some((hx(0xA8B08C), 0.3)))),
    ("leaves_jacaranda", |p| p.bough(Some(hx(0x7A5AB8)), 6, 0.24, 0, Some((hx(0xB49AE8), 0.35)))),
    ("leaves_gold", |p| p.bough(Some(hx(0xD8A428)), 7, 0.24, 0, Some((hx(0xF0D060), 0.3)))),
    ("leaves_crimson", |p| p.bough(Some(hx(0xA83020)), 7, 0.22, 0, Some((hx(0xD8582A), 0.3)))),
    ("leaves_bamboo", |p| p.bough(Some(hx(0x7AA044)), 9, 0.46, 2, None)),
    ("leaves_mangrove", |p| p.bough(Some(hx(0x4E7A3A)), 6, 0.22, 3, None)),
    ("leaves_bloom", |p| p.bough(None, 6, 0.22, 0, Some((hx(0xF4EEE8), 0.42)))),
    // ---- what stands on the ground
    ("heather", |p| { p.blades(9, 8.0, 15.0, hx(0x5E6A3E), false, 4.0); let s = p.s; for i in 0..70 { let (x, y) = ((hash01(s, &[i, 1]) * 31.0) as i32, 13 + (hash01(s, &[i, 2]) * 13.0) as i32); p.c.rect(x, y, 2, 2, hx([0xA85A9A, 0xC87AB8, 0x8A4484][i as usize % 3])); } }),
    ("bluebell", |p| p.posy(&[(8, 15), (16, 19), (24, 14)], 1, hx(0x5A6AD8), hx(0xE8E8F8), hx(0x4E7E3A))),
    ("foxglove", |p| p.posy(&[(10, 22), (21, 25)], 1, hx(0xD86AA8), hx(0xF8E0F0), hx(0x4E7A3A))),
    ("iris", |p| p.posy(&[(10, 17), (21, 20)], 3, hx(0x5A3AB0), hx(0xF0C83A), hx(0x5A8A4A))),
    ("lily_flower", |p| p.posy(&[(9, 17), (20, 21)], 3, hx(0xF4EEE4), hx(0xE8A83A), hx(0x4E7E3A))),
    ("spider_lily", |p| p.posy(&[(9, 18), (21, 21)], 3, hx(0xD02A24), hx(0xF8C0A0), hx(0x4E7E3A))),
    ("hydrangea", |p| p.posy(&[(7, 11), (16, 17), (25, 12)], 2, hx(0x7A94D8), hx(0xD8E0F8), hx(0x3E6E34))),
    ("peony", |p| p.posy(&[(9, 12), (21, 16)], 2, hx(0xE888A8), hx(0xF8E0E8), hx(0x3E6E34))),
    ("wild_rose", |p| { let b = hx(0x466E30); let s = p.s; for y in 7..32i32 { let w = 13 - ((y - 20).abs() / 2); for x in 16 - w..16 + w { if hash01(s, &[x as i64 / 2, y as i64 / 2]) > 0.18 { p.c.set(x, y, Ramp::hard(b).at(1 + (hash01(s, &[x as i64 / 2, y as i64 / 2, 1]) * 4.5) as i32)); } } } for (x, y) in [(8, 14), (17, 10), (24, 16), (13, 21), (21, 23)] { p.bloom(x, y, hx(0xE86A80), hx(0xF8D86A), 3); } }),
    ("thistle", |p| { p.posy(&[(10, 16), (21, 20)], 2, hx(0x9A5AB8), hx(0xD8A8E8), hx(0x6A8060)); }),
    ("pampas", |p| { p.blades(10, 10.0, 20.0, hx(0xA8A060), false, 8.0); p.posy(&[(9, 24), (17, 27), (24, 23)], 4, hx(0xE8DCC0), hx(0xF4ECD8), hx(0xB0A468)) }),
    ("clover", |p| { let s = p.s; for i in 0..46 { let (x, y) = ((hash01(s, &[i, 1]) * 28.0) as i32, 23 + (hash01(s, &[i, 2]) * 7.0) as i32); let c = hx(if i % 3 == 0 { 0x6EA048 } else { 0x4E8038 }); p.c.rect(x, y, 3, 2, c); p.c.set(x + 1, y - 1, c.scale(1.15)); if i % 11 == 0 { p.c.rect(x, y - 3, 3, 3, hx(0xF0E0E8)); } } }),
    ("snowdrop", |p| p.posy(&[(7, 9), (13, 12), (20, 10), (26, 8)], 0, hx(0xF6F8FA), hx(0x8EB86A), hx(0x5E8E52))),
    ("crocus", |p| p.posy(&[(8, 8), (16, 10), (24, 8)], 0, hx(0x9A6AD8), hx(0xF0A82A), hx(0x5E8E48))),
    ("agave", |p| { let r = Ramp::new(hx(0x7E9E88), 0.07, 0.3); for i in 0..11 { let a = -1.25 + i as f32 * 0.25; for k in 0..20 { let q = k as f32; let (x, y) = (15.5 + a.sin() * q * 0.85, 31.0 - a.cos() * q); let w = if k < 6 { 2 } else if k < 14 { 1 } else { 0 }; for d in 0..=w { p.c.set(x as i32 + d, y as i32, if k == 19 { hx(0x5A2A20) } else { r.at(2 + (i % 3) + (d == 0) as i32) }); } } } }),
    ("aloe_bloom", |p| { p.blades(8, 8.0, 15.0, hx(0x6E8E5E), false, 9.0); p.posy(&[(15, 23)], 4, hx(0xE86A2A), hx(0xF8C04A), hx(0x7A8A5A)) }),
    ("mushroom_brown", |p| { for (cx, top, w, h) in [(9, 20, 5, 5), (20, 13, 7, 7), (26, 24, 3, 4)] { for y in top + h - 1..32 { for x in cx - 1..=cx + 1 { p.c.set(x, y, hx(if x < cx { 0xE8DCC4 } else { 0xC0AE90 })); } } for y in top..top + h { let q = ((y - top + 1) as f32 / h as f32).sqrt() * w as f32; for dx in -(q as i32)..=q as i32 { p.c.set(cx + dx, y, Ramp::new(hx(0x9A6A42), 0.06, 0.4).at(4 - (dx > 1) as i32 - (y - top) / 2)); } } } }),
    ("hanging_moss", |p| { let s = p.s; for x in 0..32 { let l = 8 + (hash01(s, &[x as i64 / 2, 1]) * 22.0) as i32; if hash01(s, &[x as i64, 2]) > 0.34 { for y in 0..l { p.c.put(x, y, Ramp::new(hx(0xA8B08A), 0.06, 0.3).at(4 - y * 4 / l + (hash01(s, &[x as i64, y as i64]) * 2.0) as i32).a(255)); } } } }),
    ("glow_vine", |p| { let s = p.s; for x in [5, 13, 20, 27] { let l = 18 + (hash01(s, &[x as i64, 1]) * 13.0) as i32; for y in 0..l { let xx = x + ((y as f32 * 0.5 + x as f32).sin() * 1.4) as i32; p.c.set(xx, y, hx(0x4E6E34)); if y % 4 == 1 { p.c.rect(xx + if y % 8 < 4 { 1 } else { -2 }, y, 2, 2, hx(0x6E9444)); } if y % 7 == 5 { for dy in 0..3 { for dx in 0..3 { p.c.put(xx - 1 + dx, y + dy, hx(if dx + dy < 2 { 0xFFE088 } else { 0xF0A83A }).a(GLOW)); } } } } } }),
    ("kelp", |p| { let s = p.s; for x in [7, 16, 25] { for y in 0..32 { let xx = x + ((y as f32 * 0.45 + x as f32).sin() * 2.0) as i32; p.c.rect(xx, y, 2, 1, hx(0x5E7A34)); if y % 5 == 2 { let q = if hash01(s, &[x as i64, y as i64]) > 0.5 { 2 } else { -4 }; p.c.rect(xx + q, y, 4, 2, hx(0x7E9A40)); } } } }),
    ("seagrass", |p| p.blades(12, 14.0, 28.0, hx(0x4E8E5A), false, 5.0)),
    ("coral_rose", |p| p.fan(hx(0xE8607A))),
    ("coral_flame", |p| p.fan(hx(0xF08A3A))),
    ("coral_violet", |p| p.fan(hx(0x9A6AD8))),
    ("bone_flower", |p| { for k in 0..18 { p.c.set(15 + ((k as f32 * 0.4).sin() * 1.5) as i32, 31 - k, hx(0xC8B894)); p.c.set(16 + ((k as f32 * 0.4).sin() * 1.5) as i32, 31 - k, hx(0x8E7E60)); } for i in 0..9 { let a = -2.6 + i as f32 * 0.52; for k in 0..9 { let q = k as f32; p.c.set((15.5 + a.sin() * q) as i32, (12.0 - a.cos() * q * 0.9 + q * q * 0.05) as i32, hx(if k == 8 { 0x9A2A30 } else { 0xE0D4B4 })); } } p.c.disc(15.5, 12.0, 2.6, hx(0x7E2A34)); }),
    ("eye_stalk", |p| { for (x, h) in [(9i32, 14i32), (21, 20)] { for k in 0..h { let q = x + ((k as f32 * 0.35 + x as f32).sin() * 1.6) as i32; p.c.rect(q, 31 - k, 2, 1, hx(if k % 3 == 0 { 0x6A2A34 } else { 0x9A4A50 })); } let (cx, cy) = (x + 1 + (((h - 1) as f32 * 0.35 + x as f32).sin() * 1.6) as i32, 31 - h - 2); p.c.disc(cx as f32, cy as f32, 4.2, hx(0xE8DCC8)); for dy in -1..=1 { for dx in -1..=1 { p.c.put(cx + dx, cy + dy, if dx == 0 && dy == 0 { hx(0x100808).a(255) } else { hx(0xF0A02A).a(GLOW) }); } } } }),
];
