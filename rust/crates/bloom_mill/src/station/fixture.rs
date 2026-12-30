//! The four that go home with people: the one beside the door, the one on a post in the garden, the one at the back of a bench, the one on a shelf. One skeleton in four dresses: what holds a head, a hood over it
//! that was beaten out of two shoulders, and brackets for an arm or two, which are nobody's but theirs.
//!
//! Of such an arm the machine has nothing but where it hangs and how it is bent; what one sees there is the real one. The part `hand.0` (and `hand.1`) is the joint at which the limb begins, and the limb goes along its -y, as it
//! lies on the table for two; `bent.0` has no shape: it is slid, and how far says how the limb is bent, in hundreds of degrees: the elbow along x, the wrist along y, the fingers along z (the thumb goes with them). [`bent`] reads
//! that for whoever draws. They are made for a right arm; a left one hangs there as [`turned`] says. (At the bench `hand.0` is the right one, and `hand.1` the left.)
//!
//! Their foot is where they stand or hang; they look to -z. What can happen to whoever is in one of them is what can happen in all machines that run on a head ([`super::throat`]); what they do besides is written here, one after
//! another: `door`, `garden`, `bench`, `shelf`. `Job::kind`, for whoever watches in the garden: from which side it comes, 1 their left, 2 their right, 3 behind them.

use super::cradle::fine;
use super::throat::{alive, awake, mind, shared, throat_in, user, with_shared, Limb, Manner};
use super::*;
use crate::body::{Bend, ELBOW, FINGERS, J, THUMB, WRIST};
use crate::dice::{mix, stir};
use crate::kit::{Id, F, P3};
use crate::paint::{Rgba, Stuff, Weave};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Share, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
/// Which of the four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Door, Garden, Bench, Shelf }

pub const DOORWARD: Make = Make {
    id: "doorward",
    name: "the doorward",
    sort: Sort::Head,
    room: [0.62, 0.46, 0.92],
    options: with_shared![
        one("answer", "Ring", "The flap goes up, and she looks at you."),
        one("nobody", "Ring, and nobody comes", "She listens for longer than she need."),
        one("refuse", "Not to you", "The flap comes down, and she says it through that."),
        one("lie", "Nobody, she has been told to say", "Three small things are not as they are otherwise."),
        one("friend", "Somebody she knows", "It is open before one has rung."),
        one("night", "At night", "A hand's breadth, and one eye."),
        Choice { id: "empty", name: "Ring, and it is empty", about: "It rings somewhere.", takes: takes::NOTHING },
        one("bolt", "She draws the bolt", "The hand turns, and the door gives."),
        one("holds", "She has him by the wrist", "The hand shuts on another. The flap goes up, and she calls."),
    ],
    build: |k, s| build(k, s, Kind::Door),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Door),
    score: |r, s, j| score(r, s, j, Kind::Door),
    view: [0.46, 20.0, 3.0, 2.3],
};
pub const NIGHTWATCH: Make = Make {
    id: "nightwatch",
    name: "the night watch",
    sort: Sort::Head,
    room: [0.60, 0.56, 2.06],
    options: with_shared![
        one("sees", "There is something", "The head stops in its round, and the hood tips back."),
        one("rings", "She rings", "Five pulls, and the last too hard."),
        one("still", "Another one has taken it up", "Two houses on. She listens."),
        one("dawn", "It is morning", "She goes on looking for a while."),
    ],
    build: |k, s| build(k, s, Kind::Garden),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Garden),
    score: |r, s, j| score(r, s, j, Kind::Garden),
    view: [1.25, 20.0, 4.0, 3.4],
};
pub const JOURNEYMAN: Make = Make {
    id: "journeyman",
    name: "the journeyman",
    sort: Sort::Head,
    room: [1.60, 0.75, 1.70],
    options: with_shared![
        one("takes", "She takes it", "What is laid before her, by the end that nobody else would have taken it by."),
        one("turns", "She looks at it", "To the light, this way and that."),
        one("refuses", "Not with that", "Back over the edge."),
        one("keeps", "She works alone", "The vice, a file, a breath; again and again."),
    ],
    build: |k, s| build(k, s, Kind::Bench),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Bench),
    score: |r, s, j| score(r, s, j, Kind::Bench),
    view: [1.02, 18.0, 12.0, 2.9],
};
pub const WIRELESS: Make = Make {
    id: "wireless",
    name: "the wireless",
    sort: Sort::Head,
    room: [0.74, 0.42, 0.70],
    options: with_shared![
        one("news", "The news", "What there was in the town, as the tube has it."),
        one("hums", "She hums", "In between."),
        one("knob", "Louder", "Her own hand comes round, and turns it."),
        one("day", "One of eleven days", "The hand of the dial goes to a mark, and she tells it."),
        one("names", "Five past nine", "The lamp in the arch goes low; a name to a bar."),
    ],
    build: |k, s| build(k, s, Kind::Shelf),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Shelf),
    score: |r, s, j| score(r, s, j, Kind::Shelf),
    view: [0.34, 20.0, 5.0, 1.9],
};

// ------------------------------------------------------------------------------------------------ an arm that is somebody's

/// How the limb on `bent.n` is bent just now, for whoever draws it: elbow, wrist, fingers, thumb, in degrees.
pub fn bent(p: &Pose, b: Id) -> Bend {
    let v = p.slide[b as usize] * 100.0;
    [Some(v.x), Some(v.y), Some(v.z), Some(v.z * 0.72)]
}
/// A left arm hangs there like this, seen from the part, if a right one hangs there as it is: its palm looks the other way. (Where there is an elbow it stays as it is, or that would bend the wrong way.)
pub fn turned(right: bool, share: Share) -> Quat {
    if right || share == Share::All { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }
}
/// How much of the limb is there.
pub fn share(make: &str) -> Share {
    match make { "doorward" => Share::Lower, _ => Share::All }
}
/// How long the arm of somebody of ordinary size is: over the elbow; and from there to the middle of the fist.
const LONG: [f32; 2] = [0.262, 0.300];
/// The arm that begins there and has its fist there; its elbow goes to that side. How the part has to stand for that, and how far the elbow is bent.
fn reaches(root: Vec3, fist: Vec3, elbow: Vec3) -> (Affine3A, f32) {
    let v = fist - root;
    let d = v.length().clamp(0.06, LONG[0] + LONG[1] - 0.004);
    let way = v.normalize_or(Vec3::NEG_Z);
    let a = ((LONG[0] * LONG[0] + d * d - LONG[1] * LONG[1]) / (2.0 * LONG[0] * d)).clamp(-1.0, 1.0).acos();
    let side = (elbow - way * elbow.dot(way)).normalize_or(Vec3::NEG_Y);
    let up = way * a.cos() + side * a.sin();
    let bend = PI - ((LONG[0] * LONG[0] + LONG[1] * LONG[1] - d * d) / (2.0 * LONG[0] * LONG[1])).clamp(-1.0, 1.0).acos();
    let fore = way * d - up * LONG[0];
    let (y, z) = (-up, -(fore - up * fore.dot(up)).normalize_or(Vec3::NEG_Z));
    (Affine3A::from_mat3_translation(Mat3::from_cols(y.cross(z), y, z), root), bend.to_degrees())
}
/// A stretch of a score, for one of the four: it begins at `t`, and what is said to be somewhere is meant to be there as seen from its own foot (`base`). By itself it has the whole of the score; as a part of something else
/// it does not say what has been done, and does not end it: it only remembers when it is over.
/// `limbs`: which things of the score are the arms that hang there, so that they are bent as the brackets say.
pub struct Part<'a> { s: &'a mut Score, t: f32, rate: f32, base: Option<Id>, over: f32, limbs: [Option<u8>; 2] }
impl<'a> Part<'a> {
    fn alone(s: &'a mut Score) -> Part<'a> { Part { s, t: 0.0, rate: 1.0, base: None, over: 0.0, limbs: [None; 2] } }
    /// A second of it in the score, and how long something takes there: nobody does the same thing twice at the same pace.
    fn at(&self, t: f32) -> f32 { self.t + t * self.rate }
    fn takes(&self, long: f32) -> f32 { long * self.rate }
    fn limb(&mut self, n: usize, joint: usize, t: f32, long: f32, deg: f32, e: Ease) {
        if let Some(i) = self.limbs[n] { let (t, long) = (self.at(t), self.takes(long)); self.s.bends(crate::score::Limb::Thing(i), joint, t, long, Some(deg), e); }
    }
    fn there(&self, at: Spot) -> Spot { match (at, self.base) { (Spot::At(p), Some(b)) => Spot::On(b, p), _ => at } }
    fn dice(&mut self) -> &mut crate::dice::Dice { &mut self.s.dice }
    fn go(&mut self, b: Id, d: Dof, t: f32, long: f32, to: f32, e: Ease) -> f32 { let (t, long) = (self.at(t), self.takes(long)); (self.s.go(b, d, t, long, to, e) - self.t) / self.rate }
    fn set(&mut self, b: Id, d: Dof, to: f32) { if self.base.is_none() { self.s.set(b, d, to) } else { self.s.go(b, d, self.t, 0.35, to, Ease::Soft); } }
    fn mine(&mut self, b: Id) { if self.base.is_none() { self.s.mine(b) } }
    fn over_from(&mut self, b: Id, t: f32, long: f32) { if self.base.is_none() { self.s.over_from(b, t, long) } }
    fn shown(&mut self, b: Id, t: f32, long: f32, yes: bool) { let (t, long) = (self.at(t), self.takes(long)); self.s.shown(b, t, long, yes) }
    #[allow(clippy::too_many_arguments)]
    fn rides(&mut self, rig: &Rig, b: Id, t: f32, long: f32, at: Spot, turn: Quat, e: Ease, arc: P3) { let (at, t, long) = (self.there(at), self.at(t), self.takes(long)); self.s.rides(rig, b, t, long, at, turn, e, arc); }
    fn sound(&mut self, t: f32, n: &'static str, at: Spot, loud: f32, pitch: f32) { let (at, t) = (self.there(at), self.at(t)); self.s.sound(t, n, at, loud, pitch) }
    fn hum(&mut self, t: f32, long: f32, n: &'static str, at: Spot, loud: f32, pitch: f32) { let (at, t, long) = (self.there(at), self.at(t), self.takes(long)); self.s.hum(t, long, n, at, loud, pitch) }
    fn hum_to(&mut self, t: f32, long: f32, n: &'static str, at: Spot, loud: [f32; 2], pitch: [f32; 2]) { let (at, t, long) = (self.there(at), self.at(t), self.takes(long)); self.s.hum_to(t, long, n, at, loud, pitch) }
    fn fx(&mut self, t: f32, long: f32, w: crate::score::Fx, at: Spot, way: P3, much: f32) { let (at, t, long) = (self.there(at), self.at(t), self.takes(long)); self.s.fx(t, long, w, at, way, much) }
    fn cue(&mut self, t: f32, w: What) { let t = self.at(t); self.s.cue(t, w) }
    fn say(&mut self, t: f32, who: Voice, about: &'static str) { let t = self.at(t); self.s.say(t, if self.base.is_none() { who } else { Voice::Victim }, about) }
    fn sees(&mut self, who: u8, t: f32, at: Option<Spot>) { let (at, t) = (at.map(|a| self.there(a)), self.at(t)); self.s.sees(who, t, at) }
    fn lid(&mut self, who: u8, eye: usize, t: f32, long: f32, to: Option<f32>) { let (t, long) = (self.at(t), self.takes(long)); self.s.lid(who, eye, t, long, to) }
    fn lips(&mut self, who: u8, t: f32, long: f32, to: Option<f32>) { let (t, long) = (self.at(t), self.takes(long)); self.s.lips(who, t, long, to) }
    fn lamp(&mut self, i: usize, t: f32, long: f32, to: f32) { if self.base.is_none() { let (t, long) = (self.at(t), self.takes(long)); self.s.lamp(i, t, long, to) } }
    fn deed(&mut self, t: f32, d: Deed) { if self.base.is_none() { let t = self.at(t); self.s.deed(t, d) } }
    fn end(&mut self, t: f32) { self.over = self.over.max(t); if self.base.is_none() { let t = self.at(t); self.s.end(t) } }
}
/// Which it is, where it begins, and to which side its elbow goes.
#[derive(Clone, Copy)]
struct Arm { b: Id, bent: Id, root: Vec3, elbow: Vec3, n: usize }
impl Arm {
    fn of(rig: &Rig, pre: &str, n: usize, k: Kind) -> Arm {
        let b = |w: &str| rig.bone(&format!("{pre}{w}.{n}"));
        let (root, elbow) = shoulder(k, n);
        Arm { b: b("hand"), bent: b("bent"), root, elbow, n }
    }
    /// It is bent like that within so long: elbow, wrist, fingers.
    fn bends(&self, s: &mut Part, t: f32, long: f32, to: [f32; 3], e: Ease) {
        s.go(self.bent, Dof::X, t, long, to[0] / 100.0, e);
        s.limb(self.n, ELBOW, t, long, to[0], e);
        self.wrist(s, t, long, to[1], e);
        self.shuts(s, t, long, to[2], e);
    }
    fn wrist(&self, s: &mut Part, t: f32, long: f32, to: f32, e: Ease) { s.go(self.bent, Dof::Y, t, long, to / 100.0, e); s.limb(self.n, WRIST, t, long, to, e); }
    fn shuts(&self, s: &mut Part, t: f32, long: f32, to: f32, e: Ease) { s.go(self.bent, Dof::Z, t, long, to / 100.0, e); s.limb(self.n, FINGERS, t, long, to, e); s.limb(self.n, THUMB, t, long, to * 0.72, e); }
    /// The fist is there within so long, in so many short steps that the elbow goes round and not across.
    fn goes(&self, s: &mut Part, rig: &Rig, t: f32, long: f32, from: Vec3, to: Vec3, e: Ease) -> f32 {
        self.follows(s, rig, t, long, 5, &|u| from.lerp(to, e.at(u)))
    }
    /// The same along any way: where the fist is, 0 .. 1.
    fn follows(&self, s: &mut Part, rig: &Rig, t: f32, long: f32, steps: usize, way: &dyn Fn(f32) -> Vec3) -> f32 {
        for i in 1..=steps {
            let (x, bend) = reaches(self.root, way(i as f32 / steps as f32), self.elbow);
            let (_, q, p) = x.to_scale_rotation_translation();
            let (u, one) = (t + long * (i - 1) as f32 / steps as f32, long / steps as f32);
            s.rides(rig, self.b, u, one, Spot::At(p), q, Ease::Line, [0.0; 3]);
            s.go(self.bent, Dof::X, u, one, bend / 100.0, Ease::Line);
            s.limb(self.n, ELBOW, u, one, bend, Ease::Line);
        }
        t + long
    }
}
fn shoulder(k: Kind, n: usize) -> (Vec3, Vec3) {
    match (k, n) {
        (Kind::Garden, _) => (V(-0.052, 0.930, -0.010), V(-0.55, -1.0, -0.35)),
        (Kind::Bench, 0) => (V(0.262, 1.010, 0.225), V(0.85, -0.55, 0.10)),
        (Kind::Bench, _) => (V(-0.262, 1.010, 0.225), V(-0.85, -0.55, 0.10)),
        (Kind::Door, _) => (HANDLE + V(0.0, 0.0, 0.215), Vec3::NEG_Y),
        (Kind::Shelf, _) => (V(-0.135, 0.205, 0.165), V(-1.0, 0.0, 0.55)),
    }
}

// ------------------------------------------------------------------------------------------------ where everything is

/// Where the neck ends that stands in each of them.
fn neck(k: Kind) -> P3 {
    match k { Kind::Door => [0.04, 0.205, -0.015], Kind::Garden => [0.0, 1.450, 0.0], Kind::Bench => [0.0, 1.065, 0.130], Kind::Shelf => [0.100, 0.098, 0.010] }
}
/// Her hand comes out of the door there; the knob of the wireless; what whoever watches has in her hand; the board of the bench, and its front edge.
const HANDLE: Vec3 = Vec3::new(-0.395, 0.160, 0.050);
const KNOB: Vec3 = Vec3::new(-0.393, 0.170, -0.105);
const ROPE: Vec3 = Vec3::new(-0.215, 1.040, -0.030);
const BOARD: f32 = 0.860;
const EDGE: f32 = -0.345;
/// Where the vice has something between its jaws, over the board; and where her fists lie when she waits.
const VICE: Vec3 = Vec3::new(0.110, BOARD + 0.120, -0.175);
const FISTS: [Vec3; 2] = [Vec3::new(0.300, BOARD + 0.045, -0.160), Vec3::new(-0.190, BOARD + 0.045, -0.140)];
/// The file, from her right fist.
const FILE: Vec3 = Vec3::new(0.130, -0.036, 0.020);

struct Dress { shell: Stuff, bone: Stuff, brass: Stuff, iron: Stuff, wood: Stuff, lamp: Stuff, glow: [f32; 3], black: bool }
fn dress(s: &Spec) -> Dress {
    let poor = s.variant == 1;
    let rust = if poor { 0.16 } else { 0.03 };
    if s.house == 1 { Dress { shell: S::PLATE_DARK.rust(rust, 4.0), bone: S::BLACK_IRON.rust(rust * 0.6, 4.0), brass: S::STEEL.rust(rust, 3.0), iron: S::BLACK_IRON.rust(rust, 5.0), wood: S::HIDE.weave(Weave::Brushed).lit(0.45), lamp: S::LAMP_COLD, glow: [0.66, 0.86, 1.0], black: true } }
    else { Dress { shell: S::SHELL.rust(rust, 4.0), bone: S::BONE.rust(rust, 5.0), brass: S::BRASS.rust(rust, 3.0), iron: S::BLACK_IRON.rust(rust, 5.0), wood: S::HIDE.weave(Weave::Brushed).lit(if poor { 0.8 } else { 1.05 }), lamp: S::LAMP_AMBER, glow: [1.0, 0.76, 0.42], black: false } }
}

// ------------------------------------------------------------------------------------------------ what they look like

/// One of them as a part of something else: its foot there, turned by so many degrees; what its parts are called begins with `pre`, and its neck is the `n`-th of that machine. It has no lamp then. Says on which part it stands.
pub fn stands(k: &mut Bench, s: &Spec, of: Kind, pre: &str, n: usize, at: P3, deg: f32) -> Id {
    let base = k.bone_r(&format!("{pre}foot"), at, [0.0, deg, 0.0]);
    let (first, lamps, sockets, blocks) = (k.bones.len(), k.lamps.len(), k.sockets.len(), k.solid.len());
    k.on(base, |k| built(k, s, of, Some(n)));
    for b in &mut k.bones[first..] { if !b.name.starts_with("seat") && !b.name.starts_with("tip") && !b.name.starts_with("ring") && !b.name.starts_with("bead") { b.name = format!("{pre}{}", b.name); } }
    k.lamps.truncate(lamps);
    k.sockets.truncate(sockets);
    k.solid.truncate(blocks);
    base
}
fn build(k: &mut Bench, s: &Spec, of: Kind) {
    built(k, s, of, None);
}
fn built(k: &mut Bench, s: &Spec, of: Kind, inside: Option<usize>) {
    let w = dress(s);
    let n = neck(of);
    match of {
        Kind::Door => door(k, &w),
        Kind::Garden => garden(k, &w),
        Kind::Bench => bench(k, &w, if inside.is_some() { 0.65 } else { 0.78 }),
        Kind::Shelf => shelf(k, &w),
    }
    // ---- a collar of iron, and what holds her
    let hold = |k: &mut Bench, at: P3| {
        k.lathe([at[0], at[1] - 0.105, at[2]], [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.078, 0.014], [0.054, 0.024]], 9, w.iron);
        // (as a part of something else it has fewer joints: nobody is put in there, or taken out)
        match inside { None => { throat_in(k, 0, at, true, s.house); } Some(n) => { super::throat::made(k, n, at, s.house, false, [false, false]); } }
    };
    if of == Kind::Garden { let b = k.bone("round", [0.0, n[1] - 0.105, 0.0]); k.on(b, |k| { hold(k, [0.0, 0.105, 0.0]); roof(k, &w); }); } else { hold(k, n); }
    // ---- and the arm, or two: a cup for the joint, and nothing in it but what is hers
    for i in 0..if of == Kind::Bench { 2 } else { 1 } {
        let (root, _) = shoulder(of, i);
        let rest = rest(of, i);
        let (_, q, p) = rest.0.to_scale_rotation_translation();
        let b = k.bone(&format!("hand.{i}"), [0.0; 3]);
        k.bones[b as usize].rest = Affine3A::from_rotation_translation(q, p);
        k.on(b, |k| {
            // (the joint itself, as somebody has bolted it on: a ring of brass, three screws)
            if matches!(of, Kind::Garden | Kind::Bench) { k.lathe([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.050, 0.008], [0.056, 0.030], [0.052, 0.058]], 9, w.iron); k.ring([0.0, 0.020, 0.0], 3, 0.055, |k, _| k.bolt([0.0; 3], [0.0, 0.0, -1.0], 0.010, S::STEEL)); }
        });
        k.bone(&format!("bent.{i}"), [root.x, root.y + 0.001, root.z]);
    }
}
/// How each arm hangs by itself: where the part stands, and how it is bent.
fn rest(k: Kind, n: usize) -> (Affine3A, [f32; 3]) {
    let (root, elbow) = shoulder(k, n);
    match k {
        // (out of the door, the palm up and a little open, as one holds it out)
        Kind::Door => (Affine3A::from_mat3_translation(Mat3::from_cols(V(0.0, -1.0, 0.0), Vec3::Z, V(-1.0, 0.0, 0.0)), root), [0.0, 6.0, 26.0]),
        // (out of the slot, along the side of the cabinet, two fingers on the knob)
        Kind::Shelf => { let (x, b) = reaches(root, KNOB + V(-0.030, 0.026, 0.020), elbow); (x, [b, 14.0, 42.0]) }
        Kind::Garden => { let (x, b) = reaches(root, ROPE, elbow); (x, [b, 0.0, 84.0]) }
        Kind::Bench => { let (x, b) = reaches(root, FISTS[n], elbow); (x, [b, 0.0, 46.0]) }
    }
}
/// A hood beaten out of two shoulders: two shells, and the seam where they meet.
fn hood(k: &mut Bench, w: &Dress, at: Vec3, wide: f32, deep: f32, high: f32) {
    k.both(|k| {
        let r = |a: f32, u: f32| { let (sn, c) = a.sin_cos(); let q = (1.0 - u * u).max(0.0).sqrt(); at + V(sn * wide * (0.30 + 0.70 * q), high * u, -c * deep * (0.35 + 0.65 * q)) };
        let n = 5;
        for i in 0..n { let (a, b) = (PI * 0.92 * i as f32 / n as f32, PI * 0.92 * (i + 1) as f32 / n as f32); for (u, v) in [(0.0f32, 0.55f32), (0.55, 0.92), (0.92, 1.0)] { k.quad([r(a, v), r(a, u), r(b, u), r(b, v)], None, w.shell); k.quad([r(b, v) - Vec3::Y * 0.006, r(b, u) - Vec3::Y * 0.006, r(a, u) - Vec3::Y * 0.006, r(a, v) - Vec3::Y * 0.006], None, S::SOOTED); } }
        k.quad([r(0.0, 1.0), r(PI * 0.92, 1.0), at + V(0.0, high, deep * 0.3), at + V(0.0, high, -deep * 0.3)], Some(Vec3::Y), w.shell);
    });
    // (the seam, with rivets; and what was once the edge of a sleeve)
    k.gut(&[(at + V(0.0, 0.004, -deep * 1.01), 0.008), (at + V(0.0, high * 0.60, -deep * 0.86), 0.009), (at + V(0.0, high * 1.01, -deep * 0.34), 0.009), (at + V(0.0, high * 1.01, deep * 0.34), 0.009)], 5, w.brass);
    for i in 0..7 { let a = PI * (-0.8 + 1.6 * i as f32 / 6.0); k.bolt((at + V(a.sin() * wide * 1.003, 0.022, -a.cos() * deep * 1.003)).into(), [a.sin(), 0.0, -a.cos()], 0.007, w.brass); }
}
fn glow(k: &mut Bench, w: &Dress, at: P3, reach: f32, stem: f32) {
    k.part("glow", at, |k| {
        if stem > 0.0 { k.tube([0.0, 0.020, 0.0], [0.0, stem, 0.0], 0.007, 5, w.brass); }
        k.lathe([0.0, 0.030, 0.0], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.026, 0.012], [0.030, 0.026]], 8, w.brass);
        k.lathe([0.0, 0.004, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.024, 0.016], [0.010, 0.032], [0.0, 0.035]], 8, w.lamp);
        k.lamp([0.0, -0.06, -0.05], w.glow, reach);
    });
}
/// Beside a door: a box on the wall under a hood; a flap before her face; a plate with somebody's name; and out of the door, for a handle, a hand.
fn door(k: &mut Bench, w: &Dress) {
    k.stand([0.04, 0.0, 0.180], [0.580, 0.860, 0.030], w.iron).panel(F::Front, 0.03);
    for x in [-1.0f32, 1.0] { k.cube([0.04 + x * 0.262, 0.440, 0.040], [0.026, 0.620, 0.270], w.wood); k.gut(&[(V(0.04 + x * 0.262, 0.105, -0.120), 0.018), (V(0.04 + x * 0.290, 0.300, -0.135), 0.014), (V(0.04 + x * 0.284, 0.560, -0.130), 0.014), (V(0.04 + x * 0.250, 0.735, -0.115), 0.019)], 6, w.bone); }
    k.cube([0.04, 0.085, 0.010], [0.560, 0.030, 0.340], w.wood).band(F::Front, 0.0, 9.0, w.brass);
    k.cube([0.04, 0.425, 0.158], [0.500, 0.660, 0.016], S::SOOTED);
    // (the hood stands on a hinge at the back: she is put in from above, and it is shut over her)
    k.part("lid", [0.04, 0.728, 0.170], |k| { hood(k, w, V(0.0, 0.0, -0.180), 0.318, 0.236, 0.160); k.tube([-0.200, 0.004, 0.0], [0.200, 0.004, 0.0], 0.010, 6, w.brass); glow(k, w, [0.0, 0.017, -0.230], 1.9, 0.08); });
    // ---- the flap, out of the same shell, on two pins: a plate over her forehead, a plate before her mouth, and between them a gap: her eyes are all that one sees of her as long as nobody has rung
    k.part("lid.flap", [0.04, 0.712, -0.196], |k| {
        k.tube([-0.250, 0.0, 0.0], [0.250, 0.0, 0.0], 0.009, 6, w.brass);
        let half = 0.232f32;
        let z = |x: f32, y: f32| -0.034 - 0.040 * (1.0 - (x / half) * (x / half)) - 0.022 * (1.0 - ((y + 0.24) / 0.24).powi(2));
        let mut plate = |a: f32, b: f32, m: Stuff| for i in 0..6 {
            let (p, q) = (-half + half / 3.0 * i as f32, -half + half / 3.0 * (i + 1) as f32);
            k.quad([V(q, a, z(q, a)), V(q, b, z(q, b)), V(p, b, z(p, b)), V(p, a, z(p, a))], Some(Vec3::NEG_Z), m);
            let g = 0.008;
            k.quad([V(p, a, z(p, a) + g), V(p, b, z(p, b) + g), V(q, b, z(q, b) + g), V(q, a, z(q, a) + g)], Some(Vec3::Z), S::OIL);
            k.quad([V(q, b, z(q, b)), V(q, b, z(q, b) + g), V(p, b, z(p, b) + g), V(p, b, z(p, b))], Some(Vec3::NEG_Y), m);
            k.quad([V(p, a, z(p, a)), V(p, a, z(p, a) + g), V(q, a, z(q, a) + g), V(q, a, z(q, a))], Some(Vec3::Y), m);
        };
        plate(0.0, -0.150, w.shell);
        plate(-0.384, -0.474, w.shell);
        // (what holds them together, on either side: two straps, and a lip of brass round the gap)
        for x in [-1.0f32, 1.0] { let v: Vec<(Vec3, f32)> = (0..=6).map(|i| { let y = -0.470 * i as f32 / 6.0; (V(x * (half - 0.012), y, z(half - 0.012, y) - 0.003), 0.010) }).collect(); k.gut(&v, 5, w.brass); }
        for y in [-0.154f32, -0.380] { let v: Vec<(Vec3, f32)> = (0..=6).map(|i| { let x = (half - 0.012) * (-1.0 + i as f32 / 3.0); (V(x, y, z(x, y) - 0.002), 0.006) }).collect(); k.gut(&v, 5, w.brass); }
        // (a small shutter for the gap, that nobody has ever shut)
        k.beam([-0.160, -0.140, z(0.160, -0.140) - 0.024], [0.160, -0.140, z(0.160, -0.140) - 0.024], 0.008, 0.022, w.iron);
    });
    // ---- the plate with a name: one's own
    k.cube([0.04, 0.030, -0.120], [0.320, 0.075, 0.012], w.brass.lit(1.1));
    for x in [-0.12f32, 0.12] { k.tube([0.04 + x, 0.080, -0.120], [0.04 + x, 0.062, -0.120], 0.006, 4, w.iron); }
    k.socket("name", [0.04, 0.030, -0.127], [0.0, 0.0, -1.0]);
    // ---- a rod from her to the bolt; the rose on the door that her hand comes out of; the bolt itself
    let h = HANDLE;
    k.part("rose", (h + V(0.0, 0.0, 0.122)).into(), |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.082, 0.0], [0.080, 0.010], [0.056, 0.018], [0.046, 0.012]], 12, w.brass); for i in 0..4 { let a = TAU * (i as f32 + 0.5) / 4.0; k.bolt([a.cos() * 0.068, a.sin() * 0.068, -0.010], [0.0, 0.0, -1.0], 0.009, S::STEEL); } });
    k.part("bolt", [-0.275, 0.460, 0.120], |k| { k.tube([-0.220, 0.0, 0.0], [0.016, 0.0, 0.0], 0.0125, 7, S::STEEL); k.lathe([-0.060, 0.0, -0.012], [0.0, 0.0, -1.0], &[[0.010, 0.0], [0.009, 0.020], [0.019, 0.026], [0.016, 0.040]], 7, w.brass); });
    for x in [-0.248f32, -0.335] { k.cube([x, 0.460, 0.132], [0.036, 0.052, 0.050], w.iron); }
    k.gut(&[(V(-0.225, 0.180, 0.110), 0.008), (V(-0.290, 0.200, 0.140), 0.009), (h + V(0.055, 0.010, 0.118), 0.008)], 5, S::STEEL);
    // ---- a bell on a spring
    k.gut(&[(V(0.318, 0.560, 0.080), 0.007), (V(0.372, 0.640, 0.050), 0.005), (V(0.368, 0.612, 0.000), 0.005)], 5, S::STEEL);
    k.part("bell", [0.368, 0.610, 0.000], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.024, 0.006], [0.030, 0.030], [0.040, 0.050], [0.034, 0.050], [0.020, 0.014]], 9, w.brass); k.gut(&[(V(0.0, -0.010, 0.0), 0.003), (V(0.0, -0.050, 0.0), 0.007)], 5, S::STEEL); });
}
/// Where two paths meet: a post; a roof the size of two shoulders; one arm, that has hold of a rope, and at the end of that a bell.
fn garden(k: &mut Bench, w: &Dress) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.215, 0.0], [0.215, 0.018], [0.075, 0.050], [0.052, 0.110]], 10, w.iron);
    k.gut(&[(V(0.0, 0.05, 0.0), 0.046), (V(0.006, 0.60, 0.0), 0.034), (V(-0.004, 0.94, 0.0), 0.040), (V(0.0, 1.29, 0.0), 0.046)], 9, w.bone);
    for y in [0.38f32, 0.78, 1.13] { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.044, 0.0], [0.054, 0.008], [0.054, 0.034], [0.044, 0.042]], 9, w.iron); }
    k.lathe([0.0, 1.275, 0.0], [0.0, 1.0, 0.0], &[[0.046, 0.0], [0.100, 0.028], [0.104, 0.056], [0.086, 0.066]], 12, w.brass);
    k.block([0.0; 3], [0.24, 1.7, 0.24]);
    // ---- the shoulder: a cup of iron on the post
    let (r, _) = shoulder(Kind::Garden, 0);
    k.gut(&[(V(0.0, 0.875, 0.0), 0.030), (V(-0.030, 0.945, -0.004), 0.034), (r + V(0.0, 0.030, 0.0), 0.036)], 7, w.iron);
    // ---- an arm of iron, a bell under it, a rope down from its tongue
    k.gut(&[(V(0.0, 1.215, 0.0), 0.020), (V(-0.110, 1.282, -0.018), 0.014), (V(-0.215, 1.276, -0.030), 0.016)], 6, w.iron);
    k.part("bell", [-0.215, 1.262, -0.030], |k| {
        k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.040, 0.010], [0.050, 0.048], [0.074, 0.088], [0.066, 0.088], [0.040, 0.044], [0.030, 0.018]], 11, w.brass);
        k.gut(&[(V(0.0, -0.020, 0.0), 0.004), (V(0.0, -0.088, 0.0), 0.012), (V(0.0, -0.098, 0.0), 0.008)], 6, S::STEEL);
    });
    k.part("rope", [-0.215, 1.166, -0.030], |k| { k.gut(&[(Vec3::ZERO, 0.0055), (V(0.003, -0.10, 0.0), 0.0060), (V(0.0, -0.33, 0.004), 0.0060)], 5, S::HIDE.lit(1.3)); for y in [-0.060f32, -0.285] { k.lathe([0.0, y, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.013, 0.008], [0.013, 0.022], [0.006, 0.030]], 6, S::HIDE); } });
}
/// The roof over whoever watches; it goes round with her, and tips back.
fn roof(k: &mut Bench, w: &Dress) {
    k.lathe([0.0, -0.008, 0.0], [0.0, 1.0, 0.0], &[[0.080, 0.0], [0.096, 0.010], [0.090, 0.026]], 12, w.iron);
    for x in [-1.0f32, 1.0] { k.gut(&[(V(x * 0.080, 0.012, 0.040), 0.014), (V(x * 0.200, 0.085, 0.085), 0.012), (V(x * 0.268, 0.260, 0.090), 0.011), (V(x * 0.262, 0.470, 0.130), 0.011), (V(x * 0.215, 0.585, 0.180), 0.014)], 7, w.bone); }
    k.part("hood", [0.0, 0.588, 0.180], |k| { hood(k, w, V(0.0, -0.012, -0.190), 0.292, 0.262, 0.120); k.tube([-0.230, 0.0, 0.0], [0.230, 0.0, 0.0], 0.008, 6, w.brass); glow(k, w, [0.0, 0.020, -0.320], 2.6, 0.0); });
}
/// A bench of her own: a board with a hollow in it where the hands have been going on; a vice; and at the back edge what holds her, on a neck of iron, under a shade.
fn bench(k: &mut Bench, w: &Dress, hw: f32) {
    let x = hw - 0.10;
    k.cube([0.0, BOARD - 0.028, -0.010], [hw * 2.0, 0.056, 0.670], w.wood).band(F::Front, 0.0, 0.010, w.iron);
    for (x, z) in [(-x, -0.27f32), (x, -0.27), (-x, 0.25), (x, 0.25)] { k.beam([x, 0.0, z], [x, BOARD - 0.05, z], 0.070, 0.070, w.wood.lit(0.85)); }
    for z in [-0.27f32, 0.25] { k.beam([-x, 0.20, z], [x, 0.20, z], 0.045, 0.060, w.wood.lit(0.8)); }
    k.block([0.0, 0.0, 0.0], [hw * 2.0, BOARD, 0.67]);
    // (the hollow)
    k.quad([V(0.17, BOARD + 0.0012, -0.05), V(0.15, BOARD + 0.0012, -0.23), V(-0.15, BOARD + 0.0012, -0.23), V(-0.17, BOARD + 0.0012, -0.05)], Some(Vec3::Y), w.wood.lit(0.62));
    k.quad([V(0.10, BOARD + 0.0020, -0.08), V(0.09, BOARD + 0.0020, -0.20), V(-0.09, BOARD + 0.0020, -0.20), V(-0.10, BOARD + 0.0020, -0.08)], Some(Vec3::Y), w.wood.lit(0.45));
    // ---- at the back: a rail, two clamps, a neck like a swan's
    k.cube([0.0, BOARD + 0.030, 0.290], [0.62, 0.060, 0.030], w.iron);
    for x in [-0.26f32, 0.26] { k.cube([x, BOARD - 0.012, 0.312], [0.050, 0.150, 0.030], w.iron); k.cube([x, BOARD - 0.082, 0.275], [0.050, 0.022, 0.100], w.iron); k.lathe([x, BOARD - 0.150, 0.250], [0.0, 1.0, 0.0], &[[0.022, 0.0], [0.022, 0.012], [0.008, 0.018], [0.008, 0.070]], 7, S::STEEL); }
    k.gut(&[(V(0.0, BOARD + 0.02, 0.290), 0.034), (V(0.0, BOARD + 0.075, 0.325), 0.028), (V(0.0, BOARD + 0.120, 0.255), 0.026), (V(0.0, BOARD + 0.110, 0.190), 0.027), (V(0.0, BOARD + 0.103, 0.132), 0.030)], 8, w.bone);
    // (one bone each for the shoulders)
    for i in 0..2 { let (r, _) = shoulder(Kind::Bench, i); k.gut(&[(V(r.x * 1.04, BOARD + 0.03, 0.290), 0.024), (V(r.x * 1.08, 0.955, 0.300), 0.018), (r + V(0.0, 0.012, 0.030), 0.034)], 7, w.iron); }
    // ---- the shade over her, that was a shoulder; and the lamp in it
    k.gut(&[(V(0.0, BOARD + 0.05, 0.312), 0.013), (V(0.0, 1.180, 0.392), 0.011), (V(0.0, 1.420, 0.402), 0.011), (V(0.0, 1.595, 0.345), 0.012), (V(0.0, 1.645, 0.330), 0.012)], 7, w.brass);
    k.part("shade", [0.0, 1.635, 0.330], |k| { k.tube([0.0, -0.05, 0.0], [0.0, 0.03, 0.0], 0.014, 6, w.brass); hood(k, w, V(0.0, -0.028, -0.240), 0.270, 0.236, 0.096); glow(k, w, [0.0, -0.008, -0.340], 2.4, 0.05); });
    // ---- the vice: a jaw that stands, a jaw that comes, a screw with a bar through its head
    let v = VICE;
    k.cube([v.x, BOARD + 0.045, v.z + 0.060], [0.150, 0.090, 0.110], w.iron);
    k.cube([v.x, v.y - 0.030, v.z + 0.045], [0.130, 0.100, 0.040], w.iron).band(F::Top, 0.0, 9.0, S::STEEL);
    k.part("jaw", [v.x, v.y - 0.030, v.z - 0.030], |k| { k.cube([0.0, 0.0, -0.022], [0.130, 0.100, 0.040], w.iron).band(F::Top, 0.0, 9.0, S::STEEL); k.tube([0.0, -0.045, 0.0], [0.0, -0.045, 0.080], 0.016, 7, S::STEEL); });
    k.part("screw", [v.x, v.y - 0.075, v.z - 0.080], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.018, 0.060], [0.026, 0.066], [0.022, 0.092]], 8, S::STEEL); k.tube([-0.105, 0.0, -0.078], [0.105, 0.0, -0.078], 0.0060, 6, S::STEEL); for x in [-0.105f32, 0.105] { k.lathe([x, 0.0, -0.078], [x.signum(), 0.0, 0.0], &[[0.006, 0.0], [0.012, 0.006], [0.0, 0.014]], 6, S::STEEL); } });
    // ---- what she has to do with: a piece of wood, a file
    k.part("wood", [v.x, v.y + 0.020, v.z], |k| { k.hull([[-0.090, -0.055, -0.016], [0.080, -0.055, -0.016], [0.080, -0.055, 0.016], [-0.090, -0.055, 0.016], [-0.075, 0.020, -0.014], [0.090, 0.012, -0.015], [0.090, 0.012, 0.015], [-0.075, 0.020, 0.014]], S::HIDE.weave(Weave::Brushed).lit(1.5)); });
    k.part("file", FISTS[0].into(), |k| { k.tube([0.0, 0.0, -0.010], [0.0, 0.0, 0.060], 0.013, 7, S::HIDE); k.lathe([0.0, 0.0, 0.060], [0.0, 0.0, 1.0], &[[0.013, 0.0], [0.016, 0.012], [0.008, 0.020]], 7, S::HIDE); k.cube([0.0, 0.0, -0.125], [0.020, 0.0065, 0.230], S::STEEL.lit(0.8)); });
}
/// On a shelf: a cabinet such as everybody has; in the arch of it, where others have a cloth, a lamp and a face; a dial with eleven marks; and at the side the knob, and whose hand that is.
fn shelf(k: &mut Bench, w: &Dress) {
    let (hw, h, hd) = (0.360f32, 0.672f32, 0.205f32);
    let f = 0.018;
    k.cube([0.0, 0.030 + f * 0.5, 0.0], [hw * 2.0, f, hd * 2.0], w.wood);
    for x in [-1.0f32, 1.0] { k.cube([x * (hw - f * 0.5), (h + 0.030) * 0.5, 0.0], [f, h - 0.030, hd * 2.0], w.wood); }
    k.cube([0.0, (h + 0.030) * 0.5, hd - 0.008], [hw * 2.0 - 0.02, h - 0.030, 0.012], S::SOOTED);
    for (x, z) in [(-0.31f32, -0.16f32), (0.31, -0.16), (-0.31, 0.16), (0.31, 0.16)] { k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.020, 0.012], [0.026, 0.032]], 7, S::RUBBER); }
    // ---- the front: an arch, and all round it board
    let c = V(0.100, 0.388, -hd);
    let r = 0.236;
    let n = 9;
    let arch = |i: usize| { let a = PI * i as f32 / n as f32; V(c.x + a.cos() * r, c.y + a.sin() * r, 0.0) };
    let z = -hd + 0.006;
    for i in 0..n { let (a, b) = (arch(i), arch(i + 1)); let up = |p: Vec3| V((p.x - c.x) * 1.0 / r * 0.262 + c.x, h, 0.0).with_x(((p.x - c.x) / r * 0.262 + c.x).clamp(-hw + 0.012, hw - 0.012)); k.quad([up(a).with_z(z), a.with_z(z), b.with_z(z), up(b).with_z(z)], Some(Vec3::NEG_Z), w.wood); k.quad([a.with_z(z), a.with_z(z + 0.10), b.with_z(z + 0.10), b.with_z(z)], None, w.shell.lit(0.8)); }
    k.cube([(c.x + r + hw) * 0.5, h * 0.5 + 0.018, z + 0.004], [hw - c.x - r, h - 0.045, 0.010], w.wood);
    k.cube([(c.x - r - hw) * 0.5, h * 0.5 + 0.018, z + 0.004], [hw + c.x - r, h - 0.045, 0.010], w.wood);
    k.cube([c.x, 0.054, z + 0.004], [r * 2.0, 0.016, 0.010], w.wood);
    // (the arch itself was a shoulder: it is beaten thin, and has been polished for years)
    let v: Vec<(Vec3, f32)> = (0..=n).map(|i| (arch(i).with_z(z - 0.006), 0.011)).collect();
    k.gut(&v, 6, w.shell);
    for x in [-1.0f32, 1.0] { k.gut(&[(V(c.x + x * r, c.y, z - 0.006), 0.011), (V(c.x + x * r, 0.090, z - 0.006), 0.011)], 6, w.shell); }
    // ---- the lid, with the lamp in it, and a strap to carry her by
    k.part("lid", [0.0, h, hd], |k| {
        k.cube([0.0, 0.0, -hd], [hw * 2.0 + 0.020, f * 1.3, hd * 2.0 + 0.016], w.wood).band(F::Sides, 0.0, 0.006, w.brass);
        glow(k, w, [c.x, -0.034, -hd - 0.100], 1.6, 0.03);
        k.gut(&[(V(-0.130, 0.010, -hd), 0.010), (V(-0.110, 0.040, -hd), 0.010), (V(0.110, 0.040, -hd), 0.010), (V(0.130, 0.010, -hd), 0.010)], 6, S::HIDE);
    });
    // ---- the dial: eleven marks, from the one side to the other
    let d = V(-0.250, 0.452, z - 0.002);
    k.lathe(d.into(), [0.0, 0.0, -1.0], &[[0.098, 0.0], [0.098, 0.006], [0.088, 0.010], [0.086, 0.004]], 18, w.brass);
    let black = w.black;
    fine(k, [d + V(0.084, 0.084, -0.0052), d + V(0.084, -0.084, -0.0052), d + V(-0.084, -0.084, -0.0052), d + V(-0.084, 0.084, -0.0052)], Vec3::NEG_Z, 42, 42, S::ENAMEL, |t| {
        let (paper, ink): (Rgba, Rgba) = if black { ([24, 26, 32, 255], [196, 40, 30, 255]) } else { ([222, 208, 168, 255], [52, 40, 30, 255]) };
        let rim: Rgba = if black { [60, 62, 68, 255] } else { [120, 92, 44, 255] };
        for y in 0..t.h { for x in 0..t.w { let (a, b) = (x as f32 - 20.5, y as f32 - 20.5); t.put(x, y, if a * a + b * b > 20.5 * 20.5 { rim } else { paper }); } }
        for i in 0..11 { let a = (-MARKS + 2.0 * MARKS * i as f32 / 10.0).to_radians(); for r in 14..19 { t.put((20.5 + a.sin() * r as f32).round() as i32, (24.0 - a.cos() * r as f32).round() as i32, ink); } }
        for x in 10..31 { if x % 3 > 0 { t.put(x, 31, ink); } }
    });
    k.part("needle", (d + V(0.0, -0.014, -0.009)).into(), |k| { k.cube([0.0, 0.034, 0.0], [0.0045, 0.078, 0.002], S::ENAMEL_RED); k.lathe([0.0, 0.0, 0.002], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.010, 0.006], [0.0, 0.008]], 8, w.brass); });
    // ---- under it a cloth, and behind that something that moves when she speaks
    k.part("cone", [-0.250, 0.200, z - 0.001], |k| { k.cube([0.0, 0.0, 0.0], [0.180, 0.154, 0.006], Stuff::new([0x2A1E12, 0x3E2D1B, 0x574027, 0x705537, 0x896C49, 0xA3865F], Weave::Cast).polish(0.02).grain(0.8)); });
    for i in 0..7 { k.cube([-0.250, 0.132 + 0.0225 * i as f32, z - 0.010], [0.190, 0.007, 0.008], w.wood.lit(0.7)); }
    for x in [-0.345f32, -0.155] { k.cube([x, 0.200, z - 0.008], [0.010, 0.165, 0.010], w.brass); }
    // ---- the knob; and behind it a slot, bound in brass, that an arm comes out of
    k.part("knob", KNOB.into(), |k| { k.lathe([0.034, 0.0, 0.0], [-1.0, 0.0, 0.0], &[[0.010, 0.0], [0.010, 0.016], [0.030, 0.020], [0.028, 0.044], [0.018, 0.048], [0.0, 0.048]], 9, w.brass); k.cube([-0.012, 0.022, 0.0], [0.006, 0.014, 0.006], S::ENAMEL_RED); });
    k.gut(&[(V(-hw - 0.004, 0.250, 0.060), 0.008), (V(-hw - 0.004, 0.250, 0.145), 0.008), (V(-hw - 0.004, 0.140, 0.145), 0.008), (V(-hw - 0.004, 0.140, 0.060), 0.008), (V(-hw - 0.004, 0.250, 0.060), 0.008)], 5, w.brass);
    k.cube([-hw - 0.002, 0.195, 0.102], [0.004, 0.110, 0.085], S::OIL);
}
/// How far to either side the marks on the dial go, in degrees.
const MARKS: f32 = 78.0;

// ------------------------------------------------------------------------------------------------ what they do by themselves

fn soft(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
/// How far she has got on her round, in degrees: once in a minute, and she looks for a moment longer where it was dark the last time.
fn round_at(c: f32, seed: u64) -> f32 {
    let u = (c / 60.0 + (seed % 60) as f32 / 60.0).fract();
    360.0 * u + 11.0 * (u * TAU * 3.0 + seed as f32).sin() + 6.0 * (u * TAU * 5.0).sin()
}
/// The same for one that is a part of something else: it hangs or stands there as it does when nothing is asked of it. `seat`: which neck it has.
pub fn waits(rig: &Rig, p: &mut Pose, of: Kind, pre: &str) {
    let b = |x: &str| rig.bone(&format!("{pre}{x}"));
    for i in 0..if of == Kind::Bench { 2 } else { 1 } { p.slide(b(&format!("bent.{i}")), Vec3::from(rest(of, i).1) / 100.0); }
    match of {
        Kind::Door => p.turn(b("lid.flap"), Vec3::X, 9.0),
        Kind::Garden => p.turn(b("hood"), Vec3::X, 3.0),
        Kind::Bench => { p.grow[b("wood") as usize] = Vec3::splat(GONE); p.slide(b("file"), FILE); p.turn(b("file"), Vec3::Y, -24.0); }
        Kind::Shelf => p.turn(b("needle"), Vec3::Z, 20.0),
    }
}
/// And it does one of the things that such a one does (by the word of that option), from that second on; says when it is over. What the others are told of it (`Deed`), whoever has it as a part has to say.
/// `limbs`: which things of that score are her right arm and her left (at the door, in the garden and on the shelf there is only the first of them, whichever it is). `thing`: what lies before her on the bench, if it is not a piece
/// of wood.
#[allow(clippy::too_many_arguments)]
pub fn does(s: &mut Score, rig: &Rig, of: Kind, pre: &str, n: usize, j: &Job, limbs: [Option<u8>; 2], thing: Option<Tried>, t: f32, id: &str) -> f32 {
    let k = s.dice.range(0.92, 1.10);
    let w = is(rig, of, pre, n, j, thing, k);
    let mut q = Part { s, t, rate: 1.0, base: Some(rig.bone(&format!("{pre}foot"))), over: 0.0, limbs };
    match of { Kind::Door => at_the_door(&mut q, &w, j, id), Kind::Garden => in_the_garden(&mut q, &w, j, id), Kind::Bench => at_the_bench(&mut q, &w, j, id), Kind::Shelf => on_the_shelf(&mut q, &w, j, id) }
    t + q.over
}
/// Something that is laid before her on her bench: which part it is, how high its middle is over the board, how it is turned; and where it is to lie when she has looked at it (all from the foot of the bench).
#[derive(Clone, Copy, Debug)]
pub struct Tried { pub b: Id, pub high: f32, pub turn: Quat, pub to: Vec3 }
fn is<'a>(rig: &'a Rig, of: Kind, pre: &str, n: usize, j: &Job, thing: Option<Tried>, k: f32) -> Is<'a> {
    let wood = thing.unwrap_or(plain(rig, pre));
    Is { rig, pre: pre.to_string(), a: Arm::of(rig, pre, 0, of), how: Manner::of(&mind(j)), on: awake(j), seat: rig.bone(&format!("seat{n}")), k, r: rest(of, 0).1, wood }
}
/// A piece of wood, as there is one in every bench.
fn plain(rig: &Rig, pre: &str) -> Tried {
    Tried { b: rig.has(&format!("{pre}wood")).unwrap_or(0), high: 0.055, turn: Quat::from_rotation_y(0.3), to: V(0.04, BOARD + 0.055, EDGE + 0.080) }
}
/// The lid over her is opened, or shut: what is over each of them is on a hinge, for whoever puts her in from above.
pub fn opens(s: &mut Score, rig: &Rig, of: Kind, pre: &str, t: f32, long: f32, open: bool) -> f32 {
    let b = |x: &str| rig.bone(&format!("{pre}{x}"));
    let (id, d, wide, shut) = match of { Kind::Door => (b("lid"), Dof::RX, 104.0, 0.0), Kind::Garden => (b("hood"), Dof::RX, 108.0, 3.0), Kind::Bench => (b("shade"), Dof::RY, 112.0, 0.0), Kind::Shelf => (b("lid"), Dof::RX, 100.0, 0.0) };
    s.sound(if open { t } else { t + long }, if open { "arm.mill.joint" } else { "arm.mill.flapdown" }, Spot::On(id, Vec3::ZERO), if open { 0.3 } else { 0.6 }, if open { 0.9 } else { 0.8 });
    s.go(id, d, t, long, if open { wide } else { shut }, if open { Ease::Out } else if of == Kind::Bench { Ease::Soft } else { Ease::Drop })
}
/// Her left hand takes boards out of a rack and sets them down where they belong, one after another, and the right one knocks on each: `from` and `to`, how each stands, measured from the foot of the bench.
#[allow(clippy::too_many_arguments)]
pub fn builds(s: &mut Score, rig: &Rig, pre: &str, n: usize, j: &Job, limbs: [Option<u8>; 2], t: f32, one: f32, boards: &[(Id, Affine3A, Affine3A)]) -> f32 {
    let w = is(rig, Kind::Bench, pre, n, j, None, 1.0);
    let l = Arm::of(rig, pre, 1, Kind::Bench);
    let s = &mut Part { s, t, rate: 1.0, base: Some(rig.bone(&format!("{pre}foot"))), over: 0.0, limbs };
    // (it has a board by its upper edge)
    let top = |x: Affine3A| Vec3::from(x.translation) + V(0.0, 0.088, 0.012);
    let mut fist = FISTS[1];
    let k = one / 2.6;
    for (i, (b, from, to)) in boards.iter().enumerate() {
        let t = one * i as f32;
        let (a, z) = (top(*from), top(*to));
        w.turns(s, t, 0.4 * k, 17.0, -8.0);
        l.shuts(s, t, 0.3 * k, 14.0, Ease::Soft);
        l.follows(s, rig, t, 0.62 * k, 6, &|u| fist.lerp(a, Ease::Soft.at(u)) + Vec3::Y * 0.05 * (PI * u).sin());
        l.shuts(s, t + 0.62 * k, 0.12, 60.0, Ease::Snap);
        s.sound(t + 0.68 * k, "arm.mill.take", Spot::At(a), 0.3, 1.25);
        let high = |u: f32| Vec3::Y * 0.10 * (PI * u).sin();
        const N: usize = 7;
        let t1 = t + 0.76 * k;
        w.turns(s, t1, 0.6 * k, 4.0, -16.0);
        l.follows(s, rig, t1, 0.84 * k, N, &|u| a.lerp(z, Ease::Soft.at(u)) + high(u));
        let (_, q0, p0) = from.to_scale_rotation_translation();
        let (_, q1, p1) = to.to_scale_rotation_translation();
        for i in 1..=N { let u = i as f32 / N as f32; let e = Ease::Soft.at(u); s.rides(rig, *b, t1 + 0.84 * k * (i - 1) as f32 / N as f32, 0.84 * k / N as f32, Spot::At(p0.lerp(p1, e) + high(u)), q0.slerp(q1, e), Ease::Line, [0.0; 3]); }
        let t2 = t1 + 0.84 * k;
        s.sound(t2, "arm.mill.knock", Spot::At(p1), 0.35, 1.5);
        l.shuts(s, t2 + 0.02, 0.15, 20.0, Ease::Soft);
        let z = z + V(-0.02, 0.05, 0.03);
        l.goes(s, rig, t2 + 0.05, 0.2 * k, top(*to), z, Ease::Soft);
        fist = z;
        // ---- two knocks with the other
        let over = V(0.030, 0.0, 0.020) + top(*to) + V(0.0, 0.060, 0.0);
        w.a.shuts(s, t2 - 0.4 * k, 0.3 * k, 92.0, Ease::Soft);
        w.a.goes(s, rig, t2 - 0.35 * k, 0.45 * k, if i == 0 { FISTS[0] } else { FISTS[0].lerp(over, 0.5) }, over, Ease::Soft);
        for n in 0..2 { let u = t2 + (0.12 + 0.26 * n as f32) * k; w.a.goes(s, rig, u, 0.09 * k, over, over - Vec3::Y * 0.050, Ease::Hit); w.a.goes(s, rig, u + 0.10 * k, 0.15 * k, over - Vec3::Y * 0.050, over, Ease::Soft); s.sound(u + 0.08 * k, "arm.mill.knock", Spot::At(over), 0.45, 1.2 + 0.1 * n as f32); }
        w.a.goes(s, rig, t2 + 0.66 * k, 0.3 * k, over, FISTS[0].lerp(over, 0.5), Ease::Soft);
    }
    let t = one * boards.len() as f32 + 0.1;
    let last = boards.last().map_or(FISTS[0], |b| V(0.030, 0.0, 0.020) + top(b.2) + V(0.0, 0.060, 0.0));
    l.goes(s, rig, t, 0.6, fist, FISTS[1], Ease::Soft);
    l.shuts(s, t, 0.5, 46.0, Ease::Soft);
    w.a.goes(s, rig, t, 0.6, FISTS[0].lerp(last, 0.5), FISTS[0], Ease::Soft);
    w.a.shuts(s, t, 0.5, w.r[2], Ease::Soft);
    w.turns(s, t, 0.6, 0.0, 0.0);
    s.t + t + 0.6
}
/// Where something is laid before her on her bench, from its foot.
pub fn before_her() -> Vec3 {
    V(0.04, BOARD, EDGE + 0.080)
}
/// Where it lies on the ground when she has pushed it over the edge.
pub fn falls_to() -> Vec3 {
    V(0.170, 0.0, EDGE - 0.130)
}
/// And where she lays what she has done with, one beside the other.
pub fn aside_of_her(i: usize) -> Vec3 {
    V(0.500, BOARD, -0.250 + 0.105 * i as f32)
}
/// What a score has to have for itself before one of them does anything in it.
pub fn mine(s: &mut Score, rig: &Rig, of: Kind, pre: &str) {
    let own: &[&str] = match of { Kind::Door => &["lid.flap", "bell", "bolt", "rose", "lid"], Kind::Garden => &["round", "hood", "bell", "rope"], Kind::Bench => &["wood", "file", "jaw", "screw", "shade", "hand.1", "bent.1"], Kind::Shelf => &["needle", "cone", "knob", "lid"] };
    for b in own.iter().chain(&["hand.0", "bent.0"]) { s.mine(rig.bone(&format!("{pre}{b}"))); }
    let b = |x: &str| rig.bone(&format!("{pre}{x}"));
    for i in 0..if of == Kind::Bench { 2 } else { 1 } { for (d, v) in [Dof::X, Dof::Y, Dof::Z].into_iter().zip(rest(of, i).1) { s.set(b(&format!("bent.{i}")), d, v / 100.0); } }
    match of {
        Kind::Door => s.set(b("lid.flap"), Dof::RX, 9.0),
        Kind::Garden => s.set(b("hood"), Dof::RX, 3.0),
        Kind::Bench => { s.set(b("wood"), Dof::Size, GONE - 1.0); for (d, v) in [(Dof::X, FILE.x), (Dof::Y, FILE.y), (Dof::Z, FILE.z), (Dof::RY, -24.0)] { s.set(b("file"), d, v); } }
        Kind::Shelf => s.set(b("needle"), Dof::RZ, 20.0),
    }
}
/// Where the neck stands of such a one, on its foot: for whoever puts a head on it.
pub fn neck_of(of: Kind) -> Vec3 {
    neck(of).into()
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now, of: Kind) {
    alive(rig, p, n, 0);
    let b = |x: &str| rig.bone(x);
    let (c, sd) = (n.clock, n.seed as u64);
    let h = &n.heads[0];
    let on = h.awake();
    let up = if on { 1.0 } else { 0.0 };
    let (near, stare) = (since(n.clocks.near, 0.6, 1.6), since(n.clocks.stare, 0.5, 1.2));
    let night = soft((n.clocks.night - 0.45) * 5.0);
    let fear = if on { soft((h.fear - 0.45) * 4.0) } else { 0.0 };
    let glad = if on { soft((h.glad - 0.2) * 4.0) * (1.0 - fear) } else { 0.0 };
    // ---- the arm: it is bent as it hangs there; it breathes with her, and hangs down when nobody is in
    for i in 0..if of == Kind::Bench { 2 } else { 1 } {
        let (e, w, f) = { let r = rest(of, i).1; (r[0], r[1], r[2]) };
        let v = 1.0 - up;
        let s = sd ^ (30 + i as u64);
        let drum = if on { 9.0 * stir(c * 0.7 + i as f32 * 2.0, s) + 14.0 * fear } else { 0.0 };
        p.slide(b(&format!("bent.{i}")), V(e, w + 4.0 * stir(c * 0.4, s ^ 1) * up - 26.0 * v * if of == Kind::Garden { 0.0 } else { 1.0 }, f + drum - (f - 18.0) * v) / 100.0);
        let a = b(&format!("hand.{i}"));
        p.turn(a, Vec3::X, 1.3 * stir(c * 0.33, s ^ 2) * up);
        p.turn(a, Vec3::Z, 1.1 * stir(c * 0.27, s ^ 3) * up);
    }
    let l = 0;
    let seat = b("seat0");
    let looks = |p: &mut Pose, from: Vec3, most: [f32; 2], much: f32| if let Some(e) = n.eyes { let d = e - from; let (a, y) = ((-d.x).atan2((-d.z).max(0.15)).to_degrees(), (d.y / d.length().max(0.2)).asin().to_degrees()); if on { p.turn(seat, Vec3::Y, a.clamp(-most[0], most[0]) * near * much); p.turn(seat, Vec3::X, y.clamp(-most[1], most[1]) * 0.6 * near * much); } };
    match of {
        Kind::Door => {
            // the flap: a finger open by day; up for whoever she is glad of; and at night it is down, and one eye is at the hole
            let ajar = 10.0 * (1.0 - night) * up + 60.0 * glad * near + 5.0 * near - 6.0 * stare * (1.0 - glad) - 10.0 * fear + (1.0 - up) * 3.0;
            p.turn(b("lid.flap"), Vec3::X, (ajar + 1.2 * stir(c * 0.8, sd ^ 3) * up).max(0.0));
            looks(p, Vec3::from(neck(of)) + V(0.0, 0.14, 0.0), [18.0, 10.0], 1.0);
            p.lamp[l] = if on { 0.25 + 0.55 * night + 0.35 * near } else { 0.04 };
        }
        Kind::Garden => {
            // once round in a minute; and whoever comes near is looked at instead
            let r = b("round");
            let go = round_at(c, sd) * up + (1.0 - up) * 24.0;
            let to = n.eyes.map_or(go, |e| (-e.x).atan2(-e.z).to_degrees());
            let off = (to - go + 180.0).rem_euclid(360.0) - 180.0;
            p.turn(r, Vec3::Y, go + off * near * up);
            p.turn(b("hood"), Vec3::X, 3.0 + 13.0 * near * up + 1.5 * stir(c * 0.3, sd ^ 5));
            p.turn(b("bell"), Vec3::Z, 1.6 * (c * 1.7).sin() * stir(c * 0.11, sd ^ 6));
            p.lamp[l] = if on { 0.10 + 0.75 * night } else { 0.02 };
        }
        Kind::Bench => {
            // nothing lies in the vice; the file lies before her; and her hands go on, a little
            looks(p, Vec3::from(neck(of)) + V(0.0, 0.14, 0.0), [34.0, 20.0], 1.0);
            p.turn(seat, Vec3::X, -14.0 * (1.0 - near) * up);
            p.grow[b("wood") as usize] = Vec3::splat(GONE);
            let f = b("file");
            p.slide(f, FILE);
            p.turn(f, Vec3::Y, -24.0);
            p.lamp[l] = if on { 0.55 + 0.35 * night } else { 0.05 };
        }
        Kind::Shelf => {
            looks(p, Vec3::from(neck(of)) + V(0.0, 0.14, 0.0), [14.0, 8.0], 1.0);
            let k = (mix(sd ^ (c / 47.0) as u64) % 11) as f32;
            p.turn(b("needle"), Vec3::Z, -(-MARKS + 2.0 * MARKS * k / 10.0) + stir(c * 5.0, sd ^ 7) * 0.8);
            p.lamp[l] = if on { 0.65 + 0.15 * stir(c * 1.1, sd ^ 8) + 0.2 * near } else { 0.04 };
        }
    }
}

// ------------------------------------------------------------------------------------------------ what is asked of them

/// What the shared scores have to know of it: its first arm.
struct Has { a: Arm, of: Kind, flap: Option<Id>, seat: Id }
impl Limb for Has {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let r = rest(self.of, 0).1;
        let to = if life > 0.5 { r } else { [r[0], if self.of == Kind::Garden { 0.0 } else { -26.0 }, 18.0] };
        let at_once = t <= 0.0 && long <= 0.0;
        if at_once { for b in [self.a.bent, self.a.b] { s.mine(b); } }
        self.a.bends(&mut Part::alone(s), t, long.max(0.01), to, Ease::Soft);
        // (whoever wants to get at her has to lift the flap)
        if let Some(f) = self.flap { if at_once { s.mine(f); s.set(f, Dof::RX, if self.of == Kind::Door { 114.0 } else { 36.0 }); } }
        t + long
    }
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, i: usize) -> f32 {
        let r = rest(self.of, 0).1;
        let s = &mut Part::alone(s);
        match i % 3 {
            0 => { self.a.shuts(s, t, 0.12, 86.0, Ease::Snap); self.a.shuts(s, t + 0.3, 0.5, 20.0, Ease::Soft); }
            1 => { self.a.wrist(s, t, 0.12, r[1] + 34.0, Ease::Snap); self.a.wrist(s, t + 0.25, 0.4, r[1] - 12.0, Ease::Soft); }
            _ => for k in 0..3 { self.a.shuts(s, t + 0.16 * k as f32, 0.07, 60.0, Ease::Snap); self.a.shuts(s, t + 0.16 * k as f32 + 0.08, 0.07, 26.0, Ease::Soft); },
        }
        s.sound(t + 0.05, "arm.mill.finger", Spot::On(self.a.b, Vec3::NEG_Y * 0.25), 0.3, 1.1);
        t + 0.7
    }
    fn at(&self, _: &Rig) -> Spot {
        Spot::On(self.a.b, Vec3::NEG_Y * 0.30)
    }
    /// There is something over all of them: she is not let down from above, but comes in from before, and only just over the ring.
    fn fetches(&self, s: &mut Score, _: &Rig, j: &Job, t: f32) -> Option<f32> {
        let k = s.dice.range(0.90, 1.15);
        if awake(j) { s.sees(0, 0.0, Some(Spot::On(self.seat, Vec3::Y * 0.1))); }
        let e = s.perch(0, t + 0.03, 0.44 * k, Spot::On(self.seat, V(0.0, 0.052, -0.46)), Quat::IDENTITY, Ease::Soft);
        s.go(self.seat, Dof::Y, t + 0.2, 0.3, 0.012, Ease::Stalk);
        Some(s.perch(0, e, 0.42 * k, Spot::On(self.seat, V(0.0, 0.030, 0.0)), Quat::IDENTITY, Ease::Oil))
    }
    /// And the same way out again.
    fn gives(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> Option<f32> {
        let k = s.dice.range(0.90, 1.15);
        s.go(self.seat, Dof::RX, t, 0.12, 0.0, Ease::Soft);
        let e = s.perch(0, t, 0.40 * k, Spot::On(self.seat, V(0.0, 0.016, -0.46)), Quat::IDENTITY, Ease::Soft);
        let (hands, turn) = super::throat::in_hands(rig);
        Some(s.perch(0, e, 0.40 * k, hands, turn, Ease::Soft))
    }
    /// Whoever tears her out has the hood off her head as well.
    fn bereft(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> f32 {
        if self.of == Kind::Garden { if let Some(f) = self.flap { s.go(f, Dof::RX, t - 0.09, 0.10, 74.0, Ease::Out); s.go(f, Dof::RX, t + 0.10, 0.30, 58.0, Ease::Soft); s.go(f, Dof::RX, t + 0.9, 0.8, 5.0, Ease::Drop); } }
        self.lies(s, rig, 0.0, t, 0.35)
    }
}

/// What every one of them needs in a score: her, the arm, the lamp, how she goes about it.
struct Is<'a> { rig: &'a Rig, pre: String, a: Arm, how: Manner, on: bool, seat: Id, k: f32, r: [f32; 3], wood: Tried }
impl Is<'_> {
    fn id(&self, n: &str) -> Id { self.rig.bone(&format!("{}{n}", self.pre)) }
    fn says(&self, s: &mut Part, t: f32, about: &'static str) { if self.on { s.say(t, Voice::Head, about); } }
    /// She looks at whoever stands there.
    fn at_you(&self, s: &mut Part, t: f32) { if self.on { s.sees(0, t, Some(Spot::Of(user(self.rig), J::Face, Vec3::ZERO))); } }
    fn turns(&self, s: &mut Part, t: f32, long: f32, y: f32, x: f32) { s.go(self.seat, Dof::RY, t, long, y, Ease::Soft); s.go(self.seat, Dof::RX, t, long, x, Ease::Soft); }
    fn lamp(&self, s: &mut Part, t: f32, long: f32, v: f32) { s.lamp(0, t, long, v); }
    /// The arm as it hangs by itself.
    fn rests(&self, s: &mut Part, t: f32, long: f32) { self.a.bends(s, t, long, self.r, Ease::Soft); }
}

fn score(rig: &Rig, spec: &Spec, j: &Job, of: Kind) -> Score {
    let mut s = Score::new(rig, j.seed);
    let make = match of { Kind::Door => &DOORWARD, Kind::Garden => &NIGHTWATCH, Kind::Bench => &JOURNEYMAN, Kind::Shelf => &WIRELESS };
    let id = make.options.get(j.option as usize).map_or("", |o| o.id);
    // (there are walls beside her: whoever tears her out stands before it, and pulls nearly straight)
    let aside = if of == Kind::Shelf { 0.0 } else { j.at.z.abs() * 0.25 };
    let at = if id == "torn" { V(j.at.x.clamp(-aside, aside), j.at.y, j.at.z.min(-0.5)) } else { j.at };
    let j = &Job { place: 0, at, ..*j };
    let a = Arm::of(rig, "", 0, of);
    if shared(&mut s, rig, spec, j, &Has { a, of, flap: rig.has("lid.flap").or_else(|| rig.has("hood")), seat: rig.bone("seat0") }) { return s.done(); }
    let m = mind(j);
    let k = s.dice.range(0.86, 1.16);
    let w = Is { rig, pre: String::new(), a, how: Manner::of(&m), on: awake(j), seat: rig.bone("seat0"), k, r: rest(of, 0).1, wood: plain(rig, "") };
    s.mine_lamp(0);
    s.lamp(0, 0.0, 0.01, if w.on { 0.5 } else { 0.05 });
    for b in [a.b, a.bent] { s.mine(b); }
    // (some are slow, and some are quick; only whoever is held is held for as long as was said)
    let rate = if id == "holds" { 1.0 } else { s.dice.range(0.90, 1.14) };
    // (and nobody is always as quick to answer)
    let late = if id == "holds" { 0.0 } else { s.dice.range(0.0, 0.30) };
    a.bends(&mut Part::alone(&mut s), 0.0, 0.01, w.r, Ease::Line);
    let mut q = Part { t: late, rate, ..Part::alone(&mut s) };
    match of { Kind::Door => at_the_door(&mut q, &w, j, id), Kind::Garden => in_the_garden(&mut q, &w, j, id), Kind::Bench => at_the_bench(&mut q, &w, j, id), Kind::Shelf => on_the_shelf(&mut q, &w, j, id) }
    s.done()
}

// ---- beside the door

fn flap(s: &mut Part, w: &Is, t: f32, long: f32, open: f32, e: Ease) -> f32 {
    let f = w.id("lid.flap");
    if open < 1.0 { s.sound(t + long, "arm.mill.flapdown", Spot::On(f, V(0.0, -0.3, 0.0)), 0.35, 1.3); } else { s.sound(t, "arm.mill.joint", Spot::On(f, Vec3::ZERO), 0.25, 1.4); }
    s.go(f, Dof::RX, t, long, open, e)
}
/// It has rung: the bell on its spring; up goes the flap; and there she is.
fn rung(s: &mut Part, w: &Is, open: f32, lamp: f32) -> f32 {
    let b = w.id("bell");
    s.mine(b);
    s.mine(w.id("lid.flap"));
    s.set(w.id("lid.flap"), Dof::RX, 10.0);
    s.sound(0.0, "arm.mill.desk_bell", Spot::On(b, Vec3::ZERO), 0.35, 1.2);
    for i in 0..5 { s.go(b, Dof::RZ, 0.09 * i as f32, 0.09, if i == 4 { 0.0 } else { 16.0 * if i % 2 == 0 { 1.0 } else { -0.8 } * (1.0 - 0.2 * i as f32) }, Ease::Soft); }
    let t = 0.18 + w.how.waits * s.dice().range(0.6, 1.0);
    let e = flap(s, w, t, 0.42 * w.k / w.how.pace, open * w.how.far.max(0.8), if w.how.tells() { Ease::Stalk } else { Ease::Snap });
    w.lamp(s, t + 0.1, 0.2, lamp);
    w.at_you(s, t + 0.1);
    let y = s.dice().range(-7.0, 7.0);
    w.turns(s, t + 0.15, 0.4, y, 3.0);
    e
}
fn at_the_door(s: &mut Part, w: &Is, j: &Job, id: &str) {
    let (a, k) = (&w.a, w.k);
    let shut = |s: &mut Part, w: &Is, t: f32| { let e = flap(s, w, t, 0.40, 10.0, Ease::Soft); w.turns(s, t, 0.4, 0.0, 0.0); w.lamp(s, t + 0.2, 0.3, 0.5); w.rests(s, t, 0.5); s.end(e + 0.3); };
    match id {
        "answer" | "friend" => {
            let friend = id == "friend";
            let e = rung(s, w, if friend { 116.0 } else { 104.0 }, if friend { 0.3 } else { 1.1 });
            // ---- she knows it, or she listens over her shoulder; and holds out a hand
            if !friend { w.turns(s, e + 0.25, 0.35, 24.0, -4.0); w.turns(s, e + 1.0 * k, 0.35, 0.0, 3.0); }
            let t = e + if friend { 0.15 } else { 1.25 * k };
            a.bends(s, t, 0.4, [0.0, 0.0, 8.0], Ease::Soft);
            s.deed(t + 0.1, Deed::Serve(0));
            if !w.how.omits() { w.says(s, t + 0.15, if friend { "friend" } else { "answer" }); }
            // (one shakes it: that is how one is let in)
            let h = t + 0.75;
            a.shuts(s, h, 0.18, 62.0, Ease::Snap);
            s.sound(h + 0.1, "arm.mill.glove", Spot::On(a.b, V(0.0, -0.27, 0.0)), 0.35, 0.9);
            for i in 0..if friend { 3 } else { 2 } { a.wrist(s, h + 0.2 + 0.30 * i as f32, 0.15, 17.0, Ease::Soft); a.wrist(s, h + 0.35 + 0.30 * i as f32, 0.15, -8.0, Ease::Soft); }
            let e = draws(s, w, h + 0.95);
            shut(s, w, e + 0.6 * k);
        }
        "nobody" => {
            let e = rung(s, w, 62.0, 0.8);
            w.turns(s, e + 0.2, 0.4, 32.0, -6.0);
            for i in 0..4 { a.shuts(s, e + 0.5 + 0.22 * i as f32, 0.08, 52.0, Ease::Snap); a.shuts(s, e + 0.6 + 0.22 * i as f32, 0.10, 26.0, Ease::Soft); s.sound(e + 0.56 + 0.22 * i as f32, "arm.mill.finger", Spot::On(a.b, V(0.0, -0.3, 0.0)), 0.25, 1.0); }
            let t = e + s.dice().range(1.7, 2.6) * k;
            w.turns(s, t, 0.4, 0.0, 2.0);
            w.at_you(s, t + 0.1);
            s.deed(t + 0.3, Deed::Serve(0));
            if !w.how.omits() { w.says(s, t + 0.4, "nobody"); }
            shut(s, w, t + 1.6 * k);
        }
        "refuse" => {
            let e = rung(s, w, 88.0, 1.2);
            let t = e + 0.55 * k;
            a.shuts(s, t - 0.1, 0.14, 92.0, Ease::Hit);
            let e = flap(s, w, t, 0.13, 0.0, Ease::Hit);
            s.sound(e, "arm.mill.head.bar", Spot::On(w.id("lid.flap"), Vec3::ZERO), 0.5, 0.8);
            s.cue(e, What::Jolt(0.02));
            s.deed(e + 0.1, Deed::Serve(0));
            w.says(s, e + 0.25, "refuse");
            // (it does not stay quite shut)
            flap(s, w, e + 1.3 * k, 0.5, 8.0, Ease::Stalk);
            shut(s, w, e + 2.6 * k);
        }
        "lie" => {
            let e = rung(s, w, 58.0, 0.7);
            // ---- her eyes go to the stairs; two fingers tap; and the lamp blinks
            let t = e + 0.7 * k;
            if w.on { s.sees(0, t - 0.4, Some(Spot::At(V(0.5, 0.6, 1.6)))); }
            w.at_you(s, t + 0.35);
            for i in 0..2 { a.shuts(s, t + 0.24 * i as f32, 0.07, 58.0, Ease::Snap); a.shuts(s, t + 0.10 + 0.24 * i as f32, 0.10, 30.0, Ease::Soft); }
            w.lamp(s, t + 0.9, 0.04, 0.25);
            w.lamp(s, t + 0.96, 0.06, 0.7);
            s.deed(t + 0.5, Deed::Serve(0));
            w.says(s, t + 0.55, "lie");
            shut(s, w, t + 2.4 * k);
        }
        "night" => {
            let e = rung(s, w, 17.0, 0.25);
            w.turns(s, e, 0.6, 9.0, 5.0);
            if w.on { s.lid(0, 1, e, 0.2, Some(0.1)); s.lid(0, 1, e + 3.0, 0.3, None); }
            s.deed(e + 0.5, Deed::Serve(0));
            w.says(s, e + 0.6, "night");
            a.shuts(s, e, 0.3, 80.0, Ease::Soft);
            shut(s, w, e + 3.0 * k);
        }
        "bolt" => { let e = draws(s, w, 0.25); w.says(s, 0.9, "bolt"); s.end((e + 0.2).max(2.4)); w.rests(s, e, 0.4); }
        "holds" => {
            // ---- it has shut before anybody has seen it move
            let f = w.id("lid.flap");
            s.mine(f);
            s.set(f, Dof::RX, 8.0);
            a.shuts(s, 0.10, 0.07, 96.0, Ease::Hit);
            s.sound(0.16, "arm.mill.head.jaw", Spot::On(a.b, V(0.0, -0.28, 0.0)), 0.8, 1.1);
            s.deed(0.2, Deed::Serve(0));
            s.cue(0.2, What::Dread(0.6));
            flap(s, w, 0.45, 0.16, 114.0, Ease::Hit);
            w.lamp(s, 0.45, 0.06, 1.7);
            w.at_you(s, 0.4);
            w.says(s, 0.7, "holds");
            // (whoever it is pulls; and it gives by a hand's breadth, and takes that back)
            let mut t = 1.3;
            let long = if j.much > 1.0 { j.much } else { 7.0 };
            while t < long { let d = s.dice().range(0.030, 0.060); s.go(a.b, Dof::Z, t, 0.13, -d, Ease::Out); s.go(a.b, Dof::Z, t + 0.15, 0.30, 0.0, Ease::Snap); let v = s.dice().range(-14.0, 14.0); a.wrist(s, t, 0.13, v, Ease::Out); s.sound(t + 0.1, "arm.mill.strain", Spot::On(a.b, V(0.0, -0.2, 0.0)), 0.35, 1.3); t += s.dice().range(0.55, 1.15); }
            for i in 0..3 { s.sound(1.0 + 1.9 * i as f32, "arm.mill.desk_bell", Spot::On(w.id("bell"), Vec3::ZERO), 0.6, 1.2); }
            w.says(s, 4.2, "calls");
            a.shuts(s, long + 0.9, 0.2, 14.0, Ease::Snap);
            shut(s, w, long + 1.1);
        }
        _ => {
            // (it rings somewhere behind; and the flap stirs in the draught)
            let f = w.id("lid.flap");
            s.mine(f);
            s.set(f, Dof::RX, 3.0);
            for i in 0..3 { s.sound(0.1 + 0.7 * i as f32, "arm.mill.desk_bell", Spot::At(V(0.6, 0.5, 2.6)), 0.18, 0.8); }
            s.go(f, Dof::RX, 0.8, 0.5, 9.0, Ease::Soft);
            s.go(f, Dof::RX, 1.4, 0.7, 2.0, Ease::Soft);
            s.deed(1.5, Deed::Serve(0));
            s.end(3.0);
        }
    }
}
/// The hand turns in its rose; and the bolt goes back.
fn draws(s: &mut Part, w: &Is, t: f32) -> f32 {
    let (a, b) = (&w.a, w.id("bolt"));
    s.mine(b);
    a.shuts(s, t, 0.25, 74.0, Ease::Soft);
    s.go(a.b, Dof::RY, t + 0.20, 0.45, 72.0, Ease::Oil);
    s.go(w.id("rose"), Dof::RZ, t + 0.20, 0.45, -72.0, Ease::Oil);
    s.sound(t + 0.25, "arm.mill.keyturn", Spot::On(a.b, V(0.0, -0.1, 0.0)), 0.5, 1.1);
    let e = s.go(b, Dof::X, t + 0.55, 0.22, 0.085, Ease::Snap);
    s.sound(e, "arm.mill.unlatch", Spot::On(b, Vec3::ZERO), 0.7, 0.8);
    s.go(a.b, Dof::RY, e + 0.45, 0.6, 0.0, Ease::Soft);
    s.go(w.id("rose"), Dof::RZ, e + 0.45, 0.6, 0.0, Ease::Soft);
    let q = s.go(b, Dof::X, e + 1.0, 0.3, 0.0, Ease::Snap);
    s.sound(q, "arm.mill.latch", Spot::On(b, Vec3::ZERO), 0.4, 0.9);
    q
}

// ---- in the garden

fn in_the_garden(s: &mut Part, w: &Is, j: &Job, id: &str) {
    let (r, hood, bell, rope) = (w.id("round"), w.id("hood"), w.id("bell"), w.id("rope"));
    for b in [hood, bell, rope] { s.mine(b); }
    s.set(hood, Dof::RX, 3.0);
    // ---- from which side it is: she stops there. (Where she is on her round nobody can say beforehand: she is taken over from it)
    let to = match j.kind { 1 => 78.0, 2 => -78.0, 3 => 180.0, _ => s.dice().range(-150.0, 150.0) };
    s.over_from(r, 0.0, 0.45);
    s.set(r, Dof::RY, to);
    // one pull: the fist down by a hand's breadth and a half, the rope with it, and the bell
    let pull = |s: &mut Part, t: f32, deep: f32, hard: f32| {
        let (up, down) = (ROPE, ROPE - Vec3::Y * deep);
        w.a.goes(s, w.rig, t, 0.16, up, down, Ease::Hit);
        w.a.goes(s, w.rig, t + 0.20, 0.30, down, up, Ease::Soft);
        s.go(rope, Dof::Y, t, 0.16, -deep, Ease::Hit);
        s.go(rope, Dof::Y, t + 0.20, 0.30, 0.0, Ease::Soft);
        s.sound(t + 0.14, "arm.mill.bell_one", Spot::On(bell, Vec3::ZERO), hard, 1.25);
        let mut q = t + 0.10;
        for (deg, long) in [(34.0f32, 0.12f32), (-28.0, 0.20), (18.0, 0.18)] { q = s.go(bell, Dof::RZ, q, long, deg * hard, Ease::Soft); }
    };
    match id {
        "sees" => {
            s.go(hood, Dof::RX, 0.35, 0.35, 34.0, Ease::Snap);
            s.sound(0.35, "arm.mill.joint", Spot::On(hood, Vec3::ZERO), 0.35, 1.2);
            w.lamp(s, 0.35, 0.25, 0.05);
            let a = s.dice().range(-6.0, 6.0);
            w.turns(s, 0.4, 0.5, a, 7.0);
            w.a.shuts(s, 0.6, 0.2, 98.0, Ease::Snap);
            w.says(s, 1.0, "sees");
            s.deed(1.2, Deed::Serve(0));
            s.cue(0.5, What::Dread(0.3));
            s.end(3.0);
        }
        "rings" => {
            s.go(hood, Dof::RX, 0.0, 0.2, 38.0, Ease::Snap);
            let mut t = 0.30;
            for i in 0..5 { let last = i == 4; pull(s, t, if last { 0.205 } else { 0.115 + 0.012 * i as f32 }, if last { 1.0 } else { 0.72 }); if i == 1 { w.says(s, t + 0.4, "rings"); s.deed(t + 0.3, Deed::Serve(0)); } t += if last { 0.6 } else { s.dice().range(0.68, 0.84) }; }
            // (after the last the hand does not find the rope at once)
            w.a.shuts(s, t - 0.25, 0.15, 30.0, Ease::Snap);
            w.a.shuts(s, t + 0.30, 0.3, 84.0, Ease::Soft);
            w.says(s, t + 0.5, "rang");
            s.go(hood, Dof::RX, t + 1.2, 0.5, 3.0, Ease::Soft);
            s.end((t + 1.9).max(6.0));
        }
        "still" => {
            s.go(hood, Dof::RX, 0.2, 0.5, 20.0, Ease::Soft);
            w.turns(s, 0.4, 0.9, 16.0, -5.0);
            s.go(w.seat, Dof::RZ, 0.4, 0.9, 11.0, Ease::Soft);
            for i in 0..4 { s.sound(0.9 + 0.75 * i as f32, "arm.mill.bell_one", Spot::At(V(26.0, 1.4, -30.0)), 0.16, 1.2); }
            w.a.shuts(s, 0.6, 0.8, 58.0, Ease::Soft);
            w.says(s, 2.0, "still");
            s.deed(1.0, Deed::Serve(0));
            w.turns(s, 3.2, 0.6, 0.0, 0.0);
            s.go(w.seat, Dof::RZ, 3.2, 0.6, 0.0, Ease::Soft);
            s.go(hood, Dof::RX, 3.2, 0.6, 3.0, Ease::Soft);
            s.end(4.2);
        }
        _ => {
            // ---- it gets light; she has not noticed, or does not believe it
            w.lamp(s, 0.6, 2.6, 0.05);
            s.go(hood, Dof::RX, 0.8, 1.8, 30.0, Ease::Stalk);
            w.turns(s, 0.8, 1.8, 0.0, 9.0);
            w.says(s, 2.2, "dawn");
            s.deed(1.0, Deed::Serve(0));
            s.go(r, Dof::RY, 3.2, 1.6, to + 24.0, Ease::Oil);
            w.a.shuts(s, 1.6, 1.2, 40.0, Ease::Soft);
            s.go(hood, Dof::RX, 4.0, 0.8, 3.0, Ease::Soft);
            s.end(5.2);
        }
    }
}

// ---- at the bench

fn at_the_bench(s: &mut Part, w: &Is, _: &Job, id: &str) {
    let l = Arm::of(w.rig, &w.pre, 1, Kind::Bench);
    let r2 = rest(Kind::Bench, 1).1;
    for b in [l.b, l.bent, w.wood.b, w.id("file"), w.id("jaw"), w.id("screw")] { s.mine(b); }
    l.bends(s, 0.0, 0.01, r2, Ease::Line);
    let (wood, file) = (w.wood.b, w.id("file"));
    let lies = FISTS[0] + FILE;
    s.rides(w.rig, file, 0.0, 0.0, Spot::At(lies), Quat::from_rotation_y(-24f32.to_radians()), Ease::Line, [0.0; 3]);
    let before = V(0.04, BOARD + w.wood.high, EDGE + 0.080);
    let there = |s: &mut Part, at: Vec3, turn: f32| { s.rides(w.rig, wood, 0.0, 0.0, Spot::At(at), Quat::from_rotation_y(turn), Ease::Line, [0.0; 3]); };
    // how a piece of wood is in a fist: the fist has it by the one end
    let held = |fist: Vec3, turn: f32, tip: f32| (fist + Quat::from_rotation_y(turn) * V(0.045, 0.012, 0.0), Quat::from_rotation_y(turn) * Quat::from_rotation_x(tip));
    match id {
        "takes" => {
            there(s, before, 0.3);
            w.turns(s, 0.05, 0.4, 0.0, -18.0);
            let to = before + V(-0.040, 0.004, 0.012);
            w.a.shuts(s, 0.2, 0.4, 16.0, Ease::Soft);
            w.a.goes(s, w.rig, 0.35, 0.65, FISTS[0], to, Ease::Soft);
            w.a.shuts(s, 1.05, 0.18, 62.0, Ease::Snap);
            s.sound(1.15, "arm.mill.take", Spot::At(to), 0.35, 1.2);
            s.deed(1.2, Deed::Serve(0));
            let up = V(0.060, BOARD + 0.140, -0.150);
            for i in 1..=5 { let u = i as f32 / 5.0; let (p, q) = held(to.lerp(up, Ease::Soft.at(u)), 0.3 + 0.5 * u, 0.6 * u); s.rides(w.rig, wood, 1.25 + 0.14 * (i - 1) as f32, 0.14, Spot::At(p), q, Ease::Line, [0.0; 3]); }
            w.a.goes(s, w.rig, 1.25, 0.70, to, up, Ease::Soft);
            w.says(s, 1.9, "takes");
            let (p, q) = held(FISTS[0] + V(0.0, 0.01, 0.0), 0.2, 0.0);
            s.rides(w.rig, wood, 2.7, 0.7, Spot::At(p), q, Ease::Soft, [0.0; 3]);
            w.a.goes(s, w.rig, 2.7, 0.7, up, FISTS[0], Ease::Soft);
            w.turns(s, 3.0, 0.5, 0.0, 0.0);
            s.shown(wood, 3.85, 0.08, false);
            s.end(4.0);
        }
        "turns" => {
            let at = |u: f32| V(0.070, BOARD + 0.215, -0.165) + V(0.02 * (u * TAU).sin(), 0.012 * (u * TAU * 2.0).sin(), 0.0);
            let (p, q) = held(at(0.0), 0.4, 0.2);
            s.rides(w.rig, wood, 0.0, 0.0, Spot::At(p), q, Ease::Line, [0.0; 3]);
            w.a.goes(s, w.rig, 0.0, 0.30, FISTS[0], at(0.0), Ease::Soft);
            w.a.shuts(s, 0.0, 0.05, 62.0, Ease::Line);
            w.turns(s, 0.1, 0.4, -4.0, 6.0);
            for i in 1..=8 { let u = i as f32 / 8.0; let (p, q) = held(at(u), 0.4 + 1.5 * (u * PI).sin(), 0.2 + 2.6 * u * (1.0 - u) * 2.0); s.rides(w.rig, wood, 0.3 + 0.26 * (i - 1) as f32, 0.26, Spot::At(p), q, Ease::Line, [0.0; 3]); w.a.wrist(s, 0.3 + 0.26 * (i - 1) as f32, 0.26, 22.0 * (u * TAU).sin(), Ease::Line); }
            w.a.goes(s, w.rig, 0.35, 2.0, at(0.0), at(1.0), Ease::Line);
            w.says(s, 1.2, "turns");
            s.deed(1.4, Deed::Serve(0));
            w.turns(s, 2.4, 0.5, 0.0, 0.0);
            s.shown(wood, 2.85, 0.08, false);
            w.a.goes(s, w.rig, 2.45, 0.5, at(1.0), FISTS[0], Ease::Soft);
            s.end(3.0);
        }
        // (what is only tried there: whoever has laid it before her takes it away again)
        "weighs" => {
            w.turns(s, 0.05, 0.4, 0.0, -18.0);
            let has = V(-0.040, 0.004, 0.012);
            let (from, to) = (before + has, w.wood.to + has);
            w.a.shuts(s, 0.1, 0.3, 16.0, Ease::Soft);
            w.a.goes(s, w.rig, 0.15, 0.50, FISTS[0], from, Ease::Soft);
            w.a.shuts(s, 0.68, 0.15, 62.0, Ease::Snap);
            s.sound(0.75, "arm.mill.take", Spot::At(from), 0.3, 1.3);
            // (up to the light, turned over there, and laid down: where it lay, or on her other side)
            let up = V(0.070, BOARD + 0.215, -0.200);
            let how = |u: f32| (Quat::from_rotation_y(1.2 * (u * PI).sin()) * Quat::from_rotation_x(1.1 * (u * TAU).sin()) * w.wood.turn, if u < 0.5 { from.lerp(up, Ease::Soft.at((u * 3.0).min(1.0))) } else { up.lerp(to, Ease::Soft.at((u * 3.0 - 2.0).max(0.0))) });
            const N: usize = 14;
            for i in 1..=N { let (q, p) = how(i as f32 / N as f32); s.rides(w.rig, wood, 0.80 + 1.55 * (i - 1) as f32 / N as f32, 1.55 / N as f32, Spot::At(p - has), q, Ease::Line, [0.0; 3]); }
            w.a.follows(s, w.rig, 0.80, 1.55, N, &|u| how(u).1);
            w.turns(s, 1.05, 0.5, -4.0, 6.0);
            w.turns(s, 2.05, 0.4, if to.x > 0.3 { -22.0 } else { 0.0 }, -14.0);
            s.sound(2.36, "arm.mill.set", Spot::At(to), 0.3, 1.3);
            w.a.shuts(s, 2.40, 0.15, 14.0, Ease::Soft);
            w.a.goes(s, w.rig, 2.50, 0.50, to, FISTS[0], Ease::Soft);
            w.a.shuts(s, 2.75, 0.3, w.r[2], Ease::Soft);
            w.turns(s, 2.70, 0.4, 0.0, 0.0);
            s.end(3.1);
        }
        "pushes" => {
            // (over the edge it goes at 1.30 to a hair)
            w.turns(s, 0.0, 0.3, 5.0, -16.0);
            let a = before + V(-0.010, 0.006, 0.090);
            w.a.goes(s, w.rig, 0.15, 0.45, FISTS[0], a, Ease::Soft);
            w.a.shuts(s, 0.2, 0.3, 24.0, Ease::Soft);
            let b = a + V(0.0, 0.0, -0.105);
            w.a.goes(s, w.rig, 0.75, 0.55, a, b, Ease::Oil);
            s.rides(w.rig, wood, 0.80, 0.50, Spot::At(before + V(0.0, 0.0, -0.090)), Quat::from_rotation_y(0.2) * w.wood.turn, Ease::Oil, [0.0; 3]);
            s.hum(0.80, 0.5, "arm.on.mill.brush", Spot::At(before), 0.25, 1.0);
            s.rides(w.rig, wood, 1.30, 0.40, Spot::At(falls_to() + Vec3::Y * w.wood.high), Quat::from_rotation_y(0.6) * w.wood.turn, Ease::Drop, [0.0; 3]);
            w.a.goes(s, w.rig, 1.75, 0.6, b, FISTS[0], Ease::Soft);
            w.a.shuts(s, 1.9, 0.4, w.r[2], Ease::Soft);
            w.turns(s, 2.6, 0.5, 0.0, 0.0);
            s.end(3.0);
        }
        "leaves it" => {
            // ---- both her hands are drawn back from it, a hand's breadth, and shut
            w.turns(s, 0.0, 0.5, 0.0, -14.0);
            for (a, f, d) in [(&w.a, FISTS[0], 0.035f32), (&l, FISTS[1], -0.035)] { a.goes(s, w.rig, 0.3, 0.6, f, f + V(d, 0.0, 0.055), Ease::Soft); a.shuts(s, 0.3, 0.6, 88.0, Ease::Soft); a.goes(s, w.rig, 2.4, 0.6, f + V(d, 0.0, 0.055), f, Ease::Soft); a.shuts(s, 2.4, 0.5, 46.0, Ease::Soft); }
            w.turns(s, 2.4, 0.5, 0.0, 0.0);
            s.end(3.1);
        }
        "refuses" => {
            // ---- two fingers against it, and over the edge
            there(s, before + V(0.0, 0.0, 0.020), 0.2);
            w.turns(s, 0.0, 0.3, 5.0, -16.0);
            let a = before + V(-0.010, 0.006, 0.090);
            w.a.goes(s, w.rig, 0.15, 0.45, FISTS[0], a, Ease::Soft);
            w.a.shuts(s, 0.2, 0.3, 24.0, Ease::Soft);
            let b = a + V(0.0, 0.0, -0.105);
            w.a.goes(s, w.rig, 0.75, 0.55, a, b, Ease::Oil);
            s.rides(w.rig, wood, 0.80, 0.50, Spot::At(before + V(0.0, 0.0, -0.075)), Quat::from_rotation_y(0.5), Ease::Oil, [0.0; 3]);
            s.hum(0.80, 0.5, "arm.on.mill.brush", Spot::At(before), 0.25, 1.0);
            s.rides(w.rig, wood, 1.30, 0.42, Spot::At(V(before.x, 0.045, EDGE - 0.10)), Quat::from_rotation_x(-1.9) * Quat::from_rotation_y(0.5), Ease::Drop, [0.0; 3]);
            s.sound(1.72, "arm.mill.knock", Spot::At(V(before.x, 0.02, EDGE - 0.10)), 0.6, 1.3);
            w.says(s, 1.0, "refuses");
            s.deed(1.35, Deed::Serve(0));
            w.a.goes(s, w.rig, 1.75, 0.6, b, FISTS[0], Ease::Soft);
            w.turns(s, 1.8, 0.4, 0.0, 0.0);
            s.shown(wood, 2.8, 0.1, false);
            s.end(3.0);
        }
        _ => {
            // ---- alone: it is in the vice; the left hand has the bar, the right the file; twelve strokes, and she blows the dust off
            s.rides(w.rig, wood, 0.0, 0.0, Spot::At(VICE + V(0.0, 0.020, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            let (jaw, screw) = (w.id("jaw"), w.id("screw"));
            let bar = V(VICE.x - 0.105, VICE.y - 0.030, VICE.z - 0.158);
            w.turns(s, 0.0, 0.5, -7.0, -10.0);
            l.goes(s, w.rig, 0.1, 0.6, FISTS[1], bar, Ease::Soft);
            for i in 0..2 { s.go(screw, Dof::RZ, 0.75 + 0.42 * i as f32, 0.30, 90.0 * (i + 1) as f32, Ease::Oil); s.sound(0.78 + 0.42 * i as f32, "arm.mill.ratchet", Spot::On(screw, Vec3::ZERO), 0.35, 1.0); l.goes(s, w.rig, 0.75 + 0.42 * i as f32, 0.21, bar, bar - V(0.0, 0.05, 0.0), Ease::Soft); l.goes(s, w.rig, 0.96 + 0.42 * i as f32, 0.21, bar - V(0.0, 0.05, 0.0), bar, Ease::Soft); }
            s.go(jaw, Dof::Z, 0.75, 0.8, 0.006, Ease::Soft);
            // the file: it is taken up, and goes to and fro
            let from = lies + V(0.0, 0.0, 0.035);
            w.a.goes(s, w.rig, 0.15, 0.55, FISTS[0], from, Ease::Soft);
            w.a.shuts(s, 0.70, 0.15, 84.0, Ease::Snap);
            let work = |z: f32| VICE + V(-0.075, 0.047, z);
            let file_at = |fist: Vec3| (fist, Quat::from_rotation_y(-0.12));
            let near = work(0.108);
            for i in 1..=5 { let p = from.lerp(near, Ease::Soft.at(i as f32 / 5.0)); let (p, q) = file_at(p); s.rides(w.rig, file, 0.90 + 0.12 * (i - 1) as f32, 0.12, Spot::At(p), q, Ease::Line, [0.0; 3]); }
            w.a.goes(s, w.rig, 0.90, 0.60, from, near, Ease::Soft);
            let mut t = 1.75;
            let n = s.dice().int(9, 12);
            for i in 0..n {
                let far = work(s.dice().range(-0.060, -0.030));
                let long = s.dice().range(0.24, 0.30);
                w.a.goes(s, w.rig, t, long, near, far, Ease::Soft);
                s.rides(w.rig, file, t, long, Spot::At(far), Quat::from_rotation_y(-0.12), Ease::Soft, [0.0; 3]);
                s.sound(t, "arm.mill.stroke", Spot::At(VICE), 0.35, 1.5 + 0.08 * (i % 3) as f32);
                w.a.goes(s, w.rig, t + long, 0.24, far, near, Ease::Soft);
                s.rides(w.rig, file, t + long, 0.24, Spot::At(near), Quat::from_rotation_y(-0.12), Ease::Soft, [0.0, 0.008, 0.0]);
                t += long + 0.26;
                if i == n / 2 { w.says(s, t, "keeps"); }
            }
            // (a breath; and she looks at it, and it is not good enough)
            w.turns(s, t, 0.4, -9.0, -24.0);
            if w.on { s.lips(0, t + 0.3, 0.2, Some(0.35)); s.lips(0, t + 1.0, 0.3, None); }
            s.sound(t + 0.45, "arm.mill.breath", Spot::On(w.seat, V(0.0, 0.1, -0.15)), 0.35, 1.5);
            s.fx(t + 0.5, 0.5, crate::score::Fx::Dust, Spot::At(VICE + V(0.0, 0.03, 0.0)), [0.2, 0.3, 0.9], 0.25);
            s.deed(t + 0.6, Deed::Serve(0));
            let t = t + 1.4;
            for i in 1..=5 { let p = near.lerp(from, Ease::Soft.at(i as f32 / 5.0)); s.rides(w.rig, file, t + 0.13 * (i - 1) as f32, 0.13, Spot::At(p - V(0.0, 0.0, 0.035 * i as f32 / 5.0)), Quat::from_rotation_y(-0.12 + (-24f32.to_radians() + 0.12) * i as f32 / 5.0), Ease::Line, [0.0; 3]); }
            w.a.goes(s, w.rig, t, 0.65, near, from, Ease::Soft);
            w.a.shuts(s, t + 0.62, 0.2, 30.0, Ease::Soft);
            w.a.goes(s, w.rig, t + 0.8, 0.5, from, FISTS[0], Ease::Soft);
            l.goes(s, w.rig, t, 0.7, bar, FISTS[1], Ease::Soft);
            w.a.shuts(s, t + 1.0, 0.3, w.r[2], Ease::Soft);
            w.turns(s, t, 0.7, 0.0, 0.0);
            s.shown(wood, t + 1.3, 0.1, false);
            s.go(jaw, Dof::Z, t, 0.4, 0.0, Ease::Soft);
            s.end((t + 1.5).max(12.0));
        }
    }
}

// ---- on the shelf

fn on_the_shelf(s: &mut Part, w: &Is, j: &Job, id: &str) {
    let (needle, cone, knob) = (w.id("needle"), w.id("cone"), w.id("knob"));
    for b in [cone, knob] { s.mine(b); }
    s.over_from(needle, 0.0, 0.5);
    let mark = |i: i32| -(-MARKS + 2.0 * MARKS * i as f32 / 10.0);
    // (what moves behind the cloth while she speaks)
    let speaks = |s: &mut Part, t: f32, long: f32, much: f32| { let mut q = t; while q < t + long { let a = s.dice().range(0.0010, 0.0030) * much; let l = s.dice().range(0.05, 0.11); s.go(cone, Dof::Z, q, l, -a, Ease::Soft); q = s.go(cone, Dof::Z, q + l, l, 0.0, Ease::Soft); } };
    match id {
        "news" => {
            s.set(needle, Dof::RZ, mark(5));
            w.lamp(s, 0.0, 0.5, 1.15);
            s.sound(0.0, "arm.mill.switch", Spot::On(knob, Vec3::ZERO), 0.3, 1.2);
            w.turns(s, 0.1, 0.6, 0.0, 3.0);
            w.at_you(s, 0.4);
            s.deed(0.6, Deed::Serve(0));
            for (i, (t, about)) in [(0.8f32, "news"), (4.6, "and also"), (8.6, "and also")].into_iter().enumerate() {
                w.says(s, t, about);
                speaks(s, t, 3.2, 1.0);
                // (line by line: her head goes along what she reads, and back to the beginning of the next)
                for l in 0..3 { let q = t + 1.05 * l as f32; s.go(w.seat, Dof::RY, q, 0.85, -7.0, Ease::Line); s.go(w.seat, Dof::RY, q + 0.85, 0.18, 7.0, Ease::Soft); s.go(w.seat, Dof::RX, q + 0.85, 0.18, 3.0 - 2.4 * (l + 1) as f32, Ease::Soft); }
                s.go(w.seat, Dof::RX, t + 3.25, 0.4, 3.0, Ease::Soft);
                if i == 1 { w.a.shuts(s, t + 1.0, 0.2, 56.0, Ease::Soft); w.a.shuts(s, t + 1.6, 0.4, w.r[2], Ease::Soft); }
            }
            w.says(s, 12.4, "that was it");
            w.lamp(s, 13.0, 0.8, 0.5);
            w.turns(s, 13.0, 0.6, 0.0, 0.0);
            s.end(14.0);
        }
        "hums" => {
            s.set(needle, Dof::RZ, mark(8));
            w.lamp(s, 0.0, 1.0, 0.75);
            s.hum_to(0.2, 8.4, "arm.on.mill.head.song", Spot::On(w.seat, V(0.0, 0.14, -0.1)), [0.25, 0.35], [1.0, 1.0]);
            for i in 0..7 { let t = 0.3 + 1.15 * i as f32; let g = if i % 2 == 0 { 1.0 } else { -1.0 }; s.go(w.seat, Dof::RZ, t, 1.1, 7.0 * g, Ease::Soft); w.a.shuts(s, t + 0.5, 0.10, 58.0, Ease::Snap); w.a.shuts(s, t + 0.64, 0.24, 36.0, Ease::Soft); }
            s.go(w.seat, Dof::RZ, 8.3, 0.6, 0.0, Ease::Soft);
            if w.on { for e in 0..2 { s.lid(0, e, 1.4, 0.6, Some(0.25)); s.lid(0, e, 7.6, 0.6, None); } }
            speaks(s, 0.4, 7.6, 0.6);
            s.deed(1.0, Deed::Serve(0));
            if s.dice().chance(0.4) { w.says(s, 8.0, "hums"); }
            s.end(9.0);
        }
        "knob" => {
            s.over_from(needle, 0.0, 0.3);
            w.a.shuts(s, 0.05, 0.20, 70.0, Ease::Snap);
            let d = if j.much > 0.5 { 1.0 } else { -1.0 };
            for i in 0..3 { let t = 0.35 + 0.28 * i as f32; s.go(knob, Dof::RX, t, 0.20, 34.0 * d * (i + 1) as f32, Ease::Soft); w.a.wrist(s, t, 0.20, w.r[1] + 20.0 * d, Ease::Soft); w.a.wrist(s, t + 0.20, 0.08, w.r[1], Ease::Soft); s.sound(t + 0.1, "arm.mill.tick", Spot::On(knob, Vec3::ZERO), 0.35, 1.2); }
            w.lamp(s, 0.4, 0.8, if d > 0.0 { 1.1 } else { 0.3 });
            // (turned down, she goes on, and moves her lips)
            if d < 0.0 && w.on { for i in 0..5 { s.lips(0, 0.9 + 0.22 * i as f32, 0.10, Some(0.25)); s.lips(0, 1.01 + 0.22 * i as f32, 0.10, Some(0.02)); } s.lips(0, 2.0, 0.2, None); } else { speaks(s, 0.8, 1.0, 1.6); }
            s.deed(1.2, Deed::Serve(0));
            w.rests(s, 1.4, 0.4);
            s.end(2.0);
        }
        "day" => {
            // ---- the hand goes to one of eleven marks; behind each of them is a day of hers
            let i = if j.kind > 0 { (j.kind as i32 - 1).min(10) } else { s.dice().int(0, 10) };
            let from = mark(s.dice().int(0, 10));
            s.set(needle, Dof::RZ, from);
            w.a.shuts(s, 0.1, 0.25, 68.0, Ease::Soft);
            s.go(knob, Dof::RX, 0.3, 1.3, 160.0, Ease::Soft);
            s.go(needle, Dof::RZ, 0.35, 1.25, mark(i), Ease::Oil);
            s.hum_to(0.35, 1.2, "arm.on.mill.lampgas", Spot::On(cone, Vec3::ZERO), [0.25, 0.10], [1.2, 0.8]);
            w.lamp(s, 0.5, 0.8, 0.35);
            w.lamp(s, 1.8, 1.4, 0.95);
            w.turns(s, 1.4, 1.0, 5.0, 6.0);
            if w.on { s.sees(0, 1.4, Some(Spot::At(V(1.6, 1.4, -5.0)))); }
            s.deed(1.8, Deed::Serve(0));
            w.says(s, 2.0, "the day");
            speaks(s, 2.0, 3.4, 0.8);
            w.says(s, 6.4, "and then");
            speaks(s, 6.4, 3.2, 0.8);
            w.rests(s, 2.2, 0.6);
            w.lamp(s, 10.6, 1.0, 0.5);
            w.at_you(s, 10.4);
            w.turns(s, 10.2, 0.8, 0.0, 0.0);
            s.end(12.0);
        }
        _ => {
            // ---- five past nine: a name to a bar. She does not look at anybody while she does it
            s.set(needle, Dof::RZ, mark(10));
            w.lamp(s, 0.2, 1.6, 0.16);
            w.says(s, 0.6, "five past nine");
            if w.on { s.sees(0, 0.8, Some(Spot::At(V(0.1, 0.1, -1.6)))); for e in 0..2 { s.lid(0, e, 0.8, 0.8, Some(0.55)); } }
            w.turns(s, 0.8, 1.2, 0.0, -7.0);
            s.hum(1.0, 37.0, "arm.on.mill.clockwork", Spot::On(cone, Vec3::ZERO), 0.12, 0.6);
            let bar = 2.0 * crate::score::BEAT;
            let mut t = 4.4;
            let mut i = 0;
            while t < 35.0 {
                w.says(s, t, "a name");
                s.sound(t - 0.10, "arm.mill.bead", Spot::On(cone, Vec3::ZERO), 0.22, 1.0);
                speaks(s, t, 0.8, 0.7);
                // (at each of them her finger goes down, once)
                w.a.shuts(s, t, 0.12, 62.0, Ease::Soft);
                w.a.shuts(s, t + 0.3, 0.4, w.r[2], Ease::Soft);
                if i % 4 == 3 { s.go(w.seat, Dof::RX, t + 0.6, 0.5, -10.0, Ease::Soft); s.go(w.seat, Dof::RX, t + 1.2, 0.6, -7.0, Ease::Soft); }
                t += bar;
                i += 1;
            }
            s.deed(4.4, Deed::Serve(0));
            w.says(s, t + 0.2, "that is all of them");
            if w.on { for e in 0..2 { s.lid(0, e, t + 1.4, 0.6, None); } }
            w.lamp(s, t + 1.6, 1.4, 0.5);
            w.turns(s, t + 1.6, 1.0, 0.0, 0.0);
            s.end((t + 3.2).max(40.0));
        }
    }
}
#[path = "fixture_says.rs"]
mod says;
pub use says::LINES;
