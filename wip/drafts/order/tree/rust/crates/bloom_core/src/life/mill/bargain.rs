//! The two counters upstairs, when it is the player who stands at them.
//!
//! What is agreed on is the same as for everybody else, and is in `desk.rs` and `shop.rs`. Here is what somebody needs who does it with a form in front of them: what they have with them that
//! could go on the scales, and what would be given for each ([`Stage::brings_there`]); the four ways of leaving it there ([`Way`]); who could be had for it instead, out of the window of the
//! works that makes them; what each thing in the Store was before it was a thing ([`Stage::store_there`]); how far a price comes down; and whether an arm would go on whoever stands beside one.
//!
//! Everything that is refused is refused with a sentence.

use super::desk::{Ticks, Why, FORTNIGHT};
use super::own_hands::Desks;
use super::shop::{Goods, Stall};
use super::talk::{over_the_counter, times, Known};
use super::{slips, Bulk, Id, It, Place, Step, Ticket, Ware};
use crate::droid::{Limb, Lump, Seat};
use crate::life::handle::capital;
use crate::life::item::{Skill, Stack, COPPER_INGOT, IRON_INGOT, IRON_PLATE, SCRAP, STEEL_INGOT, WIRE};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::tidings::Tone;
use crate::life::works::GIVES;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::works::{Letter, CLIPS};
use glam::Vec3;

/// So near somebody has to be to be with one, metres.
const WITH_ONE: f32 = 9.0;

/// What somebody has with them that could be put on the scales.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brought {
    /// somebody who stands beside one, or is a head in one's bag
    Who(Id),
    /// something in the bag, by its place in it
    Slot(usize),
}
/// The same, as it is written on the form.
#[derive(Clone, Debug, PartialEq)]
pub struct Have {
    pub what: Brought,
    pub name: String,
    /// what there is of it, and how good that is
    pub state: String,
    pub kg: f32,
    /// what is given for it
    pub pays: f32,
    /// who it is, and whether they are awake; nought: nobody
    pub who: Id,
    pub on: bool,
    pub lump: Option<Lump>,
    /// what the clerk would like to have said about it, and takes all the same
    pub note: Option<String>,
    /// why it is not taken
    pub why: Option<String>,
}
/// How it is left there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// for money
    Sell,
    /// for that one, out of the window
    Trade(Id),
    /// for nothing, and with no name on it
    Leave,
    /// to be had back
    Keep,
    /// to be made into something: what, stands on the green sheet (`wishes.rs`)
    Make,
}
/// What came of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Left {
    /// what was paid out; below nought, what had to be paid
    pub coins: f32,
    /// the number, if one was given
    pub lot: u32,
    pub words: String,
    /// who went home instead
    pub new: Id,
}
/// Somebody who could be had for whoever is given up.
#[derive(Clone, Debug, PartialEq)]
pub struct Newer {
    pub who: Id,
    pub name: String,
    pub words: String,
    pub price: f32,
}
/// Something in the Store, with all that is known about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub stall: Stall,
    /// what is asked for it now, after all that has been said about that
    pub asks: f32,
    pub story: Vec<String>,
    pub lump: Option<Lump>,
    pub kg: f32,
    /// there is somebody in it, and they are awake
    pub on: bool,
}
/// How a part goes on somebody who stands beside one.
#[derive(Clone, Debug, PartialEq)]
pub struct Tried {
    pub seat: Seat,
    pub words: String,
    pub fits: bool,
}
/// What has been said about a price.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haggled {
    pub lot: Place,
    pub what: Goods,
    /// what is asked, against what is on the ticket
    pub share: f32,
    pub tried: u8,
    pub day: i64,
}

/// What of a price is left after it has come down once.
const DOWN: f32 = 0.86;
/// And how often somebody can be asked on one day.
const PATIENCE: u8 = 3;

/// Metal, by the piece: how many kilograms each of them is taken for.
fn is_metal(s: &Stack) -> Option<Bulk> {
    match s.id {
        SCRAP | IRON_INGOT | STEEL_INGOT | IRON_PLATE => Some(Bulk::Metal),
        COPPER_INGOT | WIRE => Some(Bulk::Wire),
        _ => None,
    }
}
fn money(c: f32) -> String {
    format!("\u{a4}{c:.2}")
}

impl Desks {
    fn said_about(&self, l: Place, what: Goods, day: i64) -> Option<&Haggled> {
        self.haggled.iter().find(|h| h.lot == l && h.what == what && h.day == day)
    }
}

impl Society {
    /// What is given over the scales for somebody, before anybody has looked into the till: so much for every piece of them. Whoever is half a metre each way is one piece, and is paid for as one.
    pub(in crate::life) fn gives_for_somebody(&self, l: Place, id: Id) -> f32 {
        let Some(d) = self.p(id).droid.as_deref() else { return 0.0 };
        let price = self.works.mills.at(l).map_or(1.0, |m| m.works.rules.price);
        price * if super::victims::is_flat(d) { GIVES * self.worth_there(&It::Soul(id)) } else { d.all().map(|(_, x)| self.gives_for(l, &Lump::from(Limb { soul: 0, ..*x }))).sum::<f32>() }
    }
    /// Who stands behind the counter there, if anybody does: the one with the scales, or the one in the shop.
    fn keeper_there(&self, l: Place, intake: bool) -> Id {
        let v: Vec<Id> = self.lots.get(&l).map_or(vec![], |f| f.staff.clone());
        v.iter().copied().find(|i| self.keeps_a_counter(*i) == Some((l, intake))).or_else(|| v.into_iter().find(|i| self.keeps_a_counter(*i).is_some())).unwrap_or(0)
    }
    /// The story of a thing: what it was, off whom, which machine had it, and whether there is anybody left to ask.
    fn story_of(&self, l: Place, s: &Stall, x: Option<&Lump>) -> Vec<String> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let mut v = vec![];
        let day = |t: f64| super::desk::ago((self.clock.t - t) / DAY, self.clock.hour());
        let page = m.page(s.lot);
        // ---- what it is, and how good
        if let Some(x) = x {
            v.push(format!("{}.", capital(&x.limb.label())));
            if x.limb.mended > 0 { v.push(format!("It has been mended {}.", if x.limb.mended == 1 { "once".into() } else { format!("{} times", times(x.limb.mended as u32)) })); }
            if x.limb.off > 1 { v.push(format!("It has been on {} people.", times(x.limb.off as u32))); }
        }
        let came = |t: &Ticket| format!("{} came in {}: {}{}.", t.name, day(t.when), if t.why.is_empty() { "nobody said why" } else { &t.why }, if t.paid > 0.0 { format!(", {}", money(t.paid)) } else { String::new() });
        match (s.what, page) {
            (Goods::Part(_), None) => v.push("No number. Whoever it was came off the cart.".into()),
            (Goods::Part(_), Some(t)) => {
                v.push(came(t));
                let off = |x: &Lump| t.steps.iter().rev().find(|k| k.1 == Step::Lost(x.limb.seat)).or_else(|| t.steps.iter().rev().find(|k| matches!(k.1, Step::Lost(_))));
                if let (Some(x), Some((when, _))) = (x, x.and_then(off)) { v.push(format!("The {} came off {}{}.", x.limb.seat.name(), day(*when), self.by_which(l, t))); }
                v.push(self.what_became_of(l, t));
            }
            (Goods::Somebody(id), Some(t)) => {
                v.push(came(t));
                let q = self.p(id);
                if let Some(k) = t.steps.iter().rev().find(|k| matches!(k.1, Step::Wiped(_))) { v.push(format!("{}, {}.", capital(&slips::step_text(&k.1)), day(k.0))); }
                if let Some(o) = q.ties.iter().filter(|t| t.who != 0 && !self.p(t.who).made()).max_by(|a, b| a.known.total_cmp(&b.known)) { v.push(format!("{} asks after {}, now and then.", q.given, self.p(o.who).given)); }
            }
            (Goods::Somebody(id), None) => v.push(format!("Nobody has written down where {} is from.", self.p(id).given)),
            // (in the window of Pickup: who that is, what they were that week, and until when)
            (Goods::Made(no), _) => if let Some(w) = self.page(no) {
                match self.soul_of(no) {
                    Some(id) => {
                        let q = self.p(id);
                        v.push(format!("{} is in it, and is awake.", q.given).replace(", and is awake", if q.wakeful() { ", and is awake" } else { "" }));
                        if w.times > 0 { v.push(format!("{} has been something else before: {}.", q.given, if w.times == 1 { "once".into() } else { format!("{} times", times(w.times as u32)) })); }
                    }
                    None => v.push(if w.of != 0 { format!("It was a part of {}. There is nobody in it.", self.p(w.of).given) } else { "Hands of the house. There is nobody in it.".into() }),
                }
                v.push("It stands there until four.".into());
            },
            (Goods::Ticket(no), _) => match m.store.iter().find(|o| o.no == no).map(|o| &o.it) {
                Some(It::Soul(id) | It::Pair(id, _)) => {
                    if let Some(t) = page { v.push(came(t)); }
                    let q = self.p(*id);
                    if let Some(d) = q.droid.as_deref() { v.push(format!("{}. {:.0} kilos.", capital(&d.describe()), d.mass())); }
                    v.push(if q.wakeful() { format!("{} is awake. It says so on the ticket, in pencil.", q.given) } else { "It does not say on the ticket whether there is anybody in it.".into() });
                    if let Some(It::Pair(_, o)) = m.store.iter().find(|x| x.no == no).map(|x| &x.it) { v.push(format!("And {}. One cannot be had without the other.", self.p(*o).given)); }
                }
                Some(It::Ware(w)) => {
                    let lots: Vec<u32> = match w { Ware::Ingot(b) | Ware::Weight(b) | Ware::Blank(b) | Ware::Plate(b) | Ware::Hook(b) | Ware::Railing(b) => b.lots.clone(), _ => vec![] };
                    let names: Vec<String> = lots.iter().filter_map(|n| m.page(*n)).map(|t| t.name.clone()).collect();
                    match (names.len(), w) {
                        (0, Ware::Goods(_)) => v.push(page.map_or("Whose it was is not written down.".into(), |t| format!("It was {}'s. It was in a pocket.", t.name))),
                        (0, Ware::Likeness { name, .. }) => v.push(format!("{name} went into the mould herself. It is how one gets a likeness.").replace("herself", page.map_or("alone", |t| match super::desk::pronouns(self.p(t.who))[1] { "him" => "himself", "it" => "itself", _ => "herself" }))),
                        (0, Ware::Reel { name, .. }) => v.push(format!("{name} does not miss it. That is what was combed out.")),
                        (0, Ware::Voice { name, .. }) => v.push(format!("{name} says nine things. After that it is the first one again.")),
                        (0, _) => v.push("There was nobody in it.".into()),
                        (1, _) => v.push(format!("It was {}.", names[0])),
                        _ => v.push(format!("It was {}.", super::talk::listed(&names.iter().map(String::as_str).collect::<Vec<_>>()))),
                    }
                    if let Some(t) = page.filter(|_| matches!(w, Ware::Goods(_))) { v.push(self.what_became_of(l, t)); }
                }
                Some(It::Block(b)) => {
                    let who: Vec<String> = { let mut n: Vec<u32> = b.iter().flat_map(|x| x.all()).filter_map(|x| m.off.iter().rev().find(|o| o.0 == x.seed)).map(|o| o.1).collect(); n.sort_unstable(); n.dedup(); n.into_iter().filter_map(|n| m.page(n)).map(|t| t.name.clone()).collect() };
                    v.push(if who.is_empty() { "None of it has a number.".into() } else { format!("Some of it was {}'s.", super::talk::listed(&who.iter().map(String::as_str).collect::<Vec<_>>())) });
                }
                Some(It::Load(b)) => v.push(match b.lots.len() { 0 => "There is nobody in it.".into(), 1 => "One lot is in it.".into(), n => format!("{} lots are in it.", capital(&times(n as u32))) }),
                _ => {}
            },
        }
        v
    }
    /// ", in the undoer": which of the machines that take arms off had them, as far as their docket says.
    fn by_which(&self, l: Place, t: &Ticket) -> String {
        let clips = self.works.mills.at(l).and_then(|m| m.works.docket(m.token_of(t.who)?)).map_or(0, |d| d.clips);
        let had = |s: &str| CLIPS.iter().position(|c| *c == s).is_some_and(|i| clips >> i & 1 == 1);
        ["undoer", "pull", "unwind"].into_iter().find(|s| had(s)).and_then(bloom_mill::station::by_id).map_or(String::new(), |m| format!(", in {}", m.name))
    }
    fn what_became_of(&self, l: Place, t: &Ticket) -> String {
        // (of whoever went before anybody here had heard of them there is what stands on the page)
        if t.who == 0 { return t.steps.iter().rev().find(|k| matches!(k.1, Step::Ended(_))).map_or(String::new(), |k| format!("There was an end of {} {}.", t.name, super::desk::ago((self.clock.t - k.0) / DAY, self.clock.hour()))); }
        match self.asks_after(l, t.who) {
            Some(f) if f.still == super::desk::Still::Ended => format!("There is an end of {}.", t.name),
            Some(f) => format!("{} is {}.", t.name, f.state),
            None => String::new(),
        }
    }
}

impl Stage {
    /// Whoever is with the player there, and was made: beside them, or a head in their bag.
    fn with_one(&self) -> Vec<Id> {
        let at = self.you.pos;
        let near = self.live.iter().flatten().filter(|a| (a.pos - at).length() < WITH_ONE).map(|a| a.id).filter(|i| self.soc.p(*i).droid.as_deref().is_some_and(|d| d.berth.line().is_none() && (d.owner == PLAYER || self.soc.p(*i).follows == PLAYER)));
        let held = self.soc.p(PLAYER).bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|i| *i != 0);
        let mut v: Vec<Id> = near.chain(held).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
    /// All that could be put on the scales there, by whoever stands before them, and what would be given for it.
    pub fn brings_there(&self, l: Place) -> Vec<Have> {
        let mut v = vec![];
        for id in self.with_one() {
            let q = self.soc.p(id);
            let Some(d) = q.droid.as_deref().filter(|_| q.alive()) else { continue };
            let owner = self.soc.says_mine(id);
            let note = if owner == 0 { None } else if owner != PLAYER { Some(format!("The papers are in the name of {}. Nobody will ask twice.", self.soc.p(owner).name())) } else { None };
            let why = if self.soc.being_seen_to(id, None) { Some(format!("They have {} on the bench.", q.given)) } else { self.may_touch(PLAYER, id).err() };
            let pays = self.soc.gives_for_somebody(l, id);
            let note = note.or(self.is_short_of(l, pays)).or_else(|| super::belongings::goes_as_well(q));
            v.push(Have { what: Brought::Who(id), name: q.given.clone(), state: super::desk::what_is_left(d), kg: d.mass(), pays: pays.min(self.soc.till(l)), who: id, on: q.wakeful(), lump: None, note, why });
        }
        for (i, s) in self.soc.p(PLAYER).bag.slots.iter().enumerate() {
            let Some(s) = s.as_ref().filter(|s| !s.locked()) else { continue };
            if let Some(x) = s.lump.as_deref().filter(|x| x.limb.soul == 0) {
                let note = (s.owner != 0 && s.owner != PLAYER).then(|| "It has somebody else's number on it.".to_string()).or(self.is_short_of(l, self.soc.gives_for(l, x)));
                v.push(Have { what: Brought::Slot(i), name: x.limb.plain(), state: x.limb.grade_name().into(), kg: x.mass(), pays: self.soc.gives_for(l, x).min(self.soc.till(l)), who: 0, on: false, lump: Some(*x), note, why: None });
            } else if is_metal(s).is_some() {
                v.push(Have { what: Brought::Slot(i), name: s.name(), state: if s.n > 1 { format!("{} of them", times(s.n as u32)) } else { "one".into() }, kg: s.mass(), pays: (s.value() * s.n as f32 * 0.35).min(self.soc.till(l)), who: 0, on: false, lump: None, note: None, why: None });
            }
        }
        v
    }
    /// What is said when there is not as much in the till as would have to come out of it.
    fn is_short_of(&self, l: Place, pays: f32) -> Option<String> {
        (self.soc.till(l) + 0.5 < pays).then(|| if self.soc.till(l) < 1.0 { "It would come to more. There is nothing in the till today.".to_string() } else { "It would come to more. That is all there is in the till today.".into() })
    }
    /// Those in the window of the works that makes them, in the same town: whom one could have for an old one. The cheapest first.
    pub fn newer_there(&self, l: Place) -> Vec<Newer> {
        let Some(house) = self.soc.house_in(l.0, true) else { return vec![] };
        let mut v: Vec<Newer> = self.soc.on_offer(house).into_iter().filter_map(|i| {
            let q = self.soc.p(i);
            let d = q.droid.as_deref().filter(|d| q.alive() && d.torso.is_some())?;
            Some(Newer { who: i, name: q.given.clone(), words: d.model().name.to_string(), price: d.price? })
        }).collect();
        v.sort_by(|a, b| a.price.total_cmp(&b.price).then(a.who.cmp(&b.who)));
        v
    }

    /// It is agreed on, and signed. Err: why it is not.
    pub fn gives_there(&mut self, l: Place, what: Brought, how: Way, ticks: Ticks, why: Why) -> Result<Left, String> {
        if self.soc.works.mills.at(l).is_none() { return Err("There is no works here.".into()); }
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        let Some(h) = self.brings_there(l).into_iter().find(|h| h.what == what) else { return Err("You have not got that with you.".into()) };
        if let Some(w) = h.why { return Err(w); }
        if h.who == 0 { return self.puts_it_on_the_counter(l, &h, how); }
        let id = h.who;
        let name = h.name.clone();
        self.near_enough(PLAYER, id).or_else(|e| if self.creative { Ok(()) } else { Err(e) })?;
        // ---- what is ticked has to be paid for, out of what is given for them or out of one's own pocket
        let ticks = Ticks { keep: if how == Way::Keep { ticks.keep.min(14) } else { 0 }, whole: ticks.whole && how != Way::Keep, ..ticks };
        // (nobody is kept there who is only kept; and what is to be made of somebody is written down on a sheet of its own)
        if how == Way::Make { return Err("Then it is the green one. What are they to be?".into()); }
        if how == Way::Keep && self.soc.makes_things(l) { return Err("They do not keep anybody here. They make things.".into()); }
        if how == Way::Keep && ticks.keep == 0 { return Err("Kept for how many days? It says 'none'.".into()); }
        let gets = if matches!(how, Way::Sell | Way::Trade(_)) { h.pays } else { 0.0 };
        let has = self.soc.p(PLAYER).coins;
        let new = match how {
            Way::Trade(i) => {
                let Some(n) = self.newer_there(l).into_iter().find(|n| n.who == i) else { return Err(if self.newer_there(l).is_empty() { "There is no new one to be had in this town.".into() } else { "That one has been sold.".into() }) };
                if !self.soc.p(id).droid.as_deref().is_some_and(|d| d.torso.is_some()) { return Err("A head alone is not traded in. It is sold.".into()); }
                Some(n)
            }
            _ => None,
        };
        let asks = ticks.costs() + new.as_ref().map_or(0.0, |n| n.price);
        if has + gets < asks { return Err(format!("That comes to {}. They give {} for {name}, and you have {}.", money(asks), money(gets), money(has))); }
        // ---- it is written down
        let before = self.soc.p(PLAYER).coins;
        self.is_scrapped(PLAYER, l, id, ticks, why)?;
        let lot = self.soc.works.mills.at(l).and_then(|m| m.page_of(id)).map_or(0, |t| t.no);
        let paid = self.soc.works.mills.at(l).and_then(|m| m.page(lot)).map_or(0.0, |t| t.paid);
        if matches!(how, Way::Leave | Way::Keep) && paid > 0.0 {
            // (nothing is given for whoever is only left there)
            self.soc.p_mut(PLAYER).coins -= paid;
            self.soc.into_the_till(l, paid);
        }
        let now = self.soc.clock.t;
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            if let Some(t) = m.page_mut(lot) {
                if matches!(how, Way::Leave | Way::Keep) { t.paid = 0.0; if let Some(s) = t.steps.first_mut() { s.1 = Step::In(0.0); } }
                // (no papers, no money, no questions. Whoever asks is told that nobody has signed)
                if how == Way::Leave { t.by = 0; t.why = String::new(); }
                if how == Way::Keep { t.kept = now + (ticks.keep as f64 * DAY).min(FORTNIGHT); }
            }
            if let Some(a) = m.gate.iter_mut().rev().find(|a| a.who == id) {
                if how == Way::Leave { a.by = 0; }
                if how == Way::Keep { a.letter = Letter::K; }
                if let Some(n) = &new { a.new = n.who; }
            }
        }
        // ---- whoever goes home instead
        let mut words = match how {
            Way::Sell => format!("{name} is told to stand over there."),
            Way::Leave => format!("{name} is left there. Nobody has asked you anything."),
            Way::Keep => format!("There is a K on it. {name} is kept for {}.", if ticks.keep == 1 { "a day".into() } else { format!("{} days", times(ticks.keep as u32)) }),
            Way::Trade(_) | Way::Make => String::new(),
        };
        if let Some(n) = &new {
            let Some(house) = self.soc.house_in(l.0, true) else { return Err("There is no new one to be had in this town.".into()) };
            if self.soc.bought(n.who, PLAYER, house, n.price) {
                self.soc.hands_over_the_house(id, n.who, PLAYER, l);
                let me = self.you.pos;
                let at = self.step_off(me, 3, |q| (q - me).length() + if (q.y - me.y).abs() > 1.0 { 40.0 } else { 0.0 }).unwrap_or(me);
                self.soc.p_mut(n.who).follows = PLAYER;
                self.put_android(n.who, crate::droid::Berth::Free, at);
                words = format!("{name} is told to stand over there. {} is told to stand here.", n.name);
            } else { words = format!("{name} is told to stand over there. {} has been sold in the meantime.", n.name); }
        }
        // ---- the half of the ticket. Whoever has left somebody without a name has none
        if how != Way::Leave && !self.soc.is_handed_a_ticket(PLAYER, l, id) { self.toast(Tone::Word, "They hold out the ticket. There is no room for it in your bag, and they let go of it."); }
        self.the_keeper_says(l, true, if how == Way::Keep || ticks != Ticks::default() { "list" } else { "intake" }, id);
        Ok(Left { coins: self.soc.p(PLAYER).coins - before, lot: if how == Way::Leave { 0 } else { lot }, words, new: new.map_or(0, |n| n.who) })
    }
    /// A part out of the bag, or metal: that is not given a ticket.
    fn puts_it_on_the_counter(&mut self, l: Place, h: &Have, how: Way) -> Result<Left, String> {
        let Brought::Slot(i) = h.what else { return Err("They do not take that.".into()) };
        match how {
            Way::Trade(_) => return Err("One thing is not given for another here. Sell it, and buy the other.".into()),
            Way::Keep => return Err("Parts are not kept. They are sold, or they are left.".into()),
            Way::Make => return Err("Then it is the green one. What is it to be?".into()),
            _ => {}
        }
        let before = self.soc.p(PLAYER).coins;
        if h.lump.is_some() {
            let n = self.scrap_part(PLAYER, l, i)?;
            if how == Way::Leave { self.soc.p_mut(PLAYER).coins -= n; self.soc.into_the_till(l, n); }
        } else {
            let Some(s) = self.soc.p(PLAYER).bag.slots.get(i).and_then(|s| s.clone()) else { return Err("You have not got that with you.".into()) };
            let Some(of) = is_metal(&s) else { return Err("They do not take that.".into()) };
            self.soc.p_mut(PLAYER).bag.slots[i] = None;
            if let Some(m) = self.soc.works.mills.at_mut(l) { m.tank[of as usize] += (h.kg * 1000.0) as u64; }
            if how != Way::Leave { let n = self.soc.from_the_till(l, h.pays); self.soc.p_mut(PLAYER).coins += n; }
            self.events.push(Event::Sound { name: "metal", at: self.you.pos + Vec3::Y, loud: 0.5 });
        }
        Ok(Left { coins: self.soc.p(PLAYER).coins - before, lot: 0, words: if how == Way::Leave { format!("The {} is left there.", h.name) } else { format!("{:.1} kilos. It goes down the chute.", h.kg) }, new: 0 })
    }
    /// Whoever stands behind a counter says something about that to the player, if they are there.
    fn the_keeper_says(&mut self, l: Place, intake: bool, about: &str, whom: Id) {
        let k = self.soc.keeper_there(l, intake);
        if k == 0 || self.get(k).is_none_or(|a| (a.pos - self.you.pos).length() > 10.0) { return; }
        let mut r = Rng::new(hash(self.soc.seed, &[k as i64, whom as i64, (self.time * 2.0) as i64, 0xC0E]));
        let mut w = Known::new().with("day", if self.soc.clock.hour() < 12.0 { "morning" } else { "afternoon" });
        if whom != 0 { let [a, b, c] = super::desk::pronouns(self.soc.p(whom)); w = w.with("they", a).with("them", b).with("their", c); }
        let bent = super::desk::behind_a_counter(self.soc.p(k));
        if let Some(t) = over_the_counter(about, &w, bent, &mut r) { self.says_there(k, PLAYER, t, 0.5); }
    }
    /// The sheet with what everything costs. There is a pile of them.
    pub fn takes_the_dues(&mut self, l: Place) -> Result<(), String> {
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        let p = self.soc.dues(l);
        if self.soc.p(PLAYER).bag.iter().any(|s| s.id == p.id && s.text == p.text) { return Err("You have one of those already.".into()); }
        if self.soc.p_mut(PLAYER).bag.add(p).is_some() { Err("There is no room left in the bag.".into()) } else { Ok(()) }
    }
    /// The tickets in the bag: in which place each of them is, and what lot it is about.
    pub fn tickets_with_one(&self) -> Vec<(usize, u32)> {
        self.soc.p(PLAYER).bag.slots.iter().enumerate().filter_map(|(i, s)| Some((i, slips::lot_on(s.as_ref()?)?))).collect()
    }

    // ------------------------------------------------------------- the Store

    /// Everything in the Store, board by board, each with what is known about it.
    pub fn store_there(&self, l: Place) -> Vec<Shown> {
        let day = (self.soc.clock.t / DAY).floor() as i64;
        self.soc.in_the_store(l).into_iter().map(|s| {
            let lump = match s.what {
                Goods::Part(seed) => self.soc.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|q| q.lump.as_deref()).find(|x| x.limb.seed == seed).copied(),
                Goods::Ticket(no) => self.soc.works.mills.at(l).and_then(|m| m.store.iter().find(|o| o.no == no)).and_then(|o| match &o.it { It::Part(x) => Some(*x), It::Block(v) => v.first().copied(), _ => None }),
                Goods::Somebody(_) | Goods::Made(_) => None,
            };
            let kg = match s.what {
                Goods::Made(no) => self.soc.page(no).map_or(0.0, |w| w.parts.iter().map(|x| x.mass()).sum()),
                Goods::Ticket(no) => self.soc.works.mills.at(l).and_then(|m| m.store.iter().find(|o| o.no == no)).map_or(0.0, |o| match &o.it {
                    It::Block(v) => v.iter().map(|x| x.mass()).sum(),
                    It::Load(b) => b.grams as f32 / 1000.0,
                    It::Ware(Ware::Ingot(b) | Ware::Weight(b) | Ware::Blank(b) | Ware::Plate(b) | Ware::Hook(b) | Ware::Railing(b)) => b.grams as f32 / 1000.0,
                    It::Ware(Ware::Likeness { grams, .. }) => *grams as f32 / 1000.0,
                    It::Part(x) => x.mass(),
                    _ if s.who != 0 => self.soc.p(s.who).droid.as_deref().map_or(0.0, |d| d.mass()),
                    _ => 0.0,
                }),
                Goods::Somebody(id) => self.soc.p(id).droid.as_deref().map_or(0.0, |d| d.mass()),
                Goods::Part(_) => lump.map_or(0.0, |x| x.mass()),
            };
            let share = self.soc.works.mills.desks.said_about(l, s.what, day).map_or(1.0, |h| h.share);
            Shown { asks: (s.coins * share).max(0.5), story: self.soc.story_of(l, &s, lump.as_ref()), lump, kg, on: s.who != 0 && self.soc.p(s.who).wakeful(), stall: s }
        }).collect()
    }
    fn stall_there(&self, l: Place, what: Goods) -> Result<Shown, String> {
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        self.store_there(l).into_iter().find(|s| s.stall.what == what).ok_or_else(|| "Somebody else has had it.".into())
    }
    /// "Is that the last word?" It comes down by a seventh, or it does not. Ok: what is asked now, and whether that is less than before.
    pub fn haggles_there(&mut self, l: Place, what: Goods) -> Result<(f32, bool), String> {
        let s = self.stall_there(l, what)?;
        let day = (self.soc.clock.t / DAY).floor() as i64;
        let k = self.soc.keeper_there(l, false);
        if k == 0 || self.get(k).is_none_or(|a| (a.pos - self.you.pos).length() > 14.0) && !self.creative { return Err("There is nobody here whom one could talk down. It costs what is on it.".into()); }
        let h = self.soc.works.mills.desks.said_about(l, what, day).copied().unwrap_or(Haggled { lot: l, what, share: 1.0, tried: 0, day });
        if h.tried >= PATIENCE { return Err("They have said what it costs. They will not say it again today.".into()); }
        if s.asks < 1.0 { return Err("It cannot very well cost less than that.".into()); }
        let q = self.soc.p(k);
        let t = q.tie(PLAYER).copied();
        // (the same as with anybody who has something to sell: `talk`)
        let odds = (0.34 + self.soc.p(PLAYER).skill(Skill::Trade) * 0.45 + t.map_or(0.0, |t| t.like * 0.3 + t.trust * 0.15) - 0.10 * h.tried as f32 + if q.has_tag("greedy") { -0.15 } else { 0.0 }).clamp(0.03, 0.97);
        let mut r = Rng::new(hash(self.soc.seed, &[k as i64, day, h.tried as i64, hash_of(what), 0x4A66]));
        let down = r.chance(odds);
        let h = Haggled { share: if down { h.share * DOWN } else { h.share }, tried: h.tried + 1, ..h };
        let v = &mut self.soc.works.mills.desks.haggled;
        v.retain(|x| x.day == day && !(x.lot == l && x.what == what));
        v.push(h);
        self.me().practise(Skill::Trade, if down { 0.5 } else { 0.25 });
        self.the_keeper_says(l, false, if down { "store" } else { "poor" }, s.stall.who);
        Ok(((s.stall.coins * h.share).max(0.5), down))
    }
    /// It is had, for what was agreed on.
    pub fn buys_there(&mut self, l: Place, what: Goods) -> Result<String, String> {
        let s = self.stall_there(l, what)?;
        if self.soc.p(PLAYER).coins < s.asks { return Err(format!("It is {}, and you have not got that.", money(s.asks))); }
        // (the ticket says more than has been agreed on: the difference goes over the counter and comes back)
        let off = s.stall.coins - s.asks;
        self.soc.p_mut(PLAYER).coins += off;
        let d = match self.soc.store_sells(l, PLAYER, what) {
            Ok(d) => { self.soc.from_the_till(l, off); d }
            Err(e) => { self.soc.p_mut(PLAYER).coins -= off; return Err(e); }
        };
        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.5 });
        if let Goods::Made(_) = what { return Ok(format!("It is put by for you: {}. The arm fetches it.", the(&s.stall.name))); }
        if d.head != 0 {
            self.comes_along(d.head);
            return Ok(format!("{} is yours. There is a paper that says so.", self.soc.p(d.head).given));
        }
        Ok(format!("Wrapped up for you: {}.", the(&s.stall.name)))
    }
    /// Whoever has been bought there comes along on their own feet; and whoever has none is put into one's hands, or down beside one.
    pub(super) fn comes_along(&mut self, id: Id) {
        self.soc.p_mut(id).follows = PLAYER;
        let walks = self.soc.p(id).droid.as_deref().is_some_and(|d| d.moves());
        let near = self.you.pos;
        if walks {
            let to = self.step_off(near, 3, |q| (q - near).length() + if (q.y - near.y).abs() > 1.0 { 40.0 } else { 0.0 }).unwrap_or(near);
            self.put_android(id, crate::droid::Berth::Free, to);
        } else if self.lift(PLAYER, id).is_err() {
            let beside = near + glam::Quat::from_rotation_y(self.you.yaw) * Vec3::new(0.35, 0.1, -0.7);
            self.put_android(id, crate::droid::Berth::Free, beside);
            // (they were at the other end of the shop, and have been brought over the counter: now they are within reach)
            let _ = self.lift(PLAYER, id);
        }
    }
    /// How a part in the Store goes on whoever stands beside one: it is held against them, and is not bought by that. In which socket, and what one sees.
    pub fn tries_there(&self, l: Place, what: Goods, whom: Id) -> Result<Tried, String> {
        let s = self.stall_there(l, what)?;
        let Some(x) = s.lump.filter(|x| x.limb.seat != Seat::Head && !matches!(s.stall.board, "cubes")) else { return Err("That is not something one tries on.".into()) };
        if !self.with_one().contains(&whom) { return Err("There is nobody beside you to try it on.".into()); }
        let q = self.soc.p(whom);
        let Some(d) = q.droid.as_deref() else { return Err("It would not hold.".into()) };
        // (where there is one already it is held beside it: that is what trying on is)
        let seat = match d.place_for(&x) { Ok(s) => s, Err(crate::droid::Wont::Taken) => x.limb.seat, Err(e) => return Err(e.text().into()) };
        if x.limb.broken() { return Err(crate::droid::Wont::Broken.text().into()); }
        Ok(Tried { seat, fits: true, words: how_it_sits(d, &x.limb, seat, &q.given, super::desk::pronouns(q)) })
    }
    /// The parts that somebody has on, with that one in its place: for whoever draws them.
    pub fn with_that_on(&self, l: Place, what: Goods, whom: Id) -> Option<crate::droid::Droid> {
        let t = self.tries_there(l, what, whom).ok()?;
        let x = self.stall_there(l, what).ok()?.lump?;
        let mut d = self.soc.p(whom).droid.as_deref()?.clone();
        match t.seat {
            Seat::Torso => { d.torso = Some(x.limb); for (a, b) in d.limbs.iter_mut().zip(x.on) { if a.is_none() { *a = b; } } }
            s => { let i = s.hook()?; d.limbs[i] = Some(x.limb); }
        }
        Some(d)
    }
}
fn hash_of(g: Goods) -> i64 {
    match g { Goods::Part(n) => n as i64, Goods::Somebody(n) => n as i64 | 1 << 40, Goods::Ticket(n) => n as i64 | 1 << 41, Goods::Made(n) => n as i64 | 1 << 42 }
}
/// The one on the other side.
fn other(s: Seat) -> Seat {
    match s { Seat::ArmL => Seat::ArmR, Seat::ArmR => Seat::ArmL, Seat::LegL => Seat::LegR, Seat::LegR => Seat::LegL, s => s }
}
/// "the cube", for a cube.
pub(super) fn the(n: &str) -> String {
    format!("the {}", n.strip_prefix("a ").or(n.strip_prefix("an ")).unwrap_or(n))
}
/// How long such a limb is, in centimetres: near enough for whoever looks at it from two steps away.
fn long(l: &Limb) -> f32 {
    let b = &l.model().build;
    b.tall * if l.seat.arm() { 0.43 } else { 0.50 } * (1.0 + 0.05 * b.limb)
}
/// What one sees when it is held against them.
fn how_it_sits(d: &crate::droid::Droid, x: &Limb, at: Seat, name: &str, [_, them, their]: [&str; 3]) -> String {
    let same = d.torso.as_ref().is_some_and(|t| t.same_make(x)) || d.head.same_make(x);
    let v = if at == Seat::Torso { "It would do. One would get used to the back.".to_string() } else if x.seat != at { format!("It is a {}, and it would go on. {name} would have two of those.", x.seat.name()) } else {
        // (against the other one, or against what they came with)
        let other = d.limb(other(at)).copied().unwrap_or(Limb { class: d.head.class, model: d.head.model, ..*x });
        let by = long(x) - long(&other);
        let much = |n: f32| match n { n if n < 4.0 => "two fingers".to_string(), n if n < 9.0 => "half a hand".into(), n if n < 16.0 => "a hand".into(), _ => "a head".into() };
        if same { format!("It might have been made for {them}. It was.") } else if by.abs() < 1.6 { format!("It goes on with a click. The colour is not {their}.") } else { format!("It goes on. It is {} too {}.", much(by.abs()), if by > 0.0 { "long" } else { "short" }) }
    };
    let mine = d.limb(at).map(|l| l.grade);
    match mine {
        Some(g) if g < x.grade => format!("{v} It is better than the one {name} has."),
        Some(g) if g > x.grade => format!("{v} The one {name} has is better."),
        _ => v,
    }
}
