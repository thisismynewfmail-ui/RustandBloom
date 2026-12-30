//! The scrap works: whoever is in it, what they hang in or lie on, how far whatever is being done to them has got, and what the house has written down about it.
//!
//! A works is a clockwork of ways and stations (`bloom_mill::{plan, flow, works}`), and that knows nobody: it sees dockets. Here is who wears them. A
//! [`Cargo`] is a docket with what hangs on it: a real person, a real arm, so many kilograms of steel with the numbers of all who are in it. Whoever is anywhere
//! in it has [`Berth::Line`] for a berth, and is in no two places and in none by mistake (`Mill::sound`).
//!
//! * `run.rs`: the one hand on all of it. The same function for the works one stands in and for those three countries away; only the steps are longer there.
//! * `deeds.rs`: what a score says is done, done, by the functions that do such things anywhere else; `copies.rs`: the same for whoever is made a second time.
//! * `belongings.rs`: what somebody has with them, who of the row behind the Intake finds it, and what becomes of it; `row.rs`: what those who stand in that row do about it;
//! * `routes.rs`: who comes in, by which door, and where they come out again; orders; the wall, the pegs, the stacks.
//! * `great_house.rs`: the same for the two great works; `roads.rs`: the tables on their right wall, and what is made of whoever sits at them;
//! * `wishes.rs`: somebody has something made of somebody: what they can become, what it comes to, how far it has got; `pickup.rs`: the little doors, the window, four o'clock;
//! * `ledger.rs`: lots, tickets, what has become of whom; by it somebody is found again.
//! * `fitted.rs`: a works as it stood on the first morning, full of people with a past.
//! * `look.rs`: all of that for whoever draws it.
//! * `victims.rs`: what goes on in those it is done to, what they do about it, and what stays with them;
//! * `crew.rs`, `taste.rs`: those who work there, and how they come to do the one thing and not the other; `loose.rs`: somebody has got down;
//! * `own_hands.rs`, `touch.rs`: what the player does there, at a desk, and with nothing but their own two hands;
//! * `control.rs`, `board.rs`: the master desk of a great house, from which one can have hold of all of it, and what stands on its tube;
//! * `desk.rs`, `shop.rs`: the two counters upstairs, for the player and for everybody else; `bargain.rs`: the same for whoever has a form before them; `wall.rs`: the counting-house;
//!   `slips.rs`: what is printed there; `brought.rs`: somebody brings one of their own to have it made a second time;
//! * `talk.rs`, `ask.rs`, `words.rs`: who says what, what the player can say to them, and the words;
//! * `house.rs`: the building, for whoever walks about in it: stairs, keys, and what nobody walks through; `once.rs`: a world from before there was one.
//!
//! What is drawn is worked out from here and never the other way round. Nothing depends on whether anybody is looking.

use super::item::Stack;
use super::person::Id;
use crate::droid::{Class, Limb, Lump};
use crate::time::DAY;
use crate::world::berths;
use bloom_mill::flow::{Graph, Ms, St, Tok, Tr};
use bloom_mill::score::Voice;
use bloom_mill::station;
use bloom_mill::works::{Docket, Errand, Letter, Slip, Works};
use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub mod run;
pub mod control;
pub mod board;
pub mod deeds;
pub mod belongings;
pub mod row;
pub mod routes;
pub mod ledger;
pub mod fitted;
pub mod copies;
pub mod brought;
pub mod look;
pub mod ask;
pub mod crew;
pub mod desk;
pub mod loose;
pub mod shop;
pub mod talk;
pub mod taste;
pub mod victims;
pub mod words;
pub mod house;
pub mod once;
// ---- what the player does there, over a counter, at a desk, before the wall of drums; and the paper that is printed
pub mod own_hands;
pub mod touch;
pub mod bargain;
pub mod wall;
pub mod slips;
// ---- the two great works
pub mod great_house;
pub mod roads;
pub mod wishes;
pub mod pickup;
#[cfg(test)]
mod counters;
#[cfg(test)]
mod touched;
#[cfg(test)]
mod lives;
#[cfg(test)]
mod proofs;
#[cfg(test)]
mod trial;
#[cfg(test)]
mod whole_way;
#[cfg(test)]
mod searched;
#[cfg(test)]
mod ordered;

pub(super) type Place = (u16, u16);

/// What a works has by weight, and does not count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Bulk {
    #[default]
    Metal,
    Wire, Oil, Shell, Glass, Rubber,
    /// what is left in their cells
    Charge,
    Rags,
}
impl Bulk {
    pub const ALL: [Bulk; 8] = [Bulk::Metal, Bulk::Wire, Bulk::Oil, Bulk::Shell, Bulk::Glass, Bulk::Rubber, Bulk::Charge, Bulk::Rags];
    pub fn name(self) -> &'static str {
        ["metal", "wire", "oil", "shell", "glass", "rubber", "charge", "rags"][self as usize]
    }
}
/// So many grams of it, and the lots of all who are in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Load {
    pub of: Bulk,
    pub grams: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lots: Vec<u32>,
    /// it is running, and white
    pub hot: bool,
}

/// What was made here, or was in somebody's pocket, and is on its way to the Store or for sale there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ware {
    /// what somebody had on them and about them
    Goods(Vec<Stack>),
    /// cast: stamped with the lots of all who are in it
    Ingot(Load), Weight(Load), Blank(Load), Plate(Load), Hook(Load), Railing(Load),
    /// somebody's likeness, in iron, and whose; the bust only from the ribs up
    Likeness { lot: u32, who: Id, name: String, bust: bool, grams: u32 },
    /// what has been combed out of somebody, on a reel: how much of it, and from when to when
    Reel { lot: u32, who: Id, name: String, share: f32, lines: Vec<String>, #[serde(default)] gone: Box<deeds::Combed> },
    /// somebody's voice in a box, and nine sentences
    Voice { lot: u32, who: Id, name: String },
    /// a machine with somebody grafted into it: a piece of furniture, by its kind
    Grafted { who: Id, kind: u16 },
    /// what somebody has been made into, or a part of somebody: the number on it (`life::wrought`), and which make of weapon it is, if it is one
    Made { no: u32, shape: u8 },
    /// oil in a can, wire on a coil, cells in a crate: it goes into the tanks up there
    Weighed(Load),
}
/// What it is that wears the docket.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum It {
    /// an empty frame
    #[default]
    Frame,
    /// somebody, in whatever shape they are
    Soul(Id),
    /// two who have been pressed in one mould, and are one block: whose lot it goes by, and the other one
    Pair(Id, Id),
    /// a limb, or a trunk with whatever is on it: nobody
    Part(Lump),
    /// pressed together, and nobody's
    Block(Vec<Lump>),
    Load(Load),
    Ware(Ware),
    /// a table for two, with something on it: whoever looks on, what they were, and what is being made of it (`roads.rs`). An empty one is a frame like the other frames
    Work(Box<roads::Table>),
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cargo {
    pub docket: Docket,
    pub it: It,
}
impl Slip for Cargo {
    fn slip(&self) -> &Docket {
        &self.docket
    }
    fn slip_mut(&mut self) -> &mut Docket {
        &mut self.docket
    }
    /// What falls on a heap is one with it: so many kilograms more, and the numbers of all who are in it.
    fn joins(&mut self, o: Cargo) {
        self.docket.grams += o.docket.grams;
        if let (It::Load(a), It::Load(b)) = (&mut self.it, o.it) {
            a.grams += b.grams;
            for n in b.lots { if !a.lots.contains(&n) { a.lots.push(n); } }
        }
    }
    /// A head off the river has sat down at a table at which nobody sat.
    fn sits_down(&mut self, o: Cargo) {
        let (d, k) = (&mut self.docket, &o.docket);
        (d.some, d.on, d.lot, d.letter, d.grams) = (true, k.on, k.lot, k.letter, d.grams + k.grams);
        if let (It::Work(w), It::Soul(id)) = (&mut self.it, o.it) { w.who = id; }
    }
    /// What has been made is a thing by itself. Whoever sits there still goes on sitting there, if she is wanted for something more; and if not the table is a table again.
    fn is_lifted_off(&mut self, whole: bool) -> Cargo {
        let docket = if whole { std::mem::take(&mut self.docket) } else { Docket::default() };
        let it = match &mut self.it { It::Work(w) => w.is_lifted_off(), _ => std::mem::take(&mut self.it) };
        if whole { self.it = It::Frame; }
        Cargo { docket, it }
    }
}
impl Cargo {
    /// Whoever wears it; the first, where there are two in one block.
    pub fn who(&self) -> Option<Id> {
        match &self.it { It::Soul(id) | It::Pair(id, _) => Some(*id), It::Work(w) => Some(w.who).filter(|i| *i != 0), _ => None }
    }
    /// Everybody who is in it.
    pub fn all(&self) -> impl Iterator<Item = Id> {
        let v = match &self.it { It::Soul(id) => [*id, 0], It::Pair(a, b) => [*a, *b], It::Work(w) => [w.who, w.inside()], _ => [0; 2] };
        v.into_iter().filter(|i| *i != 0)
    }
}

/// A job that has begun, as it was then: out of this its score is written, the same every time, whatever has been done to whoever is in it since.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    /// what is done, by its word (`Choice::id`)
    pub option: String,
    pub job: station::Job,
    /// who works it, or runs it; 0 for nobody
    pub hands: Id,
    /// 1, or longer when there is nobody to lend a hand
    pub slow: f32,
    /// the order it is for; 0 for none
    pub order: u32,
    /// what it will come to, if letters are given there
    pub letter: Letter,
    /// who else lies there while it goes on, and is in the score: after those it is about, in the order of their places (the crop)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub near: Vec<Tok>,
    /// which of somebody's things each of the things of the score is (`station::Job::things`), as it was when it began
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<belongings::Held>,
    /// at the little doors: whoever has come, and for what (`pickup.rs`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<pickup::Call>,
}

/// Somebody stands at the Intake with somebody, or with something.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Arrival {
    /// who is given up; 0 when it is only things
    pub who: Id,
    pub what: Vec<Lump>,
    /// who brings them; 0 for the cart
    pub by: Id,
    pub at: f64,
    /// what the slip says is to become of them, and whether they are to be off first
    pub letter: Letter,
    pub calm: bool,
    /// they have been through another house: these stations have had them there (`Docket::clips`)
    pub clips: u64,
    /// the one who goes home instead
    pub new: Id,
    /// they are to be made into something: under which order, into what first, and what after that (`wishes.rs`)
    #[serde(skip_serializing_if = "is_nought")]
    pub order: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub how: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub more: String,
    /// they have come in by the lane, on a lorry: in a great house those have scales of their own
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lane: bool,
}
fn is_nought(n: &u32) -> bool {
    *n == 0
}

/// One thing that has been done, as the ledger has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Step {
    /// in over the scales, for so many coins
    In(f32),
    Emptied, Hung,
    Sorted(Letter),
    /// a part came off, and is on which peg now, or was sold to whom
    Lost(crate::droid::Seat),
    HeadOff, Looked, Quiet, Woken,
    Wiped(f32),
    /// put away: which place on the wall, which on the stack
    Racked(u16), Stacked(u16),
    Grafted(u16), Copied(Id), Rebuilt,
    Pressed, Flat,
    Sold(Id, f32), Fetched(Id),
    /// it is not where it ought to be
    Missing,
    /// nothing is left of them that could be asked: at which station
    Ended(St),
    /// this house had not got the time for them: on a lorry, and to which other one
    Sent(Place),
    /// hat, coat and shoes: what they had with them had been taken off them upstairs, in the row
    CoatOff,
    /// they sit opposite themselves: something has been begun, and that is what; it has been tried, and had not done it; it has a number; it lies behind that door
    Begun(String), Tried, Made(u32, String), Ready(u16, String),
}
/// A page of the ledger.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ticket {
    pub no: u32,
    pub who: Id,
    pub name: String,
    /// the head they came with, as it was then
    pub head: Option<Limb>,
    /// who brought them, and why
    pub by: Id,
    pub why: String,
    pub when: f64,
    pub paid: f32,
    /// somebody has a K on them, until then
    pub kept: f64,
    /// what whoever brought them has ticked, and paid for
    pub ticks: desk::Ticks,
    /// how much money they had with them: it is in the till
    pub had: f32,
    /// what they had with them, thing by thing, as it was taken off them; and by which of his ways out the fifth of the row has sent each (`bloom_mill::works::out`; nought: it is on its way still, or has gone up into the Store)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<(String, u8)>,
    /// the oldest first; when there are too many the second goes
    pub steps: Vec<(f64, Step)>,
    /// what is to be made of them, by the number of the order; and which houses they had a key to, or lived in, when they came: a hand remembers doors
    #[serde(skip_serializing_if = "is_nought")]
    pub order: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub doors: Vec<Place>,
}

/// What somebody wants of the works.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    pub no: u32,
    pub what: Errand,
    /// whom it is about; 0: whoever is best for it
    pub lot: u32,
    /// for whom; 0 for the house itself
    pub by: Id,
    pub paid: f32,
    pub since: f64,
    /// which part, of which make, for whoever wants one
    pub part: Option<(crate::droid::Seat, Class, u8)>,
    /// what a head is to be grafted into, by the kind of furniture; how it is to be copied (`Choice::id`)
    pub kind: u16,
    pub how: String,
    /// what is written on the form, if it is to be copied; and where it is to be put up, if it is for a lamp or a till
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<Box<super::double::Form>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Spot>,
    /// what is to be made of somebody, one after the other, and how far each has got; and what stands on the green sheet besides (`wishes.rs`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub things: Vec<wishes::Thing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wish: Option<Box<wishes::Wish>>,
}
/// A place for a head somewhere in the town (`berths::Place`), as it is written on an order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub prop: u32,
    pub place: u8,
    pub kind: u16,
    pub at: [f32; 3],
    pub yaw: f32,
    /// the house that will have the papers
    pub lot: Option<u16>,
}
impl Spot {
    pub fn of(q: &berths::Place, lot: Option<u16>) -> Spot {
        Spot { prop: q.prop, place: q.place, kind: q.kind, at: q.at, yaw: q.yaw, lot }
    }
    pub fn place(&self) -> berths::Place {
        berths::Place { prop: self.prop, place: self.place, kind: self.kind, at: self.at, yaw: self.yaw, lot: self.lot, tier: 2 }
    }
}
/// Something that somebody can put their hand on: a station, a way, a whole floor, one of the mains (`flow::circuit`), or the one that stops all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lever {
    Station(St), Way(Tr), Floor(i8), Mains(u8), All,
    /// what goes all at once in a great house, by its place in a list that never changes (`control.rs`): a row or a road, a wheel, a ring; and the brake of the beam, on which all of that hangs
    Gang(u8), Wheel(u8), Ring(u8), Brake,
}

/// Something in the Store with a ticket on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub no: u32,
    pub it: It,
    pub lot: u32,
    pub coins: f32,
    pub since: f64,
}

/// One of those who work there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hand {
    pub id: Id,
    /// which station is theirs, and at which they are just now
    pub post: String,
    pub at: Option<St>,
    /// how much of it they enjoy, 0 cannot bear it .. 1, and how bored they are
    pub relish: f32,
    pub bored: f32,
    /// how they go about it, whom they get on with, what has gathered in them
    pub ways: crew::Ways,
}

/// A scrap works.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mill {
    /// 0 the municipal one, 1 the black one; 2 and 3 the same in the two great towns (`bloom_mill::plan`)
    pub house: u8,
    pub works: Works<Cargo>,
    /// what stations and ways were called when it was written down: their numbers may have moved since
    pub names: [Vec<String>; 2],
    /// up to when it has been run, in the world's minutes
    pub seen: f64,
    /// its clock stood at so many thousandths of a second when the world's was at that minute, and so many minutes went by in a second then
    #[serde(default)]
    pub zero: (f64, Ms, f32),
    #[serde(default)]
    pub tasks: Vec<(St, Task)>,
    #[serde(default)]
    pub gate: Vec<Arrival>,
    #[serde(default)]
    pub lots: Vec<Ticket>,
    #[serde(default)]
    pub orders: Vec<Order>,
    #[serde(default)]
    pub store: Vec<Offer>,
    /// what is in the tanks and on the reels, grams, by [`Bulk`]
    #[serde(default)]
    pub tank: [u64; 8],
    /// the lot that each limb came off, by the number of the limb
    #[serde(default)]
    pub off: Vec<(u32, u32)>,
    /// whose heads are built into the machines: which station, which place
    #[serde(default)]
    pub built: Vec<(St, u8, Id)>,
    #[serde(default)]
    pub crew: Vec<Hand>,
    /// how many hands there have ever been
    #[serde(default)]
    pub hired: u32,
    /// what goes on in those who are in it
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub minds: Vec<victims::Inside>,
    /// who has come down there with a coat on
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guests: Vec<crew::Guest>,
    /// somebody has been near enough to look, and it is as full as it has always been (`fitted.rs`)
    #[serde(default)]
    pub full: bool,
    /// what the Clerk has been asked, and about which lot
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asks: Vec<(String, u32)>,
    /// what somebody has stopped, who, and when
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stopped: Vec<(Lever, Id, Ms)>,
    /// which shift it is, and how many grams have gone through teeth, rolls and fire in it; when the hooter last went; and whoever chews has their dinner
    #[serde(default)]
    pub shift: (i64, u64),
    #[serde(default)]
    pub hooter: Ms,
    #[serde(default)]
    pub dinner: bool,
    /// what whoever has the say there has set, by [`Dial`]; where nobody has, the house goes by the town and by the hour
    #[serde(default)]
    pub dials: [Option<f32>; 3],
    /// so much more than is usual somebody has asked of a shift, or less: -2 .. 2 (`wall.rs`)
    #[serde(default)]
    pub due: i8,
    /// how many grams were due in this shift until now, before anybody asked for more or for less, and when that was reckoned ([`Mill::quota`])
    #[serde(default)]
    pub asked: (f64, f64),
    /// who stands before the little doors, and waits for the arm; and on which day the blind has last come down at four (`pickup.rs`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counter: Vec<pickup::Call>,
    #[serde(default, skip_serializing_if = "is_no_day")]
    pub four: i64,
    /// what there is on the master desk of a great house: the paper, and what has been done from there in this shift (`control.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desk: Option<Box<control::Paper>>,
}
fn is_no_day(n: &i64) -> bool {
    *n == 0
}
/// What somebody can turn there: how much mercy there is in a house, 0 .. 1; how much of a hurry it is in, 0 .. 1; and what it gives for somebody, by what they are worth, 1 as is usual.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dial { Mercy, Haste, Price }
impl Mill {
    pub(in crate::life) fn new(house: u8, works: Works<Cargo>, names: [Vec<String>; 2], seen: f64) -> Mill {
        Mill {
            house, works, names, seen, zero: (seen, 0, 0.0), tasks: vec![], gate: vec![], lots: vec![], orders: vec![], store: vec![], tank: [0; 8], off: vec![], built: vec![], crew: vec![], hired: 0,
            minds: vec![], guests: vec![], full: false, asks: vec![], stopped: vec![], shift: (0, 0), hooter: 0, dinner: false, dials: [None; 3], due: 0, asked: (0.0, 0.0),
            counter: vec![], four: 0, desk: None,
        }
    }
}

/// All of them, and what is only in the head of whoever keeps them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mills {
    /// have they been fitted out, as they stood on the first morning?
    pub fitted: bool,
    pub all: Vec<(Place, Mill)>,
    pub next_lot: u32,
    pub next_order: u32,
    /// the one the player is in or near
    #[serde(skip)]
    pub watched: Option<Place>,
    /// the plans, with the ways as long as the houses have laid them
    #[serde(skip)]
    pub plans: FxHashMap<Place, Arc<Graph>>,
    /// what is being played at the stations that are at work: when what is done, and what may be said
    #[serde(skip)]
    pub going: FxHashMap<(Place, St), Arc<run::Going>>,
    /// somebody may say something now, at which station, and about what: for whoever finds the words
    #[serde(skip)]
    pub said: Vec<Said>,
    /// who has set their heart on which new one, in the place of one of theirs (`desk`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub promised: Vec<(Id, Id)>,
    /// what has just been said there, and who may speak next
    #[serde(skip)]
    pub ear: talk::Ear,
    /// how far the scores have been listened to: at which station, by the seed of the job
    #[serde(skip)]
    pub told: Vec<(St, u64, Ms)>,
    /// where the eyes are of whoever is looking on
    #[serde(skip)]
    pub eye: Option<Vec3>,
    /// which rack in the house is which place on the wall, once somebody has counted them; none, where there is none
    #[serde(skip)]
    pub racks: FxHashMap<Place, Vec<Option<berths::Place>>>,
    /// when each station was last done with somebody
    #[serde(skip)]
    pub over: FxHashMap<(Place, St), Ms>,
    /// where the player has been, and when
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub been: Vec<(Place, f64)>,
    /// what has been handed over at Pickup, and is put into somebody's hands at the next step; and for what the box on the wall is to ring: which works, which order, which number
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub handed: Vec<pickup::Handed>,
    #[serde(skip)]
    pub rings: Vec<(Place, u32, u32)>,
    /// what is heard behind the little doors while somebody stands before them
    #[serde(skip)]
    pub behind: pickup::Behind,
    /// what there is on the desks, and what has been asked over the counters (`own_hands.rs`)
    #[serde(skip)]
    pub desks: own_hands::Desks,
}
impl PartialEq for Mills {
    fn eq(&self, o: &Mills) -> bool {
        self.fitted == o.fitted && self.all == o.all && self.next_lot == o.next_lot && self.next_order == o.next_order
    }
}
/// A score has come to a place where something may be said.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub lot: Place,
    pub st: St,
    pub who: Voice,
    pub about: &'static str,
    /// whoever is in it, and whoever works it
    pub victim: Id,
    pub hands: Id,
    pub when: Ms,
    /// the thing it is about, if it is about one: "the locket"
    pub thing: Option<String>,
}

/// In a berth on the Line: which works. Its place in the town, and the town.
pub fn key(l: Place) -> u32 {
    (l.0 as u32) << 16 | l.1 as u32
}
pub fn place_of(key: u32) -> Place {
    ((key >> 16) as u16, key as u16)
}
/// Tokens from here on are not tokens: they are heads that have been built into a station, `BUILT | place << 8 | station`.
pub const BUILT: u32 = 0xFFF0_0000;
/// And this is nobody's either: whoever has it stands in the hall upstairs, and waits for the scales.
pub const GATE: u32 = 0xFFE0_0000;
pub fn built_in(st: St, place: u8) -> u32 {
    BUILT | (place as u32) << 8 | st as u32
}

impl Mills {
    pub fn at(&self, l: Place) -> Option<&Mill> {
        self.all.iter().find(|m| m.0 == l).map(|m| &m.1)
    }
    pub fn at_mut(&mut self, l: Place) -> Option<&mut Mill> {
        self.all.iter_mut().find(|m| m.0 == l).map(|m| &mut m.1)
    }
    /// Has anybody been there in the last days? (There the carts come as they come to a great house; everywhere else they are on short time.)
    pub fn lately(&self, l: Place, now: f64) -> bool {
        self.watched == Some(l) || self.been.iter().any(|b| b.0 == l && now - b.1 < 3.0 * DAY)
    }
    /// Is somebody there just now, or has only this minute gone? Then the house is at full stretch: whoever can be begun is begun, and when it runs low there is a lorry in the yard.
    pub fn at_full_stretch(&self, l: Place, now: f64) -> bool {
        self.watched == Some(l) || self.been.iter().any(|b| b.0 == l && now - b.1 < 30.0)
    }
    /// Somebody has changed places with somebody else in the books: every number in it that is a person's.
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for (_, m) in &mut self.all {
            m.rename(re);
        }
        for (a, b) in &mut self.promised { re(a); re(b); }
        for h in &mut self.handed { re(&mut h.to); }
    }
}
impl It {
    fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        match self {
            It::Soul(id) => re(id),
            It::Pair(a, b) => { re(a); re(b); }
            It::Part(l) => l.rename(re),
            It::Block(v) => v.iter_mut().for_each(|l| l.rename(re)),
            It::Ware(w) => match w {
                Ware::Goods(v) => v.iter_mut().for_each(|s| { re(&mut s.owner); if let Some(l) = &mut s.lump { l.rename(re); } }),
                Ware::Reel { who, gone, .. } => { re(who); gone.rename(re); }
                Ware::Likeness { who, .. } | Ware::Voice { who, .. } | Ware::Grafted { who, .. } => re(who),
                _ => {}
            },
            It::Work(w) => w.rename(re),
            _ => {}
        }
    }
}
impl Mill {
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for t in &mut self.works.flow.toks { t.c.it.rename(re); }
        for (_, t) in &mut self.tasks { re(&mut t.hands); if let Some(c) = &mut t.call { re(&mut c.by); } }
        for c in &mut self.counter { re(&mut c.by); }
        for a in &mut self.gate { [&mut a.who, &mut a.by, &mut a.new].into_iter().for_each(re); a.what.iter_mut().for_each(|l| l.rename(re)); }
        for t in &mut self.lots {
            [&mut t.who, &mut t.by].into_iter().for_each(re);
            for (_, s) in &mut t.steps { if let Step::Copied(id) | Step::Sold(id, _) | Step::Fetched(id) = s { re(id); } }
        }
        for o in &mut self.orders { re(&mut o.by); if let Some(f) = &mut o.form { re(&mut f.of); f.into.iter_mut().for_each(|l| l.rename(re)); } if let Some(w) = &mut o.wish { w.arms.iter_mut().for_each(|l| l.rename(re)); } }
        for s in &mut self.stopped { re(&mut s.1); }
        for o in &mut self.store { o.it.rename(re); }
        for (_, _, id) in &mut self.built { re(id); }
        for h in &mut self.crew { re(&mut h.id); h.ways.rename(re); }
        for i in &mut self.minds { i.rename(re); }
        for g in &mut self.guests { re(&mut g.who); }
    }
}
