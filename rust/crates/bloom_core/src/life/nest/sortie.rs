//! How they get their people.
//!
//! A nest knows of a place only what somebody has brought home ([`Known`]). A Skimmer goes out at night and looks where there is light: mostly that is the town next door, because it is next door, and now and then it is one behind
//! three hills. It lies outside the last houses, counts, and comes back. Or somebody who has been fetched is read, and has it written in her where she is from, however far off that is ([`Society::has_told_them`]).
//!
//! Then a Caller takes a man's face off the wall, one of somebody who lives a good way from there, and goes among them as whoever he is: a stranger who is looking for work. Whatever a stranger does he does (`mind.rs`), and
//! in between he looks for one who is a good deal alone; he talks to her, where she is, as often as it takes; and some night when nobody else is about he takes her by the hand. Drovers have no patience: they lie beside a road
//! or behind the last field and wait for whoever comes home late. And the Ferrier takes the craft, if there are enough of them who have been picked out and the night is dark.
//!
//! None of that is on a timetable, and it does not have to go well. How good a moment is stands in [`Society::how_good_a_moment`]: how many people are near, how dark it is, how far she trusts him. Whoever sees it tells the others,
//! a place where it has gone wrong gets too hot for them for a while ([`Known::heat`]), and a face does not last for ever.

use super::duty::Duty;
use super::hunt::before_the_gate;
use super::{At, Caste, Form, Nest};
use crate::life::mind::{Errand, Goal};
use crate::life::person::{Deed, Id, Memory, Role, PLAYER};
use crate::life::society::Society;
use crate::rng::Rng;
use crate::time::{DAY, HOUR};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// How they got to know of a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    /// its lights, from a hill
    #[default]
    Seen,
    /// somebody whom they have is from there
    Read,
    /// somebody was followed home
    Followed,
}
/// What a nest knows of a place where people live.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    /// 0 there is a light over there .. 1 they have stood under every window
    pub sure: f32,
    pub how: How,
    /// when somebody of theirs was there last, in the world's minutes
    pub last: f64,
    /// how much they are looked for there: 0 nobody has noticed anything .. 1 there is a man with a gun behind every door
    pub heat: f32,
    /// those they have their eye on
    pub marks: Vec<Id>,
    pub taken: u32,
}

/// How far somebody has got who is out there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leg {
    /// over the country in the dark, to where there is light
    Looks,
    /// it lies there, outside, and counts
    Counts,
    /// beside a road, or behind the last field
    Lurks,
    /// on his way to them, with a face on
    Goes,
    /// among them
    Among,
    /// to her, and this time to take her along
    Takes,
    /// with her on a lead
    Brings,
    /// home again
    Home,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sortie {
    pub leg: Leg,
    /// which place it is about; `u16::MAX`: none, it only looks
    pub to: u16,
    /// whom he has his eye on, or on a lead
    pub mark: Id,
    pub since: f64,
    /// how often he has been with her, and how often it has come to nothing
    pub met: u8,
    pub tries: u8,
}

/// Beyond the last houses, on the side that a place is seen from.
const OUTSIDE: f32 = 70.0;
/// Longer than that nobody stays away: the face does not last.
const LASTS: f64 = 4.0 * DAY;
/// So near somebody has to be to notice what goes on.
pub const EARSHOT: f32 = 26.0;

impl Nest {
    /// What it knows of a place, to be changed.
    pub(super) fn knows(&mut self, town: u16) -> &mut Known {
        self.known.entry(town).or_default()
    }
    /// How badly they want somebody: 0 there is nobody missing .. 1 every second hook is empty.
    pub fn hungry(&self) -> f32 {
        let of = self.held.len() as f32 / super::plan().room() as f32;
        ((0.62 - of) / 0.5).clamp(0.0, 1.0)
    }
}

impl Society {
    /// Where there is light, seen from a nest at night: the nearer and the larger a place, the sooner it is noticed; and sometimes somebody only walks until they see something.
    fn where_there_is_light(&self, nest: u16, r: &mut Rng) -> (Vec3, u16) {
        let me = &self.land.history.places[nest as usize];
        let v: Vec<(f32, u16)> = self.land.history.living().filter(|p| p.culture < 9 && !p.kept() && !p.kind.theirs()).map(|p| {
            let far = ((p.x - me.x) as f32).hypot((p.z - me.z) as f32);
            let folk = self.towns[p.id as usize].folk.len() as f32;
            let known = self.nest(nest).and_then(|n| n.known.get(&p.id)).map_or(0.0, |k| k.sure);
            (folk.sqrt() / (far + 260.0).powf(1.7) * (1.25 - known), p.id)
        }).collect();
        if v.is_empty() || r.chance(0.12) {
            let (a, d) = (r.f32() * std::f32::consts::TAU, r.range(500.0, 2200.0));
            let p = Vec3::new(me.x as f32 + a.cos() * d, 0.0, me.z as f32 + a.sin() * d);
            return (p, u16::MAX);
        }
        let t = v[r.weighted(&v.iter().map(|q| q.0).collect::<Vec<_>>())].1;
        (self.outside_of(t, Vec3::new(me.x as f32, 0.0, me.z as f32), r), t)
    }
    /// A spot beyond the last houses of a place, on the side that somebody comes from.
    fn outside_of(&self, town: u16, from: Vec3, r: &mut Rng) -> Vec3 {
        let p = &self.land.history.places[town as usize];
        let t = &self.land.towns[town as usize];
        let c = Vec3::new(p.x as f32, 0.0, p.z as f32);
        let way = (from - c).with_y(0.0).normalize_or(Vec3::X);
        let side = Vec3::new(-way.z, 0.0, way.x) * r.range(-0.5, 0.5);
        c + (way + side).normalize() * (t.radius + r.range(OUTSIDE * 0.6, OUTSIDE * 1.7))
    }
    fn on_the_ground(&self, p: Vec3) -> [f32; 3] {
        [p.x, self.land.level(p.x, p.z), p.z]
    }
    /// The walk there, over the country, and so many minutes at the other end of it.
    fn goes_over_land(&mut self, id: Id, to: Vec3, stays: f64, goal: Goal, why: &str, haste: bool) {
        let from = self.whereabouts(id);
        let to = self.on_the_ground(to);
        let now = self.clock.t;
        self.p_mut(id).at = from;
        let arrive = now + self.walk(from, to) / if haste { 1.7 } else { 1.05 };
        let with = self.p(id).cuckoo.as_ref().and_then(|c| c.out.as_ref()).map_or(0, |s| s.mark);
        self.set(id, Errand { goal, lot: None, spot: u16::MAX, with, set_out: now, arrive, until: arrive + stays.max(0.2), from, to, why: why.into(), task: 0, haste });
    }
    fn sortie_mut(&mut self, id: Id) -> Option<&mut Sortie> {
        self.p_mut(id).cuckoo.as_mut()?.out.as_deref_mut()
    }

    /// Is it time for one of them to go out, and how much does it draw them? Nothing by day but for a Caller, who has a face on.
    pub(super) fn drawn_outside(&self, nest: u16, c: Caste) -> f32 {
        let Some(n) = self.nest(nest) else { return 0.0 };
        let h = self.clock.hour();
        let night = self.clock.is_night() as u8 as f32;
        let known: Vec<&Known> = n.known.values().filter(|k| k.sure > 0.25).collect();
        let cool = known.iter().map(|k| k.sure * (1.0 - k.heat)).fold(0.0, f32::max);
        match c {
            // (as long as nothing is known they go every night; and later to see what is new)
            Caste::Skimmer => night * (0.35 + 1.6 / (1.0 + known.len() as f32 * 1.5)),
            Caste::Caller => if (14.0..23.0).contains(&h) { 2.2 * cool * (0.15 + n.hungry()) } else { 0.0 },
            Caste::Drover => night * 0.9 * cool * (0.05 + n.hungry()) * if h > 19.0 || h < 2.0 { 1.0 } else { 0.2 },
            Caste::Ferrier => {
                let picked: usize = known.iter().filter(|k| k.heat < 0.6).map(|k| k.marks.len()).sum();
                night * if n.craft.is_out() || picked < 2 || h > 2.0 && h < 21.0 { 0.0 } else { 0.10 * picked as f32 * n.hungry() }
            }
            _ => 0.0,
        }
    }
    /// It means to go out: what for, that is settled now; and it goes to the gate. False, if there is nothing to go out for.
    pub(super) fn makes_ready(&mut self, id: Id, nest: u16) -> bool {
        let Some(caste) = self.p(id).cuckoo.as_ref().map(|c| c.caste) else { return false };
        let mut r = self.rng.fork("sortie");
        let now = self.clock.t;
        let pick = |s: &Society, r: &mut Rng| -> Option<u16> {
            let me = &s.land.history.places[nest as usize];
            let v: Vec<(f32, u16)> = s.nest(nest)?.known.iter().filter(|k| k.1.sure > 0.25 && k.1.heat < 0.75).filter(|k| s.land.history.places[*k.0 as usize].ended.is_none()).map(|(t, k)| {
                let p = &s.land.history.places[*t as usize];
                let far = ((p.x - me.x) as f32).hypot((p.z - me.z) as f32);
                let lines = s.towns[*t as usize].folk.iter().filter(|i| s.has_a_line(**i)).count() as f32;
                (k.sure * (1.0 - k.heat).powi(2) * lines.sqrt() / (far + 500.0), *t)
            }).filter(|q| q.0 > 0.0).collect();
            (!v.is_empty()).then(|| v[r.weighted(&v.iter().map(|q| q.0).collect::<Vec<_>>())].1)
        };
        let (leg, to) = match caste {
            Caste::Ferrier => {
                // (it stays where it is: it is the craft that goes)
                let marks: Vec<Id> = self.nest(nest).map_or(vec![], |n| n.known.values().filter(|k| k.heat < 0.6).flat_map(|k| k.marks.iter().copied()).collect());
                let mut v: Vec<(f32, Id)> = marks.into_iter().filter(|i| self.has_a_line(*i)).map(|i| (self.how_good_a_moment(0, i), i)).filter(|q| q.0 > 0.34).collect();
                v.sort_by(|a, b| b.0.total_cmp(&a.0));
                v.truncate(1 + r.below(3));
                if !v.is_empty() { let _ = self.sends_the_craft(nest, v.into_iter().map(|q| q.1).collect(), false); }
                return false;
            }
            Caste::Skimmer => (Leg::Looks, self.where_there_is_light(nest, &mut r).1),
            Caste::Drover => { let Some(t) = pick(self, &mut r) else { return false }; (Leg::Lurks, t) }
            Caste::Caller => { let Some(t) = pick(self, &mut r) else { return false }; (Leg::Goes, t) }
            _ => return false,
        };
        if let Some(c) = self.p_mut(id).cuckoo.as_mut() { c.out = Some(Box::new(Sortie { leg, to, mark: 0, since: now, met: 0, tries: 0 })); }
        true
    }
    /// Somebody of theirs goes out now, whatever the hour, because it has been said so. In words, what comes of it.
    pub fn sends_somebody_out(&mut self, nest: u16) -> String {
        let folk: Vec<Id> = self.towns[nest as usize].folk.iter().copied().filter(|i| self.p(*i).alive() && self.is_at_home_there(*i) == Some(nest)).collect();
        let of = |s: &Society, c: Caste| folk.iter().copied().find(|i| s.p(*i).cuckoo.as_ref().is_some_and(|k| k.caste == c && k.out.is_none() && !matches!(k.duty, Duty::Lead(_) | Duty::Hunt(_))));
        let known = self.nest(nest).is_some_and(|n| n.known.values().any(|k| k.sure > 0.25));
        for c in if known { [Caste::Caller, Caste::Drover, Caste::Skimmer] } else { [Caste::Skimmer, Caste::Skimmer, Caste::Skimmer] } {
            let Some(id) = of(self, c) else { continue };
            if !self.makes_ready(id, nest) { continue }
            let to = self.p(id).cuckoo.as_ref().and_then(|c| c.out.as_ref()).map_or(u16::MAX, |s| s.to);
            self.is_bidden(id, Duty::Out);
            let place = self.land.history.places.get(to as usize).map_or("wherever there is light".into(), |p| p.name.clone());
            return match c { Caste::Caller => format!("One of them takes a man's face off the wall, and goes to {place}."), Caste::Drover => format!("One of them goes to lie beside the road, near {place}."), _ => format!("One of them goes out to look at {place}.") };
        }
        "There is nobody at home there who could go.".into()
    }

    /// The next thing for one of them who is not at home, or who is just about to leave. False: whatever anybody would do who is what they pass for.
    pub(in crate::life) fn is_out_there(&mut self, id: Id) -> bool {
        let Some(c) = self.p(id).cuckoo.as_deref() else { return false };
        let (nest, masked) = (c.nest, c.mask.is_some());
        let Some(s) = c.out.as_deref().cloned() else {
            // (somebody has set them down out here. Whoever has a face on is who he says he is, and the others go home, if there is one)
            if masked { return false }
            let gate = self.nest_place(nest, before_the_gate());
            if self.nest(nest).is_none() || self.nest_room(nest).is_none() { return false }
            self.goes_over_land(id, gate, 0.5, Goal::Hide, "it is getting light", false);
            return true;
        };
        let mut r = self.rng.fork("out");
        let (now, at) = (self.clock.t, Vec3::from(self.whereabouts(id)));
        let place = |s: &Society, t: u16| { let p = &s.land.history.places[t as usize]; Vec3::new(p.x as f32, 0.0, p.z as f32) };
        match s.leg {
            Leg::Looks => {
                let (to, t) = if s.to == u16::MAX { self.where_there_is_light(nest, &mut r) } else { (self.outside_of(s.to, at, &mut r), s.to) };
                if let Some(q) = self.sortie_mut(id) { (q.leg, q.to) = (Leg::Counts, t); }
                self.goes_over_land(id, to, r.range(35.0, 90.0) as f64, Goal::Explore, "there is a light over there", false);
            }
            Leg::Counts => {
                self.has_looked_at(id, nest, s.to, at, &mut r);
                if let Some(q) = self.sortie_mut(id) { q.leg = Leg::Home; }
                return self.is_out_there(id);
            }
            Leg::Lurks => {
                // ---- somewhere outside, where people come by who are late; for a few hours, and then somewhere else, or home
                let whom = if s.tries > 0 { self.comes_by(at, s.to) } else { None };
                if let Some(who) = whom {
                    if let Some(q) = self.sortie_mut(id) { (q.leg, q.mark) = (Leg::Takes, who); }
                    return self.is_out_there(id);
                }
                if s.tries > 3 || !self.clock.is_night() { if let Some(q) = self.sortie_mut(id) { q.leg = Leg::Home; } return self.is_out_there(id); }
                if let Some(q) = self.sortie_mut(id) { q.tries += 1; }
                let to = self.outside_of(s.to, place(self, nest), &mut r);
                self.goes_over_land(id, to, r.range(30.0, 70.0) as f64, Goal::Hide, "somebody is always late", false);
            }
            Leg::Goes => {
                if !masked {
                    // ---- at the gate, as one puts on a hat
                    let Some(of) = self.face_for(s.to) else { if let Some(q) = self.sortie_mut(id) { q.leg = Leg::Home; } return self.is_out_there(id); };
                    self.puts_on(id, of);
                    self.faces_changed.push(id);
                }
                if let Some(q) = self.sortie_mut(id) { (q.leg, q.since) = (Leg::Among, now); }
                let to = Vec3::from(self.middle(s.to));
                self.goes_over_land(id, to, r.range(4.0, 12.0) as f64, Goal::Explore, "they say there is work there", false);
            }
            Leg::Among => {
                if self.p(id).town != s.to { self.goes_to_live_in(id, s.to); }
                return self.is_among_them(id, nest, s, &mut r);
            }
            Leg::Takes => {
                // (whoever looks sees how that goes: `Stage::takes_her`. This is for when nobody does)
                let there = self.has_a_line(s.mark) && at.distance(Vec3::from(self.whereabouts(s.mark))) < 40.0;
                if s.met & 0x80 == 0 {
                    // on the way to her
                    if !self.has_a_line(s.mark) { return self.lets_it_be(id) }
                    if let Some(q) = self.sortie_mut(id) { q.met |= 0x80; }
                    let to = Vec3::from(self.whereabouts(s.mark));
                    self.goes_over_land(id, to, 1.0, Goal::Chat, "she is by herself", false);
                    return true;
                }
                if let Some(q) = self.sortie_mut(id) { q.met &= 0x7F; q.tries += 1; }
                let k = if there { self.how_good_a_moment(id, s.mark) } else { 0.0 };
                if k > 0.0 && r.chance((0.15 + k).min(0.92)) { self.has_her(id, s.mark); return self.is_out_there(id); }
                if there { self.she_gets_away(id, s.mark); }
                return self.lets_it_be(id);
            }
            Leg::Brings => {
                let gate = self.nest_place(nest, Vec3::new(48.0, 1.0, 8.0));
                if at.distance(gate) < 16.0 || self.nest_of(s.mark).is_none_or(|n| n.town != nest) {
                    self.is_home_again(id, nest);
                    return self.goes_about_it(id);
                }
                self.goes_over_land(id, gate, 0.3, Goal::Trade, "it is only over the hill", false);
            }
            Leg::Home => {
                let gate = self.nest_place(nest, before_the_gate());
                if at.distance(gate) < 14.0 {
                    self.is_home_again(id, nest);
                    return self.goes_about_it(id);
                }
                self.goes_over_land(id, gate, 0.3, Goal::Hide, "it is time to be gone", s.tries > 0);
            }
        }
        true
    }
    /// It did not work out, or she is not there any more: back among them, or behind the field, or home.
    fn lets_it_be(&mut self, id: Id) -> bool {
        let masked = self.p(id).masked();
        let Some(q) = self.sortie_mut(id) else { return false };
        q.mark = 0;
        q.leg = if q.tries > 2 { Leg::Home } else if masked { Leg::Among } else { Leg::Lurks };
        let to = q.to;
        let nest = self.p(id).cuckoo.as_ref().map_or(0, |c| c.nest);
        if self.nest(nest).and_then(|n| n.known.get(&to)).is_some_and(|k| k.heat > 0.55) { if let Some(q) = self.sortie_mut(id) { q.leg = Leg::Home; } }
        self.is_out_there(id)
    }

    /// It has lain there for an hour, and counted. What it brings home of that; and if somebody came by who is on a journey, it has gone after them.
    fn has_looked_at(&mut self, id: Id, nest: u16, to: u16, at: Vec3, r: &mut Rng) {
        let now = self.clock.t;
        // ---- whoever is on the way somewhere out here: a party of explorers, somebody with a cart
        let party = self.treks.iter().find(|t| { let p = t.at(now); (p[0] - at.x).hypot(p[2] - at.z) < 260.0 }).map(|t| t.home);
        if let (Some(home), Some(n)) = (party, self.nest_mut(nest)) {
            let k = n.knows(home);
            if k.sure < 0.3 { (k.sure, k.how, k.last) = (0.35, How::Followed, now); }
        }
        // ---- and whichever place it is that one sees from here
        let near = self.land.history.living().filter(|p| p.culture < 9 && !p.kept() && !p.kind.theirs()).filter(|p| (p.x as f32 - at.x).hypot(p.z as f32 - at.z) < self.land.towns[p.id as usize].radius + 380.0).map(|p| p.id).collect::<Vec<_>>();
        for t in near {
            let v: Vec<(f32, Id)> = self.towns[t as usize].folk.iter().copied().filter(|i| self.has_a_line(*i)).map(|i| (self.how_much_alone(i) * (0.4 + r.f32()), i)).collect();
            let Some(n) = self.nest_mut(nest) else { return };
            let k = n.knows(t);
            (k.sure, k.last) = ((k.sure + r.range(0.22, 0.40) * if t == to { 1.0 } else { 0.5 }).min(1.0), now);
            for (_, i) in Self::the_best(v, 2) { if !k.marks.contains(&i) { k.marks.push(i); } }
            let over = k.marks.len().saturating_sub(9);
            k.marks.drain(..over);
            // (and now and then somebody who cannot sleep has seen two eyes behind the hedge)
            if r.chance(0.12) {
                k.heat = (k.heat + 0.06).min(1.0);
                let folk: Vec<Id> = self.towns[t as usize].folk.iter().copied().filter(|i| *i > PLAYER && self.p(*i).alive() && !self.p(*i).made() && !self.p(*i).hatched()).collect();
                if !folk.is_empty() { let w = *r.pick(&folk); self.hear(w, &Memory { when: now, act: Deed::Watched, by: id, to: w, place: t, feel: -0.5, sure: 0.6, from: 0, note: "two eyes behind the hedge, and they did not blink".into() }, 0); }
            }
        }
    }
    fn the_best(mut v: Vec<(f32, Id)>, n: usize) -> Vec<(f32, Id)> {
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.truncate(n);
        v
    }
    /// How much somebody is by herself, taken all in all: lives alone, few that she is fond of, goes out a good deal, at the edge of the place.
    fn how_much_alone(&self, id: Id) -> f32 {
        let p = self.p(id);
        let house = p.home.map_or(0, |h| self.dwellers((h.town, h.lot)).len().saturating_sub(1));
        let dear = p.ties.iter().filter(|t| t.who > PLAYER && t.like > 0.35).count();
        let c = &self.land.history.places[p.town as usize];
        let out = p.home.map_or(0.5, |h| { let e = self.entry((h.town, h.lot)); ((e[0] - c.x as f32).hypot(e[2] - c.z as f32) / self.land.towns[p.town as usize].radius.max(1.0)).clamp(0.0, 1.0) });
        0.25 + 0.5 / (1.0 + house as f32) + 0.35 / (1.0 + dear as f32 * 0.35) + 0.35 * out - if p.role.law() || p.role.armed() { 0.5 } else { 0.0 }
    }
    /// How many people there are who would hear it, but for those two. (Whoever is asleep hears less.)
    pub(super) fn within_earshot(&self, at: Vec3, town: u16, not: &[Id]) -> f32 {
        let Some(t) = self.towns.get(town as usize) else { return 0.0 };
        t.folk.iter().chain([&PLAYER]).filter(|i| **i != PLAYER || !self.unseen()).filter(|i| !not.contains(i) && self.p(**i).alive() && !self.p(**i).hatched()).filter(|i| Vec3::from(self.whereabouts(**i)).distance(at) < EARSHOT).map(|i| if self.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Sleep) { 0.3 } else { 1.0 }).sum()
    }
    /// How good a moment it would be to take her, just now: 0 .. 1. `by`: who, if it is one who has a face on and has talked to her.
    pub(super) fn how_good_a_moment(&self, by: Id, her: Id) -> f32 {
        if !self.has_a_line(her) { return 0.0 }
        let p = self.p(her);
        let at = Vec3::from(self.whereabouts(her));
        let n = self.within_earshot(at, p.town, &[by, her]);
        let dark = if self.clock.is_night() { 1.0 } else { 0.25 };
        let out = if self.errands[her as usize].as_ref().is_some_and(|e| e.lot.is_none() || self.clock.t < e.arrive) { 1.0 } else { 0.55 };
        let trust = if by > PLAYER { p.tie(by).map_or(0.0, |t| (t.like * 0.6 + t.trust * 0.7).clamp(0.0, 1.0)) } else { 0.35 };
        let armed = p.role.armed() as u8 as f32 + 0.5 * p.bag.iter().any(|s| s.piece.is_some_and(|q| !q.class.is_tool())) as u8 as f32;
        ((-0.62 * n).exp() * dark * out * (0.40 + 0.75 * trust) * (1.0 - 0.45 * armed.min(1.0))).clamp(0.0, 1.0)
    }
    /// He has seen somebody, and gets up.
    pub(super) fn goes_for(&mut self, by: Id, her: Id) {
        let to = Vec3::from(self.whereabouts(her));
        if let Some(q) = self.sortie_mut(by) { (q.leg, q.mark, q.met) = (Leg::Takes, her, q.met | 0x80); }
        self.goes_over_land(by, to, 1.0, Goal::Chat, "she is by herself", false);
    }
    /// Somebody who comes by out there, at night, by herself: from the last field, from a visit, on the way to the next town.
    fn comes_by(&mut self, at: Vec3, town: u16) -> Option<Id> {
        let v: Vec<(f32, Id)> = self.towns.get(town as usize)?.folk.iter().copied().filter(|i| self.has_a_line(*i) && !self.live.contains(i)).filter(|i| Vec3::from(self.whereabouts(*i)).distance(at) < 230.0).map(|i| (self.how_good_a_moment(0, i), i)).filter(|q| q.0 > 0.30).collect();
        let (k, id) = v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?;
        self.rng.chance(k * 0.6).then_some(id)
    }

    /// He is one of them now, as far as any list goes: a stranger, who has taken a bed somewhere.
    fn goes_to_live_in(&mut self, id: Id, town: u16) {
        let was = self.p(id).town;
        self.towns[was as usize].folk.retain(|x| *x != id);
        if !self.towns[town as usize].folk.contains(&id) { self.towns[town as usize].folk.push(id); }
        let p = self.p_mut(id);
        (p.town, p.home) = (town, None);
        p.coins = p.coins.max(40.0);
        // (what a stranger needs who has come a long way; and he is hungry, for that is what one says)
        (p.need.food, p.need.water, p.need.sleep, p.need.company, p.need.fun) = (0.55, 0.6, 0.8, 0.3, 0.4);
    }
    /// The next hour of one who lives among them. False: he does whatever anybody would do.
    fn is_among_them(&mut self, id: Id, nest: u16, s: Sortie, r: &mut Rng) -> bool {
        let now = self.clock.t;
        let slip = { let hours = ((now - s.since) / HOUR) as f32; let m = self.p_mut(id).cuckoo.as_mut().and_then(|c| c.mask.as_mut()); m.map_or(1.0, |m| { m.slip = m.slip.max(hours / 110.0); m.slip }) };
        let heat = self.nest(nest).and_then(|n| n.known.get(&s.to)).map_or(1.0, |k| k.heat);
        if now - s.since > LASTS || slip > 0.85 || heat > 0.7 || self.nest(nest).is_none_or(|n| n.room() == 0) {
            if let Some(q) = self.sortie_mut(id) { q.leg = Leg::Home; }
            return self.is_out_there(id);
        }
        if let Some(n) = self.nest_mut(nest) { let k = n.knows(s.to); (k.sure, k.last) = ((k.sure + 0.02).min(1.0), now); }
        // ---- whom he has his eye on; and if there is nobody, he looks round
        let mark = if self.has_a_line(s.mark) && self.p(s.mark).town == s.to { s.mark } else {
            let picked = self.nest(nest).and_then(|n| n.known.get(&s.to)).map_or(vec![], |k| k.marks.clone());
            let v: Vec<(f32, Id)> = self.towns[s.to as usize].folk.iter().copied().filter(|i| self.has_a_line(*i)).map(|i| {
                let t = self.p(i).tie(id).map_or(0.0, |t| t.like);
                ((self.how_much_alone(i) + 0.5 * t.max(-0.3) + 0.25 * picked.contains(&i) as u8 as f32).max(0.02).powi(2), i)
            }).collect();
            if v.is_empty() { return false }
            let m = v[r.weighted(&v.iter().map(|q| q.0).collect::<Vec<_>>())].1;
            if let Some(n) = self.nest_mut(nest) { let k = n.knows(s.to); if !k.marks.contains(&m) { k.marks.push(m); } }
            if let Some(q) = self.sortie_mut(id) { (q.mark, q.met) = (m, 0); }
            m
        };
        let k = self.how_good_a_moment(id, mark);
        if k > 0.30 && r.chance(k * 0.8) {
            if let Some(q) = self.sortie_mut(id) { q.leg = Leg::Takes; }
            return self.is_out_there(id);
        }
        // ---- where she is, and awake: to talk to her. The rest of the time he is what he says he is
        let e = self.errands[mark as usize].clone();
        let up = e.as_ref().is_some_and(|e| e.goal != Goal::Sleep && now >= e.arrive && now + 12.0 < e.until);
        if up && r.chance(if s.met == 0 { 0.65 } else { 0.42 }) {
            if let Some(q) = self.sortie_mut(id) { q.met = q.met.saturating_add(1) & 0x7F; }
            let to = self.whereabouts(mark);
            let from = self.whereabouts(id);
            self.p_mut(id).at = from;
            let arrive = now + self.walk(from, to);
            let lot = e.and_then(|e| e.lot);
            let until = arrive + r.range(14.0, 40.0) as f64;
            self.set(id, Errand { goal: Goal::Chat, lot, spot: u16::MAX, with: mark, set_out: now, arrive, until, from, to, why: "she had said he should come by".into(), task: 0, haste: false });
            // (it is said about him that he is a good listener. He has to be)
            let t = self.p_mut(mark).tie_mut(id, now);
            (t.like, t.trust, t.known) = ((t.like + r.range(0.02, 0.14)).min(0.9), (t.trust + r.range(0.0, 0.10)).min(0.8), (t.known + 0.2).min(1.0));
            return true;
        }
        false
    }

    /// He has her by the hand, and something that is warm goes round her neck. Whoever is near enough to hear it hears it.
    pub(in crate::life) fn has_her(&mut self, id: Id, her: Id) {
        let Some(nest) = self.p(id).cuckoo.as_ref().map(|c| c.nest) else { return };
        let town = self.p(her).town;
        let at = Vec3::from(self.whereabouts(her));
        let near: Vec<Id> = self.towns[town as usize].folk.iter().copied().filter(|i| *i != id && *i != her && self.p(*i).alive() && !self.p(*i).made() && !self.p(*i).hatched() && !self.live.contains(i)).filter(|i| Vec3::from(self.whereabouts(*i)).distance(at) < EARSHOT).collect();
        self.is_brought_in(nest, her, At::Walked(id));
        let now = self.clock.t;
        if let Some(q) = self.sortie_mut(id) { (q.leg, q.mark) = (Leg::Brings, her); }
        // (what is taken from her is taken at once)
        let mut seen = 0;
        for w in near {
            if !self.rng.chance(if self.errands[w as usize].as_ref().is_some_and(|e| e.goal == Goal::Sleep) { 0.12 } else { 0.55 }) { continue }
            seen += 1;
            self.hear(w, &Memory { when: now, act: Deed::Snatched, by: id, to: her, place: town, feel: -1.0, sure: 0.9, from: 0, note: "she went with him, and something was round her neck".into() }, 0);
        }
        self.gets_hot(nest, town, 0.06 + 0.22 * (seen as f32).min(3.0));
        if let Some(n) = self.nest_mut(nest) { let k = n.knows(town); k.taken += 1; k.marks.retain(|x| *x != her); }
    }
    /// She has got away from him, and does not keep it to herself.
    pub(in crate::life) fn she_gets_away(&mut self, id: Id, her: Id) {
        let Some(nest) = self.p(id).cuckoo.as_ref().map(|c| c.nest) else { return };
        let (town, now) = (self.p(her).town, self.clock.t);
        let m = Memory { when: now, act: Deed::Seized, by: id, to: her, place: town, feel: -1.0, sure: 1.0, from: 0, note: "his hand was as cold as the pump, and I tore myself loose".into() };
        self.p_mut(her).remember(m.clone());
        { let t = self.p_mut(her).tie_mut(id, now); (t.like, t.trust, t.fear) = (-1.0, -1.0, 1.0); }
        let kin: Vec<Id> = self.p(her).ties.iter().filter(|t| t.who > PLAYER && t.like > 0.2).map(|t| t.who).filter(|w| self.p(*w).alive() && self.p(*w).town == town).take(6).collect();
        for w in kin { self.hear(w, &m, her); }
        self.gets_hot(nest, town, 0.45);
        self.is_seen_through(id, town);
        if let Some(q) = self.sortie_mut(id) { q.tries = q.tries.max(3); }
        self.towns[town as usize].alarm = (self.towns[town as usize].alarm + 0.35).min(1.0);
    }
    /// They are on their guard there.
    pub(in crate::life) fn gets_hot(&mut self, nest: u16, town: u16, much: f32) {
        if let Some(n) = self.nest_mut(nest) { let k = n.knows(town); k.heat = (k.heat + much).min(1.0); }
    }
    /// Back inside the gate: whatever face it had on goes on the wall again, and whoever it has brought goes to a cage.
    fn is_home_again(&mut self, id: Id, nest: u16) {
        let s = self.p(id).cuckoo.as_ref().and_then(|c| c.out.as_deref().cloned());
        let was = self.p(id).town;
        self.leave_post(id);
        if self.takes_off(id) { self.faces_changed.push(id); }
        self.towns[was as usize].folk.retain(|x| *x != id);
        if !self.towns[nest as usize].folk.contains(&id) { self.towns[nest as usize].folk.push(id); }
        let gate = self.nest_place(nest, Vec3::new(48.0, 1.0, 6.5));
        let p = self.p_mut(id);
        (p.town, p.home) = (nest, None);
        p.at = gate.to_array();
        if let Some(c) = p.cuckoo.as_mut() { (c.out, c.duty) = (None, Duty::Idle); }
        if let Some(s) = s.filter(|s| s.leg == Leg::Brings) {
            if self.nest(nest).is_some_and(|n| n.held.get(&s.mark).is_some_and(|h| matches!(h.at, At::Walked(_)))) {
                self.is_caught(nest, s.mark, Vec3::new(48.0, 1.0, 9.0));
                self.p_mut(id).cuckoo.as_mut().expect("one of them").bid = Some(Duty::Lead(s.mark));
            }
        }
    }
    /// What somebody has written in her, whether she likes it or not: where she is from, and who else lives there.
    pub(super) fn has_told_them(&mut self, nest: u16, id: Id) {
        let now = self.clock.t;
        let Some(from) = self.nest(nest).and_then(|n| n.held.get(&id)).map(|h| h.from) else { return };
        if self.land.history.places.get(from as usize).is_none_or(|p| p.ended.is_some() || p.kind.theirs() || p.culture >= 9) { return }
        // (sisters, a mother, a daughter who is grown: that is the same line)
        let kin: Vec<Id> = self.p(id).ties.iter().filter(|t| t.who > PLAYER).map(|t| t.who).filter(|w| self.p(*w).genome.mt == self.p(id).genome.mt && self.has_a_line(*w)).take(3).collect();
        let Some(n) = self.nest_mut(nest) else { return };
        let k = n.knows(from);
        if k.sure < 0.5 { (k.sure, k.how, k.last) = (0.55, How::Read, now); }
        for w in kin { if !k.marks.contains(&w) { k.marks.push(w); } }
    }
    /// Once a day for each nest: people calm down, and forget; and whoever is dead, or gone, is crossed out.
    pub(in crate::life) fn it_cools_down(&mut self, i: usize, days: f32) {
        let k = 0.86f32.powf(days);
        let marks: Vec<(u16, Vec<Id>)> = self.nests[i].known.iter().map(|(t, k)| (*t, k.marks.iter().copied().filter(|m| self.has_a_line(*m)).collect())).collect();
        for (t, m) in marks { if let Some(q) = self.nests[i].known.get_mut(&t) { (q.heat, q.marks) = (q.heat * k, m); } }
    }
    /// Is that somebody who has been in there, and was got out of it, or got out?
    pub fn has_been_theirs(&self, id: Id) -> bool {
        self.p(id).memory.iter().any(|m| m.act == Deed::Snatched && super::words::FETCHED.contains(&m.note.as_str())) && self.nest_of(id).is_none() && self.p(id).role != Role::Stock
    }
    /// Somebody on a lead behind one of them, out in the country: a lead's length behind, on whatever ground there is.
    pub(in crate::life) fn walked_behind(&self, by: Id) -> Option<(Vec3, Vec3)> {
        let at = Vec3::from(self.whereabouts(by));
        let c = self.p(by).cuckoo.as_ref()?;
        if let Some(p) = c.trail.iter().rev().map(|p| Vec3::from(*p)).find(|p| (*p - at).with_y(0.0).length() > 1.7) { return Some((p, (at - p).with_y(0.0).normalize_or(Vec3::Z))) }
        let e = self.errands[by as usize].as_ref()?;
        let way = (Vec3::from(e.to) - Vec3::from(e.from)).with_y(0.0).normalize_or(Vec3::Z);
        let p = at - way * 1.9;
        Some((Vec3::new(p.x, if self.live.contains(&by) { at.y } else { self.land.level(p.x, p.z) }, p.z), way))
    }
}
/// (for whoever wants to know what one of them says it is there for)
pub fn cages(n: &Nest) -> usize {
    n.held.values().filter(|h| matches!(h.at, At::Seat(Form::Caged, _))).count()
}
