//! The music of the great works: made while it plays, a quarter of a bar at a time, out of a score that is written a phrase at a time, and round what is going on.
//!
//! The house has one clock (`pulse.rs` in `bloom_mill`), and the music goes by it. A **bar** is two beats, one swing of whoever hangs there; eight bars are a **phrase**; eight phrases a
//! **stroke**, in which both walls move once, and in the middle of it, on beat 64, the heads come off on the one wall and are set on on the other. That is the shape of everything here:
//! with the first phrase of a stroke the walls move, with the fifth the whole house sinks by a semitone, from what the current hums on to what the iron rings, and with the
//! next stroke it climbs back. Four strokes are the time between two taps of the furnace.
//!
//! * `tunes.rs`: the tunes, the chords, and how they are written;
//! * `page.rs`: the words in which a phrase is written;
//! * `halls.rs`: the frame of a stroke, and what all halls have in common; `left.rs`, `shops.rs`, `street.rs`: the score, hall by hall, and why each of them sounds as it does;
//! * `hands.rs`, `strands.rs`: the instruments, and what they are made of;
//! * `choir.rs`: whoever hangs there and sings;
//! * `place.rs`: which hall one is in; `keeps.rs`: how it stays on the beat of the house;
//! * here: [`Band`], who plays all that; [`Mood`], what it is told; [`Levels`], how loud each of its ten voices is just then.
//!
//! Nothing here knows the game. It is told where one is, what comes down when, who hangs near, who is after one; and hands over ten strips of tape for each half beat, and one for each
//! of the four who sing nearest.

pub mod choir;
pub mod halls;
pub mod hands;
pub mod keeps;
pub mod left;
pub mod page;
pub mod place;
pub mod shops;
pub mod strands;
pub mod street;
pub mod tuned;
pub mod tunes;

use choir::{Choir, Singer};
use halls::Hall;
use hands::{Hand, Play};
use page::{Note, On, Page, Which, LAYERS, PAGE};
use strands::{Strand, RATE};
use tunes::Chord;

/// `Do`, in turns a second: what the current hums in a house that beats at 1.165 seconds, and what the iron of every town works rings in.
pub const DO: f32 = 94.4;
/// A beat as long as nobody has been at the wheel, in thousandths of a second.
pub const LONG: u32 = 1165;
/// Half a beat: so much is made at a time.
pub const HALF: f32 = 0.5;
/// So many of those who sing are heard from where they are.
pub const MOUTHS: usize = 4;

/// Something comes down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// on which beat, as the house counts them
    pub at: f64,
    /// 0 a tap .. 1 the great press
    pub heavy: f32,
    /// 0 at the other end of the hall .. 1 beside one
    pub near: f32,
}
/// Something has happened that has to be heard once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Has {
    /// it is over with somebody (out of whose seed)
    Ended(u64),
    /// somebody has got out
    Out(u64),
    /// the shift changes
    Hooter,
    /// somebody has pulled the red one; and let go of it again
    Stopped,
    Goes,
    /// something has been sold out of the window: the bell under the roof
    Bought,
    /// it strikes four: whatever has not been sold walks back
    Four,
    /// something that was made of somebody is handed over: the last of eight notes
    Fetched(u64),
    /// somebody who hangs there has said one of the verses that everybody knows (`tunes::VERSES`): so they sing it
    Sings(u64, u8),
}
/// Somebody one knows is on the Line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yours {
    pub seed: u64,
    /// 0 far off .. 1 before one
    pub near: f32,
    /// seconds until the next thing is done to them
    pub next: f32,
}

/// What is going on, as far as the music has to know it.
#[derive(Clone, Debug)]
pub struct Mood {
    /// where one is
    pub hall: Hall,
    /// 0 in the street .. 1 on the lowest floor; and for whoever is outside, how many metres it is to the house
    pub deep: f32,
    pub far: f32,
    /// how much of the works is running; and how loud whatever is beside one is, 0 .. 1
    pub runs: f32,
    pub noise: f32,
    /// how sure those who look for one are, 0 .. 1; and whether somebody is after one already
    pub seen: f32,
    pub hunted: f32,
    /// seconds for which there has been nobody near who is awake
    pub alone: f32,
    /// 0 day .. 1 the middle of the night
    pub night: f32,
    /// one hangs on a hook oneself
    pub hook: bool,
    /// it is the works of an ordinary town (`Band::of_a_town`)
    pub town: bool,
    /// the walls of the house go (somebody at the levers can see to it that they do not: then there is a hole in the piece where they would be heard)
    pub walls: bool,
    /// the floor one is on stands still; the staff has its dinner
    pub still: bool,
    pub dinner: bool,
    /// how long a beat is, in thousandths of a second
    pub beat: u32,
    /// whoever beats time for the house has been taken off their screw: a motor does it, everything is a little beside the beat, and the band looks for it
    pub lame: bool,
    /// something comes down within the next few seconds
    pub blows: Vec<Blow>,
    /// from which beat to which something near one has notes of its own (a harp is being tuned, somebody is called by their eight): the band leaves it those
    pub rooms: Vec<(f64, f64)>,
    /// who hangs near, or rides past
    pub hangs: Vec<Singer>,
    pub yours: Option<Yours>,
    /// what has happened, each with a number of its own that only ever grows
    pub has: Vec<(u64, Has)>,
}
impl Default for Mood {
    fn default() -> Mood {
        Mood { hall: Hall::Nave, deep: 0.5, far: 0.0, runs: 1.0, noise: 0.0, seen: 0.0, hunted: 0.0, alone: 0.0, night: 0.0, hook: false, town: false, walls: true, still: false, dinner: false, beat: LONG, lame: false, blows: vec![], rooms: vec![], hangs: vec![], yours: None, has: vec![] }
    }
}

/// How the music goes on: what is played for somebody who is left in peace, and for somebody who is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Calm,
    Watched,
    Hunted,
}

/// A piece of tape for two ears.
pub type Tape = Vec<[f32; 2]>;
/// Half a beat of music.
pub struct Half {
    /// one strip for each of the ten voices; nothing, where nothing sounds
    pub strips: [Option<Tape>; LAYERS],
    /// and one for each of those who sing nearest: who, and what
    pub mouths: [Option<(u64, Vec<f32>)>; MOUTHS],
    /// how many values each of them has
    pub long: usize,
    /// the chord that stands just now, and by how many semitones all of it has been shifted: for whatever else is to ring in tune
    pub chord: Chord,
    pub key: f32,
}

/// Something that sounds.
struct Sounding {
    on: On,
    /// so many values until it begins
    wait: usize,
    strands: Vec<Strand>,
    /// until which half beat it was meant to last
    till: u64,
    /// it can be led to another note
    leads: bool,
    hz: f32,
}

/// A phrase as somebody has written it, and for whom.
struct Written {
    n: u64,
    hall: Hall,
    state: State,
    yours: Option<(u64, u8)>,
    page: Page,
}

/// One's own heart, beside the great one: as much quicker as one is afraid. As one grows calm it comes nearer and nearer to the other, until the two of them are one, and nobody hears that there were two.
#[derive(Clone, Copy, Debug, Default)]
struct Own {
    /// how often it has beaten, against how often the house has
    at: f64,
    fear: f32,
}
impl Own {
    /// Half a beat goes by. If it beats in that time: how many beats from its beginning, and how hard.
    fn goes(&mut self, half: u64, mood: &Mood) -> Option<(f32, f32)> {
        const STEPS: usize = 24;
        let to = if mood.hunted > 0.5 { 1.0 } else { 0.8 * mood.seen.clamp(0.0, 1.0) };
        // (one is afraid at once, and calm after a minute)
        self.fear += (to - self.fear) * if to > self.fear { 0.35 } else { 0.035 };
        let from = half as f64 * HALF as f64;
        if self.fear < 0.04 { self.at = from + HALF as f64; return None; }
        let mut beats = None;
        for i in 0..STEPS {
            let off = i as f64 / STEPS as f64 * HALF as f64;
            // (each of the two pulls at the other, and the less one is afraid the more)
            let apart = (self.at - from - off) * std::f64::consts::TAU;
            let quick = 1.0 + 0.85 * self.fear as f64 - 0.30 * (1.0 - self.fear as f64 / 0.4).max(0.0) * apart.sin();
            let was = self.at.floor();
            self.at += quick * HALF as f64 / STEPS as f64;
            if self.at.floor() > was && beats.is_none() { beats = Some((off as f32, 0.24 + 0.46 * self.fear)); }
        }
        beats
    }
}

/// The band of one house.
pub struct Band {
    house: u8,
    seed: u64,
    town: bool,
    hall: Hall,
    state: State,
    pages: Vec<Written>,
    plays: Vec<Sounding>,
    choir: Choir,
    /// by how much all of it has been shifted: the house's own semitone, and what somebody at the wheel has done to it, after which the voices are only led bit by bit
    key: f32,
    leans: f32,
    own: Own,
    /// somebody sings with words: as much as whoever else has a tune leaves it to them, a moment ago and now
    yields: (f32, f32),
    heard: u64,
    began: bool,
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Band {
    /// Of a great house: 0 the municipal one, 1 the black one.
    pub fn new(house: u8, seed: u64) -> Band {
        Band { house, seed, town: false, hall: Hall::Nave, state: State::Calm, pages: vec![], plays: vec![], choir: Choir::new(seed), key: 0.0, leans: 0.0, own: Own::default(), yields: (0.0, 0.0), heard: 0, began: false, left: vec![], right: vec![] }
    }
    /// Of the works of an ordinary town, where no walls move: the same halls, and nothing in them of a stroke, and the house stays where it is.
    pub fn of_a_town(house: u8, seed: u64) -> Band {
        Band { town: true, ..Band::new(house, seed) }
    }
    /// The phrase `n` as it is written for whoever is there, in that state.
    pub fn page(&self, n: u64, hall: Hall, state: State, yours: Option<(u64, u8)>) -> Page {
        let mut p = halls::write(Which { n, house: self.house, seed: self.seed, town: self.town }, hall, state, yours);
        p.notes.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.on.cmp(&b.on)).then(a.high.total_cmp(&b.high)));
        p
    }
    fn written(&mut self, n: u64, yours: Option<(u64, u8)>) -> usize {
        let (hall, state) = (self.hall, self.state);
        if let Some(i) = self.pages.iter().position(|w| w.n == n && w.hall == hall && w.state == state && w.yours == yours) { return i; }
        let page = self.page(n, hall, state, yours);
        self.pages.retain(|w| w.n + 1 >= n && (w.n != n || w.hall != hall || w.state != state));
        if self.pages.len() > 3 { self.pages.remove(0); }
        self.pages.push(Written { n, hall, state, yours, page });
        self.pages.len() - 1
    }
    /// Which of the ten sounds just now.
    pub fn sounds(&self) -> [bool; LAYERS] {
        let mut v = [false; LAYERS];
        for s in &self.plays { v[s.on as usize] = true; }
        v[On::Choir as usize] |= self.choir.sings();
        v
    }

    /// The half beat of that number, as the house counts them: twice the number of the beat, or one more.
    pub fn goes(&mut self, half: u64, mood: &Mood) -> Half {
        let long = (mood.beat as f32 * RATE / 2000.0) as usize;
        let secs = mood.beat as f32 / 1000.0;
        let (n, at) = (half / 32, (half % 32) as f32 * HALF);
        // ---- where one is, and how it stands with one: a new hall comes in with the bar, whoever is hunted hears it at once
        let state = if mood.hunted > 0.5 { State::Hunted } else if mood.seen > 0.45 || self.state == State::Watched && mood.seen > 0.2 { State::Watched } else { State::Calm };
        let bar = half % 4 == 0;
        let turns = !self.began || bar && (mood.hall != self.hall || state != self.state) || half % 2 == 0 && state == State::Hunted && self.state != State::Hunted;
        if turns {
            if self.began {
                // (what was meant to last a good while longer makes room for the others)
                for s in self.plays.iter_mut().filter(|s| s.till > half + 2 && s.on != On::Ground) { s.strands.iter_mut().for_each(|q| q.fades(if state == State::Hunted { 0.35 } else { 1.6 })); }
            }
            (self.hall, self.state) = (mood.hall, state);
        }
        let yours = mood.yours.map(|y| (y.seed, if y.next < 12.0 { 3 } else if y.next < 40.0 { 2 } else { 1 }));
        // ---- the house sinks by a semitone in the middle of every stroke, and climbs back with the next; and whoever is at the wheel moves whatever turns at once, and the voices after a while
        let key = if halls::sinks(mood.hall) && !self.town && n % 8 >= 4 { -1.0 } else { 0.0 };
        let lean = 12.0 * (LONG as f32 / mood.beat as f32).log2();
        let was = self.key + self.leans;
        if (lean - self.leans).abs() > 0.01 { self.leans += (lean - self.leans).clamp(-0.06, 0.06); }
        if bar || !self.began { self.key = key; }
        if (self.key + self.leans - was).abs() > 0.02 {
            let k = 2f32.powf((self.key + self.leans - was) / 12.0);
            for s in self.plays.iter_mut().filter(|s| s.leads) { s.hz *= k; let hz = s.hz; s.strands.iter_mut().for_each(|q| q.goes_to(hz, 1.1)); }
        }
        // ---- what is written for this half beat
        let i = self.written(n, yours);
        let mut v: Vec<(Note, f32)> = vec![];
        for q in &self.pages[i].page.notes {
            if q.at >= at - 1e-3 && q.at < at + HALF - 1e-3 { v.push((*q, q.at - at)); }
            // (whoever comes in in the middle hears what is being held already)
            else if turns && q.at < at && q.at + q.long > at + 1.5 { v.push((Note { long: q.at + q.long - at, loud: q.loud * 0.8, ..*q }, 0.0)); }
        }
        let chord = self.pages[i].page.chord(at);
        if at >= PAGE - 2.0 {
            let j = self.written(n + 1, yours);
            v.extend(self.pages[j].page.notes.iter().filter(|q| q.at < 0.0 && q.at + PAGE >= at - 1e-3 && q.at + PAGE < at + HALF - 1e-3).map(|q| (*q, q.at + PAGE - at)));
        }
        self.began = true;
        for (q, off) in v {
            // (what goes by itself has to make way for a note that somebody means)
            let now = half as f64 * HALF as f64 + off as f64;
            if matches!(q.on, On::Box | On::Points) && mood.rooms.iter().any(|r| now >= r.0 && now < r.1) { continue; }
            let off = if mood.lame { off + (crate::rng::hash01(self.seed, &[half as i64, (q.at * 960.0) as i64, q.on as i64]) - 0.35) * 0.14 } else { off };
            self.starts(&q, off.max(0.0), half, secs, chord);
        }
        // ---- what comes down is met
        let from = half as f64 * HALF as f64;
        for b in mood.blows.iter().filter(|b| b.at >= from && b.at < from + HALF as f64) { self.meets(b, (b.at - from) as f32, half, secs, chord); }
        // ---- one's own heart (whoever runs has no time to hear it: in a hunt it is written)
        if let Some((off, hard)) = self.own.goes(half, mood).filter(|_| self.state != State::Hunted) {
            for (at, high, k) in [(off, 9.0, 1.0), (off + 0.19, 7.0, 0.6)] { self.starts(&Note { on: On::Heart, hand: Hand::Heart, at: 0.0, long: 0.3, high, to: high, loud: hard * k, side: 0.0, how: 0.3 }, at, half, secs, chord); }
        }
        // ---- what has happened
        for (no, h) in &mood.has {
            if *no <= self.heard { continue; }
            self.heard = *no;
            for q in halls::happens(*h, chord, self.house == 1) { self.starts(&q, q.at.clamp(0.0, 8.0), half, secs, chord); }
            match h { Has::Ended(who) => self.choir.loses(*who, half), Has::Sings(who, verse) => self.choir.asks(*who, *verse, half), _ => {} }
        }
        // ---- and all of it on to the tape
        self.yields = (self.yields.1, (self.yields.1 + if self.choir.words() { 0.4 } else { -0.2 }).clamp(0.0, 1.0));
        let mut out = Half { strips: Default::default(), mouths: Default::default(), long, chord, key: self.key + self.leans };
        self.tapes(long, &mut out);
        self.choir.sings_on(half, long, secs, chord, self.key + self.leans, mood, &mut out);
        out
    }
    /// Nobody plays any more: what still sounds dies away. (For whoever has to wait for the next bar, or has gone.)
    pub fn rests(&mut self, half: u64, long: usize) -> Half {
        self.plays.retain(|s| s.wait == 0);
        for s in &mut self.plays { s.strands.iter_mut().for_each(|q| q.fades(0.25)); }
        let chord = self.pages.last().map_or_else(|| tunes::chords(tunes::ground::HUM)[0].1, |w| w.page.chord(0.0));
        let mut out = Half { strips: Default::default(), mouths: Default::default(), long, chord, key: self.key + self.leans };
        self.tapes(long, &mut out);
        self.choir.sings_on(half, long, 1.165, chord, self.key + self.leans, &Mood { hunted: 1.0, ..Mood::default() }, &mut out);
        // (and where it goes on somebody has to come in with whatever is being held there)
        self.began = false;
        out
    }
    /// All that sounds, on to the tapes, each on its own.
    fn tapes(&mut self, long: usize, out: &mut Half) {
        for on in page::ALL {
            if !self.plays.iter().any(|s| s.on == on) { continue; }
            self.left.clear();
            self.left.resize(long, 0.0);
            self.right.clear();
            self.right.resize(long, 0.0);
            for s in self.plays.iter_mut().filter(|s| s.on == on) {
                if s.wait >= long { s.wait -= long; continue; }
                let w = std::mem::take(&mut s.wait);
                let (l, r) = (&mut self.left[w..], &mut self.right[w..]);
                s.strands.retain_mut(|q| q.run(l, r));
            }
            self.plays.retain(|s| s.wait > 0 || !s.strands.is_empty());
            // (what is too much for a tape is bent, and not cut)
            let bent = |x: f32| { let y = x.abs(); if y <= 0.5 { x } else { x.signum() * (0.5 + 0.42 * ((y - 0.5) / 0.42).tanh()) } };
            let less = match on { On::Box => 0.65, On::Points => 0.5, On::Horn => 0.6, On::Pipes => 0.35, On::Bow => 0.25, _ => 0.0 };
            let (g, to) = (1.0 - less * self.yields.0, less * (self.yields.0 - self.yields.1) / long.max(1) as f32);
            out.strips[on as usize] = Some(self.left.iter().zip(&self.right).enumerate().map(|(i, (l, r))| { let g = g + to * i as f32; [bent(*l) * g, bent(*r) * g] }).collect());
        }
    }
    fn starts(&mut self, q: &Note, off: f32, half: u64, secs: f32, chord: Chord) {
        // (whatever turns or beats goes with the wheel; and a machine is on the beat, but whoever has breath in them or a bow is not so exact)
        let turns = halls::turns(q.hand);
        let lean = if turns { 0.0 } else { self.leans };
        let beat_lean = if turns { 12.0 * (LONG as f32 / (secs * 1000.0)).log2() } else { lean };
        let seed = crate::rng::hash(self.seed, &[half as i64, (q.at * 960.0) as i64, q.high as i64 * 131 + q.hand as i64, q.on as i64]);
        let leads = halls::holds(q.hand);
        let pure = |st: f32| if leads { halls::pure(chord, st) } else { 0.0 };
        let hz = |st: f32| DO * 2f32.powf((st + pure(st) + self.key + beat_lean) / 12.0);
        let late = if leads { (seed % 97) as f32 / 97.0 * 0.018 } else { 0.0 };
        let p = Play { hz: hz(q.high), to: if q.to == q.high { hz(q.high) } else { hz(q.to) }, secs: q.long * secs, loud: q.loud, side: q.side, how: q.how, seed };
        self.plays.push(Sounding { on: q.on, wait: ((off * secs + late) * RATE) as usize, strands: hands::strands(q.hand, &p), till: half + (q.long / HALF) as u64, leads, hz: p.hz });
    }
    /// Something heavy falls: the band has known it, and falls with it. (It is not louder than the machine: it is the note the machine has not got.)
    fn meets(&mut self, b: &Blow, off: f32, half: u64, secs: f32, chord: Chord) {
        let g = b.heavy * (0.25 + 0.75 * b.near);
        if g < 0.12 || self.hall == Hall::Street { return; }
        let low = chord.bass as f32 - if chord.bass > 6 { 12.0 } else { 0.0 };
        let black = self.house == 1;
        let q = |on, hand, long, high, loud, how| Note { on, hand, at: 0.0, long, high, to: high, loud, side: 0.0, how };
        self.starts(&q(On::Drums, if black { Hand::Hide } else { Hand::Boiler }, 1.0, low - if black { 4.0 } else { 7.0 }, 0.75 * g, 0.6), off, half, secs, chord);
        self.starts(&q(On::Iron, Hand::Iron, 2.0, low + 12.0, 0.45 * g, 0.7), off, half, secs, chord);
        if g > 0.5 {
            self.starts(&q(On::Horn, if black { Hand::Conch } else { Hand::Brass }, 1.6, low, 0.50 * g, 0.5), off, half, secs, chord);
            self.starts(&q(On::Pipes, if black { Hand::Gong } else { Hand::Reed }, 2.0, chord.near(low + 7.0), 0.30 * g, 0.5), off, half, secs, chord);
        }
    }
}

/// How loud each of the ten voices is: they come up at once and go away slowly, and all of them hold their breath where that is written.
#[derive(Clone, Debug)]
pub struct Levels {
    pub now: [f32; LAYERS],
    pub breath: f32,
}
impl Default for Levels {
    fn default() -> Levels {
        Levels { now: [0.0; LAYERS], breath: 1.0 }
    }
}
impl Levels {
    /// So many seconds have gone by, it is that beat now, and that is how things stand. What it says is what each voice has to be multiplied by.
    pub fn goes(&mut self, dt: f32, beat: f64, mood: &Mood) -> [f32; LAYERS] {
        let to = halls::mix(mood);
        for (v, t) in self.now.iter_mut().zip(to) {
            // (what comes comes within half a second, what goes takes ten)
            let k = if t > *v { dt / 0.45 } else { dt / 7.0 };
            *v += (t - *v).clamp(-k, k);
        }
        // ---- a whole beat of nothing before the greatest of all blows, and after the walls have moved
        let waits = mood.blows.iter().any(|b| b.heavy * b.near > 0.72 && beat >= b.at - 1.0 && beat < b.at - 0.02);
        let into = beat.rem_euclid(128.0);
        let hole = !mood.walls && !mood.town && if mood.hall.open() { into < 14.94 } else { (13.9..14.94).contains(&into) };
        let to = if mood.still { 0.12 } else if hole || waits || !mood.town && halls::silence(mood.hall, beat) { 0.10 } else { 1.0 };
        // (where somebody has pulled the red one one hears it run down first)
        let k = if to >= self.breath { dt / 0.05 } else if mood.still { dt / 3.5 } else { dt / 0.16 };
        self.breath += (to - self.breath).clamp(-k, k);
        self.now.map(|v| v * self.breath)
    }
}

#[cfg(test)]
mod tests;
