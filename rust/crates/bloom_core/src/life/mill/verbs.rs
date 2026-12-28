//! What somebody can do there with their own two hands: the red button, a lever, up to the elbow in the works; and whoever hangs there can be let down, if there is anybody who would.
//!
//! A key does what it says. Which of them there are goes by what one is looking at (`Stage::verbs_there`), and what comes of it is in `desk.rs` and in `engine.rs`, for anybody who does it.

use super::desk::Which;
use super::floor::Floor;
use super::stores::stores;
use super::*;
use crate::civ::track::How;
use crate::droid::Go;
use crate::life::engine::{self, Op};
use crate::life::hands::{Aim, Then, Verb};
use crate::life::person::PLAYER;
use crate::life::stage::Stage;
use crate::world::props::{p, Prop};
use crate::world::rig;

/// So far one can still reach up to somebody who hangs there, or across to a lever, metres.
const REACH: f32 = 4.4;

/// Somebody presses something red, and it says what will happen.
fn button(halted: bool) -> Verb {
    if halted { Verb::Go } else { Verb::Halt }
}

impl Stage {
    /// The plant that a piece of furniture belongs to, and which of its machines it is.
    pub(in crate::life) fn machine_there(&self, q: &Prop) -> Option<(Place, u8, &Mill, &Arc<Floor>)> {
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32)?;
        let (m, f) = (self.soc.mill(l)?, self.soc.floor_of(l)?);
        let k = f.stands.iter().position(|s| s.q.id == q.id)?;
        Some((l, k as u8, m, f))
    }
    /// What there is to do with somebody the plant has, or with one of its machines, or with one of those that hold a head. Nothing, if it is none of those.
    pub(in crate::life) fn verbs_there(&self, a: &Aim) -> Option<Vec<Verb>> {
        match a {
            Aim::Person { id, dist, .. } => {
                let (m, l) = self.soc.on_the_line(*id)?;
                let f = self.soc.floor_of(m.lot)?;
                if *dist > REACH {
                    return Some(vec![]);
                }
                let q = self.soc.p(*id);
                let mut v = vec![if q.wakeful() { Verb::Talk } else { Verb::SwitchOn }];
                let only = q.droid.as_ref().is_some_and(|d| d.go() == Go::Not);
                match l.spot {
                    Spot::On { line, .. } => match f.lines[line as usize].t.how {
                        How::Chute => {}
                        How::Rail => v.extend([Verb::LetDown, button(m.lines[line as usize].halt.is_some() || m.halt.is_some())]),
                        _ => v.push(if only { Verb::Take } else { Verb::LetDown }),
                    },
                    Spot::In { st, .. } => v.extend([if only { Verb::Take } else { Verb::LetDown }, button(m.stations[st as usize].halt.is_some() || m.halt.is_some())]),
                    Spot::Kept { .. } => v.push(if only { Verb::Take } else { Verb::LetDown }),
                }
                if l.fate == Fate::Whole && q.droid.as_ref().is_some_and(|d| d.price.is_some()) {
                    // (there is a number on them, and somebody who will want to see the money)
                    v.push(Verb::Trade);
                }
                Some(v)
            }
            Aim::Prop { prop, dist, .. } => {
                if engine::Op::of(prop.kind).next().is_some() && prop.kind != p::WAKING_FRAME {
                    return Some(if *dist < REACH { vec![Verb::Ask, Verb::Look] } else { vec![] });
                }
                let (_, k, m, f) = self.machine_there(prop)?;
                if *dist > REACH {
                    return Some(vec![]);
                }
                let s = &m.stations[k as usize];
                Some(match prop.kind {
                    p::STOP_POST => vec![button(m.halt.is_some())],
                    p::CONSOLE => vec![Verb::Ask, button(m.halt.is_some())],
                    p::WEIGH_CRADLE | p::HATCH | p::WAIT_MARK => vec![Verb::Sift, Verb::Look],
                    p::RAIL_FORK | p::THROAT => vec![Verb::Look],
                    _ => {
                        let mut v = vec![];
                        if s.jam > 0.0 { v.push(Verb::Reach) }
                        if prop.kind == p::CHOIR { v.push(Verb::Sift) }
                        v.extend([Verb::Look, button(s.halt.is_some() || m.halt.is_some())]);
                        let _ = f;
                        v
                    }
                })
            }
            _ => None,
        }
    }
    /// And it is done.
    pub(in crate::life) fn does_there(&mut self, v: Verb, a: &Aim) -> Option<Then> {
        let said = |r: Result<String, String>| Some(match r { Ok(s) | Err(s) if !s.is_empty() => Then::Say(s), _ => Then::Nothing });
        match (v, a) {
            (Verb::LetDown, Aim::Person { id, .. }) => {
                let given = self.soc.p(*id).given.clone();
                let r = self.takes_them_down(PLAYER, *id);
                let q = self.soc.p(*id);
                let (awake, walks) = (q.wakeful(), q.droid.as_ref().is_some_and(|d| d.go() != crate::droid::Go::Not));
                said(r.map(|_| match (awake, walks) {
                    (true, true) => format!("The ring gives, and then the cuffs. {given} has not stood on anything for some time, and holds on to you. Whoever works here will have them back if they are left by themselves."),
                    (true, false) => format!("The ring gives, and what there is of {given} comes down at your feet. They cannot walk out of here. Somebody would have to carry them."),
                    (false, _) => format!("The ring gives, and {given} goes down like a coat off a hook. There is nobody awake in there."),
                }))
            }
            // (there is a ticket on them: it is the shop's page that knows what is on it)
            (Verb::Trade, Aim::Person { id, .. }) => self.soc.on_the_line(*id).map(|(m, _)| Then::OpenYard { lot: m.lot, page: 2 }),
            (Verb::Halt | Verb::Go, Aim::Person { id, .. }) => {
                let (lot, spot, all) = self.soc.on_the_line(*id).map(|(m, l)| (m.lot, l.spot, m.halt.is_some()))?;
                let w = match spot { _ if all => Which::All, Spot::On { line, .. } => Which::Line(line), Spot::In { st, .. } | Spot::Kept { st, .. } => Which::Stand(st) };
                let r = self.stops_it(PLAYER, lot, w);
                said(r.map(|_| String::new()))
            }
            (Verb::Halt | Verb::Go, Aim::Prop { prop, .. }) => {
                let (l, k, all) = self.machine_there(prop).map(|(l, k, m, _)| (l, k, m.halt.is_some()))?;
                let w = if all || matches!(prop.kind, p::STOP_POST | p::CONSOLE) { Which::All } else { Which::Stand(k) };
                let r = self.stops_it(PLAYER, l, w);
                said(r.map(|on| if w != Which::All { String::new() } else if on { "It goes down through all five floors, one after another, and then one can hear them.".into() } else { "Somewhere below something large takes a breath.".into() }))
            }
            (Verb::Reach, Aim::Prop { prop, .. }) => {
                let (l, k) = self.machine_there(prop).map(|q| (q.0, q.1))?;
                let r = self.reaches_in(PLAYER, l, k);
                said(r.map(|out| if out { String::new() } else { "It moves, a little. It has hold of something, or something has hold of it.".into() }))
            }
            (Verb::Ask, Aim::Prop { prop, .. }) => {
                if prop.kind == p::CONSOLE {
                    return self.machine_there(prop).map(|q| Then::OpenPlant(q.0));
                }
                Some(Then::OpenEngine(prop.id))
            }
            (Verb::Look, Aim::Prop { prop, .. }) => self.what_it_is(prop).map(Then::Say),
            _ => None,
        }
    }
    /// What one sees who looks at one of them a little longer.
    fn what_it_is(&mut self, q: &Prop) -> Option<String> {
        let r = rig::of(q.kind)?;
        if let Some((l, k, m, _)) = self.machine_there(q) {
            let s = &m.stations[k as usize];
            let who = m.held(k as usize, 0).and_then(|l| l.what.who());
            let more = if m.halt.is_some() || s.halt.is_some_and(|h| h.why != Why::Jam) { "It stands still. It is not used to that.".to_string() }
                else if s.jam > 0.0 { "Something has got into it.".into() }
                else if let Some(i) = who { let p = self.soc.p(i); if p.wakeful() { format!("{} is in it, and looks at you.", p.given) } else { format!("{} is in it, and dark.", p.given) } }
                else if stores(q.kind) { let n = m.kept(k as usize).count() + if q.kind == p::CHOIR { self.soc.whoever_is_in(q.id).len() } else { 0 }; format!("There are {n} in it.") }
                else if s.idle() { "It is waiting.".into() } else { "It is busy.".into() };
            let _ = l;
            return Some(format!("{} {more}", r.says));
        }
        let v = self.whoever_is_in(q.id);
        Some(match v.first() { Some((_, i)) => format!("{} {} is in it.", r.says, self.soc.p(*i).given), None => r.says.to_string() })
    }

    // ------------------------------------------------------------- what the pages want to know

    /// Everything that stands on one floor or another of a plant, as whoever sits at the desk has it before them: what it is called, what it is doing and to whom, which levers it has, and whether it goes.
    pub fn desk_of(&self, l: Place) -> Option<Board> {
        let (m, f) = (self.soc.mill(l)?, self.soc.floor_of(l)?);
        let name = |i: Id| self.soc.p(i).given.clone();
        // (floors are counted from the hall where they are weighed)
        let down = f.stands.iter().find(|s| s.q.kind == p::WEIGH_CRADLE).map_or(0.0, |s| s.at.translation.y);
        let rows = f.stands.iter().enumerate().filter(|s| !matches!(s.1.q.kind, p::STOP_POST | p::CONSOLE | p::THROAT | p::RAIL_FORK | p::WAIT_MARK)).map(|(k, st)| {
            let s = &m.stations[k];
            let has = m.held(k, 0);
            Row {
                st: k as u8, kind: st.q.kind, calls: st.rig.calls.to_string(), says: st.rig.says.to_string(),
                ways: st.rig.ways.iter().map(|w| (w.calls.to_string(), w.says.to_string())).collect(),
                floor: ((down - st.at.translation.y) / 8.0).round() as i32,
                who: has.and_then(|l| l.what.who()).map(|i| (i, name(i))),
                what: has.map_or(String::new(), |l| match &l.what { What::Who(_) => String::new(), What::Husk(_) => "a dark one".into(), What::Part(x, q) => if q.is_some() { "a cube".into() } else { x.limb.plain() }, What::Loose(n, _) => format!("{n:.0} kilos of it"), What::Metal(n) | What::Ingot(n) => format!("{n:.0} kilos, run"), What::Thing(s) => s.name(), What::Yoke => String::new() }),
                keeps: if stores(st.q.kind) { m.kept(k).count() as u16 + if st.q.kind == p::CHOIR { self.soc.whoever_is_in(st.q.id).len() as u16 } else { 0 } } else { 0 },
                places: st.rig.places, way: s.way, busy: !s.idle(), left: s.left(), halted: s.halt.is_some(), jam: s.jam, heat: s.heat, full: s.full, done: s.count, asked: s.asked.map(|a| a.0),
            }
        }).collect();
        // whoever is on the way: whoever is furthest along comes first; then those who wait their turn, those who go round, those who have a ticket on; and last whoever is only kept
        let turn = |l: &Load| match l.spot {
            Spot::On { line, s } if f.cold == Some(line) => (3, m.t - l.hung + 0.0 * s as f64),
            Spot::On { line, .. } if f.shop == Some(line) => (4, 0.0),
            Spot::On { s, .. } => (1, s as f64),
            Spot::In { .. } => (0, 0.0),
            Spot::Kept { st, .. } if stores(f.stands[st as usize].q.kind) => (5, 0.0),
            Spot::Kept { .. } => (2, 0.0),
        };
        let mut way: Vec<&Load> = m.loads.iter().filter(|l| l.what.who().is_some()).collect();
        way.sort_by(|a, b| { let (a, b) = (turn(a), turn(b)); a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)) });
        let line = way.into_iter().filter_map(|l| {
            let i = l.what.who()?;
            Some((i, name(i), self.soc.words_of_the_line(i).unwrap_or_default(), self.soc.p(i).wakeful()))
        }).collect();
        Some(Board { rows, line, halted: m.halt.is_some(), pace: m.pace, count: m.count, metal: m.metal, crew: self.soc.crew(l).into_iter().map(|i| (i, name(i), self.soc.minds_which(l, i).map_or(String::new(), |w| f.stands[w.stand as usize].rig.calls.to_string()))).collect() })
    }
    /// What is asked of the machine one stands before, by its place in the list.
    pub fn asked_of(&self, prop: u32) -> Option<(u16, Vec<(Id, String, bool)>, Vec<(Op, Result<crate::life::works::Bill, String>)>)> {
        let q = self.find_prop(self.you.pos, 6.0, |q| q.id == prop)?;
        let v = self.whoever_is_in(prop).into_iter().map(|(_, i)| (i, self.soc.p(i).name(), self.soc.p(i).wakeful())).collect();
        Some((q.kind, v, self.asks_there(prop)))
    }
}

/// One machine, for the page at the desk.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub st: u8,
    pub kind: u16,
    pub calls: String,
    pub says: String,
    pub ways: Vec<(String, String)>,
    /// how many floors down
    pub floor: i32,
    pub who: Option<(Id, String)>,
    pub what: String,
    /// how many of its places are taken, and how many it has
    pub keeps: u16,
    pub places: u8,
    pub way: u8,
    pub busy: bool,
    /// seconds
    pub left: f32,
    pub halted: bool,
    pub jam: f32,
    pub heat: f32,
    pub full: f32,
    pub done: u32,
    pub asked: Option<u8>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub rows: Vec<Row>,
    pub line: Vec<(Id, String, String, bool)>,
    pub halted: bool,
    pub pace: f32,
    /// `tally`
    pub count: [u32; 6],
    pub metal: f32,
    /// who works there, and where they are just now
    pub crew: Vec<(Id, String, String)>,
}
