//! The carters' round. What farms and workshops have over goes to market, and shops fill
//! their shelves from it. And the rest of a town's money: who pays whom, and for what.

use super::folk::{self, CULTURE_TAG};
use super::item::{self, Stack, What};
use super::person::PLAYER;
use super::society::Society;
use crate::body::wardrobe::{self, Garment, Slot};
use crate::civ::arch::{Cat, ARCHES, *};
use crate::rng::Rng;
use std::sync::OnceLock;

/// Is it kept going by the town, for what everybody needs and nobody would pay for?
pub fn civic(a: u16) -> bool {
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
    match a {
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

/// Clothes for a rail: one outfit's worth, fresh from the needle, less what a cobbler does
/// not make and a tailor does not.
pub fn rail(a: u16, culture: u8, tier: u8, cold: f32, r: &mut Rng) -> Vec<Garment> {
    let w = [0.25, 0.45, 0.65, 0.85, 1.0][tier as usize % 5];
    let o = wardrobe::dress(r.chance(0.4), true, &[(CULTURE_TAG[culture as usize], 1.0)], w, r.f32(), cold, r);
    o.items
        .into_iter()
        .filter(|g| (a == COBBLER) == matches!(g.slot(), Slot::FeetOuter) && !matches!(g.slot(), Slot::InnerBottom))
        .map(|mut g| {
            g.quality = 1;
            g
        })
        .collect()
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
        let m = &mut self.towns[ti].market;
        // first everybody loads what they have too much of
        for li in 0..n {
            let Some(f) = self.lots.get_mut(&(ti as u16, li)) else { continue };
            let home = ARCHES[f.trade as usize].cat == Cat::Home;
            if f.staff.is_empty() || home && f.owner == PLAYER {
                continue;
            }
            let mut ids: Vec<u16> = f.stock.iter().filter(|s| s.wear.is_none()).map(|s| s.id).collect();
            ids.sort_unstable();
            ids.dedup();
            for id in ids {
                let u = usual(f.trade).iter().find(|x| x.0 == id).map_or(0, |x| x.1);
                if u == 0 && f.owner == PLAYER {
                    continue; // whatever that is doing there, it is not for sale
                }
                let keep = if home { 10 } else if u > 0 { u + u / 4 } else { 2 };
                let over = (f.stock.count(id) as u16).saturating_sub(keep);
                if over > 0 {
                    let got = m.sell(id, f.stock.take(id, over) as f32);
                    f.coins += got;
                    f.took += got;
                }
            }
        }
        // then the shops buy, at the carter's price
        for li in 0..n {
            let Some(f) = self.lots.get_mut(&(ti as u16, li)) else { continue };
            if f.staff.is_empty() && f.owner == 0 || ARCHES[f.trade as usize].cat == Cat::Home {
                continue;
            }
            for (id, u) in usual(f.trade) {
                let have = f.stock.count(*id) as u16;
                if have * 3 >= u * 2 {
                    continue;
                }
                let g = m.good(*id);
                let price = g.price * 0.85;
                g.want += (u - have) as f32 * 0.1;
                let k = (u - have).min(g.stock as u16).min((f.coins * 0.35 / price.max(0.01)) as u16);
                if k > 0 {
                    g.stock -= k as f32;
                    f.stock.give(*id, k);
                    f.coins -= price * k as f32;
                    f.paid += price * k as f32;
                }
            }
            if matches!(f.trade, TAILOR | COBBLER | DEPARTMENT) && f.stock.iter().filter(|s| s.wear.is_some()).count() < 7 {
                for g in rail(f.trade, s.culture, land.towns[ti].lots[li as usize].order.tier, cold, &mut self.rng) {
                    let s = Stack::garment(g);
                    let cost = s.value() * 0.55;
                    if cost < f.coins * 0.3 && f.stock.add(s).is_none() {
                        f.coins -= cost;
                        f.paid += cost;
                    }
                }
            }
            if f.trade == ARMS && f.stock.iter().filter(|s| matches!(s.def().kind, What::Weapon(_))).count() < 5 {
                for i in folk::arms_for(s.culture, super::person::Role::Guard, &mut self.rng) {
                    let k = if matches!(item::def(*i).kind, What::Ammo) { 20 } else { 1 };
                    let cost = item::def(*i).value * 0.7 * k as f32;
                    if cost < f.coins * 0.5 {
                        f.stock.give(*i, k);
                        f.coins -= cost;
                        f.paid += cost;
                    }
                }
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
        let t = &mut self.towns[ti];
        t.treasury += got + t.folk.len() as f32 * 0.9;
        // nobody starves on the steps of a town that can help it
        for id in &t.folk {
            let p = &mut self.people[*id as usize];
            if *id != PLAYER && p.coins < 14.0 && t.treasury > 40.0 {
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
