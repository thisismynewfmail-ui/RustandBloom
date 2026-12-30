//! What a day behind somebody else's counter is made of.
//!
//! Nobody tells a librarian to put a book back. There is a book on the table, and there is somebody whose work it is that
//! there should not be: so it is picked up, carried to where it lives and pushed home between two others, and by the
//! evening somebody has had it down again. A day is some hundreds of such jobs. What there is to do is a matter of what
//! stands in the room, and of whose room it is (`ROWS`); who does which of it, and how, is a matter of the body (`Frame`):
//! with one arm, with none, on wheels, on its belly, or with a pair of hands that were made for girders.
//!
//! A job once begun is theirs (`Live::chore`). Whoever speaks to them, whatever goes off outside, wherever they are called
//! away to, it is still there afterwards; and whether they go on with it, begin it again, or stand there and cannot think
//! what it was, is a matter of who they are (`where_was_i`). They are more easily drawn off than people are, and look
//! round whenever the door goes.
//!
//! Looking for something to do costs a good deal more than doing it. So it is done once, when the last job is over, and by
//! no more than two of them in any one step (`Stage::tasks`). Out of sight nobody looks for anything: there the hours are
//! reckoned by the same table (`duty::Society::shift`).

use super::duty::{Says, Slots};
use super::estate::Place;
use super::item::{goods, What, CELL, CLOTH, COIN, FEATHER, PAPER_SHEET};
use super::live::*;
use super::mind::Goal;
use super::person::{Id, Role, PLAYER};
use super::sense::{labour_act, tool_for};
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::servo::Make;
use crate::anim::Stance;
use crate::civ::town::{SpotKind, Town, ROAD, WILD};
use crate::droid::code::Cast;
use crate::droid::{Class, Gear, Go, Seat};
use crate::rng::{hash01, Rng};
use crate::world::block::{self, *};
use crate::world::chunk::Reader;
use crate::world::props::{p, Prop, Use, AWAY, CLEAN};
use glam::Vec3;

// ---------------------------------------------------------------------------------------- the table

/// Somebody of whom something is wanted, or to whom something is owed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// sits there with nothing before them
    Thirsty,
    /// lies on a ward, or ought to
    Poorly,
    /// has stopped, for want of anything to run on
    Dark,
    /// on their way home at night by themselves
    Lone,
    /// has just come in
    Comer,
    /// goes nowhere by itself, and can be got at: a head on a shelf, somebody on a plinth with a ticket on, somebody who has stopped
    Still,
    /// the same, awake, and however far up that is: in a lamp, over a door
    Aloft,
    /// is small, and awake, and has nobody to talk to
    Small,
}
impl Who {
    /// How near one comes to them for it. (One has a look at somebody from where one is, and not down their collar.)
    fn arm(self) -> f32 {
        match self { Who::Comer => 3.4, Who::Still => 0.6, Who::Aloft => 1.5, Who::Small => 1.3, _ => 0.95 }
    }
}
/// Where a job is done, or what there has to be for it.
#[derive(Clone, Copy)]
pub enum At {
    /// something that stands, lies or hangs there
    Thing(fn(&Prop) -> bool),
    /// the bench, the desk, the counter that is theirs
    Bench,
    /// a bit of the floor
    Floor,
    /// a window, on this side of it
    Pane,
    One(Who),
    /// something that somebody has dropped
    Dropped,
    /// beside the front door
    Door,
    /// one corner of the house after another, on the outside
    Corner,
    /// where the road meets the pavement
    Kerb,
    /// wherever it is standing
    Here,
}
/// What is in the hand meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Nothing,
    /// the thing itself, off the table it was on
    It,
    /// something brought along for it
    A(u16),
    /// whatever goes with what the hands are doing at the bench
    Tool,
    /// something out of the stock of the house
    Ware,
}
/// What is different afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Nothing,
    /// it is where it belongs, until somebody has it out again
    Shelved,
    /// it was empty, and now it is clean
    Washed,
    /// it burns
    Lit,
    /// whoever goes through it next will find nothing in it
    Emptied,
    /// somebody has had something to drink, and a face to look at
    Served,
    Nursed,
    Woken,
    /// somebody has company as far as their door
    Home,
    /// it is in the bag, or whatever there is instead of one
    Kept,
    /// there is more on the heap at the building site
    Heaped,
    /// somebody has had their face wiped, who could not have done it
    Wiped,
    /// and somebody has been asked how the night is going
    Greeted,
    /// it was a good one, and it was about a bear
    Told,
    /// whoever runs the thing has done what one came to it for (`doing`)
    Asked,
}
/// When there is any call for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Any,
    Day,
    Night,
    /// eleven, and four
    Tea,
    /// the likelier the longer nobody has come in
    Quiet,
}
/// Under a roof, or under the lamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    In,
    Street,
    Both,
}

/// One kind of small job.
pub struct Row {
    /// what it is doing, as whoever sees it would put it: "putting a book back"
    pub name: &'static str,
    /// whose work it is, and how much of their day it takes up against the others
    pub of: &'static [(Role, f32)],
    pub at: At,
    /// and where it goes from there, if it goes anywhere
    pub to: Option<At>,
    pub hold: Hold,
    /// what is done there, and what at the other end
    pub act: Act,
    pub then: Act,
    pub secs: (f32, f32),
    /// how many of them one after another
    pub times: (u8, u8),
    /// how many hands it takes; how clever they have to be, and how strong
    pub hands: u8,
    pub deft: f32,
    pub lift: f32,
    /// whoever was drawn for such work does it without
    pub bare: bool,
    /// only for whoever has no hands at all
    pub none: bool,
    /// only for whoever goes about on something under a skirt, or a hand's breadth off the ground
    pub low: bool,
    /// down on one's knees
    pub kneel: bool,
    pub when: When,
    pub out: Out,
    pub end: End,
    /// what one of them is worth to whoever does it, besides having been of use: there are jobs that are nearly a rest
    pub good: &'static [(&'static str, f32)],
    /// what one hears of it
    pub sound: &'static str,
}
const ROW: Row = Row {
    name: "", of: &[], at: At::Here, to: None, hold: Hold::Nothing, act: Act::None, then: Act::Place, secs: (4.0, 8.0), times: (1, 1), hands: 1, deft: 0.0, lift: 0.0, bare: false, none: false, low: false, kneel: false, when: When::Any,
    out: Out::In, end: End::Nothing, good: &[], sound: "",
};

fn tagged(q: &Prop, v: &[&str]) -> bool {
    q.def().tags.iter().any(|t| v.contains(t))
}
/// A book that is not where it belongs.
pub fn loose_book(q: &Prop) -> bool {
    q.def().carry && matches!(q.def().what, Use::Read(v) if v >= 0.35) && q.owner != PLAYER
}
pub fn bookcase(q: &Prop) -> bool {
    tagged(q, &["books"])
}
fn dusty(q: &Prop) -> bool {
    !q.def().carry && tagged(q, &["books", "shelf", "goods", "store", "statue", "bust", "curio", "globe", "wall", "holywall", "mirror", "tallclock", "music", "files", "underglass", "wallshelf", "cakes"])
}
fn table(q: &Prop) -> bool {
    matches!(q.def().what, Use::Table)
}
/// A cup with nothing in it but the dregs, or a plate somebody has done with.
pub fn spent(q: &Prop) -> bool {
    q.owner != PLAYER && q.def().carry && match q.def().what { Use::Drink(..) | Use::Eat(_) => q.fill == 0.0, Use::Dish => (0.0..0.5).contains(&q.fill), _ => false }
}
fn basin(q: &Prop) -> bool {
    matches!(q.def().what, Use::Wash(v) if v < 1.0) && !q.def().carry && !tagged(q, &["bath", "shower"])
}
fn urn(q: &Prop) -> bool {
    tagged(q, &["brewer", "cask", "brew", "stove", "cooler"]) || q.kind == p::KETTLE || q.kind == p::TEAPOT
}
fn green(q: &Prop) -> bool {
    tagged(q, &["plant", "bloom"])
}
/// One that is out, and that a hand gets to.
fn lamp(q: &Prop) -> bool {
    crate::world::berths::make_of(q.kind).is_none() && matches!(q.def().what, Use::Light) && (0.0..=0.5).contains(&q.fill) && !tagged(q, &["hang", "street", "sign", "shopsign", "grand", "cluster"])
}
fn candle(q: &Prop) -> bool {
    tagged(q, &["votive", "holyhang"]) && matches!(q.def().what, Use::Light)
}
fn bed(q: &Prop) -> bool {
    matches!(q.def().what, Use::Sleep(_)) && !q.def().carry
}
fn files(q: &Prop) -> bool {
    tagged(q, &["files", "bookstand", "ledger"])
}
fn stores(q: &Prop) -> bool {
    !q.def().carry && tagged(q, &["stores", "supplies", "cask", "cold", "cupboard"])
}
fn shelf(q: &Prop) -> bool {
    tagged(q, &["goods", "cakes", "wallshelf", "shelf"]) || q.kind == p::DISPLAY_CASE
}
fn crate_(q: &Prop) -> bool {
    matches!(q.kind, p::CRATE_S | p::BARREL | p::SACK | p::WOOL_BALE | p::PART_BIN | p::TEA_CHEST | p::LOG_PILE)
}
fn bin(q: &Prop) -> bool {
    matches!(q.def().what, Use::Bin) && tagged(q, &["bin", "litter"])
}
fn grave(q: &Prop) -> bool {
    q.kind == p::TOMBSTONE
}
fn game(q: &Prop) -> bool {
    matches!(q.kind, p::SLOTS | p::POOL_TABLE | p::FORTUNE_BOX) || matches!(q.def().what, Use::Play(_)) && !q.def().carry
}
/// Somebody is in it who knows where everything is written down; who has the money; and who hangs on wires that somebody has to see to.
fn reckoner(q: &Prop) -> bool {
    q.kind == p::HEAD_CRADLE
}
fn manned_till(q: &Prop) -> bool {
    q.kind == p::HEAD_TILL
}
fn wired(q: &Prop) -> bool {
    matches!(q.kind, p::HEAD_LAMP | p::HEAD_SIGNAL | p::HEAD_KIOSK)
}
/// One that has to be wound, or looks as if it had.
fn clock(q: &Prop) -> bool {
    matches!(q.def().what, Use::Tell(crate::world::props::Fact::Hour)) && tagged(q, &["clock", "tallclock", "topclock"]) && !q.def().carry
}

use Role::{Apothecary, Baker, Banker, Barber, Barista, Barkeep, Beekeeper, Brewer, Builder, Butcher, Captain, Caretaker, Carpenter, Chandler, Clerk, Cook, Courier, Dairy, Dealer, Engineer, Firefighter, Gardener, Glazier, Gravedigger, Guard, Hunter, Jeweller, Judge, Keeper, Labourer, Librarian, Mason, Mechanic, Medic, Miller, Miner, Monk, Nurse, Painter, Porter, Potter, Priest, Printer, Reporter, Sailor, Scholar, Scientist, Scribe, Servant, Shipwright, Smith, Soldier, Tailor, Tanner, Teacher, Trader, Waiter, Weaver, Woodcutter};
/// Whatever there is to do. The first that fits is not the one that is done: they are weighed, by whose work it is, by how
/// near it is and by what was done last.
pub static ROWS: &[Row] = &[
    // ---- among books
    Row { name: "putting a book back", of: &[(Librarian, 3.2), (Scholar, 1.4), (Scribe, 1.4), (Teacher, 0.6), (Keeper, 0.5), (Servant, 0.5), (Caretaker, 0.3)], at: At::Thing(loose_book), to: Some(At::Thing(bookcase)), hold: Hold::It, act: Act::PickUp, then: Act::Shelve, secs: (3.2, 3.2), deft: 0.25, bare: true, end: End::Shelved, sound: "knock", ..ROW },
    Row { name: "putting a shelf in order", of: &[(Librarian, 2.0), (Scribe, 0.7), (Scholar, 0.5), (Keeper, 0.2)], at: At::Thing(bookcase), to: Some(At::Thing(bookcase)), hold: Hold::A(goods(p::BOOK)), act: Act::PickUp, then: Act::Shelve, secs: (3.2, 3.2), times: (1, 3), deft: 0.3, sound: "knock", ..ROW },
    Row { name: "saying where it goes", of: &[(Librarian, 3.0), (Scribe, 1.6), (Scholar, 1.4), (Servant, 0.5), (Clerk, 0.5)], at: At::Thing(loose_book), act: Act::None, secs: (4.0, 8.0), hands: 0, none: true, ..ROW },
    Row { name: "reading a page of it", of: &[(Librarian, 0.8), (Scholar, 1.6), (Scribe, 0.6), (Teacher, 0.6), (Servant, 0.25), (Keeper, 0.2), (Monk, 0.5), (Clerk, 0.15)], at: At::Thing(bookcase), hold: Hold::A(goods(p::BOOK)), act: Act::Read, secs: (12.0, 28.0), deft: 0.25, when: When::Quiet, good: &[("fun", 0.030), ("comfort", 0.010)], sound: "page", ..ROW },
    // ---- with a cloth
    Row { name: "dusting", of: &[(Servant, 1.6), (Librarian, 0.9), (Caretaker, 0.9), (Keeper, 0.6), (Clerk, 0.3), (Barista, 0.3), (Nurse, 0.3), (Monk, 0.8), (Priest, 0.4), (Jeweller, 0.6), (Waiter, 0.3)], at: At::Thing(dusty), hold: Hold::A(FEATHER), act: Act::Dust, secs: (4.0, 9.0), times: (1, 3), sound: "cloth", ..ROW },
    Row { name: "wiping the counter down", of: &[(Keeper, 1.3), (Barkeep, 1.6), (Barista, 1.4), (Waiter, 0.7), (Clerk, 0.4), (Baker, 0.8), (Cook, 0.7), (Apothecary, 0.8), (Librarian, 0.3), (Dealer, 0.5), (Butcher, 0.9), (Banker, 0.3), (Scientist, 0.6), (Medic, 0.4), (Barber, 0.6), (Dairy, 0.7)], at: At::Bench, hold: Hold::A(CLOTH), act: Act::Scrub, secs: (4.0, 8.0), sound: "cloth", ..ROW },
    Row { name: "wiping a table", of: &[(Waiter, 1.6), (Servant, 1.2), (Barista, 1.0), (Caretaker, 0.5), (Nurse, 0.3), (Cook, 0.4), (Barkeep, 0.7), (Librarian, 0.2), (Dealer, 0.6)], at: At::Thing(table), hold: Hold::A(CLOTH), act: Act::Scrub, secs: (4.0, 7.0), sound: "cloth", ..ROW },
    Row { name: "cleaning a window", of: &[(Caretaker, 1.2), (Servant, 0.8), (Glazier, 2.0), (Painter, 0.8), (Keeper, 0.25)], at: At::Pane, hold: Hold::A(CLOTH), act: Act::Scrub, secs: (6.0, 11.0), times: (1, 3), when: When::Day, sound: "cloth", ..ROW },
    // ---- cups, and what goes into them
    Row { name: "clearing away", of: &[(Waiter, 2.6), (Servant, 1.9), (Barista, 1.7), (Barkeep, 1.3), (Nurse, 0.5), (Cook, 0.7), (Caretaker, 0.4), (Dealer, 0.4)], at: At::Thing(spent), to: Some(At::Thing(basin)), hold: Hold::It, act: Act::PickUp, then: Act::Scrub, secs: (3.0, 6.0), end: End::Washed, sound: "rattle", ..ROW },
    Row { name: "taking the tray round", of: &[(Waiter, 2.2), (Barista, 1.2), (Barkeep, 0.8), (Servant, 0.7), (Nurse, 0.5)], at: At::Thing(urn), to: Some(At::One(Who::Thirsty)), hold: Hold::A(goods(p::TEACUP)), act: Act::Pour, then: Act::Serve, secs: (2.6, 2.6), hands: 1, bare: true, when: When::Tea, end: End::Served, sound: "pour", ..ROW },
    // ---- what grows, and what burns
    Row { name: "watering", of: &[(Gardener, 3.0), (Servant, 0.8), (Caretaker, 0.5), (Librarian, 0.25), (Keeper, 0.3), (Nurse, 0.2), (Clerk, 0.15)], at: At::Thing(green), hold: Hold::A(goods(p::WATERING_CAN)), act: Act::Water, secs: (4.0, 7.0), times: (1, 4), bare: true, out: Out::Both, sound: "pour", ..ROW },
    Row { name: "seeing to a lamp", of: &[(Caretaker, 0.7), (Servant, 0.5), (Librarian, 0.2), (Gravedigger, 0.4), (Waiter, 0.2), (Barkeep, 0.2)], at: At::Thing(lamp), act: Act::Open, secs: (2.0, 3.5), when: When::Night, end: End::Lit, sound: "click", ..ROW },
    Row { name: "seeing to the candles", of: &[(Monk, 3.0), (Priest, 2.0), (Caretaker, 0.5), (Gravedigger, 0.8)], at: At::Thing(candle), act: Act::Open, secs: (2.4, 4.5), times: (1, 4), bare: true, out: Out::Both, end: End::Lit, sound: "match", ..ROW },
    Row { name: "seeing to a grave", of: &[(Gravedigger, 3.0), (Gardener, 0.8), (Caretaker, 0.8), (Monk, 0.6), (Priest, 0.3)], at: At::Thing(grave), hold: Hold::A(CLOTH), act: Act::Scrub, secs: (6.0, 12.0), kneel: true, out: Out::Both, sound: "cloth", ..ROW },
    // ---- the floor
    Row { name: "sweeping", of: &[(Caretaker, 2.0), (Servant, 1.4), (Waiter, 0.6), (Keeper, 0.5), (Baker, 0.5), (Labourer, 0.7), (Porter, 0.6), (Barkeep, 0.4), (Gravedigger, 0.5), (Cook, 0.4), (Mechanic, 0.4), (Butcher, 0.5), (Monk, 0.6), (Librarian, 0.15), (Firefighter, 0.8), (Miner, 0.4), (Woodcutter, 0.6), (Carpenter, 0.6), (Smith, 0.4), (Tailor, 0.4), (Weaver, 0.4), (Potter, 0.5), (Mason, 0.5), (Tanner, 0.4), (Miller, 0.6), (Barber, 0.9), (Shipwright, 0.5), (Dairy, 0.5), (Sailor, 0.7), (Printer, 0.4), (Beekeeper, 0.4), (Brewer, 0.5), (Chandler, 0.4), (Glazier, 0.4)], at: At::Floor, hold: Hold::A(goods(p::BROOM)), act: Act::Sweep, secs: (4.0, 8.0), times: (2, 5), sound: "sweep", ..ROW },
    Row { name: "scrubbing the floor", of: &[(Caretaker, 0.9), (Servant, 0.9), (Nurse, 0.5), (Waiter, 0.3), (Butcher, 0.8), (Cook, 0.3)], at: At::Floor, hold: Hold::A(CLOTH), act: Act::Scrub, secs: (6.0, 10.0), times: (1, 3), kneel: true, sound: "cloth", ..ROW },
    Row { name: "going over the floor", of: &[(Servant, 3.0), (Caretaker, 2.6), (Waiter, 1.0), (Labourer, 1.2), (Porter, 0.5), (Nurse, 0.5)], at: At::Floor, act: Act::None, secs: (0.4, 1.6), times: (5, 12), hands: 0, low: true, sound: "servo", ..ROW },
    // ---- beds
    Row { name: "making a bed", of: &[(Nurse, 1.5), (Servant, 1.0), (Porter, 0.3), (Caretaker, 0.2)], at: At::Thing(bed), act: Act::Scrub, secs: (5.0, 9.0), sound: "cloth", ..ROW },
    Row { name: "seeing to a patient", of: &[(Nurse, 3.6), (Medic, 3.2), (Apothecary, 0.8), (Servant, 0.4), (Monk, 0.3)], at: At::One(Who::Poorly), act: Act::Sew, secs: (5.0, 9.0), bare: true, end: End::Nursed, ..ROW },
    // ---- papers
    Row { name: "filling something in", of: &[(Clerk, 3.0), (Scribe, 2.6), (Librarian, 1.1), (Banker, 3.0), (Scholar, 2.0), (Judge, 2.0), (Reporter, 2.0), (Keeper, 0.5), (Teacher, 0.5), (Nurse, 0.2), (Captain, 0.6), (Scientist, 1.6), (Medic, 0.6), (Engineer, 0.5)], at: At::Bench, act: Act::Write, secs: (8.0, 18.0), deft: 0.3, sound: "scribble", ..ROW },
    Row { name: "fetching a file", of: &[(Clerk, 1.6), (Scribe, 1.2), (Banker, 0.8), (Librarian, 0.3), (Judge, 0.5), (Reporter, 0.5), (Scientist, 0.6), (Medic, 0.4)], at: At::Thing(files), to: Some(At::Bench), hold: Hold::A(PAPER_SHEET), act: Act::Open, then: Act::Place, secs: (1.4, 1.4), sound: "drawer", ..ROW },
    // ---- goods
    Row { name: "filling the shelves", of: &[(Keeper, 2.2), (Porter, 0.7), (Apothecary, 1.0), (Labourer, 0.3), (Baker, 0.7), (Trader, 1.0), (Jeweller, 0.6), (Barkeep, 0.4)], at: At::Thing(stores), to: Some(At::Thing(shelf)), hold: Hold::Ware, act: Act::PickUp, then: Act::Shelve, secs: (3.2, 3.2), times: (1, 3), sound: "knock", ..ROW },
    Row { name: "shifting crates", of: &[(Porter, 3.0), (Labourer, 3.0), (Builder, 1.4), (Miner, 2.0), (Courier, 0.8), (Shipwright, 1.0), (Sailor, 1.2), (Soldier, 0.4), (Mechanic, 0.3), (Trader, 0.8), (Woodcutter, 1.2), (Mason, 0.6), (Miller, 0.6), (Brewer, 0.4)], at: At::Thing(crate_), to: Some(At::Thing(crate_)), hold: Hold::It, act: Act::PickUp, then: Act::Place, secs: (1.4, 1.4), times: (1, 4), hands: 2, lift: 0.55, bare: true, out: Out::Both, end: End::Heaped, sound: "wood", ..ROW },
    Row { name: "at the bench", of: &[(Mechanic, 3.0), (Engineer, 3.0), (Cook, 3.0), (Baker, 3.0), (Smith, 3.2), (Carpenter, 3.0), (Tailor, 3.0), (Weaver, 3.0), (Potter, 3.0), (Butcher, 2.6), (Barber, 3.0), (Scientist, 3.0), (Labourer, 1.8), (Jeweller, 2.6), (Printer, 3.0), (Brewer, 3.0), (Dairy, 3.0), (Chandler, 3.0), (Glazier, 1.4), (Miller, 3.0), (Tanner, 3.0), (Medic, 1.0), (Barista, 1.4), (Barkeep, 1.0), (Shipwright, 2.6), (Apothecary, 1.6), (Painter, 2.6), (Mason, 3.0), (Beekeeper, 3.0), (Woodcutter, 3.0), (Miner, 0.8)], at: At::Bench, hold: Hold::Tool, act: Act::Operate, secs: (9.0, 24.0), ..ROW },
    Row { name: "laying the tools out", of: &[(Mechanic, 0.8), (Engineer, 0.8), (Smith, 0.6), (Carpenter, 0.8), (Mason, 0.6), (Shipwright, 0.6), (Woodcutter, 0.6), (Glazier, 0.6), (Printer, 0.6), (Tailor, 0.7), (Weaver, 0.4), (Potter, 0.4), (Jeweller, 0.9), (Barber, 0.8), (Tanner, 0.5), (Scientist, 0.8), (Medic, 0.8), (Miner, 0.5), (Painter, 0.7), (Beekeeper, 0.6), (Chandler, 0.5), (Butcher, 0.6), (Cook, 0.4), (Firefighter, 0.8)], at: At::Bench, hold: Hold::Tool, act: Act::Place, secs: (3.0, 5.0), times: (2, 4), deft: 0.2, sound: "knock", ..ROW },
    Row { name: "counting what is in the till", of: &[(Keeper, 0.7), (Dealer, 0.9), (Banker, 1.6), (Barkeep, 0.5), (Barista, 0.4), (Baker, 0.3), (Butcher, 0.3), (Apothecary, 0.3), (Trader, 0.5), (Waiter, 0.2)], at: At::Bench, hold: Hold::A(COIN), act: Act::Operate, secs: (5.0, 11.0), deft: 0.3, sound: "coin", ..ROW },
    Row { name: "emptying a bin", of: &[(Caretaker, 1.5), (Servant, 0.6), (Labourer, 0.6), (Porter, 0.3), (Waiter, 0.3), (Nurse, 0.2)], at: At::Thing(bin), hold: Hold::A(goods(p::BUCKET)), act: Act::Gather, secs: (4.0, 6.0), bare: true, out: Out::Both, end: End::Emptied, sound: "rattle", ..ROW },
    Row { name: "dealing", of: &[(Dealer, 3.6)], at: At::Thing(game), act: Act::Operate, secs: (8.0, 16.0), bare: true, sound: "rattle", ..ROW },
    Row { name: "winding the clock", of: &[(Servant, 0.25), (Caretaker, 0.3), (Librarian, 0.25), (Keeper, 0.2), (Clerk, 0.2), (Monk, 0.2), (Waiter, 0.1)], at: At::Thing(clock), act: Act::Operate, secs: (4.0, 6.5), deft: 0.25, sound: "tick", ..ROW },
    // ---- the door, and whoever comes in at it
    Row { name: "minding the door", of: &[(Guard, 3.0), (Captain, 2.0), (Soldier, 2.2), (Porter, 0.8), (Servant, 0.3), (Caretaker, 0.25), (Firefighter, 1.0), (Hunter, 2.0)], at: At::Door, act: Act::None, secs: (16.0, 42.0), hands: 0, ..ROW },
    Row { name: "going round the house", of: &[(Guard, 1.6), (Soldier, 1.6), (Captain, 0.8), (Caretaker, 0.3), (Hunter, 1.2), (Firefighter, 0.4)], at: At::Corner, act: Act::LookAround, secs: (2.0, 4.0), times: (3, 5), hands: 0, ..ROW },
    Row { name: "having a look at somebody", of: &[(Guard, 2.4), (Soldier, 1.6), (Captain, 1.0), (Reporter, 2.0), (Hunter, 1.0), (Dealer, 0.8)], at: At::One(Who::Comer), act: Act::Scan, secs: (4.8, 4.8), hands: 0, ..ROW },
    // ---- those who cannot get up, and those who are not supposed to be up
    Row { name: "wiping somebody's face", of: &[(Nurse, 1.4), (Servant, 1.0), (Caretaker, 1.0), (Mechanic, 0.9), (Librarian, 0.6), (Keeper, 0.5), (Clerk, 0.3), (Waiter, 0.3), (Porter, 0.25), (Gardener, 0.3), (Monk, 0.6)], at: At::One(Who::Still), hold: Hold::A(CLOTH), act: Act::Dust, secs: (5.0, 9.0), bare: true, out: Out::Both, end: End::Wiped, good: &[("company", 0.030)], sound: "cloth", ..ROW },
    Row { name: "having a word with somebody", of: &[(Caretaker, 1.3), (Guard, 1.0), (Porter, 0.8), (Courier, 0.8), (Labourer, 0.6), (Librarian, 0.5), (Keeper, 0.4), (Nurse, 0.8), (Servant, 0.5), (Miner, 0.4), (Clerk, 0.3), (Mechanic, 0.4), (Gardener, 0.6), (Firefighter, 0.4)], at: At::One(Who::Aloft), act: Act::None, secs: (6.0, 10.0), hands: 0, when: When::Night, out: Out::Both, end: End::Greeted, good: &[("company", 0.050)], ..ROW },
    Row { name: "telling a story", of: &[(Servant, 1.2), (Nurse, 0.8), (Librarian, 0.9), (Monk, 0.3), (Caretaker, 0.1)], at: At::One(Who::Small), hold: Hold::A(goods(p::BOOK)), act: Act::Read, secs: (14.0, 30.0), hands: 0, end: End::Told, good: &[("company", 0.080), ("fun", 0.040), ("purpose", 0.030)], sound: "page", ..ROW },
    Row { name: "standing at the window", of: &[(Librarian, 0.5), (Servant, 0.5), (Nurse, 0.5), (Clerk, 0.35), (Keeper, 0.35), (Waiter, 0.3), (Barista, 0.3), (Caretaker, 0.2), (Apothecary, 0.3), (Scientist, 0.3), (Scribe, 0.4), (Dealer, 0.2), (Tailor, 0.3)], at: At::Pane, act: Act::None, secs: (16.0, 44.0), hands: 0, when: When::Quiet, good: &[("comfort", 0.015)], ..ROW },
    // ---- the street
    Row { name: "going along the gutter", of: &[(Caretaker, 4.0), (Labourer, 4.0), (Servant, 3.0), (Miner, 3.0), (Engineer, 1.0), (Mechanic, 1.0), (Gardener, 1.5), (Porter, 1.0), (Guard, 0.6), (Courier, 0.8)], at: At::Kerb, hold: Hold::A(goods(p::BROOM)), act: Act::Sweep, secs: (0.8, 2.6), times: (6, 14), hands: 0, out: Out::Street, sound: "sweep", ..ROW },
    Row { name: "picking up what is lying there", of: &[(Caretaker, 6.0), (Labourer, 3.0), (Servant, 4.0), (Miner, 2.0), (Porter, 1.0), (Waiter, 0.6)], at: At::Dropped, act: Act::PickUp, secs: (1.4, 1.4), hands: 0, out: Out::Both, end: End::Kept, ..ROW },
    Row { name: "seeing somebody home", of: &[(Guard, 2.4), (Caretaker, 2.4), (Porter, 2.0), (Courier, 2.0), (Soldier, 1.0)], at: At::One(Who::Lone), act: Act::None, secs: (0.6, 0.6), hands: 0, when: When::Night, out: Out::Street, end: End::Home, ..ROW },
    Row { name: "putting the lead in for somebody", of: &[(Mechanic, 6.0), (Engineer, 6.0), (Caretaker, 5.0), (Servant, 4.0), (Nurse, 4.0), (Librarian, 3.0), (Keeper, 2.0), (Porter, 3.0), (Labourer, 3.0), (Clerk, 2.0), (Waiter, 2.5), (Guard, 2.0), (Gardener, 3.0)], at: At::One(Who::Dark), act: Act::PlugIn, secs: (3.0, 3.0), out: Out::Both, end: End::Woken, sound: "click", ..ROW },
    // ---- whoever is in the till, the terminal, the lamp
    Row { name: "asking the terminal", of: &[(Clerk, 2.0), (Librarian, 1.4), (Banker, 1.6), (Scribe, 1.2), (Scientist, 0.8), (Reporter, 0.8), (Guard, 0.5), (Judge, 0.4)], at: At::Thing(reckoner), act: Act::Operate, secs: (8.0, 13.0), hands: 0, end: End::Asked, good: &[("company", 0.020)], ..ROW },
    Row { name: "cashing up", of: &[(Keeper, 0.8), (Barkeep, 0.6), (Dealer, 0.6), (Barista, 0.4), (Trader, 0.5), (Baker, 0.3), (Butcher, 0.3)], at: At::Thing(manned_till), act: Act::Operate, secs: (9.0, 10.0), deft: 0.2, when: When::Night, end: End::Asked, ..ROW },
    Row { name: "seeing to the wires", of: &[(Mechanic, 1.4), (Engineer, 1.0), (Caretaker, 0.5)], at: At::Thing(wired), act: Act::Sew, secs: (9.0, 11.0), deft: 0.35, when: When::Day, out: Out::Street, end: End::Asked, good: &[("company", 0.020)], ..ROW },
    // ---- and nothing at all
    Row { name: "standing there", of: &[], at: At::Here, act: Act::None, secs: (7.0, 20.0), hands: 0, when: When::Quiet, out: Out::Both, ..ROW },
];
/// The last line of it, which is everybody's.
pub const IDLE: u8 = (ROWS.len() - 1) as u8;

/// Which line of the table that is.
pub fn row(name: &str) -> u8 {
    ROWS.iter().position(|r| r.name == name).unwrap_or(IDLE as usize) as u8
}

impl Row {
    /// How much of such a one's day.
    pub fn weight(&self, role: Role) -> f32 {
        if self.of.is_empty() { return 0.35 }
        self.of.iter().find(|r| r.0 == role).map_or(0.0, |r| r.1)
    }
    /// Can it be done at all, with what there is?
    pub fn suits(&self, f: &Frame) -> bool {
        let hands = f.hands >= self.hands || f.hands == 1 && self.hands == 2 && f.lift > 1.6 || self.bare && f.built && !self.none;
        hands && (!self.none || f.hands == 0) && (!self.low || f.low) && (f.hands == 0 || f.deft >= self.deft * 0.6) && (f.lift >= self.lift || self.bare && f.built)
    }
    /// Is it nothing at all, only somewhere in particular?
    pub fn vacant(&self) -> bool {
        self.when == When::Quiet && self.act == Act::None
    }
    /// How long it takes by the clock, all told, one after another and there and back.
    pub fn takes(&self) -> f32 {
        let n = (self.times.0 + self.times.1) as f32 * 0.5;
        n * ((self.secs.0 + self.secs.1) * 0.5 + 3.0 + if self.to.is_some() { 5.5 } else { 0.0 })
    }
    /// Is there any call for it at such an hour? 0 none .. 1 as at any other, and more.
    pub fn at_hour(&self, hour: f32) -> f32 {
        let night = !(6.0..20.5).contains(&hour);
        match self.when {
            When::Any => 1.0,
            When::Day => if night { 0.1 } else { 1.0 },
            When::Night => if night { 1.4 } else { 0.12 },
            When::Tea => if (10.5..11.6).contains(&hour) || (15.6..17.0).contains(&hour) { 2.6 } else if night { 0.45 } else { 0.8 },
            When::Quiet => if night { 2.4 } else { 1.0 },
        }
    }
}

// ---------------------------------------------------------------------------------------- the body that has to do it

/// What a body is good for just now, as a small job asks it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub class: Class,
    /// (paws are not hands)
    pub hands: u8,
    /// into which of them things go: 0 the left, 1 the right
    pub main: usize,
    pub deft: f32,
    /// how likely the hand that things go into is to come down harder than it was meant to (`Droid::clumsy`)
    pub clumsy: f32,
    pub lift: f32,
    /// how high off the floor they reach, metres
    pub up: f32,
    pub low: bool,
    pub stairs: bool,
    /// the body, or the head on it, was drawn for this line of work
    pub built: bool,
    pub down: bool,
}
impl Frame {
    pub fn of(q: &super::person::Person) -> Option<Frame> {
        let d = q.droid.as_ref()?;
        let (able, go, gear) = (d.able(), d.go(), d.gear());
        // (what is on the end of a mule's leg is a foot)
        let hands = if gear == Gear::Paws { (able.deft > 0.45) as u8 } else { able.hands };
        let right = d.limb(Seat::ArmR).is_some_and(|l| !l.broken());
        let down = go == Go::Drag;
        let tall = d.tall();
        Some(Frame {
            class: d.class(),
            hands,
            main: right as usize,
            deft: able.deft,
            clumsy: d.clumsy(if right { Seat::ArmR } else { Seat::ArmL }),
            lift: able.lift,
            up: if hands == 0 { 0.0 } else if down { 0.95 } else { tall * 1.12 },
            low: gear == Gear::Skirt || gear.rolls() && hands == 0 && tall < 1.15,
            stairs: able.stairs,
            // (a pair of hands that is not there any more was what it was drawn with)
            built: d.torso.is_some_and(|t| t.model().jobs.contains(&q.role)) && (hands > 0 || d.does_without()) || d.model().jobs.contains(&q.role) && hands > 0,
            down,
        })
    }
    /// How quickly the hands get through anything, against an ordinary pair's 1.
    pub fn pace(&self) -> f32 {
        (0.62 + 0.42 * self.deft.min(1.3)).clamp(0.5, 1.2) * if self.hands == 1 { 0.78 } else { 1.0 }
    }
    /// How likely something thin is to come to grief in them.
    pub fn breaks(&self) -> f32 {
        if self.hands == 0 { 0.0 } else { ((0.62 - self.deft) * 0.5 + (self.lift - 2.5).max(0.0) * 0.02).max(0.34 * self.clumsy - 0.05).clamp(0.0, 0.4) }
    }
}

// ---------------------------------------------------------------------------------------- one of them, begun

/// A small job, from where it is to where it goes. It is kept as long as whoever has it has it in mind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chore {
    pub row: u8,
    /// 0 on the way to it, 1 at it, 2 on the way with it, 3 at the other end; 4 that was one of them, and now for another
    pub leg: u8,
    /// seconds at that, and when it was last at it
    pub t: f32,
    pub seen: f32,
    pub secs: f32,
    /// where one stands for it, how near that has to be, and where the hands go
    pub from: Vec3,
    pub ok: f32,
    pub at: Vec3,
    /// and the same at the other end
    pub to: Vec3,
    pub on: Vec3,
    /// the thing, by the number it goes by; or somebody; or something lying about
    pub id: u32,
    pub kind: u16,
    /// and what it goes to
    pub end: u32,
    pub item: u16,
    pub act: Act,
    /// how many more, one after another
    pub left: u8,
    /// how often it has been begun
    pub begun: u8,
    /// where the house is, if it is in one
    pub lot: Option<Place>,
}
/// What is on its mind besides the thing in its hands.
#[derive(Clone, Debug, Default)]
pub struct Tend {
    /// when they last told one of them to hold still for a hand on its neck (`tells_it`)
    pub neck: f32,
    /// not worth looking for anything to do before then
    pub next: f32,
    /// how many more ways may be looked for, this time of looking
    pub tries: u8,
    /// until when it is looking at something else, and when that may next happen
    pub look: f32,
    pub glance: f32,
    /// what it did last, and before that
    pub last: [u8; 4],
    /// whom it has seen to, and when
    pub seen_to: Vec<(Id, f32)>,
    /// what it could not get at
    pub shun: [u32; 4],
    /// whoever stands at the counter, and until when they are the only thing there is
    pub guest: (Id, f32),
    /// when it last said how much it ought to be somewhere else, and how much that was
    pub said: f32,
    pub level: u8,
    /// which corner of the house comes next
    pub corner: u8,
    /// which way along the kerb
    pub way: Vec3,
    /// when it may next be told to do something, or do something about somebody
    pub bid: f32,
    /// there is something coming down the lead; and when it last said that there was not much left
    pub fed: bool,
    pub low: f32,
    /// what it still has to say to somebody, and when: one lets people finish
    pub owes: Option<(f32, Id, Says)>,
    /// what its hands are doing by themselves, with nothing in them, and until when
    pub motion: Option<(Act, f32)>,
    /// it has said that it is back
    pub back: bool,
    /// what it was about when somebody pointed at something, for when that is seen to: coming along, or waiting there
    pub then: super::live::React,
}
impl Tend {
    fn did(&mut self, row: u8) {
        self.last.rotate_right(1);
        self.last[0] = row;
    }
    pub(super) fn avoid(&mut self, id: u32) {
        self.shun.rotate_right(1);
        self.shun[0] = id;
    }
    fn been_to(&self, id: Id, now: f32, secs: f32) -> bool {
        self.seen_to.iter().any(|s| s.0 == id && now - s.1 < secs)
    }
    pub(super) fn sees_to(&mut self, id: Id, now: f32) {
        self.seen_to.retain(|s| now - s.1 < 400.0 && s.0 != id);
        self.seen_to.push((id, now));
    }
}

/// Whose floor it is.
#[derive(Clone, Copy, Debug)]
enum Ground {
    House(Place, [f32; 4]),
    Street(u16),
}
impl Ground {
    fn has(&self, at: Vec3) -> bool {
        match self { Ground::House(_, r) => at.x >= r[0] && at.z >= r[1] && at.x < r[2] && at.z < r[3], Ground::Street(_) => true }
    }
    fn lot(&self) -> Option<Place> {
        match self { Ground::House(l, _) => Some(*l), _ => None }
    }
}
struct Found {
    stand: Vec3,
    hand: Vec3,
    ok: f32,
    id: u32,
    kind: u16,
}

/// Seconds it takes to have something in one's hand.
const TAKES: f32 = 1.25;

impl Stage {
    /// Spend the time a day's work takes: one small job after another, whatever comes between.
    pub(super) fn at_its_work(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        // ---- whoever stands before the counter is why there is one
        if let Some(v) = self.somebody_waits(a, dt) {
            return v;
        }
        // ---- a door, a voice, somebody coming in: the head goes up, and the rest of it stops
        if self.time < a.tend.look {
            a.halt();
            let at = a.focus.at;
            self.face(a, yaw_of(at - a.pos), dt);
            if let Some(j) = &mut a.chore {
                j.seen = self.time;
            }
            return Vec3::ZERO;
        }
        if self.looks_up(a) {
            return Vec3::ZERO;
        }
        if ((self.time * 20.0) as u32).wrapping_add(a.id) % 24 == 0 && self.has_company(a) {
            return Vec3::ZERO;
        }
        let Some(mut j) = a.chore.take().or_else(|| self.another(a)) else {
            self.nothing_to_do(a, dt);
            return Vec3::ZERO;
        };
        if j.seen > 0.0 && self.time - j.seen > 1.5 && !self.where_was_i(a, &mut j) {
            self.lay_down(a);
            return Vec3::ZERO;
        }
        (j.seen, j.t) = (self.time, j.t + dt);
        if j.leg > 3 {
            // one shelf after another. (Looking for it is looking, and there is only so much of that in one step)
            if self.tasks > 0 {
                self.tasks -= 1;
                a.chore = self.one_more(a, &j);
            } else {
                a.chore = Some(j);
            }
            return Vec3::ZERO;
        }
        self.at_it(a, j, dt)
    }

    /// One step of the one job somebody has pointed at. True when it is done, or when there is nothing to be done about it.
    pub(super) fn one_job(&mut self, a: &mut Live, dt: f32) -> (Vec3, bool) {
        let Some(mut j) = a.chore.take().filter(|j| j.leg < 4) else {
            self.lay_down(a);
            a.react = std::mem::take(&mut a.tend.then);
            return (Vec3::ZERO, true);
        };
        if self.time - j.seen > 1.5 && j.leg % 2 == 1 {
            // (somebody has been talking to it meanwhile. It has not forgotten: it was told)
            (j.leg, j.t) = (j.leg - 1, 0.0);
        }
        (j.seen, j.t) = (self.time, j.t + dt);
        let of = |st: &Stage, id: Id| st.soc.tally(id).map_or(0.0, |t| t.of(j.row));
        let was = of(self, a.id);
        let v = self.at_it(a, j, dt);
        if a.chore.is_none() {
            a.hold = [0; 2];
            // (whoever has sent it is told; and so they are if it could not be got at. If there is something to be said about it, that is
            // being said)
            if a.say.is_none() {
                let k = if of(self, a.id) > was { Says::Done } else { Says::Cannot };
                a.tend.owes = Some((self.time + 0.4, PLAYER, k));
            }
            if a.react.is_none() {
                a.react = std::mem::take(&mut a.tend.then);
            }
        }
        (v, a.chore.is_none())
    }
    /// Which line of the table that would be, for a pair of hands like those: what one does about such a thing. (The player's own cup
    /// is a cup like any other; but nobody puts away their book.)
    pub fn job_for(q: &Prop, f: &Frame) -> Option<u8> {
        let any = Prop { owner: if loose_book(&Prop { owner: 0, ..q.clone() }) { q.owner } else { 0 }, ..q.clone() };
        let ok = |r: &Row| !r.none && r.act != Act::Read && matches!(r.at, At::Thing(ok) if ok(&any)) && r.suits(f);
        // (what stands there is seen to where it stands, rather than carried about)
        ROWS.iter().enumerate().filter(|(_, r)| ok(r)).min_by_key(|(i, r)| (r.to.is_some() && !q.def().carry, *i)).map(|(i, _)| i as u8)
    }
    /// The job that is to be done about that thing there, from the beginning; or about that somebody.
    pub(super) fn job_on(&mut self, a: &mut Live, i: u8, at: Vec3, what: Result<&Prop, Id>) -> Option<Chore> {
        let f = Frame::of(self.soc.p(a.id))?;
        let c = (at.x.floor() as i32, at.z.floor() as i32);
        let g = self.soc.land.lot_at(c.0, c.1).map_or(Ground::Street(u16::MAX), |l| Ground::House(l, self.four_walls(l)));
        // (for whoever is told to there are more ways round than for whoever only wonders)
        a.tend.tries = 9;
        let r = &ROWS[i as usize];
        let (x, all) = match what {
            Ok(q) => {
                let one = [Prop { owner: 0, ..q.clone() }];
                (self.find(a, r.at, &g, &f, &one, 0)?, self.about(at, 15.0, 2.8, |o| o.fill > AWAY && o.id != q.id))
            }
            Err(id) => {
                let s = self.shade(id).copied()?;
                (Found { stand: s.pos + (a.pos - s.pos).normalize_or_zero() * 0.6, hand: s.eye, ok: 0.9, id, kind: 0 }, vec![])
            }
        };
        let y = match r.to {
            Some(to) => Some(match self.find(a, to, &g, &f, &all, x.id) {
                Some(y) => y,
                // (no sink: then with a cloth, where it stands)
                None if r.end == End::Washed => Found { stand: x.stand, hand: x.hand, ok: x.ok, id: 0, kind: 0 },
                None => return None,
            }),
            None => None,
        };
        let j = self.begun_with(a, i, x, y, &g, &f)?;
        Some(Chore { left: 1, lot: self.ground_of(a).and_then(|g| g.lot()), ..j })
    }

    /// One step of the job in hand.
    fn at_it(&mut self, a: &mut Live, mut j: Chore, dt: f32) -> Vec3 {
        let r = &ROWS[j.row as usize];
        // (whoever it is about may have got up and gone)
        if let At::One(kind) = if j.leg < 2 || r.to.is_none() { r.at } else { r.to.unwrap_or(r.at) } {
            let who = if j.leg < 2 { j.id } else { j.end };
            let arm = kind.arm();
            match self.shade(who).copied() {
                Some(s) if (s.pos - a.pos).length() < 22.0 => {
                    let d = a.pos - s.pos;
                    let at = s.pos + d.normalize_or_zero() * d.length().min(arm);
                    let hand = if matches!(kind, Who::Still | Who::Aloft) { s.eye - Vec3::Y * 0.03 } else { s.pos + Vec3::Y * if matches!(s.stance, Stance::Lie | Stance::Side | Stance::Down) { 0.6 } else { s.tall * 0.62 } };
                    if j.leg < 2 { (j.from, j.at) = (at, hand) } else { (j.to, j.on) = (at, hand) }
                    if j.leg % 2 == 1 && d.length() > arm + 1.7 {
                        (j.leg, j.t) = (j.leg - 1, 0.0);
                    }
                }
                _ => {
                    self.lay_down(a);
                    return Vec3::ZERO;
                }
            }
        }
        if j.leg % 2 == 0 {
            let (to, ok) = if j.leg == 0 { (j.from, j.ok) } else { (j.to, if r.to.is_some_and(|q| matches!(q, At::One(_))) { 0.6 } else { 0.55 }) };
            a.act = if j.leg == 2 && r.hold == Hold::It && r.hands > 1 && a.hands > 0 { Act::Carry } else { Act::None };
            a.tgt = None;
            if j.leg == 2 {
                self.keep_hold(a, j.item);
            }
            // (whoever has a broom goes slowly along with it. Whatever has the brushes underneath sweeps by going)
            let pace = if matches!(r.at, At::Kerb) && !matches!(a.go, Go::Roll) || r.low { Pace::Stroll } else { Pace::Walk };
            return match self.go(a, to, ok, pace, dt) {
                Reach::Going(v) if j.t < 45.0 => {
                    if r.low && self.time % 2.0 < dt {
                        self.events.push(Event::Sound { name: r.sound, at: a.pos, loud: 0.18 });
                    }
                    a.chore = Some(j);
                    v
                }
                Reach::There => {
                    a.halt();
                    (j.leg, j.t, a.act) = (j.leg + 1, 0.0, Act::None);
                    a.chore = Some(j);
                    Vec3::ZERO
                }
                _ => {
                    // not to be got at. Something else, then
                    a.halt();
                    a.tend.avoid(if j.leg == 0 { j.id } else { j.end });
                    self.lay_down(a);
                    Vec3::ZERO
                }
            };
        }
        // ---- there: the hands
        a.halt();
        let (at, last) = if j.leg == 1 { (j.at, r.to.is_none()) } else { (j.on, true) };
        if j.row == IDLE {
            // whatever its make does with nothing to do, and the time goes by
            self.nothing_to_do(a, dt);
            if j.t < j.secs {
                a.chore = Some(j);
            } else {
                (a.act, a.tgt, a.hold) = (Act::None, None, [0; 2]);
                a.tend.did(IDLE);
                self.soc.did(a.id, IDLE, 1.0);
            }
            return Vec3::ZERO;
        }
        // (whoever has no hands does the same with whatever they have instead)
        let act = if j.leg == 1 { j.act } else if a.hands > 0 { r.then } else { Act::None };
        if !matches!(r.at, At::Here) || j.leg == 3 {
            self.turn(a, yaw_of(at - a.pos), dt);
        }
        if a.act != act || j.t - dt <= 0.0 {
            (a.act, a.tgt, a.rate) = (act, (act != Act::None && !matches!(r.at, At::Here)).then_some(at), 1.0);
        }
        if j.t - dt <= 0.0 {
            if last && r.hold != Hold::It && j.leg == 1 {
                self.keep_hold(a, j.item);
            }
            if !r.sound.is_empty() && (a.pos - self.you.pos).length() < 26.0 {
                self.events.push(Event::Sound { name: r.sound, at, loud: 0.3 });
            }
            // (and whoever is asleep next door has it too: `tread`)
            self.works_by_night(a, r.sound);
            if r.none {
                self.points_out(a, &j);
            }
            self.opens_with(a, &j, r);
        }
        if matches!(j.act, Act::Hammer | Act::Saw | Act::Mine | Act::Dig | Act::Chop | Act::Swing) && j.leg == 1 && a.hands > 0 {
            // (a hammer is a hammer, whoever has hold of it)
            self.clang(a);
        }
        if r.vacant() {
            // (it is the same nothing, with a view)
            self.soc.nothing(a.id, dt * self.soc.pace / 60.0);
        }
        // (down to whoever lies there, as well)
        let down = matches!(r.at, At::One(Who::Still)) && at.y - a.pos.y < 0.75;
        if (r.kneel || down) && last && a.go != Go::Drag {
            a.stance = Stance::Kneel;
        }
        let secs = if last { j.secs } else { TAKES };
        if j.t < secs {
            a.chore = Some(j);
            return Vec3::ZERO;
        }
        // ---- and what comes of it
        (a.act, a.tgt) = (Act::None, None);
        if a.stance == Stance::Kneel {
            a.stance = Stance::Stand;
        }
        if !last {
            if self.takes_it(a, &mut j, r) {
                (j.leg, j.t) = (2, 0.0);
                a.chore = Some(j);
            }
            return Vec3::ZERO;
        }
        self.done_with(a, &j);
        if r.hold == Hold::It {
            // (it is where it goes, and not in anybody's hand)
            a.hold = [0; 2];
        }
        if j.left > 1 {
            a.chore = Some(Chore { leg: 4, t: 0.0, ..j });
            return Vec3::ZERO;
        }
        // (a cloth is wrung out, now and then, by whoever has two hands to do it with)
        if j.item == CLOTH && a.hands > 1 && !matches!(a.plan.front(), Some(Step::See)) && a.rng.chance(0.35) {
            a.plan.push_front(Step::Do { act: Act::Wring, secs: 3.6, at: None });
            a.t = 0.0;
        } else if a.rng.chance(0.6) {
            a.hold = [0; 2];
        }
        Vec3::ZERO
    }

    /// Into the hand that is there: the right one, if there is a right one.
    fn keep_hold(&mut self, a: &mut Live, item: u16) {
        if item == 0 || a.hands == 0 {
            return;
        }
        let right = self.soc.p(a.id).droid.as_ref().is_none_or(|d| d.limb(Seat::ArmR).is_some_and(|l| !l.broken()));
        a.hold = [0; 2];
        a.hold[right as usize] = item;
    }
    /// Whatever it was, it is back where it was (`wind_down`), and nothing is being done.
    pub(super) fn lay_down(&mut self, a: &mut Live) {
        (a.act, a.tgt, a.hold, a.chore) = (Act::None, None, [0; 2], None);
        if a.stance == Stance::Kneel {
            a.stance = Stance::Stand;
        }
    }

    /// It is picked up. False, if there was nothing there to pick up, or there is not any more.
    fn takes_it(&mut self, a: &mut Live, j: &mut Chore, r: &Row) -> bool {
        if r.hold != Hold::It {
            self.keep_hold(a, j.item);
            return true;
        }
        let Some(q) = self.find_prop(a.pos, 4.0, |q| q.id == j.id && q.fill > AWAY) else {
            // somebody has been quicker
            self.lay_down(a);
            return false;
        };
        let Some(f) = Frame::of(self.soc.p(a.id)) else { return false };
        // ---- a cup, in hands that are used to girders
        if q.def().carry && matches!(q.def().what, Use::Drink(..) | Use::Dish) && a.rng.chance(f.breaks()) {
            self.keep_hold(a, j.item);
            self.borrow(&q, q.fill, a.id);
            self.tidied(q.id, 1500.0, None);
            self.events.push(Event::Sound { name: "glass", at: a.pos + Vec3::Y, loud: 0.7 });
            self.noises.push(Noise { at: a.pos, loud: 6.0, by: a.id, dire: false, plea: Plea::None });
            self.soc.people[a.id as usize].mood.add("shame", 0.10);
            a.feel("shame", 0.35);
            a.feel("surprise", 0.4);
            self.it_says(a, 0, Says::Broke, &Slots { what: q.def().name.into(), ..Default::default() }, 0.5);
            self.lay_down(a);
            a.plan.push_front(Step::Do { act: Act::SeeHand, secs: 4.4, at: None });
            a.t = 0.0;
            return false;
        }
        self.keep_hold(a, j.item);
        self.borrow(&q, q.fill, a.id);
        if f.hands == 0 {
            // (on its back, or in it, and not to be seen there; if nothing comes of that it is where it was, in a minute)
            self.tidied(q.id, 60.0, None);
        }
        true
    }

    /// What is different now.
    fn done_with(&mut self, a: &mut Live, j: &Chore) {
        let r = &ROWS[j.row as usize];
        let now = self.soc.clock.t;
        match r.end {
            End::Nothing => {}
            // (by tonight somebody will have had it out again, and left it on a table)
            End::Shelved => { let k = a.rng.range(260.0, 900.0); self.tidied(j.id, k, None); }
            End::Washed => { self.tidied(j.id, 0.0, Some(CLEAN)); }
            End::Lit => {
                let dark = !(6.5..19.0).contains(&self.soc.clock.hour());
                if let Some(q) = self.find_prop(a.pos, 3.4, |q| q.id == j.id).filter(|q| q.fill >= 0.0 && q.fill <= 0.5 && (dark && !self.has_gone_dark(q) || candle(q))) {
                    self.lamp(&q, 1.0);
                }
            }
            End::Emptied => { self.had.insert(j.id, now); }
            End::Served => self.brings(a, j.end),
            End::Nursed => self.nurses(a, j.id),
            End::Woken => { self.puts_the_lead_in(a.id, j.id); }
            End::Home => self.walks_home_with(a, j.id),
            End::Wiped | End::Greeted | End::Told => self.does_them_good(a, j.id, r.end),
            End::Kept => self.keeps(a, j.id),
            End::Asked => {}
            End::Heaped => {
                if let Some(at) = self.out_of_the_way(a.pos, j.on) {
                    self.set_it_down(j.id, at);
                }
                let site = j.lot.is_some_and(|l| self.soc.towns[l.0 as usize].sites.iter().any(|s| s.lot == l.1));
                if let (true, Some(l)) = (site, j.lot) {
                    self.soc.towns[l.0 as usize].yard.put(super::yard::Stuff::Timber, 2.0);
                }
            }
        }
        a.tend.did(j.row);
        self.soc.did(a.id, j.row, 1.0);
    }

    /// Beside the others, up against something, and not where anybody has to go by. Nothing, if there is no such corner.
    fn out_of_the_way(&mut self, me: Vec3, by: Vec3) -> Option<Vec3> {
        let c = Vec3::new(by.x.floor() + 0.5, me.y, by.z.floor() + 0.5);
        let round = |q: Vec3| (0..9).filter(|k| *k != 4).map(move |k| q + Vec3::new((k % 3 - 1) as f32, 0.0, (k / 3 - 1) as f32));
        let mut best: Option<(f32, Vec3)> = None;
        for q in round(c) {
            if !self.standable(q) || self.near(q, 0.7).any(|s| (s.pos.y - q.y).abs() < 1.0 && (s.pos - me).length() > 0.05) || (q - me).length() < 0.45 {
                continue;
            }
            // (a wall, or what stands there already, on three sides of eight: then it is a corner, and not a passage)
            let shut = round(q).filter(|n| !self.standable(*n)).count();
            let far = (q - me).length();
            if shut >= 3 && best.is_none_or(|b| far < b.0) {
                best = Some((far, q));
            }
        }
        best.map(|b| b.1)
    }
    /// Something to drink, and a word.
    fn brings(&mut self, a: &mut Live, who: Id) {
        a.tend.sees_to(who, self.time);
        self.it_says(a, who, Says::Tray, &Slots::default(), 0.45);
        let now = self.soc.clock.t;
        let q = self.soc.p_mut(who);
        if !q.made() {
            q.need.add("water", 0.22);
        }
        q.need.add("comfort", 0.10);
        q.need.add("company", 0.05);
        let t = q.tie_mut(a.id, now);
        (t.known, t.like) = ((t.known + 0.02).min(1.0), (t.like + 0.012).min(1.0));
        if let Some(o) = self.get_mut(who) {
            o.feel("joy", 0.15);
        }
        // a clean cup on their table has something in it now
        let near = self.shade(who).map_or(a.pos, |s| s.pos);
        if let Some(c) = self.find_prop(near, 1.7, |q| q.def().carry && matches!(q.def().what, Use::Drink(..)) && (q.fill == CLEAN || q.fill == 0.0) && q.owner != PLAYER) {
            self.lamp(&c, 1.0);
        }
    }
    /// A hand, a cloth, whatever there is for it.
    fn nurses(&mut self, a: &mut Live, who: Id) {
        a.tend.sees_to(who, self.time);
        self.it_says(a, who, Says::Nurse, &Slots { you: self.soc.p(who).given.clone(), ..Default::default() }, 0.4);
        let k = self.soc.p(a.id).skill(super::item::Skill::Medicine) + 0.1;
        // (or somebody else's hand, that they have with them)
        let k = self.soc.helped(a.id, super::wrought::wares::Does::Close).map_or(k, |h| k.max(h.much));
        if self.soc.p(who).body.plight() > 0.12 && !self.soc.p(who).made() {
            self.soc.mend(who, a.id, k);
        }
        self.soc.solace(who, a.id, 0.05);
        self.soc.p_mut(who).need.add("comfort", 0.10);
    }
    /// There are jobs one does not do in silence.
    fn opens_with(&mut self, a: &mut Live, j: &Chore, r: &Row) {
        let of = |st: &Stage, id: Id| Slots { you: st.soc.p(id).given.clone(), ..Default::default() };
        let quiet = a.say.is_none() && a.chat.is_none();
        match r.end {
            End::Asked => self.has_come_about(a, j.id, j.at, j.secs),
            // (what stands under a glass has somebody in it, who has it done to them)
            _ if r.act == Act::Dust && j.kind == p::HEAD_BELL => self.is_dusted(a.id, j.id, j.secs),
            End::Wiped | End::Greeted => {
                if r.end == End::Wiped { self.wiped_where_it_is(a.id, j.id, j.secs) }
                let s = of(self, j.id);
                self.it_says(a, j.id, if r.end == End::Wiped { Says::Face } else { Says::Evening }, &s, 0.4);
                if self.soc.p(j.id).wakeful() {
                    self.mail.push((j.id, Msg::Look { at: a.eye(), who: a.id, pull: 1.2 }));
                    // (whoever has been spoken to at last has an answer; and does not get it out at once)
                    let at = self.time + 0.5 + a.say.as_ref().map_or(2.0, |l| l.secs);
                    if let Some(o) = self.get_mut(j.id) {
                        o.tend.owes = Some((at, a.id, if r.end == End::Wiped { Says::Wiped } else { Says::Answers }));
                    }
                }
            }
            End::Told => {
                self.it_says(a, j.id, Says::Story, &Slots::default(), 0.45);
                self.mail.push((j.id, Msg::Look { at: a.eye(), who: a.id, pull: 1.3 }));
            }
            // (to nobody. It is only that there is a voice, and nothing to use it for)
            _ if r.act == Act::Read && quiet && a.rng.chance(0.4) => self.it_says(a, 0, Says::Page, &Slots::default(), 0.28),
            _ if r.vacant() && j.row != IDLE && quiet && a.alone > 0.05 && a.rng.chance(0.35) => self.it_says(a, 0, Says::Glass, &Slots::default(), 0.25),
            _ => {}
        }
    }
    /// Nobody pays for it, and it is not written down anywhere.
    fn does_them_good(&mut self, a: &mut Live, who: Id, what: End) {
        a.tend.sees_to(who, self.time);
        let now = self.soc.clock.t;
        let q = self.soc.p_mut(who);
        if let Some(d) = q.droid.as_deref_mut().filter(|_| what == End::Wiped) {
            d.head.soil = d.head.soil.map(|v| v.saturating_sub(5));
        }
        let key = q.look_key();
        if let Some(o) = self.get_mut(who) {
            o.look_key = key;
        }
        let q = self.soc.p_mut(who);
        if q.made() && !q.wakeful() {
            // (nobody will ever know)
            return;
        }
        let (company, comfort, fun, like) = match what { End::Wiped => (0.10, 0.18, 0.0, 0.035), End::Greeted => (0.14, 0.02, 0.04, 0.020), _ => (0.12, 0.08, 0.22, 0.030) };
        q.need.add("company", company);
        q.need.add("comfort", comfort);
        q.need.add("fun", fun);
        if let Some(k) = q.perch.as_deref_mut() {
            // (somebody has had a word for it)
            (k.quiet, k.mute) = (0.0, (k.mute - 0.04).max(0.0));
        }
        let t = q.tie_mut(a.id, now);
        (t.like, t.known, t.last) = ((t.like + like).min(1.0), (t.known + 0.03).min(1.0), now);
        let t = self.soc.p_mut(a.id).tie_mut(who, now);
        (t.like, t.known, t.last) = ((t.like + like * 0.6).min(1.0), (t.known + 0.03).min(1.0), now);
        if let Some(o) = self.get_mut(who) {
            o.feel("joy", if what == End::Greeted { 0.12 } else { 0.22 });
        }
        a.feel("joy", 0.08);
    }
    /// It has something for company, and the road is not so long.
    fn walks_home_with(&mut self, a: &mut Live, who: Id) {
        a.tend.sees_to(who, self.time);
        let home = self.soc.p(who).home.map(|h| (h.town, h.lot));
        let Some(l) = home.filter(|l| (Vec3::from(self.soc.entry(*l)) - a.pos).length() < 320.0) else { return };
        self.it_says(a, who, Says::Home, &Slots { you: self.soc.p(who).given.clone(), ..Default::default() }, 0.45);
        a.plan.push_front(Step::Along { who, lot: l });
        a.t = 0.0;
        let q = self.soc.p_mut(who);
        q.mood.fear *= 0.7;
        q.need.add("safety", 0.08);
    }
    /// What has been dropped is not lying there any more. Whoever wants it back has only to ask what is in the tank.
    fn keeps(&mut self, a: &mut Live, id: u32) {
        let Some(k) = self.things.iter().position(|t| t.id == id && (t.pos - a.pos).length() < 2.6) else { return };
        let t = self.things.swap_remove(k);
        let name = t.stack.name();
        self.events.push(Event::Sound { name: "pop", at: t.pos, loud: 0.35 });
        if a.rng.chance(0.5) {
            self.it_says(a, 0, Says::Found, &Slots { what: super::item::some(t.stack.n, &name), ..Default::default() }, 0.4);
        }
        if let Some(left) = self.soc.p_mut(a.id).bag.add(t.stack.clone()) {
            // (full up. It goes round what is left)
            self.things.push(super::hands::Thing { stack: left, age: 0.0, ..t });
        }
    }

    /// Whoever has no hands knows no less for that.
    fn points_out(&mut self, a: &mut Live, j: &Chore) {
        let n = 1 + (hash01(j.id as u64, &[9]) * 14.0) as u32;
        let near = self.near(a.pos, 9.0).filter(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You) && !s.down).map(|s| s.id).next();
        self.it_says(a, near.unwrap_or(0), Says::Where, &Slots { what: super::duty::number(n), ..Default::default() }, 0.45);
        a.focus = Focus { at: j.at, who: 0, pull: 1.0, until: self.time + 2.0 };
    }

    // ------------------------------------------------------------- what comes between

    /// Somebody speaks, somebody falls down, the door goes. When it is over there is a job half done, and one is standing
    /// in the middle of the floor. True if it is taken up again, one way or another.
    fn where_was_i(&mut self, a: &mut Live, j: &mut Chore) -> bool {
        let gap = self.time - j.seen;
        if j.row == IDLE || self.ground_of(a).is_none_or(|g| g.lot() != j.lot) {
            // (that was nothing; or it was somewhere else altogether, and belongs there)
            return false;
        }
        let q = self.soc.p_mut(a.id);
        let t = q.pheno().temper;
        let (dread, govern, class) = q.droid.as_ref().map_or((0.0, 0.5, Class::Basic), |d| (d.dread, d.govern, d.class()));
        let firm = 0.30 + 0.42 * t.self_control + 0.18 * t.consc + 0.16 * govern - 0.35 * dread - 0.006 * gap.min(60.0) + [0.12, -0.02, -0.10, 0.22, 0.10][class as usize];
        let u = a.rng.f32();
        let how = if u < firm { 0 } else if u < firm + 0.42 { 1 } else { 2 };
        // (it may not have it in its hands any more)
        let empty = j.leg == 2 && j.item != 0 && !a.hold.contains(&j.item) || j.leg == 3 && ROWS[j.row as usize].hold == Hold::It && !a.hold.contains(&j.item);
        if how == 1 || empty {
            // (whoever has begun it again has to go and get it again, and it is where they left it)
            (j.leg, j.t) = (0, 0.0);
            j.begun = j.begun.saturating_add(1);
            a.hold = [0; 2];
        } else if j.leg % 2 == 1 {
            // the hand goes up again to where it was; if one is still standing there, and has not been pushed, or run away, or been
            // half way down the street meanwhile
            let stood = if j.leg == 1 { j.from } else { j.to };
            (j.leg, j.t) = (j.leg - ((a.pos - stood).length() > j.ok + 0.9) as u8, 0.0);
        }
        j.seen = self.time;
        a.halt();
        a.act = Act::None;
        if gap > 4.0 && a.say.is_none() && (how > 0 || a.rng.chance(0.4)) {
            let heard = self.near(a.pos, 9.0).any(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You));
            if heard || a.rng.chance(0.3) {
                self.it_says(a, 0, Says::Thread(how), &Slots { what: ROWS[j.row as usize].name.into(), ..Default::default() }, 0.3);
            }
            if how > 0 {
                a.feel("surprise", 0.15);
                // (a look about, as if it had been left on a shelf)
                a.tend.look = self.time + a.rng.range(1.0, 2.2);
                a.focus = Focus { at: a.eye() + dir_of(a.yaw + a.rng.range(-1.4, 1.4)) * 3.0, who: 0, pull: 0.8, until: a.tend.look };
            }
        }
        how < 2
    }

    /// How easily it is drawn off, by who it is, and whether something has just drawn it off.
    fn looks_up(&mut self, a: &mut Live) -> bool {
        if self.time < a.tend.glance || a.focus.until < self.time || a.focus.pull < 0.36 {
            return false;
        }
        // (what its own hands are at is no distraction)
        if a.chore.as_ref().is_some_and(|j| (a.focus.at - j.at).length() < 1.4 || (a.focus.at - j.on).length() < 1.4) || (a.focus.at - a.pos).length() > 24.0 {
            return false;
        }
        let q = self.soc.p_mut(a.id);
        let t = q.pheno().temper;
        let class = q.droid.as_ref().map_or(Class::Basic, |d| d.class());
        let flighty = 0.34 + 0.30 * t.novelty + 0.22 * t.extra + 0.18 * t.neuro - 0.34 * t.self_control + [-0.10, 0.04, 0.24, -0.20, 0.04][class as usize];
        // a sound with nobody to it yet is a door, and one looks to see who it is
        let door = a.focus.who == 0 && a.focus.pull > 0.7;
        if !door && a.focus.who == 0 {
            // (only something that stands about in the room)
            return false;
        }
        a.tend.glance = self.time + a.rng.range(4.0, 14.0) * (1.4 - flighty).max(0.4);
        if !a.rng.chance((flighty * if door { 1.5 } else { 0.45 }).clamp(0.03, 0.96)) {
            return false;
        }
        a.halt();
        (a.act, a.tgt) = (Act::None, None);
        a.tend.look = self.time + a.rng.range(0.8, 1.4) + 1.6 * flighty.max(0.0);
        a.focus.until = a.tend.look + 0.2;
        true
    }

    /// A shop, a desk, a bar: whoever stands before it and stands still is waiting. It leaves whatever it was doing, comes
    /// to its place, and asks. Nothing, if there is nobody, or nobody who has not been asked.
    fn somebody_waits(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        let l = self.soc.errands[a.id as usize].as_ref()?.lot?;
        let w = self.soc.p(a.id).post.filter(|w| (w.town, w.lot) == l)?;
        let sp = *self.soc.spot(l, w.spot)?;
        let SpotKind::Bench(b) = sp.what else { return None };
        if !serving(b) {
            return None;
        }
        let at = Vec3::from(sp.at);
        if self.time >= a.tend.guest.1 {
            let now = self.soc.clock.t;
            let staff = |s: &Shade| self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&s.id));
            let new = self.near(at, 3.0).filter(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You) && !s.down && s.vel.length() < 0.6 && !matches!(s.stance, Stance::Sit | Stance::Lie | Stance::Side) && (s.pos.y - at.y).abs() < 1.2 && !staff(s)).filter(|s| now - a.met.get(&s.id).copied().unwrap_or(-1e9) > 45.0).min_by(|x, y| (x.pos - at).length().total_cmp(&(y.pos - at).length())).map(|s| s.id)?;
            a.tend.guest = (new, self.time + 14.0);
            a.halt();
            (a.act, a.tgt) = (Act::None, None);
        }
        let who = a.tend.guest.0;
        let Some(s) = self.shade(who).copied().filter(|s| (s.pos - at).length() < 4.6) else {
            a.tend.guest.1 = 0.0;
            return None;
        };
        let (stand, _) = self.behind(&sp)?;
        if (stand - a.pos).length() > 0.9 && a.tend.guest.1 - self.time > 0.5 {
            if let Reach::Going(v) = self.go(a, stand, 0.45, Pace::Brisk, dt) {
                return Some(v);
            }
        }
        a.halt();
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        a.focus = Focus { at: s.eye, who, pull: 1.0, until: self.time + 0.3 };
        let now = self.soc.clock.t;
        if now - a.met.get(&who).copied().unwrap_or(-1e9) > 45.0 && a.say.is_none() {
            a.met.insert(who, now);
            let sells = super::folk::sells(self.soc.arch(l));
            if sells { self.utter(a, who, &Topic::Sell) } else {
                let place = self.soc.house_of(l);
                self.it_says(a, who, Says::Desk, &Slots { place, ..Default::default() }, 0.5);
            }
            let bow = self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.class() == Class::Nandroid) && a.go == Go::Walk;
            a.act = if bow { Act::Curtsy } else if a.hands > 0 { Act::Gesture } else { Act::Nod };
            a.sub = 2.4;
            a.tend.guest.1 = self.time + 6.0;
        } else if a.sub <= 0.0 {
            a.act = Act::None;
        }
        Some(Vec3::ZERO)
    }

    /// Where one stands to serve at such a bench, and where one works at it.
    pub(super) fn behind(&mut self, sp: &crate::civ::town::Spot) -> Option<(Vec3, Vec3)> {
        let d = DIR[sp.dir as usize % 4];
        let (at, front) = (Vec3::from(sp.at), Vec3::from(sp.at) + Vec3::new(d.0 as f32, 0.0, d.1 as f32));
        let back = at * 2.0 - front;
        let b = if let SpotKind::Bench(b) = sp.what { b } else { 0 };
        let stand = if serving(b) && self.standable(back) { back } else { front };
        Some((stand, at + Vec3::Y * 0.98))
    }

    // ------------------------------------------------------------- finding something to do

    /// The next thing there is to do, if it is worth looking for and there is time in this step to look.
    fn another(&mut self, a: &mut Live) -> Option<Chore> {
        if self.time < a.tend.next || self.tasks <= 0 {
            return None;
        }
        self.tasks -= 1;
        let j = self.choose_a_job(a);
        // (whoever has found nothing does not look again at once)
        a.tend.next = self.time + if j.is_some() { 0.2 } else { a.rng.range(3.0, 8.0) };
        j
    }
    fn ground_of(&self, a: &Live) -> Option<Ground> {
        let e = self.soc.errands[a.id as usize].as_ref();
        match e.and_then(|e| Some((e.lot?, Vec3::from(e.to)))) {
            Some((l, to)) => {
                let r = self.four_walls(l);
                // (or a dozen paces round about, if that is not where it has been sent)
                let in_there = to.x > r[0] - 4.0 && to.z > r[1] - 4.0 && to.x < r[2] + 4.0 && to.z < r[3] + 4.0;
                Some(Ground::House(l, if in_there { r } else { [to.x - 12.0, to.z - 12.0, to.x + 12.0, to.z + 12.0] }))
            }
            None => self.soc.land.map_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32).map(|t| Ground::Street(t.place)),
        }
    }
    fn four_walls(&self, l: Place) -> [f32; 4] {
        let s = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
        let (w, d) = s.span();
        [s.x as f32, s.z as f32, (s.x + w) as f32, (s.z + d) as f32]
    }
    /// Everything there is to do here, weighed.
    fn choose_a_job(&mut self, a: &mut Live) -> Option<Chore> {
        a.tend.tries = 6;
        let g = self.ground_of(a)?;
        let role = self.soc.p(a.id).role;
        let f = Frame::of(self.soc.p(a.id))?;
        let hour = self.soc.clock.hour();
        let me = a.pos;
        let all: Vec<Prop> = self.about(me, 15.0, 2.8, |q| q.fill > AWAY && g.has(q.pos.into()));
        let street = matches!(g, Ground::Street(_));
        // nobody in: then there is nothing for it but to stand there, for longer than anybody would believe
        let alone = a.alone > 0.4;
        let mut v: Vec<(f32, u8)> = vec![];
        for (i, r) in ROWS.iter().enumerate() {
            let mut w = r.weight(role) * r.at_hour(hour);
            if w <= 0.0 || !r.suits(&f) || matches!((r.out, street), (Out::In, true) | (Out::Street, false)) {
                continue;
            }
            if r.when == When::Quiet && alone {
                w *= 1.8;
            }
            if let At::Thing(ok) = r.at {
                if !all.iter().any(|q| ok(q)) {
                    continue;
                }
                // (where they have all gone to bed no lamp is wanted: `lamps::burns`)
                if r.end == End::Lit && !all.iter().any(|q| ok(q) && (candle(q) || !self.has_gone_dark(q))) {
                    continue;
                }
            }
            if let At::One(who) = r.at {
                if self.somebody(a, who, &g, &f).is_none() {
                    continue;
                }
            }
            // (one does not dust the same shelf all day, whatever it is like)
            let again = a.tend.last.iter().filter(|k| **k == i as u8).count() as f32;
            v.push((w * a.rng.range(0.4, 1.6) / (1.0 + again * 0.7), i as u8));
        }
        v.sort_by(|x, y| y.0.total_cmp(&x.0));
        for (_, i) in v.into_iter().take(6) {
            if let Some(j) = self.set_about(a, i, &g, &f, &all) {
                return Some(j);
            }
        }
        None
    }
    /// That one, from the beginning: where it is, where it goes, and whether one can get there. (Also for whoever is told to.)
    fn set_about(&mut self, a: &mut Live, i: u8, g: &Ground, f: &Frame, all: &[Prop]) -> Option<Chore> {
        let r = &ROWS[i as usize];
        let x = match (self.find(a, r.at, g, f, all, 0), r) {
            (Some(x), _) => x,
            // (there is not always an urn. There is always the counter)
            (None, r) if r.end == End::Served => self.find(a, At::Bench, g, f, all, 0)?,
            _ => return None,
        };
        let y = match r.to {
            Some(to) => Some(match self.find(a, to, g, f, all, x.id) {
                Some(y) => y,
                None if r.end == End::Washed => self.find(a, At::Bench, g, f, all, x.id)?,
                None => return None,
            }),
            None => None,
        };
        self.begun_with(a, i, x, y, g, f)
    }
    /// The same, once it is known what it is about: what goes into the hand for it, and what the hand does.
    fn begun_with(&mut self, a: &mut Live, i: u8, x: Found, y: Option<Found>, g: &Ground, f: &Frame) -> Option<Chore> {
        let r = &ROWS[i as usize];
        // (what stands beside it already need not be taken there; nor is it carried from one end of the map to the other)
        let sheet = |v: Vec3| ((v.x.floor() as i32) >> 5, (v.z.floor() as i32) >> 5);
        if y.as_ref().is_some_and(|y| r.end == End::Heaped && ((y.hand - x.hand).length() < 2.2 || sheet(y.hand) != sheet(x.hand))) {
            return None;
        }
        let (mut act, mut item) = (r.act, match r.hold { Hold::Nothing => 0, Hold::It => goods(x.kind), Hold::A(i) => i, Hold::Tool | Hold::Ware => 0 });
        if r.hold == Hold::Tool {
            act = labour_act(x.kind, self.soc.p(a.id).role, &mut a.rng);
            item = tool_for(act);
        }
        if r.hold == Hold::Ware {
            item = g.lot().and_then(|l| self.soc.lots.get(&l)).and_then(|q| { let v: Vec<u16> = q.stock.iter().filter(|s| s.piece.is_none() && s.lump.is_none() && s.wear.is_none()).map(|s| s.id).collect(); (!v.is_empty()).then(|| v[(hash01(a.id as u64, &[self.time as i64]) * v.len() as f32) as usize % v.len()]) })?;
        }
        if matches!(r.at, At::Bench) && r.act == Act::Write && matches!(x.kind, ST_TERMINAL) {
            act = Act::Type;
        }
        // hands, or none: what cannot be held is not held, and what cannot be done with a hand is done with the rest of it
        if f.hands == 0 {
            item = 0;
            if act.clip().is_some_and(|c| !c.right.is_empty() || !c.left.is_empty()) {
                act = Act::None;
            }
        }
        if matches!(r.at, At::One(Who::Comer)) {
            a.tend.sees_to(x.id, self.time);
        }
        let secs = a.rng.range(r.secs.0, r.secs.1.max(r.secs.0 + 0.01)) / if f.hands > 0 { f.pace() } else { 1.0 };
        let left = r.times.0 + a.rng.below((r.times.1 - r.times.0 + 1) as usize) as u8;
        let (to, on, end) = y.map_or((Vec3::ZERO, Vec3::ZERO, 0), |y| (y.stand, y.hand, y.id));
        Some(Chore { row: i, leg: 0, t: 0.0, seen: self.time, secs, from: x.stand, ok: x.ok, at: x.hand, to, on, id: x.id, kind: x.kind, end, item, act, left, begun: 1, lot: g.lot() })
    }
    /// And another of the same.
    fn one_more(&mut self, a: &mut Live, j: &Chore) -> Option<Chore> {
        a.tend.tries = 3;
        let g = self.ground_of(a)?;
        let f = Frame::of(self.soc.p(a.id))?;
        let all: Vec<Prop> = if matches!(ROWS[j.row as usize].at, At::Thing(_)) { self.about(a.pos, 9.0, 2.0, |q| q.fill > AWAY && g.has(q.pos.into()) && q.id != j.id) } else { vec![] };
        let n = self.set_about(a, j.row, &g, &f, &all)?;
        Some(Chore { left: j.left - 1, ..n })
    }

    /// Is there a way there? (So many are looked for, and then that is enough for this time.)
    fn gets_to(&mut self, a: &mut Live, to: Vec3, ok: f32, most: usize) -> bool {
        if a.tend.tries == 0 {
            return false;
        }
        a.tend.tries -= 1;
        self.within_reach(a, to, ok, most)
    }
    /// Where one stands for it, and where the hands go.
    fn find(&mut self, a: &mut Live, at: At, g: &Ground, f: &Frame, all: &[Prop], not: u32) -> Option<Found> {
        let me = a.pos;
        match at {
            At::Thing(ok) => {
                let taken: Vec<u32> = self.live.iter().flatten().filter_map(|o| o.chore.as_ref()).map(|c| c.id).collect();
                let mut v: Vec<(f32, &Prop)> = all
                    .iter()
                    .filter(|q| ok(q) && q.id != not && !a.tend.shun.contains(&q.id) && !taken.contains(&q.id))
                    // (somebody's elbow is on it, or it is out of reach from down here)
                    .filter(|q| (q.pos[1] - me.y) + if q.def().carry { 0.0 } else { 0.35 } < f.up.max(0.9) && (f.stairs || (q.pos[1] - me.y).abs() < 1.3))
                    .filter(|q| !bed(q) || self.free_seat(q.pos.into()))
                    .map(|q| ((Vec3::from(q.pos) - me).length() * a.rng.range(0.5, 1.5) + if (Vec3::from(q.pos) - me).length() < 1.0 && !q.def().carry { 2.0 } else { 0.0 }, q))
                    .collect();
                v.sort_by(|x, y| x.0.total_cmp(&y.0));
                for (_, q) in v.into_iter().take(3) {
                    let pos = Vec3::from(q.pos);
                    let stand = self.before(q);
                    let ok = if stand == pos { 1.2 } else { 0.5 };
                    if !self.gets_to(a, stand, ok, 700) {
                        if a.tend.tries > 0 {
                            a.tend.avoid(q.id);
                        }
                        continue;
                    }
                    // which shelf of it: the same for the same book, if one can get up there
                    let tall = q.def().size[1] / 32.0;
                    let hand = if q.def().carry { pos + Vec3::Y * 0.05 } else {
                        let top = tall.min(f.up.max(0.6) - 0.15).max(0.3);
                        let low = (top * 0.35).min(0.5);
                        pos + Vec3::Y * (low + (top - low) * hash01((q.id ^ not) as u64, &[3]))
                    };
                    return Some(Found { stand, hand, ok, id: q.id, kind: q.kind });
                }
                None
            }
            At::Bench => {
                let l = g.lot()?;
                let own = self.soc.p(a.id).post.filter(|w| (w.town, w.lot) == l).map(|w| w.spot).filter(|s| *s != u16::MAX);
                let (role, arch) = (self.soc.p(a.id).role, self.soc.arch(l));
                let land = self.soc.land.clone();
                let lot = &land.towns[l.0 as usize].lots[l.1 as usize];
                // its own, or one of the same kind that nobody is sitting at
                let sp = own.and_then(|s| lot.spots.get(s as usize)).copied().filter(|s| matches!(s.what, SpotKind::Bench(_))).or_else(|| {
                    let mut v: Vec<&crate::civ::town::Spot> = lot.spots.iter().filter(|s| matches!(s.what, SpotKind::Bench(b) if super::folk::role_at(b, arch) == role || b == ST_DESK && matches!(role, Clerk | Scribe | Librarian | Scholar | Nurse))).filter(|s| (s.at[1] - me.y).abs() < 1.4 && !self.near(s.at.into(), 1.3).any(|o| o.id != a.id)).collect();
                    v.sort_by(|x, y| (Vec3::from(x.at) - me).length().total_cmp(&(Vec3::from(y.at) - me).length()));
                    v.first().map(|s| **s)
                })?;
                let (stand, hand) = self.behind(&sp)?;
                let b = if let SpotKind::Bench(b) = sp.what { b } else { 0 };
                self.gets_to(a, stand, 0.5, 900).then_some(Found { stand, hand, ok: 0.45, id: 0, kind: b })
            }
            At::Floor => {
                let far = if f.low { 6.0 } else { 4.2 };
                let q = self.bit_of_floor(a, g, far)?;
                Some(Found { stand: q, hand: q + (q - me).normalize_or(dir_of(a.yaw)) * 0.5, ok: 0.35, id: 0, kind: 0 })
            }
            At::Pane => self.pane(a, g, f).map(|(stand, hand)| Found { stand, hand, ok: 0.4, id: 0, kind: 0 }),
            At::One(who) => {
                let id = self.somebody(a, who, g, f)?;
                let s = self.shade(id).copied()?;
                let stand = s.pos + (me - s.pos).normalize_or_zero() * (me - s.pos).length().min(who.arm());
                (f.stairs || (s.pos.y - me.y).abs() < 1.0).then_some(())?;
                self.gets_to(a, stand, 1.0, 1600).then_some(Found { stand, hand: s.pos + Vec3::Y * 0.9, ok: 0.9, id, kind: 0 })
            }
            At::Dropped => {
                let v: Vec<(u32, Vec3)> = self.things.iter().filter(|t| t.rest && t.age > 100.0 && t.stack.lump.is_none() && t.stack.piece.is_none() && (t.pos - me).length() < 15.0 && g.has(t.pos)).map(|t| (t.id, t.pos)).collect();
                let (id, pos) = v.into_iter().filter(|t| !a.tend.shun.contains(&t.0)).min_by(|x, y| (x.1 - me).length().total_cmp(&(y.1 - me).length()))?;
                self.gets_to(a, pos, 0.9, 900).then_some(Found { stand: pos, hand: pos, ok: 0.8, id, kind: 0 })
            }
            At::Door => {
                let l = g.lot()?;
                let e = Vec3::from(self.soc.entry(l));
                let d = self.front_door(l).map_or(e - dir_of(a.yaw), |c| Vec3::new(c.0 as f32 + 0.5, c.1 as f32, c.2 as f32 + 0.5));
                let out = Vec3::new(e.x - d.x, 0.0, e.z - d.z).normalize_or(Vec3::Z);
                let side = Vec3::new(-out.z, 0.0, out.x) * if a.id % 2 == 0 { 1.2 } else { -1.2 };
                let q = self.step_off(e + side, 1, |q| (q - e - side).length())?;
                self.gets_to(a, q, 0.5, 2600).then_some(Found { stand: q, hand: q + out * 3.0, ok: 0.5, id: 0, kind: 0 })
            }
            At::Corner => {
                let Ground::House(_, r) = *g else { return None };
                a.tend.corner = (a.tend.corner + 1) % 4;
                let (x, z) = [(r[0] - 1.2, r[1] - 1.2), (r[2] + 1.2, r[1] - 1.2), (r[2] + 1.2, r[3] + 1.2), (r[0] - 1.2, r[3] + 1.2)][a.tend.corner as usize];
                let to = Vec3::new(x, self.soc.land.level(x, z), z);
                let q = self.step_off(to, 2, |q| (q - to).length())?;
                let c = Vec3::new((r[0] + r[2]) * 0.5, q.y, (r[1] + r[3]) * 0.5);
                self.gets_to(a, q, 0.8, 5000).then_some(Found { stand: q, hand: q * 2.0 - c, ok: 0.8, id: 0, kind: 0 })
            }
            At::Kerb => {
                let Ground::Street(ti) = *g else { return None };
                let land = self.soc.land.clone();
                let q = kerb(&land.towns[ti as usize], me, a.tend.way, &mut a.rng)?;
                a.tend.way = Vec3::new(q.x - me.x, 0.0, q.z - me.z).normalize_or_zero();
                self.gets_to(a, q, 0.9, 1200).then_some(Found { stand: q, hand: q + a.tend.way * 0.6, ok: 0.8, id: 0, kind: 0 })
            }
            At::Here => Some(Found { stand: me, hand: me + dir_of(a.yaw) * 2.0 + Vec3::Y * 1.2, ok: 1.0, id: 0, kind: 0 }),
        }
    }

    /// Some steps off, on this side of the wall. (No way has to be looked for: it is in plain view.)
    fn bit_of_floor(&mut self, a: &mut Live, g: &Ground, far: f32) -> Option<Vec3> {
        let store = self.store.clone();
        let me = a.pos;
        for _ in 0..7 {
            let (w, d) = (a.rng.f32() * std::f32::consts::TAU, a.rng.range(1.4, far));
            let to = me + Vec3::new(w.cos(), 0.0, w.sin()) * d;
            if !g.has(to) {
                continue;
            }
            let Some(q) = self.step_off(to, 1, |q| (q - to).length()) else { continue };
            if (q.y - me.y).abs() < 0.6 && g.has(q) && (q - me).length() > 0.8 && !space::parted(&mut Reader::new(&store), me, q) {
                return Some(q);
            }
        }
        None
    }
    /// Glass, at the height of one's eyes, with a floor before it.
    fn pane(&mut self, a: &mut Live, g: &Ground, f: &Frame) -> Option<(Vec3, Vec3)> {
        let store = self.store.clone();
        let mut best: Option<(f32, Vec3, Vec3)> = None;
        {
            let mut r = Reader::new(&store);
            let c = (a.pos + Vec3::Y * 0.1).floor().as_ivec3();
            // (from down there one does the bottom of it)
            let y = c.y + (f.up > 1.2) as i32;
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let (x, z) = (c.x + dx, c.z + dz);
                    if !glass(r.get(x, y, z)) {
                        continue;
                    }
                    for (ex, ez) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let s = Vec3::new((x + ex) as f32 + 0.5, c.y as f32, (z + ez) as f32 + 0.5);
                        if !g.has(s) || !passable(r.get(x + ex, c.y, z + ez)) || !passable(r.get(x + ex, c.y + 1, z + ez)) || passable(r.get(x + ex, c.y - 1, z + ez)) {
                            continue;
                        }
                        let v = (s - a.pos).length() + a.rng.f32() * 5.0;
                        if best.is_none_or(|b| v < b.0) {
                            best = Some((v, s, Vec3::new(x as f32 + 0.5 + ex as f32 * 0.4, y as f32 + 0.55, z as f32 + 0.5 + ez as f32 * 0.4)));
                        }
                    }
                }
            }
        }
        let (_, stand, hand) = best?;
        (self.roofed(stand) && self.gets_to(a, stand, 0.45, 900)).then_some((stand, hand))
    }

    /// Is there anybody here who wants it?
    fn somebody(&self, a: &Live, who: Who, g: &Ground, f: &Frame) -> Option<Id> {
        let (me, now) = (a.pos, self.time);
        let v: Vec<Shade> = self.near(me, if who == Who::Lone { 22.0 } else { 14.0 }).filter(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You) && (who == Who::Lone || g.has(s.pos)) && (s.pos.y - me.y).abs() < 1.6).copied().collect();
        let been = |s: &Shade, secs: f32| a.tend.been_to(s.id, now, secs);
        let ok = |s: &&Shade| {
            let q = self.soc.p(s.id);
            match who {
                Who::Thirsty => s.stance == Stance::Sit && !q.made() && !been(s, 300.0),
                // (whoever is only asleep is let sleep)
                Who::Poorly => q.alive() && !q.made() && (matches!(s.stance, Stance::Lie | Stance::Side) && self.goal_of(s.id) == Some(Goal::Heal) || q.body.plight() > 0.15 || q.body.ill > 0.15) && !been(s, 90.0),
                Who::Dark => self.dark.iter().any(|d| d.0 == s.id) && self.lead_near(s.pos),
                Who::Lone => {
                    let going = s.id == PLAYER || self.soc.errands[s.id as usize].as_ref().is_some_and(|e| e.lot.is_some() && e.lot == q.home.map(|h| (h.town, h.lot)));
                    going && !q.made() && q.home.is_some() && s.vel.length() > 0.3 && !been(s, 390.0) && !self.near(s.pos, 3.2).any(|o| o.id != s.id && o.id != a.id && o.vel.length() > 0.3)
                }
                Who::Comer => s.vel.length() > 0.2 && !been(s, 300.0) && a.seen.iter().any(|w| w.id == s.id && w.sure > 0.5),
                // (not up to somebody whom somebody else has in their arms)
                Who::Still => q.alive() && q.put() && q.droid.as_ref().is_some_and(|d| d.berth.bearer().is_none()) && s.eye.y - me.y < f.up.max(1.1) + 0.1 && !been(s, 700.0),
                Who::Aloft => q.alive() && q.put() && q.wakeful() && q.droid.as_ref().is_some_and(|d| d.berth.bearer().is_none()) && !been(s, 420.0),
                Who::Small => s.kind == Being::Person && !q.made() && (3.0..12.5).contains(&q.age(&self.soc.clock)) && s.vel.length() < 0.5 && !matches!(s.stance, Stance::Lie | Stance::Side | Stance::Down) && !been(s, 520.0) && self.get(s.id).is_some_and(|o| o.react.is_none() && o.chat.is_none()),
            }
        };
        v.iter().filter(ok).min_by(|x, y| (x.pos - me).length().total_cmp(&(y.pos - me).length())).map(|s| s.id)
    }

    /// There is nothing. It does what its make does with nothing to do, and the time goes by.
    fn nothing_to_do(&mut self, a: &mut Live, dt: f32) {
        self.soc.nothing(a.id, dt * self.soc.pace / 60.0);
        if a.sub > 0.0 {
            return;
        }
        // (whoever has not spoken to anybody since last night finds something to say to the first who stands still)
        if self.soc.p(a.id).need.company < 0.6 {
            self.strike_up(a, 0.22);
            if matches!(a.plan.front(), Some(Step::Talk { .. })) {
                (a.act, a.tgt, a.hold) = (Act::None, None, [0; 2]);
                return;
            }
        }
        if a.act != Act::None {
            (a.act, a.tgt, a.hold) = (Act::None, None, [0; 2]);
            a.sub = a.rng.range(2.0, 6.0);
            return;
        }
        let q = self.soc.p(a.id);
        let Some(d) = &q.droid else { return };
        let v = Make::of(d, &Cast::of(&q.genome)).idles();
        let w: Vec<f32> = v.iter().map(|x| x.1).collect();
        if let Some((act, _, secs)) = v.get(a.rng.weighted(&w)).copied() {
            (a.act, a.sub) = (act, secs);
            // (she has always got one about her)
            self.keep_hold(a, match act { Act::Dust => FEATHER, Act::Wring => CLOTH, _ => 0 });
        }
    }

    /// Somebody has told it to do something: that, and now.
    pub(super) fn is_told_to(&mut self, a: &mut Live, i: u8) -> bool {
        let (Some(f), Some(g)) = (Frame::of(self.soc.p(a.id)), self.ground_of(a)) else { return false };
        if g.lot().is_none() || !ROWS[i as usize].suits(&f) {
            return false;
        }
        let all: Vec<Prop> = self.about(a.pos, 12.0, 2.4, |q| q.fill > AWAY && g.has(q.pos.into()));
        a.tend.tries = 4;
        let Some(j) = self.set_about(a, i, &g, &f, &all) else { return false };
        self.lay_down(a);
        a.chore = Some(Chore { left: 1, ..j });
        true
    }
    /// What it is doing, in the words of whoever is watching; nothing, if it is not at any such thing.
    pub fn at_what(&self, id: Id) -> Option<&'static str> {
        let a = self.get(id)?;
        if !matches!(a.plan.front(), Some(Step::Stay(Stay::Tend))) || !a.react.is_none() {
            return None;
        }
        Some(ROWS[a.chore.as_ref()?.row as usize].name)
    }
}

/// Is it a thing one stands behind?
pub fn serving(b: block::Id) -> bool {
    matches!(b, ST_COUNTER | ST_REGISTER | ST_ESPRESSO | ST_TAP | ST_STALL | ST_GUARD | ST_DESK)
}
fn glass(s: State) -> bool {
    matches!(block::id(s), GLASS | WINDOW | GLASS_DARK | CURTAIN_WALL | LATTICE | STAINED | GLASS_BLUE | GLASS_BRONZE | GLASS_GREEN | GLASS_SHOP | GLASS_CURTAINED | GLASS_DRAPE | GLASS_FROST | GLASS_AMBER | GLASS_LANCET)
}

/// Is that the edge of the road, on the road's side of it? Not every street has a pavement: then it is where the houses begin, or the
/// grass. (But not where the town ends: nobody sweeps the country.)
pub fn gutter(t: &Town, x: i32, z: i32) -> bool {
    t.tile_at(x, z) == ROAD && t.ix(x, z).is_some_and(|i| !t.wet.at(i)) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| !matches!(t.tile_at(x + a, z + b), ROAD | WILD))
}
/// The next bit of it, some metres on, the way one was going; and if there is none in sight, wherever the nearest is.
pub fn kerb(t: &Town, at: Vec3, way: Vec3, r: &mut Rng) -> Option<Vec3> {
    // (a brush's width from the kerb. With its middle over the very edge it would be up on the pavement and down again wherever the
    // street bends)
    let to = |x: i32, z: i32| {
        let i = t.ix(x, z)?;
        let mut off = Vec3::ZERO;
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            if t.tile_at(x + a, z + b) != ROAD {
                off -= Vec3::new(a as f32, 0.0, b as f32);
            }
        }
        Some(Vec3::new(x as f32 + 0.5, t.h2.at(i) as f32 * 0.5 + 1.0, z as f32 + 0.5) + off.normalize_or_zero() * 0.4)
    };
    let mut best: Option<(f32, Vec3)> = None;
    for k in 0..40 {
        let (w, d) = (k as f32 * 0.314 + r.f32() * 0.3, 3.0 + (k % 5) as f32 * 1.3);
        let (x, z) = ((at.x + w.cos() * d).floor() as i32, (at.z + w.sin() * d).floor() as i32);
        if !gutter(t, x, z) {
            continue;
        }
        let Some(q) = to(x, z) else { continue };
        // (along it, round the corner with it, and not across the corner of the pavement)
        let off = (1..5).filter(|i| { let m = at.lerp(q, *i as f32 * 0.2); t.tile_at(m.x.floor() as i32, m.z.floor() as i32) != ROAD }).count() as f32;
        let v = way.dot(Vec3::new(q.x - at.x, 0.0, q.z - at.z).normalize_or_zero()) * 2.0 + r.f32() * 0.5 - (q.y - at.y).abs() * 0.6 - off * 0.65;
        if best.is_none_or(|b| v > b.0) {
            best = Some((v, q));
        }
    }
    if let Some(b) = best {
        return Some(b.1);
    }
    let (cx, cz) = (at.x.floor() as i32, at.z.floor() as i32);
    (4..46).step_by(2).flat_map(|r| (0..16).map(move |k| { let w = k as f32 * std::f32::consts::TAU / 16.0; (cx + (w.cos() * r as f32) as i32, cz + (w.sin() * r as f32) as i32) })).find(|(x, z)| gutter(t, *x, *z)).and_then(|(x, z)| to(x, z))
}

/// What turns up at the edge of a road, once in a good many hours of it.
pub fn swept_up(r: &mut Rng) -> (u16, u16) {
    let v: [(u16, u16, f32); 9] = [
        (COIN, 1, 4.0), (super::item::BRASS_CASE, 1, 1.4), (goods(p::LOCKET), 1, 0.5), (goods(p::LUCKY_COIN), 1, 0.4), (super::item::SCRAP, 2, 3.0), (goods(p::LETTER), 1, 1.0), (super::item::NAILS, 3, 1.6), (CELL, 1, 0.12), (super::item::TAG, 1, 0.3),
    ];
    let k = r.weighted(&v.map(|x| x.2));
    (v[k].0, v[k].1)
}
/// Is there anything to drink in what they sell? (For whoever goes to a shop for a house.)
pub(super) fn feeds(s: &super::item::Stack) -> f32 {
    match s.def().kind { What::Food { food, .. } if !s.drained() => food, _ => 0.0 }
}
/// Is such a one at work of that kind at all?
pub(super) fn at_work(g: Goal) -> bool {
    matches!(g, Goal::Work | Goal::Guard)
}

#[cfg(test)]
mod tests {
    use super::super::duty::tests::{at_work, go_on, of_such_a_mind, until, C};
    use super::super::handle::tests::{now, room, stand};
    use super::super::made;
    use super::*;
    use crate::civ::arch::ARCHES;
    use crate::droid::{book, Droid};
    use crate::rng::hash;
    use crate::world::props;
    use std::collections::BTreeSet;

    /// Everything in it can be done, is heard as something there is, and is somebody's work; and whatever a place would have
    /// one of them for, there is a day of it in there.
    #[test]
    fn a_day_of_it_for_everybody() {
        let mut names = BTreeSet::new();
        for (i, r) in ROWS.iter().enumerate() {
            assert!(names.insert(r.name) && !r.name.is_empty(), "{} is in there twice", r.name);
            assert_eq!(row(r.name) as usize, i);
            assert!(r.act == Act::None || r.act.clip().is_some());
            assert!(r.then == Act::None || r.then.clip().is_some());
            assert!(r.sound.is_empty() || include_str!("../sound.rs").contains(&format!("\"{}\"", r.sound)), "nobody knows what \"{}\" sounds like", r.sound);
            assert!(r.secs.0 > 0.0 && r.secs.1 >= r.secs.0 && r.times.0 >= 1 && r.times.1 >= r.times.0);
            assert_eq!(r.of.is_empty(), i == IDLE as usize, "{}: whose work is that?", r.name);
            assert!(r.of.iter().map(|w| w.0 as usize).collect::<BTreeSet<_>>().len() == r.of.len(), "{}: somebody is down for it twice", r.name);
            // (what is taken from one place to another is taken to somewhere)
            assert!(!matches!(r.end, End::Shelved | End::Washed | End::Served) || r.to.is_some());
            assert!((0..24).any(|h| r.at_hour(h as f32 + 0.5) > 0.0));
        }
        assert_eq!(IDLE as usize, ROWS.len() - 1);
        let whole = Frame { class: Class::Basic, hands: 2, main: 1, deft: 0.9, clumsy: 0.0, lift: 1.0, up: 1.9, low: false, stairs: true, built: false, down: false };
        let mut roles: BTreeSet<u8> = BTreeSet::new();
        for a in 0..ARCHES.len() as u16 {
            for (role, ..) in made::calls_for(a) {
                if !super::super::duty::by_the_table(*role) || !roles.insert(*role as u8) {
                    // (whoever is there to be listened to does what such people do: `Society::at_its_own_place`)
                    continue;
                }
                let n = ROWS.iter().filter(|r| r.weight(*role) > 0.0 && r.suits(&whole) && !r.of.is_empty()).count();
                assert!(n >= 3, "there are only {n} things in the day of a {}", role.title());
            }
        }
        assert!(roles.len() > 15);
    }

    /// Every body there is in the books, in the work it was drawn for, has something it can do of it; and what cannot be done
    /// with one hand, or none, is not begun with one hand, or none.
    #[test]
    fn with_what_there_is_to_do_it_with() {
        let mut r = Rng::new(3);
        let mut st = room();
        for c in Class::ALL {
            for (k, m) in book::models(c).iter().enumerate() {
                // (what is not in the table is done as people do it: `duty::by_the_table`)
                let Some(role) = m.jobs.iter().copied().find(|r| super::super::duty::by_the_table(*r)) else { continue };
                let id = super::super::made::tests::one(&mut st.soc, c);
                let mut q = st.soc.p(id).clone();
                (q.role, q.droid) = (role, Some(Box::new(Droid::new(c, k as u8, &mut r))));
                let f = Frame::of(&q).expect("made");
                let can: Vec<&str> = ROWS.iter().filter(|r| r.weight(role) > 0.0 && r.suits(&f)).map(|r| r.name).collect();
                assert!(can.len() > 1, "a {} cannot do anything of the work of a {}: {can:?}", m.name, role.title());
                // ---- and then somebody has had the arms off it
                for s in [Seat::ArmL, Seat::ArmR] {
                    if let Some(d) = q.droid.as_deref_mut() {
                        d.take(s);
                    }
                    let f = Frame::of(&q).expect("made");
                    for r in ROWS.iter().filter(|r| r.suits(&f)) {
                        assert!(f.hands >= r.hands.min(1) || r.bare && f.built, "{} with {} hands", r.name, f.hands);
                    }
                }
                let f = Frame::of(&q).expect("made");
                assert!(f.hands == 0 && f.up == 0.0 || !m.gear.legs(), "{}: {f:?}", m.name);
            }
        }
    }

    fn library(st: &mut Stage) -> (Prop, Prop) {
        let t = stand(st, p::TABLE, C, 1.0);
        let h = props::top(t.kind, t.culture, t.tier).expect("a top").0;
        stand(st, p::BOOKCASE, C + Vec3::X * 6.0, 1.0);
        let b = stand(st, p::BOOK, C + Vec3::Y * h, 1.0);
        assert!(loose_book(&b) && bookcase(&now(st, C + Vec3::X * 6.0)));
        (b, t)
    }
    fn has_it(st: &Stage, id: Id, b: &Prop) -> bool {
        st.get(id).is_some_and(|a| a.hold.contains(&goods(b.kind)) && a.chore.is_some_and(|j| j.id == b.id && j.leg == 2))
    }
    fn seen_to(st: &Stage, id: Id, r: &str) -> f32 {
        st.soc.tally(id).map_or(0.0, |t| t.of(row(r)))
    }

    /// There is a book on a table that ought not to be there. She has it in her hand when somebody speaks to her; and when they
    /// have done, it is the same book, and it goes where it goes; and later on somebody has had it out again.
    #[test]
    fn she_comes_back_to_the_same_book() {
        let mut st = room();
        let (b, _) = library(&mut st);
        let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C + Vec3::Z * 3.0);
        of_such_a_mind(&mut st, id, |t| (t.self_control, t.consc, t.neuro) = (1.0, 1.0, 0.0));
        assert!(until(&mut st, 240.0, |st| has_it(st, id, &b)), "she has not touched it: {:?}", st.get(id).map(|a| (a.chore, a.pos)));
        assert!(now(&st, b.pos.into()).fill <= AWAY || now(&st, b.pos.into()).id != b.id, "it is in her hand, and not on the table");
        // ---- "excuse me"
        for _ in 0..3 {
            let a = st.get_mut(id).expect("there");
            (a.react, a.busy_with_you) = (React::Held { by: PLAYER }, true);
            go_on(&mut st, 9.0);
            assert_eq!(st.get(id).and_then(|a| a.chore).map(|j| j.id), Some(b.id), "it has gone out of her head while they were talking");
            let a = st.get_mut(id).expect("there");
            (a.react, a.busy_with_you) = (React::None, false);
            go_on(&mut st, 1.5);
        }
        let was = seen_to(&st, id, "putting a book back");
        assert!(until(&mut st, 60.0, |st| seen_to(st, id, "putting a book back") > was), "{:?}", st.get(id).map(|a| (a.chore, a.pos, a.act)));
        let q = st.about(b.pos.into(), 0.5, 1.0, |q| q.id == b.id).pop().expect("it is somewhere");
        assert!(q.fill <= AWAY && !st.get(id).expect("there").hold.contains(&goods(b.kind)), "it is on its shelf, and not in her hand");
        // (and by tonight it is back on the table)
        st.time += 1000.0;
        st.wind_down();
        assert!(now(&st, b.pos.into()).fill > AWAY);
    }

    /// Whoever holds on to things holds on to that; and whoever does not stands there with nothing in their hands.
    #[test]
    fn where_was_i() {
        let mut st = room();
        library(&mut st);
        let mut of = |steady: bool| {
            let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C + Vec3::Z * 3.0);
            of_such_a_mind(&mut st, id, |t| (t.self_control, t.consc) = if steady { (0.95, 0.9) } else { (0.05, 0.1) });
            if let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() {
                (d.govern, d.dread) = if steady { (0.95, 0.0) } else { (0.2, 0.7) };
            }
            let mut a = st.live[st.at[&id]].take().expect("there");
            let (mut on, mut gone) = (0, 0);
            st.time += 100.0;
            for _ in 0..400 {
                let lot = st.soc.errands[id as usize].as_ref().and_then(|e| e.lot);
                // (she is standing where she stood for it)
                let mut j = Chore { row: 0, leg: 1, t: 1.0, seen: st.time - 8.0, secs: 3.0, from: a.pos, ok: 0.5, at: C, to: C, on: C, id: 5, kind: p::BOOK, end: 6, item: 0, act: Act::PickUp, left: 1, begun: 1, lot };
                let kept = st.where_was_i(&mut a, &mut j);
                on += (kept && j.leg == 1 && j.begun == 1) as i32;
                gone += !kept as i32;
                // (and if she is not, she goes there before she puts out a hand)
                let mut j = Chore { from: a.pos + Vec3::X * 6.0, leg: 1, seen: st.time - 8.0, begun: 1, ..j };
                assert!(!st.where_was_i(&mut a, &mut j) || j.leg == 0, "she does it from across the room");
            }
            (on, gone)
        };
        let (a, b) = (of(true), of(false));
        eprintln!("steady: {} go on, {} forget; scattered: {} go on, {} forget", a.0, a.1, b.0, b.1);
        assert!(a.0 > 280 && a.1 < 10 && b.0 < 120 && b.1 > 120);
    }

    /// She has one arm, and it is the left one: it takes longer. She has no legs: she does it all the same, as high as she can
    /// reach. She has no hands: then it stays where it is, and she says where it belongs.
    #[test]
    fn with_one_arm_with_no_legs_with_no_hands() {
        for (gone, name) in [(&[Seat::ArmR][..], "one arm"), (&[Seat::LegL, Seat::LegR][..], "no legs"), (&[Seat::ArmL, Seat::ArmR][..], "no hands")] {
            let mut st = room();
            // (on the floor: from down there one does not see what is on a table)
            stand(&mut st, p::BOOKCASE, C + Vec3::X * 4.0, 1.0);
            let b = stand(&mut st, p::BOOK, C, 1.0);
            let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C + Vec3::Z * 2.0);
            of_such_a_mind(&mut st, id, |t| (t.self_control, t.consc) = (1.0, 1.0));
            for s in gone {
                st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(*s);
            }
            st.refit(id);
            let f = Frame::of(st.soc.p(id)).expect("made");
            let (mut held, mut said) = ([false; 2], vec![]);
            for _ in 0..40 {
                until(&mut st, 6.0, |st| {
                    let a = st.get(id).expect("there");
                    (held[0], held[1]) = (held[0] | (a.hold[0] == goods(p::BOOK)), held[1] | (a.hold[1] == goods(p::BOOK)));
                    if let Some(l) = a.say.as_ref().filter(|l| said.last() != Some(&l.text)) {
                        said.push(l.text.clone());
                    }
                    false
                });
            }
            let (back, says) = (seen_to(&st, id, "putting a book back"), seen_to(&st, id, "saying where it goes"));
            eprintln!("{name}: {f:?}\n   {back} put back, {says} pointed out; in her hands {held:?}; {said:?}");
            match name {
                "no hands" => assert!(back == 0.0 && says > 0.0 && held == [false; 2] && said.iter().any(|t| t.contains(" goes on ")) && now(&st, b.pos.into()).fill > AWAY),
                "one arm" => assert!(back > 0.0 && says == 0.0 && held == [true, false] && f.hands == 1 && f.pace() < 0.9),
                _ => assert!(back > 0.0 && f.down && f.up < 1.0 && st.get(id).expect("there").go == Go::Drag),
            }
        }
    }

    /// Somebody stands on a shelf, or what there is of somebody, and it is a long time since anybody had a word for them or a cloth.
    /// Whoever sees to the place sees to that as well: and afterwards there is less dust on one of them, and both of them have had
    /// some company.
    #[test]
    fn nobody_does_behind_the_ears() {
        use super::super::person::Person;
        use crate::droid::{Berth, Soil};
        let mut st = room();
        let head = super::super::made::tests::one(&mut st.soc, Class::Fembot);
        {
            let d = st.soc.p_mut(head).droid.as_deref_mut().expect("made");
            d.take(Seat::Torso);
            d.head.get_on(Soil::Dirt, 0.6);
        }
        st.put_android(head, Berth::Free, C + Vec3::Y * 0.02);
        st.embody(head);
        assert!(st.get(head).is_some_and(|a| a.put), "it is not there");
        let id = at_work(&mut st, Class::Nandroid, Role::Nurse, C + Vec3::Z * 3.0);
        let lonely = |p: &mut Person| p.need.company = 0.05;
        [head, id].into_iter().for_each(|i| lonely(st.soc.p_mut(i)));
        st.soc.p_mut(head).perch_mut().quiet = 90.0;
        let dirt = |st: &Stage| st.soc.p(head).droid.as_ref().map_or(0, |d| d.head.soil.iter().map(|v| *v as u32).sum::<u32>());
        let was = dirt(&st);
        let mut said: Vec<(Id, String)> = vec![];
        let done = until(&mut st, 240.0, |st| {
            for i in [id, head] {
                if let Some(l) = st.get(i).and_then(|a| a.say.as_ref()).filter(|l| !said.iter().any(|s| s.0 == i && s.1 == l.text)) { said.push((i, l.text.clone())) }
            }
            seen_to(st, id, "wiping somebody's face") > 0.0
        });
        go_on(&mut st, 6.0);
        eprintln!("{said:?}");
        assert!(done && dirt(&st) < was, "nobody has been near it: {:?}", st.soc.tally(id));
        assert!(st.soc.p(head).need.company > 0.06 && st.soc.p(id).tie(head).is_some_and(|t| t.like > 0.0) && st.soc.p(head).perch.as_ref().is_some_and(|k| k.quiet < 1.0));
        assert!(st.soc.p(head).tie(id).is_some_and(|t| t.like > 0.0) && said.iter().any(|s| s.0 == id) && said.iter().any(|s| s.0 == head));
        // ---- and it is not done again at once
        let n = seen_to(&st, id, "wiping somebody's face");
        go_on(&mut st, 60.0);
        assert!(seen_to(&st, id, "wiping somebody's face") == n);
    }

    /// There is a child in the room with nobody to talk to. It is told a story, and it was a good one.
    #[test]
    fn it_was_about_a_bear() {
        let mut st = room();
        let small = st.soc.people.iter().skip(20).find(|q| q.alive() && !q.made() && (5.0..11.0).contains(&q.age(&st.soc.clock))).expect("somebody small").id;
        st.put_here(small, C + Vec3::X * 2.0);
        let t = st.soc.clock.t;
        st.soc.drop_errand(small);
        st.soc.errands[small as usize] = Some(super::super::mind::Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t, until: t + 1e6, from: C.into(), to: C.into(), why: String::new(), task: 0, haste: false });
        let a = st.get_mut(small).expect("there");
        (a.plan, a.arrived) = ([Step::Stay(Stay::Still)].into(), true);
        st.soc.p_mut(small).need.fun = 0.2;
        let id = at_work(&mut st, Class::Nandroid, Role::Servant, C + Vec3::Z * 3.0);
        assert!(until(&mut st, 400.0, |st| seen_to(st, id, "telling a story") > 0.0), "{:?}", st.soc.tally(id));
        assert!(st.soc.p(small).need.fun > 0.15 && st.soc.p(small).tie(id).is_some_and(|t| t.like > 0.0), "{:?}", st.soc.p(small).need);
    }

    /// She walks along behind the player, and the player points at a dead lamp, and at a cup, and at a book that is on the floor. She
    /// says yes, and sees to it, and comes along again; or stays where she had been told to wait. One who is somebody else's cannot be
    /// sent at all; and one who has no hands says so.
    #[test]
    fn have_it_seen_to() {
        use super::super::hands::{Aim, Verb};
        let mut st = room();
        st.soc.people[1].died = None;
        (st.you.here, st.you.pos, st.you.eye) = (true, C + Vec3::Z * 4.0, C + Vec3::new(0.0, 1.6, 4.0));
        let cup = stand(&mut st, p::TEACUP, C, 0.0);
        stand(&mut st, p::BASIN, C + Vec3::X * 4.0, 1.0);
        let plant = stand(&mut st, p::POT_PLANT, C - Vec3::X * 3.0, 1.0);
        let id = at_work(&mut st, Class::Nandroid, Role::Servant, C + Vec3::Z * 3.0);
        let aim = |q: &Prop| Aim::Prop { prop: Box::new(q.clone()), at: q.pos.into(), dist: 2.0 };
        go_on(&mut st, 0.1);
        // ---- somebody else's
        assert!(!st.verbs(&aim(&cup)).contains(&Verb::Send), "she is not the player's to send");
        // ---- theirs, and coming along
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").owner = PLAYER;
        st.soc.p_mut(id).follows = PLAYER;
        st.soc.drop_errand(id);
        let a = st.get_mut(id).expect("there");
        (a.react, a.chore) = (React::Follow { who: PLAYER }, None);
        a.plan.clear();
        go_on(&mut st, 0.1);
        for (q, name) in [(&cup, "clearing away"), (&plant, "watering")] {
            assert_eq!(st.verbs(&aim(q)).last(), Some(&Verb::Send), "{:?}", st.verbs(&aim(q)));
            let was = seen_to(&st, id, name);
            st.enact(Verb::Send, &aim(q));
            assert!(st.get(id).is_some_and(|a| a.say.is_some() && a.react.is_none() && a.chore.is_some_and(|j| ROWS[j.row as usize].name == name)), "{:?}", st.get(id).map(|a| (a.react, a.chore)));
            assert!(until(&mut st, 60.0, |st| seen_to(st, id, name) > was), "{name}: {:?}", st.get(id).map(|a| (a.pos, a.chore, a.plan.clone())));
            // (and whoever has sent her hears of it)
            let told = |st: &Stage| (0..2).any(|i| st.soc.said.contains(&hash(0xC065, &[id as i64, i, Says::Done.number()])));
            assert!(until(&mut st, 3.0, told), "{name}, and not a word");
            go_on(&mut st, 1.0);
            assert!(st.get(id).is_some_and(|a| a.react == React::Follow { who: PLAYER } && a.chore.is_none() && a.hold == [0; 2]), "{:?}", st.get(id).map(|a| (a.react, a.chore, a.hold)));
        }
        st.wind_down();
        assert!(now(&st, cup.pos.into()).fill == CLEAN);
        // ---- told to wait, and sent, and waiting again
        st.get_mut(id).expect("there").react = React::Held { by: PLAYER };
        st.enact(Verb::Send, &aim(&plant));
        let was = seen_to(&st, id, "watering");
        assert!(until(&mut st, 60.0, |st| seen_to(st, id, "watering") > was));
        go_on(&mut st, 1.0);
        assert_eq!(st.get(id).expect("there").react, React::Held { by: PLAYER });
        // ---- with no hands there is nothing she could be sent for
        for s in [Seat::ArmL, Seat::ArmR] {
            st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(s);
        }
        st.refit(id);
        assert!(!st.verbs(&aim(&cup)).contains(&Verb::Send));
    }

    /// Cups in hands that were made for girders do not last.
    #[test]
    fn it_does_not_know_its_own_strength() {
        let mut broke = [0, 0];
        for (k, c) in [Class::Nandroid, Class::Labor].into_iter().enumerate() {
            for n in 0..14 {
                let mut st = room();
                let t = stand(&mut st, p::TABLE, C, 1.0);
                let h = props::top(t.kind, t.culture, t.tier).expect("a top").0;
                stand(&mut st, p::BASIN, C + Vec3::X * 4.0, 1.0);
                let cup = stand(&mut st, p::TEACUP, C + Vec3::Y * h, 0.0);
                assert!(spent(&cup));
                let id = at_work(&mut st, c, Role::Waiter, C + Vec3::Z * 2.0);
                st.get_mut(id).expect("there").rng = Rng::new(n + 77);
                if c == Class::Labor {
                    // (the one of them that was made for girders, from head to foot: the hands of most of the others are neat enough for a cup)
                    let all = book::models(c);
                    let m = (0..all.len()).max_by(|a, b| all[*a].can.lift.total_cmp(&all[*b].can.lift)).expect("a book of them") as u8;
                    let d = st.soc.p_mut(id).droid.as_mut().expect("made");
                    d.head.model = m;
                    d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()).for_each(|l| l.model = m);
                    assert!(Frame::of(st.soc.p(id)).expect("made").breaks() > 0.15);
                }
                let done = until(&mut st, 90.0, |st| st.soc.p(id).mood.shame > 0.05 || seen_to(st, id, "clearing away") > 0.0);
                let q = st.about(cup.pos.into(), 6.0, 2.0, |q| q.id == cup.id).pop().expect("it is somewhere");
                if seen_to(&st, id, "clearing away") > 0.0 {
                    st.wind_down();
                    let q = st.about(cup.pos.into(), 6.0, 2.0, |q| q.id == cup.id).pop().expect("it is somewhere");
                    assert!(q.fill == CLEAN, "it has been washed: {}", q.fill);
                } else if done {
                    assert!(q.fill <= AWAY);
                    broke[k] += 1;
                }
            }
        }
        eprintln!("cups that did not last: {broke:?} of 14");
        assert!(broke[0] <= 3 && broke[1] > broke[0]);
    }

    /// Forty of them in one room, all with nothing in their hands: nobody looks for work in the same breath as thirty-nine
    /// others.
    #[test]
    fn two_at_a_time() {
        let mut st = room();
        for i in 0..12 {
            stand(&mut st, if i % 2 == 0 { p::BOOKCASE } else { p::TABLE }, C + Vec3::new((i % 4) as f32 * 5.0 - 8.0, 0.0, (i / 4) as f32 * 5.0 - 5.0), 1.0);
        }
        let ids: Vec<Id> = (0..40).map(|i| at_work(&mut st, Class::ALL[i % 5], [Role::Librarian, Role::Caretaker, Role::Servant][i % 3], C + Vec3::new((i % 8) as f32 * 1.3 - 5.0, 0.0, (i / 8) as f32 * 1.3 + 7.0))).collect();
        let mut most = 0;
        for _ in 0..200 {
            let was: Vec<bool> = ids.iter().map(|i| st.get(*i).is_some_and(|a| a.chore.is_some())).collect();
            go_on(&mut st, 0.05);
            assert!(st.tasks >= 0);
            most = most.max(ids.iter().zip(&was).filter(|(i, w)| !**w && st.get(**i).is_some_and(|a| a.chore.is_some())).count());
        }
        let busy = ids.iter().filter(|i| st.soc.tally(**i).is_some_and(|t| t.all() > 0.0) || st.get(**i).is_some_and(|a| a.chore.is_some())).count();
        eprintln!("{most} at once at the most, and {busy} of 40 with something to do after ten seconds");
        assert!(most <= 2 && busy > 25);
    }

    /// The edge of a road is where the road ends and the pavement begins, and whoever goes along it goes along it.
    #[test]
    fn along_the_gutter() {
        let s = super::super::society::tests::world(5);
        let t = s.land.towns.iter().find(|t| t.culture == crate::civ::style::METRO && t.streets.len() > 20).expect("a town of theirs");
        let mut r = Rng::new(4);
        let (mut at, mut way) = (s.land.street_by(s.land.history.places[t.place as usize].x, s.land.history.places[t.place as usize].z).map(Vec3::from).expect("a street"), Vec3::ZERO);
        let (start, mut far) = (at, 0.0f32);
        for _ in 0..40 {
            let q = kerb(t, at, way, &mut r).expect("there is always more of it");
            assert!(gutter(t, q.x.floor() as i32, q.z.floor() as i32));
            way = Vec3::new(q.x - at.x, 0.0, q.z - at.z).normalize_or_zero();
            at = q;
            far = far.max((at - start).length());
        }
        assert!(far > 40.0, "{far} m, and round in a circle");
    }
}
