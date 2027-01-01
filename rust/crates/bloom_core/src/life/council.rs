//! What a place wants, and what it decides to do about it.
//!
//! Nobody hands out a programme. People go looking for a baker and come home hungry, sleep three to a bed,
//! pay twice what bread is worth, bury somebody and have nowhere to do it. All of that is felt, and in every
//! place that has a pair of hands to spare somebody weighs it up. Three small networks answer to one another,
//! one set to a people: the council says what is wanted most, the surveyor which of the places it could go is
//! the best, and the eye (`build`) which of the drawings one would care to walk past for forty years. Weeks
//! later they learn what became of it.

use super::build::{self, Idea, Place, Site, Work};
use super::item::{self, *};
use super::mind::{Goal, NG};
use super::person::{Id, *};
use super::society::*;
use super::yard::{self, *};
use crate::civ::arch::{self, *};
use crate::civ::growth::{self, Draft, Hint, GROUND};
use crate::civ::history::{Kind as Size, Settlement};
use crate::civ::plan::{self, Order};
use crate::civ::style::*;
use crate::civ::terms::Terms;
use crate::civ::town::{SpotKind, LATER, NEEDS};
use crate::world::genesis::Genesis;
use crate::nn::Mlp;
use crate::rng::Rng;
use crate::time::DAY;
use crate::world::block::{self, *};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// How many things the council weighs about each kind of building.
pub const MINDS: usize = 13;
/// What they are, for whoever is looking over the council's shoulder.
pub const MINDFUL: [&str; MINDS] = ["ought to have", "no beds", "asked for", "dear", "idle hands", "fear", "spirit", "cost", "found", "pride", "none yet", "the head's bent", "just built one"];
/// And what the surveyor notices about a place.
pub const NOTICED: [&str; PLACES] = ["near the middle", "suits the quarter", "level", "another near", "homes round it", "water", "a good street", "right purse", "smoke", "new lane", "near what matters", "green", "a home", "a trade", "a workshop", "for everybody", "a farm"];
/// How many things the surveyor weighs about each place: the ground, and what sort of building it is for.
pub const PLACES: usize = GROUND + 5;

/// Something a place could do with.
#[derive(Clone, Debug)]
pub struct Want {
    pub arch: u16,
    pub score: f32,
    pub x: [f32; MINDS],
    pub why: String,
    /// how much of the score is somebody's word, and not the network's
    pub moved: f32,
}

/// A decision, and what everybody thought at the time, kept until it is clear whether it was a good one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trial {
    pub lot: u16,
    pub opened: f64,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
}

/// What has been decided on and not yet begun.
#[derive(Clone)]
pub enum Choice {
    /// a plot that was set aside, and one of the designs for it
    Plot { town: u16, lot: u16, idea: Idea },
    /// new ground
    Ground { town: u16, draft: Box<Draft>, idea: Idea },
    /// something better where something stands
    Better { old: Place, order: Order, idea: Idea },
}
impl Choice {
    pub fn town(&self) -> u16 {
        match self { Choice::Plot { town, .. } | Choice::Ground { town, .. } => *town, Choice::Better { old, .. } => old.0 }
    }
}

fn taught(size: &[usize], seed: u64, rounds: usize, right: fn(&[f32]) -> f32) -> Mlp {
    let mut n = Mlp::new(size, seed);
    let mut r = Rng::new(seed ^ 0xC0C);
    for _ in 0..rounds {
        // most things are of no account most of the time
        let x: Vec<f32> = (0..size[0]).map(|_| if r.chance(0.45) { 0.0 } else { r.f32() }).collect();
        n.teach(&x, right(&x), 0.03);
    }
    n
}
/// Common sense about what to build, before anybody has learned better.
fn prudent(x: &[f32]) -> f32 {
    0.75 * x[0] + 1.75 * x[1] + 0.55 * x[2] + 0.40 * x[3] + 0.22 * x[4] + 0.75 * x[5] + 0.25 * x[6] - 0.55 * x[7] + 0.45 * x[8] + 0.22 * x[9] + 0.20 * x[10] + 0.28 * x[11] - 0.60 * x[12]
}
/// And about where.
fn sited(x: &[f32]) -> f32 {
    let (home, trade, work, civic, farm) = (x[GROUND], x[GROUND + 1], x[GROUND + 2], x[GROUND + 3], x[GROUND + 4]);
    0.35 * x[1] + 0.25 * x[2] - 0.35 * x[3] * (1.0 - home) + 0.18 * x[7] - 0.10 * x[9] + 0.40 * x[10]
        + home * (0.20 * x[4] - 0.35 * x[8] + 0.12 * x[11] + 0.08 * x[5])
        + trade * (0.25 * x[0] + 0.25 * x[4] + 0.22 * x[6])
        + work * (0.18 * (1.0 - x[4]) + 0.15 * x[5] + 0.10 * x[8])
        + civic * (0.30 * x[0] + 0.20 * x[6])
        + farm * (0.30 * (1.0 - x[0]) + 0.20 * x[11])
}
pub fn council(seed: u64) -> Mlp {
    taught(&[MINDS, 18, 10, 1], seed, 6000, prudent)
}
pub fn surveyor(seed: u64) -> Mlp {
    taught(&[PLACES, 18, 10, 1], seed, 7000, sited)
}

/// From here on two places have agreed to buy from one another; from here down nobody drives a cart to the other's gate.
pub const AGREED: f32 = 0.25;
pub const FOES: f32 = -0.35;

/// Everything there is to weigh about a place for one kind of building.
pub fn placed(d: &Draft) -> [f32; PLACES] {
    let mut x = [0.0; PLACES];
    x[..GROUND].copy_from_slice(&d.x);
    let k = match ARCHES[d.order.arch as usize].cat {
        Cat::Home => 0,
        Cat::Shop | Cat::Table | Cat::Play => 1,
        Cat::Craft | Cat::Works => 2,
        Cat::Farm => 4,
        _ => 3,
    };
    x[GROUND + k] = 1.0;
    x
}

/// Wants a building could meet, and nothing else could.
fn asks(g: Goal) -> bool {
    matches!(g, Goal::Eat | Goal::Drinkup | Goal::Fun | Goal::Read | Goal::Worship | Goal::Learn | Goal::Play | Goal::Shop | Goal::Arm | Goal::Heal | Goal::Wash | Goal::Mourn | Goal::Drink)
}

/// How many heads make a hamlet into a village and a village into a town: as many as the history of this world would have said (`terms`).
pub fn size_for(people: usize, now: Size, w: &Genesis) -> Size {
    let (hamlet, village, town) = if w.plans > 0 { let h = Terms::of(w).heads; (8, h[2].0 as usize * 9 / 10, h[1].0 as usize * 9 / 10) } else { (7, 26, 78) };
    match now {
        Size::Outpost if people >= hamlet => Size::Hamlet,
        Size::Hamlet if people >= village => Size::Village,
        Size::Village if people >= town => Size::Town,
        k => k,
    }
}

/// A morning's walk round a place to find somewhere for something, and everything one has to know for it, so
/// that it can be done while everybody else goes on with what they were doing.
struct Look {
    ti: usize,
    a: u16,
    tier: Option<f32>,
    idea: Idea,
    seed: u64,
    pull: Vec<(f32, f32, f32)>,
    now: Settlement,
    map: std::sync::Arc<crate::world::map::Map>,
    land: std::sync::Arc<crate::civ::land::Land>,
    t: std::sync::Arc<crate::civ::town::Town>,
    surveyor: Mlp,
    eye: Mlp,
    mine: rustc_hash::FxHashSet<(i32, i32)>,
    rooms: Vec<(i32, i32, i32, i32)>,
}

impl Look {
    fn round(&self) -> Option<Choice> {
        let barred = |x: i32, z: i32| self.mine.contains(&(x >> 2, z >> 2)) || self.rooms.iter().any(|q| x >= q.0 && z >= q.1 && x <= q.2 && z <= q.3) || self.land.neighbour(self.ti as u16, x, z);
        let road = |x: i32, z: i32| self.land.high_road(x, z);
        let v = growth::drafts(&self.map, &self.now, &self.t, self.a, &Hint { pull: &self.pull, barred: &barred, road: &road, tier: self.tier, most: 7 }, self.seed);
        let mut ranked: Vec<(f32, usize)> = v.iter().enumerate().map(|(i, d)| (self.surveyor.run(&placed(d)), i)).collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        // the likeliest three are drawn out in full, and looked at
        let mut r = Rng::new(self.seed ^ 0x100C);
        let mut best: Option<(f32, usize, f32)> = None;
        let home = ARCHES[self.a as usize].cat == Cat::Home;
        for (n, (s, i)) in ranked.into_iter().enumerate() {
            if n >= 3 && best.is_some() {
                break;
            }
            // (some houses are drawn with no room for a bed in them. Whoever has none is not helped by those, however well they
            // would look there)
            if home && crate::civ::town::inspect(&v[i].order, v[i].stand).beds_for_locals() == 0 {
                continue;
            }
            let looks = self.eye.run(&build::regard(&plan::build(&v[i].order), &build::street_colours(&self.t, &v[i].stand)));
            let q = s + looks * 0.45 + r.range(0.0, 0.05);
            if best.is_none_or(|b| q > b.0) {
                best = Some((q, i, looks));
            }
        }
        best.map(|(_, i, looks)| Choice::Ground { town: self.ti as u16, idea: Idea { looks, y: placed(&v[i]).to_vec(), ..self.idea.clone() }, draft: Box::new(v[i].clone()) })
    }
}

impl Society {
    /// A settlement as it is today, and not as the chronicle has it.
    pub fn now(&self, ti: usize) -> Settlement {
        let s = &self.land.history.places[ti];
        let t = &self.land.towns[ti];
        Settlement { kind: t.kind, wealth: t.wealth, people: self.souls(ti) as u32, ..s.clone() }
    }

    /// Somebody looked for somewhere to do this and there was nowhere.
    pub(super) fn unmet(&mut self, id: Id, g: Goal) {
        if !asks(g) || id <= PLAYER {
            return;
        }
        let ti = self.p(id).town as usize;
        // (somewhere that is shut, or that they have not heard of, is a different sort of trouble)
        let any = self.towns[ti].uses.get(g as usize).is_some_and(|v| !v.is_empty());
        let v = &mut self.towns[ti].lack;
        v.resize(NG, 0.0);
        v[g as usize] += if any { 0.12 } else { 1.0 };
    }

    /// Whoever has the say: the mayor or the ruler, or failing that whoever is most looked up to.
    pub fn head_of(&self, ti: usize) -> Id {
        let clock = self.clock;
        self.mortals(ti).find(|i| matches!(self.p(*i).role, Role::Ruler | Role::Mayor)).or_else(|| self.mortals(ti).filter(|i| self.p(*i).adult(&clock)).max_by(|a, b| { let s = |i: Id| { let p = self.p(i); p.skill(Skill::Talk) * 3.0 + p.coins.max(1.0).ln() * 0.3 + p.age(&clock) * 0.01 }; s(*a).total_cmp(&s(*b)) })).unwrap_or(0)
    }

    /// Everything the place could do with, most wanted first.
    pub fn wants(&self, ti: usize) -> Vec<Want> {
        let t = &self.land.towns[ti];
        let st = &self.towns[ti];
        let clock = self.clock;
        let c = t.culture;
        let people = self.souls(ti) as u32;
        let n = people.max(1) as f32;
        let mut have: FxHashMap<u16, f32> = FxHashMap::default();
        let (mut beds, mut taken) = (0u32, FxHashMap::<u16, u32>::default());
        for (li, l) in t.lots.iter().enumerate() {
            let there = self.land.stands((ti as u16, li as u16));
            if there || st.sites.iter().any(|s| s.lot == li as u16) {
                *have.entry(l.order.works_as()).or_insert(0.0) += 1.0;
                if there && arch::kin(l.order.arch) != CAMP && !self.is_your_lot((ti as u16, li as u16)) { beds += l.beds_for_locals() }
            }
        }
        let had = |a: u16| -> f32 { have.iter().filter(|(k, _)| **k == a || a < PLAIN as u16 && arch::kin(**k) == a).map(|v| *v.1).sum() };
        let (mut roofless, mut elsewhere, mut idle, mut spirit, mut young) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for i in self.mortals(ti) {
            let p = self.p(i);
            match p.home {
                // (whoever has their bed in another town, or under the player's own roof, takes none here and wants none)
                Some(h) if h.town as usize != ti || self.is_your_lot((h.town, h.lot)) => elsewhere += 1.0,
                Some(h) if arch::kin(t.lots[h.lot as usize].order.arch) != CAMP => *taken.entry(h.lot).or_insert(0) += 1,
                _ => roofless += 1.0,
            }
            let grown = p.adult(&clock);
            idle += (grown && p.post.is_none() && matches!(p.role, Role::None | Role::Labourer | Role::Beggar | Role::Wanderer) && p.age(&clock) < 64.0) as u8 as f32;
            spirit += (0.6 - p.need.purpose).max(0.0);
            young += (!grown) as u8 as f32;
        }
        // three to a bed is as good as nowhere to sleep
        let crowded: f32 = taken.iter().map(|(l, k)| k.saturating_sub(t.lots.get(*l as usize).map_or(0, |l| l.beds_for_locals().max(1))) as f32).sum();
        let spare = beds as f32 - (n - roofless - elsewhere);
        let tight = ((roofless + crowded * 0.7 - spare.max(0.0) * 0.2).max(0.0) / n * 4.0 + (1.0 - spare / (n * 0.12).max(2.0)).max(0.0) * 0.45).min(1.0);
        let lack = |a: u16| -> f32 { serves(a).iter().map(|g| st.lack.get(*g as usize).copied().unwrap_or(0.0)).fold(0.0, f32::max) / (n * 0.25).max(3.0) };
        let head = self.p(self.head_of(ti)).nature().temper;
        let dear: FxHashMap<u16, f32> = st.market.goods.iter().map(|(i, g)| (*i, (g.price / item::def(*i).value.max(0.05) - 1.0).clamp(0.0, 2.0) * 0.5)).collect();
        let wealthy = (st.treasury / 900.0).min(1.0);
        let net = &self.councils[(c as usize).min(9)];
        // (nought, where there are none of those who were made: `petition`)
        let tilt = self.leans_to_the_works(ti);
        let lives_by = self.land.history.places[ti].calling.wants();
        let large = match t.kind { Size::Capital => 3.0, Size::Town => 2.0, _ => 1.0 } * (n / 140.0).clamp(0.5, 2.0);
        let mut v = vec![];
        for a in 0..ARCHES.len() as u16 {
            let q = &ARCHES[a as usize];
            let k = arch::kin(a);
            if !builds(c, a) || !crate::civ::own::allowed(self.land.map.set.plans, a) || matches!(q.cat, Cat::Husk) || matches!(k, RUIN | CAMP | GATEHOUSE | WELLHOUSE | WATERMILL | MONUMENT if a < PLAIN as u16) && k != MONUMENT {
                continue;
            }
            let home = q.cat == Cat::Home;
            if home && matches!(a, PALACE | MANSION | SKYSCRAPER) && t.kind != Size::Capital && t.wealth < 3.0 {
                continue;
            }
            // what is due by the number of heads
            let due = match (q.own, NEEDS.iter().find(|n| n.0 == a)) {
                (Some(o), _) => Some(o.want),
                (_, Some(n)) => Some((n.1, n.2)),
                _ => None,
            };
            if !home && due.is_none() && q.cat != Cat::Mega {
                continue;
            }
            let has = had(a);
            let gap = match due {
                _ if home => 0.0,
                // a great work is for a place that has everything else
                _ if q.cat == Cat::Mega => if t.kind != Size::Capital && t.kind != Size::Town || st.treasury < 2600.0 || has > 0.0 || t.lots.iter().any(|l| l.arch().cat == Cat::Mega) { continue } else { 0.6 },
                Some((from, per)) if people >= from => (1.0 + ((people - from) / per.max(1)) as f32 - has).clamp(-1.0, 2.0) * 0.5,
                Some((from, _)) if people * 5 >= from * 4 => if has < 1.0 { 0.15 } else { -0.5 },
                _ => continue,
            };
            // (and of whatever a place lives by it can always do with one more, as long as there are hands for it)
            let trade = lives_by.iter().filter(|w| **w == a).count() as f32;
            let gap = if trade > 0.0 && !home { gap.max(((trade * large - has) * 0.25).clamp(0.0, 0.7)) } else { gap };
            if gap < 0.0 && !home {
                continue;
            }
            let shore = matches!(k, WHARF | BOATYARD | FISHERY | LIGHTHOUSE) || q.own.is_some_and(|o| matches!(o.site, Site2::Quay | Site2::Shore));
            if shore && !self.land.history.places[ti].coast && !t.wet.iter().step_by(17).any(|w| w) {
                continue;
            }
            // the smaller the place that cannot do without one, the sooner it is wanted
            let gap = gap * due.map_or(1.0, |(from, _)| (1.25 - 0.17 * (from.max(6) as f32 / 6.0).ln()).clamp(0.5, 1.2));
            // what its benches would make, and how badly that is wanted
            let makes: f32 = benches_of(a).iter().flat_map(|b| item::made_at(*b)).map(|r| dear.get(&r.make.0).copied().unwrap_or(0.0)).fold(0.0, f32::max);
            let mine = match k {
                MINE_HEAD | QUARRY => (st.yard.want[Stuff::Metal as usize] + st.yard.want[Stuff::Stone as usize]) / 260.0 + st.finds.iter().any(|f| f.what.contains("iron") || f.what.contains("copper") || f.what.contains("cave")) as u8 as f32 * 0.5,
                SAWMILL => st.yard.want[Stuff::Timber as usize] / 260.0 + st.finds.iter().any(|f| f.what.contains("timber")) as u8 as f32 * 0.5,
                POTTERY => st.yard.want[Stuff::Clay as usize] / 260.0,
                GLASSWORKS => st.yard.want[Stuff::Glass as usize] / 160.0,
                FOUNDRY | SMITHY => st.yard.want[Stuff::Metal as usize] / 200.0,
                FACTORY => st.yard.want[Stuff::Cement as usize] / 260.0,
                // (no modern town can do without these two for long)
                ANDROID_FACTORY | RECYCLER if has == 0.0 => 0.9,
                RECYCLER => st.yard.want[Stuff::Metal as usize] / 260.0,
                MASON => (st.yard.want[Stuff::Stone as usize] + st.yard.want[Stuff::Lime as usize]) / 300.0,
                _ => 0.0,
            }
            .min(1.0);
            if k == MINE_HEAD && c != DEEP && mine < 0.3 {
                continue;
            }
            let size = (q.w.0 * q.d.0) as f32 * q.floors.0.max(1) as f32;
            let bent = match q.cat {
                Cat::Play | Cat::Table => 0.35 + 0.3 * head.extra,
                Cat::Faith => 0.35 + 0.3 * head.self_control,
                Cat::Shop => 0.35 - 0.2 * head.agree + 0.2 * head.consc,
                Cat::Civic => 0.35 + 0.3 * head.consc,
                Cat::Craft | Cat::Works => 0.35 + 0.2 * head.consc + 0.1 * head.aggro,
                Cat::Mega => 0.3 + 0.4 * head.novelty,
                _ => 0.3,
            };
            let x = [
                gap.max(0.0),
                if home { tight } else { 0.0 },
                lack(a).min(1.0),
                makes.min(1.0),
                if home { 0.0 } else { (idle / n * 3.0).min(1.0) * !matches!(q.staff, "") as u8 as f32 },
                if matches!(k, WATCH_HOUSE | WATCHTOWER | BARRACKS) { st.alarm } else { 0.0 },
                if q.cat == Cat::Faith { (spirit / n * 2.0).min(1.0) } else if k == SCHOOL { (young / n * 2.5).min(1.0) } else if k == GRAVEYARD { (st.died as f32 / 8.0).min(1.0) } else { 0.0 },
                (size * 0.10 / (st.treasury + 60.0)).min(1.0),
                mine,
                if matches!(k, PARK | MONUMENT | BANDSTAND | CLOCK_TOWER | ARCH | THEATRE | MUSEUM) || q.own.is_some() || q.cat == Cat::Mega { wealthy } else { 0.0 },
                (!home && has == 0.0) as u8 as f32,
                bent.clamp(0.0, 1.0),
                st.trials.iter().filter(|r| (clock.t - r.opened) < 40.0 * DAY && t.lots.get(r.lot as usize).is_some_and(|l| l.order.works_as() == a)).count().min(2) as f32 * if home { 0.12 } else { 0.5 },
            ];
            let score = net.run(&x) + if k == ANDROID_FACTORY { tilt } else { 0.0 };
            let why = reason(&x, a, c, (roofless + crowded) as u32, serves(a).iter().copied().max_by(|p, q| { let l = |g: &Goal| st.lack.get(*g as usize).copied().unwrap_or(0.0); l(p).total_cmp(&l(q)) }));
            v.push(Want { arch: a, score, x, why, moved: 0.0 });
        }
        v.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.arch.cmp(&b.arch)));
        v
    }

    /// What sort of home to put up, for whoever is waiting for one.
    fn dwelling(&mut self, ti: usize) -> Option<(u16, f32)> {
        let clock = self.clock;
        let t = self.land.towns[ti].clone();
        let c = t.culture;
        // somebody without a bed, with the household they would bring; the better off first, for they are paying
        let wait: Vec<Id> = self.mortals(ti).filter(|i| { let p = self.p(*i); p.adult(&clock) && p.home.is_none() }).collect();
        let head = wait.iter().copied().max_by(|a, b| self.p(*a).coins.total_cmp(&self.p(*b).coins));
        let class = head.map_or(t.wealth, |h| self.p(h).class() as f32);
        let mut n = wait.len();
        if n == 0 { n = 2 }
        let big = matches!(t.kind, Size::Capital | Size::Town);
        let list: &[u16] = match (c, big) {
            (METRO, true) if n > 5 => &[APARTMENTS, TENEMENT, APARTMENTS],
            (KURO, true) if n > 5 => &[CAPSULE, APARTMENTS, TENEMENT],
            (CROWN | GRAU, true) if n > 5 => &[TENEMENT, APARTMENTS, ROW_HOUSE],
            _ if n > 5 && class < 1.5 => &[LODGING, LONGHOUSE, TENEMENT, ROW_HOUSE],
            _ if class < 0.8 => &[SHACK, COTTAGE, ROW_HOUSE],
            _ if class > 2.8 => &[VILLA, TOWNHOUSE, FARMHOUSE],
            (METRO | KURO, _) => &[ROW_HOUSE, TOWNHOUSE, LOFT],
            _ => &[COTTAGE, FARMHOUSE, ROW_HOUSE, TOWNHOUSE, COTTAGE],
        };
        let mut list: Vec<u16> = list.iter().copied().filter(|a| builds(c, *a)).collect();
        // and now and then one of the houses only they build
        let plans = self.land.map.set.plans;
        list.extend((PLAIN as u16..ARCHES.len() as u16).filter(|a| builds(c, *a) && crate::civ::own::allowed(plans, *a) && ARCHES[*a as usize].cat == Cat::Home));
        if list.is_empty() {
            list = (0..PLAIN as u16).filter(|a| builds(c, *a) && ARCHES[*a as usize].cat == Cat::Home).collect();
        }
        (!list.is_empty()).then(|| (*self.rng.pick(&list), class))
    }

    /// Ground the player has made their own, whatever the town's map says of it.
    pub fn is_yours(&self, x: i32, z: i32) -> bool {
        self.mine.contains(&(x >> 2, z >> 2)) || self.premises.iter().any(|q| x >= q.lo.0 - 2 && x <= q.hi.0 + 2 && z >= q.lo.2 - 2 && z <= q.hi.2 + 2)
    }

    /// Once a day or so, wherever there is somebody to do the work: is there something they want enough to begin?
    pub fn deliberate(&mut self, ti: usize) {
        // (whoever sits again because somebody has answered has done the rest of the evening's business)
        let again = self.ear.answered(super::advice::Matter::Build(ti as u16));
        if !again {
            self.learn(ti);
        }
        let t = self.land.towns[ti].clone();
        let people = self.souls(ti);
        // (in a city that was finished before there were years there is nothing to deliberate)
        if t.culture >= HUSK || people < 4 || self.land.history.places[ti].kept() {
            return;
        }
        // a place that has grown is a larger sort of place
        let kind = size_for(people, t.kind, &self.land.map.set);
        if kind != t.kind {
            self.outgrow(ti, kind);
        }
        if !again {
            self.billet(ti);
            self.hands(ti);
            self.foreman(ti);
        }
        if !again && (self.clock.day() + ti as i64) % 3 == 0 {
            self.upkeep(ti);
        }
        // whoever has the hands for it and an empty house to do it in does not wait for anybody to build
        if !again {
            self.take_over(ti);
        }
        let busy = self.under_way(ti);
        let crew = self.towns[ti].folk.iter().filter(|i| self.p(**i).role == Role::Builder).count();
        if crew == 0 || busy > people / 90 || self.towns[ti].treasury < 35.0 {
            return;
        }
        let mut wants = self.wants(ti);
        let Some(first) = wants.first() else { return };
        // (it is only worth talking over if anybody wants anything)
        if first.score + self.towns[ti].zeal * 0.35 + 0.22 >= 0.42 {
            match self.talk_it_over(ti, &wants) {
                Some(None) => return,
                Some(Some(a)) => {
                    for w in &mut wants {
                        w.moved = a.toward(w.arch as i64);
                        w.score += w.moved;
                        if w.moved > 0.05 && !a.said.is_empty() && a.lean.iter().all(|l| l.0 == w.arch as i64 || l.1 <= a.toward(w.arch as i64) / super::advice::MOST) {
                            // whoever spoke up for it is remembered as having said why
                            w.why = a.said.trim_end_matches('.').to_string();
                        }
                    }
                    wants.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.arch.cmp(&b.arch)));
                }
                None => {}
            }
        }
        let Some(best) = wants.first() else { return };
        // content is content: most nights nothing is wanted badly enough
        let keen = best.score + self.towns[ti].zeal * 0.35 + self.rng.range(0.0, 0.22);
        if keen < 0.42 {
            return;
        }
        let floor = best.score - 0.16;
        let near: Vec<Want> = wants.into_iter().take_while(|w| w.score >= floor).take(4).collect();
        let w = near[self.rng.below(near.len())].clone();
        let what = format!("What {} builds next", self.land.history.places[ti].name);
        self.verdict(&what, arch::some(arch::title(w.arch, t.culture)));
        let home = ARCHES[w.arch as usize].cat == Cat::Home;
        let (a, tier) = if home { match self.dwelling(ti) { Some((a, c)) => (a, Some(c)), None => return } } else { (w.arch, None) };
        let foreman = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).role == Role::Builder).max_by(|x, y| self.p(*x).skill(Skill::Build).total_cmp(&self.p(*y).skill(Skill::Build))).unwrap_or(0);
        let idea = Idea { why: w.why.clone(), foreman, x: w.x.to_vec(), y: vec![], looks: 0.5, work: Work::Raise, old: None };
        // ground that was set aside for the purpose is used first
        if let Some((lot, looks)) = self.set_aside(ti, a, home) {
            self.decide(Choice::Plot { town: ti as u16, lot, idea: Idea { looks, ..idea } });
            return;
        }
        let c = (t.culture as usize).min(9);
        let look = Look {
            ti, a, tier, idea, seed: self.rng.next_u64(), pull: self.pulls(ti, a), now: self.now(ti), map: self.land.map.clone(), land: self.land.clone(), surveyor: self.surveyors[c].clone(), eye: self.eyes[c].clone(),
            mine: self.mine.iter().copied().filter(|m| (m.0 * 4 - t.x0 - t.n / 2).abs() < t.n && (m.1 * 4 - t.z0 - t.n / 2).abs() < t.n).collect(),
            rooms: self.premises.iter().map(|q| (q.lo.0 - 2, q.lo.2 - 2, q.hi.0 + 2, q.hi.2 + 2)).collect(), t,
        };
        // walking the whole of a city takes a while, and nobody stands still until the surveyor is back
        if self.brisk || self.out_looking.is_some() {
            let choice = look.round();
            self.looked(ti, choice);
        } else {
            self.out_looking = std::thread::Builder::new().name("surveyor".into()).spawn(move || (look.ti, look.round())).ok();
        }
    }

    /// How much a place has in hand or in mind that wants a crew.
    fn under_way(&self, ti: usize) -> usize {
        self.towns[ti].sites.iter().filter(|s| s.work != Work::Fit).count() + self.chosen.iter().filter(|c| c.town() as usize == ti).count()
    }

    /// Before anything is decided it is talked over, if there is anybody to talk it over with (`advice.rs`).
    fn talk_it_over(&mut self, ti: usize, wants: &[Want]) -> Option<Option<super::advice::Advice>> {
        use super::advice::*;
        if !self.worth_asking(ti as u16) {
            return None;
        }
        self.advised(Matter::Build(ti as u16), 1.0, |s| {
            let q = &s.land.history.places[ti];
            let (t, c) = (&s.towns[ti], s.land.towns[ti].culture);
            let (beds, jobs) = s.openings(ti);
            let mut facts = vec![format!("{} people live there, {} beds are free, {} benches stand idle, and there are {:.0} coins in the chest.", s.souls(ti), beds.max(0), jobs.max(0), t.treasury)];
            if t.alarm > 0.3 { facts.push("People are afraid; the bell has been ringing.".into()) }
            facts.extend(t.finds.iter().rev().take(3).map(|f| format!("The explorers have found {}.", f.what)));
            facts.extend(s.on_board(ti as u16).filter(|l| l.why == super::pen::Why::Complain).take(2).map(|l| format!("There is a letter on the board: \"{}\"", l.page.text.lines().nth(2).unwrap_or(&l.page.text).chars().take(160).collect::<String>())));
            facts.extend(s.what_is_said_of_them(ti));
            facts.extend(s.land.history.lore.bonds_of(q.id).take(2).map(|b| b.text.clone()));
            let ways = wants.iter().take(7).map(|w| Way { key: w.arch as i64, text: format!("{} ({})", arch::some(arch::title(w.arch, c)), w.why), own: w.score }).collect();
            Some(Question { matter: Matter::Build(ti as u16), who: s.head_of(ti), about: format!("What {} builds next", q.name), facts, ways, asked: 0.0, until: 0.0, sent: false })
        })
    }

    /// The whole of an evening's talk at once, and the ground looked at while everybody waits.
    pub fn call_together(&mut self, ti: usize) {
        let was = std::mem::replace(&mut self.brisk, true);
        self.deliberate(ti);
        self.brisk = was;
    }

    /// Whoever went to look at the ground is back, with somewhere or with nothing.
    pub(super) fn looked(&mut self, ti: usize, c: Option<Choice>) {
        match c {
            Some(c) => self.decide(c),
            // there is no room left in what they think of as the place: think of it as a larger one
            None if self.clock.t - self.towns[ti].grown > 6.0 * DAY => {
                let kind = self.land.towns[ti].kind;
                self.outgrow(ti, kind);
            }
            None => {}
        }
    }

    /// A plot kept free for something of this sort, and the best of the designs for it.
    fn set_aside(&mut self, ti: usize, a: u16, home: bool) -> Option<(u16, f32)> {
        let t = self.land.towns[ti].clone();
        let full: Vec<u8> = t.lots.iter().enumerate().filter(|(i, l)| l.plot > 0 && l.plot != LATER && (self.land.stands((ti as u16, *i as u16)) || self.towns[ti].sites.iter().any(|s| s.lot == *i as u16))).map(|(_, l)| l.plot).collect();
        let c = (t.culture as usize).min(9);
        let mut best: Option<(f32, u16)> = None;
        for (i, l) in t.lots.iter().enumerate() {
            let fits = if home { l.arch().cat == Cat::Home } else { arch::kin(l.order.arch) == arch::kin(a) };
            if l.plot == 0 || l.plot == LATER || full.contains(&l.plot) || !fits || self.is_yours(l.stand.x + 2, l.stand.z + 2) {
                continue;
            }
            let p = self.land.raise(ti as u16, i as u16);
            let looks = self.eyes[c].run(&build::regard(&p.plan, &build::street_colours(&t, &l.stand)));
            if best.is_none_or(|b| looks > b.0) {
                best = Some((looks, i as u16));
            }
        }
        best.map(|b| (b.1, b.0))
    }

    /// What it would be good to be near, for one kind of building.
    fn pulls(&self, ti: usize, a: u16) -> Vec<(f32, f32, f32)> {
        let s = &self.land.history.places[ti];
        let word = match arch::kin(a) {
            MINE_HEAD | QUARRY | FOUNDRY => &["iron", "copper", "cave", "seam", "stone"][..],
            SAWMILL | JOINERY => &["timber", "wood"],
            FISHERY | WHARF | SMOKEHOUSE => &["fish", "water"],
            PASTURE | BARN | DAIRY | STABLE => &["deer", "meadow", "grass"],
            APIARY | GREENHOUSE | PHARMACY => &["herb", "bees"],
            INN | GENERAL | WAREHOUSE | STATION => &["road"],
            _ => &[],
        };
        let mut v: Vec<(f32, f32, f32)> = vec![];
        for f in &self.towns[ti].finds {
            if word.iter().any(|w| f.what.contains(w)) {
                // not all the way out there, but on the side of town it is on
                let (x, z) = ((f.cell.0 * 32 + 16 - s.x) as f32, (f.cell.1 * 32 + 16 - s.z) as f32);
                let l = x.hypot(z).max(1.0);
                let r = self.land.towns[ti].radius.min(l);
                v.push((s.x as f32 + x / l * r, s.z as f32 + z / l * r, 0.8 * f.worth.clamp(0.0, 1.0)));
            }
        }
        // friends build near friends: where whoever is waiting for a home would like to be
        if ARCHES[a as usize].cat == Cat::Home {
            if let Some(w) = self.mortals(ti).find(|i| self.p(*i).home.is_none()) {
                for t in self.p(w).ties.iter().filter(|t| t.like > 0.4).take(4) {
                    if let Some(h) = self.p(t.who).home.filter(|h| h.town as usize == ti) {
                        let e = self.entry((h.town, h.lot));
                        v.push((e[0], e[2], 0.5 * t.like));
                    }
                }
            }
        }
        v
    }

    /// Everybody out, with whatever is theirs: it is to be pulled down for something better.
    fn move_out(&mut self, old: Place) {
        let mut v = vec![];
        // (the player is in no list of who lives there, and is housed first, before the beds run out)
        for i in std::iter::once(PLAYER).chain(self.towns[old.0 as usize].folk.clone()) {
            let p = self.p_mut(i);
            if p.home.is_some_and(|h| (h.town, h.lot) == old) {
                // (whoever wants no bed is not in the way of the builders)
                if p.made() { continue }
                p.home = None;
                v.push(i);
            }
        }
        self.away.insert(old, v);
    }
    /// And in again: the same people, the same trade, the same till, in a better place.
    pub(super) fn move_back(&mut self, old: Place, new: Place) {
        let spots = self.land.towns[new.0 as usize].lots[new.1 as usize].spots.clone();
        let was = self.land.towns[old.0 as usize].lots[old.1 as usize].spots.clone();
        let mut beds: Vec<u16> = spots.iter().enumerate().flat_map(|(i, s)| if let SpotKind::Bed(n) = s.what { vec![i as u16; n as usize] } else { vec![] }).collect();
        for i in self.away.remove(&old).unwrap_or_default() {
            if beds.is_empty() {
                break;
            }
            if self.p(i).alive() && (i == PLAYER || self.p(i).town == new.0) && self.p(i).home.is_none() {
                let spot = beds.remove(0);
                self.p_mut(i).home = Some(Post { town: new.0, lot: new.1, spot });
            }
        }
        // each to a bench like the one they had, or to any that is free
        let mut free: Vec<(u16, block::Id)> = spots.iter().enumerate().filter_map(|(i, s)| if let SpotKind::Bench(b) = s.what { Some((i as u16, b)) } else { None }).collect();
        let mut like = |had: u16| -> u16 {
            let b = was.get(had as usize).and_then(|s| if let SpotKind::Bench(b) = s.what { Some(b) } else { None });
            let k = free.iter().position(|f| Some(f.1) == b).or((!free.is_empty()).then_some(0));
            k.map_or(u16::MAX, |k| free.remove(k).0)
        };
        let mut moved: FxHashMap<u16, u16> = FxHashMap::default();
        for i in std::iter::once(PLAYER).chain(self.towns[old.0 as usize].folk.clone()) {
            if let Some(w) = self.p(i).post.filter(|w| (w.town, w.lot) == old) {
                let spot = if w.spot == u16::MAX { u16::MAX } else { *moved.entry(w.spot).or_insert_with(|| like(w.spot)) };
                self.p_mut(i).post = Some(Post { town: new.0, lot: new.1, spot });
            }
        }
        if let Some(mut f) = self.lots.remove(&old) {
            let owner = f.owner;
            f.benches = spots.iter().enumerate().filter(|(_, s)| matches!(s.what, SpotKind::Bench(_))).map(|(i, _)| { let i = i as u16; (i, moved.iter().find(|m| *m.1 == i).and_then(|m| f.benches.iter().find(|b| b.0 == *m.0)).map_or(owner, |b| b.1)) }).collect();
            f.trade = self.arch(new);
            self.lots.insert(new, f);
        }
        // (and the hens that are gone are gone)
        if let Some(n) = self.culled.remove(&old) {
            self.culled.insert(new, n);
        }
        self.moves_house(old, new);
        // it is where it always was, as far as anybody who knew it is concerned
        for i in std::iter::once(PLAYER).chain(self.towns[old.0 as usize].folk.clone()) {
            self.p_mut(i).haunts.iter_mut().filter(|h| h.lot == Some(old)).for_each(|h| h.lot = Some(new));
        }
    }

    pub(super) fn decide(&mut self, c: Choice) {
        self.chosen.push_back(c);
        if !self.staged {
            while let Some(c) = self.chosen.pop_front() {
                if let Some((l, idea)) = self.take_ground(&c) {
                    self.begin(l, idea, vec![], vec![]);
                }
            }
        }
    }

    /// Put a decision on the map. Which lot it is, or nothing if it can no longer be done.
    pub fn take_ground(&mut self, c: &Choice) -> Option<(Place, Idea)> {
        match c {
            Choice::Plot { town, lot, idea } => (!self.land.stands((*town, *lot))).then(|| ((*town, *lot), idea.clone())),
            Choice::Ground { town, draft, idea } => {
                let now = self.now(*town as usize);
                let seed = self.rng.next_u64();
                let lot = self.land.take_up(&now, draft, seed)?;
                Some(((*town, lot), idea.clone()))
            }
            Choice::Better { old, order, idea } => {
                if !self.land.stands(*old) {
                    return None;
                }
                let lot = self.land.redesign(*old, order);
                if idea.work == Work::Fit {
                    // (it is the same house: nobody has to make way, and it is made of whatever it was made of)
                    self.land.same_house(*old, (old.0, lot));
                } else {
                    self.move_out(*old);
                    self.turned_out(*old);
                    self.land.gone.lock().insert(*old);
                }
                Some(((old.0, lot), Idea { old: Some(old.1), ..idea.clone() }))
            }
        }
    }

    /// It is not the size of place it was.
    fn outgrow(&mut self, ti: usize, kind: Size) {
        let was = self.land.towns[ti].kind;
        self.land.enlarge(&Settlement { kind, ..self.now(ti) });
        self.towns[ti].grown = self.clock.t;
        if kind != was {
            let name = &self.land.history.places[ti].name;
            let text = format!("{name} is a {} now", match kind { Size::Hamlet => "hamlet", Size::Village => "village", Size::Town => "town", _ => "city" });
            self.towns[ti].news.push(News { t: self.clock.t, town: ti as u16, act: Deed::Built, by: 0, to: 0, text: text.clone() });
            self.cry(ti as u16, format!("{text}."));
            self.notable.push(News { t: self.clock.t, town: ti as u16, act: Deed::Built, by: 0, to: 0, text });
        }
    }

    /// Whoever has nowhere to sleep is given a bed that nobody else is using, if there is one.
    pub(super) fn billet(&mut self, ti: usize) {
        let camp = |s: &Society, h: Post| arch::kin(s.drawn((h.town, h.lot))) == CAMP;
        let wait: Vec<Id> = self.mortals(ti).filter(|i| self.p(*i).home.is_none_or(|h| camp(self, h)) && self.p(*i).role != Role::Stock && !self.is_away(*i)).collect();
        if wait.is_empty() {
            return;
        }
        let t = self.land.towns[ti].clone();
        let mut free = self.free_beds(ti as u16);
        free.retain(|f| arch::kin(t.lots[f.lot as usize].order.arch) != CAMP);
        for i in wait {
            if free.is_empty() {
                return;
            }
            // near their own people if they can be
            let kin: Vec<u16> = self.p(i).ties.iter().filter(|t| t.like > 0.4 || t.kin == Kin::Spouse).filter_map(|t| self.p(t.who).home).filter(|h| h.town as usize == ti).map(|h| h.lot).collect();
            // (a house the player has bought is open to the player's own, and to nobody else)
            let q = self.p(i);
            let (own, theirs) = (q.culture, [q.partner, q.mother, q.father].contains(&PLAYER));
            let ok = |f: &Post| theirs || !self.is_your_lot((f.town, f.lot));
            let Some(k) = free.iter().position(|f| ok(f) && kin.contains(&f.lot)).or_else(|| free.iter().position(|f| ok(f) && t.lots[f.lot as usize].order.culture == own)).or_else(|| free.iter().position(ok)) else { continue };
            let bed = free.remove(k);
            self.p_mut(i).home = Some(bed);
        }
    }

    /// There is always somebody who builds, if there is anybody with the hands for it, and more of them where
    /// there is more to do.
    fn hands(&mut self, ti: usize) {
        let clock = self.clock;
        let folk: Vec<Id> = self.mortals(ti).collect();
        let crew = folk.iter().filter(|i| self.p(**i).role == Role::Builder).count();
        // (in a city of two thousand there are twenty sites at a time, and fourteen pairs of hands are not enough for that)
        let most = if self.land.towns[ti].laid() { 36 } else { 14 };
        let want = (2 + folk.len() / 40 + (self.towns[ti].zeal > 0.4) as usize).min(most).min(1 + folk.len() / 6);
        if crew >= want {
            return;
        }
        let who = folk
            .iter()
            .copied()
            .filter(|i| { let p = self.p(*i); p.adult(&clock) && p.age(&clock) < 60.0 && p.post.is_none() && matches!(p.role, Role::None | Role::Labourer | Role::Beggar | Role::Wanderer) && p.body.gait() > 0.7 })
            .max_by(|a, b| self.handy(*a).total_cmp(&self.handy(*b)));
        if let Some(i) = who.filter(|i| self.handy(*i) > 0.25) {
            self.p_mut(i).role = Role::Builder;
        }
    }

    /// How much somebody is one to pick up a hammer: their trade, their hands, what people say of them.
    pub fn handy(&self, id: Id) -> f32 {
        let p = self.p(id);
        if !p.adult(&self.clock) {
            return 0.0;
        }
        let ph = p.nature();
        let t = &ph.temper;
        let trade: f32 = match p.role {
            Role::Builder => 1.0,
            Role::Carpenter | Role::Mason | Role::Labourer | Role::Shipwright => 0.7,
            Role::Woodcutter | Role::Smith | Role::Miner | Role::Mechanic | Role::Engineer => 0.45,
            Role::Farmer | Role::Gardener | Role::Caretaker | Role::None | Role::Wanderer => 0.28,
            _ => 0.05,
        };
        let said = [("handy", 0.25), ("hard-working", 0.2), ("sporty", 0.1), ("tidy", 0.05), ("lazy", -0.3), ("squeamish", -0.1), ("generous", 0.1)].iter().filter(|w| p.has_tag(w.0)).map(|w| w.1).sum::<f32>();
        (trade * 0.55 + p.skill(Skill::Build) * 0.45 + said + 0.08 * t.consc + 0.05 * t.agree + 0.06 * ph.muscle).clamp(0.0, 1.0)
    }

    /// Whoever has a site in hand thinks about what they have run out of. The wish for the right thing wears
    /// off: slowly in the careful, quickly in the inventive.
    fn foreman(&mut self, ti: usize) {
        let now = self.clock.t;
        let (sites, yard) = (self.towns[ti].sites.clone(), self.towns[ti].yard.clone());
        for s in &sites {
            let l = (ti as u16, s.lot);
            let who = if self.p(s.foreman).alive() && self.p(s.foreman).town as usize == ti { s.foreman } else { self.towns[ti].folk.iter().copied().find(|i| self.p(*i).role == Role::Builder).unwrap_or(0) };
            let t = self.p(who).nature().temper;
            let keep = (0.80 + 0.09 * t.consc - 0.10 * t.novelty - 0.06 * t.open).clamp(0.45, 0.94);
            let need = self.bill(l);
            for lack in &s.short {
                let k = lack.what;
                if yard.have[k as usize] > (need[k as usize] * 0.2).min(60.0) {
                    // it came after all
                    if let Some(q) = self.site_mut(l) {
                        q.short.retain(|x| x.what != k);
                    }
                    continue;
                }
                let wish = lack.wish * keep;
                if wish > 0.34 && now - lack.since < 9.0 * DAY {
                    if let Some(q) = self.site_mut(l) {
                        q.short.iter_mut().filter(|x| x.what == k).for_each(|x| x.wish = wish);
                    }
                    continue;
                }
                // enough: what is there plenty of that would do?
                let left = need[k as usize];
                let other = Stuff::ALL.into_iter().filter(|o| *o != k).map(|o| (yard::kinship(k, o) * ((yard.have[o as usize] - need[o as usize] * 0.5) / left.max(20.0)).clamp(0.0, 1.2), o)).max_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((v, o)) = other.filter(|o| o.0 > 0.12) {
                    let _ = v;
                    self.make_do(l, k, o);
                }
            }
        }
        for s in &mut self.towns[ti].sites {
            if s.foreman == 0 {
                s.foreman = self.people.iter().find(|p| p.town as usize == ti && p.role == Role::Builder && p.alive()).map_or(0, |p| p.id);
            }
        }
    }

    pub fn site_mut(&mut self, l: Place) -> Option<&mut Site> {
        self.towns.get_mut(l.0 as usize)?.sites.iter_mut().find(|s| s.lot == l.1)
    }

    /// How did it turn out? A few weeks after the doors opened there is no arguing with the takings.
    fn learn(&mut self, ti: usize) {
        let now = self.clock.t;
        let ripe: Vec<Trial> = {
            let v = &mut self.towns[ti].trials;
            let (a, b) = std::mem::take(v).into_iter().partition(|t: &Trial| now - t.opened > 12.0 * DAY);
            *v = b;
            a
        };
        let c = (self.land.towns[ti].culture as usize).min(9);
        for t in ripe {
            let l = (ti as u16, t.lot);
            if !self.land.stands(l) {
                continue;
            }
            let a = self.arch(l);
            let days = ((now - t.opened) / DAY).max(1.0) as f32;
            let people = self.souls(ti).max(1) as f32;
            let good = if ARCHES[a as usize].cat == Cat::Home {
                let n = self.mortals(ti).filter(|i| self.p(*i).home.is_some_and(|h| (h.town, h.lot) == l)).count() as f32;
                (n / self.land.towns[ti].lots[t.lot as usize].beds_for_locals().max(1) as f32).min(1.0) * 1.1 - 0.1
            } else {
                let f = self.lots.get(&l);
                let calls = f.map_or(0.0, |f| f.calls as f32) / days;
                let pays = f.map_or(0.0, |f| f.earn);
                ((calls / (people * 0.05 + 0.6)).min(1.0) * 0.8 + (pays / 12.0).clamp(-0.3, 0.4)).clamp(-0.4, 1.0)
            };
            if t.x.len() == MINDS {
                let guess = self.councils[c].run(&t.x);
                self.councils[c].teach(&t.x, guess * 0.6 + good * 0.4, 0.02);
            }
            if t.y.len() == PLACES {
                let guess = self.surveyors[c].run(&t.y);
                self.surveyors[c].teach(&t.y, guess * 0.6 + good * 0.4, 0.02);
            }
        }
    }

    // ------------------------------------------------------------- what stands

    /// Looked after, or not. A bench is made better with iron and gears when the till can bear it; a roof is
    /// mended when somebody who lives under it can pay, and gets a little worse when nobody can; and now and then
    /// somebody who has done well pulls the place down and builds what they always wanted.
    pub(super) fn upkeep(&mut self, ti: usize) {
        let t = self.land.towns[ti].clone();
        let n = t.lots.len();
        if n == 0 || t.culture >= HUSK || self.towns[ti].folk.is_empty() {
            return;
        }
        // ---- better benches
        for _ in 0..3 {
            let l = (ti as u16, self.rng.below(n) as u16);
            let Some((grade, coins, owner)) = self.lots.get(&l).filter(|f| !f.staff.is_empty() && f.benches.iter().any(|b| b.1 != 0)).map(|f| (f.grade, f.coins, f.owner)) else { continue };
            if ARCHES[self.drawn(l) as usize].cat == Cat::Home || !self.land.stands(l) {
                continue;
            }
            let Some(take) = super::rooms::upgrade(grade) else { continue };
            let m = &mut self.towns[ti].market;
            let bill: f32 = take.iter().map(|(i, k)| m.price(*i) * *k as f32).sum();
            // (what the town keeps, the town pays for)
            let public = super::trade::civic(self.lots[&l].trade);
            if if public { self.towns[ti].treasury } else { coins } < bill * 1.3 + 20.0 {
                continue;
            }
            let m = &mut self.towns[ti].market;
            if take.iter().any(|(i, k)| m.good(*i).stock < *k as f32) {
                // (whoever makes such things will hear that somebody wants them)
                take.iter().for_each(|(i, k)| m.good(*i).want += *k as f32 * 0.6);
                continue;
            }
            take.iter().for_each(|(i, k)| m.good(*i).stock -= *k as f32);
            let f = self.lots.get_mut(&l).expect("seen above");
            if public {
                self.towns[ti].treasury -= bill;
            } else {
                f.coins -= bill;
                f.paid += bill;
            }
            f.grade = grade + 1;
            let text = format!("{} has {} benches now", f.name, super::rooms::GRADES[(grade as usize + 1).min(3)]);
            self.towns[ti].news.push(News { t: self.clock.t, town: ti as u16, act: Deed::Built, by: owner, to: 0, text });
        }
        // ---- wear and mending
        for _ in 0..1 + n / 45 {
            let l = (ti as u16, self.rng.below(n) as u16);
            let lot = &t.lots[l.1 as usize];
            if !self.land.stands(l) || matches!(lot.arch().cat, Cat::Farm | Cat::Husk) || self.towns[ti].sites.iter().any(|s| s.lot == l.1) || self.mending.iter().any(|m| m.0 == l) {
                continue;
            }
            let now = self.land.care.read().get(&l).copied().unwrap_or(lot.order.wear);
            let f = self.lots.get(&l);
            let lived = f.is_some_and(|f| f.owner != 0);
            let means = f.map_or(0.0, |f| if f.owner > 1 { self.p(f.owner).coins * 0.6 + f.coins * 0.4 } else { self.towns[ti].treasury * 0.15 });
            let price = 6.0 + now as f32 * 0.8;
            if now >= 8 && means > price * 3.0 {
                let owner = f.map_or(0, |f| f.owner);
                if owner > 1 { self.p_mut(owner).coins = (self.p(owner).coins - price).max(0.0) } else { self.towns[ti].treasury -= price }
                self.mending.push_back((l, now.saturating_sub(18), Idea { why: "it had been let go long enough".into(), looks: 0.5, work: Work::Mend, ..Default::default() }));
            } else if now < 46 && (!lived || means < 12.0) && self.rng.chance(if lived { 0.25 } else { 0.6 }) {
                self.mending.push_back((l, now + 1 + self.rng.below(3) as u8, Idea::default()));
            }
        }
        while let Some((l, wear, idea)) = if self.staged { None } else { self.mending.pop_front() } {
            let _ = idea;
            self.land.care.write().insert(l, wear);
            self.land.redraw(l);
        }
        // ---- something better on the same ground
        let crew = self.towns[ti].folk.iter().filter(|i| self.p(**i).role == Role::Builder).count();
        if crew == 0 || self.under_way(ti) > self.souls(ti) / 90 || !self.rng.chance(0.10) {
            return;
        }
        let mut best: Option<(f32, u16, u8, f32)> = None;
        for (i, l) in t.lots.iter().enumerate() {
            let k = (ti as u16, i as u16);
            let a = l.arch();
            let tier = l.order.tier;
            // (nobody pulls down a house with so many people in its racks and on its rails to build it again, a little finer)
            let works = crate::civ::own::machina::makes(l.order.arch) || crate::civ::own::machina::unmakes(l.order.arch);
            if works || !self.land.stands(k) || tier >= a.tier.1 || matches!(a.cat, Cat::Mega | Cat::Husk | Cat::Farm) || self.is_yours(l.stand.x + 2, l.stand.z + 2) {
                continue;
            }
            let Some(f) = self.lots.get(&k).filter(|f| f.owner > 1) else { continue };
            let rich = self.p(f.owner).class();
            let v = if a.cat == Cat::Home { if rich >= tier + 2 { self.p(f.owner).coins / 900.0 } else { 0.0 } } else { (f.earn / 14.0).clamp(0.0, 1.0) * (f.coins / 420.0).min(1.2) };
            if v > 0.45 && best.is_none_or(|b| v > b.0) {
                best = Some((v, i as u16, if a.cat == Cat::Home { rich.min(a.tier.1) } else { tier + 1 }, a.w.0 as f32 * a.d.0 as f32 * 0.4));
            }
        }
        let Some((_, i, tier, price)) = best else { return };
        let l = &t.lots[i as usize];
        // (where houses have a design it is that of the old one, and whoever pays has seen something better somewhere: `guild::gene`)
        let form = if l.order.form == 0 { 0 } else { crate::civ::scheme::tuned(crate::civ::guild::gene::Gene(l.order.form).child(l.order.culture, 0.45, &mut self.rng), &self.land.map.set).0 };
        let high = if l.order.high == 0 { 0 } else { l.order.high.saturating_add(1) };
        let mut order = Order { tier, seed: self.rng.next_u64(), wear: 0, w: l.stand.w, d: l.stand.d, fit: None, form, high, ..l.order };
        if let Some(f) = l.order.fit {
            // what began in somebody's front room gets a house of its own, if there is ground enough, or else a better front room
            let own = Order { arch: l.order.works_as(), ..order };
            if plan::footprint(&own) == (l.stand.w, l.stand.d) && ARCHES[own.arch as usize].tier.1 >= tier { order = own } else { order.fit = plan::room_for(&order, f.bench) }
            if order.works_as() != l.order.works_as() {
                return;
            }
        }
        if plan::footprint(&order) != (l.stand.w, l.stand.d) {
            return;
        }
        let k = (ti as u16, i);
        let f = self.lots.get_mut(&k).expect("it has an owner");
        let (owner, name) = (f.owner, f.name.clone());
        let part = price.min(f.coins * 0.7);
        f.coins -= part;
        let p = self.p_mut(owner);
        p.coins = (p.coins - (price - part)).max(0.0);
        let why = format!("{name} has done well, and wants to look it");
        self.decide(Choice::Better { old: k, order, idea: Idea { why, looks: 0.5, ..Default::default() } });
    }

    // ------------------------------------------------------------- what is brought

    /// Somebody gives the town something to build with, or simply something it can use. What it came to, in
    /// blocks' worth, and what they say; nothing if it is of no use to anybody.
    pub fn donate(&mut self, who: Id, town: u16, i: u16, n: u32) -> Option<(f32, String)> {
        if n == 0 || i == block::AIR as u16 {
            return None;
        }
        let ti = town as usize;
        let name = self.land.history.places[ti].name.clone();
        let (stuff, say) = match yard::worth(i) {
            Some((k, w)) => {
                // well chosen and carried in by hand, it goes a good deal further than what is scraped together
                let got = w * n as f32 * 3.0;
                self.towns[ti].yard.put(k, got);
                (got, format!("{} for the yard at {name}", yard::some_of(i, n)))
            }
            None => {
                let v = item::def(i).value * n as f32;
                if v < 0.1 {
                    return None;
                }
                self.towns[ti].market.good(i).stock += n as f32;
                self.towns[ti].treasury += v * 0.5;
                (v * 2.0, format!("{} for the people of {name}", yard::some_of(i, n)))
            }
        };
        let t = &mut self.towns[ti];
        t.zeal = (t.zeal + stuff / 420.0).min(1.0);
        t.gifts += stuff;
        let now = self.clock.t;
        if who == PLAYER && stuff > 24.0 {
            // word gets about: those who build hear of it first
            let crew: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| matches!(self.p(*i).role, Role::Builder | Role::Mayor | Role::Ruler | Role::Mason | Role::Carpenter | Role::Labourer)).take(12).collect();
            for w in crew {
                let warm = (stuff / 900.0).min(0.12);
                let t = self.p_mut(w).tie_mut(who, now);
                t.like = (t.like + warm).min(1.0);
                t.trust = (t.trust + warm * 0.6).min(1.0);
                t.known = (t.known + 0.05).min(1.0);
            }
            if self.towns[ti].news.last().is_none_or(|n| n.by != who || now - n.t > DAY) {
                let text = format!("{} brought {say}", self.name(who));
                self.towns[ti].news.push(News { t: now, town, act: Deed::Kind, by: who, to: 0, text });
            }
        }
        Some((stuff, say))
    }

    /// Put in some hours fetching what the yard is shortest of, from what the country gives. How much came of it.
    pub fn haul(&mut self, id: Id, town: u16, hours: f32, only: Option<Stuff>) -> f32 {
        let ti = town as usize;
        let p = self.p(id);
        let (role, deft) = (p.role, 0.5 + 0.6 * p.skill(role_skill(p.role)));
        let give = yard::gives(&self.land, ti);
        let y = &self.towns[ti].yard;
        let full = 260.0 + 26.0 * self.souls(ti) as f32;
        let mut v: Vec<(f32, Stuff, f32)> = yard::brings(role)
            .iter()
            .filter(|b| only.is_none_or(|o| o == b.0))
            .map(|(k, m)| {
                let i = *k as usize;
                let short = (y.want[i] / 60.0).min(3.0) + (1.0 - y.have[i] / full).max(0.0);
                (short * give[i].min(1.5) * m, *k, give[i] * m)
            })
            .filter(|b| b.0 > 0.0)
            .collect();
        if let (Some(o), true) = (only, v.is_empty()) {
            // whatever it takes: further afield, and slower
            v.push((1.0, o, give[o as usize].max(0.12) * 0.6));
        }
        let Some((_, k, m)) = v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) else { return 0.0 };
        let got = LOAD * hours * deft * m * self.rng.range(0.7, 1.25);
        self.towns[ti].yard.put(k, got);
        got
    }

    /// Where one could take a cart from here: the nearest living places there is a road to, and whoever one has agreed with,
    /// however far; but nobody one has fallen out with.
    pub fn neighbours(&mut self, ti: usize) -> Vec<u16> {
        if let Some(v) = self.near.get(&(ti as u16)) {
            return v.clone();
        }
        let places = &self.land.history.places;
        let me = &places[ti];
        // whoever has come to an understanding with a city that nobody had found (`elders`): no road shows that
        let mut found: Vec<u16> = self.pacts.iter().filter(|(_, v)| **v > 0.25).filter_map(|((a, b), _)| if *a == ti as u16 { Some(*b) } else if *b == ti as u16 { Some(*a) } else { None }).filter(|o| me.kept() || places[*o as usize].kept()).collect();
        found.sort();
        if me.kept() {
            // (and otherwise there is nobody else)
            return found;
        }
        let mut v: Vec<(f64, u16)> = self.land.history.places.iter().filter(|s| s.id as usize != ti && s.ended.is_none() && s.culture < HUSK && matches!(s.kind, Size::Capital | Size::Town | Size::Village | Size::Hamlet)).map(|s| ((s.x - me.x).hypot2(s.z - me.z), s.id)).filter(|v| v.0 < 6400.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let door = self.land.roads.door(ti);
        let me = ti as u16;
        let joined = |o: u16| self.land.roads.joined(door, self.land.roads.door(o as usize));
        let mut v: Vec<u16> = v.into_iter().take(9).map(|v| v.1).filter(|o| joined(*o)).take(6).collect();
        let mut agreed: Vec<u16> = self.pacts.iter().filter(|(k, v)| **v > AGREED && (k.0 == me || k.1 == me)).map(|(k, _)| if k.0 == me { k.1 } else { k.0 }).filter(|o| !v.contains(o) && !self.towns[*o as usize].folk.is_empty() && joined(*o)).collect();
        agreed.sort_unstable();
        v.extend(agreed);
        let more: Vec<u16> = found.into_iter().filter(|o| !v.contains(o)).collect();
        v.extend(more);
        v.retain(|o| self.pacts.get(&(me.min(*o), me.max(*o))).is_none_or(|p| *p > FOES));
        self.near.insert(me, v.clone());
        v
    }
    /// Something has passed between two places: whoever drives the carts has to think again.
    pub(super) fn settled_between(&mut self, a: u16, b: u16, v: f32) {
        self.pacts.insert((a.min(b), a.max(b)), v.clamp(-1.0, 1.0));
        self.near.remove(&a);
        self.near.remove(&b);
    }

    /// Carts between yards: what is short here is bought where there is plenty of it.
    pub(super) fn carts(&mut self, ti: usize) {
        self.towns[ti].yard.settle();
        self.towns[ti].zeal *= 0.72;
        self.towns[ti].lack.iter_mut().for_each(|v| *v *= 0.8);
        let short: Vec<Stuff> = Stuff::ALL.into_iter().filter(|k| self.towns[ti].yard.want[*k as usize] > 25.0).collect();
        if short.is_empty() || self.towns[ti].treasury < 20.0 {
            return;
        }
        for k in short {
            let i = k as usize;
            let mut best: Option<(f32, u16)> = None;
            for o in self.neighbours(ti) {
                let y = &self.towns[o as usize].yard;
                let spare = y.have[i] - y.want[i] * 2.0 - 160.0;
                // (an agreement is worth more than a short way, and a raid is remembered at the gate)
                let friendly = 1.0 + self.between(ti as u16, o);
                if spare > 40.0 && friendly > 0.6 && best.is_none_or(|b| spare * friendly > b.0) {
                    best = Some((spare * friendly, o));
                }
            }
            let Some((_, o)) = best else { continue };
            let n = (self.towns[o as usize].yard.have[i] * 0.35).min(self.towns[ti].yard.want[i] * 2.5).min(420.0).min(self.towns[ti].treasury * 0.4 / k.price());
            if n < 10.0 {
                continue;
            }
            let bill = n * k.price();
            self.towns[o as usize].yard.have[i] -= n;
            self.towns[o as usize].treasury += bill;
            self.towns[ti].yard.have[i] += n;
            self.towns[ti].treasury -= bill;
            let text = format!("carts came in from {} with {}", self.land.history.places[o as usize].name, k.text());
            self.towns[ti].news.push(News { t: self.clock.t, town: ti as u16, act: Deed::Paid, by: 0, to: 0, text });
        }
    }
}

impl Society {
    /// A place that was waiting to be told something puts its heads together again.
    pub(super) fn sit_again(&mut self, ti: u16) {
        self.recall_moot(ti);
    }
}

fn role_skill(r: Role) -> Skill {
    match r { Role::None | Role::Beggar => Skill::Endure, _ => r.skill() }
}

/// The benches a kind of building usually has.
fn benches_of(a: u16) -> &'static [block::Id] {
    match arch::kin(a) {
        BAKERY => &[ST_OVEN],
        SMITHY | FOUNDRY => &[ST_FORGE, ST_ANVIL],
        BUTCHER | SMOKEHOUSE => &[ST_BUTCHER],
        JOINERY | FURNITURE => &[ST_SAW, ST_WORKBENCH],
        SAWMILL => &[ST_SAW],
        TAILOR => &[ST_SEWING],
        WEAVER => &[ST_LOOM],
        POTTERY => &[ST_WHEEL, ST_KILN],
        GLASSWORKS => &[ST_KILN],
        TANNERY | COBBLER => &[ST_TANNER],
        BREWERY | WINERY => &[ST_BREWER],
        DAIRY => &[ST_CHEESE],
        PHARMACY | CLINIC => &[ST_APOTHECARY],
        JEWELLER => &[ST_JEWELER],
        ELECTRONICS | LABORATORY => &[ST_TERMINAL, ST_LAB],
        TAVERN | INN | RESTAURANT | CAFE | NOODLES | TEAHOUSE => &[ST_STOVE, ST_TAP, ST_ESPRESSO],
        PRESS_HOUSE | BINDERY => &[ST_PRESS],
        GRANARY | WINDMILL => &[ST_MILL],
        _ => &[],
    }
}

/// Why, in the words of whoever stood up and said it.
fn reason(x: &[f32; MINDS], a: u16, c: u8, beds: u32, g: Option<Goal>) -> String {
    if let Some(s) = super::fitter::reason(a, beds) {
        return s.into();
    }
    let name = arch::title(a, c);
    let w = [0.75, 1.15, 0.55, 0.40, 0.22, 0.75, 0.25, 0.0, 0.45, 0.22, 0.20, 0.0, 0.0];
    let k = (0..MINDS).max_by(|p, q| (x[*p] * w[*p]).total_cmp(&(x[*q] * w[*q]))).unwrap_or(0);
    match k {
        1 if beds > 0 => format!("{beds} of us have no bed to call our own"),
        1 => "there is no room for one more".into(),
        2 => match g {
            Some(Goal::Eat) => "people go out for supper and come home hungry".into(),
            Some(Goal::Drinkup) => "there is nowhere to sit down with a glass".into(),
            Some(Goal::Heal) => "the sick have nowhere to be taken".into(),
            Some(Goal::Worship | Goal::Mourn) => "there is nowhere quiet enough to ask for anything".into(),
            Some(Goal::Learn) => "the children are learning things from one another".into(),
            Some(Goal::Wash) => "it can be told that there is nowhere to wash".into(),
            Some(Goal::Shop) => "it is half a day's walk for a paper of pins".into(),
            Some(Goal::Arm) => "whoever would sleep better with something by the bed has a day's walk to get it".into(),
            Some(Goal::Fun | Goal::Play) => "there is nothing to do of an evening".into(),
            _ => format!("people keep asking where the {name} is"),
        },
        3 => "what it makes costs twice what it ought to".into(),
        4 => "there are hands here with nothing in them".into(),
        5 => "nobody has slept properly since they came".into(),
        6 => if arch::kin(a) == SCHOOL { "there are more children every year".into() } else if arch::kin(a) == GRAVEYARD { "the dead want somewhere to be".into() } else { "people have stopped believing that anything will come of it".into() },
        8 => "we know where there is plenty, and have no way to work it".into(),
        9 => "it is time there was something here worth looking at".into(),
        _ => format!("a place this size ought to have {} {name}", if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }),
    }
}

use crate::civ::arch::Site as Site2;

trait Far {
    fn hypot2(self, o: Self) -> f64;
}
impl Far for i32 {
    fn hypot2(self, o: i32) -> f64 {
        ((self as f64).powi(2) + (o as f64).powi(2)).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::super::stage::Stage;
    use super::*;
    use crate::world::chunk::Store;
    use crate::world::gen::Generator;
    use glam::Vec3;
    use std::sync::Arc;

    #[test]
    fn common_sense_to_begin_with() {
        let (a, b) = (council(3), surveyor(3));
        let mut r = Rng::new(5);
        let (mut x0, mut x1) = (0.0, 0.0);
        for _ in 0..300 {
            let x: Vec<f32> = (0..MINDS).map(|_| if r.chance(0.45) { 0.0 } else { r.f32() }).collect();
            x0 += (a.run(&x) - prudent(&x)).abs() / 300.0;
            let y: Vec<f32> = (0..PLACES).map(|_| if r.chance(0.45) { 0.0 } else { r.f32() }).collect();
            x1 += (b.run(&y) - sited(&y)).abs() / 300.0;
        }
        assert!(x0 < 0.12 && x1 < 0.12, "off by {x0} and {x1}");
    }

    /// Whoever has done well builds something better where they are: the same people and the same goods on the same ground, and the
    /// old house is gone, whoever asks.
    #[test]
    fn something_better_where_it_stood() {
        let mut s = world(5);
        let (old, o) = {
            let mut v: Vec<(Place, Order)> = s.lots.iter().filter(|(l, f)| s.land.towns[l.0 as usize].culture < HUSK && s.land.stands(**l) && f.owner > PLAYER && f.staff.contains(&f.owner) && ARCHES[f.trade as usize].cat == Cat::Shop && f.stock.iter().count() > 3).map(|(l, _)| (*l, s.land.towns[l.0 as usize].lots[l.1 as usize].order)).filter(|(_, o)| o.tier < ARCHES[o.arch as usize].tier.1).collect();
            v.sort_by_key(|x| x.0);
            v.into_iter().next().expect("a shop that could be a better one")
        };
        let ti = old.0 as usize;
        let (owner, trade, goods) = { let f = &s.lots[&old]; (f.owner, f.trade, f.stock.iter().map(|x| x.n as u32).sum::<u32>()) };
        // (the player has work there, and a bed)
        s.people[PLAYER as usize].died = None;
        s.p_mut(PLAYER).post = Some(Post { town: old.0, lot: old.1, spot: u16::MAX });
        s.p_mut(PLAYER).home = Some(Post { town: old.0, lot: old.1, spot: 0 });
        s.decide(Choice::Better { old, order: Order { tier: o.tier + 1, seed: o.seed ^ 0x77, ..o }, idea: Idea { why: "it has done well".into(), looks: 0.5, ..Default::default() } });
        let l = (old.0, s.towns[ti].sites.last().expect("begun").lot);
        assert!(!s.land.stands(old) && !s.land.stands(l) && l != old);
        for _ in 0..60 {
            s.towns[ti].yard.have = [2000.0; STUFFS];
            s.labour_on(l.0, Some(l.1), 900.0);
        }
        assert!(s.land.stands(l) && !s.lots.contains_key(&old), "it was never finished");
        let f = &s.lots[&l];
        assert!(f.owner == owner && f.staff.contains(&owner) && f.trade == trade, "somebody else has it now");
        assert!(f.stock.iter().map(|x| x.n as u32).sum::<u32>() >= goods, "and the shelves are empty");
        assert!(s.p(owner).post.is_some_and(|q| (q.town, q.lot) == l), "and the owner still goes to the old one");
        let beds = s.land.towns[ti].lots[l.1 as usize].beds();
        assert!(s.p(PLAYER).post.is_some_and(|q| (q.town, q.lot) == l) && s.p(PLAYER).home.map_or(beds == 0, |q| (q.town, q.lot) == l), "and the player has been forgotten");
        let q = s.land.towns[ti].lots[l.1 as usize].stand;
        let (w, d) = q.span();
        assert_eq!(s.land.lot_at(q.x + w / 2, q.z + d / 2), Some(l), "one who stands in it is told it is the old one");
    }

    /// The same where nobody has been behind the counter for a while but one of those who were made, and whoever the place belongs to works elsewhere: it is
    /// theirs when it has been rebuilt, with what was in the till, and no stranger's.
    #[test]
    fn rebuilt_with_nobody_in_it_who_was_born() {
        use crate::civ::style::METRO;
        let mut s = world(5);
        let (old, o) = {
            let mut v: Vec<(Place, Order)> = s.lots.iter().filter(|(l, f)| s.land.towns[l.0 as usize].culture == METRO && s.land.stands(**l) && f.owner > PLAYER && f.staff.contains(&f.owner) && ARCHES[f.trade as usize].cat == Cat::Shop && !s.land.towns[l.0 as usize].lots[l.1 as usize].order.attached.contains(&true)).map(|(l, _)| (*l, s.land.towns[l.0 as usize].lots[l.1 as usize].order)).filter(|(_, o)| o.tier < 3).collect();
            v.sort_by_key(|x| x.0);
            v.into_iter().next().expect("a shop that could be a better one")
        };
        let ti = old.0 as usize;
        let owner = s.lots[&old].owner;
        let away = s.lots.iter().find(|(l, f)| l.0 == old.0 && **l != old && f.trade != s.lots[&old].trade && !f.benches.is_empty()).map(|x| *x.0).expect("somewhere else to work");
        // (whoever lives over the shop has moved out)
        for i in s.mortals(ti).collect::<Vec<_>>() {
            let p = s.p_mut(i);
            if p.post.is_some_and(|w| (w.town, w.lot) == old) { p.post = (i == owner).then_some(Post { town: away.0, lot: away.1, spot: u16::MAX }) }
            if p.home.is_some_and(|w| (w.town, w.lot) == old) { p.home = None }
        }
        let id = super::super::made::tests::one(&mut s, crate::droid::Class::Fembot);
        s.give_android(id, owner);
        s.post_android(id, old, Role::Keeper);
        s.lots.get_mut(&old).expect("the shop").staff = vec![id];
        s.lots.get_mut(&old).expect("the shop").coins = 777.0;
        let goods = s.lots[&old].stock.iter().map(|x| x.n as u32).sum::<u32>();
        s.decide(Choice::Better { old, order: Order { tier: o.tier + 1, seed: o.seed ^ 0x77, ..o }, idea: Idea { why: "it has done well".into(), looks: 0.5, ..Default::default() } });
        let l = (old.0, s.towns[ti].sites.last().expect("begun").lot);
        for _ in 0..60 {
            s.towns[ti].yard.have = [2000.0; STUFFS];
            s.labour_on(l.0, Some(l.1), 900.0);
        }
        assert!(s.land.stands(l) && !s.lots.contains_key(&old), "it was never finished");
        let f = &s.lots[&l];
        assert!(f.owner == owner && f.staff.contains(&id) && f.coins > 700.0, "{} has it now, with {} in the till", s.p(f.owner).name(), f.coins);
        assert!(f.stock.iter().map(|x| x.n as u32).sum::<u32>() >= goods, "and the shelves are empty");
    }

    /// A village with nowhere to put people and nothing to put it up with gets what it needs, from whoever will
    /// give it; and what it cannot get it does without.
    #[test]
    fn a_village_makes_up_its_mind() {
        let mut s = world(5);
        let ti = s.land.towns.iter().enumerate().find(|(i, t)| t.kind == Size::Village && t.culture == HEARTH && s.towns[*i].folk.len() > 26).map(|t| t.0).expect("a village");
        let lots = s.land.towns[ti].lots.len();
        // more people come than there are beds for, and there is a little money
        let cap = s.land.towns.iter().position(|t| t.kind == Size::Capital && t.culture == HEARTH).expect("a capital");
        let mut more: Vec<Id> = s.towns[cap].folk.iter().copied().filter(|i| !s.p(*i).made() && s.p(*i).adult(&s.clock) && s.p(*i).role != Role::Ruler).collect();
        let mut out: Vec<Id> = vec![];
        while out.iter().filter(|i| s.p(**i).home.is_none()).count() < 5 {
            let five = more.split_off(more.len().saturating_sub(5));
            assert!(!five.is_empty(), "there is room for the whole capital");
            s.remove_to(&five, ti as u16, "of a test");
            out.extend(five);
        }
        assert!(out.iter().all(|i| s.p(*i).town as usize == ti && s.towns[ti].folk.contains(i) && !s.towns[cap].folk.contains(i)));
        s.towns[ti].treasury = 900.0;
        let w = s.wants(ti);
        eprintln!("they want: {}", w.iter().take(5).map(|w| format!("{} ({:.2}: {})", ARCHES[w.arch as usize].name, w.score, w.why)).collect::<Vec<_>>().join(", "));
        assert!(w.iter().take(3).any(|w| ARCHES[w.arch as usize].cat == Cat::Home), "beds come first");
        assert!(w.iter().all(|w| builds(HEARTH, w.arch) && !w.why.is_empty()));
        let mut tries = 0;
        while !s.towns[ti].sites.iter().any(|q| q.work == Work::Raise) && tries < 40 {
            s.deliberate(ti);
            tries += 1;
        }
        // (whoever opens a shop in one that was given up does that by themselves)
        s.towns[ti].sites.retain(|q| q.work == Work::Raise);
        let site = s.towns[ti].sites.first().expect("something is begun").clone();
        let l = (ti as u16, site.lot);
        assert!(!s.land.stands(l) && !site.why.is_empty() && site.foreman > PLAYER);
        eprintln!("after {tries} evenings: a {} because {}", ARCHES[s.drawn(l) as usize].name, site.why);
        // with an empty yard nothing goes up, and somebody notices
        s.towns[ti].yard = Default::default();
        // (what is dug into a hill keeps them busy for a good while before anything has to be carried up)
        let idle: f32 = (0..8).map(|_| s.labour_on(l.0, Some(l.1), 900.0)).sum();
        assert!(idle > 100.0 && !s.towns[ti].sites[0].short.is_empty(), "nobody noticed that there was nothing to build with");
        // the player brings a barrow or two, and it does
        let before = s.towns[ti].zeal;
        for k in [OAK_LOG, COBBLE, RED_BRICK, PLASTER_WHITE] {
            let (n, say) = s.donate(PLAYER, l.0, k, 64).expect("useful");
            assert!(n > 60.0 && say.contains(&s.land.history.places[ti].name));
        }
        assert!(s.donate(PLAYER, l.0, 0, 5).is_none() && s.donate(PLAYER, l.0, OAK_LOG, 0).is_none(), "thanked for nothing");
        assert!(s.towns[ti].zeal > before && s.towns[ti].gifts > 300.0, "zeal {before} to {}, gifts {}", s.towns[ti].zeal, s.towns[ti].gifts);
        let n0 = s.land.rising.read()[&l].laid.iter().filter(|b| **b).count();
        s.labour_on(l.0, Some(l.1), 120.0);
        assert!(s.land.rising.read()[&l].laid.iter().filter(|b| **b).count() > n0);
        // what is not to be had is waited for, and then done without
        s.towns[ti].yard.have = [0.0; STUFFS];
        s.towns[ti].yard.put(Stuff::Timber, 4000.0);
        s.labour_on(l.0, Some(l.1), 4000.0);
        let short: Vec<Stuff> = s.towns[ti].sites.first().map_or(vec![], |q| q.short.iter().map(|x| x.what).collect());
        for _ in 0..14 {
            s.clock.t += DAY;
            s.foreman(ti);
        }
        if let Some(q) = s.towns[ti].sites.first() {
            eprintln!("they were short of {short:?}, and are using {:?}", q.instead);
            assert!(short.iter().filter(|k| yard::kinship(**k, Stuff::Timber) > 0.3).all(|k| q.instead.iter().any(|i| i.0 == *k)), "they are still waiting");
        }
        for _ in 0..30 {
            s.towns[ti].yard.have = [900.0; STUFFS];
            s.labour_on(l.0, Some(l.1), 900.0);
        }
        assert!(s.land.stands(l) && s.towns[ti].sites.iter().all(|q| q.lot != l.1), "it was never finished");
        // and it is of the stuff it was made of, for good
        let made = s.land.made_do.read().get(&l).cloned().unwrap_or_default();
        let p = s.land.raise(l.0, l.1);
        for m in made {
            assert!(!(m.y - p.stand.y..p.plan.c.h).any(|y| (0..p.plan.c.d).any(|z| (0..p.plan.c.w).any(|x| p.plan.c.get(x, y, z) != crate::civ::canvas::KEEP && id(p.plan.c.get(x, y, z)) == m.from))), "there is still some {}", BLOCKS[m.from as usize].name);
        }
        assert!(s.land.towns[ti].lots.len() >= lots);
        if ARCHES[s.drawn(l) as usize].cat == Cat::Home {
            // (also if it stands where another one stood that nobody lived in)
            assert!(s.towns[ti].folk.iter().any(|i| s.p(*i).home.is_some_and(|h| (h.town, h.lot) == l)), "and nobody moved in, where {:?} was before: {} beds in {}, {} without a bed, {} grown with money, {:?}", site.old, s.land.towns[ti].lots[l.1 as usize].spots.iter().filter(|q| matches!(q.what, SpotKind::Bed(_))).count(), ARCHES[s.arch(l) as usize].name, s.towns[ti].folk.iter().filter(|i| s.p(**i).home.is_none()).count(), s.towns[ti].folk.iter().filter(|i| s.p(**i).adult(&s.clock) && s.p(**i).coins > 4.0).count(), s.fresh);
        } else {
            assert!(s.lots.get(&l).is_some());
        }
    }

    /// What the player has bought is no lodging house: whoever has no bed is given one somewhere else, unless they are the player's own.
    #[test]
    fn nobody_is_put_up_in_your_house() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        s.people[PLAYER as usize].coins = 5000.0;
        let (clock, now) = (s.clock, s.clock.t);
        let (town, lot) = (0..s.towns.len() as u16)
            .filter(|t| s.land.towns[*t as usize].culture < HUSK && s.towns[*t as usize].folk.len() > 20)
            .find_map(|t| s.homes_for_sale(t).iter().find(|h| s.land.towns[t as usize].lots[h.0 as usize].beds_for_locals() > 3).map(|h| (t, h.0)))
            .expect("a house for sale with room for a family");
        let ti = town as usize;
        let (before, room) = (s.openings(ti).0, s.land.towns[ti].lots[lot as usize].beds_for_locals() as i32);
        s.buy_home(PLAYER, (town, lot)).expect("it was for sale");
        assert_eq!(s.openings(ti).0, before - room, "nobody comes here for the beds in it");
        // a friend who would like to be near, and whoever the player is married to: neither has anywhere to sleep
        let v: Vec<Id> = s.towns[ti].folk.iter().copied().filter(|i| s.p(*i).adult(&clock) && s.p(*i).partner == 0 && s.p(*i).role != Role::Ruler).take(2).collect();
        let (friend, mate) = (v[0], v[1]);
        for i in [friend, mate] {
            let p = s.p_mut(i);
            p.home = None;
            p.ties.clear();
            p.tie_mut(PLAYER, now).like = 0.9;
        }
        (s.p_mut(mate).partner, s.p_mut(PLAYER).partner) = (PLAYER, mate);
        s.billet(ti);
        assert_eq!(s.dwellers((town, lot)), [mate], "one of them is at home there, and the other is not");
        // nor is a family that comes from somewhere else
        let other = (0..s.towns.len()).find(|t| *t != ti && s.land.towns[*t].culture < HUSK && s.towns[*t].folk.len() > 20).expect("another place");
        let few: Vec<Id> = s.towns[other].folk.iter().copied().filter(|i| s.p(*i).adult(&clock) && s.p(*i).role != Role::Ruler).take(3).collect();
        s.remove_to(&few, town, "of a test");
        assert!(few.iter().all(|i| s.p(*i).town == town) && s.dwellers((town, lot)) == [mate]);
    }

    /// New ground, in sight: trees come down, earth is moved, and what stands there in the end stands on it.
    #[test]
    fn ground_is_broken_where_there_are_trees() {
        let mut s = world(5);
        let ti = s.land.towns.iter().enumerate().find(|(i, t)| t.kind == Size::Hamlet && t.culture == HEARTH && s.towns[*i].folk.len() > 14).map(|t| t.0).expect("a hamlet");
        let t = s.land.towns[ti].clone();
        let mid = Vec3::new((t.x0 + t.n / 2) as f32, 0.0, (t.z0 + t.n / 2) as f32);
        let store = Arc::new(Store::default());
        let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        for cx in (mid.x as i32 >> 5) - 3..=(mid.x as i32 >> 5) + 3 {
            for cz in (mid.z as i32 >> 5) - 3..=(mid.z as i32 >> 5) + 3 {
                store.insert(gen.column(cx, cz));
            }
        }
        // somebody else's cellar, which nobody is to build over
        s.mine.insert(((mid.x as i32 + 30) >> 2, (mid.z as i32 + 30) >> 2));
        let now = s.now(ti);
        let v = growth::drafts(&s.land.map, &now, &t, COTTAGE, &Hint { pull: &[], barred: &|x, z| s.is_yours(x, z), road: &|_, _| false, tier: None, most: 7 }, 11);
        let d = v.into_iter().max_by(|a, b| (a.lanes.len()).cmp(&b.lanes.len())).expect("room for a cottage");
        let mut st = Stage::new(s, store);
        st.you.pos = mid + Vec3::Y * 80.0;
        st.soc.chosen.push_back(Choice::Ground { town: ti as u16, draft: Box::new(d.clone()), idea: Idea { why: "of a test".into(), ..Default::default() } });
        for _ in 0..80 {
            st.survey_ground();
        }
        let l = (ti as u16, st.soc.towns[ti].sites.first().expect("a site").lot);
        let (dug, all) = { let r = st.soc.land.rising.read(); (r[&l].dug, r[&l].cells.len()) };
        eprintln!("{dug} blocks of ground to move and {} to build, with {} lengths of lane", all - dug, d.lanes.len());
        assert!(dug > 20 && all > dug + 300);
        // it is done by hand, a block at a time, whoever's hands they are
        st.soc.towns[ti].yard.have = [9000.0; STUFFS];
        for _ in 0..60 {
            st.soc.labour_on(l.0, Some(l.1), 200.0);
            st.catch_up(0.05);
        }
        assert!(st.soc.land.stands(l), "never finished");
        // the ground is as the new map has it, everywhere the new map changed it
        let gen = Generator { map: st.soc.land.map.clone(), over: Some(st.soc.land.clone()) };
        let s0 = st.soc.land.towns[ti].lots[l.1 as usize].stand;
        let (w, dd) = s0.span();
        let (mut same, mut n) = (0, 0);
        for cz in (s0.z - 6) >> 5..=(s0.z + dd + 6) >> 5 {
            for cx in (s0.x - 6) >> 5..=(s0.x + w + 6) >> 5 {
                let c = gen.column(cx, cz);
                for z in 0..32 {
                    for x in 0..32 {
                        let (wx, wz) = (cx * 32 + x, cz * 32 + z);
                        if wx < s0.x - 2 || wz < s0.z - 2 || wx > s0.x + w + 1 || wz > s0.z + dd + 1 {
                            continue;
                        }
                        for y in s0.y - 2..s0.y + 12 {
                            let (a, b) = (c.get(x, y, z), st.store.get(wx, y, wz).unwrap_or(AIR));
                            n += 1;
                            same += (a == b || passable(a) && passable(b)) as i32;
                        }
                    }
                }
            }
        }
        eprintln!("{same} of {n} blocks as they would have been from the beginning");
        assert!(same as f32 > n as f32 * 0.985);
        // and there is a bed in it, and somebody who has been told
        assert!(st.soc.land.towns[ti].lots[l.1 as usize].beds() > 0 && st.soc.towns[ti].news.iter().any(|q| q.text.contains("finished")));
    }
}
