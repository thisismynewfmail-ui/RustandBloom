//! What a beat does to whoever is in it, and what becomes of them after that.
//!
//! A machine only says that it takes the left arm. That an arm has come off somebody who will remember it, that it is a grade the worse for it, that it
//! hangs in the shop the next minute with a price on it: all that is done here, through the same doors as when a fitter does it (`life::works`), and it is
//! done once, whether anybody saw it or not.
//!
//! Who goes where is decided here as well. It is not cruel, and it is not fair; it goes by what they are worth, by how much room there is, and by what whoever
//! brought them has ticked on the form.

use super::floor::{Floor, To};
use super::*;
use crate::civ::track::How as Way;
use crate::droid::press::{How, Press, Pressed};
use crate::droid::{book, Berth, Class};
use crate::life::item::{CELL, IRON_INGOT, SCRAP, SPENT_CELL, WIRE};
use crate::life::made::Draft;
use crate::life::person::Role;
use crate::life::works::Leave;
use crate::life::yard::Stuff;
use crate::mood::Mood;
use crate::rng::{hash, hash01, Rng};
use crate::world::props::p;
use crate::world::rig::{self, Does, Sort, Touch};
use glam::Vec3;

/// So many may hang on the rail behind the counter.
const SHOWN: usize = 9;
/// How often a cart comes, seconds of the plant; and how often there is somebody on it who has not been switched off, near by and far away.
const CART: f32 = 52.0;
const ALIVE: f32 = 1500.0;

impl Mill {
    // ---------------------------------------------------------------- what a machine has to know of it

    /// Measured, and how frightened they are just now.
    pub(super) fn measured(&mut self, s: &Society, id: u32) -> Cargo {
        let Some(l) = self.load_mut(id) else { return Cargo::only_head() };
        let fear = |who: Id| { let q = s.p(who); (q.mood.fear + 0.5 * q.droid.as_ref().map_or(0.0, |d| d.dread)).clamp(0.0, 1.0) };
        let c = match (&l.cargo, &l.what) {
            (Some(c), _) => *c,
            (_, What::Who(who)) => s.p(*who).droid.as_deref().map_or(Cargo::only_head(), |d| of_droid(d, 0.0)),
            (_, What::Husk(d)) => Cargo { soul: false, awake: false, ..of_droid(d, 0.0) },
            (_, What::Part(x, press)) => of_part(x, *press),
            (_, What::Loose(k, _)) => heap(*k, Sort::Loose),
            (_, What::Metal(k) | What::Ingot(k)) => heap(*k, Sort::Metal),
            (_, What::Thing(_) | What::Yoke) => Cargo { half: Vec3::splat(3.0), ..Cargo::a_limb(false) },
        };
        let c = match &l.what { What::Who(who) => Cargo { fear: fear(*who), awake: s.p(*who).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0), ..c }, _ => c };
        let c = Cargo { to: if l.cargo.is_some() { c.to } else { l.to }, ..c };
        l.cargo = Some(c);
        c
    }
    /// Something has been done to it: it is measured again. (Where it is to go is as it was.)
    fn changed(&mut self, id: u32) {
        if let Some(l) = self.load_mut(id) {
            if let Some(c) = l.cargo.take() { l.to = c.to }
        }
    }

    // ---------------------------------------------------------------- who wants what

    /// Does that machine want it, as it comes by?
    pub(super) fn wanted(&self, s: &Society, f: &Floor, k: usize, id: u32) -> bool {
        let Some(l) = self.load(id).filter(|l| l.passed >> (k as u64 % 64) & 1 == 0) else { return false };
        let had = |b: u8| l.seen_to & b != 0;
        let c = l.cargo.unwrap_or_else(|| match &l.what { What::Who(w) => s.p(*w).droid.as_deref().map_or(Cargo::only_head(), |d| of_droid(d, 0.0)), What::Husk(d) => of_droid(d, 0.0), What::Part(x, q) => of_part(x, *q), _ => heap(1.0, Sort::Loose) });
        let body = c.sort == Sort::Body;
        let limbs = Seat::LIMBS.into_iter().any(|q| c.has(q));
        match f.stands[k].q.kind {
            // (whoever is nobody has mostly been through somebody's hands already)
            p::VALET => body && !had(done::STRIPPED) && (l.what.who().is_some() || l.seed % 4 == 0),
            p::HOSE_CAGE => body && !had(done::WASHED) && (l.what.who().is_some() || l.seed % 5 < 3),
            p::ASSAYER => body && !had(done::JUDGED),
            p::SPREAD => body && l.fate == Fate::Apart && limbs,
            p::CROWN_LIFT => body && l.fate == Fate::Apart && !limbs && c.has(Seat::Head) && c.has(Seat::Torso),
            p::WINDER => body && l.fate == Fate::Apart && !c.has(Seat::Head) && !had(done::OPENED),
            p::BOX_PRESS => l.fate == Fate::Box,
            p::HAMMER => l.fate == Fate::Hammer,
            p::JAW => true,
            p::PICKER => true,
            // (one that is dark is put in among them now and then, so that there is no gap)
            p::CHOIR => c.sort == Sort::Head && !matches!(l.fate, Fate::Remade | Fate::Up) && !l.fate.down() && (c.soul || l.seed % 6 == 0) && self.room_for(s, f, k).is_some(),
            p::LIBRARY => matches!(&l.what, What::Part(x, None) if x.seat().arm() || x.seat().leg()) && l.fate != Fate::Up && !l.fate.down() && self.room_for(s, f, k).is_some() && (matches!(&l.what, What::Part(x, _) if self.keeps(s, x)) || l.seed % 5 == 0),
            // (nothing can be put on top of one that has somebody's head on it)
            p::STACKER => c.sort == Sort::Cube && !had(done::HEADED) && !had(done::SORTED) && l.fate != Fate::Up && l.seed % 4 != 0 && self.room_for(s, f, k).is_some(),
            p::STITCHER => l.fate == Fate::Remade,
            p::QUENCH => matches!(l.what, What::Ingot(_)) || c.sort == Sort::Cube,
            p::LADLE | p::CASTER => c.sort == Sort::Metal,
            p::SEPARATOR => c.sort == Sort::Loose,
            _ => true,
        }
    }
    /// Is a part worth a hook to them; or, of a body, a hook in the shop?
    fn keeps(&self, s: &Society, x: &Lump) -> bool {
        if x.limb.broken() || x.worth() < 0.6 || x.seat() == Seat::Head {
            return false;
        }
        let trunk = x.seat() == Seat::Torso;
        let (have, most) = if trunk {
            let there = s.lots.get(&self.lot).map_or(0, |f| f.stock.iter().filter_map(|q| q.lump.as_deref()).filter(|q| q.seat() == Seat::Torso).count());
            (there + self.loads.iter().filter(|l| l.fate == Fate::Up && matches!(&l.what, What::Part(q, _) if q.seat() == Seat::Torso)).count(), 6)
        } else {
            (self.loads.iter().filter(|l| matches!(l.spot, Spot::Kept { st, .. } if self.stations[st as usize].kind == p::LIBRARY)).count(), 34)
        };
        have < most && (have * 2 < most || x.limb.grade >= 2)
    }
    /// Which of its places, or by which of its ports.
    pub(super) fn where_to(&self, s: &Society, f: &Floor, k: usize, id: u32) -> u8 {
        let Some(l) = self.load(id) else { return 0 };
        match f.stands[k].q.kind {
            p::PICKER => match (&l.what, l.fate.down()) {
                (What::Who(_), false) => 1,
                (What::Part(x, None), false) if x.seat() != Seat::Head && self.keeps(s, x) => 2,
                _ => 3,
            },
            // (what it takes down goes back to where it was)
            p::CHOIR | p::STACKER | p::LIBRARY if matches!(l.spot, Spot::Kept { .. }) => if let Spot::Kept { place, .. } = l.spot { place } else { 0 },
            p::CHOIR | p::STACKER => self.room_for(s, f, k).unwrap_or(0),
            // (and what is not worth a hook goes in at the side)
            p::LIBRARY => if matches!(&l.what, What::Part(x, None) if self.keeps(s, x)) { self.room_for(s, f, k).unwrap_or(255) } else { 255 },
            // (it knows what it is going to say before it has looked)
            p::ASSAYER => match self.verdict(s, f, id) { Fate::Whole => 1, q if q.down() => 3, _ => 2 },
            // (a trunk that somebody can still use goes on the belt, and the rest hangs there until it is dropped)
            p::WINDER => if matches!(&l.what, What::Part(x, None) if self.keeps(s, x)) { 2 } else { 1 },
            _ => 0,
        }
    }
    /// And which of its ways, when nobody has said.
    pub(super) fn way_for(&self, s: &Society, f: &Floor, k: usize, id: u32) -> u8 {
        let Some(l) = self.load(id) else { return 0 };
        let n = f.stands[k].rig.ways.len() as u8;
        let who = l.what.who();
        let die = hash01(s.seed, &[id as i64, k as i64, self.stations[k].count as i64, 0x3A1]);
        let way = match f.stands[k].q.kind {
            // (whoever has nothing on has only got pockets)
            p::VALET if who.is_none_or(|i| s.p(i).wear.items.is_empty()) => 1,
            // whoever is awake to it has its whole attention, now and then
            p::SPREAD if who.is_some_and(|i| s.p(i).droid.as_ref().is_some_and(|d| d.on)) && die < 0.35 => 2,
            p::ASSAYER if die < 0.08 => 1,
            p::ASSAYER if who.is_none() && die < 0.5 => 2,
            p::HANGER if who.is_some() && die < 0.2 => 1,
            p::HOSE_CAGE if die < 0.15 => 1,
            p::HOSE_CAGE if who.is_none() => 2,
            p::CROWN_LIFT if who.is_some() && die < 0.3 => 1,
            p::JAW | p::TEETH if who.is_some() && die < 0.4 => 1,
            p::BOX_PRESS if die < 0.30 => 1,
            p::BOX_PRESS if die < 0.45 => 2,
            p::HAMMER if who.is_some() && die < 0.4 => 2,
            p::STITCHER => 1,
            p::PICKER if die < 0.2 => 1,
            _ => 0,
        };
        if way < n { way } else { 0 }
    }
    /// Is that the way they are going, there where the track divides?
    pub(super) fn turns_off(&self, _s: &Society, f: &Floor, to: u8, id: u32) -> bool {
        let Some(l) = self.load(id) else { return false };
        if f.leaves == Some(to) {
            return self.may_leave(f, l);
        }
        match f.lines[to as usize].end {
            To::Track(t, _) if f.cold == Some(t) => self.is_put_by(f, l),
            To::Track(t, _) if f.lines[t as usize].t.round => l.fate == Fate::Whole,
            To::Track(t, _) if f.lines[t as usize].t.how == Way::Lift => l.fate == Fate::Up,
            To::Stand(k) if f.stands[k as usize].q.kind == p::STITCHER => l.fate == Fate::Remade,
            // back down again, from behind the counter: whoever nobody has wanted, and everybody, when somebody has broken the seal on the lever
            _ => (l.fate == Fate::Apart || l.fate.down()) && f.lines[to as usize].t.how == Way::Rail,
        }
    }

    // ---------------------------------------------------------------- what is done

    /// The moment of a beat. Says whether it could be done: what it cannot hand on it holds on to.
    pub(super) fn does(&mut self, s: &mut Society, f: &Floor, k: usize, b: Beat) -> bool {
        let me = self.stations[k].hands[0];
        let who = self.load(me).and_then(|l| l.what.who());
        let lot = self.lot;
        match b.does {
            Does::Nothing | Does::Pours | Does::Sets => {}
            Does::Books => { if let Some(l) = self.load_mut(me) { l.since = s.clock.t } }
            Does::Strips => self.strips(s, me),
            Does::Washes => {
                if let Some(d) = who.and_then(|i| s.people[i as usize].droid.as_deref_mut()) {
                    for q in Seat::ALL { if let Some(l) = d.limb_mut(q) { l.soil = [0; 4] } }
                }
                if let Some(What::Husk(d)) = self.load_mut(me).map(|l| &mut l.what) {
                    for q in Seat::ALL { if let Some(l) = d.limb_mut(q) { l.soil = [0; 4] } }
                }
                self.touched(s, who);
                self.marks(me, done::WASHED);
            }
            Does::Judges => self.judges(s, f, me),
            Does::Takes(q, h) => self.takes(s, f, k, me, q, h),
            Does::Cell(h) => {
                let full = match who {
                    Some(i) => { let n = s.p(i).droid.as_ref().map_or(0.0, |d| d.charge); s.switch_android(i, false, 0); if let Some(d) = s.people[i as usize].droid.as_deref_mut() { d.charge = 0.0 } n }
                    None => hash01(self.stations[k].dice as u64, &[0xCE11]) * 0.5,
                };
                self.makes(s, k, h, What::Thing(Stack::new(if full > 0.3 { CELL } else { SPENT_CELL }, 1)));
                self.changed(me);
            }
            Does::Wire => {
                if let Some(x) = s.lots.get_mut(&lot) { x.stock.give(WIRE, 3) }
                self.marks(me, done::OPENED);
            }
            Does::Cubes => self.presses(s, me, How::Cube),
            Does::Flattens => self.presses(s, me, How::Slab),
            Does::Bites => self.bites(s, f, k, me),
            // (somebody has seen to it that this one does not die. It gives them back: it has never been so surprised)
            Does::Shreds | Does::Melts if who.is_some_and(|i| s.p(i).fate.deathless) => {
                let at = f.beside.get(k).map_or([0.0; 3], |b| b[0].to_array());
                self.stations[k].hands[0] = 0;
                self.loads.retain(|l| l.id != me);
                if let Some(i) = who { s.set_down(i, at, lot, false) }
            }
            Does::Shreds => {
                let kilos = self.ends(s, me, "the teeth");
                let seed = self.load(me).map_or(1, |l| l.seed);
                if let Some(l) = self.load_mut(me) { (l.what, l.cargo) = (What::Loose(kilos, seed & !3), None) }
            }
            // (it has had them since it shut its mouth: they are seen behind the skin of it until now. Nothing of them comes out as metal)
            Does::Melts if self.stations[k].kind == p::SUMP => {
                self.ends(s, me, "whatever it is that is down there");
                // (it goes on: it sighs, and gives back what has a number on it)
                self.stations[k].hands[0] = 0;
                self.loads.retain(|l| l.id != me);
            }
            Does::Melts => {
                let kilos = self.ends(s, me, "the fire");
                self.stations[k].full = (self.stations[k].full + kilos / 1500.0).min(1.0);
                if let Some(l) = self.load_mut(me) { (l.what, l.cargo) = (What::Metal(kilos), None) }
            }
            Does::Gives(h, port) => return self.gives(s, f, k, h, port),
            Does::Fetches(q, h) => self.fetches(s, k, q, h),
            Does::Fits(q, h) => self.fits(s, k, me, q, h),
            Does::Wakes(h) | Does::Sleeps(h) => {
                if let Some(i) = self.held(k, h).and_then(|l| l.what.who()) {
                    let on = matches!(b.does, Does::Wakes(_));
                    if on { if let Some(d) = s.people[i as usize].droid.as_deref_mut() { d.charge = d.charge.max(0.6) } }
                    s.switch_android(i, on, 0);
                    self.touched(s, Some(i));
                    let id = self.stations[k].hands[h.min(7) as usize];
                    self.changed(id);
                }
            }
            Does::Copies(h) => {
                let what = match (self.stations[k].kind, self.load(me).map(|l| &l.what)) {
                    (p::CRUCIBLE, _) => { let q = &mut self.stations[k]; let n = (q.full * 0.75).min(0.4); q.full -= n; What::Metal(n * 1500.0) }
                    (p::CASTER, Some(What::Metal(n))) => What::Ingot(n / 5.0),
                    // (iron, shell, wire: which of them it is goes with it)
                    (_, Some(What::Loose(n, c))) => What::Loose(n / 3.0, c & !3 | h as u32 & 3),
                    _ => return true,
                };
                self.makes(s, k, h, what);
            }
            Does::Governs(tight) => if let Some(d) = who.and_then(|i| s.people[i as usize].droid.as_deref_mut()) { d.govern = (d.govern + if tight { 0.25 } else { -0.25 }).clamp(0.05, 1.0) },
            Does::Mends(q) => if let Some(l) = who.and_then(|i| s.people[i as usize].droid.as_deref_mut()).and_then(|d| d.limb_mut(q)) { let to = (l.grade + 1).min(5); l.mend(to) },
            Does::Own(1) if super::stores::stores(self.stations[k].kind) => self.is_put_there(s, f, k),
            // (what has been undressed can be dressed as well: an apron, and then a number)
            Does::Own(1) if self.stations[k].kind == p::VALET => if let Some(i) = who {
                let mut r = Rng::new(hash(s.seed, &[i as i64, 0xA9A0]));
                if let Some(g) = crate::body::wardrobe::def("apronshirt").map(|d| crate::body::wardrobe::Garment::make(d, 3, &mut r)) {
                    s.people[i as usize].wear.put(g);
                    self.touched(s, who);
                }
            },
            Does::Own(2) if self.stations[k].kind == p::VALET => self.marks(me, done::HIRED),
            Does::Own(1) if self.stations[k].kind == p::BOX_PRESS => self.marks(me, done::HEADED),
            Does::Own(2) if self.stations[k].kind == p::CHOIR => {
                // the lids are down. It is dark in there, and nobody knows for how long
                for (_, i) in s.whoever_is_in(f.stands[k].q.id) {
                    let q = &mut s.people[i as usize];
                    (q.mood.fear, q.need.safety) = ((q.mood.fear + 0.12).min(1.0), (q.need.safety - 0.08).max(0.0));
                }
            }
            Does::Own(_) | Does::Reads | Does::Blanks | Does::Joins(_) | Does::Paints | Does::Charges => {}
        }
        true
    }
    fn marks(&mut self, id: u32, bit: u8) {
        if let Some(l) = self.load_mut(id) { l.seen_to |= bit }
    }
    fn touched(&self, s: &mut Society, who: Option<Id>) {
        if let Some(i) = who {
            if s.live.contains(&i) { s.works.touched.push(i) } else { s.people[i as usize].refitted() }
        }
    }
    /// There is something in that hand from now on.
    fn makes(&mut self, s: &mut Society, k: usize, h: u8, what: What) -> u32 {
        s.works.next += 1;
        let id = s.works.next;
        let seed = hash(self.stations[k].dice as u64, &[h as i64, id as i64]) as u32;
        let mut l = Load::new(id, what, Spot::In { st: k as u8, hand: h.min(7) }, seed);
        l.since = s.clock.t;
        self.loads.push(l);
        self.stations[k].hands[h.min(7) as usize] = id;
        self.measured(s, id);
        id
    }
    fn forget(&mut self, id: u32) {
        if let Some(k) = self.loads.iter().position(|l| l.id == id) { self.drop(k); }
    }

    /// One thing out of a pocket, or off a back. It is somebody else's now, for whatever that costs.
    fn strips(&mut self, s: &mut Society, me: u32) {
        let Some(i) = self.load(me).and_then(|l| l.what.who()) else { return self.marks(me, done::STRIPPED) };
        let lot = self.lot;
        let q = &mut s.people[i as usize];
        let n = std::mem::take(&mut q.coins);
        let it = q.hand.take().or_else(|| q.bag.slots.iter_mut().find_map(|x| x.take_if(|x| x.lump.as_deref().is_none_or(|l| l.limb.soul == 0)))).or_else(|| {
            // (the coat before the shirt)
            q.wear.off.clear();
            q.wear.items.pop().map(Stack::garment)
        });
        q.refitted();
        s.into_the_till(lot, n);
        match it {
            Some(x) => {
                let x = Stack { owner: 0, ..x };
                if let Some(x) = s.lots.get_mut(&lot).and_then(|f| f.stock.add(x)) { drop(x) }
                if s.live.contains(&i) { s.works.touched.push(i) }
            }
            None => self.marks(me, done::STRIPPED),
        }
        self.marks(me, done::STRIPPED);
    }

    /// What they are worth, and whether anybody wants that. Whoever asks twice hears the same twice, for as long as nothing has changed in the house.
    fn verdict(&self, s: &Society, f: &Floor, me: u32) -> Fate {
        let shown = self.loads.iter().filter(|l| l.fate == Fate::Whole).count();
        let Some(l) = self.load(me) else { return Fate::Jaw };
        let mut r = Rng::new(hash(s.seed, &[me as i64, 0x7D6E]));
        let (d, somebody) = match &l.what { What::Who(i) => (s.p(*i).droid.clone(), true), What::Husk(d) => (Some(d.clone()), false), _ => (None, false) };
        match (l.wish, d) {
            // (whoever is to be made into somebody else has to come off what they are first)
            (Some(Fate::Remade), _) => Fate::Apart,
            (Some(w), _) => w,
            (_, None) => Fate::Jaw,
            (None, Some(d)) => {
                let grade = d.all().map(|(_, x)| x.grade as f32).sum::<f32>() / d.all().count().max(1) as f32;
                let good = d.all().filter(|(q, x)| *q != Seat::Head && x.grade >= 2).count();
                let choir = f.find(p::CHOIR).is_none_or(|k| self.room_for(s, f, k).is_some());
                let down = [Fate::Box, Fate::Hammer, Fate::Jaw][r.weighted(&[0.45, 0.25, 0.30])];
                if somebody && d.whole() && grade >= 2.6 && shown < SHOWN && r.chance(0.30 + 0.12 * (grade - 2.6)) { Fate::Whole }
                else if somebody && (d.head.broken() || !choir && r.chance(0.10)) { down }
                else if somebody || good > 0 && r.chance(0.62) { Fate::Apart }
                else { down }
            }
        }
    }
    /// And it is said aloud. One of three arms has begun to fall already, so that it is what that one says, whatever has happened in the house since; unless somebody at the desk has
    /// had another idea meanwhile.
    fn judges(&mut self, s: &mut Society, f: &Floor, me: u32) {
        let lot = self.lot;
        let fate = self.verdict(s, f, me);
        let Some(n) = self.loads.iter().position(|l| l.id == me) else { return };
        let l = &mut self.loads[n];
        let fate = match (l.wish, l.cargo.map_or(l.to, |c| c.to)) {
            (None, 1) => Fate::Whole,
            (None, 2) if fate == Fate::Whole || fate.down() => Fate::Apart,
            (None, 3) if !fate.down() => Fate::Jaw,
            _ => fate,
        };
        (l.fate, l.seen_to) = (fate, l.seen_to | done::JUDGED);
        // (and it is on their breast from now on, in red, wherever they or it may get to)
        let mark = match fate { Fate::Whole => 1, q if q.down() => 3, _ => 2 };
        match &mut l.what {
            What::Who(i) => if let Some(t) = s.people[*i as usize].droid.as_deref_mut().and_then(|d| d.torso.as_mut()) { t.mark = mark },
            What::Husk(d) => if let Some(t) = &mut d.torso { t.mark = mark },
            _ => {}
        }
        let l = &self.loads[n];
        if let (Fate::Whole, What::Who(i)) = (fate, &l.what) {
            let i = *i;
            let price = s.p(i).droid.as_ref().map_or(1.0, |d| (d.worth() * super::super::works::ASKS).round().max(4.0));
            if let Some(d) = s.people[i as usize].droid.as_deref_mut() { (d.owner, d.firm, d.price) = (0, Some(lot), Some(price)) }
            self.count[tally::WHOLE] += 1;
        }
    }

    /// It takes hold of that, and it comes off.
    fn takes(&mut self, s: &mut Society, f: &Floor, k: usize, me: u32, q: Seat, h: u8) {
        let Some(n) = self.loads.iter().position(|l| l.id == me) else { return };
        let (seed, fate) = (self.loads[n].seed, self.loads[n].fate);
        let what = match &mut self.loads[n].what {
            What::Who(i) => {
                let i = *i;
                let on = s.p(i).droid.as_ref().is_some_and(|d| d.on);
                let how = if on { Leave::Force } else { Leave::Dark };
                if q == Seat::Head {
                    // the head is whoever it was. What stays there is only a thing
                    let Some(trunk) = s.comes_off(i, 0, how, Seat::Torso) else { return };
                    self.count[tally::APART] += 1;
                    self.loads[n].spot = Spot::In { st: k as u8, hand: h };
                    (self.loads[n].cargo, self.loads[n].was) = (None, None);
                    self.stations[k].hands[h as usize] = me;
                    let t = self.makes(s, k, 0, What::Part(trunk, None));
                    let keeps = self.keeps(s, &trunk);
                    if let Some(l) = self.load_mut(t) {
                        (l.fate, l.seed, l.seen_to) = (if keeps || trunk.limb.grade > 0 { Fate::Apart } else { Fate::Jaw }, seed, 7);
                    }
                    self.moves_yoke(me, t);
                    // (one in three or four gets something else under it, if there is anybody at the needle)
                    if self.is_remade(s, f, me, i) {
                        if let Some(l) = self.load_mut(me) { l.fate = Fate::Remade }
                    }
                    self.measured(s, me);
                    self.touched(s, Some(i));
                    return;
                }
                s.comes_off(i, 0, how, q).map(|x| What::Part(x, None))
            }
            What::Husk(d) if q == Seat::Head => {
                let head = Lump::from(d.head);
                let trunk = d.take(Seat::Torso);
                let Some(trunk) = trunk else { return };
                self.loads[n].what = What::Part(trunk, None);
                (self.loads[n].fate, self.loads[n].cargo) = (fate, None);
                self.makes(s, k, h, What::Part(head, None));
                self.measured(s, me);
                return;
            }
            What::Husk(d) => d.take(q).map(|x| What::Part(x, None)),
            What::Part(x, _) => q.hook().and_then(|i| x.on[i].take()).map(|mut x| { x.taken_off(); What::Part(Lump::from(x), None) }),
            _ => None,
        };
        self.changed(me);
        self.measured(s, me);
        if let Some(w) = what {
            self.makes(s, k, h, w);
        }
    }
    /// Is this one of the heads that are not put away, but put on? There has to be something in the stores to put them on, and nobody at the needle yet.
    fn is_remade(&self, s: &Society, f: &Floor, me: u32, who: Id) -> bool {
        let Some(k) = f.find(p::STITCHER) else { return false };
        let l = self.load(me);
        if l.is_some_and(|l| l.wish.is_some_and(|w| w != Fate::Remade)) || s.p(who).droid.as_ref().is_none_or(|d| d.head.broken()) {
            return false;
        }
        let wish = l.is_some_and(|l| l.wish == Some(Fate::Remade));
        let busy = !self.stations[k].idle() || self.stations[k].halt.is_some() || self.loads.iter().any(|l| l.id != me && l.fate == Fate::Remade);
        let parts = s.lots.get(&self.lot).map_or(0, |f| f.stock.iter().filter(|x| x.lump.is_some()).count());
        wish || !busy && parts >= 4 && hash01(s.seed, &[me as i64, self.count[tally::IN] as i64, 0x4E3D]) < 0.30
    }
    /// The yoke that waited for the one waits for the other.
    fn moves_yoke(&mut self, from: u32, to: u32) {
        for y in self.loads.iter_mut().filter(|y| y.waits == from) { y.waits = to }
    }

    /// From six sides. They are still whoever they were.
    pub(super) fn presses(&mut self, s: &mut Society, me: u32, how: How) {
        let kilos = self.kilos(s, me);
        let Some(n) = self.loads.iter().position(|l| l.id == me) else { return };
        let q = Press::of(how, kilos, self.loads[n].seed);
        // (and they see it all from above)
        let out = how == How::Cube && self.loads[n].seen_to & done::HEADED != 0;
        match &mut self.loads[n].what {
            What::Who(i) => {
                let i = *i;
                let on = s.p(i).droid.as_ref().is_some_and(|d| d.on);
                // (nothing has come off: it is all in there. But it is felt as if it had)
                if s.p(i).droid.as_ref().is_some_and(|d| d.torso.is_some()) {
                    let with = s.comes_off(i, 0, if on { Leave::Force } else { Leave::Dark }, Seat::Torso);
                    if let Some(d) = s.people[i as usize].droid.as_deref_mut() { d.press = Some(Box::new(Pressed { press: q, with, out })) }
                } else if let Some(d) = s.people[i as usize].droid.as_deref_mut().filter(|d| d.press.is_none()) {
                    d.press = Some(Box::new(Pressed { press: q, with: None, out: false }));
                }
                if let Some(d) = s.people[i as usize].droid.as_deref_mut() {
                    d.remember(crate::droid::Past { when: s.clock.t, what: crate::droid::Change::Pressed, seat: None, limb: None, by: 0 });
                    // (what is in the middle of it has mostly come through, and not always)
                    if !d.press.as_ref().is_some_and(|q| q.out) { d.head.wear_by(55.0 * d.head.class.tough()); }
                    d.dread = (d.dread + 0.35).min(1.0);
                }
                if s.p(i).droid.as_ref().is_some_and(|d| d.head.broken()) {
                    s.ends_in(i, self.lot, 0, &[], if how == How::Cube { "the box" } else { "the hammer" });
                    let d = s.p(i).droid.clone();
                    if !s.p(i).alive() { if let Some(d) = d { self.loads[n].what = What::Husk(Box::new(crate::droid::Droid { on: false, ..*d })) } }
                }
                self.touched(s, Some(i));
            }
            What::Husk(d) => {
                let with = d.take(Seat::Torso);
                let out = out && with.is_some();
                d.press = Some(Box::new(Pressed { press: q, with, out }));
            }
            What::Part(_, p) => *p = Some(q),
            _ => {}
        }
        // (there are people who want one of those by the window. It says good morning)
        if let Some(i) = self.loads[n].what.who().filter(|_| out) {
            if s.p(i).wakeful() && s.free_plinth(self.lot).is_some() { self.loads[n].fate = Fate::Up }
        }
        self.changed(me);
        self.measured(s, me);
    }
    /// Bitten once. The legs go first, for they are what hangs in it.
    fn bites(&mut self, s: &mut Society, f: &Floor, k: usize, me: u32) {
        let c = self.measured(s, me);
        let next = [Seat::LegL, Seat::LegR, Seat::ArmR, Seat::ArmL].into_iter().find(|q| c.has(*q));
        let Some(q) = next else { return };
        self.takes(s, f, k, me, q, 7);
        // (nobody will ever put that on)
        let id = std::mem::take(&mut self.stations[k].hands[7]);
        self.metal += self.kilos(s, id);
        self.forget(id);
    }
    /// How heavy it is.
    fn kilos(&self, s: &Society, id: u32) -> f32 {
        match self.load(id).map(|l| &l.what) {
            Some(What::Who(i)) => s.p(*i).droid.as_ref().map_or(0.0, |d| d.mass()),
            Some(What::Husk(d)) => d.mass(),
            Some(What::Part(x, _)) => x.mass(),
            Some(What::Loose(k, _) | What::Metal(k) | What::Ingot(k)) => *k,
            Some(What::Thing(x)) => x.mass(),
            _ => 0.0,
        }
    }
    /// That is the end of it, whoever it was. Says how much there was of it.
    fn ends(&mut self, s: &mut Society, id: u32, how: &str) -> f32 {
        let who = self.load(id).and_then(|l| l.what.who());
        let n = self.ends_them(s, id, how);
        // (there is nothing left of them that anybody could find in the morning: it has all been weighed)
        if let Some(i) = who.filter(|i| !s.p(*i).alive()) {
            if let Some(d) = s.people[i as usize].droid.as_deref_mut() { (d.torso, d.limbs) = (None, [None; 4]) }
        }
        n
    }
    fn ends_them(&mut self, s: &mut Society, id: u32, how: &str) -> f32 {
        let n = self.kilos(s, id);
        self.count[tally::DOWN] += 1;
        let by = self.load(id).map_or(0, |l| if l.wish.is_some_and(Fate::down) { l.from } else { 0 });
        let (hand, seen) = self.load(id).map_or((0, vec![]), |l| (l.hand, l.seen_by.clone()));
        if let Some(i) = self.load(id).and_then(|l| l.what.who()) {
            self.count[tally::SOMEBODY] += 1;
            if hand != 0 {
                // (nobody brought them over the counter. Somebody put them there, and that is who it was)
                s.ends_in(i, self.lot, hand, &seen, how);
                if !s.p(i).alive() {
                    let when = s.clock.t;
                    s.people[hand as usize].remember(crate::life::person::Memory { when, act: crate::life::person::Deed::Killed, by: hand, to: i, place: self.lot.0, feel: -0.6, sure: 1.0, from: 0, note: how.into() });
                }
                return n;
            }
            // (whoever ticked that on the form was within their rights. It gets about all the same)
            let fond = s.fond_of(i, by);
            s.ends_in(i, self.lot, 0, &[], how);
            if by != 0 && !s.p(i).alive() { let m = super::super::scrap::unmade(by, i, s.p(i).town, s.clock.t); s.gets_about(i, by, fond, m) }
        }
        n
    }

    /// Out of the stores: whatever there is, and not whatever would have matched.
    fn fetches(&mut self, s: &mut Society, k: usize, q: Seat, h: u8) {
        let lot = self.lot;
        let mut r = Rng::new(hash(self.stations[k].dice as u64, &[h as i64, q as i64, 0xFE7C]));
        // (off the hooks, if there is one there: it is a few steps)
        let hung: Vec<u32> = self.loads.iter().filter(|l| matches!(l.spot, Spot::Kept { st, .. } if self.stations[st as usize].kind == p::LIBRARY) && matches!(&l.what, What::Part(x, None) if x.seat().goes(q))).map(|l| l.id).collect();
        if !hung.is_empty() {
            let id = *r.pick(&hung);
            if let Some(n) = self.loads.iter().position(|l| l.id == id) {
                if let What::Part(x, _) = self.loads.remove(n).what { self.makes(s, k, h, What::Part(Lump::from(x.limb), None)); }
                return;
            }
        }
        let v: Vec<Lump> = s.lots.get(&lot).map_or(vec![], |f| f.stock.iter().filter_map(|x| x.lump.as_deref().copied()).filter(|x| x.seat().goes(q) && x.limb.grade > 0).collect());
        let x = match v.is_empty() {
            false => { let x = v[r.below(v.len())]; s.out_of_stock(lot, &x); x }
            // (there is always something in the heap)
            true => {
                let c = *r.pick(&Class::ALL);
                let of = |c: Class, r: &mut Rng| { let mut l = crate::droid::Limb::new(c, r.below(book::models(c).len()) as u8, q, r.next_u64() as u32); l.wear_by(r.range(120.0, 330.0) * c.tough()); l.grade = l.grade.max(1); l };
                let mut l = of(c, &mut r);
                if q == Seat::Torso && !l.model().gear.legs() { l = of(Class::Basic, &mut r) }
                Lump::from(l)
            }
        };
        // (it wants a trunk with nothing on it: what was still in the sockets is hung up again)
        let bare = Lump::from(x.limb);
        for l in x.on.into_iter().flatten() { s.shelve(lot, Stack::part(Lump::from(l))) }
        self.makes(s, k, h, What::Part(bare, None));
    }
    fn fits(&mut self, s: &mut Society, k: usize, me: u32, q: Seat, h: u8) {
        let id = self.stations[k].hands[h.min(7) as usize];
        let (Some(i), Some(What::Part(x, None))) = (self.load(me).and_then(|l| l.what.who()), self.load(id).map(|l| l.what.clone())) else { return self.forget(id) };
        if let Err((x, _)) = s.goes_on(i, 0, Leave::Force, q, x) {
            s.shelve(self.lot, Stack::part(x));
        }
        self.forget(id);
        self.changed(me);
        self.measured(s, me);
        self.touched(s, Some(i));
    }

    /// What is in that hand goes out there. It has to be able to.
    fn gives(&mut self, s: &mut Society, f: &Floor, k: usize, h: u8, port: u8) -> bool {
        let id = self.stations[k].hands[h.min(7) as usize];
        if id == 0 || self.load(id).is_none() {
            return true;
        }
        // (it was only the word to do it, and it has been done)
        if matches!(self.load(id).map(|l| &l.what), Some(What::Metal(n)) if *n <= 0.0) {
            self.stations[k].hands[h.min(7) as usize] = 0;
            self.loads.retain(|l| l.id != id);
            return true;
        }
        // (what went into the drum has become three heaps, and has been given out as those)
        // (and so has what was in the bowl of the wheel: it is all bars now)
        if matches!(self.stations[k].kind, p::SEPARATOR | p::CASTER) && h == 0 && matches!(self.load(id).map(|l| &l.what), Some(What::Loose(..) | What::Metal(_))) {
            self.stations[k].hands[0] = 0;
            self.loads.retain(|l| l.id != id);
            return true;
        }
        let to = f.stands[k].outs.get(port as usize).copied().unwrap_or_default();
        if let Some(i) = self.load(id).filter(|l| l.seen_to & done::HIRED != 0).and_then(|l| l.what.who()) {
            // (they are let down there and then, onto their own feet, and shown a broom)
            let at = f.beside.get(k).map_or(s.whereabouts(i), |b| b[0].to_array());
            if let Some(n) = self.loads.iter().position(|l| l.id == id) {
                self.stations[k].hands[h.min(7) as usize] = 0;
                for y in self.loads.iter_mut().filter(|y| y.waits == id) { y.waits = 0 }
                self.loads.remove(n);
            }
            s.set_down(i, at, self.lot, true);
            return true;
        }
        // (by the way it came, for whoever has only been looked at)
        let to = if port == 0 || to == To::Nowhere && self.loads.iter().any(|y| y.waits == id) { self.loads.iter().find(|y| y.waits == id).map_or(to, |y| if let Spot::On { line, s } = y.spot { To::Track(line, s) } else { to }) } else { to };
        let from = self.load(id).and_then(|l| self.pose(f, l, 0.0)).map(|g| g.at);
        match to {
            To::Track(line, at) => {
                let yoke = self.loads.iter().position(|y| y.waits == id && matches!(y.spot, Spot::On { line: l, s } if l == line && (s - at).abs() < 0.4));
                let rail = f.lines[line as usize].t.how == Way::Rail;
                let at = match yoke {
                    Some(y) => { let at = if let Spot::On { s, .. } = self.loads[y].spot { s } else { at }; self.loads.remove(y); at }
                    None if self.room(line as usize, at, if rail { super::run::GAP } else { 0.6 }, f) => at,
                    None => return false,
                };
                let (o, _) = f.lines[line as usize].t.at(at);
                let half = self.measured(s, id).half.y / 32.0;
                let Some(l) = self.load_mut(id) else { return true };
                (l.spot, l.was, l.fresh, l.v) = (Spot::On { line, s: at }, from, 0.0, 0.0);
                if let (Some(m), false) = (from, rail) {
                    // it lies there as it was put
                    l.turn = glam::Quat::from_mat3a(&m.matrix3).normalize().to_array();
                    let d = Vec3::from(m.translation) - o - Vec3::Y * half;
                    l.off = [d.x.clamp(-0.4, 0.4), 0.0, d.z.clamp(-0.4, 0.4)];
                }
                if self.stations[k].kind == p::PICKER { self.marks(id, done::SORTED) }
                // (it has had what it wanted of them, and would take them again)
                if self.stations[k].kind == p::JAW && rail { if let Some(l) = self.load_mut(id) { l.passed |= 1 << (k as u64 % 64) } }
                // (a body somebody can still use goes up as it is: there is a rail for those in the shop)
                if self.stations[k].kind == p::WINDER && port == 2 { if let Some(l) = self.load_mut(id) { l.fate = Fate::Up } }
            }
            To::Stand(o) => {
                if !self.stations[o as usize].idle() || self.stations[o as usize].halt.is_some() {
                    return false;
                }
                self.stations[k].hands[h.min(7) as usize] = 0;
                // (as somebody at the desk has asked; and if nobody has, as it likes)
                let asked = if super::stores::stores(self.stations[o as usize].kind) { None } else { self.stations[o as usize].asked.take() };
                let way = asked.map_or_else(|| self.way_for(s, f, o as usize, id), |a| a.0);
                if !self.begin(s, f, o as usize, id, way) && !self.begin(s, f, o as usize, id, 0) {
                    self.comes_to_nothing(s, f, k, port, id);
                }
                self.say(News::Went { load: id });
                return true;
            }
            To::Nowhere => {
                self.stations[k].hands[h.min(7) as usize] = 0;
                self.comes_to_nothing(s, f, k, port, id);
                return true;
            }
        }
        self.stations[k].hands[h.min(7) as usize] = 0;
        self.say(News::Went { load: id });
        true
    }
    /// There it is, and nobody is waiting for it: somebody gets up, or is set down; and a thing is a thing.
    pub(super) fn comes_to_nothing(&mut self, s: &mut Society, f: &Floor, k: usize, port: u8, id: u32) {
        let Some(n) = self.loads.iter().position(|l| l.id == id) else { return };
        let at = f.stands[k].port(port as usize).unwrap_or(f.stands[k].at.translation.into());
        if let Some(i) = self.loads[n].what.who() {
            let floor = f.stands[k].at.translation.y;
            let remade = self.stations[k].kind == p::STITCHER;
            self.drop(n);
            s.set_down(i, [at.x, floor, at.z], self.lot, remade);
            if remade { self.count[tally::REMADE] += 1 }
            return;
        }
        let l = self.drop(n);
        self.is_put_away(s, l);
    }
    /// A thing that has come to the end of its way without going through anything more: into the stock, or into the ground.
    pub(super) fn is_put_away(&mut self, s: &mut Society, l: Load) {
        let lot = self.lot;
        match l.what {
            What::Part(x, None) if l.fate == Fate::Up || self.keeps(s, &x) => s.shelve(lot, Stack::part(x)),
            What::Part(x, _) => self.metal += x.mass(),
            What::Husk(d) => self.metal += d.mass(),
            What::Thing(x) => if let Some(f) = s.lots.get_mut(&lot) { let _ = f.stock.add(x); },
            What::Loose(n, _) | What::Metal(n) => self.metal += n,
            What::Ingot(n) => {
                // (most of it goes to whoever sent the carts. A little is for sale by the gate)
                if let Some(f) = s.lots.get_mut(&lot) {
                    if f.stock.count(SCRAP) < 40 { f.stock.give(SCRAP, (n / 22.0).clamp(1.0, 3.0) as u16) }
                    if f.stock.count(IRON_INGOT) < 12 { f.stock.give(IRON_INGOT, 1) }
                }
                if let Some(t) = s.towns.get_mut(lot.0 as usize) { t.yard.put(Stuff::Metal, n / 220.0) }
                self.metal += n;
            }
            What::Who(_) | What::Yoke => {}
        }
    }
    /// It has come to the end of a track that leads nowhere any more.
    pub(super) fn comes_to_the_end(&mut self, s: &mut Society, f: &Floor, k: usize, id: u32) {
        let Some(n) = self.loads.iter().position(|l| l.id == id) else { return };
        let end = f.lines[k].t.at(1e9).0;
        if self.loads[n].fate == Fate::Up {
            let l = self.drop(n);
            return self.has_come_up(s, l);
        }
        if let Some(i) = self.loads[n].what.who() {
            self.drop(n);
            // (up in the shop, or wherever that is: a head goes on a shelf)
            s.set_down(i, end.into(), self.lot, false);
            return;
        }
        let l = self.drop(n);
        self.is_put_away(s, l);
    }
    /// It is through with everything, and still has that in its hand.
    pub(super) fn left_with(&mut self, s: &mut Society, f: &Floor, k: usize, h: u8, id: u32) {
        let Some(n) = self.loads.iter().position(|l| l.id == id) else { return };
        match (self.stations[k].kind, self.loads[n].what.clone()) {
            (kind, _) if super::stores::stores(kind) && h == 0 => {
                // (it was going to put it somewhere, and has not come to it)
                self.stations[k].hands[0] = id;
                self.is_put_there(s, f, k);
            }
            (_, What::Metal(n2)) => { self.metal += n2 * 0.02; self.loads.remove(n); }
            (_, What::Who(i)) => {
                self.loads.remove(n);
                let at = f.stands[k].port(0).unwrap_or(f.stands[k].at.translation.into());
                s.set_down(i, [at.x, f.stands[k].at.translation.y, at.z], self.lot, false);
            }
            _ => { let l = self.loads.remove(n); self.is_put_away(s, l) }
        }
        for y in self.loads.iter_mut().filter(|y| y.waits == id) { y.waits = 0 }
    }

    // ---------------------------------------------------------------- what it is to them

    /// Something of that sort is being done to whoever is in it. Whoever hangs behind them, or stands there, sees it as well: that is `seen.rs`.
    pub(super) fn is_felt(&mut self, s: &mut Society, _f: &Floor, k: usize, touch: Touch) {
        let Some(i) = self.whoever_is_in(k) else { return };
        if !s.p(i).wakeful() {
            return;
        }
        let much = harm(touch);
        let q = &mut s.people[i as usize];
        let nerve = 0.4 + q.nature().temper.neuro;
        let h = Mood { fear: much * nerve, sadness: 0.2 * much, ..Mood::default() };
        q.mood.fear = (q.mood.fear + 0.35 * much * nerve).min(1.0);
        q.need.safety = (q.need.safety - 0.15 * much).max(0.0);
        if let Some(d) = q.droid.as_deref_mut() {
            d.dread = (d.dread + 0.02 * much * nerve).min(1.0);
        }
        if s.live.contains(&i) {
            s.works.stirred.push((i, h));
        }
    }

    // ---------------------------------------------------------------- what comes in

    /// The carts, and whatever is thrown down the shaft at night.
    pub(super) fn comes_in(&mut self, s: &mut Society, f: &Floor, h: f32) {
        if self.halt.is_some() {
            return;
        }
        self.cart -= h * self.pace.clamp(0.3, 2.0);
        self.alive -= h;
        // ---- the claw has a heap before it that never gets any smaller
        if let Some(k) = f.find(p::MAGNET).filter(|k| self.stations[*k].idle() && self.stations[*k].halt.is_none()) {
            // (it goes by whether there is much before the teeth already: that is where it lets go of things)
            let teeth = f.find(p::TEETH).map(|t| t as u8);
            let busy = self.loads.iter().filter(|l| match l.spot { Spot::On { line, .. } => teeth.is_some_and(|t| f.lines[line as usize].end == To::Stand(t)), Spot::In { st, .. } => Some(st) == teeth, _ => false }).count();
            let mut r = Rng::new(hash(s.seed, &[self.stations[k].count as i64, k as i64, self.lot.1 as i64, (self.t * 20.0) as i64, 0xC1A3]));
            if busy < 3 && r.chance(h * 0.06) {
                let mut d = a_husk(s, self.lot, r.next_u64());
                let one = if r.chance(0.45) { None } else { d.take(*r.pick(&[Seat::Torso, Seat::ArmL, Seat::LegR])) };
                let what = one.map_or_else(|| What::Husk(Box::new(d.clone())), |x| What::Part(x, None));
                let id = self.thrown(s, what, Spot::In { st: k as u8, hand: 0 });
                if let Some(l) = self.load_mut(id) { (l.fate, l.seen_to) = (Fate::Jaw, 31) }
                let way = self.stations[k].asked.take().map_or(0, |a| a.0);
                if !self.begin(s, f, k, id, way) && !self.begin(s, f, k, id, 0) { self.loads.retain(|l| l.id != id) }
            }
        }
        // ---- and down the shaft come those whom somebody might still want something of
        let Some(line) = f.lines.iter().position(|l| l.t.how == Way::Chute && matches!(l.end, To::Stand(k) if f.stands[k as usize].q.kind == p::HANGER)) else { return };
        if self.cart > 0.0 && !s.works.belt.iter().any(|b| b.0 == self.lot) || !self.room(line, 0.0, 1.0, f) || self.loads.iter().any(|l| matches!(l.spot, Spot::On { line: k, .. } if k as usize == line)) {
            return;
        }
        if let Some(k) = s.works.belt.iter().position(|b| b.0 == self.lot) {
            // (the house has sent something down of its own: what nobody has bought, and whoever there was no more room for on the shelves)
            use super::super::scrap::Load as Sent;
            let what = match s.works.belt.remove(k).1 { Sent::Part(x) => What::Part(x, None), Sent::Head(i) if s.p(i).alive() => What::Who(i), Sent::Head(_) => return };
            let id = self.thrown(s, what, Spot::On { line: line as u8, s: 0.0 });
            if let Some(l) = self.load_mut(id) { (l.fate, l.wish, l.seen_to) = (Fate::Jaw, Some(Fate::Jaw), 31) }
            self.cart = self.cart.max(6.0);
            return;
        }
        let waits = |l: &Load| matches!(l.spot, Spot::On { line, .. } if f.cold == Some(line));
        let hung = self.loads.iter().filter(|l| l.fate != Fate::Whole && matches!(l.what, What::Who(_) | What::Husk(_)) && !waits(l) && !matches!(l.spot, Spot::Kept { .. })).count();
        if hung > 16 {
            self.cart = 20.0;
            return;
        }
        let mut r = Rng::new(hash(s.seed, &[self.count[tally::IN] as i64, self.lot.0 as i64, self.lot.1 as i64, 0xCA27]));
        self.cart = CART * r.range(0.6, 1.5);
        let near = s.towns.get(self.lot.0 as usize).is_some_and(|t| t.folk.iter().any(|i| s.live.contains(i)));
        // (when nearly all of those in the cold room are dark by now, one of the next is not)
        let few = near && f.cold.is_some() && self.loads.iter().filter(|l| waits(l) && l.what.who().is_some_and(|i| s.p(i).wakeful())).count() < 4 && r.chance(0.3);
        let what = if self.alive <= 0.0 || few {
            self.alive = ALIVE * r.range(0.6, 1.4) * if near { 1.0 } else { 9.0 };
            What::Who(somebody(s, self.lot, r.next_u64()))
        } else {
            What::Husk(Box::new(a_husk(s, self.lot, r.next_u64())))
        };
        self.thrown(s, what, Spot::On { line: line as u8, s: 0.0 });
    }
    /// It is in the plant from now on. Whoever it is, that is where they are.
    pub(in crate::life) fn thrown(&mut self, s: &mut Society, what: What, spot: Spot) -> u32 {
        s.works.next += 1;
        let id = s.works.next;
        self.count[tally::IN] += 1;
        let who = what.who();
        let mut l = Load::new(id, what, spot, hash(s.seed, &[id as i64, 0x5EED]) as u32);
        l.since = s.clock.t;
        self.loads.push(l);
        if let Some(i) = who {
            let at = s.whereabouts(i);
            s.put_android(i, Berth::Line(id), at);
            if s.live.contains(&i) { s.works.touched.push(i) }
        }
        self.measured(s, id);
        id
    }
    /// Has anybody pressed something?
    pub(super) fn on_request(&mut self, s: &mut Society, f: &Floor, k: usize) -> bool {
        // ---- the pot pours by itself when it is full enough, or when somebody says so, and has its bellows trodden: there is nothing in its hands for that but the word. It does not pour
        // on to the floor: the ladle has to stand under it, and be empty
        if self.stations[k].kind == p::CRUCIBLE {
            let said = self.stations[k].asked.map(|a| a.0).filter(|w| *w > 0);
            if let Some(way) = said.or((self.stations[k].full > 0.45).then_some(1)) {
                let under = matches!(f.stands[k].outs.get(1), Some(To::Stand(o)) if self.stations[*o as usize].idle() && self.stations[*o as usize].halt.is_none());
                if way != 1 || under && self.stations[k].full > 0.08 {
                    if said.is_some() { self.stations[k].asked = None }
                    let id = self.thrown(s, What::Metal(0.0), Spot::In { st: k as u8, hand: 0 });
                    let goes = self.begin(s, f, k, id, way);
                    if !goes { self.loads.retain(|l| l.id != id) }
                    return goes;
                }
                if said.is_some() { return false }
            }
        }
        let Some((way, _)) = self.stations[k].asked else { return false };
        if way > super::stores::PUT_AWAY && super::stores::stores(self.stations[k].kind) {
            self.stations[k].asked = None;
            return self.is_asked(s, f, k, way);
        }
        // (whatever it is, it is to be done with whatever comes next)
        let next = self.at_the_counter(f, k).or_else(|| self.loads.iter().find(|l| match l.spot { Spot::On { line, s: at } => { let t = &f.lines[line as usize]; l.what != What::Yoke && (t.end == To::Stand(k as u8) && at >= t.t.long() - 0.03 || t.stops.iter().any(|q| q.stand == k as u8 && (q.s - at).abs() < 0.03)) } Spot::Kept { st, .. } => st as usize == k, _ => false }).map(|l| l.id));
        let Some(id) = next else { return false };
        self.stations[k].asked = None;
        self.begin(s, f, k, id, way)
    }
}

/// How much of a fright it is.
pub fn harm(t: Touch) -> f32 {
    match t {
        Touch::Nothing => 0.0,
        Touch::LetGo | Touch::Washed | Touch::Mended | Touch::Painted | Touch::Charged => 0.06,
        Touch::Stripped | Touch::Fitted(_) => 0.12,
        Touch::Looked | Touch::Taken | Touch::Carried => 0.22,
        Touch::Held | Touch::Judged | Touch::Waits | Touch::Governed | Touch::Read => 0.34,
        Touch::Slipped(_) | Touch::Cut(_) | Touch::Opened | Touch::Copied => 0.5,
        Touch::Shown(_) | Touch::Drawn | Touch::Blanked | Touch::Joined => 0.62,
        Touch::Torn(_) => 0.78,
        Touch::Pressed | Touch::Bitten | Touch::Burnt => 1.0,
    }
}

fn of_droid(d: &Droid, fear: f32) -> Cargo {
    let c = rig::cargo(d, fear);
    match &d.press {
        Some(q) => Cargo { sort: Sort::Cube, half: q.press.half() * 32.0, kilos: d.mass(), ..c },
        None => c,
    }
}
fn of_part(x: &Lump, press: Option<Press>) -> Cargo {
    if let Some(q) = press {
        return Cargo { sort: Sort::Cube, half: q.half() * 32.0, kilos: x.mass(), ..Cargo::a_limb(false) };
    }
    match x.seat() {
        Seat::Torso => {
            let has = 2 | x.on.iter().enumerate().filter(|q| q.1.is_some()).fold(0u8, |a, (i, _)| a | 1 << (i + 2));
            // (measured as if there were a head on it, which there is not)
            let d = Droid { head: crate::droid::Limb { seat: Seat::Head, soul: 0, ..x.limb }, torso: Some(x.limb), limbs: x.on, ..Droid::new(x.limb.class, x.limb.model, &mut Rng::new(1)) };
            Cargo { has, soul: false, awake: false, kilos: x.mass(), ..rig::cargo(&d, 0.0) }
        }
        Seat::Head => Cargo { soul: false, awake: false, kilos: x.mass(), ..Cargo::only_head() },
        q => { let (lo, hi) = x.bulk(); Cargo { half: (hi - lo) * 16.0, kilos: x.mass(), ..Cargo::a_limb(q.leg()) } }
    }
}
fn heap(k: f32, sort: Sort) -> Cargo {
    let e = (k.max(1.0) / 1200.0).cbrt() * 32.0;
    Cargo { sort, half: Vec3::new(e * 0.8, e * 0.35, e * 0.6), has: 0, kilos: k, soul: false, awake: false, fear: 0.0, ..Cargo::somebody() }
}

/// One of those the carts bring: nobody has been in it for a long time, and not all of it is there.
pub fn a_husk(s: &Society, l: Place, seed: u64) -> Droid {
    let mut r = Rng::new(seed);
    let o = &s.land.towns[l.0 as usize].lots[l.1 as usize].order;
    let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
    let mut d = Droid::new(c, book::pick(c, o.culture, &mut r), &mut r);
    let years = r.range(0.6, 4.6);
    for q in Seat::ALL {
        if let Some(l) = d.limb_mut(q) {
            l.wear_by((years + r.normal(0.0, 0.7)).clamp(0.2, 4.9) * 100.0 * c.tough());
            for n in &mut l.soil { *n = (r.f32() * 9.0) as u8 }
            if r.chance(0.12) { l.holes = 1 + r.below(4) as u8 }
        }
    }
    for q in Seat::LIMBS {
        if r.chance(0.2) { d.take(q); }
    }
    d.head.soul = 0;
    (d.on, d.charge) = (false, 0.0);
    d
}
/// And one of those who are not. They had been standing in somebody's shed.
pub(super) fn somebody(s: &mut Society, l: Place, seed: u64) -> Id {
    let mut r = Rng::new(seed);
    let (culture, wealth) = { let t = &s.land.towns[l.0 as usize]; (t.lots[l.1 as usize].order.culture, t.wealth) };
    let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
    let at = s.entry(l);
    let id = s.make_android(&Draft { years: r.range(3.0, 24.0), means: (0.5 * wealth + r.range(0.2, 1.8)).clamp(0.6, 3.2), ..Draft::new(c, Role::None, l.0, culture) }, at);
    if let Some(d) = s.people[id as usize].droid.as_deref_mut() {
        (d.owner, d.firm, d.price, d.dread) = (0, Some(l), None, (d.dread + 0.2).min(1.0));
    }
    id
}

impl Society {
    /// A plant as it stands on the morning somebody comes into the world: it has been going all night.
    pub(in crate::life) fn first_morning(&mut self, k: usize, f: &Floor) {
        let l = self.works.mills[k].lot;
        let mut m = std::mem::take(&mut self.works.mills[k]);
        m.is_filled(self, f);
        m.is_hung_full(self, f);
        self.works.mills[k] = m;
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier;
        let n = 3 + tier.min(4) as usize / 2 + (self.towns[l.0 as usize].folk.len() > 220) as usize * 2;
        for i in 0..n {
            let id = somebody(self, l, hash(self.seed, &[l.0 as i64, l.1 as i64, i as i64, 0xF125]));
            let mut m = std::mem::take(&mut self.works.mills[k]);
            m.thrown(self, What::Who(id), Spot::On { line: 0, s: 0.0 });
            self.works.mills[k] = m;
            self.works.mills[k].cart = 0.0;
            self.run_mill(k, 150.0, 1.0);
        }
        self.run_mill(k, 240.0, 1.0);
        // ---- and by the window upstairs, as there is in every one of these shops, somebody who stands on what they were. It draws people in
        if self.free_plinth(l).is_some() {
            let id = somebody(self, l, hash(self.seed, &[l.0 as i64, l.1 as i64, 0x57A7D]));
            let mut m = std::mem::take(&mut self.works.mills[k]);
            let n = m.thrown(self, What::Who(id), Spot::On { line: 0, s: 0.0 });
            m.marks(n, done::HEADED);
            m.presses(self, n, How::Cube);
            m.loads.retain(|q| q.id != n);
            self.works.mills[k] = m;
            if self.p(id).alive() {
                self.is_brought_up(id, l, 0);
                let q = &mut self.people[id as usize];
                (q.mood.fear, q.mood.surprise, q.mood.sadness) = (0.15, 0.0, 0.35);
            }
        }
        self.works.mills[k].news.clear();
    }
    /// Somebody is out of the machines, on the floor there. Whoever has been made anew belongs to the house, and is worked there; whoever is only a head
    /// goes on a shelf.
    pub(super) fn set_down(&mut self, id: Id, at: [f32; 3], l: Place, remade: bool) {
        self.put_android(id, Berth::Free, at);
        if self.live.contains(&id) { self.works.touched.push(id) }
        if self.p(id).droid.as_ref().is_some_and(|d| d.torso.is_none() && d.press.is_none()) {
            self.onto_a_shelf(id, l);
        } else if remade {
            self.assign_android(id, l, Role::Labourer);
        }
    }
}
