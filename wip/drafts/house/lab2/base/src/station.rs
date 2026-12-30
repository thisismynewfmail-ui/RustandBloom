//! Every machine there is, each in a file of its own, and what they have in common: a [`Make`] in a table.
//!
//! To add one: a file with `pub const MAKE`, its line in [`ALL`], and `mill check <id>` until nothing is wrong with it. It is saved by its `id`, so
//! an id is for ever; the order in the table means nothing.

use crate::kit::Bench;
use crate::rig::{Pose, Rig};
use crate::score::Score;
use glam::Vec3;
use serde::{Deserialize, Serialize};





#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_mill/src/station/cup.rs"]
pub mod cup;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_mill/src/station/dock.rs"]
pub mod dock;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_mill/src/station/over.rs"]
pub mod over;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_mill/src/station/hanger.rs"]
pub mod hanger;


#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_mill/src/station/robin.rs"]
pub mod robin;






























#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_mill/src/station/plain.rs"]
pub mod plain;


































// ---- those who ride there, and what taps and is under the floor








// ---- what things are made at




















#[cfg(test)]
mod proof_tests;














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
    Make { id: "cuber", name: "cuber", sort: Sort::Station, room: [5.4, 6.0, 6.0], options: &[Choice { id: "cube", name: "cube", about: "", takes: (takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD) }, Choice { id: "slow", name: "slow", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "twice", name: "twice", about: "", takes: (takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD) }, Choice { id: "blind", name: "blind", about: "", takes: takes::BODY }, Choice { id: "bits", name: "bits", about: "", takes: takes::LIMB | takes::HEAD | takes::TRUNK }, Choice { id: "pair", name: "pair", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in.1", [0.00,3.55,1.90], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.72,0.47,-0.75], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::CUBER, r, j), view: [0.0; 4] },
    Make { id: "undoer", name: "undoer", sort: Sort::Station, room: [6.8, 5.0, 5.8], options: &[Choice { id: "whole", name: "whole", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "quick", name: "quick", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "one", name: "one", about: "", takes: takes::BODY }, Choice { id: "drawing", name: "drawing", about: "", takes: takes::BODY }, Choice { id: "asleep", name: "asleep", about: "", takes: takes::BODY }, Choice { id: "remake", name: "remake", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [2.35,0.95,2.60], [0.0, 0.0, 1.0]); k.socket("out.2", [-2.35,0.95,2.60], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::UNDOER, r, j), view: [0.0; 4] },
    Make { id: "weigh", name: "weigh", sort: Sort::Station, room: [5.6, 3.0, 4.9], options: &[Choice { id: "sell", name: "sell", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::CUBE | takes::LOAD }, Choice { id: "trade", name: "trade", about: "", takes: takes::BODY }, Choice { id: "leave", name: "leave", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::CUBE | takes::LOAD }, Choice { id: "keep", name: "keep", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD }, Choice { id: "back", name: "back", about: "", takes: takes::NOTHING | takes::BODY | takes::TRUNK | takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [-1.95,0.00,-2.20], [0.0, 0.0, 1.0]); k.socket("in.1", [-1.95,0.30,1.66], [0.0, 0.0, 1.0]); k.socket("out.0", [-1.95,0.30,1.66], [0.0, 0.0, 1.0]); k.socket("out.1", [-1.95,0.00,-2.20], [0.0, 0.0, 1.0]); k.socket("out.2", [-2.15,0.30,1.66], [0.0, 0.0, 1.0]); k.socket("out.3", [-1.75,0.30,1.66], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::WEIGH, r, j), view: [0.0; 4] },
    Make { id: "tally", name: "tally", sort: Sort::Station, room: [5.0, 5.0, 5.0], options: &[Choice { id: "find", name: "find", about: "", takes: takes::NOTHING }, Choice { id: "close", name: "close", about: "", takes: takes::NOTHING }, Choice { id: "quota", name: "quota", about: "", takes: takes::NOTHING }, Choice { id: "appeal", name: "appeal", about: "", takes: takes::NOTHING }, Choice { id: "hooter", name: "hooter", about: "", takes: takes::NOTHING }, Choice { id: "stop", name: "stop", about: "", takes: takes::NOTHING }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON);  }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::TALLY, r, j), view: [0.0; 4] },
    Make { id: "receive", name: "receive", sort: Sort::Station, room: [6.4, 5.4, 5.4], options: &[Choice { id: "lay", name: "lay", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "walk", name: "walk", about: "", takes: takes::BODY }, Choice { id: "floor", name: "floor", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "back", name: "back", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.00,0.10,-3.30], [0.0, 0.0, 1.0]); k.socket("out.0", [-3.30,0.90,1.60], [0.0, 0.0, 1.0]); k.socket("in.1", [-3.30,0.90,1.60], [0.0, 0.0, 1.0]); k.socket("out.1", [0.00,0.10,-3.30], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::RECEIVE, r, j), view: [0.0; 4] },
    Make { id: "hang", name: "hang", sort: Sort::Station, room: [6.8, 5.2, 5.8], options: &[Choice { id: "upright", name: "upright", about: "", takes: takes::BODY }, Choice { id: "narrow", name: "narrow", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "basket", name: "basket", about: "", takes: takes::TRUNK | takes::BODY }, Choice { id: "down", name: "down", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [3.40,0.90,0.85], [0.0, 0.0, 1.0]); k.socket("in.1", [-3.35,5.05,0.85], [0.0, 0.0, 1.0]); k.socket("out.0", [-3.35,5.05,0.85], [0.0, 0.0, 1.0]); k.socket("out.1", [3.40,0.90,0.85], [0.0, 0.0, 1.0]); k.socket("out.2", [1.82,0.00,-1.70], [0.0, 0.0, 1.0]); k.socket("in.2", [-2.42,0.40,1.96], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::HANG, r, j), view: [0.0; 4] },
    Make { id: "strip", name: "strip", sort: Sort::Station, room: [6.8, 5.0, 5.6], options: &[Choice { id: "list", name: "list", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "sack", name: "sack", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "search", name: "search", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "keep", name: "keep", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "return", name: "return", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [-1.98,5.62,1.66], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::STRIP, r, j), view: [0.0; 4] },
    Make { id: "sorter", name: "sorter", sort: Sort::Station, room: [6.9, 5.5, 5.8], options: &[Choice { id: "full", name: "full", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "glance", name: "glance", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "wanted", name: "wanted", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "plead", name: "plead", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::SORTER, r, j), view: [0.0; 4] },
    Make { id: "gills", name: "gills", sort: Sort::Station, room: [6.9, 3.4, 5.8], options: &[Choice { id: "rinse", name: "rinse", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "lye", name: "lye", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "polish", name: "polish", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.40,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::GILLS, r, j), view: [0.0; 4] },
    Make { id: "interview", name: "interview", sort: Sort::Station, room: [6.4, 5.0, 5.8], options: &[Choice { id: "particulars", name: "particulars", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "else", name: "else", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "skills", name: "skills", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "sane", name: "sane", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "statement", name: "statement", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [-0.67,0.70,-0.33], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::INTERVIEW, r, j), view: [0.0; 4] },
    Make { id: "pull", name: "pull", sort: Sort::Station, room: [6.9, 4.6, 5.8], options: &[Choice { id: "four", name: "four", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "turns", name: "turns", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "stretch", name: "stretch", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "bet", name: "bet", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "bolts", name: "bolts", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [0.00,0.10,0.30], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::PULL, r, j), view: [0.0; 4] },
    Make { id: "header", name: "header", sort: Sort::Station, room: [6.2, 5.0, 5.8], options: &[Choice { id: "clean", name: "clean", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "ring", name: "ring", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "blade", name: "blade", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "draw", name: "draw", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "rejoin", name: "rejoin", about: "", takes: takes::TRUNK | takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [1.18,2.62,1.36], [0.0, 0.0, 1.0]); k.socket("in.1", [1.18,2.62,1.36], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::HEADER, r, j), view: [0.0; 4] },
    Make { id: "drain", name: "drain", sort: Sort::Station, room: [6.9, 5.5, 5.8], options: &[Choice { id: "oil", name: "oil", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "low", name: "low", about: "", takes: takes::BODY }, Choice { id: "dry", name: "dry", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "give", name: "give", about: "", takes: takes::BODY }, Choice { id: "fill", name: "fill", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::DRAIN, r, j), view: [0.0; 4] },
    Make { id: "lamps", name: "lamps", sort: Sort::Station, room: [5.6, 4.6, 5.8], options: &[Choice { id: "cell", name: "cell", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "slow", name: "slow", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "hall", name: "hall", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "fill", name: "fill", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::LAMPS, r, j), view: [0.0; 4] },
    Make { id: "unwind", name: "unwind", sort: Sort::Station, room: [6.6, 4.8, 5.8], options: &[Choice { id: "hands", name: "hands", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "all", name: "all", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "still", name: "still", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "numb", name: "numb", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "rewind", name: "rewind", about: "", takes: takes::BODY | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::UNWIND, r, j), view: [0.0; 4] },
    Make { id: "headline", name: "headline", sort: Sort::Station, room: [6.0, 5.0, 5.2], options: &[Choice { id: "round", name: "round", about: "", takes: takes::HEAD }, Choice { id: "rinse", name: "rinse", about: "", takes: takes::HEAD }, Choice { id: "express", name: "express", about: "", takes: takes::HEAD }, Choice { id: "again", name: "again", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.30,1.05,0.55], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.30,1.05,0.55], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::HEADLINE, r, j), view: [0.0; 4] },
    Make { id: "exam", name: "exam", sort: Sort::Station, room: [4.7, 4.0, 4.8], options: &[Choice { id: "sight", name: "sight", about: "", takes: takes::HEAD }, Choice { id: "voice", name: "voice", about: "", takes: takes::HEAD }, Choice { id: "past", name: "past", about: "", takes: takes::HEAD }, Choice { id: "price", name: "price", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.43,0.99,0.00], [0.0, 0.0, 1.0]); k.socket("out.0", [-0.43,0.99,0.00], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::EXAM, r, j), view: [0.0; 4] },
    Make { id: "wipe", name: "wipe", sort: Sort::Station, room: [4.6, 4.0, 4.8], options: &[Choice { id: "days", name: "days", about: "", takes: takes::HEAD }, Choice { id: "name", name: "name", about: "", takes: takes::HEAD }, Choice { id: "trade", name: "trade", about: "", takes: takes::HEAD }, Choice { id: "all", name: "all", about: "", takes: takes::HEAD }, Choice { id: "show", name: "show", about: "", takes: takes::HEAD }, Choice { id: "back", name: "back", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [-2.10,1.00,-0.30], [0.0, 0.0, 1.0]); k.socket("in", [0.98,0.99,0.00], [0.0, 0.0, 1.0]); k.socket("out.0", [0.12,0.99,0.00], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::WIPE, r, j), view: [0.0; 4] },
    Make { id: "quiet", name: "quiet", sort: Sort::Station, room: [2.6, 2.8, 4.4], options: &[Choice { id: "sleep", name: "sleep", about: "", takes: takes::HEAD }, Choice { id: "key", name: "key", about: "", takes: takes::HEAD }, Choice { id: "doze", name: "doze", about: "", takes: takes::HEAD }, Choice { id: "wake", name: "wake", about: "", takes: takes::HEAD }, Choice { id: "tell", name: "tell", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.43,0.99,0.35], [0.0, 0.0, 1.0]); k.socket("out.0", [-0.43,0.99,0.35], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::QUIET, r, j), view: [0.0; 4] },
    Make { id: "vault", name: "vault", sort: Sort::Station, room: [6.8, 5.0, 5.8], options: &[Choice { id: "put", name: "put", about: "", takes: takes::HEAD }, Choice { id: "fetch", name: "fetch", about: "", takes: takes::NOTHING }, Choice { id: "call", name: "call", about: "", takes: takes::NOTHING }, Choice { id: "part", name: "part", about: "", takes: takes::NOTHING }, Choice { id: "wall", name: "wall", about: "", takes: takes::NOTHING }, Choice { id: "dark", name: "dark", about: "", takes: takes::NOTHING }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [5.43,0.99,-0.17], [0.0, 0.0, 1.0]); k.socket("out.0", [4.57,0.99,-0.17], [0.0, 0.0, 1.0]); k.socket("out.1", [-5.95,5.20,-0.32], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::VAULT, r, j), view: [0.0; 4] },
    Make { id: "graft", name: "graft", sort: Sort::Station, room: [5.8, 4.8, 5.0], options: &[Choice { id: "pot", name: "pot", about: "", takes: takes::HEAD }, Choice { id: "works", name: "works", about: "", takes: takes::HEAD }, Choice { id: "two", name: "two", about: "", takes: takes::HEAD }, Choice { id: "out", name: "out", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.21,0.99,-0.77], [0.0, 0.0, 1.0]); k.socket("out.0", [1.35,0.99,-0.77], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.86,0.91,0.12], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::GRAFT, r, j), view: [0.0; 4] },
    Make { id: "rebuild", name: "rebuild", sort: Sort::Station, room: [6.8, 5.4, 5.8], options: &[Choice { id: "own", name: "own", about: "", takes: takes::HEAD }, Choice { id: "odd", name: "odd", about: "", takes: takes::HEAD }, Choice { id: "limb", name: "limb", about: "", takes: takes::BODY }, Choice { id: "offer", name: "offer", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.41,0.99,-1.05], [0.0, 0.0, 1.0]); k.socket("out.0", [1.55,0.99,-1.05], [0.0, 0.0, 1.0]); k.socket("in.1", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.2", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); k.socket("in.2", [2.72,1.10,1.62], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.92,0.02,-1.70], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::REBUILD, r, j), view: [0.0; 4] },
    Make { id: "scullery", name: "scullery", sort: Sort::Station, room: [6.8, 5.0, 5.8], options: &[Choice { id: "wash", name: "wash", about: "", takes: takes::LIMB | takes::TRUNK }, Choice { id: "boil", name: "boil", about: "", takes: takes::LIMB | takes::TRUNK }, Choice { id: "gloss", name: "gloss", about: "", takes: takes::LIMB | takes::TRUNK }, Choice { id: "paint", name: "paint", about: "", takes: takes::LIMB | takes::TRUNK }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [3.30,5.30,-0.26], [0.0, 0.0, 1.0]); k.socket("out.0", [-3.30,5.30,-0.26], [0.0, 0.0, 1.0]); k.socket("out.1", [-3.30,2.40,0.90], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::SCULLERY, r, j), view: [0.0; 4] },
    Make { id: "hopper", name: "hopper", sort: Sort::Station, room: [5.8, 5.8, 5.6], options: &[Choice { id: "gulp", name: "gulp", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD }, Choice { id: "bolt", name: "bolt", about: "", takes: takes::LIMB | takes::LOAD }, Choice { id: "pick", name: "pick", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB }, Choice { id: "cough", name: "cough", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD }, Choice { id: "hold", name: "hold", about: "", takes: takes::NOTHING }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.0", [-1.22,-5.86,0.00], [0.0, 0.0, 1.0]); k.socket("out.1", [0.00,-5.86,-1.22], [0.0, 0.0, 1.0]); k.socket("out.2", [1.22,-5.86,0.00], [0.0, 0.0, 1.0]); k.socket("out.3", [0.00,-5.86,1.22], [0.0, 0.0, 1.0]); k.socket("in.1", [2.04,3.02,1.02], [0.0, 0.0, 1.0]); k.socket("in.2", [-0.55,3.30,1.90], [0.0, 0.0, 1.0]); k.socket("out.4", [-2.86,2.46,1.30], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::HOPPER, r, j), view: [0.0; 4] },
    Make { id: "jaws", name: "jaws", sort: Sort::Station, room: [6.0, 5.2, 5.8], options: &[Choice { id: "chew", name: "chew", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "first", name: "first", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD }, Choice { id: "crack", name: "crack", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "gum", name: "gum", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "feed", name: "feed", about: "", takes: takes::LIMB | takes::CUBE | takes::LOAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [0.00,0.17,2.60], [0.0, 0.0, 1.0]); k.socket("in.1", [0.00,5.12,2.62], [0.0, 0.0, 1.0]); k.socket("out.2", [-2.00,2.44,2.16], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::JAWS, r, j), view: [0.0; 4] },
    Make { id: "shredder", name: "shredder", sort: Sort::Station, room: [5.4, 5.2, 5.8], options: &[Choice { id: "feet", name: "feet", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "head", name: "head", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD }, Choice { id: "knees", name: "knees", about: "", takes: takes::BODY }, Choice { id: "spare", name: "spare", about: "", takes: takes::BODY }, Choice { id: "load", name: "load", about: "", takes: takes::LIMB | takes::CUBE | takes::LOAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.1", [0.00,0.17,2.60], [0.0, 0.0, 1.0]); k.socket("out.2", [-1.55,2.53,1.60], [0.0, 0.0, 1.0]); k.socket("in.1", [2.40,4.76,1.02], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::SHREDDER, r, j), view: [0.0; 4] },
    Make { id: "mangle", name: "mangle", sort: Sort::Station, room: [6.4, 5.0, 5.0], options: &[Choice { id: "once", name: "once", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "thrice", name: "thrice", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "sheet", name: "sheet", about: "", takes: takes::LOAD }, Choice { id: "limbs", name: "limbs", about: "", takes: takes::LIMB }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in.1", [0.00,2.25,-0.13], [0.0, 0.0, 1.0]); k.socket("out.1", [1.67,1.25,-0.55], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::MANGLE, r, j), view: [0.0; 4] },
    Make { id: "stacker", name: "stacker", sort: Sort::Station, room: [9.0, 5.6, 6.4], options: &[Choice { id: "wall", name: "wall", about: "", takes: takes::CUBE }, Choice { id: "blind", name: "blind", about: "", takes: takes::CUBE }, Choice { id: "fetch", name: "fetch", about: "", takes: takes::NOTHING }, Choice { id: "yard", name: "yard", about: "", takes: takes::NOTHING }, Choice { id: "fire", name: "fire", about: "", takes: takes::NOTHING }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [4.45,0.87,-0.10], [0.0, 0.0, 1.0]); k.socket("in.1", [4.45,0.87,-0.10], [0.0, 0.0, 1.0]); k.socket("out.0", [-3.10,5.25,-0.10], [0.0, 0.0, 1.0]); k.socket("out.1", [-4.45,0.87,-0.10], [0.0, 0.0, 1.0]); k.socket("out.2", [-4.45,2.87,-0.10], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::STACKER, r, j), view: [0.0; 4] },
    Make { id: "magnet", name: "magnet", sort: Sort::Station, room: [9.0, 4.0, 13.0], options: &[Choice { id: "grab", name: "grab", about: "", takes: takes::LIMB | takes::CUBE | takes::LOAD }, Choice { id: "one", name: "one", about: "", takes: takes::BODY | takes::TRUNK | takes::CUBE }, Choice { id: "sweep", name: "sweep", about: "", takes: takes::NOTHING }, Choice { id: "shake", name: "shake", about: "", takes: takes::LIMB | takes::LOAD }, Choice { id: "keep", name: "keep", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.00,1.45,0.00], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,3.48,0.00], [0.0, 0.0, 1.0]); k.socket("out.1", [2.60,3.00,3.50], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::MAGNET, r, j), view: [0.0; 4] },
    Make { id: "furnace", name: "furnace", sort: Sort::Station, room: [9.0, 8.5, 13.0], options: &[Choice { id: "door", name: "door", about: "", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::CUBE }, Choice { id: "bell", name: "bell", about: "", takes: takes::LIMB | takes::CUBE | takes::LOAD }, Choice { id: "turn", name: "turn", about: "", takes: takes::BODY }, Choice { id: "tap", name: "tap", about: "", takes: takes::NOTHING }, Choice { id: "bank", name: "bank", about: "", takes: takes::NOTHING }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("out.0", [-1.40,2.20,-10.90], [0.0, 0.0, 1.0]); k.socket("in", [4.35,1.14,-3.25], [0.0, 0.0, 1.0]); k.socket("in.1", [-4.90,4.40,-7.80], [0.0, 0.0, 1.0]); k.socket("in.2", [3.70,1.69,-3.25], [0.0, 0.0, 1.0]); k.socket("out.1", [0.00,0.02,-5.00], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::FURNACE, r, j), view: [0.0; 4] },
    Make { id: "ladle", name: "ladle", sort: Sort::Station, room: [9.0, 4.0, 16.0], options: &[Choice { id: "pour", name: "pour", about: "", takes: takes::LOAD }, Choice { id: "likeness", name: "likeness", about: "", takes: takes::LOAD }, Choice { id: "dump", name: "dump", about: "", takes: takes::LOAD }, Choice { id: "over", name: "over", about: "", takes: takes::LOAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.00,2.09,0.00], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,1.00,-1.40], [0.0, 0.0, 1.0]); k.socket("out.1", [0.00,0.30,0.00], [0.0, 0.0, 1.0]); k.socket("out.2", [0.00,0.80,-1.40], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::LADLE, r, j), view: [0.0; 4] },
    Make { id: "cast", name: "cast", sort: Sort::Station, room: [7.6, 7.6, 3.4], options: &[Choice { id: "pigs", name: "pigs", about: "", takes: takes::LOAD }, Choice { id: "hooks", name: "hooks", about: "", takes: takes::LOAD }, Choice { id: "blanks", name: "blanks", about: "", takes: takes::LOAD }, Choice { id: "weights", name: "weights", about: "", takes: takes::LOAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.00,0.88,-0.07], [0.0, 0.0, 1.0]); k.socket("out.0", [3.75,0.42,-3.36], [0.0, 0.0, 1.0]); k.socket("out.1", [0.92,0.42,-3.36], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::CAST, r, j), view: [0.0; 4] },
    Make { id: "book", name: "book", sort: Sort::Station, room: [6.9, 5.4, 5.8], options: &[Choice { id: "likeness", name: "likeness", about: "", takes: takes::BODY }, Choice { id: "bust", name: "bust", about: "", takes: takes::BODY | takes::TRUNK }, Choice { id: "iron", name: "iron", about: "", takes: takes::LOAD }, Choice { id: "zincs", name: "zincs", about: "", takes: takes::LOAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in.1", [0.00,0.60,0.14], [0.0, 0.0, 1.0]); k.socket("out.1", [-3.35,0.36,-0.50], [0.0, 0.0, 1.0]); k.socket("in", [2.60,5.05,-2.90], [0.0, 0.0, 1.0]); k.socket("out.0", [0.00,5.05,-0.75], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::BOOK, r, j), view: [0.0; 4] },
    Make { id: "forge", name: "forge", sort: Sort::Station, room: [8.0, 6.0, 10.5], options: &[Choice { id: "hook", name: "hook", about: "", takes: takes::LOAD }, Choice { id: "hoop", name: "hoop", about: "", takes: takes::CUBE }, Choice { id: "plate", name: "plate", about: "", takes: takes::LOAD }, Choice { id: "true", name: "true", about: "", takes: takes::LIMB }, Choice { id: "egg", name: "egg", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [3.87,0.83,-2.05], [0.0, 0.0, 1.0]); k.socket("in.1", [3.60,1.39,2.52], [0.0, 0.0, 1.0]); k.socket("in.2", [2.10,2.55,-0.92], [0.0, 0.0, 1.0]); k.socket("in.3", [-2.36,1.76,-0.98], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.89,2.48,-1.52], [0.0, 0.0, 1.0]); k.socket("out.1", [0.05,0.58,-2.50], [0.0, 0.0, 1.0]); k.socket("out.2", [-3.60,1.39,2.52], [0.0, 0.0, 1.0]); k.socket("out.3", [-2.36,1.76,-0.98], [0.0, 0.0, 1.0]); k.socket("out.4", [2.10,2.55,-0.92], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::FORGE, r, j), view: [0.0; 4] },
    Make { id: "copyist", name: "copyist", sort: Sort::Station, room: [5.8, 4.4, 4.9], options: &[Choice { id: "in", name: "in", about: "", takes: 255 }, Choice { id: "out", name: "out", about: "", takes: 255 }, Choice { id: "torn", name: "torn", about: "", takes: 255 }, Choice { id: "dark", name: "dark", about: "", takes: 255 }, Choice { id: "wake", name: "wake", about: "", takes: 255 }, Choice { id: "mend", name: "mend", about: "", takes: 255 }, Choice { id: "wiped", name: "wiped", about: "", takes: 255 }, Choice { id: "true", name: "true", about: "", takes: takes::HEAD }, Choice { id: "gentle", name: "gentle", about: "", takes: takes::HEAD }, Choice { id: "knows", name: "knows", about: "", takes: takes::HEAD }, Choice { id: "other", name: "other", about: "", takes: takes::HEAD }, Choice { id: "voice", name: "voice", about: "", takes: takes::HEAD }, Choice { id: "part", name: "part", about: "", takes: takes::HEAD }, Choice { id: "moved", name: "moved", about: "", takes: takes::HEAD }, Choice { id: "turn", name: "turn", about: "", takes: takes::HEAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [0.74,1.30,-1.19], [0.0, 0.0, 1.0]); k.socket("out.0", [-0.74,1.30,-1.19], [0.0, 0.0, 1.0]); k.socket("out.1", [0.00,0.98,1.30], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::COPYIST, r, j), view: [0.0; 4] },
    Make { id: "porter", name: "porter", sort: Sort::Station, room: [4.6, 4.4, 4.4], options: &[Choice { id: "one", name: "one", about: "", takes: takes::BODY }, Choice { id: "all", name: "all", about: "", takes: takes::BODY }, Choice { id: "hold", name: "hold", about: "", takes: takes::BODY }, Choice { id: "carry", name: "carry", about: "", takes: takes::BODY }, Choice { id: "back", name: "back", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.30,0.80,1.95], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::PORTER, r, j), view: [0.0; 4] },
    Make { id: "magpie", name: "magpie", sort: Sort::Station, room: [4.6, 4.4, 4.4], options: &[Choice { id: "eye", name: "eye", about: "", takes: takes::BODY }, Choice { id: "magnet", name: "magnet", about: "", takes: takes::BODY }, Choice { id: "last", name: "last", about: "", takes: takes::BODY }, Choice { id: "dear", name: "dear", about: "", takes: takes::BODY }, Choice { id: "nest", name: "nest", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.30,0.80,1.95], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::MAGPIE, r, j), view: [0.0; 4] },
    Make { id: "rattle", name: "rattle", sort: Sort::Station, room: [4.6, 4.4, 4.4], options: &[Choice { id: "softly", name: "softly", about: "", takes: takes::BODY }, Choice { id: "quiet", name: "quiet", about: "", takes: takes::BODY }, Choice { id: "blow", name: "blow", about: "", takes: takes::BODY }, Choice { id: "note", name: "note", about: "", takes: takes::BODY }, Choice { id: "listen", name: "listen", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.30,0.80,1.95], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::RATTLE, r, j), view: [0.0; 4] },
    Make { id: "locks", name: "locks", sort: Sort::Station, room: [4.6, 4.4, 4.4], options: &[Choice { id: "keys", name: "keys", about: "", takes: takes::BODY }, Choice { id: "ear", name: "ear", about: "", takes: takes::BODY }, Choice { id: "bar", name: "bar", about: "", takes: takes::BODY }, Choice { id: "looked", name: "looked", about: "", takes: takes::BODY }, Choice { id: "shut", name: "shut", about: "", takes: takes::BODY }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in", [2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.0", [-2.30,0.14,-0.55], [0.0, 0.0, 1.0]); k.socket("out.1", [-2.30,0.80,1.95], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::LOCKS, r, j), view: [0.0; 4] },
    Make { id: "broker", name: "broker", sort: Sort::Station, room: [4.6, 4.4, 4.4], options: &[Choice { id: "piece", name: "piece", about: "", takes: takes::LOAD }, Choice { id: "heap", name: "heap", about: "", takes: takes::LOAD }, Choice { id: "aloud", name: "aloud", about: "", takes: takes::LOAD }, Choice { id: "whose", name: "whose", about: "", takes: takes::LOAD }, Choice { id: "back", name: "back", about: "", takes: takes::LOAD }], build: |k: &mut Bench, s: &Spec| { k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); k.socket("in.1", [2.30,0.80,1.95], [0.0, 0.0, 1.0]); k.socket("out.1", [-1.16,3.07,1.26], [0.0, 0.0, 1.0]); k.socket("out.2", [0.90,1.02,0.26], [0.0, 0.0, 1.0]); k.socket("out.3", [1.40,0.66,0.30], [0.0, 0.0, 1.0]); k.socket("out.4", [-1.66,0.40,0.24], [0.0, 0.0, 1.0]); k.socket("out.5", [-1.78,1.56,1.14], [0.0, 0.0, 1.0]); k.socket("out.6", [-2.05,2.72,0.74], [0.0, 0.0, 1.0]); k.socket("out.7", [0.00,0.03,1.30], [0.0, 0.0, 1.0]); }, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::BROKER, r, j), view: [0.0; 4] },
];
pub mod cradle {
pub const BEAT: f32 = crate::score::BEAT;
pub const fn beats(n: f32) -> f32 {
    n * BEAT
}

pub const COMES: f32 = beats(8.0);
pub const GOES: f32 = beats(4.0);
pub const WARES: [&str; 23] = [
    "hound", "burden", "scout", "orderly", "post", "shellback", "brolly", "hindsight", "doorward", "nightwatch", "journeyman", "wireless", "roadster", "backbone", "sidearm", "longeye", "helve",
    "lantern", "lodestar", "valuer", "latchkey", "stitch", "stick",
];
pub fn kind_of(ware: &str) -> u8 {
    WARES.iter().position(|w| *w == ware).map_or(0, |i| i as u8 + 1)
}

pub mod with {
    /// she need not be asked any more: at the end her head is lifted into the cup of the river that waits before the machine (`out.2`)
    pub const HEAD_OFF: u32 = 1;
    /// nothing more is wanted of what sits on the chair, and it goes by the flap behind (`out.1`)
    pub const REST_OFF: u32 = 2;
    /// at this table there is nobody yet: first of all somebody is taken off the river
    pub const HEAD_ON: u32 = 4;
    /// whoever was in the head is in the thing now, and it leaves empty (`out.2`)
    pub const BLANK_OFF: u32 = 8;
    /// both their arms are wanted, though one makes a thing by itself: two hands to a table. (Otherwise the right one is meant, and the left where there is no other.)
    pub const BOTH: u32 = 16;
    /// the left one is meant, though there is a right one
    pub const LEFT: u32 = 32;
    /// nobody sits on the chair yet: a trunk that is nobody's comes in by the flap (`in.2`) before anything else, sitting, and is set down there. (`Job::has` says what there is then)
    pub const TRUNK_ON: u32 = 64;
}

}
pub mod recorded;
pub mod hopper { pub fn sinks(place: u16, n: u16) -> u16 { if n > place { n - 1 } else { n } } }
pub mod vault { pub const BY_THE_RING: u8 = 255; pub fn racks(s: &super::Spec) -> Vec<glam::Vec3> { vec![glam::Vec3::ZERO; 2 * ((s.long.max(2.3) / 2.3).round() as usize).clamp(1, 8)] } }
/// What is said at a station.
pub const SAID: &[(&str, &[Line])] = &[];
pub fn lines(id: &str) -> &'static [Line] {
    SAID.iter().find(|s| s.0 == id).map_or(&[], |s| s.1)
}
/// Where somebody or something is that a station keeps for a while: the n-th place, in the station's own room, looking to -z.
pub fn place(id: &str, s: &Spec, n: u16) -> Option<glam::Affine3A> {
    None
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
