//! What the instruments of the band are made of. There are six kinds of strand: something struck that rings ([`Rings`]), a note that is held ([`Tone`]), a wire that has been
//! plucked ([`Wire`]), air ([`Air`]), a skin or a boiler end that is beaten ([`Skin`]), and something that is rubbed until it speaks ([`Rub`]).
//!
//! Every one of them goes on from where it was when it was last asked, however short the piece of tape is that it is given. So nothing has to be made before it is heard,
//! whatever is sounding can be stopped in the middle ([`Strand::fades`]), and it makes no difference to a single value whether the tape comes in long pieces or in short ones.

use std::f32::consts::{PI, TAU};

/// So many values a second.
pub const RATE: f32 = 32000.0;
/// What changes slowly is worked out anew every so many of them, and goes in a straight line between.
const STEP: usize = 32;
const SLOW: f32 = STEP as f32 / RATE;

/// Chance, as fast as it can be had, and the same for the same seed.
#[derive(Clone, Debug)]
pub struct Hiss(u32);
impl Hiss {
    pub fn new(seed: u64) -> Hiss {
        Hiss(((seed ^ (seed >> 32)) as u32).wrapping_mul(0x9E37_79B1) | 1)
    }
    /// -1 .. 1
    #[inline(always)]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 * (1.0 / 2_147_483_648.0)
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.next() * 0.5 + 0.5)
    }
}
/// A sine by how far round it is, 0 .. 1.
#[inline(always)]
fn sine(p: f32) -> f32 {
    let z = p * 2.0 - 1.0;
    let z = -4.0 * z * (1.0 - z.abs());
    z * (0.225 * (z.abs() - 1.0) + 1.0)
}
/// Eight at a time: the one times the other, all together.
#[inline(always)]
fn both(a: &[f32; 8], b: &[f32; 8]) -> f32 {
    let mut q = [0.0f32; 8];
    for i in 0..8 { q[i] = a[i] * b[i]; }
    (q[0] + q[4]) + (q[1] + q[5]) + ((q[2] + q[6]) + (q[3] + q[7]))
}
/// Eight pointers go on by a step each, and grow a little shorter.
#[inline(always)]
fn turns(x: &mut [f32; 8], y: &mut [f32; 8], c: &[f32; 8], s: &[f32; 8]) {
    let (a, b) = (*x, *y);
    for i in 0..8 { x[i] = a[i] * c[i] - b[i] * s[i]; }
    for i in 0..8 { y[i] = a[i] * s[i] + b[i] * c[i]; }
}
/// How much of something goes to the left ear and how much to the right: -1 all of it left, 1 all of it right.
pub fn ears(side: f32) -> (f32, f32) {
    let a = (side.clamp(-1.0, 1.0) + 1.0) * PI * 0.25;
    (a.cos(), a.sin())
}

/// How something goes along: up to eight points, (second, how much).
#[derive(Clone, Copy, Debug, Default)]
pub struct Line {
    p: [(f32, f32); 8],
    n: u8,
    i: u8,
}
impl Line {
    pub fn of(v: &[(f32, f32)]) -> Line {
        let mut l = Line::default();
        for (q, w) in l.p.iter_mut().zip(v) { *q = *w; }
        l.n = v.len().min(8) as u8;
        l
    }
    pub fn flat(x: f32) -> Line {
        Line::of(&[(0.0, x)])
    }
    pub fn ends(&self) -> f32 {
        self.p[(self.n as usize).max(1) - 1].0
    }
    fn at(&mut self, t: f32) -> f32 {
        let n = self.n as usize;
        if n == 0 { return 0.0; }
        while (self.i as usize) + 1 < n && t >= self.p[self.i as usize + 1].0 { self.i += 1; }
        let a = self.p[self.i as usize];
        if self.i as usize + 1 >= n { return a.1; }
        let b = self.p[self.i as usize + 1];
        a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0).max(1e-5)).clamp(0.0, 1.0)
    }
    /// From now on it goes down to nothing within `secs`, from wherever it is at `t`.
    fn drops(&mut self, t: f32, secs: f32) {
        let now = self.at(t);
        *self = Line::of(&[(t, now), (t + secs, 0.0)]);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- struck

/// One of the notes that something struck rings in.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub hz: f32,
    pub loud: f32,
    /// seconds until a third of it is left
    pub fall: f32,
    pub side: f32,
    /// seconds in which it comes up; nought: at once. (What is large does not say everything at the first moment.)
    pub comes: f32,
}
#[derive(Clone, Debug)]
struct Eight {
    x: [f32; 8],
    y: [f32; 8],
    c: [f32; 8],
    s: [f32; 8],
    l: [f32; 8],
    r: [f32; 8],
}
#[derive(Clone, Debug)]
pub struct Rings {
    v: Vec<Eight>,
    n: usize,
    /// for how long the two have touched, in values
    soft: f32,
    /// when somebody lays a hand on it, and how fast it is quiet then
    hand: usize,
    quiet: f32,
    end: usize,
}
impl Rings {
    pub fn new(v: &[Ring], soft: f32, hand: Option<(f32, f32)>, seed: u64) -> Rings {
        let mut d = Hiss::new(seed);
        let mut all: Vec<(f32, f32, f32, f32, f32)> = vec![];
        let mut last = 0.0f32;
        for q in v.iter().filter(|q| q.hz > 16.0 && q.hz < RATE * 0.46 && q.loud > 0.0 && q.fall > 0.0) {
            let (l, r) = ears(q.side);
            let p = d.range(-0.5, 0.5);
            all.push((q.hz, q.loud * l, q.loud * r, q.fall, p));
            // (coming up is the same note once more, the other way up, and gone sooner)
            if q.comes > 0.0 { let f = q.fall * q.comes / (q.fall + q.comes); all.push((q.hz, -q.loud * l, -q.loud * r, f, p)); }
            last = last.max(q.fall * (q.loud.max(1e-4) / 1e-4).ln().clamp(2.0, 12.0));
        }
        let mut out = vec![];
        for g in all.chunks(8) {
            let mut e = Eight { x: [0.0; 8], y: [0.0; 8], c: [0.0; 8], s: [0.0; 8], l: [0.0; 8], r: [0.0; 8] };
            for (i, (hz, l, r, fall, p)) in g.iter().enumerate() {
                let keep = (-1.0 / (fall * RATE)).exp();
                let (s, c) = (hz * TAU / RATE).sin_cos();
                (e.x[i], e.y[i], e.c[i], e.s[i], e.l[i], e.r[i]) = (p.cos(), p.sin(), c * keep, s * keep, *l, *r);
            }
            out.push(e);
        }
        let (hand, quiet) = hand.map_or((usize::MAX, 1.0), |(t, fall)| ((t * RATE) as usize, (-1.0 / (fall.max(0.002) * RATE)).exp()));
        let end = (last * RATE) as usize;
        let end = if hand == usize::MAX { end } else { end.min(hand + (-11.0 / quiet.ln()) as usize) };
        Rings { v: out, n: 0, soft: (soft * RATE).max(6.0), hand, quiet, end }
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let m = l.len().min(self.end.saturating_sub(self.n));
        for e in &mut self.v {
            let mut from = 0;
            while from < m {
                let now = self.n + from;
                // (up to where a hand comes down on it)
                let to = if now < self.hand { m.min(from + (self.hand - now)) } else { m };
                if now == self.hand { for i in 0..8 { e.c[i] *= self.quiet; e.s[i] *= self.quiet; } }
                for k in from..to {
                    let (a, b) = (both(&e.y, &e.l), both(&e.y, &e.r));
                    turns(&mut e.x, &mut e.y, &e.c, &e.s);
                    let u = ((self.n + k + 1) as f32 / self.soft).min(1.0);
                    l[k] += a * u;
                    r[k] += b * u;
                }
                from = to;
            }
        }
        self.n += m;
        self.n < self.end
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- held

/// One turn of a wave, and its first value once more at the end.
pub type Wave = Box<[f32; TURN + 1]>;
const TURN: usize = 1024;
/// A wave with so much of each of its harmonics in it: `h(k, hz)` of the k-th, which lies at so many turns a second. They begin wherever chance has them, or all at once (`sharp`).
pub fn wave(hz: f32, seed: u64, sharp: bool, h: impl Fn(usize, f32) -> f32) -> Wave {
    let mut w: Wave = Box::new([0.0; TURN + 1]);
    let mut d = Hiss::new(seed ^ 0xA11);
    // (nothing that is too high for the tape, and nothing nobody hears)
    let most = ((RATE * 0.46 / hz.max(20.0)) as usize).clamp(1, 56);
    for k in 1..=most {
        let g = h(k, hz * k as f32);
        let p = if sharp { 0.0 } else { d.range(0.0, TAU) };
        if g.abs() < 2e-4 { continue; }
        let (s, c) = (k as f32 * TAU / TURN as f32).sin_cos();
        let (mut x, mut y) = (p.cos() * g, p.sin() * g);
        for v in w.iter_mut().take(TURN) {
            *v += y;
            (x, y) = (x * c - y * s, x * s + y * c);
        }
    }
    w[TURN] = w[0];
    w
}
/// One of those who play the same note together: so many hundredths of a semitone beside it, on that side, so loud.
pub type Beside = (f32, f32, f32);
/// A voice that is a box with a loudspeaker in it: each value of it is held for so long, there are only so many of them, and it is beaten against a tone that has nothing to do with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grille {
    pub hold: u32,
    pub steps: f32,
    pub beat: (f32, f32),
}
/// How a note is held.
#[derive(Clone, Debug)]
pub struct Held {
    /// the wave as it is when it is played softly, and when it is played with all one has
    pub soft: Wave,
    pub hard: Wave,
    /// how high, second by second (a half: an octave lower)
    pub hz: Line,
    pub loud: Line,
    /// 0 the soft wave .. 1 the hard one
    pub open: Line,
    /// it wavers: so often a second, by so many hundredths of a semitone, after so many seconds
    pub sway: (f32, f32, f32),
    /// it swells: so often a second, by so much of itself
    pub swell: (f32, f32),
    /// nobody holds a note quite still: hundredths of a semitone
    pub loose: f32,
    pub grille: Option<Grille>,
}
#[derive(Clone, Debug)]
struct Player {
    p: f32,
    by: f32,
    l: f32,
    r: f32,
    /// where they are drifting: from, to, how far on the way
    a: f32,
    b: f32,
    u: f32,
}
#[derive(Clone, Debug)]
pub struct Tone {
    h: Held,
    who: Vec<Player>,
    n: usize,
    end: usize,
    d: Hiss,
    turn: (f32, f32),
    now: (f32, f32),
    to: (f32, f32),
    pitch: f32,
    // (what a grille makes of it)
    kept: (f32, f32),
    beat: f32,
}
impl Tone {
    pub fn new(h: Held, who: &[Beside], seed: u64) -> Tone {
        let mut d = Hiss::new(seed ^ 0x70E);
        let who = who.iter().map(|q| { let (l, r) = ears(q.1); Player { p: d.range(0.0, 1.0), by: 2f32.powf(q.0 / 1200.0), l: l * q.2, r: r * q.2, a: d.next(), b: d.next(), u: d.range(0.0, 1.0) } }).collect();
        let end = (h.loud.ends() * RATE) as usize;
        let turn = (d.range(0.0, 1.0), d.range(0.0, 1.0));
        Tone { h, who, n: 0, end, d, turn, now: (0.0, 0.0), to: (0.0, 0.0), pitch: 0.0, kept: (0.0, 0.0), beat: 0.0 }
    }
    /// Somebody else has the word from here on: it goes there, within so many seconds.
    pub fn goes_to(&mut self, hz: f32, secs: f32) {
        let t = self.n as f32 / RATE;
        let now = self.h.hz.at(t);
        self.h.hz = Line::of(&[(t, now), (t + secs, hz)]);
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let m = l.len().min(self.end.saturating_sub(self.n));
        let mut k = 0;
        while k < m {
            let i = self.n % STEP;
            if i == 0 {
                let t = self.n as f32 / RATE;
                self.now = self.to;
                let g = self.h.loud.at(t + SLOW) * (1.0 - self.h.swell.1 * (0.5 + 0.5 * sine((t * self.h.swell.0 + self.turn.0).fract())));
                self.to = (g, self.h.open.at(t + SLOW).clamp(0.0, 1.0));
                if self.n == 0 { self.now = (self.h.loud.at(0.0), self.to.1); }
                let (often, deep, after) = self.h.sway;
                let deep = deep * ((t - after) * 2.0).clamp(0.0, 1.0);
                self.pitch = self.h.hz.at(t) * 2f32.powf(deep * sine((t * often + self.turn.1).fract()) / 1200.0) / RATE;
                for w in &mut self.who {
                    w.u += SLOW * 0.9;
                    if w.u >= 1.0 { w.u -= 1.0; w.a = w.b; w.b = self.d.next(); }
                }
            }
            let to = (k + STEP - i).min(m);
            let (g0, dg) = (self.now.0, (self.to.0 - self.now.0) / STEP as f32);
            let (o0, d_o) = (self.now.1, (self.to.1 - self.now.1) / STEP as f32);
            for w in &mut self.who {
                let u = w.u * w.u * (3.0 - 2.0 * w.u);
                let step = self.pitch * w.by * 2f32.powf(self.h.loose * (w.a + (w.b - w.a) * u) / 1200.0);
                let (mut p, mut g, mut o) = (w.p, g0 + dg * i as f32, o0 + d_o * i as f32);
                match self.h.grille {
                    None => for j in k..to {
                        let x = p * TURN as f32;
                        let q = (x as usize).min(TURN - 1);
                        let f = x - q as f32;
                        let a = self.h.soft[q] + (self.h.soft[q + 1] - self.h.soft[q]) * f;
                        let b = self.h.hard[q] + (self.h.hard[q + 1] - self.h.hard[q]) * f;
                        let v = (a + (b - a) * o) * g;
                        l[j] += v * w.l;
                        r[j] += v * w.r;
                        p += step;
                        if p >= 1.0 { p -= 1.0; }
                        g += dg;
                        o += d_o;
                    },
                    Some(z) => for j in k..to {
                        let n = self.n + (j - k);
                        if n as u32 % z.hold == 0 {
                            let q = ((p * TURN as f32) as usize).min(TURN - 1);
                            let v = self.h.soft[q] + (self.h.hard[q] - self.h.soft[q]) * o;
                            self.kept.0 = (v * z.steps).round() / z.steps;
                        }
                        // (the paper of the loudspeaker is not as quick as that)
                        self.kept.1 += (self.kept.0 - self.kept.1) * 0.62;
                        self.beat += z.beat.0 / RATE;
                        if self.beat >= 1.0 { self.beat -= 1.0; }
                        let v = self.kept.1 * g * (1.0 - z.beat.1 * (0.5 + 0.5 * sine(self.beat)));
                        l[j] += v * w.l;
                        r[j] += v * w.r;
                        p += step;
                        if p >= 1.0 { p -= 1.0; }
                        g += dg;
                        o += d_o;
                    },
                }
                w.p = p;
            }
            self.n += to - k;
            k = to;
        }
        self.n < self.end
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- plucked

/// A wire between two pegs, or a string.
#[derive(Clone, Debug)]
pub struct Wire {
    line: Vec<f32>,
    at: usize,
    keep: f32,
    dull: f32,
    was: f32,
    pass: (f32, f32, f32),
    /// it touches something: how much of it
    buzz: f32,
    edge: f32,
    l: f32,
    r: f32,
    n: usize,
    hand: usize,
    quiet: f32,
    end: usize,
}
impl Wire {
    /// `falls` seconds until nothing is left of it, `bright` 0 felt .. 1 a nail, `where_` how far along it is plucked, `hand` when it is laid quiet.
    #[allow(clippy::too_many_arguments)]
    pub fn new(hz: f32, falls: f32, bright: f32, where_: f32, buzz: f32, loud: f32, side: f32, hand: Option<f32>, seed: u64) -> Wire {
        let hz = hz.clamp(28.0, 4200.0);
        let dull = (0.5 - 0.46 * bright).clamp(0.02, 0.5);
        let all = RATE / hz - dull;
        // (the last bit of its length goes through something that only holds it up)
        let whole = (all - 0.35).floor().max(2.0);
        let rest = all - whole;
        let c = (1.0 - rest) / (1.0 + rest);
        let n = whole as usize;
        let mut d = Hiss::new(seed ^ 0x31E);
        let mut v: Vec<f32> = (0..n).map(|_| d.next()).collect();
        for _ in 0..((1.0 - bright) * 7.0) as usize {
            let w = v.clone();
            for i in 0..n { v[i] = (w[i] + w[(i + 1) % n]) * 0.5; }
        }
        let p = ((where_ * n as f32) as usize).clamp(1, n - 1);
        let w = v.clone();
        for i in 0..n { v[i] = w[i] - w[(i + p) % n]; }
        let mid = v.iter().sum::<f32>() / n as f32;
        let most = v.iter().map(|x| (x - mid).powi(2)).sum::<f32>().max(1e-9);
        let k = (n as f32 / most).sqrt() * 0.30;
        v.iter_mut().for_each(|x| *x = (*x - mid) * k);
        let (l, r) = ears(side);
        let end = (falls * RATE) as usize;
        Wire { line: v, at: 0, keep: 10f32.powf(-3.0 / (hz * falls)), dull, was: 0.0, pass: (c, 0.0, 0.0), buzz, edge: 0.0, l: l * loud, r: r * loud, n: 0, hand: hand.map_or(usize::MAX, |h| (h * RATE) as usize), quiet: 10f32.powf(-3.0 / (hz * 0.09)), end: hand.map_or(end, |h| end.min(((h + 0.12) * RATE) as usize)) }
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let m = l.len().min(self.end.saturating_sub(self.n));
        let len = self.line.len();
        for k in 0..m {
            let y = self.line[self.at];
            let a = y * (1.0 - self.dull) + self.was * self.dull;
            self.was = y;
            let (c, x1, y1) = self.pass;
            let b = c * (a - y1) + x1;
            self.pass = (c, a, b);
            self.line[self.at] = b * if self.n + k >= self.hand { self.keep.min(self.quiet) } else { self.keep };
            self.at += 1;
            if self.at == len { self.at = 0; }
            // (what touches the wire rattles at each of its turns, as long as it swings wide enough)
            let v = if self.buzz > 0.0 {
                let z = (y * 9.0).clamp(-1.0, 1.0) * y.abs().min(0.5);
                let h = z - self.edge;
                self.edge += h * 0.35;
                y + h * self.buzz
            } else { y };
            let u = ((self.end - self.n - k) as f32 * (1.0 / 600.0)).min(1.0);
            l[k] += v * self.l * u;
            r[k] += v * self.r * u;
        }
        self.n += m;
        self.n < self.end
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- air

/// A band that can be moved about.
#[derive(Clone, Copy, Debug, Default)]
struct Band {
    a: f32,
    b: f32,
}
#[derive(Clone, Copy, Debug, Default)]
struct Slot(f32, f32, f32, f32);
impl Slot {
    fn of(f: f32, q: f32) -> Slot {
        let f = f.clamp(18.0, RATE * 0.46);
        let g = (PI * f / RATE).tan();
        let a1 = 1.0 / (1.0 + g * (g + q));
        // (as loud however narrow it is, and wherever it lies)
        Slot(a1, g * a1, g * g * a1, q * (16000.0 * 0.33 / (1.571 * (q * f).min(11000.0))).sqrt())
    }
}
impl Band {
    #[inline(always)]
    fn next(&mut self, x: f32, k: &Slot) -> f32 {
        let c = x - self.b;
        let v1 = k.0 * self.a + k.1 * c;
        let v2 = self.b + k.1 * self.a + k.2 * c;
        (self.a, self.b) = (2.0 * v1 - self.a, 2.0 * v2 - self.b);
        v1 * k.3
    }
}
/// Breath, steam, bellows, brushes.
#[derive(Clone, Debug)]
pub struct Air {
    hz: Line,
    /// how wide the band is, against how high
    q: f32,
    loud: Line,
    /// in puffs: so many a second, how much of it goes with them, how suddenly each of them comes
    puffs: Option<(f32, f32, f32)>,
    p: f32,
    d: Hiss,
    st: [Band; 2],
    /// 0 one place .. 1 all round
    wide: f32,
    l: f32,
    r: f32,
    n: usize,
    end: usize,
    k: Slot,
    now: f32,
    to: f32,
}
impl Air {
    pub fn new(hz: Line, q: f32, loud: Line, side: f32, wide: f32, puffs: Option<(f32, f32, f32)>, seed: u64) -> Air {
        let (l, r) = ears(side);
        let end = (loud.ends() * RATE) as usize;
        Air { hz, q, loud, puffs, p: 0.0, d: Hiss::new(seed ^ 0xA17), st: [Band::default(); 2], wide, l, r, n: 0, end, k: Slot::default(), now: 0.0, to: 0.0 }
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let m = l.len().min(self.end.saturating_sub(self.n));
        // (a click is over in a thousandth of a second: what is short is worked out as often as that needs)
        const FINE: usize = 8;
        let mut k = 0;
        while k < m {
            let i = self.n % FINE;
            if i == 0 {
                let t = self.n as f32 / RATE;
                if self.n % STEP == 0 { self.k = Slot::of(self.hz.at(t), self.q); }
                self.now = if self.n == 0 { self.loud.at(0.0) } else { self.to };
                let mut g = self.loud.at(t + FINE as f32 / RATE);
                if let Some((often, deep, sharp)) = self.puffs {
                    self.p = (self.p + often * FINE as f32 / RATE).fract();
                    let u = if self.p < 0.08 { self.p / 0.08 } else { (1.0 - (self.p - 0.08) / 0.92).powf(sharp) };
                    g *= 1.0 - deep * (1.0 - u);
                }
                self.to = g;
            }
            let to = (k + FINE - i).min(m);
            let dg = (self.to - self.now) / FINE as f32;
            let mut g = self.now + dg * i as f32;
            for j in k..to {
                let a = self.st[0].next(self.d.next(), &self.k);
                let b = if self.wide > 0.0 { self.st[1].next(self.d.next(), &self.k) } else { a };
                let b = a + (b - a) * self.wide;
                l[j] += a * g * self.l;
                r[j] += b * g * self.r;
                g += dg;
            }
            self.n += to - k;
            k = to;
        }
        self.n < self.end
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- beaten

/// A skin, or the end of a boiler: it goes up as it is hit, and comes down to where it lies.
#[derive(Clone, Debug)]
pub struct Skin {
    v: Vec<(f32, f32, f32, f32)>,
    up: f32,
    back: f32,
    bend: f32,
    soft: f32,
    l: f32,
    r: f32,
    n: usize,
    end: usize,
}
impl Skin {
    /// `v`: so many times its lowest note, how loud, how long (seconds until a third is left). `up`: so much higher at the first moment, and how soon that is over.
    pub fn new(hz: f32, v: &[(f32, f32, f32)], up: (f32, f32), soft: f32, loud: f32, side: f32) -> Skin {
        let (l, r) = ears(side);
        let long = v.iter().map(|q| q.2).fold(0.0, f32::max);
        let all = v.iter().filter(|q| hz * q.0 * (1.0 + up.0) < RATE * 0.45).map(|q| (0.0, hz * q.0, q.1, (-1.0 / (q.2 * RATE)).exp())).collect();
        Skin { v: all, up: up.0, back: (-(STEP as f32) / (up.1.max(0.002) * RATE)).exp(), bend: 1.0, soft: (soft * RATE).max(4.0), l: l * loud, r: r * loud, n: 0, end: (long * 8.0 * RATE) as usize }
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let m = l.len().min(self.end.saturating_sub(self.n));
        let mut k = 0;
        while k < m {
            let i = self.n % STEP;
            if i == 0 && self.n > 0 { self.bend *= self.back; }
            let to = (k + STEP - i).min(m);
            let high = (1.0 + self.up * self.bend) / RATE;
            for (p, hz, g, keep) in &mut self.v {
                let step = *hz * high;
                for j in k..to {
                    let u = ((self.n + j - k) as f32 / self.soft).min(1.0);
                    let v = sine(*p) * *g * u;
                    *g *= *keep;
                    *p += step;
                    if *p >= 1.0 { *p -= 1.0; }
                    l[j] += v * self.l;
                    r[j] += v * self.r;
                }
            }
            self.n += to - k;
            k = to;
        }
        self.n < self.end
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- rubbed

/// Something that is rubbed, bowed or dragged: it sticks and slips, so many times a second, and what it is made of rings with that.
#[derive(Clone, Debug)]
pub struct Rub {
    /// so many slips a second; nought: only a hiss
    often: Line,
    loud: Line,
    /// how uneven it goes, 0 a wheel .. 1 something that is about to give
    rough: f32,
    grit: f32,
    x: [f32; 8],
    y: [f32; 8],
    c: [f32; 8],
    s: [f32; 8],
    l: [f32; 8],
    r: [f32; 8],
    p: f32,
    next: f32,
    held: f32,
    d: Hiss,
    n: usize,
    end: usize,
    now: f32,
    to: f32,
    rate: f32,
}
impl Rub {
    pub fn new(often: Line, loud: Line, rough: f32, grit: f32, v: &[Ring], seed: u64) -> Rub {
        let end = (loud.ends() * RATE) as usize;
        let mut q = Rub { often, loud, rough, grit, x: [0.0; 8], y: [0.0; 8], c: [0.0; 8], s: [0.0; 8], l: [0.0; 8], r: [0.0; 8], p: 0.0, next: 1.0, held: 1.0, d: Hiss::new(seed ^ 0x5C2), n: 0, end, now: 0.0, to: 0.0, rate: 0.0 };
        for (i, w) in v.iter().filter(|w| w.hz < RATE * 0.45).take(8).enumerate() {
            let keep = (-1.0 / (w.fall * RATE)).exp();
            let (s, c) = (w.hz * TAU / RATE).sin_cos();
            let (l, r) = ears(w.side);
            (q.c[i], q.s[i], q.l[i], q.r[i]) = (c * keep, s * keep, w.loud * l, w.loud * r);
        }
        q
    }
    fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        // (when nobody rubs it any more it rings on for a while)
        let long = self.end + (RATE * 2.5) as usize;
        let m = l.len().min(long.saturating_sub(self.n));
        for k in 0..m {
            if self.n % STEP == 0 {
                let t = self.n as f32 / RATE;
                (self.now, self.to) = (self.to, self.loud.at(t));
                if self.n >= self.end { self.to = 0.0; }
                self.rate = self.often.at(t) / RATE;
            }
            let g = self.now + (self.to - self.now) * (self.n % STEP) as f32 / STEP as f32;
            let mut e = self.d.next() * self.grit;
            self.p += self.rate;
            if self.p >= self.next {
                self.p -= self.next;
                e += self.held;
                self.held = 1.0 + self.rough * self.d.range(-0.6, 0.9);
                self.next = self.held.max(0.2);
            }
            turns(&mut self.x, &mut self.y, &self.c, &self.s);
            for x in &mut self.x { *x += e * g; }
            l[k] += both(&self.y, &self.l);
            r[k] += both(&self.y, &self.r);
            self.n += 1;
        }
        self.n < long
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- any of them

#[derive(Clone, Debug)]
pub enum Strand {
    Rings(Rings),
    Tone(Box<Tone>),
    Wire(Wire),
    Air(Box<Air>),
    Skin(Skin),
    Rub(Box<Rub>),
}
impl Strand {
    /// The next piece of it is laid on the tape. False: there is nothing more of it.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        match self {
            Strand::Rings(q) => q.run(l, r),
            Strand::Tone(q) => q.run(l, r),
            Strand::Wire(q) => q.run(l, r),
            Strand::Air(q) => q.run(l, r),
            Strand::Skin(q) => q.run(l, r),
            Strand::Rub(q) => q.run(l, r),
        }
    }
    /// It is taken back, now, and has gone within so many seconds.
    pub fn fades(&mut self, secs: f32) {
        let more = |n: usize, end: usize| end.min(n + (secs * RATE) as usize);
        match self {
            Strand::Rings(q) => if q.hand > q.n { (q.hand, q.quiet, q.end) = (q.n, (-7.0 / (secs.max(0.004) * RATE)).exp(), more(q.n, q.end)); },
            Strand::Tone(q) => { q.h.loud.drops(q.n as f32 / RATE, secs); q.end = more(q.n, q.end); }
            Strand::Wire(q) => { q.hand = q.hand.min(q.n); q.end = more(q.n, q.end); }
            Strand::Air(q) => { q.loud.drops(q.n as f32 / RATE, secs); q.end = more(q.n, q.end); }
            Strand::Skin(q) => { for v in &mut q.v { v.3 *= (-7.0 / (secs.max(0.004) * RATE)).exp(); } q.end = more(q.n, q.end); }
            Strand::Rub(q) => { q.loud.drops(q.n as f32 / RATE, secs); q.end = more(q.n, q.end); }
        }
    }
    /// If it is a voice, or anything else that can go from one note to another: it goes there.
    pub fn goes_to(&mut self, hz: f32, secs: f32) {
        if let Strand::Tone(q) = self { q.goes_to(hz, secs); }
    }
    /// A mouth that has shut says something else when it opens again: that is how it rings then.
    pub fn says(&mut self, hard: Wave) {
        if let Strand::Tone(q) = self { q.h.hard = hard; }
    }
    /// It opens as far as that within so many seconds (0 shut, 1 as wide as it goes), and stays so.
    pub fn opens_to(&mut self, open: f32, secs: f32) {
        if let Strand::Tone(q) = self {
            let t = q.n as f32 / RATE;
            let now = q.h.open.at(t);
            q.h.open = Line::of(&[(t, now), (t + secs, open)]);
        }
    }
    /// And louder or softer, and stays so.
    pub fn swells_to(&mut self, loud: f32, secs: f32) {
        if let Strand::Tone(q) = self {
            let (t, end) = (q.n as f32 / RATE, q.end as f32 / RATE);
            let now = q.h.loud.at(t);
            q.h.loud = Line::of(&[(t, now), (t + secs, loud), (end.max(t + secs + 0.1), loud)]);
        }
    }
}
