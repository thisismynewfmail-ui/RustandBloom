//! Every machine there is, each in a file of its own, and what they have in common: a [`Make`] in a table.
//!
//! To add one: a file with `pub const MAKE`, its line in [`ALL`], and `mill check <id>` until nothing is wrong with it. It is saved by its `id`, so
//! an id is for ever; the order in the table means nothing.

use crate::kit::Bench;
use crate::rig::{Pose, Rig};
use crate::score::Score;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub mod belt;
pub mod copyist;
pub mod copyist_score;
pub mod cuber;
pub mod cup;
pub mod dock;
pub mod over;
pub mod hanger;
pub mod picker;
pub mod idle;
pub mod robin;
pub mod book;
pub mod cast;
pub mod drain;
pub mod exam;
pub mod forge;
pub mod foundry;
pub mod furnace;
pub mod gills;
pub mod graft;
pub mod hang;
pub mod header;
pub mod head_till;
pub mod head_heap;
pub mod head_niche;
pub mod head_post;
pub mod head_frame;
pub mod head_rack;
pub mod head_bell;
pub mod head_fortune;
pub mod head_terminal;
pub mod headline;
pub mod hopper;
pub mod interview;
pub mod jaws;
pub mod ladle;
pub mod lamps;
pub mod magnet;
pub mod magpie;
pub mod magpie_score;
pub mod mangle;
pub mod plain;
pub mod porter;
pub mod porter_hands;
pub mod porter_idle;
pub mod porter_score;
pub mod pull;
pub mod quiet;
pub mod rebuild;
pub mod receive;
pub mod scullery;
pub mod shredder;
pub mod sorter;
pub mod stacker;
pub mod strip;
pub mod tally;
pub mod unwind;
pub mod vault;
pub mod weigh;
pub mod wipe;
pub mod throat;
pub mod head_lamp;
pub mod head_signal;
pub mod undoer;
pub mod rattle_plate;
pub mod rattle;
pub mod locks;
pub mod broker;
pub mod regulator;
pub mod tower;
pub mod tower_kit;
pub mod two;
pub mod points;
pub mod old;
pub mod hat;
pub mod stand;
// ---- those who ride there, and what taps and is under the floor
pub mod tapper;
pub mod underfoot;
pub mod matron_kit;
pub mod matron;
pub mod tailor;
pub mod tailor_sheet;
pub mod tuner;
pub mod foreman;
// ---- what things are made at
pub mod cradle;
pub mod cradle_asks;
pub mod husk;
pub mod husk_score;
pub mod husk_lines;
pub mod last;
pub mod last_score;
pub mod last_lines;
pub mod rasp;
pub mod rasp_score;
pub mod rasp_lines;
pub mod harp;
pub mod harp_score;
pub mod harp_lines;
pub mod saddler;
pub mod saddler_score;
pub mod saddler_lines;
pub mod pickup;
pub mod proof;
pub mod proof_score;
#[cfg(test)]
mod proof_tests;
pub mod graver;
pub mod graver_score;
pub mod graver_letters;
pub mod parlour;
pub mod parlour_score;
pub mod fixture;
pub mod customer_hands;
pub mod customer;
pub mod clasp;
pub mod clasp_score;
pub mod usher;
pub mod crossing;
pub mod fitting;

/// So small is a part that is not there just now.
pub const GONE: f32 = 1e-4;

/// What sort of thing it is, for whoever sets it up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// a station of the works: it has a desk, and somebody or something goes through it
    Station,
    /// built round one head, that runs it
    Head,
    /// travels along a rail with somebody or something in it
    Carrier,
    /// a length of belt, chain, chute
    Track,
    /// stands about: tanks, stacks, cranes that nobody orders
    Fitting,
}

/// What can be put into something, or comes out of it.
pub mod takes {
    /// somebody with a trunk, whatever else is on it
    pub const BODY: u8 = 1;
    /// a trunk without a head
    pub const TRUNK: u8 = 2;
    /// a head by itself
    pub const HEAD: u8 = 4;
    pub const LIMB: u8 = 8;
    /// somebody, or some of somebody, pressed
    pub const CUBE: u8 = 16;
    /// metal, wire, oil, shell: by weight
    pub const LOAD: u8 = 32;
    pub const NOTHING: u8 = 64;
    /// whoever is being made into something, on the table on which that is done, with all that belongs to it
    pub const WORK: u8 = 128;
}

/// Something that can be asked of a machine at its desk.
#[derive(Clone, Copy, Debug)]
pub struct Choice {
    pub id: &'static str,
    /// on the button
    pub name: &'static str,
    /// a sentence under it
    pub about: &'static str,
    /// what may be in it for that ([`takes`])
    pub takes: u8,
}

/// Which of a make this one is.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Spec {
    /// one of a few: they differ in what has been mended, hung on and painted over
    pub variant: u8,
    /// how long, for what comes in lengths; how high a drop, for what falls
    pub long: f32,
    /// 0 the municipal house, pale and brown; 1 the black one
    pub house: u8,
}

/// How a head feels that is in a machine: whoever runs the thing, or only sits there. The game reads it off the real one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mind {
    /// is there anybody in this place?
    pub there: bool,
    /// switched on?
    pub on: bool,
    /// -1 .. 1
    pub glad: f32,
    pub fear: f32,
    pub cross: f32,
    /// it has given up talking, 0 .. 1; above .9 it has given up
    pub mute: f32,
    pub pain: f32,
    /// it is saying something just now, 0 .. 1
    pub talk: f32,
    /// how wide, high and deep its head is
    pub size: Vec3,
    /// 0 basic, 1 fembot, 2 nandroid, 3 labour, 4 service
    pub class: u8,
    /// what it looks at, in the machine's own room
    pub gaze: Option<Vec3>,
    // ---- where a machine has several places, each has clocks of its own (`Clocks` is of all of them together)
    /// the number that hangs under it: what it costs, what it is entered as
    pub tag: f32,
    /// seconds since somebody was put into this place, or since whoever was there was taken; 0: longer ago than anybody remembers
    pub since: f32,
    /// seconds since eyes have rested on this face; below nought, since they left it
    pub stare: f32,
}
impl Mind {
    pub fn awake(&self) -> bool {
        self.there && self.on
    }
}
/// Seconds since something began; below nought, since it ended. Habits are functions of these and need no memory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clocks {
    /// since somebody came within three metres
    pub near: f32,
    /// since eyes have rested on its face
    pub stare: f32,
    /// how long that had been going on (the longer of the two) when they went
    pub stood: f32,
    /// since a neighbour's head was taken
    pub lost: f32,
    /// since it has had nobody in it. (A machine of a works that has somebody in it: below nought, by how long there had been nobody before that, and one second more)
    pub empty: f32,
    /// how dark it is where it stands, 0 noon .. 1, and how hard it rains there
    pub night: f32,
    pub rain: f32,
}
impl Default for Clocks {
    fn default() -> Clocks {
        Clocks { near: -999.0, stare: -999.0, stood: 0.0, lost: -999.0, empty: -999.0, night: 0.0, rain: 0.0 }
    }
}
/// How far something has come that began so many seconds ago and takes `up` to get there, and goes again within `down` once it has ended.
pub fn since(clock: f32, up: f32, down: f32) -> f32 {
    let k = if clock >= 0.0 { clock / up.max(1e-3) } else { 1.0 + clock / down.max(1e-3) }.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// How much of what it does by itself a station may do just now, 0 .. 1: all of it while nobody asks anything of it, nothing in the middle of a job, for then the score moves the same parts;
/// and from the one to the other within a second, so that nothing jumps (`clocks.empty`: seconds since the last job was over).
pub fn idle(n: &Now) -> f32 {
    match n.t { Some(t) => 1.0 - since(t, 0.9, 1.0), None if n.clocks.empty >= 0.0 => since(n.clocks.empty, 1.4, 1.0), None => 1.0 }
}

/// What a machine knows of the moment besides its score: for what it does by itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    /// a clock that never stops, in seconds
    pub clock: f32,
    /// how long it has run under power, and how fast it is running just now, 0..1: a stopped machine stands still
    pub run: f32,
    pub rate: f32,
    /// into the job, if there is one
    pub t: Option<f32>,
    /// where whoever is nearest has their eyes, in its own room
    pub eyes: Option<Vec3>,
    /// how whoever runs it feels: -1 in agony .. 1 enjoying itself
    pub mood: f32,
    /// is whoever runs it awake? 0 off .. 1
    pub awake: f32,
    /// how far it hangs back, and to the side, in degrees: for what travels
    pub lean: [f32; 2],
    /// so that two of a kind do not breathe together
    pub seed: u32,
    /// whoever is in its places, if it is built round heads
    pub heads: [Mind; 6],
    pub clocks: Clocks,
    /// a number the game keeps for it: how a signal stands, how full a drawer is, how much there is on a stack
    pub state: f32,
    /// which beat of the house it is, to a hair ([`crate::pulse::Pulse::at_secs`]), for whatever strikes whether anybody is in it or not; nought: nobody has said, and it goes by how long it has run
    pub beat: f64,
    /// what it has to show, for whatever has many lamps, wheels or hands: the machine says what the numbers mean
    pub show: [u32; 4],
    /// for whoever rides on a rail of their own (`matron_kit.rs`); nobody has said: they hang where they are
    pub rides: Option<Rides>,
}
/// Where somebody has got to who rides, and whom they are about.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rides {
    /// how fast they go along their rail just now, metres a second, and how far they have run since anybody counted
    pub speed: f32,
    pub run: f32,
    /// how far they have let themselves down: 0 drawn up under the rail .. 1 as far as whoever they are about
    pub down: f32,
    /// where the face is of whoever they are about, in their own room
    pub whom: Option<Vec3>,
    /// they look at whoever that is, and their rail goes on as it goes: how it lies in their own room, degrees about y (nought: along z)
    pub along: f32,
}

/// What sort of thing somebody has about them, for whatever takes things off people: a word in [`Thing::sort`]. New ones at the end.
pub mod sort {
    pub const NOTHING: u8 = 0;
    pub const PAPER: u8 = 1;
    pub const MONEY: u8 = 2;
    /// keys, thimbles, medals, a watch: small, and it shines
    pub const TRINKET: u8 = 3;
    pub const TOOL: u8 = 4;
    pub const FOOD: u8 = 5;
    pub const BOTTLE: u8 = 6;
    pub const CLOTH: u8 = 7;
    pub const BOOK: u8 = 8;
    pub const WEAPON: u8 = 9;
    /// an arm, a leg, a trunk that was in the bag
    pub const PART: u8 = 10;
    /// a head that was in the bag: that is somebody
    pub const SOMEBODY: u8 = 11;
    /// ore, planks, seeds: whatever comes by the piece
    pub const STUFF: u8 = 12;
    /// the bag it was all in
    pub const BAG: u8 = 13;
}
/// So many things a machine can take off somebody one after another. If there are more, what is over goes with the last of them.
pub const THINGS: usize = 8;
/// A thing somebody has about them, as far as a machine has to know it: how large it is, and what becomes of it. The game knows which it is, and draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thing {
    /// how wide, high and deep, metres
    pub size: [f32; 3],
    /// kilos
    pub mass: f32,
    /// what sort ([`sort`]); 0: there is no such thing
    pub sort: u8,
    /// where it is to go from here: the machine that judges it says what the numbers mean
    pub to: u8,
    /// where they have it ([`from`])
    pub from: u8,
    /// how much they mind that it goes: 0 not at all .. 255 they would rather go themselves
    pub dear: u8,
}
/// Where somebody has a thing about them: a word in [`Thing::from`]. New ones at the end.
pub mod from {
    /// nobody has said; whoever takes it thinks of a place
    pub const NOWHERE: u8 = 0;
    pub const HAND_L: u8 = 1;
    pub const HAND_R: u8 = 2;
    /// in the bag. (The bag itself is known by its [`super::sort::BAG`])
    pub const BAG: u8 = 3;
    pub const POCKET_L: u8 = 4;
    pub const POCKET_R: u8 = 5;
    /// behind a hatch in their casing: between the shoulder blades, in a forearm, in a shin
    pub const BACK: u8 = 6;
    pub const ARM_L: u8 = 7;
    pub const ARM_R: u8 = 8;
    pub const SHIN_L: u8 = 9;
    pub const SHIN_R: u8 = 10;
    /// sewn in somewhere
    pub const LINING: u8 = 11;
    /// shut up in a fist
    pub const FIST: u8 = 12;
}
/// A few that everybody knows, for trying a machine out: what they are called, how large, how heavy and of what sort they are.
pub const COMMON: &[(&str, [f32; 3], f32, u8)] = &[
    ("letter", [0.16, 0.003, 0.11], 0.01, sort::PAPER),
    ("photo", [0.09, 0.002, 0.13], 0.005, sort::PAPER),
    ("coins", [0.07, 0.03, 0.07], 0.3, sort::MONEY),
    ("needle", [0.003, 0.06, 0.003], 0.001, sort::TRINKET),
    ("key", [0.03, 0.09, 0.008], 0.03, sort::TRINKET),
    ("watch", [0.05, 0.05, 0.015], 0.08, sort::TRINKET),
    ("hammer", [0.12, 0.34, 0.04], 1.1, sort::TOOL),
    ("spanner", [0.06, 0.24, 0.02], 0.5, sort::TOOL),
    ("loaf", [0.24, 0.12, 0.12], 0.7, sort::FOOD),
    ("apple", [0.08, 0.08, 0.08], 0.15, sort::FOOD),
    ("bottle", [0.08, 0.28, 0.08], 0.9, sort::BOTTLE),
    ("scarf", [0.26, 0.05, 0.20], 0.2, sort::CLOTH),
    ("book", [0.15, 0.04, 0.21], 0.5, sort::BOOK),
    ("knife", [0.03, 0.24, 0.02], 0.2, sort::WEAPON),
    ("rifle", [0.08, 1.10, 0.20], 4.0, sort::WEAPON),
    ("arm", [0.14, 0.66, 0.14], 4.5, sort::PART),
    ("head", [0.26, 0.30, 0.26], 5.0, sort::SOMEBODY),
    ("sack", [0.42, 0.60, 0.28], 24.0, sort::STUFF),
    ("ore", [0.16, 0.14, 0.15], 3.0, sort::STUFF),
    ("bag", [0.38, 0.44, 0.18], 1.2, sort::BAG),
];
impl Thing {
    /// One of [`COMMON`], by its name; nothing, if there is none that is called that.
    pub fn common(name: &str) -> Thing {
        COMMON.iter().find(|c| c.0 == name).map_or(Thing::default(), |c| Thing { size: c.1, mass: c.2, sort: c.3, ..Default::default() })
    }
    /// Is there such a thing?
    pub fn there(&self) -> bool {
        self.sort != sort::NOTHING
    }
}

/// What is asked of it, of whom. (It is written down with a job that is going on: a new number in here needs no more than a default.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Job {
    pub option: u8,
    pub seed: u64,
    /// which parts whoever is in it had when it began (`Part::bit`)
    pub has: u8,
    pub tall: f32,
    /// 1 bare .. 5 as new
    pub grade: u8,
    /// is anybody at home?
    pub awake: bool,
    /// how whoever works it goes about it: 0 as fast as it goes .. 1 taking their time over it
    pub cruel: f32,
    /// how much whoever is in it fights, as it begins: 0 not at all .. 1
    pub fight: f32,
    /// a number of its own: how many, how much, which picture; the machine knows what it means
    pub much: f32,
    /// for whatever keeps several at once (`place`): which of its places are taken as it begins, a bit each; whoever is new is `place`
    pub many: u32,
    /// which of its places is meant, if it has several
    pub place: u8,
    /// a place in its own room that it is about: where whoever asks stands, a road, a door, a bearing
    pub at: Vec3,
    /// how whoever is in that place feels as it begins
    pub mind: Mind,
    /// another number of its own: which card, which class, which direction
    pub kind: u8,
    /// what they have about them, or what lies there to be judged: the n-th of them is the n-th thing of the score ([`crate::score::Deed::Take`])
    pub things: [Thing; THINGS],
    /// the beat of the house on which it begins, for whatever strikes on the same beats whether anybody is in it or not
    pub beat: u32,
    /// how whoever is in it takes what is done to them, for whatever has to be asked of them: 1 pleads, 2 bargains, 3 fights, 4 talks, 5 warns, 6 is proud, 7 has given up ([`Temper`]); 0: nobody
    /// has said, and the dice say it
    pub temper: u8,
    /// who asks, where they are asked to do something themselves: 0 the house; 1 whoever has signed for them, and stands there (`at`); 2 the same had wanted to come, and has not
    pub asked: u8,
    /// a word that is written down there, letter by letter, in capitals and small ones: a name, for whatever writes one; nought where it ends
    pub word: [u8; 20],
    /// the eight notes that belong to whoever is in it: when, in beats, and how high, in half tones over the `do` of the house; all nought: nobody has said, and the machine takes others
    pub tune: [(f32, i8); 8],
}
impl Job {
    /// How whoever is in it takes it; `throw`, 0 .. 1, if nobody has said.
    pub fn temper(&self, throw: f32) -> Temper {
        use Temper::*;
        let all = [Pleads, Bargains, Fights, Talks, Warns, Proud, Numb];
        if self.temper > 0 { return all[(self.temper as usize - 1) % 7]; }
        // (whoever fights hard as it begins is somebody who fights; whoever has given up is numb)
        if self.fight > 0.8 { return Fights; }
        if self.mind.mute > 0.8 { return Numb; }
        all[((throw * 7.0) as usize).min(6)]
    }
}

/// How whoever says something is made: the victims' tempers, and the hands'.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temper {
    Any,
    /// whoever is in it: begs; offers something; fights; talks, so as not to hear; warns the next one; is too proud; has given up
    Pleads, Bargains, Fights, Talks, Warns, Proud, Numb,
    /// whoever works it, or runs it: never looks twice; likes them, and that is the horror of it; wants to go home; cannot bear it; is new to it and quick
    Exact, Fond, Sour, Soft, Keen,
}
/// Something that may be said there, when a score says `say(t, who, about)`. `{name}` is whoever is in it, `{no}` their number, `{you}` whoever works it, `{next}` the
/// one at the gate, `{part}` what the deed was about, `{thing}` something that was somebody's, with its article: the locket; `{they}`, `{them}`, `{their}` for whoever works there and speaks of whoever it
/// is about. Nobody says anything they could not know.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub who: crate::score::Voice,
    pub about: &'static str,
    pub temper: Temper,
    pub text: &'static str,
}

/// Which of its three builds a machine is that stands in a house under such a name: the same for ever.
pub fn variant(id: &str) -> u8 {
    (id.bytes().map(|b| b as u32).sum::<u32>() % 3) as u8
}

pub struct Make {
    pub id: &'static str,
    /// what people there call it
    pub name: &'static str,
    pub sort: Sort,
    /// how much room it takes: wide, deep, high
    pub room: [f32; 3],
    pub options: &'static [Choice],
    pub build: fn(&mut Bench, &Spec),
    pub habit: fn(&Rig, &Spec, &mut Pose, &Now),
    pub score: fn(&Rig, &Spec, &Job) -> Score,
    /// from where to look at it: at which height, degrees round it, above it, and how far off
    pub view: [f32; 4],
}
pub const ALL: &[Make] = &[
    head_signal::MAKE,
    head_lamp::MAKE,
    hanger::MAKE, cup::MAKE, belt::MAKE, cuber::MAKE, undoer::MAKE, weigh::MAKE, tally::MAKE, receive::MAKE,
    hang::MAKE, strip::MAKE, sorter::MAKE, gills::MAKE, interview::MAKE, pull::MAKE, header::MAKE, drain::MAKE,
    lamps::MAKE, unwind::MAKE, headline::MAKE, exam::MAKE, wipe::MAKE, quiet::MAKE, vault::MAKE, graft::MAKE,
    rebuild::MAKE, scullery::MAKE, hopper::MAKE, jaws::MAKE, shredder::MAKE, mangle::MAKE, stacker::MAKE, magnet::MAKE,
    furnace::MAKE, ladle::MAKE, cast::MAKE, book::MAKE, forge::MAKE,
    head_till::MAKE, head_heap::MAKE, head_niche::MAKE, head_post::MAKE, head_frame::MAKE, head_rack::MAKE,
    head_bell::MAKE,
    head_fortune::MAKE,
    head_terminal::MAKE,
    copyist::MAKE,
    picker::MAKE,
    porter::MAKE, magpie::MAKE,
    rattle::MAKE, locks::MAKE, broker::MAKE,
    // ---- the great ones of the metropolis
    regulator::MAKE, tower::MAKE, two::MAKE, points::MAKE, old::MAKE, hat::MAKE, stand::MAKE, old::LANTERN,
    tapper::MAKE, underfoot::MAKE, matron::MAKE, tailor::MAKE, tuner::MAKE, foreman::MAKE,
    cradle::MAKE,
    husk::MAKE, last::MAKE, rasp::MAKE, harp::MAKE, saddler::MAKE,
    pickup::MAKE, proof::MAKE, graver::MAKE, parlour::MAKE,
    fixture::DOORWARD, fixture::NIGHTWATCH, fixture::JOURNEYMAN, fixture::WIRELESS,
    clasp::MAKE, usher::MAKE, crossing::MAKE, fitting::MAKE,
];
/// What is said at a station.
pub const SAID: &[(&str, &[Line])] = &[
    ("copyist", copyist::LINES),
    ("undoer", undoer::LINES),
    ("till", head_till::LINES),
    ("terminal", head_terminal::LINES),
    ("fortune", head_fortune::LINES),
    ("bell", head_bell::LINES),
    ("signal", head_signal::LINES),
    ("lamp", head_lamp::LINES),
    ("weigh", weigh::LINES),
    ("tally", tally::LINES),
    ("receive", receive::LINES),
    ("hang", hang::LINES),
    ("strip", strip::LINES),
    ("sorter", sorter::LINES),
    ("gills", gills::LINES),
    ("interview", interview::LINES),
    ("pull", pull::LINES),
    ("header", header::LINES),
    ("drain", drain::LINES),
    ("lamps", lamps::LINES),
    ("unwind", unwind::LINES),
    ("headline", headline::LINES),
    ("exam", exam::LINES),
    ("wipe", wipe::LINES),
    ("quiet", quiet::LINES),
    ("vault", vault::LINES),
    ("graft", graft::LINES),
    ("rebuild", rebuild::LINES),
    ("scullery", scullery::LINES),
    ("hopper", hopper::LINES),
    ("jaws", jaws::LINES),
    ("shredder", shredder::LINES),
    ("mangle", mangle::LINES),
    ("stacker", stacker::LINES),
    ("magnet", magnet::LINES),
    ("furnace", furnace::LINES),
    ("ladle", ladle::LINES),
    ("cast", cast::LINES),
    ("book", book::LINES),
    ("forge", forge::LINES),
    ("heap", head_heap::LINES),
    ("niche", head_niche::LINES),
    ("post", head_post::LINES),
    ("frame", head_frame::LINES),
    ("rack", head_rack::LINES),
    ("porter", porter::LINES),
    ("magpie", magpie::LINES),
    ("rattle", rattle::LINES),
    ("locks", locks::LINES),
    ("broker", broker::LINES),
    ("regulator", regulator::LINES),
    ("tower", tower::LINES),
    ("two", two::LINES),
    ("points", points::LINES),
    ("matron", matron::LINES),
    ("tailor", tailor::LINES),
    ("tuner", tuner::LINES),
    ("old", old::LINES),
    ("hat", hat::LINES),
    ("stand", stand::LINES),
    ("husk", husk::LINES),
    ("last", last::LINES),
    ("rasp", rasp::LINES),
    ("harp", harp::LINES),
    ("saddler", saddler::LINES),
    ("pickup", pickup::LINES),
    ("proof", proof::LINES),
    ("graver", graver::LINES),
    ("parlour", parlour::LINES),
    ("doorward", fixture::LINES),
    ("nightwatch", fixture::LINES),
    ("journeyman", fixture::LINES),
    ("wireless", fixture::LINES),
    ("clasp", clasp::LINES),
    ("usher", usher::LINES),
    ("crossing", crossing::LINES),
    ("fitting", fitting::LINES),
];
pub fn lines(id: &str) -> &'static [Line] {
    SAID.iter().find(|s| s.0 == id).map_or(&[], |s| s.1)
}
/// Where somebody or something is that a station keeps for a while: the n-th place, in the station's own room, looking to -z.
pub fn place(id: &str, s: &Spec, n: u16) -> Option<glam::Affine3A> {
    match id {
        "headline" => Some(headline::place(s, n)),
        "hopper" => Some(hopper::place(s, n)),
        "stacker" => Some(stacker::place(s, n)),
        "magnet" => Some(magnet::place(s, n)),
        _ => None,
    }
}
/// The machine that is called that; and where there is none yet, what stands there in its place ([`crate::plinth`]).
pub fn by_id(id: &str) -> Option<&'static Make> {
    ALL.iter().find(|m| m.id == id).or_else(|| crate::plinth::ALL.iter().find(|m| m.id == id))
}
impl Make {
    /// Put one together.
    pub fn rig(&self, s: &Spec) -> Rig {
        self.made(s, false)
    }
    /// The same without skin and paint, a hundred times as quickly: for whoever only wants to know where its parts and places are, or what its scores are.
    pub fn bones(&self, s: &Spec) -> Rig {
        self.made(s, true)
    }
    fn made(&self, s: &Spec, dry: bool) -> Rig {
        let mut b = Bench::new(crate::dice::mix(self.id.bytes().fold(s.variant as u64, |h, c| crate::dice::mix(h ^ c as u64)) ^ (s.house as u64) << 40));
        b.dry = dry;
        (self.build)(&mut b, s);
        Rig::of(b)
    }
    pub fn option(&self, id: &str) -> Option<u8> {
        self.options.iter().position(|o| o.id == id).map(|i| i as u8)
    }
}
