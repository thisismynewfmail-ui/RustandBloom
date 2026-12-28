//! What it keeps: the silo, the cloakroom and the stack; and who sends for any of it.
//!
//! Whatever has been put away is still there. A leg hangs on the hook it was hung on, and is the leg it was; a head sits where the hoop let go of it, and knows its neighbours by now.
//! Upstairs there is a shop with racks in it, and as often as there is a gap in one of those something is fetched out down here, goes along the belt and up on the
//! chain, and is on a peg behind the counter a few minutes later with a price on it. Whoever has paid for somebody in the silo can go down and watch them brought out, or wait at the top.
//!
//! When nothing comes, and nobody has sent for anything, they see to what they have. Nobody has asked them to. A thing that has hands has to do something with them.

use super::floor::Floor;
use super::*;
use crate::droid::press::How;
use crate::droid::Berth;
use crate::life::item::Stack;
use crate::life::person::PLAYER;
use crate::rng::{hash, Rng};
use crate::world::berths;
use crate::world::props::p;

/// The ways all three of them have, in the same order.
pub const PUT_AWAY: u8 = 0;
pub const FETCH: u8 = 1;
pub const PASTIME: u8 = 2;
/// So many cubes there may be before the oldest of them has to go after all.
const HIGH: usize = 22;
/// And so many who are nobody any more in the silo.
const DARK: usize = 8;

/// Is it a machine that keeps things?
pub fn stores(kind: u16) -> bool {
    matches!(kind, p::CHOIR | p::LIBRARY | p::STACKER)
}

impl Mill {
    /// What there is in it that is on the books of the plant: which of its places, and which load. (Those who sit in the silo and are somebody have the place itself: `Berth::Set`.)
    pub fn kept(&self, k: usize) -> impl Iterator<Item = (u8, &Load)> {
        self.loads.iter().filter_map(move |l| match l.spot { Spot::Kept { st, place } if st as usize == k => Some((place, l)), _ => None })
    }
    /// The first of its places that nobody is in.
    pub(super) fn room_for(&self, s: &Society, f: &Floor, k: usize) -> Option<u8> {
        let st = &f.stands[k];
        let mut taken: Vec<u8> = self.kept(k).map(|q| q.0).collect();
        if st.q.kind == p::CHOIR {
            taken.extend(s.whoever_is_in(st.q.id).into_iter().map(|q| q.0));
        }
        // (they are not filled from one end: it looks as if somebody had thought about it)
        let n = st.rig.places as u32;
        (0..n).map(|i| ((i * 7 + 3) % n) as u8).find(|i| !taken.contains(i))
    }
    /// It is in its place, and the hand is empty. The machine is not through yet: it straightens it, and goes home.
    pub(super) fn is_put_there(&mut self, s: &mut Society, f: &Floor, k: usize) {
        let id = std::mem::take(&mut self.stations[k].hands[0]);
        let Some(n) = self.loads.iter().position(|l| l.id == id) else { return };
        let place = self.loads[n].cargo.map_or(0, |c| c.to);
        for y in self.loads.iter_mut().filter(|y| y.waits == id) { y.waits = 0 }
        if let (p::CHOIR, Some(i)) = (self.stations[k].kind, self.loads[n].what.who()) {
            self.loads.remove(n);
            s.sits_in_the_choir(i, self.lot, f.stands[k].q.clone(), place);
            return;
        }
        let l = &mut self.loads[n];
        (l.spot, l.was, l.fresh, l.since) = (Spot::Kept { st: k as u8, place }, None, 9.0, s.clock.t);
        self.say(News::Went { load: id });
    }
    /// The lids are down: nobody can be heard in there just now, whatever they say.
    pub fn hushed(&self, k: usize) -> bool {
        let q = &self.stations[k];
        q.kind == p::CHOIR && !q.idle() && q.way == PASTIME && q.i > 0
    }

    /// Nothing has come. Has somebody paid for one of them; is there a gap upstairs that one of them would go into; or is it so quiet that it can see to what it has?
    pub(super) fn sees_to_its_own(&mut self, s: &mut Society, f: &Floor, k: usize) -> bool {
        if !stores(self.stations[k].kind) {
            return false;
        }
        let q = &mut self.stations[k];
        if q.rest < q.looks {
            return false;
        }
        let mut r = Rng::new(hash(s.seed, &[self.lot.1 as i64, k as i64, q.count as i64, (q.rest * 4.0) as i64, 0x57E5]));
        q.looks = q.rest + r.range(9.0, 26.0);
        // (one thing after another: what is on its way up is not there yet)
        let up = self.loads.iter().filter(|l| l.fate == Fate::Up).count();
        if self.stations[k].kind == p::CHOIR {
            if let Some(n) = self.bought.iter().position(|b| self.sits_where(s, f, k, b.0).is_some()) {
                let (who, by) = self.bought.remove(n);
                return self.brings_out(s, f, k, who, by);
            }
        }
        if up < 3 {
            if let Some(what) = self.wanted_upstairs(s, f, k, &mut r) {
                return match what { Of::Who(i) => self.brings_out(s, f, k, i, 0), Of::Load(id) => self.fetches_down(s, f, k, id, Fate::Up) };
            }
        }
        // (and of the dark ones in the silo: they sit there for the look of it, and every place that one of them has is one that somebody could have had)
        if self.kept(k).count() > match self.stations[k].kind { p::STACKER => HIGH, p::CHOIR => DARK, _ => usize::MAX } {
            // somebody has to go, or there is no room for the next: whoever has been there longest
            if let Some(id) = self.kept(k).min_by(|a, b| a.1.since.total_cmp(&b.1.since)).map(|q| q.1.id) {
                return self.fetches_down(s, f, k, id, Fate::Jaw);
            }
        }
        let often = match self.stations[k].kind { p::LIBRARY => 0.30, p::STACKER => 0.16, _ => 0.05 };
        self.stations[k].rest > 40.0 && r.chance(often) && self.passes_the_time(s, f, k, &mut r)
    }
    /// It takes one of them down, and has a look at it, and puts it back; or it has them be quiet.
    pub(super) fn passes_the_time(&mut self, s: &mut Society, f: &Floor, k: usize, r: &mut Rng) -> bool {
        if self.stations[k].kind == p::CHOIR {
            return self.goes_through(s.seed, f, k, PASTIME);
        }
        let v: Vec<u32> = self.kept(k).map(|q| q.1.id).collect();
        !v.is_empty() && { let id = *r.pick(&v); self.begin(s, f, k, id, PASTIME) }
    }
    /// Which of its places somebody sits in, if it is one of its places they sit in.
    fn sits_where(&self, s: &Society, f: &Floor, k: usize, who: Id) -> Option<u8> {
        match s.p(who).droid.as_ref()?.berth { Berth::Set(prop, place) if prop == f.stands[k].q.id => Some(place), _ => None }
    }
    /// What of it would go into a gap in the shop.
    fn wanted_upstairs(&self, s: &Society, f: &Floor, k: usize, r: &mut Rng) -> Option<Of> {
        let lot = self.lot;
        let coming = |q: &dyn Fn(&Load) -> bool| self.loads.iter().filter(|l| l.fate == Fate::Up && q(l)).count();
        match self.stations[k].kind {
            p::CHOIR => {
                // (it does not give them away as long as it looks half empty)
                // (nor does it send up anybody who has been paid for, as if they were nobody's)
                let mut v = s.whoever_is_in(f.stands[k].q.id);
                v.retain(|q| s.p(q.1).droid.as_ref().is_some_and(|d| d.owner == 0));
                let gaps = s.gaps_on_the_shelves(lot);
                if v.len() < 12 || gaps <= coming(&|l| l.what.who().is_some()) || !r.chance(0.5) {
                    return None;
                }
                Some(Of::Who(r.pick(&v).1))
            }
            p::LIBRARY => {
                let have = |seat: fn(Seat) -> bool| s.lots.get(&lot).map_or(0, |f| f.stock.iter().filter_map(|x| x.lump.as_deref()).filter(|x| seat(x.seat())).count());
                let short: Option<fn(Seat) -> bool> = if have(Seat::arm) + coming(&|l| matches!(&l.what, What::Part(x, _) if x.seat().arm())) < 6 { Some(Seat::arm) } else if have(Seat::leg) + coming(&|l| matches!(&l.what, What::Part(x, _) if x.seat().leg())) < 5 { Some(Seat::leg) } else { None };
                let short = short?;
                self.kept(k).filter(|q| matches!(&q.1.what, What::Part(x, _) if short(x.seat()))).max_by(|a, b| { let w = |l: &Load| if let What::Part(x, _) = &l.what { x.worth() } else { 0.0 }; w(a.1).total_cmp(&w(b.1)) }).map(|q| Of::Load(q.1.id))
            }
            // a cube that says something is worth more than one that does not
            p::STACKER => (coming(&|l| l.cargo.is_some_and(|c| c.sort == crate::world::rig::Sort::Cube)) == 0 && s.free_plinth(lot).is_some() && r.chance(0.4)).then(|| self.kept(k).filter(|q| q.1.what.who().is_some()).map(|q| Of::Load(q.1.id)).next()).flatten(),
            _ => None,
        }
    }
    /// One of those that hang there, or stand there, is fetched out, and goes on from there.
    pub(super) fn fetches_down(&mut self, s: &mut Society, f: &Floor, k: usize, id: u32, to: Fate) -> bool {
        let Some(l) = self.load_mut(id) else { return false };
        let was = (l.fate, l.seen_to);
        (l.fate, l.seen_to) = (to, l.seen_to | done::SORTED);
        if self.begin(s, f, k, id, FETCH) {
            return true;
        }
        if let Some(l) = self.load_mut(id) { (l.fate, l.seen_to) = was }
        false
    }
    /// Somebody who sits in the silo is fetched out of it: from there on they are on the line again, and it goes up. `by`: who has paid for them.
    pub(super) fn brings_out(&mut self, s: &mut Society, f: &Floor, k: usize, who: Id, by: Id) -> bool {
        let Some(place) = self.sits_where(s, f, k, who) else { return false };
        s.works.next += 1;
        let id = s.works.next;
        let mut l = Load::new(id, What::Who(who), Spot::Kept { st: k as u8, place }, hash(s.seed, &[id as i64, 0x5EED]) as u32);
        (l.fate, l.from, l.seen_to, l.since) = (Fate::Up, by, 31, s.clock.t);
        self.loads.push(l);
        let at = s.whereabouts(who);
        s.put_android(who, Berth::Line(id), at);
        if s.live.contains(&who) { s.works.touched.push(who) }
        self.measured(s, id);
        self.begin(s, f, k, id, FETCH)
    }
    /// Somebody has paid for one of those in the silo.
    pub(super) fn is_bought_down_there(&mut self, who: Id, by: Id) {
        if !self.bought.iter().any(|b| b.0 == who) { self.bought.push((who, by)) }
        for q in self.stations.iter_mut().filter(|q| q.kind == p::CHOIR) { q.looks = 0.0 }
    }
    /// Is that way one it can go with what it has itself? Then it begins with it.
    pub(super) fn is_asked(&mut self, s: &mut Society, f: &Floor, k: usize, way: u8) -> bool {
        let mut r = Rng::new(hash(s.seed, &[self.stations[k].count as i64, way as i64, k as i64, 0xA54D]));
        match (self.stations[k].kind, way) {
            (p::CHOIR, FETCH) => { let mut v = s.whoever_is_in(f.stands[k].q.id); v.retain(|q| s.p(q.1).droid.as_ref().is_some_and(|d| d.owner == 0)); !v.is_empty() && { let who = r.pick(&v).1; self.brings_out(s, f, k, who, 0) } }
            (_, FETCH) => { let v: Vec<u32> = self.kept(k).map(|q| q.1.id).collect(); !v.is_empty() && { let id = *r.pick(&v); self.fetches_down(s, f, k, id, Fate::Up) } }
            (_, PASTIME) => self.passes_the_time(s, f, k, &mut r),
            _ => false,
        }
    }

    /// It has come up on the chain: into the shop with it.
    pub(super) fn has_come_up(&mut self, s: &mut Society, l: Load) {
        let lot = self.lot;
        match l.what {
            What::Who(i) => {
                s.is_brought_up(i, lot, l.from);
                self.say(News::Brought { who: i, by: l.from });
            }
            What::Part(x, None) => s.shelve(lot, Stack::part(x)),
            _ => self.is_put_away(s, l),
        }
    }

    /// The stores as they are on the first morning. Nobody remembers them empty.
    pub(super) fn is_filled(&mut self, s: &mut Society, f: &Floor) {
        let tier = s.land.towns[self.lot.0 as usize].lots[self.lot.1 as usize].order.tier.min(4) as usize;
        let mut r = Rng::new(hash(s.seed, &[self.lot.0 as i64, self.lot.1 as i64, 0x57F1]));
        for k in 0..f.stands.len() {
            let n = match f.stands[k].q.kind { p::LIBRARY => 15 + 3 * tier + r.below(5), p::STACKER => 9 + tier + r.below(5), p::CHOIR => 2 + r.below(4), _ => continue };
            // ---- half of the silo is full, and of those nearly everybody is on: nobody has ever come round to see to that. They were there before whoever sees to them now
            if f.stands[k].q.kind == p::CHOIR {
                let q = f.stands[k].q.clone();
                for _ in s.whoever_is_in(q.id).len()..14 + 2 * tier + r.below(6) {
                    let Some(place) = self.room_for(s, f, k) else { break };
                    let id = s.has_sat_in(&q, place, self.lot);
                    s.sits_in_the_choir(id, self.lot, q.clone(), place);
                }
            }
            for i in 0..n {
                let Some(place) = self.room_for(s, f, k) else { break };
                let mut d = flow::a_husk(s, self.lot, r.next_u64());
                let what = match f.stands[k].q.kind {
                    p::LIBRARY => {
                        let Some(x) = (0..6).find_map(|_| d.take(*r.pick(&Seat::LIMBS))).filter(|x| !x.limb.broken()) else { continue };
                        What::Part(x, None)
                    }
                    p::CHOIR => What::Part(Lump::from(d.head), None),
                    // (three or four of them are somebody)
                    _ if i % 4 == 1 => What::Who(flow::somebody(s, self.lot, r.next_u64())),
                    _ => What::Husk(Box::new(d)),
                };
                s.works.next += 1;
                let id = s.works.next;
                let mut l = Load::new(id, what, Spot::Kept { st: k as u8, place }, r.next_u64() as u32);
                (l.fate, l.seen_to, l.since) = (Fate::Apart, 31, s.clock.t - r.range(600.0, 40000.0) as f64);
                let who = l.what.who();
                self.loads.push(l);
                // (those who did not come through it are dark, and are in there as well. These did)
                if let Some(d) = who.and_then(|i| s.people[i as usize].droid.as_deref_mut()) {
                    d.head.grade = d.head.grade.max(2);
                    d.charge = d.charge.max(0.45);
                    if let Some(t) = &mut d.torso { t.mark = 3 }
                }
                if f.stands[k].q.kind == p::STACKER {
                    self.presses(s, id, How::Cube);
                }
                if let Some(i) = who.filter(|i| s.p(*i).alive()) {
                    let at = s.whereabouts(i);
                    s.put_android(i, Berth::Line(id), at);
                    let q = &mut s.people[i as usize];
                    // (that was some weeks ago. One does not go on screaming)
                    (q.mood.fear, q.mood.sadness) = (0.3, 0.5);
                }
                self.measured(s, id);
            }
        }
    }
}
/// One of those it keeps: somebody who has the place itself, or something that is on the books of the plant.
enum Of {
    Who(Id),
    Load(u32),
}

impl Society {
    /// How many places there are upstairs, on the racks in the shop, for a head that anybody could buy.
    pub(super) fn gaps_on_the_shelves(&self, l: Place) -> usize {
        self.furniture(l, |k| k == p::HEAD_SHELF).into_iter().map(|q| berths::sockets(q.kind).saturating_sub(self.whoever_is_in(q.id).len())).sum()
    }
    /// A round stand in the shop with nobody on it.
    pub(super) fn free_plinth(&self, l: Place) -> Option<u32> {
        let taken: Vec<u32> = self.towns[l.0 as usize].folk.iter().filter_map(|i| match self.p(*i).droid.as_ref()?.berth { Berth::Set(q, _) => Some(q), _ => None }).collect();
        self.furniture(l, |k| k == p::PLINTH).into_iter().map(|q| q.id).find(|q| !taken.contains(q))
    }
    /// They are upstairs, with the light of the street on them: on a rack, if they are only a head, and if they are a cube, on a stand by the window. `by`: who has paid for them.
    pub(super) fn is_brought_up(&mut self, id: Id, l: Place, by: Id) {
        let cube = self.p(id).droid.as_ref().is_some_and(|d| d.press.is_some());
        let price = self.p(id).droid.as_deref().map(|d| if cube { (d.mass() * 0.35).round().max(6.0) } else { super::super::bay::for_a_head(d, &self.clock) });
        // (somebody has been paid for, and the racks are full. Then one of those who are nobody's goes down instead)
        if by != 0 && !cube && self.free_place(l, |k| k == p::HEAD_SHELF).is_none() {
            let one = self.furniture(l, |k| k == p::HEAD_SHELF).into_iter().flat_map(|q| self.whoever_is_in(q.id)).map(|q| q.1).find(|i| self.p(*i).droid.as_ref().is_some_and(|d| d.owner == 0));
            if let Some((i, s)) = one.zip(self.free_place(l, |k| k == p::CHOIR)) { self.sits_in(i, 0, &s) }
        }
        if cube {
            self.into_the_window(l, id, price.unwrap_or(9.0));
            // (every stand is taken: then they are by the door)
            if matches!(self.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Line(_))) { self.is_put_by_the_door(id, l) }
        } else if let Some(q) = self.free_place(l, |k| k == p::HEAD_SHELF).or_else(|| if by == 0 { self.free_place(l, berths::rack) } else { None }) {
            self.sits_in(id, 0, &q);
        } else {
            self.is_put_by_the_door(id, l);
        }
        let q = &mut self.people[id as usize];
        // (there are windows)
        q.mood.surprise = 0.5;
        q.need.safety = (q.need.safety + 0.15).min(1.0);
        let Some(d) = q.droid.as_deref_mut() else { return };
        d.charge = d.charge.max(0.5);
        if by == 0 || d.owner != by {
            (d.owner, d.firm, d.price) = (0, Some(l), price);
        } else {
            d.price = None;
            if by != PLAYER && self.p(by).alive() { self.goes_home_with(id, by) }
        }
    }
    fn is_put_by_the_door(&mut self, id: Id, l: Place) {
        let at = self.entry(l);
        self.put_android(id, Berth::Free, at);
        // (whoever is looking has to see them there, and not at the top of the chain)
        if self.live.contains(&id) { self.works.touched.push(id) }
    }
    /// One more in the choir.
    pub(super) fn sits_in_the_choir(&mut self, id: Id, l: Place, q: crate::world::props::Prop, place: u8) {
        let price = self.p(id).droid.as_deref().map(|d| super::super::bay::for_a_head(d, &self.clock));
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            (d.owner, d.firm, d.price) = (0, Some(l), price);
            d.charge = d.charge.max(0.5);
        }
        let at = berths::placed(&q, place);
        let (_, turn, o) = at.to_scale_rotation_translation();
        let f = turn * glam::Vec3::NEG_Z;
        self.sits_in(id, 0, &berths::Place { prop: q.id, place, kind: q.kind, at: o.into(), yaw: (-f.x).atan2(-f.z), lot: Some(l.1), tier: q.tier });
    }
    /// The yards and the works, for whoever opens a world that was put away before there was anything under them.
    pub fn dug_under(&self) -> Vec<Place> {
        self.houses().into_iter().map(|q| q.0).collect()
    }
    /// The old sheds are gone. Whoever stood on their shelves stood on the pavement for as long as it took, and has been put on the new ones; those of them for whom there is no room
    /// up there are down with the others.
    pub fn yards_are_opened(&mut self) {
        // (whoever was waiting at the old bench for somebody to have time to undo them goes the way that everybody goes now)
        let y = self.yards();
        let waited: Vec<super::super::bay::Job> = self.works.jobs.extract_if(.., |j| j.ask == super::super::bay::Ask::Undo && y.contains(&j.lot)).collect();
        for l in y {
            let v = self.on_the_shelves(l);
            // (they are on something that is there: then it was never the old shed)
            let there: Vec<u32> = self.furniture(l, |k| berths::sockets(k) > 0).into_iter().map(|q| q.id).collect();
            if !v.is_empty() && v.iter().all(|i| matches!(self.p(*i).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, _)) if there.contains(&q))) {
                continue;
            }
            self.turned_out(l);
            for id in v { self.onto_a_shelf(id, l) }
        }
        // (last of all: whoever has nothing to stand on is turned out with the rest)
        for j in waited { if let Some(id) = j.whom().filter(|i| self.p(*i).alive()) { self.goes_in(id, 0, j.lot, None); } }
    }
    /// Do they sit behind a lid, and is it shut just now? Nobody hears them then.
    pub(in crate::life) fn behind_a_lid(&self, id: Id) -> bool {
        let Some(Berth::Set(prop, _)) = self.p(id).droid.as_ref().map(|d| d.berth) else { return false };
        // (it is asked for everybody in the town who is about to say something, and nearly all of them sit somewhere else)
        self.works.mills.iter().any(|m| m.stations.iter().enumerate().any(|(k, q)| q.kind == p::CHOIR && m.hushed(k) && self.floor_of(m.lot).is_some_and(|f| f.stands.get(k).is_some_and(|s| s.q.id == prop))))
    }
    /// Is that somebody who sits down there, and has to be fetched up before anybody could take them along?
    pub(in crate::life) fn is_down_there(&self, id: Id, l: Place) -> bool {
        let Some(Berth::Set(prop, _)) = self.p(id).droid.as_ref().map(|d| d.berth) else { return false };
        self.mill(l).is_some() && self.floor_of(l).is_some_and(|f| f.all(p::CHOIR).any(|k| f.stands[k].q.id == prop))
    }
    /// Whoever has just been paid for, and is on the rail behind the counter or in the silo, is fetched for whoever has paid. True, if that is where they are.
    pub(in crate::life) fn is_sent_for(&mut self, id: Id, by: Id, l: Place) -> bool {
        let down = self.is_down_there(id, l);
        let Some(m) = self.mill_mut(l) else { return false };
        if down {
            m.is_bought_down_there(id, by);
            return true;
        }
        m.sends_for(id, by)
    }
}
