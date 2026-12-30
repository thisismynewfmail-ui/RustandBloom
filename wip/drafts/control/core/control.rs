//! The master desk of a great works (`bloom_mill::station::control`): everything there is in the house can be had hold of from there, by whoever stands in the cabin and is let.
//!
//! A command takes effect in the same moment. What the machine does with it, its shoe, its plug, its pipe, comes a beat later and is only what is seen of it ([`Mill::is_shown`]): nobody waits for a lever that has already gone
//! over. What has been done is written down by her who types, whoever has done it ([`Paper`]); at the end of a shift she reads out how many, and one can tear it off.
//!
//! * *A station.* Its own desk, with every lever there is on it (`own_hands.rs`): whoever stands here stands there as well ([`Stage::is_at_the_master_desk`]).
//! * *A row, a road, a wheel, a ring, a way, the brake, a storey, a main:* the levers of [`Lever`], held or let go ([`Stage::holds_from_the_desk`]).
//! * *The beat:* the wheel turns the clock of the house, and at the next beat everything that has begun is drawn out anew ([`Society::the_beat_is_set`]).
//! * *Somebody:* is sent elsewhere ([`Stage::sends_from_the_desk`]), as far as there is a way; or up and out, and then somebody else goes down in their place, for the scales are to balance ([`Stage::lets_go_from_the_desk`]).
//! * *Stop everything,* and *blackout*.
//!
//! The Foreman hangs over all that. Whom he does not trust he does not let; and for some things he wants to be told twice ([`Stage::has_leave_up_there`]).
//!
//! When nobody is there things go on: he does something now and then, on the same paper, and mostly he is right ([`Society::the_desk_goes_on`]).

use super::own_hands::Counter;
use super::talk::{pick, times, Known};
use super::taste::Bent;
use super::touch::Touch;
use super::{slips, Errand, Id, It, Letter, Lever, Mill, Order, Place};
use crate::civ::own::mill::layout;
use crate::life::hands::{Then, Verb};
use crate::life::person::{Deed, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::tidings::Tone;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::flow::{circuit, End, Graph, Ms, St, Tok, Tr, Where, BEAT};
use bloom_mill::plan;
use bloom_mill::plan_great::{FLOORS, LEFT, RIGHT, ROWS};
use bloom_mill::pulse::WHEEL;
use bloom_mill::score::Voice;
use bloom_mill::station::{self, control};
use bloom_mill::works::{Offer, What};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// The sorts of command there are, by the words of the machine that plays them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Does { Look, Hold, Go, Set, Send, Main, Wheel, Dark, Stop, Count, No, His }
impl Does {
    pub const ALL: [Does; 12] = [Does::Look, Does::Hold, Does::Go, Does::Set, Does::Send, Does::Main, Does::Wheel, Does::Dark, Does::Stop, Does::Count, Does::No, Does::His];
    pub fn id(self) -> &'static str {
        control::MAKE.options[self as usize].id
    }
    /// At the end of a shift: so many of those. Nothing, for what is not counted.
    fn counted(self) -> &'static str {
        match self {
            Does::Look => "Looked at", Does::Hold => "Held", Does::Go => "Let go on", Does::Set => "Set going", Does::Send => "Sent elsewhere", Does::Main => "Mains thrown", Does::Wheel => "The beat turned", Does::Dark => "Blackouts",
            Does::Stop => "Everything stopped", Does::No => "Refused", Does::Count | Does::His => "",
        }
    }
}
/// A line of what she types: when, whose hand it was, what sort of thing, and what it says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Typed {
    pub at: f64,
    pub by: Id,
    pub does: Does,
    pub words: String,
}
/// Something the machine has still to show: what, and about what (`bloom_mill::station::control`, "What the numbers of a job mean").
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shows {
    pub does: u8,
    pub place: u8,
    pub kind: u8,
    pub many: u32,
    pub much: f32,
    pub by: Id,
}
/// What there is on the master desk: the paper, the count of the shift, and what whoever stood there has begun that takes its time.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paper {
    /// the oldest first; and how many there have ever been
    pub lines: Vec<Typed>,
    pub typed: u32,
    /// of which shift the count is, and how often each sort of thing has been done in it
    pub shift: i64,
    pub count: Vec<(Does, u32)>,
    /// what has been read out last, line by line: it hangs there until somebody tears it off, or the next one comes
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub read: Vec<String>,
    /// who has been sent where, and is not there yet
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sent: Vec<(Tok, String)>,
    /// what is still to be shown
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shows: Vec<Shows>,
    /// how the desk stood when it showed something last, as long as there is something still to be shown (`Now::show`, and where the wheel of the beat stands)
    #[serde(skip)]
    pub stood: Option<([u32; 4], f32)>,
    /// when he has last done something of his own accord, by the works' own clock; and the seven levers of the lamps are down
    pub his: Ms,
    pub dark: bool,
}
/// So many lines are kept; what is older has run into the basket.
const LINES: usize = 120;
/// So many things wait at the most to be shown.
const WAITS: usize = 3;
/// With so many of the house's own minutes between them he does something himself.
const EVERY: Ms = 95_000;
/// So often one of those who work there goes up to the wheel, by the works' own clock, and for so long.
const UP: Ms = 1_620_000;
const THERE: Ms = 300_000;
/// Where whoever stands at the wheel of the beat stands, and what they have before them, in the room of the machine.
pub const AT_THE_WHEEL: ([f32; 3], [f32; 3]) = ([3.30, 0.0, 0.0], [4.20, 1.50, 0.0]);
/// Whoever stands there and wants it all the same has to say so within so many seconds.
const TWICE: f64 = 14.0;
/// The machines to which one can say how much is to go in at once: they are fed by weight.
pub const BY_WEIGHT: [&str; 5] = ["shredder", "hopper", "furnace", "magnet", "jaws"];
/// Tokens from here on are not tokens: the front of a machine that one can stand to, `FRONT | station`.
pub const FRONT: Tok = 0xFFE0_0000;
/// What goes all at once and can be held so, by a place that never changes ([`Lever`]): besides the rows and roads (`control::GANGS`) the two wheels, and the rings.
pub const WHEELS: [&str; 2] = ["great", "small"];
pub const RINGS: [&str; 5] = ["ring7", "square", "floor", "river", "ring0"];

/// Which column and which side a box of the walls is: "C21 right", as it is painted on it. What does not stand in a wall has only its storey.
pub fn address(g: &Graph, id: &str) -> String {
    match in_the_wall(id) {
        Some((w, r, c)) => format!("{}{} {}", char::from(b'A' + c as u8), FLOORS[r].unsigned_abs(), if w == 0 { "left" } else { "right" }),
        None => g.find(id).map_or(String::new(), |s| match g.posts[s as usize].floor { 0 => "by the street".into(), f => format!("{}{}", if f < 0 { "\u{2212}" } else { "+" }, f.unsigned_abs()) }),
    }
}
/// Which wall, which storey, which column.
pub fn in_the_wall(id: &str) -> Option<(usize, usize, usize)> {
    [LEFT, RIGHT].iter().enumerate().find_map(|(w, v)| v.iter().find_map(|(f, row)| Some((w, FLOORS.iter().position(|x| x == f)?, row.iter().position(|x| *x == id)?))))
}
/// A station as the machine counts them: its hole on the boards, or its storey.
fn hole_of(g: &Graph, id: &str) -> u8 {
    match in_the_wall(id) { Some((w, r, c)) => control::hole(w, r, c), None => g.find(id).map_or(control::NOWHERE, |s| control::STOREY + FLOORS.iter().position(|f| *f == g.posts[s as usize].floor).unwrap_or(0) as u8) }
}
/// Rows and roads as one says them.
pub fn gang_name(id: &str) -> String {
    const N: [&str; 7] = ["one", "two", "three", "four", "five", "six", "seven"];
    match (id.strip_prefix("row"), id.strip_prefix("road")) {
        (Some(n), _) => format!("row {}", N[(n.parse::<usize>().unwrap_or(1) - 1).min(6)]),
        (_, Some(n)) => format!("road {}", N[(n.parse::<usize>().unwrap_or(1) - 1).min(6)]),
        _ => id.to_string(),
    }
}
/// And the rings, and the wheels.
pub fn ring_name(id: &str) -> &'static str {
    match id { "ring7" => "the ring under the street", "square" => "the loop under the square", "floor" => "the ring of the floor", "river" => "the river", "ring0" => "the ring of the proving floor", "great" => "the great wheel", "small" => "the small wheel", _ => "a ring" }
}

/// What there is to be seen of that desk in the room itself ([`super::look::Look::desk`]): what it knows of the house, whether the hall is dark, and the last lines on the paper.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub told: [u32; 4],
    pub dark: bool,
    pub lines: Vec<String>,
}
impl Mill {
    /// The levers of whatever goes all at once ([`Lever`]). False, if there is no such thing in that house.
    pub(super) fn pulls_all_of_it(&mut self, g: &Graph, what: Lever, stop: bool) -> bool {
        let Some(q) = g.gears.as_deref() else { return false };
        let f = &mut self.works.flow;
        match what {
            Lever::Gang(k) => match control::GANGS.get(k as usize).and_then(|n| q.gang(n)).and_then(|k| f.gangs.get_mut(k)) { Some(a) => a.halt = stop, None => return false },
            Lever::Wheel(k) => match WHEELS.get(k as usize).and_then(|n| q.wheel(n)).and_then(|k| f.wheels.get_mut(k)) { Some(w) => w.halt = stop, None => return false },
            Lever::Ring(k) => match RINGS.get(k as usize).and_then(|n| q.ring(n)) { Some(k) => for w in &q.rings[k].ways { f.lanes[*w as usize].halt = stop; }, None => return false },
            Lever::Brake => f.brake = stop,
            _ => return false,
        }
        true
    }
    pub fn paper(&mut self) -> &mut Paper {
        self.desk.get_or_insert_with(Default::default)
    }
    /// What is to be told to the machine about the house as it stands: mains, whoever is held, who hangs on which hook ([`control::Told`]).
    fn desk_told(&self, g: &Graph) -> [u32; 4] {
        let f = &self.works.flow;
        let Some(q) = g.gears.as_deref() else { return [0; 4] };
        let held = control::GANGS.iter().enumerate().filter(|(_, n)| q.gang(n).and_then(|k| f.gangs.get(k)).is_some_and(|a| a.halt)).fold(0u16, |b, (i, _)| b | 1 << i);
        let hooks = |n: &str| q.wheel(n).and_then(|k| f.wheels.get(k)).map_or(0u64, |w| w.hook.iter().enumerate().take(64).filter(|(_, t)| **t != 0 && self.works.docket(**t).is_some_and(|d| d.what != What::Frame)).fold(0, |b, (i, _)| b | 1 << i));
        control::Told {
            knows: true, mains: if self.desk.as_ref().is_some_and(|p| p.dark) { 1 << circuit::CHUTES } else { f.power }, held, brake: f.brake, still: FLOORS.iter().enumerate().filter(|(_, x)| f.still.contains(x)).fold(0u8, |b, (i, _)| b | 1 << i),
            great: hooks("great"), small: hooks("small"),
        }.packed()
    }
    /// The same for whoever draws it, and where the wheel of the beat stands: as long as there is something still to be shown it stands as it stood when that was asked for.
    pub fn desk_stands(&self, g: &Graph) -> ([u32; 4], f32) {
        if let Some(q) = self.desk.as_ref().and_then(|p| p.stood) {
            // (whoever hangs on the wheels goes round all the same)
            let now = self.desk_told(g);
            return ([q.0[0], now[1], now[2], now[3]], q.1);
        }
        (self.desk_told(g), wheel_at(self.works.flow.pulse.beat()))
    }
    /// A command has been given: the machine is to show it, when it has shown what was asked before.
    fn is_shown(&mut self, g: &Graph, s: Shows) {
        let stood = self.desk_stands(g);
        let p = self.paper();
        if p.stood.is_none() { p.stood = Some(stood); }
        // (whatever is only looked at is left out first)
        if p.shows.len() >= WAITS { let k = p.shows.iter().position(|x| x.does == Does::Look as u8).unwrap_or(0); p.shows.remove(k); }
        p.shows.push(s);
    }
    /// She writes it down.
    fn is_typed(&mut self, at: f64, by: Id, does: Does, words: String) {
        let p = self.paper();
        match p.count.iter_mut().find(|c| c.0 == does) { Some(c) => c.1 += 1, None => p.count.push((does, 1)) }
        // (whoever leafs through the house with one hand on the wheel is written down once)
        if does == Does::Look && p.lines.last().is_some_and(|l| l.does == Does::Look && l.by == by) { p.lines.pop(); }
        p.lines.push(Typed { at, by, does, words });
        p.typed = p.typed.wrapping_add(1);
        let n = p.lines.len().saturating_sub(LINES);
        p.lines.drain(..n);
    }
}
/// Where the wheel stands that turns the beat, 0 .. 1; and how long a beat is, thousandths of a second, when it stands there.
pub fn wheel_at(beat: u32) -> f32 {
    ((beat as f32 - WHEEL[0] as f32) / (WHEEL[1] - WHEEL[0]) as f32).clamp(0.0, 1.0)
}
pub fn beat_at(v: f32) -> u32 {
    WHEEL[0] + (v.clamp(0.0, 1.0) * (WHEEL[1] - WHEEL[0]) as f32).round() as u32
}

/// Where somebody can be sent from there: the word of it, what it says, and one sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub to: &'static str,
    pub name: String,
    pub about: String,
    /// why not, just now
    pub why: Option<String>,
}

impl Society {
    /// The beat of the house is so long from the next one on. Whatever has begun is drawn out with it, from where it is: so a hand that has hold of somebody does not jump, and what was to fall on a beat falls on a beat.
    pub fn the_beat_is_set(&mut self, l: Place, beat: u32) -> bool {
        if self.plan_at(l).is_none_or(|g| g.gears.is_none()) { return false; }
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        let f = &mut m.works.flow;
        let was = f.pulse.beat();
        f.pulse.turn(f.now, beat);
        let k = f.pulse.beat() as f64 / was as f64;
        if (k - 1.0).abs() < 1e-6 { return false; }
        let on = |t: Ms| (t as f64 * k).round() as Ms;
        let mut goes = vec![];
        for (s, p) in f.posts.iter_mut().enumerate() {
            let Some(r) = &mut p.run else { continue };
            let Some(t) = m.tasks.iter_mut().find(|t| t.0 as usize == s) else { continue };
            (r.t, r.long) = (on(r.t), on(r.long));
            r.due.iter_mut().for_each(|d| *d = on(*d));
            r.jam = r.jam.map(on);
            t.1.slow = (t.1.slow as f64 * k) as f32;
            goes.push(s as St);
        }
        for s in goes {
            let Some(go) = self.works.mills.going.get_mut(&(l, s)) else { continue };
            let mut q = (**go).clone();
            (q.long, q.hinge) = (on(q.long), q.hinge.map(on));
            q.deeds.iter_mut().for_each(|d| d.0 = on(d.0));
            q.hurts.iter_mut().for_each(|d| d.0 = on(d.0));
            q.says.iter_mut().for_each(|d| d.0 = on(d.0));
            *go = Arc::new(q);
        }
        if self.works.mills.watched == Some(l) { for t in &mut self.works.mills.told { t.2 = on(t.2); } }
        true
    }

    /// Whoever has been let go from up there has come up by the express: out by the door, and they are nobody's now.
    pub(super) fn walks_out_free(&mut self, l: Place, id: Id) {
        let now = self.clock.t;
        self.is_marked(l, id, PLAYER);
        let e = self.entry(l);
        let at = self.land.street_by(e[0] as i32, e[2] as i32).unwrap_or(e);
        self.is_nobodys(l, id);
        let q = self.p_mut(id);
        q.mood.add("joy", 0.5);
        q.mood.add("fear", 0.1);
        let t = q.tie_mut(PLAYER, now);
        (t.like, t.trust) = ((t.like + 0.3).min(1.0), (t.trust + 0.3).min(1.0));
        self.by_other_dice(&[id as i64, (now / DAY) as i64, 0xF0EE], |s| s.put_android(id, crate::droid::Berth::Free, at));
        self.deed(Deed::Escaped, id, 0, l.0, None, "the master desk".into());
        self.works.word.push((Tone::Word, format!("{} stands in the street before the scrap works, and does not know which way to go first. You have let {} go.", self.p(id).given, super::desk::pronouns(self.p(id))[1])));
    }
    /// How the desk stands, for whoever draws the room that it is in.
    pub(super) fn desk_seen(&self, l: Place) -> Option<Arc<Seen>> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        g.find("control")?;
        let p = m.desk.as_deref();
        let lines = p.map_or(vec![], |p| p.lines.iter().rev().take(9).rev().map(|t| format!("{} {}", self.at_that_hour(t.at), t.words)).collect());
        Some(Arc::new(Seen { told: m.desk_stands(g).0, dark: p.is_some_and(|p| p.dark), lines }))
    }

    // ------------------------------------------------------------- the machine shows it

    /// The master desk has nothing to do: is there something to be shown?
    pub(super) fn the_desk_shows(&mut self, l: Place, g: &Graph, s: St) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if m.works.flow.posts[s as usize].run.is_some() || !m.works.flow.runs(g, s as usize) { return; }
        let Some(p) = m.desk.as_mut() else { return };
        if p.shows.is_empty() { p.stood = None; return; }
        let x = p.shows.remove(0);
        // (from now on it stands as things are; what is seen of it comes out of the score)
        p.stood = None;
        if !p.shows.is_empty() { let now = m.desk_stands(g); if let Some(p) = m.desk.as_mut() { p.stood = Some(now); } }
        let Some(option) = control::MAKE.options.get(x.does as usize).map(|c| c.id) else { return };
        // (whoever stands at the wheel has it in their hands; everything else goes through his)
        let hand = if x.does == Does::Wheel as u8 && m.hand(x.by).is_some() { x.by } else { m.runs_it(s) };
        self.has_begun(l, g, s, Offer { option, weight: 1.0, place: x.place, kind: x.kind, many: x.many, much: Some(x.much), ..Offer::default() }, hand);
    }
    /// What the Foreman says, and what she reads out: whoever sits in the desk speaks when its score says so. None: nobody who sits there has anything to say to that.
    pub(super) fn the_desk_speaks(&mut self, l: Place, st: St, who: Voice, about: &'static str) -> Option<(Id, String)> {
        let m = self.works.mills.at(l)?;
        let place = if who == Voice::Second { 1 } else { 0 };
        let id = m.built.iter().find(|b| b.0 == st && b.1 == place).map(|b| b.2).filter(|i| self.p(*i).alive() && self.p(*i).wakeful())?;
        // (she says what stands there, and nothing else)
        if place == 1 { if let Some(p) = m.desk.as_ref().filter(|p| !p.read.is_empty()) { return Some((id, format!("{}.", p.read[1..].iter().filter(|x| !x.starts_with("--")).cloned().collect::<Vec<_>>().join(". ")))); } }
        let bent = super::crew::takes_to_it(self.p(id)).0.temper();
        let mut r = Rng::new(hash(self.seed, &[id as i64, m.works.flow.now as i64, about.len() as i64, 0xF0E]));
        let ear = &self.works.mills.ear;
        let t = pick(&[control::LINES], who, about, bent, &Known::new(), &|t| ear.had(t), &mut r)?;
        self.works.mills.ear.keep(&t);
        Some((id, t))
    }

    // ------------------------------------------------------------- the hours of it

    /// Every five seconds: whoever has been sent somewhere is told again until they are there; and when a shift is over she reads out what has been done in it.
    pub(super) fn the_desk_goes_on(&mut self, l: Place, g: &Graph) {
        let Some(s) = g.find("control") else { return };
        self.those_who_are_sent(l, g);
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let (shift, at) = (m.shift.0, m.works.flow.now);
        let p = m.paper();
        if p.shift != shift {
            let had = std::mem::take(&mut p.count);
            let first = p.shift == 0;
            p.shift = shift;
            if !first && had.iter().any(|c| c.0.counted() != "" && c.1 > 0) {
                p.read = read_out(&had);
                p.lines.push(Typed { at: now, by: 0, does: Does::Count, words: "END OF SHIFT".into() });
                p.typed = p.typed.wrapping_add(1);
                m.is_shown(g, Shows { does: Does::Count as u8, place: control::NOWHERE, ..Shows::default() });
                m.works.flow.nudge(s);
            }
        }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if m.paper().his == 0 { m.paper().his = at; }
        if m.desk.as_ref().is_some_and(|p| !p.shows.is_empty()) { m.works.flow.nudge(s); }
        // ---- nobody stands there: now and then he sees to something himself; or one of those who work there has gone up to the wheel
        let him = m.runs_it(s);
        let due = at.saturating_sub(m.paper().his) > EVERY + (m.works.dice(at / BEAT, 0xF0E1) * EVERY as f32) as Ms;
        if self.works.mills.is_somebody_at_the_desk(l) { return; }
        if let Some((id, since)) = self.who_has_gone_up(l) { if since >= THERE / 3 && since < THERE / 3 + BEAT { self.turns_it_a_little(l, g, s, id); return; } }
        // (between two of those: he lets somebody of the town up)
        if (at + UP / 2) % UP < BEAT { self.somebody_is_let_up(l, g, s); }
        if due && him != 0 && self.p(him).wakeful() { self.he_sees_to_it(l, g, s, him); }
    }
    /// Whoever has brought somebody that day may come up, find their point on the tube, and say what is to be done with them. Who still likes them only wants to see them go round once more.
    fn somebody_is_let_up(&mut self, l: Place, g: &Graph, s: St) {
        let t = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(q) = g.gears.as_deref() else { return };
        let now = m.works.flow.now;
        let hangs = |k: &&bloom_mill::flow::Token<super::Cargo>| {
            let d = &k.c.docket;
            matches!(k.at, Where::On(w) if q.is_on_a_wheel(w).is_some()) && k.to.is_none() && d.some && !d.big() && d.errand == Errand::None && d.order == 0
        };
        let v: Vec<(Tok, u32, Id, Id)> = m.works.flow.toks.iter().filter(hangs).filter_map(|k| {
            let p = m.lots.iter().rev().find(|p| p.no == k.c.docket.lot)?;
            (p.by != 0 && p.by != PLAYER && t - p.when < DAY && self.p(p.by).alive() && !self.p(p.by).made()).then_some((k.id, p.no, p.who, p.by))
        }).collect();
        if v.is_empty() { return; }
        let (tok, lot, who, by) = v[((m.works.dice(now / BEAT, 0xF0E9) * v.len() as f32) as usize).min(v.len() - 1)];
        let like = self.p(by).tie(who).map_or(0.0, |t| t.like);
        let hard = super::crew::takes_to_it(self.p(by)).1;
        let to = if like > 0.25 { "round" } else if hard > 0.45 { ROWS[3].1[0] } else { ROWS[(m.works.dice(now / BEAT, 0xF0EA) * 2.99) as usize].1[0] };
        let place = hole_of(g, to);
        let name = self.p(who).given.to_uppercase();
        let Some(m) = self.works.mills.at_mut(l) else { return };
        is_told(g, m, tok, to, now);
        let said = if to == "round" { "ONCE MORE ROUND".to_string() } else { format!("TO {}", at_the(g, to)) };
        let many = if place < control::STOREY { place as u32 } else { control::hole(0, 0, 6) as u32 };
        m.is_shown(g, Shows { does: Does::Send as u8, place: if to == "round" { control::STOREY } else { place }, many, by, ..Shows::default() });
        m.is_typed(t, by, Does::Send, format!("LOT {}, {name}: {said}", slips::lot_no(lot)));
        m.works.flow.nudge(s);
    }
    /// Every half hour or so of the house's own time one of those who work there goes up to the cabin for some minutes, stands at the wheel, and looks out. Whoever it is, and for how long they have been there.
    pub(super) fn who_has_gone_up(&self, l: Place) -> Option<(Id, Ms)> {
        let m = self.works.mills.at(l).filter(|m| bloom_mill::plan::is_great(m.house) && !m.unseen())?;
        let (k, since) = (m.works.flow.now / UP, m.works.flow.now % UP);
        if since >= THERE || m.crew.is_empty() { return None; }
        let n = (hash(self.seed, &[l.0 as i64, l.1 as i64, k as i64, 0xF0E7]) % m.crew.len() as u64) as usize;
        // (nobody leaves a lever that they have in their hand)
        let id = m.crew[n].id;
        let busy = m.tasks.iter().any(|t| t.1.hands == id && !self.works.mills.plans.get(&l).is_some_and(|g| g.posts[t.0 as usize].id == "control"));
        (!busy && self.p(id).wakeful()).then_some((id, since))
    }
    /// Somebody at the wheel, and it goes over by a few hairs: nobody ever turns it back quite to where it was.
    fn turns_it_a_little(&mut self, l: Place, g: &Graph, s: St, id: Id) {
        let t = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let was = m.works.flow.pulse.beat();
        let d = m.works.dice(m.works.flow.now / UP, 0xF0E8);
        let to = (was as f32 + (d - 0.5) * 120.0 + (1165.0 - was as f32) * 0.5).clamp(1090.0, 1260.0) as u32 / 5 * 5;
        if was.abs_diff(to) < 10 { return; }
        m.paper().his = m.works.flow.now;
        m.is_shown(g, Shows { does: Does::Wheel as u8, place: control::NOWHERE, many: (wheel_at(was) * 1000.0) as u32, much: wheel_at(to), by: id, ..Shows::default() });
        m.is_typed(t, id, Does::Wheel, beat_said(was, to));
        m.works.flow.nudge(s);
        self.the_beat_is_set(l, to);
    }
    /// Whatever wants seeing to most, as he sees it: something is between somebody's teeth; it goes too slowly for what is due, or too fast for the hour; somebody has hung for so long that he knows the number; or he only looks.
    fn he_sees_to_it(&mut self, l: Place, g: &Graph, s: St, him: Id) {
        let t = self.clock.t;
        let hour = self.clock.hour();
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let now = m.works.flow.now;
        m.paper().his = now;
        let d = m.works.dice(now / BEAT, 0xF0E2);
        let stuck = (0..m.works.flow.posts.len()).find(|k| m.works.flow.posts[*k].stuck);
        if let Some(k) = stuck {
            m.works.flow.posts[k].stuck = false;
            let id = g.posts[k].id;
            let place = hole_of(g, id);
            m.is_shown(g, Shows { does: Does::His as u8, place, by: him, ..Shows::default() });
            m.is_typed(t, him, Does::His, format!("{}: TURNED BACK, IT HAD STUCK", at_the(g, id)));
        } else if d < 0.34 {
            // ---- the beat goes by what is due and by the hour: never far from where it was meant to be
            let night = (1.0..5.0).contains(&hour);
            let to = (1165.0 - 90.0 * (m.works.rules.haste - 0.4) + if night { 60.0 } else { 0.0 }).clamp(1090.0, 1260.0) as u32 / 5 * 5;
            let was = m.works.flow.pulse.beat();
            if was.abs_diff(to) < 15 { return; }
            m.is_shown(g, Shows { does: Does::Wheel as u8, place: control::NOWHERE, many: (wheel_at(was) * 1000.0) as u32, much: wheel_at(to), by: him, ..Shows::default() });
            m.is_typed(t, him, Does::Wheel, beat_said(was, to));
            self.the_beat_is_set(l, to);
        } else if d < 0.60 {
            // ---- whoever has hung there longest is called: he has had the number in his head since the morning
            let q = g.gears.as_deref();
            let v = m.works.flow.toks.iter().filter(|k| matches!(k.at, Where::On(w) if q.is_some_and(|q| q.is_on_a_wheel(w).is_some())) && k.to.is_none() && k.c.docket.some && k.c.docket.errand == Errand::None && matches!(k.c.docket.letter, Letter::A | Letter::B) && !k.c.docket.big())
                .min_by_key(|k| (k.c.docket.since, k.id)).map(|k| (k.id, k.c.docket.lot));
            let Some((tok, lot)) = v else { return };
            let row = (m.works.dice(now, 0xF0E3) * 3.0) as usize;
            let to = ROWS[row].1[0];
            let place = hole_of(g, to);
            if let Some(st) = g.find(to) { m.works.flow.tok_mut(tok).to = Some(st); }
            m.is_shown(g, Shows { does: Does::His as u8, place, by: him, ..Shows::default() });
            m.is_typed(t, him, Does::His, format!("LOT {}: CALLED TO {}", slips::lot_no(lot), at_the(g, to)));
        } else {
            let k = (m.works.dice(now, 0xF0E4) * 112.0) as usize;
            let Some(id) = station_in(k).filter(|id| g.find(id).is_some()) else { return };
            m.is_shown(g, Shows { does: Does::Look as u8, place: k as u8, by: him, ..Shows::default() });
        }
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.nudge(s); }
    }
    /// Whoever has been sent somewhere, and is not there yet, still knows it.
    fn those_who_are_sent(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let Some(p) = m.desk.as_mut().filter(|p| !p.sent.is_empty()) else { return };
        let v = std::mem::take(&mut p.sent);
        let mut left = vec![];
        for (tok, to) in v {
            let (Some(t), Some(s)) = (m.works.flow.get(tok), g.find(&to)) else { continue };
            // (there; or somebody has come for them; or they are not what they were)
            if matches!(t.at, Where::In(x) | Where::Kept(x, _) if x == s) || t.c.docket.errand == Errand::Owner { continue; }
            if t.to != Some(s) && may_be_called(g, &m.works.flow, t.at) { m.works.flow.tok_mut(tok).to = Some(s); }
            left.push((tok, to));
        }
        if let Some(p) = m.desk.as_mut() { p.sent = left; }
    }
}
/// Can whoever is there be called by a gate that they come past yet? (On a wheel, on a ring, on the river; not in the wall, not in a fall, not in the middle of something.)
fn may_be_called(g: &Graph, f: &bloom_mill::flow::Flow<super::Cargo>, at: Where) -> bool {
    let _ = f;
    let Where::On(w) = at else { return false };
    g.gears.as_deref().is_some_and(|q| q.goes_with(w).is_none()) && !matches!(g.ways[w as usize].to, End::At(_))
}
/// The station in a hole of the boards.
pub fn station_in(k: usize) -> Option<&'static str> {
    let (w, r, c) = (k / 56 % 2, k % 56 / 7, k % 7);
    [LEFT, RIGHT][w].iter().find(|(f, _)| *f == FLOORS[r]).map(|(_, row)| row[c]).filter(|id| !id.is_empty())
}
/// A station in capitals, as she types it: what it is called, and where.
fn at_the(g: &Graph, id: &str) -> String {
    let name = g.find(id).and_then(|s| station::by_id(g.posts[s as usize].make)).map_or(id, |m| m.name);
    let a = address(g, id);
    if a.is_empty() { name.to_uppercase() } else { format!("{}, {}", name.to_uppercase(), a.to_uppercase()) }
}
fn beat_said(was: u32, to: u32) -> String {
    format!("THE BEAT: {} NOW {}", was, to)
}
/// What she reads out: so many of each, in the order in which one does them.
fn read_out(v: &[(Does, u32)]) -> Vec<String> {
    let mut out = vec!["# END OF SHIFT".to_string(), "Done from this desk".into(), "--".into()];
    out.extend(Does::ALL.iter().filter(|d| d.counted() != "").filter_map(|d| v.iter().find(|c| c.0 == *d && c.1 > 0)).map(|(d, n)| format!("{}: {}", d.counted(), times(*n))));
    out
}

impl super::Mills {
    /// Does somebody stand at the master desk of that house who might want it themselves?
    pub fn is_somebody_at_the_desk(&self, l: Place) -> bool {
        self.desks.up_there == Some(l)
    }
}

impl Stage {
    /// Is the player in the cabin of that house, at the master desk or beside it?
    pub fn is_at_the_master_desk(&self, l: Place) -> bool {
        let Some(g) = self.soc.works.mills.plans.get(&l) else { return false };
        let Some(r) = g.find("control").and_then(|s| self.soc.room_of(l, s)) else { return false };
        let p = r.inverse().transform_point3(self.you.pos);
        p.x.abs() < 5.7 && p.z.abs() < 5.7 && (-0.6..6.2).contains(&p.y)
    }
    /// The same, for whoever may be anywhere; and there has to be one. Err: why one has not got it in one's hand.
    fn at_the_desk_up_there(&mut self, l: Place) -> Result<(Arc<Graph>, St), String> {
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find("control") else { return Err("There is no such desk in this house. Everything here has a lever of its own.".into()) };
        if !self.creative && !self.is_at_the_master_desk(l) { return Err("One would have to stand up there for that, in the cabin.".into()); }
        Ok((g, s))
    }
    /// Does he let one? For most things he only says something; whoever has let somebody go, or has been shown out today, he does not let at all; and for some things he wants it said twice. (Nobody up there who is awake: nobody to be asked.)
    pub(in crate::life) fn has_leave_up_there(&mut self, l: Place, does: Does) -> Result<(), String> {
        let (g, s) = self.at_the_desk_up_there(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        // (it has no current, or somebody holds it: then nothing goes from here)
        if !m.works.flow.runs(&g, s as usize) && !matches!(does, Does::Main | Does::Stop | Does::Go) { return Err("The desk is dead. There is no current in it.".into()); }
        if self.creative || self.soc.is_of_the_house(PLAYER, l) || does == Does::Look { return Ok(()); }
        let him = m.runs_it(s);
        if him == 0 || !self.soc.p(him).wakeful() { return Ok(()); }
        let guest = m.guest(PLAYER).cloned().unwrap_or_default();
        let now = self.soc.clock.t;
        let name = self.soc.p(him).given.clone();
        let tie = self.soc.p(him).tie(PLAYER).map_or(0.0, |t| t.like);
        let (bent, relish) = super::crew::takes_to_it(self.soc.p(him));
        let sore = guest.out > 0.0 && now - guest.out < DAY || guest.freed > 1 && relish > 0.15 && tie < 0.1;
        if sore { return Err(self.he_does_not_let_one(l, &g, s, him, &name)); }
        // ---- he is only a head. He cannot keep anybody from it who does it all the same: but he has said so, and that is written down as well
        let heavy = match does {
            Does::Stop => true,
            Does::Dark => matches!(bent, Bent::Exact | Bent::Sour),
            Does::Wheel => matches!(bent, Bent::Exact),
            _ => false,
        };
        if !heavy || tie > 0.35 || guest.days > 6 { return Ok(()); }
        let key = (l, does as u8);
        let d = &mut self.soc.works.mills.desks.twice;
        d.retain(|x| now - x.1 < TWICE);
        if d.iter().any(|x| x.0 == key) { return Ok(()); }
        d.push((key, now));
        Err(match does {
            Does::Stop => format!("\u{201c}I should not do that,\u{201d} says {name}. \u{201c}If you want it all the same, once more.\u{201d}"),
            Does::Dark => format!("{name} looks out at the lamps, and then at you. \u{201c}Once more, then, if you mean it.\u{201d}"),
            _ => format!("\u{201c}It stands where it was meant to stand,\u{201d} says {name}. \u{201c}Say it twice, and I have not heard the first time.\u{201d}"),
        })
    }
    fn he_does_not_let_one(&mut self, l: Place, g: &Graph, s: St, him: Id, name: &str) -> String {
        let t = self.soc.clock.t;
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            m.is_shown(g, Shows { does: Does::No as u8, place: control::NOWHERE, by: PLAYER, ..Shows::default() });
            m.is_typed(t, PLAYER, Does::No, "SOMEBODY HAS NO BUSINESS HERE. REFUSED".into());
            m.works.flow.nudge(s);
        }
        let _ = him;
        format!("Ribs have shut over the keys. {name} does not let you.")
    }
    /// It has been done, from there: it is written down, and the machine is to show it.
    pub(in crate::life) fn is_done_up_there(&mut self, l: Place, does: Does, words: String, shows: Shows) {
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return };
        let Some(s) = g.find("control") else { return };
        let t = self.soc.clock.t;
        let Some(m) = self.soc.works.mills.at_mut(l) else { return };
        m.is_typed(t, PLAYER, does, words);
        m.is_shown(&g, Shows { does: does as u8, by: PLAYER, ..shows });
        m.works.flow.nudge(s);
    }
    /// Something has been done at the desk of a station by whoever stands up there and not before it (`own_hands.rs`).
    pub(super) fn from_up_there(&mut self, l: Place, s: St, does: Does, what: &str) {
        let up = self.is_at_the_master_desk(l) || self.creative && self.soc.works.mills.is_somebody_at_the_desk(l);
        if !up || self.stands_at_its_own_desk(l, s) { return; }
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return };
        if g.find("control").is_none() { return; }
        let id = g.posts[s as usize].id;
        let gang = g.gears.as_deref().and_then(|q| q.stands_in(s)).and_then(|k| control::GANGS.iter().position(|n| q_gang(&g, n) == Some(k))).map_or(0, |k| k as u8 + 1);
        self.is_done_up_there(l, does, format!("{}: {what}", at_the(&g, id)), Shows { place: hole_of(&g, id), kind: gang, ..Shows::default() });
    }
    /// Somebody has a hand on the lever of a station, and stands up there and not before it: then it is not whoever has that lever down there who lets them or does not, but he (`own_hands.rs`). None: they do stand before it.
    pub(super) fn asks_him_instead(&mut self, l: Place, s: St, about: &str) -> Option<Result<(), String>> {
        if self.stands_at_its_own_desk(l, s) || !self.is_at_the_master_desk(l) { return None; }
        Some(self.has_leave_up_there(l, match about { "hand" => Does::Set, "held" => Does::Hold, _ => Does::Go }))
    }
    fn stands_at_its_own_desk(&self, l: Place, s: St) -> bool {
        let house = self.soc.works.mills.at(l).map_or(0, |m| m.house);
        self.soc.room_of(l, s).zip(layout(house).machines.get(s as usize)).is_some_and(|(r, q)| (Vec3::from((r * q.at.inverse()).transform_point3(q.desk())) - self.you.pos).length() < 7.0)
    }

    // ------------------------------------------------------------- what one can have hold of

    /// The lever of a station, pulled from up there (`Stage::pulls_there`); and besides how slowly it is done, how much goes in at once, 0 .. 1, where that is something it can be told ([`BY_WEIGHT`]). None: as it comes.
    pub fn pulls_as_much(&mut self, l: Place, st: &str, option: &str, slow: f32, much: Option<f32>) -> Result<(), String> {
        self.soc.works.mills.desks.much = much.map(|v| v.clamp(0.0, 1.0));
        let r = self.pulls_there(l, st, option, slow);
        self.soc.works.mills.desks.much = None;
        r
    }
    /// A row, a road, a wheel, a ring, a way or the brake is held, or let go: by its word (`row1`, `road4`, `great`, `river`, `brake`, or the name of a way). Err: why not.
    pub fn holds_from_the_desk(&mut self, l: Place, what: &str, on: bool) -> Result<(), String> {
        let does = if on { Does::Hold } else { Does::Go };
        self.has_leave_up_there(l, does)?;
        let (g, _) = self.at_the_desk_up_there(l)?;
        let Some(q) = g.gears.as_deref() else { return Err("There is nothing here that goes all at once.".into()) };
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let f = &m.works.flow;
        let mut shows = Shows { place: control::NOWHERE, ..Shows::default() };
        let at = |v: &[&str]| v.iter().position(|x| *x == what).map(|n| n as u8);
        let (lever, is, said) = if what == "brake" { (Lever::Brake, f.brake, "THE BRAKE OF THE BEAM".to_string()) } else if let Some((n, k)) = at(&control::GANGS).zip(q.gang(what)) {
            (shows.place, shows.kind) = (control::GANG + n, n + 1);
            (Lever::Gang(n), f.gangs.get(k).is_some_and(|a| a.halt), gang_name(what).to_uppercase())
        } else if let Some((n, k)) = at(&WHEELS).zip(q.wheel(what)) { (Lever::Wheel(n), f.wheels.get(k).is_some_and(|w| w.halt), ring_name(what).to_uppercase()) }
        else if let Some((n, k)) = at(&RINGS).zip(q.ring(what)) { (Lever::Ring(n), q.rings[k].ways.iter().all(|w| f.lanes[*w as usize].halt), ring_name(what).to_uppercase()) }
        else if let Some(w) = g.find_way(what) { (Lever::Way(w), f.lanes[w as usize].halt, format!("THE WAY {}", what.to_uppercase())) }
        else { return Err("There is nothing of that name.".into()) };
        if is == on { return Err(if on { "It is held already.".into() } else { "Nobody is holding it.".into() }); }
        self.soc.has_the_lever_down(l, lever, on, PLAYER);
        let at = self.you.pos + Vec3::Y;
        self.events.push(Event::Sound { name: if on { "clunk" } else { "servo" }, at, loud: 0.7 });
        self.is_done_up_there(l, does, format!("{said}: {}", if on { "HELD" } else { "GOES ON" }), shows);
        Ok(())
    }
    /// Everything stands, whoever is in anything; or goes on. (The hooks keep their current: they are to be awake when it begins again.)
    pub fn stops_everything(&mut self, l: Place, stop: bool) -> Result<(), String> {
        let does = if stop { Does::Stop } else { Does::Go };
        self.has_leave_up_there(l, does)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let is = m.works.flow.brake && m.works.flow.power != u8::MAX;
        if is == stop { return Err(if stop { "It stands already. All of it.".into() } else { "It is going.".into() }); }
        self.soc.has_the_lever_down(l, Lever::Brake, stop, PLAYER);
        self.soc.has_the_lever_down(l, Lever::All, stop, PLAYER);
        if !stop { if let Some(m) = self.soc.works.mills.at_mut(l) { m.paper().dark = false; } }
        self.is_done_up_there(l, does, if stop { "EVERYTHING: STOPPED".into() } else { "EVERYTHING: GOES ON".into() }, Shows { place: control::NOWHERE, ..Shows::default() });
        Ok(())
    }
    /// The lamps of the hall go out, bay by bay, from the street to the fires; or come on again. (Nothing else stands still for that: it is only dark.)
    pub fn blacks_out(&mut self, l: Place, dark: bool) -> Result<(), String> {
        self.has_leave_up_there(l, Does::Dark)?;
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        if m.paper().dark == dark { return Err(if dark { "It is dark already.".into() } else { "They are burning.".into() }); }
        let g = self.soc.works.mills.plans.get(&l).cloned();
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        // (as it stood before: the levers go over in the score)
        if let Some(g) = &g { let was = m.desk_stands(g); if m.paper().stood.is_none() { m.paper().stood = Some(was); } }
        m.paper().dark = dark;
        self.is_done_up_there(l, Does::Dark, if dark { "THE HALL: DARK".into() } else { "THE HALL: LIGHT".into() }, Shows { place: control::NOWHERE, much: if dark { 0.0 } else { 1.0 }, ..Shows::default() });
        Ok(())
    }
    /// The wheel: a beat lasts so long from the next one on, 0 as fast as it goes .. 1 as slowly.
    pub fn turns_the_beat(&mut self, l: Place, v: f32) -> Result<(), String> {
        let (_, _) = self.at_the_desk_up_there(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let (was, to) = (m.works.flow.pulse.beat(), beat_at(v) / 5 * 5);
        if was.abs_diff(to) < 5 { return Err("It stands there already.".into()); }
        self.has_leave_up_there(l, Does::Wheel)?;
        self.is_done_up_there(l, Does::Wheel, beat_said(was, to), Shows { place: control::NOWHERE, many: (wheel_at(was) * 1000.0) as u32, much: wheel_at(to), ..Shows::default() });
        self.soc.the_beat_is_set(l, to);
        Ok(())
    }
    /// One of the mains, thrown from up there or put back.
    pub fn throws_a_main_up_there(&mut self, l: Place, n: u8, off: bool) -> Result<(), String> {
        self.has_leave_up_there(l, Does::Main)?;
        // (the machine shows it: so it stands as it stood until then)
        let g = self.soc.works.mills.plans.get(&l).cloned();
        let was = g.as_ref().and_then(|g| self.soc.works.mills.at(l).map(|m| m.desk_stands(g)));
        self.throws_a_main(l, n, off)?;
        if let (Some(w), Some(m)) = (was, self.soc.works.mills.at_mut(l)) { if m.paper().stood.is_none() { m.paper().stood = Some(w); } }
        self.is_done_up_there(l, Does::Main, format!("{}: {}", circuit::NAMES[n as usize].to_uppercase(), if off { "OFF" } else { "ON" }), Shows { place: control::NOWHERE, kind: n + 1, much: if off { 0.0 } else { 1.0 }, ..Shows::default() });
        Ok(())
    }
    /// The Pointsman's dial: so many are to hang on the wheels before anybody is called who has not hung there for an hour; and how often something is made of somebody whom nobody buys.
    pub fn sets_the_dials_up_there(&mut self, l: Place, hang: Option<u8>, anew: Option<u8>) -> Result<(), String> {
        self.has_leave_up_there(l, Does::Set)?;
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        let b = m.works.board.get_or_insert_with(Default::default);
        let mut said = vec![];
        if let Some(n) = hang { b.dial = n.min(84); said.push(format!("THE POINTSMAN'S DIAL: {}", b.dial)); }
        if let Some(n) = anew { b.anew = n.clamp(1, 6); said.push(format!("MADE ANEW, IF NOBODY BUYS THEM: {} TIMES", b.anew)); }
        if said.is_empty() { return Err("Nothing has been turned.".into()); }
        self.is_done_up_there(l, Does::Set, said.join("; "), Shows { place: control::STOREY, ..Shows::default() });
        Ok(())
    }
    /// One looks at something from up there, through whoever runs it: only written down.
    pub fn looks_from_the_desk(&mut self, l: Place, st: &str) -> Result<(), String> {
        let (g, _) = self.at_the_desk_up_there(l)?;
        let Some(s) = g.find(st) else { return Err("Nothing stands there.".into()) };
        let id = g.posts[s as usize].id;
        self.is_done_up_there(l, Does::Look, at_the(&g, id), Shows { place: hole_of(&g, id), ..Shows::default() });
        Ok(())
    }

    // ------------------------------------------------------------- and whom

    /// Where whoever wears that docket could be sent from there, and why not to the others.
    pub fn whereto_from_the_desk(&mut self, l: Place, tok: Tok) -> Vec<Goal> {
        let Some(g) = self.soc.plan_at(l) else { return vec![] };
        let Some(m) = self.soc.works.mills.at(l) else { return vec![] };
        let Some(t) = m.works.flow.get(tok) else { return vec![] };
        goals(&g, t).into_iter().map(|(to, name, about)| Goal { to, about, why: can_be_sent(&g, m, t, to).err(), name }).collect()
    }
    /// Whoever wears that docket is on the way there from the next gate on. What is said about it.
    pub fn sends_from_the_desk(&mut self, l: Place, tok: Tok, to: &str) -> Result<String, String> {
        self.has_leave_up_there(l, Does::Send)?;
        let (g, _) = self.at_the_desk_up_there(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let Some(t) = m.works.flow.get(tok) else { return Err("They are not there any more.".into()) };
        let Some((id, name, _)) = goals(&g, t).into_iter().find(|x| x.0 == to) else { return Err("There is no way for them to that.".into()) };
        can_be_sent(&g, m, t, id)?;
        let (who, lot) = (t.c.who().unwrap_or(0), t.c.docket.lot);
        let now = m.works.flow.now;
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        is_told(&g, m, tok, id, now);
        if let Some(p) = m.desk.as_mut() { p.sent.retain(|x| x.0 != tok); }
        if g.find(id).is_some() && !matches!(id, "gills" | "weigh.a") { m.paper().sent.push((tok, id.to_string())); }
        let from = m.works.flow.get(tok).map(|t| t.at);
        let hers = if who != 0 { self.soc.p(who).given.clone() } else { String::new() };
        let place = hole_of(&g, id);
        // (into which of the holes the plug goes: whoever is sent to no box of the walls goes into the storey's first)
        let many = if place < control::STOREY { place as u32 } else { control::hole(0, (place.saturating_sub(control::STOREY) as usize).min(7), 6) as u32 };
        self.is_done_up_there(l, Does::Send, format!("LOT {}{}: TO {}", slips::lot_no(lot), if hers.is_empty() { String::new() } else { format!(", {}", hers.to_uppercase()) }, name.to_uppercase()), Shows { place, many, ..Shows::default() });
        // (they feel it: a gate goes over that they had not looked at)
        if who != 0 { let t = self.soc.clock.t; if let Some(m) = self.soc.works.mills.at_mut(l) { let i = m.inside_mut(who, t); i.hope = (i.hope + 0.10).min(1.0); } self.soc.p_mut(who).mood.add("fear", 0.08); }
        let _ = from;
        Ok(if hers.is_empty() { format!("It is on its way to {}.", name.to_lowercase()) } else { format!("{hers} is on the way to {} from the next gate on.", name.to_lowercase()) })
    }
    /// Up by the express, and out: nobody pays for them, and nobody hands them over. The needle on the front goes over by what they weigh; and whoever hangs nearest goes down the wall in their place. What is said about it.
    pub fn lets_go_from_the_desk(&mut self, l: Place, tok: Tok) -> Result<String, String> {
        self.has_leave_up_there(l, Does::Send)?;
        let (g, _) = self.at_the_desk_up_there(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let Some(t) = m.works.flow.get(tok) else { return Err("They are not there any more.".into()) };
        let Some(who) = t.c.who().filter(|w| self.soc.p(*w).alive()) else { return Err("There is nobody there who could go anywhere.".into()) };
        let d = &t.c.docket;
        if matches!(t.at, Where::In(_)) { return Err("They are in the middle of something. When it has let go of them.".into()); }
        if !matches!(d.what, What::Body | What::Head) { return Err("They could not walk out as they are.".into()); }
        if d.errand == Errand::Owner { return Err("Somebody has come for them already.".into()); }
        if self.soc.p(who).droid.as_deref().is_none_or(|d| d.torso.is_none()) { return Err("There is nothing left of them that could walk out by a door.".into()); }
        let (lot, name) = (d.lot, self.soc.p(who).given.clone());
        // ---- who hangs nearest to a pier, and has not been called
        let q = g.gears.as_deref();
        let other = m.works.flow.toks.iter().filter(|k| k.id != tok && matches!(k.at, Where::On(w) if q.is_some_and(|q| q.is_on_a_wheel(w).is_some())) && k.to.is_none() && k.c.docket.some && k.c.docket.errand == Errand::None && !k.c.docket.big() && matches!(k.c.docket.letter, Letter::A | Letter::B)).map(|k| (k.id, k.c.docket.lot, k.c.who().unwrap_or(0))).next();
        let row = other.map_or(0, |o| (o.1 % 3) as usize);
        self.soc.orders_there(l, Order { what: Errand::Owner, lot, by: PLAYER, paid: 0.0, how: FREE.into(), ..Order::default() });
        let t0 = self.soc.clock.t;
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            m.guest_mut(PLAYER).freed = m.guest_mut(PLAYER).freed.saturating_add(1);
            m.inside_mut(who, t0).hope = 1.0;
            if let (Some((k, ..)), Some(s)) = (other, g.find(ROWS[row].1[0])) { m.works.flow.tok_mut(k).to = Some(s); }
        }
        self.is_done_up_there(l, Does::Send, format!("LOT {}, {}: LET GO", slips::lot_no(lot), name.to_uppercase()), Shows { place: control::STOREY, many: control::hole(0, 0, 0) as u32, ..Shows::default() });
        let Some((_, their, whom)) = other else { return Ok(format!("{name} goes up by the express, and out. The needle goes over; and nobody hangs there who could be put in the other pan.")) };
        if let Some(m) = self.soc.works.mills.at_mut(l) { m.is_typed(t0, 0, Does::His, format!("LOT {}{}: IN THEIR PLACE, {}", slips::lot_no(their), if whom != 0 { format!(", {}", "SOMEBODY") } else { String::new() }, gang_name(ROWS[row].0).to_uppercase())); }
        let other = if whom != 0 { self.soc.p(whom).given.clone() } else { format!("lot {}", slips::lot_no(their)) };
        Ok(format!("{name} goes up by the express, and out. It has to balance: {other} goes down the wall instead."))
    }

    // ------------------------------------------------------------- and the paper

    /// What she has written is torn off, and in one's bag: what has been done from there, line by line, and how many of each.
    pub fn tears_off_the_paper(&mut self, l: Place) -> Result<(), String> {
        let (g, s) = self.at_the_desk_up_there(l)?;
        let t = self.soc.clock.t;
        let name = self.soc.lots.get(&l).map_or("The scrap works".into(), |f| f.name.clone());
        let Some(p) = self.soc.works.mills.at(l).and_then(|m| m.desk.as_ref()).filter(|p| !p.lines.is_empty()) else { return Err("There is nothing on it yet.".into()) };
        let mut v = vec![format!("# {}", name.to_uppercase()), "Master desk. What has been done from here.".into(), "--".into()];
        v.extend(p.lines.iter().rev().take(34).rev().map(|x| format!("{} {} {}", self.soc.at_that_hour(x.at), self.soc.whose_hand(x.by), x.words)));
        v.push("--".into());
        v.extend(read_out(&p.count).into_iter().skip(3));
        let paper = slips::slip(&v);
        if self.soc.p_mut(PLAYER).bag.add(paper).is_some() { return Err("There is no room left in the bag.".into()); }
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            let q = m.paper();
            (q.lines, q.read) = (vec![], vec![]);
            q.lines.push(Typed { at: t, by: PLAYER, does: Does::Count, words: "TORN OFF".into() });
            q.typed = q.typed.wrapping_add(1);
            m.is_shown(&g, Shows { does: Does::Count as u8, place: control::NOWHERE, by: PLAYER, ..Shows::default() });
            m.works.flow.nudge(s);
        }
        Ok(())
    }

    // ------------------------------------------------------------- the front of it, for whoever points at it

    /// What it is that one can stand to there (`FRONT`): the master desk, and who has it just now.
    pub(super) fn the_front_of(&self, l: Place, tok: Tok) -> Option<Touch> {
        let s = (tok & !0xFF == FRONT).then_some((tok & 0xFF) as St)?;
        let g = self.soc.works.mills.plans.get(&l)?;
        let m = self.soc.works.mills.at(l)?;
        let post = g.posts.get(s as usize).filter(|p| p.id == "control")?;
        let him = m.runs_it(s);
        let sub = if !m.works.flow.runs(g, s as usize) { "there is no current in it".into() } else if him != 0 && self.soc.p(him).wakeful() { format!("{} hangs over it, and lets you", self.soc.p(him).given) } else { "there is nobody awake in the roof".to_string() };
        Some(Touch { name: station::by_id(post.make)?.name.into(), sub, verbs: vec![Verb::Levers], stack: None })
    }
    pub(super) fn stands_to_the_front(&self, l: Place, tok: Tok) -> Option<Then> {
        self.the_front_of(l, tok).map(|_| Then::OpenMill { lot: l, at: Counter::Control })
    }
    /// Somebody stands at the page of the master desk, or has gone from it: as long as they do he keeps his hand off it.
    pub fn is_at_the_page_up_there(&mut self, l: Place, on: bool) {
        self.soc.works.mills.desks.up_there = on.then_some(l);
    }
}
/// The word on the order of somebody who has been let go from up there: whoever hands them over at the door only holds it open.
pub const FREE: &str = "free";

fn q_gang(g: &Graph, n: &str) -> Option<usize> {
    g.gears.as_deref().and_then(|q| q.gang(n))
}
/// Of whatever hangs, rides or lies there: where it could be sent at all, by its sort, and what is said of it.
fn goals(g: &Graph, t: &bloom_mill::flow::Token<super::Cargo>) -> Vec<(&'static str, String, String)> {
    let d = &t.c.docket;
    let of = |id: &'static str, about: &str| (id, format!("{} ({})", g.find(id).and_then(|s| station::by_id(g.posts[s as usize].make)).map_or(id, |m| m.name), address(g, id)), about.to_string());
    match d.what {
        What::Body | What::Trunk if d.framed => {
            let mut v: Vec<(&'static str, String, String)> = ROWS.iter().map(|r| (r.1[0], format!("{}: {}", crate::life::handle::capital(&gang_name(r.0)), address(g, r.1[0])), match r.0 { "row4" => "All limbs at one pull; then the neck, the veins, the wire.", "row3" => "With care: limbs, neck, veins, light, wire; and at the end of it the door of the fire.", _ => "With care: limbs, neck, veins, light, wire; and at the end of it the teeth." }.to_string())).collect();
            v.push(of("press.w", "Down the drop, and under Monday: a brick, and whoever it is looks out of it."));
            v.push(of("press.e", "Down the drop, and under Tuesday: a bar as long as a door."));
            v.push(of("cuber.a", "Down the drop: a cube."));
            v.push(of("mangle", "Down the drop: a plate."));
            v.push(("hat", "The fire, over the roof".into(), "Out by the skip, up past the whole town, and down the old lady's throat.".into()));
            v.push(("gills", "Whole, up to the Store".into(), "Washed, and by the express into the window: they are sold as they are.".into()));
            v.push(of("regulator", "To the window over the street: there and back, once in every bar, for a day."));
            v.push(("round", "Once more round".into(), "They hang there as if they had only just come.".into()));
            v
        }
        What::Head => vec![
            of("wipe.a", "It is said to them until they do not know it any more."), of("exam.a", "Looked at."), of("quiet", "Switched off, and put to bed."), of("wipe.b", "The same, a storey lower."), of("wipe.c", "The same, where the river comes up from the fires."),
            ("weigh.a", "Up, to the Store".into(), "Lifted out behind the counter: with a price on it.".into()),
            ("old", "The slot".into(), "The next time that they come past the old lady the lid goes up.".into()),
            ("round", "Once more round".into(), "As if they were on the river for the first time. A day longer.".into()),
        ],
        _ => vec![],
    }
}
/// Is there a way for them to that from where they are? Err: why there is none.
fn can_be_sent(g: &Graph, m: &Mill, t: &bloom_mill::flow::Token<super::Cargo>, to: &str) -> Result<(), String> {
    let no = |s: &str| Err(s.to_string());
    let d = &t.c.docket;
    let Some(q) = g.gears.as_deref() else { return no("Not in this house.") };
    if d.errand != Errand::None { return no("Somebody has come for them. They are on their way up."); }
    if d.order != 0 { return no("They have been ordered as something. That goes before everything."); }
    let w = match t.at {
        Where::In(_) => return no("They are in the middle of something. When it has let go of them."),
        Where::Kept(..) | Where::Floor => return no("They are kept there. There is no gate where they are."),
        Where::On(w) => w,
    };
    let way = &g.ways[w as usize];
    // (nobody gets a new destination while they hang in a fall; and on a pier it is decided)
    if q.goes_with(w).is_some() || way.id.starts_with("fan.") || way.id.starts_with("pier") || matches!(way.id.as_str(), "drop" | "skip") { return no("They hang in the wall, or in a fall. Nobody gets a new destination there."); }
    if to == "round" { return Ok(()); }
    if d.what == What::Head {
        if to == "old" || to == "weigh.a" { return Ok(()); }
        if g.find(to).is_none_or(|s| !m.works.flow.runs(g, s as usize)) { return no("It stands. Somebody is holding it, or there is no current there."); }
        if to == "quiet" && !d.on { return no("They are off already."); }
        return Ok(());
    }
    let wheel = q.is_on_a_wheel(w).is_some();
    let below = way.floor == -49;
    let rows = ROWS.iter().any(|r| r.1[0] == to);
    match to {
        _ if rows && d.big() => no("They are too large for the wall."),
        _ if rows && below => no("They are on the floor. There is no way up again but the skip."),
        "gills" if wheel || below => no("There is no way back under the square from there."),
        "gills" if !d.some => no("There would have to be somebody in it."),
        "hat" if below => no("The skip goes from under the roof. From here there is the door of the fire."),
        "regulator" if !wheel => no("He is chosen off the great wheel."),
        "regulator" if !d.some || !d.on || d.big() => no("Whoever hangs there has to be awake, and to swing evenly."),
        "regulator" if g.find("regulator").is_some_and(|s| m.works.flow.kept(s).next().is_some() || m.works.flow.posts[s as usize].run.is_some()) => no("Somebody hangs there. For a day."),
        "cuber.a" | "mangle" if d.big() => no("They are too large for that."),
        _ if g.find(to).is_some_and(|s| m.works.flow.posts[s as usize].halt || m.works.flow.posts[s as usize].stuck) => no("It stands."),
        _ => Ok(()),
    }
}
/// It is written on their docket.
fn is_told(g: &Graph, m: &mut Mill, tok: Tok, to: &str, now: Ms) {
    let wheel = |w: Tr| g.gears.as_deref().is_some_and(|q| q.is_on_a_wheel(w).is_some());
    let on = matches!(m.works.flow.get(tok).map(|t| t.at), Some(Where::On(w)) if wheel(w));
    let s = g.find(to);
    let t = m.works.flow.tok_mut(tok);
    let d = &mut t.c.docket;
    let head = d.what == What::Head;
    match to {
        "round" => { (d.since, d.rounds) = (now, 0); d.looked = now; t.to = None; }
        "old" => { (d.rounds, d.letter) = (9, if d.letter == Letter::K { Letter::H } else { d.letter }); t.to = None; }
        "weigh.a" => { d.errand = Errand::Store; t.to = None; }
        "gills" => { d.letter = Letter::W; t.to = None; }
        "hat" => { d.letter = Letter::D; t.to = if on { s } else { None }; }
        _ if head => { for c in ["wipe", "exam", "quiet"] { if to.starts_with(c) { unclip(d, c); } } t.to = s; }
        "regulator" => t.to = s,
        _ if ROWS.iter().any(|r| r.1[0] == to) => { d.letter = if to == ROWS[3].1[0] { Letter::B } else { Letter::A }; t.to = if on { s } else { None }; }
        // (down: whoever is called to a press on the floor hangs on the small wheel first)
        _ => { d.letter = Letter::C; t.to = if on || g.gears.is_some() { s } else { None }; }
    }
}
/// As if they had never been there.
fn unclip(d: &mut bloom_mill::works::Docket, make: &str) {
    if let Some(i) = bloom_mill::works::CLIPS.iter().position(|c| *c == make) { d.clips &= !(1 << i); }
}
impl Society {
    /// So late it was, as she types it.
    pub(super) fn at_that_hour(&self, t: f64) -> String {
        let m = (t.rem_euclid(DAY)) as u32;
        format!("{:02}:{:02}", m / 60 % 24, m % 60)
    }
    /// Whose hand it was, in a word.
    pub(super) fn whose_hand(&self, by: Id) -> String {
        match by { 0 => "HOUSE".into(), PLAYER => "YOU".into(), id => self.p(id).given.to_uppercase() }
    }
}
// ------------------------------------------------------------------------------------------------ the eye

/// Whoever runs a station lends one their eyes: who, what they are called, where those are, what is in front of them, and where they look when they would rather not.
#[derive(Clone, Debug, PartialEq)]
pub struct Lens {
    pub who: Id,
    pub name: String,
    pub make: &'static str,
    pub at: Vec3,
    pub to: Vec3,
    pub away: Vec3,
    pub looks_away: bool,
    pub words: String,
}
/// What whoever runs a machine says to it that somebody wants to look out of their eyes: by how they are, two for each; and what those two say whose machine has nobody in it.
const EYES: [(Bent, [&str; 2]); 5] = [
    (Bent::Exact, ["This is what I see. It is always this.", "Third from the left is new. The rest you have seen."]),
    (Bent::Fond, ["Look at the hands. One learns more from the hands.", "I'll keep quite still, so that you can see properly."]),
    (Bent::Sour, ["I've seen it. You look.", "If it helps you. It never helped me."]),
    (Bent::Soft, ["I would rather look at the wall. I know what it sounds like.", "Must I? Then only as long as you are looking too."]),
    (Bent::Keen, ["Have you ever seen it from in here? Nobody has ever asked!", "Wait, wait. Now. Look now."]),
];
impl Stage {
    /// Whose eyes one has for a station, if one asks for them up there.
    pub fn lens_of(&self, l: Place, st: &str) -> Option<Lens> {
        let g = self.soc.works.mills.plans.get(&l)?;
        let m = self.soc.works.mills.at(l)?;
        let s = g.find(st)?;
        let q = layout(m.house).machines.get(s as usize)?;
        let room = self.soc.room_of(l, s)?;
        let make = station::by_id(q.make)?;
        // ---- what is in front of them: whoever is in it, and if nobody is, where somebody would be
        let within = m.works.flow.posts[s as usize].run.as_ref().and_then(|r| r.toks.iter().copied().find(|t| *t != 0)).and_then(|t| self.soc.where_on_the_line(super::key(l), t)).map(|p| p.0 + Vec3::Y * 1.1);
        let mid = room.transform_point3(Vec3::new(0.0, 1.35_f32.min(make.room[2] * 0.5), -0.4));
        let to = within.filter(|p| p.distance(mid) < 14.0).unwrap_or(mid);
        // ---- and where they are: at the end of their neck, or on their own shoulders; and where nobody runs it there is a lamp over the desk, and in that
        let head = m.built.iter().find(|b| b.0 == s && b.1 == 0).map(|b| b.2);
        let who = head.unwrap_or_else(|| self.soc.hand_at(l, g, s));
        let neck = head.and_then(|_| {
            let rig = make.bones(&q.spec);
            let k = rig.sockets.iter().find(|k| k.name == "neck.0")?;
            Some(room.transform_point3(rig.solve(&rig.still(), &[]).bones[k.bone as usize].transform_point3(k.at + Vec3::Y * 0.22)))
        });
        let at = neck.or_else(|| self.get(who).filter(|a| who > PLAYER && a.pos.distance(mid) < 14.0).map(|a| a.eye())).unwrap_or_else(|| room.transform_point3(Vec3::new(-1.7, (make.room[2] * 0.62).clamp(2.1, 6.0), -3.6)));
        let (bent, _) = if who != 0 { super::crew::takes_to_it(self.soc.p(who)) } else { (Bent::Exact, 0.5) };
        let day = (self.soc.clock.t / DAY) as i64;
        let d = hash(self.soc.seed, &[who as i64, s as i64, day, 0xE7E5]);
        let words = if who == 0 || !self.soc.p(who).wakeful() { String::new() } else { EYES.iter().find(|e| e.0 == bent).map_or(String::new(), |e| e.1[(d & 1) as usize].to_string()) };
        // (somebody who cannot bear it looks at the wall; and one who has seen it a thousand times, now and then at the clock)
        let looks_away = who != 0 && (bent == Bent::Soft || bent == Bent::Sour && d >> 8 & 3 == 0);
        let side = (to - at).cross(Vec3::Y).normalize_or(Vec3::X) * if d >> 4 & 1 == 0 { 1.0 } else { -1.0 };
        Some(Lens { who, name: if who == 0 { String::new() } else { self.soc.p(who).given.clone() }, make: make.name, at, to, away: at + (to - at) * 0.25 + side * 3.0 - Vec3::Y * 0.4, looks_away, words })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::bay::tests::visit;
    use crate::life::mill::own_hands::Stands;
    use bloom_mill::flow::circuit::{CHUTES, FEED, NAMES};
    use bloom_mill::pulse::LONG;

    /// A great house on the lot of a town works, and the player stands in its cabin, before the desk.
    fn up_there(house: u8) -> (Stage, Place, Arc<Graph>) {
        let (mut st, _, l) = visit();
        st.soc.works.mills.watched = Some(l);
        st.soc.is_a_great_one(l, house);
        let g = st.soc.plan_at(l).expect("a plan");
        let r = st.soc.room_of(l, g.st("control")).expect("a room");
        st.you.pos = r.transform_point3(Vec3::new(0.1, 0.05, 1.35));
        st.you.eye = st.you.pos + Vec3::Y * 1.62;
        (st, l, g)
    }
    fn mill(st: &Stage, l: Place) -> &Mill {
        st.soc.works.mills.at(l).expect("a works")
    }
    /// So many seconds of its own clock.
    fn goes_on(st: &mut Stage, l: Place, secs: f32) {
        let step = st.soc.pace as f64;
        for _ in 0..secs as u32 { st.soc.clock.t += step; st.soc.runs_on(l, st.soc.clock.t); }
        if let Err(e) = mill(st, l).sound(&st.soc.works.mills.plans[&l]) { panic!("{e}"); }
    }
    fn last(st: &Stage, l: Place) -> Typed {
        mill(st, l).desk.as_ref().and_then(|p| p.lines.last()).expect("something is typed").clone()
    }

    /// The words of the commands and those of the machine that plays them are the same, one for one.
    #[test]
    fn every_command_has_its_score() {
        assert_eq!(Does::ALL.len(), control::MAKE.options.len());
        for (k, d) in Does::ALL.iter().enumerate() { assert_eq!((*d as usize, format!("{d:?}").to_lowercase().as_str()), (k, control::MAKE.options[k].id)); }
    }
    /// Every lever up there does what it says, is typed in the same moment, and does nothing a second time; and let go of, everything is as it was.
    #[test]
    fn what_is_done_from_there_is_done() {
        for house in [plan::MERIDIAN, plan::KUROGANE] {
            let (mut st, l, g) = up_there(house);
            let q = g.gears.as_deref().expect("it goes by a beat").clone();
            assert!(st.is_at_the_master_desk(l));
            let was = mill(&st, l).works.flow.clone();
            for what in control::GANGS.iter().chain(&WHEELS).chain(&RINGS).copied().chain(["brake", "skip"]) {
                let held = |st: &Stage| { let f = &mill(st, l).works.flow; if what == "brake" { f.brake } else if let Some(k) = q.gang(what) { f.gangs[k].halt } else if let Some(k) = q.wheel(what) { f.wheels[k].halt } else if let Some(k) = q.ring(what) { q.rings[k].ways.iter().all(|w| f.lanes[*w as usize].halt) } else { f.lanes[g.tr(what) as usize].halt } };
                let n = mill(&st, l).desk.as_ref().map_or(0, |p| p.typed);
                st.holds_from_the_desk(l, what, true).unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(held(&st), "{what} is not held");
                assert!(st.holds_from_the_desk(l, what, true).is_err(), "{what} is held twice");
                assert_eq!((last(&st, l).by, last(&st, l).does), (PLAYER, Does::Hold));
                st.holds_from_the_desk(l, what, false).unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(!held(&st), "{what} is held still");
                assert_eq!(mill(&st, l).desk.as_ref().map_or(0, |p| p.typed), n + 2, "{what} has been typed");
            }
            assert!(st.holds_from_the_desk(l, "nothing of that name", true).is_err());
            // ---- the mains: all but what falls
            for (n, name) in NAMES.iter().enumerate() {
                let r = st.throws_a_main_up_there(l, n as u8, true);
                assert_eq!(r.is_ok(), n as u8 != CHUTES, "{name}: {r:?}");
                if r.is_ok() { assert_eq!(mill(&st, l).works.flow.power, u8::MAX & !(1 << n)); st.throws_a_main_up_there(l, n as u8, false).expect("it goes back"); }
            }
            // ---- the lamps: nothing else stands still for that
            st.blacks_out(l, true).or_else(|_| st.blacks_out(l, true)).expect("it goes dark");
            assert!(mill(&st, l).desk.as_ref().is_some_and(|p| p.dark) && mill(&st, l).works.flow.power == u8::MAX);
            st.blacks_out(l, false).or_else(|_| st.blacks_out(l, false)).expect("there is light");
            // ---- and all of it: whoever hangs there is awake all the same when it begins again. (He wants to hear that twice)
            assert!(st.stops_everything(l, true).is_err(), "he has said nothing");
            st.stops_everything(l, true).expect("everything stands");
            let f = &mill(&st, l).works.flow;
            assert!(f.brake && f.power == 1 << FEED | 1 << CHUTES);
            st.stops_everything(l, false).expect("and goes on");
            let f = &mill(&st, l).works.flow;
            assert_eq!((f.brake, f.power, &f.still), (was.brake, was.power, &was.still));
            assert!(f.lanes.iter().zip(&was.lanes).all(|(a, b)| a.halt == b.halt) && f.posts.iter().zip(&was.posts).all(|(a, b)| a.halt == b.halt));
        }
    }
    /// From anywhere else nothing of it can be done, and one is told where one would have to stand.
    #[test]
    fn one_has_to_stand_there() {
        let (mut st, l, _) = up_there(2);
        st.you.pos += Vec3::new(0.0, 0.0, 20.0);
        assert!(!st.is_at_the_master_desk(l));
        for r in [st.holds_from_the_desk(l, "row1", true), st.turns_the_beat(l, 0.0), st.blacks_out(l, true), st.stops_everything(l, true), st.tears_off_the_paper(l)] { assert!(r.is_err_and(|e| e.contains("stand up there"))); }
        assert!(mill(&st, l).desk.as_ref().is_none_or(|p| p.lines.is_empty()), "and nothing is typed");
    }
    /// Every station can be run from there with the levers of its own desk, and it is typed who has done it.
    #[test]
    fn every_station_is_within_reach() {
        let (mut st, l, g) = up_there(2);
        goes_on(&mut st, l, 40.0);
        let (mut held, mut all) = (0, 0);
        for p in g.posts.clone().iter().filter(|p| station::by_id(p.make).is_some()) {
            all += 1;
            let d = st.desk_there(l, p.id).unwrap_or_else(|| panic!("{} has no desk", p.id));
            let r = st.holds_there(l, p.id, true);
            assert_eq!(r.is_ok(), d.stands == Stands::Works, "{}: {r:?}", p.id);
            assert!(r.as_ref().is_err_and(|e| !e.contains("stand at it")) || r.is_ok(), "{}: {r:?}", p.id);
            if r.is_ok() {
                held += 1;
                assert!(last(&st, l).words.starts_with(&station::by_id(p.make).expect("a machine").name.to_uppercase()), "{:?}", last(&st, l));
                assert!(st.holds_there(l, p.id, false).is_ok());
            }
        }
        assert!(all > 120 && held > 12, "{held} of {all} were at work");
    }
    /// The wheel is turned: from the next beat on the house goes by it, whatever has begun is as far on in its score as it was, and nobody is lost or stands still for it.
    #[test]
    fn the_beat_is_turned_and_nobody_jumps() {
        let (mut st, l, _) = up_there(3);
        goes_on(&mut st, l, 90.0);
        for v in [0.0f32, 1.0, 0.4] {
            let into = |st: &Stage| -> Vec<(St, f32, f32)> { let m = mill(st, l); m.tasks.iter().filter_map(|(s, t)| { let r = m.works.flow.posts[*s as usize].run.as_ref()?; Some((*s, r.t as f32 / t.slow, r.long as f32 / t.slow)) }).collect() };
            let was = into(&st);
            assert!(was.len() > 10, "hardly anything goes on");
            st.turns_the_beat(l, v).or_else(|_| st.turns_the_beat(l, v)).expect("it turns");
            for (a, b) in was.iter().zip(&into(&st)) { assert!(a.0 == b.0 && (a.1 - b.1).abs() < 12.0 && (a.2 - b.2).abs() < 12.0, "{a:?} and {b:?}"); }
            assert_eq!(mill(&st, l).works.flow.pulse.beat(), beat_at(v) / 5 * 5);
            let (gone, from) = (mill(&st, l).works.flow.gangs.iter().map(|g| g.gone).sum::<u32>(), mill(&st, l).works.jobs);
            goes_on(&mut st, l, 200.0);
            assert!(mill(&st, l).works.flow.gangs.iter().map(|g| g.gone).sum::<u32>() > gone, "no wall has moved since");
            assert!(mill(&st, l).works.jobs > from + 20, "nothing has begun since");
        }
        assert!(wheel_at(LONG) > 0.5 && wheel_at(beat_at(0.0)) == 0.0 && wheel_at(beat_at(1.0)) == 1.0);
    }
    /// What has been asked for is played by the machine, one after the other; and until then every lever on it stands as it stood before.
    #[test]
    fn the_machine_shows_what_has_been_done() {
        let (mut st, l, g) = up_there(2);
        goes_on(&mut st, l, 30.0);
        let s = g.st("control");
        // (she may be reading out just now)
        for _ in 0..60 { if mill(&st, l).works.flow.posts[s as usize].run.is_none() { break; } goes_on(&mut st, l, 1.0); }
        let before = control::Told::of(mill(&st, l).desk_stands(&g).0);
        st.throws_a_main_up_there(l, circuit::HEADS, true).or_else(|_| st.throws_a_main_up_there(l, circuit::HEADS, true)).expect("off");
        assert_eq!(control::Told::of(mill(&st, l).desk_stands(&g).0).mains, before.mains, "the lever has gone over before the hand was on it");
        assert_eq!(mill(&st, l).works.flow.power >> circuit::HEADS & 1, 0, "and it is off all the same");
        let mut seen = vec![];
        for _ in 0..40 { goes_on(&mut st, l, 1.0); if let Some(t) = mill(&st, l).task(s).filter(|_| mill(&st, l).works.flow.posts[s as usize].run.is_some()) { if seen.last() != Some(&t.option) { seen.push(t.option.clone()); } } }
        // (its own mains are among those: then it has no current, and shows it when there is some again)
        st.throws_a_main_up_there(l, circuit::HEADS, false).expect("on");
        for _ in 0..40 { goes_on(&mut st, l, 1.0); if let Some(t) = mill(&st, l).task(s).filter(|_| mill(&st, l).works.flow.posts[s as usize].run.is_some()) { if seen.last() != Some(&t.option) { seen.push(t.option.clone()); } } }
        assert!(seen.contains(&"main".to_string()), "{seen:?}");
        assert!(mill(&st, l).desk.as_ref().is_some_and(|p| p.shows.is_empty() && p.stood.is_none()), "something has not been shown");
        assert_eq!(control::Told::of(mill(&st, l).desk_stands(&g).0).mains, u8::MAX);
    }
    /// Whoever is sent somewhere is there after a while; whoever hangs where nobody gets a new destination is not, and one is told so.
    #[test]
    fn whoever_is_sent_somewhere_gets_there() {
        let (mut st, l, g) = up_there(2);
        goes_on(&mut st, l, 60.0);
        let q = g.gears.as_deref().expect("wheels").clone();
        // ---- off a wheel, to the first box of a row
        let on: Vec<Tok> = mill(&st, l).works.flow.toks.iter().filter(|t| matches!(t.at, Where::On(w) if q.is_on_a_wheel(w).is_some()) && t.to.is_none() && t.c.docket.some && !t.c.docket.big() && t.c.docket.errand == Errand::None && t.c.docket.order == 0).map(|t| t.id).take(3).collect();
        assert!(!on.is_empty(), "nobody hangs on the wheels");
        for t in &on {
            let goals = st.whereto_from_the_desk(l, *t);
            assert!(goals.iter().any(|g| g.to == ROWS[0].1[0] && g.why.is_none()), "{goals:?}");
            let said = st.sends_from_the_desk(l, *t, ROWS[0].1[0]).expect("on the way");
            assert!(said.contains("next gate"), "{said}");
        }
        let there = |st: &Stage, t: Tok| { let m = mill(st, l); let Some(x) = m.works.flow.get(t) else { return true }; matches!(x.at, Where::In(s) if ROWS[0].1.contains(&g.posts[s as usize].id)) || matches!(x.at, Where::On(w) if q.goes_with(w).is_some()) || x.c.docket.has("undoer") };
        let mut came = vec![false; on.len()];
        for _ in 0..60 { goes_on(&mut st, l, 15.0); for (k, t) in on.iter().enumerate() { came[k] |= there(&st, *t); } if came.iter().all(|c| *c) { break; } }
        assert!(came.iter().any(|c| *c), "none of them has got there in a quarter of an hour");
        // ---- in the wall nobody is asked any more
        let deep = mill(&st, l).works.flow.toks.iter().find(|t| matches!(t.at, Where::On(w) if q.goes_with(w).is_some()) && t.c.docket.what == What::Body && t.c.docket.some).map(|t| t.id);
        if let Some(t) = deep { assert!(st.whereto_from_the_desk(l, t).iter().all(|g| g.to == "round" || g.why.is_some())); assert!(st.sends_from_the_desk(l, t, "press.w").is_err()); }
    }
    /// Somebody is let go from there, and stands in the street, and is nobody's; and somebody else has been called in their place.
    #[test]
    fn whoever_is_let_go_stands_in_the_street() {
        let (mut st, l, g) = up_there(2);
        goes_on(&mut st, l, 60.0);
        let q = g.gears.as_deref().expect("wheels").clone();
        let (tok, who) = mill(&st, l).works.flow.toks.iter().filter(|t| matches!(t.at, Where::On(w) if q.is_on_a_wheel(w).is_some()) && t.c.docket.what == What::Body && t.c.docket.errand == Errand::None && t.c.docket.order == 0)
            .find_map(|t| Some((t.id, t.c.who().filter(|i| st.soc.p(*i).droid.as_deref().is_some_and(|d| d.torso.is_some()))?))).expect("somebody whole");
        let called = |st: &Stage| mill(st, l).works.flow.toks.iter().filter(|t| t.to.is_some()).count();
        let n = called(&st);
        let said = st.lets_go_from_the_desk(l, tok).expect("they go");
        assert!(said.contains(&st.soc.p(who).given), "{said}");
        assert!(!said.contains("instead") || called(&st) == n + 1, "nobody has been called instead: {said}");
        for _ in 0..160 { if mill(&st, l).token_of(who).is_none() { break; } goes_on(&mut st, l, 10.0); }
        assert!(mill(&st, l).token_of(who).is_none(), "they hang there still");
        let p = st.soc.p(who);
        assert!(p.alive() && p.droid.as_deref().is_some_and(|d| d.berth.line().is_none() && d.owner == 0), "{:?}", p.droid.as_deref().map(|d| d.berth));
        assert!(!mill(&st, l).store.iter().any(|o| matches!(o.it, It::Soul(i) if i == who)), "they are for sale");
        crate::life::made::tests::in_order(&st.soc);
    }
    /// Whoever has been shown out today he does not let near it; that is typed as well, and nothing else has happened.
    #[test]
    fn he_lets_one_or_does_not() {
        let (mut st, l, g) = up_there(2);
        goes_on(&mut st, l, 5.0);
        let him = mill(&st, l).runs_it(g.st("control"));
        assert!(him != 0 && st.soc.p(him).wakeful(), "nobody hangs over it");
        assert!(st.holds_from_the_desk(l, "row2", true).is_ok() && st.holds_from_the_desk(l, "row2", false).is_ok(), "whoever has only just come up is let");
        let now = st.soc.clock.t;
        st.soc.works.mills.at_mut(l).expect("a works").guest_mut(PLAYER).out = now;
        let power = mill(&st, l).works.flow.power;
        for r in [st.holds_from_the_desk(l, "row1", true), st.throws_a_main_up_there(l, 0, true), st.blacks_out(l, true)] { assert!(r.is_err_and(|e| e.contains(&st.soc.p(him).given))); }
        assert_eq!((last(&st, l).does, mill(&st, l).works.flow.power), (Does::No, power));
        assert!(!mill(&st, l).works.flow.gangs.iter().any(|g| g.halt));
        // (looking is free)
        st.looks_from_the_desk(l, "drain.a").expect("one may look");
    }
    /// The paper is torn off, and it lies in the bag with everything on it; what is typed after that stands on a new one. And it is all there when the world is opened again.
    #[test]
    fn the_paper_is_torn_off_and_kept() {
        let (mut st, l, _) = up_there(3);
        st.holds_from_the_desk(l, "road4", true).expect("held");
        st.holds_from_the_desk(l, "road4", false).expect("on");
        let kept = serde_json::to_string(&st.soc.works.mills.at(l).expect("a works").desk).expect("written down");
        let again: Option<Box<Paper>> = serde_json::from_str(&kept).expect("read again");
        assert_eq!(again.as_ref().map(|p| (p.lines.clone(), p.count.clone(), p.typed)), mill(&st, l).desk.as_ref().map(|p| (p.lines.clone(), p.count.clone(), p.typed)));
        st.tears_off_the_paper(l).expect("it comes off");
        let text: Vec<String> = st.soc.p(PLAYER).bag.iter().filter_map(|x| x.text.as_deref().map(|t| t.to_string())).collect();
        assert!(text.iter().any(|t| t.contains("ROAD FOUR: HELD") && t.contains("ROAD FOUR: GOES ON") && t.contains("YOU")), "{text:?}");
        assert_eq!(mill(&st, l).desk.as_ref().map(|p| p.lines.len()), Some(1));
        st.holds_from_the_desk(l, "row1", true).expect("held");
        assert_eq!(last(&st, l).words, "ROW ONE: HELD");
        assert_eq!(read_out(&[(Does::Hold, 3), (Does::Look, 2), (Does::Count, 9)])[3..], ["Looked at: two".to_string(), "Held: three".into()]);
    }
    /// Now and then one of those who work there stands at the wheel, and it is they who have turned it: that is typed under their name, and by the books they are there.
    #[test]
    fn one_can_walk_in_on_somebody_at_the_wheel() {
        let (mut st, l, g) = up_there(2);
        st.is_at_the_page_up_there(l, false);
        let mut found = None;
        for _ in 0..70 {
            goes_on(&mut st, l, 60.0);
            if let Some((id, since)) = st.soc.who_has_gone_up(l) { if since > 120_000 && mill(&st, l).hand(id).is_some_and(|h| h.at == g.find("control")) { found = Some(id); break; } }
        }
        let id = found.expect("in an hour nobody has gone up");
        let wheel = st.soc.room_of(l, g.st("control")).expect("a room").transform_point3(AT_THE_WHEEL.0.into());
        assert!(st.soc.lever_of(l, "control").is_some_and(|q| q.0.distance(wheel) < 0.01));
        assert!(mill(&st, l).desk.as_ref().is_some_and(|p| p.lines.iter().any(|t| t.by == id && t.does == Does::Wheel)) || (mill(&st, l).works.flow.pulse.beat() as i32 - 1165).abs() < 60, "somebody has stood there and done nothing");
    }
    /// Whoever has brought somebody that day is let up now and then, and says what is to be done with them: it is typed under their name. Nobody of the house does it for them, and nobody whom the player has brought is touched.
    #[test]
    fn whoever_has_brought_somebody_may_say_where_they_go() {
        let (mut st, l, g) = up_there(2);
        st.is_at_the_page_up_there(l, false);
        goes_on(&mut st, l, 60.0);
        let q = g.gears.as_deref().expect("it goes by a beat");
        let by = (1..st.soc.people.len() as Id).find(|i| *i != PLAYER && st.soc.p(*i).alive() && !st.soc.p(*i).made()).expect("somebody of the town");
        let t = st.soc.clock.t;
        let hangs: Vec<(Tok, u32)> = mill(&st, l).works.flow.toks.iter().filter(|k| matches!(k.at, Where::On(w) if q.is_on_a_wheel(w).is_some()) && k.c.docket.some && !k.c.docket.big() && k.c.docket.errand == Errand::None && k.c.docket.order == 0).map(|k| (k.id, k.c.docket.lot)).collect();
        assert!(!hangs.is_empty(), "nobody hangs there");
        // ---- all of them the player's: then he lets nobody up
        let sent = |st: &Stage| mill(st, l).desk.as_ref().map_or(0, |p| p.lines.iter().filter(|x| x.does == Does::Send).count());
        let brought = |st: &mut Stage, who: Id| { let m = st.soc.works.mills.at_mut(l).unwrap(); for p in m.lots.iter_mut() { (p.by, p.when) = (who, t); } for (k, _) in &hangs { if m.works.flow.get(*k).is_some() { m.works.flow.tok_mut(*k).to = None; } } };
        let s = g.st("control");
        brought(&mut st, PLAYER);
        st.soc.somebody_is_let_up(l, &g, s);
        assert_eq!(sent(&st), 0, "he has let somebody do that with whom the player has brought");
        // ---- and all of them somebody's of the town
        brought(&mut st, by);
        st.soc.somebody_is_let_up(l, &g, s);
        assert_eq!(sent(&st), 1);
        let line = last(&st, l);
        assert!(line.by == by && line.words.starts_with("LOT "), "{line:?}");
        goes_on(&mut st, l, 20.0);
    }
    /// As long as nobody stands there he sees to it himself now and then, and it stands on the same paper under his name; as long as somebody does he keeps his hand off it.
    #[test]
    fn when_nobody_is_there_he_does_it_himself() {
        let (mut st, l, _) = up_there(2);
        st.is_at_the_page_up_there(l, true);
        goes_on(&mut st, l, 420.0);
        assert!(mill(&st, l).desk.as_ref().is_none_or(|p| p.lines.iter().all(|t| t.does == Does::Count)), "he has put his hand in");
        st.is_at_the_page_up_there(l, false);
        let him = mill(&st, l).runs_it(st.soc.works.mills.plans[&l].st("control"));
        let mut did = 0;
        for _ in 0..40 { goes_on(&mut st, l, 60.0); did = mill(&st, l).desk.as_ref().map_or(0, |p| p.lines.iter().filter(|t| t.by == him && t.by != 0).count()); if did >= 2 { break; } }
        assert!(did >= 2, "in forty minutes he has done {did} things");
        let b = mill(&st, l).works.flow.pulse.beat();
        assert!((1090..=1260).contains(&b), "and the beat is {b}");
    }
    /// Every storey and column of the two walls has its address, and it is painted on it like that.
    #[test]
    fn every_box_has_an_address() {
        let g = plan::graph(plan::MERIDIAN, &|_| None);
        let mut seen: Vec<String> = vec![];
        for p in &g.posts {
            let a = address(&g, p.id);
            assert!(!a.is_empty(), "{} is nowhere", p.id);
            if let Some((w, r, c)) = in_the_wall(p.id) {
                assert!(!seen.contains(&a), "two are at {a}");
                assert_eq!(station_in(control::hole(w, r, c) as usize), Some(p.id));
                seen.push(a);
            }
        }
        assert_eq!(address(&g, "drain.b"), "D28 left");
    }
}
