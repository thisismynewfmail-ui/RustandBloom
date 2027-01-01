//! What becomes of somebody who is in a nest and has no number there: whoever has come in, and whoever has got out of what they were in.
//!
//! The house itself notices them. Whoever has been made into a pillar feels every step on the patterned plates near her, and cannot help passing it on; the carved ones along the wall look at what goes past them; and the
//! cuckoos have eyes and ears like anybody (`sense.rs`). What it all comes to is how sure the house is that somebody is there, and where it thinks they are ([`Sought`]). When it is sure enough, it sends somebody:
//! first the nearest two, later all that can be spared. Whoever is not seen or felt for a while is forgotten again.
//!
//! Whoever is caught is taken to a cage, if there is a line in them, and put out at the gate if there is none; and what they had with them stays.

use super::duty::Duty;
use super::words::Word;
use super::{At, Caste, Form, Nest};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::own::nest::numbers::{DEEP, FLOORS, LOFT, NAVE, WIDE};
use crate::civ::own::nest::{plan, walk, yard};
use crate::life::live::{wrap, yaw_of, Bound, Focus, Live, Pace, React, Seen, Stay, Step};
use crate::life::mind::{Errand, Goal};
use crate::life::person::{Deed, Id, Memory, PLAYER, Role};
use crate::life::sense::by_eyes;
use crate::life::society::Society;
use crate::world::chunk::Reader;
use crate::life::stage::{Being, Event, Noise, Reach, Shade, Stage};
use crate::life::tidings::Tone;
use crate::world::block::{id as block_id, NEST_KEY, NEST_KEY_LIT, NEST_RUNES};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Somebody the house has become aware of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sought {
    /// how sure it is: 0 it was the wind .. 1 it looks at them
    pub sure: f32,
    /// where it thinks they are, in its own room; and when it last had a sign of them, in its own seconds
    pub at: [f32; 3],
    pub seen: f64,
}
/// From here on somebody is sent; and from here on, everybody who can be spared.
const SURE: f32 = 0.55;
const CERTAIN: f32 = 0.86;

/// Where whoever has been caught is taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whither { Cage(u16), Gate }
/// The player, in the hands of one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gripped {
    pub by: Id,
    pub nest: u16,
    pub to: Whither,
    pub from: Vec3,
    /// so far on the way, 0 .. 1, and how long that is, metres
    pub t: f32,
    pub long: f32,
    /// how far one has worked oneself loose
    pub loose: f32,
}

/// Is that inside the wall, or under the ground of it?
pub fn within(p: Vec3) -> bool {
    p.x > 0.0 && p.z > 0.0 && p.x < WIDE as f32 && p.z < DEEP as f32 && (p.y < -2.0 || yard::out(p.x, p.z) < 0.995)
}
/// Before the gate, far enough for nobody to come after one.
pub fn before_the_gate() -> Vec3 {
    Vec3::new(48.0, 1.0, -9.0)
}

impl Nest {
    /// Something says that somebody is there. True, if the house is sure of it now, and was not before.
    pub(super) fn has_a_sign_of(&mut self, who: Id, at: Vec3, much: f32) -> bool {
        let now = self.time;
        let s = self.sought.entry(who).or_default();
        let was = s.sure;
        s.sure = (s.sure + much).min(1.0);
        if much > 0.02 || s.at == [0.0; 3] { (s.at, s.seen) = (at.to_array(), now); }
        was < SURE && s.sure >= SURE
    }
    /// Nobody is looked for for ever.
    pub(super) fn forgets(&mut self, dt: f32) {
        let now = self.time;
        self.sought.retain(|_, s| { if now - s.seen > 5.0 { s.sure -= dt * 0.016; } s.sure > 0.02 });
        let most = self.sought.values().map(|s| s.sure).fold(0.0, f32::max);
        self.alarm += (most - self.alarm) * (dt * if most > self.alarm { 2.0 } else { 0.12 }).min(1.0);
    }
}

impl Society {
    /// Has somebody no business to be there? Whoever is neither one of them nor held by them, and alive.
    pub(in crate::life) fn is_a_stranger_to(&self, nest: u16, id: Id) -> bool {
        let Some(p) = self.people.get(id as usize) else { return false };
        p.alive() && !p.hatched() && p.fast.is_none() && !p.put() && self.nest(nest).is_some() && !(id == PLAYER && self.lets_you_be)
    }
    /// Somebody of whom they have hold gets out of it: they are loose in there, and have to get out of the place yet.
    pub(in crate::life) fn is_loose(&mut self, id: Id) -> Option<u16> {
        let nest = self.nest_of(id)?.town;
        let n = self.nest_mut(nest)?;
        n.drops(id);
        let now = n.time;
        let h = n.held_mut(id);
        (h.at, h.form, h.next, h.since) = (At::Loose, None, None, now);
        self.p_mut(id).fast = None;
        Some(nest)
    }
    /// One who is loose in there and whom nobody looks at tries to find the way out. Nothing, if that is not how it is with them.
    pub(in crate::life) fn looks_for_the_way_out(&mut self, id: Id) -> bool {
        let Some(nest) = self.nest_of(id).filter(|n| n.held.get(&id).is_some_and(|h| h.at == At::Loose)).map(|n| n.town) else { return false };
        let Some(room) = self.nest_room(nest) else { return false };
        let (now, at) = (self.clock.t, self.p(id).at);
        let here = room.inverse().transform_point3(Vec3::from(at));
        if !within(here) && here.distance(before_the_gate()) < 14.0 || here.x < -12.0 || here.z < -12.0 || here.x > WIDE as f32 + 12.0 || here.z > DEEP as f32 + 12.0 {
            self.is_out_of_there(id, 0);
            return true;
        }
        // (whoever has nobody with them does not always get that far)
        let folk = self.towns[nest as usize].folk.iter().filter(|i| self.p(**i).bare_faced() && self.p(**i).alive()).count() as f32;
        if !self.live.contains(&id) && self.rng.chance((0.05 + folk * 0.022).min(0.75)) {
            self.is_caught(nest, id, here);
            return true;
        }
        let to = before_the_gate();
        let far = walk::far(here, to);
        let arrive = now + (far / 1.7) as f64 * self.pace.max(0.02) as f64;
        self.set(id, Errand { goal: Goal::Hide, lot: Some((nest, 0)), spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + 0.5, from: at, to: room.transform_point3(to).to_array(), why: "there must be a way out".into(), task: 0, haste: true });
        true
    }
    /// They have somebody again who was loose: back into the yard, to begin with.
    pub(super) fn is_caught(&mut self, nest: u16, id: Id, at: Vec3) {
        let mut r = self.rng.fork("again");
        let gift = self.gifts_of(id);
        let Some(n) = self.nest_mut(nest) else { return };
        n.sought.remove(&id);
        let cage = n.free_seat(Form::Caged, &mut r).unwrap_or(0);
        let now = n.time;
        let h = n.held_mut(id);
        (h.at, h.cage, h.form, h.start, h.since, h.gift) = (At::Fetched(cage, 0.0), cage, None, Some(at.to_array()), now, gift);
        self.p_mut(id).fast = Some(crate::life::fast::By::Nest(nest, id));
        self.drop_errand(id);
        self.stays_fast(id);
    }
    /// Somebody who went there to get somebody out has been found in there. A woman they keep, as they keep them all; anybody else is put out at the gate, and has seen it.
    pub(in crate::life) fn is_found_in_there(&mut self, nest: u16, id: Id) {
        let mut r = self.rng.fork("found in there");
        let cage = self.nest(nest).and_then(|n| n.free_seat(Form::Caged, &mut r));
        match cage.filter(|_| self.has_a_line(id)) {
            Some(c) => {
                self.is_brought_in(nest, id, At::Seat(Form::Caged, c));
                let n = self.nest_mut(nest).expect("it has just taken somebody in");
                (n.held_mut(id).cage, n.held_mut(id).form) = (c, Some(Form::Caged));
            }
            None => {
                let m = Memory { when: self.clock.t, act: Deed::Watched, by: 0, to: id, place: nest, feel: -0.9, sure: 1.0, from: 0, note: "they had him by the arm, and put him out at their gate".into() };
                let m = if self.p(id).male { m } else { Memory { note: "they had her by the arm, and put her out at their gate".into(), ..m } };
                let p = self.p_mut(id);
                p.mood.fear = (p.mood.fear + 0.5).min(1.0);
                p.remember(m);
            }
        }
    }
    /// Out at the gate, and over the hill. Whose doing that was, if it was anybody's, is known before long.
    pub(in crate::life) fn is_out_of_there(&mut self, id: Id, by: Id) {
        let Some(nest) = self.nest_of(id).map(|n| n.town) else { return };
        let Some(n) = self.nest_mut(nest) else { return };
        n.drops(id);
        n.sought.remove(&id);
        let h = n.held.remove(&id).unwrap_or_default();
        n.tally.lost += 1;
        self.p_mut(id).fast = None;
        self.free(id, by);
        // (their own bed, if nobody has it, and what they used to do)
        let home = h.home.filter(|q| self.towns.get(q.town as usize).is_some_and(|t| !t.folk.is_empty()));
        if let Some(q) = home {
            let here = self.p(id).town;
            self.towns[here as usize].folk.retain(|x| *x != id);
            self.towns[q.town as usize].folk.push(id);
            let p = self.p_mut(id);
            (p.town, p.home) = (q.town, Some(q));
        }
        if let Some(r) = h.was.filter(|r| !matches!(r, Role::Stock)) { self.p_mut(id).role = r; }
        // (what the people at home are told, and where it was: from then on a stranger is looked at twice there, and whoever is sent there finds that out)
        let town = self.p(id).town;
        if let Some(k) = self.nest_mut(nest).and_then(|n| n.known.get_mut(&town)) { k.heat = (k.heat + 0.4).min(1.0); }
        if self.p(id).alive() && !self.live.contains(&id) { self.next(id); }
    }
}
impl Nest {
    /// Whatever has somebody lets go of them: the machine they are in, whoever was to fetch them, the place that was kept.
    pub(super) fn drops(&mut self, id: Id) {
        for b in &mut self.benches {
            if b.who == Some(id) { (b.who, b.t, b.back) = (None, 0.0, false); }
            if b.awaits == Some(id) { b.awaits = None; }
        }
        for b in &mut self.bearers { if b.job.is_some_and(|j| j.who == id) { b.job = None; } }
        if self.game.is_some_and(|g| g.who == id) { self.game = None; }
        self.calls.retain(|c| c.who != id);
        self.craft.aboard.retain(|x| *x != id);
        self.craft.prey.retain(|x| *x != id);
    }
}

impl Stage {
    /// They take no notice of the player from now on, or they do again. Whoever has them lets go.
    pub fn let_you_be(&mut self, on: bool) {
        self.soc.lets_you_be = on;
        if !on { return }
        self.gripped = None;
        for n in &mut self.soc.nests { n.sought.remove(&PLAYER); n.yours = None; n.catch = 0.0; if n.sought.is_empty() { n.alarm = 0.0; } }
    }
    /// What the house notices by itself, four times a second: steps on the plates near a pillar, and whatever goes past those along the walls.
    pub(in crate::life) fn the_house_feels(&mut self, dt: f32) {
        self.feels -= dt;
        if self.feels > 0.0 { return }
        self.feels = 0.25;
        let Some(nest) = self.soc.nest_seen else { return };
        let Some(room) = self.soc.nest_room(nest) else { return };
        let back = room.inverse();
        let there: Vec<Shade> = self.shades.iter().filter(|s| matches!(s.kind, Being::Person | Being::You) && !s.head && self.soc.is_a_stranger_to(nest, s.id)).copied().collect();
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        for s in there {
            let p = back.transform_point3(s.pos);
            if !within(p) { continue }
            let f = FLOORS[walk::floor(p.y)];
            let v = s.vel.length();
            let mut much = 0.0f32;
            // ---- steps, where the plates have a pattern: on tiptoe she hardly feels them, and beside the plates not at all
            if matches!(f, NAVE | LOFT) && v > 0.3 {
                let c = (s.pos - Vec3::Y * 0.4).floor().as_ivec3();
                if matches!(block_id(r.get(c.x, c.y, c.z)), NEST_KEY | NEST_KEY_LIT | NEST_RUNES) {
                    let n = self.soc.nest(nest);
                    let near = plan().seats(Form::Posted).iter().enumerate().filter(|(i, _)| n.is_some_and(|n| n.in_seat(Form::Posted, *i as u16).is_some_and(|w| matches!(n.held[&w].at, At::Seat(..))))).map(|(_, q)| Vec3::from(q.translation)).filter(|q| (q.y - p.y).abs() < 4.0).map(|q| (q.x - p.x).hypot(q.z - p.z)).fold(99.0, f32::min);
                    much += 0.34 * (1.0 - near / 9.0).max(0.0) * (v / 3.0).min(1.6) * if s.sneak { 0.18 } else { 1.0 };
                }
            }
            // ---- eyes that are only carved, and see all the same
            if f == NAVE {
                for (q, yaw) in &plan().idols {
                    let d = (p - *q).with_y(0.0);
                    let far = d.length();
                    if far > 9.5 || far < 0.1 || crate::life::live::dir_of(*yaw).dot(d / far) < 0.25 { continue }
                    much += 0.10 * (1.0 - far / 9.5) * (0.25 + 0.75 * s.lit) * if s.sneak { 0.35 } else { 1.0 } * (0.4 + (v / 2.0).min(1.0));
                }
            }
            if much > 0.004 { self.it_has_a_sign(nest, s.id, p, much * 0.5); }
        }
    }
    /// The house has a sign of somebody. If it is sure of it now, that has consequences.
    pub(super) fn it_has_a_sign(&mut self, nest: u16, who: Id, at: Vec3, much: f32) {
        let Some(n) = self.soc.nest_mut(nest) else { return };
        let now = n.has_a_sign_of(who, at, much);
        let sure = n.sought.get(&who).map_or(0.0, |s| s.sure);
        if now {
            let here = self.soc.nest_room(nest).map_or(self.you.pos, |r| r.transform_point3(at));
            self.events.push(Event::Sound { name: "hive", at: here + Vec3::Y * 3.0, loud: 1.0 });
            if who == PLAYER { self.toast(Tone::Harm, "It knows that you are here."); } else if (here - self.you.pos).length() < 60.0 { let given = self.soc.p(who).given.clone(); self.toast(Tone::Warn, format!("It has noticed that {given} is loose.")); }
        }
        if sure >= SURE { self.sends_after(nest, who, if sure >= CERTAIN { 6 } else { 2 }); }
    }
    /// So many of them are to be after somebody.
    fn sends_after(&mut self, nest: u16, who: Id, most: usize) {
        let folk: Vec<(Id, Caste, Duty, bool)> = self.soc.towns[nest as usize].folk.iter().filter(|i| self.soc.p(**i).alive()).filter_map(|i| self.soc.p(*i).cuckoo.as_ref().filter(|c| c.mask.is_none()).map(|c| (*i, c.caste, c.duty, c.bid.is_some()))).collect();
        let after = folk.iter().filter(|f| f.2 == Duty::Hunt(who)).count() + folk.iter().filter(|f| f.3).count();
        if after >= most { return }
        let (Some(room), Some(at)) = (self.soc.nest_room(nest), self.soc.nest(nest).and_then(|n| n.sought.get(&who)).map(|s| Vec3::from(s.at))) else { return };
        let at = room.transform_point3(at);
        let mut v: Vec<(f32, Id)> = folk.iter().filter(|f| !matches!(f.2, Duty::Hunt(_) | Duty::Out) && !f.3).filter_map(|f| {
            let slow = match f.1 { Caste::Warder => 0.4, Caste::Drover => 0.7, Caste::Skimmer | Caste::Caller => 1.2, Caste::Proctor | Caste::Ferrier => 2.5, _ => 6.0 };
            // (somebody who is leading somebody lets go of her only if there is nobody else)
            Some(((Vec3::from(self.soc.whereabouts(f.0)).distance(at) + 6.0) * slow * if matches!(f.2, Duty::Lead(_)) { 6.0 } else if f.2 == Duty::Rest { 1.6 } else { 1.0 }, f.0))
        }).filter(|q| q.0 < 320.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, id) in v.into_iter().take(most - after) {
            self.soc.is_bidden(id, Duty::Hunt(who));
            let Some(i) = self.at.get(&id).copied() else { continue };
            let Some(mut a) = self.live[i].take() else { continue };
            let t = self.soc.cuckoo_says(nest, id, Word::Sees, &mut a.rng);
            if a.say.is_none() { self.speak(&mut a, 0, t, 0.8); }
            self.live[i] = Some(a);
        }
    }

    /// What one of them hears and sees who has its own face on, in its own house or before it. It knows everybody by smell who belongs there: only the others count.
    pub(in crate::life) fn a_cuckoo_notices(&mut self, a: &mut Live, noises: &[Noise], dt: f32) {
        for s in &mut a.seen { (s.sure, s.t) = (s.sure - dt * 0.07, s.t + dt); }
        a.seen.retain(|s| s.sure > 0.02);
        for f in &mut a.felt { f.t += dt; }
        a.felt.retain(|f| f.t < 6.0);
        let Some((nest, duty)) = self.soc.p(a.id).cuckoo.as_deref().map(|c| (c.nest, c.duty)) else { return };
        let Some(back) = self.soc.nest_room(nest).map(|r| r.inverse()) else { return };
        let rests = duty == Duty::Rest && a.arrived;
        for n in noises {
            if n.by == a.id || !self.soc.is_a_stranger_to(nest, n.by) { continue }
            let heard = n.loud / (1.0 + (n.at - a.pos).length_squared() * 0.05) * if rests { 0.4 } else { 1.0 };
            if heard < 0.30 || a.react.urgent() { continue }
            a.focus = Focus { at: n.at, who: n.by, pull: heard.min(1.6), until: self.time + 2.4 };
            let p = back.transform_point3(n.at);
            if within(p) { self.it_has_a_sign(nest, n.by, p, (heard * 0.16).min(0.4)); }
        }
        let tick = (self.time * 20.0) as u32;
        if (tick + a.id) % 5 == 0 && a.stance != Stance::Down && (!rests || (tick + a.id) % 20 == 0) {
            let (eye, look) = (a.eye(), a.look());
            let eyes = self.soc.p(a.id).body.eyes();
            let ahead = yaw_of(look);
            let store = self.store.clone();
            let mut r = Reader::new(&store);
            let v: Vec<Shade> = self.near(a.pos, 34.0).filter(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You) && !s.head && !s.down).copied().collect();
            for s in v {
                if !self.soc.is_a_stranger_to(nest, s.id) { continue }
                // (it is dark where they come from: they see a good deal in little light)
                let s = Shade { lit: s.lit.max(0.22), ..s };
                let c = self.clarity(&mut r, eye, look, &s) * by_eyes(eyes, wrap(yaw_of(s.eye - eye) - ahead)) * if rests { 0.4 } else { 1.0 };
                if c <= 0.02 { continue }
                let gain = c * 0.8;
                match a.seen.iter_mut().find(|q| q.id == s.id) {
                    Some(q) => (q.sure, q.at, q.clear, q.t) = ((q.sure + gain).min(1.0), s.eye, c, 0.0),
                    None => a.seen.push(Seen { id: s.id, at: s.eye, sure: gain.min(1.0), clear: c, t: 0.0 }),
                }
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.5, until: self.time + 2.0 };
                let p = back.transform_point3(s.pos);
                if within(p) { self.it_has_a_sign(nest, s.id, p, gain * 0.45); }
            }
        }
        self.attend(a, dt, rests);
    }

    /// After somebody: to where the house last had a sign of them, and as soon as it sees them, at them.
    pub(super) fn hunts(&mut self, a: &mut Live, nest: u16, who: Id, dt: f32) -> Vec3 {
        let (Some(room), Some(k)) = (self.soc.nest_room(nest), self.soc.nest(nest).and_then(|n| n.sought.get(&who).copied())) else { return self.gives_up(a, nest, false) };
        if self.gripped.is_some_and(|g| who == PLAYER && g.by == a.id) { return self.brings_you(a, dt) }
        if !self.soc.is_a_stranger_to(nest, who) || self.gripped.is_some() && who == PLAYER { return self.gives_up(a, nest, true) }
        let sees = a.seen.iter().any(|s| s.id == who && s.sure > 0.30 && s.t < 1.2);
        let to = match self.shade(who).copied().filter(|_| sees) { Some(s) => s.pos, None => room.transform_point3(Vec3::from(k.at)) };
        let d = to - a.pos;
        let flat = d.with_y(0.0).length();
        a.stance = Stance::Stand;
        if sees && flat < 1.55 && d.y.abs() < 1.6 {
            a.halt();
            self.turn(a, yaw_of(d), dt * 2.0);
            if a.cool <= 0.0 { self.takes_by_the_arm(a, nest, who); }
            return Vec3::ZERO;
        }
        if !sees && flat < 2.2 {
            // ---- nobody here: it stands and listens, and then looks where they might have gone
            a.halt();
            if a.sub <= 0.0 {
                a.sub = a.rng.range(2.4, 4.2);
                a.act = *a.rng.pick(&[Act::LookAround, Act::Scan, Act::None]);
                if a.say.is_none() && a.rng.chance(0.4) { let t = self.soc.cuckoo_says(nest, a.id, Word::Lost, &mut a.rng); self.speak(a, 0, t, 0.6); }
                let here = room.inverse().transform_point3(a.pos);
                let net = walk::net();
                let near: Vec<Vec3> = net.at.iter().copied().filter(|p| (p.y - here.y).abs() < 1.5 && (5.0..19.0).contains(&p.distance(here))).collect();
                if !near.is_empty() { let p = *a.rng.pick(&near); if let Some(s) = self.soc.nest_mut(nest).and_then(|n| n.sought.get_mut(&who)) { s.at = p.to_array(); s.sure -= 0.05; } }
            }
            return Vec3::ZERO;
        }
        a.act = Act::None;
        match self.go(a, to, 0.9, Pace::Run, dt) { Reach::Going(v) => v, Reach::Cannot => self.gives_up(a, nest, true), Reach::There => Vec3::ZERO }
    }
    fn gives_up(&mut self, a: &mut Live, nest: u16, quiet: bool) -> Vec3 {
        let now = self.soc.clock.t;
        if let Some(e) = &mut self.soc.errands[a.id as usize] { e.until = e.until.min(now - 100.0); }
        a.act = Act::None;
        if !quiet && a.say.is_none() { let t = self.soc.cuckoo_says(nest, a.id, Word::Lost, &mut a.rng); self.speak(a, 0, t, 0.5); }
        Vec3::ZERO
    }
    /// A hand like a rake, and it is cold.
    fn takes_by_the_arm(&mut self, a: &mut Live, nest: u16, who: Id) {
        a.cool = 1.5;
        a.act = Act::Claw;
        let Some(s) = self.shade(who).copied() else { return };
        // (whoever runs past is not so easily caught hold of; and whoever has a weapon up in its face neither)
        let slips = (s.vel.length() * 0.10).min(0.45) + 0.25 * (s.drawn as u8 as f32);
        self.events.push(Event::Sound { name: "whoosh", at: s.pos + Vec3::Y * 1.2, loud: 0.7 });
        if a.rng.chance(slips) { return }
        let Some(back) = self.soc.nest_room(nest).map(|r| r.inverse()) else { return };
        let here = back.transform_point3(s.pos);
        let t = self.soc.cuckoo_says(nest, a.id, Word::Caught, &mut a.rng);
        self.speak(a, who, t, 0.7);
        if who == PLAYER {
            self.has_you(a.id, nest, here);
            return;
        }
        if self.soc.nest_of(who).is_some() || self.soc.has_a_line(who) {
            // ---- one of theirs, or one who might be
            if self.soc.nest_of(who).is_none() { self.soc.is_brought_in(nest, who, At::Loose); }
            self.soc.p_mut(who).fast = None;
            self.takes_hold_of(who, crate::life::fast::By::Nest(nest, who), a.id);
            self.soc.is_caught(nest, who, here);
            self.soc.is_bidden(a.id, Duty::Lead(who));
        } else if let Some(o) = self.get_mut(who) {
            // ---- somebody they have no use for: out with them
            o.feel("fear", 0.9);
            o.react = React::Flee { from: s.pos, t: 20.0 };
            if let Some(n) = self.soc.nest_mut(nest) { if let Some(k) = n.sought.get_mut(&who) { k.sure = 0.3; } }
        }
    }

    // ------------------------------------------------------------- and if it is you

    fn has_you(&mut self, by: Id, nest: u16, here: Vec3) {
        let me = self.soc.p(PLAYER);
        let line = !me.male && !me.made() && me.adult(&self.soc.clock) && me.expecting.is_none();
        let mut r = self.soc.rng.fork("you");
        // (a cage to oneself)
        let free: Vec<u16> = self.soc.nest(nest).map_or(vec![], |n| (0..plan().seats(Form::Caged).len() as u16 / 2).filter(|c| n.in_seat(Form::Caged, c * 2).is_none() && n.in_seat(Form::Caged, c * 2 + 1).is_none()).collect());
        let to = if line && !free.is_empty() { Whither::Cage(*r.pick(&free)) } else { Whither::Gate };
        let v = self.soc.pockets_of(PLAYER);
        let had = !v.is_empty();
        if let Some(n) = self.soc.nest_mut(nest) { n.puts_by(v, &mut r); n.sought.remove(&PLAYER); }
        let end = Self::the_end_of(to);
        self.gripped = Some(Gripped { by, nest, to, from: here, t: 0.0, long: walk::far(here, end).max(1.0), loose: 0.0 });
        self.toast(Tone::Harm, match to { Whither::Cage(_) => "It has you by the arm. Its hand is as cold as iron. Tear yourself loose, or go where it goes.", Whither::Gate => "It has you by the arm, and looks at you, and has no use for you. Out." });
        if had { self.toast(Tone::Warn, "Everything you had with you is gone. They put it into their coffers, up in the loft."); }
        self.events.push(Event::Sound { name: "gasp", at: self.you.eye, loud: 0.8 });
        self.events.push(Event::Hurt { part: crate::life::med::Part::HandL, force: 0.25, how: crate::life::item::How::Blunt });
    }
    fn the_end_of(to: Whither) -> Vec3 {
        match to { Whither::Cage(c) => cage_middle(c), Whither::Gate => before_the_gate() }
    }
    /// One pulls at it. (Each time the player tries: `play.rs`.)
    pub fn tear_loose(&mut self) -> bool {
        let Some(g) = &mut self.gripped else { return false };
        let strong = 0.10 + 0.16 * self.soc.people[PLAYER as usize].muscle;
        g.loose += strong;
        let by = g.by;
        if g.loose < 1.0 { self.events.push(Event::Tugged { dir: -self.you.look, force: 2.5 }); return false }
        self.gripped = None;
        if let Some(a) = self.get_mut(by) { a.cool = 2.6; a.act = Act::Recoil; a.vel = Vec3::ZERO; }
        self.toast(Tone::Gift, "You are loose. Run!");
        true
    }
    /// It walks before one, and one goes where it goes.
    fn brings_you(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        let (Some(g), Some(room)) = (self.gripped, self.soc.nest_room(self.gripped.map_or(0, |g| g.nest))) else { return Vec3::ZERO };
        let to = room.transform_point3(walk::on_the_way(g.from, Self::the_end_of(g.to), (g.t + 0.95 / g.long).min(1.0)));
        a.halt();
        a.stance = Stance::Stand;
        a.act = Act::Tug;
        a.tgt = Some(self.you.pos + Vec3::Y * 1.0);
        let flat = (to - a.pos).with_y(0.0);
        if flat.length() > 0.1 { self.turn(a, yaw_of(flat), dt); }
        if flat.length() > 2.5 { a.pos = to; }
        flat * 3.0
    }
    /// Once a step, as long as one of them has the player.
    pub(in crate::life) fn it_has_you(&mut self, dt: f32) {
        let Some(mut g) = self.gripped else { return };
        // (whoever has been hit hard enough to forget it lets go)
        let holds = self.soc.p(g.by).alive() && self.soc.p(PLAYER).alive() && self.get(g.by).is_some_and(|a| !a.react.urgent() && a.bound == Bound::Free && !matches!(a.stance, Stance::Down));
        if !holds {
            self.gripped = None;
            self.toast(Tone::Gift, "It has let go of you.");
            return;
        }
        let Some(room) = self.soc.nest_room(g.nest) else { self.gripped = None; return };
        g.loose = (g.loose - dt * 0.05).max(0.0);
        g.t += dt * 1.7 / g.long;
        let end = Self::the_end_of(g.to);
        let p = room.transform_point3(walk::on_the_way(g.from, end, g.t.min(1.0)));
        self.events.push(Event::Carried { at: p });
        if g.t < 1.0 { self.gripped = Some(g); return }
        self.gripped = None;
        match g.to {
            Whither::Cage(c) => {
                if let Some(n) = self.soc.nest_mut(g.nest) { n.yours = Some(c); n.sought.remove(&PLAYER); n.catch = 0.0; }
                self.events.push(Event::Sound { name: "gate", at: p, loud: 0.9 });
                self.toast(Tone::Harm, "The catch falls to behind you. It is on the outside; but between the bars an arm goes through.");
            }
            Whither::Gate => self.toast(Tone::Warn, "They have put you out, like a cat. A man is of no use to them but for his face, and they have had a good look at yours."),
        }
        let by = g.by;
        let now = self.soc.clock.t;
        if let Some(e) = &mut self.soc.errands[by as usize] { e.until = e.until.min(now - 100.0); }
    }

    /// One who is loose comes on to the stage, or gets loose on it: towards the way out, along the walls, if nobody takes them by the hand.
    pub(in crate::life) fn steps_out_of_there(&mut self, a: &mut Live, e: &Errand) -> bool {
        if !self.soc.nest_of(a.id).is_some_and(|n| n.held.get(&a.id).is_some_and(|h| h.at == At::Loose)) { return false }
        let known = self.soc.p(a.id).body.gait() > 0.5;
        let mut s: VecDeque<Step> = VecDeque::new();
        s.push_back(Step::Go { to: Vec3::from(e.to), ok: 3.0, pace: if known { Pace::Brisk } else { Pace::Walk } });
        s.push_back(Step::Stay(Stay::Hide));
        a.plan = s;
        true
    }
    /// Whoever has been got out of there: as soon as they are over the hill they are free. And whoever is still in there keeps close to whoever has come for them.
    pub(in crate::life) fn some_get_out(&mut self) {
        let Some(nest) = self.soc.nest_seen else { return };
        let Some(back) = self.soc.nest_room(nest).map(|r| r.inverse()) else { return };
        let v: Vec<Id> = self.soc.nest(nest).map_or(vec![], |n| n.held.iter().filter(|h| h.1.at == At::Loose).map(|h| *h.0).collect());
        for id in v {
            let Some(p) = self.get(id).map(|a| back.transform_point3(a.pos)) else { continue };
            if p.y < -3.0 || p.x > -6.0 && p.x < WIDE as f32 + 6.0 && p.z > -6.0 && p.z < DEEP as f32 + 6.0 { continue }
            let by = if self.soc.p(id).follows == PLAYER || (self.get(id).map_or(99.0, |a| a.pos.distance(self.you.pos)) < 40.0) { PLAYER } else { 0 };
            self.soc.is_out_of_there(id, by);
            let given = self.soc.p(id).given.clone();
            let town = self.soc.land.history.places[self.soc.p(id).town as usize].name.clone();
            self.toast(Tone::Gift, format!("{given} is out of there. She goes home, to {town}, and will tell them who it was."));
            let Some(i) = self.at.get(&id).copied() else { continue };
            let Some(mut a) = self.live[i].take() else { continue };
            a.react = React::None;
            self.soc.p_mut(id).follows = 0;
            self.soc.drop_errand(id);
            self.soc.next(id);
            self.script(&mut a, false);
            a.feel("joy", 0.9);
            self.live[i] = Some(a);
        }
    }
}

/// The middle of one of the cages in the yard, in the nest's own room: `c` counts cages, and there are two places in each.
pub fn cage_middle(c: u16) -> Vec3 {
    let s = plan().seats(Form::Caged);
    let k = (c as usize * 2).min(s.len().saturating_sub(2));
    Vec3::from(s[k].translation).lerp(Vec3::from(s[k + 1].translation), 0.5)
}
