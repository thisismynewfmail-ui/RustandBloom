//! The plant: whoever is on their way through it, and whatever has been made of them so far.
//!
//! A yard used to be a counter with a belt behind it. Under the yards as they have been built since, or as they always were and nobody had been let down
//! to look, there are four floors; and somebody whose papers have gone over the counter goes down through them, on a rail, one behind another,
//! switched on. Their pockets are emptied, they are washed, and judged; those who are worth it whole go up again, to a shop; the others are taken to pieces,
//! and the pieces go on a belt under the feet of the next, and hang in a store, and the head goes into a silo with forty others, and waits. What is worth
//! nothing goes on down, to where it is broken, and to where it is melted; and the ingots come up again.
//!
//! All of that is this: a list of [`Load`]s, each with a place ([`Spot`]) and with something that is to become of it ([`Fate`]), and a list of
//! [`Station`]s, each at one of the beats of what it does (`world::rig`). It goes by the clock, by the second (`run.rs`), and does to whoever is in it what the beat
//! says (`flow.rs`), and it is the same function whether anybody is looking or not. Where they are at any moment, and how they are held, is worked out from that and from
//! nothing else (`view.rs`): by the books, by the stage, and by the screen between two steps of the stage.
//!
//! What stands where is not kept: that is seen from the house (`floor.rs`). What the plant does to whoever sees it, and what its crew has to say,
//! is in `seen.rs`.

pub mod cold;
pub mod desk;
pub mod floor;
pub mod flow;
pub mod hands;
pub mod run;
pub mod seen;
pub mod stores;
pub mod talk;
pub mod verbs;
pub mod view;
#[cfg(test)]
mod tests;

use super::item::Stack;
use super::person::Id;
use super::society::Society;
use crate::droid::press::Press;
use crate::droid::{Droid, Lump, Seat};
use crate::world::rig::{Beat, Before, Cargo, Cue, IDLE, REST};
use floor::Floor;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub type Place = (u16, u16);

/// Minutes of the day to a second of the plant, as long as nobody has the clock go faster.
pub const RATE: f64 = 0.6;

/// What is on its way through it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    /// a yoke with nobody in it. It goes on to the end of the rail
    Yoke,
    /// somebody: with whatever body is left to them, or only a head, or pressed (`Droid::press`)
    Who(Id),
    /// one that nobody is in any more, or never was: it has a head, and it is dark
    Husk(Box<Droid>),
    /// an arm, a leg, a trunk with what is still on it, a dark head; pressed or not
    Part(Lump, Option<Press>),
    /// something they had with them, or in them
    Thing(Stack),
    /// gravel; metal, run or set: so many kilos, and a number that says whose colours are in it
    Loose(f32, u32),
    Metal(f32),
    Ingot(f32),
}
impl What {
    pub fn who(&self) -> Option<Id> {
        match self { What::Who(id) => Some(*id), _ => None }
    }
}

/// What is to become of it, as far as anybody has said.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fate {
    /// nobody has looked yet
    #[default]
    New,
    /// it is worth more as it is: back up, on the rail behind the counter
    Whole,
    /// to pieces, and the pieces are kept
    Apart,
    /// one of those the stitcher makes something of
    Remade,
    /// down
    Box,
    Hammer,
    Jaw,
    /// somebody upstairs wants it: onto the chain, and into the shop
    Up,
}
impl Fate {
    pub fn down(self) -> bool {
        matches!(self, Fate::Box | Fate::Hammer | Fate::Jaw)
    }
}
/// What has been seen to already: bits of `Load::seen_to`.
pub mod done {
    pub const STRIPPED: u8 = 1;
    pub const WASHED: u8 = 2;
    pub const JUDGED: u8 = 4;
    pub const OPENED: u8 = 8;
    pub const SORTED: u8 = 16;
    /// there is a number on them: they belong to the house, and are to be let down
    pub const HIRED: u8 = 32;
    /// the box has been told to leave the head out of it
    pub const HEADED: u8 = 64;
}

/// Where it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Spot {
    /// so many metres along that track
    On { line: u8, s: f32 },
    /// in that hand of that machine
    In { st: u8, hand: u8 },
    /// in one of the places of a machine that keeps things
    Kept { st: u8, place: u8 },
}

/// One of them.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Load {
    /// `Works::next` gives it, and nobody else has the same: `Berth::Line` goes by it
    pub id: u32,
    pub what: What,
    pub spot: Spot,
    #[serde(default)]
    pub fate: Fate,
    #[serde(default)]
    pub seen_to: u8,
    /// whoever brought it, and when; and whether they said what was to be done
    #[serde(default)]
    pub from: Id,
    #[serde(default)]
    pub since: f64,
    #[serde(default)]
    pub wish: Option<Fate>,
    /// whose hand it was that put it there, if it was not anybody's work; and who saw that
    #[serde(default)]
    pub hand: Id,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen_by: Vec<Id>,
    /// since when it has been hanging in the shop, minutes
    #[serde(default)]
    pub shown: f64,
    pub seed: u32,
    /// of a yoke: whose place it keeps, while a machine has them
    #[serde(default)]
    pub waits: u32,
    /// how it lies on a belt, and how far beside the middle of it, as it was put there
    #[serde(default = "still")]
    pub turn: [f32; 4],
    #[serde(default)]
    pub off: [f32; 3],
    /// where it was, in the world, when it changed hands, and how many seconds ago: nothing is anywhere from one moment to the next
    #[serde(skip)]
    pub was: Option<glam::Affine3A>,
    #[serde(skip)]
    pub fresh: f32,
    /// and how many of them it takes about getting there: a hand's breadth is nothing, and some of them walk
    #[serde(skip)]
    pub ease: f32,
    /// how far whoever hangs there is behind the rail, degrees and degrees a second: forward, and to one side
    #[serde(skip)]
    pub swing: [f32; 4],
    /// how fast it is going, metres a second
    #[serde(skip)]
    pub v: f32,
    /// what a machine has to know of it; worked out again whenever something has been done to it
    #[serde(skip)]
    pub cargo: Option<Cargo>,
    #[serde(default)]
    pub to: u8,
    /// which machines have had no use for it: a bit for each
    #[serde(skip)]
    pub passed: u64,
    /// since when it has been going round in the cold room (`cold`), seconds of the plant (`Mill::t`)
    #[serde(default)]
    pub hung: f64,
}
fn still() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}

/// Why something stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    /// somebody has pressed the button
    Button,
    /// something has got into it that does not belong there
    Jam,
    /// it is so by the book: nobody is at work
    Rest,
    /// somebody who works there has a hand on the lever, and is waiting to see what whoever is in it makes of that. (`Halt::since` is when they take it off again)
    Tease,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Halt {
    pub by: Id,
    /// seconds of the plant (`Mill::t`): when that was; or, if somebody is only playing with it, until when
    pub since: f64,
    pub why: Why,
}

/// One of the machines, and how far it has got.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Station {
    pub kind: u16,
    /// which of its ways (`Rig::ways`), everything it is going to do, at which of that it is, and how many seconds into it. (The plan is
    /// kept: worked out again for somebody who has an arm less by now it would be another one)
    pub way: u8,
    pub beats: Vec<Beat>,
    pub i: u16,
    pub t: f32,
    /// has this beat done yet what it does?
    pub did: bool,
    pub was: Beat,
    pub dice: u32,
    /// seconds by its own clock; how fast it is going, 0..1
    pub own: f32,
    pub run: f32,
    pub halt: Option<Halt>,
    pub heat: f32,
    pub full: f32,
    pub jam: f32,
    /// what is in each of its hands, by number
    pub hands: [u32; 8],
    /// how often it has been through all of it
    pub count: u32,
    /// what whoever pressed the button wants of it next: a way, and who it was
    pub asked: Option<(u8, Id)>,
    /// how long nothing has come, seconds; and when it next looks whether there is anything it might do of its own accord
    #[serde(skip)]
    pub rest: f32,
    #[serde(skip)]
    pub looks: f32,
    /// dice that are never thrown again: how it idles is its own affair. How it stood when it left off with what it did before; and whoever it has, or had until just now
    #[serde(skip)]
    pub seed: u32,
    #[serde(skip)]
    pub before: Option<Before>,
    #[serde(skip)]
    pub had: Option<Cargo>,
}
impl Default for Station {
    fn default() -> Station {
        Station { kind: 0, way: 0, beats: vec![], i: 0, t: 0.0, did: false, was: Beat::new(IDLE, 6.0), dice: 1, own: 0.0, run: 0.0, halt: None, heat: 0.0, full: 0.0, jam: 0.0, hands: [0; 8], count: 0, asked: None, rest: 0.0, looks: 0.0, seed: 1, before: None, had: None }
    }
}
impl Station {
    pub fn idle(&self) -> bool {
        self.beats.is_empty()
    }
    /// The beat it is at.
    pub fn beat(&self) -> Beat {
        // (whatever stays as it was put is told how that is: one more than the way it went)
        use crate::world::props::p;
        let lever = matches!(self.kind, p::STOP_POST | p::CONSOLE | p::RAIL_FORK | p::HEAD_SIGNAL | p::HEAD_SHELF);
        self.beats.get(self.i as usize).copied().unwrap_or(Beat { arg: if lever { 1 + self.way } else { 0 }, ..Beat::new(IDLE, 6.0) })
    }
    /// It begins with something, from wherever it stands: from where it rests, or, if it has only just come to the end of the one before, from there.
    pub fn sets_out(&mut self, way: u8, plan: Vec<Beat>, dice: u32, load: Option<Cargo>) {
        if self.idle() && self.rest >= REST {
            (self.was, self.before) = (self.beat(), Some(Before { was: self.beat(), k: (self.own / 6.0).fract(), dice: self.seed, load: None }));
        } else if !self.idle() {
            self.breaks_off();
        }
        (self.way, self.beats, self.i, self.t, self.did, self.dice) = (way, plan, 0, 0.0, false, dice);
        (self.rest, self.looks, self.had) = (0.0, 0.0, load);
    }
    /// The next beat. False, if that was the last.
    pub fn goes_over(&mut self) -> bool {
        let was = self.was;
        (self.was, self.before) = (self.beat(), None);
        (self.i, self.t, self.did) = (self.i + 1, 0.0, false);
        if (self.i as usize) < self.beats.len() {
            return true;
        }
        self.before = Some(Before { was, k: 1.0, dice: self.dice, load: self.had });
        (self.beats, self.i, self.rest) = (vec![], 0, 0.0);
        self.count += 1;
        false
    }
    /// Whatever it was at has been taken away from it. It goes back from where it is.
    pub fn breaks_off(&mut self) {
        let b = self.beat();
        (self.was, self.before) = (b, Some(Before { was: self.was, k: (self.t / b.secs.max(0.05)).clamp(0.0, 1.0), dice: self.dice, load: self.had }));
        (self.beats, self.i, self.t, self.did, self.rest) = (vec![], 0, 0.0, false, 0.0);
    }
    /// What there is to be seen of it, but for who looks on and who speaks. `load`: what is in its first hand. (When it has given that away it goes on as if it knew still how large it was, until it is
    /// through.)
    pub fn cue(&self, load: Option<Cargo>) -> Cue {
        let (b, idle) = (self.beat(), self.idle());
        let long = idle && self.rest > REST;
        Cue {
            t: self.own, now: self.own, run: self.run, beat: b,
            k: if idle { (self.own / 6.0).fract() } else { (self.t / b.secs.max(0.05)).clamp(0.0, 1.0) },
            was: if long { b } else { self.was },
            before: if long { None } else { self.before },
            into: idle.then_some(self.rest),
            dice: if idle { self.seed } else { self.dice },
            load: load.or(if idle { None } else { self.had }),
            heat: self.heat, full: self.full, jam: self.jam, way: self.way,
            ..Cue::default()
        }
    }
    /// How many seconds there are still to go.
    pub fn left(&self) -> f32 {
        self.beats.iter().skip(self.i as usize).map(|b| b.secs).sum::<f32>() - self.t
    }
}

/// A track, and whether it goes.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Going {
    pub run: f32,
    pub halt: Option<Halt>,
    /// metres it has run
    pub far: f64,
}

/// Something that has happened in it that whoever is near would see or hear.
#[derive(Clone, Copy, Debug)]
pub enum News {
    /// a machine begins with a beat
    Beat { st: u8, i: u16 },
    /// it has done what the beat is for, to that one
    Did { st: u8, who: Id },
    /// something has been handed on
    Went { load: u32 },
    /// somebody has come up on the chain, for whoever has paid for them
    Brought { who: Id, by: Id },
    Halted { st: Option<u8> },
    Started { st: Option<u8> },
}

/// One plant.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mill {
    pub lot: Place,
    /// up to when it has been run, minutes; and its own seconds
    pub seen: f64,
    pub t: f64,
    pub loads: Vec<Load>,
    pub stations: Vec<Station>,
    pub lines: Vec<Going>,
    /// the whole of it stands
    pub halt: Option<Halt>,
    /// how fast they have it go: 1 as it was built
    pub pace: f32,
    /// seconds until the next cart; and until the next one of those who are still switched on
    pub cart: f32,
    pub alive: f32,
    /// was there anybody in it yet?
    pub begun: bool,
    /// ingots, slabs, wire: what has been made of them and not been sent for, kilos
    pub metal: f32,
    /// so many have come in, been taken to pieces, gone up again whole, and gone all the way down; and so many of those who were somebody
    pub count: [u32; 6],
    /// who on the rail behind the counter is being fetched round for whom
    pub fetch: Vec<(u32, Id)>,
    /// who of those in the silo has been paid for, and by whom
    pub bought: Vec<(Id, Id)>,
    #[serde(skip)]
    pub news: Vec<News>,
}
/// What `Mill::count` counts.
pub mod tally {
    pub const IN: usize = 0;
    pub const APART: usize = 1;
    pub const WHOLE: usize = 2;
    pub const DOWN: usize = 3;
    pub const SOMEBODY: usize = 4;
    pub const REMADE: usize = 5;
}

impl Mill {
    pub fn load(&self, id: u32) -> Option<&Load> {
        self.loads.iter().find(|l| l.id == id)
    }
    pub fn load_mut(&mut self, id: u32) -> Option<&mut Load> {
        self.loads.iter_mut().find(|l| l.id == id)
    }
    /// The one somebody is.
    pub fn whose(&self, id: Id) -> Option<&Load> {
        self.loads.iter().find(|l| l.what == What::Who(id))
    }
    /// Whoever it has hold of, in whichever hand. (It begins with one hand; and when a head has come off, that is where they are, and what is in the first is only a trunk.)
    pub fn whoever_is_in(&self, st: usize) -> Option<Id> {
        (0..8).find_map(|h| self.held(st, h).and_then(|l| l.what.who()))
    }
    /// Whatever is in that hand of that machine.
    pub fn held(&self, st: usize, hand: u8) -> Option<&Load> {
        self.load(*self.stations.get(st)?.hands.get(hand as usize)?)
    }
    pub fn stands_still(&self) -> bool {
        self.halt.is_some()
    }
    /// Who is on their way through it just now, and alive to it.
    pub fn everybody(&self) -> impl Iterator<Item = Id> + '_ {
        self.loads.iter().filter_map(|l| l.what.who())
    }
    /// Every number in it that is a person's.
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for l in &mut self.loads {
            re(&mut l.from);
            re(&mut l.hand);
            l.seen_by.iter_mut().for_each(re);
            match &mut l.what {
                What::Who(id) => re(id),
                What::Husk(d) => { for s in Seat::ALL { if let Some(x) = d.limb_mut(s) { x.rename(re) } } }
                What::Part(x, _) => x.rename(re),
                What::Thing(s) => { re(&mut s.owner); if let Some(x) = s.lump.as_deref_mut() { x.rename(re) } }
                _ => {}
            }
        }
        let halts = self.stations.iter_mut().filter_map(|s| s.halt.as_mut()).chain(self.lines.iter_mut().filter_map(|l| l.halt.as_mut())).chain(self.halt.as_mut());
        for h in halts {
            re(&mut h.by);
        }
        for s in &mut self.stations {
            if let Some((_, who)) = &mut s.asked { re(who) }
        }
        for b in &mut self.fetch { re(&mut b.1) }
        for b in &mut self.bought { re(&mut b.0); re(&mut b.1) }
    }
}

/// The floors of the plants, as they are seen from the houses: worked out once.
pub type Floors = FxHashMap<Place, Arc<Floor>>;

impl Society {
    /// What stands in that house, and what runs through it.
    pub fn floor(&mut self, l: Place) -> Option<Arc<Floor>> {
        if let Some(f) = self.floors.get(&l) {
            return Some(f.clone());
        }
        if self.land.towns.get(l.0 as usize).is_none_or(|t| l.1 as usize >= t.lots.len()) || !self.land.stands(l) {
            return None;
        }
        let f = Arc::new(Floor::of(&self.land.raise(l.0, l.1)));
        self.floors.insert(l, f.clone());
        Some(f)
    }
    /// The same for whoever only reads: nothing, if nobody has asked before.
    pub fn floor_of(&self, l: Place) -> Option<&Arc<Floor>> {
        self.floors.get(&l)
    }
    pub fn mill(&self, l: Place) -> Option<&Mill> {
        self.works.mills.iter().find(|m| m.lot == l)
    }
    pub fn mill_mut(&mut self, l: Place) -> Option<&mut Mill> {
        self.works.mills.iter_mut().find(|m| m.lot == l)
    }
    /// The plant somebody is in, if they are in one, and which of what goes through it they are.
    pub fn on_the_line(&self, id: Id) -> Option<(&Mill, &Load)> {
        let crate::droid::Berth::Line(n) = self.p(id).droid.as_ref()?.berth else { return None };
        self.works.mills.iter().find_map(|m| Some((m, m.load(n)?)))
    }
}
