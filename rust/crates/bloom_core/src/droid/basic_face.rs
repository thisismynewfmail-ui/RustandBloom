//! The faces of basic humanoids: a cursor, a dial, a price, a row of slats. They were given these to say READY with, and
//! they have to say everything with them.
//!
//! All of them read the same `FaceState` as a face of flesh does, through `Feel`, which says it in few enough words for a
//! thing that has only one lamp. What is lit is drawn as light (`Lit`): so bright, with a glow about it, and burnt in
//! where it has stood too long.

use super::shell::{letter, long};
use super::visage::{self, Mask};
use crate::body::face::{FaceState, Glint, FACE};
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;

/// What it comes to, all told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood { Calm, Glad, Sad, Weeping, Afraid, Angry, Hurt, Dazed, Tired }

/// A face in a dozen numbers.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    pub mood: Mood,
    /// 0 shut .. 1 as usual .. 1.25 as wide as they go; and each by itself
    pub lid: f32,
    pub lids: [f32; 2],
    /// -1 worried .. 1 angry
    pub slant: f32,
    /// to the right of whoever looks, and up: -1..1
    pub gaze: [f32; 2],
    pub smile: f32,
    pub open: f32,
    pub wide: f32,
    pub teeth: f32,
    pub squint: f32,
    pub brow: f32,
    pub blush: f32,
    pub tears: f32,
    pub sweat: f32,
    pub tired: f32,
    /// what is left to light it with: 1, down to hardly anything
    pub power: f32,
    pub low: bool,
    pub clock: f32,
}
impl Feel {
    pub fn of(m: &Mask, s: &FaceState) -> Feel {
        let mean = |v: [f32; 2]| (v[0] + v[1]) * 0.5;
        let (lid, slant, squint, brow) = (mean(s.lid), mean(s.furrow).clamp(-1.0, 1.0), mean(s.squint), mean(s.brow));
        let mood = if s.glint == Glint::Swirl {
            Mood::Dazed
        } else if s.teeth > 0.40 && (squint > 0.55 || s.tears > 0.2 || slant < 0.0) {
            Mood::Hurt
        } else if s.teeth > 0.40 || slant > 0.42 && s.smile < 0.2 {
            Mood::Angry
        } else if s.tears > 0.25 && s.smile < 0.2 {
            Mood::Weeping
        } else if (lid > 1.10 || s.sweat > 0.45) && slant < -0.30 {
            Mood::Afraid
        } else if s.smile < -0.22 || slant < -0.45 {
            Mood::Sad
        } else if s.smile > 0.42 {
            Mood::Glad
        } else if s.tired > 0.5 {
            Mood::Tired
        } else {
            Mood::Calm
        };
        let low = m.charge < 0.16;
        // (it does not go out evenly)
        let sag = if low { 0.24 + 0.46 * (m.charge / 0.16).clamp(0.0, 1.0) - if m.h((s.clock * 5.0) as i64, 7) < 0.25 { 0.10 } else { 0.0 } } else { 1.0 };
        let old = ((m.age() - 2.2) * 0.16).clamp(0.0, 0.42);
        Feel {
            mood, lid: lid.clamp(0.0, 1.3), lids: s.lid.map(|v| v.clamp(0.0, 1.3)), slant, squint: squint.clamp(0.0, 1.0), brow, smile: s.smile.clamp(-1.0, 1.0),
            gaze: [mean([s.gaze[0][0], s.gaze[1][0]]).clamp(-1.0, 1.0), mean([s.gaze[0][1], s.gaze[1][1]]).clamp(-1.0, 1.0)],
            open: s.open.clamp(0.0, 1.0), wide: s.wide, teeth: s.teeth, blush: s.blush, tears: s.tears, sweat: s.sweat, tired: s.tired,
            power: sag * (1.0 - old) * (1.0 - 0.30 * s.tired.clamp(0.0, 1.0)), low, clock: s.clock,
        }
    }
    /// Is it saying something?
    pub fn talks(&self) -> bool {
        self.open > 0.10 && !matches!(self.mood, Mood::Hurt)
    }
    /// How high the line of a mouth lies at `u` (-1 one corner .. 1 the other): up at the ends of a smile, down at those of
    /// the other thing.
    pub fn curve(&self, u: f32) -> f32 {
        self.smile * (u * u - 0.35)
    }
    /// Steps of a clock, so many a second.
    pub fn tick(&self, hz: f32) -> i64 {
        (self.clock * hz).floor() as i64
    }
}

// ---------------------------------------------------------------- light

/// So much of a face as is lit from behind: how bright each point of it is, 0..1 and over.
pub struct Lit { pub x: i32, pub y: i32, pub w: i32, pub h: i32, v: Vec<f32> }
impl Lit {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Lit {
        Lit { x, y, w, h, v: vec![0.0; (w * h) as usize] }
    }
    pub fn get(&self, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { 0.0 } else { self.v[(y * self.w + x) as usize] }
    }
    pub fn dot(&mut self, x: i32, y: i32, v: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let q = &mut self.v[(y * self.w + x) as usize];
            *q = q.max(v);
        }
    }
    pub fn set(&mut self, x: i32, y: i32, v: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.v[(y * self.w + x) as usize] = v;
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, v: f32) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, v);
            }
        }
    }
    /// The line round a rectangle, `t` thick.
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, v: f32) {
        self.rect(x, y, w, t, v);
        self.rect(x, y + h - t, w, t, v);
        self.rect(x, y, t, h, v);
        self.rect(x + w - t, y, t, h, v);
    }
    /// A line of writing, every texel of a letter `k` points across.
    pub fn word(&mut self, s: &str, x: i32, y: i32, k: i32, v: f32) {
        for (n, c) in s.chars().enumerate() {
            let rows = glyph(c);
            for (j, r) in rows.iter().enumerate() {
                for i in 0..3 {
                    if r >> (2 - i) & 1 == 1 {
                        self.rect(x + (n as i32 * 4 + i) * k, y + j as i32 * k, k, k, v);
                    }
                }
            }
        }
    }
    /// The same with its middle at `x`.
    pub fn centred(&mut self, s: &str, x: i32, y: i32, k: i32, v: f32) {
        self.word(s, x - long(s) * k / 2, y, k, v);
    }
    pub fn each(&mut self, mut f: impl FnMut(i32, i32, f32) -> f32) {
        for y in 0..self.h {
            for x in 0..self.w {
                let i = (y * self.w + x) as usize;
                self.v[i] = f(x, y, self.v[i]);
            }
        }
    }
    /// Lay it on the glass: `lit` where it is lit, `hot` where it is brightest, and `bloom` of it on whatever is beside it.
    pub fn show(&self, c: &mut Canvas, power: f32, lit: Rgb, hot: Rgb, bloom: f32) {
        for y in 0..self.h {
            for x in 0..self.w {
                let v = self.get(x, y) * power;
                let near = (self.get(x - 1, y) + self.get(x + 1, y) + self.get(x, y - 1) + self.get(x, y + 1)) * 0.25 + (self.get(x - 2, y) + self.get(x + 2, y) + self.get(x, y - 2) + self.get(x, y + 2)) * 0.10;
                let (px, py) = (self.x + x, self.y + y);
                if near > 0.0 && bloom > 0.0 {
                    c.over(px, py, lit, (near * bloom * power).min(0.6));
                }
                if v > 0.02 {
                    c.over(px, py, lit, v.min(1.0));
                    if v > 0.85 {
                        c.over(px, py, hot, ((v - 0.85) * 2.4).min(0.8));
                    }
                }
            }
        }
    }
}
/// Letters, and what else is on a keyboard.
pub fn glyph(c: char) -> [u8; 5] {
    match c {
        '?' => [7, 1, 3, 0, 2], '!' => [2, 2, 2, 0, 2], ':' => [0, 2, 0, 2, 0], '/' => [1, 1, 2, 4, 4], '>' => [4, 2, 1, 2, 4], '<' => [1, 2, 4, 2, 1], '_' => [0, 0, 0, 0, 7], '#' => [5, 7, 5, 7, 5], '%' => [5, 1, 2, 4, 5], '*' => [0, 5, 2, 5, 0], '=' => [0, 7, 0, 7, 0], '+' => [0, 2, 7, 2, 0],
        '\'' => [2, 2, 0, 0, 0], ',' => [0, 0, 0, 2, 4], c => letter(c.to_ascii_uppercase()),
    }
}
/// One of a handful, by a number.
pub fn one<'a>(v: &[&'a str], n: i64) -> &'a str {
    v[n.rem_euclid(v.len() as i64) as usize]
}
/// What stands about a face that is not lit: the colour of the case it is let into.
pub fn blank(m: &Mask, col: Rgb) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, col, 0.02);
    c
}
/// What was on a tube for so long that it is still there when it is off.
fn burnt(m: &Mask) -> f32 {
    ((m.age() - 0.9) * 0.07).clamp(0.0, 0.22)
}

// ---------------------------------------------------------------- prompt: a word, and a cursor

pub fn prompt(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = blank(m, Rgb::hex(0x3C2E26));
    let (x0, y0, w, h) = (3, 8, 46, 36);
    let glow = m.tints().glow;
    let back = Rgb::hex(0x10221A);
    visage::glass(&mut c, m, x0, y0, w, h, back, 7.0);
    let mut l = Lit::new(x0, y0, w, h);
    // (what it has said most often is burnt into it)
    let mut old = Lit::new(x0, y0, w, h);
    old.word("READY", 4, 13, 2, 1.0);
    old.show(&mut c, burnt(m), glow, glow, 0.0);
    if !m.on {
        visage::scan(&mut c, m, s, x0, y0, w, h, true);
        visage::wear(&mut c, m, s, false);
        return c;
    }
    let n = f.tick(3.0) + (f.open * 9.0) as i64 * 7;
    let blink = f.lid.min(1.0);
    // the line above: what it was asked, or what it last said
    match f.mood {
        Mood::Angry => {
            // the whole of it lit, and the word cut out of that
            l.rect(0, 0, w, h, 0.80);
            for (i, ch) in ["N", "O"].iter().enumerate() {
                for (j, r) in glyph(ch.chars().next().unwrap_or(' ')).iter().enumerate() {
                    for q in 0..3 {
                        if r >> (2 - q) & 1 == 1 {
                            for b in 0..5 { for a in 0..5 { l.set(6 + i as i32 * 20 + q * 5 + a, 6 + j as i32 * 5 + b, 0.0) } }
                        }
                    }
                }
            }
        }
        Mood::Afraid => {
            // it fills up with it, and there is nowhere for the cursor to go
            for j in 0..6 {
                let k = m.h(j + n, 3);
                l.word("NO NO NO NO", 1 + (k * 3.0) as i32, 1 + j as i32 * 6, 1, 0.55 + 0.45 * k);
            }
        }
        Mood::Hurt => {
            l.word("ERROR", 3, 5, 2, 1.0);
            for i in 0..26i64 {
                let (a, b) = (m.h(i, n), m.h(i, n + 40));
                l.word(one(&["#", "%", "*", "/", "="], (a * 50.0) as i64), (a * 43.0) as i32, 17 + (b * 16.0) as i32, 1, 0.35 + 0.5 * m.h(i, 5));
            }
        }
        Mood::Weeping => {
            // the word comes apart, and runs down
            l.word("SORRY", 4, 3, 2, 0.85);
            for i in 0..5 {
                let t = (f.clock * 0.5 + m.h(i, 9)).fract();
                let ch = &"SORRY"[i as usize..i as usize + 1];
                l.word(ch, 5 + i as i32 * 8, 15 + (t * 18.0) as i32, 1, 0.75 * (1.0 - t));
                l.word(ch, 5 + i as i32 * 8, 21 + (t * 14.0) as i32, 1, 0.40 * (1.0 - t));
            }
        }
        Mood::Dazed => {
            for i in 0..7i64 {
                l.word("?", 3 + ((i * 6 + f.tick(6.0)) % 42) as i32, 6 + (m.h(i, 4) * 22.0) as i32, 1 + (i % 2) as i32, 0.5 + 0.1 * i as f32);
            }
        }
        mood => {
            let word = if f.talks() { one(&["YES", "I AM", "WELL", "HERE", "IT IS", "THEN", "AND", "SEE", "I DO", "SO"], n) } else { match mood { Mood::Glad => if f.smile > 0.75 { "HELLO" } else { "GOOD" }, Mood::Sad => "SORRY", Mood::Tired => "WAIT", _ => "READY" } };
            // (what is the matter with it can be seen from how low on the screen it says it)
            let y = match mood { Mood::Sad => 21, Mood::Glad => 7, _ => 13 };
            let bright = match mood { Mood::Sad => 0.62, Mood::Glad => 1.05, _ => 0.92 };
            l.word(word, 4, y, 2, bright);
            if mood == Mood::Glad && !f.talks() {
                l.word("HELLO", 4, 0, 1, 0.30);
            } else if f.talks() {
                l.word(one(&["YES", "GO ON", "I AM", "HERE"], n / 3), 4, 1, 1, 0.34);
            }
            // the cursor: where it is looking, and what it blinks with
            let cx = 4 + ((f.gaze[0] + 1.0) * 14.0).round() as i32;
            let cy = (y + 14 - (f.gaze[1] * 2.0).round() as i32).min(h - 9);
            let high = (8.0 * blink).round() as i32;
            if y < 21 {
                l.rect(cx, cy + 8 - high.max(1), 6, high.max(1), if high > 1 { 1.0 } else { 0.5 });
            } else {
                l.rect(cx.min(36), h - 3, 6, if high > 3 { 2 } else { 1 }, 0.8);
            }
        }
    }
    if f.low {
        l.each(|x, y, v| if (3..=33).contains(&y) && (2..44).contains(&x) { v } else { 0.0 });
        l.word("LOW", 32, 1, 1, if f.tick(2.0) % 2 == 0 { 1.4 } else { 0.7 });
    }
    l.show(&mut c, f.power, glow, Rgb::hex(0xEFFFF0), 0.34);
    visage::scan(&mut c, m, s, x0, y0, w, h, true);
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- a86: two windows, and how far it has got

pub fn a86(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = blank(m, Rgb::hex(0x2A2620));
    let (x0, y0, w, h) = (6, 10, 40, 30);
    let glow = m.tints().glow;
    visage::glass(&mut c, m, x0, y0, w, h, Rgb::hex(0x261808), 6.0);
    let draw = |l: &mut Lit, f: &Feel, k: f32| {
        // two windows, each with a bar across the top of it: that is its brow, and it is all of one
        for i in 0..2 {
            let x = if i == 0 { 3 } else { 22 };
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let lid = f.lids[i];
            let high = (3.0 + 8.0 * lid.min(1.2)).round() as i32;
            let top = 4 + (11 - high) - (f.brow * 1.6).round() as i32;
            let shut = lid < 0.14;
            for a in 0..15 {
                let u = (a as f32 - 7.0) / 7.0 * out; // -1 at the nose .. 1 outside
                let y = top + (f.slant * -u * 2.4).round() as i32;
                l.rect(x + a, y, 1, 2, k);
                if a == 0 || a == 14 {
                    l.rect(x + a, y, 1, (15 - y).max(1), k * 0.8);
                }
            }
            l.rect(x, 14, 15, 1, k * 0.8);
            if !shut {
                let (gx, gy) = ((f.gaze[0] * 3.0).round() as i32, (f.gaze[1] * 2.0).round() as i32);
                let big = if f.mood == Mood::Afraid { 3 } else { 5 };
                let hh = big.min(high - 3).max(1);
                let py = (15 - high + 1 - gy + (high - hh) / 2).clamp(top + 3, 14 - hh);
                l.rect(x + 7 - big / 2 + gx, py, big, hh, k * 1.15);
            }
        }
        // how far it has got with it
        let n = 11;
        let full = if f.talks() { 0 } else { (((f.smile + 1.0) * 0.5) * n as f32).round() as i32 };
        for j in 0..n {
            let u = (j as f32 - 5.0) / 5.0;
            let y = 21 - (f.curve(u) * 4.0).round() as i32;
            let x = 4 + j * 3;
            if f.talks() {
                let v = (1.0 + 6.0 * f.open * m.h(j as i64, (f.open * 16.0) as i64)) as i32;
                l.rect(x, 23 - v / 2, 2, v, k);
            } else if f.teeth > 0.4 {
                l.rect(x, 20 + (j % 2) * 3, 2, 3, k);
            } else {
                l.rect(x, y, 2, 4, if j < full { k } else { k * 0.24 });
            }
        }
    };
    if burnt(m) > 0.0 {
        let mut old = Lit::new(x0, y0, w, h);
        draw(&mut old, &Feel::of(m, &FaceState::default()), 1.0);
        old.show(&mut c, burnt(m), glow, glow, 0.0);
    }
    if m.on {
        let mut l = Lit::new(x0, y0, w, h);
        match f.mood {
            Mood::Dazed => {
                l.centred("GENERAL", 20, 6, 1, 1.0);
                l.centred("FAILURE", 20, 13, 1, 1.0);
                l.rect(4 + (f.tick(4.0) % 3) as i32 * 5, 21, 4, 2, 1.0);
            }
            _ => draw(&mut l, &f, 0.92),
        }
        if f.tears > 0.2 {
            // figures fall out of the bottom of a window
            for i in 0..4i64 {
                let t = (f.clock * 0.6 + m.h(i, 12)).fract();
                l.word(one(&["1", "0"], i + f.tick(1.0)), if i % 2 == 0 { 8 } else { 27 } + (i as i32 - 1) * 2, 15 + (t * 13.0) as i32, 1, 0.9 * (1.0 - 0.5 * t));
            }
        }
        if f.low && f.tick(2.0) % 2 == 0 {
            l.word("LOW", 14, 0, 1, 1.3);
        }
        l.show(&mut c, f.power, glow, Rgb::hex(0xFFF2C8), 0.30);
    }
    visage::scan(&mut c, m, s, x0, y0, w, h, true);
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- proto: two lamps, a long way in

pub fn proto(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x0E1216));
    // smoked glass, with whatever room it is in lying across the top of it
    for y in 0..FACE {
        for x in 0..FACE {
            let (u, v) = ((x as f32 - 25.5) / 26.0, (y as f32 - 25.5) / 20.0);
            let d = (u * u + v * v).sqrt();
            let mut q = Rgb::hex(0x161C22).lerp(Rgb::hex(0x05070A), (d * 0.9).min(1.0));
            let sky = v + 0.62 + 0.30 * u * u;
            if sky < 0.0 {
                q = q.lerp(Rgb::hex(0x6E8694), (0.16 - sky * 0.55).clamp(0.0, 0.46));
            } else if sky < 0.07 {
                q = q.lerp(Rgb::hex(0x9FB6C2), 0.42);
            }
            if v > 0.55 && (v - 0.55 - 0.18 * u).abs() < 0.03 && u.abs() < 0.7 {
                q = q.lerp(Rgb::hex(0x6E8694), 0.22);
            }
            c.set(x, y, q);
        }
    }
    let glow = m.tints().glow;
    if m.on {
        let near = match f.mood { Mood::Afraid => 0.62, Mood::Angry => 1.12, Mood::Glad => 1.10, Mood::Sad | Mood::Weeping => 0.86, _ => 1.0 };
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let cx = 25.5 + out * (9.0 * near + if f.mood == Mood::Sad { 1.5 } else { 0.0 }) + f.gaze[0] * 5.0 + shake(m, &f, i) as f32;
            let cy = 26.5 - f.gaze[1] * 3.5 - f.brow * 1.6 + (-f.smile).max(0.0) * 4.0;
            let r = 4.4 * near * if f.mood == Mood::Afraid { 0.62 } else { 1.0 };
            let lid = f.lids[i as usize].min(1.0);
            let bright = f.power * match f.mood { Mood::Sad => 0.55, Mood::Weeping => 0.50, Mood::Afraid => 1.1, Mood::Glad => 1.15, Mood::Hurt => if m.h(i + 4, f.tick(12.0)) < 0.5 { 0.30 } else { 1.2 }, _ => 0.85 };
            for y in 6..46 {
                for x in 2..50 {
                    let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                    let d = dx.hypot(dy) / r;
                    let halo = (1.0 - d / 2.9).max(0.0).powi(2) * 0.46 * bright * (0.2 + 0.8 * lid);
                    if halo > 0.01 {
                        c.over(x, y, glow, halo);
                    }
                    // what covers them comes from above, from below when it is pleased, and aslant when it is not
                    let edge = dy > -r + (1.0 - lid) * 2.0 * r + f.slant.max(0.0) * -dx * out * 0.62 - f.slant.min(0.0) * dx * out * 0.50 && dy < r - f.smile.max(0.0) * 0.95 * r * (1.0 - (dx / r).powi(2) * 0.45);
                    if d < 1.0 && edge {
                        c.over(x, y, glow, (bright * if d < 0.55 { 1.0 } else { 0.72 }).min(1.0));
                        if d < 0.45 { c.over(x, y, Rgb::WHITE, 0.55 * bright.min(1.0)) }
                    }
                }
            }
        }
        // there is no breath in it, and the glass mists all the same
        if f.open > 0.08 {
            for y in 32..46 {
                for x in 12..40 {
                    let d = visage::oval(x as f32 - 25.5, y as f32 - 39.0, 6.0 + 7.0 * f.open, 2.5 + 4.0 * f.open, 2.0);
                    if d < 1.0 { c.over(x, y, Rgb::hex(0xB8C6CC), 0.34 * (1.0 - d * d) * (0.8 + 0.4 * m.h(x as i64 / 2, y as i64 / 2))) }
                }
            }
        }
        if f.tears > 0.1 || f.sweat > 0.6 {
            for i in 0..5i64 {
                let x = 9 + (34.0 * m.h(i, 3)) as i32;
                let t = (f.clock * 0.35 + m.h(i, 4)).fract();
                let y = 20 + (t * 22.0) as i32;
                for j in 0..6 { c.over(x, y - j, Rgb::hex(0xCFE4EE), 0.55 - 0.08 * j as f32) }
                c.over(x + 1, y, Rgb::hex(0xCFE4EE), 0.5);
            }
        }
        if f.low && f.tick(2.0) % 2 == 0 {
            c.rect(24, 42, 4, 2, Rgb::hex(0xD8452E));
        }
    }
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- standard: two strokes

pub fn standard(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x101318));
    for y in 0..FACE {
        for x in 0..FACE {
            let g = (x + y * 2) % 52;
            c.set(x, y, Rgb::hex(0x14181E).lerp(Rgb::hex(0x090B0E), (y as f32 / 52.0) * 0.9));
            if (7..12).contains(&g) && y < 28 { c.over(x, y, Rgb::hex(0x7E90A0), 0.10) }
        }
    }
    if m.on {
        let mut l = Lit::new(0, 0, FACE, FACE);
        let faint = 0.10;
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let lid = f.lids[i as usize];
            let wide = match f.mood { Mood::Afraid => 4, Mood::Hurt => 6, _ => 7 };
            let cx = 25.5 + out * 9.5 + f.gaze[0] * 3.0 + shake(m, &f, i) as f32;
            let cy = 21.5 - f.gaze[1] * 2.0 - f.brow * 1.0;
            let tilt = f.slant * 0.55 - 0.05 + if f.mood == Mood::Hurt { 0.35 } else { 0.0 };
            let high = (3.4 * lid.min(1.25) + if f.mood == Mood::Afraid { 2.0 } else { 0.0 }).max(0.8);
            for a in -wide..=wide {
                let u = a as f32 / wide as f32;
                let arch = f.smile.max(0.0) * 3.4 * (1.0 - u * u) - if lid < 0.2 { 1.2 * (1.0 - u * u) } else { 0.0 };
                let y = cy + tilt * -(a as f32) * out - arch + if f.mood == Mood::Hurt { (u * out).abs() * 1.5 } else { 0.0 };
                let h = high * (1.0 - 0.30 * f.smile.max(0.0)) * if u.abs() > 0.9 { 0.6 } else { 1.0 };
                for q in 0..h.ceil() as i32 {
                    l.dot((cx + a as f32).round() as i32, (y - h * 0.5 + q as f32).round() as i32, if q as f32 + 1.0 > h { 0.55 } else { 1.0 });
                }
            }
        }
        // where a mouth would be there is a row of points, that says only that it is speaking
        for j in 0..9i32 {
            let u = (j - 4) as f32 / 4.0;
            let on = f.talks() && (u.abs() < 0.25 + f.open || m.h(j as i64, (f.open * 14.0) as i64) < f.open);
            let y = 34 - (f.curve(u) * 4.5).round() as i32;
            let v = if on { 1.0 } else if f.smile.abs() > 0.3 { 0.42 } else { faint };
            l.rect(18 + j * 2, y, 1, if on { 2 } else { 1 }, v);
        }
        if f.tears > 0.2 {
            for i in 0..2 {
                let x = if i == 0 { 12 } else { 39 };
                let t = (f.clock * 0.7 + 0.5 * i as f32).fract();
                l.rect(x, 26 + (t * 8.0) as i32, 1, 3, 0.8 * (1.0 - t));
            }
        }
        if f.low {
            l.each(|_, y, v| if (y + f.tick(8.0) as i32) % 5 == 0 { v * 0.3 } else { v });
        }
        l.show(&mut c, f.power, m.tints().glow, Rgb::WHITE, 0.38);
    }
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- martmate: a ticket

pub fn martmate(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = blank(m, Rgb::hex(0x6A2A24));
    let (paper, ink) = (Rgb::hex(0xEDEAE0), Rgb::hex(0x1C1B1A));
    let (x0, y0, w, h) = (2, 9, 48, 29);
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let n = m.h(x as i64 / 5, y as i64 / 4);
            c.set(x, y, paper.scale(0.965 + 0.035 * n));
        }
    }
    // (the last of the light goes out of it and leaves what was printed)
    let ink = paper.lerp(ink, if m.on { (0.30 + 0.70 * f.power).min(1.0) } else { 1.0 });
    let red = Rgb::hex(0xC2342A);
    let say = |c: &mut Canvas, t: &str, y: i32, col: Rgb| visage::say(c, t, 26, y, col);
    let line = if !m.on { "OUT OF STOCK" } else if f.low { "LAST ONE" } else {
        match f.mood {
            Mood::Glad => if f.smile > 0.75 { "FRESH TODAY" } else { "HAPPY TO" },
            Mood::Sad => "REDUCED",
            Mood::Weeping => "MUST GO",
            Mood::Afraid => "HANDS OFF",
            Mood::Angry => "NOT FOR SALE",
            Mood::Hurt => "DAMAGED",
            Mood::Dazed => "SEE LABEL",
            Mood::Tired => "BEST BEFORE",
            Mood::Calm => "HAPPY TO HELP",
        }
    };
    // what it is, along the top: a strip of red behind it when it matters
    let loud = m.on && matches!(f.mood, Mood::Sad | Mood::Weeping | Mood::Angry | Mood::Hurt | Mood::Afraid);
    if loud { c.rect(x0, y0, w, 7, red) }
    if line.len() > 12 { visage::say(&mut c, "HAPPY TO", 18, y0 + 1, ink); visage::say(&mut c, "HELP", 43, y0 + 1, red) } else { say(&mut c, line, y0 + 1, if loud { paper } else { ink }) }
    // what it costs: two noughts and a point, and they look at one
    if m.on {
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let (cx, cy) = (25.5 + out * 11.0, 24.0);
            let lid = f.lids[i as usize].min(1.2);
            let (rx, ry) = (5.6f32, (7.2 * (0.14 + 0.86 * lid.min(1.1))).max(1.2));
            let (gx, gy) = (f.gaze[0] * 2.6, -f.gaze[1] * 2.0);
            for y in y0 + 7..y0 + 23 {
                for x in x0..x0 + w {
                    let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    let d = visage::oval(px, py, rx, ry, 2.6);
                    // (the top of a nought is cut off aslant when it is cross, and the outside of it droops when it is not well)
                    let cut = py < -ry + f.slant.max(0.0) * (-px * out + 4.0) * 0.62 + f.slant.min(0.0).abs() * (px * out + 4.0) * 0.46 && lid > 0.2;
                    let arch = f.smile > 0.42 && py > ry * 0.05;
                    if d < 1.0 && !cut && !arch {
                        let e = visage::oval(px - gx, py - gy, 1.7, 1.9, 2.0);
                        if d > 0.60 || lid < 0.25 || e < 1.0 { c.set(x, y, ink) }
                    } else if d < 1.05 && cut && py > -ry + f.slant.max(0.0) * (-px * out + 4.0) * 0.62 + f.slant.min(0.0).abs() * (px * out + 4.0) * 0.46 - 1.6 {
                        c.set(x, y, ink);
                    }
                }
            }
        }
        c.rect(25, 28, 2, 2, ink);
    } else {
        for x in [8, 19, 30, 41] { c.rect(x - 1, 25, 5, 2, ink) }
    }
    // and a row of bars, that will be read by something that does not look at the rest of it
    const BARS: &[u8; 34] = b"1011010011010110010110100110101101";
    for j in 0..34i32 {
        let u = (j - 17) as f32 / 17.0;
        let on = BARS[j as usize] == b'1';
        let k = if m.on { f.curve(u) } else { 0.0 };
        let mid = 35.0 - k * 3.4;
        let long = if m.on && f.talks() { 2.0 + 5.0 * f.open * m.h(j as i64, (f.open * 13.0) as i64) } else if m.on && f.teeth > 0.4 { if j % 4 < 2 { 4.5 } else { 1.5 } } else { 3.0 };
        if on {
            for y in (mid - long * 0.5).round() as i32..=(mid + long * 0.5).round() as i32 {
                if (y0..y0 + h).contains(&y) { c.set(9 + j, y, ink) }
            }
        }
    }
    if m.on && f.tears > 0.2 {
        // it has got wet, and it runs
        for i in 0..2 {
            let x = if i == 0 { 11 } else { 39 };
            for j in 0..(4.0 + 6.0 * f.tears) as i32 { c.over(x + (m.h(j as i64 / 3, i) * 2.0) as i32, 30 + j, ink, 0.55 - 0.045 * j as f32) }
        }
    }
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- jasper: two needles

pub fn jasper(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x1A1714));
    let glow = m.tints().glow;
    let sad = (-f.smile).max(0.0).max(f.tears) * (1.0 - f.slant.max(0.0));
    let cross = f.slant.max(0.0) * (1.0 - f.smile.max(0.0));
    // from straight up and outward: content they lean apart, glad they stand up, sad they hang, and cross they point at one
    let rest = match f.mood { Mood::Hurt => -158.0, Mood::Afraid => -40.0, Mood::Tired => 78.0, _ => 32.0 - 30.0 * f.smile.max(0.0) + 100.0 * sad - 158.0 * cross };
    let rest = if m.on { rest * f.power.powf(0.2) + (1.0 - f.power) * 60.0 } else { 146.0 };
    for i in 0..2i64 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (cx, cy, r) = (if i == 0 { 12.5 } else { 38.5 }, 15.5f32, 11.4f32);
        let lid = f.lids[i as usize].min(1.1);
        // lit from behind, and it blinks with that
        let lit = if m.on { (0.40 + 0.60 * lid) * (0.55 + 0.45 * f.power) } else { 0.40 };
        let jit = if m.on { shake(m, &f, i) as f32 * 11.0 + if f.mood == Mood::Hurt { 7.0 * ((f.clock * 21.0).sin()) } else { 0.0 } } else { 0.0 };
        // (one of them has stuck, on an old one)
        let own = if m.age() > 2.6 && i == (m.seed % 2) as i64 { rest * 0.4 + 60.0 } else { rest };
        let a = (own * out + f.gaze[0] * 24.0 + jit).to_radians();
        let (nx, ny) = (a.sin(), -a.cos());
        for y in 2..30 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = px.hypot(py) / r;
                if d > 1.0 { continue }
                let q = (px * out).atan2(-py).to_degrees(); // 0 up, on toward the outside
                let mut col = Rgb::hex(0xE8DDBE).lerp(glow, if m.on { 0.16 } else { 0.0 });
                if d > 0.62 && d < 0.90 {
                    // round the edge what it means: green on the outside, red where they cross
                    if (-175.0..-88.0).contains(&q) { col = Rgb::hex(0xC0392C) } else if (0.0..64.0).contains(&q) && d > 0.74 { col = Rgb::hex(0x5E9A5A) }
                    if (q.rem_euclid(30.0) - 15.0).abs() > 12.4 { col = Rgb::hex(0x2A2420) }
                }
                if d > 0.93 { col = col.scale(0.62) }
                col = col.scale(lit * (1.0 - 0.16 * d * d));
                // the needle, and what it turns on
                let along = px * nx + py * ny;
                let across = (px * ny - py * nx).abs();
                if along > -2.6 && along < r * 0.80 && across < if along < 0.0 { 1.3 } else { 1.05 - along * 0.045 } { col = Rgb::hex(0x1B1614) }
                if px.hypot(py) < 1.9 { col = Rgb::hex(0x9A6A3A) }
                // a glass over it
                if (px + py * 0.6 + 4.5).abs() < 1.0 && d < 0.88 { col = col.lerp(Rgb::WHITE, 0.30) }
                c.set(x, y, col);
            }
        }
        if f.tears > 0.2 && m.on {
            // there is water in the glass, and it stands at the bottom
            for y in 2..30 {
                for x in 0..FACE {
                    let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    let top = r * (0.92 - 0.9 * f.tears) + (px * 0.6 + f.clock * 5.0).sin() * 0.7;
                    if px.hypot(py) < r * 0.93 && py > top { c.over(x, y, Rgb::hex(0x6FB0C4), if py < top + 1.2 { 0.85 } else { 0.45 }) }
                }
            }
        }
    }
    // the fire, that is seen through the bars when it speaks
    for y in 33..48 {
        for x in 6..46 {
            let (u, v) = ((x as f32 - 25.5) / 18.0, y as f32 - 40.0);
            let line = -f.curve(u) * 4.6;
            let near = (1.0 - (v - line).abs() / (1.6 + 5.0 * f.open)).max(0.0);
            let heat = if m.on { (0.10 + near * (0.55 + 0.45 * f.open)) * f.power * (0.8 + 0.4 * m.h(x as i64 / 2, y as i64 / 2 + f.tick(6.0))) } else { 0.0 };
            c.set(x, y, Rgb::hex(0x120E0C).lerp(glow, heat.min(1.0)).lerp(Rgb::hex(0xFFF0C0), ((heat - 0.75) * 1.6).clamp(0.0, 0.7)));
        }
    }
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- t5: something for a camera to find

pub fn t5(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let t = m.tints();
    let mut c = blank(m, t.shell);
    let (yellow, black) = (Rgb::hex(0xF0C234), Rgb::hex(0x17171A));
    // they are quarters, and how they stand is how it is. They begin to turn before it knows why
    let stand = match f.mood { Mood::Afraid => f.clock * 260.0, Mood::Dazed => f.clock * 420.0, Mood::Hurt => 45.0 + 10.0 * (f.clock * 30.0).sin(), _ => f.slant.max(0.0) * 36.0 - (-f.smile).max(0.0) * 34.0 };
    for i in 0..2i64 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (cx, cy, r) = (if i == 0 { 13.0 } else { 39.0 }, 18.0f32, 10.9f32);
        let lid = if m.on { f.lids[i as usize] } else { 0.0 };
        let a = (stand * out + f.gaze[0] * 16.0).to_radians();
        let small = match f.mood { Mood::Afraid => 0.78, Mood::Glad => 1.0, _ => 0.92 };
        let (gx, gy) = (f.gaze[0] * 1.6, -f.gaze[1] * 1.6);
        for y in 5..32 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = px.hypot(py) / r;
                if d > 1.0 { continue }
                let (qx, qy) = (px - gx, py - gy);
                let e = qx.hypot(qy) / r / small;
                let (rx, ry) = (qx * a.cos() + qy * a.sin(), qy * a.cos() - qx * a.sin());
                let mut col = if e > 0.98 { Rgb::hex(0xE9E2CC) } else if e > 0.86 { black } else if (rx > 0.0) == (ry > 0.0) { black } else { yellow };
                if m.on && e < 0.16 { col = t.glow.lerp(Rgb::WHITE, 0.4) }
                col = col.scale(if m.on { 0.55 + 0.45 * f.power } else { 0.72 });
                // a shutter from above, and one from below when it is pleased
                let up = -r + (1.0 - lid.min(1.0)) * 2.0 * r + f.slant.max(0.0) * (-px * out) * 0.5 + f.slant.min(0.0) * (px * out) * -0.40;
                let low = r - f.smile.max(0.0) * 7.5 * (1.0 - (px / r).powi(2) * 0.5);
                if py < up || py > low {
                    col = t.shell.scale(if (py - up).abs() < 1.1 || (py - low).abs() < 1.1 { 0.45 } else { 0.86 });
                }
                c.set(x, y, col);
            }
        }
    }
    // the join, and what holds it. It opens as far as the wire lets it
    let gap = if m.on { f.open * 4.2 } else { 0.0 };
    for x in 5..47 {
        let u = (x as f32 + 0.5 - 26.0) / 21.0;
        let y = 41.0 - if m.on { f.curve(u) * 5.0 } else { 0.0 };
        for q in -4..=4 {
            let v = q as f32;
            let yy = (y + v).round() as i32;
            if v.abs() <= gap * (1.0 - u * u) { c.set(x, yy, Rgb::hex(0x141114)) } else if v.abs() <= gap * (1.0 - u * u) + 0.6 { c.set(x, yy, black.lerp(t.shell, 0.15)) }
        }
        if x % 5 == 1 {
            let bare = m.age() > 1.6 && m.h(x as i64, 6) < 0.25;
            if !bare { for q in -3..=3 { c.set(x, (y + q as f32).round() as i32, Rgb::hex(if q < 0 { 0xD8DCE0 } else { 0x9AA0A6 })) } }
        }
    }
    if f.teeth > 0.4 && m.on {
        for x in (9..43).step_by(3) { c.rect(x, 39, 1, 5, black) }
    }
    if f.tears > 0.2 && m.on {
        // it was filled with something, and it has always leaked
        visage::run_down(&mut c, m, 9, 29, (3.0 + 8.0 * f.tears) as i32, Rgb::hex(0x2E6A8A), 81);
        visage::run_down(&mut c, m, 41, 29, (2.0 + 7.0 * f.tears) as i32, Rgb::hex(0x2E6A8A), 82);
    }
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- m1: nothing, and a light behind it

pub fn m1(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let t = m.tints();
    let mut c = blank(m, t.shell);
    // a place where eyes would be, and one where there would be a mouth: only so much as a thumb leaves
    for y in 0..FACE {
        for x in 0..FACE {
            let (px, py) = ((x as f32 - 25.5).abs() - 9.5, y as f32 - 21.0);
            let d = visage::oval(px, py, 6.5, 4.2, 2.0);
            if d < 1.0 { c.over(x, y, t.shell.mix(Rgb::hex(0x6A5E50), 0.5), 0.20 * (1.0 - d)) }
            let d = visage::oval(x as f32 - 25.5, y as f32 - 37.5, 6.0, 1.8, 2.0);
            if d < 1.0 { c.over(x, y, t.shell.mix(Rgb::hex(0x6A5E50), 0.5), 0.14 * (1.0 - d)) }
        }
    }
    if m.on {
        let glow = t.glow;
        let hot = Rgb::hex(0xFFFBEE);
        // how far up it has come: not all the way, for nothing in particular
        let near = match f.mood { Mood::Calm => 0.80, Mood::Tired => 0.46, Mood::Sad => 0.54, Mood::Weeping => 0.52, Mood::Glad => 0.98, Mood::Afraid => 1.0, Mood::Angry => 1.05, Mood::Hurt => 0.4 + 0.7 * m.h(f.tick(11.0), 3), Mood::Dazed => 0.5 + 0.3 * (f.clock * 4.0).sin() } * f.power + 0.18 * f.open;
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let lid = f.lids[i as usize];
            let (cx, cy) = (25.5 + out * 9.6 + f.gaze[0] * 3.2 + shake(m, &f, i as i64) as f32 * 0.6, 21.0 - f.gaze[1] * 2.4 - f.brow * 1.2 + (-f.smile).max(0.0) * 1.6);
            let (wide, high) = (6.4 * if f.mood == Mood::Afraid { 0.72 } else { 1.0 }, (0.55 + 1.35 * (lid - 0.1).max(0.0)) * if f.mood == Mood::Afraid { 1.5 } else { 1.0 });
            for y in 6..40 {
                for x in 2..50 {
                    let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                    let u = dx / wide;
                    let bend = f.slant * -dx * out * 0.42 - f.smile.max(0.0) * 2.6 * (1.0 - u * u).max(-0.6) + (-f.smile).max(0.0) * 1.6 * (1.0 - u * u).max(-0.6) * 0.0;
                    let v = (dy - bend) / high;
                    let d = visage::oval(u, v, 1.0, 1.0, 2.2);
                    let soft = (1.0 - (visage::oval(dx / (wide + 5.5), (dy - bend) / (high + 5.0), 1.0, 1.0, 2.0))).max(0.0);
                    if lid > 0.12 {
                        c.over(x, y, glow, (soft * soft * 0.75 * near).min(0.7));
                        if d < 1.0 { c.over(x, y, hot.lerp(glow, d * 0.5), (near * (1.25 - 0.45 * d)).min(1.0)) }
                    }
                }
            }
        }
        // and when it speaks there is a warmth where the words would come from
        let say = f.open.max(f.teeth * 0.6);
        if say > 0.06 || f.smile.abs() > 0.4 {
            for y in 30..47 {
                for x in 8..44 {
                    let u = (x as f32 - 25.5) / (6.0 + 6.0 * f.wide);
                    let v = (y as f32 - 38.0 + f.curve(u) * 5.0) / (1.4 + 4.0 * say);
                    let d = (u * u + v * v).sqrt();
                    if d < 1.0 { c.over(x, y, glow, (1.0 - d) * (0.30 + 0.60 * say) * near.min(1.0)) }
                }
            }
        }
        if f.tears > 0.2 {
            for i in 0..2 {
                let x = if i == 0 { 13 } else { 38 };
                for j in 0..14 { c.over(x, 25 + j, glow, 0.42 * f.tears * (1.0 - j as f32 / 15.0)) }
            }
        }
    }
    visage::wear(&mut c, m, s, true);
    c
}

// ---------------------------------------------------------------- porter: two latches

pub fn porter(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let t = m.tints();
    let hide = t.second.mix(Rgb::hex(0xC08A52), 0.45);
    let mut c = blank(m, hide);
    let brass = t.trim;
    let (y0, y1) = (9, 42);
    // grain, and stitches inside the edge
    for y in y0..y1 {
        for x in 0..FACE {
            if m.h(x as i64 / 2, y as i64) < 0.16 { c.over(x, y, hide.scale(0.72), 0.30) }
            let e = x.min(FACE - 1 - x).min(y - y0).min(y1 - 1 - y);
            if e == 2 && (x + y) % 4 < 2 { c.over(x, y, Rgb::hex(0xE8C890), 0.75) }
            if e == 0 { c.over(x, y, Rgb::hex(0x2A1A12), 0.5) }
        }
    }
    // where it opens. It opens for nobody, except to say that it will take that up
    let gap = if m.on { f.open * 5.0 } else { 0.0 };
    let line = |u: f32| 33.0 - if m.on { f.curve(u) * 4.6 } else { 0.0 };
    for x in 3..49 {
        let u = (x as f32 + 0.5 - 26.0) / 23.0;
        let y = line(u);
        let g = gap * (1.0 - u * u * 0.75);
        for q in -1..=(g.ceil() as i32 + 1) {
            let yy = (y + q as f32).round() as i32;
            let v = q as f32;
            let col = if v < 0.0 { brass.scale(1.08) } else if v <= g { Rgb::hex(0x3A1018).lerp(Rgb::hex(0x7A2434), if x % 3 == 0 { 0.7 } else { 0.2 }) } else { Rgb::hex(0x24140E) };
            c.set(x, yy, col);
        }
        if f.teeth > 0.4 && m.on && x % 3 != 0 { c.set(x, (y + 1.0) as i32, brass.scale(0.9)); c.set(x, (y + 2.0) as i32, brass.scale(0.6)) }
    }
    // a keyhole, which is all the nose it has
    c.rect(23, 26, 6, 6, brass.scale(0.92));
    c.rect(23, 31, 6, 1, brass.scale(0.55));
    c.rect(25, 27, 2, 2, Rgb::hex(0x1A100C));
    c.rect(25, 29, 2, 2, Rgb::hex(0x1A100C));
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let cx = if i == 0 { 13 } else { 39 };
        let lid = if m.on { f.lids[i as usize] } else { 0.0 };
        // a long tongue from the latch down to the line
        let u = (cx as f32 + 0.5 - 26.0) / 23.0;
        for y in 25..=(line(u) as i32) { for x in cx - 2..=cx + 2 { c.set(x, y, brass.scale(if x == cx - 2 { 1.14 } else if x == cx + 2 { 0.62 } else { 0.90 })) } }
        c.rect(cx - 3, line(u) as i32 - 2, 7, 3, brass.scale(0.78));
        // the plate, sunk where the button is
        for y in 11..26 {
            for x in cx - 8..=cx + 8 {
                let e = (x - cx + 8).min(cx + 8 - x).min(y - 11).min(25 - y);
                let round = (x - cx).abs() == 8 && (y == 11 || y == 25);
                if round { continue }
                c.set(x, y, if e == 0 { brass.scale(if y == 11 || x == cx - 8 { 1.18 } else { 0.55 }) } else if e == 1 { brass.scale(0.92) } else { Rgb::hex(0x2A1C14) });
            }
        }
        if lid > 0.10 {
            // the button looks about: it is what gives when somebody knows where to press
            let (gx, gy) = ((f.gaze[0] * 3.0).round() as i32, -(f.gaze[1] * 2.0).round() as i32);
            let r = match f.mood { Mood::Afraid => 2.2f32, Mood::Glad => 3.6, _ => 3.2 };
            for y in -4i32..=4 {
                for x in -4i32..=4 {
                    let d = (x as f32).hypot(y as f32);
                    if d < r {
                        let q = t.glow.lerp(brass, if m.on { 0.25 + 0.6 * (1.0 - f.power) } else { 1.0 });
                        c.set(cx + gx + x, 18 + gy + y, if d < r - 1.2 { q.lerp(Rgb::WHITE, if x < 0 && y < 0 { 0.5 } else { 0.0 }) } else { q.scale(0.75) });
                    }
                }
            }
        }
        // and the flap over it, that comes down
        let edge = 13.0 + (1.0 - lid.min(1.1)) * 10.5 - (lid - 1.0).max(0.0) * 6.0;
        for x in cx - 6..=cx + 6 {
            let u = (x - cx) as f32 / 6.0 * out; // -1 toward the keyhole
            let e = edge + f.slant.max(0.0) * (1.0 - u) * 2.6 + (-f.slant).max(0.0) * (1.0 + u) * 2.2;
            for y in 13..=(e.round() as i32).min(23) {
                c.set(x, y, brass.scale(if y as f32 > e - 1.2 { 0.50 } else if y == 13 { 1.1 } else { 0.86 }));
            }
            let up = 24.0 - f.smile.max(0.0) * 5.0 * (1.0 - u * u * 0.6);
            for y in (up.round() as i32).max(14)..24 { if f.smile > 0.15 && lid > 0.1 { c.set(x, y, brass.scale(if (y as f32) < up + 0.8 { 1.12 } else { 0.80 })) } }
        }
        if f.tears > 0.2 && m.on { visage::run_down(&mut c, m, cx - 1 + i, 25, (4.0 + 9.0 * f.tears) as i32, Rgb::hex(0x9FC4D0), 90 + i as i64) }
    }
    visage::wear(&mut c, m, s, false);
    c
}

// ---------------------------------------------------------------- warden: one light, that goes to and fro

pub fn warden(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x0C0D11));
    let (x0, y0, w, h) = (2, 17, 48, 13);
    let plate = m.tints().shell.scale(0.50);
    if m.on {
        let mut l = Lit::new(x0, y0, w, h);
        // where it is looking, and what it has just looked at
        let sweep = match f.mood { Mood::Afraid => (f.clock * 7.0).sin() * 0.9, Mood::Dazed => (f.clock * 3.0).sin(), _ => f.gaze[0] * 0.78 };
        let at = 23.5 + sweep * 17.0;
        let wide = match f.mood { Mood::Angry => 13.0, Mood::Afraid => 2.6, Mood::Glad => 9.0, Mood::Hurt => 4.0, Mood::Sad | Mood::Weeping => 5.0, _ => 5.6 };
        let mid = 6.2 - f.gaze[1] * 1.6 + (-f.smile).max(0.0) * 2.4 * (1.0 - f.slant.max(0.0));
        for y in 0..h {
            for x in 0..w {
                let d = x as f32 - at;
                let bow = f.smile.max(0.0) * -(1.0 - (d / wide).powi(2)).max(-1.0) * 2.0 + (-f.smile).max(0.0) * (1.0 - f.slant.max(0.0)) * (d / wide).powi(2).min(1.4) * 1.8;
                let v = (y as f32 - mid - bow).abs();
                let core = (1.0 - d.abs() / wide).max(0.0).powf(0.7);
                // (it leaves a little of itself behind wherever it has been)
                let trail = if d * sweep < 0.0 { (1.0 - d.abs() / (wide + 16.0)).max(0.0) * 0.34 } else { 0.0 };
                let thick = 1.6 + if f.mood == Mood::Angry { 1.3 } else { 0.0 } + f.open * 2.4;
                let k = (core.max(trail)) * (1.0 - v / thick).max(0.0).powf(0.6) * if f.mood == Mood::Hurt && m.h(x as i64 / 3, f.tick(16.0)) < 0.4 { 0.2 } else { 1.0 };
                l.dot(x, y, k * 1.25 + if v < 0.6 { 0.07 } else { 0.0 });
            }
        }
        l.show(&mut c, f.power, m.tints().glow, Rgb::hex(0xFFE0C8), 0.42);
    }
    // two plates close on it from above and below, each in two halves
    let lid = if m.on { f.lid } else { 0.0 };
    for x in 0..w {
        let u = (x as f32 - 23.5) / 24.0;
        let top = (1.0 - lid.min(1.2)) * 5.2 + 0.8 + f.slant.max(0.0) * (1.0 - u.abs()) * 3.6 + (-f.slant).max(0.0) * u.abs() * 3.0;
        let low = h as f32 - 1.0 - (1.0 - lid.min(1.0)) * 4.4 - f.squint * 1.6;
        for y in 0..h {
            let v = y as f32 + 0.5;
            if v < top || v > low {
                let e = (v - top).abs().min((v - low).abs());
                c.set(x0 + x, y0 + y, plate.scale(if e < 1.0 { 1.7 } else if (x - 24).abs() < 1 { 0.6 } else { 1.0 }));
            }
        }
    }
    if m.on && f.tears > 0.2 { for i in 0..3 { let y = y0 + 9 + ((f.clock * 0.8 + 0.3 * i as f32).fract() * 4.0) as i32; c.over(20 + i * 6, y, m.tints().glow, 0.6) } }
    visage::wear(&mut c, m, s, false);
    c
}

/// So many points of a line that shakes: for whatever trembles when it is afraid.
pub fn shake(m: &Mask, f: &Feel, k: i64) -> i32 {
    if f.mood == Mood::Afraid || f.sweat > 0.5 { (hash01(m.seed, &[k, f.tick(14.0)]) * 2.99) as i32 - 1 } else { 0 }
}
