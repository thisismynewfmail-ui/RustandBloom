//! A page of the score: eight bars, sixteen beats, and the words in which it is written.
//!
//! Whoever writes for a hall is given an empty [`Page`]. It knows which phrase it is, in which house, and throws its own dice, so that the same phrase is the same again whenever
//! somebody asks for it, and no two are alike. What is put on it are notes, by layer and by instrument; nothing is heard here. The words:
//!
//! * [`Page::stands_on`]: eight bars of chords, as `tunes.rs` writes them; everything else goes by them;
//! * [`Page::sings`]: a tune, in somebody's hands: higher, slower, turned over, with a second voice under it, with teeth missing;
//! * [`Page::spun`]: a tune that nobody has written, out of one small idea, on the bones of one that somebody has; [`Page::says`]: whatever has been spun, in somebody's hands;
//! * [`Page::lays`]: the chords, held or struck; [`Page::rolls`]: the same taken apart, note after note;
//! * [`Page::beats`]: a rhythm, written `X..x..x.`; [`Page::walks`]: a bass, written `b . 5 .`;
//! * [`Page::one`]: a single note, for all that is only there once; and [`Page::grows`]: louder and softer along the way.

use super::hands::Hand;
use super::tunes::{self, Chord, Scale, Step};
use crate::rng::{hash, Rng};

/// The ten voices of the band. Each comes to the ear by a way of its own, so that each can be louder or softer at any moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum On {
    /// what the current hums, the iron half a note under it, the air in the shaft
    Ground,
    /// the great heart, on every beat
    Heart,
    /// castings, plates, rings; and what answers the machines
    Iron,
    /// tics, links, switches: the small wheels
    Points,
    /// wind and steam in pipes: chords
    Pipes,
    /// whoever hangs near
    Choir,
    /// whatever is bowed: one long note that rises
    Bow,
    /// the comb and its pins: the tune
    Box,
    /// the hooter, brass
    Horn,
    /// drums and boilers
    Drums,
}
pub const LAYERS: usize = 10;
pub const NAMES: [&str; LAYERS] = ["ground", "heart", "iron", "points", "pipes", "choir", "bow", "box", "horn", "drums"];
pub const ALL: [On; LAYERS] = [On::Ground, On::Heart, On::Iron, On::Points, On::Pipes, On::Choir, On::Bow, On::Box, On::Horn, On::Drums];

/// Which of the ten an instrument belongs to, if nobody says otherwise.
pub fn home(h: Hand) -> On {
    use Hand::*;
    match h {
        Iron | Anvil | Plate | Gong | Bell | Tin => On::Iron,
        Chime | Fork | Comb | Celesta | Glass | Wire | Neck | Upright => On::Box,
        Bone | Link | Tic | Clap | Tick | Switch | Till | Vent | Bellows | Brush | Edge => On::Points,
        Pipe | Stopped | Steam | Reed | Barrel | Flute | Paper => On::Pipes,
        Brass | Hooter | Conch => On::Horn,
        Bow | Lone | Rail | Saw | Gurdy | Rim | Pizz => On::Bow,
        Boiler | Felt | Hide | Snare => On::Drums,
        Hum => On::Ground,
        Heart | Knock => On::Heart,
    }
}

/// A note, as it stands on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub on: On,
    pub hand: Hand,
    /// beats from the beginning of the page; less than nought for an upbeat to it
    pub at: f32,
    pub long: f32,
    /// semitones over `do`, and where it goes from there
    pub high: f32,
    pub to: f32,
    pub loud: f32,
    pub side: f32,
    /// what else there is to say to that instrument
    pub how: f32,
}

/// So long is a page, in beats.
pub const PAGE: f32 = 16.0;

/// How a tune is sung.
#[derive(Clone, Copy, Debug)]
pub struct Sing {
    /// from which beat of the page on
    pub from: f32,
    /// only what begins before that beat of the page
    pub till: f32,
    /// so many semitones higher than it is written
    pub up: f32,
    pub loud: f32,
    pub how: f32,
    pub side: f32,
    /// how much of each note is held: 1 to the next one
    pub held: f32,
    /// a second voice so many notes of the chord under it; nought: none
    pub under: usize,
    /// what is a clash with the chord on a beat gives way to the nearest note of it
    pub fits: bool,
    /// one tooth of the comb is missing: notes of that height (over any `do`) are not there, only their pin
    pub lacks: Option<i8>,
    /// how likely it is that any note is there at all
    pub keeps: f32,
}
pub const SING: Sing = Sing { from: 0.0, till: PAGE, up: 0.0, loud: 0.6, how: 0.5, side: 0.0, held: 0.95, under: 0, fits: false, lacks: None, keeps: 1.0 };

/// How a tune is spun: one small idea, a bar long, goes through the chords as a story goes from mouth to mouth.
#[derive(Clone, Copy, Debug)]
pub struct Spin<'a> {
    /// how long a bar of it is, in beats
    pub bar: f32,
    /// the rhythms there are to choose from, each a bar: how long one note is against the others (`2 1`, `1 1 1`), and with a minus before it a rest
    pub cells: &'a [&'a str],
    /// round about which height, and how much higher it gets on the way
    pub mid: f32,
    pub span: f32,
    /// the bones of it: whatever this one has at the beginning of each bar. Nothing: it goes up, and comes down again
    pub on: Option<(&'a [Step], &'a Scale)>,
}
/// A note as somebody says it: from which beat, for how long, how high.
pub type Said = (f32, f32, f32);

/// How chords are laid.
#[derive(Clone, Copy, Debug)]
pub struct Lay {
    pub from: f32,
    pub till: f32,
    /// how many notes, round about which height, how far apart (0 close .. 2 wide)
    pub many: usize,
    pub mid: f32,
    pub wide: usize,
    pub loud: f32,
    pub how: f32,
    /// held for so much of its time
    pub held: f32,
    /// one after the other, so many beats between two
    pub strum: f32,
    /// round about: how far left and right they sit
    pub about: f32,
}
pub const LAY: Lay = Lay { from: 0.0, till: PAGE, many: 3, mid: 12.0, wide: 0, loud: 0.45, how: 0.4, held: 1.0, strum: 0.0, about: 0.5 };

/// How something is beaten.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub from: f32,
    pub till: f32,
    /// a sign in the rhythm, in beats
    pub unit: f32,
    pub high: f32,
    pub loud: f32,
    pub how: f32,
    pub side: f32,
    pub long: f32,
    /// how far it goes to and fro between left and right
    pub about: f32,
    /// so much of itself every blow is louder or softer, as chance has it
    pub loose: f32,
}
pub const BEAT: Beat = Beat { from: 0.0, till: PAGE, unit: 0.25, high: 0.0, loud: 0.5, how: 0.5, side: 0.0, long: 0.25, about: 0.3, loose: 0.12 };

/// Which phrase it is, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Which {
    /// how many phrases there have been since the house was set going
    pub n: u64,
    /// 0 the municipal house, 1 the black one
    pub house: u8,
    /// of the house and the day
    pub seed: u64,
    /// the works of an ordinary town: there no walls move
    pub town: bool,
}

/// Does it stand in that scale, over any `do`?
fn in_scale(high: f32, scale: &Scale) -> bool {
    scale.iter().any(|s| (high.round() as i32 - *s as i32).rem_euclid(12) == 0)
}
/// So many steps of the scale up or down from there.
fn stepped(from: f32, steps: i32, scale: &Scale) -> f32 {
    let (mut h, mut n) = (from.round(), steps.abs());
    let d = steps.signum() as f32;
    while n > 0 { h += d; while !in_scale(h, scale) { h += d; } n -= 1; }
    h
}

pub struct Page {
    pub which: Which,
    pub r: Rng,
    pub chords: Vec<(f32, Chord)>,
    pub notes: Vec<Note>,
    /// the black house
    pub black: bool,
    /// whose page it is: the hall and how it stands with one
    pub tag: u64,
    /// what is written on these layers is meant like that, to the hair: nobody who plays it adds anything to it
    pub exact: [bool; LAYERS],
    /// which of the scenes of its hall it is, for whoever wants to find it again
    pub scene: usize,
}
impl Page {
    /// `tag`: of whoever writes it, so that two of them do not throw the same.
    pub fn new(which: Which, tag: u64) -> Page {
        let seed = hash(which.seed, &[which.house as i64, which.n as i64, tag as i64, 0xBA9D]);
        Page { which, r: Rng::new(seed), chords: tunes::chords(tunes::ground::HUM), notes: Vec::with_capacity(400), black: which.house == 1, tag, exact: [false; LAYERS], scene: 0 }
    }
    /// The how-manieth phrase of the stroke it is, 0 to 7: with 0 the walls move, with 4 the heads come off.
    pub fn k(&self) -> u64 {
        self.which.n % 8
    }
    /// Which stroke it is; and which of the four between two taps of the furnace.
    pub fn stroke(&self) -> u64 {
        self.which.n / 8
    }
    /// The one in Meridian, the other in Kurogane.
    pub fn or<T>(&self, meridian: T, kurogane: T) -> T {
        if self.black { kurogane } else { meridian }
    }
    pub fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        *self.r.pick(v)
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.r.chance(p)
    }

    // ---- what it stands on

    pub fn stands_on(&mut self, text: &str) {
        self.chords = tunes::chords(text);
    }
    /// Only one bar of it out of every so many, each for so many bars: the same chords in a longer breath, from bar `from` on.
    pub fn stands_long(&mut self, text: &str, from: usize, slow: usize) {
        let v = tunes::chords(text);
        self.chords = v.into_iter().map(|(t, c)| ((t - from as f32 * 2.0) * slow as f32, c)).filter(|q| q.0 > -2.0 * slow as f32 && q.0 < PAGE).map(|(t, c)| (t.max(0.0), c)).collect();
        if self.chords.is_empty() || self.chords[0].0 > 0.0 { self.chords.insert(0, (0.0, tunes::chords(text)[0].1)); }
    }
    /// All of it so many semitones higher.
    pub fn lifted(&mut self, by: i8) {
        for c in &mut self.chords { c.1 = c.1.up(by); }
    }
    pub fn chord(&self, at: f32) -> Chord {
        let i = self.chords.partition_point(|c| c.0 <= at + 1e-3).max(1) - 1;
        self.chords[i].1
    }
    fn until(&self, at: f32) -> f32 {
        self.chords.iter().map(|c| c.0).find(|t| *t > at + 1e-3).unwrap_or(PAGE)
    }

    // ---- what is on it

    /// One note. What it returns can still be changed: `p.one(..).how = 1.0`.
    pub fn one(&mut self, on: On, hand: Hand, at: f32, long: f32, high: f32, loud: f32) -> &mut Note {
        self.notes.push(Note { on, hand, at, long: long.max(0.02), high, to: high, loud, side: 0.0, how: 0.5 });
        self.notes.last_mut().expect("it was put there just now")
    }
    /// A tune.
    pub fn sings(&mut self, on: On, hand: Hand, v: &[Step], scale: &Scale, o: Sing) {
        for s in v {
            let at = o.from + s.at;
            if at >= o.till - 1e-3 { break; }
            if o.keeps < 1.0 && !self.r.chance(o.keeps) { continue; }
            let c = self.chord(at);
            let mut high = s.high(scale);
            if o.fits && (at * 2.0).fract().abs() < 1e-3 && s.long >= 0.45 && !c.has(high) { let n = c.near(high); if (n - high).abs() <= 2.0 { high = n; } }
            let loud = o.loud * (1.0 + self.r.range(-0.08, 0.08)) * if at.fract().abs() < 1e-3 { 1.0 } else { 0.90 };
            let long = s.long * o.held;
            if o.lacks.is_some_and(|l| (high as i32 - l as i32).rem_euclid(12) == 0) {
                let n = self.one(on, Hand::Tic, at, 0.02, 0.0, loud * 0.35);
                (n.side, n.how) = (o.side, 0.2);
                continue;
            }
            self.voiced(on, hand, (at, long, high + o.up), loud, &c, &o);
        }
    }
    /// One note of a tune, and whoever goes along under it.
    fn voiced(&mut self, on: On, hand: Hand, (at, long, high): Said, loud: f32, c: &Chord, o: &Sing) {
        let n = self.one(on, hand, at, long, high, loud);
        (n.how, n.side) = (o.how, o.side);
        if o.under > 0 {
            let mut low = high - 0.6;
            for _ in 0..o.under { low = (1..=12).map(|d| high.floor() - d as f32).filter(|n| *n < low - 1.4 && c.has(*n)).fold(f32::MIN, f32::max); }
            if low > f32::MIN { let n = self.one(on, hand, at, long, low, loud * 0.72); (n.how, n.side) = (o.how, (o.side + 0.25).min(1.0)); }
        }
    }
    /// Keep these as they are written.
    pub fn exactly(&mut self, on: &[On]) {
        for o in on { self.exact[*o as usize] = true; }
    }
    /// A tune that nobody has written down before, from beat `from` to beat `till`: out of two small ideas, the second of which is often the first one turned over; they come back, a step
    /// higher or lower as the chords will have it, and in the end there is a long note. It is made up as people make them up, and that is why one believes to know it.
    pub fn spun(&mut self, s: &Spin, scale: &Scale, from: f32, till: f32) -> Vec<Said> {
        let bars = (((till - from) / s.bar).round() as usize).max(1);
        let read = |w: &str| -> Vec<f32> { let v: Vec<f32> = w.split_whitespace().filter_map(|x| x.parse().ok()).collect(); let all: f32 = v.iter().map(|x| x.abs()).sum(); v.iter().map(|x| x / all * s.bar).collect() };
        // ---- the ideas: a rhythm, and where it goes
        let i = self.r.below(s.cells.len());
        let j = if s.cells.len() > 1 { (i + 1 + self.r.below(s.cells.len() - 1)) % s.cells.len() } else { i };
        let (ra, rb) = (read(s.cells[i]), read(s.cells[j]));
        let shape = |r: &mut Rng, n: usize| { let mut v = vec![0i32]; let lean = if r.chance(0.5) { 1 } else { -1 }; while v.len() < n { let d = *r.pick(&[1, 1, 1, 2, -1, 2, 4]) * lean; v.push((v[v.len() - 1] + d).clamp(-5, 6)); } v };
        let (n, m) = (ra.len().max(rb.len()), ra.len().max(rb.len()));
        let sa = shape(&mut self.r, n);
        let sb: Vec<i32> = if self.r.chance(0.5) { sa.iter().map(|d| -d).collect() } else { shape(&mut self.r, m) };
        // (the answer: the same, and its last note is another one)
        let mut sc = sa.clone();
        if let Some(d) = sc.last_mut() { *d += *self.r.pick(&[-2, 2, 1, -1]); }
        // ---- how it goes on: `a` the idea, `A` its answer, `b` the other, `B` that turned over, `c` half a close, `e` the end
        let form: Vec<char> = match bars {
            1 => "a", 2 => "ae", 3 => "abe", 4 => *self.r.pick(&["abAe", "aaBe", "aAbe"]), 8 => *self.r.pick(&["abAcabBe", "aabcaAbe", "aaAcbbAe", "ababaBAe"]),
            16 => *self.r.pick(&["aabcaabcbbAcaaBe", "abacabacbBbcabAe", "aAbcaAbcaaBcbbAe", "abAcabAcbbBcaaAe"]), _ => "abAcabBcaaBc",
        }.chars().cycle().take(bars).collect();
        let mut out: Vec<Said> = vec![];
        let mut was = s.mid;
        for (b, f) in form.iter().enumerate() {
            let at = from + b as f32 * s.bar;
            let c = self.chord(at);
            // ---- where it stands in that bar
            let u = b as f32 / bars as f32;
            let hill = if u < 0.5 { 0.6 * (std::f32::consts::PI * u * 2.0).sin() } else { (std::f32::consts::PI * (u - 0.5) * 2.0).sin() };
            let mut goal = s.mid + s.span * hill + self.r.range(-1.2, 1.2);
            if let Some((v, k)) = s.on { if let Some(q) = v.iter().rev().find(|q| q.at <= at - from + 1e-3) { let h = q.high(k); goal = h + 12.0 * ((s.mid + s.span * 0.4 - h) / 12.0).round(); } }
            let foot = c.near(goal.clamp(was - 9.0, was + 9.0));
            let (cell, way): (Vec<f32>, &[i32]) = match f { 'a' => (ra.clone(), &sa), 'A' => (ra.clone(), &sc), 'b' | 'B' => (rb.clone(), &sb), 'c' => (vec![s.bar * 0.75, -s.bar * 0.25], &[0]), _ => (vec![s.bar], &[0]) };
            let turn = if *f == 'B' { -1 } else { 1 };
            let (mut x, mut k) = (at, 0);
            for long in cell {
                if long > 0.0 {
                    let mut h = stepped(foot, way[k.min(way.len() - 1)] * turn, scale);
                    // (on the beat it belongs to the chord; and between two beats it gets out of the way of what the chord has that the scale has not)
                    if k == 0 || (x - x.round()).abs() < 1e-3 && long >= 0.45 { h = c.near(h); } else if !c.has(h) { for d in [-1.0, 1.0] { if c.has(h + d) && !in_scale(h + d, scale) { h += d; break; } } }
                    out.push((x, long, h));
                    was = h;
                }
                k += (long > 0.0) as usize;
                x += long.abs();
            }
        }
        out
    }
    /// Whatever has been spun, in somebody's hands. (`Sing::fits` and `lacks` have nothing to say here.)
    pub fn says(&mut self, on: On, hand: Hand, v: &[Said], o: Sing) {
        for (at, long, high) in v {
            let at = at + o.from;
            if at >= o.till - 1e-3 { continue; }
            if o.keeps < 1.0 && !self.r.chance(o.keeps) { continue; }
            let c = self.chord(at);
            let loud = o.loud * (1.0 + self.r.range(-0.08, 0.08)) * if at.fract().abs() < 1e-3 { 1.0 } else { 0.90 };
            self.voiced(on, hand, (at, long * o.held, high + o.up), loud, &c, &o);
        }
    }
    /// The chords, one after another.
    pub fn lays(&mut self, on: On, hand: Hand, o: Lay) {
        let mut at = o.from;
        while at < o.till - 1e-3 {
            let end = self.until(at).min(o.till);
            let c = self.chord(at);
            let v = c.laid(o.many, o.mid, o.wide);
            for (i, h) in v.iter().enumerate() {
                let x = at + o.strum * i as f32;
                let side = if o.many > 1 { o.about * (i as f32 / (o.many - 1) as f32 * 2.0 - 1.0) * if i % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
                let loud = o.loud * (1.0 + self.r.range(-0.06, 0.06));
                let n = self.one(on, hand, x, ((end - at) * o.held - o.strum * i as f32).max(0.05), *h, loud);
                (n.how, n.side) = (o.how, side);
            }
            at = end;
        }
    }
    /// The chords taken apart: `order` says which of the notes that [`Lay`] would lay comes when (`0` the lowest, `.` none), round and round.
    pub fn rolls(&mut self, on: On, hand: Hand, order: &str, unit: f32, o: Lay) {
        let v: Vec<Option<usize>> = order.chars().filter(|c| !c.is_whitespace() && *c != '|').map(|c| c.to_digit(10).map(|d| d as usize)).collect();
        let mut i = 0;
        let mut at = o.from;
        while at < o.till - 1e-3 {
            if let Some(k) = v[i % v.len()] {
                if let Some(h) = self.chord(at).laid(o.many, o.mid, o.wide).get(k).copied() {
                    let loud = o.loud * (1.0 + self.r.range(-0.10, 0.10)) * if (at * 1.0).fract().abs() < 1e-3 { 1.0 } else { 0.82 };
                    let side = o.about * (k as f32 / (o.many.max(2) - 1) as f32 * 2.0 - 1.0);
                    let n = self.one(on, hand, at, unit * o.held, h, loud);
                    (n.how, n.side) = (o.how, side);
                }
            }
            i += 1;
            at = o.from + i as f32 * unit;
        }
    }
    /// A rhythm: `X` with all one has, `x` as usual, `o` softly, `.` nothing. It is played over and over from `from` to `till`.
    pub fn beats(&mut self, on: On, hand: Hand, how: &str, o: Beat) {
        let v: Vec<f32> = how.chars().filter(|c| !c.is_whitespace() && *c != '|').map(|c| match c { 'X' => 1.35, 'x' => 1.0, 'o' => 0.5, _ => 0.0 }).collect();
        let mut i = 0;
        loop {
            let at = o.from + i as f32 * o.unit;
            if at >= o.till - 1e-3 { break; }
            let g = v[i % v.len()];
            if g > 0.0 {
                let loud = o.loud * g * (1.0 + self.r.range(-o.loose, o.loose));
                let side = (o.side + self.r.range(-o.about, o.about)).clamp(-1.0, 1.0);
                let n = self.one(on, hand, at, o.long, o.high, loud);
                (n.how, n.side) = (o.how, side);
            }
            i += 1;
        }
    }
    /// A bass: `b` what lies under the chord, `r` its root, `3` `5` `7` what it says, `8` the root an octave higher, `-` holds on, `.` a rest. Each sign lasts `unit` beats.
    pub fn walks(&mut self, on: On, hand: Hand, how: &str, o: Beat) {
        let v: Vec<char> = how.chars().filter(|c| !c.is_whitespace() && *c != '|').collect();
        let mut i = 0;
        loop {
            let at = o.from + i as f32 * o.unit;
            if at >= o.till - 1e-3 { break; }
            let c = self.chord(at);
            let sign = v[i % v.len()];
            let over = |n: usize| c.over().get(n).map(|x| c.root as f32 + *x as f32 % 12.0);
            let h = match sign { 'b' => Some(c.bass as f32), 'r' => Some(c.root as f32), '3' => over(1), '5' => over(2).or(over(1)), '7' => over(3).or(over(2)), '8' => Some(c.root as f32 + 12.0), _ => None };
            if let Some(h) = h {
                // (as long as nothing else is said)
                let mut long = o.unit;
                let mut j = i + 1;
                while v[j % v.len()] == '-' && o.from + (j as f32) * o.unit < o.till { long += o.unit; j += 1; }
                // (a bass does not leap about: it takes the nearer way)
                let h = if h > 7.5 && sign != '8' { h - 12.0 } else { h };
                let loud = o.loud * (1.0 + self.r.range(-o.loose, o.loose));
                let n = self.one(on, hand, at, long * o.long.clamp(0.1, 1.2), h + o.high, loud);
                (n.how, n.side) = (o.how, o.side);
            }
            i += 1;
        }
    }
    /// A line that nobody has written: on the beat a note of the chord, between two of them a step of the scale; it goes up as far as `span` and comes back, and has the same rhythm every other bar. `how` says
    /// how long its notes are, in halves of a beat: `2 1 1 | 3 1`.
    pub fn wanders(&mut self, on: On, hand: Hand, how: &str, mid: f32, span: f32, scale: &Scale, o: Sing) {
        let v: Vec<f32> = how.split_whitespace().filter_map(|w| w.parse::<f32>().ok()).map(|x| x * 0.5).collect();
        let (mut at, mut i, mut was) = (o.from, 0, mid);
        while at < o.till - 1e-3 {
            let long = v[i % v.len()];
            i += 1;
            let c = self.chord(at);
            let u = (at - o.from) / (o.till - o.from).max(1.0);
            // (up, and down again, a little beside the straight way)
            let goal = mid + span * (std::f32::consts::PI * u).sin() + self.r.range(-2.5, 2.5);
            let high = if (at * 2.0).fract().abs() < 1e-3 && long >= 0.5 {
                let mut n = c.near(was + (goal - was).clamp(-5.0, 5.0));
                if (n - was).abs() < 0.5 && self.r.chance(0.6) { n = c.near(was + if goal > was { 3.5 } else { -3.5 }); }
                n
            } else {
                let up = goal > was;
                (1..=3).map(|d| if up { was + d as f32 } else { was - d as f32 }).find(|n| scale.iter().any(|s| (*n as i32 - *s as i32).rem_euclid(12) == 0)).unwrap_or(was)
            };
            was = high;
            if long > 0.0 && !self.r.chance(1.0 - o.keeps) {
                let loud = o.loud * (1.0 + self.r.range(-0.08, 0.08));
                let n = self.one(on, hand, at, long * o.held, high + o.up, loud);
                (n.how, n.side) = (o.how, o.side);
            }
            at += long.max(0.05);
        }
    }
    /// Louder and softer: all that is on that layer, by how far along the page it stands: (beat, so many times as loud).
    pub fn grows(&mut self, on: On, v: &[(f32, f32)]) {
        for n in self.notes.iter_mut().filter(|n| n.on == on) {
            let k = v.iter().position(|q| q.0 > n.at).unwrap_or(v.len());
            n.loud *= if k == 0 { v[0].1 } else if k == v.len() { v[k - 1].1 } else { let (a, b) = (v[k - 1], v[k]); a.1 + (b.1 - a.1) * (n.at - a.0) / (b.0 - a.0).max(1e-3) };
        }
    }
    /// Nothing begins there, on any layer but those: everybody holds their breath.
    pub fn hush(&mut self, from: f32, till: f32, but: &[On]) {
        self.notes.retain(|n| !(n.at >= from - 1e-3 && n.at < till - 1e-3) || but.contains(&n.on));
        for n in self.notes.iter_mut().filter(|n| n.at < from && n.at + n.long > from && !but.contains(&n.on)) { n.long = (from - n.at).max(0.05); }
    }
}
