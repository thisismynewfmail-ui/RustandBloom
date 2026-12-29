//! Those who work in a great house and are no dolls: whoever rides on a rail of their own, with their head in the hood; what goes along the Line and taps; what is under the plates one walks on; and the outside of the cabin, which is one of
//! them as well. And the looking-glass that some of those who are dolls have for a face.
//!
//! Where somebody rides is known to the simulation (`life/mill/riders.rs`), in four numbers; here it is worked out for every picture, and they are turned to whoever it is about as that one stands in that picture. What taps goes where
//! the simulation has said that it taps, and how it gets there is its own affair. What is under the floor nobody has said anything about: it is wherever somebody walks ([`Under`]).

use crate::great;
use crate::mill::Kind;
use crate::works::{light_of, Here, Moment, WAY};
use bloom_core::life::mill::look::Seen;
use bloom_core::life::mill::riders::{self, Rider};
use bloom_core::life::mill::staff_seen::Tapping;
use bloom_core::body::face::{FaceLook, FaceState};
use bloom_core::color::Canvas;
use bloom_core::life::person::Id;
use bloom_core::world::chunk::Reader;
use bloom_mill::body::{Body, J};
use bloom_mill::flow::Ms;
use bloom_mill::rig::{Frame, Pose};
use bloom_mill::station::{self, foreman, tapper, underfoot};
use glam::{Affine3A, Quat, Vec3};
use godot::prelude::*;
use std::sync::Arc;

// ------------------------------------------------------------------------------------------ whoever rides

/// So fast one of them turns to somebody else, radians a second.
const TURNS: f32 = 1.5;
/// How high over the floor their rail is, as a rule: so high up one looks for whoever stands under them.
const HIGH: f32 = 5.9;

/// One that goes along a rail of its own, as it was in the last picture.
#[derive(Clone, Copy, Default)]
pub struct Ride {
    yaw: Option<f32>,
    /// where it is on its rail, how fast it goes, and how far down it would have to reach; and whom it is about, in its own room
    pub now: station::Rides,
}
impl Ride {
    /// Is that one of them?
    pub fn of(make: &str) -> Option<Ride> {
        riders::rides(make).then(Ride::default)
    }
    /// So much higher than a floor their own room is.
    pub fn high(&self) -> f32 {
        HIGH
    }
    /// Where it is in this picture: from its own room into the world. Nothing, if nobody has said anything of it.
    pub fn goes(&mut self, h: &Here, id: &str, m: &Moment) -> Option<Affine3A> {
        let r = h.look.them.riders.iter().find(|r| r.id == id)?;
        let house = h.room.inverse();
        let ms = (h.now * 1000.0).max(0.0) as Ms;
        let face = face_of(m, r.whom).map(|f| house.transform_point3(f));
        let room = riders::room_of_a_rider(h.house, r, ms, face)?;
        let want = { let z = room.transform_vector3(Vec3::NEG_Z); (-z.x).atan2(-z.z) };
        // (they do not look round in no time: whoever it was about before is let go of slowly)
        let yaw = match self.yaw { Some(y) => { let d = (want - y + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; y + d.clamp(-TURNS * m.dt, TURNS * m.dt) } None => want };
        self.yaw = Some(yaw);
        let at = h.room * Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), room.translation.into());
        let (run, speed) = r.is_at(ms);
        let whom = face.map(|f| at.inverse().transform_point3(h.room.transform_point3(f)));
        self.now = station::Rides { speed, run, down: whom.map_or(3.0, |w| -w.y), whom };
        Some(at)
    }
}
/// Where somebody's face is just now, in the world, as they are drawn.
fn face_of(m: &Moment, id: Id) -> Option<Vec3> {
    if id == 0 { return None; }
    let (b, room) = (m.cast.bodies.get(&id)?, m.cast.milled.get(&id)?.room);
    Some(room.transform_point3(b.at(J::Head).transform_point3(Vec3::new(0.0, 0.10, -0.12))))
}
/// Somebody as they hang there in something else, in the room of whoever has come to them: it is they that are combed, and not somebody who would hang there.
pub fn beside(id: Option<Id>, m: &Moment, back: &Affine3A) -> Option<Body> {
    let id = id?;
    let (b, h) = (m.cast.bodies.get(&id)?, m.cast.milled.get(&id)?);
    Some(b.moved(*back * h.room))
}

// ------------------------------------------------------------------------------------------ what goes along the Line, and under the floor

/// One that taps, as it stands in this picture.
struct Tapper {
    no: u8,
    /// in the house's own room: where it is, and which way it looks
    at: Vec3,
    yaw: f32,
    fast: f32,
    ran: f32,
    /// at whose frame it was last, and for how long it has been with this one
    tok: u32,
    t: f32,
    heard: f32,
    pose: Option<Pose>,
    frame: Frame,
    seen: f32,
    lit: usize,
}
/// What is under the plates: four of them, each on its own storey, a step behind whoever walks there.
struct Low {
    at: Vec3,
    /// where somebody has trodden, and how long ago that is; and how long they have stood still
    trod: Vec<(Vec3, f32)>,
    still: f32,
    was: Vec3,
    clock: f32,
    pose: Option<Pose>,
    frame: Frame,
    up: bool,
}
/// All of these in one house.
#[derive(Default)]
pub struct Them {
    tappers: Vec<Tapper>,
    low: Option<Low>,
    /// the outside of the cabin: how far each lid is shut, and which window he looks out of
    pose: Option<Pose>,
    frame: Frame,
    seen: f32,
    tick: u32,
}
/// Numbers on the sheet, beside those of the ways.
const TAPS: u64 = 0x7A00_0000;
const LOW: u64 = 0x7B00_0000;
const FOREMAN: u64 = 0x7C00_0000;
/// How far off one of these is still to be seen, metres.
const TAPPER_SEEN: f32 = 30.0;

impl Them {
    /// After people have been drawn, once in every picture.
    pub fn show(&mut self, h: &Here, m: &mut Moment) {
        self.tick = self.tick.wrapping_add(1);
        self.taps(h, m);
        self.goes_under(h, m);
        self.looks_out(h, m);
    }
    /// One has gone too far away for all of it.
    pub fn leaves(&mut self) {
        *self = Them::default();
    }
    fn taps(&mut self, h: &Here, m: &mut Moment) {
        let all: &[Tapping] = &h.look.them.taps;
        let house = h.room.inverse();
        let dt = m.dt.min(0.1) * h.pace.clamp(0.0, 1.5);
        self.tappers.retain(|t| all.iter().any(|x| x.no == t.no));
        for x in all {
            // ---- where the one hangs with whom it is: that is where it goes, on the rail, an arm's length before their frame
            let Some((face, id)) = h.look.ways.iter().flat_map(|w| w.on.iter()).find(|p| p.1.tok == x.tok).and_then(|p| if let Seen::Soul(id) = p.1.is { Some((face_of(m, id)?, id)) } else { None }) else { continue };
            let b = m.cast.bodies.get(&id).zip(m.cast.milled.get(&id));
            let Some((b, held)) = b else { continue };
            let seat = held.room * b.at(J::Chest);
            // (they look the way they go; it hangs behind their left ear, on the same rail)
            let ahead = house.transform_vector3(seat.transform_vector3(Vec3::NEG_Z)).with_y(0.0).normalize_or(Vec3::Z);
            let f = house.transform_point3(face);
            let rail = f.y + station::hanger::SEAT * 0.5 + 0.35;
            let want = Vec3::new(f.x, rail.max(f.y + 1.0), f.z) - ahead * 0.92;
            let k = match self.tappers.iter().position(|t| t.no == x.no) {
                Some(k) => k,
                None => { self.tappers.push(Tapper { no: x.no, at: want - ahead * 1.5, yaw: 0.0, fast: 0.0, ran: 0.0, tok: x.tok, t: 0.0, heard: -1.0, pose: None, frame: Frame::default(), seen: 9.0, lit: 0 }); self.tappers.len() - 1 }
            };
            let t = &mut self.tappers[k];
            if t.tok != x.tok { (t.tok, t.t, t.heard) = (x.tok, 0.0, -1.0); }
            let far = t.at.distance(want);
            // (over there in a second or two; and once it is there it goes along with them)
            let fast = if far > 0.12 { (far * 3.4).clamp(0.25, 2.6) } else { far / dt.max(1e-3) };
            let step = (want - t.at).clamp_length_max(fast * dt.max(1e-4));
            t.at += step;
            t.fast += (fast.min(2.6) - t.fast) * (1.0 - (-dt * 7.0).exp());
            t.ran += step.length();
            if far < 0.35 || t.t > 0.0 { t.t += dt; }
            let to = f - t.at;
            let yaw = (-to.x).atan2(-to.z);
            let d = (yaw - t.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            t.yaw += d * (1.0 - (-dt * 8.0).exp());
            // ---- to be seen, or only to be heard
            let world = h.room.transform_point3(t.at);
            let dist = world.distance(m.eye);
            let tap = tapper::round(t.t / 1.165, x.tok, x.answers, m.clock);
            let b = t.t / 1.165;
            for (n, (at, _, loud)) in tapper::TAPS.into_iter().enumerate() {
                // (the last of them is for whoever has said nothing)
                if n == 4 && x.answers.is_some() || !(t.heard < at && at <= b) || dist > 26.0 { continue; }
                m.heard.push(("arm.mill.tick", world, 0.5 * loud, 1.0 + 0.04 * (x.no as f32 % 5.0 - 2.0)));
            }
            t.heard = b;
            if self.tick % 6 == x.no as u32 % 6 { if dist < TAPPER_SEEN && (dist < 6.0 || m.shows(world)) { t.seen = 0.0; } else { t.seen += m.dt * 6.0; } }
            let key = WAY | h.no << 32 | TAPS | x.no as u64;
            if t.seen > 1.2 || dist > TAPPER_SEEN + 4.0 { if let Some(n) = m.floor.node(key) { if n.is_visible() { n.set_visible(false); } } continue; }
            let at = h.room * Affine3A::from_rotation_translation(Quat::from_rotation_y(t.yaw), t.at);
            let kind = Kind { make: "tapper", variant: 0, house: great::black(h.house), long: 100 };
            if !m.floor.put(key, kind, at, m.on, false) { continue; }
            if let Some(n) = m.floor.node(key) { if !n.is_visible() { n.set_visible(true); } }
            let Some(rig) = m.floor.rig(key) else { continue };
            let pose = t.pose.get_or_insert_with(|| rig.still());
            rig.still_into(pose);
            (pose.now, pose.rate) = (m.clock, 1.0);
            tapper::taps(&rig, pose, &tapper::Tap { run: t.ran, ..tap });
            rig.solve_into(pose, &[], &mut t.frame);
            m.floor.pose(key, pose, &t.frame);
            let q = &mut Reader::new(m.store);
            let n = m.floor.light_some(key, t.lit, 6, &mut |p| crate::heads::round_it(q, p));
            t.lit = if t.lit + 6 >= n { 0 } else { t.lit + 6 };
        }
    }
    /// Whoever walks over the plates has it under them: it taps their steps back, a step late; and when they stand still for long it puts a finger to their sole.
    fn goes_under(&mut self, h: &Here, m: &mut Moment) {
        let you = h.room.inverse().transform_point3(m.you.pos);
        // (under the galleries, that is: where there is a storey under the street, and one stands on it)
        let floor = bloom_mill::plan::floors(h.house).iter().map(|f| *f as f32 + 1.0).find(|f| (you.y - f).abs() < 0.35 && *f < 0.5);
        let key = WAY | h.no << 32 | LOW;
        let Some(top) = floor.filter(|_| m.you.here && !h.look.them.riders.is_empty()) else {
            if self.low.take().is_some() { if let Some(n) = m.floor.node(key) { n.set_visible(false); } }
            return;
        };
        let dt = m.dt.min(0.1) * h.pace.clamp(0.0, 1.5);
        let low = self.low.get_or_insert_with(|| Low { at: Vec3::new(you.x, top, you.z), trod: vec![], still: 0.0, was: you, clock: 0.0, pose: None, frame: Frame::default(), up: false });
        low.clock += dt;
        for t in &mut low.trod { t.1 += dt; }
        low.trod.retain(|t| t.1 < 3.0);
        // (a step is a step: every seventy centimetres)
        if low.was.with_y(0.0).distance(you.with_y(0.0)) > 0.72 { low.was = you; low.trod.push((Vec3::new(you.x, top, you.z), 0.0)); low.still = 0.0; } else { low.still += dt; }
        // (whoever is loose there has it under them before anybody else)
        let heel = h.look.them.loose.iter().find(|x| x.2).and_then(|x| m.cast.told(x.0)).map(|p| h.room.inverse().transform_point3(p.pos)).filter(|p| (p.y - top).abs() < 0.6);
        let after = heel.unwrap_or_else(|| low.trod.iter().filter(|t| t.1 > underfoot::LATE).map(|t| t.0).next_back().unwrap_or(low.at));
        let d = (after - low.at).with_y(0.0);
        low.at += d.clamp_length_max(2.4 * dt);
        low.at.y = top;
        let at = h.room * Affine3A::from_translation(low.at);
        let kind = Kind { make: "underfoot", variant: 0, house: great::black(h.house), long: 100 };
        if !m.floor.put(key, kind, at, m.on, false) { return; }
        if let Some(n) = m.floor.node(key) { if !n.is_visible() { n.set_visible(true); } }
        let Some(rig) = m.floor.rig(key) else { return };
        let to = at.inverse();
        let trod: Vec<underfoot::Trod> = low.trod.iter().map(|t| underfoot::Trod { at: to.transform_point3(h.room.transform_point3(t.0)), ago: t.1 }).collect();
        // (whoever stands still for long has their two soles over it; and whoever is loose is had by the heel)
        let stands = heel.unwrap_or(you);
        let sole = |x: f32| to.transform_point3(h.room.transform_point3(Vec3::new(stands.x + x, top, stands.z)));
        let under = underfoot::after_them(&trod, (heel.is_some() || low.still > 1.0).then(|| (if heel.is_some() { 9.0 } else { low.still }, [sole(-0.11), sole(0.11)])), heel.is_some() as u8 as f32, low.clock);
        let pose = low.pose.get_or_insert_with(|| rig.still());
        rig.still_into(pose);
        (pose.now, pose.rate) = (m.clock, 1.0);
        underfoot::lies(&rig, pose, &under);
        rig.solve_into(pose, &[], &mut low.frame);
        m.floor.pose(key, pose, &low.frame);
        // (one hears it: one's own step, a little later, and from below)
        for t in &low.trod { if t.1 >= underfoot::LATE && t.1 - dt < underfoot::LATE { m.heard.push(("arm.mill.fingers", h.room.transform_point3(t.0) - Vec3::Y * 0.25, 0.34, 0.9)); } }
        let q = &mut Reader::new(m.store);
        m.floor.light(key, &mut |p| crate::heads::round_it(q, p + Vec3::Y * 0.6));
        low.up = true;
    }
    /// The cabin over the middle of the hall, from outside: six windows with a lid to each, and he looks out of whichever there is something to be seen from.
    fn looks_out(&mut self, h: &Here, m: &mut Moment) {
        if !great::is(h.house) { return; }
        let Some(q) = h.plan.machines.iter().find(|q| q.id == "control") else { return };
        let at = h.room * q.at;
        let mid: Vec3 = at.translation.into();
        let key = WAY | h.no << 32 | FOREMAN;
        if self.tick % 8 == 3 { let p = mid + Vec3::Y * 2.0; let d = p.distance(m.eye); if d < 80.0 && (d < 14.0 || m.shows(p + (m.eye - p).normalize_or(Vec3::Y) * 7.0)) { self.seen = 0.0; } else { self.seen += m.dt * 8.0; } }
        if self.seen > 1.5 { if let Some(n) = m.floor.node(key) { if n.is_visible() { n.set_visible(false); } } return; }
        let kind = Kind { make: "foreman", variant: 0, house: great::black(h.house), long: 100 };
        if !m.floor.put_under(key, kind, at, None, light_of(h), m.on, false) { return; }
        if let Some(n) = m.floor.node(key) { if !n.is_visible() { n.set_visible(true); } }
        let Some(rig) = m.floor.rig(key) else { return };
        let to = at.inverse();
        // (whoever stands out there and is looked at, or whoever is loose; else he goes from window to window, by the clock)
        let eye = to.transform_point3(m.eye);
        let loose = h.look.them.loose.first().and_then(|x| m.cast.told(x.0)).map(|p| to.transform_point3(p.pos + Vec3::Y));
        let pose = self.pose.get_or_insert_with(|| rig.still());
        rig.still_into(pose);
        (pose.now, pose.rate) = (m.clock, 1.0);
        foreman::watches(&rig, pose, loose.or((eye.length() > 9.0 && eye.length() < 46.0 && m.you.here).then_some(eye)), loose.is_some(), m.clock);
        rig.solve_into(pose, &[], &mut self.frame);
        m.floor.pose(key, pose, &self.frame);
    }
}

// ------------------------------------------------------------------------------------------ the glass

/// Whose face it is that is in somebody's glass now, or is worn: for whoever paints that face (`rig.rs`).
#[derive(Clone)]
pub struct Worn {
    of: Id,
    look: Arc<FaceLook>,
    face: FaceState,
    /// how clearly it is to be seen: it stays, after they have gone, and goes slowly
    much: f32,
}
impl Worn {
    /// The same in the next picture: whose it is by now, and how that one looks at this moment, if anybody can see it. Nobody's: nothing.
    pub fn next(was: Option<Worn>, of: Id, seen: Option<(FaceLook, FaceState)>, dt: f32) -> Option<Worn> {
        if of == 0 { return None; }
        match (was, seen) {
            (Some(w), Some((_, face))) if w.of == of => Some(Worn { face, much: (w.much + dt * 1.6).min(1.0), ..w }),
            (_, Some((look, face))) => Some(Worn { of, look: Arc::new(look), face, much: 0.35 }),
            // (the last one is in it still, as they looked last; it takes a minute until there is only somebody in it)
            (Some(w), None) => Some(Worn { much: (w.much - dt / 60.0).max(0.30), ..w }),
            (None, None) => None,
        }
    }
    /// Another picture of it has another number.
    pub fn key(&self) -> u64 {
        self.face.key().rotate_left(21) ^ (self.of as u64) << 9 ^ (self.much * 12.0) as u64
    }
    /// What that looks like on whoever wears it.
    pub fn on(&self, mine: &FaceLook, st: &FaceState) -> Option<Canvas> {
        bloom_core::droid::staff::worn(mine, st, &self.look, &self.face, self.much)
    }
}

// ------------------------------------------------------------------------------------------ to try them out

/// Those who ride, as machines of the trial hall: each at the beginning of its rail.
pub fn stand_there(house: u8) -> Vec<bloom_core::civ::own::mill::course::Machine> {
    if !with_staff() { return vec![]; }
    riders::rails(house).iter().map(|r| {
        let at = Affine3A::from_translation(r.points[0]);
        let make = r.id.split('.').next().unwrap_or(r.id);
        let long = if r.id == "tuner" { if great::black(house) == 1 { 3.6 } else { 5.0 } } else { 1.0 };
        bloom_core::civ::own::mill::course::Machine { id: r.id, make, floor: 0, bay: 0, at, dir: 0, spec: station::Spec { variant: station::variant(r.id), long, house: great::black(house) }, places: vec![], desk: at }
    }).collect()
}
fn with_staff() -> bool {
    static WITH: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("WITH").is_ok_and(|w| w.split(',').any(|w| w == "staff")));
    *WITH
}
/// For the trial hall (`mill_hall.rs`), in which there is nobody who decides anything: those who ride go to and fro on their rails before whoever hangs nearest, and those that tap have somebody each. `on`: who hangs on which way,
/// in the house's own room.
pub fn tried(house: u8, now: f64, on: &[(u32, Id, Vec3)]) -> bloom_core::life::mill::staff_seen::Them {
    let mut them = bloom_core::life::mill::staff_seen::Them::default();
    if !with_staff() { return them; }
    for (k, x) in riders::STARS.iter().enumerate() {
        let Some(rail) = riders::rail(house, x.id) else { continue };
        // (half a minute with each; and then the next one who hangs by their rail)
        let slot = (now / 30.0 + k as f64 * 0.37).floor();
        let near = |slot: f64| -> (f32, Id) {
            let mut v: Vec<(f32, Id)> = on.iter().filter_map(|p| { let (s, off) = rail.nearest(p.2); (off < 3.0 && (1.2..5.6).contains(&(rail.at(s).0.y - p.2.y))).then_some((s, p.1)) }).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if v.is_empty() { (rail.long() * (0.5 + 0.5 * (slot * 1.7).sin()) as f32, 0) } else { v[slot.rem_euclid(v.len() as f64) as usize] }
        };
        let ((from, _), (to, whom)) = (near(slot - 1.0), near(slot));
        them.riders.push(Rider { id: x.id.into(), place: x.place, who: 0, nights: 60, from, to, since: ((slot - k as f64 * 0.37) * 30_000.0).max(0.0) as Ms, whom, fed: 0.5, ..Rider::default() });
    }
    for no in 0..16u8 {
        if on.is_empty() { break; }
        let long = 9.0;
        let slot = (now / long + no as f64 * 0.31).floor();
        let k = ((no as f64 * on.len() as f64 / 16.0) + slot * 1.0) as usize % on.len();
        them.taps.push(Tapping { no, tok: on[k].0, since: ((slot - no as f64 * 0.31) * long * 1000.0).max(0.0) as Ms, answers: (slot as i64 % 4 != 0).then_some(1.8) });
    }
    them
}
