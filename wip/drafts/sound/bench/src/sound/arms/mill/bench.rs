//! What the sounds of the works are put together from: castings, plates, chains and shells that are struck; whatever sticks and slips;
//! oil, steam and air under pressure; motors that carry a load. All of it stands in one house, and that is heard: the
//! castings are of one family ([`CAST`]), and what is loud goes through the bones of the building ([`Tape::house`]).

use super::super::super::{Tape, RATE};
use std::f32::consts::{PI, TAU};

/// How something goes along: (second, how much), from one point to the next.
pub type Line<'a> = &'a [(f32, f32)];
/// Where something rings: so many times its lowest note, for how long (seconds, until a third of it is left), how loudly.
pub type Modes = &'static [(f32, f32, f32)];

/// The bone-like castings everything here hangs on. Whatever their size, they stand in the same proportions to one another: that is
/// how one hears that it is one house. Thick, and full of sand: they do not ring for long.
pub const CAST: Modes = &[(1.0, 0.150, 1.0), (1.414, 0.115, 0.75), (1.888, 0.090, 0.60), (2.67, 0.064, 0.50), (3.51, 0.044, 0.38), (4.73, 0.030, 0.27), (6.21, 0.020, 0.18), (8.40, 0.013, 0.12)];
/// Deck plate: as the four sides of it have it.
pub const PLATE: Modes = &[(1.0, 0.42, 0.8), (1.83, 0.34, 1.0), (3.17, 0.26, 0.8), (3.22, 0.25, 0.6), (4.0, 0.22, 0.6), (5.17, 0.17, 0.5), (5.39, 0.16, 0.45), (6.78, 0.12, 0.36), (7.61, 0.10, 0.30), (9.4, 0.08, 0.22), (11.6, 0.06, 0.16)];
/// Tin.
pub const TIN: Modes = &[(1.0, 0.09, 0.9), (1.27, 0.085, 0.8), (1.59, 0.08, 0.9), (2.14, 0.07, 0.75), (2.65, 0.06, 0.7), (3.5, 0.05, 0.6), (4.1, 0.045, 0.5), (5.3, 0.036, 0.42), (6.9, 0.028, 0.3), (8.8, 0.02, 0.22)];
/// A steel bar, or a tool.
pub const STEEL: Modes = &[(1.0, 0.36, 0.9), (2.756, 0.26, 0.7), (5.404, 0.16, 0.45), (8.933, 0.09, 0.28), (13.34, 0.05, 0.15)];
/// A ring of steel, or half of one.
pub const RING: Modes = &[(1.0, 0.30, 0.9), (2.828, 0.24, 0.8), (5.423, 0.16, 0.55), (8.771, 0.10, 0.35), (12.87, 0.06, 0.2)];
/// One link of a chain.
pub const LINK: Modes = &[(1.0, 0.055, 1.0), (1.53, 0.045, 0.8), (2.41, 0.032, 0.6), (3.86, 0.020, 0.4), (5.3, 0.013, 0.25)];
/// What an android is cased in: hollow, thin, and there is somebody in it.
pub const SHELL: Modes = &[(1.0, 0.022, 1.0), (1.58, 0.017, 0.75), (2.46, 0.012, 0.55), (3.93, 0.008, 0.35), (5.9, 0.005, 0.2)];
/// Brass, small.
pub const BRASS: Modes = &[(1.0, 0.10, 0.9), (1.51, 0.08, 0.5), (2.76, 0.06, 0.55), (4.07, 0.045, 0.3), (5.40, 0.03, 0.25)];
/// Wood.
pub const WOOD: Modes = &[(1.0, 0.026, 1.0), (2.57, 0.012, 0.45), (4.64, 0.007, 0.25), (6.9, 0.004, 0.12)];

/// What the house itself has to say to anything loud: the frame, the stairs, the shaft.
const BONES: [(f32, f32, f32); 8] = [(94.4, 0.17, 1.0), (133.5, 0.15, 0.9), (178.2, 0.13, 0.75), (252.0, 0.11, 0.6), (331.0, 0.09, 0.45), (446.0, 0.07, 0.32), (586.0, 0.05, 0.22), (793.0, 0.035, 0.14)];

/// What a motor of iron sits in, an arm's length wide: nobody ever hears the motor, one hears this.
const CASE: [(f32, f32, f32); 6] = [(118.0, 0.014, 0.8), (207.0, 0.011, 1.0), (346.0, 0.009, 0.95), (588.0, 0.007, 0.75), (1010.0, 0.005, 0.5), (1760.0, 0.0032, 0.28)];

/// A walk along a [`Line`].
struct Walk<'a>(Line<'a>, usize);
impl Walk<'_> {
    fn step(&mut self, t: f32) -> (f32, f32, f32) {
        while self.1 + 2 < self.0.len() && t >= self.0[self.1 + 1].0 {
            self.1 += 1;
        }
        let a = self.0[self.1];
        let b = self.0[(self.1 + 1).min(self.0.len() - 1)];
        (a.1, b.1, ((t - a.0) / (b.0 - a.0).max(1e-5)).clamp(0.0, 1.0))
    }
    /// Of something one hears by its height.
    fn high(&mut self, t: f32) -> f32 {
        let (a, b, k) = self.step(t);
        a.max(0.01) * (b.max(0.01) / a.max(0.01)).powf(k)
    }
    /// Of something one hears by how loud it is.
    fn loud(&mut self, t: f32) -> f32 {
        let (a, b, k) = self.step(t);
        let v = a.max(0.0).sqrt() * (1.0 - k) + b.max(0.0).sqrt() * k;
        v * v
    }
}
fn long(l: Line) -> f32 {
    l.last().map_or(0.0, |p| p.0)
}
/// A saw's edge, rounded just as much as the tape needs.
fn saw(p: f32, step: f32) -> f32 {
    let soft = if p < step { let q = p / step; q + q - q * q - 1.0 } else if p > 1.0 - step { let q = (p - 1.0) / step; q * q + q + q + 1.0 } else { 0.0 };
    1.0 - 2.0 * p + soft
}

/// A band of air that can be moved about, right up to the top of what the tape can hold.
#[derive(Default)]
struct Band {
    a: f32,
    b: f32,
    k: (f32, f32, f32),
    g: f32,
}
impl Band {
    fn set(&mut self, f: f32, q: f32) {
        let f = f.clamp(18.0, RATE * 0.47);
        let g = (PI * f / RATE).tan();
        let a1 = 1.0 / (1.0 + g * (g + q));
        self.k = (a1, g * a1, g * g * a1);
        // (as loud however narrow it is, and wherever it lies)
        self.g = q * (16000.0 * 0.33 / (1.571 * (q * f).min(11000.0))).sqrt();
    }
    fn next(&mut self, x: f32) -> f32 {
        let c = x - self.b;
        let v1 = self.k.0 * self.a + self.k.1 * c;
        let v2 = self.b + self.k.1 * self.a + self.k.2 * c;
        (self.a, self.b) = (2.0 * v1 - self.a, 2.0 * v2 - self.b);
        v1 * self.g
    }
}

impl Tape {
    // ---- struck
    /// Something struck. `f` is its lowest note, `v` what else there is in it, `soft` for how long the two touch, in seconds: iron on iron a
    /// quarter of a thousandth, a casting that weighs a ton two, felt eight. The longer, the less of it one hears but the weight.
    #[allow(clippy::too_many_arguments)]
    pub fn struck(&mut self, at: f32, f: f32, long: f32, v: Modes, soft: f32, gain: f32) {
        // nothing is struck twice in quite the same place
        let place = self.r.range(0.18, 0.42);
        for (n, (k, fall, w)) in v.iter().enumerate() {
            let hz = f * k * self.r.range(0.994, 1.006);
            if hz > RATE * 0.45 {
                continue;
            }
            let some = if n == 0 { 1.0 } else { 0.35 + 0.65 * (place * PI * (n as f32 + 1.0)).sin().abs() };
            let w = w * gain * some / (1.0 + (2.0 * hz * soft).powf(2.2));
            if w < gain * 0.0015 {
                continue;
            }
            // (nothing cast or bent is the same both ways round: each note is two, a hair apart, and they beat)
            let apart = self.r.range(0.0008, 0.0035);
            let fall = (fall * long).max(0.0008);
            self.note(at, hz * (1.0 - apart), fall, w * 0.6);
            self.note(at, hz * (1.0 + apart), fall * 0.86, w * 0.45);
        }
        // and the blow itself: a crack if both are hard. If one of them is not there is no edge to it anywhere, only a push
        let hard = 0.0012 / soft.max(0.00001);
        if hard >= 1.0 { self.clap(at, (soft * 0.35).max(0.00004), gain * 0.40); } else { self.tear(at, 1500.0 * hard, 700.0 * hard, 0.6, soft * 0.5, soft * 1.1, gain * 0.55 * hard); }
    }
    /// One note that dies away.
    fn note(&mut self, at: f32, hz: f32, fall: f32, gain: f32) {
        let (a, b) = self.span(at, fall * 7.0);
        let ((s, c), keep) = ((hz * TAU / RATE).sin_cos(), (-1.0 / (fall * RATE)).exp());
        let p = self.r.range(-0.6, 0.6);
        let (mut x, mut y) = (p.cos() * gain, p.sin() * gain);
        for i in a..b {
            self.s[i] += y * ((i - a) as f32 * 0.20).min(1.0);
            (x, y) = ((x * c - y * s) * keep, (x * s + y * c) * keep);
        }
    }
    /// A small thing of hardened steel falls into its place: exactly, and once.
    pub fn tic(&mut self, at: f32, size: f32, gain: f32) {
        self.struck(at, 2050.0 / size, 0.045, STEEL, 0.00005, gain * 0.8);
        self.tear(at, 5000.0, 3000.0 / size, 0.9, 0.0001, 0.0014, gain * 0.9);
        self.struck(at, 610.0 / size, 0.35, WOOD, 0.0004, gain * 0.35);
    }
    /// Two castings meet.
    pub fn clack(&mut self, at: f32, f: f32, soft: f32, gain: f32) {
        // (the smaller it is, the sooner it is over)
        self.struck(at, f, (105.0 / f).powf(0.6).min(1.0), CAST, soft, gain);
        self.tear(at, 2600.0, 900.0, 0.8, 0.0002, 0.004, gain * 0.55);
        self.tear(at, f * 3.0, f * 2.0, 0.7, 0.0004, 0.010, gain * 0.4);
    }
    /// A wire, a rail, a chain as long as the shaft is deep: what is struck at one end of it arrives at the other sorted, the high first, and comes back.
    pub fn along(&mut self, at: f32, far: f32, times: i32, gain: f32) {
        for k in 0..times {
            // (so long until a note of a thousand turns a second is here)
            let one = far * (2 * k + 1) as f32;
            let (hi, lo) = (6200.0f32 / (1.0 + k as f32 * 0.5), 330.0f32);
            let (t0, t1) = (one * (1000.0 / hi).sqrt(), one * (1000.0 / lo).sqrt());
            let (a, b) = self.span(at + t0, t1 - t0);
            let mut p = self.r.f32();
            let g = gain * 0.62f32.powi(k);
            for i in a..b {
                let t = t0 + (i - a) as f32 / RATE;
                let f = 1000.0 * (one / t) * (one / t);
                p += f / RATE;
                let u = (i - a) as f32 / (b - a) as f32;
                self.s[i] += (p * TAU).sin() * g * (u * 24.0).min(1.0) * (1.0 - u).powf(1.5);
            }
        }
    }
    /// Whatever has been laid on the strip `x` goes through something that rings.
    #[allow(clippy::too_many_arguments)]
    pub fn through(&mut self, at: f32, x: &[f32], f: f32, long: f32, v: &[(f32, f32, f32)], gain: f32) {
        let a = ((at * RATE) as usize).min(self.s.len());
        for (k, fall, w) in v {
            let hz = f * k;
            if hz > RATE * 0.45 {
                continue;
            }
            let fall = (fall * long).max(0.0006);
            let r = (-1.0 / (fall * RATE)).exp();
            let w0 = hz * TAU / RATE;
            let (c1, c2, g) = (2.0 * r * w0.cos(), -r * r, w * gain * w0.sin());
            let (mut y1, mut y2) = (0.0f32, 0.0f32);
            let n = (x.len() + (fall * 7.0 * RATE) as usize).min(self.s.len() - a);
            for i in 0..n {
                let y = x.get(i).copied().unwrap_or(0.0) * g + c1 * y1 + c2 * y2;
                (y2, y1) = (y1, y);
                self.s[a + i] += y;
            }
        }
    }

    // ---- under load
    /// Something that sticks and slips: so many times a second (`r`), each time as hard as it has been held. Slowly it is a creak, one tick after
    /// another; faster it has a note; and it is never quite even (`rough` 0 a ratchet .. 1 something that is going to give).
    #[allow(clippy::too_many_arguments)]
    pub fn creak(&mut self, at: f32, r: Line, f: f32, long_: f32, v: Modes, rough: f32, g: Line) {
        let secs = long(g);
        let mut x = vec![0.0f32; (secs * RATE) as usize + 4];
        let (mut r, mut g) = (Walk(r, 0), Walk(g, 0));
        let (mut t, mut held) = (0.0f32, 1.0f32);
        while t < secs {
            let i = (t * RATE) as usize;
            let w = g.loud(t) * held.powf(0.8);
            // (it lets go in a moment, and catches again)
            x[i] += w;
            x[i + 1] += w * 0.55;
            x[i + 2] -= w * 0.35;
            held = 1.0 + rough * self.r.range(-0.55, 0.75);
            if self.r.chance(rough * 0.10) { held *= 1.8; }
            t += held / r.high(t).max(0.5);
        }
        self.through(at, &x, f, long_, v, 1.0);
    }
    /// Bits of something giving way, so many a second: each somewhere between `lo` and `hi`, most of them small and a few of them not.
    #[allow(clippy::too_many_arguments)]
    pub fn crumble(&mut self, at: f32, r: Line, lo: f32, hi: f32, long_: f32, g: Line) {
        let secs = long(g);
        let (mut r, mut g) = (Walk(r, 0), Walk(g, 0));
        let mut t = 0.0;
        while t < secs {
            let w = g.loud(t) * (0.16 / self.r.range(0.10, 1.0).powf(0.85)).min(1.25);
            let f = lo * (hi / lo).powf(self.r.f32());
            let fall = long_ * self.r.range(0.5, 1.4) * (900.0 / f).powf(0.35);
            for (k, q) in [(1.0, 1.0), (1.71, 0.6), (2.83, 0.35)] {
                if f * k < RATE * 0.45 { self.note(at + t, f * k, fall / k, w * q * 0.7); }
            }
            self.tear(at + t, (f * 2.4).min(5000.0), f, 0.9, 0.0001, 0.0012 + 0.6 / f, w * 0.75);
            t += -(self.r.range(0.02, 1.0).ln()) / r.high(t).max(0.5);
        }
    }

    // ---- that turns, and that hums
    /// A tone that goes where it is told: `edge` 0 a sine, 1 a saw; `sway` how often it wavers and by how much of itself.
    pub fn tone(&mut self, at: f32, f: Line, edge: f32, sway: (f32, f32), g: Line) {
        let (a, b) = self.span(at, long(g));
        let (mut f, mut g) = (Walk(f, 0), Walk(g, 0));
        let (mut p, turn) = (self.r.f32(), self.r.f32());
        let (mut hz, mut now, mut to) = (f.high(0.0), g.loud(0.0), 0.0);
        for i in a..b {
            let n = i - a;
            if n % 16 == 0 {
                let t = n as f32 / RATE;
                hz = f.high(t) * (1.0 + sway.1 * ((t * sway.0 + turn) * TAU).sin());
                to = g.loud(t + 16.0 / RATE);
            }
            now += (to - now) * 0.06;
            let step = hz / RATE;
            p = (p + step).fract();
            self.s[i] += ((p * TAU).sin() * (1.0 - edge) + if edge > 0.0 { saw(p, step) * edge } else { 0.0 }) * now;
        }
    }
    /// Air that goes where it is told: a band round `f`, `q` as wide as it is high.
    pub fn air(&mut self, at: f32, f: Line, q: f32, g: Line) {
        let (a, b) = self.span(at, long(g));
        let (mut f, mut g) = (Walk(f, 0), Walk(g, 0));
        let mut band = Band::default();
        let (mut now, mut to) = (g.loud(0.0), 0.0);
        for i in a..b {
            let n = i - a;
            if n % 16 == 0 {
                let t = n as f32 / RATE;
                band.set(f.high(t), q);
                to = g.loud(t + 16.0 / RATE);
            }
            now += (to - now) * 0.06;
            let x = self.r.range(-1.0, 1.0);
            self.s[i] += band.next(x) * now;
        }
    }
    /// Under pressure and out: `p` is how much there is left behind it, 0 .. 1; `wide` how wide the hole is, 1 a finger.
    pub fn jet(&mut self, at: f32, p: Line, wide: f32, gain: f32) {
        let of = |f: &dyn Fn(f32) -> f32| p.iter().map(|q| (q.0, f(q.1))).collect::<Vec<_>>();
        let mut o = Tape::new(long(p) + 0.01, self.r.next_u64());
        // the edge of the stream, what tears behind it, and what the pipe thinks of that
        o.air(0.0, &of(&|p| (3300.0 + 5200.0 * p) / wide.sqrt()), 0.9, &of(&|p| p.powf(0.9) * 0.62));
        o.air(0.0, &of(&|p| (620.0 + 2100.0 * p) / wide), 1.1, &of(&|p| p.powf(1.3) * 0.75));
        o.air(0.0, &of(&|p| (120.0 + 230.0 * p) / wide.sqrt()), 0.8, &of(&|p| p.powf(2.0) * 0.55 * wide));
        o.flutter(26.0, 0.45);
        self.lay(&o, at, gain);
    }
    /// Louder and softer, as chance has it, about so many times a second.
    pub fn flutter(&mut self, hz: f32, deep: f32) {
        let n = (RATE / hz) as usize;
        let (mut a, mut b) = (self.r.f32(), self.r.f32());
        for i in 0..self.s.len() {
            let k = i % n;
            if k == 0 {
                (a, b) = (b, self.r.f32());
            }
            let u = k as f32 / n as f32;
            let v = a + (b - a) * u * u * (3.0 - 2.0 * u);
            self.s[i] *= 1.0 - deep * v;
        }
    }
    /// Current across a gap: it goes out and is lit again a hundred times a second, and now and then it is not lit again.
    pub fn arcs(&mut self, at: f32, sure: f32, g: Line) {
        let secs = long(g);
        let mut g = Walk(g, 0);
        let (mut t, mut much) = (0.0f32, 1.0f32);
        while t < secs {
            much = (much * 0.6 + self.r.range(0.2, 1.0) * 0.4) * 1.0;
            if self.r.chance(sure) {
                let w = g.loud(t) * much;
                self.snap(at + t, w * 1.1);
                self.tear(at + t, 4600.0, 1500.0, 0.9, 0.0004, 0.0026, w * 1.5);
                self.tear(at + t, 700.0, 300.0, 0.7, 0.0008, 0.0030, w * 0.7);
            }
            t += 0.010;
        }
    }
    /// A motor and the wheels it turns, at so many hundred turns (`r`: 1 is as fast as it is built for): a note for every tooth, and the brushes.
    pub fn servo(&mut self, at: f32, r: Line, size: f32, g: Line) {
        let hz = |k: f32| r.iter().map(|q| (q.0, (0.06 + 0.94 * q.1) * k / size)).collect::<Vec<_>>();
        let less = |k: f32| g.iter().map(|q| (q.0, q.1 * k)).collect::<Vec<_>>();
        self.tone(at, &hz(760.0), 0.30, (43.0, 0.010), &less(0.42));
        self.tone(at, &hz(1523.0), 0.10, (43.0, 0.012), &less(0.20));
        self.tone(at, &hz(186.0), 0.65, (21.0, 0.015), &less(0.26));
        self.air(at, &hz(2900.0), 0.35, &less(0.20));
    }
    /// Oil that is pushed through a pipe: as hard as it is pushed, so high.
    pub fn oil(&mut self, at: f32, g: Line) {
        let f: Vec<(f32, f32)> = g.iter().map(|q| (q.0, 210.0 + 330.0 * q.1)).collect();
        let f2: Vec<(f32, f32)> = g.iter().map(|q| (q.0, 700.0 + 900.0 * q.1)).collect();
        let less = |k: f32| g.iter().map(|q| (q.0, q.1 * k)).collect::<Vec<_>>();
        self.air(at, &f, 0.55, &less(0.8));
        self.air(at, &f2, 0.45, &less(0.30));
    }

    // ---- that goes round: whatever is laid on here comes back to where it began, so that nobody hears the seam
    /// So many whole turns in all of it, for so many to the second.
    fn whole(&self, hz: f32) -> f32 {
        (hz * self.s.len() as f32 / RATE).round().max(1.0) / self.s.len() as f32
    }
    /// Air that never stops: a band round `f`, that comes and goes `sway.0` times a second, by so much of itself.
    pub fn draught(&mut self, f: f32, q: f32, gain: f32, sway: (f32, f32)) {
        let n = self.s.len();
        let x: Vec<f32> = (0..n).map(|_| self.r.range(-1.0, 1.0)).collect();
        let mut band = Band::default();
        band.set(f, q);
        // (once round for nothing: by then it has forgotten how it began)
        for i in n - n.min(12000)..n {
            band.next(x[i]);
        }
        let (step, lag) = (self.whole(sway.0), self.r.f32());
        for (i, v) in x.iter().enumerate() {
            let w = 1.0 - sway.1 * (0.5 + 0.5 * ((i as f32 * step + lag) * TAU).sin());
            self.s[i] += band.next(*v) * gain * w;
        }
    }
    /// A tone that never stops, in whole turns. `am`: how often it swells, and by how much; `fm`: how often it wavers, and by how much of itself.
    pub fn turns(&mut self, f: f32, edge: f32, gain: f32, am: (f32, f32), fm: (f32, f32)) {
        let (step, sa, sf) = (self.whole(f), self.whole(am.0), self.whole(fm.0));
        let (from, la, lf) = (self.r.f32(), self.r.f32(), self.r.f32());
        let far = fm.1 * step / sf / TAU;
        // (worked out anew every sixteenth time, and in a straight line between)
        let at = |i: usize| {
            let t = i as f64;
            let w = 1.0 - am.1 * (0.5 + 0.5 * (((t * sa as f64).fract() as f32 + la) * TAU).sin());
            ((t * step as f64).fract() as f32 + from + far * (((t * sf as f64).fract() as f32 + lf) * TAU).sin(), w * gain)
        };
        let n = self.s.len();
        let (mut p, mut w) = at(0);
        for a in (0..n).step_by(16) {
            let (q, x) = at(a + 16);
            let (dp, dw) = ((16.0 * step + (q - p - 16.0 * step + 0.5).rem_euclid(1.0) - 0.5) / 16.0, (x - w) / 16.0);
            let mut u = p.rem_euclid(1.0);
            for s in &mut self.s[a..n.min(a + 16)] {
                let sine = { let z = u * 2.0 - 1.0; let z = -4.0 * z * (1.0 - z.abs()); z * (0.225 * (z.abs() - 1.0) + 1.0) };
                *s += (sine * (1.0 - edge) + if edge > 0.0 { saw(u, step) * edge } else { 0.0 }) * w;
                u += dp;
                if u >= 1.0 { u -= 1.0; }
                w += dw;
            }
            (p, w) = (q, x);
        }
    }
    /// A blade goes by, so many times a second: it opens quickly and shuts slowly (`sharp` how quickly).
    pub fn blades(&mut self, hz: f32, deep: f32, sharp: f32) {
        let step = self.whole(hz);
        for i in 0..self.s.len() {
            let p = (i as f32 * step).fract();
            let g = if p < 0.12 { let u = p / 0.12; u * u * (3.0 - 2.0 * u) } else { (1.0 - (p - 0.12) / 0.88).powf(sharp) };
            self.s[i] *= 1.0 - deep * (1.0 - g);
        }
    }
    /// It is never quite the same: louder and softer as chance has it, about so many times a second.
    pub fn restless(&mut self, hz: f32, deep: f32) {
        let n = self.s.len();
        let k = ((hz * n as f32 / RATE).round() as usize).max(2);
        let v: Vec<f32> = (0..k).map(|_| self.r.f32()).collect();
        for i in 0..n {
            let x = i as f32 * k as f32 / n as f32;
            let (j, u) = (x as usize, x.fract());
            let w = v[j % k] + (v[(j + 1) % k] - v[j % k]) * u * u * (3.0 - 2.0 * u);
            self.s[i] *= 1.0 - deep * w;
        }
    }
    /// All of it through something that rings, once round for nothing and once to be heard.
    pub fn round_through(&mut self, v: &[(f32, f32, f32)], gain: f32) {
        let x = std::mem::take(&mut self.s);
        let n = x.len();
        self.s = vec![0.0; n];
        for (hz, fall, w) in v {
            let r = (-1.0 / (fall * RATE)).exp();
            let w0 = hz * TAU / RATE;
            // (as loud however long it rings)
            let (c1, c2, g) = (2.0 * r * w0.cos(), -r * r, w * gain * 2.0 / (fall * RATE).max(1.0));
            let (mut y1, mut y2, mut x1) = (0.0f32, 0.0f32, 0.0f32);
            for i in n - n.min(16000)..2 * n {
                let u = x[i % n];
                let y = (u - x1) * g + c1 * y1 + c2 * y2;
                (y2, y1, x1) = (y1, y, u);
                if i >= n { self.s[i - n] += y; }
            }
        }
    }

    // ---- the house, and how loud
    /// It stands in the works: what is loud here is answered by the frame, the stairs and the shaft.
    pub fn house(&mut self, wet: f32) {
        let x = self.s.clone();
        for (f, fall, w) in BONES {
            // (as much of it as goes on for long enough to set it going: not every tick)
            self.through(0.0, &x, f, 1.0, &[(1.0, fall, w)], wet * 2.4 / (fall * RATE));
        }
    }
    /// It sits in a case of cast iron, `big` arm's lengths wide; and so much of what one hears is the case.
    pub fn cased(&mut self, big: f32, wet: f32) {
        let x = self.s.clone();
        self.s.iter_mut().for_each(|v| *v *= 1.0 - wet * 0.75);
        for (f, fall, w) in CASE {
            self.through(0.0, &x, f / big, 1.0, &[(1.0, fall, w)], wet * 2.6 / (fall * RATE));
        }
    }
    /// The same for what goes round.
    pub fn cased_round(&mut self, big: f32, wet: f32) {
        let dry = self.s.clone();
        self.round_through(&CASE.map(|c| (c.0 / big, c.1, c.2)), wet * 1.3);
        self.s.iter_mut().zip(&dry).for_each(|(v, d)| *v += d * (1.0 - wet * 0.75));
    }
    /// What goes over the end of a tape that is to go round comes in again at its beginning.
    pub fn folded(mut self, secs: f32) -> Tape {
        let n = ((secs * RATE) as usize).min(self.s.len());
        for i in n..self.s.len() {
            self.s[i % n] += self.s[i];
        }
        self.s.truncate(n);
        self
    }
    /// How loud its loudest fifth of a second is to whoever hears it, in decibels: as those count it who send music over the air.
    pub fn heard(&self) -> f32 {
        // what is high counts for more, and what one only feels for nothing
        let sift = |c: &([f64; 3], [f64; 2]), x: f64, z: &mut [f64; 4]| { let y = c.0[0] * x + c.0[1] * z[0] + c.0[2] * z[1] - c.1[0] * z[2] - c.1[1] * z[3]; *z = [x, z[0], y, z[2]]; y };
        let (mut a, mut b) = ([0.0f64; 4], [0.0f64; 4]);
        let e: Vec<f64> = self.s.iter().map(|x| sift(&CUT, sift(&SHELF, *x as f64, &mut a), &mut b).powi(2)).collect();
        let n = ((RATE * 0.2) as usize).clamp(1, e.len().max(1));
        let mut sum: f64 = e[..n].iter().sum();
        let mut most = sum;
        for i in n..e.len() {
            sum += e[i] - e[i - n];
            most = most.max(sum);
        }
        10.0 * (most / (RATE * 0.2) as f64).max(1e-12).log10() as f32 - 0.691
    }
    /// Hand it over so loud. What would be too much for the tape is bent, not cut.
    pub fn told(mut self, db: f32) -> Vec<i16> {
        self.thin(24.0);
        self.level(db)
    }
    /// What goes on for hours stands aside a little where a voice is, so that whoever talks beside it need not shout.
    pub fn aside(mut self, db: f32) -> Vec<i16> {
        let n = self.s.len();
        let (mut s1, mut s2) = (0.0f32, 0.0f32);
        let (g, q) = ((PI * 1450.0 / RATE).tan(), 1.5);
        let a1 = 1.0 / (1.0 + g * (g + q));
        let mut middle = vec![0.0f32; n];
        for i in n - n.min(4000)..2 * n {
            let c = self.s[i % n] - s2;
            let v1 = a1 * (s1 + g * c);
            let v2 = s2 + g * v1;
            (s1, s2) = (2.0 * v1 - s1, 2.0 * v2 - s2);
            if i >= n { middle[i - n] = v1 * q; }
        }
        self.s.iter_mut().zip(&middle).for_each(|(s, m)| *s -= m * 0.62);
        self.round(db)
    }
    /// The same as [`Tape::told`] for what goes round: nothing may be done to it any more that has a beginning.
    pub fn round(mut self, db: f32) -> Vec<i16> {
        // (what lies under everything one can hear only takes up room)
        let k = 1.0 - (-TAU * 30.0 / RATE).exp();
        for _ in 0..2 {
            let mut a = 0.0;
            for _ in 0..2 {
                for v in &self.s { a += (v - a) * k; }
            }
            for v in &mut self.s { a += (*v - a) * k; *v -= a; }
        }
        self.level(db)
    }
    fn level(self, db: f32) -> Vec<i16> {
        let g = 10f32.powf((db - self.heard()) / 20.0);
        self.s.iter().map(|x| {
            let x = x * g;
            let y = x.abs();
            ((if y <= 0.62 { x } else { x.signum() * (0.62 + 0.34 * ((y - 0.62) / 0.34).tanh()) }) * 32000.0) as i16
        }).collect()
    }
}
/// (Two filters, for this many samples a second.)
const SHELF: ([f64; 3], [f64; 2]) = ([1.502802169531561, -2.385639297666901, 0.9904613166510484], [-1.4854053482058864, 0.593029536721594]);
const CUT: ([f64; 3], [f64; 2]) = ([0.9925587474145375, -1.985117494829075, 0.9925587474145375], [-1.9850896689886433, 0.9851453206695068]);
