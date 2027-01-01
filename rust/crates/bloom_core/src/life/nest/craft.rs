//! What they came in, and still go about in at night. It lies on the round place in the yard, and rises when somebody has been thought of ([`Society::sends_the_craft`]): it goes over there, hangs over whoever that is,
//! and lets a light down on them. What stands in that light goes up in it, whether there is a roof between or not. Then it comes back, no faster than somebody can run who has seen it, lies down again, and one of the
//! Drovers walks whoever has come with it to a cage, on a lead.
//!
//! It is reckoned in the nest's own room, like everything of theirs, wherever it is; and as long as it is out the nest goes on at every step, whoever is looking.

use super::{At, Caste, Form, Held, Nest};
use crate::civ::own::nest::numbers::PAD;
use crate::civ::own::nest::{plan, walk};
use crate::life::person::Id;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::tidings::Tone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// How high over the ground it goes, and how high it hangs over somebody; metres.
const CRUISES: f32 = 32.0;
const HANGS: f32 = 13.5;
/// How fast it goes out, and how fast it comes back with somebody.
const OUT: f32 = 15.0;
const BACK: f32 = 7.2;
/// How long somebody is on their way up, and how many there is room for.
pub const LIFTS: f32 = 7.0;
pub const SEATS: usize = 6;
/// So far from the middle of its light somebody is still in it.
const LIGHT: f32 = 3.2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leg {
    /// it lies there
    #[default]
    Home,
    Rise,
    Fly,
    /// it hangs over somebody, and finds them
    Seek,
    /// they are on their way up
    Lift,
    Back,
    Land,
    /// it lies there, and they are walked out of it one after another
    Empty,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Craft {
    /// where its middle is, in the nest's own room; which way it looks, and how fast it goes
    pub at: [f32; 3],
    pub yaw: f32,
    pub vel: [f32; 3],
    pub leg: Leg,
    /// seconds of this leg
    pub t: f32,
    /// whom it is to fetch, the next one last; and whom it has
    pub prey: Vec<Id>,
    pub aboard: Vec<Id>,
    /// somebody has sent for them by name: then it does not come back without
    pub asked: bool,
    /// whom it was last over: where they stood when the light found them
    pub from: [f32; 3],
}
impl Default for Craft {
    fn default() -> Craft {
        Craft { at: [PAD.0, 2.6, PAD.1], yaw: 0.0, vel: [0.0; 3], leg: Leg::Home, t: 0.0, prey: vec![], aboard: vec![], asked: false, from: [0.0; 3] }
    }
}
impl Craft {
    pub fn is_out(&self) -> bool {
        self.leg != Leg::Home
    }
    /// Is it on its way home, with somebody in it?
    pub fn brings(&self) -> bool {
        matches!(self.leg, Leg::Back | Leg::Land | Leg::Empty) && !self.aboard.is_empty()
    }
    /// How bright its light is that it lets down, 0 .. 1.
    pub fn beam(&self) -> f32 {
        match self.leg { Leg::Seek => (self.t / 1.5).min(1.0), Leg::Lift => (1.0 - (self.t - LIFTS) / 0.8).clamp(0.0, 1.0), _ => 0.0 }
    }
    /// How brightly the rest of it shines.
    pub fn glows(&self) -> f32 {
        match self.leg { Leg::Home => 0.12, Leg::Empty | Leg::Land => 0.6, _ => 1.0 }
    }
}

impl Society {
    /// It is to fetch these. Says why not, if not.
    pub fn sends_the_craft(&mut self, nest: u16, prey: Vec<Id>, asked: bool) -> Result<(), String> {
        let ok: Vec<Id> = prey.into_iter().filter(|id| self.has_a_line(*id)).collect();
        if ok.is_empty() { return Err("There is nobody there whom they would take.".into()) }
        let Some(n) = self.nest_mut(nest) else { return Err("There is no nest there.".into()) };
        if n.room() == 0 { return Err("They have no room for anybody.".into()) }
        // (it burns stones; and if there are none it stays where it is)
        if !asked && !n.craft.is_out() && !n.fuels() { return Err("They have not enough stones for it to burn.".into()) }
        let c = &mut n.craft;
        if asked { c.prey.extend(ok); c.asked = true; } else { c.prey = ok; }
        c.prey.dedup();
        if c.leg == Leg::Home { (c.leg, c.t) = (Leg::Rise, 0.0); } else if c.leg == Leg::Back && c.aboard.len() < SEATS { (c.leg, c.t) = (Leg::Fly, 0.0); }
        Ok(())
    }
    /// One step of it. (`n` has been taken out of the row of nests for that.)
    pub(super) fn craft_goes(&mut self, n: &mut Nest, dt: f32, near: bool) {
        if n.craft.leg == Leg::Home { return }
        let Some(room) = self.nest_room(n.town) else { return };
        let out = room.inverse();
        n.craft.t += dt;
        let at = Vec3::from(n.craft.at);
        let pad = Vec3::new(PAD.0, 2.6, PAD.1);
        let ground = |s: &Society, p: Vec3| { let w = room.transform_point3(p); s.land.level(w.x, w.z).max(s.land.map.ground(w.x, w.z).1) - room.translation.y };
        // (whoever is not to be had any more is forgotten: they may be dead, or gone, or somebody else has them)
        let gone = |s: &Society, id: Id| !s.p(id).alive() || !s.has_a_line(id);
        while n.craft.prey.last().is_some_and(|id| gone(self, *id)) { n.craft.prey.pop(); }
        let prey = n.craft.prey.last().copied();
        let over = prey.map(|id| { let w = Vec3::from(self.whereabouts(id)); out.transform_point3(w) });
        // ---- where to, and how fast
        let (to, most) = match n.craft.leg {
            Leg::Rise => (at.with_y((ground(self, at) + CRUISES).max(20.0)), 7.0),
            Leg::Fly => { let q = over.unwrap_or(pad); let far = (q - at).with_y(0.0).length(); (q.with_y(if far > 24.0 { ground(self, at) + CRUISES } else { q.y + HANGS }), if near { OUT } else { 40.0 }) }
            Leg::Seek => (over.map_or(at, |q| q + Vec3::Y * HANGS), 6.0),
            Leg::Lift => (Vec3::from(n.craft.from) + Vec3::Y * HANGS, 1.0),
            Leg::Back => { let far = (pad - at).with_y(0.0).length(); (pad.with_y(if far > 26.0 { (ground(self, at) + CRUISES).max(24.0) } else { pad.y + 16.0 }), if near { BACK } else { 25.0 }) }
            Leg::Land => (pad, 3.4),
            Leg::Home | Leg::Empty => (pad, 0.0),
        };
        let d = to - at;
        let far = d.length();
        // (it leans into where it goes, and is never in a hurry to stop)
        let want = d.normalize_or_zero() * most.min(far * 0.9 + 0.2);
        let v = Vec3::from(n.craft.vel);
        let v = if dt > 1.0 { want } else { v + (want - v).clamp_length_max(9.0 * dt) };
        let step = v * dt;
        let new = if step.length() > far { to } else { at + step };
        (n.craft.at, n.craft.vel) = (new.to_array(), v.to_array());
        n.craft.yaw += dt * match n.craft.leg { Leg::Home | Leg::Empty => 0.0, Leg::Lift | Leg::Seek => 0.55, _ => 0.22 };
        fn next(c: &mut Craft, l: Leg) {
            (c.leg, c.t) = (l, 0.0);
        }
        let flat = |a: Vec3, b: Vec3| (a.x - b.x).hypot(a.z - b.z);
        match n.craft.leg {
            Leg::Rise => if far < 2.5 || n.craft.t > 40.0 { next(&mut n.craft, Leg::Fly) },
            Leg::Fly => match over { None => next(&mut n.craft, Leg::Back), Some(q) => if flat(new, q) < 2.5 && (new.y - q.y) < HANGS + 2.5 { next(&mut n.craft, Leg::Seek) } else if n.craft.t > 900.0 { n.craft.prey.clear(); next(&mut n.craft, Leg::Back) } },
            Leg::Seek => match (prey, over) {
                (Some(id), Some(q)) => if flat(new, q) < LIGHT && n.craft.t > 2.6 { n.craft.from = q.to_array(); n.craft.prey.pop(); self.goes_up(n, id); next(&mut n.craft, Leg::Lift) } else if n.craft.t > 60.0 && !n.craft.asked { n.craft.prey.pop(); next(&mut n.craft, Leg::Fly) },
                _ => next(&mut n.craft, Leg::Back),
            },
            Leg::Lift => if n.craft.t > LIFTS + 0.8 {
                // (whoever was in the light has gone up, and lies in it)
                let up: Vec<Id> = n.held.iter().filter(|h| matches!(h.1.at, At::Lifted(_))).map(|h| *h.0).collect();
                for id in up { let k = n.craft.aboard.len() as u8; n.held_mut(id).at = At::Aboard(k); n.craft.aboard.push(id); }
                let more = !n.craft.prey.is_empty() && n.craft.aboard.len() < SEATS && n.room() > 0;
                next(&mut n.craft, if more { Leg::Fly } else { Leg::Back });
            } else { let t = n.craft.t; for h in n.held.values_mut() { if let At::Lifted(k) = &mut h.at { *k = (t / LIFTS).min(1.0); } } },
            Leg::Back => if flat(new, pad) < 2.0 { next(&mut n.craft, Leg::Land) },
            Leg::Land => if far < 0.25 { n.craft.at = pad.to_array(); n.craft.vel = [0.0; 3]; next(&mut n.craft, Leg::Empty) },
            Leg::Empty => {
                // ---- one after another, a Drover before each
                let walked = n.held.values().any(|h| matches!(h.at, At::Fetched(_, k) if k < 0.35));
                if !walked && n.craft.t > 3.0 {
                    match n.craft.aboard.pop() {
                        Some(id) => {
                            let mut r = self.rng.fork("cage");
                            let cage = n.free_seat(Form::Caged, &mut r);
                            match cage { Some(k) => { let h = n.held_mut(id); (h.at, h.cage) = (At::Fetched(k, -1.0), k); }, None => { let k = n.free_seat(Form::Celled, &mut r); if let Some(k) = k { let h = n.held_mut(id); (h.at, h.form) = (At::Seat(Form::Celled, k), Some(Form::Celled)); } } }
                            n.tally.fetched += 1;
                        }
                        None => if n.craft.t > 6.0 { n.craft.asked = false; let on = if n.craft.prey.is_empty() { Leg::Home } else { Leg::Rise }; next(&mut n.craft, on) },
                    }
                }
            }
            Leg::Home => {}
        }
    }
    /// The light has somebody. Everything they have with them stays with it; and they are one of the nest's from now on.
    fn goes_up(&mut self, n: &mut Nest, id: Id) {
        let h = self.taken_by(n.town, id);
        let v = self.pockets_of(id);
        n.puts_by(v, &mut self.rng);
        n.held.insert(id, Held { at: At::Lifted(0.0), since: n.time, ..h });
        self.gone_up.push(id);
    }
    /// What has to be written down when a nest gets somebody, whichever way it was: where she lived, what she did there, what she will be good for. She is gone from there now.
    fn taken_by(&mut self, nest: u16, id: Id) -> Held {
        let now = self.clock.t;
        let seen = self.live.contains(&id);
        let p = self.p(id);
        let (from, home, was) = (p.town, p.home, p.role);
        let gift = self.gifts_of(id);
        self.is_gone(id, nest, now, seen);
        self.p_mut(id).fast = Some(crate::life::fast::By::Nest(nest, id));
        Held { from, home, was: Some(was), gone: now, gift, ..Default::default() }
    }
    /// The same for somebody who comes on foot: her things go into the coffers, and she is where it says.
    pub(super) fn is_brought_in(&mut self, nest: u16, id: Id, at: At) {
        let h = self.taken_by(nest, id);
        let v = self.pockets_of(id);
        let mut r = self.rng.fork("fetched");
        let Some(n) = self.nest_mut(nest) else { return };
        n.puts_by(v, &mut r);
        let since = n.time;
        n.held.insert(id, Held { at, since, ..h });
        n.tally.fetched += 1;
    }
}

impl Nest {
    /// Whoever is walked across the yard to a cage, and which of the Drovers has the other end: they go before.
    pub fn fetched_from_to(&self, id: Id, cage: u16) -> (Vec3, Vec3) {
        (self.held.get(&id).and_then(|h| h.start).map_or(Vec3::new(PAD.0, 1.0, PAD.1 + 4.6), Vec3::from), super::clock::before(Form::Caged, cage))
    }
    pub(super) fn walks_to_the_cages(&mut self, dt: f32) {
        let v: Vec<(Id, u16, f32)> = self.held.iter().filter_map(|h| if let At::Fetched(k, t) = h.1.at { Some((*h.0, k, t)) } else { None }).collect();
        for (id, k, t) in v {
            let (a, b) = self.fetched_from_to(id, k);
            // (she waits for whoever is to lead her; and if nobody comes for a long time, she goes where everybody goes)
            let t = if t < 0.0 { if self.led.contains(&id) { 0.0 } else { (t + dt / super::clock::PATIENT * if self.coming.contains(&id) { 0.2 } else { 1.0 }).min(0.0) } } else if self.led.contains(&id) || t > 0.0 { t + dt * super::clock::LED / walk::far(a, b).max(1.0) } else { t + dt * 1e-4 };
            let now = self.time;
            let h = self.held_mut(id);
            if t < 1.0 { h.at = At::Fetched(k, t); } else { (h.at, h.form, h.since, h.start) = (At::Seat(Form::Caged, k), Some(Form::Caged), now, None); }
        }
    }
    pub fn cages_free(&self) -> usize {
        plan().seats(Form::Caged).len().saturating_sub(self.held.values().filter(|h| matches!(h.at, At::Seat(Form::Caged, _) | At::Fetched(..))).count())
    }
}

/// The craft as it is just now, for whoever draws it.
#[derive(Clone, Debug)]
pub struct Aloft {
    pub nest: u16,
    pub at: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub leg: Leg,
    pub beam: f32,
    pub glows: f32,
    /// how far down there is something its light falls on, metres
    pub down: f32,
    pub aboard: usize,
}

impl Stage {
    /// Why they would not fetch somebody; nothing, if they would.
    pub fn not_to_be_fetched(&self, id: Id) -> Option<String> {
        let Some(p) = self.soc.people.get(id as usize).filter(|p| p.id > crate::life::person::PLAYER) else { return Some("Choose somebody first.".into()) };
        let given = p.given.clone();
        if !p.alive() { return Some("They have no use for the dead.".into()) }
        if p.hatched() { return Some(format!("{given} is one of them.")) }
        if p.made() { return Some("There is no line in anybody who was made.".into()) }
        if p.male { return Some("They only ever take women: a line of theirs goes from mother to daughter. A man they only want for his face.".into()) }
        if !p.adult(&self.soc.clock) { return Some("Nobody under eighteen. Not even they.".into()) }
        if p.expecting.is_some() { return Some(format!("{given} is expecting a child. They leave her be.")) }
        if self.soc.nest_of(id).is_some() { return Some(format!("They have {given} already.")) }
        if !self.soc.has_a_line(id) { return Some(format!("Something else has hold of {given} just now.")) }
        None
    }
    /// Somebody is to be fetched by them, by name: by the nest that is nearest; and if there is none, one comes down near where they live. What happened, or why not.
    pub fn have_fetched(&mut self, id: Id) -> Result<String, String> {
        if let Some(no) = self.not_to_be_fetched(id) { return Err(no) }
        let (given, town_) = { let p = self.soc.p(id); (p.given.clone(), p.town) };
        let at = Vec3::from(self.soc.whereabouts(id));
        let far = |s: &Society, t: u16| { let q = &s.land.history.places[t as usize]; (q.x as f32 - at.x).hypot(q.z as f32 - at.z) };
        let near = self.soc.nests.iter().filter(|n| n.room() > 0).map(|n| (n.town, far(&self.soc, n.town))).min_by(|a, b| a.1.total_cmp(&b.1));
        let nest = match near.filter(|n| n.1 < 6000.0) {
            Some((t, _)) => t,
            None => { self.a_nest_comes(town_, 0.25, self.you.pos).ok_or("There is no nest anywhere near, and no room for one.")? }
        };
        self.soc.sends_the_craft(nest, vec![id], true)?;
        // (from far off it has been on its way for a while)
        let room = self.soc.nest_room(nest).ok_or("There is no nest there.")?;
        let q = room.inverse().transform_point3(at);
        if let Some(n) = self.soc.nest_mut(nest) {
            let c = Vec3::from(n.craft.at);
            let d = Vec3::new(q.x - c.x, 0.0, q.z - c.z);
            if d.length() > 760.0 && n.craft.leg == Leg::Rise {
                let p = q - d.normalize() * 420.0;
                (n.craft.at, n.craft.leg) = ([p.x, q.y + CRUISES, p.z], Leg::Fly);
            }
        }
        let place = &self.soc.land.history.places[nest as usize];
        let way = crate::life::talk::compass((place.x as f32 - at.x) as i32, (place.z as f32 - at.z) as i32);
        let m = far(&self.soc, nest);
        Ok(format!("Something has risen from {}, {:.0} m to the {way}. It is coming for {given}.", place.name, m))
    }

    /// All of theirs that is in the air, near enough to be seen.
    pub fn aloft(&self) -> Vec<Aloft> {
        let you = self.you.pos;
        self.soc.nests.iter().filter_map(|n| {
            let room = self.soc.nest_room(n.town)?;
            let at = room.transform_point3(Vec3::from(n.craft.at));
            if (at - you).with_y(0.0).length() > 900.0 { return None }
            let ground = self.soc.land.level(at.x, at.z);
            let (_, q, _) = room.to_scale_rotation_translation();
            Some(Aloft { nest: n.town, at, yaw: n.craft.yaw + q.to_euler(glam::EulerRot::YXZ).0, vel: q * Vec3::from(n.craft.vel), leg: n.craft.leg, beam: n.craft.beam(), glows: n.craft.glows(), down: (at.y - ground).max(1.0), aboard: n.craft.aboard.len() })
        }).collect()
    }
    /// What that means for whoever is on the stage: those that the light has just found, and everybody who sees it.
    pub(in crate::life) fn minds_the_craft(&mut self, dt: f32) {
        for id in std::mem::take(&mut self.soc.gone_up) {
            let Some(n) = self.soc.nest_of(id).map(|n| n.town) else { continue };
            let by = self.soc.towns[n as usize].folk.iter().copied().find(|i| self.soc.p(*i).cuckoo.as_ref().is_some_and(|c| c.caste == Caste::Ferrier)).unwrap_or(0);
            let given = self.soc.p(id).given.clone();
            if self.at.contains_key(&id) {
                self.soc.p_mut(id).fast = None;
                self.takes_hold_of(id, crate::life::fast::By::Nest(n, id), by);
                let at = self.get(id).map_or(self.you.pos, |a| a.pos);
                self.noises.push(crate::life::stage::Noise { at, loud: 30.0, by: id, dire: true, plea: crate::life::stage::Plea::Help });
                self.events.push(Event::Sound { name: "beam", at, loud: 1.0 });
            }
            let known = self.soc.p(crate::life::person::PLAYER).tie(id).is_some_and(|t| t.known > 0.1) || self.soc.p(id).tie(crate::life::person::PLAYER).is_some_and(|t| t.known > 0.1);
            let near = (Vec3::from(self.soc.whereabouts(id)) - self.you.pos).length() < 160.0;
            if known || near { self.heard_of_nests = true; self.toast(Tone::Warn, if known { format!("They have taken {given}.") } else { "A light has come down on somebody, and they are gone.".into() }); }
        }
        // ---- it is heard before it is seen, and whoever sees it does not stay to look
        self.hum -= dt;
        if self.hum > 0.0 { return }
        self.hum = 1.4;
        for c in self.aloft() {
            if matches!(c.leg, Leg::Home | Leg::Empty) { continue }
            let far = c.at.distance(self.you.pos);
            if far < 260.0 { self.events.push(Event::Sound { name: "craft", at: c.at, loud: (1.2 - far / 260.0).clamp(0.1, 1.0) }); }
            let under = c.at - Vec3::Y * c.down;
            let who: Vec<Id> = self.live.iter().flatten().filter(|a| a.fast.is_none() && (a.pos - under).length() < 34.0 && !self.soc.p(a.id).hatched()).map(|a| a.id).collect();
            for id in who {
                let out = self.sky_over(id);
                let Some(a) = self.get_mut(id) else { continue };
                if !out { continue }
                a.feel("fear", if c.beam > 0.0 { 0.45 } else { 0.22 });
                a.feel("surprise", 0.3);
                let at = c.at;
                a.focus = crate::life::live::Focus { at, who: 0, pull: 1.6, until: 0.0 };
                if a.react.is_none() && a.heat.fear > 0.55 && !a.busy_with_you { a.react = crate::life::live::React::Flee { from: under, t: 9.0 }; }
            }
        }
    }
    /// Is there nothing over somebody but the sky?
    fn sky_over(&self, id: Id) -> bool {
        let Some(a) = self.get(id) else { return false };
        let c = (a.pos + Vec3::Y * 2.0).floor().as_ivec3();
        self.store.light(c.x, c.y, c.z) >> 12 > 9
    }
}
