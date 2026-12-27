//! What people build with: carved stone, painted boards, tiles, papers, iron, light.
//!
//! The rules of the house (`tex.rs`): thirty-two texels to the metre, lighter is higher (the relief
//! is read out of the painting), and everything tiles.

use super::*;

/// Distance from the nearest edge of a tile `n` texels wide.
pub(super) fn rim(x: i32, y: i32, n: i32) -> i32 {
    let (a, b) = (x.rem_euclid(n), y.rem_euclid(n));
    a.min(n - 1 - a).min(b).min(n - 1 - b)
}

/// Strokes on a 7 by 7 grid that look like writing to those who cannot read it, and are a few
/// honest radicals to those who can.
const GLYPHS: [[u8; 7]; 10] = [
    [0b1111111, 0b0001000, 0b0111110, 0b0101010, 0b0111110, 0b0001000, 0b1111111],
    [0b0001000, 0b1111111, 0b1001001, 0b1111111, 0b1001001, 0b0001000, 0b0001000],
    [0b0010000, 0b0111111, 0b0100001, 0b1011010, 0b0000100, 0b0011000, 0b0110000],
    [0b0100100, 0b1111111, 0b0100100, 0b0111100, 0b0000100, 0b0001000, 0b0110000],
    [0b0001000, 0b0111110, 0b0101010, 0b1111111, 0b0010100, 0b0100010, 0b1000001],
    [0b1110111, 0b1010101, 0b1110111, 0b0001000, 0b1111111, 0b0010100, 0b1100011],
    [0b0011100, 0b0100010, 0b1111111, 0b0001000, 0b0111110, 0b0001000, 0b1111111],
    [0b1000100, 0b0101111, 0b0000100, 0b1101111, 0b0101001, 0b0101111, 0b1000000],
    [0b0111110, 0b0000100, 0b0001000, 0b1111111, 0b0001000, 0b0001000, 0b0011000],
    [0b0010100, 0b1111111, 0b0010100, 0b1111111, 0b1000001, 0b1111111, 0b1000001],
];

impl P {
    /// Blocks as wide as the metre and half as high, with a channel cut round each: the foot of a
    /// great house.
    fn rustic(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.040, 0.3);
        self.paint(|p, x, y| {
            let row = y / 16;
            let lx = wrap(x + if row == 0 { 0 } else { 16 });
            let ly = y % 16;
            let e = lx.min(31 - lx).min(ly.min(15 - ly) + (ly > 13) as i32);
            let id = p.h(row, 0, 1);
            match e {
                0 => r.at(0).scale(0.72),
                1 => r.at(if ly < 8 { 5 } else { 0 }),
                2 => r.at(if ly < 8 { 6 } else { 1 }),
                _ => r.at((3.2 + (id - 0.5) * 1.2 + (p.n(x, y, 7, 2) - 0.5) * 2.4).round() as i32),
            }
        });
    }
    /// Fine-jointed dressed stone, large and calm.
    fn dressed(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.024, 0.3);
        self.paint(|p, x, y| {
            let row = y / 16;
            let lx = wrap(x + if row == 0 { 0 } else { 16 });
            if y % 16 == 15 || lx == 31 {
                return r.at(0).scale(0.93);
            }
            let id = p.h(row, 1, 1);
            r.at((3.3 + (id - 0.5) * 1.6 + (p.n(x, y, 5, 2) - 0.5) * 2.0 + (p.h(x / 2, y / 2, 3) - 0.5) * 0.9 + if y % 16 == 0 { 0.9 } else { 0.0 }).round() as i32)
        });
    }
    /// A run of small square teeth under a ledge.
    fn dentil(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.050, 0.3);
        self.paint(|p, x, y| {
            let g = (p.n(x, y, 6, 1) - 0.5) * 1.2;
            let t = match y {
                0 => 6.0,
                1..=4 => 5.0,
                5 => 1.0,
                6..=8 => 4.0,
                9 => 0.6,
                10..=19 => {
                    let l = x % 8;
                    if l < 5 { if l == 0 { 6.0 } else if l == 4 || y == 19 { 2.4 } else { 4.6 } } else { 0.0 }
                }
                20 => 0.4,
                21 => 5.6,
                22..=24 => 4.2,
                25 => 1.4,
                26..=30 => 3.4,
                _ => 1.0,
            };
            r.at((t + g).round() as i32)
        });
    }
    /// A band of leaves on a waving stem, cut into the stone.
    fn frieze(&mut self, base: Rgb, leaf: Rgb) {
        let (r, l) = (Ramp::new(base, 0.045, 0.3), Ramp::new(leaf, 0.060, 0.4));
        self.paint(|p, x, y| {
            if y < 4 || y > 27 {
                return r.at(match y { 0 | 28 => 5, 3 | 31 => 1, _ => 4 });
            }
            let a = x as f32 / 32.0 * std::f32::consts::TAU;
            let mid = 15.5 + a.sin() * 5.0;
            let d = y as f32 - mid;
            // a curl in each hollow of the wave
            let (cx, cy) = if x < 16 { (8.0, 11.0) } else { (24.0, 20.0) };
            let (ex, ey) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let q = ex.hypot(ey);
            let turn = ey.atan2(ex) * if x < 16 { 1.0 } else { -1.0 };
            let petal = q < 6.2 && ((turn * 3.0 + q * 0.7).sin() > 0.15 || q < 1.6);
            if d.abs() < 1.2 || petal {
                l.at((4.4 - (ex + ey) * 0.22 - if q < 1.6 { -1.4 } else { 0.0 } + (p.h(x / 2, y / 2, 1) - 0.5)).round() as i32)
            } else {
                r.at((1.6 + (p.h(x / 2, y / 2, 2) - 0.5) * 0.8).round() as i32)
            }
        });
    }
    /// The head of a column: two rows of leaves turning outward under a slab.
    fn capital(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.055, 0.35);
        self.paint(|_, x, y| {
            if y < 5 {
                return r.at([5, 6, 4, 2, 0][y as usize]);
            }
            if y > 28 {
                return r.at([1, 5, 2][(y - 29) as usize]);
            }
            let row = if y < 17 { 0 } else { 1 };
            let ly = if row == 0 { y - 5 } else { y - 17 };
            let lx = wrap(x + if row == 0 { 0 } else { 4 }) % 8;
            let w = if ly < 3 { 3 } else if ly < 8 { 2 } else { 1 } + (ly < 2) as i32;
            let d = (lx - 4).abs();
            if d <= w {
                r.at(if ly < 2 { 6 } else if d == 0 { 3 } else if lx < 4 { 5 } else { 2 })
            } else {
                r.at(0)
            }
        });
    }
    /// A round head in a wreath, a little different from every wall it looks down from.
    fn medallion(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.055, 0.35);
        self.paint(|p, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.hypot(dy);
            if d > 14.5 {
                return r.at((3.0 + (p.h(x / 2, y / 2, 1) - 0.5)).round() as i32);
            }
            if d > 11.0 {
                let a = dy.atan2(dx);
                return r.at(if ((a * 9.0).sin() > 0.0) ^ (d > 12.8) { 5 } else { 1 });
            }
            if d > 10.0 {
                return r.at(0);
            }
            let (u, v) = (dx / 6.2, dy / 8.4);
            let f = u * u + v * v;
            if f > 1.0 {
                // a mane, or snakes
                return r.at(if ((dy.atan2(dx) * 7.0 + d).sin()) > 0.1 { 4 } else { 1 });
            }
            let eye = (dy + 1.5).abs() < 1.1 && (dx.abs() - 2.5).abs() < 1.2;
            let mouth = (dy - 4.0).abs() < 1.1 && dx.abs() < 2.4;
            if eye || mouth { r.at(0) } else { r.at((5.6 - f * 2.2 - dx * 0.16 + if dx.abs() < 0.8 && dy < 2.4 { 0.9 } else { 0.0 }).round() as i32) }
        });
    }
    /// Turned stone posts under a rail; the gaps are open.
    fn balusters(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.055, 0.3);
        self.each(|_, x, y| {
            if y < 6 {
                return r.at([5, 6, 4, 4, 2, 0][y as usize]).a(255);
            }
            if y > 27 {
                return r.at([5, 4, 3, 1][(y - 28) as usize]).a(255);
            }
            let l = (x % 11) as f32 - 5.0;
            let t = (y - 6) as f32 / 21.0;
            let w = 1.3 + 2.5 * (1.0 - ((t - 0.62) / 0.30).powi(2)).max(0.0) + if !(0.10..0.92).contains(&t) { 1.6 } else { 0.0 };
            if l.abs() <= w { r.at((4.2 - l * 0.8).round() as i32).a(255) } else { [0; 4] }
        });
    }
    /// Scrolls of iron between two rails.
    fn wrought(&mut self, iron: Rgb, gilt: Rgb) {
        let r = Ramp::hard(iron);
        self.each(|_, x, y| {
            if y < 3 || (27..30).contains(&y) {
                return r.at(if y % 27 == 0 { 5 } else { 2 }).a(255);
            }
            let lx = x % 16;
            if lx < 2 {
                return if (14..17).contains(&y) { gilt.a(255) } else { r.at(if lx == 0 { 4 } else { 1 }).a(255) };
            }
            for (cx, cy, s) in [(6.0f32, 9.5f32, 1.0f32), (12.0, 20.5, -1.0)] {
                let (dx, dy) = (lx as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = dx.hypot(dy);
                let a = dy.atan2(dx * s);
                let want = 1.2 + (a + std::f32::consts::PI) / std::f32::consts::TAU * 4.2;
                if (d - want).abs() < 0.75 || (d - want - 4.2).abs() < 0.6 && d < 5.4 {
                    return r.at(if dy < 0.0 { 4 } else { 2 }).a(255);
                }
            }
            if (lx + y - 24).abs() < 1 && y > 9 && y < 21 { r.at(3).a(255) } else { [0; 4] }
        });
    }
    /// Turned wood let into itself until only a little light comes through.
    fn mashrab(&mut self, wood: Rgb) {
        let r = Ramp::new(wood, 0.06, 0.4);
        self.each(|p, x, y| {
            let (lx, ly) = (x % 8, y % 8);
            let (dx, dy) = ((lx as f32 - 3.5).abs(), (ly as f32 - 3.5).abs());
            let star = (dx + dy - 3.0).abs() < 0.8 || dx.max(dy) < 1.2;
            let web = lx == 0 || ly == 0;
            if star || web { r.at(if lx + ly < 7 { 5 } else { 2 } - (p.h(x / 8, y / 8, 1) < 0.2) as i32).a(255) } else { [0; 4] }
        });
    }
    /// Overlapping boards, painted once. `worn` is how much of the paint has gone.
    fn siding(&mut self, paint: Rgb, worn: f32) {
        let (r, w) = (Ramp::new(paint, 0.030, 0.3), Ramp::new(hx(0x8C8070), 0.045, 0.3));
        self.paint(|p, x, y| {
            let (row, ly) = (y / 8, y % 8);
            let joint = (p.h(row, 0, 5) * 28.0) as i32 + 2;
            let bare = p.n(x, y * 2, 6, 7) * 0.6 + p.h(x / 2, y / 2, 8) * 0.4 < worn * 0.62;
            let grain = p.n(x, y * 4 + row * 9, 7, 2) - 0.5;
            let mut t = 4.0 - ly as f32 * 0.28 + grain * 1.6 + (p.h(row, 1, 1) - 0.5) * 0.9;
            if ly == 7 { t = 0.2 }
            if ly == 0 { t += 0.8 }
            if x == joint { t -= 1.8 }
            if bare { w.at((t - 0.6).round() as i32) } else { r.at(t.round() as i32) }
        });
    }
    /// Upright boards with a strip over every joint.
    fn batten(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.042, 0.4);
        self.paint(|p, x, y| {
            let (col, l) = (x / 8, x % 8);
            let g = p.n(x * 4 + col * 7, y, 7, 2) - 0.5;
            let t = match l { 0 => 5.6, 1 => 4.8, 2 => 0.4, _ => 3.0 + (p.h(col, 0, 1) - 0.5) * 2.0 };
            let nail = l == 0 && y % 16 == 4;
            r.at((t + g * 2.2 - if nail { 3.0 } else { 0.0 }).round() as i32)
        });
    }
    /// Slats in a frame.
    fn shutter(&mut self, paint: Rgb) {
        let r = Ramp::new(paint, 0.050, 0.35);
        self.paint(|p, x, y| {
            let e = x.min(31 - x).min(if y < 16 { y.min(15 - y) } else { (y - 16).min(31 - y) });
            if e < 3 {
                return r.at(match e { 0 => 4, 1 => 5, _ => 1 });
            }
            r.at([5, 4, 2, 0][(y % 4) as usize] + (p.h(x / 3, y, 1) > 0.8) as i32)
        });
    }
    /// A ceiling let up in steps to a small flower.
    fn coffer(&mut self, beam: Rgb, field: Rgb, flower: Rgb) {
        let (b, f, g) = (Ramp::new(beam, 0.055, 0.4), Ramp::new(field, 0.040, 0.3), Ramp::new(flower, 0.06, 0.4));
        self.paint(|p, x, y| {
            let e = rim(x, y, 32);
            let lit = x + y < 31;
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.hypot(dy);
            match e {
                0..=2 => b.at(4 + (p.n(x, y, 7, 1) > 0.6) as i32),
                3 => b.at(if lit { 0 } else { 6 }),
                4 | 5 => b.at(3),
                6 => b.at(if lit { 0 } else { 5 }),
                _ if d < 5.5 && ((dy.atan2(dx) * 4.0).cos() * 1.8 + 3.4 > d || d < 1.8) => g.at(if d < 1.8 { 6 } else { (4.2 - (dx + dy) * 0.3) as i32 }),
                _ => f.at(if e == 7 { 2 } else { 1 }),
            }
        });
    }
    /// Cut velvet, or paper that would like to be.
    fn damask(&mut self, ground: Rgb, figure: Rgb) {
        self.paint(|p, x, y| {
            let shift = if y < 16 { 0 } else { 8 };
            let (lx, ly) = ((wrap(x + shift) % 16) as f32 - 7.5, (y % 16) as f32 - 7.5);
            let u = lx.abs();
            // a leaf, a bud, a crown, mirrored about their stem
            let leaf = ((u - 3.6) / 2.6).powi(2) + ((ly - 1.8 - u * 0.4) / 3.2).powi(2) < 1.0 && !(u < 4.2 && u > 3.2);
            let bud = (u / 2.2).powi(2) + ((ly + 3.6) / 3.0).powi(2) < 1.0;
            let stem = u < 0.8 && ly > -1.0;
            let c = if leaf || bud || stem { figure } else { ground };
            c.scale(0.96 + 0.07 * p.h(x, y, 1))
        });
    }
    /// Bricks or blocks of wood set in a zigzag.
    fn herring(&mut self, base: Rgb, joint: Rgb, w: i32, vary: f32) {
        let r = Ramp::new(base, 0.045, 0.4);
        self.paint(|p, x, y| {
            let l = w * 2;
            // walk the staircase: every cell of side `w` belongs to a block lying one way or the other
            let (cx, cy) = (x / w, y / w);
            let k = (cx + cy).rem_euclid(4);
            let (a, b, id) = match k {
                0 => (x.rem_euclid(w), y.rem_euclid(w), (cx, cy, 0)),
                1 => (x.rem_euclid(w) + w, y.rem_euclid(w), (cx - 1, cy, 0)),
                2 => (y.rem_euclid(w), x.rem_euclid(w), (cx, cy, 1)),
                _ => (y.rem_euclid(w) + w, x.rem_euclid(w), (cx, cy - 1, 1)),
            };
            if b == w - 1 || a == l - 1 {
                return joint;
            }
            let n = N / w;
            let h = p.h(id.0.rem_euclid(n), id.1.rem_euclid(n), 3 + id.2);
            let g = if id.2 == 0 { p.n(x, y * 4, 7, 2) } else { p.n(x * 4, y, 7, 2) };
            r.at((3.0 + (h - 0.5) * 3.4 * vary + (g - 0.5) * 1.8 + if b == 0 || a == 0 { 0.8 } else { 0.0 }).round() as i32)
        });
    }
    /// A floor tile whose quarter is painted and turned four ways.
    fn figure(&mut self, ground: Rgb, cs: [Rgb; 3], k: i32) {
        self.paint(|p, x, y| {
            let n = 16;
            let (lx, ly) = (x % n, y % n);
            if lx == n - 1 || ly == n - 1 {
                return ground.scale(0.62);
            }
            let (u, v) = ((lx as f32 - 7.0).abs(), (ly as f32 - 7.0).abs());
            let d = u.hypot(v);
            let c = match k {
                // a star of eight
                0 => if u.max(v) < 3.6 || u + v < 5.2 { if d < 1.8 { cs[2] } else { cs[0] } } else if (u + v - 9.5).abs() < 1.2 { cs[1] } else { ground },
                // leaves toward the corners
                1 => if (u - v).abs() < 1.4 && d > 2.0 { cs[0] } else if d < 2.0 { cs[2] } else if (d - 6.0).abs() < 0.8 { cs[1] } else { ground },
                // a ring and a cross
                2 => if (d - 5.4).abs() < 1.1 { cs[0] } else if u.min(v) < 1.0 && d < 5.0 { cs[1] } else if u + v > 12.0 { cs[2] } else { ground },
                // octagon and dot
                _ => if u + v > 11.0 { cs[0] } else { ground },
            };
            c.scale(0.95 + 0.07 * p.h(x / 2, y / 2, 1))
        });
    }
    /// Curved tiles in rows, each lit along its back.
    pub(super) fn barrel_tile(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.060, 0.45);
        self.paint(|p, x, y| {
            let (row, ly) = (y / 8, y % 8);
            let (col, lx) = (x / 8, x % 8);
            let id = p.h(col, row, 1);
            let curve = [1.2, 3.0, 4.6, 5.6, 5.2, 4.0, 2.4, 0.2][lx as usize];
            let mut t = curve + (id - 0.5) * 2.0 + (p.h(x / 2, y / 2, 2) - 0.5) * 0.7;
            if ly == 0 { t = 0.2 }
            if ly == 1 { t -= 1.6 }
            if ly == 7 { t += 0.9 }
            r.at(t.round() as i32)
        });
    }
    /// Sheets of metal joined by standing folds.
    fn seam(&mut self, base: Rgb, stain: Rgb) {
        let r = Ramp::new(base, 0.040, 0.2);
        self.paint(|p, x, y| {
            let l = x % 16;
            let t = match l { 0 => 6.0, 1 => 5.0, 2 => 0.4, _ => 3.0 + (p.n(x, y, 4, 1) - 0.5) * 2.0 - if y % 32 == 31 { 1.6 } else { 0.0 } };
            let c = r.at(t.round() as i32);
            let run = p.n(x * 2, y / 5, 8, 5);
            if run > 0.68 { c.mix(stain, 0.35) } else { c }
        });
    }
    /// Rounded slates, overlapping like scales.
    fn scales(&mut self, cs: &[Rgb], pattern: impl Fn(&P, i32, i32) -> usize) {
        let rs: Vec<Ramp> = cs.iter().map(|c| Ramp::new(*c, 0.055, 0.35)).collect();
        self.paint(|p, x, y| {
            // the scale above overlaps the one below: ask from the top down
            for up in [0, 1] {
                let row = (y + up * 4) / 4;
                let off = if row % 2 == 0 { 0 } else { 4 };
                let (lx, ly) = (wrap(x + off) % 8, y - (row - 1) * 4 - 4 + up * 0);
                let col = wrap(x + off) / 8;
                let d = lx as f32 - 3.5;
                let foot = 3.4 - (d.abs() / 3.6).powi(2) * 2.6;
                if up == 0 && ly as f32 > foot {
                    continue;
                }
                let r = &rs[pattern(p, col, row.rem_euclid(8)) % rs.len()];
                let id = p.h(col, row.rem_euclid(8), 1);
                let t = 3.6 + (id - 0.5) * 1.6 - d * 0.22 + if (ly as f32 - foot).abs() < 1.0 { 1.4 } else { -0.7 * up as f32 };
                return r.at(t.round() as i32);
            }
            rs[0].at(0)
        });
    }
    /// Metal cladding with the small busy shapes of machinery nobody has the drawings of.
    fn greeble(&mut self, base: Rgb, lamp: Option<Rgb>) {
        let r = Ramp::new(base, 0.050, 0.15);
        self.each(|p, x, y| {
            // panels of several sizes, found by halving
            let (mut x0, mut y0, mut w, mut h) = (0, 0, 32, 32);
            for k in 0..4 {
                let cut = p.h(x0 * 40 + y0, w * 40 + h, k as i64 + 3);
                if w >= h && w > 6 && cut > 0.12 {
                    let m = x0 + (w as f32 * (0.35 + 0.3 * cut)) as i32 / 2 * 2;
                    if x < m { w = m - x0 } else { w -= m - x0; x0 = m }
                } else if h > 6 && cut > 0.12 {
                    let m = y0 + (h as f32 * (0.35 + 0.3 * cut)) as i32 / 2 * 2;
                    if y < m { h = m - y0 } else { h -= m - y0; y0 = m }
                }
            }
            let (lx, ly) = (x - x0, y - y0);
            let id = p.h(x0, y0, 9);
            let e = lx.min(w - 1 - lx).min(ly).min(h - 1 - ly);
            if e == 0 {
                return r.at(if lx == 0 || ly == 0 { 5 } else { 0 }).a(255);
            }
            if id < 0.22 && w > 5 && ly % 3 == 1 {
                return r.at(0).a(255); // louvres
            }
            if id > 0.86 && w > 4 && h > 4 {
                if let Some(l) = lamp {
                    if (lx - w / 2).abs() < 2 && ly == h / 2 {
                        return l.a(GLOW);
                    }
                }
            }
            if id > 0.70 && e == 2 && (lx == 2 || lx == w - 3) && (ly == 2 || ly == h - 3) {
                return r.at(6).a(255);
            }
            r.at((3.0 + (id - 0.5) * 3.0 + (p.h(x / 2, y / 2, 1) - 0.5) * 0.8).round() as i32).a(255)
        });
    }
    /// A sign one can read across the street, if one can read it.
    fn glyph(&mut self, which: [usize; 2], c: Rgb, back: Rgb, upright: bool) {
        let hot = c.mix(Rgb::WHITE, 0.62);
        self.each(|p, x, y| {
            // the tube: one glyph a block on an upright board, two small ones on a lying one
            let on = |x: i32, y: i32| -> bool {
                let (k, gx, gy) = if upright { (0, x - 5, y - 5) } else { ((x >= 16) as usize, (x % 16 - 1) * 3 / 2, (y - 9) * 3 / 2) };
                if gx < 0 || gy < 0 || gx >= 21 || gy >= 21 { return false }
                let (cx, cy) = (gx / 3, gy / 3);
                GLYPHS[which[k] % GLYPHS.len()][cy as usize] >> (6 - cx) & 1 == 1
            };
            let near = |r: i32| (-r..=r).any(|b| (-r..=r).any(|a| on(x + a, y + b)));
            let edge = rim(x, y, 32);
            if on(x, y) && on(x, y - 1) == on(x, y + 1) {
                hot.a(GLOW)
            } else if on(x, y) {
                c.a(GLOW)
            } else if near(1) {
                back.mix(c, 0.50).a(255)
            } else if near(2) {
                back.mix(c, 0.22).a(255)
            } else {
                back.scale(if edge == 0 { 0.6 } else { 0.92 + 0.12 * p.h(x / 2, y / 2, 1) }).a(255)
            }
        });
    }
    /// A picture made of lamps, to sell something.
    fn advert(&mut self, k: i32) {
        self.each(|p, x, y| {
            let (u, v) = ((x as f32 - 15.5) / 16.0, (y as f32 - 15.5) / 16.0);
            let d = u.hypot(v);
            let c = match k {
                0 => { // a bowl, steaming
                    let bowl = v > 0.0 && (u / 0.78).powi(2) + ((v + 0.05) / 0.72).powi(2) < 1.0;
                    let noodles = v.abs() < 0.10 && u.abs() < 0.74;
                    let steam = v < -0.18 && ((u * 5.0 + (v * 9.0).sin() * 0.7).rem_euclid(1.7) - 0.85).abs() < 0.22 && u.abs() < 0.55;
                    if noodles { hx(0xFFE08A) } else if bowl { if (v - 0.30).abs() < 0.07 { hx(0xFFF0E0) } else { hx(0xE8342A) } } else if steam { hx(0xFFC8A0) } else { hx(0x3A0C18) }
                }
                1 => { // an eye that has noticed one
                    let lid = 0.52 * (1.0 - (u / 0.95).powi(2)).max(0.0);
                    if v.abs() < lid { if d < 0.16 { hx(0x08060C) } else if d < 0.42 { hx(0x2AE8E0).mix(hx(0x1040C0), d * 2.0) } else { hx(0xF0F6FF) } } else if v.abs() < lid + 0.10 { hx(0xFF3D91) } else { hx(0x160A26) }
                }
                2 => { // something in a can
                    let can = u.abs() < 0.36 && v.abs() < 0.76;
                    if can { if v.abs() > 0.66 { hx(0xD8E4F0) } else if (u * 3.0 + v * 2.0).sin() > 0.3 { hx(0xFFFFFF) } else { hx(0x18A0FF) } } else if ((u * 13.0).sin() * (v * 11.0).cos()) > 0.72 { hx(0xA0F0FF) } else { hx(0x06204A) }
                }
                3 => { // a carp
                    let body = ((u + 0.08) / 0.62).powi(2) + ((v - (u * 3.0).sin() * 0.10) / 0.27).powi(2) < 1.0;
                    let tail = u > 0.42 && v.abs() < (u - 0.36) * 0.9;
                    let eye = (u + 0.45).hypot(v + 0.08) < 0.07;
                    if eye { hx(0x100808) } else if body || tail { if p.n(x, y, 5, 3) > 0.54 { hx(0xFF6A1E) } else { hx(0xFFF0E0) } } else if ((v * 14.0 + (u * 6.0).sin()).sin()) > 0.82 { hx(0x3AA0E0) } else { hx(0x0A2A50) }
                }
                4 => { // a flower with too many petals
                    let a = v.atan2(u);
                    let petal = d < 0.52 + 0.34 * (a * 8.0).cos().abs();
                    if d < 0.16 { hx(0xFFE04A) } else if petal { hx(0xFF5AB0).mix(hx(0x8A2AFF), d) } else { hx(0x140A24) }
                }
                _ => { // the mark of a chemist, or of the firm that owns him
                    let cross = u.abs().min(v.abs()) < 0.20 && u.abs().max(v.abs()) < 0.74;
                    if cross { hx(0x3AF08A) } else if (d - 0.88).abs() < 0.05 { hx(0x20A060) } else { hx(0x06180E) }
                }
            };
            // lamps, not paint: dark lines between them
            let grid = if x % 2 == 1 && y % 2 == 1 { 0.72 } else { 1.0 };
            c.scale(grid).a(GLOW)
        });
    }
    /// Panes with somebody's curtains behind them.
    fn curtained(&mut self, frame: Rgb, cloth: Rgb, nx: i32, ny: i32) {
        let (w, h) = (N / nx, N / ny);
        let f = Ramp::hard(frame);
        let c = Ramp::new(cloth, 0.05, 0.3);
        self.each(|_, x, y| {
            let (lx, ly) = (x % w, y % h);
            if lx < 2 || ly < 2 || x > 29 || y > 29 {
                return f.at(if lx == 0 || ly == 0 { 4 } else { 2 }).a(255);
            }
            let u = (x as f32 - 15.5).abs();
            let hang = 15.5 - 7.5 * (y as f32 / 31.0).powf(0.6);
            if y < 6 {
                return c.at(3 + (x / 2 % 3) - (y == 5) as i32 * 2).a(238);
            }
            if u > hang { c.at([4, 5, 3, 1][(x % 4) as usize]).a(232) } else { hx(0xB6D6E6).a(if (lx + ly * 2) % (w + 5) == 4 { 110 } else { 52 }) }
        });
    }
    /// Writing in small tubes and boxes of lamps on a dark wall.
    fn dots(&mut self, a: Rgb, b: Rgb, back: Rgb) {
        self.each(|p, x, y| {
            let (lx, ly) = (x % 4, y % 4);
            if lx < 2 && ly < 2 {
                let w = ((x / 4) as f32 * 0.78 + ((y / 4) as f32 * 0.78).sin() * 1.3).sin() * 0.5 + 0.5;
                a.mix(b, w).scale(0.55 + 0.6 * p.h(x / 4, y / 4, 1)).a(GLOW)
            } else {
                back.scale(0.9 + 0.2 * p.h(x / 2, y / 2, 2)).a(255)
            }
        });
    }
    /// Half a door: `up` for the upper one, where the light comes in if any does; the lower has the
    /// handle at its top. `k`: 0 boards on straps, 1 panels under panes, 2 panels only, 3 riveted
    /// iron, 4 a sheet of glass in a frame, 5 carved and gilt.
    pub(super) fn door(&mut self, base: Rgb, k: i32, up: bool) {
        let r = Ramp::new(base, 0.052, 0.4);
        let iron = Ramp::hard(hx(0x3E4148));
        let gilt = Ramp::hard(hx(0xD8A63C));
        self.paint(|p, x, y| {
            let yy = if up { y } else { y + 32 }; // from the lintel down
            let grain = (p.n(x * 4, y, 7, 2) - 0.5) * 1.8;
            let side = x.min(31 - x);
            if !up && (24..27).contains(&x) && (3..6).contains(&y) {
                return if k == 3 { iron.at(5) } else { gilt.at(if x == 24 && y == 3 { 6 } else { 3 }) };
            }
            match k {
                0 => {
                    let strap = matches!(yy, 7..=10 | 50..=53) && x < 24;
                    if strap { return iron.at(if yy == 7 || yy == 50 { 5 } else if x % 6 == 3 && (yy == 8 || yy == 51) { 6 } else { 2 }) }
                    if up && (11..21).contains(&x) && (13..23).contains(&y) { return if x % 4 == 0 || rim(x - 11, y - 13, 10) == 0 { iron.at(3) } else { hx(0x1A1614) } }
                    let l = x % 8;
                    r.at((3.0 + (p.h(x / 8, 0, 1) - 0.5) * 2.4 + grain + if l == 0 { -2.4 } else if l == 1 { 0.9 } else { 0.0 }).round() as i32)
                }
                1 | 2 | 5 => {
                    // rails and stiles, then what they hold
                    let rail = if up { y < 4 || y > 27 } else { y < 5 || y > 26 };
                    if side < 4 || rail || (14..18).contains(&x) {
                        return r.at((3.6 + grain * 0.6 - if side == 0 { 1.6 } else { 0.0 }).round() as i32);
                    }
                    let (lx, ly) = (if x < 14 { x - 4 } else { x - 18 }, if up { y - 4 } else { y - 5 });
                    let h = if up { 24 } else { 22 };
                    let e = lx.min(9 - lx).min(ly).min(h - 1 - ly);
                    if k == 1 && up {
                        if e == 0 || ly == 12 { return r.at(if lx == 0 || ly == 0 { 0 } else { 5 }) }
                        return hx(if (lx + ly) % 11 < 2 { 0xE8F4F8 } else { 0x9CB8C4 }).scale(0.92 + 0.10 * p.h(lx / 2, ly / 2, 3));
                    }
                    if k == 5 && e >= 2 {
                        let (dx, dy) = ((lx as f32 - 4.5).abs(), (ly - h / 2) as f32);
                        return if ((dx - 2.0).hypot(dy.rem_euclid(8.0) - 4.0) - 2.2).abs() < 0.8 { gilt.at(5) } else { r.at(1) };
                    }
                    match e { 0 => r.at(if lx < 5 && ly < h / 2 { 0 } else { 1 }), 1 => r.at(5), 2 => r.at(2), _ => r.at((3.4 + grain).round() as i32) }
                }
                3 => {
                    let rivet = side < 5 && side > 1 && yy % 8 > 5;
                    if rivet { return r.at(if side == 2 { 6 } else { 1 }) }
                    if up && (9..23).contains(&x) && (9..13).contains(&y) { return hx(if y == 9 { 0x0E1014 } else { 0x2A2E36 }) }
                    if matches!(yy, 28..=30) { return r.at(if yy == 28 { 6 } else { 1 }) }
                    r.at((3.0 + (p.n(x, y, 5, 1) - 0.5) * 2.4 - if side == 0 { 2.0 } else { 0.0 }).round() as i32)
                }
                _ => {
                    if side < 3 || (up && y < 3) || (!up && y > 27) { return r.at(if side == 0 { 5 } else { 2 }) }
                    if !up && matches!(y, 1..=2) { return iron.at(5) }
                    hx(if (x + yy * 2) % 40 < 5 { 0xE4F2F8 } else { 0xA8C6D2 }).scale(0.94 + 0.06 * p.h(x / 3, y / 3, 3))
                }
            }
        });
    }
    fn glazed(&mut self, base: Rgb) {
        let r = Ramp::new(base, 0.050, 0.35);
        self.paint(|p, x, y| {
            let row = y / 8;
            let xx = wrap(x + if row % 2 == 0 { 0 } else { 8 });
            let (lx, ly) = (xx % 16, y % 8);
            if ly == 7 || lx == 15 {
                return r.at(0).scale(0.8);
            }
            let id = p.h(xx / 16, row, 1);
            r.at((3.0 + (id - 0.5) * 2.4 + if ly == 0 { 1.0 } else if ly == 1 && lx > 1 && lx < 7 { 2.2 } else { 0.0 } - ly as f32 * 0.12).round() as i32)
        });
    }
}

#[rustfmt::skip]
pub(super) static LIST: &[(&str, Paint)] = &[
    // ---- dressed and carved stone
    ("dressed_cream", |p| p.dressed(hx(0xE4D4A8))),
    ("dressed_white", |p| p.dressed(hx(0xE8E2D4))),
    ("dressed_grey", |p| p.dressed(hx(0xA9A9A6))),
    ("dressed_rose", |p| p.dressed(hx(0xD2A08A))),
    ("rustic_cream", |p| p.rustic(hx(0xD6C498))),
    ("rustic_grey", |p| p.rustic(hx(0x8E8E8E))),
    ("rustic_dark", |p| p.rustic(hx(0x54565F))),
    ("dentil", |p| p.dentil(hx(0xDDD0AE))),
    ("dentil_white", |p| p.dentil(hx(0xE6E1D6))),
    ("dentil_dark", |p| p.dentil(hx(0x6E717C))),
    ("frieze", |p| p.frieze(hx(0xC8B98E), hx(0xE8DCB8))),
    ("frieze_gold", |p| p.frieze(hx(0x6A2A2C), hx(0xE8B84A))),
    ("frieze_dark", |p| p.frieze(hx(0x4A4C56), hx(0x8A8D98))),
    ("capital", |p| p.capital(hx(0xE0D6BC))),
    ("capital_dark", |p| p.capital(hx(0x7A7D88))),
    ("capital_gold", |p| p.capital(hx(0xE2B04A))),
    ("stone_face", |p| p.medallion(hx(0xD8CBA8))),
    ("medallion_dark", |p| p.medallion(hx(0x74777F))),
    ("baluster", |p| p.balusters(hx(0xE0D8C4))),
    ("baluster_dark", |p| p.balusters(hx(0x70737E))),
    ("wrought", |p| p.wrought(hx(0x2E3036), hx(0xD8A83A))),
    ("mashrab", |p| p.mashrab(hx(0x7A4A28))),
    ("blind_arch", |p| { let r = Ramp::new(hx(0x6C6F7A), 0.055, 0.25); p.paint(|p, x, y| {
        let lx = (x % 16) as f32 - 7.5; let u = lx.abs();
        // two pointed arches cut into the wall, a trefoil in the head of each
        let arch = if y < 13 { u < 6.0 && (u / 6.0).powi(2) * 9.0 + 3.0 < y as f32 } else { u < 5.5 };
        let foil = [(0.0f32, 9.0f32), (-2.4, 12.0), (2.4, 12.0)].iter().any(|(a, b)| (lx - a).hypot(y as f32 - b) < 1.9);
        let lip = !arch && (if y < 13 { u < 7.3 && (u / 7.3).powi(2) * 9.0 + 1.2 < y as f32 } else { u < 7.0 });
        r.at(if lip { if lx < 0.0 { 5 } else { 2 } } else if foil { 0 } else if arch { if y > 28 { 4 } else { 1 } } else { 3 + (p.h(x / 2, y / 2, 1) > 0.7) as i32 }) }) }),
    ("quatrefoil", |p| { let r = Ramp::new(hx(0x72757F), 0.055, 0.25); p.paint(|p, x, y| {
        let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
        let d = [(6.0f32, 0.0f32), (-6.0, 0.0), (0.0, 6.0), (0.0, -6.0)].iter().map(|(a, b)| (dx - a).hypot(dy - b)).fold(99.0f32, f32::min);
        let e = rim(x, y, 32);
        if e < 2 { r.at(if e == 0 { 1 } else { 5 }) } else if d < 5.4 { r.at((d * 0.25) as i32) } else if d < 7.0 { r.at(if dx + dy < 0.0 { 6 } else { 4 }) } else { r.at(3 - (p.h(x / 2, y / 2, 1) < 0.25) as i32) } }) }),
    // ---- brick
    ("brick_diaper", |p| { p.brick(hx(0x9C4A38), hx(MORTAR), 6, 16, 0.6); let s = p.s; p.over(|_, x, y, c| { let (row, xx) = (y / 6, wrap(x + if (y / 6) % 2 == 0 { 0 } else { 8 })); let k = (xx / 16 * 2 + row) % 5; if (k == 0 || (row + 5 - xx / 16 * 2) % 5 == 0) && y % 6 != 5 && xx % 16 != 15 { hx(0x3E2A2E).scale(0.9 + 0.2 * hash01(s, &[xx as i64 / 16, row as i64])) } else { c } }) }),
    ("brick_banded", |p| { p.brick(hx(0xA24C38), hx(MORTAR), 6, 16, 0.7); p.over(|p, x, y, c| if (y / 6) % 5 >= 3 && y % 6 != 5 { hx(0xDCC9A0).scale(0.92 + 0.10 * p.h(x / 2, y, 7)) } else { c }) }),
    ("brick_long", |p| p.brick(hx(0x6E5A50), hx(0x443A36), 4, 32, 1.1)),
    ("brick_ivory", |p| p.brick(hx(0xDDD2BC), hx(0xBEB29C), 4, 16, 0.7)),
    ("glazed_green", |p| p.glazed(hx(0x2E6E56))),
    ("glazed_white", |p| p.glazed(hx(0xE4E8E4))),
    ("glazed_oxblood", |p| p.glazed(hx(0x7A2A2A))),
    ("glazed_lapis", |p| p.glazed(hx(0x23479A))),
    // ---- boards
    ("siding_white", |p| p.siding(hx(0xE8E6DE), 0.10)),
    ("siding_blue", |p| p.siding(hx(0x5A86A8), 0.16)),
    ("siding_red", |p| p.siding(hx(0x9C3A30), 0.14)),
    ("siding_green", |p| p.siding(hx(0x5E8262), 0.16)),
    ("siding_yellow", |p| p.siding(hx(0xD8B458), 0.14)),
    ("siding_teal", |p| p.siding(hx(0x3E8A8C), 0.34)),
    ("siding_black", |p| p.siding(hx(0x34363C), 0.05)),
    ("siding_peeling", |p| p.siding(hx(0xB8C0B4), 0.80)),
    ("batten_dark", |p| p.batten(hx(0x5C4230))),
    ("batten_red", |p| p.batten(hx(0x8E3428))),
    ("batten_tar", |p| p.batten(hx(0x36302E))),
    ("batten_pale", |p| p.batten(hx(0xB49A70))),
    ("shutter_green", |p| p.shutter(hx(0x3E6A50))),
    ("shutter_blue", |p| p.shutter(hx(0x4A6E96))),
    ("shutter_red", |p| p.shutter(hx(0x8E3630))),
    ("shutter_white", |p| p.shutter(hx(0xDCDAD0))),
    ("frame_brick", |p| { frame(p, 0); let s = p.c.clone(); p.herring(hx(0xA4563E), hx(0xB4A890), 4, 1.0); let q = p.c.clone(); p.each(|_, x, y| if rim(x, y, 32) < 4 { s.get(x, y) } else { q.get(x, y) }) }),
    ("frame_curved", |p| { p.plaster(hx(0xEDE3CC), 1.0); let r = Ramp::new(hx(0x4E3422), 0.045, 0.4); p.over(|p, x, y, c| { let e = rim(x, y, 32); let q = (x as f32 - 15.5).abs(); let d = ((q - 17.0).hypot(y as f32 - 31.0) - 20.0).abs(); if e < 4 || d < 2.2 { r.at((3.0 + (p.n(x, y, 7, 3) - 0.5) * 2.6 + if e == 0 { 0.9 } else if e == 3 { -1.2 } else { 0.0 }) as i32) } else { c } }) }),
    // ---- ceilings, papers, floors
    ("coffer_wood", |p| p.coffer(hx(0x6E4A2E), hx(0x4A3020), hx(0xC8963E))),
    ("coffer_white", |p| p.coffer(hx(0xE8E2D2), hx(0xCFC4AA), hx(0xD8A83A))),
    ("coffer_blue", |p| p.coffer(hx(0xCDB878), hx(0x2C4C86), hx(0xF0D88A))),
    ("damask_red", |p| p.damask(hx(0x7E2430), hx(0xA23C40))),
    ("damask_green", |p| p.damask(hx(0x2E5442), hx(0x4C7A5C))),
    ("damask_blue", |p| p.damask(hx(0x2E456E), hx(0x4E6C9C))),
    ("damask_gold", |p| p.damask(hx(0xC8A45A), hx(0xE6CC8A))),
    ("damask_faded", |p| { p.damask(hx(0x9A8E74), hx(0x86785E)); p.over(|p, x, y, c| { let v = p.n(x, y, 4, 9); if v > 0.66 { hx(0x6E6250).mix(c, 0.4) } else if v < 0.28 { hx(0xC4B898).mix(c, 0.3) } else { c } }) }),
    ("paper_stripe", |p| p.paint(|p, x, y| { let l = x % 16; let c = if l < 8 { hx(0xD9CBB0) } else if l == 11 || l == 12 { hx(0x9C5A48) } else { hx(0xC4AE8E) }; c.scale(0.95 + 0.07 * p.h(x, y / 2, 1)) })),
    ("herring_oak", |p| p.herring(hx(0xB07E48), hx(0x6A4828), 8, 0.9)),
    ("herring_dark", |p| p.herring(hx(0x5A3A26), hx(0x2C1C12), 8, 0.9)),
    ("herring_brick", |p| p.herring(hx(0xA4614A), hx(0x7E6A5C), 8, 1.0)),
    ("herring_stone", |p| p.herring(hx(0xA8A498), hx(0x6E6A60), 8, 0.9)),
    ("tile_star", |p| p.figure(hx(0xEDE4D0), [hx(0x2C5C9C), hx(0xD8983A), hx(0xB23A2E)], 0)),
    ("tile_azul", |p| p.figure(hx(0xF0EEE6), [hx(0x2A56A8), hx(0x6E9AD0), hx(0x1C3A7A)], 1)),
    ("tile_cement", |p| p.figure(hx(0xD8CDB6), [hx(0x4A5A5E), hx(0xB0603E), hx(0x8E7A4A)], 2)),
    ("tile_octagon", |p| p.figure(hx(0xE8E6DE), [hx(0x26282E), hx(0x26282E), hx(0x26282E)], 3)),
    ("tile_terracotta", |p| p.tiles(hx(0xB4683E), hx(0x7A5A44), 16, 1.2, false)),
    ("tile_slate", |p| p.tiles(hx(0x4E545C), hx(0x2E3238), 16, 1.2, false)),
    ("carpet_weave", |p| { let r = Ramp::new(hx(0x6A3230), 0.050, 0.4); p.paint(|p, x, y| { let v = (x / 4 + y / 4) % 2 == 0; let l = if v { x % 4 } else { y % 4 }; r.at((3.0 + if l == 0 { -1.6 } else if l == 1 { 1.0 } else { 0.0 } + (p.h(x / 4, y / 4, 1) - 0.5) * 2.0) as i32) }) }),
    ("carpet_green", |p| p.carpet(hx(0x2E5A44), hx(0x1C3A2E), hx(0xC8B06A))),
    ("carpet_grey", |p| p.carpet(hx(0x5E6066), hx(0x46484E), hx(0x8A8C92))),
    ("rug_edge", |p| p.paint(|p, x, y| { let e = rim(x, y, 32); let c = match e { 0..=3 => hx(0x1E1C20), 4 | 5 => hx(0xC8983E), 6..=8 => hx(0x3A1A20), _ => hx(0x8E2A30) }; c.scale(0.93 + 0.10 * p.h(x, y, 1)) })),
    ("tread_plate", |p| { p.metal(hx(0x6E747C), false, 0); let r = Ramp::new(hx(0x8E949C), 0.06, 0.2); p.over(|_, x, y, c| { let (a, b) = (x % 8, y % 8); let k = (x / 8 + y / 8) % 2 == 0; let on = if k { (a - b).abs() < 2 && (1..7).contains(&a) } else { (a + b - 7).abs() < 2 && (1..7).contains(&a) }; if on { r.at(if a + b < 7 { 6 } else { 4 }) } else { c } }) }),
    // ---- roofs
    ("roof_barrel", |p| p.barrel_tile(hx(0xB4573A))),
    ("roof_barrel_old", |p| { p.barrel_tile(hx(0x9A5A40)); p.over(|p, x, y, c| if p.n(x, y, 5, 8) > 0.64 { c.mix(hx(0x7E8450), 0.55) } else { c }) }),
    ("roof_teal", |p| p.barrel_tile(hx(0x2F7E76))),
    ("roof_ash", |p| p.barrel_tile(hx(0x4A4E58))),
    ("roof_zinc", |p| p.seam(hx(0x707A88), hx(0x4E5662))),
    ("roof_patina", |p| p.seam(hx(0x5FA890), hx(0x3E7E6C))),
    ("roof_scale", |p| p.scales(&[hx(0x4C525E)], |_, _, _| 0)),
    ("roof_scale_red", |p| p.scales(&[hx(0x8E3E30), hx(0x7A3428)], |p, a, b| (p.h(a, b, 7) < 0.3) as usize)),
    ("roof_harlequin", |p| p.scales(&[hx(0x3A3E48), hx(0xC8963A), hx(0x2F6E5A), hx(0x8E3028)], |_, a, b| { let k = (a * 2 + b) % 8; let q = (b + 8 - a * 2 % 8) % 8; if k == 0 { 1 } else if q == 0 { 1 } else if (k + q) % 8 < 3 { 2 } else if k == 4 { 3 } else { 0 } })),
    ("roof_moss", |p| { p.straw(hx(0xA08A50), true); p.over(|p, x, y, c| { let v = p.n(x, y, 5, 8) * 0.7 + p.h(x / 2, y / 2, 9) * 0.3; if v > 0.52 { hx(0x6A7E38).scale(0.7 + 0.6 * p.h(x / 2, y / 2, 4)) } else { c } }) }),
    ("roof_sedum", |p| p.paint(|p, x, y| { let (_, id, ox, oy) = p.cell(x, y, 8, 0.0); let c = [0x7A9A4A, 0x8EA858, 0xA05A48, 0x5E8240, 0xB4A050][(id * 5.0) as usize % 5]; hx(c).scale(0.95 - (ox + oy) * 0.4) })),
    ("solar", |p| p.paint(|p, x, y| { let e = rim(x, y, 32); if e == 0 { hx(0xB8C0C8) } else { let (a, b) = (x % 8, y % 8); if a == 0 || b == 0 { hx(0x6E86A8) } else if a == 4 { hx(0x3E5A8A) } else { hx(0x182A54).mix(hx(0x24407A), p.h(x / 8, y / 8, 1)) } } })),
    // ---- the city
    ("travertine", |p| { p.plaster(hx(0xDDCFB4), 0.7); p.over(|p, x, y, c| { let v = p.n(x, y * 4, 5, 3); let c = if y % 16 == 15 { c.scale(0.80) } else { c.scale(0.97 + 0.05 * p.h(y / 2, 0, 1)) }; if v > 0.72 && p.h(x / 2, y, 4) > 0.4 { c.scale(0.76) } else { c } }) }),
    ("corten", |p| { p.plaster(hx(0x9A5230), 1.6); p.over(|p, x, y, c| { let v = p.n(x * 2, y / 3, 8, 5); let c = if v > 0.66 { c.mix(hx(0x5E2E1E), 0.5) } else if v < 0.3 { c.mix(hx(0xC07A3E), 0.4) } else { c }; if x == 0 || y == 0 { c.scale(0.6) } else { c } }) }),
    ("board_concrete", |p| { p.plaster(hx(0xA2A29E), 1.0); p.over(|p, x, y, c| { let l = y % 8; let g = p.n(x, y * 3 + y / 8 * 5, 7, 4); let c = c.scale(0.95 + 0.10 * g + 0.05 * (p.h(y / 8, 0, 1) - 0.5)); if l == 7 { c.scale(0.80) } else if l == 0 { c.shift(0.03, 1.0, 0.0) } else { c } }) }),
    ("concrete_rib", |p| { let r = Ramp::new(hx(0xB4B4B0), 0.045, 0.2); p.paint(|p, x, y| r.at([5, 5, 4, 0][(x % 4) as usize] - (p.n(x, y, 6, 1) < 0.35) as i32)) }),
    ("fin_steel", |p| { let r = Ramp::new(hx(0x9AA4AE), 0.055, 0.1); p.paint(|_, x, _| match x % 8 { 0 => r.at(6), 1 => r.at(4), 2 => r.at(1), _ => hx(0x1E262E) }) }),
    ("fin_wood", |p| { let r = Ramp::new(hx(0xA8703E), 0.055, 0.4); p.paint(|p, x, y| match x % 8 { 0..=3 => r.at(5 - x % 8 + (p.n(x * 4, y, 7, 2) > 0.6) as i32), 4 => r.at(0), _ => hx(0x241A14) }) }),
    ("green_wall", |p| p.paint(|p, x, y| { let (e, id, ox, oy) = p.cell(x, y, 6, 0.2); let c = [0x4E7E34, 0x5E9040, 0x3E6E3A, 0x86A04A, 0x6E4A6A, 0x3A6248][(id * 6.0) as usize % 6]; if e < 0.08 { hx(0x1C2A18) } else { hx(c).scale(1.05 - (ox + oy) * 0.9 + (p.h(x / 2, y / 2, 3) - 0.5) * 0.3) } })),
    ("glass_blue", |p| p.glass(hx(0x5E7488), 1, 1, hx(0x3A78B4), 200, 1)),
    ("glass_bronze", |p| p.glass(hx(0x4A3A2C), 1, 1, hx(0x8A6238), 205, 1)),
    ("glass_green", |p| p.glass(hx(0x4E6A5E), 1, 2, hx(0x4E9A84), 185, 1)),
    ("glass_shop", |p| p.each(|_, x, y| { let e = rim(x, y, 32); if e == 0 && (y == 0 || y == 31) { hx(0x3A3C42).a(255) } else { let s = (x + y * 2) % 64; hx(0xD6E8F0).a(if (20..24).contains(&s) || s == 27 { 84 } else { 26 }) } })),
    ("glass_curtained", |p| p.curtained(hx(0xE6E0D2), hx(0xE8DCC8), 2, 2)),
    ("glass_drape", |p| p.curtained(hx(0x4A3424), hx(0x8E3438), 2, 2)),
    ("glass_frost", |p| p.each(|p, x, y| if rim(x, y, 32) == 0 { hx(0xC8D4DA).a(255) } else { hx(0xD8E6EC).scale(0.93 + 0.10 * p.h(x / 2, y / 2, 1)).a(214) })),
    ("glass_amber", |p| p.each(|p, x, y| if (x + y) % 8 == 0 || (x - y).rem_euclid(8) == 0 || rim(x, y, 32) < 2 { hx(0x3A2C22).a(255) } else { hx(0xF0B45A).mix(hx(0xD88A34), p.h((x + y) / 8, (x - y + 64) / 8, 1)).a(168) })),
    ("glass_lancet", |p| { let cs = [0x2A4EA0, 0xA0283A, 0xD0A030, 0x2E7E5A]; p.each(|p, x, y| {
        let u = (x as f32 - 15.5).abs(); let yy = y as f32;
        let arch = if yy < 16.0 { (u / 13.0).powi(2) * 13.0 + 2.0 < yy } else { u < 13.0 };
        let mull = u < 1.0 || (yy > 16.0 && (yy - 24.0).abs() < 0.9) || ((x as f32 - 15.5).hypot(yy - 10.0) - 4.6).abs() < 0.9;
        if !arch { hx(0x5E616C).scale(0.9 + 0.2 * p.h(x / 2, y / 2, 1)).a(255) } else if mull { hx(0x2A2C34).a(255) } else if (x + y) % 6 == 0 || (x - y).rem_euclid(6) == 0 { hx(0x1C1C22).a(255) } else { hx(cs[(p.h((x + y) / 6, (x - y + 60) / 6, 2) * 4.0) as usize % 4]).a(190) } }) }),
    ("glass_rose", |p| { let cs = [0x2A4EA0, 0xB02A3A, 0xE0A82C, 0x7A3AA0, 0x2E8A5A]; p.each(|p, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = dx.hypot(dy); let a = dy.atan2(dx); let k = (a * 8.0 / std::f32::consts::TAU + 8.5).floor() as i32 % 8; let spoke = ((a * 4.0).sin() * d).abs() < 1.1 && d > 4.0; let ring = (d - 4.5).abs() < 0.8 || (d - 10.5).abs() < 0.8; if spoke || ring || rim(x, y, 32) == 0 { hx(0x24262E).a(255) } else { let z = if d < 4.5 { 2 } else if d < 10.5 { k % 5 } else { (k + 2) % 5 }; hx(cs[z as usize]).scale(0.85 + 0.3 * p.h(x / 2, y / 2, 1)).a(200) } }) }),
    ("roller", |p| { let r = Ramp::new(hx(0x9AA0A6), 0.050, 0.15); p.paint(|p, x, y| r.at([5, 4, 2, 1][(y % 4) as usize] - (p.n(x, y, 5, 1) < 0.34) as i32)) }),
    ("roller_tagged", |p| { let r = Ramp::new(hx(0x8A9096), 0.050, 0.15); p.paint(|p, x, y| { let base = r.at([5, 4, 2, 1][(y % 4) as usize]); let a = x as f32 * 0.42; let v = y as f32 - 15.0 - (a.sin() * 5.0 + (a * 2.3).sin() * 3.0); if v.abs() < 2.6 { hx(0xE83A8A).mix(hx(0x3AC8E8), x as f32 / 31.0) } else if v.abs() < 3.8 { hx(0x16161A) } else if p.h(x / 2, y / 2, 3) > 0.975 { hx(0xF0E050) } else { base } }) }),
    ("greeble_dark", |p| p.greeble(hx(0x3E444E), Some(hx(0xFFB04A)))),
    ("greeble_light", |p| p.greeble(hx(0xA8AEB6), Some(hx(0x5AE0FF)))),
    ("greeble_rust", |p| { p.greeble(hx(0x6A5E56), None); p.rusted(0.46) }),
    ("ac_unit", |p| { let r = Ramp::new(hx(0xC0C4C4), 0.05, 0.2); p.paint(|_, x, y| { let e = rim(x, y, 32); let (dx, dy) = (x as f32 - 13.0, y as f32 - 15.5); let d = dx.hypot(dy); if e == 0 { r.at(1) } else if d < 11.0 { if d < 2.4 { r.at(4) } else if (d as i32) % 3 == 0 { r.at(3) } else if ((dy.atan2(dx) + d * 0.12) * 2.0).sin() > 0.35 { hx(0x3A3E44) } else { hx(0x1C1E22) } } else if d < 12.0 { r.at(6) } else if x > 26 && y % 3 == 0 { r.at(0) } else { r.at(4) } }) }),
    ("cables", |p| { let cs = [0x1E1E22, 0x2A2A30, 0x5A1E1E, 0x1E2E4A, 0x3A3A20, 0x24242A]; p.paint(|p, x, y| { let w = ((y as f32 * 0.196).sin() * 1.6) as i32; let xx = wrap(x + w); let k = xx / 5; let l = xx % 5; if y % 16 == 3 || y % 16 == 4 { hx(0x9AA0A6).scale(if y % 16 == 3 { 1.0 } else { 0.6 }) } else { hx(cs[(p.h(k, 0, 1) * 6.0) as usize % 6]).scale([0.7, 1.3, 1.7, 1.1, 0.5][l as usize]) } }) }),
    ("glyph_pink", |p| p.glyph([0, 1], hx(0xFF3D91), hx(0x1E0E18), true)),
    ("glyph_pink2", |p| p.glyph([5, 1], hx(0xFF3D91), hx(0x1E0E18), true)),
    ("glyph_cyan", |p| p.glyph([2, 3], hx(0x2AE8E0), hx(0x0C181E), true)),
    ("glyph_cyan2", |p| p.glyph([7, 3], hx(0x2AE8E0), hx(0x0C181E), true)),
    ("glyph_amber", |p| p.glyph([4, 6], hx(0xFFB02A), hx(0x20160A), true)),
    ("glyph_amber2", |p| p.glyph([9, 6], hx(0xFFB02A), hx(0x20160A), true)),
    ("glyph_red", |p| p.glyph([8, 5], hx(0xFF3A2A), hx(0x200A0A), true)),
    ("glyph_green", |p| p.glyph([6, 0], hx(0x5AFF6A), hx(0x0A1A0E), true)),
    ("glyph_paper", |p| p.glyph([4, 2], hx(0xFFF2D8), hx(0xB02A22), true)),
    ("ad_bowl", |p| p.advert(0)),
    ("ad_eye", |p| p.advert(1)),
    ("ad_can", |p| p.advert(2)),
    ("ad_carp", |p| p.advert(3)),
    ("ad_lotus", |p| p.advert(4)),
    ("ad_cross", |p| p.advert(5)),
    ("led_blue", |p| p.dots(hx(0x3A8AFF), hx(0x2AF0E0), hx(0x10141E))),
    ("led_rose", |p| p.dots(hx(0xFF4A9A), hx(0xA04AFF), hx(0x16101E))),
    ("led_white", |p| p.dots(hx(0xFFF4DC), hx(0xD8E8FF), hx(0x1A1C20))),
    ("neon_bar_amber", |p| p.neon(hx(0xFFA82A), hx(0x201810), 0)),
    ("neon_bar_green", |p| p.neon(hx(0x5AFF7A), hx(0x101C14), 0)),
    ("neon_bar_white", |p| p.neon(hx(0xE8F4FF), hx(0x1A1C22), 0)),
    // ---- old Japan
    ("namako", |p| p.paint(|p, x, y| { let (a, b) = ((x + y).rem_euclid(16), (x - y).rem_euclid(16)); let e = a.min(15 - a).min(b.min(15 - b)); if e < 2 { hx(0xEDE8DC).scale(if e == 0 { 1.0 } else { 0.88 }) } else { hx(0x3A3E48).scale(0.9 + 0.25 * p.h(x / 2, y / 2, 1)) } })),
    ("kumiko", |p| p.each(|p, x, y| { let (a, b) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let l = |v: f32| v.abs() < 0.8; let on = x % 16 == 0 || y % 16 == 0 || l(a - b) || l(a + b) || l(a - b * 0.45) || l(b - a * 0.45) || l(a + b * 0.45) || l(b + a * 0.45); if on { hx(0x5A3C26).scale(0.9 + 0.2 * p.h(x, y / 3, 1)).a(255) } else { hx(0xF6EDD6).mix(hx(0xE6D6B4), p.n(x, y, 5, 1) * 0.6).a(GLOW) } })),
    ("screen_crane", |p| p.paint(|p, x, y| { let g = hx(0xD8B054).scale(0.92 + 0.14 * p.h(x / 8, y / 8, 1)); let e = rim(x, y, 32); if e < 2 { return hx(if e == 0 { 0x1E1816 } else { 0x5E2A20 }) } let (u, v) = (x as f32, y as f32); let body = ((u - 14.0) / 5.5).powi(2) + ((v - 17.0) / 3.2).powi(2) < 1.0; let neck = (u - (18.0 + (17.0 - v) * 0.35)).abs() < 1.1 && (7.0..17.0).contains(&v); let head = (u - 22.0).hypot(v - 7.0) < 1.7; let leg = ((u - 13.0).abs() < 0.7 || (u - 15.6).abs() < 0.7) && v > 19.0 && v < 28.0; let tail = u < 10.5 && u > 6.0 && (v - 17.5).abs() < 2.0; if head { hx(0xC0302A) } else if tail || leg { hx(0x22201E) } else if body || neck { hx(0xF4F0E6) } else if v > 26.0 + (u * 0.7).sin() * 1.5 { hx(0x4E7A5A) } else if p.n(x, y, 4, 6) > 0.70 && v < 12.0 { hx(0xEBD9A0) } else { g } })),
    ("bamboo_wall", |p| { let r = Ramp::new(hx(0xB8A054), 0.060, 0.4); p.paint(|p, x, y| { let (k, l) = (x / 4, x % 4); let node = (y + (p.h(k, 0, 1) * 16.0) as i32) % 16; if node == 0 { r.at(0) } else { r.at([2, 5, 4, 0][l as usize] + (node == 1) as i32 - (p.h(k, y / 16, 2) > 0.7) as i32) } }) }),
    ("lacquer_black", |p| { p.plaster(hx(0x1E1A1C), 1.0); p.over(|p, x, y, c| if rim(x, y, 32) == 1 { hx(0xC89A3A) } else if p.h(x, y, 5) > 0.992 { hx(0xE0B860) } else { c }) }),
    // ---- under the mountain
    ("riveted", |p| { let r = Ramp::new(hx(0x4A4C50), 0.055, 0.25); p.paint(|p, x, y| { let (lx, ly) = (x % 32, y % 16); let e = lx.min(31 - lx).min(ly).min(15 - ly); let rivet = (e == 2 || e == 3) && (lx % 6 < 2) && (ly == 2 || ly == 3 || ly == 12 || ly == 13); if e == 0 { r.at(0) } else if rivet { r.at(if (lx % 6 == 0) && (ly == 2 || ly == 12) { 6 } else { 2 }) } else { r.at((3.0 + (p.n(x, y, 5, 1) - 0.5) * 2.6 + if ly == 1 { 0.9 } else { 0.0 }).round() as i32) } }); p.rusted(0.26) }),
    ("gauges", |p| { p.metal(hx(0x5A4E3C), true, 32); p.over(|p, x, y, c| { for (cx, cy, r, k) in [(9.5f32, 10.5f32, 6.5f32, 1i64), (23.5, 9.5, 4.5, 2), (22.5, 22.5, 6.0, 3), (8.5, 23.5, 4.0, 4)] { let (dx, dy) = (x as f32 - cx, y as f32 - cy); let d = dx.hypot(dy); if d < r { let a = 2.2 + 3.6 * p.h(k as i32, 0, 5); return if d > r - 1.4 { hx(0xC8A04A) } else if (dx * a.sin() - dy * a.cos()).abs() < 0.7 && dx * a.cos() + dy * a.sin() > -0.5 { hx(0xA82A1E) } else if d > r - 2.6 && ((dy.atan2(dx) * 5.0).sin() > 0.6) { hx(0x2A2620) } else { hx(0xECE4CC) } } } c }) }),
    ("pipes_brass", |p| { let r = Ramp::new(hx(0xB8873E), 0.065, 0.35); p.paint(|p, x, y| { let l = x % 11; if l > 8 { hx(0x241A14) } else if y % 16 < 3 { hx(0x7E5626).scale(if l < 4 { 1.3 } else { 0.8 }) } else { r.at([1, 3, 5, 6, 4, 3, 2, 1, 0][l as usize]).scale(0.95 + 0.08 * p.h(l, y / 4, 1)) } }) }),
    ("mine_timber", |p| { p.bark(hx(0x6A5038), hx(0x34261C), 0.6); p.over(|_, x, y, c| if y < 3 || y > 28 { hx(0x4E5258).scale(if y % 28 == 0 { 1.2 } else { 0.8 }) } else if (y == 5 || y == 26) && x % 10 == 4 { hx(0x9AA0A6) } else { c }) }),
    // ---- by the sea
    ("tarred", |p| { p.planks(hx(0x3A3430), 4, 1.3); p.over(|p, x, y, c| if p.n(x * 2, y / 3, 7, 6) > 0.72 { c.mix(hx(0x0E0C0C), 0.6) } else { c }) }),
    ("hull_red", |p| { p.siding(hx(0x8A2E26), 0.22); p.over(|p, x, y, c| if y > 26 && p.h(x / 2, y / 2, 6) > 0.7 { hx(0xC8C0A8) } else { c }) }),
    ("hull_green", |p| p.siding(hx(0x2E5E50), 0.24)),
    ("driftwood", |p| { p.planks(hx(0xB0A894), 3, 1.3); p.over(|p, x, y, c| if p.n(x, y * 3, 6, 9) > 0.70 { c.scale(0.78) } else { c }) }),
    ("barnacles", |p| { p.cobble(hx(0x6E7470), hx(0x3E4644), 5); p.over(|p, x, y, c| { let (_, id, ox, oy) = p.cell(x, y, 8, 0.0); let d = ox.hypot(oy); if id > 0.50 && d < 0.34 { if d < 0.12 { hx(0x2E2A28) } else { hx(0xD0C8B4).scale(1.0 - (ox + oy) * 0.8) } } else if p.n(x, y, 5, 8) > 0.62 { c.mix(hx(0x4E6A3A), 0.6) } else { c } }) }),
    ("rope_bale", |p| { let r = Ramp::new(hx(0xB49A68), 0.060, 0.4); p.paint(|p, x, y| { let (row, ly) = (y / 8, y % 8); let s = (x + ly * 2 + row * 3) % 6; if ly == 7 { r.at(0) } else { r.at([1, 3, 5, 5, 4, 2][s as usize] - (ly == 6) as i32 * 2 + (p.h(x / 2, y, 1) > 0.8) as i32) } }) }),
    ("sailcloth", |p| p.each(|p, x, y| { let seam = x % 16 == 0; let v = 0.90 + (p.n(x, y, 4, 1) - 0.5) * 0.14 + if (x + y) % 2 == 0 { 0.02 } else { 0.0 }; hx(0xE8DEC4).scale(if seam { v * 0.80 } else { v }).a(255) })),
    // ---- the dry country
    ("adobe", |p| { p.soil(hx(0xC99A66), 0.7, 0.03); p.over(|p, x, y, c| if p.h(x / 3, y, 6) > 0.955 { hx(0xE0C080) } else if (p.n(x, y, 4, 8) - 0.5).abs() < 0.012 { c.scale(0.76) } else { c }) }),
    ("adobe_white", |p| { p.plaster(hx(0xEFE4CC), 1.3); p.over(|p, x, y, c| if p.n(x, y, 5, 8) > 0.74 { hx(0xCFA676).mix(c, 0.4) } else { c }) }),
    ("glaze_beast", |p| { p.glazed(hx(0x1E4496)); let r = Ramp::new(hx(0xDFA83E), 0.06, 0.4); p.over(|_, x, y, c| { let (u, v) = (x as f32, y as f32); let body = ((u - 17.0) / 8.5).powi(2) + ((v - 15.5) / 3.6).powi(2) < 1.0; let head = ((u - 6.5) / 3.4).powi(2) + ((v - 11.0) / 3.2).powi(2) < 1.0; let mane = (u - 9.5).hypot(v - 12.5) < 4.3; let legs = v > 17.0 && v < 26.0 && ((u - 11.0 - (v - 17.0) * 0.12).abs() < 1.3 || (u - 14.5).abs() < 1.2 || (u - 21.0 - (v - 17.0) * 0.10).abs() < 1.3 || (u - 24.5).abs() < 1.2); let tail = (u - 26.0 - (13.0 - v).max(0.0) * 0.25).abs() < 1.0 && (7.0..16.0).contains(&v); if (u - 5.5).abs() < 0.8 && (v - 10.5).abs() < 0.8 { hx(0x1A1A2A) } else if mane && !head { hx(0xB4622E).scale(if (x + y) % 3 == 0 { 0.8 } else { 1.1 }) } else if body || head || legs || tail { r.at((5.2 - (v - 13.0) * 0.28) as i32) } else { c } }) }),
    ("glaze_rosette", |p| { p.glazed(hx(0x2A5CB0)); p.over(|_, x, y, c| { let (dx, dy) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let d = dx.hypot(dy); if d < 1.6 { hx(0xE8B03A) } else if d < 6.4 && (dy.atan2(dx) * 4.0).cos().abs() > 0.32 { hx(0xF2EAD6) } else { c } }) }),
    ("hiero", |p| { p.dressed(hx(0xDCC48E)); let cs = [0x2A5CA0, 0xB03A28, 0x2E7E62, 0x2A2420]; p.over(|p, x, y, c| { if y < 2 || y > 29 { return hx(0x2A5CA0) } if y == 2 || y == 29 { return hx(0xD8983A) } let (gx, gy) = (x / 11, (y - 4) / 12); let (lx, ly) = ((x % 11) as f32 - 5.0, ((y - 4) % 12) as f32 - 5.5); let k = (p.h(gx, gy, 3) * 6.0) as i32; let on = match k { 0 => (lx.hypot(ly) - 3.2).abs() < 0.8 || lx.hypot(ly) < 1.0, 1 => (lx.abs() < 0.8 && ly > -3.0) || (ly + 3.0).hypot(lx) < 1.8 || (ly.abs() < 0.8 && lx.abs() < 3.0), 2 => (ly - (lx * 1.2).sin() * 1.4).abs() < 0.9 && lx.abs() < 4.4, 3 => ((lx / 4.2).powi(2) + (ly / 2.2).powi(2) - 0.8).abs() < 0.35 || lx.hypot(ly) < 1.2, 4 => ly > -3.5 && ly < 4.0 && (lx.abs() - (ly + 3.5) * 0.45).abs() < 0.9, _ => (lx + 1.0).abs() < 0.9 && ly.abs() < 4.0 || (ly + 2.5 - lx * 0.3).abs() < 1.2 && lx > 0.0 && lx < 4.0 }; if on { hx(cs[(p.h(gx, gy, 4) * 4.0) as usize % 4]) } else { c } }) }),
    ("bone_inlay", |p| p.paint(|p, x, y| { let (lx, ly) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let (u, v) = (lx.abs(), ly.abs()); let on = (u + v - 7.0).abs() < 1.0 || (u.max(v) < 3.4 && u.min(v) < 1.0) || (u > 6.0 && v > 6.0); (if on { hx(0xE8DCC0) } else { hx(0x4A3024) }).scale(0.94 + 0.10 * p.h(x / 2, y / 2, 1)) })),
    ("reed_mat", |p| { let r = Ramp::new(hx(0xC0A868), 0.055, 0.4); p.paint(|p, x, y| { let v = (x / 8 + y / 8) % 2 == 0; let l = if v { y % 2 } else { x % 2 }; let e = if v { x % 8 } else { y % 8 }; r.at(if e == 0 { 1 } else { 3 + l * 2 - (p.h(x / 8, y / 2, 1) > 0.7) as i32 }) }) }),
    // ---- doors, upper and lower halves
    ("door_oak_up", |p| p.door(hx(0xA07848), 1, true)),
    ("door_dark_up", |p| p.door(hx(0x4E3424), 2, true)),
    ("door_red_up", |p| p.door(hx(0x8E2C28), 1, true)),
    ("door_green_up", |p| p.door(hx(0x3E6A52), 1, true)),
    ("door_blue_up", |p| p.door(hx(0x3E5E8E), 1, true)),
    ("door_blue", |p| p.door(hx(0x3E5E8E), 1, false)),
    ("door_black_up", |p| p.door(hx(0x24262C), 2, true)),
    ("door_black", |p| p.door(hx(0x24262C), 2, false)),
    ("door_plank_up", |p| p.door(hx(0x7E6242), 0, true)),
    ("door_plank", |p| p.door(hx(0x7E6242), 0, false)),
    ("door_iron_up", |p| p.door(hx(0x6A7078), 3, true)),
    ("door_iron", |p| p.door(hx(0x6A7078), 3, false)),
    ("door_pane_up", |p| p.door(hx(0x4E545C), 4, true)),
    ("door_pane", |p| p.door(hx(0x4E545C), 4, false)),
    ("door_gilt_up", |p| p.door(hx(0x5A2A24), 5, true)),
    ("door_gilt", |p| p.door(hx(0x5A2A24), 5, false)),
    ("door_white_up", |p| p.door(hx(0xDCD8CE), 1, true)),
    ("door_white", |p| p.door(hx(0xDCD8CE), 1, false)),
    // ---- gold and the like
    ("gilt", |p| { let r = Ramp::new(hx(0xE2AE3C), 0.065, 0.4); p.paint(|p, x, y| { let e = rim(x, y, 32); let (dx, dy) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs()); let q = (dx + dy - 9.0).abs() < 1.2 || ((dx - 4.0).hypot(dy - 4.0) - 3.0).abs() < 0.9; if e == 1 { r.at(6) } else if e == 2 { r.at(0) } else if q { r.at(6) } else { r.at(3 + (p.h(x / 2, y / 2, 1) > 0.6) as i32) } }) }),
];
