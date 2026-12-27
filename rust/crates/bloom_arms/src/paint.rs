//! Texels: what brass, walnut and star-metal look like, a square at a time.
//!
//! Every face of every part is painted by itself, one texel to the unit, the way the reference
//! pictures are: a short ramp of colours, darker toward the foot of the face, broken up by clumps
//! of lighter and darker squares, with a pale arris along the top. Nothing is ever tiled.
//!
//! The alpha of a texel says more than whether it is there. 0 is a hole. 255 is matter. Between
//! 128 and 254 it shines by itself, the more the lower it is (`shine`).

use crate::dice::{at, Dice};

pub type Rgba = [u8; 4];

/// Dark to light: six steps are all that any material has.
pub type Ramp = [u32; 6];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Weave {
    /// Clumps, as of forged or cast metal.
    Plain,
    /// Two tones in squares: cut chequering on a grip.
    Check,
    /// Upright ribs, light and dark by turns.
    Ribs,
    /// Long streaks along the piece: wood, brushed steel.
    Grain,
    /// Patches of quite different colours out of the same ramp.
    Camo,
    /// Mostly dark, with bright veins through it.
    Vein,
    /// Slanting turns: cord, tape, bandage.
    Wrap,
    /// Eaten away: pits and blooms of the darkest and lightest.
    Rot,
    /// Smooth, with one bright square to catch the eye: glass, polish.
    Glass,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat {
    pub ramp: Ramp,
    /// how much of the ramp is spent on going from the top of a face to its foot
    pub fall: f32,
    /// how many steps of the ramp chance may move a square
    pub grain: f32,
    /// how long, along the piece, a clump is
    pub clump: f32,
    /// how many steps lighter the upper arris is
    pub edge: f32,
    /// how many steps lighter the middle of a piece is than its two ends
    pub belly: f32,
    /// another colour that turns up among its own, and in how large a share of the squares
    pub fleck: (u32, f32),
    pub weave: Weave,
    /// 0 lit from outside only .. 1 a lamp
    pub glow: f32,
}
impl Mat {
    pub const fn new(ramp: Ramp) -> Mat {
        Mat { ramp, fall: 0.40, grain: 0.85, clump: 1.6, edge: 0.4, belly: 0.9, fleck: (0, 0.0), weave: Weave::Plain, glow: 0.0 }
    }
    pub const fn fall(self, v: f32) -> Mat {
        Mat { fall: v, ..self }
    }
    pub const fn grain(self, v: f32) -> Mat {
        Mat { grain: v, ..self }
    }
    pub const fn clump(self, v: f32) -> Mat {
        Mat { clump: v, ..self }
    }
    pub const fn edge(self, v: f32) -> Mat {
        Mat { edge: v, ..self }
    }
    pub const fn belly(self, v: f32) -> Mat {
        Mat { belly: v, ..self }
    }
    pub const fn fleck(self, v: (u32, f32)) -> Mat {
        Mat { fleck: v, ..self }
    }
    pub const fn weave(self, w: Weave) -> Mat {
        Mat { weave: w, ..self }
    }
    pub const fn glow(self, v: f32) -> Mat {
        Mat { glow: v, ..self }
    }
    /// One square of it, so far up the ramp.
    pub fn at(&self, i: i32) -> Rgba {
        let c = self.ramp[i.clamp(0, 5) as usize];
        [(c >> 16) as u8, (c >> 8) as u8, c as u8, shine(self.glow)]
    }
    /// Every colour of it moved toward another by a share.
    pub fn stained(&self, c: u32, k: f32) -> Mat {
        Mat { ramp: self.ramp.map(|v| blend(v, c, k)), fleck: (blend(self.fleck.0, c, k), self.fleck.1), ..*self }
    }
    /// The same thing, lighter or darker, and with more or less colour in it.
    pub fn toned(&self, light: f32, sat: f32) -> Mat {
        Mat { ramp: self.ramp.map(|v| tone(v, light, sat)), fleck: (tone(self.fleck.0, light, sat), self.fleck.1), ..*self }
    }
    /// The same with its colour turned round the wheel by so many degrees.
    pub fn turned(&self, deg: f32) -> Mat {
        Mat { ramp: self.ramp.map(|v| spin(v, deg)), fleck: (spin(self.fleck.0, deg), self.fleck.1), ..*self }
    }
}

/// Alpha for something that shines so much by itself.
pub fn shine(glow: f32) -> u8 {
    if glow <= 0.0 { 255 } else { 254 - (glow.min(1.0) * 126.0) as u8 }
}

fn parts(c: u32) -> [f32; 3] {
    [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32]
}
fn whole(c: [f32; 3]) -> u32 {
    let q = c.map(|v| v.round().clamp(0.0, 255.0) as u32);
    q[0] << 16 | q[1] << 8 | q[2]
}
pub fn blend(a: u32, b: u32, k: f32) -> u32 {
    let (a, b) = (parts(a), parts(b));
    whole([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k))
}
pub fn tone(c: u32, light: f32, sat: f32) -> u32 {
    let p = parts(c);
    let g = p[0] * 0.30 + p[1] * 0.59 + p[2] * 0.11;
    whole(p.map(|v| (g + (v - g) * sat) * light))
}
/// Turn a colour round the wheel, keeping how light it looks.
pub fn spin(c: u32, deg: f32) -> u32 {
    let p = parts(c);
    let g = p[0] * 0.299 + p[1] * 0.587 + p[2] * 0.114;
    let (s, k) = deg.to_radians().sin_cos();
    let (i, q) = (p[0] * 0.596 - p[1] * 0.274 - p[2] * 0.322, p[0] * 0.211 - p[1] * 0.523 + p[2] * 0.312);
    let (i, q) = (i * k - q * s, i * s + q * k);
    whole([g + 0.956 * i + 0.621 * q, g - 0.272 * i - 0.647 * q, g - 1.106 * i + 1.703 * q])
}

/// Which way a face looks, for the light that is already in the paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Top,
    /// Half up: the upper faces of a barrel set on its corner.
    Upper,
    Side,
    Lower,
    Under,
    End,
}

/// The painting of one face. `u` runs from the back of the weapon to the front, `v` down.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
    /// what it is painted of, for whoever adds to it
    pub mat: Mat,
}

/// What a square is when there is nothing there but the dark inside.
pub const VOID: Rgba = [14, 12, 12, 255];
pub const HOLE: Rgba = [0; 4];

impl Tile {
    pub fn blank(w: i32, h: i32, mat: Mat) -> Tile {
        Tile { w: w.max(1), h: h.max(1), px: vec![HOLE; (w.max(1) * h.max(1)) as usize], mat }
    }
    pub fn get(&self, u: i32, v: i32) -> Rgba {
        self.px[(v.clamp(0, self.h - 1) * self.w + u.clamp(0, self.w - 1)) as usize]
    }
    pub fn put(&mut self, u: i32, v: i32, c: Rgba) {
        if u >= 0 && v >= 0 && u < self.w && v < self.h {
            self.px[(v * self.w + u) as usize] = c;
        }
    }
    pub fn rect(&mut self, u: i32, v: i32, w: i32, h: i32, c: Rgba) {
        for y in v..v + h {
            for x in u..u + w {
                self.put(x, y, c);
            }
        }
    }

    /// Cover a face with a material.
    pub fn of(mat: Mat, w: i32, h: i32, way: Facing, d: &mut Dice) -> Tile {
        let mut t = Tile::blank(w, h, mat);
        let seed = d.next();
        let (w, h) = (t.w, t.h);
        // where on the ramp the middle of a face lies, by which way it looks
        let mid = match way { Facing::Top => 3.7, Facing::Upper => 3.1, Facing::Side => 2.6, Facing::Lower => 1.7, Facing::Under => 1.3, Facing::End => 2.4 };
        // on top and underneath there is no up and down to grow darker by
        let fall = match way { Facing::Top | Facing::Under => 0.0, Facing::Upper | Facing::Lower => mat.fall * 0.7, _ => mat.fall } * 5.0;
        for v in 0..h {
            for u in 0..w {
                let down = if h > 1 { v as f32 / (h - 1) as f32 - 0.5 } else { 0.0 };
                let n = match mat.weave {
                    Weave::Grain => {
                        // streaks: long along the piece, one square across
                        let lane = at(v, 7, seed);
                        let run = (u as f32 / (2.6 + 3.0 * at(v, 9, seed)) + lane * 9.0).floor() as i32;
                        at(run, v, seed ^ 3) * 0.75 + at(u, v, seed ^ 5) * 0.25
                    }
                    Weave::Glass => at(u, v, seed) * 0.4 + 0.3,
                    _ => {
                        let c = mat.clump.max(1.0);
                        // clumps slide from row to row, so that they never line up into bricks
                        let run = (u as f32 / c + at(v, 1, seed) * 5.0).floor() as i32;
                        at(run, v, seed ^ 11) * 0.72 + at(u, v, seed ^ 13) * 0.28
                    }
                };
                let mut k = mid - fall * down + (n - 0.5) * 2.0 * mat.grain;
                if w > 3 {
                    // the light sits on the middle of a piece, a little toward the muzzle
                    let q = ((u as f32 + 0.5) / w as f32 - 0.54).abs() * 2.0;
                    k += mat.belly * (0.55 - q * q * 1.4);
                }
                if v == 0 && h > 1 && !matches!(way, Facing::Under | Facing::Lower) {
                    k += mat.edge;
                }
                if v == h - 1 && h > 2 && matches!(way, Facing::Side | Facing::Lower | Facing::End) {
                    k -= mat.edge * 0.5;
                }
                match mat.weave {
                    Weave::Check => k += if (u + v) & 1 == 0 { 0.8 } else { -0.8 },
                    Weave::Ribs => k += if u & 1 == 0 { -0.9 } else { 0.7 },
                    Weave::Wrap => k += if (u + v * 2 + 60).rem_euclid(3) == 0 { -1.3 } else { 0.4 },
                    Weave::Camo => {
                        let big = at((u as f32 / 2.6 + at(v / 2, 21, seed) * 3.0).floor() as i32, v / 2, seed ^ 17);
                        k = 2.5 + (big - 0.5) * 6.0 - fall * down * 0.5 + (n - 0.5) * 1.6;
                    }
                    Weave::Vein => {
                        let a = ((u as f32 * 0.9 + at(v, 31, seed) * 2.4 + v as f32 * 0.7).sin()).abs();
                        k = if a < 0.30 { 4.2 + n } else { 0.4 + n * 1.4 };
                    }
                    Weave::Rot => {
                        if n > 0.80 { k += 2.0 } else if n < 0.22 { k -= 2.0 }
                    }
                    Weave::Glass => {
                        if u == w / 3 && v == h / 4 { k = 5.0 }
                    }
                    _ => {}
                }
                let mut c = mat.at(k.round() as i32);
                if mat.fleck.1 > 0.0 && at((u as f32 / 1.7 + at(v, 41, seed) * 3.0).floor() as i32, v, seed ^ 43) < mat.fleck.1 {
                    // as light as the square was, in the other colour
                    let own = c[0] as f32 * 0.30 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11;
                    let f = [16, 8, 0].map(|s| (mat.fleck.0 >> s & 255) as f32);
                    let k = own / (f[0] * 0.30 + f[1] * 0.59 + f[2] * 0.11).max(1.0);
                    for i in 0..3 {
                        c[i] = (c[i] as f32 * 0.5 + f[i] * k * 0.5).min(255.0) as u8;
                    }
                }
                // no two squares of the same step are quite the same colour
                let q = at(u, v, seed ^ 29);
                let tint = [(q - 0.5) * 0.07, (at(u, v, seed ^ 31) - 0.5) * 0.05, (0.5 - q) * 0.07];
                for i in 0..3 {
                    c[i] = (c[i] as f32 * (1.0 + tint[i])).min(255.0) as u8;
                }
                t.put(u, v, c);
            }
        }
        t
    }

    /// Print letters over the painting: a letter to a square, rows downward, from the back of
    /// the weapon to the front. What each means is `Look::ink`.
    pub fn print(&mut self, look: &crate::look::Look, u: i32, v: i32, rows: &[&str]) {
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                if let Some(q) = look.ink(c, &self.mat) {
                    self.put(u + x as i32, v + y as i32, q);
                }
            }
        }
    }
}
