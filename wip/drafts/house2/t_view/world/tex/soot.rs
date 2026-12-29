//! What the years have made of the walls of a works. Tiles that have gone the colour of teeth, with black joints; soot that climbs from the floor and hangs down from the ceiling; rust that runs out of
//! every rivet; grease with a path worn through it; scratches at the height of hands; and what has grown behind the plaster and shows through it by now.
//!
//! Every wall of these comes in a handful of squares that belong together and lie over one another as a wall does: the lowest (`_foot`), the one at the height of a hand (`_hands`), one that something has
//! run down (`_run`), one that has fallen off (`_gone`), the one under the ceiling (`_top`), and the wall itself. Who knows which goes where is `civ/own/mill/decay.rs`.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const SOOT: u32 = 0x15110D;

/// How far soot has got here, 0 .. 1: up from the foot of the square, `high` of it, in tongues.
fn climbs(p: &P, x: i32, y: i32, high: f32, k: u64) -> f32 {
    let up = (31 - y) as f32 / 32.0;
    let tongue = (p.n(x, 3, 5, k) - 0.5) * 0.42 + (p.n(x, 9, 11, k + 1) - 0.5) * 0.20 + (p.h(x, y / 3, k as i64 + 2) - 0.5) * 0.10;
    ((high + tongue - up) / 0.42).clamp(0.0, 1.0)
}
/// The same from above.
fn hangs(p: &P, x: i32, y: i32, deep: f32, k: u64) -> f32 {
    climbs(p, x, 31 - y, deep, k)
}
/// A colour with so much soot on it: in three steps, for soot has edges too.
fn soot(c: Rgb, v: f32) -> Rgb {
    let s = hx(SOOT);
    if v > 0.86 { s } else if v > 0.62 { c.mix(s, 0.82) } else if v > 0.38 { c.mix(s, 0.62) } else if v > 0.14 { c.mix(s, 0.34) } else { c }
}

impl P {
    /// Something thin that has run down from the edge above: in how many places, how long, and what it leaves on the thing under it.
    fn weeps(&mut self, k: i64, n: i32, long: (f32, f32), stain: Rgb, deep: f32) {
        let r = tones(stain, 1.1);
        let run: Vec<(i32, f32, i32)> = (0..n).map(|i| (((i as f32 + self.h(i, 1, k) * 0.8) * 32.0 / n as f32) as i32, long.0 + (long.1 - long.0) * self.h(i, 2, k), 1 + (self.h(i, 3, k) < 0.4) as i32)).collect();
        self.over(|p, x, y, c| {
            let mut c = c;
            for (i, (at, long, wide)) in run.iter().enumerate() {
                let sway = (p.h(i as i32, y / 7, k + 4) * 2.2) as i32 - (p.h(i as i32, y / 11, k + 5) * 1.4) as i32;
                let d = wrap(x - at - sway + 16) - 16;
                let t = y as f32 / (long * 32.0);
                if t > 1.0 { continue; }
                let w = if t > 0.7 { 1 } else { *wide };
                if d >= 0 && d < w { c = c.mix(r.at(if d == 0 && wide > &1 { 2 } else { 3 + (p.h(x, y / 4, k + 6) > 0.8) as i32 }), deep * (1.0 - t * 0.35)); }
                // (it is damp beside it)
                else if (d == -1 || d == w) && t < 0.75 && p.h(d, y / 2, k + 7) < 0.7 { c = c.mix(r.at(1), deep * 0.42); }
            }
            c
        });
    }
    /// A wall of glazed tiles, `w` by `h`, every other course set off by half of one if it is laid in bond; the joints as black as they get. Crazed, chipped, no two of one colour.
    fn old_tiles(&mut self, base: Rgb, (w, h): (i32, i32), bond: bool, worn: f32) {
        let (r, brown) = (tones(base, 0.95), tones(base.mix(hx(0x5E4020), 0.55), 0.95));
        let ids = self.pieces(|_, x, y| { let row = y / h; let xx = wrap(x + if bond && row % 2 == 1 { w / 2 } else { 0 }); if xx % w == w - 1 || y % h == h - 1 { -1 } else { row * 8 + xx / w } });
        let craze = self.veins(14, Way { n: 4 + (worn * 6.0) as usize, long: 13, wide: 0.24, bend: 0.75, fork: 0.22, lean: None });
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 { return hx(if p.h(x / 2, y / 2, 9) < 0.3 { 0x0B0907 } else { 0x181410 }); }
            let own = p.h(id, 0, 1);
            let r = if p.h(id, 1, 1) < 0.24 + 0.34 * worn { &brown } else { &r };
            let mut t = 3 + (own > 0.80) as i32 - (own < 0.32) as i32 - (own < 0.10 * worn) as i32;
            let e = ids.edge(x, y, 1);
            t += if e > 0 { 1 + (p.h(x, y, 5) < 0.45) as i32 } else { e };
            // a window that is not there any more, in the glaze
            let (lx, ly) = (wrap(x + if bond && y / h % 2 == 1 { w / 2 } else { 0 }) % w, y % h);
            if lx == 1 && ly == 1 && own > 0.35 { return r.at(6); }
            if ids.at(x, y) == ids.at(x + 1, y) && craze[(y * N + x) as usize] > 0.22 && p.h(id, 2, 1) < 0.35 + 0.5 * worn { t -= 2; }
            // chipped at a corner: the clay under it
            let corner = (lx < 2 && ly < 2 || lx > w - 4 && ly > h - 4) && p.h(id, 3, 1) < 0.16 + 0.22 * worn && lx + ly != 3;
            if corner && ids.edge(x, y, 2) != 0 { return hx(if lx < 2 { 0x4A3222 } else { 0x2E1E14 }); }
            r.at(t.clamp(1, 5))
        });
    }
    /// Which tiles have come off, and what is behind them: the ridges of the mortar, and where that has gone as well the laths, the nails in them, and a pipe that nobody has painted.
    fn fallen_off(&mut self, (w, h): (i32, i32), bond: bool, share: f32, bed: Rgb) {
        let (b, l, i) = (tones(bed, 1.0), tones(hx(0x5A452E), 1.1), tones(hx(0x3A332C), 1.35));
        let mid = (15.0 + (self.h(1, 1, 60) - 0.5) * 8.0, 15.0 + (self.h(1, 2, 60) - 0.5) * 8.0);
        let gone = self.pieces(|p, x, y| {
            let row = y / h;
            let xx = wrap(x + if bond && row % 2 == 1 { w / 2 } else { 0 });
            let (cx, cy) = (wrap(xx / w * w + w / 2 - if bond && row % 2 == 1 { w / 2 } else { 0 }) as f32, (row * h + h / 2) as f32);
            let d = ((cx - mid.0) / 1.15).hypot(cy - mid.1) / 16.0;
            if d + (p.h(xx / w, row, 61) - 0.5) * 0.5 < share { 1 } else { 0 }
        });
        let bare = |p: &P, x: i32, y: i32| gone.at(x, y) == 1 && ((x as f32 - mid.0).abs() / 1.3).max((y as f32 - mid.1).abs()) < 7.5 + (p.n(x, y, 5, 62) - 0.5) * 9.0;
        let pipe = (mid.0 as i32 + 4).clamp(6, 25);
        self.over(|p, x, y, c| {
            if gone.at(x, y) == 0 { return c; }
            // (the tile that is still there throws its shadow into it)
            if gone.at(x, y - 1) == 0 && y > 0 || gone.at(x - 1, y) == 0 && x > 0 { return hx(0x090706); }
            if gone.at(x, y - 2) == 0 && y > 1 { return b.at(0); }
            if bare(p, x, y) {
                if !bare(p, x, y - 1) || !bare(p, x - 1, y) { return hx(0x060504); }
                if (0..4).contains(&(x - pipe)) { return if y % 13 < 2 { i.at([4, 5, 3, 1][(x - pipe) as usize]) } else { i.at([3, 4, 2, 0][(x - pipe) as usize] - (p.h(x, y / 3, 66) < 0.25) as i32) }; }
                if x == pipe + 4 { return hx(0x060504); }
                return match y % 6 { 5 | 4 => hx(0x080605), v => if (x + y / 6 * 5) % 11 == 3 && v == 1 { i.at(5) } else { l.at([4, 3, 2, 1][v as usize] + p.fleck(x, y, 67, 0.25).min(0)) } };
            }
            // the mortar as the trowel left it
            let ridge = (y + (x + (p.h(x / 9, 0, 64) * 3.0) as i32) / 7) % 4;
            b.at([3, 3, 1, 2][ridge as usize] + p.fleck(x, y, 65, 0.22))
        });
    }
    /// Somebody has held on to it. Four or five lines beside one another, no wider than a nail, through whatever it is painted with.
    fn clawed(&mut self, k: i64, under: Rgb, blood: f32) {
        for g in 0..4 {
            if self.h(g, 0, k) < 0.42 { continue; }
            let (x0, y0) = (2.0 + self.h(g, 1, k) * 24.0, g as f32 * 7.5 + self.h(g, 2, k) * 5.0 - 2.0);
            let long = 7.0 + self.h(g, 3, k) * 13.0;
            // (mostly downward: whoever is held by the feet)
            let slant = (self.h(g, 4, k) - 0.5) * 1.3;
            let step = if self.h(g, 6, k) < 0.5 { 2 } else { 3 };
            for i in 0..4 + (self.h(g, 5, k) < 0.2) as i32 {
                let (from, l) = (self.h(g, i + 20, k) * 3.5, long * (0.60 + 0.40 * self.h(g, i + 10, k)));
                for q in 0..(l as i32) {
                    let t = q as f32 / l;
                    let (x, y) = ((x0 + (i * step) as f32 + slant * q as f32 * (0.55 + 0.45 * t)).floor() as i32, (y0 + from + q as f32).floor() as i32);
                    if !(0..32).contains(&y) || self.h(g * 8 + i, q, k + 7) < 0.10 + 0.25 * t { continue; }
                    let (x, c) = (wrap(x), self.c.rgb(wrap(x), y));
                    let wet = self.h(g, i + 30, k) < blood;
                    self.c.set(x, y, if wet && t > 0.3 { c.mix(hx(0x3A120C), 0.80) } else { c.mix(under, 0.58 - 0.30 * t) });
                    let d = self.c.rgb(wrap(x + 1), y);
                    if step == 3 { self.c.set(wrap(x + 1), y, d.scale(0.66)); }
                }
            }
        }
    }
    /// The palm of it, drawn along: four fingers and what they had on them, growing thin. `down`: or whoever it was has slid down the wall.
    fn dragged(&mut self, k: i64, stain: Rgb, down: bool) {
        let r = tones(stain, 0.9);
        let at = 9 + (self.h(0, 1, k) * 9.0) as i32;
        let ends: Vec<i32> = (0..4).map(|i| 13 + (self.h(i, 2, k) * 17.0) as i32).collect();
        self.over(|p, x, y, c| {
            let (a, b) = if down { (y, x) } else { (x, y) };
            let f = b - at - (a as f32 * if down { 0.10 } else { 0.22 }) as i32;
            if !(0..8).contains(&f) || a < 2 { return c; }
            // the hand itself, once, and then only the fingers
            let palm = a < 8 && p.h(a, f, k + 5) > 0.22;
            if f % 2 == 1 && !palm { return c; }
            let i = (f / 2) as usize;
            if a > ends[i] { return c; }
            let thin = a as f32 / ends[i] as f32;
            if p.h(a / 2, f, k + 3) < thin * 0.75 - 0.15 { return c; }
            c.mix(r.at(3 - (p.h(a, f, k + 4) < 0.3) as i32), 0.88 - thin * 0.50)
        });
    }
    /// Plaster that was painted once, brown to the height of a shoulder: dead flat, with the damp in it, and cracks.
    fn umber(&mut self, base: Rgb) {
        let r = tones(base, 0.62);
        self.paint(|p, x, y| {
            let damp = p.n(x, y, 4, 11) * 0.62 + p.n(x, y, 9, 12) * 0.38;
            r.at((3 - (damp < 0.40) as i32 - (damp < 0.30) as i32 + (damp > 0.68) as i32 + p.streak(x, y, 13, 0.12, 0.07)).clamp(1, 5))
        });
        self.run(15, Way { n: 2, long: 24, wide: 0.30, bend: 0.55, fork: 0.12, lean: Some((1.4, 0.15)) }, |_, _, _, c, d| if d > 0.3 { c.scale(0.42) } else { c });
    }
    /// Something under a skin of whatever the wall is covered with: `high` says how far it stands out at a texel, 0 .. 1; the light comes from the left above. Where it is thinnest it shines.
    fn under(&mut self, base: Rgb, shine: Rgb, high: impl Fn(&P, i32, i32) -> f32) {
        let (r, s) = (tones(base, 1.25), tones(shine, 1.0));
        let v: Vec<f32> = (0..N * N).map(|i| high(self, i % N, i / N)).collect();
        let at = |x: i32, y: i32| v[(wrap(y) * N + wrap(x)) as usize];
        self.paint(|p, x, y| {
            let h = at(x, y);
            let slope = (h - at(x - 1, y - 1)) * 1.0 + (h - at(x - 2, y - 2)) * 0.6 + (h - at(x, y - 1)) * 0.5;
            let hollow = ((at(x + 2, y) + at(x - 2, y) + at(x, y + 2) + at(x, y - 2)) * 0.25 - h).max(0.0);
            let t = 2.6 + slope * 4.4 - hollow * 4.0 + (h - 0.35) * 0.9;
            let t = (t + (p.h(x, y, 71) - 0.5) * 0.35).round() as i32;
            if h > 0.86 && slope > -0.02 && slope < 0.30 { return s.at((t + 1).clamp(2, 5)); }
            r.at(t.clamp(0, 5))
        });
    }
    /// Plates of iron, riveted; and under every rivet what has run out of it. `r`: how large the plates are.
    fn weeping(&mut self, base: Rgb, (pw, ph): (i32, i32), rust: f32) {
        let (r, u) = (tones(base, 1.05), tones(hx(0x66361A), 1.0));
        let long = |p: &P, a: i32, b: i32| 2 + (p.h(a, b, 81) * p.h(a, b, 82) * 15.0 * (0.4 + rust)) as i32;
        let rivet = |x: i32, y: i32| { let (lx, ly) = (x % pw, y % ph); ((lx - 3).rem_euclid(8) < 2 && (ly == 2 || ly == 3 || ph - ly == 5 || ph - ly == 4)).then_some(((x - 3).div_euclid(8), y / ph * 2 + (ly > ph / 2) as i32)) };
        self.paint(|p, x, y| {
            let (lx, ly) = (x % pw, y % ph);
            if lx == pw - 1 || ly == ph - 1 { return hx(0x0C0A09); }
            let plate = x / pw + y / ph * 4;
            let own = -((p.h(plate, 0, 83) < 0.45) as i32);
            if rivet(x, y).is_some() { let (a, b) = ((lx - 3).rem_euclid(8), if ly < ph / 2 { ly - 2 } else { ly - (ph - 5) }); return if (a, b) == (0, 0) { r.at(6) } else if a + b == 2 { r.at(1) } else { r.at(4) }; }
            let mut c = r.at((3 + own + if lx == 0 || ly == 0 { 2 } else if lx == pw - 2 || ly == ph - 2 { -1 } else { 0 } + p.streak(x, y, 84, 0.20, 0.08)).clamp(1, 5));
            // the shadow of the head, then rust, bright where it is new
            for up in 1..20 {
                let Some((a, b)) = rivet(x, wrap(y - up)).or_else(|| if p.h(x, y / 5, 85) < 0.25 { rivet(wrap(x + 1), wrap(y - up)) } else { None }) else { continue };
                let l = long(p, a, b);
                if up == 1 { c = r.at(0).mix(u.at(1), 0.5); } else if up <= l { c = c.mix(u.at(if up < 4 { 3 } else if up * 3 > l * 2 { 2 } else { 2 + (p.h(x, y, 86) < 0.4) as i32 }), 0.92 - 0.55 * up as f32 / l as f32); }
                break;
            }
            c
        });
        self.eaten(rust * 0.34);
    }
    /// Rust that has gone in: brown, not orange, for it is old.
    fn eaten(&mut self, amount: f32) {
        let r = tones(hx(0x4A2917), 1.0);
        let deep: Vec<i32> = (0..N * N).map(|i| { let (x, y) = (i % N, i / N); let v = self.n(x, y, 4, 91) * 0.50 + self.n(x, y, 10, 92) * 0.32 + self.h(x / 2, y / 2, 93) * 0.18; let e = amount * 1.1 - v; if e < 0.0 { 0 } else { 1 + (e * 10.0) as i32 } }).collect();
        let at = |x: i32, y: i32| deep[(wrap(y) * N + wrap(x)) as usize];
        self.over(|p, x, y, c| {
            let d = at(x, y);
            if d == 0 { return if at(x, y - 1) > 0 { c.mix(hx(0x2E1A10), 0.55) } else { c }; }
            r.at(([4, 3, 2, 1, 2, 1, 0][d.min(7) as usize - 1] + (at(x, y - 1) < d) as i32 + p.fleck(x, y, 94, 0.24)).clamp(0, 5))
        });
    }
    /// So much soot, from below and from above, as shares of the square.
    fn sooted(&mut self, foot: f32, top: f32) {
        self.over(|p, x, y, c| { let v = climbs(p, x, y, foot, 101).max(hangs(p, x, y, top, 111)); soot(c, v) });
    }
    /// Figures as they are stencilled on a wall: which, how large a dot is, where, what colour, and how much of the paint has gone.
    fn stencil(&mut self, t: &str, dot: i32, (x0, y0): (i32, i32), c: Rgb, gone: f32, k: i64) {
        const F: [u16; 10] = [0b111101101101111, 0b010110010010111, 0b111001111100111, 0b111001111001111, 0b101101111001001, 0b111100111001111, 0b111100111101111, 0b111001010010010, 0b111101111101111, 0b111101111001111];
        let r = tones(c, 0.8);
        for (i, ch) in t.bytes().enumerate() {
            for row in 0..5 { for col in 0..3 {
                if F[(ch - b'0') as usize] >> (14 - row * 3 - col) & 1 == 0 { continue; }
                for a in 0..dot { for b in 0..dot {
                    let (x, y) = (x0 + (i as i32 * 4 + col as i32) * dot + a, y0 + row as i32 * dot + b);
                    if !(0..32).contains(&x) || !(0..32).contains(&y) { continue; }
                    let worn = self.n(x, y, 7, 121 + k as u64) * 0.6 + self.h(x, y, 122 + k) * 0.4;
                    if worn < gone { continue; }
                    let c = self.c.rgb(x, y);
                    self.c.set(x, y, c.mix(r.at(3 - (self.h(x / 2, y, 123 + k) < 0.3) as i32), if worn < gone + 0.12 { 0.55 } else { 0.86 }));
                } }
            } }
        }
    }
}

// ---------------------------------------------------------------- what stands out under a skin

/// Half a chest: ribs that come from the middle line (at the right edge, or at the left) and go down and out.
fn rib(x: i32, y: i32, left: bool) -> f32 {
    let u = if left { 31 - x } else { x } as f32;
    // from the middle outward they first go up a little, then fall
    let bow = 5.2 * (u / 31.0).powf(1.7) * 1.9 - 1.6 * (u / 31.0 * PI).sin();
    let v = (y as f32 - bow).rem_euclid(8.0);
    let d = (v - 3.2).abs();
    let body = (1.0 - (d / 2.7).powi(2)).max(0.0).sqrt();
    // where they hang on to the bone in the middle it is one piece; and at the outer end they go in under the flank
    let mid = (1.0 - (u / 4.6).powi(2)).max(0.0).sqrt() * 0.95;
    let end = 1.0 - ((u - 25.0) / 9.0).clamp(0.0, 1.0) * 0.55;
    (body * end).max(mid * (0.80 + 0.20 * (y as f32 / 8.0 * TAU).cos()))
}
/// A row of vertebrae seen from behind, four to the metre; and the cords beside it.
fn vertebra(x: i32, y: i32) -> f32 {
    let (dx, v) = ((x as f32 - 15.5).abs(), (y as f32).rem_euclid(8.0));
    let knob = (1.0 - (dx / 3.4).powi(2) - ((v - 3.6) / 3.3).powi(2)).max(0.0).sqrt();
    let wing = (1.0 - ((dx - 5.4) / 4.6).powi(2) - ((v - 2.8 - dx * 0.12) / 1.7).powi(2)).max(0.0).sqrt() * 0.62;
    let cord = (1.0 - ((dx - 12.0) / 2.6).powi(2)).max(0.0).sqrt() * 0.42;
    knob.max(wing).max(cord).max(0.16 * (dx < 11.0) as i32 as f32)
}
/// Hoses of all sorts, that go up through the wall.
fn hoses(p: &P, x: i32, y: i32) -> f32 {
    const BORE: [(f32, f32, f32, bool); 4] = [(5.0, 4.2, 1.6, true), (14.0, 2.4, 2.4, false), (20.5, 3.4, 1.2, true), (28.0, 2.0, 2.0, false)];
    let t = y as f32 / 32.0 * TAU;
    BORE.iter().enumerate().map(|(i, (at, r, sway, ringed))| {
        let c = at + (t + i as f32 * 1.7).sin() * sway;
        let d = ((x as f32 + 0.5 - c + 16.0).rem_euclid(32.0) - 16.0).abs();
        let h = (1.0 - (d / r).powi(2)).max(0.0).sqrt();
        h * if *ringed && (y + i as i32) % 4 == 0 { 0.72 } else { 1.0 } * (0.62 + 0.12 * r.min(3.2))
    }).fold(0.0, f32::max) + (p.h(x, y, 72) - 0.5) * 0.02
}

/// Grease with a path worn through it: which way they are dragged.
fn trail(p: &P, x: i32, y: i32, along_x: bool) -> i32 {
    let (a, b) = if along_x { (x, y) } else { (y, x) };
    // two heels, and a wide thing between them
    let bend = ((a as f32 / 32.0 * TAU).sin() * 1.3).round() as i32;
    let b = b + bend;
    let line = |at: i32, w: i32, k: i64| (at..at + w).contains(&b) && p.h(a / 3, at, k) > 0.10;
    if line(9, 2, 141) || line(19, 3, 142) { 2 } else if line(12, 1, 143) || line(23, 1, 144) || line(6, 1, 145) { 1 } else if (8..24).contains(&b) && p.h(a / 5, b, 146) > 0.55 { 1 } else { 0 }
}
/// The deck: plate with lugs on it, that were bright once. Black grease between them; where everybody goes they are worn.
fn lugs(p: &mut P) {
    let (r, l, k) = (tones(hx(0x2E2A26), 1.0), tones(hx(0x4A443C), 1.2), hx(0x14100D));
    p.paint(|p, x, y| {
        let (a, b) = (x % 8, y % 8);
        let on = |a: i32, b: i32| (1..6).contains(&a) && (1..6).contains(&b) && if (x / 8 + y / 8) % 2 == 0 { (a - b).abs() < 2 } else { (a + b - 6).abs() < 2 };
        let greasy = p.n(x, y, 4, 151) * 0.6 + p.n(x, y, 9, 152) * 0.4;
        if on(a, b) { l.at(3 + (!on(a - 1, b - 1)) as i32 - (!on(a + 1, b + 1)) as i32 - (greasy > 0.60) as i32 * 2) } else if greasy > 0.52 || on(a - 1, b - 1) { k } else { r.at(3 + p.fleck(x, y, 153, 0.28)) }
    });
}
/// Slabs of stone nobody has seen the colour of for years.
fn slabs(p: &mut P, base: u32) {
    let r = tones(hx(base), 0.9);
    let ids = p.pieces(|_, x, y| if x % 16 == 15 || y % 16 == 15 { -1 } else { y / 16 * 2 + x / 16 });
    p.paint(|p, x, y| {
        let id = ids.at(x, y);
        if id < 0 { return hx(0x070605); }
        let grime = p.n(x, y, 5, 161) * 0.62 + p.n(x, y, 11, 162) * 0.38;
        r.at((3 + ids.edge(x, y, 1) - (grime > 0.52) as i32 - (grime > 0.66) as i32 + (p.h(id, 0, 1) > 0.7) as i32 + p.fleck(x, y, 163, 0.20)).clamp(0, 5))
    });
}
fn hauled(p: &mut P, along_x: bool, light: u32, dark: u32) {
    p.over(|p, x, y, c| match trail(p, x, y, along_x) { 2 => c.mix(hx(dark), 0.80), 1 => c.mix(hx(light), 0.42), _ => c });
}
/// Something has stood there for long, thick and black, and has dried from the edge inward: it reaches over two sides of the square, so that several lie there as one.
fn puddle(p: &mut P, c0: u32) {
    let r = tones(hx(c0), 1.2);
    p.over(|p, x, y, c| {
        let d = ((x as f32 - 15.5) / 1.35).hypot((y as f32 - 16.0) / 1.15) + (p.n(x, y, 3, 171) - 0.5) * 13.0 + (p.n(x, y, 7, 172) - 0.5) * 5.0;
        if d < 9.0 { r.at(if d > 7.6 { 1 } else if p.n(x, y, 6, 173) > 0.68 { 3 } else { 2 - (p.h(x / 3, y, 174) < 0.4) as i32 }) } else if d < 10.4 { r.at(4).mix(c, 0.35) } else if d < 12.6 { c.mix(r.at(2), 0.45) } else { c }
    });
}
/// Seen from below: beams and plate, and what hangs from them in the smoke.
fn soffit(p: &mut P) {
    let r = tones(hx(0x241E19), 1.2);
    p.paint(|p, x, y| {
        let l = x % 16;
        if y % 16 == 15 { return hx(0x060504); }
        if l < 5 { return r.at([5, 4, 3, 2, 0][l as usize] - (p.h(x, y / 3, 4) < 0.18) as i32); }
        if l == 5 { return hx(0x050403); }
        r.at((1 + (p.n(x, y, 6, 181) > 0.55) as i32 + p.fleck(x, y, 5, 0.3)).clamp(0, 3))
    });
    p.eaten(0.20);
}
/// The inside of a chest, looked up into.
fn vault_of_ribs(p: &mut P, base: u32, shine: u32) {
    let (r, s) = (tones(hx(base), 1.3), tones(hx(shine), 1.0));
    p.paint(|p, x, y| {
        let v = (x as f32 + ((y as f32 / 32.0 * PI).sin() * 3.0)).rem_euclid(10.667);
        let d = v - 3.4;
        if d.abs() < 3.0 { let t = 4.0 - (d + 3.0) * 0.72; return if (d + 1.6).abs() < 0.7 && p.h(x, y / 5, 3) > 0.2 { s.at(4) } else { r.at(t.round() as i32) }; }
        hx(if v > 9.4 { 0x0C0806 } else { 0x050403 })
    });
    p.weeps(39, 2, (0.3, 0.8), hx(0x2A1810), 0.5);
}
/// A column that has been a backbone longer than it has been a column: two of the bones to the square, each with a body, a shelf to either side, and a hole one could put an arm in.
fn backbone(p: &mut P, bone: u32, dark: u32, wet: f32) {
    let (b, d) = (tones(hx(bone), 1.25), tones(hx(dark), 1.2));
    p.paint(|p, x, y| {
        let (v, dx) = ((y % 16) as f32, x as f32 - 15.5);
        let a = dx.abs();
        // the disc between two of them
        if v >= 13.0 { let k = (v - 13.0) as i32; return if a > 12.5 { hx(0x070505) } else { d.at([1, 4, 2][k as usize] - (a > 9.0) as i32 - (dx > 4.0) as i32) }; }
        // the shelf to either side: it rises outward, and goes round the corner
        let shelf = (v - (6.2 - a * 0.16)).abs();
        // the body: waisted like a reel
        let waist = 9.6 + 2.6 * ((v - 6.0) / 6.0).powi(2);
        let hole = ((a - 11.8) / 1.9).powi(2) + ((v - 10.4) / 1.9).powi(2);
        if hole < 1.0 { return hx(0x040303); }
        if hole < 1.9 { return b.at(if v > 10.4 { 4 } else { 1 }); }
        if a > waist { if shelf < 2.4 { return b.at((4.0 - (v - 4.6) * 0.8).round() as i32 - (dx > 0.0) as i32); } return d.at(if v < 3.0 { 0 } else { 1 }); }
        // the ridge down the middle of it
        if a < 2.6 && v > 1.0 { let t = if dx < -1.0 { 5 } else if dx < 1.0 { 6 - (v > 9.0) as i32 } else { 2 }; return b.at(t - (v > 11.0) as i32); }
        let round = 3.8 - (dx + 9.0) * 0.13 - ((v - 5.5).abs() * 0.18);
        let porous = p.h(x, y, 5) < 0.07 && p.n(x, y, 5, 6) > 0.5;
        if porous { return b.at(0); }
        b.at((round.round() as i32 + (v < 1.0) as i32 + p.fleck(x, y, 7, 0.18)).clamp(1, 5))
    });
    if wet > 0.0 {
        let v = p.veins(8, Way { n: 5, long: 26, wide: 0.7, bend: 0.4, fork: 0.12, lean: Some((FRAC_PI_2, 0.25)) });
        let t = tones(hx(0x5A2018), 1.2);
        p.over(|p, x, y, c| { let q = v[(y * N + x) as usize]; if q > 0.62 * (1.6 - wet) { t.at(4 - (p.h(x, y, 9) < 0.4) as i32) } else if q > 0.30 { c.mix(t.at(1), 0.55 * wet) } else { c } });
    }
    p.eaten(0.12);
}
/// The end of one, or a cut through it.
fn marrow(p: &mut P, bone: u32) {
    let b = tones(hx(bone), 1.2);
    p.paint(|p, x, y| {
        let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
        let d = dx.hypot(dy);
        if d < 4.5 { return hx(if d < 3.2 { 0x050303 } else { 0x3A1610 }); }
        if d > 14.5 { return hx(0x0A0706); }
        let hole = p.h(x / 2, y / 2, 3) < 0.34 && d < 12.0;
        b.at(if hole { 1 } else if d > 12.0 { 4 } else { 3 + p.fleck(x, y, 4, 0.3) })
    });
}
/// Pipe for whoever goes along the edge: a bar for the hand, one for the knee, a board for the foot, and a post to every metre. One sees through it.
fn railing(p: &mut P, base: u32) {
    let (r, u) = (tones(hx(base), 1.3), tones(hx(0x4E2A16), 1.1));
    p.each(|p, x, y| {
        let rust = p.n(x, y, 6, 191) * 0.6 + p.h(x / 2, y / 2, 192) * 0.4 > 0.55;
        let q = if rust { &u } else { &r };
        let bar = |at: i32, w: i32| if (at..at + w).contains(&y) { Some([5, 4, 2, 0][((y - at) * 4 / w).min(3) as usize]) } else { None };
        // (where a post holds a bar there is a clamp)
        if x < 4 && ((1..7).contains(&y) || (14..19).contains(&y)) { return q.at(if x == 0 || y == 1 || y == 14 { 5 } else if x == 3 || y == 6 || y == 18 { 0 } else { 3 }).a(255); }
        if let Some(t) = bar(2, 4) { return q.at(t).a(255); }
        if let Some(t) = bar(15, 3) { return q.at(t).a(255); }
        if x < 3 { return q.at([4, 3, 1][x as usize]).a(255); }
        if y > 26 { return if y == 27 { q.at(4) } else { q.at(1 + (p.h(x / 3, y, 3) > 0.7) as i32) }.a(255); }
        [0; 4]
    });
}
/// Wire, woven into diamonds as large as a fist; here and there one of them has been bent open.
fn wire(p: &mut P) {
    let r = tones(hx(0x54402E), 1.3);
    let bent = (6 + (p.h(1, 1, 201) * 18.0) as i32, 8 + (p.h(1, 2, 201) * 16.0) as i32);
    p.each(|p, x, y| {
        let q = ((x - bent.0) as f32).hypot((y - bent.1) as f32);
        let push = if q < 6.0 { ((x - bent.0).signum() as f32 * (6.0 - q) * 0.45).round() as i32 } else { 0 };
        let (a, b) = (wrap(x - push + y) % 8, wrap(x - push - y) % 8);
        if a > 1 && b > 1 { return [0; 4]; }
        let t = if a < 2 && b < 2 { 5 - (a + b) } else if a == 0 || b == 0 { 4 } else { 1 };
        r.at(t - (p.h(x / 3, y / 3, 202) < 0.25) as i32).a(255)
    });
}
/// Strips of black rubber, as they hang before a cold store, one over the edge of the next: whoever is pushed through leaves something on them. `foot`: where they drag along the floor.
fn strips(p: &mut P, foot: bool) {
    let (r, g) = (tones(hx(0x1A1715), 1.5), tones(hx(0x4A3C2C), 1.1));
    p.each(|p, x, y| {
        let i = x / 6;
        let (u, sway) = (x % 6, ((y as f32 / 32.0 * TAU + p.h(i, 0, 221) * TAU).sin() * 1.2) as i32);
        // (some of them are torn off short)
        if foot && y > 22 + (p.h(i, 1, 221) * 9.0) as i32 && p.h(i, 2, 221) < 0.45 { return [0; 4]; }
        let e = wrap(u + sway + 6) % 6;
        if e == 5 && p.h(i, y / 9, 225) < 0.5 { return [0; 4]; }
        let t = match e { 0 => 5, 1 => 3, 5 => 0, 4 => 1, _ => 2 } - (p.h(i, 3, 221) < 0.35) as i32 + p.fleck(x, y, 222, 0.16);
        // where hands and shoulders go through it has worn grey, and it is never quite dry
        let worn = p.n(x, y, 5, 223) * 0.6 + p.n(x, y, 11, 224) * 0.4 + if foot { (y - 12) as f32 * 0.012 } else { -0.04 };
        if worn > 0.60 { g.at((t + 1).clamp(0, 5)).a(255) } else { r.at(t.clamp(0, 5)).a(255) }
    });
}
/// A pipe that somebody has bandaged, and somebody else over that: cloth in turns, tied with wire, and it has come through.
fn lagged(p: &mut P) {
    let (r, s, w) = (tones(hx(0x7A6A4C), 1.0), tones(hx(0x4A2A18), 1.0), tones(hx(0x2A2622), 1.3));
    p.paint(|p, x, y| {
        // (it is seen between a quarter and three quarters of the square, whichever way it lies)
        let turn = wrap(x + y / 3 + ((x as f32 / 32.0 * TAU * 2.0).sin() * 0.8) as i32) % 8;
        if x % 16 == 11 || y % 16 == 3 && x % 3 == 0 && false { return w.at(4); }
        if x % 16 == 12 { return w.at(0); }
        let through = p.n(x, y, 4, 211) * 0.6 + p.n(x, y, 9, 212) * 0.4;
        let c = if through > 0.54 { &s } else { &r };
        let round = -(((y as f32 - 14.0) / 5.0) as i32).clamp(-1, 2);
        c.at(([5, 4, 3, 3, 3, 2, 1, 0][turn as usize] + round + p.fleck(x, y, 213, 0.25)).clamp(0, 5))
    });
}
/// What has run out of the furnaces and grown cold where it lay: crust on crust.
fn slag(p: &mut P, hot: f32) {
    let (r, m) = (tones(hx(0x2A221C), 1.3), tones(hx(0x6A5C48), 1.2));
    let ids = p.strewn(4, 0.15, 0.07);
    p.paint(|p, x, y| {
        let id = ids.at(x, y);
        if id < 0 { return if p.h(x / 2, y / 2, 5) < hot { hx(0xA83A0E) } else { hx(0x060404) }; }
        let e = ids.edge(x, y, 2);
        let bead = p.h(x, y, 6) < 0.018;
        if bead { return m.at(5); }
        r.at((3 + e + (p.h(id, 0, 1) > 0.7) as i32 - (p.h(id, 0, 1) < 0.3) as i32 + p.fleck(x, y, 7, 0.34)).clamp(0, 6))
    });
}
/// Brick that has stood beside the fire so long that it has begun to run.
fn burnt(p: &mut P, run: f32) {
    p.bond(hx(0x3A241A), hx(0x0C0806), 1.2);
    let g = tones(hx(0x1E1712), 1.5);
    let n = 2 + (run * 4.0) as i32;
    let drops: Vec<(f32, f32, f32, f32)> = (0..n).map(|i| ((i as f32 + p.h(i, 1, 221) * 0.7) * 32.0 / n as f32, p.h(i, 2, 221) * 32.0, 9.0 + p.h(i, 3, 221) * 17.0, 1.5 + p.h(i, 4, 221) * 1.9 * run.max(0.3))).collect();
    p.over(|p, x, y, c| {
        let mut c = c.scale(if p.n(x, y, 4, 223) > 0.5 { 0.62 } else { 0.86 });
        for (at, top, long, w) in &drops {
            let v = (y as f32 - top).rem_euclid(32.0);
            if v > *long { continue; }
            // thin where it comes from, and a drop at its end
            let t = v / long;
            let r = if t > 0.72 { w * (1.0 + (1.0 - ((t - 0.86) / 0.14).powi(2)).max(0.0) * 0.8) } else { w * (0.45 + 0.55 * t) };
            let d = (x as f32 + 0.5 - at + 16.0).rem_euclid(32.0) - 16.0;
            if d.abs() < r { c = g.at(if d < -r * 0.45 { 4 } else if d > r * 0.4 { 0 } else { 2 + (t > 0.8 && d < 0.0) as i32 }); } else if d > 0.0 && d < r + 1.0 { c = c.scale(0.55); }
        }
        c
    });
}
/// Yellow and black, that once told people where not to stand: walked on, driven over, and painted once more without looking.
fn warned(p: &mut P) {
    let (g, k, u) = (tones(hx(0x9A7420), 1.0), tones(hx(0x1A1714), 1.1), tones(hx(0x332A22), 1.1));
    p.paint(|p, x, y| {
        let l = (x + y) % 16;
        let gone = p.n(x, y, 5, 231) * 0.55 + p.n(x, y, 11, 232) * 0.25 + p.h(x / 2, y / 2, 233) * 0.20;
        if gone > 0.56 { return u.at(3 + p.fleck(x, y, 2, 0.4) - (gone > 0.66) as i32); }
        let r = if l < 8 { &g } else { &k };
        r.at(match l % 8 { 0 => 4, 7 => 1, _ => 3 } - (gone > 0.48) as i32 + p.fleck(x, y, 1, 0.24))
    });
}

/// Figures as tall as two men, painted across plate and rivet with a broom: this is what is inside of their strokes.
fn painted(p: &mut P, c: u32, gone: f32) {
    p.weeping(hx(IRON), (32, 16), 0.55);
    let r = tones(hx(c), 0.9);
    p.over(|p, x, y, c| {
        let worn = p.n(x, y, 5, 241) * 0.50 + p.n(x, y, 12, 242) * 0.28 + p.h(x, y / 3, 243) * 0.22;
        let l = c.lab()[0];
        if worn < gone { return c; }
        // (what is under it still shows: a seam, a rivet)
        let t = 3 - (l < 0.20) as i32 * 2 + (l > 0.46) as i32 + p.streak(x, y, 244, 0.22, 0.10);
        if worn < gone + 0.06 { c.mix(r.at(2), 0.5) } else { r.at(t.clamp(0, 5)) }
    });
}
/// Bulbs in enamel, nine to the square. Some have been dead for years, and in one there is something that was looking for the warmth.
fn bulbs(p: &mut P, glass: u32, dead: f32) {
    let (g, e) = (tones(hx(glass), 1.0), tones(hx(0x2A2420), 1.2));
    p.each(|p, x, y| {
        let (i, j) = (x * 3 / 32, y * 3 / 32);
        let (dx, dy) = (x as f32 - (i as f32 * 10.667 + 4.8), y as f32 - (j as f32 * 10.667 + 4.8));
        let d = dx.hypot(dy);
        let out = p.h(i, j, 251) < dead;
        if d < 3.7 { return if out { e.at(if dx + dy < -2.0 { 5 } else { 1 }).a(255) } else { g.at(if d < 2.0 { 6 } else if dx + dy < 0.0 { 5 } else { 3 }).a(GLOW) }; }
        if d < 4.8 { return e.at(if dx + dy < 0.0 { 1 } else { 5 }).a(255); }
        let lit = !out && d < 6.4;
        if lit { e.at(4).mix(hx(glass), 0.35).a(255) } else { e.at(2 + p.fleck(x, y, 4, 0.3)).a(255) }
    });
}

/// A window of a works: small panes in iron, and nobody has cleaned them since they were put in. `lit`: there is fire behind it. Some have been knocked out, and somebody has nailed tin over the hole.
fn panes(p: &mut P, lit: bool) {
    let (b, g, f) = (tones(hx(0x1C1613), 1.4), tones(hx(0x2C2C26), 1.2), [0x3A1604u32, 0x6E2E08, 0xA24A0C, 0xD07414, 0xF0A63A].map(hx));
    p.each(|p, x, y| {
        let (i, j, u, v) = (x / 8, y / 11, x % 8, y % 11);
        if u == 7 || v == 10 || y > 31 { return b.at(1 + (p.h(x, y, 261) < 0.3) as i32).a(255); }
        if u == 0 || v == 0 { return b.at(if u == 0 { 4 } else { 3 }).a(255); }
        let own = p.h(i, j, 262);
        // tin
        if own < 0.10 { return b.at(3 + (x + y / 3) % 3 - 1).a(255); }
        // soot has settled in the corners of every one of them
        let (a, c) = ((u - 4).abs() as f32 / 3.5, (v as f32 - 4.0) / 5.0);
        let dirt = a.powi(4) * 0.5 + c.max(0.0).powi(2) * 0.55 + (p.n(x, y, 6, 263) - 0.5) * 0.9 + (own - 0.5) * 0.7;
        if !lit { return g.at((3.4 - dirt * 2.6 + if u + v == 5 { 1.6 } else { 0.0 }) as i32).a(255); }
        // (it comes from below, and it is never quite even)
        let warm = 3.3 - dirt * 2.7 + (y as f32 / 31.0 - 0.5) * 0.9;
        let c = f[(warm.round() as i32).clamp(0, 4) as usize];
        if warm > 1.4 { c.a(GLOW) } else { c.a(255) }
    });
}
/// One letter to the square, on a plate of enamel that has been hit, or bent out of tubes that hum.
fn letter(p: &mut P, ch: char, tubes: bool) {
    let f: [u8; 7] = match ch {
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'N' => [0b10001, 0b11001, 0b10101, 0b10101, 0b10011, 0b10001, 0b10001],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        _ => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
    };
    // (four dots of the square to one of the letter)
    let on = |x: i32, y: i32| { let (i, j) = ((x - 6).div_euclid(4), (y - 2).div_euclid(4)); (0..5).contains(&i) && (0..7).contains(&j) && f[j as usize] >> (4 - i) & 1 == 1 };
    let k = ch as i64;
    if tubes {
        let (e, t) = (tones(hx(0x1B1716), 1.4), [0x5A0A06u32, 0xA81A0C, 0xE8391C, 0xFF8A5C].map(hx));
        let flawed = p.h(3, 7, k) < 0.3;
        p.each(|p, x, y| {
            if x == 0 || y == 0 { return e.at(5).a(255); }
            if x == 31 || y == 31 { return e.at(0).a(255); }
            let near = |d: i32| (-d..=d).any(|a| (-d..=d).any(|b| on(x + a, y + b)));
            if on(x, y) {
                // a tube: hot along its middle; one piece of it has gone, now and then
                let inside = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(a, b)| on(x + a, y + b)).count();
                if flawed && y > 17 && y < 23 { return e.at(4).a(255); }
                return t[if inside == 4 { 3 } else { 2 }].a(GLOW);
            }
            if near(1) { return t[0].a(255); }
            if near(3) { return e.at(3).mix(t[1], 0.35).a(255); }
            e.at(2 + p.fleck(x, y, 4, 0.2)).a(255)
        });
        return;
    }
    let (e, r, b) = (tones(hx(0xB8A67C), 0.8), tones(hx(0x5E2E14), 1.0), tones(hx(0x14110F), 1.2));
    p.paint(|p, x, y| {
        if x == 0 || y == 0 { return b.at(4); }
        if x == 31 || y == 31 { return b.at(0); }
        // where it has been hit the enamel has gone, and rust runs out of that
        let hit = (0..3).map(|i| { let (cx, cy) = (p.h(i, 1, k) * 32.0, p.h(i, 2, k) * 30.0); let d = (x as f32 - cx).hypot(y as f32 - cy) / (1.6 + p.h(i, 3, k) * 3.4); let run = if y as f32 > cy && (x as f32 - cx).abs() < 1.6 && (y as f32 - cy) < 6.0 + p.h(i, 4, k) * 14.0 { 1.25 } else { 9.0 }; d.min(run) }).fold(9.0, f32::min);
        if hit < 0.7 { return b.at(2); }
        if hit < 1.0 { return r.at(4); }
        let rim = (x < 3 || y < 3 || x > 28 || y > 28) && !(x < 2 || y < 2 || x > 29 || y > 29);
        let c = if on(x, y) || rim { b.at(if on(x, y - 1) { 2 } else { 3 }) } else { e.at(4 - (p.n(x, y, 5, 271) < 0.42) as i32 - (p.n(x, y, 9, 272) < 0.36) as i32 + p.fleck(x, y, 273, 0.1)) };
        if hit < 1.4 { c.mix(r.at(3), 0.6) } else { c }
    });
    p.sooted(0.10, 0.22);
}

const TEETH: u32 = 0xA8946A;
const BILE: u32 = 0x5C5A32;
const JET: u32 = 0x232326;
const UMBER: u32 = 0x47321F;
const HIDE: u32 = 0x201C1C;
const IRON: u32 = 0x3E3833;
const BLOOD: u32 = 0x3E1610;

fn teeth(p: &mut P) { p.old_tiles(hx(TEETH), (8, 8), false, 0.5) }
fn bile(p: &mut P) { p.old_tiles(hx(BILE), (16, 8), true, 0.7) }
/// Large ones, and wet: black, with whatever is behind them coming through the joints.
fn jet(p: &mut P) {
    let r = tones(hx(JET), 1.5);
    let ids = p.pieces(|_, x, y| if x % 16 == 15 || y % 16 == 15 { -1 } else { y / 16 * 2 + x / 16 });
    let seep = tones(hx(0x5E1A12), 1.1);
    p.paint(|p, x, y| {
        let id = ids.at(x, y);
        if id < 0 { return if p.h(x / 3, y / 3, 3) < 0.30 { seep.at(2) } else { hx(0x060506) }; }
        let (lx, ly) = (x % 16, y % 16);
        // what stands before it is seen in it, long and thin
        let glint = (lx + ly / 3 + (p.h(id, 1, 1) * 9.0) as i32) % 16;
        let t = 2 + (p.h(id, 0, 1) > 0.6) as i32 + ids.edge(x, y, 1) + if glint < 2 && ly > 1 && ly < 12 { 2 } else if glint == 5 && ly < 9 { 1 } else { 0 };
        r.at((t + p.fleck(x, y, 2, 0.10)).clamp(1, 5))
    });
}
/// Doors as large as two hands, four to the square, each with a ring, a slot for a card, and somebody behind it.
fn drawers(p: &mut P, open: Option<i32>) {
    let (r, b) = (tones(hx(0x3A3026), 1.2), tones(hx(0x94815A), 1.0));
    p.paint(|p, x, y| {
        let (lx, ly, id) = (x % 16, y % 16, y / 16 * 2 + x / 16);
        if lx == 15 || ly == 15 { return hx(0x080605); }
        if lx == 0 || ly == 0 { return r.at(5); }
        if lx == 14 || ly == 14 { return r.at(1); }
        if Some(id) == open {
            // it stands open, and it is not quite empty
            if lx < 2 || ly < 2 { return hx(0x050403); }
            let (dx, dy) = (lx as f32 - 8.0, ly as f32 - 9.5);
            if (dx / 4.2).hypot(dy / 4.6) < 1.0 { return if ly == 9 && (lx == 6 || lx == 10) { hx(0xB89A58) } else { r.at(if dx + dy < -3.0 { 2 } else { 1 }) }; }
            return hx(if ly > 12 { 0x120C08 } else { 0x070504 });
        }
        // the card, with a number on it nobody can read from here
        if (3..=11).contains(&lx) && (3..=5).contains(&ly) { return if p.h(id, 5, 3) < 0.18 { r.at(0) } else if ly == 4 && lx % 2 == 0 && p.h(lx, id, 4) < 0.75 { hx(0x2A2018) } else { b.at(if ly == 3 { 4 } else { 3 } - (p.h(id, 6, 3) < 0.5) as i32) }; }
        if (2..=12).contains(&lx) && (2..=6).contains(&ly) { return r.at(if ly == 2 || lx == 2 { 1 } else { 4 }); }
        // the ring
        let d = (lx as f32 - 7.0).hypot(ly as f32 - 10.0);
        if (d - 2.2).abs() < 0.62 { return if ly < 10 { r.at(1) } else { b.at(if lx < 7 { 3 } else { 1 }) }; }
        if (lx, ly) == (7, 8) { return b.at(4); }
        r.at((3 - (p.h(id, 0, 1) < 0.5) as i32 + p.streak(x, y, 5, 0.22, 0.08)).clamp(1, 4))
    });
    p.eaten(0.17);
}
fn iron(p: &mut P) { p.weeping(hx(IRON), (32, 16), 0.55) }

/// The boards of a table at which the same thing has been done for thirty years: black, the grain standing out where hands have been, cut across, a cup has stood there every day, and once something hot.
fn charred(p: &mut P, base: u32, worn: u32) {
    let (r, w) = (tones(hx(base), 1.20), tones(hx(worn), 1.05));
    p.paint(|p, x, y| {
        let b = y / 8;
        if y % 8 == 7 { return hx(if p.h(x / 3, b, 8) < 0.25 { 0x15100C } else { 0x090706 }); }
        if x == 3 + (p.h(b, 1, 3) * 26.0) as i32 { return hx(0x0B0907); }
        let own = (p.h(b, 2, 3) * 2.4) as i32 - 1;
        let grain = p.streak(y * 5 + b, x, 5, 0.26, 0.14);
        let hands = p.n(x, y, 4, 6) * 0.7 + p.n(x, y, 9, 7) * 0.3;
        let t = 3 + own + grain + (y % 8 == 0) as i32 - (y % 8 == 6) as i32;
        if hands > 0.60 { w.at((t + (hands > 0.68) as i32).clamp(1, 5)) } else { r.at(t.clamp(1, 5)) }
    });
    p.over(|p, x, y, c| {
        // the cup, and the cuts
        let d = ((x as f32 - 22.0).hypot(y as f32 - 10.5) - 4.2).abs();
        let c = if d < 0.75 && p.h(x, y, 21) < 0.8 { c.scale(0.55) } else { c };
        let cut = (0..5).any(|i| { let (a, b, l, s) = (p.h(i, 1, 22) * 28.0, p.h(i, 2, 22) * 30.0, 4.0 + p.h(i, 3, 22) * 8.0, (p.h(i, 4, 22) - 0.5) * 1.6); let q = x as f32 - a; (0.0..l).contains(&q) && (y as f32 - b - q * s).abs() < 0.55 });
        if cut { c.mix(hx(0x7A5A3A), 0.42) } else { c }
    });
    p.weeps(91, 2, (0.3, 0.9), hx(0x0C0907), 0.75);
}

pub(super) static LIST: &[(&str, Paint)] = &[
    // ---- the tiles of the upper floors: like old teeth; and one floor down like something that has come up again
    ("teeth", |p| teeth(p)),
    ("teeth_foot", |p| { teeth(p); p.sooted(0.58, 0.0) }),
    ("teeth_hands", |p| { teeth(p); p.dragged(41, hx(BLOOD), false); p.clawed(43, hx(0xE0D0A8), 0.3); p.sooted(0.18, 0.0) }),
    ("teeth_run", |p| { teeth(p); p.weeps(31, 4, (0.35, 1.05), hx(0x5A2E16), 0.80) }),
    ("teeth_gone", |p| { teeth(p); p.fallen_off((8, 8), false, 0.62, hx(0x3A2A1C)) }),
    ("teeth_top", |p| { teeth(p); p.sooted(0.0, 0.62) }),
    ("bile", |p| bile(p)),
    ("bile_foot", |p| { bile(p); p.sooted(0.66, 0.0) }),
    ("bile_hands", |p| { bile(p); p.dragged(51, hx(BLOOD), true); p.clawed(53, hx(0xB8B070), 0.55); p.sooted(0.25, 0.0) }),
    ("bile_run", |p| { bile(p); p.weeps(33, 5, (0.45, 1.05), hx(0x4A1C10), 0.86) }),
    ("bile_gone", |p| { bile(p); p.fallen_off((16, 8), true, 0.66, hx(0x33251A)) }),
    ("bile_top", |p| { bile(p); p.sooted(0.0, 0.75) }),
    // ---- where heads are kept: a wall of small doors
    ("drawers", |p| drawers(p, None)),
    ("drawers_open", |p| drawers(p, Some(2))),
    ("drawers_foot", |p| { drawers(p, None); p.sooted(0.60, 0.0) }),
    ("drawers_top", |p| { drawers(p, None); p.sooted(0.0, 0.70) }),
    // ---- plates
    ("iron_weep", |p| iron(p)),
    ("iron_foot", |p| { iron(p); p.sooted(0.62, 0.0) }),
    ("iron_hands", |p| { iron(p); p.dragged(61, hx(0x2E130C), false); p.clawed(63, hx(0x8A7C6A), 0.3) }),
    ("iron_patch", |p| {
        p.weeping(hx(0x342E2A), (32, 32), 0.75);
        // another one over it, that somebody has welded on without looking
        let (r, w) = (tones(hx(0x4C443A), 1.05), tones(hx(0x6E6252), 1.3));
        p.over(|p, x, y, c| {
            let (a, b) = (x - 6 - (y - 16) / 9, y - 5 - (x - 16) / 11);
            if !(0..20).contains(&a) || !(0..21).contains(&b) { return if (0..22).contains(&a) && (0..23).contains(&b) && p.h(x, y, 3) < 0.8 { c.scale(0.5) } else { c }; }
            if a < 2 || b < 2 || a > 17 || b > 18 { return w.at(match (x + y) % 3 { 0 => 1, 1 => 5, _ => 3 }); }
            r.at((3 + p.streak(x, y, 4, 0.25, 0.10)).clamp(1, 5))
        });
        p.eaten(0.36);
    }),
    // numbers painted over numbers: which floor, which bay, which year; nobody has taken the old ones off
    ("iron_number", |p| { iron(p); p.stencil("41", 4, (5, 1), hx(0x4E3A28), 0.40, 1); p.stencil("28", 4, (1, 8), hx(0x9A8862), 0.42, 3) }),
    ("iron_number2", |p| { iron(p); p.stencil("6", 5, (2, 3), hx(0x4A3422), 0.38, 4); p.stencil("13", 4, (3, 7), hx(0x8E7E58), 0.44, 5) }),
    ("iron_number3", |p| { iron(p); p.stencil("33", 4, (2, 10), hx(0x503C2A), 0.40, 7); p.stencil("07", 4, (3, 4), hx(0x6A281A), 0.36, 8) }),
    // ---- what is over all that: painted plaster
    ("umber", |p| p.umber(hx(UMBER))),
    ("umber_top", |p| { p.umber(hx(UMBER)); p.sooted(0.0, 0.85) }),
    ("umber_run", |p| { p.umber(hx(UMBER)); p.weeps(35, 4, (0.5, 1.05), hx(0x2A1810), 0.75) }),
    ("umber_peel", |p| {
        p.umber(hx(UMBER));
        let was = p.c.clone();
        p.bond(hx(0x4E2C1E), hx(0x14100C), 1.0);
        let bare = p.c.clone();
        let (lip, d) = (tones(hx(UMBER), 1.0), |p: &P, x: i32, y: i32| p.n(x, y, 3, 21) * 0.62 + p.n(x, y, 8, 22) * 0.38 > 0.53);
        p.paint(|p, x, y| {
            if d(p, wrap(x), wrap(y)) { let c = was.rgb(x, y); if !d(p, wrap(x), wrap(y + 1)) || !d(p, wrap(x + 1), wrap(y)) { lip.at(5) } else { c } } else if d(p, wrap(x), wrap(y - 1)) || d(p, wrap(x - 1), wrap(y)) { hx(0x0A0705) } else { bare.rgb(x, y).scale(0.86) }
        });
    }),
    ("umber_ribs_l", |p| { p.under(hx(UMBER), hx(0x8A7450), |_, x, y| rib(x, y, true)); p.eaten(0.18) }),
    ("umber_ribs_r", |p| { p.under(hx(UMBER), hx(0x8A7450), |_, x, y| rib(x, y, false)); p.eaten(0.18) }),
    ("umber_spine", |p| { p.under(hx(UMBER), hx(0x9A8258), |_, x, y| vertebra(x, y)) }),
    ("umber_tubes", |p| { p.under(hx(UMBER), hx(0x6E5638), hoses) }),
    // ---- the black house
    ("jet", |p| jet(p)),
    ("jet_foot", |p| { jet(p); let r = tones(hx(0x4A3A2A), 1.0); p.over(|p, x, y, c| { let v = climbs(p, x, y, 0.52, 131); if v > 0.7 { r.at(1 + p.fleck(x, y, 4, 0.4)) } else if v > 0.35 { c.mix(r.at(2), 0.55) } else { c } }) }),
    ("jet_hands", |p| { jet(p); p.dragged(71, hx(0x4A140E), false); p.clawed(73, hx(0x6E6A66), 0.25) }),
    ("jet_run", |p| { jet(p); p.weeps(37, 5, (0.45, 1.05), hx(0x5A160E), 0.85) }),
    ("jet_gone", |p| { jet(p); p.fallen_off((16, 16), false, 0.60, hx(0x1C1614)) }),
    ("hide_black", |p| { p.umber(hx(HIDE)); }),
    ("hide_top", |p| { p.umber(hx(HIDE)); p.sooted(0.0, 0.9) }),
    ("hide_ribs_l", |p| p.under(hx(HIDE), hx(0x4E4640), |_, x, y| rib(x, y, true))),
    ("hide_ribs_r", |p| p.under(hx(HIDE), hx(0x4E4640), |_, x, y| rib(x, y, false))),
    ("hide_spine", |p| p.under(hx(HIDE), hx(0x5C5248), |_, x, y| vertebra(x, y))),
    ("hide_tubes", |p| p.under(hx(HIDE), hx(0x443A36), hoses)),
    // ---- what one walks on, and what is seen of it from below
    ("lugs", |p| lugs(p)),
    ("lugs_x", |p| { lugs(p); hauled(p, true, 0x7A7062, 0x0A0807) }),
    ("lugs_z", |p| { lugs(p); hauled(p, false, 0x7A7062, 0x0A0807) }),
    ("lugs_pool", |p| { lugs(p); puddle(p, 0x1C120D) }),
    ("slabs", |p| slabs(p, 0x3C332A)),
    ("slabs_x", |p| { slabs(p, 0x3C332A); hauled(p, true, 0x5A2A1C, 0x24100A) }),
    ("slabs_z", |p| { slabs(p, 0x3C332A); hauled(p, false, 0x5A2A1C, 0x24100A) }),
    ("slabs_pool", |p| { slabs(p, 0x3C332A); puddle(p, 0x2C130D) }),
    ("slabs_black", |p| slabs(p, 0x1E1C1C)),
    ("slabs_black_x", |p| { slabs(p, 0x1E1C1C); hauled(p, true, 0x4A1812, 0x2C0E0A) }),
    ("slabs_black_z", |p| { slabs(p, 0x1E1C1C); hauled(p, false, 0x4A1812, 0x2C0E0A) }),
    ("slabs_black_pool", |p| { slabs(p, 0x1E1C1C); puddle(p, 0x34110C) }),
    ("slag", |p| slag(p, 0.0)),
    ("slag_hot", |p| slag(p, 0.30)),
    ("soffit", |p| soffit(p)),
    ("soffit_ribs", |p| vault_of_ribs(p, 0x4A3A28, 0x8A7650)),
    ("soffit_black", |p| vault_of_ribs(p, 0x201C1C, 0x4E4640)),
    ("burnt", |p| burnt(p, 0.15)),
    ("burnt_run", |p| burnt(p, 0.8)),
    // ---- the columns, from the top of the shaft down
    ("backbone", |p| backbone(p, 0x8E7C58, 0x2A2018, 0.0)),
    ("backbone_old", |p| backbone(p, 0x7A6440, 0x2A1510, 0.45)),
    ("backbone_wet", |p| backbone(p, 0x6A5236, 0x34120E, 1.0)),
    ("backbone_black", |p| backbone(p, 0x36302E, 0x100C0C, 0.0)),
    ("backbone_black_wet", |p| backbone(p, 0x2E2827, 0x300E0B, 0.8)),
    ("marrow", |p| marrow(p, 0x7A6846)),
    ("marrow_black", |p| marrow(p, 0x38322E)),
    // ---- rails, wire, pipes in bandages
    ("railing", |p| railing(p, 0x4A4640)),
    ("railing_black", |p| railing(p, 0x26262A)),
    ("wire", |p| wire(p)),
    ("lagged", |p| lagged(p)),
    ("panes", |p| panes(p, false)),
    ("panes_lit", |p| panes(p, true)),
    ("plate_i", |p| letter(p, 'I', false)),
    ("tube_i", |p| letter(p, 'I', true)),
    ("plate_n", |p| letter(p, 'N', false)),
    ("tube_n", |p| letter(p, 'N', true)),
    ("plate_t", |p| letter(p, 'T', false)),
    ("tube_t", |p| letter(p, 'T', true)),
    ("plate_a", |p| letter(p, 'A', false)),
    ("tube_a", |p| letter(p, 'A', true)),
    ("plate_k", |p| letter(p, 'K', false)),
    ("tube_k", |p| letter(p, 'K', true)),
    ("plate_e", |p| letter(p, 'E', false)),
    ("tube_e", |p| letter(p, 'E', true)),
    ("plate_s", |p| letter(p, 'S', false)),
    ("tube_s", |p| letter(p, 'S', true)),
    ("plate_o", |p| letter(p, 'O', false)),
    ("tube_o", |p| letter(p, 'O', true)),
    ("plate_r", |p| letter(p, 'R', false)),
    ("tube_r", |p| letter(p, 'R', true)),
    ("strips", |p| strips(p, false)),
    ("strips_foot", |p| strips(p, true)),
    ("strips_shut", |p| { strips(p, false); let d = hx(0x060505); for y in 0..32 { for x in 0..32 { if p.c.get(x, y)[3] == 0 { p.c.set(x, y, d); } } } }),
    ("warned", |p| warned(p)),
    ("painted", |p| painted(p, 0x9C8A62, 0.36)),
    ("painted_red", |p| painted(p, 0x6E2014, 0.34)),
    ("bulbs", |p| bulbs(p, 0xE0A860, 0.34)),
    ("bulbs_red", |p| bulbs(p, 0xC23014, 0.22)),
    // ---- what the furniture there is made of by now
    ("charred", |p| charred(p, 0x3A2A1E, 0x6E5236)),
    ("charred_black", |p| charred(p, 0x211C1A, 0x463A32)),
    ("iron_black", |p| p.weeping(hx(0x24211F), (32, 16), 0.42)),
];
