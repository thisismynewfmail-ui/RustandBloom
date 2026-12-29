//! What moves in a great house by its beat, all at once, and not each for itself. A town works has none of it; there [`Graph::gears`] is empty, and `flow.rs` never comes here.
//!
//! * **Rings that are never filled** ([`Ring`]). As many may be on one as it says; that holds for whoever wants on to it, and for nobody who comes back to it out of one of its own machines.
//! * **Wheels** ([`Wheel`], [`Turn`]). So many hooks on a ring that turns as a whole: by one hook every four beats. Whoever is on a hook stays on it until it goes past the switch at which they get off, and whoever
//!   wants on starts out so that they and an empty hook are at the switch in the same moment.
//! * **Walls** ([`Gang`], [`March`]). A row down, or a road up: boxes one after the other, and between them ways on which everybody goes on in the same beats of a stroke, all of them or nobody ([`along`]). If one box
//!   is not done the whole of it lets the phrase go by and tries again thirty-two beats later. A table for two leaves its box with the last four beats of the job that is done on it, and comes into the next with the first eight
//!   of that one: so a road starts out four beats after the rows and is home after twelve, and both walls hang, and fall or rise, in the same beats.
//! * **Gates.** Where something falls or rises through a track that track is shut four beats before the stroke, and is open again when everybody is in their box.
//! * **Switches** ([`Ask`]). Wherever there is more than one way on, the house is asked, and nobody goes on before it has said something. Nobody stands in a switch either: whoever has to wait for what goes past waits so
//!   far before it that nobody touches them ([`Stretch::line`]). Whoever is on a ring goes before whoever wants on to it, but not twice running; and whoever is on a ring and finds their way off full goes round once more.
//!
//! It is all worked out from where things stand and what the clock says, and nothing is added up: so a day in one piece ends as a day in twentieths of a second does.

use crate::flow::{Car, Flow, Graph, Hap, Ms, Nd, St, Stretch, Tok, Tr, Um, Where, End, NO, NOWAY};
use serde::{Deserialize, Serialize};

/// So often it is looked whether whoever waits at a switch can go on, thousandths of a second: at moments that are the same whether anybody looks at the house in between or not. (Whoever is that far before it is looked at already, so that
/// nobody has to stop who can go on.)
pub const LOOK: Ms = 200;
/// So many beats a wheel needs for a hook.
pub const HOOK: u64 = 4;
/// The gates shut so many beats before a stroke, for whoever has just gone past one has to be out of the way; and so many beats before it the bell goes. So many beats into it everybody is in their box, and the gates open; and so
/// often a wall that could not move tries again.
pub const SHUT: u64 = 8;
pub const BELL: u64 = 4;
pub const HOME: u64 = 24;
pub const AGAIN: u64 = 32;
/// And between two strokes of the same wall there are always so many at least, or nobody could get done what they have begun: whoever has fallen out of step with the others comes back into it with the stroke after the next.
pub const QUICK: u64 = 96;
/// The same for a road: so many beats after the rows it starts out, and so many later its tables are at the gates of the next boxes.
pub const AFTER: u64 = 4;
pub const ROAD_HOME: u64 = 12;
/// Something that rises through a track needs so much of it for itself, to either side.
pub const CLEAR: Um = 1_900_000;
/// Over a switch they may follow one another a little closer than on a way: a frame is a metre and six tenths wide, and a table for two a metre and eight. (On a ring on which many go round it is the switches that decide how many get
/// past in a minute.)
pub const CLOSE: [Um; 2] = [1_700_000, 1_900_000];

/// A ring that is never filled.
#[derive(Clone, Debug, Default)]
pub struct Ring {
    pub id: &'static str,
    /// its ways, once round
    pub ways: Vec<Tr>,
    /// the ways into its own machines and out of them again; and those machines. Whoever is on one or in one counts as if they were on it
    pub own: Vec<Tr>,
    pub posts: Vec<St>,
    /// with so many on it nobody new comes on
    pub limit: u16,
    /// and with so many on it and on that other one together
    pub with: Option<(u8, u16)>,
}
/// A ring that turns as a whole.
#[derive(Clone, Debug, Default)]
pub struct Wheel {
    pub id: &'static str,
    /// its ways, once round; and how far round it each of them begins, in hooks
    pub ways: Vec<Tr>,
    pub from: Vec<f64>,
    pub hooks: u16,
    /// it goes on by a hook so many beats after the others do
    pub after: u64,
    /// in which order hooks go past its switches between one click and the next: numbers in `ways`
    pub(crate) order: Vec<usize>,
}
/// A row or a road: what goes on by a box in the same stroke.
#[derive(Clone, Debug, Default)]
pub struct Gang {
    pub id: &'static str,
    /// its ways, from the first to the last; and its boxes
    pub ways: Vec<Tr>,
    pub posts: Vec<St>,
    /// so many beats from one stroke to the next
    pub every: u64,
    /// tables for two go up it, and not frames down
    pub road: bool,
    /// the switches that have to be clear for it
    pub gates: Vec<Nd>,
}
/// All of it, for one house.
#[derive(Clone, Debug, Default)]
pub struct Gears {
    pub rings: Vec<Ring>,
    pub wheels: Vec<Wheel>,
    pub gangs: Vec<Gang>,
    // ---- found once, for whoever asks at every step. By way: its ring, its wheel, its gang; and whether it is one of the ways between a ring and its own machines
    ring_of: Vec<u8>,
    own_of: Vec<u8>,
    wheel_of: Vec<u8>,
    gang_of: Vec<u8>,
    // by switch: the ways into it and out of it; which wheel goes past there, and which of its ways begins there; and the gangs for which it is shut
    into: Vec<Vec<Tr>>,
    out: Vec<Vec<Tr>>,
    rim: Vec<Option<(u8, usize)>>,
    shuts: Vec<Vec<u8>>,
    // by way: whoever comes off a wall comes on to it, and one place on it is always theirs
    theirs: Vec<bool>,
    // by station: the gang to which it belongs
    box_of: Vec<u8>,
    // in this order the stations are asked what they want to do: the boxes of a row from the last to the first, so that each has got rid of whoever was in it before the next one comes
    pub(crate) order: Vec<St>,
}
impl Gang {
    /// So many beats after the others it starts out, and so many after that everybody is in their box.
    pub fn after(&self) -> u64 {
        if self.road { AFTER } else { 0 }
    }
    pub fn home(&self) -> u64 {
        if self.road { ROAD_HOME } else { HOME }
    }
    /// With which beat, after so many, it is due with all the others.
    fn next(&self, beaten: u64) -> u64 {
        let n = beaten + self.every - self.after();
        n / self.every * self.every + self.after()
    }
}
impl Gears {
    /// What there is to be known of it beforehand.
    pub fn of(rings: Vec<Ring>, wheels: Vec<Wheel>, gangs: Vec<Gang>, ways: &[Stretch], nodes: usize, posts: usize) -> Gears {
        let by = |n: usize, v: Vec<(usize, u8)>| { let mut o = vec![NO; n]; for (i, k) in v { o[i] = k; } o };
        let each = |f: &dyn Fn(usize) -> Vec<Tr>, n: usize| by(ways.len(), (0..n).flat_map(|k| f(k).into_iter().map(move |t| (t as usize, k as u8))).collect());
        let ring_of = each(&|k| rings[k].ways.clone(), rings.len());
        let own_of = each(&|k| rings[k].own.clone(), rings.len());
        let wheel_of = each(&|k| wheels[k].ways.clone(), wheels.len());
        let gang_of = each(&|k| gangs[k].ways.clone(), gangs.len());
        let (mut into, mut out) = (vec![vec![]; nodes], vec![vec![]; nodes]);
        for (i, w) in ways.iter().enumerate() {
            if let End::Node(n) = w.to { into[n as usize].push(i as Tr); }
            if let End::Node(n) = w.from { out[n as usize].push(i as Tr); }
        }
        let (mut rim, mut shuts) = (vec![None; nodes], vec![vec![]; nodes]);
        for (k, w) in wheels.iter().enumerate() { for (j, t) in w.ways.iter().enumerate() { if let End::Node(n) = ways[*t as usize].from { rim[n as usize] = Some((k as u8, j)); } } }
        for (k, a) in gangs.iter().enumerate() { for n in &a.gates { shuts[*n as usize].push(k as u8); } }
        let theirs = ways.iter().map(|w| matches!(w.from, End::Node(n) if into[n as usize].iter().any(|t: &Tr| gang_of[*t as usize] != NO))).collect();
        let box_of = by(posts, gangs.iter().enumerate().flat_map(|(k, a)| a.posts.iter().map(move |s| (*s as usize, k as u8))).collect());
        let mut order: Vec<St> = (0..posts as St).filter(|s| box_of[*s as usize] == NO).collect();
        for a in &gangs { order.extend(a.posts.iter().rev()); }
        let wheels = wheels.into_iter().map(|mut w| { let mut v: Vec<usize> = (0..w.ways.len()).collect(); v.sort_by(|a, b| w.from[*a].fract().total_cmp(&w.from[*b].fract())); w.order = v; w }).collect();
        Gears { rings, wheels, gangs, ring_of, own_of, wheel_of, gang_of, into, out, rim, shuts, theirs, box_of, order }
    }
    pub fn ring(&self, id: &str) -> Option<usize> {
        self.rings.iter().position(|r| r.id == id)
    }
    pub fn wheel(&self, id: &str) -> Option<usize> {
        self.wheels.iter().position(|r| r.id == id)
    }
    pub fn gang(&self, id: &str) -> Option<usize> {
        self.gangs.iter().position(|r| r.id == id)
    }
    /// The wheel that a way is a piece of; and the row or road that a way, or a station, belongs to.
    pub fn is_on_a_wheel(&self, t: Tr) -> Option<usize> {
        Some(self.wheel_of[t as usize]).filter(|k| *k != NO).map(|k| k as usize)
    }
    pub fn goes_with(&self, t: Tr) -> Option<usize> {
        Some(self.gang_of[t as usize]).filter(|k| *k != NO).map(|k| k as usize)
    }
    /// It goes with the walls, or turns: how far along it anybody is is not a matter of how fast it goes.
    pub(crate) fn goes_by_itself(&self, i: usize) -> bool {
        self.gang_of[i] != NO || self.wheel_of[i] != NO
    }
    pub fn stands_in(&self, s: St) -> Option<usize> {
        Some(self.box_of[s as usize]).filter(|k| *k != NO).map(|k| k as usize)
    }
    /// The ways out of a switch.
    pub fn ways_on(&self, n: Nd) -> &[Tr] {
        &self.out[n as usize]
    }
    /// What is wrong with it, in words.
    pub fn check(&self, g: &Graph) -> Vec<String> {
        let mut bad = vec![];
        for w in &self.wheels {
            // (whoever gets on at the one must not touch whoever gets off at the next: a frame is a metre and six tenths wide)
            for (k, t) in w.ways.iter().enumerate() { if g.ways[*t as usize].um < 1_600_000 { bad.push(format!("two switches of the wheel \"{}\" are too near to one another: \"{}\", its way {k}", w.id, g.ways[*t as usize].id)); } }
        }
        for r in &self.rings {
            let places: u32 = r.ways.iter().map(|t| g.ways[*t as usize].um).sum::<Um>() / g.ways[r.ways[0] as usize].pitch;
            if r.limit as u32 >= places { bad.push(format!("the ring \"{}\" has {places} places and lets {} on to it", r.id, r.limit)); }
        }
        for a in &self.gangs {
            for t in &a.ways {
                let w = &g.ways[*t as usize];
                if w.cap != 1 { bad.push(format!("\"{}\" goes with a wall, and holds {}", w.id, w.cap)); }
                if w.fall[0] + w.fall[1] > w.um { bad.push(format!("\"{}\" falls further than it goes", w.id)); }
            }
        }
        for (n, v) in self.out.iter().enumerate() {
            // (where a wheel goes past, whoever gets off has been told so beforehand)
            if self.rim[n].is_none() && v.iter().any(|t| self.gang_of[*t as usize] != NO) && v.len() > 1 { bad.push(format!("from switch {} one goes by a wall or not", g.nodes[n])); }
        }
        bad
    }
}

/// The house has to say something before it goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// somebody has come to a switch: by which way do they go on ([`Flow::turns`])? If nothing is said they wait, and it is asked again a bar or two later
    Switch(Tok, Nd),
    /// the hook on which they hang goes past a switch of its wheel, now: do they get off there ([`Flow::gets_off`])?
    Rim(Tok, Nd),
    /// so many beats have gone by since the house was set going: every eighth is told
    Beat(u64),
    /// that row, or that road, has begun to move
    Stroke(u8),
}
/// What comes next: something has happened, or something is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step { Hap(Hap), Ask(Ask) }

/// What a row or a road waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waits {
    /// somebody has stopped it, or all of them
    Hand,
    /// that box: something is still being done in it, or it has been stopped itself
    Box(St),
    /// somebody is not where they should be on that way, or it does not move
    Way(Tr),
    /// there is no room for whoever comes out at its end: that way is full
    Room(Tr),
}

/// How a wheel stands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Turn {
    /// so many hooks it has gone on, ever
    pub gone: u64,
    /// it is on its way from one click to the next
    pub goes: bool,
    /// so many of its switches have had a hook go past them since the last click
    past: u8,
    /// who hangs where; 0: nobody
    pub hook: Vec<Tok>,
    /// somebody has stopped it
    pub halt: bool,
}
/// How a row or a road stands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct March {
    /// with which beat its last stroke began, and is that still going on?
    pub since: u64,
    pub moving: bool,
    /// its gates are shut; and the bell has gone
    pub shut: bool,
    pub bell: bool,
    /// it is due again with that beat
    pub next: u64,
    /// something on it is waited for: then it goes on every so many beats, whatever the others do; 0: with the others
    pub hurry: u64,
    /// somebody has stopped it
    pub halt: bool,
    /// so many strokes it has gone, and so many times it could not
    pub gone: u32,
    pub late: u32,
}

/// How far along its way somebody is who goes with a wall, so many beats after it has started out: out to the edge in eight beats; four in which they hang there, and nothing is done; seven metres in two beats, six of them falling and
/// the last on the brake; and in again in eight. A table, which has less far to go, is at the edge in four and in again in two.
pub fn along(w: &Stretch, beats: f64, road: bool) -> Um {
    let [out, hangs, in_] = if road { [4.0, 4.0, 2.0] } else { [8.0, 4.0, 8.0] };
    let ease = |u: f64| { let u = u.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
    let falls = |u: f64| match u * 2.33 { t if t <= 0.0 => 0.0, t if t >= 2.33 => 1.0, t if t < 2.0 => 1.5 * t * t / 7.0, t => ((6.0 + 6.0 * (t - 2.0) - 9.0 * (t - 2.0) * (t - 2.0)) / 7.0).min(1.0) };
    let (a, f) = (w.fall[0] as f64, w.fall[1] as f64);
    let z = w.um as f64 - a - f;
    ((a * ease(beats / out) + f * falls((beats - out - hangs) / 2.0) + z * ease((beats - out - hangs - 2.0) / in_)).round() as Um).min(w.um)
}

impl<C> Flow<C> {
    /// Everything stands as it does before the first beat.
    pub(crate) fn is_wound_up(&mut self, q: &Gears) {
        if self.wheels.len() == q.wheels.len() && self.gangs.len() == q.gangs.len() { return; }
        self.wheels = q.wheels.iter().map(|w| Turn { hook: vec![0; w.hooks as usize], ..Turn::default() }).collect();
        // (a house may be set going at any hour)
        self.beaten = self.pulse.last(self.now).0;
        self.gangs = q.gangs.iter().map(|a| March { next: a.next(self.beaten), ..March::default() }).collect();
    }
    /// How many beats have gone by, to a hair.
    fn beats(&self) -> f64 {
        self.pulse.at(self.now)
    }
    /// The moment at which so many beats, and a share of one, will have gone by.
    fn moment(&self, beats: f64) -> Ms {
        let n = beats.floor();
        let (a, b) = (self.pulse.when(n as u64), self.pulse.when(n as u64 + 1));
        a + ((b - a) as f64 * (beats - n)).round() as Ms
    }
    /// The next beat that has not been seen to yet.
    fn next_beat(&self) -> Ms {
        self.pulse.when(self.beaten + 1)
    }
    /// Is this a beat, and has everything been done that is done on it? Then a station may begin something.
    pub(crate) fn may_begin(&self, q: &Gears, s: usize) -> bool {
        if self.pulse.last(self.now).1 != 0 { return false; }
        // (and in the walls when everybody is in their box)
        q.stands_in(s as St).is_none_or(|k| !self.gangs[k].moving)
    }

    // ------------------------------------------------------------- how many are where

    /// So many are on a ring: on its ways, on those into its machines and out of them, and in those.
    pub fn on_ring(&self, q: &Gears, r: usize) -> usize {
        let r = &q.rings[r];
        r.ways.iter().chain(&r.own).map(|t| { let l = &self.lanes[*t as usize]; l.q.len() + l.owed as usize - (l.goes && self.stays_on(q, *t)) as usize }).sum::<usize>() + r.posts.iter().filter(|s| self.posts[**s as usize].run.is_some()).count()
    }
    /// (whoever is on their way over a switch has a place kept on the way behind it: they are not to be counted twice)
    fn stays_on(&self, q: &Gears, t: Tr) -> bool {
        self.lanes[t as usize].turn.is_some_and(|to| q.ring_of[to as usize].min(q.own_of[to as usize]) == q.ring_of[t as usize].min(q.own_of[t as usize]))
    }
    /// Has it as many as it may have, for whoever is new?
    pub fn is_full(&self, q: &Gears, r: usize) -> bool {
        let n = self.on_ring(q, r);
        n >= q.rings[r].limit as usize || q.rings[r].with.is_some_and(|(o, both)| n + self.on_ring(q, o as usize) >= both as usize)
    }
    /// So many hang on a wheel.
    pub fn on_wheel(&self, k: usize) -> usize {
        self.wheels.get(k).map_or(0, |w| w.hook.iter().filter(|t| **t != 0).count())
    }

    // ------------------------------------------------------------- on the beat

    /// What is done on the beat that has just fallen. Says whether anything has been.
    pub(crate) fn on_the_beat(&mut self, g: &Graph, q: &Gears) -> bool {
        self.is_wound_up(q);
        if self.now < self.next_beat() { return self.goes_past(g, q); }
        self.beaten += 1;
        let k = self.beaten;
        for (i, w) in q.wheels.iter().enumerate() {
            if k % HOOK != w.after % HOOK { continue; }
            let goes = !self.wheels[i].halt && w.ways.iter().all(|t| self.moves(g, *t as usize));
            let t = &mut self.wheels[i];
            t.gone += t.goes as u64;
            (t.goes, t.past) = (goes, 0);
        }
        for a in 0..q.gangs.len() { self.marches(g, q, a, k); }
        // ---- whoever stands at a switch is asked for once more: a gate may have been turned meanwhile, a machine may have become free
        if k % 4 == 0 {
            for i in 0..self.lanes.len() {
                let w = &g.ways[i];
                if self.lanes[i].goes || !matches!(w.to, End::Node(n) if q.out[n as usize].len() > 1) { continue; }
                if self.lanes[i].q.first().is_some_and(|x| x.1 >= w.um - w.line) { self.lanes[i].turn = None; self.lanes[i].is_asked_again(); }
            }
        }
        if k % 8 == 0 { self.asks.push_back(Ask::Beat(k)); }
        self.hangs_them(g, q, true);
        true
    }
    /// A row, or a road, on that beat.
    fn marches(&mut self, g: &Graph, q: &Gears, a: usize, k: u64) {
        let m = &self.gangs[a];
        if m.moving {
            if k < m.since + q.gangs[a].home() { return; }
            self.gangs[a].moving = false;
            for t in &q.gangs[a].ways { self.lanes[*t as usize].rides = false; }
            for s in &q.gangs[a].posts { self.nudge(*s); }
            return;
        }
        let due = |m: &March, k: u64| k >= m.next || m.hurry > 0 && k >= m.since + m.hurry;
        let after = q.gangs[a].after();
        if (k + SHUT) % AGAIN == after {
            self.gangs[a].shut = due(m, k + SHUT) && self.is_ready(g, q, a, self.pulse.when(k + SHUT));
            if due(&self.gangs[a], k + SHUT) && !self.gangs[a].shut { self.gangs[a].late += 1; }
        } else if (k + BELL) % AGAIN == after && self.gangs[a].shut {
            self.gangs[a].bell = true;
        } else if k % AGAIN == after && self.gangs[a].bell {
            (self.gangs[a].bell, self.gangs[a].shut) = (false, false);
            if !self.is_ready(g, q, a, self.now) || !self.is_clear(g, q, a) { self.gangs[a].late += 1; return; }
            // ---- everybody who goes out at its end has a place there from now on
            for t in &q.gangs[a].ways {
                let (i, w) = (*t as usize, &g.ways[*t as usize]);
                self.lanes[i].rides = !self.lanes[i].q.is_empty();
                let End::Node(n) = w.to else { continue };
                let on = q.out[n as usize][0];
                if q.gang_of[on as usize] == a as u8 || self.lanes[i].q.is_empty() { continue; }
                (self.lanes[i].turn, self.lanes[i].goes) = (Some(on), true);
                self.lanes[on as usize].owed += 1;
            }
            let next = q.gangs[a].next(k + QUICK - 1);
            let m = &mut self.gangs[a];
            (m.since, m.moving, m.shut, m.next, m.gone) = (k, true, false, next, m.gone + 1);
            self.asks.push_back(Ask::Stroke(a as u8));
        }
    }
    /// Will everybody be done in all its boxes by then, does everybody hang where they wait, and does its end give?
    pub fn is_ready(&self, g: &Graph, q: &Gears, a: usize, by: Ms) -> bool {
        self.waits_for(g, q, a, by).next().is_none()
    }
    /// What a row, or a road, would have to wait for if it were to move at that moment; the lamps in the control room say the same.
    pub fn waits_for<'a>(&'a self, g: &'a Graph, q: &'a Gears, a: usize, by: Ms) -> impl Iterator<Item = Waits> + 'a {
        let r = &q.gangs[a];
        let done = move |s: usize| self.posts[s].run.as_ref().is_none_or(|r| by > self.now && r.long.saturating_sub(r.t) < by - self.now);
        (self.brake || self.gangs[a].halt).then_some(Waits::Hand).into_iter()
            .chain(r.posts.iter().copied().filter(move |s| !self.runs(g, *s as usize) || !done(*s as usize)).map(Waits::Box))
            .chain(r.ways.iter().copied().filter(move |t| !self.moves(g, *t as usize) || self.lanes[*t as usize].q.first().is_some_and(|x| x.1 != 0)).map(Waits::Way))
            .chain(r.ways.iter().copied().filter_map(move |t| {
                let End::Node(n) = g.ways[t as usize].to else { return None };
                let on = q.out[n as usize][0];
                (!self.lanes[t as usize].q.is_empty() && q.gang_of[on as usize] != a as u8 && !self.room(g, on)).then_some(Waits::Room(on))
            }))
    }
    /// And is nobody on the tracks through which something is to rise?
    fn is_clear(&self, g: &Graph, q: &Gears, a: usize) -> bool {
        q.gangs[a].gates.iter().all(|n| {
            let n = *n as usize;
            q.into[n].iter().filter(|t| q.gang_of[**t as usize] == NO).all(|t| { let (l, w) = (&self.lanes[*t as usize], &g.ways[*t as usize]); !l.goes && l.q.first().is_none_or(|x| x.1 <= w.um - w.line) })
                && q.out[n].iter().filter(|t| q.gang_of[**t as usize] == NO).all(|t| self.lanes[*t as usize].q.last().is_none_or(|x| x.1 >= CLEAR.min(g.ways[*t as usize].um)))
        })
    }
    /// Is a switch shut just now?
    pub fn is_shut(&self, q: &Gears, n: Nd) -> bool {
        q.shuts[n as usize].iter().any(|a| self.gangs[*a as usize].shut || self.gangs[*a as usize].moving)
    }
    /// Whoever is on a way that goes with a wall, or on a wheel, is where the clock says that they are. (Where they are on a wheel nobody asks between two beats: `all` of them only on the beat, and when somebody looks.)
    pub(crate) fn hangs_them(&mut self, g: &Graph, q: &Gears, all: bool) {
        let beats = self.beats();
        for (a, m) in self.gangs.iter().enumerate() {
            if !m.moving { continue; }
            for t in &q.gangs[a].ways {
                if !self.lanes[*t as usize].rides { continue; }
                if let Some(x) = self.lanes[*t as usize].q.first_mut() { x.1 = x.1.max(along(&g.ways[*t as usize], beats - m.since as f64, q.gangs[a].road)); }
            }
        }
        if !all { return; }
        for (k, w) in q.wheels.iter().enumerate() {
            let n = w.hooks as u64;
            let um = w.ways.iter().map(|t| g.ways[*t as usize].um as f64).sum::<f64>() / n as f64;
            let past = if self.wheels[k].goes { (beats - self.click(w)) / HOOK as f64 } else { 0.0 };
            for t in &w.ways { self.lanes[*t as usize].q.clear(); }
            for h in 0..n {
                let id = self.wheels[k].hook[h as usize];
                if id == 0 { continue; }
                let at = ((h + self.wheels[k].gone) % n) as f64 + past.clamp(0.0, 1.0);
                let at = if at >= n as f64 { at - n as f64 } else { at };
                let j = w.from.partition_point(|f| *f <= at).max(1) - 1;
                let t = w.ways[j];
                self.lanes[t as usize].q.push((id, (((at - w.from[j]) * um) as Um).min(g.ways[t as usize].um)));
                if let Some(i) = self.at(id) { self.toks[i].at = Where::On(t); }
            }
            for t in &w.ways { self.lanes[*t as usize].q.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); }
        }
    }
    /// The beat of a wheel's last click.
    fn click(&self, w: &Wheel) -> f64 {
        let n = self.beaten;
        let r = w.after % HOOK;
        if n < r { r as f64 - HOOK as f64 } else { ((n - r) / HOOK * HOOK + r) as f64 }
    }

    // ------------------------------------------------------------- the wheels

    /// When the next hook goes past a switch of a wheel, and which that is; the one after it, if this one is past already.
    fn hook_at(&self, q: &Gears, k: usize, j: usize) -> (Ms, usize) {
        let (w, t) = (&q.wheels[k], &self.wheels[k]);
        let at = w.from[j];
        let n = w.hooks as u64;
        let rank = w.order.iter().position(|x| *x == j).unwrap_or(0);
        let later = t.goes && t.past as usize > rank;
        let gone = t.gone + later as u64;
        let click = self.click(w) + if later || !t.goes { HOOK as f64 } else { 0.0 };
        (self.moment(click + HOOK as f64 * at.fract()), ((at.floor() as u64 + n * 2 - gone % n) % n) as usize)
    }
    /// Whoever hangs on a hook that has just come to a switch is asked for; and whoever has come there for an empty one is on it.
    fn goes_past(&mut self, g: &Graph, q: &Gears) -> bool {
        for (k, w) in q.wheels.iter().enumerate() {
            let past = self.wheels[k].past as usize;
            if !self.wheels[k].goes || past >= w.order.len() { continue; }
            let j = w.order[past];
            let (when, h) = self.hook_at(q, k, j);
            if self.now < when { continue; }
            self.wheels[k].past += 1;
            let End::Node(n) = g.ways[w.ways[j] as usize].from else { continue };
            let id = self.wheels[k].hook[h];
            if id != 0 { self.asks.push_back(Ask::Rim(id, n)); self.out.push_back(Hap::Past(id, n)); return true; }
            // ---- an empty one: whoever stands at the rim gets on
            for t in &q.into[n as usize] {
                let i = *t as usize;
                if q.wheel_of[i] != NO { continue; }
                let Some(id) = self.lanes[i].q.first().filter(|x| x.1 == g.ways[i].um).map(|x| x.0) else { continue };
                self.lanes[i].is_let_over();
                self.lift(id);
                self.wheels[k].hook[h] = id;
                self.tok_mut(id).at = Where::On(w.ways[j]);
                self.lanes[w.ways[j] as usize].q.push((id, 0));
                self.out.push_back(Hap::Past(id, n));
                break;
            }
            return true;
        }
        false
    }
    /// Whoever goes past there on their hook gets off by such a way, if there is room on it. Says whether.
    pub fn gets_off(&mut self, g: &Graph, id: Tok, to: Tr) -> bool {
        let Some(q) = g.gears.as_deref() else { return false };
        if !self.room(g, to) || !self.is_open(g, to) || matches!(g.ways[to as usize].from, End::Node(n) if self.is_shut(q, n)) { return false; }
        self.put(id, to);
        true
    }
    /// Somebody who is not on any way is hung on a hook of a wheel: for setting a house up. No, if somebody hangs there.
    pub fn is_hung_on(&mut self, g: &Graph, k: usize, h: usize, id: Tok) -> bool {
        let Some(q) = g.gears.as_deref() else { return false };
        self.is_wound_up(q);
        if self.wheels[k].hook[h] != 0 { return false; }
        self.lift(id);
        self.wheels[k].hook[h] = id;
        self.hangs_them(g, q, true);
        true
    }
    pub(crate) fn unhooks(&mut self, id: Tok) {
        for w in &mut self.wheels { for h in &mut w.hook { if *h == id { *h = 0; } } }
    }

    // ------------------------------------------------------------- the switches

    /// Whoever stands first at that switch goes on by such a way, as soon as there is room.
    pub fn turns(&mut self, g: &Graph, id: Tok, to: Tr) {
        let Some(Where::On(t)) = self.get(id).map(|t| t.at) else { return };
        if matches!((g.ways[t as usize].to, g.ways[to as usize].from), (End::Node(a), End::Node(b)) if a == b) && !self.lanes[t as usize].goes { self.lanes[t as usize].turn = Some(to); }
    }
    /// Is so much of the way that begins there free of everybody, and what lies behind it, if it is shorter than that?
    fn ahead(&self, g: &Graph, q: &Gears, t: Tr, need: Um) -> bool {
        let w = &g.ways[t as usize];
        if let Some(x) = self.lanes[t as usize].q.last() { return x.1 >= need; }
        if w.um >= need { return true; }
        match w.to {
            End::At(_) => true,
            End::Node(n) => {
                // (somebody is just going over that switch out of another way; or it is shut, and one would stand in it)
                if self.is_shut(q, n) || q.into[n as usize].iter().any(|o| *o != t && self.lanes[*o as usize].goes) { return false; }
                q.out[n as usize].iter().all(|o| self.ahead(g, q, *o, need - w.um))
            }
        }
    }
    /// Is anybody nearer than that behind the end of a way, on it or on what leads on to it?
    fn behind(&self, g: &Graph, q: &Gears, t: Tr, need: Um) -> bool {
        let w = &g.ways[t as usize];
        if let Some(x) = self.lanes[t as usize].q.first() { return x.1 + need > w.um; }
        if w.um >= need { return false; }
        let End::Node(n) = w.from else { return false };
        q.into[n as usize].iter().any(|o| (g.ring[n as usize] == *o || self.lanes[*o as usize].turn == Some(t)) && self.behind(g, q, *o, need - w.um))
    }
    /// Is the beginning of a way free? In a great house whoever was set down last is a pitch away, though the way be shorter than that.
    pub fn is_open(&self, g: &Graph, t: Tr) -> bool {
        match g.gears.as_deref() { Some(q) if g.ways[t as usize].car != Car::Any => self.ahead(g, q, t, g.ways[t as usize].pitch), _ => self.clear(g, t) }
    }
    /// May whoever is first on way `i` go over the switch at its end on to `to`, as things stand?
    fn may_pass(&self, g: &Graph, q: &Gears, i: usize, n: Nd, to: Tr) -> bool {
        let (w, on) = (&g.ways[i], &g.ways[to as usize]);
        let wall = q.gang_of[i] != NO;
        if !wall && self.is_shut(q, n) || self.space(g, to) <= (!wall && q.theirs[to as usize] && !on.through) as usize { return false; }
        if w.car == Car::Any && on.car == Car::Any { return self.clear(g, to); }
        let need = match w.pitch.min(on.pitch) { 2_400_000 => CLOSE[(on.car != Car::Frame) as usize], p => p } + if on.through { on.um } else { 0 };
        if !self.ahead(g, q, to, need) { return false; }
        // ---- a ring that has as many on it as it may have lets nobody new on to it
        let r = q.ring_of[to as usize];
        if r != NO && q.ring_of[i] != r && q.own_of[i] != r && self.is_full(q, r as usize) && !q.rings[r as usize].with.is_some_and(|(o, _)| q.ring_of[i] == o) { return false; }
        // ---- and who else is coming to the same switch
        if q.into[n as usize].len() < 2 { return true; }
        if q.into[n as usize].iter().any(|o| *o as usize != i && self.lanes[*o as usize].goes && q.gang_of[*o as usize] == NO) { return false; }
        let ring = g.ring[n as usize];
        if ring == NOWAY { return true; }
        if ring as usize != i {
            // (whoever has let somebody by has the next one wait for them, unless that one is past the place where they could)
            let l = &self.lanes[ring as usize];
            let waits = self.lanes[i].gave && l.q.first().is_none_or(|x| x.1 <= g.ways[ring as usize].um - g.ways[ring as usize].line);
            return waits || !self.moves(g, ring as usize) || !self.behind(g, q, ring, need + w.line);
        }
        !q.into[n as usize].iter().any(|o| {
            let (o, l) = (*o as usize, &self.lanes[*o as usize]);
            o != i && l.gave && self.at_the_line(g, o) && self.whither(g, q, o, n).is_some_and(|to| self.may_pass(g, q, o, n, to))
        })
    }
    /// Has whoever is first on a way come as far as one comes without being let over the switch?
    fn at_the_line(&self, g: &Graph, i: usize) -> bool {
        self.lanes[i].q.first().is_some_and(|x| x.1 >= g.ways[i].um - g.ways[i].line)
    }
    /// By which way whoever is first on it goes on, as far as anything has been said: where there is only one, by that.
    fn whither(&self, g: &Graph, q: &Gears, i: usize, n: Nd) -> Option<Tr> {
        let out = &q.out[n as usize];
        let to = if out.len() == 1 { out[0] } else { self.lanes[i].turn? };
        // (nobody stands at a switch of a ring: whoever finds their way off full goes round once more)
        let on = g.on[n as usize];
        Some(if on != NOWAY && g.ring[n as usize] as usize == i && to != on && !(self.room(g, to) && self.is_open(g, to)) { on } else { to })
    }
    /// Whoever is first on a way goes on over the switch at its end, if it can be. Says whether anything has come of it.
    pub(crate) fn passes(&mut self, g: &Graph, q: &Gears, i: usize) -> bool {
        let w = &g.ways[i];
        let End::Node(n) = w.to else { return false };
        let Some(&(id, um)) = self.lanes[i].q.first() else { return false };
        if q.wheel_of[i] != NO { return false; }
        if let Some((k, j)) = q.rim[n as usize] { return self.starts_out(g, q, i, k as usize, j); }
        let wall = q.gang_of[i] != NO;
        if self.lanes[i].goes {
            if um < w.um { return false; }
            let Some(to) = self.lanes[i].turn else { self.lanes[i].goes = false; return true };
            if wall && !self.clear(g, to) { return false; }
            self.lanes[to as usize].owed -= 1;
            self.lanes[i].is_let_over();
            self.put(id, to);
            self.out.push_back(Hap::Past(id, n));
            // ---- whoever waits there to get on to the ring has let one by
            if g.ring[n as usize] as usize == i && q.ring_of[i] != NO { for o in &q.into[n as usize] { if *o as usize != i && self.at_the_line(g, *o as usize) { self.lanes[*o as usize].gave = true; } } }
            return true;
        }
        // (they hang at the beginning of it until the wall moves)
        if self.now % LOOK != 0 { return false; }
        let soon = w.line + (LOOK * self.mm_s(w) as u64) as Um;
        if if wall { um < w.um } else { um + soon < w.um || !self.moves(g, i) } { return false; }
        let Some(to) = self.whither(g, q, i, n) else {
            if self.lanes[i].asks_for(id) { self.asks.push_back(Ask::Switch(id, n)); }
            return false;
        };
        if !self.may_pass(g, q, i, n, to) { return false; }
        (self.lanes[i].turn, self.lanes[i].goes) = (Some(to), true);
        self.lanes[to as usize].owed += 1;
        true
    }
    /// Whoever wants on to a wheel starts out so that they are at its rim when an empty hook is.
    fn starts_out(&mut self, g: &Graph, q: &Gears, i: usize, k: usize, j: usize) -> bool {
        if self.lanes[i].goes || !self.moves(g, i) || !self.at_the_line(g, i) { return false; }
        let (when, h) = self.hook_at(q, k, j);
        if self.now + self.comes(g, i) != when || self.wheels[k].hook[h] != 0 || !self.wheels[k].goes { return false; }
        self.lanes[i].goes = true;
        true
    }
    /// So long whoever waits before a switch needs to get to it.
    fn comes(&self, g: &Graph, i: usize) -> Ms {
        (g.ways[i].line as u64).div_ceil(self.mm_s(&g.ways[i]) as u64)
    }
    /// How far whoever is first on a way may go as things stand: to its end, or as far as one waits.
    pub(crate) fn as_far_as(&self, w: &Stretch, i: usize) -> Um {
        if self.lanes[i].goes || !matches!(w.to, End::Node(_)) { w.um } else { w.um - w.line }
    }
    /// How long until something of all this is due.
    pub(crate) fn is_due(&self, g: &Graph, q: &Gears) -> Ms {
        let mut next = self.next_beat().min((self.now / LOOK + 1) * LOOK);
        for (k, w) in q.wheels.iter().enumerate() {
            let t = &self.wheels[k];
            if !t.goes { continue; }
            if let Some(j) = w.order.get(t.past as usize) { next = next.min(self.hook_at(q, k, *j).0); }
            for (j, t) in w.ways.iter().enumerate() {
                let End::Node(n) = g.ways[*t as usize].from else { continue };
                for i in q.into[n as usize].iter().map(|t| *t as usize).filter(|i| q.wheel_of[*i] == NO && !self.lanes[*i].goes && self.at_the_line(g, *i)) {
                    let at = self.hook_at(q, k, j).0.saturating_sub(self.comes(g, i));
                    if at > self.now { next = next.min(at); }
                }
            }
        }
        next.saturating_sub(self.now)
    }
}
