//! What a nest is lined with (`civ/own/nest.rs`): black that has been grown and polished, a bronze with a pattern in it that never ends, resin, stretched hide; and three lights that no fire has. The green comes out of
//! slits, the violet out of signs, and what is red is looking at one.

use super::*;

/// One square of the pattern that is on all their floors: a groove that winds into itself. The next square has it the other way round, so that it goes on.
const KEY: [&[u8; 8]; 8] = [b"#######.", b"#.....#.", b"#.###.#.", b"#.#.#.#.", b"#.#...#.", b"#.#####.", b"#.......", b"########"];
fn groove(x: i32, y: i32) -> bool {
    let (a, b) = ((wrap(x) / 2) % 8, (wrap(y) / 2) % 8);
    let flip = (wrap(x) / 16 + wrap(y) / 16) % 2 == 1;
    KEY[b as usize][if flip { 7 - a } else { a } as usize] == b'#'
}

impl P {
    /// Plate with the pattern cut into it. `lit`: something shines at the bottom of the groove, here and there.
    fn meander(&mut self, base: Rgb, green: Rgb, lit: Option<Rgb>) {
        let (r, g) = (tones(base, 1.15), tones(green, 1.0));
        self.each(|p, x, y| {
            let on = groove(x, y);
            let old = p.n(x, y, 4, 3) * 0.7 + p.n(x, y, 9, 4) * 0.3 > 0.60;
            if on {
                // (its upper and left edge is in the dark)
                let deep = !groove(x, y - 1) || !groove(x - 1, y);
                if let Some(l) = lit {
                    let q = p.n(x, y, 3, 8);
                    if q > 0.46 && !deep { return tones(l, 1.1).at(if q > 0.62 { 5 } else { 3 }).a(GLOW) }
                }
                return if old && !deep { g.at(1) } else { r.at(if deep { 0 } else { 1 }) }.a(255);
            }
            let up = groove(x, y - 1) || groove(x - 1, y);
            let low = groove(x, y + 1) || groove(x + 1, y);
            let t = 3 + up as i32 - low as i32 + p.fleck(x, y, 3, 0.20);
            if old { g.at(t) } else { r.at(t.clamp(1, 5) + (up && p.h(x, y, 2) < 0.12) as i32) }.a(255)
        });
    }
    /// Something that ran, and set while it ran: tongues that lie over one another, each with a light along its edge.
    fn run_down(&mut self, base: Rgb) {
        let r = tones(base, 1.35);
        let at = |p: &P, x: i32, y: i32, k: i64| -> (i32, i32) {
            // which tongue of this layer, and how far above its end one is
            let n = 5 + k as i32;
            let xx = wrap(x + (k as i32) * 7);
            let i = xx * n / N;
            let l = xx - i * N / n;
            let w = (i + 1) * N / n - i * N / n;
            let end = (p.h(i, 1, k) * 32.0) as i32;
            let round = [3, 1, 0, 0, 0, 0, 1, 3][(l * 8 / w).clamp(0, 7) as usize];
            (l * 6 / w, wrap(end - round - y))
        };
        self.paint(|p, x, y| {
            let mut t = 1;
            for k in 0..3 {
                let (l, up) = at(p, x, y, k);
                if up < 20 { t = [4, 5, 3, 3, 2, 1][(l as usize).min(5)]; if up == 0 { t = 6 } else if up < 3 && l > 1 { t += 1 } if l == 1 && up % 13 > 4 { t = 6 } } else if up > 29 { t = 0 }
            }
            r.at(t)
        });
    }
    /// Signs, two by two, in lines of light, on something dark.
    fn signs(&mut self, base: Rgb, light: Rgb) {
        let (r, l) = (tones(base, 1.2), tones(light, 1.1));
        self.each(|p, x, y| {
            let (cx, cy) = (x / 16, y / 16);
            let (u, v) = ((x % 16 - 3) / 2, (y % 16 - 3) / 2);
            let inside = x % 16 >= 3 && y % 16 >= 3 && u < 5 && v < 5;
            let on = |u: i32, v: i32| (0..5).contains(&u) && (0..5).contains(&v) && { let c = (u - 2).abs(); p.h(cx * 7 + c, cy * 11 + v, 5) > if c == 0 { 0.28 } else { 0.48 } };
            if inside && on(u, v) { return l.at(if p.h(x, y, 6) < 0.2 { 6 } else { 4 }).a(GLOW) }
            let near = inside && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| on(u + a, v + b));
            let e = x % 16 == 0 || y % 16 == 0;
            let c = r.at(if e { 0 } else { 3 + p.fleck(x, y, 3, 0.30) + (x % 16 == 1 || y % 16 == 1) as i32 });
            if near { c.mix(light, 0.30) } else { c }.a(255)
        });
    }
}

/// A painting to a line, as in `tex.rs`.
macro_rules! paintings {
    ($($name:literal => |$p:ident| $body:expr;)*) => { pub(super) static LIST: &[(&str, Paint)] = &[$(($name, |$p: &mut P| { $body; })),*]; };
}

paintings! {
    "nest_key" => |p| p.meander(hx(0x4E4230), hx(0x3C5646), None);
    "nest_key_lit" => |p| p.meander(hx(0x3E3630), hx(0x33283E), Some(hx(0xB45CF0)));
    "nest_ribbed" => |p| p.ribs(hx(0x34424A), hx(0x1A1014), 8, true);
    "nest_tubes" => |p| p.conduit(hx(0x2B3438));
    "nest_scale" => |p| p.carapace(hx(0x2C383E), hx(0x3A1A34));
    "nest_spine" => |p| p.spine(hx(0x8E9894), hx(0x231A20));
    "nest_faces" => |p| p.choir(hx(0x3C3338));
    "nest_resin" => |p| p.run_down(hx(0x363824));
    "nest_slit" => |p| {
        // black ribs that draw aside, and what is behind them
        p.ribs(hx(0x34424A), hx(0x1A1014), 8, true);
        let s = p.c.clone();
        let (g, l) = (tones(hx(0x8CD42A), 1.1), tones(hx(0x4C5C62), 1.3));
        p.each(|p, x, y| {
            let t = (y as f32 - 15.5) / 14.0;
            let w = (1.0 - t * t).max(0.0).sqrt() * 4.4;
            let d = (x as f32 - 15.5).abs();
            if t.abs() < 1.0 && d < w - 1.0 { return g.at(if d < 1.0 { 6 } else if d < w * 0.55 { 5 } else { 3 + (p.h(x, y / 2, 3) > 0.7) as i32 }).a(GLOW) }
            if t.abs() < 1.1 && d < w + 2.4 { return l.at(if d < w { 0 } else if x < 16 { 5 - (d - w) as i32 } else { 2 - (d - w) as i32 / 2 }).a(255) }
            s.get(x, y)
        });
    };
    "nest_runes" => |p| p.signs(hx(0x2C2036), hx(0xBE66F6));
    "nest_amber" => |p| {
        // set round somebody's hand, or something that is very like one
        let r = tones(hx(0xCE8420), 1.25);
        p.each(|p, x, y| {
            let (e, _, ox, oy) = p.cell(x, y, 2, 0.0);
            if e < 0.06 { return hx(if e < 0.03 { 0x1A1008 } else { 0x4A2C0C }).a(255) }
            let (u, v) = (ox * 16.0, oy * 16.0);
            let palm = u.hypot(v) < 3.0;
            let finger = (0..4).any(|i| { let a = -2.2 + i as f32 * 0.42; let (s, c) = a.sin_cos(); let t = u * c + v * s; let q = u * -s + v * c; (2.0..7.6).contains(&t) && q.abs() < 0.95 });
            let d = ox.hypot(oy);
            r.at(if palm || finger { 1 } else if d < 0.18 { 6 } else if d < 0.34 { 5 } else if d < 0.50 || ox + oy < -0.2 { 4 } else { 3 }).a(GLOW)
        });
    };
    "nest_void" => |p| {
        // it is not a wall, and it is a long way to the first of those
        p.each(|p, x, y| {
            let v = p.n(x, y, 3, 1);
            let h = p.h(x, y, 2);
            if h < 0.008 { hx(0xF0E8FF).a(GLOW) } else if h < 0.020 { hx([0x9A7AE0, 0x5CC8E8, 0xE89AC0][(p.h(x, y, 3) * 3.0) as usize % 3]).a(GLOW) } else if h < 0.040 { hx(0x3A3458).a(255) } else { hx(if v > 0.62 { 0x150E22 } else if v > 0.48 { 0x0D0917 } else { 0x07050C }).a(255) }
        });
    };
    "nest_glare" => |p| {
        p.ribs(hx(0x34424A), hx(0x1A1014), 8, true);
        let s = p.c.clone();
        let (l, i) = (tones(hx(0x46545A), 1.3), tones(hx(0xF02818), 1.15));
        p.each(|_, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let lid = 1.0 - (dx / 13.5).powi(2);
            let h = lid.max(0.0) * 7.0;
            if lid < 0.0 || dy.abs() > h + 2.2 { return s.get(x, y) }
            if dy.abs() > h { return l.at(if dy < 0.0 { 5 } else { 1 }).a(255) }
            let d = dx.hypot(dy * 1.2);
            if dx.abs() < 1.2 && dy.abs() < h - 0.6 { return hx(0x120204).a(255) }
            i.at(if d < 3.4 { 6 } else if d < 5.6 { 5 } else if d < 8.5 { 3 } else { 2 }).a(GLOW)
        });
    };
    "nest_mesh" => |p| {
        // spun, and not woven: holes of every size between strands that branch
        let r = tones(hx(0x3E4A4E), 1.35);
        p.each(|p, x, y| {
            let (e, _, ox, oy) = p.cell(x, y, 4, 0.0);
            if e > 0.15 { return [0; 4] }
            r.at(if e < 0.07 { if ox + oy < 0.0 { 5 } else { 3 } } else if ox + oy < 0.0 { 2 } else { 1 }).a(255)
        });
    };
    "nest_hide" => |p| {
        // drawn tight over something, and pegged down
        let r = tones(hx(0xA8978C), 0.95);
        let v = p.veins(7, Way { n: 4, long: 24, wide: 0.5, bend: 0.36, fork: 0.12, lean: None });
        p.paint(|p, x, y| {
            let pull = ((x as f32 * 0.42 + (y as f32 * 0.20).sin() * 2.0).sin() * 1.3 + (y as f32 / 32.0 * std::f32::consts::TAU).cos() * 0.8).round() as i32;
            if v[(y * N + x) as usize] > 0.30 { return hx(0x6E4C58) }
            if (x % 16 - 8).abs() < 1 && y % 16 < 2 { return hx(0x1C1614) }
            r.at((3 + pull + p.fleck(x, y, 4, 0.18)).clamp(1, 5))
        });
    };
    "nest_crust" => |p| {
        // what becomes of ground that they have lived on: it sets, cracks, and shines when it is wet
        let (r, s) = (tones(hx(0x3C3A2C), 1.1), tones(hx(0x55524A), 0.9));
        p.paint(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, 5, 0.35);
            if e < 0.10 { return hx(if e < 0.05 { 0x0E0D09 } else { 0x1C1A12 }) }
            let l = if ox + oy < -0.28 { 2 } else if ox + oy > 0.30 { -1 } else { 0 };
            if id > 0.72 { s.at(3 + l + p.fleck(x, y, 3, 0.2)) } else { r.at(3 + l + p.fleck(x, y, 3, 0.25)) }
        });
    };
    "nest_lamp" => |p| {
        // a lamp so strong that it comes apart at its edge: red to one side, and blue to the other
        let s = tones(hx(0x2E3338), 1.2);
        p.each(|p, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let q = |o: f32| (dx - o).abs().max(dy.abs() * 1.3);
            if q(0.0) < 8.4 { return hx(if q(0.0) < 6.4 { 0xFFF4F0 } else { 0xFFD8D4 }).a(GLOW) }
            if q(-1.6) < 9.0 { return hx(0xFF3A34).a(GLOW) }
            if q(1.6) < 9.0 { return hx(0x3AC8F0).a(GLOW) }
            s.at(if x < 2 || y < 2 { 5 } else if x > 29 || y > 29 { 1 } else { 3 + p.fleck(x, y, 3, 0.2) }).a(255)
        });
    };
    "nest_stoke" => |p| {
        // concrete that has had a fire before it for so long that it has kept some of the red
        let (r, d) = (tones(hx(0x4A2A26), 1.0), tones(hx(0x2A2022), 1.0));
        p.paint(|p, x, y| {
            let seam = y % 16 == 15 || x == 31;
            let hole = (x % 16 - 4).pow(2) + (y % 16 - 4).pow(2) < 3;
            if hole { return hx(0x100A0A) }
            let v = p.n(x, y, 4, 1) * 0.6 + p.n(x, y, 11, 2) * 0.4;
            let t = 3 + p.fleck(x, y, 4, 0.22) - (seam as i32) * 2 + (y % 16 == 0) as i32;
            if v > 0.52 { r.at(t) } else { d.at(t) }
        });
    };
    "nest_black" => |p| {
        // what stands in the holes: it is so black that what it mirrors looks nearer than it is
        p.each(|p, x, y| {
            let v = p.nn(x, y, 3, 7, 1) * 0.6 + p.n(x, y, 9, 2) * 0.4;
            let c = hx([0x050507, 0x08070C, 0x0E0B16, 0x181126, 0x2A1D40, 0x4C3A6A][((v * 8.6 - 1.6) as i32).clamp(0, 5) as usize]);
            [c.0, c.1, c.2, 248]
        });
    };
}
