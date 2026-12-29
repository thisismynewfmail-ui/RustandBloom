//! One clock for a whole house. Whatever is heavy there strikes on its beat; points change on it, walls move on it, lamps breathe with it, and the music is written to it.
//!
//! A [`Pulse`] says which beat it is at any moment of the house's own time ([`Ms`], thousandths of a second since it was set going), and when the next one falls. As long as
//! nobody has been at the wheel in the control room a beat lasts [`LONG`]: half a swing of whoever hangs in a frame. Everything larger is so many beats ([`gear`]), counted from the
//! first beat there ever was, so that whoever asks for the next phrase or the next stroke gets the same answer wherever they stand.
//!
//! How to go by it:
//! * *What time is it?* [`Pulse::at`]. Never `now % beat`: whoever reckons like that has a beat too many or too few after every turn of the wheel.
//! * *A station is free.* Its job begins on [`Pulse::next`], and is drawn out by [`Pulse::slow`] instead of by whatever number one would like. Then all that was written to
//!   [`score::BEAT`] strikes on the beat of the house, or goes three against two, which is what a hall full of machines sounds like.
//! * *A whole row moves, points change, a wheel goes on by a hook.* [`Pulse::next_of`], with the gear.
//! * *A new score.* Whatever comes down in it comes down at [`on_beat`]; `mill check` counts them ([`kept`]).
//! * *Something was made for 1.1 seconds and goes round* (a heart, a pump). It is played at [`Pulse::pace`].
//! * *Somebody turns the wheel.* [`Pulse::turn`] says from when on it holds: from the next beat. At that moment, and not before, the jobs that have begun are drawn out anew:
//!   their `slow` and what they have done of it times [`Pulse::longer`].

use crate::flow::Ms;
use crate::score::{self, Cue, What};
use serde::{Deserialize, Serialize};

/// A beat, in thousandths of a second, as long as nobody has been at the wheel. Four quarters to a bar of two beats: a hundred and three of them a minute.
pub const LONG: u32 = 1165;
/// How far the wheel goes, from the one end to the other.
pub const WHEEL: [u32; 2] = [900, 1400];

/// What is so many beats long.
pub mod gear {
    /// one swing of whoever hangs there: the great wheels go on by a hook
    pub const BAR: u32 = 2;
    /// a cup of the river goes by; a great press falls
    pub const CUP: u32 = 4;
    /// a storey, for whatever climbs or sinks
    pub const STOREY: u32 = 8;
    /// eight bars: points change, the balance has nodded once
    pub const PHRASE: u32 = 16;
    /// the walls move, and everything on them goes on by a box: at its plain length, and where something ordered is on the road
    pub const STROKE: u32 = 128;
    pub const HURRIED: u32 = 96;
    /// so many beats into a stroke of plain length the heads come off on the one wall, and are set on, or go across, on the other
    pub const HINGE: u32 = 64;
    /// the furnace is tapped
    pub const TAP: u32 = 512;
}

/// The clock of a house. It is saved with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pulse {
    /// at this moment falls the beat of that number; from there on they are `beat` apart, and before it `was`
    zero: Ms,
    count: u64,
    beat: u32,
    was: u32,
}
impl Default for Pulse {
    fn default() -> Pulse {
        Pulse { zero: 0, count: 0, beat: LONG, was: LONG }
    }
}
impl Pulse {
    /// One that beats like that from the beginning.
    pub fn new(beat: u32) -> Pulse {
        let beat = beat.clamp(WHEEL[0], WHEEL[1]);
        Pulse { beat, was: beat, ..Pulse::default() }
    }
    /// How long a beat lasts as the wheel stands, in thousandths of a second.
    pub fn beat(&self) -> u32 {
        self.beat
    }
    /// How many beats have gone by since the house was set going, to a hair. A whole number: this is the beat itself.
    pub fn at(&self, now: Ms) -> f64 {
        self.at_ms(now as f64)
    }
    /// The same for whoever goes by a clock in seconds, between two of the house's own steps: a picture, a lamp, the music.
    pub fn at_secs(&self, now: f64) -> f64 {
        self.at_ms(now * 1000.0)
    }
    fn at_ms(&self, now: f64) -> f64 {
        let off = now - self.zero as f64;
        self.count as f64 + off / if off < 0.0 { self.was } else { self.beat } as f64
    }
    /// Which beat has fallen last, and how long ago.
    pub fn last(&self, now: Ms) -> (u64, Ms) {
        if now >= self.zero {
            let off = now - self.zero;
            (self.count + off / self.beat as Ms, off % self.beat as Ms)
        } else {
            let n = (self.zero - now).div_ceil(self.was as Ms).min(self.count);
            (self.count - n, now.saturating_sub(self.when(self.count - n)))
        }
    }
    /// When the beat of that number falls. (Of those long gone it says when they would have fallen, had the wheel always stood as it stood last.)
    pub fn when(&self, n: u64) -> Ms {
        if n >= self.count { self.zero + (n - self.count) * self.beat as Ms } else { self.zero.saturating_sub((self.count - n) * self.was as Ms) }
    }
    /// When the next beat falls: now, if this is one.
    pub fn next(&self, now: Ms) -> Ms {
        self.next_of(now, 1)
    }
    /// When the next of those falls that a gear of so many beats begins anew on ([`gear`]): now, if this is one.
    pub fn next_of(&self, now: Ms, gear: u32) -> Ms {
        let (n, ago) = self.last(now);
        let n = if ago > 0 { n + 1 } else { n };
        self.when(n.next_multiple_of(gear.max(1) as u64))
    }
    /// How often a gear has gone round, and how many beats of this round are over.
    pub fn round(&self, now: Ms, gear: u32) -> (u64, f64) {
        let (at, g) = (self.at(now).max(0.0), gear.max(1) as f64);
        ((at / g) as u64, at % g)
    }
    /// The wheel is turned, now, until a beat is so long. It holds from the next beat on, which is when it says: whatever has begun is drawn out anew at that moment ([`Pulse::longer`]).
    pub fn turn(&mut self, now: Ms, beat: u32) -> Ms {
        let beat = beat.clamp(WHEEL[0], WHEEL[1]);
        // (twice within one beat: what was meant first has not come to pass yet)
        if now >= self.zero {
            let (n, ago) = self.last(now);
            let n = if ago > 0 { n + 1 } else { n };
            (self.zero, self.count, self.was) = (self.when(n), n, self.beat);
        }
        self.beat = beat;
        self.zero
    }
    /// So much longer everything takes since the wheel was turned last.
    pub fn longer(&self) -> f64 {
        self.beat as f64 / self.was as f64
    }
    /// How fast something has to be played that was made to the beat of the scores, so that it keeps step.
    pub fn pace(&self) -> f32 {
        score::BEAT * 1000.0 / self.beat as f32
    }
    /// By how much a job is drawn out that one would like to take `like` times as long as it was written: so that it keeps step with the house. What was on a beat of the score falls on
    /// a beat, or three of them on two, two on three, three on four, four on three.
    pub fn slow(&self, like: f32) -> f32 {
        let far = |r: f32| (r / like.max(0.05)).ln().abs();
        let r = STEPS.into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(1.0);
        r * self.beat as f32 / (score::BEAT * 1000.0)
    }
}
/// So many beats of the house one beat of a score may last.
pub const STEPS: [f32; 7] = [2.0 / 3.0, 3.0 / 4.0, 1.0, 4.0 / 3.0, 3.0 / 2.0, 2.0, 3.0];

/// For whoever writes a score: the first beat that is not before `t`, in the score's own seconds. (A blow that is a hair late is meant to be on it.)
pub fn on_beat(t: f32) -> f32 {
    on(t, 1.0)
}
/// The same, by halves, quarters or whatever part of a beat, or by several of them.
pub fn on(t: f32, part: f32) -> f32 {
    let b = score::BEAT * part.max(0.05);
    ((t - 0.02) / b).ceil().max(0.0) * b
}
/// The makes that have been written for the great houses, by their ids. `mill check` holds them to the beat; those of the towns were written before there was one.
pub const GREAT: &[&str] = &[
    "clasp", "usher", "crossing", "fitting", "husk", "last", "rasp", "harp", "saddler", "parlour", "round", "proof", "graver", "pickup", "regulator", "tower", "stand", "old", "hat", "points", "two", "control", "matron",
    "tuner", "tailor",
];
/// What comes down so heavily that one waits for it. (Whoever gives a new machine a heavy sound of its own writes it down here as well.)
const HEAVY: &[&str] = &[
    "press", "press_home", "stroke", "ram", "bitebig", "hammer", "blow", "anvil", "roll", "stamp", "stampdown", "platen", "blade", "ram4", "door_steel", "gate", "clang", "cube_drop", "dropload", "drop", "bars",
<<<<<<< /tmp/claude-0/s/988394540130/scratchpad/mill/bench/next/pulse.rs
    "trial", "heart", "clamp", "rivet", "crack", "strike", "breaker_on", "breaker_off", "jaw", "toggle", "hook_home", "pinned",
=======
    "trial", "heart", "clamp", "rivet", "crack", "strike", "breaker_on", "breaker_off", "jaw", "toggle", "hook_home", "monday", "tuesday",
>>>>>>> /tmp/claude-0/s/988394540130/scratchpad/copy/bench/rust/crates/bloom_mill/src/pulse.rs
];
/// How many heavy sounds there are in a score (its cues), and how many of them fall on a beat of it or half way between two.
pub fn kept(cues: &[Cue]) -> (usize, usize) {
    let mut v: Vec<f32> = cues.iter().filter(|c| matches!(c.what, What::Sound(n, _, loud, _) if loud >= 0.5 && n.strip_prefix("arm.mill.").is_some_and(|n| HEAVY.contains(&n)))).map(|c| c.t).collect();
    // (what falls in one blow is one blow)
    v.dedup_by(|b, a| *b - *a < 0.05);
    let on = v.iter().filter(|t| { let u = **t / (score::BEAT * 0.5); (u - u.round()).abs() * score::BEAT * 0.5 <= 0.06 }).count();
    (v.len(), on)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;

    /// Whatever anybody does with the wheel: no beat is lost and none is told twice, they are as far apart as it says, and a clock in seconds agrees with one in thousandths.
    #[test]
    fn no_beat_is_lost_when_somebody_turns_the_wheel() {
        let mut d = Dice::new(11);
        let (mut p, mut now) = (Pulse::default(), 0);
        let (mut n, mut last) = (0u64, 0);
        for _ in 0..4000 {
            let next = p.next(now + 1);
            let step = 1 + d.below(700) as Ms;
            if d.chance(0.15) {
                let b = WHEEL[0] + d.below((WHEEL[1] - WHEEL[0]) as usize) as u32;
                let from = p.turn(now, b);
                assert!(from >= now && from - now < WHEEL[1] as Ms && p.beat() == b, "it holds from {from}, and it is {now}");
                assert_eq!(p.at(from).fract(), 0.0);
                assert_eq!(p.next(now + 1), if from == now { now + b as Ms } else { next }, "the beat that one was waiting for comes when it was to come");
            }
            let next = p.next(now + 1);
            now += step;
            if now < next { continue; }
            // ---- a beat has fallen meanwhile
            assert!((next - last) as u32 >= WHEEL[0] && (next - last) as u32 <= WHEEL[1] || n == 0, "{} after the last", next - last);
            n += 1;
            assert_eq!(p.at(next), n as f64, "at {next}");
            assert_eq!(p.when(n), next);
            last = next;
            let (k, ago) = p.last(now);
            assert_eq!((k, ago), (n, now - next));
            assert!((p.at(now) - (n as f64 + ago as f64 / p.beat() as f64)).abs() < 1e-9 && (p.at_secs(now as f64 / 1000.0) - p.at(now)).abs() < 1e-6);
        }
        assert!(n > 1000);
    }
    /// Turned to and fro within one beat it is as if it had been turned once.
    #[test]
    fn whoever_cannot_make_up_their_mind_turns_it_once() {
        let mut p = Pulse::default();
        let from = p.turn(5_000, 900);
        assert_eq!(from, 5 * 1165);
        assert_eq!(p.turn(5_300, 1300), from);
        assert_eq!((p.when(5), p.when(6), p.when(4)), (from, from + 1300, from - 1165));
        assert!((p.longer() - 1300.0 / 1165.0).abs() < 1e-9);
        // (and before it holds everything still goes as it went)
        assert!((p.at(5_300) - 5_300.0 / 1165.0).abs() < 1e-9);
    }
    /// Bars, phrases and strokes begin on the same beats for everybody, and every larger gear begins on one of the smaller ones.
    #[test]
    fn every_large_gear_begins_with_all_the_small_ones() {
        let mut p = Pulse::default();
        p.turn(40_000, 1000);
        for now in (0..900_000).step_by(1777) {
            let mut was = now;
            for g in [1, gear::BAR, gear::CUP, gear::STOREY, gear::PHRASE, gear::HINGE, gear::STROKE, gear::TAP] {
                let t = p.next_of(now, g);
                assert!(t >= was && p.at(t) % g as f64 == 0.0, "{g} at {now}: {t}");
                assert_eq!(p.next_of(t, g), t);
                assert_eq!(p.round(t, g).1, 0.0);
                was = t;
            }
        }
        assert_eq!(gear::HURRIED % gear::PHRASE, 0);
    }
    /// However long one would like a job to take: what was written to the beat falls on the beat again, every time or every second or third.
    #[test]
    fn a_job_that_is_drawn_out_keeps_step() {
        for beat in [900, LONG, 1400] {
            let p = Pulse::new(beat);
            assert_eq!(p.slow(1.0), beat as f32 / 1100.0);
            for i in 0..60 {
                let like = 0.5 + i as f32 * 0.05;
                let slow = p.slow(like);
                // (as near as one can get to it by such steps)
                let r = slow * 1100.0 / beat as f32;
                assert!((r / like).ln().abs() < 0.30, "{like}: {r}");
                let on: Vec<usize> = (1..=12).filter(|k| { let ms = (*k as f64 * score::BEAT as f64 * slow as f64 * 1000.0).round(); let b = ms / beat as f64; (b - b.round()).abs() * (beat as f64) < 1.5 }).collect();
                assert!(on.len() >= 3 && on.contains(&12), "{like} at {beat}: only {on:?} fall on it");
            }
        }
    }
    /// The heart was made for one and a tenth.
    #[test]
    fn what_goes_round_is_let_in_at_the_pace_of_the_house() {
        assert!((Pulse::default().pace() - 1.1 / 1.165).abs() < 1e-6);
        // (a semitone lower, to half a hundredth of one: so whatever hums at a hundred lies on the iron)
        assert!((12.0 * Pulse::default().pace().log2() + 1.0).abs() < 0.01);
    }
    #[test]
    fn a_blow_that_is_meant_for_the_beat_falls_on_it() {
        assert_eq!(on_beat(0.0), 0.0);
        assert_eq!(on_beat(0.3), score::BEAT);
        assert!((on_beat(2.0 * score::BEAT + 0.01) - 2.0 * score::BEAT).abs() < 1e-5);
        assert!((on(1.2, 0.5) - 1.5 * score::BEAT).abs() < 1e-5);
        // (a tap is not heavy; what comes in one blow is one; and one of them falls beside the beat)
        let says = |t: f32, n: &'static str| Cue { t, what: What::Sound(n, crate::rig::Spot::at([0.0; 3]), 1.0, 1.0) };
        let mut v: Vec<Cue> = [1.1, 2.2, 2.75, 3.6, 3.61].iter().map(|t| says(*t, "arm.mill.press_home")).collect();
        v.push(says(4.0, "arm.mill.tap"));
        assert_eq!(kept(&v), (4, 3));
    }
}
