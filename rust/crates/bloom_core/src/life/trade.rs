//! The carters' round. What farms and workshops have over goes to market, and shops fill
//! their shelves from it. And the rest of a town's money: who pays whom, and for what.

use super::armoury;
use super::folk::{self, CULTURE_TAG};
use super::item::{self, Stack};
use super::person::PLAYER;
use super::society::Society;
use crate::body::wardrobe::{self, Garment, Slot};
use crate::civ::arch::{Cat, ARCHES, *};
use crate::civ::names;
use crate::rng::Rng;
use std::sync::OnceLock;

/// Is it kept going by the town, for what everybody needs and nobody would pay for?
pub fn civic(a: u16) -> bool {
    let a = kin(a);
    match ARCHES[a as usize].cat {
        Cat::Civic => !matches!(a, BANK | PRESS_HOUSE),
        Cat::Faith => true,
        Cat::Mega => !matches!(a, MEGA_HULK | MEGA_PIT),
        Cat::Works => !matches!(a, MINE_HEAD | QUARRY | WHARF | CAMP | GARAGE),
        _ => matches!(a, PARK | BANDSTAND | PLAYGROUND),
    }
}

/// What it costs to come in, where it costs anything.
pub fn fee(a: u16) -> f32 {
    match kin(a) {
        CASINO => 4.0,
        THEATRE | MUSIC_HALL | CLUB => 3.0,
        ARENA => 2.5,
        GYM | BATHHOUSE | ARCADE => 1.6,
        _ => 0.0,
    }
}

/// What the shelves are meant to hold, item and number.
fn usual(a: u16) -> &'static [(u16, u16)] {
    static M: OnceLock<Vec<Vec<(u16, u16)>>> = OnceLock::new();
    &M.get_or_init(|| (0..ARCHES.len() as u16).map(|a| folk::wares(a).iter().filter_map(|(n, k)| Some((item::by_name(n)?, *k))).collect()).collect())[a as usize]
}

/// The same for one in particular: with whatever goes into the weapons that stand there.
fn usual_here(f: &folk::Firm) -> Vec<(u16, u16)> {
    let mut v = usual(f.trade).to_vec();
    for (id, n) in armoury::rounds(f) {
        if !v.iter().any(|x| x.0 == id) {
            v.push((id, n));
        }
    }
    v
}

/// Clothes for a rail: one outfit's worth, fresh from the needle, less what a cobbler does
/// not make and a tailor does not.
pub fn rail(a: u16, culture: u8, tier: u8, cold: f32, r: &mut Rng) -> Vec<Garment> {
    let w = [0.25, 0.45, 0.65, 0.85, 1.0][tier as usize % 5];
    let o = wardrobe::dress(r.chance(0.4), true, &[(CULTURE_TAG[culture as usize], 1.0)], w, r.f32(), cold, r);
    o.items
        .into_iter()
        .filter(|g| (a == COBBLER) == matches!(g.slot(), Slot::FeetOuter) && !matches!(g.slot(), Slot::InnerBottom))
        .map(|mut g| {
            (g.quality, g.by) = (1, culture + 1);
            g
        })
        .collect()
}
/// The same in a city that was never empty (`elders`): what is worn there, shoes and all, in the colour of one house or another.
pub fn elder_rail(cold: f32, r: &mut Rng) -> Vec<Garment> {
    let house = names::elder_house(r);
    let male = r.chance(0.5);
    let mut v = wardrobe::elder(male, true, house, 0.5, cold, r).items;
    v.retain(|g| !matches!(g.slot(), Slot::InnerTop | Slot::InnerBottom));
    v
}

impl Society {
    /// Somewhere among the towns the carters are always about: each is called at once a day.
    pub(super) fn carters(&mut self) {
        let h = (self.clock.t / crate::time::HOUR) as i64;
        self.carted = self.carted.max(h - 24);
        while self.carted < h {
            self.carted += 1;
            for ti in (self.carted.rem_euclid(24) as usize..self.towns.len()).step_by(24) {
                if !self.towns[ti].folk.is_empty() {
                    self.cart(ti);
                }
            }
        }
    }

    fn cart(&mut self, ti: usize) {
        let land = self.land.clone();
        let s = &land.history.places[ti];
        let cold = folk::chill(&land, s.x, s.z);
        let n = land.towns[ti].lots.len() as u16;
        let t = &mut self.towns[ti];
        let (m, purse) = (&mut t.market, &mut t.treasury);
        // weapons are not poured into a sack with others of the kind: each is one, and goes from hand to hand
        let mut arms: Vec<(u16, Stack)> = vec![];
        // first everybody loads what they have too much of
        for li in 0..n {
            let Some(f) = self.lots.get_mut(&(ti as u16, li)) else { continue };
            let home = ARCHES[f.trade as usize].cat == Cat::Home;
            if f.staff.is_empty() || home && f.owner == PLAYER {
                continue;
            }
            if f.owner != PLAYER {
                armoury::to_spare(li, f, land.towns[ti].lots[li as usize].order.tier, &mut arms);
            }
            let mut ids: Vec<u16> = f.stock.iter().filter(|s| s.wear.is_none() && s.piece.is_none() && s.lump.is_none()).map(|s| s.id).collect();
            ids.sort_unstable();
            ids.dedup();
            let here = if home { vec![] } else { usual_here(f) };
            for id in ids {
                let u = here.iter().find(|x| x.0 == id).map_or(0, |x| x.1);
                if u == 0 && f.owner == PLAYER {
                    continue; // whatever that is doing there, it is not for sale
                }
                let keep = if home { 10 } else if u > 0 { u + u / 4 } else { 2 };
                let over = (f.stock.count(id) as u16).saturating_sub(keep);
                if over > 0 {
                    let got = m.sell(id, f.stock.take(id, over) as f32);
                    if civic(f.trade) {
                        *purse += got;
                    } else {
                        f.coins += got;
                        f.took += got;
                    }
                }
            }
        }
        // then the shops buy, at the carter's price
        for li in 0..n {
            let Some(f) = self.lots.get_mut(&(ti as u16, li)) else { continue };
            if f.staff.is_empty() && f.owner == 0 || ARCHES[f.trade as usize].cat == Cat::Home {
                continue;
            }
            for (id, u) in usual_here(f) {
                let have = f.stock.count(id) as u16;
                if have * 3 >= u * 2 {
                    continue;
                }
                let g = m.good(id);
                let price = g.price * 0.85;
                g.want += (u - have) as f32 * 0.1;
                let town = civic(f.trade);
                let k = (u - have).min(g.stock as u16).min((if town { *purse * 0.05 } else { f.coins * 0.35 } / price.max(0.01)) as u16);
                if k > 0 {
                    g.stock -= k as f32;
                    f.stock.give(id, k);
                    if town {
                        *purse -= price * k as f32;
                    } else {
                        f.coins -= price * k as f32;
                        f.paid += price * k as f32;
                    }
                }
            }
            if matches!(f.trade, TAILOR | COBBLER | DEPARTMENT) && f.stock.iter().filter(|s| s.wear.is_some()).count() < 7 {
                // (whose style a city was built in says nothing about what is worn in it)
                let new = if s.kept() { elder_rail(cold, &mut self.rng) } else { rail(f.trade, s.culture, land.towns[ti].lots[li as usize].order.tier, cold, &mut self.rng) };
                for g in new {
                    let s = Stack::garment(g);
                    let cost = s.value() * 0.55;
                    if cost < f.coins * 0.3 && f.stock.add(s).is_none() {
                        f.coins -= cost;
                        f.paid += cost;
                    }
                }
            }
            let order = &land.towns[ti].lots[li as usize].order;
            let owed = armoury::restock(self.seed, (ti as u16, li), f, m, purse, &mut arms, &mut self.pack, order.culture, order.tier);
            for (maker, bill) in owed {
                if let Some(f) = self.lots.get_mut(&(ti as u16, maker)) {
                    f.coins += bill;
                    f.took += bill;
                }
            }
        }
        let mut took = 0;
        for (li, s) in arms {
            if let Some(f) = self.lots.get_mut(&(ti as u16, li)) {
                armoury::off_their_hands(f, m, s, &mut self.pack, &mut took);
            }
        }
    }

    /// A little from everyone who can spare it, more from those who can spare more.
    pub(super) fn tax(&mut self, ti: usize) {
        let mut got = 0.0;
        for id in &self.towns[ti].folk {
            let p = &mut self.people[*id as usize];
            if *id != PLAYER {
                let n = (p.coins - 20.0).max(0.0) * 0.012 + (p.coins - 600.0).max(0.0) * 0.02;
                p.coins -= n;
                got += n;
            }
        }
        // and the harvest tithe, the toll on the road
        let souls = self.souls(ti);
        let t = &mut self.towns[ti];
        t.treasury += got + souls as f32 * 0.9;
        // nobody starves on the steps of a town that can help it
        for id in &t.folk {
            let p = &mut self.people[*id as usize];
            if *id != PLAYER && !p.made() && p.coins < 14.0 && t.treasury > 40.0 {
                let n = (14.0 - p.coins).min(2.5);
                p.coins += n;
                t.treasury -= n;
            }
        }
    }

    /// Money that changes hands at the door or over the counter without anybody in
    /// particular behind it, for one person's hours of work.
    pub(super) fn passing(&mut self, a: u16, hours: f32) -> f32 {
        let k = if a == BANK { 2.2 } else if folk::sells(a) { 1.0 } else { fee(a) * 0.7 };
        if k > 0.0 { hours * k * self.rng.range(0.4, 1.8) } else { 0.0 }
    }

    /// The books of the weeks before the story opens, so that whoever thinks of putting
    /// money into something has more than a blank page to go on.
    pub(super) fn open_books(&mut self) {
        let mut r = self.rng.fork("books");
        let mut v: Vec<_> = self.lots.iter_mut().filter(|(_, f)| !f.staff.is_empty() && !civic(f.trade)).collect();
        v.sort_unstable_by_key(|x| *x.0);
        for (_, f) in v {
            let hands = f.staff.len() as f32;
            f.earn = hands * match ARCHES[f.trade as usize].cat {
                Cat::Table => r.range(-0.8, 6.0),
                Cat::Shop | Cat::Craft | Cat::Farm => r.range(-0.8, 2.6),
                Cat::Home => 0.0,
                _ => r.range(-1.0, 1.6),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::time::DAY;

    /// Rob every shop in the world, and see whether a week puts it right. And what the carter hangs up in a city that was never empty is
    /// what they wear there.
    #[test]
    fn shelves_fill_again() {
        let mut s = world(5);
        let shops: Vec<_> = s.lots.iter().filter(|(_, f)| matches!(f.trade, GROCER | BAKERY | BUTCHER | GENERAL) && !f.staff.is_empty()).map(|(l, _)| *l).collect();
        assert!(shops.len() > 40);
        for l in &shops {
            s.lots.get_mut(l).expect("listed above").stock.slots.iter_mut().for_each(|x| *x = None);
        }
        let mean = |s: &Society| s.people.iter().skip(2).filter(|p| p.alive()).map(|p| p.coins).sum::<f32>() / s.count() as f32;
        let before = mean(&s);
        s.advance(s.clock.t + 7.0 * DAY);
        let full = shops.iter().filter(|l| s.lots[*l].stock.iter().map(|x| x.n as u32).sum::<u32>() >= 12).count();
        eprintln!("{full} of {} shops have something to sell; a purse holds {before:.0} then {:.0}", shops.len(), mean(&s));
        assert!(full * 10 >= shops.len() * 7);
        assert!((0.6..1.6).contains(&(mean(&s) / before)));
        // what the town keeps, the town pays for
        assert!(s.lots.values().filter(|f| civic(f.trade)).all(|f| f.paid == 0.0));
        assert!(s.towns.iter().filter(|t| t.folk.len() > 20 && t.treasury < 1.0).count() * 20 < s.towns.len());
        // (hardly any of those cities has a tailor. This one gets one, with nothing on the rail)
        let c = s.land.history.places.iter().find(|p| p.kept()).expect("a city that was never empty").id;
        let (who, l) = (s.towns[c as usize].folk[0], s.lots.keys().copied().filter(|l| l.0 == c).min().expect("a house that stands"));
        let f = s.lots.get_mut(&l).expect("just found");
        (f.trade, f.owner, f.coins, f.stock) = (TAILOR, who, 4000.0, item::Bag::sized(36));
        for _ in 0..3 {
            s.cart(c as usize);
        }
        let hung: Vec<&str> = s.lots[&l].stock.iter().filter_map(|x| x.wear.as_ref()).map(|g| g.def().id).collect();
        assert!(hung.len() >= 7 && hung.iter().all(|g| ["robe", "haori", "hakama", "footwraps", "sandals", "coif", "cloak"].contains(g)), "on a rail in {}: {hung:?}", s.land.history.places[c as usize].name);
    }

    #[test]
    fn nobody_buys_the_watch() {
        let mut s = world(5);
        s.people[1].died = None;
        s.people[1].coins = 1e6;
        let l = *s.lots.iter().find(|(_, f)| f.trade == WATCH_HOUSE).expect("somebody keeps the peace").0;
        assert!(s.buy_firm(PLAYER, l).is_err() && s.invest(PLAYER, l, 50.0).is_err());
        assert!(!s.firms(l.0).contains(&l));
    }
}
