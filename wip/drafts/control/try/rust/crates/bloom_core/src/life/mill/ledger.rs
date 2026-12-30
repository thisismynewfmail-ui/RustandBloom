//! The ledger. Everybody who comes in gets a number and a page, and on the page stands what has been done, the last thing last. By that, somebody is found again; and it is written down
//! for the house's own good, and not for theirs.
//!
//! And what a docket says of whoever wears it is read here off the one who does ([`Society::reads_the_scales`]): how much of them there is, how good that is, and whether they are awake.

use super::{Cargo, Id, It, Mill, Place, Step, Ticket, Ware};
use crate::droid::{Droid, Go, Limb, Lump, Seat, Soil};
use crate::life::society::Society;
use bloom_mill::body::Part;
use bloom_mill::flow::Tok;
use bloom_mill::works::{Docket, What};

/// So many things are kept on a page: the first, which is that they came in, and the latest.
const STEPS: usize = 14;
/// So many pages, before the oldest of those go about whom there is nothing more to be said.
const PAGES: usize = 900;
/// And so many limbs of which it is known whose they were.
const LIMBS: usize = 900;

/// The same part, as the machines call it, and as everybody else does.
pub fn seat(p: Part) -> Seat {
    match p { Part::Head => Seat::Head, Part::Torso => Seat::Torso, Part::ArmL => Seat::ArmL, Part::ArmR => Seat::ArmR, Part::LegL => Seat::LegL, Part::LegR => Seat::LegR }
}
pub fn part(s: Seat) -> Part {
    match s { Seat::Head => Part::Head, Seat::Torso => Part::Torso, Seat::ArmL => Part::ArmL, Seat::ArmR => Part::ArmR, Seat::LegL => Part::LegL, Seat::LegR => Part::LegR }
}
/// How dirty it is, 0 .. 15: all that has got on it, and what shows most counts for most.
pub fn dirt(l: &Limb) -> u8 {
    let v = [Soil::Dirt, Soil::Rust, Soil::Soot, Soil::Oil].map(|s| l.soil(s));
    let (sum, top) = (v.iter().sum::<f32>(), v.iter().copied().fold(0.0f32, f32::max));
    ((0.6 * top + 0.4 * sum.min(1.0)) * 15.0).round() as u8
}
/// Which parts there are: a bit each.
pub fn parts_of(d: &Droid) -> u8 {
    Seat::ALL.into_iter().filter(|s| d.has(*s)).fold(0, |b, s| b | part(s).bit())
}
fn parts_on(l: &Lump) -> u8 {
    let own = part(l.limb.seat).bit();
    Seat::LIMBS.into_iter().zip(&l.on).filter(|(_, o)| o.is_some()).fold(own, |b, (s, _)| b | part(s).bit())
}
fn grams(kg: f32) -> u32 {
    (kg * 1000.0).round().max(1.0) as u32
}

impl Mill {
    /// The page of a lot.
    pub(in crate::life) fn page(&self, lot: u32) -> Option<&Ticket> {
        self.lots.iter().rev().find(|t| t.no == lot && lot != 0)
    }
    pub(in crate::life) fn page_mut(&mut self, lot: u32) -> Option<&mut Ticket> {
        self.lots.iter_mut().rev().find(|t| t.no == lot && lot != 0)
    }
    /// The last page there is about somebody.
    pub(in crate::life) fn page_of(&self, who: Id) -> Option<&Ticket> {
        self.lots.iter().rev().find(|t| t.who == who && who != 0)
    }
    /// It is written down.
    pub(in crate::life) fn writes(&mut self, lot: u32, when: f64, s: Step) {
        let Some(t) = self.page_mut(lot) else { return };
        // (nothing goes on after the end. What was theirs has their number on it all the same)
        if t.steps.iter().any(|s| matches!(s.1, Step::Ended(_))) { return; }
        // (the same twice running is written once)
        if let Some(l) = t.steps.last_mut().filter(|l| l.1 == s) { l.0 = when; return; }
        t.steps.push((when, s));
        if t.steps.len() > STEPS { t.steps.remove(1); }
    }
    /// A limb that has come off a lot has its number from now on, wherever it goes.
    pub(in crate::life) fn is_off(&mut self, lot: u32, x: &Lump) {
        if lot == 0 { return; }
        for l in x.all() { if !self.off.iter().any(|o| o.0 == l.seed) { self.off.push((l.seed, lot)); } }
        let n = self.off.len().saturating_sub(LIMBS);
        self.off.drain(..n);
    }
    /// A new page. When there are too many, those go of whom nothing is left there, the oldest first.
    pub(in crate::life) fn turns_a_page(&mut self, t: Ticket) {
        self.lots.push(t);
        if self.lots.len() <= PAGES { return; }
        let there: Vec<Id> = self.souls().map(|s| s.1).chain(self.gate.iter().map(|a| a.who)).chain(self.built.iter().map(|b| b.2)).collect();
        if let Some(k) = self.lots.iter().position(|t| !there.contains(&t.who)) { self.lots.remove(k); }
    }
    /// How many kilograms of whom is on a docket: which lots there are in something.
    pub(in crate::life) fn lots_in(&self, c: &Cargo) -> Vec<u32> {
        let known = |s: u32| self.off.iter().rev().find(|o| o.0 == s).map(|o| o.1);
        let mut v: Vec<u32> = match &c.it {
            It::Load(l) => l.lots.clone(),
            It::Soul(_) | It::Pair(..) => vec![c.docket.lot],
            It::Part(x) => x.all().filter_map(|l| known(l.seed)).chain([c.docket.lot]).collect(),
            It::Block(x) => x.iter().flat_map(|x| x.all()).filter_map(|l| known(l.seed)).chain([c.docket.lot]).collect(),
            It::Work(w) => w.chair.iter().flat_map(|x| x.all()).chain(&w.parts).chain(&w.spare).filter_map(|l| known(l.seed)).chain([c.docket.lot]).collect(),
            It::Ware(Ware::Ingot(l) | Ware::Weight(l) | Ware::Blank(l) | Ware::Plate(l) | Ware::Hook(l) | Ware::Railing(l)) => l.lots.clone(),
            _ => vec![],
        };
        // (a number without a page is only a number: there was nobody in that)
        v.retain(|n| self.page(*n).is_some());
        v.sort_unstable();
        v.dedup();
        v
    }
}

impl Society {
    /// What the scales would say, and what one sees at a glance: written on a docket, where the rest of what stands there stays.
    pub(in crate::life) fn reads_the_scales(&self, it: &It, d: &mut Docket) {
        match it {
            It::Soul(id) | It::Pair(id, _) => {
                let q = self.p(*id);
                let Some(b) = q.droid.as_deref() else { return };
                let other = if let It::Pair(_, o) = it { self.p(*o).droid.as_deref().map_or(0.0, |d| d.mass()) } else { 0.0 };
                if d.what != What::Cube { d.what = if b.torso.is_some() { What::Body } else { What::Head }; }
                d.some = q.alive();
                d.on = q.alive() && q.wakeful();
                d.walks = d.on && !matches!(b.go(), Go::Not | Go::Drag) && d.what == What::Body;
                d.has = parts_of(b);
                d.grams = grams(b.mass() + other);
                d.grade = (b.health() * 5.0).round().clamp(0.0, 5.0) as u8;
                d.cm = (b.tall() * 100.0) as u16;
                d.worth = b.worth().min(60_000.0) as u16;
                d.soil = b.all().map(|(_, l)| dirt(l)).max().unwrap_or(0);
                // (as long as they stand on their own feet and have not been past the four behind the Intake)
                d.pockets = if d.goes_through_the_row() && !d.framed { super::belongings::pockets(q) } else { [0; 4] };
            }
            It::Part(l) => {
                (d.some, d.on, d.walks) = (false, false, false);
                if d.what != What::Cube {
                    d.what = match l.limb.seat { Seat::Torso => What::Trunk, Seat::Head => What::Head, _ => What::Limb };
                }
                d.has = parts_on(l);
                d.grams = grams(l.mass());
                let n = l.all().count().max(1) as f32;
                d.grade = (l.all().map(|x| x.grade as f32).sum::<f32>() / n).round() as u8;
                // (as tall as whoever it was)
                d.cm = l.limb.model().build.tall as u16;
                d.worth = l.worth().min(60_000.0) as u16;
                d.soil = l.all().map(dirt).max().unwrap_or(0);
            }
            It::Block(v) => {
                (d.what, d.some, d.on, d.walks) = (What::Cube, false, false, false);
                d.grams = grams(v.iter().map(|x| x.mass()).sum());
            }
            It::Load(l) => (d.what, d.some, d.on, d.walks, d.has, d.grams) = (What::Load, false, false, false, 0, l.grams),
            It::Ware(_) => (d.what, d.some, d.on, d.walks, d.has) = (What::Ware, false, false, false, 0),
            // (at a table it is the clockwork that says whether something is being made there, or whether it is made)
            It::Work(w) => {
                // (whoever looks on; or, where it is finished and has not been lifted off yet, whoever is in it)
                let who = if w.who != 0 { w.who } else { w.done.as_deref().map_or(0, |it| self.whoever_is_in_it(it)) };
                let head = self.people.get(who as usize).filter(|q| who != 0 && q.alive()).and_then(|q| q.droid.as_deref()).map(|b| b.head);
                (d.some, d.on, d.walks) = (head.is_some(), who != 0 && self.p(who).wakeful(), false);
                (d.has, d.grams) = (w.has(), w.grams() + head.map_or(0, |h| grams(h.mass())));
                if let Some(c) = &w.chair { (d.cm, d.grade) = (c.limb.model().build.tall as u16, c.limb.grade); }
            }
            It::Frame => {}
        }
    }
    /// The same for whatever wears such a docket in a works.
    pub(in crate::life) fn reads_again(&mut self, l: Place, tok: Tok) {
        let Some(t) = self.works.mills.at(l).and_then(|m| m.works.flow.get(tok)) else { return };
        if matches!(t.c.it, It::Frame | It::Ware(_)) { return; }
        let mut d = t.c.docket.clone();
        self.reads_the_scales(&t.c.it, &mut d);
        if let Some(t) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(tok).is_some()).map(|m| m.works.flow.tok_mut(tok)) { t.c.docket = d; }
    }
    /// Somebody has come in there: a number, and a page.
    pub(in crate::life) fn opens_a_page(&mut self, l: Place, who: Id, by: Id, why: &str, paid: f32) -> u32 {
        self.works.mills.next_lot += 1;
        let no = self.works.mills.next_lot;
        let now = self.clock.t;
        let q = self.p(who);
        let t = Ticket { no, who, name: q.given.clone(), head: q.droid.as_deref().map(|d| d.head), by, why: why.into(), when: now, paid, steps: vec![(now, Step::In(paid))], ..Ticket::default() };
        if let Some(m) = self.works.mills.at_mut(l) { m.turns_a_page(t); }
        no
    }
    /// It is written down about whoever wears that docket.
    pub(in crate::life) fn is_written(&mut self, l: Place, tok: Tok, s: Step) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let Some(lot) = m.works.flow.get(tok).map(|t| t.c.docket.lot) else { return };
        m.writes(lot, now, s);
    }
}
