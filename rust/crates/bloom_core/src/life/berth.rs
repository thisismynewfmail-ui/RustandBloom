//! Whoever has to be carried.
//!
//! A head is somebody, and so is a head on a trunk; and neither goes anywhere by itself. It is picked up and put down, held in
//! the hands and talked to, put in a bag, where it is dark, set into a lamp or a till or on a shelf, thrown, and kicked. All of
//! that is here, whoever does it, and all of it ends in one place: `Droid::berth` says where it is, and nothing else does.
//!
//! In a bag there is something to show for it, a stack with a number on it (`Stack::locked`): that is only the ticket. The
//! person is where their berth says.

use super::item::Stack;
use super::person::{Id, PLAYER};
use super::stage::Stage;
use crate::droid::{Berth, Go, Lump};
use crate::world::berths;
use glam::Vec3;

/// How far one can reach for something that is to be put into something else, metres.
const REACH: f32 = 4.0;

impl Stage {
    /// Whom somebody has in their hands.
    pub fn in_hand(&self, by: Id) -> Option<Id> {
        let held = |id: &Id| self.soc.p(*id).droid.as_ref().is_some_and(|d| d.berth == Berth::Held(by));
        if by == PLAYER {
            return self.soc.p(by).bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|id| *id != 0).find(held);
        }
        self.live.iter().flatten().map(|a| a.id).find(held)
    }
    /// Who is in a piece of furniture, and in which place of it.
    pub fn whoever_is_in(&self, prop: u32) -> Vec<(u8, Id)> {
        self.live.iter().flatten().filter_map(|a| match self.soc.p(a.id).droid.as_ref()?.berth { Berth::Set(q, i) if q == prop => Some((i, a.id)), _ => None }).collect()
    }

    /// The ticket for somebody one is carrying: there is never more than one, and it goes when they do.
    fn ticket_for(&mut self, by: Id, id: Id, on: bool) -> bool {
        let there = |s: &Option<Stack>| s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|l| l.limb.soul == id);
        let head = self.soc.p(id).droid.as_ref().map(|d| d.head);
        let bag = &mut self.soc.p_mut(by).bag;
        if !on {
            bag.slots.iter_mut().filter(|s| there(s)).for_each(|s| *s = None);
            return true;
        }
        bag.slots.iter().any(there) || head.is_some_and(|h| bag.add(Stack::part(Lump::from(h))).is_none())
    }
    /// Is it in this one's hands, or in their bag?
    fn carried_by(&self, by: Id, id: Id) -> Result<(), String> {
        match self.soc.p(id).droid.as_ref().map(|d| d.berth) {
            Some(Berth::Held(w) | Berth::Bagged(w)) if w == by => Ok(()),
            _ => Err(format!("{} is not in your hands.", self.soc.p(id).given)),
        }
    }

    /// A head, or a head on a trunk, is taken in both hands: off the ground, out of whatever it was put into, out of the bag.
    pub fn lift(&mut self, by: Id, id: Id) -> Result<(), String> {
        let p = self.soc.p(id);
        let Some(d) = p.droid.as_ref().filter(|_| p.alive()) else { return Err("There is nobody there who could be picked up.".into()) };
        if !d.portable() {
            return Err(format!("{} is more than one can lift.", p.given));
        }
        match d.berth {
            Berth::Held(w) if w == by => return Ok(()),
            Berth::Held(w) | Berth::Bagged(w) if w != by => return Err(format!("{} has got hold of {}.", self.soc.p(w).given, p.given)),
            _ => {}
        }
        if self.in_hand(by).is_some() {
            return Err("Your hands are full.".into());
        }
        if by == PLAYER && !self.ticket_for(by, id, true) {
            return Err("There is no room left in the bag.".into());
        }
        let at = self.soc.whereabouts(id);
        self.put_android(id, Berth::Held(by), at.into());
        Ok(())
    }
    /// Put down where there is something to put it on.
    pub fn set_down(&mut self, by: Id, id: Id, at: Vec3, yaw: f32) -> Result<(), String> {
        self.carried_by(by, id)?;
        self.ticket_for(by, id, false);
        self.soc.p_mut(id).yaw = yaw;
        self.put_android(id, Berth::Free, at);
        if let Some(a) = self.get_mut(id) {
            a.yaw = yaw;
        }
        Ok(())
    }
    /// Set into a thing that has a place for a head.
    pub fn put_in(&mut self, by: Id, id: Id, prop: u32, place: Option<u8>) -> Result<(), String> {
        self.carried_by(by, id)?;
        let near = self.soc.whereabouts(by);
        let Some(q) = self.find_prop(near.into(), REACH + 2.0, |q| q.id == prop && berths::sockets(q.kind) > 0) else { return Err("It would not stay in that.".into()) };
        let there = self.whoever_is_in(prop);
        let free = |i: &u8| !there.iter().any(|(j, _)| i == j);
        let Some(i) = place.filter(free).or_else(|| (0..berths::sockets(q.kind) as u8).find(free)) else { return Err("There is somebody in it.".into()) };
        let m = berths::placed(&q, i);
        let f = m.transform_vector3(Vec3::NEG_Z);
        self.ticket_for(by, id, false);
        self.soc.p_mut(id).yaw = (-f.x).atan2(-f.z);
        self.put_android(id, Berth::Set(prop, i), m.translation.into());
        if let Some(a) = self.get_mut(id) {
            (a.yaw, a.lie) = ((-f.x).atan2(-f.z), Some(m));
        }
        Ok(())
    }
    /// Out of the hands into the bag, where it is dark.
    pub fn stow(&mut self, by: Id, id: Id) -> Result<(), String> {
        self.carried_by(by, id)?;
        let at = self.soc.whereabouts(id);
        self.put_android(id, Berth::Bagged(by), at.into());
        Ok(())
    }
    /// Thrown.
    pub fn hurl(&mut self, by: Id, id: Id, vel: Vec3) -> Result<(), String> {
        let at = Vec3::from(self.soc.whereabouts(id)) + vel.normalize_or_zero() * 0.4;
        let yaw = self.soc.p(id).yaw;
        self.set_down(by, id, at, yaw)?;
        if let Some(a) = self.get_mut(id) {
            a.vel = vel;
        }
        Ok(())
    }
    /// A boot is put to a head that lies there.
    pub fn punt(&mut self, _by: Id, id: Id, dir: Vec3) -> Result<(), String> {
        let ok = self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free && d.torso.is_none() && d.go() == Go::Not);
        if !ok {
            return Err("There is too much of them for that.".into());
        }
        if let Some(a) = self.get_mut(id) {
            a.vel = dir.normalize_or_zero() * 6.0 + Vec3::Y * 2.2;
        }
        Ok(())
    }
    /// The same for a part that is nobody.
    pub fn punt_thing(&mut self, _by: Id, at: usize, dir: Vec3) -> Result<(), String> {
        let Some(t) = self.things.get_mut(at) else { return Err("It is not there any more.".into()) };
        (t.vel, t.rest) = (dir.normalize_or_zero() * 4.5 + Vec3::Y * 1.8, false);
        Ok(())
    }
}
