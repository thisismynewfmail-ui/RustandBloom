//! What comes out of the throats of animals, and what a morning full of them sounds like.
//!
//! A throat is something that buzzes and a pipe that it buzzes into. The buzz has a pitch that goes somewhere,
//! an edge (a flute has none, a goose has nothing else), breath in it, and cords that do not beat evenly; the pipe rings
//! at two or three places. Insects have no throat: they scrape, and are made of hisses and rings.

use super::{Tape, RATE};
use crate::rng::{hash_str, Rng};
use std::f32::consts::{PI, TAU};

struct Throat<'a> {
    /// pitch over the length of the call, Hz, at even distances, and how loud, 0 .. 1
    pitch: &'a [f32],
    loud: &'a [f32],
    edge: f32,
    breath: f32,
    /// how unevenly the cords beat: 0 a bell .. 1 a bear
    rough: f32,
    /// a shake: times a second, how much of the pitch, how much of the loudness
    shake: (f32, f32, f32),
    /// where the pipe rings: from, to, how strongly
    pipe: &'a [(f32, f32, f32)],
}
const T: Throat<'static> = Throat { pitch: &[300.0], loud: &[0.0, 1.0, 0.8, 0.0], edge: 0.8, breath: 0.05, rough: 0.12, shake: (0.0, 0.0, 0.0), pipe: &[] };

fn along(v: &[f32], t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0) * (v.len() - 1) as f32;
    let i = (x as usize).min(v.len().saturating_sub(2));
    if v.len() < 2 {
        return v[0];
    }
    let k = x - i as f32;
    v[i] + (v[i + 1] - v[i]) * k * k * (3.0 - 2.0 * k)
}

impl Tape {
    fn call(&mut self, at: f32, secs: f32, q: &Throat, gain: f32) {
        let (a, b) = self.span(at, secs);
        let n = (secs * RATE).max(1.0);
        let (mut p, mut odd, mut beat) = (0.0f32, 1.0f32, 1.0f32);
        let mut st = [[0.0f32; 2]; 4];
        for i in a..b {
            let (t, s) = ((i - a) as f32 / n, (i - a) as f32 / RATE);
            let w = (s * q.shake.0 * TAU).sin();
            let d = (along(q.pitch, t) * (1.0 + w * q.shake.1) * odd / RATE).min(0.4);
            p += d;
            if p >= 1.0 {
                p -= 1.0;
                odd = 1.0 + self.r.range(-1.0, 1.0) * q.rough * 0.16;
                beat = 1.0 - self.r.f32() * q.rough * 0.75;
            }
            // (a corner rounded off, so that high ones do not whistle in the wrong places)
            let soft = if p < d { let k = p / d; k + k - k * k - 1.0 } else if p > 1.0 - d { let k = (p - 1.0) / d; k * k + k + k + 1.0 } else { 0.0 };
            let saw = 1.0 - 2.0 * p + soft;
            let v = ((p * TAU).sin() * (1.0 - q.edge) + saw * q.edge) * beat;
            let x = self.r.range(-1.0, 1.0);
            let src = v * (1.0 - q.breath) + x * q.breath * (0.6 + 0.4 * (p * TAU).sin());
            let mut o = if q.pipe.is_empty() { src } else { src * 0.10 };
            for (k, m) in q.pipe.iter().enumerate().take(4) {
                let g = (2.0 * (PI * m.0 * (m.1 / m.0).powf(t) / RATE).sin()).min(0.95);
                let y = &mut st[k];
                y[0] += g * y[1];
                let high = src - y[0] - 0.18 * y[1];
                y[1] += g * high;
                o += y[1] * m.2;
            }
            let ends = (s / 0.004).min(1.0) * ((secs - s) / 0.008).clamp(0.0, 1.0);
            self.s[i] += o * along(q.loud, t) * (1.0 - q.shake.2 * (0.5 - 0.5 * w)) * ends * gain;
        }
    }
    /// One ridge drawn over another, over and over: so many a second, then so many.
    #[allow(clippy::too_many_arguments)]
    fn scrape(&mut self, at: f32, secs: f32, r0: f32, r1: f32, f: f32, gain: f32) {
        let mut x = 0.0;
        while x < secs {
            let t = x / secs;
            let k = self.r.range(0.7, 1.0) * (t * 8.0).min(1.0) * ((1.0 - t) * 4.0).min(1.0);
            let q = f * self.r.range(0.94, 1.06);
            self.ring(at + x, q, 0.0022, k * gain);
            self.hiss(at + x, 0.006, q * 1.3, q, 0.5, 0.0005, k * gain * 0.5);
            x += 1.0 / (r0 + (r1 - r0) * t) * self.r.range(0.93, 1.07);
        }
    }
}

/// Voices that are another's, higher or lower and longer or shorter: whose, how high, how long.
const LIKE: &[(&str, &str, f32, f32)] = &[
    ("baa", "bleat", 0.78, 1.15), ("ibex", "bleat", 1.45, 0.45), ("oink", "grunt", 1.75, 0.8), ("oryx", "bellow", 1.3, 0.7), ("buffalo", "bellow", 0.92, 1.1), ("moose", "moo", 1.55, 1.1),
    ("wildhorse", "neigh", 0.88, 0.8), ("whitebear", "roar", 0.86, 1.2), ("tiger", "roar_cat", 1.12, 0.8), ("jackal", "yip", 0.78, 1.5), ("snowcat", "yowl", 1.2, 1.2), ("mammoth", "trumpet", 0.72, 1.3),
    ("wolverine", "snarl", 0.8, 1.2), ("flamingo", "honk", 1.12, 0.7), ("salamander", "gurgle", 0.8, 0.8), ("otter", "chitter", 0.72, 1.1), ("tapir", "whistle", 0.62, 2.4), ("adder", "hiss", 0.8, 1.3), ("croc", "bellow", 0.55, 1.2),
    ("grouse", "cluck", 0.8, 1.1), ("viper", "hiss", 1.2, 1.0), ("vulture", "hiss", 0.6, 0.8),
];

/// How far off somebody can still hear it, metres.
pub fn carry(name: &str) -> Option<f32> {
    if DAWNS.contains(&name) {
        return Some(70.0);
    }
    let of = LIKE.iter().find(|l| l.0 == name).map_or(name, |l| l.1);
    Some(match of {
        // (the last is no animal, but a mountain; it is heard from as far off)
        "howl" | "roar_cat" | "trumpet" | "rumble" => 420.0,
        "bugle" | "whoop" | "crane" => 340.0,
        "bellow" | "roar" | "bray" | "owl" | "eagle" => 220.0,
        "honk" | "crow" | "gull" | "yowl" | "yip" | "whistle" | "scream_bird" | "neigh" | "moo" | "bark" => 170.0,
        "deer" | "reindeer" | "groan_beast" | "cough" | "croak" | "seal" | "quack" | "bleat" | "clatter" | "rasp" | "slap" | "stridor" => 120.0,
        "hum" | "grunt" | "cluck" | "snarl" | "frog" | "chatter" | "click_beast" | "squeal" | "rattle_beast" | "gurgle" | "hare" | "meow" | "grind" | "keen" => 85.0,
        "chitter" | "squeak" | "hiss" | "buzz" | "bat" | "flutter" | "thump" | "tick" | "plop" | "bird" => 45.0,
        _ => return None,
    })
}

/// Choruses, that go on until told to stop. Which of them belongs to a place is for `Biome` to say.
pub const DAWNS: &[&str] = &["dawn_wood", "dawn_open", "dawn_marsh", "dawn_jungle", "dawn_dry", "frogs", "cicadas", "dread"];

pub fn voice(name: &str, take: u32) -> Option<Vec<i16>> {
    let (of, high, long) = LIKE.iter().find(|l| l.0 == name).map_or((name, 1.0, 1.0), |l| (l.1, l.2, l.3));
    let seed = hash_str(0, name) ^ (take as u64) << 40;
    let mut g = Rng::new(seed ^ 11);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    // nobody has quite the same throat
    let k = high * v(0.94, 1.06);
    let t = |s: f32| Tape::new(s * long + 0.05, seed);
    let l = long;
    Some(match of {
        // ---- those that eat grass
        "deer" => {
            // a bark, a little hoarse; and once in a while a buck who has something to say
            let mut a = t(1.7);
            if take % 3 == 0 {
                a.call(0.0, 1.5, &Throat { pitch: &[96.0 * k, 104.0 * k, 88.0 * k, 72.0 * k], loud: &[0.0, 1.0, 0.7, 0.0], edge: 0.95, rough: 0.9, breath: 0.25, shake: (21.0, 0.02, 0.5), pipe: &[(420.0, 360.0, 0.5), (1150.0, 900.0, 0.24)] }, 1.0);
            } else {
                for i in 0..1 + take % 2 {
                    a.call(i as f32 * 0.7, 0.26, &Throat { pitch: &[340.0 * k, 420.0 * k, 250.0 * k], loud: &[0.6, 1.0, 0.0], edge: 0.8, rough: 0.7, breath: 0.40, pipe: &[(760.0, 640.0, 0.5), (1500.0, 1300.0, 0.3)], ..T }, 1.0);
                }
            }
            a.room(0.5, 0.35);
            a.done(0.5)
        }
        "reindeer" => { let mut a = t(1.6); for i in 0..3 { a.call(i as f32 * 0.46, 0.24, &Throat { pitch: &[78.0 * k, 92.0 * k, 66.0 * k], loud: &[0.3, 1.0, 0.0], edge: 1.0, rough: 0.9, breath: 0.2, pipe: &[(320.0, 280.0, 0.6), (880.0, 760.0, 0.2)], ..T }, 1.0); } a.dull(2200.0); a.done(0.45) }
        "bellow" => {
            let mut a = t(2.3);
            let f = 74.0 * k;
            a.call(0.0, 2.1 * l, &Throat { pitch: &[f * 0.9, f * 1.35, f * 1.25, f * 0.8], loud: &[0.0, 0.9, 1.0, 0.5, 0.0], edge: 1.0, rough: 0.85, breath: 0.16, shake: (13.0, 0.02, 0.22), pipe: &[(300.0, 420.0, 0.6), (760.0, 900.0, 0.28), (1900.0, 1700.0, 0.06)] }, 1.0);
            a.dull(2400.0);
            a.room(0.6, 0.4);
            a.done(0.65)
        }
        "moo" => {
            let mut a = t(2.3);
            let f = 100.0 * k;
            a.call(0.0, 2.1 * l, &Throat { pitch: &[f, f * 1.22, f * 1.34, f * 1.16, f * 0.8], loud: &[0.0, 0.5, 1.0, 0.8, 0.0], edge: 0.92, rough: 0.14, breath: 0.05, shake: (5.0, 0.008, 0.06), pipe: &[(230.0, 620.0, 0.6), (700.0, 1040.0, 0.3), (2100.0, 2400.0, 0.05)] }, 1.0);
            a.dull(2600.0);
            a.room(0.5, 0.3);
            a.done(0.6)
        }
        "bugle" => {
            // up from the boots to a whistle, held as long as there is breath, and a few grunts to finish
            let mut a = t(3.6);
            let f = 1050.0 * k * v(0.9, 1.15);
            a.call(0.0, 0.7, &Throat { pitch: &[140.0, 190.0, 420.0], loud: &[0.0, 0.8, 0.5], edge: 0.9, rough: 0.6, breath: 0.2, pipe: &[(420.0, 700.0, 0.4), (1100.0, 1300.0, 0.2)], ..T }, 0.6);
            a.call(0.45, 2.1, &Throat { pitch: &[f * 0.45, f * 0.9, f, f * 1.03, f * 0.98, f * 0.5], loud: &[0.0, 0.8, 1.0, 1.0, 0.8, 0.0], edge: 0.12, rough: 0.02, breath: 0.05, shake: (6.0, 0.006, 0.05), pipe: &[] }, 0.7);
            for i in 0..3 {
                a.call(2.65 + i as f32 * 0.27, 0.16, &Throat { pitch: &[120.0, 90.0], loud: &[1.0, 0.0], edge: 1.0, rough: 0.8, breath: 0.3, pipe: &[(500.0, 400.0, 0.5)], ..T }, 0.5);
            }
            a.room(1.0, 0.6);
            a.done(0.55)
        }
        "bleat" => {
            let mut a = t(1.2);
            let f = 330.0 * k * v(0.9, 1.1);
            a.call(0.0, v(0.75, 1.1) * l, &Throat { pitch: &[f * 0.86, f * 1.06, f, f * 0.82], loud: &[0.0, 1.0, 0.85, 0.6, 0.0], edge: 0.95, rough: 0.25, breath: 0.10, shake: (v(7.5, 10.0), 0.022, 0.55), pipe: &[(700.0, 820.0, 0.5), (1500.0, 1350.0, 0.36), (2900.0, 2700.0, 0.12)] }, 1.0);
            a.done(0.5)
        }
        "whistle" => {
            let mut a = t(0.9);
            let f = 2750.0 * k;
            for i in 0..1 + (take % 3) / 2 {
                a.call(i as f32 * 0.42, v(0.20, 0.32) * l, &Throat { pitch: &[f * 1.02, f * 1.14, f * 0.86], loud: &[0.2, 1.0, 0.8, 0.0], edge: 0.08, rough: 0.02, breath: 0.10, ..T }, 1.0);
            }
            a.room(0.8, 0.5);
            a.done(0.42)
        }
        "neigh" => {
            let mut a = t(2.4);
            let f = 1050.0 * k;
            a.call(0.0, 1.6 * l, &Throat { pitch: &[f * 0.75, f * 1.15, f, f * 0.72, f * 0.45], loud: &[0.0, 1.0, 0.9, 0.7, 0.2], edge: 0.8, rough: 0.35, breath: 0.12, shake: (11.0, 0.055, 0.45), pipe: &[(1300.0, 900.0, 0.4), (2300.0, 1700.0, 0.3), (3600.0, 3000.0, 0.1)] }, 0.8);
            for i in 0..4 {
                a.call((1.45 + i as f32 * 0.11) * l, 0.085, &Throat { pitch: &[210.0 * k, 150.0 * k], loud: &[1.0, 0.0], edge: 1.0, rough: 0.7, breath: 0.35, pipe: &[(600.0, 500.0, 0.5), (1400.0, 1200.0, 0.2)], ..T }, 0.6);
            }
            a.room(0.4, 0.3);
            a.done(0.55)
        }
        "bray" => {
            // in, and out, and in again
            let mut a = t(1.9);
            for i in 0..4 {
                let x = i as f32 * 0.44;
                a.call(x, 0.17, &Throat { pitch: &[620.0 * k, 900.0 * k], loud: &[0.2, 1.0, 0.2], edge: 0.7, rough: 0.5, breath: 0.35, pipe: &[(1300.0, 1700.0, 0.4), (2600.0, 2800.0, 0.2)], ..T }, 0.8);
                a.call(x + 0.19, 0.2, &Throat { pitch: &[330.0 * k, 250.0 * k], loud: &[0.4, 1.0, 0.0], edge: 0.95, rough: 0.55, breath: 0.2, pipe: &[(700.0, 600.0, 0.5), (1500.0, 1300.0, 0.25)], ..T }, 0.9);
            }
            a.done(0.5)
        }
        "trumpet" => {
            let mut a = t(2.0);
            let f = 430.0 * k;
            a.call(0.0, 0.5, &Throat { pitch: &[52.0, 60.0], loud: &[0.0, 0.8, 0.3], edge: 1.0, rough: 0.6, breath: 0.2, pipe: &[(160.0, 220.0, 0.8)], ..T }, 0.7);
            a.call(0.22, 1.45 * l, &Throat { pitch: &[f * 0.6, f * 1.1, f * 1.28, f * 1.2, f * 0.7], loud: &[0.0, 1.0, 0.9, 1.0, 0.0], edge: 1.0, rough: 0.55, breath: 0.12, shake: (17.0, 0.015, 0.2), pipe: &[(900.0, 1300.0, 0.4), (2100.0, 2500.0, 0.4), (3800.0, 4200.0, 0.2)] }, 1.0);
            a.room(0.9, 0.5);
            a.done(0.75)
        }
        "groan_beast" => { let mut a = t(1.9); a.call(0.0, 1.7, &Throat { pitch: &[120.0 * k, 165.0 * k, 130.0 * k, 90.0 * k], loud: &[0.0, 0.9, 1.0, 0.0], edge: 1.0, rough: 0.6, breath: 0.12, shake: (15.0, 0.05, 0.6), pipe: &[(420.0, 560.0, 0.6), (1100.0, 900.0, 0.3)] }, 1.0); a.dull(2600.0); a.done(0.5) }
        "hum" => { let mut a = t(1.7); a.call(0.0, 1.5, &Throat { pitch: &[78.0 * k, 92.0 * k, 84.0 * k], loud: &[0.0, 0.8, 1.0, 0.0], edge: 0.5, rough: 0.12, breath: 0.12, pipe: &[(190.0, 230.0, 0.7)], ..T }, 1.0); a.hiss(1.15, 0.3, 900.0, 300.0, 0.5, 0.02, 0.35); a.dull(900.0); a.done(0.35) }
        "thump" => { let mut a = t(0.55); for i in 0..2 { let x = i as f32 * 0.19; a.slide(x, 0.1, 96.0, 52.0, 0.0, 0.003, 1.0); a.hiss(x, 0.04, 500.0, 200.0, 0.8, 0.002, 0.7); } a.done(0.45) }
        "hare" => { let mut a = t(1.1); for i in 0..3 { a.call(i as f32 * 0.32, 0.28, &Throat { pitch: &[900.0 * k, 1250.0 * k, 820.0 * k], loud: &[0.3, 1.0, 0.0], edge: 0.7, rough: 0.5, breath: 0.2, pipe: &[(1500.0, 1800.0, 0.3), (3000.0, 2700.0, 0.3)], ..T }, 1.0); } a.done(0.4) }
        "grunt" => {
            let mut a = t(1.1);
            let mut x = 0.0;
            for _ in 0..2 + take % 3 {
                let f = 82.0 * k * v(0.85, 1.2);
                a.call(x, 0.14 * l, &Throat { pitch: &[f, f * 1.2, f * 0.7], loud: &[0.5, 1.0, 0.0], edge: 1.0, rough: 0.8, breath: 0.30, pipe: &[(430.0 * high.sqrt(), 360.0, 0.6), (1150.0, 950.0, 0.28)], ..T }, v(0.6, 1.0));
                x += v(0.17, 0.30);
            }
            a.dull(3000.0);
            a.done(0.45)
        }
        "squeal" => {
            // something in it that was a pig, and something that was not
            let mut a = t(1.7);
            a.call(0.0, 1.3, &Throat { pitch: &[620.0 * k, 1150.0 * k, 980.0 * k, 1300.0 * k, 540.0 * k], loud: &[0.0, 1.0, 0.7, 1.0, 0.0], edge: 1.0, rough: 0.8, breath: 0.15, shake: (27.0, 0.05, 0.4), pipe: &[(1200.0, 1500.0, 0.3), (2700.0, 2400.0, 0.3)] }, 0.7);
            a.call(0.1, 1.5, &Throat { pitch: &[66.0, 58.0, 49.0], loud: &[0.0, 1.0, 0.8, 0.0], edge: 1.0, rough: 0.9, breath: 0.2, pipe: &[(240.0, 180.0, 0.8)], ..T }, 0.8);
            a.done(0.55)
        }
        "slap" => { let mut a = t(1.0); a.hiss(0.0, 0.05, 1800.0, 500.0, 0.9, 0.0006, 1.6); a.slide(0.0, 0.13, 170.0, 60.0, 0.0, 0.001, 1.2); a.hiss(0.02, 0.8, 2600.0, 700.0, 1.1, 0.02, 0.6); for _ in 0..9 { a.slide(v(0.08, 0.6), 0.05, v(500.0, 900.0), v(900.0, 1700.0), 0.0, 0.004, v(0.05, 0.2)); } a.room(0.6, 0.3); a.done(0.7) }
        "chitter" => { let mut a = t(1.1); let f = 2300.0 * k; let n = 7 + take % 5; for i in 0..n { a.call(i as f32 * 0.085 * l, 0.055, &Throat { pitch: &[f * 0.8, f * 1.3, f * 0.7], loud: &[0.6, 1.0, 0.0], edge: 0.5, rough: 0.35, breath: 0.22, ..T }, v(0.5, 1.0)); } a.done(0.32) }
        // ---- those that do not
        "howl" => {
            let mut a = t(4.2);
            let f = 390.0 * k * v(0.88, 1.12);
            a.call(0.0, v(3.2, 4.0), &Throat { pitch: &[f * 0.55, f * 1.02, f * 1.12, f * 1.10, f * 1.05, f * 0.95, f * 0.66], loud: &[0.0, 0.8, 1.0, 1.0, 0.9, 0.6, 0.0], edge: 0.24, rough: 0.05, breath: 0.05, shake: (4.4, 0.010, 0.08), pipe: &[(620.0, 520.0, 0.35), (1300.0, 1000.0, 0.10)] }, 1.0);
            a.room(1.0, 0.8);
            a.done(0.55)
        }
        "yip" => {
            let mut a = t(1.7);
            let n = 3 + take % 3;
            for i in 0..n {
                let f = 640.0 * k * v(0.9, 1.15);
                let last = i + 1 == n;
                a.call(i as f32 * 0.21, if last { 0.34 * l } else { 0.12 }, &Throat { pitch: &[f, f * 1.7, f * if last { 1.2 } else { 0.9 }], loud: &[0.5, 1.0, 0.0], edge: 0.75, rough: 0.35, breath: 0.16, pipe: &[(1000.0, 1300.0, 0.4), (2300.0, 2100.0, 0.25)], ..T }, 1.0);
            }
            a.room(0.7, 0.45);
            a.done(0.48)
        }
        "bark" => { let mut a = t(1.0); for i in 0..2 + take % 2 { let f = 330.0 * k * v(0.92, 1.1); a.call(i as f32 * 0.27, 0.15, &Throat { pitch: &[f * 0.9, f * 1.5, f * 0.7], loud: &[0.7, 1.0, 0.0], edge: 0.95, rough: 0.5, breath: 0.22, pipe: &[(780.0, 640.0, 0.5), (1700.0, 1400.0, 0.3)], ..T }, 1.0); } a.room(0.3, 0.25); a.done(0.6) }
        "snarl" => { let mut a = t(1.5); let f = 98.0 * k; a.call(0.0, 1.3 * l, &Throat { pitch: &[f, f * 1.25, f * 1.5, f * 0.9], loud: &[0.0, 0.6, 1.0, 0.0], edge: 1.0, rough: 0.85, breath: 0.38, shake: (27.0, 0.05, 0.75), pipe: &[(560.0, 900.0, 0.5), (1500.0, 2100.0, 0.35), (3200.0, 3600.0, 0.12)] }, 1.0); a.done(0.5) }
        "roar" => { let mut a = t(1.9); let f = 86.0 * k; a.call(0.0, 1.6 * l, &Throat { pitch: &[f, f * 1.6, f * 1.45, f * 0.8], loud: &[0.0, 1.0, 0.9, 0.0], edge: 1.0, rough: 1.0, breath: 0.42, shake: (19.0, 0.03, 0.35), pipe: &[(420.0, 640.0, 0.6), (1050.0, 1250.0, 0.35), (2400.0, 2200.0, 0.12)] }, 1.0); a.dull(4200.0); a.room(0.7, 0.4); a.done(0.72) }
        "roar_cat" => {
            // two or three long ones, and then a row of short, each a little less sure of itself
            let mut a = t(4.6);
            let f = 118.0 * k;
            for i in 0..2 {
                a.call(i as f32 * 1.35 * l, 1.2 * l, &Throat { pitch: &[f * 0.8, f * 1.5, f * 1.35, f * 0.7], loud: &[0.0, 1.0, 0.85, 0.0], edge: 1.0, rough: 0.8, breath: 0.30, pipe: &[(340.0, 520.0, 0.7), (900.0, 760.0, 0.35), (1900.0, 1700.0, 0.08)], ..T }, 1.0 - i as f32 * 0.1);
            }
            for i in 0..4 {
                a.call((2.75 + i as f32 * 0.42) * l, 0.3, &Throat { pitch: &[f * 1.1, f * 0.7], loud: &[0.3, 1.0, 0.0], edge: 1.0, rough: 0.8, breath: 0.32, pipe: &[(400.0, 340.0, 0.7), (900.0, 700.0, 0.3)], ..T }, 0.75 - i as f32 * 0.12);
            }
            a.dull(3000.0);
            a.room(1.0, 0.55);
            a.done(0.8)
        }
        "cough" => {
            // sawing wood, with nobody there
            let mut a = t(2.1);
            for i in 0..5 {
                let out = i % 2 == 0;
                a.call(i as f32 * 0.38, 0.29, &Throat { pitch: &[if out { 88.0 } else { 124.0 } * k, if out { 66.0 } else { 140.0 } * k], loud: &[0.2, 1.0, 0.1], edge: 1.0, rough: 1.0, breath: if out { 0.45 } else { 0.70 }, shake: (34.0, 0.0, 0.7), pipe: &[(if out { 480.0 } else { 900.0 }, if out { 360.0 } else { 1200.0 }, 0.6), (1700.0, 1500.0, 0.25)] }, if out { 1.0 } else { 0.6 });
            }
            a.room(0.6, 0.35);
            a.done(0.6)
        }
        "yowl" => { let mut a = t(1.9); let f = 430.0 * k; a.call(0.0, 1.5 * l, &Throat { pitch: &[f * 0.8, f * 1.5, f * 1.75, f * 1.3, f * 0.8], loud: &[0.0, 0.9, 1.0, 0.8, 0.0], edge: 0.9, rough: 0.55, breath: 0.16, shake: (23.0, 0.02, 0.3), pipe: &[(900.0, 1500.0, 0.45), (2100.0, 1700.0, 0.3), (3400.0, 3100.0, 0.12)] }, 1.0); a.room(0.8, 0.5); a.done(0.55) }
        "meow" => { let mut a = t(0.9); let f = 520.0 * k; a.call(0.0, v(0.5, 0.75), &Throat { pitch: &[f * 0.9, f * 1.35, f * 1.3, f * 0.85], loud: &[0.0, 1.0, 0.7, 0.0], edge: 0.8, rough: 0.08, breath: 0.08, pipe: &[(700.0, 1300.0, 0.5), (2300.0, 1500.0, 0.3)], ..T }, 1.0); a.done(0.4) }
        "whoop" => {
            let mut a = t(2.9);
            for i in 0..3 {
                let f = 260.0 * k * (1.0 + i as f32 * 0.06);
                a.call(i as f32 * 0.88, 0.72, &Throat { pitch: &[f, f * 1.08, f * 1.5, f * 2.9], loud: &[0.0, 0.7, 1.0, 0.0], edge: 0.6, rough: 0.22, breath: 0.10, pipe: &[(560.0, 1100.0, 0.45), (1500.0, 2100.0, 0.18)], ..T }, 1.0);
            }
            if take % 3 == 1 {
                // and that is somebody laughing
                for i in 0..6 { a.call(2.0 + i as f32 * 0.13, 0.09, &Throat { pitch: &[700.0 * k, 1000.0 * k, 640.0 * k], loud: &[0.4, 1.0, 0.0], edge: 0.8, rough: 0.4, breath: 0.15, pipe: &[(1200.0, 1400.0, 0.4)], ..T }, 0.6); }
            }
            a.room(0.9, 0.6);
            a.done(0.55)
        }
        "hiss" => { let mut a = t(1.5); let s = v(0.9, 1.3) * l; a.hiss(0.0, s, 3400.0 * k, 5200.0 * k, 0.9, 0.12, 1.0); a.hiss(0.05, s, 6800.0 * k, 5600.0 * k, 0.9, 0.2, 0.5); a.done(0.3) }
        "seal" => { let mut a = t(1.9); for i in 0..4 { let f = 210.0 * k * v(0.92, 1.08); a.call(i as f32 * 0.42, 0.27, &Throat { pitch: &[f, f * 1.45, f * 0.9], loud: &[0.4, 1.0, 0.0], edge: 1.0, rough: 0.7, breath: 0.16, pipe: &[(620.0, 520.0, 0.6), (1350.0, 1200.0, 0.3)], ..T }, 1.0); } a.room(0.4, 0.3); a.done(0.55) }
        // ---- feathers
        "owl" => { let mut a = t(3.0); let f = 345.0 * k; for (x, s, w) in [(0.0, 0.30, 0.7), (0.62, 0.16, 0.5), (0.86, 0.22, 0.6), (1.34, 0.75, 1.0)] { a.call(x, s, &Throat { pitch: &[f, f * 1.03, f * 0.95], loud: &[0.0, 1.0, 0.8, 0.0], edge: 0.10, rough: 0.0, breath: 0.05, shake: (6.0, 0.012, 0.1), pipe: &[] }, w); } a.room(1.0, 0.7); a.done(0.42) }
        "eagle" => { let mut a = t(1.9); let f = 2350.0 * k; let n = 5 + take % 3; for i in 0..n { a.call(i as f32 * 0.17, 0.12, &Throat { pitch: &[f * 0.95, f * 1.12, f * 0.82], loud: &[0.5, 1.0, 0.0], edge: 0.35, rough: 0.12, breath: 0.08, ..T }, 1.0 - i as f32 * 0.07); } a.room(1.0, 0.5); a.done(0.4) }
        "gull" => { let mut a = t(2.3); let mut x = 0.0; for i in 0..5 { let f = 880.0 * k; a.call(x, 0.30, &Throat { pitch: &[f, f * 1.55, f * 1.3, f * 0.85], loud: &[0.2, 1.0, 0.7, 0.0], edge: 0.75, rough: 0.20, breath: 0.08, pipe: &[(1700.0, 1500.0, 0.4), (3000.0, 2700.0, 0.2)], ..T }, 1.0 - i as f32 * 0.1); x += 0.42 - i as f32 * 0.05; } a.room(0.8, 0.35); a.done(0.45) }
        "honk" => { let mut a = t(1.3); for i in 0..1 + take % 2 { let f = 330.0 * k * v(0.95, 1.06); let x = i as f32 * 0.55; a.call(x, 0.12, &Throat { pitch: &[f * 0.8, f], loud: &[0.3, 1.0, 0.6], edge: 1.0, rough: 0.25, breath: 0.06, pipe: &[(900.0, 1100.0, 0.5), (2000.0, 2200.0, 0.3)], ..T }, 0.8); a.call(x + 0.11, 0.28 * l, &Throat { pitch: &[f * 1.35, f * 1.62, f * 1.4], loud: &[0.6, 1.0, 0.0], edge: 1.0, rough: 0.18, breath: 0.05, pipe: &[(1150.0, 1050.0, 0.55), (2300.0, 2100.0, 0.3)], ..T }, 1.0); } a.room(0.7, 0.35); a.done(0.5) }
        "quack" => { let mut a = t(1.2); let n = 3 + take % 3; for i in 0..n { let f = 330.0 * k * (1.0 - i as f32 * 0.03); a.call(i as f32 * 0.2, 0.14, &Throat { pitch: &[f, f * 0.9], loud: &[0.6, 1.0, 0.0], edge: 1.0, rough: 0.30, breath: 0.10, pipe: &[(1250.0, 1150.0, 0.55), (2500.0, 2300.0, 0.35)], ..T }, 1.0 - i as f32 * 0.14); } a.done(0.42) }
        "crane" => { let mut a = t(1.9); for i in 0..2 { let f = 720.0 * k; a.call(i as f32 * 0.75, 0.62, &Throat { pitch: &[f * 0.7, f * 1.05, f, f * 1.12], loud: &[0.2, 1.0, 0.9, 0.0], edge: 0.8, rough: 0.12, breath: 0.05, shake: (24.0, 0.02, 0.7), pipe: &[(1100.0, 1250.0, 0.4), (2300.0, 2400.0, 0.2)] }, 1.0); } a.room(1.0, 0.55); a.done(0.5) }
        "croak" => { let mut a = t(0.9); a.call(0.0, 0.42, &Throat { pitch: &[175.0 * k, 140.0 * k], loud: &[0.6, 1.0, 0.0], edge: 1.0, rough: 0.9, breath: 0.3, shake: (38.0, 0.0, 0.6), pipe: &[(850.0, 700.0, 0.5), (1700.0, 1500.0, 0.3)] }, 1.0); if take % 2 == 0 { a.call(0.5, 0.26, &Throat { pitch: &[160.0 * k, 120.0 * k], loud: &[0.6, 0.8, 0.0], edge: 1.0, rough: 0.9, breath: 0.3, pipe: &[(800.0, 650.0, 0.5)], ..T }, 0.7); } a.done(0.5) }
        "cluck" => {
            let mut a = t(1.9);
            let n = 3 + take % 4;
            let mut x = 0.0;
            for _ in 0..n { let f = 480.0 * k * v(0.9, 1.1); a.call(x, 0.07, &Throat { pitch: &[f, f * 1.35, f * 0.8], loud: &[0.7, 1.0, 0.0], edge: 0.9, rough: 0.2, breath: 0.15, pipe: &[(950.0, 1050.0, 0.5), (2200.0, 2000.0, 0.2)], ..T }, v(0.5, 0.9)); x += v(0.14, 0.27); }
            if take % 3 == 0 { a.call(x, 0.42, &Throat { pitch: &[560.0 * k, 900.0 * k, 1000.0 * k, 640.0 * k], loud: &[0.4, 1.0, 0.8, 0.0], edge: 0.9, rough: 0.2, breath: 0.1, pipe: &[(1100.0, 1500.0, 0.5), (2500.0, 2600.0, 0.2)], ..T }, 1.0); }
            a.done(0.36)
        }
        "chatter" => { let mut a = t(1.5); for _ in 0..16 { let x = v(0.0, 1.25); match (v(0.0, 3.0)) as i32 { 0 => a.slide(x, v(0.06, 0.16), v(1800.0, 3600.0), v(1500.0, 5200.0), 0.05, 0.01, v(0.2, 0.5)), 1 => { for i in 0..5 { a.ring(x + i as f32 * 0.018, v(2400.0, 3400.0), 0.004, 0.5); } } _ => a.hiss(x, 0.05, v(2400.0, 4200.0), 3000.0, 0.4, 0.006, 0.5) } } a.done(0.28) }
        "scream_bird" => { let mut a = t(1.7); let f = 1500.0 * k; a.call(0.0, 1.4, &Throat { pitch: &[f * 0.8, f * 1.25, f * 1.1, f * 0.6], loud: &[0.0, 1.0, 0.9, 0.0], edge: 1.0, rough: 0.9, breath: 0.35, shake: (31.0, 0.03, 0.45), pipe: &[(2300.0, 1800.0, 0.5), (3900.0, 3000.0, 0.3)] }, 1.0); a.room(1.0, 0.6); a.done(0.55) }
        "bat" => { let mut a = t(0.7); for _ in 0..5 + take % 4 { a.slide(v(0.0, 0.6), 0.022, v(8600.0, 11000.0), v(5200.0, 6800.0), 0.1, 0.002, v(0.3, 1.0)); } a.done(0.12) }
        // ---- the small and the damp
        "frog" => {
            let mut a = t(1.3);
            match take % 3 {
                0 => { for i in 0..2 { a.call(i as f32 * 0.42, 0.34, &Throat { pitch: &[88.0 * k, 104.0 * k, 90.0 * k], loud: &[0.1, 1.0, 0.0], edge: 1.0, rough: 0.2, breath: 0.03, shake: (31.0, 0.0, 0.85), pipe: &[(320.0, 420.0, 0.7), (1300.0, 1500.0, 0.3)] }, 1.0); } }
                1 => { for i in 0..3 { a.call(i as f32 * 0.30, 0.17, &Throat { pitch: &[230.0 * k, 330.0 * k], loud: &[0.4, 1.0, 0.0], edge: 0.9, rough: 0.1, breath: 0.03, shake: (52.0, 0.0, 0.8), pipe: &[(700.0, 900.0, 0.5), (1900.0, 2100.0, 0.4)] }, 1.0); } }
                _ => { for i in 0..5 { a.call(i as f32 * 0.2, 0.08, &Throat { pitch: &[2300.0 * k, 2650.0 * k], loud: &[0.3, 1.0, 0.0], edge: 0.06, rough: 0.0, breath: 0.02, ..T }, 0.6); } }
            }
            a.done(0.36)
        }
        "buzz" => { let mut a = t(1.3); a.call(0.0, 1.2, &Throat { pitch: &[215.0 * k, 240.0 * k, 205.0 * k], loud: &[0.0, 1.0, 0.8, 0.0], edge: 0.8, rough: 0.25, breath: 0.05, shake: (4.0, 0.05, 0.25), pipe: &[(700.0, 900.0, 0.3)] }, 0.7); a.call(0.1, 1.1, &Throat { pitch: &[262.0 * k, 231.0 * k, 255.0 * k], loud: &[0.0, 1.0, 0.0], edge: 0.8, rough: 0.25, breath: 0.05, ..T }, 0.4); a.dull(2600.0); a.done(0.20) }
        "tick" => { let mut a = t(0.5); for _ in 0..5 { let x = v(0.0, 0.4); a.ring(x, v(1900.0, 3200.0), 0.005, 0.8); a.hiss(x, 0.01, 4000.0, 2500.0, 0.6, 0.0005, 0.5); } a.done(0.2) }
        "plop" => { let mut a = t(0.7); a.slide(0.0, 0.07, 280.0 * k, 760.0 * k, 0.0, 0.004, 1.0); a.hiss(0.02, 0.4, 1900.0, 700.0, 1.0, 0.01, 0.5); a.slide(0.13, 0.05, 520.0, 980.0, 0.0, 0.004, 0.35); a.done(0.32) }
        // ---- what nobody has a friendly name for
        "rasp" => {
            // a breath drawn in over something ragged, and let out again too late
            let mut a = t(2.9);
            a.call(0.0, 1.3, &Throat { pitch: &[38.0 * k, 46.0 * k, 70.0 * k], loud: &[0.0, 0.7, 1.0, 0.0], edge: 1.0, rough: 1.0, breath: 0.72, shake: (17.0, 0.0, 0.55), pipe: &[(500.0, 1500.0, 0.5), (1400.0, 3100.0, 0.4), (2900.0, 4300.0, 0.15)] }, 0.9);
            a.call(1.55, 1.25, &Throat { pitch: &[96.0 * k, 74.0 * k, 41.0 * k], loud: &[0.0, 1.0, 0.7, 0.0], edge: 1.0, rough: 1.0, breath: 0.5, shake: (11.0, 0.04, 0.7), pipe: &[(700.0, 320.0, 0.6), (1700.0, 800.0, 0.3)] }, 1.0);
            a.room(0.6, 0.4);
            a.done(0.55)
        }
        "click_beast" => { let mut a = t(1.4); let (mut x, mut gap) = (0.0, 0.17 * v(0.8, 1.2)); let f = 1150.0 * k; while x < 1.15 { a.ring(x, f * v(0.95, 1.05), 0.006, 1.0); a.ring(x, f * 2.3, 0.004, 0.5); a.hiss(x, 0.012, 3600.0, 1500.0, 0.6, 0.0006, 0.7); x += gap; gap = (gap * 0.86).max(0.032); } a.done(0.42) }
        "clatter" => { let mut a = t(1.8); let (mut x, mut gap) = (0.0, 0.05); while x < 1.5 { a.ring(x, 640.0 * k * v(0.95, 1.05), 0.014, 1.0); a.ring(x, 1500.0 * k, 0.008, 0.6); a.hiss(x, 0.02, 2600.0, 1200.0, 0.7, 0.0008, 0.5); x += gap; gap *= 1.055; } a.room(0.7, 0.45); a.done(0.5) }
        "stridor" => { let mut a = t(1.7); for i in 0..3 { a.scrape(i as f32 * 0.52, 0.42, 70.0, 165.0, 3100.0 * k * v(0.95, 1.05), 0.8); } a.done(0.38) }
        "rattle_beast" => { let mut a = t(1.9); let mut x = 0.0f32; while x < 1.55 { let w = (x * 3.0).min(1.0) * ((1.7 - x) * 2.0).min(1.0); a.ring(x, v(1700.0, 4300.0) * k, v(0.008, 0.03), w * v(0.3, 0.9)); a.hiss(x, 0.012, 5200.0, 2600.0, 0.6, 0.0006, w * 0.5); x += v(0.012, 0.034); } a.done(0.4) }
        "grind" => { let mut a = t(2.7); a.scrape(0.0, 2.4, 24.0, 15.0, 520.0 * k, 0.7); a.hiss(0.0, 2.4, 900.0, 600.0, 0.5, 0.4, 0.7); for f in [411.0, 677.0] { a.ring(v(0.2, 1.2), f * k, 0.32, 0.25); } a.dull(2600.0); a.room(0.5, 0.35); a.done(0.4) }
        "gurgle" => { let mut a = t(1.9); let n = 22; for i in 0..n { let x = i as f32 / n as f32 * 1.45 * l; let f = v(120.0, 330.0) * k; a.slide(x, v(0.05, 0.13), f, f * v(1.3, 2.3), 0.1, 0.006, v(0.3, 1.0)); } a.call(0.0, 1.6 * l, &Throat { pitch: &[62.0 * k, 74.0 * k, 50.0 * k], loud: &[0.0, 1.0, 0.0], edge: 1.0, rough: 0.9, breath: 0.3, shake: (9.0, 0.05, 0.6), pipe: &[(260.0, 380.0, 0.7)] }, 0.8); a.dull(1700.0); a.done(0.45) }
        "flutter" => { let mut a = t(1.7); let mut x = 0.0f32; while x < 1.4 { a.hiss(x, 0.035, v(500.0, 900.0), 300.0, 0.7, 0.010, (x * 4.0).min(1.0) * ((1.6 - x) * 2.0).min(1.0) * v(0.6, 1.0)); x += 0.048; } a.done(0.16) }
        "keen" => {
            // thin, and very nearly a person
            let mut a = t(2.6);
            for i in 0..3 { let f = [1260.0, 1190.0, 1340.0][i] * k; a.call(i as f32 * 0.12, 2.0, &Throat { pitch: &[f, f * 1.06, f * 0.98, f * 0.80], loud: &[0.0, 0.7, 1.0, 0.0], edge: 0.05, rough: 0.0, breath: 0.10, shake: (5.0 + i as f32 * 0.7, 0.02, 0.4), pipe: &[] }, 0.5); }
            let mut x = 0.0;
            while x < 2.2 { a.hiss(x, 0.035, 700.0, 300.0, 0.7, 0.010, 0.4); x += 0.055; }
            a.room(1.0, 0.8);
            a.done(0.26)
        }
        "squeak" => { let mut a = t(0.8); for i in 0..2 + take % 3 { let f = 3300.0 * k * v(0.9, 1.15); a.call(i as f32 * 0.16, 0.10, &Throat { pitch: &[f, f * 1.2, f * 0.9], loud: &[0.5, 1.0, 0.0], edge: 0.3, rough: 0.25, breath: 0.12, ..T }, 1.0); } for f in [2100.0, 3170.0] { a.ring(v(0.1, 0.4), f, 0.03, 0.25); } a.done(0.26) }
        _ => return chorus(name, seed),
    })
}

/// Twelve seconds of everybody at once, each bird with its own two or three notes and its own patience, and most of them
/// a long way off.
fn chorus(name: &str, seed: u64) -> Option<Vec<i16>> {
    if !DAWNS.contains(&name) {
        return None;
    }
    let mut g = Rng::new(seed ^ 3);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let mut a = Tape::new(13.0, seed);
    match name {
        "frogs" => {
            for i in 0..9 {
                let (f, far, gap) = (v(140.0, 420.0), v(0.10, 0.7), v(0.45, 1.3));
                let small = i % 3 == 0;
                let mut x = v(0.0, 1.2);
                while x < 12.6 {
                    if small {
                        a.call(x, 0.07, &Throat { pitch: &[f * 9.0, f * 9.8], loud: &[0.3, 1.0, 0.0], edge: 0.05, rough: 0.0, breath: 0.02, ..T }, far * 0.35);
                    } else {
                        a.call(x, 0.24, &Throat { pitch: &[f * 0.9, f * 1.2, f], loud: &[0.2, 1.0, 0.0], edge: 0.95, rough: 0.12, breath: 0.03, shake: (v(26.0, 48.0), 0.0, 0.85), pipe: &[(f * 3.1, f * 3.6, 0.5), (f * 7.0, f * 7.6, 0.25)] }, far);
                    }
                    x += gap * if small { 0.4 } else { 1.0 } * v(0.85, 1.25);
                }
            }
            a.room(0.8, 0.4);
        }
        "cicadas" => {
            for i in 0..4 {
                let f = 4200.0 + i as f32 * 520.0 + v(-120.0, 120.0);
                let beat = v(38.0, 64.0);
                let n = a.s.len();
                let slow = v(0.25, 0.6);
                let mut p = 0.0f32;
                for k in 0..n {
                    let t = k as f32 / RATE;
                    p = (p + f / RATE).fract();
                    let w = 0.5 + 0.5 * (t * beat * TAU).sin();
                    a.s[k] += (p * TAU).sin() * w * w * (0.35 + 0.65 * (t * slow * TAU / 12.0 * 3.0 + i as f32).sin().max(0.0)) * 0.3;
                }
            }
        }
        "dread" => {
            // nothing sings here. Something breathes, a long way down, and something ticks
            for i in 0..5 {
                let x = i as f32 * 2.5;
                a.call(x, 3.1, &Throat { pitch: &[41.0, 47.0, 39.0], loud: &[0.0, 1.0, 0.0], edge: 1.0, rough: 0.5, breath: 0.35, pipe: &[(130.0, 170.0, 0.7), (330.0, 280.0, 0.2)], ..T }, 0.8);
            }
            for _ in 0..34 {
                let x = v(0.0, 12.4);
                a.ring(x, v(1300.0, 3800.0), 0.006, v(0.02, 0.12));
                a.slide(v(0.0, 12.4), v(0.05, 0.12), v(140.0, 260.0), v(280.0, 520.0), 0.0, 0.01, v(0.03, 0.12));
            }
            a.dull(2200.0);
            a.room(1.0, 0.9);
        }
        _ => {
            // which birds: how many of them, how high, how fast, how many notes, how much of a whistle and how much of a rattle
            let sort: &[(i32, f32, f32, f32, i32, f32)] = match name {
                "dawn_wood" => &[(6, 2600.0, 5200.0, 0.10, 6, 0.0), (3, 1500.0, 2400.0, 0.26, 4, 0.0), (2, 430.0, 520.0, 0.42, 3, 0.1), (2, 3000.0, 4200.0, 0.045, 14, 0.2)],
                "dawn_open" => &[(7, 3000.0, 5600.0, 0.055, 18, 0.0), (3, 2200.0, 3400.0, 0.12, 5, 0.1)],
                "dawn_marsh" => &[(3, 2400.0, 4200.0, 0.09, 7, 0.1), (2, 1900.0, 2700.0, 0.32, 3, 0.0), (3, 900.0, 1400.0, 0.14, 5, 0.9), (2, 600.0, 760.0, 0.5, 2, 0.4)],
                "dawn_jungle" => &[(4, 1300.0, 2600.0, 0.22, 4, 0.0), (4, 2800.0, 5600.0, 0.06, 12, 0.2), (2, 700.0, 1100.0, 0.34, 5, 0.6), (2, 380.0, 520.0, 0.3, 7, 0.3)],
                _ => &[(3, 1800.0, 3200.0, 0.16, 4, 0.1), (2, 2600.0, 4000.0, 0.08, 6, 0.5), (2, 560.0, 700.0, 0.36, 3, 0.1)],
            };
            for (n, lo, hi, quick, notes, edge) in sort {
                for _ in 0..*n {
                    let f = v(*lo, *hi);
                    let tune: Vec<(f32, f32)> = (0..*notes).map(|_| (f * v(0.78, 1.26), v(0.86, 1.2))).collect();
                    let (far, rest) = (v(0.06, 0.5) * if f < 900.0 { 1.2 } else { 1.0 }, v(1.1, 3.4));
                    let mut x = v(0.0, 2.6);
                    while x < 12.4 {
                        for (i, (p, bend)) in tune.iter().enumerate() {
                            a.slide(x + i as f32 * quick * 1.15, quick * 1.05, *p, p * bend, *edge, quick * 0.2, far * v(0.7, 1.0));
                        }
                        x += *notes as f32 * quick * 1.15 + rest * v(0.7, 1.4);
                    }
                }
            }
            a.room(1.0, 0.8);
        }
    }
    let peak = match name {
        "frogs" => 0.42,
        "cicadas" => 0.20,
        "dread" => 0.5,
        _ => 0.34,
    };
    Some(a.looped(1.0).done(peak))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_animal_has_a_voice_of_its_own() {
        use crate::life::beast::KINDS;
        let mut n = 0;
        let mut all: Vec<&str> = KINDS.iter().filter(|q| !q.machine).map(|q| q.call).collect();
        let quiet = KINDS.iter().filter(|q| !q.machine && q.call.is_empty()).map(|q| q.name).collect::<Vec<_>>();
        assert!(quiet.len() < 6, "these say nothing: {quiet:?}");
        all.sort_unstable();
        all.dedup();
        for c in all.iter().filter(|c| !c.is_empty()).chain(DAWNS) {
            let far = carry(c).unwrap_or_else(|| panic!("nobody knows how far {c} carries"));
            assert!(far > 20.0);
            for take in 0..3 {
                // (two of them are older than this page)
                assert!(voice(c, take).is_some() || matches!(*c, "bird" | "crow"), "nobody has made {c}");
                let s = crate::sound::make(c, take);
                let rms = (s.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
                assert!(rms > 60.0, "{c} is silent: {rms}");
                assert!(s.len() as f32 / RATE < 14.0, "{c} goes on for ever");
                assert!(DAWNS.contains(c) || s[s.len() - 1].abs() < 2500, "{c} is cut off");
            }
            n += 1;
        }
        // whatever `air` in the bridge sets down over the hill has to carry from there
        for c in ["rumble", "howl", "owl", "crow", "gull"] {
            assert!(carry(c).is_some_and(|f| f > 160.0), "{c} would not be heard");
        }
        eprintln!("{n} voices");
    }
}
