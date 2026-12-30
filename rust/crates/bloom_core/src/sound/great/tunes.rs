//! What is played: the tunes of the great works, the chords under them, and the short way in which both are written down.
//!
//! **Notes.** `do` is 94.4 turns a second, where the current hums and the iron rings. A tune is written in steps of a scale, `1` to `7`, with `'` for an octave higher and `,` for
//! one lower, `b` and `#` before it for a semitone down or up, `.` for a rest, and `:` and a number after it for how many units it lasts (one, if nothing is said). Bars (`|`) are for
//! whoever reads it. The unit is a quarter, half a beat; what belongs to people goes in three to the beat, and what belongs to the house in two and in four: that is how one
//! hears who is meant.
//!
//! **Chords.** Written as musicians write them, as if `do` were called C: `C Cm C7 CM7 CmM7 Cm7 Co Co7 C+ C5 C4 C2 C6 Cm6 C9`, with `/B` for what lies under it; `C!` is the chord
//! in which every casting of the house rings (a tritone and a fourth on that), `C~` what a wire hums by itself, `Cq` fourths. Eight bars, `|` between them; two in a bar have half each.
//!
//! **What they have to do with one another.** There is one tune, [`HOUSE`], and nearly all of the others are made of it. It hangs from its fifth down to `do` like the left pan of
//! the scales, and climbs up again to the seventh, and stays there: the seventh is the iron, a semitone under the current, and it is never led home. Turned over ([`mirror`]: `do` and
//! the iron change places) it climbs like the right pan and does come home: that is the tune of whatever is made there ([`MADE`]). Those who hang there sing its first notes in three
//! ([`HUNG`]). Whoever gets out hears the last note of it ([`OUT`]).

/// Seven steps, in semitones.
pub type Scale = [i8; 7];
pub const MAJOR: Scale = [0, 2, 4, 5, 7, 9, 11];
pub const MINOR: Scale = [0, 2, 3, 5, 7, 8, 10];
pub const DORIAN: Scale = [0, 2, 3, 5, 7, 9, 10];
pub const PHRYGIAN: Scale = [0, 1, 3, 5, 7, 8, 10];
pub const LYDIAN: Scale = [0, 2, 4, 6, 7, 9, 11];
/// the minor with the iron in it
pub const HARSH: Scale = [0, 2, 3, 5, 7, 8, 11];

/// One note of a tune.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// in beats, from where the tune begins
    pub at: f32,
    pub long: f32,
    /// which step of the scale, 0 is `do`, 7 the `do` above it; and so many semitones beside that
    pub step: i8,
    pub off: i8,
}
impl Step {
    /// How high it is in that scale, in semitones over `do`.
    pub fn high(&self, s: &Scale) -> f32 {
        (s[self.step.rem_euclid(7) as usize] as i32 + 12 * self.step.div_euclid(7) as i32 + self.off as i32) as f32
    }
}

/// A tune as it is written.
#[derive(Clone, Copy, Debug)]
pub struct Tune {
    pub name: &'static str,
    pub text: &'static str,
    /// a unit, in beats
    pub unit: f32,
    pub scale: Scale,
}
pub const QUARTER: f32 = 0.5;
pub const EIGHTH: f32 = 0.25;
pub const THIRD: f32 = 1.0 / 3.0;

/// The house. Eight bars, for pipes and brass; the last note of it is the iron.
pub const HOUSE: Tune = Tune { name: "house", unit: QUARTER, scale: MAJOR, text: "5:2 3 2 | 1:1.5 2:.5 3:2 | 5:2 6 5 | 3:3 . | 6:2 7 6 | 5:1.5 3:.5 2 1 | 2 3 5 6 | 7:4" };
/// The same for the black house: low, on five notes, and it ends at home, but by then the iron lies under it.
pub const HOUSE_K: Tune = Tune { name: "house_k", unit: QUARTER, scale: MINOR, text: "5:2 4 3 | 1:1.5 3:.5 4:2 | 5:2 7 5 | 4:3 . | 7:2 1' 7 | 5:1.5 4:.5 3 1 | 3 4 5 7 | 1':4" };
/// Turned over: what is made there.
pub const MADE: Tune = Tune { name: "made", unit: QUARTER, scale: MAJOR, text: "3:2 5 6 | 7:1.5 6:.5 5:2 | 3:2 2 3 | 5:3 . | 2:2 1 2 | 3:1.5 5:.5 6 7 | 6 5 3 2 | 1:4" };
pub const MADE_K: Tune = Tune { name: "made_k", unit: QUARTER, scale: MINOR, text: "3:2 4 5 | 7:1.5 5:.5 4:2 | 3:2 1 3 | 4:3 . | 1:2 7, 1 | 3:1.5 4:.5 5 7 | 5 4 3 1 | 7,:4" };
/// Those who hang there. Everybody in the town knows it, for everybody has been sung to sleep with it: *One for the kettle, and two for the stair.*
pub const HUNG: Tune = Tune { name: "hung", unit: THIRD, scale: MINOR, text: "5 5 3 | 6 5 3 | 4 3 2 | 3:2 2 | 1 1 2 | 3 4 5 | 4 3 2 | 1:3" };
/// The second verse: *Put out the lamp, love, the morning will keep.*
pub const LAMP: Tune = Tune { name: "lamp", unit: THIRD, scale: MINOR, text: "1' 1' 7 | 1':2 5 | 6 6 4 | 5:3 | 1' 1' 7 | 6:2 5 | 4 3 2 | 1:3" };
/// Those who work there and like it. It limps, and it is in a good mood.
pub const STAFF: Tune = Tune { name: "staff", unit: EIGHTH, scale: MAJOR, text: "1 . 1 b2 . 1 b5 . | 5 . b5 4 . b3 1 . | b3 . b3 3 . b3 6 . | b7 . 6 b6 . b5 5 . | 1' . 1' b2' . 1' b5 . | 5 . b5 4 . b3 1 . | 7 b7 6 b6 5 b5 4 3 | b3 . 2 . b2 . 1 ." };
/// The fire. As old as anything one can sing.
pub const FIRE: Tune = Tune { name: "fire", unit: QUARTER, scale: PHRYGIAN, text: "1:2 2 1 | 5,:3 . | 1 2 3 2 | 1:4 | 3:2 4 3 | 2:2 1 7, | 6,:2 5,:2 | 1:4" };
/// Whoever waits at the counter. Every four bars it sinks by a step, very politely.
pub const WAIT: Tune = Tune { name: "wait", unit: THIRD, scale: MAJOR, text: "3:2 #2 | 3:2 5 | 1:3 | 1 .:2 | 2:2 #1 | 2:2 4 | 7,:3 | 7, .:2 | 1:2 7, | 1:2 3 | 6,:3 | 6, 6, 7, | 1 2 3 | 4:2 2 | 1:2 7, | 1:3" };
/// The second part of that waltz, a little warmer; whoever has written it had somebody in mind.
pub const TRIO: Tune = Tune { name: "trio", unit: THIRD, scale: MAJOR, text: "6:2 5 | 4:2 1 | 6:2 5 | 4:3 | 5:2 4 | 3:2 1 | 5:2 4 | 3:3 | 6:2 5 | 4:2 6 | 1':3 | b6:3 | 5:2 3 | 2:2 7, | 1:3 | 1 .:2" };
/// Somebody is out in the street. It is the house's own tune, from its last bar but one, and it goes on by one note.
pub const OUT: Tune = Tune { name: "out", unit: QUARTER, scale: MAJOR, text: "5, 1 2 3 | 5:3 3 | 6:2 5 3 | 2:4 | 2 3 5 6 | 7:4 | 1':4 | 1':3 ." };
/// The row behind the counter, that takes one's things: quick fingers.
pub const ROW: Tune = Tune { name: "row", unit: EIGHTH, scale: HARSH, text: "5 . 3 5 . 3 1 . | 2 . 7, 2 . 7, 5, . | 1 2 3 . 4 3 2 . | 3 . . 1 . . . . | 6 . 4 6 . 4 2 . | 3 . 1 3 . 1 6, . | 7, 1 2 . 3 2 7, . | 1 . . 5, . . 1 ." };
/// Two storeys of teeth. It walks.
pub const TEETH: Tune = Tune { name: "teeth", unit: QUARTER, scale: PHRYGIAN, text: "1:3 2 | 1:4 | 3:3 2 | 1:4 | 5:3 b5 | 4:3 3 | 2:4 | 1:4" };
/// Somebody very small and very clean, above all of it.
pub const DESK: Tune = Tune { name: "desk", unit: EIGHTH, scale: LYDIAN, text: "5 1' 5 3 2 3 5 3 | 1 5 1 2 3 5 3 . | 5 1' 6 5 3 5 6 5 | 3 5 3 2 1 . . . | 6 2' 7 6 5 6 7 6 | 5 1' 3 5 2 3 1 2 | 2 5 3 6 5 1' 6 2' | 7 . . . 7 . . ." };
/// What one of the nurses used to hum: it leaves off in the middle.
pub const NURSE: Tune = Tune { name: "nurse", unit: THIRD, scale: MAJOR, text: "5:2 3 | 4:2 2 | 3:2 1 | 2:3 | 5:2 3 | 4:2 2 | 3:2 5 | 2:3" };
/// *Oh, the big wheel turns and the little wheel turns, and the devil take the hand that turns it!* It is the house's own tune, thrown back into its face by somebody who has not given up; and they lead it home.
pub const WHEEL: Tune = Tune { name: "wheel", unit: THIRD, scale: MINOR, text: "5:2 3 | 2:2 2 | 1 2 3 | 5 5 6 | 5 3 3 | 6:.75 6:.75 7:.75 6:.75 | 5:2 3 | 2:2 1" };
/// *Hm hm. Hm hm. Hm.* The first verse, from somebody who has forgotten every third note of it.
pub const HMM: Tune = Tune { name: "hmm", unit: THIRD, scale: MINOR, text: "5 5 . | 6 5 . | 3:3 | .:3" };
/// Everything there is to sing, for whoever wants to look at it. (What is left of the first verse is no tune.)
pub const ALL: [&Tune; 16] = [&HOUSE, &HOUSE_K, &MADE, &MADE_K, &HUNG, &LAMP, &STAFF, &FIRE, &WAIT, &TRIO, &OUT, &ROW, &TEETH, &DESK, &NURSE, &WHEEL];

/// What is said there and has always been sung (`life/mill/words.rs`): by which words one knows it, how it goes, and what a mouth has to do on every note of it. In a pair with a point both of them fall on the same note.
pub struct Verse {
    pub by: &'static str,
    pub tune: &'static Tune,
    pub mouth: &'static str,
}
pub const VERSES: [Verse; 5] = [
    Verse { by: "One for the kettle", tune: &HUNG, mouth: "wa fo de | ke tu a | tu fo de | ste a | no bo di | o we de | ke tu i | de" },
    Verse { by: "Put out the lamp", tune: &LAMP, mouth: "pu ta de | la.la de | mo ni wi | ki | pu ta de | la.la a | go o tu | sli" },
    Verse { by: "Down by the water", tune: &HUNG, mouth: "da ba de | wo te de | wi lo a | to a | no bo di | we ti de | no bo da | o" },
    Verse { by: "the big wheel turns", tune: &WHEEL, mouth: "o de | bi wi | tu a de | li tu wi | tu a de | de vi te de | ha da | tu i" },
    Verse { by: "Hm hm. Hm hm", tune: &HMM, mouth: "m m | m m | m" },
];
/// Which of them that is, if it is one.
pub fn verse(said: &str) -> Option<u8> {
    VERSES.iter().position(|v| said.contains(v.by)).map(|i| i as u8)
}
impl Verse {
    /// What the mouth does on each note: one syllable, or two. What it begins with, and what it opens to (nothing: it stays shut).
    pub fn says(&self) -> Vec<Vec<(Option<u8>, Option<u8>)>> {
        let one = |s: &str| (s.bytes().next().filter(|c| !b"aeiou".contains(c)), s.bytes().last().and_then(|c| b"aeiou".iter().position(|q| *q == c)).map(|i| i as u8));
        self.mouth.split_whitespace().filter(|w| *w != "|").map(|w| w.split('.').map(one).collect()).collect()
    }
}

/// Read a tune. What cannot be read is a fault, and a test finds it.
pub fn steps(text: &str, unit: f32) -> Vec<Step> {
    let mut v = vec![];
    let mut at = 0.0;
    for w in text.split_whitespace().filter(|w| *w != "|") {
        let (note, long) = w.split_once(':').map_or((w, 1.0), |(n, l)| (n, l.parse::<f32>().unwrap_or_else(|_| panic!("how long is {w}?"))));
        let long = long * unit;
        let bare = note.trim_start_matches(['b', '#']);
        let off = note[..note.len() - bare.len()].chars().map(|c| if c == 'b' { -1 } else { 1 }).sum::<i8>();
        let name = bare.trim_end_matches(['\'', ',']);
        let eight = bare[name.len()..].chars().map(|c| if c == ',' { -7 } else { 7 }).sum::<i8>();
        match name {
            "." => {}
            "1" | "2" | "3" | "4" | "5" | "6" | "7" => v.push(Step { at, long, step: name.as_bytes()[0] as i8 - b'1' as i8 + eight, off }),
            _ => panic!("{w} is no note"),
        }
        at += long;
    }
    v
}
impl Tune {
    pub fn steps(&self) -> Vec<Step> {
        steps(self.text, self.unit)
    }
    /// How long it is, in beats.
    pub fn long(&self) -> f32 {
        self.text.split_whitespace().filter(|w| *w != "|").map(|w| w.split_once(':').map_or(1.0, |q| q.1.parse().unwrap_or(1.0))).sum::<f32>() * self.unit
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- what can be done with one

/// Turned over about a point between the third and the fourth step: `do` and the seventh change places, the second and the sixth, the third and the fifth.
pub fn mirror(v: &[Step]) -> Vec<Step> {
    v.iter().map(|s| Step { step: 6 - s.step, off: -s.off, ..*s }).collect()
}
/// From its end to its beginning.
pub fn back(v: &[Step], long: f32) -> Vec<Step> {
    let mut w: Vec<Step> = v.iter().map(|s| Step { at: long - s.at - s.long, ..*s }).collect();
    w.sort_by(|a, b| a.at.total_cmp(&b.at));
    w
}
/// So many times as slow, and so many steps higher.
pub fn moved(v: &[Step], slow: f32, up: i8) -> Vec<Step> {
    v.iter().map(|s| Step { at: s.at * slow, long: s.long * slow, step: s.step + up, ..*s }).collect()
}
/// Only what begins from `a` up to `b`, and that from the beginning.
pub fn part(v: &[Step], a: f32, b: f32) -> Vec<Step> {
    v.iter().filter(|s| s.at >= a - 1e-3 && s.at < b - 1e-3).map(|s| Step { at: s.at - a, long: s.long.min(b - s.at), ..*s }).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------- chords

/// Some notes that belong together, in semitones over `do`: what lies under them, and what they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub root: i8,
    pub bass: i8,
    notes: [i8; 6],
    n: u8,
}
impl Chord {
    /// The notes of it, from its root upward (over the root).
    pub fn over(&self) -> &[i8] {
        &self.notes[..self.n as usize]
    }
    /// Does that note belong to it, wherever it lies?
    pub fn has(&self, st: f32) -> bool {
        let p = (st.round() as i32 - self.root as i32).rem_euclid(12);
        self.over().iter().any(|n| (*n as i32).rem_euclid(12) == p)
    }
    /// The note of it that lies nearest to `st`.
    pub fn near(&self, st: f32) -> f32 {
        (0..7).flat_map(|o| self.over().iter().map(move |n| (self.root as i32 + *n as i32).rem_euclid(12) + 12 * (o - 2))).map(|n| n as f32).min_by(|a, b| (a - st).abs().total_cmp(&(b - st).abs())).unwrap_or(st)
    }
    /// So many notes of it round about `mid`, from below: close together (`wide` 0) or far apart (2); of those there are first the ones that say what it is.
    pub fn laid(&self, many: usize, mid: f32, wide: usize) -> Vec<f32> {
        let mut all: Vec<f32> = (-3..6).flat_map(|o| self.over().iter().map(move |n| (self.root as i32 + *n as i32).rem_euclid(12) as f32 + 12.0 * o as f32)).collect();
        all.sort_by(f32::total_cmp);
        all.dedup();
        let step = wide + 1;
        let span = (many.saturating_sub(1)) * step;
        let best = (0..all.len().saturating_sub(span)).min_by(|a, b| { let m = |i: usize| ((all[i] + all[i + span]) * 0.5 - mid).abs(); m(*a).total_cmp(&m(*b)) }).unwrap_or(0);
        (0..many).filter_map(|i| all.get(best + i * step).copied()).collect()
    }
    /// The same chord so many semitones higher.
    pub fn up(&self, by: i8) -> Chord {
        Chord { root: (self.root + by).rem_euclid(12), bass: (self.bass + by).rem_euclid(12), ..*self }
    }
    fn read(w: &str) -> Chord {
        let (w, under) = w.split_once('/').map_or((w, None), |(a, b)| (a, Some(b)));
        let note = |w: &str| {
            let b = w.as_bytes();
            let n = match b.first() { Some(b'C') => 0, Some(b'D') => 2, Some(b'E') => 4, Some(b'F') => 5, Some(b'G') => 7, Some(b'A') => 9, Some(b'B') => 11, _ => panic!("{w} is no chord") };
            match b.get(1) { Some(b'b') => ((n + 11) % 12, 2), Some(b'#') => ((n + 1) % 12, 2), _ => (n, 1) }
        };
        let (root, k) = note(w);
        let v: &[i8] = match &w[k..] {
            "" => &[0, 4, 7], "m" => &[0, 3, 7], "7" => &[0, 4, 7, 10], "M7" => &[0, 4, 7, 11], "m7" => &[0, 3, 7, 10], "mM7" => &[0, 3, 7, 11], "o" => &[0, 3, 6], "o7" => &[0, 3, 6, 9], "+" => &[0, 4, 8],
            "5" => &[0, 7], "4" => &[0, 5, 7], "2" => &[0, 2, 7], "6" => &[0, 4, 7, 9], "m6" => &[0, 3, 7, 9], "9" => &[0, 4, 7, 10, 14], "m9" => &[0, 3, 7, 10, 14], "M9" => &[0, 4, 7, 11, 14],
            "!" => &[0, 6, 11, 17, 22], "~" => &[0, 7, 16, 22, 26, 31], "q" => &[0, 5, 10, 15], "ø" => &[0, 3, 6, 10], x => panic!("{x} in {w} is no sort of chord"),
        };
        let mut notes = [0; 6];
        notes[..v.len()].copy_from_slice(v);
        Chord { root, bass: under.map_or(root, |u| note(u).0), notes, n: v.len() as u8 }
    }
}
/// Eight bars of chords as they are written; and in which beat each of them begins.
pub fn chords(text: &str) -> Vec<(f32, Chord)> {
    text.split('|').enumerate().flat_map(|(b, w)| { let v: Vec<&str> = w.split_whitespace().collect(); let n = v.len().max(1); v.into_iter().enumerate().map(move |(i, w)| (b as f32 * 2.0 + 2.0 * i as f32 / n as f32, Chord::read(w))).collect::<Vec<_>>() }).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------- eight notes of one's own

/// The eight notes that belong to somebody, and to whatever is made of them, out of the seed of whoever it was: (when, in beats; how high, in semitones over `do`). The first seven ask for
/// the eighth. Whoever makes something of them that ticks, rings or hums takes them from here, and leaves the last one out until it has been fetched.
pub fn eight(seed: u64) -> [(f32, i8); 8] {
    let mut r = crate::rng::Rng::new(seed ^ 0xE167);
    // how it goes: in three, as all that belongs to people
    const GOES: [[u8; 8]; 6] = [[0, 2, 3, 5, 6, 8, 9, 12], [0, 1, 2, 3, 6, 7, 9, 12], [0, 3, 5, 6, 8, 9, 11, 12], [0, 2, 3, 4, 6, 9, 11, 12], [0, 1, 3, 6, 7, 9, 10, 12], [0, 3, 4, 6, 9, 10, 11, 12]];
    // where it goes: over the five notes on which nobody can go wrong, up and down again, or down and up again, with one leap
    const WAYS: [[i8; 7]; 8] = [[4, 5, 4, 2, 3, 2, 1], [0, 2, 4, 5, 4, 2, 3], [4, 2, 3, 0, 2, 3, 1], [5, 4, 5, 7, 5, 4, 3], [2, 4, 7, 5, 4, 2, 3], [0, 4, 3, 5, 4, 2, 1], [7, 5, 4, 5, 2, 4, 3], [2, 1, 2, 4, 5, 2, 1]];
    let five: [i8; 5] = *r.pick(&[[0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 2, 3, 7, 8]]);
    let (goes, mut way) = (*r.pick(&GOES), *r.pick(&WAYS));
    // (and one note of it is somebody's own)
    let k = 1 + r.below(5);
    way[k] = (way[k] + if r.chance(0.5) { 1 } else { -1 }).clamp(0, 8);
    let high = |s: i8| five[s.rem_euclid(5) as usize] + 12 * s.div_euclid(5);
    let mut out = [(0.0, 0); 8];
    for i in 0..7 { out[i] = (goes[i] as f32 / 3.0, high(way[i])); }
    // (home: up if it comes from the leading note's side, down if from above)
    out[7] = (goes[7] as f32 / 3.0, if way[6] >= 3 && way[5] > way[6] { 12 } else { 0 });
    out
}

// ------------------------------------------------------------------------------------------------------------------------------- grounds

/// Eight bars that everything stands on.
pub mod ground {
    /// the house's own, for its own tune: and for the black one
    pub const HOUSE: &str = "C | Am | Em7 | C | Am7 | C/G | G6 | G/B";
    pub const HOUSE_K: &str = "Cm | Ab | Gm7 | Fm | Gm/Bb | Cm/G | Fm7 | CmM7/B";
    /// under what is made
    pub const MADE: &str = "Em | G6 | C/E | G | G/D | Em | Am7 G | C";
    pub const MADE_K: &str = "Eb | Gm/Bb | Ab | Fm | Cm | Eb/G | Ab Cm | Gm/Bb";
    /// under both verses of those who hang there
    pub const HUNG: &str = "Cm Ab | Bb Cm | Cm Eb | G7 Cm | Cm Cm7 | Fm Eb | Ab Fm | G7 Cm";
    /// going down by semitones, as whoever weeps has gone down for four hundred years
    pub const LAMENT: &str = "Cm | G/B | Gm/Bb | F/A | Ab | Cm/G | F#o7 | G7";
    pub const FIRE: &str = "C5 | C5 | Db | C5 | Ab | Db Bbm | Ab G5 | C5";
    pub const WAIT: &str = "C | Am | G7/B | G7 | Am | F | Dm7 | G7 C";
    pub const TRIO: &str = "F | F | C/G | C | F | F Fm | C/G G7 | C";
    /// iron on iron
    pub const WORK: &str = "C! | C! | B! | C! | C! | Eb! | D! | Db!";
    /// what hums by itself, and what hums a fourth over it
    pub const HUM: &str = "C~ | C~ | F~/C | C~ | Bb~ | F~ | C~ | C~";
    /// everything on the right wall goes up
    pub const RISE: &str = "C | D/C | Em | F | G | Am | Bb | B!";
    /// nobody gets away from it: a third higher every two bars, until one is where one was
    pub const HUNT: &str = "Cm | Cm | Ebm | Ebm | F#m | F#m | Am | Am";
    pub const NIGHT: &str = "CmM7 | CmM7 | Fm/C | Fm/C | AbM7 | AbM7 | Db/F | G+";
    pub const GLASS: &str = "Cm9 | AbM7 | Fm9 | DbM7 | Cm9 | EbM7 | Fm7 | Cq";
    pub const DEEP: &str = "C+ | B+ | Bb+ | A+ | Ab+ | G+ | F#! | B!";
    pub const ROW: &str = "Cm | G7/B | Fm6 | Cm | Dø | Ab | G7 | Cm";
    pub const STAFF: &str = "C! | Cm | Eb! | G7 | C! | Cm | Ab Fo | G7 Cm";
    pub const TEETH: &str = "C5 | C5 | Eb | C5 | C! | Fm | Db | C5";
    pub const DESK: &str = "C | C6 | CM7 | Am7 | D/C | C/E | G6 | G/B";
    pub const OUT: &str = "C | C | Am7 | G4 | G | G/B | C~ | C~";
    pub const ALL: [(&str, &str); 21] = [("TRIO", TRIO), ("HOUSE", HOUSE), ("HOUSE_K", HOUSE_K), ("MADE", MADE), ("MADE_K", MADE_K), ("HUNG", HUNG), ("LAMENT", LAMENT), ("FIRE", FIRE), ("WAIT", WAIT), ("WORK", WORK), ("HUM", HUM), ("RISE", RISE), ("HUNT", HUNT), ("NIGHT", NIGHT), ("GLASS", GLASS), ("DEEP", DEEP), ("ROW", ROW), ("STAFF", STAFF), ("TEETH", TEETH), ("DESK", DESK), ("OUT", OUT)];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every tune can be read, is as long as whole bars are, and stays where somebody could sing it.
    #[test]
    fn every_verse_has_a_mouth_for_every_note() {
        let said = include_str!("../../life/mill/words.rs");
        for (i, v) in VERSES.iter().enumerate() {
            assert_eq!(v.says().len(), v.tune.steps().len(), "{}", v.by);
            assert!(v.says().iter().flatten().all(|m| m.1.is_some() || m.0 == Some(b'm')), "{}", v.by);
            // (they are those that are said there; and one knows them again)
            assert!(said.contains(v.by), "nobody says {:?} any more", v.by);
            assert_eq!(verse(&format!("Oh, {} ...", v.by)), Some(i as u8));
        }
        assert_eq!(verse("Good morning."), None);
    }
    #[test]
    fn every_tune_can_be_read() {
        for t in ALL {
            let (v, long) = (t.steps(), t.long());
            assert!((long - 8.0).abs() < 1e-3 || (long - 16.0).abs() < 1e-3, "{} is {long} beats long", t.name);
            assert!(v.len() >= 12);
            let h: Vec<f32> = v.iter().map(|s| s.high(&t.scale)).collect();
            let (lo, hi) = h.iter().fold((99.0f32, -99.0f32), |a, h| (a.0.min(*h), a.1.max(*h)));
            assert!(hi - lo <= 17.0, "{} goes over {} semitones", t.name, hi - lo);
        }
        for (n, t) in ground::ALL { let v = chords(t); assert!(v[0].0 == 0.0 && v.last().is_some_and(|c| c.0 < 16.0 && c.0 >= 14.0), "{n}"); }
    }
    /// What is made there is the house's own tune, turned over.
    #[test]
    fn the_right_wall_is_the_left_one_turned_over() {
        let (a, b) = (mirror(&HOUSE.steps()), MADE.steps());
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) { assert_eq!((a.at, a.high(&MAJOR)), (b.at, b.high(&MAJOR))); }
        // (twice turned over it is what it was)
        assert_eq!(mirror(&a), HOUSE.steps());
        // and the one ends on the iron, the other at home
        assert_eq!((HOUSE.steps().last().unwrap().high(&MAJOR), b.last().unwrap().high(&MAJOR)), (11.0, 0.0));
    }
    /// Everybody has eight notes; nobody has the same as many others; the last is home, and the one before it is not.
    #[test]
    fn everybody_has_eight_notes_of_their_own() {
        let mut all = std::collections::BTreeSet::new();
        for s in 0..400u64 {
            let v = eight(crate::rng::hash(9, &[s as i64]));
            assert_eq!(v, eight(crate::rng::hash(9, &[s as i64])));
            assert!(v.windows(2).all(|w| w[1].0 > w[0].0) && v[7].0 == 4.0 && v[7].1 % 12 == 0 && v[6].1 % 12 != 0, "{v:?}");
            assert!(v.iter().all(|n| (0..=24).contains(&n.1)));
            all.insert(v.map(|n| ((n.0 * 3.0) as i32, n.1)));
        }
        assert!(all.len() > 250, "only {} of 400 are different", all.len());
    }
}
