//! What is done by whoever goes about under a helmet. The rail brings a little of everything to everybody, but not enough: rings, bells, crowns and cord have to be fetched from the racks and taken to whichever machine
//! has run out of them; what has come off somebody goes into the fire; and the stones out of the boxes at the end of the belt have to be got up into the store, for the craft burns them ([`FLIGHT`]). There is nobody in a nest
//! who would like to do that. So they have a helmet for it (`Form::Helmed`), and the helmet has somebody.
//!
//! Nobody hands out this work. Each helmet knows what there is too little of, and takes the nearest thing that would help ([`Nest::finds_work`]); then her legs go, by the same ways and stairs as everybody's ([`walk`]), and
//! whoever they belong to goes along. She is quite awake in there. What she thinks of it is seen to elsewhere (`life/fast.rs`); it makes no difference to where she goes, and that is the worst of it.
//!
//! A machine whose [`Bench::parts`] have run out only creeps. So whoever gets the helmets off slows down everything.

use super::{At, Form, Nest, Works};
use crate::anim::clip::Act;
use crate::civ::own::nest::numbers::{feeds, rack, FIRE, RACKS};
use crate::civ::own::nest::{plan, walk};
use crate::life::item::{Stack, LODE};
use crate::life::person::Id;
use crate::rng::{hash, Rng};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// How fast a helmet walks somebody, metres a second, and how much slower with something in her arms; and how long it takes to stoop for something, or to set it down, seconds.
const WALKS: f32 = 1.25;
const LADEN: f32 = 0.84;
const STOOPS: f32 = 1.7;
/// How much of what a machine needs one brings at a time, and how much of it goes on to somebody each time it makes something of them.
const ARMFUL: f32 = 0.55;
pub const USES: f32 = 0.24;
/// How much of its pace a machine has that has nothing left to put on anybody.
pub const EMPTY_HANDED: f32 = 0.40;
/// How many stones one carries up at a time, how many have to lie in a box before anybody goes for them; and how many the craft burns on one flight.
const POCKETS: u16 = 12;
const ENOUGH: u16 = 6;
pub const FLIGHT: u16 = 4;

/// What there is to be carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Load {
    /// what that machine puts on people
    Parts(Works),
    /// what has been taken off somebody, for the fire
    Husks,
    /// out of the boxes at the end of the belt, into that one in the store
    Stones(u16),
}
impl Load {
    /// Which of the things in somebody's arms it is (`bloom_mill::nest::carriers::armful`): rings, a bell, a crown, cord, husks, a tray of stones, a flask, a helmet.
    pub fn sort(self) -> usize {
        match self {
            Load::Husks => 4,
            Load::Stones(_) => 5,
            Load::Parts(w) => match w {
                Works::Glass | Works::Fit => 1,
                Works::Crown | Works::Set => 2,
                Works::Thread | Works::Hang | Works::Let | Works::Undo => 3,
                Works::Vat | Works::Tap => 6,
                Works::Helm => 7,
                _ => 0,
            },
        }
    }
    pub fn name(self) -> &'static str {
        ["rings", "a bell of glass", "a crown of cables", "cord", "what has come off somebody", "a tray of stones", "a flask", "an empty helmet"][self.sort()]
    }
}

/// What somebody under a helmet is about.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Toil {
    pub what: Load,
    /// how many of them she has, if they can be counted
    #[serde(default)]
    pub n: u16,
    /// 0 on her way to it, 1 stoops for it, 2 carries it, 3 sets it down, 4 on her way back to where she stands
    pub leg: u8,
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// which way one looks who stands there
    pub yaw: f32,
    /// how far she has come on this leg, and how far that is: metres, or seconds
    pub done: f32,
    pub long: f32,
}
impl Toil {
    /// Has she anything in her arms?
    pub fn laden(&self) -> bool {
        self.leg == 2 || self.leg == 1 && self.done > self.long * 0.55 || self.leg == 3 && self.done < self.long * 0.45
    }
}

/// The machines that need something brought to them.
fn needs(w: Works) -> bool {
    !matches!(w, Works::Count | Works::Table | Works::Comb | Works::Undo | Works::Let)
}
/// Where the thing is that is to be carried, and where it is to go; and which way one looks there.
fn from_where(what: Load, by: Id) -> (Vec3, f32) {
    match what {
        Load::Parts(w) => rack((by as usize * 7 + w as usize * 3) % RACKS.len()),
        Load::Husks => feeds(Works::Undo),
        Load::Stones(_) => { let q = plan().gems[0]; (q - Vec3::Z * 1.1, PI) }
    }
}
fn to_where(what: Load) -> (Vec3, f32) {
    match what {
        Load::Parts(w) => feeds(w),
        Load::Husks => FIRE,
        Load::Stones(k) => { let l = plan(); (l.store[k as usize % l.store.len()] - Vec3::Z * 1.05, PI) }
    }
}
/// Every way that any of them ever goes, for whoever draws the house and wants to know whether there is a wall across it.
pub fn ways() -> Vec<(Vec3, Vec3)> {
    let l = plan();
    let pegs: Vec<Vec3> = l.seats(Form::Helmed).iter().map(|s| Vec3::from(s.translation)).collect();
    let mut v = vec![];
    let mut all: Vec<Load> = Works::ALL.into_iter().filter(|w| needs(*w)).map(Load::Parts).collect();
    all.push(Load::Husks);
    all.extend((0..l.store.len() as u16).map(Load::Stones));
    for what in all { for by in 0..RACKS.len() as Id {
        let (a, b) = (from_where(what, by).0, to_where(what).0);
        v.extend([(pegs[by as usize % pegs.len()], a), (a, b), (b, pegs[by as usize % pegs.len()])]);
        if !matches!(what, Load::Parts(_)) { break }
    } }
    v
}

impl Nest {
    /// How fast her legs go: as fast as the house does, but nobody runs with a bell in her arms.
    pub(super) fn marches(&self, laden: bool) -> f32 {
        WALKS * if laden { LADEN } else { 1.0 } * (0.45 + 0.55 * self.quick().min(1.25))
    }
    /// Everybody under a helmet goes on for so many seconds.
    pub(super) fn toils(&mut self, dt: f32) {
        // (the other two rails bring something as well: it is not much)
        for b in &mut self.benches { b.parts = (b.parts + dt * 0.00045).min(1.0); }
        let ids: Vec<Id> = self.toil.keys().copied().collect();
        for id in ids {
            let mut q = self.toil[&id];
            if !self.held.get(&id).is_some_and(|h| matches!(h.at, At::Seat(Form::Helmed, _))) {
                // (somebody has got it off her: whatever she had in her arms lies where it came from)
                self.toil.remove(&id);
                if q.n > 0 { let first = plan().store.len(); if let Some(b) = self.coffers.get_mut(first) { b.give(LODE, q.n); } }
                continue
            }
            q.done += dt * if matches!(q.leg, 1 | 3) { 1.0 } else { self.marches(q.leg == 2) };
            if q.done < q.long { self.toil.insert(id, q); continue }
            let here = Vec3::from(q.to);
            let goes = |q: &mut Toil, leg: u8, to: (Vec3, f32)| { (q.leg, q.from, q.to, q.yaw, q.done, q.long) = (leg, here.to_array(), to.0.to_array(), to.1, 0.0, walk::far(here, to.0).max(0.1)); };
            match q.leg {
                0 => (q.leg, q.done, q.long) = (1, 0.0, STOOPS),
                1 => {
                    // ---- is there still anything to be had?
                    let there = match q.what {
                        Load::Parts(_) => true,
                        Load::Husks => { let k = self.stock.husks >= 1.0; if k { self.stock.husks -= 1.0; } k }
                        Load::Stones(_) => { q.n = self.takes_stones(POCKETS); q.n > 0 }
                    };
                    let to = to_where(q.what);
                    if there { goes(&mut q, 2, to); } else { goes(&mut q, 4, self.peg(id)); }
                }
                2 => (q.leg, q.done, q.long) = (3, 0.0, STOOPS),
                3 => {
                    match q.what {
                        Load::Parts(w) => { let b = &mut self.benches[w as usize]; b.parts = (b.parts + ARMFUL).min(1.0); if w == Works::Hang { self.stock.cord = (self.stock.cord - 6.0).max(0.0); } }
                        Load::Husks => self.stock.heat = (self.stock.heat + 0.05).min(1.0),
                        Load::Stones(k) => if q.n > 0 { self.stones_into(k, q.n); q.n = 0; },
                    }
                    goes(&mut q, 4, self.peg(id));
                    // (if there is anything else to be done she does not get as far as that)
                    if !self.called(id) { let mut r = Rng::new(hash(self.time.to_bits(), &[id as i64, 0x701])); if let Some(what) = self.finds_work(id, here, &mut r) { let to = from_where(what, id); q.what = what; goes(&mut q, 0, to); } }
                }
                _ => { self.toil.remove(&id); continue }
            }
            self.toil.insert(id, q);
        }
    }
    /// Where she stands when nothing is to be done.
    fn peg(&self, id: Id) -> (Vec3, f32) {
        let n = match self.held.get(&id).map(|h| h.at) { Some(At::Seat(Form::Helmed, n)) => n as usize, _ => 0 };
        let s = &plan().seats(Form::Helmed)[n % plan().seats(Form::Helmed).len()];
        let f = s.transform_vector3(Vec3::NEG_Z);
        (s.translation.into(), (-f.x).atan2(-f.z))
    }
    /// Each helmet that has nothing on its mind looks for something.
    pub(super) fn sends_the_helmets(&mut self, r: &mut Rng) {
        let idle: Vec<Id> = self.held.iter().filter(|h| matches!(h.1.at, At::Seat(Form::Helmed, _)) && !h.1.out).map(|h| *h.0).filter(|id| !self.toil.contains_key(id) && !self.called(*id)).collect();
        for id in idle {
            // (not all of them at once: they would only walk into one another)
            if !r.chance(0.30) { continue }
            let (at, _) = self.peg(id);
            let Some(what) = self.finds_work(id, at, r) else { continue };
            let (to, yaw) = from_where(what, id);
            self.toil.insert(id, Toil { what, n: 0, leg: 0, from: at.to_array(), to: to.to_array(), yaw, done: 0.0, long: walk::far(at, to).max(0.1) });
        }
    }
    /// What there is too little of, or too much; and of that what is not too far off.
    fn finds_work(&self, id: Id, at: Vec3, r: &mut Rng) -> Option<Load> {
        let mut v: Vec<(f32, Load)> = vec![];
        let on_it = |l: &dyn Fn(Load) -> bool| self.toil.iter().filter(|t| *t.0 != id && t.1.leg < 4 && l(t.1.what)).count() as f32;
        for w in Works::ALL.into_iter().filter(|w| needs(*w)) {
            let b = &self.benches[w as usize];
            let lacks = 1.0 - b.parts - ARMFUL * on_it(&|l| l == Load::Parts(w));
            if b.on && lacks > 0.30 && !(w == Works::Hang && self.stock.cord < 6.0) { v.push((1.4 * lacks * lacks, Load::Parts(w))); }
        }
        let husks = self.stock.husks - on_it(&|l| l == Load::Husks);
        if husks >= 1.0 { v.push((0.10 + 0.06 * husks.min(10.0) + 0.5 * (1.0 - self.stock.heat), Load::Husks)); }
        if self.stones_below() >= ENOUGH && on_it(&|l| matches!(l, Load::Stones(_))) < 1.0 { v.push((0.55, Load::Stones(r.below(plan().store.len()) as u16))); }
        let w: Vec<f32> = v.iter().map(|(k, l)| k / (1.0 + walk::far(at, from_where(*l, id).0) / 60.0)).collect();
        if v.is_empty() { None } else { Some(v[r.weighted(&w)].1) }
    }

    /// How many stones lie in the boxes at the end of the belt; and how many there are altogether, as long as nobody has looked into the boxes.
    fn stones_below(&self) -> u16 {
        self.coffers.iter().skip(plan().store.len()).map(|b| b.count(LODE)).sum::<u32>().min(9999) as u16
    }
    pub fn stones(&self) -> u32 {
        self.coffers.iter().map(|b| b.count(LODE)).sum()
    }
    fn takes_stones(&mut self, most: u16) -> u16 {
        let mut got = 0;
        for b in self.coffers.iter_mut().skip(plan().store.len()) { got += b.take(LODE, most - got); }
        got
    }
    /// What the craft burns, if there is as much as that: out of the store first.
    pub(super) fn fuels(&mut self) -> bool {
        if self.stones() < FLIGHT as u32 { return false }
        let mut left = FLIGHT;
        for b in &mut self.coffers { left -= b.take(LODE, left); }
        left == 0
    }
    fn stones_into(&mut self, k: u16, n: u16) {
        let boxes = plan().store.len();
        let mut left = Some(Stack::new(LODE, n));
        for i in 0..boxes { let Some(s) = left.take() else { break }; left = self.coffers[(k as usize + i) % boxes].add(s); }
    }
}

impl crate::life::society::Society {
    /// What somebody's hands are about whom a nest walks about the house, if they are about anything.
    pub fn nest_act(&self, id: Id) -> Option<Act> {
        let Some(crate::life::fast::By::Nest(n, _)) = self.p(id).fast else { return None };
        let q = self.nest(n)?.toil.get(&id)?;
        Some(match q.leg { 1 => Act::PickUp, 2 => Act::Carry, 3 => Act::Place, _ => return None })
    }
}
