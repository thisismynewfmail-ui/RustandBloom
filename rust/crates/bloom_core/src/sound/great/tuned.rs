//! What the band does not play, and what has to go with it all the same.
//!
//! Whatever is struck in the hall rings as high as it was cast: a hook, a bell, a plate on another plate. While the band plays it is brought into the chord that stands just then
//! ([`rings`], [`into`]), by a semitone at the most, so that nobody hears that anything has been done to it; but whatever happens there happens in the piece.
//!
//! And whatever has been made out of somebody has their eight notes ([`super::tunes::eight`]): a freewheel ticks them, a handle hums them, a box plays them ([`carried`]). The last of
//! them is left out until it has been fetched.

use super::choir;
use super::hands::{self, Hand, Play};
use super::strands::{Strand, RATE};
use super::tunes::{self, Chord};
use super::DO;

/// So many values are looked at.
const MANY: usize = 8192;

/// How high something rings that has been struck, in turns a second: the strongest thing in it that is still there after the blow. Nothing, if it only knocks, or if it has no height of its own.
pub fn rings(wave: &[i16], rate: f32) -> Option<f32> {
    let top = (0..wave.len()).max_by_key(|i| wave[*i].unsigned_abs())?;
    let from = top + (0.03 * rate) as usize;
    let n = MANY.min(wave.len().saturating_sub(from));
    if (n as f32) < 0.09 * rate { return None; }
    let (mut re, mut im) = (vec![0.0f32; MANY], vec![0.0f32; MANY]);
    for (i, x) in re.iter_mut().take(n).enumerate() { *x = wave[from + i] as f32 / 32768.0 * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos()); }
    spread(&mut re, &mut im);
    let much = |k: usize| re[k] * re[k] + im[k] * im[k];
    let hz = |k: f32| k * rate / MANY as f32;
    let at = |hz: f32| (hz * MANY as f32 / rate) as usize;
    // (what lies very low is felt, and not heard as a note)
    let best = (at(70.0)..at(3200.0).min(MANY / 2 - 8)).max_by(|a, b| { let g = |k: usize| much(k) * (hz(k as f32) / 180.0).min(1.0); g(*a).total_cmp(&g(*b)) })?;
    let wide = 2 * MANY / n + 1;
    let all: f32 = (at(45.0)..MANY / 2).map(much).sum();
    let own: f32 = (best.saturating_sub(wide)..=best + wide).map(much).sum();
    if all < 1e-9 || own < 0.16 * all { return None; }
    // (between two of those places)
    let (a, b, c) = (much(best - 1).max(1e-20).ln(), much(best).max(1e-20).ln(), much(best + 1).max(1e-20).ln());
    let bent = a - 2.0 * b + c;
    Some(hz(best as f32 + if bent < -1e-6 { (0.5 * (a - c) / bent).clamp(-0.5, 0.5) } else { 0.0 }))
}
/// So much faster or slower it has to be played to be in the chord: the nearest note of it, if that is not farther off than a semitone; or else its ninth or its sixth; or else as it is.
pub fn into(hz: f32, chord: Chord, key: f32) -> f32 {
    if hz <= 0.0 { return 1.0; }
    let st = 12.0 * (hz / DO).log2() - key;
    let near = |x: f32| x + ((st - x) / 12.0).round() * 12.0;
    let to = [chord.near(st), near(chord.root as f32 + 2.0), near(chord.root as f32 + 9.0)].into_iter().find(|t| (t - st).abs() <= 1.0);
    to.map_or(1.0, |t| 2f32.powf((t - st) / 12.0))
}

/// How somebody's eight notes are heard out of what they have been made into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum As {
    /// one after the other and all of the same length, for something that turns: it goes round without a seam, and as long as one of them is missing it limps
    Ticks,
    /// as somebody hums them with their mouth shut
    Hums,
    /// a comb with pins; in the black house glass
    Box,
}
impl As {
    pub fn named(s: &str) -> Option<As> {
        Some(match s { "ticks" => As::Ticks, "hums" => As::Hums, "box" => As::Box, _ => return None })
    }
}
/// The eight notes of whoever has that seed; without the last of them, as long as nobody has fetched it (`whole`). `class`: what they were given to speak with (`Singer::class`).
pub fn carried(seed: u64, how: As, class: u8, black: bool, whole: bool) -> Vec<i16> {
    const TICK: f32 = 0.085;
    let v = tunes::eight(seed);
    let many = if whole { 8 } else { 7 };
    let beat = 0.9;
    let long = if how == As::Ticks { TICK * 8.0 } else { v[many - 1].0 * beat + 2.6 };
    let n = (long * RATE) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (i, (at, high)) in v.iter().take(many).enumerate() {
        let last = i + 1 == many;
        let (at, secs, up) = match how { As::Ticks => (i as f32 * TICK, 0.03, 36.0), As::Hums => (at * beat, if last { 1.6 } else { (v[i + 1].0 - at) * beat * 0.92 }, if class == 3 { -12.0 } else { 0.0 }), As::Box => (at * beat, 1.2, 36.0) };
        let hz = DO * 2f32.powf((*high as f32 + up) / 12.0);
        let q = Play { hz, to: hz, secs, loud: if last { 0.7 } else { 0.55 }, side: 0.0, how: if how == As::Hums { 0.0 } else { 0.4 }, seed: seed ^ (i as u64) << 7 };
        let mut s: Vec<Strand> = match how { As::Ticks => hands::strands(if black { Hand::Glass } else { Hand::Bone }, &q), As::Hums => choir::sung(&q, class as usize), As::Box => hands::strands(if black { Hand::Glass } else { Hand::Comb }, &q) };
        let w = (at * RATE) as usize;
        if how == As::Ticks {
            // (what is still there of it when the wheel has come round once is heard at its beginning)
            let (mut a, mut b) = (vec![0.0f32; 2 * n], vec![0.0f32; 2 * n]);
            s.retain_mut(|q| q.run(&mut a, &mut b));
            for (j, (x, y)) in a.iter().zip(&b).enumerate() { l[(w + j) % n] += x; r[(w + j) % n] += y; }
        } else { s.retain_mut(|q| q.run(&mut l[w..], &mut r[w..])); }
    }
    let end = if how == As::Ticks { 0 } else { (0.05 * RATE) as usize };
    let most = l.iter().zip(&r).map(|(a, b)| (a + b).abs()).fold(1e-6, f32::max);
    l.iter().zip(&r).enumerate().map(|(i, (a, b))| ((a + b) / most * 0.6 * if end > 0 { ((n - i) as f32 / end as f32).min(1.0) } else { 1.0 } * 32767.0) as i16).collect()
}

/// A stretch of a wave, taken apart into what it is made of (in place; as many values as a power of two).
fn spread(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut size = 2;
    while size <= n {
        let (s, c) = (-std::f32::consts::TAU / size as f32).sin_cos();
        for from in (0..n).step_by(size) {
            let (mut x, mut y) = (1.0f32, 0.0f32);
            for k in from..from + size / 2 {
                let q = k + size / 2;
                let (a, b) = (re[q] * x - im[q] * y, re[q] * y + im[q] * x);
                (re[q], im[q]) = (re[k] - a, im[k] - b);
                (re[k], im[k]) = (re[k] + a, im[k] + b);
                (x, y) = (x * c - y * s, x * s + y * c);
            }
        }
        size *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bell(hz: f32, falls: f32) -> Vec<i16> {
        (0..22050).map(|i| { let t = i as f32 / 22050.0; ((t * hz * std::f32::consts::TAU).sin() * (-t / falls).exp() * 16000.0 + ((i * 7919 % 211) as f32 - 105.0) * 40.0 * (-t / 0.01).exp()) as i16 }).collect()
    }
    /// What rings is heard as high as it is; what only knocks or hisses has no height.
    #[test]
    fn one_hears_how_high_something_rings() {
        for hz in [118.0f32, 296.0, 441.5, 1240.0, 2750.0] {
            let h = rings(&bell(hz, 0.4), 22050.0).expect("it rings");
            assert!((1200.0 * (h / hz).log2()).abs() < 8.0, "{hz} is heard as {h}");
        }
        assert_eq!(rings(&bell(400.0, 0.004), 22050.0), None);
        let mut r = crate::rng::Rng::new(3);
        let hiss: Vec<i16> = (0..20000).map(|_| r.range(-9000.0, 9000.0) as i16).collect();
        assert_eq!(rings(&hiss, 22050.0), None);
        assert_eq!(rings(&[], 22050.0), None);
    }
    /// It is brought into the chord, and never by more than a semitone.
    #[test]
    fn it_is_brought_into_the_chord() {
        let chord = tunes::chords(tunes::ground::HUM)[0].1;
        let mut stays = 0;
        for key in [0.0, -1.0] { for i in 0..240 {
            let hz = 100.0 * 2f32.powf(i as f32 / 40.0);
            let k = into(hz, chord, key);
            assert!((12.0 * k.log2()).abs() <= 1.001, "{hz}: {k}");
            if k == 1.0 { stays += 1; continue; }
            let st = 12.0 * (hz * k / DO).log2() - key;
            assert!((st - st.round()).abs() < 0.02, "{hz} comes to {st}");
        } }
        assert!(stays < 120, "{stays} of 480 are left as they are");
    }
    /// Everybody's notes can be heard out of anything, the last of them only when it has been fetched; and a wheel goes round without a seam.
    #[test]
    fn whatever_is_made_of_somebody_has_their_notes() {
        for seed in 0..6u64 { for how in [As::Ticks, As::Hums, As::Box] { for black in [false, true] {
            let (part, whole) = (carried(seed, how, (seed % 5) as u8, black, false), carried(seed, how, (seed % 5) as u8, black, true));
            assert!(part.iter().any(|x| x.unsigned_abs() > 12000) && whole.len() >= part.len());
            if how == As::Ticks {
                assert_eq!(part.len(), whole.len());
                let seam = (part[0] as i32 - part[part.len() - 1] as i32).abs();
                let most = part.windows(2).map(|w| (w[0] as i32 - w[1] as i32).abs()).max().unwrap_or(0);
                assert!(seam <= most, "{seam} at the seam, and {most} elsewhere");
            } else { assert!(part[part.len() - 1].abs() < 400); }
        } } }
    }
}
