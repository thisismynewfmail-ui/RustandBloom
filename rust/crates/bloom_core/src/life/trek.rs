//! Going to see what is there.
//!
//! Some people cannot leave a hill alone. They think about it for a week, put by bread and torches, talk a
//! friend or two into it, and are gone before it is light. Out there they go by what the land lets them see
//! from where they stand, by the scent that better days have left on the ground, and by how much is left in the
//! bag. What they find is really there: the ground they stand on is made, as it is for anybody, and looked at.
//! Before dark they stop, make a fire, and sleep in turns. What they come home with, or ring up about, is
//! told, written down, and thought over; and then others go: to dig, to say good day, to take it, or to live
//! there. Where enough feet have gone the grass stops growing, and that is how most roads begin.

use super::item::{self, *};
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::*;
use super::yard;
use crate::civ::arch;
use crate::civ::growth;
use crate::civ::history::Kind as Size;
use crate::civ::land::Link;
use crate::civ::names;
use crate::civ::style::*;
use crate::nn::Mlp;
use crate::rng::{hash01, Rng};
use crate::time::{DAY, HOUR};
use crate::world::block::{self, *};
use crate::world::chunk::{Column, CS};
use crate::world::gen::Generator;
use crate::world::map::{Biome, CELL, SEA};
use crate::world::chunk::Reader;
use crate::world::props::{p, Prop};
use super::stage::Stage;
use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// What a party has gone out for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Aim {
    /// whatever there is
    See,
    /// somebody who ought to have been back by now
    Seek(Id),
    /// a load of something somebody found: which of the town's finds
    Fetch(u32),
    /// to say good day to the people of another place
    Call(u16),
    /// to take what they have
    Raid(u16),
    /// down a hole somebody found, with torches
    Under(u32),
}
impl Aim {
    pub fn text(self, s: &Society) -> String {
        let place = |t: u16| s.land.history.places[t as usize].name.clone();
        match self {
            Aim::See => "to see what is there".into(),
            Aim::Seek(i) => format!("looking for {}", s.p(i).given),
            Aim::Fetch(_) => "to bring some of it home".into(),
            Aim::Call(t) => format!("to say good day in {}", place(t)),
            Aim::Raid(t) => format!("to take what they can from {}", place(t)),
            Aim::Under(_) => "to see how far down it goes".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leg {
    /// getting ready: bread, torches, a rope
    #[default]
    Pack,
    Walk,
    /// looking at something, or at work on it
    Look,
    /// feet up for a while
    Rest,
    Camp,
    /// in somebody else's town, with their hands in the tills
    Fall,
}

/// What sort of thing was found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sort { #[default] Rumour, Ore, Gems, Timber, Plants, Fish, Soil, Cave, Wonder, Ruin, People, Machines, Room }
impl Sort {
    /// In the order above.
    pub const ALL: [Sort; 13] = [Sort::Rumour, Sort::Ore, Sort::Gems, Sort::Timber, Sort::Plants, Sort::Fish, Sort::Soil, Sort::Cave, Sort::Wonder, Sort::Ruin, Sort::People, Sort::Machines, Sort::Room];
}

/// What a block in a bank is to somebody who knows what they are looking at: in words, how good, which sort, and what
/// is carried home from it.
pub fn vein(b: block::Id) -> Option<(&'static str, f32, Sort, u16)> {
    Some(match b {
        ORE_COAL => ("coal showing in the bank", 0.55, Sort::Ore, item::COAL),
        ORE_COPPER => ("copper staining the rocks", 0.7, Sort::Ore, ORE_COPPER),
        ORE_IRON => ("a seam of iron in the rock", 0.8, Sort::Ore, ORE_IRON),
        ORE_SILVER => ("silver, a thread of it, in white stone", 0.9, Sort::Gems, ORE_SILVER),
        ORE_GOLD => ("gold, enough to fall out over", 1.0, Sort::Gems, ORE_GOLD),
        ORE_RUBY => ("gem-bearing rock, red ones", 1.0, Sort::Gems, ORE_RUBY),
        ORE_SAPPHIRE => ("gem-bearing rock, blue ones", 1.0, Sort::Gems, ORE_SAPPHIRE),
        ORE_SALT => ("rock salt one could cut in blocks", 0.5, Sort::Ore, item::SALT_LUMP),
        ORE_SULFUR => ("sulphur, by the smell before the sight of it", 0.5, Sort::Ore, item::SULFUR),
        ORE_MARROW => ("a vein in the rock that is not stone", 0.2, Sort::Ore, ORE_MARROW),
        CRYSTAL | CRYSTAL_BLUE | CRYSTAL_GREEN => ("crystals that hum when one leans on them", 0.95, Sort::Gems, b),
        _ => return None,
    })
}

/// Something seen out there.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub sort: Sort,
    pub at: [i32; 3],
    pub what: String,
    pub worth: f32,
    /// what could be carried home from it, and how much of it there is
    pub item: u16,
    pub left: f32,
    /// a settlement, counted from 1
    pub place: u16,
}

/// People a long way from home.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trek {
    pub id: u32,
    pub lead: Id,
    pub who: Vec<Id>,
    pub home: u16,
    pub aim: Aim,
    pub leg: Leg,
    pub since: f64,
    /// this leg of it: when it began, when it is over, from where to where
    pub began: f64,
    pub until: f64,
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// days that what is in the bags will last all of them
    pub food: f32,
    /// the cells they have come through
    pub path: Vec<(i32, i32)>,
    /// and mean to go through
    pub way: Vec<(i32, i32)>,
    pub goal: (i32, i32),
    /// going back
    pub back: bool,
    pub nights: u8,
    /// what they have seen and not told anybody at home yet
    pub finds: Vec<Find>,
    /// how good a trip it has been so far, and what they went by when they chose it
    pub worth: f32,
    pub x: Vec<f32>,
    /// blocks' worth, or goods, on their backs
    pub load: Vec<(u16, f32)>,
    /// whoever keeps the notebook writes a line now and then
    #[serde(default)]
    pub notes: Vec<String>,
    /// how much of the load somebody has seen them dig, block by block, since they got here
    #[serde(default)]
    pub by_hand: f32,
    /// for people who have come to rob: which doors, how many of them went in, and what they had in their pockets then
    #[serde(default)]
    pub marks: Vec<u16>,
    #[serde(default)]
    pub strong: u8,
    #[serde(default)]
    pub purse: f32,
    /// the same for each of them, in the order of `who`
    #[serde(default)]
    pub had: Vec<f32>,
}
impl Trek {
    /// Where they are, as near as anybody could say.
    pub fn at(&self, t: f64) -> [f32; 3] {
        let k = if self.until > self.began && self.leg == Leg::Walk { ((t - self.began) / (self.until - self.began)).clamp(0.0, 1.0) as f32 } else { 1.0 };
        [self.from[0] + (self.to[0] - self.from[0]) * k, self.from[1] + (self.to[1] - self.from[1]) * k, self.from[2] + (self.to[2] - self.from[2]) * k]
    }
}

/// How many things a scout weighs about a piece of country they have not been to.
pub const NOSE: usize = 9;
/// What an old hand would say about where to go.
fn wise(x: &[f32]) -> f32 {
    0.55 * x[0] + 0.40 * x[1] + 0.20 * x[2] + 0.14 * x[3] + 0.10 * x[4] - 0.45 * x[5] - 0.75 * x[6] + 0.25 * x[7] + 0.10 * x[8]
}
/// A nose for country, taught the obvious and left to learn the rest.
pub fn nose(seed: u64) -> Mlp {
    let mut n = Mlp::new(&[NOSE, 14, 8, 1], seed);
    let mut r = Rng::new(seed ^ 0x9053);
    for _ in 0..5000 {
        let x: Vec<f32> = (0..NOSE).map(|_| r.f32()).collect();
        n.teach(&x, wise(&x), 0.03);
    }
    n
}

// ------------------------------------------------------------- eyes

/// What can be told by walking over a piece of ground and looking at it: rock with something in it, a way
/// down into the dark, standing timber, whatever is worth picking. `free` says where anything may be taken at all, as for `showing`.
pub fn spy(c: &Column, free: &dyn Fn(i32, i32) -> bool) -> Vec<Seen> {
    let (ox, oz) = (c.cx * CS, c.cz * CS);
    let mut ore: FxHashMap<u16, (u32, [i32; 3])> = FxHashMap::default();
    let (mut logs, mut log_at, mut herbs, mut herb_at, mut mouth, mut mouth_at) = (0u32, [0; 3], 0u32, [0; 3], 0u32, [0; 3]);
    let top = |x: i32, z: i32| c.top[(z * CS + x) as usize] as i32;
    for z in 1..CS - 1 {
        for x in 1..CS - 1 {
            if !free(ox + x, oz + z) {
                continue;
            }
            let t = top(x, z);
            // trees: down from the top until there is ground
            let mut y = t;
            while y > (t - 80).max(1) {
                let b = id(c.get(x, y, z));
                let q = &fast()[b as usize];
                if q.flags & f::WOOD != 0 && q.flags & f::NATURAL != 0 {
                    logs += 1;
                    log_at = [ox + x, y, oz + z];
                } else if q.kind == block::Kind::Mat && b != AIR {
                    break;
                } else if matches!(b, LAVENDER | GLOWCAP | BERRY_BUSH | MUSHROOM | GOLDENROD) {
                    herbs += 1;
                    herb_at = [ox + x, y, oz + z];
                }
                y -= 1;
            }
            // rock that shows, and what is in it
            for d in 0..7 {
                let h = y - d;
                if h < 2 {
                    break;
                }
                let b = id(c.get(x, h, z));
                if vein(b).is_some() {
                    let bare = DIR.iter().any(|(a, b2)| c.get(x + a, h, z + b2) == AIR) || c.get(x, h + 1, z) == AIR;
                    if bare || d < 2 {
                        let e = ore.entry(b).or_insert((0, [ox + x, h, oz + z]));
                        e.0 += 1;
                    }
                }
            }
            // a hole one could walk into: air with a roof on it, open to the side
            for h in (y - 9).max(3)..y - 2 {
                if c.get(x, h, z) == AIR && c.get(x, h + 1, z) == AIR && c.get(x, h - 1, z) != AIR && DIR.iter().any(|(a, b)| top(x + a, z + b) <= h) {
                    mouth += 1;
                    mouth_at = [ox + x, h, oz + z];
                }
            }
        }
    }
    let mut v = vec![];
    for (b, (n, at)) in ore {
        let Some((what, worth, sort, item)) = vein(b) else { continue };
        // (what shows is the least of it)
        v.push(Seen { sort, at, what: what.into(), worth: (worth + (n as f32 * 0.01).min(0.1)).min(1.0), item, left: n as f32 * 9.0, place: 0 });
    }
    if mouth > 9 {
        v.push(Seen { sort: Sort::Cave, at: mouth_at, what: "a cave that breathes".into(), worth: 0.5, item: 0, left: 0.0, place: 0 });
    }
    if logs > 70 {
        v.push(Seen { sort: Sort::Timber, at: log_at, what: "good straight timber, acres of it".into(), worth: 0.45 + (logs as f32 / 900.0).min(0.2), item: OAK_LOG, left: logs as f32 * 14.0, place: 0 });
    }
    if herbs > 14 {
        v.push(Seen { sort: Sort::Plants, at: herb_at, what: "a slope thick with healing herbs".into(), worth: 0.5, item: item::HERBS, left: herbs as f32 * 3.0, place: 0 });
    }
    v.sort_by(|a, b| b.worth.total_cmp(&a.worth).then(a.at.cmp(&b.at)));
    v
}

/// The same with a torch, from below: whatever is in the walls of the hollow places well under the grass.
pub fn inside(c: &Column, free: &dyn Fn(i32, i32) -> bool) -> Vec<Seen> {
    let (ox, oz) = (c.cx * CS, c.cz * CS);
    let mut ore: FxHashMap<u16, (u32, [i32; 3])> = FxHashMap::default();
    for z in 1..CS - 1 {
        for x in 1..CS - 1 {
            if !free(ox + x, oz + z) {
                continue;
            }
            for y in 4..super::digging::floor(c, x, z) - 7 {
                let b = id(c.get(x, y, z));
                if vein(b).is_some() && (c.get(x, y + 1, z) == AIR || DIR.iter().any(|(a, d)| c.get(x + a, y, z + d) == AIR)) {
                    let e = ore.entry(b).or_insert((0, [ox + x, y, oz + z]));
                    e.0 += 1;
                }
            }
        }
    }
    let mut v: Vec<Seen> = ore.into_iter().filter_map(|(b, (n, at))| vein(b).map(|(what, worth, sort, item)| Seen { sort, at, what: what.into(), worth, item, left: n as f32 * 9.0, place: 0 })).collect();
    v.sort_by(|a, b| b.worth.total_cmp(&a.worth).then(a.at.cmp(&b.at)));
    v
}

fn cell_of(at: [f32; 3]) -> (i32, i32) {
    ((at[0] / CELL) as i32, (at[2] / CELL) as i32)
}


impl Society {
    pub fn trek_of(&self, id: Id) -> Option<&Trek> {
        self.treks.iter().find(|t| t.who.contains(&id))
    }
    fn trek_ix(&self, id: Id) -> Option<usize> {
        self.treks.iter().position(|t| t.who.contains(&id))
    }

    /// Somewhere dry and not too steep to stand in a cell of the map.
    fn footing(&self, c: (i32, i32)) -> [f32; 3] {
        let m = &self.land.map;
        let (x, z) = ((c.0 as f32 + 0.5) * CELL, (c.1 as f32 + 0.5) * CELL);
        let mut best = (f32::MAX, x, z);
        for k in 0..9 {
            let (a, b) = (((k % 3) - 1) as f32 * 9.0, ((k / 3) - 1) as f32 * 9.0);
            let (h, w) = m.ground(x + a, z + b);
            let steep = (m.ground(x + a + 3.0, z + b).0 - h).abs() + (m.ground(x + a, z + b + 3.0).0 - h).abs();
            let v = steep + if w > h { 60.0 + w - h } else { 0.0 } + (a.abs() + b.abs()) * 0.05;
            if v < best.0 {
                best = (v, x + a, z + b);
            }
        }
        [best.1, self.land.level(best.1, best.2), best.2]
    }

    /// Weigh up a piece of country nobody at home has told them about.
    fn sniff(&self, c: (i32, i32), home: (i32, i32), reach: f32) -> [f32; NOSE] {
        let m = &self.land.map;
        let i = self.land.map.ix(c.0, c.1);
        let mut new = 0.0;
        for b in -2..=2 {
            for a in -2..=2 {
                new += !self.known.contains(&(c.0 + a, c.1 + b)) as u8 as f32 / 25.0;
            }
        }
        // how much one would see from it
        let round = [(3, 0), (-3, 0), (0, 3), (0, -3)].iter().map(|(a, b)| m.h[m.ix(c.0 + a, c.1 + b)]).sum::<f32>() / 4.0;
        let d = ((c.0 - home.0) as f32).hypot((c.1 - home.1) as f32) / reach.max(1.0);
        let b = Biome::from_u8(m.biome[i]);
        [
            new,
            self.trail[i].clamp(0.0, 1.5) / 1.5,
            ((m.h[i] - round) / 30.0 + 0.3).clamp(0.0, 1.0),
            m.rough[i].min(1.0),
            (m.lake[i] > 0.0 || m.flow[i] > 80.0) as u8 as f32,
            d.min(1.0),
            (-self.trail[i]).clamp(0.0, 1.0).max((b == Biome::Blight) as u8 as f32 * 0.8),
            self.whispers.iter().filter(|w| (w.0 .0 - c.0).abs().max((w.0 .1 - c.1).abs()) < 5).map(|w| w.1).fold(0.0, f32::max),
            b.trees(),
        ]
    }

    /// Where to go next, for somebody whose legs and bag will take them so many cells from home.
    fn choose_country(&mut self, id: Id, reach: f32) -> Option<((i32, i32), Vec<f32>)> {
        let home = { let s = &self.land.history.places[self.p(id).town as usize]; (s.x >> 5, s.z >> 5) };
        let bold = self.p(id).nature().temper.novelty.clamp(-1.0, 2.0);
        let mut best: Option<(f32, (i32, i32), [f32; NOSE])> = None;
        for _ in 0..46 {
            let a = self.rng.f32() * std::f32::consts::TAU;
            let d = self.rng.range(0.25, 1.0) * reach;
            let c = (home.0 + (a.cos() * d) as i32, home.1 + (a.sin() * d) as i32);
            if !self.land.map.holds(c) || self.land.map.h[self.land.map.ix(c.0, c.1)] <= SEA + 0.5 {
                continue;
            }
            let x = self.sniff(c, home, reach);
            let v = self.nose.run(&x) + bold * 0.08 * x[0] + self.rng.f32() * 0.14;
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, c, x));
            }
        }
        best.map(|b| (b.1, b.2.to_vec()))
    }

    // ------------------------------------------------------------- getting ready

    /// Somebody has decided to go and look. Works out how far, talks to friends, and starts packing. What they
    /// do first, or nothing if there is no bread to be had.
    pub(super) fn set_out(&mut self, lead: Id) -> Option<Errand> {
        let ti = self.p(lead).town as usize;
        if self.trek_ix(lead).is_some() || self.land.towns[ti].culture >= HUSK {
            return None;
        }
        // (behind the wall nobody goes out by the gate, for as long as nobody has knocked at it)
        if self.p(lead).elder && self.land.history.places[ti].kept() && self.towns[ti].first.is_none() {
            return None;
        }
        // they have only just got their boots off
        let q = self.p(lead);
        let t = q.nature().temper;
        if self.back_since.get(&lead).is_some_and(|b| self.clock.t - b < (5.5 - 1.6 * t.novelty as f64).clamp(2.0, 9.0) * DAY) {
            return None;
        }
        let bold = 1.0 + 0.35 * t.novelty.clamp(-0.8, 2.0) + 0.5 * q.skill(Skill::Endure);
        let reach = (self.rng.range(12.0, 40.0) * bold).min(90.0);
        let (goal, x) = self.choose_country(lead, reach)?;
        let mut who = vec![lead];
        // nobody sensible goes alone, and not everybody is sensible
        let want = 1 + self.rng.below(if t.extra > 0.2 { 4 } else { 3 });
        for _ in 0..want {
            match self.companion_for(&who) {
                Some(w) => who.push(w),
                None => break,
            }
        }
        self.go(lead, who, Aim::See, goal, x)
    }

    /// A friend of any of them with itchy feet and nothing better to do.
    fn companion_for(&mut self, who: &[Id]) -> Option<Id> {
        let lead = who[0];
        let town = self.p(lead).town;
        let clock = self.clock;
        let mut v: Vec<(f32, Id)> = vec![];
        for w in who {
            for t in &self.p(*w).ties {
                let i = t.who;
                if i <= PLAYER || t.like < 0.25 || who.contains(&i) || v.iter().any(|x| x.1 == i) {
                    continue;
                }
                let p = self.p(i);
                if !p.alive() || p.made() || p.town != town || !p.adult(&clock) || p.age(&clock) > 60.0 || self.live.contains(&i) || p.follows != 0 || p.plight.is_some() || p.body.plight() > 0.2 || self.trek_ix(i).is_some() || self.is_away(i) {
                    continue;
                }
                let itch = match p.role { Role::Explorer => 0.7, Role::Hunter | Role::Wanderer => 0.4, Role::None | Role::Labourer => 0.25, _ => continue };
                let n = p.nature().temper;
                v.push((itch + 0.25 * n.novelty + 0.4 * t.like + 0.2 * p.mood.boredom - p.children.len() as f32 * 0.08, i));
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.first().filter(|x| x.0 > 0.42).map(|x| x.1)
    }

    /// A party, an aim and a place: pack, and go in the morning.
    pub fn go(&mut self, lead: Id, who: Vec<Id>, aim: Aim, goal: (i32, i32), x: Vec<f32>) -> Option<Errand> {
        let ti = self.p(lead).town;
        let start = self.middle(ti);
        let a = cell_of(start);
        let way = self.over_land(a, goal)?;
        // there and back at a day's walk a day, a day to look about, and something over for the careful
        let far = way.len() as f32 * CELL;
        let days = 2.0 * far / 1100.0 + 1.0 + 0.6 * self.p(lead).nature().temper.consc.clamp(0.0, 1.5);
        let need = days * who.len() as f32;
        let mut got = 0.0;
        let mut packed: Vec<(u16, u16)> = vec![];
        let m = &mut self.towns[ti as usize].market;
        let mut larder: Vec<(u16, f32, f32)> = m.goods.iter().filter_map(|(i, g)| if let What::Food { food, .. } = item::def(*i).kind { (food > 0.1 && g.stock >= 2.0).then_some((*i, food, g.stock)) } else { None }).collect();
        larder.sort_by(|a, b| (b.1 * b.2.min(20.0)).total_cmp(&(a.1 * a.2.min(20.0))).then(a.0.cmp(&b.0)));
        for (i, food, stock) in larder {
            if got >= need {
                break;
            }
            let n = ((need - got) / (food * 0.9)).ceil().min(stock * 0.4).floor();
            if n >= 1.0 {
                m.good(i).stock -= n;
                m.good(i).want += n * 0.15;
                got += n * food * 0.9;
                packed.push((i, n as u16));
            }
        }
        if got < need * 0.35 && !matches!(aim, Aim::Raid(_)) {
            // the shelves are bare. Another week. (Whoever comes down out of the hills at night comes because they are)
            return None;
        }
        let bill = 0.4 * need;
        if self.towns[ti as usize].treasury > 60.0 { self.towns[ti as usize].treasury -= bill } else { self.p_mut(lead).coins = (self.p(lead).coins - bill).max(0.0) }
        for (i, n) in packed.iter().take(4) {
            self.p_mut(lead).bag.give(*i, (*n).min(6));
        }
        if self.p(lead).bag.count(TORCH) == 0 {
            self.p_mut(lead).bag.give(TORCH, 4);
        }
        let now = self.clock.t;
        let hour = self.clock.hour() as f64;
        // whoever packs in the evening leaves in the morning
        let ready = now + self.rng.range(0.7, 2.2) as f64 * HOUR;
        let until = if (5.0..14.0).contains(&hour) { ready } else { now + (24.0 + 6.0 - hour).rem_euclid(24.0) * HOUR + self.rng.f32() as f64 * HOUR };
        self.next_trek += 1;
        let at = self.p(lead).at;
        let (n, k) = (format!("{:.0}", (got / who.len() as f32).max(1.0)), crate::civ::phrase::number(who.len()));
        let first = crate::civ::phrase::sentence(&mut self.rng.fork("first line"), super::inkwell::SETTING_OUT[(who.len() > 1) as usize], &[("aim", &aim.text(self)), ("n", &n), ("k", &k)]);
        let note = format!("{}. {}", self.clock.date(), first.replace("for 1 days", "for a day"));
        self.treks.push(Trek { id: self.next_trek, lead, who: who.clone(), home: ti, aim, leg: Leg::Pack, since: now, began: now, until, from: at, to: at, food: got / who.len() as f32, path: vec![a], way, goal, back: false, nights: 0, finds: vec![], worth: 0.0, x, load: vec![], notes: vec![note], by_hand: 0.0, marks: vec![], strong: 0, purse: 0.0, had: vec![] });
        let k = self.treks.len() - 1;
        for w in who.iter().copied().filter(|w| *w != lead) {
            self.drop_errand(w);
            let e = self.leg_errand(k, w);
            self.set(w, e);
        }
        Some(self.leg_errand(k, lead))
    }

    /// A way across country, cell by cell, by whatever is easiest: roads where there are any.
    fn over_land(&self, a: (i32, i32), b: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        if a == b {
            return Some(vec![b]);
        }
        let v = self.land.roads.line(&self.land.map, self.land.map.ix(a.0, a.1), self.land.map.ix(b.0, b.1))?;
        Some(v.into_iter().skip(1).map(|k| self.land.map.xz(k)).collect())
    }

    /// What one of them is doing on this leg.
    fn leg_errand(&self, k: usize, id: Id) -> Errand {
        let t = &self.treks[k];
        let p = self.p(id);
        if let (Leg::Fall, Aim::Raid(to), false) = (t.leg, t.aim, t.marks.is_empty()) {
            // from one door to the next, and never two of them at one if there are enough
            let (now, turn) = (self.clock.t, ((self.clock.t - t.began) / 11.0).max(0.0) as usize);
            let l = (to, t.marks[(t.who.iter().position(|w| *w == id).unwrap_or(0) + turn) % t.marks.len()]);
            let door = self.entry(l);
            let arrive = now + self.walk(p.at, door) * 0.45;
            return Errand { goal: Goal::Steal, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive, until: (arrive + 7.0).min(t.until.max(now + 1.0)), from: p.at, to: door, why: t.aim.text(self), task: 0, haste: true };
        }
        let with = if id == t.lead { t.who.iter().copied().find(|w| *w != id).unwrap_or(0) } else { t.lead };
        let home = p.home.map(|h| (h.town, h.lot));
        let names = |s: &Society| t.who.iter().filter(|w| **w != id).map(|w| s.p(*w).given.clone()).collect::<Vec<_>>().join(" and ");
        let (goal, lot, to, arrive, why) = match t.leg {
            Leg::Pack => (Goal::Rest, home, home.map_or(p.at, |h| self.entry(h)), t.began, format!("packing: bread for {:.0} days, torches, a rope", t.food)),
            Leg::Walk => (Goal::Explore, None, t.to, t.until, if t.back { "home, with something to tell".into() } else { t.aim.text(self) }),
            Leg::Look => (Goal::Explore, None, t.to, t.began, match t.aim { Aim::Fetch(_) if t.way.is_empty() => "as much of it as can be carried".into(), Aim::Under(_) if t.way.is_empty() => "down there, with a torch, and a rope round somebody".into(), _ => t.finds.last().map_or("something over there".into(), |f| f.what.clone()) }),
            Leg::Rest => (Goal::Rest, None, t.to, t.began, "their feet hurt".into()),
            Leg::Fall => (Goal::Explore, None, t.to, t.began, t.aim.text(self)),
            Leg::Camp => (Goal::Sleep, None, t.to, t.began, if t.who.len() > 1 { format!("a fire, and {} to keep the other half of the night", names(self)) } else { "a fire, and nobody for miles".into() }),
        };
        // (each beside the others and not on top of them)
        let a = hash01(id as u64, &[t.id as i64]) * std::f32::consts::TAU;
        let beside = |q: [f32; 3]| [q[0] + a.cos() * 1.7, q[1], q[2] + a.sin() * 1.7];
        // what they have stopped for they go up to, and do not look at from the middle of the field: on the ground by it, however high in a tree
        // it hangs or deep in the hill it lies. (Into a cave one steps; and what is as large as a hill is looked at from where one is)
        let before = if t.leg == Leg::Look { self.before_them(id) } else { None };
        let to = match before {
            Some(f) if f.sort != Sort::Wonder => {
                let q = beside([f.at[0] as f32 + 0.5, f.at[1] as f32, f.at[2] as f32 + 0.5]);
                let (h, w) = self.land.map.ground(q[0], q[2]);
                if f.sort == Sort::Cave { q } else if w > h { beside(to) } else { [q[0], self.land.level(q[0], q[2]), q[2]] }
            }
            _ if lot.is_none() => beside(to),
            _ => to,
        };
        Errand { goal, lot, spot: u16::MAX, with, set_out: t.began, arrive, until: t.until, from: if t.leg == Leg::Walk { t.from } else { p.at }, to, why, task: 0, haste: false }
    }

    // ------------------------------------------------------------- out there

    /// Called whenever one of them has finished what they were at: the first to ask decides for all.
    /// False if they are nobody's business but their own again.
    pub(super) fn march(&mut self, id: Id) -> bool {
        let Some(k) = self.trek_ix(id) else { return false };
        if self.treks[k].until <= self.clock.t + 1.0 {
            self.onward(k);
        }
        let Some(k) = self.trek_ix(id) else { return false };
        let mut e = self.leg_errand(k, id);
        if e.until <= self.clock.t {
            e.until = self.clock.t + 5.0;
        }
        self.set(id, e);
        true
    }

    /// Whoever was carried off from round their fire has other things to see to, and never says where the others were
    /// going. An expedition that nobody is left of is one that people wonder about.
    pub(super) fn never_heard_of(&mut self) {
        for k in (0..self.treks.len()).rev() {
            if self.treks[k].who.iter().all(|i| { let p = self.p(*i); !p.alive() || p.role == Role::Stock }) {
                let t = self.treks.swap_remove(k);
                self.leave_notebook(&t);
                self.lost.push(t);
            }
        }
    }

    fn leg(&mut self, k: usize, leg: Leg, hours: f64) {
        let now = self.clock.t;
        let t = &mut self.treks[k];
        (t.leg, t.began, t.until, t.from) = (leg, now, now + hours * HOUR, t.to);
    }

    /// The leg is over. What now?
    pub(super) fn onward(&mut self, k: usize) {
        if self.treks[k].leg == Leg::Fall {
            // (first what came of it, whoever is left to go home and tell)
            self.aftermath(k);
        }
        // who is still here to ask
        let who: Vec<Id> = self.treks[k].who.iter().copied().filter(|i| self.p(*i).alive() && self.p(*i).role != Role::Stock && self.p(*i).plight.is_none()).collect();
        if who.is_empty() {
            let t = self.treks.swap_remove(k);
            self.leave_notebook(&t);
            self.lost.push(t);
            return;
        }
        if !who.contains(&self.treks[k].lead) {
            self.treks[k].lead = who[0];
        }
        self.treks[k].who = who.clone();
        let lead = self.treks[k].lead;
        let now = self.clock.t;
        let was = self.treks[k].leg;
        let at = self.treks[k].to;
        let c = cell_of(at);
        match was {
            Leg::Pack => {
                let ti = self.treks[k].home;
                let to = self.middle(ti);
                self.treks[k].to = to;
                let text = format!("{} left {} {}", if who.len() > 1 { format!("{} and {} more", self.name(lead), who.len() - 1) } else { self.name(lead) }, self.land.history.places[ti as usize].name, self.treks[k].aim.text(self));
                self.towns[ti as usize].news.push(News { t: now, town: ti, act: Deed::Explored, by: lead, to: 0, text });
            }
            Leg::Walk => {
                self.treks[k].path.push(c);
                if self.treks[k].path.len() > 200 {
                    self.treks[k].path.remove(0);
                }
                self.tread(k);
                if self.peril(k) {
                    return;
                }
                // home again?
                let ti = self.treks[k].home as usize;
                let s = &self.land.history.places[ti];
                if self.treks[k].back && self.treks[k].way.is_empty() && ((s.x as f32 - at[0]).hypot(s.z as f32 - at[2]) < self.land.towns[ti].radius + 60.0) {
                    self.home_again(k);
                    return;
                }
                let new = self.look_round_from(k);
                if new > 0 && !self.in_a_hurry(k) {
                    let h = self.rng.range(0.4, 1.5) as f64;
                    self.leg(k, Leg::Look, h);
                    return;
                }
                if self.treks[k].way.is_empty() && !self.treks[k].back && self.arrived(k) {
                    return;
                }
            }
            Leg::Look => {
                let there = !self.treks[k].back && self.treks[k].way.is_empty();
                match self.treks[k].aim {
                    Aim::Fetch(f) if there => {
                        self.dig_out(k, f, now);
                        self.turn_back(k);
                    }
                    Aim::Under(f) if there => {
                        self.go_under(k, f);
                        self.turn_back(k);
                    }
                    _ => {}
                }
            }
            Leg::Camp => {
                self.treks[k].nights = self.treks[k].nights.saturating_add(1);
                let day = self.clock.date();
                // (nobody writes the same thing twice in one notebook)
                let own = if self.treks[k].who.len() > 1 { super::inkwell::NIGHT_TOGETHER } else { super::inkwell::NIGHT_ALONE };
                let mut r = self.rng.fork("night");
                for _ in 0..4 {
                    let which = if r.chance(0.35) { own } else { super::inkwell::NIGHT };
                    let l = crate::civ::phrase::sentence(&mut r, which, &[]);
                    if !self.treks[k].notes.iter().any(|n| n.contains(&l[..l.len().min(24)])) {
                        self.note(k, format!("{day}. {l}"));
                        break;
                    }
                }
            }
            Leg::Rest => {}
            Leg::Fall => self.turn_back(k),
        }
        // ---- the state they are in
        let (mut tired, mut hungry, mut hurt) = (0.0f32, 0.0f32, 0.0f32);
        for i in &who {
            let p = self.p(*i);
            tired = tired.max(1.0 - p.need.sleep);
            hungry = hungry.max(1.0 - p.need.food);
            hurt = hurt.max(p.body.plight());
        }
        if hungry > 0.45 && self.treks[k].food > 0.0 {
            // they eat as they go
            self.treks[k].food -= 0.34;
            for i in &who {
                let n = &mut self.p_mut(*i).need;
                n.food = (n.food + 0.62).min(1.0);
                n.water = (n.water + 0.7).min(1.0);
            }
        } else if hungry > 0.45 {
            // off the country, which gives what it gives
            let luck = self.rng.range(0.1, 0.5) * (0.5 + self.p(lead).skill(Skill::Endure));
            for i in &who {
                let n = &mut self.p_mut(*i).need;
                n.food = (n.food + luck).min(1.0);
                n.water = (n.water + 0.6).min(1.0);
            }
        }
        for i in &who {
            // out here a bush is a bush
            let n = &mut self.p_mut(*i).need;
            (n.relief, n.water) = (n.relief.max(0.7), n.water.max(0.5));
            n.fun = (n.fun + 0.05).min(1.0);
            n.company = (n.company + if who.len() > 1 { 0.08 } else { -0.03 }).clamp(0.0, 1.0);
        }
        let hour = self.clock.hour();
        let dark = self.clock.is_night() || !(5.5..20.0).contains(&hour);
        let mind = self.p(lead).nature().temper;
        // ---- turn back?
        if !self.treks[k].back {
            let home = { let s = &self.land.history.places[self.treks[k].home as usize]; (s.x >> 5, s.z >> 5) };
            let far = ((c.0 - home.0) as f32).hypot((c.1 - home.1) as f32) * CELL * 1.25;
            let days = far / 1100.0;
            // (there is bread where a raid is going)
            let slack = if matches!(self.treks[k].aim, Aim::Raid(_)) { 1.0 } else { self.treks[k].food - days };
            let mut nerve = 0.55 + 0.25 * mind.novelty - 0.2 * mind.neuro + 0.1 * (who.len() as f32 - 1.0) - self.treks[k].worth.min(1.5) * 0.18;
            // whoever thought about it by the fire has made up their mind, a little (`sleep_on_it`)
            let id = self.treks[k].id;
            let word = if was == Leg::Camp { self.advised(super::advice::Matter::Road(id), 0.0, |_| None).flatten() } else { None };
            let push = word.as_ref().map_or(0.0, |a| (a.toward(1) - a.toward(0)).clamp(-0.6, 0.6));
            nerve += push;
            if let Some(a) = word.filter(|a| !a.said.is_empty()) {
                let line = format!("{}. {}", self.clock.date(), a.said);
                self.note(k, line);
            }
            let home = slack < 0.45 - nerve * 0.3 || hurt > 0.3 + push.max(0.0) * 0.2 || self.treks[k].worth > 1.7 && self.rng.chance(0.4 - push * 0.4) || self.treks[k].nights > 9 || push < -0.2 && nerve < 0.42;
            if push != 0.0 {
                let about = format!("{} and company: on, or home", self.p(lead).given);
                self.verdict(&about, if home { "turned back" } else { "went on" });
            }
            if home {
                self.turn_back(k);
            }
        }
        // ---- stop for the night, stop for a bit, or go on. (In sight of the people they have just robbed they go on)
        let hurry = self.in_a_hurry(k);
        if dark && was != Leg::Camp && !hurry {
            if self.treks[k].back && self.treks[k].way.len() < 5 {
                // it is hardly worth unpacking
            } else {
                self.pitch(k);
                return;
            }
        }
        if (tired > 0.72 || hurt > 0.15) && !hurry && !matches!(was, Leg::Camp | Leg::Rest) {
            let h = self.rng.range(0.5, 1.2) as f64;
            self.leg(k, Leg::Rest, h);
            return;
        }
        if self.treks[k].way.is_empty() {
            if self.treks[k].back {
                // not at the door yet: by the shortest way
                let s = &self.land.history.places[self.treks[k].home as usize];
                let to = (s.x >> 5, s.z >> 5);
                if to != c {
                    if let Some(w) = self.over_land(c, to) {
                        self.treks[k].way = w;
                    }
                }
                if self.treks[k].way.is_empty() {
                    self.home_again(k);
                    return;
                }
            } else {
                // there is always the next hill
                let left = (self.treks[k].food * 1100.0 / CELL * 0.4).max(4.0);
                match self.next_hill(lead, c, left).and_then(|(g, x)| Some((g, x, self.over_land(c, g)?))) {
                    Some((g, x, w)) => {
                        let t = &mut self.treks[k];
                        (t.goal, t.x, t.way) = (g, x, w);
                    }
                    None => self.turn_back(k),
                }
            }
        }
        // ---- the next stretch
        let n = 4 + self.rng.below(3);
        let t = &mut self.treks[k];
        let n = n.min(t.way.len());
        if n == 0 {
            let h = 0.5;
            self.leg(k, Leg::Rest, h);
            return;
        }
        let through: Vec<(i32, i32)> = t.way.drain(..n).collect();
        let last = through[n - 1];
        t.path.extend(&through[..n - 1]);
        let to = self.footing(last);
        let hours = self.walk(at, to) / HOUR * (1.0 + 0.4 * self.land.map.rough[self.land.map.ix(last.0, last.1)] as f64);
        self.leg(k, Leg::Walk, hours.max(0.2));
        self.treks[k].to = to;
    }

    /// The story does not begin with everybody at home. Some of them left on one of the last few days, and are on the
    /// road this very morning, a good way along it.
    pub(super) fn already_out(&mut self) {
        let all: Vec<Id> = (PLAYER + 1..self.people.len() as Id).filter(|i| self.p(*i).alive() && self.p(*i).role == Role::Explorer).collect();
        let now = self.clock.t;
        for i in all {
            if self.trek_ix(i).is_some() || self.set_out(i).is_none() {
                continue;
            }
            let k = self.trek_ix(i).expect("they have just packed");
            let gone = (self.treks[k].way.len() as f32 * self.rng.range(0.15, 0.85)) as usize;
            let t = &mut self.treks[k];
            let walked: Vec<(i32, i32)> = t.way.drain(..gone.max(1).min(t.way.len())).collect();
            let Some(last) = walked.last().copied() else { continue };
            let days = walked.len() as f32 * CELL / 1100.0;
            t.food = (t.food - days).max(0.5);
            t.nights = days as u8;
            t.since = now - (days as f64 + 0.05) * DAY;
            t.path.extend(&walked);
            self.known.extend(walked);
            let (from, next) = (self.footing(last), self.treks[k].way.first().copied().unwrap_or(last));
            let to = self.footing(next);
            let t = &mut self.treks[k];
            if !t.way.is_empty() {
                t.way.remove(0);
            }
            (t.leg, t.from, t.to) = (Leg::Walk, from, to);
            let (began, until) = (now - 6.0, now + self.rng.range(8.0, 50.0) as f64);
            let t = &mut self.treks[k];
            (t.began, t.until) = (began, until);
            for w in t.who.clone() {
                self.p_mut(w).at = from;
            }
        }
    }

    /// From where they stand: somewhere near that looks worth the walk.
    fn next_hill(&mut self, id: Id, from: (i32, i32), left: f32) -> Option<((i32, i32), Vec<f32>)> {
        let home = { let s = &self.land.history.places[self.p(id).town as usize]; (s.x >> 5, s.z >> 5) };
        let mut best: Option<(f32, (i32, i32), [f32; NOSE])> = None;
        for _ in 0..26 {
            let a = self.rng.f32() * std::f32::consts::TAU;
            let d = self.rng.range(4.0, 14.0f32.min(left).max(5.0));
            let c = (from.0 + (a.cos() * d) as i32, from.1 + (a.sin() * d) as i32);
            if !self.land.map.holds(c) || self.land.map.h[self.land.map.ix(c.0, c.1)] <= SEA + 0.5 {
                continue;
            }
            let x = self.sniff(c, home, 60.0);
            let v = self.nose.run(&x) + self.rng.f32() * 0.12;
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, c, x));
            }
        }
        best.filter(|b| b.0 > 0.16).map(|b| (b.1, b.2.to_vec()))
    }

    fn turn_back(&mut self, k: usize) {
        let at = cell_of(self.treks[k].to);
        let s = &self.land.history.places[self.treks[k].home as usize];
        let to = (s.x >> 5, s.z >> 5);
        // the way they came is the way they know, unless there is an easier one
        let way = self.over_land(at, to).unwrap_or_else(|| self.treks[k].path.iter().rev().copied().collect());
        let t = &mut self.treks[k];
        t.back = true;
        t.way = way;
    }
    /// Have they robbed the place they are in, and are not out of it yet? Nobody puts up a tent there, or sits down, or stops to look at something.
    fn in_a_hurry(&self, k: usize) -> bool {
        let t = &self.treks[k];
        let Aim::Raid(to) = t.aim else { return false };
        let s = &self.land.history.places[to as usize];
        t.back && (s.x as f32 - t.to[0]).hypot(s.z as f32 - t.to[2]) < self.land.towns[to as usize].radius + 60.0
    }

    /// Before dark: somewhere out of the wind, near water if there is any, and not next to a machine.
    fn pitch(&mut self, k: usize) {
        let at = self.treks[k].to;
        let m = &self.land.map;
        let mut best = (f32::MAX, at);
        for q in 0..12 {
            let a = q as f32 * 0.5236;
            let r = 6.0 + (q % 3) as f32 * 9.0;
            let (x, z) = (at[0] + a.cos() * r, at[2] + a.sin() * r);
            let (h, w) = m.ground(x, z);
            if w > h || self.land.lot_at(x as i32, z as i32).is_some() {
                continue;
            }
            let steep = (m.ground(x + 4.0, z).0 - h).abs() + (m.ground(x, z + 4.0).0 - h).abs();
            let v = steep * 1.5 + (m.ground(x + 14.0, z).0.max(m.ground(x - 14.0, z).0) - h).min(0.0).abs() * 0.1;
            if v < best.0 {
                best = (v, [x, self.land.level(x, z), z]);
            }
        }
        let hour = self.clock.hour() as f64;
        let hours = (24.0 + 5.6 + self.rng.f32() as f64 - hour).rem_euclid(24.0).clamp(3.0, 11.0);
        self.treks[k].to = best.1;
        self.leg(k, Leg::Camp, hours);
        self.treks[k].from = best.1;
        self.camps.push(Camp { at: best.1, trek: self.treks[k].id, n: self.treks[k].who.len() as u8, since: self.clock.t, until: self.treks[k].until, culture: self.p(self.treks[k].lead).culture });
        if self.camps.len() > 900 {
            self.camps.remove(0);
        }
        self.sleep_on_it(k);
    }

    fn note(&mut self, k: usize, line: String) {
        let v = &mut self.treks[k].notes;
        v.push(line);
        if v.len() > 24 {
            v.remove(1);
        }
    }

    /// Feet leave something behind. Where enough of them have gone the same way there is a path, and nobody
    /// decided on it.
    fn tread(&mut self, k: usize) {
        let t = &self.treks[k];
        let n = t.who.len() as f32;
        let new = t.path.len().min(8);
        let v: Vec<(i32, i32)> = t.path[t.path.len() - new..].to_vec();
        let c = self.p(t.lead).culture;
        self.wear_path(&v, n, c);
    }
    pub(super) fn wear_path(&mut self, v: &[(i32, i32)], n: f32, culture: u8) {
        for w in v.windows(2) {
            let (a, b) = (self.land.map.ix(w[0].0, w[0].1), self.land.map.ix(w[1].0, w[1].1));
            if a == b || (w[0].0 - w[1].0).abs() > 1 || (w[0].1 - w[1].1).abs() > 1 {
                continue;
            }
            let e = self.tracks.entry((a.min(b) as u32, a.max(b) as u32)).or_insert(0.0);
            *e += n;
            if *e < 26.0 || self.land.roads.onward(a).contains(&b) {
                continue;
            }
            // enough. The grass has given up
            for l in self.land.roads.stretches(&self.land.map, &[a, b], 0.8, culture) {
                let l = Link { half: 0.8, ..l };
                if self.land.pave(l) {
                    self.paved.push((l.a, l.b));
                }
            }
        }
    }

    /// The wild takes its share, and so does what lives in it. True if there is nothing left to decide.
    fn peril(&mut self, k: usize) -> bool {
        let (lead, at) = (self.treks[k].lead, self.treks[k].to);
        let c = cell_of(at);
        let night = self.clock.is_night();
        let i = self.land.map.ix(c.0, c.1);
        // machines, if there are any about
        let near = self.land.history.places.iter().filter(|s| s.kind == Size::Works && s.ended.is_none()).map(|s| ((s.x as f32 - at[0]).hypot(s.z as f32 - at[2]), s.id)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < 620.0);
        if let Some((d, w)) = near {
            let odds = (0.10 - d / 9000.0).max(0.0) * if night { 2.4 } else { 1.0 } / (self.treks[k].who.len() as f32).sqrt();
            if self.rng.chance(odds * self.land.map.set.peril) {
                let clock = self.clock;
                let who: Vec<Id> = self.treks[k].who.iter().copied().filter(|i| self.p(*i).adult(&clock) && self.p(*i).expecting.is_none() && !self.live.contains(i)).collect();
                if !who.is_empty() {
                    let one = *self.rng.pick(&who);
                    let name = self.p(one).given.clone();
                    self.seize(one, w);
                    self.treks[k].who.retain(|x| *x != one);
                    // (whoever was alone writes nothing more)
                    if !self.treks[k].who.is_empty() {
                        let line = [format!("They took {name}. We heard it counting."), format!("They took {name}. It was very gentle about it. We ran."), format!("{name} went to look at the light. There is no light now, and there is no {name}.")][self.rng.below(3)].clone();
                        self.note(k, line);
                    }
                    self.trail[i] = (self.trail[i] - 1.2).max(-1.5);
                    if self.treks[k].who.is_empty() {
                        let t = self.treks.swap_remove(k);
                        self.leave_notebook(&t);
                        self.lost.push(t);
                        return true;
                    }
                    if one == lead {
                        self.treks[k].lead = self.treks[k].who[0];
                    }
                    self.turn_back(k);
                }
            }
        }
        let steep = self.land.map.rough[i];
        if self.rng.chance((0.0016 + 0.004 * steep + if night { 0.002 } else { 0.0 }) * self.land.map.set.peril) {
            let who = { let v = &self.treks[k].who; v[self.rng.below(v.len())] };
            if self.live.contains(&who) {
                return false;
            }
            let part = *self.rng.pick(&[super::med::Part::ShinL, super::med::Part::ShinR, super::med::Part::ForeArmR, super::med::Part::ForeArmL]);
            let force = self.rng.range(8.0, 30.0);
            let hit = self.people[who as usize].hurt(part, item::How::Blunt, force, 0.0, &mut self.rng);
            let name = self.p(who).given.clone();
            if hit.killed {
                self.die(who, "a fall, a long way from anybody", 0);
                if self.treks[k].who.len() > 1 {
                    self.note(k, format!("{name} fell. We have put stones over the place."));
                }
            } else if who == self.treks[k].lead {
                self.note(k, "I fell on the scree. It is bound up. It could have been the other leg, and that is all the good there is to say of it.".into());
            } else {
                self.note(k, format!("{name} fell on the scree. It is bound up. We go slower."));
            }
        }
        // somebody else's fire
        let other = self.treks.iter().enumerate().find(|(j, o)| *j != k && o.leg != Leg::Pack && (o.to[0] - at[0]).hypot(o.to[2] - at[2]) < 120.0).map(|(j, o)| (j, o.lead));
        if let Some((j, them)) = other.filter(|_| self.rng.chance(0.4)) {
            self.share_a_fire(k, j, them);
        }
        false
    }

    /// Two parties meet a long way from anywhere, and are gladder of it than either would say.
    fn share_a_fire(&mut self, k: usize, j: usize, them: Id) {
        let lead = self.treks[k].lead;
        if lead == them || !self.p(them).alive() {
            return;
        }
        // (once is a meeting. After that they are only walking the same way)
        let given = self.p(them).given.clone();
        if self.treks[k].notes.iter().any(|n| n.starts_with("Met ") && n.contains(&given)) {
            return;
        }
        self.meet(lead, them, 0.6);
        let _ = self.gossip(lead, them);
        let _ = self.gossip(them, lead);
        // what each has seen is no secret unless it is worth something
        let share = |v: &[Find]| v.iter().filter(|f| f.worth < 0.75 || f.worth < 0.0).map(|f| (f.cell, f.worth.abs() * 0.6 + 0.2)).collect::<Vec<_>>();
        let (a, b) = (share(&self.treks[k].finds), share(&self.treks[j].finds));
        self.whispers.extend(a.into_iter().chain(b));
        let n = self.whispers.len().saturating_sub(160);
        self.whispers.drain(..n);
        let (x, y) = (self.p(them).given.clone(), self.land.history.places[self.treks[j].home as usize].name.clone());
        let line = crate::civ::phrase::sentence(&mut self.rng.fork("met"), super::inkwell::MET, &[("x", &x), ("y", &y)]);
        self.note(k, line);
    }

    /// What there is to see from here, that nobody at home knows of. How many things.
    fn look_round_from(&mut self, k: usize) -> usize {
        let at = self.treks[k].to;
        let c = cell_of(at);
        let ti = self.treks[k].home as usize;
        let lead = self.treks[k].lead;
        let high = self.land.map.h[self.land.map.ix(c.0, c.1)] > [(4, 0), (-4, 0), (0, 4), (0, -4)].iter().map(|(a, b)| self.land.map.h[self.land.map.ix(c.0 + a, c.1 + b)]).fold(0.0, f32::max);
        let r = if high { 4 } else { 1 };
        // (nobody walks home to say that there is a wood behind the wood)
        let old_hat: Vec<(i32, i32)> = (-6..=6).flat_map(|b| (-6..=6).map(move |a| (c.0 + a, c.1 + b))).filter(|q| self.known.contains(q)).collect();
        for b in -r..=r {
            for a in -r..=r {
                if a * a + b * b <= r * r + 1 && self.land.map.holds((c.0 + a, c.1 + b)) {
                    self.known.insert((c.0 + a, c.1 + b));
                }
            }
        }
        let v = self.seen_from(ti, c, r);
        let mut n = 0;
        for s in v {
            // once is enough
            let old = |f: &Find| f.sort == s.sort && (s.place != 0 && f.place == s.place || s.place == 0 && (f.cell.0 - (s.at[0] >> 5)).abs().max((f.cell.1 - (s.at[2] >> 5)).abs()) < 7 && (f.item == s.item || matches!(s.sort, Sort::Wonder | Sort::Cave | Sort::Room)));
            let stale = s.sort != Sort::Machines && old_hat.contains(&(s.at[0] >> 5, s.at[2] >> 5));
            if stale || self.towns[ti].finds.iter().any(old) || self.treks[k].finds.iter().any(old) || n >= 2 {
                continue;
            }
            n += 1;
            self.next_find += 1;
            let f = Find { id: self.next_find, cell: (s.at[0] >> 5, s.at[2] >> 5), at: s.at, what: s.what.clone(), worth: s.worth, by: lead, t: self.clock.t, sort: s.sort, item: s.item, left: s.left, place: s.place, trips: 0 };
            // a trail worth following grows stronger, one that is not is remembered too
            for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let j = self.land.map.ix(f.cell.0 + a, f.cell.1 + b);
                self.trail[j] = (self.trail[j] + s.worth * 0.5).clamp(-1.5, 3.0);
            }
            let day = self.clock.date();
            let more = crate::civ::phrase::phrase(&mut self.rng.fork("seen"), super::inkwell::SEEN, &[]);
            self.note(k, format!("{day}. {}, {} of home.{more}", names::cap(&s.what), super::talk::compass(s.at[0] - self.land.history.places[ti].x, s.at[2] - self.land.history.places[ti].z)));
            // in a town that fell silent there is something to be read, for whoever stays long enough to read it
            if let Some(q) = (s.sort == Sort::Ruin && s.place > 0).then(|| self.land.history.lore.secret_of(s.place - 1).map(|q| q.truth.clone())).flatten() {
                let first = q.split_inclusive(['.', '!', '?']).take(2).collect::<String>();
                let line = [format!("I went in alone. {} I have not told the others", first.trim()), format!("It is all there, if one looks. {} We ate outside the wall", first.trim()), format!("{} It was scratched in the plaster, at the height of a child", first.trim())][self.rng.below(3)].clone();
                self.note(k, format!("{line}."));
            }
            let t = &mut self.treks[k];
            t.worth += s.worth.abs();
            t.finds.push(f.clone());
            for i in t.who.clone() {
                let p = self.p_mut(i);
                p.practise(Skill::Endure, 1.5);
                p.need.purpose = (p.need.purpose + 0.3 * s.worth.max(0.0)).min(1.0);
                p.mood.joy = (p.mood.joy + 0.25 * s.worth.max(0.0)).min(1.0);
                p.mood.fear = (p.mood.fear + 0.4 * (-s.worth).max(0.0)).min(1.0);
                p.mood.surprise = (p.mood.surprise + 0.3).min(1.0);
            }
            // those who have a handset do not wait to be asked how it was
            let phone = self.treks[k].who.iter().any(|i| self.p(*i).bag.count(HANDSET) > 0);
            if phone {
                let f = self.treks[k].finds.pop().expect("just pushed");
                self.reported(ti, f, true);
            }
        }
        n
    }

    /// Somebody has been to have a look at a cell for the town, and tells it what is there.
    pub fn look_over(&mut self, id: Id, c: (i32, i32)) {
        let c = { let far = self.land.map.side - 1; (c.0.clamp(0, far), c.1.clamp(0, far)) };
        let ti = self.p(id).town as usize;
        for b in -2..=2 {
            for a in -2..=2 {
                if self.land.map.holds((c.0 + a, c.1 + b)) {
                    self.known.insert((c.0 + a, c.1 + b));
                }
            }
        }
        for s in self.seen_from(ti, c, 2).into_iter().take(2) {
            self.next_find += 1;
            let j = self.land.map.ix(s.at[0] >> 5, s.at[2] >> 5);
            self.trail[j] = (self.trail[j] + s.worth * 0.5).clamp(-1.5, 3.0);
            let f = Find { id: self.next_find, cell: (s.at[0] >> 5, s.at[2] >> 5), at: s.at, what: s.what, worth: s.worth, by: id, t: self.clock.t, sort: s.sort, item: s.item, left: s.left, place: s.place, trips: 0 };
            self.reported(ti, f, false);
        }
        self.p_mut(id).practise(Skill::Endure, 6.0);
    }

    /// What stands against the sky within so many metres: other people's roofs, or the lack of anybody under them, and whatever the
    /// land has that nobody would believe.
    pub(super) fn landmarks(&mut self, ti: usize, x: i32, z: i32, far: f32) -> Vec<Seen> {
        let mut v = vec![];
        self.has_met(ti, u16::MAX);
        let met = &self.towns[ti].met;
        // smoke, or a roof line, or the lack of either
        for s in self.land.history.places.iter() {
            if s.id as usize == ti || ((s.x - x) as f32).hypot((s.z - z) as f32) > far + self.land.towns.get(s.id as usize).map_or(0.0, |t| t.radius) {
                continue;
            }
            let at = [s.x, 0, s.z];
            let id = s.id + 1;
            match s.kind {
                Size::Works => v.push(Seen { sort: Sort::Machines, at, what: "a place where the ground hums and nothing grows".into(), worth: -0.9, item: 0, left: 0.0, place: id }),
                // smoke, where there is nobody
                Size::Ruin if s.kept() => if !met.contains(&s.id) {
                    v.push(Seen { sort: Sort::People, at, what: format!("a city that is on no map, with people in it; over the gate it says {}", s.name), worth: 1.0, item: 0, left: 0.0, place: id });
                },
                Size::Ruin => v.push(Seen { sort: Sort::Ruin, at, what: format!("the ruins of {}", s.name), worth: if s.lost() { 1.0 } else { 0.6 }, item: 0, left: if s.lost() { 60.0 } else { 14.0 }, place: id }),
                _ if s.ended.is_some() => v.push(Seen { sort: Sort::Ruin, at, what: format!("{}, with nobody in it", s.name), worth: 0.5, item: 0, left: 8.0, place: id }),
                _ => if !met.contains(&s.id) {
                    v.push(Seen { sort: Sort::People, at, what: format!("people: a {} called {}", match s.kind { Size::Capital => "city", Size::Town => "town", Size::Village => "village", _ => "handful of houses" }, s.name), worth: 0.65, item: 0, left: 0.0, place: id });
                },
            }
        }
        for w in &self.land.map.wonders {
            if ((w.x - x) as f32).hypot((w.z - z) as f32) < far + w.r as f32 {
                let item = w.kind.yields().first().copied().unwrap_or(0);
                v.push(Seen { sort: Sort::Wonder, at: [w.x, w.y, w.z], what: w.name(), worth: 0.9, item, left: if item != 0 { 160.0 } else { 0.0 }, place: 0 });
            }
        }
        v
    }

    /// Everything of note that can be seen from a cell, whoever is standing in it.
    fn seen_from(&mut self, ti: usize, c: (i32, i32), r: i32) -> Vec<Seen> {
        let (x, z) = (c.0 * 32 + 16, c.1 * 32 + 16);
        let mut v = self.landmarks(ti, x, z, 150.0 + r as f32 * 40.0);
        // and the ground they are standing on, looked at as closely as anybody would. (On the far side of the
        // world, now and then: making ground is not free, and there are hundreds of them out)
        let you = self.p(PLAYER).at;
        let near = (you[0] - x as f32).hypot(you[2] - z as f32) < 5000.0;
        if self.land.map_at(x, z).is_none() && (near || hash01(self.seed, &[c.0 as i64, c.1 as i64, 0x5EE]) < 0.25) {
            let g = Generator { map: self.land.map.clone(), over: Some(self.land.clone()) };
            v.extend(spy(&g.column(c.0, c.1), &|x, z| self.may_take(x, z)));
        }
        let i = self.land.map.ix(c.0, c.1);
        let b = Biome::from_u8(self.land.map.biome[i]);
        if self.land.map.lake[i] > 0.0 && hash01(self.seed, &[c.0 as i64 >> 2, c.1 as i64 >> 2, 0xF15]) < 0.4 {
            v.push(Seen { sort: Sort::Fish, at: [x, 0, z], what: "a lake that boils with fish".into(), worth: 0.5, item: item::goods(p::FISH), left: 120.0, place: 0 });
        }
        if b.fertile() > 0.85 && growth::room_for_more(&self.land.map, x, z).is_some_and(|q| q > 0.85) && hash01(self.seed, &[c.0 as i64 >> 2, c.1 as i64 >> 2, 0x500]) < 0.35 && self.land.history.places.iter().all(|s| ((s.x - x) as f32).hypot((s.z - z) as f32) > 420.0) {
            v.push(Seen { sort: Sort::Room, at: [x, 0, z], what: "black earth, water, and nobody".into(), worth: 0.6, item: 0, left: 0.0, place: 0 });
        }
        v.sort_by(|a, b| b.worth.abs().total_cmp(&a.worth.abs()));
        v
    }

    /// Do the people of one place know there is another? Everybody knows their neighbours, and where their own
    /// people live.
    pub fn has_met(&mut self, ti: usize, other: u16) -> bool {
        if self.towns[ti].met.is_empty() && self.land.history.places[ti].kept() {
            self.towns[ti].met = vec![ti as u16];
        }
        if self.towns[ti].met.is_empty() {
            let me = self.land.history.places[ti].clone();
            let near = self.neighbours(ti);
            let bound: Vec<u16> = self.land.history.lore.bonds_of(me.id).map(|b| b.other(me.id)).collect();
            let v: Vec<u16> = self.land.history.places.iter().filter(|s| s.id == me.id || near.contains(&s.id) || bound.contains(&s.id) || s.ended.is_none() && s.culture == me.culture && matches!(s.kind, Size::Capital | Size::Town) || s.ended.is_none() && s.kind != Size::Works && ((s.x - me.x) as f32).hypot((s.z - me.z) as f32) < 1500.0 || s.kind == Size::Capital).map(|s| s.id).collect();
            self.towns[ti].met = v;
        }
        self.towns[ti].met.contains(&other)
    }

    /// They have got to where they were going. True if that leads to something that takes time.
    fn arrived(&mut self, k: usize) -> bool {
        let (aim, lead, home) = (self.treks[k].aim, self.treks[k].lead, self.treks[k].home);
        match aim {
            Aim::See => {
                // was it worth it? They will know better which sort of country to choose
                let t = &self.treks[k];
                if t.x.len() == NOSE {
                    let guess = self.nose.run(&t.x);
                    let x = t.x.clone();
                    let good = (t.worth * 0.5).min(1.0);
                    self.nose.teach(&x, guess * 0.7 + good * 0.3, 0.015);
                }
                false
            }
            Aim::Fetch(_) | Aim::Under(_) => {
                let h = self.rng.range(4.0, 8.0) as f64;
                self.leg(k, Leg::Look, h);
                true
            }
            Aim::Seek(who) => {
                let gone = self.p(who).role == Role::Stock || !self.p(who).alive();
                let text = if gone { format!("We found where {} had camped. The fire was cold and the boots were still there.", self.p(who).given) } else { format!("{} is not here, and was.", self.p(who).given) };
                self.note(k, text);
                self.turn_back(k);
                false
            }
            Aim::Call(to) => {
                self.good_day(k, lead, home, to);
                let h = self.rng.range(4.0, 14.0) as f64;
                self.turn_back(k);
                self.leg(k, Leg::Rest, h);
                true
            }
            Aim::Raid(to) if self.looked_at(to) && self.storm(k, to) => true,
            Aim::Raid(to) => {
                self.fall_upon(k, home, to);
                if k < self.treks.len() && self.treks[k].home == home {
                    self.turn_back(k);
                }
                false
            }
        }
    }

    /// Pick, shovel, axe and basket.
    pub(super) fn dig_out(&mut self, k: usize, f: u32, now: f64) {
        let hours = ((now - self.treks[k].began) / HOUR).max(0.5) as f32;
        let ti = self.treks[k].home as usize;
        let hands: f32 = self.treks[k].who.iter().map(|i| { let p = self.p(*i); 0.5 + 0.7 * p.skill(p.role.skill()).max(p.skill(Skill::Endure)) }).sum();
        let who = self.treks[k].who.clone();
        let done = std::mem::take(&mut self.treks[k].by_hand);
        let Some(q) = self.towns[ti].finds.iter_mut().find(|q| q.id == f) else { return };
        let rate = match q.sort { Sort::Gems => 0.5, Sort::Ore => 3.0, Sort::Timber => 7.0, Sort::Plants => 5.0, Sort::Fish => 5.0, _ => 1.4 };
        q.trips += 1;
        let (item, what) = (q.item, q.what.clone());
        let dead = (q.sort == Sort::Ruin && q.place > 0).then(|| q.place - 1);
        // (what somebody has watched them dig they have already)
        let n = self.hew(ti, f, (hours * hands * rate).min(60.0 * who.len() as f32) - done);
        if item != 0 && n > 0.0 {
            self.treks[k].load.push((item, n));
        }
        self.note(k, format!("{} hours at it. As much as we can carry of {what}.", hours.round()));
        // out of a dead town nobody carries much. But now and then something
        if let Some(name) = dead.filter(|_| self.rng.chance(0.55)).and_then(|t| { let i = who[self.rng.below(who.len())]; self.dig_up(i, t).map(|n| (self.p(i).given.clone(), n)) }) {
            self.note(k, format!("{} came out of a cellar with {} under one arm, and will not put it down.", name.0, name.1));
        }
        for i in who {
            self.p_mut(i).practise(Skill::Endure, hours);
            let role = self.p(i).role;
            self.p_mut(i).practise(role.skill(), hours * 0.6);
        }
    }

    /// Down with torches as far as anybody dares. What a torch shows down there is there: the ground is made, and looked at from
    /// the inside.
    fn go_under(&mut self, k: usize, f: u32) {
        let ti = self.treks[k].home as usize;
        let lead = self.treks[k].lead;
        let Some(q) = self.towns[ti].finds.iter().find(|q| q.id == f).cloned() else { return };
        // each time they go a little further in
        let (dx, dz) = [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)][q.trips as usize % 5];
        let g = Generator { map: self.land.map.clone(), over: Some(self.land.clone()) };
        let mut shown: Vec<Seen> = vec![];
        for c in [(q.cell.0, q.cell.1), (q.cell.0 + dx, q.cell.1 + dz)].into_iter().collect::<std::collections::BTreeSet<_>>().into_iter().filter(|c| self.land.map.holds(*c)) {
            shown.extend(inside(&g.column(c.0, c.1), &|x, z| self.may_take(x, z)));
        }
        shown.retain(|s| !self.towns[ti].finds.iter().chain(&self.treks[k].finds).any(|o| o.item == s.item && (o.at[0] - s.at[0]).abs().max((o.at[2] - s.at[2]).abs()) < 24));
        shown.sort_by(|a, b| b.worth.total_cmp(&a.worth).then(a.at.cmp(&b.at)));
        let line = match shown.into_iter().next() {
            Some(s) => {
                // a pocketful, to show that it is true
                let n = self.rng.range(3.0, 9.0).floor().min(s.left);
                self.treks[k].load.push((s.item, n));
                self.next_find += 1;
                let what = format!("{}, down in the dark", s.what);
                let line = format!("{}, a long way in. One of us held the rope and one of us held the torch", names::cap(&what));
                self.treks[k].worth += s.worth;
                self.treks[k].finds.push(Find { id: self.next_find, cell: (s.at[0] >> 5, s.at[2] >> 5), at: s.at, what, worth: s.worth * 0.9, by: lead, t: self.clock.t, sort: s.sort, item: s.item, left: s.left, place: 0, trips: 0 });
                line
            }
            None => {
                // there is always something down there
                let (i, n, l) = [(item::GUANO, 9.0, "It goes down and down. Bats, and six hundred years of them on the floor. We filled two sacks"), (item::MUSHROOM_CAP, 7.0, "It opens out like a church. Nothing in it but mushrooms, and we ate some"), (item::BONE, 5.0, "Something had carried its dinner in there for a long time. We did not wait to be introduced")][self.rng.below(3)];
                self.treks[k].load.push((i, n));
                l.into()
            }
        };
        self.note(k, format!("{line}."));
        if let Some(q) = self.towns[ti].finds.iter_mut().find(|q| q.id == f) {
            q.trips += 1;
        }
        for i in self.treks[k].who.clone() {
            let p = self.p_mut(i);
            p.practise(Skill::Endure, 3.0);
            p.mood.fear = (p.mood.fear + 0.25).min(1.0);
            p.mood.pride = (p.mood.pride + 0.25).min(1.0);
            p.bag.take(TORCH, 1);
        }
    }

    // ------------------------------------------------------------- home

    fn home_again(&mut self, k: usize) {
        let t = self.treks.swap_remove(k);
        let ti = t.home as usize;
        let now = self.clock.t;
        let days = ((now - t.since) / DAY).max(0.1) as f32;
        for (item, n) in &t.load {
            match yard::worth(*item) {
                Some((s, w)) => {
                    self.towns[ti].yard.put(s, w * n * 2.0);
                    self.towns[ti].market.good(*item).stock += n * 0.5;
                }
                None => self.towns[ti].market.good(*item).stock += *n,
            }
            let v = item::def(*item).value * n;
            self.towns[ti].treasury += v * 0.25;
            for i in &t.who {
                self.p_mut(*i).coins += v * 0.35 / t.who.len() as f32;
            }
        }
        for i in &t.who {
            self.back_since.insert(*i, now);
            self.drop_errand(*i);
            let wage = Role::Explorer.wage() * days * 0.7;
            let p = self.p_mut(*i);
            p.at = t.to;
            p.coins += wage;
            p.practise(Skill::Endure, days * 4.0);
            p.mood.pride = (p.mood.pride + 0.25 * t.worth.min(2.0)).min(1.0);
            p.need.fun = (p.need.fun + 0.3).min(1.0);
        }
        // whoever they are glad to see hears it all, and more than once
        let lead = t.lead;
        let n = t.finds.len();
        for f in t.finds {
            self.reported(ti, f, false);
        }
        if n == 0 && t.load.is_empty() && t.aim == Aim::See {
            let text = format!("{} came back to {} after {:.0} days and had nothing to tell but the weather", self.name(lead), self.land.history.places[ti].name, days.max(1.0));
            self.towns[ti].news.push(News { t: now, town: t.home, act: Deed::Explored, by: lead, to: 0, text });
        } else if !t.load.is_empty() {
            let what: Vec<String> = t.load.iter().map(|(i, n)| yard::some_of(*i, *n as u32)).collect();
            let text = format!("{} and company came home to {} with {}", self.name(lead), self.land.history.places[ti].name, what.join(" and "));
            self.towns[ti].news.push(News { t: now, town: t.home, act: Deed::Explored, by: lead, to: 0, text });
        }
        self.publish(lead, t.home, &t.notes);
        self.journals.push((lead, t.home, now, t.notes));
        // and there is somebody whom they would tell where it is
        self.minded.push_back(lead);
        let k = self.journals.len().saturating_sub(120);
        self.journals.drain(..k);
        self.tiredly_home(&t.who);
    }
    fn tiredly_home(&mut self, who: &[Id]) {
        for i in who {
            if self.p(*i).alive() && self.errands[*i as usize].is_none() && !self.live.contains(i) {
                self.next(*i);
            }
        }
    }

    /// The town hears of something, and somebody writes it down. What comes of it is `ventures`.
    pub fn reported(&mut self, ti: usize, f: Find, rang: bool) {
        let s = self.land.history.places[ti].clone();
        let d = ((f.at[0] - s.x) as f32).hypot((f.at[2] - s.z) as f32) / 1000.0;
        let way = super::talk::compass(f.at[0] - s.x, f.at[2] - s.z);
        let by = f.by;
        let text = if rang {
            format!("{} rang {} from {}: {}", self.name(by), s.name, if d < 0.4 { "the next field".to_string() } else { format!("{d:.1} km {way}") }, f.what)
        } else {
            format!("{} came back to {} with news of {}, {}", self.name(by), s.name, f.what, if d < 0.4 { "hardly out of sight".to_string() } else { format!("{d:.1} km to the {way}") })
        };
        if f.sort == Sort::People && f.place > 0 && !self.towns[ti].met.contains(&(f.place - 1)) {
            self.towns[ti].met.push(f.place - 1);
        }
        if f.sort == Sort::Machines {
            self.towns[ti].alarm = (self.towns[ti].alarm + 0.2).min(1.0);
        }
        self.known.insert(f.cell);
        let worth = f.worth;
        let what = f.what.clone();
        let cry = format!("{}'s explorers have found {} {}", s.name, f.what, if d < 0.4 { "close by".to_string() } else { format!("to the {way}") });
        let t = &mut self.towns[ti];
        t.finds.push(f);
        if t.finds.len() > 60 {
            // what is worked out, and what was never much, is forgotten first
            let k = (0..t.finds.len()).min_by(|a, b| { let v = |i: usize| { let q = &t.finds[i]; q.worth.abs() + (q.left > 0.0) as u8 as f32 * 0.3 + (q.t / DAY / 400.0) as f32 }; v(*a).total_cmp(&v(*b)) }).unwrap_or(0);
            t.finds.remove(k);
        }
        let n = News { t: self.clock.t, town: ti as u16, act: Deed::Explored, by, to: 0, text: text.clone() };
        t.news.push(n.clone());
        self.cry(ti as u16, cry);
        if worth.abs() > 0.55 {
            self.notable.push(n);
            if by > PLAYER {
                let m = Memory { when: self.clock.t, act: Deed::Explored, by, to: 0, place: ti as u16, feel: worth * 0.6, sure: 1.0, from: 0, note: what };
                self.p_mut(by).remember(m);
            }
        }
    }

    // ------------------------------------------------------------- what comes of it

    /// Overnight, in every place: is there anything out there that somebody ought to be doing something about?
    pub(super) fn ventures(&mut self, ti: usize) {
        self.prowl(ti);
        let folk = self.souls(ti);
        if folk < 6 || self.land.towns[ti].culture >= HUSK {
            return;
        }
        let out = self.treks.iter().filter(|t| t.home as usize == ti && t.aim != Aim::See).count();
        if out > folk / 60 {
            return;
        }
        let now = self.clock.t;
        let head = self.p(self.head_of(ti)).nature().temper;
        let c = (self.land.towns[ti].culture as usize).min(8);
        let mut v: Vec<(f32, Aim, (i32, i32))> = vec![];
        // somebody is late
        for t in &self.lost {
            if t.home as usize == ti && now - t.since > 5.0 * DAY && now - t.since < 40.0 * DAY {
                v.push((0.9, Aim::Seek(t.lead), *t.path.last().unwrap_or(&t.goal)));
            }
        }
        for t in &self.treks {
            if t.home as usize == ti && now - t.since > 16.0 * DAY && !t.back {
                v.push((0.6, Aim::Seek(t.lead), t.goal));
            }
        }
        for f in &self.towns[ti].finds {
            let fresh = 1.0 - ((now - f.t) / DAY / 60.0).min(0.7) as f32;
            match f.sort {
                Sort::Ore | Sort::Gems | Sort::Timber | Sort::Plants | Sort::Fish | Sort::Wonder | Sort::Ruin if f.left > 4.0 => {
                    let short = match yard::worth(f.item) { Some((s, _)) => (self.towns[ti].yard.want[s as usize] / 80.0).min(1.0), None => 0.2 };
                    v.push(((f.worth * 0.6 + short * 0.4) * fresh + 0.1 * head.consc, Aim::Fetch(f.id), f.cell));
                }
                // somebody is going to want to know how far down it goes. Not for ever
                Sort::Cave if f.trips < 4 => v.push(((0.44 + 0.15 * head.novelty + 0.1 * head.aggro) * fresh / (1.0 + 0.5 * f.trips as f32), Aim::Under(f.id), f.cell)),
                Sort::People if f.place > 0 => {
                    let o = f.place - 1;
                    if self.pacts.contains_key(&pair(ti as u16, o)) || self.towns[o as usize].folk.is_empty() {
                        continue;
                    }
                    v.push((0.62 * fresh + 0.15 * head.extra + 0.1 * head.agree, Aim::Call(o), f.cell));
                }
                _ => {}
            }
        }
        // old scores
        let near = self.towns[ti].met.clone();
        for o in near {
            let q = &self.land.history.places[o as usize];
            if q.culture >= HUSK || q.culture as usize == c || q.ended.is_some() || self.towns[o as usize].folk.is_empty() {
                continue;
            }
            let how = self.between(ti as u16, o);
            let far = { let s = &self.land.history.places[ti]; ((q.x - s.x) as f32).hypot((q.z - s.z) as f32) };
            if how < -0.45 && far < 5200.0 {
                let greed = 0.35 * head.aggro - 0.25 * head.empathy - 0.2 * head.agree + (-how - 0.45) * 0.8 + 0.2 * (self.towns[o as usize].treasury / 900.0).min(1.0);
                v.push((greed - 0.15, Aim::Raid(o), (q.x >> 5, q.z >> 5)));
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        // ---- talked over first, if there is anybody to talk it over with
        if v.first().is_some_and(|x| x.0 >= 0.24) && self.worth_asking(ti as u16) {
            let best: Vec<(f32, Aim)> = v.iter().take(6).map(|x| (x.0, x.1)).collect();
            match self.weigh_up(ti, &best) {
                Some(None) => return,
                Some(Some(a)) => {
                    v.iter_mut().for_each(|x| x.0 += a.toward(aim_key(x.1)));
                    // they may be told to leave well alone
                    let stay = a.toward(STAY);
                    v.iter_mut().for_each(|x| x.0 -= stay.max(0.0));
                    v.sort_by(|a, b| b.0.total_cmp(&a.0));
                }
                None => {}
            }
        }
        let Some((w, aim, cell)) = v.into_iter().next() else { return };
        let about = format!("What {} does about what has been found", self.land.history.places[ti].name);
        if w < 0.3 || self.rng.f32() > w * 0.55 {
            self.verdict(&about, "nothing, today");
            return;
        }
        let done = aim.text(self);
        if self.send(ti, aim, cell) {
            self.verdict(&about, format!("sent people {done}"));
        }
    }

    /// What speaks for each of the things a place could send people out for.
    fn weigh_up(&mut self, ti: usize, v: &[(f32, Aim)]) -> Option<Option<super::advice::Advice>> {
        use super::advice::*;
        self.advised(Matter::Venture(ti as u16), 1.0, |s| {
            let q = &s.land.history.places[ti];
            let t = &s.towns[ti];
            let mut facts = vec![format!("{} people live there; {:.0} coins in the chest{}.", s.souls(ti), t.treasury, if t.alarm > 0.3 { "; they are afraid" } else { "" })];
            let mut ways: Vec<Way> = vec![];
            for (w, aim) in v {
                let text = match *aim {
                    Aim::Fetch(f) => match t.finds.iter().find(|q| q.id == f) { Some(f) => format!("send people to bring home some of what was found: {}", f.what), None => continue },
                    Aim::Seek(i) => format!("send people to look for {}, who has not come back", s.p(i).name()),
                    Aim::Under(f) => match t.finds.iter().find(|q| q.id == f) { Some(f) if f.trips > 0 => "send people further down the cave they have been in before".into(), Some(_) => "send people with torches into the cave that was found, to see how far down it goes".into(), None => continue },
                    Aim::Call(o) | Aim::Raid(o) => {
                        let p = &s.land.history.places[o as usize];
                        facts.push(format!("{} is {} place of {} people, of {}. How they stand: {:+.1} of 1.", p.name, if p.culture == q.culture { "a" } else { "a foreign" }, s.souls(o as usize), crate::civ::style::PEOPLES[(p.culture as usize).min(8)], s.between(ti as u16, o)));
                        facts.extend(s.land.history.lore.bonds_of(q.id).filter(|b| b.other(q.id) == o).map(|b| b.text.clone()));
                        if matches!(aim, Aim::Call(_)) { format!("call on the people of {}, and offer to trade", p.name) } else { format!("fall upon {}, and take what one can", p.name) }
                    }
                    Aim::See => continue,
                };
                if !ways.iter().any(|w| w.text == text) {
                    ways.push(Way { key: aim_key(*aim), text, own: *w });
                }
            }
            ways.push(Way { key: STAY, text: "leave well alone, and mind their own fields".into(), own: 0.0 });
            Some(Question { matter: Matter::Venture(ti as u16), who: s.head_of(ti), about: format!("What {} does about what has been found", q.name), facts, ways, asked: 0.0, until: 0.0, sent: false })
        })
    }

    /// By the fire, the whole of a night: go on, or turn back?
    pub(super) fn sleep_on_it(&mut self, k: usize) {
        use super::advice::*;
        let t = &self.treks[k];
        let (id, home, lead, at) = (t.id, t.home, t.lead, t.to);
        let me = self.p(PLAYER).at;
        if t.back || !(self.worth_asking(home) || (at[0] - me[0]).hypot(at[2] - me[2]) < 3000.0) {
            return;
        }
        self.advised(Matter::Road(id), 11.0, |s| {
            let t = s.treks.iter().find(|t| t.id == id)?;
            let h = &s.land.history.places[home as usize];
            let far = (at[0] - h.x as f32).hypot(at[2] - h.z as f32) / 1000.0;
            let mut facts = vec![
                format!("They are {far:.1} km {} of {}, {} of them, {} nights out, with bread for {:.1} days each.", super::talk::compass(at[0] as i32 - h.x, at[2] as i32 - h.z), h.name, t.who.len(), t.nights, t.food.max(0.0)),
                format!("They went out {}.", t.aim.text(s)),
            ];
            let hurt: Vec<String> = t.who.iter().filter(|i| s.p(**i).body.plight() > 0.12).map(|i| s.p(*i).given.clone()).collect();
            if !hurt.is_empty() { facts.push(format!("{} is hurt.", hurt.join(" and "))) }
            facts.push(if t.finds.is_empty() { "They have found nothing yet.".into() } else { format!("They have found {}.", t.finds.iter().map(|f| f.what.clone()).collect::<Vec<_>>().join("; ")) });
            facts.extend(t.notes.iter().rev().take(4).rev().map(|n| format!("From the notebook: {n}")));
            let bold = s.p(lead).nature().temper.novelty;
            Some(Question { matter: Matter::Road(id), who: lead, about: format!("{} and company: on, or home", s.p(lead).given), facts, ways: vec![Way { key: 1, text: "go on, further out".into(), own: 0.55 + 0.25 * bold }, Way { key: 0, text: "turn back, while there is bread".into(), own: 0.45 }], asked: 0.0, until: 0.0, sent: false })
        });
    }

    /// A few people round a fire, with hardly a coin between them and something under their coats; and over the hill
    /// somebody has lit a lamp.
    pub(super) fn prowl(&mut self, ti: usize) {
        let clock = self.clock;
        let band: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| { let p = self.p(*i); p.role == Role::Raider && p.adult(&clock) && !self.live.contains(i) }).collect();
        if band.len() < 2 || self.treks.iter().any(|t| t.home as usize == ti) {
            return;
        }
        let n = band.len() as f32;
        let poor = (1.0 - band.iter().map(|i| self.p(*i).coins).sum::<f32>() / n / 40.0).clamp(0.0, 1.0);
        let bold = band.iter().map(|i| { let t = self.p(*i).nature().temper; t.aggro - 0.5 * t.empathy }).sum::<f32>() / n;
        if !self.rng.chance((0.02 + 0.07 * poor + 0.05 * bold).clamp(0.005, 0.12)) {
            return;
        }
        // somewhere near, with something in the chest and not too many at the gate
        let s = &self.land.history.places[ti];
        let to = self.land.history.places.iter().filter(|q| q.id as usize != ti && q.culture < HUSK && q.ended.is_none()).filter_map(|q| {
            let far = ((q.x - s.x) as f32).hypot((q.z - s.z) as f32);
            let folk = &self.towns.get(q.id as usize)?.folk;
            if far > 2800.0 || folk.is_empty() || folk.iter().any(|i| self.p(*i).role == Role::Raider) {
                return None;
            }
            let guns = folk.iter().filter(|i| self.p(**i).role.law()).count() as f32;
            Some(((self.towns[q.id as usize].treasury / 300.0).min(1.5) - far / 2800.0 - guns * 0.12, q.id, (q.x >> 5, q.z >> 5)))
        });
        if let Some((_, o, cell)) = to.max_by(|a, b| a.0.total_cmp(&b.0)) {
            self.send(ti, Aim::Raid(o), cell);
        }
    }

    /// Get a party together for something in particular.
    pub fn send(&mut self, ti: usize, aim: Aim, cell: (i32, i32)) -> bool {
        let clock = self.clock;
        let want = match aim { Aim::Fetch(_) => 3 + self.rng.below(3), Aim::Seek(_) => 3, Aim::Call(_) => 2 + self.rng.below(2), Aim::Raid(_) => 5 + self.rng.below(5), Aim::Under(_) => 3, Aim::See => 2 };
        let mut v: Vec<(f32, Id)> = vec![];
        for i in self.towns[ti].folk.clone() {
            let p = self.p(i);
            // (whoever has lived off other people all their life does not leave off at sixty)
            let old = if p.role == Role::Raider { 70.0 } else { 60.0 };
            if i <= PLAYER || p.made() || !p.adult(&clock) || p.age(&clock) > old || self.live.contains(&i) || p.follows != 0 || p.plight.is_some() || p.body.plight() > 0.2 || self.trek_ix(i).is_some() || self.is_away(i) || matches!(p.role, Role::Stock | Role::Ruler) {
                continue;
            }
            let t = p.nature().temper;
            let s = match (aim, p.role) {
                (Aim::Fetch(_), Role::Miner | Role::Woodcutter | Role::Labourer) => 0.9,
                (Aim::Fetch(_) | Aim::Seek(_), Role::Explorer | Role::Hunter) => 0.7,
                (Aim::Fetch(_), Role::None | Role::Wanderer | Role::Farmer) => 0.4,
                (Aim::Seek(q), _) if p.tie(q).is_some_and(|t| t.like > 0.35) => 0.9,
                (Aim::Seek(_), Role::Guard | Role::None | Role::Wanderer) => 0.4,
                (Aim::Call(_), Role::Trader | Role::Mayor) => 0.9,
                (Aim::Call(_), Role::Explorer | Role::Courier | Role::Clerk | Role::Banker | Role::Priest) => 0.6,
                (Aim::Raid(_), Role::Soldier | Role::Raider | Role::Gladiator) => 1.0,
                (Aim::Raid(_), Role::Guard | Role::Hunter) => 0.6,
                (Aim::Raid(_), Role::None | Role::Labourer) if t.aggro > 0.6 => 0.5,
                (Aim::Under(_), Role::Explorer | Role::Miner) => 0.9,
                (Aim::Under(_), Role::Hunter | Role::Guard | Role::Wanderer | Role::None) => 0.35 + 0.2 * t.novelty,
                (Aim::See, Role::Explorer) => 1.0,
                _ => continue,
            };
            v.push((s + 0.15 * t.novelty + 0.3 * hash01(i as u64, &[clock.day()]), i));
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.truncate(want);
        if v.len() < 2.min(want) {
            return false;
        }
        let who: Vec<Id> = v.iter().map(|x| x.1).collect();
        // somebody who has been there shows the way, if they can be had
        let lead = who.iter().copied().find(|i| self.p(*i).role == Role::Explorer).unwrap_or(who[0]);
        self.drop_errand(lead);
        match self.go(lead, who, aim, cell, vec![]) {
            Some(e) => {
                self.set(lead, e);
                true
            }
            None => {
                self.next(lead);
                false
            }
        }
    }

    /// How two places stand with one another: what has passed between them, or what their peoples think.
    pub fn between(&self, a: u16, b: u16) -> f32 {
        self.pacts.get(&pair(a, b)).copied().unwrap_or_else(|| {
            let (c, d) = (self.land.history.places[a as usize].culture as usize, self.land.history.places[b as usize].culture as usize);
            let old = if c == d { 0.5 } else if c < 9 && d < 9 { self.land.history.ties[c][d] } else { return -1.0 };
            // and what is told of the two of them in particular (`civ::annals`)
            (old + self.bonds.get(&pair(a, b)).copied().unwrap_or(0.0) * 0.6).clamp(-1.0, 1.0)
        })
    }

    /// Hats off, something small wrapped in cloth, and a great deal depends on who happens to open the door.
    fn good_day(&mut self, k: usize, lead: Id, home: u16, to: u16) {
        let host = self.head_of(to as usize);
        if host == 0 {
            return;
        }
        if let Some(t) = self.first_met(to, lead) {
            self.note(k, t);
        }
        let (a, b) = (self.p(lead).nature().temper, self.p(host).nature().temper);
        let old = self.between(home, to);
        let talk = self.p(lead).skill(Skill::Talk).max(self.p(lead).skill(Skill::Trade));
        let v = (old * 0.6 + 0.25 * talk + 0.12 * a.agree + 0.16 * b.agree + 0.08 * b.open - 0.14 * b.aggro + self.rng.normal(0.08, 0.16)).clamp(-1.0, 1.0);
        self.settled_between(home, to, v);
        self.meet(lead, host, 1.5);
        for (t, o) in [(home, to), (to, home)] {
            self.has_met(t as usize, o);
            if !self.towns[t as usize].met.contains(&o) {
                self.towns[t as usize].met.push(o);
            }
        }
        let (x, y) = (self.land.history.places[home as usize].name.clone(), self.land.history.places[to as usize].name.clone());
        let text = if v > super::council::AGREED {
            // carts will follow, and in time something for them to run on (`think_of_a_road` sees to it, if they are busy with another)
            let there = self.land.roads.joined(self.land.roads.door(home as usize), self.land.roads.door(to as usize));
            if !there {
                self.road_to(home as usize, to, self.width_between(home, to));
            }
            format!("{x} and {y} have agreed to buy from one another{}", if there { "" } else { ", and there is to be a road" })
        } else if v > super::council::FOES {
            format!("the people of {y} were polite to the people of {x}, and shut the door")
        } else {
            for i in [home, to] {
                self.towns[i as usize].alarm = (self.towns[i as usize].alarm + 0.1).min(1.0);
            }
            format!("{} went from {x} to say good day in {y} and was sent home with a stone through a hat", self.name(lead))
        };
        self.note(k, format!("{}.", names::cap(&text)));
        let n = News { t: self.clock.t, town: home, act: if v > super::council::AGREED { Deed::Paid } else { Deed::Explored }, by: lead, to: host, text };
        for t in [home, to] {
            self.towns[t as usize].news.push(News { town: t, ..n.clone() });
        }
        self.notable.push(n);
    }

    /// How something that has just happened is told afterwards. (Raiders come when they get there, and that is seldom in the small hours)
    fn hour_of_it(&self) -> (&'static str, &'static str) {
        if self.clock.is_night() { ("in the night", "night") } else { ("in broad daylight", "day") }
    }

    /// With nobody looking on, it goes the way such things go.
    fn fall_upon(&mut self, k: usize, home: u16, to: u16) {
        let clock = self.clock;
        // (by what each of them has, and whether they know what to do with it)
        let arms = |s: &Society, i: Id| s.strength(i);
        let who: Vec<Id> = self.treks[k].who.iter().copied().filter(|i| !self.live.contains(i)).collect();
        let ours: f32 = who.iter().map(|i| arms(self, *i)).sum();
        let up: Vec<Id> = self.towns[to as usize].folk.iter().copied().filter(|i| self.p(*i).adult(&clock) && !self.live.contains(i) && (self.p(*i).role.law() || self.rng_peek(*i) < 0.12)).collect();
        let theirs: f32 = up.iter().map(|i| arms(self, *i)).sum::<f32>() * 0.8;
        let odds = (ours + 0.5) / (ours + theirs + 1.0);
        let won = self.rng.chance(odds);
        let (x, y) = (self.land.history.places[home as usize].name.clone(), self.land.history.places[to as usize].name.clone());
        // some do not come home
        let mut dead = vec![];
        for (side, risk) in [(&who, 0.10 * (1.0 - odds)), (&up, 0.07 * odds)] {
            for i in side.iter().copied().take(12) {
                if self.rng.chance(risk) {
                    dead.push(i);
                }
            }
        }
        let what = self.hour_of_it().1;
        for i in dead.iter().take(3) {
            // what the fallen had in their hands goes to those who are still standing
            let ours = who.contains(i);
            self.spoils(*i, if ours { &up } else { &who }, if ours { to } else { home });
            self.die(*i, &format!("the {what} {x} came to {y}"), 0);
        }
        for i in who.iter().chain(&up) {
            if self.p(*i).alive() {
                self.spend_rounds(*i, 9);
            }
        }
        let mut took = 0.0;
        if won {
            self.plunder(&who, to);
            took = (self.towns[to as usize].treasury * self.rng.range(0.12, 0.35)).max(0.0);
            self.towns[to as usize].treasury -= took;
            self.towns[home as usize].treasury += took * 0.7;
            for i in &who {
                self.p_mut(*i).coins += took * 0.3 / who.len().max(1) as f32;
            }
            let goods: Vec<(u16, f32)> = { let mut g: Vec<(u16, f32)> = self.towns[to as usize].market.goods.iter().filter(|g| g.1.stock > 10.0).map(|(i, g)| (*i, g.stock * g.price)).collect(); g.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))); g.truncate(3); g };
            for (i, _) in goods {
                let n = (self.towns[to as usize].market.good(i).stock * 0.25).floor();
                self.towns[to as usize].market.good(i).stock -= n;
                if k < self.treks.len() {
                    self.treks[k].load.push((i, n));
                }
            }
        }
        self.tell_of_it(home, to, won, took, dead.len().min(3), up);
    }

    /// Is the player there to see what goes on in a place?
    fn looked_at(&self, town: u16) -> bool {
        let (y, m) = (self.p(PLAYER).at, &self.land.history.places[town as usize]);
        !self.live.is_empty() && self.p(PLAYER).alive() && (y[0] - m.x as f32).hypot(y[2] - m.z as f32) < self.land.towns[town as usize].radius + 90.0
    }
    /// Is this one of a party that is robbing a town just now? Which town?
    pub fn raider(&self, id: Id) -> Option<u16> {
        if !self.storming {
            return None;
        }
        self.trek_of(id).filter(|t| t.leg == Leg::Fall).and_then(|t| if let Aim::Raid(to) = t.aim { Some(to) } else { None })
    }
    /// Where they are, if there are any in this town.
    pub fn stormed(&self, town: u16) -> Option<[f32; 3]> {
        self.treks.iter().filter(|t| self.storming && t.leg == Leg::Fall && t.aim == Aim::Raid(town)).find_map(|t| t.marks.first()).map(|l| self.entry((town, *l)))
    }

    /// The same in front of somebody's eyes: nothing is reckoned. They run in, break open what is worth it, and run out again;
    /// the bell is rung, the watch turns out, and what comes of it comes of it. False if there is nothing there to take.
    fn storm(&mut self, k: usize, to: u16) -> bool {
        let who = self.treks[k].who.clone();
        let (m, y) = (self.middle(to), self.p(PLAYER).at);
        let gap = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[2] - b[2]);
        let mut v: Vec<(f32, u16)> = (0..self.land.towns[to as usize].lots.len() as u16)
            .filter(|l| self.land.stands((to, *l)))
            .filter_map(|l| {
                let f = self.lots.get(&(to, l)).filter(|f| !super::trade::civic(f.trade) && arch::ARCHES[f.trade as usize].cat != arch::Cat::Home && f.owner != PLAYER)?;
                let worth = f.coins.min(200.0) + f.stock.iter().map(|s| s.value() * s.n as f32).sum::<f32>().min(300.0);
                let e = self.entry((to, l));
                (worth > 12.0).then(|| (gap(e, y) * 0.7 + gap(e, m) * 0.3 - worth * 0.12, l))
            })
            .collect();
        if v.is_empty() || who.is_empty() {
            return false;
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(who.len().clamp(2, 5));
        let had: Vec<f32> = who.iter().map(|i| self.p(*i).coins).collect();
        let t = &mut self.treks[k];
        (t.marks, t.strong, t.purse) = (v.into_iter().map(|x| x.1).collect(), who.len() as u8, had.iter().sum());
        t.had = had;
        self.leg(k, Leg::Fall, 0.8);
        self.storming = true;
        for i in &who {
            // (from where they have got to, and not from where they last sat down)
            let at = self.whereabouts(*i);
            self.drop_errand(*i);
            // whoever is in sight goes by a plan, and not by what the diary says: with nothing to do they turn the page, and find this on the next
            if !self.live.contains(i) {
                self.p_mut(*i).at = at;
                let e = self.leg_errand(k, *i);
                self.set(*i, e);
            }
        }
        // somebody has seen torches on the road. Whoever keeps the peace runs to where the noise is
        self.towns[to as usize].alarm = 1.0;
        let (now, there) = (self.clock.t, self.entry((to, self.treks[k].marks[0])));
        // (nobody rings for whoever sits tied up in somebody's cellar, walks behind somebody, or has left to live elsewhere)
        let free = |s: &Society, i: Id| { let p = s.p(i); p.alive() && p.gait() > 0.5 && p.plight.is_none() && p.follows == 0 && s.trek_of(i).is_none() && !s.is_away(i) };
        let watch: Vec<Id> = self.towns[to as usize].folk.iter().copied().filter(|i| self.p(*i).role.law() && free(self, *i)).take(9).collect();
        if let Some(w) = watch.first() {
            self.toll(to, *w);
        }
        for i in watch {
            if self.live.contains(&i) {
                continue;
            }
            self.drop_errand(i);
            let at = self.p(i).at;
            let arrive = now + self.walk(at, there) * 0.5;
            self.set(i, Errand { goal: Goal::Guard, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive.max(now) + 40.0, from: at, to: there, why: "the bell: there are strangers in the shops".into(), task: 0, haste: true });
        }
        true
    }

    /// Such a night has an end, and be it that nobody is left who could say so.
    pub(super) fn dawn(&mut self) {
        let now = self.clock.t;
        while let Some(k) = self.treks.iter().position(|t| t.leg == Leg::Fall && now > t.until + 6.0) {
            self.onward(k);
        }
    }

    /// It is over. Who is still on their feet, and what do they have on them that they did not come with?
    fn aftermath(&mut self, k: usize) {
        let t = &self.treks[k];
        let Aim::Raid(to) = t.aim else { return };
        let (home, who, had, purse, strong) = (t.home, t.who.clone(), t.had.clone(), t.purse, t.strong as usize);
        self.storming = self.treks.iter().enumerate().any(|(i, t)| i != k && t.leg == Leg::Fall);
        let took = if had.len() == who.len() {
            // one by one: what somebody who has died, or paid for it, had brought with them is no loss of the others'
            who.iter().zip(&had).filter(|(i, _)| self.p(**i).alive()).map(|(i, h)| (self.p(*i).coins - h).max(0.0)).sum::<f32>()
        } else {
            // (a world that was put away in the middle of it, when only the sum of it was written down)
            (who.iter().filter(|i| self.p(**i).alive()).map(|i| self.p(*i).coins).sum::<f32>() - purse).max(0.0)
        };
        let dead = strong.saturating_sub(who.iter().filter(|i| self.p(**i).alive()).count());
        let up: Vec<Id> = self.towns[to as usize].folk.iter().copied().filter(|i| self.live.contains(i) || self.p(*i).role.law()).collect();
        self.tell_of_it(home, to, took > 4.0, took, dead, up);
    }

    /// What is said of it in both places, and what it does to them.
    fn tell_of_it(&mut self, home: u16, to: u16, won: bool, took: f32, n: usize, up: Vec<Id>) {
        let (x, y) = (self.land.history.places[home as usize].name.clone(), self.land.history.places[to as usize].name.clone());
        self.settled_between(home, to, self.between(home, to) - 0.35);
        self.towns[to as usize].alarm = 1.0;
        let (when, what) = self.hour_of_it();
        let text = if won { format!("people from {x} fell upon {y} {when} and carried off {took:.0} coins' worth{}", if n > 0 { format!("; {n} dead") } else { String::new() }) } else { format!("people from {x} came to {y} {when} and were seen off{}", if n > 0 { format!("; {n} dead") } else { String::new() }) };
        let news = News { t: self.clock.t, town: to, act: Deed::Lost, by: 0, to: 0, text };
        self.towns[to as usize].news.push(news.clone());
        self.towns[home as usize].news.push(News { town: home, ..news.clone() });
        self.notable.push(news);
        for i in up {
            if self.p(i).alive() {
                let m = Memory { when: self.clock.t, act: Deed::Fought, by: 0, to: 0, place: to, feel: -0.8, sure: 1.0, from: 0, note: format!("the {what} they came from {x}") };
                self.p_mut(i).remember(m);
                self.p_mut(i).mood.fear = (self.p(i).mood.fear + 0.4).min(1.0);
            }
        }
    }
    fn rng_peek(&self, i: Id) -> f32 {
        hash01(self.seed ^ i as u64, &[self.clock.day(), 0x9A1D])
    }

    /// Something that everybody in a place is talking about by supper.
    pub(super) fn cry(&mut self, town: u16, text: String) {
        self.cries.push((town, text));
        // (the oldest are forgotten over the newest; but not what has happened to whoever plays)
        let mut k = self.cries.len().saturating_sub(60);
        self.cries.retain(|c| c.0 == u16::MAX || k == 0 || { k -= 1; false });
    }

    /// Overnight: scents fade, paths nobody uses close over, old fires are lost in the grass.
    pub(super) fn fade(&mut self) {
        let now = self.clock.t;
        self.tracks.retain(|_, v| { *v *= 0.93; *v > 0.6 });
        let k = self.notable.len().saturating_sub(500);
        self.notable.drain(..k);
        for t in &mut self.towns {
            let k = t.news.len().saturating_sub(90);
            t.news.drain(..k);
        }
        self.back_since.retain(|_, t| now - *t < 12.0 * DAY);
        self.camps.retain(|c| now - c.until < 4.0 * DAY);
        self.whispers.iter_mut().for_each(|w| w.1 *= 0.93);
        self.whispers.retain(|w| w.1 > 0.08);
        // a journey is over when nobody is left to go on with it: what they wrote lies where they fell
        let mut k = 0;
        while k < self.treks.len() {
            if self.treks[k].who.iter().any(|i| self.p(*i).alive() && self.p(*i).role != Role::Stock) {
                k += 1;
                continue;
            }
            let t = self.treks.swap_remove(k);
            self.leave_notebook(&t);
            self.lost.push(t);
        }
        self.lost.retain(|t| now - t.since < 60.0 * DAY);
    }

    /// There are always a few who will go and look, however many the place has lost.
    pub(super) fn itchy_feet(&mut self, ti: usize) {
        let clock = self.clock;
        let n = self.souls(ti);
        if n < 5 || self.land.towns[ti].culture >= HUSK {
            return;
        }
        let much = self.land.map.set.strangers;
        let want = match self.land.towns[ti].kind { Size::Capital => 12, Size::Town => 9, Size::Village => 3 + (ti % 2), Size::Hamlet => 2, _ => 0 };
        let want = if (much - 1.0).abs() < 0.01 { want } else { (want as f32 * much).round() as usize }.min(n / 6).max((n >= 8 && much > 0.05) as usize);
        let have = self.towns[ti].folk.iter().filter(|i| self.p(**i).role == Role::Explorer).count();
        if have >= want {
            return;
        }
        let who = self.mortals(ti).filter(|i| { let p = self.p(*i); *i > PLAYER && p.adult(&clock) && p.age(&clock) < 55.0 && p.post.is_none() && p.children.is_empty() && matches!(p.role, Role::None | Role::Labourer | Role::Wanderer | Role::Hunter) && !self.is_away(*i) }).max_by(|a, b| { let v = |i: Id| { let t = self.p(i).nature().temper; t.novelty + 0.3 * t.open }; v(*a).total_cmp(&v(*b)) });
        if let Some(i) = who.filter(|i| self.p(*i).nature().temper.novelty > 0.0) {
            self.p_mut(i).role = Role::Explorer;
        }
    }
}

/// Somebody's fire, or what is left of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camp {
    pub at: [f32; 3],
    pub trek: u32,
    pub n: u8,
    pub since: f64,
    pub until: f64,
    pub culture: u8,
}

impl Stage {
    /// Bedding laid out round a fire, the same way every time it is asked.
    pub(super) fn beds_out(&self, at: Vec3, r: f32) -> Vec<Prop> {
        let (x0, x1) = ((at.x - r) as i32 >> 5, (at.x + r) as i32 >> 5);
        let (z0, z1) = ((at.z - r) as i32 >> 5, (at.z + r) as i32 >> 5);
        let mut v = vec![];
        for z in z0..=z1 {
            for x in x0..=x1 {
                if let Some(c) = self.store.col(x, z) {
                    v.extend(c.read().props.iter().filter(|q| q.kind == p::BEDROLL && (Vec3::from(q.pos) - at).length() < r).cloned());
                }
            }
        }
        v.sort_by_key(|q| q.id);
        v
    }

    /// Tents go up where anybody has stopped for the night within sight of here, and come down in the morning.
    /// What stays is a ring of black stones, for a few days.
    pub(super) fn make_camp(&mut self, dt: f32) {
        self.camp_t -= dt;
        if self.camp_t > 0.0 {
            return;
        }
        self.camp_t = 2.0;
        let (c, now) = (self.you.pos, self.soc.clock.t);
        let near: Vec<Camp> = self.soc.camps.iter().filter(|q| (q.at[0] - c.x).hypot(q.at[2] - c.z) < 150.0 && self.store.loaded(q.at[0] as i32, q.at[2] as i32)).copied().collect();
        for q in near {
            let key = q.trek * 64 + (q.since / DAY) as u32 % 64;
            let there = self.pitched.get(&key).map_or(0, |v| v.len());
            let awake = now < q.until;
            if awake && there == 0 {
                let mut put = vec![(p::CAMPFIRE, 0.0, 0.0, 0.0), (p::POT, 0.55, 0.25, 0.0)];
                for i in 0..q.n.max(1) {
                    let a = i as f32 / q.n.max(1) as f32 * std::f32::consts::TAU + 0.4;
                    put.push((p::BEDROLL, a.cos() * 2.5, a.sin() * 2.5, a + 1.57));
                }
                for i in 0..q.n.div_ceil(2) {
                    let a = i as f32 * 1.9 + 1.2;
                    put.push((p::TENT, a.cos() * 5.4, a.sin() * 5.4, -a - 1.57));
                }
                let mut v = vec![];
                for (kind, dx, dz, yaw) in put {
                    let (x, z) = (q.at[0] + dx, q.at[2] + dz);
                    let (h, _) = { let mut r = Reader::new(&self.store); super::space::footing(&mut r, x, q.at[1] + 1.5, z) };
                    if (h - q.at[1]).abs() > 1.6 {
                        continue;
                    }
                    self.next_prop += 1;
                    let id = self.next_prop;
                    let one = Prop { id, kind, pos: [x, h, z], yaw, culture: q.culture, tier: 1, seed: q.trek ^ id, fill: 1.0, owner: 0 };
                    if self.stand_prop(one) {
                        v.push((id, ((x.floor() as i32) >> 5, (z.floor() as i32) >> 5)));
                    }
                }
                self.pitched.insert(key, v);
            } else if !awake && there > 1 {
                // everything but the fire goes back in the bags
                let v = self.pitched.remove(&key).unwrap_or_default();
                let mut keep = vec![];
                for (i, (id, at)) in v.into_iter().enumerate() {
                    if i == 0 { keep.push((id, at)) } else { self.lift_prop(id, at.0, at.1); }
                }
                if let Some((id, at)) = keep.first().copied() {
                    if let Some(f) = self.lift_prop(id, at.0, at.1) {
                        self.stand_prop(Prop { fill: 0.0, ..f });
                    }
                }
                self.pitched.insert(key, keep);
            } else if !awake && there == 0 {
                // somebody was here
                let (h, _) = { let mut r = Reader::new(&self.store); super::space::footing(&mut r, q.at[0], q.at[1] + 1.5, q.at[2]) };
                self.next_prop += 1;
                let id = self.next_prop;
                self.stand_prop(Prop { id, kind: p::CAMPFIRE, pos: [q.at[0], h, q.at[2]], yaw: 0.0, culture: q.culture, tier: 1, seed: q.trek, fill: 0.0, owner: 0 });
                self.pitched.insert(key, vec![(id, ((q.at[0] as i32) >> 5, (q.at[2] as i32) >> 5))]);
            }
        }
        // and after that the grass has it
        let live: Vec<u32> = self.soc.camps.iter().map(|q| q.trek * 64 + (q.since / DAY) as u32 % 64).collect();
        let old: Vec<u32> = self.pitched.keys().copied().filter(|k| !live.contains(k)).collect();
        for k in old {
            for (id, at) in self.pitched.remove(&k).unwrap_or_default() {
                self.lift_prop(id, at.0, at.1);
            }
        }
    }
}

/// The number a venture goes by when it is talked over.
fn aim_key(a: Aim) -> i64 {
    match a { Aim::See => 0, Aim::Seek(i) => 1 << 32 | i as i64, Aim::Fetch(f) => 2 << 32 | f as i64, Aim::Call(t) => 3 << 32 | t as i64, Aim::Raid(t) => 4 << 32 | t as i64, Aim::Under(f) => 6 << 32 | f as i64 }
}
const STAY: i64 = 5 << 32;

fn pair(a: u16, b: u16) -> (u16, u16) {
    (a.min(b), a.max(b))
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use std::sync::Arc;

    /// What two places have agreed on lasts: carts go there however far it is, whatever else is built in the world and whenever the
    /// world is opened again. A raid ends it.
    #[test]
    fn an_agreement_holds() {
        use super::super::yard::Stuff;
        let mut s = world(5);
        let fit = |s: &Society, t: u16| s.towns[t as usize].folk.len() > 20 && s.land.towns[t as usize].culture < HUSK && matches!(s.land.towns[t as usize].kind, Size::Town | Size::Capital | Size::Village);
        let a = (0..s.towns.len() as u16).find(|t| fit(&s, *t) && s.neighbours(*t as usize).len() == 6).expect("a place with neighbours");
        let near = s.neighbours(a as usize);
        let b = (0..s.towns.len() as u16).rev().find(|t| *t != a && fit(&s, *t) && !near.contains(t) && s.land.roads.joined(s.land.roads.door(a as usize), s.land.roads.door(*t as usize))).expect("somewhere far off with a road to it");
        assert!(!s.neighbours(b as usize).contains(&a));
        s.settled_between(a, b, 0.6);
        assert!(s.neighbours(a as usize).contains(&b) && s.neighbours(b as usize).contains(&a), "no carts between two that have agreed");
        // a road is finished somewhere else, a village is founded, the world is put away and opened: all that is reckoned again
        s.near.clear();
        assert!(s.neighbours(a as usize).contains(&b), "forgotten as soon as anything else happens");
        // what is short here and plentiful there comes over
        let i = Stuff::Metal as usize;
        for t in s.neighbours(a as usize) {
            s.towns[t as usize].yard.have[i] = 0.0;
        }
        (s.towns[a as usize].yard.have[i], s.towns[a as usize].yard.want[i], s.towns[a as usize].treasury) = (0.0, 90.0, 900.0);
        s.towns[b as usize].yard.have[i] = 2000.0;
        s.carts(a as usize);
        assert!(s.towns[a as usize].yard.have[i] > 9.0, "nobody drove");
        // ---- and then one night
        s.settled_between(a, b, -0.6);
        assert!(!s.neighbours(a as usize).contains(&b) && !s.neighbours(b as usize).contains(&a));
        let home = *near.iter().find(|t| s.pacts.get(&pair(a, **t)).is_none()).expect("a neighbour");
        s.settled_between(a, home, -0.9);
        assert!(!s.neighbours(a as usize).contains(&home), "carts still go to people one has fallen out with");
        // ---- what is told of a raid afterwards, in both places and by whoever was there, says at what time of the day it was
        let who = s.towns[a as usize].folk[0];
        for (h, when, what) in [(11.0, "in broad daylight", "the day they came"), (25.5, "in the night", "the night they came")] {
            s.clock.t = ((s.clock.t / DAY).floor() * 24.0 + h) * HOUR;
            s.p_mut(who).memory.clear();
            s.tell_of_it(home, a, true, 30.0, 0, vec![who]);
            for t in [a, home] {
                let n = s.towns[t as usize].news.last().expect("nobody talks about it");
                assert!(n.text.contains(when), "at {}: {}", s.clock.clock(), n.text);
            }
            assert!(s.p(who).memory.iter().any(|m| m.note.starts_with(what)), "{:?}", s.p(who).memory.iter().map(|m| m.note.clone()).collect::<Vec<_>>());
        }
    }

    /// People who come to rob a town that the player stands in are seen to do it: they run from door to door, the bell is rung,
    /// people run or stand up to them, they carry off what they carry off, and both places remember it. Where nobody looks on it
    /// is reckoned, and comes to the same sort of thing. And whoever has robbed a place does not sleep in it.
    #[test]
    fn they_come_in_the_night() {
        use super::super::aware::Plight;
        use super::super::hours::tests::lay;
        use super::super::live::{yaw_of, Focus, Pace, React, Seen as Glance, Stay, Step};
        use super::super::stage::{Event, Stage};
        use crate::anim::clip::Act;
        use glam::Vec3;
        let gap = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[2] - b[2]);
        let mut s = world(5);
        let shops = |s: &Society, t: usize| s.lots.iter().filter(|(l, f)| l.0 as usize == t && !f.staff.is_empty() && f.coins > 15.0 && arch::ARCHES[f.trade as usize].cat == arch::Cat::Shop).count();
        let watch = |s: &Society, t: usize| s.towns[t].folk.iter().filter(|i| s.p(**i).role.law() && s.trek_of(**i).is_none()).count();
        // (where there are androids at the gate it is over before anybody has got as far as a door)
        let to = (0..s.towns.len()).filter(|t| s.land.towns[*t].culture < HUSK && !crate::droid::book::MAKERS.contains(&s.land.towns[*t].culture) && s.land.towns[*t].kind == Size::Town && watch(&s, *t) >= 2).max_by_key(|t| shops(&s, *t)).expect("a town with a watch") as u16;
        // ---- far away, where nobody sees it
        let mut near: Vec<usize> = (0..s.towns.len()).filter(|t| *t != to as usize && s.land.towns[*t].culture < HUSK && s.land.towns[*t].culture != s.land.towns[to as usize].culture && s.towns[*t].folk.len() > 60).collect();
        near.sort_by_key(|t| { let (a, b) = (&s.land.history.places[*t], &s.land.history.places[to as usize]); (a.x - b.x).pow(2) + (a.z - b.z).pow(2) });
        let send = |s: &mut Society, home: usize| {
            let q = s.land.history.places[to as usize].clone();
            if !s.send(home, Aim::Raid(to), (q.x >> 5, q.z >> 5)) {
                return None;
            }
            let k = s.treks.len() - 1;
            // they lie in the grass at the edge of it, and it is half past one
            let (m, r) = (s.middle(to), s.land.towns[to as usize].radius);
            let edge = [m[0] + r * 0.8, m[1], m[2]];
            let now = s.clock.t;
            let t = &mut s.treks[k];
            (t.leg, t.from, t.to, t.began, t.until) = (Leg::Walk, edge, edge, now - 60.0, now);
            t.way.clear();
            for i in t.who.clone() {
                s.p_mut(i).at = edge;
            }
            Some(k)
        };
        s.advance((s.clock.t / DAY).floor() * DAY + DAY + 1.5 * HOUR);
        s.p_mut(PLAYER).at = [100.0, 70.0, 100.0];
        // the nearest that has people for such a thing, and a way there
        let (home, k) = near.iter().find_map(|t| send(&mut s, *t).map(|k| (*t as u16, k))).expect("nobody will go");
        let before = s.between(home, to);
        // (whoever comes somewhere new may stop to look at something first)
        let go_in = |s: &mut Society, id: u32| {
            for _ in 0..12 {
                let Some(k) = s.treks.iter().position(|t| t.id == id) else { return };
                if s.treks[k].back || s.treks[k].leg == Leg::Fall {
                    return;
                }
                let now = s.clock.t;
                (s.treks[k].leg, s.treks[k].until) = (Leg::Walk, now);
                s.treks[k].way.clear();
                s.onward(k);
            }
        };
        // when it is over they are on their way, and there is no tent of theirs in the place
        let off = |s: &Society, id: u32| {
            let (m, r) = (s.middle(to), s.land.towns[to as usize].radius);
            assert!(s.camps.iter().all(|c| c.trek != id || gap(c.at, m) > r), "they have lain down to sleep where they have been robbing");
            if let Some(t) = s.treks.iter().find(|t| t.id == id) {
                assert!(t.back && t.leg == Leg::Walk && cell_of(t.to) != cell_of(t.from), "they are still there: {:?}, {:.0} m from the middle of it", t.leg, gap(t.to, m));
            }
        };
        let id = s.treks[k].id;
        go_in(&mut s, id);
        assert!(!s.storming && s.between(home, to) < before - 0.2, "{} and then {}", before, s.between(home, to));
        assert!(s.towns[to as usize].news.iter().any(|n| n.text.contains("in the night")) && s.towns[home as usize].news.iter().any(|n| n.text.contains("in the night")));
        off(&s, id);
        // ---- six of them, with forty coins each, as it goes when somebody is there to see it: who comes, who is called out, and what is told of it
        let band = |s: &mut Society, home: usize, to: u16| {
            let (clock, q) = (s.clock, s.land.history.places[to as usize].clone());
            let fit = |i: &Id| { let p = s.p(*i); p.adult(&clock) && p.age(&clock) < 50.0 && p.body.plight() < 0.1 && p.body.gait() > 0.9 && !p.role.law() && !matches!(p.role, Role::Stock | Role::Ruler) && p.plight.is_none() && p.follows == 0 && !s.live.contains(i) && s.trek_of(*i).is_none() && !s.is_away(*i) };
            let who: Vec<Id> = s.towns[home].folk.iter().copied().filter(fit).take(6).collect();
            if who.len() < 6 {
                return None;
            }
            // (they do not go hungry)
            s.towns[home].market.good(item::goods(p::BREAD)).stock += 900.0;
            s.drop_errand(who[0]);
            let Some(e) = s.go(who[0], who.clone(), Aim::Raid(to), (q.x >> 5, q.z >> 5), vec![]) else {
                s.next(who[0]);
                return None;
            };
            s.set(who[0], e);
            who.iter().for_each(|i| s.p_mut(*i).coins = 40.0);
            Some(s.treks.len() - 1)
        };
        // the last stretch of the way is behind them: that is where the diary has them, though it does not write it down until they do something else
        let in_the_square = |s: &mut Society, k: usize, to: u16| {
            let (m, now) = (s.middle(to), s.clock.t);
            let was = [m[0] + 170.0, m[1], m[2]];
            let t = &mut s.treks[k];
            (t.leg, t.from, t.to, t.began, t.until) = (Leg::Walk, was, m, now - 60.0, now);
            t.way.clear();
            for i in t.who.clone() {
                s.drop_errand(i);
                s.p_mut(i).at = was;
                let e = s.leg_errand(k, i);
                s.set(i, e);
            }
        };
        let (home, k) = near.iter().find_map(|t| band(&mut s, *t, to).map(|k| (*t as u16, k))).expect("nobody else will go");
        let (id, who, m) = (s.treks[k].id, s.treks[k].who.clone(), s.middle(to));
        // (one of the watch sits tied up in somebody's cellar)
        let some = |s: &Society, n: usize| { let c = s.clock; s.towns[to as usize].folk.iter().copied().filter(|i| { let p = s.p(*i); p.adult(&c) && p.age(&c) < 60.0 && p.body.plight() < 0.1 && p.body.gait() > 0.9 && p.plight.is_none() && p.follows == 0 && !matches!(p.role, Role::Stock | Role::Ruler) && s.trek_of(*i).is_none() && !s.is_away(*i) }).nth(n).expect("somebody") };
        let held = some(&s, 0);
        let (role, cellar) = (s.p(held).role, [m[0] + 40.0, m[1] - 5.0, m[2]]);
        s.drop_errand(held);
        let q = s.p_mut(held);
        (q.role, q.at, q.plight) = (Role::Guard, cellar, Some(Box::new(Plight { sure: 0.9, ..Default::default() })));
        s.next(held);
        in_the_square(&mut s, k, to);
        assert!(s.storm(k, to) && who.iter().all(|i| s.raider(*i) == Some(to)));
        assert!(s.errands[held as usize].as_ref().is_some_and(|e| e.goal == Goal::Captive) && s.p(held).at == cellar, "a bell, and the ropes fall off: {}", s.status(held));
        for i in &who {
            let e = s.errands[*i as usize].as_ref().expect("a door to go to");
            assert!(e.goal == Goal::Steal && gap(e.from, m) < 4.0, "from the square to the first door by way of a milestone {:.0} m off", gap(e.from, m));
        }
        // one of them falls, and each of the others has seven coins that they did not come with
        s.die(who[5], "a blow", 0);
        who[..5].iter().for_each(|i| s.p_mut(*i).coins = 47.0);
        s.clock.t = s.treks[k].until;
        s.onward(k);
        assert!(!s.storming);
        for t in [to, home] {
            let n = s.towns[t as usize].news.iter().rev().find(|n| n.act == Deed::Lost).expect("nobody talks about it");
            assert!(n.text.contains("in the night and carried off 35 coins' worth; 1 dead"), "{}", n.text);
        }
        off(&s, id);
        let q = s.p_mut(held);
        (q.role, q.plight) = (role, None);
        s.drop_errand(held);
        s.next(held);
        s.tolled.clear();
        // ---- and with somebody in the square
        let mut st = Stage::new(s, Default::default());
        let c = st.soc.middle(to);
        lay(&st, c, 4);
        let y = Vec3::from(c) + Vec3::new(0.0, 1.0, 0.0);
        (st.you.pos, st.you.here) = (y, true);
        let t = st.soc.clock.t;
        let me = st.soc.p_mut(PLAYER);
        (me.at, me.died, me.born, me.town) = (y.into(), None, t - 30.0 * 48.0 * DAY, to);
        for _ in 0..60 {
            st.tick(0.05);
        }
        st.soc.p_mut(PLAYER).at = y.into();
        // (from where they came before, if there is anybody left there who would)
        let (home, k) = std::iter::once(&(home as usize)).chain(&near).find_map(|t| band(&mut st.soc, *t, to).map(|k| (*t as u16, k))).expect("and nobody a third time");
        let before = st.soc.between(home, to);
        let (id, who) = (st.soc.treks[k].id, st.soc.treks[k].who.clone());
        // they have walked in like any other strangers, and stand about; and one of the watch beside them has been looking at them all the while
        in_the_square(&mut st.soc, k, to);
        who.iter().for_each(|i| st.embody(*i));
        let on: Vec<Id> = who.iter().copied().filter(|i| st.get(*i).is_some()).collect();
        assert!(on.len() * 2 > who.len(), "{} of {} are in the square", on.len(), who.len());
        let (guard, by) = (some(&st.soc, 1), st.get(on[0]).expect("in the square").pos);
        st.dismiss(guard);
        st.soc.p_mut(guard).role = Role::Guard;
        let (at, now) = (st.step_off(by, 4, |q| ((q - by).length() - 3.2).abs()).expect("room beside them"), st.soc.clock.t);
        st.soc.drop_errand(guard);
        st.soc.set(guard, Errand { goal: Goal::Guard, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 90.0, from: at.into(), to: at.into(), why: "a look round the square".into(), task: 0, haste: false });
        st.put_here(guard, at);
        for (a, b) in on.iter().flat_map(|i| [(guard, *i), (*i, guard)]) {
            let at = st.get(b).expect("in the square").eye();
            st.get_mut(a).expect("in the square").seen.push(Glance { id: b, at, sure: 1.0, clear: 1.0, t: 0.0 });
        }
        go_in(&mut st.soc, id);
        assert!(st.soc.storming, "{:?}", st.soc.treks.iter().find(|t| t.id == id).map(|t| (t.leg, t.back, t.who.len())));
        assert!(who.iter().all(|i| st.soc.raider(*i) == Some(to)));
        // at the very next step all of them are on their way to a door, and nobody goes on standing about
        st.sit_in(0.05);
        for i in &on {
            let a = st.get(*i).expect("in the square");
            assert!(st.goal_of(*i) == Some(Goal::Steal) && a.plan.iter().any(|q| matches!(q, Step::Go { pace: Pace::Run, .. })) && !a.plan.contains(&Step::Stay(Stay::Mill)), "{} stands about: {:?}", st.soc.p(*i).name(), a.plan);
        }
        // and whoever had them down as strangers like any others looks again; and so do they
        let look = |st: &mut Stage, who: Id, at: Id| {
            let (to, until) = (st.get(at).expect("in the square").eye(), st.time + 9.0);
            let k = st.at[&who];
            let mut a = st.live[k].take().expect("in the square");
            let d = to - a.eye();
            (a.yaw, a.gaze, a.focus) = (yaw_of(d), to, Focus { at: to, who: at, pull: 2.0, until });
            for _ in 0..40 {
                st.time += 0.05;
                st.notice(&mut a, &[], 0.05);
                if matches!(a.react, React::Fight { .. }) {
                    break;
                }
            }
            let r = a.react;
            st.live[k] = Some(a);
            r
        };
        let r = look(&mut st, guard, on[0]);
        assert!(matches!(r, React::Fight { foe, .. } if who.contains(&foe)), "the watch looks on while they rob the place: {r:?}");
        let r = look(&mut st, on[0], guard);
        assert!(matches!(r, React::Fight { foe, .. } if st.soc.p(foe).role.law()), "and they do not mind the watch: {r:?}");
        // (that was to see whether they would. From here on it goes as it goes)
        st.get_mut(on[0]).expect("in the square").react = React::None;
        st.dismiss(guard);
        let (mut bell, mut seen, mut ran, mut stood, mut broke, mut own) = (false, std::collections::HashSet::new(), 0, 0, 0, 0);
        let pace = st.soc.pace;
        for n in 0..20 * 400 {
            st.tick(0.05);
            for e in st.events.drain(..) {
                bell |= matches!(e, Event::Sound { name: "bell", .. });
            }
            for i in &who {
                if let Some(a) = st.get(*i) {
                    seen.insert(*i);
                    broke += (a.act == Act::Kick || a.act == Act::PickUp) as i32;
                    own += matches!(a.react, React::Fight { foe, .. } if who.contains(&foe)) as i32;
                }
            }
            for a in st.live.iter().flatten().filter(|a| !who.contains(&a.id)) {
                match a.react {
                    React::Flee { .. } => ran += 1,
                    React::Fight { foe, .. } if who.contains(&foe) => stood += 1,
                    _ => {}
                }
            }
            if !st.soc.storming {
                eprintln!("over after {:.0} s, {pace} minutes a second", n as f32 * 0.05);
                break;
            }
        }
        eprintln!("{} of {} came past; {broke} steps at a door or a shelf, {ran} of running, {stood} of standing up to them, bell {bell}", seen.len(), who.len());
        assert!(!st.soc.storming, "it never ends");
        assert!(bell && seen.len() * 2 >= who.len() && broke > 0 && ran + stood > 0);
        // (with weapons in their hands, one behind the other: nobody takes that for a quarrel among themselves. That one of them held up
        // somebody of the town is another matter, and is remembered by whoever stood there)
        let odd = who.iter().flat_map(|i| &st.soc.p(*i).memory).filter(|m| m.act == Deed::Menaced && who.contains(&m.by) && who.contains(&m.to)).count();
        assert_eq!((own, odd), (0, 0), "they have gone for one another");
        // (it cannot be worse than as bad as it can be)
        assert!(st.soc.between(home, to) <= (before - 0.2).max(-1.0), "{before}, and now {}", st.soc.between(home, to));
        off(&st.soc, id);
        let n = st.soc.towns[to as usize].news.iter().rev().find(|n| n.text.contains("in the night")).expect("nobody talks about it");
        eprintln!("{}", n.text);
        // ---- a capital is so large that whoever stands before a shop in it may be a long way from the square. What they see is the door of the
        // shop, and who comes to it: however many people there are about, and wherever the party is said to be
        st.most = 0;
        let t = st.soc.clock.t + 1.0;
        st.let_pass(t);
        let from = |s: &Society, t: u16, a: [f32; 3]| { let q = &s.land.history.places[t as usize]; (a[0] - q.x as f32).hypot(a[2] - q.z as f32) };
        let mut v: Vec<(u16, u16)> = st.soc.lots.iter().filter(|(l, f)| {
            let t = &st.soc.land.towns[l.0 as usize];
            t.kind == Size::Capital && t.culture < HUSK && f.coins > 20.0 && f.owner != PLAYER && arch::ARCHES[f.trade as usize].cat == arch::Cat::Shop && !super::super::trade::civic(f.trade) && st.soc.land.stands(**l) && (135.0..175.0).contains(&gap(st.soc.entry(**l), st.soc.middle(l.0)))
        }).map(|x| *x.0).collect();
        v.sort_unstable();
        let shop = v.into_iter().find(|l| { let e = st.soc.entry(*l); lay(&st, e, 2); st.room_for(e.into()).is_some() }).expect("a shop a long way from the middle of a capital");
        let (big, door) = (shop.0, st.soc.entry(shop));
        // (nobody else in that town has anything worth taking)
        st.soc.lots.retain(|l, _| l.0 != big || *l == shop);
        st.you.pos = Vec3::from(door) + Vec3::new(2.0, 0.5, 2.0);
        st.soc.p_mut(PLAYER).at = st.you.pos.into();
        let mut near: Vec<usize> = (0..st.soc.towns.len()).filter(|t| st.soc.land.towns[*t].culture < HUSK && st.soc.towns[*t].folk.len() > 60 && from(&st.soc, *t as u16, door) > 1900.0).collect();
        near.sort_by_key(|t| from(&st.soc, *t as u16, door) as i32);
        let k = near.iter().find_map(|t| band(&mut st.soc, *t, big)).expect("nobody goes to the capital");
        let who = st.soc.treks[k].who.clone();
        in_the_square(&mut st.soc, k, big);
        assert!(st.soc.storm(k, big) && gap(st.soc.treks[k].at(st.soc.clock.t), door) > 122.0);
        st.soc.clock.t = who.iter().filter_map(|i| st.soc.errands[*i as usize].as_ref()).map(|e| e.arrive).fold(0.0, f64::max) + 0.1;
        st.muster();
        let n = who.iter().filter(|i| st.get(**i).is_some()).count();
        assert!(n * 2 > who.len(), "{n} of {} are to be seen, and all of them stand at the door beside one", who.len());
    }

    /// When the last of a party is gone their journey is over, and what they wrote lies where they fell. Machines that come to a
    /// town in the night take whoever is in the town, and not whoever is by a fire in the hills.
    #[test]
    fn the_last_of_them() {
        let mut s = world(5);
        let (k, n) = (s.treks.iter().position(|t| t.who.len() < 3).expect("a small party"), s.treks.len());
        let (lead, who) = (s.treks[k].lead, s.treks[k].who.clone());
        for i in &who {
            s.die(*i, "the cold", 0);
        }
        s.fade();
        assert!(s.treks.len() == n - 1 && s.treks.iter().all(|t| t.lead != lead), "the dead are still on their way");
        assert!(s.lost.iter().any(|t| t.lead == lead), "and nobody knows that they are lost");
        let works = s.land.history.places.iter().find(|p| p.kind == Size::Works).expect("a works").id;
        let town = s.land.history.capital(0).expect("a capital").id;
        let out: Vec<Id> = s.towns[town as usize].folk.iter().copied().filter(|i| s.trek_of(*i).is_some()).collect();
        assert!(!out.is_empty(), "nobody of the capital is out");
        for _ in 0..25 {
            let v = s.raid(works, town);
            assert!(v.iter().all(|i| !out.contains(i)), "somebody was taken from their camp");
        }
    }

    #[test]
    fn an_old_hand_goes_by_what_they_see() {
        let n = nose(4);
        let mut r = Rng::new(2);
        let mut off = 0.0;
        for _ in 0..300 {
            let x: Vec<f32> = (0..NOSE).map(|_| r.f32()).collect();
            off += (n.run(&x) - wise(&x)).abs() / 300.0;
        }
        assert!(off < 0.12, "off by {off}");
    }

    /// A cave is something to go down. What they bring up and what they say is there, is; and the way down is not for ever.
    #[test]
    fn a_cave_is_something_to_go_down() {
        use super::super::live::Step;
        let mut s = world(5);
        let g = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        // somewhere with something in the walls of a hollow place, well below the grass
        let mid = s.land.history.places[0].clone();
        let (cell, shown) = (0..4000)
            .map(|i| { let a = i as f32 * 0.61; let r = 6.0 + (i as f32).sqrt() * 1.3; ((mid.x >> 5) + (a.cos() * r) as i32, (mid.z >> 5) + (a.sin() * r) as i32) })
            .filter(|c| s.land.map.holds(*c) && s.land.map_at(c.0 * 32 + 16, c.1 * 32 + 16).is_none())
            .find_map(|c| { let v = inside(&g.column(c.0, c.1), &|x, z| s.may_take(x, z)); (!v.is_empty()).then_some((c, v)) })
            .expect("hollow places with something in them");
        let ti = (0..s.towns.len()).find(|t| s.towns[*t].folk.len() > 60 && s.land.towns[*t].culture < HUSK).expect("a town");
        s.next_find += 1;
        let f = s.next_find;
        s.towns[ti].finds = vec![Find { id: f, cell, at: [cell.0 * 32 + 16, 60, cell.1 * 32 + 16], what: "a cave that breathes".into(), worth: 0.6, t: s.clock.t, sort: Sort::Cave, ..Default::default() }];
        // one evening or another somebody is sent
        let mut sent = false;
        for _ in 0..120 {
            s.ventures(ti);
            if s.treks.iter().any(|t| t.aim == Aim::Under(f)) {
                sent = true;
                break;
            }
            s.treks.retain(|t| t.home as usize != ti);
        }
        assert!(sent, "it breathes, and nobody wants to know");
        let k = s.treks.iter().position(|t| t.aim == Aim::Under(f)).expect("just seen");
        assert!(s.treks[k].who.len() >= 2 && s.p(s.treks[k].lead).bag.count(TORCH) > 0, "nobody goes down there alone, or in the dark");
        s.go_under(k, f);
        let t = s.treks[k].clone();
        assert!(!t.load.is_empty(), "they came up with nothing");
        let q = t.finds.last().expect("something to tell");
        let b = id(g.column(q.at[0] >> 5, q.at[2] >> 5).get(q.at[0] & 31, q.at[1], q.at[2] & 31));
        assert_eq!(vein(b).map(|v| v.3), Some(q.item), "they said {} and it is {}", q.what, BLOCKS[b as usize].name);
        assert!(shown.iter().any(|x| x.item == q.item) || q.cell != cell);
        eprintln!("{}: {:?}", q.what, t.load);
        // four times, and then everybody knows how far down it goes
        for _ in 0..5 {
            s.go_under(k, f);
        }
        s.treks.clear();
        for _ in 0..60 {
            s.ventures(ti);
            assert!(!s.treks.iter().any(|t| t.aim == Aim::Under(f)), "still going down it");
            s.treks.clear();
        }
        // ---- whoever has stopped for something stands on the ground by it, where they can be seen: under what hangs in a tree, on the grass over
        // what lies in the hill, and only in the mouth of a cave where the mouth of the cave is
        let mut st = Stage::new(s, Default::default());
        let (at, floor) = (0..9)
            .find_map(|i| {
                let (x, z) = st.soc.land.open_ground((mid.x, mid.z), 700.0 + 400.0 * i as f32)?;
                let at = [x as f32 + 0.5, st.soc.land.level(x as f32 + 0.5, z as f32 + 0.5), z as f32 + 0.5];
                super::super::hours::tests::lay(&st, at, 1);
                st.room_for(at.into()).map(|q| (at, q.y.floor() as i32))
            })
            .expect("a field");
        let (x, z, who, now) = (at[0] as i32, at[2] as i32, t.who[0], st.soc.clock.t);
        for i in 0..25 {
            // (there is a floor up there, for whoever can fly)
            super::super::space::put(&st.store, x + 2 + i % 5, floor + 6, z + i / 5, LEAVES_OAK);
        }
        let gap = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[2] - b[2]);
        for (sort, spot) in [(Sort::Timber, [x + 4, floor + 7, z + 2]), (Sort::Ore, [x - 5, floor - 2, z + 3]), (Sort::Gems, [x + 3, floor - 38, z - 5]), (Sort::Cave, [x - 4, floor, z - 4]), (Sort::Wonder, [x + 1, floor + 9, z + 6])] {
            let f = Find { id: 900, cell: (spot[0] >> 5, spot[2] >> 5), at: spot, what: "something".into(), worth: 0.8, by: who, t: now, sort, left: 9.0, ..Default::default() };
            st.dismiss(who);
            st.soc.treks = vec![Trek { leg: Leg::Look, aim: Aim::See, back: false, began: now, until: now + 90.0, from: at, to: at, finds: vec![f], ..t.clone() }];
            st.soc.drop_errand(who);
            let e = st.soc.leg_errand(0, who);
            st.soc.set(who, e.clone());
            // (what is as large as a hill they look at from where they are)
            let by = if sort == Sort::Wonder { at } else { spot.map(|v| v as f32 + 0.5) };
            let ground = match sort { Sort::Cave => spot[1] as f32, Sort::Wonder => at[1], _ => st.soc.land.level(e.to[0], e.to[2]) };
            assert!(gap(e.to, by) < 2.5 && (e.to[1] - ground).abs() < 0.01, "{sort:?} at {spot:?}, and they are to be at {:?}", e.to);
            let near = |st: &Stage, p: [f32; 3]| gap(p, by) < 6.0 && (p[1] - st.soc.land.level(p[0], p[2])).abs() < 1.7;
            st.embody(who);
            let is = st.get(who).unwrap_or_else(|| panic!("{sort:?} at {spot:?}, and nobody is to be seen there")).pos;
            assert!(near(&st, is.into()), "{sort:?} at {spot:?}, and they are at {is}");
            // and whoever has been in sight all the while walks to the foot of it
            st.rouse(who);
            let go = st.get(who).expect("still there").plan.iter().find_map(|q| if let Step::Go { to, .. } = q { Some(*to) } else { None }).expect("somewhere to go");
            assert!(near(&st, go.into()), "{sort:?} at {spot:?}, and they walk to {go}");
        }
    }

    /// Six days of it, all over the world, with nobody looking: they go, they camp, they see things that are
    /// there, they come home and tell, and others follow.
    #[test]
    fn out_and_back() {
        let mut s = world(5);
        let start = s.clock.t;
        let (mut most, mut nights, mut party) = (0, 0, 0);
        let known = s.known.len();
        for _ in 0..24 * 6 {
            s.advance(s.clock.t + HOUR);
            most = most.max(s.treks.len());
            nights = nights.max(s.treks.iter().map(|t| t.nights).max().unwrap_or(0));
            party = party.max(s.treks.iter().map(|t| t.who.len()).max().unwrap_or(0));
            for t in &s.treks {
                assert!(t.who.contains(&t.lead), "a party without its leader");
                let p = t.at(s.clock.t);
                assert!(p[0] > 0.0 && p[2] > 0.0 && p[1] > 1.0);
                // they are where their errand says they are
                for i in &t.who {
                    if let Some(e) = &s.errands[*i as usize] {
                        assert!(e.until >= s.clock.t - HOUR * 1.1, "{} has stopped: {}", s.p(*i).given, s.status(*i));
                    }
                }
            }
        }
        let finds: Vec<&Find> = s.towns.iter().flat_map(|t| t.finds.iter()).collect();
        let mut by: std::collections::BTreeMap<String, usize> = Default::default();
        finds.iter().for_each(|f| *by.entry(format!("{:?}", f.sort)).or_insert(0) += 1);
        let all = s.people.iter().filter(|p| p.alive() && p.role == Role::Explorer).count();
        eprintln!("{all} explorers in {} places; {most} parties out at once, up to {party} strong and {nights} nights; {} cells of new country; {} finds: {by:?}", s.towns.iter().filter(|t| !t.folk.is_empty()).count(), s.known.len() - known, finds.len());
        eprintln!("{} camps, {} worn ways, {} journals, {} pacts, {} lost", s.camps.len(), s.tracks.len(), s.journals.len(), s.pacts.len(), s.lost.len());
        for n in s.notable.iter().filter(|n| n.act == Deed::Explored).take(12) {
            eprintln!("  {}", n.text);
        }
        for (who, town, _, notes) in s.journals.iter().filter(|j| j.3.len() > 4).take(2) {
            eprintln!("{} of {}:\n   {}", s.name(*who), s.land.history.places[*town as usize].name, notes.join("\n   "));
        }
        assert!(most > 40 && nights >= 2 && party >= 2, "nobody goes anywhere");
        assert!(finds.len() > 60 && by.len() >= 5, "nobody finds anything");
        assert!(!s.journals.is_empty() && s.clock.t > start);
        // what they say is there, is there
        let g = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        let fresh = Generator { map: s.land.map.clone(), over: Some(world(5).land.clone()) };
        let (mut n, mut right) = (0, 0);
        for f in finds.iter().filter(|f| matches!(f.sort, Sort::Ore | Sort::Gems | Sort::Timber)).take(40) {
            n += 1;
            let c = g.column(f.at[0] >> 5, f.at[2] >> 5);
            let b = c.get(f.at[0] & 31, f.at[1], f.at[2] & 31);
            // (a road may have been cut through it since)
            let was = fresh.column(f.at[0] >> 5, f.at[2] >> 5).get(f.at[0] & 31, f.at[1], f.at[2] & 31);
            let ok = [b, was].iter().any(|b| fast()[id(*b) as usize].flags & (f::ROCK | f::WOOD) != 0 && *b != AIR);
            if !ok {
                eprintln!("{:?} at {:?} is {}, near {:?}", f.sort, f.at, crate::world::block::BLOCKS[id(b) as usize].name, s.land.towns.iter().map(|t| (((t.x0 + t.n / 2 - f.at[0]) as f32).hypot((t.z0 + t.n / 2 - f.at[2]) as f32) - t.radius) as i32).min());
            }
            right += ok as i32;
        }
        assert!(right == n && n > 5, "{right} of {n} are what they said");
        let _ = Arc::strong_count(&s.land);
    }
}
