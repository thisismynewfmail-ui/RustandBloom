//! What becomes of whom in the works. On everything that hangs, rides or lies there is a zinc plate, the docket ([`Docket`]): a lot, kilograms, a letter,
//! and the clips of all the stations it has been through. The house goes by the zinc and never by the face, and so does this file: it says which station may
//! begin what with whom ([`Works::offers`]), what leaves by which way, who is called off the Line and who hangs a while longer. Who it is that wears the
//! docket, what is done to them and what they make of it, is known to whoever keeps the books, and not here.
//!
//! The clockwork under it is `flow.rs`, the ways are `plan.rs`.

use crate::body::Part;
use crate::dice::mix;
use crate::flow::{End, Flow, Graph, Hap, Kind, Ms, St, Tok, Token, Tr, Um, Where};
use crate::score::Deed;
use crate::station;
use serde::{Deserialize, Serialize};

/// What sort of thing it is that wears a docket.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum What {
    /// an empty frame on its way back
    #[default]
    Frame,
    /// somebody, with a trunk under their head; and a trunk with nobody on it. On the Line both hang in a frame
    Body,
    Trunk,
    /// a head by itself: in a cup, or on a shelf
    Head,
    Limb,
    /// somebody, or some of somebody, pressed
    Cube,
    /// so many kilograms of something
    Load,
    /// something that was made here, or was in somebody's pocket
    Ware,
    /// in a great house: a table for two that is empty; and one with whoever is being made into something, and all that belongs to it
    Table,
    Work,
}
impl What {
    /// Its bit in `station::takes`.
    pub fn takes(self) -> u8 {
        use crate::station::takes::*;
        match self { What::Body => BODY, What::Trunk => TRUNK, What::Head => HEAD, What::Limb => LIMB, What::Cube => CUBE, What::Load => LOAD, What::Work => WORK, What::Frame | What::Ware | What::Table => 0 }
    }
}

/// The yellow letter on it. `as u8` is what the scores are told (`Job::kind` at the sorter).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Letter {
    /// apart with care
    A,
    /// apart fast
    B,
    /// into the cube
    C,
    /// into the fire
    D,
    /// the head is wanted
    H,
    /// for our own staff
    S,
    /// kept for an owner
    K,
    /// a load, and whatever is nobody's
    X,
    /// to be sold as it is
    W,
    /// nobody has said anything yet
    #[default]
    None,
    /// to be made into something; only in a great house. What, stands on the docket ([`Docket::how`])
    M,
}
impl Letter {
    pub const ALL: [Letter; 9] = [Letter::A, Letter::B, Letter::C, Letter::D, Letter::H, Letter::S, Letter::K, Letter::X, Letter::W];
    pub fn letter(self) -> char {
        ['A', 'B', 'C', 'D', 'H', 'S', 'K', 'X', 'W', '-', 'M'][self as usize]
    }
    pub fn means(self) -> &'static str {
        ["apart, with care", "apart, fast", "into the cube", "into the fire", "the head is wanted", "for the staff", "kept for an owner", "a load", "to be sold whole", "nobody has decided", "to be made into something"][self as usize]
    }
}

/// What somebody or something has been fetched for, off a wall, a peg, a stack or the Line; or where it is bound for in the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Errand {
    #[default]
    None,
    /// up to the Store; out at the front, to whoever has come for them; up into the yard, where the street sees it
    Store, Owner, Yard,
    Graft, Copy, Rebuild,
    /// on to a trunk again
    Rejoin,
    Jaws, Shredder, Cuber, Mangle, Furnace, Hopper, Book,
    /// a cube to be hooped, a limb to be straightened, a head for the egg
    Forge,
    /// a head that has not been looked at for a day
    Look,
    /// a limb that is not good enough any more
    Mouth,
    /// what nobody has bought until four o'clock, in a great house: told back out of the brass; or over the Edge once more, and up another road
    Home, Again,
    /// something is to be made of somebody. That is written only on the order: on a docket there stand the letter for it and what it is to be ([`Letter::M`], [`Docket::how`])
    Made,
}

/// Which stations have clipped it: a bit each. New ones go to the end.
pub const CLIPS: &[&str] = &[
    "weigh", "receive", "hang", "strip", "sorter", "gills", "interview", "undoer", "pull", "header", "drain", "lamps", "unwind", "headline", "exam", "wipe", "quiet", "vault", "graft",
    "copyist", "rebuild", "scullery", "hopper", "jaws", "shredder", "cuber", "mangle", "stacker", "magnet", "furnace", "ladle", "cast", "book", "forge",
    "porter", "magpie", "rattle", "locks", "broker",
    // (of the great houses; there is room for five more)
    "usher", "husk", "last", "clasp", "rasp", "crossing", "fitting", "harp", "saddler", "parlour", "round", "proof", "graver", "pickup", "tower", "stand", "old", "hat", "two", "regulator",
];
/// The four of the row behind the Intake that take off people what they have with them, in the order in which one comes past them: what is in their hands and in the bag; whatever shines; whatever is loose; and
/// whatever is hidden. [`Docket::pockets`] and whoever knows what somebody has go by these numbers.
pub const ROW: [&str; 4] = ["porter", "magpie", "rattle", "locks"];
/// The way on which one comes to each of them, and the one by which one goes on.
const ROUND: [[&str; 2]; 4] = [["weigh.porter", "porter.magpie"], ["porter.magpie", "magpie.rattle"], ["magpie.rattle", "rattle.locks"], ["rattle.locks", "locks.receive"]];
/// And behind all of them runs the belt with the things.
pub const TRAY: &str = "row.belt";
/// Where the broker puts things, by the numbers of his ways out: up into the Store, the money box, the stove, the crate, the shelf of whoever works there, up to the scales (a head is somebody), the flap in the
/// floor. Only the first and the sixth are ways through the house.
pub mod out {
    pub const STORE: u8 = 1;
    pub const BOX: u8 = 2;
    pub const STOVE: u8 = 3;
    pub const CRATE: u8 = 4;
    pub const SHELF: u8 = 5;
    pub const HALL: u8 = 6;
    pub const MOUTH: u8 = 7;
}

/// The plate itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Docket {
    pub what: What,
    pub lot: u32,
    pub letter: Letter,
    /// there is somebody in it, or it is somebody
    pub some: bool,
    /// they are awake; they could go on their own feet
    pub on: bool,
    pub walks: bool,
    /// it hangs in a frame, that belongs to the Line
    pub framed: bool,
    pub grams: u32,
    /// 0 broken .. 5 as new, all told
    pub grade: u8,
    /// which parts it has: a bit each (`Part::bit`)
    pub has: u8,
    /// how tall, in centimetres
    pub cm: u16,
    /// what would be paid for all of it, in coins, if it came off whole
    pub worth: u16,
    /// how much there is on it that is not its own, 0 .. 15
    pub soil: u8,
    /// a bit for each station that has had it, by its place in [`CLIPS`]
    pub clips: u64,
    /// it has been called off the Line, and is seen through to its end
    pub begun: bool,
    /// when it came in, and when it was looked at last
    pub since: Ms,
    pub looked: Ms,
    /// how often it has been round
    pub rounds: u16,
    pub errand: Errand,
    /// what happens to nobody twice: see [`once`]
    pub once: u8,
    /// for whom, by the number of the order; and how, if somebody has said how (`Choice::id`)
    pub order: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub how: String,
    /// how much each of the four in the row behind the Intake would find on them ([`ROW`]): so many things
    pub pockets: [u8; 4],
    /// of a thing that was somebody's: where it goes from the broker ([`out`])
    pub goes: u8,
    /// of whoever is being made into something: so many boxes of their road they have been in, and then so many places on the proving floor
    #[serde(skip_serializing_if = "is_none")]
    pub at: u8,
    /// and what else has been ordered of them, by its word, with a space between one and the next: there is a road to each, and the last of them is what they themselves become
    #[serde(skip_serializing_if = "String::is_empty")]
    pub more: String,
}
fn is_none(n: &u8) -> bool {
    *n == 0
}
impl Docket {
    pub fn clip(&mut self, make: &str) {
        if let Some(i) = CLIPS.iter().position(|c| *c == make) { self.clips |= 1 << i; }
    }
    pub fn clipped(&self, make: &str) -> bool {
        CLIPS.iter().position(|c| *c == make).is_some_and(|i| self.clips >> i & 1 == 1)
    }
    /// How many arms and legs are on it.
    pub fn limbs(&self) -> u32 {
        (self.has & Part::LIMBS.iter().fold(0, |b, p| b | p.bit())).count_ones()
    }
    fn arms(&self) -> bool {
        let b = Part::ArmL.bit() | Part::ArmR.bit();
        self.has & b == b
    }
    /// Does whoever has just been weighed go on their own feet through the row behind the Intake ([`ROW`])? Whoever cannot stand, whoever has been through their pockets already, and what is nobody sinks through the
    /// floor behind the scales.
    pub fn goes_through_the_row(&self) -> bool {
        let legs = Part::LegL.bit() | Part::LegR.bit();
        self.what == What::Body && self.has & legs == legs && !self.clipped("strip")
    }
    /// Over two metres, or heavier than three of the others: there are things it does not fit into.
    pub fn big(&self) -> bool {
        self.cm > 205 || self.grams > 160_000
    }
}
/// What happens to nobody twice: bits of [`Docket::once`].
pub mod once {
    /// what was theirs has been given back to them
    pub const GIVEN: u8 = 1;
    /// they have stood in the jaws with the shims in, at the sill of the furnace, in the hooks up to their knees
    pub const GUMMED: u8 = 2;
    pub const TURNED: u8 = 4;
    pub const KNEES: u8 = 8;
    /// they have told Auntie why
    pub const PLEADED: u8 = 16;
    /// they have been round under the square, in their own coat
    pub const SQUARE: u8 = 32;
    /// what is made of them has not done what it is for, just now; and it had not done it the time before either
    pub const AGAIN: u8 = 64;
    pub const TRIED: u8 = 128;
}
/// Whatever travels has one.
pub trait Slip: Sized {
    fn slip(&self) -> &Docket;
    fn slip_mut(&mut self) -> &mut Docket;
    /// What falls on a heap is one with it from then on.
    fn joins(&mut self, o: Self) {
        self.slip_mut().grams += o.slip().grams;
    }
    /// Somebody comes off the river on to a table on which nobody is yet, and is the one who is being made into something from then on.
    fn sits_down(&mut self, o: Self) {
        let (d, o) = (self.slip_mut(), o.slip());
        (d.some, d.on, d.lot, d.letter, d.grams) = (true, o.on, o.lot, o.letter, d.grams + o.grams);
    }
    /// What has been made is lifted off the table and goes behind its door: with all that there still is on it (`whole`), or by itself, and whoever it was made of goes on sitting there, for she is wanted for more. The dockets of both
    /// are written by whoever asks.
    fn is_lifted_off(&mut self, whole: bool) -> Self where Self: Default {
        if whole { std::mem::take(self) } else { Self::default() }
    }
}

/// How a house is run: numbers that somebody can turn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// 0 none .. 1: how readily whatever hurts less is chosen, and how many are put to sleep
    pub mercy: f32,
    /// 0 there is all the time in the world .. 1 the shift is behind
    pub haste: f32,
    /// what is asked and given, against what is usual
    pub price: f32,
    /// so many hang on the Line before anybody is begun: of those who are somebody, and of the others
    pub keep: [u8; 2],
    /// so many heads on the wall, parts on the pegs and cubes on the stack before the oldest have to go
    pub wall: u16,
    pub pegs: u16,
    pub stack: u16,
    /// so many more parts would be welcome in the Store just now
    pub short: u8,
    /// at full stretch: whoever can be begun is begun, and nobody hangs there only because it looks well. Where nobody has been for days a house is on short time
    pub full: bool,
    /// something hangs on every peg
    pub crammed: bool,
    /// there are two careful bays, one after the other along the gallery
    pub two: bool,
}
impl Default for Rules {
    fn default() -> Rules {
        Rules { mercy: 0.2, haste: 0.4, price: 1.0, keep: [14, 10], wall: 60, pegs: 84, stack: 64, short: 6, full: false, crammed: false, two: false }
    }
}

impl Rules {
    /// So many hang there before anybody is begun, in a house in which somebody has been: it is full, and there are always frames left for whoever comes. (Where nobody has ever been it is not worth the while.)
    pub fn crowded(house: u8, big: bool) -> [u8; 2] {
        match (house, big) { (0, true) => [40, 16], (0, false) => [30, 14], (_, true) => [38, 14], _ => [28, 12] }
    }
    /// What is usual in such a house, by what it has room for: a great one, or a small one.
    pub fn of(g: &Graph, house: u8, big: bool) -> Rules {
        let keeps = |id: &str| g.find(id).map_or(0, |s| g.posts[s as usize].keeps);
        Rules { keep: match (house, big) { (0, true) => [14, 10], (0, false) => [10, 10], (_, true) => [12, 8], _ => [9, 8] }, wall: keeps("vault") * 5 / 6, pegs: keeps("pegs") * 7 / 8, stack: keeps("stacker") * 3 / 4, ..Rules::default() }
    }
}

/// A works as it stands: what is where, and what the house keeps in its own head.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Works<C> {
    pub flow: Flow<C>,
    /// its dice are its own
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub rules: Rules,
    /// jobs that have begun here, ever
    #[serde(default)]
    pub jobs: u64,
    /// steps that the roundabout has gone
    #[serde(default)]
    pub steps: u32,
    /// what each station did last, by its word: nobody does the same twice running if there is anything else
    #[serde(default)]
    pub last: Vec<(St, String)>,
    /// what only a great house keeps in its head
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<Box<crate::works_great::Board>>,
}

/// Something that a station could begin now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    /// `Choice::id`
    pub option: &'static str,
    /// who and what goes in: the bodies in the order of the score, and things with their numbers. Things from [`ASIDE`] on are used and are in no score
    pub toks: Vec<Tok>,
    pub things: Vec<(u8, Tok)>,
    /// what will come out of it, by which ways
    pub owes: Vec<Tr>,
    /// how much there is to be said for it, before whoever works there has been asked
    pub weight: f32,
    /// `Job::kind`, `Job::place`, `Job::many`, where the works decides them
    pub kind: u8,
    pub place: u8,
    pub many: u32,
    /// `Job::much`, where the works knows how much; none: whoever begins it throws dice
    pub much: Option<f32>,
}
/// A thing with such a number is in the station and in no score: the frame somebody is hung in.
pub const ASIDE: u8 = 200;
/// So many in the hundred faster the Line goes while somebody on it has been paid for.
pub const RUSH: u16 = 200;
/// From so far off whoever hangs on the Line is called to a station, in micrometres of rail.
pub const CALL: u64 = 72_000_000;

/// How an option goes about it: how quick it is, how much whoever is cruel likes it, how much whoever is not. 0 .. 1 each.
const HOW: &[(&str, &[(&str, [f32; 3])])] = &[
    ("receive", &[("walk", [0.9, 0.2, 0.5]), ("lay", [0.4, 0.4, 0.3])]),
    ("hang", &[("upright", [0.4, 0.4, 0.4]), ("narrow", [0.9, 0.5, 0.1])]),
    ("strip", &[("list", [0.2, 0.5, 0.5]), ("sack", [1.0, 0.3, 0.1]), ("search", [0.4, 0.8, 0.0]), ("keep", [0.2, 0.7, 0.7])]),
    ("sorter", &[("full", [0.1, 0.6, 0.4]), ("glance", [1.0, 0.1, 0.1]), ("plead", [0.1, 0.8, 0.8]), ("wanted", [0.5, 0.3, 0.2])]),
    ("gills", &[("rinse", [0.9, 0.1, 0.5]), ("lye", [0.4, 0.7, 0.0])]),
    ("interview", &[("particulars", [0.8, 0.1, 0.4]), ("else", [0.4, 0.8, 0.0]), ("skills", [0.5, 0.3, 0.4]), ("sane", [0.3, 1.0, 0.0]), ("statement", [0.1, 0.4, 0.8])]),
    ("undoer", &[("whole", [0.2, 0.6, 0.5]), ("quick", [0.9, 0.5, 0.2]), ("asleep", [0.4, 0.0, 1.0]), ("drawing", [0.0, 1.0, 0.0])]),
    ("pull", &[("four", [1.0, 0.4, 0.2]), ("turns", [0.5, 0.7, 0.0]), ("stretch", [0.1, 1.0, 0.0]), ("bet", [0.4, 0.8, 0.0]), ("bolts", [0.3, 0.0, 1.0])]),
    ("header", &[("clean", [0.3, 0.4, 0.6]), ("ring", [0.7, 0.5, 0.1]), ("blade", [1.0, 0.3, 0.7]), ("draw", [0.0, 1.0, 0.0])]),
    ("drain", &[("oil", [0.5, 0.4, 0.3]), ("low", [0.8, 0.5, 0.4]), ("dry", [0.1, 0.9, 0.0]), ("give", [0.4, 0.7, 0.1])]),
    ("lamps", &[("cell", [0.8, 0.3, 0.4]), ("slow", [0.1, 0.9, 0.1]), ("hall", [0.7, 0.6, 0.1])]),
    ("unwind", &[("hands", [0.7, 0.4, 0.2]), ("all", [0.2, 0.6, 0.2]), ("still", [0.6, 1.0, 0.0]), ("numb", [0.6, 0.0, 1.0])]),
    ("headline", &[("round", [0.3, 0.3, 0.4]), ("rinse", [0.7, 0.2, 0.4]), ("express", [1.0, 0.4, 0.0]), ("again", [0.0, 0.6, 0.3])]),
    ("exam", &[("sight", [0.5, 0.3, 0.4]), ("voice", [0.4, 0.4, 0.4]), ("past", [0.1, 0.7, 0.6]), ("price", [1.0, 0.4, 0.1])]),
    ("wipe", &[("days", [0.9, 0.2, 0.6]), ("name", [0.5, 1.0, 0.0]), ("trade", [0.4, 0.5, 0.1]), ("all", [0.1, 0.8, 0.0]), ("show", [0.4, 0.7, 0.3])]),
    ("quiet", &[("sleep", [0.3, 0.2, 1.0]), ("key", [1.0, 0.3, 0.3]), ("doze", [0.6, 1.0, 0.0]), ("tell", [0.4, 0.9, 0.1])]),
    ("jaws", &[("chew", [0.3, 0.7, 0.0]), ("first", [1.0, 0.2, 0.7]), ("gum", [0.0, 1.0, 0.0])]),
    ("shredder", &[("feet", [0.3, 0.8, 0.0]), ("head", [1.0, 0.2, 0.7]), ("knees", [0.4, 1.0, 0.0]), ("spare", [0.4, 0.5, 0.5])]),
    ("cuber", &[("cube", [0.8, 0.4, 0.4]), ("slow", [0.1, 1.0, 0.0]), ("twice", [0.3, 0.7, 0.0]), ("blind", [0.6, 0.6, 0.1]), ("pair", [0.7, 0.5, 0.5])]),
    ("mangle", &[("once", [0.8, 0.5, 0.2]), ("thrice", [0.2, 0.8, 0.0])]),
    ("stacker", &[("wall", [0.6, 0.2, 0.7]), ("blind", [0.6, 0.9, 0.0])]),
    ("furnace", &[("door", [0.6, 0.4, 0.4]), ("turn", [0.0, 1.0, 0.2])]),
    ("ladle", &[("pour", [0.6, 0.2, 0.4]), ("over", [0.2, 1.0, 0.0]), ("dump", [0.8, 0.2, 0.2])]),
    ("graft", &[("pot", [0.5, 0.4, 0.5]), ("two", [0.4, 0.9, 0.0])]),
    ("vault", &[("call", [0.3, 0.4, 0.4]), ("part", [0.4, 1.0, 0.0]), ("wall", [0.6, 0.9, 0.0]), ("dark", [0.6, 0.3, 0.6])]),
    ("porter", &[("one", [0.3, 0.4, 0.5]), ("all", [1.0, 0.4, 0.2]), ("hold", [0.2, 1.0, 0.0]), ("carry", [0.5, 0.3, 1.0])]),
    ("magpie", &[("eye", [0.4, 0.3, 0.5]), ("magnet", [0.9, 0.4, 0.3]), ("last", [0.1, 0.8, 0.1]), ("dear", [0.6, 1.0, 0.0])]),
    ("rattle", &[("softly", [0.4, 0.2, 0.9]), ("quiet", [0.2, 0.7, 0.2]), ("blow", [1.0, 0.6, 0.1]), ("note", [0.4, 0.9, 0.1]), ("listen", [0.7, 0.3, 0.7])]),
    ("locks", &[("keys", [0.2, 0.6, 0.3]), ("ear", [0.4, 0.4, 0.7]), ("bar", [1.0, 0.8, 0.0]), ("looked", [0.7, 0.9, 0.1])]),
    ("broker", &[("piece", [0.4, 0.3, 0.5]), ("heap", [1.0, 0.3, 0.2]), ("aloud", [0.2, 0.9, 0.2]), ("whose", [0.1, 0.8, 0.3])]),
];
/// How much more or less there is to be said for an option when whoever does it relishes it (0 .. 1), is in a hurry, or would rather not hurt anybody.
pub fn suits(make: &str, option: &str, relish: f32, haste: f32, mercy: f32) -> f32 {
    let [q, c, k] = HOW.iter().find(|h| h.0 == make).and_then(|h| h.1.iter().find(|o| o.0 == option)).map_or([0.5, 0.3, 0.3], |o| o.1);
    ((q - 0.5) * 2.4 * haste + (c - 0.4) * 3.0 * (relish - 0.35) + (k - 0.3) * 3.2 * mercy).exp()
}

/// What a house is short of (`Works::runs_low`): so many people; a body that is nobody's; a load of what is not even that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Low {
    pub souls: u8,
    /// people who have been through their pockets and have a letter, in a house that has not got the time for them: when far fewer hang on the Line than are to hang there
    pub read: u8,
    pub body: bool,
    pub load: bool,
}
/// Somebody or something has left the works, or has been used up in it. Whoever keeps the books has them now.
#[derive(Clone, Debug, PartialEq)]
pub enum Left<C> {
    /// out at the front, over the scales; up in the Store; off on their own feet
    Front(C), Store(C), Walks(C),
    /// used up: a hook that was hung on the Line, parts that somebody is wearing now
    Used(C),
    /// up from the broker into the hall, to be handed over the scales like anybody who comes
    Hall(C),
}
/// What a deed has made of the dockets: the books have to say who and how much that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Did {
    /// nothing that a docket would show
    Nothing,
    /// a part of `from` is a thing of its own now. If it was the head, that is who they are from now on, and `from` is only a trunk
    Off { from: Tok, part: Part, is: Tok },
    /// it has gone through: jaws, hooks, fire, a press
    Through(Tok),
    /// the k-th of the things they had with them is not theirs any more (255: nor is any other); or it is theirs again
    Took { from: Tok, k: u8 },
    Gave { to: Tok, k: u8 },
    /// the broker has put something away that he keeps within his own four walls: by which of his ways out
    Put { it: Tok, out: u8 },
}

/// What there is to look at while a station's offers are written: the house, its plan, and who stands at which door.
struct Desk<'a, C> {
    w: &'a Works<C>,
    g: &'a Graph,
    id: &'static str,
    make: &'static str,
    door: Vec<(Tr, Tok)>,
    v: Vec<Offer>,
}
impl<C: Slip + Default> Desk<'_, C> {
    fn d(&self, t: Tok) -> &Docket {
        self.w.flow.tok(t).c.slip()
    }
    /// Whoever is first at the end of such a way.
    fn at(&self, way: &str) -> Option<Tok> {
        let t = self.g.find_way(way)?;
        self.door.iter().find(|d| d.0 == t).map(|d| d.1)
    }
    /// All who are on a way whose end has been reached, the first of them first.
    fn queue(&self, way: &str) -> Vec<Tok> {
        if self.at(way).is_none() { return vec![]; }
        self.w.flow.lanes[self.g.tr(way) as usize].q.iter().map(|q| q.0).collect()
    }
    /// Is there room on it for so many more?
    fn free(&self, way: &str, n: usize) -> bool {
        self.g.find_way(way).is_some_and(|t| self.w.flow.space(self.g, t) >= n)
    }
    /// An option, if the machine has it, with these in it, and room for all that will come out of it. None: it is not to be had now.
    fn add(&mut self, option: &'static str, weight: f32, toks: &[Tok], owes: &[(&str, usize)]) -> Option<&mut Offer> {
        if weight <= 0.0 || !station::by_id(self.make).is_some_and(|m| m.option(option).is_some()) { return None; }
        if owes.iter().any(|(w, n)| *n > 0 && !self.free(w, *n)) { return None; }
        let owes = owes.iter().flat_map(|(w, n)| std::iter::repeat_n(self.g.find_way(w).unwrap_or(0), *n)).collect();
        self.v.push(Offer { option, toks: toks.to_vec(), owes, weight, ..Offer::default() });
        self.v.last_mut()
    }
    /// The way out along the rail, for whoever came on it.
    fn rail(&self) -> String {
        format!("out.{}", self.id)
    }
}

/// The places of the row on the wall that one of them is in, from the left as one stands behind it to the right.
fn row_of(long: f32, n: u16) -> Vec<u16> {
    let c = (station::vault::racks(&station::Spec { variant: 0, long, house: 0 }).len() as u16 / 2).max(1);
    let (tier, up) = (n / 6 % (c * 2) / c, n % 6 / 3);
    (0..c * 3).map(|i| (tier * c + i / 3) * 6 + up * 3 + i % 3).collect()
}
impl<C: Slip + Default> Works<C> {
    pub fn new(g: &Graph, rules: Rules, seed: u64) -> Works<C> {
        Works { flow: Flow::new(g), seed, rules, jobs: 0, steps: 0, last: vec![], board: g.gears.is_some().then(Default::default) }
    }
    /// Dice that belong to one thing: the same number for the same lot and purpose, whenever one asks. 0 .. 1.
    pub fn dice(&self, a: u64, tag: u64) -> f32 {
        (mix(mix(self.seed ^ tag.wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ mix(a)) >> 40) as f32 / 16_777_216.0
    }
    pub fn docket(&self, t: Tok) -> Option<&Docket> {
        self.flow.get(t).map(|t| t.c.slip())
    }
    pub(crate) fn kept(&self, g: &Graph, id: &str) -> Vec<(u16, Tok)> {
        let Some(s) = g.find(id) else { return vec![] };
        let mut v: Vec<(u16, Tok)> = self.flow.kept(s).map(|(n, t)| (n, t.id)).collect();
        v.sort_unstable();
        v
    }
    /// Those on such a floor's rails who are somebody and have not been begun: whoever has only been hung up, and hangs there.
    pub fn waiting(&self, some: bool) -> usize {
        self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed && !d.begun && d.some == some && matches!(d.what, What::Body | What::Trunk) }).count()
    }

    /// The next thing that happens before `until`; none, and it is that time. Whatever a great house is asked on the way is answered here.
    pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        if g.gears.is_some() { self.next_in_a_great_one(g, until) } else { self.flow.next(g, until) }
    }

    // ------------------------------------------------------------- where to

    /// Where whoever wears it goes next, best first; nothing, and it hangs about, or stays where it is.
    pub fn next_for(&self, d: &Docket) -> Vec<&'static str> {
        let pick = |tag: u64| self.dice(d.lot as u64, tag);
        match d.what {
            What::Frame => vec!["hang"],
            What::Body | What::Trunk if d.framed => {
                match d.errand {
                    // (somebody stands upstairs with their hand out, and has paid. What was in their pockets is up there already)
                    Errand::Owner => return vec!["hang"],
                    Errand::Store => return if !d.clipped("gills") { vec!["gills"] } else { vec!["hang"] },
                    Errand::Jaws => return vec!["jaws"],
                    Errand::Shredder => return vec!["shredder"],
                    Errand::Cuber => return vec!["cuber"],
                    Errand::Mangle => return vec!["mangle"],
                    Errand::Furnace => return vec!["furnace"],
                    Errand::Hopper => return vec!["hopper"],
                    Errand::Book => return vec!["book"],
                    Errand::Rebuild => return vec!["rebuild"],
                    Errand::Rejoin => return vec!["header"],
                    _ => {}
                }
                if d.some && !d.clipped("strip") { return vec!["strip"]; }
                if d.letter == Letter::None { return vec!["sorter"]; }
                if !d.begun { return vec![]; }
                self.course(d, pick)
            }
            // (out of the crop, and off the belt under it: they are somebody still, and come out as a cube)
            What::Body | What::Trunk => vec!["hopper", "cuber"],
            // (where it cannot get to from where it is, it goes to the next on the list: from the ring to the wall, and from the chute behind the wall to where it was sent)
            What::Head => match d.errand {
                Errand::Graft => vec!["graft", "vault"],
                Errand::Copy => vec!["copyist", "vault"],
                Errand::Rebuild => vec!["rebuild", "vault"],
                Errand::Rejoin => vec!["header", "vault"],
                Errand::Look => vec!["exam", "vault"],
                Errand::Jaws => vec!["jaws", "vault"],
                Errand::Shredder => vec!["shredder", "vault"],
                Errand::Forge => vec!["forge", "vault"],
                Errand::Furnace | Errand::Hopper | Errand::Mouth | Errand::Book => vec!["furnace", "vault"],
                Errand::None if !d.clipped("headline") => vec!["headline"],
                Errand::None if !d.clipped("exam") => vec!["exam"],
                Errand::None if !d.clipped("wipe") && pick(0x31) < 0.38 => vec!["wipe"],
                Errand::None if !d.clipped("quiet") && d.on && pick(0x32) < 0.10 + 0.45 * self.rules.mercy => vec!["quiet"],
                // (and whoever has only just been read goes round in their cup for a while, past everybody who has time to look: the wall is there tomorrow as well)
                Errand::None if self.rules.full && !d.clipped("vault") && self.flow.now < d.looked + 540_000 => vec![],
                _ => vec!["vault", "cuber"],
            },
            What::Limb => {
                let mut v = if d.errand == Errand::Mouth || d.grade < 2 { vec!["hopper"] } else { vec!["scullery", "hopper"] };
                v.extend(if (d.grams / 7) % 5 == 0 { ["mangle", "cuber"] } else { ["cuber", "mangle"] });
                v
            }
            // (nothing of that sort is sent on to the belt before the press any more; but in an old world it may lie there, and whatever has nowhere to go keeps up all that lies behind it)
            What::Cube | What::Load => vec!["cuber"],
            _ => vec![],
        }
    }
    /// By the letter: what is still to be done to them, and then where it ends.
    fn course(&self, d: &Docket, pick: impl Fn(u64) -> f32) -> Vec<&'static str> {
        let not = |s: &str| !d.clipped(s);
        let head = d.what == What::Body;
        // (while somebody looks not everything that is nobody's any more hangs there until the drain has time for it: it would keep the place of somebody)
        let dry = |s: &str| s == "drain" && self.rules.full && !d.some && pick(0x2C) < 0.20;
        // (there are two bays of that sort in one of the houses, one after the other along the gallery: whoever finds the first one taken, or has been in it and has something left, goes to the next)
        let taken = |s: &'static str| if s != "undoer" { vec![s] } else if not("undoer") && (!self.rules.full && d.lot % 2 == 0 || self.rules.full) { vec!["undoer.a", "undoer.b"] } else { vec!["undoer.b", "undoer.a"] };
        if matches!(d.letter, Letter::A | Letter::B | Letter::H | Letter::S) && d.some && not("interview") && (d.letter == Letter::S || pick(0x21) < 0.30) { return vec!["interview"]; }
        if d.letter == Letter::A && not("gills") && d.soil >= 5 { return vec!["gills"]; }
        match d.letter {
            Letter::S => vec!["rebuild"],
            Letter::W => if not("gills") { vec!["gills"] } else { vec!["hang"] },
            // (nobody is told that in a town works: there is nobody who could make anything of them)
            Letter::K | Letter::M => vec![],
            Letter::D => vec!["furnace"],
            Letter::X => self.ends(d, &pick),
            // (arms and legs are worth more than what they weigh: some of them are had off first, and what goes into the cube is a trunk and whoever is on it)
            Letter::C if self.rules.full && d.limbs() > 2 && !d.big() && d.some && not("undoer") && pick(0x29) < 0.55 => { let mut v = taken("undoer"); v.push("cuber"); v }
            Letter::C => if not("drain") && pick(0x22) < 0.35 { vec!["drain"] } else if pick(0x23) < 0.24 && !d.big() { vec!["mangle"] } else { vec!["cuber"] },
            Letter::H if head && not("header") => vec!["header"],
            Letter::A | Letter::H => {
                // (what is still to be done can be done in any order, as they come past it: whoever finds the careful bays taken, or has been there and has something left, goes on along the
                // gallery with what is on them)
                let mut v = if d.limbs() == 0 { vec![] } else if d.big() { vec!["pull"] } else { taken("undoer") };
                // (and where nobody is on it any more it does not hang about until there is time for care: it is let down to where they are pulled off)
                if self.rules.full && !d.some && !head && !v.is_empty() { v.push("pull"); }
                v.extend(["header", "drain", "lamps", "unwind"].into_iter().filter(|s| (*s != "header" || head) && (*s != "lamps" || pick(0x24) < 0.6) && !dry(s) && not(s)).take(if v.is_empty() || self.rules.full { 1 } else { 0 }));
                if v.is_empty() || d.limbs() == 0 && d.clipped("unwind") { return self.ends(d, &pick); }
                v
            }
            Letter::B => {
                // (now and then nobody has time for all that, and they go to the deck as they are)
                if head && d.some && pick(0x25) < 0.22 { return if pick(0x26) < 0.6 { vec!["shredder"] } else { vec!["jaws"] }; }
                if d.limbs() > 0 { return vec!["pull"]; }
                for s in ["header", "drain", "unwind"] { if (s != "header" || head) && (s != "unwind" || pick(0x27) < 0.7) && !dry(s) && not(s) { return vec![s]; } }
                self.ends(d, &pick)
            }
            Letter::None => vec!["sorter"],
        }
    }
    /// The last of its ways.
    fn ends(&self, d: &Docket, pick: &impl Fn(u64) -> f32) -> Vec<&'static str> {
        if d.what == What::Trunk && d.grade >= 3 && matches!(d.letter, Letter::A | Letter::H) && !self.rules.crammed { return vec!["pegs"]; }
        self.ends_below(d, pick)
    }
    /// And of whatever is not to be hung on a peg.
    fn ends_below(&self, d: &Docket, pick: &impl Fn(u64) -> f32) -> Vec<&'static str> {
        if d.big() { return vec!["jaws"]; }
        // (whoever is still somebody does not come out of the crop as anybody)
        let x = pick(0x28);
        if d.some { return if x < 0.75 { vec!["cuber"] } else { vec!["mangle"] }; }
        // (a trunk with nobody on it is not worth a cube when the press has its hands full)
        let y = if self.rules.full { [0.14, 0.50, 0.60] } else { [0.10, 0.26, 0.36] };
        if x < y[0] { vec!["jaws"] } else if x < y[1] { vec!["shredder"] } else if x < y[2] { vec!["hopper"] } else { vec!["cuber"] }
    }
    /// So many are on their way to a station, or stand before it: empty frames, whoever hangs in one, heads. (What lies on belts comes of itself.)
    fn coming(&self, g: &Graph) -> Vec<[u8; 3]> {
        let mut v = vec![[0u8; 3]; g.posts.len()];
        for t in &self.flow.toks { if let (Some(s), Where::On(_), Some(k)) = (t.to, t.at, Self::class(t.c.slip())) { v[s as usize][k] += 1; } }
        v
    }
    fn class(d: &Docket) -> Option<usize> {
        match d.what { What::Frame => Some(0), What::Body | What::Trunk if d.framed => Some(1), What::Head => Some(2), _ => None }
    }
    /// How many may be on their way to a station at once. One of the places at a gate is kept for whoever has somebody in them.
    fn most(&self, id: &str, d: &Docket) -> u8 {
        let n = match (id, d.what) {
            ("vault", _) => 30,
            ("jaws" | "shredder" | "cuber" | "furnace" | "forge", What::Head) => 5,
            ("headline", _) => 8,
            ("exam" | "wipe" | "quiet" | "graft" | "copyist", _) => 4,
            (_, What::Head) => 1,
            // (one of the places at a gate is kept for whoever has somebody in them)
            (_, _) if d.some => 2,
            _ => 1,
        };
        // (it is far from one bay to the next, and nobody is to stand there with a hand on the lever and wait: at full stretch there is always one more on the way)
        // (and it is a long way down to the press, and it is not long at work with anybody)
        // (and the second of two bays is there for whoever would have to wait at the first)
        // (and whoever has been all the way round once already, and nobody has said a word to them, goes in before anybody who has only just come)
        let passed = matches!(id, "strip" | "sorter") && d.some && d.rounds > 0;
        if self.rules.full && d.framed { n + (id != "undoer.a" || !self.rules.two) as u8 + (id == "cuber") as u8 + passed as u8 } else { n }
    }
    /// It is told where to go, if there is anywhere, and room there. Says whether. On the Line nobody is called from further off than [`CALL`]: whoever is on the
    /// other side of the house would keep a place that others go past.
    fn sends(&mut self, g: &Graph, id: Tok, coming: &mut [[u8; 3]]) -> bool {
        let t = self.flow.tok(id);
        let d = t.c.slip();
        let from = match t.at { Where::On(t) => Some(t), _ => None };
        let class = Self::class(d);
        let gone = self.flow.along(id).map_or(0, |a| a.1 as u64);
        let mut v = self.next_for(d);
        // (where there is something on every peg, whatever was to be hung there goes the way of the rest: nobody is to hang on the Line for it, there are not so many frames)
        let pegs = g.st("pegs");
        if v == ["pegs"] && self.flow.kept(pegs).count() + coming[pegs as usize][1] as usize >= g.posts[pegs as usize].keeps as usize { v = self.ends_below(d, &|tag| self.dice(d.lot as u64, tag)); }
        // (whoever has come out of the hatch behind the wall, or out of the mouth of the copyist, and is still to be shown to somebody who is up on the ring, does not get there any more: there is a press down here, and teeth)
        if d.what == What::Head && from.is_some_and(|t| !v.iter().filter_map(|s| g.find(s)).any(|s| g.gets(t, s))) { v = vec!["cuber", "jaws", "shredder", "furnace"]; }
        let to = v.into_iter().filter_map(|s| g.find(s)).find(|s| {
            let post = &g.posts[*s as usize];
            // (whoever has been paid for is called from wherever they are, and has not got to go round once more because somebody else is before them)
            if d.errand == Errand::Owner { return from.is_none_or(|t| g.gets(t, *s)); }
            let near = match (class, from) { (Some(1), Some(t)) => g.far(t, *s).is_some_and(|f| f + g.ways[t as usize].um as u64 <= CALL + gone), (_, Some(t)) => g.gets(t, *s), _ => true };
            near && class.is_none_or(|k| coming[*s as usize][k] < self.most(post.id, d)) && (post.id != "pegs" || self.flow.kept(*s).count() + (coming[*s as usize][1] as usize) < post.keeps as usize)
        });
        let Some(s) = to else { return false };
        if let Some(k) = class { coming[s as usize][k] += 1; }
        self.flow.tok_mut(id).to = Some(s);
        true
    }

    // ------------------------------------------------------------- every five seconds

    /// Who is called: whoever has been begun goes on to what is next for them; and if more hang on the Line than are to hang there, the one that has hung there
    /// longest is begun, of those for whom there is room.
    pub fn calls(&mut self, g: &Graph) {
        // (there everybody is asked at every switch)
        if g.gears.is_some() { return; }
        // ---- whoever has gone past where they were expected, for there was no room before it, is not expected there any more: it would be all the way round again
        let past: Vec<Tok> = self.flow.toks.iter().filter(|t| {
            let (Some(s), Where::On(w), Some(1)) = (t.to, t.at, Self::class(t.c.slip())) else { return false };
            if t.c.slip().errand == Errand::Owner { return false; }
            let w = (w, &g.ways[w as usize]);
            matches!(w.1.to, End::Node(_)) && w.1.kind == Kind::Rail && g.far(w.0, s).is_none_or(|f| f + w.1.um as u64 > CALL + self.flow.along(t.id).map_or(0, |a| a.1 as u64))
        }).map(|t| t.id).collect();
        for id in past { self.flow.tok_mut(id).to = None; }
        let mut coming = self.coming(g);
        let pegs = g.st("pegs");
        self.rules.crammed = self.flow.kept(pegs).count() + 4 > g.posts[pegs as usize].keeps as usize;
        self.rules.two = g.find("undoer.b").is_some();
        // ---- somebody stands upstairs with their hand out. Then a bell rings all the way down, and the whole Line goes three times as fast until they are up
        let paid = |t: &Token<C>| { let d = t.c.slip(); d.errand == Errand::Owner && d.framed && matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Rail) };
        self.flow.rush = if self.flow.toks.iter().any(paid) { RUSH } else { 0 };
        // ---- empty frames go home, as many as the wheel has room for
        let hang = g.st("hang");
        let wheel = self.flow.kept(hang).count() + coming[hang as usize][0] as usize;
        let mut want = (g.posts[hang as usize].keeps as usize).saturating_sub(1 + wheel);
        if want > 0 {
            let mut v: Vec<(u64, Tok)> = self.flow.toks.iter().filter(|t| t.to.is_none() && t.c.slip().what == What::Frame).filter_map(|t| { let Where::On(w) = t.at else { return None }; Some((g.far(w, hang)? + g.ways[w as usize].um as u64 - self.flow.along(t.id)?.1 as u64, t.id)) }).collect();
            v.sort_unstable();
            for (_, id) in v { if want == 0 { break; } self.flow.tok_mut(id).to = Some(hang); want -= 1; }
        }
        // ---- whoever knows where to
        let ids: Vec<Tok> = self.flow.toks.iter().filter(|t| t.to.is_none() && matches!(t.at, Where::On(w) if matches!(g.ways[w as usize].to, End::Node(_))) && t.c.slip().what != What::Frame).map(|t| t.id).collect();
        for id in ids { self.sends(g, id, &mut coming); }
        // ---- and who has hung there long enough
        for some in [true, false] {
            // (at full stretch those who are under way are to be seen on the Line as it is, and nobody has to hang there for it)
            let keep = if self.rules.full { 2 } else { self.rules.keep[!some as usize] as usize };
            let mut over = self.waiting(some).saturating_sub(keep);
            if over == 0 { continue; }
            let mut v: Vec<(Ms, Tok)> = self.flow.toks.iter().filter(|t| t.to.is_none() && matches!(t.at, Where::On(_))).filter_map(|t| { let d = t.c.slip(); (d.framed && !d.begun && d.some == some && !matches!(d.letter, Letter::K | Letter::None) && matches!(d.what, What::Body | What::Trunk)).then_some((d.since, t.id)) }).collect();
            v.sort_unstable();
            for (_, id) in v {
                self.flow.tok_mut(id).c.slip_mut().begun = true;
                if self.sends(g, id, &mut coming) { over -= 1; if over == 0 { break; } } else { self.flow.tok_mut(id).c.slip_mut().begun = false; }
            }
        }
    }
    /// No two bays of one sort do the same thing at the same moment, and nobody does the same twice running, as long as there is anything else worth the while.
    pub fn varies(&self, g: &Graph, s: St, v: &mut Vec<Offer>) {
        let make = g.posts[s as usize].make;
        let other: Vec<&str> = g.posts.iter().enumerate().filter(|(k, p)| *k != s as usize && p.make == make && self.flow.posts[*k].run.is_some()).map(|(k, _)| self.did_last(k as St)).collect();
        for no in [other.as_slice(), &[self.did_last(s)]] {
            let best = v.iter().map(|o| o.weight).fold(0.0, f32::max);
            if v.iter().any(|o| !no.contains(&o.option) && o.weight > 0.12 * best) { v.retain(|o| !no.contains(&o.option)); }
        }
    }
    /// How much longer or shorter a job takes than it has been written: as it is, if nobody waits for it. When three stand at the gate and the shift is behind everything goes a little faster.
    pub fn quicker(&self, g: &Graph, s: St) -> f32 {
        if g.gears.is_some() { return self.flow.pulse.slow(1.0); }
        let wait = g.ways_in(s).map(|t| self.flow.lanes[t as usize].q.len()).sum::<usize>();
        let haste = self.rules.haste.clamp(0.0, 1.0).max(if self.rules.full { 0.8 } else { 0.0 });
        let goes = 1.0 - 0.18 * haste * (wait.saturating_sub(1).min(3) as f32 / 3.0);
        // (everything that is not wanted ends up with one of these two. When there is no end to it they do not look at each of them for so long; and only whoever holds up everybody else is in a hurry:
        // the careful bay takes as long as it takes, and so does the press)
        match g.posts[s as usize].make {
            "stacker" if self.rules.full && wait >= 4 => goes.min(0.66),
            "stacker" if self.rules.full && (wait >= 2 || self.flow.kept(s).count() > self.rules.stack as usize) => goes.min(0.74),
            "vault" if self.rules.full && wait >= 2 => goes.min(0.80),
            // (nobody waits: then they take their time)
            "strip" | "sorter" if self.rules.full && wait < 2 => [1.35, 1.2][wait],
            "weigh" | "receive" | "hang" | "strip" | "sorter" | "vault" | "stacker" | "furnace" | "jaws" | "hopper" | "headline" => goes,
            // (the press and the careful bay are not in a hurry as long as nobody is held up by it)
            // (and where what comes out of it waits for the Mason already, it would only stand there with a finished one: then it takes its time over that)
            "cuber" if self.rules.full && g.find_way("cuber.stacker").is_some_and(|w| self.flow.lanes[w as usize].q.len() >= 4) => 1.6,
            "cuber" if self.rules.full => [1.6, 1.5, 1.35, 1.0][wait.min(3)],
            "undoer" if self.rules.full => [1.5, 1.35, 1.1][wait.min(2)],
            // (nobody stands about in the row: whoever is in it takes the place of somebody who hangs further down)
            "porter" | "magpie" | "rattle" | "locks" => [1.0, 1.0, 0.92, 0.84][wait.min(3)],
            "broker" => [1.0, 0.92, 0.84, 0.76][(wait / 5).min(3)],
            "drain" if self.rules.full && wait > 0 => goes.min(0.92),
            // (as long as so many hang there already with nobody on them the head can stay on a little longer: it is people that hang on the Line, and not what is left of them)
            "header" if self.rules.full => { let [a, b, c] = match self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed && !d.some && matches!(d.what, What::Body | What::Trunk) }).count() { 0..=22 => [1.35, 1.2, 1.0], 23..=30 => [1.55, 1.45, 1.35], _ => [1.8, 1.75, 1.7] }; [a, b, c][wait.min(2)] },
            _ if self.rules.full => if wait == 0 { 1.2 } else { 1.0 },
            _ => goes,
        }
    }
    /// How much a sort of station is in want of somebody, 0 .. 1: with nobody in it, and nobody on the way. (Whoever gives out the letters looks up now and then, and sees who stands about.)
    pub fn hungry(&self, g: &Graph, make: &str) -> f32 {
        let (mut n, mut sum) = (0.0f32, 0.0f32);
        for (s, _) in g.posts.iter().enumerate().filter(|p| p.1.make == make) {
            let coming = self.flow.toks.iter().filter(|t| t.to == Some(s as St) && matches!(t.at, Where::On(_)) && t.c.slip().what != What::Frame).count();
            n += 1.0;
            sum += if self.flow.posts[s].run.is_some() { 0.25 } else { 1.0 } * match coming { 0 => 1.0, 1 => 0.4, _ => 0.0 };
        }
        sum / n.max(1.0)
    }
    /// What a house at full stretch is short of, every five seconds: `hall` of them are waiting upstairs already. It is fed as it eats, and no faster: people as long as there are frames for
    /// them, and somebody to take them over the scales; what is nobody's as long as the crop has room for it.
    pub fn runs_low(&self, g: &Graph, hall: usize) -> Low {
        if g.gears.is_some() { return self.runs_low_in_a_great_one(g, hall); }
        let k = self.flow.now / 5000;
        let hang = g.st("hang");
        let on = |id: &str| g.find_way(id).map_or(0, |t| self.flow.lanes[t as usize].q.len());
        let wheel = self.flow.kept(hang).count();
        // (and those who stand in the row behind the scales, or are just being seen to there)
        let row = ROUND.iter().map(|r| on(r[0])).sum::<usize>() + on("locks.receive") + ROW.iter().filter(|r| g.find(r).is_some_and(|s| self.flow.posts[s as usize].run.is_some())).count();
        let coming = hall + on("weigh.receive") + on("receive.hang") + row;
        // (a lorry brings so many as there is time for: whoever finds the gate taken where they go through one's pockets, or before Auntie, is ten or twelve minutes on the way all round the house before they come
        // past it again, and nobody has so much as said a word to them)
        let new = |strip: bool| self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed && d.some && d.letter == Letter::None && d.clipped("strip") == strip }).count();
        // (it is four minutes longer to the hooks by way of the row than straight down: three of those who stand there are not counted, or there is nobody at the hooks in the meantime. More than three make no
        // difference: they all have to go over the same scales, one after the other)
        let (pockets, letter) = (new(false) + coming - row.min(3), new(true));
        let hung = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed && d.some }).count() + coming;
        let nobodys = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed && !d.some && matches!(d.what, What::Body | What::Trunk) && !d.begun }).count();
        Low {
            souls: if hall == 0 && wheel > 1 && pockets < 4 && letter < 5 { (5 - pockets).min(2 + (self.dice(k, 0x71) * 2.0) as usize) as u8 } else { 0 },
            read: if hall == 0 && coming < 3 && wheel > 1 && hung < self.rules.keep[0] as usize { 2 + (hung + 10 < self.rules.keep[0] as usize) as u8 } else { 0 },
            body: wheel > 3 && nobodys < 4 && on("receive.hang") < 2 && self.dice(k, 0x72) < 0.05,
            // (what comes down from the pegs goes the same way, and goes first; and so does what is on its way into the fire)
            load: self.flow.kept(g.st("hopper")).count() + on("yard.hopper") < if self.flow.kept(g.st("pegs")).count() > self.rules.pegs as usize + 5 || on("jaws.furnace") + on("shredder.furnace") + on("hopper.furnace") > 12 { 2 } else { 8 } && self.dice(k, 0x73) < 0.6 && g.find_way("yard.hopper").is_some_and(|t| self.flow.room(g, t)),
        }
    }
    /// Where whoever is only a head goes when nobody wants them and there is no place for them: into the cube, more often than not.
    fn where_heads_go(&self, t: Tok) -> Errand {
        match self.dice(t as u64, 0x41) { x if x < 0.52 => Errand::Cuber, x if x < 0.62 => Errand::Furnace, x if x < 0.78 => Errand::Jaws, _ => Errand::Shredder }
    }
    /// What the house does with what it has, when nobody has asked for anything: walls that are full, limbs nobody wants, a head that has not been looked at.
    pub fn keeps_house(&mut self, g: &Graph) {
        if g.gears.is_some() { return self.keeps_a_great_house(g); }
        let now = self.flow.now;
        // (whoever has a K on them is somebody's, until a certain day: nobody lays a hand on them)
        let free = |w: &Works<C>, s: &str| -> Vec<Tok> { w.kept(g, s).into_iter().map(|k| k.1).filter(|t| { let d = w.flow.tok(*t).c.slip(); d.errand == Errand::None && d.letter != Letter::K }).collect() };
        let send = |w: &mut Works<C>, t: Tok, e: Errand| w.flow.tok_mut(t).c.slip_mut().errand = e;
        // ---- the wall
        if now % if self.rules.full { 60_000 } else { 160_000 } == 0 {
            // (whoever is only to be looked at again has not been asked for by anybody: they are as free as the others)
            let v: Vec<Tok> = self.kept(g, "vault").into_iter().map(|k| k.1).filter(|t| { let d = self.flow.tok(*t).c.slip(); matches!(d.errand, Errand::None | Errand::Look) && d.letter != Letter::K }).collect();
            let looked_at = v.iter().filter(|t| self.flow.tok(**t).c.slip().errand == Errand::Look).count();
            let oldest = |w: &Works<C>, by: fn(&Docket) -> Ms| v.iter().copied().min_by_key(|t| (by(w.flow.tok(*t).c.slip()), *t));
            if v.len() > self.rules.wall as usize {
                if let Some(t) = oldest(self, |d| d.since) { let e = self.where_heads_go(t); send(self, t, e); }
            } else if let Some(t) = oldest(self, |d| d.looked).filter(|t| looked_at == 0 && now > self.flow.tok(*t).c.slip().looked + 2_400_000) { send(self, t, Errand::Look); }
        }
        // ---- and where the wall is as good as full, most of those who still go round are not put up at all: she has them in her hand once, and they are gone by the hatch
        if self.rules.full && now % 10_000 == 0 && self.kept(g, "vault").len() + 4 > self.rules.wall as usize {
            let round = self.flow.toks.iter().filter(|t| matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Cups));
            let v: Vec<Tok> = round.filter(|t| { let d = t.c.slip(); d.what == What::Head && d.errand == Errand::None && d.order == 0 && d.letter != Letter::K && self.next_for(d).first() == Some(&"vault") }).map(|t| t.id).collect();
            for t in v { if self.dice(t as u64, 0x3A) < 0.66 { let e = self.where_heads_go(t); send(self, t, e); } }
        }
        // ---- the pegs: up to the Store what it is short of, down the mouth what nobody has wanted, to old Tom what is bent
        if now % if self.rules.full { 20_000 } else { 60_000 } == 0 {
            let v = free(self, "pegs");
            let limbs: Vec<Tok> = v.iter().copied().filter(|t| self.flow.tok(*t).c.slip().what == What::Limb).collect();
            if self.rules.short > 0 && limbs.len() > 12 { let t = limbs[(self.dice(now, 0x42) * limbs.len() as f32) as usize]; send(self, t, Errand::Store); self.rules.short -= 1; }
            else if v.len() > self.rules.pegs as usize { if let Some(t) = v.iter().copied().min_by_key(|t| { let d = self.flow.tok(*t).c.slip(); (d.grade, d.since, *t) }) { send(self, t, Errand::Mouth); } }
            else if now % 300_000 == 0 { if let Some(t) = limbs.iter().copied().find(|t| { let d = self.flow.tok(*t).c.slip(); d.grade == 2 && !d.clipped("forge") }) { send(self, t, Errand::Forge); } }
        }
        // ---- the stack
        if now % if self.rules.full { 40_000 } else { 120_000 } == 0 {
            let v = free(self, "stacker");
            let old = |w: &Works<C>, some: bool| v.iter().copied().filter(|t| w.flow.tok(*t).c.slip().some == some).min_by_key(|t| (w.flow.tok(*t).c.slip().since, *t));
            // (where there is a queue before the fire they are hoisted up to the front, and lie there for a while in the light)
            let queue = g.find_way("stacker.furnace").map_or(0, |w| self.flow.lanes[w as usize].q.len()) >= 2 && self.kept(g, "yard").len() < 16;
            if v.len() > self.rules.stack as usize { if let Some(t) = old(self, false).or(old(self, true)) { send(self, t, if queue { Errand::Yard } else { Errand::Furnace }); } }
            else if v.len() > 8 && now % 600_000 == 0 { let x = self.dice(now, 0x43); let t = v[(self.dice(now, 0x44) * v.len() as f32) as usize]; if x < 0.30 { send(self, t, Errand::Yard) } else if x < 0.72 && !self.flow.tok(t).c.slip().clipped("forge") { send(self, t, Errand::Forge) } }
        }
        // ---- the yard in front has only so much room
        let yard = free(self, "yard");
        if yard.len() > if self.rules.full { 10 } else { 18 } { let t = yard[0]; send(self, t, Errand::Hopper); }
        // ---- the egg, at the end of a good shift
        if now % 800_000 == 400_000 && self.dice(now, 0x45) > 0.35 + 0.6 * self.rules.mercy {
            let v: Vec<Tok> = free(self, "vault").into_iter().filter(|t| { let d = self.flow.tok(*t).c.slip(); d.on && !d.clipped("forge") }).collect();
            if v.len() > 10 { let t = v[(self.dice(now, 0x46) * v.len() as f32) as usize]; send(self, t, Errand::Forge); }
        }
    }

    // ------------------------------------------------------------- without a machine

    /// What needs nobody's hand: frames run on to the wheel, limbs are hung on their pegs, what falls on a heap lies there, and what comes up to the Store is there.
    pub fn settles(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
        if g.gears.is_some() { return self.settles_in_a_great_one(g, s); }
        let mut out = vec![];
        let post = &g.posts[s as usize];
        let room = |w: &Works<C>| w.flow.kept(s).count() < post.keeps as usize;
        let door = self.flow.at_door(g, s);
        let mut moved = false;
        for (t, id) in door {
            let way = g.ways[t as usize].id.as_str();
            let what = self.flow.tok(id).c.slip().what;
            let keep = match (post.id, way) {
                ("store", _) => { out.push(Left::Store(self.flow.gone(id))); moved = true; continue }
                ("hang", "forge.hang") => { out.push(Left::Used(self.flow.gone(id))); moved = true; continue }
                // (somebody who was in somebody else's bag stands on the counter upstairs, and waits like all the others)
                ("weigh", "broker.hall") => { out.push(Left::Hall(self.flow.gone(id))); moved = true; continue }
                ("hang", _) => what == What::Frame,
                ("pegs", "in.pegs") => {
                    // (a trunk is taken out of its frame, and the frame goes on)
                    let on = g.tr("out.pegs");
                    if !room(self) || !self.flow.room(g, on) || !self.flow.clear(g, on) { continue; }
                    if self.flow.tok(id).c.slip().framed { let f = self.frame(); self.flow.put(f, on); self.flow.tok_mut(id).c.slip_mut().framed = false; }
                    true
                }
                // (what falls on the heap is one with what lies there)
                ("magnet", _) if what == What::Load => {
                    let on = self.flow.kept(s).find(|(_, t)| { let d = t.c.slip(); d.what == What::Load && d.grams < 160_000 }).map(|k| k.1.id);
                    if let Some(on) = on { let c = self.flow.gone(id); self.flow.tok_mut(on).c.joins(c); moved = true; continue; }
                    true
                }
                ("pegs", _) | ("yard", _) | ("magnet", _) => true,
                ("hopper", w) => w != "in.hopper",
                _ => false,
            };
            if !keep || !room(self) { continue; }
            // (what falls into the crop falls on top of whoever lies in it)
            let top = self.flow.kept(s).map(|k| k.0 + 1).max().filter(|n| post.id == "hopper" && *n < post.keeps);
            self.keep(s, id, top);
            moved = true;
        }
        // ---- whoever stands at a gate and has no business there any more, by what the docket says now, goes on as they came
        let (gate, on) = (g.find_way(&format!("in.{}", post.id)), g.find_way(&format!("out.{}", post.id)));
        if let (Some(gate), Some(on)) = (gate, on) {
            if let Some(id) = self.flow.first(g, gate).filter(|_| !matches!(post.id, "hang" | "pegs")) {
                let d = self.flow.tok(id).c.slip();
                if (d.framed && !self.next_for(d).contains(&post.id) || d.what == What::Frame) && self.flow.room(g, on) && self.flow.clear(g, on) {
                    self.flow.put(id, on);
                    self.flow.tok_mut(id).to = None;
                    let mut coming = self.coming(g);
                    if self.flow.tok(id).c.slip().framed { self.sends(g, id, &mut coming); }
                    moved = true;
                }
            }
        }
        // ---- and off again, whatever has been fetched off a peg or out of the yard
        if matches!(post.id, "pegs" | "yard") {
            for (_, id) in self.kept(g, post.id) {
                // (whoever lies out in front and has been paid for has not far to go: they are lifted over the counter from there)
                if post.id == "yard" && matches!(self.flow.tok(id).c.slip().errand, Errand::Owner | Errand::Store) { out.push(Left::Store(self.flow.gone(id))); moved = true; continue; }
                let way = match (post.id, self.flow.tok(id).c.slip().errand) {
                    ("pegs", Errand::Store) => "pegs.store", ("pegs", Errand::Rebuild) => "pegs.rebuild", ("pegs", Errand::Forge) => "pegs.forge",
                    ("pegs", Errand::Mouth | Errand::Hopper) => "pegs.mouth", ("yard", Errand::Hopper) => "yard.hopper",
                    _ => continue,
                };
                let t = g.tr(way);
                if !self.flow.room(g, t) || !self.flow.clear(g, t) { continue; }
                self.flow.put(id, t);
                self.flow.tok_mut(id).to = Some(match way { "pegs.mouth" => g.st("hopper"), _ => match g.ways[t as usize].to { End::At(s) => s, End::Node(_) => g.st("hopper") } });
                if post.id == "yard" { self.flow.tok_mut(id).c.slip_mut().errand = Errand::None; }
                moved = true;
            }
        }
        // ---- parts that lie before the rebuilder for somebody who is not coming any more are carried back
        if post.id == "rebuild" {
            let pegs = g.st("pegs");
            let q: Vec<Tok> = self.flow.lanes[g.tr("pegs.rebuild") as usize].q.iter().map(|q| q.0).collect();
            for id in q {
                let o = self.flow.tok(id).c.slip().order;
                let wanted = self.flow.toks.iter().any(|t| { let d = t.c.slip(); d.order == o && d.errand == Errand::Rebuild && matches!(d.what, What::Head | What::Body) });
                if !wanted && self.flow.kept(pegs).count() < g.posts[pegs as usize].keeps as usize { let d = self.flow.tok_mut(id).c.slip_mut(); (d.errand, d.order) = (Errand::None, 0); self.keep(pegs, id, None); }
            }
        }
        if moved { self.flow.nudge(s); }
        out
    }
    /// It stays here, in that place or in the first that is free.
    pub fn keep(&mut self, s: St, id: Tok, place: Option<u16>) {
        self.flow.lift(id);
        let n = place.filter(|n| !self.flow.kept(s).any(|k| k.0 == *n)).unwrap_or_else(|| self.flow.free_place(s));
        let t = self.flow.tok_mut(id);
        (t.at, t.to) = (Where::Kept(s, n), None);
    }
    pub(crate) fn frame(&mut self) -> Tok {
        let mut c = C::default();
        *c.slip_mut() = Docket { what: What::Frame, ..Docket::default() };
        self.flow.add(Where::Floor, None, c)
    }

    // ------------------------------------------------------------- what may be begun

    /// All that a station could begin now, with whoever stands at its doors or is kept there, as far as there is room for what will come out of it.
    pub fn offers(&self, g: &Graph, s: St) -> Vec<Offer> {
        self.offers_to(g, s, false)
    }
    /// The same for somebody who has their own hand on the lever (`hand`): what the house does only now and then, when its dice say so, can be had by them whenever there is anything to do it to.
    pub fn offers_to(&self, g: &Graph, s: St, hand: bool) -> Vec<Offer> {
        if g.gears.is_some() { return self.offers_in_a_great_one(g, s, hand); }
        let post = &g.posts[s as usize];
        let mut k = Desk { w: self, g, id: post.id, make: post.make, door: self.flow.at_door(g, s), v: vec![] };
        let me = format!("in.{}", post.id);
        let rail = k.rail();
        // (a frame out of which somebody has been had on the way is nobody's business but the wheel's)
        let on = k.at(&me).filter(|t| k.d(*t).what != What::Frame);
        let b = |x: bool| x as u8 as f32;
        match post.id {
            "weigh" => if let Some(t) = k.at("receive.weigh") { k.add("back", 1.0, &[t], &[]); },
            "receive" => {
                // (whoever comes up again goes first. But when there is no room for them upstairs, whoever comes in is let by: the scales are not free before those have gone, and both would wait for ever)
                if let Some(o) = k.at("hang.receive").and_then(|t| k.add("back", 1.0, &[t], &[("receive.weigh", 1)])) { o.kind = 1; return k.v; }
                // (they come down two ways, and whoever came over the scales first goes first)
                let Some(t) = ["locks.receive", "weigh.receive"].into_iter().filter_map(|w| k.at(w)).min_by_key(|t| (k.d(*t).since, *t)) else { return k.v };
                let d = k.d(t).clone();
                let to = [("receive.hang", 1)];
                k.add("floor", if d.big() { 4.0 } else { 0.0 }, &[t], &to);
                k.add("walk", 1.2 * b(d.walks && d.on && !d.big()), &[t], &to);
                k.add("lay", b(!d.big()), &[t], &to);
            }
            "hang" => {
                let full = self.flow.kept(s).count() >= post.keeps as usize;
                if let Some(t) = on.filter(|t| k.d(*t).what != What::Frame && !full) {
                    let front = k.d(t).errand == Errand::Owner;
                    if let Some(o) = k.add("down", 3.0, &[t], &[(if front { "hang.receive" } else { "hang.store" }, 1)]) { o.kind = if front { 1 } else { 2 }; }
                    if !k.v.is_empty() { return k.v; }
                }
                let Some(t) = k.at("receive.hang") else { return k.v };
                // (whoever is hung up needs a frame off the wheel)
                let Some((_, f)) = self.kept(g, "hang").into_iter().find(|f| self.flow.tok(f.1).c.slip().what == What::Frame) else { return k.v };
                let d = k.d(t).clone();
                let to = [(rail.as_str(), 1)];
                k.add("upright", 1.0 * b(d.arms()), &[t], &to);
                k.add("narrow", (0.35 + 0.8 * b(!d.some)) * b(d.arms()), &[t], &to);
                k.add("basket", b(!d.arms()), &[t], &to);
                for o in &mut k.v { o.things = vec![(ASIDE, f)]; }
            }
            "strip" => if let Some(t) = on {
                let d = k.d(t).clone();
                if d.errand == Errand::Owner { k.add("return", 1.0, &[t], &[(&rail, 1)]); return k.v; }
                for (o, w, n) in [("list", 1.0, 3), ("sack", 0.6, 1), ("search", 0.5, 3), ("keep", 0.3, 3)] { k.add(o, w, &[t], &[(&rail, 1), ("strip.store", n)]); }
            },
            "sorter" => if let Some(t) = on {
                let d = k.d(t).clone();
                let to = [(rail.as_str(), 1)];
                let new = d.letter == Letter::None;
                k.add("full", if new { 1.2 } else { 0.1 }, &[t], &to);
                k.add("glance", if new { 0.45 } else { 1.2 }, &[t], &to);
                k.add("wanted", 0.25 * b(new && d.limbs() > 0), &[t], &to);
                k.add("plead", if new { 0.12 } else { 0.6 } * b(d.some && d.on && d.once & once::PLEADED == 0), &[t], &to);
            },
            "gills" => if let Some(t) = on {
                let d = k.d(t).clone();
                let to = [(rail.as_str(), 1)];
                if d.letter == Letter::W || d.errand == Errand::Store { k.add("polish", 1.0, &[t], &to); return k.v; }
                k.add("rinse", 1.0, &[t], &to);
                k.add("lye", if d.soil >= 9 { 1.5 } else { 0.25 }, &[t], &to);
            },
            "interview" => if let Some(t) = on {
                let staff = k.d(t).letter == Letter::S;
                let to = [(rail.as_str(), 1)];
                for (o, w) in [("particulars", 1.0), ("else", 0.8), ("skills", if staff { 6.0 } else { 0.4 }), ("sane", 0.6), ("statement", 0.6)] { k.add(o, w, &[t], &to); }
            },
            "undoer.a" | "undoer.b" => if let Some(t) = on {
                let n = k.d(t).limbs() as usize;
                let belt = format!("{}.belt", post.id);
                let one = k.d(t).how == "one";
                for (o, w) in [("whole", 1.0), ("quick", if self.rules.full { 0.25 } else { 0.45 }), ("asleep", 0.2), ("drawing", 0.4)] { k.add(o, w * b(!one), &[t], &[(&rail, 1), (&belt, n)]); }
                // (whatever somebody has ordered; or only the one of them, and then they are hung up again, and have all the way round to think about the others)
                // (where there are two bays, one after the other, the first of them leaves something for the second)
                let more = if me == "in.undoer.a" && g.find("undoer.b").is_some() && !k.d(t).clipped("undoer") { 3.2 } else { 1.1 };
                k.add("one", if one { 1.0 } else { more * b(self.rules.full && n > 1 && k.d(t).some && k.d(t).on) }, &[t], &[(&rail, 1), (&belt, 1)]);
            },
            "pull" => if let Some(t) = on {
                let n = k.d(t).limbs() as usize;
                for (o, w) in [("four", 1.0), ("turns", 0.7), ("stretch", 0.5), ("bet", 0.4), ("bolts", 0.15)] { k.add(o, w, &[t], &[(&rail, 1), ("pull.mouth", n)]); }
            },
            "header" => if let Some(t) = on {
                let d = k.d(t).clone();
                if d.what == What::Trunk {
                    // (it waits for the head that is on its way up to it)
                    if let Some(h) = k.at("cup.header") { k.add("rejoin", 1.0, &[t, h], &[(&rail, 1)]); }
                    return k.v;
                }
                for (o, w) in [("clean", 1.0), ("ring", 0.6), ("blade", 0.6), ("draw", 0.25)] { k.add(o, w, &[t], &[(&rail, 1), ("riser", 1)]); }
            },
            "drain" => if let Some(t) = on {
                let d = k.d(t).clone();
                let to = [(rail.as_str(), 1)];
                if matches!(d.errand, Errand::Owner | Errand::Store) || d.letter == Letter::S { k.add("fill", 1.0, &[t], &to); return k.v; }
                k.add("oil", 1.0, &[t], &to);
                k.add("low", 0.5 * b(d.some && d.on), &[t], &to);
                k.add("dry", 0.5, &[t], &to);
                let q = k.queue(&me);
                if let [a, c, ..] = q[..] { if k.d(a).what == What::Body && k.d(c).what == What::Body { k.add("give", 0.8, &[a, c], &[(&rail, 2)]); } }
            },
            "lamps" => if let Some(t) = on {
                let to = [(rail.as_str(), 1)];
                if matches!(k.d(t).errand, Errand::Owner | Errand::Store) { k.add("fill", 1.0, &[t], &to); return k.v; }
                for (o, w) in [("cell", 1.0), ("slow", 0.5), ("hall", 0.5)] { k.add(o, w, &[t], &to); }
            },
            "unwind" => if let Some(t) = on {
                let d = k.d(t).clone();
                let to = [(rail.as_str(), 1)];
                if d.errand == Errand::Owner { k.add("rewind", 1.0, &[t], &to); return k.v; }
                k.add("hands", 0.7 * b(d.has & 0b111100 != 0), &[t], &to);
                k.add("all", 1.0, &[t], &to);
                k.add("still", 0.5 * b(d.some && d.on), &[t], &to);
                k.add("numb", 0.15 * b(d.some && d.on), &[t], &to);
            },
            "headline" => {
                // (one step of an eighth for all who are on it; whoever is new gets on at the first place, whoever is at the last gets off)
                let mut v = self.kept(g, "headline");
                let off = v.iter().any(|x| x.0 == 7);
                if let Some(t) = on.filter(|_| v.iter().all(|x| x.0 != 0)) { v.push((0, t)); }
                if v.is_empty() { return k.v; }
                v.sort_unstable();
                let toks: Vec<Tok> = v.iter().map(|x| x.1).collect();
                let many = v.iter().fold(0, |m, x| m | 1 << x.0);
                let step = (self.steps % 8) as u8;
                for (o, w) in [("round", 1.0), ("rinse", 0.12), ("express", 0.12 + 0.5 * b(v.len() > 5)), ("again", 0.04)] { if let Some(o) = k.add(o, w, &toks, &[("out.headline", off as usize)]) { (o.many, o.kind) = (many, step); } }
            }
            "exam" => if let Some(t) = on {
                let again = k.d(t).clipped("exam");
                // (which of the five lamps is lit when it is over: where they will go)
                let mut d = k.d(t).clone();
                d.clip("exam");
                if d.errand == Errand::Look { d.errand = Errand::None; }
                let lamp = match self.next_for(&d).first().copied() {
                    Some("graft") => 1,
                    Some("wipe") => 2,
                    Some("jaws" | "shredder" | "furnace") => 4,
                    _ if matches!(d.errand, Errand::Store | Errand::Owner | Errand::Copy) => 3,
                    _ => 0,
                };
                for (o, w) in [("sight", if again { 0.4 } else { 1.0 }), ("voice", 0.5), ("past", if again { 0.3 } else { 0.7 }), ("price", if again { 1.0 } else { 0.5 })] { if let Some(o) = k.add(o, w, &[t], &[(&rail, 1)]) { o.kind = lamp; } }
            },
            "wipe" => if let Some(t) = on {
                if k.d(t).how == "back" { k.add("back", 1.0, &[t], &[(&rail, 1)]); return k.v; }
                for (o, w) in [("days", 1.0), ("name", 0.5), ("trade", 0.45), ("all", 0.35), ("show", 0.15)] { k.add(o, w, &[t], &[(&rail, 1)]); }
            },
            "quiet" => if let Some(t) = on {
                let d = k.d(t).clone();
                let to = [(rail.as_str(), 1)];
                k.add("wake", b(!d.on), &[t], &to);
                k.add("tell", 0.3 * b(!d.on && d.errand == Errand::None), &[t], &to);
                for (o, w) in [("sleep", 1.0), ("key", 0.6), ("doze", 0.2)] { k.add(o, w * b(d.on), &[t], &to); }
            },
            "vault" => {
                if let Some(t) = on {
                    // (whoever is only passing through is not put away first)
                    let e = k.d(t).errand;
                    if let Some((way, n)) = Self::hatch(e) { if let Some(o) = k.add("fetch", 2.0, &[t], &[(way, 1)]) { (o.kind, o.place) = (n, station::vault::BY_THE_RING); } if !k.v.is_empty() { return k.v; } }
                    if (self.flow.kept(s).count()) < post.keeps as usize { let n = self.flow.free_place(s); if let Some(o) = k.add("put", 1.0, &[t], &[]) { o.place = n.min(255) as u8; } }
                    if !k.v.is_empty() { return k.v; }
                }
                // ---- nobody to be put away: whoever has been asked for is had out
                let mut v: Vec<(u32, Tok, Errand, u16)> = self.flow.kept(s).filter_map(|(n, t)| { let d = t.c.slip(); (d.errand != Errand::None).then_some((if d.order == 0 { u32::MAX } else { d.order }, t.id, d.errand, n)) }).collect();
                v.sort_unstable_by_key(|x| (x.0, x.1));
                for (_, t, e, n) in v {
                    let (way, kind) = Self::hatch(e).unwrap_or(("out.vault", 0));
                    if let Some(o) = k.add("fetch", 1.0, &[t], &[(way, 1)]) { (o.kind, o.place) = (kind, n.min(255) as u8); break; }
                }
                // ---- and in between she sees to the rows
                let v: Vec<(u16, Tok)> = self.flow.kept(s).map(|(n, t)| (n, t.id)).collect();
                if k.v.is_empty() && v.len() > 6 && (hand || self.dice(self.flow.now / 5000, 0x51) < 0.02 + 0.03 * (1.0 - self.rules.haste)) {
                    let (n, t) = v[(self.dice(self.flow.now, 0x52) * v.len() as f32) as usize % v.len()];
                    let there = |n: u16| v.iter().find(|x| x.0 == n).map(|x| x.1);
                    let row = row_of(post.long, n);
                    if let Some(o) = k.add("call", 1.0, &[], &[]) { (o.place, o.many) = (n as u8, row.iter().enumerate().filter(|x| there(*x.1).is_some()).fold(0, |b, x| b | 1 << x.0)); }
                    // (two who have got used to one another: one of them is hung somewhere else, as far off as there is a place)
                    let beside = row.iter().position(|x| *x == n).is_some_and(|i| [i.wrapping_sub(1), i + 1].iter().any(|j| row.get(*j).is_some_and(|n| there(*n).is_some())));
                    let far = (0..post.keeps).filter(|x| there(*x).is_none()).max_by_key(|x| x.abs_diff(n)).unwrap_or(n);
                    if let Some(o) = k.add("part", if beside { 0.6 } else { 0.0 }, &[t], &[]) { o.place = far as u8; }
                    // (and three who hang beside each other)
                    let three: Vec<(u16, Tok)> = (n / 3 * 3..n / 3 * 3 + 3).filter_map(|x| Some((x, there(x)?))).collect();
                    let who: Vec<Tok> = three.iter().map(|x| x.1).collect();
                    let many = three.iter().fold(0, |b, x| b | 1 << (x.0 % 3));
                    for (o, w) in [("wall", 0.4), ("dark", 0.3)] { if let Some(o) = k.add(o, w, &who, &[]) { (o.place, o.many) = (n as u8, many); } }
                }
            }
            "graft" => if let Some(t) = on {
                let how = k.d(t).how.clone();
                for (o, w) in [("pot", 1.0), ("two", 0.12)] { if how.is_empty() || how == o { k.add(o, if how == o { 1.0 } else { w }, &[t], &[("graft.store", 1)]); } }
                if how == "works" { k.add("works", 1.0, &[t], &[]); }
                if how == "out" { k.add("out", 1.0, &[t], &[(&rail, 1)]); }
            },
            "copyist" => if let Some(t) = on {
                let how = k.d(t).how.clone();
                let o = station::by_id("copyist").and_then(|m| m.options.iter().find(|o| o.id == how).or(m.options.first())).map(|o| o.id);
                if let Some(o) = o { k.add(o, 1.0, &[t], &[("out.copyist", if o == "moved" { 1 } else { 2 }), ("copyist.mouth", (o == "moved") as usize)]); }
            },
            "rebuild" => {
                if let Some(h) = k.at("cup.rebuild") {
                    let order = k.d(h).order;
                    let parts: Vec<Tok> = k.queue("pegs.rebuild").into_iter().filter(|t| k.d(*t).order == order).collect();
                    let more = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.order == order && d.errand == Errand::Rebuild && matches!(d.what, What::Limb | What::Trunk) }).count();
                    if parts.iter().any(|t| k.d(*t).what == What::Trunk) && parts.len() == more {
                        let own = parts.iter().any(|t| k.d(*t).what == What::Trunk && k.d(*t).lot == k.d(h).lot);
                        let things = k.by_seat(&parts);
                        let used = parts.len() as f32;
                        if let Some(o) = k.add(if own { "own" } else { "odd" }, 1.0 + 0.0 * used, &[h], &[("rebuild.store", 1)]) { o.things = things; }
                    }
                    if !k.v.is_empty() { return k.v; }
                }
                if let Some(t) = on {
                    if k.d(t).letter == Letter::S { k.add("offer", 1.0, &[t], &[(&rail, 1), ("rebuild.store", 1)]); }
                    else {
                        let order = k.d(t).order;
                        let parts: Vec<Tok> = k.queue("pegs.rebuild").into_iter().filter(|t| k.d(*t).order == order).take(1).collect();
                        if let Some(p) = parts.first() { if let Some(o) = k.add("limb", 1.0, &[t], &[(&rail, 1)]) { o.things = vec![(0, *p)]; } }
                    }
                }
            }
            // (what has been picked out of the crop does not lie there all day for what comes down by the chutes)
            "scullery" => if let Some(t) = k.at("hopper.wash").filter(|_| self.dice(self.flow.now / 5000, 0x5C) < 0.20).or(k.at("parts.wash")).or(k.at("pegs.wash")).or(k.at("hopper.wash")) {
                let d = k.d(t).clone();
                // (what the Store is short of goes up at once; the rest next door)
                let up = d.errand == Errand::Store || self.rules.short > 0 && self.dice(t as u64, 0x53) < 0.45 || self.kept(g, "pegs").len() + 1 >= g.posts[g.st("pegs") as usize].keeps as usize;
                let to = [(if up { "wash.store" } else { "wash.pegs" }, 1)];
                for (o, w) in [("wash", 1.0), ("boil", if d.soil >= 7 { 1.2 } else { 0.1 }), ("gloss", if up { 0.4 } else { 0.05 }), ("paint", 0.06)] { if let Some(o) = k.add(o, w, &[t], &to) { o.kind = !up as u8; } }
            },
            "hopper" => {
                if let Some(t) = on {
                    let (kind, way) = self.gullet(g, k.d(t), t);
                    if let Some(o) = k.add("gulp", 2.0, &[t], &[(&rail, 1), (way, 1)]) { o.kind = kind; }
                    k.lies(s);
                    return k.v;
                }
                let v = self.kept(g, "hopper");
                let Some((n, t)) = v.first().copied() else { return k.v };
                let d = k.d(t).clone();
                let (kind, way) = self.gullet(g, &d, t);
                if let Some(o) = k.add("gulp", 1.0, &[t], &[(way, 1)]) { (o.kind, o.place) = (kind, n as u8); }
                // (several at once, if they are loads and limbs and go the same way)
                let same: Vec<Tok> = v.iter().map(|x| x.1).filter(|x| { let e = k.d(*x); !e.some && matches!(e.what, What::Limb | What::Load) && self.gullet(g, e, *x).0 == kind }).take(4).collect();
                if same.len() > 1 && same[0] == t { if let Some(o) = k.add("bolt", 0.3 + 1.2 * b(v.len() > 14), &same, &[(way, same.len())]) { (o.kind, o.place) = (kind, n as u8); } }
                if d.what == What::Limb && d.grade >= 3 { if let Some(o) = k.add("pick", 1.5, &[t], &[("hopper.wash", 1)]) { o.place = n as u8; } }
                if v.len() > 4 && (hand || self.dice(self.flow.now / 5000, 0x58) < 0.008) { k.add("cough", 3.0, &[], &[]); }
                // (there is somebody in it who ought not to be, or so it says on the list)
                if v.iter().any(|x| k.d(x.1).some) && (hand || self.dice(self.flow.now / 5000, 0x59) < 0.010) { k.add("hold", 3.0, &[], &[]); }
                k.lies(s);
            }
            "jaws" => {
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    let to = k.or_furnace("jaws");
                    let up = d.some as usize;
                    k.add("crack", if d.big() { 3.0 } else { 0.0 }, &[t], &[(&rail, 1), (to, 1), ("jaws.wanted", up)]);
                    k.add("chew", b(!d.big() || !d.some), &[t], &[(&rail, 1), (to, 1), ("jaws.wanted", up)]);
                    k.add("first", 0.06 * b(d.some), &[t], &[(&rail, 1), (to, 1)]);
                    k.add("gum", 0.10 * b(d.some && d.on && d.once & once::GUMMED == 0), &[t], &[(&rail, 1)]);
                    if !k.v.is_empty() { return k.v; }
                }
                let to = k.or_furnace("jaws");
                if let Some(t) = k.at("drop.jaws") { k.add("first", 1.0, &[t], &[(to, 1)]); }
                else if let Some(t) = k.at("hopper.jaws") { k.add("feed", 1.0, &[t], &[(to, 1)]); }
            }
            "shredder" => {
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    let to = k.or_furnace("shredder");
                    k.add("feet", if d.some { 0.10 } else { 1.0 }, &[t], &[(&rail, 1), (to, 1)]);
                    k.add("head", 0.05 * b(d.some), &[t], &[(&rail, 1), (to, 1)]);
                    k.add("knees", 0.25 * b(d.some && d.on && d.has & 0b110000 == 0b110000 && d.once & once::KNEES == 0), &[t], &[(&rail, 1), (to, 1)]);
                    k.add("spare", b(d.some), &[t], &[(&rail, 1), (to, 1), ("shredder.wanted", 1)]);
                    if !k.v.is_empty() { return k.v; }
                }
                let to = k.or_furnace("shredder");
                if let Some(t) = k.at("drop.shredder") { k.add("head", 1.0, &[t], &[(to, 1)]); }
                else if let Some(t) = k.at("hopper.shredder") { k.add("load", 1.0, &[t], &[(to, 1)]); }
            }
            "cuber" => {
                // (what lies on the belt has to go as well, whoever hangs at the gate: when it is full nothing goes down the crop any more)
                let heap = k.queue("belt.cuber");
                let old = heap.first().is_some_and(|t| k.d(*t).looked + 480_000 < self.flow.now) && self.dice(self.flow.now / 5000, 0x5D) < 0.25;
                let full = (heap.len() >= 6 || old) && self.did_last(s) != "bits" && heap.iter().take(5).all(|t| !k.d(*t).some);
                if let Some(t) = on.filter(|_| !full) {
                    let d = k.d(t).clone();
                    let to = [(rail.as_str(), 1), ("cuber.stacker", 1)];
                    for (o, w) in [("cube", 1.0), ("slow", if self.rules.full { 1.9 } else { 0.6 } * b(d.some && d.on)), ("twice", if self.rules.full { 1.0 } else { 0.4 }), ("blind", 0.3 * b(d.some))] { k.add(o, w, &[t], &to); }
                    let q = k.queue(&me);
                    if let [a, c, ..] = q[..] { if k.d(a).some && k.d(c).some && !k.d(a).big() && !k.d(c).big() { k.add("pair", 1.4, &[a, c], &[(&rail, 2), ("cuber.stacker", 1)]); } }
                    if !k.v.is_empty() { return k.v; }
                }
                if let Some(t) = k.at("drop.cuber") { k.add("cube", 1.0, &[t], &[("cuber.stacker", 1)]); return k.v; }
                // (what is loose, when there is enough of it for a cube, or when it has lain there for a while; but whoever is somebody by themselves)
                let q = k.queue("belt.cuber");
                if let Some(first) = q.first().copied() {
                    let alone = |t: Tok| k.d(t).some || matches!(k.d(t).what, What::Cube | What::Load);
                    if alone(first) { k.add("cube", 1.0, &[first], &[("cuber.stacker", 1)]); return k.v; }
                    let v: Vec<Tok> = q.iter().copied().take_while(|t| !alone(*t)).take(5).collect();
                    // (while somebody looks it does not wait until it has five of them: two do for a cube)
                    let (few, long) = if self.rules.full { (2, 40_000) } else { (5, 240_000) };
                    if v.len() >= few || k.d(first).looked + long < self.flow.now {
                        let bits = station::by_id("cuber").is_some_and(|m| m.option("bits").is_some());
                        k.add(if bits { "bits" } else { "cube" }, 1.0, &v, &[("cuber.stacker", 1)]);
                    }
                }
            }
            "mangle" => {
                if let Some(t) = on {
                    let flat = k.d(t).clipped("mangle");
                    k.add("once", 0.45 * b(!flat), &[t], &[(&rail, 1)]);
                    k.add("thrice", 1.0, &[t], &[(&rail, 1), ("mangle.stacker", 1)]);
                    return k.v;
                }
                if let Some(t) = k.at("cast.mangle") { k.add("sheet", 1.0, &[t], &[("mangle.stacker", 1)]); return k.v; }
                let q = k.queue("belt.mangle");
                if q.len() >= if self.rules.full { 2 } else { 3 } || q.first().is_some_and(|t| k.d(*t).looked + 150_000 < self.flow.now) { k.add("limbs", 1.0, &q[..3.min(q.len())], &[("mangle.stacker", 1)]); }
            }
            "book" => {
                let hot = k.at("ladle.book");
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    // (they are stood between the pages, and the ladle is waited for)
                    let Some(m) = hot else { return k.v };
                    for (o, w) in [("likeness", b(d.limbs() >= 3)), ("bust", 0.3 + b(d.limbs() < 3))] { if let Some(o) = k.add(o, w, &[t], &[(&rail, 1), ("book.store", 1)]) { o.things = vec![(ASIDE, m)]; } }
                    return k.v;
                }
                // (nobody is on their way: hooks and railings are always wanted)
                let wanted = self.flow.toks.iter().any(|t| t.c.slip().errand == Errand::Book);
                if let Some(m) = hot.filter(|_| !wanted) { for (o, w) in [("iron", 1.0), ("zincs", 0.5)] { k.add(o, w, &[m], &[("book.store", 1)]); } }
            }
            "stacker" => {
                // (the press has the most to send him; but what comes out of the mangle and from old Tom does not lie there all day for it)
                let whose = match self.dice(self.flow.now / 5000, 0x5B) { x if x < 0.70 => ["cuber.stacker", "mangle.stacker", "forge.stacker"], x if x < 0.85 => ["mangle.stacker", "forge.stacker", "cuber.stacker"], _ => ["forge.stacker", "mangle.stacker", "cuber.stacker"] };
                if let Some(t) = whose.into_iter().find_map(|w| k.at(w)) {
                    if self.flow.kept(s).count() < post.keeps as usize {
                        let n = self.flow.free_place(s).min(255) as u8;
                        let ware = k.d(t).what == What::Ware;
                        for (o, w) in [("wall", 1.0), ("blind", 0.25 * b(!ware))] { if let Some(o) = k.add(o, w, &[t], &[]) { o.place = n; } }
                    }
                    if !k.v.is_empty() { return k.v; }
                }
                let mut v: Vec<(u32, Tok, Errand, u16)> = self.flow.kept(s).filter_map(|(n, t)| { let d = t.c.slip(); let e = if d.what == What::Ware { Errand::Store } else { d.errand }; (e != Errand::None).then_some((if d.order == 0 { u32::MAX } else { d.order }, t.id, e, n)) }).collect();
                v.sort_unstable_by_key(|x| (x.0, x.1));
                let yard = g.find("yard").map_or(0, |y| (g.posts[y as usize].keeps as usize).saturating_sub(self.flow.kept(y).count() + g.find_way("stacker.yard").map_or(0, |w| self.flow.lanes[w as usize].q.len())));
                for (_, t, e, n) in v {
                    // (where nothing more goes into the yard he does not stand there with it in his arms: he takes the next)
                    if e == Errand::Yard && yard == 0 { continue; }
                    let (o, way) = match e { Errand::Yard => ("yard", "stacker.yard"), Errand::Furnace | Errand::Hopper | Errand::Jaws => ("fire", "stacker.furnace"), Errand::Forge => ("fetch", "stacker.forge"), _ => ("fetch", "stacker.store") };
                    if let Some(o) = k.add(o, 1.0, &[t], &[(way, 1)]) { (o.place, o.kind) = (n.min(255) as u8, match way { "stacker.furnace" => 1, "stacker.forge" => 2, _ => 0 }); break; }
                }
            }
            "magnet" => {
                let v = self.kept(g, "magnet");
                if let Some((n, t)) = v.iter().copied().find(|x| k.d(x.1).some) {
                    let goes = k.add("one", 1.0, &[t], &[("magnet.hopper", 1)]).map(|o| (o.place, o.kind) = (n as u8, 1)).is_some();
                    // (she has somebody up there with her for a while, and puts them back as they lay)
                    if let Some(o) = k.add("keep", 0.25, &[t], &[]) { (o.place, o.kind) = (n as u8, 1); }
                    if goes && !hand { return k.v; }
                }
                if v.len() >= 2 || v.first().is_some_and(|x| k.d(x.1).looked + 200_000 < self.flow.now) {
                    let q: Vec<Tok> = v.iter().map(|x| x.1).filter(|t| !k.d(*t).some).take(2).collect();
                    let n = q.len();
                    if let Some(o) = k.add("grab", 1.0, &q, &[("magnet.furnace", n)]) { o.place = v[0].0 as u8; }
                }
                if hand || k.v.is_empty() && self.dice(self.flow.now / 5000, 0x54) < 0.05 { for (o, w) in [("sweep", 1.0), ("shake", 0.4)] { k.add(o, w, &[], &[]); } }
            }
            "furnace" => {
                let bath: Vec<(u16, Tok)> = self.kept(g, "furnace");
                let kg: u32 = bath.iter().map(|x| k.d(x.1).grams / 1000).sum();
                let space = (post.keeps as usize).saturating_sub(bath.len());
                // ---- when there is enough in it, it is tapped before anything else goes in
                // (the bigger house has the smaller ladle)
                let enough = match (self.rules.full, g.find("book").is_some()) { (true, true) => 225, (true, false) => 250, _ => 380 };
                if kg >= enough || bath.len() + 4 >= post.keeps as usize || !bath.is_empty() && bath.iter().all(|x| k.d(x.1).looked + 600_000 < self.flow.now) {
                    let v: Vec<Tok> = bath.iter().map(|x| x.1).collect();
                    if let Some(o) = k.add("tap", 1.0, &[], &[("furnace.ladle", 1)]) { o.things = v.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, *t)).collect(); }
                    if !k.v.is_empty() { return k.v; }
                }
                if space == 0 { return k.v; }
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    k.add("door", 1.0, &[t], &[(&rail, 1)]);
                    k.add("turn", 0.12 * b(d.some && d.on && d.once & once::TURNED == 0), &[t], &[(&rail, 1)]);
                    if !k.v.is_empty() { return k.v; }
                }
                // (a head is put in by the door, and so is one cube in three that has somebody in it: the name is read out from the slip. The others go up on the bell with the rest, on top of it,
                // where one can see the whole hall)
                let stood = k.at("stacker.furnace");
                let read = [stood, k.at("hopper.furnace")].into_iter().flatten().find(|t| k.d(*t).some && (!self.rules.full || self.dice(*t as u64, 0x5A) < 0.34));
                if let Some(t) = k.at("drop.furnace").or(read) { k.add("door", 1.0, &[t], &[]); return k.v; }
                // (one at a time who is somebody, and they lie on top)
                let (mut q, mut one) = (vec![], None);
                for (w, most) in [("stacker.furnace", 1), ("magnet.furnace", 6), ("hopper.furnace", 6), ("jaws.furnace", 6), ("shredder.furnace", 6)] {
                    for t in k.queue(w).into_iter().take(most) { if !k.d(t).some { q.push(t); } else if one.is_none() { one = Some(t); } else { break; } }
                }
                q.truncate(6.min(space) - one.is_some() as usize);
                if let Some(t) = one { q.insert(0, t); }
                // (the bell is worth ringing for three; or for one that has lain there for a while)
                if q.len() >= 3 || stood.is_some() || q.iter().any(|t| k.d(*t).looked + 45_000 < self.flow.now) { k.add("bell", 1.0, &q, &[]); }
                else if hand || self.dice(self.flow.now / 5000, 0x55) < 0.02 { k.add("bank", 1.0, &[], &[]); }
            }
            "ladle" => if let Some(t) = k.at("furnace.ladle") {
                let book = hand || self.flow.toks.iter().any(|t| t.c.slip().errand == Errand::Book) || self.dice(t as u64, 0x56) < 0.22;
                if g.find("book").is_some() && book && !k.at_any("ladle.book") { if let Some(o) = k.add("likeness", 3.0, &[t], &[("ladle.book", 1)]) { o.kind = 1; } }
                if hand || k.v.is_empty() { for (o, w) in [("pour", 1.0), ("over", 0.3)] { k.add(o, w, &[t], &[("ladle.cast", 1)]); } }
                // (it grows cold)
                if hand || k.v.is_empty() && k.d(t).looked + 300_000 < self.flow.now { if let Some(o) = k.add("dump", 1.0, &[t], &[]) { o.kind = 2; } }
            },
            "cast" => if let Some(t) = k.at("ladle.cast") {
                k.add("pigs", 1.0, &[t], &[("cast.store", 3), ("cast.forge", 1)]);
                k.add("hooks", 0.35, &[t], &[("cast.store", 2), ("cast.forge", 1)]);
                k.add("blanks", 0.25, &[t], &[("cast.store", 3), ("cast.mangle", 1)]);
                k.add("weights", 0.2, &[t], &[("cast.store", 4)]);
            },
            "forge" => {
                let mut one = |o: &'static str, w: f32, t: Tok, way: &str, kind: u8| if let Some(o) = k.add(o, w, &[t], &[(way, 1)]) { o.kind = kind; };
                let at = |w: &str| g.find_way(w).and_then(|t| self.flow.first(g, t));
                if let Some(t) = at("drop.forge") { one("egg", 1.0, t, "forge.wanted", 3); }
                else if let Some(t) = at("stacker.forge") { one("hoop", 1.0, t, "forge.stacker", 2); }
                else if let Some(t) = at("pegs.forge") { one("true", 1.0, t, "forge.pegs", 4); }
                else if let Some(t) = at("cast.forge") { one("hook", 1.0, t, "forge.hang", 0); one("plate", 0.6, t, "forge.store", 1); }
            }
            "porter" | "magpie" | "rattle" | "locks" => {
                let i = ROW.iter().position(|r| *r == post.id).unwrap_or(0);
                let [came, on] = ROUND[i];
                let Some(t) = k.at(came) else { return k.v };
                let d = k.d(t).clone();
                // (whoever has been paid for already is let by with all that is theirs)
                // (and what one of them has let them keep the next one finds)
                let n = if d.errand == Errand::Owner { 0 } else { d.pockets[..=i].iter().map(|n| *n as usize).sum::<usize>().min(station::THINGS) };
                let to = [(on, 1), (TRAY, n)];
                // (there is nothing to be said for the one or the other when there is nothing to be had: then it is what is soonest over)
                let some = |w: f32| if n == 0 { 0.3 } else { w };
                let list: &[(&'static str, f32)] = match post.id {
                    "porter" => &[("one", 1.0), ("all", 0.5), ("hold", 0.5 * d.on as u8 as f32), ("carry", 0.3 * (d.on && d.arms()) as u8 as f32)],
                    "magpie" => &[("eye", 1.0), ("magnet", 0.7), ("last", 0.5), ("dear", if d.on && n > 1 { 0.3 } else { 0.0 })],
                    "rattle" => &[("softly", 1.0), ("quiet", 0.7), ("blow", 0.5), ("note", 0.4), ("listen", if n == 0 { 1.0 } else { 0.0 })],
                    _ => &[("keys", 1.0), ("ear", 0.7), ("bar", 0.5), ("looked", if d.on { 0.4 } else { 0.0 })],
                };
                for (o, w) in list { k.add(o, some(*w) * (*w > 0.0) as u8 as f32, &[t], &to); }
                // (what gives them back what is theirs, or only looks, is done by whoever has their own hand on the lever)
                if hand { for o in ["back", "nest", "listen", "shut"] { if !k.v.iter().any(|v| v.option == o) { k.add(o, 0.01, &[t], &[(on, 1)]); } } }
            }
            "broker" => {
                let q = k.queue(TRAY);
                let Some(first) = q.first().copied() else { return k.v };
                let lot = k.d(first).lot;
                let tray = g.tr(TRAY);
                let end = g.ways[tray as usize].um;
                // (whatever was the same person's and lies there already: they lie close)
                let near = |t: Tok| self.flow.along(t).is_some_and(|a| a.1 + g.ways[tray as usize].pitch * station::THINGS as Um + 100_000 >= end);
                let mut v: Vec<Tok> = vec![];
                let (mut owes, mut full) = (vec![], self.flow.kept(s).count());
                for t in q.into_iter().take_while(|t| k.d(*t).lot == lot && near(*t)).take(station::THINGS) {
                    let to = self.sends_off(g, s, t, &owes, full);
                    let way = match to { out::STORE => Some("broker.store"), out::HALL => Some("broker.hall"), _ => None };
                    // (somebody whose head was in a bag is not burnt because there is no room for them on the way up: they wait)
                    if to == 0 { break; }
                    full += (to == out::CRATE) as usize;
                    if let Some(w) = way { owes.push(w); }
                    v.push(t);
                }
                if v.is_empty() { return k.v; }
                let ways: Vec<(&str, usize)> = ["broker.store", "broker.hall"].into_iter().map(|w| (w, owes.iter().filter(|o| **o == w).count())).filter(|w| w.1 > 0).collect();
                let more = self.flow.lanes[tray as usize].q.len();
                let heap = more > 14;
                for (o, w) in [("piece", if heap { 0.3 } else { 1.0 }), ("heap", if heap { 3.0 } else { 0.4 } * b(v.len() > 1)), ("aloud", 0.35), ("whose", 0.25)] {
                    if let Some(o) = k.add(o, w, &[], &ways) { o.things = v.iter().enumerate().map(|(i, t)| (i as u8, *t)).collect(); }
                }
                if hand { if let Some(o) = k.add("back", 0.01, &[], &[("broker.hall", v.len())]) { o.things = v.iter().enumerate().map(|(i, t)| (i as u8, *t)).collect(); } }
            }
            _ => {}
        }
        k.v
    }
    /// Where the broker sends something: where it is to go; and if there is no room for it there just now, somewhere else. 0: it has to wait. `owes`: what else he is about to send off, `crate_`: so many things
    /// lie in the crate, with those that are about to.
    pub fn sends_off(&self, g: &Graph, s: St, t: Tok, owes: &[&str], crate_: usize) -> u8 {
        if g.gears.is_some() { return self.sends_off_in_a_great_one(g, s, t, ["broker.store", "broker.hall"].map(|w| owes.iter().filter(|o| **o == w).count()), crate_); }
        let free = |w: &str| g.find_way(w).is_some_and(|x| self.flow.space(g, x) > owes.iter().filter(|o| **o == w).count());
        let d = self.flow.tok(t).c.slip();
        match if d.goes == 0 { out::STORE } else { d.goes } {
            out::HALL => if free("broker.hall") { out::HALL } else { 0 },
            out::STORE => if free("broker.store") { out::STORE } else { 0 },
            out::CRATE => if crate_ < g.posts[s as usize].keeps as usize { out::CRATE } else if free("broker.store") { out::STORE } else { 0 },
            x => x,
        }
    }
    /// By which hatch whoever has been fetched off the wall leaves; the ring of cups is not one.
    fn hatch(e: Errand) -> Option<(&'static str, u8)> {
        match e {
            Errand::Store | Errand::Owner | Errand::Yard => Some(("vault.store", 1)),
            Errand::Jaws | Errand::Shredder | Errand::Cuber | Errand::Mangle | Errand::Furnace | Errand::Hopper | Errand::Forge | Errand::Mouth | Errand::Book => Some(("chute.breaking", 2)),
            _ => None,
        }
    }
    /// Which of the four throats it goes down.
    /// (Where that one has something in it already whatever is nobody's goes down the next. One thing that does not go down keeps everything up that lies on it: the limbs, the belts, and in the end the careful
    /// bays.)
    fn gullet(&self, g: &Graph, d: &Docket, t: Tok) -> (u8, &'static str) {
        const WAY: [&str; 4] = ["hopper.jaws", "hopper.shredder", "hopper.cuber", "hopper.furnace"];
        let x = self.dice(t as u64, 0x57);
        let k = match d.what {
            // (a cube goes into the fire, whoever is in it: it has been under the press, and there is no way for it from the belt before that)
            What::Cube | What::Ware => 3,
            _ if d.some => 2,
            What::Load => if x < 0.40 { 0 } else if x < 0.75 { 1 } else { 3 },
            What::Trunk | What::Body => if x < 0.6 { 0 } else { 1 },
            // (while somebody looks the press has something on its belt at all times: whoever is to come to it by the rail has a long way to go)
            What::Limb if self.rules.full && x < 0.75 && ["hopper.cuber", "belt.cuber"].iter().filter_map(|w| g.find_way(w)).map(|t| self.flow.lanes[t as usize].q.len()).sum::<usize>() < 5 => 2,
            What::Limb => if x < 0.34 { 0 } else if x < 0.66 { 1 } else if x < 0.84 { 2 } else { 3 },
            _ => 3,
        };
        let free = |k: usize| g.find_way(WAY[k]).is_some_and(|t| self.flow.space(g, t) > 0);
        // (under the press comes what has the shape of somebody, or of a piece of them: anything else would lie before it for ever, and everything behind that)
        let others: &[usize] = match d.what { _ if d.some => &[], What::Limb => &[0, 1, 3, 2], What::Load => &[0, 1, 3], What::Trunk | What::Body => &[0, 1, 2], _ => &[] };
        let k = if free(k) { k } else { others.iter().copied().find(|k| free(*k)).unwrap_or(k) };
        (k as u8, WAY[k])
    }
}
impl<C: Slip + Default> Desk<'_, C> {
    fn at_any(&self, way: &str) -> bool {
        self.g.find_way(way).is_some_and(|t| !self.w.flow.lanes[t as usize].q.is_empty())
    }
    /// What comes out goes on the heap, for the Moon; and when that is high, straight to the fire.
    fn or_furnace(&self, id: &str) -> &'static str {
        let (heap, belt) = if id == "jaws" { ("jaws.heap", "jaws.furnace") } else { ("shredder.heap", "shredder.furnace") };
        let high = self.w.kept(self.g, "magnet").len() >= 9;
        if self.free(heap, 1) && !(high && self.free(belt, 1)) { heap } else { belt }
    }
    /// Which place each part has in the rebuilder's score: arms and legs 0 to 3, the trunk 4.
    fn by_seat(&self, parts: &[Tok]) -> Vec<(u8, Tok)> {
        let mut out: Vec<(u8, Tok)> = vec![];
        for t in parts {
            let d = self.d(*t);
            let n = if d.what == What::Trunk { 4 } else { Part::LIMBS.iter().position(|p| d.has & p.bit() != 0).unwrap_or(0) as u8 };
            // (a left arm on the right, if there is nothing else)
            let n = if out.iter().any(|o| o.0 == n) { [n ^ 1, 0, 1, 2, 3].into_iter().find(|k| *k < 4 && out.iter().all(|o| o.0 != *k)).unwrap_or(ASIDE + out.len() as u8) } else { n };
            out.push((n, *t));
        }
        out.sort_unstable();
        out
    }
    /// Whoever lies in the crop while it swallows is told to the score: in which places there is somebody, and whether whoever goes down lay in one or has only just come.
    fn lies(&mut self, s: St) {
        let some = self.w.flow.kept(s).filter(|k| k.1.c.slip().some).fold(0u32, |m, (n, _)| m | 1 << n.min(23));
        let free = (0..24u8).find(|n| some >> n & 1 == 0);
        for o in &mut self.v {
            let own = o.toks.first().is_some_and(|t| matches!(self.w.flow.tok(*t).at, Where::Kept(q, _) if q == s));
            o.many = if own { some | 1 << o.place.min(23) } else if o.toks.is_empty() { some } else { o.place = free.unwrap_or(23); some & !(1 << o.place) };
        }
    }
}

impl<C: Slip + Default> Works<C> {
    // ------------------------------------------------------------- a job

    /// It begins: so long it takes, and at these moments these deeds are due.
    pub fn begin(&mut self, g: &Graph, s: St, o: &Offer, long: Ms, due: Vec<Ms>, jam: Option<Ms>) {
        self.jobs += 1;
        if g.posts[s as usize].id == "headline" { self.steps += 1; }
        self.last.retain(|l| l.0 != s);
        self.last.push((s, o.option.into()));
        for t in &o.toks { self.flow.tok_mut(*t).to = None; }
        self.flow.begin(s, o.toks.clone(), o.things.clone(), o.owes.clone(), long, due, jam);
        if let Some(r) = &mut self.flow.posts[s as usize].run { (r.many, r.place) = (o.many, o.place as u16); }
    }
    /// What it did last.
    pub fn did_last(&self, s: St) -> &str {
        self.last.iter().find(|l| l.0 == s).map_or("", |l| l.1.as_str())
    }
    /// Such a way, if the job in a station has bespoken a place on it.
    pub(crate) fn owed(&self, g: &Graph, s: St, ok: impl Fn(&str) -> bool) -> Option<Tr> {
        self.flow.posts[s as usize].run.as_ref()?.owes.iter().copied().find(|t| ok(&g.ways[*t as usize].id))
    }
    /// Which way something leaves by: of those that are bespoken the one its deed names, if it fits, and else the one that fits.
    fn way_out(&self, g: &Graph, s: St, id: Tok, n: Option<u8>) -> Option<Tr> {
        if g.gears.is_some() { return self.way_out_of_a_great_one(g, s, id, n); }
        let d = self.flow.tok(id).c.slip();
        let framed = d.framed || d.what == What::Frame;
        let run = self.flow.posts[s as usize].run.as_ref()?;
        let fits = |t: Tr| { let w = &g.ways[t as usize]; let rail = w.kind == Kind::Rail || w.id == "out.furnace"; if rail { framed } else { match w.id.as_str() { _ if w.kind == Kind::Plate => d.what == What::Body, TRAY => matches!(d.what, What::Ware | What::Head), "riser" | "jaws.wanted" | "shredder.wanted" | "forge.wanted" => d.what == What::Head, "strip.store" => d.what == What::Ware, "jaws.heap" | "jaws.furnace" | "shredder.heap" | "shredder.furnace" => d.what != What::Head, _ => true } } };
        // (a frame goes home along the rail, whatever becomes of whoever hung in it)
        let list: Vec<Tr> = run.owes.iter().copied().filter(|t| fits(*t)).collect();
        list.iter().copied().find(|t| n.is_some_and(|n| g.mouth(*t, s).0 >> n & 1 == 1)).or(list.first().copied())
    }
    /// It leaves its station, by such a way out if its deed says which. Says by which it went; none: there is none for it.
    pub fn leaves(&mut self, g: &Graph, s: St, id: Tok, n: Option<u8>) -> Option<Tr> {
        self.leaves_at(g, s, id, n, 0)
    }
    /// The same, so far before the place where the way has come past the station: whoever puts something down on a belt behind their back does not carry it to the end of it first.
    pub fn leaves_at(&mut self, g: &Graph, s: St, id: Tok, n: Option<u8>, back: Um) -> Option<Tr> {
        if g.gears.is_some() { return self.leaves_a_great_one(g, s, id, n, back); }
        let t = self.way_out(g, s, id, n)?;
        let rail = g.ways[t as usize].kind == Kind::Rail || g.ways[t as usize].id == "out.furnace";
        if self.flow.tok(id).c.slip().framed && !rail {
            // (they are taken out of their frame here, and it goes on without them)
            self.flow.tok_mut(id).c.slip_mut().framed = false;
            self.frame_goes(g, s);
        }
        if !self.flow.emit_at(s, id, t, g.mouth(t, s).1.saturating_sub(back)) { return None; }
        self.done_with(g, s, id);
        self.flow.tok_mut(id).to = None;
        let mut coming = self.coming(g);
        match g.ways[t as usize].to {
            End::At(q) => self.flow.tok_mut(id).to = Some(q),
            End::Node(_) => { if self.flow.tok(id).c.slip().what != What::Frame { self.sends(g, id, &mut coming); } }
        }
        Some(t)
    }
    /// A station has done with them: it clips the docket; what they were fetched for has been done; and there are things that are done to nobody twice.
    pub(crate) fn done_with(&mut self, g: &Graph, s: St, id: Tok) {
        let make = g.posts[s as usize].make;
        let now = self.flow.now;
        let once = match self.did_last(s) { "return" => once::GIVEN, "gum" => once::GUMMED, "turn" => once::TURNED, "knees" => once::KNEES, "plead" => once::PLEADED, _ => 0 };
        let k = self.flow.tok_mut(id).c.slip_mut();
        k.clip(make);
        k.once |= once;
        if matches!((k.errand, make), (Errand::Forge, "forge") | (Errand::Look, "exam") | (Errand::Graft, "graft") | (Errand::Copy, "copyist") | (Errand::Rebuild, "rebuild") | (Errand::Rejoin, "header") | (Errand::Book, "book") | (Errand::Jaws, "jaws") | (Errand::Shredder, "shredder") | (Errand::Yard, "stacker")) { k.errand = Errand::None; }
        if make == "exam" { k.looked = now; }
    }
    /// An empty frame goes off along the rail, if there is a place for it; and if there is none it stays here: there is one frame less only when one is taken apart.
    pub(crate) fn frame_goes(&mut self, g: &Graph, s: St) {
        if g.gears.is_some() { return self.frame_goes_in_a_great_one(g, s); }
        let f = self.frame();
        let gone = self.owed(g, s, |w| w.starts_with("out.")).is_some_and(|t| self.flow.emit(s, f, t));
        if !gone { self.keep(s, f, None); }
    }
    /// The frame that has been fetched for somebody is theirs now: they hang in it.
    pub(crate) fn frames_them(&mut self, s: St, id: Tok) {
        let Some(run) = &self.flow.posts[s as usize].run else { return };
        let Some(f) = run.things.iter().map(|t| t.1).find(|t| *t != 0 && self.flow.get(*t).is_some_and(|x| x.c.slip().what == What::Frame)) else { return };
        self.flow.gone(f);
        self.flow.tok_mut(id).c.slip_mut().framed = true;
    }
    /// Whoever is in a frame here is out of it now, and it goes.
    pub fn unframes(&mut self, g: &Graph, s: St, id: Tok) {
        if !self.flow.tok(id).c.slip().framed { return; }
        self.flow.tok_mut(id).c.slip_mut().framed = false;
        self.frame_goes(g, s);
    }
    /// The n-th deed of a job is done, as far as the dockets show it. What is to be done to anybody is for the books.
    pub fn deed(&mut self, g: &Graph, s: St, option: &str, d: Deed) -> Did {
        self.deed_at(g, s, option, d, 0)
    }
    /// The same; and if something is put down by it on a belt that goes past, so far before the end of the station (`leaves_at`).
    pub fn deed_at(&mut self, g: &Graph, s: St, option: &str, d: Deed, back: Um) -> Did {
        if g.gears.is_some() { return self.deed_in_a_great_one(g, s, option, d, back); }
        let post = &g.posts[s as usize];
        let Some(run) = &self.flow.posts[s as usize].run else { return Did::Nothing };
        let who = run.toks.first().copied().filter(|t| *t != 0);
        let thing = |k: u8| run.things.iter().find(|t| t.0 == k).map(|t| t.1);
        match d {
            Deed::Off(part, k) => match who.and_then(|w| self.comes_off(s, w, part, k)) { Some(is) => Did::Off { from: who.unwrap_or(0), part, is }, None => Did::Nothing },
            // (what the broker has in his box, his stove, his crate or on the shelf has not left him by any way)
            Deed::Out(k, n) if post.id == "broker" && !matches!(n, out::STORE | out::HALL) => thing(k).map_or(Did::Nothing, |it| Did::Put { it, out: n }),
            Deed::Out(k, n) => { if let Some(t) = thing(k) { self.leaves_at(g, s, t, Some(n), back); } Did::Nothing }
            Deed::Take(k) if ROW.contains(&post.id) => who.map_or(Did::Nothing, |from| Did::Took { from, k }),
            Deed::Fit(k) if ROW.contains(&post.id) => who.map_or(Did::Nothing, |to| Did::Gave { to, k }),
            Deed::Frame(_) => { if let Some(t) = who { self.unframes(g, s, t); } Did::Nothing }
            Deed::Pass(n) => {
                // (what the score calls passing on is, where somebody goes through a machine, only the frame going home)
                if let Some(t) = who {
                    let d = self.flow.tok(t).c.slip();
                    // (and whoever has their head back goes when it is over: what hung in the frame until then is part of them)
                    let stays = matches!(post.id, "headline" | "weigh" | "cast" | "vault" | "stacker") || post.id == "rebuild" && d.how == "staff" || post.make == "header" && option == "rejoin";
                    if post.id == "hopper" { self.unframes(g, s, t); }
                    // (over the top of the wheel they go, in the frame that has been hung round them)
                    if post.id == "hang" { self.frames_them(s, t); }
                    if !stays { self.leaves(g, s, t, Some(n)); }
                }
                Did::Nothing
            }
            Deed::Crush(x) | Deed::Shred(x) | Deed::Melt(x) if x >= 0.999 => {
                let Some(t) = who else { return Did::Nothing };
                Did::Through(t)
            }
            _ => Did::Nothing,
        }
    }
    /// A part of somebody, or of a trunk, is the k-th thing in the station from now on. If it is the head, that is who they are from now on, and what hangs in
    /// the frame is a trunk.
    pub fn comes_off(&mut self, s: St, from: Tok, part: Part, k: u8) -> Option<Tok> {
        let f = self.flow.tok_mut(from).c.slip_mut();
        if f.has & part.bit() == 0 { return None; }
        f.has &= !part.bit();
        let mut n = Docket { lot: f.lot, letter: f.letter, has: part.bit(), since: f.since, looked: f.looked, grade: f.grade.saturating_sub((part != Part::Head) as u8), soil: f.soil, begun: true, ..Docket::default() };
        match part {
            Part::Head => {
                (n.what, n.some, n.on, n.grade, n.errand, n.order, n.how, n.clips, n.once) = (What::Head, f.some, f.on, f.grade, f.errand, f.order, std::mem::take(&mut f.how), f.clips, f.once);
                (f.what, f.some, f.on, f.walks, f.errand, f.order) = (What::Trunk, false, false, false, Errand::None, 0);
            }
            Part::Torso => n.what = What::Trunk,
            _ => n.what = What::Limb,
        }
        f.walks &= f.has & (Part::LegL.bit() | Part::LegR.bit()) != 0;
        let mut c = C::default();
        *c.slip_mut() = n;
        Some(self.flow.born(s, Some(k), c))
    }
    /// The k-th of the things somebody had with them is in the machine's hand from now on, with their number on it, and is bound for such a way out of the broker.
    pub fn takes_off(&mut self, g: &Graph, s: St, from: Tok, k: u8, grams: u32, goes: u8) -> Tok {
        let now = self.flow.now;
        let d = self.flow.tok_mut(from).c.slip_mut();
        if let Some(n) = ROW.iter().position(|r| *r == g.posts[s as usize].id).and_then(|i| d.pockets.get_mut(i)) { *n = n.saturating_sub(1); }
        let lot = d.lot;
        self.made(s, k, Docket { what: What::Ware, lot, grams, goes, since: now, looked: now, ..Docket::default() })
    }
    /// Something is made here: out of the mould, out of the fire, out of somebody's pockets. It is the k-th thing in the station from now on.
    pub fn made(&mut self, s: St, k: u8, d: Docket) -> Tok {
        let mut c = C::default();
        *c.slip_mut() = d;
        self.flow.born(s, Some(k), c)
    }
    /// What something is after it has gone through a machine for good, as far as its docket says.
    pub fn through(&mut self, g: &Graph, s: St, id: Tok) {
        if g.gears.is_some() { return self.through_a_great_one(g, s, id); }
        let make = g.posts[s as usize].make;
        let now = self.flow.now;
        self.unframes(g, s, id);
        let d = self.flow.tok_mut(id).c.slip_mut();
        d.clip(make);
        d.looked = now;
        match make {
            "cuber" | "mangle" => { (d.what, d.walks, d.errand) = (What::Cube, false, Errand::None); }
            "jaws" | "shredder" => { (d.what, d.some, d.on, d.walks, d.has, d.errand) = (What::Load, false, false, false, 0, Errand::None); }
            "furnace" => { (d.what, d.some, d.on, d.walks, d.has, d.errand) = (What::Load, false, false, false, 0, Errand::None); }
            _ => {}
        }
    }
    /// A job is over. Everybody and everything that is still in the station leaves it, stays in it, or is used up: whoever is not seen again here is handed to the books.
    pub fn over(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
        if g.gears.is_some() { return self.over_in_a_great_one(g, s); }
        let mut out = vec![];
        let post = &g.posts[s as usize];
        let id = post.id;
        let Some(run) = self.flow.posts[s as usize].run.clone() else { return out };
        let option = self.did_last(s).to_string();
        // ---- what comes off in the last moment and has not been sent off goes now; and what was only used is gone
        for (k, t) in run.things.iter().copied() {
            if t == 0 { continue; }
            let what = self.flow.tok(t).c.slip().what;
            if k >= ASIDE {
                match (id, what) {
                    ("hang", What::Frame) => match run.toks.first().copied().filter(|t| *t != 0 && self.flow.get(*t).is_some_and(|x| x.at == Where::In(s))) { Some(w) => self.frames_them(s, w), None => self.keep(s, t, None) },
                    _ => { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                }
            } else if id == "rebuild" { let c = self.flow.gone(t); out.push(Left::Used(c)); }
            else if self.leaves(g, s, t, None).is_none() { let c = self.flow.gone(t); out.push(Left::Store(c)); }
        }
        let who: Vec<Tok> = run.toks.iter().copied().filter(|t| *t != 0 && self.flow.get(*t).is_some_and(|x| x.at == Where::In(s))).collect();
        for (i, t) in who.iter().copied().enumerate() {
            let d = self.flow.tok(t).c.slip().clone();
            match id {
                "weigh" => if option == "back" { let c = self.flow.gone(t); out.push(Left::Front(c)); } else if self.leaves(g, s, t, None).is_none() { let c = self.flow.gone(t); out.push(Left::Front(c)); },
                "hang" if option == "down" => {
                    // (their frame goes back on the wheel, if it has not yet)
                    self.unframes(g, s, t);
                    self.leaves(g, s, t, None);
                }
                "header" if option == "rejoin" => {
                    // (two are one again: whoever the head is, in the frame of the trunk)
                    if i == 0 { if let Some(h) = who.get(1).copied() {
                        let b = d.clone();
                        let f = self.flow.tok_mut(h).c.slip_mut();
                        (f.what, f.framed, f.has, f.begun, f.errand, f.order, f.clips) = (What::Body, true, f.has | b.has, false, Errand::None, 0, f.clips & !(1 << 9));
                        f.grams += b.grams;
                        let c = self.flow.gone(t);
                        out.push(Left::Used(c));
                        self.leaves(g, s, h, Some(0));
                    } }
                }
                "headline" => {}
                "vault" => {
                    // (whoever was only looked at hangs where they hung: it is written in the offer which of the three that is)
                    let k = run.toks.iter().position(|x| *x == t).unwrap_or(0);
                    let place = if matches!(option.as_str(), "wall" | "dark") { run.place / 3 * 3 + (0..3).filter(|b| run.many >> b & 1 == 1).nth(k).unwrap_or(0) } else { run.place };
                    if matches!(option.as_str(), "put" | "part" | "wall" | "dark") || self.leaves(g, s, t, None).is_none() { self.done_with(g, s, t); self.keep(s, t, Some(place)); }
                }
                "stacker" => if matches!(option.as_str(), "wall" | "blind") || self.leaves(g, s, t, None).is_none() { self.done_with(g, s, t); self.keep(s, t, Some(run.place)); },
                "cast" => { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                // (two in one: the second is in the first now)
                "cuber" if option == "pair" && i == 1 && d.what != What::Body => { self.unframes(g, s, t); let c = self.flow.gone(t); out.push(Left::Used(c)); }
                "copyist" => { self.leaves(g, s, t, if option == "moved" && i == 0 { Some(1) } else { Some(0) }); }
                "furnace" if d.what == What::Load => { self.unframes(g, s, t); self.keep(s, t, None); }
                "jaws" | "shredder" | "cuber" | "mangle" if !d.framed || !matches!(d.what, What::Body | What::Trunk) => {
                    self.unframes(g, s, t);
                    if self.leaves(g, s, t, None).is_none() { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                }
                "ladle" if option == "dump" => { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                "rebuild" if self.flow.tok(t).c.slip().how == "staff" => { self.unframes(g, s, t); let c = self.flow.gone(t); out.push(Left::Walks(c)); }
                "graft" if option == "works" => { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                "hopper" => { self.unframes(g, s, t); if self.leaves(g, s, t, None).is_none() { self.keep(s, t, None); } }
                "magnet" => if self.leaves(g, s, t, None).is_none() { self.keep(s, t, None); },
                _ => if self.leaves(g, s, t, None).is_none() { let c = self.flow.gone(t); out.push(Left::Used(c)); },
            }
        }
        if id == "headline" { self.round_goes(g, s, &run.toks, run.many); }
        // (whoever lay above somebody who has gone down has sunk by one: `station::hopper::sinks`)
        if id == "hopper" && matches!(option.as_str(), "gulp" | "bolt" | "pick") && run.many >> run.place.min(23) & 1 == 1 {
            let mut v: Vec<(u16, Tok)> = self.flow.kept(s).filter(|k| k.0 > run.place).map(|k| (k.0, k.1.id)).collect();
            v.sort_unstable();
            for (n, t) in v { if !self.flow.kept(s).any(|k| k.0 == n - 1) { self.flow.tok_mut(t).at = Where::Kept(s, n - 1); } }
        }
        self.flow.finish(s);
        self.flow.nudge(s);
        out
    }
    /// The roundabout has gone on a place. (`Offer::many` said who was where: the k-th of them was at the k-th place that was taken.)
    pub(crate) fn round_goes(&mut self, g: &Graph, s: St, toks: &[Tok], many: u32) {
        let places = (0..32u16).filter(|n| many >> n & 1 == 1);
        // (from the last to the first, so that nobody is put where somebody still is)
        for (n, t) in places.zip(toks.iter().copied()).collect::<Vec<_>>().into_iter().rev() {
            if t == 0 || self.flow.get(t).is_none_or(|x| x.at != Where::In(s)) { continue; }
            if n < 7 || self.leaves(g, s, t, Some(0)).is_none() { self.keep(s, t, Some((n + 1).min(7))); }
        }
    }
    /// Somebody has it out of wherever it is, in the middle of whatever is being done to it. A frame stays on the rail, empty; and if a station had it, there is
    /// nothing more for that to do.
    pub fn taken(&mut self, g: &Graph, id: Tok) -> C {
        let (at, framed, table) = (self.flow.tok(id).at, self.flow.tok(id).c.slip().framed, self.flow.tok(id).c.slip().what == What::Work);
        // (one of eight on the roundabout, or of two dozen in the crop: the others go on)
        let first = match at { Where::In(s) => !matches!(g.posts[s as usize].make, "headline" | "hopper") && self.flow.posts[s as usize].run.as_ref().is_some_and(|r| r.toks.first() == Some(&id)), _ => false };
        let c = if framed || table {
            let mut f = C::default();
            // (and a table for two goes on empty, like a frame)
            *f.slip_mut() = Docket { what: if table { What::Table } else { What::Frame }, ..Docket::default() };
            let t = self.flow.tok_mut(id);
            t.to = None;
            let mut c = std::mem::replace(&mut t.c, f);
            c.slip_mut().framed = false;
            c
        } else { self.flow.gone(id) };
        if let Where::In(s) = at { if first { self.flow.cut_short(s); } }
        c
    }
    /// So many more frames, empty ones, wherever there is the most room for one on the Line: a house in an old world has as many as it had when that was put away. Says how many there was room for.
    pub fn more_frames(&mut self, g: &Graph, n: usize) -> usize {
        // (in a great house they hang behind the cloakroom like coats)
        if g.gears.is_some() { for _ in 0..n { let f = self.frame(); self.keep(g.st("hang.a"), f, None); } return n; }
        for k in 0..n {
            let mut best: Option<(Um, Tr, Um)> = None;
            for (w, t) in g.ways.iter().enumerate().filter(|(_, w)| w.main && w.kind == Kind::Rail && !w.id.starts_with("loop")) {
                let q = &self.flow.lanes[w].q;
                if q.len() + 1 + self.flow.lanes[w].owed as usize >= t.cap as usize { continue; }
                // (from the one before to the one behind it; the ends of a way are looked at as if somebody stood there)
                let mut at: Vec<Um> = q.iter().map(|q| q.1).collect();
                at.extend([0, t.um]);
                at.sort_unstable();
                for v in at.windows(2) { let room = v[1] - v[0]; if room > 2 * t.pitch && best.is_none_or(|b| room > b.0) { best = Some((room, w as Tr, v[0] + room / 2)); } }
            }
            let Some((_, w, um)) = best else { return k };
            let id = self.frame();
            self.flow.put_at(id, w, um);
        }
        n
    }
    /// Every frame there is, hung full or empty.
    pub fn frames(&self) -> usize {
        self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed || d.what == What::Frame }).count()
    }
    /// And every table, in a great house.
    pub fn tables(&self) -> usize {
        self.flow.toks.iter().filter(|t| matches!(t.c.slip().what, What::Table | What::Work)).count()
    }
    /// Is everything where it is written down to be?
    pub fn sound(&self, g: &Graph) -> Result<(), String> {
        self.flow.sound(g)?;
        for t in &self.flow.toks {
            let d = t.c.slip();
            let rail = |w: Tr| g.ways[w as usize].kind == Kind::Rail || matches!(g.ways[w as usize].id.as_str(), "in.furnace" | "out.furnace");
            if g.gears.is_some() { self.is_in_its_place(g, t)?; continue; }
            match t.at {
                Where::On(w) if rail(w) && !d.framed && d.what != What::Frame => return Err(format!("{} is on \"{}\" and hangs in nothing", t.id, g.ways[w as usize].id)),
                Where::On(w) if !rail(w) && (d.framed || d.what == What::Frame) => return Err(format!("a frame is on \"{}\"", g.ways[w as usize].id)),
                Where::Floor => return Err(format!("{} ({:?}) is nowhere", t.id, d.what)),
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{frames, KURO, METRO};
    use crate::toy::{Toy, Trade};

    const DAY: Ms = 2_400_000;
    fn usual(house: u8) -> Rules {
        Rules::of(&crate::plan::graph(house, &|_| None), house, true)
    }
    /// The same with somebody looking on.
    fn stretched(house: u8) -> Rules {
        Rules { full: true, keep: Rules::crowded(house, true), ..usual(house) }
    }

    /// The same two days, once in steps of a twentieth of a second and once in lumps: the same deeds in the same order, and everybody in the same place.
    #[test]
    fn a_day_in_one_piece_and_a_day_in_twentieths_of_a_second_end_in_the_same_place() {
        for (house, rules) in [(METRO, usual(METRO)), (KURO, usual(KURO)), (METRO, stretched(METRO)), (KURO, stretched(KURO))] {
            let mk = || Toy::new(house, 11, Trade::CAPITAL, rules);
            let (mut fine, mut coarse) = (mk(), mk());
            let until = DAY;
            let mut t = 0;
            while t < until { t += 50; fine.run(t); }
            let mut t = 0;
            while t < until { t = (t + 200_003).min(until); coarse.run(t); }
            assert_eq!(fine.sum, coarse.sum, "{house}: not the same deeds");
            assert_eq!(fine.w, coarse.w, "{house}: somebody is elsewhere");
        }
    }
    /// Whoever came is there, or went out by a door; no frame is lost and none is doubled; and as many kilograms go out as came in.
    #[test]
    fn nobody_is_lost_and_nothing_is_gained() {
        for (house, trade, rules) in [(METRO, Trade::CAPITAL, usual(METRO)), (KURO, Trade::CAPITAL, usual(KURO)), (METRO, Trade::TOWN, usual(METRO)), (KURO, Trade::TOWN, usual(KURO)), (METRO, Trade::CAPITAL, stretched(METRO)), (KURO, Trade::TOWN, stretched(KURO))] {
            for seed in 1..=2 {
                let mut t = Toy::new(house, seed, trade, rules);
                for q in 1..=24 {
                    t.run(q * DAY / 4);
                    t.w.sound(&t.g).unwrap_or_else(|e| panic!("{house}/{seed}, quarter {q}: {e}"));
                    assert_eq!((t.souls(), t.mass(), t.w.frames()), (0, 0, frames(house) + 5), "{house}/{seed}, quarter {q}");
                }
                let n = t.at_work(3 * DAY, 4 * DAY).len();
                assert!(n >= 24, "{house}/{seed}: only {n} of the stations have done anything all day");
            }
        }
    }
    /// While somebody stands there the house is as full as it can be, hour after hour; and then one single thing that has nowhere to go would be enough: it lies at the end of its belt, whatever comes after it lies
    /// behind it, and in the end the careful bays have nowhere to put an arm, and everybody hangs where they hang. So nothing at all lies at the end of a way for long; and what lay there in an old world goes on.
    #[test]
    fn nothing_lies_before_a_machine_for_ever() {
        // (`SEEDS=60` for whoever wants to know it exactly)
        let most = std::env::var("SEEDS").ok().and_then(|n| n.parse().ok()).unwrap_or(4u64);
        for (house, seed) in (0..most).map(|k| ((k % 2) as u8, 3 + k)) {
            let mut t = Toy::new(house, seed, Trade::CAPITAL, stretched(house));
            t.run(10 * 60_000);
            // (one that has somebody in it, and a barrow full: before the press, where neither is ever sent)
            let w = t.g.tr("hopper.cuber");
            for what in [What::Cube, What::Load] {
                let c = Docket { what, some: false, grams: 40_000, ..Docket::default() };
                t.grams[0] += c.grams as u64;
                let id = t.w.flow.add(Where::Floor, None, crate::toy::Bare(c));
                t.w.flow.put(id, w);
            }
            let mut since: std::collections::BTreeMap<Tok, (Tr, Ms)> = Default::default();
            let mut worst = (0, String::new());
            for minute in 10..360u64 {
                let now = minute * 60_000;
                t.run(now);
                let ends: Vec<(Tok, Tr)> = t.w.flow.lanes.iter().enumerate().filter_map(|(w, l)| l.q.first().filter(|q| q.1 == t.g.ways[w].um).map(|q| (q.0, w as Tr))).collect();
                since.retain(|k, v| ends.contains(&(*k, v.0)));
                for (id, w) in ends {
                    let at = since.entry(id).or_insert((w, now)).1;
                    if now - at > worst.0 { let d = t.w.docket(id).expect("it is there"); worst = (now - at, format!("{house}/{seed}: at the end of {} lies {:?} with an errand to {:?}", t.g.ways[w as usize].id, d.what, d.errand)); }
                }
            }
            println!("{house}/{seed}: the longest was {} minutes; {}", worst.0 / 60_000, worst.1);
            if worst.0 >= 50 * 60_000 { t.dump(); }
            assert!(worst.0 < 50 * 60_000, "{}, and has lain there for {} minutes", worst.1, worst.0 / 60_000);
        }
    }
    /// A house in an old world has half as many frames as one has now. It is given the others when it is opened, wherever there is room on the Line, and nobody is pushed for it; and from then on it is as full
    /// as any other.
    #[test]
    fn an_old_house_is_given_the_frames_it_has_not_got() {
        for house in [0u8, 1] {
            let old = if house == KURO { 40 } else { 46 };
            let mut t = Toy::framed(crate::plan::graph(house, &|_| None), house, 9, Trade::CAPITAL, usual(house), old);
            t.run(DAY);
            let had = t.w.frames();
            let where_ = |t: &Toy| t.w.flow.toks.iter().map(|x| (x.id, x.at)).collect::<Vec<_>>();
            let before = where_(&t);
            let n = t.w.more_frames(&t.g, frames(house) + 5 - had);
            assert_eq!((had + n, t.w.frames()), (frames(house) + 5, frames(house) + 5), "{house}");
            assert_eq!(where_(&t)[..before.len()], before[..], "everybody hangs where they hung");
            t.w.sound(&t.g).expect("in order");
            t.w.rules = stretched(house);
            for q in 1..=8u64 { t.run(DAY + q * DAY / 4); t.w.sound(&t.g).unwrap_or_else(|e| panic!("{house}, {q}: {e}")); }
            let hang = t.w.flow.toks.iter().filter(|x| x.c.0.framed && x.c.0.some).count();
            assert!(hang >= 26 && t.w.frames() == frames(house) + 5 && t.souls() == 0, "{house}: {hang} hang there");
        }
    }
    /// Somebody has been pressed, and the cube has been hoisted up to the front, where one sees it from the street; and there somebody sees it, and pays. It has not to go down again for that.
    #[test]
    fn whoever_lies_out_in_front_is_had_back_from_there() {
        for house in [0u8, 1] {
            let mut t = Toy::new(house, 5, Trade::CAPITAL, usual(house));
            t.run(60_000);
            let c = Docket { what: What::Cube, some: true, on: true, letter: Letter::C, grams: 60_000, ..Docket::default() };
            (t.came, t.grams[0]) = (t.came + 1, t.grams[0] + 60_000);
            let id = t.w.flow.add(Where::Floor, None, crate::toy::Bare(c));
            t.w.keep(t.g.st("yard"), id, None);
            t.run(120_000);
            assert!(t.w.flow.get(id).is_some(), "nobody has asked for it yet");
            let d = &mut t.w.flow.tok_mut(id).c.0;
            (d.letter, d.errand, d.order) = (Letter::K, Errand::Owner, 7);
            let gone = |t: &Toy| t.ends.iter().filter(|e| e.0.starts_with("up to the Store")).map(|e| e.1).sum::<u32>();
            let was = gone(&t);
            t.run(140_000);
            assert!(t.w.flow.get(id).is_none() && gone(&t) > was, "{house}: it lies there yet, and has been paid for");
            assert_eq!(t.souls(), 0);
        }
    }
    /// It is opened again, and the house has laid its ways anew meanwhile: some are not half as long as they were, some are longer. Everybody is somewhere, once, nobody stands further along a way than it goes, and it
    /// goes on by itself.
    #[test]
    fn a_works_goes_on_when_its_ways_have_been_laid_anew() {
        for house in [METRO, KURO] {
            let mut t = Toy::new(house, 5, Trade::CAPITAL, usual(house));
            t.run(DAY);
            let was = t.g.clone();
            t.g = crate::plan::graph(house, &|id| was.ways.iter().position(|w| w.id == id).map(|i| was.ways[i].um as f32 * 1e-6 * [0.4, 1.3, 1.0][i % 3]));
            assert!(t.w.sound(&t.g).is_err(), "somebody stands where there is no way any more");
            let lost = t.w.flow.shortened(&t.g);
            for id in &lost {
                let hangs = { let d = &t.w.flow.tok(*id).c.0; d.framed || d.what == What::Frame };
                let s = t.g.find(if hangs { "hang" } else { "yard" }).expect("it is there");
                t.w.keep(s, *id, None);
            }
            t.w.sound(&t.g).unwrap_or_else(|e| panic!("{house}: {e}"));
            t.run(2 * DAY);
            t.w.sound(&t.g).unwrap_or_else(|e| panic!("{house}, a day later: {e}"));
            let n = t.at_work(DAY, 2 * DAY).len();
            println!("{house}: {} had no room left where they were, and {n} stations are at work", lost.len());
            assert!(n >= 20 && (t.souls(), t.mass()) == (0, 0), "{house}: {n} stations, {} {}", t.souls(), t.mass());
        }
    }
    /// Somebody is at the levers for half a day, stops ways and stations and floors, puts out the light, and lifts people off their hooks. When everything has
    /// been put right again it goes as before within a day.
    #[test]
    fn whatever_is_done_to_it_it_works_again_next_day() {
        // (`SEEDS=60` for whoever wants to know it exactly)
        let most = std::env::var("SEEDS").ok().and_then(|n| n.parse().ok()).unwrap_or(6u64);
        for seed in 1..=most {
            let house = (seed % 2) as u8;
            let mut t = Toy::new(house, seed, Trade::CAPITAL, if seed % 6 > 3 || seed % 6 == 0 { stretched(house) } else { usual(house) });
            let mut now = 0;
            for round in 0..5u64 { now = t.sabotage(now, seed * 100 + round); }
        }
    }
}
