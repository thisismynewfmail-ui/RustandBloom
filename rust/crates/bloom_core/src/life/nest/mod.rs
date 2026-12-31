//! Cuckoos, and the nests they sit in.
//!
//! They are not machines and not beasts. They think, talk, get tired of one another and are afraid of being found; and what they are here for is people. They want *lines*: what goes from a mother to her daughter
//! and has never been broken (`Genome::mt`). A line ends in a son, so what they carry off is women, grown ones, and nobody else; of a man they have a use for the face, and that they can copy without taking him along.
//! What is not wanted for its line any more, or has been read, is put to work. A nest has no fire, no wheel and no coal in it. It has people.
//!
//! * `kind.rs`: who is one ([`Cuckoo`]), and the face they have on ([`Mask`]); `found.rs`: how a nest comes to be near a town, and whom it holds by then;
//! * `clock.rs`: what goes on in it, all the while ([`Nest::step`]); `held.rs`: where somebody is in it, how that has them, and how it is to bear; `words.rs`: what is said about all this;
//! * the house itself: `civ/own/nest.rs`; what the machines do from one moment to the next, and how they look: `bloom_mill/src/nest`.
//!
//! **Nobody under eighteen, nobody who is expecting a child, and nobody who was made.** Everything that takes anybody asks [`Society::has_a_line`], and what puts them into anything asks `may_be_held` (`life/fast.rs`)
//! as well. What is done to them there is work, and never anything else: whoever is in it keeps what they have on, or has the smock.

pub mod clock;
pub mod craft;
pub mod desk;
pub mod duty;
pub mod found;
pub mod gallery;
pub mod game;
pub mod ground;
pub mod held;
pub mod hunt;
pub mod kind;
pub mod look;
pub mod sortie;
pub mod tells;
pub mod toil;
pub mod touch;
#[cfg(test)]
mod tests;
pub mod words;
pub use crate::body::cuckoo::Caste;
pub use crate::civ::own::nest::{Form, Works};
pub use clock::{Bearer, Hap, Job, Stock};
pub use craft::Craft;
pub use duty::{Beat, Duty};
pub use hunt::Sought;
pub use sortie::{Known, Sortie};
pub use toil::{Load, Toil};
pub use kind::{Cuckoo, Mask};

use super::fast::By;
use super::item::{Bag, Stack, COIN, LODE};
use super::person::{Deed, Id, Post, Role};
use super::society::Society;
use crate::civ::own::nest::plan;
use crate::rng::{hash, Rng};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many there are that carry people about; and which of them has no legs, but goes on rails over the combs.
pub const BEARERS: usize = 9;
pub const CRANE: usize = 8;

/// Where in a nest somebody is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum At {
    /// in place so and so of a form
    Seat(Form, u16),
    /// on the rail, in that rack
    Rack(u16),
    /// in a machine
    In(Works),
    /// on one of the bearers, or in the hands of the crane
    On(u8),
    /// on their own feet and on a lead, so far on their way to a machine
    Led(Works, f32),
    /// nobody has hold of them, and they are in there
    #[default]
    Loose,
    /// in the light under the craft, so far on their way up; and in it, as the how manieth
    Lifted(f32),
    Aboard(u8),
    /// on a lead across the yard to such a cage, so far on their way
    Fetched(u16, f32),
    /// on a lead behind one of them who had a man's face on, somewhere between a town and here
    Walked(Id),
}
/// Where something that carries them is to take them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Then { Seat(Form, u16), Bench(Works) }
/// Somebody is to be fetched, and taken somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Call { pub who: Id, pub then: Then, pub since: f64 }

/// Somebody a nest has.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Held {
    pub at: At,
    /// what they have been made into, if they are in anything
    pub form: Option<Form>,
    /// what is to become of them, if somebody has thought of something; and what they were last
    pub next: Option<Form>,
    pub last: Option<Form>,
    /// since when they are what they are, in the nest's own seconds
    pub since: f64,
    /// how much of them is left to use: 0 all of it .. 1 they have to be put right first
    pub wear: f32,
    /// their line has been read; nothing of theirs is with them any more
    pub read: bool,
    pub bare: bool,
    /// the cage they were in
    pub cage: u16,
    /// where they lived, what they did there, since when they are gone, in the world's minutes
    pub from: u16,
    pub home: Option<Post>,
    pub was: Option<Role>,
    pub gone: f64,
    /// what they would be good for: strong, patient, clever, and with an ear for things, 0 .. 1 each
    pub gift: [f32; 4],
    /// somebody has said that they are to stay as they are
    pub kept: bool,
    /// where they were when somebody last took them by the arm, if they are led from there
    pub start: Option<[f32; 3]>,
    /// somebody wants them out of there: when they have been undone they are not hung up again
    pub out: bool,
}
impl Held {
    /// How good they would be at being that.
    pub fn apt(&self, f: Form) -> f32 {
        let [strong, calm, sharp, ear] = self.gift;
        0.35 + match f {
            Form::Reeded | Form::Spun | Form::Cubed => strong,
            Form::Helmed => 0.6 * strong + 0.4 * (1.0 - calm),
            Form::Posted | Form::Balled | Form::Shown => calm,
            Form::Leaved | Form::Lamped => 0.5 * calm + 0.5 * sharp,
            Form::Voiced => 0.7 * ear + 0.3 * sharp,
            Form::Hearted => 0.5 * strong + 0.8 * calm,
            _ => 0.5,
        }
    }
}

/// One of its machines.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bench {
    pub on: bool,
    pub who: Option<Id>,
    /// whom it is being kept free for
    pub awaits: Option<Id>,
    /// it is undoing what it does
    pub back: bool,
    /// how far along it is, 0 .. 1 (`bloom_mill::nest::score`)
    pub t: f32,
    pub pace: f32,
    pub runs: u32,
    /// what lies ready there to be put on people, 0 nothing .. 1 as much as there is room for (`toil.rs`)
    pub parts: f32,
}
impl Default for Bench {
    fn default() -> Bench {
        Bench { on: true, who: None, awaits: None, back: false, t: 0.0, pace: 1.0, runs: 0, parts: 0.8 }
    }
}

/// How it has been set. Whoever has a hand on it can set it otherwise (`desk.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desk {
    /// how fast everything goes; how fast the rail goes, and which way round
    pub pace: f32,
    pub rail: f32,
    /// how many of each form there are to be, of as many as there is room for
    pub want: [f32; 15],
    /// how it deals with them: 0 as with coal .. 1 as with something that is not to be had again
    pub care: f32,
    pub belt: f32,
    /// how bright the lamps are, and how far the heart has been calmed
    pub glow: f32,
    pub calm: f32,
    /// the doors: 0 as they know one, 1 open to everybody, 2 shut
    pub doors: u8,
}
impl Default for Desk {
    fn default() -> Desk {
        let mut want = [0.0; 15];
        for (f, w) in [(Form::Cubed, 0.60), (Form::Balled, 0.66), (Form::Leaved, 0.8), (Form::Posted, 0.7), (Form::Lamped, 0.7), (Form::Voiced, 0.75), (Form::Tapped, 0.8), (Form::Reeded, 0.7), (Form::Spun, 0.84), (Form::Helmed, 0.6), (Form::Hearted, 1.0), (Form::Shown, 0.6)] { want[f as usize] = w; }
        Desk { pace: 1.0, rail: 1.0, want, care: 0.5, belt: 1.0, glow: 1.0, calm: 0.0, doors: 0 }
    }
}
/// What it has done so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally { pub made: u32, pub undone: u32, pub fetched: u32, pub lost: u32 }

/// A nest, and what goes on in it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Nest {
    /// its number as a place
    pub town: u16,
    /// since when it has been there, in the world's minutes, and up to when it has been reckoned
    pub since: f64,
    pub clock: f64,
    /// how many seconds of its own have gone by
    pub time: f64,
    pub held: BTreeMap<Id, Held>,
    /// how far the rail has gone round, metres
    pub round: f64,
    pub benches: Vec<Bench>,
    pub bearers: Vec<Bearer>,
    pub calls: Vec<Call>,
    /// what they came in
    pub craft: Craft,
    /// what has been taken off people, box by box, and the stones that have run into the last of them: as long as nobody has looked into one, that is where it is
    pub coffers: Vec<Bag>,
    pub stock: Stock,
    pub desk: Desk,
    pub tally: Tally,
    /// seconds until somebody thinks of something again
    pub next_thought: f32,
    /// at which machines there is somebody at the desk, a bit for each; and who is led by somebody who is really there
    pub manned: u32,
    pub led: Vec<Id>,
    /// and for whom somebody is on the way
    #[serde(skip)]
    pub coming: Vec<Id>,
    /// what each of those under a helmet is about
    pub toil: BTreeMap<Id, Toil>,
    /// when somebody last went each of the rounds, in its own seconds
    pub rounds: [f64; 5],
    /// how much the house minds that somebody is there, 0 .. 1, and who, and where it thinks they are
    pub alarm: f32,
    pub sought: BTreeMap<Id, Sought>,
    /// the cage that the player sits in, and how far they have got with its catch
    pub yours: Option<u16>,
    pub catch: f32,
    /// the places where people know by now what goes on in it, from somebody who has been there
    pub given_away: Vec<u16>,
    /// what it knows of the country: which places there are, and what they have noticed there
    pub known: BTreeMap<u16, Known>,
    /// how far open each of the leaves over the bays is, and how much longer each of them has been asked to let somebody through
    #[serde(skip)]
    pub leaves: Vec<f32>,
    #[serde(skip)]
    pub asked: Vec<f32>,
    /// the plates of its gallery, as they are set (`gallery.rs`)
    pub plates: Vec<gallery::Plate>,
    /// whom they are rolling about up in the loft, and who stands round there (`game.rs`)
    pub game: Option<game::Game>,
    #[serde(skip)]
    pub ring: Vec<u8>,
}
impl Default for Nest {
    fn default() -> Nest {
        let home = |i: usize| if i == CRANE { [48.0, -45.6, 31.0] } else { [44.5 + (i % 4) as f32 * 2.3, -37.0, 72.0 + (i / 4) as f32 * 2.6] };
        Nest { town: 0, since: 0.0, clock: 0.0, time: 0.0, held: Default::default(), round: 0.0, benches: vec![Bench::default(); Works::ALL.len()], bearers: (0..BEARERS).map(|i| Bearer { at: home(i), yaw: 0.0, job: None }).collect(), calls: vec![], craft: Craft::default(), coffers: vec![], stock: Stock::default(), desk: Desk::default(), manned: 0, led: vec![], coming: vec![], toil: Default::default(), rounds: [0.0; 5], alarm: 0.0, sought: Default::default(), yours: None, catch: 0.0, given_away: vec![], known: Default::default(), leaves: vec![], asked: vec![], plates: vec![], game: None, ring: vec![], tally: Tally::default(), next_thought: 0.0 }
    }
}
impl Nest {
    pub fn new(town: u16, since: f64, now: f64, r: &mut Rng) -> Nest {
        Nest { town, since, clock: now, round: r.range(0.0, 200.0) as f64, stock: Stock { air: 0.8, heat: 0.8, light: 0.8, count: 0.7, cord: r.range(60.0, 220.0), lodes: 0.0, stones: r.int(40, 400) as u32, lines: r.int(60, 400) as u32, husks: r.int(2, 9) as f32 }, ..Default::default() }
    }
    /// (kept from before there was as much to it)
    fn fit(&mut self) {
        self.benches.resize(Works::ALL.len(), Bench::default());
        let l = plan();
        self.coffers.resize(l.store.len() + l.gems.len(), Bag::sized(27));
        let n = Nest::default();
        while self.bearers.len() < BEARERS { self.bearers.push(n.bearers[self.bearers.len()]); }
    }
    /// All of it but what is in its boxes, for whoever only looks.
    pub fn seen(&self) -> Nest {
        Nest { town: self.town, since: self.since, clock: self.clock, time: self.time, held: self.held.clone(), round: self.round, benches: self.benches.clone(), bearers: self.bearers.clone(), calls: vec![], craft: self.craft.clone(), coffers: vec![], stock: self.stock, desk: self.desk, tally: self.tally, next_thought: 0.0, manned: self.manned, led: self.led.clone(), coming: vec![], toil: self.toil.clone(), rounds: self.rounds, alarm: self.alarm, sought: Default::default(), yours: self.yours, catch: self.catch, given_away: vec![], known: Default::default(), leaves: self.leaves.clone(), asked: vec![], plates: self.plates.clone(), game: self.game, ring: vec![] }
    }
    /// Something is put by: in one of the boxes in the store, all of it in the same one if it fits.
    pub(super) fn puts_by(&mut self, v: Vec<Stack>, r: &mut Rng) {
        self.fit();
        let boxes = plan().store.len();
        let k = r.below(boxes);
        for s in v {
            let mut left = Some(s);
            for i in 0..boxes { let Some(s) = left.take() else { break }; left = self.coffers[(k + i) % boxes].add(s); }
        }
    }
    /// Somebody has another number from now on.
    pub(in crate::life) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.held = std::mem::take(&mut self.held).into_iter().map(|(mut id, mut h)| { re(&mut id); if let At::Walked(by) = &mut h.at { re(by) } (id, h) }).collect();
        for b in &mut self.benches { b.who.iter_mut().for_each(re); b.awaits.iter_mut().for_each(re); }
        for b in &mut self.bearers { if let Some(j) = &mut b.job { re(&mut j.who) } }
        self.calls.iter_mut().for_each(|c| re(&mut c.who));
        self.craft.prey.iter_mut().for_each(re);
        self.craft.aboard.iter_mut().for_each(re);
        self.led.iter_mut().for_each(re);
        if let Some(g) = &mut self.game { re(&mut g.who) }
        self.toil = std::mem::take(&mut self.toil).into_iter().map(|(mut id, q)| { re(&mut id); (id, q) }).collect();
        self.sought = std::mem::take(&mut self.sought).into_iter().map(|(mut id, s)| { re(&mut id); (id, s) }).collect();
        self.known.values_mut().for_each(|k| k.marks.iter_mut().for_each(re));
    }
    /// How many people there would be room for yet.
    pub fn room(&self) -> usize {
        plan().room().saturating_sub(self.held.len())
    }
}

impl Society {
    /// Is that somebody they would take? A grown woman, alive, born, and not with a child under her heart; and not in their hands already, nor in anybody's else.
    pub fn has_a_line(&self, id: Id) -> bool {
        let p = self.p(id);
        id > super::person::PLAYER && p.alive() && !p.male && !p.made() && p.cuckoo.is_none() && p.adult(&self.clock) && p.expecting.is_none() && p.role != Role::Stock && p.fast.is_none()
    }
    pub fn nest(&self, town: u16) -> Option<&Nest> {
        self.nests.iter().find(|n| n.town == town)
    }
    pub fn nest_mut(&mut self, town: u16) -> Option<&mut Nest> {
        self.nests.iter_mut().find(|n| n.town == town)
    }
    /// Which nest has somebody, if one does.
    pub fn nest_of(&self, id: Id) -> Option<&Nest> {
        self.nests.iter().find(|n| n.held.contains_key(&id))
    }

    /// What somebody would be good for in there.
    pub(super) fn gifts_of(&mut self, id: Id) -> [f32; 4] {
        let ph = self.p_mut(id).pheno();
        let t = &ph.temper;
        let p = self.p(id);
        let ear = p.has_tag("musical") as u8 as f32 * 0.5 + 0.25 + 0.2 * t.open;
        [0.25 + 0.75 * p.muscle, 0.5 - 0.35 * t.neuro + 0.25 * t.self_control, 0.5 + 0.3 * t.consc + 0.2 * t.open, ear].map(|x| x.clamp(0.0, 1.0))
    }
    /// Somebody is put into a nest that it has fetched: into a form, or wherever there is room. (They are down as gone where they lived already: `found.rs`.)
    pub(super) fn put_in(&mut self, nest: u16, id: Id, form: Option<Form>, r: &mut Rng) {
        let gift = self.gifts_of(id);
        let p = self.p(id);
        let (from, was) = (p.ties.first().map_or(p.town, |t| self.p(t.who).town), None);
        let gone = p.memory.iter().rev().find(|m| m.act == Deed::Snatched).map_or(self.clock.t, |m| m.when);
        let Some(n) = self.nest_mut(nest) else { return };
        let mut h = Held { from, was, gone, gift, read: true, bare: true, since: n.time - r.range(0.0, 900.0) as f64, wear: r.range(0.0, 0.3), ..Default::default() };
        // ---- there is somewhere for everybody: most of them serve, some hang on the rail, the rest lie in the combs
        let racks = plan().racks();
        let hung = n.held.values().filter(|h| matches!(h.at, At::Rack(_))).count();
        let f = form.or_else(|| {
            let w: Vec<f32> = Form::ALL.iter().map(|f| { let w = n.desk.want[*f as usize] * plan().seats(*f).len() as f32; if w < 0.5 { 0.0 } else { (1.0 - n.have(*f) as f32 / w).max(0.0) * w.sqrt() } }).collect();
            let work: f32 = w.iter().sum();
            let k = r.weighted(&[work * 0.5, if (hung as f32) < racks as f32 * 0.42 { 5.0 } else { 0.0 }, 3.0]);
            match k { 0 if work > 0.0 => Some(Form::ALL[r.weighted(&w)]), 1 => None, _ => Some(Form::Celled) }
        });
        let seat = f.and_then(|f| n.free_seat(f, r).map(|k| (f, k))).or_else(|| if f.is_none() { None } else { n.free_seat(Form::Celled, r).map(|k| (Form::Celled, k)) });
        match seat {
            Some((f, k)) => { (h.at, h.form) = (At::Seat(f, k), Some(f)); h.cage = if f == Form::Caged { k } else { 0 }; if !matches!(f, Form::Celled | Form::Caged) { h.wear = r.range(0.0, 0.5); } if f == Form::Caged { (h.read, h.bare, h.since) = (false, false, n.time); } }
            None => { let free: Vec<u16> = (0..racks as u16).filter(|k| n.on_rack(*k).is_none()).collect(); if free.is_empty() { return } h.at = At::Rack(*r.pick(&free)); }
        }
        n.held.insert(id, h);
        self.p_mut(id).fast = Some(By::Nest(nest, id));
    }

    /// All the nests go on, up to a moment of the world's. The one that somebody stands in goes on at every step, the others when a little has gathered.
    pub(super) fn the_nests_go_on(&mut self, to: f64) {
        for i in 0..self.nests.len() {
            let pace = self.pace.max(0.02) as f64;
            // (as long as something of theirs is out it is near somebody)
            let seen = self.nest_seen == Some(self.nests[i].town) || self.nests[i].craft.is_out();
            let gone = (to - self.nests[i].clock) / pace;
            if gone <= 0.0 { self.nests[i].clock = self.nests[i].clock.min(to); continue }
            if !seen && gone < 12.0 { continue }
            self.who_is_at_what(i, to);
            let mut n = std::mem::take(&mut self.nests[i]);
            n.fit();
            // (longer than three days nobody reckons over: it would have come to much the same)
            let mut left = gone.min(3.0 * crate::time::DAY / pace) as f32;
            let step = if seen { 0.25 } else { 4.0 };
            let mut r = Rng::new(hash(self.seed, &[0x4E57, n.town as i64, (n.time * 20.0) as i64]));
            let mut haps = vec![];
            while left > 0.0 {
                let dt = left.min(step);
                n.step(dt, &mut r, &mut haps);
                self.craft_goes(&mut n, dt, seen && gone < 3.0);
                left -= dt;
            }
            n.clock = to;
            let town = n.town;
            self.nests[i] = n;
            for h in haps { self.has_happened(town, h, &mut r); }
        }
    }
    /// One of them goes on for so many seconds of its own at once.
    pub fn nest_goes_on(&mut self, nest: u16, secs: f32) {
        let Some(i) = self.nests.iter().position(|n| n.town == nest) else { return };
        let mut n = std::mem::take(&mut self.nests[i]);
        n.fit();
        let mut r = Rng::new(hash(self.seed, &[0x4E58, n.town as i64, (n.time * 20.0) as i64]));
        let (mut haps, mut left) = (vec![], secs.clamp(0.0, 50_000.0));
        while left > 0.0 { let dt = left.min(0.5); n.step(dt, &mut r, &mut haps); left -= dt; }
        self.nests[i] = n;
        for h in haps { self.has_happened(nest, h, &mut r); }
    }
    /// What that means for whoever it was.
    fn has_happened(&mut self, nest: u16, h: Hap, r: &mut Rng) {
        match h {
            // (and what they came in as well: there is a smock for everybody)
            Hap::Stripped(id) => { self.has_nothing_left(nest, id, r); self.in_a_smock(id, r); }
            Hap::Formed(id, f) => {
                let p = self.p_mut(id);
                p.mood.fear = (p.mood.fear + 0.3).min(1.0);
                p.mood.sadness = (p.mood.sadness + 0.15).min(1.0);
                if f == Form::Jarred { p.mood.fear *= 0.6; }
            }
            Hap::Undone(id) => { let p = self.p_mut(id); p.mood.fear = (p.mood.fear * 0.8).max(0.3); }
            // (whatever was wrong with them is not wrong with them any more)
            Hap::Seated(id, Form::Jarred) => { let p = self.p_mut(id); p.body.wounds.clear(); (p.body.blood, p.body.pain) = (1.0, 0.0); }
            Hap::Lodes(k) => { let first = plan().store.len(); if let Some(n) = self.nest_mut(nest) { let i = first + r.below(plan().gems.len()); if let Some(b) = n.coffers.get_mut(i) { b.give(LODE, k as u16); } } }
            // (where she is from stands in her as well)
            Hap::Read(id) => self.has_told_them(nest, id),
            Hap::Seated(..) => {}
            // (somebody has seen to that, and waits for her)
            Hap::Freed(id) => self.undone.push((nest, id)),
        }
    }
    /// Whatever they still had with them is in a box now.
    pub(super) fn has_nothing_left(&mut self, nest: u16, id: Id, r: &mut Rng) {
        let v = self.pockets_of(id);
        if let Some(n) = self.nest_mut(nest) { n.puts_by(v, r); }
    }
    /// All that somebody has with them, and it is not with them any more.
    pub(super) fn pockets_of(&mut self, id: Id) -> Vec<Stack> {
        let p = self.p_mut(id);
        let mut v: Vec<Stack> = p.bag.slots.iter_mut().filter_map(|s| s.take()).collect();
        let coins = std::mem::take(&mut p.coins).floor() as u16;
        if coins > 0 { v.push(Stack::new(COIN, coins)); }
        v
    }
    /// Which box of which nest stands on a spot, if one does.
    pub fn nest_box_at(&self, c: (i32, i32, i32)) -> Option<(u16, usize)> {
        let (t, _) = self.land.lot_at(c.0, c.2)?;
        self.nest(t)?;
        let p = self.nest_room(t)?.inverse().transform_point3(glam::Vec3::new(c.0 as f32 + 0.5, c.1 as f32, c.2 as f32 + 0.5));
        let l = plan();
        l.store.iter().chain(&l.gems).position(|q| (q.x - p.x).hypot(q.z - p.z) < 1.0 && (q.y - p.y).abs() < 1.2).map(|i| (t, i))
    }
}
