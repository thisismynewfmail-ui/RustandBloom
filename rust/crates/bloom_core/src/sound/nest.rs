//! What one hears in a nest, and of those who live in it. Nothing in there has been struck out of metal: it is all throat, sinew, and something wet that closes; and under that a beat, which is somebody's.

use super::{Tape, RATE};
use std::f32::consts::TAU;

/// Those that go on until told to stop.
pub const ROUND: [&str; 8] = ["nest.hall", "nest.choir", "nest.stoke", "nest.rail", "nest.wheel", "nest.bellows", "nest.vat", "nest.craft"];

impl Tape {
    /// A throat: a buzz with two hollows in it that wander.
    #[allow(clippy::too_many_arguments)]
    fn throat(&mut self, at: f32, secs: f32, f0: f32, f1: f32, open: (f32, f32), wet: f32, gain: f32) {
        let (a, b) = self.span(at, secs);
        let (mut p, mut l1, mut b1, mut l2, mut b2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let wob = self.r.range(4.0, 7.5);
        for i in a..b {
            let t = (i - a) as f32 / (b - a).max(1) as f32;
            let s = (i - a) as f32 / RATE;
            let f = f0 * (f1 / f0).powf(t) * (1.0 + 0.02 * (s * wob * TAU).sin() + 0.03 * wet * (s * 23.0 * TAU).sin());
            p = (p + f / RATE).fract();
            let x = (1.0 - 2.0 * p) + wet * self.r.range(-0.7, 0.7);
            let h = [open.0 * (1.0 + 0.18 * (s * 0.9 * TAU).sin()), open.1 * (1.0 + 0.12 * (s * 1.3 * TAU + 1.0).sin())];
            let k1 = 2.0 * (std::f32::consts::PI * h[0] / RATE).sin();
            let k2 = 2.0 * (std::f32::consts::PI * h[1] / RATE).sin();
            l1 += k1 * b1; b1 += k1 * (x - l1 - 0.16 * b1);
            l2 += k2 * b2; b2 += k2 * (x - l2 - 0.14 * b2);
            let e = (s / 0.08).min(1.0) * ((1.0 - t) / 0.2).min(1.0);
            self.s[i] += (b1 * 0.8 + b2 * 0.5) * e * gain * 0.4;
        }
    }
    /// Something wet that lets go: a handful of small mouths, one after another.
    fn smack(&mut self, at: f32, secs: f32, n: usize, gain: f32) {
        for i in 0..n {
            let x = at + secs * (i as f32 + self.r.f32()) / n as f32;
            let f = self.r.range(280.0, 1300.0);
            let (long, up, g) = (self.r.range(0.02, 0.06), self.r.range(1.4, 2.6), self.r.range(0.4, 1.0));
            self.slide(x, long, f, f * up, 0.15, 0.002, gain * g);
            self.hiss(x, 0.035, f * 2.0, f * 3.4, 0.5, 0.003, gain * 0.6);
        }
    }
}

pub fn make(name: &str, seed: u64) -> Option<Vec<i16>> {
    let t = |s: f32| Tape::new(s, seed);
    Some(match name {
        // ---- the house has noticed somebody: a breath in, and then all of it at once
        "hive" => { let mut a = t(3.4); a.hiss(0.0, 0.8, 200.0, 900.0, 0.4, 0.7, 0.5); for (i, f) in [58.0f32, 61.5, 87.0, 116.5, 123.0].into_iter().enumerate() { a.throat(0.62 + 0.05 * i as f32, 2.2, f, f * 0.86, (420.0 + 90.0 * i as f32, 1150.0), 0.35, 0.8); } a.slide(0.7, 1.8, 48.0, 34.0, 0.3, 0.05, 0.9); a.room(1.0, 0.9); a.done(0.95) }
        // ---- what they came in goes by; and the light it lets down
        "craft" => { let mut a = t(3.0); for (f, g) in [(41.0f32, 1.0f32), (54.5, 0.7), (82.0, 0.5), (123.5, 0.25)] { let (i0, i1) = a.span(0.0, 3.0); let p = a.r.f32(); for i in i0..i1 { let s = i as f32 / RATE; let e = (s / 1.0).min(1.0) * ((3.0 - s) / 1.4).clamp(0.0, 1.0); a.s[i] += (((s * f + p) * TAU).sin() + 0.4 * ((s * f * 2.003 + p) * TAU).sin()) * g * e * (0.65 + 0.35 * (s * 5.5 * TAU).sin()); } } a.hiss(0.0, 2.8, 160.0, 240.0, 0.6, 1.0, 0.5); a.done(0.75) }
        "beam" => { let mut a = t(4.2); for (i, f) in [392.0f32, 415.3, 587.3, 622.3, 1174.7].into_iter().enumerate() { a.slide(0.1 * i as f32, 3.4, f, f * 1.5, 0.06, 0.6, 0.34); } for i in 0..26 { let x = 0.3 + i as f32 * 0.12; let f = a.r.range(1800.0, 5200.0); a.ring(x, f, 0.05, 0.10); } a.slide(0.0, 3.0, 62.0, 98.0, 0.25, 0.4, 0.6); a.room(1.0, 0.7); a.done(0.7) }
        // ---- a face comes off
        "unmask" => { let mut a = t(1.9); a.hiss(0.0, 0.55, 700.0, 3600.0, 0.35, 0.10, 0.9); a.smack(0.05, 0.6, 14, 0.7); a.throat(0.55, 1.1, 92.0, 54.0, (560.0, 1700.0), 0.7, 1.0); a.done(0.85) }
        // ---- something warm goes round a neck
        "snare" => { let mut a = t(0.7); a.hiss(0.0, 0.12, 900.0, 3200.0, 0.5, 0.05, 0.9); a.smack(0.10, 0.18, 6, 0.9); for i in 0..4 { a.slide(0.20 + 0.05 * i as f32, 0.05, 260.0 + 60.0 * i as f32, 190.0, 0.6, 0.004, 0.35); } a.done(0.6) }
        // ---- one of them says something to itself; a leaf that knows one opens; a catch of bone
        "nest.click" => { let mut a = t(0.5); let n = 3 + (a.r.f32() * 5.0) as usize; let mut x = 0.0; for _ in 0..n { let f = a.r.range(700.0, 2400.0); a.ring(x, f, 0.006, 0.8); a.ring(x, f * 0.31, 0.012, 0.5); x += a.r.range(0.03, 0.09); } a.done(0.4) }
        "nest.leaf" => { let mut a = t(1.3); a.smack(0.0, 0.5, 9, 0.7); a.throat(0.1, 0.9, 130.0, 96.0, (480.0, 1300.0), 0.5, 0.5); a.slide(0.0, 0.7, 70.0, 118.0, 0.5, 0.1, 0.4); a.done(0.6) }
        "nest.catch" => { let mut a = t(0.35); a.ring(0.0, 420.0, 0.02, 0.8); a.ring(0.012, 1150.0, 0.012, 0.7); a.ring(0.10, 300.0, 0.03, 0.9); a.hiss(0.0, 0.03, 2400.0, 900.0, 0.7, 0.001, 0.6); a.done(0.6) }
        "nest.stops" => { let mut a = t(2.6); a.throat(0.0, 2.2, 88.0, 31.0, (380.0, 980.0), 0.4, 0.9); a.slide(0.0, 2.0, 96.0, 26.0, 0.6, 0.02, 0.7); a.smack(1.2, 0.9, 6, 0.4); a.done(0.8) }
        "nest.goes" => { let mut a = t(1.8); a.slide(0.0, 1.5, 30.0, 92.0, 0.6, 0.2, 0.7); a.throat(0.2, 1.4, 44.0, 90.0, (360.0, 1040.0), 0.35, 0.7); a.done(0.7) }
        "nest.lode" => { let mut a = t(0.6); let f = a.r.range(1900.0, 2700.0); a.ring(0.0, f, 0.09, 0.8); a.ring(0.0, f * 1.51, 0.06, 0.4); a.ring(0.13, f * 0.98, 0.05, 0.4); a.done(0.4) }
        // ---- and those that go on
        "nest.hall" => {
            // (the great room breathes, slowly, and there is always something in it that nearly has a voice)
            let mut a = t(14.0);
            for (f, g) in [(36.7f32, 0.9f32), (55.0, 0.55), (58.3, 0.35)] { let (i0, i1) = a.span(0.0, 14.0); let p = a.r.f32(); for i in i0..i1 { let s = i as f32 / RATE; a.s[i] += ((s * f + p) * TAU).sin() * g * (0.55 + 0.45 * (s / 6.0 * TAU).sin()); } }
            for k in 0..2 { let x = k as f32 * 6.0; a.hiss(x, 3.6, 180.0, 620.0, 0.5, 2.0, 0.7); a.hiss(x + 3.0, 3.0, 520.0, 150.0, 0.5, 0.8, 0.6); }
            for x in [1.7f32, 5.9, 9.3] { a.throat(x, 2.2, 73.0, 66.0, (300.0, 760.0), 0.2, 0.22); }
            a.room(1.0, 0.8);
            a.looped(2.0).done(0.42)
        }
        "nest.choir" => {
            // (thirteen women who count, each of them somewhere else in it)
            let mut a = t(12.0);
            for k in 0..13 { let f = [196.0f32, 220.0, 233.1, 293.7, 174.6][k % 5]; let mut x = a.r.range(0.0, 0.6); while x < 11.0 { let l = a.r.range(0.14, 0.30); let h = [(620.0, 1200.0), (400.0, 2100.0), (300.0, 2500.0), (480.0, 950.0)][(a.r.f32() * 4.0) as usize % 4]; let (g, off) = (a.r.range(0.12, 0.30), a.r.range(0.98, 1.02)); a.throat(x, l, f * off, f * 0.97, h, 0.10, g); x += l + a.r.range(0.05, 0.22); } }
            a.room(1.0, 1.0);
            a.looped(1.0).done(0.40)
        }
        "nest.stoke" => { let mut a = t(9.0); for i in 0..6 { a.hiss(i as f32 * 1.5, 2.6, 130.0, 260.0, 0.6, 1.0, 0.9); } for i in 0..22 { let x = a.r.range(0.0, 8.0); a.smack(x, 0.08, 1, 0.22 + 0.01 * i as f32); } a.slide(0.0, 8.8, 44.0, 43.0, 0.3, 0.4, 0.5); a.looped(1.0).done(0.5) }
        "nest.rail" => { let mut a = t(6.2); for i in 0..10 { let x = i as f32 * 0.62 + 0.01 * (i % 3) as f32; a.ring(x, 340.0, 0.02, 0.6); a.ring(x + 0.03, 1240.0, 0.010, 0.35); a.slide(x + 0.08, 0.32, 118.0, 97.0, 0.7, 0.06, 0.20); } a.looped(0.0).done(0.35) }
        "nest.wheel" => { let mut a = t(5.2); for i in 0..2 { let x = i as f32 * 2.6; a.slide(x, 2.4, 172.0, 150.0, 0.8, 0.5, 0.20); a.hiss(x, 2.4, 900.0, 1500.0, 0.4, 0.8, 0.35); for j in 0..5 { a.ring(x + 0.5 * j as f32, 720.0, 0.008, 0.35); } } a.looped(0.0).done(0.3) }
        "nest.bellows" => { let mut a = t(6.8); for i in 0..2 { let x = i as f32 * 3.4; a.hiss(x, 1.6, 260.0, 1200.0, 0.45, 0.8, 0.9); a.hiss(x + 1.6, 1.7, 900.0, 210.0, 0.45, 0.2, 0.9); a.throat(x + 1.6, 1.0, 150.0, 120.0, (520.0, 1500.0), 0.6, 0.10); a.slide(x + 0.1, 1.4, 60.0, 84.0, 0.5, 0.4, 0.22); } a.looped(0.0).done(0.45) }
        "nest.vat" => { let mut a = t(7.0); let mut x = 0.0; while x < 6.6 { let (f, g) = (a.r.range(150.0, 420.0), a.r.range(0.2, 0.7)); a.slide(x, 0.08, f, f * 2.4, 0.0, 0.01, g); x += a.r.range(0.06, 0.34); } a.hiss(0.0, 6.8, 240.0, 250.0, 0.4, 1.0, 0.3); a.looped(0.4).done(0.3) }
        "nest.craft" => {
            let mut a = t(8.0);
            for (f, g) in [(41.0f32, 1.0f32), (54.5, 0.7), (82.0, 0.5), (123.5, 0.30), (247.0, 0.08)] { let (i0, i1) = a.span(0.0, 8.0); let p = a.r.f32(); for i in i0..i1 { let s = i as f32 / RATE; a.s[i] += (((s * f + p) * TAU).sin() + 0.4 * ((s * f * 2.003 + p) * TAU).sin()) * g * (0.62 + 0.38 * (s * 5.5 * TAU).sin()); } }
            for i in 0..4 { a.hiss(i as f32 * 1.9, 2.4, 160.0, 240.0, 0.6, 1.0, 0.35); }
            a.looped(1.0).done(0.7)
        }
        _ => return None,
    })
}
