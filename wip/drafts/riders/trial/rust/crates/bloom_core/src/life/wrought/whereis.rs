//! Where they are.
//!
//! The thing is the truth, and where somebody is who is in it is read off the thing. For things change hands through so many doors, over counters, out of
//! pockets, off the dead, by the cartload, that no list of those doors will ever be whole; so there is none. Whoever has to know looks for the number: twice a
//! second over whatever is near (`Stage::look_about_for_them`), and once a night over everything there is (`Stage::look_everywhere_for_them`). What is found goes
//! on the page (`Wrought::last`).
//!
//! And whatever a door does to a thing that no door ought to do comes right the same night. There are two of it: the one that lies nearer to where it was seen
//! last is still what it was, and the other is a page of its own with nobody in it. There is none of it, two nights running: then nothing holds whoever was in it
//! any more, and in the morning she is a head on the counter of the works.

use super::wares::{is_fixture, Way};
use super::*;
use crate::life::drive::fleet::Vehicle;
use crate::life::item::{self, Bag, WEAR0};
use crate::life::mill::{It, Ware as Cargo};
use crate::life::stage::Stage;
use crate::life::tidings::Tone;
use crate::rng::hash01;
use glam::Vec3;
use rustc_hash::{FxHashMap, FxHashSet};

/// In what a number has been found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    /// in somebody's hand or bag, on their body, or put away among their clothes
    Has(Id), Wears(Id), Keeps(Id),
    /// among the goods of a house, or of a place that the player has built
    House(Place), Room(u32),
    /// on some cart or other, between two houses
    Pack,
    /// in the back of something with wheels; and that itself
    Cargo(u32), Wheels(u32),
    /// in a scrap works, among what somebody had with them
    Works(Place),
    /// lying about; and in a box that is nobody's shop
    Ground(Vec3), Chest(Vec3),
    /// it stands somewhere, as a piece of furniture, or goes about by itself: whoever is in it is where they are
    Themselves(Id),
}
/// One that has been found: what it is there, where, and who has it (0: nobody).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub no: u32,
    pub item: u16,
    pub is: Where,
    pub at: [f32; 3],
    pub whom: Id,
}

/// Whatever can carry a number.
pub enum Carrier<'a> { Stack(&'a mut Stack), Coat(&'a mut Garment), Wheels(&'a mut Vehicle) }
impl Carrier<'_> {
    pub fn no(&self) -> u32 {
        match self { Carrier::Stack(s) => s.no(), Carrier::Coat(g) => g.wrought, Carrier::Wheels(v) => v.wrought }
    }
    pub fn item(&self) -> u16 {
        match self { Carrier::Stack(s) => s.id, Carrier::Coat(g) => WEAR0 + g.def, Carrier::Wheels(_) => 0 }
    }
    /// Another number on it than it had.
    pub fn is_marked(&mut self, no: u32) {
        match self {
            Carrier::Stack(s) => {
                if let Some(g) = s.wear.as_mut().filter(|g| g.wrought != 0) { g.wrought = no }
                if let Some(p) = s.piece.as_mut().filter(|p| p.wrought != 0) { p.wrought = no }
                if s.wrought != 0 { s.wrought = no }
                if is_fixture(s.id) { if let Some(m) = &mut s.make { m[2] = no } }
            }
            Carrier::Coat(g) => g.wrought = no,
            Carrier::Wheels(v) => v.wrought = no,
        }
    }
}

type Look<'f> = &'f mut dyn FnMut(Where, Carrier<'_>);
fn through(b: &mut Bag, w: Where, f: Look) {
    b.slots.iter_mut().flatten().for_each(|s| f(w, Carrier::Stack(s)));
}

impl Society {
    /// Past everything in the books that could have a number on it, always in the same order.
    pub(in crate::life) fn past_everything(&mut self, f: Look) {
        for p in self.people.iter_mut().skip(1) {
            let id = p.id;
            through(&mut p.bag, Where::Has(id), f);
            p.hand.iter_mut().for_each(|s| f(Where::Has(id), Carrier::Stack(s)));
            p.wear.items.iter_mut().for_each(|g| f(Where::Wears(id), Carrier::Coat(g)));
            p.closet.iter_mut().chain(p.trunk.iter_mut().flat_map(|t| &mut t.1)).for_each(|g| f(Where::Keeps(id), Carrier::Coat(g)));
        }
        for (l, firm) in self.lots.iter_mut() {
            through(&mut firm.stock, Where::House(*l), f);
        }
        for q in &mut self.premises {
            through(&mut q.firm.stock, Where::Room(q.id), f);
        }
        self.pack.iter_mut().for_each(|s| f(Where::Pack, Carrier::Stack(s)));
        for (i, v) in self.fleet.all.iter_mut() {
            through(&mut v.cargo, Where::Cargo(*i), f);
            f(Where::Wheels(*i), Carrier::Wheels(v));
        }
        for (l, m) in &mut self.works.mills.all {
            let own = m.works.flow.toks.iter_mut().map(|t| &mut t.c.it).chain(m.store.iter_mut().map(|o| &mut o.it));
            for it in own {
                if let It::Ware(Cargo::Goods(v)) = it { v.iter_mut().for_each(|s| f(Where::Works(*l), Carrier::Stack(s))) }
            }
        }
    }
    /// Where in the world that is, and who has it there.
    fn placed(&self, w: Where) -> ([f32; 3], Id) {
        match w {
            Where::Has(i) | Where::Wears(i) => (self.whereabouts(i), i),
            Where::Keeps(i) => (self.p(i).home.map_or(self.p(i).at, |h| self.entry((h.town, h.lot))), i),
            Where::House(l) | Where::Works(l) => (self.entry(l), self.lots.get(&l).map_or(0, |f| f.owner)),
            Where::Room(n) => self.premises.iter().find(|q| q.id == n).map_or(([0.0; 3], 0), |q| ([q.door.0 as f32 + 0.5, q.door.1 as f32, q.door.2 as f32 + 0.5], q.owner)),
            Where::Pack => ([0.0; 3], 0),
            Where::Cargo(v) | Where::Wheels(v) => self.fleet.get(v).map_or(([0.0; 3], 0), |v| (v.pos.into(), v.owner)),
            Where::Ground(at) | Where::Chest(at) => (at.into(), 0),
            Where::Themselves(i) => (self.whereabouts(i), self.holder(i)),
        }
    }
    /// Where whoever is in that is, as far as anybody knows: with whoever had it last, if they are still about.
    pub(in crate::life) fn where_it_was_last(&self, no: u32) -> Option<[f32; 3]> {
        let w = self.page(no)?;
        let by = w.last.1;
        Some(if by != 0 && by != w.who && self.people.get(by as usize).is_some_and(|q| q.alive() && q.droid.as_deref().is_none_or(|d| d.berth.wrought().is_none())) { self.whereabouts(by) } else { w.last.0 })
    }
    /// One line on what that is like, for whoever asks where somebody has got to.
    pub(in crate::life) fn how_it_is_in(&self, no: u32) -> String {
        let Some(w) = self.page(no) else { return "made into something".into() };
        let name = item::some(1, w.ware().name);
        match w.last.1 {
            0 => format!("made into {name}, and put away somewhere"),
            PLAYER => format!("made into {name}, and you have it"),
            i => format!("made into {name}, and {} has it", self.p(i).given),
        }
    }

    /// A number has been seen somewhere. If that is not where it was, whoever is in it is there now, and whose it is goes with it.
    pub(in crate::life) fn has_been_seen(&mut self, f: &Found, papers: Id) {
        let Some(w) = self.page_mut(f.no) else { return };
        if f.is != Where::Pack {
            w.last = (f.at, f.whom);
        }
        w.missed = 0;
        let (who, way) = (w.who, w.ware().way);
        if who == 0 || !self.p(who).alive() {
            return;
        }
        let at = self.page(f.no).map_or(f.at, |w| w.last.0);
        let q = self.p_mut(who);
        let Some(d) = q.droid.as_deref_mut() else { return };
        d.into = Some(f.no);
        let berth = match (f.is, way) {
            (Where::Themselves(_), _) => d.berth,
            (Where::Wheels(v), Way::Wheels) => Berth::Rig(v, 0),
            _ => Berth::Wrought(f.no),
        };
        let moved = d.berth != berth;
        d.berth = berth;
        if papers != 0 {
            d.owner = papers;
        }
        if !matches!(f.is, Where::Themselves(_)) {
            q.at = at;
        }
        if moved {
            q.refitted();
            self.noted(who);
        }
    }
    /// What stood somewhere with somebody in it is being carried off: they go along. False, if that is nobody who is in anything for good.
    pub(in crate::life) fn goes_with_it(&mut self, id: Id) -> bool {
        let Some(no) = self.made_into(id).filter(|w| w.ware().way == Way::Fixture).map(|w| w.no) else { return false };
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
            d.berth = Berth::Wrought(no);
        }
        self.noted(id);
        true
    }

    /// It has been stood somewhere, as furniture is.
    pub(in crate::life) fn stands_there_now(&mut self, no: u32, prop: u32, at: [f32; 3]) {
        let Some(w) = self.page_mut(no).filter(|w| w.ware().way == Way::Fixture) else { return };
        w.last.0 = at;
        let who = w.who;
        if who == 0 || !self.p(who).alive() {
            return;
        }
        let q = self.p_mut(who);
        q.at = at;
        if let Some(d) = q.droid.as_deref_mut() {
            (d.berth, d.into) = (Berth::Set(prop, 0), Some(no));
        }
        self.noted(who);
    }

    /// Everything that has been found, held against the pages: each of them is somewhere, once. Says which of what was found has to have another number on it, by its place in the row, and
    /// who has nothing any more that holds them.
    fn held_against_the_pages(&mut self, found: &[Found]) -> (Vec<(usize, u32)>, Vec<u32>) {
        let mut by: FxHashMap<u32, Vec<usize>> = FxHashMap::default();
        for (i, f) in found.iter().enumerate() {
            by.entry(f.no).or_default().push(i);
        }
        let (mut other, mut gone) = (vec![], vec![]);
        for no in self.wrought.keys().copied().collect::<Vec<_>>() {
            let last = Vec3::from(self.wrought[&no].last.0);
            let mut v = by.remove(&no).unwrap_or_default();
            if v.is_empty() {
                let w = self.wrought.get_mut(&no).expect("one of the pages");
                w.missed = w.missed.saturating_add(1);
                if w.missed >= 2 { gone.push(no) }
                continue;
            }
            // (nearer first; and of two that are as near, the one that somebody has)
            let far = |f: &Found| if f.is == Where::Pack { f32::MAX } else { (Vec3::from(f.at) - last).length() };
            v.sort_by(|a, b| far(&found[*a]).total_cmp(&far(&found[*b])).then((found[*a].whom == 0).cmp(&(found[*b].whom == 0))));
            let mut had: FxHashSet<u16> = FxHashSet::default();
            let mut first = true;
            for i in v {
                let f = &found[i];
                if !had.insert(f.item) {
                    // there are two of it: this one is only a thing that looks like her
                    let page = self.wrought[&no].clone();
                    self.next_wrought += 1;
                    let n = self.next_wrought;
                    self.wrought.insert(n, Wrought { no: n, who: 0, head: None, beads: 0, last: (f.at, f.whom), ..page });
                    other.push((i, n));
                    continue;
                }
                if std::mem::take(&mut first) {
                    let papers = self.papers_for(f);
                    self.has_been_seen(f, papers);
                }
            }
        }
        // (and a number about which there is nothing to be read any more is a number on a thing. It gets a page, with nobody on it)
        for (no, v) in by {
            for i in v {
                other.push((i, self.a_page_for_nothing(no, &found[i])));
            }
        }
        (other, gone)
    }
    /// Whose it is: whoever has it, as long as nobody else has a better right to it.
    fn papers_for(&self, f: &Found) -> Id {
        match f.is {
            Where::Has(i) | Where::Wears(i) | Where::Keeps(i) => {
                let q = self.p(i);
                let mine = q.bag.iter().chain(q.hand.iter()).find(|s| s.no() == f.no).map_or(0, |s| s.owner);
                if mine != 0 { mine } else if q.made() { q.droid.as_deref().map_or(0, |d| d.owner) } else { i }
            }
            Where::Themselves(_) => 0,
            _ => f.whom,
        }
    }
    fn a_page_for_nothing(&mut self, no: u32, f: &Found) -> u32 {
        let kind = wares::of_item(f.item).map_or("backbone", |w| w.id);
        self.next_wrought = self.next_wrought.max(no);
        self.wrought.insert(no, Wrought { no, kind: kind.into(), grade: 3, pose: pose_of(kind), last: (f.at, f.whom), made: self.clock.t, oil: self.clock.t, ..Wrought::default() });
        no
    }
    /// Nothing holds them any more: they are a head, on the counter of the works that made it, or of the nearest there is; and the page is closed.
    pub(in crate::life) fn is_a_head_again(&mut self, no: u32) -> Option<(Id, [f32; 3])> {
        let w = self.page_is_closed(no)?;
        if w.who == 0 || !self.p(w.who).alive() {
            return None;
        }
        let at = self.nearest_counter(w.works, w.last.0).map_or(w.last.0, |l| self.entry(l));
        // (what they had been before that is long over; the head they came with has hung in a shop since)
        if let Some(d) = self.p_mut(w.who).droid.as_deref_mut() {
            (d.torso, d.limbs, d.berth, d.firm, d.into) = (None, [None; 4], Berth::Free, None, None);
            if let Some(h) = w.head { d.head = Limb { soul: w.who, ..h } }
        }
        self.put_android(w.who, Berth::Free, at);
        Some((w.who, at))
    }
    /// The works that made it, as long as it stands; else the nearest to a place.
    pub(in crate::life) fn nearest_counter(&self, own: Place, at: [f32; 3]) -> Option<Place> {
        let stands = |l: Place| l != (0, 0) && self.works_at(l).is_some();
        if stands(own) {
            return Some(own);
        }
        let far = |l: &Place| { let e = self.entry(*l); (e[0] - at[0]).hypot(e[2] - at[2]) };
        (0..self.land.towns.len() as u16).filter_map(|t| self.house_in(t, false)).filter(|l| stands(*l)).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Whoever is in something is in that and in nothing else; whoever says they are in something that says nothing of them is in nothing. Once a night, over everybody.
    fn nobody_is_in_two(&mut self) -> Vec<u32> {
        let mut out = vec![];
        for w in self.wrought.values_mut().filter(|w| w.who != 0) {
            let q = &mut self.people[w.who as usize];
            match q.droid.as_deref_mut() {
                Some(d) if q.died.is_none() => if d.into != Some(w.no) {
                    if d.into.is_none() { d.into = Some(w.no) } else { (w.who, w.beads) = (0, 0) }
                },
                // (it is over with them, and it is only a thing now)
                _ => (w.who, w.beads) = (0, 0),
            }
        }
        let lost: Vec<(Id, u32)> = self.people.iter().filter_map(|q| { let n = q.droid.as_deref()?.into?; (q.alive() && self.page(n).is_none_or(|w| w.who != q.id)).then_some((q.id, n)) }).collect();
        for (id, n) in lost {
            let d = self.people[id as usize].droid.as_deref_mut().expect("just read");
            d.into = None;
            if d.berth.wrought().is_some() {
                // there is no page to say where they were. It is written once more, and closed like any other
                self.next_wrought = self.next_wrought.max(n) + 1;
                let no = self.next_wrought;
                (d.into, d.berth) = (Some(no), Berth::Wrought(no));
                let head = d.head;
                let at = self.people[id as usize].at;
                self.wrought.insert(no, Wrought { no, kind: "lantern".into(), who: id, head: Some(Limb { soul: 0, ..head }), last: (at, 0), missed: 2, ..Wrought::default() });
                out.push(no);
            }
        }
        out
    }

    /// Nobody who is not grown keeps one. It goes to whoever they live with, or among the goods of the house.
    pub(in crate::life) fn out_of_young_hands(&mut self, id: Id) -> usize {
        if !self.too_young(id) {
            return 0;
        }
        let q = &mut self.people[id as usize];
        let mut v: Vec<Stack> = q.bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.no() != 0)).filter_map(Option::take).collect();
        if q.hand.as_ref().is_some_and(|s| s.no() != 0) { v.extend(q.hand.take()) }
        let mut worn = |w: &mut Vec<Garment>| { let (a, b): (Vec<_>, Vec<_>) = std::mem::take(w).into_iter().partition(|g| g.wrought != 0); *w = b; v.extend(a.into_iter().map(Stack::garment)) };
        worn(&mut q.wear.items);
        worn(&mut q.closet);
        q.trunk.iter_mut().for_each(|t| worn(&mut t.1));
        if v.is_empty() {
            return 0;
        }
        let (kin, home, n) = ([q.mother, q.father], q.home, v.len());
        let grown = kin.into_iter().find(|i| *i != 0 && self.p(*i).alive() && self.p(*i).adult(&self.clock) && !self.p(*i).made());
        for s in v {
            let left = match grown { Some(i) => self.p_mut(i).bag.add(s), None => Some(s) };
            let Some(s) = left else { continue };
            match home.and_then(|h| self.lots.get_mut(&(h.town, h.lot))) { Some(f) => f.stock.slots.push(Some(s)), None => self.pack.push(s) }
        }
        n
    }
}

/// So long after somebody has died whatever was with them is with nobody.
const LAID_OUT: f64 = 2.0 * DAY;

impl Stage {
    /// All there is, on the ground and in the boxes as well.
    fn past_all_of_it(&mut self, f: Look) {
        self.soc.past_everything(f);
        for t in &mut self.things {
            f(Where::Ground(t.pos), Carrier::Stack(&mut t.stack));
        }
        let mut v: Vec<_> = self.chests.iter_mut().collect();
        v.sort_unstable_by_key(|q| *q.0);
        for (c, b) in v {
            through(b, Where::Chest(Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5)), f);
        }
    }
    /// Once a night: over everything there is.
    pub fn look_everywhere_for_them(&mut self) {
        if self.soc.wrought.is_empty() {
            return;
        }
        self.a_night_with_a_needle();
        self.they_go_home();
        self.soc.they_go_through_their_houses();
        self.soc.locks_are_changed();
        let closed = self.soc.nobody_is_in_two();
        let now = self.soc.clock.t;
        // ---- out of hands that ought not to have it: whoever is not grown, and whoever is dead
        let (mut young, mut dead): (FxHashSet<Id>, FxHashSet<Id>) = Default::default();
        {
            let mut has: FxHashSet<Id> = FxHashSet::default();
            self.soc.past_everything(&mut |w, c| if c.no() != 0 { if let Where::Has(i) | Where::Wears(i) | Where::Keeps(i) = w { has.insert(i); } });
            for i in has {
                let q = self.soc.p(i);
                if self.soc.too_young(i) { young.insert(i); } else if q.died.is_some_and(|t| now - t > LAID_OUT) { dead.insert(i); }
            }
        }
        for i in young {
            self.soc.out_of_young_hands(i);
        }
        // ---- found, one after the other
        let mut row: Vec<(u32, u16, Where)> = vec![];
        self.past_all_of_it(&mut |w, c| if c.no() != 0 { row.push((c.no(), c.item(), w)) });
        let mut found: Vec<Found> = vec![];
        let mut at: Vec<usize> = vec![];
        for (i, (no, item, is)) in row.iter().enumerate() {
            // (what lies in a grave holds nobody)
            if matches!(is, Where::Has(x) | Where::Wears(x) | Where::Keeps(x) if dead.contains(x)) {
                continue;
            }
            let (p, whom) = self.soc.placed(*is);
            found.push(Found { no: *no, item: *item, is: *is, at: p, whom });
            at.push(i);
        }
        let n = found.len();
        // ---- and those who are to be found by themselves: on another body, on wheels, or standing by a door
        for w in self.soc.wrought.values().filter(|w| w.who != 0) {
            let q = self.soc.p(w.who);
            let Some(d) = q.droid.as_deref().filter(|d| q.alive() && d.into == Some(w.no)) else { continue };
            let there = match w.ware().way { Way::Body => true, Way::Fixture => matches!(d.berth, Berth::Set(..)), _ => false };
            if there && !found[..n].iter().any(|f| f.no == w.no) {
                let (at, whom) = self.soc.placed(Where::Themselves(w.who));
                found.push(Found { no: w.no, item: 0, is: Where::Themselves(w.who), at, whom });
            }
        }
        let (other, gone) = self.soc.held_against_the_pages(&found);
        // (whoever has one at home has had a word for it in the course of the day, most of them; and those who are good to anybody hardly ever forget it)
        let seed = self.soc.seed;
        let word: Vec<u32> = self.soc.wrought.values().filter(|w| w.who != 0 && w.last.1 > crate::life::person::PLAYER && chance(seed, w.no, now, 0x30AD) < 0.45 + 0.5 * self.soc.p(w.last.1).nature().temper.empathy).map(|w| w.no).collect();
        word.into_iter().for_each(|no| self.soc.a_word_for(no));
        if !other.is_empty() {
            let new: FxHashMap<usize, u32> = other.into_iter().filter(|o| o.0 < n).map(|(i, no)| (at[i], no)).collect();
            let mut i = 0;
            self.past_all_of_it(&mut |_, mut c| if c.no() != 0 {
                if let Some(no) = new.get(&i) { c.is_marked(*no) }
                i += 1;
            });
        }
        // ---- whoever nothing holds any more
        for no in gone.into_iter().chain(closed) {
            // (what is left in a grave is taken out of it, so that nobody is twice in the world when it is dug up)
            for i in &dead {
                let q = &mut self.soc.people[*i as usize];
                q.bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.no() == no)).for_each(|s| *s = None);
                q.wear.items.retain(|g| g.wrought != no);
                q.closet.retain(|g| g.wrought != no);
            }
            let Some((id, at)) = self.soc.is_a_head_again(no) else { continue };
            self.put_android(id, Berth::Free, at.into());
            if self.soc.p(id).droid.as_deref().is_some_and(|d| d.owner == PLAYER) {
                let (name, town) = (self.soc.p(id).given.clone(), self.soc.land.lot_at(at[0].floor() as i32, at[2].floor() as i32).map(|l| self.soc.land.history.places[l.0 as usize].name.clone()));
                self.toast(Tone::Word, match town { Some(t) => format!("{name} is on the counter of the scrap works in {t}, and is to be called for. There is only the head."), None => format!("There is a head on the ground somewhere, and it is {name}'s.") });
            }
        }
    }
    /// Every step a tenth of what is near, so that each of them is looked for twice a second: what people have about them, and what lies on the ground. Costs next to nothing as long as there
    /// are none.
    pub(in crate::life) fn look_about_for_them(&mut self, dt: f32) {
        let day = (self.soc.clock.t / DAY).floor() as i64;
        if self.looked != day {
            // (whoever has only just been let in begins with the day as it is: it is the nights that count)
            if std::mem::replace(&mut self.looked, day) != i64::MIN {
                self.look_everywhere_for_them();
            }
        }
        if self.soc.wrought.is_empty() {
            return;
        }
        let turn = (self.time * 20.0) as u32;
        // ---- whoever is on wheels has a will of her own as to where she is in the morning
        let slept = { let now = self.soc.clock.t; let was = std::mem::replace(&mut self.unsaid.last, now); was > 0.0 && now - was > 0.5 * HOUR };
        self.it_is_answered();
        if slept || turn % 20 == 7 { self.they_slip_away(slept) }
        if turn % 10 == 9 { self.she_stands_at_the_door() }
        if turn % 10 == 4 { self.they_go_about() }
        if turn % 200 == 111 { self.soc.they_fetch_theirs() }
        let mut seen: Vec<(Found, Id)> = vec![];
        let mut young: Vec<Id> = vec![];
        let here = |s: &Stage, id: Id, at: Vec3, out: &mut Vec<(Found, Id)>| {
            let q = s.soc.p(id);
            for (no, item, is, owner) in q.bag.iter().chain(q.hand.iter()).filter(|s| s.no() != 0).map(|s| (s.no(), s.id, Where::Has(id), s.owner)).chain(q.wear.items.iter().filter(|g| g.wrought != 0).map(|g| (g.wrought, WEAR0 + g.def, Where::Wears(id), 0))) {
                out.push((Found { no, item, is, at: at.into(), whom: id }, if owner != 0 { owner } else { id }));
            }
        };
        if turn % 10 == 0 && self.you.here {
            here(self, PLAYER, self.you.pos, &mut seen);
        }
        for a in self.live.iter().flatten().filter(|a| (a.id.wrapping_add(turn)) % 10 == 0) {
            let n = seen.len();
            here(self, a.id, a.pos, &mut seen);
            if seen.len() > n && self.soc.too_young(a.id) { young.push(a.id) }
        }
        for t in self.things.iter().filter(|t| t.id.wrapping_add(turn) % 10 == 0 && t.stack.no() != 0) {
            seen.push((Found { no: t.stack.no(), item: t.stack.id, is: Where::Ground(t.pos), at: t.pos.into(), whom: 0 }, t.stack.owner));
        }
        for (f, papers) in seen {
            let was = self.soc.page(f.no).map(|w| (w.last.1, w.who));
            // (somebody is one of these themselves for as long as they stand or go about. What is being carried is a thing)
            if self.soc.page(f.no).is_some_and(|w| w.ware().way == Way::Body) {
                continue;
            }
            self.soc.has_been_seen(&f, papers);
            if let Some(w) = self.soc.page(f.no) { w.tells_the_gunsmith() }
            if let Some((from, who)) = was.filter(|w| w.0 != f.whom && f.whom != 0) {
                self.has_changed_hands(f.no, who, from, f.whom);
            }
        }
        for i in young {
            self.soc.out_of_young_hands(i);
        }
        self.they_go_on(dt, turn);
    }
    /// How far somebody is from the last who had them, for whoever asks where a number is just now: near by it is looked for on the spot.
    pub fn where_is_it(&self, no: u32) -> Option<(Vec3, Id)> {
        let w = self.soc.page(no)?;
        let by = w.last.1;
        // (whoever goes about by herself is where she is, and not where whoever has her papers is)
        if w.who != 0 && w.ware().way == Way::Body && self.soc.p(w.who).alive() {
            return Some((self.get(w.who).map_or_else(|| Vec3::from(self.soc.whereabouts(w.who)), |a| a.pos), by));
        }
        let at = if by == PLAYER { self.you.pos } else if let Some(a) = self.get(by) { a.pos } else { Vec3::from(self.soc.where_it_was_last(no)?) };
        Some((at, by))
    }
}

/// Dice of its own for whatever happens to one of them, so that nobody else's fall otherwise for it.
pub(super) fn chance(seed: u64, no: u32, t: f64, k: i64) -> f32 {
    hash01(seed, &[no as i64, (t * 10.0) as i64, k])
}
