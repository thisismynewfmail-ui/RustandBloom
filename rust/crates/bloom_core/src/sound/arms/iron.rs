//! What one hears of somebody who was put together, when it is them: what they are cased in when it is struck, what comes undone
//! behind it, and what is left of the voice.
//!
//! | Name | What it is |
//! |---|---|
//! | `arm.iron.<stuff>.<z>` | something has been struck that is not flesh: `porcelain lacquer casting plate sheet`; `z` 0 it holds, 1 it gives |
//! | `arm.iron.skate` | an edge that has found nothing to go into |
//! | `arm.iron.limb` | a joint goes: the pin, then the cables one after another, then whatever was in them |
//! | `arm.iron.fall` | all of somebody comes down at once |
//! | `arm.iron.relay` | every relay there is, and nobody has asked them |
//! | `arm.iron.servo` | one joint goes somewhere by itself |
//! | `arm.iron.off`, `arm.iron.on` | the light goes out, and comes on again |
//! | `arm.iron.box` | a voice, trying |
//! | `arm.iron.lamp` | a lamp goes, in somebody's head |
//! | `arm.iron.drip` | a drop of something that is not water |
//! | `arm.on.seize` | (goes on until told to stop) every joint pulls both ways at once |
//! | `cry.iron.<class>.<what>` | by the number of the class (`droid::Class`): `shock burn hit cut cold last start` |
//!
//! There is a throat in these as well, for four of the five were given a voice that somebody would like to listen to. But it is a
//! box with a loudspeaker in it, and what goes wrong with it is what goes wrong with a box: it sticks, it is beaten against the
//! mains, it runs down.

use super::super::{Tape, RATE};
use super::{drone, hand, throat, Gasp, Mouth, AE, AH, BAR, EE, OO, PLANK, UH, WA};
use crate::rng::Rng;
use bloom_arms::Maker;
use std::f32::consts::TAU;

/// What they are cased in, in the order of `life::iron::Skin`.
pub const STUFF: [&str; 5] = ["porcelain", "lacquer", "casting", "plate", "sheet"];
/// What else there is.
pub const REST: [&str; 10] = ["skate", "limb", "fall", "relay", "servo", "off", "on", "box", "lamp", "drip"];
/// What each class cries out about.
pub const CRIES: [&str; 7] = ["shock", "burn", "hit", "cut", "cold", "last", "start"];

/// All of it, for whoever wants it ready before it is needed.
pub fn common() -> Vec<String> {
    let struck = STUFF.iter().flat_map(|s| [0, 1].map(|z| format!("arm.iron.{s}.{z}")));
    let cries = (0..5).flat_map(|c| CRIES.iter().map(move |w| format!("cry.iron.{c}.{w}")));
    struck.chain(REST.iter().map(|w| format!("arm.iron.{w}"))).chain(cries).collect()
}

/// The voice each class was given.
struct Voicebox {
    /// how high it speaks, how large the head is that it speaks in, and how far it can go beyond speaking
    high: f32,
    size: f32,
    raw: f32,
    /// how far up and down it goes when it cries out: 1 as far as anybody
    span: f32,
    /// each value of it is held for so many samples, and there are only so many of them
    hold: usize,
    steps: f32,
    /// what it is beaten against, how high, how much
    beat: (f32, f32),
    /// what the loudspeaker lets through
    band: (f32, f32),
    top: f32,
}
const BOX: [Voicebox; 5] = [
    // it was made to be understood across a counter, and not to be liked
    Voicebox { high: 0.62, size: 0.96, raw: 0.0, span: 0.35, hold: 4, steps: 24.0, beat: (50.0, 0.45), band: (330.0, 3300.0), top: 0.74 },
    // a great deal of money has gone into this one, and one hears it until one does not
    Voicebox { high: 1.04, size: 1.08, raw: 0.65, span: 0.95, hold: 1, steps: 900.0, beat: (31.0, 0.14), band: (150.0, 7600.0), top: 0.80 },
    // half of it is a musical box
    Voicebox { high: 1.24, size: 1.12, raw: 0.42, span: 1.05, hold: 2, steps: 200.0, beat: (67.0, 0.20), band: (240.0, 6400.0), top: 0.80 },
    // there is a good deal of room in there
    Voicebox { high: 0.30, size: 0.66, raw: 0.22, span: 0.22, hold: 2, steps: 60.0, beat: (24.0, 0.30), band: (38.0, 2100.0), top: 0.84 },
    // whatever was in the drawer: a good deal of it is whistle
    Voicebox { high: 0.86, size: 0.84, raw: 0.0, span: 0.60, hold: 6, steps: 14.0, beat: (83.0, 0.35), band: (480.0, 2500.0), top: 0.70 },
];

impl Tape {
    /// It sticks: the `long` seconds from `at` on come `n` times over, each of them `up` times as high as the one before.
    fn stick(&mut self, at: f32, long: f32, n: usize, up: f32) {
        let (a, b) = self.span(at, long);
        if b < a + 96 {
            return;
        }
        let g = self.s[a..b].to_vec();
        let last = g.len() - 1;
        let mut v = Vec::with_capacity(g.len() * n);
        for i in 0..n {
            let k = up.powi(i as i32);
            let m = (g.len() as f32 / k) as usize;
            for j in 0..m {
                let (p, f) = ((j as f32 * k) as usize, (j as f32 * k).fract());
                let e = (j.min(m - 1 - j) as f32 / 40.0).min(1.0);
                v.push((g[p.min(last)] * (1.0 - f) + g[(p + 1).min(last)] * f) * e);
            }
        }
        let after = self.s.split_off(b);
        self.s.truncate(a);
        self.s.extend(v);
        self.s.extend(after);
    }
    /// It runs down: from `at` on slower and slower for `secs` seconds, until it goes at `to` of its pace, and then not at all.
    fn runs_down(&mut self, at: f32, secs: f32, to: f32) {
        let (a, _) = self.span(at, 0.0);
        let v = self.s.split_off(a);
        if v.len() < 2 {
            return;
        }
        let n = (secs * RATE) as usize;
        let (mut x, mut pace, k) = (0.0f32, 1.0f32, to.powf(1.0 / n as f32));
        for i in 0..n {
            let p = x as usize;
            let y = if p + 1 < v.len() { v[p] + (v[p + 1] - v[p]) * x.fract() } else { 0.0 };
            // (what is slower is fainter)
            self.s.push(y * pace.sqrt() * ((n - i) as f32 / 900.0).min(1.0));
            x += pace;
            pace *= k;
        }
    }
    /// Each value held for so many samples, and only so many of them to choose from.
    fn coarse(&mut self, hold: usize, steps: f32) {
        let m = self.s.iter().fold(1e-4f32, |m, v| m.max(v.abs()));
        let mut now = 0.0;
        for i in 0..self.s.len() {
            if i % hold.max(1) == 0 {
                now = (self.s[i] / m * steps).round() / steps * m;
            }
            self.s[i] = now;
        }
    }
    /// Beaten against a tone that has nothing to do with it.
    fn beaten(&mut self, hz: f32, k: f32) {
        for (i, v) in self.s.iter_mut().enumerate() {
            *v *= 1.0 - k + 1.5 * k * (i as f32 / RATE * hz * TAU).sin();
        }
    }
    /// A comb, and a pin: one note of what used to be a tune.
    fn plink(&mut self, at: f32, f: f32, gain: f32) {
        self.chime(at, f, 0.20, &[(1.0, 1.0, 0.8), (2.01, 0.45, 0.22), (5.43, 0.16, 0.16)], gain);
        self.tear(at, 5200.0, 3200.0, 0.8, 0.0002, 0.0016, gain * 0.7);
    }
}

/// What comes out of the grille when it is them.
fn cry(class: usize, what: &str, seed: u64) -> Option<Tape> {
    let mut g = Rng::new(seed ^ 0x1C7);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let b = BOX.get(class)?;
    let any: Mouth = [AE, UH, AH, EE][(seed >> 40) as usize % 4];
    let (slow, up) = (v(0.88, 1.14), v(0.94, 1.08));
    let t = |s: f32| Tape::new(s * slow + 0.04, seed);
    let say = |a: &mut Tape, raw: f32, g: &[Gasp]| throat(a, 0.0, b.high, b.size, (raw * b.raw).min(1.0), &g.iter().map(|g| Gasp(g.0 * slow, 1.0 + (g.1 * up - 1.0) * b.span, g.2, g.3 * 0.5, g.4)).collect::<Vec<_>>());
    // what is left of the tune, `n` notes of it from `at` on, so far apart to begin with and at last
    const TUNE: [f32; 8] = [0.0, 4.0, 7.0, 12.0, 11.0, 7.0, 9.0, 4.0];
    let note = |i: usize, off: f32| 1568.0 * 2f32.powf((TUNE[i % 8] + off) / 12.0);
    let mut a = match what {
        // it goes in, and nothing comes out but what was already on its way
        "shock" => {
            let mut a = t([1.10, 1.05, 1.25, 1.15, 1.0][class]);
            say(&mut a, 1.6, &[Gasp(0.0, 1.3, 0.0, 0.2, EE), Gasp(0.02, 1.9, 1.0, 0.1, if class == 1 { WA } else { any }), Gasp(0.22, 2.1, 1.0, 0.1, AE), Gasp(0.48, 1.8, 0.95, 0.1, EE), Gasp(0.72, 2.25, 1.0, 0.1, WA), Gasp(0.92, 1.4, 0.55, 0.2, UH), Gasp(1.12, 0.9, 0.0, 0.0, OO)]);
            match class {
                // three words, and the mains
                0 => {
                    a.stick(0.05, 0.13, 4, 1.0);
                    a.stick(0.80, 0.09, 4, 1.0);
                    a.chop(0.09, 1.7, v(18.0, 21.0), 0.80);
                    let long = a.s.len() as f32 / RATE - 0.08;
                    let m = a.s.iter().fold(0.1f32, |m, v| m.max(v.abs()));
                    a.hold(0.0, long, 100.0, 100.0, 1.0, 0.004, 0.06, (50.0, 0.004), 0.55 * m);
                }
                // through her teeth, and then not
                1 => { a.chop(0.13, 0.50, v(17.0, 20.0), 0.80); a.stick(0.58, v(0.070, 0.092), 7, 1.014); }
                // the same syllable, higher and higher; and what she used to hum to herself goes by at four times the pace
                2 => {
                    a.stick(0.04, v(0.046, 0.060), 12, 1.022);
                    a.chop(0.11, 1.26, v(16.0, 19.0), 0.88);
                    // (louder than she is: there is a comb in there with a pin for every tooth, and all of them go)
                    let mut q = 0.0;
                    for i in 0..19 { a.plink(q, note(i * 3, v(-0.4, 0.4)), 1.25); q += v(0.045, 0.080); }
                    let at = 1.42;
                    a.runs_down(at, 0.95, 0.24);
                }
                // it is displeased
                3 => { a.hold(0.0, 1.05, 49.0, 55.0, 0.75, 0.02, 0.35, (23.0, 0.035), 0.9); a.chime(0.0, 0.62, 0.7, hand(Some(Maker::Eisenbart)).ring, 0.5); a.chop(0.0, 1.0, 24.0, 0.5); }
                // everything that it can say, at once
                _ => {
                    a.stick(0.05, 0.066, 8, 1.0);
                    for i in 0..13 { a.chime(0.04 + i as f32 * v(0.060, 0.074), 1244.5, 0.05, BAR, 0.45); }
                }
            }
            a
        }
        // it goes up, and stays there; and behind it something has begun to boil
        "burn" => {
            let mut a = t(1.35);
            say(&mut a, 1.3, &[Gasp(0.0, 1.2, 0.0, 0.3, UH), Gasp(0.05, 1.7, 0.9, 0.1, AE), Gasp(0.25, 2.4, 1.0, 0.05, WA), Gasp(0.65, 2.3, 1.0, 0.1, WA), Gasp(0.95, 1.8, 0.7, 0.2, AH), Gasp(1.15, 1.3, 0.2, 0.2, UH), Gasp(1.32, 1.0, 0.0, 0.0, UH)]);
            a.chop(0.30 * slow, 0.8, v(9.0, 13.0), 0.45);
            let m = a.s.iter().fold(0.1f32, |m, v| m.max(v.abs()));
            a.hiss(0.15, 1.1, 3600.0, 6400.0, 0.5, 0.45, 0.45 * m);
            for _ in 0..7 { a.blob(v(0.2, 1.1), v(0.02, 0.05), v(380.0, 700.0), v(800.0, 1500.0), 0.12 * m); }
            if class == 2 {
                // (a comb goes flat when it is hot, tooth after tooth)
                let mut q = 0.03;
                for i in 0..12 { a.plink(q, note(i, -0.55 * i as f32), 1.5 * m.max(0.6)); q += v(0.075, 0.12); }
            }
            if class == 0 {
                // (there is a wire in there that goes to a bell, in case anybody should be near who has a bucket)
                for i in 0..6 { a.hold(0.02 + i as f32 * 0.22, 0.13, 415.3, 415.3, 0.95, 0.004, 0.012, (50.0, 0.01), 0.8 * m); }
            }
            if class != 1 { a.stick(0.62, 0.10, 3, 0.97); }
            a
        }
        // knocked out of it
        "hit" => {
            let mut a = t(0.42);
            say(&mut a, 0.9, &[Gasp(0.0, 1.5, 0.3, 0.3, any), Gasp(0.015, 1.7, 1.0, 0.1, any), Gasp(0.10, 1.25, 0.8, 0.1, UH), Gasp(0.22, 0.95, 0.35, 0.2, UH), Gasp(0.36, 0.8, 0.0, 0.0, OO)]);
            if v(0.0, 1.0) < 0.6 { a.stick(0.05, v(0.035, 0.06), 3, 1.0); }
            a
        }
        // something has been opened that was shut
        "cut" => {
            let mut a = t(0.85);
            say(&mut a, 1.2, &[Gasp(0.0, 1.4, 0.0, 0.5, EE), Gasp(0.06, 1.6, 0.3, 0.2, AE), Gasp(0.13, 2.1, 1.0, 0.1, WA), Gasp(0.34, 1.8, 0.85, 0.1, AH), Gasp(0.56, 1.3, 0.4, 0.2, UH), Gasp(0.80, 1.0, 0.0, 0.0, OO)]);
            a.stick(0.30, v(0.05, 0.08), 4, 0.985);
            a
        }
        // slower, and in pieces
        "cold" => {
            let mut a = t(0.95);
            say(&mut a, 0.6, &[Gasp(0.0, 1.4, 0.0, 0.3, UH), Gasp(0.05, 1.6, 0.6, 0.3, UH), Gasp(0.35, 1.35, 0.7, 0.2, OO), Gasp(0.65, 1.2, 0.5, 0.2, EE), Gasp(0.92, 1.0, 0.0, 0.0, EE)]);
            a.chop(0.04, 1.0, v(7.0, 9.5), 0.90);
            a.runs_down(0.30, 1.15, 0.45);
            let h = hand(None);
            for i in 0..8 { a.tick(0.12 + i as f32 * v(0.10, 0.16), &h, 0.7, v(0.08, 0.22)); }
            a
        }
        // and nobody is speaking any more; it is only the box
        "last" => {
            let mut a = t(1.55);
            say(&mut a, 0.5, &[Gasp(0.0, 1.2, 0.3, 0.2, UH), Gasp(0.04, 1.3, 0.8, 0.1, AH), Gasp(0.40, 1.1, 0.8, 0.1, UH), Gasp(0.90, 1.05, 0.7, 0.1, OO), Gasp(1.50, 1.0, 0.6, 0.1, OO)]);
            if class == 2 { let mut q = 0.05; for i in 0..9 { a.plink(q, note(i, 0.0), 0.65); q += 0.11 + 0.02 * i as f32; } }
            a.stick(0.34, 0.12, 2, 0.96);
            a.runs_down(0.30, 2.1, 0.12);
            a.tick((2.28f32).min(a.s.len() as f32 / RATE - 0.1), &hand(None), 0.9, 0.35);
            a
        }
        // that is all there is time for
        "start" => {
            let mut a = t(0.30);
            say(&mut a, 0.2, &[Gasp(0.0, 1.3, 0.1, 0.3, UH), Gasp(0.02, 1.6, 0.9, 0.1, AH), Gasp(0.10, 1.9, 0.8, 0.1, AH), Gasp(0.18, 1.6, 0.2, 0.2, UH), Gasp(0.28, 1.4, 0.0, 0.0, UH)]);
            if class == 2 { a.plink(0.03, note(3, 0.0), 0.5); }
            a
        }
        _ => return None,
    };
    if class == 4 {
        // it has a thing that goes when it backs out of a gateway, so that nobody is run over; and that goes now
        let m = a.s.iter().fold(0.1f32, |m, v| m.max(v.abs()));
        let (n, gap) = match what { "shock" => (9, 0.12), "burn" => (6, 0.21), "cut" => (4, 0.17), "last" => (4, 0.42), "cold" => (2, 0.45), _ => (1, 0.12) };
        for i in 0..n {
            let f = [740.0, 554.4][i % 2];
            a.hold(0.02 + i as f32 * gap, (gap * 0.72).min(0.16), f, f, 0.85, 0.003, 0.010, (0.0, 0.0), 1.1 * m);
        }
    }
    // (what the fine one's cost so much is that one does not hear any of this. With current in it one does)
    let plain = class == 1 && matches!(what, "shock" | "burn");
    a.beaten(b.beat.0, b.beat.1 * if plain { 4.0 } else if what == "shock" { 1.5 } else { 1.0 });
    a.coarse(if plain { 3 } else { b.hold }, if plain { 26.0 } else { b.steps });
    a.thin(b.band.0 * if plain { 1.9 } else { 1.0 });
    a.dull(b.band.1);
    a.edge(1900.0, if matches!(what, "shock" | "burn" | "cut") { 2.4 } else { 1.3 });
    if class == 3 {
        // (one feels it in the floor)
        a.thump(0.0, 74.0, 46.0, 0.08, 0.16, 0.7);
    }
    a.press(1.5);
    a.slaps(&[(0.018, 2200.0, 0.10), (0.043, 1500.0, 0.07)]);
    Some(a.out(0.06))
}

/// Make one of them by its whole name; nothing, if it is not one of these.
pub fn make(name: &str, seed: u64) -> Option<Vec<i16>> {
    let mut p = name.split('.').skip(2);
    let (what, z) = (p.next()?, p.next());
    if name.starts_with("cry.") {
        let class: usize = what.parse().ok()?;
        let top = BOX.get(class)?.top * match z? { "last" | "cold" => 0.75, "start" => 0.7, _ => 1.0 };
        return Some(cry(class, z?, seed)?.done(top));
    }
    let gives = z == Some("1");
    let mut g = Rng::new(seed ^ 0x17);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Tape::new(s, seed);
    Some(match (what, gives) {
        // ---- a cup, and it is still a cup
        ("porcelain", false) => {
            let mut a = t(0.55);
            let f = v(1180.0, 1430.0);
            a.tear(0.0, 7000.0, 3200.0, 0.9, 0.0002, 0.0026, 1.5);
            a.chime(0.0, f, 0.055, &[(1.0, 1.0, 0.8), (2.32, 0.7, 0.5), (3.94, 0.45, 0.35), (5.31, 0.3, 0.2)], 1.0);
            a.chime(0.0, f * 0.30, 0.028, PLANK, 0.55);
            a.thump(0.0, 250.0, 105.0, 0.008, 0.015, 0.7);
            // (and one hears that it has gone a little way in)
            for _ in 0..4 { a.chime(v(0.006, 0.08), v(3600.0, 7400.0), 0.006, BAR, v(0.10, 0.32)); }
            a.press(1.6);
            a.out(0.06).done(0.66)
        }
        // and now it is not
        ("porcelain", true) => {
            let mut a = t(1.45);
            a.clap(0.0, 0.0002, 1.3);
            a.tear(0.0, 7600.0, 2800.0, 1.0, 0.0002, 0.0095, 2.4);
            a.chime(0.0, v(880.0, 1120.0), 0.050, &[(1.0, 1.0, 0.8), (1.71, 0.8, 0.6), (2.88, 0.6, 0.5), (4.31, 0.4, 0.4)], 0.9);
            a.chime(0.0, v(195.0, 230.0), 0.045, PLANK, 0.9);
            a.thump(0.0, 215.0, 66.0, 0.012, 0.032, 1.1);
            let mut q = 0.004;
            for i in 0..11 { a.chime(q, v(2300.0, 6900.0), v(0.004, 0.022), BAR, v(0.25, 0.70) * (1.0 - i as f32 * 0.07)); q += v(0.003, 0.013); }
            // it goes on coming down for some time
            a.patter(0.035, 1.10, 38, 1600.0, 7600.0, 0.024, 0.60);
            a.press(2.0);
            a.out(0.12).done(0.88)
        }
        // ---- twenty coats, over something hollow
        ("lacquer", false) => {
            let mut a = t(0.42);
            a.tear(0.0, 4300.0, 1700.0, 0.9, 0.0002, 0.0046, 1.6);
            a.chime(0.0, v(350.0, 440.0), 0.030, PLANK, 1.2);
            a.chime(0.0, v(1420.0, 1720.0), 0.011, BAR, 0.36);
            a.thump(0.0, 205.0, 88.0, 0.010, 0.021, 0.9);
            a.press(1.7);
            a.out(0.05).done(0.68)
        }
        ("lacquer", true) => {
            let mut a = t(0.95);
            a.clap(0.0, 0.00022, 1.0);
            a.tear(0.0, 5200.0, 1500.0, 1.0, 0.0002, 0.012, 2.1);
            a.chime(0.0, v(285.0, 350.0), 0.036, PLANK, 1.2);
            a.thump(0.0, 190.0, 62.0, 0.012, 0.034, 1.0);
            // it splits along the seam, and lets go of what was stuck to it
            let mut q = 0.006;
            for i in 0..12 { a.chime(q, v(700.0, 1900.0) * (1.0 + 0.05 * i as f32), 0.0045, PLANK, v(0.4, 1.0) * (1.0 - 0.05 * i as f32)); q += v(0.003, 0.011); }
            a.patter(0.05, 0.62, 13, 1500.0, 4600.0, 0.006, 0.36);
            a.press(1.9);
            a.out(0.08).done(0.84)
        }
        // ---- poured, by the thousand
        ("casting", false) => {
            let mut a = t(0.38);
            a.tear(0.0, 2700.0, 950.0, 0.8, 0.0003, 0.0070, 1.7);
            a.chime(0.0, v(240.0, 300.0), 0.022, PLANK, 1.2);
            a.chime(0.0, v(800.0, 980.0), 0.011, BAR, 0.42);
            a.thump(0.0, 185.0, 78.0, 0.010, 0.025, 1.1);
            a.press(1.7);
            a.out(0.05).done(0.68)
        }
        ("casting", true) => {
            let mut a = t(1.05);
            a.tear(0.0, 3900.0, 1000.0, 0.9, 0.0002, 0.013, 2.3);
            a.chime(0.0, v(205.0, 250.0), 0.034, PLANK, 1.2);
            a.thump(0.0, 180.0, 56.0, 0.014, 0.038, 1.2);
            // something in there has come off, and looks for the way down
            let (mut q, mut gap, mut w) = (v(0.05, 0.09), v(0.09, 0.14), 0.8);
            for _ in 0..7 { a.chime(q, v(1150.0, 1750.0), 0.020, BAR, w); a.tear(q, 2400.0, 1100.0, 0.7, 0.0003, 0.004, w); q += gap; gap *= 0.82; w *= 0.80; }
            a.press(1.8);
            a.out(0.08).done(0.82)
        }
        // ---- a door of that thickness
        ("plate", false) => {
            let mut a = t(0.9);
            let h = hand(Some(Maker::Eisenbart));
            a.tear(0.0, 5200.0, 2100.0, 1.0, 0.0002, 0.0036, 1.5);
            a.chime(0.0, v(0.92, 1.06), 1.0, h.ring, 0.95);
            a.chime(0.0, v(1500.0, 1800.0), 0.05, BAR, 0.22);
            a.thump(0.0, 170.0, 74.0, 0.010, 0.030, 0.9);
            a.press(1.7);
            a.out(0.10).done(0.74)
        }
        ("plate", true) => {
            let mut a = t(1.25);
            let h = hand(Some(Maker::Eisenbart));
            a.clap(0.0, 0.0004, 0.9);
            a.tear(0.0, 4200.0, 1100.0, 1.0, 0.0002, 0.0085, 2.0);
            a.chime(0.0, v(0.62, 0.72), 1.5, h.ring, 1.2);
            a.thump(0.0, 132.0, 41.0, 0.018, 0.070, 1.5);
            // (what has been bent sings a little flat)
            a.hold(0.02, 0.55, 262.0, 241.0, 0.35, 0.03, 0.45, (17.0, 0.02), 0.20);
            a.rub(0.03, 0.12, 900.0, 1900.0, &h, 0.45);
            a.press(2.0);
            a.out(0.12).done(0.88)
        }
        // ---- a tin with something in it
        ("sheet", false) => {
            let mut a = t(0.65);
            let k = v(0.92, 1.10);
            a.tear(0.0, 5600.0, 2200.0, 0.9, 0.0002, 0.0045, 1.5);
            a.chime(0.0, 540.0 * k, 0.060, &[(1.0, 1.0, 0.8), (1.59, 0.9, 0.6), (2.14, 0.8, 0.6), (2.65, 0.6, 0.45), (3.50, 0.5, 0.35)], 0.95);
            a.hold(0.0, 0.16, 173.0 * k, 166.0 * k, 0.9, 0.001, 0.14, (29.0, 0.03), 0.26);
            a.thump(0.0, 190.0, 92.0, 0.010, 0.018, 0.6);
            a.press(1.6);
            a.out(0.06).done(0.70)
        }
        ("sheet", true) => {
            let mut a = t(1.10);
            let k = v(0.88, 1.04);
            a.tear(0.0, 4600.0, 1300.0, 1.0, 0.0002, 0.010, 2.0);
            a.chime(0.0, 392.0 * k, 0.11, &[(1.0, 1.0, 0.9), (1.47, 0.9, 0.7), (2.09, 0.8, 0.6), (2.56, 0.6, 0.45), (3.39, 0.5, 0.4)], 1.1);
            a.thump(0.0, 160.0, 58.0, 0.014, 0.036, 1.1);
            // it gives, and gives back, and whatever was screwed to it is not any more
            a.hold(0.012, 0.30, 118.0 * k, 91.0 * k, 0.9, 0.004, 0.25, (21.0, 0.05), 0.42);
            a.patter(0.05, 0.75, 16, 1100.0, 4200.0, 0.016, 0.42);
            a.press(1.8);
            a.out(0.10).done(0.84)
        }
        // along it, and off it
        ("skate", _) => {
            let mut a = t(0.62);
            let h = hand(Some(Maker::Shirakawa));
            a.tear(0.0, 7400.0, 3800.0, 1.0, 0.0002, 0.0040, 1.8);
            a.rub(0.0, 0.17, 2600.0, 5200.0, &h, 1.3);
            for (f, w) in [(2310.0, 0.30), (3490.0, 0.24), (5120.0, 0.16)] { a.hold(0.0, 0.34, f * v(0.98, 1.02), f * 1.05, 0.1, 0.03, 0.26, (61.0, 0.012), w); }
            a.chime(0.0, v(0.9, 1.05), 0.8, hand(Some(Maker::Eisenbart)).ring, 0.5);
            a.sparks(0.004, 0.14, 210.0, 60.0, 0.35, |k| 1.0 - k);
            a.press(1.8);
            a.out(0.08).done(0.74)
        }
        // ---- the pin, and then everything that went through it
        ("limb", _) => {
            let mut a = t(1.45);
            let h = hand(Some(Maker::Eisenbart));
            a.clap(0.0, 0.0006, 1.2);
            a.clunk(0.0, &h, 1.2, 1.5);
            a.tear(0.0, 3200.0, 700.0, 0.9, 0.0003, 0.026, 2.2);
            a.thump(0.0, 160.0, 48.0, 0.016, 0.050, 1.4);
            for (i, f) in [168.0, 131.0, 233.0, 104.0].into_iter().enumerate() {
                let q = 0.018 + i as f32 * v(0.018, 0.036);
                a.pluck(q, f * v(0.95, 1.05), 0.22, 0.85, 1.1);
                a.snap(q, 1.6);
            }
            a.spring(0.05, 640.0, 0.9);
            a.sparks(0.05, 0.75, 170.0, 14.0, 1.2, |k| (1.0 - k).powf(1.3));
            // there was pressure on that
            a.tear(0.07, 5200.0, 2100.0, 0.8, 0.03, 0.17, 0.9);
            a.patter(0.10, 0.95, 14, 900.0, 3900.0, 0.016, 0.42);
            a.press(2.3);
            a.out(0.12).done(0.92)
        }
        // nobody puts out a hand
        ("fall", _) => {
            let mut a = t(1.15);
            let h = hand(None);
            let mut q = 0.0;
            for (gap, w) in [(v(0.05, 0.08), 1.3), (v(0.04, 0.07), 1.0), (v(0.06, 0.10), 0.8), (v(0.05, 0.08), 0.6), (0.06, 0.4)] {
                a.chime(q, v(190.0, 330.0), 0.026, PLANK, w);
                a.tear(q, 1900.0, 620.0, 0.8, 0.0004, 0.012, w * 1.3);
                a.clunk(q + 0.004, &h, v(1.1, 1.6), w * 0.6);
                q += gap;
            }
            a.thump(0.0, 128.0, 42.0, 0.018, 0.060, 1.7);
            a.patter(0.05, 0.70, 12, 900.0, 3000.0, 0.012, 0.34);
            a.press(2.0);
            a.out(0.10).done(0.86)
        }
        // ---- in there
        ("relay", _) => {
            let mut a = t(0.72);
            let h = hand(None);
            let mut q = 0.0;
            while q < 0.52 {
                a.tick(q, &h, v(0.55, 0.95), v(0.35, 1.0));
                q += if v(0.0, 1.0) < 0.2 { v(0.04, 0.10) } else { v(0.007, 0.026) };
            }
            a.press(2.0);
            a.out(0.05).done(0.52)
        }
        ("servo", _) => {
            let mut a = t(0.62);
            let (lo, hi) = (v(480.0, 660.0), v(1180.0, 1620.0));
            let (up, rest) = (v(0.10, 0.20), v(0.14, 0.24));
            // up, held, and back again; and one hears every tooth of it
            a.hold(0.0, up, lo, hi, 0.45, 0.008, 0.02, (88.0, 0.02), 0.55);
            a.hold(up * 0.92, rest, hi, hi * 0.97, 0.45, 0.01, 0.02, (88.0, 0.02), 0.45);
            a.hold(up + rest * 0.90, 0.12, hi * 0.97, lo * 0.8, 0.45, 0.01, 0.05, (88.0, 0.02), 0.5);
            let mut b = t(0.62);
            b.hiss(0.0, up + rest + 0.10, 2100.0, 3300.0, 0.4, 0.04, 0.5);
            b.chop(0.0, 0.6, 118.0, 0.7);
            a.lay(&b, 0.0, 0.5);
            a.tick(up + rest + 0.10, &hand(None), 0.9, 0.7);
            a.press(1.5);
            a.out(0.06).done(0.42)
        }
        ("off", _) => {
            let mut a = t(1.55);
            let h = hand(None);
            a.tick(0.0, &h, 0.9, 0.8);
            a.hold(0.004, 1.25, v(560.0, 660.0), 41.0, 0.42, 0.006, 0.45, (0.0, 0.0), 0.65);
            a.hold(0.004, 0.95, v(1130.0, 1300.0), 88.0, 0.25, 0.006, 0.5, (0.0, 0.0), 0.26);
            a.tear(0.0, 2300.0, 260.0, 0.6, 0.02, 0.22, 0.4);
            a.tick(1.28, &h, 1.3, 0.55);
            a.press(1.4);
            a.out(0.10).done(0.58)
        }
        ("on", _) => {
            let mut a = t(1.60);
            let h = hand(None);
            a.tick(0.0, &h, 1.1, 0.9);
            a.thump(0.0, 120.0, 50.0, 0.02, 0.05, 0.7);
            a.hold(0.01, 1.0, 62.0, v(560.0, 640.0), 0.42, 0.10, 0.30, (0.0, 0.0), 0.5);
            a.hold(0.05, 1.0, 128.0, 1210.0, 0.2, 0.20, 0.35, (0.0, 0.0), 0.18);
            for i in 0..5 { a.tick(0.22 + i as f32 * v(0.07, 0.12), &h, 0.7, v(0.2, 0.45)); }
            // and it says to itself that all is well
            a.hold(1.05, 0.12, 1318.0, 1318.0, 0.05, 0.004, 0.05, (0.0, 0.0), 0.34);
            a.hold(1.22, 0.20, 1760.0, 1760.0, 0.05, 0.004, 0.12, (0.0, 0.0), 0.34);
            a.press(1.4);
            a.out(0.10).done(0.54)
        }
        // whoever is in there has something to say
        ("box", _) => {
            let mut a = t(0.62);
            let m: [Mouth; 4] = [AE, OO, EE, AH];
            let (one, two) = (m[(seed >> 40) as usize % 4], m[((seed >> 40) as usize + 1) % 4]);
            throat(&mut a, 0.0, v(0.8, 1.2), 1.0, 0.35, &[Gasp(0.0, 1.0, 0.0, 0.1, one), Gasp(0.02, 1.15, 1.0, 0.05, one), Gasp(0.20, 1.05, 0.9, 0.05, two), Gasp(0.34, 1.3, 0.9, 0.05, one), Gasp(0.50, 0.9, 0.4, 0.1, two), Gasp(0.60, 0.7, 0.0, 0.0, two)]);
            a.stick(0.03, v(0.050, 0.095), 3 + (seed >> 40) as usize % 4, 1.0);
            a.beaten(v(44.0, 72.0), 0.6);
            a.coarse(3, 18.0);
            let n = a.s.len();
            // it is there, and not there
            let (mut left, mut open) = (0i32, true);
            for i in 0..n {
                if left <= 0 { open = v(0.0, 1.0) < 0.68; left = (v(0.012, 0.07) * RATE) as i32; }
                left -= 1;
                if !open { a.s[i] *= 0.04; }
            }
            a.snap(0.02, 0.6);
            a.thin(300.0);
            a.press(1.7);
            a.out(0.06).done(0.60)
        }
        ("lamp", _) => {
            let mut a = t(0.75);
            a.clap(0.0, 0.0007, 1.6);
            a.tear(0.0, 6800.0, 2600.0, 0.9, 0.0002, 0.009, 2.0);
            a.thump(0.0, 260.0, 96.0, 0.008, 0.016, 0.9);
            a.snap(0.001, 1.6);
            a.sparks(0.01, 0.28, 120.0, 22.0, 0.8, |k| 1.0 - k);
            a.patter(0.012, 0.52, 20, 3200.0, 8800.0, 0.018, 0.50);
            a.press(1.9);
            a.out(0.08).done(0.72)
        }
        ("drip", _) => {
            let mut a = t(0.26);
            let f = v(260.0, 420.0);
            a.blob(0.0, v(0.035, 0.06), f, f * 2.1, 0.9);
            a.tear(0.0, 1500.0, 700.0, 0.7, 0.0008, 0.008, 0.6);
            a.blob(0.05, 0.03, f * 1.6, f * 2.9, 0.25);
            a.out(0.04).done(0.34)
        }
        _ => return None,
    })
}

/// For as long as it has hold of them: the mains, every motor against its stop, and everything that can rattle.
pub(super) fn held(seed: u64) -> Vec<i16> {
    let mut g = Rng::new(seed ^ 0x5E12);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let mut a = Tape::new(3.6, seed);
    let mut q = 0.0;
    while q < 3.55 {
        a.chime(q, v(230.0, 420.0), 0.010, PLANK, v(0.35, 0.9));
        a.tear(q, 2600.0, 1200.0, 0.7, 0.0003, 0.004, v(0.3, 0.9));
        // (never quite in step: there are some sixty of them)
        q += v(0.026, 0.058);
    }
    for _ in 0..34 { a.snap(v(0.0, 3.5), v(0.2, 0.9)); }
    for i in 0..5 { let f = v(700.0, 1100.0); a.hold(i as f32 * 0.70, 0.60, f, f * v(1.1, 1.5), 0.45, 0.15, 0.2, (88.0, 0.02), 0.20); }
    a.tear(0.0, 1500.0, 1500.0, 0.5, 0.2, 60.0, 0.12);
    a.press(1.8);
    let mut a = a.looped(0.4);
    for (f, edge, w) in [(100.0, 0.95, 0.30), (200.0, 0.8, 0.14), (1180.0, 0.35, 0.085), (1187.0, 0.35, 0.075), (2361.0, 0.1, 0.030)] {
        drone(&mut a, f, edge, w, if f > 1000.0 { 5.0 } else { 0.0 });
    }
    a.done(0.62)
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::fit;
    use super::super::tests::shape;
    use super::*;
    use std::path::Path;

    /// All of it is there, is heard, ends, and is not pressed flat; and what is struck is heard at once.
    #[test]
    fn what_is_not_flesh_has_a_sound_of_its_own() {
        for n in common() {
            for take in [0, 2] {
                let v = fit(&n, take);
                let top = v.iter().map(|x| x.abs() as i32).max().unwrap_or(0);
                let flat = v.iter().filter(|x| x.abs() as i32 >= top - 40).count();
                assert!(top < 32000 && flat * 40 < v.len().max(16000), "{n} is flattened: {flat} at {top}");
                let secs = v.len() as f32 / RATE;
                assert!(secs < 3.2, "{n} takes {secs} seconds");
                if STUFF.iter().any(|s| n.contains(s)) || n.ends_with("limb") || n.ends_with("lamp") {
                    let hit = v.iter().position(|x| x.abs() as i32 * 2 > top).unwrap_or(v.len()) as f32 / RATE;
                    assert!(hit < 0.008, "{n} is late: {hit}");
                }
            }
        }
        assert!(super::super::make("cry.iron.5.shock", 0).is_none() && super::super::make("cry.iron.2.wolf", 0).is_none() && super::super::make("arm.iron.jelly.0", 0).is_none());
        fit("arm.on.seize", 0);
    }
    fn far(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>() / a.len() as f32
    }
    /// One can tell by ear which of the five that was; and none of them is anybody who was born.
    #[test]
    fn one_hears_which_of_them_it_was() {
        for what in ["shock", "burn", "last"] {
            let of = |c: usize| [0, 1].map(|t| shape(&super::super::make(&format!("cry.iron.{c}.{what}"), t).expect("made")));
            let v: Vec<[Vec<f32>; 2]> = (0..5).map(of).collect();
            for i in 0..5 {
                for j in i + 1..5 {
                    let (d, same) = (far(&v[i][0], &v[j][0]).min(far(&v[i][1], &v[j][1])), far(&v[i][0], &v[i][1]).max(far(&v[j][0], &v[j][1])));
                    assert!(d > same, "{what}: {i} and {j} are {d:.1} apart, and two of the same {same:.1}");
                }
                for z in 0..2 {
                    let h = shape(&super::super::make(&format!("cry.{what}.{z}"), 0).expect("made"));
                    let d = far(&v[i][0], &h).min(far(&v[i][1], &h));
                    assert!(d > 3.0, "{what}: {i} might be somebody who was born: {d:.1}");
                }
            }
        }
    }
    /// What gives is louder, and lasts longer, than what holds.
    #[test]
    fn it_is_heard_when_something_gives() {
        for s in STUFF {
            let [a, b] = [0, 1].map(|z| (0..3).map(|t| super::super::make(&format!("arm.iron.{s}.{z}"), t).expect("made")).map(|v| v.iter().map(|x| (*x as f64 / 32768.0).powi(2)).sum::<f64>()).sum::<f64>());
            assert!(b > a * 1.5, "{s}: {a:.3} and {b:.3}");
        }
    }
    /// The script that plays them never asks for a human throat for somebody who has none, and knows the skins in the order of
    /// `life::iron::Skin`.
    #[test]
    fn the_script_knows_them_by_name() {
        let t = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../godot/scripts/arms_noise.gd")).expect("the script");
        let list = t.split("const SKINS := [").nth(1).and_then(|q| q.split(']').next()).expect("the skins");
        let theirs: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
        assert_eq!(theirs, STUFF);
        assert_eq!(theirs, crate::life::iron::Skin::ALL.map(|s| s.name()));
        assert!(t.contains("\"cry.iron.%d.%s\""), "nobody asks for what they cry out");
        for w in t.split("\"arm.iron.").skip(1).filter_map(|q| q.split('"').next()).filter(|w| !w.is_empty() && !w.contains('%')) {
            assert!(REST.contains(&w) || w.split_once('.').is_some_and(|(s, _)| STUFF.contains(&s)), "there is no arm.iron.{w}");
        }
    }
}
