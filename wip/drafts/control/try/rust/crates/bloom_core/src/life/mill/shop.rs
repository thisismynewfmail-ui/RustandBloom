//! The Store: everything in it has come through there, and has its number on it.
//!
//! Left arms on the left; it is easier than it sounds. Whoever asks after a part is told which lot it was, and may ask the ledger who that was. Heads look at whoever comes in.
//! A coat has a name in it. What has been cast has the numbers of all who are in it. And on the floor by the counter, with a ticket on, there may stand something that is half a
//! metre each way and says good morning.
//!
//! The player and everybody else buy by the same function ([`Society::store_sells`]).

use super::desk::{what_is_left, Found};
use super::victims::is_flat;
use super::{Bulk, Cargo, Id, It, Load, Offer, Place, Step, Ware};
use crate::droid::{Berth, Lump};
use crate::life::item::{Stack, COPPER_INGOT, IRON_INGOT, IRON_PLATE, OIL, PAPER_SHEET, SCRAP, STEEL_INGOT, VOICE_BOX, WIRE};
use crate::life::owners::Dealt;
use crate::life::person::{Role, PLAYER};
use crate::life::society::Society;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::works::What;

/// Something that stands, hangs or lies there with a ticket on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stall {
    pub what: Goods,
    /// which board it is under: "parts", "heads", "whole", "cubes", "plates", "metal", "clothes", "odds", "made"
    pub board: &'static str,
    pub name: String,
    /// what is written under it
    pub words: String,
    /// its number; nought for what nobody has written down
    pub lot: u32,
    pub coins: f32,
    /// whoever it is, if it is somebody; and whoever it was, if that is known
    pub who: Id,
    pub was: Id,
}
/// Which of them it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goods {
    /// off the pegs: by the number of the limb
    Part(u32),
    /// somebody on the wall, or in the window
    Somebody(Id),
    /// something out of the works, by the number of its ticket
    Ticket(u32),
    /// something that somebody has been made into, or a part of somebody: it stands in the window of Pickup until four, and this is the number on it
    Made(u32),
}
/// The boards, in the order in which one walks past them.
pub const BOARDS: [&str; 9] = ["parts", "heads", "whole", "cubes", "plates", "metal", "clothes", "odds", "made"];

/// So many things of so many kilograms: as it is carried.
fn bars(id: u16, l: &Load, what: &str) -> Vec<Stack> {
    let kg = (l.grams as f32 / 1000.0).round().max(1.0) as u16;
    let text = match l.lots.as_slice() { [] => format!("{what}. No number: there was nobody in it."), v => format!("{what}. Stamped on the end: {}.", v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")) };
    vec![Stack { text: Some(text), ..Stack::new(id, kg.min(64)) }]
}
/// What something from the works is in somebody's bag.
pub fn as_goods(w: &Ware) -> Vec<Stack> {
    match w {
        Ware::Goods(v) => v.clone(),
        Ware::Ingot(l) => bars(match l.of { Bulk::Wire => COPPER_INGOT, _ => STEEL_INGOT }, l, "An ingot"),
        Ware::Weight(l) => bars(IRON_INGOT, l, "A weight, for a clock or for a net"),
        Ware::Blank(l) => bars(IRON_PLATE, l, "A blank: a face with no face on it"),
        Ware::Plate(l) => bars(IRON_PLATE, l, "Plate"),
        Ware::Hook(l) => bars(IRON_PLATE, l, "A hook. The numbers are on the inside of the bend"),
        Ware::Railing(l) => bars(IRON_PLATE, l, "Railings, by the yard: ribs, mostly"),
        Ware::Likeness { lot, name, bust, grams, .. } => vec![Stack { text: Some(format!("{}, in iron{}. Lot {lot}. It is a good likeness.", name, if *bust { ", from the ribs up" } else { "" })), ..Stack::new(STEEL_INGOT, ((*grams / 1000).max(1) as u16).min(64)) }],
        Ware::Reel { lot, name, share, lines, .. } => vec![Stack { text: Some(format!("A reel: {} in the hundred of {name}. Lot {lot}.\n\n{}", (share * 100.0).round(), lines.join("\n"))), ..Stack::new(PAPER_SHEET, 1) }],
        Ware::Voice { lot, name, who } => vec![Stack { text: Some(format!("{name}. Lot {lot}.")), data: *who, ..Stack::new(VOICE_BOX, 1) }],
        // (what has a number on it is handed over at Pickup, and is a thing only from then on)
        Ware::Grafted { .. } | Ware::Made { .. } => vec![],
        Ware::Weighed(l) => vec![Stack::new(match l.of { Bulk::Wire => WIRE, Bulk::Oil => OIL, _ => SCRAP }, (l.grams / 1000).clamp(1, 64) as u16)],
    }
}

impl Society {
    /// What somebody has in their bag who has got that into their hands. (A box says nine things, and whoever it sounds like does say them.)
    pub(super) fn into_the_bag(&self, w: &Ware) -> Vec<Stack> {
        let mut v = as_goods(w);
        if let Ware::Voice { who, .. } = w {
            if self.people.get(*who as usize).is_some_and(|q| q.made()) {
                for s in &mut v { s.text = Some(self.nine_sentences(*who).join("\n")); }
            }
        }
        v
    }
    /// The lot that a limb came off, and who that was: as far as the books go.
    pub(in crate::life) fn whose_limb_it_was(&self, l: Place, x: &Lump) -> (u32, Id) {
        let Some(m) = self.works.mills.at(l) else { return (0, x.limb.first) };
        let lot = m.off.iter().rev().find(|o| o.0 == x.limb.seed).map_or(0, |o| o.1);
        let who = m.lots.iter().rev().find(|t| t.no == lot && lot != 0).map_or(x.limb.first, |t| t.who);
        (lot, who)
    }
    /// Everything that is for sale there today, board by board.
    pub fn in_the_store(&self, l: Place) -> Vec<Stall> {
        let mut v = vec![];
        let given = |i: Id| self.people.get(i as usize).filter(|_| i > PLAYER).map_or(String::new(), |q| q.given.clone());
        for x in self.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|s| s.lump.as_deref()) {
            let (lot, was) = self.whose_limb_it_was(l, x);
            let name = match given(was) { w if w.is_empty() => self.works.mills.at(l).and_then(|m| m.page(lot)).map_or(String::new(), |t| t.name.clone()), w => w };
            let words = match (lot, name) { (0, _) => "No number on it.".to_string(), (n, w) if w.is_empty() => format!("Lot {n}."), (n, w) => format!("Lot {n}: {w}.") };
            v.push(Stall { what: Goods::Part(x.limb.seed), board: "parts", name: x.limb.plain(), words, lot, coins: self.asks_for(l, x), who: 0, was });
        }
        for id in self.on_the_shelves(l) {
            let Some(coins) = self.head_price(l, id) else { continue };
            let q = self.p(id);
            v.push(Stall { what: Goods::Somebody(id), board: "heads", name: q.given.clone(), words: q.droid.as_deref().map_or(String::new(), |d| d.model().name.to_string()), lot: self.lot_of(l, id), coins, who: id, was: 0 });
        }
        for id in self.on_offer(l) {
            let q = self.p(id);
            let Some(d) = q.droid.as_deref().filter(|d| d.torso.is_some()) else { continue };
            v.push(Stall { what: Goods::Somebody(id), board: "whole", name: q.given.clone(), words: format!("{}, {}", d.model().name, what_is_left(d)), lot: self.lot_of(l, id), coins: d.price.unwrap_or(0.0), who: id, was: 0 });
        }
        for o in self.works.mills.at(l).into_iter().flat_map(|m| m.store.iter()) { v.push(self.stall_of(o)); }
        // ---- and by the street, in a great house, what has been made that day and nobody has ordered: until four
        for (_, _, no, coins) in self.in_the_window(l) {
            let Some(w) = self.page(no) else { continue };
            let who = self.soul_of(no).unwrap_or(0);
            v.push(Stall { what: Goods::Made(no), board: "made", name: super::wishes::a(&w.kind), words: w.ware().card.to_string(), lot: w.lot, coins, who, was: if who == 0 { w.of } else { 0 } });
        }
        v.sort_by_key(|s| BOARDS.iter().position(|b| *b == s.board));
        v
    }
    fn lot_of(&self, l: Place, id: Id) -> u32 {
        self.works.mills.at(l).and_then(|m| m.lots.iter().rev().find(|t| t.who == id)).map_or(0, |t| t.no)
    }
    fn stall_of(&self, o: &Offer) -> Stall {
        let (board, name, words, who) = match &o.it {
            It::Soul(id) | It::Pair(id, _) => {
                let q = self.p(*id);
                let d = q.droid.as_deref();
                let flat = d.is_some_and(is_flat);
                (if flat { "cubes" } else if d.is_some_and(|d| d.torso.is_some()) { "whole" } else { "heads" }, q.given.clone(), if q.wakeful() { "There is somebody in it.".to_string() } else { "Quiet.".into() }, *id)
            }
            It::Block(v) => ("cubes", "a cube".to_string(), format!("{} of nobody in particular.", match v.len() { 1 => "One piece".to_string(), n => format!("{n} pieces") }), 0),
            It::Part(x) => ("parts", x.limb.plain(), String::new(), 0),
            It::Load(b) => ("metal", b.of.name().to_string(), format!("{:.0} kilos.", b.grams as f32 / 1000.0), 0),
            It::Ware(w) => match w {
                Ware::Goods(v) => { let s = v.first(); (if s.is_some_and(|s| s.wear.is_some()) { "clothes" } else { "odds" }, s.map_or(String::new(), |s| s.name()), format!("It was in the pockets of lot {}, or on them.", o.lot), 0) }
                Ware::Likeness { name, bust, .. } => ("odds", format!("{name}, in iron"), if *bust { "From the ribs up." } else { "Life size." }.into(), 0),
                Ware::Reel { name, share, .. } => ("odds", "a reel".into(), format!("{:.0} in the hundred of {name}.", share * 100.0), 0),
                Ware::Voice { name, .. } => ("odds", "a voice, in a box".into(), format!("{name}. Nine sentences."), 0),
                Ware::Grafted { who, .. } => ("odds", self.people.get(*who as usize).map_or(String::new(), |q| q.given.clone()), "Potted. It does what it is asked.".into(), *who),
                Ware::Plate(b) | Ware::Railing(b) => ("plates", if matches!(w, Ware::Plate(_)) { "plate" } else { "railings" }.into(), stamped(b), 0),
                Ware::Made { no, .. } => ("made", self.page(*no).map_or(String::new(), |w| super::wishes::a(&w.kind)), self.page(*no).map_or(String::new(), |w| w.ware().card.to_string()), self.soul_of(*no).unwrap_or(0)),
                Ware::Weighed(b) => ("metal", b.of.name().to_string(), format!("{:.0} kilos.", b.grams as f32 / 1000.0), 0),
                Ware::Ingot(b) | Ware::Weight(b) | Ware::Blank(b) | Ware::Hook(b) => ("metal", match w { Ware::Ingot(_) => "an ingot", Ware::Weight(_) => "a weight", Ware::Blank(_) => "a blank", _ => "a hook" }.into(), stamped(b), 0),
            },
            It::Frame | It::Work(_) => ("odds", "a frame".into(), String::new(), 0),
        };
        Stall { what: Goods::Ticket(o.no), board, name, words, lot: o.lot, coins: o.coins, who, was: 0 }
    }
    /// What would be asked for something out of the works.
    pub(super) fn worth_there(&self, it: &It) -> f32 {
        let kilo = |l: &Load, per: f32| (l.grams as f32 / 1000.0 * per).max(1.0);
        match it {
            // (there is somebody in it. That is extra, or it is off: it depends on how one looks at it)
            It::Soul(id) => self.p(*id).droid.as_deref().map_or(4.0, |d| if is_flat(d) { 3.0 + d.mass() * 0.05 + if d.on { 4.0 } else { 0.0 } } else { d.worth() * 0.5 }),
            It::Pair(a, b) => self.worth_there(&It::Soul(*a)) + 0.5 * self.worth_there(&It::Soul(*b)),
            It::Part(x) => x.worth() * 0.8,
            It::Block(v) => 2.0 + v.iter().map(|x| x.mass()).sum::<f32>() * 0.05,
            It::Load(l) => kilo(l, 0.4),
            It::Ware(w) => match w {
                Ware::Goods(v) => v.iter().map(|s| s.value() * s.n as f32).sum::<f32>() * 0.4,
                Ware::Ingot(l) => kilo(l, 1.6),
                Ware::Weight(l) | Ware::Hook(l) | Ware::Blank(l) => kilo(l, 1.2),
                Ware::Plate(l) | Ware::Railing(l) => kilo(l, 0.9),
                Ware::Likeness { bust, .. } => if *bust { 28.0 } else { 60.0 },
                Ware::Reel { share, .. } => 6.0 + 20.0 * share,
                Ware::Voice { .. } => 14.0,
                Ware::Grafted { who, .. } => self.p(*who).droid.as_deref().map_or(10.0, |d| d.worth() * 0.7 + 12.0),
                Ware::Made { no, .. } => self.page(*no).map_or(9.0, |w| self.fee_for(w.ware().id, w.grade) * super::pickup::WINDOW),
                Ware::Weighed(l) => kilo(l, 0.4),
            },
            It::Frame | It::Work(_) => 9.0,
        }.max(1.0).round()
    }

    /// Something has come up in the hoist. It goes where such things go there: a part on a peg, a head on the wall, somebody whole into the window; and whatever else there is has a
    /// ticket written for it.
    pub(in crate::life) fn into_the_store(&mut self, l: Place, c: Cargo) {
        let lot = c.docket.lot;
        let now = self.clock.t;
        match c.it {
            It::Part(x) => {
                if let Some(m) = self.works.mills.at_mut(l) {
                    for q in x.all() { if lot != 0 && !m.off.iter().any(|o| o.0 == q.seed) { m.off.push((q.seed, lot)); } }
                    let n = m.off.len().saturating_sub(900);
                    m.off.drain(..n);
                }
                self.kept_or_not(l, x);
            }
            It::Soul(id) if c.docket.what != What::Cube => {
                if self.p(id).droid.as_deref().is_some_and(|d| d.torso.is_none()) { self.onto_a_shelf(id, l); } else {
                    let price = self.p(id).droid.as_deref().map_or(20.0, |d| d.worth() * 0.8);
                    if let Some(d) = self.p_mut(id).droid.as_deref_mut() { d.berth = Berth::Free; }
                    self.into_the_window(l, id, price);
                }
            }
            It::Frame => {}
            It::Ware(Ware::Goods(v)) => {
                // (each thing by itself: nobody buys a pocket)
                for s in v { let it = It::Ware(Ware::Goods(vec![s])); self.puts_a_ticket_on(l, it, lot, now); }
            }
            it => self.puts_a_ticket_on(l, it, lot, now),
        }
    }
    fn puts_a_ticket_on(&mut self, l: Place, it: It, lot: u32, now: f64) {
        let coins = self.worth_there(&it);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let no = m.store.iter().map(|o| o.no).max().unwrap_or(0) + 1;
        m.store.push(Offer { no, it, lot, coins, since: now });
        // (there is only so much room. What has lain there longest, and is nobody, goes down again as metal)
        // (and what has a number on it was somebody, or has somebody in it: that is not melted, and is not counted)
        let numbered = |o: &Offer| matches!(&o.it, It::Ware(Ware::Goods(v)) if v.iter().any(|s| s.no() != 0));
        while m.store.iter().filter(|o| !numbered(o)).count() > 90 {
            let Some(k) = m.store.iter().position(|o| !matches!(o.it, It::Soul(_) | It::Pair(..) | It::Ware(Ware::Grafted { .. })) && !numbered(o)) else { break };
            let o = m.store.remove(k);
            let g = match &o.it { It::Load(l) => l.grams, It::Block(v) => (v.iter().map(|x| x.mass()).sum::<f32>() * 1000.0) as u32, _ => 1000 };
            m.tank[Bulk::Metal as usize] += g as u64;
        }
    }

    /// Somebody has it, for what is on the ticket. What was in the till is in the till, and what was on the peg is in the bag; and whoever it is goes along, or is carried.
    pub(in crate::life) fn store_sells(&mut self, l: Place, by: Id, what: Goods) -> Result<Dealt, String> {
        if by > PLAYER && !self.p(by).adult(&self.clock) { return Err("Not under eighteen.".into()); }
        let Some(s) = self.in_the_store(l).into_iter().find(|s| s.what == what) else { return Err("Somebody else has had it.".into()) };
        if self.p(by).coins < s.coins { return Err(format!("They want \u{a4}{:.2} for it, and you have not got that.", s.coins)); }
        let dealt = |s: &Stall| Dealt { what: s.name.clone(), bill: s.coins, ..Dealt::default() };
        match what {
            Goods::Part(seed) => {
                let Some(x) = self.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|q| q.lump.as_deref().copied()).find(|x| x.limb.seed == seed) else { return Err("Somebody else has had it.".into()) };
                if self.p_mut(by).bag.add(Stack::part(x)).is_some() { return Err("There is no room left in the bag.".into()); }
                self.out_of_stock(l, &x);
            }
            Goods::Somebody(id) => {
                if !self.bought(id, by, l, s.coins) { return Err("Somebody else has had it.".into()); }
                self.is_sold_on(l, id, by, s.coins);
                return Ok(Dealt { head: id, ..dealt(&s) });
            }
            // (the arm fetches it: it is theirs when it lies on the counter)
            Goods::Made(no) => { let bill = self.buys_out_of_the_window(l, by, no)?; return Ok(Dealt { bill, ..dealt(&s) }); }
            Goods::Ticket(no) => {
                let Some(m) = self.works.mills.at_mut(l) else { return Err("Somebody else has had it.".into()) };
                let Some(k) = m.store.iter().position(|o| o.no == no) else { return Err("Somebody else has had it.".into()) };
                match m.store[k].it.clone() {
                    it @ (It::Soul(id) | It::Pair(id, _)) => {
                        m.store.remove(k);
                        if let Some(d) = self.p_mut(id).droid.as_deref_mut() { d.firm = Some(l); }
                        if !self.bought(id, by, l, s.coins) { return Err("Somebody else has had it.".into()); }
                        self.is_sold_on(l, id, by, s.coins);
                        // (two in one block: whoever has the one has the other)
                        if let It::Pair(_, o) = it { self.give_android(o, by); self.is_sold_on(l, o, by, 0.0); }
                        return Ok(Dealt { head: id, ..dealt(&s) });
                    }
                    It::Ware(w) => {
                        let v = self.into_the_bag(&w);
                        if v.is_empty() { return Err("That has to be fetched with a cart.".into()); }
                        let had = self.p(by).bag.clone();
                        for g in v { if self.p_mut(by).bag.add(g).is_some() { self.p_mut(by).bag = had; return Err("There is no room left in the bag.".into()); } }
                        if let Some(m) = self.works.mills.at_mut(l) { m.store.remove(k); }
                    }
                    It::Load(b) => {
                        let id = match b.of { Bulk::Wire => WIRE, Bulk::Oil => OIL, _ => SCRAP };
                        if self.p_mut(by).bag.add(Stack::new(id, (b.grams / 1000).clamp(1, 64) as u16)).is_some() { return Err("There is no room left in the bag.".into()); }
                        if let Some(m) = self.works.mills.at_mut(l) { m.store.remove(k); }
                    }
                    It::Block(v) => {
                        let kg = (v.iter().map(|x| x.mass()).sum::<f32>()).round().clamp(1.0, 64.0) as u16;
                        if self.p_mut(by).bag.add(Stack { text: Some("Half a metre each way. There is nobody in it.".into()), ..Stack::new(SCRAP, kg) }).is_some() { return Err("There is no room left in the bag.".into()); }
                        if let Some(m) = self.works.mills.at_mut(l) { m.store.remove(k); }
                    }
                    It::Part(x) => {
                        if self.p_mut(by).bag.add(Stack::part(x)).is_some() { return Err("There is no room left in the bag.".into()); }
                        if let Some(m) = self.works.mills.at_mut(l) { m.store.remove(k); }
                    }
                    It::Frame | It::Work(_) => return Err("That belongs to the house.".into()),
                }
            }
        }
        self.p_mut(by).coins -= s.coins;
        self.into_the_till(l, s.coins);
        Ok(dealt(&s))
    }
    /// It is written down who has them now; and what they have been through goes with them.
    fn is_sold_on(&mut self, l: Place, id: Id, by: Id, coins: f32) {
        let now = self.clock.t;
        self.is_marked(l, id, by);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.lots.iter_mut().rev().find(|t| t.who == id)) { t.steps.push((now, Step::Sold(by, coins))); }
    }

    /// A day in the Store, for those who are not in sight: a coat for somebody who has none, a hundredweight for whoever is building something, somebody's face in iron for the
    /// corner of a garden. All of them are grown, and all of them pay.
    pub(in crate::life) fn a_day_in_the_store(&mut self, l: Place) {
        let day = (self.clock.t / DAY).floor() as i64;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, day, 0x5702]));
        let n = self.works.mills.at(l).map_or(0, |m| m.store.len());
        if n == 0 || !self.lots.get(&l).is_some_and(|f| !f.staff.is_empty()) { return; }
        let folk: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && !self.live.contains(i) && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock && q.coins > 12.0 }).collect();
        if folk.is_empty() { return; }
        for _ in 0..r.below(3) {
            let who = folk[r.below(folk.len())];
            let v: Vec<Stall> = self.in_the_store(l).into_iter().filter(|s| matches!(s.what, Goods::Ticket(_)) && s.who == 0 && s.coins < (self.p(who).coins - 8.0) * 0.4).collect();
            if v.is_empty() { continue; }
            let want = |s: &Stall| match s.board { "clothes" => if self.p(who).class() <= 1 { 3.0 } else { 0.4 }, "metal" | "plates" => 1.0, "odds" => 0.6, _ => 0.1 };
            let k = r.weighted(&v.iter().map(want).collect::<Vec<_>>());
            let _ = self.store_sells(l, who, v[k].what);
        }
    }
    /// The slip that is put into the hand of whoever asks after somebody.
    pub fn as_a_slip(&self, f: &Found) -> String {
        format!("Lot {}. {}. {}.{}", f.lot, f.name, crate::life::handle::capital(&f.state), f.costs.map_or(String::new(), |c| format!(" \u{a4}{c:.0}.")))
    }
}
fn stamped(l: &Load) -> String {
    let kg = l.grams as f32 / 1000.0;
    if l.lots.is_empty() { format!("{kg:.0} kilos. No number.") } else { format!("{kg:.0} kilos. Lots {}.", l.lots.iter().take(6).map(|n| n.to_string()).collect::<Vec<_>>().join(", ")) }
}
