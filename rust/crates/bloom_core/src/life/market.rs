//! Goods, prices and what a day's work turns into.

use super::folk::Firm;
use super::item::{self, *};
use super::person::Role;
use crate::rng::Rng;
use crate::world::block::{self, *};
use crate::world::props::p;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// What a town holds in common store and what it has lately wanted.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Market {
    pub goods: FxHashMap<u16, Good>,
    /// average price level over the last weeks, one entry a day
    pub index: Vec<f32>,
    /// how much more the land gives here than it usually does, as a part of that; less than nothing if it is less (`Genesis::plenty`)
    #[serde(skip)]
    pub extra: f32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Good {
    pub stock: f32,
    /// what is used up in a day, remembered with some lag
    pub want: f32,
    pub price: f32,
}

impl Market {
    pub fn good(&mut self, id: u16) -> &mut Good {
        self.goods.entry(id).or_insert_with(|| Good { stock: 6.0, want: 2.0, price: item::def(id).value })
    }
    pub fn price(&self, id: u16) -> f32 {
        self.goods.get(&id).map_or(item::def(id).value, |g| g.price)
    }
    /// Bring something to market; the more there is the less it fetches.
    pub fn sell(&mut self, id: u16, n: f32) -> f32 {
        let g = self.good(id);
        g.stock += n;
        g.price * n * 0.72
    }
    /// Buy it if there is any. Returns the bill, or nothing.
    pub fn buy(&mut self, id: u16, n: f32) -> Option<f32> {
        let g = self.good(id);
        g.want += n * 0.15;
        if g.stock < n {
            return None;
        }
        g.stock -= n;
        Some(g.price * n)
    }
    /// Overnight, prices follow what was wanted and what was left.
    pub fn settle(&mut self) {
        let (mut a, mut b) = (0.0, 0.0);
        for (id, g) in &mut self.goods {
            let base = item::def(*id).value.max(0.05);
            let short = ((g.want * 4.0 + 1.0) / (g.stock + 1.0)).powf(0.45).clamp(0.4, 3.5);
            g.price += (base * short - g.price) * 0.35;
            g.want *= 0.85;
            // what is dear here is worth somebody's while to bring from far away
            if g.price > base * 1.5 {
                g.stock += (g.want * 1.2).min(16.0);
            }
            // things spoil, rust and are carried off
            g.stock *= if matches!(item::def(*id).kind, What::Food { .. }) { 0.86 } else { 0.975 };
            a += g.price / base;
            b += 1.0;
        }
        if b > 0.0 {
            self.index.push(a / b);
            if self.index.len() > 96 {
                self.index.remove(0);
            }
        }
    }
}

impl super::society::Society {
    /// The markets were open before the story began: what the shops hold is what can be
    /// had, and a fortnight of prices has already gone by.
    pub fn open_markets(&mut self) {
        let more = self.land.map.set.plenty - 1.0;
        self.towns.iter_mut().for_each(|t| t.market.extra = more);
        let mut r = self.rng.fork("market");
        for (l, f) in &self.lots {
            let m = &mut self.towns[l.0 as usize].market;
            for s in f.stock.iter().filter(|s| s.wear.is_none()) {
                let g = m.good(s.id);
                g.stock += s.n as f32 * 0.5;
                g.want += (s.n as f32 * 0.10).min(5.0);
            }
        }
        for t in &mut self.towns {
            let mut usual: Vec<(u16, f32, f32)> = t.market.goods.iter().map(|(i, g)| (*i, g.stock, g.want)).collect();
            usual.sort_unstable_by_key(|u| u.0);
            // good weeks and bad ones, for the town as a whole
            let mut tide = 0.0f32;
            for _ in 0..14 {
                tide = tide * 0.8 + r.normal(0.0, 0.10);
                for (i, stock, want) in &usual {
                    let g = t.market.good(*i);
                    g.stock = stock * r.range(0.75, 1.3);
                    g.want = want * (r.range(0.7, 1.35) + tide).max(0.2);
                }
                t.market.settle();
            }
        }
        self.open_books();
    }
}

const APPLES: u16 = item::goods(p::APPLE);
const MEAT_CUT: u16 = item::goods(p::MEAT);
const FISHES: u16 = item::goods(p::FISH);

/// What the land itself gives to those who work it: item, how many an hour, season.
/// Season is where the yield peaks: 0 spring, 1 summer, 2 autumn, 3 winter, 9 always.
fn yields(r: Role) -> &'static [(u16, f32, u8)] {
    match r {
        Role::Farmer => &[(GRAIN, 2.6, 2), (CARROT_ROOT, 1.0, 1), (MAIZE, 0.9, 2), (TOMATO_FRUIT, 0.9, 1), (APPLES, 0.8, 2), (EGG, 0.5, 9), (STICK, 0.6, 9)],
        Role::Herder => &[(MILK, 0.9, 0), (WOOL, 0.8, 0), (MEAT_CUT, 0.7, 2), (HIDE, 0.35, 9), (EGG, 0.8, 9), (TALLOW, 0.12, 2), (HORN, 0.06, 9), (DUNG, 0.4, 9)],
        Role::Miner => &[(COAL, 1.6, 9), (ORE_IRON, 1.1, 9), (ORE_COPPER, 0.6, 9), (ORE_SILVER, 0.10, 9), (ORE_GOLD, 0.05, 9), (SULFUR, 0.15, 9), (SALT_LUMP, 0.3, 9), (COBBLE, 2.0, 9), (CLAY_LUMP, 0.8, 9)],
        Role::Woodcutter => &[(OAK_LOG, 1.6, 9), (SPRUCE_LOG, 0.8, 9), (STICK, 1.2, 9)],
        Role::Fisher | Role::Sailor => &[(FISHES, 1.4, 9), (SALT_LUMP, 0.3, 9)],
        Role::Gardener => &[(HERBS, 1.2, 0), (CORNFLOWER, 0.7, 0), (TOMATO_FRUIT, 0.6, 1), (CARROT_SEED, 0.4, 0)],
        Role::Beekeeper => &[(HONEY, 0.5, 1), (WAX, 0.4, 1)],
        Role::Hunter => &[(MEAT_CUT, 0.7, 9), (HIDE, 0.4, 9), (BONE, 0.3, 9), (PELT, 0.16, 3), (SINEW, 0.10, 9), (TALLOW, 0.14, 2), (ANTLER, 0.04, 3)],
        Role::Mason => &[(STONE_BRICK, 2.0, 9), (LIMESTONE, 0.6, 9), (SAND, 0.8, 9)],
        Role::Labourer => &[(COBBLE, 0.8, 9), (SAND, 0.6, 9), (CLAY_LUMP, 0.5, 9)],
        Role::Explorer | Role::Wanderer => &[(HERBS, 0.3, 9), (BERRIES, 0.4, 1), (MUSHROOM_CAP, 0.4, 2)],
        _ => &[],
    }
}

/// Put in some hours at a trade. Fills the shelves, uses up what it must, and returns
/// what the work was worth and the last thing finished.
#[allow(clippy::too_many_arguments)]
pub fn labour(role: Role, bench: block::Id, skill: f32, hours: f32, season: f32, f: &mut Firm, m: &mut Market, r: &mut Rng) -> (f32, u16) {
    let mut worth = 0.0;
    let mut last = 0;
    let deft = (0.45 + 0.9 * skill) * (1.0 + 0.2 * f.grade as f32);
    for (id, per, peak) in yields(role) {
        let when = if *peak == 9 { 1.0 } else { 0.35 + 0.65 * (((season - *peak as f32) * std::f32::consts::FRAC_PI_2).cos() * 0.5 + 0.5) };
        let n = (per * hours * deft * when * (1.0 + m.extra) * r.range(0.7, 1.3) + r.f32()).floor();
        if n >= 1.0 {
            worth += item::def(*id).value * n;
            last = *id;
            keep(f, m, *id, n as u16);
        }
    }
    if bench == 0 {
        return (worth, last);
    }
    // a craftsman makes whatever is wanted most out of what can be had
    let mut time = hours * 60.0 * deft;
    let mut arms = f.stock.iter().filter(|s| s.piece.is_some()).count();
    let lack = |f: &Firm, i: u16, n: u16| n - f.stock.count(i).min(n as u32) as u16;
    while time > 0.0 {
        let mut best: Option<(f32, f32, &Recipe)> = None;
        for q in item::made_at(bench) {
            let out = item::def(q.make.0);
            // (one sword on the wall is an advertisement. Four are a worry)
            let arm = super::armoury::is_arm(q.make.0);
            let cap = if out.stack > 1 { out.stack as u32 } else if arm { 1 } else { 4 };
            if f.stock.count(q.make.0) >= cap || arm && arms >= 6 {
                continue;
            }
            // what must be bought in, and whether anyone has it
            let mut bill = 0.0;
            let mut had = true;
            for (i, n) in q.take {
                let k = lack(f, *i, *n) as f32;
                let g = m.good(*i);
                if g.stock < k {
                    g.want += k * 0.05;
                    had = false;
                }
                bill += g.price * k;
            }
            if !had || bill > f.coins {
                continue;
            }
            let cost: f32 = q.take.iter().map(|(i, n)| m.price(*i) * *n as f32).sum();
            let gain = m.price(q.make.0) * q.make.1 as f32 - cost * 0.8;
            let v = gain / (q.secs + 2.0) * r.range(0.6, 1.5) / (1.0 + f.stock.count(q.make.0) as f32 * 0.15);
            if v > 0.0 && best.as_ref().is_none_or(|b| v > b.0) {
                best = Some((v, bill, q));
            }
        }
        let Some((_, bill, q)) = best else { break };
        f.coins -= bill;
        f.paid += bill;
        for (i, n) in q.take {
            let k = lack(f, *i, *n);
            if k > 0 {
                let g = m.good(*i);
                g.stock -= k as f32;
                g.want += k as f32 * 0.15;
            }
            f.stock.take(*i, n - k);
        }
        f.stock.give(q.make.0, q.make.1);
        arms += super::armoury::is_arm(q.make.0) as usize;
        worth += item::def(q.make.0).value * q.make.1 as f32;
        last = q.make.0;
        time -= q.secs * 5.0;
    }
    (worth, last)
}

/// Shelves first, the rest to market.
fn keep(f: &mut Firm, m: &mut Market, id: u16, n: u16) {
    let room = (item::def(id).stack.min(64) as u32).saturating_sub(f.stock.count(id)) as u16;
    let k = n.min(room);
    if k > 0 {
        f.stock.give(id, k);
    }
    if n > k {
        let got = m.sell(id, (n - k) as f32);
        f.coins += got;
        f.took += got;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scarcity_costs_and_plenty_is_cheap() {
        let mut m = Market::default();
        let bread = item::goods(p::BREAD);
        for _ in 0..8 {
            for _ in 0..40 {
                let _ = m.buy(bread, 1.0);
            }
            m.settle();
        }
        let dear = m.price(bread);
        m.sell(bread, 400.0);
        for _ in 0..8 {
            m.settle();
        }
        assert!(dear > m.price(bread) * 1.8, "{dear} then {}", m.price(bread));
    }

    #[test]
    fn a_village_economy_turns_over() {
        let mut m = Market::default();
        let mut r = Rng::new(3);
        let firm = |c: f32| Firm { stock: Bag::sized(36), coins: c, ..Default::default() };
        let mut made = std::collections::BTreeSet::new();
        let (mut farm, mut mill, mut bakery, mut mine, mut forge, mut anvil) = (firm(20.0), firm(60.0), firm(60.0), firm(20.0), firm(80.0), firm(80.0));
        for day in 0..12 {
            labour(Role::Farmer, 0, 0.5, 8.0, 2.0, &mut farm, &mut m, &mut r);
            let g = farm.stock.take(GRAIN, 60);
            m.sell(GRAIN, g as f32);
            labour(Role::Miller, ST_MILL, 0.5, 8.0, 2.0, &mut mill, &mut m, &mut r);
            let g = mill.stock.take(FLOUR, 60);
            mill.coins += m.sell(FLOUR, g as f32);
            labour(Role::Baker, ST_OVEN, 0.6, 8.0, 2.0, &mut bakery, &mut m, &mut r);
            let g = bakery.stock.take(item::goods(p::BREAD), 16);
            bakery.coins += g as f32 * m.price(item::goods(p::BREAD));
            labour(Role::Miner, 0, 0.5, 8.0, 2.0, &mut mine, &mut m, &mut r);
            for i in [ORE_IRON, COAL] {
                let g = mine.stock.take(i, 64);
                mine.coins += m.sell(i, g as f32);
            }
            labour(Role::Smith, ST_FORGE, 0.6, 8.0, 2.0, &mut forge, &mut m, &mut r);
            for i in [IRON_INGOT, STEEL_INGOT] {
                let g = forge.stock.take(i, 64);
                forge.coins += m.sell(i, g as f32);
            }
            let (w, last) = labour(Role::Smith, ST_ANVIL, 0.7, 8.0, 2.0, &mut anvil, &mut m, &mut r);
            // customers take one of each thing off the shelf
            for i in anvil.stock.iter().map(|s| s.id).collect::<Vec<_>>() {
                made.insert(item::def(i).name);
                anvil.stock.take(i, 1);
                anvil.coins += m.price(i);
            }
            if day == 11 {
                eprintln!("smith's day worth {w:.0}, last made {}; in all {made:?}", item::def(last).name);
            }
            m.settle();
        }
        assert!(bakery.stock.count(item::goods(p::BREAD)) + bakery.stock.count(item::goods(p::PASTRY)) + bakery.stock.count(item::goods(p::CAKE)) > 0);
        assert!(made.len() >= 6, "the smith made only {made:?}");
        assert!(bakery.coins > 20.0);
    }
}
