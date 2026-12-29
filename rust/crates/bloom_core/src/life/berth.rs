//! Whoever has to be carried.
//!
//! A head is somebody, and so is a head on a trunk; and neither goes anywhere by itself. It is picked up and put down, held in
//! the hands and talked to, put in a bag, where it is dark, set into a lamp or a till or on a shelf, thrown, and kicked. All of
//! that is here, whoever does it, and all of it ends in one place: `Droid::berth` says where it is, and nothing else does.
//!
//! In a bag there is something to show for it, a stack with a number on it (`Stack::locked`): that is only the ticket. The
//! person is where their berth says.
//!
//! On the ground it is a thing with corners, and falls and rolls as such things do (`tumble.rs`). But there is somebody in it.
//! They see from where they lie, which may be upside down; a knock costs them something, by how hard it was; whoever kicks one
//! has done it to a person, and whoever saw that has seen it done to a person. What they do all day, once they have been put
//! somewhere, is in `attended.rs`.

use super::item::{How, Stack};
use super::live::*;
use super::med::Part;
use super::person::*;
use super::society::Society;
use super::space::{self, Solid};
use super::stage::*;
use super::tidings::Tone;
use super::tumble::{collar, tumble, Fall, Knock, Post, Round, Stone};
use crate::anim::Stance;
use crate::body::shape::PX;
use crate::droid::code::Cast;
use crate::droid::form::Figure;
use crate::droid::{Berth, Change, Class, Droid, Go, Lump, Past, Seat};
use crate::rng::Rng;
use crate::world::berths::{self, Hold};
use crate::world::block::{fast, id as block_id, Kind};
use crate::world::chunk::Reader;
use crate::world::props::{self, Prop};
use glam::{Affine3A, Quat, Vec3};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

type Place = (u16, u16);

/// How far one can reach for something that is to be picked up, or put into something else, metres.
const REACH: f32 = 4.0;

// ---------------------------------------------------------------------------------------- what is written down about it

/// What there is to know of somebody who has been put somewhere, besides which place that is (`Droid::berth`): how they lie
/// there, who put them there and when, and what it has done to them since.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Perch {
    /// how the head lies: a turn, x y z w. All noughts, and nobody has looked yet
    pub turn: [f32; 4],
    /// who put it there; 0 for nobody in particular
    pub by: Id,
    pub since: f64,
    /// hours since anybody last had a word for it
    pub quiet: f32,
    /// 0 as talkative as it ever was .. 1 it has given up asking
    pub mute: f32,
    /// how often it has done what it is there for: a lamp lit, somebody seen across, a sum done, a customer served
    pub done: u32,
    /// what sort of furniture it is in
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<u16>,
    /// until when all this has been reckoned
    pub seen: f64,
}
impl Default for Perch {
    fn default() -> Self {
        Perch { turn: [0.0; 4], by: 0, since: 0.0, quiet: 0.0, mute: 0.0, done: 0, kind: None, seen: 0.0 }
    }
}
impl Perch {
    pub fn turned(&self) -> Option<Quat> {
        let q = Quat::from_array(self.turn);
        (q.is_finite() && q.length_squared() > 0.5).then(|| q.normalize())
    }
}
impl Person {
    pub fn perch_mut(&mut self) -> &mut Perch {
        self.perch.get_or_insert_with(Default::default)
    }
    /// Only a head, or a head on a trunk: whoever cannot get up from where they lie.
    pub fn prone(&self) -> bool {
        self.droid.as_ref().is_some_and(|d| d.go() == Go::Not)
    }
    /// Is anybody in, and awake?
    pub fn wakeful(&self) -> bool {
        self.droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0)
    }
}

/// Who is where, for whoever would otherwise have to ask everybody. It is made out of the people themselves and never written
/// down (`Society::call_roll`), and whatever is read out of it is looked up again in them before it is believed.
#[derive(Default)]
pub struct Roll {
    last: FxHashMap<Id, Berth>,
    within: FxHashMap<u32, Vec<Id>>,
    with: FxHashMap<Id, Vec<Id>>,
    /// on something with wheels (`aboard`)
    on: FxHashMap<u32, Vec<Id>>,
    /// the places for heads in a house that somebody has asked about, and along the streets of a town
    pub(super) places: FxHashMap<Place, Arc<Vec<berths::Place>>>,
    pub(super) streets: FxHashMap<u16, Arc<Vec<berths::Place>>>,
    /// glass bells that have been looked into (`attended`)
    pub(super) looked: FxHashSet<u32>,
    /// and the places out of which somebody has been taken, by whoever that was, for as long as there is nobody else in them: it is not for nothing that there is nobody there (`comedown::and_more`)
    left: FxHashSet<(u32, u8)>,
}
impl Roll {
    fn strike(&mut self, id: Id) {
        match self.last.remove(&id) {
            Some(Berth::Set(q, i)) => {
                self.left.insert((q, i));
                if let Some(v) = self.within.get_mut(&q) { v.retain(|x| *x != id); if v.is_empty() { self.within.remove(&q); } }
            }
            Some(Berth::Held(w) | Berth::Bagged(w)) => if let Some(v) = self.with.get_mut(&w) { v.retain(|x| *x != id); if v.is_empty() { self.with.remove(&w); } },
            Some(Berth::Rig(c, _)) => if let Some(v) = self.on.get_mut(&c) { v.retain(|x| *x != id); if v.is_empty() { self.on.remove(&c); } },
            _ => {}
        }
    }
    fn enter(&mut self, id: Id, b: Berth) {
        self.strike(id);
        self.last.insert(id, b);
        match b {
            Berth::Set(q, i) => { self.left.remove(&(q, i)); self.within.entry(q).or_default().push(id); }
            Berth::Held(w) | Berth::Bagged(w) => self.with.entry(w).or_default().push(id),
            Berth::Rig(c, _) => self.on.entry(c).or_default().push(id),
            _ => {}
        }
    }
    /// Those of them who are in a piece of furniture.
    pub(super) fn seated(&self) -> impl Iterator<Item = Id> + '_ {
        self.last.iter().filter(|(_, b)| matches!(b, Berth::Set(..))).map(|(i, _)| *i)
    }
}

impl Society {
    /// Ask everybody where they are.
    pub(super) fn call_roll(&mut self) {
        (self.heads.last, self.heads.within, self.heads.with, self.heads.on) = Default::default();
        for i in 2..self.people.len() as Id {
            self.noted(i);
        }
    }
    /// The places out of which somebody has been taken, for whoever writes that down; and as it was written down.
    pub(crate) fn emptied(&self) -> Vec<(u32, u8)> {
        let mut v: Vec<(u32, u8)> = self.heads.left.iter().copied().collect();
        v.sort_unstable();
        v
    }
    pub(crate) fn have_been_emptied(&mut self, v: Vec<(u32, u8)>) {
        self.heads.left = v.into_iter().filter(|q| !self.heads.within.contains_key(&q.0)).collect();
    }
    /// Has somebody been taken out of it?
    pub(super) fn has_been_emptied(&self, prop: u32) -> bool {
        self.heads.left.iter().any(|q| q.0 == prop)
    }
    /// One of them has been put somewhere, or has got up.
    pub(super) fn noted(&mut self, id: Id) {
        let q = self.p(id);
        match q.droid.as_ref().filter(|_| q.alive() && q.put()).map(|d| d.berth) {
            Some(b) => self.heads.enter(id, b),
            None => self.heads.strike(id),
        }
    }
    /// Who is in a piece of furniture, and in which place of it.
    pub fn whoever_is_in(&self, prop: u32) -> Vec<(u8, Id)> {
        let mut v: Vec<(u8, Id)> = self.heads.within.get(&prop).into_iter().flatten().filter_map(|i| match self.p(*i).droid.as_ref()?.berth { Berth::Set(q, k) if q == prop && self.p(*i).alive() => Some((k, *i)), _ => None }).collect();
        v.sort_unstable();
        v
    }
    /// Who stands on something with wheels, and in which place on it.
    pub(super) fn on_wheels(&self, cart: u32) -> Vec<(u8, Id)> {
        let mut v: Vec<(u8, Id)> = self.heads.on.get(&cart).into_iter().flatten().filter_map(|i| match self.p(*i).droid.as_ref()?.berth { Berth::Rig(q, k) if q == cart && self.p(*i).alive() => Some((k, *i)), _ => None }).collect();
        v.sort_unstable();
        v
    }
    /// Whom somebody has about them: in their hands, or in their bag.
    pub fn borne_by(&self, by: Id) -> Vec<Id> {
        self.heads.with.get(&by).into_iter().flatten().copied().filter(|i| self.p(*i).alive() && self.p(*i).droid.as_ref().is_some_and(|d| d.berth.bearer() == Some(by))).collect()
    }
    /// Whoever carried them is dead, or is nobody any more: they are where that was, and the ticket is worth nothing.
    pub(super) fn left_lying(&mut self, by: Id) {
        for h in self.borne_by(by) {
            self.ticket_gone(by, h);
            let at = self.people[by as usize].at;
            self.put_android(h, Berth::Free, at);
        }
    }
    pub(super) fn ticket_gone(&mut self, by: Id, id: Id) {
        self.p_mut(by).bag.slots.iter_mut().filter(|s| soul_of(s.as_ref()) == Some(id)).for_each(|s| *s = None);
    }
    /// Whoever may be anywhere, because they have been carried there: not only near the place whose people they are.
    pub(super) fn strays(&self) -> Vec<Id> {
        let mut v: Vec<Id> = self.heads.last.iter().filter(|(_, b)| !matches!(b, Berth::Bagged(_) | Berth::Line(..) | Berth::Wrought(_))).map(|(i, _)| *i).collect();
        v.sort_unstable();
        v
    }
    /// Whose papers it is on, for whoever would have to be asked: a person, or whoever keeps the place it belongs to.
    pub fn holder(&self, id: Id) -> Id {
        let Some(d) = &self.p(id).droid else { return 0 };
        if d.owner != 0 { d.owner } else { d.firm.and_then(|l| self.lots.get(&l)).map_or(0, |f| f.owner) }
    }
}

/// Whose ticket that is, if it is one. (There is a number on somebody's arm as well, and that is only where it comes from.)
pub fn soul_of(s: Option<&Stack>) -> Option<Id> {
    s.and_then(|s| s.lump.as_ref()).filter(|l| l.limb.seat == Seat::Head).map(|l| l.limb.soul).filter(|i| *i != 0)
}

// ---------------------------------------------------------------------------------------- how it lies

/// What there is to whoever has nothing to stand on, while anybody is by to see it.
#[derive(Clone, Debug)]
pub struct Lay {
    /// how heavy they are, and how round
    pub stone: Arc<Stone>,
    pub fall: Fall,
    /// they lie still
    pub rest: bool,
    /// who set them going, and how many seconds ago
    pub by: Id,
    pub t: f32,
    /// the floor below, for whoever wants to come up and talk to them
    pub foot: f32,
    /// 1 nothing before their eyes .. 0 with their face in the mud
    pub sees: f32,
    /// where they were, when last looked at
    was: Berth,
    /// how large the head is: across, from the end of the neck to the crown, and from front to back
    pub size: Vec3,
    /// where the eyes are, from the end of the neck
    brow: Vec3,
    /// what everybody else has been told: where they are, and where they are off to
    told: (Vec3, Vec3),
    /// in the water
    wet: bool,
    /// whom they have knocked against on the way
    met: Vec<Id>,
    /// against whose boot they have come to lie; 0 for nobody's
    against: Id,
}
impl Lay {
    pub fn eye(&self) -> Vec3 {
        self.fall.at + self.fall.turn * self.brow
    }
    /// Which way they face.
    pub fn face(&self) -> Vec3 {
        self.fall.turn * Vec3::NEG_Z
    }
    pub fn up(&self) -> Vec3 {
        self.fall.turn * Vec3::Y
    }
    /// Where the lowest of them is, under the middle.
    pub fn pos(&self) -> Vec3 {
        let c = self.fall.at + self.fall.turn * self.stone.heavy;
        Vec3::new(c.x, self.fall.at.y + self.stone.low(self.fall.turn), c.z)
    }
    /// Which way they face, as a compass has it; and if that is up, or down, which way the top of them points.
    pub fn yaw(&self) -> f32 {
        let (f, u) = (self.face(), self.up());
        if f.x.hypot(f.z) > 0.35 { yaw_of(f) } else { yaw_of(u * -f.y.signum()) }
    }
    /// In something, or in somebody's hands.
    pub fn kept(&self) -> bool {
        self.was != Berth::Free
    }
    /// Where they were when last looked at.
    pub(super) fn berth(&self) -> Berth {
        self.was
    }
    /// How high the highest of them is.
    pub fn top(&self) -> f32 {
        self.fall.at.y + self.stone.high(self.fall.turn)
    }
    /// Where one stands to talk to them: on the ground before them, if they are in a lamp or on a shelf.
    pub fn stood_before(&self, pos: Vec3) -> Vec3 {
        match self.was {
            Berth::Set(..) => {
                let (e, f) = (self.eye(), self.face());
                let f = Vec3::new(f.x, 0.0, f.z).normalize_or_zero();
                Vec3::new(e.x + f.x * 0.45, self.foot.min(pos.y), e.z + f.z * 0.45)
            }
            Berth::Free => pos,
            _ => Vec3::new(pos.x, self.foot.min(pos.y), pos.z),
        }
    }
    /// What everybody else has been told of where they are, and how fast they are going: this, now.
    pub(super) fn tell(&mut self, vel: Vec3) {
        self.told = (self.pos(), vel);
    }
    /// So that the lowest of them is there.
    fn stand_at(&mut self, pos: Vec3) {
        let c = self.fall.turn * self.stone.heavy;
        self.fall.at = Vec3::new(pos.x - c.x, pos.y - self.stone.low(self.fall.turn), pos.z - c.z);
    }
}
impl Live {
    /// What they lie on has moved, and has taken them along: a belt does that.
    pub(super) fn taken_along(&mut self, by: Vec3) {
        self.pos += by;
        if let Some(l) = &mut self.lay {
            (l.fall.at, l.told.0, l.foot) = (l.fall.at + by, l.told.0 + by, l.foot + by.y);
            self.lie = Some(l.fall.lie());
        }
    }
    /// They have been laid there just so, by somebody who will see to it that they stay: the lowest of them at that place.
    pub(super) fn laid_down(&mut self, pos: Vec3, turn: Quat) {
        let Some(l) = &mut self.lay else { return };
        l.fall = Fall::new(Vec3::ZERO, turn);
        l.stand_at(pos);
        (l.rest, l.told, l.foot) = (true, (l.pos(), Vec3::ZERO), pos.y);
        (self.pos, self.yaw, self.lie) = (l.told.0, l.yaw(), Some(l.fall.lie()));
    }
}

/// The measurements of somebody as they are just now: of a head by itself, or of the head and what it is on.
pub(super) fn measured(d: &Droid) -> crate::body::shape::Shape {
    Figure::of(d, Cast::plain(), 1.0).shape()
}

impl Stage {
    /// Whoever has nothing to stand on, as they lie there: how they were left, if anybody wrote that down, and otherwise on the
    /// end of their neck.
    fn laid(&self, id: Id, pos: Vec3, yaw: f32) -> Option<Box<Lay>> {
        let q = self.soc.p(id);
        let d = q.droid.as_ref().filter(|_| q.prone())?;
        let s = measured(d);
        let turn = q.perch.as_ref().and_then(|k| k.turned()).unwrap_or(Quat::from_rotation_y(yaw));
        let mut l = Box::new(Lay {
            stone: Arc::new(Stone::of(d, &s)),
            fall: Fall::new(Vec3::ZERO, turn),
            rest: false,
            by: 0,
            t: 9.0,
            foot: pos.y,
            sees: 1.0,
            was: d.berth,
            size: crate::anim::laid::size(&s),
            brow: Vec3::new(0.0, s.block.unwrap_or(s.head_h * 0.50) / PX, -(s.head_d * 0.5 - 0.3) / PX),
            told: (pos, Vec3::ZERO),
            wet: false,
            met: vec![],
            against: 0,
        });
        l.stand_at(pos);
        Some(l)
    }
    /// A body has been put under them, or taken away.
    pub(super) fn lay_out(&self, a: &mut Live) {
        if !self.soc.p(a.id).prone() {
            (a.lay, a.lie) = (None, None);
            return;
        }
        let was = a.lay.take();
        a.lay = self.laid(a.id, a.pos, a.yaw);
        if let (Some(l), Some(w)) = (&mut a.lay, was) {
            // (it is the same head, and it is where it was)
            (l.by, l.t, l.was) = (w.by, w.t, w.was);
            if w.was == l.was && matches!(l.was, Berth::Free) && a.lie.is_some() {
                l.fall.turn = w.fall.turn;
                l.stand_at(a.pos);
            }
        }
        if let Some(l) = &a.lay {
            a.lie = Some(l.fall.lie());
        }
    }

    /// The thing with that number, wherever about there it stands, or hangs. (At the edge of a town a heap lies as high as the ground is there, and that may be a good deal lower than the town would have it: `Land::stamp`.)
    pub(super) fn the_thing(&self, id: u32, near: Vec3) -> Option<Prop> {
        self.about(near, 4.5, 17.0, |q| q.id == id).into_iter().next()
    }
    /// Where the end of the neck of whoever is in that place of it goes. Whoever has a trunk to their head sits in the straps.
    pub(super) fn seat_in(&self, q: &Prop, place: u8, id: Id) -> Option<Affine3A> {
        if berths::sockets(q.kind) > place as usize {
            return Some(berths::placed(q, place));
        }
        let d = self.soc.p(id).droid.as_ref()?;
        (berths::how_held(q.kind) == Some(Hold::Strapped) && d.torso.is_some()).then(|| {
            let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), q.pos.into()) * berths::stand_at(q.kind);
            at * Affine3A::from_translation(Vec3::Y * collar(&measured(d)))
        })
    }
    /// Before the chest of whoever has them in their hands, looking up at them; of the player, looking where they look.
    fn in_the_hands_of(&self, who: Id, l: &Lay) -> Option<(Vec3, Quat)> {
        let s = self.shade(who)?;
        let small = l.stone.high(Quat::IDENTITY) - l.stone.low(Quat::IDENTITY);
        let f = dir_of(s.yaw);
        let ahead = if who == PLAYER { 0.38 } else { 0.30 } + (small - 0.38).max(0.0) * 0.25;
        let mid = if who == PLAYER { s.eye - Vec3::Y * 0.50 + f * ahead } else { s.pos + Vec3::Y * (s.eye.y - s.pos.y) * 0.72 + f * ahead };
        // (nobody carries a head with its face to their shirt: it looks back at them, and a little up)
        let turn = Quat::from_rotation_y(s.yaw + std::f32::consts::PI) * Quat::from_rotation_x(0.38);
        let c = turn * Vec3::new(0.0, l.stone.high(Quat::IDENTITY) - small * 0.5, 0.0);
        Some((mid - c, turn))
    }

    /// One tick of somebody who has nothing to stand on: where they are, and how they lie there.
    pub(super) fn lies(&mut self, a: &mut Live, dt: f32) {
        let b = self.soc.p(a.id).droid.as_ref().map_or(Berth::Free, |d| d.berth);
        let Some(mut l) = a.lay.take().or_else(|| self.laid(a.id, a.pos, a.yaw)) else { return };
        l.t += dt;
        let (moved, pushed) = (a.pos - l.told.0, a.vel - l.told.1);
        if l.was != b {
            // it is somewhere else than it was: in other hands, or in none
            (l.rest, l.t) = (false, 0.0);
            (l.fall.vel, l.fall.spin, l.fall.still) = (Vec3::ZERO, Vec3::ZERO, 0.0);
            l.was = b;
            a.anchored = b != Berth::Free;
        }
        match b {
            Berth::Held(w) => {
                if let Some((at, turn)) = self.in_the_hands_of(w, &l) {
                    // (up off the ground and round, and not from one moment to the next)
                    let k = if (at - l.fall.at).length() > 3.0 { 1.0 } else { 1.0 - (-dt * if l.t < 0.8 { 7.0 } else { 16.0 }).exp() };
                    l.fall.at = l.fall.at.lerp(at, k);
                    l.fall.turn = l.fall.turn.slerp(turn, k).normalize();
                    l.foot = self.shade(w).map_or(at.y, |s| s.pos.y);
                }
            }
            Berth::Set(q, i) if !l.rest => {
                match self.what_holds(a.id, q, i, a.pos) {
                    Some((q, _, m)) => {
                        let (_, turn, at) = m.to_scale_rotation_translation();
                        (l.fall.at, l.fall.turn, l.rest) = (at, turn, true);
                        let f = l.face();
                        let store = self.store.clone();
                        l.foot = space::footing(&mut Reader::new(&store), at.x + f.x * 0.55, q.pos[1] + 0.3, at.z + f.z * 0.55).0;
                        self.soc.p_mut(a.id).perch_mut().kind = Some(q.kind);
                    }
                    // (the furniture has not been unpacked yet, or is not there any more: `mind_heads` finds out which)
                    None => {
                        if moved.length_squared() > 1e-6 { l.fall.at += moved }
                        l.foot = a.pos.y;
                    }
                }
            }
            // (as long as that moves it takes them along: `carries_heads`. This is for when it only stands there)
            Berth::Rig(v, i) if !l.rest => {
                if let Some((v, m)) = self.soc.fleet.get(v).and_then(|v| Some((v, self.rides_at(v, i, a.id)?))) {
                    let (_, turn, at) = m.to_scale_rotation_translation();
                    (l.fall.at, l.fall.turn, l.foot, l.rest) = (at, turn, v.pos.y, true);
                }
            }
            // (in a scrap works: wherever the cup is by now, or the belt)
            Berth::Line(k, t) => {
                if let Some((at, yaw)) = self.soc.where_they_are_there(a.id, (k, t)) {
                    (l.fall.at, l.fall.turn, l.foot, l.rest) = (at, Quat::from_rotation_y(yaw), at.y, true);
                }
            }
            Berth::Free => {
                // somebody has moved it along, or put a foot to it
                if moved.length_squared() > 1e-6 {
                    l.fall.at += moved;
                    (l.rest, l.fall.still) = (false, 0.0);
                }
                if pushed.length_squared() > 0.01 {
                    l.fall.vel += pushed;
                    l.fall.spin += Vec3::Y.cross(pushed) * 2.4;
                    (l.rest, l.fall.still) = (false, 0.0);
                }
                if l.rest && self.stumbled_over(&l, a.id) {
                    (l.rest, l.fall.still, l.t) = (false, 0.0, 0.0);
                }
                if l.rest && l.against != 0 && self.shade(l.against).is_none_or(|s| s.vel.length_squared() > 0.04 || (s.pos - a.pos).length_squared() > 1.0) {
                    // (whoever it leant on has walked on)
                    (l.rest, l.fall.still, l.against) = (false, 0.0, 0);
                }
                if !l.rest {
                    self.falls(a, &mut l, dt);
                }
                l.foot = l.pos().y;
            }
            _ => {}
        }
        a.lie = Some(l.fall.lie());
        (a.pos, a.yaw) = (l.pos(), l.yaw());
        a.vel = match b {
            Berth::Free if !l.rest => l.fall.vel,
            Berth::Held(w) => self.shade(w).map_or(Vec3::ZERO, |s| s.vel),
            Berth::Rig(v, _) => self.soc.fleet.get(v).map_or(Vec3::ZERO, |v| v.m.vel),
            _ => Vec3::ZERO,
        };
        l.told = (a.pos, a.vel);
        (a.stance, a.bearing, a.seat) = (Stance::Stand, a.yaw, 0.0);
        if ((self.time * 20.0) as u32).wrapping_add(a.id) % 40 == 0 {
            self.looks_out(a, &mut l);
        }
        a.lay = Some(l);
    }

    /// Somebody is walking into it where it lies. (Most people see it, and step over. One does not always look.)
    fn stumbled_over(&self, l: &Lay, id: Id) -> bool {
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.pressed.is_some()) {
            // (nobody moves a block of steel by not looking)
            return false;
        }
        let c = l.fall.at + l.fall.turn * l.stone.heavy;
        self.near(c, 0.8).any(|s| s.id != id && !s.head && !s.kept && s.vel.length_squared() > 0.25 && (s.pos.y - c.y).abs() < 0.6 && {
            let d = Vec3::new(c.x - s.pos.x, 0.0, c.z - s.pos.z);
            d.length() < s.wide * 0.8 + 0.20 && d.dot(s.vel) > 0.0
        })
    }
    /// Is there anything before their eyes, and is there light where they are?
    fn looks_out(&self, a: &mut Live, l: &mut Lay) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let eye = l.eye();
        let near = space::cast(&mut r, eye - l.face() * 0.10, l.face(), 0.34, true).map_or(1.0, |h| ((h.dist - 0.10) / 0.24).clamp(0.0, 1.0));
        l.sees = near * if l.up().y < -0.4 { 0.65 } else if l.up().y < 0.4 { 0.85 } else { 1.0 };
        let c = eye.floor().as_ivec3();
        let v = r.light(c.x, c.y, c.z).max(r.light(c.x, c.y + 1, c.z));
        let sun = self.soc.clock.sun_height().clamp(0.03, 1.0);
        a.lit = ((v >> 12) as f32 / 15.0 * sun).max(((v >> 8 & 15).max(v >> 4 & 15).max(v & 15)) as f32 / 15.0);
    }

    /// Everything hard within so far of a point, as boxes: the ground, and whatever stands on it.
    fn hard(&self, r: &mut Reader, c: Vec3, far: f32) -> Vec<[f32; 6]> {
        let (lo, hi) = (c - Vec3::splat(far), c + Vec3::splat(far));
        let mut sol = Solid::default();
        // (and a thin wall that stands by itself holds whatever rolls against it, as it does whoever walks into it)
        (sol.bare, sol.sheets) = (true, true);
        sol.gather(r, None, lo, hi);
        let mut v = std::mem::take(&mut sol.b);
        // (and whatever stands there on wheels)
        for q in self.soc.fleet.near.iter().filter_map(|i| self.soc.fleet.get(*i)).filter(|q| q.placed && (q.pos - c).length_squared() < (far + 3.0).powi(2)) {
            v.extend(q.told.iter().filter(|b| b[0] < hi.x && b[3] > lo.x && b[2] < hi.z && b[5] > lo.z && b[1] < hi.y && b[4] > lo.y).copied());
        }
        for q in self.about(c, far + 1.7, 4.5, |q| q.fill > props::AWAY) {
            if let Some(bed) = super::scrap::bed_of(&q) {
                // (what is thrown on a belt lies on the belt, and not on the crate it was delivered in)
                v.extend(bed.into_iter().filter(|b| b[0] < hi.x && b[3] > lo.x && b[2] < hi.z && b[5] > lo.z && b[1] < hi.y && b[4] > lo.y));
                continue;
            }
            let mut b = space::prop_box(&q);
            match props::top(q.kind, q.culture, q.tier) {
                // (a lamp on a table is no part of the table)
                Some((h, e)) => {
                    let (s, k) = (q.yaw.sin().abs(), q.yaw.cos().abs());
                    let (w, d) = ((e[2] - e[0]) * 0.5, (e[3] - e[1]) * 0.5);
                    let mid = Vec3::from(q.pos) + Quat::from_rotation_y(q.yaw) * Vec3::new((e[0] + e[2]) * 0.5, 0.0, (e[1] + e[3]) * 0.5);
                    let (w, d) = (w * k + d * s, w * s + d * k);
                    b = [mid.x - w, q.pos[1], mid.z - d, mid.x + w, q.pos[1] + h, mid.z + d];
                }
                None if q.def().solid => {}
                None => continue,
            }
            if b[0] < hi.x && b[3] > lo.x && b[2] < hi.z && b[5] > lo.z && b[1] < hi.y && b[4] > lo.y {
                v.push(b);
            }
        }
        v
    }

    /// Whoever has been pressed, and whatever has been, lies there as hard as a crate, and another will stand on it: those that have come to lie near a point, as boxes.
    /// (`but`: a thing that is not to stand on itself.)
    pub(super) fn blocks(&self, c: Vec3, far: f32, but: Option<u32>) -> Vec<[f32; 6]> {
        use crate::droid::pressed::box_of;
        let mut v: Vec<[f32; 6]> = self.near(c, far + 1.2).filter(|s| s.head && !s.kept).filter_map(|s| {
            let size = self.soc.p(s.id).droid.as_ref()?.block()?.size();
            let l = self.get(s.id)?.lay.as_deref().filter(|l| l.rest)?;
            Some(box_of(size, l.fall.turn, l.fall.at + l.fall.turn * Vec3::Y * size.y * 0.5))
        }).collect();
        v.extend(self.things.iter().filter(|t| t.rest && Some(t.id) != but && (t.pos - c).length_squared() < (far + 1.2).powi(2)).filter_map(|t| {
            let l = t.stack.lump.as_deref().filter(|l| l.pressed.is_some())?;
            t.turn.map(|(q, up)| box_of(l.bulk().1 * 2.0, q, t.pos + Vec3::Y * up))
        }));
        v
    }
    /// The top of whatever lies there that is a block, if that is what somebody is.
    pub(super) fn top_of(&self, id: Id) -> Option<Vec3> {
        self.soc.p(id).droid.as_ref()?.block()?;
        let l = self.get(id)?.lay.as_deref().filter(|l| l.rest)?;
        let mid = l.fall.at + l.fall.turn * l.stone.heavy;
        Some(Vec3::new(mid.x, l.fall.at.y + l.stone.high(l.fall.turn), mid.z))
    }

    /// It falls, rolls, floats, and in the end lies there.
    fn falls(&mut self, a: &mut Live, l: &mut Lay, dt: f32) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let c = l.fall.at + l.fall.turn * l.stone.heavy;
        if !self.store.loaded(c.x as i32, c.z as i32) {
            return;
        }
        if let Some((v, i)) = self.lands_on_a_cart(c, l.fall.vel) {
            // (it was thrown there, or has rolled off something onto it)
            self.events.push(Event::Sound { name: "knock", at: c, loud: 0.6 });
            self.soc.put_android(a.id, Berth::Rig(v, i), c.into());
            self.cries(a, super::plaint::Cue::Aboard, 0, 0.6);
            return;
        }
        let far = l.stone.reach() + l.fall.vel.length() * dt + 0.2;
        let mut boxes = self.hard(&mut r, c, far);
        boxes.extend(self.blocks(c, far, None));
        // (whoever threw it does not get it in the back of the hand)
        let posts: Vec<Post> = self.near(c, 2.2).filter(|s| s.id != a.id && !s.kept && (s.id != l.by || l.t > 0.7)).map(|s| Post { id: s.id, at: s.pos, vel: s.vel, wide: s.wide * 0.8, tall: s.tall }).collect();
        let mut knocks = vec![];
        let mut wet = false;
        let still = {
            let mut water = |p: Vec3| {
                let w = fast()[block_id(r.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)) as usize].kind == Kind::Liquid;
                wet |= w;
                w
            };
            tumble(&l.stone, &mut l.fall, &mut Round { boxes: &boxes, posts: &posts, wet: &mut water }, dt, &mut knocks)
        };
        if wet && !l.wet {
            self.events.push(Event::Sound { name: "splash", at: c, loud: 0.6 });
        }
        l.wet = wet;
        // the world goes round
        a.dizzy = (a.dizzy + l.fall.spin.length() * dt * 0.10).min(7.0);
        for k in &knocks {
            self.knocked(a, l, k);
        }
        if still && !l.rest {
            l.rest = true;
            // (it was only looked at again, and lies as it lay: there is nothing to be said about that)
            let same = l.t > 3.0 && (l.pos() - Vec3::from(self.soc.p(a.id).at)).length_squared() < 0.02;
            l.against = posts.iter().find(|p| Vec3::new(c.x - p.at.x, 0.0, c.z - p.at.z).length() < p.wide + 0.24).map_or(0, |p| p.id);
            self.looks_out(a, l);
            self.written_down(a, l);
            if !same {
                self.comes_to_lie(a, l);
            }
        } else if l.fall.vel.y < -40.0 && l.fall.at.y < -30.0 {
            // (there is no bottom to the world out there: it is wherever it was last seen)
            let at = Vec3::from(self.soc.p(a.id).at);
            l.fall = Fall::new(at + Vec3::Y * 0.4, Quat::from_rotation_y(a.yaw));
        }
    }

    /// Where it is, and how it lies, for when nobody is looking, and for the books.
    fn written_down(&mut self, a: &Live, l: &Lay) {
        let q = self.soc.p_mut(a.id);
        (q.at, q.yaw) = (l.pos().into(), l.yaw());
        q.perch_mut().turn = l.fall.turn.to_array();
    }

    /// It has knocked against something, at so many metres a second. That can be heard; and it costs whoever is in it something.
    fn knocked(&mut self, a: &mut Live, l: &mut Lay, k: &Knock) {
        let class = self.soc.p(a.id).droid.as_ref().map_or(Class::Basic, |d| d.class());
        if k.speed > 1.1 {
            self.events.push(Event::Sound { name: clack(class, k.speed), at: k.at, loud: (k.speed * 0.10).clamp(0.12, 1.0) });
            self.noises.push(Noise { at: k.at, loud: (k.speed * 1.6).min(14.0), by: a.id, dire: false, plea: Plea::None });
        }
        if k.who != 0 && k.speed > 1.6 && !l.met.contains(&k.who) {
            l.met.push(k.who);
            self.runs_into(l, k);
        }
        // as much as it is worth, and no more: down a kerb is nothing, off a roof is the end of some of them
        let power = 0.17 * (k.speed - 2.6).max(0.0).powi(2);
        if power < 0.45 || !self.soc.p(a.id).alive() {
            return;
        }
        let part = if k.on.y < 0.0 && self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.torso.is_some()) { Part::Chest } else { Part::Head };
        let was = self.soc.p(a.id).body.conscious();
        let b = self.soc.p_mut(a.id).hurt(part, How::Blunt, power, 0.0, &mut a.rng);
        a.look_key = self.soc.p(a.id).look_key();
        self.events.push(Event::Strike { who: a.id, part, dir: -k.from, force: b.depth, how: How::Blunt, at: k.at });
        if k.speed > 6.5 {
            self.events.push(Event::Spark { at: k.at });
        }
        if (b.broke || b.severed || b.killed) && l.by != 0 && l.t < 12.0 && self.soc.whose(a.id) != super::whose::Whose::Own {
            // (a throw is not over when it has left the hand: whatever comes of it, somebody has done)
            let (at, seen) = (a.pos, self.onlookers(&[l.by, a.id]));
            self.soc.to_be_paid_for(super::person::Deed::Hit, l.by, a.id, at.into(), &seen);
        }
        a.feel("pain", (0.12 + power * 0.03).min(0.9));
        a.feel("surprise", 0.5);
        a.feel("fear", (0.10 + power * 0.012).min(0.5));
        if b.killed {
            let (by, how) = (l.by, if l.fall.vel.y < -5.0 || l.by == 0 { "a fall" } else { "being knocked about" });
            self.kill(a.id, by, how);
        } else if was && a.say.is_none() && power > 1.2 {
            self.cries(a, super::plaint::Cue::Struck, 0, 0.9);
        }
    }

    /// What it is part of has run into something, so fast. It is not thrown anywhere; and it costs whoever is in it what a fall at that pace would.
    pub(super) fn is_knocked_where_it_is(&mut self, id: Id, by: Id, at: Vec3, from: Vec3, speed: f32) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        if let Some(mut l) = a.lay.take() {
            (l.by, l.t) = (by, 0.0);
            self.knocked(&mut a, &mut l, &Knock { speed, at, from, on: Vec3::Y, who: 0 });
            a.lay = Some(l);
        }
        self.live[i] = Some(a);
    }

    /// Struck by somebody who meant it, or by something that did not mean anything. Out of whatever it was in, if it was hard enough.
    pub(super) fn jarred(&mut self, a: &mut Live, by: Id, how: How, depth: f32) {
        let b = self.soc.p(a.id).droid.as_ref().map_or(Berth::Free, |d| d.berth);
        a.vel *= 1.5;
        if let Some(l) = &mut a.lay {
            (l.by, l.t) = (by, 0.0);
        }
        let hard = depth > 0.75 || matches!(how, How::Blast | How::Force | How::Heavy | How::Crush | How::Shot) && depth > 0.25;
        if b == Berth::Free || !hard {
            return;
        }
        if let Some(w) = b.bearer() {
            self.soc.ticket_gone(w, a.id);
        }
        self.soc.put_android(a.id, Berth::Free, a.pos.into());
        self.events.push(Event::Sound { name: "click", at: a.pos, loud: 0.6 });
        if let Berth::Set(q, i) = b {
            // (out of what had hold of it, and not as that is meant to let go)
            if let Some(q) = self.the_thing(q, a.pos) { self.torn_from(&q, i, a.id, by) }
        }
    }
    /// A wheel has gone over it, or has knocked it on ahead.
    pub(super) fn run_over(&mut self, id: Id, by: Id, dir: Vec3, into: f32, mass: f32) {
        let Some(a) = self.get_mut(id) else { return };
        if a.lay.as_ref().is_some_and(|l| l.t < 0.5 && l.by == by && by != 0) {
            // (once is once)
            return;
        }
        let side = if a.rng.chance(0.5) { 1.0 } else { -1.0 };
        a.vel += dir * into * 0.8 + Vec3::new(-dir.z, 0.0, dir.x) * side * 1.3 + Vec3::Y * (1.0 + into * 0.16);
        if let Some(l) = &mut a.lay {
            (l.by, l.t) = (by, 0.0);
        }
        let at = a.pos;
        let mut r = self.rng.fork("wheel");
        // (what a cart weighs is on it for a moment, and it is not much larger than a cobble)
        let power = ((into - 1.0).max(0.0) * 1.1 * (mass / 300.0).clamp(0.3, 2.2)).min(38.0);
        let b = self.soc.p_mut(id).hurt(Part::Head, How::Crush, power, 0.0, &mut r);
        let class = self.soc.p(id).droid.as_ref().map_or(Class::Basic, |d| d.class());
        self.events.push(Event::Sound { name: clack(class, 9.0), at, loud: 0.9 });
        self.events.push(Event::Strike { who: id, part: Part::Head, dir, force: b.depth.max(0.2), how: How::Crush, at });
        if b.killed {
            self.kill(id, by, "a wheel");
        } else if self.soc.p(id).wakeful() {
            self.cues(id, super::plaint::Cue::Struck, 0);
        }
    }

    /// It has hit somebody in the shins, or on the ear, or has scattered some others who were lying there.
    fn runs_into(&mut self, l: &Lay, k: &Knock) {
        let hard = k.speed * (l.stone.mass / 6.0).sqrt();
        if self.get(k.who).is_some_and(|b| b.lay.is_some()) {
            // (as it is with skittles)
            if let Some(b) = self.get_mut(k.who).filter(|b| !b.anchored) {
                b.vel += -k.from * k.speed * 0.45;
            }
            return;
        }
        if hard > 5.5 && l.by != k.who {
            let arm = super::item::Arm { how: How::Blunt, damage: ((hard - 3.0) * 2.2).min(26.0), reach: 1.0, pace: 1.0, ..super::item::Arm::BARE };
            let h = self.shade(k.who).map_or(0.4, |s| ((k.at.y - s.pos.y) / s.tall.max(0.4)).clamp(0.05, 0.98));
            self.wound(k.who, l.by, h, 0.0, &arm, 1.0, -k.from);
        } else if k.who != PLAYER {
            self.mail.push((k.who, Msg::Felt(Felt { part: Part::ShinR, by: l.by, force: hard, t: 0.0, kind: Feel::Bump })));
        }
    }

    // ------------------------------------------------------------------------------------ whom somebody has

    /// Whom somebody has in their hands.
    pub fn in_hand(&self, by: Id) -> Option<Id> {
        let held = |i: &Id| self.soc.p(*i).droid.as_ref().is_some_and(|d| d.berth == Berth::Held(by)) && self.soc.p(*i).alive();
        self.soc.borne_by(by).into_iter().find(held).or_else(|| self.live.iter().flatten().map(|a| a.id).find(held))
    }
    /// Who is in a piece of furniture, and in which place of it.
    pub fn whoever_is_in(&self, prop: u32) -> Vec<(u8, Id)> {
        let mut v = self.soc.whoever_is_in(prop);
        for a in self.live.iter().flatten().filter(|a| a.put) {
            if let Some(Berth::Set(q, i)) = self.soc.p(a.id).droid.as_ref().map(|d| d.berth) {
                if q == prop && v.iter().all(|x| x.1 != a.id) {
                    v.push((i, a.id));
                }
            }
        }
        v.sort_unstable();
        v
    }
    /// Which of the places in it nobody has taken, the one that was pointed at first.
    pub fn room_in(&self, q: &Prop, want: Option<u8>) -> Option<u8> {
        let there = self.whoever_is_in(q.id);
        let n = berths::sockets(q.kind).max((berths::how_held(q.kind) == Some(Hold::Strapped)) as usize) as u8;
        let free = |i: &u8| *i < n && !there.iter().any(|(j, _)| i == j);
        want.filter(free).or_else(|| (0..n).find(free))
    }

    /// The ticket for somebody the player is carrying: there is never more than one, it lies in the hand if it can, and it goes when
    /// they do. False if there is no room for it.
    pub(super) fn ticket_for(&mut self, by: Id, id: Id, on: bool) -> bool {
        if !on {
            self.soc.ticket_gone(by, id);
            return true;
        }
        let Some(ticket) = self.soc.p(id).droid.as_ref().map(|d| d.ticket()) else { return false };
        let (hand, sync) = (self.you.slot, by == PLAYER);
        let bag = &mut self.soc.p_mut(by).bag;
        let had = bag.slots.iter().position(|s| soul_of(s.as_ref()) == Some(id));
        let Some(i) = had.or_else(|| {
            // the hand, if there is nothing in it; the belt; and anywhere
            let free = |i: &usize| bag.slots.get(*i).is_some_and(|s| s.is_none());
            sync.then_some(hand).filter(free).or_else(|| (0..bag.slots.len()).find(free))
        }) else { return false };
        // (what it says on it is what is so now)
        bag.slots[i] = Some(Stack::part(ticket));
        if sync && hand < bag.slots.len() && i != hand {
            bag.slots.swap(i, hand);
        }
        true
    }
    /// Is it in this one's hands, or in their bag?
    pub(super) fn carried_by(&self, by: Id, id: Id) -> Result<(), String> {
        match self.soc.p(id).droid.as_ref().map(|d| d.berth) {
            Some(Berth::Held(w) | Berth::Bagged(w)) if w == by => Ok(()),
            _ => Err(format!("{} is not in {} hands.", self.soc.p(id).given, if by == PLAYER { "your".to_string() } else { format!("{}'s", self.soc.p(by).given) })),
        }
    }
    /// Where somebody stands: the player, whoever is in sight, or whoever is not.
    pub(super) fn stands_at(&self, id: Id) -> Vec3 {
        if id == PLAYER && self.you.here { self.you.pos } else { self.get(id).map_or_else(|| self.soc.whereabouts(id).into(), |a| a.pos) }
    }
    /// Near enough to lay hands on it. (Nobody asks where a player is who is not there.)
    pub(super) fn within_arms(&self, by: Id, at: Vec3) -> bool {
        if by == PLAYER && !self.you.here || by != PLAYER && self.get(by).is_none() {
            return true;
        }
        let d = at - self.stands_at(by);
        d.x.hypot(d.z) < REACH && (-2.5..4.4).contains(&d.y)
    }

    // ------------------------------------------------------------------------------------ what is done with it

    /// A head, or a head on a trunk, is taken in both hands: off the ground, out of whatever it was put into, out of the bag.
    pub fn lift(&mut self, by: Id, id: Id) -> Result<(), String> {
        let p = self.soc.p(id);
        let Some(d) = p.droid.as_ref().filter(|_| p.alive()) else { return Err("There is nobody there who could be picked up.".into()) };
        let (name, from, mass) = (p.given.clone(), d.berth, d.mass());
        if by == id {
            return Err("Nobody picks themselves up.".into());
        }
        if d.go() != Go::Not {
            return Err(format!("{name} has something to stand on, and is standing on it."));
        }
        if !d.portable() {
            return Err(format!("{name} is more than anybody can lift."));
        }
        match from {
            Berth::Held(w) if w == by => return Ok(()),
            Berth::Held(w) | Berth::Bagged(w) if w != by => return Err(if w == PLAYER { format!("You have got hold of {name}.") } else { format!("{} has got hold of {name}.", self.soc.p(w).given) }),
            _ => {}
        }
        if let Some(o) = self.in_hand(by) {
            return Err(format!("{} is in {} hands already.", self.soc.p(o).given, if by == PLAYER { "your".to_string() } else { format!("{}'s", self.soc.p(by).given) }));
        }
        let q = self.soc.p(by);
        let hands = match &q.droid { Some(d) => d.able().hands as usize, None => q.body.arms().iter().filter(|a| **a > 0.3).count() };
        if hands == 0 {
            return Err(if by == PLAYER { "You would need a hand to do it with.".into() } else { format!("{} has no hands to do it with.", q.given) });
        }
        if mass > 36.0 + 85.0 * q.droid.as_ref().map_or(q.muscle, |d| d.able().lift) {
            return Err(format!("{name} is too heavy {}.", if by == PLAYER { "for you".to_string() } else { format!("for {}", q.given) }));
        }
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.whereabouts(id)), |a| a.pos);
        if from != Berth::Bagged(by) && !self.within_arms(by, at) {
            return Err(format!("{name} is out of reach."));
        }
        if by == PLAYER && !self.ticket_for(by, id, true) {
            return Err("There is no room left in the bag.".into());
        }
        self.put_android(id, Berth::Held(by), at);
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.pressed.is_some()) {
            // (whatever stood on them does not any more)
            self.unsettle(at, 1.6);
        }
        self.on_stage(id);
        let k = self.soc.p_mut(id).perch_mut();
        k.quiet = 0.0;
        self.events.push(Event::Sound { name: "cloth", at, loud: 0.35 });
        self.taken_up(by, id, from);
        Ok(())
    }
    /// They have come out of a bag, or off a shelf that nobody was looking at: here they are.
    pub(super) fn on_stage(&mut self, id: Id) {
        if self.at.contains_key(&id) {
            return;
        }
        let w = self.soc.whereabouts(id);
        let near = !self.you.here || (Vec3::from(w) - self.you.pos).length() < REACH_OF_EYES;
        if near && self.store.loaded(w[0] as i32, w[2] as i32) {
            self.embody(id);
        }
    }

    /// Put down where there is something to put it on: the floor, a table, the top of a wall.
    pub fn set_down(&mut self, by: Id, id: Id, at: Vec3, yaw: f32) -> Result<(), String> {
        self.carried_by(by, id)?;
        let name = self.soc.p(id).given.clone();
        if !at.is_finite() || !self.within_arms(by, at) {
            return Err("That is out of reach.".into());
        }
        let Some(mut l) = self.laid(id, at, yaw) else { return Err(format!("{name} has something to stand on.")) };
        l.fall.turn = Quat::from_rotation_y(yaw);
        let Some(at) = self.settled(&l, at) else { return Err(format!("There is no room for {name} there.")) };
        l.stand_at(at);
        self.lets_go_of(by, id, *l, at, 0.0);
        self.events.push(Event::Sound { name: "knock", at, loud: 0.25 });
        self.set_somewhere(by, id);
        Ok(())
    }
    /// Straight down onto the first thing that would hold it, if there is anything within a hand's breadth and nothing in the way.
    fn settled(&self, l: &Lay, at: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let (wide, tall) = (0.13, l.stone.high(l.fall.turn) - l.stone.low(l.fall.turn));
        let mut v = self.hard(&mut r, at + Vec3::Y * tall * 0.5, tall + 0.5);
        v.extend(self.blocks(at + Vec3::Y * tall * 0.5, tall + 0.5, None));
        let over = |b: &[f32; 6], y: f32| b[0] < at.x + wide && b[3] > at.x - wide && b[2] < at.z + wide && b[5] > at.z - wide && b[1] < y + tall - 0.02 && b[4] > y + 0.02;
        // (up out of whatever is there, if it is only a little; or it hangs in the air, and will come down by itself)
        let mut y = at.y;
        for _ in 0..4 {
            match v.iter().filter(|b| over(b, y)).map(|b| b[4]).max_by(f32::total_cmp) {
                Some(top) if top - at.y < 0.36 => y = top,
                Some(_) => return None,
                None => return Some(Vec3::new(at.x, y, at.z)),
            }
        }
        None
    }
    /// Out of somebody's hands, or their bag, as it is.
    fn lets_go_of(&mut self, by: Id, id: Id, mut l: Lay, at: Vec3, spin: f32) {
        self.ticket_for(by, id, false);
        self.soc.p_mut(id).yaw = l.yaw();
        self.soc.p_mut(id).perch_mut().turn = l.fall.turn.to_array();
        self.put_android(id, Berth::Free, at);
        self.on_stage(id);
        (l.was, l.rest, l.by, l.t, l.told) = (Berth::Free, false, by, 0.0, (l.pos(), l.fall.vel));
        l.fall.spin += Vec3::Y.cross(l.fall.vel) * spin;
        if let Some(a) = self.get_mut(id) {
            (a.pos, a.yaw, a.vel, a.anchored) = (l.told.0, l.yaw(), l.told.1, false);
            a.lie = Some(l.fall.lie());
            a.lay = Some(Box::new(l));
        }
        let now = self.soc.clock.t;
        let k = self.soc.p_mut(id).perch_mut();
        (k.by, k.since) = (by, now);
    }

    /// Set into a thing that has a place for it: a collar for a head, straps for a head on a trunk.
    pub fn put_in(&mut self, by: Id, id: Id, prop: u32, place: Option<u8>) -> Result<(), String> {
        self.carried_by(by, id)?;
        let near = self.stands_at(by);
        let name = self.soc.p(id).given.clone();
        let Some(q) = self.the_thing(prop, near) else { return Err("That is out of reach.".into()) };
        if let Some(b) = self.soc.p(id).droid.as_ref().and_then(|d| d.block()) {
            return Err(format!("{name} has no neck any more that a collar would close on. {} is {}, and can only be stood somewhere.", name, b.how.name()));
        }
        let trunk = self.soc.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some());
        let straps = berths::how_held(q.kind) == Some(Hold::Strapped);
        if berths::sockets(q.kind) == 0 && !straps {
            return Err(format!("{name} would not stay in that."));
        }
        if trunk != straps {
            return Err(if trunk { format!("There is only room for a head in it, and there is more to {name} than that.") } else { format!("There is nothing to strap {name} in by.") });
        }
        if !trunk && self.soc.p(id).droid.as_deref().is_some_and(|d| !berths::takes(q.kind, super::doing::head_size(d))) {
            return Err(format!("{name} is too wide for it. Somebody would have to take something off, and there is nothing left to take off."));
        }
        let Some(i) = self.room_in(&q, place) else { return Err("There is somebody in it.".into()) };
        let Some(m) = self.seat_in(&q, i, id) else { return Err(format!("{name} would not stay in that.")) };
        self.seated(by, id, &q, i, m);
        Ok(())
    }
    pub(super) fn seated(&mut self, by: Id, id: Id, q: &Prop, i: u8, m: Affine3A) {
        let (_, turn, at) = m.to_scale_rotation_translation();
        let f = turn * Vec3::NEG_Z;
        if by != 0 {
            self.ticket_for(by, id, false);
        }
        let now = self.soc.clock.t;
        {
            let p = self.soc.p_mut(id);
            p.yaw = yaw_of(f);
            let k = p.perch_mut();
            (k.turn, k.by, k.since) = (turn.to_array(), by, now);
        }
        self.put_android(id, Berth::Set(q.id, i), at);
        self.on_stage(id);
        if let Some(a) = self.get_mut(id) {
            (a.yaw, a.lie, a.anchored) = (yaw_of(f), Some(m), true);
            if let Some(l) = &mut a.lay {
                (l.fall, l.was, l.rest) = (Fall::new(at, turn), Berth::Set(q.id, i), false);
                l.told = (l.pos(), Vec3::ZERO);
                a.pos = l.told.0;
            }
        }
        if berths::make_of(q.kind).is_none() {
            self.events.push(Event::Sound { name: "click", at, loud: 0.5 });
        }
        self.put_to_use(by, id, q);
    }

    /// Out of the hands into the bag, where it is dark.
    pub fn stow(&mut self, by: Id, id: Id) -> Result<(), String> {
        self.carried_by(by, id)?;
        if let Some(q) = self.soc.p(id).droid.as_ref().and_then(|d| d.block()) {
            return Err(format!("There is no bag that {} goes into.", q.how.name()));
        }
        if by == PLAYER && !self.soc.p(by).bag.iter().any(|s| soul_of(Some(s)) == Some(id)) && !self.ticket_for(by, id, true) {
            return Err("There is no room left in the bag.".into());
        }
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Bagged(by)) {
            return Ok(());
        }
        if by == PLAYER && soul_of(self.soc.p(by).bag.slots.get(self.you.slot).and_then(|s| s.as_ref())) == Some(id) {
            // (away means away: it is not to be out again before the bag is shut, because its place on the belt is chosen still)
            self.heads.refused = Some(id);
        }
        let at = self.stands_at(by);
        self.put_android(id, Berth::Bagged(by), at);
        // (it is not nothing, to have a flap come down over one)
        let ph = self.soc.p_mut(id).pheno();
        let trust = self.soc.p(id).tie(by).map_or(0.0, |t| t.trust);
        if self.soc.p(id).wakeful() {
            let m = &mut self.soc.p_mut(id).mood;
            m.add("fear", (0.10 + 0.14 * ph.temper.neuro - 0.14 * trust).clamp(0.0, 0.4));
        }
        Ok(())
    }

    /// Thrown.
    pub fn hurl(&mut self, by: Id, id: Id, vel: Vec3) -> Result<(), String> {
        self.carried_by(by, id)?;
        let vel = if vel.is_finite() { vel.clamp_length_max(24.0) } else { Vec3::ZERO };
        let (from, yaw) = match self.shade(by) {
            Some(s) => (s.eye - Vec3::Y * 0.22, s.yaw),
            None if by == PLAYER && self.you.here => (self.you.eye - Vec3::Y * 0.22, self.you.yaw),
            None => (self.stands_at(by) + Vec3::Y * 1.3, self.soc.p(by).yaw),
        };
        // (not through the wall one is standing at)
        let store = self.store.clone();
        let d = vel.normalize_or(dir_of(yaw));
        let far = space::cast(&mut Reader::new(&store), from, d, 0.8, false).map_or(0.55, |h| (h.dist - 0.24).max(0.0));
        let Some(mut l) = self.laid(id, from, yaw) else { return Err(format!("{} is not to be thrown.", self.soc.p(id).given)) };
        let turn = Quat::from_rotation_y(yaw + std::f32::consts::PI);
        l.fall = Fall::new(Vec3::ZERO, turn);
        l.fall.at = from + d * far - turn * l.stone.heavy;
        l.fall.vel = vel + if by == PLAYER { self.you.vel } else { self.get(by).map_or(Vec3::ZERO, |a| a.vel) };
        let mut r = Rng::new(crate::rng::hash(self.soc.seed, &[id as i64, (self.time * 20.0) as i64, 0x7055]));
        l.fall.spin = Vec3::new(r.range(-1.0, 1.0), r.range(-2.0, 2.0), r.range(-1.0, 1.0)) * (0.4 + vel.length() * 0.15);
        let at = l.pos();
        self.lets_go_of(by, id, *l, at, 0.9);
        self.events.push(Event::Sound { name: "swish", at, loud: 0.4 });
        if vel.length() > 3.4 {
            self.done_to(by, id, super::plaint::Cue::Thrown, vel.length(), false);
        } else {
            self.set_somewhere(by, id);
        }
        Ok(())
    }

    /// A boot is put to a head that lies there. There is somebody in it.
    pub fn punt(&mut self, by: Id, id: Id, dir: Vec3) -> Result<(), String> {
        let p = self.soc.p(id);
        let name = p.given.clone();
        let Some(d) = p.droid.as_ref().filter(|_| p.alive()) else { return Err("There is nobody there.".into()) };
        if d.berth != Berth::Free {
            return Err(format!("{name} is not on the ground."));
        }
        if d.go() != Go::Not {
            return Err(format!("There is too much of {name} for that."));
        }
        if !self.soc.p(by).adult(&self.soc.clock) {
            return Err("No. Not that.".into());
        }
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.whereabouts(id)), |a| a.pos);
        if !self.within_arms(by, at) {
            return Err(format!("{name} is out of reach."));
        }
        let (trunk, mass) = (d.torso.is_some(), d.mass());
        let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::X);
        let speed = booted(self.soc.p(by).droid.as_ref().map_or(self.soc.p(by).muscle, |d| d.able().hit * 0.42), mass);
        self.on_stage(id);
        // (never quite in the middle)
        let off = (self.time * 7.3 + id as f32).sin();
        if let Some(a) = self.get_mut(id) {
            if let Some(l) = &mut a.lay {
                (l.by, l.t, l.rest) = (by, 0.0, false);
                l.met.clear();
                l.fall.still = 0.0;
                l.fall.vel += flat * speed + Vec3::Y * speed * 0.36;
                l.fall.spin += Vec3::Y.cross(flat) * speed * 1.7 + Vec3::Y * off * speed * 0.8;
                l.told.1 = l.fall.vel;
                a.vel = l.fall.vel;
            }
        }
        let class = self.soc.p(id).droid.as_ref().map_or(Class::Basic, |d| d.class());
        self.events.push(Event::Sound { name: clack(class, 6.0), at, loud: 0.8 });
        self.noises.push(Noise { at, loud: 12.0, by, dire: false, plea: Plea::None });
        // it is not nothing to the boot either
        if mass > 14.0 {
            let mut r = self.rng.fork("toe");
            self.soc.p_mut(by).hurt(Part::FootR, How::Blunt, (mass * 0.22).min(11.0), 0.2, &mut r);
            if by == PLAYER {
                self.events.push(Event::Hurt { part: Part::FootR, force: 0.15, how: How::Blunt });
            }
        }
        // (a kick is a blow before it is a journey)
        let mut r = self.rng.fork("boot");
        let part = if trunk { Part::Chest } else { Part::Head };
        let b = self.soc.p_mut(id).hurt(part, How::Blunt, 2.0 + speed * 0.7, 0.0, &mut r);
        self.events.push(Event::Strike { who: id, part, dir: flat, force: b.depth.max(0.2), how: How::Blunt, at });
        self.done_to(by, id, super::plaint::Cue::Kicked, speed, b.broke || b.severed || b.killed);
        if b.killed {
            self.kill(id, by, "a kick");
        }
        Ok(())
    }
    /// The same for a part that is nobody.
    pub fn punt_thing(&mut self, by: Id, at: usize, dir: Vec3) -> Result<(), String> {
        if !self.soc.p(by).adult(&self.soc.clock) {
            return Err("No. Not that.".into());
        }
        let muscle = self.soc.p(by).droid.as_ref().map_or(self.soc.p(by).muscle, |d| d.able().hit * 0.42);
        let Some(t) = self.things.get_mut(at) else { return Err("It is not there any more.".into()) };
        let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::X);
        let speed = booted(muscle, t.stack.mass()) * if t.stack.lump.as_ref().is_some_and(|l| l.limb.seat == Seat::Head) { 1.0 } else { 0.7 };
        t.vel = flat * speed + Vec3::Y * speed * 0.33;
        t.spin = Vec3::Y.cross(flat) * speed * 1.3 + Vec3::Y * speed * if t.id % 2 == 0 { 1.1 } else { -1.1 };
        (t.rest, t.age) = (false, t.age.min(2.0));
        let (at, class) = (t.pos, t.stack.lump.as_ref().map(|l| l.limb.class));
        self.events.push(Event::Sound { name: class.map_or("thud", |c| clack(c, 5.0)), at, loud: 0.7 });
        self.noises.push(Noise { at, loud: 10.0, by, dire: false, plea: Plea::None });
        Ok(())
    }

    /// A head is set on a body that has none, and is somebody with a body again. Whose it was is written on it, for whoever can
    /// read that; and the one who has it now can.
    pub fn crown(&mut self, by: Id, id: Id, at: usize) -> Result<(), String> {
        self.carried_by(by, id)?;
        let Some(t) = self.things.get(at) else { return Err("It is not there any more.".into()) };
        let Some(l) = t.stack.lump.as_deref().copied().filter(|l| l.limb.seat == Seat::Torso) else { return Err("There is no socket on that for a head.".into()) };
        let (pos, thing) = (t.pos, t.id);
        if !self.within_arms(by, pos) {
            return Err("That is out of reach.".into());
        }
        let d = self.soc.p_mut(id).droid.as_deref_mut().expect("it is being carried");
        d.fit(l, Seat::Torso).map_err(|w| w.text().to_string())?;
        let now = self.soc.clock.t;
        let d = self.soc.p_mut(id).droid.as_deref_mut().expect("it was a moment ago");
        d.remember(Past { when: now, what: Change::Fitted, seat: Some(Seat::Torso), limb: Some(l.limb), by });
        self.things.retain(|t| t.id != thing);
        self.ticket_for(by, id, false);
        // it lies as that lay, and gets up out of it, if there is anything on it to get up on
        let yaw = yaw_of(Vec3::new(self.stands_at(by).x - pos.x, 0.0, self.stands_at(by).z - pos.z));
        self.soc.p_mut(id).yaw = yaw;
        self.soc.p_mut(id).perch = None;
        let up = self.step_off(pos, 1, |q| (q - pos).length()).unwrap_or(pos);
        self.put_android(id, Berth::Free, up);
        self.on_stage(id);
        self.events.push(Event::Sound { name: "servo", at: pos, loud: 0.7 });
        self.has_a_body(by, id, &l);
        Ok(())
    }

    // ------------------------------------------------------------------------------------ nobody holds it any more

    /// Whatever somebody had in their hands that was a person is on the ground now, and going that way.
    pub(super) fn lets_fall(&mut self, by: Id, vel: Vec3) {
        let Some(id) = self.in_hand(by) else { return };
        self.drops(by, id, vel);
    }
    /// Out of their hands, or out of their bag: it falls from where it is.
    pub(super) fn drops(&mut self, by: Id, id: Id, vel: Vec3) {
        let from = self.get(id).and_then(|a| a.lay.as_deref().cloned()).filter(|l| matches!(l.was, Berth::Held(_)));
        let up = self.stands_at(by) + Vec3::Y * 0.9;
        let l = from.or_else(|| self.laid(id, up, self.soc.p(by).yaw).map(|l| *l));
        let Some(mut l) = l else {
            self.ticket_for(by, id, false);
            self.put_android(id, Berth::Free, up);
            return;
        };
        l.fall.vel = vel;
        let at = l.pos();
        self.lets_go_of(by, id, l, at, 1.2);
        if self.soc.p(id).wakeful() {
            self.cues(id, super::plaint::Cue::Dropped, 0);
        }
    }
    /// What it was set into is gone from under it.
    pub(super) fn falls_out(&mut self, id: Id, vel: Vec3) {
        let l = self.get(id).and_then(|a| a.lay.as_deref().cloned());
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.whereabouts(id)), |a| a.pos);
        let l = l.or_else(|| self.laid(id, at, self.soc.p(id).yaw).map(|l| *l));
        match l {
            Some(mut l) => {
                l.fall.vel = vel;
                let at = l.pos();
                let by = self.soc.p(id).perch.as_ref().map_or(0, |k| k.by);
                self.lets_go_of(0, id, l, at, 1.0);
                self.soc.p_mut(id).perch_mut().by = by;
                self.cues(id, super::plaint::Cue::FellOut, 0);
            }
            None => self.put_android(id, Berth::Free, at),
        }
    }
    /// The ground has changed about there: whatever lies near it looks whether it still lies on something.
    pub(super) fn unsettle(&mut self, at: Vec3, r: f32) {
        for t in self.things.iter_mut().filter(|t| t.rest && (t.pos - at).length_squared() < r * r) {
            t.rest = false;
        }
        for a in self.live.iter_mut().flatten().filter(|a| a.lay.is_some() && (a.pos - at).length_squared() < r * r) {
            if let Some(l) = a.lay.as_mut().filter(|l| l.was == Berth::Free) {
                (l.rest, l.fall.still) = (false, 0.0);
            }
        }
    }

    // ------------------------------------------------------------------------------------ and those that are nobody

    /// Arms, legs, trunks and empty heads, as long as they have not come to lie. (Everything else that is dropped falls as a lump
    /// does: `loose`.)
    pub(super) fn strewn(&mut self, dt: f32) {
        if self.you.here && self.you.vel.length_squared() > 0.25 {
            // (one does not always look where one is going)
            let (me, v) = (self.you.pos, self.you.vel);
            for t in self.things.iter_mut().filter(|t| t.rest && t.stack.lump.is_some() && (t.pos.y - me.y).abs() < 0.5) {
                let d = Vec3::new(t.pos.x - me.x, 0.0, t.pos.z - me.z);
                if d.length_squared() < 0.16 && d.dot(v) > 0.0 {
                    (t.rest, t.still) = (false, 0.0);
                }
            }
        }
        if !self.things.iter().any(|t| !t.rest && t.stack.lump.is_some()) {
            return;
        }
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        for i in 0..self.things.len() {
            let t = &self.things[i];
            let Some(l) = t.stack.lump.as_deref().copied().filter(|_| !t.rest) else { continue };
            if !self.store.loaded(t.pos.x as i32, t.pos.z as i32) {
                continue;
            }
            let s = Stone::part(&l);
            let turn = t.turn.map(|q| q.0).unwrap_or_else(|| {
                // (as it happened to come off)
                let k = t.id as f32 * 2.399;
                Quat::from_rotation_y(t.yaw) * Quat::from_rotation_x((k * 1.7).sin() * 1.2) * Quat::from_rotation_z((k * 0.9).cos() * 1.2)
            });
            let mut f = Fall { at: t.pos - Vec3::Y * s.low(turn), turn, vel: t.vel, spin: t.spin, still: t.still };
            let (pos, class, fresh) = (f.at, l.limb.class, t.turn.is_none());
            if fresh && f.spin == Vec3::ZERO {
                f.spin = Vec3::Y.cross(f.vel) * 1.1;
            }
            let far = s.reach() + f.vel.length() * dt + 0.2;
            let mut boxes = self.hard(&mut r, pos, far);
            boxes.extend(self.blocks(pos, far, Some(t.id)));
            let posts: Vec<Post> = self.near(pos, 2.2).filter(|q| !q.kept && q.vel.length() > 0.4).map(|q| Post { id: q.id, at: q.pos, vel: q.vel, wide: q.wide * 0.6, tall: q.tall }).collect();
            let mut knocks = vec![];
            let done = {
                let mut water = |p: Vec3| fast()[block_id(r.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)) as usize].kind == Kind::Liquid;
                tumble(&s, &mut f, &mut Round { boxes: &boxes, posts: &posts, wet: &mut water }, dt, &mut knocks)
            };
            let t = &mut self.things[i];
            (t.pos, t.turn, t.vel, t.spin, t.still, t.rest) = (f.at + Vec3::Y * s.low(f.turn), Some((f.turn, -s.low(f.turn))), f.vel, f.spin, f.still, done);
            if let Some(k) = knocks.first().filter(|k| k.speed > 1.3) {
                self.events.push(Event::Sound { name: clack(class, k.speed), at: k.at, loud: (k.speed * 0.09).clamp(0.12, 0.9) });
            }
        }
    }

    // ------------------------------------------------------------------------------------ seen to, a little at a time

    /// Whoever is carried, and whoever has been put somewhere: is it still as it was?
    pub(super) fn mind_heads(&mut self, dt: f32) {
        self.mind_your_hands();
        // whatever has been dug away, or put there, since the last time: does it all still lie on something?
        let from = if self.heads.read > self.events.len() { 0 } else { self.heads.read };
        let v: Vec<Vec3> = self.events[from..].iter().filter_map(|e| match e { Event::Block { x, y, z } => Some(Vec3::new(*x as f32 + 0.5, *y as f32 + 0.5, *z as f32 + 0.5)), _ => None }).collect();
        self.heads.read = self.events.len();
        for at in v {
            self.unsettle(at, 2.2);
        }
        self.heads.t -= dt;
        if self.heads.t <= 0.0 {
            self.heads.t = 0.5;
            self.nobody_is_lost();
            self.mind_riders();
        }
        // what stood under somebody a moment ago has been taken away: put down again somewhere near, or gone for good
        for (prop, at, _) in std::mem::take(&mut self.heads.adrift) {
            let there = self.the_thing(prop, at);
            for (i, id) in self.whoever_is_in(prop) {
                match there.as_ref().and_then(|q| self.seat_in(q, i, id)) {
                    Some(m) => {
                        // (moved along with it)
                        let to = Vec3::from(m.translation);
                        self.soc.p_mut(id).at = to.into();
                        if let Some(a) = self.get_mut(id) {
                            a.pos = to;
                            if let Some(l) = &mut a.lay {
                                l.rest = false;
                                l.told.0 = to;
                                l.stand_at(to);
                            }
                        }
                    }
                    // (whoever is in there for good is taken along with it, wherever it goes)
                    None if self.soc.goes_with_it(id) => self.leaves_the_stage(id),
                    None => {
                        let mut r = self.rng.fork("adrift");
                        self.falls_out(id, Vec3::new(r.range(-0.9, 0.9), 0.3, r.range(-0.9, 0.9)));
                    }
                }
            }
        }
        self.mind_attended(dt);
        self.mind_doing(dt);
    }

    /// What is in the player's hand is what the belt says is in it: whoever's ticket that is comes out of the bag, and goes back into
    /// it when the hand goes on to something else.
    fn mind_your_hands(&mut self) {
        let mine = self.soc.borne_by(PLAYER);
        if mine.is_empty() {
            return;
        }
        if self.you.here {
            // (the books have the player where they last had them. Whoever is in their bag is wherever that is)
            self.soc.people[PLAYER as usize].at = self.you.pos.into();
        }
        if !self.you.here || !self.soc.p(PLAYER).alive() {
            return;
        }
        let bag = &self.soc.p(PLAYER).bag;
        let now = soul_of(bag.slots.get(self.you.slot).and_then(|s| s.as_ref())).filter(|i| mine.contains(i));
        let held = self.in_hand(PLAYER);
        if held == now || now.is_some() && now == self.heads.refused {
            return;
        }
        self.heads.refused = None;
        if let Some(h) = held {
            // (and if its ticket has gone astray it is written again: it is not the ticket that counts)
            if self.stow(PLAYER, h).is_err() {
                self.drops(PLAYER, h, Vec3::ZERO);
            }
        }
        if let Some(n) = now {
            if let Err(e) = self.lift(PLAYER, n) {
                // (said once, and not twenty times a second)
                self.heads.refused = Some(n);
                self.toast(Tone::Warn, e);
            }
        }
    }

    /// Whoever carried it is dead, or gone, or never was: then it lies there. Tickets for people who are somewhere else are not
    /// worth anything. And what nobody is in any more is a thing.
    fn nobody_is_lost(&mut self) {
        let carried: Vec<(Id, Id)> = self.soc.heads.with.iter().flat_map(|(w, v)| v.iter().map(move |h| (*w, *h))).collect();
        for (w, h) in carried {
            let gone = !self.soc.p(w).alive() || self.soc.p(w).prone() || w as usize >= self.soc.people.len();
            if gone && self.soc.p(h).droid.as_ref().is_some_and(|d| d.berth.bearer() == Some(w)) {
                self.drops(w, h, Vec3::ZERO);
            } else if w != PLAYER && self.get(w).is_none() && self.get(h).is_some() {
                // (whoever has it has gone out of sight, and it with them. It does not hang in the air behind them)
                self.dismiss(h);
            }
        }
        let stray: Vec<Id> = self.soc.p(PLAYER).bag.iter().filter_map(|s| soul_of(Some(s))).filter(|h| self.soc.p(*h).droid.as_ref().is_none_or(|d| d.berth.bearer() != Some(PLAYER)) || !self.soc.p(*h).alive()).collect();
        for h in stray {
            self.soc.ticket_gone(PLAYER, h);
        }
        for i in 0..self.live.len() {
            let Some(a) = self.live[i].as_deref().filter(|a| a.lay.is_some()) else { continue };
            let (id, at) = (a.id, a.pos);
            if self.soc.p(id).alive() || self.time < self.heads.gone.get(&id).copied().unwrap_or(0.0) {
                continue;
            }
            // (there is nobody left in it. What lies there is a shell, and whoever wants it may have it)
            let turn = a.lay.as_ref().map(|l| l.fall.turn);
            if let Some(Berth::Set(q, i)) = self.soc.p(id).droid.as_deref().map(|d| d.berth) {
                if let Some(q) = self.the_thing(q, at) { self.does(&q, i, "torn", 0, 0.0, Vec3::ZERO); }
            }
            if let Some(d) = self.soc.p(id).droid.as_deref().cloned() {
                let mut v = vec![Lump::from(crate::droid::Limb { soul: 0, ..d.head })];
                if let Some(t) = d.torso {
                    v.push(Lump { limb: t, on: d.limbs, pressed: None });
                }
                for l in v {
                    self.drop_at(Stack::part(l), at + Vec3::Y * 0.02, Vec3::ZERO);
                    if let Some(t) = self.things.last_mut().filter(|t| t.stack.lump.as_ref().is_some_and(|l| l.limb.seat == Seat::Head)) {
                        // (it lies as it lay, as high as that brings the middle of it)
                        t.turn = turn.map(|q| (q, -Stone::part(&l).low(q)));
                    }
                }
            }
            self.at.remove(&id);
            self.live[i] = None;
            self.soc.live.remove(&id);
        }
    }

    /// Something that somebody may be in has been taken out of the world (`lift_prop`): at the end of the step it is seen whether it
    /// was only moved.
    pub(super) fn taken_away(&mut self, q: &Prop) {
        // (and whatever stood on it, or lay against it, looks what it is lying on now)
        self.unsettle(q.pos.into(), 1.8);
        if berths::sockets(q.kind) > 0 || berths::holds_body(q.kind) {
            self.not_there_any_more(q.id);
            if !self.whoever_is_in(q.id).is_empty() {
                self.heads.adrift.push((q.id, q.pos.into(), self.time));
            }
        }
    }
}

/// How far off somebody who has only just been brought out of a bag can be and still be seen.
const REACH_OF_EYES: f32 = 90.0;

/// How fast it leaves the boot of somebody as strong as that, when it is as heavy as this.
fn booted(muscle: f32, mass: f32) -> f32 {
    (5.2 + 3.4 * muscle.clamp(0.0, 1.4)) * (9.0 / (3.5 + mass)).min(1.35).powf(0.8)
}

/// What it sounds like when a head of that sort meets something hard.
pub(super) fn clack(c: Class, speed: f32) -> &'static str {
    match c {
        Class::Nandroid if speed > 7.5 => "glass",
        Class::Nandroid | Class::Fembot => "knock",
        Class::Basic if speed < 3.0 => "knock",
        Class::Basic | Class::Labor => "metal",
        Class::Misc => "rattle",
    }
}

/// What the stage keeps about heads from one step to the next, and does not write down.
#[derive(Default)]
pub struct Minding {
    pub(super) t: f32,
    /// furniture that has just been taken out from under somebody, and where it stood
    pub(super) adrift: Vec<(u32, Vec3, f32)>,
    /// when those there is nobody left in may be taken for things
    pub(super) gone: FxHashMap<Id, f32>,
    /// until when nobody on a shelf says anything of their own accord
    pub(super) hush: f32,
    /// whose turn it is to be looked in on
    pub(super) turn: usize,
    pub(super) round: f32,
    /// who stays in the bag, though it is their place on the belt that is chosen: put away on purpose, or not to be got out
    pub(super) refused: Option<Id>,
    /// how much of what has happened has been looked through for holes in the ground
    pub(super) read: usize,
    /// signals with somebody in them: may one cross, and until when
    pub(super) signals: FxHashMap<u32, super::attended::Signal>,
    /// what everything that runs on a head is about just now
    pub(super) busy: super::doing::Busy,
}

/// What somebody means to do with a head that has nobody to carry it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bear {
    /// put a boot to it
    Kick,
    /// take it home
    Home,
    /// into a thing that has a place for one: which, and which of its places
    Into(u32, u8),
    /// to a house where they give money for such things
    Sell(Place),
    /// at the side of the road, out of the way
    Aside,
    /// onto a heap of others: which
    Heap(u32),
    /// give it to somebody whose it is; 0: to the house it belongs to
    Return(Id),
    /// only say something to it, and go on
    Word,
}

#[cfg(test)]
pub mod tests {
    use super::super::handle::tests::room;
    use super::super::hands::{Aim, Verb};
    use super::super::item::{Bag, COAL};
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::Limb;
    use crate::time::{DAY, HOUR};
    use crate::world::block::{AIR, STONE, WATER};
    use crate::world::props::p;

    /// So many seconds for whoever is on the stage, with eyes and ears, and nobody else.
    pub fn go_on(st: &mut Stage, secs: f32) {
        for _ in 0..(secs / 0.05).round() as i32 {
            st.glance_for_test();
            for (to, m) in std::mem::take(&mut st.mail) {
                st.deliver(to, m);
            }
            let n = std::mem::take(&mut st.noises);
            for i in 0..st.live.len() {
                let Some(mut a) = st.live[i].take() else { continue };
                st.notice(&mut a, &n, 0.05);
                st.live[i] = Some(a);
            }
            st.sit_in_loud(0.05);
            st.mind_heads(0.05);
        }
        st.glance_for_test();
    }
    /// Only a head, lying there.
    pub fn head(st: &mut Stage, c: Class, at: Vec3) -> Id {
        let id = one(&mut st.soc, c);
        st.soc.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        st.soc.refit(id);
        st.put_android(id, Berth::Free, at);
        st.embody(id);
        assert!(st.get(id).is_some_and(|a| a.lay.is_some() && a.put && a.lie.is_some()), "a head by itself lies there");
        id
    }
    /// Somebody grown, who was born, standing there.
    pub fn somebody(st: &mut Stage, at: Vec3, not: &[Id]) -> Id {
        let c = st.soc.clock;
        let id = (20..9000).find(|i| !not.contains(i) && { let q = st.soc.p(*i); q.alive() && !q.made() && q.adult(&c) && q.role != Role::Stock && !q.role.law() && q.home.is_some() && q.body.gait() > 0.8 && q.body.arms().iter().all(|a| *a > 0.8) }).expect("somebody");
        st.put_here(id, at);
        id
    }
    pub fn put_prop(st: &mut Stage, k: u16, at: Vec3, yaw: f32) -> Prop {
        st.stand_prop(Prop { id: 0, kind: k, pos: at.into(), yaw, culture: 5, tier: 2, seed: 9, fill: 0.0, owner: 0 });
        let id = st.next_prop;
        st.the_thing(id, at).expect("it stands there")
    }
    fn lay(st: &Stage, id: Id) -> Lay {
        st.get(id).and_then(|a| a.lay.as_deref().cloned()).expect("it lies there")
    }

    /// Kicked across a yard it rolls, and stops, and lies on whichever side of itself is down. It sees from there. It is still lying like
    /// that when one comes back.
    #[test]
    fn a_head_rolls_and_comes_to_rest_and_lies_as_it_lies() {
        let mut st = Stage::new(world(5), floor());
        let mut sides = FxHashSet::default();
        for (k, c) in Class::ALL.into_iter().enumerate() {
            let from = Vec3::new(4.5, 64.0, 4.5 + 5.0 * k as f32);
            let id = head(&mut st, c, from);
            let who = somebody(&mut st, from - Vec3::X * 0.8, &[]);
            go_on(&mut st, 0.8);
            let l = lay(&st, id);
            assert!(l.rest && l.up().y > 0.99 && (l.fall.at.y - 64.0).abs() < 0.02, "{c:?} stands on its neck until somebody does something about it: {:?}", l.fall);
            st.punt(who, id, Vec3::X).expect("a boot");
            st.dismiss(who);
            let mut far = 0.0f32;
            let mut was = lay(&st, id).fall;
            for _ in 0..260 {
                go_on(&mut st, 0.05);
                let a = st.get(id).expect("there");
                let l = a.lay.as_ref().expect("lies");
                // (what the screen is told is where it is, and it does not jump about)
                assert!(a.lie == Some(l.fall.lie()) && a.stance == Stance::Stand && a.pos.is_finite());
                assert!((l.fall.at - was.at).length() < 0.9 && l.fall.at.y > 63.9, "{:?}", l.fall);
                far = far.max((a.pos - from).length());
                was = l.fall;
            }
            let l = lay(&st, id);
            // (a boot sends porcelain across a yard. What weighs as much as a sack of coal it moves by a hand's breadth, and is the worse for it)
            let kg = st.soc.p(id).droid.as_ref().expect("made").mass();
            assert!(l.rest && far > if kg < 14.0 { 1.4 } else { 0.04 }, "{c:?} of {kg:.0} kg got {far:.2} m, and {}", if l.rest { "lies" } else { "is still rolling" });
            let a = st.get(id).expect("there");
            assert!((a.pos.y - 64.0).abs() < 0.03 && (a.eye().y - 64.0) < 0.45, "{c:?}: {} {}", a.pos, a.eye());
            // (its eyes are where its face is, and go no further round than eyes go)
            assert!(a.look().angle_between(l.face()) < 0.95, "{c:?}");
            let q = st.soc.p(id);
            let k = q.perch.as_ref().and_then(|k| k.turned()).expect("it has been written down");
            assert!(k.dot(l.fall.turn).abs() > 0.9999 && (Vec3::from(q.at) - a.pos).length() < 0.02);
            assert!(q.memory.iter().any(|m| m.act == Deed::Hit && m.by == who && m.to == id), "it knows who that was");
            let d = k.inverse() * Vec3::NEG_Y;
            sides.insert((d.x.round() as i32, d.y.round() as i32, d.z.round() as i32));
            // ---- away, and back
            let at = a.pos;
            st.dismiss(id);
            st.soc.advance(st.soc.clock.t + 3.0 * HOUR);
            st.embody(id);
            go_on(&mut st, 0.5);
            let m = lay(&st, id);
            assert!(m.fall.turn.dot(l.fall.turn).abs() > 0.999 && (st.get(id).expect("back").pos - at).length() < 0.05, "it has been turned over");
            st.dismiss(id);
        }
        assert!(sides.len() > 1, "they all lie alike: {sides:?}");
    }

    /// Down a stair every step is a knock, and every knock costs something: porcelain more than plate.
    #[test]
    fn kicked_down_a_stair() {
        let mut st = Stage::new(world(5), floor());
        for z in 0..10 {
            for x in -8..8 {
                for y in 64..(70 - (x + 1).clamp(0, 6)) {
                    space::put(&st.store, x, y, z, STONE);
                }
            }
        }
        let mut cost = vec![];
        for c in [Class::Nandroid, Class::Labor] {
            let id = head(&mut st, c, Vec3::new(-0.6, 70.0, 4.5));
            st.make_good(id);
            let who = somebody(&mut st, Vec3::new(-1.5, 70.0, 4.5), &[]);
            // (somebody who has carried coal)
            st.soc.p_mut(who).muscle = 1.2;
            go_on(&mut st, 0.6);
            let was = st.soc.p(id).droid.as_ref().expect("made").head;
            st.events.clear();
            st.punt(who, id, Vec3::X).expect("a boot");
            if c == Class::Labor {
                // (it weighs as much as a sack of coal: a boot does not move that very far, and it may stay lying on any of these steps, which
                // are a yard high and a yard deep. Somebody picks it up and throws it, then, until it is down there)
                go_on(&mut st, 2.0);
                let at = st.get(id).expect("there").pos;
                assert!(at.x > -0.58 && was.mass() > 14.0, "{} kg went to {at}", was.mass());
                for _ in 0..6 {
                    let at = st.get(id).expect("there").pos;
                    if at.y < 64.1 {
                        break;
                    }
                    st.dismiss(who);
                    st.put_here(who, Vec3::new(at.x.floor() + 0.5, at.y.round(), at.z + 0.8));
                    st.lift(who, id).expect("with both hands");
                    go_on(&mut st, 0.5);
                    st.hurl(who, id, Vec3::new(3.4, 1.0, 0.0)).expect("over the edge");
                    st.dismiss(who);
                    go_on(&mut st, 5.0);
                }
            }
            st.dismiss(who);
            go_on(&mut st, 14.0);
            let l = lay(&st, id);
            let a = st.get(id).expect("there");
            assert!(l.rest && (a.pos.y - 64.0).abs() < 0.05 && a.pos.x > 5.0, "{c:?} lies at {}, {:?}", a.pos, l.rest);
            let heard = st.events.iter().filter(|e| matches!(e, Event::Sound { name, .. } if *name == clack(c, 3.0) || *name == clack(c, 9.0))).count();
            assert!(heard >= 3, "{c:?} comes down {heard} steps");
            assert!(st.events.iter().filter(|e| matches!(e, Event::Say { who, .. } if *who == id)).count() >= 1, "and says nothing");
            let now = st.soc.p(id).droid.as_ref().expect("made").head;
            cost.push((was.grade as f32 + was.sound()) - (now.grade as f32 + now.sound()));
            assert!(st.soc.p(id).mood.fear + a.heat.fear > 0.0);
            st.dismiss(id);
        }
        assert!(cost[0] > cost[1] && cost[0] > 0.0, "{cost:?}");
    }

    /// In the bag it goes where one goes: over land, into a file and out of it, and when whoever had the bag is dead it is lying there.
    #[test]
    fn in_the_bag_over_a_journey_a_save_and_a_death() {
        let mut st = room();
        let id = head(&mut st, Class::Fembot, Vec3::new(5.5, 64.0, 4.5));
        go_on(&mut st, 0.4);
        st.you.slot = 3;
        assert!(st.lift(PLAYER, 0).is_err() && st.lift(PLAYER, PLAYER).is_err());
        st.lift(PLAYER, id).expect("up");
        let berth = |st: &Stage| st.soc.p(id).droid.as_ref().expect("made").berth;
        let ticket = |st: &Stage| st.soc.p(PLAYER).bag.slots.iter().position(|s| soul_of(s.as_ref()) == Some(id));
        assert!(berth(&st) == Berth::Held(PLAYER) && ticket(&st) == Some(3) && st.in_hand(PLAYER) == Some(id));
        assert!(st.soc.p(PLAYER).bag.slots[3].as_ref().is_some_and(|s| s.locked()));
        go_on(&mut st, 1.0);
        // (before one's chest, and it looks back at one)
        let a = st.get(id).expect("in hand");
        assert!((a.pos - st.you.pos).length() < 1.6 && a.pos.y > 64.7 && lay(&st, id).face().dot(dir_of(st.you.yaw)) < -0.5, "{} {}", a.pos, lay(&st, id).face());
        // ---- the hand goes on to something else, and it is in the dark
        st.you.slot = 0;
        go_on(&mut st, 0.1);
        assert!(berth(&st) == Berth::Bagged(PLAYER) && st.get(id).is_none() && ticket(&st) == Some(3));
        // ---- a long way off
        st.you.pos = Vec3::new(36.5, 64.0, -30.5);
        st.you.eye = st.you.pos + Vec3::Y * 1.6;
        go_on(&mut st, 0.2);
        st.soc.advance(st.soc.clock.t + 9.0 * HOUR);
        assert!((Vec3::from(st.soc.whereabouts(id)) - st.you.pos).length() < 0.01 && st.soc.p(id).wakeful());
        // ---- written down and read
        let text = serde_json::to_string(&(st.soc.p(id), &st.soc.p(PLAYER).bag)).expect("written");
        let (q, bag): (Person, Bag) = serde_json::from_str(&text).expect("read");
        assert!(q.perch == st.soc.p(id).perch && q.droid == st.soc.p(id).droid && bag.slots.iter().any(|s| soul_of(s.as_ref()) == Some(id)));
        // ---- out again
        st.you.slot = 3;
        go_on(&mut st, 0.1);
        assert!(berth(&st) == Berth::Held(PLAYER) && st.get(id).is_some());
        st.you.slot = 1;
        go_on(&mut st, 0.1);
        // ---- and nobody carries anything when they are dead
        st.soc.die(PLAYER, "a test", 0);
        go_on(&mut st, 4.0);
        let l = lay(&st, id);
        assert!(berth(&st) == Berth::Free && ticket(&st).is_none() && l.rest && (l.pos() - st.you.pos).length() < 5.0 && (l.pos().y - 64.0).abs() < 0.05, "{:?} {}", berth(&st), l.pos());
        assert!(st.soc.p(id).alive());
    }
    /// Whoever takes up somebody else's life has their own bag and nobody else's; and the head is where it was.
    #[test]
    fn it_does_not_go_along_into_another_life() {
        let mut st = room();
        let id = head(&mut st, Class::Basic, Vec3::new(5.5, 64.0, 4.5));
        let other = somebody(&mut st, Vec3::new(12.5, 64.0, 4.5), &[]);
        st.lift(PLAYER, id).expect("up");
        go_on(&mut st, 0.2);
        st.soc.die(PLAYER, "a test", 0);
        st.dismiss(other);
        st.inhabit(other);
        st.soc.index();
        st.you.pos = Vec3::new(12.5, 64.0, 4.5);
        st.you.eye = st.you.pos + Vec3::Y * 1.6;
        go_on(&mut st, 3.0);
        assert!(st.soc.p(PLAYER).bag.iter().all(|s| soul_of(Some(s)).is_none()) && st.in_hand(PLAYER).is_none());
        let q = st.soc.p(id);
        assert!(q.alive() && q.droid.as_ref().is_some_and(|d| d.berth == Berth::Free) && (Vec3::from(q.at) - Vec3::new(4.5, 64.0, 4.5)).length() < 4.0, "{:?} {:?}", q.at, q.droid.as_ref().map(|d| d.berth));
    }

    /// What they are in is broken, or carried off, or moved along: they are on the ground; or they are where it is now.
    #[test]
    fn the_furniture_goes_from_under_it() {
        let mut st = room();
        let q = put_prop(&mut st, p::HEAD_SHELF, Vec3::new(4.5, 64.0, 2.5), std::f32::consts::PI);
        let v: Vec<Id> = (0..3).map(|k| head(&mut st, Class::ALL[k], Vec3::new(3.5 + k as f32, 64.0, 5.5))).collect();
        for (k, id) in v.iter().enumerate() {
            st.lift(PLAYER, *id).expect("up");
            st.put_in(PLAYER, *id, q.id, Some(k as u8 + 1)).expect("in");
            assert!(st.in_hand(PLAYER).is_none());
        }
        assert_eq!(st.whoever_is_in(q.id), v.iter().enumerate().map(|(k, id)| (k as u8 + 1, *id)).collect::<Vec<_>>());
        go_on(&mut st, 0.6);
        for (k, id) in v.iter().enumerate() {
            let l = lay(&st, *id);
            assert!((l.fall.at - Vec3::from(berths::placed(&q, k as u8 + 1).translation)).length() < 1e-3 && l.rest, "{:?}", l.fall);
            assert!(st.shade(*id).is_some_and(|s| s.kept && (s.pos.y - 64.0).abs() < 0.1), "one stands on the floor to talk to it");
        }
        // (a place that is taken is taken; and the next is not)
        let w = head(&mut st, Class::Misc, Vec3::new(4.5, 64.0, 5.5));
        st.lift(PLAYER, w).expect("up");
        st.put_in(PLAYER, w, q.id, Some(1)).expect("somewhere else in it");
        assert!(st.whoever_is_in(q.id).iter().any(|(i, id)| *id == w && *i != 1));
        // ---- the floor is taken away under the rack: it stands a metre further down, and so do they
        let (x, z) = (4, 2);
        for dx in -3..=3 { for dz in -2..=2 { space::put(&st.store, x + dx, 62, z + dz, STONE); } }
        st.soc.p_mut(PLAYER).bag = Bag::sized(36);
        for dx in -3..=3 { for dz in -2..=2 { if (dx, dz) != (0, 0) { st.smash((x + dx, 63, z + dz), 0, false); } } }
        st.smash((x, 63, z), 0, false);
        go_on(&mut st, 0.3);
        let m = st.the_thing(q.id, Vec3::new(4.5, 63.0, 2.5)).expect("the same rack");
        assert!(m.pos[1] < 63.5);
        for (k, id) in v.iter().enumerate() {
            assert!((lay(&st, *id).fall.at - Vec3::from(berths::placed(&m, k as u8 + 1).translation)).length() < 1e-2, "{:?} {}", lay(&st, *id).fall.at, m.pos[1]);
        }
        // ---- and now somebody takes the rack
        assert!(st.lift_prop(m.id, 0, 0).is_some());
        go_on(&mut st, 6.0);
        for id in v.iter().chain([&w]) {
            let (q, l) = (st.soc.p(*id), lay(&st, *id));
            assert!(q.alive() && q.droid.as_ref().is_some_and(|d| d.berth == Berth::Free) && l.rest && l.pos().y < 64.05, "{:?} at {}", q.droid.as_ref().map(|d| d.berth), l.pos());
        }
        assert!(st.whoever_is_in(q.id).is_empty());
    }

    /// Two people have seen the same head. One of them has it now, and the other has to live with that. Nobody has half of it, and it is
    /// not in two places.
    #[test]
    fn two_people_want_the_same_head() {
        let mut st = Stage::new(world(5), floor());
        let id = head(&mut st, Class::Nandroid, Vec3::new(8.5, 64.0, 8.5));
        let a = somebody(&mut st, Vec3::new(4.5, 64.0, 8.5), &[]);
        let b = somebody(&mut st, Vec3::new(13.0, 64.0, 8.5), &[a]);
        go_on(&mut st, 0.2);
        for w in [a, b] {
            let i = st.at[&w];
            let mut l = st.live[i].take().expect("there");
            l.plan.clear();
            assert!(st.means_to(&mut l, id, Bear::Home));
            st.live[i] = Some(l);
        }
        let mut had = FxHashSet::default();
        for _ in 0..400 {
            go_on(&mut st, 0.05);
            if let Some(Berth::Held(w)) = st.soc.p(id).droid.as_ref().map(|d| d.berth) {
                had.insert(w);
                assert!([a, b].contains(&w) && st.in_hand(w) == Some(id) && st.soc.borne_by(w) == [id]);
            }
        }
        assert_eq!(had.len(), 1, "{had:?}");
        let w = *had.iter().next().expect("one of them");
        let other = if w == a { b } else { a };
        assert!(st.in_hand(other).is_none() && !st.get(other).is_some_and(|o| o.plan.iter().any(|p| matches!(p, Step::Bear { .. }))), "the other is still after it");
        // whoever has it has it still when nobody is looking; and by and by it is somewhere
        st.dismiss(id);
        st.dismiss(w);
        st.dismiss(other);
        let home = st.soc.p(w).home.map(|h| (h.town, h.lot));
        // (some have a word with it first, for an evening or two: `Bear::Word`)
        for _ in 0..15 {
            st.soc.advance(st.soc.clock.t + DAY);
        }
        let q = st.soc.p(id);
        assert!(q.droid.as_ref().is_some_and(|d| d.berth.bearer() != Some(w)), "they have carried it about for a fortnight");
        assert!(q.home.is_some() && home.is_some());
    }

    /// Nobody under age does that. Not when they are told to, not when they are angry, and not when nobody is looking.
    #[test]
    fn no_child_puts_a_boot_to_anybody() {
        let mut st = Stage::new(world(5), floor());
        let id = head(&mut st, Class::Nandroid, Vec3::new(8.5, 64.0, 8.5));
        let c = st.soc.clock;
        let kids: Vec<Id> = (20..9000).filter(|i| st.soc.p(*i).alive() && !st.soc.p(*i).made() && !st.soc.p(*i).adult(&c)).take(12).collect();
        let mut r = Rng::new(3);
        for k in &kids {
            st.soc.p_mut(*k).mood.anger = 1.0;
            for _ in 0..200 {
                let w = st.soc.designs_on(*k, id, r.chance(0.5), &mut r);
                assert!(!matches!(w, Some(Bear::Kick | Bear::Sell(_) | Bear::Into(..))), "{w:?}");
            }
            assert!(st.punt(*k, id, Vec3::X).is_err());
        }
        assert!(kids.len() == 12 && st.soc.p(id).memory.iter().all(|m| m.act != Deed::Hit));
        // (whereas there are some who are grown)
        let grown: Vec<Id> = (20..9000).filter(|i| st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).adult(&c)).take(300).collect();
        // (a few would on any day of the week, and a good many when they are beside themselves)
        let mut would = |anger: f32| grown.iter().filter(|g| { st.soc.p_mut(**g).mood.anger = anger; (0..20).any(|_| st.soc.designs_on(**g, id, true, &mut r) == Some(Bear::Kick)) }).count();
        let (calm, wild) = (would(0.0), would(1.0));
        assert!((3..120).contains(&calm) && wild > calm && wild < 280, "{calm} and {wild} of {} would", grown.len());
    }

    /// A body lies there with nobody on it, and there is somebody who has none. One of them gets up.
    #[test]
    fn it_has_a_body_again() {
        let mut st = room();
        let id = head(&mut st, Class::Nandroid, Vec3::new(5.5, 64.0, 4.5));
        let other = one(&mut st.soc, Class::Basic);
        let trunk = st.soc.p_mut(other).droid.as_mut().expect("made").take(Seat::Torso).expect("a body");
        let whole = trunk.on.iter().all(|l| l.is_some());
        st.drop_at(Stack::part(trunk), Vec3::new(4.5, 64.6, 2.8), Vec3::ZERO);
        let thing = st.next_thing;
        go_on(&mut st, 3.0);
        st.lift(PLAYER, id).expect("up");
        go_on(&mut st, 0.3);
        let a = Aim::Thing { id: thing, dist: 1.8 };
        assert!(whole && st.verbs(&a).first() == Some(&Verb::On), "{:?}", st.verbs(&a));
        st.enact(Verb::On, &a);
        let q = st.soc.p(id);
        let d = q.droid.as_ref().expect("made");
        assert!(d.go() == Go::Walk && !q.put() && d.berth == Berth::Free && d.torso.is_some_and(|t| t.class == Class::Basic) && d.class() == Class::Nandroid);
        assert!(d.past.iter().any(|p| p.what == Change::Fitted && p.by == PLAYER) && q.perch.is_none());
        assert!(st.things.iter().all(|t| t.id != thing) && st.in_hand(PLAYER).is_none() && st.soc.p(PLAYER).bag.iter().all(|s| soul_of(Some(s)).is_none()));
        go_on(&mut st, 3.0);
        assert!(st.get(id).is_some_and(|a| a.lay.is_none() && a.lie.is_none() && !a.put && a.eye().y > 65.0), "it stands on its own feet");
        assert!(st.soc.p(id).tie(PLAYER).is_some_and(|t| t.like > 0.2));
    }

    /// An arm that has come off lies along the ground. It can be kicked, and slides, and nobody has it in their bag for having walked
    /// over it.
    #[test]
    fn loose_limbs_lie_where_they_are() {
        let mut st = room();
        let l = Lump::from(Limb::new(Class::Fembot, 0, Seat::ArmL, 3));
        st.drop_at(Stack::part(l), Vec3::new(4.5, 65.4, 4.9), Vec3::new(0.6, 0.0, 0.0));
        st.drop_at(Stack::new(COAL, 1), Vec3::new(4.5, 64.5, 4.6), Vec3::ZERO);
        let id = st.next_thing - 1;
        for _ in 0..80 {
            st.loose(0.05);
            st.strewn(0.05);
        }
        let i = st.things.iter().position(|t| t.id == id).expect("it lies there still");
        assert!(st.things[i].rest && st.things.len() == 1, "the coal has been swept up, and the arm has not");
        let (at, lo, hi) = st.things[i].lies().expect("it has a size");
        let long = at.transform_vector3(Vec3::Y * (hi.y - lo.y)).normalize();
        let low = (0..8).map(|k| at.transform_point3(Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z })).y).fold(f32::MAX, f32::min);
        assert!(long.y.abs() < 0.3 && (63.9..64.1).contains(&low), "{long} {low}");
        assert_eq!(st.verbs(&Aim::Thing { id, dist: 1.0 }), [Verb::Take, Verb::Kick]);
        let was = st.things[i].pos;
        st.you.look = Vec3::X;
        st.enact(Verb::Kick, &Aim::Thing { id, dist: 1.0 });
        for _ in 0..160 {
            st.strewn(0.05);
        }
        let t = &st.things[i];
        assert!(t.rest && t.pos.x > was.x + 0.5 && (t.pos.y - 64.0).abs() < 0.05, "{} -> {}", was, t.pos);
    }

    /// Whoever has somebody in their hands and is knocked down has nobody in their hands. Whoever is hit very hard in a lamp is not in the
    /// lamp any more.
    #[test]
    fn what_is_dropped_falls() {
        let mut st = Stage::new(world(5), floor());
        let id = head(&mut st, Class::Basic, Vec3::new(5.5, 64.0, 5.5));
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 5.5), &[]);
        go_on(&mut st, 0.2);
        st.lift(who, id).expect("up");
        go_on(&mut st, 0.6);
        let w = st.get(who).expect("there");
        assert!(lay(&st, id).pos().y > 64.6 && st.in_hand(who) == Some(id), "{} {:?}: {} at {} means to {:?}, {:?}", lay(&st, id).pos(), st.soc.p(id).droid.as_ref().expect("made").berth, st.soc.p(who).name(), w.pos, w.plan, w.react);
        let club = super::super::item::Arm { how: How::Heavy, damage: 40.0, reach: 1.5, pace: 1.0, ..super::super::item::Arm::BARE };
        st.wound(who, 0, 0.7, 0.0, &club, 1.0, Vec3::X);
        assert!(st.in_hand(who).is_none());
        // (nobody is to pick it up again while it is being looked at: whoever has had somebody in their hands may well do that)
        st.dismiss(who);
        go_on(&mut st, 6.0);
        let l = lay(&st, id);
        assert!(l.rest && (l.pos().y - 64.0).abs() < 0.05, "{} {:?}", l.pos(), st.soc.p(id).droid.as_ref().expect("made").berth);
        // ---- on a shelf
        let q = put_prop(&mut st, p::HEAD_SHELF, Vec3::new(8.5, 64.0, 8.5), 0.0);
        let by = somebody(&mut st, Vec3::new(8.5, 64.0, 7.0), &[who]);
        st.put_android(id, Berth::Free, Vec3::new(8.5, 64.0, 7.4));
        go_on(&mut st, 0.3);
        st.lift(by, id).expect("up");
        st.put_in(by, id, q.id, None).expect("in");
        go_on(&mut st, 0.3);
        st.wound(id, by, 0.9, 0.0, &club, 1.0, Vec3::NEG_X);
        st.dismiss(by);
        go_on(&mut st, 6.0);
        // (the end of its neck is a hand's breadth up, if it lies on a side of itself)
        let l = lay(&st, id);
        assert!(!st.soc.p(id).alive() || st.whoever_is_in(q.id).is_empty() && l.rest && l.pos().y < 64.3, "{} {:?} {}", l.pos(), st.soc.p(id).droid.as_ref().expect("made").berth, l.rest);
    }

    /// Porcelain floats. Plate does not. And water gets in at the neck of nobody who is only wet.
    #[test]
    fn into_the_canal() {
        let mut st = Stage::new(world(5), floor());
        for x in 0..12 { for z in 0..12 { for y in 61..64 { space::put(&st.store, x, y, z, if y == 61 { STONE } else { WATER }); } } }
        for x in -1..13 { for y in 61..64 { for z in [-1, 12] { space::put(&st.store, x, y, z, STONE); } } }
        for z in -1..13 { for y in 61..64 { for x in [-1, 12] { space::put(&st.store, x, y, z, STONE); } } }
        let up: Vec<f32> = [Class::Nandroid, Class::Labor].into_iter().map(|c| {
            let id = head(&mut st, c, Vec3::new(6.5, 64.6, 6.5));
            go_on(&mut st, 9.0);
            assert!(st.soc.p(id).alive());
            let y = lay(&st, id).top();
            st.dismiss(id);
            y
        }).collect();
        assert!(up[0] > 63.7 && up[1] < 62.7, "{up:?}");
        let _ = AIR;
    }

    /// There is a rack with heads on it, and there are people about. Nobody is kept off the stage by a head.
    #[test]
    fn a_shelf_of_heads_keeps_nobody_out() {
        let mut st = room();
        let mut v = vec![];
        for r in 0..7 {
            // (they look out into the room, where everybody is)
            let q = put_prop(&mut st, p::HEAD_SHELF, Vec3::new(2.5 + 3.0 * r as f32, 64.0, 12.5), 0.0);
            for i in 0..berths::sockets(q.kind) as u8 {
                let id = head(&mut st, Class::ALL[(r + i as usize) % 5], Vec3::new(2.5 + 3.0 * r as f32, 64.0, 10.5));
                let m = st.seat_in(&q, i, id).expect("a place");
                st.seated(0, id, &q, i, m);
                v.push(id);
            }
        }
        assert!(v.len() >= 40);
        st.most = 5;
        let ids: Vec<Id> = { let c = st.soc.clock; (20..9000).filter(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && q.adult(&c) }).take(5).collect() };
        for (k, i) in ids.iter().enumerate() {
            st.put_here(*i, Vec3::new(2.5 + 2.0 * k as f32, 64.0, 2.5));
        }
        st.muster();
        assert!(ids.iter().all(|i| st.get(*i).is_some()) && v.iter().all(|i| st.get(*i).is_some()));
        // nor does it send anybody home, to be fetched back in the same breath as somebody who knows nothing of what has been said
        let at = std::mem::replace(&mut st.you.pos, Vec3::new(4.5, 64.0, -60.0));
        st.live.iter_mut().flatten().for_each(|a| a.fumble = 0.77);
        (st.muster(), st.muster());
        assert!(ids.iter().chain(&v).all(|i| st.get(*i).is_some_and(|a| a.fumble == 0.77)), "somebody has been sent off and fetched again");
        st.you.pos = at;
        // half a minute of it: they look about them, somebody says something, and nobody shouts everybody else down. (When they have got over
        // being put there, one like the other, all in one moment)
        go_on(&mut st, 9.0);
        st.events.clear();
        let mut most = 0;
        for _ in 0..600 {
            go_on(&mut st, 0.05);
            most = most.max(v.iter().filter(|i| st.get(**i).is_some_and(|a| a.say.is_some())).count());
        }
        let said = st.events.iter().filter(|e| matches!(e, Event::Say { who, .. } if v.contains(who))).count();
        assert!((3..60).contains(&said) && most <= 6, "{said} things said, {most} at once");
        assert!(v.iter().filter(|i| st.get(**i).is_some_and(|a| !a.seen.is_empty())).count() > 20, "they do not see anybody");
        assert!(v.iter().all(|i| st.soc.p(*i).droid.as_ref().is_some_and(|d| d.berth.fixed())));
    }
}
