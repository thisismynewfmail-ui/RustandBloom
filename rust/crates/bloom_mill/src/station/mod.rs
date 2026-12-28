//! Every machine there is, each in a file of its own, and what they have in common: a [`Make`] in a table.
//!
//! To add one: a file with `pub const MAKE`, its line in [`ALL`], and `mill check <id>` until nothing is wrong with it. It is saved by its `id`, so
//! an id is for ever; the order in the table means nothing.

use crate::kit::Bench;
use crate::rig::{Pose, Rig};
use crate::score::Score;
use glam::Vec3;

pub mod belt;
pub mod cuber;
pub mod cup;
pub mod hanger;
pub mod undoer;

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

/// How a head that is in it feels: whoever runs the thing, or only sits there. A machine with several places has one of these for each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sense {
    /// is there anybody in this place? 0 .. 1: it is being put in or taken out
    pub there: f32,
    /// switched on, 0..1; and how far it has come round
    pub on: f32,
    pub fear: f32,
    pub pain: f32,
    pub joy: f32,
    pub sad: f32,
    /// it has given up talking, 0..1
    pub mute: f32,
    /// it is saying something just now, 0..1
    pub talk: f32,
    /// what it looks at, in the machine's own room
    pub gaze: Option<Vec3>,
    /// somebody has been staring at it for so long, in seconds
    pub stared: f32,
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
    pub heads: [Sense; 6],
    /// how dark it is where it stands, 0 noon .. 1; and how hard it rains
    pub night: f32,
    pub rain: f32,
    /// a number the game keeps for it: how a signal stands, how full a drawer is, how much there is on a stack
    pub state: f32,
}

/// What is asked of it, of whom.
#[derive(Clone, Copy, Debug, Default)]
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
    /// which of its places is meant, if it has several
    pub place: u8,
    /// a place in its own room that it is about: where whoever asks stands, where somebody is to be sent
    pub aim: [f32; 3],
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
pub const ALL: &[Make] = &[hanger::MAKE, cup::MAKE, belt::MAKE, cuber::MAKE, undoer::MAKE];
pub fn by_id(id: &str) -> Option<&'static Make> {
    ALL.iter().find(|m| m.id == id)
}
impl Make {
    /// Put one together.
    pub fn rig(&self, s: &Spec) -> Rig {
        let mut b = Bench::new(crate::dice::mix(self.id.bytes().fold(s.variant as u64, |h, c| crate::dice::mix(h ^ c as u64)) ^ (s.house as u64) << 40));
        (self.build)(&mut b, s);
        Rig::of(b)
    }
    pub fn option(&self, id: &str) -> Option<u8> {
        self.options.iter().position(|o| o.id == id).map(|i| i as u8)
    }
}
