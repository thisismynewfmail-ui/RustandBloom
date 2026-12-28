//! What is to be heard of a machine just now.
//!
//! Its score says what is heard at which moment, and what goes on for how long ([`Score::sound`], [`Score::hum`]). But nobody writes down what goes without
//! saying: an arm that moves is heard moving, the faster the higher, the longer it is the lower, and lower still with something in its hand; steam hisses,
//! iron roars as it runs, an arc spits. That is found out here, from how everything stands. It takes a little memory, for one has to know where an arm was a
//! moment ago: an [`Ear`] for each machine. And most of them have something to say while nobody is in them: [`rests`].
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
}
/// So many seconds ahead.
const AHEAD: f32 = 9.0;

/// Arms, and what flies, have numbers of their own behind those of the score: there are never more than so many of each.
const ARMS: u64 = 128;
const FLIES: u64 = 160;
const ACTS: u64 = 176;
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
                if loud > 0.004 { hums.push((key | ACTS + (n as u64 % 2) * 32 + i as u64 % 32, h.name, place(h.at), loud, (h.pitch[0] + (h.pitch[1] - h.pitch[0]) * u) * slow)); }
            }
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
        "receive" => &[("arm.on.mill.throat", [0.0, 1.6, 1.4], 0.45, 1.1)],
        "hang" => &[("arm.on.mill.wheel", [0.0, 3.0, 0.6], 0.7, 0.72)],
        "strip" => &[("arm.on.mill.wires", [0.0, 3.6, 1.8], 0.6, 1.0)],
        "sorter" => &[("arm.on.mill.lamp", [0.0, 4.2, 0.2], 0.6, 1.0)],
        "gills" => &[("arm.on.mill.drip", [0.4, 0.6, 0.0], 0.9, 1.0), ("arm.on.mill.steam", [-1.4, 1.6, 1.4], 0.35, 0.9)],
        "interview" => &[("arm.on.mill.needles", [-1.8, 1.0, -0.6], 0.5, 1.0)],
        "undoer" => &[("arm.on.mill.lamp", [1.4, 2.6, 0.4], 0.6, 1.0)],
        "pull" => &[("arm.on.mill.hum", [1.8, 1.0, 1.4], 0.6, 1.0)],
        "header" => &[("arm.on.mill.mains", [0.0, 3.4, 1.2], 0.5, 1.0)],
        "drain" => &[("arm.on.mill.heart", [0.0, 1.8, 0.9], 0.8, 1.0), ("arm.on.mill.vein", [-1.6, 1.6, -0.4], 0.5, 1.0)],
        "lamps" => &[("arm.on.mill.lungs", [0.0, 1.4, 1.2], 0.6, 1.0)],
        "unwind" => &[("arm.on.mill.reels", [0.0, 1.8, 1.0], 0.6, 1.0)],
        "headline" => &[("arm.on.mill.cams", [0.0, 1.0, 0.6], 0.6, 1.0), ("arm.on.mill.organ", [0.0, 3.2, 1.6], 0.35, 1.0)],
        "exam" => &[("arm.on.mill.pen", [1.2, 1.1, -0.4], 0.7, 1.0)],
        "wipe" => &[("arm.on.mill.gasring", [1.6, 0.8, 0.8], 0.7, 1.0), ("arm.on.mill.ticker", [-1.2, 1.8, 1.0], 0.5, 1.0)],
        "quiet" => &[("arm.on.mill.pendulum", [0.9, 1.7, 1.2], 0.9, 1.0), ("arm.on.mill.lampgas", [-0.8, 2.0, 0.2], 0.7, 1.0)],
        "vault" => &[("arm.on.mill.murmur", [-1.6, 1.8, 1.6], 0.9, 1.0), ("arm.on.mill.whisper", [1.7, 3.0, 1.6], 0.6, 1.0)],
        "graft" => &[("arm.on.mill.gasring", [1.5, 0.9, 0.6], 0.8, 0.9), ("arm.on.mill.stir", [1.5, 0.9, 0.6], 0.5, 1.0)],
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
        // ---- built round a head, or six: small, and close to one's ear
        "rack" => &[("arm.on.mill.head.breath", [0.0, 0.35, -0.1], 0.50, 0.9)],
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
        let part = t.split("pub fn rests(").nth(1).and_then(|q| q.split("_ => &[]").next()).expect("the list");
        for id in part.lines().filter_map(|l| l.trim().strip_prefix('"')?.split('"').next()) { assert!(station::by_id(id).is_some(), "nobody makes a {id}"); }
        let quiet: Vec<&str> = station::ALL.iter().filter(|m| m.sort == station::Sort::Station && rests(m.id).is_empty()).map(|m| m.id).collect();
        assert!(quiet.is_empty(), "{quiet:?}");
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
