//! Parts, and what is asked for them.
//!
//! Anything fits anything, and nothing comes off without its being the worse for it (`Droid::take`, `Droid::fit`). Whoever does it,
//! at whatever bench, comes through here: whose it is and whether it lets one, the bag it goes into, what a works asks for
//! mending it, what a yard gives for it, and what stands in the showroom with a ticket on it.

use super::item::Stack;
use super::made::Draft;
use super::person::{Id, Role};
use super::stage::Stage;
use crate::droid::{book, Change, Class, Limb, Lump, Past, Seat};
use glam::Vec3;

type Place = (u16, u16);

/// A part a machine at a works can get at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// in the bag, in such a place
    Slot(usize),
    /// on somebody
    Fitted(Id, Seat),
}
#[derive(Clone, Debug)]
pub struct OnBench {
    pub which: Which,
    pub limb: Limb,
    /// "in the bag", or on whom
    pub whose: String,
}
/// What something costs, in coins and in hours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bill {
    pub coins: f32,
    pub hours: f32,
}
/// What one can go home with from a showroom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// one that stands there with a ticket on it
    Standing(Id),
    /// one that has to be made
    Order { class: Class, model: u8, coat: u8 },
}
#[derive(Clone, Debug)]
pub struct Offered {
    pub what: Wanted,
    pub name: String,
    /// what the brochure says
    pub words: String,
    pub price: f32,
    /// what its parts are worth, head first, in the order of `Seat::ALL`; none, where there is none
    pub grades: [Option<u8>; 6],
}
/// What there is in the heaps and on the shelves.
#[derive(Clone, Debug, Default)]
pub struct Yard {
    pub parts: Vec<(Lump, f32)>,
    pub heads: Vec<(Id, f32)>,
    /// what is given for a part, against what it is worth
    pub pays: f32,
}

impl Stage {
    /// Is it theirs to touch? Whoever has the papers may do as they like; one that is nobody's, or is off, does not say no.
    pub fn may_touch(&self, by: Id, id: Id) -> Result<(), String> {
        let p = self.soc.p(id);
        let Some(d) = p.droid.as_ref().filter(|_| p.alive()) else { return Err("There is nothing about them that comes off.".into()) };
        if by == id || d.owner == by || !d.on || !d.owned() || p.follows == by {
            return Ok(());
        }
        Err(if d.owner != 0 { format!("{} belongs to {}.", p.given, self.soc.p(d.owner).name()) } else { format!("{} belongs to the house.", p.given) })
    }
    fn it_remembers(&mut self, id: Id, by: Id, what: Change, seat: Seat, limb: Limb) {
        let when = self.soc.clock.t;
        if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() {
            d.remember(Past { when, what, seat: Some(seat), limb: Some(limb), by });
        }
        self.refit(id);
    }

    /// A part goes on, out of somebody's bag.
    pub fn fit_part(&mut self, by: Id, id: Id, at: Seat, slot: usize) -> Result<(), String> {
        self.may_touch(by, id)?;
        let Some(l) = self.soc.p(by).bag.slots.get(slot).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_deref().copied()) else { return Err("That is not a part of anybody.".into()) };
        let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() else { return Err("It would not hold.".into()) };
        d.fit(l, at).map_err(|w| w.text().to_string())?;
        self.soc.p_mut(by).bag.slots[slot] = None;
        self.it_remembers(id, by, Change::Fitted, at, l.limb);
        Ok(())
    }
    /// A part comes off, into somebody's bag: that place in it, or wherever there is one.
    pub fn strip_part(&mut self, by: Id, id: Id, at: Seat, slot: Option<usize>) -> Result<(), String> {
        self.may_touch(by, id)?;
        let bag = &self.soc.p(by).bag;
        let Some(i) = slot.filter(|i| bag.slots.get(*i).is_some_and(|s| s.is_none())).or_else(|| bag.slots.iter().position(|s| s.is_none())) else { return Err("There is no room left in the bag.".into()) };
        let Some(l) = self.soc.p_mut(id).droid.as_deref_mut().and_then(|d| d.take(at)) else { return Err("There is nothing there.".into()) };
        self.soc.p_mut(by).bag.slots[i] = Some(Stack::part(l));
        self.it_remembers(id, by, Change::Lost, at, l.limb);
        Ok(())
    }
    /// Across from one shoulder to the other; and if there is something there, the two change places.
    pub fn shift_part(&mut self, by: Id, id: Id, from: Seat, to: Seat) -> Result<(), String> {
        self.may_touch(by, id)?;
        if from == to || !from.goes(to) {
            return Err("It does not go there.".into());
        }
        let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() else { return Err("It would not hold.".into()) };
        let Some(a) = d.take(from) else { return Err("There is nothing there.".into()) };
        let b = d.take(to);
        let mut over: Vec<Lump> = vec![];
        for (l, s) in [(Some(a), to), (b, from)] {
            if let Some(l) = l {
                if d.fit(l, s).is_err() {
                    over.push(l);
                }
            }
        }
        // (whatever has given out in the course of it is on the ground)
        let at = Vec3::from(self.soc.whereabouts(id)) + Vec3::Y * 0.8;
        for l in over {
            self.drop_at(Stack::part(l), at, Vec3::ZERO);
        }
        self.it_remembers(id, by, Change::Fitted, to, a.limb);
        Ok(())
    }
    /// The switch at the back of the neck.
    pub fn throw_switch(&mut self, by: Id, id: Id, on: bool) -> Result<(), String> {
        self.may_touch(by, id)?;
        self.soc.switch_android(id, on, by);
        self.refit(id);
        Ok(())
    }

    /// Everything a machine at a works finds when somebody steps up to it: in their bag, and on whoever is with them.
    pub fn bench_parts(&self, by: Id, _l: Place) -> Vec<OnBench> {
        let mut v: Vec<OnBench> = self.soc.p(by).bag.slots.iter().enumerate().filter_map(|(i, s)| Some(OnBench { which: Which::Slot(i), limb: s.as_ref()?.lump.as_ref()?.limb, whose: "in the bag".into() })).filter(|o| o.limb.soul == 0).collect();
        let near = Vec3::from(self.soc.whereabouts(by));
        for a in self.live.iter().flatten().filter(|a| (a.pos - near).length() < 9.0) {
            let p = self.soc.p(a.id);
            let Some(d) = p.droid.as_ref().filter(|d| d.owner == by || p.follows == by || a.id == by || d.berth.bearer() == Some(by)) else { continue };
            v.extend(d.all().map(|(s, l)| OnBench { which: Which::Fitted(a.id, s), limb: *l, whose: p.given.clone() }));
        }
        v
    }
    /// The part itself, wherever it is.
    fn the_part(&mut self, by: Id, w: Which) -> Option<&mut Limb> {
        match w {
            Which::Slot(i) => self.soc.p_mut(by).bag.slots.get_mut(i)?.as_mut()?.lump.as_mut().map(|l| &mut l.limb),
            Which::Fitted(id, s) => self.soc.p_mut(id).droid.as_deref_mut()?.limb_mut(s),
        }
    }
    fn after_the_bench(&mut self, by: Id, w: Which) {
        match w {
            Which::Slot(i) => if let Some(s) = self.soc.p_mut(by).bag.slots.get_mut(i).and_then(|s| s.as_mut()) {
                s.q = 6 - s.lump.as_ref().map_or(5, |l| l.limb.grade).clamp(1, 5);
            },
            Which::Fitted(id, _) => self.refit(id),
        }
    }
    /// It is made as good as that, for what that costs.
    pub fn mend_part(&mut self, by: Id, _l: Place, what: Which, to: u8) -> Result<Bill, String> {
        let Some(l) = self.the_part(by, what) else { return Err("It is not there any more.".into()) };
        let (coins, hours) = l.mending(to);
        if coins <= 0.0 {
            return Err("There is nothing the matter with it.".into());
        }
        if self.soc.p(by).coins < coins {
            return Err(format!("It would be \u{a4}{coins:.2}, and you have not got that."));
        }
        self.soc.p_mut(by).coins -= coins;
        if let Some(l) = self.the_part(by, what) {
            l.mend(to);
        }
        self.after_the_bench(by, what);
        Ok(Bill { coins, hours })
    }
    /// Another colour: `coat` is a place in `book::SPRAYS`, counted from one; nought takes it off again.
    pub fn respray(&mut self, by: Id, _l: Place, what: Which, coat: u8) -> Result<Bill, String> {
        let bill = Bill { coins: 6.0, hours: 0.5 };
        if self.soc.p(by).coins < bill.coins {
            return Err(format!("It would be \u{a4}{:.2}, and you have not got that.", bill.coins));
        }
        let Some(l) = self.the_part(by, what) else { return Err("It is not there any more.".into()) };
        l.coat = coat.min(book::SPRAYS.len() as u8);
        self.soc.p_mut(by).coins -= bill.coins;
        self.after_the_bench(by, what);
        Ok(bill)
    }

    /// Whoever stands there with a ticket on, and what can be made to order.
    pub fn for_sale(&self, l: Place) -> Vec<Offered> {
        let mut v = vec![];
        for id in self.soc.present(l) {
            let p = self.soc.p(id);
            let Some((d, price)) = p.droid.as_ref().and_then(|d| Some((d, d.price?))) else { continue };
            v.push(Offered { what: Wanted::Standing(id), name: p.name(), words: d.model().blurb.into(), price, grades: Seat::ALL.map(|s| d.limb(s).map(|l| l.grade)) });
        }
        for c in Class::ALL {
            for (i, m) in book::models(c).iter().enumerate() {
                v.push(Offered { what: Wanted::Order { class: c, model: i as u8, coat: 0 }, name: m.name.into(), words: m.blurb.into(), price: m.price, grades: [Some(5); 6] });
            }
        }
        v
    }
    pub fn buy_droid(&mut self, by: Id, l: Place, what: Wanted) -> Result<Id, String> {
        let price = match what { Wanted::Standing(id) => self.soc.p(id).droid.as_ref().and_then(|d| d.price), Wanted::Order { class, model, .. } => Some(book::model(class, model).price) };
        let Some(price) = price else { return Err("It has been sold.".into()) };
        if self.soc.p(by).coins < price {
            return Err(format!("It is \u{a4}{price:.2}, and you have not got that."));
        }
        match what {
            Wanted::Standing(id) => {
                if !self.soc.sell_android(id, by, price) {
                    return Err("They would not let it go.".into());
                }
                self.refit(id);
                Ok(id)
            }
            Wanted::Order { class, model, coat } => {
                let at = self.soc.whereabouts(by);
                let culture = self.soc.p(by).culture;
                let id = self.soc.make_android(&Draft { model: Some(model), ..Draft::new(class, Role::Servant, l.0, culture) }, at);
                if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() {
                    for s in Seat::ALL {
                        if let Some(l) = d.limb_mut(s) {
                            l.coat = coat;
                        }
                    }
                }
                self.soc.p_mut(by).coins -= price;
                self.soc.give_android(id, by);
                Ok(id)
            }
        }
    }

    /// What a yard gives for a part, and it is gone.
    pub fn scrap_part(&mut self, by: Id, l: Place, slot: usize) -> Result<f32, String> {
        let pays = self.yard_of(l).pays;
        let bag = &mut self.soc.p_mut(by).bag;
        let Some(v) = bag.slots.get(slot).and_then(|s| s.as_ref()).filter(|s| !s.locked()).and_then(|s| s.lump.as_ref()).map(|l| l.worth() * pays) else { return Err("They do not take that.".into()) };
        bag.slots[slot] = None;
        self.soc.p_mut(by).coins += v;
        Ok(v)
    }
    /// And for the whole of somebody. That is the end of them.
    pub fn scrap_droid(&mut self, by: Id, l: Place, id: Id) -> Result<f32, String> {
        self.may_touch(by, id)?;
        let v = self.soc.p(id).droid.as_ref().map_or(0.0, |d| d.worth()) * self.yard_of(l).pays;
        self.soc.scrap_android(id, by);
        self.soc.p_mut(by).coins += v;
        Ok(v)
    }
    /// What there is to be had at a yard.
    pub fn yard_of(&self, l: Place) -> Yard {
        let parts = self.soc.lots.get(&l).map(|f| f.stock.iter().filter_map(|s| s.lump.as_deref().copied()).map(|x| (x, x.worth() * 0.8)).collect()).unwrap_or_default();
        let heads = self.soc.present(l).filter_map(|id| { let d = self.soc.p(id).droid.as_ref()?; d.price.map(|p| (id, p)) }).collect();
        Yard { parts, heads, pays: 0.35 }
    }
    /// One of its parts, for what is asked for it.
    pub fn take_from_yard(&mut self, by: Id, l: Place, i: usize) -> Result<(), String> {
        let Some((x, price)) = self.yard_of(l).parts.get(i).copied() else { return Err("Somebody else has had it.".into()) };
        if self.soc.p(by).coins < price {
            return Err(format!("They want \u{a4}{price:.2} for it, and you have not got that."));
        }
        if self.soc.p_mut(by).bag.add(Stack::part(x)).is_some() {
            return Err("There is no room left in the bag.".into());
        }
        if let Some(f) = self.soc.lots.get_mut(&l) {
            if let Some(s) = f.stock.slots.iter_mut().find(|s| s.as_ref().and_then(|s| s.lump.as_deref()).is_some_and(|y| *y == x)) {
                *s = None;
            }
        }
        self.soc.p_mut(by).coins -= price;
        Ok(())
    }
}
