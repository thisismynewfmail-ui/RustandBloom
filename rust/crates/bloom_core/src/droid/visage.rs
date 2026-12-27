//! Faces. The front of an android's head is painted anew whenever what it feels changes, on the same square of 52 by 52
//! texels as anybody else's (`body::face`), and from the same `FaceState`: so whatever makes a person frown makes a
//! porcelain brow come down, a pair of lamps narrow, or a line of text say that it is WORKING.
//!
//! Each class paints its own (`nan::face`, `fem::face`, ...). What they share is here: what a crack looks like, what is
//! behind a face that has come away, what runs out of one that has been hit, and what is on a screen that is dying.

use super::code::Cast;
use super::shell::{age, tints, written, Tints};
use super::{Class, Limb, Soil};
use crate::body::face::{FaceState, FACE};
use crate::color::{Canvas, Ramp, Rgb};
use crate::noise::tile_value;
use crate::rng::hash01;
use std::f32::consts::TAU;

/// The face of one android: everything about it that does not change from one moment to the next.
#[derive(Clone, Debug)]
pub struct Mask {
    pub head: Limb,
    pub cast: Cast,
    /// is it on?
    pub on: bool,
    /// how full it is: 1 as full as it gets .. 0 about to stop
    pub charge: f32,
    /// how bad it is to be it: 0..1
    pub dread: f32,
    pub seed: u64,
}

impl Mask {
    pub fn tints(&self) -> Tints {
        tints(&self.head, &self.head.model().paint)
    }
    pub fn age(&self) -> f32 {
        age(&self.head)
    }
    pub fn h(&self, a: i64, b: i64) -> f32 {
        hash01(self.seed ^ 0xFACE, &[a, b])
    }
}

/// Paint it as it is now.
pub fn paint(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = match m.head.class {
        Class::Basic => super::basic::face(m, st),
        Class::Fembot => super::fem::face(m, st),
        Class::Nandroid => super::nan::face(m, st),
        Class::Labor => super::labor::face(m, st),
        Class::Misc => super::misc::face(m, st),
    };
    if c.w != FACE || c.h != FACE {
        c = Canvas::filled(FACE, FACE, Rgb::BLACK);
    }
    c
}

// -------------------------------------------------------------------- what they have in common

/// Glazed or sprayed: the ground a face is painted on, in broad quiet blocks.
pub fn ground(c: &mut Canvas, m: &Mask, col: Rgb, spread: f32) {
    let ramp = Ramp::new(col, spread, 0.26);
    for y in 0..FACE {
        for x in 0..FACE {
            let (bx, by) = (x / 4, y / 4);
            let edge = ((x - 26).abs() as f32 / 26.0).powi(3);
            let n = tile_value(m.seed ^ 0x61, bx as f32 / 3.1, by as f32 / 3.4, 64) - 0.5;
            let tone = 3.2 + n * 1.1 - 0.7 * edge - 0.7 * ((y - 40).max(0) as f32 / 12.0) + if by == 3 || by == 4 { 0.25 } else { 0.0 } - if y < 5 { 0.7 } else { 0.0 };
            let (a, b) = (ramp.at(tone.floor() as i32), ramp.at(tone.ceil() as i32));
            c.set(x, y, a.lerp(b, if tone.fract() > 0.5 { 0.6 } else { 0.2 }));
        }
    }
}

/// How far a point is out from the middle of a squarish oval: 1 at its edge.
pub fn oval(x: f32, y: f32, rx: f32, ry: f32, p: f32) -> f32 {
    ((x / rx).abs().powf(p) + (y / ry).abs().powf(p)).powf(1.0 / p)
}

/// A line that wanders from one place to another, and forks once.
pub fn crack(c: &mut Canvas, m: &Mask, from: (f32, f32), to: (f32, f32), k: i64, deep: f32) {
    let n = ((to.0 - from.0).hypot(to.1 - from.1)).ceil().max(2.0) as i64;
    let (mut ox, mut oy) = (0.0f32, 0.0f32);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        ox = (ox + (m.h(k, i) - 0.5) * 1.8) * 0.86;
        oy = (oy + (m.h(k + 500, i) - 0.5) * 1.8) * 0.86;
        let (x, y) = ((from.0 + (to.0 - from.0) * t + ox) as i32, (from.1 + (to.1 - from.1) * t + oy) as i32);
        c.over(x, y, Rgb::hex(0x241E1C), 0.86 * deep);
        c.over(x + 1, y, Rgb::hex(0xFFFAF0), 0.22 * deep);
        if i == n * 2 / 5 {
            let a = if m.h(k, 99) < 0.5 { 1.0 } else { -1.0 };
            for j in 1..(n / 3).max(3) {
                c.over(x + (j as f32 * 0.8 * a) as i32, y + (j as f32 * 0.6) as i32, Rgb::hex(0x241E1C), 0.62 * deep);
            }
        }
    }
}

/// What is behind a face: a dark place with bars, cogs and wires in it. `at` says how far inside the hole a texel is, less
/// than nought outside.
pub fn within(c: &mut Canvas, m: &Mask, at: &dyn Fn(f32, f32) -> f32) {
    let t = m.tints();
    for y in 0..FACE {
        for x in 0..FACE {
            let d = at(x as f32 + 0.5, y as f32 + 0.5);
            if d < 0.0 {
                continue;
            }
            let mut col = Rgb::hex(0x141318).lerp(Rgb::hex(0x26242A), tile_value(m.seed ^ 0x71, x as f32 / 5.0, y as f32 / 5.0, 64));
            // two bars and a cross piece, a ribbon of wires, a cog
            if (x % 13 == 4 || x % 13 == 5) && m.h(x as i64 / 13, 7) < 0.8 {
                col = t.joint.scale(if x % 13 == 4 { 0.85 } else { 0.55 });
            }
            if (y % 17 == 9 || y % 17 == 10) && m.h(y as i64 / 17, 8) < 0.7 {
                col = t.joint.scale(if y % 17 == 9 { 0.72 } else { 0.42 });
            }
            let w = ((x as f32 * 0.35).sin() * 2.2 + y as f32) as i32;
            if (w % 19) < 3 {
                col = [Rgb::hex(0x9A3228), Rgb::hex(0x2A528E), Rgb::hex(0xB8923A)][(w % 19).max(0) as usize % 3].scale(0.85);
            }
            for g in 0..3i64 {
                let (gx, gy, r) = (6.0 + 40.0 * m.h(g, 21), 8.0 + 36.0 * m.h(g, 22), 3.0 + 3.0 * m.h(g, 23));
                let (dx, dy) = (x as f32 + 0.5 - gx, y as f32 + 0.5 - gy);
                let (q, a) = (dx.hypot(dy), dy.atan2(dx));
                let tooth = if (a * 8.0 / TAU * 2.0).rem_euclid(2.0) < 1.0 { 1.0 } else { 0.0 };
                if q < r + tooth && q > r * 0.35 {
                    col = Rgb::hex(0x8E7440).scale(if q > r - 0.8 { 1.0 } else { 0.72 });
                }
            }
            if d < 1.0 {
                // the edge that broke, and how thick it is
                col = t.shell.mix(Rgb::hex(0x6E645A), 0.55);
            } else if d < 2.0 {
                col = col.scale(0.45);
            }
            c.set(x, y, col);
        }
    }
}

/// Something dark that runs down from a place, so far.
pub fn run_down(c: &mut Canvas, m: &Mask, x: i32, y: i32, long: i32, col: Rgb, k: i64) {
    for i in 0..long {
        let s = if m.h(k, i as i64 / 4) < 0.3 { 1 } else { 0 };
        c.over(x + s, y + i, col, 0.88);
        if i < long * 2 / 3 {
            c.over(x + s + 1, y + i, col, 0.62);
        }
    }
    c.over(x, y + long, col, 0.6);
}

/// Everything that use and ill use leave on a face, over whatever has been painted: handling, crazing, chips, soot, what
/// has been let into it. A class that has something of its own to say about a broken face says it first.
pub fn wear(c: &mut Canvas, m: &Mask, st: &FaceState, porcelain: bool) {
    let a = m.age();
    let s = m.seed ^ 0x33;
    if a >= 0.6 {
        for y in 0..FACE {
            for x in 0..FACE {
                let n = tile_value(s, x as f32 / 9.0, y as f32 / 8.0, 64);
                let d = (0.02 * a * a + m.head.soil(Soil::Dirt) * 0.4).min(0.7);
                if n < d {
                    c.over(x, y, Rgb::hex(0x6A5A44), 0.08 + 0.02 * a);
                }
                let lane = (y - x / 3).div_euclid(4);
                if (y - x / 3).rem_euclid(4) == 1 && hash01(s, &[lane as i64, x.div_euclid(9) as i64, 3]) < 0.018 * a {
                    c.over(x, y, Rgb::hex(0x8A8076), 0.45);
                }
                let soot = m.head.soil(Soil::Soot);
                if soot > 0.02 && tile_value(s ^ 9, x as f32 / 11.0, y as f32 / 12.0, 64) < 0.1 + 0.7 * soot {
                    c.over(x, y, Rgb::hex(0x17130F), 0.25 + 0.4 * soot);
                }
            }
        }
    }
    // square blots, over everything that has been painted, the eyes too: one can still see what is under them, for a while
    if a >= 0.55 {
        let much = [0.0f32, 0.012, 0.10, 0.27, 0.62, 0.80];
        let i = (a.floor() as usize).min(4);
        let p = much[i] + (much[i + 1] - much[i]) * (a - i as f32);
        for y in 1..FACE - 1 {
            for x in 1..FACE - 1 {
                let n = tile_value(s ^ 0xFA, x as f32 / 17.0, y as f32 / 15.0, 64);
                for (w, h, k, share) in [(4, 3, 21i64, 0.42f32), (5, 4, 22, 0.42), (3, 2, 23, 0.26)] {
                    if super::shell::brick(s, x, y, w, h, k) < (p * (0.3 + 1.4 * n)).min(0.95) * share {
                        let t = super::shell::brick(s ^ 7, x, y, w, h, k);
                        let d = (t * 2.6 + (a - 1.8) * 0.45).clamp(0.0, 3.4) as usize;
                        c.over(x, y, Rgb::hex(super::shell::BARE[d]), (0.40 + 0.30 * t + 0.07 * a).min(0.90));
                    }
                }
            }
        }
    }
    if a >= 1.5 && porcelain {
        let n = 1 + (a - 1.2) as i64;
        for i in 0..n {
            let q = |k: i64| m.h(i * 7 + k, 31);
            let from = if q(1) < 0.5 { (4.0 + 44.0 * q(2), 1.0) } else { (if q(2) < 0.5 { 1.0 } else { 50.0 }, 6.0 + 30.0 * q(3)) };
            let to = (14.0 + 24.0 * q(4), 14.0 + 26.0 * q(5));
            crack(c, m, from, to, 40 + i * 11, 0.65 + 0.12 * a);
        }
    }
    if a >= 1.6 {
        // chips along the edge of the plate
        for i in 0..(2.0 + 5.0 * (a - 1.2)) as i64 {
            let e = m.h(i, 41) * 4.0;
            let p = m.h(i, 42) * 52.0;
            let (x, y) = match e as i32 { 0 => (p, 1.0), 1 => (50.5, p), 2 => (p, 50.5), _ => (1.0, p) };
            let r = 1.0 + 1.8 * m.h(i, 43);
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    if (dx as f32).hypot(dy as f32) < r {
                        c.over(x as i32 + dx, y as i32 + dy, m.tints().primer.scale(0.8), 0.9);
                    }
                }
            }
        }
    }
    for w in 0..m.head.holes.min(4) as i64 {
        let (x, y) = (8.0 + 36.0 * m.h(w, 51), 6.0 + 38.0 * m.h(w, 52));
        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                let d = (dx as f32).hypot(dy as f32);
                if d < 1.6 { c.set(x as i32 + dx, y as i32 + dy, Rgb::hex(0x0C0B0D)) } else if d < 2.6 { c.over(x as i32 + dx, y as i32 + dy, Rgb::hex(0x3A322C), 0.8) }
            }
        }
        crack(c, m, (x, y), (x + 14.0 * (m.h(w, 53) - 0.5), y + 14.0 * (m.h(w, 54) - 0.5)), 300 + w * 9, 0.8);
    }
    // knocked, and what comes out when one is
    for i in 0..2 {
        if st.bruise[i] > 0.05 {
            let cx = if i == 0 { 15.0 } else { 37.0 };
            for y in 14..42 {
                for x in 0..FACE {
                    let d = oval(x as f32 + 0.5 - cx, y as f32 - 27.0, 12.0, 13.0, 2.2);
                    if (0.8..1.15).contains(&d) && hash01(s, &[x as i64 / 2, y as i64 / 2, 9]) < 0.7 {
                        c.over(x, y, Rgb::hex(0x3A3430), 0.45 * st.bruise[i]);
                    }
                }
            }
        }
    }
    let oil = Rgb::hex(0x1A1512);
    if st.nosebleed > 0.05 {
        run_down(c, m, 25, 39, (3.0 + 7.0 * st.nosebleed) as i32, oil, 61);
    }
    if st.mouth_blood > 0.05 {
        run_down(c, m, 29, 45, (2.0 + 6.0 * st.mouth_blood) as i32, oil, 62);
    }
    if st.dirt > 0.05 {
        for k in 0..(st.dirt * 7.0).ceil() as i64 {
            let (x, y) = ((3.0 + 42.0 * m.h(k, 71)) as i32, (16.0 + 32.0 * m.h(k, 72)) as i32);
            for j in 0..3 + (5.0 * m.h(k, 73)) as i32 {
                c.over(x + j, y - j / 3, Rgb::hex(0x4A3C30), 0.36);
                c.over(x + j, y + 1 - j / 3, Rgb::hex(0x4A3C30), 0.24);
            }
        }
    }
}

/// A line of writing on a face, its middle at `x`.
pub fn say(c: &mut Canvas, s: &str, x: i32, y: i32, col: Rgb) {
    let l = super::shell::long(s);
    for dy in 0..5 {
        for dx in 0..l {
            if written(s, dx, dy) {
                c.set(x - l / 2 + dx, y + dy, col);
            }
        }
    }
}

/// A screen: dark glass, lines across it, brighter toward the middle; and if it is old, what old ones do. `lit` is painted
/// onto it by whoever calls, between this and `scan`.
pub fn glass(c: &mut Canvas, m: &Mask, x0: i32, y0: i32, w: i32, h: i32, back: Rgb, round: f32) {
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let (u, v) = ((x - x0) as f32 + 0.5 - w as f32 * 0.5, (y - y0) as f32 + 0.5 - h as f32 * 0.5);
            let d = oval(u, v, w as f32 * 0.5, h as f32 * 0.5, round);
            if d <= 1.0 {
                let k = 1.0 - 0.45 * d * d;
                c.set(x, y, back.scale(k * (0.94 + 0.12 * m.h(x as i64 / 3, y as i64 / 3))));
            }
        }
    }
}
/// And over whatever is on it: every other line darker, a glare in one corner, and the dead columns of a bad one.
pub fn scan(c: &mut Canvas, m: &Mask, st: &FaceState, x0: i32, y0: i32, w: i32, h: i32, glare: bool) {
    let a = m.age();
    for y in y0..y0 + h {
        let torn = a > 2.4 && hash01(m.seed, &[y as i64 / 3, (st.clock * 6.0) as i64]) < 0.06 * (a - 2.0);
        if torn {
            let row: Vec<Rgb> = (x0..x0 + w).map(|x| c.rgb(x, y)).collect();
            let by = (hash01(m.seed, &[y as i64, 5]) * 9.0) as i32 - 4;
            for (i, _) in row.iter().enumerate() {
                c.set(x0 + i as i32, y, row[(i as i32 + by).rem_euclid(w) as usize]);
            }
        }
        for x in x0..x0 + w {
            if (y - y0) % 2 == 1 {
                let q = c.rgb(x, y);
                c.set(x, y, q.scale(0.80));
            }
            if a > 1.8 && m.h(x as i64, 81) < 0.012 * (a - 1.5) {
                c.over(x, y, Rgb::hex(0x0A0A0C), 0.85);
            }
            if glare && (x - x0) < w / 3 && (y - y0) < h / 3 && (x - x0 + (y - y0) * 2 - w / 6).abs() < 2 {
                c.over(x, y, Rgb::hex(0xE8F2FF), 0.28);
            }
        }
    }
}

/// Eight lamps' worth of what it is thinking, for whoever has no other face: how far open its eyes are (0..1), how they
/// slant (-1 sad .. 1 angry) and which way they look.
pub fn mien(st: &FaceState) -> (f32, f32, [f32; 2]) {
    let lid = ((st.lid[0] + st.lid[1]) * 0.5).clamp(0.0, 1.25);
    let squint = (st.squint[0] + st.squint[1]) * 0.5;
    let slant = ((st.furrow[0] + st.furrow[1]) * 0.5).clamp(-1.0, 1.0);
    ((lid * (1.0 - 0.45 * squint)).clamp(0.0, 1.25), slant, [(st.gaze[0][0] + st.gaze[1][0]) * 0.5, (st.gaze[0][1] + st.gaze[1][1]) * 0.5])
}

#[cfg(test)]
mod tests {
    use super::super::{book, founder, Seat};
    use super::*;
    use crate::rng::Rng;

    /// Every face of every model in every state is a face: the right size, no holes in it, and it changes with what is felt.
    #[test]
    fn every_face_can_be_read() {
        let mut r = Rng::new(4);
        for c in Class::ALL {
            for (i, model) in book::models(c).iter().enumerate() {
                for grade in [5u8, 3, 1] {
                    let m = Mask { head: Limb { grade, ..Limb::new(c, i as u8, Seat::Head, 40 + i as u32) }, cast: Cast::of(&founder(c, &mut r)), on: true, charge: 0.9, dread: 0.0, seed: 9 };
                    let calm = FaceState::default();
                    let glad = FaceState { smile: 0.9, open: 0.8, lid: [1.1; 2], wide: 0.7, ..calm };
                    let woe = FaceState { smile: -0.9, lid: [0.35; 2], furrow: [-1.0; 2], tears: 0.9, ..calm };
                    let shut = FaceState { lid: [0.0; 2], ..calm };
                    let p = |s: &FaceState| paint(&m, s);
                    let base = p(&calm);
                    assert!(base.w == FACE && base.h == FACE && base.px.iter().all(|q| q[3] > 0), "{}", model.id);
                    let diff = |a: &Canvas, b: &Canvas| a.px.iter().zip(&b.px).filter(|(a, b)| a != b).count();
                    // (whoever was built with nothing on its face shows little, but not nothing)
                    let least = if grade == 1 { 3 } else { 6 };
                    for (what, s) in [("glad", glad), ("in tears", woe), ("shut", shut)] {
                        assert!(diff(&base, &p(&s)) >= least, "{} grade {grade}: nobody can tell it is {what}: {}", model.id, diff(&base, &p(&s)));
                    }
                    let off = paint(&Mask { on: false, ..m.clone() }, &calm);
                    assert!(diff(&base, &off) >= least, "{}: on or off?", model.id);
                }
            }
        }
    }
}
