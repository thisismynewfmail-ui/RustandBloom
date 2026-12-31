//! What goes on in a nest from one moment to the next: the rail goes round with whoever hangs on it, the machines take people off it and make something of them, bearers carry them to where they are to be, the crane puts
//! them away in the combs and takes them out again; and somebody decides, all the while, what is to become of whom ([`Nest::decides`]).
//!
//! Nothing here is on a timetable. Every machine that has nothing to do looks for something; every place that is empty is filled if there is anybody for it; whoever is worn out by what they have been made into is
//! taken out of it, mended, and made into something else. What there is too little of just now ([`Stock`]) makes everything slower, and is therefore what they look to first.
//!
//! It is the same clockwork for the nest one stands in and for one that is three countries away: only the steps are longer there. All of it is in the nest's own room (`civ/own/nest/numbers.rs`) and in seconds of its own.

use super::{At, Bench, Call, Held, Nest, Then, CRANE};
use crate::civ::own::nest::{plan, walk, Form, Works};
use crate::life::person::Id;
use crate::rng::Rng;
use bloom_mill::nest::score;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// How fast the rail goes, and whatever carries people about on the floor, with somebody and without, metres a second.
pub const RAIL: f32 = 0.5;
const LOADED: f32 = 1.5;
const EMPTY: f32 = 2.3;
/// How long it takes to pick somebody up, or to put them down.
pub const LIFT: f32 = 2.6;
/// How fast one walks on a lead who does not want to go there.
pub const LED: f32 = 1.05;
/// How long somebody waits for whoever is to lead them before one of the bearers is sent instead, seconds.
pub const PATIENT: f32 = 150.0;
/// How much of its pace a machine has as long as nobody stands at its desk.
pub const UNMANNED: f32 = 0.62;

/// Something that has been done to somebody, for whoever keeps their diary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hap {
    /// weighed, and their line read
    Read(Id),
    /// nothing of theirs is with them any more
    Stripped(Id),
    Formed(Id, Form),
    Undone(Id),
    /// in their place now
    Seated(Id, Form),
    /// so many stones have run into the box
    Lodes(u32),
    /// undone, and somebody wants her out of there
    Freed(Id),
}

/// What there is of what the nest lives on. The first four are levels, from nought to one; the others are heaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stock {
    /// what is breathed into the great duct
    pub air: f32,
    /// what the bricks in the stoke give off
    pub heat: f32,
    pub light: f32,
    /// how well the choir counts
    pub count: f32,
    /// metres of cord on the reels, and stones that nobody has fetched from the hopper yet
    pub cord: f32,
    pub lodes: f32,
    /// what has been taken off people and lies there: it goes into the fire, if somebody carries it (`toil.rs`)
    pub husks: f32,
    /// all the stones there have ever been, and the lines that have been read
    pub stones: u32,
    pub lines: u32,
}

/// One that carries people: six legs, a bed, two arms. The last of them has no legs and goes on rails over the combs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bearer {
    pub at: [f32; 3],
    /// which way it stands
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub job: Option<Job>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub who: Id,
    pub then: Then,
    /// 0 on the way there, 1 picks them up, 2 carries them, 3 puts them down
    pub leg: u8,
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// how far it has come on this leg, and how far that is: metres, or seconds
    pub done: f32,
    pub long: f32,
}

/// The way over the combs, so far along it: up, across, and down.
pub fn crane_way(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let top = a.y.max(b.y).max(-45.6);
    let v = [a, Vec3::new(a.x, top, a.z), Vec3::new(b.x, top, b.z), b];
    let all: f32 = v.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = all * t.clamp(0.0, 1.0);
    for w in v.windows(2) {
        let l = w[0].distance(w[1]);
        if left <= l { return w[0].lerp(w[1], left / l.max(1e-4)) }
        left -= l;
    }
    b
}
fn crane_long(a: Vec3, b: Vec3) -> f32 {
    let top = a.y.max(b.y).max(-45.6);
    (top - a.y) + (a.x - b.x).hypot(a.z - b.z) + (top - b.y)
}
/// Where whatever carries people stops before a place that is theirs.
pub fn before(f: Form, n: u16) -> Vec3 {
    let l = plan();
    let Some(s) = l.seats(f).get(n as usize) else { return Vec3::new(48.0, -37.0, 45.0) };
    let p = Vec3::from(s.translation);
    let floor = |p: Vec3| crate::civ::own::nest::numbers::FLOORS[walk::floor(p.y)] as f32 + 1.0;
    match f {
        // (the crane draws the whole tray out)
        Form::Celled => s.transform_point3(Vec3::new(0.0, 0.92, 0.0)) + Vec3::new(0.0, 0.0, if (p.z - 15.0).abs() < 2.0 && p.z < 15.0 || (p.z - 25.0).abs() < 2.0 && p.z < 25.0 { -2.6 } else { 2.6 }),
        Form::Hearted => Vec3::new(p.x, floor(p), p.z + 4.6),
        Form::Reeded => Vec3::new(p.x, p.y - 0.0, p.z + if p.z < 63.5 { -1.7 } else { 1.7 }),
        _ => { let q = s.transform_point3(Vec3::new(0.0, 0.0, -1.7)); Vec3::new(q.x, floor(p), q.z) }
    }
}

impl Nest {
    /// How fast everything goes just now: as somebody has set it, as fast as the heart beats, and as well as it is aired.
    pub fn quick(&self) -> f32 {
        let heart = if self.held.values().any(|h| h.at == At::Seat(Form::Hearted, 0)) { 1.0 - 0.85 * self.desk.calm } else { 0.22 };
        (self.desk.pace * heart * (0.45 + 0.55 * self.stock.air)).clamp(0.0, 2.5)
    }
    /// How long it takes to set: longer if it is cold.
    fn sets(&self) -> f32 {
        1.45 - 0.45 * self.stock.heat
    }
    /// Metres a second, and against the clock if it has been told to.
    pub fn rail_goes(&self) -> f32 {
        RAIL * self.desk.rail * self.quick()
    }
    /// How far round one of the racks is.
    pub fn rack_at(&self, n: u16, ahead: f32) -> f32 {
        let l = plan();
        let k = l.racks().max(1);
        (self.round + (self.rail_goes() * ahead) as f64 + n as f64 * l.long as f64 / k as f64).rem_euclid(l.long as f64) as f32
    }
    /// The racks that went by a place on the rail between two moments.
    fn went_by(&self, hook: f32, was: f64, d: f64) -> impl Iterator<Item = u16> + use<> {
        let l = plan();
        let (long, k) = (l.long as f64, l.racks().max(1));
        let pitch = long / k as f64;
        // (backwards is forwards from where it came to)
        let (from, d) = if d < 0.0 { (was + d, -d) } else { (was, d) };
        let x = (hook as f64 - from).rem_euclid(long);
        let n = (d / pitch).ceil() as i64;
        (0..=n).filter_map(move |j| { let i = (x / pitch).floor() as i64 - j; let e = x - i as f64 * pitch; (d > 0.0 && e < d).then(|| i.rem_euclid(k as i64) as u16) })
    }
    pub fn on_rack(&self, n: u16) -> Option<Id> {
        self.held.iter().find(|h| h.1.at == At::Rack(n)).map(|h| *h.0)
    }
    /// Who has a place, whoever is on the way to it included.
    pub fn in_seat(&self, f: Form, n: u16) -> Option<Id> {
        self.held.iter().find(|h| h.1.at == At::Seat(f, n)).map(|h| *h.0).or_else(|| self.bearers.iter().filter_map(|b| b.job).find(|j| j.then == Then::Seat(f, n)).map(|j| j.who)).or_else(|| self.calls.iter().find(|c| c.then == Then::Seat(f, n)).map(|c| c.who))
    }
    pub fn free_seat(&self, f: Form, r: &mut Rng) -> Option<u16> {
        let v: Vec<u16> = (0..plan().seats(f).len() as u16).filter(|n| self.in_seat(f, *n).is_none()).collect();
        (!v.is_empty()).then(|| *r.pick(&v))
    }
    /// How many there are in a form, and how many are to be.
    pub fn have(&self, f: Form) -> usize {
        self.held.values().filter(|h| h.form == Some(f) && h.next.is_none_or(|n| n == f) || h.next == Some(f)).count()
    }
    /// How many of a form it would like to have, with as many people as there are.
    pub fn wants(&self, f: Form) -> f32 {
        let l = plan();
        let share = |f: Form| self.desk.want[f as usize] * l.seats(f).len() as f32;
        if matches!(f, Form::Caged | Form::Celled | Form::Jarred) { return 0.0 }
        let all: f32 = Form::ALL.iter().filter(|g| !matches!(g, Form::Caged | Form::Celled | Form::Jarred)).map(|g| share(*g)).sum();
        // (some always hang on the rail, and a few lie in the combs)
        let there = self.held.len() as f32 * 0.70;
        share(f) * (there / all.max(1.0)).min(1.0)
    }

    /// Everything goes on for so many seconds.
    pub fn step(&mut self, dt: f32, r: &mut Rng, out: &mut Vec<Hap>) {
        self.time += dt as f64;
        let k = self.quick();
        let (was, d) = (self.round, (self.rail_goes() * dt) as f64);
        self.round = (was + d).rem_euclid(plan().long as f64);
        for w in Works::ALL { self.runs(w, dt * k, was, d, out); }
        for i in 0..self.bearers.len() { self.carries(i, dt * (0.4 + 0.6 * k.min(1.4)), out); }
        self.toils(dt);
        self.plates_turn(dt);
        self.plays(dt, r);
        self.walks_in(dt, out);
        self.walks_to_the_cages(dt);
        self.forgets(dt);
        self.serves(dt, out);
        self.next_thought -= dt;
        if self.next_thought <= 0.0 {
            self.next_thought = 1.6;
            self.decides(r);
            self.sends_the_helmets(r);
        }
        self.sends();
    }

    /// One machine.
    fn runs(&mut self, w: Works, dt: f32, was: f64, d: f64, out: &mut Vec<Hap>) {
        let hook = plan().stand(w).and_then(|s| s.hook);
        let b = self.benches[w as usize];
        let Some(id) = b.who else {
            // ---- nobody is in it: whoever comes by on the rail and is meant for this
            let Some(h) = hook.filter(|_| b.on && b.awaits.is_none() && !matches!(w, Works::Hang | Works::Undo)) else { return };
            let by: Vec<u16> = self.went_by(h, was, d).collect();
            for n in by {
                let Some(id) = self.on_rack(n) else { continue };
                if self.meant_for(w, id) {
                    self.benches[w as usize] = Bench { who: Some(id), back: false, t: 0.0, runs: b.runs + 1, ..b };
                    self.held_mut(id).at = At::In(w);
                    return;
                }
            }
            return;
        };
        if !b.on { return }
        let step = dt * b.pace / (score::lasts(w) * if w.makes().is_some() || w == Works::Undo { self.sets() } else { 1.0 });
        // (with nobody at its desk it feels its way)
        let step = if self.manned >> w as u32 & 1 == 1 { step } else { step * UNMANNED };
        // (and with nothing left to put on anybody it waits for whoever brings something)
        let step = if b.parts < 0.05 && w.makes().is_some() && !b.back { step * super::toil::EMPTY_HANDED } else { step };
        let t = (b.t + if b.back { -step } else { step }).clamp(0.0, 1.0);
        self.benches[w as usize].t = t;
        // ---- it closes; it opens
        let (on, off) = score::WORK;
        if !b.back && b.t < off && t >= off {
            match w {
                Works::Count => { self.held_mut(id).read = true; self.stock.lines += 1; out.push(Hap::Read(id)); }
                Works::Table => { self.held_mut(id).bare = true; out.push(Hap::Stripped(id)); }
                Works::Hang => self.benches[w as usize].parts = (b.parts - super::toil::USES * 0.5).max(0.0),
                _ => if let Some(f) = w.makes() { let now = self.time; self.benches[w as usize].parts = (b.parts - super::toil::USES).max(0.0); let h = self.held_mut(id); (h.form, h.since) = (Some(f), now); self.tally.made += 1; out.push(Hap::Formed(id, f)); }
            }
        }
        if b.back && b.t > on && t <= on {
            let h = self.held_mut(id);
            h.last = h.form.take();
            self.tally.undone += 1;
            self.stock.husks = (self.stock.husks + 1.0).min(60.0);
            out.push(Hap::Undone(id));
        }
        // ---- done: whoever is to come for them is called
        if !b.back && t >= 1.0 {
            match w {
                Works::Hang => { let Some(h) = hook else { return }; let n = self.went_by(h, was, d).find(|n| self.on_rack(*n).is_none()); if let Some(n) = n { self.held_mut(id).at = At::Rack(n); self.benches[w as usize].who = None; } }
                Works::Count => { self.benches[w as usize].who = None; self.held_mut(id).at = At::Led(Works::Table, -1.0); }
                _ => if !self.called(id) {
                    let then = self.place_for(id);
                    self.calls.push(Call { who: id, then, since: self.time });
                }
            }
        }
        // ---- somebody wants her out of there: as soon as what was on her is off, or as soon as she has been taken down, if there was nothing
        if self.held.get(&id).is_some_and(|h| h.out && (b.back && t <= on || !b.back && t >= 1.0 && h.form.is_none())) {
            let b = &mut self.benches[w as usize];
            (b.who, b.back) = (None, false);
            let h = self.held_mut(id);
            (h.at, h.out, h.next) = (At::Loose, false, None);
            out.push(Hap::Freed(id));
            return;
        }
        if b.back && t <= 0.0 {
            match hook {
                Some(h) => { let n = self.went_by(h, was, d).find(|n| self.on_rack(*n).is_none()); if let Some(n) = n { self.held_mut(id).at = At::Rack(n); self.benches[w as usize].who = None; } }
                None => if !self.called(id) { self.calls.push(Call { who: id, then: Then::Bench(Works::Hang), since: self.time }) }
            }
        }
    }
    /// Is that where somebody on the rail is to go?
    fn meant_for(&self, w: Works, id: Id) -> bool {
        let Some(h) = self.held.get(&id) else { return false };
        if h.out { return w == Works::Let }
        let Some(f) = h.next else { return false };
        // (what has no machine at the rail is taken down under the stair, and carried)
        match Works::of(f).filter(|w| score::railed(*w)) { Some(q) => q == w, None => w == Works::Let }
    }
    /// Where somebody goes who is done with here.
    fn place_for(&mut self, id: Id) -> Then {
        let h = &self.held[&id];
        let mut r = Rng::new(crate::rng::hash(self.time.to_bits(), &[id as i64]));
        if h.out { return Then::Bench(Works::Undo) }
        match (h.form, h.next) {
            (Some(f), _) if h.at != At::In(Works::Table) => match self.free_seat(f, &mut r) { Some(n) => Then::Seat(f, n), None => Then::Bench(Works::Undo) },
            (None, Some(f)) if h.at == At::In(Works::Let) => match Works::of(f) { Some(w) => Then::Bench(w), None => self.free_seat(f, &mut r).map_or(Then::Bench(Works::Hang), |n| Then::Seat(f, n)) },
            _ => Then::Bench(Works::Hang),
        }
    }
    pub fn called(&self, id: Id) -> bool {
        self.calls.iter().any(|c| c.who == id) || self.bearers.iter().any(|b| b.job.is_some_and(|j| j.who == id))
    }
    pub(super) fn held_mut(&mut self, id: Id) -> &mut Held {
        self.held.entry(id).or_default()
    }

    // ------------------------------------------------------------- what carries them

    /// Whoever has nothing to carry takes up what has been called for the longest.
    fn sends(&mut self) {
        let mut k = 0;
        while k < self.calls.len() {
            let c = self.calls[k];
            let Some(h) = self.held.get(&c.who) else { self.calls.remove(k); continue };
            // (whoever goes about under a helmet is waited for until she is back where she stands)
            if self.toil.contains_key(&c.who) { k += 1; continue }
            let crane = matches!(h.at, At::Seat(Form::Celled, _)) || matches!(c.then, Then::Seat(Form::Celled, _));
            // (whatever they are carried to has to be free, and is kept for them)
            if let Then::Bench(w) = c.then {
                let b = &self.benches[w as usize];
                if !b.on || b.who.is_some() || b.awaits.is_some_and(|a| a != c.who) { k += 1; continue }
            }
            let from = if crane { self.holds(c.who, 0.0).map_or(Vec3::ZERO, |h| h.at.transform_point3(Vec3::Y * 0.92)) + if let At::Seat(Form::Celled, n) = h.at { before(Form::Celled, n) - Vec3::from(plan().seats(Form::Celled)[n as usize].transform_point3(Vec3::Y * 0.92)) } else { Vec3::ZERO } } else { self.reached_at(h.at) };
            let free = if crane { [CRANE].into_iter().find(|i| self.bearers[*i].job.is_none()) } else { (0..CRANE).filter(|i| self.bearers[*i].job.is_none()).min_by(|a, b| Vec3::from(self.bearers[*a].at).distance_squared(from).total_cmp(&Vec3::from(self.bearers[*b].at).distance_squared(from))) };
            let Some(i) = free else { k += 1; continue };
            if let Then::Bench(w) = c.then { self.benches[w as usize].awaits = Some(c.who); }
            let at = Vec3::from(self.bearers[i].at);
            self.bearers[i].job = Some(Job { who: c.who, then: c.then, leg: 0, from: at.to_array(), to: from.to_array(), done: 0.0, long: self.how_far(i, at, from) });
            self.calls.remove(k);
        }
    }
    fn how_far(&self, i: usize, a: Vec3, b: Vec3) -> f32 {
        if i == CRANE { crane_long(a, b) } else { walk::far(a, b) }.max(0.1)
    }
    /// Where one gets at somebody.
    fn reached_at(&self, at: At) -> Vec3 {
        let l = plan();
        match at {
            At::Seat(f, n) => before(f, n),
            At::In(w) => l.stand(w).map_or(Vec3::ZERO, |s| s.cradle),
            At::On(i) => Vec3::from(self.bearers[i as usize].at),
            _ => Vec3::new(48.0, -37.0, 45.0),
        }
    }
    fn carries(&mut self, i: usize, dt: f32, out: &mut Vec<Hap>) {
        let Some(mut j) = self.bearers[i].job else { return };
        if !self.held.contains_key(&j.who) { self.bearers[i].job = None; return }
        j.done += dt * match j.leg { 0 => EMPTY, 2 => LOADED, _ => 1.0 };
        let way = |j: &Job| { let (a, b, t) = (Vec3::from(j.from), Vec3::from(j.to), j.done / j.long.max(1e-3)); if i == CRANE { crane_way(a, b, t) } else { walk::on_the_way(a, b, t) } };
        if matches!(j.leg, 0 | 2) {
            let (was, at) = (Vec3::from(self.bearers[i].at), way(&j));
            self.bearers[i].at = at.to_array();
            // (it turns as it goes, and not on the spot)
            let d = at - was;
            if i != CRANE && d.x.hypot(d.z) > 1e-4 {
                let want = (-d.x).atan2(-d.z);
                let off = (want - self.bearers[i].yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                self.bearers[i].yaw += off.clamp(-3.0 * dt, 3.0 * dt);
            }
        }
        if j.done >= j.long {
            match j.leg {
                0 => { (j.leg, j.done, j.long) = (1, 0.0, LIFT); }
                1 => {
                    // ---- they have them: the place they were in is free
                    if let At::In(w) = self.held[&j.who].at { self.benches[w as usize].who = None; }
                    self.held_mut(j.who).at = At::On(i as u8);
                    let to = match j.then { Then::Seat(f, n) => before(f, n), Then::Bench(w) => plan().stand(w).map_or(Vec3::ZERO, |s| if i == CRANE { s.room().transform_point3(score::moment(w, 1.0).at.transform_point3(Vec3::Y * 0.92)) } else { s.cradle }) };
                    let at = Vec3::from(self.bearers[i].at);
                    (j.leg, j.done, j.from, j.to, j.long) = (2, 0.0, at.to_array(), to.to_array(), self.how_far(i, at, to));
                }
                2 => { (j.leg, j.done, j.long) = (3, 0.0, LIFT); }
                _ => {
                    match j.then {
                        Then::Seat(f, n) => {
                            let now = self.time;
                            let h = self.held_mut(j.who);
                            (h.at, h.form, h.next, h.since) = (At::Seat(f, n), Some(f), None, now);
                            out.push(Hap::Seated(j.who, f));
                        }
                        Then::Bench(w) => {
                            // (whoever comes with something round them has come to be rid of it)
                            // (a cage is nothing that one has round one)
                            if self.held[&j.who].form == Some(Form::Caged) { self.held_mut(j.who).form = None; }
                            let back = (self.held[&j.who].form.is_some() || w == Works::Undo) && !matches!(w, Works::Hang);
                            let b = &mut self.benches[w as usize];
                            (b.who, b.awaits, b.back, b.t) = (Some(j.who), None, back, if back { 1.0 } else { 0.0 });
                            b.runs += 1;
                            self.held_mut(j.who).at = At::In(w);
                        }
                    }
                    self.bearers[i].job = None;
                    return;
                }
            }
        }
        self.bearers[i].job = Some(j);
    }
    /// Whoever is brought in on a lead.
    fn walks_in(&mut self, dt: f32, _: &mut Vec<Hap>) {
        let v: Vec<(Id, Works, f32)> = self.held.iter().filter_map(|h| if let At::Led(w, t) = h.1.at { Some((*h.0, w, t)) } else { None }).collect();
        for (id, w, t) in v {
            let (a, b) = self.led_from_to(id, w);
            if t < 0.0 {
                // ---- nobody goes anywhere before there is somebody to lead them; and if nobody comes, one of the bearers does
                let on = self.led.contains(&id);
                let t = if on { 0.0 } else { t + dt / PATIENT * if self.coming.contains(&id) { 0.2 } else { 1.0 } };
                if on || t < 0.0 { self.held_mut(id).at = At::Led(w, t); continue }
                if w == Works::Count {
                    let h = self.held_mut(id);
                    (h.at, h.form) = (At::Seat(Form::Caged, h.cage), Some(Form::Caged));
                    if !self.called(id) { self.calls.push(Call { who: id, then: Then::Bench(w), since: self.time }); }
                } else { self.held_mut(id).at = At::Led(w, 0.0); }
                continue
            }
            let t = t + dt * LED / walk::far(a, b).max(1.0);
            if t < 1.0 { self.held_mut(id).at = At::Led(w, t); continue }
            self.held_mut(id).at = At::Led(w, 1.0);
            let q = &mut self.benches[w as usize];
            if q.on && q.who.is_none() { (q.who, q.back, q.t, q.awaits) = (Some(id), false, 0.0, None); q.runs += 1; self.held_mut(id).at = At::In(w); }
        }
    }
    pub(super) fn led_from_to(&self, id: Id, w: Works) -> (Vec3, Vec3) {
        let l = plan();
        let front = |w: Works| l.stand(w).map_or(Vec3::ZERO, |s| s.room().transform_point3(Vec3::new(0.0, 0.0, if w == Works::Table { -2.8 } else { -2.6 })));
        let from = if w == Works::Count { before(Form::Caged, self.held.get(&id).map_or(0, |h| h.cage)) } else { front(Works::Count) };
        (from, front(w))
    }

    // ------------------------------------------------------------- what comes of it

    fn serves(&mut self, dt: f32, out: &mut Vec<Hap>) {
        let l = plan();
        let mut n = [0.0f32; 15];
        let care = self.desk.care;
        for h in self.held.values_mut() {
            match h.at {
                At::Seat(f, _) => { n[f as usize] += 1.0 - 0.5 * h.wear; h.wear = (h.wear + dt * wears(f) * (1.5 - care)).clamp(0.0, 1.0); }
                // (it is a rest, of a sort)
                At::Rack(_) => h.wear = (h.wear - dt * 0.00030).max(0.0),
                _ => {}
            }
        }
        let k = (dt / 25.0).min(1.0);
        let of = |f: Form, enough: f32| (n[f as usize] / (l.seats(f).len() as f32 * enough)).min(1.0);
        let s = &mut self.stock;
        s.air += (of(Form::Reeded, 0.5) - s.air) * k;
        s.heat += (of(Form::Cubed, 0.4) - s.heat) * k;
        s.light += (of(Form::Lamped, 0.5) - s.light) * k;
        s.count += (of(Form::Voiced, 0.6) - s.count) * k;
        s.cord = (s.cord + dt * n[Form::Spun as usize] * 0.020).min(400.0);
        // (the stones grow as fast as the air is warm, and the belt takes them to the hopper)
        let was = s.lodes;
        s.lodes += dt * n[Form::Tapped as usize] * 0.0045 * (0.5 + 0.5 * s.heat) * self.desk.belt;
        let whole = s.lodes.floor() - was.floor();
        if whole >= 1.0 { s.stones += whole as u32; out.push(Hap::Lodes(whole as u32)); }
        if s.lodes >= 64.0 { s.lodes -= 64.0 }
    }

    /// What is to become of whom: this is all the thinking there is to it, a little every other second.
    fn decides(&mut self, r: &mut Rng) {
        let l = plan();
        // ---- somebody from the yard, if the scales are free
        let count = self.benches[Works::Count as usize];
        let yard = self.held.values().filter(|h| matches!(h.at, At::Seat(Form::Caged, _))).count();
        if count.on && count.who.is_none() && count.awaits.is_none() && !self.held.values().any(|h| matches!(h.at, At::Led(..))) && !self.calls.iter().any(|c| c.then == Then::Bench(Works::Count)) {
            // (as long as there are not many of them nobody is in a hurry: they are to calm down first)
            // (and as long as there is somebody hanging about, or lying in the combs, a few are left where they are: it is as well to have some by the gate)
            let spare = self.held.values().filter(|h| matches!(h.at, At::Seat(Form::Celled, _)) || matches!(h.at, At::Rack(_)) && h.next.is_none()).count();
            let waits = if yard > 14 { 45.0 } else if yard > 8 { 240.0 } else if spare > 10 { 9000.0 } else { 900.0 };
            if let Some((id, n)) = self.held.iter().filter_map(|h| if let At::Seat(Form::Caged, n) = h.1.at { Some((*h.0, n, h.1.since)) } else { None }).min_by(|a, b| a.2.total_cmp(&b.2)).filter(|q| self.time - q.2 > waits).map(|q| (q.0, q.1)) {
                let h = self.held_mut(id);
                (h.at, h.cage, h.form) = (At::Led(Works::Count, -1.0), n, None);
            }
        }
        // ---- whoever hangs there and nobody has thought of yet
        let need = |s: &Nest, f: Form| { let w = s.wants(f); if w < 0.5 { 0.0 } else { ((w - s.have(f) as f32) / w).clamp(0.0, 1.0) } };
        let racks = l.racks();
        let hung = self.held.values().filter(|h| matches!(h.at, At::Rack(_))).count();
        let going = self.rail_goes();
        for w in Works::ALL {
            // a machine that could begin, or is all but done with undoing somebody, takes whoever comes by soonest and is any good for it
            let f = match w { Works::Let => None, _ => match w.makes().filter(|_| score::railed(w)) { Some(f) => Some(f), None => continue } };
            let b = self.benches[w as usize];
            let free = b.on && b.awaits.is_none() && (b.who.is_none() || b.back && b.t < 0.40);
            let sent = self.held.values().any(|h| matches!(h.at, At::Rack(_)) && h.next.is_some_and(|n| match f { Some(f) => n == f, None => Works::of(n).is_none_or(|q| !score::railed(q)) }));
            if !free || sent || f.is_some_and(|f| need(self, f) <= 0.0) { continue }
            let Some(hook) = l.stand(w).and_then(|s| s.hook) else { continue };
            let mut best: Option<(f32, Id, Form)> = None;
            for (id, h) in &self.held {
                let At::Rack(n) = h.at else { continue };
                if h.next.is_some() { continue }
                // (whoever is worn out is put right first; and what is left over goes to where there is no machine at the rail)
                let to = match f {
                    Some(f) if h.wear < 0.72 && h.last != Some(f) => f,
                    Some(_) => continue,
                    None if h.wear > 0.42 && self.held.values().filter(|q| q.form == Some(Form::Jarred) || q.next == Some(Form::Jarred)).count() < l.seats(Form::Jarred).len() => Form::Jarred,
                    None => match [Form::Hearted, Form::Cubed, Form::Shown].into_iter().find(|f| need(self, *f) > 0.0 && Works::of(*f).is_none_or(|w| self.benches[w as usize].on)) { Some(f) if h.last != Some(f) => f, _ if hung as f32 > racks as f32 * 0.50 && self.benches[Works::Comb as usize].on => Form::Celled, _ => continue },
                };
                let far = (hook - self.rack_at(n, 0.0)).rem_euclid(l.long);
                let far = if going < 0.0 { l.long - far } else { far };
                let worth = h.apt(to) * 40.0 + 14.0 * r.f32() - far;
                if best.is_none_or(|b| worth > b.0) { best = Some((worth, *id, to)); }
            }
            if let Some((_, id, to)) = best { self.held_mut(id).next = Some(to); }
        }
        if self.calls.len() > 6 { return }
        // ---- a machine that has nothing to do takes back whoever has been longest in what it makes; and there is one that takes back everything
        let on_the_way = |s: &Nest, w: Works| s.calls.iter().any(|c| c.then == Then::Bench(w)) || s.held.values().any(|h| h.next.is_some_and(|f| Works::of(f) == Some(w)));
        for w in Works::ALL {
            let f = w.makes().filter(|f| !matches!(f, Form::Celled));
            if f.is_none() && w != Works::Undo { continue }
            let b = self.benches[w as usize];
            if !b.on || b.who.is_some() || b.awaits.is_some() || on_the_way(self, w) { continue }
            // (as long as there are too few of something nobody is taken out of it who can still go on)
            let enough = Form::ALL.map(|g| self.have(g) as f32 >= self.wants(g) * 0.85);
            let done = |h: &Held| match h.at {
                At::Seat(Form::Jarred, _) => f == Some(Form::Jarred) && h.wear < 0.12,
                At::Seat(Form::Caged | Form::Celled, _) => false,
                At::Seat(g, _) => (f == Some(g) && h.wear > 0.20 || f.is_none() && h.wear > 0.34) && (enough[g as usize] || h.wear > 0.80),
                _ => false,
            };
            let Some(id) = self.held.iter().filter(|h| !h.1.kept && done(h.1) && !self.called(*h.0)).max_by(|a, b| a.1.wear.total_cmp(&b.1.wear)).map(|h| *h.0) else { continue };
            self.calls.push(Call { who: id, then: Then::Bench(w), since: self.time });
            if self.calls.len() > 6 { return }
        }
        // ---- and if there is too little of something, somebody is fetched out of the combs
        let short = Form::ALL.iter().any(|f| need(self, *f) > 0.12);
        let idle = self.held.values().filter(|h| matches!(h.at, At::Rack(_)) && h.next.is_none()).count();
        if (short && idle < 6 || hung < racks * 2 / 5) && !on_the_way(self, Works::Comb) && self.benches[Works::Comb as usize].who.is_none() {
            let v: Vec<Id> = self.held.iter().filter(|h| matches!(h.1.at, At::Seat(Form::Celled, _)) && !self.called(*h.0)).map(|h| *h.0).collect();
            if !v.is_empty() { self.calls.push(Call { who: *r.pick(&v), then: Then::Bench(Works::Comb), since: self.time }); }
        }
    }
}

/// How fast each of them wears whoever is in it, a second. (Nobody has ever been worn out by it altogether: a line that ends in here is a line lost.)
fn wears(f: Form) -> f32 {
    match f {
        Form::Caged | Form::Celled => -0.00035,
        Form::Jarred => -1.0 / 150.0,
        Form::Shown | Form::Hearted => 0.00006,
        Form::Balled | Form::Leaved | Form::Posted | Form::Cubed => 0.00012,
        Form::Lamped => 0.00014,
        Form::Voiced | Form::Spun | Form::Helmed => 0.00018,
        Form::Tapped | Form::Reeded => 0.00022,
    }
}
