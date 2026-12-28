//! Machines with joints.
//!
//! A pendulum goes by itself, and has to be told nothing but the time (`props::Motion`). What takes somebody by the wrists has
//! to be told whose wrists they are, and how far it has got with them. So a machine of that sort is a piece of furniture like
//! any other, drawn out of the same boxes, only that some of what is loose in it hangs on a **joint** (`M::joint`), and beside
//! the drawing there is a [`Rig`]: a handful of functions that say what it does with what it has been given, one beat after
//! another ([`Way::plan`]), how its joints stand at any moment of that ([`Rig::pose`]), where that puts whatever it has hold of
//! ([`Rig::hold`]), and what flies off it ([`Rig::fx`]).
//!
//! All of them are functions of a [`Cue`] and of nothing else. Whoever runs the machine (`life::mill`, `life::attended`) keeps the
//! cue; whoever draws it asks for the same joints a moment later; and the ray tracer (`examples/rigs.rs`) asks for any moment it
//! likes. So what is seen to happen to somebody and what does happen to them cannot come apart.
//!
//! What a beat *does* to whoever is in it is not done here: it is only named ([`Does`]), and done in one place, seen or unseen.
//!
//! Lengths are texels, 32 to the metre, in the machine's own space: its foot at nought, its front to -z.

use super::props::{self, Motion, DEFS};
use crate::droid::code::Cast;
use crate::droid::form::Figure;
use crate::droid::{Class, Droid, Seat};
use crate::rng::{hash01, Rng};
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// The end of every machine's list of beats: it does nothing, and waits. (Every rig counts its own from one.)
pub const IDLE: u8 = 0;

// ---------------------------------------------------------------------------------------- what is in it

/// What a machine has hold of, as far as it has any use for that: lengths in texels, from the end of the neck, as it hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cargo {
    pub sort: Sort,
    /// half of the box it fills
    pub half: Vec3,
    /// what there is of it: a bit for each `Seat`
    pub has: u8,
    /// how far out the shoulders are, and how far below the end of the neck; the same for the hips
    pub shoulder: [f32; 2],
    pub hip: [f32; 2],
    /// from the shoulder to the wrist, and from the hip to the ankle
    pub arm: f32,
    pub leg: f32,
    /// how high the head is on its neck, and how broad
    pub head: [f32; 2],
    pub kilos: f32,
    pub class: Class,
    /// is there somebody in it, are they on, and how frightened are they
    pub soul: bool,
    pub awake: bool,
    pub fear: f32,
    /// which of its places it is to be put in, or fetched from, for a machine that has many
    pub to: u8,
}
/// What sort of a load.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Sort {
    /// somebody, or what is left of them, with a trunk to it
    Body,
    Head,
    /// an arm or a leg by itself
    Limb,
    /// pressed
    Cube,
    /// small stuff, a heap of it in a pan
    Loose,
    /// metal, run or set
    Metal,
}
impl Cargo {
    /// Somebody of the usual size with everything on.
    pub fn somebody() -> Cargo {
        Cargo { sort: Sort::Body, half: Vec3::new(9.0, 27.0, 5.0), has: 0b11_1111, shoulder: [6.4, 3.4], hip: [2.9, 20.0], arm: 17.5, leg: 25.0, head: [12.6, 11.0], kilos: 62.0, class: Class::Basic, soul: true, awake: true, fear: 0.7, to: 0 }
    }
    pub fn only_head() -> Cargo {
        Cargo { sort: Sort::Head, half: Vec3::new(6.0, 6.5, 6.0), has: 1, kilos: 5.0, ..Cargo::somebody() }
    }
    pub fn has(&self, s: Seat) -> bool {
        self.has >> s.i() & 1 == 1
    }
    /// The limbs it still has, in the order somebody would begin with who has all day.
    pub fn limbs(&self) -> impl Iterator<Item = Seat> + '_ {
        Seat::LIMBS.into_iter().filter(|s| self.has(*s))
    }
    /// Where a shoulder or a hip is, from the end of the neck.
    pub fn socket(&self, s: Seat) -> Vec3 {
        let [x, y] = if s.arm() { self.shoulder } else { self.hip };
        Vec3::new(s.side() * x, -y, 0.0)
    }
    /// So far from the end of the neck to the soles.
    pub fn drop(&self) -> f32 {
        if self.has(Seat::LegL) || self.has(Seat::LegR) { self.hip[1] + self.leg + 3.0 } else { self.hip[1] + 4.0 }
    }
    /// The same with their legs on, whether they still have them or not: a machine that goes by this does not start when one comes off.
    pub fn long(&self) -> f32 {
        self.hip[1] + self.leg + 3.0
    }
    /// So much higher than the others they are hung on the rail, so that their feet are clear of the belt under it.
    pub fn lift(&self) -> f32 {
        if self.sort == Sort::Body { (self.long() - 62.0).clamp(0.0, 24.0) } else { 0.0 }
    }
    /// How long the edge of it is when it has been pressed into a cube: by what there was of it.
    pub fn edge(&self) -> f32 {
        ((self.kilos / 900.0).cbrt() * 32.0).clamp(5.0, 26.0)
    }
    /// An arm, or a leg, by itself.
    pub fn a_limb(leg: bool) -> Cargo {
        Cargo { sort: Sort::Limb, half: if leg { Vec3::new(3.0, 14.0, 4.5) } else { Vec3::new(2.4, 11.0, 2.6) }, has: 0, kilos: if leg { 9.0 } else { 5.0 }, soul: false, awake: false, fear: 0.0, ..Cargo::somebody() }
    }
    /// What it looks like to a machine when that has been done to it; and which of the machine's hands have something in them then.
    pub fn undergoes(&mut self, does: Does, hands: &mut u8) {
        let bit = |h: u8| 1u8 << h.min(7);
        match does {
            Does::Takes(s, h) => {
                self.has &= !(1 << s.i());
                *hands |= bit(h);
                self.kilos *= if s == Seat::Head { 0.92 } else { 0.85 };
                if s == Seat::Head {
                    (self.soul, self.awake, self.fear) = (false, false, 0.0);
                }
            }
            Does::Fits(s, h) => {
                self.has |= 1 << s.i();
                *hands &= !bit(h);
            }
            Does::Cell(h) | Does::Copies(h) | Does::Fetches(_, h) => *hands |= bit(h),
            Does::Joins(h) => *hands &= !bit(h),
            Does::Gives(h, _) if h > 0 => *hands &= !bit(h),
            Does::Sleeps(0) => self.awake = false,
            Does::Wakes(0) => self.awake = self.soul,
            Does::Cubes => (self.sort, self.half) = (Sort::Cube, Vec3::splat(self.edge() * 0.5)),
            Does::Flattens => (self.sort, self.half) = (Sort::Cube, Vec3::new(self.edge() * 1.3, self.edge() * 0.12, self.edge() * 0.8)),
            Does::Shreds => (self.sort, self.soul, self.awake) = (Sort::Loose, false, false),
            Does::Melts => (self.sort, self.soul, self.awake) = (Sort::Metal, false, false),
            _ => {}
        }
    }
}

/// How somebody is held. Where the end of their neck goes stands beside it ([`Grip::at`]), and everything here is said from there,
/// as they themselves have it: texels, up is up, and they look to -z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// both wrists and both ankles, in the order of `Seat::LIMBS`: what is not held hangs
    pub at: [Option<Vec3>; 4],
    /// 0 as long as they are .. 1 folded up as small as they go
    pub curl: f32,
    /// 0 they hang .. 1 they lie, on their back
    pub laid: f32,
    /// how hard they are shaken, 0..1; and how far whoever is in there has given up doing anything about it, or cannot any more
    pub shake: f32,
    pub slack: f32,
    /// how far whatever hangs is behind, degrees: forward, and to their right
    pub sway: [f32; 2],
    /// drawn out, or squeezed: against how they are made, from the place they are held by. (Not for long: what stays like that is pressed.)
    pub size: Vec3,
    /// how much of them there is yet, from below upwards: 1 is all of it. For whoever is being built, and for whoever is going into something
    pub shown: f32,
    /// which way is down for them. Whoever draws them fills this in (`Grip::hangs`)
    pub down: Vec3,
}
impl Default for Held {
    fn default() -> Held {
        Held { at: [None; 4], curl: 0.0, laid: 0.0, shake: 0.0, slack: 0.0, sway: [0.0; 2], size: Vec3::ONE, shown: 1.0, down: Vec3::NEG_Y }
    }
}
impl Held {
    pub fn hung() -> Held {
        Held::default()
    }
    pub fn lying() -> Held {
        Held { laid: 1.0, ..Held::default() }
    }
}
/// Where a load is, and how it is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    /// the end of the neck of whoever it is; the middle of anything else. In the space of whoever says so
    pub at: Affine3A,
    pub held: Held,
}
impl Grip {
    pub fn new(at: Affine3A) -> Grip {
        Grip { at, held: Held::default() }
    }
    /// The same seen from outside: `by` is where the machine stands.
    pub fn from(self, by: &Affine3A) -> Grip {
        Grip { at: *by * self.at, ..self }
    }
    /// In the world, with the world's down.
    pub fn hangs(self) -> Grip {
        let q = Quat::from_mat3a(&self.at.matrix3).normalize();
        Grip { held: Held { down: q.inverse() * Vec3::NEG_Y, ..self.held }, ..self }
    }
}
/// What a machine has to know of somebody it is given.
pub fn cargo(d: &Droid, fear: f32) -> Cargo {
    let s = Figure::of(d, Cast::plain(), 1.0).shape();
    let has = Seat::ALL.into_iter().filter(|s| d.has(*s)).fold(0u8, |a, s| a | 1 << s.i());
    let neck = s.chin - 0.55 * s.head_h / 12.6;
    let (a, l) = (s.arm_at(1.0), s.leg_at(1.0));
    let trunk = d.torso.is_some();
    let half = if trunk { Vec3::new(a.x + 3.0 * a.s, s.h * 0.5, s.torso(6.0).hb.max(s.torso(6.0).hf) + 1.0) } else { Vec3::new(s.head_w, s.head_h, s.head_d) * 0.5 };
    Cargo {
        sort: if trunk { Sort::Body } else { Sort::Head },
        half,
        has,
        shoulder: [a.x, neck - a.joint],
        hip: [s.leg(1.0, 1.0).cx.abs().max(1.0), neck - s.hip],
        arm: a.joint - a.wrist,
        leg: (l.hip - l.sole - l.ankle).max(1.0),
        head: [s.head_h, s.head_w],
        kilos: d.mass(),
        class: d.class(),
        soul: d.head.soul != 0,
        awake: d.on && d.boot <= 0.0,
        fear,
        to: 0,
    }
}

// ---------------------------------------------------------------------------------------- what it does

/// What has come of a beat when it is over (or `Beat::when` of the way through it). Which of its hands has it, where one matters: a
/// machine keeps what it works on in hand nought, and has up to seven more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Does {
    #[default]
    Nothing,
    /// weighed, measured, and given a number
    Books,
    /// one thing out of their pockets, or off their back, and into the chute
    Strips,
    /// whatever has got on them is off again
    Washes,
    /// it knows now how good each part of them is, and where they are to go
    Judges,
    /// a limb, the trunk under them, or (`Head`) the head off the trunk: into that hand
    Takes(Seat, u8),
    /// the cell out of the small of their back, into that hand
    Cell(u8),
    /// so many metres of wire
    Wire,
    /// pressed: into a cube, flat, or whatever comes of it
    Cubes,
    Flattens,
    /// bitten once. It takes some of those
    Bites,
    /// there is only gravel left
    Shreds,
    /// it is run together with the rest
    Melts,
    /// a mould is full; and it has set
    Pours,
    Sets,
    /// what is in that hand goes out by that port
    Gives(u8, u8),
    /// put on somebody: what is in that hand
    Fits(Seat, u8),
    /// one of those is fetched out of the stores into that hand
    Fetches(Seat, u8),
    /// switched on, or off: whoever is in that hand
    Wakes(u8),
    Sleeps(u8),
    /// there is another like them now in that hand, who does not know it yet
    Copies(u8),
    /// something they know is read out; what they know is gone; whoever was in that hand is in there with them now
    Reads,
    Blanks,
    Joins(u8),
    /// the governor, tighter or looser; a part put right; paint; current
    Governs(bool),
    Mends(Seat),
    Paints,
    Charges,
    /// something of its own, that whoever runs it knows about
    Own(u8),
}

/// What a beat is to whoever is in it: so that they can say something to it, and are frightened of that and of nothing else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Touch {
    #[default]
    Nothing,
    /// it comes for them, and has them; and lets them go
    Taken,
    Held,
    LetGo,
    /// it looks at them, close to; it stops, and there is no saying why
    Looked,
    Waits,
    /// their clothes, their pockets; water; what they are worth
    Stripped,
    Washed,
    Judged,
    /// something bites into the root of that; it has slipped
    Cut(Seat),
    Slipped(Seat),
    /// off; and it is held up to them
    Torn(Seat),
    Shown(Seat),
    /// they are open; it is going out of them, metre by metre
    Opened,
    Drawn,
    /// lifted, lowered, carried off, turned on their head
    Carried,
    /// the walls come nearer; teeth; heat
    Pressed,
    Bitten,
    Burnt,
    /// somebody goes through what they know; something of it is gone; somebody else has it too; there is somebody else in there
    Read,
    Blanked,
    Copied,
    Joined,
    /// something is put on them, or put right; paint; current; a screw in their head is turned
    Fitted(Seat),
    Mended,
    Painted,
    Charged,
    Governed,
}

/// One thing it does, what that is about, and how many seconds it is at it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Beat {
    pub what: u8,
    /// about which limb, which hand, which of several ways: whatever the rig makes of it
    pub arg: u8,
    pub secs: f32,
    pub does: Does,
    /// and how far through it that is done, 0..1
    pub when: f32,
}
impl Beat {
    pub fn new(what: u8, secs: f32) -> Beat {
        Beat { what, arg: 0, secs, does: Does::Nothing, when: 1.0 }
    }
    pub fn of(what: u8, arg: u8, secs: f32) -> Beat {
        Beat { arg, ..Beat::new(what, secs) }
    }
    pub fn does(self, does: Does) -> Beat {
        Beat { does, ..self }
    }
    pub fn at(self, when: f32) -> Beat {
        Beat { when, ..self }
    }
}

/// Somebody who sits in one of the places of a machine that has several.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sitter {
    pub here: bool,
    /// 0 off .. 1 on; how loudly they are speaking; how frightened they are
    pub awake: f32,
    pub voice: f32,
    pub fear: f32,
}

/// How far it had got with what it was at before, by which dice, and what it had in its hands then. `was`: and what it had done before that, for whatever walks from where that had left it.
#[derive(Clone, Copy, Debug)]
pub struct Before {
    pub was: Beat,
    pub k: f32,
    pub dice: u32,
    pub load: Option<Cargo>,
}
/// Everything there is to know of a machine at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    /// seconds by its own clock, that stands still when it does, and by everybody's
    pub t: f32,
    pub now: f32,
    /// how fast it is going: 0 .. 1. It takes a while to get there, and longer to stop
    pub run: f32,
    /// what it is at and how far through that it has got, 0..1; and what it did before
    pub beat: Beat,
    pub k: f32,
    pub was: Beat,
    /// how that stood when it left off with it, if that was not at the end of it, or not with the same thing in its hands; and how many seconds ago that was, if the beat does not
    /// say (nobody knows where in it one that idles began)
    pub before: Option<Before>,
    pub into: Option<f32>,
    /// dice that belong to this time through and to no other
    pub dice: u32,
    pub load: Option<Cargo>,
    /// what is in its other hands: a bit for each
    pub hands: u8,
    /// whoever stands nearest and looks on, in its own space
    pub eye: Option<Vec3>,
    /// 0..1: how hot, how full, how badly stuck
    pub heat: f32,
    pub full: f32,
    pub jam: f32,
    /// how loudly whoever is in it is speaking, and where they look, in its own space
    pub voice: f32,
    pub look: Option<Vec3>,
    /// which of its ways it is about (`Rig::ways`)
    pub way: u8,
    /// whoever sits in it, place by place, if it is that sort of thing (its first eight places)
    pub seats: [Sitter; 8],
}
impl Default for Cue {
    fn default() -> Cue {
        Cue { t: 0.0, now: 0.0, run: 1.0, beat: Beat::new(IDLE, 6.0), k: 0.0, was: Beat::new(IDLE, 6.0), before: None, into: None, dice: 1, load: None, hands: 0, eye: None, heat: 0.0, full: 0.0, jam: 0.0, voice: 0.0, look: None, way: 0, seats: [Sitter::default(); 8] }
    }
}
impl Cue {
    pub fn is(&self, what: u8) -> bool {
        self.beat.what == what
    }
    /// So far through whatever it is at, if it is at that; nothing before, and nothing after.
    pub fn during(&self, what: u8) -> f32 {
        if self.is(what) { self.k } else { 0.0 }
    }
    /// Between two moments of the beat, softly: 0 before the first, 1 after the second.
    pub fn from(&self, a: f32, b: f32) -> f32 {
        ease(((self.k - a) / (b - a).max(1e-3)).clamp(0.0, 1.0))
    }
    /// Up between the first two and down again between the others.
    pub fn over(&self, a: f32, b: f32, c: f32, d: f32) -> f32 {
        self.from(a, b) * (1.0 - self.from(c, d))
    }
    /// One throw, the same every time it is asked for during this one.
    pub fn die(&self, n: i64) -> f32 {
        hash01(self.dice as u64, &[n, 0x216])
    }
    /// Has the beat done yet what it does?
    pub fn done(&self) -> bool {
        self.k >= self.beat.when
    }
    /// Is there anything in that hand?
    pub fn has(&self, hand: u8) -> bool {
        self.hands >> hand.min(7) & 1 == 1
    }
    /// Seconds into the beat.
    pub fn since(&self) -> f32 {
        self.k * self.beat.secs
    }
    /// To and fro: so many times a second, by its own clock.
    pub fn sway(&self, hz: f32, late: f32) -> f32 {
        ((self.t * hz + late) * TAU).sin()
    }
    /// How it stands that has nothing to do, at so many seconds by its own clock. `dice`: which of them it is, so that no two of them breathe together.
    pub fn idle(t: f32, dice: u32) -> Cue {
        let t = t + (dice % 977) as f32 * 0.37;
        let beat = Beat::new(IDLE, 6.0);
        Cue { t, now: t, run: 0.4, beat, k: (t / 6.0).fract(), was: beat, dice, ..Cue::default() }
    }
    /// The same moment for whoever does not run it but watches it: so many seconds on.
    pub fn later(mut self, dt: f32) -> Cue {
        self.now += dt;
        self.t += dt * self.run;
        self.k = (self.k + dt * self.run / self.beat.secs.max(0.05)).min(1.0);
        self.into = self.into.map(|v| v + dt);
        self
    }
}
/// Slowly, quickly, slowly.
pub fn ease(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}
/// Against a stop: it is there, and goes back a little, and is there.
pub fn thud(k: f32) -> f32 {
    if k <= 0.0 { 0.0 } else if k >= 1.0 { 1.0 } else { 1.0 - (-5.5 * k).exp() * (k * 13.0).cos() }
}
/// Slowly up to it, and then all at once.
pub fn slam(k: f32) -> f32 {
    k.clamp(0.0, 1.0).powi(4)
}

// ---------------------------------------------------------------------------------------- joints

/// One joint as it is drawn: which, about which point, and which other it is fixed to.
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub id: u8,
    pub at: Vec3,
    pub on: Option<usize>,
}
/// How one of them stands, set against how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Set {
    pub by: Vec3,
    pub turn: Quat,
    pub size: Vec3,
}
impl Set {
    pub const STILL: Set = Set { by: Vec3::ZERO, turn: Quat::IDENTITY, size: Vec3::ONE };
    fn between(self, o: Set, k: f32) -> Set {
        Set { by: self.by.lerp(o.by, k), turn: self.turn.slerp(o.turn, k), size: self.size.lerp(o.size, k) }
    }
}
/// Every joint there is in a kind of machine, in the order it was drawn in: whatever one is fixed to comes before it.
#[derive(Debug, Default)]
pub struct Frame {
    pub bones: Vec<Bone>,
    by: Vec<u8>,
}
const NONE: u8 = 255;

/// The joints of a machine, as it is drawn.
pub fn frame(q: &Rig) -> &'static Frame {
    static ALL: OnceLock<parking_lot::Mutex<rustc_hash::FxHashMap<u16, &'static Frame>>> = OnceLock::new();
    let mut all = ALL.get_or_init(Default::default).lock();
    all.entry(q.kind).or_insert_with(|| {
        let d = &DEFS[q.kind as usize];
        let list = props::built(q.draw, d.who.trailing_zeros() as u8, d.tier.0, 7, 1.0).1;
        let mut f = Frame { bones: vec![], by: vec![NONE; 256] };
        let mut at = vec![None; list.len()];
        for (i, (p, _)) in list.iter().enumerate() {
            let Motion::Joint(id) = p.how else { continue };
            assert!(f.by[id as usize] == NONE, "the {} has two joints with the number {id}", q.calls);
            // (whatever goes by itself may ride on a joint, and not the other way round)
            let on = p.on.map(|o| at[o as usize].unwrap_or_else(|| panic!("joint {id} of the {} hangs on something that goes by itself", q.calls)));
            at[i] = Some(f.bones.len());
            f.by[id as usize] = f.bones.len() as u8;
            f.bones.push(Bone { id, at: p.at, on });
        }
        Box::leak(Box::new(f))
    })
}
impl Frame {
    pub fn index(&self, id: u8) -> Option<usize> {
        Some(self.by.get(id as usize).copied()? as usize).filter(|i| *i != NONE as usize)
    }
}

/// How all the joints of one machine stand.
#[derive(Clone, Debug)]
pub struct Joints {
    of: &'static Frame,
    pub set: Vec<Set>,
}
impl Joints {
    /// As it is drawn.
    pub fn still(q: &Rig) -> Joints {
        let of = frame(q);
        Joints { of, set: vec![Set::STILL; of.bones.len()] }
    }
    fn i(&self, id: u8) -> usize {
        self.of.index(id).unwrap_or_else(|| panic!("there is no joint {id} in it"))
    }
    /// Turned about its own point, so many degrees more.
    pub fn turn(&mut self, id: u8, axis: Vec3, by: f32) -> &mut Self {
        let i = self.i(id);
        self.set[i].turn = (self.set[i].turn * Quat::from_axis_angle(axis.normalize_or(Vec3::Y), by.to_radians())).normalize();
        self
    }
    /// Moved along with whatever it is fixed to.
    pub fn slide(&mut self, id: u8, by: Vec3) -> &mut Self {
        let i = self.i(id);
        self.set[i].by += by;
        self
    }
    /// Swollen, or drawn out: against how it is drawn.
    pub fn size(&mut self, id: u8, by: Vec3) -> &mut Self {
        let i = self.i(id);
        self.set[i].size *= by;
        self
    }
    /// From the drawing to where it is now, for whatever is fixed to that joint.
    pub fn at(&self, id: u8) -> Affine3A {
        self.whole(self.i(id))
    }
    fn whole(&self, i: usize) -> Affine3A {
        let (b, s) = (&self.of.bones[i], &self.set[i]);
        let own = Affine3A::from_translation(b.at + s.by) * Affine3A::from_scale_rotation_translation(s.size, s.turn, Vec3::ZERO) * Affine3A::from_translation(-b.at);
        match b.on { Some(o) => self.whole(o) * own, None => own }
    }
    fn under(&self, i: usize) -> Affine3A {
        self.of.bones[i].on.map_or(Affine3A::IDENTITY, |o| self.whole(o))
    }
    /// Where a point of the drawing has got to that belongs to that joint.
    pub fn point(&self, id: u8, p: [f32; 3]) -> Vec3 {
        self.at(id).transform_point3(p.into())
    }
    /// Where the joint itself is.
    pub fn pivot(&self, id: u8) -> Vec3 {
        let i = self.i(id);
        self.whole(i).transform_point3(self.of.bones[i].at)
    }
    /// The joint in the space of the machine, as a place to hold something by: its own point at nought, and turned as it is.
    pub fn grip(&self, id: u8) -> Affine3A {
        let i = self.i(id);
        let m = self.whole(i);
        Affine3A::from_rotation_translation(Quat::from_mat3a(&m.matrix3).normalize(), m.transform_point3(self.of.bones[i].at))
    }
    /// All of them at once, in the order in which they are drawn, from the drawing to where they are: for whoever has to move forty machines before the next picture.
    pub fn all(&self, out: &mut Vec<Affine3A>) {
        out.clear();
        for (b, s) in self.of.bones.iter().zip(&self.set) {
            let own = Affine3A::from_translation(b.at + s.by) * Affine3A::from_scale_rotation_translation(s.size, s.turn, Vec3::ZERO) * Affine3A::from_translation(-b.at);
            // (whatever it is fixed to was drawn before it)
            let m = match b.on { Some(o) => out[o] * own, None => own };
            out.push(m);
        }
    }
    /// Which of them a joint is.
    pub fn number(&self, id: u8) -> Option<usize> {
        self.of.index(id)
    }
    /// Every joint, from its own point to where it is, in the space of whatever it is fixed to: as whoever draws it wants it.
    pub fn local(&self, i: usize) -> Affine3A {
        let (b, s) = (&self.of.bones[i], &self.set[i]);
        let base = b.on.map_or(b.at, |o| b.at - self.of.bones[o].at);
        Affine3A::from_scale_rotation_translation(s.size, s.turn, base + s.by)
    }

    /// Point a joint at something: `along` is which way it looks as it is drawn.
    pub fn aim(&mut self, id: u8, along: Vec3, to: Vec3, k: f32) -> &mut Self {
        let i = self.i(id);
        let up = self.under(i);
        let from = up.transform_point3(self.of.bones[i].at + self.set[i].by);
        let way = up.inverse().transform_vector3(to - from).normalize_or(along);
        self.set[i].turn = self.set[i].turn.slerp(Quat::from_rotation_arc(along.normalize_or(Vec3::Y), way), k);
        self
    }
    /// Turn a joint as something is turned in the space of the machine.
    pub fn face(&mut self, id: u8, turn: Quat, k: f32) -> &mut Self {
        let i = self.i(id);
        let up = Quat::from_mat3a(&self.under(i).matrix3).normalize();
        self.set[i].turn = self.set[i].turn.slerp((up.inverse() * turn).normalize(), k).normalize();
        self
    }
    /// An arm of two lengths puts its hand there: the shoulder, the elbow and the wrist, each fixed to the one before, and which way the
    /// elbow goes. Says how far it falls short, texels: it does not grow.
    pub fn reach(&mut self, [a, b, c]: [u8; 3], to: Vec3, elbow: Vec3) -> f32 {
        let (ia, ib, ic) = (self.i(a), self.i(b), self.i(c));
        let (pa, pb, pc) = (self.of.bones[ia].at, self.of.bones[ib].at, self.of.bones[ic].at);
        let up = self.under(ia).inverse();
        let from = pa + self.set[ia].by;
        let d = up.transform_point3(to) - from;
        let (l1, l2) = ((pb - pa).length(), (pc - pb).length());
        let far = d.length();
        let l = far.clamp((l1 - l2).abs() + 0.05, l1 + l2 - 0.02);
        let way = d.normalize_or(Vec3::NEG_Y);
        let hint = up.transform_vector3(elbow);
        let side = (hint - way * hint.dot(way)).normalize_or(way.any_orthonormal_vector());
        // how far along, and how far out, the elbow is
        let x = (l * l + l1 * l1 - l2 * l2) / (2.0 * l);
        let y = (l1 * l1 - x * x).max(0.0).sqrt();
        let mid = way * x + side * y;
        // a length of it, as it is drawn and as it is to be: along it, and which side of it is out
        let frame = |u: Vec3, out: Vec3| {
            let u = u.normalize_or(Vec3::NEG_Y);
            let o = (out - u * out.dot(u)).normalize_or(u.any_orthonormal_vector());
            Mat3::from_cols(u, o, u.cross(o))
        };
        // (as it is drawn it is bent the same way, or it is straight, and then the hint is all there is)
        let bent = { let (u, v) = ((pb - pa).normalize_or(Vec3::NEG_Y), (pc - pa).normalize_or(Vec3::NEG_Y)); let o = u - v * u.dot(v); if o.length() > 0.04 { o } else { hint } };
        let q1 = Quat::from_mat3(&(frame(mid, side) * frame(pb - pa, bent).transpose())).normalize();
        let q2 = Quat::from_mat3(&(frame(way * l - mid, side) * frame(pc - pb, bent).transpose())).normalize();
        self.set[ia].turn = q1;
        self.set[ib].turn = (q1.inverse() * q2).normalize();
        far - l
    }
    /// A ram between two points, each of them fixed to something else: the sleeve looks at the one and the rod at the other, and it is as
    /// long as they are apart. Both are drawn about their own ends; `along` is which way the sleeve looks as it is drawn.
    pub fn ram(&mut self, sleeve: u8, rod: u8, along: Vec3, a: Vec3, b: Vec3) -> &mut Self {
        for (id, at, to) in [(sleeve, a, b), (rod, b, a)] {
            let i = self.i(id);
            let up = self.under(i).inverse();
            self.set[i].by = up.transform_point3(at) - self.of.bones[i].at;
            let way = up.transform_vector3(to - at).normalize_or(along);
            self.set[i].turn = Quat::from_rotation_arc(if id == sleeve { along } else { -along }, way);
        }
        self
    }
    fn between(&self, o: &Joints, k: f32) -> Joints {
        Joints { of: self.of, set: self.set.iter().zip(&o.set).map(|(a, b)| a.between(*b, k)).collect() }
    }
}

// ---------------------------------------------------------------------------------------- what flies off it

/// What can be seen to come out of a machine, besides somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stuff {
    /// off a wheel, a blade, a torch: they fly along `way` and fall
    Sparks,
    /// current, from there to the end of `way`
    Arc,
    Steam,
    Smoke,
    /// what goes up over a fire
    Embers,
    Flame,
    /// metal that runs: from there to the end of `way`, so thick
    Molten,
    /// oil, black or red
    Drip,
    /// a jet of water
    Jet,
    Dust,
    /// bits of somebody
    Shards,
    /// nothing but light: how far it reaches is the length of `way`
    Glow,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fx {
    pub what: Stuff,
    pub at: Vec3,
    pub way: Vec3,
    /// 0..1 and past it: how much of it
    pub much: f32,
    pub hue: u32,
}

/// Something one hears of it: how far through a beat, what, and how loud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard(pub f32, pub &'static str, pub f32);

// ---------------------------------------------------------------------------------------- a rig

/// Where something comes in or goes out: a point, and which way it goes on from there. In the machine's own space.
///
/// What is handed over is in the same place before and after: by the first port whatever comes in is there when the first beat begins, the end of
/// its neck if it is somebody or a head, its middle if it is anything else, upright and looking to -z; and whatever a beat `Gives` away is
/// at that port, the same way, when it is given. On the rail one hangs with the end of the neck 90 texels over the floor (140 on the floor where they
/// are broken up, for there they are let down into things); whoever is longer than most hangs higher than any port says, by `Cargo::lift`. Under the
/// rail runs a belt, with its surface at 26.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Port {
    pub at: [f32; 3],
    pub way: [f32; 3],
}

/// One of the things a machine can be told to do.
pub struct Way {
    /// what it says on the button, in two or three words
    pub calls: &'static str,
    /// and what whoever presses it is told about that
    pub says: &'static str,
    /// everything it does with whatever it has been given, from beginning to end: never twice the same if the dice say so
    pub plan: fn(&Cargo, &mut Rng) -> Vec<Beat>,
}

/// What a kind of machine does besides standing there.
pub struct Rig {
    pub kind: u16,
    /// who draws it: the same hand as in the table of furniture
    pub draw: props::Build,
    /// what whoever works it calls it
    pub calls: &'static str,
    /// and one sentence about it, for whoever looks at it
    pub says: &'static str,
    /// what it can be told to do. The first of them is what it does if nobody says anything
    pub ways: &'static [Way],
    /// how its joints stand. It is handed them as they are drawn. Nobody has to see to it that one beat ends where the next begins
    pub pose: fn(&Cue, &mut Joints),
    /// where that puts what is in one of its hands; nothing, if that hand never has anything
    pub hold: fn(&Cue, &Joints, u8) -> Option<Grip>,
    pub fx: fn(&Cue, &Joints, &mut Vec<Fx>),
    /// what whoever is in it makes of that
    pub feels: fn(&Beat) -> Touch,
    /// what one hears while it is at that
    pub heard: fn(&Beat) -> &'static [Heard],
    /// what it sounds like for as long as it is going
    pub hum: Option<(&'static str, f32)>,
    /// how many places there are in it where somebody stays, if it is one of those: hand by hand, `hold` says where they are
    pub places: u8,
    /// by the first of them things come in, and by the others they go out
    pub ports: &'static [Port],
    /// what of it one walks into: boxes, low corner and high corner. None, and it is the whole of what it says it takes up
    pub solid: &'static [[f32; 6]],
}
pub fn no_hold(_: &Cue, _: &Joints, _: u8) -> Option<Grip> {
    None
}
pub fn no_fx(_: &Cue, _: &Joints, _: &mut Vec<Fx>) {}
pub fn unheard(_: &Beat) -> &'static [Heard] {
    &[]
}
pub fn unfelt(_: &Beat) -> Touch {
    Touch::Nothing
}

/// The rig of a kind of furniture, if it is that sort of thing.
pub fn of(kind: u16) -> Option<&'static Rig> {
    static BY: OnceLock<rustc_hash::FxHashMap<u16, &'static Rig>> = OnceLock::new();
    BY.get_or_init(|| all().map(|r| (r.kind, r)).collect()).get(&kind).copied()
}
/// All of them.
pub fn all() -> impl Iterator<Item = &'static Rig> {
    super::rigs::ALL.iter().flat_map(|v| v.iter())
}
/// How long it takes from one beat to be wholly in the next, seconds: nothing in a machine is anywhere from one moment to the next.
const BLEND: f32 = 0.38;
/// And from the last of them back to where it rests. It has all the time there is.
pub const REST: f32 = 1.4;

impl Rig {
    /// How its joints stand at that moment, whatever it did just before.
    pub fn posed(&self, c: &Cue) -> Joints {
        let at = |c: &Cue| {
            let mut j = Joints::still(self);
            (self.pose)(c, &mut j);
            j
        };
        let now = at(c);
        let k = c.into.unwrap_or(c.since()) / if c.is(IDLE) { REST } else { BLEND.min(c.beat.secs * 0.45).max(0.02) };
        if k >= 1.0 || c.was == c.beat && c.before.is_none() {
            return now;
        }
        let b = c.before.unwrap_or(Before { was: c.was, k: 1.0, dice: c.dice, load: c.load });
        at(&Cue { beat: c.was, was: b.was, before: None, k: b.k, dice: b.dice, load: b.load, ..*c }).between(&now, ease(k.clamp(0.0, 1.0)))
    }
    /// Everything it is going to do, and what for: the same for the same dice.
    pub fn planned(&self, way: u8, load: &Cargo, dice: u32) -> Vec<Beat> {
        let Some(w) = self.ways.get(way as usize) else { return vec![] };
        (w.plan)(load, &mut Rng::new(crate::rng::splitmix(dice as u64 ^ (self.kind as u64) << 32 ^ (way as u64) << 56)))
    }
    /// The moment so many seconds into the whole of it, as if nobody stopped it: for looking at.
    pub fn moment(&self, way: u8, load: Cargo, dice: u32, secs: f32) -> Cue {
        let plan = self.planned(way, &load, dice);
        let mut c = Cue { t: secs, now: secs, dice, way, load: Some(load), ..Cue::default() };
        let mut sum = 0.0;
        for (i, b) in plan.iter().enumerate() {
            if secs <= sum + b.secs || i + 1 == plan.len() {
                (c.beat, c.k) = (*b, ((secs - sum) / b.secs).clamp(0.0, 1.0));
                c.was = if i > 0 { plan[i - 1] } else { Beat::new(IDLE, 6.0) };
            }
            // whatever has been done by then has been done
            if sum + b.secs * b.when <= secs {
                if let Some(l) = &mut c.load {
                    l.undergoes(b.does, &mut c.hands);
                }
            }
            sum += b.secs;
            if secs <= sum {
                break;
            }
        }
        c
    }
}

/// So many degrees about x, then y, then z, as `M::r` has it.
pub fn turned(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(glam::EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians())
}
/// The turn that takes one direction to another, and a second as near to a fourth as it will go: a limb lies along the belt, and the fingers point down.
pub fn both(a: Vec3, b: Vec3, to_a: Vec3, to_b: Vec3) -> Quat {
    let frame = |a: Vec3, b: Vec3| {
        let a = a.normalize_or(Vec3::Y);
        let b = (b - a * b.dot(a)).normalize_or(a.any_orthonormal_vector());
        Mat3::from_cols(a, b, a.cross(b))
    };
    Quat::from_mat3(&(frame(to_a, to_b) * frame(a, b).transpose())).normalize()
}
/// A place and a way round, for `Grip::at`.
pub fn place(at: Vec3, turn: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(turn, at)
}
/// Half a turn, as a share of itself: 0 at both ends and 1 in the middle.
pub fn hump(k: f32) -> f32 {
    (k.clamp(0.0, 1.0) * PI).sin()
}

// ---------------------------------------------------------------------------------------- what may be wrong with one

/// Who might be in it: whole, in pieces, small and large, frightened and not there.
fn some(r: &mut Rng) -> Vec<Cargo> {
    let b = Cargo::somebody();
    let big = Cargo { half: Vec3::new(16.0, 42.0, 11.0), shoulder: [12.0, 6.0], hip: [5.0, 32.0], arm: 34.0, leg: 40.0, head: [14.0, 13.0], kilos: 340.0, class: Class::Labor, ..b };
    let mut v = vec![b, big, Cargo { has: 0b00_0011, ..b }, Cargo { has: 0b10_0111, soul: false, awake: false, fear: 0.0, ..b }, Cargo::only_head(), Cargo::a_limb(true)];
    v.push(Cargo { has: 3 | (r.below(16) as u8) << 2, ..b });
    v
}
/// And what there is of them after that, for whatever begins where the others leave off.
fn no_longer_somebody() -> [Cargo; 3] {
    let b = Cargo { has: 0, soul: false, awake: false, fear: 0.0, ..Cargo::somebody() };
    [Cargo { sort: Sort::Loose, half: Vec3::new(8.0, 4.0, 8.0), kilos: 48.0, ..b }, Cargo { sort: Sort::Cube, half: Vec3::splat(11.0), kilos: 62.0, ..b }, Cargo { sort: Sort::Loose, half: Vec3::new(5.0, 3.0, 5.0), kilos: 11.0, ..b }]
}
fn whole(v: &[Beat]) -> f32 {
    v.iter().map(|b| b.secs).sum()
}

/// Everything about a machine that whoever builds one gets wrong: nothing, if it is as it should be. (The tests ask it of all of them, and
/// `examples/rigs.rs` with `check=1` of one.)
pub fn faults(q: &Rig) -> Vec<String> {
    let mut bad: Vec<String> = vec![];
    let mut r = Rng::new(5 ^ q.kind as u64);
    let f = frame(q);
    let d = &DEFS[q.kind as usize];
    let ways = || (0..q.ways.len() as u8).map(|w| (w, q.ways[w as usize].calls));
    let given = |way: u8, r: &mut Rng| { let v = some(r); if v.iter().all(|c| q.planned(way, c, 3).is_empty()) { no_longer_somebody().to_vec() } else { v } };
    // ---- whatever it is given, it knows what to do with it, comes to the end of it, and never does it twice the same way
    for (way, calls) in ways() {
        if calls.is_empty() || q.ways[way as usize].says.is_empty() {
            bad.push("one of its ways does not say what it is".into());
        }
        let mut idle = true;
        for c in given(way, &mut r) {
            let v = q.planned(way, &c, 3);
            if v.is_empty() {
                continue;
            }
            idle = false;
            if !(3.0..240.0).contains(&whole(&v)) || v.iter().any(|b| b.secs < 0.05 || b.what == IDLE || !(0.0..=1.0).contains(&b.when)) {
                bad.push(format!("{calls}: it is {:.0} s about it: {v:?}", whole(&v)));
            }
            // (in what order, not only how long)
            let n = (0..24).map(|d| q.planned(way, &c, d).iter().map(|b| (b.what, b.arg)).collect::<Vec<_>>()).collect::<std::collections::HashSet<_>>().len();
            if n < 4 {
                bad.push(format!("{calls}: it knows only {n} ways of doing it, with {:?} of {:06b}", c.sort, c.has));
            }
            if v != q.planned(way, &c, 3) {
                bad.push(format!("{calls}: it goes by something besides its dice"));
            }
        }
        if idle {
            bad.push(format!("{calls}: nothing it is given is any use to it"));
        }
    }
    // ---- nothing in it is anywhere from one moment to the next, nothing flies off to nowhere, and what it holds goes along
    let jumps = |way: u8, calls: &str, n: usize, c: Cargo, bad: &mut Vec<String>| {
        let dice = 40 + n as u32;
        let secs = whole(&q.planned(way, &c, dice)).max(8.0);
        let mut was: Option<(Vec<Vec3>, [Option<Vec3>; 3])> = None;
        const STEP: f32 = 1.0 / 60.0;
        for i in 0..(secs / STEP) as usize {
            let t = i as f32 * STEP;
            let cue = q.moment(way, c, dice, t);
            let j = q.posed(&cue);
            let v: Vec<Vec3> = f.bones.iter().map(|b| j.pivot(b.id)).collect();
            let g: [Option<Vec3>; 3] = [0, 1, 2].map(|h| (q.hold)(&cue, &j, h).map(|g| Vec3::from(g.at.translation)));
            if v.iter().chain(g.iter().flatten()).any(|p| !p.is_finite() || p.length() > 900.0) {
                return bad.push(format!("{calls}: a joint of it, or what it holds, is nowhere, {t:.2} s into it with dice {dice}"));
            }
            if let Some((w, h)) = &was {
                // (a drop hammer goes at ten metres a second, and nothing goes faster)
                let far = 12.0 * 32.0 * STEP;
                // (what is drawn in to next to nothing may go out at the top and come in again at the bottom)
                let bud = |k: usize| j.whole(k).matrix3.determinant().abs() < 0.02;
                if let Some((k, l)) = w.iter().zip(&v).map(|(a, b)| (*a - *b).length()).enumerate().filter(|x| x.1 > far && !bud(x.0)).max_by(|a, b| a.1.total_cmp(&b.1)) {
                    return bad.push(format!("{calls}: joint {} goes {l:.1} texels between two pictures, {t:.2} s into it with dice {dice}, at beat {} about {}, {:.2} of it", f.bones[k].id, cue.beat.what, cue.beat.arg, cue.k));
                }
                for k in 0..3 {
                    if let (Some(a), Some(b)) = (h[k], g[k]) {
                        if (a - b).length() > far {
                            return bad.push(format!("{calls}: what is in hand {k} goes {:.1} texels between two pictures, {t:.2} s into it with dice {dice}, at beat {} about {}, {:.2} of it", (a - b).length(), cue.beat.what, cue.beat.arg, cue.k));
                        }
                    }
                }
            }
            was = Some((v, g));
        }
    };
    for (way, calls) in ways() {
        for (n, c) in given(way, &mut r).into_iter().enumerate() {
            jumps(way, calls, n, c, &mut bad);
        }
    }
    if q.ways.is_empty() {
        jumps(0, "by itself", 0, Cargo::somebody(), &mut bad);
    }
    // ---- it is in motion for as long as it is at it: no beat of any of them is a picture
    if !f.bones.is_empty() {
        for (way, calls) in ways() {
            for c in [Cargo::somebody(), Cargo::only_head()] {
                let mut from = 0.0;
                for b in &q.planned(way, &c, 9) {
                    let at = |k: f32| { let cue = q.moment(way, c, 9, from + b.secs * k); let j = q.posed(&cue); (j.set.clone(), (q.hold)(&cue, &j, 0)) };
                    let (x, y, z) = (at(0.30), at(0.55), at(0.85));
                    if b.secs > 0.6 && x == y && y == z {
                        bad.push(format!("{calls}: it stands still through beat {} of {:.1} s", b.what, b.secs));
                    }
                    from += b.secs;
                }
            }
        }
        let still = |t: f32| q.posed(&Cue { t, now: t, k: (t / 6.0).fract(), ..Cue::default() }).set;
        if still(1.0) == still(2.3) {
            bad.push("it stands still when it has nothing to do: it is to breathe, or look round, or turn over".into());
        }
    }
    // ---- whatever is handed to it is taken from where it was, and whatever it hands on is where the next one looks for it
    if !q.ports.is_empty() {
        for (way, calls) in ways() {
            for (n, c) in given(way, &mut r).into_iter().enumerate() {
                let plan = q.planned(way, &c, n as u32);
                let mut from = 0.0;
                for (i, b) in plan.iter().enumerate() {
                    let mut look = |t: f32, hand: u8, port: usize, what: &str| {
                        let cue = q.moment(way, c, n as u32, t);
                        let Some(g) = (q.hold)(&cue, &q.posed(&cue), hand) else { return bad.push(format!("{calls}: it has nothing in hand {hand} {what} (beat {} about {}, {:?})", b.what, b.arg, c.sort)) };
                        let Some(p) = q.ports.get(port) else { return bad.push(format!("{calls}: there is no port {port}")) };
                        let l = cue.load.filter(|_| hand == 0 && p.at[1] > 80.0 && p.way[1] == 0.0).map_or(0.0, |l| l.lift());
                        let off = (Vec3::from(g.at.translation) - Vec3::from(p.at) - Vec3::Y * l).length();
                        // (whoever sits in one of its places is there already)
                        if off > 2.5 && !(i == 0 && t < 0.01 && q.places > 0) {
                            bad.push(format!("{calls}: {what} it is {off:.0} texels from port {port}, at {:.0} (beat {} about {}, {:?})", g.at.translation, b.what, b.arg, c.sort));
                        }
                    };
                    if i == 0 {
                        look(0.001, 0, 0, "at the beginning");
                    }
                    if let Does::Gives(h, p) = b.does {
                        look(from + b.secs * b.when - 0.004, h, p as usize, "when it is given away");
                    }
                    from += b.secs;
                }
            }
        }
    }
    // ---- the joints are the same whoever has it, however old and however rich: what goes by them does not ask
    let (mut half, mut top) = (Vec3::ZERO, 0.0f32);
    for c in (0..10u8).filter(|c| d.who >> c & 1 == 1) {
        for t in d.tier.0..=d.tier.1 {
            for fill in [1.0, 0.0] {
                let (still, loose) = props::built(q.draw, c, t, 90 + t as u32, fill);
                let v: Vec<(u8, Vec3)> = loose.iter().filter_map(|(p, _)| if let Motion::Joint(i) = p.how { Some((i, p.at)) } else { None }).collect();
                if v.len() != f.bones.len() || !v.iter().zip(&f.bones).all(|(a, b)| a.0 == b.id && (a.1 - b.at).length() < 0.01) {
                    bad.push(format!("for people {c}, class {t}, filled {fill}, it is put together out of other joints"));
                }
                for p in still.iter().flat_map(|x| x.p).chain(loose.iter().flat_map(|(o, x)| x.iter().flat_map(|q| q.p).map(|v| v + o.at))) {
                    half = half.max(p.abs());
                    top = top.max(p.y);
                }
                let (a, b) = (still.len(), loose.iter().map(|x| x.1.len()).sum::<usize>());
                if a > 4500 || b > 5500 {
                    bad.push(format!("{a} faces that stand still and {b} that move are too many"));
                }
            }
        }
    }
    let big = Vec3::new(half.x * 2.0, top, half.z * 2.0);
    let says = Vec3::from(d.size);
    if (big - says).abs().cmpgt(says * 0.06 + 2.0).any() {
        bad.push(format!("it says it fills {says:.0} and it fills {big:.0} (twice the farthest from the middle, as it is drawn)"));
    }
    if !q.ways.is_empty() && q.says.is_empty() {
        bad.push("nobody says what it is for".into());
    }
    bad.sort();
    bad.dedup();
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything there is to get wrong about them, for all of them.
    #[test]
    fn every_one_of_them_works() {
        let all: Vec<&Rig> = all().collect();
        // (it is a good deal of work, and there are four hands)
        let bad: Vec<String> = std::thread::scope(|s| {
            let v: Vec<_> = (0..4).map(|k| { let all = &all; s.spawn(move || all.iter().skip(k).step_by(4).flat_map(|q| faults(q).into_iter().map(move |f| format!("{}: {f}", q.calls))).collect::<Vec<_>>()) }).collect();
            v.into_iter().flat_map(|v| v.join().expect("it came to the end")).collect()
        });
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Whoever draws one in the table is whoever draws it here; and no two are called the same.
    #[test]
    fn they_are_in_the_table() {
        let mut names = std::collections::HashSet::new();
        for q in all() {
            let d = &DEFS[q.kind as usize];
            assert!(std::ptr::fn_addr_eq(d.build(), q.draw), "the {} is drawn by two hands", q.calls);
            assert!(names.insert(q.calls), "two of them are called {}", q.calls);
        }
    }

    /// An arm puts its hand where it is told, if it is long enough, and says so if it is not; and a ram has one end at each of its ends.
    #[test]
    fn an_arm_gets_there() {
        let f: &'static Frame = Box::leak(Box::new(Frame {
            bones: vec![
                Bone { id: 1, at: Vec3::new(0.0, 60.0, 0.0), on: None },
                Bone { id: 2, at: Vec3::new(0.0, 44.0, -6.0), on: Some(0) },
                Bone { id: 3, at: Vec3::new(0.0, 28.0, 0.0), on: Some(1) },
                Bone { id: 4, at: Vec3::new(5.0, 5.0, 5.0), on: None },
                Bone { id: 5, at: Vec3::new(9.0, 5.0, 5.0), on: None },
            ],
            by: { let mut v = vec![NONE; 256]; for i in 1..=5 { v[i] = i as u8 - 1 } v },
        }));
        let still = Joints { of: f, set: vec![Set::STILL; 5] };
        let mut r = Rng::new(8);
        let mut n = 0;
        for _ in 0..200 {
            let to = Vec3::new(r.range(-30.0, 30.0), r.range(24.0, 90.0), r.range(-30.0, 30.0));
            let mut j = still.clone();
            j.slide(1, Vec3::new(r.range(-9.0, 9.0), 0.0, 2.0));
            let short = j.reach([1, 2, 3], to, Vec3::NEG_Z);
            let off = (j.pivot(3) - to).length();
            assert!(short.abs() > 0.05 || off < 0.1, "{off} off, and {short} short");
            n += (short.abs() < 0.05) as i32;
            // (and neither length of it has changed)
            assert!(((j.pivot(2) - j.pivot(1)).length() - 17.088).abs() < 0.01 && ((j.pivot(3) - j.pivot(2)).length() - 17.088).abs() < 0.01);
            let (a, b) = (j.pivot(3), Vec3::new(0.0, 5.0, 0.0));
            j.ram(4, 5, Vec3::X, a, b);
            assert!((j.pivot(4) - a).length() < 0.01 && (j.pivot(5) - b).length() < 0.01);
            assert!((j.at(4).transform_vector3(Vec3::X).normalize() - (b - a).normalize()).length() < 0.01);
        }
        assert!(n > 60, "{n}");
    }
}
