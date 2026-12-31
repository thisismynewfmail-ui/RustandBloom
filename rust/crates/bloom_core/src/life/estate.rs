//! What can be owned: houses, shops, and a share in what somebody else makes.

use super::folk;
use super::person::*;
use super::society::Society;
use super::trade::civic;
use crate::civ::arch::Cat;
use crate::civ::town::{Spot, SpotKind};
use rustc_hash::FxHashMap;

pub type Place = (u16, u16);

impl Society {
    /// What a business would fetch: the till, the shelves, and what it has been earning.
    pub fn firm_value(&self, l: Place) -> f32 {
        let Some(f) = self.lots.get(&l) else { return 0.0 };
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier as f32;
        30.0 + 22.0 * tier + f.coins * 0.8 + f.stock.worth() * 0.4 + f.earn.max(0.0) * 14.0
    }

    /// Is that a house or a shop of somebody's own? Not what goes with a post: the watch house, the palace, a tenement they look after.
    pub(super) fn owns(&self, who: Id, l: Place) -> bool {
        self.lots.get(&l).is_some_and(|f| {
            f.owner == who && !civic(f.trade) && {
                let lot = &self.land.towns[l.0 as usize].lots[l.1 as usize];
                !(f.staff.contains(&who) && lot.arch().cat == Cat::Home && super::takeover::too_large(lot))
            }
        })
    }
    /// Is it the player's own?
    pub fn is_your_lot(&self, l: Place) -> bool {
        self.owns(PLAYER, l)
    }

    /// Homes in a town that nobody lives in, and what they cost.
    pub fn homes_for_sale(&self, town: u16) -> Vec<(u16, f32)> {
        let t = &self.land.towns[town as usize];
        let lived: rustc_hash::FxHashSet<u16> = self.mortals(town as usize).chain([PLAYER]).filter_map(|i| self.p(i).home).filter(|h| h.town == town).map(|h| h.lot).collect();
        let mut v: Vec<(u16, f32)> = t
            .lots
            .iter()
            .enumerate()
            .filter(|(i, l)| self.land.stands((town, *i as u16)) && l.arch().cat == Cat::Home && l.beds() > 0 && !lived.contains(&(*i as u16)) && self.lots.get(&(town, *i as u16)).is_none_or(|f| f.owner == 0) && !self.spoken_for((town, *i as u16)))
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
        if self.spoken_for(l) {
            return Err("Somebody is about to open a shop there.".into());
        }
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
        if self.spoken_for(l) {
            return Err("Somebody is about to open a shop of their own there.".into());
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
        // (a life is taken up by somebody who had one. One cannot wake as something that is owned)
        if id <= PLAYER || id as usize >= self.people.len() || self.people[id as usize].made() {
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
            // who it was that did that to them, and who has the one they would like
            p.lore.dread.iter_mut().for_each(|d| re(&mut d.by));
            if let Some(w) = &mut p.lore.wish {
                re(&mut w.whose);
            }
            // who put them where they are
            if let Some(k) = &mut p.perch {
                re(&mut k.by);
            }
            // whose they are, and whose arm that was
            if let Some(d) = &mut p.droid {
                d.rename(re);
            }
            if let Some(g) = &mut p.gist {
                g.rename(re);
            }
            if let Some(w) = &mut p.woken {
                re(&mut w.by);
            }
            // and who told it what
            if let Some(t) = &mut p.told {
                t.rename(re);
            }
            if let Some(o) = &mut p.outlook {
                o.rename(re);
            }
        }
        self.rename_lumps(re);
        self.works.rename(re);
        self.custody.iter_mut().for_each(|c| c.rename(re));
        // who hangs on a stand, and who had them put there
        self.stands.iter_mut().for_each(|s| { re(&mut s.who); re(&mut s.by); re(&mut s.before) });
        // (and whom a nest has, or has its eye on; and what each of those who live there is about)
        self.nests.iter_mut().for_each(|n| n.rename(re));
        for p in &mut self.people {
            if let Some(super::fast::By::Nest(_, who)) = &mut p.fast { re(who) }
            if let Some(c) = &mut p.cuckoo { c.rename(re) }
        }
        self.unsettled.iter_mut().for_each(|u| { re(&mut u.0); re(&mut u.1) });
        // (and whoever is waiting for their house to be finished)
        self.away.values_mut().flatten().for_each(re);
        for f in self.lots.values_mut() {
            re(&mut f.owner);
            f.staff.iter_mut().for_each(re);
            f.benches.iter_mut().for_each(|b| re(&mut b.1));
            f.shares.iter_mut().for_each(|b| re(&mut b.0));
        }
        self.fleet.rename(re);
        self.unsaid.iter_mut().for_each(|u| { re(&mut u.0); re(&mut u.1.by) });
        // letters are still from whoever wrote them, and to whomever they were for
        for l in &mut self.leaves {
            re(&mut l.to);
            re(&mut l.page.by);
            l.page.finds.iter_mut().for_each(|f| re(&mut f.by));
            if let super::post::Spot::With(i) = &mut l.spot {
                re(i);
            }
            if let Some(m) = &mut l.news {
                [&mut m.by, &mut m.to, &mut m.from].into_iter().for_each(re);
            }
        }
        self.guilt.iter_mut().for_each(|g| { re(&mut g.who); re(&mut g.to) });
        self.minded.clear();
        self.ear = Default::default();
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
        // (there is one of each weapon, and it has gone along with the life)
        gone.bag.slots.iter_mut().for_each(|s| *s = None);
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

    /// A world put away before the builders changed their minds about a room: whoever finds
    /// something else where their bed or their bench was takes the nearest thing to it in the
    /// same house. Says how many had to.
    pub fn mend_places(&mut self) -> usize {
        let land = self.land.clone();
        let spots = |l: Place| land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)).map_or(&[][..], |l| &l.spots[..]);
        let nearest = |v: &[Spot], from: u16, ok: &dyn Fn(usize, &Spot) -> bool| {
            let at = v.get(from as usize).or(v.last()).map_or([0.0; 3], |s| s.at);
            let far = |s: &Spot| (s.at[0] - at[0]).hypot(s.at[2] - at[2]) + (s.at[1] - at[1]).abs() * 3.0;
            v.iter().enumerate().filter(|(i, s)| ok(*i, s)).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(i, _)| i as u16)
        };
        let mut n = 0;
        // ---- beds, and how many sleep in each
        let mut slept: FxHashMap<Post, u8> = Default::default();
        let is_bed = |h: &Post| matches!(spots((h.town, h.lot)).get(h.spot as usize), Some(Spot { what: SpotKind::Bed(_), .. }));
        let mut lost = vec![];
        for p in self.people.iter().skip(1).filter(|p| p.alive()) {
            match &p.home {
                Some(h) if h.spot != u16::MAX && is_bed(h) => *slept.entry(*h).or_default() += 1,
                Some(h) if h.spot != u16::MAX => lost.push((p.id, *h)),
                _ => {}
            }
        }
        for (id, h) in lost {
            let v = spots((h.town, h.lot));
            let room = |full: bool| nearest(v, h.spot, &|i, s| matches!(s.what, SpotKind::Bed(k) if full || slept.get(&Post { spot: i as u16, ..h }).copied().unwrap_or(0) < k));
            let home = Post { spot: room(false).or(room(true)).unwrap_or(u16::MAX), ..h };
            *slept.entry(home).or_default() += 1;
            self.people[id as usize].home = Some(home);
            n += 1;
        }
        // ---- benches
        let mut places: Vec<Place> = self.lots.keys().copied().collect();
        places.sort_unstable();
        for l in places {
            let v = spots(l);
            let Some(f) = self.lots.get(&l) else { continue };
            let arch = land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)).map_or(f.trade, |l| l.order.works_as());
            // is that still a bench, and one for somebody of their trade?
            let fits = |spot: u16, who: Id| match v.get(spot as usize).map(|s| s.what) {
                Some(SpotKind::Bench(b)) => who == 0 || who == f.owner || self.people.get(who as usize).is_none_or(|p| p.post.is_none_or(|h| (h.town, h.lot, h.spot) != (l.0, l.1, spot)) || folk::role_at(b, arch) == p.role),
                _ => false,
            };
            if f.benches.iter().all(|(s, who)| fits(*s, *who)) {
                continue;
            }
            let owner = f.owner;
            let (mut kept, moved): (Vec<_>, Vec<_>) = f.benches.iter().copied().partition(|(s, who)| fits(*s, *who));
            for (spot, who) in moved.into_iter().filter(|m| m.1 != 0) {
                let role = self.people.get(who as usize).map_or(Role::None, |p| p.role);
                let free = |i: usize| !kept.iter().any(|k| k.0 == i as u16);
                let own = nearest(v, spot, &|i, s| matches!(s.what, SpotKind::Bench(b) if folk::role_at(b, arch) == role) && free(i));
                // (whoever owns the place minds the till as well as the oven, and is to be found at the oven)
                let to = own.or_else(|| if who == owner { nearest(v, spot, &|i, s| matches!(s.what, SpotKind::Bench(_)) && free(i)) } else { None });
                let placed = kept.iter().any(|k| k.1 == who);
                if let Some(h) = self.people.get_mut(who as usize).and_then(|p| p.post.as_mut()).filter(|h| (h.town, h.lot) == l) {
                    if own.is_some() || !placed {
                        h.spot = to.unwrap_or(u16::MAX);
                    }
                    n += 1;
                }
                kept.extend(to.map(|t| (t, who)));
            }
            // whatever is left over stands empty until somebody asks for work
            for (i, _) in v.iter().enumerate().filter(|(_, s)| matches!(s.what, SpotKind::Bench(_))) {
                if !kept.iter().any(|k| k.0 == i as u16) {
                    kept.push((i as u16, 0));
                }
            }
            if let Some(f) = self.lots.get_mut(&l) {
                f.benches = kept;
            }
        }
        n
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
        let sent = super::super::post::Spot::Sent(s.clock.t + 1e6);
        let letter = s.take_up_pen(id, super::super::pen::Why::Chat, super::super::pen::Matter { to: spouse, ..Default::default() }, sent, None);
        s.inhabit(id);
        assert_eq!(s.leaf(letter).map(|l| (l.page.by, l.to)), Some((PLAYER, spouse)), "it is one's own letter now");
        assert_eq!((s.p(PLAYER).name(), s.p(PLAYER).partner, s.p(PLAYER).id), (name, spouse, PLAYER));
        assert_eq!(s.p(spouse).partner, PLAYER);
        assert!(s.p(PLAYER).alive() && !s.p(id).alive());
        s.advance(s.clock.t + 600.0);
    }

    /// The builders have had another idea, and what was a bed is a chair.
    #[test]
    fn beds_and_benches_are_found_again() {
        let mut s = world(5);
        assert_eq!(s.mend_places(), 0, "a new world needs no mending");
        let land = s.land.clone();
        let spots = |h: &Post| &land.towns[h.town as usize].lots[h.lot as usize].spots;
        let sleeper = (20..9000).find(|i| s.p(*i).alive() && !s.p(*i).made() && s.p(*i).home.is_some_and(|h| h.spot != u16::MAX && spots(&h).iter().any(|s| s.what == SpotKind::Seat))).expect("somebody with a chair at home");
        let h = s.p(sleeper).home.expect("a home");
        let chair = spots(&h).iter().position(|s| s.what == SpotKind::Seat).expect("a chair") as u16;
        s.p_mut(sleeper).home = Some(Post { spot: chair, ..h });
        let baker = (20..9000).find(|i| s.p(*i).alive() && !s.p(*i).made() && s.p(*i).role == Role::Baker && s.p(*i).post.is_some_and(|h| h.spot != u16::MAX && spots(&h).iter().any(|s| s.what == SpotKind::Seat))).expect("a baker");
        let q = s.p(baker).post.expect("a bench");
        let seat = spots(&q).iter().position(|s| s.what == SpotKind::Seat).expect("a seat") as u16;
        s.p_mut(baker).post = Some(Post { spot: seat, ..q });
        s.lots.get_mut(&(q.town, q.lot)).expect("a firm").benches.iter_mut().filter(|b| b.1 == baker).for_each(|b| b.0 = seat);
        // (whoever minds two ovens has two benches to find)
        let held = s.lots[&(q.town, q.lot)].benches.iter().filter(|b| b.1 == baker).count();
        assert_eq!(s.mend_places(), 1 + held);
        let (h, q) = (s.p(sleeper).home.expect("a home"), s.p(baker).post.expect("a post"));
        assert!(matches!(spots(&h)[h.spot as usize].what, SpotKind::Bed(_)));
        assert!(matches!(spots(&q)[q.spot as usize].what, SpotKind::Bench(b) if folk::role_at(b, s.arch((q.town, q.lot))) == Role::Baker));
        assert!(s.lots[&(q.town, q.lot)].benches.contains(&(q.spot, baker)));
        assert_eq!(s.mend_places(), 0, "and once is enough");
    }
}
