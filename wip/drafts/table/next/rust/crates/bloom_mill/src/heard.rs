//! What is to be heard of a machine just now.
//!
//! Its score says what is heard at which moment, and what goes on for how long ([`Score::sound`], [`Score::hum`]). But nobody writes down what goes without
//! saying: an arm that moves is heard moving, the faster the higher, the longer it is the lower, and lower still with something in its hand; steam hisses,
//! iron roars as it runs, an arc spits. That is found out here, from how everything stands. It takes a little memory, for one has to know where an arm was a
//! moment ago: an [`Ear`] for each machine. And most of them have something to say while nobody is in them: what never stops ([`rests`]), and what beats, swings
//! and breathes, which is heard at the moment at which one sees it, for it is the part itself that is looked at ([`goes`]).
//!
//! The names are those of `sound/arms/mill.rs` in the core; there is a test there that walks through every score of every machine and asks for each of them.

use crate::body::Body;
use crate::rig::{Frame, Pose, Rig, Spot};
use crate::score::{Fx, Score, What};
use crate::station::{idle, Job, Make, Spec};
use glam::{Affine3A, Vec3};

/// Once: what, where, how loud, how high.
pub type Heard = (&'static str, Vec3, f32, f32);
/// As long as it is said again: a number that stays the same while it does, what, where, how loud, how high.
pub type Hums = (u64, &'static str, Vec3, f32, f32);

/// How a machine stands at the moment one listens to it.
#[derive(Clone, Copy)]
pub struct Sight<'a> {
    /// which make it is
    pub id: &'a str,
    pub rig: &'a Rig,
    pub score: Option<&'a Score>,
    pub pose: &'a Pose,
    pub frame: &'a Frame,
    pub who: &'a [Body],
    /// where it stands in the world
    pub at: &'a Affine3A,
}

/// Where its arms were a moment ago, and how fast they went; and what is going to be heard of it in the next few seconds, for whoever has to make that first
/// (take it out when you have read it).
#[derive(Clone, Debug, Default)]
pub struct Ear {
    tips: Vec<(Vec3, f32)>,
    pub soon: Vec<&'static str>,
    /// up to which second of its score it has been asked what is coming, and where it was then
    asked: f32,
    last: f32,
    /// how far into which act one had listened
    acts: Vec<(u64, f32)>,
    /// the parts that say something as they go, and of which machine they are
    parts: Vec<Watched>,
    of: (usize, usize),
}
/// So many seconds ahead.
const AHEAD: f32 = 9.0;

/// Arms, and what flies, have numbers of their own behind those of the score: there are never more than so many of each.
const ARMS: u64 = 128;
const FLIES: u64 = 160;
const ACTS: u64 = 176;
const PARTS: u64 = 224;
const RESTS: u64 = 240;
/// No more arms than this are heard of one machine: the busiest.
const MOST: usize = 3;

impl Ear {
    /// What its score has come to since `from`, up to `to`, and what goes on at `to`. `dt` is how long ago one listened last, `rate` how fast it is running
    /// (0: somebody has stopped it, and nothing in it turns), `key` a number that no other machine has, with eight noughts at its end. Both lists are added to.
    #[allow(clippy::too_many_arguments)]
    pub fn listen(&mut self, m: &Sight, from: f32, to: f32, dt: f32, rate: f32, key: u64, heard: &mut Vec<Heard>, hums: &mut Vec<Hums>) {
        let place = |s: Spot| m.at.transform_point3(m.rig.frame(s, m.pose, m.who, &m.frame.bones, 0).translation.into());
        // (what runs down goes lower, and is fainter)
        let (slow, less) = (0.3 + 0.7 * rate, rate.clamp(0.0, 1.0));
        if let Some(s) = m.score {
            if to < self.last - 1.0 || self.last == 0.0 { self.asked = to - 0.01; }
            self.last = to.max(0.001);
            if to + AHEAD * 0.6 > self.asked {
                let end = to + AHEAD;
                let all = s.between(self.asked, end).iter().filter_map(|c| match c.what { What::Sound(n, ..) => Some(n), _ => None });
                let all = all.chain(s.hums.iter().filter(|h| h.t > self.asked && h.t <= end).map(|h| h.name)).chain(s.fx.iter().filter(|e| e.t > self.asked && e.t <= end).filter_map(|e| says(e.what)).map(|q| q.0));
                for n in all { if !self.soon.contains(&n) { self.soon.push(n); } }
                self.asked = end;
            }
            for c in s.between(from, to) {
                if let What::Sound(name, at, loud, pitch) = c.what { heard.push((name, place(at), loud, pitch)); }
            }
            let mut works = false;
            for (i, h) in s.hums.iter().enumerate().filter(|(_, h)| to >= h.t && to < h.t + h.long) {
                let u = (to - h.t) / h.long;
                let edge = ((to - h.t) * 5.0).min((h.t + h.long - to) * 5.0).clamp(0.0, 1.0);
                works |= ["bite", "grind", "saw", "weld", "drill"].iter().any(|n| h.name.ends_with(n));
                let loud = (h.loud[0] + (h.loud[1] - h.loud[0]) * u) * edge * less;
                if loud > 0.004 { hums.push((key | (i as u64 % ARMS), h.name, place(h.at), loud, (h.pitch[0] + (h.pitch[1] - h.pitch[0]) * u) * slow)); }
            }
            // ---- what sprays, burns and runs: the most of each
            let mut most: [Option<(usize, f32)>; crate::score::FX] = Default::default();
            for (i, e) in s.fx.iter().enumerate().filter(|(_, e)| to >= e.t && to < e.t + e.long) {
                let much = e.much * ((to - e.t) * 8.0).min((e.t + e.long - to) * 4.0).clamp(0.0, 1.0);
                let q = &mut most[e.what as usize];
                if q.is_none_or(|q| much > q.1) { *q = Some((i, much)); }
            }
            for (i, much) in most.into_iter().flatten() {
                let e = &s.fx[i];
                let Some((name, loud, pitch)) = says(e.what).filter(|_| e.what != Fx::Sparks || !works) else { continue };
                let loud = loud * much.min(1.6) * less;
                if loud > 0.01 { hums.push((key | FLIES + e.what as u64, name, place(e.at), loud, pitch * slow)); }
            }
        }
        // ---- what it does of its own accord, as long as there is nobody it has to see to: then its hands are busy, and it is all about them
        let busy = m.score.is_some_and(|s| to >= 0.0 && to < s.long);
        let was = std::mem::take(&mut self.acts);
        for (n, &(number, t)) in m.pose.says.iter().enumerate() {
            let Some(a) = idle::act(number) else { continue };
            let from = match was.iter().find(|w| w.0 == number) {
                Some(w) => w.1,
                None => {
                    for c in &a.cues { if let What::Sound(n, ..) = c.what { if !self.soon.contains(&n) { self.soon.push(n); } } }
                    for h in &a.hums { if !self.soon.contains(&h.name) { self.soon.push(h.name); } }
                    t - 0.01
                }
            };
            self.acts.push((number, t));
            if busy || rate < 0.05 { continue; }
            // (whoever has been away for longer than a moment has missed it)
            for c in a.between(from.max(t - 0.6), t) { if let What::Sound(name, at, loud, pitch) = c.what { heard.push((name, place(at), loud, pitch)); } }
            for (i, h) in a.hums.iter().enumerate().filter(|(_, h)| t >= h.t && t < h.t + h.long) {
                let u = (t - h.t) / h.long;
                let edge = ((t - h.t) * 5.0).min((h.t + h.long - t) * 5.0).clamp(0.0, 1.0);
                let loud = (h.loud[0] + (h.loud[1] - h.loud[0]) * u) * edge * less;
                if loud > 0.004 { hums.push((key | ACTS + (n as u64 % 2) * 24 + i as u64 % 24, h.name, place(h.at), loud, (h.pitch[0] + (h.pitch[1] - h.pitch[0]) * u) * slow)); }
            }
        }
        // ---- what beats, swings and breathes
        let of = (m.rig as *const Rig as usize, m.rig.bones.len());
        if self.of != of {
            self.of = of;
            self.parts = goes(m.id).iter().filter_map(|g| m.rig.has(g.part).map(|b| (g, b))).chain(gut(m.rig)).map(|(g, bone)| { let v = g.of.look(m.pose, bone); Watched { g, bone, end: v, up: true, was: v } }).collect();
            for g in &self.parts { for n in std::iter::once(g.g.says).chain(g.g.fills.map(|f| f.0)) { if !self.soon.contains(&n) { self.soon.push(n); } } }
        }
        for (i, w) in self.parts.iter_mut().enumerate() {
            let g = w.g;
            let v = g.of.look(m.pose, w.bone);
            let (turned, much, fast) = w.moves(v, dt);
            // (as long as somebody is being seen to, the score says when)
            if rate < 0.05 || busy && !g.always { continue; }
            let at = || m.at.transform_point3(m.frame.bones[w.bone as usize].translation.into());
            if let Some(k) = turned { heard.push((g.says, at(), g.loud * if g.full > 0.0 { (much / g.full).clamp(0.2, 1.15) } else { 1.0 }, g.pitch[k])); }
            if let Some((name, loud, full)) = g.fills.filter(|_| fast > 0.0) { let k = (fast / full).min(1.0); if k > 0.08 { hums.push((key | PARTS + i as u64 % (RESTS - PARTS), name, at(), loud * k * less, (0.88 + 0.24 * k) * slow)); } }
        }
        // ---- what it does all day, whoever is in it (unless the score has taken that in hand)
        for (i, (name, at, loud, pitch)) in rests(m.id).iter().enumerate() {
            let own = m.score.is_some_and(|s| s.hums.iter().any(|h| h.name == *name && to >= h.t - 0.1 && to < h.t + h.long + 0.1));
            if !own && loud * less > 0.01 { hums.push((key | RESTS + i as u64, name, m.at.transform_point3(Vec3::from_array(*at)), loud * less, pitch * slow)); }
        }
        // ---- the arms
        let all = m.rig.arms.len();
        if self.tips.len() != all { self.tips = m.rig.arms.iter().map(|a| (m.frame.bones[a.tool as usize].translation.into(), 0.0)).collect(); }
        let mut goes: Vec<(usize, f32)> = vec![];
        for (k, a) in m.rig.arms.iter().enumerate() {
            let q = Vec3::from(m.frame.bones[a.tool as usize].translation);
            let (was, v) = &mut self.tips[k];
            if dt <= 0.0 || dt > 0.6 || was.distance(q) > 2.5 { (*was, *v) = (q, 0.0); continue; }
            // (what only trembles goes nowhere)
            let now = was.lerp(q, 1.0 - (-dt / 0.07).exp());
            *v += (now.distance(*was) / dt - *v) * (1.0 - (-dt / 0.06).exp());
            *was = now;
            if *v > 0.05 { goes.push((k, *v)); }
        }
        goes.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (k, v) in goes.into_iter().take(MOST) {
            let a = &m.rig.arms[k];
            let full = m.pose.reach[k].is_some_and(|r| r.open < 0.2);
            let long = (a.l1 + a.l2).clamp(0.4, 4.0);
            let k1 = ((v - 0.05) / 1.3).min(1.0);
            let loud = (0.10 + 0.42 * k1) * if full { 1.2 } else { 1.0 };
            let pitch = (0.62 + 0.52 * (v / 1.3).min(1.6)) * (1.6 / long).powf(0.35) * if full { 0.88 } else { 1.0 };
            hums.push((key | ARMS + k as u64 % (FLIES - ARMS), "arm.on.mill.servo", m.at.transform_point3(self.tips[k].0), loud, pitch));
        }
    }
}

/// What of a part is looked at: its size along one of its axes, how far it has turned about one, in degrees, or how far it has slid along one.
#[derive(Clone, Copy, Debug)]
enum Of {
    Size(usize),
    Angle(usize),
    /// how far it has slid along it, metres
    Slide(usize),
}
impl Of {
    fn look(self, p: &Pose, b: crate::kit::Id) -> f32 {
        match self {
            Of::Size(a) => p.grow[b as usize][a],
            Of::Slide(a) => p.slide[b as usize][a],
            Of::Angle(a) => { let q = p.turn[b as usize]; let d = (2.0 * [q.x, q.y, q.z][a].atan2(q.w)).to_degrees(); if d > 180.0 { d - 360.0 } else if d < -180.0 { d + 360.0 } else { d } }
        }
    }
}
/// When it says something.
#[derive(Clone, Copy, Debug)]
enum When {
    /// it was full and lets go: as soon as it has gone back by so much
    Back(f32),
    /// it turns round, at either end of its way: as soon as it has gone back by so much
    Ends(f32),
    /// it falls past that
    Under(f32),
}
/// A part that goes by itself, and how one hears that. (It is looked at and not reckoned: so it is heard as it goes, however whoever comes in has upset it.)
#[derive(Debug)]
struct Goes {
    part: &'static str,
    of: Of,
    when: When,
    says: &'static str,
    loud: f32,
    /// there, and back again
    pitch: [f32; 2],
    /// how much larger than as it was made it is when it is as loud as that; 0: it is always as loud
    full: f32,
    /// what one hears as long as it fills, how loud, and how fast it fills then, to the second
    fills: Option<(&'static str, f32, f32)>,
    /// also in the middle of a job: no score speaks of it
    always: bool,
}
#[derive(Clone, Debug)]
struct Watched {
    g: &'static Goes,
    bone: crate::kit::Id,
    /// as far as it has gone, the way it is going
    end: f32,
    up: bool,
    was: f32,
}
impl Watched {
    /// Has it said something just now, and which way was it going? How large had it got, and how fast is it filling?
    fn moves(&mut self, v: f32, dt: f32) -> (Option<usize>, f32, f32) {
        let (was, much) = (std::mem::replace(&mut self.was, v), self.end - 1.0);
        let fast = if dt > 0.0 && dt < 0.6 { (v - was) / dt } else { 0.0 };
        let d = match self.g.when { When::Under(l) => return ((was >= l && v < l).then_some(0), much, fast), When::Back(d) | When::Ends(d) => d };
        let s = if self.up { 1.0 } else { -1.0 };
        if (v - self.end) * s > 0.0 { self.end = v; } else if (self.end - v) * s > d {
            let there = self.up;
            (self.end, self.up) = (v, !there);
            if there || matches!(self.g.when, When::Ends(_)) { return (Some(!there as usize), much, fast); }
        }
        (None, much, fast)
    }
}
/// What beats, swings and breathes, by the make and the name of the part.
fn goes(id: &str) -> &'static [Goes] {
    const fn it(part: &'static str, of: Of, when: When, says: &'static str, loud: f32) -> Goes {
        Goes { part, of, when, says, loud, pitch: [1.0, 1.0], full: 0.0, fills: None, always: false }
    }
    const DRAWS: Option<(&str, f32, f32)> = Some(("arm.on.mill.lung", 0.34, 0.30));
    const HEART: &[Goes] = &[it("lv", Of::Size(0), When::Under(1.0), "arm.mill.heart", 0.42)];
    const CLOCK: &[Goes] = &[Goes { pitch: [1.0, 0.88], ..it("pend", Of::Angle(2), When::Ends(0.15), "arm.mill.tick", 0.22) }];
    const LUNGS: &[Goes] = &[
        Goes { fills: DRAWS, ..it("fold.l0", Of::Size(1), When::Back(0.03), "arm.mill.breath", 0.5) },
        Goes { fills: DRAWS, pitch: [0.9, 0.9], ..it("fold.r0", Of::Size(1), When::Back(0.03), "arm.mill.breath", 0.5) },
    ];
    const BAG: &[Goes] = &[Goes { always: true, pitch: [1.25, 1.25], fills: Some(("arm.on.mill.head.lung", 0.26, 0.25)), ..it("bag0", Of::Size(2), When::Back(0.02), "arm.mill.head.breath", 0.34) }];
    // ---- the great ones: what strikes there strikes whether there is anybody under it or not
    const TONGUE: &[Goes] = &[
        it("spark.l", Of::Angle(2), When::Under(-6.9), "arm.mill.tock", 0.62),
        Goes { pitch: [0.89, 0.89], ..it("spark.r", Of::Angle(2), When::Under(-6.9), "arm.mill.tock", 0.62) },
        Goes { pitch: [0.90, 1.10], ..it("prod", Of::Angle(2), When::Ends(2.2), "arm.mill.relay", 0.34) },
    ];
    const RAM: &[Goes] = &[
        it("falls.1", Of::Slide(1), When::Under(-0.98), "arm.mill.monday", 0.85),
        it("falls.2", Of::Slide(1), When::Under(-0.98), "arm.mill.tuesday", 0.85),
        it("shuts", Of::Slide(1), When::Under(-0.5), "arm.mill.teeth", 0.5),
    ];
    const LUNG: &[Goes] = &[Goes { pitch: [0.82, 0.82], ..it("lung", Of::Size(2), When::Back(0.03), "arm.mill.breath", 0.30) }];
    const HOOK: &[Goes] = &[it("hook", Of::Slide(1), When::Under(-0.5), "arm.mill.pawl", 0.42)];
    match id {
        "regulator" => TONGUE,
        "tower" => RAM,
        "two" => LUNG,
        "points" => HOOK,
        "drain" => HEART,
        "quiet" => CLOCK,
        "lamps" => LUNGS,
        "rack" => BAG,
        _ => &[],
    }
}
/// The oil in the leads of whoever is in a machine that runs on a head: it beats, twice as fast when they are afraid, and one hears that when one bends down to them.
fn gut(rig: &Rig) -> impl Iterator<Item = (&'static Goes, crate::kit::Id)> + '_ {
    static BEATS: Goes = Goes { part: "tip0.lead0", of: Of::Size(0), when: When::Back(0.02), says: "arm.mill.head.vein", loud: 0.20, pitch: [1.15, 1.15], full: 0.30, fills: None, always: true };
    (0..6).filter_map(|n| {
        // (where it goes in at the nape: the last link there is)
        let first = rig.has(&format!("tip{n}.lead0.0"))?;
        let links = (1..40).take_while(|i| rig.has(&format!("tip{n}.lead0.{i}")).is_some()).count();
        Some((&BEATS, first + links as crate::kit::Id))
    })
}

/// What something that flies says for itself: its name, how loud, how high.
fn says(w: Fx) -> Option<(&'static str, f32, f32)> {
    Some(match w {
        Fx::Steam => ("arm.on.mill.steam", 0.55, 1.0),
        Fx::Arc => ("arm.on.mill.weld", 0.70, 1.0),
        Fx::Pour => ("arm.on.mill.pour", 0.80, 1.0),
        Fx::Water => ("arm.on.mill.wash", 0.40, 1.0),
        Fx::Fire => ("arm.on.mill.roar", 0.40, 1.1),
        Fx::Crackle => ("arm.on.mill.arc", 0.60, 1.0),
        Fx::Sparks => ("arm.on.mill.grind", 0.45, 1.05),
        // (oil, dust and smoke are quiet; and whatever strikes is in the score)
        _ => return None,
    })
}

/// What a machine is heard doing while nobody is in it, by its make: what, where in its own room, how loud, how high. A fire does not go out, a wheel of that size
/// does not stop, and those on the shelves talk.
pub fn rests(id: &str) -> &'static [(&'static str, [f32; 3], f32, f32)] {
    match id {
        "weigh" => &[("arm.on.mill.simmer", [1.6, 1.2, 0.6], 0.5, 1.0)],
        "tally" => &[("arm.on.mill.drums", [0.0, 2.0, 1.6], 0.5, 1.0)],
        "porter" => &[("arm.on.mill.lungs", [0.0, 2.9, 0.7], 0.30, 1.25)],
        "magpie" => &[("arm.on.mill.watches", [-0.3, 2.3, 0.5], 0.8, 1.0)],
        "rattle" => &[("arm.on.mill.pendulum", [0.0, 2.2, 0.9], 0.30, 0.8), ("arm.on.mill.head.breath", [0.0, 2.2, 0.0], 0.18, 0.6)],
        "locks" => &[("arm.on.mill.keys", [0.0, 2.35, 1.1], 0.35, 0.9)],
        "broker" => &[("arm.on.mill.lampgas", [1.66, 0.7, 0.44], 0.35, 0.8), ("arm.on.mill.ticker", [0.0, 2.25, 0.4], 0.25, 0.9)],
        "receive" => &[("arm.on.mill.throat", [0.0, 1.6, 1.4], 0.45, 1.1)],
        "hang" => &[("arm.on.mill.wheel", [0.0, 3.0, 0.6], 0.7, 0.72)],
        "strip" => &[("arm.on.mill.wires", [0.0, 3.6, 1.8], 0.6, 1.0)],
        "sorter" => &[("arm.on.mill.lamp", [0.0, 4.2, 0.2], 0.6, 1.0)],
        "gills" => &[("arm.on.mill.drip", [-0.2, 0.5, -0.8], 0.9, 1.0), ("arm.on.mill.lungs", [-0.2, 4.3, 0.0], 0.35, 0.7), ("arm.on.mill.simmer", [2.6, 1.3, 1.0], 0.40, 0.9)],
        "interview" => &[("arm.on.mill.needles", [-0.6, 1.1, 0.2], 0.5, 1.0), ("arm.on.mill.lamp", [-1.5, 3.2, 1.8], 0.30, 1.1)],
        "undoer" => &[("arm.on.mill.lamp", [1.4, 2.6, 0.4], 0.6, 1.0)],
        "pull" => &[("arm.on.mill.hum", [1.8, 1.0, 1.4], 0.6, 1.0)],
        "header" => &[("arm.on.mill.mains", [0.0, 3.4, 1.2], 0.5, 1.0)],
        "drain" => &[("arm.on.mill.vein", [-1.6, 1.6, -0.4], 0.5, 1.0)],
        "lamps" => &[("arm.on.mill.lamp", [0.0, 2.4, 1.2], 0.5, 1.0)],
        "unwind" => &[("arm.on.mill.reels", [0.0, 1.8, 1.0], 0.6, 1.0)],
        "headline" => &[("arm.on.mill.cams", [0.0, 1.0, 0.6], 0.6, 1.0), ("arm.on.mill.organ", [0.0, 3.2, 1.6], 0.35, 1.0)],
        "exam" => &[("arm.on.mill.pen", [1.2, 1.1, -0.4], 0.7, 1.0)],
        "wipe" => &[("arm.on.mill.gasring", [1.6, 0.8, 0.8], 0.7, 1.0), ("arm.on.mill.ticker", [-1.2, 1.8, 1.0], 0.5, 1.0)],
        "quiet" => &[("arm.on.mill.lampgas", [-0.8, 2.0, 0.2], 0.7, 1.0)],
        "vault" => &[("arm.on.mill.murmur", [-1.6, 1.8, 1.6], 0.9, 1.0), ("arm.on.mill.whisper", [1.7, 3.0, 1.6], 0.6, 1.0)],
        "graft" => &[("arm.on.mill.gasring", [1.5, 0.9, 0.6], 0.8, 0.9), ("arm.on.mill.stir", [1.5, 0.9, 0.6], 0.5, 1.0)],
        "husk" => &[("arm.on.mill.drip", [0.9, 0.2, 1.0], 0.40, 1.1)],
        "last" => &[("arm.on.mill.coals", [1.7, 0.9, 0.9], 0.55, 0.8)],
        "rasp" => &[("arm.on.mill.keys", [0.0, 1.8, 1.2], 0.25, 1.2)],
        "harp" => &[("arm.on.mill.wires", [0.0, 2.6, 0.9], 0.35, 1.2)],
        "saddler" => &[("arm.on.mill.reels", [0.0, 2.6, 1.0], 0.30, 1.1)],
        "clasp" => &[("arm.on.mill.clockwork", [0.05, 0.97, 1.2], 0.35, 0.8), ("arm.on.mill.lungs", [0.0, 3.4, 0.8], 0.18, 0.7)],
        "usher" => &[("arm.on.mill.lampgas", [-0.25, 2.95, -0.1], 0.30, 1.1), ("arm.on.mill.lungs", [-0.35, 3.0, 1.8], 0.22, 0.6)],
        "crossing" => &[("arm.on.mill.whisper", [0.0, 3.2, 0.4], 0.35, 0.8), ("arm.on.mill.ticker", [1.3, 1.3, 0.6], 0.25, 0.8)],
        "fitting" => &[("arm.on.mill.lungs", [0.0, 1.4, 0.6], 0.30, 0.9), ("arm.on.mill.rollers", [0.0, 0.1, -0.9], 0.12, 0.7)],
        "round" => &[("arm.on.mill.wheel", [0.0, 2.8, 0.4], 0.25, 0.6)],
        "copyist" => &[("arm.on.mill.copy.stir", [-1.05, 0.9, -0.45], 0.5, 1.0), ("arm.on.mill.copy.lungs", [0.0, 2.6, 1.9], 0.5, 1.1)],
        "rebuild" => &[("arm.on.mill.mains", [-1.8, 1.0, 1.4], 0.4, 1.0)],
        "scullery" => &[("arm.on.mill.boil", [0.0, 0.9, 0.8], 0.8, 1.0)],
        "hopper" => &[("arm.on.mill.throat", [0.0, -1.0, 0.0], 0.9, 0.9), ("arm.on.mill.murmur", [0.0, 0.4, 0.0], 0.5, 0.94)],
        "jaws" => &[("arm.on.mill.flywheel", [1.8, 2.0, 1.4], 0.6, 1.0)],
        "shredder" => &[("arm.on.mill.shafts", [0.0, 1.6, 0.4], 0.6, 1.0)],
        "cuber" => &[("arm.on.mill.pump", [2.0, 0.9, 0.8], 0.5, 0.9)],
        "mangle" => &[("arm.on.mill.song", [0.0, 2.2, 0.8], 0.7, 1.0), ("arm.on.mill.steam", [-1.2, 1.0, 0.8], 0.3, 1.0)],
        "stacker" => &[("arm.on.mill.murmur", [0.0, 1.4, 0.0], 0.7, 0.86)],
        "magnet" => &[("arm.on.mill.chainsway", [0.0, 6.0, 0.0], 0.7, 1.0)],
        "furnace" => &[("arm.on.mill.furnace", [0.0, 2.0, 0.0], 1.0, 1.0), ("arm.on.mill.breath", [0.0, 4.5, 0.6], 0.8, 1.0)],
        "ladle" => &[("arm.on.mill.bath", [0.0, 3.0, 0.0], 0.9, 1.0)],
        "cast" => &[("arm.on.mill.drip", [0.8, 0.5, 0.0], 0.9, 0.9), ("arm.on.mill.steam", [-0.8, 1.2, 0.4], 0.5, 0.95)],
        "book" => &[("arm.on.mill.gasring", [0.6, 0.8, 0.4], 0.8, 0.8)],
        "forge" => &[("arm.on.mill.steamwait", [0.0, 4.0, 0.4], 0.9, 1.0), ("arm.on.mill.oven", [1.9, 1.0, 1.0], 0.8, 1.0)],
        "regulator" => &[("arm.on.mill.wires", [0.0, 4.4, 0.7], 0.25, 0.8)],
        "tower" => &[("arm.on.mill.pump", [1.6, 17.0, 0.0], 0.8, 0.6)],
        "two" => &[("arm.on.mill.lungs", [0.4, 2.0, 0.3], 0.30, 0.8)],
        "points" => &[("arm.on.mill.wires", [0.0, 3.2, 0.0], 0.55, 1.1)],
        // (those who ride hang from their rail: what one hears of them is below it)
        "matron" => &[("arm.on.mill.lungs", [0.0, -3.2, 0.0], 0.20, 1.2)],
        "tailor" => &[("arm.on.mill.clockwork", [0.0, -3.8, 0.0], 0.22, 1.2)],
        "tuner" => &[("arm.on.mill.lungs", [0.0, -1.6, 0.0], 0.55, 0.55)],
        "old" => &[("arm.on.mill.furnace", [0.0, 6.2, -4.2], 1.0, 0.8), ("arm.on.mill.breath", [0.0, 9.0, -4.2], 0.9, 0.6)],
        "hat" => &[("arm.on.mill.roar", [0.0, 6.8, 2.4], 0.35, 1.2), ("arm.on.mill.throat", [0.0, 0.6, 0.0], 0.6, 0.7)],
        "stand" => &[("arm.on.mill.flywheel", [1.0, 1.5, 2.2], 0.6, 0.9), ("arm.on.mill.rollers", [0.0, 1.4, 0.0], 0.30, 0.6)],
        // (behind some of the doors somebody hums; and over the window there is a clock)
        "pickup" => &[("arm.on.mill.murmur", [0.0, 2.0, 1.0], 0.24, 1.25), ("arm.on.mill.clockwork", [0.0, 3.6, -1.2], 0.18, 1.3)],
        "proof" => &[("arm.on.mill.throat", [0.0, 4.4, 1.6], 0.30, 0.7)],
        "graver" => &[("arm.on.mill.pen", [0.0, 1.2, -0.4], 0.14, 1.2)],
        "parlour" => &[("arm.on.mill.clockwork", [0.0, 1.4, 0.0], 0.20, 0.7)],
        "lamp" => &[("arm.on.mill.lamp", [0.0, 2.0, 0.0], 0.35, 1.2)],
        "signal" => &[("arm.on.mill.head.clockwork", [0.0, 2.4, 0.0], 0.20, 0.8)],
        // ---- built round a head, or six: small, and close to one's ear
        "frame" => &[("arm.on.mill.head.clockwork", [0.0, 1.9, 0.2], 0.22, 0.8)],
        "post" => &[("arm.on.mill.head.clockwork", [0.0, 0.67, -0.2], 0.18, 1.3)],
        "niche" => &[("arm.on.mill.head.breath", [0.0, 0.4, -0.1], 0.20, 1.2)],
        "heap" => &[("arm.on.mill.head.wire", [0.0, 1.4, 0.0], 0.30, 1.0), ("arm.on.mill.head.whisper", [0.1, 0.5, -0.3], 0.35, 1.0)],
        "till" => &[("arm.on.mill.head.clockwork", [-0.17, 0.98, -0.25], 0.14, 1.15)],
        "terminal" => &[("arm.on.mill.head.lungs", [0.0, 0.45, 0.1], 0.24, 1.2), ("arm.on.mill.head.fan", [0.0, 0.45, -0.2], 0.14, 1.25)],
        "fortune" => &[("arm.on.mill.head.clockwork", [0.0, 1.38, 0.28], 0.14, 0.8)],
        "bell" => &[("arm.on.mill.head.ticker", [0.0, 0.45, 0.0], 0.20, 1.3), ("arm.on.mill.head.breath", [0.0, 0.62, 0.0], 0.16, 1.35)],
        _ => &[],
    }
}

/// Everything a machine may ask for, whatever it is told to do: so that it can be made before anybody hears it. (All its options, a few times over.)
pub fn names(m: &Make, spec: &Spec) -> Vec<&'static str> {
    let rig = m.bones(spec);
    let mut v: std::collections::BTreeSet<&'static str> = rests(m.id).iter().map(|r| r.0).collect();
    for (g, _) in goes(m.id).iter().map(|g| (g, 0)).chain(gut(&rig)) { v.insert(g.says); v.extend(g.fills.map(|f| f.0)); }
    if !rig.arms.is_empty() { v.insert("arm.on.mill.servo"); }
    for option in 0..m.options.len() as u8 {
        for seed in 0..5u64 {
            let k = seed as f32 / 4.0;
            let job = Job { option, seed: seed * 7 + option as u64, has: [63, 63, 0b001111, 0b000011, 0][seed as usize], tall: 1.65, grade: 5 - seed as u8, awake: seed != 2, cruel: k, fight: k, much: 0.2 + 0.2 * seed as f32, at: Vec3::new(0.6, 1.5, -2.0), ..Default::default() };
            let s = (m.score)(&rig, spec, &job);
            v.extend(s.hums.iter().map(|h| h.name));
            v.extend(s.cues.iter().filter_map(|c| match c.what { What::Sound(n, ..) => Some(n), _ => None }));
            v.extend(s.fx.iter().filter_map(|e| says(e.what)).map(|q| q.0));
        }
    }
    v.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Figure;
    use crate::station;

    /// What is said here of a make is said of one there is; and nearly every station has something to say for itself.
    #[test]
    fn hardly_any_of_them_is_ever_quite_silent() {
        let t = include_str!("heard.rs");
        for list in ["pub fn rests(", "\nfn goes("] {
            let part = t.split(list).nth(1).and_then(|q| q.split("_ => &[]").next()).and_then(|q| q.split("match id {").nth(1)).expect("the list");
            for id in part.lines().filter_map(|l| l.trim().strip_prefix('"')?.split('"').next()) { assert!(station::by_id(id).is_some(), "nobody makes a {id}"); }
        }
        let quiet: Vec<&str> = station::ALL.iter().filter(|m| m.sort == station::Sort::Station && rests(m.id).is_empty() && goes(m.id).is_empty()).map(|m| m.id).collect();
        assert!(quiet.is_empty(), "{quiet:?}");
        for m in station::ALL {
            for variant in 0..3 {
                let rig = m.bones(&Spec { long: 6.0, house: (variant == 1) as u8, variant });
                for g in goes(m.id) { assert!(rig.has(g.part).is_some(), "{} has no {}", m.id, g.part); }
            }
        }
    }

    /// Listens to a machine that has nobody in it, for so long; `near` is how long somebody has been standing there, at each moment.
    fn idles(id: &str, secs: f32, now: impl Fn(f32) -> station::Now) -> Vec<(f32, &'static str, f32)> {
        let m = station::by_id(id).expect("it stands");
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = m.bones(&spec);
        let (mut ear, mut all, step) = (Ear::default(), vec![], 1.0 / 60.0);
        for i in 0..(secs / step) as usize {
            let t = i as f32 * step;
            let mut p = rig.still();
            (p.now, p.rate) = (t, 1.0);
            (m.habit)(&rig, &spec, &mut p, &station::Now { clock: t, run: t, rate: 1.0, awake: 1.0, seed: 4, ..now(t) });
            let f = rig.solve(&p, &[Body::default()]);
            let (mut heard, mut hums) = (vec![], vec![]);
            ear.listen(&Sight { id, rig: &rig, score: None, pose: &p, frame: &f, who: &[], at: &Affine3A::IDENTITY }, 0.0, 0.0, step, 1.0, 9 << 8, &mut heard, &mut hums);
            assert!(heard.iter().all(|h| h.1.is_finite() && (0.02..1.5).contains(&h.2) && ear.soon.contains(&h.0)), "{heard:?}");
            let mut keys: Vec<u64> = hums.iter().map(|h| h.0).collect();
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), hums.len(), "two of them have one number: {hums:?}");
            all.extend(heard.into_iter().map(|h| (t, h.0, h.2)));
        }
        all
    }
    fn beats(v: &[(f32, &'static str, f32)], what: &str, a: f32, b: f32) -> usize {
        v.iter().filter(|h| h.1 == what && h.0 >= a && h.0 < b).count()
    }

    /// The great heart is heard at each of its beats, once; when somebody comes in it clenches, and one hears nothing; and then it runs. The clock of the house ticks at either
    /// end of its swing. And whoever is afraid in a lamp has a pulse twice as fast as whoever is not.
    #[test]
    fn what_beats_is_heard_beating() {
        let still = station::Now::default;
        let v = idles("drain", 22.2, |_| still());
        assert!((19..=21).contains(&beats(&v, "arm.mill.heart", 0.0, 22.2)), "{v:?}");
        let v = idles("drain", 24.0, |t| station::Now { clocks: station::Clocks { near: if t < 8.0 { -999.0 } else { t - 8.0 }, ..Default::default() }, eyes: Some(Vec3::new(0.0, 1.6, -3.0)), ..still() });
        assert!(beats(&v, "arm.mill.heart", 8.25, 9.0) == 0, "it clenches: {v:?}");
        assert!(beats(&v, "arm.mill.heart", 12.0, 17.5) >= 9, "it runs: {v:?}");
        let v = idles("quiet", 11.1, |_| still());
        assert!((9..=11).contains(&beats(&v, "arm.mill.tick", 0.0, 11.1)), "{v:?}");
        let v = idles("lamps", 20.0, |_| still());
        assert!((7..=10).contains(&beats(&v, "arm.mill.breath", 0.0, 20.0)), "{v:?}");
        let sits = |fear: f32| station::Now { heads: [station::Mind { there: true, on: true, fear, size: Vec3::new(0.17, 0.24, 0.2), class: 1, ..Default::default() }; 6], ..still() };
        let (calm, afraid) = (idles("lamp", 30.0, |_| sits(0.0)), idles("lamp", 30.0, |_| sits(1.0)));
        // (fifty to the minute, and a hundred and ten; and each of them is two strokes)
        let (a, b) = (beats(&calm, "arm.mill.head.vein", 0.0, 30.0), beats(&afraid, "arm.mill.head.vein", 0.0, 30.0));
        assert!((48..=52).contains(&a) && (107..=113).contains(&b), "{a} and {b}");
        assert!(calm.iter().chain(&afraid).filter(|h| h.1 == "arm.mill.head.vein").all(|h| h.2 <= 0.24));
    }

    /// An arm that goes somewhere is heard going there, and one that only trembles is not; what is written in the score is heard once each, in its order; and a
    /// machine that has been stopped says nothing more.
    #[test]
    fn whatever_moves_is_heard_moving() {
        let m = station::by_id("undoer").expect("it stands");
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = m.bones(&spec);
        let s = (m.score)(&rig, &spec, &Job { seed: 3, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, ..Default::default() });
        let fig = Figure::new(1.65);
        let (mut ear, mut heard, mut hums) = (Ear::default(), vec![], vec![]);
        let (mut arms, mut said, step) = (0, 0, 1.0 / 30.0);
        for i in 0..(s.long / step) as usize {
            let t = i as f32 * step;
            let (p, f, who) = crate::check::moment(m, &spec, &rig, Some(&s), &fig, t);
            hums.clear();
            ear.listen(&Sight { id: m.id, rig: &rig, score: Some(&s), pose: &p, frame: &f, who: &who, at: &Affine3A::IDENTITY }, t - step, t, step, 1.0, 5 << 8, &mut heard, &mut hums);
            assert!(hums.iter().all(|h| h.0 >> 8 == 5 && h.2.is_finite() && (0.0..3.0).contains(&h.3) && (0.1..3.5).contains(&h.4)), "{hums:?}");
            arms += hums.iter().filter(|h| h.1.ends_with("servo")).count();
            assert!(hums.iter().filter(|h| h.1.ends_with("servo")).count() <= MOST);
            said += (heard.len() > said) as usize * (heard.len() - said);
            // (whoever makes them knows of it some seconds before)
            assert!(heard.iter().all(|h| ear.soon.contains(&h.0)), "{:?}", heard.last());
        }
        let all = s.cues.iter().filter(|c| matches!(c.what, What::Sound(..)) && c.t <= s.long - step * 2.0).count();
        assert!(heard.len() >= all && heard.len() <= all + 6 && all > 10, "{} of {all}", heard.len());
        assert!(arms > 100, "its arms were heard for {arms} moments");
        let t = s.long * 0.5;
        let (p, f, who) = crate::check::moment(m, &spec, &rig, Some(&s), &fig, t);
        for _ in 0..40 {
            (heard, hums) = (vec![], vec![]);
            ear.listen(&Sight { id: m.id, rig: &rig, score: Some(&s), pose: &p, frame: &f, who: &who, at: &Affine3A::IDENTITY }, t, t, step, 0.0, 5 << 8, &mut heard, &mut hums);
        }
        assert!(heard.is_empty() && hums.is_empty(), "{heard:?} {hums:?}");
    }
}
