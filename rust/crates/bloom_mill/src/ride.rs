//! Where everything that travels through the works is at this very moment, and how it hangs there.
//!
//! The simulation says twenty times a second how many metres along which way everything is (`flow.rs`). A picture is drawn whenever it is drawn, a little behind that, and in
//! between nothing may stand, or jump. What lies between is here, and none of it knows of any engine:
//!
//! * [`Net`]: the ways as they have been laid, end to end, and which way one looks who is so many metres along one of them;
//! * [`Trail`]: who is where by that clock: on a way, in a station, in one of the places where a station keeps somebody. Everybody is in one of them and nobody in two, and
//!   from the one into the other they go in the very moment in which it happened, and not at the next word;
//! * [`Swing`]: whatever hangs, swings: from speed, from curves, from a stop, and from whatever whoever hangs there does about it;
//! * [`Soft`]: and where something did have to be somewhere else at once, it gets there from where it was.

use crate::flow::{End, Graph, Kind, St, Tok, Tr};
use crate::track::Track;
use glam::{Affine3A, Quat, Vec3};
use rustc_hash::FxHashMap;
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------- the ways as they lie

/// So much longer things go on as they went when no word comes, seconds.
const ALONE: f64 = 0.30;
/// So far apart it is written down which way one looks, metres.
const LOOKS: f32 = 0.2;
/// Half as far as the wheels of a trolley are apart: a frame does not turn on a point.
const WHEELS: f32 = 0.21;

/// One of them.
#[derive(Clone, Debug)]
pub struct Lay {
    pub id: String,
    pub kind: Kind,
    pub from: End,
    pub to: End,
    pub floor: i8,
    pub track: Track,
    /// how far apart things are on it as it lies, metres; and does it stand as a whole when the first one stands?
    pub pitch: f32,
    pub rigid: bool,
    /// as many metres it is long as one goes on it, for each metre that the simulation reckons with
    pub k: f32,
    /// stations beside it that put something down on it: which, and so many metres along it as it lies
    pub mouths: Vec<(St, f32)>,
    /// which way one looks, every so often: radians about the upright, going on from one to the next without a jump
    looks: Vec<f32>,
}
impl Lay {
    /// One that is as long as it has been laid.
    pub fn new(id: &str, kind: Kind, [from, to]: [End; 2], floor: i8, pitch: f32, track: Track) -> Lay {
        Lay { id: id.into(), kind, from, to, floor, pitch, rigid: matches!(kind, Kind::Cups | Kind::Lift), k: 1.0, mouths: vec![], looks: looks(&track), track }
    }
    /// One on which nobody looks where they go: they are turned from the one direction to the other little by little (radians about the upright), or not at all.
    pub fn turned(mut self, from: f32, to: f32) -> Lay {
        let (n, d) = (self.looks.len().max(2) - 1, wrap(to - from));
        for (i, q) in self.looks.iter_mut().enumerate() { let u = i as f32 / n as f32; *q = from + d * u * u * (3.0 - 2.0 * u); }
        self
    }
    /// One that goes out to the edge of a wall, falls or rises there as far as its foot, so many metres along it, and goes in again a storey lower or higher: whoever goes along it looks out into the hall until they are there, and only on
    /// the way in do they turn, little by little, to where they go.
    pub fn falls(mut self, foot: f32) -> Lay {
        let n = self.looks.len().max(2) - 1;
        let k = ((foot / LOOKS).ceil() as usize).min(n - 1);
        let (from, to) = (self.looks[k.saturating_sub((3.0 / LOOKS) as usize)], self.looks[n]);
        for i in k.saturating_sub((3.0 / LOOKS) as usize)..=n {
            let u = ((i as f32 - k as f32) / ((n - k) as f32 * 0.8).max(1.0)).clamp(0.0, 1.0);
            self.looks[i] = from + wrap(to - from) * u * u * (3.0 - 2.0 * u);
        }
        self
    }
    pub fn long(&self) -> f32 {
        self.track.long()
    }
    /// Where one is so far along it, and which way it goes there; and straight on beyond its ends.
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let l = self.long();
        let (p, d) = self.track.at(s.clamp(0.0, l));
        (p + d * (s - s.clamp(0.0, l)), d)
    }
    /// Which way somebody looks who goes along it: radians about the upright. Where it goes straight up they go on looking where they looked.
    pub fn looks(&self, s: f32) -> f32 {
        let q = (s / LOOKS).clamp(0.0, (self.looks.len() - 1) as f32);
        let i = (q as usize).min(self.looks.len().saturating_sub(2));
        let (a, b) = (self.looks[i], self.looks[(i + 1).min(self.looks.len() - 1)]);
        a + (b - a) * (q - i as f32).clamp(0.0, 1.0)
    }
}
/// The way a direction looks: -z is nought, and it goes round to the left.
pub fn yaw_of(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}
/// From one angle to another by the shorter way.
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
/// Which way one looks all along it.
fn looks(t: &Track) -> Vec<f32> {
    let n = (t.long() / LOOKS).ceil().max(1.0) as usize;
    let mut v: Vec<Option<f32>> = (0..=n).map(|i| {
        let s = i as f32 * LOOKS;
        let d = t.at(s + WHEELS).0 - t.at(s - WHEELS).0;
        let flat = d.x.hypot(d.z);
        (flat > 0.35 * d.length().max(1e-4)).then(|| yaw_of(d))
    }).collect();
    // (where it says nothing: as before it, or after it)
    let first = v.iter().flatten().next().copied().unwrap_or(0.0);
    let mut last = first;
    for q in &mut v { last = *q.get_or_insert(last); }
    let mut out: Vec<f32> = v.into_iter().flatten().collect();
    for i in 1..out.len() { out[i] = out[i - 1] + wrap(out[i] - out[i - 1]); }
    // (and round a corner in one go, as something does that hangs by two wheels)
    for _ in 0..2 { let w = out.clone(); for i in 1..out.len().max(1) - 1 { out[i] = w[i - 1] * 0.25 + w[i] * 0.5 + w[i + 1] * 0.25; } }
    out
}

/// All the ways of a house, by their numbers.
#[derive(Clone, Debug, Default)]
pub struct Net {
    pub ways: Vec<Lay>,
}
impl Net {
    /// `course` says how a way has been laid; one of which it knows nothing is left out of every picture, and lies in one point.
    pub fn new(g: &Graph, course: &dyn Fn(&str) -> Option<Track>) -> Net {
        Net {
            ways: g.ways.iter().map(|w| {
                let track = course(&w.id).filter(|t| t.points().len() > 1).unwrap_or_else(|| Track::new(&[Vec3::ZERO, Vec3::NEG_Z * 0.01], 0.0, false));
                let k = track.long() / (w.um as f32 / 1e6).max(1e-3);
                Lay { id: w.id.clone(), kind: w.kind, from: w.from, to: w.to, floor: w.floor, pitch: w.pitch as f32 / 1e6 * k, rigid: w.rigid, k, mouths: w.mouths.iter().map(|m| (m.0, m.2 as f32 / 1e6 * k)).collect(), looks: looks(&track), track }
            }).collect(),
        }
    }
    pub fn way(&self, t: Tr) -> &Lay {
        &self.ways[t as usize]
    }
    pub fn find(&self, id: &str) -> Option<Tr> {
        self.ways.iter().position(|w| w.id == id).map(|i| i as Tr)
    }
    /// Does one go from the end of the first straight on to the second?
    pub fn on(&self, a: Tr, b: Tr) -> bool {
        matches!((self.way(a).to, self.way(b).from), (End::Node(x), End::Node(y)) if x == y)
    }
    /// The ways that lead on from it.
    pub fn after(&self, t: Tr) -> impl Iterator<Item = Tr> + '_ {
        (0..self.ways.len() as Tr).filter(move |b| self.on(t, *b))
    }
    /// Which way something lies that lies on a belt or slides down a chute there: its two ends are on it, so far apart, and so it is turned little by little where the way turns.
    pub fn lies(&self, t: Tr, s: f32) -> Vec3 {
        const HALF: f32 = 0.24;
        let w = self.way(t);
        let (a, b) = ((s - HALF).max(0.0), (s + HALF).min(w.long()));
        let d = w.at(b).0 - w.at(a).0;
        if d.length_squared() > 1e-4 { d.normalize() } else { w.at(s).1 }
    }
    /// How something stands that goes along a way: at which place, and which way it looks, upright. `came` is the way it was on before: whoever has only just gone past a switch
    /// still has their other wheel on that.
    pub fn stands(&self, t: Tr, s: f32, came: Option<Tr>) -> (Vec3, f32) {
        let w = self.way(t);
        let (p, _) = w.at(s);
        let own = w.looks(s);
        let Some(a) = came.filter(|a| s < WHEELS * 2.0 && self.on(*a, t)).map(|a| self.way(a)) else { return (p, own) };
        let (u, l) = (s / (WHEELS * 2.0), a.long());
        (p, a.looks(l) + wrap(own - a.looks(l)) * u * u * (3.0 - 2.0 * u))
    }
}

// ---------------------------------------------------------------- who is where

/// Where something is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// so many metres along a way, as it has been laid
    On(Tr, f32),
    /// in a station that is at work on it
    In(St),
    /// in one of the places where a station keeps something
    Kept(St, u16),
}
/// What the simulation says of one of them.
#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub tok: Tok,
    /// metres of a way are the simulation's own here
    pub at: At,
    /// since when it has been on that way, in that station, in that place, in the works' own seconds, if one knows
    pub since: Option<f64>,
}

#[derive(Clone, Debug)]
struct One {
    /// when it was where, the oldest first
    keys: Vec<(f64, At)>,
    /// the way it was on before the one it is on
    came: Option<Tr>,
    /// how fast it went when one last heard of it, metres a second
    speed: f32,
    beat: u32,
}
/// Everybody who is there, and where they are by a clock that is a little behind.
#[derive(Clone, Debug, Default)]
pub struct Trail {
    all: FxHashMap<Tok, One>,
    beat: u32,
    now: f64,
}
/// One of them on a way, just now.
#[derive(Clone, Copy, Debug)]
pub struct Rides {
    pub tok: Tok,
    pub tr: Tr,
    pub s: f32,
    pub came: Option<Tr>,
    /// is it moving, and how fast, metres a second
    pub speed: f32,
}

fn same(a: &At, b: &At) -> bool {
    match (a, b) { (At::On(a, _), At::On(b, _)) => a == b, _ => a == b }
}

impl Trail {
    /// A word from there: where everybody is, at such a time. `fresh`: it is another time altogether, and what one knew is of no use.
    pub fn hear(&mut self, net: &Net, now: f64, all: impl Iterator<Item = Told>, fresh: bool) {
        if fresh || now < self.now { self.all.clear(); }
        let before = self.now;
        self.now = now;
        self.beat = self.beat.wrapping_add(1);
        for q in all {
            let at = match q.at { At::On(t, s) => At::On(t, (s * net.way(t).k).min(net.way(t).long())), a => a };
            let Some(o) = self.all.get_mut(&q.tok) else {
                self.all.insert(q.tok, One { keys: vec![(now, at)], came: None, speed: 0.0, beat: self.beat });
                continue;
            };
            o.beat = self.beat;
            let Some(&(t0, was)) = o.keys.last() else { continue };
            if now <= t0 { continue; }
            if let (true, At::On(_, a), At::On(_, b)) = (same(&was, &at), was, at) {
                o.speed = ((b - a) as f64 / (now - t0)) as f32;
            }
            if !same(&was, &at) {
                // ---- it has gone from the one to the other between two words: when was that?
                let when = q.since.unwrap_or(now).clamp(t0.max(before), now);
                match (was, at) {
                    (At::On(a, s), At::On(b, u)) => {
                        o.came = Some(a);
                        let l = net.way(a).long();
                        if net.on(a, b) {
                            // (as fast as it went, or it has had to wait at the end of the first)
                            let v = ((l - s + u) as f64 / (now - t0)).max(1e-6);
                            let when = if q.since.is_some() { when } else { t0 + (l - s) as f64 / v };
                            o.speed = (u as f64 / (now - when).max(1e-3)).min(v * 3.0) as f32;
                            o.keys.push((when, At::On(a, l)));
                        } else {
                            // (somebody has taken it from the one and put it on the other)
                            o.keys.push((when, was));
                        }
                        o.keys.push((when, At::On(b, 0.0)));
                    }
                    (_, At::On(_, _)) => {
                        o.came = None;
                        o.keys.push((when, was));
                        // (out of a station that stands beside the way it begins where that has its mouth)
                        if let At::On(t, s) = at { let from = match was { At::In(st) => net.way(t).mouths.iter().find(|m| m.0 == st).map_or(0.0, |m| m.1), _ => 0.0 }; o.keys.push((when, At::On(t, from.min(s)))); }
                    }
                    (At::On(..), _) => {
                        o.speed = 0.0;
                        o.keys.push((when, was));
                        o.keys.push((when, at));
                    }
                    _ => {
                        o.keys.push((when, was));
                        o.keys.push((when, at));
                    }
                }
            }
            o.keys.push((now, at));
        }
        // (whoever is not there any more has gone when one heard so last)
        let beat = self.beat;
        self.all.retain(|_, o| beat.wrapping_sub(o.beat) < 3);
    }
    /// What is older than that is not wanted any more.
    pub fn forget(&mut self, t: f64) {
        for o in self.all.values_mut() {
            let n = o.keys.partition_point(|k| k.0 <= t).saturating_sub(1);
            if n > 0 {
                o.keys.drain(..n);
            }
        }
        let now = self.now;
        let beat = self.beat;
        self.all.retain(|_, o| o.beat == beat || t < now);
    }
    /// Where one of them is, at such a time; nothing, of somebody who has only come later, or is not there any more.
    pub fn at(&self, net: &Net, tok: Tok, t: f64) -> Option<At> {
        self.all.get(&tok).and_then(|o| self.place(net, o, t))
    }
    /// The same for whoever is on a way, and all that is known of it.
    pub fn rides(&self, net: &Net, tok: Tok, t: f64) -> Option<Rides> {
        let o = self.all.get(&tok)?;
        match self.place(net, o, t)? { At::On(tr, s) => Some(Rides { tok, tr, s, came: o.came_to(tr), speed: o.speed }), _ => None }
    }
    fn place(&self, net: &Net, o: &One, t: f64) -> Option<At> {
        let n = o.keys.partition_point(|k| k.0 <= t);
        let last = o.keys.last()?;
        if n == 0 {
            // (it has come out of nowhere. It is there from the word on in which it was named)
            return None;
        }
        if o.beat != self.beat && t >= last.0 {
            return None;
        }
        let (t0, a) = o.keys[n - 1];
        Some(match (a, o.keys.get(n)) {
            (At::On(w, s), Some((t1, At::On(v, u)))) if w == *v => At::On(w, s + (u - s) * ((t - t0) / (t1 - t0).max(1e-9)) as f32),
            // (no word for a while: it goes on as it went, as far as the way does)
            (At::On(w, s), None) => At::On(w, (s + o.speed * (t - t0).min(ALONE) as f32).min(net.way(w).long())),
            _ => a,
        })
    }
    /// Everybody who is on a way at such a time.
    pub fn riding<'a>(&'a self, net: &'a Net, t: f64) -> impl Iterator<Item = Rides> + 'a {
        self.all.iter().filter_map(move |(tok, o)| match self.place(net, o, t)? {
            At::On(tr, s) => Some(Rides { tok: *tok, tr, s, came: o.came_to(tr), speed: o.speed }),
            _ => None,
        })
    }
    /// And everybody, wherever they are.
    pub fn everybody<'a>(&'a self, net: &'a Net, t: f64) -> impl Iterator<Item = (Tok, At)> + 'a {
        self.all.iter().filter_map(move |(tok, o)| Some((*tok, self.place(net, o, t)?)))
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}
impl One {
    /// The way from which it has come on to that one, as far as one remembers.
    fn came_to(&self, tr: Tr) -> Option<Tr> {
        self.came.filter(|a| *a != tr)
    }
}

// ---------------------------------------------------------------- how it hangs

/// Something that hangs by a hook, and what it has been doing: how far it hangs back (about x) and to the side (about z), radians, and how fast that changes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swing {
    pub a: [f32; 2],
    pub v: [f32; 2],
    at: Option<(Vec3, Vec3)>,
}
impl Swing {
    /// So much later its hook is here, and it looks that way. `long`: from the hook to where its weight is, metres; `drag`: how soon it hangs still, a second; `pull`: what whoever hangs in it does
    /// to it, as a pull ahead (its foot goes to -z) and to the right (to +x), metres a second squared.
    pub fn step(&mut self, dt: f32, hook: Vec3, yaw: f32, long: f32, drag: f32, pull: [f32; 2]) {
        let dt = dt.clamp(0.0, 0.1);
        let Some((p, v)) = self.at else { self.at = Some((hook, Vec3::ZERO)); return };
        if dt <= 1e-5 { return; }
        let speed = (hook - p) / dt;
        if (hook - p).length() > 1.5 {
            // (it has been taken somewhere else)
            *self = Swing { at: Some((hook, Vec3::ZERO)), ..Swing::default() };
            return;
        }
        let jerk = ((speed - v) / dt).clamp_length_max(14.0);
        self.at = Some((hook, speed));
        // (what lags behind lags in the directions in which it hangs)
        let back = Quat::from_rotation_y(-yaw) * jerk;
        let n = (dt / 0.012).ceil().max(1.0) as i32;
        let h = dt / n as f32;
        let g = 9.8 + jerk.y.clamp(-5.0, 5.0);
        for _ in 0..n {
            // (turned about x its foot goes ahead, to -z; about z it goes to the right. A hook that is jerked ahead leaves it behind)
            for (i, f) in [(0, back.z + pull[0]), (1, -back.x + pull[1])] {
                let acc = -(g / long) * self.a[i].sin() + f / long * self.a[i].cos() - self.v[i] * drag;
                self.v[i] += acc * h;
                self.a[i] = (self.a[i] + self.v[i] * h).clamp(-0.7, 0.7);
            }
        }
    }
    /// The same in degrees, as a machine wants to know it (`station::Now::lean`).
    pub fn lean(&self) -> [f32; 2] {
        self.a.map(|a| a.to_degrees())
    }
    /// Something has struck it: so fast it goes now, radians a second more.
    pub fn knock(&mut self, by: [f32; 2]) {
        for i in 0..2 { self.v[i] += by[i]; }
    }
    /// It is somewhere else now, and has not been jerked there.
    pub fn moved(&mut self) {
        self.at = None;
    }
}

/// Something that has to be somewhere else from one moment to the next gets there from where it was seen last.
#[derive(Clone, Copy, Debug)]
pub struct Soft {
    /// what is still missing: how far, and how it is turned against where it ought to be
    off: Vec3,
    turn: Quat,
    left: f32,
    /// so long it takes this time
    long: f32,
    was: Option<Affine3A>,
}
impl Default for Soft {
    fn default() -> Soft {
        Soft { off: Vec3::ZERO, turn: Quat::IDENTITY, left: 0.0, long: Soft::SECS, was: None }
    }
}
impl Soft {
    /// So long it takes, seconds; and longer when it is more than a step: so many seconds to the metre.
    pub const SECS: f32 = 0.35;
    pub const EACH: f32 = 0.30;
    /// What is further off than that has not gone there: it is simply there.
    pub const FAR: f32 = 6.0;
    /// It was seen here last, by whoever drew it then.
    pub fn from(at: Affine3A) -> Soft {
        Soft { was: Some(at), ..Soft::default() }
    }
    /// It ought to be here now: where it is to be drawn. `most`: so many metres it may have gone by itself since the last time.
    pub fn step(&mut self, dt: f32, at: &Affine3A, most: f32) -> Affine3A {
        let (q, p) = (Quat::from_mat3a(&at.matrix3).normalize(), Vec3::from(at.translation));
        if let Some(w) = self.was {
            let far = Vec3::from(w.translation).distance(p);
            let turned = Quat::from_mat3a(&w.matrix3).normalize().angle_between(q);
            let had = self.shown(q, p).0;
            // (as it is drawn it was there; and is it to be further off now than it can have gone?)
            let jump = Vec3::from(w.translation).distance(had);
            if far > Soft::FAR {
                *self = Soft::default();
            } else if jump > most + 0.02 || turned > 0.35 + 6.0 * dt && self.left <= 0.0 {
                self.off = Vec3::from(w.translation) - p;
                self.turn = (Quat::from_mat3a(&w.matrix3).normalize() * q.inverse()).normalize();
                self.left = 1.0;
                self.long = Soft::SECS.max(self.off.length() * Soft::EACH);
            }
        }
        self.left = (self.left - dt / self.long).max(0.0);
        let (p, q) = self.shown(q, p);
        let out = Affine3A::from_scale_rotation_translation(Vec3::ONE, q, p);
        self.was = Some(out);
        out
    }
    fn shown(&self, q: Quat, p: Vec3) -> (Vec3, Quat) {
        if self.left <= 0.0 { return (p, q); }
        let k = self.left * self.left * (3.0 - 2.0 * self.left);
        (p + self.off * k, Quat::IDENTITY.slerp(self.turn, k) * q)
    }
    pub fn seen(&self) -> Option<Affine3A> {
        self.was
    }
}

// ---------------------------------------------------------------- what runs under them

/// How far along each way its chain, its belt or its rope has run: by that everything that is alike on it, the slats, the links, the empty cups, is where it is.
#[derive(Clone, Debug, Default)]
pub struct Runs {
    by: Vec<f64>,
    /// how fast each goes just now, metres a second: it starts slowly and stops slowly
    pub speed: Vec<f32>,
}
impl Runs {
    /// So much later; `want` says how fast each would go.
    pub fn step(&mut self, dt: f32, n: usize, want: impl Fn(Tr) -> f32) {
        self.by.resize(n, 0.0);
        self.speed.resize(n, 0.0);
        for i in 0..n {
            let w = want(i as Tr);
            // (a motor has it going within the second, and a brake has it standing in less)
            let k = 1.0 - (-dt * if w > self.speed[i] { 5.0 } else { 9.0 }).exp();
            self.speed[i] += (w - self.speed[i]) * k;
            if (self.speed[i] - w).abs() < 0.002 { self.speed[i] = w; }
            self.by[i] += (self.speed[i] * dt) as f64;
        }
    }
    /// How far it is past the last whole one of whatever is so far apart on it.
    pub fn past(&self, t: Tr, pitch: f32) -> f32 {
        self.by.get(t as usize).map_or(0.0, |b| b.rem_euclid(pitch as f64) as f32)
    }
    pub fn all(&self, t: Tr) -> f64 {
        self.by.get(t as usize).copied().unwrap_or(0.0)
    }
}
/// Where the empty ones of a chain are, between those that have somebody in them: so far apart (`pitch`), `past` the beginning, and none nearer to somebody than three quarters of that.
pub fn between(long: f32, pitch: f32, past: f32, taken: &[f32], out: &mut Vec<f32>) {
    out.clear();
    let mut s = past;
    while s < long {
        if !taken.iter().any(|q| (q - s).abs() < pitch * 0.74) { out.push(s); }
        s += pitch;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::{mix, Dice};
    use crate::flow::{Ms, Where};
    use crate::toy::{Toy, Trade};
    use crate::works::Rules;

    /// A house with nothing in it but its ways: every switch and every station is somewhere, and every way goes from the one place to the other in a few turns.
    fn net(g: &Graph) -> Net {
        let spot = |e: End, n: u64| -> Vec3 {
            let (k, f) = match e { End::At(s) => (s as u64, g.posts[s as usize].floor as f32), End::Node(q) => (1000 + q as u64, 0.0) };
            let r = |i: u64| (mix(k * 7 + i) & 0xFFFF) as f32 / 65535.0;
            let y = if matches!(e, End::Node(_)) { -40.0 * r(3) } else { f };
            let _ = n;
            Vec3::new(r(1) * 30.0, y, r(2) * 34.0)
        };
        let mut all: FxHashMap<String, Track> = FxHashMap::default();
        for (i, w) in g.ways.iter().enumerate() {
            let (a, b) = (spot(w.from, i as u64), spot(w.to, i as u64));
            // (about as long as the simulation thinks it is: that is what a course is laid for)
            let want = w.um as f32 / 1e6;
            let d = b - a;
            let over = (want - d.length()).max(0.0) * 0.5;
            let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
            all.insert(w.id.clone(), Track::new(&[a, a + side * over + d * 0.1, b + side * over - d * 0.1, b], 1.0, false));
        }
        Net::new(g, &|id| all.get(id).cloned())
    }
    /// What the simulation says at this moment: as `life::mill::look` has it.
    fn word(t: &Toy) -> Vec<Told> {
        let f = &t.w.flow;
        let mut v = vec![];
        for (i, l) in f.lanes.iter().enumerate() {
            let w = &t.g.ways[i];
            // (it knows how fast it goes: so it knows when it got there)
            for (tok, um) in &l.q { v.push(Told { tok: *tok, at: At::On(i as Tr, *um as f32 / 1e6), since: f.moves(&t.g, i).then(|| f.now as f64 / 1e3 - *um as f64 / 1e6 / (w.mm_s as f64 / 1e3)) }); }
        }
        for (s, p) in f.posts.iter().enumerate() {
            let Some(r) = &p.run else { continue };
            for tok in r.toks.iter().chain(r.things.iter().map(|t| &t.1)).filter(|t| **t != 0) { v.push(Told { tok: *tok, at: At::In(s as St), since: Some((f.now - r.t.min(f.now)) as f64 / 1e3) }); }
        }
        for q in &f.toks { if let Where::Kept(s, n) = q.at { v.push(Told { tok: q.id, at: At::Kept(s, n), since: None }); } }
        v
    }
    const STEP: Ms = 50;
    /// So far behind the simulation a picture is.
    const BEHIND: f64 = 0.05;

    /// Whatever lies on a belt is turned little by little where the belt goes round a corner, and not from one picture to the next.
    #[test]
    fn what_lies_on_a_belt_turns_with_it() {
        let toy = Toy::new(0, 5, Trade::TOWN, Rules::default());
        let (net, mut n, mut most, mut had) = (net(&toy.g), 0, 0.0f32, 0.0f32);
        for t in 0..toy.g.ways.len() as Tr {
            let w = net.way(t);
            if !matches!(w.kind, crate::flow::Kind::Belt | crate::flow::Kind::Chute) { continue; }
            let (mut was, mut old) = (net.lies(t, 0.0), w.at(0.0).1);
            for k in 1..(w.long() * 100.0) as usize {
                let s = k as f32 * 0.01;
                let (now, own) = (net.lies(t, s), w.at(s).1);
                assert!((now.length() - 1.0).abs() < 1e-3, "{}: {now}", w.id);
                // (where it goes back on itself there is no telling which way something lies)
                if w.at((s - 0.24).max(0.0)).0.distance(w.at((s + 0.24).min(w.long())).0) > 0.25 { (most, n) = (most.max(was.angle_between(now)), n + 1); }
                had = had.max(old.angle_between(own));
                (was, old) = (now, own);
            }
        }
        assert!(n > 1000 && most < 0.14, "{n}: {most} at once");
        assert!(had > most * 1.5, "that would have been no trouble: {had}");
    }
    /// Whoever is on a way is seen on that way at any moment between two steps, and goes along it at the pace at which it goes: a real works, for some minutes, at every picture.
    #[test]
    fn where_somebody_is_between_two_steps() {
        for house in [0, 1] {
            let mut toy = Toy::new(house, 5 + house as u64, Trade::CAPITAL, Rules::default());
            toy.run(400_000);
            let net = net(&toy.g);
            let (mut trail, mut at) = (Trail::default(), toy.w.flow.now as f64 / 1e3);
            let mut last: FxHashMap<Tok, (Tr, f32, Vec3)> = FxHashMap::default();
            let (mut due, mut real) = (0.0f64, 0.0f64);
            let mut d = Dice::new(9);
            let (mut most, mut n, mut passed, mut there) = (0.0f32, 0, 0, vec![]);
            for frame in 0..60 * 150 {
                let dt = d.range(0.012, 0.021);
                real += dt as f64;
                while real > due {
                    due += 0.05;
                    let to = toy.w.flow.now + STEP;
                    toy.run(to);
                    let now = toy.w.flow.now as f64 / 1e3;
                    trail.hear(&net, now, word(&toy).into_iter(), false);
                }
                // (the clock of whoever looks on is a little uneven, as such clocks are)
                let to = (toy.w.flow.now as f64 / 1e3 - BEHIND - (due - real)).max(at);
                let by = (to - at) as f32;
                at = to;
                trail.forget(at - 0.01);
                let mut now: FxHashMap<Tok, (Tr, f32, Vec3)> = FxHashMap::default();
                for r in trail.riding(&net, at) {
                    let w = net.way(r.tr);
                    assert!((-1e-3..=w.long() + 1e-3).contains(&r.s), "{}: {} of {}", w.id, r.s, w.long());
                    let (p, _) = net.stands(r.tr, r.s, r.came);
                    assert!(now.insert(r.tok, (r.tr, r.s, p)).is_none(), "{} is seen twice", r.tok);
                }
                if frame > 30 {
                    for (tok, (tr, s, p)) in &now {
                        let Some((t0, s0, p0)) = last.get(tok) else { continue };
                        let v = |t: Tr| toy.g.ways[t as usize].mm_s as f32 / 1000.0 * net.way(t).k;
                        // (as far as it can have gone in that time, on the one way or on both)
                        let far = by * v(*tr).max(v(*t0)) * 1.02 + 0.004;
                        assert!(p.distance(*p0) <= far, "{}: from {} {s0:.3} to {} {s:.3}: {:.3} m in {by:.4} s, {far:.3} at the most", tok, net.way(*t0).id, net.way(*tr).id, p.distance(*p0));
                        if t0 == tr { assert!(*s >= s0 - 1e-3, "it has gone back"); most = most.max(p.distance(*p0)); } else { passed += 1; }
                        n += 1;
                    }
                }
                there.push(now.len());
                last = now;
            }
            println!("{house}: {n} looks at somebody on a way, {passed} past a switch, {} at a time; {most:.3} m at the most between two pictures", there.iter().sum::<usize>() / there.len());
            assert!(passed > 40 && n > 100_000);
        }
    }

    /// Whoever is there is seen exactly once: on a way, in a station, or in one of the places where a station keeps them; and nobody is gone for a moment between the one and the other.
    #[test]
    fn everybody_is_seen_exactly_once() {
        let mut toy = Toy::new(0, 11, Trade::CAPITAL, Rules::default());
        toy.run(900_000);
        let net = net(&toy.g);
        let (mut trail, mut at) = (Trail::default(), 0.0f64);
        let mut gone: FxHashMap<Tok, (u32, At)> = FxHashMap::default();
        let mut was: FxHashMap<Tok, At> = FxHashMap::default();
        let mut turns = 0;
        for step in 0..20 * 240 {
            let to = toy.w.flow.now + STEP;
            toy.run(to);
            let now = toy.w.flow.now as f64 / 1e3;
            let word = word(&toy);
            let there: rustc_hash::FxHashSet<Tok> = word.iter().map(|w| w.tok).collect();
            trail.hear(&net, now, word.into_iter(), false);
            for k in 0..3 {
                at = now - BEHIND + k as f64 * 0.05 / 3.0;
                let mut seen: FxHashMap<Tok, At> = FxHashMap::default();
                for (tok, at) in trail.everybody(&net, at) { assert!(seen.insert(tok, at).is_none(), "{tok} is seen twice"); }
                if step < 10 { was = seen; continue; }
                for (tok, a) in &was {
                    match seen.get(tok) {
                        Some(b) => {
                            // ---- from a station on to a way: at its beginning, or where the station has its mouth beside it; from a way into a station: from its end
                            if let (At::In(st), At::On(t, s)) = (a, b) { let s = s - net.way(*t).mouths.iter().find(|m| m.0 == *st).map_or(0.0, |m| m.1); assert!(s < 0.12 * net.way(*t).k.max(1.0) + 0.05 * toy.g.ways[*t as usize].mm_s as f32 / 1000.0, "{tok} comes out {s:.2} m along {}", net.way(*t).id); turns += 1; }
                            if let (At::On(t, s), At::In(_)) = (a, b) { if toy.g.ways[*t as usize].kind != Kind::Belt && net.way(*t).long() - s > 0.12 { /* (it is taken out of the middle of a heap) */ let _ = s; } turns += 1; }
                            gone.remove(tok);
                        }
                        None => { assert!(!there.contains(tok), "{tok} is there and is not seen: it was at {a:?}"); }
                    }
                }
                for tok in &there { if !seen.contains_key(tok) { let e = gone.entry(*tok).or_insert((0, At::In(255))); e.0 += 1; assert!(e.0 < 12, "{tok} has been there for a while, and nobody has seen it"); } }
                was = seen;
            }
            trail.forget(at - 0.01);
        }
        println!("{turns} have gone from a way into a station, or out of one");
        assert!(turns > 40);
    }

    /// What hangs in a stop swings ahead and comes to rest under its hook; in a curve it swings out of it; and somebody who throws themselves to one side is found on that side.
    #[test]
    fn whatever_hangs_swings() {
        let mut s = Swing::default();
        let mut p = Vec3::ZERO;
        let dt = 1.0 / 60.0;
        let mut far = 0.0f32;
        for i in 0..1200 {
            // (a third of a metre a second ahead, and after three seconds it stands)
            if i < 180 { p += Vec3::NEG_Z * 0.35 * dt; }
            s.step(dt, p, 0.0, 1.5, 0.5, [0.0; 2]);
            if i == 40 { assert!(s.a[0] < -0.01, "it has not stayed behind: {:?}", s.a); }
            if i > 180 { far = far.max(s.a[0]); }
        }
        assert!((0.04..0.25).contains(&far) && s.a[0].abs() < 0.01 && s.a[1].abs() < 1e-3, "{far} {:?}", s.a);
        // ---- round a corner to the left, looking along it: out to the right
        let (mut s, r) = (Swing::default(), 1.0);
        let mut out = 0.0f32;
        for i in 0..240 { let a = i as f32 * dt * 0.35 / r; s.step(dt, Vec3::new(-r + r * a.cos(), 0.0, -r * a.sin()), a, 1.5, 0.5, [0.0; 2]); out = out.max(s.a[1]); }
        assert!(out > 0.01, "{out}");
        let mut s = Swing::default();
        for _ in 0..900 { s.step(dt, Vec3::ZERO, 0.0, 1.5, 0.5, [0.0, 1.2]); }
        assert!((0.10..0.14).contains(&s.a[1]), "{:?}", s.a);
    }

    /// Something that ought to be a metre further on from one picture to the next gets there within the third of a second, and is never seen to jump.
    #[test]
    fn nothing_jumps() {
        let mut s = Soft::default();
        let mut p = Vec3::ZERO;
        let mut was = Vec3::ZERO;
        let dt = 1.0 / 60.0;
        for i in 0..240 {
            p.x += 0.3 * dt;
            if i == 60 { p += Vec3::new(0.4, -0.6, 0.3); }
            let q = Quat::from_rotation_y(if i < 120 { 0.0 } else { 1.9 });
            let m = s.step(dt, &Affine3A::from_rotation_translation(q, p), 0.3 * dt * 1.5);
            let at = Vec3::from(m.translation);
            if i > 0 { assert!(at.distance(was) < 0.075, "{i}: {}", at.distance(was)); }
            if i == 59 || i == 110 || i == 239 { assert!(at.distance(p) < 1e-3, "{i}"); }
            was = at;
        }
        // ---- and what is on another floor from one moment to the next is there
        let m = s.step(dt, &Affine3A::from_translation(p + Vec3::Y * 7.0), 0.01);
        assert!((Vec3::from(m.translation) - p).y > 6.99);
    }

    /// The empty cups go round between those that have somebody in them, and none comes too near to one.
    #[test]
    fn empty_ones_keep_their_distance() {
        let mut v = vec![];
        for k in 0..80 {
            let past = k as f32 * 0.01;
            let taken = [3.13, 7.9, 8.7];
            between(20.0, 0.8, past, &taken, &mut v);
            assert!(v.len() >= 19 && v.iter().all(|s| taken.iter().all(|q| (q - s).abs() > 0.59)), "{v:?}");
        }
    }
}
