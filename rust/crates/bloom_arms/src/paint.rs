//! Texels: what brass, walnut and star-metal look like, a square at a time.
//!
//! Every face of every part is painted by itself, one square to the unit, the way the reference pictures are. This is
//! what came of measuring them, face by face, and what everything in here keeps to:
//!
//! * A material is six flat colours, each a small and even step from the next ([`tidy`]). There is nothing in between.
//! * The light is placed, not thrown. It lies a little above the middle of a face and goes down from there, step by
//!   step, to the foot and to both ends ([`Tile::of`]).
//! * Where one step ends and the next begins may wander by a square. No square is ever more than one step from where
//!   the light would have it, unless somebody put it there on purpose.
//! * What sets one part off from the next is another material, not a wilder painting of the same one.
//! * How a thing is worked (`weave.rs`), what is laid over all of it (`skin.rs`) and what is stamped on it (`mark.rs`)
//!   is drawn. Dice say which, and where it begins; they never strew squares about.
//!
//! The alpha of a texel says more than whether it is there. 0 is a hole. 255 is matter. Between
//! 128 and 254 it shines by itself, the more the lower it is (`shine`).

use crate::dice::{at, Dice};
use crate::weave;
pub use crate::weave::Weave;

pub type Rgba = [u8; 4];

/// Dark to light: six steps are all that any material has.
pub type Ramp = [u32; 6];

/// What a material is there for on a weapon: which of the eight of a [`crate::look::Look`] it came out of. It stays with it
/// whatever a part does to it, so that a pattern knows what it may be laid over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Role {
    /// a part brought it along itself
    #[default]
    Own,
    Metal,
    Dark,
    Trim,
    Wood,
    Wrap,
    Blade,
    Accent,
    Glow,
}
impl Role {
    pub const fn bit(self) -> u16 {
        1 << self as u16
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat {
    pub ramp: Ramp,
    /// how much of the ramp is spent on going from the top of a face to its foot
    pub fall: f32,
    /// how far the edge of a patch may wander: 0 drawn with a ruler, 1 by hand
    pub grain: f32,
    /// how long, along the piece, a patch is
    pub clump: f32,
    /// how many steps lighter the upper arris is
    pub edge: f32,
    /// how many steps lighter the middle of a piece is than its two ends
    pub belly: f32,
    /// another colour, as light as its own, that some of the patches are in, and how large a share of them
    pub fleck: (u32, f32),
    pub weave: Weave,
    /// 0 lit from outside only .. 1 a lamp
    pub glow: f32,
    /// 0 cloth, 0.15 wood, 0.4 iron .. 1 a mirror. This is about the paint alone (`stride`): what shines has further to go from its
    /// dark steps to its light ones. How the light of the world falls on it is the same for all of them (`godot/shaders/arms.gdshader`).
    pub sheen: f32,
    pub role: Role,
}
impl Mat {
    pub const fn new(ramp: Ramp) -> Mat {
        Mat { ramp, fall: 0.44, grain: 0.85, clump: 1.6, edge: 0.3, belly: 1.0, fleck: (0, 0.0), weave: Weave::Plain, glow: 0.0, sheen: 0.4, role: Role::Own }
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
    pub const fn sheen(self, v: f32) -> Mat {
        Mat { sheen: v, ..self }
    }
    pub const fn role(self, r: Role) -> Mat {
        Mat { role: r, ..self }
    }
    /// One square of it, so far up the ramp.
    pub fn at(&self, i: i32) -> Rgba {
        self.of(self.ramp[i.clamp(0, 5) as usize])
    }
    fn of(&self, c: u32) -> Rgba {
        [(c >> 16) as u8, (c >> 8) as u8, c as u8, shine(self.glow)]
    }
    /// The other colour it is in here and there: every step as light as its own, and the more like the other the nearer that
    /// is to being as light. (Yellow in the dark is not yellow, it is mud.)
    pub fn other(&self) -> Ramp {
        if self.fleck.1 <= 0.0 {
            return self.ramp;
        }
        let f = lab(self.fleck.0);
        self.ramp.map(|c| {
            let q = lab(c);
            let k = 0.8 * (1.0 - ((q[0] - f[0]).abs() - 0.05).max(0.0) * 5.0).max(0.0);
            rgb([q[0], q[1] + (f[1] - q[1]) * k, q[2] + (f[2] - q[2]) * k])
        })
    }
    /// Every colour of it moved toward another by a share.
    pub fn stained(&self, c: u32, k: f32) -> Mat {
        Mat { ramp: tidy(self.ramp.map(|v| blend(v, c, k)), self.sheen), fleck: (blend(self.fleck.0, c, k), self.fleck.1), ..*self }
    }
    /// The same thing, lighter or darker, and with more or less colour in it.
    pub fn toned(&self, light: f32, sat: f32) -> Mat {
        Mat { ramp: tidy(self.ramp.map(|v| tone(v, light, sat)), self.sheen), fleck: (tone(self.fleck.0, light, sat), self.fleck.1), ..*self }
    }
    /// The same with its colour turned round the wheel by so many degrees.
    pub fn turned(&self, deg: f32) -> Mat {
        Mat { ramp: tidy(self.ramp.map(|v| spin(v, deg)), self.sheen), fleck: (spin(self.fleck.0, deg), self.fleck.1), ..*self }
    }
    /// How light the middle of it is, 0 .. 1, as an eye has it.
    pub fn light(&self) -> f32 {
        (lab(self.ramp[2])[0] + lab(self.ramp[3])[0]) * 0.5
    }
    /// How far apart two materials are to look at: below 0.08 nobody sees where one ends and the other begins.
    pub fn apart(&self, o: &Mat) -> f32 {
        let (a, b) = (lab(blend(self.ramp[2], self.ramp[3], 0.5)), lab(blend(o.ramp[2], o.ramp[3], 0.5)));
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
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

/// A colour as an eye has it (OKLab): how light, how red rather than green, how yellow rather than blue. The same distance
/// anywhere in it looks the same.
pub fn lab(c: u32) -> [f32; 3] {
    let p = parts(c).map(|v| { let v = v / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } });
    let q = [0.412_221_46 * p[0] + 0.536_332_55 * p[1] + 0.051_445_995 * p[2], 0.211_903_5 * p[0] + 0.680_699_5 * p[1] + 0.107_396_96 * p[2], 0.088_302_46 * p[0] + 0.281_718_85 * p[1] + 0.629_978_7 * p[2]].map(f32::cbrt);
    [0.210_454_26 * q[0] + 0.793_617_8 * q[1] - 0.004_072_047 * q[2], 1.977_998_5 * q[0] - 2.428_592_2 * q[1] + 0.450_593_7 * q[2], 0.025_904_037 * q[0] + 0.782_771_77 * q[1] - 0.808_675_77 * q[2]]
}
pub fn rgb(c: [f32; 3]) -> u32 {
    let q = [c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2], c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2], c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]].map(|v| v * v * v);
    whole([4.076_741_7 * q[0] - 3.307_711_6 * q[1] + 0.230_969_94 * q[2], -1.268_438 * q[0] + 2.609_757_4 * q[1] - 0.341_319_38 * q[2], -0.004_196_086_3 * q[0] - 0.703_418_6 * q[1] + 1.707_614_7 * q[2]].map(|v| {
        let v = v.clamp(0.0, 1.0);
        255.0 * if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    }))
}

/// How far one step of a ramp may be from the next, by how much the thing shines: near enough to be one material, far
/// enough that every square can be seen by itself.
pub const fn stride(sheen: f32) -> [f32; 2] {
    // (what mirrors the sky goes from nearly black to nearly white, and is believed)
    [0.034, 0.062 + 0.040 * if sheen > 0.5 { (sheen - 0.5) * 2.0 } else { 0.0 }]
}
/// Set the six steps of a ramp right: each lighter than the last, none so near it that one cannot see it, none so far that
/// it shouts. What the colours are, and how light the middle of it is, stays as it was.
pub fn tidy(r: Ramp, sheen: f32) -> Ramp {
    let [near, far] = stride(sheen);
    let q = r.map(lab);
    let mut l = q.map(|c| c[0]);
    let mid = (l[2] + l[3]) * 0.5;
    for i in 1..6 {
        l[i] = l[i - 1] + (q[i][0] - q[i - 1][0]).clamp(near, far);
    }
    let mut off = mid - (l[2] + l[3]) * 0.5;
    // not down into the black, where everything is alike, and not up into the white
    off += (0.195 - (l[0] + off)).max(0.0);
    off -= (l[5] + off - 0.985).max(0.0);
    let mut out = [0; 6];
    for i in 0..6 {
        let now = l[i] + off;
        let k = (now / q[i][0].max(0.02)).clamp(0.5, 1.6).sqrt();
        out[i] = rgb([now, q[i][1] * k, q[i][2] * k]);
    }
    out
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
    pub way: Facing,
    /// which step of the ramp each square is, as long as it is the material's own; `DRAWN` for what somebody has put there
    pub step: Vec<i8>,
    /// And who has been at it all the same: 0 nobody; 1 somebody who drew something in the material's own colours, as blades are
    /// drawn (a skin goes over that as over the rest, and keeps its light and dark); 2 and 3 a skin, with its first and with its
    /// second material. A mark wants a place that is all of one kind.
    pub by: Vec<u8>,
}

/// What a square is when there is nothing there but the dark inside.
pub const VOID: Rgba = [14, 12, 12, 255];
pub const HOLE: Rgba = [0; 4];
/// Not the material's own square any more: nothing is laid over it afterwards.
pub const DRAWN: i8 = -1;

impl Tile {
    pub fn blank(w: i32, h: i32, mat: Mat) -> Tile {
        let n = (w.max(1) * h.max(1)) as usize;
        Tile { w: w.max(1), h: h.max(1), px: vec![HOLE; n], mat, way: Facing::Side, step: vec![DRAWN; n], by: vec![0; n] }
    }
    pub fn get(&self, u: i32, v: i32) -> Rgba {
        self.px[(v.clamp(0, self.h - 1) * self.w + u.clamp(0, self.w - 1)) as usize]
    }
    fn place(&self, u: i32, v: i32) -> Option<usize> {
        (u >= 0 && v >= 0 && u < self.w && v < self.h).then(|| (v * self.w + u) as usize)
    }
    /// The step a square is on, if it is still the material's own.
    pub fn step(&self, u: i32, v: i32) -> Option<i32> {
        self.place(u, v).map(|i| self.step[i]).filter(|s| *s != DRAWN).map(|s| s as i32)
    }
    /// Is nothing there yet but the material as it comes?
    pub fn bare(&self, u: i32, v: i32) -> bool {
        self.place(u, v).is_some_and(|i| self.step[i] != DRAWN && self.by[i] == 0)
    }
    /// Draw a square, on purpose.
    pub fn put(&mut self, u: i32, v: i32, c: Rgba) {
        if let Some(i) = self.place(u, v) {
            (self.px[i], self.step[i]) = (c, DRAWN);
        }
    }
    /// The material's own, so many steps up: what is laid over it later is laid over this as well.
    pub fn own(&mut self, u: i32, v: i32, k: i32) {
        if let Some(i) = self.place(u, v) {
            (self.px[i], self.step[i], self.by[i]) = (self.mat.at(k), k.clamp(0, 5) as i8, 0);
        }
    }
    /// The same, but it is a drawing for all that.
    pub fn drawn(&mut self, u: i32, v: i32, k: i32) {
        self.own(u, v, k);
        if let Some(i) = self.place(u, v) {
            self.by[i] = 1;
        }
    }
    /// So many steps lighter (or darker) than it is; nothing at all, if it is not the material's own.
    pub fn lift(&mut self, u: i32, v: i32, by: i32) {
        let Some((k, i)) = self.step(u, v).zip(self.place(u, v)) else { return };
        let who = self.by[i];
        if who < 2 {
            self.own(u, v, k + by);
            self.by[i] = who;
            return;
        }
        // (a skin's colours are not known here, but a step is a step)
        let (to, p) = ((k + by).clamp(0, 5), self.px[i]);
        let q = lab((p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32);
        let c = rgb([(q[0] + 0.05 * (to - k) as f32).clamp(0.17, 0.97), q[1], q[2]]);
        (self.px[i], self.step[i]) = ([(c >> 16) as u8, (c >> 8) as u8, c as u8, p[3]], to as i8);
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
        t.way = way;
        let seed = d.next();
        let k = weave::woven(&mat, &lit(&mat, t.w, t.h, way, seed), t.w, t.h, seed);
        let other = mat.other();
        for v in 0..t.h {
            for u in 0..t.w {
                let i = (v * t.w + u) as usize;
                // whole patches of the other colour, two squares and more, each on a row of its own
                let odd = mat.fleck.1 > 0.0 && at((u as f32 / (0.6 + mat.clump) + at(v, 41, seed) * 3.0).floor() as i32, v, seed ^ 43) < mat.fleck.1;
                t.step[i] = k[i];
                t.px[i] = mat.of(if odd { other[k[i] as usize] } else { mat.ramp[k[i] as usize] });
            }
        }
        t
    }

    /// Print letters over the painting: a letter to a square, rows downward, from the back of
    /// the weapon to the front. What each means is `Look::ink`.
    pub fn print(&mut self, look: &crate::look::Look, u: i32, v: i32, rows: &[&str]) {
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                let (a, b) = (u + x as i32, v + y as i32);
                // (`+` and `-`: what is there, a step lighter or darker)
                match c {
                    '+' => self.lift(a, b, 1),
                    '-' => self.lift(a, b, -1),
                    '0'..='5' => self.drawn(a, b, c as i32 - '0' as i32),
                    _ => if let Some(q) = look.ink(c, &self.mat) {
                        self.put(a, b, q);
                    }
                }
            }
        }
    }
}

/// Where the light lies on a face: for every square, how far up the ramp, before anybody has worked the thing.
pub struct Lit {
    /// as it would be without a hand in it
    pub plan: Vec<f32>,
    /// and how far each square wanders from that, -1 .. 1
    pub stray: Vec<f32>,
    pub way: Facing,
}
fn lit(mat: &Mat, w: i32, h: i32, way: Facing, seed: u64) -> Lit {
    // where on the ramp the middle of a face lies, by which way it looks
    let mid = match way { Facing::Top => 3.6, Facing::Upper => 3.1, Facing::Side => 2.6, Facing::Lower => 1.6, Facing::Under => 1.2, Facing::End => 2.4 };
    // on top and underneath there is no up and down to grow darker by
    let fall = match way { Facing::Top | Facing::Under => 0.0, Facing::Upper => mat.fall * 0.9, Facing::Lower => mat.fall * 0.6, _ => mat.fall } * 5.0;
    let (mut plan, mut stray) = (Vec::with_capacity((w * h) as usize), Vec::with_capacity((w * h) as usize));
    // (a little toward the muzzle or toward the shoulder, but not twice in the same place)
    let spot = 0.40 + 0.24 * at(3, 5, seed);
    for v in 0..h {
        for u in 0..w {
            let down = if h > 1 { v as f32 / (h - 1) as f32 - 0.5 } else { 0.0 };
            let mut k = mid - fall * down;
            if w > 3 {
                // the light sits on the middle of a piece, and does not reach its ends
                let q = (u as f32 + 0.5) / w as f32 - spot;
                let q = (q / if q < 0.0 { spot } else { 1.0 - spot }).abs();
                k += mat.belly * (0.55 - q * q * 1.45);
            }
            if h > 3 && matches!(way, Facing::Top | Facing::Under | Facing::End) {
                let q = ((v as f32 + 0.5) / h as f32 - 0.5).abs() * 2.0;
                k += mat.belly * 0.6 * (0.45 - q * q * 1.2);
            }
            if v == 0 && h > 1 && !matches!(way, Facing::Under | Facing::Lower) {
                k += mat.edge;
            }
            if v == h - 1 && h > 2 && matches!(way, Facing::Side | Facing::Lower | Facing::End) {
                k -= mat.edge * 0.6;
            }
            plan.push(k);
            // patches slide from row to row, so that they never line up into bricks
            let run = (u as f32 / mat.clump.max(1.0) + at(v, 1, seed) * 5.0).floor() as i32;
            stray.push(((at(run, v, seed ^ 11) * 0.7 + at(run, v / 2, seed ^ 13) * 0.3) - 0.5) * 2.0);
        }
    }
    Lit { plan, stray, way }
}

/// How cleanly something is painted, in the numbers the reference pictures were measured in. Each is a middle value over
/// all faces that are large enough to have one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clean {
    pub faces: usize,
    /// how many colours one face has. (The pictures: 5 to 8)
    pub colours: f32,
    /// share of neighbours that are of one colour (0.15 to 0.45)
    pub same: f32,
    /// how far those are apart that are not (0.03 to 0.06)
    pub step: f32,
    /// from the darkest to the lightest square of a face (0.10 to 0.30)
    pub range: f32,
    /// share of squares that lie further than two steps from every neighbour (nought)
    pub strewn: f32,
}
/// Only what the material has painted by itself counts: a vent or a letter is meant to stand out.
pub fn measure<'a>(tiles: impl Iterator<Item = &'a Tile>) -> Clean {
    let mut all: [Vec<f32>; 5] = Default::default();
    for t in tiles.filter(|t| t.w >= 4 && t.h >= 3 && (0..t.w * t.h).filter(|i| t.bare(i % t.w, i / t.w)).count() >= 12) {
        let c = |u: i32, v: i32| t.bare(u, v).then(|| { let p = t.get(u, v); (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 });
        let mut hues: Vec<u32> = vec![];
        let (mut same, mut n, mut steps, mut strewn, mut own) = (0, 0, vec![], 0, 0);
        let (mut lo, mut hi) = (1.0f32, 0.0f32);
        for v in 0..t.h {
            for u in 0..t.w {
                let Some(q) = c(u, v) else { continue };
                own += 1;
                if !hues.contains(&q) {
                    hues.push(q);
                }
                let a = lab(q);
                (lo, hi) = (lo.min(a[0]), hi.max(a[0]));
                let far = |b: u32| { let b = lab(b); ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() };
                for (x, y) in [(u + 1, v), (u, v + 1)] {
                    if let Some(b) = c(x, y) {
                        n += 1;
                        if b == q { same += 1 } else { steps.push(far(b)) }
                    }
                }
                let round: Vec<f32> = [(u + 1, v), (u - 1, v), (u, v + 1), (u, v - 1)].iter().filter_map(|(x, y)| c(*x, *y)).map(far).collect();
                strewn += (round.len() > 2 && round.iter().all(|d| *d > 0.13)) as usize;
            }
        }
        steps.sort_by(f32::total_cmp);
        for (to, x) in all.iter_mut().zip([hues.len() as f32, same as f32 / n.max(1) as f32, steps.get(steps.len() / 2).copied().unwrap_or(0.0), hi - lo, strewn as f32 / own as f32]) {
            to.push(x);
        }
    }
    let mut mid = |i: usize| { let v = &mut all[i]; v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) };
    let (colours, same, step, range) = (mid(0), mid(1), mid(2), mid(3));
    let s = &all[4];
    Clean { faces: s.len(), colours, same, step, range, strewn: s.iter().sum::<f32>() / s.len().max(1) as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finish::FINISHES;
    use crate::{Maker, Piece};

    /// Every ramp there is goes from dark to light in even steps, begins above the black where everything is alike, and stays
    /// that way whatever a finish does to it.
    #[test]
    fn every_material_is_six_even_steps() {
        let mut bad = vec![];
        let mut look = |name: &str, m: &Mat| {
            let l = m.ramp.map(|c| lab(c)[0]);
            let [near, far] = stride(m.sheen);
            // (what shines by itself may go further from one step to the next)
            let far = far + 0.016 + if m.glow > 0.0 { 0.03 } else { 0.0 };
            if l.windows(2).any(|w| !(near - 0.008..=far).contains(&(w[1] - w[0]))) || l[0] < 0.17 {
                bad.push(format!("{name}: {}", l.map(|l| format!("{l:.3}")).join(" ")));
            }
        };
        for (n, m) in crate::coats::mats() {
            look(n, m);
            look(&format!("{n}, darker"), &m.toned(0.6, 0.8));
            look(&format!("{n}, stained"), &m.stained(0x3A2A1E, 0.5));
        }
        for f in FINISHES {
            let k = (f.look)(&mut Dice::new(3));
            [("metal", k.metal), ("dark", k.dark), ("trim", k.trim), ("wood", k.wood), ("wrap", k.wrap), ("blade", k.blade), ("accent", k.accent)].iter().for_each(|(n, m)| look(&format!("{} of \"{}\"", n, f.id), m));
        }
        assert!(bad.is_empty(), "steps too near one another, too far, or lost in the black:\n{}", bad.join("\n"));
    }

    /// What sets one part off from the next is that it is made of something else: whatever has nothing to stand out against
    /// is mud, however well it is painted.
    #[test]
    fn nobody_paints_everything_in_one_colour() {
        let mut bad = std::collections::BTreeMap::<String, f32>::new();
        for (i, f) in FINISHES.iter().enumerate() {
            for k in 0..8 {
                let l = (f.look)(&mut Dice::new(k * 31 + i as u64));
                let (dark, trim, accent) = (l.metal.apart(&l.dark), l.metal.apart(&l.trim), l.metal.apart(&l.accent));
                for (what, far, least) in [("metal and dark", dark, 0.035), ("metal and whichever of trim and accent is further from it", trim.max(accent), 0.10), ("dark and trim", l.dark.apart(&l.trim), 0.06)] {
                    if far < least {
                        let e = bad.entry(format!("{:?} \"{}\": {what}, {least} at least", f.maker, f.id)).or_insert(1.0);
                        *e = e.min(far);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} are too much alike:\n{}", bad.len(), bad.iter().map(|(b, f)| format!("{b}, and it is {f:.3}")).collect::<Vec<_>>().join("\n"));
    }

    /// As clean as the pictures it was all measured from (`measure`).
    #[test]
    fn it_is_as_clean_as_the_pictures() {
        for m in Maker::ALL {
            let mut d = Dice::new(17);
            let b: Vec<_> = m.makes().iter().flat_map(|(c, _)| (0..5).map(|g| Piece::forge(*m, *c, g, &mut d)).collect::<Vec<_>>()).map(|p| p.build()).collect();
            let q = measure(b.iter().flat_map(|b| &b.tiles));
            assert!((3.0..=9.0).contains(&q.colours) && (0.10..=0.62).contains(&q.same) && (0.025..=0.085).contains(&q.step) && (0.07..=0.34).contains(&q.range) && q.strewn < 0.006, "{m:?} paints like this: {q:?}");
        }
    }

    /// The same piece is painted the same way every time, and no square is anything but one of its material's colours.
    #[test]
    fn nothing_lies_between_two_steps() {
        for (n, m) in crate::coats::mats() {
            let (a, b) = (Tile::of(*m, 14, 6, Facing::Side, &mut Dice::new(4)), Tile::of(*m, 14, 6, Facing::Side, &mut Dice::new(4)));
            assert_eq!(a, b, "{n}");
            let all: Vec<Rgba> = m.ramp.iter().chain(&m.other()).map(|c| m.of(*c)).collect();
            assert!(a.px.iter().all(|p| all.contains(p)), "{n} has colours of nobody's");
        }
    }
}
