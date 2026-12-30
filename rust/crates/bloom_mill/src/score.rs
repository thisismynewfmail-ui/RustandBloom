//! What a machine does with somebody, from the first twitch to the last: a score, as for music.
//!
//! A [`Score`] is written once, when a job begins, out of a seed, what was asked for, and who is in the machine. From then on it is only
//! read: [`Score::pose`] says how everything stands at any moment of it, forwards or backwards, so all that has to be kept is the seed and how
//! far it has got. No two are alike, for whoever writes one throws dice for the order, the tools, the tempo and what goes wrong.
//!
//! It has voices: parts that slide and turn ([`Score::go`]), wheels that spin up and down ([`Score::spin`]), arms that go about their business
//! (a [`Hand`] keeps its own time), somebody who is held ([`Score::seat`], [`Score::pin`]), things that are passed from one place to
//! another ([`Score::take`], [`Score::give`]); what flies, drips and glows ([`Score::fx`]); and cues ([`Cue`]): the moments at which something
//! is heard, or really done to somebody by the game.

use crate::body::{Ask, Bend, Body, Crush, Feeling, Gait, Goes, Held, Mask, Part, HANGS, J};
use crate::dice::{stir, Dice};
use crate::kit::Id;
use crate::peel::Plate;
use crate::rig::{Frame, Heeds, Pose, Reach, Rests, Rig, Spot, Way};
use glam::{Quat, Vec3};

/// The heart of the works beats every so many seconds. Hydraulics, hammers and jaws keep time with it, and nobody has to tell them.
pub const BEAT: f32 = 1.1;

/// How something gets from where it was to where it is to be.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Ease {
    Line,
    /// Begins and ends gently: anything well made and heavy.
    #[default]
    Soft,
    /// Slowly at first, and arrives at full speed.
    In,
    /// At once, and comes gently to rest.
    Out,
    /// Fast, a little too far, and back: a servo.
    Snap,
    /// Falls on it, and jumps back a finger's breadth: a ram, a stamp.
    Hit,
    /// Creeps up, stops short to look, and goes the rest: an insect.
    Stalk,
    /// Steadily, as oil under pressure pushes; only the ends are round.
    Oil,
    /// In so many jerks: a ratchet, or something that is stuck.
    Notch(u8),
    /// As a thing falls.
    Drop,
    /// It gives up half way: stops there from so many hundredths of its time to so many, and is then driven through the rest by something stronger.
    Driven(u8, u8),
    /// From the one side to the other, as a pendulum goes: slowest at both ends, and nothing pushes it.
    Sway,
}
impl Ease {
    pub fn at(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        let soft = |x: f32| x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
        match self {
            Ease::Line => x,
            Ease::Soft => soft(x),
            Ease::In => x.powf(2.3),
            Ease::Out => 1.0 - (1.0 - x).powf(2.3),
            Ease::Snap => { let u = x.powf(1.45); 1.0 - (1.0 - u).powf(3.4) + (x * std::f32::consts::PI * 2.0).sin() * 0.10 * (1.0 - x) * x * x * 4.0 }
            Ease::Hit => if x < 0.80 { (x / 0.80).powi(3) } else { 1.0 - ((x - 0.80) / 0.20 * std::f32::consts::PI).sin() * 0.05 },
            Ease::Stalk => if x < 0.42 { soft(x / 0.42) * 0.58 } else if x < 0.62 { 0.58 + ((x - 0.42) / 0.20 * std::f32::consts::TAU).sin() * 0.012 } else { 0.58 + soft((x - 0.62) / 0.38) * 0.42 },
            Ease::Oil => { let r = 0.12; let v = 1.0 / (1.0 - r); if x < r { v * x * x / (2.0 * r) } else if x > 1.0 - r { 1.0 - v * (1.0 - x) * (1.0 - x) / (2.0 * r) } else { v * (x - r * 0.5) } }
            Ease::Notch(n) => { let n = n.max(1) as f32; let i = (x * n).floor().min(n - 1.0); let u = x * n - i; (i + soft((u / 0.45).min(1.0))) / n }
            Ease::Drop => x * x,
            Ease::Sway => 0.5 - 0.5 * (x * std::f32::consts::PI).cos(),
            Ease::Driven(a, b) => { let (a, b) = (a.clamp(5, 80) as f32 / 100.0, b.clamp(6, 95) as f32 / 100.0); if x < a { soft(x / a) * 0.5 } else if x < b { 0.5 } else { 0.5 + 0.5 * Ease::Hit.at((x - b) / (1.0 - b)) } }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Key<T> {
    pub t: f32,
    pub v: T,
    /// how it gets here from the one before
    pub e: Ease,
}
/// Numbers that change with time.
#[derive(Clone, Debug, Default)]
pub struct Track(pub Vec<Key<f32>>);
impl Track {
    pub fn at(&self, t: f32) -> f32 {
        let k = self.0.partition_point(|k| k.t <= t);
        if k == 0 { return self.0.first().map(|k| k.v).unwrap_or(0.0); }
        let a = &self.0[k - 1];
        match self.0.get(k) {
            Some(b) => a.v + (b.v - a.v) * b.e.at((t - a.t) / (b.t - a.t).max(1e-4)),
            None => a.v,
        }
    }
    /// What it has as its last word before `t`.
    fn last(&self, t: f32) -> f32 {
        self.at(t)
    }
    /// From `t0` on it goes to `v`, and is there `long` later.
    pub fn go(&mut self, t0: f32, long: f32, v: f32, e: Ease) {
        if self.0.is_empty() {
            self.0.push(Key { t: 0.0, v: 0.0, e: Ease::Line });
        }
        let was = self.last(t0);
        // (whoever begins anew before the last has ended takes over from there)
        self.0.retain(|k| k.t < t0);
        self.0.push(Key { t: t0, v: was, e: Ease::Line });
        self.0.push(Key { t: t0 + long.max(1e-3), v, e });
    }
    /// The sum of it up to a moment, if it goes in straight lines: how far a wheel has turned that turns so fast.
    pub fn sum(&self, t: f32) -> f32 {
        let mut s = 0.0;
        for w in self.0.windows(2) {
            if t <= w[0].t { return s; }
            let d = (w[1].t - w[0].t).max(1e-4);
            let u = ((t - w[0].t) / d).min(1.0);
            s += d * (w[0].v * u + (w[1].v - w[0].v) * u * u * 0.5);
        }
        if let Some(k) = self.0.last() { if t > k.t { s += (t - k.t) * k.v; } }
        s
    }
}

/// Along or about which axis of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dof { X, Y, Z, /** degrees about x */ RX, RY, RZ, /** all of it larger or smaller, from 0: as it is */ Size, /** 0 cold .. 1 white hot */ Heat, /** longer or shorter along its own y, from 0: a bellows, a column of oil */ Long, /** thicker or thinner across it, from 0: what is wound up */ Wide }

/// What flies about, drips, burns or glows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Fx {
    /// a grinder's tail of sparks
    Sparks,
    /// a weld: blue-white, and drops that jump
    Arc,
    /// drops of running metal, that bounce and go dark
    Slag,
    Steam, Smoke, Fire, Embers,
    /// thin oil, in drops; and a burst of it
    Oil, Gush,
    /// what an android runs on that is not oil: pale, and it steams in the cold
    Coolant,
    /// chips and crumbs of shell and iron
    Shards, Dust,
    /// a pour: a stream of metal from here downward
    Pour,
    Water,
    /// small lightning between two places on it
    Crackle,
}
pub const FX: usize = Fx::Crackle as usize + 1;

/// Something that goes on for a while at some place.
#[derive(Clone, Copy, Debug)]
pub struct Emit {
    pub t: f32,
    pub long: f32,
    pub what: Fx,
    pub at: Spot,
    pub way: Vec3,
    /// 1 as much as one would think
    pub much: f32,
}

/// A sound that goes on for a while: a motor, a belt, a saw in something. `loud` and `pitch` at its beginning and at its end.
#[derive(Clone, Copy, Debug)]
pub struct Hum {
    pub t: f32,
    pub long: f32,
    pub name: &'static str,
    pub at: Spot,
    pub loud: [f32; 2],
    pub pitch: [f32; 2],
}

/// What is really done, by the game, at that moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    /// a part comes off them, and is the n-th thing from now on
    Off(Part, u8),
    /// their pockets, bag, hat and coat: a share of it all goes
    Strip(f32),
    /// the shell comes off a part: it is bare from now on
    Peel(Part),
    /// the part is as it should be, up to a grade
    Mend(Part, u8),
    /// shut down; and switched on
    Quiet, Wake,
    /// something is burnt out of their memory, a share of it
    Wipe(f32),
    /// a number stamped on them
    Stamp,
    /// a share of their charge, their oil, their wiring
    Drain(f32), Bleed(f32), Unwind(f32),
    /// so much of the pressing, the tearing, the melting is done; at 1 it is over
    Crush(f32), Shred(f32), Melt(f32),
    /// the copy opens its eyes: from now on there are two
    Copy,
    /// from here on there is somebody in the copy, asleep and empty; and one memory has gone over, or has been cut out on the way
    Begin, Bead(u8), Cut(u8),
    /// the thing has been fastened where it belongs
    Fit(u8),
    /// the thing leaves by that way out
    Out(u8, u8),
    /// they leave by that way out
    Pass(u8),
    /// the frame they came in leaves by that way out, empty
    Frame(u8),
    /// soil off, all of them; and all of them a grade better, or it looks so
    Clean, Better,
    /// they stay here, in the place the game has given them (`Job::place`, at `Job::at`)
    Keep,
    /// asked: they may say something
    Ask,
    /// money comes out, a ticket, a door opens: whatever this machine is there for
    Serve(u8),
    /// something has gone wrong with what is being made, and for good; the machine says what the numbers mean
    Wrong(u8),
    /// a part is drawn apart from them on its wires, and is the n-th thing from now on, but it is still theirs: it feels and does what they want, and can be put back
    /// ([`Deed::Fit`]) or taken for good ([`Deed::Off`], the same number). It bends as if it were on; all of it stands where the thing does
    Loose(Part, u8),
    /// the n-th of the things they had about them (`Job::things`) is not theirs any more: from now on it is wherever the score has it. 255: whatever there is left of them, all at once
    Take(u8),
}
/// Who may say something at that moment, and about what: the game finds the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice { Victim, Staff, Head, Watcher, /** whoever is being made out of the one who is in it */ Second, /** whoever has signed for the one who is in it, and has come, and stands there */ Owner }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Sound(&'static str, Spot, f32, f32),
    Deed(Deed),
    Say(Voice, &'static str),
    /// the floor shakes: how much
    Jolt(f32),
    /// it hurts, or is about to: how much, for whoever is in it
    Hurt(f32),
    Dread(f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub t: f32,
    pub what: What,
}

/// An arm with a time of its own: whatever it is told to do begins when it has done the last.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub arm: usize,
    pub t: f32,
}

#[derive(Clone, Debug, Default)]
struct ArmPart {
    tip: Vec<(Key<Spot>, Vec3)>,
    way: Vec<Key<Way>>,
    roll: Track,
    open: Track,
    /// so many seconds until it has left what its habit had it do; 0: as long as they all take
    leaves: f32,
}
#[derive(Clone, Debug)]
struct Shake {
    arm: usize,
    t: f32,
    long: f32,
    much: f32,
    rate: f32,
}
#[derive(Clone, Copy, Debug)]
struct Lay {
    at: Spot,
    turn: Quat,
    arc: Vec3,
}
#[derive(Clone, Debug, Default)]
struct ThingPart {
    keys: Vec<Key<Lay>>,
    size: Track,
}
/// A part that minds where something is ([`Heeds`]).
#[derive(Clone, Debug)]
struct HeedPart {
    bone: Id,
    turns: f32,
    leans: f32,
    to: Vec<Key<Spot>>,
    much: Track,
}
/// What a chain or a hose is told.
#[derive(Clone, Debug, Default)]
struct CordPart {
    long: Option<Track>,
    live: Vec<(f32, f32, f32)>,
    /// from when, how long, how high, and does it come back the other way?
    waves: Vec<(f32, f32, f32, bool)>,
}
/// What a chamber does with whoever is in it.
#[derive(Clone, Debug)]
struct CrushPart {
    t: f32,
    room: Vec<Key<(Spot, Quat)>>,
    from: Vec3,
    walls: [Track; 3],
    fill: Track,
    /// how high the nip is, and how much wider it stands for every metre above it
    nip: Option<(Track, f32)>,
    heat: Track,
    line: Track,
    through: bool,
    torn: f32,
}
#[derive(Clone, Debug, Default)]
struct HoldPart {
    seat: Vec<Key<(Spot, Quat)>>,
    pins: Vec<(J, Vec<Key<(Spot, f32)>>)>,
    fight: Track,
    fold: Track,
    sees: Vec<Key<Option<Spot>>>,
    crush: Option<CrushPart>,
    /// only a head: `seat` is the end of its neck
    neck: bool,
    /// from then on there is a trunk under it again, and `seat` is the bottom of their spine
    whole: Option<f32>,
    /// a block: `seat` is its middle
    block: f32,
    /// nobody: a casting of the first of them, of such parts, and how hot it is
    iron: Option<(u8, Track)>,
    mask: MaskPart,
    fist: [Vec<(f32, f32, Option<f32>)>; 2],
    numb: Vec<(f32, Part, bool)>,
    floor: Vec<(f32, Option<Spot>)>,
    /// their arms, joint by joint
    bent: [BentPart; 2],
    palm: [Vec<(f32, f32, Option<Vec3>)>; 2],
    sits: Track,
    elbows: Track,
    /// where their head is that is not on them any more, from the first of these on; and up to when
    apart: Vec<Key<Lay>>,
    joined: f32,
    goes: Option<Box<GoPart>>,
    has: Vec<(f32, u8)>,
    /// what is wanted of them, and from when on so much play there is in what has their wrists and ankles
    asks: Vec<(f32, Ask)>,
    play: Vec<(f32, [f32; 4])>,
}
/// How an arm is bent: elbow, wrist, fingers, thumb, each by itself, and each only from its first word on.
#[derive(Clone, Debug, Default)]
struct BentPart([Vec<(f32, f32, Option<f32>, Ease)>; 4]);
impl BentPart {
    fn at(&self, t: f32) -> Bend {
        std::array::from_fn(|j| {
            let v = &self.0[j];
            let k = v.partition_point(|q| q.0 <= t);
            let (t0, long, to, e) = *v.get(k.checked_sub(1)?)?;
            // (it sets out from where it had got to; and the first time from how such a hand hangs)
            let was = if k > 1 { let (a, l, v1, e1) = v[k - 2]; let from = if k > 2 { v[k - 3].2 } else { None }.unwrap_or(HANGS[j]); v1.map(|b| from + (b - from) * e1.at((t0 - a) / l.max(1e-3))) } else { None }.unwrap_or(HANGS[j]);
            let u = (t - t0) / long.max(1e-3);
            match to { Some(b) => Some(was + (b - was) * e.at(u)), None if u < 1.0 => Some(was + (HANGS[j] - was) * e.at(u)), None => None }
        })
    }
    fn sorted(&mut self) {
        for v in &mut self.0 { v.sort_by(|a, b| a.0.total_cmp(&b.0)); }
    }
}
/// Somebody who goes by themselves.
#[derive(Clone, Debug)]
struct GoPart {
    gait: Gait,
    tall: f32,
    at: Vec<Key<Lay>>,
    speed: Track,
    sits: Track,
    falls: Track,
    until: f32,
    /// how many strides they have made by then, every tenth of a second (put in order by [`Score::done`])
    strides: Vec<f32>,
}
impl GoPart {
    const STEP: f32 = 0.1;
    fn strides_at(&self, t: f32) -> f32 {
        let x = (t - self.at[0].t).max(0.0) / Self::STEP;
        let i = x.floor() as usize;
        match (self.strides.get(i), self.strides.get(i + 1)) { (Some(a), Some(b)) => a + (b - a) * (x - i as f32), _ => self.strides.last().copied().unwrap_or(0.0) }
    }
}
/// How much of a limb a thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Share {
    #[default]
    All,
    /// from the joint in the middle on: forearm and hand
    Lower,
    /// as far as that joint
    Upper,
    /// a hand's breadth over the wrist, and the hand
    Hand,
}
/// Whose arm is meant: one that is on somebody (which of those in it; 0 their left, 1 their right), or was until the machine took it; or one that lay there by itself from the beginning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb { On(u8, usize), Thing(u8) }
/// What is done to a face, thread by thread; each has hold of it only from its first word on, and until it is told to let go.
#[derive(Clone, Debug, Default)]
struct MaskPart {
    lids: [Vec<(f32, f32, Option<f32>)>; 2],
    smile: Vec<(f32, f32, Option<f32>)>,
    power: Vec<(f32, f32, Option<f32>)>,
    lips: Vec<(f32, f32, Option<f32>)>,
    gaze: Vec<(f32, Option<Spot>)>,
    show: Vec<(f32, f32, Feeling, f32)>,
    like: Vec<(f32, Option<u8>)>,
    through: Vec<(f32, f32, Option<f32>)>,
}
/// Where such a thread is: from what it had before to what it was told last, so many seconds long.
fn thread(v: &[(f32, f32, Option<f32>)], t: f32) -> Option<f32> {
    let k = v.partition_point(|q| q.0 <= t);
    let (t0, long, to) = *v.get(k.checked_sub(1)?)?;
    let was = if k > 1 { v[k - 2].2 } else { None };
    let u = ((t - t0) / long.max(1e-3)).clamp(0.0, 1.0);
    match (was, to) { (Some(a), Some(b)) => Some(a + (b - a) * u), (None, Some(b)) => Some(b), (Some(a), None) if u < 1.0 => Some(a), _ => None }
}

#[derive(Clone, Debug)]
pub struct Score {
    /// how long it takes, in seconds
    pub long: f32,
    pub dice: Dice,
    bones: Vec<(Id, Dof, Track)>,
    /// parts and lamps that do nothing but what is written here, as long as it lasts
    alone: Vec<(Id, f32, f32)>,
    lone: Vec<(usize, f32, f32)>,
    spins: Vec<(Id, Vec3, Track)>,
    lamps: Vec<(usize, Track)>,
    heeds: Vec<HeedPart>,
    arms: Vec<ArmPart>,
    shakes: Vec<Shake>,
    rides: Vec<(Id, Vec<Key<Lay>>)>,
    cords: Vec<(usize, CordPart)>,
    things: Vec<ThingPart>,
    loose: Vec<(u8, Part)>,
    /// arms that lay there by themselves, and how they are bent; things that are only some of a limb; and which of the things is what is being made
    bends: Vec<(u8, BentPart)>,
    shares: Vec<(u8, Share)>,
    rests: Vec<(u8, u8)>,
    /// things that are a plate of whoever is in it
    plates: Vec<(u8, Plate)>,
    pub work: Option<u8>,
    holds: Vec<HoldPart>,
    pub fx: Vec<Emit>,
    pub hums: Vec<Hum>,
    pub cues: Vec<Cue>,
}

impl Score {
    pub fn new(rig: &Rig, seed: u64) -> Score {
        let mut s = Score { long: 0.0, dice: Dice::new(seed), bones: vec![], alone: vec![], lone: vec![], spins: vec![], lamps: vec![], heeds: vec![], arms: vec![ArmPart::default(); rig.arms.len()], shakes: vec![], rides: vec![], cords: vec![], things: vec![], loose: vec![], bends: vec![], shares: vec![], rests: vec![], plates: vec![], work: None, holds: vec![], fx: vec![], hums: vec![], cues: vec![] };
        for (p, a) in s.arms.iter_mut().zip(&rig.arms) {
            let on = rig.bones[a.foot as usize].on;
            let x = rig.bones[a.foot as usize].rest;
            p.tip.push((Key { t: 0.0, v: Spot::On(on, x.transform_point3(a.home.0)), e: Ease::Line }, Vec3::ZERO));
            p.way.push(Key { t: 0.0, v: Way::With(on, x.transform_vector3(a.home.1)), e: Ease::Line });
            p.open.0.push(Key { t: 0.0, v: 0.4, e: Ease::Line });
        }
        s
    }
    fn until(&mut self, t: f32) {
        self.long = self.long.max(t);
    }
    /// It is not over before then.
    pub fn end(&mut self, t: f32) {
        self.until(t);
    }

    // ------------------------------------------------------------- parts

    /// A part goes somewhere: along or about one of its axes, from `t` on, and is there `long` later. Says when that is.
    pub fn go(&mut self, b: Id, d: Dof, t: f32, long: f32, to: f32, e: Ease) -> f32 {
        let i = self.bones.iter().position(|q| q.0 == b && q.1 == d).unwrap_or_else(|| { self.bones.push((b, d, Track::default())); self.bones.len() - 1 });
        self.bones[i].2.go(t, long, to, e);
        self.until(t + long);
        t + long
    }
    /// A part stands otherwise than it was made, from the first moment on.
    pub fn set(&mut self, b: Id, d: Dof, to: f32) {
        match self.bones.iter_mut().find(|q| q.0 == b && q.1 == d) {
            Some(q) => if let Some(k) = q.2.0.first_mut() { k.v = to },
            None => self.bones.push((b, d, Track(vec![Key { t: 0.0, v: to, e: Ease::Line }]))),
        }
    }
    /// From here to the end this part does nothing but what is written for it: what the machine does with it by itself fades out as the score begins, and in again as it
    /// ends. For whatever has a pose of its own that depends on how things are (lit or not, somebody in it or nobody), and would otherwise be moved twice.
    pub fn mine(&mut self, b: Id) {
        self.over_from(b, 0.0, 0.22);
    }
    /// The same from `t` on: within `long` it goes over from wherever the machine has it by itself to where it is written to be. (So a thing can be taken up from however it stood,
    /// though nobody here knows how that was.) Whoever says it twice is held to the first.
    pub fn over_from(&mut self, b: Id, t: f32, long: f32) {
        if !self.alone.iter().any(|a| a.0 == b) { self.alone.push((b, t, long.max(0.02))); }
    }
    /// The same for a lamp.
    pub fn mine_lamp(&mut self, i: usize) {
        self.lamp_from(i, 0.0, 0.22);
    }
    pub fn lamp_from(&mut self, i: usize, t: f32, long: f32) {
        if !self.lone.iter().any(|a| a.0 == i) { self.lone.push((i, t, long.max(0.02))); }
    }
    /// How far it would be along or about that axis at that moment.
    pub fn now(&self, b: Id, d: Dof, t: f32) -> f32 {
        self.bones.iter().find(|q| q.0 == b && q.1 == d).map(|q| q.2.at(t)).unwrap_or(0.0)
    }
    /// A wheel comes up to so many turns a second, or down to them, `long` seconds from `t` on.
    pub fn spin(&mut self, b: Id, axis: Vec3, t: f32, long: f32, turns: f32) -> f32 {
        let i = self.spins.iter().position(|q| q.0 == b).unwrap_or_else(|| { self.spins.push((b, axis, Track::default())); self.spins.len() - 1 });
        self.spins[i].2.go(t, long, turns, Ease::Line);
        self.until(t + long);
        t + long
    }
    /// A lamp of the machine (as it was made, the first is 0) burns so brightly from then on.
    pub fn lamp(&mut self, i: usize, t: f32, long: f32, to: f32) {
        let k = self.lamps.iter().position(|q| q.0 == i).unwrap_or_else(|| { self.lamps.push((i, Track(vec![Key { t: 0.0, v: 1.0, e: Ease::Line }]))); self.lamps.len() - 1 });
        self.lamps[k].1.go(t, long, to, Ease::Line);
    }

    /// From `t` on a part minds where that is, and does so fully `long` later: it turns there about its own upright axis, `turns` degrees at most, and leans out by `leans` when it
    /// is straight before it. `None`: it minds nothing any more. The part may be moved otherwise as well.
    pub fn heeds(&mut self, b: Id, t: f32, long: f32, to: Option<Spot>, turns: f32, leans: f32) {
        let i = self.heeds.iter().position(|h| h.bone == b && h.turns == turns && h.leans == leans).unwrap_or_else(|| { self.heeds.push(HeedPart { bone: b, turns, leans, to: vec![], much: Track::default() }); self.heeds.len() - 1 });
        let h = &mut self.heeds[i];
        if let Some(at) = to {
            if let Some(v) = h.to.last().map(|k| k.v) { h.to.push(Key { t, v, e: Ease::Line }); }
            h.to.push(Key { t: t + if h.to.is_empty() { 0.0 } else { long.max(0.01) }, v: at, e: Ease::Soft });
        }
        h.much.go(t, long, if to.is_some() { 1.0 } else { 0.0 }, Ease::Soft);
        self.until(t + long);
    }

    /// A part leaves its joint and goes wherever it is told from then on: to a place on somebody, on a thing, on another part. Whatever is on it goes along. Until it is
    /// told for the first time it is where it was made; what it rides on has to be made before it. Says when it is there.
    #[allow(clippy::too_many_arguments)]
    pub fn rides(&mut self, rig: &Rig, b: Id, t: f32, long: f32, at: Spot, turn: Quat, e: Ease, arc: [f32; 3]) -> f32 {
        let i = self.rides.iter().position(|r| r.0 == b).unwrap_or_else(|| {
            let q = &rig.bones[b as usize];
            let (_, turn, at) = q.rest.to_scale_rotation_translation();
            self.rides.push((b, vec![Key { t: 0.0, v: Lay { at: Spot::On(q.on, at), turn, arc: Vec3::ZERO }, e: Ease::Line }]));
            self.rides.len() - 1
        });
        let k = &mut self.rides[i].1;
        if t <= 0.0 && long <= 0.0 && k.len() == 1 { k[0].v = Lay { at, turn, arc: Vec3::ZERO }; return 0.0; }
        let l = *k.last().expect("it is somewhere");
        let t = t.max(l.t);
        k.push(Key { t, v: Lay { arc: Vec3::ZERO, ..l.v }, e: Ease::Line });
        k.push(Key { t: t + long.max(0.01), v: Lay { at, turn, arc: arc.into() }, e });
        self.until(t + long);
        t + long
    }
    /// Where it was told to be last, if it was told anything: a place, and how it is turned there.
    pub fn rode_to(&self, b: Id) -> Option<(Spot, Quat)> {
        self.rides.iter().find(|r| r.0 == b).and_then(|r| r.1.last()).map(|k| (k.v.at, k.v.turn))
    }
    /// Back to its joint, as it was made.
    pub fn returns(&mut self, rig: &Rig, b: Id, t: f32, long: f32, e: Ease, arc: [f32; 3]) -> f32 {
        let q = &rig.bones[b as usize];
        let (_, turn, at) = q.rest.to_scale_rotation_translation();
        self.rides(rig, b, t, long, Spot::On(q.on, at), turn, e, arc)
    }
    /// A part is not there, or is there again.
    pub fn shown(&mut self, b: Id, t: f32, long: f32, yes: bool) {
        let v = if yes { 0.0 } else { -1.0 };
        if t <= 0.0 && long <= 0.0 { self.set(b, Dof::Size, v) } else { self.go(b, Dof::Size, t, long.max(0.01), v, Ease::Soft); }
    }

    // ------------------------------------------------------------- chains and hoses

    fn cord(&mut self, c: usize) -> &mut CordPart {
        let i = self.cords.iter().position(|q| q.0 == c).unwrap_or_else(|| { self.cords.push((c, CordPart::default())); self.cords.len() - 1 });
        &mut self.cords[i].1
    }
    /// The drum at the first end of a chain ([`Rig::cord`]) turns until so many metres of it are out; 0: until it is tight, and tight from then on, wherever its other end goes.
    #[allow(clippy::too_many_arguments)]
    pub fn pays(&mut self, rig: &Rig, c: usize, t: f32, long: f32, metres: f32, e: Ease) -> f32 {
        let all = match &rig.joins[c] { crate::rig::Join::Cord(c) => c.long, _ => 0.0 };
        let k = self.cord(c).long.get_or_insert_with(|| Track(vec![Key { t: 0.0, v: all, e: Ease::Line }]));
        if t <= 0.0 && long <= 0.0 { k.0[0].v = metres; return 0.0; }
        k.go(t, long, metres, e);
        self.until(t + long);
        t + long
    }
    /// It rattles, so far.
    pub fn rattles(&mut self, c: usize, t: f32, long: f32, metres: f32) {
        self.cord(c).live.push((t, long, metres));
    }
    /// It is flicked: a wave runs along it, from its first end to the other, or back.
    pub fn whips(&mut self, c: usize, t: f32, long: f32, high: f32, back: bool) -> f32 {
        self.cord(c).waves.push((t, long, high, back));
        self.until(t + long);
        t + long
    }

    // ------------------------------------------------------------- arms

    pub fn hand(&self, arm: usize) -> Hand {
        Hand { arm, t: 0.0 }
    }
    pub fn hand_at(&self, arm: usize, t: f32) -> Hand {
        Hand { arm, t }
    }
    /// Where it has been told to be last: for whoever wants it to come back there.
    pub fn told(&self, h: &Hand) -> Spot {
        self.arms[h.arm].tip.last().map_or(Spot::At(Vec3::ZERO), |k| k.0.v)
    }
    /// It goes there with its tool.
    pub fn to(&mut self, h: &mut Hand, at: Spot, long: f32, e: Ease) {
        self.over(h, at, long, e, [0.0; 3]);
    }
    /// The same, swinging out by so much on the way.
    pub fn over(&mut self, h: &mut Hand, at: Spot, long: f32, e: Ease, arc: [f32; 3]) {
        let long = long.max(0.02);
        let p = &mut self.arms[h.arm].tip;
        // (it stays where it is until it sets out)
        let (v, _) = p.last().map(|k| (k.0.v, k.1)).expect("every arm is somewhere");
        if p.last().is_some_and(|k| h.t > k.0.t + 1e-4) {
            p.push((Key { t: h.t, v, e: Ease::Line }, Vec3::ZERO));
        }
        p.push((Key { t: h.t + long, v: at, e }, arc.into()));
        h.t += long;
        self.until(h.t);
    }
    pub fn wait(&mut self, h: &mut Hand, long: f32) {
        h.t += long.max(0.0);
        self.until(h.t);
    }
    /// It points another way from now on; this goes on beside whatever it does next.
    pub fn point(&mut self, h: &Hand, w: Way, long: f32) {
        let p = &mut self.arms[h.arm].way;
        let v = p.last().expect("every arm points somewhere").v;
        let t = h.t.max(p.last().map(|k| k.t).unwrap_or(0.0));
        p.push(Key { t, v, e: Ease::Line });
        p.push(Key { t: t + long.max(0.02), v: w, e: Ease::Soft });
    }
    /// It turns its tool about the way it points, to so many degrees.
    pub fn roll(&mut self, h: &Hand, deg: f32, long: f32, e: Ease) {
        self.arms[h.arm].roll.go(h.t, long, deg, e);
    }
    /// Its fingers: 0 shut, 1 open.
    pub fn open(&mut self, h: &Hand, v: f32, long: f32, e: Ease) {
        self.arms[h.arm].open.go(h.t, long, v, e);
    }
    /// It trembles, kicks, saws: so far, so many times a second, from now on for a while.
    pub fn shake(&mut self, h: &Hand, long: f32, much: f32, rate: f32) {
        self.shakes.push(Shake { arm: h.arm, t: h.t, long, much, rate });
    }
    /// How far round it holds its tool since it was told so last.
    pub fn rolled_to(&self, arm: usize) -> f32 {
        self.arms[arm].roll.0.last().map_or(0.0, |k| k.v)
    }
    /// Everybody waits for the slowest.
    pub fn meet(&mut self, h: &mut [&mut Hand]) -> f32 {
        let t = h.iter().map(|h| h.t).fold(0.0, f32::max);
        h.iter_mut().for_each(|h| h.t = t);
        t
    }
    /// Where it is when this begins, and where [`Score::home`] takes it: a place on a part that the machine moves by itself, so that the hand is where the habit has left it.
    pub fn rests(&mut self, arm: usize, at: Spot, way: Way) {
        let a = &mut self.arms[arm];
        a.tip[0].0.v = at;
        a.way[0].v = way;
    }
    /// So long an arm takes, as this begins, to leave whatever its habit had it do (.55 s if nothing is said): for one that has to be somewhere at once.
    pub fn leaves(&mut self, arm: usize, secs: f32) {
        self.arms[arm].leaves = secs.max(0.01);
    }
    /// And how far round it holds its tool then.
    pub fn rolled(&mut self, arm: usize, deg: f32) {
        self.arms[arm].roll = Track(vec![Key { t: 0.0, v: deg, e: Ease::Line }]);
    }
    /// Back to where it hangs when it has nothing to do.
    pub fn home(&mut self, h: &mut Hand, long: f32) {
        let (at, way) = (self.arms[h.arm].tip[0].0.v, self.arms[h.arm].way[0].v);
        self.point(h, way, long);
        self.roll(h, 0.0, long, Ease::Soft);
        self.to(h, at, long, Ease::Soft);
    }

    // ------------------------------------------------------------- things that are passed on

    /// Something loose that lies somewhere when it begins (or is on somebody still, and comes off later). Says which it is.
    pub fn thing(&mut self, at: Spot, turn: Quat) -> u8 {
        self.things.push(ThingPart { keys: vec![Key { t: 0.0, v: Lay { at, turn, arc: Vec3::ZERO }, e: Ease::Line }], size: Track(vec![Key { t: 0.0, v: 1.0, e: Ease::Line }]) });
        self.things.len() as u8 - 1
    }
    /// A limb, a trunk or a head that lies there already when it begins (`at`: where its root joint is). If it is fastened to whoever is in it (`Deed::Fit`), it is
    /// theirs from then on. A head is somebody, and looks about.
    pub fn limb(&mut self, p: Part, at: Spot, turn: Quat) -> u8 {
        let i = self.thing(at, turn);
        self.loose.push((i, p));
        i
    }
    pub fn things(&self) -> usize {
        self.things.len()
    }
    /// What is being made here lies there as it begins: the game knows what it is and draws it as far as it has got (and as far as the next [`Deed::Serve`] takes it). It lies as a limb does:
    /// the joint its first part was on by is at that place, and the part goes from there along -y of it. Says which thing it is.
    pub fn making(&mut self, at: Spot, turn: Quat) -> u8 {
        let i = self.thing(at, turn);
        self.work = Some(i);
        i
    }
    /// Only so much of the limb is that thing. (Then its place is that of the joint where it begins: the elbow for [`Share::Lower`], the wrist for [`Share::Hand`].)
    pub fn share(&mut self, i: u8, s: Share) {
        self.shares.push((i, s));
    }
    /// That thing is what is left of the limb another was cut from: it comes into the world when the other does.
    pub fn rest_of(&mut self, i: u8, of: u8) {
        self.rests.push((i, of));
        self.share(i, Share::Upper);
    }
    /// A plate of whoever is in it: on them, where it always was, until it is peeled off ([`Score::peels`]), and from then on a thing like another. Its place is that of its middle, its outside looks
    /// to -z of it ([`Plate::stands`]). `tall`: how tall they are. Says which thing it is.
    pub fn plate(&mut self, p: Plate, tall: f32) -> u8 {
        let x = p.stands(tall);
        let i = self.thing(Spot::Limb(p.joint(), x.translation.into()), p.turn());
        self.plates.push((i, p));
        i
    }
    /// Which plate that thing is, if it is one.
    pub fn plate_of(&self, i: u8) -> Option<Plate> {
        self.plates.iter().find(|q| q.0 == i).map(|q| q.1)
    }
    /// It comes away from them: the shell of that part is the n-th thing from this second on, and what was under it is bare.
    pub fn peels(&mut self, t: f32, i: u8) {
        if let Some(p) = self.plate_of(i) { self.deed(t, Deed::Peel(p.of())); }
    }
    /// The plates that have come off them by then.
    pub fn peeled(&self, t: f32) -> Vec<Plate> {
        self.plates.iter().map(|q| q.1).filter(|p| self.cues.iter().any(|c| c.t <= t && c.what == What::Deed(Deed::Peel(p.of())))).collect()
    }
    pub fn share_of(&self, i: u8) -> Share {
        self.shares.iter().find(|q| q.0 == i).map_or(Share::All, |q| q.1)
    }

    // ------------------------------------------------------------- arms that are bent, joint by joint

    /// One joint of an arm (`body::ELBOW`, `WRIST`, `FINGERS`, `THUMB`) goes to so many degrees and stays there, whatever becomes of the arm: when it comes off, and when the score is over
    /// ([`Score::pose_left`]). `None`: it is left to whoever's it is. (An elbow bends as it must while the wrist is held.)
    #[allow(clippy::too_many_arguments)]
    pub fn bends(&mut self, whose: Limb, joint: usize, t: f32, long: f32, deg: Option<f32>, e: Ease) -> f32 {
        let part = match whose {
            Limb::On(who, side) => { let Some(h) = self.holds.get_mut(who as usize) else { return t + long }; &mut h.bent[side] }
            Limb::Thing(i) => { let k = self.bends.iter().position(|b| b.0 == i).unwrap_or_else(|| { self.bends.push((i, BentPart::default())); self.bends.len() - 1 }); &mut self.bends[k].1 }
        };
        part.0[joint].push((t, long, deg, e));
        self.until(t + long);
        t + long
    }
    /// A hand shuts, or opens: all four fingers and the thumb after them.
    pub fn shuts(&mut self, whose: Limb, t: f32, long: f32, fingers: f32, thumb: f32, e: Ease) -> f32 {
        self.bends(whose, crate::body::FINGERS, t, long * 0.85, Some(fingers), e);
        self.bends(whose, crate::body::THUMB, t + long * 0.25, long * 0.75, Some(thumb), e)
    }
    /// How an arm is bent just then, as far as anybody has said so.
    pub fn bent(&self, whose: Limb, t: f32) -> Bend {
        match whose {
            Limb::On(who, side) => self.holds.get(who as usize).map_or([None; 4], |h| h.bent[side].at(t)),
            Limb::Thing(i) => self.bends.iter().find(|b| b.0 == i).map_or([None; 4], |b| b.1.at(t)),
        }
    }
    /// Which arm the n-th thing is, if it is one: whoever's it was until it came off, and otherwise its own.
    pub fn limb_of(&self, i: u8) -> Option<Limb> {
        if let Some(r) = self.rests.iter().find(|r| r.0 == i) { return self.limb_of(r.1); }
        if let Some(l) = self.loose.iter().find(|l| l.0 == i) { return l.1.arm().then_some(Limb::Thing(i)); }
        self.cues.iter().find_map(|c| match c.what { What::Deed(Deed::Off(p, k) | Deed::Loose(p, k)) if k == i && p.arm() => Some(Limb::On(0, (p == Part::ArmR) as usize)), _ => None })
    }
    /// How their two arms are bent when all of it is over, in whole degrees: what the game writes down of a hand that holds on to something for good. Theirs, or those that lay there.
    pub fn pose_left(&self) -> [[i16; 4]; 2] {
        let mut out = [[0i16; 4]; 2];
        for (side, o) in out.iter_mut().enumerate() {
            let own = self.bent(Limb::On(0, side), self.long);
            let part = [Part::ArmL, Part::ArmR][side];
            let lay = self.loose.iter().find(|l| l.1 == part).map_or([None; 4], |l| self.bent(Limb::Thing(l.0), self.long));
            for j in 0..4 { o[j] = own[j].or(lay[j]).unwrap_or(0.0).round() as i16; }
        }
        out
    }
    /// It is not there, or not all of it: 0 .. 1 of its size.
    pub fn size(&mut self, i: u8, t: f32, long: f32, to: f32, e: Ease) {
        self.things[i as usize].size.go(t, long, to, e);
    }
    /// The arm has hold of it: from now on it is where the tool is, `grip` from the wrist down along the tool.
    pub fn take(&mut self, rig: &Rig, h: &mut Hand, i: u8, turn: Quat) {
        let a = &rig.arms[h.arm];
        self.lay(i, h.t, 0.18, Spot::On(a.tool, Vec3::NEG_Y * a.l3), turn, Ease::Soft, [0.0; 3]);
        // (it cannot be told to go to what it is holding: it is told to be where that was)
        if let Some((k, _)) = self.arms[h.arm].tip.last_mut() {
            if let Spot::Thing(j, o) = k.v {
                if j == i {
                    let t = k.t;
                    k.v = Spot::Was(j, o);
                    let _ = t;
                }
            }
        }
        h.t += 0.18;
    }
    /// The same, but the thing keeps the place and the turn it has to the tool. `lies` is how it stands, measured from the tool (`phrases::tool_at(..).inverse() * thing`). It is not
    /// drawn up to the grip, as with [`Score::take`]: a limb that was taken hold of by its middle is held by its middle.
    pub fn takes_as_it_is(&mut self, rig: &Rig, h: &mut Hand, i: u8, lies: glam::Affine3A) {
        let (_, q, at) = lies.to_scale_rotation_translation();
        self.lay(i, h.t, 0.10, Spot::On(rig.arms[h.arm].tool, at), q, Ease::Soft, [0.0; 3]);
        if let Some((k, _)) = self.arms[h.arm].tip.last_mut() {
            if let Spot::Thing(j, o) = k.v { if j == i { k.v = Spot::Was(j, o); } }
        }
        h.t += 0.10;
    }
    /// It lets go of it: from now on it lies there.
    pub fn give(&mut self, h: &mut Hand, i: u8, at: Spot, turn: Quat) {
        self.lay(i, h.t, 0.14, at, turn, Ease::Out, [0.0; 3]);
        h.t += 0.14;
        self.until(h.t);
    }
    /// It goes from where it is to another place by itself: slides, rolls, is carried by a belt.
    #[allow(clippy::too_many_arguments)]
    pub fn lay(&mut self, i: u8, t: f32, long: f32, at: Spot, turn: Quat, e: Ease, arc: [f32; 3]) -> f32 {
        let k = &mut self.things[i as usize].keys;
        let v = k.last().expect("it is somewhere").v;
        let t = t.max(k.last().map(|k| k.t).unwrap_or(0.0));
        k.push(Key { t, v: Lay { arc: Vec3::ZERO, ..v }, e: Ease::Line });
        k.push(Key { t: t + long.max(0.01), v: Lay { at, turn, arc: arc.into() }, e });
        self.until(t + long);
        t + long
    }
    /// It falls there, and jumps once or twice.
    pub fn drop(&mut self, i: u8, t: f32, at: Spot, turn: Quat, high: f32) -> f32 {
        let fall = (2.0 * high.max(0.05) / 9.81).sqrt();
        let t = self.lay(i, t, fall, at, turn, Ease::Drop, [0.0; 3]);
        let up = high * 0.10;
        let two = 2.0 * (2.0 * up / 9.81).sqrt();
        let q = Quat::from_rotation_z(self.dice.range(-0.12, 0.12)) * turn;
        let t = self.lay(i, t, two, at, q, Ease::Line, [0.0, up, 0.0]);
        self.lay(i, t, two * 0.4, at, turn, Ease::Line, [0.0, up * 0.16, 0.0])
    }

    // ------------------------------------------------------------- whoever is in it

    /// Whoever is in it as the so-manieth. Of nobody nothing can be said: a machine may tell the same with a place that is empty.
    fn of(&mut self, who: u8) -> Option<&mut HoldPart> {
        self.holds.get_mut(who as usize)
    }
    /// Somebody is in it: where their seat is and which way they face. The first is 0.
    pub fn seat(&mut self, who: u8, t: f32, long: f32, at: Spot, turn: Quat, e: Ease) -> f32 {
        while self.holds.len() <= who as usize {
            self.holds.push(HoldPart::default());
        }
        let k = &mut self.holds[who as usize].seat;
        if let Some(v) = k.last().map(|k| (k.v, k.t)) {
            k.push(Key { t: t.max(v.1), v: v.0, e: Ease::Line });
            k.push(Key { t: t.max(v.1) + long.max(0.01), v: (at, turn), e });
        } else {
            k.push(Key { t: 0.0, v: (at, turn), e });
        }
        self.until(t + long);
        t + long
    }
    /// The same for somebody of whom there is only a head: where the end of their neck is.
    pub fn perch(&mut self, who: u8, t: f32, long: f32, at: Spot, turn: Quat, e: Ease) -> f32 {
        let t = self.seat(who, t, long, at, turn, e);
        self.holds[who as usize].neck = true;
        t
    }
    /// Whoever was only a head ([`Score::perch`]) has a trunk under them from then on, and [`Score::seat`] is the bottom of their spine again: for whoever is put together.
    pub fn whole(&mut self, who: u8, t: f32) {
        if let Some(h) = self.of(who) { h.whole = Some(t); }
    }
    /// They were pressed long ago: a block, half as wide as that. From now on `seat` means its middle, and their face looks out in front of it.
    pub fn block(&mut self, who: u8, half: f32) {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        self.holds[who as usize].block = half;
    }
    fn mask(&mut self, who: u8) -> &mut MaskPart {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        &mut self.holds[who as usize].mask
    }
    /// A hook has a lid (0 their left, 1 their right) and opens or shuts it, 0 .. 1.2; `None` lets go of it.
    pub fn lid(&mut self, who: u8, eye: usize, t: f32, long: f32, to: Option<f32>) {
        self.mask(who).lids[eye].push((t, long, to));
        self.until(t + long);
    }
    /// Wires draw the corners of the mouth up or down, -1 .. 1.
    pub fn smile(&mut self, who: u8, t: f32, long: f32, to: Option<f32>) {
        self.mask(who).smile.push((t, long, to));
        self.until(t + long);
    }
    /// What burns behind the eyes: 1 as always, 2 white, 0 out.
    pub fn power(&mut self, who: u8, t: f32, long: f32, to: Option<f32>) {
        self.mask(who).power.push((t, long, to));
        self.until(t + long);
    }
    /// The lips move with something that somebody else says, 0 .. 1.
    pub fn lips(&mut self, who: u8, t: f32, long: f32, to: Option<f32>) {
        self.mask(who).lips.push((t, long, to));
        self.until(t + long);
    }
    /// The eyes are turned there, whether they like it or not.
    pub fn eyes(&mut self, who: u8, t: f32, at: Option<Spot>) {
        self.mask(who).gaze.push((t, at));
    }
    /// From then on their eyes and lids do whatever those of somebody else in it do, or are their own again.
    pub fn mirrors(&mut self, who: u8, t: f32, whom: Option<u8>) {
        self.mask(who).like.push((t, whom));
    }
    /// A lamp is held behind the skull, and one sees what is in it, 0 .. 1; `None`: it is taken away.
    pub fn through(&mut self, who: u8, t: f32, long: f32, to: Option<f32>) {
        self.mask(who).through.push((t, long, to));
        self.until(t + long);
    }
    /// A feeling is put on the face by current, for so long.
    pub fn shows(&mut self, who: u8, t: f32, long: f32, what: Feeling, much: f32) {
        self.mask(who).show.push((t, long, what, much));
        self.until(t + long);
    }
    /// A hand of theirs shuts, 0 .. 1 a fist, or is left to them again: 0 their left, 1 their right.
    pub fn fist(&mut self, who: u8, side: usize, t: f32, long: f32, to: Option<f32>) {
        if let Some(h) = self.of(who) { h.fist[side].push((t, long, to)); }
        self.until(t + long);
    }
    /// From then on nothing in that part hears them any more: it hangs. Or it does again.
    pub fn numbs(&mut self, who: u8, p: Part, t: f32, gone: bool) {
        if let Some(h) = self.of(who) { h.numb.push((t, p, gone)); }
    }
    /// From then on they have a floor under their feet, so high as that place is: a foot that is pinned close to it stands on it, flat. `None`: there is nothing under them
    /// any more, and their feet hang.
    pub fn floor(&mut self, who: u8, t: f32, at: Option<Spot>) {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        self.holds[who as usize].floor.push((t, at));
    }
    /// One of their joints is held fast there, from `t` on, or let go (`firm` 0).
    #[allow(clippy::too_many_arguments)]
    pub fn pin(&mut self, who: u8, j: J, t: f32, long: f32, at: Spot, firm: f32, e: Ease) -> f32 {
        self.until(t + long);
        let Some(h) = self.of(who) else { return t + long };
        let p = &mut h.pins;
        let i = p.iter().position(|q| q.0 == j).unwrap_or_else(|| { p.push((j, vec![])); p.len() - 1 });
        let k = &mut p[i].1;
        let was = k.last().map(|k| (k.v, k.t));
        match was {
            Some((v, w)) => { k.push(Key { t: t.max(w), v, e: Ease::Line }); k.push(Key { t: t.max(w) + long.max(0.01), v: (at, firm), e }); }
            None => { k.push(Key { t: 0.0, v: (at, if t <= 0.0 { firm } else { 0.0 }), e: Ease::Line }); if t > 0.0 { k.push(Key { t, v: (at, 0.0), e: Ease::Line }); k.push(Key { t: t + long.max(0.01), v: (at, firm), e }); } }
        }
        t + long
    }
    /// Where one of their joints was told to be last, if it was ever held.
    pub fn pinned(&self, who: u8, j: J) -> Option<Spot> {
        self.holds.get(who as usize)?.pins.iter().find(|p| p.0 == j)?.1.last().map(|k| k.v.0)
    }
    /// An arm has them by a joint that is held already: from now on the joint goes with the tool.
    pub fn seize(&mut self, rig: &Rig, h: &mut Hand, who: u8, j: J) {
        let a = &rig.arms[h.arm];
        let was = self.pinned(who, j);
        // (as with things: it is told to be where that was held, not where it is)
        if let (Some(w), Some((k, _))) = (was, self.arms[h.arm].tip.last_mut()) {
            k.v = w;
        }
        self.pin(who, j, h.t, 0.15, Spot::On(a.tool, Vec3::NEG_Y * a.l3), 1.0, Ease::Soft);
        h.t += 0.15;
    }
    // ------------------------------------------------------------- somebody in two halves

    /// From `t` on they are in two halves: their head is there, by the end of its neck, and is theirs, and looks out from there; and what is left of them stays where it is held, and does what the
    /// head wants, as far as it is not numb. Said again it goes from there to another place. With `t` and `long` nought: that is how they are when it begins.
    #[allow(clippy::too_many_arguments)]
    pub fn parted(&mut self, who: u8, t: f32, long: f32, at: Spot, turn: Quat, e: Ease, arc: [f32; 3]) -> f32 {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        let h = &mut self.holds[who as usize];
        if h.joined == 0.0 { h.joined = f32::MAX; }
        let k = &mut h.apart;
        match k.last().copied() {
            Some(l) => { let t = t.max(l.t); k.push(Key { t, v: Lay { arc: Vec3::ZERO, ..l.v }, e: Ease::Line }); k.push(Key { t: t + long.max(0.01), v: Lay { at, turn, arc: arc.into() }, e }); }
            None => k.push(Key { t, v: Lay { at, turn, arc: Vec3::ZERO }, e: Ease::Line }),
        }
        self.until(t + long);
        t + long
    }
    /// From then on the head is on them again: on somebody, that is, and no longer by itself.
    pub fn joins(&mut self, who: u8, t: f32) {
        if let Some(h) = self.of(who) { h.joined = t; }
    }
    /// From then on there is so much of them (`Part::bit`), whatever the job says: of a body, for example, that has no head yet, and then has one.
    pub fn consists(&mut self, who: u8, t: f32, has: u8) {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        self.holds[who as usize].has.push((t, has));
    }
    /// The palm of a hand of theirs is turned that way (0 their left, 1 their right), as far as a forearm can be turned; or left to them.
    pub fn palm(&mut self, who: u8, side: usize, t: f32, long: f32, way: Option<Vec3>) {
        if let Some(h) = self.of(who) { h.palm[side].push((t, long, way)); }
        self.until(t + long);
    }
    /// They come to sit, 0 .. 1: their thighs lie level before them, and their skirt over their knees.
    pub fn sits(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) {
        if let Some(h) = self.of(who) {
            if t <= 0.0 && long <= 0.0 { h.sits = Track(vec![Key { t: 0.0, v: to, e: Ease::Line }]); } else { h.sits.go(t, long, to, e); }
        }
        self.until(t + long);
    }

    /// Their elbows go up, and out, or down again: how far ([`Held::elbows`]).
    pub fn elbows(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) {
        if let Some(h) = self.of(who) { h.elbows.go(t, long, to, e); }
        self.until(t + long);
    }

    // ------------------------------------------------------------- somebody who goes by themselves

    /// Whoever is the so-manieth in it stands there on their own feet from `t` on, and goes by the gait they have ([`Score::paces`]): `at` is the ground between their feet, `turn` which way they
    /// look (0: along -z). Said again they are carried there, standing.
    #[allow(clippy::too_many_arguments)]
    pub fn goes(&mut self, who: u8, t: f32, long: f32, gait: Gait, tall: f32, at: Spot, turn: Quat, e: Ease) -> f32 {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        let h = &mut self.holds[who as usize];
        let v = Lay { at, turn, arc: Vec3::ZERO };
        match &mut h.goes {
            Some(g) => { let l = *g.at.last().expect("they stand somewhere"); let t = t.max(l.t); g.at.push(Key { t, v: l.v, e: Ease::Line }); g.at.push(Key { t: t + long.max(0.01), v, e }); }
            None => h.goes = Some(Box::new(GoPart { gait, tall, at: vec![Key { t, v, e: Ease::Line }], speed: Track::default(), sits: Track::default(), falls: Track::default(), until: f32::MAX, strides: vec![] })),
        }
        self.until(t + long);
        t + long
    }
    /// The ground comes towards them so fast from then on, metres a second, and they go with it.
    pub fn paces(&mut self, who: u8, t: f32, long: f32, speed: f32) -> f32 {
        if let Some(g) = self.of(who).and_then(|h| h.goes.as_mut()) { g.speed.go(t, long, speed, Ease::Soft); }
        self.until(t + long);
        t + long
    }
    /// They sit down (1), or get up again (0).
    pub fn sits_down(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) -> f32 {
        if let Some(g) = self.of(who).and_then(|h| h.goes.as_mut()) { g.sits.go(t, long, to, e); }
        self.until(t + long);
        t + long
    }
    /// They fall over to one side (-1 their left, 1 their right), or get up again (0).
    pub fn falls(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) -> f32 {
        if let Some(g) = self.of(who).and_then(|h| h.goes.as_mut()) { g.falls.go(t, long, to, e); }
        self.until(t + long);
        t + long
    }
    /// Something has hold of them again from then on ([`Score::seat`], [`Score::pin`]).
    pub fn seized_again(&mut self, who: u8, t: f32) {
        if let Some(g) = self.of(who).and_then(|h| h.goes.as_mut()) { g.until = t; }
    }
    /// How many metres they have gone by then: for whatever turns under them.
    pub fn gone(&self, who: u8, t: f32) -> f32 {
        self.holds.get(who as usize).and_then(|h| h.goes.as_ref()).map_or(0.0, |g| g.speed.sum(t))
    }

    /// How much they fight it, 0..1, from then on.
    pub fn fight(&mut self, who: u8, t: f32, long: f32, to: f32) {
        if let Some(h) = self.of(who) { h.fight.go(t, long, to, Ease::Soft); }
    }
    /// Something is wanted of them at that moment, once: a nod, a hand held out, what only this one does ([`Ask`]). Whoever it is does it in a way of their own.
    pub fn asks(&mut self, who: u8, t: f32, what: Ask) {
        if let Some(h) = self.of(who) { h.asks.push((t, what)); }
    }
    /// From then on there is so much play in what has hold of their wrists, left and right, and of their ankles, metres: a cuff on a chain, and no clamp.
    pub fn gives(&mut self, who: u8, t: f32, play: [f32; 4]) {
        if let Some(h) = self.of(who) { h.play.push((t, play)); }
    }
    /// How far they are folded up, 0..1, from then on: what a press does with whoever is in it.
    pub fn fold(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) {
        if let Some(h) = self.of(who) { h.fold.go(t, long, to, e); }
    }
    /// From `t` on somebody is in a chamber whose middle is there, `half` as wide, high and deep each way. Its walls are moved by [`Score::wall`]; put the
    /// same numbers into the parts that are seen.
    pub fn chamber(&mut self, who: u8, t: f32, room: Spot, turn: Quat, half: [f32; 3]) {
        let still = |v: f32| Track(vec![Key { t: 0.0, v, e: Ease::Line }]);
        if let Some(h) = self.of(who) { h.crush = Some(CrushPart { t, room: vec![Key { t: 0.0, v: (room, turn), e: Ease::Line }], from: half.into(), walls: half.map(still), fill: still(0.0), nip: None, heat: still(0.0), line: still(-9.0), through: false, torn: 0.0 }); }
    }
    /// Whoever has been pressed is moved, block and all: the room they were pressed in goes there, and they with it.
    pub fn moves_room(&mut self, who: u8, t: f32, long: f32, to: Spot, turn: Quat, e: Ease) -> f32 {
        self.until(t + long);
        let Some(h) = self.of(who) else { return t + long };
        if let (Some(c), Some(seat)) = (&mut h.crush, h.seat.last().map(|k| k.v)) {
            let was = c.room.last().expect("it is somewhere").v;
            let at = t.max(c.room.last().map(|k| k.t).unwrap_or(0.0));
            c.room.push(Key { t: at, v: was, e: Ease::Line });
            c.room.push(Key { t: at + long.max(0.01), v: (to, turn), e });
            // (their seat keeps its place in it)
            if let (Spot::At(a), Spot::At(b), Spot::At(s)) = (was.0, to, seat.0) {
                let q = turn * was.1.inverse();
                h.seat.push(Key { t: at, v: seat, e: Ease::Line });
                h.seat.push(Key { t: at + long.max(0.01), v: (Spot::At(b + q * (s - a)), q * seat.1), e });
            }
        }
        t + long
    }
    /// Two walls of the chamber (0 left and right, 1 above and below, 2 before and behind) close to so far from its middle.
    pub fn wall(&mut self, who: u8, axis: usize, t: f32, long: f32, half: f32, e: Ease) -> f32 {
        if let Some(c) = self.of(who).and_then(|h| h.crush.as_mut()) { c.walls[axis].go(t, long, half, e); }
        self.until(t + long);
        t + long
    }
    /// Whatever is in it is driven into the corners, 0..1: the last of the stroke.
    pub fn drives(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) {
        if let Some(c) = self.of(who).and_then(|h| h.crush.as_mut()) { c.fill.go(t, long, to, e); }
        self.until(t + long);
    }
    /// The walls are jaws or rolls: at the height `nip` of the chamber they are as near as [`Score::wall`] says, and stand open above it by so much for every metre.
    pub fn jaws(&mut self, who: u8, nip: f32, slope: f32) {
        if let Some(c) = self.of(who).and_then(|h| h.crush.as_mut()) { c.nip = Some((Track(vec![Key { t: 0.0, v: nip, e: Ease::Line }]), slope)); }
    }
    /// They are rolls: whatever has gone through is still there below them, as flat as they stand. `torn`: they have teeth, and it hangs down in ribbons so broad, metres
    /// (0: in one piece).
    pub fn rolls(&mut self, who: u8, nip: f32, slope: f32, torn: f32) {
        self.jaws(who, nip, slope);
        if let Some(c) = self.of(who).and_then(|h| h.crush.as_mut()) { (c.through, c.torn) = (true, torn); }
    }
    /// What a press will have done to whoever is in it when it has done all it does: every wall as near as it ever comes, as hot and as high up as it ever gets. (The room
    /// itself is left out of it.) Nothing, if there is none for them in this.
    pub fn in_the_end(&self, who: u8) -> Option<Crush> {
        let c = self.holds.get(who as usize)?.crush.as_ref()?;
        let (least, most) = (|t: &Track| t.0.iter().map(|k| k.v).fold(f32::MAX, f32::min), |t: &Track| t.0.iter().map(|k| k.v).fold(f32::MIN, f32::max));
        Some(Crush { room: glam::Affine3A::IDENTITY, from: c.from, now: Vec3::new(least(&c.walls[0]), least(&c.walls[1]), least(&c.walls[2])), fill: most(&c.fill), nip: c.nip.as_ref().map(|n| (most(&n.0), n.1)), heat: most(&c.heat), line: most(&c.line), through: c.through, torn: c.torn })
    }
    /// The nip is at another height of the chamber from then on: down with whoever slips deeper while the jaws stand open, and back again with the bite, so that it is the bite that
    /// presses them; or up over their head, and all of them is through.
    pub fn nip(&mut self, who: u8, t: f32, long: f32, to: f32, e: Ease) {
        if let Some((n, _)) = self.of(who).and_then(|h| h.crush.as_mut()).and_then(|c| c.nip.as_mut()) { n.go(t, long, to, e); }
        self.until(t + long);
    }
    /// It is so hot in there, 0..1, and up to such a height of the chamber they have run already.
    pub fn melts(&mut self, who: u8, t: f32, long: f32, heat: f32, line: f32, e: Ease) {
        if let Some(c) = self.of(who).and_then(|h| h.crush.as_mut()) { c.heat.go(t, long, heat, e); if c.line.at(t) < -8.0 { c.line.go(t, 0.01, -1.0, Ease::Line); } c.line.go(t + 0.02, long, line, e); }
        self.until(t + long);
    }
    /// What they cannot help looking at from then on.
    pub fn sees(&mut self, who: u8, t: f32, at: Option<Spot>) {
        if let Some(h) = self.of(who) { h.sees.push(Key { t, v: at, e: Ease::Line }); }
    }
    /// The same, if it was not written down one after the other: for whoever writes what she looks at by herself, and then what happens to her meanwhile.
    pub fn sees_in_order(&mut self) {
        for h in &mut self.holds { h.sees.sort_by(|a, b| a.t.total_cmp(&b.t)); }
    }

    // ------------------------------------------------------------- what is seen and heard of it

    #[allow(clippy::too_many_arguments)]
    pub fn fx(&mut self, t: f32, long: f32, what: Fx, at: Spot, way: [f32; 3], much: f32) {
        self.fx.push(Emit { t, long, what, at, way: way.into(), much });
        self.until(t + long);
    }
    /// Something is heard for so long.
    pub fn hum(&mut self, t: f32, long: f32, name: &'static str, at: Spot, loud: f32, pitch: f32) {
        self.hums.push(Hum { t, long, name, at, loud: [loud; 2], pitch: [pitch; 2] });
        self.until(t + long);
    }
    /// The same, that rises or falls meanwhile.
    #[allow(clippy::too_many_arguments)]
    pub fn hum_to(&mut self, t: f32, long: f32, name: &'static str, at: Spot, loud: [f32; 2], pitch: [f32; 2]) {
        self.hums.push(Hum { t, long, name, at, loud, pitch });
        self.until(t + long);
    }
    pub fn cue(&mut self, t: f32, what: What) {
        self.cues.push(Cue { t, what });
        self.until(t);
    }
    pub fn sound(&mut self, t: f32, name: &'static str, at: Spot, loud: f32, pitch: f32) {
        self.cue(t, What::Sound(name, at, loud, pitch));
    }
    pub fn deed(&mut self, t: f32, d: Deed) {
        self.cue(t, What::Deed(d));
    }
    pub fn say(&mut self, t: f32, who: Voice, about: &'static str) {
        self.cue(t, What::Say(who, about));
    }

    // ------------------------------------------------------------- reading it

    /// Put in order, as it is when nobody writes in it any more.
    pub fn done(mut self) -> Score {
        for h in &mut self.holds {
            let m = &mut h.mask;
            for v in m.lids.iter_mut().chain([&mut m.smile, &mut m.power, &mut m.lips, &mut m.through]) { v.sort_by(|a, b| a.0.total_cmp(&b.0)); }
            m.gaze.sort_by(|a, b| a.0.total_cmp(&b.0));
            m.like.sort_by(|a, b| a.0.total_cmp(&b.0));
            m.show.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        for (_, b) in &mut self.bends { b.sorted(); }
        let long = self.long;
        for h in &mut self.holds {
            for b in &mut h.bent { b.sorted(); }
            for p in &mut h.palm { p.sort_by(|a, b| a.0.total_cmp(&b.0)); }
            if let Some(g) = &mut h.goes {
                let (t0, n) = (g.at[0].t, ((long - g.at[0].t).max(0.0) / GoPart::STEP).ceil() as usize + 2);
                let mut sum = 0.0;
                g.strides = (0..n).map(|i| { let was = sum; sum += g.gait.strides(g.speed.at(t0 + (i as f32 + 0.5) * GoPart::STEP), g.tall) * GoPart::STEP; was }).collect();
            }
            for f in &mut h.fist { f.sort_by(|a, b| a.0.total_cmp(&b.0)); }
            h.numb.sort_by(|a, b| a.0.total_cmp(&b.0));
            h.floor.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        self.cues.sort_by(|a, b| a.t.total_cmp(&b.t));
        self.fx.sort_by(|a, b| a.t.total_cmp(&b.t));
        self
    }
    /// What happens after `a`, up to and with `b`.
    pub fn between(&self, a: f32, b: f32) -> &[Cue] {
        let (i, j) = (self.cues.partition_point(|c| c.t <= a), self.cues.partition_point(|c| c.t <= b));
        &self.cues[i..j.max(i)]
    }
    /// Which part of somebody the n-th thing is just then: once it has come off them, or from the beginning ([`Score::limb`]), until it is fastened to somebody.
    pub fn part_of(&self, i: u8, t: f32) -> Option<Part> {
        if let Some(r) = self.rests.iter().find(|r| r.0 == i) { return self.part_of(r.1, t); }
        let mut p = self.loose.iter().find(|l| l.0 == i).map(|l| l.1);
        for c in self.cues.iter().take_while(|c| c.t <= t) {
            match c.what { What::Deed(Deed::Off(q, k) | Deed::Loose(q, k)) if k == i => p = Some(q), What::Deed(Deed::Fit(k)) if k == i => p = None, _ => {} }
        }
        p
    }
    /// What is drawn apart from them just then and is theirs all the same ([`Deed::Loose`]): which part, which thing.
    pub fn apart(&self, t: f32) -> Vec<(Part, u8)> {
        let mut v: Vec<(Part, u8)> = vec![];
        for c in self.cues.iter().take_while(|c| c.t <= t) {
            match c.what { What::Deed(Deed::Loose(p, k)) => v.push((p, k)), What::Deed(Deed::Off(_, k) | Deed::Fit(k)) => v.retain(|q| q.1 != k), _ => {} }
        }
        v
    }
    /// What is on somebody then who had `has` when it began. What has been drawn apart from them and is still theirs is not on them: see [`Score::apart`].
    pub fn left(&self, has: u8, t: f32) -> u8 {
        let mut apart: Vec<(Part, u8)> = vec![];
        self.cues.iter().take_while(|c| c.t <= t).fold(has, |h, c| match c.what {
            What::Deed(Deed::Off(p, k) | Deed::Loose(p, k)) => { apart.push((p, k)); h & !p.bit() }
            // (what has been fastened to something that is being made does not go back on them)
            What::Deed(Deed::Fit(k)) if self.work.is_none() => h | self.loose.iter().find(|l| l.0 == k).map(|l| l.1).or(apart.iter().find(|q| q.1 == k).map(|q| q.0)).map_or(0, |p| p.bit()),
            _ => h,
        })
    }
    /// What is flying about just then.
    pub fn flying(&self, t: f32) -> impl Iterator<Item = &Emit> {
        self.fx.iter().filter(move |e| t >= e.t && t < e.t + e.long)
    }

    /// What is heard just then, all the while: what, where, how loud, how high.
    pub fn humming(&self, t: f32) -> impl Iterator<Item = (&'static str, Spot, f32, f32)> + '_ {
        self.hums.iter().filter(move |h| t >= h.t && t < h.t + h.long).map(move |h| {
            let u = (t - h.t) / h.long;
            let edge = ((t - h.t) * 5.0).min((h.t + h.long - t) * 5.0).clamp(0.0, 1.0);
            (h.name, h.at, (h.loud[0] + (h.loud[1] - h.loud[0]) * u) * edge, h.pitch[0] + (h.pitch[1] - h.pitch[0]) * u)
        })
    }

    /// Lay it over what the machine does by itself. `now` is a clock that does not stop, for trembling.
    pub fn pose(&self, p: &mut Pose, t: f32) {
        // (what is written for alone: the habit is laid aside, and comes back at the end)
        let hers = |t0: f32, up: f32| { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; s((t - t0) / up).min(s((self.long - t) / 0.45)) };
        let habit: Vec<(Vec3, Quat, Vec3)> = self.alone.iter().map(|b| { let i = b.0 as usize; (std::mem::take(&mut p.slide[i]), std::mem::take(&mut p.turn[i]), std::mem::replace(&mut p.grow[i], Vec3::ONE)) }).collect();
        let lit: Vec<f32> = self.lone.iter().map(|i| p.lamp.get_mut(i.0).map_or(1.0, |l| std::mem::replace(l, 1.0))).collect();
        for (b, d, k) in &self.bones {
            let (v, i) = (k.at(t), *b as usize);
            match d {
                Dof::X => p.slide[i].x += v,
                Dof::Y => p.slide[i].y += v,
                Dof::Z => p.slide[i].z += v,
                Dof::RX => p.turn(*b, Vec3::X, v),
                Dof::RY => p.turn(*b, Vec3::Y, v),
                Dof::RZ => p.turn(*b, Vec3::Z, v),
                Dof::Size => p.grow[i] *= (1.0 + v).max(crate::station::GONE),
                Dof::Heat => p.heat(*b, v),
                Dof::Long => p.grow[i].y *= (1.0 + v).max(crate::station::GONE),
                Dof::Wide => { let k = (1.0 + v).max(crate::station::GONE); p.grow[i].x *= k; p.grow[i].z *= k; }
            }
        }
        for (b, axis, k) in &self.spins {
            p.turn(*b, *axis, (k.sum(t) * 360.0).rem_euclid(360.0));
        }
        for (i, k) in &self.lamps {
            if let Some(l) = p.lamp.get_mut(*i) {
                *l *= k.at(t);
            }
        }
        for (b, (at, q, g)) in self.alone.iter().zip(habit) {
            let (i, hers) = (b.0 as usize, hers(b.1, b.2));
            (p.slide[i], p.turn[i], p.grow[i]) = (at.lerp(p.slide[i], hers), q.slerp(p.turn[i], hers), g.lerp(p.grow[i], hers));
        }
        for (i, was) in self.lone.iter().zip(lit) {
            if let Some(l) = p.lamp.get_mut(i.0) { *l = was + (*l - was) * hers(i.1, i.2); }
        }
        for h in self.heeds.iter().filter(|h| !h.to.is_empty()) {
            let k = h.to.partition_point(|k| k.t <= t).max(1);
            let (a, b) = (&h.to[k - 1], h.to.get(k).unwrap_or(&h.to[k - 1]));
            p.heeds.push(Heeds { bone: h.bone, from: a.v, to: b.v, mix: if b.t > a.t { b.e.at((t - a.t) / (b.t - a.t)) } else { 1.0 }, turns: h.turns, leans: h.leans, much: h.much.at(t) });
        }
        // (an arm that its habit has kept busy sets out from there, and goes back to it at the end)
        let gives = |out: f32| { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; 1.0 - s(t / out).min(s((self.long - t) / 0.60)) };
        for (i, a) in self.arms.iter().enumerate() {
            if a.tip.len() < 2 && a.way.len() < 2 {
                continue;
            }
            let gives = gives(if a.leaves > 0.0 { a.leaves } else { 0.55 });
            p.was[i] = p.reach[i].filter(|_| gives > 0.0).map(|r| (r, gives));
            let k = a.tip.partition_point(|k| k.0.t <= t).max(1);
            let (from, to, mix, arc) = match a.tip.get(k) {
                Some((b, arc)) => (a.tip[k - 1].0.v, b.v, b.e.at((t - a.tip[k - 1].0.t) / (b.t - a.tip[k - 1].0.t).max(1e-4)), *arc),
                None => (a.tip[k - 1].0.v, a.tip[k - 1].0.v, 1.0, Vec3::ZERO),
            };
            let w = a.way.partition_point(|k| k.t <= t).max(1);
            let way = match a.way.get(w) {
                Some(b) => (a.way[w - 1].v, b.v, b.e.at((t - a.way[w - 1].t) / (b.t - a.way[w - 1].t).max(1e-4))),
                None => (a.way[w - 1].v, a.way[w - 1].v, 1.0),
            };
            let mut shake = Vec3::ZERO;
            for (n, s) in self.shakes.iter().enumerate().filter(|(_, s)| s.arm == i && t >= s.t && t < s.t + s.long) {
                let u = (t - s.t) / s.long;
                let k = (u * 8.0).min((1.0 - u) * 8.0).min(1.0) * s.much;
                let q = n as u64 * 31;
                shake += Vec3::new(stir(t * s.rate, q), stir(t * s.rate, q ^ 5), stir(t * s.rate, q ^ 9)) * k;
            }
            p.reach[i] = Some(Reach { from, to, mix, arc, way, roll: a.roll.at(t), open: a.open.at(t), shake });
        }
        for (c, q) in &self.cords {
            let Some(o) = p.cords.get_mut(*c) else { continue };
            if let Some(l) = &q.long {
                let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
                let (to, k) = (l.at(t), s(t / 0.7).min(s((self.long - t) / 0.7)));
                o.long = Some(o.long.map_or(to, |was| was + (to - was) * k));
            }
            for (t0, long, far) in &q.live {
                let u = (t - t0) / long.max(0.01);
                if (0.0..1.0).contains(&u) { o.live += far * (u * 7.0).min((1.0 - u) * 7.0).min(1.0); }
            }
            for (t0, long, high, back) in &q.waves {
                let u = (t - t0) / long.max(0.01);
                if (0.0..1.0).contains(&u) { o.wave = [if *back { 1.0 - u } else { u }, *high]; }
            }
        }
        for (b, keys) in &self.rides {
            let k = keys.partition_point(|k| k.t <= t).max(1);
            let a = &keys[k - 1];
            let r = match keys.get(k) {
                Some(b) => Rests { from: (a.v.at, a.v.turn), to: (b.v.at, b.v.turn), mix: b.e.at((t - a.t) / (b.t - a.t).max(1e-4)), arc: b.v.arc, grow: 1.0 },
                None => Rests { from: (a.v.at, a.v.turn), to: (a.v.at, a.v.turn), mix: 1.0, arc: Vec3::ZERO, grow: 1.0 },
            };
            // (from wherever it was by itself, and back there at the end)
            let left = { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; 1.0 - s(t / 0.7).min(s((self.long - t) / 0.7)) };
            p.rode.retain(|q| q.0 != *b);
            if left > 0.0 { if let Some(was) = p.rides.iter().find(|q| q.0 == *b) { p.rode.push((*b, was.1, left)); } }
            p.rides.retain(|q| q.0 != *b);
            p.rides.push((*b, r));
        }
        p.things = self.things.iter().map(|q| {
            let k = q.keys.partition_point(|k| k.t <= t).max(1);
            let a = &q.keys[k - 1];
            let grow = q.size.at(t);
            match q.keys.get(k) {
                Some(b) => Rests { from: (a.v.at, a.v.turn), to: (b.v.at, b.v.turn), mix: b.e.at((t - a.t) / (b.t - a.t).max(1e-4)), arc: b.v.arc, grow },
                // (what it was before it was last moved is still wanted: `Spot::Was`)
                None => { let was = q.keys.iter().rev().find(|k| k.v.at != a.v.at).map(|k| (k.v.at, k.v.turn)).unwrap_or((a.v.at, a.v.turn)); Rests { from: was, to: (a.v.at, a.v.turn), mix: 1.0, arc: Vec3::ZERO, grow } }
            }
        }).collect();
    }
    /// The second from which somebody is not carried about in it any more: they are where they are going to be, in it, or in somebody's hands.
    pub fn carried_until(&self, who: usize) -> f32 {
        self.holds.get(who).and_then(|h| h.seat.iter().map(|k| k.t).max_by(f32::total_cmp)).unwrap_or(0.0)
    }
    /// How everybody in it is held at a moment, by parts that are where they are.
    pub fn held(&self, rig: &Rig, p: &Pose, f: &Frame, who: &[Body], t: f32) -> Vec<Held> {
        let at = |s: Spot| rig.frame(s, p, who, &f.bones, 0);
        self.holds.iter().map(|h| {
            let mut out = Held { fight: h.fight.at(t), fold: h.fold.at(t), sits: h.sits.at(t).clamp(0.0, 1.0), elbows: h.elbows.at(t), ..Default::default() };
            out.asks = h.asks.iter().filter(|q| q.0 <= t && t < q.0 + 0.9).max_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1);
            out.play = h.play.iter().filter(|q| q.0 <= t).max_by(|a, b| a.0.total_cmp(&b.0)).map_or([0.0; 4], |q| q.1);
            let lies = |keys: &[Key<Lay>]| {
                let k = keys.partition_point(|k| k.t <= t).max(1);
                let get = |l: &Lay| { let (_, q, p) = at(l.at).to_scale_rotation_translation(); (q * l.turn, p) };
                let a = get(&keys[k - 1].v);
                let (q, p) = match keys.get(k) {
                    Some(b) => { let m = b.e.at((t - keys[k - 1].t) / (b.t - keys[k - 1].t).max(1e-4)); let to = get(&b.v); (a.0.slerp(to.0, m), a.1.lerp(to.1, m) + b.v.arc * (4.0 * m.clamp(0.0, 1.0) * (1.0 - m.clamp(0.0, 1.0)))) }
                    None => a,
                };
                glam::Affine3A::from_rotation_translation(q, p)
            };
            if h.apart.first().is_some_and(|k| t >= k.t) && t < h.joined { out.apart = Some(lies(&h.apart)); }
            if let Some(g) = h.goes.as_ref().filter(|g| t >= g.at[0].t && t < g.until) {
                let x = lies(&g.at);
                out.seat = x;
                out.goes = Some(Goes { at: x, gait: g.gait, speed: g.speed.at(t), gone: g.speed.sum(t), strides: g.strides_at(t), sits: g.sits.at(t), falls: g.falls.at(t) });
            }
            for s in 0..2 {
                out.bent[s] = h.bent[s].at(t);
                let v = &h.palm[s];
                let k = v.partition_point(|q| q.0 <= t);
                out.palm[s] = if k == 0 { None } else {
                    let (t0, long, to) = v[k - 1];
                    let u = Ease::Soft.at((t - t0) / long.max(1e-3));
                    match (if k > 1 { v[k - 2].2 } else { None }, to) { (Some(a), Some(b)) => Some((a.lerp(b, u).normalize_or(b), 1.0)), (None, Some(b)) => Some((b, u)), (Some(a), None) if u < 1.0 => Some((a, 1.0 - u)), _ => None }
                };
            }
            out.has = h.has.iter().rev().find(|q| q.0 <= t).map(|q| q.1);
            if h.seat.is_empty() && h.goes.is_none() {
                return out;
            }
            let one = |v: (Spot, Quat)| { let (_, q, p) = at(v.0).to_scale_rotation_translation(); (q * v.1, p) };
            if !h.seat.is_empty() {
                let k = h.seat.partition_point(|k| k.t <= t).max(1);
                let a = one(h.seat[k - 1].v);
                let (q, w) = match h.seat.get(k) {
                    Some(b) => { let m = b.e.at((t - h.seat[k - 1].t) / (b.t - h.seat[k - 1].t).max(1e-4)); let b = one(b.v); (a.0.slerp(b.0, m), a.1.lerp(b.1, m)) }
                    None => a,
                };
                out.seat = glam::Affine3A::from_rotation_translation(q, w);
            }
            for (j, keys) in &h.pins {
                let k = keys.partition_point(|k| k.t <= t).max(1);
                let a = keys[k - 1].v;
                let pa = Vec3::from(at(a.0).translation);
                let (p, w) = match keys.get(k) {
                    Some(b) => { let m = b.e.at((t - keys[k - 1].t) / (b.t - keys[k - 1].t).max(1e-4)); (pa.lerp(at(b.v.0).translation.into(), m), a.1 + (b.v.1 - a.1) * m) }
                    None => (pa, a.1),
                };
                if w > 0.01 {
                    out.pins.push((*j, p, w));
                }
            }
            if let Some(c) = h.crush.as_ref().filter(|c| t >= c.t) {
                let k = c.room.partition_point(|k| k.t <= t).max(1);
                let a = one(c.room[k - 1].v);
                let (q, p) = match c.room.get(k) {
                    Some(b) => { let m = b.e.at((t - c.room[k - 1].t) / (b.t - c.room[k - 1].t).max(1e-4)); let b = one(b.v); (a.0.slerp(b.0, m), a.1.lerp(b.1, m)) }
                    None => a,
                };
                out.crush = Some(Crush { room: glam::Affine3A::from_rotation_translation(q, p), from: c.from, now: Vec3::new(c.walls[0].at(t), c.walls[1].at(t), c.walls[2].at(t)), fill: c.fill.at(t), nip: c.nip.as_ref().map(|n| (n.0.at(t), n.1)), heat: c.heat.at(t), line: c.line.at(t), through: c.through, torn: c.torn });
            }
            out.neck = h.neck && h.whole.is_none_or(|w| t < w);
            out.block = h.block;
            out.iron = h.iron.as_ref().map(|i| (i.0, i.1.at(t)));
            out.fist = [thread(&h.fist[0], t), thread(&h.fist[1], t)];
            for (_, p, gone) in h.numb.iter().take_while(|n| n.0 <= t) { if *gone { out.numb |= p.bit() } else { out.numb &= !p.bit() } }
            out.floor = h.floor.iter().rev().find(|f| f.0 <= t).and_then(|f| f.1).map(|s| at(s).translation.y);
            let m = &h.mask;
            out.mask = Mask {
                lid: [thread(&m.lids[0], t), thread(&m.lids[1], t)], smile: thread(&m.smile, t), power: thread(&m.power, t), lips: thread(&m.lips, t),
                gaze: m.gaze.iter().rev().find(|g| g.0 <= t).and_then(|g| g.1).map(|s| at(s).translation.into()),
                show: m.show.iter().rev().find(|s| s.0 <= t && t < s.0 + s.1).map(|s| (s.2, s.3)),
                like: m.like.iter().rev().find(|s| s.0 <= t).and_then(|s| s.1), through: thread(&m.through, t),
            };
            let k = h.sees.partition_point(|k| k.t <= t);
            out.sees = if k > 0 { h.sees[k - 1].v.map(|s| at(s).translation.into()) } else { None };
            // (eyes go over from the one to the other: a head does not jump)
            if let (Some(to), Some(Some(from))) = (out.sees, (k > 1).then(|| h.sees[k - 2].v)) {
                let u = ((t - h.sees[k - 1].t) / 0.35).clamp(0.0, 1.0);
                if u < 1.0 { out.sees = Some(Vec3::from(at(from).translation).lerp(to, u * u * (3.0 - 2.0 * u))); }
            }
            out
        }).collect()
    }
}

// ---- castings (`station/book.rs`)
impl Score {
    /// Whoever comes after them all, `who`, is nobody: a casting in iron, in the shape of the first of them, with only such parts of them as `has` says (`Part::bit`), standing however
    /// it is held. It is not there before it [`Score::glows`]; and it is alive in no way.
    pub fn casting(&mut self, who: u8, has: u8) {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        self.holds[who as usize].iron = Some((has, Track(vec![Key { t: 0.0, v: -1.0, e: Ease::Line }])));
    }
    /// So hot is it from then on: 0 cold .. 1 white. Below nought it is gone again.
    pub fn glows(&mut self, who: u8, t: f32, long: f32, heat: f32) {
        if let Some((_, k)) = self.of(who).and_then(|h| h.iron.as_mut()) { k.go(t, long, heat, Ease::Line); }
        self.until(t + long);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_of_going_somewhere_gets_there() {
        for e in [Ease::Line, Ease::Soft, Ease::In, Ease::Out, Ease::Snap, Ease::Hit, Ease::Stalk, Ease::Oil, Ease::Notch(4), Ease::Drop, Ease::Driven(30, 75), Ease::Sway] {
            assert!(e.at(0.0).abs() < 1e-4 && (e.at(1.0) - 1.0).abs() < 1e-3, "{e:?} {} {}", e.at(0.0), e.at(1.0));
            for i in 0..200 {
                let (a, b) = (e.at(i as f32 / 200.0), e.at((i + 1) as f32 / 200.0));
                assert!((a - b).abs() < 0.08 && (-0.1..1.15).contains(&a), "{e:?} jumps at {i}: {a} {b}");
            }
        }
    }
    /// A wheel that comes up to speed has turned half as far as one that was there already.
    #[test]
    fn a_wheel_adds_up() {
        let mut t = Track::default();
        t.go(0.0, 2.0, 3.0, Ease::Line);
        assert!((t.sum(2.0) - 3.0).abs() < 1e-3 && (t.sum(3.0) - 6.0).abs() < 1e-3);
        t.go(3.0, 1.0, 0.0, Ease::Line);
        assert!((t.sum(9.0) - 7.5).abs() < 1e-3, "{}", t.sum(9.0));
    }
}
