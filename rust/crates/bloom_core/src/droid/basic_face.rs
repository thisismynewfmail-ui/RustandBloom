//! The faces of basic humanoids: a cursor, a dial, a price, a row of slats. They were given these to say READY with, and
//! they have to say everything with them.
//!
//! All of them read the same `FaceState` as a face of flesh does, through `Feel`, which says it in few enough words for a
//! thing that has only one lamp. What is lit is drawn as light (`Lit`): so bright, with a glow about it, and burnt in
//! where it has stood too long.

pub use super::knackers::{gleaner_face as gleaner, remnant_face as remnant};
pub use super::staff::notary_face as notary;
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
        // (and a tube that somebody has been at has not much of a picture left: half of it, or next to none)
        let tube = [1.0, 0.55, 0.14][s.ruined.iter().filter(|r| **r > 0.35).count()];
        Feel {
            mood, lid: lid.clamp(0.0, 1.3), lids: s.lid.map(|v| v.clamp(0.0, 1.3)), slant, squint: squint.clamp(0.0, 1.0), brow, smile: s.smile.clamp(-1.0, 1.0),
            gaze: [mean([s.gaze[0][0], s.gaze[1][0]]).clamp(-1.0, 1.0), mean([s.gaze[0][1], s.gaze[1][1]]).clamp(-1.0, 1.0)],
            open: s.open.clamp(0.0, 1.0), wide: s.wide, teeth: s.teeth, blush: s.blush, tears: s.tears, sweat: s.sweat, tired: s.tired,
            power: tube * sag * (1.0 - old) * (1.0 - 0.30 * s.tired.clamp(0.0, 1.0)), low, clock: s.clock,
        }
    }
    /// Is it saying something?
    pub fn talks(&self) -> bool {
        // (whoever laughs, or is afraid, or weeps, has its mouth open a little without that)
        self.open > match self.mood { Mood::Glad => 0.33, Mood::Afraid => 0.44, Mood::Weeping => 0.32, Mood::Hurt => 9.0, _ => 0.10 }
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

// ---------------------------------------------------------------- age

/// How a face gives out.
#[derive(Clone, Copy)]
enum Old {
    /// it is painted on, and comes off as paint does
    Paint,
    /// it is all of one piece, and cracks
    China,
    /// there is a sheet of glass before it, here, and behind that dots which go out a line at a time
    Glass([i32; 4]),
    /// a round glass or two: where, and how far across
    Round(&'static [[f32; 3]]),
}
/// What use and ill use leave on it. A porcelain face has eyes as high as a hand, and can be blotted from edge to edge and
/// still be seen to weep. One of these has a dozen dots to do that with: so they are let off the worst of the blots, and
/// fail as tubes and lamps and dials do.
fn aged(c: &mut Canvas, m: &Mask, s: &FaceState, how: Old) {
    let a = m.age();
    let mut young = m.clone();
    young.head.grade = (m.head.grade + if matches!(how, Old::Paint | Old::China) { 1 } else { 2 }).min(5);
    visage::wear(c, &young, s, matches!(how, Old::China));
    match how {
        Old::Paint | Old::China => {}
        Old::Glass([x0, y0, w, h]) => {
            if a > 1.5 {
                for y in 0..h {
                    let lost = m.h(y as i64, 611) < 0.040 * (a - 1.3);
                    for x in 0..w {
                        // the corners go first, where it was never quite as good
                        let (u, v) = ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0, (y as f32 + 0.5) / h as f32 * 2.0 - 1.0);
                        let out = u.abs().powi(3) + v.abs().powi(3) + 0.55 * m.h(x as i64 / 3, y as i64 / 2 + 640);
                        if lost || out > 2.1 - 0.17 * a { c.over(x0 + x, y0 + y, Rgb::hex(0x0E0D0E), if lost { 0.78 } else { 0.60 }) }
                    }
                }
            }
            for i in 0..(a - 1.7).max(0.0).ceil() as i64 {
                let q = |k: i64| m.h(i * 5 + k, 620);
                let (left, low) = (q(1) < 0.5, q(2) < 0.6);
                let at = (x0 as f32 + w as f32 * if left { 0.06 + 0.16 * q(3) } else { 0.94 - 0.16 * q(3) }, y0 as f32 + h as f32 * if low { 0.92 - 0.2 * q(4) } else { 0.08 + 0.2 * q(4) });
                star(c, m, at, 0.42 * w as f32, 630 + i * 9, &|x, y| x >= x0 && y >= y0 && x < x0 + w && y < y0 + h);
            }
        }
        Old::Round(v) => {
            for (i, q) in v.iter().enumerate() {
                if a > 1.7 && m.h(i as i64, 660) < 0.26 * (a - 1.2) {
                    let t = m.h(i as i64, 661) * std::f32::consts::TAU;
                    let at = (q[0] + t.sin() * q[2] * 0.62, q[1] + t.cos() * q[2] * 0.62);
                    star(c, m, at, q[2] * 1.5, 670 + i as i64 * 9, &|x, y| (x as f32 + 0.5 - q[0]).hypot(y as f32 + 0.5 - q[1]) < q[2]);
                }
            }
        }
    }
}
/// Where something hit the glass: lines from there, out, in the light that glass has where it is broken.
fn star(c: &mut Canvas, m: &Mask, at: (f32, f32), long: f32, k: i64, on: &dyn Fn(i32, i32) -> bool) {
    let n = 5 + (m.h(k, 1) * 3.0) as i64;
    let turn = m.h(k, 2);
    let mut dot = |x: f32, y: f32, v: f32| {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        if on(x, y) { c.over(x, y, Rgb::hex(0xC6D2D6), v) }
        if on(x + 1, y + 1) { c.over(x + 1, y + 1, Rgb::hex(0x08080A), 0.45 * v) }
    };
    for i in 0..n {
        let t = (i as f32 + turn + 0.5 * m.h(k + i, 3)) / n as f32 * std::f32::consts::TAU;
        let l = long * (0.35 + 0.65 * m.h(k + i, 4));
        let bend = (m.h(k + i, 5) - 0.5) * 0.9;
        for j in 0..l as i32 {
            let u = j as f32 / l;
            let t = t + bend * u;
            dot(at.0 + t.cos() * j as f32, at.1 + t.sin() * j as f32, 0.72 * (1.0 - 0.7 * u));
        }
    }
    dot(at.0, at.1, 0.95);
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
        aged(&mut c, m, s, Old::Glass([x0, y0, w, h]));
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
            let word = if f.talks() { one(&["YES", "I AM", "WELL", "HERE", "IT IS", "THEN", "AND", "SEE", "I DO", "SO"], n) } else { match mood { Mood::Glad => if f.open > 0.15 { "HA HA" } else if f.smile > 0.75 { "HELLO" } else { "GOOD" }, Mood::Sad => "SORRY", Mood::Tired => "WAIT", _ => "READY" } };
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
    aged(&mut c, m, s, Old::Glass([x0, y0, w, h]));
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
                let y = top + (f.slant * -u * 3.6).round() as i32 + (f.slant.max(0.0) * 1.4) as i32;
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
                let py = (15 - high + 1 - gy + (high - hh) / 2).min(14 - hh).max(top + 2);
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
    aged(&mut c, m, s, Old::Glass([x0, y0, w, h]));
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
                    let edge = dy > -r + (1.0 - lid) * 2.0 * r + f.slant.max(0.0) * (r * 0.8 - dx * out * 1.25) - f.slant.min(0.0) * (r * 0.5 + dx * out * 0.95) && dy < r - f.smile.max(0.0) * 0.95 * r * (1.0 - (dx / r).powi(2) * 0.45);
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
    aged(&mut c, m, s, Old::Round(&[[26.0, 26.0, 21.0]]));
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
    aged(&mut c, m, s, Old::Glass([7, 14, 38, 26]));
    c
}

// ---------------------------------------------------------------- martmate: a ticket

pub fn martmate(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = blank(m, Rgb::hex(0x6A2A24));
    let (paper, ink) = (Rgb::hex(0xEDEAE0), Rgb::hex(0x1C1B1A));
    let (x0, y0, w, h) = (1, 9, 50, 29);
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
            Mood::Calm => "HERE TO HELP",
        }
    };
    // what it is, along the top: a strip of red behind it when it matters
    let loud = m.on && matches!(f.mood, Mood::Sad | Mood::Weeping | Mood::Angry | Mood::Hurt | Mood::Afraid);
    if loud { c.rect(x0, y0, w, 7, red) }
    say(&mut c, line, y0 + 1, if loud { paper } else { ink });
    if m.on && line == "HERE TO HELP" { visage::say(&mut c, "HELP", 42, y0 + 1, red) }
    // what it costs: two noughts and a point, and they look at one
    if m.on {
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let (cx, cy) = (25.5 + out * 11.0, 23.0 + (-f.smile).max(0.0) * 1.2);
            let lid = f.lids[i as usize].min(1.2);
            let (rx, ry) = (5.6f32, (6.4 * (0.14 + 0.86 * lid.min(1.1))).max(1.2));
            let (gx, gy) = (f.gaze[0] * 2.6, -f.gaze[1] * 2.0);
            for y in y0 + 7..y0 + 23 {
                for x in x0..x0 + w {
                    let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    let d = visage::oval(px, py, rx, ry, 2.6);
                    // (the top of a nought is cut off aslant when it is cross, and the outside of it droops when it is not well)
                    let cut = py < -ry + f.slant.max(0.0) * (-px * out + 5.0) * 0.95 + f.slant.min(0.0).abs() * (px * out + 5.0) * 0.78 && lid > 0.2;
                    let arch = f.smile > 0.42 && py > ry * 0.05;
                    if d < 1.0 && !cut && !arch {
                        let e = visage::oval(px - gx, py - gy, 1.7, 1.9, 2.0);
                        if d > 0.60 || lid < 0.25 || e < 1.0 { c.set(x, y, ink) }
                    } else if d < 1.05 && cut && py > -ry + f.slant.max(0.0) * (-px * out + 5.0) * 0.95 + f.slant.min(0.0).abs() * (px * out + 5.0) * 0.78 - 1.8 {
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
        let mid = 33.6 - k * 4.6;
        let long = if m.on && f.talks() { 2.0 + 4.0 * f.open * m.h(j as i64, (f.open * 13.0) as i64) } else if m.on && f.teeth > 0.4 { if j % 4 < 2 { 4.5 } else { 1.5 } } else { 2.6 };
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
    aged(&mut c, m, s, Old::Paint);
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
    let rest = match f.mood { Mood::Hurt => -158.0, Mood::Afraid => -34.0, Mood::Tired => 78.0, Mood::Angry => -118.0 - 26.0 * cross, Mood::Sad | Mood::Weeping => 96.0 + 40.0 * sad, _ => 32.0 - 30.0 * f.smile.max(0.0) + 100.0 * sad };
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
                if along > -2.6 && along < r * 0.80 && across < if along < 0.0 { 1.6 } else { 1.45 - along * 0.055 } { col = if along > r * 0.50 { Rgb::hex(0xA8281E) } else { Rgb::hex(0x1B1614) } }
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
            let heat = if m.on { (0.16 + near * (0.85 + 0.45 * f.open)) * f.power * (0.8 + 0.4 * m.h(x as i64 / 2, y as i64 / 2 + f.tick(6.0))) } else { 0.0 };
            c.set(x, y, Rgb::hex(0x120E0C).lerp(glow, heat.min(1.0)).lerp(Rgb::hex(0xFFF0C0), ((heat - 0.75) * 1.6).clamp(0.0, 0.7)));
        }
    }
    aged(&mut c, m, s, Old::Round(&[[12.5, 15.5, 11.4], [38.5, 15.5, 11.4]]));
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
                let up = -r + (1.0 - lid.min(1.0)) * 2.0 * r + f.slant.max(0.0) * (6.5 - px * out * 0.95) + (-f.slant).max(0.0) * (4.5 + px * out * 0.80);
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
    aged(&mut c, m, s, Old::Paint);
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
            let d = visage::oval(px, py, 9.0, 6.0, 2.0);
            if d < 1.0 { c.over(x, y, t.shell.mix(Rgb::hex(0x6A5E50), 0.6), 0.46 * (1.0 - d)) }
            let d = visage::oval(x as f32 - 25.5, y as f32 - 37.5, 6.0, 1.8, 2.0);
            if d < 1.0 { c.over(x, y, t.shell.mix(Rgb::hex(0x6A5E50), 0.5), 0.14 * (1.0 - d)) }
        }
    }
    if m.on {
        let glow = t.glow;
        let hot = Rgb::hex(0xFFFBEE);
        // how far up it has come: not all the way, for nothing in particular
        let near = match f.mood { Mood::Calm => 0.88, Mood::Tired => 0.50, Mood::Sad => 0.66, Mood::Weeping => 0.62, Mood::Glad => 0.98, Mood::Afraid => 1.0, Mood::Angry => 1.05, Mood::Hurt => 0.4 + 0.7 * m.h(f.tick(11.0), 3), Mood::Dazed => 0.5 + 0.3 * (f.clock * 4.0).sin() } * f.power + 0.18 * f.open;
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let lid = f.lids[i as usize];
            let (cx, cy) = (25.5 + out * 9.6 + f.gaze[0] * 3.2 + shake(m, &f, i as i64) as f32 * 0.6, 21.0 - f.gaze[1] * 2.4 - f.brow * 1.2 + (-f.smile).max(0.0) * 1.6);
            let (wide, high) = (6.4 * if f.mood == Mood::Afraid { 0.72 } else { 1.0 }, (0.55 + 1.35 * (lid - 0.1).max(0.0)) * if f.mood == Mood::Afraid { 1.5 } else { 1.0 });
            for y in 6..40 {
                for x in 2..50 {
                    let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                    let u = dx / wide;
                    let bend = f.slant * -dx * out * 0.42 - f.smile.max(0.0) * 2.6 * (1.0 - u * u).max(-0.6);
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
    aged(&mut c, m, s, Old::China);
    // what is on the bulb itself, for whoever can see that far in (`m1_head`)
    let lamp = if m.on { t.glow.lerp(Rgb::hex(0xFFFBEE), 0.75).scale(0.55 + 0.45 * f.power * match f.mood { Mood::Hurt => m.h(f.tick(11.0), 3), Mood::Sad | Mood::Weeping | Mood::Tired => 0.5, _ => 1.0 }) } else { Rgb::hex(0x8E887A) };
    c.rect(24, 51, 4, 1, lamp);
    // it is worth less with every crack in it, and one can see more of it
    if m.on && m.age() > 1.5 {
        let much = f.power * match f.mood { Mood::Tired => 0.45, Mood::Sad | Mood::Weeping => 0.62, Mood::Hurt => 0.4 + 0.6 * m.h(f.tick(11.0), 3), _ => 0.92 };
        for i in 0..(m.age() + 0.5) as i64 {
            let q = |k: i64| m.h(i * 6 + k, 700);
            let (mut x, mut y) = if i % 2 == 0 { (if q(1) < 0.5 { 2.0 } else { 49.0 }, 8.0 + 36.0 * q(2)) } else { (8.0 + 36.0 * q(1), if q(2) < 0.7 { 1.0 } else { 50.0 }) };
            let to = (25.5 + 20.0 * (q(3) - 0.5), 24.0 + 16.0 * (q(4) - 0.5));
            let long = 13 + (q(5) * 14.0) as i64;
            for j in 0..long {
                let d = ((to.0 - x).powi(2) + (to.1 - y).powi(2)).sqrt().max(1.0);
                x += (to.0 - x) / d + (m.h(i * 40 + j / 2, 701) - 0.5) * 2.2;
                y += (to.1 - y) / d + (m.h(i * 40 + j / 2, 702) - 0.5) * 2.2;
                let v = much * (1.0 - 0.6 * j as f32 / long as f32);
                let (px, py) = (x as i32, y as i32);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { c.over(px + dx, py + dy, t.glow, 0.34 * v) }
                c.over(px, py, Rgb::hex(0xFFFBEE), v);
            }
        }
    }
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
    aged(&mut c, m, s, Old::Paint);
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
    aged(&mut c, m, s, Old::Glass([x0, y0, w, h]));
    c
}

// ---------------------------------------------------------------- morse: seven slats, and a lamp behind them

pub fn morse(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x17120F));
    let glow = m.tints().glow;
    const N: i32 = 8;
    let step = 52.0 / N as f32;
    let old = m.age();
    // it speaks in lamps: long, short, and dark between
    let flash = if f.talks() { if f.open > 0.34 { 1.35 } else { 0.10 } } else { 1.0 };
    let lamp = if m.on { f.power * flash * match f.mood { Mood::Sad => 0.62, Mood::Weeping => 0.55, Mood::Tired => 0.5, Mood::Hurt => 0.35 + 0.9 * m.h(f.tick(13.0), 1), Mood::Glad => 1.15, _ => 1.0 } } else { 0.0 };
    let (lx, ly) = (25.5 + f.gaze[0] * 9.0, 25.5 - f.gaze[1] * 8.0 + (-f.smile).max(0.0) * 5.0);
    for y in 0..FACE {
        for x in 0..FACE {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let u = (px - 26.0) / 26.0;
            let below = ((py - 26.0) / 26.0).clamp(-1.0, 1.0);
            // slats bend with what is felt: the upper ones like brows, the lower ones like a mouth
            let brow = f.slant * (0.42 - u.abs()) * 11.0 * (0.75 - below * 0.35);
            let mouth = f.smile * (u * u - 0.35) * 11.0 * (0.45 + 0.65 * below.max(-0.4));
            let i0 = ((py - brow + mouth) / step).floor();
            let i = i0 as i64;
            let tilt = if f.mood == Mood::Hurt { (m.h(i, 5) - 0.5) * 9.0 * u } else if old > 2.6 && m.h(i, 9) < 0.3 { u * 6.0 } else { 0.0 };
            let yy = py - brow + mouth + tilt;
            let i = (yy / step).floor();
            let v = (yy - i * step) / step; // 0 its upper edge .. 1 its lower
            // how far this one is open
            let far = ((i + 0.5) - (ly / step)).abs();
            let mut open = match f.mood {
                Mood::Angry => if far < 1.0 { 1.0 } else { 0.05 },
                Mood::Afraid => 0.55 + 0.45 * m.h(i as i64, f.tick(15.0)),
                Mood::Sad | Mood::Weeping => (0.55 - 0.16 * far).max(0.06),
                Mood::Glad => (0.95 - 0.16 * far).max(0.25),
                Mood::Dazed => 0.5 + 0.5 * (f.clock * 6.0 + i).sin(),
                Mood::Hurt => m.h(i as i64, 3) * 0.8,
                _ => (0.80 - 0.19 * far).max(0.05),
            } * f.lid.min(1.15);
            if f.talks() { open = open.max(0.72 * f.lid.min(1.0)) }
            let lost = old > 1.7 && m.h(i as i64, 21) < 0.10 * (old - 1.0);
            let gap = if !m.on && !lost { 0.0 } else if lost { 1.0 } else { 0.72 * open.clamp(0.0, 1.0) };
            let col = if v > 1.0 - gap {
                let d = ((px - lx).powi(2) + (py - ly).powi(2)).sqrt() / 26.0;
                let k = (lamp * (1.25 - 0.75 * d)).clamp(0.0, 1.4);
                Rgb::hex(0x1E1610).lerp(glow, k.min(1.0)).lerp(Rgb::hex(0xFFFDF2), ((k - 0.62) * 1.5).clamp(0.0, 0.9))
            } else {
                // the slat itself, with light on its upper edge and some of the lamp on its lip
                let e = (1.0 - gap - v) * step;
                let near = if e < 1.4 && gap > 0.05 { 0.45 * lamp.min(1.0) } else { 0.0 };
                Rgb::hex(0x4A3A30).scale(if v * step < 1.0 { 1.55 } else { 1.05 - 0.45 * v }).lerp(glow, near)
            };
            c.set(x, y, col);
        }
    }
    // the rod that moves them all
    for y in 3..49 { c.over(26, y, Rgb::hex(0x9A7A40), 0.55); c.over(25, y, Rgb::hex(0x1A120C), 0.45) }
    if m.on && f.tears > 0.2 {
        for i in 0..3 { let y = 30 + ((f.clock * 0.6 + 0.33 * i as f32).fract() * 20.0) as i32; c.rect(15 + i * 10, y, 2, 3, glow) }
    }
    aged(&mut c, m, s, Old::Round(&[[26.0, 26.0, 25.0]]));
    c
}

// ---------------------------------------------------------------- numen: figures

/// The fourteen strokes of a figure that can be any letter: from where to where, in a box one wide and one high.
const STROKES: [[f32; 4]; 14] = [
    [0.12, 0.0, 0.88, 0.0], [1.0, 0.06, 1.0, 0.44], [1.0, 0.56, 1.0, 0.94], [0.12, 1.0, 0.88, 1.0], [0.0, 0.56, 0.0, 0.94], [0.0, 0.06, 0.0, 0.44], [0.10, 0.5, 0.42, 0.5], [0.58, 0.5, 0.90, 0.5],
    [0.16, 0.12, 0.40, 0.40], [0.5, 0.08, 0.5, 0.42], [0.84, 0.12, 0.60, 0.40], [0.40, 0.60, 0.16, 0.88], [0.5, 0.58, 0.5, 0.92], [0.60, 0.60, 0.84, 0.88],
];

pub fn numen(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x0D1412));
    let glow = m.tints().glow;
    // a grid in front of it, that one sees when there is nothing else
    for y in 0..FACE {
        for x in 0..FACE {
            let q = Rgb::hex(0x101A17).lerp(Rgb::hex(0x080C0B), (y as f32 / 52.0) * 0.8);
            c.set(x, y, if y % 4 == 1 { q.scale(1.45) } else { q });
            if (x + y / 2) % 26 < 3 { c.over(x, y, Rgb::hex(0x8FB0A4), 0.07) }
        }
    }
    let mut l = Lit::new(0, 0, FACE, FACE);
    let lit = |i: usize, eye: usize| -> bool {
        // (0 top, 1 and 2 right, 3 bottom, 4 and 5 left, 6 and 7 across, 8 9 10 up from the middle, 11 12 13 down from it)
        let left = eye == 0;
        let on: &[usize] = match f.mood {
            _ if f.lids[eye] < 0.30 => &[6, 7],
            Mood::Glad => &[11, 13, 0],
            Mood::Sad => if left { &[10, 11, 3] } else { &[8, 13, 3] },
            Mood::Weeping => if left { &[10, 11, 3, 12] } else { &[8, 13, 3, 12] },
            Mood::Angry => if left { &[8, 13, 3] } else { &[10, 11, 3] },
            Mood::Hurt => if left { &[8, 11] } else { &[10, 13] },
            Mood::Afraid => if f.tick(10.0) % 5 == 0 { &[0, 3, 6, 7] } else { &[0, 1, 2, 3, 4, 5] },
            Mood::Tired => &[2, 3, 4, 6, 7],
            Mood::Dazed => return ((i as i64 + f.tick(12.0)) % 6) < 2,
            Mood::Calm => &[0, 1, 2, 3, 4, 5],
        };
        // where it is looking is one stroke more, inside
        let look = f.mood == Mood::Calm && (i == 9 && f.gaze[1] > 0.35 || i == 12 && f.gaze[1] < -0.35 || i == 6 && f.gaze[0] < -0.35 || i == 7 && f.gaze[0] > 0.35);
        on.contains(&i) || look
    };
    for eye in 0..2usize {
        let (x0, y0, w, h) = (if eye == 0 { 9.0f32 } else { 31.0 } + f.gaze[0] * 1.5 + shake(m, &f, eye as i64) as f32, 13.0 - f.brow * 1.5, 11.5f32, 14.0f32);
        for (i, q) in STROKES.iter().enumerate() {
            let on = m.on && lit(i, eye);
            let dead = m.age() > 1.8 && m.h(i as i64, 60 + eye as i64) < 0.10 * (m.age() - 1.2);
            let v = if on && !dead { 1.0 } else if m.on { 0.13 } else { 0.05 };
            let n = 14;
            for j in 0..=n {
                let t = j as f32 / n as f32;
                let (x, y) = (x0 + (q[0] + (q[2] - q[0]) * t) * w, y0 + (q[1] + (q[3] - q[1]) * t) * h);
                l.rect(x.round() as i32, y.round() as i32, 2, 2, v);
            }
        }
        if m.on && f.mood == Mood::Calm && f.lids[eye] >= 0.30 { l.rect((x0 + w * 0.5 + f.gaze[0] * 2.0) as i32, (y0 + h * 0.5 - f.gaze[1] * 3.0) as i32, 3, 3, 0.95) }
    }
    // and along the bottom what it is adding up. It adds faster when it is afraid
    if m.on {
        let rate = match f.mood { Mood::Afraid => 16.0, Mood::Hurt => 22.0, Mood::Angry => 7.0, _ => 1.2 };
        let word = if f.low { Some("OVERDRAWN") } else { match f.mood { Mood::Sad => Some("NO FUNDS"), Mood::Weeping => Some("BANKRUPT"), Mood::Angry => Some("REFUSED"), Mood::Glad if !f.talks() => Some("IN CREDIT"), _ => None } };
        for j in 0..11i64 {
            let u = (j as f32 - 5.0) / 5.0;
            let y = 38 - (f.curve(u) * 5.0).round() as i32;
            let ch = match word { Some(w) => { let o = (11 - w.len() as i64) / 2; w.as_bytes().get((j - o).max(99 * (j < o) as i64) as usize).map_or(' ', |b| *b as char) } None => if j == 3 || j == 7 { ',' } else { char::from(b'0' + (m.h(j, f.tick(rate) + (f.open * 11.0) as i64 * 5) * 9.99) as u8) } };
            let v = if f.talks() { 0.5 + 0.9 * f.open * m.h(j, (f.open * 17.0) as i64) } else { 0.78 };
            let mut b = [0u8; 4];
            l.word(ch.encode_utf8(&mut b), 5 + j as i32 * 4, y, 1, v);
        }
        if f.tears > 0.2 { for i in 0..2 { let y = 26 + ((f.clock * 0.7 + 0.5 * i as f32).fract() * 9.0) as i32; l.rect(14 + i * 22, y, 2, 2, 0.8) } }
    }
    l.show(&mut c, if m.on { f.power } else { 1.0 }, glow, Rgb::hex(0xE8FFF8), 0.40);
    // the shade lies over the upper edge of it
    for y in 0..12 { for x in 0..FACE { c.over(x, y, Rgb::hex(0x0E3A24), 0.40 * (1.0 - y as f32 / 12.0)) } }
    aged(&mut c, m, s, Old::Glass([0, 8, 52, 36]));
    c
}

// ---------------------------------------------------------------- quire: ink, and what is left of it

/// A face as a pen would draw it: two eyes, two brows, a nose, a mouth.
fn drawn(c: &mut Canvas, f: &Feel, ink: Rgb, k: f32, (ox, oy): (i32, i32)) {
    let mut put = |x: f32, y: f32, a: f32| c.over(x.round() as i32 + ox, y.round() as i32 + oy, ink, a * k);
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let cx = 25.5 + out * 9.2;
        let lid = f.lids[i as usize].min(1.25);
        let cy = 21.0;
        let ry = 4.6 * lid;
        for a in -6i32..=6 {
            let u = a as f32 / 6.0;
            let arc = (1.0 - u * u).max(0.0).sqrt();
            let x = cx + a as f32;
            let lean = f.slant * -(a as f32) * out * 0.34;
            if lid > 0.2 {
                // the upper lid is a heavy line, the lower a light one; a smile pushes the lower one up
                let up = cy - ry * arc + lean.max(-3.0) * 0.6;
                let low = cy + 3.6 * arc * (1.0 - 0.9 * f.smile.max(0.0)) - 1.2 * f.smile.max(0.0);
                put(x, up, 0.95);
                put(x, up + 1.0, 0.70);
                if a.abs() < 6 { put(x, low, 0.45) }
                let (gx, gy) = (f.gaze[0] * 2.6, -f.gaze[1] * 1.8);
                for y in (up as i32 + 1)..=(low as i32) {
                    let d = visage::oval(x - cx - gx, y as f32 - cy - gy, if f.mood == Mood::Afraid { 1.5 } else { 2.5 }, if f.mood == Mood::Afraid { 1.8 } else { 3.1 }, 2.0);
                    if d < 1.0 && !((x - cx - gx + 0.8).abs() < 0.9 && (y as f32 - cy - gy + 1.2).abs() < 0.9) { put(x, y as f32, 0.95) }
                }
            } else {
                put(x, cy + if f.smile > 0.3 { -2.0 * arc } else { 1.6 * arc }, 0.9);
            }
        }
        // a brow is one stroke, thicker in the middle
        for a in -6i32..=6 {
            let u = a as f32 / 6.0;
            let y = 12.4 - f.brow * 2.6 - (1.0 - u * u) * 1.4 + f.slant.max(0.0) * -(a as f32) * out * 0.42 + f.slant.min(0.0) * -(a as f32) * out * 0.46;
            put(cx + a as f32, y, 0.9);
            if u.abs() < 0.7 { put(cx + a as f32, y + 1.0, 0.55) }
        }
    }
    for j in 0..6 { put(26.5 + if j > 3 { 1.0 } else { 0.0 }, 25.0 + j as f32, 0.40) }
    for a in 0..4 { put(24.5 + a as f32, 31.5, 0.42) }
    let wide = (6.0 + 3.5 * f.wide + 1.5 * f.smile.abs()) as i32;
    for a in -wide..=wide {
        let u = a as f32 / wide as f32;
        let y = 39.0 - f.curve(u) * 5.2;
        let gape = f.open * 6.5 * (1.0 - u * u);
        put(25.5 + a as f32, y - gape * 0.35, 0.95);
        if gape > 1.0 { put(25.5 + a as f32, y + gape * 0.65, 0.8); if f.teeth < 0.4 { for q in 1..gape as i32 { put(25.5 + a as f32, y - gape * 0.35 + q as f32, 0.55) } } }
        if f.teeth > 0.4 { put(25.5 + a as f32, y + 2.6, 0.9); if a % 3 == 0 { for q in 0..3 { put(25.5 + a as f32, y + q as f32, 0.8) } } }
        if a.abs() == wide && f.smile > 0.2 { put(25.5 + a as f32 + u.signum(), y - 1.0, 0.6) }
    }
    if f.tears > 0.2 {
        for i in 0..2 {
            let x = if i == 0 { 13.0 } else { 38.0 };
            for j in 0..(4.0 + 12.0 * f.tears) as i32 { put(x + if j % 5 < 2 { 0.0 } else { 1.0 }, 27.0 + j as f32, 0.55) }
        }
    }
}

pub fn quire(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::new(FACE, FACE);
    let paper = Rgb::hex(0xC9C8BC);
    for y in 0..FACE {
        for x in 0..FACE {
            // (it is made of very small balls, half of them black)
            let n = m.h(x as i64 / 2, y as i64 / 2) * 0.05 + if m.h(x as i64, y as i64) < 0.05 { -0.05 } else { 0.0 };
            c.set(x, y, paper.scale(0.96 + n));
        }
    }
    let ink = Rgb::hex(0x26272C);
    let calm = Feel::of(m, &FaceState::default());
    // nothing it has shown has ever gone away altogether
    let faint = 0.085 + 0.035 * m.age();
    for (i, g) in [
        Feel { smile: 0.9, lids: [1.0; 2], lid: 1.0, open: 0.5, brow: 0.3, ..calm },
        Feel { smile: -0.8, slant: -0.9, lids: [0.7; 2], lid: 0.7, tears: 0.8, ..calm },
        Feel { slant: 0.9, smile: -0.4, teeth: 0.0, lids: [1.0; 2], lid: 1.0, ..calm },
        Feel { lids: [0.0; 2], lid: 0.0, smile: 0.1, ..calm },
    ].iter().enumerate() {
        if (i as f32) < 2.0 + m.age() {
            drawn(&mut c, g, ink, faint * (1.0 - 0.14 * i as f32), ([-2, 2, 1, -1][i], [1, 2, -2, 0][i]));
        }
    }
    if m.on {
        let f = if f.mood == Mood::Dazed { Feel { gaze: [(f.clock * 5.0).cos(), (f.clock * 5.0).sin()], ..f } } else { f };
        drawn(&mut c, &f, ink, (0.35 + 0.65 * f.power).min(1.0), (shake(m, &f, 1), 0));
        if f.mood == Mood::Hurt || f.mood == Mood::Dazed {
            // it did not finish: strips of it are of the moment before
            for b in 0..7 {
                let y = b * 7 + (m.h(b as i64, f.tick(9.0)) * 4.0) as i32;
                let by = (m.h(b as i64, f.tick(9.0) + 7) * 13.0) as i32 - 6;
                for yy in y..y + 3 { let row: Vec<Rgb> = (0..FACE).map(|x| c.rgb(x, yy)).collect(); for x in 0..FACE { c.set(x, yy, row[(x + by).rem_euclid(FACE) as usize]) } }
            }
        }
    }
    // a line ruled under it, and which page this is
    for x in 6..44 { c.over(x, 46, ink, 0.35) }
    let page = if m.on && f.low { "LAST PAGE".to_string() } else { format!("{}", 100 + m.seed % 800) };
    for dy in 0..5 { for dx in 0..long(&page) { if super::shell::written(&page, dx, dy) { c.over(24 - long(&page) / 2 + dx, 47 + dy, ink, 0.45) } } }
    aged(&mut c, m, s, Old::Paint);
    c
}

// ---------------------------------------------------------------- franks: two postmarks, and a slot

pub fn franks(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let t = m.tints();
    let buff = t.shell.shift(0.045, 0.85, 0.0);
    let mut c = blank(m, buff);
    let ink = buff.lerp(Rgb::hex(0x262A3E), if m.on { 0.35 + 0.60 * f.power } else { 0.50 });
    let (red, blue) = (Rgb::hex(0xB83A30), Rgb::hex(0x2F5096));
    for y in 0..FACE {
        for x in 0..FACE {
            if m.h(x as i64 / 3, y as i64) < 0.10 { c.over(x, y, buff.scale(0.80), 0.25) }
            // red and blue all round it, but for the top, where the roof has it
            let e = x.min(FACE - 1 - x).min(43 - y);
            if e < 3 && y > 7 { c.set(x, y, match (x + y).rem_euclid(12) { 0..=3 => red, 6..=9 => blue, _ => Rgb::hex(0xEDE6D2) }) }
            // the four corners of an envelope, that meet in the middle
            let v = 9.0 + (26.0 - (x as f32 + 0.5 - 26.0).abs()) * 0.62;
            if y as f32 > v && y as f32 <= v + 1.0 && (4..48).contains(&x) { c.over(x, y, buff.scale(0.55), 0.55) }
        }
    }
    // each eye is a postmark: two rings, a date, and lines that wave off to the side
    for i in 0..2 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (cx, cy) = (26.0 + out * 11.5, 18.0f32);
        let lid = if m.on { f.lids[i as usize] } else { 0.0 };
        for y in 9..28 {
            for x in 3..49 {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = px.hypot(py);
                let worn = m.h(x as i64, y as i64 + 90 * i as i64) < 0.05;
                if (7.3..8.4).contains(&d) && !worn { c.over(x, y, ink, 0.90) }
                // (the name of the office goes round inside it)
                if (6.0..7.0).contains(&d) && ((py.atan2(px) * 8.0) as i32).rem_euclid(3) == 0 { c.over(x, y, ink, 0.42) }
                if d >= 6.0 { continue }
                let up = -3.2 + (1.0 - lid.min(1.4)) * 7.5 + f.slant.max(0.0) * -px * out * 0.55 + f.slant.min(0.0) * px * out * -0.45;
                let low = 4.6 - f.smile.max(0.0) * 4.6 * (1.0 - (px / 6.0).powi(2));
                if py < up || py > low {
                    // struck out, line by line: that is how it shuts them
                    if y % 2 == 0 && !worn { c.over(x, y, ink, 0.75) }
                    continue;
                }
                let (gx, gy) = (f.gaze[0] * 2.6, -f.gaze[1] * 2.2);
                let r = match f.mood { Mood::Afraid => 1.5, Mood::Glad => 2.9, _ => 2.6 };
                if (px - gx).hypot(py - gy) < r { c.over(x, y, ink, 0.97) }
            }
        }
        for j in 0..3 {
            for a in 0..9 {
                let x = cx + out * (8.0 + a as f32);
                let y = cy - 3.0 + 3.0 * j as f32 + (a as f32 * 0.9).sin() * 1.0 - f.brow * 2.0 + f.slant * -(a as f32) * 0.35;
                if (3.0..49.0).contains(&x) && m.h(a as i64, j as i64 + 40) > 0.12 { c.over(x as i32, y.round() as i32, ink, 0.62) }
            }
        }
    }
    // the horn they used to blow, so that people would come out. It is all the nose he has
    for (y, row) in ["..kkk....", ".k...k..k", "k.....kkk", "k.....kkk", ".k...k..k", "..kkk...."].iter().enumerate() {
        for (x, b) in row.bytes().enumerate() {
            if b == b'k' && m.h(x as i64, y as i64 + 300) > 0.06 { c.over(22 + x as i32, 24 + y as i32, ink.lerp(red, 0.5 * f.blush), 0.92) }
        }
    }
    // the slot. What is put in there it takes away with it
    let gape = if m.on { 1.4 + f.open * 5.0 } else { 1.0 };
    for x in 10..42 {
        let u = (x as f32 + 0.5 - 26.0) / 16.0;
        let y = 37.0 - if m.on { f.curve(u) * 3.8 } else { 0.0 };
        for q in -3..=7 {
            let v = q as f32;
            let yy = (y + v).round() as i32;
            if v < -1.0 { c.set(x, yy, t.trim.scale(if q == -3 { 1.12 } else { 0.82 })) } else if v <= gape * (1.0 - u.powi(6)) { c.set(x, yy, Rgb::hex(0x15100E)) } else if v <= gape + 1.0 { c.set(x, yy, t.trim.scale(0.60)) }
        }
        if m.on && f.teeth > 0.4 && x % 4 < 2 { for q in 0..3 { c.set(x, (y + q as f32) as i32, t.trim.scale(0.7)) } }
    }
    if m.on && f.mood == Mood::Sad || f.mood == Mood::Weeping {
        // the end of something it did not send
        for x in 20..33 { for y in 34..38 { c.set(x, y, if y == 34 { Rgb::hex(0xB8B09C) } else { Rgb::hex(0xF0EADA) }) } }
    }
    if f.tears > 0.2 && m.on { for i in 0..2 { visage::run_down(&mut c, m, 14 + i * 23, 25, (3.0 + 8.0 * f.tears) as i32, ink, 95 + i as i64) } }
    if m.on && f.low { say_red(&mut c, "POSTAGE DUE", 12, red) }
    // where it has been knocked somebody has struck a date on it
    for i in 0..2 {
        if s.bruise[i] > 0.05 {
            let cx = if i == 0 { 10.0 } else { 42.0 };
            for y in 24..40 { for x in 3..49 { let d = (x as f32 + 0.5 - cx).hypot(y as f32 - 31.0); if ((5.2..6.2).contains(&d) || d < 5.0 && y % 3 == 0) && m.h(x as i64, y as i64) > 0.2 { c.over(x, y, blue, 0.8 * s.bruise[i]) } } }
        }
    }
    aged(&mut c, m, &FaceState { bruise: [0.0; 2], ..*s }, Old::Paint);
    c
}
fn say_red(c: &mut Canvas, s: &str, y: i32, col: Rgb) {
    visage::say(c, s, 26, y, col);
}

// ---------------------------------------------------------------- gurney: five lamps

pub fn gurney(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x2A3234));
    let glow = m.tints().glow;
    // two that are its eyes and three that are its mouth, and all of it is how bright each of them is
    let low = -f.smile;
    let mut k = match f.mood {
        Mood::Glad => [1.15, 1.15, 1.30, 1.30, 1.15],
        Mood::Sad => [0.55, 0.55, 0.0, 0.0, 0.30],
        Mood::Weeping => [0.62, 0.62, 0.0, 0.0, 0.0],
        Mood::Afraid => [1.45, 1.45, 0.0, 0.0, 0.0],
        Mood::Angry => [1.45, 1.45, 0.0, 0.0, 1.10],
        Mood::Tired => [0.34, 0.34, 0.10, 0.10, 0.10],
        Mood::Dazed => { let t = f.tick(6.0).rem_euclid(5); [0, 1, 3, 4, 2].map(|i: i64| if i == t { 1.1 } else { 0.18 }) }
        Mood::Hurt => [1, 2, 3, 4, 5].map(|i: i64| if m.h(i, f.tick(14.0)) < 0.45 { 0.10 } else { 1.25 }),
        Mood::Calm => [1.08, 1.08, 0.34 - 0.3 * low, 0.34 - 0.3 * low, 0.46],
    };
    for i in 0..2 { k[i] *= f.lids[i].min(1.2); }
    if f.talks() { for (i, v) in k[2..].iter_mut().enumerate() { *v = 0.25 + 1.1 * f.open * (0.5 + 0.8 * m.h(i as i64, (f.open * 15.0) as i64)) } }
    // (which way it leans: one side of it is a little brighter than the other)
    for i in [0usize, 2] { k[i] *= 1.0 - 0.35 * f.gaze[0]; k[i + 1] *= 1.0 + 0.35 * f.gaze[0]; }
    for (i, (cx, cy)) in [(13.0f32, 12.0f32), (39.0, 12.0), (9.0, 38.0), (43.0, 38.0), (26.0, 40.0)].into_iter().enumerate() {
        // (one of the upper two is always the last to go)
        let gone = m.age() > 1.7 && (i != (m.seed % 2) as usize || m.age() > 4.3) && m.h(i as i64, 33) < 0.13 * (m.age() - 1.0);
        let v = if m.on && !gone { k[i] * f.power } else { 0.0 };
        let eye = i < 2;
        for y in 0..FACE {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = px.hypot(py) / 7.6;
                if d > 1.0 { continue }
                // a mirror cut in facets, a bulb in front of it
                let a = py.atan2(px);
                let facet = 0.80 + 0.20 * ((a * 3.0).sin() * (d * 9.0).sin()).signum();
                let mut q = Rgb::hex(0x3E4A50).scale(facet * (1.0 - 0.35 * d));
                if gone { q = if d < 0.35 { Rgb::hex(0x141618) } else { q.scale(0.6) } }
                let at = (px - if eye { f.gaze[0] * 2.6 } else { 0.0 }).hypot(py + if eye { f.gaze[1] * 2.6 } else { 0.0 }) / 7.6;
                let heat = v * (1.34 - 0.62 * at) * (0.86 + 0.14 * facet);
                let tint = if f.mood == Mood::Angry { glow.lerp(Rgb::hex(0xFF6A48), 0.62) } else if f.mood == Mood::Sad || f.mood == Mood::Weeping || f.low { glow.lerp(Rgb::hex(0xE89A48), 0.62) } else { glow.lerp(Rgb::hex(0xFFE6A0), 0.40) };
                q = q.lerp(tint, heat.clamp(0.0, 1.0)).lerp(Rgb::WHITE, ((heat - 0.80) * 1.4).clamp(0.0, 0.9));
                if eye && m.on {
                    // a shutter over each of the upper two, aslant
                    let out = if i == 0 { -1.0f32 } else { 1.0 };
                    let up = -7.6 + (1.0 - f.lids[i].min(1.0)) * 11.0 + f.slant.max(0.0) * (-px * out + 6.0) * 1.05 + (-f.slant).max(0.0) * (px * out + 5.0) * 0.85;
                    if py < up { q = Rgb::hex(0x3A464A).lerp(tint, 0.10 * v) }
                }
                c.set(x, y, q);
            }
        }
        if m.on && f.tears > 0.2 && eye {
            let t = (f.clock * 0.6 + 0.4 * i as f32).fract();
            for j in 0..4 { c.over(cx as i32, 13 + (t * 5.0) as i32 + j, Rgb::hex(0x9FD4E8), 0.8) }
        }
    }
    aged(&mut c, m, s, Old::Round(&[[13.0, 12.0, 7.6], [39.0, 12.0, 7.6], [9.0, 38.0, 7.6], [43.0, 38.0, 7.6], [26.0, 40.0, 7.6]]));
    c
}

// ---------------------------------------------------------------- colby: what it is worth

/// The seven strokes of a figure: top, upper right, lower right, bottom, lower left, upper left, middle.
fn seven(c: char) -> u8 {
    match c {
        '0' | 'O' => 0b0111111, '1' => 0b0000110, '2' => 0b1011011, '3' => 0b1001111, '4' => 0b1100110, '5' | 'S' => 0b1101101, '6' => 0b1111101, '7' => 0b0000111, '8' => 0b1111111, '9' => 0b1101111, '-' => 0b1000000, '_' => 0b0001000,
        'E' => 0b1111001, 'R' => 0b1010000, 'N' => 0b1010100, 'H' => 0b1110110, 'I' => 0b0110000, 'L' => 0b0111000, 'P' => 0b1110011, 'F' => 0b1110001, 'U' => 0b0111110, 'A' => 0b1110111, 'D' => 0b1011110, 'T' => 0b1111000, _ => 0,
    }
}

pub fn colby(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x140E0E));
    let (x0, y0, w, h) = (2, 16, 48, 19);
    // it goes green when it is asked for, and red when it is hit
    let hue = match f.mood { Mood::Glad => 0x62F07A, Mood::Angry | Mood::Hurt => 0xFF3A2A, Mood::Afraid => 0xFF7A2A, _ => 0xFFA22E };
    let glow = m.tints().glow.lerp(Rgb::hex(hue), 0.92);
    let mut l = Lit::new(x0, y0, w, h);
    let n = f.tick(4.0) + (f.open * 13.0) as i64 * 3;
    let price = |v: f32| { let q = (v * 100.0).round() as i32; format!("{}{:02}", q / 100, q % 100) };
    let (fig, line) = if !m.on { ("   ".to_string(), "") } else if f.low { ("000".into(), "LIGHTS LOW") } else {
        match f.mood {
            Mood::Calm => if f.talks() { (price(0.8 + 0.01 * (n * 37).rem_euclid(140) as f32), "THANK YOU") } else { (price(1.20), "CHOOSE ONE") },
            Mood::Glad => (price(1.5 + f.smile + if f.talks() { 0.01 * (n * 53).rem_euclid(90) as f32 } else { 0.0 }), if f.smile > 0.7 { "ENJOY ENJOY" } else { "THANK YOU" }),
            Mood::Sad => (price((0.55 + f.smile * 0.5).max(0.05)), "REDUCED"),
            Mood::Weeping => (price(0.01), "TAKE ONE"),
            Mood::Afraid => (if f.tick(8.0) % 2 == 0 { "888".into() } else { price(9.99) }, "DO NOT TILT"),
            Mood::Angry => ("-NO".into(), "SOLD OUT"),
            Mood::Hurt => ("ERR".into(), "COIN STUCK"),
            Mood::Dazed => (price((f.tick(12.0) * 37).rem_euclid(990) as f32 / 100.0), "TRY AGAIN"),
            Mood::Tired => (price(0.90), "EXACT CHANGE"),
        }
    };
    // figures as high as they will go, and they shut like eyes: from above and below at once
    let open = f.lid.min(1.05);
    let (dw, dh) = (9i32, 11i32);
    let lean = |x: i32| -> i32 { let u = (x as f32 - 24.0) / 24.0; -((f.curve(u) * 2.6 - f.slant * (u.abs() - 0.5) * 2.4) as i32) };
    let put = |l: &mut Lit, x: i32, y: i32, v: f32| { let yy = 5.5 + (y as f32 - 5.5) * open.max(0.10); l.dot(x, yy.round() as i32 + 1 + lean(x), v) };
    for (i, ch) in fig.chars().enumerate() {
        let x = 7 + i as i32 * 12 + if i > 0 { 2 } else { 0 } + (f.gaze[0] * 2.0).round() as i32;
        let on = seven(ch);
        for q in 0..7u32 {
            let lit = on >> q & 1 == 1 && !(m.age() > 1.8 && m.h(i as i64 * 7 + q as i64, 51) < 0.10 * (m.age() - 1.2));
            let v = if lit { 1.0 } else if m.on { 0.10 } else { 0.05 };
            let mid = dh / 2;
            let (a, b, across) = match q { 0 => (1, 0, true), 1 => (dw - 2, 1, false), 2 => (dw - 2, mid + 1, false), 3 => (1, dh - 2, true), 4 => (0, mid + 1, false), 5 => (0, 1, false), _ => (1, mid - 1, true) };
            if across { for j in 0..dw - 2 { for t in 0..2 { put(&mut l, x + a + j, b + t, v) } } } else { for j in 0..mid - 1 { for t in 0..2 { put(&mut l, x + a + t, b + j, v) } } }
        }
    }
    if m.on && fig.as_bytes()[1].is_ascii_digit() { for t in 0..4 { put(&mut l, 17 + t % 2 + (f.gaze[0] * 2.0).round() as i32, dh - 2 + t / 2, 1.0) } }
    // underneath a line that goes past, whether anybody is there or not
    let long_ = super::shell::long(line);
    let at = if long_ <= 46 { 24 - long_ / 2 } else { 2 };
    l.word(line, at, 13 + (f.smile < -0.3) as i32, 1, 0.80);
    if f.tears > 0.2 { for i in 0..3i64 { let y = 6 + ((f.clock * 0.8 + 0.35 * i as f32).fract() * 12.0) as i32; l.rect(44, y, 2, 2, 0.9 - 0.2 * i as f32) } }
    l.show(&mut c, if m.on { f.power } else { 1.0 }, glow, Rgb::hex(0xFFF4D8), 0.36);
    // (it is made of points, and close to one can count them)
    for y in 0..h { for x in 0..w { if (x + y) % 2 == 1 && l.get(x, y) < 0.3 { c.over(x0 + x, y0 + y, Rgb::hex(0x2A1614), 0.30) } } }
    visage::scan(&mut c, m, s, x0, y0, w, h, false);
    aged(&mut c, m, s, Old::Glass([x0, y0, w, h]));
    c
}

// ---------------------------------------------------------------- sower: how the seed lies

pub fn sower(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x1C1A12));
    // it stands high in the glass when all is well, and there is a little less of it with every bad day
    let full = (-0.08 + 0.78 * f.smile + 0.20 * (f.lid - 1.0) - 0.30 * f.tired).clamp(-0.80, 0.74);
    for i in 0..2i64 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (cx, cy, r) = (if i == 0 { 13.0 } else { 39.0 }, 16.0f32, 12.0f32);
        let lid = if m.on { f.lids[i as usize].min(1.1) } else { 0.0 };
        let toss = if !m.on { 0.0 } else if f.talks() { f.open * 5.0 } else { match f.mood { Mood::Afraid => 4.0, Mood::Hurt => 7.0, Mood::Dazed => 4.0, _ => 0.0 } };
        let level = |px: f32| {
            // the heap leans: in at the top when it is angry, away when it grieves; it lies like a smile when it is one
            let h = full * r - f.slant * -px * out * 0.85 + f.smile.max(0.0) * -(1.0 - (px / r).powi(2)) * 5.0 + f.smile.min(0.0) * -(1.0 - (px / r).powi(2)) * 2.4;
            h + f.gaze[0] * px * 0.16 + toss * (m.h((px * 0.7) as i64 + 40, f.tick(12.0) + (f.open * 9.0) as i64) - 0.4)
        };
        for y in 3..30 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = px.hypot(py) / r;
                if d > 1.0 { continue }
                let grain = m.h(x as i64 / 2 + (y as i64 / 2 % 2), y as i64 / 2);
                let mut q = if -py > level(px) {
                    // dark, with a lamp a long way back in it
                    let g = (px - f.gaze[0] * 4.0).hypot(py + f.gaze[1] * 3.0 + 3.0) / r;
                    Rgb::hex(0x17160F).lerp(m.tints().glow, if m.on { (0.62 - g * 0.72).max(0.0) * f.power * lid } else { 0.0 })
                } else {
                    // wheat, one grain and another
                    let edge = (-py - level(px)).abs() < 1.4;
                    [Rgb::hex(0xD9B25C), Rgb::hex(0xC49A46), Rgb::hex(0xE8CB82), Rgb::hex(0xA87C36)][(grain * 3.99) as usize].scale(if edge { 1.12 } else { 0.98 - 0.25 * (py / r).max(0.0) })
                };
                // a wooden shutter comes down over it, as on a hen-house: all the way, when they have gone home
                let up = -r + (1.0 - lid) * 2.0 * r;
                if m.on && py < up || !m.on && py < r * 0.66 { q = Rgb::hex(0x7E8F62).scale(if (y % 4) == 0 { 0.62 } else { 0.86 }) }
                if (px + py * 0.7 + 7.0).abs() < 1.1 && d < 0.9 { q = q.lerp(Rgb::WHITE, 0.26) }
                if d > 0.93 { q = q.scale(0.6) }
                c.set(x, y, q);
            }
        }
        if toss > 1.0 {
            for j in 0..(toss * 2.0) as i64 {
                let (a, b) = (m.h(j, f.tick(12.0)), m.h(j, f.tick(12.0) + 50));
                c.rect((cx - 8.0 + 16.0 * a) as i32, (cy - 9.0 + 10.0 * b) as i32, 2, 1, Rgb::hex(0xE8CB82));
            }
        }
    }
    // seven holes, and how many are open, and how they lie
    let steel = Rgb::hex(0x5E6A4C);
    for y in 34..48 { for x in 2..50 { c.set(x, y, steel.scale(if y == 36 { 1.2 } else { 0.92 })) } }
    for j in 0..7i32 {
        let u = (j - 3) as f32 / 3.0;
        let y = 40.5 - if m.on { f.curve(u) * 3.6 } else { 0.0 };
        let wide = if !m.on { 0.6 } else if f.talks() { 0.8 + 2.6 * f.open * m.h(j as i64, (f.open * 15.0) as i64 + 3) } else if f.teeth > 0.4 { 0.7 } else { 1.4 + 0.8 * f.smile.max(0.0) };
        for dy in -3i32..=3 { for dx in -3i32..=3 { if (dx as f32).hypot(dy as f32) < wide + 0.6 { c.set(26 + (u * 18.0) as i32 + dx, (y + dy as f32).round() as i32, Rgb::hex(0x15140E)) } } }
        // what it weeps is what it was filled with
        if m.on && f.tears > 0.2 && j % 2 == 0 { let t = (f.clock * 0.9 + 0.2 * j as f32).fract(); c.rect(26 + (u * 18.0) as i32, y as i32 + (t * 7.0) as i32, 2, 2, Rgb::hex(0xE8CB82)) }
    }
    aged(&mut c, m, s, Old::Round(&[[13.0, 16.0, 12.0], [39.0, 16.0, 12.0]]));
    c
}

// ---------------------------------------------------------------- rime: two thermometers

pub fn rime(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let plate = Rgb::hex(0xDCE6EA);
    let mut c = blank(m, plate);
    let ink = Rgb::hex(0x33414A);
    let red = Rgb::hex(0xD23A2C);
    // how warm it is in there, on the one side and the other
    let warm = match f.mood { Mood::Glad => 0.90, Mood::Calm => 0.55, Mood::Tired => 0.34, Mood::Sad => 0.22, Mood::Weeping => 0.12, Mood::Afraid => 0.08, Mood::Angry => 1.06, Mood::Hurt => 0.98, Mood::Dazed => 0.5 } + 0.10 * f.blush;
    for i in 0..2i64 {
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let cx = 26 + (out * 11.0) as i32;
        let lid = if m.on { f.lids[i as usize].min(1.15) } else { 0.0 };
        let shiver = if m.on { shake(m, &f, i) as f32 * 0.08 + if f.mood == Mood::Hurt { 0.10 * (f.clock * 24.0 + i as f32).sin() } else if f.mood == Mood::Dazed { 0.35 * (f.clock * 4.0 + 2.0 * i as f32).sin() } else { 0.0 } } else { 0.0 };
        let old = m.age() > 2.6 && i == (m.seed % 2) as i64;
        let level = if !m.on { 0.04 } else { ((warm + shiver + 0.07 * f.gaze[1] - 0.05 * f.gaze[0] * out) * (0.35 + 0.65 * f.power) * (0.12 + 0.88 * lid)).clamp(0.02, 1.06) };
        // a scale beside it, in steps, longer every fifth
        for j in 0..9 {
            let y = 24 - j * 2;
            let long = if j % 4 == 0 { 5 } else { 3 };
            for a in 0..long { c.over(cx + (out as i32) * (5 + a), y, ink, if j % 4 == 0 { 0.8 } else { 0.5 }) }
        }
        // the tube, and what stands in it
        for y in 6..34 {
            for x in cx - 5..=cx + 5 {
                let (px, py) = (x as f32 - cx as f32, y as f32 - 28.0);
                let bulb = px.hypot(py) < 5.2;
                let stem = px.abs() < 3.4 && (7..28).contains(&y);
                if !bulb && !stem { continue }
                let edge = if bulb && y > 25 { px.hypot(py) > 4.1 } else { px.abs() > 2.4 };
                let top = 25.0 - level * 17.5;
                let full = y as f32 > top;
                // (when it goes by, the spirit has parted, and there is a gap in it)
                let parted = old && (y as f32 - top - 5.0).abs() < 1.6;
                let col = if edge { Rgb::hex(0x7F96A2) } else if full && !parted { if px < -0.6 { red.shift(0.13, 1.0, 0.0) } else { red } } else { Rgb::hex(0xF8FCFD) };
                c.set(x, y, if m.on { col } else { col.lerp(Rgb::hex(0x7E8E96), 0.45) });
            }
        }
        // and a pointer on it, that somebody set to where it ought to be. It has worked loose, and leans
        for a in -5..=5 {
            let y = 9.5 - f.brow * 2.4 + f.slant * -(a as f32) * out * 0.72 + f.slant.max(0.0) * 1.6;
            for q in 0..2 { c.over(cx + a, y.round() as i32 + q, ink, 0.92) }
        }
    }
    // a pen on a strip of paper: it draws whatever the day has been, and that is its mouth
    for y in 37..47 {
        for x in 13..40 {
            c.set(x, y, if x == 13 || x == 39 || y == 37 || y == 46 { Rgb::hex(0x8FA2AC) } else if (x - 13) % 5 == 0 || (y - 37) % 3 == 0 { Rgb::hex(0xDCD6C8) } else { Rgb::hex(0xF6F2E6) });
        }
    }
    let mut was: Option<f32> = None;
    for x in 14..39 {
        let u = (x as f32 - 26.0) / 12.0;
        let mut y = 41.6 - if m.on { f.curve(u) * 5.0 } else { 0.0 };
        if m.on && f.talks() { y += (m.h(x as i64, (f.open * 17.0) as i64) - 0.5) * 11.0 * f.open }
        if m.on && f.teeth > 0.4 { y += if x / 2 % 2 == 0 { 2.4 } else { -2.4 } }
        let w = was.unwrap_or(y);
        for yy in w.min(y).round() as i32..=w.max(y).round() as i32 { for q in 0..2 { c.set(x, (yy + q).max(38).min(45), if m.on { ink } else { Rgb::hex(0x8A98A0) }) } }
        was = Some(y);
    }
    // frost comes in from the edges, further on a bad day, and right across when there is no more current
    let cold = (0.16 + 0.42 * (-f.smile).max(0.0) + 0.55 * (1.0 - f.power) + if m.on { 0.0 } else { 0.45 } + 0.05 * m.age() - 0.10 * f.smile.max(0.0)).clamp(0.06, 0.95);
    for y in 0..FACE {
        for x in 0..FACE {
            let e = x.min(FACE - 1 - x).min(y - 4).min(47 - y).max(0) as f32 / 22.0;
            let n = crate::noise::tile_value(m.seed ^ 0x1CE, x as f32 / 3.4, y as f32 / 3.4, 64) * 0.62 + m.h(x as i64 / 2, y as i64 / 2) * 0.30;
            if e < cold * n { c.over(x, y, Rgb::hex(0xF8FCFE), 0.80) }
        }
    }
    if m.on && f.tears > 0.2 {
        for i in 0..2 { for j in 0..(3.0 + 9.0 * f.tears) as i32 { c.over(15 + i * 22 + (j % 4 == 3) as i32, 33 + j, Rgb::hex(0x5FB4DC), 0.95) } }
    }
    aged(&mut c, m, s, Old::Paint);
    c
}

// ---------------------------------------------------------------- flatpack: figure 1

pub fn flatpack(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let t = m.tints();
    let mut c = Canvas::new(FACE, FACE);
    // birch, with the grain across it
    for y in 0..FACE {
        for x in 0..FACE {
            let g = ((y as f32 * 0.9 + crate::noise::tile_value(m.seed ^ 3, x as f32 / 16.0, y as f32 / 5.0, 64) * 9.0).sin()) * 0.022;
            c.set(x, y, t.shell.shift(0.022 + g + if m.h(x as i64 / 5, y as i64) < 0.05 { -0.03 } else { 0.0 }, 1.0, 0.0));
        }
    }
    let ink = t.shell.lerp(Rgb::hex(0x17171A), if m.on { 0.35 + 0.62 * f.power } else { 0.34 });
    let mut dot = |x: f32, y: f32, r: f32| {
        for dy in -(r.ceil() as i32)..=r.ceil() as i32 { for dx in -(r.ceil() as i32)..=r.ceil() as i32 { if (dx as f32).hypot(dy as f32) <= r { c.over((x + dx as f32).round() as i32, (y + dy as f32).round() as i32, ink, 0.96) } } }
    };
    // a round head, as in every set of instructions, drawn with one line. Switched off it is only dotted
    let (cx, cy, r) = (23.0f32, 27.0f32, 18.5f32);
    for i in 0..150 {
        if !m.on && i % 10 < 5 { continue }
        let a = i as f32 / 150.0 * std::f32::consts::TAU;
        dot(cx + a.sin() * r, cy - a.cos() * r, 0.8);
    }
    if m.on {
        for i in 0..2 {
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let lid = f.lids[i as usize];
            let (x, y) = (cx + out * 7.0 + f.gaze[0] * 3.0, cy - 4.0 - f.gaze[1] * 2.4);
            match f.mood {
                Mood::Hurt => for q in -3..=3 { dot(x + q as f32, y + q as f32, 0.7); dot(x + q as f32, y - q as f32, 0.7) },
                Mood::Dazed => for q in 0..16 { let a = q as f32 * 0.8 + f.clock * 5.0; dot(x + a.cos() * q as f32 * 0.28, y + a.sin() * q as f32 * 0.28, 0.5) },
                _ if lid < 0.25 => for q in -3..=3 { dot(x + q as f32, y + if f.smile > 0.3 { (q * q) as f32 * 0.22 - 1.0 } else { 0.0 }, 0.7) },
                Mood::Glad => for q in -3..=3 { dot(x + q as f32, y + (q * q) as f32 * 0.34 - 1.6, 0.9) },
                _ => { let r = if f.mood == Mood::Afraid { 1.4 } else { 2.2 }; for q in 0..(1.0 + 2.6 * lid) as i32 { dot(x, y - 1.3 + q as f32 * 0.9, r) } }
            }
            // brows only when there is something the matter: they are not in the drawings
            if f.slant.abs() > 0.3 {
                for q in -3..=3 { dot(x + q as f32, y - 6.5 - f.brow * 1.5 + f.slant * -(q as f32) * out * 0.62, 0.7) }
            }
            if f.tears > 0.2 { for j in 0..3 { let t = (f.clock * 0.7 + 0.33 * j as f32).fract(); dot(x, y + 5.0 + t * 9.0, 0.9) } }
        }
        let wide = 6 + (2.0 * f.smile.abs()) as i32;
        for q in -wide..=wide {
            let u = q as f32 / wide as f32;
            let y = cy + 8.0 - f.curve(u) * 6.5;
            dot(cx + q as f32, y, 0.8);
            if f.open > 0.12 && !(f.teeth > 0.4) { dot(cx + q as f32, y + f.open * 8.0 * (1.0 - u * u), 0.8) }
            if f.teeth > 0.4 { dot(cx + q as f32, y + 3.0, 0.7); if q % 3 == 0 { dot(cx + q as f32, y + 1.5, 0.7) } }
        }
        // what is beside the head in the drawing: a balloon, and in it what there is no other sign for
        let sign = if f.low { "ZZ" } else if f.talks() { "..." } else { match f.mood { Mood::Sad => "?", Mood::Weeping => "?!", Mood::Afraid => "!", Mood::Angry => "NO", Mood::Hurt => "!!", Mood::Dazed => "??", _ => "" } };
        if !sign.is_empty() {
            let (bx, by) = (42.0f32, 8.0f32);
            for i in 0..60 { let a = i as f32 / 60.0 * std::f32::consts::TAU; dot(bx + a.sin() * 8.4, by - a.cos() * 6.6, 0.6) }
            for q in 0..5 { dot(36.5 - q as f32 * 0.7, 13.5 + q as f32, 0.6) }
            let red = Rgb::hex(0xB8372C);
            if sign == "..." { for i in 0..3 { if (f.open * 9.0) as i32 % 3 >= i { c.rect(38 + i * 3, 8, 2, 2, ink) } } } else {
                for (n, ch) in sign.chars().enumerate() { for (j, row) in glyph(ch).iter().enumerate() { for i in 0..3 { if row >> (2 - i) & 1 == 1 { c.set(43 - long(sign) / 2 + n as i32 * 4 + i, 6 + j as i32, if f.mood == Mood::Sad { ink } else { red }) } } } }
            }
        } else {
            // or else only which figure it is
            visage::say(&mut c, "FIG 1", 42, 45, ink);
        }
    } else {
        visage::say(&mut c, "FIG 0", 42, 45, ink);
    }
    aged(&mut c, m, s, Old::Paint);
    c
}

// ---------------------------------------------------------------- meridian: one line

pub fn meridian(m: &Mask, s: &FaceState) -> Canvas {
    let f = Feel::of(m, s);
    let mut c = Canvas::new(FACE, FACE);
    // black, and as deep as it is high, with the light of some window lying down one side of it
    for y in 0..FACE {
        for x in 0..FACE {
            let (u, v) = ((x as f32 - 25.5) / 26.0, y as f32 / 52.0);
            let mut q = Rgb::hex(0x181B20).lerp(Rgb::hex(0x07080A), v * 0.8 + 0.2 * u.abs());
            let band = u + 0.56 + 0.14 * v;
            if (0.0..0.10).contains(&band) && v < 0.52 { q = q.lerp(Rgb::hex(0x8FA2B2), 0.40 * (1.0 - v * 1.7)) }
            if (0.15..0.18).contains(&band) && v < 0.42 { q = q.lerp(Rgb::hex(0x8FA2B2), 0.24) }
            c.set(x, y, q);
        }
    }
    if m.on {
        let mut l = Lit::new(0, 0, FACE, FACE);
        let tint = match f.mood { Mood::Angry => m.tints().glow.lerp(Rgb::hex(0xFF5A3C), 0.62), Mood::Hurt => m.tints().glow.lerp(Rgb::hex(0xFF4030), 0.72), Mood::Sad | Mood::Weeping => m.tints().glow.lerp(Rgb::hex(0x5A8AE0), 0.55), Mood::Glad => m.tints().glow.lerp(Rgb::hex(0xFFE0A8), 0.45), _ => m.tints().glow };
        let mid = 25.5 + f.gaze[0] * 5.0;
        let base = (25.0 - f.gaze[1] * 5.0 - f.brow * 2.0 + (-f.smile).max(0.0) * 4.0).round();
        let wide = (17.0 * f.lid.min(1.15) * match f.mood { Mood::Afraid => 0.52, Mood::Tired => 0.72, Mood::Sad => 0.80, _ => 1.0 }).max(1.0);
        let n = (wide * 2.0) as i32;
        let mut was: Option<f32> = None;
        for i in 0..=n {
            let u = i as f32 / n.max(1) as f32 * 2.0 - 1.0;
            let x = mid + u * wide;
            // afraid it is in two pieces, and neither keeps still
            if f.mood == Mood::Afraid && u.abs() < 0.22 { was = None; continue }
            let mut y = base - if f.smile.abs() < 0.2 { 0.0 } else { f.curve(u) * 13.0 } + f.slant.max(0.0) * (0.45 - u.abs()) * 12.0 - f.slant.min(0.0) * (u.abs() - 0.45) * 5.0;
            if f.mood == Mood::Afraid { y += shake(m, &f, i as i64 / 3) as f32 }
            if f.talks() { y += ((i as f32 * 1.1).sin() * 3.0 + (i as f32 * 2.7 + 1.0).sin() * 4.0) * f.open * (1.0 - u * u) }
            if f.mood == Mood::Hurt { y += (m.h(i as i64 / 3, f.tick(15.0)) - 0.5) * 15.0; if m.h(i as i64 / 3, f.tick(15.0) + 90) < 0.25 { was = None; continue } }
            if f.mood == Mood::Dazed { y += (u * 5.0 + f.clock * 6.0).sin() * 5.0 }
            let v = (1.0 - u.abs().powi(4) * 0.55) * match f.mood { Mood::Sad => 0.72, Mood::Weeping => 0.66, Mood::Tired => 0.5, _ => 1.0 };
            let (a, b) = match was { Some(w) => (w.min(y).round() as i32, w.max(y).round() as i32), None => (y.round() as i32, y.round() as i32) };
            for yy in a..=b { l.dot(x.round() as i32, yy, v); if f.mood == Mood::Glad || f.mood == Mood::Angry { l.dot(x.round() as i32, yy + 1, v * 0.85) } }
            was = Some(y);
        }
        if f.tears > 0.2 {
            // some of it comes away at the ends, and goes down the glass
            for i in 0..2 { let t = (f.clock * 0.45 + 0.5 * i as f32).fract(); let x = (mid + if i == 0 { -wide } else { wide }) as i32; for j in 0..5 { l.dot(x, (base + 3.0 + t * 20.0) as i32 - j, 0.9 - 0.17 * j as f32) } }
        }
        if m.age() > 1.8 { l.each(|x, _, v| if m.h(x as i64, 71) < 0.10 * (m.age() - 1.2) { v * 0.15 } else { v }) }
        l.show(&mut c, f.power, tint, Rgb::WHITE, 0.42);
    }
    aged(&mut c, m, s, Old::Glass([2, 0, 48, 52]));
    c
}

/// So many points of a line that shakes: for whatever trembles when it is afraid.
pub fn shake(m: &Mask, f: &Feel, k: i64) -> i32 {
    if f.mood == Mood::Afraid || f.sweat > 0.5 { (hash01(m.seed, &[k, f.tick(14.0)]) * 2.99) as i32 - 1 } else { 0 }
}
