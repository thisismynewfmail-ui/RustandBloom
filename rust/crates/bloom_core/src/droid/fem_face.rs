//! Fembots' faces: the plate, which is a low relief cut in facets, and what is painted on it.
//!
//! A nandroid's face is a doll's. This is a woman's, or was copied from one by people who had been told how they go: small
//! eyes with a lit ring let into black, brows and a mouth put on with a brush, and a seam from either temple round the jaw to
//! show where the front of it comes off. No two models have the same ring, brow, mouth or make-up. Each of those is a little
//! map here, a letter to a texel, and is bent, lifted, shut and lit by whatever `FaceState` says.

use super::kit::*;
use super::shell;
use super::visage::{self, Mask};
use crate::body::face::{FaceState, Glint, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::GLOW;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use glam::{Vec2, Vec3};

/// What sort of bones there would be under it, all about an ordinary one's 1, or 0 for what is added to it.
#[derive(Clone, Copy, Debug)]
pub struct Bones {
    /// how wide it is at the temples, at the jaw and at the chin
    pub brow: f32,
    pub jaw: f32,
    pub chin: f32,
    /// how far the nose stands out, and how wide it is
    pub nose: f32,
    pub wing: f32,
    /// cheekbones, lips and the ridge over the eyes, in thirteenths of the head
    pub cheek: f32,
    pub lips: f32,
    pub ridge: f32,
}
pub const BONES: Bones = Bones { brow: 1.0, jaw: 1.0, chin: 1.0, nose: 1.0, wing: 1.0, cheek: 0.0, lips: 0.0, ridge: 0.0 };

/// What there is where an eye is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    /// a lit ring, drawn as a map
    Ring,
    /// the same on her right; on her left the lens of a camera, that stands out from the plate
    Lens,
    /// nine lamps, three by three: which of them are lit is all the look she has
    Nine,
}

/// How her eyes are made. Everything is in texels of the face, `up` and `low` how far the opening goes above and below the
/// middle of it at five places from the inner corner to the outer.
#[derive(Clone, Copy, Debug)]
pub struct Eyes {
    pub sight: Sight,
    /// from the middle of the face, from the top of it, and half as wide as they are
    pub at: [f32; 3],
    pub up: [f32; 5],
    pub low: [f32; 5],
    /// the lit part: `R` ring, `r` the same less bright, `m` what is between, `C` the middle, `c` less bright, `w` what
    /// goes with the middle when it is dark and is only between when it is not, `h` a light on the glass, `b` black
    pub map: &'static [&'static str],
    pub ring: u32,
    pub core: u32,
    /// what it is let into, and what is laid on the lid over it
    pub rim: u32,
    pub shade: Option<u32>,
    /// how far out the painted corner goes, how many lashes, and whether there is a line under it as well
    pub wing: u8,
    pub lash: u8,
    pub under: bool,
}
pub const EYES: Eyes = Eyes {
    sight: Sight::Ring, at: [10.5, 22.0, 7.4], up: [0.6, 3.6, 4.2, 4.0, 1.9], low: [0.6, 2.8, 3.8, 3.0, -1.0], map: RING, ring: 0xF0A05C, core: 0xFFF6DC, rim: 0x222328, shade: None, wing: 2, lash: 0, under: true,
};
/// The one in the pictures: a square ring with a light behind it.
pub const RING: &[&str] = &[" RRRRh ", "RRRRRRR", "RhhmmRR", "RhCCwmR", "RmCCwmR", "RRmmhRR", " RRRRR "];

/// What she does when she is not asked to do anything.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    pub skin: u32,
    pub bones: Bones,
    pub eyes: Eyes,
    /// from the inner end to the outer: `X` a hair of it, `x` a thinner one; and how far over the eye it is
    pub brow: &'static [&'static str],
    pub over: f32,
    pub hair: u32,
    /// `U` the upper lip, `L` the line between, `l` the lower, `h` the light on it, `d` the corners
    pub lips: &'static [&'static str],
    /// upper, lower, and where the line is
    pub rouge: [u32; 2],
    pub mouth: f32,
    /// the lamps behind her cheeks: a map of them, their colour, and where the middle of one is
    pub lamps: &'static [&'static str],
    pub flush: u32,
    pub cheek: [f32; 2],
    /// the lines it comes apart along, those of one side: the other is the same
    pub seams: &'static [&'static [(f32, f32)]],
    /// what those lines are filled with, when it is not only dirt
    pub line: Option<u32>,
    /// how far open her eyes are when nothing is going on, how high the corners of her mouth are, and how far it is open
    pub lid: f32,
    pub smile: f32,
    pub apart: f32,
    /// how far her left eye is out of its place, and how far the colours were out when they were printed on
    pub askew: [f32; 2],
    pub slip: [f32; 2],
    /// what is hers and nobody else's: called before the features are painted (0) and after them (1)
    pub mark: fn(&mut Canvas, &Mask, &FaceState, u8),
}
pub fn plain(_: &mut Canvas, _: &Mask, _: &FaceState, _: u8) {}
pub const LOOKS: Looks = Looks {
    skin: 0xD9C6BA, bones: BONES, eyes: EYES, brow: BROW, over: 11.0, hair: 0x523E3C, lips: LIPS, rouge: [0x743D3F, 0x98534F], mouth: 41.5, lamps: LAMPS, flush: 0xC87870, cheek: [18.5, 34.5], seams: ROUND_THE_JAW, line: None, lid: 1.0, smile: 0.0, apart: 0.0, askew: [0.0; 2], slip: [0.0; 2], mark: plain,
};
pub const BROW: &[&str] = &["......XXXX....", "XXX.XXXXXXX...", "XXx.X.....XXx.", "XX...........x"];
pub const LIPS: &[&str] = &[" UUUU.UUUU ", "dUUUUUUUUUd", " LLLLLLLLL ", "  lllllhl  ", "   lllll   "];
pub const LAMPS: &[&str] = &[" ooo ", "ooooo", "ooooo", " ooo "];
/// From the temple down, round under the cheek, and to the bolt at the chin.
pub const ROUND_THE_JAW: &[&[(f32, f32)]] = &[&[(3.0, 9.0), (3.0, 26.0), (4.0, 33.0), (7.0, 42.0), (13.5, 48.5)]];

// ---------------------------------------------------------------- the plate

/// Where a texel of the face is on the head: right, and up from the chin, in thirteenths of it.
pub fn on(u: f32, v: f32) -> (f32, f32) {
    ((26.0 - u) * 0.25, 11.9 - v * 11.6 / 52.0)
}
/// Rows of the relief: how far down the picture, how far out its edge is and how far back that edge lies.
const ROWS: [(f32, f32, f32); 10] = [(0.0, 5.90, -4.60), (8.0, 6.28, -4.75), (14.0, 6.40, -4.85), (18.5, 6.44, -4.90), (27.0, 6.42, -4.90), (35.0, 6.32, -4.90), (37.5, 6.24, -4.88), (41.5, 5.92, -4.85), (46.0, 5.16, -4.85), (51.2, 4.02, -4.95)];
/// How far each place stands out from the plane of it: the middle, beside the nose, the eye, the outside of the cheek.
const RELIEF: [[f32; 4]; 10] = [
    [-0.20, -0.22, -0.36, -0.90], [0.18, 0.16, 0.06, -0.50], [0.30, 0.30, 0.22, -0.36], [0.16, -0.02, -0.08, -0.40], [0.62, 0.06, 0.04, -0.26],
    [1.30, 0.40, 0.20, -0.22], [0.32, 0.28, 0.18, -0.28], [0.54, 0.46, 0.12, -0.46], [0.22, 0.20, 0.00, -0.62], [0.40, 0.36, 0.00, -0.72],
];
const PLANE: f32 = -6.55;

/// How far out the edge of the plate is at a row of the picture, in thirteenths.
pub fn edge(b: &Bones, v: f32) -> (f32, f32) {
    let i = ROWS.windows(2).position(|w| v <= w[1].0).unwrap_or(ROWS.len() - 2);
    let ((a, x0, z0), (c, x1, z1)) = (ROWS[i], ROWS[i + 1]);
    let t = ((v - a) / (c - a)).clamp(0.0, 1.0);
    let k = |v: f32| if v < 27.0 { b.brow } else if v < 41.5 { b.brow + (b.jaw - b.brow) * (v - 27.0) / 14.5 } else { b.jaw + (b.chin - b.jaw) * ((v - 41.5) / 9.7).min(1.0) };
    ((x0 + (x1 - x0) * t) * k(v), z0 + (z1 - z0) * t)
}

/// The front of her: facets, with the picture laid on them as if it had been thrown there from in front.
pub fn plate(k: &mut Kit, b: &Bones) {
    let w = W::one(B::Head);
    let at = |i: usize, j: usize| -> ([f32; 3], Vec2) {
        // j: 0 their right edge .. 4 the middle .. 8 their left
        let (v, ..) = ROWS[i];
        let (ex, ez) = edge(b, v);
        let (s, n) = (if j < 4 { 1.0f32 } else { -1.0 }, (j as i32 - 4).unsigned_abs() as usize);
        let x = match n { 0 => 0.0, 1 => 0.84 * if i == 5 { b.wing } else { 1.0 }, 2 => 2.75f32.min(ex * 0.60), 3 => (ex - 1.35).max(ex * 0.76), _ => ex };
        let mut f = if n < 4 { RELIEF[i][n] } else { 0.0 };
        f += match (i, n) {
            (4 | 5, 0) => (b.nose - 1.0) * if i == 5 { 1.05 } else { 0.62 },
            (4 | 5, 2 | 3) => b.cheek * if n == 3 { 1.0 } else { 0.6 },
            (7, 0 | 1) => b.lips,
            (2, _) => b.ridge,
            _ => 0.0,
        };
        let z = if n < 4 { PLANE - f } else { ez };
        let (_, y) = on(0.0, v);
        ([x * s, y, z], Vec2::new((26.0 - x * s * 4.0).clamp(0.4, 51.6), v.clamp(0.4, 51.6)))
    };
    let mk = |k: &Kit, q: ([f32; 3], Vec2)| V { p: k.head(q.0[0], q.0[1], q.0[2]), uv: q.1, w, c: WHITE };
    for i in 0..ROWS.len() - 1 {
        for j in 0..8 {
            let v = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)].map(|q| mk(k, q));
            k.f.quad(v[0], v[1], v[2], v[3]);
        }
    }
    // and how thick it is, all round: the picture is black there
    let rim: Vec<([f32; 3], Vec2)> = (0..ROWS.len()).map(|i| at(i, 0)).chain((1..8).map(|j| at(ROWS.len() - 1, j))).chain((0..ROWS.len()).rev().map(|i| at(i, 8))).collect();
    for q in rim.windows(2) {
        let back = |q: &([f32; 3], Vec2)| ([q.0[0] * 0.99, q.0[1] + 0.05, q.0[2] + 1.0], Vec2::new(1.0, 51.5));
        let front = |q: &([f32; 3], Vec2)| (q.0, Vec2::new(1.0, 50.8));
        let v = [front(&q[0]), back(&q[0]), back(&q[1]), front(&q[1])].map(|q| mk(k, q));
        k.f.quad(v[0], v[1], v[2], v[3]);
    }
}

/// What one sees of her from below: the underside of her jaw, from the edge of the plate back to the skull.
pub fn chin(k: &mut Kit, b: &Bones) {
    let w = W::one(B::Head);
    let i = ROWS.len() - 1;
    let (ex, ez) = edge(b, ROWS[i].0);
    let (_, y) = on(0.0, ROWS[i].0);
    let p: Vec<(Vec3, Vec3)> = (0..=8).map(|j| {
        let (s, n) = (if j < 4 { 1.0f32 } else { -1.0 }, (j as i32 - 4).unsigned_abs() as usize);
        let x = match n { 0 => 0.0, 1 => 0.84, 2 => 2.75f32.min(ex * 0.60), 3 => (ex - 1.35).max(ex * 0.76), _ => ex };
        let z = if n < 4 { PLANE - RELIEF[i][n] } else { ez };
        (k.head(x * s, y + 0.04, z + 0.10), k.head(x * s, 0.12, ez + 0.15))
    }).collect();
    let uv = k.dab(Dab::ShellDark);
    for v in p.windows(2) {
        k.flat([v[0].0, v[1].0, v[1].1, v[0].1], [uv + Vec2::new(0.5, 0.5), uv + Vec2::new(3.0, 0.5), uv + Vec2::new(3.0, 4.0), uv + Vec2::new(0.5, 4.0)], Vec3::NEG_Y, w, WHITE);
    }
}

// ---------------------------------------------------------------- the picture

/// The letters of a map, and what each of them has come out as.
fn at(m: &[&str], x: i32, y: i32) -> u8 {
    if x < 0 || y < 0 { return b' ' }
    m.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)).copied().unwrap_or(b' ')
}

/// What is lit from behind is written down as it is painted, and made to shine when everything else is done: whatever has
/// got on it in the meantime does not.
pub struct Lamps(Vec<(i32, i32, Rgb)>);
impl Lamps {
    fn put(&mut self, c: &mut Canvas, x: i32, y: i32, col: Rgb) {
        c.set(x, y, col);
        self.0.push((x, y, col));
    }
    fn shine(self, c: &mut Canvas) {
        for (x, y, col) in self.0 {
            let p = c.get(x, y);
            if p[0].abs_diff(col.0) as u32 + p[1].abs_diff(col.1) as u32 + (p[2].abs_diff(col.2) as u32) < 40 {
                c.put(x, y, [p[0], p[1], p[2], GLOW]);
            }
        }
    }
}

/// Along five places, smoothly.
fn curve(v: &[f32; 5], u: f32) -> f32 {
    let x = ((u + 1.0) * 2.0).clamp(0.0, 4.0);
    let i = (x as usize).min(3);
    let f = x - i as f32;
    let g = |j: i32| v[j.clamp(0, 4) as usize];
    let (a, b, c, d) = (g(i as i32 - 1), g(i as i32), g(i as i32 + 1), g(i as i32 + 2));
    ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * f * f + (b * 3.0 - a - c * 3.0 + d) * f * f * f) * 0.5
}

/// A thin line through some places.
pub fn trace(c: &mut Canvas, p: &[(f32, f32)], mirror: bool, col: Rgb, k: f32) {
    for w in p.windows(2) {
        let n = ((w[1].0 - w[0].0).abs().max((w[1].1 - w[0].1).abs())).ceil().max(1.0) as i32;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (x, y) = ((w[0].0 + (w[1].0 - w[0].0) * t) as i32, (w[0].1 + (w[1].1 - w[0].1) * t) as i32);
            c.over(if mirror { 51 - x } else { x }, y, col, k);
        }
    }
}

pub fn paint(l: &Looks, m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let old = m.age();
    let base = Rgb::hex(l.skin);
    let t = m.tints();
    // (a head that has been sprayed has had its face sprayed with it)
    let base = if m.head.coat > 0 { base.mix(t.shell, 0.62) } else { base };
    let skin = { let [li, a, b] = base.lab(); let q = m.cast.warm.clamp(-2.0, 2.0); Rgb::from_lab([li - 0.006 * old, a * (1.0 - 0.05 * old), b + 0.0025 * q + 0.002 * old]) };
    ground(&mut c, m, l, skin);
    (l.mark)(&mut c, m, st, 0);
    let mut lit = Lamps(vec![]);
    flush(&mut c, &mut lit, m, l, st);
    nose(&mut c, l, skin);
    for i in 0..2 {
        eye(&mut c, &mut lit, m, l, st, i, skin);
        brow(&mut c, l, st, i);
    }
    mouth(&mut c, m, l, st, skin);
    seams(&mut c, l, skin);
    if m.on { leak(&mut c, &mut lit, m, l, st) }
    (l.mark)(&mut c, m, st, 1);
    visage::wear(&mut c, m, st, false);
    gasket(&mut c, l, skin);
    broken(&mut c, &mut lit, m, l, st);
    lit.shine(&mut c);
    c
}

/// The plate as it was sprayed: a shade darker toward the edges, and in broad quiet blocks.
fn ground(c: &mut Canvas, m: &Mask, l: &Looks, skin: Rgb) {
    visage::ground(c, m, skin, 0.017);
    let shade = skin.mix(Rgb::hex(0x6A5458), 0.42);
    let h = |x: i32, y: i32, k: i64| crate::rng::hash01(m.seed ^ 0x5EA, &[x as i64, y as i64, k]);
    for y in 0..FACE {
        let e = edge(&l.bones, y as f32 + 0.5).0 * 4.0;
        for x in 0..FACE {
            let (px, py) = ((x as f32 + 0.5 - 26.0).abs(), y as f32 + 0.5);
            // beside the nose, under the cheekbones, under the lip
            let hollow = visage::oval(px - 4.6, py - 27.5, 3.4, 4.4, 2.4) < 1.0 && h(x / 3, y / 3, 1) < 0.72;
            let cheek = visage::oval(px - 17.0, py - 39.0, 5.4, 3.6, 2.4) < 1.0 && h(x / 3, y / 2, 2) < 0.72;
            let under = py > l.mouth + 4.6 && py < l.mouth + 6.4 && px < 6.0 && h(x / 3, y / 2, 3) < 0.8;
            if hollow || cheek || under {
                c.over(x, y, shade, 0.16);
            }
            if e - px < 3.0 {
                c.over(x, y, shade, 0.10 + 0.05 * (3.0 - (e - px)).min(2.0));
            }
        }
    }
    // the light on the forehead, the bridge of the nose and the chin
    for (x, y, n) in [(22, 7, 8), (25, 28, 2), (24, 48, 4)] {
        for i in 0..n {
            c.over(x + i, y, skin.mix(Rgb::WHITE, 0.5), 0.14);
            c.over(x + i, y + 1, skin.mix(Rgb::WHITE, 0.5), 0.10);
        }
    }
    // one or two marks the brush left, on any of them, never where the next has hers
    for i in 0..4i64 {
        let (x, y) = (10 + (32.0 * m.h(i, 5)) as i32, 26 + (20.0 * m.h(i, 6)) as i32);
        c.over(x, y, shade.scale(0.8), 0.45);
        if m.h(i, 7) < 0.5 { c.over(x + 1, y, shade.scale(0.8), 0.40) }
    }
}

/// Lamps behind the plate, where there would be blood. A little of it is paint, and always there; the rest comes on.
fn flush(c: &mut Canvas, lit: &mut Lamps, m: &Mask, l: &Looks, st: &FaceState) {
    let (h, w) = (l.lamps.len() as i32, l.lamps[0].len() as i32);
    let col = Rgb::hex(l.flush);
    let k = if m.on { (0.16 + 0.02 * m.cast.rouge + 0.78 * st.blush - 0.14 * st.pallor).clamp(0.03, 0.95) } else { 0.05 };
    for y in 0..h {
        for x in 0..w {
            let v = match at(l.lamps, x, y) { b'O' => 1.0, b'o' => 0.72, b'.' => 0.4, _ => continue };
            for s in [0, 1] {
                let px = 26.0 + (l.cheek[0] + x as f32 - w as f32 * 0.5) * if s == 0 { -1.0 } else { 1.0 };
                let py = l.cheek[1] + y as f32 - h as f32 * 0.5;
                let (px, py) = (px.floor() as i32, py.floor() as i32);
                c.over(px, py, col, k * v);
                if m.on && st.blush * v > 0.42 {
                    let p = c.get(px, py);
                    lit.put(c, px, py, Rgb(p[0], p[1], p[2]).lerp(Rgb::hex(0xFFC4AE), 0.22 * st.blush * v));
                }
            }
        }
    }
}

fn nose(c: &mut Canvas, l: &Looks, skin: Rgb) {
    let shade = skin.mix(Rgb::hex(0x5E4A4C), 0.40);
    let w = (2.0 * l.bones.wing).round() as i32;
    for s in [-1i32, 1] {
        let at = |x: i32| if s < 0 { 25 - x } else { 26 + x };
        c.over(at(w), 33, shade, 0.60);
        c.over(at(w), 34, shade, 0.60);
        c.over(at(w), 35, shade, 0.42);
        c.over(at(w - 1), 35, shade, 0.55);
        c.over(at(w - 1), 36, Rgb::hex(0x3A3032).mix(skin, 0.22), 0.95);
        c.over(at(0), 35, shade, 0.34);
        c.over(at(0), 33, skin.mix(Rgb::WHITE, 0.5), 0.24);
    }
}

/// Where an eye is on the plate, and half how wide.
pub fn eye_at(l: &Looks, i: usize) -> (f32, f32, f32) {
    let e = &l.eyes;
    if i == 0 { (26.0 - e.at[0], e.at[1], e.at[2]) } else { (26.0 + e.at[0] + l.askew[0], e.at[1] + l.askew[1], e.at[2] * (1.0 - 0.05 * l.askew[1].abs())) }
}

#[allow(clippy::too_many_arguments)]
fn eye(c: &mut Canvas, lit: &mut Lamps, m: &Mask, l: &Looks, st: &FaceState, i: usize, skin: Rgb) {
    let e = &l.eyes;
    if e.sight == Sight::Lens && i == 1 {
        return lens(c, lit, m, l, st);
    }
    let out = if i == 0 { -1.0f32 } else { 1.0 };
    let big = 1.0 + 0.02 * m.cast.eye.clamp(-2.0, 2.0);
    let (cx, cy, w) = eye_at(l, i);
    let w = w * big;
    let ruin = st.ruined[i].max(st.bruise[i] * 0.2);
    let f = st.furrow[i].clamp(-1.0, 1.0);
    // (a smile pushes them up from below, if it is meant)
    let squint = (st.squint[i].max(0.0) + 0.42 * st.smile.max(0.0)).min(1.0);
    let low_charge = if m.on { ((0.16 - m.charge) / 0.16).clamp(0.0, 1.0) } else { 1.0 };
    let rest = (l.lid + if l.lid > 0.2 { 0.04 * m.cast.lid.clamp(-2.0, 2.0) } else { 0.0 }).clamp(0.05, 1.08);
    // (one that is off stops wherever its lids happened to be, and not both at the same place)
    let open = if m.on { (st.lid[i] * rest * (1.0 - 0.28 * st.tired) * (1.0 - 0.45 * low_charge)).clamp(0.0, 1.3) } else { (st.lid[i] * [0.62, 0.50][(i + m.seed as usize) % 2]).min(0.7) };
    let open = if m.age() > 2.6 && i == (m.seed / 2 % 2) as usize { open.min(0.58) } else { open };
    // (nothing comes down over nine lamps while they are saying something)
    let open = if e.sight == Sight::Nine && m.on && open > 0.2 && (st.smile > 0.5 || st.teeth > 0.45) { 1.0 } else { open };
    let wide = (open - 1.0).max(0.0) * 4.0;
    let shut = open < 0.13;
    let merry = st.smile > 0.5 && open < 0.5;
    let rim = Rgb::hex(e.rim);
    let lid_c = e.shade.map_or(skin.mix(Rgb::hex(0x6E5A5C), 0.30), |s| skin.mix(Rgb::hex(s), 0.62));
    let u_of = |px: f32| (px - cx) * out / w;
    let top = |u: f32| cy - curve(&e.up, u) - wide * (1.0 - u * u);
    let low = |u: f32| cy + curve(&e.low, u) - squint * 2.4 * (1.0 - 0.5 * u * u);
    // where the lid is now
    let lid = |u: f32| {
        let (a, b) = (top(u), low(u));
        let o = open.min(1.0);
        a + (b - a) * (1.0 - o) * 0.96 - f.max(0.0) * u * 1.7 * if o > 0.9 { 1.0 } else { 0.7 } - f.min(0.0) * u * -1.2 - if merry { (1.0 - u * u) * 2.2 * (1.0 - o) } else { 0.0 }
    };
    let x0 = (cx - w - 1.0).floor() as i32;
    let x1 = (cx + w + 1.0).ceil() as i32;
    // the fold over it
    for x in x0..=x1 {
        let u = u_of(x as f32 + 0.5);
        if (-0.72..0.78).contains(&u) {
            let y = (top(u) - 1.7 - st.brow[i].max(0.0)).floor() as i32;
            c.over(x, y, skin.mix(Rgb::hex(0x4A3E40), 0.55), 0.52);
        }
    }
    let col = |v: u32| { let q = m.cast.iris(Rgb::hex(v)); if m.cast.ghost && i == 1 { q.shift(0.02, 1.0, 1.3) } else { q } };
    let bad = m.age() > 2.6 && i == (m.seed % 2) as usize;
    let dim = (0.72 * low_charge + if bad { 0.30 + 0.35 * (st.clock * 9.0).sin().max(0.0) } else { 0.0 }).min(0.9);
    let glow = |c: Rgb| c.lerp(Rgb::hex(0x2A2426), dim);
    let (ring, core) = (col(e.ring), Rgb::hex(e.core));
    let between = ring.mix(Rgb::hex(0x2A1E1C), 0.66);
    let (mw, mh) = (e.map[0].len() as i32, e.map.len() as i32);
    // (what she makes of herself: past a point the ring will not keep still)
    let dread = if m.on { ((m.dread - 0.35) / 0.65).clamp(0.0, 1.0) } else { 0.0 };
    let shy = |j: i64| { let t = (st.clock * 11.0).floor() as i64; if m.h(t, 401 + j) < 0.55 * dread { if m.h(t, 411 + j) < 0.5 { -1.0f32 } else { 1.0 } } else { 0.0 } };
    let g = [st.gaze[i][0] + 0.30 * shy(0), st.gaze[i][1] + 0.45 * shy(1)];
    let (ix, iy) = if e.sight == Sight::Nine { ((cx - 4.0).round() as i32, (cy - 4.0).round() as i32) } else { ((cx - mw as f32 * 0.5 + g[0].clamp(-1.0, 1.0) * 2.8 + l.slip[0]).round() as i32, (cy - mh as f32 * 0.5 - g[1].clamp(-1.0, 1.0) * 1.7 - l.slip[1]).round() as i32) };
    for y in (cy - 9.0) as i32..=(cy + 9.0) as i32 {
        for x in x0..=x1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let u = u_of(px);
            if u.abs() > 1.0 || py < top(u) || py > low(u) {
                continue;
            }
            if py < lid(u) || shut {
                c.set(x, y, lid_c);
                continue;
            }
            c.set(x, y, rim);
            if ruin > 0.35 {
                continue;
            }
            // (their left eye is the right one the other way round, but for the light on it)
            let mx = x - ix;
            let q = if e.sight == Sight::Nine { nine(st, mx, y - iy, if m.on { open } else { 0.0 }, out, low_charge > 0.0) } else { at(e.map, mx, y - iy) };
            if q == b' ' {
                continue;
            }
            if !m.on {
                let v = match q { b'R' => 0x57534F, b'r' | b'h' => 0x45423F, b'C' | b'c' => 0x2C2A2B, _ => 0x232225 };
                c.set(x, y, Rgb::hex(v));
                continue;
            }
            let pupil = st.pupil[i];
            let v = match q {
                b'R' => Some(ring),
                b'r' => Some(ring.scale(0.72)),
                b'C' => Some(if pupil < 0.28 { core.mix(ring, 0.35) } else { core }),
                b'c' => Some(core.mix(ring, 0.42)),
                b'w' if pupil > 0.70 => Some(core.mix(ring, 0.20)),
                _ => None,
            };
            match v {
                Some(v) => lit.put(c, x, y, glow(v.lerp(Rgb::hex(0xFFD8D0), (st.tears * 0.12).min(0.2)))),
                None => c.set(x, y, match q { b'h' => Rgb::hex(0xCFC6C2).lerp(ring, 0.15), b'b' => Rgb::hex(0x0E0D10), _ => glow(between) }),
            }
        }
    }
    if m.on && ruin < 0.35 && !shut {
        glint(c, lit, st, ix as f32 + mw as f32 * 0.5, iy as f32 + mh as f32 * 0.5, &|x, y| { let u = u_of(x); u.abs() < 0.97 && y > lid(u) + 0.4 && y < low(u) }, core);
    }
    if ruin > 0.35 {
        // the ring has gone out, and what is left of the glass has fallen in
        for (dx, dy, v) in [(-2, 0, 0x4A4240u32), (0, -1, 0x6A5E58), (1, 1, 0x3E3836), (2, -1, 0x7E726A), (-1, 2, 0x8A7E74), (0, 0, 0x101012)] {
            c.set(cx as i32 + dx, cy as i32 + dy, Rgb::hex(v));
        }
        if (st.clock * 7.0).sin() > 0.3 { lit.put(c, cx as i32 + 1, cy as i32, Rgb::hex(0xFF7A3A)) }
        visage::run_down(c, m, cx as i32, (cy + 3.0) as i32, 8, Rgb::hex(0x1A1512), 70 + i as i64);
    }
    // the edge of the upper lid, and what is painted out from the corner of it
    for x in x0..=x1 {
        let u = u_of(x as f32 + 0.5);
        if u.abs() > 1.0 {
            continue;
        }
        let y = lid(u).max(top(u) - 0.6);
        c.set(x, if open > 0.92 { (top(u) - 0.5).floor() as i32 } else { y.floor() as i32 }, rim);
        if open <= 0.92 && u.abs() < 0.8 { c.over(x, y.floor() as i32 + if shut { 0 } else { 1 }, rim, 0.9) }
        if e.under && (-0.55..0.62).contains(&u) && !shut {
            c.over(x, (low(u) + 0.6).floor() as i32, rim.lerp(skin, 0.42), 0.72);
        }
    }
    let ink = |c: &mut Canvas, s: i32, y: i32, k: f32| c.over(if out < 0.0 { (cx - w).round() as i32 - 1 - s } else { (cx + w).round() as i32 + s }, y, rim, k);
    let y = lid(0.86).min(cy + 1.0).floor() as i32;
    for s in 0..e.wing as i32 {
        ink(c, s, y - (s + 1) / 2 - if s > 0 { 1 } else { 0 }, if s + 1 == e.wing as i32 { 0.7 } else { 0.95 });
    }
    if shut || merry {
        for s in 0..3 {
            let u = 0.25 + 0.3 * s as f32;
            let x = (cx + out * u * w) as i32;
            c.over(x, lid(u) as i32 + if merry { -1 } else { 1 }, rim, 0.9);
        }
    } else {
        // lashes, the longest at the outside
        for s in 0..e.lash as i32 {
            let u = 0.92 - 0.24 * s as f32;
            let x = (cx + out * u * w).floor() as i32;
            let y = lid(u).floor() as i32;
            for j in 1..=(3 - (s + 1) / 2).max(1) {
                c.over(x + if out < 0.0 { -(j + 1) / 2 } else { (j + 1) / 2 } * (s < 3) as i32, y - j, rim, if j == 3 { 0.65 } else { 0.92 });
            }
        }
    }
    // the wet corner of it
    c.over((cx - out * (w - 0.6)) as i32, (cy + 0.6) as i32, Rgb::hex(0x7E4A4C), if open > 0.4 { 0.55 } else { 0.0 });
    if st.tears > 0.05 {
        weep(c, m, l, st, i, &low);
    }
}

/// Nine lamps, two texels to each and one between any two. Where she looks is the brightest of them, and what she feels is
/// which are lit at all.
fn nine(st: &FaceState, x: i32, y: i32, open: f32, out: f32, low: bool) -> u8 {
    if !(0..8).contains(&x) || !(0..8).contains(&y) || x % 3 == 2 || y % 3 == 2 {
        return b' ';
    }
    let (i, j) = (x / 3, y / 3);
    // (counted from the nose)
    let n = if out < 0.0 { 2 - i } else { i };
    let g = st.gaze[(out > 0.0) as usize];
    let look = ((g[0] * 1.6).round().clamp(-1.0, 1.0) as i32 + 1, 1 - (g[1] * 1.6).round().clamp(-1.0, 1.0) as i32);
    let f = st.furrow[(out > 0.0) as usize];
    let on = if low {
        (i, j) == (1, 1)
    } else if st.glint == Glint::Heart {
        !matches!((i, j), (1, 0) | (0, 2) | (2, 2))
    } else if st.teeth > 0.45 {
        i == j || i + j == 2
    } else if open < 0.13 {
        j == 2
    } else if st.smile > 0.5 && open < 1.05 {
        matches!((i, j), (1, 0) | (0, 1) | (2, 1))
    } else if f > 0.4 {
        n + 2 * j >= 2 && !(n == 0 && j == 1)
    } else if f < -0.4 {
        j == 2 || j == 1 && n < 2 || j == 0 && n == 0
    } else {
        (j as f32) >= (1.0 - open.min(1.0)) * 3.0 - 0.4
    };
    if !on { b'm' } else if (i, j) == look || st.smile > 0.5 && open < 1.05 { b'C' } else { b'R' }
}

/// A camera, let in where her left eye was: blades that close, and glass that has two windows in it wherever she is.
fn lens(c: &mut Canvas, lit: &mut Lamps, m: &Mask, l: &Looks, st: &FaceState) {
    let (cx, cy, r) = eye_at(l, 1);
    let ruin = st.ruined[1].max(st.bruise[1] * 0.2);
    let open = if m.on { st.lid[1].clamp(0.0, 1.2) * l.lid.max(0.8) } else { 0.0 };
    // how wide the hole in the middle of it is
    let hole = if ruin > 0.35 { 1.2 } else { 1.0 + 2.6 * open * (0.62 + 0.5 * st.pupil[1]) - 0.8 * st.squint[1] };
    let g = st.gaze[1];
    for y in (cy - r - 1.0) as i32..=(cy + r + 1.0) as i32 {
        for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let q = px.hypot(py);
            if q > r + 0.4 {
                continue;
            }
            let a = (py.atan2(px) + 1.2 * (q / r)) / std::f32::consts::TAU * 6.0;
            let mut v = Rgb::hex(if q > r - 0.9 { 0x15141A } else if q > r - 1.9 { 0x3A3944 } else { 0x1D1C28 });
            if q > r - 1.9 && q <= r - 0.9 && (a * 5.0).rem_euclid(1.0) < 0.3 { v = Rgb::hex(0x9A978E) } // the figures round it
            if q <= r - 1.9 {
                // six blades
                v = Rgb::hex(if a.rem_euclid(1.0) < 0.16 { 0x121119 } else { [0x2E2C3A, 0x272634][a.rem_euclid(2.0) as usize] });
                if q < hole { v = Rgb::hex(0x07070B) }
                if m.on && q < hole && q > hole - 1.0 { v = m.cast.iris(Rgb::hex(l.eyes.ring)).scale(0.60) }
            }
            c.set(x, y, v);
        }
    }
    if ruin > 0.35 {
        visage::crack(c, m, (cx - 4.0, cy - 4.0), (cx + 4.0, cy + 3.0), 77, 1.0);
        visage::crack(c, m, (cx + 3.0, cy - 5.0), (cx - 2.0, cy + 4.0), 87, 1.0);
        return;
    }
    // two windows, a large one and a small one, and they do not go round with it
    let (gx, gy) = ((g[0] * 1.4) as i32, -(g[1] * 1.2) as i32);
    for (dx, dy, v) in [(-3, -3, 0xBFD2E8u32), (-2, -3, 0xEAF4FF), (-3, -2, 0xEAF4FF), (-2, -2, 0x9FB4CC), (2, 2, 0x6E7E98), (1, 2, 0x4E5C74)] {
        c.set(cx as i32 + dx + gx, cy as i32 + dy + gy, Rgb::hex(v).scale(if m.on { 1.0 } else { 0.5 }));
    }
    if m.on && m.charge > 0.05 {
        // it says so when it is looking
        lit.put(c, cx as i32 + 4, cy as i32 - 5, Rgb::hex(0xE84030));
    }
}

fn glint(c: &mut Canvas, lit: &mut Lamps, st: &FaceState, x: f32, y: f32, inside: &dyn Fn(f32, f32) -> bool, core: Rgb) {
    let mut dot = |dx: i32, dy: i32, col: Rgb| {
        let (px, py) = (x.floor() as i32 + dx, y.floor() as i32 + dy);
        if inside(px as f32 + 0.5, py as f32 + 0.5) {
            lit.put(c, px, py, col);
        }
    };
    match st.glint {
        Glint::Heart => {
            for (y, r) in [b"RR.RR", b"RRRRR", b"RRRRR", b".RRR.", b"..R.."].iter().enumerate() {
                for (x, v) in r.iter().enumerate() {
                    if *v == b'R' { dot(x as i32 - 2, y as i32 - 2, Rgb::hex(0xF07088)) }
                }
            }
        }
        Glint::Swirl => {
            for k in 0..11 {
                let q = k as f32 * 0.9 + st.clock * 3.0;
                let r = 0.4 + k as f32 * 0.30;
                dot((q.cos() * r).floor() as i32, (q.sin() * r).floor() as i32, core);
            }
        }
        _ => {}
    }
}

/// Coolant. It has nowhere else to go when the pumps behind the eyes run fast.
fn weep(c: &mut Canvas, m: &Mask, l: &Looks, st: &FaceState, i: usize, low: &dyn Fn(f32) -> f32) {
    let out = if i == 0 { -1.0f32 } else { 1.0 };
    let (cx, _, w) = eye_at(l, i);
    let wet = Rgb::hex(0x8FE0D8);
    for x in (cx - w * 0.7) as i32..=(cx + w * 0.7) as i32 {
        let u = (x as f32 + 0.5 - cx) * out / w;
        c.over(x, low(u) as i32, wet, 0.8 * (st.tears * 2.0).min(1.0));
    }
    if st.tears > 0.28 {
        // down beside the nose, and round the corner of the mouth, where the plate goes in
        let x = |y: i32| (cx - out * (2.0 + (y as f32 - 27.0) * 0.10)) as i32 + if m.h(y as i64 / 5, 61 + i as i64) < 0.4 { 1 } else { 0 };
        let y0 = low(0.2) as i32;
        for y in y0..FACE - 1 {
            c.over(x(y), y, wet, 0.60);
            c.over(x(y) + 1, y, wet, 0.34);
        }
        let q = (st.clock * 0.55 + i as f32 * 0.41).fract();
        let y = y0 + (q * q * (FACE - y0 - 4) as f32) as i32;
        for (dx, dy) in [(0, 0), (0, 1), (1, 1), (0, 2), (1, 2), (0, 3)] {
            c.over(x(y) + dx, y + dy, Rgb::hex(0xE4FFFA), 0.95);
        }
    }
}

fn brow(c: &mut Canvas, l: &Looks, st: &FaceState, i: usize) {
    let out = if i == 0 { -1i32 } else { 1 };
    let (cx, cy, _) = eye_at(l, i);
    // (what is over a lens stays up, so as not to be in the picture)
    let up = if l.eyes.sight == Sight::Lens && i == 1 { 1.4 } else { 0.0 };
    let (h, w) = (l.brow.len() as i32, l.brow.iter().map(|r| r.len()).max().unwrap_or(0) as i32);
    let f = st.furrow[i].clamp(-1.0, 1.0);
    let ink = Rgb::hex(l.hair);
    let y0 = cy - l.over - up - st.brow[i].clamp(-1.0, 1.0) * 2.4 - (st.lid[i] - 1.0).max(0.0) * 5.0 + f.abs() * 0.8;
    for y in 0..h {
        for x in 0..w {
            let k = match at(l.brow, x, y) { b'X' => 0.96, b'x' => 0.62, _ => continue };
            // (0 at the inner end .. 1 at the outer)
            let u = x as f32 / (w - 1).max(1) as f32;
            let lean = f.max(0.0) * (3.4 * (1.0 - u) - 2.0 * u) - f.min(0.0) * (-3.6 * (1.0 - u) + 2.2 * u);
            let px = cx + out as f32 * (x as f32 - w as f32 * 0.5 + 0.5 - f.max(0.0) * 1.2);
            c.over(px.floor() as i32, (y0 + y as f32 + lean).round() as i32, ink, k);
        }
    }
}

fn mouth(c: &mut Canvas, m: &Mask, l: &Looks, st: &FaceState, skin: Rgb) {
    let (h, w) = (l.lips.len() as i32, l.lips.iter().map(|r| r.len()).max().unwrap_or(1) as i32);
    let cut = (0..h).find(|y| (0..w).any(|x| at(l.lips, x, *y) == b'L')).unwrap_or(h / 2);
    let smile = if m.on { (st.smile + l.smile).clamp(-1.0, 1.0) } else { l.smile * 0.5 - 0.10 };
    let open = if m.on { (l.apart + st.open * (1.0 - l.apart)).clamp(0.0, 1.0) } else { 0.12 };
    let teeth = st.teeth > 0.45 && open < 0.5;
    let gap = if teeth { 3.0 } else { open * 6.4 };
    let stretch = 1.0 + if smile > 0.0 { 0.32 } else { 0.10 } * smile.abs() + 0.14 * st.wide * open + if teeth { 0.12 } else { 0.0 } - if open > 0.25 && st.wide < 0.25 { 0.22 } else { 0.0 };
    let half = w as f32 * 0.5 * stretch;
    let (up, low) = (Rgb::hex(l.rouge[0]), Rgb::hex(l.rouge[1]));
    // (paint that has been on for years)
    let worn = (0.10 * m.age()).min(0.4);
    let (up, low) = (up.mix(skin, worn), low.mix(skin, worn));
    let line = up.mix(Rgb::hex(0x1C1214), 0.72);
    let n = half.ceil() as i32;
    for x in -n..n {
        let px = x as f32 + 0.5;
        let u = px / half;
        if u.abs() > 1.0 {
            continue;
        }
        let sm = smile + st.smirk * u.signum() * 0.8;
        let bend = -(sm * if sm < 0.0 { 3.6 } else { 3.1 }) * (u.abs().powf(2.4) - 0.16) + if smile < -0.05 { smile * -0.8 } else { 0.0 };
        let mid = l.mouth + bend;
        let g = gap * (1.0 - u.abs().powf(3.0));
        let (t, b) = (mid - g * 0.34, mid + g * 0.66);
        let col = ((u + 1.0) * 0.5 * w as f32) as i32;
        let x = 26 + x;
        for y in 0..h {
            let v = match at(l.lips, col, y) { b'U' => up, b'u' => up.mix(skin, 0.45), b'l' => low, b'v' => low.mix(skin, 0.45), b'h' => low.mix(Rgb::hex(0xF0D8D4), 0.38), b'd' => line.mix(skin, 0.30), b'L' => line, _ => continue };
            let py = if y < cut { t + (y - cut) as f32 } else if y > cut { b + (y - cut) as f32 } else { t };
            let slip = if y == cut { [0.0; 2] } else { l.slip };
            c.set(x + slip[0].round() as i32, (py - slip[1]).round() as i32, v);
        }
        if g >= 1.0 {
            let (y0, y1) = (t.round() as i32, b.round() as i32);
            for y in y0..=y1 {
                let deep = (y - y0) as f32 / (y1 - y0).max(1) as f32;
                let mut v = Rgb::hex(0x1C1418);
                if teeth {
                    v = if y == y0 || y == y1 || col % 2 == 0 && y != y0 { Rgb::hex(0x3A2C2C) } else { Rgb::hex(0xDCD4C8) };
                } else if y == y0 {
                    v = line;
                } else if y == y0 + 1 && open > 0.35 && u.abs() < 0.72 {
                    v = Rgb::hex(0xCFC6BA); // one piece, and never been bitten with
                } else if deep > 0.45 && (y + col) % 2 == 0 && u.abs() < 0.8 {
                    v = Rgb::hex(0x4A3E44); // what the voice comes out of
                }
                c.set(x, y, v);
            }
        }
    }
}

/// Where it comes off: thin, and doubled at the temple, where there is a step in it.
fn seams(c: &mut Canvas, l: &Looks, skin: Rgb) {
    let ink = l.line.map_or(skin.mix(Rgb::hex(0x2A2428), 0.66), Rgb::hex);
    for s in l.seams {
        for mirror in [false, true] {
            trace(c, s, mirror, ink, 0.92);
            // (where it goes down in steps, the inside of each step is half filled: else it falls apart on the turn of the cheek)
            for w in s.windows(2) {
                let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
                let at = |i: i32| { let t = i as f32 / n as f32; ((x0 + (x1 - x0) * t) as i32, (y0 + (y1 - y0) * t) as i32) };
                for i in 1..n {
                    let ((ax, ay), (bx, by)) = (at(i - 1), at(i));
                    if ax != bx && ay != by {
                        c.over(if mirror { 51 - ax } else { ax }, by, ink, 0.50);
                    }
                }
            }
        }
        if let [(x0, y0), (x1, y1), ..] = **s {
            if (x0 - x1).abs() < 0.5 && y1 - y0 > 6.0 {
                for mirror in [false, true] {
                    trace(c, &[(x0 - 1.0, y0), (x1 - 1.0, y1)], mirror, ink.mix(skin, 0.45), 0.8);
                }
            }
        }
    }
}

/// Nobody is told what she makes of it all, and her face goes on doing its work. But the plate does not sit as close as it did,
/// and what is lit behind it gets out along the seams: from the temples first, and at the worst of it as far as her chin.
fn leak(c: &mut Canvas, lit: &mut Lamps, m: &Mask, l: &Looks, st: &FaceState) {
    let d = ((m.dread - 0.25) / 0.75).clamp(0.0, 1.0);
    if d <= 0.0 {
        return;
    }
    // (hers are lit at the best of times: then it is another colour)
    let ring = if l.eyes.sight == Sight::Nine { Rgb::hex(l.flush) } else { m.cast.iris(Rgb::hex(l.eyes.ring)) };
    for s in l.seams {
        let long: f32 = s.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        let mut gone = 0.0;
        for w in s.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
            for i in 0..n {
                let t = i as f32 / n as f32;
                let at = (gone + (x1 - x0).hypot(y1 - y0) * t) / long.max(0.1);
                let (x, y) = ((x0 + (x1 - x0) * t) as i32, (y0 + (y1 - y0) * t) as i32);
                for mirror in [false, true] {
                    // (it beats, slowly, and not on both sides together)
                    let beat = 0.80 + 0.20 * (st.clock * 1.7 + y as f32 * 0.12 + mirror as i32 as f32 * 1.4).sin();
                    let k = ((d * 1.25 - at) * 3.0).clamp(0.0, 1.0) * beat;
                    let x = if mirror { 51 - x } else { x };
                    if k > 0.18 {
                        lit.put(c, x, y, ring.scale(0.45 + 0.55 * k));
                        c.over(if mirror { x - 1 } else { x + 1 }, y, ring, 0.26 * k);
                    }
                }
            }
            gone += (x1 - x0).hypot(y1 - y0);
        }
    }
}

/// The black round the edge of the plate, and the bolts that hold it.
fn gasket(c: &mut Canvas, l: &Looks, skin: Rgb) {
    let black = Rgb::hex(0x1E1614);
    let e = |y: i32| edge(&l.bones, y as f32 + 0.5).0 * 4.0;
    for y in 0..FACE {
        let w = e(y);
        for x in 0..FACE {
            let d = w - (x as f32 + 0.5 - 26.0).abs();
            if d < 0.75 || y >= 50 {
                c.set(x, y, black);
            }
        }
    }
    let soft = skin.mix(Rgb::hex(0x3A2E30), 0.50);
    for (y0, wide, high, inn) in [(39i32, 4i32, 3i32, 0i32), (47, 5, 3, 3)] {
        let w = e(y0 + 1) as i32;
        for y in y0 - 1..=y0 + high {
            for x in -1..=wide {
                let core = (0..wide).contains(&x) && (y0..y0 + high).contains(&y) && !(inn > 0 && x >= inn && y == y0);
                for s in [-1i32, 1] {
                    let px = if s < 0 { 26 - w + x } else { 25 + w - x };
                    if core { c.set(px, y, black) } else { c.over(px, y, soft, 0.55) }
                }
            }
        }
    }
}

/// When there is not all of it left: under the plate is another face, that nobody was meant to see. It is black, and has the
/// same eyes, and where the mouth was painted it has a grille.
fn broken(c: &mut Canvas, lit: &mut Lamps, m: &Mask, l: &Looks, st: &FaceState) {
    let g = m.age();
    if g < 2.7 {
        return;
    }
    let left = m.seed % 2 == 0;
    let mir = |x: f32| if left { x } else { 52.0 - x };
    let n = |x: f32, y: f32| crate::noise::tile_value(m.seed ^ 0xB0, x / 6.0, y / 6.0, 64) * 5.0;
    let kind = (m.h(3, 91) * 3.0) as i32;
    let gone = |x: f32, y: f32| -> f32 {
        let x = mir(x);
        if g < 3.7 {
            // a cheek, a corner of the forehead, or the chin
            let big = 7.0 + 6.0 * (g - 2.7);
            let (cx, cy) = [(8.0, 36.0), (10.0, 6.0), (30.0, 47.0)][kind as usize % 3];
            big - (x - cx).hypot((y - cy) * 1.1) + n(x, y) - 2.5
        } else {
            // half of it from top to bottom, or all of it under the eyes
            if kind == 2 { y - 29.5 - 3.0 * (x * 0.21).sin() + n(x, y) - 2.5 } else { 25.5 + 5.0 * (y * 0.15).sin() - x + n(x, y) - 2.5 }
        }
    };
    let t = m.tints();
    let e = &l.eyes;
    let ring = m.cast.iris(Rgb::hex(e.ring));
    for y in 0..FACE {
        for x in 0..FACE {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = gone(px, py);
            let inside = edge(&l.bones, py).0 * 4.0 - (px - 26.0).abs();
            if d < 0.0 || inside < 1.0 || y >= 50 {
                continue;
            }
            let ax = (px - 26.0).abs();
            // the mask under it: rubbed black, in plates, a screw at the corner of each
            let mut v = Rgb::hex(0x25242A).lerp(Rgb::hex(0x38363E), crate::noise::tile_value(m.seed ^ 0x77, px / 7.0, py / 9.0, 64));
            if (ax - 5.0).abs() < 0.6 && py > 24.0 || (py - 13.5).abs() < 0.6 || (ax - 17.0).abs() < 0.6 && py > 13.0 { v = Rgb::hex(0x121115) }
            if (ax - 5.0).abs() < 1.4 && (ax - 5.0).abs() >= 0.6 && py > 24.0 { v = v.lerp(Rgb::hex(0x6A6870), 0.35) }
            for (sx, sy) in [(8.0f32, 16.0f32), (20.0, 16.0), (8.0, 47.0), (14.0, 9.0)] {
                let q = (ax - sx).hypot(py - sy);
                if q < 1.5 { v = t.joint.scale(if q < 0.8 { 0.45 } else { 0.75 }) }
            }
            // what moves the lids, and what comes down to the jaw
            if (19.5..21.5).contains(&ax) && py > 24.0 { v = t.joint.scale(if ax < 20.5 { 0.72 } else { 0.42 }) }
            if ax < 1.0 && py < 24.0 { v = Rgb::hex([0x9A3228u32, 0x2A528E][(px > 26.0) as usize]).scale(0.85) }
            // the mouth: slots
            if visage::oval(ax, py - l.mouth, 8.6, 4.4, 3.0) < 1.0 {
                v = if (y - l.mouth as i32).rem_euclid(2) == 0 { Rgb::hex(0x0C0B0E) } else { t.joint.scale(0.55) };
                if m.on && st.open > 0.2 && (y - l.mouth as i32).rem_euclid(2) == 0 && ax < 7.5 * st.open { v = ring.scale(0.62) }
            }
            // and a lens as large as an egg, with nothing over it
            let i = (px > 26.0) as usize;
            let (cx, cy) = { let (x, y, _) = eye_at(l, i); ((x - 26.0).abs(), y + 0.5) };
            let q = (ax - cx).hypot(py - cy);
            if q < 7.4 {
                let go = st.gaze[i];
                let s = if i == 0 { -1.0 } else { 1.0 };
                let r = (ax - cx - go[0] * s * 2.2).hypot(py - cy + go[1] * 1.8);
                v = if q > 6.4 { t.joint.scale(if py < cy { 0.9 } else { 0.5 }) } else { Rgb::hex(0xD6D0C8).scale(1.0 - 0.34 * (q / 6.4).powi(3)) };
                if q <= 6.4 {
                    if m.on {
                        if r < 3.5 { v = ring.scale(if r > 2.6 { 0.95 } else { 0.42 }) }
                        if r < 1.5 { v = Rgb::hex(e.core) }
                        if (2.6..3.5).contains(&r) || r < 1.5 {
                            lit.put(c, x, y, v);
                            continue;
                        }
                    } else if r < 3.5 {
                        v = Rgb::hex(0x1E1D20);
                    }
                }
            }
            if d < 1.0 { v = Rgb::hex(l.skin).mix(Rgb::hex(0x5A4E48), 0.60) } else if d < 2.0 { v = v.scale(0.45) }
            c.set(x, y, v);
        }
    }
}

/// A spot of the picture that stands out from the plate, for whoever has something fitted there: the picture is what is on
/// the front of it. `u`, `v` the middle of it on the face, `r` how wide, all in texels; `z` how far out, in thirteenths.
pub fn port(k: &mut Kit, (u, v): (f32, f32), r: f32, z: f32, turn: f32) {
    let w = W::one(B::Head);
    const N: usize = 10;
    let p = |a: f32, r: f32| (u + a.cos() * r, v + a.sin() * r);
    let mk = |k: &Kit, (u, v): (f32, f32)| { let (x, y) = on(u, v); V { p: k.head(x, y, PLANE - z), uv: Vec2::new(u, v), w, c: WHITE } };
    let c = mk(k, (u, v));
    for i in (0..N).step_by(2) {
        let a = |i: usize| p(turn + i as f32 / N as f32 * std::f32::consts::TAU, r);
        let q = [mk(k, a(i)), mk(k, a(i + 1)), mk(k, a(i + 2))];
        k.f.quad(c, q[2], q[1], q[0]);
    }
}
/// The place on the head that a texel of the face is at, so far out from it.
pub fn spot(k: &Kit, u: f32, v: f32, z: f32) -> Vec3 {
    let (x, y) = on(u, v);
    k.head(x, y, PLANE - z)
}
