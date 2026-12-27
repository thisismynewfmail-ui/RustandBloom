//! What one's own hands can do with somebody who is only a head.
//!
//! One points at somebody who lies there, and picks them up, or does not. With somebody in one's hands everything else one looks at
//! is somewhere to put them: a table, the collar of a lamp, a body that has nobody on it. What there is to be done is asked here
//! (`with_a_head`), said in the same words by the key and by the crosshair, and done by the same doors as everybody else goes
//! through (`berth.rs`). And whoever is in a piece of furniture is asked first, when one makes use of it: they are what makes it work.

use super::berth::soul_of;
use super::hands::{Aim, Then, Verb};
use super::handle::{capital, rest_on};
use super::item::Stack;
use super::live::*;
use super::person::*;
use super::plaint::Cue;
use super::stage::*;
use crate::droid::{Berth, Seat};
use crate::world::berths::{self, Trade};
use crate::world::props::{p, Prop};
use glam::Vec3;

/// How near one has to be to lay hands on anything, metres of looking.
const NEAR: f32 = 3.4;

impl Stage {
    /// Who that is, if it is only a head, or a head on a trunk.
    fn only_a_head(&self, id: Id) -> bool {
        self.soc.p(id).prone()
    }
    /// What can be done with a head that one looks at; or, with a head in one's hands, with whatever one looks at. The second says
    /// whether that is all there is to do. Nothing, if there is no head in it.
    pub(super) fn with_a_head(&self, a: &Aim) -> Option<(Vec<Verb>, bool)> {
        if let Aim::Person { id, dist, .. } = a {
            if !self.only_a_head(*id) {
                return None;
            }
            let q = self.soc.p(*id);
            let d = q.droid.as_ref()?;
            if *dist >= NEAR || !q.alive() {
                return Some((vec![], true));
            }
            let mut v = vec![if q.wakeful() { Verb::Talk } else { Verb::SwitchOn }];
            match d.berth {
                Berth::Set(..) => v.push(Verb::Out),
                Berth::Free => v.extend([Verb::Take, Verb::Kick]),
                Berth::Rig(..) => v.push(Verb::Take),
                _ => {}
            }
            if d.price.is_some() {
                // (there is a number on it, and somebody who will want to see the money)
                v.push(Verb::Trade);
            }
            return Some((v, true));
        }
        let held = self.in_hand(PLAYER)?;
        let mut v = vec![];
        match a {
            Aim::Prop { prop, at, dist } if *dist < NEAR => {
                if self.goes_in(held, prop, *at).is_some() {
                    v.push(Verb::In);
                } else if self.spot(a).is_some() {
                    v.push(Verb::Down);
                }
            }
            Aim::Thing { id, dist } if *dist < NEAR && self.has_no_head(*id).is_some() => v.push(Verb::On),
            Aim::Block { state, .. } if self.spot(a).is_some() && !matches!(crate::world::block::fast()[crate::world::block::id(*state) as usize].kind, crate::world::block::Kind::Door | crate::world::block::Kind::Model) => v.push(Verb::Down),
            _ => {}
        }
        (!v.is_empty()).then_some((v, false))
    }
    /// Which place of it would take them, if any would.
    fn goes_in(&self, id: Id, q: &Prop, at: Vec3) -> Option<u8> {
        let trunk = self.soc.p(id).droid.as_ref()?.torso.is_some();
        let straps = berths::how_held(q.kind) == Some(berths::Hold::Strapped);
        if berths::sockets(q.kind) == 0 && !straps || trunk != straps {
            return None;
        }
        self.room_in(q, berths::meant(q, at))
    }
    /// A body with nobody on it: which of the things that lie about.
    fn has_no_head(&self, id: u32) -> Option<usize> {
        self.things.iter().position(|t| t.id == id && t.stack.lump.as_ref().is_some_and(|l| l.limb.seat == Seat::Torso && !l.limb.broken()))
    }
    /// Somewhere flat, where one is looking.
    fn spot(&self, a: &Aim) -> Option<Vec3> {
        match a {
            Aim::Prop { prop, dist, at } if *dist < NEAR => rest_on(prop, *at, 0.15),
            Aim::Block { at, normal, dist, .. } if normal.y > 0.5 && *dist < 4.0 => Some(*at),
            _ => None,
        }
    }
    /// How far off somebody may be who is in the thing one is looking at, and still be the one that is meant.
    pub(super) fn behind_glass(&self, best: &Aim, id: Id, far: f32) -> f32 {
        let Aim::Prop { prop, dist, .. } = best else { return far };
        let within = matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, _)) if q == prop.id);
        if within { dist + 0.9 } else { far }
    }

    /// Does it. Nothing, if it is not about a head.
    pub(super) fn does_with_a_head(&mut self, v: Verb, a: &Aim) -> Option<Then> {
        let said = |r: Result<(), String>, ok: Then| Some(match r { Ok(()) => ok, Err(e) => Then::Say(e) });
        match (v, a) {
            (Verb::Take | Verb::Out, Aim::Person { id, .. }) if self.only_a_head(*id) => {
                let r = self.lift(PLAYER, *id);
                said(r, Then::Nothing)
            }
            (Verb::Kick, Aim::Person { id, .. }) if self.only_a_head(*id) => {
                let dir = self.you.look;
                let r = self.punt(PLAYER, *id, dir);
                said(r, Then::Nothing)
            }
            (Verb::SwitchOn, Aim::Person { id, .. }) => {
                let r = self.throw_switch(PLAYER, *id, true);
                let given = self.soc.p(*id).given.clone();
                said(r, Then::Say(format!("You find the switch at the back of {given}'s neck.")))
            }
            (Verb::Kick, Aim::Thing { id, .. }) => {
                let i = self.things.iter().position(|t| t.id == *id && t.stack.lump.is_some())?;
                let dir = self.you.look;
                let r = self.punt_thing(PLAYER, i, dir);
                said(r, Then::Nothing)
            }
            (Verb::On, Aim::Thing { id, .. }) => {
                let (held, i) = (self.in_hand(PLAYER)?, self.has_no_head(*id)?);
                let r = self.crown(PLAYER, held, i);
                said(r, Then::Nothing)
            }
            (Verb::In, Aim::Prop { prop, at, .. }) => {
                let held = self.in_hand(PLAYER)?;
                let r = self.put_in(PLAYER, held, prop.id, berths::meant(prop, *at));
                said(r, Then::Nothing)
            }
            (Verb::Down, _) => {
                let held = self.in_hand(PLAYER)?;
                let at = self.spot(a)?;
                // (it is set down facing whoever sets it down. One does that without thinking)
                let yaw = self.you.yaw + std::f32::consts::PI;
                let r = self.set_down(PLAYER, held, at, yaw);
                said(r, Then::Nothing)
            }
            (_, Aim::Prop { prop, .. }) if berths::sockets(prop.kind) > 0 => self.asks_whoever_is_in(v, prop),
            _ => None,
        }
    }
    /// Use what is in the hand on what one is looking at, when it is somebody. Nothing, if it is not.
    pub(super) fn heads_by_hand(&mut self, slot: usize, a: &Aim) -> Option<Then> {
        let id = self.held_ticket(slot)?;
        if self.in_hand(PLAYER) != Some(id) {
            if let Err(e) = self.lift(PLAYER, id) {
                return Some(Then::Say(e));
            }
        }
        let v = self.with_a_head(a).and_then(|(v, _)| v.into_iter().find(|v| matches!(v, Verb::In | Verb::On | Verb::Down)));
        Some(v.and_then(|v| self.does_with_a_head(v, a)).unwrap_or(Then::Nothing))
    }
    fn held_ticket(&self, slot: usize) -> Option<Id> {
        let s: Option<&Stack> = self.soc.p(PLAYER).bag.slots.get(slot).and_then(|s| s.as_ref()).filter(|s| s.locked());
        soul_of(s).filter(|i| self.soc.p(*i).prone())
    }
    /// What that would be, in a word or two.
    pub(super) fn head_does(&self, slot: usize, a: &Aim) -> Option<&'static str> {
        self.held_ticket(slot)?;
        self.with_a_head(a)?.0.into_iter().find(|v| matches!(v, Verb::In | Verb::On | Verb::Down)).map(|v| v.text())
    }

    // ------------------------------------------------------------- a thing with somebody in it

    /// What is asked of a till, a terminal or a fortune box is asked of whoever is in it. With nobody in it there is not much to it.
    fn asks_whoever_is_in(&mut self, v: Verb, q: &Prop) -> Option<Then> {
        let t = berths::trade_of(q.kind)?;
        if !matches!((t, v), (Trade::Reckon, Verb::Study) | (Trade::Till, Verb::Weigh) | (Trade::Fortune, Verb::Play) | (Trade::Door, Verb::Ring)) {
            return None;
        }
        let who = self.whoever_is_in(q.id).into_iter().map(|v| v.1).find(|i| self.soc.p(*i).wakeful());
        let Some(id) = who else {
            return Some(Then::Say(match t {
                Trade::Reckon => "The collar in the middle of it is empty. There is a cursor, and nobody behind it.",
                Trade::Till => "The drawer comes out, and goes in again. Whoever knew what anything costs is not in it.",
                Trade::Fortune => "There is dust on the cushion, in a ring. It does not take your coin.",
                _ => "It rings somewhere. There is nobody in the box to say who you are.",
            }.into()));
        };
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        self.soc.p_mut(id).perch_mut().done += 1;
        self.soc.p_mut(id).need.add("purpose", 0.04);
        let given = self.soc.p(id).given.clone();
        match t {
            Trade::Fortune => self.tells_fortune(q).map(Then::Say),
            Trade::Door => {
                self.cues(id, Cue::Greets, PLAYER);
                let w = self.who_is_in(l);
                Some(Then::Say(format!("{given}: \"{w}\"")))
            }
            Trade::Till => {
                let said = self.weighed();
                let ware = self.stack_in_hand().is_some();
                self.cues(id, Cue::Greets, PLAYER);
                Some(Then::Say(if ware { format!("{given} does not need to put it on anything. {said}") } else { format!("{given} looks at your empty hands. \"Nothing comes to nothing.\"") }))
            }
            _ => {
                let w = l.map_or("There is nothing in here that is about here. I can only tell you that it all adds up.".to_string(), |l| self.soc.comes_to(l));
                self.cues(id, Cue::Greets, PLAYER);
                Some(Then::Say(format!("{given} does not have to look it up. \"{w}\"")))
            }
        }
    }
    /// Who is behind that door, as somebody would say it who cannot very well lie about it, and has not been told to.
    fn who_is_in(&self, l: Option<(u16, u16)>) -> String {
        let Some(l) = l else { return "There is no house here any more. There is only the door, and me.".into() };
        let v: Vec<String> = self.soc.present(l).filter(|i| !self.soc.p(*i).prone() && *i != PLAYER).map(|i| self.soc.p(i).given.clone()).take(4).collect();
        match v.len() {
            0 => { let o = self.soc.lots.get(&l).map_or(0, |f| f.owner); if o > PLAYER && self.soc.p(o).alive() { format!("There is nobody in. {} went out. I will say that you were here.", self.soc.p(o).given) } else { "There is nobody in. There has not been anybody in for some time.".into() } }
            1 => format!("{} is in, and has not said that they are not. I will ring.", v[0]),
            _ => format!("{} are in. I will ring.", crate::droid::list(&v)),
        }
    }
    /// Somebody has knocked where there is somebody in the wall beside the door whose work that is.
    pub(super) fn answers_the_door(&mut self, at: Vec3) -> Option<String> {
        let q = self.about(at, 3.2, 3.0, |q| q.kind == p::DOOR_NICHE).into_iter().next()?;
        let id = self.whoever_is_in(q.id).into_iter().map(|v| v.1).find(|i| self.soc.p(*i).wakeful())?;
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        self.soc.p_mut(id).perch_mut().done += 1;
        self.cues(id, Cue::Greets, PLAYER);
        Some(format!("{}: \"{}\"", self.soc.p(id).given, self.who_is_in(l)))
    }
}

impl super::society::Society {
    /// What it all comes to in a house, for somebody who has the books of it in their head and nothing else to do.
    pub fn comes_to(&self, l: (u16, u16)) -> String {
        let Some(f) = self.lots.get(&l) else { return "Nothing. Nobody has ever written anything down here.".into() };
        let n = |v: f32| format!("{:.0}", v.max(0.0));
        let tills = if f.took + f.paid > 0.5 { format!("{} in since midnight, {} out, and {} in the drawer", n(f.took), n(f.paid), n(f.coins)) } else { format!("{} in the drawer, and nothing in or out since midnight", n(f.coins)) };
        let way = if f.earn > 1.0 { format!("It has been leaving {} a day", n(f.earn)) } else if f.earn < -1.0 { format!("It has been losing {} a day, and I have said so", n(-f.earn)) } else { "It comes out even, more or less".into() };
        let hands = f.staff.iter().filter(|i| self.p(**i).alive()).count();
        let who = match hands { 0 => "There is nobody on the books".to_string(), 1 => "One on the books".into(), k => format!("{k} on the books") };
        capital(&format!("{tills}. {way}. {who}. I am not one of them."))
    }
}
