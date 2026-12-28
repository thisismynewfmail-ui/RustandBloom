//! Androids: what one is made of, and what becomes of that.
//!
//! The head is the android. Everything it knows and likes and is afraid of is in there and goes wherever the head
//! goes; a torso, two arms and two legs are things it has on. Any of them fits any other. The sockets have been the same
//! since before anybody thought of making them different, which is why androids are cheap, and why it is so easy to do
//! to them what is done to them.
//!
//! A part is worth five when it leaves the works and one when there is hardly more of it than its frame. Whatever is
//! taken off loses one, and it is always the piece further from the head that does: an arm loses, the torso it came off
//! does not; a torso loses, the head it came off does not. At nought it is broken, and no socket will close on it until
//! a works has had it on the bench.

pub mod basic;
pub mod basic_art;
pub mod basic_face;
pub mod basic_kit;
pub mod basic_more;
pub mod basic_rest;
pub mod bench;
pub mod book;
pub mod code;
pub mod crawlers;
pub mod crew;
pub mod fem;
pub mod fem_art;
pub mod fem_brush;
pub mod fem_face;
pub mod fem_look;
pub mod fem_wig;
pub mod fem_work;
pub mod form;
pub mod gang;
pub mod kit;
pub mod labor;
pub mod misc;
pub mod names;
pub mod nan;
pub mod nights;
pub mod paws;
pub mod press;
pub mod relief;
pub mod rovers;
pub mod shell;
pub mod trade;
pub mod trade_hall;
pub mod trade_night;
pub mod trade_street;
pub mod visage;
pub mod wig;
pub mod yard;

use crate::body::skeleton::B;
use crate::genome::{Genome, Population, DROID};
use crate::rng::{hash01, splitmix, Rng};
pub use book::{Gear, Model};
use serde::{Deserialize, Serialize};

pub type Id = u32;

/// How old one is, for whatever asks: grown on the day it is switched on, and never any older.
pub const GROWN: f32 = 30.0;

/// The five trades of the works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Class {
    /// two arms, two legs, and nothing on its face
    Basic,
    Fembot,
    /// ball-jointed, porcelain, and more of a person than is convenient
    Nandroid,
    Labor,
    /// everything else that rolls, crawls, sweeps or was put together out of what there was
    Misc,
}
impl Class {
    pub const ALL: [Class; 5] = [Class::Basic, Class::Fembot, Class::Nandroid, Class::Labor, Class::Misc];
    pub fn name(self) -> &'static str {
        ["basic humanoid", "fembot", "maid nandroid", "labour robot", "service machine"][self as usize]
    }
    /// Said by somebody who has never met this one.
    pub fn stranger(self) -> &'static str {
        ["android", "fembot", "nandroid", "labour robot", "machine"][self as usize]
    }
    /// Can it be dressed? What covers the others is bolted on.
    pub fn wears(self) -> bool {
        matches!(self, Class::Basic | Class::Fembot | Class::Nandroid)
    }
    /// How much of a knock it takes: 1 is somebody made of flesh and good bones.
    pub fn tough(self) -> f32 {
        [1.15, 0.85, 0.55, 3.4, 1.4][self as usize]
    }
    /// What current does to it, 1 being what it does to flesh. Fine work has nothing in it to stop it.
    pub fn conducts(self) -> f32 {
        [1.0, 1.35, 2.1, 0.45, 0.9][self as usize]
    }
    /// How much of what it feels gets as far as its face, its hands and the way it stands: 1 is anybody who was born.
    pub const fn shows(self) -> f32 {
        [0.40, 0.80, 1.15, 0.35, 0.70][self as usize]
    }
    /// How many of a hundred androids are of this kind.
    pub fn share(self) -> f32 {
        [40.0, 24.0, 11.0, 14.0, 11.0][self as usize]
    }
    pub fn by_name(n: &str) -> Option<Class> {
        match n.trim().to_ascii_lowercase().as_str() {
            "basic" | "basic humanoid" | "humanoid" => Some(Class::Basic),
            "fem" | "fembot" => Some(Class::Fembot),
            "nan" | "nandroid" | "maid" | "maid nandroid" => Some(Class::Nandroid),
            "labor" | "labour" | "labour robot" | "labor robot" => Some(Class::Labor),
            "misc" | "machine" | "service machine" => Some(Class::Misc),
            _ => None,
        }
    }
}

/// Where a part goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Seat { Head, Torso, ArmL, ArmR, LegL, LegR }
impl Seat {
    pub const ALL: [Seat; 6] = [Seat::Head, Seat::Torso, Seat::ArmL, Seat::ArmR, Seat::LegL, Seat::LegR];
    pub const LIMBS: [Seat; 4] = [Seat::ArmL, Seat::ArmR, Seat::LegL, Seat::LegR];
    pub fn i(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        ["head", "torso", "left arm", "right arm", "left leg", "right leg"][self as usize]
    }
    /// The same without saying which side.
    pub fn kind(self) -> &'static str {
        ["head", "torso", "arm", "arm", "leg", "leg"][self as usize]
    }
    pub fn arm(self) -> bool {
        matches!(self, Seat::ArmL | Seat::ArmR)
    }
    pub fn leg(self) -> bool {
        matches!(self, Seat::LegL | Seat::LegR)
    }
    /// -1 their left, +1 their right, 0 the middle.
    pub fn side(self) -> f32 {
        match self { Seat::ArmL | Seat::LegL => -1.0, Seat::ArmR | Seat::LegR => 1.0, _ => 0.0 }
    }
    /// Where in the four that hang on a torso.
    pub fn hook(self) -> Option<usize> {
        (self as usize).checked_sub(2)
    }
    /// Will something made for `self` go in at `socket`? An arm goes in at either shoulder. It is still a left arm.
    pub fn goes(self, socket: Seat) -> bool {
        self == socket || self.arm() && socket.arm() || self.leg() && socket.leg()
    }
    /// The first bone of it.
    pub fn bone(self) -> B {
        match self { Seat::Head => B::Head, Seat::Torso => B::Pelvis, Seat::ArmL => B::UArmL, Seat::ArmR => B::UArmR, Seat::LegL => B::ThighL, Seat::LegR => B::ThighR }
    }
    /// Whose part of the body a wound is in.
    pub fn of(p: crate::life::med::Part) -> Seat {
        [Seat::Head, Seat::Torso, Seat::ArmL, Seat::ArmR, Seat::LegL, Seat::LegR][p.region()]
    }
    pub fn by_name(n: &str) -> Option<Seat> {
        let n = n.trim().to_ascii_lowercase().replace('_', " ");
        Seat::ALL.into_iter().find(|s| s.name() == n)
    }
}

pub const GRADES: [&str; 6] = ["broken", "bare", "failing", "worn", "sound", "pristine"];
/// The colour each grade is shown in.
pub const GRADE_HUE: [u32; 6] = [0x5A4A48, 0xB4452E, 0xD08030, 0xD8C04A, 0x8EC06A, 0x6AD0C8];
/// What is left of the price of a new one.
pub const GRADE_WORTH: [f32; 6] = [0.03, 0.11, 0.27, 0.50, 0.76, 1.0];

fn is_zero(v: &u8) -> bool {
    *v == 0
}
fn no_soil(v: &[u8; 4]) -> bool {
    *v == [0; 4]
}
fn nobody(v: &Id) -> bool {
    *v == 0
}
fn middling() -> [u8; 4] {
    [128; 4]
}

/// What has got on it: each 0 none .. 15 caked with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Soil { Dirt, Rust, Soot, Oil }

/// The three things a yard has to say about anybody (`life::mill`, the assaying carousel).
pub const STAMPS: [&str; 3] = ["WHOLE", "APART", "DOWN"];

/// One part of an android, whether anybody is using it or not. A handful of numbers: what it looks like and what can be
/// done with it are worked out from them, the same every time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Limb {
    pub class: Class,
    /// which of that class's models, by its place in the book
    pub model: u8,
    /// what it was made to be. A left arm in a right shoulder is a left arm
    pub seat: Seat,
    /// 5 as it left the works .. 1 hardly more than the frame, 0 broken
    pub grade: u8,
    /// how far it is on the way to being worth one less, in hundredths
    #[serde(default, skip_serializing_if = "is_zero")]
    pub wear: u8,
    pub seed: u32,
    /// how the casting came out: tint, gloss, size, girth, each about the middle
    #[serde(default = "middling")]
    pub cast: [u8; 4],
    #[serde(default, skip_serializing_if = "no_soil")]
    pub soil: [u8; 4],
    /// what has gone through it and not been filled
    #[serde(default, skip_serializing_if = "is_zero")]
    pub holes: u8,
    /// how often it has been taken off somebody, and how often mended
    #[serde(default, skip_serializing_if = "is_zero")]
    pub off: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mended: u8,
    /// a coat of paint it did not come with: one more than its place in `book::SPRAYS`
    #[serde(default, skip_serializing_if = "is_zero")]
    pub coat: u8,
    /// of a trunk: what it says on the breast, in red, since somebody has been through a yard: one more than its place in `STAMPS`. It does not wash off
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mark: u8,
    /// whose it was when it was new
    #[serde(default, skip_serializing_if = "nobody")]
    pub first: Id,
    /// of a head: who is in it. An empty one is only a thing
    #[serde(default, skip_serializing_if = "nobody")]
    pub soul: Id,
}

impl Limb {
    /// Out of the mould.
    pub fn new(class: Class, model: u8, seat: Seat, seed: u32) -> Limb {
        let n = |k: i64| { let v = (0..3).map(|i| hash01(seed as u64, &[k, i])).sum::<f32>() / 3.0; (v * 255.0) as u8 };
        Limb { class, model, seat, grade: 5, wear: 0, seed, cast: [n(1), n(2), n(3), n(4)], soil: [0; 4], holes: 0, off: 0, mended: 0, coat: 0, mark: 0, first: 0, soul: 0 }
    }
    pub fn model(&self) -> &'static Model {
        book::model(self.class, self.model)
    }
    pub fn broken(&self) -> bool {
        self.grade == 0
    }
    /// How good it still is, 0..1, all told.
    pub fn sound(&self) -> f32 {
        if self.grade == 0 { 0.0 } else { (self.grade as f32 - self.wear as f32 / 100.0) / 5.0 }
    }
    pub fn grade_name(&self) -> &'static str {
        GRADES[self.grade.min(5) as usize]
    }
    /// "failing Clementine left arm".
    pub fn label(&self) -> String {
        format!("{} {} {}", self.grade_name(), self.model().name, self.seat.name())
    }
    /// What has been stamped on it.
    pub fn stamped(&self) -> Option<&'static str> {
        STAMPS.get((self.mark as usize).checked_sub(1)?).copied()
    }
    /// Without what state it is in.
    pub fn plain(&self) -> String {
        format!("{} {}", self.model().name, self.seat.name())
    }
    pub fn dice(&self, tag: u64) -> Rng {
        Rng::new(splitmix(self.seed as u64 ^ (self.class as u64) << 40 ^ (self.model as u64) << 48 ^ (self.seat as u64) << 56) ^ tag)
    }
    /// How the casting came out, -1..1 about the middle: 0 tint, 1 gloss, 2 size, 3 girth.
    pub fn cast(&self, i: usize) -> f32 {
        (self.cast[i] as f32 - 127.5) / 127.5
    }
    pub fn soil(&self, s: Soil) -> f32 {
        self.soil[s as usize] as f32 / 15.0
    }
    pub fn get_on(&mut self, s: Soil, n: f32) {
        let v = &mut self.soil[s as usize];
        *v = (*v as f32 + n * 15.0).round().clamp(0.0, 15.0) as u8;
    }
    /// Use, blows, weather: so many hundredths of a grade, to something as tough as a person. Says how many grades it cost.
    pub fn wear_by(&mut self, n: f32) -> u8 {
        if n <= 0.0 || self.grade == 0 {
            return 0;
        }
        let mut w = self.wear as f32 + n / self.class.tough();
        let was = self.grade;
        while w >= 100.0 && self.grade > 0 {
            w -= 100.0;
            self.grade -= 1;
        }
        // (nothing goes on wearing once there is nothing left of it)
        self.wear = if self.grade == 0 { 0 } else { w.min(99.0) as u8 };
        was - self.grade
    }
    /// It has come out of its socket, and the socket kept a little of it.
    pub fn taken_off(&mut self) {
        self.off = self.off.saturating_add(1);
        self.grade = self.grade.saturating_sub(1);
        if self.grade == 0 {
            self.wear = 0;
        }
    }
    /// A grade better, as a works leaves it: clean, filled, and oiled.
    pub fn mend(&mut self, to: u8) {
        self.grade = to.min(5).max(self.grade);
        self.wear = 0;
        self.holes = 0;
        self.mark = 0;
        self.soil = [0; 4];
        self.mended = self.mended.saturating_add(1);
    }
    /// What it would fetch, in coins.
    pub fn worth(&self) -> f32 {
        let share = match self.seat { Seat::Head => 0.42, Seat::Torso => 0.22, _ => 0.09 };
        let g = GRADE_WORTH[self.grade.min(5) as usize];
        let g = g - (g - GRADE_WORTH[self.grade.min(5).saturating_sub(1) as usize]) * self.wear as f32 / 100.0;
        self.model().price * share * g
    }
    /// What a works asks for making it `to`, and how many hours that takes.
    pub fn mending(&self, to: u8) -> (f32, f32) {
        let steps = to.min(5).saturating_sub(self.grade) as f32;
        if steps <= 0.0 && self.wear < 8 && self.holes == 0 {
            return (0.0, 0.0);
        }
        let whole = match self.seat { Seat::Head => 0.42, Seat::Torso => 0.22, _ => 0.09 } * self.model().price;
        // (from nought to one is the frame, and that has to be made again)
        let frame = (self.grade == 0) as u8 as f32;
        let k = 0.13 * steps + 0.10 * frame + 0.05 * self.wear as f32 / 100.0 + 0.004 * self.holes as f32;
        ((whole * k + 2.0).max(3.0), 0.35 + 0.55 * steps + 1.2 * frame)
    }
    /// Kilograms.
    pub fn mass(&self) -> f32 {
        let m = self.model();
        let whole = m.build.mass();
        whole * match self.seat { Seat::Head => 0.10, Seat::Torso => 0.48, Seat::ArmL | Seat::ArmR => 0.075, _ => 0.135 } * (1.0 - 0.06 * (5 - self.grade.min(5)) as f32)
    }
    /// Changes when it has to be drawn again.
    pub fn key(&self) -> u64 {
        let a = self.class as u64 | (self.model as u64) << 4 | (self.seat as u64) << 12 | (self.grade as u64) << 16 | (self.wear as u64 / 25) << 20 | (self.coat as u64) << 24 | (self.holes.min(15) as u64) << 32 | (self.mark as u64 & 7) << 36;
        let s = self.soil.iter().fold(0u64, |k, v| k << 4 | (*v / 3) as u64);
        let c = self.cast.iter().fold(0u64, |k, v| k << 8 | *v as u64);
        splitmix(splitmix(a ^ s << 40) ^ (self.seed as u64) << 32 ^ c)
    }
    /// The same thing to look at and to use, whoever's it was.
    pub fn same_make(&self, o: &Limb) -> bool {
        self.class == o.class && self.model == o.model
    }
}

/// What lies on a heap, hangs on a hook or is in somebody's bag: a part, and whatever is still fitted to it. Only a torso
/// ever has anything on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Lump {
    pub limb: Limb,
    /// arms and legs, in the order of `Seat::LIMBS`
    #[serde(default, skip_serializing_if = "bare")]
    pub on: [Option<Limb>; 4],
}
fn bare(v: &[Option<Limb>; 4]) -> bool {
    v.iter().all(|l| l.is_none())
}
impl From<Limb> for Lump {
    fn from(limb: Limb) -> Lump {
        Lump { limb, on: [None; 4] }
    }
}
impl Lump {
    pub fn seat(&self) -> Seat {
        self.limb.seat
    }
    /// Everything there is of it.
    pub fn all(&self) -> impl Iterator<Item = &Limb> {
        std::iter::once(&self.limb).chain(self.on.iter().flatten())
    }
    pub fn mass(&self) -> f32 {
        self.all().map(|l| l.mass()).sum()
    }
    pub fn worth(&self) -> f32 {
        self.all().map(|l| l.worth()).sum()
    }
    pub fn key(&self) -> u64 {
        self.on.iter().fold(self.limb.key(), |k, l| splitmix(k.rotate_left(7) ^ l.map_or(1, |l| l.key())))
    }
    pub fn label(&self) -> String {
        let n = self.on.iter().flatten().count();
        match (self.limb.seat, n) {
            (Seat::Torso, 4) => format!("{} {} body, without a head", self.limb.grade_name(), self.limb.model().name),
            (Seat::Torso, 1..) => format!("{}, with {} on it", self.limb.label(), count(n, "limb")),
            _ => self.limb.label(),
        }
    }
}
fn count(n: usize, w: &str) -> String {
    match n { 1 => format!("one {w}"), 2 => format!("two {w}s"), 3 => format!("three {w}s"), 4 => format!("four {w}s"), _ => format!("{n} {w}s") }
}

/// Why something would not go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wont {
    /// it is broken: the socket will not close on it
    Broken,
    /// there is one there already
    Taken,
    /// nothing to fit it to
    NoTorso,
    /// that torso goes about on something else, and has no hips
    NoHips,
    /// it is not made for that place
    Wrong,
    /// there is somebody in that head
    Somebody,
    /// it is in a block, and there is no neck to be seen
    Pressed,
}
impl Wont {
    pub fn text(self) -> &'static str {
        match self {
            Wont::Broken => "It is broken. No socket will close on it until an android factory has had it on the bench.",
            Wont::Taken => "There is one there already.",
            Wont::NoTorso => "There is no torso to fit it to.",
            Wont::NoHips => "That body has no hips: it goes about on something else.",
            Wont::Wrong => "It is not made to go there.",
            Wont::Somebody => "There is somebody in that head.",
            Wont::Pressed => "There is no neck to put it on. They would have to be cut out of that first, and nobody can do it but an android factory.",
        }
    }
}

/// Where an android is when it is not going about by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Berth {
    /// wherever its body takes it, or wherever it was dropped
    #[default]
    Free,
    /// in somebody's hands
    Held(Id),
    /// in somebody's bag, where it is dark
    Bagged(Id),
    /// fitted into a thing that has a place for a head: which prop (`world::props::Prop::id`), and which of its places
    Set(u32, u8),
    /// the same, on something that goes about: which vehicle (`life::drive::Vid`)
    Rig(u32, u8),
    /// on their way through a plant: which of the loads in it they are (`life::mill::Load::id`)
    Line(u32),
}
impl Berth {
    /// Who has it, if somebody has.
    pub fn bearer(self) -> Option<Id> {
        match self { Berth::Held(w) | Berth::Bagged(w) => Some(w), _ => None }
    }
    /// Is it fixed into something?
    pub fn fixed(self) -> bool {
        matches!(self, Berth::Set(..) | Berth::Rig(..) | Berth::Line(_))
    }
}

/// Something that has been done to its body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change { Lost, Fitted, Mended, Broke, Shot, Sold, Freed, Woken, Switched, Scrapped,
    /// another one was built after it, or it is that one; all that it knew was taken out; somebody else was put in with it (`life::engine`)
    Copied, Blanked, Joined,
    /// it went through a press; and it was cut out of what that had made of it
    Pressed, CutOut }

/// How an android remembers that.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Past {
    pub when: f64,
    pub what: Change,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<Seat>,
    /// what it was that came or went
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limb: Option<Limb>,
    pub by: Id,
}

/// What makes somebody an android. Whoever has one of these is one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Droid {
    pub head: Limb,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torso: Option<Limb>,
    /// in the order of `Seat::LIMBS`, by the socket they are in
    #[serde(default)]
    pub limbs: [Option<Limb>; 4],
    /// torso and limbs, how much each has become its own: 0 a stranger's .. 1 it does not think about it
    #[serde(default)]
    pub own: [f32; 5],
    /// who has the papers for it; 0 for nobody
    #[serde(default, skip_serializing_if = "nobody")]
    pub owner: Id,
    /// the place it belongs to, when it is not a person's
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firm: Option<(u16, u16)>,
    #[serde(default)]
    pub berth: Berth,
    /// is it on? One that is off knows nothing, and minds nothing
    #[serde(default = "yes")]
    pub on: bool,
    /// how tightly the governor has it: 1 does as it is told .. 0 does as it likes
    #[serde(default)]
    pub govern: f32,
    /// standing in a showroom with a ticket on it: what is asked for it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub past: Vec<Past>,
    /// what it makes of what it has been made into: 0 at peace with it .. 1 not to be borne
    #[serde(default)]
    pub dread: f32,
    /// coming round again after everything went dark: seconds of it still to go
    #[serde(default)]
    pub boot: f32,
    /// what is left in the cell: 1 full .. 0 it stops where it is
    #[serde(default = "full")]
    pub charge: f32,
    /// hours since it last did what it is for
    #[serde(default)]
    pub away: f32,
    /// it has been through a press, and this is what it is now, with whatever of it was pressed with the head (`press::Pressed`). It has no body
    /// besides
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press: Option<Box<press::Pressed>>,
    /// how high it speaks, if that is not how it was built to: it has got somebody else's voice (`life::engine`). Nought is its own
    #[serde(default, skip_serializing_if = "is_nought")]
    pub tongue: f32,
}
fn is_nought(v: &f32) -> bool {
    *v == 0.0
}
fn full() -> f32 {
    1.0
}
fn yes() -> bool {
    true
}

/// How a body gets about, as it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Go {
    /// on two legs
    Walk,
    /// on one, and whatever it can hold on to
    Hop,
    /// on its belly, by its arms
    Drag,
    /// on something that turns
    Roll,
    /// on all fours, as it was built to
    Trot,
    /// it does not
    Not,
}

/// What a body can do as it stands, set against an ordinary grown person's 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Able {
    pub speed: f32,
    pub lift: f32,
    /// fine work: a page turned, a stitch
    pub deft: f32,
    pub hands: u8,
    /// what a blow from it is worth
    pub hit: f32,
    /// 0 porcelain .. 1 plate
    pub guard: f32,
    pub sight: f32,
    pub hearing: f32,
    pub stairs: bool,
    pub ladders: bool,
}

/// What is odd about a body, for whoever lives in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Odd {
    /// 0 every part its own .. 1 none of them
    pub strange: f32,
    /// how much heavier it is on one side than the other
    pub lopsided: f32,
    /// what is not there at all
    pub missing: f32,
    /// how bad the worst of it is
    pub ruin: f32,
    /// parts from below its station, or far above it
    pub beneath: f32,
}

impl Droid {
    /// One of these, new: whole, clean, and nobody's.
    pub fn new(class: Class, model: u8, r: &mut Rng) -> Droid {
        let seed = r.next_u64() as u32;
        let mk = |s: Seat, r: &mut Rng| {
            let mut l = Limb::new(class, model, s, r.next_u64() as u32);
            // (what is poured on one day looks alike)
            let day = Limb::new(class, model, s, seed);
            l.cast = [0, 1, 2, 3].map(|i| ((l.cast[i] as u16 + day.cast[i] as u16 * 3) / 4) as u8);
            l
        };
        let head = mk(Seat::Head, r);
        let hips = head.model().gear.legs();
        let arms = head.model().arms;
        let mut limbs = [None; 4];
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            limbs[i] = (if s.arm() { arms } else { hips }).then(|| mk(s, r));
        }
        Droid { head, torso: Some(mk(Seat::Torso, r)), limbs, own: [1.0; 5], owner: 0, firm: None, berth: Berth::Free, on: true, govern: 0.8, price: None, past: vec![], dread: 0.0, boot: 0.0, charge: 1.0, away: 0.0, press: None, tongue: 0.0 }
    }

    /// How high it speaks when nothing is the matter with it, 1 being the middle of all voices: what it was drawn to sound like, by its works and by its boards.
    pub fn organ(&self, g: &Genome) -> f32 {
        if self.tongue > 0.0 {
            return self.tongue;
        }
        let k = match self.model().voice { book::Voice::He => 0.72, book::Voice::She => 1.14, book::Voice::It => 0.94 };
        let k = k * match self.class() { Class::Basic => 0.98, Class::Fembot => 1.0, Class::Nandroid => 1.10, Class::Labor => 0.66, Class::Misc => 1.16 };
        let size = (self.head.shape().head_h / 12.6).clamp(0.5, 2.0);
        k * (1.0 + 0.05 * code::Cast::of(g).pitch.clamp(-2.4, 2.4)) * size.powf(-0.25)
    }
    pub fn class(&self) -> Class {
        self.head.class
    }
    pub fn model(&self) -> &'static Model {
        self.head.model()
    }
    pub fn limb(&self, s: Seat) -> Option<&Limb> {
        match s { Seat::Head => Some(&self.head), Seat::Torso => self.torso.as_ref(), _ => self.limbs[s.hook()?].as_ref() }
    }
    pub fn limb_mut(&mut self, s: Seat) -> Option<&mut Limb> {
        match s { Seat::Head => Some(&mut self.head), Seat::Torso => self.torso.as_mut(), _ => self.limbs[s.hook()?].as_mut() }
    }
    /// Everything it has on, and what socket each is in.
    pub fn all(&self) -> impl Iterator<Item = (Seat, &Limb)> {
        Seat::ALL.into_iter().filter_map(|s| self.limb(s).map(|l| (s, l)))
    }
    pub fn has(&self, s: Seat) -> bool {
        self.limb(s).is_some()
    }
    pub fn owned(&self) -> bool {
        self.owner != 0 || self.firm.is_some()
    }
    /// Which sockets this body has at all, taken or not.
    pub fn socket(&self, s: Seat) -> bool {
        match s {
            Seat::Head | Seat::Torso => true,
            _ if s.arm() => self.torso.is_some(),
            _ => self.torso.is_some_and(|t| t.model().gear.legs()),
        }
    }
    /// Is anything not there that this body has a place for?
    pub fn lacks(&self) -> impl Iterator<Item = Seat> + '_ {
        Seat::ALL.into_iter().filter(|s| self.socket(*s) && !self.has(*s) && (!s.arm() || self.torso.is_none_or(|t| t.model().arms)))
    }
    pub fn whole(&self) -> bool {
        self.lacks().next().is_none()
    }

    /// Would that go in there?
    pub fn would(&self, l: &Lump, socket: Seat) -> Result<(), Wont> {
        if socket == Seat::Head || !l.limb.seat.goes(socket) {
            return Err(if l.limb.soul != 0 { Wont::Somebody } else { Wont::Wrong });
        }
        if l.limb.broken() {
            return Err(Wont::Broken);
        }
        if self.press.is_some() {
            return Err(Wont::Pressed);
        }
        if socket != Seat::Torso {
            let Some(t) = &self.torso else { return Err(Wont::NoTorso) };
            if socket.leg() && !t.model().gear.legs() {
                return Err(Wont::NoHips);
            }
        }
        if self.has(socket) { Err(Wont::Taken) } else { Ok(()) }
    }
    /// The first place it would go, the right one before the other side.
    pub fn place_for(&self, l: &Lump) -> Result<Seat, Wont> {
        let own = self.would(l, l.limb.seat);
        if own.is_ok() {
            return Ok(l.limb.seat);
        }
        Seat::ALL.into_iter().find(|s| *s != l.limb.seat && self.would(l, *s).is_ok()).ok_or(own.expect_err("just looked"))
    }
    /// Put something on it. What was fitted to a torso comes with the torso.
    pub fn fit(&mut self, l: Lump, socket: Seat) -> Result<(), Wont> {
        self.would(&l, socket)?;
        // how much like itself it is, to begin with
        let kin = |o: &Limb, me: Id| if o.first == me && me != 0 { 0.75 } else if o.model == self.head.model && o.class == self.head.class { 0.5 } else if o.class == self.head.class { 0.28 } else { 0.0 };
        let me = self.head.soul;
        match socket {
            Seat::Torso => {
                let legs = l.limb.model().gear.legs();
                self.own[0] = kin(&l.limb, me);
                let on = l.on;
                for (i, o) in on.iter().enumerate() {
                    self.own[1 + i] = o.as_ref().map_or(0.0, |o| kin(o, me));
                }
                self.torso = Some(l.limb);
                self.limbs = on;
                if !legs {
                    (self.limbs[2], self.limbs[3]) = (None, None);
                }
            }
            _ => {
                let i = socket.hook().expect("neither head nor torso");
                self.own[1 + i] = kin(&l.limb, me);
                self.limbs[i] = Some(l.limb);
            }
        }
        Ok(())
    }
    /// It is cut out of the block it is in. Whatever was pressed together with the head is a body once more, to look at: every part of it has been through a press, and hardly any of it will
    /// ever move again before somebody has had it on a bench. False, if it is not in one.
    pub fn cut_out(&mut self) -> bool {
        let Some(q) = self.press.take() else { return false };
        if let Some(x) = q.with.filter(|x| x.limb.seat == Seat::Torso) {
            let flat = |l: Limb| Limb { grade: (l.grade > 2 && l.seed % 3 == 0) as u8, wear: 88, ..l };
            self.torso = Some(flat(x.limb));
            self.limbs = x.on.map(|l| l.map(flat));
            // (it knows them again, more or less)
            self.own = [0.4; 5];
        }
        true
    }
    /// Take something off it. It comes away a grade worse; what it came off does not. A torso takes with it whatever is
    /// fitted to it, and none of that has been out of its own socket.
    pub fn take(&mut self, s: Seat) -> Option<Lump> {
        let mut out = match s {
            Seat::Head => return None,
            Seat::Torso => {
                let l = Lump { limb: self.torso.take()?, on: std::mem::take(&mut self.limbs) };
                self.own = [0.0; 5];
                l
            }
            _ => {
                let i = s.hook()?;
                self.own[1 + i] = 0.0;
                Lump::from(self.limbs[i].take()?)
            }
        };
        out.limb.taken_off();
        Some(out)
    }
    /// Write down what has been done.
    pub fn remember(&mut self, p: Past) {
        self.past.push(p);
        if self.past.len() > 24 {
            // (the first thing it remembers it never forgets)
            self.past.remove(1);
        }
    }

    // ---------------------------------------------------------------- what it can do
    pub fn gear(&self) -> Gear {
        self.torso.map_or(Gear::None, |t| t.model().gear)
    }
    pub fn go(&self) -> Go {
        let has = |s: Seat| self.limb(s).is_some_and(|l| l.grade > 0);
        let (arms, legs) = (has(Seat::ArmL) as u8 + has(Seat::ArmR) as u8, has(Seat::LegL) as u8 + has(Seat::LegR) as u8);
        match self.gear() {
            Gear::None => Go::Not,
            Gear::Legs => match (legs, arms) { (2, _) => Go::Walk, (1, _) => Go::Hop, (_, 1..) => Go::Drag, _ => Go::Not },
            Gear::Paws => match (legs, arms) { (2, 2) => Go::Trot, (0, 0) => Go::Not, _ => Go::Drag },
            _ => if self.torso.is_some_and(|t| t.grade > 0) { Go::Roll } else { Go::Not },
        }
    }
    /// Can it go anywhere by itself, in any way?
    pub fn moves(&self) -> bool {
        self.on && self.berth == Berth::Free && self.go() != Go::Not
    }
    /// Only a head, or a head and a trunk: something to be carried.
    pub fn portable(&self) -> bool {
        // (what one cannot lift one can still drag along by the collar; but nobody shifts the trunk of a crane)
        self.go() == Go::Not && self.mass() < 110.0
    }
    pub fn mass(&self) -> f32 {
        self.all().map(|(_, l)| l.mass()).sum::<f32>() + self.press.as_ref().and_then(|p| p.with).map_or(0.0, |l| l.mass())
    }
    /// Metres, from the soles to the crown, as it stands or lies.
    pub fn tall(&self) -> f32 {
        form::tall(self)
    }
    pub fn worth(&self) -> f32 {
        self.all().map(|(_, l)| l.worth()).sum()
    }
    /// How well the whole of it is, 0..1. The head counts for most.
    pub fn health(&self) -> f32 {
        let (mut v, mut n) = (self.head.sound() * 3.0, 3.0);
        for s in &Seat::ALL[1..] {
            if self.socket(*s) && (!s.arm() || self.torso.is_none_or(|t| t.model().arms)) {
                let w = if *s == Seat::Torso { 2.0 } else { 1.0 };
                v += self.limb(*s).map_or(0.0, |l| l.sound()) * w;
                n += w;
            }
        }
        v / n
    }
    pub fn able(&self) -> Able {
        let of = |s: Seat| self.limb(s).filter(|l| l.grade > 0);
        let go = self.go();
        // a leg is as good as its grade, and a pair is as good as the worse of them
        let legs: Vec<&Limb> = [Seat::LegL, Seat::LegR].into_iter().filter_map(of).collect();
        let worst = legs.iter().map(|l| 0.45 + 0.6 * l.sound()).fold(1.05f32, f32::min);
        let stride = legs.iter().map(|l| l.model().build.tall / 170.0).fold(9.0f32, f32::min).min(1.45);
        let speed = match go {
            Go::Walk => worst * stride.powf(0.6) * legs.iter().map(|l| l.model().can.speed).fold(9.0, f32::min).min(1.6),
            Go::Hop => 0.42 * worst,
            Go::Drag => 0.20,
            Go::Roll | Go::Trot => self.torso.map_or(0.0, |t| t.model().can.speed * (0.5 + 0.5 * t.sound())),
            Go::Not => 0.0,
        };
        let arms: Vec<&Limb> = [Seat::ArmL, Seat::ArmR].into_iter().filter_map(of).collect();
        let best = |f: &dyn Fn(&Limb) -> f32| arms.iter().map(|l| f(l)).fold(0.0f32, f32::max);
        let sum = |f: &dyn Fn(&Limb) -> f32| arms.iter().map(|l| f(l)).sum::<f32>();
        let lift = sum(&|l| 0.5 * l.model().can.lift * (0.35 + 0.65 * l.sound())).min(self.torso.map_or(0.0, |t| t.model().can.lift * 1.6));
        let guard = self.torso.map_or(0.0, |t| t.model().can.guard * t.sound());
        let h = &self.head;
        let sense = 0.35 + 0.65 * h.sound();
        Able {
            speed,
            lift,
            deft: best(&|l| l.model().can.deft * (0.3 + 0.7 * l.sound())) * if arms.len() < 2 { 0.62 } else { 1.0 },
            hands: arms.len() as u8,
            hit: best(&|l| l.model().can.hit * (0.4 + 0.6 * l.sound())),
            guard,
            sight: sense * h.model().can.sight,
            hearing: sense * h.model().can.hearing,
            stairs: matches!(go, Go::Walk | Go::Hop | Go::Trot | Go::Drag) || self.gear() == Gear::Tracks,
            ladders: go == Go::Walk && arms.len() == 2,
        }
    }

    // ---------------------------------------------------------------- what it is like
    /// What is wrong with the picture, for whoever is in the middle of it.
    pub fn odd(&self) -> Odd {
        let mine = self.head;
        let mut o = Odd::default();
        let (mut n, mut gone) = (0.0f32, 0.0f32);
        for s in &Seat::ALL[1..] {
            let w = if *s == Seat::Torso { 1.6 } else { 1.0 };
            match self.limb(*s) {
                Some(l) => {
                    n += w;
                    let i = *s as usize - 1;
                    o.strange += w * (1.0 - self.own[i].clamp(0.0, 1.0));
                    o.ruin = o.ruin.max(1.0 - l.sound() / 0.8);
                    let gap = (l.model().price - mine.model().price) / mine.model().price.max(1.0);
                    o.beneath = o.beneath.max(if gap < 0.0 { -gap } else { 0.35 * gap.min(1.0) });
                    // (a left arm in the right shoulder)
                    if l.seat != *s {
                        o.strange += w * 0.5;
                    }
                }
                None if self.socket(*s) && (!s.arm() || self.torso.is_none_or(|t| t.model().arms)) => gone += w,
                None => {}
            }
        }
        o.strange = (o.strange / n.max(1.0)).min(1.0);
        o.missing = (gone / 5.6).min(1.0);
        if self.torso.is_none() {
            o.missing = 1.0;
        }
        let m = |a: Seat| self.limb(a).map_or(0.0, |l| l.mass());
        let (l, r) = (m(Seat::ArmL) + 0.4 * m(Seat::LegL), m(Seat::ArmR) + 0.4 * m(Seat::LegR));
        o.lopsided = ((l - r).abs() / (l + r).max(1.0)).min(1.0);
        o
    }
    /// How strongly it has to do what it is there for. A governor can be worn, and a head can be stubborn.
    pub fn compelled(&self, consc: f32, agree: f32) -> f32 {
        let class = [1.0, 0.82, 0.74, 0.95, 1.0][self.class() as usize];
        (self.govern * class * (0.55 + 0.35 * consc + 0.25 * agree)).clamp(0.0, 1.0)
    }
    /// Changes when the body has to be built again.
    pub fn key(&self) -> u64 {
        let k = Seat::ALL.into_iter().fold(self.on as u64, |k, s| splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
        self.press.as_ref().map_or(k, |q| splitmix(k ^ (q.press.seed as u64) << 20 ^ (q.press.edge as u64) << 8 ^ q.press.how as u64 ^ (q.out as u64) << 6 ^ q.with.map_or(0, |l| l.key())))
    }
    /// Its body in one line: "a Clementine head on a Yellowback body, one arm missing".
    pub fn describe(&self) -> String {
        let h = self.head.model();
        let Some(t) = &self.torso else { return format!("only a {} head, {}", h.name, self.head.grade_name()) };
        let mut s = if t.same_make(&self.head) { format!("a {} {}", self.head.grade_name(), h.name) } else { format!("a {} head on a {} body", h.name, t.model().name) };
        let odd: Vec<String> = Seat::LIMBS.into_iter().filter_map(|q| self.limb(q).filter(|l| !l.same_make(t) || l.seat != q).map(|l| format!("a {} {}", l.model().name, if l.seat == q { q.name().to_string() } else { format!("{} where the {} should be", l.seat.name(), q.name()) }))).collect();
        if !odd.is_empty() {
            s += &format!(", with {}", list(&odd));
        }
        let gone: Vec<String> = self.lacks().map(|q| format!("no {}", q.name())).collect();
        if !gone.is_empty() {
            s += &format!(", {}", list(&gone));
        }
        if let Some(w) = t.stamped() {
            s += &format!(", with {w} stamped across the breast");
        }
        s
    }
}

/// "one, two and three".
pub fn list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., z] => format!("{} and {z}", a.join(", ")),
    }
}

/// Firmware for a new one of a class: two images from the works' own stock.
pub fn founder(class: Class, r: &mut Rng) -> Genome {
    // (each trade has its own shelves, and what is on them has drifted)
    let pop = Population { seed: 0xD401D ^ (class as u64) << 8, drift: 0.22, bias: match class {
        Class::Basic => vec![("PARLOUR", 1, 0.5), ("ATTIC", 1, 0.5), ("SERVO", 1, 1.9), ("GOVERNOR", 0, 0.7)],
        Class::Fembot => vec![("LAST", 1, 1.5), ("GIMBAL", 1, 1.5), ("HARE", 1, 0.85)],
        Class::Nandroid => vec![("HARE", 1, 1.35), ("GHOST", 1, 1.25), ("KEEPSAKE", 1, 1.4), ("NURSERY", 1, 1.4)],
        Class::Labor => vec![("HARE", 1, 0.55), ("SERVO", 1, 1.5), ("GIMBAL", 0, 1.5)],
        Class::Misc => vec![("SERVO", 1, 1.6), ("GOVERNOR", 0, 1.5)],
    } };
    Genome::founder(&DROID, &pop, false, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(c: Class, r: &mut Rng) -> Droid {
        let mut d = Droid::new(c, r.below(book::models(c).len()) as u8, r);
        d.head.soul = 77;
        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) {
            l.first = 77;
        }
        d
    }

    /// The arm loses a grade and the torso does not; the torso loses one and the head does not, and what is on the torso,
    /// which never left its socket, does not either.
    #[test]
    fn the_side_away_from_the_head_pays() {
        let mut r = Rng::new(1);
        let mut d = one(Class::Nandroid, &mut r);
        let arm = d.take(Seat::ArmL).unwrap();
        assert_eq!((arm.limb.grade, d.torso.unwrap().grade, d.head.grade), (4, 5, 5));
        d.fit(arm, Seat::ArmL).unwrap();
        let body = d.take(Seat::Torso).unwrap();
        assert_eq!((body.limb.grade, d.head.grade), (4, 5));
        assert_eq!(body.on.map(|l| l.unwrap().grade), [4, 5, 5, 5]);
        assert!(d.torso.is_none() && d.limbs.iter().all(|l| l.is_none()) && d.go() == Go::Not);
        d.fit(body, Seat::Torso).unwrap();
        assert!(d.whole() && d.go() == Go::Walk);
        assert!(d.take(Seat::Head).is_none(), "one does not take somebody off themselves");
    }

    /// Five times off and it is broken, and goes on nothing until a works has mended it.
    #[test]
    fn a_broken_part_fits_nobody() {
        let mut r = Rng::new(2);
        let (mut a, mut b) = (one(Class::Fembot, &mut r), one(Class::Labor, &mut r));
        b.take(Seat::LegR);
        let mut leg = a.take(Seat::LegR).unwrap();
        for n in (0..4).rev() {
            a.fit(leg, Seat::LegR).unwrap();
            leg = a.take(Seat::LegR).unwrap();
            assert_eq!(leg.limb.grade, n);
        }
        assert_eq!(a.fit(leg, Seat::LegR), Err(Wont::Broken));
        assert_eq!(b.fit(leg, Seat::LegR), Err(Wont::Broken));
        let (cost, hours) = leg.limb.mending(1);
        assert!(cost > 0.0 && hours > 0.0 && leg.limb.mending(5).0 > cost);
        leg.limb.mend(1);
        assert!(b.fit(leg, Seat::LegR).is_ok() && leg.limb.mended == 1);
    }

    /// Any part goes on any body, across every class; an arm goes in at either shoulder and is still the arm it is.
    #[test]
    fn everything_fits_everything() {
        let mut r = Rng::new(3);
        for a in Class::ALL {
            for b in Class::ALL {
                let (mut x, mut y) = (one(a, &mut r), one(b, &mut r));
                for s in Seat::LIMBS {
                    let Some(l) = x.take(s) else { continue };
                    y.take(s);
                    match y.fit(l, s) {
                        Ok(()) => assert!(y.limb(s).unwrap().same_make(&x.head)),
                        Err(e) => assert!(e == Wont::NoHips && s.leg() && !y.gear().legs(), "{a:?} {s:?} on {b:?}: {e:?}"),
                    }
                }
                // and a head on any body
                let mut h = one(a, &mut r);
                h.take(Seat::Torso);
                let mut body = one(b, &mut r).take(Seat::Torso).unwrap();
                // (it was somebody else's)
                body.limb.first = 78;
                body.on.iter_mut().flatten().for_each(|l| l.first = 78);
                h.fit(body, Seat::Torso).unwrap();
                assert!(h.class() == a && h.go() != Go::Not, "{a:?} on {b:?}");
                assert!(a == b && h.odd().strange < 0.8 || h.odd().strange > 0.6, "it knows whose body that is");
            }
        }
        let mut d = one(Class::Nandroid, &mut r);
        let (l, _) = (d.take(Seat::ArmL).unwrap(), d.take(Seat::ArmR));
        assert_eq!(d.place_for(&l), Ok(Seat::ArmL));
        d.fit(l, Seat::ArmR).unwrap();
        assert!(d.limb(Seat::ArmR).unwrap().seat == Seat::ArmL && d.describe().contains("where the right arm should be"), "{}", d.describe());
        assert_eq!(d.would(&l, Seat::LegL), Err(Wont::Wrong));
    }

    #[test]
    fn a_body_gets_about_on_what_it_has() {
        let mut r = Rng::new(4);
        let mut d = one(Class::Basic, &mut r);
        assert_eq!(d.go(), Go::Walk);
        let quick = d.able().speed;
        d.take(Seat::LegL);
        assert!(d.go() == Go::Hop && d.able().speed < quick);
        d.take(Seat::LegR);
        assert_eq!(d.go(), Go::Drag);
        d.take(Seat::ArmL);
        assert_eq!(d.go(), Go::Drag);
        d.take(Seat::ArmR);
        assert!(d.go() == Go::Not && d.portable() && d.able().hands == 0);
        d.take(Seat::Torso);
        assert!(d.go() == Go::Not && d.portable() && d.odd().missing == 1.0);
    }

    #[test]
    fn fine_work_wears_sooner() {
        let blow = |c: Class| { let mut l = Limb::new(c, 0, Seat::ArmR, 5); l.wear_by(130.0); l.grade as f32 - l.wear as f32 / 100.0 };
        assert!(blow(Class::Nandroid) < blow(Class::Fembot) && blow(Class::Fembot) < blow(Class::Labor));
        let mut l = Limb::new(Class::Nandroid, 0, Seat::ArmR, 5);
        for _ in 0..40 {
            l.wear_by(60.0);
        }
        assert!(l.grade == 0 && l.wear == 0 && l.sound() == 0.0);
    }

    #[test]
    fn they_are_written_down_and_read() {
        let mut r = Rng::new(6);
        let mut d = one(Class::Misc, &mut r);
        d.remember(Past { when: 5.0, what: Change::Woken, seat: None, limb: None, by: 3 });
        let j = serde_json::to_string(&d).unwrap();
        assert_eq!(serde_json::from_str::<Droid>(&j).unwrap(), d);
        let l = Lump::from(d.head);
        assert!(!serde_json::to_string(&l).unwrap().contains("\"on\""));
        assert_eq!(serde_json::from_str::<Lump>(&serde_json::to_string(&l).unwrap()).unwrap(), l);
    }
}
