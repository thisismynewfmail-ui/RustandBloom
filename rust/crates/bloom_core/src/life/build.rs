//! Builders. A town that wants for something draws up designs, the people's own eye
//! picks one, and a crew puts it up block by block, each choosing the next thing to do
//! with a small network that has learned what goes well.
//!
//! Nobody is in charge. A block just laid leaves a scent that draws the next hand to it;
//! hands keep out of each other's way and drift along with the rest.

use super::hands::dig_sound;
use super::item::{Skill, *};
use super::live::*;
use super::person::{Id, *};
use super::society::*;
use super::space;
use super::stage::*;
use crate::anim::clip::Act;
use crate::civ::arch::{self, ARCHES, Cat};
use crate::civ::land::Rising;
use crate::civ::plan::Plan;
use crate::civ::canvas::KEEP;
use crate::nn::Mlp;
use crate::rng::Rng;
use crate::world::block::{self, *};
use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub type Place = (u16, u16);

/// Something going up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub lot: u16,
    /// 0 stakes in the ground .. 1 finished
    pub done: f32,
    pub since: f64,
    /// what the eye thought of it when it was only a drawing
    pub looks: f32,
    /// which blocks are in, for a site that has been put away
    #[serde(default)]
    pub laid: Vec<u32>,
}

// ------------------------------------------------------------- the eye

/// How many things the eye notices about a drawing.
pub const SEES: usize = 12;

/// A fresh eye, taught the rudiments: symmetry, light, more than one material, a roof
/// worth looking at.
pub fn eye(seed: u64) -> Mlp {
    let mut n = Mlp::new(&[SEES, 14, 8, 1], seed);
    let mut r = Rng::new(seed ^ 0xE7E);
    for _ in 0..3000 {
        let x: Vec<f32> = (0..SEES).map(|_| r.f32()).collect();
        let want = 0.30 * x[0] + 0.25 * (1.0 - (x[1] - 0.24).abs() * 3.0).max(0.0) + 0.20 * x[2] + 0.20 * x[3] + 0.12 * x[4] + 0.18 * x[5] + 0.15 * x[8] - 0.12 * x[9];
        n.teach(&x, want, 0.03);
    }
    n
}

/// What there is to notice about a plan: symmetry, openings, variety, detail, greenery,
/// roof, height, light, kinship with the neighbours, cost.
pub fn regard(p: &Plan, neighbours: &[f32; 3]) -> [f32; SEES] {
    let c = &p.c;
    let (mut same, mut both) = (0, 0);
    let (mut solid, mut open, mut detail, mut green, mut glow, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut kinds = std::collections::BTreeSet::new();
    let mut heights = vec![];
    let mut tint = [0.0f32; 3];
    for x in 0..c.w {
        for z in 0..c.d {
            let top = (0..c.h).rev().find(|y| { let s = c.get(x, *y, z); s != KEEP && s != AIR }).unwrap_or(0);
            heights.push(top as f32);
        }
        for y in 1..c.h {
            // the front, as one walks up to it
            let front = |x: i32| (0..c.d).map(|z| c.get(x, y, z)).find(|s| *s != KEEP && *s != AIR && fast()[id(*s) as usize].kind != block::Kind::Plant).unwrap_or(AIR);
            let (a, b) = (front(x), front(c.w - 1 - x));
            if a != AIR || b != AIR {
                both += 1;
                same += (id(a) == id(b)) as i32;
            }
            if a == AIR {
                continue;
            }
            let k = &BLOCKS[(id(a) as usize).min(BLOCKS.len() - 1)];
            n += 1.0;
            kinds.insert(id(a));
            match k.kind {
                block::Kind::Glass | block::Kind::Door => open += 1.0,
                _ => solid += 1.0,
            }
            if meta(a) != shape::CUBE && k.kind == block::Kind::Mat { detail += 1.0 }
            if k.flags & f::FOLIAGE != 0 || k.kind == block::Kind::Leaves { green += 1.0 }
            if k.flags & f::GLOW != 0 { glow += 1.0 }
            let t = colour(id(a));
            for i in 0..3 {
                tint[i] += t[i];
            }
        }
    }
    let n = n.max(1.0);
    let m = heights.iter().sum::<f32>() / heights.len().max(1) as f32;
    let rough = (heights.iter().map(|h| (h - m).powi(2)).sum::<f32>() / heights.len().max(1) as f32).sqrt();
    let kin = 1.0 - (0..3).map(|i| (tint[i] / n - neighbours[i]).abs()).sum::<f32>().min(1.0);
    let blocks = c.b.iter().filter(|s| **s != KEEP && **s != AIR).count() as f32;
    [
        same as f32 / both.max(1) as f32, (open / (solid + open).max(1.0)).min(1.0), (kinds.len() as f32 / 10.0).min(1.0), (detail / n * 2.5).min(1.0), (green / n * 6.0).min(1.0), (rough / 5.0).min(1.0),
        (p.storeys as f32 / 6.0).min(1.0), (glow / n * 20.0).min(1.0), kin, (blocks / 6000.0).min(1.0), (c.w as f32 / c.d.max(1) as f32 * 0.5).min(1.0), p.order.tier as f32 / 4.0,
    ]
}

/// What colour a block is from across the street, 0..1.
fn colour(k: block::Id) -> [f32; 3] {
    let c = crate::world::tex::mean(crate::world::tex::id(BLOCKS[(k as usize).min(BLOCKS.len() - 1)].tex[1]));
    [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0]
}

/// The average colour of what already stands around a lot.
fn neighbourhood(s: &Society, l: Place) -> [f32; 3] {
    let t = &s.land.towns[l.0 as usize];
    let me = &t.lots[l.1 as usize].stand;
    let (mut c, mut n) = ([0.0; 3], 0.0);
    for q in t.lots.iter().filter(|q| q.plot == 0 && (q.stand.x - me.x).abs() + (q.stand.z - me.z).abs() < 60) {
        for m in &q.mass {
            for (i, v) in [m.wall.0, m.wall.1, m.wall.2].into_iter().enumerate() {
                c[i] += v as f32 / 255.0;
            }
            n += 1.0;
        }
    }
    if n == 0.0 { [0.5; 3] } else { c.map(|v| v / n) }
}

// ------------------------------------------------------------- the order of work

/// Every block a plan asks for that the ground does not already have, first to last:
/// clear, dig, then up one course at a time, stairs before walls, doors when the walls
/// can hold them.
pub fn courses(land: &crate::civ::land::Land, l: Place) -> Vec<([i32; 3], State)> {
    let p = land.raise(l.0, l.1);
    let s = &p.stand;
    let mut v: Vec<(i32, i32, [i32; 3], State)> = vec![];
    for y in -p.plan.c.below..p.plan.c.h {
        for z in 0..p.plan.c.d {
            for x in 0..p.plan.c.w {
                let b = p.plan.c.get(x, y, z);
                if b == KEEP || b == AIR && y > 6 {
                    continue;
                }
                let (wx, wz) = s.cell(x, z);
                let k = fast()[id(b) as usize].kind;
                let climb = matches!(k, block::Kind::Ladder) || k == block::Kind::Mat && (shape::STAIR..shape::STAIR + 4).contains(&meta(b));
                let late = matches!(k, block::Kind::Door | block::Kind::Glass | block::Kind::Torch | block::Kind::Lantern | block::Kind::Vine | block::Kind::Plant | block::Kind::Model);
                let rank = if b == AIR { -1000 + (40 - y) } else { y * 10 + if climb { 0 } else if late { 14 } else { 3 } };
                // work round the walls rather than along rows
                let (cx, cz) = (x * 2 - p.plan.c.w, z * 2 - p.plan.c.d);
                let turn = ((cz as f32).atan2(cx as f32) * 100.0) as i32;
                v.push((rank, turn, [wx, y + s.y, wz], rotate_for(b, s.rot)));
            }
        }
    }
    v.sort_by_key(|a| (a.0, a.1, a.2));
    v.into_iter().map(|a| (a.2, a.3)).collect()
}
fn rotate_for(s: State, rot: u8) -> State {
    crate::civ::canvas::rotate(s, rot)
}

/// Materials that will do for one another when the right one cannot be had.
const KIN: &[&[block::Id]] = &[
    &[OAK, SPRUCE, BIRCH, TEAK, DARK_OAK, GREY_WOOD, CHERRY],
    &[OAK_LOG, SPRUCE_LOG, BIRCH_LOG, DARK_LOG, CHERRY_LOG, BEAM],
    &[COBBLE, FIELD_STONE, STONE_BRICK, MOSSY_COBBLE, LIMESTONE_BRICK, GOTHIC_BRICK, SANDSTONE_BRICK, DEEP_COBBLE],
    &[RED_BRICK, BROWN_BRICK, DARK_BRICK, YELLOW_BRICK, WHITE_BRICK, BLACK_BRICK, BLUE_BRICK],
    &[PLASTER_WHITE, PLASTER_CREAM, PLASTER_YELLOW, PLASTER_PINK, PLASTER_GREEN, PLASTER_BLUE, PLASTER_RED, PLASTER_TEAL],
    &[ROOF_RED, ROOF_BROWN, ROOF_RUST, ROOF_SLATE, ROOF_BLUE, ROOF_BLACK, ROOF_WOOD, THATCH],
    &[CONCRETE, CONCRETE_WHITE, CONCRETE_DARK, CONCRETE_PANEL],
    &[GLASS, WINDOW, LATTICE, GLASS_DARK],
    &[IRON, STEEL, STEEL_DARK, RUST_PLATE, CORRUGATED, CORRUGATED_RUST],
];

/// The nearest thing to what was asked for that is actually in stock.
pub fn stand_in(want: State, has: &mut dyn FnMut(block::Id) -> bool) -> State {
    let k = id(want);
    if has(k) {
        return want;
    }
    if let Some(row) = KIN.iter().find(|r| r.contains(&k)) {
        let c = colour(k);
        let mut v: Vec<block::Id> = row.iter().copied().filter(|i| *i != k).collect();
        let off = |i: &block::Id| { let t = colour(*i); (0..3).map(|j| (t[j] - c[j]).abs()).sum::<f32>() };
        v.sort_by(|a, b| off(a).total_cmp(&off(b)));
        if let Some(i) = v.into_iter().find(|i| has(*i)) {
            return st(i, meta(want));
        }
    }
    // somebody finds one somewhere
    want
}

impl Society {
    /// Once a night: does this town want something built, and can it pay for it?
    pub(super) fn works(&mut self, ti: usize) {
        let crew = self.towns[ti].folk.iter().filter(|i| self.p(**i).role == Role::Builder).count();
        if crew == 0 || !self.towns[ti].sites.is_empty() {
            return;
        }
        let purse = self.towns[ti].treasury;
        if purse < 60.0 || !self.rng.chance(0.30) {
            return;
        }
        // the plots still empty, and every design drawn up for each
        let t = &self.land.towns[ti];
        let mut free: FxHashMap<u8, Vec<u16>> = FxHashMap::default();
        let mut full = vec![];
        for (li, l) in t.lots.iter().enumerate().filter(|l| l.1.plot > 0) {
            if self.land.stands((ti as u16, li as u16)) { full.push(l.plot) }
            free.entry(l.plot).or_default().push(li as u16);
        }
        let mut open: Vec<u8> = free.keys().copied().filter(|p| !full.contains(p)).collect();
        open.sort_unstable();
        let Some(plot) = open.first().copied() else { return };
        let eye = &self.eyes[(t.culture as usize).min(9)];
        let homeless = self.towns[ti].folk.iter().filter(|i| self.p(**i).home.is_none()).count() as f32;
        let mut best: Option<(f32, u16, f32)> = None;
        for li in &free[&plot] {
            let l = (ti as u16, *li);
            let p = self.land.raise(l.0, l.1);
            let looks = eye.run(&regard(&p.plan, &neighbourhood(self, l)));
            let home = ARCHES[p.plan.order.arch as usize].cat == Cat::Home;
            let use_ = if home { 0.15 + homeless * 0.1 } else if t.lots.iter().any(|q| q.plot == 0 && q.order.arch == p.plan.order.arch) { 0.0 } else { 0.35 };
            let v = looks + use_ + self.rng.range(0.0, 0.12);
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, *li, looks));
            }
        }
        if let Some((_, lot, looks)) = best {
            self.break_ground(ti as u16, lot, looks);
        }
    }

    pub fn break_ground(&mut self, town: u16, lot: u16, looks: f32) {
        let cells = Arc::new(courses(&self.land, (town, lot)));
        let n = cells.len();
        self.land.rising.write().insert((town, lot), Rising { cells, laid: vec![false; n] });
        self.towns[town as usize].sites.push(Site { lot, done: 0.0, since: self.clock.t, looks, laid: vec![] });
        let a = arch::title(self.arch((town, lot)), self.land.towns[town as usize].culture);
        let news = News { t: self.clock.t, town, act: Deed::Built, by: 0, to: 0, text: format!("ground was broken for a new {a}") };
        self.towns[town as usize].news.push(news);
    }

    /// Sites come back from a save with a list of what was in.
    pub fn raise_sites(&mut self) {
        for (ti, t) in self.towns.iter_mut().enumerate() {
            for s in &mut t.sites {
                let l = (ti as u16, s.lot);
                let cells = Arc::new(courses(&self.land, l));
                let mut laid = vec![false; cells.len()];
                for i in s.laid.drain(..) {
                    if let Some(b) = laid.get_mut(i as usize) {
                        *b = true;
                    }
                }
                self.land.rising.write().insert(l, Rising { cells, laid });
            }
        }
    }

    /// Work done while nobody was looking: so many blocks, in the order of the drawing.
    pub fn labour_on(&mut self, town: u16, lot: Option<u16>, blocks: f32) {
        let Some(si) = self.towns[town as usize].sites.iter().position(|s| Some(s.lot) == lot) else { return };
        let l = (town, self.towns[town as usize].sites[si].lot);
        let mut put = vec![];
        if let Some(r) = self.land.rising.write().get_mut(&l) {
            let mut left = blocks.max(1.0) as usize;
            for (i, b) in r.laid.iter_mut().enumerate() {
                if left == 0 {
                    break;
                }
                if !*b {
                    *b = true;
                    put.push(r.cells[i]);
                    left -= 1;
                }
            }
        }
        let bill = put.len() as f32 * 0.03;
        self.towns[town as usize].treasury -= bill;
        self.laid.extend(put);
        self.measure(l);
    }

    /// How far along is it? Finishes it if there is nothing left to do.
    pub fn measure(&mut self, l: Place) {
        let (n, all) = self.land.rising.read().get(&l).map_or((0, 0), |r| (r.laid.iter().filter(|b| **b).count(), r.laid.len()));
        let Some(s) = self.towns[l.0 as usize].sites.iter_mut().find(|s| s.lot == l.1) else { return };
        s.done = n as f32 / all.max(1) as f32;
        if n >= all {
            self.open_doors(l);
        }
    }

    /// The last block is in: it has a name, an owner, and somebody to live or work there.
    fn open_doors(&mut self, l: Place) {
        let ti = l.0 as usize;
        self.towns[ti].sites.retain(|s| s.lot != l.1);
        self.land.rising.write().remove(&l);
        self.land.gone.lock().remove(&l);
        self.fresh.push((l, self.clock.t));
        let now = self.clock.t;
        self.fresh.retain(|f| now - f.1 < 14.0 * crate::time::DAY);
        let a = self.arch(l);
        for g in serves(a) {
            self.towns[ti].uses[*g as usize].push(l.1);
        }
        let clock = self.clock;
        let name = arch::title(a, self.land.towns[ti].culture);
        let by = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).role == Role::Builder).max_by(|x, y| self.p(*x).skill(Skill::Build).total_cmp(&self.p(*y).skill(Skill::Build))).unwrap_or(0);
        self.deed(Deed::Built, by, 0, l.0, Some(l), format!("the new {name}"));
        let spots = self.land.towns[ti].lots[l.1 as usize].spots.clone();
        if ARCHES[a as usize].cat == Cat::Home {
            // whoever has the least room moves in
            let mut crowd: FxHashMap<u16, u32> = FxHashMap::default();
            for i in &self.towns[ti].folk {
                if let Some(h) = self.p(*i).home {
                    *crowd.entry(h.lot).or_insert(0) += 1;
                }
            }
            let head = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).adult(&clock) && self.p(*i).coins > 10.0).max_by_key(|i| self.p(*i).home.map_or(99, |h| crowd.get(&h.lot).copied().unwrap_or(0)));
            if let Some(id) = head {
                let beds: Vec<u16> = spots.iter().enumerate().filter(|(_, s)| matches!(s.what, crate::civ::town::SpotKind::Bed(_))).map(|(i, _)| i as u16).collect();
                let mut family = vec![id];
                family.extend(Some(self.p(id).partner).filter(|p| *p > 0));
                family.extend(self.p(id).children.iter().copied().filter(|c| self.p(*c).alive() && !self.p(*c).adult(&clock)));
                for (k, who) in family.into_iter().enumerate() {
                    if !beds.is_empty() && self.p(who).town == l.0 {
                        self.p_mut(who).home = Some(Post { town: l.0, lot: l.1, spot: beds[k % beds.len()] });
                    }
                }
                let family = self.p(id).family.clone();
                let f = self.lots.entry(l).or_default();
                f.owner = id;
                f.name = format!("{family}'s {name}");
            }
            return;
        }
        // a trade wants a hand that knows it
        let bench = spots.iter().enumerate().find_map(|(i, s)| if let crate::civ::town::SpotKind::Bench(b) = s.what { Some((i as u16, b)) } else { None });
        let role = bench.map_or(Role::None, |b| super::folk::role_at(b.1, a));
        if role == Role::None {
            return;
        }
        let who = self.towns[ti].folk.iter().copied().filter(|i| { let p = self.p(*i); p.adult(&clock) && p.post.is_none() && matches!(p.role, Role::None | Role::Labourer | Role::Wanderer | Role::Beggar | Role::Courier) }).max_by(|x, y| self.p(*x).skill(role.skill()).total_cmp(&self.p(*y).skill(role.skill())));
        if let (Some(id), Some((spot, _))) = (who, bench) {
            let p = self.p_mut(id);
            p.role = role;
            p.post = Some(Post { town: l.0, lot: l.1, spot });
            let given = p.given.clone();
            let f = self.lots.entry(l).or_default();
            f.owner = id;
            f.staff = vec![id];
            f.benches = spots.iter().enumerate().filter(|(_, s)| matches!(s.what, crate::civ::town::SpotKind::Bench(_))).map(|(i, _)| (i as u16, id)).collect();
            f.stock = Bag::sized(36);
            f.coins = 40.0;
            f.trade = a;
            f.open = role.shift();
            f.name = format!("{given}'s {name}");
        }
    }

    /// Somebody has walked past and formed a view, 0 hideous .. 1 lovely. The people's
    /// eye learns from it, and so does whoever they talk to about it.
    pub fn admire(&mut self, who: Id, l: Place) -> f32 {
        let p = self.land.raise(l.0, l.1);
        let x = regard(&p.plan, &neighbourhood(self, l));
        let c = (self.land.towns[l.0 as usize].culture as usize).min(9);
        let t = self.p_mut(who).pheno().temper;
        // the curious like something different; the careful like what they know
        let own = 0.35 + 0.22 * t.open * (x[2] + x[3] - x[8]) + 0.12 * x[4] + 0.12 * x[8] + 0.10 * x[0];
        let liked = (self.eyes[c].run(&x) * 0.6 + own * 0.4 + self.rng.normal(0.0, 0.07)).clamp(0.0, 1.0);
        self.eyes[c].teach(&x, liked, 0.01);
        let (name, now) = (arch::title(self.arch(l), c as u8), self.clock.t);
        let note = format!("the new {name}, which is {}", if liked < 0.38 { "an eyesore" } else if liked < 0.60 { "no worse than the rest" } else { "a credit to the street" });
        self.p_mut(who).remember(Memory { when: now, act: Deed::Wonder, by: 0, to: 0, place: l.0, feel: liked * 1.6 - 0.8, sure: 1.0, from: 0, note });
        liked
    }
}

// ------------------------------------------------------------- the hand

/// How many things a builder weighs about each block they might lay next.
pub const WEIGHS: usize = 11;

/// The crews' shared sense of what to do next, taught the obvious before the first day.
pub fn hand(seed: u64) -> Mlp {
    let mut n = Mlp::new(&[WEIGHS, 16, 10, 1], seed);
    let mut r = Rng::new(seed ^ 0x4A2D);
    for _ in 0..5000 {
        let x: Vec<f32> = (0..WEIGHS).map(|_| r.f32()).collect();
        n.teach(&x, sensible(&x), 0.03);
    }
    n
}
/// What a foreman would say: finish the course, keep close, keep out of the way, follow
/// where the work is going.
fn sensible(x: &[f32]) -> f32 {
    0.60 * x[0] - 0.45 * x[1] + 0.30 * x[2] + 0.25 * x[3] - 0.45 * x[4] + 0.15 * x[5] + 0.12 * x[6] + 0.30 * x[7] + 0.40 * x[8] - 0.20 * x[9] - 0.50 * x[10]
}

/// What one pair of hands is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub lot: Place,
    pub cell: u32,
    pub at: [i32; 3],
    pub what: State,
    pub from: Vec3,
    pub x: [f32; WEIGHS],
    pub t: f32,
    pub phase: Phase,
    /// how many more of this the arms can hold before another trip
    pub load: u8,
    /// the nearest they have come to it
    pub near: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Fetch, Walk, Lay }

/// What the crews know between them: who has which block, where the work has been.
pub struct Crew {
    pub hand: Mlp,
    pub claims: FxHashMap<(u16, u16, u32), Id>,
    /// a scent on the ground, strongest where the last block went in
    pub scent: Vec<([i32; 3], f32)>,
    /// blocks nobody could get to, and how often they have tried
    pub shy: FxHashMap<(u16, u16, u32), u8>,
    pub laid: u32,
}
impl Crew {
    pub fn new(seed: u64) -> Crew {
        Crew { hand: hand(seed), claims: Default::default(), scent: vec![], shy: Default::default(), laid: 0 }
    }
}

impl Stage {
    /// Blocks laid by people out of sight, and scents fading. Once a step.
    pub fn catch_up(&mut self, dt: f32) {
        for q in &mut self.crew.scent {
            q.1 -= dt * 0.06;
        }
        self.crew.scent.retain(|q| q.1 > 0.0);
        let laid = std::mem::take(&mut self.soc.laid);
        for (at, s) in laid {
            if self.store.loaded(at[0], at[2]) && self.store.get(at[0], at[1], at[2]) != Some(s) {
                space::put(&self.store, at[0], at[1], at[2], s);
                self.changed((at[0], at[1], at[2]));
            }
        }
    }

    /// Where the materials are heaped: beside the way in.
    fn heap(&self, l: Place) -> Vec3 {
        Vec3::from(self.soc.entry(l))
    }

    /// Send for builders: ground is broken on the nearest free plot, if nothing is being
    /// built already, and so many hands are put to work on it. Says where.
    pub fn call_crew(&mut self, near: Vec3, hands: usize) -> Option<Place> {
        let far = |x: i32, z: i32| (x as f32 - near.x).hypot(z as f32 - near.z);
        let t = self.soc.land.towns.iter().filter(|t| !self.soc.towns[t.place as usize].folk.is_empty()).min_by(|a, b| far(a.x0 + a.n / 2, a.z0 + a.n / 2).total_cmp(&far(b.x0 + b.n / 2, b.z0 + b.n / 2)))?.clone();
        let town = t.place;
        let site = self.soc.towns[town as usize].sites.first().map(|s| s.lot);
        let lot = site.or_else(|| {
            let v = t.lots.iter().enumerate().filter(|(i, l)| l.plot > 0 && !t.lots.iter().enumerate().any(|(k, q)| q.plot == l.plot && self.soc.land.stands((town, k as u16))) && !self.soc.land.stands((town, *i as u16)));
            v.min_by(|a, b| far(a.1.stand.x, a.1.stand.z).total_cmp(&far(b.1.stand.x, b.1.stand.z))).map(|l| l.0 as u16)
        })?;
        if site.is_none() {
            self.soc.break_ground(town, lot, 0.5);
        }
        let clock = self.soc.clock;
        let mut crew: Vec<Id> = self.soc.towns[town as usize].folk.iter().copied().filter(|i| { let p = self.soc.p(*i); *i != PLAYER && p.adult(&clock) && p.alive() && p.follows == 0 && p.body.gait() > 0.6 }).collect();
        crew.sort_by_key(|i| { let p = self.soc.p(*i); (p.role != Role::Builder, p.post.is_some(), (p.skill(Skill::Build) * -100.0) as i32) });
        crew.truncate(hands);
        let entry = Vec3::from(self.soc.entry((town, lot)));
        for (k, i) in crew.iter().enumerate() {
            self.soc.drop_errand(*i);
            self.soc.errands[*i as usize] = Some(super::mind::Errand { goal: super::mind::Goal::Build, lot: Some((town, lot)), spot: u16::MAX, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 9.0 * crate::time::HOUR, from: entry.into(), to: entry.into(), why: "there is a wall to put up".into(), task: 0, haste: false });
            self.embody(*i);
            let store = self.store.clone();
            let at = self.space.beside(&store, entry, 3, |q| (q - entry).length() + k as f32 * 0.1).unwrap_or(entry);
            if let Some(a) = self.get_mut(*i) {
                a.anchored = false;
                a.pos = at + Vec3::X * 0.1 * k as f32;
                a.plan.clear();
                a.plan.push_back(Step::Stay(Stay::Build));
            }
        }
        Some((town, lot))
    }

    /// One step in the day of a builder. Returns where the feet want to go.
    pub fn build_on(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        let Some(l) = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot) else { return Vec3::ZERO };
        if a.job.as_ref().is_none_or(|j| j.lot != l) {
            a.job = self.next_block(a, l);
            if a.job.is_none() {
                // everything within reach is spoken for: stand back and look at it
                a.act = Act::HandOnHip;
                a.hold = [0; 2];
                return Vec3::ZERO;
            }
        }
        let mut j = a.job.take().expect("set above");
        j.t += dt;
        let mut want = Vec3::ZERO;
        match j.phase {
            Phase::Fetch => {
                let heap = self.heap(l);
                match self.go(a, heap, 1.7, Pace::Brisk, dt) {
                    Reach::Going(v) if j.t < 20.0 => want = v,
                    _ => {
                        a.act = Act::PickUp;
                        a.tgt = Some(heap + Vec3::Y * 0.3);
                        if j.t > 0.9 {
                            j.load = 14;
                            j.phase = Phase::Walk;
                            j.t = 0.0;
                            j.from = a.pos;
                            a.act = Act::None;
                        }
                    }
                }
            }
            Phase::Walk => {
                let c = Vec3::new(j.at[0] as f32 + 0.5, j.at[1] as f32 + 0.5, j.at[2] as f32 + 0.5);
                a.hold = [0, id(j.what)];
                let d = c - (a.pos + Vec3::Y);
                let flat = d.x.hypot(d.z);
                let near = flat < 3.0 && (-3.0..3.8).contains(&d.y) && flat > 0.6;
                let k = (l.0, l.1, j.cell);
                let shy = self.crew.shy.get(&k).copied().unwrap_or(0);
                // a long way round is still a way, so long as it gets nearer
                if flat < j.near - 0.4 {
                    (j.near, j.t) = (flat, 0.0);
                }
                // what cannot be walked to is passed up on a line, from as near as one can get
                let hoist = shy >= 2;
                if near || hoist && (flat < 4.5 || j.t > 5.0 && flat < 20.0) {
                    j.phase = Phase::Lay;
                    j.t = 0.0;
                    a.halt();
                } else {
                    let foot = if hoist { self.below(a, c, l) } else { self.foothold(a, c) };
                    match foot.map(|f| self.go(a, f, if hoist { 2.5 } else { 0.7 }, Pace::Walk, dt)) {
                        Some(Reach::Going(v)) if j.t < 12.0 => want = v,
                        _ if hoist && flat < 20.0 => j.t = 6.0,
                        _ => {
                            // it went badly: remember that, and leave it to somebody else.
                            // what is out of reach here is out of reach for the course above
                            if let Some(r) = self.soc.land.rising.read().get(&l) {
                                for (i, (at, _)) in r.cells.iter().enumerate() {
                                    let d = [at[0] - j.at[0], at[1] - j.at[1], at[2] - j.at[2]];
                                    if !r.laid[i] && d[0].abs() <= 4 && d[2].abs() <= 4 && (0..=2).contains(&d[1]) {
                                        let s = self.crew.shy.entry((l.0, l.1, i as u32)).or_insert(0);
                                        *s = (*s + 1).min(3);
                                    }
                                }
                            }
                            self.crew.hand.teach(&j.x, -0.4, 0.02);
                            self.crew.claims.remove(&k);
                            a.halt();
                            a.job = None;
                            return want;
                        }
                    }
                }
            }
            Phase::Lay => {
                let c = Vec3::new(j.at[0] as f32 + 0.5, j.at[1] as f32 + 0.5, j.at[2] as f32 + 0.5);
                self.turn(a, yaw_of(c - a.pos), dt * 1.6);
                a.act = if j.what == AIR { Act::Dig } else if fast()[id(j.what) as usize].flags & f::WOOD != 0 { Act::Hammer } else { Act::Place };
                a.tgt = Some(c);
                a.focus = Focus { at: c, who: 0, pull: 0.9, until: self.time + 0.3 };
                let k = self.soc.p(a.id).skill(Skill::Build);
                if j.t > 1.15 - 0.55 * k {
                    if !self.lay(a, &mut j) {
                        a.job = Some(j);
                        return want;
                    }
                    let load = j.load.saturating_sub(1);
                    let was = id(j.what);
                    a.job = self.next_block(a, l);
                    if let Some(n) = &mut a.job {
                        // the arms are still half full
                        if load > 0 && (id(n.what) == was || n.what == AIR) {
                            n.phase = Phase::Walk;
                            n.load = load;
                        }
                    }
                    return want;
                }
            }
        }
        a.job = Some(j);
        want
    }

    /// Put the block in. False if somebody is standing in it.
    fn lay(&mut self, a: &mut Live, j: &mut Job) -> bool {
        let at = j.at;
        if !passable(j.what) {
            let lo = Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32);
            let hit = self.shades.iter().any(|q| q.pos.x + 0.22 > lo.x && q.pos.x - 0.22 < lo.x + 1.0 && q.pos.z + 0.22 > lo.z && q.pos.z - 0.22 < lo.z + 1.0 && q.pos.y < lo.y + 0.98 && q.pos.y + q.tall > lo.y);
            if hit && j.t < 6.0 {
                return false;
            }
        }
        let town = j.lot.0 as usize;
        let mut what = j.what;
        if what != AIR && id(what) < PROP0 {
            let t = &mut self.soc.towns[town];
            let mut bill = 0.0;
            what = stand_in(what, &mut |i| t.market.buy(i, 1.0).map(|b| bill = b * 0.2).is_some());
            t.treasury -= bill;
        }
        space::put(&self.store, at[0], at[1], at[2], what);
        self.changed((at[0], at[1], at[2]));
        let c = Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5);
        self.events.push(Event::Sound { name: if what == AIR { "dig" } else if fast()[id(what) as usize].flags & f::WOOD != 0 { "hammer" } else { dig_sound(what) }, at: c, loud: 0.45 });
        self.crew.scent.push((at, 1.0));
        if self.crew.scent.len() > 90 {
            self.crew.scent.remove(0);
        }
        self.crew.claims.remove(&(j.lot.0, j.lot.1, j.cell));
        self.crew.laid += 1;
        // quick work close at hand is worth doing again
        let went = (1.0 - (a.pos - j.from).length() * 0.06 - j.t * 0.08).clamp(-0.5, 1.0);
        self.crew.hand.teach(&j.x, 0.75 * sensible(&j.x) + 0.25 * went, 0.01);
        if let Some(r) = self.soc.land.rising.write().get_mut(&j.lot) {
            if let Some(b) = r.laid.get_mut(j.cell as usize) {
                *b = true;
            }
        }
        self.soc.p_mut(a.id).practise(Skill::Build, 0.012);
        self.soc.p_mut(a.id).need.purpose = (self.soc.p(a.id).need.purpose + 0.002).min(1.0);
        if self.crew.laid % 8 == 0 {
            self.soc.measure(j.lot);
        }
        let over = self.soc.land.rising.read().get(&j.lot).is_some_and(|r| r.laid.iter().all(|b| *b));
        if over {
            self.soc.measure(j.lot);
            self.furnish(j.lot);
        }
        true
    }

    /// Carry the furniture in, all at once, on the last day.
    pub fn furnish(&mut self, l: Place) {
        let p = self.soc.land.raise(l.0, l.1);
        let (w, d) = p.stand.span();
        for cx in (p.stand.x >> 5)..=((p.stand.x + w) >> 5) {
            for cz in (p.stand.z >> 5)..=((p.stand.z + d) >> 5) {
                let Some(c) = self.store.col(cx, cz) else { continue };
                {
                    let mut c = c.write();
                    p.furnish(&mut c);
                    c.version += 1;
                    c.ground += 1;
                    c.edited = true;
                }
                self.changed((cx * 32 + 16, p.stand.y + 1, cz * 32 + 16));
            }
        }
        let what = arch::title(self.soc.arch(l), self.soc.land.towns[l.0 as usize].culture);
        self.toast(super::tidings::Tone::News, format!("The new {what} is finished."));
    }

    /// The ground under a block, or as near it as there is any, to pass things up from.
    fn below(&mut self, a: &Live, c: Vec3, l: Place) -> Option<Vec3> {
        if let Some(g) = a.goal.filter(|g| (g.x - c.x).hypot(g.z - c.z) < 4.5) {
            return Some(g);
        }
        let floor = self.heap(l).y;
        let store = self.store.clone();
        self.space.beside(&store, Vec3::new(c.x, floor, c.z), 4, |p| (p - a.pos).length() * 0.1 + (p.x - c.x).hypot(p.z - c.z) * 0.4)
    }

    /// Somewhere to stand from which a block can be reached.
    fn foothold(&mut self, a: &Live, c: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        if let Some(g) = a.goal.filter(|g| (g.x - c.x).hypot(g.z - c.z) < 3.4) {
            return Some(g);
        }
        for dy in [-1.4, -2.6, -0.4, -3.6, 0.8] {
            let me = a.pos;
            let q = self.space.beside(&store, c + Vec3::Y * dy, 2, |p| {
                let d = (p.x - c.x).hypot(p.z - c.z);
                (p - me).length() * 0.2 + (d - 1.5).abs() * 0.8 + if d < 0.7 { 6.0 } else { 0.0 }
            });
            if q.is_some() {
                return q;
            }
        }
        None
    }

    /// Weigh everything that could be laid now and take up the best of it.
    fn next_block(&mut self, a: &Live, l: Place) -> Option<Job> {
        let (cells, laid) = { let r = self.soc.land.rising.read(); let r = r.get(&l)?; (r.cells.clone(), r.laid.clone()) };
        let hand = a.hold[1];
        let crew: Vec<(Vec3, Vec3)> = self.live.iter().flatten().filter(|b| b.id != a.id && b.job.as_ref().is_some_and(|j| j.lot == l)).map(|b| (b.pos, b.job.as_ref().map_or(b.pos, |j| Vec3::new(j.at[0] as f32, j.at[1] as f32, j.at[2] as f32)))).collect();
        let mid = if crew.is_empty() { a.pos } else { crew.iter().map(|c| c.0).sum::<Vec3>() / crew.len() as f32 };
        let drift = if crew.is_empty() { Vec3::ZERO } else { (crew.iter().map(|c| c.1 - c.0).sum::<Vec3>() / crew.len() as f32).normalize_or_zero() };
        // one's own noise is one's own habit: no two people build a wall the same way
        let mut best: Option<(f32, Job)> = None;
        let mut first = None;
        let mut n = 0;
        for (i, (at, s)) in cells.iter().enumerate() {
            if laid[i] || self.crew.claims.contains_key(&(l.0, l.1, i as u32)) {
                continue;
            }
            let lead = *first.get_or_insert(i);
            n += 1;
            if n > 42 || i > lead + 160 {
                break;
            }
            // already as it should be: nothing to do but tick it off
            let here = self.store.get(at[0], at[1], at[2]);
            if here == Some(*s) || *s == AIR && here.is_some_and(|h| h == AIR) || here.is_none() {
                if let Some(r) = self.soc.land.rising.write().get_mut(&l) {
                    r.laid[i] = true;
                }
                n -= 1;
                continue;
            }
            let c = Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5);
            let d = c - a.pos;
            let round = |k: &[(i32, i32, i32)]| k.iter().filter(|o| self.store.get(at[0] + o.0, at[1] + o.1, at[2] + o.2).is_some_and(|b| !passable(b))).count() as f32;
            let sides = round(&[(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)]);
            let under = round(&[(0, -1, 0)]);
            if *s != AIR && sides + under == 0.0 && n > 6 {
                continue;
            }
            let near = crew.iter().map(|q| (q.1 - c).length()).fold(9.0, f32::min);
            let scent = self.crew.scent.iter().filter(|q| (q.0[0] - at[0]).abs() + (q.0[1] - at[1]).abs() + (q.0[2] - at[2]).abs() <= 2).map(|q| q.1).fold(0.0, f32::max);
            let shy = self.crew.shy.get(&(l.0, l.1, i as u32)).copied().unwrap_or(0) as f32;
            let x = [
                1.0 - (i - lead) as f32 / 160.0, (d.x.hypot(d.z) / 16.0).min(1.0), sides / 4.0, under, ((2.2 - near) / 2.2).max(0.0), 1.0 - ((mid - c).length() / 20.0).min(1.0),
                (d.normalize_or_zero().dot(drift) * 0.5 + 0.5).clamp(0.0, 1.0), scent, (id(*s) == hand && hand != 0) as u8 as f32, ((d.y - 2.0).abs() / 6.0).min(1.0), (shy / 3.0).min(1.0),
            ];
            let v = self.crew.hand.run(&x) + crate::rng::hash01(a.id as u64, &[i as i64]) * 0.06;
            if best.as_ref().is_none_or(|b| v > b.0) {
                best = Some((v, Job { lot: l, cell: i as u32, at: *at, what: *s, from: a.pos, x, t: 0.0, phase: if *s == AIR { Phase::Walk } else { Phase::Fetch }, load: 0, near: 1e9 }));
            }
        }
        if best.is_none() {
            self.soc.measure(l);
        }
        let j = best?.1;
        self.crew.claims.insert((l.0, l.1, j.cell), a.id);
        Some(j)
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::world::gen::Generator;
    use crate::world::chunk::Store;

    #[test]
    fn the_hand_knows_the_obvious() {
        let h = hand(3);
        let mut r = Rng::new(1);
        let mut off = 0.0;
        for _ in 0..400 {
            let x: Vec<f32> = (0..WEIGHS).map(|_| r.f32()).collect();
            off += (h.run(&x) - sensible(&x)).abs() / 400.0;
        }
        assert!(off < 0.12, "off by {off}");
        // what is not to be had is replaced by its nearest relation
        assert_eq!(id(stand_in(st(SPRUCE, 3), &mut |i| i == OAK || i == BIRCH)), OAK.min(BIRCH).max(OAK));
        assert_eq!(meta(stand_in(st(SPRUCE, 3), &mut |i| i == BIRCH)), 3);
    }

    #[test]
    fn a_crew_puts_up_a_house() {
        let mut s = world(5);
        // the nearest village with a free plot and hands to build on it
        let (town, lot) = s.land.towns.iter().enumerate().filter(|(i, t)| t.kind == crate::civ::history::Kind::Village && s.towns[*i].folk.len() > 20).find_map(|(i, t)| t.lots.iter().position(|l| l.plot > 0 && ARCHES[l.order.arch as usize].cat == Cat::Home).map(|k| (i as u16, k as u16))).expect("a plot");
        assert!(!s.land.stands((town, lot)));
        s.break_ground(town, lot, 0.5);
        let stand = s.land.towns[town as usize].lots[lot as usize].stand;
        let (w, d) = stand.span();
        let mid = Vec3::new((stand.x + w / 2) as f32, stand.y as f32 + 1.0, (stand.z + d / 2) as f32);
        let store = Arc::new(Store::default());
        let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        for cx in (mid.x as i32 >> 5) - 2..=(mid.x as i32 >> 5) + 2 {
            for cz in (mid.z as i32 >> 5) - 2..=(mid.z as i32 >> 5) + 2 {
                store.insert(gen.column(cx, cz));
            }
        }
        let mut stage = Stage::new(s, store);
        stage.most = 5;
        assert_eq!(stage.call_crew(mid, 5), Some((town, lot)));
        assert!(!stage.live.is_empty());
        let total = stage.soc.land.rising.read()[&(town, lot)].cells.len();
        let t0 = std::time::Instant::now();
        let mut steps = 0;
        while !stage.soc.towns[town as usize].sites.is_empty() && steps < 60_000 {
            stage.you.pos = mid;
            stage.time += 0.05;
            stage.sit_in(0.05);
            steps += 1;
        }
        let laid = stage.crew.laid;
        eprintln!("{total} blocks, {laid} laid by {} hands in {:.0} minutes ({:.2} ms a step)", stage.live.iter().flatten().count(), steps as f32 * 0.05 / 60.0, t0.elapsed().as_secs_f32() * 1000.0 / steps as f32);
        assert!(stage.soc.land.stands((town, lot)), "still not finished: {:.2}", stage.soc.towns[town as usize].sites[0].done);
        // every block is where the drawing has it, or one of its kin is
        let cells = courses(&stage.soc.land, (town, lot));
        let right = cells.iter().filter(|(at, s)| stage.store.get(at[0], at[1], at[2]).is_some_and(|b| passable(b) == passable(*s))).count();
        assert!(right as f32 > cells.len() as f32 * 0.985, "{right} of {}", cells.len());
        assert!(stage.soc.lots.contains_key(&(town, lot)));
    }
}
