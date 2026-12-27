//! What the outside of a part looks like, and what use and neglect make of it.
//!
//! Whoever draws a model says of every texel only what is there when it is new: a colour, what it is made of, and how
//! far it is to the nearest seam (`Ink`). Everything after that is the same for all of them and is done here, the way
//! `body::paint` does it for clothes: light from form, the sheen of what it is made of, and then what has happened to it.
//! Five is out of the box. Four has been handled. Three has been in use for years: chips down to the primer, dirt in
//! every seam. Two is cracked, stained, mended with tape, and one can see in. One is a frame with some shell still on it.

use super::book::{Badge, Livery, Paint, SPRAYS};
use super::kit::{bank, sheet, Dab};
use super::{Limb, Seat, Soil};
use crate::body::paint::{each, Layer, Part, Tx, GLOW};
use crate::color::{Canvas, Ramp, Rgb};
use crate::noise::tile_value;
use crate::rng::hash01;

/// What something is made of: how it takes the light, and how it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    /// fired and glazed: it chips and crazes
    Porcelain,
    /// pressed and sprayed: it scratches, and rusts where it is scratched
    Enamel,
    /// moulded: it scuffs and yellows
    Plastic,
    Metal,
    Rubber,
    Timber,
    Cloth,
    Glass,
    Lamp,
}

/// One texel, as it left the works.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub c: Rgb,
    pub s: Stuff,
    /// texels to the nearest seam or edge: dirt gathers there, and chips start there
    pub seam: f32,
    /// steps lighter or darker than its colour, before anything else
    pub up: f32,
}
impl Ink {
    pub fn new(c: Rgb, s: Stuff) -> Ink {
        Ink { c, s, seam: 9.0, up: 0.0 }
    }
    pub fn seam(self, d: f32) -> Ink {
        Ink { seam: self.seam.min(d), ..self }
    }
    pub fn lit(self, up: f32) -> Ink {
        Ink { up: self.up + up, ..self }
    }
}

/// The colours of a part as this casting of it came out, or as somebody has sprayed it since.
#[derive(Clone, Copy, Debug)]
pub struct Tints {
    pub shell: Rgb,
    pub second: Rgb,
    pub trim: Rgb,
    pub joint: Rgb,
    pub rubber: Rgb,
    pub glow: Rgb,
    pub primer: Rgb,
}
pub fn tints(l: &Limb, p: &Paint) -> Tints {
    let mut shell = Rgb::hex(p.shell);
    if let Some((_, c)) = (l.coat as usize).checked_sub(1).and_then(|i| SPRAYS.get(i)) {
        shell = Rgb::hex(*c);
    }
    // warmer or cooler: porcelain goes toward cream, paint only a shade
    let t = l.cast(0);
    let [light, a, b] = shell.lab();
    let pale = ((light - 0.80) / 0.12).clamp(0.0, 1.0);
    shell = Rgb::from_lab([light - 0.008 * t.abs(), a + t * 0.0022 * pale, b + t * (0.0035 + 0.0125 * pale)]);
    let old = (5 - l.grade.min(5)) as f32;
    // (plastic yellows and paint goes chalky)
    let fade = |c: Rgb| { let [li, a, b] = c.lab(); let k = 1.0 - 0.06 * old; Rgb::from_lab([li + 0.004 * old * if li < 0.6 { 1.0 } else { -1.0 }, a * k, b * k + 0.0022 * old]) };
    Tints {
        shell: fade(shell), second: fade(Rgb::hex(p.second)), trim: fade(Rgb::hex(p.trim)), joint: Rgb::hex(p.joint), rubber: Rgb::hex(p.rubber), glow: Rgb::hex(p.glow),
        primer: if light > 0.75 { Rgb::hex(0x9A8E80) } else { Rgb::hex(0x7E8488) },
    }
}

/// One brick of a wall of them, `w` by `h`, no two courses in line: a number for whichever this point is in.
pub fn brick(seed: u64, x: i32, y: i32, w: i32, h: i32, k: i64) -> f32 {
    let r = y.div_euclid(h);
    let x = x + (hash01(seed, &[r as i64, k, 77]) * w as f32) as i32;
    hash01(seed, &[x.div_euclid(w) as i64, r as i64, k])
}
/// What the years leave on anything: square blots, small ones and larger ones lying over each other, thickest where there
/// are some already. Which of the four `BARE` it is down to at a point, if any. `a` is `age`, `more` how much harder than
/// usual its life has been.
pub fn blot(seed: u64, x: i32, y: i32, a: f32, more: f32) -> Option<usize> {
    if a < 0.55 {
        return None;
    }
    let much = [0.0f32, 0.020, 0.085, 0.25, 0.50, 0.66];
    let i = (a.floor() as usize).min(4);
    let p = much[i] + (much[i + 1] - much[i]) * (a - i as f32);
    let n = tile_value(seed ^ 0xB107, x as f32 / 15.0, y as f32 / 13.0, 64);
    let p = (p * (0.25 + 1.75 * n) * (0.75 + 0.55 * more)).min(0.92);
    let mut out = None;
    for (w, h, k, share, from) in [(2, 1, 1i64, 0.40f32, 0.0f32), (1, 1, 2, 0.14, 0.0), (3, 2, 3, 0.55, 0.9), (4, 2, 4, 0.46, 1.6), (6, 2, 5, 0.40, 2.3), (5, 3, 6, 0.40, 2.6)] {
        if a < from || brick(seed ^ 0xB1, x, y, w, h, k) >= p * share {
            continue;
        }
        // (the longer it has been let go, the deeper it went)
        let t = (brick(seed ^ 0xB2, x, y, w, h, k) * 2.99 + (a - 1.6) * 0.42).clamp(0.0, 3.99) as usize;
        out = Some(out.map_or(t, |o: usize| if w > 3 { t } else { o.max(t) }));
    }
    out
}
/// What is under the glaze, from where it is only rubbed to where it is gone altogether.
pub const BARE: [u32; 4] = [0xA0958A, 0x766B62, 0x524941, 0x37312C];

/// How far gone it is: 0 new .. 5 finished, with what lies between two grades.
pub fn age(l: &Limb) -> f32 {
    if l.grade == 0 { 5.0 } else { (5.0 - l.grade as f32 + l.wear as f32 / 100.0).clamp(0.0, 4.95) }
}
/// Can one see into it?
pub fn open(l: &Limb) -> bool {
    age(l) >= 2.6 || l.holes > 0
}

/// Shells and wigs are painted finer than cloth: so many points of the picture to a texel of the body's plan, each way.
pub const FINE: i32 = 2;
/// How large the whole picture on an android is: the ordinary four layers, that much finer.
pub const SHEET: i32 = crate::body::paint::ATLAS * FINE;

/// Porcelain in seven steps: cream where the light is on it, and the grey of doves where it is not.
fn china(c: Rgb) -> Ramp {
    let [l, a, b] = c.lab();
    Ramp([-3.0f32, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0].map(|d| if d < 0.0 { Rgb::from_lab([l + 0.030 * d, a - 0.0016 * d, b + 0.0042 * d]) } else { Rgb::from_lab([(l + 0.020 * d).min(0.985), a + 0.0003 * d, b + 0.0040 * d]) }))
}

/// What stands round something polished, from straight above to straight below it.
const ROUND: [u32; 8] = [0xF8FDFF, 0xEFF7FC, 0xDCE6F2, 0xC6C9E4, 0xA69DAC, 0x848A8E, 0x667468, 0x746A8A];

/// Everything done to one part, texel by texel.
pub struct Coat<'a> {
    pub l: &'a Limb,
    pub t: Tints,
    pub seed: u64,
    age: f32,
    gloss: f32,
}

impl<'a> Coat<'a> {
    pub fn of(l: &'a Limb, p: &Paint) -> Coat<'a> {
        Coat { l, t: tints(l, p), seed: l.seed as u64 * 6361 + 17 * l.seat as u64 + 5, age: age(l), gloss: l.cast(1) }
    }

    /// Light from the form of it, in steps of a ramp. (Not much: every face of a shell catches the light by itself.)
    fn form(&self, t: &Tx) -> f32 {
        let r = t.row as f32 + 0.5 * t.sub[1] as f32;
        match t.part {
            Part::Torso => {
                let f = match t.row { 0..=1 => 0.5, 2..=5 => 0.3, 7..=9 => -0.5, 10..=11 => -0.6, 19 => -0.5, _ => 0.0 };
                if t.face == 0 { f } else { f * 0.6 }
            }
            Part::Arm(_) => 0.35 - r * 0.030 - if t.inner() { 0.35 } else { 0.0 },
            Part::Leg(_) => 0.35 - r * 0.024 - if t.inner() { 0.35 } else { 0.0 },
            Part::Head => 0.25 - 0.05 * r - if r > 11.4 { 0.5 } else { 0.0 },
            Part::Foot(_) => 0.3 - r * 0.25,
            _ => 0.0,
        }
    }

    /// What a point looks like now, all told. `t` says where on the body it is, `x` and `y` where on the fine canvas.
    pub fn texel(&self, i: Ink, t: &Tx, x: i32, y: i32) -> [u8; 4] {
        let strain = match t.part {
            // (knees, elbows, heels, and what a body leans on)
            Part::Leg(_) => (1.0 - ((t.row as f32 - 13.0) / 4.5).abs()).max(0.0).max(((t.row - 20) as f32 / 6.0).clamp(0.0, 1.0)),
            Part::Arm(_) => (1.0 - ((t.row as f32 - 10.0) / 4.0).abs()).max(((t.row - 14) as f32 / 6.0).clamp(0.0, 0.8)).max(0.0),
            Part::Torso => 0.35 + 0.4 * ((t.row - 13) as f32 / 6.0).clamp(0.0, 1.0),
            Part::Foot(_) | Part::Hand(_) => 0.85,
            Part::Head => 0.18,
            _ => 0.4,
        };
        self.weather(i, self.form(t), strain, x, y)
    }

    /// The same for something that is not part of a body's plan: how the light falls on it, 0 in steps, and how hard its life
    /// is, 0..1. `x` and `y` are points of the fine canvas.
    pub fn weather(&self, i: Ink, form: f32, strain: f32, x: i32, y: i32) -> [u8; 4] {
        let s = self.seed;
        let h = |a: i32, b: i32, k: i64| hash01(s, &[a as i64, b as i64, k]);
        // (measured in texels, whatever the picture is made of)
        let (u, v) = (x as f32 / FINE as f32, y as f32 / FINE as f32);
        if i.s == Stuff::Lamp {
            // (what is lit from inside goes out by and by)
            let dead = self.age > 4.2 && h(x / 6, y / 6, 61) < (self.age - 4.0) * 0.8;
            return if dead { i.c.mix(Rgb::hex(0x24262A), 0.8).a(255) } else { let c = i.c; [c.0, c.1, c.2, GLOW] };
        }
        // one point darker than its neighbours here, two or three lying together there, and nothing between them
        let spot = { let a = h(x, y, 5); let b = h(x.div_euclid(2), y.div_euclid(2), 6); let c = h(x.div_euclid(3), y, 7); (if a < 0.05 { -0.8 } else if a > 0.97 { 0.6 } else { 0.0 }) + (if b < 0.075 { -0.9 } else if b > 0.94 { 0.6 } else { 0.0 }) + if c < 0.03 { -0.6 } else { 0.0 } };
        let broad = tile_value(s ^ 0x31, (x.div_euclid(3) * 3) as f32 / 9.0, (y.div_euclid(4) * 4) as f32 / 13.0, 64) - 0.5;
        let (ramp, grain) = match i.s {
            // (a new glaze is quiet: a shade lighter down one strip of it and darker down the next)
            Stuff::Porcelain => (china(i.c), broad * 0.7 + spot * (0.22 + 0.30 * self.age).min(1.0) + (h(x.div_euclid(3), y.div_euclid(20), 9) - 0.5) * 1.5),
            Stuff::Enamel => (Ramp::new(i.c, 0.034, 0.12), broad * 0.9 + spot * (0.40 + 0.25 * self.age).min(1.1) + (h(x.div_euclid(3), y.div_euclid(16), 9) - 0.5) * 0.9),
            Stuff::Plastic => (Ramp::new(i.c, 0.030, 0.10), broad * 0.8 + spot * (0.35 + 0.25 * self.age).min(1.0) + (h(x.div_euclid(3), y.div_euclid(16), 9) - 0.5) * 0.9),
            Stuff::Metal => (Ramp::hard(i.c), broad * 0.9 + spot + if (x + y) % 9 == 0 { 0.4 } else { 0.0 }),
            Stuff::Rubber => (Ramp::new(i.c, 0.034, 0.18), broad * 0.5 + spot * 0.5 - if y.rem_euclid(4) == 0 { 0.7 } else { 0.0 }),
            Stuff::Timber => (Ramp::new(i.c, 0.042, 0.40), ((u * 2.3 + (v * 0.21).sin() * 1.6 + h(x, 0, 3) * 1.4).sin()) * 0.9 + spot * 0.4),
            Stuff::Cloth => (Ramp::new(i.c, 0.046, 0.38), broad * 0.9 + spot),
            Stuff::Glass => (Ramp::hard(i.c), if (x - y).rem_euclid(15) < 3 { 1.6 } else { broad }),
            Stuff::Lamp => unreachable!("dealt with above"),
        };
        // a highlight on whatever shines, fainter every year
        let new = (1.0 - self.age / 3.2).max(0.0);
        let shine = match i.s { Stuff::Porcelain => 0.5, Stuff::Enamel | Stuff::Glass => 1.0, Stuff::Metal => 0.8, Stuff::Plastic => 0.55, _ => 0.0 } * (0.8 + 0.4 * self.gloss) * new;
        let streak = tile_value(s ^ 0x99, u / 7.0, v / 1.6, 64);
        let mut tone = 3.0 + form + i.up + grain + if streak > 0.84 { 1.0 * shine } else { 0.0 };
        if i.seam < 0.45 {
            tone -= 2.6;
        } else if i.seam < 0.95 {
            tone -= if i.s == Stuff::Porcelain { 1.5 } else { 1.2 };
        } else if i.seam < 1.55 {
            tone += 0.5 * new.max(0.25); // the edge of a panel catches the light
        }
        let mut c = ramp.at(tone.round() as i32);
        let a = self.age;
        if a < 0.6 {
            return c.a(255);
        }

        // ---- handled: scuffs, and a little of what was on the hands
        let n = tile_value(s ^ 0xD1, u / 3.6, v / 3.4, 64);
        if i.seam < 1.0 {
            c = c.mix(Rgb::hex(0x2E2620), (0.10 * a).min(0.6));
        }
        let soil = self.l.soil(Soil::Dirt) * 0.62;
        if soil > 0.02 && n < soil {
            c = c.mix(Rgb::hex(0x57462F), 0.30 + if h(x, y, 8) < 0.3 { 0.10 } else { 0.0 });
        }
        // scratches run one way for a few texels and stop
        let slant = y - x.div_euclid(3);
        if slant.rem_euclid(5) == 1 && h(slant.div_euclid(5), x.div_euclid(9), 41) < 0.020 * a * (0.5 + strain) && i.s != Stuff::Rubber && i.s != Stuff::Cloth {
            c = if i.s == Stuff::Metal { c.shift(0.10, 0.8, 0.0) } else { c.mix(self.t.primer, 0.62) };
        }
        // ---- years of it: where the glaze has gone, and what has got in there since
        if let Some(d) = blot(s, x, y, a, strain).filter(|_| i.s != Stuff::Glass) {
            let bare = Rgb::hex(BARE[d]);
            let bare = match i.s { Stuff::Porcelain => bare, Stuff::Timber => bare.mix(Rgb::hex(0x5A3A22), 0.6), Stuff::Metal => bare.mix(Rgb::hex(0x3A322E), 0.6), Stuff::Rubber | Stuff::Cloth => bare.mix(Rgb::hex(0x2C2826), 0.8), _ => self.t.primer.mix(bare, 0.35 + 0.16 * d as f32) };
            c = c.mix(bare, [0.62, 0.78, 0.86, 0.93][d]);
            if matches!(i.s, Stuff::Enamel | Stuff::Metal) && a > 1.4 && brick(s, x, y, 3, 2, 43) < 0.30 {
                c = c.mix(Rgb::hex(0x7A4022), 0.7);
            }
        }
        if a > 3.2 && i.s != Stuff::Glass {
            c = c.scale(1.0 - 0.20 * (a - 3.2).min(1.0)); // and nobody has had a cloth over it since
        }
        if a >= 1.9 && matches!(i.s, Stuff::Porcelain | Stuff::Plastic | Stuff::Enamel | Stuff::Glass) {
            // crazing: lines that run and fork
            let b = a - 1.9;
            let p = (tile_value(s ^ 0x5C, u / 6.5, v / 7.5, 64) - 0.5).abs();
            if p < if i.s == Stuff::Enamel { 0.003 } else { 0.006 } + 0.004 * b {
                c = c.mix(Rgb::hex(0x2A2422), 0.66);
            }
        }
        let rust = (self.l.soil(Soil::Rust) + if matches!(i.s, Stuff::Enamel | Stuff::Metal) { (a - 2.2).max(0.0) * 0.16 } else { (a - 2.8).max(0.0) * 0.05 }).min(1.0);
        if rust > 0.02 && !matches!(i.s, Stuff::Rubber | Stuff::Glass) {
            // it starts at a seam and runs down
            let col = h(x, 0, 47);
            let run = tile_value(s ^ 0xA7, u / 1.2, v / 11.0, 64);
            if run < rust * (0.20 + 0.42 * col) {
                c = c.mix(if h(x, y, 48) < 0.5 { Rgb::hex(0x7A4322) } else { Rgb::hex(0x9A5A2C) }, 0.34 + 0.34 * rust);
            }
        }
        let soot = self.l.soil(Soil::Soot);
        if soot > 0.02 && tile_value(s ^ 0x2B, u / 5.5, v / 6.0, 64) < 0.15 + 0.7 * soot {
            c = c.mix(Rgb::hex(0x17130F), 0.30 + 0.45 * soot);
        }
        let oil = (self.l.soil(Soil::Oil) + (a - 2.4).max(0.0) * 0.12).min(1.0);
        if oil > 0.02 && tile_value(s ^ 0x3F, u / 1.6, v / 8.5, 64) < oil * 0.34 {
            c = c.mix(Rgb::hex(0x1E1A16), 0.66);
        }

        // ---- failing: what has been put over it, and what has come away
        if a >= 2.55 && !matches!(i.s, Stuff::Rubber) {
            let b = a - 2.55;
            let tape = h(x.div_euclid(22), y.div_euclid(12), 71);
            if self.l.mended > 0 && tape < 0.05 && y.rem_euclid(12) < 4 {
                let edge = y.rem_euclid(12) == 3 || x.rem_euclid(22) == 0;
                c = [Rgb::hex(0x9AA0A6), Rgb::hex(0xC9BE9A), Rgb::hex(0x3A3C42)][(tape * 900.0) as usize % 3].shift(if edge { -0.06 } else if h(x, y.div_euclid(12), 72) < 0.2 { 0.05 } else { 0.0 }, 1.0, 0.0);
                return c.a(255);
            }
            // whole pieces of it, larger the longer it has been let go, and never a smooth edge to any of them
            let (bx, by) = (x.div_euclid(3) * 3 + (h(0, y.div_euclid(2), 73) * 3.0) as i32, y.div_euclid(2) * 2);
            let (bu, bv) = (bx as f32 / FINE as f32, by as f32 / FINE as f32);
            let hole = tile_value(s ^ 0x8E, bu / 5.4, bv / 4.6, 64) * 0.80 + brick(s, x, y, 4, 2, 74) * 0.20;
            let lim = if b < 0.95 { 0.30 + 0.17 * b } else { 0.60 + 0.16 * (b - 0.95) } + 0.05 * strain;
            if hole < lim {
                return [0; 4];
            }
            if hole < lim + 0.035 {
                c = c.mix(Rgb::hex(0x2E2824), 0.55); // the broken edge
            }
        }
        c.a(255)
    }

    /// Every point of a texel.
    fn quarters(c: &mut Canvas, x: i32, y: i32, mut f: impl FnMut(i32, i32, [i32; 2]) -> [u8; 4]) {
        for j in 0..FINE {
            for i in 0..FINE {
                let (fx, fy) = (x * FINE + i, y * FINE + j);
                let px = f(fx, fy, [i, j]);
                c.put(fx, fy, px);
            }
        }
    }
    /// Paint a part of the body's plan.
    pub fn part(&self, c: &mut Canvas, part: Part, ink: &dyn Fn(&Tx) -> Ink) {
        let (ox, oy) = Layer::Skin.at();
        each(part, |t, x, y| {
            Self::quarters(c, ox + x, oy + y, |fx, fy, sub| { let t = Tx { sub, ..t }; self.texel(ink(&t), &t, fx, fy) });
        });
        self.pierce(c, part);
    }
    /// What has gone through it.
    fn pierce(&self, c: &mut Canvas, part: Part) {
        let u = crate::body::paint::unwrap(part);
        let (w, rows) = (u.width() as i32 * FINE, crate::body::paint::rows_of(part) * FINE);
        if rows < 24 {
            return;
        }
        for i in 0..self.l.holes.min(9) as i64 {
            let h = |k: i64| hash01(self.seed ^ 0x401E, &[i, k]);
            let (cx, cy) = ((h(1) * w as f32) as i32, 3 + (h(2) * (rows - 6) as f32) as i32);
            for (dx, dy) in (-4i32..=4).flat_map(|y| (-4i32..=4).map(move |x| (x, y))) {
                let (x, y) = (u.x as i32 * FINE + (cx + dx).rem_euclid(w), u.y as i32 * FINE + (cy + dy).clamp(0, rows - 1));
                match dx * dx + dy * dy {
                    0..=3 => c.put(x, y, [0; 4]),
                    4..=6 => c.over(x, y, Rgb::hex(0x1C1A1A), 0.88),
                    7..=14 if h(9 + (dx * 9 + dy) as i64) < 0.6 => c.over(x, y, self.t.primer.shift(0.12, 0.6, 0.0), 0.7),
                    _ => {}
                }
            }
        }
    }

    /// Both ends of a head.
    pub fn crown(&self, c: &mut Canvas, ink: &dyn Fn(i32, i32, bool) -> Ink) {
        for ((ox, oy), top) in [(crate::body::paint::HEAD_TOP, true), (crate::body::paint::HEAD_BOT, false)] {
            for y in 0..13 {
                for x in 0..13 {
                    Self::quarters(c, ox + x, oy + y, |fx, fy, _| self.weather(ink(x, y, top), if top { 0.4 } else { -0.8 }, 0.2, fx, fy));
                }
            }
        }
    }

    /// The sixteen dabs of a part. `body` is what its shell is made of, `own` what the class wants in the last of them.
    pub fn dabs(&self, c: &mut Canvas, seat: Seat, body: Stuff, own: Rgb) {
        let (bx, by) = bank(seat);
        let t = &self.t;
        let old = self.age;
        let bone = t.joint.mix(Rgb::hex(0x3A3C42), 0.35);
        let list: [(Rgb, Stuff, f32); 16] = [
            (t.shell, body, 0.0), (t.shell, body, -1.4), (t.shell, body, 1.0), (t.second, body, 0.0), (t.second, body, -1.4), (t.trim, Stuff::Enamel, 0.0), (t.joint, Stuff::Metal, 0.0), (t.joint.scale(0.52), Stuff::Metal, -0.4),
            (t.rubber, Stuff::Rubber, 0.0), (t.glow, Stuff::Lamp, 0.0), (Rgb::hex(0x9A5030), Stuff::Rubber, 0.0), (Rgb::hex(0x55301F), Stuff::Metal, 0.0), (Rgb::hex(0x2A3A48), Stuff::Glass, 0.0), (Rgb::hex(0x1C1B1A), Stuff::Plastic, 0.0),
            (bone, Stuff::Metal, 0.0), (own, Stuff::Cloth, 0.0),
        ];
        let n = 8 * FINE;
        for (i, (col, stuff, up)) in list.into_iter().enumerate() {
            let (x0, y0) = ((bx + i as i32 % 8 * 8) * FINE, (by + i as i32 / 8 * 8) * FINE);
            for y in 0..n {
                for x in 0..n {
                    let row = (y * 8 / n) as usize;
                    let form = if stuff == Stuff::Metal { [1.2, 0.9, 0.5, 0.0, -0.8, -0.5, 0.0, 0.2][row] } else { 0.35 - y as f32 / FINE as f32 * 0.10 };
                    let mut ink = Ink::new(col, stuff).lit(up);
                    if i == Dab::Wire as usize {
                        ink.c = [Rgb::hex(0x8E322C), Rgb::hex(0x34548A), Rgb::hex(0xAE8E3A), Rgb::hex(0x46684A)][(x / 4) as usize % 4];
                    }
                    // (a polished thing stays one longer than what it joins)
                    let mut px = if i == Dab::Joint as usize && (old < 3.4 || hash01(self.seed, &[17]) < 0.5) {
                        // polished: what is round it, and only then what it is made of
                        let q = Rgb::hex(ROUND[row]);
                        let [l, ..] = q.lab();
                        let own = Rgb::from_lab({ let [_, a, b] = col.lab(); [l * 0.985, a, b] });
                        let c = own.mix(q, 0.62).shift(-0.020 * old - if hash01(self.seed, &[x as i64, y as i64, 12]) < 0.10 { 0.03 } else { 0.0 }, 1.0, 0.0);
                        if hash01(self.seed, &[(x / 2) as i64, (y / 2) as i64, 13]) < 0.055 * (old - 0.6) { c.mix(Rgb::hex(0x463C36), 0.72).a(255) } else { c.a(255) }
                    } else {
                        self.weather(ink, form, 0.35, x0 + x, y0 + y)
                    };
                    // (nothing solid has holes in it: it is only as dirty as the rest)
                    if px[3] == 0 {
                        px = col.mix(Rgb::hex(0x3A2E26), 0.6).a(255);
                    }
                    c.put(x0 + x, y0 + y, px);
                }
            }
        }
    }

    /// Paint the last of them again, when what the class wanted in it is made of something else.
    pub fn own(&self, c: &mut Canvas, seat: Seat, own: Rgb, stuff: Stuff) {
        let (bx, by) = bank(seat);
        let (x0, y0) = ((bx + 56) * FINE, (by + 8) * FINE);
        for y in 0..8 * FINE {
            for x in 0..8 * FINE {
                let px = self.weather(Ink::new(own, stuff), 0.35 - y as f32 / FINE as f32 * 0.10, 0.6, x0 + x, y0 + y);
                c.put(x0 + x, y0 + y, if px[3] == 0 { own.mix(Rgb::hex(0x3A2E26), 0.34).a(255) } else { px });
            }
        }
    }

    /// Something drawn by hand on the part's own sheet: `f` is told the column and row, in points of the fine canvas, and
    /// gives what is there. The sheet is `FINE` times as many points across and down as `kit::sheet` says.
    pub fn sheet(&self, c: &mut Canvas, seat: Seat, f: &dyn Fn(i32, i32) -> Option<Ink>) {
        let (x0, y0, w, h) = sheet(seat);
        let (x0, y0) = (x0 * FINE, y0 * FINE);
        for y in 0..h * FINE {
            for x in 0..w * FINE {
                if let Some(i) = f(x, y) {
                    let px = self.weather(i, 0.0, 0.3, x0 + x, y0 + y);
                    c.put(x0 + x, y0 + y, if px[3] == 0 { i.c.mix(Rgb::hex(0x3A2E26), 0.6).a(255) } else { px });
                }
            }
        }
    }
}

/// Lay what is painted as coarse as cloth over the fine picture: every texel of it is as many points as it takes.
pub fn lay(fine: &mut Canvas, cloth: &Canvas) {
    for y in 0..cloth.h {
        for x in 0..cloth.w {
            let p = cloth.get(x, y);
            if p[3] > 0 {
                for i in 0..FINE * FINE {
                    fine.put(x * FINE + i % FINE, y * FINE + i / FINE, p);
                }
            }
        }
    }
}

/// The second colour and the trim laid over the first, by the livery: 0 shell, 1 second, 2 trim, and whether this is the
/// line between two of them.
pub fn livery(l: Livery, t: &Tx, seed: u64) -> (u8, bool) {
    let (m, r, row) = (t.mid(), t.row as f32, t.row);
    let h = |a: i32, b: i32| hash01(seed, &[a as i64, b as i64, 91]);
    match l {
        Livery::Plain => (0, false),
        Livery::Bodice => match t.part {
            // a moulded bodice, cut like a bathing suit from the thirties, and it does not come off
            Part::Torso => {
                let top = if t.face == 0 { 2.0 + (m.abs() / 4.2).powi(2) * -0.6 + if m.abs() < 1.6 { 0.9 } else { 0.0 } } else { 3.0 };
                let on = r >= top;
                (on as u8, on && r < top + 1.0)
            }
            Part::Leg(_) => { let low = if t.inner() { 1.0 } else { 2.6 }; ((r < low) as u8, r < low && r + 1.0 >= low) }
            _ => (0, false),
        },
        Livery::Yoke => match t.part {
            Part::Torso => ((row < 5 || row >= 14) as u8, row == 4 || row == 14),
            Part::Arm(_) => ((row < 4 || row >= 15) as u8, row == 3 || row == 15),
            Part::Leg(_) => ((row < 3 || row >= 17) as u8, row == 2 || row == 17),
            Part::Hand(_) | Part::Foot(_) => (1, false),
            Part::Head => ((row < 4) as u8, row == 3),
            _ => (0, false),
        },
        Livery::Racer => match t.part {
            Part::Torso | Part::Head => (if t.face % 2 == 0 && m.abs() < 2.0 { 1 } else if t.face % 2 == 0 && m.abs() < 3.0 { 2 } else { 0 }, false),
            Part::Arm(_) | Part::Leg(_) => (if t.face % 2 == 1 && !t.inner() && m.abs() < 1.2 { 1 } else { 0 }, false),
            _ => (0, false),
        },
        Livery::Piping => match t.part {
            Part::Torso => (if t.face % 2 == 0 && (m.abs() - 4.6).abs() < 0.6 { 2 } else { 0 }, false),
            Part::Arm(_) | Part::Leg(_) => (if t.face % 2 == 1 && !t.inner() && (m.abs() - 1.5).abs() < 0.6 { 2 } else { 0 }, false),
            Part::Foot(_) => (1, false),
            _ => (0, false),
        },
        Livery::Bands => match t.part {
            Part::Arm(_) => (match row { 5 | 6 => 1, 8 => 2, 15..=17 => 1, _ => 0 }, false),
            Part::Leg(_) => (match row { 7..=9 => 1, 11 => 2, 19..=22 => 1, _ => 0 }, false),
            Part::Torso => (match row { 9..=11 => 1, 12 => 2, _ => 0 }, false),
            Part::Head => ((9..11).contains(&row) as u8, false),
            _ => (0, false),
        },
        Livery::Chevrons => match t.part {
            Part::Torso if t.face % 2 == 0 => { let v = r - m.abs() * 0.8; (if (5.0..7.0).contains(&v) { 1 } else if (8.0..9.0).contains(&v) { 2 } else { 0 }, false) }
            Part::Arm(_) => { let v = r - m.abs(); (if (3.0..4.6).contains(&v) { 1 } else if (5.6..6.6).contains(&v) { 2 } else { 0 }, false) }
            Part::Leg(_) if t.face == 0 => (((r - m.abs() * 0.8 - 14.0).abs() < 1.0) as u8, false),
            _ => (0, false),
        },
        Livery::Hazard => {
            let bar = (t.gx + row).rem_euclid(6) < 3;
            match t.part {
                Part::Torso => if (15..19).contains(&row) { (1 + bar as u8, row == 15) } else { (0, false) },
                Part::Arm(_) => if (14..18).contains(&row) { (1 + bar as u8, row == 14) } else { (0, false) },
                Part::Leg(_) => if (18..22).contains(&row) { (1 + bar as u8, row == 18) } else { (0, false) },
                Part::Foot(_) => (1 + bar as u8, false),
                _ => (0, false),
            }
        }
        Livery::Halves => match t.part {
            Part::Torso | Part::Head => (match t.face { 0 => (m > 0.0) as u8, 1 => 1, 2 => (m < 0.0) as u8, _ => 0 }, t.face % 2 == 0 && m.abs() < 0.6),
            Part::Arm(s) | Part::Leg(s) | Part::Hand(s) | Part::Foot(s) => ((s < 0) as u8, false),
            _ => (0, false),
        },
        Livery::Checker => match t.part {
            Part::Torso => (if (6..10).contains(&row) { ((t.gx / 2 + row / 2) % 2) as u8 } else { 0 }, false),
            Part::Arm(_) => (if (16..20).contains(&row) { ((t.gx / 2 + row / 2) % 2) as u8 } else { 0 }, false),
            Part::Leg(_) => (if (20..24).contains(&row) { ((t.gx / 2 + row / 2) % 2) as u8 } else { 0 }, false),
            Part::Head => (if row == 10 || row == 11 { ((t.gx + row) % 2) as u8 } else { 0 }, false),
            _ => (0, false),
        },
        Livery::Pinstripe => match t.part {
            Part::Torso | Part::Arm(_) | Part::Leg(_) => ((t.gx % 4 == 1) as u8 * 2, false),
            Part::Foot(_) | Part::Hand(_) => (1, false),
            _ => (0, false),
        },
        Livery::Targets => {
            let disc = |cx: f32, cy: f32, rad: f32| { let (dx, dy) = (m - cx, r - cy); let d = (dx * dx + dy * dy).sqrt(); if d < rad { Some(((dx > 0.0) == (dy > 0.0)) as u8 + 1) } else { None } };
            let on = match t.part { Part::Torso if t.face % 2 == 0 => disc(0.0, 5.0, 2.6), Part::Torso => disc(0.0, 14.5, 2.4), Part::Arm(_) if !t.inner() => disc(0.0, 4.0, 1.9), Part::Leg(_) if t.face % 2 == 1 && !t.inner() => disc(0.0, 13.0, 2.2), Part::Head if t.face % 2 == 1 => disc(0.0, 5.5, 2.8), _ => None };
            (on.unwrap_or(0), false)
        }
        Livery::Flames => {
            let lick = |base: f32, up: f32| r > base - up * (0.5 + 0.5 * ((t.gx as f32 * 1.3).sin() * 0.6 + (t.gx as f32 * 0.7 + 1.0).sin() * 0.4));
            let on = match t.part { Part::Leg(_) => (lick(22.0, 7.0), lick(24.5, 6.0)), Part::Arm(_) => (lick(17.0, 6.0), lick(19.0, 5.0)), Part::Torso => (lick(18.0, 6.0), lick(20.0, 5.0)), Part::Foot(_) | Part::Hand(_) => (true, true), _ => (false, false) };
            (on.0 as u8 + on.1 as u8, false)
        }
        Livery::Florets => {
            let (cx, cy) = (t.gx.div_euclid(6), row.div_euclid(6));
            let (px, py) = (1 + (h(cx, cy) * 4.0) as i32, 1 + (h(cx + 50, cy) * 4.0) as i32);
            let d = (t.gx.rem_euclid(6) - px).abs() + (row.rem_euclid(6) - py).abs();
            let on = matches!(t.part, Part::Torso | Part::Arm(_) | Part::Leg(_)) && h(cx, cy + 50) < 0.42;
            (if on && d == 0 { 2 } else if on && d == 1 { 1 } else { 0 }, false)
        }
        Livery::Traces => {
            let (cx, cy) = (t.gx.div_euclid(5), row.div_euclid(5));
            let (lx, ly, k) = (t.gx.rem_euclid(5), row.rem_euclid(5), h(cx, cy));
            let on = matches!(t.part, Part::Torso | Part::Arm(_) | Part::Leg(_) | Part::Head) && if k < 0.32 { lx == 2 } else if k < 0.44 { ly == 2 } else if k < 0.58 { lx == 2 && ly >= 2 || ly == 2 && lx >= 2 } else { false };
            (on as u8 * 2, false)
        }
        Livery::Camo => {
            let n = tile_value(seed ^ 7, t.gx as f32 / 3.4, r / 3.0, 64);
            (if n > 0.60 { 1 } else if n < 0.34 { 2 } else { 0 }, false)
        }
        Livery::Timber => match t.part {
            Part::Torso | Part::Leg(_) | Part::Arm(_) => ((t.gx.rem_euclid(5) == 0) as u8, t.gx.rem_euclid(5) == 0),
            _ => (0, false),
        },
        Livery::Rivets => match t.part {
            Part::Torso | Part::Arm(_) | Part::Leg(_) | Part::Head => (if row % 6 == 1 && t.gx % 3 == 1 { 2 } else { 0 }, row % 6 == 0),
            _ => (0, false),
        },
        Livery::Patchwork => {
            let (cx, cy) = (t.gx.div_euclid(7), row.div_euclid(5));
            let k = h(cx, cy);
            (if k < 0.3 { 1 } else if k < 0.5 { 2 } else { 0 }, t.gx.rem_euclid(7) == 0 || row.rem_euclid(5) == 0)
        }
        Livery::Dipped => match t.part {
            Part::Torso => ((r > 13.0 + (t.gx as f32 * 0.6).sin() * 0.7) as u8, false),
            Part::Arm(_) => ((r > 12.0 + (t.gx as f32 * 0.7).sin() * 0.7) as u8, false),
            Part::Leg(_) => ((r > 14.0 + (t.gx as f32 * 0.6).sin() * 0.8) as u8, false),
            Part::Hand(_) | Part::Foot(_) => (1, false),
            _ => (0, false),
        },
        Livery::Awning => match t.part {
            Part::Torso => (if (2..13).contains(&row) && t.face % 2 == 0 { (t.gx / 2 % 2) as u8 } else if row >= 13 { 1 } else { 0 }, row == 13),
            Part::Head => (if row < 3 { (t.gx / 2 % 2) as u8 } else { 0 }, row == 2),
            Part::Arm(_) => ((row < 3) as u8 * (t.gx / 2 % 2) as u8, false),
            _ => (0, false),
        },
    }
}

/// Figures and capitals, three across and five down.
pub fn letter(c: char) -> [u8; 5] {
    match c {
        '0' | 'O' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [7, 1, 7, 4, 7], '3' => [7, 1, 3, 1, 7], '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 7, 1, 7], '6' => [7, 4, 7, 5, 7], '7' => [7, 1, 2, 2, 2], '8' => [7, 5, 7, 5, 7], '9' => [7, 5, 7, 1, 7],
        'A' => [2, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [7, 4, 4, 4, 7], 'D' => [6, 5, 5, 5, 6], 'E' => [7, 4, 6, 4, 7], 'F' => [7, 4, 6, 4, 4], 'G' => [7, 4, 5, 5, 7], 'H' => [5, 5, 7, 5, 5], 'I' => [7, 2, 2, 2, 7], 'J' => [1, 1, 1, 5, 7],
        'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7], 'M' => [5, 7, 7, 5, 5], 'N' => [5, 7, 7, 7, 5], 'P' => [7, 5, 7, 4, 4], 'Q' => [7, 5, 5, 7, 1], 'R' => [7, 5, 6, 5, 5], 'S' => [7, 4, 7, 1, 7], 'T' => [7, 2, 2, 2, 2], 'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5], 'Y' => [5, 5, 2, 2, 2], 'Z' => [7, 1, 2, 4, 7], '-' => [0, 0, 7, 0, 0], '.' => [0, 0, 0, 0, 2], _ => [0; 5],
    }
}
/// Is there anything of a line of writing at a texel, `x` from its left and `y` from its top?
pub fn written(s: &str, x: i32, y: i32) -> bool {
    if x < 0 || !(0..5).contains(&y) || x % 4 == 3 {
        return false;
    }
    s.chars().nth((x / 4) as usize).is_some_and(|c| letter(c.to_ascii_uppercase())[y as usize] >> (2 - x % 4) & 1 == 1)
}
/// How wide that is.
pub fn long(s: &str) -> i32 {
    (s.chars().count() as i32 * 4 - 1).max(0)
}

/// A badge, seven texels by seven: is there anything of it at this one? 0 nothing, 1 the badge, 2 its lighter parts.
pub fn badge(b: Badge, seed: u32, x: i32, y: i32) -> u8 {
    let rows: [&[u8; 7]; 7] = match b {
        Badge::None => return 0,
        Badge::Number => return written(&format!("{:02}", seed % 100), x, y - 1) as u8,
        Badge::Word(w) => return written(w, x + (long(w) - 7) / 2, y - 1) as u8,
        Badge::Heart => [b".1...1.", b"1211111", b"1111111", b"1111111", b".11111.", b"..111..", b"...1..."],
        Badge::Cross => [b"..111..", b"..121..", b"1111111", b"1221221", b"1111111", b"..121..", b"..111.."],
        Badge::Bolt => [b"...111.", b"..111..", b".111...", b"111111.", b"..111..", b".11....", b"1......"],
        Badge::Cog => [b"..1.1..", b".11111.", b"1111111", b".11.11.", b"1111111", b".11111.", b"..1.1.."],
        Badge::Leaf => [b".....11", b"...1111", b"..11121", b".111211", b".11211.", b".1211..", b"1......"],
        Badge::Drop => [b"...1...", b"..111..", b"..111..", b".11111.", b".12111.", b".12111.", b"..111.."],
        Badge::Flame => [b"...1...", b"..11...", b".111.1.", b".11111.", b"1112111", b"1122211", b".11111."],
        Badge::Star => [b"...1...", b"...1...", b"1111111", b".11111.", b"..111..", b".11.11.", b".1...1."],
        Badge::Moon => [b"..111..", b".111...", b"111....", b"111....", b"111...1", b".11111.", b"..111.."],
        Badge::Fish => [b".......", b"..111.1", b".111111", b"1211111", b".111111", b"..111.1", b"......."],
        Badge::Cup => [b".1.1...", b"..1.1..", b"111111.", b"1111111", b"11111.1", b"1111111", b".1111.."],
        Badge::Book => [b"11...11", b"1111111", b"1221221", b"1111111", b"1221221", b"1111111", b"..111.."],
        Badge::Eye => [b".......", b"..111..", b".12221.", b"1221221", b".12221.", b"..111..", b"......."],
        Badge::Skull => [b".11111.", b"1111111", b"1..1..1", b"1111111", b".11.11.", b".11111.", b".1.1.1."],
        Badge::Bird => [b".......", b"11....1", b".11..11", b"..1111.", b"...111.", b"..11...", b".1....."],
        Badge::Bun => [b".......", b"..111..", b".12221.", b"1222221", b"1111111", b".11111.", b"......."],
        Badge::Key => [b".111...", b"1...1..", b"1...111", b".111..1", b"..1....", b"..11...", b"..1...."],
        Badge::Note => [b"..11111", b"..1...1", b"..1...1", b"..1...1", b"111.111", b"111.111", b"......."],
        Badge::Wheel => [b"..111..", b".1.1.1.", b"1..1..1", b"1111111", b"1..1..1", b".1.1.1.", b"..111.."],
        Badge::Trefoil => [b"11...11", b"111.111", b".11.11.", b"...1...", b"..111..", b"..111..", b".11111."],
        Badge::Anchor => [b"...1...", b"..1.1..", b"...1...", b".11111.", b"1..1..1", b"11.1.11", b"..111.."],
    };
    if !(0..7).contains(&x) || !(0..7).contains(&y) { 0 } else { match rows[y as usize][x as usize] { b'1' => 1, b'2' => 2, _ => 0 } }
}

#[cfg(test)]
mod tests {
    use super::super::{book, Class};
    use super::*;

    fn holes(l: &Limb) -> f32 {
        let m = l.model();
        let coat = Coat::of(l, &m.paint);
        let mut c = Canvas::new(SHEET, SHEET);
        coat.part(&mut c, Part::Torso, &|_| Ink::new(coat.t.shell, Stuff::Enamel));
        let mut n = 0;
        each(Part::Torso, |_, x, y| n += (c.get(x * FINE, y * FINE)[3] == 0) as i32);
        n as f32 / 880.0
    }

    /// Whole for as long as it is any good; then one can see in; then there is less shell than not.
    #[test]
    fn it_goes_by_degrees() {
        for seed in [3u32, 77, 1234] {
            let of = |g: u8| holes(&Limb { grade: g, ..Limb::new(Class::Basic, 0, Seat::Torso, seed) });
            let v = [5, 4, 3, 2, 1].map(of);
            assert!(v[0] == 0.0 && v[1] == 0.0 && v[2] == 0.0, "{v:?}");
            assert!((0.03..0.45).contains(&v[3]) && v[4] > v[3] + 0.08 && (0.25..0.92).contains(&v[4]), "{v:?}");
        }
    }

    /// The colour a thing was given is the colour it has, until it is sprayed.
    #[test]
    fn a_coat_of_paint() {
        let p = &book::model(Class::Labor, 0).paint;
        let l = Limb::new(Class::Labor, 0, Seat::Torso, 9);
        let was = tints(&l, p).shell;
        let n = SPRAYS.iter().position(|s| s.0 == "petrol").unwrap() as u8 + 1;
        let now = tints(&Limb { coat: n, ..l }, p).shell;
        assert!(was != now && (now.2 as i32 - now.0 as i32) > 20);
    }

    #[test]
    fn letters_can_be_read() {
        assert!(written("HI", 0, 0) && !written("HI", 1, 0) && written("HI", 4, 0) && !written("HI", 3, 0) && !written("HI", 9, 0));
        assert_eq!(long("MART"), 15);
        for b in [Badge::Heart, Badge::Skull, Badge::Number, Badge::Word("OK")] {
            let n: i32 = (0..7).flat_map(|y| (0..7).map(move |x| (x, y))).map(|(x, y)| (badge(b, 42, x, y) > 0) as i32).sum();
            assert!(n > 8, "{b:?}");
        }
    }
}
