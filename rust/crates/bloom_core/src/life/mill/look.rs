//! The works for whoever draws it: everything that is to be seen of one house, once a step, and nothing of it is to be written back.
//!
//! The picture is made from this and from the drawing of the house alone: for every station the score is written anew out of [`Doing::job`] (`station::Make::score`),
//! read at `t`, and the rig solved; for every way that has a course, whoever is on it is so many metres along it. Persons are drawn by whoever draws persons
//! (`Stage` has them as puppets, with [`Berth::Line`](crate::droid::Berth::Line)); limbs, cubes and loads are drawn from here.

use super::{Bulk, Cargo, Id, It, Place, Ware};
use crate::droid::Lump;
use bloom_mill::flow::{St, Tok, Tr};
use bloom_mill::station::{Job, Mind};
use bloom_mill::works::{Errand, Letter, What};
use std::sync::Arc;

/// What a thing is, for whoever has to draw it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Seen {
    /// nothing: an empty frame, an empty cup
    #[default]
    Empty,
    /// somebody, in whatever shape they are: their puppet has the rest
    Soul(Id),
    Part(Lump),
    /// parts that are nobody's, pressed into a cube or a plate
    Block(Arc<[Lump]>),
    /// so many kilograms; `hot`: it runs, and is white
    Load { of: Bulk, kg: f32, hot: bool },
    Ware(Arc<Ware>),
}
impl Seen {
    pub fn of(it: &It) -> Seen {
        match it {
            It::Frame => Seen::Empty,
            // (of two who are only to be had together one sees whoever was there first)
            It::Soul(id) | It::Pair(id, _) => Seen::Soul(*id),
            It::Part(l) => Seen::Part(*l),
            It::Block(v) => Seen::Block(v.as_slice().into()),
            It::Load(l) => Seen::Load { of: l.of, kg: l.grams as f32 / 1000.0, hot: l.hot },
            It::Ware(w) => Seen::Ware(Arc::new(w.clone())),
        }
    }
}
/// The plate on it, for whoever comes near enough to read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plate {
    pub lot: u32,
    pub kg: f32,
    pub letter: Letter,
    pub clips: u64,
    pub errand: Errand,
}
impl Plate {
    pub fn of(c: &Cargo) -> Plate {
        let d = &c.docket;
        Plate { lot: d.lot, kg: d.grams as f32 / 1000.0, letter: d.letter, clips: d.clips, errand: d.errand }
    }
}
/// One thing that travels or stands about.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// the same number for as long as it is here
    pub tok: Tok,
    pub what: What,
    pub is: Seen,
    pub plate: Plate,
}

/// A job as it is just now.
#[derive(Clone, Debug, PartialEq)]
pub struct Doing {
    /// `Choice::id`; `job.option` is its number
    pub option: &'static str,
    /// all that its score is written from
    pub job: Job,
    /// how many seconds into it, how fast it goes (0: it stands), and how long it takes
    pub t: f32,
    pub rate: f32,
    pub long: f32,
    /// how many of its deeds have been done
    pub done: u8,
    /// in the order of the score's bodies; `None`: somebody has been taken out of it
    pub who: Vec<Option<Piece>>,
    /// by their numbers in the score: what has come off, and what is being put on
    pub things: Vec<(u8, Piece)>,
    /// who works it; 0 for nobody
    pub hands: Id,
    /// the number of the job, ever, in this house
    pub turn: u64,
}
/// A station.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub st: St,
    /// as the plan calls it, and which machine it is (empty: only furniture)
    pub id: &'static str,
    pub make: &'static str,
    pub doing: Option<Doing>,
    /// somebody has stopped it; something is in its teeth; it has no current; its floor stands still
    pub halt: bool,
    pub stuck: bool,
    pub dark: bool,
    pub still: bool,
    /// whose heads are built into it, by place, and how they feel
    pub heads: Vec<(Id, Mind)>,
    /// `Now::state`: how full, how many, how far
    pub state: f32,
    /// seconds since it had anybody in it; below nought while it has
    pub empty: f32,
}
/// A way, and whoever is on it: so many metres along it, whoever is furthest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub tr: Tr,
    pub id: Arc<str>,
    /// how long the simulation takes it to be, metres; how fast it goes just now, metres a second
    pub long: f32,
    pub speed: f32,
    pub on: Vec<(f32, Piece)>,
}
/// Everything there is to be seen of one works.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub lot: Place,
    /// 0 the municipal one, 1 the black one
    pub house: u8,
    /// the works' own clock, in seconds: it stands still while the world does
    pub now: f64,
    pub stations: Vec<Station>,
    pub ways: Vec<Way>,
    /// what is kept between jobs: at which station, in which of its places (`station::place`)
    pub kept: Vec<(St, u16, Piece)>,
    /// a bit for every circuit that has current (`flow::circuit`), and the floors that have been stopped
    pub power: u8,
    pub still: Vec<i8>,
    /// kilograms, by [`Bulk`]
    pub tank: [f32; 8],
    /// what the board over the shaft says: kilograms that are due this shift, and that are done
    pub board: [f32; 2],
    /// seconds since the hooter went
    pub hooter: f32,
}
