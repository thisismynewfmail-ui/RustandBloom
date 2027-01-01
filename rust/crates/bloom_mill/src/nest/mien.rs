//! The faces of cuckoos, painted anew whenever what they feel, look at or say changes: a square of 52 by 52 with nothing on it but what is not skin, laid over the front of the skull (`cuckoo::Patch`).
//!
//! What they show is not what people show. A lid that comes down halfway means that one of them is thinking; the more eyes are open the less they like it. But they blink, look at whoever they speak
//! to, and shut their eyes when they are hurt, and that is what makes it hard to go on being afraid of nothing but an animal.

use super::cuckoo::Caste;
use super::flesh::roll;
use super::stuff as N;
use crate::paint::{shine, Ramp, Rgba, HOLE};

/// How many squares a face is wide and high.
pub const FACE: i32 = 52;

/// What there is to be seen on a face just now, in the terms that everybody's face is moved in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mien {
    /// where each eye looks, -1 .. 1: to the right of whoever stands before it, and up
    pub gaze: [[f32; 2]; 2],
    /// 0 shut, 1 as usual, above that wide
    pub lid: [f32; 2],
    pub squint: [f32; 2],
    /// -1 worried .. 1 angry
    pub furrow: f32,
    pub open: f32,
    pub teeth: f32,
    pub pupil: f32,
    /// 1 there is somebody in there .. 0 there is not
    pub life: f32,
    pub clock: f32,
}
impl Default for Mien {
    fn default() -> Mien {
        Mien { gaze: [[0.0; 2]; 2], lid: [1.0; 2], squint: [0.0; 2], furrow: 0.0, open: 0.0, teeth: 0.0, pupil: 1.0, life: 1.0, clock: 0.0 }
    }
}

struct Page {
    px: Vec<Rgba>,
}
fn col(c: u32) -> Rgba {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}
impl Page {
    fn put(&mut self, x: i32, y: i32, c: Rgba) {
        if (0..FACE).contains(&x) && (0..FACE).contains(&y) { self.px[(y * FACE + x) as usize] = c }
    }
    fn lit(&mut self, x: i32, y: i32, r: &Ramp, i: usize, glow: f32) {
        let mut c = col(r[i.min(5)]);
        c[3] = shine(glow);
        self.put(x, y, c);
    }
    /// All the squares of an oval that is turned a little: how far out each is, 0 .. 1, and where in it.
    fn oval(&mut self, c: [f32; 2], r: [f32; 2], tilt: f32, mut f: impl FnMut(&mut Page, i32, i32, f32, f32, f32)) {
        let (s, k) = tilt.sin_cos();
        let m = r[0].max(r[1]).ceil() as i32 + 2;
        for y in c[1] as i32 - m..=c[1] as i32 + m {
            for x in c[0] as i32 - m..=c[0] as i32 + m {
                let (dx, dy) = (x as f32 + 0.5 - c[0], y as f32 + 0.5 - c[1]);
                let (u, w) = ((dx * k + dy * s) / r[0], (dy * k - dx * s) / r[1]);
                f(self, x, y, u.hypot(w), u, w);
            }
        }
    }
}

/// What an eye looks like and which way it has got to.
struct Eye<'a> {
    at: [f32; 2],
    r: [f32; 2],
    tilt: f32,
    light: &'a Ramp,
    /// what the skin round it is, dark to light
    skin: &'a Ramp,
    /// 0 no pupil, 1 round, 2 a slit that stands up, 3 one that lies
    pupil: u8,
    glow: f32,
}
fn eye(p: &mut Page, e: &Eye, m: &Mien, side: usize) {
    let lid = (m.lid[side] * (1.0 - 0.45 * m.squint[side])).clamp(0.0, 1.35);
    let g = m.gaze[side];
    let (gx, gy) = (g[0] * 0.42, -g[1] * 0.42);
    let alive = m.life.clamp(0.0, 1.0);
    p.oval(e.at, e.r, e.tilt, |p, x, y, d, u, w| {
        if d > 1.42 { return }
        if d > 1.0 {
            // the hollow it lies in: darkest close to it
            p.put(x, y, col(e.skin[if d < 1.2 { 0 } else { 1 }]));
            return;
        }
        // the upper lid comes down over it, and meets the lower one below the middle
        let top = -1.0 + (1.0 - lid.min(1.15) / 1.15) * 1.5 + 0.10 * u * u;
        let low = 1.0 - m.squint[side] * 0.55;
        if w < top || w > low {
            let edge = (w - top).abs() < 0.24;
            p.put(x, y, col(e.skin[if edge { 1 } else if w < -0.45 { 4 } else { 3 }]));
            return;
        }
        let q = (u - gx).hypot(w - gy);
        let hole = match e.pupil { 1 => q < 0.30 * m.pupil.clamp(0.5, 1.6), 2 => (u - gx).abs() < 0.13 * m.pupil.clamp(0.4, 2.0) && (w - gy).abs() < 0.86, 3 => (w - gy).abs() < 0.15 * m.pupil.clamp(0.4, 2.0) && (u - gx).abs() < 0.86, _ => false };
        if hole { p.put(x, y, [10, 6, 8, 255]); return }
        let i = if q < 0.42 { 4 } else if q < 0.70 { 3 } else { 2 };
        // (brightest round the hole in it, and a square of white above that)
        if (u + 0.36).abs() < 0.17 && (w + 0.42).abs() < 0.22 && alive > 0.5 { p.lit(x, y, e.light, 5, e.glow); return }
        if alive > 0.05 { p.lit(x, y, e.light, i, e.glow * alive * (1.0 - 0.45 * q.min(1.0))) } else { p.put(x, y, col(e.light[1])) }
    });
}

const PALE: Ramp = [0x2C2126, 0x4A3A3F, 0x6E5B5B, 0x917C77, 0xB3A097, 0xD3C5B9];
const DARK: Ramp = [0x060607, 0x0E1012, 0x191E21, 0x262E32, 0x37434A, 0x52646C];
const EARTH: Ramp = [0x100B0A, 0x1E1613, 0x31241F, 0x493730, 0x665046, 0x8B7263];
const GREENISH: Ramp = [0x20261F, 0x37402F, 0x545F4A, 0x737F67, 0x949F85, 0xB6BFA6];
const MILK: Ramp = [0x4C5A66, 0x7488A0, 0xA2B6C6, 0xCADAE2, 0xEAF2F4, 0xFFFFFF];

/// A face as it is just now.
pub fn paint(c: Caste, seed: u32, m: &Mien) -> Vec<Rgba> {
    let mut p = Page { px: vec![HOLE; (FACE * FACE) as usize] };
    let h = |k: i64| roll(seed as u64 ^ 0xFACE_C0C0, k, c as i64);
    let two = |p: &mut Page, x: f32, y: f32, r: [f32; 2], tilt: f32, light: &Ramp, skin: &Ramp, pupil: u8, glow: f32| {
        // (the picture's left is their right, and that is the second of a pair)
        eye(p, &Eye { at: [26.0 - x, y], r, tilt: tilt + m.furrow * 0.16, light, skin, pupil, glow }, m, 1);
        eye(p, &Eye { at: [26.0 + x, y], r, tilt: -tilt - m.furrow * 0.16, light, skin, pupil, glow }, m, 0);
    };
    let (green, red, rune, teal, amber) = (&N::SLIT.ramp, &N::GLARE.ramp, &N::RUNE.ramp, &N::HOLD.ramp, &crate::stuff::LAMP_AMBER.ramp);
    match c {
        Caste::Skimmer => {
            two(&mut p, 12.5, 25.0, [8.5, 5.6], 0.42, green, &DARK, 2, 1.0);
            two(&mut p, 7.5, 13.0, [4.0, 3.4], 0.25, green, &DARK, 1, 0.9);
            two(&mut p, 17.5, 11.0, [2.8, 2.6], 0.2, green, &DARK, 0, 0.8);
            // two holes that breathe, and a mouth no larger than a coin
            for s in [-1, 1] { for y in 36..39 { p.put(26 + s * 3, y, col(DARK[0])); p.put(26 + s * 4, y, col(DARK[0])); } }
            let o = 1.0 + m.open * 4.0;
            p.oval([26.0, 45.0], [4.5, o], 0.0, |p, x, y, d, _, _| if d < 1.0 { p.put(x, y, [16, 6, 8, 255]) } else if d < 1.5 { p.put(x, y, col(DARK[3])) });
        }
        Caste::Caller => {
            // hollows where eyes will go; something is at the bottom of them
            for (s, side) in [(-1.0f32, 1usize), (1.0, 0)] {
                let at = [26.0 + s * 11.0, 22.5];
                p.oval(at, [7.5, 6.0], s * -0.10, |p, x, y, d, _, w| if d < 1.0 { p.put(x, y, col(PALE[if d < 0.55 { 0 } else if w < 0.0 { 1 } else { 2 }])) });
                let (gx, gy) = (m.gaze[side][0] * 3.0, -m.gaze[side][1] * 2.4);
                if m.lid[side] > 0.25 && m.life > 0.3 { p.oval([at[0] + gx, at[1] + gy], [1.5 + 0.5 * m.pupil, 1.5], 0.0, |p, x, y, d, _, _| if d < 1.0 { p.lit(x, y, red, 4, 1.0) }); }
            }
            // no more of a nose than a fold; and a mouth that has been sewn up, and not well
            for y in 27..35 { p.put(26 + ((y > 31) as i32), y, col(PALE[2])); p.put(25, y, col(PALE[4])); }
            let o = (m.open * 5.0).round() as i32;
            for x in 14..39 {
                let sag = (((x - 26) as f32 / 12.0).powi(2) * 1.6) as i32;
                for y in 0..=o { p.put(x, 41 - sag + y, [18, 8, 10, 255]); }
                if (x + (h(3) * 3.0) as i32) % 4 == 0 { for y in -2..=o + 2 { p.put(x, 41 - sag + y, col(0x1A1412)); } }
            }
        }
        Caste::Drover => {
            for (i, x) in [7.0f32, 18.5].into_iter().enumerate() { two(&mut p, x, 20.0 - 2.0 * i as f32, [4.4 - 0.5 * i as f32, 4.0 - 0.4 * i as f32], 0.18, amber, &EARTH, 3, 1.0); }
            // slats that something hot comes out between
            for i in 0..5 {
                let (y, w) = (33 + i * 3, 13 - i);
                for x in 26 - w..=26 + w { p.put(x, y, col(EARTH[0])); p.put(x, y + 1, col(if (x + i) % 5 == 0 { EARTH[4] } else { EARTH[3] })); if m.open > 0.12 && (x - 26).abs() < w - 2 { p.lit(x, y, amber, 1 + (m.open * 2.0) as usize, m.open * 0.8); } }
            }
        }
        Caste::Ferrier => {
            // one pane, and what it tells whoever is behind it
            p.oval([26.0, 26.0], [25.5, 25.0], 0.0, |p, x, y, d, u, w| if d < 1.0 { p.put(x, y, col([0x0A1213, 0x0D181A, 0x122226, 0x1A3238][(((u * 0.5 - w) * 1.6 + 1.6) as usize).min(3)])) });
            let shut = (1.0 - (m.lid[0] + m.lid[1]) * 0.5).clamp(0.0, 1.0);
            for (s, side) in [(-1.0f32, 1usize), (1.0, 0)] {
                let at = [26.0 + s * 10.5 + m.gaze[side][0] * 3.5, 24.0 - m.gaze[side][1] * 3.0];
                let r = 7.0 * (1.0 - 0.25 * m.squint[side]);
                p.oval(at, [r, (r * (1.0 - shut)).max(0.8)], 0.0, |p, x, y, d, u, _| if m.life > 0.1 && d < 1.0 && d > 0.62 { p.lit(x, y, teal, 3, 0.9) } else if m.life > 0.1 && d < 0.22 { p.lit(x, y, teal, 5, 1.0) } else if d < 0.62 && (u * 8.0) as i32 % 3 == 0 && m.life > 0.1 { p.lit(x, y, teal, 1, 0.4) });
            }
            for i in 0..7 { let w = 2 + (roll(seed as u64, i, (m.clock * 1.4) as i64) * 9.0) as i32; for x in 0..w { if m.life > 0.1 { p.lit(18 + x, 37 + i as i32 * 2, teal, 2, 0.6); } } }
            if m.open > 0.05 { for x in 14..38 { let a = ((x as f32 * 0.9 + m.clock * 9.0).sin() * m.open * 3.0) as i32; p.lit(x, 35 + a, teal, 4, 0.9); } }
        }
        Caste::Teller => {
            two(&mut p, 9.0, 27.0, [5.0, 4.4], 0.0, amber, &EARTH, 1, 0.9);
            eye(&mut p, &Eye { at: [26.0, 14.0], r: [4.2, 4.2], tilt: 0.0, light: amber, skin: &EARTH, pupil: 3, glow: 0.8 }, m, 0);
            // lines from having read everything twice
            for i in 0..5i32 { let y = 35 + i * 3; for x in 8..44i32 { if (x * 7 + i * 5) % 11 < 8 && ((x - 26).abs() > 9 || i < 2) { p.put(x, y + ((x - 26).abs() / 9), col(EARTH[2])); } } }
        }
        Caste::Wright => {
            // a man's face, if one had only been told of them. The eyes have turned up, and there is nothing in them
            for (s, side) in [(-1.0f32, 1usize), (1.0, 0)] {
                let at = [26.0 + s * 10.5, 22.0];
                p.oval(at, [8.0, 6.6], s * 0.12, |p, x, y, d, _, w| if d < 1.0 { p.put(x, y, col(PALE[if d < 0.80 { 0 } else if w < 0.0 { 1 } else { 2 }])) });
                let mut n = *m;
                n.gaze[side][1] = (m.gaze[side][1] * 0.6 + 0.45).min(1.0);
                eye(&mut p, &Eye { at, r: [5.0, 3.7], tilt: s * 0.08, light: &MILK, skin: &PALE, pupil: 0, glow: 0.28 }, &n, side);
                for i in 0..4 { p.put(at[0] as i32 + s as i32 * (3 + i), at[1] as i32 + 8 + i / 2, col(PALE[1])); }
            }
            for y in 28..34 { p.put(24, y, col(PALE[5])); }
            for s in [-1, 1] { for y in 33..36 { p.put(26 + s * 2, y, [20, 10, 12, 255]); } }
            let o = 1 + (m.open * 7.0) as i32;
            for x in 16..37 {
                let e = ((x - 26) as f32 / 10.5).powi(2);
                let y0 = 41 - (e * 1.4) as i32;
                for y in 0..=o { let hole = y > 0 && y < o; p.put(x, y0 + y, if !hole { col(PALE[0]) } else if (y == 1 || y == o - 1) && x % 2 == 0 { col(0xC8B890) } else { [22, 9, 11, 255] }); }
            }
            // a seam that has been opened and shut again
            let sx = 12 + (h(1) * 26.0) as i32;
            for y in 2..14 { p.put(sx + (y / 5), y, col(PALE[1])); if y % 3 == 0 { for x in -2..=2 { p.put(sx + y / 5 + x, y, col(0x201818)); } } }
        }
        Caste::Tender => {
            two(&mut p, 11.5, 22.0, [8.6, 7.0], -0.14, green, &GREENISH, 1, 0.62);
            for s in [-1, 1] { for i in 0..5 { p.put(26 + s * (6 + i * 3), 33 + (i / 2), col(GREENISH[1])); } }
        }
        Caste::Warder => {
            two(&mut p, 13.0, 24.0, [9.0, 11.0], 0.44, red, &EARTH, 0, 1.0);
        }
        Caste::Proctor => {
            // one line of light from the brow to the chin. It opens
            let wide = 1.0 + 2.6 * m.open + 0.8 * m.furrow.max(0.0);
            for y in 3..50 {
                let e = 1.0 - ((y as f32 - 26.0) / 24.0).powi(2);
                let w = (wide * e.max(0.0).sqrt()).max(0.4);
                for x in 20..33 { let d = (x as f32 + 0.5 - 26.0).abs(); if d < w { if m.life > 0.1 { p.lit(x, y, rune, if d < w * 0.5 { 5 } else { 3 }, 1.0 * m.life) } else { p.put(x, y, col(DARK[0])) } } else if d < w + 1.4 { p.put(x, y, col(DARK[0])); } }
            }
            two(&mut p, 11.0, 20.0, [6.4, 2.6], 0.30, rune, &DARK, 1, 0.9);
            // and what comes off that line to either side
            for i in 0..5 {
                let y = 29 + i * 4;
                let n = 3 + (h(20 + i as i64) * 7.0) as i32;
                for s in [-1, 1] { for x in 0..n { if m.life > 0.1 { p.lit(26 + s * (4 + x) - (s < 0) as i32, y + x / 3, rune, 2, 0.55 * m.life) } } }
            }
        }
    }
    p.px
}
