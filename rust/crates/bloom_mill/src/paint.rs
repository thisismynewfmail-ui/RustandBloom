//! Texels: what black iron, wet hose, bone-coloured castings and running steel look like, a square at a time.
//!
//! A face is painted by itself, 32 squares to the metre like everything else in the world. A stuff ([`Stuff`]) is six flat
//! colours from dark to light, a way of being worked ([`Weave`]), and what has happened to it since: what it has rusted to
//! and how far, how much has run down it, how black the fire has made it. The light is placed, not thrown: it lies high on a
//! face and does not reach into the corners. Nothing is blurred, and no colour lies between two others.
//!
//! The alpha of a texel says more than whether it is there. 0 is a hole. 255 is matter. Between 128 and 254 it shines by
//! itself, the more the lower it is ([`shine`]), as on weapons (`bloom_arms/src/paint.rs`).

use crate::dice::{at, soft};

pub type Rgba = [u8; 4];
/// Dark to light: six steps are all that any stuff has.
pub type Ramp = [u32; 6];

/// What a square is when there is nothing there but the dark inside.
pub const VOID: Rgba = [9, 8, 9, 255];
pub const HOLE: Rgba = [0; 4];

/// How a stuff is worked. `u` runs along a face, `v` down it; on a pipe `u` runs round it and `v` along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weave {
    /// As it came out of the sand: large quiet patches, a pit here and there.
    #[default]
    Cast,
    /// Sheets of so many squares, seam after seam, with rivets along every seam.
    Plate(u8),
    /// Ribs beside one another, upright: so many squares from one to the next.
    Ribs(u8),
    /// The same lying down: the rings of a hose, the turns of a worm.
    Rings(u8),
    /// Strands that run along, twist a little and lie in the dark between one another: cable, tendon.
    Sinew,
    /// Chequer plate that one walks on.
    Tread,
    /// Louvres.
    Slats,
    /// Slanting stripes in the second colour.
    Hazard(u8),
    /// Bars with nothing between them.
    Grate(u8),
    /// Wire netting, on the slant.
    Links(u8),
    /// Firebrick.
    Brick,
    /// Smooth and pale, pored, with long cracks.
    Bone,
    /// Rubbed one way until it shines.
    Brushed,
    /// Wire wound tightly round.
    Coil,
    /// Overlapping plates, one row over the next.
    Scale,
    /// Paint over iron: whole in the middle, gone at the rims.
    Enamel,
    /// Hide or webbing: a seam along both edges.
    Strap,
    /// Running metal with a skin forming on it.
    Molten,
    /// Lines of light on black.
    Screen,
    /// A tangle of thin wires.
    Nest,
}

/// Which way a face looks, for the light that is already in the paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Top,
    Upper,
    Side,
    Lower,
    Under,
}
impl Facing {
    pub fn of(n: glam::Vec3) -> Facing {
        if n.y > 0.82 { Facing::Top } else if n.y > 0.28 { Facing::Upper } else if n.y < -0.82 { Facing::Under } else if n.y < -0.28 { Facing::Lower } else { Facing::Side }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    pub ramp: Ramp,
    pub weave: Weave,
    /// what it turns into, how much of it has, 0..1, and how large the patches are, in squares
    pub rot: (Ramp, f32, f32),
    /// how much has run down it: oil, rust water, soot in rain
    pub run: f32,
    /// how black the fire has made it, from below (above nought) or from above (below it)
    pub soot: f32,
    /// how many steps lighter its upper edge is: worn bright, or wet
    pub edge: f32,
    /// 0 lit from outside only .. 1 a lamp
    pub glow: f32,
    /// 0 cloth, 0.4 iron .. 1 a mirror: how the light of the world falls on it
    pub polish: f32,
    /// how far patches wander from one step to the next
    pub grain: f32,
}

pub const RUST: Ramp = [0x2A1610, 0x43200F, 0x63300F, 0x884512, 0xA95E1C, 0xC67F32];
pub const DARK_RUST: Ramp = [0x1C110E, 0x2C1812, 0x412214, 0x5A2F17, 0x73401D, 0x8D5527];
pub const HOT: Ramp = [0xB62A08, 0xE0480A, 0xF6720E, 0xFF9C1C, 0xFFC648, 0xFFEFA0];

impl Stuff {
    pub const fn new(ramp: Ramp, weave: Weave) -> Stuff {
        Stuff { ramp, weave, rot: (RUST, 0.0, 9.0), run: 0.25, soot: 0.0, edge: 0.8, glow: 0.0, polish: 0.35, grain: 0.8 }
    }
    pub const fn weave(self, w: Weave) -> Stuff {
        Stuff { weave: w, ..self }
    }
    /// So much of it has rusted, in patches so many squares wide.
    pub const fn rust(self, share: f32, size: f32) -> Stuff {
        Stuff { rot: (self.rot.0, share, size), ..self }
    }
    /// It turns into something else than rust.
    pub const fn into(self, r: Ramp, share: f32, size: f32) -> Stuff {
        Stuff { rot: (r, share, size), ..self }
    }
    pub const fn run(self, v: f32) -> Stuff {
        Stuff { run: v, ..self }
    }
    pub const fn soot(self, v: f32) -> Stuff {
        Stuff { soot: v, ..self }
    }
    pub const fn edge(self, v: f32) -> Stuff {
        Stuff { edge: v, ..self }
    }
    pub const fn glow(self, v: f32) -> Stuff {
        Stuff { glow: v, ..self }
    }
    pub const fn polish(self, v: f32) -> Stuff {
        Stuff { polish: v, ..self }
    }
    pub const fn grain(self, v: f32) -> Stuff {
        Stuff { grain: v, ..self }
    }
    /// The same, in another colour: every step as light as it was.
    pub fn dyed(self, c: u32, k: f32) -> Stuff {
        let d = lab(c);
        Stuff { ramp: self.ramp.map(|v| { let q = lab(v); rgb([q[0], q[1] + (d[1] - q[1]) * k, q[2] + (d[2] - q[2]) * k]) }), ..self }
    }
    /// The same, lighter or darker.
    pub fn lit(self, k: f32) -> Stuff {
        let f = |r: Ramp| r.map(|v| { let q = lab(v); rgb([(q[0] * k).clamp(0.05, 0.99), q[1] * k.sqrt(), q[2] * k.sqrt()]) });
        Stuff { ramp: f(self.ramp), rot: (f(self.rot.0), self.rot.1, self.rot.2), ..self }
    }
}

/// Alpha for something that shines so much by itself.
pub fn shine(glow: f32) -> u8 {
    if glow <= 0.0 { 255 } else { 254 - (glow.min(1.0) * 126.0) as u8 }
}
/// And back again.
pub fn shines(a: u8) -> f32 {
    if a == 255 || a < 128 { 0.0 } else { (254 - a) as f32 / 126.0 }
}

fn parts(c: u32) -> [f32; 3] {
    [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32]
}
fn whole(c: [f32; 3]) -> u32 {
    let q = c.map(|v| v.round().clamp(0.0, 255.0) as u32);
    q[0] << 16 | q[1] << 8 | q[2]
}
/// A colour as an eye has it (OKLab): how light, how red rather than green, how yellow rather than blue.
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

impl Weave {
    /// It creeps by itself: metal that has not set.
    pub fn creeps(self) -> bool {
        self == Weave::Molten
    }
}

/// The painting of one face.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
    pub stuff: Stuff,
}

fn col(c: u32, a: u8) -> Rgba {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, a]
}

impl Tile {
    pub fn blank(w: i32, h: i32, stuff: Stuff) -> Tile {
        let (w, h) = (w.max(1), h.max(1));
        Tile { w, h, px: vec![HOLE; (w * h) as usize], stuff }
    }
    /// Can one see through it anywhere?
    pub fn pierced(&self) -> bool {
        self.px.iter().any(|p| p[3] < 128)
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
    /// One square of its own stuff, so far up the ramp.
    pub fn own(&self, k: i32) -> Rgba {
        col(self.stuff.ramp[k.clamp(0, 5) as usize], shine(self.stuff.glow))
    }
    /// So much lighter or darker than it is.
    pub fn lift(&mut self, u: i32, v: i32, by: f32) {
        if u >= 0 && v >= 0 && u < self.w && v < self.h {
            let i = (v * self.w + u) as usize;
            let p = self.px[i];
            if p[3] > 0 {
                let q = lab((p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32);
                self.px[i] = col(rgb([(q[0] + by * 0.055).clamp(0.03, 0.98), q[1], q[2]]), p[3]);
            }
        }
    }
    /// A frame round it, so many squares in from the rim, sunk (`by` below nought) or raised.
    pub fn frame(&mut self, rim: i32, by: f32) {
        for u in rim..self.w - rim {
            self.lift(u, rim, by);
            self.lift(u, self.h - 1 - rim, -by);
        }
        for v in rim + 1..self.h - 1 - rim {
            self.lift(rim, v, by * 0.5);
            self.lift(self.w - 1 - rim, v, -by * 0.5);
        }
    }
    /// Letters, five squares high, from a corner on.
    pub fn write(&mut self, u: i32, v: i32, s: &str, size: i32, c: Rgba) {
        let mut x = u;
        for ch in s.chars() {
            let g = letter(ch);
            for (y, row) in g.iter().enumerate() {
                for i in 0..3 {
                    if row >> (2 - i) & 1 == 1 {
                        self.rect(x + i * size, v + y as i32 * size, size, size, c);
                    }
                }
            }
            x += 4 * size;
        }
    }
    /// The same through a stencil on something old: here and there it has come off.
    pub fn stencil(&mut self, u: i32, v: i32, s: &str, size: i32, c: u32, worn: f32) {
        let was = self.clone();
        self.write(u, v, s, size, col(c, 255));
        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y) != was.get(x, y) && soft(x as f32 / 2.3, y as f32 / 2.3, 77) * 0.6 + at(x, y, 78) * 0.4 < worn {
                    self.put(x, y, was.get(x, y));
                }
            }
        }
    }

    /// Cover a face with a stuff.
    pub fn of(m: Stuff, w: i32, h: i32, way: Facing, seed: u64) -> Tile {
        let mut t = Tile::blank(w, h, m);
        let (w, h) = (t.w, t.h);
        let a = shine(m.glow);
        // where on the ramp the middle of a face lies, by which way it looks
        let mid = match way { Facing::Top => 3.3, Facing::Upper => 3.0, Facing::Side => 2.5, Facing::Lower => 1.7, Facing::Under => 1.1 };
        let upright = !matches!(way, Facing::Top | Facing::Under);
        let (sx, sy) = (at(1, 2, seed) * 400.0, at(3, 4, seed) * 400.0);
        for v in 0..h {
            for u in 0..w {
                let (x, y) = (u as f32 + sx, v as f32 + sy);
                let rim = u.min(w - 1 - u).min(v).min(h - 1 - v) as f32;
                let side = u.min(w - 1 - u) as f32;
                // the light does not reach into the corners, and lies higher rather than lower
                let shade = if w > 5 && h > 5 { ((rim + 0.5) / 5.0).min(1.0) * 1.1 - 1.1 } else { 0.0 };
                let down = if upright && h > 3 { 0.5 - v as f32 / (h - 1) as f32 } else { 0.0 };
                let patch = soft(x / 8.0, y / 6.0, seed ^ 5) * 0.68 + soft(x / 3.0, y / 2.2, seed ^ 6) * 0.32 - 0.5;
                let mut k = mid + shade + down * if h > 40 { 1.6 } else { 1.1 } + patch * 2.6 * m.grain;
                let (mut hole, mut other, mut black) = (false, false, false);
                // (where rust begins: along seams and rims, round rivets, at the foot)
                let mut sore: f32 = if rim < 2.0 { 0.16 } else { 0.0 } + if upright { (0.10 - down * 0.16).max(0.0) } else { 0.0 };
                match m.weave {
                    Weave::Cast => {
                        if at(u, v, seed ^ 21) < 0.02 { k -= 1.6; }
                    }
                    Weave::Plate(n) => {
                        let n = (n as i32).max(6);
                        let (pw, ph) = (tidy(w, n), tidy(h, n * 3 / 4));
                        let row = (v as f32 / ph) as i32;
                        // every other row begins half a sheet on, where there is room
                        let off = if row & 1 == 1 && w > n * 2 { pw * 0.5 } else { 0.0 };
                        let (pu, pv) = ((u as f32 + off).rem_euclid(pw), (v as f32).rem_euclid(ph));
                        let sheet = ((u as f32 + off) / pw).floor() as i32;
                        k += (at(sheet, row, seed ^ 9) - 0.5) * 1.3;
                        let edge = pu.min(pv);
                        if edge < 1.0 && rim >= 1.0 { k -= 1.7; sore += 0.2; }
                        else if edge < 2.0 { k += 0.7; }
                        let (lu, lv) = (pu.min(pw - pu), pv.min(ph - pv));
                        let rivet = (lu > 1.9 && lu < 3.1 && (pv as i32) % 5 == 2) || (lv > 1.9 && lv < 3.1 && (pu as i32) % 5 == 2);
                        if rivet { k += 1.8; sore += 0.1; }
                        else if ((lu > 1.9 && lu < 3.1 && (pv as i32) % 5 == 3) || (lv > 2.9 && lv < 4.1 && (pu as i32) % 5 == 2)) && edge > 1.0 { k -= 0.9; }
                    }
                    Weave::Ribs(n) => { let (d, f) = rib(u, n); k += d; if f { sore += 0.12 } }
                    Weave::Rings(n) => { let (d, f) = rib(v, n); k += d; if f { sore += 0.12 } }
                    Weave::Sinew => {
                        let lean = (soft(x / 19.0, y / 23.0, seed ^ 31) - 0.5) * 9.0;
                        let s = u as f32 + lean + (y / 17.0).sin() * 1.3;
                        let strand = (s / 3.0).floor() as i32;
                        let in_ = s.rem_euclid(3.0);
                        k += (at(strand, 3, seed) - 0.5) * 1.8 + if in_ < 1.0 { 1.0 } else if in_ < 2.0 { 0.1 } else { -2.4 };
                    }
                    Weave::Tread => {
                        let (a, b) = ((u + v).rem_euclid(6), (u - v).rem_euclid(6));
                        let cell = ((u.div_euclid(3)) + (v.div_euclid(3))) & 1 == 0;
                        if (cell && a == 2) || (!cell && b == 3) { k += 1.5; } else { k -= 0.3; }
                    }
                    Weave::Slats => k += [1.6, 0.3, -0.8, -3.0][(v % 4) as usize],
                    Weave::Hazard(n) => {
                        let n = (n as i32).max(2);
                        other = (u + v + (seed % 7) as i32).div_euclid(n) & 1 == 0;
                        k += 0.4;
                    }
                    Weave::Grate(n) => {
                        let n = (n as i32).max(2);
                        let (a, b) = (u % n == 0, v % (n * 2) == 0);
                        hole = !(a || b) && rim > 0.0;
                        k += if a { 0.6 } else { -0.4 };
                    }
                    Weave::Links(n) => {
                        let n = (n as i32).max(3);
                        let (a, b) = ((u + v).rem_euclid(n) == 0, (u - v).rem_euclid(n) == 0);
                        hole = !(a || b) && rim > 0.0;
                        k += if a && b { -1.0 } else if a { 0.9 } else { 0.0 };
                    }
                    Weave::Brick => {
                        let row = v.div_euclid(4);
                        let x0 = u + if row & 1 == 1 { 4 } else { 0 };
                        k += (at(x0.div_euclid(8), row, seed ^ 3) - 0.5) * 2.4;
                        if v % 4 == 3 || x0 % 8 == 7 { k -= 1.9; } else if v % 4 == 0 { k += 0.7; }
                    }
                    Weave::Bone => {
                        let crack = (soft(x / 9.0, y / 21.0, seed ^ 41) - 0.5).abs();
                        if crack < 0.018 { k -= 2.2; }
                        if at(u, v, seed ^ 42) < 0.035 { k -= 1.3; }
                        k += (soft(x / 13.0, y / 17.0, seed ^ 43) - 0.5) * 1.6;
                    }
                    Weave::Brushed => {
                        let run = at((u as f32 / 7.0 + at(v, 7, seed) * 9.0).floor() as i32, v, seed ^ 3);
                        k += if run < 0.28 { -0.9 } else if run > 0.78 { 1.1 } else { 0.0 };
                    }
                    Weave::Coil => { k += if (v + u / 9) & 1 == 0 { 1.0 } else { -1.2 }; k += (at((u as f32 / 5.0) as i32, v, seed) - 0.5) * 0.9; }
                    Weave::Scale => {
                        let row = v.div_euclid(4);
                        let x0 = (u + if row & 1 == 1 { 3 } else { 0 }).rem_euclid(6);
                        let y0 = v.rem_euclid(4);
                        k += (at((u + if row & 1 == 1 { 3 } else { 0 }).div_euclid(6), row, seed) - 0.5) * 1.2;
                        k += if y0 == 3 || (y0 == 2 && (x0 == 0 || x0 == 5)) { -2.0 } else if y0 == 0 { -0.7 } else if (2..=3).contains(&x0) { 0.9 } else { 0.2 };
                    }
                    Weave::Enamel => { k = k * 0.55 + 1.75; sore += if rim < 3.0 { 0.20 } else { 0.0 }; }
                    Weave::Strap => {
                        if side == 1.0 && v % 3 != 0 || rim == 1.0 && h < w && u % 3 != 0 { k += 1.6; }
                        if side == 0.0 || (h < w && rim == 0.0) { k -= 1.0; }
                    }
                    Weave::Molten => {
                        let skin = soft(x / 7.0, y / 7.0, seed ^ 51) * 0.62 + soft(x / 2.6, y / 2.6, seed ^ 52) * 0.38;
                        k = 5.6 - ((skin - 0.42).max(0.0) * 15.0);
                        black = skin > 0.71;
                    }
                    Weave::Screen => {
                        let on = at((u as f32 / 3.0 + at(v / 2, 5, seed) * 5.0) as i32, v / 2, seed) > 0.45 && v % 2 == 0 && u > 1 && u < w - 2 && v > 1 && v < h - 2;
                        k = if on { 4.4 } else { 0.0 };
                        black = !on;
                    }
                    Weave::Nest => {
                        let (a, b, c) = (soft(x / 5.0, y / 3.0, seed ^ 61), soft(x / 3.0, y / 6.0, seed ^ 62), soft(x / 4.0, y / 4.0, seed ^ 63));
                        let near = (a - 0.5).abs().min((b - 0.5).abs()).min((c - 0.5).abs());
                        k = if near < 0.05 { 4.4 } else if near < 0.11 { 2.6 } else { 0.4 };
                        other = (a - 0.5).abs() < 0.05 && at((x / 11.0) as i32, 0, seed) > 0.4;
                    }
                }
                if hole {
                    continue;
                }
                // the upper edge is worn, and catches what light there is
                if v == 0 && h > 1 && !matches!(way, Facing::Under | Facing::Lower) { k += m.edge; }
                if v == h - 1 && h > 2 && upright { k -= m.edge * 0.7; }
                if side == 0.0 && w > 2 && upright { k += m.edge * 0.35; }
                // rust: in patches with a hard edge, that grow from where water stands
                let mut ramp = if other { &m.rot.0 } else { &m.ramp };
                let striped = matches!(m.weave, Weave::Hazard(_) | Weave::Nest);
                if m.rot.1 > 0.0 && !striped && !matches!(m.weave, Weave::Molten | Weave::Screen) {
                    let s = m.rot.2.max(2.0);
                    // (two by two, so that no square lies about by itself)
                    let (bu, bv) = ((x / 2.0).floor() * 2.0, y);
                    let n = soft(bu / s, bv / s, seed ^ 71) * 0.62 + soft(bu / (s * 0.45), bv / (s * 0.45), seed ^ 72) * 0.38;
                    // (what runs down from it runs straight down)
                    let trail = if upright { (soft(bu / 2.2, y / (s * 3.4), seed ^ 74) - 0.66).max(0.0) * 1.1 } else { 0.0 };
                    let eaten = n + sore * 0.7 + trail - (1.0 - m.rot.1) * 0.94;
                    if eaten > 0.0 {
                        ramp = &m.rot.0;
                        // dark where it begins, and lighter the longer it has been at it
                        k = k * 0.55 + 0.95 + if eaten < 0.035 { -1.3 } else { ((eaten - 0.03) * 5.5).min(1.2) } + (soft(x / 3.2, y / 2.4, seed ^ 75) - 0.5) * 1.7;
                    }
                }
                if striped && m.rot.1 > 0.0 && soft(x / 3.0, y / 3.0, seed ^ 76) * 0.7 + at(u, v, seed ^ 77) * 0.3 < m.rot.1 * 0.6 + sore * 0.4 {
                    k -= 1.8;
                }
                // what has run down it
                if upright && m.run > 0.0 {
                    let from = soft(x / 1.6, y / 29.0, seed ^ 81);
                    if from > 1.0 - 0.42 * m.run { k -= 1.2 + (from - 0.8).max(0.0) * 3.0; }
                }
                if m.soot != 0.0 {
                    let q = if m.soot > 0.0 { v as f32 / h.max(2) as f32 } else { 1.0 - v as f32 / h.max(2) as f32 };
                    k -= (q * 1.25 - 0.15 + (soft(x / 5.0, y / 4.0, seed ^ 91) - 0.5) * 0.9).max(0.0) * m.soot.abs() * 4.2;
                }
                let step = (k + (at(u / 3, v, seed ^ 99) - 0.5) * 0.35).round().clamp(0.0, 5.0) as usize;
                let c = if black { if m.weave == Weave::Molten { col(0x3A1208, shine(0.12)) } else { col(m.ramp[0], 255) } } else { col(ramp[step], if m.weave == Weave::Molten { shine(0.25 + 0.15 * step as f32) } else { a }) };
                t.px[(v * w + u) as usize] = c;
            }
        }
        t
    }
}

/// So many squares to a sheet that they come out even.
fn tidy(long: i32, n: i32) -> f32 {
    long as f32 / (long as f32 / n as f32).round().max(1.0)
}
/// How a rib is lit across its width, and whether this is the groove beside it.
fn rib(at: i32, n: u8) -> (f32, bool) {
    let n = (n as i32).max(2);
    let i = at.rem_euclid(n);
    match n {
        2 => ([0.9, -1.3][i as usize], i == 1),
        3 => ([1.2, 0.0, -2.0][i as usize], i == 2),
        4 => ([0.6, 1.4, -0.4, -2.4][i as usize], i == 3),
        _ => {
            let q = i as f32 / (n - 1) as f32;
            (if i == n - 1 { -2.6 } else { (1.0 - (q * 1.35 - 0.35).abs() * 1.9) * 1.8 }, i == n - 1)
        }
    }
}

/// Letters and figures, three squares by five.
fn letter(c: char) -> [u8; 5] {
    match c.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [3, 4, 4, 4, 3], 'D' => [6, 5, 5, 5, 6], 'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4], 'G' => [3, 4, 5, 5, 3], 'H' => [5, 5, 7, 5, 5], 'I' => [7, 2, 2, 2, 7], 'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7], 'M' => [5, 7, 7, 5, 5], 'N' => [6, 5, 5, 5, 5], 'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4], 'Q' => [2, 5, 5, 6, 3], 'R' => [6, 5, 6, 5, 5], 'S' => [3, 4, 2, 1, 6], 'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7], 'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5], 'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7], '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [6, 1, 2, 4, 7], '3' => [6, 1, 2, 1, 6],
        '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 6, 1, 6], '6' => [3, 4, 7, 5, 7], '7' => [7, 1, 2, 2, 2], '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 6], '-' => [0, 0, 7, 0, 0], '.' => [0, 0, 0, 0, 2], ':' => [0, 2, 0, 2, 0], '/' => [1, 1, 2, 4, 4],
        '!' => [2, 2, 2, 0, 2], '+' => [0, 2, 7, 2, 0], '>' => [4, 2, 1, 2, 4], '<' => [1, 2, 4, 2, 1], '%' => [5, 1, 2, 4, 5], '?' => [6, 1, 2, 0, 2],
        '\'' => [2, 2, 0, 0, 0], ',' => [0, 0, 0, 2, 4], '=' => [0, 7, 0, 7, 0], '#' => [5, 7, 5, 7, 5], '*' => [5, 2, 5, 0, 0],
        _ => [0; 5],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stuff;

    /// The same face comes out the same every time, and holes and lamps are told by their alpha alone.
    #[test]
    fn a_face_is_painted_the_same_twice() {
        for (n, m) in stuff::ALL {
            let (a, b) = (Tile::of(*m, 40, 26, Facing::Side, 9), Tile::of(*m, 40, 26, Facing::Side, 9));
            assert_eq!(a, b, "{n}");
            assert!(a.px.iter().any(|p| p[3] > 0), "there is nothing left of {n}");
        }
    }
    /// Every ramp goes from dark to light.
    #[test]
    fn every_stuff_goes_from_dark_to_light() {
        for (n, m) in stuff::ALL {
            for r in [m.ramp, m.rot.0] {
                assert!(r.windows(2).all(|w| lab(w[1])[0] > lab(w[0])[0] + 0.01), "{n}: {:?}", r.map(|c| lab(c)[0]));
            }
        }
    }
}
