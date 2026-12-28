//! What becomes of whom in the works. On everything that hangs, rides or lies there is a zinc plate, the docket ([`Docket`]): a lot, kilograms, a letter,
//! and the clips of all the stations it has been through. The house goes by the zinc and never by the face, and so does this file: it says which station may
//! begin what with whom ([`Works::offers`]), what leaves by which way, who is called off the Line and who hangs a while longer. Who it is that wears the
//! docket, what is done to them and what they make of it, is known to whoever keeps the books, and not here.
//!
//! The clockwork under it is `flow.rs`, the ways are `plan.rs`.

use crate::flow::{Flow, Ms, St, Tok};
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
}
impl What {
    /// Its bit in `station::takes`.
    pub fn takes(self) -> u8 {
        use crate::station::takes::*;
        match self { What::Body => BODY, What::Trunk => TRUNK, What::Head => HEAD, What::Limb => LIMB, What::Cube => CUBE, What::Load => LOAD, What::Frame | What::Ware => 0 }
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
}
impl Letter {
    pub const ALL: [Letter; 9] = [Letter::A, Letter::B, Letter::C, Letter::D, Letter::H, Letter::S, Letter::K, Letter::X, Letter::W];
    pub fn letter(self) -> char {
        ['A', 'B', 'C', 'D', 'H', 'S', 'K', 'X', 'W', '-'][self as usize]
    }
    pub fn means(self) -> &'static str {
        ["apart, with care", "apart, fast", "into the cube", "into the fire", "the head is wanted", "for the staff", "kept for an owner", "a load", "to be sold whole", "nobody has decided"][self as usize]
    }
}

/// What somebody or something has been fetched for, off a wall, a peg, a stack or the Line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Errand {
    #[default]
    None,
    /// up to the Store; out at the front, to whoever has come for them; up into the yard, where the street sees it
    Store, Owner, Yard,
    Graft, Copy, Rebuild,
    Jaws, Shredder, Cuber, Furnace,
    /// a cube to be hooped, a limb to be straightened, a head for the egg
    Forge,
    /// a head that has not been looked at for a day
    Look,
    /// a limb that is not good enough any more
    Mouth,
}

/// Which stations have clipped it: a bit each. New ones go to the end.
pub const CLIPS: &[&str] = &[
    "weigh", "receive", "hang", "strip", "sorter", "gills", "interview", "undoer", "pull", "header", "drain", "lamps", "unwind", "headline", "exam", "wipe", "quiet", "vault", "graft",
    "copyist", "rebuild", "scullery", "hopper", "jaws", "shredder", "cuber", "mangle", "stacker", "magnet", "furnace", "ladle", "cast", "book", "forge",
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Docket {
    pub what: What,
    pub lot: u32,
    pub letter: Letter,
    /// there is somebody in it, or it is somebody
    pub some: bool,
    pub grams: u32,
    /// 0 broken .. 5 as new, all told
    pub grade: u8,
    /// which parts it has: a bit each (`Part::bit`)
    pub has: u8,
    /// how tall, in centimetres; over two metres nobody hangs on the Line
    pub cm: u16,
    /// what would be paid for all of it, in coins, if it came off whole
    pub worth: u16,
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
    /// for whom, by the number of the order
    pub order: u32,
}
impl Docket {
    pub fn clip(&mut self, make: &str) {
        if let Some(i) = CLIPS.iter().position(|c| *c == make) { self.clips |= 1 << i; }
    }
    pub fn clipped(&self, make: &str) -> bool {
        CLIPS.iter().position(|c| *c == make).is_some_and(|i| self.clips >> i & 1 == 1)
    }
}
/// Whatever travels has one.
pub trait Slip {
    fn slip(&self) -> &Docket;
    fn slip_mut(&mut self) -> &mut Docket;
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
    /// heads on the wall before the oldest have to go
    pub wall: u16,
}
impl Default for Rules {
    fn default() -> Rules {
        Rules { mercy: 0.2, haste: 0.4, price: 1.0, keep: [14, 10], wall: 120 }
    }
}

/// A works as it stands: what is where, and what the house keeps in its own head.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Works<C> {
    pub flow: Flow<C>,
    #[serde(default)]
    pub rules: Rules,
    /// jobs that have begun here, ever
    #[serde(default)]
    pub jobs: u64,
    /// what each station did last: nobody does the same twice running if there is anything else
    #[serde(default)]
    pub last: Vec<(St, u8)>,
}

/// Something that a station could begin now.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub option: u8,
    /// who and what goes in: the bodies in the order of the score, and things with their numbers
    pub toks: Vec<Tok>,
    pub things: Vec<(u8, Tok)>,
    /// how much there is to be said for it, before whoever works there has been asked
    pub weight: f32,
    /// `Job::kind`, `Job::place`, `Job::many`, `Job::much`, where the works decides them
    pub kind: u8,
    pub place: u8,
    pub many: u32,
    pub much: f32,
}
