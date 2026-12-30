//! Somebody whom a machine has hold of.
//!
//! Whatever has them is stronger than they are. One thing has them for good, by the bottom of the spine or by the end of the neck, and that is
//! exactly where it says (`Hold::seat`): they stand on nothing, they are hung up by it (`Animator::node`). Other joints of theirs may be clamped
//! besides (`Pin`): a wrist, a knee, the neck. Those are brought to their places last of all, when every motor has had its say, for a clamp
//! does not ask a motor. The shoulders, the back and at the very last the seat give as far as they have to, so that two hands
//! that are held too far apart for them are both held.
//!
//! What is not clamped is still theirs. With nothing in it a limb is two weights on two strings (`Swing`). With something in it, it does what
//! it can, one thing after another and never the same twice running (`Bout`): wrenches at a cuff, kicks, draws its knees up, runs on air, tries with
//! the free hand to get the other one loose, holds it out against whatever is coming, shivers, or hangs there and listens. How often, how hard, and
//! which of it, is a matter of what they are (`MANNERS`), of what they feel, and of how much of it there is left in them (`Hold::fight`). Every
//! goal is carried out by the works of the part that has to do it, as everywhere (`servo`).
//!
//! `Hold` is what somebody else says, in the world's metres, once for every picture (`Animator::held_by`); nobody who is not told has any of this.
//! A limb that has come off goes on hanging from whatever took it (`Shed`): in the turn and the bend it had on them, and then as such a thing hangs.

use super::gait::Way;
use super::habit::{self, bearing, Fear, Habit};
use super::ik::{clamp_rot, folds, limb};
use super::common;
use super::own::{self, Place, Told};
use super::servo::{drifts, Fuse, Make};
use super::*;
use crate::droid::{Class, Lump, Seat};
use crate::rng::hash01;
use bloom_mill::body::{Ask, Mask};
use glam::Affine3A;

// ------------------------------------------------------------------------------------------ what one is told

/// A joint of theirs, or a place beside it, that is held fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pin {
    /// the joint, and how far from it the place is, in the joint's own directions: texels
    pub on: B,
    pub off: Vec3,
    /// where it is held: metres, in the world
    pub at: Vec3,
    /// 0 hardly .. 1 whatever anybody does about it
    pub firm: f32,
}
/// How something has hold of somebody at this moment. All of it in the world, metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Hold {
    /// where the bottom of their spine is, and which way it stands: y up along the back, -z where they look
    pub seat: Affine3A,
    /// it is the end of the neck that is there, and not the bottom of the spine
    pub neck: bool,
    pub pins: Vec<Pin>,
    /// how much life there is in whatever is not held: 0 it hangs like washing .. 1 they do all they can
    pub fight: f32,
    /// what they cannot help looking at
    pub sees: Option<Vec3>,
    /// how far they have been folded up, 0 .. 1: that is done to them, and not by them
    pub fold: f32,
    /// how much play there is in what has their wrists and their ankles, metres, in the order of `Seat::LIMBS`: so far from where it is held a joint can be. None: a cuff that is bolted on
    pub play: [f32; 4],
    /// how far the seat gives when they draw themselves up, or let themselves down, metres
    pub lifts: f32,
    /// how high the floor is that they have under their feet, if there is one: a foot that is held close to it stands on it
    pub floor: Option<f32>,
    /// how far their hands are shut, left and right, whatever they want with them: 0 open .. 1 a fist
    pub fist: [Option<f32>; 2],
    /// parts in which nothing hears them any more, a bit for each (`droid::Seat`): those hang, whatever the rest of them does
    pub numb: u8,
    /// what is done to their face (`mask`); where it turns their eyes to is in the world as well
    pub mask: Mask,
    /// something that somebody wants of them, or that they have been said to be doing: they do that next, and it is seen
    pub asks: Option<Ask>,
    /// how their arms are bent, joint by joint, theirs left and right: elbow, wrist (towards the palm), fingers, thumb, degrees. That is done to them, it stays as it is, and it goes before `fist`; an
    /// elbow whose wrist is held bends as it must. What is `None` is theirs
    pub bent: [[Option<f32>; 4]; 2],
    /// where the palms of their hands are turned to, left and right: that way, in the world, and how much of the way there; the forearm goes along with it
    pub palm: [Option<(Vec3, f32)>; 2],
    /// they sit on something, 0 .. 1: their thighs lie on it, level, the knees together, and their skirt over their knees
    pub sits: f32,
    /// their elbows are up and out, 0 .. 1, as far as something has their wrists: whoever leans far over a table does not go through the edge of it
    pub elbows: f32,
}
impl Hold {
    fn numb(&self, s: Seat) -> bool {
        self.numb & 1 << s.i() != 0
    }
}
impl Default for Hold {
    fn default() -> Hold {
        Hold { seat: Affine3A::from_translation(Vec3::Y), neck: false, pins: vec![], fight: 0.0, sees: None, fold: 0.0, play: [0.0; 4], lifts: 0.0, floor: None, fist: [None; 2], numb: 0, mask: Mask::default(), asks: None, bent: [[None; 4]; 2], palm: [None; 2], sits: 0.0, elbows: 0.0 }
    }
}

// ------------------------------------------------------------------------------------------ what they do about it

/// One thing that somebody does who is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Effort {
    /// hangs still and listens
    Listen,
    /// throws the whole of its weight against one cuff, and again
    Wrench,
    /// bends back like a bow
    Arch,
    /// draws the knees up and the head in
    Curl,
    /// kicks out at whatever is there
    Kick,
    /// runs, and there is nothing under it to run on
    Run,
    /// turns this way and that to get out from under it
    Twist,
    Shudder,
    /// one hand is free, and sees to whatever has the other
    Pry,
    /// holds a hand out against what is coming
    Ward,
    // ---- (from here on they are told, and told anew every time: `common`)
    /// what only this one does (`habit`)
    Own,
    /// a hand towards whoever hangs next to them
    Reach,
    /// tries to see what is behind them
    Behind,
    /// does not breathe, before a gate
    Hush,
    /// goes slack all at once, and comes back with a start
    Slack,
    /// hears something, and would like to know where that was
    Hark,
    /// makes itself fast, everywhere it can
    Brace,
    /// leans out to see past the one before them
    Crane,
    /// something that has been asked of them (`Hold::asks`). Nobody does that by themselves
    Asked,
}
const EFFORTS: [Effort; KINDS] = [
    Effort::Listen, Effort::Wrench, Effort::Arch, Effort::Curl, Effort::Kick, Effort::Run, Effort::Twist, Effort::Shudder, Effort::Pry, Effort::Ward,
    Effort::Own, Effort::Reach, Effort::Behind, Effort::Hush, Effort::Slack, Effort::Hark, Effort::Brace, Effort::Crane, Effort::Asked,
];
const KINDS: usize = 19;
impl Effort {
    /// Those that are told, and by whom. (Of its own: whoever is asked.)
    fn told(self) -> Option<Option<Told>> {
        use super::common as c;
        Some(match self {
            Effort::Own | Effort::Asked => None,
            Effort::Reach => Some(c::reach),
            Effort::Behind => Some(c::behind),
            Effort::Hush => Some(c::hush),
            Effort::Slack => Some(c::slack),
            Effort::Hark => Some(c::hark),
            Effort::Brace => Some(c::brace),
            Effort::Crane => Some(c::crane),
            _ => return None,
        })
    }
}

/// How those of a class go about it.
struct Manner {
    /// how likely each of `EFFORTS` is (the first is seen to by `rest`)
    does: [f32; KINDS],
    /// seconds one of them takes, and seconds from one to the next when they are doing all they can
    long: f32,
    rest: f32,
    /// how often in a second whatever goes to and fro does
    hz: f32,
    /// how far they go in it, for the trunk and for the limbs
    far: [f32; 2],
    /// how much they shiver, degrees
    shiver: f32,
    /// how a limb gets to where it is thrown: swings a second, how soon they die down, and the most degrees in a second
    limb: [f32; 3],
}
/// How far a thigh goes from hanging straight down, under a skirt, and a shin: outwards, ahead and back, radians.
const HEM: [[f32; 3]; 2] = [[0.15, 0.32, 0.26], [0.20, 0.34, 0.80]];
/// The way a leg goes, held back to that. `base`: how the hips are turned; `side`: -1 the left one, 1 the right.
fn under_the_hem(base: Quat, side: f32, way: Vec3, most: &[f32; 3]) -> Vec3 {
    let w = base.inverse() * way;
    let out = (w.x * side).atan2(-w.y).clamp(-0.10, most[0]);
    let ahead = (-w.z).atan2(-w.y).clamp(-most[2], most[1]);
    base * Vec3::new(side * out.tan(), -1.0, -ahead.tan()).normalize()
}
/// In the order of `Class`.
const MANNERS: [Manner; 5] = [
    // one thing after another, each at one speed, each to its end: it is trying them all
    Manner { does: [0.0, 3.0, 0.3, 0.4, 0.9, 0.1, 1.3, 0.0, 2.2, 1.0, 0.0, 0.3, 0.7, 0.1, 0.4, 0.8, 0.8, 0.5, 0.0], long: 1.5, rest: 0.8, hz: 1.0, far: [0.85, 0.9], shiver: 0.0, limb: [7.0, 1.0, 190.0] },
    // in no hurry; and then with everything there is, all of a piece
    Manner { does: [0.0, 2.0, 1.8, 0.6, 0.7, 0.1, 2.0, 0.4, 2.4, 0.9, 0.0, 0.8, 1.0, 0.5, 0.9, 0.6, 0.3, 1.1, 0.0], long: 1.8, rest: 1.1, hz: 0.9, far: [1.15, 0.95], shiver: 0.5, limb: [2.8, 0.95, 460.0] },
    // everything at once, quick, and over before it has done any good
    Manner { does: [0.0, 1.3, 0.8, 1.6, 2.0, 2.2, 1.3, 1.6, 1.6, 2.0, 0.0, 1.0, 1.1, 0.8, 0.4, 0.9, 0.9, 0.8, 0.0], long: 0.95, rest: 0.40, hz: 2.4, far: [1.0, 1.1], shiver: 1.5, limb: [5.4, 0.62, 900.0] },
    // slow to begin, and then the whole machine hears of it
    Manner { does: [0.0, 3.6, 1.3, 0.4, 1.0, 0.0, 2.4, 0.0, 0.8, 0.4, 0.0, 0.2, 0.4, 0.0, 1.2, 0.3, 1.2, 0.3, 0.0], long: 2.4, rest: 1.0, hz: 0.65, far: [1.0, 0.8], shiver: 0.0, limb: [1.6, 0.66, 170.0] },
    Manner { does: [0.0, 1.5, 0.3, 0.6, 1.3, 0.8, 2.4, 1.0, 1.0, 0.9, 0.0, 0.4, 1.3, 0.1, 0.4, 1.1, 0.5, 1.2, 0.0], long: 1.1, rest: 0.6, hz: 1.7, far: [0.9, 1.0], shiver: 0.7, limb: [5.0, 0.85, 300.0] },
];

/// Of something that is told: that nobody has begun with it yet. (`Bout::much`)
const TOLD: f32 = -1.0;

/// What they are in the middle of.
#[derive(Clone, Copy, Debug)]
struct Bout {
    what: Effort,
    /// the how manieth it is; how far into it they are, and how long it goes on, seconds
    n: i64,
    t: f32,
    long: f32,
    /// -1 to the left, 1 to the right; and how much of it there is
    side: f32,
    much: f32,
}

/// What all of it comes to this instant. Degrees, as clips have them: forward, right shoulder back, right side down.
#[derive(Clone, Copy, Debug, Default)]
struct Want {
    hips: [f32; 3],
    back: [f32; 3],
    head: [f32; 3],
    shrug: [f32; 2],
    /// arms and legs, left and right, each: out from the side, ahead, turned in, bent
    limb: [[f32; 4]; 4],
    /// fists closed 0..1, toes pointed, degrees
    end: [f32; 4],
    /// a hand that has been sent somewhere: where its wrist is to be, the way its fingers point and its palm looks (their own space), and how much of that is so
    sent: [Option<(Vec3, Vec3, Vec3, f32)>; 2],
    /// which way the elbow or the knee of a limb that is held is pushed besides
    flare: [f32; 4],
    /// shaking, degrees
    jitter: f32,
    /// shoulders ahead, degrees; how each hand is turned (`own::wrist_of`); a thumb that does something else than the fingers, and how much of that is so
    round: [f32; 2],
    wrist: [[f32; 3]; 2],
    thumb: [(f32, f32); 2],
    /// how far down they let themselves, texels; or up
    sinks: f32,
    /// how much each leg makes of what gives in a strap round an ankle, 0 .. 1
    kicks: [f32; 2],
    /// what whatever they hang in hears of it
    tug: Tug,
}
/// What whoever hangs there does to whatever they hang in, at this moment: whoever draws the frame has it give and swing as this says. So a cuff is pulled at when they pull at it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tug {
    /// how hard at each of their cuffs, 0 .. 1, left and right
    pub cuff: [f32; 2],
    /// how they throw their weight about, ahead and to their right: metres a second squared (`bloom_mill::ride::Swing` takes it as it is)
    pub weight: [f32; 2],
    /// how far round they have turned themselves, frame and all: degrees, to their right
    pub turn: f32,
}

/// A limb, between one picture and the next: where its weights are in the world, and what its works have made of what it was told.
#[derive(Clone, Copy, Debug, Default)]
struct Swing {
    live: bool,
    /// elbow and wrist, or knee and ankle; where they were a moment ago, and where the whole was hung up
    p: [Vec3; 2],
    was: [Vec3; 2],
    from: Vec3,
    /// how it is held by its own works, as in `Want::limb`, and how fast that changes
    a: [f32; 4],
    v: [f32; 4],
    /// what its elbow or its knee turns about, against what the limb is on: from there it folds the way a right hand closes
    hinge: Vec3,
    /// a hand that has been sent somewhere, on its way there
    to: Follow<Vec3>,
    sent: Follow<f32>,
    /// which way its two bones went a moment ago, against what it is on
    way: [Vec3; 2],
}

/// All that is remembered of it.
#[derive(Clone, Debug)]
pub(super) struct Grip {
    hold: Hold,
    /// from their own space to the world, metres
    node: Affine3A,
    fresh: bool,
    clock: f32,
    seed: u64,
    bout: Bout,
    /// what there is in them to hold themselves up with, and to do all that with, 0..1
    tone: Follow<f32>,
    vigour: Follow<f32>,
    want: Want,
    limb: [Swing; 4],
    /// from where all that hangs is measured, in the world: somewhere near by, for far out there are no fractions of a millimetre left
    near: Vec3,
    /// the back and the head hear of it when whatever holds them moves: turns, radians
    sag: Wobble,
    nod: Wobble,
    seat: Vec3,
    speed: Vec3,
    yaw: f32,
    /// how each joint of the back was turned; how far it has had to give, over what they would have done with it; and how far the seat has, texels
    back: [Quat; 7],
    gave: [Quat; 7],
    slip: Vec3,
    /// they have only just been seized: how they were, where that was, and how long ago
    from: Option<(Box<Pose>, Affine3A)>,
    since: f32,
    /// for how long there has been nothing left of them but a head, seconds
    alone: Option<f32>,
    /// it has just hurt: how much, and how long ago; and how much it hurt altogether when they were last asked
    ache: (f32, f32),
    pain: f32,
    /// a look at something else: until when, and what
    glance: (f32, usize),
    /// they have heard that something comes, and have done something about it
    warned: bool,
    asked: Option<Ask>,
    /// how many other things they have done since they last did what only they do
    others: u8,
    /// they kneel on whatever they have been set down on, and sit on their heels: so high the floor is in their own space, texels
    kneels: Option<f32>,
}

/// The joints that give when somebody is held who has not the measurements for it: the back, and the two shoulders.
const BACK: [B; 7] = [B::Pelvis, B::Spine, B::Chest, B::Neck, B::Head, B::ClavL, B::ClavR];
/// What each is on, by its place in that list; how far it will go at all, degrees; and how little it likes to.
const ON: [usize; 7] = [0, 0, 1, 2, 3, 2, 2];
const GIVES: [(f32, f32); 7] = [(17.0, 60.0), (54.0, 6.0), (54.0, 4.0), (50.0, 4.0), (50.0, 4.0), (30.0, 0.5), (30.0, 0.5)];

/// How long it takes somebody to get from how they were into whatever has them, and out of it again, seconds.
const SEIZED: f32 = 0.26;
const LET_GO: f32 = 0.45;

/// A place of the body that has to be at a place, or no further from it than so much, and no nearer.
#[derive(Clone, Copy, Debug)]
struct Aim {
    /// which of `BACK` it goes with, and where on it
    on: usize,
    off: Vec3,
    at: Vec3,
    least: f32,
    most: f32,
    /// how fast it is held, 0..1
    firm: f32,
}
impl Aim {
    /// What is missing.
    fn short(&self, p: Vec3) -> Vec3 {
        let d = self.at - p;
        let l = d.length();
        if l > self.most { d * (1.0 - self.most / l) } else if l < self.least { d * (1.0 - self.least / l.max(1e-3)) } else { Vec3::ZERO }
    }
}

/// From one direction to another, but no more than so many radians of the way.
fn towards(a: Vec3, b: Vec3, most: f32) -> Vec3 {
    if a.angle_between(b) <= most {
        return b;
    }
    let axis = a.cross(b);
    let axis = if axis.length_squared() > 1e-6 { axis } else { a.any_orthogonal_vector() };
    Quat::from_axis_angle(axis.normalize(), most) * a
}
/// So much of the way from one direction to another.
fn part_way(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    if k >= 1.0 { b } else if k <= 0.0 { a } else { towards(a, b, a.angle_between(b) * k).normalize_or(b) }
}
/// Without whatever of it goes along `u`.
fn beside(a: Vec3, u: Vec3) -> Vec3 {
    a - u * a.dot(u)
}
/// Which way the elbow or the knee of a limb stands out whose end is held by something, when it points along `line`; against what the limb is on.
fn stands_out(arm: bool, side: f32, line: Vec3, flare: f32) -> Vec3 {
    if arm {
        // (back and down; and out to the side, when the whole arm goes up)
        let up = ease((line.y - 0.1) / 0.5);
        Vec3::new(side * 0.50, -0.55, 0.62).lerp(Vec3::new(side * 0.95, -0.25, 0.25), up) + Vec3::Z * flare
    } else {
        Vec3::new(side * (0.10 + 0.35 * flare), 0.15 + 1.2 * (-line.z).max(0.0), -1.0)
    }
}

fn nowhere(_: f32, _: f32, y: f32) -> (f32, Vec3) {
    (y - 60.0, Vec3::Y)
}
/// There is no ground under whoever is held.
static NOWHERE: fn(f32, f32, f32) -> (f32, Vec3) = nowhere;

/// Up in the first part of it, down in the last.
fn swell(u: f32, up: f32, down: f32) -> f32 {
    ease(u / up.max(1e-3)) * (1.0 - ease((u - (1.0 - down)) / down.max(1e-3)))
}
/// Uneven shaking, about -1 .. 1.
fn shakes(t: f32, hz: f32, k: f32) -> f32 {
    let w = hz * TAU;
    ((t * w + k * 1.7).sin() + 0.6 * (t * w * 1.37 + k * 2.9).sin()) * 0.7
}
/// Folded up as small as somebody goes: knees to the chest, arms before the shins, the face looking out over them. (`bloom_mill::squash::folded` has the same.)
fn ball(b: B) -> Option<Quat> {
    let of = |d: f32| rx(-d);
    Some(match b {
        B::Pelvis => of(-6.0),
        B::Spine | B::Chest => of(60.0),
        B::Neck => of(-59.0),
        B::Head => of(-56.0),
        B::ClavL | B::ClavR => Quat::IDENTITY,
        B::ThighL => rz(-4.0) * rx(135.0),
        B::ThighR => rz(4.0) * rx(135.0),
        B::ShinL | B::ShinR => rx(-155.0),
        B::FootL | B::FootR => rx(26.0),
        B::UArmL => rz(-28.0) * rx(97.0),
        B::UArmR => rz(28.0) * rx(97.0),
        B::FArmL => ry(-60.0) * rx(150.0),
        B::FArmR => ry(60.0) * rx(150.0),
        B::HandL | B::HandR => Quat::IDENTITY,
        _ => return None,
    })
}
/// The bones of a limb, in the order of `Seat::LIMBS`: what it is on, its two joints and its end.
fn bones(i: usize) -> [B; 4] {
    match i {
        0 => [B::ClavL, B::UArmL, B::FArmL, B::HandL],
        1 => [B::ClavR, B::UArmR, B::FArmR, B::HandR],
        2 => [B::Pelvis, B::ThighL, B::ShinL, B::FootL],
        _ => [B::Pelvis, B::ThighR, B::ShinR, B::FootR],
    }
}
fn side_of(i: usize) -> f32 {
    if i % 2 == 0 { -1.0 } else { 1.0 }
}
/// The two bones of a limb that stands out from the side, ahead, turned in and bent by so many degrees, against whatever it is on.
fn laid_out(i: usize, a: &[f32; 4]) -> (Quat, Quat) {
    let side = side_of(i);
    if i < 2 { (rz(side * a[0]) * rx(a[1]) * ry(side * a[2]), rx(a[3])) } else { (rz(side * a[0]) * rx(a[1]) * ry(-side * a[2]), rx(-a[3])) }
}

impl Grip {
    /// Is there a seat under them?
    pub(super) fn sits(&self) -> bool {
        self.hold.sits > 0.5
    }
    /// Do they sit on their own heels, and how high is what they kneel on, in their own space?
    pub(super) fn kneels(&self) -> Option<f32> {
        self.kneels
    }
    /// What is wanted of them, once: until something else is wanted, or for a while nothing.
    pub(super) fn asked_now(&mut self) -> Option<Ask> {
        if self.hold.asks == self.asked { return None; }
        self.asked = self.hold.asks;
        self.asked
    }
}
impl Swing {
    /// What the works of the part make of where it is told to be.
    fn motor(&mut self, goal: &[f32; 4], [hz, damp, fast]: [f32; 3], ill: f32, dt: f32) {
        let (w, damp, fast) = (hz * TAU * (1.0 - 0.35 * ill), damp * (1.0 - 0.25 * ill), fast * (1.0 - 0.45 * ill));
        let n = (dt * 120.0).ceil().clamp(1.0, 14.0);
        let h = dt / n;
        for _ in 0..n as i32 {
            for k in 0..4 {
                let c = 1.0 + 2.0 * h * damp * w + h * h * w * w;
                self.v[k] = ((self.v[k] + (goal[k] - self.a[k]) * h * w * w) / c).clamp(-fast, fast);
                self.a[k] += self.v[k] * h;
            }
        }
    }
}

/// How a limb falls: two weights on two strings in the world, with so much strength in it as brings it to where it is wanted.
struct Fall<'a> {
    /// where it is hung up, now; how whatever it is on is turned; how long its bones are; metres
    root: Vec3,
    base: Quat,
    long: [f32; 2],
    side: f32,
    arm: bool,
    /// where its works want its two ends, and how hard, a second
    want: [Vec3; 2],
    pull: f32,
    /// what keeps it out of the rest of them
    out: &'a dyn Fn(Vec3) -> Vec3,
}
impl Fall<'_> {
    /// Which way it folds when it points along `u`: carried round with it from how it hangs.
    fn fold(&self, u: Vec3) -> Vec3 {
        let l = self.base.inverse() * u;
        let q = if l.y > 0.999 { Quat::from_rotation_x(PI) } else { Quat::from_rotation_arc(Vec3::NEG_Y, l) };
        self.base * (q * if self.arm { Vec3::NEG_Z } else { Vec3::Z })
    }
    /// As far as a hip or a shoulder goes.
    fn within(&self, u: Vec3) -> Vec3 {
        let l = self.base.inverse() * u;
        let out = l.x * self.side;
        if self.arm {
            // (not behind the back, and not through the chest)
            let l = Vec3::new(out.max(-0.52 - 0.3 * (-l.z).max(0.0)) * self.side, l.y, l.z.min(0.72));
            return self.base * l.normalize_or(Vec3::NEG_Y);
        }
        let deep = l.y.hypot(l.z);
        let ahead = (-l.z).atan2(-l.y).clamp(-0.36, 2.25);
        let out = out.clamp(-0.22, 0.74);
        let deep = if deep > 1e-3 { (1.0 - out * out).sqrt() } else { 0.0 };
        self.base * Vec3::new(out * self.side, -ahead.cos() * deep, -ahead.sin() * deep).normalize_or(Vec3::NEG_Y)
    }
    /// Out of whatever is in the way, but not at one bound.
    fn clear(&self, p: Vec3) -> Vec3 {
        p + ((self.out)(p) - p).clamp_length_max(0.022)
    }
    fn step(&self, s: &mut Swing, dt: f32) {
        // (nothing of anybody goes faster than that, by itself or with all its strength: metres in one of these steps)
        const FAST: f32 = 0.05;
        let n = (dt * 150.0).ceil().clamp(1.0, 18.0);
        let h = dt / n;
        let from = s.from;
        // (a joint has some stiffness in it, even when there is nobody there)
        let keep = (-(1.5 + 5.0 * (self.pull / 26.0).min(1.0)) * h).exp();
        let near = 1.0 - (-self.pull * h).exp();
        // (what has been bent further than it goes comes back, and does not snap)
        let back = 8.0 * h;
        let along = |v: Vec3| { let u = v.normalize_or(Vec3::NEG_Y); towards(u, self.within(u), back) };
        for k in 0..n as i32 {
            let root = from.lerp(self.root, (k + 1) as f32 / n);
            for i in 0..2 {
                let v = (s.p[i] - s.was[i]) * keep;
                // (and a joint that hardly moves any more stops)
                let v = v * (1.0 - 0.16 * h * h / v.length().max(1e-9)).max(0.0);
                s.was[i] = s.p[i];
                let p = s.p[i] + v + Vec3::NEG_Y * 9.8 * h * h;
                s.p[i] += (p.lerp(self.want[i] + root - self.root, near) - s.p[i]).clamp_length_max(FAST);
            }
            let fell = s.p;
            for _ in 0..3 {
                s.p[0] = root + along(s.p[0] - root) * self.long[0];
                let d = s.p[1] - s.p[0];
                let fix = d * (1.0 - self.long[1] / d.length().max(1e-4));
                let u = along(s.p[0] + fix * 0.35 - root);
                s.p[0] = self.clear(root + u * self.long[0]);
                let w0 = (s.p[1] - s.p[0]).normalize_or(Vec3::NEG_Y);
                let mut w = w0;
                // neither an elbow nor a knee goes past straight, nor a shin out to the side
                let f = self.fold(u);
                w -= f * w.dot(f).min(0.0);
                if !self.arm {
                    let x = u.cross(f);
                    let s = w.dot(x);
                    w -= x * (s - s.clamp(-0.22, 0.22));
                }
                let shut = w.dot(u);
                if shut < -0.84 { w -= u * (shut + 0.84); }
                s.p[1] = self.clear(s.p[0] + towards(w0, w.normalize_or(u), back) * self.long[1]);
            }
            // (what lies against something stays where it is)
            for i in 0..2 {
                if (self.out)(fell[i]).distance_squared(fell[i]) > 1e-9 { s.was[i] = s.was[i].lerp(s.p[i], 0.6); }
            }
        }
        s.from = self.root;
    }
}

impl Animator {
    /// Something has hold of them from now on, and that is how; or it has let go of them. Whoever holds somebody says so again before every `update`.
    pub fn held_by(&mut self, h: Option<Hold>) {
        let Some(h) = h else {
            if self.grip.take().is_some() {
                // (nobody is on their feet at once; and a head by itself has none to be on, and lies there as it lies)
                self.let_go = Some((Box::new(self.pose.clone()), 0.0));
                let feet = if self.plan.way == Way::Head { Follow::at(1.0) } else { Follow::default() };
                (self.special, self.placed, self.mask) = (feet, false, None);
            }
            return;
        };
        self.mask = Some(h.mask);
        if let Some(g) = &mut self.grip {
            g.hold = h;
            return;
        }
        self.let_go = None;
        let bout = Bout { what: Effort::Listen, n: 0, t: 0.0, long: 0.2, side: 1.0, much: 0.0 };
        self.grip = Some(Box::new(Grip {
            node: h.seat, seat: h.seat.translation.into(), hold: h, fresh: true, clock: 0.0, seed: 0, bout, tone: Follow::default(), vigour: Follow::default(), want: Want::default(), limb: [Swing::default(); 4], near: Vec3::ZERO, sag: Wobble::default(), nod: Wobble::default(),
            speed: Vec3::ZERO, yaw: 0.0, back: [Quat::IDENTITY; 7], gave: [Quat::IDENTITY; 7], slip: Vec3::ZERO, from: None, since: 0.0, alone: None, ache: (0.0, 9.0), pain: 0.0, glance: (0.0, 0), warned: false, asked: None, others: (self.phase.fract().abs() * 4.0) as u8, kneels: None,
        }));
    }
    /// Out of what had them, into whatever comes next.
    pub(super) fn slackens(&mut self, pose: &mut Pose, dt: f32) {
        let Some((was, t)) = &mut self.let_go else { return };
        *t += dt;
        let k = ease(*t / LET_GO);
        if k >= 1.0 {
            self.let_go = None;
            return;
        }
        for (q, w) in pose.rot.iter_mut().zip(&was.rot) {
            *q = w.slerp(*q, k);
        }
        pose.shift = was.shift.lerp(pose.shift, k);
    }
    pub fn is_held(&self) -> bool {
        self.grip.is_some()
    }
    /// From their own space to the world, metres, of somebody who is held: that is where they have to be drawn.
    pub fn node(&self) -> Option<Affine3A> {
        self.grip.as_ref().map(|g| g.node)
    }
    /// What they are in the middle of: for whoever looks at pictures of it.
    pub fn doing(&self) -> String {
        self.grip.as_ref().map_or(String::new(), |g| format!("{:?} {:.1} of {:.1} s, {} much {:.2}, tone {:.2}", g.bout.what, g.bout.t, g.bout.long, if g.bout.side < 0.0 { "left" } else { "right" }, g.bout.much, g.tone.x))
    }
    /// What they are in the middle of, by its name, and the how manieth thing that is.
    pub fn bout(&self) -> (String, i64) {
        self.grip.as_ref().map_or_else(Default::default, |g| (format!("{:?}", g.bout.what), g.bout.n))
    }
    /// Have them do one particular thing about it, by its name, from now on and for so long: for pictures, and for whoever tries things out. False, if there is no such thing.
    pub fn tries(&mut self, what: &str, side: f32, secs: f32) -> bool {
        let e = EFFORTS.into_iter().find(|e| format!("{e:?}").eq_ignore_ascii_case(what));
        match (e, &mut self.grip) {
            (Some(_), Some(_)) if self.plan.way == Way::Head => { if let Some(w) = &mut self.works { (w.own, w.due) = (None, 0.0); } true }
            (Some(what), Some(g)) => { g.bout = Bout { what, n: g.bout.n + 1, t: 0.0, long: secs, side, much: if what.told().is_some() { TOLD } else { 1.05 } }; true }
            _ => false,
        }
    }
    /// What they do to whatever they hang in, at this moment. (Nothing, if nothing has hold of them.)
    pub fn tug(&self) -> Tug {
        self.grip.as_ref().map_or(Tug::default(), |g| g.want.tug)
    }
    /// Something has just been done to them that hurts, 0 .. 1: whoever is held feels it all over.
    pub fn hurts(&mut self, much: f32) {
        if let Some(g) = &mut self.grip {
            if much > g.ache.0 * (1.0 - g.ache.1 * 1.4).max(0.0) {
                g.ache = (much.min(1.0), 0.0);
            }
        }
    }
    /// A limb has been put back on them, and goes on from where it is: its elbow and its wrist, its knee and its ankle, in the world.
    pub fn takes_back(&mut self, seat: Seat, joints: [Vec3; 2]) {
        let Some(i) = seat.hook() else { return };
        let root = self.frames.pos(bones(i)[1]) / 32.0;
        if let Some(g) = &mut self.grip {
            let p = joints.map(|p| p - g.near);
            let s = &mut g.limb[i];
            (s.p, s.was, s.from, s.live) = (p, p, g.node.transform_point3(root) - g.near, true);
        }
    }
    /// They have a head again that has been somebody's all the while: the face that it has now, and what it was looking at.
    pub fn faces(&mut self, head: &Animator) {
        (self.fs, self.face, self.head, self.wander, self.mood, self.mask) = (head.fs, head.face, head.head, head.wander, head.mood, head.mask);
    }
    /// The end of their neck, wherever the head has got to: their own space, texels.
    pub fn neck_now(&self) -> Affine3A {
        self.frames.0[B::Head.i()] * Affine3A::from_translation(laid::neck(&self.shape) - self.rest.at(B::Head))
    }

    /// Whoever is held knows neither where they stand nor which way they face, but by what holds them. Gives back what they are doing as far as that goes.
    pub(super) fn gripped<'a>(&mut self, dt: f32, d: &Drive<'a>) -> Drive<'a> {
        let Some(mut g) = self.grip.take() else { return Drive { ..*d } };
        let head_only = d.make.is_some_and(|m| m.only_head());
        g.clock += dt;
        if g.fresh {
            g.seed = d.make.and_then(|m| m.parts.iter().flatten().next().map(|p| p.seed as u64)).unwrap_or(77) ^ 0x4E1D;
            g.clock = hash01(g.seed, &[1]) * 60.0;
            g.seat = g.hold.seat.translation.into();
            // (whoever stood there until now goes on from how they stood)
            let was = Affine3A::from_rotation_translation(Quat::from_rotation_y(d.yaw), d.pos);
            let hips = was.transform_point3(self.frames.pos(B::Pelvis) / 32.0);
            if self.clock > dt * 1.5 && !head_only && (hips - g.seat).length() < 0.9 {
                g.from = Some((Box::new(self.pose.clone()), was));
                // (and for a moment that is all that there is)
                g.bout.long = 0.95;
            }
        }
        // (whose head has come off in it is that head from then on)
        g.alone = if head_only { Some(g.alone.map_or(if g.fresh { 9.0 } else { 0.0 }, |t| t + dt)) } else { None };
        g.since += dt;
        if g.since > SEIZED + dt {
            g.from = None;
        }
        let h = &g.hold;
        // ---- where that puts them
        let node = if head_only { h.seat } else if h.neck { let n = self.neck_now(); h.seat * Affine3A { translation: n.translation / 32.0, ..n }.inverse() } else { h.seat * Affine3A::from_translation(-self.rest.at(B::Pelvis) / 32.0) };
        let ahead = node.transform_vector3(Vec3::NEG_Z);
        if g.fresh || ahead.x.hypot(ahead.z) > 0.35 {
            g.yaw = (-ahead.x).atan2(-ahead.z);
        }
        // ---- and how it jolts them
        let at = Vec3::from(h.seat.translation);
        let far = (at - g.seat).length();
        let speed = if g.fresh || far > 1.2 { Vec3::ZERO } else { (at - g.seat) / dt.max(1e-3) };
        let pull = if g.fresh || far > 1.2 { Vec3::ZERO } else { ((speed - g.speed) / dt.max(1e-3)).clamp_length_max(26.0) };
        if far > 1.2 {
            // (carried off somewhere: nothing of what hung there hangs here)
            g.limb.iter_mut().for_each(|s| s.live = false);
        }
        if g.fresh || (at - g.near).length() > 16.0 {
            let by = g.near - at;
            for s in &mut g.limb {
                (s.p, s.was, s.from) = (s.p.map(|p| p + by), s.was.map(|p| p + by), s.from + by);
            }
            g.near = at;
        }
        (g.seat, g.speed) = (at, speed.clamp_length_max(6.0));
        let back = Quat::from_mat3a(&node.matrix3).inverse();
        let lags = Vec3::Y.cross(back * -pull) * dt;
        g.sag.kick(lags * 1.1);
        g.nod.kick(lags * 1.9);
        g.node = node;
        // ---- and what it does to them that it hurts
        let mut e = Drive { ..*d };
        let worse = d.mood.pain - g.pain;
        g.pain = d.mood.pain;
        if worse > 0.12 && !g.fresh {
            g.ache = ((worse * 1.6).min(1.0), 0.0);
        }
        g.ache.1 += dt;
        // ---- what they look at
        let first = d.gaze;
        let look = g.hold.mask.gaze.or(self.own_look(&node, g.hold.sees.or(first))).or(self.glances(&mut g, d)).or(g.hold.sees).or(first);
        let (gaze, wind) = laid::askew(&node, node.translation.into(), g.yaw, look.unwrap_or(node.transform_point3(self.rest.at(B::Head) / 32.0 + Vec3::NEG_Z * 4.0)), d.wind);
        (e.pos, e.yaw, e.vel) = (node.translation.into(), g.yaw, g.speed.clamp_length_max(3.0));
        (e.gaze, e.wind) = (look.map(|_| gaze), wind);
        (e.stance, e.tgt, e.hold, e.arm, e.view, e.seat) = (Stance::Held, None, [0; 2], None, None, 0.0);
        e.ground = &NOWHERE;
        self.grip = Some(g);
        e
    }

    /// Now and then they look at something else: at the hand that is held, at whoever stands there, up to where the chains go, at the next one, and back to it again. What, and for how
    /// long, is a matter of what they have eyes for (`habit::Eyes`).
    fn glances(&self, g: &mut Grip, d: &Drive) -> Option<Vec3> {
        let (t, awake) = (g.clock, d.make.is_none_or(|m| m.on) && !d.signs.dead);
        if !awake {
            return None;
        }
        let eyes = d.make.map_or(&habit::SEES, |m| &habit::habit(m.class, m.model).eyes);
        if t > g.glance.0 {
            let n = (t * 7.0) as i64;
            let r = |k: i64| hash01(g.seed, &[n, k, 31]);
            // (the more there is to be afraid of, the less long they look at any one thing)
            let quick = 1.0 + 1.6 * d.mood.fear;
            let [least, most] = [eyes.secs[0] / 1.1, eyes.secs[1] / 4.6];
            g.glance = if g.glance.1 != 0 || g.fresh { (t + (0.9 * least + 3.6 * most * r(0)) / quick, 0) } else {
                let w = [eyes.hands, eyes.hands, eyes.you, eyes.up, eyes.down, 0.5 * eyes.next, 0.5 * eyes.next, 0.6 * eyes.work * self.about.work.is_some() as i32 as f32];
                let mut x = r(2) * w.iter().sum::<f32>();
                (t + (0.30 + 0.75 * r(1)) * least.max(0.6), 1 + w.iter().position(|w| { x -= w; x < 0.0 }).unwrap_or(0))
            };
        }
        let bone = |b: B| g.node.transform_point3(self.frames.pos(b) / 32.0);
        match (g.bout.what, g.glance.1) {
            // (what they are busy with they watch, to begin with)
            (Effort::Wrench | Effort::Pry, _) if g.bout.t < 0.45 * g.bout.long => {
                let i = (g.bout.side > 0.0) as usize;
                Some(bone(bones(if g.bout.what == Effort::Pry { 1 - i } else { i })[3]))
            }
            (_, 0) => None,
            (_, k @ (1 | 2)) if self.has_arm(k - 1) => Some(bone(bones(k - 1)[3])),
            (_, 3) => self.about.you.or(d.gaze),
            (_, 4) => Some(bone(B::Head) + g.node.transform_vector3(Vec3::new(0.3, 1.0, -0.6))),
            (_, k @ (6 | 7)) => self.about.next[k - 6].or_else(|| Some(bone(B::Head) + g.node.transform_vector3(Vec3::new(0.5, 0.0, if k == 6 { -2.4 } else { 0.4 })))),
            (_, 8) => self.about.work,
            _ => Some(bone(B::Head) + g.node.transform_vector3(Vec3::new(-0.2, -0.8, -0.8))),
        }
    }

    // ------------------------------------------------------------------------------------ what they would do, if they could

    /// The next thing they do. `now`: they have been asked for it, or something is just about to happen, and it cannot wait.
    #[allow(clippy::too_many_arguments)]
    fn next_bout(&self, g: &mut Grip, m: &Manner, h: &Habit, d: &Drive, free: [bool; 4], now: Option<(Effort, f32)>) {
        let fight = g.vigour.x.clamp(0.0, 1.0);
        let n = g.bout.n + 1;
        let r = |k: i64| hash01(g.seed, &[n, k]);
        let rested = g.bout.what == Effort::Listen;
        let f = &d.mood;
        let mut w = m.does;
        for (e, k) in h.does { w[*e as usize] *= k; }
        // what there is to do it with
        let pinned = [0, 1].map(|i| self.has_arm(i) && !free[i]);
        let (arms, legs) = (free[0] || free[1], free[2] || free[3]);
        if !legs { (w[Effort::Curl as usize], w[Effort::Run as usize]) = (0.0, 0.0); w[Effort::Kick as usize] *= 0.3; }
        if !(free[2] && free[3]) { w[Effort::Run as usize] *= 0.3; }
        if !arms { (w[Effort::Pry as usize], w[Effort::Ward as usize]) = (0.0, 0.0); }
        if !(pinned[0] || pinned[1]) { w[Effort::Wrench as usize] *= 0.35; }
        if g.hold.sees.is_none() { w[Effort::Ward as usize] = 0.0; }
        // what they feel, and what goes on about them
        let (soon, voice) = (self.about.soon.is_some_and(|s| s.0 < 2.5) as i32 as f32, self.about.voice.is_some() as i32 as f32);
        for (e, k) in [
            (Effort::Run, f.fear), (Effort::Kick, f.fear * 0.6 + f.anger * 0.6), (Effort::Shudder, f.fear * 1.4 + f.sadness), (Effort::Ward, f.fear * 1.2), (Effort::Curl, f.pain * 1.6 + f.sadness * 0.6), (Effort::Wrench, f.anger * 1.2), (Effort::Arch, f.anger * 0.7 + f.pain), (Effort::Twist, f.anger * 0.6),
            (Effort::Reach, f.sadness + 0.5 * f.love), (Effort::Behind, f.fear), (Effort::Hush, f.fear + 4.0 * soon), (Effort::Slack, 1.6 * f.sadness), (Effort::Hark, 3.0 * voice), (Effort::Brace, 0.5 * f.fear + 4.0 * soon), (Effort::Crane, 0.4 * f.fear),
        ] {
            w[e as usize] *= 1.0 + k;
        }
        match h.fear {
            Fear::Fights => for e in [Effort::Wrench, Effort::Twist, Effort::Kick] { w[e as usize] *= 1.0 + f.fear },
            Fear::Shakes => w[Effort::Shudder as usize] = (w[Effort::Shudder as usize] + 0.8 * f.fear) * (1.0 + f.fear),
            Fear::Calm => for e in [Effort::Wrench, Effort::Twist, Effort::Kick, Effort::Shudder, Effort::Run] { w[e as usize] *= 1.0 - 0.7 * f.fear.min(1.0) },
            _ => {}
        }
        // (what only this one does is a third of all that there is to do, and the likelier the longer it has not been done: whoever stands before them for half a minute is to have seen it; and it is the
        // last thing they give up)
        let gone = match h.fear { Fear::GoesOn => 1.0 + 1.2 * f.fear, Fear::Freezes => 1.0 - 0.6 * f.fear.min(1.0), _ => 1.0 };
        w[Effort::Own as usize] = if d.make.is_some() { 0.5 * h.often * gone * (0.6 + 0.4 * g.others.min(9) as f32) * w.iter().sum::<f32>() } else { 0.0 };
        if !self.has_trunk() { w = [0.0; KINDS]; }
        // (never the same twice running)
        w[g.bout.what as usize] *= 0.12;
        let all: f32 = w.iter().sum();
        let rests = !rested && r(0) > 0.10 + 0.55 * fight * fight || all < 1e-3 || fight < 0.03;
        let what = if let Some((e, _)) = now { e } else if rests { Effort::Listen } else {
            let mut x = r(1) * all;
            EFFORTS.into_iter().find(|e| { x -= w[*e as usize]; x < 0.0 }).unwrap_or(Effort::Twist)
        };
        let quiet = match h.fear { Fear::Freezes => 1.0 + 1.4 * f.fear, Fear::Calm => 1.0 + 0.8 * f.fear, Fear::Fights => 1.0 / (1.0 + 0.6 * f.fear), _ => 1.0 };
        let long = if what == Effort::Listen { m.rest * h.pace[1] * quiet * (0.35 + 1.5 * r(2)) * (1.0 + 5.0 * (1.0 - fight).powi(2)) } else { m.long * h.pace[0] * (0.6 + 0.9 * r(2)) * if what == Effort::Pry { 1.6 } else { 1.0 } };
        let to = |ok: [bool; 2]| match ok { [true, false] => -1.0, [false, true] => 1.0, _ => if r(3) < 0.5 { -1.0f32 } else { 1.0 } };
        let side = match what { Effort::Wrench => to(pinned), Effort::Kick => to([free[2], free[3]]), Effort::Pry | Effort::Ward => to([free[0], free[1]]), _ => if r(3) < 0.5 { -1.0 } else { 1.0 } };
        let side = now.map_or(side, |n| if n.1 == 0.0 { side } else { n.1 });
        g.others = match what { Effort::Own => 0, Effort::Listen => g.others, _ => g.others.saturating_add(1) };
        g.bout = Bout { what, n, t: 0.0, long, side, much: if what.told().is_some() { TOLD } else { (0.34 + 0.66 * fight) * (0.75 + 0.45 * r(4)) } };
    }
    /// Is there something that cannot wait: what they have been asked for, or what they see coming?
    fn called(&self, g: &mut Grip, h: &Habit) -> Option<(Effort, f32)> {
        let side = |n: u8| if n == 0 { -1.0 } else { 1.0 };
        // ---- somebody wants something of them
        if let Some(a) = g.asked_now() {
            return Some(match a { Ask::Own => (Effort::Own, 0.0), Ask::Pull(n) => (Effort::Wrench, side(n)), Ask::Reach(n) => (Effort::Reach, side(n)), Ask::Behind => (Effort::Behind, 0.0), Ask::Hush => (Effort::Hush, 0.0), Ask::Slack => (Effort::Slack, 0.0), Ask::Hark => (Effort::Hark, 0.0), Ask::Brace => (Effort::Brace, 0.0), Ask::Crane => (Effort::Crane, 0.0), _ => (Effort::Asked, common::side_of(a)) });
        }
        // ---- and those who see it coming
        let soon = self.about.soon.is_some_and(|s| s.0 < 1.7);
        if !soon { g.warned = false; }
        if soon && !g.warned {
            g.warned = true;
            if h.sees_it_coming { return Some((Effort::Own, 0.0)); }
            // (of the others one in three holds their breath, or holds tight, if they are not in the middle of something)
            let r = |k: i64| hash01(g.seed, &[g.bout.n, k, 21]);
            if g.bout.what == Effort::Listen && r(0) < 0.34 && h.fear != Fear::GoesOn { return Some((if r(1) < 0.5 || h.fear == Fear::Freezes { Effort::Hush } else { Effort::Brace }, 0.0)); }
        }
        None
    }

    /// What it comes to: how they hang there, and on top of that what they are in the middle of.
    fn efforts(&self, g: &Grip, m: &Manner, h: &Habit, d: &Drive, free: [bool; 4]) -> Want {
        let (t, f, b) = (g.clock, &d.mood, &g.bout);
        // (as much of it as gets out of somebody like that: whoever has no face for it has what they do)
        let shows = 0.45 + 0.55 * d.make.map_or(1.0, |m| bearing(m).shows).min(1.0);
        let (fear, sad) = (f.fear.clamp(0.0, 1.0) * shows, f.sadness.max(f.grief).clamp(0.0, 1.0) * shows);
        let vig = g.vigour.x.clamp(0.0, 1.0);
        let mut w = Want::default();
        let add = |a: &mut [f32], v: &[f32], k: f32| a.iter_mut().zip(v).for_each(|(a, v)| *a += v * k);
        // ---- how anybody hangs there who is awake
        let still = (h.still + if h.fear == Fear::Freezes { 0.7 * fear } else { 0.0 }).clamp(0.0, 1.0);
        let slow = |k: f32| drifts(t * (0.55 + 0.5 * vig), k) * (1.0 - still);
        w.back = [3.0 + 9.0 * sad + 6.0 * f.pain - 3.0 * vig + 1.6 * slow(1.0), 2.4 * slow(2.0), 2.2 * slow(3.0)];
        w.hips = [1.2 * slow(4.0), 2.2 * slow(5.0), 1.8 * slow(6.0)];
        w.head = [6.0 * sad + 3.0 * f.pain, 0.0, 3.0 * slow(7.0)];
        w.shrug = [(6.0 * fear) * if h.fear == Fear::Calm { 0.0 } else { 1.0 } + 3.0 * f.pain; 2];
        for i in 0..2 {
            // (hands that have nothing to hold come up before them, the higher the more there is to be afraid of)
            w.limb[i] = [13.0 + 5.0 * slow(8.0 + i as f32), 10.0 + 34.0 * fear + 6.0 * slow(10.0 + i as f32), 12.0 + 20.0 * fear, 26.0 + 62.0 * fear + 8.0 * slow(12.0 + i as f32)];
            w.end[i] = 0.25 + 0.35 * f.anger * shows + 0.25 * fear + 0.15 * slow(14.0 + i as f32);
            // (and legs that have nothing to stand on look for it)
            w.limb[2 + i] = [3.0 + 2.0 * slow(16.0 + i as f32), 8.0 + 13.0 * fear + (5.0 + 7.0 * vig) * slow(18.0 + i as f32), 0.0, 14.0 + 20.0 * fear + (6.0 + 10.0 * vig) * slow(20.0 + i as f32)];
            w.end[2 + i] = 26.0 + 9.0 * slow(22.0 + i as f32);
            w.flare[i] = 0.35 * slow(24.0 + i as f32);
            w.flare[2 + i] = 0.35 * slow(26.0 + i as f32);
        }
        w.jitter = (m.shiver + if h.fear == Fear::Shakes { 1.1 } else { 0.0 }) * (0.25 * fear + 0.4 * (fear - 0.5).max(0.0) * (0.5 + 0.5 * slow(28.0))) * if h.fear == Fear::Calm { 0.0 } else { 1.0 - still };
        // ---- and how this one does
        let q = &h.hangs;
        add(&mut w.back, &q.back, 1.0);
        add(&mut w.hips, &q.hips, 1.0);
        add(&mut w.head, &q.head, 1.0);
        for i in 0..2 {
            w.shrug[i] += q.up[i];
            w.round[i] += q.ahead;
            w.end[i] = (w.end[i] + q.fist[i]).clamp(0.0, 1.0);
            w.wrist[i] = q.wrist[i];
            w.end[2 + i] += q.feet;
            add(&mut w.limb[2 + i], &[0.0, 0.8 * q.knees, 0.0, 1.6 * q.knees], 1.0);
        }
        // ---- something that is told: what only this one does, or what anybody does. It is thrown on top of that
        if let Some(n) = self.own_now() {
            // (whoever has both hands in cuffs has to go further for the same; and with hardly anything left in them they do hardly any of it)
            let more = if free[0] || free[1] { 1.0 } else { 1.3 } * (0.55 + 0.45 * ease(vig / 0.30));
            add(&mut w.back, &n.back(), more);
            add(&mut w.hips, &n.hips(), more);
            add(&mut w.head, &n.head(), more.min(1.0));
            for i in 0..2 {
                let (up, ahead) = n.shoulder(i);
                (w.shrug[i], w.round[i]) = (w.shrug[i] + up, w.round[i] + ahead);
                let (shut, k) = n.fist(i);
                w.end[i] += (shut - w.end[i]) * k;
                w.thumb[i] = n.thumb(i);
                add(&mut w.wrist[i], &n.wrist(i), 1.0);
                add(&mut w.limb[i], &n.arm(i), 1.0);
                add(&mut w.limb[2 + i], &n.leg(i), 1.0);
                w.kicks[i] = (n.leg(i).iter().map(|v| v.abs()).sum::<f32>() / 14.0).min(1.0);
                w.end[2 + i] += n.toes(i);
                w.tug.cuff[i] = n.pull(i).clamp(0.0, 1.0);
                // (a hand that is free, and has been sent somewhere)
                let side = side_of(i);
                let back = g.node.inverse();
                if let Some((p, k, palm, grip, _)) = Some(i).filter(|i| self.has_arm(*i) && (free[*i] || g.hold.play[*i] > 0.1)).and_then(|i| self.own_hand(i, &self.frames, d, &|p| back.transform_point3(p) * 32.0)) {
                    let way = (p - self.frames.pos(bones(i)[1])).normalize_or(Vec3::NEG_Y);
                    let ch = self.frames.rot(B::Chest);
                    let palm = match palm { P::Auto | P::In => ch * Vec3::new(-side, 0.0, 0.0), P::Down => ch * Vec3::NEG_Y, P::Up => ch * Vec3::Y, P::Out => ch * Vec3::NEG_Z, P::Me => ch * Vec3::Z };
                    w.sent[i] = Some((p - way * self.hand_len(i == 1) * 0.42, way, palm, k));
                    w.end[i] += (grip - w.end[i]) * k;
                }
            }
            (w.tug.weight, w.tug.turn, w.sinks) = (n.weight(), n.turn(), n.drop().clamp(-3.0, 2.2));
        }
        // ---- and what they are in the middle of
        let (u, s) = ((b.t / b.long.max(0.1)).clamp(0.0, 1.0), b.side);
        let b = &Bout { much: b.much.max(0.0) * h.size[0], ..*b };
        let (i, o) = ((s > 0.0) as usize, (s < 0.0) as usize);
        let (k, kl) = (b.much * m.far[0], b.much * m.far[1] * h.size[1] / h.size[0]);
        let m = &Manner { hz: m.hz * h.pace[2], ..*m };
        let beat = (b.t * m.hz * TAU).sin();
        match b.what {
            // (whatever is told is in there already)
            Effort::Listen | Effort::Own | Effort::Reach | Effort::Behind | Effort::Hush | Effort::Slack | Effort::Hark | Effort::Brace | Effort::Crane | Effort::Asked => {}
            Effort::Wrench => {
                // away from it, and again, and once more
                let e = swell(u, 0.16, 0.22);
                let j = e * (0.45 + 0.55 * (b.t * m.hz * PI).sin().abs());
                add(&mut w.back, &[-7.0, s * 25.0, -s * 14.0], j * k);
                add(&mut w.hips, &[-4.0, -s * 7.0, -s * 6.0], j * k);
                add(&mut w.head, &[-9.0 * (u > 0.4) as i32 as f32, -s * 8.0, -s * 11.0], j * k);
                w.shrug[i] += 13.0 * j * k;
                w.end[i] = w.end[i].max(e);
                w.flare[i] += 0.9 * j * (b.t * m.hz * 1.7).sin();
                w.limb[2 + i] = [6.0, 24.0 + 22.0 * j * kl, 0.0, 34.0 + 34.0 * j * kl];
                add(&mut w.limb[2 + o], &[4.0, -12.0, 0.0, -12.0], j * kl);
                // (the cuff gives, and the frame goes with it: that is one and the same thing)
                w.tug.cuff[i] = (j * (0.25 + b.much)).min(1.0);
                w.tug.weight = [-1.0 * j * b.much, -s * 3.4 * j * b.much];
                w.tug.turn = s * 9.0 * j * b.much;
            }
            Effort::Arch => {
                let j = swell(u, 0.20, 0.30) * (0.82 + 0.18 * beat);
                add(&mut w.back, &[-29.0, s * 5.0, 0.0], j * k);
                add(&mut w.hips, &[-10.0, 0.0, s * 3.0], j * k);
                add(&mut w.head, &[-27.0, s * 5.0, s * 7.0], j * k);
                (w.tug.cuff, w.tug.weight) = ([0.45 * j * b.much; 2], [-2.6 * j * b.much, 0.0]);
                for n in 0..2 {
                    w.limb[n] = [30.0 + 12.0 * j, -26.0 * j * kl, 10.0, 24.0];
                    w.limb[2 + n] = [5.0, -15.0 * j * kl, 0.0, 10.0 + 14.0 * j * (n == i) as i32 as f32];
                    (w.end[n], w.end[2 + n]) = (0.9 * j, 26.0 + 20.0 * j);
                }
            }
            Effort::Curl => {
                let j = swell(u, 0.24, 0.30) * (0.90 + 0.10 * beat);
                add(&mut w.back, &[25.0, 0.0, s * 6.0], j * k);
                add(&mut w.hips, &[9.0, s * 4.0, 0.0], j * k);
                add(&mut w.head, &[13.0, s * 9.0, 0.0], j * k);
                for n in 0..2 {
                    w.limb[2 + n] = [7.0, 26.0 + (74.0 - 16.0 * (n == o) as i32 as f32) * j * kl, 0.0, 34.0 + 78.0 * j * kl];
                    w.limb[n] = [10.0, 30.0 + 26.0 * j, 30.0, 70.0 + 45.0 * j];
                }
            }
            Effort::Kick => {
                // drawn up, and out with it, once or a few times
                let e = swell(u, 0.10, 0.18);
                let c = (b.t * (0.55 + 0.40 * m.hz)).fract();
                let out = ease((c - 0.42) / 0.12) * (1.0 - ease((c - 0.66) / 0.22));
                w.limb[2 + i] = [8.0 + 8.0 * out, 20.0 + (44.0 + 22.0 * out) * e * kl, 0.0, 30.0 + (72.0 - 96.0 * out) * e * kl];
                w.end[2 + i] = 26.0 - 40.0 * out * e;
                add(&mut w.limb[2 + o], &[5.0, -16.0, 0.0, 12.0], out * e * kl);
                add(&mut w.back, &[-9.0, -s * 8.0, s * 6.0], out * e * k);
                add(&mut w.hips, &[-6.0, -s * 6.0, -s * 6.0], out * e * k);
                add(&mut w.head, &[-8.0, 0.0, 0.0], out * e * k);
                w.tug.weight = [2.4 * out * e * b.much, 0.5 * s * out * e * b.much];
            }
            Effort::Run => {
                let e = swell(u, 0.12, 0.25);
                let ph = b.t * m.hz * 1.15 * TAU;
                for n in 0..2 {
                    let p = ph + PI * n as f32;
                    w.limb[2 + n] = [4.0, 14.0 + 44.0 * p.sin() * e * kl, 0.0, 30.0 + 40.0 * (0.5 + 0.5 * (p + 1.2).cos()) * e * kl];
                    w.end[2 + n] = 20.0 + 18.0 * (p + 0.6).sin();
                    w.limb[n] = [18.0, 14.0 - 36.0 * p.sin() * e * kl, 10.0, 72.0];
                }
                add(&mut w.hips, &[0.0, 8.0 * ph.sin(), 5.0 * ph.cos()], e * k);
                add(&mut w.back, &[2.0, -11.0 * ph.sin(), -5.0 * ph.cos()], e * k);
            }
            Effort::Twist => {
                let j = swell(u, 0.16, 0.24) * (b.t * m.hz * 0.62 * TAU * s).sin();
                add(&mut w.back, &[-3.0, 27.0, 7.0], j * k);
                add(&mut w.hips, &[0.0, -10.0, -4.0], j * k);
                add(&mut w.head, &[-3.0, -17.0, 9.0], j * k);
                w.tug.cuff[(j < 0.0) as usize] = 0.4 * j.abs() * b.much;
                (w.tug.weight, w.tug.turn) = ([0.0, 1.8 * j * b.much], 6.0 * j * b.much);
                for n in 0..2 {
                    add(&mut w.limb[2 + n], &[4.0, 12.0 * side_of(n), 0.0, 14.0], j * kl);
                    w.flare[n] += 0.8 * j;
                    w.shrug[n] += 7.0 * j.abs() * k;
                }
            }
            Effort::Shudder => {
                let e = swell(u, 0.10, 0.45);
                w.jitter += (2.0 + 2.6 * vig) * e;
                add(&mut w.back, &[9.0, 0.0, 0.0], e * k);
                add(&mut w.head, &[7.0, 0.0, s * 5.0], e * k);
                (w.shrug[0], w.shrug[1]) = (w.shrug[0] + 8.0 * e, w.shrug[1] + 8.0 * e);
                (w.end[0], w.end[1]) = (0.8, 0.8);
            }
            Effort::Pry => {
                // the hand that is free, at whatever has the other; and what has that is not to be got off with one hand
                let e = swell(u, 0.18, 0.16);
                if let Some(p) = self.clamp_for(g, i, free) {
                    let tug = (0.5 + 0.5 * (b.t * m.hz * 1.5 * TAU).sin()) * e;
                    let from = self.frames.pos(bones(i)[1]);
                    let way = (p - from).normalize_or(Vec3::NEG_Z);
                    let thick = 1.7 * self.shape.s;
                    w.sent[i] = Some((p - way * (thick + 2.6 * tug * self.shape.s), way, Vec3::new(-s, 0.0, 0.0), e));
                    w.end[i] = 0.35 + 0.6 * tug;
                    add(&mut w.back, &[8.0, -s * 15.0, -s * 5.0], e * k);
                    add(&mut w.back, &[-5.0, s * 9.0, 0.0], tug * k);
                    add(&mut w.head, &[9.0, -s * 6.0, 0.0], e * k);
                    w.shrug[o] += 6.0 * tug;
                }
            }
            Effort::Ward => {
                // held out against it, the palm to it, and the face turned away: but the eyes are on it all the while
                let e = swell(u, 0.10, 0.22);
                if let Some(to) = g.hold.sees {
                    let p = g.node.inverse().transform_point3(to) * 32.0;
                    for n in 0..2 {
                        if !free[n] || n == o && fear < 0.35 {
                            continue;
                        }
                        let sh = self.frames.pos(bones(n)[1]);
                        let way = (p - sh).normalize_or(Vec3::NEG_Z);
                        let long = (self.arm_len(side_of(n)) * 0.70).min((p - sh).length() * 0.80);
                        let shake = Vec3::new(shakes(t, 6.0, n as f32), shakes(t, 5.3, 3.0 + n as f32), 0.0) * 0.5 * self.shape.s * fear;
                        w.sent[n] = Some((sh + way * long + Vec3::Y * 1.0 * self.shape.s + shake, Vec3::Y * 0.9 + way * 0.45, way, e));
                        w.end[n] = 0.06;
                    }
                    add(&mut w.back, &[-9.0, s * 12.0, s * 4.0], e * k);
                    add(&mut w.head, &[-3.0, s * 15.0, s * 7.0], e * k);
                }
            }
        }
        // ---- it has just hurt: all of them jumps, and comes back shaking
        let (much, since) = g.ache;
        if since < 1.6 {
            let j = much * ease(since / 0.06) * (-since / 0.30).exp();
            add(&mut w.back, &[-24.0, s * 7.0, 0.0], j);
            add(&mut w.hips, &[-7.0, 0.0, s * 4.0], j);
            add(&mut w.head, &[-20.0, s * 8.0, s * 10.0], j);
            for n in 0..2 {
                add(&mut w.limb[2 + n], &[6.0, 40.0 - 26.0 * (n == o) as i32 as f32, 0.0, 66.0], j);
                add(&mut w.limb[n], &[14.0, 12.0, 0.0, 40.0], j);
                w.end[n] = w.end[n].max((j * 1.8).min(1.0));
                w.shrug[n] += 12.0 * j;
            }
            w.jitter += 4.0 * much * ease(since / 0.10) * (-since / 0.55).exp();
            for c in &mut w.tug.cuff { *c = c.max(0.7 * j); }
            w.tug.weight[0] -= 2.5 * j;
        }
        // ---- current, that asks nobody
        let zap = if d.signs.current > 0.5 { d.signs.current } else { 0.7 * d.shock * d.shock };
        if zap > 0.03 {
            w.jitter += 7.0 * zap;
            for n in 0..2 {
                for (a, v) in w.limb[n].iter_mut().zip([24.0, 18.0, 0.0, 34.0]) { *a += (v - *a) * zap; }
                for (a, v) in w.limb[2 + n].iter_mut().zip([6.0, 10.0, 0.0, 6.0]) { *a += (v - *a) * zap; }
                (w.end[n], w.end[2 + n]) = (1.0, 44.0);
            }
            add(&mut w.back, &[-16.0, 0.0, 0.0], zap);
            add(&mut w.head, &[-14.0, 0.0, 0.0], zap);
        }
        // ---- whoever has the frame swing has it swing as far as they mean to, and holds against it from there: there is somebody before them and somebody after them
        let up = g.node.inverse().transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
        if up.y > 0.8 {
            for (v, at) in w.tug.weight.iter_mut().zip([-up.z, up.x]) {
                let far = (at * v.signum() / (0.12 + 0.03 * v.abs())).max(0.0);
                *v *= 1.0 - (far * far).min(2.6);
            }
        }
        w
    }
    /// Where the thing is that a free hand would like to get off them, in their own space: at the other wrist first of all; then at the neck, at the ankles, or
    /// at whatever has them round the hips.
    fn clamp_for(&self, g: &Grip, i: usize, free: [bool; 4]) -> Option<Vec3> {
        let back = g.node.inverse();
        let of = |b: B| g.hold.pins.iter().find(|p| p.on == b && p.firm > 0.5).map(|p| back.transform_point3(p.at) * 32.0);
        let other = bones(1 - i);
        let _ = free;
        of(other[3]).or(of(other[2])).or(of(B::Neck)).or_else(|| {
            let s = &self.shape;
            Some(self.rest.at(B::Pelvis) + Vec3::new(side_of(i) * s.torso(14.0).hw * 0.6, 1.0 * s.s, -s.torso(14.0).hf - 1.0 * s.s))
        })
    }

    /// Whoever is held, as they would hold themselves if nothing else had been clamped: the back, the shoulders and the head. (What is done with arms
    /// and legs is written down here, and comes true in `fastened`.)
    pub(super) fn held_pose(&mut self, q: &mut Pose, dt: f32, d: &Drive) {
        let Some(mut g) = self.grip.take() else { return };
        let m = &MANNERS[d.make.map_or(Class::Nandroid, |m| m.class) as usize];
        let h = d.make.map_or(&habit::AS, |m| habit::habit(m.class, m.model));
        let there = if d.signs.dead { 0.0 } else { 1.0 - d.signs.dazed.clamp(0.0, 1.0) * 0.8 };
        let fuses = [Fuse::Waist, Fuse::Arms, Fuse::Neck].map(|f| self.works.as_ref().map_or(1.0, |w| w.live(f)) * there);
        // ---- how much there is in them
        let fight = g.hold.fight.clamp(0.0, 1.0);
        let weak = d.make.map_or(1.0, |m| ease(m.charge / 0.14)) * (1.0 - 0.6 * d.signs.tired.clamp(0.0, 1.0));
        let zap = (d.signs.current > 0.5) as i32 as f32;
        let back = !g.hold.numb(Seat::Torso) as i32 as f32;
        let tone = (ease(fight / 0.13) * fuses[0] * (0.35 + 0.65 * weak) * back).max(zap);
        let vigour = fight * fuses[1] * weak;
        if g.fresh {
            (g.tone, g.vigour) = (Follow::at(tone), Follow::at(vigour));
        }
        let tone = g.tone.to(tone, 0.13, dt).clamp(0.0, 1.0);
        g.vigour.to(vigour, 0.16, dt);
        let free = self.unheld(&g.hold);
        g.bout.t += dt;
        let now = self.called(&mut g, h).filter(|_| tone > 0.3);
        if now.is_some() || g.bout.t > g.bout.long {
            self.next_bout(&mut g, m, h, d, free, now);
        }
        // (whatever is told is told now, and takes as long as it takes)
        if let (Some(mut works), Some(make)) = (self.works.take(), d.make) {
            match g.bout.what.told() {
                Some(f) if g.bout.much == TOLD => {
                    let f = if g.bout.what == Effort::Asked { g.asked.and_then(common::asked) } else { f };
                    let theirs = [0, 1, 2, 3].map(|i| free[i] || g.hold.play[i] > 0.1);
                    let place = self.placed_in(&g, free);
                    (g.bout.much, g.bout.long) = (0.0, self.tells(&mut works, make, f, d, place, theirs, g.bout.side));
                }
                None => if let Some(o) = &mut works.own { o.breaks_off(); },
                _ => {}
            }
            self.works = Some(works);
        }
        let mut w = self.efforts(&g, m, h, d, free);
        if !self.has_trunk() {
            g.want = w;
            self.grip = Some(g);
            return;
        }
        let j = |k: f32| shakes(g.clock, 8.6, k) * w.jitter;
        for n in 0..3 {
            w.back[n] += j(n as f32) * 0.55;
            w.hips[n] += j(3.0 + n as f32) * 0.25;
            w.head[n] += j(6.0 + n as f32) * 0.8;
        }
        // ---- with nothing in it a back goes the way it is pulled
        let down = Quat::from_mat3a(&g.node.matrix3).inverse() * Vec3::NEG_Y;
        let r = |k: i64| hash01(g.seed, &[0, k]) - 0.5;
        let up = (-down.y).clamp(0.0, 1.0);
        // (and each of them in a way of its own: that is how it was made)
        let own = h.dark;
        let limp = [56.0 * up + 34.0 * (-down.z).max(0.0) * (1.0 - up) + (0.3 * own.back[0] * up).max(-12.0), 14.0 * r(1) + 0.5 * own.back[1], 26.0 * down.x + 16.0 * r(2) * up + 0.5 * own.back[2] * up];
        let to = |a: [f32; 3], b: [f32; 3], k: f32| [0, 1, 2].map(|n| a[n] + (b[n] - a[n]) * k);
        let breath = self.breath_of(d, dt) * tone * (1.0 - h.still) * self.own_now().map_or(1.0, |n| n.airs());
        let back = to(limp, w.back, tone);
        let sag = g.sag.step(0.85 + 1.7 * tone, 0.24 + 0.30 * tone, dt).clamp_length_max(0.55);
        q.rot[B::Pelvis.i()] = euler(to([3.0, 0.0, 0.0], w.hips, tone));
        let half = Quat::from_scaled_axis(sag * 0.5) * Quat::IDENTITY.slerp(euler([back[0] - 1.2 * breath, back[1], back[2]]), 0.5);
        (q.rot[B::Spine.i()], q.rot[B::Chest.i()]) = (half, half);
        let droop = -7.0 * (1.0 - tone);
        q.rot[B::ClavL.i()] = ry(w.round[0] * tone) * rz(-(w.shrug[0] * tone + droop + breath * 0.8));
        q.rot[B::ClavR.i()] = ry(-w.round[1] * tone) * rz(w.shrug[1] * tone + droop + breath * 0.8);
        // ---- the head: to what they cannot help looking at, or wherever it falls
        let fr = Frames::solve(&self.rest, q);
        let nod = g.nod.step(1.0 + 2.2 * tone, 0.26 + 0.24 * tone, dt).clamp_length_max(0.6);
        let neck = ease(fight / 0.09) * fuses[2] * !g.hold.numb(Seat::Head) as i32 as f32;
        let clip = [0, 1, 2].map(|n| w.head[n] + 0.5 * self.clip_head(n));
        let chest = q.rot[B::Chest.i()];
        self.look(q, &fr, dt, d, clip, nod * 0.6);
        if neck < 0.999 {
            q.rot[B::Chest.i()] = chest.slerp(q.rot[B::Chest.i()], neck);
            let here = fr.rot(B::Chest).inverse() * down;
            let up = (-here.y).clamp(0.0, 1.0);
            let lies = here.z.clamp(0.0, 1.0);
            let falls = euler([((54.0 + (0.4 * own.head[0]).max(-14.0)) * up + 36.0 * (-here.z).max(0.0)) * (1.0 - 0.6 * lies), 60.0 * r(3).signum() * lies + 22.0 * r(3) + 0.6 * own.head[1] * up, (34.0 * here.x + (26.0 * r(4) + 0.7 * own.head[2]) * up).clamp(-36.0, 36.0)]) * Quat::from_scaled_axis(nod);
            let half = Quat::IDENTITY.slerp(falls, 0.42);
            for (b, to) in [(B::Neck, half), (B::Head, half.inverse() * falls)] {
                q.rot[b.i()] = to.slerp(q.rot[b.i()], neck);
            }
        }
        // ---- (and whoever has only just been seized is still on the way into it)
        if let Some((was, _)) = &g.from {
            let k = ease(g.since / SEIZED);
            for b in BACK { q.rot[b.i()] = was.rot[b.i()].slerp(q.rot[b.i()], k); }
        }
        g.want = w;
        self.grip = Some(g);
    }
    /// How whatever has them has them, for whoever tells what they do.
    fn placed_in(&self, g: &Grip, free: [bool; 4]) -> Place {
        if !self.has_trunk() { Place::Head } else if g.hold.sits > 0.5 || g.kneels.is_some() { Place::Sits } else if self.lies_flat() { Place::Lies } else if g.hold.floor.is_some() { Place::Stands } else if (free[0] || free[1]) && !(free[2] && free[3]) { Place::Sits } else { Place::Hangs }
    }
    /// Ribs that go up and down for as long as there is somebody to look at them, -1 .. 1.
    fn breath_of(&mut self, d: &Drive, dt: f32) -> f32 {
        let air = d.make.map_or(1.0, |m| Animator::airs(m).0);
        self.breath += dt * TAU * (0.25 + 0.55 * d.signs.exertion + 0.55 * d.mood.fear + 0.3 * d.mood.pain);
        self.breath.sin() * (1.0 + 1.4 * d.mood.fear + d.signs.exertion) * air
    }
    /// Which limbs are their own to do something with. In the order of `Seat::LIMBS`.
    fn unheld(&self, h: &Hold) -> [bool; 4] {
        [0, 1, 2, 3].map(|i| (if i < 2 { self.has_arm(i) } else { self.has_leg(i - 2) }) && !h.numb(Seat::LIMBS[i]) && !h.pins.iter().any(|p| p.firm > 0.5 && bones(i)[1..].iter().any(|b| crate::body::build::descends(p.on, *b))))
    }

    // ------------------------------------------------------------------------------------ and what comes of it

    /// The last word of all: whatever is clamped is brought to where the clamp has it, and whatever is not hangs, or does what it can.
    pub(super) fn fastened(&mut self, pose: &mut Pose, dt: f32, d: &Drive) {
        let Some(mut g) = self.grip.take() else { return };
        if self.has_trunk() {
            self.brought(&mut g, pose, dt, d);
        }
        g.fresh = false;
        self.grip = Some(g);
        // ---- and the eyes, that nobody has clamped
        let fr = Frames::solve(&self.rest, pose);
        let ahead = fr.rot(B::Head) * Vec3::NEG_Z;
        let sees = d.gaze.map_or(ahead, |p| (Quat::from_rotation_y(d.yaw).inverse() * (p - d.pos) * 32.0 - fr.pos(B::Head)).normalize_or(ahead));
        self.eyes(pose, dt, d, sees);
    }

    /// Bend the back and the shoulders, as little as will do, until all that has to be somewhere is there; and what is still missing after that, the seat gives.
    /// `up`: how far they have drawn themselves up. `was_of`, `gave` and `slip`: how all of that was a moment ago, and how far it had to give. That is where this begins, and nothing springs back all at once.
    #[allow(clippy::too_many_arguments)]
    fn settle(&self, r: &mut [Quat; 7], was_of: &mut [Quat; 7], gave: &mut [Quat; 7], slip: &mut Vec3, up: Vec3, aims: &mut [Aim], dt: f32, fresh: bool) {
        let mut local = BACK.map(|b| self.rest.local(b.i()));
        local[0] += up;
        let laid = |r: &[Quat; 7], slip: Vec3| {
            let (mut p, mut q) = ([Vec3::ZERO; 7], [Quat::IDENTITY; 7]);
            (p[0], q[0]) = (local[0] + slip, r[0]);
            for i in 1..7 {
                (p[i], q[i]) = (p[ON[i]] + q[ON[i]] * local[i], q[ON[i]] * r[i]);
            }
            (p, q)
        };
        let (own, had) = (*r, (*was_of, *slip));
        // (what is hardly held yet has them only so much of the way)
        let (p, q) = laid(&own, Vec3::ZERO);
        for a in aims.iter_mut() {
            let slack = a.short(p[a.on] + q[a.on] * a.off).length() * (1.0 - a.firm);
            (a.least, a.most) = (a.least - slack, a.most + slack);
        }
        let keep = (-dt / 0.13).exp();
        *slip *= (-dt / 0.09).exp();
        for (r, g) in r.iter_mut().zip(gave.iter()) {
            *r = (*r * Quat::IDENTITY.slerp(*g, keep)).normalize();
        }
        // does it go with that joint?
        let with = |on: usize, j: usize| { let mut i = on; loop { if i == j { return true; } if i == 0 { return false; } i = ON[i]; } };
        for n in 0..if aims.is_empty() { 0 } else { 26 } {
            let (mut p, mut q) = laid(r, *slip);
            let left = aims.iter().map(|a| a.short(p[a.on] + q[a.on] * a.off).length()).fold(0.0, f32::max);
            if left < 0.03 {
                break;
            }
            // (the longer it takes, the less they are asked whether they like it)
            let mild = (1.0 - n as f32 / 12.0).max(0.05);
            for j in [5usize, 6, 4, 3, 2, 1, 0] {
                let (mut turn, mut held) = (Vec3::ZERO, 0.0f32);
                for a in aims.iter().filter(|a| with(a.on, j)) {
                    let arm = p[a.on] + q[a.on] * a.off - p[j];
                    turn += arm.cross(a.short(p[j] + arm));
                    held += arm.length_squared();
                }
                if turn.length_squared() < 1e-9 {
                    continue;
                }
                let (most, stiff) = GIVES[j];
                let turn = (turn * 1.25 / (held + stiff * mild * self.shape.s * self.shape.s)).clamp_length_max(0.4);
                let par = if j == 0 { Quat::IDENTITY } else { q[ON[j]] };
                r[j] = clamp_rot((par.inverse() * Quat::from_scaled_axis(turn) * q[j]).normalize(), most.to_radians());
                (p, q) = laid(r, *slip);
            }
            if n >= 15 {
                // (torn at from several sides, they are in the middle of it)
                let (mut sum, mut all) = (Vec3::ZERO, 0.0f32);
                for a in aims.iter() {
                    let e = a.short(p[a.on] + q[a.on] * a.off);
                    if e.length_squared() > 1e-6 {
                        (sum, all) = (sum + e, all + 1.0);
                    }
                }
                if all > 0.0 {
                    *slip = (*slip + sum / all * 0.8).clamp_length_max(18.0 * self.shape.s.max(1.0));
                }
            }
        }
        // (and nobody's back goes faster than that, whatever it is that tears at it)
        if !fresh {
            for (r, was) in r.iter_mut().zip(&had.0) {
                *r = (*was * clamp_rot((was.inverse() * *r).normalize(), 8.0 * dt)).normalize();
            }
            *slip = had.1 + (*slip - had.1).clamp_length_max(90.0 * self.shape.s * dt);
        }
        for i in 0..7 {
            gave[i] = (own[i].inverse() * r[i]).normalize();
        }
        *was_of = *r;
    }

    fn brought(&mut self, g: &mut Grip, pose: &mut Pose, dt: f32, d: &Drive) {
        let s = self.shape.clone();
        let k = s.s;
        let manner = &MANNERS[d.make.map_or(Class::Nandroid, |m| m.class) as usize];
        let h = &g.hold;
        let node = Affine3A { translation: g.node.translation - glam::Vec3A::from(g.near), ..g.node };
        let back = node.inverse();
        // (from the world; and from where whatever hangs is measured, and back there again)
        let own = |p: Vec3| back.transform_point3(p - g.near) * 32.0;
        let from = |p: Vec3| back.transform_point3(p) * 32.0;
        let hung = |p: Vec3| node.transform_point3(p / 32.0);
        let tone = g.tone.x.clamp(0.0, 1.0);
        let down = Quat::from_mat3a(&g.node.matrix3).inverse() * Vec3::NEG_Y;
        let fold = h.fold.clamp(0.0, 1.0);
        // ---- what has to be where: joints of the back and the head, and roots of limbs that are held by their ends
        let pin = |b: B| h.pins.iter().find(|p| p.on == b && p.firm > 0.01);
        let there = [0, 1, 2, 3].map(|i| if i < 2 { self.has_arm(i) } else { self.has_leg(i - 2) });
        let long = [0, 1, 2, 3].map(|i| { let [_, a, b, c] = bones(i); [(self.rest.at(b) - self.rest.at(a)).length(), (self.rest.at(c) - self.rest.at(b)).length()] });
        // (a hand that is held by the knuckles is held by the wrist, that much nearer)
        let hands = [0, 1].map(|i| {
            let side = side_of(i);
            let [_, _, _, ha, fi, _] = B::arm(side);
            pin(fi).filter(|_| pin(ha).is_none()).map(|p| (own(p.at), p.firm, (self.rest.at(ha) - self.rest.at(fi)).length()))
        });
        // ---- set down on something flat, with their feet before them, one draws one's knees up. Nobody does that in a skirt (`HEM`): they kneel there and sit on their heels, and it lies over all of that
        // (one of cloth, or one that is a part of them and does not give)
        let stiff = d.make.and_then(|m| m.parts[1]).is_some_and(|p| habit::habit(p.class, p.model).skirted);
        let skirted = self.cloth.is_some() || stiff;
        let above = |p: Vec3| h.floor.map(|y| (hung(p).y + g.near.y - y) * 32.0);
        let hip = above(self.rest.at(B::ThighL)).filter(|o| down.y < -0.7 && skirted && there[2] && there[3] && h.sits < 0.5 && *o < 0.30 * (long[2][0] + long[2][1]));
        let kneels = hip.is_some();
        // (their hips as high as a shin and what is over it; and so far their knees are under that, on whatever it is)
        let shin = s.leg(1.0, 16.0).hb;
        let sits = if stiff { long[2][0] * 0.98 + s.leg(1.0, 12.0).hf } else { s.leg(1.0, 5.0).hb + 2.0 * shin + 0.3 * k };
        let rises = hip.map_or(0.0, |o| (sits - o).clamp(-5.0 * k, if stiff { 16.0 } else { 6.0 } * k));
        let knees = ((hip.map_or(0.0, |o| o + rises) - s.leg(1.0, 12.0).hf) / long[2][0].max(1.0)).clamp(0.0, if stiff { 0.995 } else { 0.7 });
        g.kneels = hip.map(|o| self.rest.at(B::ThighL).y - o);
        let mut aims: Vec<Aim> = Vec::with_capacity(12);
        for p in h.pins.iter().filter(|p| p.firm > 0.01) {
            let (at, firm) = (own(p.at), p.firm.clamp(0.0, 1.0));
            if let Some(on) = BACK.iter().position(|b| *b == p.on) {
                aims.push(Aim { on, off: p.off, at, least: 0.0, most: 0.0, firm });
                continue;
            }
            for i in (0..4).filter(|i| there[*i] && !(kneels && *i > 1)) {
                let [par, a, b, c] = bones(i);
                let on = BACK.iter().position(|x| *x == par).unwrap_or(0);
                let off = self.rest.at(a) - self.rest.at(par);
                let [l1, l2] = long[i];
                // (a cuff on a chain gives so far)
                let play = h.play[i] * 32.0;
                let (least, most) = if p.on == a { (0.0, 0.0) } else if p.on == b { (l1 * 0.996, l1) } else if p.on == c { ((l1 - l2).abs() + 0.06 * l1, (l1 + l2) * 0.9985) } else if i < 2 && p.on == B::arm(side_of(i))[4] { ((l1 - l2).abs() * 0.5, (l1 + l2) * 0.9985 + (self.rest.at(c) - self.rest.at(p.on)).length()) } else { continue };
                aims.push(Aim { on, off, at, least: if p.on == c { (least - play).max(0.0) } else { least }, most: if p.on == c { most + play } else { most }, firm });
            }
        }
        let mut r = BACK.map(|b| pose.rot[b.i()]);
        // (whoever draws themselves up by what has their wrists comes up as far as that; and the arms have to do it)
        let up = Vec3::Y * ((-g.want.sinks * k * tone).clamp(-h.lifts * 32.0, h.lifts * 32.0) + rises);
        self.settle(&mut r, &mut g.back, &mut g.gave, &mut g.slip, up, &mut aims, dt, g.fresh);
        for (b, q) in BACK.into_iter().zip(r) {
            pose.rot[b.i()] = q;
        }
        pose.shift = g.slip + up;
        if fold > 0.0 {
            for b in BACK {
                if let Some(q) = ball(b) { pose.rot[b.i()] = pose.rot[b.i()].slerp(q, fold); }
            }
        }
        let mut fr = Frames::solve(&self.rest, pose);
        // ---- whoever lies on something has their head on it and not in it: the larger it is, the nearer their chin is to their breast
        if h.floor.is_some() && down.y > -0.7 && fold < 0.3 && pin(B::Neck).is_none() && pin(B::Head).is_none() {
            let e = [s.head_w * 0.5 - 0.3, s.head_d * 0.5 - 0.3];
            for _ in 0..3 {
                let m = fr.skin(&self.rest, B::Head.i());
                let (mut low, mut at) = (0.0f32, Vec3::ZERO);
                for n in 0..8 {
                    let q = m.transform_point3(Vec3::new(if n & 1 == 0 { -e[0] } else { e[0] }, s.chin + if n & 2 == 0 { 0.8 } else { s.head_h - 0.4 }, if n & 4 == 0 { -e[1] } else { e[1] }));
                    let o = above(q).unwrap_or(0.0);
                    if o < low { (low, at) = (o, q); }
                }
                if low > -0.15 { break; }
                let arm = at - fr.pos(B::Neck);
                let turn = Quat::from_axis_angle(arm.cross(-down).normalize_or(Vec3::X), (-low / beside(arm, down).length().max(2.5 * k)).min(0.5));
                pose.rot[B::Neck.i()] = (fr.rot(B::Chest).inverse() * turn * fr.rot(B::Neck)).normalize();
                fr.update_from(&self.rest, pose, B::Neck.i());
            }
        }

        // ---- arms and legs
        let turn = Quat::from_mat3a(&g.node.matrix3);
        let mats = [B::Chest, B::Pelvis, B::Head].map(|b| { let m = fr.skin(&self.rest, b.i()); (m, m.inverse()) });
        // (whoever lies there lies on something)
        let bed = if down.z.abs() > 0.60 { Some((down.z.signum(), if down.z > 0.0 { s.torso(5.0).hb.max(s.torso(17.0).hb) } else { s.torso(5.0).hf.max(s.torso(17.0).hf) } + self.rest.at(B::Pelvis).z)) } else { None };
        for i in 0..4 {
            let side = side_of(i);
            let arm = i < 2;
            if !arm && self.plan.way == Way::Roll {
                // (what it goes about on is bolted to it)
                bones(i)[1..].iter().for_each(|b| pose.rot[b.i()] = Quat::IDENTITY);
                g.limb[i].live = false;
                continue;
            }
            // (of a limb that has come off the place is kept: whoever took it still measures from there)
            let [par, a, b, c] = bones(i);
            let (ru, rl) = (self.rest.at(b) - self.rest.at(a), self.rest.at(c) - self.rest.at(b));
            let root = fr.pos(a);
            let base = fr.rot(if arm { B::Chest } else { B::Pelvis });
            let part = d.make.and_then(|m| m.parts[2 + i]);
            let (ill, works) = (part.map_or(0.0, |p| p.ill()), there[i] && part.is_none_or(|p| p.grade > 0));
            let fuse = self.works.as_ref().map_or(1.0, |w| w.live(if arm { Fuse::Arms } else { Fuse::Knees }));
            let heard = !h.numb(Seat::LIMBS[i]) as i32 as f32;
            let might = if h.numb(Seat::Torso) { ease(h.fight / 0.13) } else { tone }.min(fuse).max((d.signs.current > 0.5) as i32 as f32) * works as i32 as f32 * heard * (1.0 - d.woe.limp[i].clamp(0.0, 1.0)) * (1.0 - 0.45 * ill);
            // ---- as its works have it
            let mut goal = g.want.limb[i];
            // (whoever sits there has their legs before them, and little to do with them)
            if !arm && (h.sits > 0.0 || kneels) { goal = [goal[0] * 0.2, goal[1] * 0.25, 0.0, goal[3] * 0.25]; }
            for (n, a) in goal.iter_mut().enumerate() {
                *a += shakes(g.clock, 8.2, (i * 5 + n) as f32) * (g.want.jitter * 1.4 + 2.2 * ill * ill);
            }
            let class = part.map_or(manner.limb, |p| MANNERS[p.class as usize].limb);
            let q = &mut g.limb[i];
            if g.fresh || !q.live {
                q.a = goal;
                q.v = [0.0; 4];
            }
            q.motor(&goal, class, ill, dt);
            let (uq, lq) = laid_out(i, &q.a);
            let mut want = [root + base * uq * ru, Vec3::ZERO];
            want[1] = want[0] + base * uq * lq * rl;
            // ---- a hand that has been sent somewhere goes there, as fast as such a hand goes
            let sent = if arm { g.want.sent[i] } else { None };
            let on = q.sent.to(sent.map_or(0.0, |s| s.3), 0.06, dt).clamp(0.0, 1.0);
            if let Some((p, ..)) = sent {
                if q.sent.x < 0.05 { q.to = Follow::at(want[1]); }
                q.to.to(p, 0.30 / class[0].max(0.8), dt);
            }
            if on > 0.01 {
                let l = limb(root, q.to.x, base * Vec3::new(side * 0.6, -0.8, 0.25), ru, rl, false);
                want = [want[0].lerp(l.mid, on), want[1].lerp(l.end, on)];
            }
            // ---- and what comes of that
            let lens = long[i].map(|l| l / 32.0);
            let begins = !q.live;
            if begins {
                let (was, up) = match &g.from {
                    Some((_, n)) if g.fresh => { let of = |b: B| n.transform_point3(self.frames.pos(b) / 32.0) - g.near; ([of(b), of(c)], of(a)) }
                    _ => (if g.fresh { want } else { [fr.pos(b), fr.pos(c)] }.map(hung), hung(root)),
                };
                (q.p, q.was, q.from, q.live) = (was, was, up, true);
            }
            let room = if arm { s.arm(side, 14.0).hw + 0.5 * k } else { 0.0 };
            let out = |p: Vec3| {
                let mut m = from(p);
                if let Some((way, far)) = bed {
                    // (as far as an arm is thick over it)
                    let far = far - 1.2 * k;
                    if m.z * way > far { m.z = far * way; }
                }
                if let Some(y) = h.floor {
                    // (nor through the floor)
                    let low = hung(m).y + g.near.y - y - if arm { 0.02 } else { self.rest.at(c).y / 32.0 };
                    if low < 0.0 { m = from(hung(m) - Vec3::Y * low); }
                }
                if arm && fold < 0.3 {
                    for ((there, inv), lo, hi) in [(&mats[0], 0.6f32, 9.0f32), (&mats[1], 11.0, 20.0)] {
                        let q = inv.transform_point3(m);
                        let row = (s.shoulder - q.y) / (s.shoulder - s.crotch) * 20.0;
                        if row < lo || row > hi { continue; }
                        let c = s.torso(row);
                        let (dx, df, db) = (c.hw + room - q.x * side, c.hf + room + q.z, c.hb + room - q.z);
                        if dx > 0.0 && df > 0.0 && db > 0.0 {
                            let q = if dx < df && dx < db { Vec3::new(side * (c.hw + room), q.y, q.z) } else if df < db { Vec3::new(q.x, q.y, -c.hf - room) } else { Vec3::new(q.x, q.y, c.hb + room) };
                            m = there.transform_point3(q);
                        }
                    }
                    // nor through their own head
                    let q = mats[2].1.transform_point3(m) - Vec3::new(0.0, s.chin + s.head_h * 0.5, 0.0);
                    let e = Vec3::new(s.head_w, s.head_h, s.head_d) * 0.5 + 0.8 * k;
                    if q.x.abs() < e.x && q.y.abs() < e.y && q.z.abs() < e.z {
                        let gap = e - q.abs();
                        let q = if gap.z < gap.x && gap.z < gap.y { Vec3::new(q.x, q.y, e.z * if q.z > 0.0 { 1.0 } else { -1.0 }) } else if gap.x < gap.y { Vec3::new(e.x * q.x.signum(), q.y, q.z) } else { Vec3::new(q.x, e.y * q.y.signum(), q.z) };
                        m = mats[2].0.transform_point3(q + Vec3::new(0.0, s.chin + s.head_h * 0.5, 0.0));
                    }
                }
                hung(m)
            };
            // (whoever has only just been seized does not do all of that at once)
            let might = if g.from.is_some() { might * ease(g.since / SEIZED) } else { might };
            let f = Fall { root: hung(root), base: turn * base, long: lens, side, arm, want: want.map(hung), pull: 26.0 * might, out: &out };
            // ---- what is held of it, and how fast
            let mut to = Vec3::ZERO;
            let mut firm = 0.0f32;
            if let Some(p) = pin(c).filter(|_| arm || !kneels) {
                (to, firm) = (own(p.at), p.firm.clamp(0.0, 1.0));
                // (a large foot stands on the floor as well, and not in it, wherever its ankle was wanted)
                if let Some(o) = above(to).filter(|_| !arm && down.y < -0.7) { to -= down * (self.rest.at(c).y - o).clamp(0.0, 3.0 * k); }
                // (a strap gives, for whoever makes something of it; a clamp does not, the less the further it has shut)
                if !arm { firm *= 1.0 - 0.6 * g.want.kicks[i - 2] * (1.0 - ease((firm - 0.70) / 0.28)); }
            }
            if let (true, Some((at, w, long))) = (arm, hands.get(i).copied().flatten()) {
                (to, firm) = (at - (at - root).normalize_or(Vec3::NEG_Y) * long, w.clamp(0.0, 1.0));
            }
            let joint = pin(b).map(|p| (own(p.at), p.firm.clamp(0.0, 1.0)));
            let before = q.p;
            // (what has them by a chain has them only as far as that goes: within it a hand is their own)
            let play = h.play[i];
            if firm < 0.999 || play > 0.0 {
                // (whoever is first seen there has been hanging there for a while)
                let warm = if g.fresh && g.from.is_none() { 14 } else { 0 };
                for _ in 0..warm { f.step(q, 0.1); }
                f.step(q, dt);
            }
            let (mid, end) = (from(q.p[0]), from(q.p[1]));
            if play > 0.0 && firm > 0.0 { to += (end - to).clamp_length_max(play * 32.0); }

            // ---- which way it is bent: as it falls, or as it would be with its end held; and that does not change all at once
            let there_ = end.lerp(to, firm);
            let line = (there_ - root).normalize_or(Vec3::NEG_Y);
            let off = beside(mid - root, (end - root).normalize_or(Vec3::NEG_Y));
            let own_pole = if arm { base * Vec3::new(side * 0.35, 0.0, 1.0) } else { base * Vec3::new(side * 0.06, 0.0, -1.0) };
            let falls = (off + own_pole * (1.3 * k - off.length()).max(0.05 * k)).normalize_or(own_pole);
            let folds_to = |u: Vec3| turn.inverse() * f.fold(turn * u);
            let u = joint.filter(|j| j.1 > 0.5).map_or(mid - root, |j| j.0 - root).normalize_or(line);
            let natural = u.cross(folds_to(u));
            let bent = if joint.is_some_and(|j| j.1 > 0.5) {
                // (an elbow that is held turns with whatever has the hand, and folds the way it does if nothing has)
                let over = beside((end - mid).lerp(to - u * ru.length() - root, ease(firm)), u);
                let far = ease((over.length() / rl.length() - 0.06) / 0.2) * if arm { 1.0 } else { ease(firm) };
                u.cross(folds_to(u).lerp(over.normalize_or(folds_to(u)), far).normalize_or(folds_to(u)))
            } else if firm > 0.0 {
                // (limp, an elbow falls; and whoever pulls turns it out)
                let pulls = beside(base * stands_out(arm, side, base.inverse() * line, g.want.flare[i]), line).normalize_or(own_pole);
                let hangs = if arm { beside(down, line) + beside(own_pole, line) * 0.35 } else { beside(own_pole, line) + beside(down, line) * 0.35 }.normalize_or(own_pole);
                let folds = falls.lerp(hangs.lerp(pulls, might).normalize_or(pulls), ease(firm)).normalize_or(pulls);
                if arm && h.elbows > 0.0 { folds.lerp(beside(base * Vec3::new(side * 0.8, 1.3, 1.0), line).normalize_or(folds), ease(h.elbows)).normalize_or(folds).cross(line) } else { folds.cross(line) }
            } else if arm {
                falls.cross(line)
            } else {
                natural
            };
            // (an arm can be turned about itself a good way, and a leg hardly at all)
            let bent = towards(natural, bent.normalize_or(natural), if arm { 1.75 } else { 0.7 });
            let bent = (base.inverse() * bent).normalize_or(Vec3::X);
            if let (true, true, Some((_, n))) = (begins, g.fresh, &g.from) {
                // (it was bent some way or other until now)
                let was = turn.inverse() * Quat::from_mat3a(&n.matrix3) * self.frames.rot(a);
                q.hinge = base.inverse() * was * Vec3::X * if arm { 1.0 } else { -1.0 };
            }
            q.hinge = if begins && g.from.is_none() { bent } else { towards(q.hinge, bent, (9.0 + 16.0 * (off.length() / (3.0 * k)).min(1.0) * (1.0 - firm)) * dt) };
            let hinge = base * q.hinge;

            // ---- where the middle and the end of it are: as they fall, or as something has them
            let (mut u, mut v) = ((mid - root).normalize_or(line), (end - mid).normalize_or(line));
            if firm > 0.0 {
                let pole = line.cross(hinge).normalize_or(own_pole);
                let l = if arm { limb(root, there_, pole, ru, rl, false) } else { folds(root, there_, pole, ru, rl, true) };
                u = part_way(u, (l.mid - root).normalize_or(u), ease(firm));
            }
            if let Some((at, w)) = joint {
                u = part_way(u, (at - root).normalize_or(u), w);
            }
            // (under a skirt legs stay together, and under it, whatever has hold of them and whatever they do about it: nobody's skirt goes up in here)
            let hem = !arm && skirted;
            let sits = if arm { 0.0 } else if kneels { 1.0 } else { ease(h.sits) };
            // (on a seat a thigh lies on that, level, one beside the other; and what is below the knee hangs, as far as nothing has it)
            if sits > 0.0 { u = part_way(u, base * if kneels { Vec3::new(0.0, -knees, -(1.0 - knees * knees).sqrt()) } else { Vec3::new(0.0, -0.06, -1.0).normalize() }, sits); }
            if hem { u = under_the_hem(base, side, u, &[HEM[0][0], HEM[0][1] + (1.51 - HEM[0][1]) * sits, HEM[0][2]]); }
            // (torn at by something that has only half got hold of it a limp arm flies about; but no faster than that)
            let (was, reined) = (q.way.map(|w| base * w), arm && !begins && !g.fresh && firm < 0.98 && joint.is_none());
            if reined { u = towards(was[0], u, 22.0 * dt); }
            let mid = root + u * ru.length();
            v = part_way(v, (there_ - mid).normalize_or(v), if firm > 0.0 { ease(firm) } else { 0.0 });
            // (an elbow that has been set stays as it has been set, as far as nothing has the wrist)
            if let Some(e) = Some(i).filter(|_| arm).and_then(|i| h.bent[i][0]) { v = part_way(v, Quat::from_axis_angle(hinge.normalize_or(base * Vec3::X), e.to_radians()) * u, 1.0 - ease(firm)); }
            if kneels && !arm { v = part_way(v, base * Vec3::new(side * -0.04, -0.03, 1.0).normalize(), 0.97); }
            if hem { v = under_the_hem(base, side, v, &[HEM[1][0], HEM[1][1], if kneels { 1.50 } else { HEM[1][2] }]); }
            if reined { v = towards(was[1], v, 26.0 * dt); }
            q.way = [base.inverse() * u, base.inverse() * v];
            let end = mid + v * rl.length();
            let l = {
                let f = beside(hinge.cross(u), u).normalize_or(folds_to(u));
                let up = super::ik::basis(-u, if arm { -f } else { f });
                let fix = |r: Vec3| super::ik::basis(-r, Vec3::Z).inverse();
                super::ik::Limb { upper: up * fix(ru), lower: Quat::from_rotation_arc(u, v) * up * fix(rl), mid, end }
            };
            pose.rot[a.i()] = fr.rot(par).inverse() * l.upper;
            pose.rot[b.i()] = l.upper.inverse() * l.lower;
            if firm > 0.0 || joint.is_some() {
                // (so that it goes on from there, and as fast as it was, when it is let go of)
                let k = firm.max(joint.map_or(0.0, |j| j.1));
                let n = (dt * 150.0).ceil().clamp(1.0, 18.0);
                for (i, p) in [l.mid, l.end].into_iter().enumerate() {
                    let to = q.p[i].lerp(hung(p), k);
                    let v = (to - before[i]) / n;
                    q.was[i] = (q.was[i] + to - q.p[i]).lerp(to - v.clamp_length_max(0.03), k);
                    q.p[i] = to;
                }
                q.from = hung(root);
            }

            // ---- and the end of it: a hand like a glove on a nail, or a fist; a foot that points at the floor
            let way = (l.end - l.mid).normalize_or(Vec3::NEG_Y);
            let falls = l.lower.inverse() * Quat::IDENTITY.slerp(Quat::from_rotation_arc(way, if way.dot(down) < -0.98 { base * Vec3::X } else { down }), 0.65) * l.lower;
            let jit = shakes(g.clock, 9.1, 40.0 + i as f32) * (g.want.jitter + 3.0 * ill * ill);
            if arm {
                let [_, _, _, ha, fi, tb] = B::arm(side);
                let shut = g.want.end[i].clamp(0.0, 1.0);
                let mut hand = rx(10.0 * drifts(g.clock * 1.7, 50.0 + i as f32) + jit) * rz(-side * 6.0) * own::wrist_of(g.want.wrist[i], side);
                if let Some((_, fingers, palm, _)) = sent.filter(|_| on > 0.01) {
                    hand = hand.slerp(clamp_rot(l.lower.inverse() * self.palmed(fingers, palm, side), 1.35), on);
                }
                pose.rot[ha.i()] = clamp_rot(falls, 1.15).slerp(hand, might);
                let grip = h.fist[i].map_or(26.0 + ((8.0 + 78.0 * shut) - 26.0) * might, |f| 4.0 + 84.0 * f.clamp(0.0, 1.0));
                pose.rot[fi.i()] = rz(-side * grip);
                if let Some((at, w, _)) = hands[i] {
                    // (by the knuckles: then the hand points to where they are)
                    let own = l.lower * pose.rot[ha.i()];
                    let to = Quat::from_rotation_arc((own * (self.rest.at(fi) - self.rest.at(ha))).normalize_or(way), (at - l.end).normalize_or(way));
                    pose.rot[ha.i()] = pose.rot[ha.i()].slerp((l.lower.inverse() * to * own).normalize(), w.clamp(0.0, 1.0));
                }
                let shut = h.fist[i].unwrap_or(shut * might);
                let (own, k) = g.want.thumb[i];
                let thumb = rz(-side * grip * 0.45) * ry(side * 30.0 * shut);
                pose.rot[tb.i()] = if h.fist[i].is_some() { thumb } else { thumb.slerp(rz(-side * (8.0 + 78.0 * own) * 0.45) * ry(side * 30.0 * own), k * might) };
                // ---- one that has been set, joint by joint, and one whose palm is turned somewhere
                let set = &h.bent[i];
                if let Some(w) = set[1] { pose.rot[ha.i()] = rz(-side * w); }
                if let Some(f) = set[2] { pose.rot[fi.i()] = rz(-side * f); }
                if let Some(t) = set[3] { pose.rot[tb.i()] = rz(-side * t) * ry(side * 30.0 * t / 40.0); }
                if let Some((to, much)) = h.palm[i] {
                    let to = (turn.inverse() * to).normalize_or(Vec3::NEG_Y);
                    let fingers = (way - to * way.dot(to) * 0.96).normalize_or(base * Vec3::NEG_Z);
                    let q = pose.rot[ha.i()].slerp(clamp_rot(l.lower.inverse() * self.palmed(fingers, to, side), 2.6), much.clamp(0.0, 1.0));
                    // (most of that is a matter of the forearm, and not of the wrist)
                    let twist = { let t = 2.0 * q.y.atan2(q.w); (t + PI).rem_euclid(TAU) - PI } * 0.8;
                    let set = set[1].map_or(Quat::IDENTITY, |w| rz(-side * w));
                    pose.rot[b.i()] *= Quat::from_rotation_y(twist);
                    pose.rot[ha.i()] = Quat::from_rotation_y(-twist) * q * set;
                }
            } else {
                let [_, _, ft, toe] = B::leg(side);
                let limp = clamp_rot(falls, 0.35) * rx(-34.0);
                let foot = limp.slerp(rx(-g.want.end[i] + jit) * ry(-side * 5.0), might);
                // (the instep lies on the floor)
                let foot = if kneels { rx(-66.0) } else { foot };
                // (on a floor it stands, as flat as the ankle lets it, and comes up over the toes when it is taken off it)
                let over = h.floor.map(|y| g.node.transform_point3(l.end / 32.0).y - y - self.rest.at(c).y / 32.0);
                let on = over.map_or(0.0, |o| firm * (1.0 - ((o - 0.10 * k) / (0.14 * k)).clamp(0.0, 1.0)));
                let ahead = turn * Vec3::NEG_Z;
                let flat = turn.inverse() * Quat::from_rotation_y((-ahead.x).atan2(-ahead.z)) * rx(-(over.unwrap_or(0.0).max(0.0) * 260.0 / k).min(38.0)) * ry(-side * 7.0);
                let flat = clamp_rot(l.lower.inverse() * flat, 1.1);
                pose.rot[ft.i()] = foot.slerp(flat, on);
                // (and with whatever they do about it the toes do not go through it either)
                for much in [0.5, 1.0] {
                    let tip = l.end + l.lower * pose.rot[ft.i()] * (self.rest.at(toe) - self.rest.at(ft));
                    if down.y > -0.7 || above(tip).is_none_or(|o| o > 0.4 * k) { break; }
                    pose.rot[ft.i()] = foot.slerp(flat, on.max(much));
                }
                pose.rot[toe.i()] = rx(12.0 * might * (1.0 - on) * drifts(g.clock * 2.1, 60.0 + i as f32));
            }
            if fold > 0.0 {
                for x in [a, b, c] {
                    if let Some(q) = ball(x) { pose.rot[x.i()] = pose.rot[x.i()].slerp(q, fold * (1.0 - firm)); }
                }
            }
            if let Some((was, _)) = &g.from {
                // (nor do a hand and a foot turn over at once)
                let k = ease(g.since / SEIZED);
                let ends = if arm { let [_, _, _, ha, fi, tb] = B::arm(side); [ha, fi, tb] } else { let [_, _, ft, toe] = B::leg(side); [ft, toe, toe] };
                for x in &ends[..if arm { 3 } else { 2 }] { pose.rot[x.i()] = was.rot[x.i()].slerp(pose.rot[x.i()], k); }
            }
            fr.update_from(&self.rest, pose, a.i());
        }
    }

    /// What comes out of their mouth when it hurts, over all that they feel themselves.
    pub(super) fn cries(&mut self, d: &Drive) {
        let Some(g) = &self.grip else { return };
        let f = &mut self.face;
        let (much, since) = g.ache;
        let awake = self.works.as_ref().map_or(1.0, |w| w.live(Fuse::Eyes)) * (!d.signs.dead) as i32 as f32;
        let cry = much * ease(since / 0.07) * (1.0 - ease((since - 0.35 - 0.55 * much) / 0.45)) * awake;
        if cry < 0.02 {
            return;
        }
        f.open = f.open.max(cry * (0.86 + 0.14 * (g.clock * 23.0).sin()));
        f.wide += (0.62 - f.wide) * cry;
        f.smile += (-0.7 - f.smile) * cry;
        f.teeth *= 1.0 - 0.6 * cry;
        // wide open first, and then screwed up
        let shut = ease((since - 0.12) / 0.14) * cry;
        for i in 0..2 {
            f.lid[i] += (1.28 - 1.05 * shut - f.lid[i]) * cry;
            f.squint[i] = f.squint[i].max(shut);
            f.brow[i] += ((0.9 - 1.5 * shut) - f.brow[i]) * cry;
        }
    }

    /// Only a head: it is where the end of its neck is, and what it can do on the end of that is little enough (`only_head`).
    pub(super) fn head_held(&mut self) {
        let end = self.neck_now();
        let end = Affine3A { translation: end.translation / 32.0, ..end };
        let only = self.plan.way == Way::Head;
        if let Some(g) = &mut self.grip {
            if only {
                // (one that has only just come off looks where it looked; whatever it does by itself begins from there)
                let own = Quat::from_mat3a(&end.matrix3).inverse().slerp(Quat::IDENTITY, ease(g.alone.unwrap_or(9.0) / 0.5));
                g.node = g.hold.seat * Affine3A::from_quat(own) * Affine3A::from_translation(-Vec3::from(end.translation));
            } else if g.hold.neck {
                g.node = g.hold.seat * end.inverse();
            }
        }
    }
    /// How much of its rocking and leaning is left to a head that something has hold of.
    pub(super) fn head_free(&self) -> f32 {
        self.grip.as_ref().map_or(1.0, |g| 0.30 + 0.70 * g.hold.fight.clamp(0.0, 1.0))
    }
}

/// Of a piece of somebody with nobody in it, in the clutches of something: a trunk with whatever is on it, a leg.
impl Make {
    pub fn lump(l: &Lump) -> Make {
        let mut parts = [None; 6];
        parts[l.limb.seat.i()] = Some((&l.limb).into());
        if l.limb.seat == Seat::Torso {
            for (p, o) in parts[2..].iter_mut().zip(&l.on) { *p = o.as_ref().map(|o| o.into()); }
        }
        Make { class: l.limb.class, model: l.limb.model, go: crate::droid::Go::Not, gear: l.limb.model().gear, parts, servo: 0.0, poise: 0.0, tempo: 0.0, ghost: false, charge: 0.0, on: false, boot: 0.0, dread: 0.0, left: false, held: false, turn: None }
    }
}

// ------------------------------------------------------------------------------------------ what has come off

/// A limb that is nobody's any more, and hangs from whatever has it: it begins in the bend it had on them, and ends as such a thing lies.
#[derive(Clone, Debug)]
pub struct Shed {
    pub seat: Seat,
    /// how long its bones are and which way they went, texels; how they are turned, each against the one before
    rest: [Vec3; 2],
    pub rot: [Quat; 4],
    /// how it lies in the end
    goal: [Quat; 4],
    /// of the joint in the middle: how far it is bent, and how fast that changes; radians
    bent: f32,
    speed: f32,
    was: Option<(Vec3, Vec3)>,
    /// seconds since
    pub t: f32,
    /// what its hand was in the habit of doing, if it was one of those that are never quite still
    on: Option<Box<own::Doing>>,
    /// which of its joints have been set, and stay so
    set: [bool; 4],
}
impl Shed {
    /// Its bones after the one it was on by: elbow, wrist, fingers, thumb; knee, ankle and toes.
    pub fn bones(seat: Seat) -> [B; 5] {
        let side = seat.side();
        if seat.arm() { let [_, a, b, c, f, t] = B::arm(side); [a, b, c, f, t] } else { let [a, b, c, t] = B::leg(side); [a, b, c, t, t] }
    }
    /// As it is on them at this moment. `lies`: how the thing will lie when nobody has touched it for a while (`droid::form::slack`).
    pub fn of(a: &Animator, seat: Seat, lies: &Pose) -> Shed {
        let b = Shed::bones(seat);
        let of = |p: &Pose| [1, 2, 3, 4].map(|n| p.rot[b[n].i()]);
        Shed { seat, rest: [a.rest.at(b[1]) - a.rest.at(b[0]), a.rest.at(b[2]) - a.rest.at(b[1])], rot: of(&a.pose), goal: of(lies), bent: 0.0, speed: 0.0, was: None, t: 0.0, on: a.hand_goes_on(seat).map(Box::new), set: [false; 4] }
    }
    /// It goes on holding what it held: bent like that and shut like that, as in [`Hold::bent`]. What nobody says anything of lies as it would have.
    pub fn holds(&mut self, bent: &[Option<f32>; 4]) {
        if !self.seat.arm() { return; }
        let side = self.seat.side();
        let of = [bent[0].map(rx), bent[1].map(|w| rz(-side * w)), bent[2].map(|f| rz(-side * f)), bent[3].map(|t| rz(-side * t) * ry(side * 30.0 * t / 40.0))];
        for (n, q) in of.into_iter().enumerate() { if let Some(q) = q { self.goal[n] = q; self.set[n] = true; } }
    }
    /// It came off long ago, and lies as it lies.
    pub fn settle(&mut self) {
        (self.rot, self.speed, self.was, self.t) = (self.goal, 0.0, None, 99.0);
    }
    /// `root`: the joint it was on by, in the world, metres.
    pub fn step(&mut self, root: &Affine3A, dt: f32) {
        self.t += dt;
        let q = Quat::from_mat3a(&root.matrix3).normalize();
        let at = Vec3::from(root.translation);
        let (was, speed) = self.was.unwrap_or((at, Vec3::ZERO));
        let v = if dt > 1e-4 && (at - was).length() < 1.0 { (at - was) / dt } else { Vec3::ZERO };
        let pull = Vec3::NEG_Y * 9.8 - ((v - speed) / dt.max(1e-3)).clamp_length_max(24.0) * 0.6;
        self.was = Some((at, v));
        // the lower half falls about the joint in the middle, as far as that goes; and what is in there holds it a little to where it will lie in the end
        let arm = self.seat.arm();
        let n = (dt * 120.0).ceil().clamp(1.0, 14.0);
        let h = dt / n;
        let way = (self.rest[1]).normalize_or(Vec3::NEG_Y);
        for _ in 0..n as i32 {
            let low = q * (self.rot[0] * way);
            let axis = q * (self.rot[0] * Vec3::X);
            let fall = axis.dot(low.cross(pull)) / (self.rest[1].length() / 32.0).max(0.08);
            let home = between(self.rot[0], self.goal[0]).x;
            self.speed = (self.speed + (fall * 0.55 + home * 26.0) * h) * (-4.6 * h).exp();
            let step = (self.speed * h).clamp(-0.12, 0.12);
            let next = self.rot[0] * Quat::from_rotation_x(step);
            let bend = fold_of(next);
            let (lo, hi) = if arm { (0.02, 2.4) } else { (-2.5, -0.02) };
            if self.set[0] || bend < lo && step < 0.0 || bend > hi && step > 0.0 { self.speed *= -0.15; } else { self.rot[0] = next; }
        }
        let k = 1.0 - (-dt / 0.45).exp();
        // (sideways it is only as it will be)
        let q1 = self.rot[0];
        self.rot[0] = if self.set[0] { q1.slerp(self.goal[0], k) } else { Quat::from_rotation_x(fold_of(q1)).slerp(q1, (-dt / 0.6).exp()).normalize() };
        for n in 1..4 {
            self.rot[n] = self.rot[n].slerp(self.goal[n], k);
        }
        // there is something left in it that has not heard yet: the hand opens and shuts, or does what it has always done
        let late = ease((self.t - 0.7) / 0.5) * (1.0 - ease((self.t - 6.5) / 2.0));
        if late > 0.0 && arm && !self.set[2] {
            let (side, i) = (self.seat.side(), (self.seat == Seat::ArmR) as usize);
            if let Some(o) = &mut self.on {
                // (slower and slower)
                o.step(dt * (1.15 - 0.09 * self.t).max(0.4));
                let n = o.now();
                let ((f, k), (t, l)) = (n.fist(i), n.thumb(i));
                self.rot[1] = self.rot[1].slerp(own::wrist_of(n.wrist(i), side), (late * 0.5).min(1.0));
                self.rot[2] = self.rot[2].slerp(rz(-side * (8.0 + 78.0 * f)), k * late);
                self.rot[3] = self.rot[3].slerp(rz(-side * (8.0 + 78.0 * t) * 0.45) * ry(side * 30.0 * t), l * late);
            } else {
                let s = (self.t * 1.9).sin().max(0.0).powi(2) * late;
                self.rot[2] = self.rot[2].slerp(rz(-side * 82.0), s * 0.6);
            }
        }
    }
    /// Where its two joints are, in the world: elbow and wrist, knee and ankle.
    pub fn joints(&self, root: &Affine3A, rest: &Rest) -> [Vec3; 2] {
        let v = self.frames(root, rest);
        [1, 2].map(|n| v[n].1.transform_point3(rest.at(v[n].0) / 32.0))
    }
    /// Where each of its bones is, in the world, metres, for whoever has the mesh of it: from the space it was cut in to there.
    pub fn frames(&self, root: &Affine3A, rest: &Rest) -> [(B, Affine3A); 5] {
        let b = Shed::bones(self.seat);
        let mut at = [*root; 5];
        let small = |v: Vec3| v / 32.0;
        let on = |x: Affine3A, d: Vec3, q: Quat| x * Affine3A::from_rotation_translation(q, small(d));
        at[1] = on(at[0], rest.at(b[1]) - rest.at(b[0]), self.rot[0]);
        at[2] = on(at[1], rest.at(b[2]) - rest.at(b[1]), self.rot[1]);
        at[3] = on(at[2], rest.at(b[3]) - rest.at(b[2]), self.rot[2]);
        at[4] = if self.seat.arm() { on(at[2], rest.at(b[4]) - rest.at(b[2]), self.rot[3]) } else { at[3] };
        [0, 1, 2, 3, 4].map(|n| (b[n], at[n] * Affine3A::from_translation(-small(rest.at(b[n])))))
    }
}
/// How far a turn goes about its own x, radians.
fn fold_of(q: Quat) -> f32 {
    let q = if q.w < 0.0 { -q } else { q };
    2.0 * q.x.atan2(q.w)
}
/// The turn from one way of lying to another, the short way round.
fn between(a: Quat, b: Quat) -> Vec3 {
    let q = a.inverse() * b;
    (if q.w < 0.0 { -q } else { q }).to_scaled_axis()
}

#[cfg(test)]
pub mod tests {
    use super::super::gait::tests::{drive, one, sorts, whole, FLAT};
    use super::*;
    use crate::droid::code::Cast;
    use crate::droid::form::{self, Figure};
    use crate::droid::{book, Droid};

    pub const DT: f32 = 1.0 / 60.0;

    /// Every model there is, whole.
    pub fn everybody() -> Vec<(String, Droid)> {
        let mut r = Rng::new(612);
        let mut v = vec![];
        for c in Class::ALL {
            for i in 0..book::models(c).len() as u8 {
                v.push((format!("{} {i}", c.name()), Droid::new(c, i, &mut r)));
            }
        }
        v
    }
    /// Some place in the world, turned any way, for a machine to stand in.
    pub fn somewhere(n: usize) -> Affine3A {
        Affine3A::from_rotation_translation(Quat::from_rotation_y(n as f32 * 1.7), Vec3::new(12.0 + n as f32, 66.0, -7.0))
    }
    /// Where a joint of theirs is in the world.
    pub fn at(a: &Animator, b: B) -> Vec3 {
        a.node().expect("held").transform_point3(a.frames.pos(b) / 32.0)
    }
    /// Clamps on whatever there is of them that can be clamped, where it would be if they hung there quietly: `how` picks which, and which way the arms are.
    fn clamps(a: &Animator, seat: &Affine3A, how: usize) -> Vec<Pin> {
        let hips = a.rest.at(B::Pelvis);
        let world = |p: Vec3| seat.transform_point3((p - hips) / 32.0);
        let mut v = vec![];
        let pin = |on: B, p: Vec3| Pin { on, off: Vec3::ZERO, at: world(p), firm: 1.0 };
        for i in 0..4 {
            let side = side_of(i);
            if !(if i < 2 { a.has_arm(i) } else { a.has_leg(i - 2) }) { continue; }
            let [_, r, m, e] = bones(i);
            let (root, l1, l2) = (a.rest.at(r), (a.rest.at(m) - a.rest.at(r)).length(), (a.rest.at(e) - a.rest.at(m)).length());
            let way = if i < 2 { [Vec3::new(side * 0.6, 0.75, -0.1), Vec3::new(side, 0.12, 0.25), Vec3::new(side * 0.25, -0.5, -0.8), Vec3::new(side * 0.3, -1.0, 0.0)][how % 4] } else { [Vec3::new(side * 0.12, -1.0, 0.05), Vec3::new(side * 0.35, -0.9, -0.2), Vec3::new(side * 0.1, -0.5, -0.85)][how % 3] }.normalize();
            let far = [0.97, 0.80, 0.90][(how + i) % 3] * (l1 + l2);
            let l = if i < 2 { limb(root, root + way * far, Vec3::new(side * 0.6, -0.8, 0.3), a.rest.at(m) - a.rest.at(r), a.rest.at(e) - a.rest.at(m), false) } else { folds(root, root + way * far, Vec3::new(side * 0.1, 0.1, -1.0), a.rest.at(m) - a.rest.at(r), a.rest.at(e) - a.rest.at(m), true) };
            match (how + i) % 5 { 0 => v.push(pin(m, l.mid)), 1 => v.extend([pin(m, l.mid), pin(e, l.end)]), _ => v.push(pin(e, l.end)) }
        }
        if a.has_trunk() && how % 3 == 1 { v.push(pin(B::Chest, a.rest.at(B::Chest))) }
        if a.has_trunk() && how % 4 == 2 { v.push(pin(B::Neck, a.rest.at(B::Neck))) }
        v
    }
    pub fn go(a: &mut Animator, m: &Make, secs: f32, hold: &mut dyn FnMut(f32) -> Hold, feel: &dyn Fn(&mut Drive), see: &mut dyn FnMut(&Animator, f32)) {
        let mut d = drive(&FLAT, m, Stance::Stand);
        feel(&mut d);
        for n in 0..(secs / DT) as i32 {
            let t = n as f32 * DT;
            a.held_by(Some(hold(t)));
            a.update(DT, &d);
            assert!(whole(a), "at {t:.2}");
            see(a, t);
        }
    }

    /// Whatever is clamped is where the clamp has it, however they fight it: to the breadth of a finger, for every model of every class; and where they are held for good
    /// they are to the hair.
    #[test]
    fn pins_hold_whoever_it_is() {
        let mut bad = vec![];
        let mut n = 0;
        for (k, (what, d)) in everybody().into_iter().enumerate() {
            for how in [k % 12, (k * 5 + 7) % 12] {
                let (mut a, m) = one(&d, &Cast::plain(), 3 + k as u64);
                let seat = somewhere(k) * Affine3A::from_quat(Quat::from_rotation_x([0.0, 0.0, -0.4, 1.2][k % 4]));
                a.held_by(Some(Hold { seat, ..Default::default() }));
                a.update(DT, &drive(&FLAT, &m, Stance::Stand));
                let mut pins = clamps(&a, &seat, how);
                n += pins.len();
                // (but not the legs of whoever wears a skirt, or has one: those stay under it, wherever the clamp is: `HEM`)
                if a.cloth.is_some() || m.parts[1].is_some_and(|p| habit::habit(p.class, p.model).skirted) { pins.retain(|p| ![-1.0f32, 1.0].iter().any(|s| B::leg(*s).contains(&p.on))); }
                let (mut off, mut gone) = ((0.0f32, B::Root, 0.0f32), 0.0f32);
                go(&mut a, &m, 5.0, &mut |t| Hold { seat, pins: pins.clone(), fight: 1.0, sees: Some(Vec3::from(seat.translation) + Vec3::new((t * 2.0).sin(), 1.0, -1.0)), ..Default::default() }, &|d| (d.mood.fear, d.mood.anger) = (0.8, 0.5), &mut |a, t| if t > 0.1 {
                    for p in &pins {
                        let e = (at(a, p.on) - p.at).length();
                        if e > off.0 { off = (e, p.on, t); }
                    }
                    // (these close in no time at all, which nothing in the works does: the seat has a fifth of a second to come to rest)
                    if t > 0.2 { gone = gone.max((at(a, B::Pelvis) - Vec3::from(seat.translation)).length()); }
                });
                if off.0 > 0.02 { bad.push(format!("{what}, clamped so ({how}): {:?} is {:.1} cm off after {:.1} s", off.1, off.0 * 100.0, off.2)); }
                if gone > 0.02 * a.shape.s.max(1.0) { bad.push(format!("{what}, clamped so ({how}): the seat gives {:.1} cm", gone * 100.0)); }
            }
        }
        assert!(n > 600, "{n}");
        assert!(bad.is_empty(), "{} times:\n  {}", bad.len(), bad.join("\n  "));
    }

    /// The clamps of a machine are where they are, and those who come into it are of all sizes: the ones it was made for hang in it as they should, and of the others the
    /// clamps have the hands all the same.
    #[test]
    fn small_and_large_in_the_same_clamps() {
        let (mut bad, mut n) = (vec![], 0);
        for (k, (what, d)) in everybody().into_iter().enumerate().filter(|(_, (_, d))| (1.5..2.05).contains(&d.tall()) && d.whole() && d.limbs[0].is_some() && d.limbs[2].is_some()) {
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let room = somewhere(k);
            let seat = room * Affine3A::from_translation(Vec3::new(0.0, 1.42, 0.1));
            let pins: Vec<Pin> = [(B::HandL, Vec3::new(-0.60, 1.86, 0.30)), (B::HandR, Vec3::new(0.60, 1.86, 0.30)), (B::FootL, Vec3::new(-0.17, 0.72, 0.12)), (B::FootR, Vec3::new(0.17, 0.72, 0.12))].map(|(on, p)| Pin { on, off: Vec3::ZERO, at: room.transform_point3(p), firm: 1.0 }).to_vec();
            let (mut off, mut gone) = (0.0f32, 0.0f32);
            go(&mut a, &m, 4.0, &mut |_| Hold { seat, pins: pins.clone(), fight: 0.8, ..Default::default() }, &|d| d.mood.fear = 0.7, &mut |a, t| if t > 0.2 {
                off = pins.iter().map(|p| (at(a, p.on) - p.at).length()).fold(off, f32::max);
                gone = gone.max((at(a, B::Pelvis) - Vec3::from(seat.translation)).length());
            });
            // (whoever has not the arms and legs for it is torn at; but the clamps have what they have)
            let hips = a.rest.at(B::Pelvis);
            let reach = [(B::UArmL, B::HandL, -0.60, 0.44, 0.20), (B::ThighL, B::FootL, -0.17, -0.70, 0.02)].iter().all(|(r, e, x, y, z)| { let l = (a.rest.at(*e) - a.rest.at(*r)).length() / 32.0; ((a.rest.at(*r) - hips) / 32.0 - Vec3::new(*x, *y, *z)).length() < l * 1.12 });
            if !reach { continue; }
            n += 1;
            if off > 0.03 || gone > 0.16 { bad.push(format!("{what}, {:.2} m: a clamp is {:.1} cm off, the seat has given {:.1}", d.tall(), off * 100.0, gone * 100.0)); }
        }
        assert!(n > 40, "{n}");
        assert!(bad.is_empty(), "{} of them:\n  {}", bad.len(), bad.join("\n  "));
    }

    /// Whoever wears a skirt keeps it where it is: clamps that pull their legs apart and up, and all they do about it themselves, lift neither thigh by more than a step on a stair does.
    #[test]
    fn nobodys_skirt_goes_up_in_here() {
        let mut r = Rng::new(31);
        let mut n = 0;
        for class in Class::ALL {
            let (c, d) = (Cast::of(&crate::droid::founder(class, &mut r)), Droid::new(class, 0, &mut r));
            let mut s = Figure::of(&d, c, 1.0).shape();
            s.drape = Some(crate::body::drape::Drape { from: 13.0, len: 14.0, flare: 0.6, stiff: 0.5, under: [0.0; 2], bell: false });
            let (mut a, m) = (Animator::new(s, Style::of(false, 0.5, 0.4, 0.6), true, 5), Make::of(&d, &c));
            if a.cloth.is_none() || !a.has_leg(0) || !a.has_leg(1) || a.plan.way == Way::Roll { continue; }
            n += 1;
            let seat = somewhere(n);
            let pin = |on: B, x: f32, y: f32, z: f32| Pin { on, off: Vec3::ZERO, at: seat.transform_point3(Vec3::new(x, y, z)), firm: 1.0 };
            let pins = vec![pin(B::FootL, -0.9, -0.2, -0.3), pin(B::FootR, 0.5, 0.1, -0.9)];
            for (fight, pins) in [(0.0, pins.clone()), (1.0, pins), (1.0, vec![])] {
                let mut most = 0.0f32;
                go(&mut a, &m, 5.0, &mut |_| Hold { seat, pins: pins.clone(), fight, ..Default::default() }, &|_| {}, &mut |a, _| {
                    let down = a.frames.rot(B::Pelvis) * Vec3::NEG_Y;
                    for side in [-1.0f32, 1.0] { let [t, k, ..] = B::leg(side); most = most.max((a.frames.pos(k) - a.frames.pos(t)).angle_between(down)); }
                });
                assert!(most < HEM[0][1] + 0.12, "{}: a thigh goes up {:.0} degrees with {} clamps, and {fight} of them fights it", class.name(), most.to_degrees(), pins.len());
            }
        }
        assert!(n > 0, "nobody wears a skirt");
    }
    /// Dropped, thrown up, caught again, turned over and swung about: whatever they wear goes along with them, and its hem stays below their hips, seen from where they
    /// have their feet; and folded up they keep their knees together under it.
    #[test]
    fn a_skirt_stays_down_however_they_fall() {
        let mut r = Rng::new(31);
        let (c, d) = (Cast::of(&crate::droid::founder(Class::Nandroid, &mut r)), Droid::new(Class::Nandroid, 0, &mut r));
        let mut s = Figure::of(&d, c, 1.0).shape();
        s.drape = Some(crate::body::drape::Drape { from: 13.0, len: 14.0, flare: 0.7, stiff: 0.4, under: [0.0; 2], bell: false });
        let (mut a, m) = (Animator::new(s, Style::of(false, 0.5, 0.4, 0.6), true, 5), Make::of(&d, &c));
        assert!(a.cloth.is_some());
        let start = Vec3::new(20.0, 70.0, 5.0);
        let falls = |t: f32| {
            // (down the shaft, and caught; coughed up, and down again: sixteen metres a second is the most of it)
            let y = match t { t if t < 1.0 => 0.0, t if t < 2.6 => -4.9 * (t - 1.0).powi(2), t if t < 3.0 => -12.5, t if t < 3.6 => -12.5 + 12.0 * (t - 3.0), t if t < 4.0 => -5.3 - 13.0 * (t - 3.6), _ => -10.5 };
            let x = if t > 4.0 { ((t - 4.0) * 5.0).sin() * 1.2 } else { 0.0 };
            Affine3A::from_rotation_translation(Quat::from_rotation_z((t - 5.5).clamp(0.0, 1.0) * 3.1) * Quat::from_rotation_y((t - 4.0).max(0.0) * 3.0), start + Vec3::new(x, y, 0.0))
        };
        // (from near by, and so far off that nobody sees how it falls)
        for far in [false, true] {
            a.far = far;
            a.held_by(None);
            let (mut up, mut n) = ((0.0f32, 0.0f32), 0);
            go(&mut a, &m, 8.0, &mut |t| Hold { seat: falls(t), fight: 0.8, ..Default::default() }, &|d| d.mood.fear = 0.8, &mut |a, t| {
                let (hips, back) = (a.frames.pos(B::Pelvis), a.frames.rot(B::Pelvis).inverse());
                for k in (0..crate::body::drape::COLS).map(|c| B::knot(c, crate::body::drape::ROWS)) {
                    let share = (back * (a.frames.pos(k) - hips)).y / (a.rest.at(k) - a.rest.at(B::Pelvis)).y;
                    n += 1;
                    if 1.0 - share > up.0 { up = (1.0 - share, t); }
                }
            });
            assert!(n > 1000 && up.0 < 0.4, "the hem comes up {:.0} hundredths of the way to the hips after {:.1} s; far off: {far}", up.0 * 100.0, up.1);
        }
        a.far = false;
        let mut apart = 0.0f32;
        go(&mut a, &m, 5.0, &mut |_| Hold { seat: falls(0.0), fight: 1.0, fold: 0.7, ..Default::default() }, &|d| d.mood.fear = 0.8, &mut |a, t| if t > 0.5 {
            let way = |side: f32| { let [t, k, ..] = B::leg(side); a.frames.pos(k) - a.frames.pos(t) };
            apart = apart.max(way(-1.0).angle_between(way(1.0)));
        });
        assert!(apart < 0.35, "folded up, their knees are {:.0} degrees apart", apart.to_degrees());
    }

    /// Whole or in pieces, on, off or worn out, held upright, askew, lying or on their heads, torn at from all sides and carried about: every bone is as long as it was, and
    /// nothing is anywhere from one picture to the next without having been in between.
    #[test]
    fn nobody_comes_to_pieces_in_it() {
        let mut bad = vec![];
        for (n, (what, mut a, m)) in sorts().into_iter().enumerate() {
            for how in 0..3usize {
                let mut m = m;
                m.on = (n + how) % 5 != 0;
                let base = somewhere(n);
                let tilt = [Quat::IDENTITY, Quat::from_rotation_x(1.5), Quat::from_rotation_z(0.9), Quat::from_rotation_x(-1.4), Quat::from_rotation_z(PI)][(n + how) % 5];
                let seat = |t: f32| base * Affine3A::from_rotation_translation(tilt, Vec3::new((t * 1.6).sin() * 0.5, (t * 2.3).cos() * 0.2, 0.0));
                a.held_by(None);
                a.held_by(Some(Hold { seat: seat(0.0), ..Default::default() }));
                a.update(DT, &drive(&FLAT, &m, Stance::Stand));
                // (some of them are pulled a good deal further than they go)
                let far = [1.0, 1.0, 1.7][how];
                let pins: Vec<Pin> = clamps(&a, &seat(0.0), n + how).into_iter().map(|p| { let c = Vec3::from(seat(0.0).translation); Pin { at: c + (p.at - c) * far, ..p } }).collect();
                let long = |a: &Animator, x: B, y: B| (a.frames.pos(x) - a.frames.pos(y)).length();
                let mut was: Option<Vec<Vec3>> = None;
                let mut worst = (0.0f32, B::Root, 0.0f32);
                let fight = [1.0, 0.0, 0.5][(n + how) % 3];
                go(&mut a, &m, 4.0, &mut |t| Hold { seat: seat(t), pins: pins.iter().map(|p| Pin { firm: ((t - 0.5) * 3.0).clamp(0.0, 1.0) * (1.0 - (t - 3.0) / 0.15).clamp(0.0, 1.0), at: (seat(t) * seat(0.0).inverse()).transform_point3(p.at), ..*p }).collect(), fight, ..Default::default() }, &|d| (d.mood.fear, d.mood.pain) = (0.9, 0.3), &mut |a, t| {
                    for (x, y) in (0..4).flat_map(|i| { let [_, r, m, e] = bones(i); [(r, m), (m, e)] }).chain([(B::Pelvis, B::Spine), (B::Spine, B::Chest), (B::Chest, B::Neck), (B::Neck, B::Head)]) {
                        if a.has_trunk() && (long(a, x, y) - (a.rest.at(x) - a.rest.at(y)).length()).abs() > 0.05 { bad.push(format!("{what} at {t:.2}: {x:?} to {y:?}")); }
                    }
                    let now: Vec<Vec3> = (0..B::Tail1.i()).map(|b| Vec3::from(a.frames.0[b].translation)).collect();
                    if let Some(w) = &was {
                        for b in 1..B::Tail1.i() {
                            let far = (now[b] - w[b]).length() / a.shape.s.max(0.8);
                            if far > worst.0 { worst = (far, B::from_index(b), t); }
                        }
                    }
                    was = Some(now);
                });
                // (a clamp that shuts on somebody has them there in a third of a second, a good way off at times)
                if worst.0 > 13.0 { bad.push(format!("{what}, so ({how}): {:?} goes {:.1} texels in a picture, {:.2} s in", worst.1, worst.0, worst.2)); }
            }
        }
        let some: Vec<String> = bad.iter().step_by((bad.len() / 40).max(1)).cloned().collect();
        assert!(bad.is_empty(), "{} times:\n  {}", bad.len(), some.join("\n  "));
    }

    /// With nothing in them they hang: arms and legs straight down, the head down, and quite still. (And with the clamps on their hands, from those.)
    #[test]
    fn whoever_is_off_hangs() {
        for (k, (what, d)) in everybody().into_iter().enumerate().filter(|(k, _)| k % 3 == 0) {
            let (mut a, mut m) = one(&d, &Cast::plain(), 3);
            m.on = false;
            let seat = somewhere(k);
            let face = |a: &Animator| a.node().unwrap().transform_vector3(a.frames.rot(B::Head) * Vec3::NEG_Z);
            let mut was: Vec<Vec3> = vec![];
            go(&mut a, &m, 9.0, &mut |_| Hold { seat, fight: 0.8, ..Default::default() }, &|_| {}, &mut |a, t| if t > 7.5 && was.is_empty() { was = (0..B::Tail1.i()).map(|b| Vec3::from(a.frames.0[b].translation)).collect() });
            for i in 0..4 {
                if !(if i < 2 { a.has_arm(i) } else { a.has_leg(i - 2) }) { continue; }
                let [_, r, m, e] = bones(i).map(|b| at(&a, b));
                let (u, l) = ((m - r).normalize(), (e - m).normalize());
                assert!(u.y < -0.75 && l.y < -0.90, "{what}: limb {i} does not hang: {u:.2} {l:.2}");
            }
            assert!(face(&a).y < -0.15, "{what}: its head is up: {:.2}", face(&a));
            let far = was.iter().enumerate().map(|(b, p)| ((*p - Vec3::from(a.frames.0[b].translation)).length(), b)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
            assert!(far.0 < 0.35, "{what}: it is off, and its {:?} moves {:.2} texels", B::from_index(far.1), far.0);
            assert_eq!(a.face.lid, [0.0; 2], "{what}");
        }
    }

    /// Whoever is awake is never still for long, and never does the same twice running; and each class has its own way of it.
    #[test]
    fn they_do_what_they_can() {
        let mut ways = vec![];
        for class in Class::ALL {
            let d = Droid::new(class, 0, &mut Rng::new(8));
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let seat = somewhere(1);
            let pins: Vec<Pin> = if a.has_arm(0) { a.held_by(Some(Hold { seat, ..Default::default() })); a.update(DT, &drive(&FLAT, &m, Stance::Stand)); clamps(&a, &seat, 2).into_iter().filter(|p| p.on == B::HandL).collect() } else { vec![] };
            let (mut had, mut last, mut busy, mut all) = ([0usize; KINDS], (-1i64, Effort::Listen), 0.0f32, 0.0f32);
            go(&mut a, &m, 240.0, &mut |_| Hold { seat, pins: pins.clone(), fight: 1.0, sees: Some(Vec3::from(seat.translation) + Vec3::new(0.4, 0.6, -0.6)), ..Default::default() }, &|d| d.mood.fear = 0.6, &mut |a, _| {
                let b = a.grip.as_ref().unwrap().bout;
                all += DT;
                if b.what != Effort::Listen { busy += DT; }
                if b.n != last.0 {
                    had[b.what as usize] += 1;
                    assert!(b.what != last.1 || last.0 < 1 || b.what != Effort::Listen, "{class:?} rests from its rest");
                    last = (b.n, b.what);
                }
            });
            assert!(had.iter().filter(|n| **n > 0).count() >= 6, "{class:?}: {had:?}");
            assert!(busy > 0.45 * all, "{class:?} fights with all it has for {busy:.0} s of {all:.0}");
            // (how often they rest, and how often each does what only that one does, is another matter: of the rest of it)
            let of = |k: usize| k != Effort::Listen as usize && k != Effort::Own as usize;
            let all = (0..KINDS).filter(|k| of(*k)).map(|k| had[k]).sum::<usize>().max(1) as f32;
            ways.push((0..KINDS).map(|k| if of(k) { had[k] as f32 / all } else { 0.0 }).collect::<Vec<f32>>());
        }
        for i in 0..5 {
            for j in 0..i {
                let far = (0..KINDS).map(|k| (ways[i][k] - ways[j][k]).abs()).sum::<f32>();
                assert!(far > 0.35, "{:?} and {:?} go about it alike: {:.2?} {:.2?}", Class::ALL[i], Class::ALL[j], ways[i], ways[j]);
            }
        }
    }

    /// The less there is left in them the less they move, down to nothing.
    #[test]
    fn as_much_as_there_is_in_them() {
        // (four of them: what each happens to be in the middle of is not the point)
        let much = |fight: f32| (0..4u64).map(|k| {
            let d = Droid::new(Class::Nandroid, 0, &mut Rng::new(8 + k));
            let (mut a, m) = one(&d, &Cast::plain(), 3 + k);
            let seat = somewhere(1);
            let (mut way, mut was) = (0.0f32, None::<[Vec3; 4]>);
            go(&mut a, &m, 28.0, &mut |_| Hold { seat, fight, ..Default::default() }, &|d| d.mood.fear = 0.6, &mut |a, t| if t > 4.0 {
                let now = [B::HandL, B::HandR, B::FootL, B::FootR].map(|b| at(a, b));
                if let Some(w) = was { way += (0..4).map(|i| (now[i] - w[i]).length()).sum::<f32>() }
                was = Some(now);
            });
            way / 96.0
        }).sum::<f32>() / 4.0;
        let v = [0.0, 0.15, 0.5, 1.0].map(much);
        assert!(v[0] < 0.02 && v[1] > 0.04 && v[2] > 1.4 * v[1] && v[3] > 1.15 * v[2], "metres a second for each hand and foot: {v:.3?}");
    }

    /// An arm that has been set, joint by joint, stays as it has been set however they fight it, and goes on holding when it is off; and a palm lies the way it has been turned.
    #[test]
    fn a_hand_that_has_been_set_stays_so() {
        for (k, class) in [Class::Nandroid, Class::Basic, Class::Labor].into_iter().enumerate() {
            let d = Droid::new(class, 0, &mut Rng::new(8));
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let seat = somewhere(k);
            let bent = [[Some(70.0), Some(20.0), Some(88.0), Some(40.0)], [None; 4]];
            let mut most = 0.0f32;
            go(&mut a, &m, 6.0, &mut |_| Hold { seat, bent, fight: 0.9, ..Default::default() }, &|d| d.mood.fear = 0.7, &mut |a, t| if t > 0.8 {
                let (sh, el, wr) = (a.frames.pos(B::UArmL), a.frames.pos(B::FArmL), a.frames.pos(B::HandL));
                let off = (el - sh).angle_between(wr - el).to_degrees() - 70.0;
                most = most.max(off.abs()).max((a.pose.rot[B::FingL.i()].to_axis_angle().1.to_degrees() - 88.0).abs()).max((a.pose.rot[B::HandL.i()].to_axis_angle().1.to_degrees() - 20.0).abs());
                // (an elbow folds ahead, and not back)
                let ahead = a.frames.rot(B::UArmL).inverse() * (wr - el);
                assert!(ahead.z < 0.0, "{class:?} at {t:.2}: {ahead:.1}");
            });
            assert!(most < 1.0, "{class:?}: {most:.1} degrees off");
            // ---- off, and it goes on holding
            let l = d.limbs[0].clone().expect("an arm");
            let mut s = Shed::of(&a, Seat::ArmL, &form::slack(&l.into()));
            s.holds(&bent[0]);
            for n in 0..300 { s.step(&Affine3A::from_translation(Vec3::new((n as f32 * 0.05).sin() * 0.3, 60.0, 0.0)), DT); }
            assert!((s.rot[0].to_axis_angle().1.to_degrees() - 70.0).abs() < 1.0 && (s.rot[2].to_axis_angle().1.to_degrees() - 88.0).abs() < 1.0, "{class:?}: {:?}", s.rot);
            // ---- and flat on a table, the wrist held there
            let down = Vec3::NEG_Y;
            let on = Vec3::from(seat.translation) + seat.transform_vector3(Vec3::new(-0.20, 0.12, -0.42) * a.shape.s);
            go(&mut a, &m, 3.0, &mut |_| Hold { seat, pins: vec![Pin { on: B::HandL, off: Vec3::ZERO, at: on, firm: 1.0 }], palm: [Some((down, 1.0)), None], fight: 0.4, ..Default::default() }, &|_| {}, &mut |a, t| if t > 1.0 {
                let r = a.frames.rot(B::HandL);
                let palm = a.node().unwrap().transform_vector3(r * Vec3::X);
                assert!(palm.dot(down) > 0.9, "{class:?} at {t:.2}: the palm looks {palm:.2}");
            });
            // ---- and with their elbows up, if a machine says so: higher than they would have them, and the wrist where it was
            let on = Vec3::from(seat.translation) + seat.transform_vector3(Vec3::new(-0.18, 0.12, -0.26) * a.shape.s);
            let mut high = |elbows: f32| {
                let mut y = 0.0;
                go(&mut a, &m, 3.0, &mut |_| Hold { seat, pins: vec![Pin { on: B::HandL, off: Vec3::ZERO, at: on, firm: 1.0 }], elbows, fight: 0.4, ..Default::default() }, &|_| {}, &mut |a, t| if t > 2.0 {
                    y = at(a, B::FArmL).y;
                    assert!((at(a, B::HandL) - on).length() < 0.03, "{class:?} at {t:.2}: their wrist is somewhere else");
                });
                y
            };
            let (low, up) = (high(0.0), high(1.0));
            assert!(up > low + 0.03, "{class:?}: their elbow is at {low:.2}, and with it up at {up:.2}");
        }
    }

    /// Whoever sits in a machine sits as one does: their thighs before them, level and side by side, their feet under their knees, and what they wear lies over that and hangs down before it.
    #[test]
    fn whoever_has_a_seat_sits_on_it() {
        for skirt in [false, true] {
            let mut r = Rng::new(31);
            let (c, d) = (Cast::of(&crate::droid::founder(Class::Nandroid, &mut r)), Droid::new(Class::Nandroid, 0, &mut r));
            let mut s = Figure::of(&d, c, 1.0).shape();
            if skirt { s.drape = Some(crate::body::drape::Drape { from: 13.0, len: 14.0, flare: 0.7, stiff: 0.4, under: [0.0; 2], bell: false }); }
            let (mut a, m) = (Animator::new(s, Style::of(false, 0.5, 0.4, 0.6), true, 5), Make::of(&d, &c));
            let seat = somewhere(1);
            go(&mut a, &m, 4.0, &mut |_| Hold { seat, sits: 1.0, fight: 0.6, ..Default::default() }, &|d| d.mood.fear = 0.5, &mut |a, t| if t > 0.8 {
                let back = a.frames.rot(B::Pelvis).inverse();
                let of = |b: B| back * a.frames.pos(b);
                let k = [B::ShinL, B::ShinR].map(of);
                let h = [B::ThighL, B::ThighR].map(of);
                for i in 0..2 { let w = (k[i] - h[i]).normalize(); assert!(w.z < -0.95 && w.y.abs() < 0.25, "{skirt} at {t:.2}: a thigh goes {w:.2}"); }
                assert!((k[0].x - k[1].x).abs() < (h[0].x - h[1].x).abs() + 1.0, "{skirt}: the knees are {:.1} apart, the hips {:.1}", (k[0].x - k[1].x).abs(), (h[0].x - h[1].x).abs());
                if skirt {
                    // (the hem hangs before the knees, and not above them)
                    for c in 0..crate::body::drape::COLS { let q = of(B::knot(c, crate::body::drape::ROWS)); assert!(q.y < k[0].y + 3.5 * a.shape.s, "at {t:.2} the hem is {:.1} over the knee", q.y - k[0].y); }
                }
            });
        }
    }

    /// Put down on a tray with their feet before them one draws one's knees up; and whoever wears a skirt kneels there and sits on their heels, knees together, with all of it over that. Nothing of either
    /// goes through the tray, whatever they do about it.
    #[test]
    fn nobody_goes_through_a_tray() {
        for (class, skirt) in [(Class::Nandroid, true), (Class::Fembot, true), (Class::Fembot, false), (Class::Basic, false), (Class::Labor, false)] {
            let mut r = Rng::new(31);
            let (c, d) = (Cast::of(&crate::droid::founder(class, &mut r)), Droid::new(class, 0, &mut r));
            let mut s = Figure::of(&d, c, 1.0).shape();
            s.drape = skirt.then_some(crate::body::drape::Drape { from: 13.0, len: 14.0, flare: 0.7, stiff: 0.4, under: [0.0; 2], bell: false });
            let (mut a, m) = (Animator::new(s, Style::of(false, 0.5, 0.4, 0.6), true, 5), Make::of(&d, &c));
            let seat = Affine3A::from_translation(Vec3::new(3.0, 7.10, -2.0));
            let pins = [-1.0f32, 1.0].map(|x| Pin { on: if x < 0.0 { B::FootL } else { B::FootR }, at: Vec3::new(3.0 + 0.055 * x, 7.08, -2.38), off: Vec3::ZERO, firm: 0.8 });
            go(&mut a, &m, 9.0, &mut |_| Hold { seat, pins: pins.to_vec(), floor: Some(7.0), fight: 0.8, ..Default::default() }, &|d| (d.mood.fear, d.mood.anger) = (0.7, 0.3), &mut |a, t| if t > 0.8 {
                let at = |b: B| a.node().expect("held").transform_point3(a.frames.pos(b) / 32.0) - Vec3::new(3.0, 7.0, -2.0);
                for b in [B::ShinL, B::ShinR, B::FootL, B::FootR, B::ToeL, B::ToeR] { assert!(at(b).y > -0.035, "{class:?} {skirt} at {t:.2}: {b:?} is {:.1} cm under the tray", -at(b).y * 100.0); }
                assert!((at(B::ShinL).x - at(B::ShinR).x).abs() < 0.30, "{class:?} {skirt}: the knees are apart");
                if skirt {
                    // (level before them, and back under them)
                    let (hip, knee, foot) = (at(B::ThighL), at(B::ShinL), at(B::FootL));
                    assert!(knee.z < hip.z - 0.24 && knee.y < 0.16 && foot.z > knee.z + 0.22 && foot.y < 0.13, "{class:?} at {t:.2}: hip {hip:.2} knee {knee:.2} foot {foot:.2}");
                    for c in 0..crate::body::drape::COLS { let q = at(B::knot(c, crate::body::drape::ROWS)); assert!(q.y < hip.y + 0.06 && q.y > -0.06, "at {t:.2} the hem is {:.2} over the tray, and the knee {:.2}", q.y, knee.y); }
                }
            });
        }
    }
    /// Whoever lies on a belt has their head on it, and not in it, however large it is and however they came to lie; and arms and legs as well.
    #[test]
    fn whoever_lies_there_lies_on_it() {
        for class in Class::ALL {
            for side in [0.0f32, 1.0, -1.0] {
                let mut r = Rng::new(9);
                let (c, d) = (Cast::plain(), Droid::new(class, if class == Class::Misc { 9 } else { 1 }, &mut r));
                let (mut a, m) = (Animator::new(Figure::of(&d, c, 1.0).shape(), Style::of(false, 0.5, 0.4, 0.6), true, 5), Make::of(&d, &c));
                if m.gear.rolls() || !a.has_leg(0) { continue; }
                let seat = Affine3A::from_translation(Vec3::new(-4.0, 3.0, 6.0)) * habit::Habit::laid(side, a.shape.h / 52.8);
                go(&mut a, &m, 8.0, &mut |_| Hold { seat, floor: Some(3.0), fight: 0.7, ..Default::default() }, &|d| d.mood.fear = 0.7, &mut |a, t| if t > 0.8 {
                    let node = a.node().expect("held");
                    let s = &a.shape;
                    let skin = a.frames.skin(&a.rest, B::Head.i());
                    let low = (0..8).map(|n| { let of = |k: i32, v: f32| if n >> k & 1 == 0 { -v } else { v }; node.transform_point3(skin.transform_point3(Vec3::new(of(0, s.head_w * 0.5 - 0.3), if n & 2 == 0 { s.chin + 0.8 } else { s.chin + s.head_h - 0.4 }, of(2, s.head_d * 0.5 - 0.3))) / 32.0).y }).fold(f32::MAX, f32::min) - 3.0;
                    assert!(low > -0.035, "{class:?} on side {side} at {t:.2}: its head is {:.1} cm in the belt", -low * 100.0);
                    for b in [B::HandL, B::HandR, B::ShinL, B::ShinR, B::FootL, B::FootR] { let y = node.transform_point3(a.frames.pos(b) / 32.0).y - 3.0; assert!(y > -0.05, "{class:?} on side {side} at {t:.2}: {b:?} is {:.1} cm in the belt", -y * 100.0); }
                });
            }
        }
    }

    /// A limb that comes off is where it was, in the turn and the bend it had, corner for corner; and goes on from there without a jump.
    #[test]
    fn a_limb_comes_off_as_it_was() {
        for (k, class) in [Class::Nandroid, Class::Fembot, Class::Basic, Class::Labor].into_iter().enumerate() {
            let d = Droid::new(class, k as u8, &mut Rng::new(4 + k as u64));
            let f = Figure::of(&d, Cast::plain(), 1.0);
            let look = crate::body::build::PersonLook { droid: None, ..crate::body::build::PersonLook::reference(d.model().build.person(0.0)) };
            let p = form::build(&look, &f);
            let (mut a, m) = (Animator::new(p.shape.clone(), Style::default(), true, 1), Make::of(&d, &Cast::plain()));
            let seat = somewhere(k);
            go(&mut a, &m, 1.7, &mut |_| Hold { seat, fight: 1.0, ..Default::default() }, &|d| d.mood.fear = 0.6, &mut |_, _| {});
            let node = a.node().unwrap();
            for s in Seat::LIMBS {
                let l = Lump::from(*d.limb(s).unwrap());
                let own: Vec<usize> = (0..p.body.pos.len()).filter(|i| p.body.wgt[*i][0] > 0.99 && crate::body::build::descends(B::from_index(p.body.bone[*i][0] as usize), s.bone())).collect();
                assert!(own.len() > 100);
                let corner = |x: &dyn Fn(usize) -> Affine3A| -> Vec<Vec3> { own.iter().map(|i| x(p.body.bone[*i][0] as usize).transform_point3(p.body.pos[*i].into())).collect() };
                let metres = |m: Affine3A| Affine3A { translation: m.translation / 32.0, ..m };
                let was = corner(&|b| node * metres(a.frames.skin(&a.rest, b)));
                let mut q = Shed::of(&a, s, &form::slack(&l));
                let root = node * metres(a.frames.0[s.bone().i()]);
                let mut last = corner(&|b| q.frames(&root, &a.rest).iter().find(|x| x.0.i() == b).unwrap().1);
                let off = was.iter().zip(&last).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
                assert!(off < 5e-4, "{class:?} {}: a corner of it is {:.1} cm from where it was", s.name(), off * 100.0);
                // and then it is taken away, and hangs, and lies in the end as such a thing lies
                for n in 0..600 {
                    let t = n as f32 * DT;
                    let to = Affine3A::from_translation(Vec3::new(0.0, 0.5 * ease(t / 0.8), -0.6 * ease(t / 1.5))) * root;
                    let to = if t > 5.0 { Affine3A::from_rotation_translation(Quat::from_rotation_z(s.side() * PI * 0.5), to.translation.into()) } else { to };
                    if n == 300 { last.clear(); }
                    q.step(&to, DT);
                    let now = corner(&|b| q.frames(&to, &a.rest).iter().find(|x| x.0.i() == b).unwrap().1);
                    let far = last.iter().zip(&now).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
                    assert!(far < 0.14 * a.shape.s.max(1.0), "{class:?} {} jumps {:.1} cm after {t:.2} s", s.name(), far * 100.0);
                    last = now;
                }
                let lies = form::slack(&l);
                let b = Shed::bones(s);
                for n in 0..3 { assert!(q.rot[n].angle_between(lies.rot[b[n + 1].i()]).to_degrees() < 7.0, "{class:?} {}: {:?} lies {:.0} degrees otherwise", s.name(), b[n + 1], q.rot[n].angle_between(lies.rot[b[n + 1].i()]).to_degrees()); }
            }
        }
    }

    /// Only a head: the end of its neck stays where it is put, however it is turned; and it talks, and looks at whoever is there.
    #[test]
    fn a_head_in_a_cup() {
        for (k, (what, mut d)) in everybody().into_iter().enumerate().filter(|(k, _)| k % 4 == 1) {
            d.take(Seat::Torso);
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let seat = |t: f32| somewhere(k) * Affine3A::from_rotation_translation(Quat::from_rotation_z(0.3 * (t * 1.3).sin()), Vec3::new(0.0, 0.0, t * 0.4));
            let (mut open, mut off) = (0.0f32, 0.0f32);
            let mut turned = 0.0f32;
            go(&mut a, &m, 4.0, &mut |t| Hold { seat: seat(t), neck: true, fight: 0.7, sees: Some(seat(t).transform_point3(Vec3::new(1.5, 0.2, -2.0))), ..Default::default() }, &|d| (d.talk, d.mood.fear) = (0.8, 0.7), &mut |a, t| {
                let end = a.node().unwrap() * Affine3A { translation: a.neck_now().translation / 32.0, ..a.neck_now() };
                off = off.max((end.translation - seat(t).translation).length());
                turned = turned.max(Quat::from_mat3a(&end.matrix3).angle_between(Quat::from_mat3a(&seat(t).matrix3)));
                open = open.max(a.face.open);
            });
            assert!(off < 0.001, "{what}: the end of its neck is {:.1} cm from where it is held", off * 100.0);
            assert!(open > 0.3 && a.face.gaze[0][0].abs() > 0.2, "{what}: {open} {:?}", a.face.gaze);
            assert!((0.02..0.55).contains(&turned), "{what}: it turns by {:.0} degrees at the most", turned.to_degrees());
        }
    }

    /// A head comes off in there, and is somebody all the same: where the neck was that very instant it still is, and it looks where it looked; and only then does it go anywhere.
    #[test]
    fn a_head_comes_off_and_looks_on() {
        for class in [Class::Nandroid, Class::Fembot, Class::Basic] {
            let mut d = Droid::new(class, 0, &mut Rng::new(8));
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let seat = somewhere(3);
            let sees = Some(seat.transform_point3(Vec3::new(1.2, 0.9, -1.0)));
            go(&mut a, &m, 2.0, &mut |_| Hold { seat, fight: 0.7, sees, ..Default::default() }, &|d| d.mood.fear = 0.7, &mut |_, _| {});
            let end = |a: &Animator| { let e = a.neck_now(); a.node().unwrap() * Affine3A { translation: e.translation / 32.0, ..e } };
            let was = end(&a);
            d.take(Seat::Torso);
            let m = Make::of(&d, &Cast::plain());
            let (mut last, mut first) = (was, None);
            go(&mut a, &m, 1.5, &mut |t| Hold { seat: Affine3A::from_translation(Vec3::Y * 0.4 * ease(t - 0.2)) * was, neck: true, fight: 0.7, sees, ..Default::default() }, &|d| d.mood.fear = 0.7, &mut |a, t| {
                let now = end(a);
                let (far, turn) = ((now.translation - last.translation).length(), Quat::from_mat3a(&now.matrix3).angle_between(Quat::from_mat3a(&last.matrix3)).to_degrees());
                first.get_or_insert((far, turn));
                assert!(far < 0.03 && turn < 6.0, "{class:?} after {t:.2} s: {:.1} cm and {turn:.1} degrees in a picture", far * 100.0);
                last = now;
            });
            let f = first.unwrap();
            assert!(f.0 < 0.001 && f.1 < 1.5, "{class:?}: {f:?}");
        }
    }

    /// By the end of the neck, trunk and all: that is where it is, and the rest of them hangs under it.
    #[test]
    fn hung_by_the_neck() {
        let d = Droid::new(Class::Basic, 2, &mut Rng::new(8));
        let (mut a, m) = one(&d, &Cast::plain(), 3);
        let seat = somewhere(3);
        go(&mut a, &m, 4.0, &mut |_| Hold { seat, neck: true, fight: 0.9, ..Default::default() }, &|d| d.mood.fear = 0.7, &mut |a, t| {
            let end = a.node().unwrap().transform_point3(Vec3::from(a.neck_now().translation) / 32.0);
            assert!((end - Vec3::from(seat.translation)).length() < 0.001, "{t:.2}");
        });
        assert!(at(&a, B::Pelvis).y < seat.translation.y - 0.25);
    }

    /// Folded, they are as small as they go, and look straight ahead over their knees.
    #[test]
    fn folded_up_small() {
        for class in [Class::Nandroid, Class::Fembot, Class::Basic] {
            let d = Droid::new(class, 0, &mut Rng::new(8));
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let seat = somewhere(0);
            go(&mut a, &m, 2.0, &mut |t| Hold { seat, fight: 1.0, fold: ease(t / 1.5), ..Default::default() }, &|_| {}, &mut |_, _| {});
            let back = seat.inverse();
            let p: Vec<Vec3> = (1..B::Tail1.i()).map(|b| back.transform_point3(at(&a, B::from_index(b)))).collect();
            let (lo, hi) = p.iter().fold((p[0], p[0]), |(a, b), q| (a.min(*q), b.max(*q)));
            assert!((hi - lo).max_element() < 0.52 * a.shape.h / 32.0 / 1.65 * 1.65 * 0.72, "{class:?}: {:.2}", hi - lo);
            let ahead = back.transform_vector3(a.node().unwrap().transform_vector3(a.frames.rot(B::Head) * Vec3::NEG_Z));
            assert!(ahead.z < -0.90, "{class:?}: {ahead:.2}");
        }
    }

    /// What is done to a face is seen on it, over all that they feel themselves; and it hurts, and that is heard.
    #[test]
    fn hooks_and_wires() {
        let d = Droid::new(Class::Fembot, 0, &mut Rng::new(8));
        let (mut a, m) = one(&d, &Cast::plain(), 3);
        let seat = somewhere(0);
        let mask = Mask { lid: [Some(1.2), Some(0.0)], smile: Some(1.0), power: Some(2.0), ..Default::default() };
        go(&mut a, &m, 1.0, &mut |_| Hold { seat, fight: 0.5, mask, ..Default::default() }, &|d| d.mood.sadness = 1.0, &mut |_, _| {});
        assert!(a.face.lid[1] > 1.1 && a.face.lid[0] < 0.05 && a.face.smile > 0.95 && a.face.power > 1.9, "{:?}", a.face);
        let plain = Hold { seat, fight: 0.5, ..Default::default() };
        go(&mut a, &m, 1.0, &mut |_| plain.clone(), &|_| {}, &mut |_, _| {});
        assert!(a.face.open < 0.4, "{}", a.face.open);
        a.hurts(1.0);
        let mut open = 0.0f32;
        go(&mut a, &m, 1.0, &mut |_| plain.clone(), &|_| {}, &mut |a, _| open = open.max(a.face.open));
        assert!(open > 0.8, "{open}");
    }

    /// Whoever stood there until something took hold of them goes on from how they stood: nothing of them is anywhere else from one picture to the next.
    #[test]
    fn seized_where_they_stood() {
        for class in [Class::Nandroid, Class::Basic, Class::Labor] {
            let d = Droid::new(class, 0, &mut Rng::new(8));
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let mut e = drive(&FLAT, &m, Stance::Stand);
            (e.pos, e.yaw) = (Vec3::new(4.0, 0.0, -3.0), 1.1);
            for _ in 0..90 { a.update(DT, &e); }
            let stood = Affine3A::from_rotation_translation(Quat::from_rotation_y(e.yaw), e.pos);
            let all = |a: &Animator, n: &Affine3A| -> Vec<Vec3> { (1..B::Tail1.i()).map(|b| n.transform_point3(Vec3::from(a.frames.0[b].translation) / 32.0)).collect() };
            let mut was = all(&a, &stood);
            let hips = stood.transform_point3(a.frames.pos(B::Pelvis) / 32.0);
            let mut most = 0.0f32;
            for n in 0..60 {
                let t = n as f32 * DT;
                a.held_by(Some(Hold { seat: Affine3A::from_rotation_translation(Quat::from_rotation_y(e.yaw), hips + Vec3::Y * 0.5 * ease(t / 0.8)), fight: 0.9, ..Default::default() }));
                a.update(DT, &e);
                assert!(whole(&a));
                let now = all(&a, &a.node().unwrap());
                let (far, which) = was.iter().zip(&now).enumerate().map(|(i, (a, b))| ((*a - *b).length(), i)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
                assert!(far < 0.16 * a.shape.s.max(1.0), "{class:?}: {:?} goes {:.0} cm in a picture, {t:.2} s after, {}", B::from_index(which + 1), far * 100.0, a.doing());
                if n == 0 { assert!(far < 0.07 * a.shape.s.max(1.0), "{class:?}: {:.1} cm in the very first", far * 100.0); }
                (most, was) = (most.max(far), now);
            }
        }
    }

    /// What is left when a head has been taken off: a trunk, with whatever is on it, hangs like washing; and so it is held by its arm as well as by its seat.
    #[test]
    fn a_trunk_with_nobody_in_it() {
        for class in [Class::Nandroid, Class::Fembot, Class::Basic, Class::Labor] {
            let mut d = Droid::new(class, 1, &mut Rng::new(8));
            let l = d.take(Seat::Torso).expect("a trunk");
            let m = Make::lump(&l);
            assert!(m.parts[0].is_none() && !m.on);
            let mut a = Animator::new(Figure::lump(&l).shape(), Style::default(), true, 1);
            let seat = somewhere(2);
            let high = Pin { on: B::HandR, off: Vec3::ZERO, at: seat.transform_point3(Vec3::new(0.35, 0.62, -0.1) * a.shape.h / 53.0), firm: 1.0 };
            go(&mut a, &m, 6.0, &mut |_| Hold { seat, pins: vec![high], fight: 1.0, ..Default::default() }, &|_| {}, &mut |a, t| if t > 0.3 { assert!((at(a, B::HandR) - high.at).length() < 0.02, "{class:?}"); });
            let (u, l) = (at(&a, B::HandL) - at(&a, B::UArmL), at(&a, B::FootL) - at(&a, B::ThighL));
            assert!(u.normalize().y < -0.85 && l.normalize().y < -0.9, "{class:?}: {u:.2} {l:.2}");
        }
    }

    /// Where nothing hears them any more a limb hangs, whatever the other does; and a hand that is shut by a thread is a fist, whoever it belongs to.
    #[test]
    fn numb_and_drawn_by_a_thread() {
        let d = Droid::new(Class::Fembot, 0, &mut Rng::new(8));
        let (mut a, m) = one(&d, &Cast::plain(), 3);
        let seat = somewhere(0);
        let mut most = [-1.0f32; 2];
        go(&mut a, &m, 9.0, &mut |_| Hold { seat, fight: 1.0, numb: 1 << Seat::ArmL.i(), fist: [Some(1.0), Some(0.0)], ..Default::default() }, &|d| d.mood.fear = 0.8, &mut |a, t| if t > 2.0 {
            for i in 0..2 {
                let v = (at(a, bones(i)[3]) - at(a, bones(i)[1])).normalize();
                most[i] = most[i].max(v.y);
            }
        });
        assert!(most[0] < -0.80 && most[1] > -0.6, "{most:.2?}");
        let shut = |b: B| a.pose.rot[b.i()].to_axis_angle().1.to_degrees();
        assert!(shut(B::FingL) > 80.0 && shut(B::FingR) < 12.0, "{} {}", shut(B::FingL), shut(B::FingR));
    }

    /// Let go of, they are themselves again, and stand on their feet.
    #[test]
    fn let_go_of() {
        let d = Droid::new(Class::Basic, 0, &mut Rng::new(8));
        let (mut a, m) = one(&d, &Cast::plain(), 3);
        let seat = Affine3A::from_translation(a.rest.at(B::Pelvis) / 32.0);
        go(&mut a, &m, 2.0, &mut |_| Hold { seat, fight: 1.0, ..Default::default() }, &|_| {}, &mut |_, _| {});
        a.held_by(None);
        assert!(!a.is_held() && a.node().is_none());
        let mut was: Option<Vec3> = None;
        for _ in 0..120 {
            a.update(DT, &drive(&FLAT, &m, Stance::Stand));
            let p = a.frames.pos(B::Chest);
            if let Some(w) = was { assert!((p - w).length() < 4.0, "{:.1}", (p - w).length()); }
            was = Some(p);
        }
        let ankle = a.frames.pos(B::FootL).y - a.shape.leg_at(-1.0).ankle;
        assert!(ankle.abs() < 0.8 && a.frames.pos(B::Pelvis).y > 0.9 * a.rest.at(B::Pelvis).y, "{ankle}");
    }

    /// Of somebody there is only the head by now, and it is let go of: that has no feet to come to stand on, and lies there as a head does from the first picture on.
    #[test]
    fn a_head_that_is_let_go_of_lies_there_at_once() {
        for (k, (what, mut d)) in everybody().into_iter().enumerate().filter(|(k, _)| k % 4 == 2) {
            let (mut a, m) = one(&d, &Cast::plain(), 3 + k as u64);
            let seat = somewhere(k);
            go(&mut a, &m, 0.6, &mut |_| Hold { seat, fight: 0.8, ..Default::default() }, &|_| {}, &mut |_, _| {});
            d.take(Seat::Torso);
            let (b, m) = one(&d, &Cast::plain(), 3);
            a.refit(b.shape.clone(), b.style, true);
            go(&mut a, &m, 0.6, &mut |_| Hold { seat, neck: true, fight: 0.8, ..Default::default() }, &|_| {}, &mut |_, _| {});
            a.held_by(None);
            for n in 0..24 {
                a.update([0.5, 0.02, 0.1][n % 3], &drive(&FLAT, &m, Stance::Stand));
                assert!(whole(&a), "{what}: {n} pictures after it was let go of");
                assert!(a.special.x > 0.999, "{what}: {n} pictures after it was let go of it is {:.2} of a head, and the rest of it stands", a.special.x);
            }
        }
    }

    /// The same twice over, to the last bit.
    #[test]
    fn it_is_the_same_twice_over() {
        let d = Droid::new(Class::Nandroid, 0, &mut Rng::new(8));
        let run = || {
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let seat = somewhere(0);
            go(&mut a, &m, 6.0, &mut |t| Hold { seat: seat * Affine3A::from_translation(Vec3::X * t), fight: 1.0, ..Default::default() }, &|d| d.mood.fear = 0.8, &mut |_, _| {});
            a
        };
        let (a, b) = (run(), run());
        assert!(a.frames.0.iter().zip(&b.frames.0).all(|(x, y)| x == y) && a.face == b.face);
    }

    /// A hall full of them costs no more than a street.
    #[test]
    fn a_hall_full_is_cheap() {
        let d = Droid::new(Class::Fembot, 0, &mut Rng::new(8));
        let seat = somewhere(0);
        let time = |held: bool| {
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let pins = { a.held_by(Some(Hold { seat, ..Default::default() })); a.update(DT, &drive(&FLAT, &m, Stance::Stand)); clamps(&a, &seat, 1) };
            if !held { a.held_by(None); }
            // (the best of many: there are others at work on the same machine)
            (0..60).map(|_| {
                let t = std::time::Instant::now();
                for _ in 0..25 {
                    if held { a.held_by(Some(Hold { seat, pins: pins.clone(), fight: 1.0, ..Default::default() })); }
                    a.update(DT, &drive(&FLAT, &m, if held { Stance::Stand } else { Stance::Hang }));
                }
                t.elapsed().as_secs_f32() * 1e6 / 25.0
            }).fold(f32::MAX, f32::min)
        };
        let (plain, held) = (time(false), time(true));
        eprintln!("{plain:.1} us for one who hangs by the wrists, {held:.1} for one who is held");
        assert!(held < 2.6 * plain + 60.0, "{held:.0} against {plain:.0}");
        // ---- and whoever wears a skirt, near by, and so far off that nobody sees how it falls
        let mut r = Rng::new(31);
        let (c, d) = (Cast::of(&crate::droid::founder(Class::Nandroid, &mut r)), Droid::new(Class::Nandroid, 0, &mut r));
        let mut s = Figure::of(&d, c, 1.0).shape();
        s.drape = Some(crate::body::drape::Drape { from: 13.0, len: 14.0, flare: 0.7, stiff: 0.4, under: [0.0; 2], bell: false });
        let time = |far: bool| {
            let (mut a, m) = (Animator::new(s.clone(), Style::of(false, 0.5, 0.4, 0.6), true, 5), Make::of(&d, &c));
            a.far = far;
            (0..40).map(|_| {
                let t = std::time::Instant::now();
                for _ in 0..25 {
                    a.held_by(Some(Hold { seat, fight: 0.5, ..Default::default() }));
                    a.update(DT, &drive(&FLAT, &m, Stance::Stand));
                }
                t.elapsed().as_secs_f32() * 1e6 / 25.0
            }).fold(f32::MAX, f32::min)
        };
        let (near, far) = (time(false), time(true));
        eprintln!("{near:.1} us for one in a skirt, {far:.1} beyond eight metres");
        assert!(far < 0.6 * near, "{far:.0} against {near:.0}");
    }
}
