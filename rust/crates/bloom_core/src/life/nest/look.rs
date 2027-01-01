//! What there is to be seen of a nest that somebody is in, or stands before: how it stands at this moment, said once a step, for whoever draws it (`bloom_godot/src/nest_show.rs`). Nothing in here is worked out for
//! the picture alone but the two colours somebody has from afar.

use super::Nest;
use crate::body::tone;
use crate::color::Rgb;
use crate::life::person::Id;
use crate::life::society::Society;
use crate::life::stage::Stage;
use glam::{Affine3A, Vec3};
use rustc_hash::FxHashSet;
use std::collections::BTreeMap;
use std::sync::Arc;

/// From here on one is near enough to one for it to go on at every step, metres from its middle; and farther off than that it is let go of again.
const NEAR: [f32; 2] = [150.0, 175.0];

#[derive(Clone, Debug)]
pub struct Look {
    /// all of it but what is in its boxes
    pub nest: Nest,
    /// from the nest's own room into the world
    pub room: Affine3A,
    /// skin and hair of everybody it has
    pub tones: Arc<BTreeMap<Id, [[u8; 3]; 2]>>,
    /// who of them is on the stage, and is drawn as themselves
    pub live: Arc<FxHashSet<Id>>,
    /// where whoever looks is, in the nest's own room; how much the house minds that they are there, 0 .. 1
    pub you: Vec3,
    pub minds: f32,
    /// and whether there is nobody there for anything in it (`unseen.rs`)
    pub unseen: bool,
}

impl Stage {
    /// Which nest one is in, or beside.
    pub(in crate::life) fn minds_the_nest(&mut self) {
        self.those_who_matter_there();
        let was = self.soc.nest_seen;
        let you = self.you.pos;
        let here = self.you.here;
        let far = |n: &Nest| { let p = &self.soc.land.history.places[n.town as usize]; (p.x as f32 - you.x).hypot(p.z as f32 - you.z) };
        let now = if here { self.soc.nests.iter().map(|n| (n.town, far(n))).filter(|q| q.1 < NEAR[(was == Some(q.0)) as usize]).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) } else { None };
        self.soc.nest_seen = now;
        if was != now { self.nest_tones = Default::default(); }
    }
    /// The diary knows where somebody was when they came on to the stage, and that is enough for most people. Of those from a nest, those it has, and those it is after, it has to know where they are now; whoever has got a face,
    /// or lost it, looks otherwise from here on; and whoever is on a lead behind nobody is not on a lead any more.
    fn those_who_matter_there(&mut self) {
        if self.soc.nests.is_empty() { return }
        let prey: Vec<Id> = self.soc.nests.iter().flat_map(|n| n.craft.prey.iter().copied()).collect();
        let v: Vec<(Id, Vec3, f32)> = self.live.iter().flatten().filter(|a| a.fast.is_none() && (self.soc.p(a.id).hatched() || self.soc.p(a.id).role == crate::life::person::Role::Stock || prey.contains(&a.id))).map(|a| (a.id, a.pos, a.yaw)).collect();
        for (id, at, yaw) in v {
            let p = self.soc.p_mut(id);
            (p.at, p.yaw) = (at.to_array(), yaw);
            if let Some(c) = p.cuckoo.as_mut().filter(|c| c.out.is_some()) {
                if c.trail.last().is_none_or(|l| Vec3::from(*l).distance(at) > 0.35) { c.trail.push(at.to_array()); if c.trail.len() > 12 { c.trail.remove(0); } }
            }
        }
        for id in std::mem::take(&mut self.soc.faces_changed) {
            let k = self.soc.p(id).look_key();
            let given = self.soc.p(id).pheno.is_some();
            let _ = given;
            if let Some(a) = self.get_mut(id) { a.look_key = k; }
        }
        // ---- on a lead: by whom?
        let led: Vec<(Id, Id)> = self.soc.nests.iter().flat_map(|n| n.held.iter().filter_map(|h| if let super::At::Walked(by) = h.1.at { Some((*h.0, by)) } else { None })).collect();
        for (id, by) in led {
            let has = self.soc.p(by).alive() && self.soc.p(by).cuckoo.as_ref().is_some_and(|c| c.out.as_ref().is_some_and(|s| s.mark == id)) && self.get(by).is_none_or(|a| !matches!(a.react, crate::life::live::React::Down { .. } | crate::life::live::React::Flee { .. }) && a.bound == crate::life::live::Bound::Free);
            if has { continue }
            self.is_let_go_out_there(id, by);
        }
    }
    /// Whoever had the other end of it has let go: she is free, wherever that is, and runs.
    fn is_let_go_out_there(&mut self, id: Id, by: Id) {
        let you = self.get(by).is_some_and(|a| a.pos.distance(self.you.pos) < 45.0);
        self.soc.is_out_of_there(id, if you { crate::life::person::PLAYER } else { 0 });
        let given = self.soc.p(id).given.clone();
        if you { self.toast(crate::life::tidings::Tone::Gift, format!("{given} is free of it. What was round her neck lies in the road, and is still moving.")); }
        if let Some(c) = self.soc.p_mut(by).cuckoo.as_mut().and_then(|c| c.out.as_deref_mut()) { (c.leg, c.mark, c.tries) = (super::sortie::Leg::Home, 0, c.tries.max(1)); }
        let at = self.get(by).map(|a| a.pos);
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        a.fast = None;
        a.bound = crate::life::live::Bound::Free;
        (a.stance, a.act, a.tgt, a.anchored) = (crate::anim::Stance::Stand, crate::anim::clip::Act::None, None, false);
        self.soc.p_mut(id).plight = None;
        self.soc.drop_errand(id);
        self.soc.next(id);
        self.script(&mut a, false);
        if let Some(from) = at { a.react = crate::life::live::React::Flee { from, t: 9.0 }; }
        self.live[i] = Some(a);
    }
    /// What there is to be seen of it.
    pub fn nest_look(&mut self) -> Option<Arc<Look>> {
        let town = self.soc.nest_seen?;
        let room = self.soc.nest_room(town)?;
        let i = self.soc.nests.iter().position(|n| n.town == town)?;
        // (colours do not change while somebody is in there: those are looked up once)
        let missing: Vec<Id> = self.soc.nests[i].held.keys().copied().filter(|id| !self.nest_tones.contains_key(id)).collect();
        if !missing.is_empty() {
            let mut t = (*self.nest_tones).clone();
            let clock = self.soc.clock;
            for id in missing {
                let q = self.soc.p_mut(id);
                let ph = q.pheno();
                let of = |c: Rgb| [c.0, c.1, c.2];
                t.insert(id, [of(tone::skin(ph.skin)), of(hair_of(&ph, q.age(&clock)))]);
            }
            self.nest_tones = Arc::new(t);
        }
        let n = &self.soc.nests[i];
        let live: FxHashSet<Id> = n.held.keys().copied().filter(|id| self.at.contains_key(id)).collect();
        // (the boxes stay where they are)
        let nest = n.seen();
        Some(Arc::new(Look { nest, room, tones: self.nest_tones.clone(), live: Arc::new(live), you: room.inverse().transform_point3(self.you.pos), minds: self.soc.nests[i].alarm, unseen: self.soc.unseen() }))
    }
}
/// So near one has to be to somebody the house has for them to be themselves, and not a figure in its picture: in the combs, and anywhere else; and to one of theirs. Metres.
const FACES: [f32; 3] = [7.5, 23.0, 64.0];
/// And so many of those it has at once.
const MOST: usize = 30;

impl Society {
    /// How far off somebody is in a nest from whoever looks; nothing, if there is a floor between them or they are too far away. `stays`: they are on the stage already.
    pub(in crate::life) fn seen_in_a_nest(&self, nest: u16, id: Id, at: Vec3, you: Vec3, stays: bool) -> Option<f32> {
        let room = self.nest_room(nest)?.inverse();
        let (a, y) = (room.transform_point3(at), room.transform_point3(you));
        // (the yard, where one is received, the hall with all that is beside it and over it, and what lies under that)
        let floor = |p: Vec3| if p.y > -3.0 { 0 } else if p.y > -15.5 { 1 } else if p.y > -41.5 { 2 } else { 3 };
        let (fa, fy) = (floor(a), floor(y));
        if (fa as i32 - fy as i32).abs() > 1 || fa.max(fy) == 3 && fa != fy { return None }
        let r = match self.nest(nest).and_then(|n| n.held.get(&id)).map(|h| h.at) { Some(super::At::Seat(super::Form::Celled, _)) => FACES[0], Some(super::At::Loose) | None => FACES[2], Some(_) => FACES[1] } * if stays { 1.25 } else { 1.0 };
        let d = a.distance(y);
        (d < r).then_some(d)
    }
}
impl Stage {
    /// Who is on a lead just now before one's eyes, and who has the other end of it; and who has hoses where others have hands.
    pub fn on_leads(&self) -> (Vec<(Id, Id)>, Vec<Id>) {
        let mut v = vec![];
        for n in &self.soc.nests {
            for (id, h) in &n.held {
                if !self.at.contains_key(id) { continue }
                let by = match h.at {
                    super::At::Walked(by) => Some(by),
                    super::At::Led(_, t) | super::At::Fetched(_, t) if (0.0..1.0).contains(&t) => self.live.iter().flatten().find(|a| self.soc.p(a.id).cuckoo.as_ref().is_some_and(|c| c.duty == super::Duty::Lead(*id))).map(|a| a.id),
                    _ => None,
                };
                if let Some(by) = by.filter(|b| self.at.contains_key(b)) { v.push((*id, by)); }
            }
        }
        let w = self.live.iter().flatten().filter(|a| self.soc.p(a.id).cuckoo.as_ref().is_some_and(|c| c.mask.is_none() && c.caste == super::Caste::Wright)).map(|a| a.id).collect();
        (v, w)
    }
    /// Something that is no hand goes over somebody's skin: a hose, a lead, a strap that has a pulse of its own. They feel where; and what they do about it goes by how it is with them.
    pub(in crate::life) fn feels_it_move(&mut self, a: &mut crate::life::live::Live, f: &crate::life::live::Felt) {
        let ph = self.soc.p_mut(a.id).pheno();
        let much = (f.force * 0.4).min(1.0);
        a.feel("fear", 0.06 + 0.10 * much * (1.0 + 0.5 * ph.temper.neuro));
        a.feel("surprise", 0.10 * much);
        a.felt.push(*f);
        let Some(q) = a.fast.as_mut() else { return };
        // (they look where it is, and pull that away, if they can)
        q.left = q.left.min(0.6);
        let low = matches!(f.part, crate::life::med::Part::ThighL | crate::life::med::Part::ThighR | crate::life::med::Part::ShinL | crate::life::med::Part::ShinR | crate::life::med::Part::Hips);
        a.focus = crate::life::live::Focus { at: a.pos + Vec3::Y * if low { 0.5 } else { 1.2 }, who: 0, pull: 1.2, until: self.time + 1.2 };
        if a.say.is_none() && a.rng.chance(0.16) {
            let t = *a.rng.pick(&["It's moving. It's MOVING.", "Get it off my arm. Get it OFF my arm.", "It's warm. Why is it warm?", "It's got a pulse. It isn't mine.", "Don't. Don't tighten. Don't."]);
            self.speak(a, 0, t.to_string(), 0.6);
        }
    }
    /// Who of a nest's is to come on to the stage, and how far off each is.
    pub(in crate::life) fn folk_of_a_nest(&self, nest: u16, you: Vec3) -> Vec<(f32, Id)> {
        let has = |id: Id| self.soc.nest(nest).is_some_and(|n| n.held.contains_key(&id));
        let there = self.live.iter().flatten().filter(|a| has(a.id)).count();
        let (mut held, mut own) = (vec![], vec![]);
        for id in &self.soc.towns[nest as usize].folk {
            if self.at.contains_key(id) || self.soc.live.contains(id) { continue }
            let w = Vec3::from(self.soc.whereabouts(*id));
            if !self.store.loaded(w.x as i32, w.z as i32) { continue }
            let Some(d) = self.soc.seen_in_a_nest(nest, *id, w, you, false) else { continue };
            // (those who live there first: whoever only hangs there can be a figure in a picture for a little longer)
            if has(*id) { held.push((d, *id)); } else { own.push((d * 0.35, *id)); }
        }
        held.sort_by(|a, b| a.0.total_cmp(&b.0));
        held.truncate(MOST.saturating_sub(there));
        own.extend(held);
        own
    }
}
impl Stage {
    /// One comes down near a town while somebody is about: not where they stand, and the ground there is what it is now at once, whether it was in sight or not.
    pub fn a_nest_comes(&mut self, near: u16, full: f32, not: Vec3) -> Option<u16> {
        let id = self.soc.found_nest(near, 3.0, full, crate::civ::own::nest::site::OFF, Some((not.x, not.z, 110.0)))?;
        self.soc.founded.retain(|t| *t != id);
        let land = self.soc.land.clone();
        let t = land.towns[id as usize].clone();
        let by = crate::world::gen::Generator { map: land.map.clone(), over: Some(land.clone()) };
        for z in t.z0 >> 5..=(t.z0 + t.n) >> 5 { for x in t.x0 >> 5..=(t.x0 + t.n) >> 5 {
            // (what nobody has touched is laid out anew; and where somebody has, only what is the nest's own ground)
            let Some(h) = self.store.col(x, z) else { continue };
            let mut new = by.column(x, z);
            {
                let old = h.read();
                (new.light, new.wheels) = (old.light.clone(), std::mem::take(&mut new.wheels));
                if old.edited {
                for b in 0..32 { for a in 0..32 {
                    let (wx, wz) = (x * 32 + a, z * 32 + b);
                    if land.lot_at(wx, wz).is_some_and(|l| l.0 == id) { continue }
                    for y in 0..crate::world::chunk::HEIGHT { let s = old.get(a, y, b); if new.get(a, y, b) != s { new.set(a, y, b, s); } }
                } }
                new.edited = true;
                new.rebuild_top();
                }
                (new.version, new.ground, new.glow, new.tended) = (old.version + 1, old.ground + 1, old.glow, old.tended);
            }
            *h.write() = new;
            for y in (0..crate::world::chunk::HEIGHT).step_by(32) { self.changed((x * 32 + 16, y, z * 32 + 16)); }
        } }
        self.space.forget_far(0.0, 0.0, -1.0);
        Some(id)
    }
}
fn hair_of(ph: &crate::genome::Pheno, age: f32) -> Rgb {
    tone::hair(ph, age)
}
