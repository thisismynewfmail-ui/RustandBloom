//! A trade moves into a house that was not built for it.
//!
//! When a place goes without a baker and a cottage stands empty, nobody waits for the builders: whoever has the hands for it
//! carries an oven in, hangs a board by the door, and that is the bakery. What a house is follows from what stands in it to be
//! worked at (`rooms::trade_of`), here as in anything the player puts up; and like anything else it is carried in by hand where
//! somebody could see it, saved with the town, and bettered when the till allows (`Society::upkeep`).

use super::build::{Idea, Place, Site, Work};
use super::council::{Choice, Trial};
use super::folk;
use super::item::{self, Bag};
use super::person::{Id, *};
use super::society::{serves, Society};
use super::stage::Stage;
use crate::civ::arch::{self, Cat, *};
use crate::civ::plan::{self, Fit, Order};
use crate::civ::style::HUSK;
use crate::civ::town::SpotKind;
use crate::time::DAY;
use crate::world::block::*;
use rustc_hash::FxHashSet;

/// The trades that can be carried on in somebody's front room, and the one bench each of them cannot do without.
pub const BENCHES: &[(u16, u16)] = &[
    (ST_OVEN, BAKERY), (ST_COUNTER, GENERAL), (ST_TAP, TAVERN), (ST_SURGERY, CLINIC), (ST_FORGE, SMITHY), (ST_BUTCHER, BUTCHER), (ST_SEWING, TAILOR), (ST_ESPRESSO, CAFE), (ST_APOTHECARY, PHARMACY),
    (ST_BARBER, BARBER), (ST_WORKBENCH, JOINERY), (ST_WHEEL, POTTERY), (ST_LOOM, WEAVER), (ST_LECTERN, SCHOOL), (ST_CHEESE, DAIRY), (ST_BREWER, BREWERY), (ST_JEWELER, JEWELLER), (ST_PRESS, PRESS_HOUSE),
];
/// How badly a trade has to be wanted, as the council weighs it, before somebody goes ahead without the council. (It takes more than
/// for a new building: nobody carries an oven about because it would be nice to have one.)
const WANTED: f32 = 0.5;

/// Several households under one roof, or people of its own to look after it: one bench more makes no shop of the whole of it.
pub(super) fn too_large(l: &crate::civ::town::Lot) -> bool {
    matches!(arch::kin(l.order.arch), CAMP | PALACE | MANSION | SKYSCRAPER | APARTMENTS | TENEMENT | LODGING | CAPSULE) || l.spots.iter().any(|q| q.unit >= 64)
}

impl Society {
    /// Houses under a sound roof in which nobody lives, and shops that have been given up.
    pub fn standing_empty(&self, ti: usize) -> Vec<u16> {
        let t = &self.land.towns[ti];
        let now = self.clock.t;
        let lived: FxHashSet<u16> = self.mortals(ti).chain([PLAYER]).filter_map(|i| self.p(i).home).filter(|h| h.town as usize == ti).map(|h| h.lot).collect();
        let spoken = |l: u16| self.towns[ti].sites.iter().any(|s| s.lot == l || s.old == Some(l)) || self.chosen.iter().any(|c| matches!(c, Choice::Better { old, .. } if *old == (ti as u16, l)));
        (0..t.lots.len() as u16)
            .filter(|li| {
                let (l, k) = (&t.lots[*li as usize], (ti as u16, *li));
                if !self.land.stands(k) || lived.contains(li) || spoken(*li) || self.is_yours(l.stand.x + 2, l.stand.z + 2) || self.land.care.read().get(&k).copied().unwrap_or(l.order.wear) > 45 {
                    return false;
                }
                let f = self.lots.get(&k);
                match l.arch().cat {
                    Cat::Home => !too_large(l) && f.is_none_or(|f| f.owner == 0 || f.owner != PLAYER && !self.p(f.owner).alive()),
                    // (what belongs to somebody here is theirs to do something with)
                    Cat::Shop | Cat::Table | Cat::Craft => f.is_some_and(|f| f.staff.is_empty() && now - f.tended > 2.0 * DAY && (f.owner == 0 || f.owner != PLAYER && (!self.p(f.owner).alive() || self.p(f.owner).town as usize != ti))),
                    _ => false,
                }
            })
            .collect()
    }
    /// Somebody is on the way there with a bench, or means to be: nobody else is to have it in the meantime.
    pub(super) fn spoken_for(&self, l: Place) -> bool {
        self.towns.get(l.0 as usize).is_some_and(|t| t.sites.iter().any(|s| s.work == Work::Fit && s.old == Some(l.1))) || self.chosen.iter().any(|c| matches!(c, Choice::Better { old, idea, .. } if *old == l && idea.work == Work::Fit))
    }
    /// Who has it in their hands, and nothing better to do with them.
    fn hand_for(&self, ti: usize, role: Role) -> Option<Id> {
        let clock = self.clock;
        let k = role.skill();
        self.mortals(ti)
            .filter(|i| { let p = self.p(*i); *i > PLAYER && p.post.is_none() && matches!(p.role, Role::None | Role::Labourer | Role::Beggar | Role::Wanderer) && (18.0..64.0).contains(&p.age(&clock)) && self.able(*i) && !self.is_away(*i) })
            .map(|i| { let p = self.p(i); let t = p.nature().temper; (p.skill(k) + 0.06 * t.consc + 0.05 * t.novelty + if p.home.is_none() { 0.15 } else { 0.0 }, i) })
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|v| v.1)
    }

    /// Something is badly wanted, a house stands empty, and there is somebody who knows how.
    pub(super) fn take_over(&mut self, ti: usize) {
        // ---- whoever is at it, and is not being watched, gets it done
        let now = self.clock.t;
        let at_it: Vec<(u16, Id, f64)> = self.towns[ti].sites.iter().filter(|s| s.work == Work::Fit).map(|s| (s.lot, s.foreman, s.since)).collect();
        for (lot, who, since) in &at_it {
            if now - since > if self.live.contains(who) { 2.0 } else { 0.3 } * DAY {
                self.labour_on(ti as u16, Some(*lot), 60.0);
            }
        }
        let t = self.land.towns[ti].clone();
        if !at_it.is_empty() || t.culture >= HUSK {
            return;
        }
        // (without a house and a pair of hands there is nothing to think about; and as long as somebody has no bed, a house is a house)
        let roofless = self.mortals(ti).any(|i| self.p(i).home.is_none() && self.p(i).role != Role::Stock && !self.is_away(i));
        let mut empty = self.standing_empty(ti);
        empty.retain(|l| !roofless || t.lots[*l as usize].arch().cat != Cat::Home);
        if empty.is_empty() || self.hand_for(ti, Role::Keeper).is_none() {
            return;
        }
        let mid = (t.x0 + t.n / 2, t.z0 + t.n / 2);
        for w in self.wants(ti) {
            if w.score < WANTED {
                break;
            }
            // (one tavern makes thirst for another. It has to be something they have not got, or have far too little of)
            if w.x[10] < 0.5 && w.x[0] < 0.45 {
                continue;
            }
            // (the common sort of it: what only one people builds is not to be had in a front room, and four of them would all come out taverns)
            let Some((bench, trade)) = BENCHES.iter().copied().find(|b| b.1 == w.arch) else { continue };
            // (one that stands and has nobody in it wants a hand, and not another roof)
            let idle = (0..t.lots.len() as u16).any(|l| self.land.stands((ti as u16, l)) && self.arch((ti as u16, l)) == trade && self.lots.get(&(ti as u16, l)).is_none_or(|f| f.staff.is_empty()));
            let role = folk::role_at(bench, trade);
            let Some(who) = Some(role).filter(|r| *r != Role::None && !idle).and_then(|r| self.hand_for(ti, r)) else { continue };
            let mut near = empty.clone();
            near.sort_by_key(|l| { let e = t.lots[*l as usize].entry; ((e[0] - mid.0).pow(2) + (e[2] - mid.1).pow(2), *l) });
            for l in near.into_iter().take(5) {
                let lot = &t.lots[l as usize];
                if !builds(lot.order.culture, trade) {
                    continue;
                }
                let order = Order { wear: self.land.care.read().get(&(ti as u16, l)).copied().unwrap_or(lot.order.wear), fit: None, ..lot.order };
                let Some(fit) = plan::room_for(&order, bench) else { continue };
                let idea = Idea { why: w.why.clone(), foreman: who, x: w.x.to_vec(), looks: 0.5, work: Work::Fit, ..Default::default() };
                self.decide(Choice::Better { old: (ti as u16, l), order: Order { fit: Some(fit), ..order }, idea });
                return;
            }
        }
    }

    /// The bench is in. Whoever carried it opens the door.
    pub(super) fn open_shop(&mut self, l: Place, site: Site) {
        let old = (l.0, site.old.unwrap_or(l.1));
        self.make_over(old, l);
        self.towns[l.0 as usize].trials.push(Trial { lot: l.1, opened: self.clock.t, x: site.x, y: site.y });
        self.fresh.push((l, self.clock.t));
        let trade = self.arch(l);
        let bench = self.land.towns[l.0 as usize].lots[l.1 as usize].order.fit.map_or(0, |f| f.bench);
        let role = folk::role_at(bench, trade);
        let who = Some(site.foreman).filter(|i| *i > PLAYER && self.able(*i) && self.p(*i).town == l.0 && self.p(*i).post.is_none()).or_else(|| self.hand_for(l.0 as usize, role)).unwrap_or(0);
        self.set_up(l, who, role);
        let name = self.lots.get(&l).map_or(String::new(), |f| f.name.clone());
        self.deed(Deed::Built, who, 0, l.0, Some(l), name);
    }
    /// A bench was put into somebody's house by somebody or other, and there it is: by the rule for everybody that makes it a shop.
    /// Whoever lives there takes it up, if they have nothing else to do; if not, somebody will. What it is called.
    pub fn turn_over(&mut self, l: Place, fit: Fit) -> Option<String> {
        let lot = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?;
        let order = Order { wear: self.land.care.read().get(&l).copied().unwrap_or(lot.order.wear), fit: Some(fit), ..lot.order };
        let owner = self.lots.get(&l).map_or(0, |f| f.owner);
        let new = (l.0, self.land.redesign(l, &order));
        // (it is the same house, and made of whatever it was made of)
        self.land.same_house(l, new);
        self.make_over(l, new);
        let role = folk::role_at(fit.bench, self.arch(new));
        // (somebody who lives in another town by now has left it behind)
        let who = if owner > PLAYER && self.able(owner) && self.p(owner).town == l.0 && self.p(owner).post.is_none() { owner } else { 0 };
        self.set_up(new, who, role);
        Some(self.lots.get(&new)?.name.clone())
    }

    /// The same house under another number: whoever and whatever was in the one is in the other.
    fn make_over(&mut self, old: Place, new: Place) {
        {
            let mut g = self.land.gone.lock();
            g.insert(old);
            g.remove(&new);
        }
        // (beds and seats keep their places in it: a bench more does not move them)
        for i in std::iter::once(PLAYER).chain(self.towns[old.0 as usize].folk.clone()) {
            if let Some(h) = self.p_mut(i).home.as_mut().filter(|h| (h.town, h.lot) == old) {
                h.lot = new.1;
            }
            if let Some(e) = self.errands[i as usize].as_mut().filter(|e| e.lot == Some(old)) {
                e.lot = Some(new);
            }
        }
        if let Some(v) = self.here.remove(&old) {
            self.here.entry(new).or_default().extend(v);
        }
        let spots: Vec<u16> = self.taken.iter().filter(|t| (t.0, t.1) == old).map(|t| t.2).collect();
        for s in spots {
            self.taken.remove(&(old.0, old.1, s));
            self.taken.insert((new.0, new.1, s));
        }
        self.move_back(old, new);
        for v in &mut self.towns[old.0 as usize].uses {
            v.retain(|x| *x != old.1);
        }
        for g in serves(self.arch(new)) {
            self.towns[new.0 as usize].uses[*g as usize].push(new.1);
        }
    }

    /// A name over the door, something on the shelves, and somebody behind the counter who lives upstairs if there is room.
    fn set_up(&mut self, l: Place, who: Id, role: Role) {
        let clock = self.clock;
        let (trade, drawn) = (self.arch(l), self.drawn(l));
        let lot = self.land.towns[l.0 as usize].lots[l.1 as usize].clone();
        let c = lot.order.culture;
        let bench = lot.order.fit.map_or(0, |f| f.bench);
        // (there may be a stove in the kitchen as well: that is nobody's trade)
        let spot = lot.spots.iter().position(|s| matches!(s.what, SpotKind::Bench(b) if b == bench)).map(|i| i as u16);
        let f = self.lots.entry(l).or_default();
        (f.trade, f.grade, f.staff) = (trade, 0, vec![]);
        f.benches = lot.spots.iter().enumerate().filter(|(_, s)| matches!(s.what, SpotKind::Bench(_))).map(|(i, _)| (i as u16, who)).collect();
        if f.stock.slots.len() < 36 {
            let had = std::mem::replace(&mut f.stock, Bag::sized(36));
            for s in had.slots.into_iter().flatten() {
                let _ = f.stock.add(s);
            }
        }
        let title = arch::over_the_door(drawn, c).to_string();
        f.name = title.clone();
        if let (true, Some(spot)) = (who > PLAYER, spot) {
            // enough to begin with, out of their own pocket
            for (n, k) in folk::wares(trade) {
                if let Some(i) = item::by_name(n) {
                    f.stock.give(i, (*k as f32 * 0.4).ceil() as u16);
                }
            }
            f.owner = who;
            f.staff = vec![who];
            f.tended = clock.t;
            let p = &mut self.people[who as usize];
            let put = (p.coins * 0.4).min(60.0);
            p.coins -= put;
            p.role = role;
            p.post = Some(Post { town: l.0, lot: l.1, spot });
            f.coins += put + 10.0;
            f.name = format!("{}'s {title}", p.family);
            // ---- and everybody who is theirs moves in over the shop
            let taken: FxHashSet<u16> = self.mortals(l.0 as usize).filter_map(|i| self.p(i).home).filter(|h| (h.town, h.lot) == l).map(|h| h.spot).collect();
            let beds: Vec<u16> = lot.spots.iter().enumerate().filter(|(i, _)| !taken.contains(&(*i as u16))).flat_map(|(i, s)| if let SpotKind::Bed(n) = s.what { vec![i as u16; n as usize] } else { vec![] }).collect();
            let home = self.household(who);
            if beds.len() >= home.len() && self.p(who).home.is_none_or(|h| (h.town, h.lot) != l) {
                for (i, b) in home.into_iter().zip(beds) {
                    self.p_mut(i).home = Some(Post { town: l.0, lot: l.1, spot: b });
                }
            }
        }
        self.keep_hours(l.0);
        if who > PLAYER && !self.live.contains(&who) {
            self.drop_errand(who);
            self.next(who);
        }
    }
}

impl Stage {
    /// All of it at once, for whoever wants to look at it: a bench in a house that has room for one, the name over the door and the
    /// board beside it. Which lot it is now.
    pub fn fit_out(&mut self, l: Place, bench: u16) -> Option<Place> {
        let order = self.soc.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.order;
        let fit = plan::room_for(&order, bench)?;
        let role = folk::role_at(bench, plan::trade_of(&[bench], 0, 0)?);
        let idea = Idea { foreman: self.soc.hand_for(l.0 as usize, role).unwrap_or(0), work: Work::Fit, ..Default::default() };
        let (new, idea) = self.soc.take_ground(&Choice::Better { old: l, order: Order { fit: Some(fit), ..order }, idea })?;
        self.soc.begin(new, idea, vec![], vec![]);
        self.soc.labour_on(new.0, Some(new.1), 60.0);
        self.catch_up(0.0);
        Some(new)
    }
}

#[cfg(test)]
mod tests {
    use super::super::rooms::trade_of;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::history::Kind as Size;
    use crate::time::HOUR;

    /// Each of those benches makes a room the shop it is meant to, by the rule for everybody.
    #[test]
    fn a_bench_makes_the_trade() {
        for (b, t) in BENCHES {
            assert_eq!(trade_of(&[*b], 0, 0), Some(*t), "{}", BLOCKS[*b as usize].name);
            assert!(folk::role_at(*b, *t) != Role::None, "nobody works at the {}", BLOCKS[*b as usize].name);
            assert!(!serves(*t).is_empty() || matches!(*t, BARBER | POTTERY | WEAVER | SMITHY | JOINERY | BUTCHER | JEWELLER | PRESS_HOUSE | BREWERY | DAIRY | TAILOR));
        }
    }

    /// In every sort of small house there is room for an oven, with its back to a wall, and nobody is shut in by it; and by the door
    /// hangs a board, and over it a name.
    #[test]
    fn there_is_room_for_an_oven() {
        let (mut n, mut fits, mut boards) = (0, 0, 0);
        let mut drawn = [[0; 2]; 2];
        let mut none = vec![];
        let (mut took, mut worst) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
        for a in [COTTAGE, ROW_HOUSE, TOWNHOUSE, FARMHOUSE, SHACK, LONGHOUSE] {
            for c in (0..9u8).filter(|c| builds(*c, a)) {
                // (those that are drawn as they always were, and those that come from a design)
                for seed in 0..6u64 {
                    let form = if seed % 2 == 0 { 0 } else { crate::civ::guild::gene::Gene::of(c, seed * 31 + a as u64).0 };
                    let o = Order { arch: a, culture: c, tier: (ARCHES[a as usize].tier.0 + 1).min(ARCHES[a as usize].tier.1), seed: 40 + seed * 77 + c as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form, face: 0, high: 0 };
                    n += 1;
                    drawn[(form > 0) as usize][0] += 1;
                    let t0 = std::time::Instant::now();
                    let f = plan::room_for(&o, ST_OVEN);
                    (took, worst) = (took + t0.elapsed(), worst.max(t0.elapsed()));
                    let Some(f) = f else { none.push((ARCHES[a as usize].name, c, seed)); continue };
                    fits += 1;
                    drawn[(form > 0) as usize][1] += 1;
                    let (was, now) = (plan::build(&o), plan::build(&Order { fit: Some(f), ..o }));
                    let at = (f.at[0] as i32, f.at[1] as i32, f.at[2] as i32);
                    assert_eq!(id(now.c.get(at.0, at.1, at.2)), ST_OVEN);
                    // one block, and what hangs by the door: the rest is as it was
                    let other = (-now.c.below..now.c.h).flat_map(|y| (0..now.c.d).flat_map(move |z| (0..now.c.w).map(move |x| (x, y, z)))).filter(|p| was.c.get(p.0, p.1, p.2) != now.c.get(p.0, p.1, p.2)).count();
                    assert_eq!(other, 1, "{} of {c}", ARCHES[a as usize].name);
                    let hung = now.c.props.len() - was.c.props.len();
                    assert!(hung <= 1 && now.c.marks.iter().any(|m| m.kind == crate::civ::canvas::MarkKind::Sign), "{hung} more things in a {} of {c}", ARCHES[a as usize].name);
                    boards += hung;
                    assert!(crate::civ::ways::unreached(&now.c) <= crate::civ::ways::unreached(&was.c));
                    // however shabby the house gets, the oven stays where it is
                    let old = plan::build(&Order { fit: Some(f), wear: 30, ..o });
                    assert_eq!(id(old.c.get(at.0, at.1, at.2)), ST_OVEN);
                }
            }
        }
        eprintln!("as before, and from a design: {drawn:?}; none in {none:?}");
        eprintln!("room in {fits} of {n}, a board by the door of {boards}; {:?} to look at one, {worst:?} at worst", took / n as u32);
        assert!(fits * 10 > n * 8 && boards * 10 > fits * 8, "{fits} of {n}, {boards} boards");
    }

    /// A village without a baker, a cottage that stands empty, and somebody with nothing to do. A few days later there is bread.
    #[test]
    fn a_village_gets_a_baker() {
        let mut s = world(5);
        let bakery = |s: &Society, ti: usize| (0..s.land.towns[ti].lots.len() as u16).map(|l| (ti as u16, l)).filter(|l| s.land.stands(*l) && s.arch(*l) == BAKERY).collect::<Vec<_>>();
        let clock = s.clock;
        // (the one with the most room: bread is not all that is missing, and who comes first has the first house)
        let ti = (0..s.towns.len()).filter(|t| s.land.towns[*t].kind == Size::Village && s.land.towns[*t].culture < 9 && s.towns[*t].folk.len() > 34 && !s.standing_empty(*t).is_empty() && s.hand_for(*t, Role::Baker).is_some()).max_by_key(|t| (s.standing_empty(*t).len(), usize::MAX - *t)).expect("such a village");
        // the bakery has burned down, and the baker has gone to live with his daughter
        let daughter = s.towns[ti].folk.iter().copied().filter(|i| s.p(*i).home.is_some_and(|h| s.arch((h.town, h.lot)) != BAKERY)).min().expect("somebody with a roof");
        for l in bakery(&s, ti) {
            for i in s.lots[&l].staff.clone() {
                s.leave_post(i);
                s.p_mut(i).home = s.p(daughter).home;
                s.p_mut(i).role = Role::Explorer;
            }
            s.land.gone.lock().insert(l);
            for v in &mut s.towns[ti].uses { v.retain(|x| *x != l.1); }
            s.lots.remove(&l);
        }
        assert!(bakery(&s, ti).is_empty());
        let (empty, name) = (s.standing_empty(ti), s.land.history.places[ti].name.clone());
        eprintln!("{name}, {} people, {} houses empty; wanted: {:?}", s.towns[ti].folk.len(), empty.len(), s.wants(ti).iter().take(6).map(|w| (ARCHES[w.arch as usize].name, (w.score * 100.0) as i32)).collect::<Vec<_>>());
        let from = s.clock.t;
        let mut opened = None;
        // (in a house that stood empty, or in one that is put up for it. What is baked elsewhere is dear for as long as nobody bakes here, or
        // whoever has the next empty house might as well keep cows)
        let bread = super::super::item::goods(crate::world::props::p::BREAD);
        for h in 1..24 * 24 {
            if h % 6 == 1 {
                s.towns[ti].market.good(bread).price = 4.0 * super::super::item::def(bread).value;
            }
            s.advance(from + h as f64 * HOUR);
            if let Some(l) = bakery(&s, ti).first().copied().filter(|l| s.lots.get(l).is_some_and(|f| !f.staff.is_empty())) {
                opened = Some((l, h));
                break;
            }
        }
        // (whatever else was missing has come as well, one thing after another)
        let all: Vec<_> = (0..s.land.towns[ti].lots.len() as u16).map(|l| (ti as u16, l)).filter(|l| s.land.stands(*l) && s.land.towns[ti].lots[l.1 as usize].order.fit.is_some()).map(|l| (s.lots[&l].name.clone(), s.lots[&l].staff.len(), s.lots[&l].calls)).collect();
        eprintln!("opened in houses that stood empty: {all:?}");
        let mut kinds: Vec<u16> = (0..s.land.towns[ti].lots.len() as u16).map(|l| (ti as u16, l)).filter(|l| s.land.stands(*l) && s.land.towns[ti].lots[l.1 as usize].order.fit.is_some()).map(|l| s.arch(l)).collect();
        kinds.sort_unstable();
        assert!(kinds.windows(2).all(|k| k[0] != k[1]), "one of each is enough for a village");
        let (l, h) = opened.unwrap_or_else(|| {
            let bread = s.wants(ti).into_iter().find(|w| arch::kin(w.arch) == BAKERY).map(|w| w.score);
            let sites: Vec<_> = s.towns[ti].sites.iter().map(|q| (q.work, q.done, s.name(q.foreman))).collect();
            panic!("nobody bakes: wanted {bread:?}, {} houses empty, {:?} could do it, {sites:?}", s.standing_empty(ti).len(), s.hand_for(ti, Role::Baker).map(|i| s.name(i)))
        });
        let f = &s.lots[&l];
        let lot = &s.land.towns[ti].lots[l.1 as usize];
        eprintln!("after {h} hours: {}, in what was a {}, {}; kept by {}", f.name, ARCHES[lot.order.arch as usize].name, super::super::hours::board(f), s.name(f.owner));
        assert!(lot.order.fit.is_some_and(|q| q.bench == ST_OVEN) && ARCHES[lot.order.arch as usize].cat == Cat::Home, "in an empty house, and not on new ground");
        let who = f.owner;
        assert!(s.p(who).role == Role::Baker && s.p(who).post.is_some_and(|p| (p.town, p.lot) == l && s.spot(l, p.spot).is_some_and(|q| q.what == SpotKind::Bench(ST_OVEN))));
        assert!(f.name.contains(&s.p(who).family) && f.trade == BAKERY && f.open.0 < 8.0 && f.open != (0.0, 24.0), "{} {:?}", f.name, f.open);
        assert!(s.towns[ti].uses[super::super::mind::Goal::Eat as usize].contains(&l.1) && !s.barred(l) | !s.keeps_open(l, s.clock.t) | !s.attended(l));
        // and it bakes: within two days somebody has been at the oven, and somebody has bought something
        let t = s.clock.t;
        let mut worked = false;
        for k in 1..48 {
            s.advance(t + k as f64 * HOUR);
            worked |= s.errands[who as usize].as_ref().is_some_and(|e| e.goal == super::super::mind::Goal::Work && e.lot == Some(l) && e.arrive <= s.clock.t);
        }
        let f = &s.lots[&l];
        eprintln!("two days later {} callers, {:.0} in the till", f.calls, f.coins);
        assert!(worked && f.calls > 0, "worked {worked}, {} callers", f.calls);
        let _ = clock;
        // ---- put away and opened again, it is what it was
        let b = crate::civ::atlas::write(&crate::civ::atlas::Survey::of(&s.land)).expect("written");
        let (towns, _) = crate::civ::atlas::read(&b).expect("read");
        assert_eq!(towns[ti].lots[l.1 as usize].order.fit, s.land.towns[ti].lots[l.1 as usize].order.fit);
        assert_eq!(towns[ti].lots[l.1 as usize].order.works_as(), BAKERY);
    }

    /// The same where somebody can see it: in by the door, stood where it is to stand from in front of it, a board on the wall outside.
    #[test]
    fn an_oven_is_carried_in_by_hand() {
        use super::super::mind::{Errand, Goal};
        use super::super::live::{Stay, Step};
        use super::super::stage::Event;
        use crate::world::chunk::Store;
        use crate::world::gen::Generator;
        use glam::Vec3;
        let mut s = world(5);
        let t = s.clock.t;
        s.advance(t + 3.0 * HOUR);
        let (ti, l, fit) = (0..s.towns.len())
            .filter(|t| s.land.towns[*t].kind == Size::Village && s.land.towns[*t].culture < 9 && s.hand_for(*t, Role::Baker).is_some())
            .find_map(|t| s.standing_empty(t).into_iter().filter(|l| s.land.towns[t].lots[*l as usize].arch().cat == Cat::Home).find_map(|l| plan::room_for(&s.land.towns[t].lots[l as usize].order, ST_OVEN).map(|f| (t, l, f))))
            .expect("an empty house with room for an oven");
        let who = s.hand_for(ti, Role::Baker).expect("looked");
        let lot = s.land.towns[ti].lots[l as usize].clone();
        let (w, d) = lot.stand.span();
        let mid = Vec3::new((lot.stand.x + w / 2) as f32, lot.stand.y as f32 + 1.0, (lot.stand.z + d / 2) as f32);
        let store = std::sync::Arc::new(Store::default());
        let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        for cx in (mid.x as i32 >> 5) - 2..=(mid.x as i32 >> 5) + 2 {
            for cz in (mid.z as i32 >> 5) - 2..=(mid.z as i32 >> 5) + 2 {
                store.insert(gen.column(cx, cz));
            }
        }
        let mut st = Stage::new(s, store);
        st.most = 4;
        (st.you.here, st.you.pos) = (true, Vec3::from(st.soc.entry((ti as u16, l))) + Vec3::Y);
        let idea = Idea { why: "there is no bread".into(), foreman: who, work: Work::Fit, ..Default::default() };
        st.soc.decide(Choice::Better { old: (ti as u16, l), order: Order { fit: Some(fit), ..lot.order }, idea });
        let you = st.you.pos;
        let mut steps = 0;
        let mut said: Vec<String> = vec![];
        let mut step = |st: &mut Stage, n: usize| {
            for _ in 0..n {
                st.you.pos = you;
                st.time += 0.05;
                st.sit_in(0.05);
                st.catch_up(0.05);
                said.extend(st.events.iter().filter_map(|e| if let Event::Toast(_, t) = e { Some(t.clone()) } else { None }));
                steps += 1;
            }
        };
        step(&mut st, 4);
        let site = st.soc.towns[ti].sites.iter().find(|s| s.work == Work::Fit).cloned().expect("somebody means to");
        let new = (ti as u16, site.lot);
        assert!(st.soc.land.stands((ti as u16, l)) && !st.soc.land.stands(new), "nothing has been pulled down for it");
        assert_eq!(st.soc.land.rising.read()[&new].cells.len(), 1, "one oven");
        assert!(st.soc.moment(who).sites && st.soc.moment(who).handy > 0.9, "they know what they are going to do today");
        let at = st.soc.land.rising.read()[&new].cells[0].0;
        assert_ne!(st.store.get(at[0], at[1], at[2]).map(id), Some(ST_OVEN));
        // (put away overnight and taken up again, it is still one oven and one board)
        let mut v = st.soc.towns[ti].sites.clone();
        v.iter_mut().for_each(|s| s.put_away(st.soc.land.rising.read().get(&(ti as u16, s.lot))));
        st.soc.towns[ti].sites = v;
        st.soc.raise_sites();
        {
            let r = st.soc.land.rising.read();
            assert!(r[&new].cells.len() == 1 && r[&new].kit.len() == 1 && !r[&new].laid[0], "{} blocks and {} things", r[&new].cells.len(), r[&new].kit.len());
        }
        // ---- in the street, on the way there with it
        st.soc.drop_errand(who);
        let (e, clock) = (st.soc.entry(new), st.soc.clock);
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Build, lot: Some(new), spot: u16::MAX, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 3.0 * HOUR, from: e, to: e, why: "there is no bread".into(), task: 0, haste: false });
        st.embody(who);
        let from = { let store = st.store.clone(); st.space.beside(&store, Vec3::from(e), 6, |q| -(q - Vec3::from(e)).length()).unwrap_or(Vec3::from(e)) };
        if let Some(a) = st.get_mut(who) {
            a.anchored = false;
            a.pos = from;
            a.plan.clear();
            a.plan.push_back(Step::Stay(Stay::Build));
        }
        let mut stood = None;
        let mut had = false;
        for _ in 0..4000 {
            step(&mut st, 1);
            had |= st.get(who).is_some_and(|a| a.hold[1] == ST_OVEN);
            if st.store.get(at[0], at[1], at[2]).map(id) == Some(ST_OVEN) {
                stood = st.get(who).map(|a| a.pos);
                break;
            }
        }
        let p = stood.expect("it never got there");
        let c = Vec3::new(at[0] as f32 + 0.5, at[1] as f32, at[2] as f32 + 0.5);
        assert!(had, "carried");
        assert!((p - c).length() < 2.2 && p.x > lot.stand.x as f32 && p.z > lot.stand.z as f32 && p.x < (lot.stand.x + w) as f32 && p.z < (lot.stand.z + d) as f32, "from in front of it, indoors: {p} for {c}");
        step(&mut st, 40);
        assert!(st.soc.land.stands(new) && !st.soc.land.stands((ti as u16, l)) && st.soc.towns[ti].sites.is_empty());
        let f = &st.soc.lots[&new];
        eprintln!("{} after {:.0} seconds, {}", f.name, steps as f32 * 0.05, super::super::hours::board(f));
        assert!(f.owner == who && st.soc.p(who).role == Role::Baker);
        let board = |q: &crate::world::props::Prop| q.kind == crate::world::props::p::DOOR_BOARD;
        let drawn = st.soc.land.raise(new.0, new.1).props().into_iter().find(board).expect("there is a wall for a board beside the door");
        assert!(st.store.col(drawn.pos[0] as i32 >> 5, drawn.pos[2] as i32 >> 5).is_some_and(|c| c.read().props.iter().any(|q| board(q) && q.pos == drawn.pos)), "and there it hangs");
        assert!(st.board_of(new).is_some());
        assert!(said.iter().any(|t| t.contains(&f.name)), "and somebody has noticed: {said:?}");
    }

    /// And if somebody else puts a bench into another man's house, the shop is his whose house it is; his own stove makes no cook of him.
    #[test]
    fn it_is_theirs_whoever_brought_it() {
        use crate::world::chunk::Store;
        use crate::world::gen::Generator;
        let s = world(5);
        let clock = s.clock;
        // a house of somebody's who has no trade, with a stove or a workbench of its own in it
        let (l, own, fit) = s
            .lots
            .iter()
            .filter(|(l, f)| s.land.stands(**l) && f.owner > PLAYER && s.p(f.owner).post.is_none() && s.p(f.owner).adult(&clock) && s.able(f.owner) && ARCHES[s.drawn(**l) as usize].cat == Cat::Home)
            .filter(|(l, _)| !too_large(&s.land.towns[l.0 as usize].lots[l.1 as usize]))
            .filter_map(|(l, _)| {
                let lot = &s.land.towns[l.0 as usize].lots[l.1 as usize];
                let own = lot.spots.iter().find_map(|q| if let SpotKind::Bench(b) = q.what { Some((q.at.map(|v| v.floor() as i32), b)) } else { None })?;
                Some((*l, own, plan::room_for(&lot.order, ST_WHEEL)?))
            })
            .min_by_key(|v| v.0)
            .expect("such a house");
        let lot = s.land.towns[l.0 as usize].lots[l.1 as usize].clone();
        let owner = s.lots[&l].owner;
        let store = std::sync::Arc::new(Store::default());
        let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        for cx in (lot.stand.x >> 5) - 1..=(lot.stand.x >> 5) + 2 {
            for cz in (lot.stand.z >> 5) - 1..=(lot.stand.z >> 5) + 2 {
                store.insert(gen.column(cx, cz));
            }
        }
        let mut st = Stage::new(s, store);
        assert_eq!(st.reckon((own.0[0], own.0[1], own.0[2])), None, "their own {} is nobody's trade", BLOCKS[own.1 as usize].name);
        assert!(st.soc.land.stands(l));
        let (x, z) = lot.stand.cell(fit.at[0] as i32, fit.at[2] as i32);
        let at = (x, fit.at[1] as i32 + lot.stand.y, z);
        super::super::space::put(&st.store, at.0, at.1, at.2, crate::civ::canvas::rotate(st_of_bench(&fit), lot.stand.rot));
        let says = st.reckon(at).expect("it is a pottery now");
        let new = st.soc.land.lot_at(x, z).expect("it still stands");
        let f = &st.soc.lots[&new];
        eprintln!("{says} {} {}", f.name, super::super::hours::board(f));
        assert!(new != l && st.soc.arch(new) == POTTERY && f.owner == owner && says.contains(&f.name));
        assert!(st.soc.p(owner).role == Role::Potter && st.soc.p(owner).post.is_some_and(|p| (p.town, p.lot) == new));
        assert_eq!(st.soc.land.towns[new.0 as usize].lots[new.1 as usize].order.fit, Some(fit), "where it was put, and facing as it was put");
        assert_eq!(st.reckon(at), None, "and only once");
    }

    /// A house into which somebody is on the way with an oven is not for sale. Where it has been sold all the same, in a world from
    /// before anybody thought of that, the oven stays there and the house is the player's.
    #[test]
    fn nobody_buys_it_from_under_them() {
        let mut s = world(5);
        (s.people[PLAYER as usize].died, s.people[PLAYER as usize].coins) = (None, 5000.0);
        let (ti, l, fit) = (0..s.towns.len())
            .filter(|t| s.land.towns[*t].culture < HUSK && s.hand_for(*t, Role::Baker).is_some())
            .find_map(|t| {
                let sale = s.homes_for_sale(t as u16);
                s.standing_empty(t).into_iter().filter(|l| sale.iter().any(|h| h.0 == *l)).find_map(|l| plan::room_for(&s.land.towns[t].lots[l as usize].order, ST_OVEN).map(|f| (t, l, f)))
            })
            .expect("an empty house with room for an oven");
        let old = (ti as u16, l);
        let who = s.hand_for(ti, Role::Baker).expect("looked");
        let lot = s.land.towns[ti].lots[l as usize].clone();
        s.decide(Choice::Better { old, order: Order { fit: Some(fit), ..lot.order }, idea: Idea { foreman: who, work: Work::Fit, ..Default::default() } });
        let new = (old.0, s.towns[ti].sites.iter().find(|q| q.work == Work::Fit).expect("somebody means to").lot);
        assert!(s.land.stands(old) && !s.homes_for_sale(old.0).iter().any(|h| h.0 == l), "it stands there, and is not on the market");
        assert!(s.buy_home(PLAYER, old).is_err() && s.buy_firm(PLAYER, old).is_err() && s.p(PLAYER).coins == 5000.0);
        // ---- it has been bought before anybody thought of that
        let spot = lot.spots.iter().position(|q| matches!(q.what, SpotKind::Bed(_))).expect("a bed") as u16;
        s.lots.entry(old).or_default().owner = PLAYER;
        s.p_mut(PLAYER).home = Some(Post { town: old.0, lot: l, spot });
        s.labour_on(old.0, Some(new.1), 60.0);
        assert!(s.towns[ti].sites.iter().all(|q| q.lot != new.1), "there is nothing left to do there");
        assert!(s.land.stands(old) && !s.land.stands(new) && s.lots[&old].owner == PLAYER && s.p(who).post.is_none());
    }

    /// A bench in the house of somebody who works elsewhere: the house is theirs still, a hand is found for that bench and not for the
    /// stove, and the player, who lives with them, goes on living there. Whoever has moved to another town has left theirs behind.
    #[test]
    fn whose_it_is_when_they_have_other_things_to_do() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let clock = s.clock;
        // two houses in one place, and hands enough
        let idle = |s: &Society, t: usize| -> Vec<Id> { s.towns[t].folk.iter().copied().filter(|i| { let p = s.p(*i); p.post.is_none() && p.partner == 0 && (18.0..60.0).contains(&p.age(&clock)) && p.role != Role::Stock }).collect() };
        let (ti, two) = (0..s.towns.len())
            .filter(|t| s.land.towns[*t].culture < HUSK && idle(&s, *t).len() > 5)
            .find_map(|t| {
                let v: Vec<(u16, Fit)> = (0..s.land.towns[t].lots.len() as u16)
                    .filter(|l| {
                        let k = (t as u16, *l);
                        let lot = &s.land.towns[t].lots[*l as usize];
                        s.land.stands(k) && lot.arch().cat == Cat::Home && !too_large(lot) && s.lots.get(&k).is_some_and(|f| f.owner > PLAYER && s.p(f.owner).home.is_some_and(|h| (h.town, h.lot) == k) && s.p(f.owner).post.is_some_and(|w| w.lot != *l))
                    })
                    .filter_map(|l| plan::room_for(&s.land.towns[t].lots[l as usize].order, ST_WHEEL).map(|f| (l, f)))
                    .take(2)
                    .collect();
                (v.len() == 2).then_some((t, v))
            })
            .expect("two families whose head has work");
        for i in idle(&s, ti) {
            s.p_mut(i).role = Role::None;
        }
        // (there is no other place to be had)
        s.lots.iter_mut().filter(|(k, f)| k.0 as usize == ti && f.staff.is_empty()).for_each(|(_, f)| f.staff.push(0));
        for (n, (l, fit)) in two.into_iter().enumerate() {
            let old = (ti as u16, l);
            let owner = s.lots[&old].owner;
            let (home, post) = (s.p(owner).home, s.p(owner).post);
            if n == 0 {
                (s.p_mut(PLAYER).home, s.p_mut(PLAYER).post) = (home, Some(Post { town: old.0, lot: l, spot: u16::MAX }));
            } else {
                let far = (0..s.towns.len()).find(|t| *t != ti && !s.towns[*t].folk.is_empty()).expect("another town");
                s.leave_post(owner);
                s.towns[ti].folk.retain(|i| *i != owner);
                s.towns[far].folk.push(owner);
                (s.p_mut(owner).town, s.p_mut(owner).home) = (far as u16, None);
            }
            s.turn_over(old, fit).expect("it is a pottery now");
            let new = (old.0, s.land.towns[ti].lots.len() as u16 - 1);
            assert!(s.land.stands(new) && !s.land.stands(old) && s.arch(new) == POTTERY);
            assert!(s.lots[&new].staff.is_empty(), "it is nobody's trade as yet");
            if n == 0 {
                assert_eq!(s.p(owner).post, post, "who has a post has it still");
                assert!([s.p(PLAYER).home, s.p(PLAYER).post].iter().all(|h| h.is_some_and(|h| (h.town, h.lot) == new)), "the player lives there, and works there");
            } else {
                assert!(s.p(owner).post.is_none(), "from another town they cannot come to work");
            }
            s.vacancies(ti);
            let f = &s.lots[&new];
            let who = f.staff.first().copied().expect("nobody was found");
            assert!(s.p(who).role == Role::Potter && s.p(who).post.is_some_and(|q| s.spot(new, q.spot).is_some_and(|q| q.what == SpotKind::Bench(ST_WHEEL))), "at the bench that was brought");
            assert_eq!(f.owner, if n == 0 { owner } else { who });
        }
    }

    /// A bench in one flat is a bench in one flat: it makes no carpenter's of the whole house, and the caretaker has their place still.
    #[test]
    fn a_bench_in_a_flat_is_only_a_bench() {
        use crate::world::chunk::Store;
        use crate::world::gen::Generator;
        let s = world(5);
        let mut v: Vec<Place> = s.lots.iter().filter(|(l, f)| s.land.stands(**l) && f.owner > PLAYER && !f.staff.is_empty() && matches!(s.arch(**l), TENEMENT | APARTMENTS | LODGING)).map(|(l, _)| *l).collect();
        v.sort_unstable();
        let (l, fit) = v.into_iter().find_map(|l| plan::room_for(&s.land.towns[l.0 as usize].lots[l.1 as usize].order, ST_WORKBENCH).map(|f| (l, f))).expect("a house of flats with room for a workbench");
        let lot = s.land.towns[l.0 as usize].lots[l.1 as usize].clone();
        let (was, staff) = (s.arch(l), s.lots[&l].staff.clone());
        let store = std::sync::Arc::new(Store::default());
        let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        for cx in (lot.stand.x >> 5) - 1..=(lot.stand.x >> 5) + 2 {
            for cz in (lot.stand.z >> 5) - 1..=(lot.stand.z >> 5) + 2 {
                store.insert(gen.column(cx, cz));
            }
        }
        let mut st = Stage::new(s, store);
        let (x, z) = lot.stand.cell(fit.at[0] as i32, fit.at[2] as i32);
        let at = (x, fit.at[1] as i32 + lot.stand.y, z);
        super::super::space::put(&st.store, at.0, at.1, at.2, crate::civ::canvas::rotate(st_of_bench(&fit), lot.stand.rot));
        assert_eq!(st.reckon(at), None);
        assert!(st.soc.land.stands(l) && st.soc.arch(l) == was && st.soc.lots[&l].staff == staff);
    }
    fn st_of_bench(f: &Fit) -> State {
        crate::world::block::st(f.bench, f.dir as u16)
    }
}
