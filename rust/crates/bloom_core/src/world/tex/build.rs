//! What people build with: carved stone, painted boards, tiles, papers, iron, light.
//!
//! The rules of the house (`tex.rs`): thirty-two texels to the metre, whole tones and dark joints (`cut.rs`), the light from
//! above and the left, and everything tiles.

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
    /// Lay a figure on what is there: lit where the light meets it, dark on its far side, and a line of shadow beside that.
    fn figured(&mut self, r: &Ramp, shade: f32, on: impl Fn(&P, i32, i32) -> bool) {
        let m: Vec<bool> = (0..N * N).map(|i| on(self, i % N, i / N)).collect();
        let is = |x: i32, y: i32| m[(wrap(y) * N + wrap(x)) as usize];
        self.over(|_, x, y, c| {
            if is(x, y) {
                let (near, far) = (!is(x - 1, y) || !is(x, y - 1), !is(x + 1, y) || !is(x, y + 1));
                r.at(if near && far { 4 } else if near { 5 } else if far { 2 } else { 3 })
            } else if is(x - 1, y) || is(x, y - 1) || is(x - 1, y - 1) {
                c.scale(shade)
            } else {
                c
            }
        });
    }
    /// One tone, and the odd dash in it a shade off. For whatever people look at all day.
    fn calm(&mut self, base: Rgb, punch: f32, share: f32) {
        let r = tones(base, punch);
        self.paint(|p, x, y| r.at(3 + p.fleck(x, y, 3, share)));
    }
    /// Little cones with a hole in the top, wherever one of them could get a hold between `from` and `to`.
    fn barnacle(&mut self, n: i64, from: i32, to: i32) {
        const CONE: [(i32, i32, i32); 12] = [(1, 0, 5), (2, 0, 4), (0, 1, 5), (1, 1, 0), (2, 1, 4), (3, 1, 2), (0, 2, 4), (1, 2, 3), (2, 2, 2), (3, 2, 1), (1, 3, 1), (2, 3, 1)];
        let r = tones(hx(0xCFC6B0), 1.1);
        for i in 0..n {
            let (x, y) = ((hash01(self.s, &[i, 81]) * 32.0) as i32, from + (hash01(self.s, &[i, 82]) * (to - from) as f32) as i32);
            for (dx, dy, t) in CONE {
                self.c.set(wrap(x + dx), wrap(y + dy), r.at(t));
            }
        }
    }
    /// Blocks as wide as the metre and half as high, with a channel cut round each: the foot of a
    /// great house.
    fn rustic(&mut self, base: Rgb) {
        let r = tones(base, 1.0);
        let ids = self.pieces(|_, x, y| {
            let (row, ly) = (y / 16, y % 16);
            let lx = wrap(x + if row == 0 { 0 } else { 16 });
            if ly > 13 || lx > 29 { -1 } else { row }
        });
        let joint = r.at(0).scale(0.86);
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                // (the channel is not all of one depth: its upper lip still gets some light)
                return if ids.at(x, y + 1) >= 0 { r.at(1) } else { joint };
            }
            r.at((3 + ids.edge(x, y, 3) + p.fleck(x, y, 2, 0.17)).max(1))
        });
    }
    /// Fine-jointed dressed stone, large and calm: a thin line round each block, and along it an edge as sharp as the day it
    /// was cut.
    fn dressed(&mut self, base: Rgb) {
        let (r, j) = (coat(base, 0.62), tones(base, 1.0));
        let ids = self.pieces(|_, x, y| {
            let (row, ly) = (y / 16, y % 16);
            let lx = wrap(x + if row == 0 { 0 } else { 16 });
            if ly == 15 || lx == 31 { -1 } else { row }
        });
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                return j.at(if p.h(x / 3, y, 4) < 0.24 { 0 } else { 1 }).mix(j.at(0), 0.4);
            }
            r.at(3 + ids.edge(x, y, 1) * 2 - (ids.at(x, y + 1) < 0) as i32 + p.fleck(x, y, 2, 0.13))
        });
    }
    /// A run of small square teeth under a ledge.
    fn dentil(&mut self, base: Rgb) {
        let r = tones(base, 0.94);
        self.paint(|p, x, y| {
            let l = x % 8;
            let dash = p.fleck(x, y, 1, 0.12);
            r.at(match y {
                0 => 5,
                1..=4 => 4 + dash.min(0),
                5 => 2,
                6 => 0,
                7 => 5,
                8 => 4,
                9 => 2,
                10 => 0,
                // the teeth: a lit side, a dark side, and between them the shade of the ledge
                11..=19 if l < 5 => if y == 19 { if l == 4 { 1 } else { 2 } } else if l == 0 { 5 } else if l == 4 { 2 } else { 4 },
                11..=19 => (y > 12 && l > 5) as i32,
                20 => if l < 6 { 0 } else { 1 },
                21 => 5,
                22..=25 => 3 + dash,
                26 => 2,
                27 => 0,
                28 => 5,
                29 | 30 => 3 + dash,
                _ => 1,
            })
        });
    }
    /// A band of leaves on a waving stem, cut into the stone.
    fn frieze(&mut self, base: Rgb, leaf: Rgb) {
        let (r, l) = (tones(base, 0.95), tones(leaf, 1.0));
        self.paint(|p, x, y| match y {
            0 => r.at(5),
            1 | 2 | 29 | 30 => r.at(4),
            3 | 31 => r.at(1),
            28 => r.at(5),
            4 => r.at(0),
            _ => r.at(if p.fleck(x, y, 2, 0.16) == 0 { 2 } else { 1 }),
        });
        self.figured(&l, 0.55, |_, x, y| {
            if y < 5 || y > 27 {
                return false;
            }
            let mid = 15.5 + (x as f32 / 32.0 * std::f32::consts::TAU).sin() * 5.0;
            // a curl in each hollow of the wave
            let (cx, cy) = if x < 16 { (8.0, 11.0) } else { (24.0, 20.0) };
            let (ex, ey) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let q = ex.hypot(ey);
            let turn = ey.atan2(ex) * if x < 16 { 1.0 } else { -1.0 };
            (y as f32 - mid).abs() < 1.1 || q < 6.4 && ((turn * 3.0 + q * 0.7).sin() > 0.15 || q < 1.6)
        });
    }
    /// The head of a column: two rows of leaves turning outward under a slab.
    fn capital(&mut self, base: Rgb) {
        let r = ramp(base, 0.055, 0.35);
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
        let r = ramp(base, 0.055, 0.35);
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
        let r = ramp(base, 0.055, 0.3);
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
        let r = ramp_hard(iron);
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
        let r = ramp(wood, 0.06, 0.4);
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
        let (r, w) = (coat(paint, 0.82), tones(hx(0x8C7C68), 0.85));
        self.paint(|p, x, y| {
            let (row, ly) = (y / 8, y % 8);
            let joint = (row * 13 + 4 + (p.h(row, 0, 5) * 6.0) as i32) % N;
            // it comes off in strips along the board, from the joints and the lower edge first
            let bare = |x: i32, y: i32| {
                let (x, y) = (wrap(x), wrap(y));
                let k = 4 + (p.h(y / 2, 0, 7) * 5.0) as i32;
                let v = p.h(wrap(x + (p.h(y / 2, 1, 7) * 32.0) as i32) / k, y / 2, 8) * 0.94 + p.h(x, y, 9) * 0.06;
                v < worn * 0.80 - 0.10 + if (x - joint).abs() < 3 && y % 8 > 3 { 0.16 } else { 0.0 }
            };
            let t = match ly { 7 => 0, 0 => 5, 1 => 4, 6 => 2, _ => 3 };
            let t = if x == joint { if ly == 7 { 0 } else { 1 } } else if x == wrap(joint + 1) && ly < 6 { 4 } else { t };
            if ly == 3 && (x == wrap(joint - 3) || x == wrap(joint + 3)) {
                return r.at(1);
            }
            if ly < 7 && bare(x, y) {
                // the paint has a thickness: a line of shade under its edge
                return w.at(if !bare(x, y - 1) || !bare(x - 1, y) { 1 } else { (t - 1).max(1) + p.stroke(x, y, 6, 0.4) });
            }
            r.at((t + if t == 3 { p.stroke(x, y, 2, 0.17) } else { 0 }).max(0))
        });
    }
    /// Upright boards with a strip over every joint.
    fn batten(&mut self, base: Rgb) {
        let r = coat(base, 1.0);
        self.paint(|p, x, y| {
            let (col, l) = (x / 8, x % 8);
            let k = p.h(col, 0, 1);
            let own = if k < 0.34 { -1 } else if k > 0.80 { 1 } else { 0 };
            if l == 0 && y % 16 == 4 {
                return r.at(1);
            }
            r.at((match l { 0 => 5, 1 => 4, 2 => 0, 3 => 2, _ => 3 + own } + if l == 2 { 0 } else { p.stroke(y, x, 2, 0.32) }).max((l != 2) as i32))
        });
    }
    /// Slats in a frame: the light on the edge of each, the dark under it.
    fn shutter(&mut self, paint: Rgb) {
        let r = coat(paint, 1.05);
        // (they are painted white behind, or worn to it: the edges are the palest thing about them)
        let edge = r.at(6).mix(hx(0xF2E8D2), 0.42);
        self.paint(|_, x, y| {
            let (u, d) = if y < 16 { (y, 15 - y) } else { (y - 16, 31 - y) };
            let (near, far) = (x.min(u), (31 - x).min(d));
            match near.min(far) {
                0 => r.at(if near <= far { 5 } else { 1 }),
                1 | 2 if x.min(31 - x) < 3 && (y == 4 || y == 27) && x.min(31 - x) == 1 => r.at(1),
                1 => r.at(4),
                2 => r.at(3),
                3 => r.at(if near <= far { 0 } else { 4 }),
                _ => match (u - 4) % 3 {
                    0 => edge,
                    1 => r.at(3),
                    _ => r.at(0),
                },
            }
        });
    }
    /// A ceiling let up in steps to a small flower.
    fn coffer(&mut self, beam: Rgb, field: Rgb, flower: Rgb) {
        let (b, f, g) = (tones(beam, 0.95), tones(field, 0.9), tones(flower, 1.0));
        self.paint(|p, x, y| {
            let e = rim(x, y, 32);
            let lit = x.min(y) <= (31 - x).min(31 - y);
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.hypot(dy);
            match e {
                0 => b.at(if lit { 2 } else { 1 }),
                1 | 2 => b.at(3 + p.stroke(if x.min(31 - x) < 3 { y } else { x }, if x.min(31 - x) < 3 { x } else { y }, 1, 0.2)),
                3 => b.at(if lit { 0 } else { 5 }),
                4 | 5 => b.at(if lit { 2 } else { 4 }),
                6 => b.at(if lit { 0 } else { 5 }),
                _ if d < 5.5 && ((dy.atan2(dx) * 4.0).cos() * 1.8 + 3.4 > d || d < 1.8) => g.at(if d < 1.8 { 6 } else if dx + dy < 0.0 { 5 } else { 3 }),
                _ if (dx - 1.0).hypot(dy - 1.0) < 4.6 => f.at(1),
                _ => f.at(if e == 7 && lit { 1 } else { 3 }),
            }
        });
    }
    /// Cut velvet, or paper that would like to be: a figure of one tone on a ground of another, with a lighter edge to it.
    fn damask(&mut self, ground: Rgb, figure: Rgb) {
        self.calm(ground, 0.55, 0.07);
        let r = coat(figure, 0.55);
        self.figured(&r, 0.86, |_, x, y| {
            let shift = if y < 16 { 0 } else { 8 };
            let (lx, ly) = ((wrap(x + shift) % 16) as f32 - 7.5, (y % 16) as f32 - 7.5);
            let u = lx.abs();
            // a leaf, a bud, a crown, mirrored about their stem
            let leaf = ((u - 3.6) / 2.6).powi(2) + ((ly - 1.8 - u * 0.4) / 3.2).powi(2) < 1.0 && !(u < 4.2 && u > 3.2);
            let bud = (u / 2.2).powi(2) + ((ly + 3.6) / 3.0).powi(2) < 1.0;
            leaf || bud || u < 0.8 && ly > -1.0
        });
    }
    /// Bricks or blocks of wood set in a zigzag.
    fn herring(&mut self, base: Rgb, joint: Rgb, w: i32, vary: f32) {
        let r = coat(base, 0.95);
        let joint = joint.mix(r.at(0), 0.72);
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
            let own = if h < 0.27 * vary { -1 } else if h > 1.0 - 0.27 * vary { 1 } else { 0 };
            let g = if w < 6 { 0 } else if id.2 == 0 { p.stroke(x, y, 2, 0.26) } else { p.stroke(y, x, 2, 0.26) };
            r.at((3 + own + if a == 0 || b == 0 { 1 } else if a == l - 2 || b == w - 2 { -1 } else { g }).max(1))
        });
    }
    /// A floor tile whose quarter is painted and turned four ways.
    fn figure(&mut self, ground: Rgb, cs: [Rgb; 3], k: i32) {
        let grout = tones(ground, 1.0).at(1);
        self.paint(|p, x, y| {
            let n = 16;
            let (lx, ly) = (x % n, y % n);
            if lx == n - 1 || ly == n - 1 {
                return grout;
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
            // the glaze: light along two edges, and one tile in five fired a little longer
            let c = if p.h(x / n, y / n, 1) < 0.2 { c.scale(0.965) } else { c };
            if lx == 0 || ly == 0 { c.shift(0.05, 1.0, 0.0) } else if lx == n - 2 || ly == n - 2 { c.scale(0.86) } else { c }
        });
    }
    /// Curved tiles in rows, each lit along its back.
    pub(super) fn barrel_tile(&mut self, base: Rgb) {
        let r = fired(base, 1.05);
        self.paint(|p, x, y| {
            let (row, ly) = (y / 8, y % 8);
            let (col, lx) = (x / 8, x % 8);
            if ly == 0 {
                return r.at(0);
            }
            let id = p.h(col, row, 1);
            let own = if id < 0.25 { -1 } else if id > 0.78 { 1 } else { 0 };
            let t = [2, 4, 5, 4, 3, 3, 2, 0][lx as usize];
            if lx == 7 {
                return r.at((ly < 6) as i32);
            }
            r.at((t + own.min(5 - t) + if ly == 1 { -1 } else { (ly == 7) as i32 }).max(1))
        });
    }
    /// Sheets of metal joined by standing folds.
    fn seam(&mut self, base: Rgb, stain: Rgb) {
        let r = tones(base, 0.9);
        self.paint(|p, x, y| {
            let l = x % 16;
            match l {
                0 => r.at(5),
                1 => r.at(4),
                2 => r.at(0),
                _ if y == 31 => r.at(1),
                _ if y == 0 => r.at(4),
                // water has run down it in thin lines
                _ => { let g = p.stroke(y, x, 1, 0.13); if g < 0 { r.at(3).mix(stain, 0.55) } else { r.at(3 + g - (l == 3) as i32) } }
            }
        });
    }
    /// Rounded slates, overlapping like scales.
    pub(super) fn scales(&mut self, cs: &[Rgb], pattern: impl Fn(&P, i32, i32) -> usize) {
        let rs: Vec<Ramp> = cs.iter().map(|c| fired(*c, 1.0)).collect();
        // how far one hangs down over the course below, across its breadth
        const HANG: [i32; 8] = [0, 2, 3, 3, 3, 3, 2, 0];
        self.paint(|p, x, y| {
            let (row, ly) = (y / 8, y % 8);
            // the course above first: whatever of it hangs down here lies on top
            let of = |row: i32| {
                let xx = wrap(x + if row.rem_euclid(2) == 0 { 0 } else { 4 });
                (xx / 8, xx % 8)
            };
            let above = HANG[of(row - 1).1 as usize];
            let (row, ly) = if ly < above { (row - 1, ly + 8) } else { (row, ly) };
            let ((col, lx), row) = (of(row), row.rem_euclid(4));
            let r = &rs[pattern(p, col, row) % rs.len()];
            if ly == above {
                return r.at(0);
            }
            let foot = HANG[lx as usize] + 7;
            let id = p.h(col, row, 1);
            let own = if id < 0.28 { -1 } else if id > 0.76 { 1 } else { 0 };
            let t = if ly == foot { 5 } else if ly + 1 == foot && lx < 4 || lx == 0 { 4 } else if lx == 6 { 2 } else { 3 };
            r.at(if lx == 7 { 1 } else { (t + own).max(1) })
        });
    }
    /// Metal cladding with the small busy shapes of machinery nobody has the drawings of.
    fn greeble(&mut self, base: Rgb, lamp: Option<Rgb>) {
        let r = tones(base, 0.95);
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
            r.at((3 + ((id - 0.5) * 3.0).round() as i32 + (lx == 1 || ly == 1) as i32 - (lx == w - 2 || ly == h - 2) as i32 + p.fleck(x, y, 1, 0.08)).max(1)).a(255)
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
                back.scale(if edge == 0 { 0.6 } else { 1.0 + 0.10 * p.fleck(x, y, 1, 0.14) as f32 }).a(255)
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
        let f = ramp_hard(frame);
        let c = ramp(cloth, 0.05, 0.3);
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
                back.scale(if ly == 3 { 0.72 } else { 1.0 }).a(255)
            }
        });
    }
    /// Half a door: `up` for the upper one, where the light comes in if any does; the lower has the
    /// handle at its top. `k`: 0 boards on straps, 1 panels under panes, 2 panels only, 3 riveted
    /// iron, 4 a sheet of glass in a frame, 5 carved and gilt.
    pub(super) fn door(&mut self, base: Rgb, k: i32, up: bool) {
        let r = coat(base, 1.0);
        let iron = tones(hx(0x4A4E58), 1.2);
        let gilt = tones(hx(0xD8A63C), 1.15);
        self.paint(|p, x, y| {
            let yy = if up { y } else { y + 32 }; // from the lintel down
            let side = x.min(31 - x);
            if !up && (24..28).contains(&x) && (3..7).contains(&y) {
                let m = if k == 3 { &iron } else { &gilt };
                match (x - 24, y - 3) { (0, 0) => return m.at(6), (0..=2, 0..=2) => return m.at(if x == 26 || y == 5 { 2 } else { 4 }), (1.., 3) | (3, 1..) => return r.at(0), _ => {} }
            }
            // glass by day: a pale sky, and a glint across it
            let pane = |k: i32| hx(match k.rem_euclid(13) { 0 | 1 => 0xE6F4F8, 3 => 0xBCD8E2, _ => 0x8DB2C2 });
            match k {
                0 => {
                    let l = x % 8;
                    let strap = matches!(yy, 7..=10 | 50..=53) && x < 25;
                    if strap {
                        let q = (yy - 7) % 43;
                        return iron.at(if x == 24 { 1 } else if x % 6 == 3 && (q == 1 || q == 2) { if q == 1 { 6 } else { 1 } } else { [5, 3, 2, 0][q as usize] });
                    }
                    if up && (11..21).contains(&x) && (13..23).contains(&y) {
                        let e = rim(x - 11, y - 13, 10);
                        return if e == 0 { iron.at(if x == 11 || y == 13 { 4 } else { 1 }) } else if x % 3 == 0 { iron.at(3) } else { hx(0x17120F) };
                    }
                    if matches!(yy, 11 | 54) && x < 25 { return r.at(1) }
                    let own = p.h(x / 8, 0, 1);
                    let own = if own < 0.3 { -1 } else if own > 0.75 { 1 } else { 0 };
                    r.at((match l { 7 => return r.at(0), 0 => 5, 6 => 2, _ => 3 } + own + p.stroke(y, x, 2, 0.30)).max(1))
                }
                1 | 2 | 5 => {
                    if side == 0 {
                        return r.at(1);
                    }
                    if up && y == 0 || !up && y == 31 {
                        return r.at(if up { 5 } else { 0 });
                    }
                    // rails and stiles, then what they hold
                    let rail = if up { y < 4 || y > 27 } else { y < 5 || y > 26 };
                    let stile = side < 4 || (14..18).contains(&x);
                    if stile || rail {
                        if !stile && (x == 4 || x == 18) { return r.at(2) }
                        let g = if stile { p.stroke(y, x, 2, 0.14) } else { p.stroke(x, y, 3, 0.14) };
                        return r.at(if x == 1 || x == 14 { 4 } else if x == 30 || x == 17 { 2 } else { 3 + g });
                    }
                    let (lx, ly) = (if x < 14 { x - 4 } else { x - 18 }, if up { y - 4 } else { y - 5 });
                    let h = if up { 24 } else { 22 };
                    let (near, far) = (lx.min(ly), (9 - lx).min(h - 1 - ly));
                    let (e, lit) = (near.min(far), near <= far);
                    if k == 1 && up {
                        if e == 0 { return r.at(if lit { 0 } else { 5 }) }
                        if ly == 11 || ly == 12 { return r.at(if ly == 11 { 4 } else { 1 }) }
                        return if ly == 1 || ly == 13 || lx == 1 { hx(0x6E94A6) } else { pane(lx + ly - if ly > 12 { 5 } else { 0 }) };
                    }
                    if k == 5 && e >= 2 {
                        let (dx, dy) = ((lx as f32 - 4.5).abs(), (ly - h / 2) as f32);
                        return if ((dx - 2.0).hypot(dy.rem_euclid(8.0) - 4.0) - 2.2).abs() < 0.8 { gilt.at(if dy.rem_euclid(8.0) < 4.0 { 5 } else { 3 }) } else { r.at(1) };
                    }
                    r.at(match e { 0 => if lit { 0 } else { 5 }, 1 => if lit { 1 } else { 2 }, 2 => if lit { 5 } else { 1 }, _ => 3 + p.stroke(y, x, 4, 0.16) })
                }
                3 => {
                    if side == 0 { return r.at(if x == 0 { 1 } else { 0 }) }
                    if up && (8..24).contains(&x) && (9..14).contains(&y) {
                        return if y == 9 { r.at(0) } else if y == 13 { r.at(5) } else { hx(if y == 10 { 0x0E1014 } else { 0x23272E }) };
                    }
                    match yy { 28 => return r.at(5), 29 | 30 => return r.at(if yy == 29 { 4 } else { 2 }), 31 => return r.at(0), _ => {} }
                    // rivets down both sides, two by two
                    match (if x < 16 { x - 3 } else { x - 27 }, yy % 8) { (0, 5) => return r.at(6), (0 | 1, 5 | 6) => return r.at(4), (2, 5..=7) | (0 | 1, 7) => return r.at(1), _ => {} }
                    r.at((3 + (x == 1) as i32 * 2 - (x == 30) as i32 + p.stroke(x, y, 1, 0.16)).max(1))
                }
                _ => {
                    let foot = !up && y > 27;
                    if side < 3 || up && y < 3 || foot {
                        let (near, far) = (if up { x.min(y) } else { x }, if up { 31 - x } else { (31 - x).min(31 - y) });
                        return r.at(if near == 0 { 5 } else if far == 0 || near == 2 && !foot { 0 } else if y == 28 && foot { 5 } else { 3 });
                    }
                    if !up && matches!(y, 1..=2) { return iron.at(if y == 1 { 6 } else { 2 }) }
                    hx(match (x + yy * 2) % 40 { 0..=3 => 0xE6F4F8, 6 | 7 => 0xBCD8E2, _ => 0x9CC0CE })
                }
            }
        });
    }
    fn glazed(&mut self, base: Rgb) {
        let r = coat(base, 0.95);
        // (what is white all over shows less of one tile against the next)
        let vary = if base.lum() > 0.7 { 0.12 } else { 0.27 };
        self.paint(|p, x, y| {
            let row = y / 8;
            let xx = wrap(x + if row % 2 == 0 { 0 } else { 8 });
            let (lx, ly) = (xx % 16, y % 8);
            if ly == 7 || lx == 15 {
                return r.at(0).scale(0.86);
            }
            let id = p.h(xx / 16, row, 1);
            let own = if id < vary { -1 } else if id > 1.0 - vary { 1 } else { 0 };
            // a window in the glaze of each, up in its corner
            if id > 0.45 && (ly == 2 && (2..6).contains(&lx) || ly == 3 && lx == 2) {
                return r.at(6);
            }
            r.at((3 + own + if ly == 0 || lx == 0 { 1 } else if ly == 6 || lx == 14 { -1 } else { 0 }).max(1))
        });
    }
}

#[rustfmt::skip]
pub(super) static LIST: &[(&str, Paint)] = &[
    // ---- dressed and carved stone
    ("dressed_cream", |p| p.dressed(hx(0xE4D4A8))),
    ("dressed_white", |p| p.dressed(hx(0xEFE9DA))),
    ("dressed_grey", |p| p.dressed(hx(0xA9A9A6))),
    ("dressed_rose", |p| p.dressed(hx(0xDCA891))),
    ("rustic_cream", |p| p.rustic(hx(0xD6C498))),
    ("rustic_grey", |p| p.rustic(hx(0x8E8E8E))),
    ("rustic_dark", |p| p.rustic(hx(0x54565F))),
    ("dentil", |p| p.dentil(hx(0xE6D2A6))),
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
    ("blind_arch", |p| { let r = tones(hx(0x6C6F7A), 1.0); p.paint(|p, x, y| {
        let lx = (x % 16) as f32 - 7.5; let u = lx.abs();
        // two pointed arches cut into the wall, a trefoil in the head of each
        let arch = if y < 13 { u < 6.0 && (u / 6.0).powi(2) * 9.0 + 3.0 < y as f32 } else { u < 5.5 };
        let foil = [(0.0f32, 9.0f32), (-2.4, 12.0), (2.4, 12.0)].iter().any(|(a, b)| (lx - a).hypot(y as f32 - b) < 1.9);
        let lip = !arch && (if y < 13 { u < 7.3 && (u / 7.3).powi(2) * 9.0 + 1.2 < y as f32 } else { u < 7.0 });
        r.at(if lip { if lx < 0.0 { 5 } else { 2 } } else if foil { 0 } else if arch { if y > 29 { 5 } else if y > 27 { 3 } else if lx < -4.0 { 0 } else { 1 } } else { 3 + p.fleck(x, y, 1, 0.16) }) }) }),
    ("quatrefoil", |p| { let r = tones(hx(0x72757F), 1.0); p.paint(|p, x, y| {
        let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
        let d = [(6.0f32, 0.0f32), (-6.0, 0.0), (0.0, 6.0), (0.0, -6.0), (0.0, 0.0)].iter().map(|(a, b)| (dx - a).hypot(dy - b)).fold(99.0f32, f32::min);
        let (near, far) = (x.min(y), (31 - x).min(31 - y));
        if near.min(far) < 2 { r.at(match (near.min(far), near <= far) { (0, true) => 5, (0, false) => 0, (_, true) => 3, _ => 2 }) } else if d < 5.4 { r.at((d > 4.2 && dx + dy > 6.0) as i32) } else if d < 7.0 { r.at(if dx + dy < 0.0 { 5 } else { 4 }) } else if d < 8.0 && dx + dy > 0.0 { r.at(1) } else { r.at(3 + p.fleck(x, y, 1, 0.16)) } }) }),
    // ---- brick
    ("brick_diaper", |p| { p.brick(hx(0x9C4A38), hx(MORTAR), 6, 16, 0.6); p.over(|_, x, y, c| { let (row, xx) = (y / 6, wrap(x + if (y / 6) % 2 == 0 { 0 } else { 8 })); let k = (xx / 16 * 2 + row) % 5; if (k == 0 || (row + 5 - xx / 16 * 2) % 5 == 0) && y % 6 != 5 && xx % 16 != 15 { c.mix(hx(0x2A1C22), 0.62) } else { c } }) }),
    ("brick_banded", |p| { p.brick(hx(0xA24C38), hx(MORTAR), 6, 16, 0.7); let r = tones(hx(0xDCC698), 0.9); p.over(|p, x, y, c| { let (row, ly) = (y / 6, y % 6); if row % 5 < 3 || ly == 5 { return c } let l = wrap(x + row * 7) % 16; r.at(match (l, ly) { (15, _) => 0, (_, 0) | (0, _) => 5, (_, 4) | (14, _) => 2, _ => 3 + p.fleck(x, y, 7, 0.2) }) }) }),
    ("brick_long", |p| p.brick(hx(0x6E5A50), hx(0x443A36), 4, 32, 1.1)),
    ("brick_ivory", |p| p.brick(hx(0xDDD2BC), hx(0xBEB29C), 4, 16, 0.7)),
    ("glazed_green", |p| p.glazed(hx(0x2E6E56))),
    ("glazed_white", |p| p.glazed(hx(0xE4E8E4))),
    ("glazed_oxblood", |p| p.glazed(hx(0x7A2A2A))),
    ("glazed_lapis", |p| p.glazed(hx(0x23479A))),
    // ---- boards
    ("siding_white", |p| p.siding(hx(0xEFEDE5), 0.10)),
    ("siding_blue", |p| p.siding(hx(0x5A86A8), 0.16)),
    ("siding_red", |p| p.siding(hx(0x9C3A30), 0.14)),
    ("siding_green", |p| p.siding(hx(0x5E8262), 0.16)),
    ("siding_yellow", |p| p.siding(hx(0xD8B458), 0.14)),
    ("siding_teal", |p| p.siding(hx(0x3E8A8C), 0.34)),
    ("siding_black", |p| p.siding(hx(0x34363C), 0.05)),
    ("siding_peeling", |p| p.siding(hx(0xCAD3C6), 0.80)),
    ("batten_dark", |p| p.batten(hx(0x5C4230))),
    ("batten_red", |p| p.batten(hx(0x8E3428))),
    ("batten_tar", |p| p.batten(hx(0x36302E))),
    ("batten_pale", |p| p.batten(hx(0xC2A679))),
    ("shutter_green", |p| p.shutter(hx(0x2F7055))),
    ("shutter_blue", |p| p.shutter(hx(0x3E6A9C))),
    ("shutter_red", |p| p.shutter(hx(0xA02C28))),
    ("shutter_white", |p| p.shutter(hx(0xDCDAD0))),
    ("frame_brick", |p| { frame(p, 0); let s = p.c.clone(); p.herring(hx(0xB4644A), hx(0xB4A890), 4, 1.0); let q = p.c.clone(); p.each(|_, x, y| if rim(x, y, 32) < 4 { s.get(x, y) } else { q.get(x, y) }) }),
    ("frame_curved", |p| { p.plaster(hx(0xEDE3CC), 1.0); let r = tones(hx(0x5A3C26), 1.0);
        let on = |x: i32, y: i32| { let q = (x as f32 - 15.5).abs(); rim(x, y, 32) < 4 || ((q - 17.0).hypot(y as f32 - 31.0) - 20.0).abs() < 2.2 };
        p.figured(&r, 0.80, |_, x, y| on(x, y));
        // (the grain in it, wherever it is neither edge)
        let r3 = r.at(3); p.over(|p, x, y, c| if c == r3 { r.at(3 + p.stroke(x, y, 3, 0.34)) } else { c }) }),
    // ---- ceilings, papers, floors
    ("coffer_wood", |p| p.coffer(hx(0x6E4A2E), hx(0x4A3020), hx(0xC8963E))),
    ("coffer_white", |p| p.coffer(hx(0xE8E2D2), hx(0xCFC4AA), hx(0xD8A83A))),
    ("coffer_blue", |p| p.coffer(hx(0xCDB878), hx(0x2C4C86), hx(0xF0D88A))),
    ("damask_red", |p| p.damask(hx(0x7E2430), hx(0xA23C40))),
    ("damask_green", |p| p.damask(hx(0x2E5442), hx(0x4C7A5C))),
    ("damask_blue", |p| p.damask(hx(0x2E456E), hx(0x4E6C9C))),
    ("damask_gold", |p| p.damask(hx(0xC8A45A), hx(0xE6CC8A))),
    ("damask_faded", |p| { p.damask(hx(0x9E9074), hx(0x86765A)); p.over(|p, x, y, c| if p.stroke(y, x, 9, 0.10) != 0 { c.mix(hx(0xC4B48E), 0.35) } else { c }) }),
    ("paper_stripe", |p| p.paint(|p, x, y| { let l = x % 16; let c = hx(match l { 0..=6 => 0xDACCAE, 7 => 0xB89E78, 11 | 12 => 0x9C5442, 15 => 0xB89E78, _ => 0xC6AE88 }); if p.stroke(y, x, 1, 0.07) != 0 { c.scale(0.95) } else { c } })),
    ("herring_oak", |p| p.herring(hx(0xB07E48), hx(0x6A4828), 8, 0.9)),
    ("herring_dark", |p| p.herring(hx(0x5A3A26), hx(0x2C1C12), 8, 0.9)),
    ("herring_brick", |p| p.herring(hx(0xA4614A), hx(0x7E6A5C), 8, 1.0)),
    ("herring_stone", |p| p.herring(hx(0xB5B1A4), hx(0x6E6A60), 8, 0.9)),
    ("tile_star", |p| p.figure(hx(0xEDE4D0), [hx(0x2C5C9C), hx(0xD8983A), hx(0xB23A2E)], 0)),
    ("tile_azul", |p| p.figure(hx(0xF0EEE6), [hx(0x2A56A8), hx(0x6E9AD0), hx(0x1C3A7A)], 1)),
    ("tile_cement", |p| p.figure(hx(0xD8CDB6), [hx(0x4A5A5E), hx(0xB0603E), hx(0x8E7A4A)], 2)),
    ("tile_octagon", |p| p.figure(hx(0xE8E6DE), [hx(0x26282E), hx(0x26282E), hx(0x26282E)], 3)),
    ("tile_terracotta", |p| { let ids = p.pieces(|_, x, y| if x % 16 == 15 || y % 16 == 15 { -1 } else { y / 16 * 2 + x / 16 }); let r = coat(hx(0xBC6E42), 0.92); p.lay(&ids, r.at(0), &r, 2, 0.55, 0.15) }),
    ("tile_slate", |p| { let ids = p.pieces(|_, x, y| if x % 16 == 15 || y % 16 == 15 { -1 } else { y / 16 * 2 + x / 16 }); let r = coat(hx(0x555B64), 0.92); p.lay(&ids, r.at(0), &r, 2, 0.55, 0.15) }),
    ("carpet_weave", |p| { let r = coat(hx(0x6E302E), 0.95); p.paint(|p, x, y| { let v = (x / 4 + y / 4) % 2 == 0; let l = if v { x % 4 } else { y % 4 }; let k = p.h(x / 4, y / 4, 1); r.at((3 + [-2, 2, 0, 0][l as usize] - (k < 0.2) as i32).max(1)) }) }),
    ("carpet_green", |p| p.carpet(hx(0x2E5A44), hx(0x1C3A2E), hx(0xC8B06A))),
    ("carpet_grey", |p| p.carpet(hx(0x5E6066), hx(0x46484E), hx(0x8A8C92))),
    ("rug_edge", |p| p.paint(|p, x, y| { let e = rim(x, y, 32); let c = match e { 0..=3 => hx(0x221E24), 4 => hx(0xDAAA48), 5 => hx(0xA87A2E), 6 => hx(0x2C1218), 7 | 8 => hx(0x4A1E26), _ => hx(0x942A30) }; if (x + y) % 2 == 0 && p.h(x / 2, y, 1) < 0.5 { c.scale(0.90) } else { c } })),
    ("tread_plate", |p| { p.metal(hx(0x7C828B), false, 0); let r = tones(hx(0x969CA6), 1.2); p.figured(&r, 0.70, |_, x, y| { let (a, b) = (x % 8, y % 8); if (x / 8 + y / 8) % 2 == 0 { (a - b).abs() < 2 && (1..6).contains(&a) && (1..6).contains(&b) } else { (a + b - 6).abs() < 2 && (1..6).contains(&a) && (1..6).contains(&b) } }) }),
    // ---- roofs
    ("roof_barrel", |p| p.barrel_tile(hx(0xB4573A))),
    ("roof_barrel_old", |p| { p.barrel_tile(hx(0x9A5A40)); p.specks(5, hx(0x7C8248)) }),
    ("roof_teal", |p| p.barrel_tile(hx(0x2F7E76))),
    ("roof_ash", |p| p.barrel_tile(hx(0x4A4E58))),
    ("roof_zinc", |p| p.seam(hx(0x707A88), hx(0x4E5662))),
    ("roof_patina", |p| p.seam(hx(0x5FA890), hx(0x3E7E6C))),
    ("roof_scale", |p| p.scales(&[hx(0x585F6D)], |_, _, _| 0)),
    ("roof_scale_red", |p| p.scales(&[hx(0x9F4536), hx(0x893A2D)], |p, a, b| (p.h(a, b, 7) < 0.3) as usize)),
    ("roof_harlequin", |p| p.scales(&[hx(0x414551), hx(0xE0A841), hx(0x357B65), hx(0x9F362D)], |_, a, b| { let x = a * 2 + b % 2; match (((x + b) / 2) % 2, ((x - b).rem_euclid(8) / 2) % 2) { (0, 0) => 1, (0, 1) => 2, (1, 0) => 3, _ => 0 } })),
    ("roof_moss", |p| { p.straw(hx(0xA08A50), true); let r = tones(hx(0x6C8238), 1.0); let on = |p: &P, x: i32, y: i32| p.n(x, y, 8, 8) * 0.8 + p.h(wrap(x) / 2, wrap(y) / 2, 9) * 0.2 > 0.46; p.over(|p, x, y, c| if on(p, x, y) { r.at((3 + (!on(p, x, y - 1)) as i32 * 2 - (!on(p, x, y + 1)) as i32 * 2 + p.fleck(x, y, 4, 0.5)).max(1)) } else if on(p, x, y - 1) { c.scale(0.6) } else { c }) }),
    ("roof_sedum", |p| { let cs = [0x86A852, 0x9AB660, 0xB6644C, 0x688E48, 0xC4AE54].map(|c| tones(hx(c), 1.0)); let ids = p.strewn(8, 0.0, 0.10); p.paint(|p, x, y| { let id = ids.at(x, y); if id < 0 { hx(0x34401E) } else { cs[(p.h(id, 0, 1) * 5.0) as usize % 5].at(3 + ids.edge(x, y, 1)) } }) }),
    ("solar", |p| { let (g, f) = (tones(hx(0x1E3668), 0.95), tones(hx(0xB0B8C0), 1.0)); p.paint(|p, x, y| { let (near, far) = (x.min(y), (31 - x).min(31 - y)); if near.min(far) == 0 { return f.at(if near == 0 { 5 } else { 1 }) } let (a, b) = (x % 8, y % 8); if a == 0 || b == 0 { hx(0x7C92B4) } else if a == 4 { hx(0x3E5A8A) } else { g.at(if p.h(x / 8, y / 8, 1) < 0.35 { 2 } else { 3 } + (a + b == 5 || a + b == 6) as i32 * 2) } }) }),
    // ---- the city
    ("travertine", |p| { let r = tones(hx(0xDDCDAE), 0.60); p.paint(|p, x, y| { let ly = y % 16; let bed = p.h(y / 2, 0, 1); if ly == 15 { return r.at(0) } let pit = p.fleck(x, y, 4, if bed > 0.6 { 0.30 } else { 0.10 }); r.at(match ly { 0 => 5, 14 => 2, _ => 3 - (bed < 0.24) as i32 + if pit < 0 { -2 } else { pit } }) }) }),
    ("corten", |p| { let r = tones(hx(0x9C5230), 1.0); p.paint(|p, x, y| { if x == 0 || y == 0 { return r.at(0) } let l = p.h(x, 0, 5); r.at((3 + if y == 1 || x == 1 { 1 } else { 0 } + if l < 0.22 { -1 } else if l > 0.84 { 1 } else { 0 } + p.stroke(y, x, 1, 0.42)).max(1)) }) }),
    ("board_concrete", |p| { let r = tones(hx(0xADADA9), 0.62); p.paint(|p, x, y| { let (row, l) = (y / 8, y % 8); let k = p.h(row, 0, 1); if (x == 8 || x == 24) && row == 1 && l == 3 { return r.at(0) } r.at(match l { 7 => 0, 0 => 5, 6 => 2, _ => 3 + if k < 0.3 { -1 } else { 0 } + p.stroke(x, y, 4, 0.30) }) }) }),
    ("concrete_rib", |p| { let r = tones(hx(0xC2C2BE), 0.95); p.paint(|p, x, y| r.at([5, 4, 2, 0][(x % 4) as usize] - (x % 4 == 1 && p.stroke(y, x, 1, 0.16) != 0) as i32)) }),
    ("fin_steel", |p| { let r = ramp(hx(0x9AA4AE), 0.055, 0.1); p.paint(|_, x, _| match x % 8 { 0 => r.at(6), 1 => r.at(4), 2 => r.at(1), _ => hx(0x1E262E) }) }),
    ("fin_wood", |p| { let r = tones(hx(0xA8703E), 1.05); p.paint(|p, x, y| match x % 8 { 0..=3 => r.at(5 - x % 8 + if x % 8 == 0 { 0 } else { p.stroke(y, x, 2, 0.34) }), 4 => r.at(0), _ => hx(0x1E1510) }) }),
    ("green_wall", |p| { let cs = [0x588C3C, 0x689E48, 0x487A42, 0x92AE52, 0x7A5276, 0x427050].map(|c| tones(hx(c), 1.15)); let ids = p.strewn(6, 0.2, 0.11); p.paint(|p, x, y| { let id = ids.at(x, y); if id < 0 { hx(0x16220F) } else { cs[(p.h(id, 0, 1) * 6.0) as usize % 6].at((3 + ids.edge(x, y, 2) + p.fleck(x, y, 3, 0.45)).max(1)) } }) }),
    ("glass_blue", |p| p.glass(hx(0x5E7488), 1, 1, hx(0x3A78B4), 190, 1)),
    ("glass_bronze", |p| p.glass(hx(0x4A3A2C), 1, 1, hx(0x8A6238), 205, 1)),
    ("glass_green", |p| p.glass(hx(0x4E6A5E), 1, 2, hx(0x4E9A84), 185, 1)),
    ("glass_shop", |p| p.each(|_, x, y| { let e = rim(x, y, 32); if e == 0 && (y == 0 || y == 31) { hx(0x3A3C42).a(255) } else { let s = (x + y * 2) % 64; hx(0xD6E8F0).a(if (20..24).contains(&s) || s == 27 { 84 } else { 26 }) } })),
    ("glass_curtained", |p| p.curtained(hx(0xE6E0D2), hx(0xE8DCC8), 2, 2)),
    ("glass_drape", |p| p.curtained(hx(0x4A3424), hx(0x8E3438), 2, 2)),
    ("glass_frost", |p| p.each(|p, x, y| if rim(x, y, 32) == 0 { hx(if x.min(y) == 0 { 0xDCE8EC } else { 0xA8B8C0 }).a(255) } else { hx(match p.fleck(x, y, 1, 0.30) { 1 => 0xEAF4F8, -1 => 0xC6D6DE, _ => 0xD6E4EA }).a(214) })),
    ("glass_amber", |p| p.each(|p, x, y| if (x + y) % 8 == 0 || (x - y).rem_euclid(8) == 0 || rim(x, y, 32) < 2 { hx(0x3A2C22).a(255) } else { hx(0xF0B45A).mix(hx(0xD88A34), p.h((x + y) / 8, (x - y + 64) / 8, 1)).a(168) })),
    ("glass_lancet", |p| { let cs = [0x2A4EA0, 0xA0283A, 0xD0A030, 0x2E7E5A]; let s = tones(hx(0x5E616C), 1.0); p.each(|p, x, y| {
        let u = (x as f32 - 15.5).abs(); let yy = y as f32;
        let arch = if yy < 16.0 { (u / 13.0).powi(2) * 13.0 + 2.0 < yy } else { u < 13.0 };
        let lip = !arch && if yy < 16.0 { (u / 14.4).powi(2) * 13.0 + 0.8 < yy } else { u < 14.4 };
        let mull = u < 1.0 || (yy > 16.0 && (yy - 24.0).abs() < 0.9) || ((x as f32 - 15.5).hypot(yy - 10.0) - 4.6).abs() < 0.9;
        if lip { s.at(if x < 16 { 1 } else { 5 }).a(255) } else if !arch { s.at(3 + p.fleck(x, y, 1, 0.2)).a(255) } else if mull { hx(0x2A2C34).a(255) } else if (x + y) % 6 == 0 || (x - y).rem_euclid(6) == 0 { hx(0x1C1C22).a(255) } else { hx(cs[(p.h((x + y) / 6, (x - y + 60) / 6, 2) * 4.0) as usize % 4]).a(190) } }) }),
    ("glass_rose", |p| { let cs = [0x2A4EA0, 0xB02A3A, 0xE0A82C, 0x7A3AA0, 0x2E8A5A].map(|c| tones(hx(c), 0.9)); p.each(|p, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = dx.hypot(dy); let a = dy.atan2(dx); let k = (a * 8.0 / std::f32::consts::TAU + 8.5).floor() as i32 % 8; let spoke = ((a * 4.0).sin() * d).abs() < 1.1 && d > 4.0; let ring = (d - 4.5).abs() < 0.8 || (d - 10.5).abs() < 0.8; if spoke || ring || rim(x, y, 32) == 0 { hx(0x1E2028).a(255) } else { let z = if d < 4.5 { 2 } else if d < 10.5 { k % 5 } else { (k + 2) % 5 }; cs[z as usize].at(if d < 2.6 { 5 } else { 4 - (p.h(k, (d > 10.5) as i32, 1) < 0.4) as i32 + p.fleck(x, y, 2, 0.12) }).a(210) } }) }),
    ("roller", |p| { let r = tones(hx(0x9AA0A6), 1.05); p.paint(|p, x, y| r.at([5, 4, 3, 0][(y % 4) as usize] - (y % 4 == 1 && p.stroke(x, y, 1, 0.14) != 0) as i32)) }),
    ("roller_tagged", |p| { let r = tones(hx(0x8A9096), 1.05); p.paint(|p, x, y| { let base = r.at([5, 4, 3, 0][(y % 4) as usize]); let a = x as f32 * 0.42; let v = y as f32 - 15.0 - (a.sin() * 5.0 + (a * 2.3).sin() * 3.0); if v.abs() < 2.6 { let c = hx([0xE83A8A, 0xC25AB0, 0x7A86D8, 0x3AC8E8][(x / 8) as usize]); if v < -1.4 { c.shift(0.08, 1.0, 0.0) } else if y % 4 == 3 { c.scale(0.78) } else { c } } else if v.abs() < 3.8 { hx(0x16161A) } else if p.h(x / 2, y / 2, 3) > 0.975 { hx(0xF0E050) } else { base } }) }),
    ("greeble_dark", |p| p.greeble(hx(0x3E444E), Some(hx(0xFFB04A)))),
    ("greeble_light", |p| p.greeble(hx(0xA8AEB6), Some(hx(0x5AE0FF)))),
    ("greeble_rust", |p| { p.greeble(hx(0x6A5E56), None); p.rusted(0.46) }),
    ("ac_unit", |p| { let r = ramp(hx(0xC0C4C4), 0.05, 0.2); p.paint(|_, x, y| { let e = rim(x, y, 32); let (dx, dy) = (x as f32 - 13.0, y as f32 - 15.5); let d = dx.hypot(dy); if e == 0 { r.at(1) } else if d < 11.0 { if d < 2.4 { r.at(4) } else if (d as i32) % 3 == 0 { r.at(3) } else if ((dy.atan2(dx) + d * 0.12) * 2.0).sin() > 0.35 { hx(0x3A3E44) } else { hx(0x1C1E22) } } else if d < 12.0 { r.at(6) } else if x > 26 && y % 3 == 0 { r.at(0) } else { r.at(4) } }) }),
    ("cables", |p| { let cs = [0x26262C, 0x34343C, 0x7A2424, 0x26406A, 0x4E4E26, 0x2C2C34].map(|c| tones(hx(c), 1.25)); let i = tones(hx(0x8E949C), 1.1); p.paint(|p, x, y| { let w = ((y as f32 * 0.196).sin() * 1.6) as i32; let xx = wrap(x + w); let (k, l) = (xx / 5, xx % 5); match y % 16 { 3 => i.at(5), 4 => i.at(2), 5 => return cs[(p.h(k, 0, 1) * 6.0) as usize % 6].at(0), _ => cs[(p.h(k, 0, 1) * 6.0) as usize % 6].at([1, 4, 5, 2, 0][l as usize]) } }) }),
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
    ("namako", |p| { let (w, t) = (tones(hx(0xE6DFCE), 0.8), tones(hx(0x3C404A), 1.0)); p.paint(|p, x, y| { let (a, b) = ((x + y).rem_euclid(16), (x - y).rem_euclid(16)); let e = a.min(15 - a).min(b.min(15 - b)); if e == 0 { w.at(5) } else if e == 1 { w.at(if a.min(15 - a) == 1 && a > 8 || b.min(15 - b) == 1 && b < 8 { 3 } else { 2 }) } else if e == 2 { t.at(if a < 8 { 0 } else { 4 }) } else { t.at(3 + p.fleck(x, y, 1, 0.2)) } }) }),
    ("kumiko", |p| { let r = tones(hx(0x6A4629), 1.0); p.each(|p, x, y| { let (a, b) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let l = |v: f32| v.abs() < 0.8; let on = x % 16 == 0 || y % 16 == 0 || l(a - b) || l(a + b) || l(a - b * 0.45) || l(b - a * 0.45) || l(a + b * 0.45) || l(b + a * 0.45); if on { r.at(if x % 16 == 0 || y % 16 == 0 { 2 } else { 3 }).a(255) } else { hx(if p.fleck(x, y, 1, 0.2) < 0 { 0xEAD9B6 } else { 0xF6EBD0 }).a(GLOW) } }) }),
    ("screen_crane", |p| p.paint(|p, x, y| { let k = p.h(x / 8, y / 8, 1); let g = if x % 8 == 7 || y % 8 == 7 { hx(0xB88E3C) } else { hx(if k < 0.3 { 0xC89E46 } else if k > 0.75 { 0xE4BE62 } else { 0xD8AE50 }) }; let e = rim(x, y, 32); if e < 2 { return hx(if e == 0 { 0x1E1816 } else { 0x6E2E22 }) } let (u, v) = (x as f32, y as f32); let body = ((u - 14.0) / 5.5).powi(2) + ((v - 17.0) / 3.2).powi(2) < 1.0; let neck = (u - (18.0 + (17.0 - v) * 0.35)).abs() < 1.1 && (7.0..17.0).contains(&v); let head = (u - 22.0).hypot(v - 7.0) < 1.7; let leg = ((u - 13.0).abs() < 0.7 || (u - 15.6).abs() < 0.7) && v > 19.0 && v < 28.0; let tail = u < 10.5 && u > 6.0 && (v - 17.5).abs() < 2.0; if head { hx(0xC0302A) } else if tail || leg { hx(0x22201E) } else if body || neck { hx(if body && v > 18.4 { 0xCCC4B0 } else { 0xF4EEE0 }) } else if v > 26.0 + (u * 0.7).sin() * 1.5 { hx(if v < 28.0 { 0x64905E } else { 0x427050 }) } else if p.n(x, y, 4, 6) > 0.70 && v < 12.0 { hx(0xEFD890) } else { g } })),
    ("bamboo_wall", |p| { let r = tones(hx(0xB8A04E), 1.1); p.paint(|p, x, y| { let (k, l) = (x / 4, x % 4); let node = (y + (p.h(k, 0, 1) * 16.0) as i32) % 16; let own = -((p.h(k, wrap(y + (p.h(k, 0, 1) * 16.0) as i32) / 16, 2) > 0.7) as i32); r.at(if node == 0 { 0 } else if l == 3 { 0 } else { [3, 5, 2][l as usize] + own + (node == 1) as i32 - (node == 15) as i32 }) }) }),
    ("lacquer_black", |p| { let r = tones(hx(0x211C1F), 1.0); p.paint(|p, x, y| match rim(x, y, 32) { 0 => r.at(0), 1 => hx(if x.min(y) == 1 { 0xDCB04E } else { 0xA87A2C }), 2 if x.min(y) == 2 => r.at(0), _ => if p.h(x, y, 5) > 0.992 { hx(0xE0B860) } else if (x + y == 19 || x + y == 20) && (4..16).contains(&x) { r.at(5) } else { r.at(3 + p.fleck(x, y, 2, 0.10).max(0)) } }) }),
    // ---- under the mountain
    ("riveted", |p| { let r = tones(hx(0x4E5056), 1.05); p.paint(|p, x, y| { let ly = y % 16; if x == 31 || ly == 15 { return r.at(0) } let (a, b) = (x % 8, if ly < 8 { ly - 2 } else { ly - 11 }); match (a, b) { (3, 0) => r.at(6), (3 | 4, 0 | 1) => r.at(4), (3..=5, 2) | (5, 0 | 1) => r.at(1), _ => r.at((3 + if x == 0 || ly == 0 { 2 } else if x == 30 || ly == 14 { -2 } else { p.stroke(x, y, 1, 0.20) }).max(1)) } }); p.rusted(0.20) }),
    ("gauges", |p| { p.metal(hx(0x5A4E3C), true, 32); p.over(|p, x, y, c| { for (cx, cy, r, k) in [(9.5f32, 10.5f32, 6.5f32, 1i64), (23.5, 9.5, 4.5, 2), (22.5, 22.5, 6.0, 3), (8.5, 23.5, 4.0, 4)] { let (dx, dy) = (x as f32 - cx, y as f32 - cy); let d = dx.hypot(dy); if d < r { let a = 2.2 + 3.6 * p.h(k as i32, 0, 5); return if d > r - 1.4 { hx(0xC8A04A) } else if (dx * a.sin() - dy * a.cos()).abs() < 0.7 && dx * a.cos() + dy * a.sin() > -0.5 { hx(0xA82A1E) } else if d > r - 2.6 && ((dy.atan2(dx) * 5.0).sin() > 0.6) { hx(0x2A2620) } else { hx(0xECE4CC) } } } c }) }),
    ("pipes_brass", |p| { let r = tones(hx(0xB8873E), 1.15); p.paint(|p, x, y| { let (l, k) = (x % 11, y % 16); if l > 8 { return hx(0x1E140E) } let t = [2, 4, 6, 5, 3, 3, 2, 1, 0][l as usize]; if k == 0 { r.at(t + 1) } else if k == 3 { r.at(0) } else if k < 3 { r.at((t - 1).max(0)) } else { r.at((t + if l > 3 && l < 7 { p.stroke(y, x, 1, 0.12) } else { 0 }).max(0)) } }) }),
    ("mine_timber", |p| { p.bark(hx(0x6A5038), hx(0x34261C), 0.6); p.over(|_, x, y, c| if y < 3 || y > 28 { hx(0x4E5258).scale(if y % 28 == 0 { 1.2 } else { 0.8 }) } else if (y == 5 || y == 26) && x % 10 == 4 { hx(0x9AA0A6) } else { c }) }),
    // ---- by the sea
    ("tarred", |p| { p.planks(hx(0x3C3530), 4, 1.3); p.over(|p, x, y, c| if y % 8 != 7 && p.stroke(y, x, 6, 0.09) < 0 { c.mix(hx(0x0E0B0A), 0.6) } else { c }) }),
    ("hull_red", |p| { p.siding(hx(0x8E2E26), 0.20); p.barnacle(6, 23, 28) }),
    ("hull_green", |p| p.siding(hx(0x2E5E50), 0.24)),
    ("driftwood", |p| p.planks(hx(0x9D9582), 3, 1.3)),
    ("barnacles", |p| { p.cobble(hx(0x6A726E), hx(0x3E4644), 4); p.specks(4, hx(0x4E7040)); p.barnacle(15, 0, 32) }),
    ("rope_bale", |p| { let r = tones(hx(0xC4A871), 1.1); p.paint(|p, x, y| { let (row, ly) = (y / 8, y % 8); let s = (x + ly * 2 + row * 3) % 8; r.at(match ly { 7 => 0, 0 => 2 + (s > 2 && s < 6) as i32, 6 => [0, 1, 2, 2, 2, 2, 1, 1][s as usize], _ => [0, 2, 4, 5, 4, 3, 3, 2][s as usize] - (p.h(x / 2, y, 1) > 0.88) as i32 }) }) }),
    ("sailcloth", |p| { let r = tones(hx(0xD6CBAD), 0.55); p.paint(|p, x, y| { let l = x % 16; if l == 0 { return r.at(1) } if l == 1 { return r.at(5) } if l == 3 && y % 3 == 0 { return r.at(1) } r.at(3 + p.fleck(x, y, 1, 0.12)) }) }),
    // ---- the dry country
    ("adobe", |p| { let r = tones(hx(0xC8945C), 0.66); p.paint(|p, x, y| { let k = p.h(x / 3, y, 6); if k > 0.978 { r.at(6) } else if k < 0.016 { r.at(0) } else { r.at(3 + p.patch(x, y, 5, 1, 0.24) + p.fleck(x, y, 2, 0.18)) } }); p.run(61, Way { n: 2, long: 13, wide: 0.3, bend: 0.5, fork: 0.12, lean: None }, |_, _, _, c, d| if d > 0.3 { r.at(1) } else { c }) }),
    ("adobe_white", |p| { let r = tones(hx(0xEDE0C4), 0.50); p.paint(|p, x, y| r.at(3 + p.fleck(x, y, 2, 0.22))); p.run(61, Way { n: 2, long: 10, wide: 0.3, bend: 0.5, fork: 0.1, lean: None }, |_, _, _, c, d| if d > 0.3 { r.at(1) } else { c }) }),
    ("glaze_beast", |p| { p.glazed(hx(0x1E4496)); let r = ramp(hx(0xDFA83E), 0.06, 0.4); p.over(|_, x, y, c| { let (u, v) = (x as f32, y as f32); let body = ((u - 17.0) / 8.5).powi(2) + ((v - 15.5) / 3.6).powi(2) < 1.0; let head = ((u - 6.5) / 3.4).powi(2) + ((v - 11.0) / 3.2).powi(2) < 1.0; let mane = (u - 9.5).hypot(v - 12.5) < 4.3; let legs = v > 17.0 && v < 26.0 && ((u - 11.0 - (v - 17.0) * 0.12).abs() < 1.3 || (u - 14.5).abs() < 1.2 || (u - 21.0 - (v - 17.0) * 0.10).abs() < 1.3 || (u - 24.5).abs() < 1.2); let tail = (u - 26.0 - (13.0 - v).max(0.0) * 0.25).abs() < 1.0 && (7.0..16.0).contains(&v); if (u - 5.5).abs() < 0.8 && (v - 10.5).abs() < 0.8 { hx(0x1A1A2A) } else if mane && !head { hx(0xB4622E).scale(if (x + y) % 3 == 0 { 0.8 } else { 1.1 }) } else if body || head || legs || tail { r.at((5.2 - (v - 13.0) * 0.28) as i32) } else { c } }) }),
    ("glaze_rosette", |p| { p.glazed(hx(0x2A5CB0)); p.over(|_, x, y, c| { let (dx, dy) = ((x % 16) as f32 - 7.5, (y % 16) as f32 - 7.5); let d = dx.hypot(dy); if d < 1.6 { hx(0xE8B03A) } else if d < 6.4 && (dy.atan2(dx) * 4.0).cos().abs() > 0.32 { hx(0xF2EAD6) } else { c } }) }),
    ("hiero", |p| { p.dressed(hx(0xDCC48E)); let cs = [0x2A5CA0, 0xB03A28, 0x2E7E62, 0x2A2420]; p.over(|p, x, y, c| { if y < 2 || y > 29 { return hx(0x2A5CA0) } if y == 2 || y == 29 { return hx(0xD8983A) } let (gx, gy) = (x / 11, (y - 4) / 12); let (lx, ly) = ((x % 11) as f32 - 5.0, ((y - 4) % 12) as f32 - 5.5); let k = (p.h(gx, gy, 3) * 6.0) as i32; let on = match k { 0 => (lx.hypot(ly) - 3.2).abs() < 0.8 || lx.hypot(ly) < 1.0, 1 => (lx.abs() < 0.8 && ly > -3.0) || (ly + 3.0).hypot(lx) < 1.8 || (ly.abs() < 0.8 && lx.abs() < 3.0), 2 => (ly - (lx * 1.2).sin() * 1.4).abs() < 0.9 && lx.abs() < 4.4, 3 => ((lx / 4.2).powi(2) + (ly / 2.2).powi(2) - 0.8).abs() < 0.35 || lx.hypot(ly) < 1.2, 4 => ly > -3.5 && ly < 4.0 && (lx.abs() - (ly + 3.5) * 0.45).abs() < 0.9, _ => (lx + 1.0).abs() < 0.9 && ly.abs() < 4.0 || (ly + 2.5 - lx * 0.3).abs() < 1.2 && lx > 0.0 && lx < 4.0 }; if on { hx(cs[(p.h(gx, gy, 4) * 4.0) as usize % 4]) } else { c } }) }),
    ("bone_inlay", |p| { let w = tones(hx(0x4C3022), 1.0); p.paint(|p, x, y| w.at(3 + p.stroke(x, y, 1, 0.26))); let r = tones(hx(0xE4D6B8), 0.7); p.figured(&r, 0.55, |_, x, y| { let (u, v) = (((x % 16) as f32 - 7.5).abs(), ((y % 16) as f32 - 7.5).abs()); (u + v - 7.0).abs() < 1.0 || (u.max(v) < 3.4 && u.min(v) < 1.0) || (u > 6.0 && v > 6.0) }) }),
    ("reed_mat", |p| { let r = ramp(hx(0xC0A868), 0.055, 0.4); p.paint(|p, x, y| { let v = (x / 8 + y / 8) % 2 == 0; let l = if v { y % 2 } else { x % 2 }; let e = if v { x % 8 } else { y % 8 }; r.at(if e == 0 { 1 } else { 3 + l * 2 - (p.h(x / 8, y / 2, 1) > 0.7) as i32 }) }) }),
    // ---- doors, upper and lower halves
    ("door_oak_up", |p| p.door(hx(0xB0844F), 1, true)),
    ("door_dark_up", |p| p.door(hx(0x4E3424), 2, true)),
    ("door_red_up", |p| p.door(hx(0x972F2A), 1, true)),
    ("door_green_up", |p| p.door(hx(0x427057), 1, true)),
    ("door_blue_up", |p| p.door(hx(0x44679C), 1, true)),
    ("door_blue", |p| p.door(hx(0x44679C), 1, false)),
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
    ("door_white_up", |p| p.door(hx(0xEBE7DC), 1, true)),
    ("door_white", |p| p.door(hx(0xEBE7DC), 1, false)),
    // ---- gold and the like
    ("gilt", |p| { let r = tones(hx(0xE6B23E), 1.10); p.paint(|p, x, y| { let (near, far) = (x.min(y), (31 - x).min(31 - y)); match (near.min(far), near <= far) { (0, true) => r.at(5), (0, false) => r.at(1), (1, _) => r.at(4), (2, true) => r.at(0), (2, false) => r.at(5), _ => r.at(2 + p.fleck(x, y, 1, 0.30).max(0)) } }); p.figured(&tones(hx(0xF6CC5C), 1.1), 0.72, |_, x, y| { let (dx, dy) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs()); (dx + dy - 9.0).abs() < 1.2 || ((dx - 4.0).hypot(dy - 4.0) - 3.0).abs() < 0.9 }) }),
];
