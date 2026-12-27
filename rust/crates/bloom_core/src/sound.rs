//! Every sound in the game, made from noise, springs and air.

use crate::rng::{hash_str, Rng};
use std::f32::consts::{PI, TAU};

pub const RATE: f32 = 32000.0;

/// A strip of tape being recorded onto.
struct Tape {
    s: Vec<f32>,
    r: Rng,
}

impl Tape {
    fn new(secs: f32, seed: u64) -> Tape {
        Tape { s: vec![0.0; (secs * RATE) as usize], r: Rng::new(seed) }
    }
    fn span(&self, at: f32, secs: f32) -> (usize, usize) {
        let a = ((at * RATE) as usize).min(self.s.len());
        (a, (a + (secs * RATE) as usize).min(self.s.len()))
    }
    /// Air through a narrowing gap: noise in a band that slides from `f0` to `f1`.
    #[allow(clippy::too_many_arguments)]
    fn hiss(&mut self, at: f32, secs: f32, f0: f32, f1: f32, q: f32, att: f32, gain: f32) {
        let (a, b) = self.span(at, secs);
        let (mut low, mut band) = (0.0f32, 0.0f32);
        let n = (secs * RATE).max(1.0);
        for i in a..b {
            let t = (i - a) as f32 / n;
            let f = f0 * (f1 / f0).powf(t);
            let k = (2.0 * (PI * f / RATE).sin()).min(0.95);
            let x = self.r.range(-1.0, 1.0);
            low += k * band;
            let high = x - low - q * band;
            band += k * high;
            let secs_in = (i - a) as f32 / RATE;
            let e = (secs_in / att.max(1e-4)).min(1.0) * (1.0 - t).powi(2);
            self.s[i] += band * e * gain * q.sqrt();
        }
    }
    /// Something struck and left to ring.
    fn ring(&mut self, at: f32, f: f32, fall: f32, gain: f32) {
        let (a, b) = self.span(at, fall * 6.0);
        let p = self.r.f32() * TAU;
        for i in a..b {
            let t = (i - a) as f32 / RATE;
            self.s[i] += (t * f * TAU + p).sin() * (-t / fall).exp() * gain * (t * 900.0).min(1.0);
        }
    }
    /// A tone that slides. `edge` 0 is a sine, 1 a saw.
    #[allow(clippy::too_many_arguments)]
    fn slide(&mut self, at: f32, secs: f32, f0: f32, f1: f32, edge: f32, att: f32, gain: f32) {
        let (a, b) = self.span(at, secs);
        let mut p = 0.0f32;
        for i in a..b {
            let t = (i - a) as f32 / (secs * RATE);
            p = (p + f0 * (f1 / f0).powf(t) / RATE).fract();
            let saw = 1.0 - 2.0 * p;
            let v = (p * TAU).sin() * (1.0 - edge) + saw * edge;
            self.s[i] += v * gain * (t * secs / att.max(1e-4)).min(1.0) * (1.0 - t).powf(1.4);
        }
    }
    /// A plucked string: a burst of noise going round and round, losing its edge.
    fn pluck(&mut self, at: f32, f: f32, secs: f32, bright: f32, gain: f32) {
        let n = (RATE / f).max(2.0);
        let len = n as usize;
        let mut line: Vec<f32> = (0..len).map(|_| self.r.range(-1.0, 1.0)).collect();
        for _ in 0..((1.0 - bright) * 6.0) as i32 {
            let l = line.clone();
            for i in 0..len {
                line[i] = (l[i] + l[(i + 1) % len]) * 0.5;
            }
        }
        let (a, b) = self.span(at, secs);
        let keep = 0.5f32.powf(1.0 / (f * secs * 0.22));
        let frac = n - len as f32;
        let mut last = 0.0;
        for i in a..b {
            let j = (i - a) % len;
            let v = line[j];
            let next = line[(j + 1) % len];
            // half a sample of delay per turn, corrected so that high notes stay in tune
            line[j] = (v * (0.5 + 0.5 * (1.0 - frac) * 0.5) + next * (0.5 - 0.5 * (1.0 - frac) * 0.5)) * keep;
            let t = (i - a) as f32 / (b - a).max(1) as f32;
            last += (v - last) * (0.35 + 0.6 * bright);
            self.s[i] += last * gain * ((1.0 - t) * 12.0).min(1.0);
        }
    }
    /// A breathy, swelling chord tone.
    fn pad(&mut self, at: f32, secs: f32, f: f32, gain: f32) {
        let (a, b) = self.span(at, secs);
        let w = [0.0f32; 4].map(|_| self.r.range(-0.004, 0.004));
        let p0 = [0.0f32; 4].map(|_| self.r.f32());
        for i in a..b {
            let t = (i - a) as f32 / RATE;
            let e = (t / (secs * 0.35)).min(1.0) * ((secs - t) / (secs * 0.45)).clamp(0.0, 1.0);
            let mut v = 0.0;
            for k in 0..4 {
                let p = (t * f * (1.0 + w[k]) + p0[k]).fract();
                // a soft triangle, a little hollow
                v += (4.0 * (p - 0.5).abs() - 1.0) * 0.25;
            }
            self.s[i] += v * e * e * gain;
        }
    }
    /// Roll off everything above `f`.
    fn dull(&mut self, f: f32) {
        let k = 1.0 - (-TAU * f / RATE).exp();
        let (mut a, mut b) = (0.0, 0.0);
        for v in &mut self.s {
            a += (*v - a) * k;
            b += (a - b) * k;
            *v = b;
        }
    }
    /// The room it was recorded in.
    fn room(&mut self, secs: f32, wet: f32) {
        let dry = self.s.clone();
        for (d, g) in [(0.0297, 0.80), (0.0371, 0.77), (0.0411, 0.75), (0.0437, 0.73)] {
            let n = (d * RATE * (0.6 + secs)) as usize;
            let mut line = vec![0.0f32; n];
            let mut lp = 0.0;
            for i in 0..dry.len() {
                let j = i % n;
                let o = line[j];
                lp += (o - lp) * 0.45;
                line[j] = dry[i] + lp * g;
                self.s[i] += o * wet * 0.25;
            }
        }
    }
    /// Make the end run into the beginning.
    fn looped(mut self, fade: f32) -> Tape {
        let n = (fade * RATE) as usize;
        let len = self.s.len() - n;
        for i in 0..n {
            let k = i as f32 / n as f32;
            self.s[i] = self.s[i] * k.sqrt() + self.s[len + i] * (1.0 - k).sqrt();
        }
        self.s.truncate(len);
        self
    }
    /// An engine turning over: so many explosions a second, each cylinder with a voice of its own,
    /// in a pipe that rings at `pipe`. `grit` is what gets out past the silencer, `tick` the valves.
    fn motor(&mut self, hz: f32, cyl: &[f32], pipe: f32, grit: f32, tick: f32) {
        let (mut low, mut band, mut last) = (0.0f32, 0.0f32, 0.0f32);
        let k = 2.0 * (PI * pipe / RATE).sin();
        for i in 0..self.s.len() {
            let t = i as f32 / RATE * hz;
            let (n, p) = (t.floor(), t.fract());
            let g = cyl[n as usize % cyl.len()];
            let noise = self.r.range(-1.0, 1.0);
            // a push, and then the pipe has it
            let push = g * ((p * 9.0).min(1.0) * (-p * 7.0).exp() * (1.0 + grit * noise) - 0.10);
            low += k * band;
            band += k * (push - low - 0.55 * band);
            let edge = noise - last;
            last = noise;
            let q = (t * 2.0 + 0.3).fract();
            self.s[i] += low * 0.8 + push * 0.9 + edge * tick * (-q * 26.0).exp() * (0.6 + 0.4 * g);
        }
    }
    /// Level it and hand it over.
    fn done(self, peak: f32) -> Vec<i16> {
        let m = self.s.iter().fold(1e-4f32, |m, v| m.max(v.abs()));
        self.s.iter().map(|v| ((v / m * peak * 1.12).tanh() * 31000.0) as i16).collect()
    }
}

/// Sounds that go on until told to stop.
pub const LOOPS: &[&str] = &[
    "wind", "rain", "crickets", "fire", "machine", "murmur", "heart", "water", "engine", "engine_big", "engine_bike", "engine_small", "electric", "chuff", "tyres", "ironshod", "freewheel", "skid", "siren", "siren_two",
];

/// Keep it up at full strength until `secs`, against the falling away that is built into every tone.
fn hold(a: &mut Tape, secs: f32) {
    let whole = a.s.len() as f32 / RATE;
    for i in 0..a.s.len() {
        let t = i as f32 / RATE;
        let fell = (1.0 - t / whole).max(0.02).powf(1.4);
        a.s[i] *= if t < secs { 1.0 / fell } else { (1.0 / (1.0 - secs / whole).max(0.02).powf(1.4)) * (1.0 - (t - secs) / (whole - secs)).max(0.0) };
    }
}

/// Make a sound by name. `take` gives each playing its own accidents.
pub fn make(name: &str, take: u32) -> Vec<i16> {
    let seed = hash_str(0, name) ^ (take as u64) << 40;
    let mut g = Rng::new(seed ^ 7);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Tape::new(s, seed);
    match name {
        // ---- feet
        "soil_step" => { let mut a = t(0.16); a.hiss(0.0, 0.10, v(300.0, 420.0), 160.0, 0.9, 0.004, 1.0); a.hiss(0.012, 0.13, 1800.0, 900.0, 1.4, 0.012, 0.35); a.done(0.5) }
        "leaves_step" => { let mut a = t(0.22); for i in 0..6 { a.hiss(i as f32 * v(0.012, 0.03), 0.05, v(2600.0, 5200.0), 1800.0, 1.0, 0.002, v(0.3, 0.9)); } a.hiss(0.0, 0.1, 300.0, 160.0, 0.9, 0.004, 0.8); a.done(0.45) }
        "stone_step" => { let mut a = t(0.14); a.hiss(0.0, 0.03, v(1500.0, 2100.0), 700.0, 0.7, 0.001, 1.0); a.hiss(0.004, 0.09, 420.0, 200.0, 0.8, 0.002, 0.9); a.ring(0.0, v(190.0, 230.0), 0.018, 0.5); a.done(0.55) }
        "wood_step" => { let mut a = t(0.2); a.ring(0.0, v(140.0, 175.0), 0.035, 1.0); a.ring(0.0, v(310.0, 390.0), 0.018, 0.5); a.hiss(0.0, 0.03, 1400.0, 600.0, 0.8, 0.001, 0.5); a.done(0.6) }
        "metal_step" => { let mut a = t(0.35); for f in [410.0, 733.0, 1180.0, 1920.0] { a.ring(0.0, f * v(0.97, 1.03), v(0.03, 0.09), 0.4); } a.hiss(0.0, 0.03, 2500.0, 1200.0, 0.8, 0.001, 0.6); a.done(0.5) }
        "glass_step" => { let mut a = t(0.2); a.ring(0.0, v(1300.0, 1600.0), 0.03, 0.7); a.hiss(0.0, 0.03, 3000.0, 2000.0, 0.8, 0.001, 0.5); a.done(0.45) }
        "flesh_step" => { let mut a = t(0.26); a.hiss(0.0, 0.2, 260.0, 620.0, 0.35, 0.02, 1.0); a.slide(0.03, 0.12, 180.0, 90.0, 0.2, 0.01, 0.4); a.done(0.5) }
        // ---- stuff breaking and being put down
        "soil" => { let mut a = t(0.32); for i in 0..5 { a.hiss(i as f32 * 0.035 + v(0.0, 0.02), 0.12, v(400.0, 900.0), 200.0, 0.9, 0.004, v(0.5, 1.0)); } a.done(0.6) }
        "stone" => { let mut a = t(0.45); a.ring(0.0, v(230.0, 290.0), 0.03, 0.9); for i in 0..7 { a.hiss(i as f32 * v(0.02, 0.045), 0.07, v(900.0, 2800.0), 500.0, 0.8, 0.001, v(0.3, 1.0)); } a.done(0.7) }
        "wood" => { let mut a = t(0.4); a.ring(0.0, v(180.0, 220.0), 0.05, 1.0); a.ring(0.01, v(420.0, 520.0), 0.03, 0.7); for i in 0..4 { a.hiss(i as f32 * 0.03, 0.05, v(1200.0, 2600.0), 700.0, 0.8, 0.001, 0.5); } a.done(0.7) }
        "metal" => { let mut a = t(0.9); for f in [523.0, 879.0, 1387.0, 2211.0, 3140.0] { a.ring(0.0, f * v(0.95, 1.05), v(0.06, 0.24), 0.4); } a.hiss(0.0, 0.05, 3000.0, 900.0, 0.8, 0.001, 0.8); a.done(0.6) }
        "glass" => { let mut a = t(0.7); for i in 0..16 { a.ring(i as f32 * v(0.004, 0.03), v(1900.0, 6200.0), v(0.02, 0.09), 0.3); } a.hiss(0.0, 0.12, 6000.0, 3000.0, 0.9, 0.001, 0.9); a.done(0.6) }
        "leaves" => { let mut a = t(0.35); for i in 0..9 { a.hiss(i as f32 * v(0.015, 0.03), 0.07, v(2400.0, 6000.0), 1800.0, 1.0, 0.003, v(0.3, 1.0)); } a.done(0.5) }
        "dig" => { let mut a = t(0.16); a.hiss(0.0, 0.1, v(700.0, 1200.0), 380.0, 0.8, 0.002, 1.0); a.ring(0.0, v(150.0, 190.0), 0.02, 0.6); a.done(0.5) }
        "hammer" => { let mut a = t(0.7); for f in [1046.0, 1711.0, 2637.0, 3920.0] { a.ring(0.0, f * v(0.98, 1.02), v(0.07, 0.16), 0.5); } a.hiss(0.0, 0.02, 4000.0, 2000.0, 0.7, 0.001, 1.0); a.done(0.6) }
        "saw" => { let mut a = t(0.55); a.hiss(0.0, 0.26, 1500.0, 2600.0, 0.6, 0.05, 1.0); a.hiss(0.28, 0.24, 2400.0, 1300.0, 0.6, 0.05, 0.7); a.done(0.4) }
        "pick" => { let mut a = t(0.5); a.ring(0.0, v(1500.0, 1900.0), 0.05, 0.8); a.ring(0.0, v(240.0, 300.0), 0.03, 0.8); a.hiss(0.0, 0.05, 2600.0, 900.0, 0.8, 0.001, 0.9); a.done(0.6) }
        "chop" => { let mut a = t(0.32); a.ring(0.0, v(150.0, 180.0), 0.05, 1.0); a.hiss(0.0, 0.05, 2200.0, 700.0, 0.7, 0.001, 0.9); a.done(0.7) }
        "knife" => { let mut a = t(0.16); a.hiss(0.0, 0.03, 3500.0, 1500.0, 0.8, 0.001, 0.8); a.ring(0.004, v(300.0, 360.0), 0.015, 0.8); a.done(0.4) }
        // ---- hinges
        "door_open" => { let mut a = t(0.8); a.ring(0.0, 900.0, 0.02, 0.6); a.ring(0.03, 1300.0, 0.02, 0.4); let mut x = 0.10; while x < 0.62 { a.slide(x, 0.05, v(210.0, 420.0), v(180.0, 460.0), 0.8, 0.008, v(0.05, 0.22)); x += v(0.018, 0.05); } a.dull(2600.0); a.done(0.45) }
        "door_shut" => { let mut a = t(0.5); a.ring(0.03, v(95.0, 115.0), 0.06, 1.0); a.ring(0.03, 230.0, 0.03, 0.6); a.hiss(0.03, 0.06, 900.0, 300.0, 0.7, 0.001, 0.9); a.ring(0.09, 1100.0, 0.02, 0.3); a.done(0.7) }
        "knock" => { let mut a = t(0.8); for i in 0..3 { let x = i as f32 * 0.19; a.ring(x, 170.0, 0.035, 1.0); a.ring(x, 390.0, 0.015, 0.6); } a.done(0.7) }
        // ---- harm
        "thud" => { let mut a = t(0.3); a.slide(0.0, 0.14, 130.0, 48.0, 0.0, 0.002, 1.0); a.hiss(0.0, 0.06, 700.0, 250.0, 0.8, 0.002, 0.9); a.done(0.8) }
        "swish" => { let mut a = t(0.26); a.hiss(0.0, 0.22, 500.0, v(1700.0, 2400.0), 0.5, 0.08, 1.0); a.done(0.35) }
        "slash" => { let mut a = t(0.35); a.hiss(0.0, 0.12, 4200.0, 1500.0, 0.6, 0.01, 0.8); a.hiss(0.05, 0.2, 500.0, 900.0, 0.3, 0.02, 0.9); a.done(0.65) }
        "flesh" => { let mut a = t(0.35); a.slide(0.0, 0.1, 150.0, 60.0, 0.1, 0.002, 0.9); a.hiss(0.0, 0.22, 380.0, 900.0, 0.35, 0.01, 1.0); a.done(0.75) }
        "bow" => { let mut a = t(0.4); a.pluck(0.0, v(110.0, 130.0), 0.35, 0.8, 0.9); a.hiss(0.02, 0.2, 1800.0, 3200.0, 0.5, 0.02, 0.4); a.done(0.6) }
        "pistol" | "rifle" | "shotgun" => {
            let (body, long) = match name { "pistol" => (1.0, 0.55), "rifle" => (0.7, 1.1), _ => (0.55, 0.9) };
            let mut a = t(long + 0.5);
            a.hiss(0.0, 0.05, 5200.0, 1200.0, 1.2, 0.0005, 2.2);
            a.slide(0.0, 0.16, 210.0 * body, 38.0, 0.25, 0.0005, 1.8);
            a.hiss(0.004, 0.30, 1400.0 * body, 220.0, 0.9, 0.001, 1.6);
            a.hiss(0.05, long, 700.0 * body, 120.0, 0.9, 0.04, 0.5);
            a.room(0.8, 0.5);
            a.done(1.0)
        }
        "reload" => { let mut a = t(0.9); for (x, f) in [(0.0, 1500.0), (0.32, 900.0), (0.62, 1900.0), (0.70, 1200.0)] { a.ring(x, f * v(0.95, 1.05), 0.018, 0.8); a.hiss(x, 0.03, 3000.0, 1500.0, 0.8, 0.001, 0.8); } a.done(0.5) }
        "zap" => { let mut a = t(0.5); let mut x = 0.0; while x < 0.42 { a.hiss(x, 0.012, v(2500.0, 7000.0), 1500.0, 0.8, 0.0005, v(0.4, 1.2)); x += v(0.006, 0.02); } a.slide(0.0, 0.42, 120.0, 100.0, 1.0, 0.004, 0.35); a.done(0.7) }
        // ---- small things
        // links knocking together: never twice the same handful
        "chain" => { let mut a = t(0.42); for i in 0..5 { let x = i as f32 * v(0.018, 0.05); for f in [2350.0, 3720.0, 5480.0] { a.ring(x, f * v(0.9, 1.12), v(0.010, 0.034), 0.34); } a.hiss(x, 0.012, 5200.0, 3000.0, 0.7, 0.0008, 0.30); } a.done(0.36) }
        "chain_taut" => { let mut a = t(0.8); for i in 0..4 { a.ring(i as f32 * 0.016, v(2600.0, 4800.0), 0.014, 0.35); } for (f, d) in [(610.0, 0.10), (1040.0, 0.13), (1730.0, 0.09), (2880.0, 0.06)] { a.ring(0.07, f * v(0.96, 1.05), d, 0.55); } a.hiss(0.07, 0.05, 3600.0, 900.0, 0.8, 0.0008, 0.8); a.slide(0.10, 0.22, 330.0, v(380.0, 430.0), 0.8, 0.03, 0.10); a.done(0.62) }
        // the ratchet, and then the lock
        "collar" => { let mut a = t(0.95); for i in 0..5 { let x = i as f32 * 0.052; a.ring(x, v(1500.0, 1750.0), 0.010, 0.55); a.hiss(x, 0.010, 4200.0, 2500.0, 0.8, 0.0006, 0.45); } for (f, d) in [(286.0, 0.13), (742.0, 0.11), (1265.0, 0.08), (2110.0, 0.05)] { a.ring(0.34, f * v(0.98, 1.03), d, 0.7); } a.hiss(0.34, 0.04, 2600.0, 700.0, 0.8, 0.0008, 0.9); a.ring(0.55, 940.0, 0.016, 0.6); a.done(0.66) }
        "door_rattle" => { let mut a = t(0.95); for i in 0..4 { let x = i as f32 * v(0.14, 0.19); a.ring(x, v(120.0, 150.0), 0.045, 0.9); a.ring(x + 0.012, v(820.0, 980.0), 0.016, 0.5); a.hiss(x, 0.05, 1300.0, 500.0, 0.8, 0.001, 0.6); } a.done(0.62) }
        "capsule_in" => { let mut a = t(0.95); a.slide(0.0, 0.42, 170.0, 1500.0, 0.12, 0.06, 0.55); a.hiss(0.0, 0.42, 500.0, 6200.0, 0.5, 0.12, 0.9); a.slide(0.42, 0.06, 900.0, 240.0, 0.0, 0.002, 0.9); a.ring(0.44, 2093.0, 0.16, 0.45); a.ring(0.44, 3140.0, 0.10, 0.25); a.done(0.6) }
        "capsule_out" => { let mut a = t(0.8); a.slide(0.0, 0.06, 260.0, 1100.0, 0.0, 0.002, 1.0); a.ring(0.0, 1760.0, 0.08, 0.4); a.hiss(0.03, 0.40, 5200.0, 420.0, 0.6, 0.01, 0.8); a.slide(0.03, 0.36, 1250.0, 180.0, 0.12, 0.01, 0.45); a.slide(0.36, 0.12, 120.0, 52.0, 0.0, 0.002, 0.8); a.done(0.6) }
        "ding" => { let mut a = t(0.8); a.ring(0.0, 1318.5, 0.16, 0.7); a.ring(0.11, 1760.0, 0.22, 0.7); a.done(0.4) }
        // voices with no words in them
        "sob" => { let mut a = t(1.7); let f = v(330.0, 520.0); for i in 0..4 { let x = i as f32 * v(0.24, 0.36); a.hiss(x, 0.10, 1500.0, 2300.0, 0.5, 0.03, 0.35); a.slide(x + 0.08, 0.17, f * v(0.95, 1.15), f * 0.82, 0.35, 0.03, 0.6 - 0.09 * i as f32); a.slide(x + 0.08, 0.17, f * 2.02, f * 1.7, 0.3, 0.03, 0.2); } a.dull(3000.0); a.done(0.42) }
        "laugh" => { let mut a = t(1.3); let f = v(300.0, 470.0); for i in 0..5 { let x = i as f32 * 0.155; a.hiss(x, 0.04, 1900.0, 1300.0, 0.5, 0.008, 0.30); a.slide(x + 0.02, 0.09, f * (1.18 - 0.05 * i as f32), f * (1.0 - 0.05 * i as f32), 0.22, 0.012, 0.7 - 0.08 * i as f32); a.slide(x + 0.02, 0.09, f * 2.3, f * 1.95, 0.2, 0.012, 0.22); } a.dull(3400.0); a.done(0.42) }
        "gasp" => { let mut a = t(0.5); a.hiss(0.0, 0.32, 900.0, 2700.0, 0.45, 0.09, 1.0); a.slide(0.05, 0.2, v(420.0, 520.0), 640.0, 0.5, 0.06, 0.18); a.done(0.32) }
        "click" => { let mut a = t(0.07); a.ring(0.0, 1250.0, 0.008, 0.8); a.ring(0.0, 520.0, 0.012, 0.6); a.done(0.35) }
        "tick" => { let mut a = t(0.05); a.ring(0.0, v(1700.0, 1900.0), 0.006, 0.8); a.done(0.25) }
        "pop" => { let mut a = t(0.12); a.slide(0.0, 0.09, 330.0, v(760.0, 900.0), 0.0, 0.003, 1.0); a.done(0.35) }
        "coin" => { let mut a = t(0.6); for x in [0.0, 0.07] { a.ring(x, v(2550.0, 2750.0), 0.09, 0.6); a.ring(x, v(4050.0, 4300.0), 0.06, 0.4); } a.done(0.4) }
        "open" => { let mut a = t(0.3); a.pluck(0.0, 392.0, 0.28, 0.4, 0.7); a.pluck(0.05, 587.0, 0.24, 0.4, 0.6); a.done(0.3) }
        "close" => { let mut a = t(0.3); a.pluck(0.0, 523.0, 0.24, 0.35, 0.6); a.pluck(0.05, 349.0, 0.26, 0.35, 0.7); a.done(0.28) }
        "eat" => { let mut a = t(0.7); for i in 0..3 { let x = i as f32 * 0.21; for j in 0..4 { a.hiss(x + j as f32 * 0.016, 0.04, v(1200.0, 3200.0), 700.0, 0.8, 0.002, v(0.4, 1.0)); } } a.done(0.4) }
        "drink" => { let mut a = t(0.8); for i in 0..3 { a.slide(i as f32 * 0.24, 0.10, 260.0, 520.0, 0.0, 0.02, 0.8); a.hiss(i as f32 * 0.24, 0.1, 500.0, 900.0, 0.4, 0.02, 0.4); } a.done(0.35) }
        "splash" => { let mut a = t(0.9); a.hiss(0.0, 0.7, 2400.0, 700.0, 1.1, 0.01, 1.0); for _ in 0..12 { a.slide(v(0.05, 0.7), 0.05, v(500.0, 900.0), v(900.0, 1800.0), 0.0, 0.004, v(0.05, 0.25)); } a.done(0.55) }
        // ---- weather and the wide world
        "thunder" => { let mut a = t(6.0); a.hiss(0.0, 0.5, 1800.0, 200.0, 1.1, 0.004, 1.4); for _ in 0..14 { a.hiss(v(0.1, 3.4), v(0.6, 1.9), v(70.0, 240.0), v(38.0, 80.0), 0.9, 0.08, v(0.5, 1.4)); } a.room(1.0, 0.6); a.done(0.95) }
        "bell" => { let mut a = t(5.0); let f = 220.0 * 2f32.powf((take % 7) as f32 / 12.0); for (k, d, w) in [(0.5, 2.4, 0.5), (1.0, 1.9, 1.0), (1.19, 1.3, 0.6), (1.5, 0.9, 0.4), (2.0, 0.8, 0.6), (2.74, 0.4, 0.3), (3.76, 0.25, 0.2)] { a.ring(0.0, f * k, d * 0.7, w); } a.hiss(0.0, 0.03, 3000.0, 1000.0, 0.8, 0.001, 0.5); a.done(0.8) }
        "bird" => { let mut a = t(0.9); let f = v(2300.0, 4200.0); let n = 2 + (take % 4); for i in 0..n { let x = i as f32 * v(0.09, 0.16); a.slide(x, v(0.05, 0.11), f * v(0.85, 1.1), f * v(0.8, 1.4), 0.0, 0.01, v(0.4, 1.0)); } a.done(0.3) }
        "crow" => { let mut a = t(1.2); for i in 0..3 { a.slide(i as f32 * 0.33, 0.24, 620.0, 480.0, 0.7, 0.02, 0.6); a.hiss(i as f32 * 0.33, 0.24, 1500.0, 1100.0, 0.4, 0.02, 0.6); } a.dull(3200.0); a.done(0.4) }
        "howl" => { let mut a = t(3.6); a.slide(0.0, 1.1, 260.0, 470.0, 0.15, 0.3, 0.7); a.slide(0.95, 2.4, 470.0, 300.0, 0.15, 0.25, 0.9); a.room(1.0, 0.7); a.done(0.5) }
        "groan" => { let mut a = t(3.0); a.slide(0.0, 2.6, v(60.0, 80.0), v(38.0, 52.0), 0.9, 0.5, 0.9); a.hiss(0.0, 2.6, 240.0, 120.0, 0.25, 0.6, 0.5); a.dull(700.0); a.room(1.0, 0.8); a.done(0.6) }
        "servo" => { let mut a = t(0.5); a.slide(0.0, 0.42, v(320.0, 420.0), v(520.0, 700.0), 0.55, 0.04, 0.6); a.hiss(0.0, 0.42, 2800.0, 3600.0, 0.3, 0.04, 0.25); a.dull(3800.0); a.done(0.35) }
        "scream" => { let mut a = t(1.3); let f = v(620.0, 820.0); a.slide(0.0, 1.1, f, f * 0.72, 0.6, 0.05, 0.7); a.slide(0.0, 1.1, f * 1.98, f * 1.5, 0.4, 0.05, 0.3); a.hiss(0.0, 1.1, 2200.0, 1500.0, 0.4, 0.04, 0.5); a.dull(3600.0); a.room(0.7, 0.4); a.done(0.6) }
        // ---- on wheels, and on the water
        "horn" => { let mut a = t(0.62); for f in [408.0, 512.0] { a.slide(0.0, 0.60, f, f * 0.998, 0.9, 0.012, 0.5); a.slide(0.0, 0.60, f * 2.0, f * 1.996, 0.7, 0.012, 0.22); } a.dull(3400.0); hold(&mut a, 0.50); a.done(0.7) }
        "horn_low" => { let mut a = t(1.05); for f in [146.0, 185.0, 220.0] { a.slide(0.0, 1.0, f * 0.97, f, 0.95, 0.05, 0.5); } a.hiss(0.0, 1.0, 900.0, 800.0, 0.5, 0.04, 0.25); a.dull(1900.0); hold(&mut a, 0.80); a.done(0.85) }
        "beep" => { let mut a = t(0.36); a.slide(0.0, 0.34, 540.0, 536.0, 0.85, 0.008, 0.6); a.slide(0.0, 0.34, 1620.0, 1610.0, 0.5, 0.008, 0.2); a.dull(3000.0); hold(&mut a, 0.26); a.done(0.5) }
        "whistle" => { let mut a = t(1.7); for (f, g) in [(622.0, 0.6), (784.0, 0.5), (988.0, 0.4)] { a.slide(0.0, 1.5, f * 0.94, f, 0.10, 0.10, g); a.slide(0.03, 1.4, f * 2.0, f * 2.004, 0.0, 0.12, g * 0.25); } a.hiss(0.0, 1.6, 2600.0, 1900.0, 0.4, 0.05, 0.9); hold(&mut a, 1.2); a.room(0.7, 0.4); a.done(0.7) }
        "bikebell" => { let mut a = t(1.0); for h in 0..9 { let x = h as f32 * 0.034 + if h > 4 { 0.10 } else { 0.0 }; for (f, d) in [(2637.0, 0.10), (4210.0, 0.05), (6890.0, 0.03)] { a.ring(x, f * v(0.996, 1.004), d, 0.35); } } a.done(0.4) }
        "cardoor" => { let mut a = t(0.42); a.ring(0.0, v(1700.0, 2100.0), 0.010, 0.4); a.slide(0.035, 0.13, 118.0, 62.0, 0.1, 0.002, 1.0); a.hiss(0.035, 0.07, 900.0, 260.0, 0.8, 0.001, 0.9); for f in [212.0, 337.0, 561.0] { a.ring(0.037, f * v(0.95, 1.05), v(0.02, 0.05), 0.35); } a.done(0.65) }
        "crash" => {
            let mut a = t(1.5);
            a.slide(0.0, 0.22, 140.0, 40.0, 0.2, 0.001, 1.3);
            a.hiss(0.0, 0.35, 2600.0, 300.0, 0.9, 0.001, 1.6);
            for f in [187.0, 291.0, 463.0, 719.0, 1108.0] { a.ring(0.004, f * v(0.92, 1.08), v(0.05, 0.16), 0.55); }
            // folding metal, and then what falls off
            for _ in 0..9 { a.hiss(v(0.02, 0.32), v(0.02, 0.07), v(900.0, 3400.0), 400.0, 0.7, 0.001, v(0.3, 0.9)); }
            for _ in 0..14 { a.ring(v(0.10, 1.0), v(2100.0, 6400.0), v(0.015, 0.06), v(0.05, 0.22)); }
            a.room(0.3, 0.3);
            a.done(0.95)
        }
        "bump" => { let mut a = t(0.35); a.slide(0.0, 0.12, 105.0, 52.0, 0.1, 0.002, 1.0); a.hiss(0.0, 0.06, 700.0, 260.0, 0.8, 0.002, 0.7); a.ring(0.006, v(240.0, 330.0), 0.04, 0.4); a.ring(0.02, v(900.0, 1300.0), 0.02, 0.15); a.done(0.6) }
        "start" => {
            let mut a = t(1.25);
            let n = 3 + (take % 3) as usize;
            for i in 0..n { let x = i as f32 * 0.135; a.slide(x, 0.12, 92.0, 128.0, 0.9, 0.01, 0.55); a.hiss(x, 0.10, 1500.0, 900.0, 0.6, 0.01, 0.35); }
            let x = n as f32 * 0.135;
            for i in 0..18 { let y = x + (i as f32).powf(1.12) * 0.026; a.slide(y, 0.05, 120.0, 55.0, 0.4, 0.002, 1.1 - i as f32 * 0.045); a.hiss(y, 0.03, 700.0, 300.0, 0.8, 0.002, 0.6 - i as f32 * 0.025); }
            a.dull(2600.0);
            a.done(0.65)
        }
        "cough" => { let mut a = t(1.15); for i in 0..6 { let x = i as f32 * 0.155 + v(0.0, 0.02); let k = 1.0 - i as f32 * 0.09; a.slide(x, 0.13, 88.0 * k, 118.0 * k, 0.9, 0.01, 0.55 * k); a.hiss(x, 0.10, 1400.0, 800.0, 0.6, 0.01, 0.35 * k); } a.ring(1.0, 640.0, 0.02, 0.3); a.dull(2600.0); a.done(0.5) }
        "stall" => { let mut a = t(1.0); let mut x = 0.0; for i in 0..9 { a.slide(x, 0.07, 95.0 - i as f32 * 5.0, 42.0, 0.4, 0.002, 1.0 - i as f32 * 0.08); a.hiss(x, 0.05, 600.0, 240.0, 0.7, 0.002, 0.6 - i as f32 * 0.05); x += 0.045 + i as f32 * 0.012; } a.hiss(0.62, 0.34, 3000.0, 1700.0, 0.4, 0.05, 0.25); a.done(0.6) }
        "whirr" => { let mut a = t(0.9); a.slide(0.0, 0.8, 190.0, 720.0, 0.25, 0.12, 0.6); a.slide(0.0, 0.8, 381.0, 1446.0, 0.0, 0.12, 0.3); a.ring(0.70, 1318.0, 0.06, 0.35); a.done(0.35) }
        "steam" => { let mut a = t(1.5); a.hiss(0.0, 1.35, 3800.0, 2300.0, 0.7, 0.03, 1.0); a.ring(0.0, 310.0, 0.05, 0.5); for i in 0..3 { a.hiss(0.3 + i as f32 * 0.34, 0.22, 520.0, 240.0, 0.6, 0.02, 0.9); } a.done(0.5) }
        "glug" => { let mut a = t(1.6); for i in 0..7 { let x = i as f32 * 0.20 + v(0.0, 0.03); a.slide(x, 0.13, v(170.0, 210.0) + i as f32 * 14.0, v(330.0, 400.0) + i as f32 * 26.0, 0.05, 0.02, 0.9); a.hiss(x, 0.14, 700.0, 1100.0, 0.4, 0.03, 0.4); } a.done(0.4) }
        "oar" => { let mut a = t(1.1); for i in 0..5 { a.slide(i as f32 * 0.035, 0.04, v(230.0, 300.0), v(200.0, 340.0), 0.7, 0.006, 0.18); } a.hiss(0.10, 0.75, 900.0, 420.0, 0.5, 0.12, 0.9); for _ in 0..7 { a.slide(v(0.5, 0.95), 0.05, v(600.0, 1000.0), v(1000.0, 1700.0), 0.0, 0.004, v(0.04, 0.16)); } a.done(0.4) }
        // (these are played faster the faster it turns: each is one speed of it, and its length is a
        // whole number of turns)
        "engine" => { let mut a = t(2.16); a.motor(50.0, &[1.0, 0.82, 0.94, 0.76], 118.0, 0.5, 0.05); a.dull(2400.0); a.looped(0.16).done(0.5) }
        "engine_big" => { let mut a = t(2.4); a.motor(30.0, &[1.0, 0.7, 0.9, 0.62, 0.96, 0.78], 74.0, 0.9, 0.16); a.dull(2100.0); a.looped(0.4).done(0.62) }
        "engine_bike" => { let mut a = t(2.4); a.motor(40.0, &[1.0, 0.25, 0.85, 0.05], 96.0, 0.8, 0.07); a.dull(3200.0); a.looped(0.4).done(0.6) }
        "engine_small" => { let mut a = t(2.2); a.motor(50.0, &[1.0, 0.94], 240.0, 0.7, 0.10); a.dull(3600.0); a.looped(0.2).done(0.42) }
        "electric" => {
            let mut a = t(2.2);
            for (f, g) in [(200.0, 0.5), (400.0, 0.35), (1205.0, 0.16), (2410.0, 0.05)] { let (n0, n1) = a.span(0.0, 2.2); for i in n0..n1 { let x = i as f32 / RATE; a.s[i] += (x * f * TAU + (x * 5.0 * TAU).sin() * 0.12).sin() * g; } }
            a.looped(0.2).done(0.22)
        }
        "chuff" => {
            let mut a = t(2.5);
            for i in 0..10 { let x = i as f32 * 0.25; let k = if i % 2 == 0 { 1.0 } else { 0.72 }; a.hiss(x, 0.23, 760.0, 300.0, 0.6, 0.012, 1.1 * k); a.hiss(x, 0.10, 2600.0, 1300.0, 0.6, 0.008, 0.45 * k); a.ring(x + 0.12, 208.0, 0.03, 0.18); if i % 4 == 0 { a.ring(x + 0.05, 1180.0, 0.03, 0.10); } }
            a.looped(0.5).done(0.6)
        }
        "tyres" => {
            let mut a = t(3.0);
            for i in 0..a.s.len() { a.s[i] = a.r.range(-1.0, 1.0); }
            a.dull(900.0);
            for i in 0..a.s.len() { let x = i as f32 / RATE; a.s[i] *= 1.0 + 0.16 * (x * TAU * 4.0).sin(); }
            a.looped(0.5).done(0.35)
        }
        "ironshod" => {
            let mut a = t(3.0);
            for i in 0..a.s.len() { a.s[i] = a.r.range(-1.0, 1.0) * 0.5; }
            a.dull(260.0);
            for _ in 0..58 { let x = v(0.0, 2.9); a.hiss(x, 0.05, v(300.0, 900.0), 200.0, 0.8, 0.002, v(0.15, 0.6)); a.ring(x, v(150.0, 420.0), 0.02, v(0.05, 0.28)); }
            for i in 0..4 { a.slide(i as f32 * 0.75 + 0.2, 0.18, v(330.0, 420.0), v(300.0, 460.0), 0.5, 0.04, 0.10); }
            a.looped(0.5).done(0.5)
        }
        "freewheel" => { let mut a = t(1.6); for i in 0..16 { a.ring(i as f32 * 0.1, v(2900.0, 3300.0), 0.004, 0.6); a.hiss(i as f32 * 0.1, 0.006, 5200.0, 3000.0, 0.8, 0.0006, 0.4); } a.looped(0.1).done(0.16) }
        "skid" => {
            let mut a = t(2.4);
            let (mut p, mut q, mut w) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..a.s.len() {
                w += (a.r.range(-1.0, 1.0) - w) * 0.004;
                p = (p + 930.0 * (1.0 + w * 1.3) / RATE).fract();
                q = (q + 1388.0 * (1.0 + w * 1.1) / RATE).fract();
                a.s[i] = (1.0 - 2.0 * p) * 0.35 + (1.0 - 2.0 * q) * 0.25 + a.r.range(-0.35, 0.35);
            }
            a.dull(2600.0);
            a.looped(0.4).done(0.4)
        }
        "siren" | "siren_two" => {
            let two = name == "siren_two";
            let long = if two { 1.3 } else { 3.2 };
            let mut a = t(long);
            let hz = |i: usize| { let x = i as f32 / RATE / long; if two { if x < 0.5 { 960.0 } else { 770.0 } } else { 620.0 * 2.1f32.powf(0.5 - 0.5 * (x * TAU).cos()) } };
            // (a whole number of turns of it, so that the end meets the beginning)
            let all: f64 = (0..a.s.len()).map(|i| (hz(i) / RATE) as f64).sum();
            let fit = all.round() / all;
            let mut turned = 0.0f64;
            for i in 0..a.s.len() {
                turned = (turned + (hz(i) / RATE) as f64 * fit).fract();
                let p = turned as f32;
                a.s[i] = (p * TAU).sin() * 0.6 + (p * TAU * 2.0).sin() * 0.22 + (p * TAU * 3.0).sin() * 0.10;
            }
            a.done(0.42)
        }
        // ---- beds of sound that go round
        "wind" => {
            let mut a = t(13.0);
            for i in 0..13 { a.hiss(i as f32 * 0.9, 3.6, v(180.0, 420.0), v(220.0, 520.0), 0.35, 1.5, v(0.5, 1.0)); a.hiss(i as f32 * 0.9, 3.0, v(700.0, 1100.0), v(600.0, 900.0), 0.22, 1.2, v(0.05, 0.22)); }
            a.looped(3.0).done(0.5)
        }
        "rain" => {
            let mut a = t(7.0);
            for i in 0..a.s.len() { a.s[i] = a.r.range(-1.0, 1.0) * 0.16; }
            a.dull(5200.0);
            for _ in 0..900 { a.hiss(v(0.0, 6.9), 0.012, v(1800.0, 7000.0), 2500.0, 0.9, 0.0008, v(0.05, 0.5)); }
            a.looped(1.0).done(0.45)
        }
        "crickets" => {
            let mut a = t(9.0);
            for k in 0..5 { let f = v(3900.0, 5200.0); let gap = v(0.45, 0.9); let mut x = v(0.0, 0.5); let w = v(0.15, 0.6); while x < 8.8 { for j in 0..(3 + k % 3) { a.slide(x + j as f32 * 0.032, 0.022, f, f * 1.01, 0.0, 0.004, w); } x += gap * v(0.95, 1.05); } }
            a.looped(1.0).done(0.16)
        }
        "fire" => {
            let mut a = t(6.0);
            a.hiss(0.0, 6.0, 240.0, 240.0, 0.6, 0.2, 0.0);
            for i in 0..12 { a.hiss(i as f32 * 0.45, 1.4, v(160.0, 340.0), v(140.0, 300.0), 0.5, 0.5, 0.5); }
            for _ in 0..70 { a.hiss(v(0.0, 5.9), v(0.006, 0.03), v(1200.0, 4800.0), 900.0, 0.8, 0.0008, v(0.2, 1.3)); }
            a.looped(1.0).done(0.4)
        }
        "water" => {
            let mut a = t(6.0);
            for i in 0..12 { a.hiss(i as f32 * 0.45, 1.5, v(500.0, 1100.0), v(500.0, 1100.0), 0.4, 0.5, 0.35); }
            for _ in 0..160 { let f = v(400.0, 1300.0); a.slide(v(0.0, 5.8), v(0.02, 0.07), f, f * v(1.2, 2.0), 0.0, 0.006, v(0.04, 0.2)); }
            a.looped(1.0).done(0.35)
        }
        "machine" => {
            let mut a = t(8.0);
            for f in [41.0, 54.6, 82.3] { let (n0, n1) = a.span(0.0, 8.0); for i in n0..n1 { let x = i as f32 / RATE; a.s[i] += ((x * f).fract() * 2.0 - 1.0) * 0.16 * (0.7 + 0.3 * (x * TAU * 0.5).sin()); } }
            for i in 0..8 { let x = i as f32; a.ring(x, 96.0, 0.12, 0.9); a.hiss(x + 0.45, 0.4, 2600.0, 900.0, 0.5, 0.05, 0.35); a.ring(x + 0.5, 610.0, 0.05, 0.2); }
            a.dull(1500.0);
            a.looped(1.0).done(0.5)
        }
        "murmur" => {
            // a room full of people, none of whom can be made out
            let mut a = t(9.0);
            for _ in 0..150 { let f = v(105.0, 260.0); let x = v(0.0, 8.7); a.slide(x, v(0.08, 0.24), f, f * v(0.8, 1.2), 0.6, 0.02, v(0.1, 0.35)); a.hiss(x, 0.12, v(500.0, 1500.0), v(500.0, 1500.0), 0.25, 0.03, v(0.05, 0.2)); }
            a.dull(1300.0);
            a.room(0.6, 0.6);
            a.looped(1.0).done(0.28)
        }
        "heart" => { let mut a = t(1.9); for x in [0.0, 0.22, 0.9, 1.12] { a.slide(x, 0.16, 74.0, 42.0, 0.0, 0.01, if x == 0.0 || x == 0.9 { 1.0 } else { 0.7 }); } a.looped(0.1).done(0.8) }
        _ => { let mut a = t(0.08); a.ring(0.0, 700.0, 0.01, 0.6); a.done(0.3) }
    }
}

/// One syllable of the language everybody here seems to speak. `vowel` 0..5; the
/// player shifts its pitch for each voice.
pub fn syllable(vowel: usize, take: u32) -> Vec<i16> {
    let mut a = Tape::new(0.17, hash_str(0, "voice") ^ (vowel as u64) << 8 ^ take as u64);
    // the first three resonances of a mouth saying a e i o u
    let f = [[780.0, 1250.0, 2550.0], [520.0, 1850.0, 2500.0], [320.0, 2250.0, 2950.0], [470.0, 880.0, 2400.0], [340.0, 780.0, 2250.0]][vowel % 5];
    let (n0, n1) = a.span(0.0, 0.17);
    let mut p = 0.0f32;
    let mut st = [[0.0f32; 2]; 3];
    let bend = a.r.range(-0.08, 0.12);
    let hard = take % 3;
    for i in n0..n1 {
        let t = (i - n0) as f32 / (n1 - n0) as f32;
        p = (p + 200.0 * (1.0 + bend * t) / RATE).fract();
        // a glottal pulse, with breath in it
        let src = (if p < 0.6 { (p / 0.6 * PI).sin() } else { 0.0 }) - 0.38 + a.r.range(-0.05, 0.05);
        let mut o = 0.0;
        for k in 0..3 {
            let w = 2.0 * (PI * f[k] / RATE).sin();
            let s = &mut st[k];
            s[0] += w * s[1];
            let high = src - s[0] - 0.12 * s[1];
            s[1] += w * high;
            o += s[1] * [1.0, 0.65, 0.3][k];
        }
        let e = (t * 9.0).min(1.0) * ((1.0 - t) * 3.2).min(1.0);
        a.s[i] += o * e;
    }
    // a consonant to start it off
    match hard {
        0 => a.hiss(0.0, 0.025, 2600.0, 1500.0, 0.8, 0.001, 2.0),
        1 => a.hiss(0.0, 0.05, 5200.0, 4200.0, 0.7, 0.01, 1.2),
        _ => {}
    }
    a.done(0.5)
}

/// Notes a people sing by, as steps above the root, and the things they play them on.
struct Style { scale: [i32; 7], bpm: f32, root: f32, lead: u8, drum: u8, drone: f32, swing: f32 }

fn style(culture: u8) -> Style {
    let s = |scale, bpm, root, lead, drum, drone, swing| Style { scale, bpm, root, lead, drum, drone, swing };
    match culture {
        0 => s([0, 2, 3, 5, 7, 9, 10], 96.0, 146.8, 0, 1, 0.25, 0.10),  // a village green
        1 => s([0, 2, 3, 5, 7, 8, 10], 78.0, 130.8, 0, 2, 0.40, 0.0),   // a hall
        2 => s([0, 2, 4, 7, 9, 11, 14], 84.0, 174.6, 1, 3, 0.15, 0.22), // a corner cafe at midnight
        3 => s([0, 3, 5, 7, 10, 12, 15], 104.0, 110.0, 2, 4, 0.30, 0.0),
        4 => s([0, 1, 3, 5, 7, 8, 10], 70.0, 98.0, 2, 2, 0.60, 0.0),
        5 => s([0, 1, 5, 7, 8, 12, 13], 66.0, 146.8, 0, 0, 0.30, 0.0),
        6 => s([0, 1, 4, 5, 7, 8, 11], 72.0, 92.5, 3, 2, 0.55, 0.0),
        7 => s([0, 2, 4, 5, 7, 9, 10], 112.0, 164.8, 0, 1, 0.25, 0.16),
        8 => s([0, 1, 3, 6, 7, 8, 10], 60.0, 87.3, 3, 2, 0.70, 0.0),
        // the house theme: a music box over something that breathes
        _ => s([0, 2, 3, 7, 8, 12, 14], 54.0, 110.0, 4, 0, 0.55, 0.0),
    }
}

/// A piece of music in a people's manner, some thirty seconds that lead back into
/// themselves. `kind`: piano guitar drum harp radio arcade, or empty for a small band.
pub fn tune(culture: u8, seed: u64, kind: &str) -> Vec<i16> {
    let st = style(culture);
    let mut r = Rng::new(seed ^ hash_str(0, "tune") ^ (culture as u64) << 50);
    let bpm = st.bpm * r.range(0.94, 1.06) * if kind == "arcade" { 1.7 } else { 1.0 };
    let beat = 60.0 / bpm;
    let bars = 8;
    let secs = beat * 4.0 * bars as f32;
    let mut a = Tape::new(secs + 2.0, seed);
    let root = st.root * 2f32.powf(r.int(-2, 3) as f32 / 12.0);
    let hz = |deg: i32| {
        let o = deg.div_euclid(7);
        root * 2f32.powf((st.scale[deg.rem_euclid(7) as usize] + 12 * o) as f32 / 12.0)
    };
    // four chords, then the same four with a different ending
    let mut walk = vec![0];
    for _ in 0..3 {
        walk.push(*r.pick(&[0, 2, 3, 4, 5]));
    }
    let chords: Vec<i32> = walk.iter().chain(walk[..3].iter()).copied().chain([4]).collect();
    // a phrase of rhythm and shape that comes back changed
    let motif: Vec<(f32, i32)> = {
        let mut x = 0.0;
        let mut v = vec![];
        let mut d = 7 + r.int(0, 3);
        while x < 8.0 {
            let l = *r.pick(&[0.5, 0.5, 1.0, 1.0, 1.5, 2.0]);
            if !r.chance(0.18) {
                v.push((x, d));
            }
            d = (d + r.int(-2, 3)).clamp(4, 14);
            x += l;
        }
        v
    };
    let solo = !kind.is_empty() && kind != "radio" && kind != "arcade";
    let lead = match kind { "piano" => 1, "guitar" | "harp" => 0, "arcade" => 2, "drum" => 9, _ => st.lead };
    let note = |a: &mut Tape, at: f32, f: f32, len: f32, g: f32| match lead {
        0 => a.pluck(at, f, (len * 2.4).min(3.0), if kind == "harp" { 0.35 } else { 0.65 }, g),
        1 => { for (k, w, d) in [(1.0, 1.0, 0.55), (2.0, 0.42, 0.30), (3.0, 0.20, 0.18), (4.02, 0.12, 0.10)] { a.ring(at, f * k, d * (len + 0.4), g * w * 0.6); } }
        2 => a.slide(at, len * 0.95, f, f * 1.001, 0.55, 0.012, g * 0.5),
        3 => { a.pad(at, len * 1.6, f * 0.5, g * 0.9); a.pad(at, len * 1.4, f * 0.75, g * 0.4); }
        4 => { a.ring(at, f * 4.0, 0.42, g * 0.5); a.ring(at, f * 8.03, 0.18, g * 0.22); a.ring(at, f * 11.2, 0.05, g * 0.15); }
        _ => {}
    };
    for (b, c) in chords.iter().enumerate() {
        let x = b as f32 * 4.0 * beat;
        if st.drone > 0.0 && !solo && kind != "arcade" {
            for (d, g) in [(0, 0.30), (2, 0.18), (4, 0.20)] {
                a.pad(x, beat * 4.6, hz(c + d), g * st.drone);
            }
        }
        if lead != 9 {
            for q in 0..4 {
                if q % 2 == 0 || solo {
                    let f = hz(c + [0, 4, 2, 4][q] - 7);
                    if kind == "arcade" { a.slide(x + q as f32 * beat, beat * 0.4, f, f, 0.9, 0.004, 0.25) } else { a.pluck(x + q as f32 * beat, f, 1.6, 0.35, if solo { 0.30 } else { 0.42 }) }
                }
            }
        }
        // percussion
        let drum = if kind == "drum" { 1 } else if solo { 0 } else { st.drum };
        for h in 0..8 {
            let at = x + h as f32 * beat * 0.5 + if h % 2 == 1 { st.swing * beat * 0.5 } else { 0.0 };
            match drum {
                1 => { if h % 4 == 0 { a.slide(at, 0.16, 120.0, 60.0, 0.0, 0.002, 0.7) } else if r.chance(0.6) { a.hiss(at, 0.05, 700.0, 400.0, 0.5, 0.002, 0.35) } }
                2 => if h == 0 { a.slide(at, 0.5, 88.0, 40.0, 0.0, 0.003, 0.9); a.hiss(at, 0.2, 200.0, 90.0, 0.8, 0.004, 0.5) },
                3 => { if h % 4 == 0 { a.slide(at, 0.14, 105.0, 50.0, 0.0, 0.002, 0.6) } if h % 4 == 2 { a.hiss(at, 0.12, 1800.0, 1300.0, 0.7, 0.002, 0.30) } a.hiss(at, 0.03, 7000.0, 6500.0, 0.6, 0.001, 0.12) }
                4 => { if h % 2 == 0 { a.slide(at, 0.15, 130.0, 44.0, 0.0, 0.001, 0.8) } if h % 4 == 2 { a.hiss(at, 0.18, 1500.0, 1100.0, 0.9, 0.001, 0.45) } a.hiss(at, 0.025, 8000.0, 7000.0, 0.6, 0.001, 0.14) }
                _ => {}
            }
        }
    }
    let up = if matches!(lead, 0 | 4) { 0 } else { -7 };
    for rep in 0..4 {
        for (i, (x, d)) in motif.iter().enumerate() {
            let at = (rep as f32 * 8.0 + x) * beat;
            let last = motif.get(i + 1).map_or(8.0, |n| n.0) - x;
            // the last time round it comes home
            let d = if rep == 3 && i + 1 == motif.len() { 7 } else if rep % 2 == 1 && i % 5 == 4 { d + 1 } else { *d };
            note(&mut a, at.min(secs - 0.05), hz(d + up), last * beat, r.range(0.40, 0.62));
        }
    }
    if kind == "radio" {
        a.dull(2600.0);
        let n = a.s.len();
        for i in 0..n {
            a.s[i] += a.r.range(-0.012, 0.012);
        }
    } else {
        a.room(if culture > 8 { 1.0 } else { 0.6 }, if culture > 8 { 0.9 } else { 0.45 });
    }
    a.looped(2.0).done(0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing in the simulation asks for a sound that nobody has made.
    #[test]
    fn every_sound_asked_for_exists() {
        fn walk(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).expect("source").flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
            }
        }
        let mut v = vec![];
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut v);
        let here = include_str!("sound.rs");
        let mut n = 0;
        for p in v {
            let t = std::fs::read_to_string(&p).expect("readable");
            for q in t.split("Sound { name: \"").skip(1) {
                let name = q.split('"').next().unwrap_or("");
                assert!(here.contains(&format!("\"{name}\"")), "{} asks for \"{name}\"", p.display());
                n += 1;
            }
        }
        assert!(n > 30, "found only {n}");
    }

    #[test]
    fn sounds_are_heard_and_end() {
        for n in ["soil_step", "stone_step", "wood_step", "metal", "glass", "door_open", "door_shut", "pistol", "shotgun", "zap", "coin", "thunder", "bell", "bird", "wind", "rain", "fire", "machine", "heart", "murmur", "chain", "chain_taut", "collar", "door_rattle", "capsule_in", "capsule_out", "ding", "sob", "laugh", "gasp", "horn", "horn_low", "beep", "whistle", "bikebell", "cardoor", "crash", "bump", "start", "cough", "stall", "whirr", "steam", "glug", "oar", "engine", "engine_big", "engine_bike", "engine_small", "electric", "chuff", "tyres", "ironshod", "freewheel", "skid", "siren", "siren_two"] {
            let v = make(n, 1);
            let rms = (v.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
            assert!(rms > 60.0, "{n} is silent: {rms}");
            assert!(v.len() as f32 / RATE < 14.0);
            let click = v.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap_or(0);
            assert!(click < 60000, "{n} clicks");
            if LOOPS.contains(&n) {
                // the seam is no rougher than the rest of it
                let seam = (v[0] as i32 - v[v.len() - 1] as i32).abs();
                assert!(seam < click + 200, "{n} seam {seam} against {click}");
            } else {
                assert!(v[v.len() - 1].abs() < 2500, "{n} is cut off");
            }
        }
        for k in 0..5 {
            assert!(syllable(k, 0).iter().any(|v| v.abs() > 8000));
        }
    }

    #[test]
    fn every_people_has_its_music() {
        let t = std::time::Instant::now();
        let v: Vec<Vec<i16>> = (0..10).map(|c| tune(c, 5, "")).collect();
        eprintln!("ten tunes in {:?}", t.elapsed());
        for (i, a) in v.iter().enumerate() {
            let s = a.len() as f32 / RATE;
            assert!((14.0..40.0).contains(&s), "tune {i} lasts {s}");
            assert!(v.iter().skip(i + 1).all(|b| a != b));
        }
        assert_ne!(tune(0, 5, "piano"), tune(0, 5, "guitar"));
    }
}
