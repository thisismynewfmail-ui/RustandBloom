//! What the plant sounds like: the yards where androids are taken to pieces.
//!
//! Nothing here is a tone with an envelope on it. Each of them is made in the order in which it comes about. Something **pushes**: a blow, a slip, a grain, a
//! gust. That is a line of forces along the time it takes. Something **answers**: a plate, a bar, a ring, a hollow shell, each with the places where it rings
//! and how long it goes on there (`Mode`), and those are worked out from what it measures. And both of them stand in a **hall** of brick and steel that
//! has an opinion as well (`Hall`). So a heavy thing is heavy because it is, and no two of them ring in tune.
//!
//! What goes round is made on a strip whose end is its beginning: whatever runs off it comes in again in front, echoes and all. It has no seam because there
//! is nowhere for one to be.
//!
//! Whatever is struck is struck at once, within a fiftieth of a second: a machine says `Heard(0.6, "tear", ..)` and means the moment when it comes off.
//!
//! | What happens | Names |
//! |---|---|
//! | somebody is taken hold of | `reach clamp hydraulic strain screech`, `ratchet hook_on trolley` |
//! | and undone | `driver tear unscrew vertebra wet_pull snip needle` |
//! | looked at, written down | `aperture arc_snap`, `stamp punch print_head tape`, `bead tock pipe_note` |
//! | broken | `press_slam drop_hammer press_groan shell_crack deep_crunch gravel` |
//! | fire, water | `metal_pour quench_hiss steam_burst flare` |
//! | doors, and what falls | `iris hatch shutter creak_lid klaxon`, `drop_in drop_heavy clunk clink scrape` |
//! | wire, rope, chain | `hoist chain_haul wire_run wire_taut wire_twist rope_pull` |
//! | with care | `porcelain wipe scrub`, `button silk laces glass_flip creak_brass brush_stroke drum_fingers` |
//! | the one in the wall | `bone_fan tongue old_breath old_word` |
//! | on and on ([`ONGOING`]) | `winch grinder furnace_roar drum_turn chain_run belt_run jets brushes saw_run hum_coil engine_breath fan_big molten_bubble reel clockwork treadle hangers` |
//! | the place itself, on and on | `plant_deep` from the lowest floor, `plant_well` from a gallery, `plant_front` from the shop, through a wall and a window |
//!
//! Nothing that goes on may be asked for as if it ended: nobody would ever tell it to stop. `winch`, `chain_run` and `reel` have each a short one of their own
//! for that: `hoist`, `chain_haul`, `wire_run`. And for whatever is larger than a person `reach` is a better arm than `servo`, which is a small motor in a small
//! wrist.

use super::{Tape, RATE};
use crate::rng::{hash_str, Rng};
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------------------------------- what answers

/// One of the ways in which a thing rings: how high, how long (seconds until a third of it is left), and how willingly.
#[derive(Clone, Copy, Debug)]
struct Mode(f32, f32, f32);

/// How long a thing goes on at `f`, if it loses `loss` of every swing to whatever it is bolted to. What is low lasts and what is high does not: that is most of
/// what makes steel sound like steel. (What is lowest of all goes into the ground, so nothing lasts for ever.)
fn fall(f: f32, loss: f32) -> f32 {
    (1.0 / (PI * f * (loss + f * 3.0e-7))).min(0.9 / (1.0 + loss * 60.0))
}
/// The same thing, but more willing above `f` (or below, if `up` is less than nought): by `up` for every octave, as a power of two.
fn lean(mut v: Vec<Mode>, f: f32, up: f32) -> Vec<Mode> {
    for m in &mut v {
        m.2 *= (m.0 / f).powf(up);
    }
    v
}
/// What gives a little while it is pulled, so many times a second if one let go of it; it goes with whatever is rubbed.
fn spring(hz: f32, much: f32) -> Mode {
    Mode(hz, 1.6 / hz, much)
}
/// Two things that are one.
fn with(mut a: Vec<Mode>, b: impl IntoIterator<Item = Mode>) -> Vec<Mode> {
    a.extend(b);
    a
}
fn side(r: &mut Rng) -> f32 {
    if r.chance(0.5) { 1.0 } else { -1.0 }
}

// ---------------------------------------------------------------------------------------- where it is heard

/// So many metres from wall to wall; how long it goes on there, low and high, in seconds until there is nothing left; how much of it one hears; and how much of the
/// steel that hangs in it hums along.
#[derive(Clone, Copy)]
struct Hall {
    size: f32,
    low: f32,
    high: f32,
    wet: f32,
    hum: f32,
}
/// Close by, inside the machine that does it.
const NEAR: Hall = Hall { size: 3.2, low: 0.60, high: 0.30, wet: 0.16, hum: 0.0 };
/// On one of the floors.
const FLOOR: Hall = Hall { size: 7.0, low: 1.5, high: 0.65, wet: 0.26, hum: 0.08 };
/// All the way down.
const WELL: Hall = Hall { size: 13.0, low: 3.0, high: 0.95, wet: 0.42, hum: 0.14 };

// ---------------------------------------------------------------------------------------- the way it goes

/// From nothing to all of it in `up` seconds, and then down by a third every `down`.
fn puff(up: f32, down: f32) -> impl Fn(f32) -> f32 {
    move |t| if t < up { t / up } else { (-(t - up) / down).exp() }
}
/// Along the way from `a` to `b`, which it reaches after `secs`.
fn glide(a: f32, b: f32, secs: f32) -> impl Fn(f32) -> f32 {
    move |t| a * (b / a).powf((t / secs).clamp(0.0, 1.0))
}
/// Nought before `a`, one after `b`, and no corner anywhere between.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// There from `a` to `b`, with `soft` seconds to come and to go.
fn during(t: f32, a: f32, b: f32, soft: f32) -> f32 {
    ramp(t, a, a + soft) * (1.0 - ramp(t, b - soft, b))
}
/// Up and down again once, on the way from nought to `long`.
fn arch(t: f32, long: f32) -> f32 {
    (t / long * PI).sin().max(0.0)
}

/// A line that wanders between -1 and 1 and is never twice the same.
struct Wander(Vec<f32>, f32);
impl Wander {
    fn at(&self, t: f32) -> f32 {
        let (n, x) = (self.0.len(), t * self.1);
        let (i, k) = (x.floor(), x - x.floor());
        let i = i.max(0.0) as usize;
        let (a, b) = (self.0[i % n], self.0[(i + 1) % n]);
        a + (b - a) * k * k * (3.0 - 2.0 * k)
    }
}

/// A sieve that stays where it is told, however fast it is moved: two memories.
#[derive(Clone, Copy, Default)]
struct Sieve(f32, f32);
impl Sieve {
    /// What gets through, and what is left under it: (middle, low). `g` from `pitch`, `k` how blunt it is.
    #[inline(always)]
    fn go(&mut self, x: f32, g: f32, k: f32) -> (f32, f32) {
        let v = (x - self.1) * g + self.0;
        let mid = v / (1.0 + g * (g + k));
        let low = self.1 + g * mid;
        self.0 = gone(2.0 * mid - self.0);
        self.1 = gone(2.0 * low - self.1);
        (mid, low)
    }
}
fn pitch(f: f32) -> f32 {
    (PI * (f / RATE).min(0.49)).tan()
}
/// What is as good as nothing is nothing. (A processor takes a hundred times as long over numbers that have all but died away.)
#[inline(always)]
fn gone(x: f32) -> f32 {
    (x + 1.0e-9) - 1.0e-9
}

// ---------------------------------------------------------------------------------------- the strip

/// A strip to work on: sound, or the forces that are going to make some.
#[derive(Clone)]
struct Strip {
    s: Vec<f32>,
    r: Rng,
    /// its end is its beginning
    round: bool,
}

impl Strip {
    fn new(secs: f32, seed: u64) -> Strip {
        Strip { s: vec![0.0; (secs * RATE) as usize], r: Rng::new(seed), round: false }
    }
    fn endless(secs: f32, seed: u64) -> Strip {
        Strip { round: true, ..Strip::new(secs, seed) }
    }
    /// Another as long as this one, with nothing on it.
    fn blank(&mut self) -> Strip {
        Strip { s: vec![0.0; self.s.len()], r: Rng::new(self.r.next_u64()), round: self.round }
    }
    fn secs(&self) -> f32 {
        self.s.len() as f32 / RATE
    }
    /// A line that wanders, so many turns a second; round a strip that goes round it comes back to where it was.
    fn wander(&mut self, hz: f32) -> Wander {
        let s = self.secs();
        let n = ((hz * s).round() as usize).max(2);
        Wander((0..n + 1 - self.round as usize).map(|_| self.r.range(-1.0, 1.0)).collect(), n as f32 / s)
    }
    #[inline(always)]
    fn add(&mut self, i: usize, v: f32) {
        let n = self.s.len();
        if self.round {
            self.s[i % n] += v;
        } else if i < n {
            self.s[i] += v;
        }
    }
    /// Lay another over it, so much louder or softer.
    fn lay(&mut self, o: &Strip, at: f32, gain: f32) {
        let a = (at * RATE) as usize;
        for (i, v) in o.s.iter().enumerate() {
            self.add(a + i, v * gain);
        }
    }
    /// The loudest moment of it.
    fn top(&self) -> f32 {
        self.s.iter().fold(1e-9f32, |m, v| m.max(v.abs()))
    }
    /// Lay another over it that is `loud` at its loudest, whatever it was before.
    fn mix(&mut self, o: &Strip, loud: f32) {
        self.lay(o, 0.0, loud / o.top());
    }
    /// Louder and softer, by the time.
    fn swell(&mut self, f: impl Fn(f32) -> f32) -> &mut Self {
        for (i, v) in self.s.iter_mut().enumerate() {
            *v *= f(i as f32 / RATE);
        }
        self
    }
    /// How far one has to go along it, to have been round once before it counts.
    fn laps(&self, warm: f32) -> std::ops::Range<usize> {
        let n = self.s.len();
        if self.round { n - ((warm * RATE) as usize).min(n)..2 * n } else { 0..n }
    }

    // ---- things
    /// A plate of steel, so wide, so high and so thick, in metres. (Its partials crowd: one every so many hertz, all the way up. Nothing about them is in tune.)
    fn plate(&mut self, a: f32, b: f32, thick: f32, loss: f32, top: f32) -> Vec<Mode> {
        let r = &mut self.r;
        let (x, y) = (r.range(0.13, 0.87) * PI, r.range(0.13, 0.87) * PI);
        let mut v = vec![];
        for m in 1..60 {
            for n in 1..60 {
                let f = 2400.0 * thick * ((m as f32 / a).powi(2) + (n as f32 / b).powi(2)) * r.range(0.965, 1.035);
                if f > top {
                    break;
                }
                // (struck in one place and heard from another: some of them answer and some hardly do)
                let w = (m as f32 * x).sin() * (n as f32 * y).sin() * r.range(0.5, 1.0);
                v.push(Mode(f, fall(f, loss * r.range(0.6, 1.7)), w));
            }
        }
        // those of them one would hear
        v.sort_by(|a, b| (b.2.abs() * b.1.sqrt()).total_cmp(&(a.2.abs() * a.1.sqrt())));
        v.truncate(104);
        v
    }
    fn some<'a>(&mut self, f: f32, loss: f32, top: f32, v: impl Iterator<Item = &'a (f32, f32)>) -> Vec<Mode> {
        let r = &mut self.r;
        let mut one = |k: f32, w: f32| {
            let f = f * k * r.range(0.985, 1.015);
            Mode(f, fall(f, loss * r.range(0.7, 1.5)), w * r.range(0.45, 1.0) * side(r))
        };
        v.map(|(k, w)| one(*k, *w)).filter(|m| m.0 < top).collect()
    }
    /// A bar that is free at both ends: bent, and between that twisted.
    fn bar(&mut self, f: f32, loss: f32, top: f32) -> Vec<Mode> {
        let bent = [1.0, 2.757, 5.404, 8.933, 13.34, 18.64, 24.81, 31.87].map(|k| (k, 1.0));
        let twist = [2.13, 4.31, 6.37, 10.7].map(|k| (k, 0.45));
        self.some(f, loss, top, bent.iter().chain(&twist))
    }
    /// A ring, a cuff, a link, a drum: what is round rings in pairs that are not quite alike, and beats.
    fn hoop(&mut self, f: f32, loss: f32, top: f32) -> Vec<Mode> {
        let v = [1.0, 2.828, 5.423, 8.771, 12.87, 17.71, 23.3].map(|k| [(k, 1.0), (k * 1.013, 0.7)]).concat();
        self.some(f, loss, top, v.iter())
    }
    /// Anything that has no shape one could give a number to: a casing, a frame, a chest. So many places where it rings, anywhere between `lo` and `hi`.
    fn lump(&mut self, lo: f32, hi: f32, n: usize, loss: f32) -> Vec<Mode> {
        let r = &mut self.r;
        // (one in every step of the way, so that there is neither a hole in it nor a chord)
        (0..n)
            .map(|i| {
                let f = lo * (hi / lo).powf((i as f32 + r.f32()) / n as f32);
                Mode(f, fall(f, loss * r.range(0.7, 1.6)), r.range(0.35, 1.0) * side(r))
            })
            .collect()
    }
    /// What somebody is made of: shell, moulded, as thick as a finger, and hollow behind.
    fn shell(&mut self, lo: f32, hi: f32, n: usize) -> Vec<Mode> {
        self.lump(lo, hi, n, 0.055)
    }

    // ---- what pushes
    /// A blow: for how long the two touch, in thousandths of a second (steel on steel a tenth, somebody's back five), and how much there is behind it. The
    /// shorter it is, the higher it reaches.
    fn blow(&mut self, at: f32, touch: f32, gain: f32) {
        let n = (touch * 0.001 * RATE).max(1.6);
        let a = at.max(0.0) * RATE;
        let mut i = a.ceil();
        while i < a + n {
            let k = ((i - a) / n * TAU).cos();
            self.add(i as usize, (1.0 - k) * gain * 8.0 / n);
            i += 1.0;
        }
    }
    /// It comes down, and jumps, and comes down again, sooner every time.
    fn bounces(&mut self, at: f32, first: f32, keeps: f32, touch: f32, gain: f32) {
        let (mut t, mut d, mut g) = (at, first, gain);
        while d > 0.004 && g > gain * 0.01 {
            let (k, q) = (self.r.range(0.6, 1.2), self.r.range(0.8, 1.3));
            self.blow(t, touch * q, g * k);
            t += d * self.r.range(0.88, 1.12);
            d *= keeps;
            g *= keeps * self.r.range(0.75, 1.05);
        }
    }
    /// Something sticks, and slips, and sticks: so many times a second along the way (`rate`), never quite in step, and the longer it has stuck the harder it lets go.
    fn slips(&mut self, at: f32, secs: f32, rate: impl Fn(f32) -> f32, odd: f32, touch: f32, gain: impl Fn(f32) -> f32) {
        let mut t = 0.0;
        while t < secs {
            let hz = rate(t).max(0.5);
            let wait = (1.0 + self.r.gauss() * odd).clamp(0.15, 3.0);
            let (w, q) = (wait.sqrt() * gain(t), self.r.range(0.7, 1.5));
            self.blow(at + t, touch * q, w);
            t += wait / hz;
        }
    }
    /// So many small things, most of them small and a few of them not; `how` is how likely they are at that time, 0 .. 1.
    fn grains(&mut self, at: f32, secs: f32, n: usize, touch: (f32, f32), gain: f32, how: impl Fn(f32) -> f32) {
        for _ in 0..n {
            let t = self.r.f32() * secs;
            if self.r.f32() > how(t) {
                continue;
            }
            // (there are always a great many more small ones than large)
            let size = self.r.f32().powi(3);
            let d = touch.0 + (touch.1 - touch.0) * size;
            let s = side(&mut self.r);
            self.blow(at + t, d, gain * (0.12 + size) * s);
        }
    }
    /// Rough against rough: noise, as loud as `how` says.
    fn grit(&mut self, at: f32, secs: f32, gain: f32, how: impl Fn(f32) -> f32) {
        let a = (at * RATE) as usize;
        for i in 0..(secs * RATE) as usize {
            let v = self.r.range(-1.0, 1.0) * gain * how(i as f32 / RATE);
            self.add(a + i, v);
        }
    }

    // ---- what comes of it
    /// What a thing says when it is pushed like this.
    fn on(&self, body: &[Mode]) -> Strip {
        let n = self.s.len();
        let mut o = Strip { s: vec![0.0; n], r: self.r.clone(), round: self.round };
        let last = if self.round { usize::MAX } else { self.s.iter().rposition(|v| *v != 0.0).unwrap_or(0) };
        let slow = body.iter().map(|m| m.1).fold(0.0f32, f32::max);
        for m in body.chunks(8) {
            let (mut c, mut s, mut w, mut x, mut y) = ([0.0f32; 8], [0.0f32; 8], [0.0f32; 8], [0.0f32; 8], [0.0f32; 8]);
            for (k, m) in m.iter().enumerate() {
                let keep = (-1.0 / (m.1 * RATE)).exp();
                let (sn, cs) = (m.0.min(RATE * 0.47) * TAU / RATE).sin_cos();
                (c[k], s[k], w[k]) = (cs * keep, sn * keep, m.2);
            }
            for i in o.laps(slow * 7.0) {
                let p = self.s[i % n];
                let mut sum = 0.0;
                for k in 0..8 {
                    let q = x[k] * c[k] - y[k] * s[k] + p * w[k];
                    y[k] = x[k] * s[k] + y[k] * c[k];
                    x[k] = q;
                    sum += q;
                }
                if !self.round {
                    o.s[i] += sum;
                } else if i >= n {
                    o.s[i - n] += sum;
                }
                if i % 256 == 0 {
                    x = x.map(gone);
                    y = y.map(gone);
                    if i > last && x.iter().chain(&y).all(|v| v.abs() < 1e-7) {
                        break;
                    }
                }
            }
        }
        o
    }
    /// One blow on one thing, as loud as that.
    fn hit(&mut self, at: f32, touch: f32, body: &[Mode], loud: f32) {
        let mut f = self.blank();
        f.blow(at, touch, 1.0);
        self.mix(&f.on(body), loud);
    }
    /// One thing is drawn over another and neither is greased: `speed` in metres a second, and `grip` how hard it is held (what the grip could make of its speed in a second), both
    /// by the time. It sticks until it is torn loose, and slides, and sticks again; how often, and on which of its notes the body answers, it finds out by itself. What gives
    /// slowly in `body`, under thirty hertz, is what it is pulled by: that is felt and not heard. `bend` is how high all of it lies at the moment, for the place where the two
    /// touch is never the same for long.
    #[allow(clippy::too_many_arguments)]
    fn rub(&mut self, at: f32, secs: f32, body: &[Mode], rough: f32, speed: impl Fn(f32) -> f32, grip: impl Fn(f32) -> f32, bend: impl Fn(f32) -> f32) {
        let whole = body.iter().map(|m| m.2 * m.2).sum::<f32>().sqrt().max(1e-9);
        let mut z: Vec<[f32; 6]> = body.iter().map(|m| [0.0, 0.0, m.2 / whole, 0.0, 0.0, (m.0 / 50.0).powi(4).min(1.0)]).collect();
        // (it holds fast better than it holds while it slides: all of it comes from that)
        const SLIDING: f32 = 0.35;
        const STILL: f32 = 0.0006;
        const SLOW: f32 = 0.045;
        let (mut u, mut grit, mut go, mut hold) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let a = (at * RATE) as usize;
        // (what has been rubbed rings for a while when one has let go of it)
        let (all, rest) = ((secs * RATE) as usize, (0.3 * RATE) as usize);
        for i in 0..all + rest {
            if i % 32 == 0 {
                let t = (i as f32 / RATE).min(secs);
                (go, hold) = (speed(t), grip(t).max(0.0) / RATE);
                let b = bend(t);
                for (z, m) in z.iter_mut().zip(body) {
                    let k = (-1.0 / (m.1 * RATE)).exp();
                    let (s, c) = ((m.0 * b).min(RATE * 0.45) * TAU / RATE).sin_cos();
                    (z[0], z[1]) = (c * k, s * k);
                }
            }
            if i >= all {
                let left = (all + rest - i) as f32 / rest as f32;
                let mut o = 0.0;
                for m in &mut z {
                    (m[3], m[4]) = (m[3] * m[0] - m[4] * m[1], m[3] * m[1] + m[4] * m[0]);
                    o += m[3] * m[5];
                }
                self.add(a + i, o * left);
                continue;
            }
            // (no surface is even: the grip goes up and down as it passes)
            grit += (self.r.range(-1.0, 1.0) - grit) * 0.3;
            let f = hold * (1.0 + rough * grit * 2.5).max(0.0);
            let mut free = 0.0;
            for m in &mut z {
                let q = m[3] * m[0] - m[4] * m[1];
                m[4] = m[3] * m[1] + m[4] * m[0];
                m[3] = q;
                free += m[2] * q;
            }
            let want = go - free;
            // how fast they slide past each other, so that the grip is what it is at that speed
            for _ in 0..6 {
                let (n, e) = (u.abs() + STILL, (1.0 - SLIDING) * (-u.abs() / SLOW).exp());
                let g = u + f * u / n * (SLIDING + e) - want;
                let d = 1.0 + f * (STILL / (n * n) * (SLIDING + e) - u.abs() / n * e / SLOW);
                u -= g / d.max(0.3);
            }
            let pull = want - u;
            let mut o = 0.0;
            for m in &mut z {
                m[3] += m[2] * pull;
                o += m[3] * m[5];
            }
            self.add(a + i, o);
        }
    }
    /// Only what lies about `f` (it may move); `blunt` 0.1 whistles, 1 is a breath, 2 is nearly everything.
    fn about(&mut self, blunt: f32, f: impl Fn(f32) -> f32) -> &mut Self {
        let (n, mut m, mut g) = (self.s.len(), Sieve::default(), 0.0);
        let old = self.s.clone();
        for i in self.laps(0.3) {
            if i % 16 == 0 || g == 0.0 {
                g = pitch(f((i % n) as f32 / RATE));
            }
            let (mid, _) = m.go(old[i % n], g, blunt);
            self.s[i % n] = mid * blunt.sqrt();
        }
        self
    }
    /// Only what lies under `f`.
    fn under(&mut self, f: f32) -> &mut Self {
        let (n, mut m, g) = (self.s.len(), Sieve::default(), pitch(f));
        let old = self.s.clone();
        for i in self.laps(0.3) {
            self.s[i % n] = m.go(old[i % n], g, 1.414).1;
        }
        self
    }
    /// Only what lies over it.
    fn over(&mut self, f: f32) -> &mut Self {
        let (n, mut m, g) = (self.s.len(), Sieve::default(), pitch(f));
        let old = self.s.clone();
        for i in self.laps(0.5) {
            let x = old[i % n];
            let (mid, low) = m.go(x, g, 1.414);
            self.s[i % n] = x - low - 1.414 * mid;
        }
        self
    }
    /// More of what lies over `f`: so many times as much again.
    fn sharp(&mut self, f: f32, more: f32) -> &mut Self {
        let (n, mut low, k) = (self.s.len(), 0.0f32, 1.0 - (-TAU * f / RATE).exp());
        let old = self.s.clone();
        for i in self.laps(0.2) {
            let x = old[i % n];
            low += (x - low) * k;
            self.s[i % n] = x + (x - low) * more;
        }
        self
    }
    /// Air, steam, sparks: whatever has no body at all. About `f`, as loud as `how` says, both by the seconds since it began. It is never quite even: what is
    /// torn comes in shreds.
    fn air(&mut self, at: f32, secs: f32, blunt: f32, f: impl Fn(f32) -> f32, how: impl Fn(f32) -> f32) {
        let mut b = Strip::new(secs, self.r.next_u64());
        let (w, u) = (b.wander(13.0), b.wander(47.0));
        b.grit(0.0, secs, 1.0, |t| (1.0 + 0.28 * w.at(t) + 0.22 * u.at(t)) * 1.7);
        b.about(blunt, f);
        b.swell(how);
        self.lay(&b, at, 1.0);
    }
    /// What one feels of it: from `f0` toward `f1` in about `drop` seconds, and gone by a third every `fall`. It is no note. Whatever is struck hard enough to be felt
    /// gives in several ways at once, and each of them lies a little apart from where it ought to; and there is earth in it.
    fn thump(&mut self, at: f32, f0: f32, f1: f32, drop: f32, fall: f32, gain: f32) {
        let a = (at * RATE) as usize;
        // (half of the way down is enough: all of it, and it is a drum)
        let far = (f0 / f1).sqrt();
        let (keep, n) = ((-1.0 / (drop * RATE)).exp(), (fall * 8.0 * RATE) as usize);
        for (k, w) in [(1.0, 0.74), (1.59, 0.42), (2.14, 0.26), (2.65, 0.20), (3.50, 0.10)] {
            let k = k * self.r.range(0.94, 1.06);
            let (mut p, mut bend, mut e, down) = (0.0f32, 1.0f32, gain * w, (-k / (fall * RATE)).exp());
            for i in 0..n {
                p += f1 * k * (1.0 + (far - 1.0) * bend) / RATE;
                bend *= keep;
                e *= down;
                self.add(a + i, (p.fract() * TAU).sin() * e * (i as f32 * 0.03).min(1.0));
            }
        }
        let mut b = Strip::new(fall * 6.0, self.r.next_u64());
        b.grit(0.0, fall * 6.0, 1.0, |t| (t / 0.004).min(1.0) * (-t / (fall * 0.8)).exp());
        b.about(0.9, |_| f1 * 1.5);
        self.lay(&b, at, gain * 0.42 / b.top());
    }
    /// A bubble that comes up and bursts, or a drop that goes in: it rings as high as it is small, and a little higher as it goes.
    fn bubble(&mut self, at: f32, f: f32, up: f32, fall: f32, gain: f32) {
        let a = (at * RATE) as usize;
        let (mut p, mut e, down) = (0.0f32, gain, (-1.0 / (fall * RATE)).exp());
        for i in 0..(fall * 7.0 * RATE) as usize {
            p += f * (1.0 + up * (i as f32 / RATE / fall).min(3.0)) / RATE;
            e *= down;
            self.add(a + i, (p.fract() * TAU).sin() * e * (i as f32 * f / RATE * 1.5).min(1.0));
        }
    }

    /// A throat, of whatever size: cords that beat `high` times a second, and the more it is `torn` the less evenly; so much breath between them (0 .. 1); and three
    /// places in the mouth where it rings.
    #[allow(clippy::too_many_arguments)]
    fn throat(&mut self, at: f32, secs: f32, high: impl Fn(f32) -> f32, loud: impl Fn(f32) -> f32, breath: f32, torn: f32, mouth: impl Fn(f32) -> [f32; 3]) {
        let a = (at * RATE) as usize;
        let (mut p, mut odd, mut beat, mut hz, mut g) = (self.r.f32(), 1.0f32, 1.0f32, 100.0f32, 0.0f32);
        let (mut st, mut co) = ([[0.0f32; 2]; 3], [[0.0f32; 3]; 3]);
        for i in 0..(secs * RATE) as usize {
            if i % 32 == 0 {
                let t = i as f32 / RATE;
                (hz, g) = (high(t), loud(t));
                for (c, f) in co.iter_mut().zip(mouth(t)) {
                    let wide = 45.0 + f * 0.09;
                    let low = -(-TAU * wide / RATE).exp();
                    let mid = 2.0 * (-PI * wide / RATE).exp() * (TAU * f / RATE).cos();
                    *c = [1.0 - mid - low, mid, low];
                }
            }
            p += hz * odd / RATE;
            if p >= 1.0 {
                p -= 1.0;
                odd = 1.0 + self.r.range(-0.07, 0.07) * torn;
                beat = 1.0 - self.r.f32() * 0.6 * torn;
            }
            // (they open slowly, and fall shut)
            let cord = if p < 0.42 { (p / 0.42 * PI).sin() } else if p < 0.58 { -2.6 * ((p - 0.42) / 0.16 * PI).sin() } else { 0.0 };
            let open = if p < 0.58 { 1.0 } else { 0.35 };
            let mut o = cord * beat * (1.0 - breath) + self.r.range(-1.0, 1.0) * breath * open * beat;
            for (c, s) in co.iter().zip(&mut st) {
                let y = c[0] * o + c[1] * s[0] + c[2] * s[1];
                *s = [y, s[0]];
                o = y;
            }
            self.add(a + i, o * g);
        }
    }

    // ---- what goes on, all the way round
    /// Air that does not stop.
    fn haze(&mut self, blunt: f32, f: impl Fn(f32) -> f32, how: impl Fn(f32) -> f32) {
        let mut b = self.blank();
        let (w, u, secs) = (b.wander(13.0), b.wander(47.0), b.secs());
        b.grit(0.0, secs, 1.0, |t| (1.0 + 0.28 * w.at(t) + 0.22 * u.at(t)) * 1.7);
        b.about(blunt, f);
        b.swell(how);
        self.lay(&b, 0.0, 1.0);
    }
    /// Teeth, links, slats: `rate` of them a second, each a little early or late (`odd`), and a whole number of them, so that the last is as far from the first as from the one
    /// before it. `gain` by the time, and by which of them it is.
    fn cogs(&mut self, rate: impl Fn(f32) -> f32, odd: f32, touch: f32, gain: impl Fn(f32, usize) -> f32) {
        const STEP: f32 = 0.001;
        let n = (self.secs() / STEP) as usize;
        let all: f32 = (0..n).map(|i| rate(i as f32 * STEP) * STEP).sum();
        let k = all.round().max(1.0) / all.max(1e-6);
        // (from half way between two of them, or the last might be lost at the seam to a hair's breadth)
        let (mut p, mut j) = (0.5f32, 0usize);
        for i in 0..n {
            let t = i as f32 * STEP;
            let d = rate(t) * STEP * k;
            p += d;
            while p >= 1.0 {
                p -= 1.0;
                let x = t + STEP * (1.0 - p / d.max(1e-6)) + self.r.gauss().clamp(-2.5, 2.5) * odd / rate(t).max(0.5);
                let (g, q) = (gain(t, j), self.r.range(0.7, 1.5));
                self.blow(if x < 0.0 { x + self.secs() } else { x }, touch * q, g);
                j += 1;
            }
        }
    }
    /// Lay over it something that begins at `at` and is made by itself, as long as it needs: a moment of something, in the middle of what goes on.
    fn once(&mut self, at: f32, secs: f32, loud: f32, f: impl FnOnce(&mut Strip)) {
        let mut o = Strip::new(secs, self.r.next_u64());
        f(&mut o);
        let k = loud / o.top();
        self.lay(&o, at, k);
    }

    // ---- the room
    fn hall(&mut self, h: Hall) -> &mut Self {
        let n = self.s.len();
        let dry = self.s.clone();
        if h.hum > 0.0 {
            // whatever hangs there answers: girders, sheets, chain, hooks. (Weighed by how long it takes to get them going, or they would drown all the rest)
            let steel: Vec<Mode> = self.lump(210.0, 2600.0, 40, 0.0065).into_iter().map(|m| Mode(m.0, m.1, m.2 / (m.1 * RATE).sqrt())).collect();
            let o = self.on(&steel);
            self.lay(&o, 0.0, h.hum);
        }
        const LINES: usize = 12;
        let part = [0.41, 0.50, 0.59, 0.70, 0.81, 0.95, 1.07, 1.22, 1.39, 1.58, 1.81, 2.06];
        let mut line: Vec<Vec<f32>> = part.iter().map(|p| vec![0.0; ((p * h.size / 343.0 * RATE * self.r.range(0.97, 1.03)) as usize) | 1]).collect();
        let (mut keep, mut soft, mut last) = ([0.0f32; LINES], [0.0f32; LINES], [0.0f32; LINES]);
        for (k, l) in line.iter().enumerate() {
            let d = l.len() as f32 / RATE;
            let (a, b) = (10f32.powf(-3.0 * d / h.low), 10f32.powf(-3.0 * d / h.high));
            soft[k] = (a - b) / (a + b);
            keep[k] = a * (1.0 - soft[k]);
        }
        // the first of it comes off the nearest walls, one by one
        let first: Vec<(usize, f32)> = (0..9).map(|i| { let k = 0.16 + 0.13 * i as f32 + self.r.range(0.0, 0.1); ((k * h.size / 343.0 * RATE) as usize, side(&mut self.r) * 0.5 / (1.0 + 1.5 * k)) }).collect();
        // (and where it goes all the way up, it comes back from up there as well: late, and with nothing left of its edge)
        let above: Vec<(usize, f32)> = if h.size > 10.0 { [(0.218, 0.34), (0.402, 0.20)].map(|(d, g)| ((d * RATE * self.r.range(0.96, 1.04)) as usize, g)).to_vec() } else { vec![] };
        let (mut dull, soften, mut deep) = (0.0f32, 1.0 - (-TAU * 5200.0 / RATE).exp(), 0.0f32);
        for i in self.laps(h.low.min(6.0)) {
            let x = dry[i % n];
            let (mut sum, mut o, mut y) = (0.0, 0.0, [0.0f32; LINES]);
            for k in 0..LINES {
                let l = &line[k];
                last[k] = gone(l[i % l.len()] * keep[k] + last[k] * soft[k]);
                y[k] = last[k];
                sum += y[k];
                o += if k % 2 == 0 { y[k] } else { -y[k] };
            }
            sum *= 2.0 / LINES as f32;
            let back = |v: &[(usize, f32)]| v.iter().map(|(d, g)| if self.round { dry[(i + n - d % n) % n] * g } else if i >= *d { dry[i - d] * g } else { 0.0 }).sum::<f32>();
            deep += (back(&above) - deep) * 0.16;
            dull += (back(&first) + deep - dull) * soften;
            for k in 0..LINES {
                let l = &mut line[k];
                let m = l.len();
                l[i % m] = y[k] - sum + dull * 0.55 + if k % 3 == 0 { x * 0.4 } else { 0.0 };
            }
            let wet = (dull + o * 0.42) * h.wet;
            if !self.round {
                self.s[i] += wet;
            } else if i >= n {
                self.s[i - n] += wet;
            }
        }
        self
    }

    // ---- the end of it
    /// Louder than the tape can take, `k` times over: its top is pressed flat, and what lay under it comes up.
    fn press(&mut self, k: f32) -> &mut Self {
        let m = self.top();
        for v in &mut self.s {
            *v = (*v / m * k).tanh();
        }
        self
    }
    /// Nothing under what a loudspeaker can do; gone by the end; and over to whoever plays it. `peak` as for everything else.
    fn done(mut self, peak: f32) -> Vec<i16> {
        self.over(22.0);
        if !self.round {
            let n = self.s.len();
            let m = (n / 5).min((0.35 * RATE) as usize).max(1);
            for i in 0..m {
                self.s[n - 1 - i] *= (i as f32 / m as f32).powi(2);
            }
        }
        Tape { s: self.s, r: self.r }.done(peak)
    }
}

// ---------------------------------------------------------------------------------------- once

/// Whatever is over again after a moment, as in the table above.
pub const ONCE: &[&str] = &[
    "clamp", "reach", "hydraulic", "strain", "screech", "ratchet", "hook_on", "trolley", "driver", "tear", "unscrew", "vertebra", "wet_pull", "snip", "needle", "aperture", "arc_snap", "stamp", "punch", "print_head", "tape", "bead", "tock",
    "pipe_note", "press_slam", "drop_hammer", "press_groan", "shell_crack", "deep_crunch", "gravel", "metal_pour", "quench_hiss", "steam_burst", "flare", "iris", "hatch", "shutter", "creak_lid", "klaxon", "drop_in", "drop_heavy",
    "clunk", "clink", "scrape", "hoist", "chain_haul", "wire_run", "wire_taut", "wire_twist", "rope_pull", "porcelain", "wipe", "scrub", "button", "silk", "laces", "glass_flip", "creak_brass", "brush_stroke", "drum_fingers",
    "bone_fan", "tongue", "old_breath", "old_word",
];

/// A sound of the plant, if it is one. `take` gives each playing its own accidents: as it was made, so it was struck.
pub fn make(name: &str, take: u32) -> Option<Vec<i16>> {
    let seed = hash_str(0, name) ^ (take as u64) << 40;
    let mut g = Rng::new(seed ^ 0xF0);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Strip::new(s, seed);
    Some(match name {
        // ---- being held
        // it meets, and then it catches: twice, or three times
        "clamp" => {
            let mut a = t(0.80);
            let at = v(0.014, 0.020);
            let (arm, whom) = (lean(a.lump(150.0, 2600.0, 28, 0.036), 600.0, -0.3), a.shell(170.0, 1100.0, 9));
            let (hoop, jaw, pawl) = (a.hoop(v(1350.0, 1800.0), 0.012, 9800.0), a.lump(900.0, 7200.0, 12, 0.02), a.lump(1500.0, 9000.0, 14, 0.016));
            let mut f = a.blank();
            f.blow(at, 0.12, 1.0);
            f.blow(at + v(0.002, 0.006), 0.10, 0.6);
            a.mix(&f.on(&with(hoop, jaw)), 0.72);
            a.hit(at + 0.0004, 0.7, &arm, 0.62);
            a.hit(at + 0.001, 1.6, &whom, 0.36);
            a.thump(at, 150.0, 78.0, 0.02, 0.035, 0.42);
            // the pawl, and it does not go back again
            let (mut f, mut x) = (a.blank(), at + v(0.030, 0.045));
            for i in 0..2 + take % 2 {
                f.blow(x, 0.07, 1.0 - 0.2 * i as f32);
                f.blow(x + 0.0016, 0.05, 0.4);
                x += v(0.016, 0.026);
            }
            a.mix(&f.on(&pawl), 0.42);
            a.mix(&f.on(&arm), 0.12);
            a.press(1.3);
            a.hall(FLOOR);
            a.done(0.72)
        }
        // a valve, and all the oil at once; then the ram sinks, and sits
        "hydraulic" => {
            let mut a = t(1.5);
            let (block, pipe) = (a.lump(700.0, 7000.0, 16, 0.02), lean(a.lump(85.0, 1500.0, 18, 0.03), 200.0, -0.4));
            let mut f = a.blank();
            f.blow(0.010, 0.10, 1.0);
            f.blow(0.016, 0.08, 0.5);
            a.mix(&f.on(&block), 0.42);
            let mut f = a.blank();
            f.blow(0.012, 2.4, 1.0);
            f.blow(0.012 + v(0.045, 0.060), 3.0, -0.5);
            f.blow(0.012 + v(0.095, 0.120), 3.5, 0.25);
            a.mix(&f.on(&pipe), 0.55);
            a.thump(0.012, 120.0, 54.0, 0.03, 0.07, 0.6);
            a.air(0.012, 1.2, 1.5, glide(v(4200.0, 5200.0), v(1000.0, 1300.0), 0.55), puff(0.005, 0.15));
            a.air(0.014, 1.2, 0.8, glide(900.0, 330.0, 0.5), puff(0.02, 0.17));
            // and the seals, which are dry
            let mut q = a.blank();
            let ram = with(a.lump(95.0, 1600.0, 18, 0.03), [spring(19.0, 2.5)]);
            q.rub(0.10, 0.70, &ram, 0.3, glide(0.34, 0.05, 0.6), |t| 260.0 * during(t, 0.0, 0.70, 0.12), |_| 1.0);
            q.sharp(500.0, 1.5);
            a.mix(&q, 0.20);
            a.hit(v(0.78, 0.90), 2.0, &pipe, 0.16);
            a.hall(FLOOR);
            a.done(0.6)
        }
        // an arm of steel goes somewhere. It takes a moment to get going, and it is heavy when it arrives
        "reach" => {
            let mut a = t(1.15);
            let long = v(0.50, 0.66);
            let (catch, case, bone) = (a.lump(900.0, 6400.0, 12, 0.03), a.lump(150.0, 3400.0, 28, 0.045), a.lump(74.0, 900.0, 16, 0.08));
            let w = a.wander(11.0);
            let go = |t: f32| ramp(t, 0.0, 0.10) * (1.0 - ramp(t, long - 0.16, long));
            a.hit(0.005, 0.10, &catch, 0.13);
            // teeth on teeth, none of them quite like the next: it growls, it does not whistle
            let mut f = a.blank();
            f.slips(0.008, long, |t| 46.0 + 150.0 * go(t) * (1.0 + 0.10 * w.at(t)), 0.16, 0.42, |t| (0.15 + go(t)) * (0.8 + 0.25 * w.at(t + 0.2)));
            a.mix(&f.on(&case), 0.42);
            f.under(420.0);
            a.mix(&f.on(&bone), 0.34);
            // and what pushes it
            a.air(0.006, long + 0.05, 1.2, |t| 620.0 + 900.0 * go(t), |t| 0.10 * go(t) * (0.8 + 0.2 * w.at(t + 0.5)));
            a.air(0.006, long + 0.05, 1.6, |_| 3400.0, |t| 0.030 * go(t));
            let mut f = a.blank();
            f.blow(long, 1.6, 1.0);
            f.blow(long + v(0.05, 0.08), 1.8, 0.35);
            a.mix(&f.on(&bone), 0.34);
            a.thump(long, 96.0, 52.0, 0.02, 0.045, 0.20);
            a.hall(Hall { wet: 0.20, ..FLOOR });
            a.done(0.44)
        }
        // steel that is asked for more than it wants to give. It gives it, a little at a time
        "strain" => {
            let mut a = t(2.9);
            let long = v(2.0, 2.3);
            // something long, that groans; something longer behind it, that one feels
            for (lo, hi, hz, grip, more, loud) in [(118.0, 2900.0, v(15.0, 19.0), 230.0, 2.4, 0.62), (47.0, 420.0, v(8.0, 11.0), 120.0, 0.6, 0.34)] {
                let mut q = a.blank();
                let beam = with(a.lump(lo, hi, 30, 0.018), [spring(hz, 3.0)]);
                let w = q.wander(2.2);
                q.rub(0.01, long, &beam, 0.4, |t| 0.11 * (1.0 + 0.75 * w.at(t)) * (0.5 + t / long), |t| grip * (0.8 + 0.6 * t / long) * during(t, 0.0, long, 0.15), |t| 1.0 + 0.05 * t + 0.04 * w.at(t + 0.5));
                q.sharp(420.0, more);
                a.mix(&q, loud);
            }
            // ticks, in clusters: every one of them is something that has moved and will not move back
            let (web, bolt) = (a.lump(240.0, 5200.0, 30, 0.020), lean(a.lump(130.0, 3600.0, 26, 0.026), 400.0, -0.3));
            let mut f = a.blank();
            let u = f.wander(3.4);
            f.slips(0.03, long, |t| 9.0 + 70.0 * u.at(t).max(0.0).powi(2), 0.45, 0.14, |t| 0.15 + 0.85 * u.at(t + 0.4).max(0.0));
            a.mix(&f.on(&web), 0.28);
            // and a bolt or two
            let mut f = a.blank();
            for _ in 0..2 + take % 2 {
                let x = v(0.35, long);
                f.blow(x, 0.25, v(0.4, 1.0));
                f.blow(x + v(0.003, 0.009), 1.2, v(0.3, 0.8));
            }
            a.mix(&f.on(&bolt), 0.55);
            a.hall(FLOOR);
            a.done(0.62)
        }
        // metal slips on metal: it chatters, it finds a note, it loses it
        "screech" => {
            let mut a = t(1.6);
            let long = v(0.80, 1.10);
            let mut q = a.blank();
            let edge = with(a.lump(v(860.0, 1050.0), 7600.0, 9, 0.0036), [spring(v(34.0, 42.0), 2.2)]);
            let (w, go) = (q.wander(6.0), glide(v(0.30, 0.36), 0.12, long));
            q.rub(0.012, long, &edge, 0.35, |t| go(t) * (1.0 + 0.6 * w.at(t)), |t| 1400.0 * during(t, 0.0, long, 0.012) * (1.0 + 0.5 * w.at(t + 0.21)), |t| 1.0 + 0.05 * w.at(t + 0.37));
            q.over(480.0);
            a.mix(&q, 0.8);
            let mut q = a.blank();
            let under = a.lump(95.0, 1500.0, 20, 0.05);
            q.slips(0.012, long, |t| 60.0 - 26.0 * t, 0.5, 0.6, |t| during(t, 0.0, long, 0.05));
            a.mix(&q.on(&under), 0.12);
            a.air(0.012, long, 1.6, |_| 4600.0, |t| 0.035 * during(t, 0.0, long, 0.04));
            // it finds hold again
            let mut f = a.blank();
            f.blow(0.01 + long, 0.3, 1.0);
            f.blow(0.02 + long, 1.5, 1.0);
            a.mix(&f.on(&under), 0.34);
            a.hall(Hall { wet: 0.20, ..FLOOR });
            a.done(0.60)
        }
        // ---- being undone
        // a driver, deep in a socket. It hammers until the thread lets go, and then it runs away with it
        "driver" => {
            let long = v(1.55, 1.95);
            let gives = long * v(0.66, 0.80);
            let mut a = t(long + 0.45);
            let (ring, socket, joint, frame) = (a.hoop(v(1900.0, 2300.0), 0.014, 9500.0), a.lump(1300.0, 9000.0, 14, 0.022), a.lump(135.0, 1500.0, 18, 0.085), lean(a.lump(66.0, 700.0, 12, 0.09), 150.0, -0.3));
            let socket = with(ring, socket);
            let (mut f, mut hits, mut x) = (a.blank(), vec![], v(0.03, 0.05));
            while x < gives {
                let g = v(0.70, 1.0) * if v(0.0, 1.0) < 0.07 { 0.35 } else { 1.0 };
                hits.push(x);
                f.blow(x, 0.09, g);
                f.blow(x + v(0.0022, 0.0040), 0.08, 0.45 * g);
                x += v(0.0375, 0.0435) * (1.0 - 0.10 * x / gives);
            }
            // and what is left of the bolt rattles in it
            let mut loose = a.blank();
            loose.slips(gives + 0.03, long - gives - 0.05, |_| 74.0, 0.5, 0.08, |t| 0.5 * (1.0 - t / (long - gives)).max(0.0));
            a.mix(&f.on(&socket), 0.55);
            a.mix(&loose.on(&socket), 0.10);
            f.under(1500.0);
            a.mix(&f.on(&joint), 0.62);
            a.mix(&f.on(&frame), 0.42);
            // the motor in it: it gathers itself after every blow
            let since = |t: f32| t - hits.iter().rev().find(|h| **h <= t).copied().unwrap_or(0.0);
            let turn = |t: f32| if t < gives { 190.0 + 150.0 * (since(t) / 0.04).min(1.2) } else if t < long { 330.0 + 640.0 * ramp(t, gives, gives + 0.22) } else { 970.0 * (-(t - long) / 0.09).exp() };
            let mut m = a.blank();
            m.slips(0.0, long + 0.25, turn, 0.06, 0.28, |t| (0.35 + 0.65 * ramp(t, gives - 0.05, gives + 0.2)) * ramp(t, 0.0, 0.03) * (1.0 - ramp(t, long, long + 0.22)));
            let case = a.lump(420.0, 5200.0, 18, 0.05);
            a.mix(&m.on(&case), 0.20);
            a.air(0.0, long + 0.15, 1.5, |t| 1700.0 + 2.2 * turn(t), |t| (0.045 + 0.065 * ramp(t, gives, gives + 0.1)) * ramp(t, 0.0, 0.02) * (1.0 - ramp(t, long, long + 0.12)));
            a.press(1.4);
            a.hall(FLOOR);
            a.done(0.72)
        }
        // a limb comes out of its socket. There is a pop; then what held it is drawn out after it; and then the cables, one after another
        "tear" => {
            let mut a = t(1.75);
            let pop = 0.016;
            let (chest, steel, wire, thin) = (a.shell(120.0, 1300.0, 16), a.lump(700.0, 8000.0, 18, 0.018), a.bar(v(420.0, 560.0), 0.012, 9000.0), a.lump(1700.0, 9500.0, 14, 0.02));
            let wire = with(wire, thin);
            // (it gives a little, a hundredth of a second before it gives)
            a.air(0.0, pop, 1.2, glide(700.0, 2200.0, pop), |t| 0.12 * (t / pop).powi(2));
            let mut f = a.blank();
            f.blow(pop, 0.9, 1.0);
            f.blow(pop + v(0.018, 0.030), 1.4, 0.5);
            a.mix(&f.on(&chest), 0.85);
            a.thump(pop, 235.0, 56.0, 0.011, 0.060, 0.95);
            let mut f = a.blank();
            f.blow(pop - 0.002, 0.06, 1.0);
            f.blow(pop + 0.004, 0.05, 0.6);
            a.mix(&f.on(&steel), 0.62);
            a.air(pop, 0.16, 1.4, glide(3600.0, 900.0, 0.08), puff(0.001, 0.022));
            // the gasket, which is rubber, and wet
            let mut q = a.blank();
            let (long, gasket) = (v(0.34, 0.46), with(a.lump(140.0, 1900.0, 20, 0.06), [spring(26.0, 2.4)]));
            q.rub(pop + 0.02, long, &gasket, 0.5, glide(0.46, 0.10, long), |t| 210.0 * during(t, 0.0, long, 0.05), |t| 1.35 - 0.6 * t / long);
            q.sharp(420.0, 1.6);
            a.mix(&q, 0.34);
            for _ in 0..16 {
                a.bubble(pop + v(0.03, long + 0.1), v(210.0, 780.0), v(0.05, 0.3), v(0.005, 0.012), v(0.03, 0.12));
            }
            // strands, under tension: each a crack, and the end of it that whips
            let (mut f, mut x) = (a.blank(), pop + v(0.045, 0.08));
            for i in 0..5 + take % 3 {
                let g = v(0.45, 1.0) * (1.0 - 0.07 * i as f32);
                f.blow(x, 0.05, g);
                f.blow(x + v(0.0015, 0.004), 0.05, 0.5 * g);
                a.air(x, 0.07, 0.8, glide(v(5200.0, 7600.0), v(900.0, 1500.0), 0.035), |t| 0.42 * g * (-t / 0.010).exp());
                if v(0.0, 1.0) < 0.45 {
                    a.air(x + 0.006, 0.05, 1.8, |_| 7000.0, |t| 0.30 * g * (-t / 0.007).exp());
                }
                x += v(0.035, 0.135);
            }
            a.mix(&f.on(&wire), 0.48);
            a.mix(&f.on(&chest), 0.22);
            // and it runs down
            for _ in 0..6 {
                a.bubble(x + v(0.02, 0.62), v(340.0, 900.0), v(0.04, 0.16), 0.010, v(0.02, 0.06));
            }
            a.hall(FLOOR);
            a.done(0.85)
        }
        // a quarter of a turn, dry
        "unscrew" => {
            let mut a = t(0.95);
            let long = v(0.32, 0.42);
            let mut q = a.blank();
            let thread = with(a.lump(v(310.0, 390.0), 5200.0, 13, 0.011), [spring(33.0, 2.4)]);
            q.rub(0.008, long, &thread, 0.55, |t| 0.05 + 0.24 * arch(t, long), |t| 720.0 * during(t, 0.0, long, 0.02), |t| 1.0 + 0.16 * t / long);
            q.over(150.0);
            a.mix(&q, 0.55);
            let (grit, neck) = (a.lump(1300.0, 8000.0, 14, 0.03), a.lump(240.0, 3000.0, 18, 0.05));
            let mut f = a.blank();
            f.grains(0.008, long, 60, (0.05, 0.3), 1.0, |t| arch(t, long));
            a.mix(&f.on(&grit), 0.20);
            // as far as it goes, and it says so
            let mut f = a.blank();
            f.blow(0.012 + long, 0.35, 1.0);
            f.blow(0.012 + long + v(0.008, 0.013), 0.2, 0.4);
            a.mix(&f.on(&neck), 0.62);
            a.hall(NEAR);
            a.done(0.50)
        }
        // one click, of bone
        "vertebra" => {
            let mut a = t(0.42);
            let bone = a.lump(v(820.0, 980.0), 6800.0, 16, 0.06);
            let back = a.lump(190.0, 900.0, 7, 0.11);
            let mut f = a.blank();
            f.blow(0.006, 0.13, 1.0);
            f.blow(0.006 + v(0.0035, 0.0060), 0.09, 0.75);
            f.blow(0.006 + v(0.011, 0.016), 0.20, 0.25);
            a.mix(&f.on(&bone), 0.80);
            a.mix(&f.on(&back), 0.30);
            // (what fills the gap that has come of it)
            a.air(0.008, 0.05, 0.9, glide(1900.0, 700.0, 0.02), |t| 0.20 * puff(0.002, 0.007)(t));
            a.thump(0.006, 260.0, 130.0, 0.006, 0.012, 0.20);
            a.hall(NEAR);
            a.done(0.52)
        }
        // a harness is drawn out of somebody. It goes over an edge, rib after rib, and it is not dry in there
        "wet_pull" => {
            let mut a = t(1.8);
            let long = v(1.05, 1.30);
            let u = a.wander(4.0);
            // (hand over hand: three heaves, or four, and none of them as long as the last)
            let heaves = 2.5 + (take % 2) as f32 + v(0.0, 0.4);
            let pull = |t: f32| (0.07 + 0.93 * (((t / long).max(0.0).powf(0.85) * heaves + 0.12).fract() * PI).sin().powf(0.7)) * (0.80 + 0.20 * u.at(t)) * during(t, 0.0, long, 0.04);
            let mut q = a.blank();
            let wall = with(a.lump(150.0, 1700.0, 20, 0.085), [spring(v(20.0, 26.0), 2.2)]);
            q.rub(0.012, long, &wall, 0.7, |t| 0.03 + 0.36 * pull(t), |t| 240.0 * during(t, 0.0, long, 0.05), |t| 0.86 + 0.26 * pull(t) + 0.10 * u.at(t + 0.4));
            q.sharp(500.0, 0.8).swell(|t| 0.08 + 0.92 * pull(t));
            a.mix(&q, 0.50);
            // it sucks at whatever leaves it
            let mut q = a.blank();
            let suck = q.wander(38.0);
            q.grit(0.0, long, 1.0, |t| pull(t).powi(2) * suck.at(t).max(0.0).powi(2));
            q.about(0.26, |t| 300.0 + 760.0 * pull(t));
            a.mix(&q, 0.40);
            for _ in 0..70 {
                let x = v(0.02, long);
                let g = pull(x);
                a.bubble(x, v(150.0, 420.0) * v(1.0, 2.4), v(0.05, 0.45), v(0.004, 0.013), v(0.03, 0.22) * g);
            }
            let (rib, chest) = (a.lump(700.0, 4600.0, 14, 0.05), a.shell(180.0, 1200.0, 12));
            let mut f = a.blank();
            f.slips(0.02, long, |t| 6.0 + 20.0 * pull(t), 0.22, 0.20, |t| 0.1 + 0.9 * pull(t));
            a.mix(&f.on(&rib), 0.28);
            f.under(900.0);
            a.mix(&f.on(&chest), 0.30);
            a.air(0.01, long, 1.1, |t| 1500.0 + 900.0 * u.at(t + 0.2), |t| 0.10 * pull(t));
            // the end of it comes free
            a.hit(long + 0.01, 1.1, &chest, 0.55);
            a.thump(long + 0.01, 120.0, 190.0, 0.03, 0.028, 0.5);
            a.bubble(long + 0.03, 330.0, 0.5, 0.016, 0.3);
            a.hall(Hall { wet: 0.18, ..FLOOR });
            a.done(0.55)
        }
        // a tendon of wire. The blades meet, and what was tight is not
        "snip" => {
            let mut a = t(0.60);
            let at = 0.018;
            let (blade, edge, neck) = (a.bar(v(1900.0, 2300.0), 0.021, 11000.0), a.lump(1400.0, 9000.0, 12, 0.03), a.shell(230.0, 1500.0, 9));
            // one edge along the other
            a.air(0.0, at, 0.8, glide(3600.0, 7800.0, at), |t| 0.10 * (t / at));
            let mut f = a.blank();
            f.blow(at, 0.05, 1.0);
            // so many strands, and each of them for itself
            for _ in 0..4 + take % 3 {
                f.blow(at + v(0.0012, 0.0085), 0.05, v(0.12, 0.42));
            }
            a.mix(&f.on(&with(blade, edge)), 0.85);
            a.mix(&f.on(&neck), 0.30);
            a.thump(at + 0.001, 270.0, 115.0, 0.006, 0.014, 0.20);
            // and the end of it, that is gone up into somebody
            let far = v(0.030, 0.050);
            a.air(at + 0.008, 0.14, 0.7, glide(3400.0, 620.0, far), |t| 0.17 * puff(0.004, 0.022)(t));
            a.hit(at + v(0.075, 0.110), 0.10, &neck, 0.07);
            a.hall(NEAR);
            a.done(0.72)
        }
        // a needle, through shell: it is pressed until there is a hole, and then there is thread
        "needle" => {
            let mut a = t(0.55);
            let (tip, wall) = (a.lump(1700.0, 9000.0, 12, 0.035), a.shell(420.0, 1900.0, 8));
            let mut f = a.blank();
            f.blow(0.010, 0.06, 1.0);
            f.blow(0.0125, 0.10, 0.5);
            a.mix(&f.on(&tip), 0.60);
            a.mix(&f.on(&wall), 0.42);
            let long = v(0.16, 0.22);
            a.air(0.030, long, 1.0, glide(3800.0, 7600.0, long), |t| 0.065 * arch(t, long).sqrt());
            let mut f = a.blank();
            f.slips(0.030, long, glide(70.0, 210.0, long), 0.25, 0.07, |t| arch(t, long));
            a.mix(&f.on(&tip), 0.15);
            // and it is pulled tight
            a.hit(0.036 + long, 0.5, &wall, 0.30);
            a.hall(NEAR);
            a.done(0.42)
        }
        // ---- current, and light
        // a current that jumps, once
        "arc_snap" => {
            let mut a = t(0.8);
            let mut x = 0.004;
            for i in 0..3 + take % 3 {
                let g = if i == 0 { 1.0 } else { v(0.25, 0.7) };
                // the air is there, and then it is not, and then it is there again
                let i = (x * RATE) as usize;
                for (k, w) in [0.55, 1.0, 0.35, -0.75, -0.55, -0.25, -0.1].iter().enumerate() {
                    a.add(i + k, 1.3 * w * g);
                }
                a.air(x, 0.05, 1.9, glide(9000.0, 3200.0, 0.012), |t| 0.95 * g * (-t / 0.0021).exp());
                a.air(x, 0.09, 1.2, glide(3000.0, 900.0, 0.03), |t| 0.34 * g * (-t / 0.010).exp());
                x += v(0.004, 0.017);
            }
            a.thump(0.004, 330.0, 130.0, 0.007, 0.013, 0.15);
            // what is left of it, a hundred times a second, and it does not last
            let (from, to) = (x, x + v(0.09, 0.18));
            while x < to {
                let g = 0.42 * (1.0 - (x - from) / (to - from)).powf(0.7) * v(0.3, 1.0);
                a.air(x, 0.012, 1.7, |_| 6200.0, |t| g * (-t / 0.0014).exp());
                x += v(0.0092, 0.0108);
            }
            a.press(1.6);
            a.hall(FLOOR);
            a.done(0.95)
        }
        // the blades of a lens. They are as thin as paper, and there are eight of them
        "aperture" => {
            let mut a = t(0.42);
            let (leaf, coil, long) = (a.lump(2300.0, 12000.0, 14, 0.03), a.lump(520.0, 4200.0, 10, 0.045), v(0.055, 0.085));
            let mut f = a.blank();
            for i in 0..8 {
                f.blow(0.012 + long * (i as f32 + v(-0.3, 0.3)) / 8.0, 0.045, v(0.25, 1.0));
            }
            a.mix(&f.on(&leaf), 0.50);
            a.air(0.010, long + 0.03, 1.4, glide(4200.0, 8200.0, long), |t| 0.045 * during(t, 0.0, long + 0.03, 0.02));
            // the little magnet that does it, at either end
            let mut f = a.blank();
            f.blow(0.006, 0.25, 0.7);
            f.blow(0.014 + long, 0.20, 1.0);
            a.mix(&f.on(&coil), 0.50);
            a.hall(NEAR);
            a.done(0.36)
        }
        // ---- hung up, and moved along
        // a hook over a rail; and then it swings, with whoever is on it
        "hook_on" => {
            let mut a = t(2.5);
            let (hook, rail, web, link) = (lean(a.bar(v(330.0, 400.0), 0.0100, 9500.0), 1200.0, 0.35), a.bar(v(118.0, 140.0), 0.016, 5200.0), a.lump(420.0, 5200.0, 16, 0.014), a.hoop(v(2300.0, 2800.0), 0.012, 11000.0));
            let rail = with(rail, web);
            let seat = 0.010 + v(0.060, 0.095);
            let mut f = a.blank();
            f.blow(0.010, 0.11, 1.0);
            f.bounces(seat, 0.032, 0.55, 0.13, 0.75);
            a.mix(&f.on(&hook), 0.58);
            a.mix(&f.on(&rail), 0.60);
            a.thump(seat, 130.0, 62.0, 0.02, 0.05, 0.30);
            // links, that find their places
            let mut f = a.blank();
            for i in 0..6 {
                f.blow(seat + 0.03 + i as f32 * v(0.020, 0.034), 0.07, v(0.3, 1.0));
            }
            a.mix(&f.on(&link), 0.14);
            // there, and back
            let ring = with(a.lump(330.0, 5200.0, 14, 0.009), [spring(27.0, 2.6)]);
            let half = v(0.56, 0.66);
            for i in 0..3 {
                let (mut q, at, long) = (a.blank(), seat + 0.22 + half * i as f32, v(0.24, 0.34));
                q.rub(at, long, &ring, 0.4, |t| 0.02 + 0.24 * arch(t, long), |t| 560.0 * during(t, 0.0, long, 0.05), |t| 1.0 + 0.14 * arch(t, long) * side(&mut Rng::new(seed ^ i)));
                q.over(260.0);
                a.mix(&q, 0.17 * 0.6f32.powi(i as i32));
            }
            a.hall(FLOOR);
            a.done(0.66)
        }
        // a pawl, over one tooth after another
        "ratchet" => {
            let mut a = t(1.05);
            let (pawl, wheel) = (a.bar(v(1500.0, 1900.0), 0.024, 10000.0), lean(a.lump(330.0, 5200.0, 22, 0.034), 900.0, -0.2));
            let (mut f, mut g, mut x, mut d) = (a.blank(), a.blank(), 0.010, v(0.052, 0.066));
            for _ in 0..7 + take % 3 {
                let k = v(0.7, 1.0);
                f.blow(x, 0.06, k);
                g.blow(x, 0.22, k);
                f.blow(x + v(0.004, 0.007), 0.05, 0.28 * k);
                // up the back of the next one
                g.grit(x + 0.012, d * 0.7, 0.012, |t| t / 0.05);
                x += d * v(0.93, 1.07);
                d *= 1.045;
            }
            a.mix(&f.on(&pawl), 0.52);
            a.mix(&g.on(&wheel), 0.55);
            a.hall(Hall { wet: 0.18, ..FLOOR });
            a.done(0.52)
        }
        // one yoke rolls by, on four wheels, and one of them is not round any more
        "trolley" => {
            let mut a = t(2.3);
            let (rail, web, wheel, link) = (a.bar(v(105.0, 125.0), 0.020, 3800.0), a.lump(180.0, 3200.0, 32, 0.026), a.lump(420.0, 6200.0, 16, 0.014), a.hoop(v(2100.0, 2700.0), 0.010, 10000.0));
            let rail = with(rail, web);
            let near = v(0.75, 0.95);
            // (it comes, and it goes)
            let by = |t: f32| 0.13 + 1.0 / (1.0 + ((t - near) / 0.42).powi(2)) * ramp(t, 0.0, 0.12) * (1.0 - ramp(t, 1.6, 2.2));
            let mut f = a.blank();
            let w = f.wander(9.0);
            f.grit(0.0, 2.2, 0.06, |t| (0.6 + 0.4 * w.at(t)) * by(t));
            f.under(1500.0);
            f.slips(0.02, 2.1, |_| 5.6, 0.04, 0.5, |t| 0.40 * by(t));
            f.slips(0.02, 2.1, |t| 48.0 + 12.0 * w.at(t), 0.5, 0.25, |t| 0.06 * by(t));
            // two joints in the rail; the wheels go over each of them in pairs
            for x in [near - v(0.30, 0.40), near + v(0.28, 0.42)] {
                for (d, g) in [(0.0, 1.0), (0.052, 0.8), (0.200, 0.9), (0.252, 0.7)] {
                    f.blow(x + d, 0.30, g * by(x + d));
                    f.blow(x + d + 0.003, 1.3, 0.6 * g * by(x + d));
                }
            }
            a.mix(&f.on(&rail), 0.62);
            f.over(300.0);
            a.mix(&f.on(&wheel), 0.26);
            let mut f = a.blank();
            f.slips(0.1, 1.9, |_| 8.0, 0.8, 0.07, |t| 0.8 * by(t));
            a.mix(&f.on(&link), 0.09);
            let mut q = a.blank();
            let flange = with(a.lump(900.0, 5200.0, 7, 0.004), [spring(41.0, 2.4)]);
            q.rub(near - 0.35, 0.8, &flange, 0.4, |t| 0.18 + 0.12 * w.at(t), |t| 1100.0 * arch(t, 0.8) * (0.7 + 0.5 * w.at(t + 0.7)), |t| 1.0 + 0.04 * w.at(t + 0.2));
            q.over(500.0);
            a.mix(&q, 0.09);
            a.hall(FLOOR);
            a.done(0.50)
        }
        // ---- being broken
        // three tons, let go. The edges meet first; then the floor
        "press_slam" | "drop_hammer" => {
            let mut a = t(3.4);
            let at = 0.010;
            // (what is let go of on a chain strikes harder than what is pushed, and its chain comes down after it)
            let free = name == "drop_hammer";
            let (anvil, frame, bits) = (lean(a.lump(420.0, 7600.0, 34, if free { 0.009 } else { 0.016 }), 1200.0, if free { 0.0 } else { -0.25 }), lean(a.plate(3.4, 0.8, 0.05, 0.022, 3400.0), 260.0, -0.3), a.lump(600.0, 7000.0, 24, 0.014));
            // steel on steel, for as long as it takes a corner to give
            let mut f = a.blank();
            f.blow(at, 0.08, 1.0);
            f.blow(at + v(0.0008, 0.0014), 0.10, 0.8);
            f.blow(at + v(0.0020, 0.0032), 0.3, 1.5);
            a.mix(&f.on(&anvil), 0.95);
            a.air(at, 0.03, 1.6, |_| 4800.0, |t| 0.8 * (-t / 0.0024).exp());
            // and then all of it, through whatever lies there, into the ground
            let mut f = a.blank();
            f.blow(at + 0.001, v(2.4, 3.6), 1.0);
            f.bounces(at + v(0.11, 0.15), 0.08, 0.5, 0.8, 0.12);
            a.mix(&f.on(&frame), 0.46);
            let mut low = a.blank();
            low.thump(at + 0.0015, v(118.0, 136.0), 33.0, 0.040, 0.20, 1.0);
            low.thump(at + 0.0015, 62.0, 24.0, 0.12, 0.34, 0.6);
            low.thump(at + 0.0015, v(190.0, 230.0), 88.0, 0.02, 0.06, 0.7);
            a.mix(&low, 1.15);
            // whatever was loose comes down after it
            let mut f = a.blank();
            f.grains(at + 0.06, 1.5, 90, (0.05, 0.5), 1.0, |t| (-t / 0.4).exp());
            a.mix(&f.on(&bits), 0.06);
            if free {
                let link = a.hoop(v(900.0, 1150.0), 0.010, 9000.0);
                let mut f = a.blank();
                f.slips(at + 0.05, 0.95, glide(34.0, 9.0, 0.95), 0.5, 0.10, |t| (-t / 0.30).exp());
                a.mix(&f.on(&link), 0.13);
            }
            // (pressed: what is lowest of it is felt where there is a floor to feel it, and has to be heard where there is none)
            a.press(2.4);
            a.hall(WELL);
            a.done(1.0)
        }
        // a cube is being made. What is in it holds, and gives, and holds again, a little lower every time
        "press_groan" => {
            let long = v(2.7, 3.1);
            let mut a = t(long + 0.8);
            let mut gives = vec![0.0];
            let mut x = v(0.30, 0.48);
            while x < long - 0.12 {
                gives.push(x);
                x += v(0.26, 0.62);
            }
            gives.push(long + 0.1);
            // how often it has given, and how near it is to doing it again
            let state = |t: f32| { let k = gives.iter().rposition(|g| *g <= t).unwrap_or(0).min(gives.len() - 2); (k as f32, ((t - gives[k]) / (gives[k + 1] - gives[k])).clamp(0.0, 1.0)) };
            let drop = (0.46f32).powf(1.0 / (gives.len() - 2) as f32);
            let bend = |t: f32| { let (k, load) = state(t); 1.34 * drop.powf(k + ramp(t - gives[k as usize], 0.0, 0.05) - 1.0) * (0.95 + 0.10 * load) };
            let strain = |t: f32| 0.30 + 0.70 * state(t).1.powf(0.8);
            // the frame of it: few places where it can ring, and it has hold of all of them
            let mut q = a.blank();
            let w = q.wander(2.6);
            let big = with(lean(a.lump(104.0, 1900.0, 9, 0.008), 300.0, -0.2), [spring(12.0, 1.0)]);
            q.rub(0.0, long, &big, 0.15, |t| glide(0.42, 0.26, long)(t) * (1.0 + 0.25 * w.at(t)), |t| 470.0 * ramp(t, 0.0, 0.03) * (1.0 - ramp(t, long - 0.10, long)) * (0.75 + 0.5 * state(t).1), bend);
            q.sharp(380.0, 2.6).swell(strain);
            a.mix(&q, 0.70);
            // (the hollow they are making smaller has a mouth of a sort: it says it as well)
            for (k, f0, f1, loud) in [(0.13, 860.0, 390.0, 0.46), (0.11, 1420.0, 760.0, 0.32), (0.10, 2700.0, 2150.0, 0.12)] {
                let mut m = q.clone();
                m.about(k, |t| glide(f0, f1, long)(t) * (0.94 + 0.12 * state(t).1));
                a.mix(&m, loud);
            }
            // and all that is thinner, and goes first
            let mut q = a.blank();
            let u = q.wander(1.7);
            let thin = with(a.lump(230.0, 4600.0, 20, 0.010), [spring(33.0, 2.2)]);
            q.rub(0.02, long - 0.1, &thin, 0.4, |t| glide(0.40, 0.14, long)(t) * (1.0 + 0.5 * u.at(t)), |t| 700.0 * during(t, 0.0, long - 0.1, 0.1), |t| bend(t).sqrt());
            q.over(200.0).swell(|t| (0.25 + 0.75 * u.at(t + 0.3).max(0.0)) * strain(t).powi(2));
            a.mix(&q, 0.34);
            // the pump under it, which labours
            let mut f = a.blank();
            f.slips(0.0, long, |t| glide(26.0, 14.0, long)(t) * (1.15 - 0.3 * state(t).1), 0.07, 6.0, |t| during(t, 0.0, long, 0.15) * strain(t));
            let pump = a.lump(36.0, 210.0, 9, 0.10);
            a.mix(&f.on(&pump), 0.26);
            // and every time it gives
            let mut f = a.blank();
            for x in &gives[1..gives.len() - 1] {
                let g = v(0.5, 1.0);
                f.blow(*x, 1.4, g);
                for _ in 0..4 {
                    f.blow(x + v(0.0, 0.035), v(0.06, 0.3), g * v(0.2, 0.7));
                }
                a.thump(*x, 96.0, 40.0, 0.035, 0.09, 0.45 * g);
            }
            let shell = a.shell(170.0, 4200.0, 26);
            a.mix(&f.on(&shell), 0.85);
            a.press(1.2);
            a.hall(Hall { wet: 0.30, ..WELL });
            a.done(0.85)
        }
        // moulded shell gives: all at once, and then where it had cracked
        "shell_crack" => {
            let mut a = t(1.2);
            let (wall, small) = (lean(a.shell(280.0, 7000.0, 34), 900.0, 0.25), a.lump(1300.0, 9500.0, 20, 0.035));
            let mut f = a.blank();
            for _ in 0..7 {
                f.blow(0.006 + v(0.0, 0.0045), v(0.04, 0.16), v(0.4, 1.0) * side(&mut a.r));
            }
            f.blow(0.007, 0.6, 0.8);
            let mut x = 0.03;
            for i in 0..3 + take % 3 {
                x += v(0.015, 0.075);
                for _ in 0..3 {
                    f.blow(x + v(0.0, 0.003), v(0.05, 0.22), v(0.15, 0.6) * 0.8f32.powi(i as i32));
                }
            }
            a.mix(&f.on(&wall), 0.80);
            f.over(900.0);
            a.mix(&f, 0.60);
            a.thump(0.007, 220.0, 92.0, 0.010, 0.024, 0.42);
            // and pieces
            let mut f = a.blank();
            for _ in 0..7 {
                f.bounces(v(0.10, 0.34), v(0.05, 0.10), 0.55, 0.09, v(0.2, 1.0));
            }
            a.mix(&f.on(&small), 0.15);
            a.hall(FLOOR);
            a.done(0.88)
        }
        // jaws
        "deep_crunch" => {
            let mut a = t(2.0);
            let (whom, jaw) = (a.shell(88.0, 2600.0, 38), lean(a.plate(1.5, 0.9, 0.07, 0.03, 1900.0), 200.0, -0.3));
            let mut f = a.blank();
            let mut x = 0.004;
            let mut heaps = vec![];
            for i in 0..4 + take % 2 {
                let g = (1.0 - 0.13 * i as f32) * v(0.75, 1.0);
                heaps.push((x, g));
                f.blow(x, 1.8, 1.6 * g);
                f.grains(x, v(0.07, 0.13), 62, (0.09, 2.2), g, |t| (-t / 0.045).exp());
                x += v(0.07, 0.17);
            }
            a.mix(&f.on(&whom), 0.85);
            a.mix(&f.on(&jaw), 0.42);
            f.over(700.0);
            let bits = a.shell(700.0, 6500.0, 24);
            a.mix(f.on(&bits).press(3.0), 0.62);
            for (i, (x, g)) in heaps.iter().enumerate() {
                a.thump(*x, 105.0 - 9.0 * i as f32, 36.0, 0.035, 0.11, if i == 0 { 1.0 } else { 0.42 * g });
                a.air(*x, 0.2, 1.7, glide(2600.0, 480.0, 0.08), |t| 0.36 * g * puff(0.002, 0.035)(t));
            }
            // it goes on giving for a while
            let mut f = a.blank();
            f.grains(x, 0.8, 46, (0.07, 0.6), 1.0, |t| (-t / 0.25).exp());
            a.mix(&f.on(&whom), 0.14);
            a.press(1.7);
            a.hall(WELL);
            a.done(0.95)
        }
        // shell, in pieces, down a chute
        "gravel" => {
            let mut a = t(1.9);
            let long = v(1.15, 1.40);
            let (bit, chute) = (a.lump(1100.0, 10500.0, 30, 0.045), lean(a.plate(1.5, 0.6, 0.006, 0.055, 3400.0), 500.0, 0.35));
            let w = a.wander(11.0);
            let mut f = a.blank();
            f.grains(0.0, long, 620, (0.05, 0.42), 1.0, |t| ramp(t, 0.0, 0.05) * (1.0 - 0.94 * ramp(t, 0.35, long)) * (0.72 + 0.28 * w.at(t)));
            for _ in 0..9 {
                f.bounces(v(0.05, long), v(0.06, 0.13), 0.56, 0.16, v(0.5, 1.5));
            }
            a.mix(&f.on(&bit), 0.52);
            f.under(2400.0);
            a.mix(f.on(&chute).over(95.0), 0.46);
            a.air(0.0, long, 1.7, |_| 3600.0, |t| 0.05 * ramp(t, 0.0, 0.05) * (1.0 - ramp(t, 0.3, long)));
            a.hall(FLOOR);
            a.done(0.55)
        }

        // ---- fire and water
        // a stream of steel, for as long as there is some
        "metal_pour" => {
            let mut a = t(3.0);
            let w = a.wander(7.0);
            let u = a.wander(19.0);
            let run = |t: f32| ramp(t, 0.0, 0.09) * (1.0 - ramp(t, 1.70, 2.45)) * (0.80 + 0.20 * w.at(t));
            // it falls, and it is heavy: more of it is felt than heard
            let mut f = a.blank();
            f.grit(0.0, 2.6, 0.5, |t| run(t) * (0.65 + 0.35 * u.at(t)));
            f.grains(0.0, 2.7, 420, (1.2, 6.0), 7.0, |t| run(t).max(0.10 * (1.0 - ramp(t, 2.4, 2.7))));
            let pot = lean(a.lump(44.0, 900.0, 26, 0.09), 120.0, -0.50);
            a.mix(&f.on(&pot), 0.62);
            for _ in 0..90 {
                let x = v(0.0, 2.5);
                a.bubble(x, v(75.0, 210.0) * v(1.0, 2.6), v(0.1, 0.7), v(0.010, 0.030), v(0.03, 0.16) * run(x).max(0.15));
            }
            // what the air does about it
            a.air(0.0, 2.7, 1.8, |t| 4300.0 + 900.0 * w.at(t + 0.3), |t| 0.20 * run(t));
            a.air(0.0, 2.7, 1.1, |t| 620.0 + 180.0 * u.at(t), |t| 0.42 * run(t));
            // sparks, each of which bursts
            let mut f = a.blank();
            f.grains(0.0, 2.8, 520, (0.03, 0.09), 1.0, |t| run(t).max(0.12));
            f.over(1800.0);
            a.mix(&f, 0.34);
            a.press(1.3);
            a.hall(WELL);
            a.done(0.78)
        }
        // steel goes into water that would rather it did not
        "quench_hiss" => {
            let mut a = t(3.2);
            let (w, u) = (a.wander(31.0), a.wander(9.0));
            let (long, quick) = (v(0.85, 1.05), v(0.10, 0.14));
            let boils = |t: f32| puff(0.010, long)(t) * (1.0 + 0.9 * puff(0.010, quick)(t));
            a.air(0.0, 3.1, 1.9, glide(6200.0, 2300.0, 2.2), |t| 0.62 * boils(t) * (0.72 + 0.28 * w.at(t)));
            a.air(0.0, 3.1, 1.2, glide(2100.0, 900.0, 1.8), |t| 0.34 * boils(t) * (0.70 + 0.30 * u.at(t)));
            a.air(0.02, 3.0, 1.0, glide(520.0, 240.0, 1.4), |t| 0.40 * puff(0.05, long * 0.8)(t) * (0.6 + 0.4 * w.at(t + 0.6)));
            // it goes under
            a.thump(0.004, 135.0, 48.0, 0.03, 0.09, 0.60);
            // steam, that is formed and falls in on itself: that is the knocking
            let tank = a.lump(52.0, 1100.0, 26, 0.10);
            let mut f = a.blank();
            f.grains(0.0, 2.9, 420, (0.5, 4.0), 1.0, |t| (-t / (long * 0.9)).exp());
            a.mix(&f.on(&tank), 0.62);
            for _ in 0..80 {
                let x = 2.9 * v(0.0, 1.0).powf(0.8);
                a.bubble(x, v(180.0, 420.0) * v(1.0, 2.8), v(0.1, 0.5), v(0.005, 0.016), v(0.02, 0.11) * (0.35 + (-x).exp()));
            }
            // and the steel, which is suddenly smaller than it was
            let bar = a.bar(v(720.0, 900.0), 0.004, 9000.0);
            let mut f = a.blank();
            for _ in 0..5 + take % 3 {
                f.blow(v(0.25, 2.5), 0.06, v(0.2, 1.0));
            }
            a.mix(&f.on(&bar), 0.07);
            a.hall(WELL);
            a.done(0.75)
        }
        // a valve opens, all the way. It is not steam yet when it comes out, and it is hardly steam when it has gone
        "steam_burst" => {
            let mut a = t(1.8);
            let (valve, pipe) = (a.lump(600.0, 6500.0, 16, 0.022), a.lump(70.0, 900.0, 16, 0.05));
            a.hit(0.006, 0.10, &valve, 0.34);
            a.hit(0.007, 2.2, &pipe, 0.46);
            a.thump(0.007, 145.0, 58.0, 0.018, 0.055, 0.62);
            let (w, long) = (a.wander(24.0), v(0.18, 0.24));
            a.air(0.007, 1.6, 1.9, glide(6800.0, 1900.0, 0.75), |t| 0.95 * puff(0.0035, long)(t) * (0.85 + 0.15 * w.at(t)));
            a.air(0.007, 1.3, 1.1, glide(1700.0, 480.0, 0.45), |t| 0.62 * puff(0.007, long * 0.75)(t));
            // it spits, at the end
            let mut x = 0.42;
            while x < 1.25 {
                let g = 0.17 * (1.3 - x) * v(0.3, 1.0);
                a.air(x, 0.09, 1.5, |_| 2900.0, |t| g * puff(0.004, 0.016)(t));
                x += v(0.03, 0.12);
            }
            a.press(1.2);
            a.hall(FLOOR);
            a.done(0.75)
        }
        // fire, that has been given something
        "flare" => {
            let mut a = t(2.4);
            let (w, u) = (a.wander(17.0), a.wander(7.0));
            let long = v(0.38, 0.52);
            a.thump(0.0, 78.0, 34.0, 0.09, 0.20, 0.62);
            a.air(0.0, 2.2, 1.6, |t| glide(420.0, 150.0, 1.0)(t) + 420.0 * puff(0.09, 0.16)(t), |t| 1.35 * puff(0.055, long)(t) * (0.66 + 0.34 * w.at(t)));
            a.air(0.0, 2.2, 1.7, |t| glide(1500.0, 600.0, 1.0)(t) + 1500.0 * puff(0.09, 0.14)(t), |t| 0.40 * puff(0.060, long * 0.7)(t) * (0.65 + 0.35 * u.at(t)));
            a.air(0.0, 1.6, 1.7, |_| 6200.0, |t| 0.10 * puff(0.03, 0.20)(t));
            let mut f = a.blank();
            f.grains(0.04, 1.8, 150, (0.03, 0.14), 1.0, |t| (-t / 0.5).exp());
            f.over(900.0);
            a.mix(&f, 0.22);
            a.press(1.4);
            a.hall(WELL);
            a.done(0.80)
        }
        // ---- papers
        // a verdict. An arm falls, and it is on somebody
        "stamp" => {
            let mut a = t(1.0);
            let (chest, head, lever) = (lean(a.shell(105.0, 1800.0, 20), 300.0, 0.35), a.lump(430.0, 6800.0, 22, 0.030), a.lump(900.0, 7000.0, 12, 0.02));
            let at = 0.016;
            a.hit(0.001, 0.08, &lever, 0.10);
            a.hit(at, 0.6, &chest, 0.95);
            a.hit(at - 0.0006, 0.11, &head, 1.05);
            a.thump(at, 150.0, 57.0, 0.028, 0.065, 0.62);
            // it is lifted off again: the ink holds on to it for a moment
            let up = at + v(0.120, 0.150);
            a.air(up - 0.012, 0.03, 1.2, |_| 2600.0, |t| 0.09 * arch(t, 0.03));
            let mut f = a.blank();
            f.blow(up, 0.10, 1.0);
            f.blow(up + v(0.03, 0.05), 0.18, 0.7);
            a.mix(&f.on(&lever), 0.13);
            a.press(1.4);
            a.hall(FLOOR);
            a.done(0.85)
        }
        // a tooth, through a tag; and what is left over falls into a tin
        "punch" => {
            let mut a = t(0.70);
            let (tooth, die, tin) = (a.lump(1700.0, 9500.0, 14, 0.022), a.lump(520.0, 3800.0, 16, 0.028), a.lump(2300.0, 9000.0, 12, 0.012));
            let at = 0.012;
            let mut f = a.blank();
            f.blow(at, 0.05, 1.0);
            f.blow(at + 0.0025, 0.07, 0.8);
            a.mix(&f.on(&tooth), 0.62);
            a.hit(at + 0.0025, 0.32, &die, 0.68);
            a.thump(at + 0.002, 195.0, 98.0, 0.012, 0.018, 0.28);
            let back = at + v(0.060, 0.080);
            a.hit(back, 0.12, &die, 0.24);
            let mut f = a.blank();
            f.bounces(back + v(0.045, 0.070), 0.045, 0.6, 0.06, 1.0);
            a.mix(&f.on(&tin), 0.11);
            a.hall(NEAR);
            a.done(0.60)
        }
        // a row of pins, over a roller; and back for the next line
        "print_head" => {
            let mut a = t(1.25);
            let (pins, roller) = (a.lump(950.0, 7800.0, 18, 0.05), a.lump(260.0, 1700.0, 14, 0.06));
            let mut f = a.blank();
            let mut x = 0.012;
            for _ in 0..2 {
                let line = v(0.36, 0.44);
                let end = x + line;
                while x < end {
                    // a letter: five strokes of it, and a gap; and some of them are spaces
                    let g = if v(0.0, 1.0) < 0.14 { 0.0 } else { v(0.55, 1.0) };
                    for k in 0..5 {
                        f.blow(x + k as f32 * 0.00108, 0.09, g * v(0.3, 1.0));
                    }
                    x += 0.0078;
                }
                x += v(0.10, 0.13);
            }
            a.mix(&f.on(&pins), 0.55);
            a.mix(&f.on(&roller), 0.40);
            let end = x;
            // what draws it along
            let mut f = a.blank();
            f.slips(0.0, end, |_| 236.0, 0.03, 0.4, |t| 0.6 * during(t, 0.0, end, 0.04));
            f.slips(0.0, end, |_| 9.0, 0.3, 0.2, |_| 1.2);
            a.mix(&f.on(&roller), 0.12);
            a.hit(end - 0.06, 0.4, &roller, 0.30);
            a.hall(NEAR);
            a.done(0.34)
        }
        // paper runs, over a wheel with teeth
        "tape" => {
            let mut a = t(1.25);
            let long = v(0.85, 1.0);
            let w = a.wander(23.0);
            let go = |t: f32| during(t, 0.0, long, 0.05);
            a.air(0.0, long, 1.5, |t| 4300.0 + 1500.0 * w.at(t), |t| 0.30 * go(t) * (0.55 + 0.45 * w.at(t + 0.3)));
            a.air(0.0, long, 0.8, |t| 1500.0 + 500.0 * w.at(t + 0.6), |t| 0.16 * go(t) * (0.55 + 0.45 * w.at(t + 0.1)));
            let (wheel, sheet) = (a.lump(700.0, 6200.0, 12, 0.06), a.lump(320.0, 2600.0, 9, 0.12));
            let mut f = a.blank();
            f.slips(0.006, long, |_| 37.0, 0.05, 0.09, |t| go(t) * (0.8 + 0.2 * w.at(t)));
            a.mix(&f.on(&wheel), 0.34);
            a.mix(&f.on(&sheet), 0.26);
            // and is torn off
            a.air(long + 0.02, 0.08, 1.4, glide(3200.0, 6800.0, 0.06), |t| 0.42 * arch(t, 0.08));
            a.hall(NEAR);
            a.done(0.30)
        }
        // ---- doors
        // an old one. A magnet pulls at a sheet of tin a hundred times a second, and the tin strikes against it
        "klaxon" => {
            let mut a = t(2.15);
            let (on, off) = (0.020, v(1.35, 1.50));
            let relay = a.lump(600.0, 5200.0, 12, 0.03);
            let mut horn = a.blank();
            // (it has been wet; now and then it loses its hold)
            let (w, u) = (horn.wander(9.0), horn.wander(31.0));
            let gap = v(0.86, 1.0);
            let high = TAU * v(262.0, 288.0);
            let (mut x, mut y, mut rust) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..horn.s.len() {
                let t = i as f32 / RATE;
                let power = ramp(t, on, on + 0.05) * (1.0 - ramp(t, off, off + 0.03)) * (1.0 - 0.12 * (t / off).min(1.0)) * (1.0 + 0.22 * w.at(t));
                let pull = power * (TAU * 50.0 * t).sin().powi(2) * 1.75 * high * high;
                y += (pull - high * high * x - 0.07 * high * y) / RATE;
                x += y / RATE;
                let stop = gap * (1.0 + 0.22 * u.at(t));
                let mut knock = 0.0;
                if x > stop && y > 0.0 {
                    knock = y / high;
                    x = stop;
                    // (never twice the same, or it would find a note and keep it)
                    y *= -horn.r.range(0.38, 0.86);
                }
                // (and at every stroke of it something rattles that was once a rivet)
                rust = rust * 0.985 + knock;
                horn.s[i] = y / high + knock * horn.r.range(1.0, 4.0) + rust * horn.r.range(-0.30, 0.30);
            }
            // the bell of it: it lets nothing out that is lower than it is long
            let bell = [(355.0, 0.30), (790.0, 0.9), (1210.0, 1.0), (1690.0, 1.0), (2310.0, 0.9), (3020.0, 0.7), (3900.0, 0.45)].map(|(f, w)| Mode(f, fall(f, 0.14), w));
            let mut o = horn.on(&bell);
            o.over(420.0).sharp(1100.0, 1.2);
            o.press(2.6);
            a.mix(&o, 0.9);
            a.hit(0.004, 0.12, &relay, 0.30);
            a.hit(off + 0.03, 0.12, &relay, 0.16);
            a.hall(WELL);
            a.done(0.80)
        }
        // seven blades, one over the other, and they let go of each other
        "iris" => {
            let mut a = t(1.35);
            let long = v(0.42, 0.52);
            let (blade, seat) = (a.plate(0.62, 0.30, 0.004, 0.010, 7500.0), lean(a.lump(90.0, 1900.0, 22, 0.032), 300.0, -0.3));
            a.hit(0.006, 0.16, &seat, 0.34);
            let mut f = a.blank();
            for i in 0..7 {
                let x = 0.010 + 0.022 * i as f32 + v(0.0, 0.010);
                f.slips(x, long - 0.12, |t| 150.0 - 90.0 * t / long, 0.5, 0.10, |t| 0.24 * arch(t, long - 0.12));
                f.grit(x, long - 0.12, 0.020, |t| arch(t, long - 0.12));
            }
            a.mix(&f.on(&blade), 0.50);
            a.air(0.010, long, 1.5, glide(3400.0, 5600.0, long), |t| 0.10 * arch(t, long));
            // and there they are, one after another, against the stop
            let mut f = a.blank();
            for i in 0..5 {
                f.blow(0.012 + long + i as f32 * v(0.007, 0.012), 0.24, v(0.5, 1.0));
            }
            a.mix(&f.on(&seat), 0.70);
            a.mix(&f.on(&blade), 0.34);
            a.thump(0.014 + long, 135.0, 66.0, 0.02, 0.05, 0.46);
            a.hall(FLOOR);
            a.done(0.58)
        }
        // it falls shut
        "hatch" => {
            let mut a = t(2.2);
            let (leaf, rim, frame, latch) = (lean(a.plate(1.3, 1.0, 0.014, 0.019, 4600.0), 260.0, -0.1), a.lump(420.0, 5600.0, 22, 0.022), a.lump(62.0, 760.0, 16, 0.045), a.lump(700.0, 6200.0, 14, 0.018));
            let at = 0.014;
            a.air(0.0, 0.03, 1.2, glide(300.0, 900.0, at), |t| 0.16 * (t / at).min(1.0) * (1.0 - ramp(t, at, 0.03)));
            let mut f = a.blank();
            f.blow(at, 0.30, 1.0);
            f.blow(at + v(0.004, 0.009), 0.24, 0.6);
            f.bounces(at + v(0.105, 0.135), 0.065, 0.5, 0.4, 0.26);
            a.mix(&f.on(&leaf), 0.95);
            a.hit(at, 0.12, &rim, 0.70);
            a.hit(at, 2.0, &frame, 0.52);
            a.thump(at, 126.0, 45.0, 0.030, 0.115, 1.0);
            a.air(at, 0.2, 1.4, glide(1400.0, 300.0, 0.06), |t| 0.30 * puff(0.002, 0.030)(t));
            let mut f = a.blank();
            f.blow(at + v(0.27, 0.33), 0.09, 1.0);
            f.blow(at + v(0.36, 0.40), 0.07, 0.45);
            a.mix(&f.on(&latch), 0.20);
            a.press(1.9);
            a.hall(WELL);
            a.done(0.92)
        }
        // slats, in an iron groove, all the way up
        "shutter" => {
            let mut a = t(1.7);
            let long = v(0.95, 1.10);
            let (slat, case) = (a.plate(1.1, 0.12, 0.0022, 0.014, 7000.0), lean(a.lump(95.0, 1700.0, 20, 0.04), 300.0, -0.2));
            a.hit(0.008, 0.25, &case, 0.44);
            let w = a.wander(8.0);
            let mut f = a.blank();
            let run = |t: f32| ramp(t, 0.0, 0.12) * (1.0 - ramp(t, long - 0.10, long));
            f.slips(0.02, long, |t| 14.0 + 17.0 * run(t), 0.12, 0.12, |t| (0.5 + 0.5 * run(t)) * (0.8 + 0.3 * w.at(t)));
            f.slips(0.02, long, |t| 40.0 + 50.0 * run(t), 0.6, 0.08, |t| 0.28 * run(t));
            a.mix(&f.on(&slat), 0.52);
            f.under(1200.0);
            a.mix(&f.on(&case), 0.24);
            let mut f = a.blank();
            f.bounces(0.03 + long, 0.07, 0.5, 0.35, 1.0);
            a.mix(&f.on(&case), 0.62);
            a.mix(&f.on(&slat), 0.30);
            a.thump(0.03 + long, 120.0, 64.0, 0.02, 0.05, 0.35);
            a.hall(FLOOR);
            a.done(0.62)
        }

        // ---- things that fall, and things that are pushed
        // something light, into a tin tray
        "drop_in" => {
            let mut a = t(1.35);
            let (tray, thing) = (lean(a.plate(0.44, 0.31, 0.0013, 0.021, 9000.0), 700.0, 0.10), a.lump(1300.0, 7800.0, 10, 0.05));
            let mut f = a.blank();
            f.bounces(0.008, v(0.105, 0.150), 0.60, 0.10, 1.0);
            // it turns over, and lies still
            let end = v(0.32, 0.42);
            f.slips(end, 0.16, glide(34.0, 90.0, 0.15), 0.25, 0.10, |t| 0.10 * (1.0 - t / 0.16));
            // (what is lowest in it is there, but a tray is too small to say it aloud)
            a.mix(f.on(&tray).over(210.0), 0.62);
            a.mix(&f.on(&thing), 0.42);
            a.thump(0.008, 230.0, 140.0, 0.012, 0.018, 0.14);
            a.hall(FLOOR);
            a.done(0.68)
        }
        // somebody, into a hopper. Not all of them arrives at once
        "drop_heavy" => {
            let mut a = t(2.7);
            let (hopper, whom, skull, limb) = (lean(a.plate(2.2, 1.4, 0.009, 0.019, 5200.0), 140.0, -0.22), a.shell(82.0, 1500.0, 24), a.shell(380.0, 2600.0, 10), a.shell(260.0, 2100.0, 12));
            let (hip, back, arm, head) = (0.012, v(0.085, 0.125), v(0.23, 0.33), v(0.36, 0.44));
            let mut f = a.blank();
            for (x, touch, g) in [(hip, 2.2, 1.0), (back, 3.4, 0.95), (back + 0.05, 1.6, 0.35), (arm, 0.9, 0.34), (head, 0.7, 0.42)] {
                f.blow(x, touch, g);
                f.blow(x + v(0.004, 0.011), touch * 0.5, 0.35 * g);
                // (and an edge of it: shell, on steel)
                f.blow(x + v(0.0, 0.002), 0.18, 0.30 * g);
                f.blow(x + v(0.005, 0.030), 0.14, 0.16 * g);
            }
            a.mix(&f.on(&hopper), 0.74);
            a.mix(&f.on(&whom), 0.80);
            a.thump(hip, 108.0, 52.0, 0.035, 0.09, 0.55);
            a.thump(back, 92.0, 44.0, 0.040, 0.12, 0.72);
            let mut f = a.blank();
            f.blow(arm, 0.5, 1.0);
            f.blow(arm + v(0.05, 0.08), 0.4, 0.5);
            a.mix(&f.on(&limb), 0.34);
            a.hit(head, 0.45, &skull, 0.46);
            // and they slide, to where it is narrowest
            let slide = v(0.55, 0.75);
            let mut q = a.blank();
            let wall = with(a.lump(120.0, 2400.0, 22, 0.022), [spring(23.0, 2.4)]);
            q.rub(head + 0.10, slide, &wall, 0.7, |t| 0.06 + 0.30 * arch(t, slide), |t| 260.0 * during(t, 0.0, slide, 0.08), |t| 1.0 - 0.10 * t);
            q.sharp(500.0, 1.0);
            a.mix(&q, 0.24);
            let mut f = a.blank();
            f.grains(head + 0.10, slide, 190, (0.10, 1.2), 1.0, |t| arch(t, slide));
            a.mix(&f.on(&limb), 0.16);
            let mut f = a.blank();
            f.blow(head + 0.12 + slide, 2.0, 1.0);
            f.blow(head + 0.15 + slide, 0.6, 0.4);
            a.mix(&f.on(&hopper), 0.17);
            a.mix(&f.on(&limb), 0.13);
            a.press(1.5);
            a.hall(WELL);
            a.done(0.95)
        }
        // something with weight to it goes home
        "clunk" => {
            let mut a = t(0.95);
            let (body, rim) = (lean(a.lump(96.0, 2600.0, 28, 0.034), 300.0, -0.35), a.lump(1100.0, 7000.0, 12, 0.022));
            let mut f = a.blank();
            f.blow(0.010, 0.8, 1.0);
            f.blow(0.010 + v(0.024, 0.040), 0.7, 0.4);
            a.mix(&f.on(&body), 0.72);
            f.over(400.0);
            a.hit(0.0095, 0.12, &rim, 0.40);
            a.mix(&f.on(&rim), 0.10);
            a.thump(0.010, 128.0, 56.0, 0.022, 0.055, 0.72);
            a.press(1.3);
            a.hall(FLOOR);
            a.done(0.72)
        }
        // a link against a link
        "clink" => {
            let mut a = t(0.70);
            let (one, other) = (a.hoop(v(2100.0, 2600.0), 0.0060, 13000.0), a.hoop(v(3100.0, 3900.0), 0.0070, 13000.0));
            let mut f = a.blank();
            f.blow(0.006, 0.05, 1.0);
            f.bounces(0.006 + v(0.030, 0.055), 0.036, 0.6, 0.05, 0.55);
            a.mix(&f.on(&one), 0.46);
            a.mix(&f.on(&other), 0.36);
            // (and what the rest of the chain has to say to it)
            let rest = a.lump(620.0, 9000.0, 16, 0.022);
            a.mix(&f.on(&rest), 0.30);
            a.hall(NEAR);
            a.done(0.38)
        }
        // a cube, along a steel floor: it does not go by itself
        "scrape" => {
            let mut a = t(2.3);
            let long = v(1.45, 1.70);
            let u = a.wander(3.1);
            let (floor, under) = (with(a.lump(105.0, 3400.0, 34, 0.014), [spring(v(23.0, 29.0), 2.4)]), a.lump(44.0, 420.0, 14, 0.06));
            let go = |t: f32| (0.60 + 0.40 * u.at(t)) * ramp(t, 0.0, 0.07);
            let mut q = a.blank();
            q.rub(0.004, long, &floor, 0.8, |t| 0.03 + 0.32 * go(t), |t| 420.0 * during(t, 0.0, long, 0.04), |t| 1.0 + 0.09 * u.at(t + 0.5));
            q.sharp(500.0, 1.7);
            a.mix(&q, 0.66);
            let mut f = a.blank();
            f.grains(0.004, long, 480, (0.06, 1.4), 1.0, |t| go(t) * during(t, 0.0, long, 0.05));
            a.mix(&f.on(&floor[..34]), 0.30);
            a.mix(&f.on(&under), 0.40);
            a.air(0.004, long, 1.8, |t| 2400.0 + 700.0 * u.at(t + 0.2), |t| 0.10 * go(t) * during(t, 0.0, long, 0.05));
            // it stops when it is where it is meant to be
            a.hit(0.02 + long, 2.0, &under, 0.55);
            a.hit(0.02 + long, 0.4, &floor[..34], 0.34);
            a.press(1.2);
            a.hall(FLOOR);
            a.done(0.68)
        }
        // a winch takes up: it gathers itself, it hauls, and the brake falls in. (The one that goes on is `winch`)
        "hoist" => {
            let mut a = t(2.6);
            let long = v(1.75, 2.0);
            let speed = |t: f32| 0.25 + 0.75 * ramp(t, 0.0, 0.45) - 0.35 * ramp(t, long - 0.35, long);
            let (case, drum, pawl) = (a.lump(130.0, 2600.0, 28, 0.035), a.lump(52.0, 480.0, 14, 0.07), a.lump(900.0, 6800.0, 14, 0.016));
            let w = a.wander(5.0);
            let go = |t: f32| during(t, 0.0, long, 0.05);
            let mut f = a.blank();
            // teeth on teeth, and none of them cut quite like the next
            f.slips(0.01, long, |t| 168.0 * speed(t), 0.16, 0.45, |t| go(t) * (0.8 + 0.3 * w.at(t)));
            f.slips(0.01, long, |t| 23.0 * speed(t), 0.10, 1.6, |t| 1.5 * go(t));
            a.mix(&f.on(&case), 0.46);
            a.mix(&f.on(&drum), 0.60);
            let mut f = a.blank();
            f.slips(0.04, long, |t| 11.5 * speed(t), 0.06, 0.08, |t| go(t) * (0.7 + 0.3 * w.at(t + 0.4)));
            a.mix(&f.on(&pawl), 0.30);
            let mut q = a.blank();
            let rope = with(a.lump(190.0, 2600.0, 18, 0.02), [spring(17.0, 2.6)]);
            q.rub(0.2, long - 0.3, &rope, 0.5, |t| 0.07 + 0.10 * w.at(t).abs(), |t| 240.0 * during(t, 0.0, long - 0.3, 0.2), |t| 1.0 + 0.08 * t);
            q.sharp(500.0, 1.4);
            a.mix(&q, 0.22);
            a.hit(0.006, 0.12, &pawl, 0.40);
            a.hit(0.02 + long, 0.9, &case, 0.55);
            a.thump(0.02 + long, 120.0, 58.0, 0.02, 0.06, 0.42);
            a.hall(FLOOR);
            a.done(0.66)
        }
        // ---- small things, that somebody is careful with
        // a bead, pushed along a wire to where there are others. They are knuckles
        "bead" => {
            let mut a = t(0.46);
            let (wire, bone) = (a.lump(1900.0, 7200.0, 9, 0.02), a.lump(v(900.0, 1100.0), 6400.0, 13, 0.055));
            let end = v(0.040, 0.052);
            let mut f = a.blank();
            f.slips(0.004, end - 0.006, |_| 190.0, 0.4, 0.06, |t| 0.4 + t / end);
            a.mix(&f.on(&wire), 0.10);
            let mut f = a.blank();
            f.blow(end, 0.10, 1.0);
            f.blow(end + v(0.010, 0.016), 0.09, 0.45);
            f.blow(end + v(0.026, 0.040), 0.08, 0.18);
            a.mix(&f.on(&bone), 0.60);
            a.hall(NEAR);
            a.done(0.50)
        }
        // a button, out of its hole
        "button" => {
            let mut a = t(0.34);
            let (horn, cloth) = (a.lump(1300.0, 6800.0, 9, 0.07), a.lump(170.0, 900.0, 6, 0.16));
            a.air(0.0, 0.10, 1.2, glide(1500.0, 2900.0, 0.05), |t| 0.16 * arch(t, 0.10));
            let at = v(0.022, 0.034);
            a.hit(at, 0.10, &horn, 0.34);
            a.hit(at, 1.4, &cloth, 0.30);
            a.air(at + 0.02, 0.09, 1.1, |_| 2100.0, |t| 0.09 * arch(t, 0.09));
            a.hall(NEAR);
            a.done(0.24)
        }
        // something thin, drawn off a neck
        "silk" => {
            let mut a = t(0.85);
            let long = v(0.42, 0.56);
            let w = a.wander(19.0);
            a.air(0.0, long, 1.1, glide(3300.0, 6200.0, long), |t| 0.30 * arch(t, long).powf(0.6) * (0.75 + 0.25 * w.at(t)));
            a.air(0.0, long, 0.8, glide(900.0, 1700.0, long), |t| 0.10 * arch(t, long));
            // and the end of it, that comes free
            a.air(long - 0.02, 0.09, 1.3, glide(5200.0, 2400.0, 0.06), |t| 0.22 * puff(0.004, 0.014)(t));
            a.hall(NEAR);
            a.done(0.26)
        }
        // a glass in a brass arm: over, and another in front of it
        "glass_flip" => {
            let mut a = t(0.46);
            let (brass, glass) = (a.lump(1200.0, 7600.0, 12, 0.022), a.hoop(v(3000.0, 3700.0), 0.013, 14000.0));
            let at = v(0.050, 0.066);
            a.hit(0.006, 0.07, &brass, 0.30);
            a.air(0.010, at, 0.9, glide(1800.0, 3600.0, at), |t| 0.035 * arch(t, at));
            let mut f = a.blank();
            f.blow(at, 0.05, 1.0);
            f.blow(at + 0.009, 0.05, 0.35);
            a.mix(&f.on(&glass), 0.19);
            a.mix(&f.on(&brass), 0.34);
            a.hall(NEAR);
            a.done(0.32)
        }
        // laces, out of one pair of eyes after another
        "laces" => {
            let mut a = t(1.0);
            let (eye, shoe) = (a.lump(2300.0, 9600.0, 9, 0.03), a.lump(190.0, 1300.0, 9, 0.12));
            let mut x = 0.0;
            for i in 0..5 + take % 2 {
                let (long, g) = (v(0.065, 0.105), v(0.6, 1.0));
                a.air(x, long, 1.0, glide(1700.0, 4200.0, long), |t| 0.26 * g * arch(t, long).powf(0.7));
                a.hit(x + long * 0.9, 0.05, &eye, 0.13 * g);
                if i % 2 == 0 {
                    a.hit(x, 1.6, &shoe, 0.10 * g);
                }
                x += long * v(1.05, 1.35);
            }
            a.hall(NEAR);
            a.done(0.30)
        }
        // cord, round a bundle; and a knot in it
        "rope_pull" => {
            let mut a = t(0.80);
            let long = v(0.22, 0.30);
            let (fibre, knot) = (with(a.lump(230.0, 2400.0, 15, 0.05), [spring(29.0, 2.2)]), a.lump(130.0, 1000.0, 10, 0.11));
            let mut q = a.blank();
            q.rub(0.004, long, &fibre, 0.8, |t| 0.04 + 0.24 * arch(t, long), |t| 430.0 * during(t, 0.0, long, 0.02), |t| 1.0 + 0.25 * t / long);
            q.over(180.0);
            a.mix(&q, 0.34);
            a.air(0.0, long, 1.1, glide(1500.0, 2600.0, long), |t| 0.12 * arch(t, long));
            a.hit(0.010 + long, 1.2, &knot, 0.44);
            a.hall(NEAR);
            a.done(0.40)
        }
        // brass, on brass, that has not been oiled for the sake of the noise it makes
        "creak_brass" => {
            let mut a = t(0.95);
            let long = v(0.40, 0.52);
            let hinge = with(a.lump(v(430.0, 540.0), 5200.0, 9, 0.0065), [spring(31.0, 2.3)]);
            let mut q = a.blank();
            q.rub(0.006, long, &hinge, 0.3, |t| 0.05 + 0.20 * arch(t, long), |t| 760.0 * during(t, 0.0, long, 0.02), |t| 1.0 + 0.20 * arch(t, long));
            q.over(260.0);
            a.mix(&q, 0.5);
            a.hall(NEAR);
            a.done(0.40)
        }
        // a lid, by itself
        "creak_lid" => {
            let mut a = t(1.05);
            let long = v(0.42, 0.55);
            let (hinge, lid) = (with(a.lump(v(240.0, 300.0), 3400.0, 11, 0.012), [spring(23.0, 2.4)]), a.lump(150.0, 1500.0, 12, 0.08));
            let mut q = a.blank();
            q.rub(0.006, long, &hinge, 0.45, |t| 0.05 + 0.20 * arch(t, long), |t| 480.0 * during(t, 0.0, long, 0.02), |t| 1.12 - 0.26 * t / long);
            q.over(140.0);
            a.mix(&q, 0.46);
            a.hit(0.02 + long, 0.9, &lid, 0.34);
            a.hall(FLOOR);
            a.done(0.44)
        }
        // over somebody's shoulder, once, for the dust
        "brush_stroke" => {
            let mut a = t(0.62);
            let long = v(0.26, 0.34);
            let (cloth, hair) = (a.lump(190.0, 1100.0, 8, 0.15), a.lump(1600.0, 7800.0, 12, 0.07));
            a.air(0.0, long, 1.2, glide(1800.0, 3400.0, long), |t| 0.34 * arch(t, long).powf(0.7));
            a.air(0.0, long, 0.8, |_| 620.0, |t| 0.16 * arch(t, long));
            let mut f = a.blank();
            f.grains(0.0, long, 170, (0.05, 0.3), 1.0, |t| arch(t, long));
            a.mix(&f.on(&hair), 0.12);
            a.hit(0.004, 2.2, &cloth, 0.22);
            a.hall(NEAR);
            a.done(0.30)
        }
        // somebody is waiting, and has fingers of steel
        "drum_fingers" => {
            let mut a = t(1.0);
            let (edge, tip) = (a.lump(420.0, 4800.0, 18, 0.045), a.lump(1700.0, 8600.0, 9, 0.03));
            let (mut f, mut x) = (a.blank(), 0.008);
            for i in 0..8 {
                // (the little one first; and then all of it once more)
                let g = [0.50, 0.62, 0.80, 1.0][i % 4] * v(0.85, 1.0);
                f.blow(x, 0.14, g);
                x += if i % 4 == 3 { v(0.15, 0.21) } else { v(0.050, 0.066) };
            }
            a.mix(&f.on(&edge), 0.50);
            a.mix(&f.on(&tip), 0.24);
            a.hall(NEAR);
            a.done(0.38)
        }
        // ---- things that count
        // one step of something as heavy as a door, and as exact as a clock
        "tock" => {
            let mut a = t(1.1);
            let (wheel, tooth) = (lean(a.lump(120.0, 2800.0, 28, 0.045), 400.0, -0.2), a.lump(900.0, 6800.0, 14, 0.024));
            let next = 0.010 + v(0.034, 0.046);
            let mut f = a.blank();
            f.blow(0.010, 0.10, 1.0);
            f.blow(next, 0.09, 0.45);
            a.mix(&f.on(&tooth), 0.46);
            let mut f = a.blank();
            f.blow(0.010, 0.7, 1.0);
            f.blow(next, 0.6, 0.4);
            a.mix(&f.on(&wheel), 0.72);
            a.thump(0.010, 150.0, 68.0, 0.016, 0.045, 0.50);
            a.press(1.2);
            a.hall(FLOOR);
            a.done(0.66)
        }
        // one note, out of a long pipe with a lid on it. It is as good as they are; and none of them is quite in tune with the others
        "pipe_note" => {
            let mut a = t(2.0);
            let f0 = [73.4, 82.4, 87.3, 98.0, 110.0][take as usize % 5] * v(0.985, 1.015);
            let long = v(1.05, 1.25);
            let (w, u) = (a.wander(5.5), a.wander(2.0));
            let up = |t: f32| ramp(t, 0.0, 0.11) * (1.0 - ramp(t, long, long + 0.22));
            for (k, g, late) in [(1.0, 0.52, 0.0), (3.0, 0.22, 0.03), (5.0, 0.085, 0.05), (7.0, 0.030, 0.06), (2.0, 0.045, 0.0), (4.0, 0.020, 0.0)] {
                let mut p = v(0.0, 1.0);
                for i in 0..((long + 0.25) * RATE) as usize {
                    let t = i as f32 / RATE;
                    // (it is a little flat until there is wind enough)
                    p += f0 * k * (1.0 - 0.025 * (-t / 0.05).exp() + 0.0015 * w.at(t)) / RATE;
                    a.add(i, (p.fract() * TAU).sin() * g * up(t - late).max(0.0) * (0.84 + 0.10 * u.at(t) + 0.06 * w.at(t + k * 0.13)));
                }
            }
            // the wind at the lip of it, before there is a note and with it
            for (k, g) in [(3.0, 0.16), (7.0, 0.13), (17.0, 0.12)] {
                a.air(0.0, long + 0.3, 0.45, |_| f0 * k, |t| g * (up(t) + 2.0 * puff(0.012, 0.05)(t)));
            }
            a.hall(Hall { wet: 0.36, ..FLOOR });
            a.done(0.36)
        }
        // ---- wire and chain
        // wire, that is drawn over one pulley after another, as long as it comes
        "wire_run" => {
            let mut a = t(1.9);
            let long = v(1.35, 1.55);
            let u = a.wander(2.4);
            let go = |t: f32| during(t, 0.0, long, 0.10) * (0.82 + 0.18 * u.at(t));
            let (comb, wheel, drum) = (a.lump(1500.0, 9200.0, 16, 0.02), a.lump(400.0, 4200.0, 18, 0.024), a.lump(62.0, 640.0, 16, 0.07));
            a.air(0.0, long, 1.1, |t| 3500.0 * (0.8 + 0.4 * go(t)), |t| 0.20 * go(t));
            a.air(0.0, long, 1.6, |t| 6800.0 * (0.8 + 0.3 * go(t)), |t| 0.09 * go(t));
            let mut f = a.blank();
            f.slips(0.004, long, |t| 14.0 + 18.0 * go(t), 0.30, 0.06, |t| 0.3 + 0.7 * go(t));
            a.mix(&f.on(&comb), 0.36);
            f.slips(0.004, long, |t| 3.0 + 6.0 * go(t), 0.12, 0.4, |t| 1.6 * go(t));
            a.mix(&f.on(&wheel), 0.40);
            let mut f = a.blank();
            f.slips(0.004, long, |t| 12.0 + 24.0 * go(t), 0.14, 2.4, go);
            a.mix(&f.on(&drum), 0.40);
            a.hall(FLOOR);
            a.done(0.52)
        }
        // and then it does not come any more. It is tight, and it gets tighter
        "wire_taut" => {
            let mut a = t(1.7);
            let long = v(0.85, 1.05);
            let up = |t: f32| 1.0 + 1.25 * ramp(t, 0.0, 0.20) + 0.22 * t / long;
            // (a string of steel, and stiff: its overtones lie wider apart the higher they are)
            let f0 = v(66.0, 78.0);
            let string: Vec<Mode> = (1..18).map(|k| { let k = k as f32; let f = f0 * k * (1.0 + 0.0016 * k * k).sqrt(); Mode(f, fall(f, 0.0035), v(0.4, 1.0) / k.sqrt()) }).collect();
            let mut f = a.blank();
            f.blow(0.006, 0.5, 1.0);
            f.slips(0.02, long, |t| 16.0 + 30.0 * t, 0.7, 0.10, |t| 0.25 + 0.35 * t / long);
            // (how high it lies changes while it rings, so it is rubbed, and only just)
            let mut q = a.blank();
            let (w, z) = (q.wander(7.0), q.wander(3.0));
            q.rub(0.004, long, &with(string, [spring(15.0, 3.4)]), 0.9, |t| 0.16 * (1.0 + 0.6 * w.at(t)), |t| 390.0 * during(t, 0.0, long, 0.02) * (1.0 + 0.5 * z.at(t)), up);
            q.over(120.0).sharp(420.0, 3.2);
            a.mix(&q, 0.50);
            let (block, frame) = (a.lump(700.0, 7200.0, 16, 0.02), lean(a.lump(80.0, 1500.0, 20, 0.04), 200.0, -0.3));
            a.mix(&f.on(&block), 0.42);
            a.hit(0.006, 1.6, &frame, 0.62);
            a.thump(0.006, 130.0, 60.0, 0.02, 0.05, 0.42);
            a.hall(FLOOR);
            a.done(0.64)
        }
        // some ells of chain, over a wheel, and then the brake. (The one that goes on is `chain_run`)
        "chain_haul" => {
            let mut a = t(2.0);
            let long = v(1.05, 1.25);
            let (one, other, guide, wheel) = (a.hoop(v(980.0, 1150.0), 0.014, 11000.0), a.hoop(v(1500.0, 1800.0), 0.013, 11000.0), a.lump(150.0, 3200.0, 26, 0.026), a.lump(56.0, 320.0, 12, 0.08));
            let (mut f, mut g, mut x, mut i) = (a.blank(), a.blank(), 0.008, 0u32);
            while x < long {
                let (d, k) = (1.0 / (8.0 + 6.0 * ramp(x, 0.0, 0.4)), v(0.5, 1.0));
                (if i % 2 == 0 { &mut f } else { &mut g }).blow(x, 0.10, k);
                x += d * v(0.90, 1.10);
                i += 1;
            }
            let mut all = f.clone();
            all.lay(&g, 0.0, 1.0);
            a.mix(&f.on(&one), 0.36);
            a.mix(&g.on(&other), 0.32);
            all.under(1600.0);
            a.mix(&all.on(&guide), 0.50);
            a.mix(&all.on(&wheel), 0.42);
            a.hit(0.03 + long, 0.4, &guide, 0.62);
            a.hit(0.03 + long, 0.10, &one, 0.26);
            a.hall(FLOOR);
            a.done(0.54)
        }
        // ---- the polite ones, upstairs
        // a finger of china, on shell
        "porcelain" => {
            let mut a = t(0.60);
            let (cup, whom) = (a.hoop(v(2300.0, 2900.0), 0.0075, 14000.0), a.shell(420.0, 1900.0, 8));
            let finger = a.lump(3400.0, 11000.0, 7, 0.016);
            let mut f = a.blank();
            f.blow(0.007, 0.06, 1.0);
            // (one after the other, as one lays a hand on somebody)
            for i in 0..2 + take % 2 {
                f.blow(0.007 + (i + 1) as f32 * v(0.022, 0.034), 0.07, v(0.3, 0.7));
            }
            a.mix(&f.on(&with(cup, finger)), 0.42);
            a.mix(&f.on(&whom), 0.40);
            a.hall(NEAR);
            a.done(0.44)
        }
        // a cloth, over something that has been polished before
        "wipe" => {
            let mut a = t(0.95);
            let long = v(0.55, 0.70);
            let turn = long * v(0.42, 0.55);
            let go = |t: f32| if t < turn { arch(t, turn) } else { 0.8 * arch(t - turn, long - turn) };
            a.air(0.0, long, 1.0, |t| 900.0 + 1000.0 * go(t), |t| 0.36 * go(t));
            a.air(0.0, long, 0.7, |t| 420.0 + 260.0 * go(t), |t| 0.22 * go(t));
            let mut q = a.blank();
            let glaze = with(a.lump(v(980.0, 1300.0), 4600.0, 5, 0.012), [spring(37.0, 1.8)]);
            q.rub(turn * 0.35, turn * 0.6, &glaze, 0.3, |t| 0.10 + 0.20 * arch(t, turn * 0.6), |t| 900.0 * during(t, 0.0, turn * 0.6, 0.03), |t| 1.0 + 0.5 * t);
            q.over(700.0);
            a.mix(&q, 0.10);
            a.hall(NEAR);
            a.done(0.30)
        }
        // wire, round a wrist, and round itself: every half turn it is tighter
        "wire_twist" => {
            let mut a = t(1.05);
            let strand = with(a.lump(v(820.0, 1000.0), 7600.0, 10, 0.012), [spring(39.0, 2.0)]);
            let jaw = a.lump(1100.0, 6800.0, 12, 0.03);
            let mut x = 0.008;
            for i in 0..4 {
                let (mut q, long) = (a.blank(), v(0.085, 0.120));
                q.rub(x, long, &strand, 0.5, |t| 0.04 + 0.26 * arch(t, long), |t| (700.0 + 330.0 * i as f32) * during(t, 0.0, long, 0.015), |t| 1.0 + 0.10 * i as f32 + 0.10 * t / long);
                q.over(350.0);
                a.mix(&q, 0.34 + 0.06 * i as f32);
                a.hit(x, 0.09, &jaw, 0.22);
                x += long + v(0.070, 0.105);
            }
            a.hall(NEAR);
            a.done(0.42)
        }
        // bristles, stiff and wet, there and back
        "scrub" => {
            let mut a = t(1.05);
            let (whom, bristle) = (a.shell(260.0, 2100.0, 14), a.lump(1700.0, 9800.0, 18, 0.05));
            let mut x = 0.004;
            let mut f = a.blank();
            for i in 0..4 + take % 2 {
                let (long, g) = (v(0.115, 0.165), v(0.7, 1.0));
                let up = i % 2 == 0;
                f.grains(x, long, 240, (0.04, 0.35), g, |t| arch(t, long));
                a.air(x, long, 1.5, |t| (if up { 3000.0 } else { 2300.0 }) + 1500.0 * arch(t, long), |t| 0.42 * g * arch(t, long));
                a.air(x, long, 0.9, |_| if up { 760.0 } else { 600.0 }, |t| 0.24 * g * arch(t, long));
                x += long * v(0.98, 1.12);
            }
            a.mix(&f.on(&bristle), 0.30);
            a.mix(&f.on(&whom), 0.30);
            for _ in 0..14 {
                a.bubble(v(0.02, x), v(500.0, 1500.0), 0.3, v(0.003, 0.007), v(0.02, 0.08));
            }
            a.hall(NEAR);
            a.done(0.42)
        }
        // ---- the one that was there before
        // it opens: ribs, one after another, like the sticks of a fan
        "bone_fan" => {
            let mut a = t(2.4);
            let n = 15 + take as usize % 5;
            let mut x = 0.008;
            let mut low = a.blank();
            for i in 0..n {
                let k = i as f32 / n as f32;
                // each of them is a little shorter than the one before it
                let rib = a.lump(330.0 + 330.0 * k, 3400.0 + 1500.0 * k, 11, 0.052);
                let g = 0.35 + 0.65 * arch(k + 0.12, 1.24) * v(0.7, 1.0);
                let mut f = a.blank();
                f.blow(x, 0.30, 1.0);
                f.blow(x + v(0.004, 0.010), 0.20, 0.45);
                a.mix(&f.on(&rib), 0.80 * g);
                low.blow(x, 3.0, g);
                x += (0.085 - 0.050 * arch(k, 1.0)) * v(0.8, 1.2);
            }
            let wall = a.lump(48.0, 380.0, 14, 0.08);
            a.mix(&low.on(&wall), 0.32);
            let (long, u) = (x, a.wander(5.0));
            let mut q = a.blank();
            let sinew = with(a.lump(105.0, 1400.0, 20, 0.05), [spring(16.0, 2.6)]);
            q.rub(0.02, long, &sinew, 0.7, |t| 0.05 + 0.20 * arch(t, long), |t| 230.0 * during(t, 0.0, long, 0.1), |t| 0.9 + 0.25 * t / long);
            q.sharp(500.0, 0.8);
            a.mix(&q, 0.22);
            a.air(0.0, long + 0.3, 1.0, |t| 520.0 + 260.0 * u.at(t), |t| 0.10 * during(t, 0.0, long + 0.3, 0.2));
            a.hall(WELL);
            a.done(0.72)
        }
        // plates, one lapped over the other, come out like a drawer: they are wet, and there are teeth on the underside
        "tongue" => {
            let mut a = t(2.1);
            let long = v(1.15, 1.40);
            let u = a.wander(3.0);
            let go = |t: f32| during(t, 0.0, long, 0.12) * (0.8 + 0.2 * u.at(t));
            let mut q = a.blank();
            let bed = with(a.lump(82.0, 1500.0, 24, 0.06), [spring(v(17.0, 21.0), 2.5)]);
            q.rub(0.004, long, &bed, 0.9, |t| 0.05 + 0.26 * go(t), |t| 280.0 * during(t, 0.0, long, 0.05), |t| 0.94 + 0.12 * u.at(t + 0.5));
            q.sharp(520.0, 0.9);
            a.mix(&q, 0.60);
            let (tooth, plate) = (a.lump(620.0, 5200.0, 14, 0.06), a.lump(150.0, 1100.0, 12, 0.07));
            let mut f = a.blank();
            f.slips(0.006, long, |t| 6.0 + 10.0 * go(t), 0.14, 0.34, |t| 0.3 + 0.7 * go(t));
            a.mix(&f.on(&tooth), 0.60);
            a.mix(&f.on(&plate), 0.36);
            for _ in 0..46 {
                let x = v(0.02, long + 0.1);
                a.bubble(x, v(120.0, 300.0) * v(1.0, 2.6), v(0.05, 0.5), v(0.006, 0.016), v(0.03, 0.15) * go(x).max(0.2));
            }
            a.air(0.0, long, 1.0, |t| 900.0 + 400.0 * u.at(t), |t| 0.10 * go(t));
            a.hit(0.02 + long, 2.4, &plate, 0.42);
            a.thump(0.02 + long, 92.0, 48.0, 0.03, 0.08, 0.40);
            a.hall(WELL);
            a.done(0.62)
        }
        // out, and there is a great deal of it. Whoever stands there feels it on their face
        "old_breath" => {
            let mut a = t(4.6);
            let long = v(3.2, 3.7);
            let (w, u) = (a.wander(1.6), a.wander(5.0));
            let out = |t: f32| ramp(t, 0.0, 0.35 * long) * (1.0 - ramp(t, 0.42 * long, long));
            // something in the way of it that flaps
            let wide = |t: f32| { let k = glide(1.0, 0.70, long)(t) * (1.0 + 0.07 * w.at(t)); [168.0 * k, 455.0 * k, 1080.0 * k] };
            let mut q = a.blank();
            q.throat(0.0, long, |t| 25.0 - 9.0 * t / long + 2.0 * u.at(t), |t| out(t) * (0.85 + 0.15 * u.at(t + 0.4)), 0.72, 1.0, wide);
            a.mix(&q, 0.62);
            a.air(0.0, long, 1.6, glide(520.0, 210.0, long), |t| 0.42 * out(t) * (0.8 + 0.2 * u.at(t)));
            a.air(0.0, long, 1.3, glide(1900.0, 900.0, long), |t| 0.10 * out(t) * (0.7 + 0.3 * w.at(t + 0.3)));
            // and the chest that it comes from
            let mut f = a.blank();
            f.grit(0.0, long, 1.0, |t| out(t) * (0.8 + 0.2 * w.at(t)));
            f.about(0.5, |t| 38.0 - 9.0 * t / long);
            a.mix(&f, 0.50);
            for _ in 0..26 {
                let x = v(0.2, long);
                a.bubble(x, v(110.0, 420.0), v(0.1, 0.5), v(0.008, 0.02), v(0.02, 0.09) * out(x));
            }
            a.hall(WELL);
            a.done(0.80)
        }
        // it may be nothing. But it has a beginning, and a middle, and it shuts its mouth at the end of it
        "old_word" => {
            let mut a = t(3.4);
            let slow = v(0.92, 1.12);
            // (a mouth twice as large as ours: every place where it rings lies half as high)
            const UH: [f32; 3] = [345.0, 655.0, 1330.0];
            const MM: [f32; 3] = [138.0, 590.0, 1180.0];
            const AH: [f32; 3] = [430.0, 700.0, 1400.0];
            let to = |a: [f32; 3], b: [f32; 3], k: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k);
            let from = [AH, UH][take as usize % 2];
            // something that shuts, far back, and opens
            let bone = a.lump(300.0, 2600.0, 16, 0.06);
            let mut f = a.blank();
            f.blow(0.008, 0.35, 1.0);
            f.blow(0.031, 0.25, 0.6);
            a.mix(&f.on(&bone), 0.34);
            let (shut, end) = (1.00 * slow, 1.95 * slow);
            let high = |t: f32| 49.0 + 9.0 * ramp(t, 0.05, 0.5 * slow) - 17.0 * ramp(t, 0.6 * slow, end);
            let mut q = a.blank();
            q.throat(0.035, end, high, |t| ramp(t, 0.10, 0.34) * (1.0 - 0.45 * ramp(t, shut * 0.85, shut * 1.15)) * (1.0 - ramp(t, end * 0.72, end)), 0.10, 0.9, |t| to(from, MM, ramp(t, shut * 0.80, shut * 1.15)));
            q.sharp(300.0, 2.6).sharp(700.0, 3.4);
            a.mix(&q, 0.80);
            // the breath that goes before it, and with it
            let mut q = a.blank();
            q.throat(0.035, end, |_| 21.0, |t| ramp(t, 0.0, 0.06) * (1.0 - 0.75 * ramp(t, 0.10, 0.4)) * (1.0 - ramp(t, shut * 0.8, shut * 1.1)), 1.0, 1.0, |_| [430.0, 820.0, 1650.0]);
            a.mix(&q, 0.26);
            // the same an octave under it, that one has in one's stomach
            let mut q = a.blank();
            q.throat(0.035, end, |t| high(t) * 0.5, |t| ramp(t, 0.15, 0.6) * (1.0 - ramp(t, end * 0.65, end)), 0.0, 1.0, |_| [62.0, 170.0, 420.0]);
            a.mix(&q, 0.42);
            a.hall(Hall { wet: 0.60, ..WELL });
            a.done(0.80)
        }
        _ => return on_and_on(name, seed),
    })
}

// ---------------------------------------------------------------------------------------- on and on

/// Whatever goes on until it is told to stop: machines, and then the place itself, from the lowest floor, from a gallery, and from the shop.
pub const ONGOING: &[&str] = &[
    "winch", "grinder", "furnace_roar", "drum_turn", "chain_run", "belt_run", "jets", "brushes", "saw_run", "hum_coil", "engine_breath", "fan_big", "molten_bubble", "reel", "clockwork", "treadle", "hangers", "plant_deep", "plant_well", "plant_front",
];

fn on_and_on(name: &str, seed: u64) -> Option<Vec<i16>> {
    let mut g = Rng::new(seed ^ 0x60);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Strip::endless(s, seed);
    Some(match name {
        // it hauls. Teeth on teeth, a drum, and a rope that is never quite happy where it lies
        "winch" => {
            let mut a = t(7.0);
            let (case, drum, pawl) = (lean(a.lump(150.0, 4200.0, 34, 0.030), 500.0, 0.35), a.lump(44.0, 420.0, 16, 0.07), a.lump(800.0, 6400.0, 14, 0.018));
            let (w, slow) = (a.wander(3.0), a.wander(0.6));
            // (none of the teeth was cut quite like the next: one hears the wheel come round)
            let tooth: Vec<f32> = (0..19).map(|_| v(0.45, 1.0)).collect();
            let speed = |t: f32| 1.0 + 0.05 * slow.at(t);
            let mut f = a.blank();
            f.cogs(|t| 83.0 * speed(t), 0.13, 0.5, |t, i| tooth[i % 19] * (0.85 + 0.25 * w.at(t)));
            f.cogs(|t| 11.0 * speed(t), 0.10, 1.8, |t, _| 1.6 + 0.6 * w.at(t));
            a.mix(&f.on(&case), 0.62);
            a.mix(&f.on(&drum), 0.44);
            let mut f = a.blank();
            f.cogs(|t| 4.4 * speed(t), 0.07, 0.09, |_, i| 0.6 + 0.4 * tooth[i * 7 % 19]);
            a.mix(&f.on(&pawl), 0.20);
            let mut x = v(0.0, 0.8);
            while x < 6.6 {
                let long = v(0.35, 0.9);
                a.once(x, long, v(0.14, 0.30), |o| {
                    let rope = with(o.lump(170.0, 2800.0, 18, 0.02), [spring(17.0, 2.6)]);
                    let u = o.wander(4.0);
                    o.rub(0.0, long, &rope, 0.5, |t| 0.07 + 0.08 * u.at(t), |t| 230.0 * during(t, 0.0, long, 0.10), |t| 1.0 + 0.10 * u.at(t + 0.2));
                    o.sharp(500.0, 1.4).swell(|t| during(t, 0.0, long, 0.08));
                });
                x += v(0.5, 1.3);
            }
            a.haze(1.6, |_| 1400.0, |t| 0.020 * (1.0 + 0.4 * w.at(t + 0.4)));
            a.hall(FLOOR);
            a.done(0.52)
        }
        // two shafts with hooks on them, against each other, not fast; and there is something between them
        "grinder" => {
            let mut a = t(9.0);
            let (case, whom, steel, low) = (a.lump(75.0, 1900.0, 30, 0.04), a.shell(180.0, 3400.0, 28), a.lump(600.0, 6400.0, 20, 0.018), a.lump(31.0, 190.0, 12, 0.09));
            let (load, bite, slow) = (a.wander(1.3), a.wander(3.7), a.wander(0.45));
            let hard = |t: f32| (0.35 + 0.45 * load.at(t) + 0.45 * bite.at(t)).clamp(0.12, 1.0);
            // it labours: the harder it bites the slower it goes
            let speed = |t: f32| 1.0 - 0.16 * hard(t) + 0.03 * slow.at(t);
            let tooth: Vec<f32> = (0..13).map(|_| v(0.4, 1.0)).collect();
            let mut f = a.blank();
            f.cogs(|t| 41.0 * speed(t), 0.12, 1.3, |t, i| tooth[i % 13] * (0.55 + 0.75 * hard(t)));
            f.cogs(|t| 137.0 * speed(t), 0.20, 0.35, |t, _| 0.10 + 0.20 * hard(t));
            a.mix(&f.on(&case), 0.55);
            a.mix(&f.on(&low), 0.70);
            let mut f = a.blank();
            f.grains(0.0, 9.0, 3600, (0.07, 1.5), 1.0, |t| hard(t).powf(1.7));
            a.mix(&f.on(&whom), 0.62);
            a.mix(&f.on(&steel), 0.22);
            for i in 0..7 {
                let long = v(0.18, 0.55);
                a.once(i as f32 * 1.25 + v(0.0, 0.9), long, v(0.05, 0.14), |o| {
                    let edge = with(o.lump(640.0, 5600.0, 9, 0.006), [spring(37.0, 2.3)]);
                    let u = o.wander(7.0);
                    o.rub(0.0, long, &edge, 0.4, |t| 0.20 + 0.13 * u.at(t), |t| 1100.0 * during(t, 0.0, long, 0.04), |t| 1.0 + 0.06 * u.at(t + 0.3));
                    o.over(420.0).swell(|t| during(t, 0.0, long, 0.04));
                });
            }
            a.haze(1.7, |_| 2600.0, |t| 0.012 + 0.030 * hard(t));
            a.press(1.2);
            a.hall(FLOOR);
            a.done(0.66)
        }
        // the heart of the place. It draws in air and it says so, and there is no telling when it will do it again
        "furnace_roar" => {
            let mut a = t(12.0);
            fire(&mut a);
            // brick, that moves a little in the heat
            let mut f = a.blank();
            f.grains(0.0, 12.0, 160, (0.05, 0.8), 1.0, |_| 1.0);
            let brick = a.lump(380.0, 4600.0, 18, 0.05);
            a.mix(&f.on(&brick), 0.085);
            a.press(1.2);
            a.hall(Hall { wet: 0.22, hum: 0.05, ..WELL });
            a.done(0.62)
        }
        // gravel, taken up and let fall, taken up and let fall
        "drum_turn" => {
            let mut a = t(11.0);
            let (bit, drum, low) = (a.lump(1000.0, 10500.0, 30, 0.045), a.lump(68.0, 2600.0, 44, 0.026), a.lump(27.0, 160.0, 10, 0.10));
            // so many lifters, and no two of them have quite as much on them
            let n = 14;
            let lifts: Vec<(f32, f32, f32)> = (0..n).map(|i| ((i as f32 + v(-0.16, 0.16)) * 11.0 / n as f32, v(0.45, 1.0), v(0.26, 0.42))).collect();
            let falls = |t: f32| lifts.iter().map(|(x, g, d)| { let k = (t - x).rem_euclid(11.0); g * puff(0.13, *d)(k) }).sum::<f32>().min(1.0);
            let mut f = a.blank();
            f.grains(0.0, 11.0, 6200, (0.05, 0.36), 1.0, |t| 0.10 + 0.90 * falls(t));
            a.mix(&f.on(&bit), 0.36);
            f.grains(0.0, 11.0, 210, (0.4, 1.6), 5.0, |t| 0.08 + 0.92 * falls(t));
            f.under(2600.0);
            a.mix(&f.on(&drum), 0.62);
            a.haze(1.7, |t| 3200.0 + 700.0 * falls(t), |t| 0.012 + 0.030 * falls(t));
            // it lies on rollers, and they are not round either
            let w = a.wander(5.0);
            let mut f = a.blank();
            f.cogs(|_| 6.8, 0.05, 7.0, |t, i| (0.5 + 0.3 * w.at(t)) * if i % 5 == 0 { 1.4 } else { 1.0 });
            f.grit(0.0, 11.0, 0.10, |t| 0.8 + 0.2 * w.at(t));
            a.mix(&f.on(&low), 0.44);
            a.hall(FLOOR);
            a.done(0.54)
        }
        // a chain over a wheel. Every second link lies on its side
        "chain_run" => {
            let mut a = t(8.0);
            let (guide, wheel) = (a.lump(150.0, 3200.0, 28, 0.024), a.lump(46.0, 300.0, 12, 0.08));
            let (w, slow) = (a.wander(2.2), a.wander(0.5));
            let speed = |t: f32| 7.4 * (1.0 + 0.04 * slow.at(t));
            let link: Vec<f32> = (0..80).map(|_| v(0.45, 1.0)).collect();
            // (and they have not all worn alike: there are four sorts of them by now)
            for (k, hz) in [(0, v(960.0, 1100.0)), (1, v(1480.0, 1700.0)), (2, v(1180.0, 1330.0)), (3, v(1800.0, 2100.0))] {
                let mut f = a.blank();
                f.cogs(speed, 0.07, 0.10, |_, i| if (i * 7 + i / 5) % 4 == k { link[i % 80] } else { 0.0 });
                let sort = a.hoop(hz, 0.014, 11000.0);
                a.mix(&f.on(&sort), 0.32);
            }
            let mut all = a.blank();
            all.cogs(speed, 0.06, 0.6, |t, i| link[(i * 3 + 1) % 80] * (0.85 + 0.2 * w.at(t)));
            // and what hangs from it rattles
            let (mut f, bits) = (a.blank(), a.lump(1300.0, 9000.0, 14, 0.02));
            f.cogs(|_| 17.0, 0.9, 0.07, |t, i| link[(i * 7) % 80] * (0.5 + 0.5 * w.at(t)).max(0.0));
            a.mix(&f.on(&bits), 0.12);
            a.mix(&all.on(&guide), 0.50);
            a.mix(&all.on(&wheel), 0.42);
            let mut f = a.blank();
            f.grit(0.0, 8.0, 1.0, |t| 0.7 + 0.3 * w.at(t));
            a.mix(&f.on(&guide), 0.10);
            a.hall(FLOOR);
            a.done(0.50)
        }
        // slats, over rollers
        "belt_run" => {
            let mut a = t(8.0);
            let (slat, bed, low) = (a.lump(260.0, 3000.0, 20, 0.055), a.lump(95.0, 1200.0, 22, 0.04), a.lump(36.0, 210.0, 10, 0.10));
            let w = a.wander(2.0);
            let each: Vec<f32> = (0..37).map(|_| v(0.35, 1.0)).collect();
            let mut f = a.blank();
            f.cogs(|_| 5.6, 0.05, 0.45, |t, i| each[i % 37] * (0.9 + 0.2 * w.at(t)));
            f.cogs(|_| 5.6, 0.12, 0.30, |_, i| 0.45 * each[(i * 5 + 3) % 37]);
            a.mix(&f.on(&slat), 0.40);
            a.mix(&f.on(&bed), 0.40);
            let mut f = a.blank();
            f.grit(0.0, 8.0, 1.0, |t| 0.8 + 0.2 * w.at(t + 0.3));
            f.cogs(|_| 21.0, 0.12, 3.0, |t, _| 5.0 + 2.0 * w.at(t));
            a.mix(&f.on(&low), 0.22);
            a.mix(&f.on(&bed), 0.24);
            // a roller that nobody has oiled
            for i in 0..5 {
                let long = v(0.14, 0.30);
                a.once(i as f32 * 1.6 + v(0.0, 1.1), long, v(0.05, 0.10), |o| {
                    let pin = with(o.lump(1150.0, 5200.0, 6, 0.007), [spring(43.0, 2.0)]);
                    o.rub(0.0, long, &pin, 0.4, |t| 0.06 + 0.16 * arch(t, long), |t| 820.0 * during(t, 0.0, long, 0.03), |t| 1.0 + 0.12 * arch(t, long));
                    o.over(700.0).swell(|t| during(t, 0.0, long, 0.03));
                });
            }
            a.haze(1.4, |_| 2100.0, |t| 0.012 * (1.0 + 0.3 * w.at(t)));
            a.hall(FLOOR);
            a.done(0.40)
        }
        // water, out of a ring that goes up and down, on tiles and on whoever stands there
        "jets" => {
            let mut a = t(7.0);
            let (ring, w, u) = (a.wander(0.45), a.wander(6.0), a.wander(19.0));
            // the pump has three cylinders, and one of them is tired
            let push = |t: f32| { let p = t * 6.0; [1.0, 0.72, 0.94][p as usize % 3] * (0.80 + 0.20 * (p.fract() * PI).sin()) };
            // (it is another sound on a back than in the air, and it goes from one to the other)
            let on = |t: f32| 0.5 + 0.5 * ring.at(t);
            a.haze(1.8, |t| 2700.0 + 2300.0 * on(t), |t| 0.30 * push(t) * (0.78 + 0.14 * w.at(t) + 0.08 * u.at(t)));
            a.haze(1.3, |t| 820.0 + 560.0 * on(t), |t| 0.46 * push(t + 0.02) * (1.15 - 0.55 * on(t)) * (0.76 + 0.14 * w.at(t + 0.4) + 0.10 * u.at(t + 0.2)));
            a.haze(1.1, |_| 300.0, |t| 0.30 * push(t + 0.03) * (0.7 + 0.3 * w.at(t + 0.8)));
            let (whom, tiles) = (a.shell(170.0, 1900.0, 18), a.lump(1300.0, 8000.0, 16, 0.06));
            let mut f = a.blank();
            f.grains(0.0, 7.0, 5200, (0.06, 0.7), 1.0, |t| 0.7 + 0.3 * w.at(t));
            a.mix(&f.on(&whom), 0.44);
            a.mix(&f.on(&tiles), 0.24);
            // and the drain
            for _ in 0..90 {
                a.bubble(v(0.0, 7.0), v(120.0, 260.0) * v(1.0, 2.4), v(0.05, 0.25), v(0.008, 0.022), v(0.04, 0.16));
            }
            a.hall(FLOOR);
            a.done(0.44)
        }
        // bristles on wheels, against shell
        "brushes" => {
            let mut a = t(6.0);
            let turns: Vec<(f32, f32)> = [7.5f32, 6.1667, 9.0].iter().map(|hz| (*hz, v(0.0, 1.0))).collect();
            let (w, slow) = (a.wander(4.0), a.wander(0.7));
            for (i, (hz, from)) in turns.iter().enumerate() {
                // (each of them has a place where it is worn)
                let by = |t: f32| 0.16 + 0.84 * (0.5 + 0.5 * ((t * hz + from) * TAU).sin()).powf(1.6);
                a.haze(1.5, |t| [2700.0, 3900.0, 5400.0][i] + 500.0 * w.at(t), |t| [0.30, 0.24, 0.15][i] * by(t) * (0.8 + 0.2 * slow.at(t + i as f32)));
                a.haze(0.9, |_| [620.0, 840.0, 1100.0][i], |t| [0.18, 0.15, 0.08][i] * by(t));
            }
            let whom = a.shell(230.0, 2600.0, 18);
            let mut f = a.blank();
            f.grains(0.0, 6.0, 3800, (0.05, 0.4), 1.0, |t| 0.55 + 0.35 * w.at(t + 0.5));
            a.mix(&f.on(&whom), 0.30);
            let (motor, mut f) = (a.lump(140.0, 1500.0, 14, 0.05), a.blank());
            f.cogs(|t| 146.0 * (1.0 + 0.035 * slow.at(t)), 0.20, 0.6, |t, i| [1.0, 0.7, 0.85, 0.6, 0.95][i % 5] * (0.9 + 0.2 * w.at(t)));
            a.mix(&f.on(&motor), 0.12);
            a.hall(FLOOR);
            a.done(0.38)
        }
        // a wheel with teeth that has nothing between them yet
        "saw_run" => {
            let mut a = t(6.0);
            let (w, u) = (a.wander(1.4), a.wander(9.0));
            let turn = 48.5;
            // the air in the gaps of it whistles, but never for long on the same note; and it wobbles, as often as it goes round
            let wobble = |t: f32| 0.70 + 0.30 * (t * turn * TAU).sin();
            for (k, blunt, g) in [(36.0, 0.050, 0.34), (36.5, 0.090, 0.22), (72.0, 0.060, 0.12), (108.0, 0.080, 0.05)] {
                a.haze(blunt, |t| turn * k * (1.0 + 0.012 * w.at(t) + 0.004 * u.at(t)), |t| g * wobble(t) * (0.75 + 0.25 * u.at(t + 0.3)));
            }
            a.haze(1.8, |_| 3600.0, |t| 0.13 * wobble(t));
            a.haze(1.2, |_| 900.0, |t| 0.10 * (0.8 + 0.2 * u.at(t)));
            let (blade, case) = (a.lump(640.0, 7600.0, 16, 0.006), a.lump(72.0, 1500.0, 26, 0.045));
            let mut f = a.blank();
            f.cogs(|_| turn, 0.05, 1.1, |t, i| (0.8 + 0.2 * w.at(t)) * if i % 2 == 0 { 1.0 } else { 0.8 });
            f.cogs(|_| turn * 11.0, 0.18, 0.25, |t, _| 0.16 + 0.05 * u.at(t));
            a.mix(&f.on(&case), 0.42);
            let mut f = a.blank();
            f.grit(0.0, 6.0, 1.0, wobble);
            a.mix(&f.on(&blade), 0.14);
            a.hall(FLOOR);
            a.done(0.42)
        }
        // current, in a coil that is a little loose
        "hum_coil" => {
            let mut a = t(6.0);
            let (w, u, z) = (a.wander(0.5), a.wander(2.3), a.wander(17.0));
            let part = [(1.0, 1.0), (2.0, 0.50), (3.0, 0.62), (4.0, 0.30), (5.0, 0.30), (6.0, 0.33), (7.0, 0.17), (8.0, 0.15), (9.0, 0.12), (11.0, 0.10), (13.0, 0.07)].map(|(k, g)| (k, g, v(0.0, 1.0), v(0.0, 6.0)));
            for i in 0..a.s.len() {
                let x = i as f32 / RATE;
                let load = 0.82 + 0.13 * w.at(x) + 0.05 * u.at(x);
                let turn = (i % 320) as f32 / 320.0;
                a.s[i] = part.iter().map(|(k, g, from, at)| ((turn * k + from).fract() * TAU).sin() * g * (load + 0.14 * k.sqrt() * u.at(x + at))).sum::<f32>();
            }
            // the plates of it knock, twice in every turn of the current, when it is asked for more
            let mut f = a.blank();
            f.cogs(|_| 100.0, 0.02, 0.16, |t, i| (0.35 + 0.65 * w.at(t) + 0.35 * z.at(t)).max(0.0) * if i % 2 == 0 { 1.0 } else { 0.72 });
            let tin = a.lump(420.0, 6800.0, 18, 0.035);
            a.mix(f.on(&tin).press(2.5), 0.85);
            let sway = |t: f32| (t * 50.0 * TAU).sin().abs().powi(3);
            a.haze(1.4, |_| 6400.0, |t| 0.10 * sway(t) * (0.8 + 0.2 * u.at(t)));
            a.hall(NEAR);
            a.done(0.36)
        }
        // an engine, that breathes: in, and out, sixteen times a minute. It is not out of breath
        "engine_breath" => {
            const LONG: f32 = 11.25;
            let mut a = t(LONG);
            let (block, valve, low) = (a.lump(42.0, 620.0, 24, 0.07), a.lump(700.0, 5200.0, 14, 0.035), a.lump(24.0, 95.0, 8, 0.12));
            // when each begins, how long it draws in, how long it lets go, and how deep it is
            let each: Vec<[f32; 4]> = (0..3).map(|i| [i as f32 * 3.75 + v(-0.10, 0.10), v(1.34, 1.52), v(1.70, 1.95), v(0.86, 1.0)]).collect();
            let within = |t: f32| each.iter().map(|e| ((t - e[0]).rem_euclid(LONG), e)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, &each[0]));
            let draws = |t: f32| { let (k, e) = within(t); arch(k.min(e[1]), e[1]).powf(1.15) * e[3] };
            let gives = |t: f32| { let (k, e) = within(t); let k = (k - e[1] - 0.10).max(0.0); if k < e[2] { ramp(k, 0.0, 0.22) * (1.0 - ramp(k, 0.35, e[2])) * e[3] } else { 0.0 } };
            let (w, u) = (a.wander(7.0), a.wander(15.0));
            // under it, it goes on: a stroke, and a stroke, slower when it has to lift its own chest
            let mut f = a.blank();
            let stroke: Vec<f32> = (0..6).map(|_| v(0.62, 1.0)).collect();
            f.cogs(|t| 10.6 + 2.2 * gives(t) - 2.4 * draws(t), 0.035, 4.0, |t, i| stroke[i % 6] * (0.80 + 0.35 * draws(t)));
            a.mix(&f.on(&block), 0.66);
            a.mix(&f.on(&low), 0.66);
            f.over(300.0);
            let mut f = a.blank();
            f.cogs(|t| 10.6 + 2.2 * gives(t) - 2.4 * draws(t), 0.06, 0.16, |_, i| stroke[(i + 2) % 6]);
            a.mix(&f.on(&valve), 0.075);
            // in, through something narrow; and out, through something wide
            a.haze(0.75, |t| 560.0 + 520.0 * draws(t), |t| 0.40 * draws(t) * (0.84 + 0.16 * w.at(t)));
            a.haze(1.2, |t| 1500.0 + 900.0 * draws(t), |t| 0.14 * draws(t) * (0.8 + 0.2 * u.at(t)));
            a.haze(0.9, |t| 190.0 + 210.0 * gives(t), |t| 0.72 * gives(t) * (0.82 + 0.18 * w.at(t + 0.3)));
            a.haze(1.1, |t| 520.0 + 480.0 * gives(t), |t| 0.30 * gives(t) * (0.78 + 0.22 * u.at(t + 0.4)));
            a.haze(1.7, |_| 1900.0, |t| 0.008 * (1.0 + 0.3 * w.at(t + 0.6)));
            // and between the two a flap of leather that falls to, as in whatever breathes for somebody who cannot
            let (mut f, flap) = (a.blank(), a.lump(170.0, 1900.0, 14, 0.11));
            for e in &each {
                for (x, g) in [(e[1] + 0.05, 1.0), (e[1] + 0.074, 0.35), (-0.03, 0.45)] {
                    f.blow((e[0] + x).rem_euclid(LONG), 1.1, g * e[3]);
                }
            }
            a.mix(&f.on(&flap), 0.30);
            a.hall(FLOOR);
            a.done(0.54)
        }
        // four blades as long as somebody is tall. One feels each of them go by
        "fan_big" => {
            let mut a = t(8.0);
            let (w, u) = (a.wander(0.6), a.wander(5.0));
            const BLADES: f32 = 11.5;
            let worn: [f32; 4] = [1.0, 0.86, 0.94, 0.78];
            let by = |t: f32| { let p = t * BLADES; worn[p as usize % 4] * (0.5 - 0.5 * (p.fract() * TAU).cos()).powf(1.5) };
            let (duct, case) = (lean(a.lump(27.0, 290.0, 18, 0.11), 60.0, 0.5), a.lump(120.0, 1500.0, 22, 0.045));
            let mut f = a.blank();
            f.cogs(|_| BLADES, 0.02, 15.0, |t, i| worn[i % 4] * (0.95 + 0.08 * w.at(t)));
            a.mix(&f.on(&duct), 0.38);
            a.haze(1.2, |_| 150.0, |t| 0.62 * (0.35 + 0.65 * by(t)));
            a.haze(1.4, |t| 430.0 + 60.0 * w.at(t), |t| 0.42 * (0.25 + 0.75 * by(t + 0.012)) * (0.9 + 0.1 * u.at(t)));
            a.haze(1.7, |_| 1700.0, |t| 0.13 * (0.30 + 0.70 * by(t + 0.02)) * (0.9 + 0.1 * u.at(t + 0.3)));
            // what turns it
            let mut f = a.blank();
            f.cogs(|_| 100.0, 0.01, 1.6, |t, _| 0.9 + 0.1 * w.at(t));
            f.cogs(|_| 2.875, 0.02, 1.2, |_, _| 4.0);
            a.mix(&f.on(&case), 0.13);
            a.hall(FLOOR);
            a.done(0.50)
        }
        // steel, that simmers. It is thick, and what comes up through it takes its time
        "molten_bubble" => {
            let mut a = t(11.0);
            let (w, slow) = (a.wander(3.0), a.wander(0.4));
            a.haze(1.1, |_| 84.0, |t| 0.24 * (0.75 + 0.25 * slow.at(t)));
            a.haze(1.3, |t| 310.0 + 90.0 * w.at(t), |t| 0.055 * (0.75 + 0.25 * w.at(t + 0.3)));
            a.haze(1.6, |t| 3900.0 + 800.0 * slow.at(t), |t| 0.028 * (0.8 + 0.2 * w.at(t)));
            let pot = a.lump(42.0, 520.0, 18, 0.10);
            let mut f = a.blank();
            for i in 0..27 {
                let x = (i as f32 + v(-0.45, 0.45)) * 11.0 / 27.0 + 0.3;
                let (big, g) = (v(0.0, 1.0f32).powi(2), v(0.45, 1.0));
                let hz = 118.0 - 74.0 * big;
                // it swells, and it breaks; and then the skin of it falls back
                a.bubble(x, hz, v(0.06, 0.20), 0.030 + 0.045 * big, 0.44 * g);
                a.bubble(x + 0.02, hz * v(1.9, 2.4), 0.12, 0.018, 0.15 * g);
                a.air(x + 0.045 + 0.05 * big, 0.12, 1.1, glide(780.0, 330.0, 0.05), |t| 0.16 * g * puff(0.004, 0.016)(t));
                f.blow(x + 0.05 + 0.05 * big, 6.0, g);
                for _ in 0..5 {
                    a.air(x + v(0.06, 0.55), 0.03, 1.8, |_| 5600.0, |t| 0.05 * g * (-t / 0.004).exp());
                }
            }
            a.mix(&f.on(&pot), 0.36);
            for _ in 0..130 {
                a.bubble(v(0.0, 11.0), v(130.0, 420.0), v(0.04, 0.20), v(0.010, 0.022), v(0.02, 0.10));
            }
            a.hall(Hall { wet: 0.26, ..FLOOR });
            a.done(0.46)
        }
        // wire is wound up, over pulleys and through a comb. It is coming out of somebody, and it does not come evenly
        "reel" => {
            let mut a = t(8.0);
            let (tug, w) = (a.wander(1.1), a.wander(7.0));
            let speed = |t: f32| 1.0 + 0.24 * tug.at(t);
            let (comb, wheel, drum) = (a.lump(1500.0, 9200.0, 16, 0.02), a.lump(420.0, 4200.0, 16, 0.022), a.lump(58.0, 640.0, 18, 0.06));
            let mut f = a.blank();
            f.cogs(|t| 23.0 * speed(t), 0.30, 0.06, |t, i| [1.0, 0.5, 0.75, 0.4, 0.9][i % 5] * (0.8 + 0.3 * w.at(t)));
            a.mix(&f.on(&comb), 0.24);
            f.cogs(|t| 6.2 * speed(t), 0.10, 0.4, |t, i| 2.6 * [1.0, 0.6, 0.8][i % 3] * (0.9 + 0.2 * w.at(t + 0.2)));
            a.mix(&f.on(&wheel), 0.30);
            let mut f = a.blank();
            f.cogs(|t| 31.0 * speed(t), 0.12, 2.2, |t, _| 0.8 + 0.2 * w.at(t + 0.5));
            f.cogs(|t| 1.9 * speed(t), 0.05, 3.0, |_, i| if i % 2 == 0 { 3.4 } else { 2.2 });
            a.mix(&f.on(&drum), 0.44);
            // the wire itself
            a.haze(1.1, |t| 3700.0 * speed(t), |t| 0.085 * speed(t).powi(2) * (0.75 + 0.25 * w.at(t)));
            a.haze(1.6, |t| 7000.0 * speed(t), |t| 0.040 * (0.7 + 0.3 * w.at(t + 0.4)));
            for i in 0..5 {
                let long = v(0.22, 0.50);
                a.once(i as f32 * 1.6 + v(0.0, 1.0), long, v(0.07, 0.14), |o| {
                    let caught = with(o.lump(420.0, 4600.0, 12, 0.010), [spring(29.0, 2.4)]);
                    let u = o.wander(8.0);
                    o.rub(0.0, long, &caught, 0.5, |t| 0.13 + 0.09 * u.at(t), |t| 640.0 * during(t, 0.0, long, 0.05), |t| 1.0 + 0.22 * t / long);
                    o.over(240.0).swell(|t| during(t, 0.0, long, 0.05));
                });
            }
            a.hall(FLOOR);
            a.done(0.42)
        }
        // a clock, with more to count than hours
        "clockwork" => {
            let mut a = t(8.0);
            let (tick, tock, plate, case) = (a.lump(1500.0, 8800.0, 14, 0.022), a.lump(1050.0, 6200.0, 14, 0.024), a.lump(340.0, 2600.0, 16, 0.04), a.lump(150.0, 900.0, 12, 0.13));
            let w = a.wander(2.0);
            let (mut one, mut other, mut both) = (a.blank(), a.blank(), a.blank());
            for i in 0..16 {
                // (it limps a little, as they do)
                let x = i as f32 * 0.5 + if i % 2 == 1 { 0.022 } else { 0.0 } + 0.01 + v(-0.001, 0.001);
                let f = if i % 2 == 0 { &mut one } else { &mut other };
                f.blow(x, 0.07, v(0.85, 1.0));
                f.blow(x + 0.011, 0.06, v(0.3, 0.45));
                f.blow(x + 0.034, 0.09, v(0.12, 0.2));
                both.blow(x, 0.5, v(0.8, 1.0));
            }
            a.mix(&one.on(&tick), 0.36);
            a.mix(&other.on(&tock), 0.36);
            a.mix(&both.on(&plate), 0.30);
            a.mix(&both.on(&case), 0.34);
            // and all that is behind it, which is finer
            let mut f = a.blank();
            f.cogs(|_| 27.0, 0.14, 0.06, |t, i| [0.8, 0.45, 0.6][i % 3] * (0.8 + 0.3 * w.at(t)));
            f.cogs(|_| 6.0, 0.05, 0.10, |_, i| if i % 4 == 0 { 1.1 } else { 0.6 });
            a.mix(&f.on(&tick), 0.075);
            a.mix(&f.on(&plate), 0.050);
            a.haze(0.8, |_| 310.0, |t| 0.010 * (1.0 + 0.3 * w.at(t)));
            a.hall(NEAR);
            a.done(0.44)
        }
        // a sewing table, that is trodden by nobody
        "treadle" => {
            let mut a = t(8.0);
            let (wood, iron, wheel) = (a.lump(130.0, 1700.0, 20, 0.07), a.lump(520.0, 5200.0, 16, 0.026), a.lump(240.0, 2400.0, 14, 0.04));
            let w = a.wander(1.5);
            const TREADS: f32 = 1.25;
            // (heel, toe: it is not the same going down as coming up)
            let mut f = a.blank();
            f.cogs(|_| TREADS * 2.0, 0.035, 0.8, |t, i| if i % 2 == 0 { 1.0 } else { 0.55 } * (0.85 + 0.2 * w.at(t)));
            a.mix(&f.on(&wood), 0.44);
            let mut f = a.blank();
            f.cogs(|_| TREADS * 2.0, 0.030, 0.09, |t, i| if i % 2 == 0 { 0.6 } else { 1.0 } * (0.85 + 0.2 * w.at(t + 0.4)));
            f.cogs(|_| TREADS * 6.0, 0.05, 0.07, |_, i| [0.32, 0.20, 0.26][i % 3]);
            a.mix(&f.on(&iron), 0.22);
            // a belt of leather, and a wheel that runs on
            let by = |t: f32| 0.55 + 0.45 * (t * TREADS * TAU).sin();
            a.haze(1.0, |t| 520.0 + 240.0 * by(t), |t| 0.055 * (0.35 + 0.65 * by(t)));
            let mut f = a.blank();
            f.cogs(|_| TREADS * 24.0, 0.12, 0.3, |t, i| [1.0, 0.7, 0.85, 0.6][i % 4] * (0.5 + 0.5 * by(t)));
            a.mix(&f.on(&wheel), 0.10);
            for i in 0..5 {
                let long = v(0.16, 0.26);
                a.once((i * 2) as f32 / TREADS + v(0.1, 0.5), long + 0.3, v(0.03, 0.07), |o| {
                    let pin = with(o.lump(560.0, 3600.0, 7, 0.009), [spring(33.0, 2.2)]);
                    o.rub(0.0, long, &pin, 0.4, |t| 0.05 + 0.16 * arch(t, long), |t| 620.0 * during(t, 0.0, long, 0.03), |t| 1.0 + 0.12 * arch(t, long));
                    o.over(320.0);
                });
            }
            a.hall(NEAR);
            a.done(0.34)
        }
        // a cloakroom without an end. Nothing in it is still, for something has always just gone past
        "hangers" => {
            let mut a = t(12.0);
            let (w, u) = (a.wander(0.6), a.wander(2.0));
            let mut hooks = a.blank();
            let mut knocks = a.blank();
            for i in 0..46 {
                let (x, g) = ((i as f32 + v(-0.9, 0.9)) * 12.0 / 46.0 + 1.0, v(0.15, 1.0));
                hooks.blow(x, 0.07, g);
                if v(0.0, 1.0) < 0.6 {
                    hooks.blow(x + v(0.03, 0.11), 0.06, 0.4 * g);
                }
                // (and what hangs there touches what hangs beside it)
                if v(0.0, 1.0) < 0.55 {
                    knocks.blow(x + v(0.05, 0.40), v(0.3, 0.8), v(0.2, 1.0));
                }
            }
            for hz in [v(900.0, 1100.0), v(1350.0, 1650.0)] {
                let hook = a.bar(hz, 0.010, 10000.0);
                a.mix(&hooks.on(&hook), 0.20);
            }
            let (arm, rail) = (a.shell(320.0, 2400.0, 14), a.lump(110.0, 1300.0, 18, 0.03));
            a.mix(&knocks.on(&arm), 0.26);
            a.mix(&hooks.on(&rail), 0.10);
            for i in 0..7 {
                let long = v(0.3, 0.7);
                a.once(i as f32 * 12.0 / 7.0 + v(0.0, 1.2), long + 0.3, v(0.03, 0.09), |o| {
                    let ring = with(o.lump(480.0, 4600.0, 9, 0.008), [spring(19.0, 2.4)]);
                    let u = o.wander(3.0);
                    o.rub(0.0, long, &ring, 0.4, |t| 0.09 + 0.05 * u.at(t), |t| 420.0 * during(t, 0.0, long, 0.06), |t| 1.0 + 0.16 * arch(t, long));
                    o.over(300.0);
                });
            }
            a.haze(0.9, |t| 340.0 + 90.0 * w.at(t), |t| 0.026 * (0.7 + 0.3 * u.at(t)));
            a.hall(FLOOR);
            a.done(0.36)
        }
        // ---- the place itself
        "plant_deep" | "plant_well" | "plant_front" => return Some(place(name, t(12.0), seed)),
        _ => return None,
    })
}

/// A great fire behind brick, on a strip that goes round: how it pushes, and how it roars on what it has pushed.
fn fire(a: &mut Strip) {
    let secs = a.secs();
    // what one takes for breathing: it pushes the air out of the hall, and the air comes back
    let mut huff = a.blank();
    huff.grit(0.0, secs, 1.0, |_| 1.0);
    huff.about(0.16, |_| 29.0);
    let k = 1.0 / huff.top();
    huff.swell(|_| k);
    let (deep, w, u, z, q) = (a.wander(0.58), a.wander(1.1), a.wander(6.0), a.wander(11.0), a.wander(0.7));
    let breath = |t: f32| 0.66 + 0.20 * deep.at(t) + 0.12 * w.at(t);
    let mut b = a.blank();
    b.haze(1.0, |t| 58.0 + 11.0 * w.at(t), |t| 0.60 * breath(t));
    b.haze(1.1, |t| 122.0 + 32.0 * w.at(t + 0.5), |t| 0.86 * breath(t) * (0.72 + 0.28 * u.at(t)));
    b.haze(1.3, |t| 285.0 + 90.0 * u.at(t), |t| 0.74 * breath(t).powf(1.5) * (0.60 + 0.40 * u.at(t + 0.3)));
    b.haze(1.5, |t| 760.0 + 260.0 * q.at(t), |t| 0.32 * breath(t).powi(2) * (0.56 + 0.44 * z.at(t)));
    b.haze(1.6, |t| 2100.0 + 500.0 * q.at(t + 0.8), |t| 0.075 * breath(t).powi(2) * (0.62 + 0.38 * z.at(t + 0.2)));
    for (s, h) in b.s.iter_mut().zip(&huff.s) {
        *s *= 1.0 + 0.60 * h;
    }
    a.lay(&b, 0.0, 1.0);
    a.lay(&huff, 0.0, 0.26);
    a.haze(1.8, |t| 5200.0 + 900.0 * q.at(t + 0.4), |t| 0.030 * breath(t) * (0.8 + 0.2 * u.at(t + 0.7)));
}

/// Somebody, too far off to be understood: so many syllables one after the other, as anybody speaks. `high` is what they speak at.
fn talk(a: &mut Strip, at: f32, high: f32, n: usize, loud: f32, calls: bool) {
    const MOUTHS: [[f32; 3]; 5] = [[760.0, 1240.0, 2550.0], [520.0, 1780.0, 2500.0], [320.0, 2200.0, 2900.0], [470.0, 880.0, 2400.0], [350.0, 780.0, 2250.0]];
    let (mut x, mut from) = (at, MOUTHS[a.r.below(5)]);
    let size = if high > 160.0 { 1.12 } else { 0.96 };
    for i in 0..n {
        let to = MOUTHS[a.r.below(5)];
        let long = if calls { a.r.range(0.30, 0.75) } else { a.r.range(0.10, 0.24) };
        let hz = high * (1.14 - 0.26 * i as f32 / n as f32 + a.r.range(-0.10, 0.10));
        let g = loud * a.r.range(0.55, 1.0);
        a.throat(x, long, |t| hz * (1.0 - 0.12 * t / long), |t| g * arch(t, long).powf(0.7), 0.12, if calls { 0.5 } else { 0.25 }, |t| [0, 1, 2].map(|q| (from[q] + (to[q] - from[q]) * t / long) * size));
        from = to;
        x += long * a.r.range(0.92, 1.1) + if a.r.chance(0.18) { a.r.range(0.10, 0.35) } else { a.r.range(0.0, 0.05) };
    }
}

/// All of it together, and how far away each of them is. Nothing in it stands out: whoever stays there would hear it come round again.
fn place(name: &str, mut a: Strip, seed: u64) -> Vec<i16> {
    let secs = a.secs();
    let mut g = Rng::new(seed ^ 0x91);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let (deep, front) = (name == "plant_deep", name == "plant_front");
    // what one hears of it straight, and what has been round the walls first
    let (mut near, mut far) = (a.blank(), a.blank());
    // ---- the fire: here, or all that way down, or behind a wall
    let mut f = a.blank();
    fire(&mut f);
    f.under(if deep { 1500.0 } else if front { 210.0 } else { 420.0 });
    if deep { near.mix(&f, 0.44) } else { far.mix(&f, if front { 0.20 } else { 0.36 }) }
    // ---- the hammer. Nobody hears it that is not waiting for the next one
    let (body, frame) = (a.lump(36.0, 260.0, 14, 0.07), a.lump(90.0, 900.0, 24, 0.02));
    let n = if front { 9 } else { 7 };
    let blows: Vec<(f32, f32)> = (0..n).map(|i| ((i as f32 + v(0.08, 0.86)) * secs / n as f32, v(0.62, 1.0))).collect();
    let mut f = a.blank();
    for (x, g) in &blows {
        f.blow(*x, 4.0, *g);
        f.blow(x + v(0.10, 0.15), 3.0, 0.2 * g);
    }
    let mut o = f.on(&body);
    for (x, g) in &blows {
        o.thump(*x, 82.0, 34.0, 0.05, 0.17, 2.4 * g);
    }
    let top = o.top();
    o.mix(&f.on(&frame), top * 0.50);
    o.under(if deep { 460.0 } else if front { 210.0 } else { 800.0 });
    (if front { &mut near } else { &mut far }).mix(&o, if deep || front { 0.62 } else { 0.40 });
    // ---- chain, over a wheel, somewhere
    let (link, guide, wide) = (a.hoop(v(1050.0, 1350.0), 0.014, 7000.0), a.lump(170.0, 2600.0, 24, 0.022), a.wander(0.6));
    let each: Vec<f32> = (0..53).map(|_| v(0.35, 1.0)).collect();
    let mut f = a.blank();
    f.cogs(|t| 6.6 * (1.0 + 0.05 * wide.at(t)), 0.10, 0.12, |t, i| each[i % 53] * (0.75 + 0.3 * wide.at(t + 0.4)));
    let mut o = f.on(&with(link, guide));
    o.under(if deep { 1800.0 } else if front { 480.0 } else { 3400.0 });
    far.mix(&o, if deep { 0.34 } else if front { 0.14 } else { 0.32 });
    near.mix(&o, if deep { 0.13 } else if front { 0.03 } else { 0.20 });
    // ---- the building, which carries all that
    let mut o = a.blank();
    for i in 0..5 {
        let long = v(0.9, 1.9);
        o.once((i as f32 + v(0.1, 0.7)) * secs / 5.0, long + 0.3, v(0.6, 1.0), |o| {
            let beam = with(o.lump(66.0, 1100.0, 20, 0.014), [spring(13.0, 2.6)]);
            let w = o.wander(3.0);
            o.rub(0.0, long, &beam, 0.3, |t| 0.12 + 0.07 * w.at(t), |t| 210.0 * during(t, 0.0, long, 0.2), |t| 1.0 - 0.14 * t / long);
            o.sharp(300.0, 1.8).swell(|t| during(t, 0.0, long + 0.3, 0.25));
        });
    }
    o.under(if front { 300.0 } else { 1500.0 });
    far.mix(&o, if front { 0.20 } else { 0.28 });
    if deep {
        // what is being cooked there
        let mut f = a.blank();
        for i in 0..20 {
            let x = (i as f32 + v(-0.4, 0.4)) * secs / 20.0 + 0.3;
            let (hz, g) = (v(48.0, 120.0), v(0.4, 1.0));
            f.bubble(x, hz, v(0.06, 0.20), 0.050, 0.5 * g);
            f.air(x + 0.07, 0.12, 1.1, glide(700.0, 320.0, 0.05), |t| 0.16 * g * puff(0.004, 0.018)(t));
        }
        near.mix(&f, 0.20);
        // something comes down all those floors, and lands
        for _ in 0..15 {
            far.bubble(v(0.0, secs), v(620.0, 1700.0), v(0.02, 0.08), v(0.008, 0.016), v(0.05, 0.17));
        }
        // a valve, somewhere up there, and another
        let mut f = a.blank();
        for i in 0..6 {
            let (long, hz, g) = (v(0.6, 2.0), v(2300.0, 3300.0), v(0.7, 1.0));
            f.air((i as f32 + v(0.0, 0.9)) * secs / 6.0, long, 1.6, glide(hz, hz * 0.55, long), |t| g * puff(0.10, long * 0.28)(t));
        }
        far.mix(&f, 0.070);
        far.haze(1.7, |_| 2600.0, |t| 0.007 * (1.0 + 0.4 * wide.at(t)));
        // and it is not all machinery. Whoever works down there does not talk about it
        let (mut f, w) = (a.blank(), a.wander(3.0));
        for x in [v(0.8, 1.6), v(6.7, 7.5)] {
            let long = v(3.6, 4.4);
            f.throat(x, long, |t| 19.0 - 4.0 * t / long, |t| ramp(t, 0.0, 0.4 * long) * (1.0 - ramp(t, 0.45 * long, long)), 0.80, 1.0, |t| [130.0, 310.0, 760.0].map(|f| f * (1.0 + 0.10 * w.at(t + x))));
        }
        far.mix(&f, 0.40);
    } else {
        // ---- people. One can hear that they are, and that is all
        let mut f = a.blank();
        let who: Vec<(f32, f32)> = (0..6).map(|i| (if i % 2 == 0 { v(96.0, 128.0) } else { v(178.0, 226.0) }, v(0.45, 1.0) * if i % 3 == 0 { 1.0 } else { 0.55 })).collect();
        for (high, loud) in &who {
            let mut x = v(0.0, 2.0);
            while x < secs - 0.4 {
                let n = 3 + (v(0.0, 1.0) * 8.0) as usize;
                talk(&mut f, x, *high, n, *loud, false);
                x += n as f32 * 0.21 + v(0.7, 2.8);
            }
        }
        // (and some of them call)
        for i in 0..5 {
            talk(&mut f, (i as f32 + v(0.0, 0.9)) * secs / 5.0, v(140.0, 250.0), 2, 0.34, true);
        }
        f.under(if front { 560.0 } else { 1700.0 });
        far.mix(&f, if front { 0.13 } else { 0.38 });
    }
    if name == "plant_well" {
        // the draught, that comes up it
        let (w, u) = (a.wander(0.5), a.wander(1.7));
        near.haze(0.8, |t| 230.0 + 70.0 * w.at(t), |t| 0.060 * (0.75 + 0.25 * u.at(t)));
        near.haze(0.5, |t| 610.0 + 130.0 * w.at(t + 0.5), |t| 0.016 * (0.7 + 0.3 * u.at(t + 0.3)));
        // steel on steel, on every floor; and somebody's bolts
        let mut f = a.blank();
        for i in 0..17 {
            let x = (i as f32 + v(0.0, 0.9)) * secs / 17.0;
            f.bounces(x, v(0.03, 0.12), 0.5, v(0.09, 0.5), v(0.25, 1.0));
        }
        for x in [v(1.6, 3.4), v(7.4, 9.6)] {
            f.slips(x, v(0.7, 1.1), |_| 24.0, 0.06, 0.2, |_| 0.45);
        }
        let steel = a.lump(260.0, 4200.0, 34, 0.014);
        let mut o = f.on(&steel);
        o.under(3400.0);
        far.mix(&o, 0.40);
    }
    if front {
        // ---- the pane is close, and it trembles after every blow. That is what one looks up at
        let pane = a.lump(700.0, 6800.0, 20, 0.022);
        let mut f = a.blank();
        for (x, g) in &blows {
            f.slips(x + 0.030, 0.34, |t| 96.0 - 60.0 * t, 0.35, 0.10, |t| g * (-t / 0.085).exp());
        }
        near.mix(&f.on(&pane), 0.13);
        // the wall hums, for on the other side of it everything is bolted to everything
        let (wall, mut f, w) = (a.lump(47.0, 330.0, 20, 0.035), a.blank(), a.wander(0.8));
        f.cogs(|_| 25.0, 0.06, 5.0, |t, i| [1.0, 0.7, 0.85, 0.6][i % 4] * (0.8 + 0.25 * w.at(t)));
        f.grit(0.0, secs, 0.6, |t| 0.8 + 0.2 * w.at(t + 0.5));
        near.mix(&f.on(&wall), 0.13);
    }
    let dry = far.clone();
    far.hall(Hall { wet: 1.0, ..WELL });
    far.lay(&dry, 0.0, if front { -0.6 } else { -0.8 });
    near.hall(if front { NEAR } else { Hall { wet: 0.4, ..WELL } });
    a.lay(&far, 0.0, 1.0);
    a.lay(&near, 0.0, 1.0);
    a.press(1.15);
    a.done(match name { "plant_deep" => 0.52, "plant_well" => 0.42, _ => 0.36 })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fit, known};
    use super::*;

    fn close(a: &[i16], secs: f32) -> Strip {
        Strip { s: a.iter().take((secs * RATE) as usize).map(|v| *v as f32 / 32768.0).collect(), r: Rng::new(1), round: false }
    }
    /// How much of it lies under `f`, 0 .. 1.
    fn share(s: &Strip, f: f32) -> f32 {
        let power = |s: &Strip| s.s.iter().map(|v| v * v).sum::<f32>();
        power(s.clone().under(f)) / power(s).max(1e-12)
    }

    /// Every one of them is there and is heard; it is over when it is over, and silent on both sides; it is never twice the same.
    #[test]
    fn it_is_all_there_and_it_ends() {
        for n in ONCE {
            let v: Vec<Vec<i16>> = (0..4).map(|k| fit(n, k * 7)).collect();
            for v in &v {
                let (secs, top) = (v.len() as f32 / RATE, v.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0));
                assert!(secs < 5.0 && (6000..32000).contains(&top), "{n}: {secs} s, {top}");
                assert!(v[0].abs() < 900 && v[v.len() - 160..].iter().all(|x| x.abs() < 30), "{n} does not begin or end in silence");
            }
            assert!(v[0] != v[1] && v[1] != v[2] && v[0] != v[3], "{n} is always the same");
        }
        assert!(make("nothing", 0).is_none() && make("thud", 0).is_none());
    }
    /// What goes on has no seam, and nothing in it that would be heard to come round again.
    #[test]
    fn what_goes_on_has_no_end() {
        for n in ONGOING {
            assert!(super::super::round(n) && !ONCE.contains(n), "{n}");
            for take in 0..2 {
                let v = fit(n, take);
                let secs = v.len() as f32 / RATE;
                assert!((4.0..=12.01).contains(&secs), "{n} lasts {secs}");
                let mut step: Vec<i32> = v.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).collect();
                step.sort_unstable();
                let seam = (v[0] as i32 - v[v.len() - 1] as i32).abs();
                assert!(seam <= step[step.len() * 999 / 1000] + 60, "{n}: {seam} at the seam");
                // (an eighth of it is as loud as another; only what breathes, breathes)
                let part: Vec<f32> = v.chunks(v.len() / 8).take(8).map(|p| (p.iter().map(|x| (*x as f32).powi(2)).sum::<f32>() / p.len() as f32).sqrt()).collect();
                let (lo, hi) = part.iter().fold((f32::MAX, 0.0f32), |(a, b), p| (a.min(*p), b.max(*p)));
                assert!(hi < lo * 3.0, "{n} goes from {lo} to {hi}");
            }
        }
    }
    /// Three tons are three tons: most of a heavy blow is felt, and there is a crack in front of it. And what is small has nothing under it.
    #[test]
    fn what_is_heavy_is_heavy() {
        for n in ["press_slam", "drop_hammer", "hatch", "drop_heavy", "clunk"] {
            for take in 0..6 {
                let a = close(&fit(n, take), 9.0);
                assert!(share(&a, 200.0) > 0.45, "{n} {take}: only {} of it is low", share(&a, 200.0));
            }
        }
        for n in ["press_slam", "drop_hammer", "hatch"] {
            let a = close(&fit(n, 0), 0.3);
            let when = |s: &Strip| s.s.iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).map_or(0, |m| m.0);
            let (crack, body) = (when(a.clone().over(2500.0)), when(a.clone().under(150.0)));
            assert!(crack < body && crack < (0.025 * RATE) as usize, "{n}: the crack of it at {crack}, the weight at {body}");
        }
        for n in ["aperture", "needle", "clink", "bead", "silk", "glass_flip", "porcelain"] {
            assert!(share(&close(&fit(n, 0), 9.0), 200.0) < 0.06, "{n} is too heavy");
        }
    }
    /// Steam goes out broad, and falls as it goes.
    #[test]
    fn steam_falls() {
        for n in ["steam_burst", "quench_hiss", "hydraulic"] {
            let v = fit(n, 1);
            let late = close(&v[(0.45 * RATE) as usize..], 0.3);
            let early = close(&v[(0.02 * RATE) as usize..], 0.12);
            let high = |s: &Strip| { let mut s = s.clone(); s.over(600.0); 1.0 - share(&s, 3000.0) };
            assert!(high(&early) > high(&late) * 1.1, "{n}: {} and then {}", high(&early), high(&late));
        }
    }
    /// The machines ask for their noises by name, and nobody would notice a slip of the pen: a name that nobody has made is a quiet tick. And what goes on is
    /// for `Rig::hum`; asked for in `Rig::heard` it would never stop.
    #[test]
    fn machines_ask_for_what_there_is() {
        use crate::world::rig::{self, Beat};
        for r in rig::all() {
            if let Some((n, _)) = r.hum {
                assert!(known(n) && super::super::round(n), "{} hums \"{n}\", and that does not go on", r.calls);
            }
            for b in (0..=255).flat_map(|what| (0..=255).map(move |arg| Beat::of(what, arg, 1.0))) {
                for h in (r.heard)(&b) {
                    assert!(known(h.1), "{} asks for \"{}\", and nobody has made it", r.calls, h.1);
                    assert!(!super::super::round(h.1), "{} asks for \"{}\", and that would never stop", r.calls, h.1);
                }
            }
        }
    }
}
