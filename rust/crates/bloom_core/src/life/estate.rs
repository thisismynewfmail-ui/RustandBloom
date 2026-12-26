//! What can be owned: houses, shops, and a share in what somebody else makes.

use super::folk;
use super::person::*;
use super::society::Society;
use super::trade::civic;
use crate::civ::arch::{ARCHES, Cat};
use crate::civ::town::SpotKind;

pub type Place = (u16, u16);

impl Society {
    /// What a business would fetch: the till, the shelves, and what it has been earning.
    pub fn firm_value(&self, l: Place) -> f32 {
        let Some(f) = self.lots.get(&l) else { return 0.0 };
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier as f32;
        30.0 + 22.0 * tier + f.coins * 0.8 + f.stock.worth() * 0.4 + f.earn.max(0.0) * 14.0
    }

    /// Homes in a town that nobody lives in, and what they cost.
    pub fn homes_for_sale(&self, town: u16) -> Vec<(u16, f32)> {
        let t = &self.land.towns[town as usize];
        let mut lived = rustc_hash::FxHashSet::default();
        for id in &self.towns[town as usize].folk {
            if let Some(h) = self.p(*id).home {
                lived.insert(h.lot);
            }
        }
        let mut v: Vec<(u16, f32)> = t
            .lots
            .iter()
            .enumerate()
            .filter(|(i, l)| self.land.stands((town, *i as u16)) && ARCHES[l.order.arch as usize].cat == Cat::Home && l.beds() > 0 && !lived.contains(&(*i as u16)) && self.lots.get(&(town, *i as u16)).is_none_or(|f| f.owner == 0))
            .map(|(i, l)| (i as u16, self.home_price(l.order.tier, l.stand.w * l.stand.d)))
            .collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        v
    }
    fn home_price(&self, tier: u8, ground: i32) -> f32 {
        (24.0 + ground as f32 * 0.35 * (1.0 + tier as f32 * 0.8)).round()
    }

    /// Buy an empty home and move in, with whoever one is married to.
    pub fn buy_home(&mut self, who: Id, l: Place) -> Result<f32, String> {
        let price = self.homes_for_sale(l.0).iter().find(|h| h.0 == l.1).map(|h| h.1).ok_or("Somebody lives there.")?;
        if self.p(who).coins < price {
            return Err(format!("It costs {price:.0} coins."));
        }
        let beds: Vec<u16> = self.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().enumerate().filter(|(_, s)| matches!(s.what, SpotKind::Bed(_))).map(|(i, _)| i as u16).collect();
        self.p_mut(who).coins -= price;
        self.towns[l.0 as usize].treasury += price;
        let name = format!("{}'s house", self.p(who).given);
        let f = self.lots.entry(l).or_default();
        f.owner = who;
        f.name = name;
        let mut family = vec![who];
        family.extend(Some(self.p(who).partner).filter(|p| *p != 0));
        family.extend(self.p(who).children.iter().copied().filter(|c| { let q = self.p(*c); q.alive() && !q.adult(&self.clock) }));
        for (i, id) in family.into_iter().enumerate() {
            if self.p(id).town == l.0 || id == PLAYER {
                self.p_mut(id).home = Some(Post { town: l.0, lot: l.1, spot: beds[i % beds.len().max(1)] });
            }
        }
        Ok(price)
    }

    /// Buy somebody out of their business altogether.
    pub fn buy_firm(&mut self, who: Id, l: Place) -> Result<f32, String> {
        let owner = self.lots.get(&l).map_or(0, |f| f.owner);
        if self.lots.get(&l).is_some_and(|f| civic(f.trade)) {
            return Err("That belongs to the town.".into());
        }
        if owner == who {
            return Err("It is already yours.".into());
        }
        let like = if owner == 0 { 1.0 } else { self.p(owner).tie(who).map_or(0.0, |t| t.like) };
        let need = if owner == 0 { 1.0 } else { (1.0 - self.p(owner).coins / 120.0).clamp(0.0, 1.0) };
        if like + need * 0.6 < 0.15 {
            return Err(format!("{} would not sell it to you.", self.p(owner).given));
        }
        let price = (self.firm_value(l) * (1.7 - like * 0.3 - need * 0.2)).round();
        if self.p(who).coins < price {
            return Err(format!("They want {price:.0} coins."));
        }
        self.p_mut(who).coins -= price;
        if owner != 0 {
            self.p_mut(owner).coins += price;
        }
        let f = self.lots.entry(l).or_default();
        f.owner = who;
        // the old keeper stays on, for a wage
        if owner != 0 && !f.staff.contains(&owner) {
            f.staff.push(owner);
        }
        Ok(price)
    }

    /// Put money into a business for a part of what it makes.
    pub fn invest(&mut self, who: Id, l: Place, coins: f32) -> Result<f32, String> {
        if coins < 1.0 || self.p(who).coins < coins {
            return Err("You have not got that much.".into());
        }
        if self.lots.get(&l).is_some_and(|f| civic(f.trade)) {
            return Err("That belongs to the town.".into());
        }
        let value = self.firm_value(l);
        let sold: f32 = self.lots.get(&l).map_or(0.0, |f| f.shares.iter().map(|s| s.1).sum());
        let part = coins / (value + coins);
        if sold + part > 0.60 {
            return Err("They will not part with any more of it.".into());
        }
        let Some(f) = self.lots.get_mut(&l) else { return Err("There is nothing there to put money into.".into()) };
        f.coins += coins;
        match f.shares.iter_mut().find(|s| s.0 == who) {
            Some(s) => s.1 += part,
            None => f.shares.push((who, part)),
        }
        self.p_mut(who).coins -= coins;
        Ok(part)
    }
    /// Take one's money out again, for better or worse.
    pub fn divest(&mut self, who: Id, l: Place) -> f32 {
        let value = self.firm_value(l);
        let Some(f) = self.lots.get_mut(&l) else { return 0.0 };
        let Some(i) = f.shares.iter().position(|s| s.0 == who) else { return 0.0 };
        let part = f.shares[i].1;
        let n = (part * value).min(f.coins * 0.85);
        f.coins -= n;
        // what the till cannot pay now is still owed
        let left = part - n / value.max(1.0);
        if left > 0.004 { f.shares[i].1 = left } else { f.shares.remove(i); }
        self.p_mut(who).coins += n;
        n
    }

    /// Midnight: every business shares out what the day made.
    pub(super) fn share_out(&mut self) {
        let mut pay: Vec<(Id, f32)> = vec![];
        for f in self.lots.values_mut() {
            let made = f.took - f.paid;
            f.earn += (made - f.earn) * 0.2;
            if made > 0.0 {
                for (who, part) in &f.shares {
                    let n = (made * part).min(f.coins * 0.5);
                    f.coins -= n;
                    pay.push((*who, n));
                }
                // an owner who does not stand behind the counter still draws from the till
                if f.owner == PLAYER && f.coins > 40.0 {
                    let n = (f.coins - 40.0) * 0.5;
                    f.coins -= n;
                    pay.push((PLAYER, n));
                }
            }
            f.took = 0.0;
            f.paid = 0.0;
            f.coins = f.coins.max(4.0);
        }
        for (who, n) in pay {
            if self.p(who).alive() {
                self.p_mut(who).coins += n;
            }
        }
    }

    /// Land is held of somebody. Whoever settles or trades is expected to be grateful.
    pub(super) fn levy(&mut self) {
        let me = self.p(PLAYER);
        if !me.alive() {
            return;
        }
        let held = self.holdings(PLAYER);
        let Some(town) = me.home.map(|h| h.town).or(held.first().map(|h| h.0 .0)) else { return };
        let day = (self.clock.t / crate::time::DAY) as i64;
        let c = self.land.history.places[town as usize].culture;
        let lord = self.land.history.ruler(c).to_string();
        if self.owed > 0.0 && self.clock.t - self.owed_t > 5.0 * crate::time::DAY {
            // patience is not among the virtues of the great
            let more = self.owed * 0.25;
            self.owed += more;
            self.owed_t = self.clock.t;
            // the lord's word is as good as a witness
            let (now, at) = (self.clock.t, self.p(PLAYER).at);
            self.towns[town as usize].book.push(super::law::Charge { who: PLAYER, act: Deed::Refused, to: 0, when: now, at, by: 0, filed: now, price: more + 6.0, done: false });
            self.reprice(PLAYER);
            self.notable.push(super::society::News { t: self.clock.t, town, act: Deed::Refused, by: 0, to: PLAYER, text: format!("{lord} has not been paid, and has said so to the watch") });
        } else if day % 7 == 3 {
            let worth: f32 = held.iter().map(|h| self.firm_value(h.0) * if h.1 { 1.0 } else { h.2 }).sum();
            let due = (3.0 + self.p(PLAYER).coins * 0.05 + worth * 0.02).round();
            if self.owed <= 0.0 {
                self.owed_t = self.clock.t;
            }
            self.owed += due;
            self.notable.push(super::society::News { t: self.clock.t, town, act: Deed::Paid, by: 0, to: PLAYER, text: format!("{lord} asks a tithe of {due:.0} coins of you, for the land you live by") });
        }
    }
    /// Pay what is owed, to anyone who may take it.
    pub fn tithe(&mut self, to: Id) -> Option<f32> {
        let n = self.owed;
        if n <= 0.0 || self.p(PLAYER).coins < n {
            return None;
        }
        self.p_mut(PLAYER).coins -= n;
        let town = self.p(to).town as usize;
        self.towns[town].treasury += n;
        self.owed = 0.0;
        Some(n)
    }

    /// Let the player take up a living person's life: their name, their debts, their
    /// marriage. The old self keeps its grave under a new number.
    pub fn inhabit(&mut self, id: Id) {
        if id <= PLAYER || id as usize >= self.people.len() {
            return;
        }
        self.drop_errand(id);
        let ghost = self.people.len() as Id;
        let re = |x: &mut Id| if *x == PLAYER { *x = ghost } else if *x == id { *x = PLAYER };
        for p in &mut self.people {
            for x in [&mut p.id, &mut p.mother, &mut p.father, &mut p.partner, &mut p.follows] {
                re(x);
            }
            p.children.iter_mut().for_each(re);
            p.ties.iter_mut().for_each(|t| re(&mut t.who));
            p.memory.iter_mut().for_each(|m| { re(&mut m.by); re(&mut m.to); re(&mut m.from) });
            for h in &mut p.haunts {
                re(&mut h.from);
                if let super::recall::About::Soul(i) = &mut h.what {
                    re(i);
                }
            }
            if let Some(w) = &mut p.word {
                [&mut w.m.by, &mut w.m.to, &mut w.m.from].into_iter().for_each(re);
            }
            if let Some(q) = &mut p.plight {
                re(&mut q.by);
            }
            // what they said, they said to somebody who is dead
            p.words.clear();
            if let Some(e) = &mut p.expecting {
                re(&mut e.1);
            }
        }
        for f in self.lots.values_mut() {
            re(&mut f.owner);
            f.staff.iter_mut().for_each(re);
            f.benches.iter_mut().for_each(|b| re(&mut b.1));
            f.shares.iter_mut().for_each(|b| re(&mut b.0));
        }
        for t in &mut self.towns {
            t.folk.retain(|x| *x != id);
            for c in &mut t.book {
                re(&mut c.who);
                re(&mut c.to);
                re(&mut c.by);
            }
        }
        let new = self.people[id as usize].clone();
        let old = std::mem::replace(&mut self.people[PLAYER as usize], new);
        self.people.push(old);
        self.grow();
        // the vacated number belongs to nobody
        let gone = &mut self.people[id as usize];
        gone.id = id;
        gone.died = Some(0.0);
        gone.ties.clear();
        gone.memory.clear();
        gone.children.clear();
        (gone.partner, gone.mother, gone.father, gone.home, gone.post) = (0, 0, 0, None, None);
        self.owed = 0.0;
    }

    /// Everything a person has a hand in: place, whether owned outright, share.
    pub fn holdings(&self, who: Id) -> Vec<(Place, bool, f32)> {
        let mut v: Vec<_> = self.lots.iter().filter(|(_, f)| f.owner == who || f.shares.iter().any(|s| s.0 == who)).map(|(l, f)| (*l, f.owner == who, f.shares.iter().find(|s| s.0 == who).map_or(0.0, |s| s.1))).collect();
        v.sort_by_key(|x| x.0);
        v
    }
    /// The businesses of a town, busiest first. (The watch house is not a business.)
    pub fn firms(&self, town: u16) -> Vec<Place> {
        let mut v: Vec<Place> = self.lots.iter().filter(|(l, f)| l.0 == town && !civic(f.trade) && (folk::sells(f.trade) || !f.staff.is_empty() && !f.benches.is_empty())).map(|(l, _)| *l).collect();
        v.sort_by(|a, b| self.lots[b].earn.total_cmp(&self.lots[a].earn).then(a.cmp(b)));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    #[test]
    fn money_makes_money() {
        let mut s = world(5);
        s.people[1].died = None;
        s.people[1].coins = 5000.0;
        let town = s.land.history.capital(1).expect("a capital").id;
        let homes = s.homes_for_sale(town);
        assert!(!homes.is_empty(), "nowhere to live in a capital");
        let paid = s.buy_home(PLAYER, (town, homes[0].0)).expect("an empty house can be bought");
        assert!(paid > 10.0 && s.p(PLAYER).home.is_some_and(|h| h.lot == homes[0].0));
        assert!(!s.homes_for_sale(town).iter().any(|h| h.0 == homes[0].0));
        let firms = s.firms(town);
        assert!(firms.len() > 10);
        for l in firms.iter().take(10) {
            assert!(s.invest(PLAYER, *l, 100.0).is_ok());
        }
        let before = s.p(PLAYER).coins;
        let to = s.clock.t + 3.2 * 1440.0;
        s.advance(to);
        let after = s.p(PLAYER).coins;
        eprintln!("ten shares paid {:.1} in three days", after - before);
        assert!(after > before, "shares paid nothing");
        assert_eq!(s.holdings(PLAYER).len(), 11);
        assert!(s.divest(PLAYER, firms[0]) > 0.0);

        // and if one dies, somebody else's life is there to be taken up
        let id = *s.towns[town as usize].folk.iter().find(|i| s.p(**i).partner > 1 && s.p(**i).adult(&s.clock)).expect("a married person");
        let (name, spouse) = (s.p(id).name(), s.p(id).partner);
        s.people[1].died = Some(s.clock.t);
        s.inhabit(id);
        assert_eq!((s.p(PLAYER).name(), s.p(PLAYER).partner, s.p(PLAYER).id), (name, spouse, PLAYER));
        assert_eq!(s.p(spouse).partner, PLAYER);
        assert!(s.p(PLAYER).alive() && !s.p(id).alive());
        s.advance(s.clock.t + 600.0);
    }
}
