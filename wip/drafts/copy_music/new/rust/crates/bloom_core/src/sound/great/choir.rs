//! Whoever hangs there and sings. There is no choir but them: when nobody hangs near, nobody sings, and the pipes have it to themselves.
//!
//! Each of them holds one note of the chord that stands just then, in the voice their class was given, about as high as they speak; when the chord changes they stay where they are if
//! that will do, and otherwise slide to the nearest note that will. They take breath when they have to, and not together. Whoever rides past nearest hums the tune that all of them know
//! (`HUNG`, `LAMP`), in the key that is just sounding. When something hurts somebody they stop, in the middle of it. And when it is over with one of them, the note they had is not
//! taken by anybody for eight bars.
//!
//! The four who are nearest are heard from where they are ([`super::Half::mouths`]); the others together, from all round.

use super::hands::Play;
use super::page::On;
use super::strands::*;
use super::tunes::{Chord, HUNG, LAMP, MAJOR, MINOR};
use super::{halls, Half, Mood, DO, HALF, MOUTHS};
use crate::rng::hash;

/// Somebody who hangs near, or rides past, and is awake.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Singer {
    pub id: u64,
    /// 0 basic, 1 fembot, 2 nandroid, 3 labour, 4 service: as the classes are numbered
    pub class: u8,
    /// how high they speak, against others of their class (1 as most of them)
    pub high: f32,
    /// metres
    pub far: f32,
    /// something is being done to them that hurts, 0 .. 1
    pub hurts: f32,
    /// they go past, in a frame or in a cup
    pub rides: bool,
}
/// No more than so many at once.
const MOST: usize = 8;
/// How the choir sings in a phrase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// nobody
    Still,
    /// each holds a note: so many of them (0 .. 1) of those who are there
    Holds(f32),
    /// all of them sing the verse, some an octave higher, some lower
    Verse,
}

/// What a class was given to speak with: how high (turns a second), how large the head is that it speaks in, what the loudspeaker lets through, and what its grille makes of it.
struct Box_ {
    hz: f32,
    size: f32,
    band: (f32, f32),
    grille: Option<Grille>,
}
const BOXES: [Box_; 5] = [
    Box_ { hz: 124.0, size: 0.96, band: (300.0, 3300.0), grille: Some(Grille { hold: 4, steps: 26.0, beat: (50.0, 0.32) }) },
    Box_ { hz: 208.0, size: 1.08, band: (140.0, 7600.0), grille: None },
    Box_ { hz: 248.0, size: 1.12, band: (230.0, 6400.0), grille: Some(Grille { hold: 2, steps: 160.0, beat: (67.0, 0.12) }) },
    Box_ { hz: 60.0, size: 0.66, band: (45.0, 2100.0), grille: Some(Grille { hold: 2, steps: 70.0, beat: (24.0, 0.20) }) },
    Box_ { hz: 172.0, size: 0.84, band: (460.0, 2500.0), grille: Some(Grille { hold: 6, steps: 15.0, beat: (83.0, 0.26) }) },
];
/// Where a mouth rings: shut, round, open.
const SHUT: [(f32, f32, f32); 4] = [(265.0, 0.40, 1.0), (1050.0, 0.22, 0.10), (2250.0, 0.20, 0.035), (3300.0, 0.2, 0.012)];
const ROUND: [(f32, f32, f32); 4] = [(390.0, 0.32, 1.0), (830.0, 0.22, 0.38), (2450.0, 0.16, 0.06), (3300.0, 0.16, 0.035)];
const OPEN: [(f32, f32, f32); 4] = [(740.0, 0.26, 1.0), (1180.0, 0.18, 0.62), (2650.0, 0.15, 0.20), (3500.0, 0.15, 0.12)];

/// A voice at that height: a wave with the mouth shut and one with it open.
fn waves(class: usize, hz: f32, wide: bool, seed: u64) -> (Wave, Wave) {
    let b = &BOXES[class.min(4)];
    let part = move |m: &'static [(f32, f32, f32); 4], fall: f32| move |k: usize, hz: f32| {
        let mouth: f32 = m.iter().map(|(f, w, g)| { let u = (hz / (f * b.size)).ln() / w; g * (-u * u).exp() }).sum::<f32>() + 0.015;
        // (what the loudspeaker lets through)
        let lo = (hz / b.band.0).powi(2);
        let hi = (hz / b.band.1).powi(4);
        mouth / (k as f32).powf(fall) * (lo / (1.0 + lo)).sqrt() / (1.0 + hi)
    };
    let even = |mut w: Wave| { let r = (w.iter().map(|x| x * x).sum::<f32>() / w.len() as f32).sqrt().max(1e-6); w.iter_mut().for_each(|x| *x *= 0.20 / r); w };
    (even(wave(hz, seed, false, part(&SHUT, 0.55))), even(wave(hz, seed, false, part(if wide { &OPEN } else { &ROUND }, 0.40))))
}
/// For whoever wants one note of a voice by itself.
pub fn sung(q: &Play, class: usize) -> Vec<Strand> {
    let (soft, hard) = waves(class, q.hz, q.how > 0.5, q.seed);
    let h = Held { soft, hard, hz: Line::of(&[(0.0, q.hz * 0.985), (0.09, q.hz)]), loud: Line::of(&[(0.0, 0.0), (0.12, q.loud * 0.8), (0.4, q.loud), (q.secs, q.loud * 0.9), (q.secs + 0.3, 0.0)]), open: Line::of(&[(0.0, 0.0), (0.3, q.how), (q.secs, q.how * 0.6)]), sway: (5.0, 16.0, 0.5), swell: (5.0, 0.06), loose: 9.0, grille: BOXES[class.min(4)].grille };
    vec![Strand::Tone(Box::new(Tone::new(h, &[(0.0, q.side, 1.0)], q.seed)))]
}

enum Act {
    To(f32, f32),
    Level(f32, f32),
    Fade(f32),
}
struct One {
    who: Singer,
    voice: Option<Strand>,
    /// what they hold, in semitones over `do` as it stands
    high: f32,
    /// until which half beat their breath lasts, or from which they will sing again
    until: u64,
    /// they have the tune, and from which half beat on
    tune: Option<u64>,
    /// they have been hurt, and have nothing to sing until then
    dumb: u64,
    mouth: Option<usize>,
    /// it is a while since anybody has spoken of them
    gone: bool,
}
pub struct Choir {
    seed: u64,
    all: Vec<One>,
    /// notes that nobody takes, and until when
    lost: Vec<(i32, u64)>,
}
impl Choir {
    pub fn new(seed: u64) -> Choir {
        Choir { seed, all: vec![], lost: vec![] }
    }
    pub fn sings(&self) -> bool {
        self.all.iter().any(|o| o.voice.is_some())
    }
    /// Who sings just now, how high, and whether it is the tune.
    pub fn who(&self) -> impl Iterator<Item = (u64, f32, bool)> + '_ {
        self.all.iter().filter(|o| o.voice.is_some()).map(|o| (o.who.id, o.high, o.tune.is_some()))
    }
    /// It is over with that one.
    pub fn loses(&mut self, who: u64, half: u64) {
        if let Some(o) = self.all.iter_mut().find(|o| o.who.id == who) {
            if o.voice.is_some() { self.lost.push(((o.high.round() as i32).rem_euclid(12), half + 32)); }
            o.who.hurts = 1.0;
        }
    }
    /// The half beat of that number.
    #[allow(clippy::too_many_arguments)]
    pub fn sings_on(&mut self, half: u64, long: usize, secs: f32, chord: Chord, key: f32, mood: &Mood, out: &mut Half) {
        self.lost.retain(|l| l.1 > half);
        // ---- who is there: whoever sings already keeps their place as long as they are not much farther off than somebody else
        let mut near: Vec<(f32, Singer)> = mood.hangs.iter().map(|s| (s.far * if self.all.iter().any(|o| o.who.id == s.id && o.voice.is_some()) { 0.7 } else { 1.0 }, *s)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
        near.truncate(MOST);
        for o in &mut self.all { match near.iter().find(|n| n.1.id == o.who.id) { Some(n) => { o.who = n.1; o.gone = false; } None => o.gone = true } }
        for (_, s) in &near { if !self.all.iter().any(|o| o.who.id == s.id) { self.all.push(One { who: *s, voice: None, high: 0.0, until: half + hash(self.seed, &[s.id as i64, half as i64]) % 6, tune: None, dumb: 0, mouth: None, gone: false }); } }
        self.all.retain(|o| !o.gone || o.voice.is_some());
        // ---- what is to be sung in this phrase
        let (n, at) = (half / 32, half % 32);
        let part = if mood.hunted > 0.5 { Part::Still } else { halls::choir(n, at as f32 * HALF, mood) };
        let quiet = 0.46 * (1.0 - 0.6 * mood.seen) * (0.55 + 0.45 * (1.0 - mood.night));
        // (the nearest of those who go past has the tune, if nobody has it yet; and in a verse everybody has it)
        let has = self.all.iter().any(|o| o.tune.is_some() && o.voice.is_some());
        let first = self.all.iter().filter(|o| o.who.rides && o.who.far < 14.0 && o.dumb <= half && !o.gone && o.who.class != 3).min_by(|a, b| a.who.far.total_cmp(&b.who.far)).map(|o| o.who.id);
        let taken: Vec<i32> = self.all.iter().filter(|o| o.voice.is_some()).map(|o| o.high.round() as i32).collect();
        let mut taken = taken;
        // ---- each of them
        let mut free: Vec<usize> = (0..MOUTHS).filter(|m| !self.all.iter().any(|o| o.mouth == Some(*m) && o.voice.is_some())).collect();
        let count = self.all.len();
        for i in 0..count {
            let o = &mut self.all[i];
            let r = hash(self.seed, &[o.who.id as i64, half as i64 / 2, 0xC401]);
            let class = o.who.class.min(4) as usize;
            // (one sings a little higher than one speaks)
            let mid = 12.0 * (BOXES[class].hz * o.who.high / DO).log2() + 2.0;
            let mut acts: Vec<(usize, Act)> = vec![];
            if o.who.hurts > 0.25 { o.dumb = half + 40; }
            let mine = match part { Part::Still => false, Part::Holds(k) => (hash(self.seed, &[o.who.id as i64, n as i64]) % 1000) as f32 / 1000.0 < k, Part::Verse => true };
            let stops = o.dumb > half || o.gone || part == Part::Still && (o.tune.is_none() || n % 8 == 4);
            if o.voice.is_some() && stops {
                // (whoever is hurt stops in the middle; whoever only goes out of hearing gets to the end of their breath)
                acts.push((0, Act::Fade(if o.dumb > half || n % 8 == 4 && at == 0 { 0.05 } else if mood.hunted > 0.5 { 0.2 } else { 0.9 })));
                o.tune = None;
                o.until = half + 8;
            } else if o.voice.is_some() && half >= o.until && o.tune.is_none() {
                acts.push((0, Act::Fade(0.5)));
                o.until = half + 1 + r % 4;
            }
            let ends = matches!(acts.last(), Some((_, Act::Fade(_))));
            let loud = quiet * if o.mouth.is_some() { 1.0 } else { 1.0 / (1.0 + o.who.far / 9.0) };
            // ---- the tune: a verse is eight beats, and begins with every other bar of two
            if !ends && o.dumb <= half && !o.gone && at % 16 == 0 && o.tune.is_none() && part != Part::Still && (part == Part::Verse || first == Some(o.who.id) && !has) {
                if o.voice.is_some() { acts.push((0, Act::Level(loud * 0.85, 0.2))); }
                o.tune = Some(half);
            }
            if let Some(from) = o.tune {
                let verse = (from / 16) % 2;
                let into = (half - from) as f32 * HALF;
                let t = if verse == 0 { &HUNG } else { &LAMP };
                // (in the mode that stands: whoever hears a major chord sings it bright)
                let bright = chord.has(4.0) && chord.root == 0 || chord.has(9.0) && !chord.has(8.0);
                let scale = if bright { &MAJOR } else { &MINOR };
                // (put where they can sing it)
                let up = ((mid - 5.0) / 12.0).round() * 12.0;
                if into >= t.long() { o.tune = None; o.until = half + 2 + r % 6; if o.voice.is_some() { acts.push((0, Act::Fade(0.25))); } }
                else {
                    let v = t.steps();
                    let last = v.len() - 1;
                    for (k, s) in v.iter().enumerate().filter(|(_, s)| s.at >= into - 1e-3 && s.at < into + HALF - 1e-3) {
                        let mut h = s.high(scale);
                        if (s.at - s.at.round()).abs() < 1e-3 && !chord.has(h) { let near = chord.near(h); if (near - h).abs() < 1.6 { h = near; } }
                        let h = h + up;
                        let w = ((s.at - into).max(0.0) * secs * RATE) as usize;
                        o.high = h;
                        let hz = DO * 2f32.powf((h + key) / 12.0);
                        if o.voice.is_none() && w < long { o.voice = Some(voice(class, hz, loud * 0.9, o.who.id, 0.10, false)); acts.push((w, Act::To(hz, 0.01))); if w > 0 { acts.insert(0, (0, Act::Level(0.0, 0.001))); acts.push((w, Act::Level(loud * 0.9, 0.12))); } }
                        else { acts.push((w, Act::Level(loud * 0.42, 0.035))); acts.push((w, Act::To(hz, 0.075))); acts.push((w + 1300, Act::Level(loud * if k == last { 0.7 } else { 0.9 }, 0.10))); }
                    }
                }
            } else if !ends && o.dumb <= half && !o.gone {
                // ---- or a note of the chord
                let want = |o: &One, taken: &[i32]| {
                    let lean = (o.who.id % 7) as f32 * 1.7 - 5.0;
                    let mut best = (f32::MAX, o.high);
                    for c in chord.laid(9, mid, 0) {
                        if (c - mid).abs() > 8.5 || self.lost.iter().any(|l| l.0 == (c.round() as i32).rem_euclid(12)) { continue; }
                        let score = (c - mid - lean).abs() * 0.5 + if o.voice.is_some() { (c - o.high).abs() * 1.6 } else { 0.0 } + 3.0 * taken.iter().filter(|t| **t == c.round() as i32).count() as f32;
                        if score < best.0 { best = (score, c); }
                    }
                    (best.0 < f32::MAX).then_some(best.1)
                };
                match &o.voice {
                    Some(_) => {
                        // (whoever stands well stays)
                        if !chord.has(o.high) || self.lost.iter().any(|l| l.0 == (o.high.round() as i32).rem_euclid(12)) {
                            if let Some(h) = want(o, &taken) { o.high = h; acts.push(((r % 4000) as usize, Act::To(DO * 2f32.powf((h + halls::pure(chord, h) + key) / 12.0), 0.35 + (r % 7) as f32 * 0.07))); }
                        }
                    }
                    None => if mine && half >= o.until {
                        if let Some(h) = want(o, &taken) {
                            o.high = h;
                            taken.push(h.round() as i32);
                            // (as long as one breath: five to eleven beats)
                            o.until = half + 10 + r % 13;
                            o.voice = Some(voice(class, DO * 2f32.powf((h + halls::pure(chord, h) + key) / 12.0), loud, o.who.id, 0.9, r % 3 == 0));
                        }
                    },
                }
            }
            // ---- and on to the tape
            let Some(q) = &mut o.voice else { o.mouth = None; continue };
            if o.mouth.is_none() && o.who.far < 16.0 && !free.is_empty() { o.mouth = Some(free.remove(0)); }
            let (mut l, mut r) = (vec![0.0f32; long], vec![0.0f32; long]);
            acts.sort_by_key(|a| a.0);
            let mut from = 0;
            let mut lives = true;
            for (w, a) in acts {
                let w = w.min(long);
                if w > from { lives &= q.run(&mut l[from..w], &mut r[from..w]); from = w; }
                match a { Act::To(hz, s) => q.goes_to(hz, s), Act::Level(g, s) => q.swells_to(g, s), Act::Fade(s) => q.fades(s) }
            }
            lives &= q.run(&mut l[from..], &mut r[from..]);
            if !lives { o.voice = None; }
            match o.mouth {
                Some(m) => { out.mouths[m] = Some((o.who.id, l.iter().zip(&r).map(|(a, b)| (a + b) * std::f32::consts::FRAC_1_SQRT_2).collect())); }
                None => {
                    // (somewhere to the left or to the right, always in the same place)
                    let (a, b) = ears((o.who.id % 17) as f32 / 8.0 - 1.0);
                    let s = out.strips[On::Choir as usize].get_or_insert_with(|| vec![[0.0; 2]; long]);
                    for (s, (x, y)) in s.iter_mut().zip(l.iter().zip(&r)) { let v = (x + y) * std::f32::consts::FRAC_1_SQRT_2; s[0] += v * a; s[1] += v * b; }
                }
            }
            if !lives { o.mouth = None; }
        }
    }
}
/// Somebody begins, and goes on until they are told to stop.
fn voice(class: usize, hz: f32, loud: f32, id: u64, comes: f32, wide: bool) -> Strand {
    let (soft, hard) = waves(class, hz * 1.35, wide, id);
    let o = if wide { 0.75 } else { 0.35 + (id % 5) as f32 * 0.08 };
    let h = Held { soft, hard, hz: Line::flat(hz), loud: Line::of(&[(0.0, 0.0), (comes * 0.5, loud * 0.5), (comes, loud), (900.0, loud)]), open: Line::of(&[(0.0, 0.0), (comes + 0.2, o * 0.6), (comes + 1.6, o), (900.0, o)]), sway: (4.6 + (id % 9) as f32 * 0.13, 13.0, 0.7), swell: (4.8, 0.05), loose: 10.0, grille: BOXES[class.min(4)].grille };
    Strand::Tone(Box::new(Tone::new(h, &[(0.0, 0.0, 1.0)], id)))
}
