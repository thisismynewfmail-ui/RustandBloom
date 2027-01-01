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
use super::yard::{colour, measure, stuff, Stuff, STUFFS};
use crate::civ::arch::{self, ARCHES, Cat};
use crate::civ::canvas::{Stand, KEEP};
use crate::civ::land::{MadeDo, Rising};
use crate::civ::plan::Plan;
use crate::civ::town::Town;
use crate::nn::Mlp;
use crate::rng::Rng;
use crate::world::block::{self, *};
use crate::world::chunk::Reader;
use crate::world::props::Prop;
use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

pub type Place = (u16, u16);

/// What sort of work it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Work {
    /// something new
    #[default]
    Raise,
    /// something that stands, put right
    Mend,
    /// a bench carried into a house that was not built for it (`takeover`)
    Fit,
}

/// How much of a block's work it is to clear, dig or fill the same amount of ground.
const SHOVEL: f32 = 0.08;

/// Something that has run out: since when, and how much they still want that and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lack {
    pub what: Stuff,
    pub since: f64,
    pub wish: f32,
}

/// What was in people's minds when something was decided on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Idea {
    pub why: String,
    pub foreman: Id,
    /// what the council weighed, and what the surveyor did
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub looks: f32,
    pub work: Work,
    /// the lot it takes the place of
    pub old: Option<u16>,
}

/// Something going up.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub lot: u16,
    /// 0 stakes in the ground .. 1 finished
    pub done: f32,
    pub since: f64,
    /// what the eye thought of it when it was only a drawing
    pub looks: f32,
    /// which blocks are in, for a site that was put away by an older game
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub laid: Vec<u32>,
    /// the same, shorter: so many in, so many not, turn about
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<u32>,
    /// groundwork still to do on a site that has been put away, and what goes with it on the last day
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ground: Vec<([i32; 3], State)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kit: Vec<Prop>,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub foreman: Id,
    #[serde(default)]
    pub work: Work,
    /// what has run out
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub short: Vec<Lack>,
    /// what is being used instead of what
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instead: Vec<(Stuff, Stuff)>,
    #[serde(default)]
    pub old: Option<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub x: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub y: Vec<f32>,
}
impl Site {
    /// Note how far it has got, so that it can be gone on with after a save.
    pub fn put_away(&mut self, r: Option<&Rising>) {
        (self.laid, self.runs, self.ground, self.kit) = Default::default();
        let Some(r) = r else { return };
        self.ground = r.cells[..r.dug].iter().zip(&r.laid).filter(|c| !c.1).map(|c| *c.0).collect();
        self.kit = r.kit.clone();
        let (mut on, mut n) = (true, 0);
        for b in &r.laid[r.dug..] {
            if *b != on {
                self.runs.push(n);
                (on, n) = (*b, 0);
            }
            n += 1;
        }
        self.runs.push(n);
    }
    /// And take it up again, given what the drawing asks for.
    fn taken_up(&mut self, walls: Vec<([i32; 3], State)>) -> Rising {
        let mut r = Rising::new(std::mem::take(&mut self.ground), walls, std::mem::take(&mut self.kit));
        let (mut i, mut on) = (r.dug, true);
        for n in self.runs.drain(..) {
            for _ in 0..n {
                if let Some(b) = r.laid.get_mut(i) {
                    *b = on;
                }
                i += 1;
            }
            on = !on;
        }
        for i in self.laid.drain(..) {
            if let Some(b) = r.laid.get_mut(r.dug + i as usize) {
                *b = true;
            }
        }
        r
    }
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

/// The average colour of what already stands around a piece of ground.
pub fn street_colours(t: &Town, me: &Stand) -> [f32; 3] {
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
/// What a bench carried into a house comes to: the blocks in which the one drawing differs from the other, and whatever is hung or
/// stood there that was not.
pub fn carried_in(land: &crate::civ::land::Land, old: Place, new: Place) -> (Vec<([i32; 3], State)>, Vec<Prop>) {
    let (a, b) = (land.raise(old.0, old.1), land.raise(new.0, new.1));
    let mut v = vec![];
    for y in -b.plan.c.below..b.plan.c.h {
        for z in 0..b.plan.c.d {
            for x in 0..b.plan.c.w {
                let s = b.plan.c.get(x, y, z);
                if s != KEEP && s != a.plan.c.get(x, y, z) {
                    let (wx, wz) = b.stand.cell(x, z);
                    v.push(([wx, y + b.stand.y, wz], rotate_for(s, b.stand.rot)));
                }
            }
        }
    }
    let had: Vec<Prop> = a.props();
    (v, b.props().into_iter().filter(|q| !had.iter().any(|p| p.kind == q.kind && p.pos == q.pos)).collect())
}
fn rotate_for(s: State, rot: u8) -> State {
    crate::civ::canvas::rotate(s, rot)
}

impl Society {
    /// Break ground on a plot that is drawn, without asking anybody.
    pub fn break_ground(&mut self, town: u16, lot: u16, looks: f32) {
        self.begin((town, lot), Idea { looks, ..Default::default() }, vec![], vec![]);
    }

    /// Stakes in the ground. `ground` is whatever has to be cleared, dug and filled first, in order, and `kit`
    /// what is stood about it at the end.
    pub fn begin(&mut self, l: Place, idea: Idea, ground: Vec<([i32; 3], State)>, kit: Vec<Prop>) {
        let (walls, kit) = match idea.work {
            Work::Mend => (vec![], kit),
            Work::Fit => carried_in(&self.land, (l.0, idea.old.unwrap_or(l.1)), l),
            Work::Raise => (courses(&self.land, l), kit),
        };
        self.land.rising.write().insert(l, Rising::new(ground, walls, kit));
        let site = Site { lot: l.1, since: self.clock.t, looks: idea.looks, why: idea.why, foreman: idea.foreman, work: idea.work, old: idea.old, x: idea.x, y: idea.y, ..Default::default() };
        let a = arch::title(self.drawn(l), self.land.towns[l.0 as usize].culture);
        let because = if site.why.is_empty() { String::new() } else { format!(": {}", site.why) };
        let text = match site.work {
            Work::Mend => format!("somebody is putting the {a} to rights"),
            Work::Fit => format!("{} means to open {} in a house that stood empty{because}", self.name(site.foreman), arch::some(a)),
            Work::Raise => format!("ground was broken for a new {a}{because}"),
        };
        self.towns[l.0 as usize].sites.push(site);
        self.towns[l.0 as usize].news.push(News { t: self.clock.t, town: l.0, act: Deed::Built, by: 0, to: 0, text });
    }

    /// Sites come back from a save with a list of what was in.
    pub fn raise_sites(&mut self) {
        for (ti, t) in self.towns.iter_mut().enumerate() {
            for s in &mut t.sites {
                let l = (ti as u16, s.lot);
                let walls = match s.work { Work::Mend => vec![], Work::Fit => carried_in(&self.land, (l.0, s.old.unwrap_or(l.1)), l).0, Work::Raise => courses(&self.land, l) };
                self.land.rising.write().insert(l, s.taken_up(walls));
            }
        }
    }

    /// What is still to go into a site, by what it is made of.
    pub fn bill(&self, l: Place) -> [f32; STUFFS] {
        let mut v = [0.0; STUFFS];
        if let Some(r) = self.land.rising.read().get(&l) {
            for (c, _) in r.cells.iter().zip(&r.laid).filter(|c| !c.1) {
                if let Some(k) = stuff(id(c.1)) {
                    v[k as usize] += measure(c.1);
                }
            }
        }
        v
    }

    /// Somebody went for some of this and there was none left.
    pub(super) fn miss(&mut self, l: Place, k: Stuff) {
        let now = self.clock.t;
        if let Some(q) = self.site_mut(l) {
            if !q.short.iter().any(|x| x.what == k) {
                q.short.push(Lack { what: k, since: now, wish: 1.0 });
            }
        }
    }

    /// The rest of it will have to be in something else.
    pub fn make_do(&mut self, l: Place, k: Stuff, other: Stuff) {
        let mut v: Vec<MadeDo> = vec![];
        if let Some(r) = self.land.rising.read().get(&l) {
            let left = || r.cells.iter().zip(&r.laid).skip(r.dug).filter(|c| !c.1 && stuff(id(c.0 .1)) == Some(k));
            let y = left().map(|c| c.0 .0[1]).min().unwrap_or(0);
            for (c, _) in left() {
                let i = id(c.1);
                if !v.iter().any(|q| q.from == i) {
                    if let Some(to) = super::yard::instead(i, other) {
                        v.push(MadeDo { from: i, to, y });
                    }
                }
            }
        }
        if v.is_empty() {
            return;
        }
        self.land.make_do(l, &v);
        let a = arch::title(self.drawn(l), self.land.towns[l.0 as usize].culture);
        let text = format!("there is no {} to be had, so the rest of the new {a} will be {}", k.text(), other.text());
        self.towns[l.0 as usize].news.push(News { t: self.clock.t, town: l.0, act: Deed::Built, by: 0, to: 0, text });
        if let Some(q) = self.site_mut(l) {
            q.short.retain(|x| x.what != k);
            q.instead.push((k, other));
        }
    }

    /// Work done while nobody was looking: so many blocks, in the order of the drawing, as long as there is
    /// anything to do it with. How many of them went unlaid for want of stuff.
    pub fn labour_on(&mut self, town: u16, lot: Option<u16>, blocks: f32) -> f32 {
        let ti = town as usize;
        let Some(si) = self.towns[ti].sites.iter().position(|s| Some(s.lot) == lot) else { return blocks };
        let l = (town, self.towns[ti].sites[si].lot);
        let mut put = vec![];
        let mut missing: Vec<Stuff> = vec![];
        // (how much a crew gets done here: `Genesis::pace`)
        let quick = self.land.map.set.pace.max(0.05);
        let mut left = (blocks * quick).max(1.0);
        if let Some(r) = self.land.rising.write().get_mut(&l) {
            let yard = &mut self.towns[ti].yard;
            let mut lead = None;
            for i in 0..r.cells.len() {
                if left <= 0.0 {
                    break;
                }
                if r.laid[i] {
                    continue;
                }
                // (nobody builds the roof before there are walls to put it on)
                if i > r.dug && i > *lead.get_or_insert(i) + 420 {
                    break;
                }
                let (at, s) = r.cells[i];
                if !yard.take(s) {
                    let k = stuff(id(s)).expect("only what is made of something can run out");
                    if !missing.contains(&k) {
                        missing.push(k);
                    }
                    continue;
                }
                r.laid[i] = true;
                put.push((at, s));
                // (earth goes by the shovelful, and a tree comes down all at once)
                left -= if i < r.dug { SHOVEL } else { 1.0 };
            }
        }
        let bill = put.len() as f32 * 0.03;
        self.towns[ti].treasury -= bill;
        self.laid.extend(put);
        missing.into_iter().for_each(|k| self.miss(l, k));
        self.measure(l);
        (left / quick).max(0.0)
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
        let Some(k) = self.towns[ti].sites.iter().position(|s| s.lot == l.1) else { return };
        let site = self.towns[ti].sites.remove(k);
        let kit = self.land.rising.write().remove(&l).map_or(vec![], |r| r.kit);
        if site.work == Work::Fit && site.old.is_some_and(|o| self.is_your_lot((l.0, o))) {
            // (the player has bought the house in the meantime: it is theirs, with a bench in it)
            return;
        }
        self.opened.push((l, kit, site.work));
        if site.work == Work::Mend {
            return;
        }
        if site.work == Work::Fit {
            self.open_shop(l, site);
            return;
        }
        self.land.gone.lock().remove(&l);
        self.towns[ti].trials.push(super::council::Trial { lot: l.1, opened: self.clock.t, x: site.x, y: site.y });
        self.fresh.push((l, self.clock.t));
        let now = self.clock.t;
        self.fresh.retain(|f| now - f.1 < 14.0 * crate::time::DAY);
        let a = self.arch(l);
        for g in serves(a) {
            self.towns[ti].uses[*g as usize].push(l.1);
        }
        let clock = self.clock;
        let name = arch::title(self.drawn(l), self.land.towns[ti].culture);
        let by = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).role == Role::Builder).max_by(|x, y| self.p(*x).skill(Skill::Build).total_cmp(&self.p(*y).skill(Skill::Build))).unwrap_or(0);
        self.deed(Deed::Built, by, 0, l.0, Some(l), format!("the new {name}"));
        let spots = self.land.towns[ti].lots[l.1 as usize].spots.clone();
        let mut back: Vec<Id> = vec![];
        if let Some(old) = site.old {
            // whoever had to make way for it comes back, with whatever they had
            self.move_back((l.0, old), l);
            let here = |w: Option<Post>| w.is_some_and(|w| (w.town, w.lot) == l);
            back = self.mortals(ti).filter(|i| here(self.p(*i).home) || here(self.p(*i).post)).collect();
            // (a trade that has its people again needs nobody else, nor does one that has only somebody who was made behind the counter, or whose owner
            // works elsewhere. A house may have more room than it had, and if it stood empty before, that was what was wrong with it)
            let runs = self.lots.get(&l).is_some_and(|f| f.staff.iter().any(|i| self.p(*i).alive()) || f.owner != 0 && self.p(f.owner).alive());
            if (!back.is_empty() || runs) && ARCHES[a as usize].cat != Cat::Home {
                return;
            }
        }
        if ARCHES[a as usize].cat == Cat::Home {
            // whoever has the least room moves in. (Not whoever has their bed in another town, or under the player's own roof)
            let settled = |i: Id| self.p(i).home.is_some_and(|h| h.town != l.0 || self.is_your_lot((h.town, h.lot)));
            let mut crowd: FxHashMap<u16, u32> = FxHashMap::default();
            for i in self.mortals(ti) {
                if let Some(h) = self.p(i).home.filter(|h| h.town == l.0) {
                    *crowd.entry(h.lot).or_insert(0) += 1;
                }
            }
            let mut beds: Vec<u16> = spots.iter().enumerate().flat_map(|(i, s)| if let crate::civ::town::SpotKind::Bed(n) = s.what { vec![i as u16; n as usize] } else { vec![] }).collect();
            let lives = |s: &Society, i: Id| s.p(i).home.filter(|h| (h.town, h.lot) == l);
            for i in &back {
                if let Some(k) = lives(self, *i).and_then(|h| beds.iter().position(|b| *b == h.spot)) {
                    beds.remove(k);
                }
            }
            let mut heads: Vec<Id> = self.mortals(ti).filter(|i| self.p(*i).adult(&clock) && self.p(*i).coins > 4.0 && !settled(*i)).collect();
            heads.sort_by_key(|i| std::cmp::Reverse(self.p(*i).home.map_or(99, |h| crowd.get(&h.lot).copied().unwrap_or(0))));
            let mut first = back.iter().copied().find(|i| lives(self, *i).is_some());
            // one household after another, for as long as there are beds and anybody who needs one
            for id in heads {
                let roomy = self.p(id).home.is_some_and(|h| crowd.get(&h.lot).copied().unwrap_or(0) <= self.land.towns[ti].lots[h.lot as usize].beds_for_locals());
                if beds.is_empty() || first.is_some() && (roomy || self.p(id).home.is_some_and(|h| h.lot == l.1)) {
                    continue;
                }
                let mut family = vec![id];
                // (the player goes along with whoever they live with, whatever town they are said to be of)
                let roof = |i: Id| self.p(i).home.map(|h| (h.town, h.lot));
                family.extend(Some(self.p(id).partner).filter(|p| if *p == PLAYER { self.p(PLAYER).alive() && roof(PLAYER).is_none_or(|r| Some(r) == roof(id)) } else { *p > 0 && self.p(*p).town == l.0 }));
                family.extend(self.p(id).children.iter().copied().filter(|c| self.p(*c).alive() && self.p(*c).town == l.0 && !self.p(*c).adult(&clock)));
                if first.is_some() && family.len() > beds.len() {
                    continue;
                }
                let last = beds[0];
                for who in family {
                    let bed = if beds.is_empty() { last } else { beds.remove(0) };
                    self.p_mut(who).home = Some(Post { town: l.0, lot: l.1, spot: bed });
                }
                first = first.or(Some(id));
            }
            if let Some(id) = first {
                let family = self.p(id).family.clone();
                let f = self.lots.entry(l).or_default();
                if back.is_empty() || f.owner == 0 {
                    f.owner = id;
                    f.name = format!("{family}'s {name}");
                }
            }
            return;
        }
        // a trade wants a hand that knows it
        let bench = spots.iter().enumerate().find_map(|(i, s)| if let crate::civ::town::SpotKind::Bench(b) = s.what { Some((i as u16, b)) } else { None });
        let role = bench.map_or(Role::None, |b| super::folk::role_at(b.1, a));
        if role == Role::None {
            return;
        }
        let who = self.mortals(ti).filter(|i| { let p = self.p(*i); p.adult(&clock) && p.post.is_none() && matches!(p.role, Role::None | Role::Labourer | Role::Wanderer | Role::Beggar | Role::Courier) && !self.is_away(*i) }).max_by(|x, y| self.p(*x).skill(role.skill()).total_cmp(&self.p(*y).skill(role.skill())));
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
            // (whatever stood here before had a name of its own)
            (f.named, f.says, f.once) = (0, String::new(), String::new());
        }
    }

    /// Somebody has walked past and formed a view, 0 hideous .. 1 lovely. The people's
    /// eye learns from it, and so does whoever they talk to about it.
    pub fn admire(&mut self, who: Id, l: Place) -> f32 {
        let p = self.land.raise(l.0, l.1);
        let x = regard(&p.plan, &street_colours(&self.land.towns[l.0 as usize], &p.stand));
        let c = (self.land.towns[l.0 as usize].culture as usize).min(9);
        let t = self.p_mut(who).pheno().temper;
        // the curious like something different; the careful like what they know
        let own = 0.35 + 0.22 * t.open * (x[2] + x[3] - x[8]) + 0.12 * x[4] + 0.12 * x[8] + 0.10 * x[0];
        let liked = (self.eyes[c].run(&x) * 0.6 + own * 0.4 + self.rng.normal(0.0, 0.07)).clamp(0.0, 1.0);
        self.eyes[c].teach(&x, liked, 0.01);
        let (name, now) = (arch::title(self.drawn(l), c as u8), self.clock.t);
        let note = format!("the new {name}, which is {}", if liked < 0.38 { "an eyesore" } else if liked < 0.60 { "no worse than the rest" } else { "a credit to the street" });
        self.p_mut(who).remember(Memory { when: now, act: Deed::Wonder, by: 0, to: 0, place: l.0, feel: liked * 1.6 - 0.8, sure: 1.0, from: 0, note });
        liked
    }
}

// ------------------------------------------------------------- the hand

/// How many things a builder weighs about each block they might lay next.
pub const WEIGHS: usize = 11;
/// What they are, in a word or two.
pub const WEIGHED: [&str; WEIGHS] = ["next in the drawing", "far", "held at the sides", "held below", "somebody in the way", "with the others", "with the drift", "fresh scent", "in hand already", "awkward height", "gave trouble"];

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
    /// out for a load of this, and not laying anything
    pub haul: Option<Stuff>,
    /// what else they had an eye on, and how much
    pub eyed: Vec<([i32; 3], f32)>,
    /// whose work this follows on from, or keeps clear of
    pub with: Id,
}
impl Job {
    /// The thing that counted for most in choosing this block, as whoever chose it would put it.
    pub fn why(&self) -> &'static str {
        if self.haul.is_some() {
            return "the heap is empty";
        }
        const W: [(f32, &str); WEIGHS] = [
            (0.60, "it is next in the drawing"), (-0.45, "it is close by"), (0.30, "there is something to set it against"), (0.25, "it stands on something firm"), (-0.45, "nobody else is in the way there"), (0.15, "it is where the others are"),
            (0.12, "the work is going that way"), (0.30, "somebody has just laid the one beside it"), (0.40, "there is more of this in the barrow"), (-0.20, "it can be reached from the ground"), (-0.50, "it has not given anybody trouble"),
        ];
        (0..WEIGHS).max_by(|a, b| { let v = |i: usize| if W[i].0 > 0.0 { W[i].0 * self.x[i] } else { -W[i].0 * (1.0 - self.x[i]) * 0.6 }; v(*a).total_cmp(&v(*b)) }).map_or("", |i| W[i].1)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Fetch, Walk, Lay, /** back to the heap, with whatever was cut */ Carry }

/// What the crews know between them: who has which block, where the work has been.
pub struct Crew {
    pub hand: Mlp,
    /// a scent on the ground, strongest where the last block went in
    pub scent: Vec<([i32; 3], f32)>,
    /// blocks nobody could get to, and how often they have tried
    pub shy: FxHashMap<(u16, u16, u32), u8>,
    pub laid: u32,
}
impl Crew {
    pub fn new(seed: u64) -> Crew {
        Crew { hand: hand(seed), scent: vec![], shy: Default::default(), laid: 0 }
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
        for (l, kit, work) in std::mem::take(&mut self.soc.opened) {
            self.finish_off(l, kit, work);
        }
        // what everybody is saying, if one is there to hear it, or has a bed there
        for (t, text) in std::mem::take(&mut self.soc.cries) {
            // (or whoever plays is the one it has happened to)
            if t == u16::MAX {
                self.events.push(Event::Toast(super::tidings::Tone::News, text));
                continue;
            }
            let mine = self.soc.p(PLAYER).home.is_some_and(|h| h.town == t) || self.soc.p(PLAYER).town == t && self.soc.p(PLAYER).post.is_some();
            let q = &self.soc.land.towns[t as usize];
            let near = ((q.x0 + q.n / 2) as f32 - self.you.pos.x).hypot((q.z0 + q.n / 2) as f32 - self.you.pos.z) < q.radius + 260.0;
            if self.you.here && (mine || near) {
                self.events.push(Event::Toast(super::tidings::Tone::News, text));
            }
        }
        self.survey_ground();
        self.catch_up_land();
        self.make_camp(dt);
        self.put_up_papers(dt);
        self.call_t -= dt;
        if self.call_t <= 0.0 {
            self.call_t = 6.0;
            self.call_out();
        }
    }

    /// The last day: whatever was missed is made good, the furniture is carried in, and the lamps go up outside.
    fn finish_off(&mut self, l: Place, kit: Vec<Prop>, work: Work) {
        if work == Work::Raise {
            for (at, s) in courses(&self.soc.land, l) {
                if self.store.get(at[0], at[1], at[2]).is_some_and(|b| b != s && passable(b) != passable(s)) {
                    space::put(&self.store, at[0], at[1], at[2], s);
                    self.changed((at[0], at[1], at[2]));
                }
            }
            self.furnish(l);
        } else if work == Work::Fit {
            let e = self.soc.entry(l);
            if let Some(f) = self.soc.lots.get(&l).filter(|f| !f.name.is_empty() && self.you.here && (e[0] - self.you.pos.x).hypot(e[2] - self.you.pos.z) < 260.0) {
                let text = format!("There is a new board by a door: {}.", f.name);
                self.events.push(Event::Toast(super::tidings::Tone::News, text));
            }
        }
        for q in kit {
            let (cx, cz) = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
            let there = self.store.col(cx, cz).is_none_or(|c| c.read().props.iter().any(|p| p.id == q.id));
            if !there {
                self.stand_prop(q);
            }
        }
        self.sort_lamps(l);
    }

    /// Where the materials are heaped: beside the way in.
    fn heap(&self, l: Place) -> Vec3 {
        Vec3::from(self.soc.entry(l))
    }

    /// Send for builders: ground is broken on the nearest free plot, if nothing is being
    /// built already, and so many hands are put to work on it. Says where.
    pub fn call_crew(&mut self, near: Vec3, hands: usize) -> Option<Place> {
        let far = |x: i32, z: i32| (x as f32 - near.x).hypot(z as f32 - near.z);
        let t = self.soc.land.towns.iter().filter(|t| self.soc.towns[t.place as usize].folk.len() > 14 && t.culture < 9).min_by(|a, b| far(a.x0 + a.n / 2, a.z0 + a.n / 2).total_cmp(&far(b.x0 + b.n / 2, b.z0 + b.n / 2)))?.clone();
        let town = t.place;
        // (a bench is carried in by whoever wants it there, and not by a crew)
        let first = |s: &Society| s.towns[town as usize].sites.iter().find(|s| s.work != Work::Fit).map(|s| s.lot);
        let site = first(&self.soc);
        let lot = site.or_else(|| {
            let v = t.lots.iter().enumerate().filter(|(i, l)| l.plot > 0 && !t.lots.iter().enumerate().any(|(k, q)| q.plot == l.plot && self.soc.land.stands((town, k as u16))) && !self.soc.land.stands((town, *i as u16)));
            v.min_by(|a, b| far(a.1.stand.x, a.1.stand.z).total_cmp(&far(b.1.stand.x, b.1.stand.z))).map(|l| l.0 as u16)
        });
        // nothing set aside: let them put their heads together until they have thought of something
        let mut lot = lot;
        if lot.is_none() {
            let q = &mut self.soc.towns[town as usize];
            q.treasury = q.treasury.max(900.0);
            q.zeal = 1.0;
            for _ in 0..20 {
                self.soc.call_together(town as usize);
                for _ in 0..400 {
                    if self.soc.chosen.is_empty() && self.looking.is_none() {
                        break;
                    }
                    self.survey_ground();
                }
                lot = first(&self.soc);
                if lot.is_some() {
                    break;
                }
            }
        }
        let lot = lot?;
        let site = self.soc.towns[town as usize].sites.iter().find(|s| s.lot == lot).map(|s| s.lot);
        if site.is_none() {
            self.soc.break_ground(town, lot, 0.5);
        }
        let clock = self.soc.clock;
        let mut crew: Vec<Id> = self.soc.towns[town as usize].folk.iter().copied().filter(|i| { let p = self.soc.p(*i); *i != PLAYER && p.adult(&clock) && p.alive() && p.follows == 0 && p.gait() > 0.6 && !self.soc.is_away(*i) }).collect();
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
            a.job = self.next_block(a, l).or_else(|| self.go_for_more(a, l));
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
            Phase::Carry => {
                let heap = self.heap(l);
                a.hold = [0, j.haul.map_or(0, |k| k.sample())];
                match self.go(a, heap, 1.8, Pace::Walk, dt) {
                    Reach::Going(v) if j.t < 40.0 => want = v,
                    _ => {
                        a.act = Act::PickUp;
                        a.tgt = Some(heap + Vec3::Y * 0.3);
                        if j.t > 0.9 {
                            if let Some(k) = j.haul {
                                self.soc.towns[l.0 as usize].yard.put(k, j.load as f32 * 6.0);
                            }
                            a.act = Act::None;
                            a.hold = [0; 2];
                            a.job = None;
                            return want;
                        }
                    }
                }
            }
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
                let mut near = flat < 3.0 && (-3.0..3.8).contains(&d.y) && flat > 0.6;
                // (a bench is stood in its place from in front of it, and not put through the wall)
                let inside = self.indoors(l);
                if inside && near {
                    near = flat < 1.9 && !space::parted(&mut Reader::new(&self.store), a.pos, Vec3::new(c.x, a.pos.y, c.z));
                }
                let k = (l.0, l.1, j.cell);
                let shy = self.crew.shy.get(&k).copied().unwrap_or(0);
                // a long way round is still a way, so long as it gets nearer
                if flat < j.near - 0.4 {
                    (j.near, j.t) = (flat, 0.0);
                }
                // what cannot be walked to is passed up on a line, from as near as one can get
                let hoist = shy >= 2 && !inside;
                if near || hoist && (flat < 4.5 || j.t > 5.0 && flat < 20.0) {
                    j.phase = Phase::Lay;
                    j.t = 0.0;
                    a.halt();
                } else {
                    let foot = if inside {
                        let (dx, dz) = DIR[(meta(j.what) & 3) as usize];
                        Some(Vec3::new(c.x + dx as f32, j.at[1] as f32, c.z + dz as f32))
                    } else if hoist {
                        self.below(a, c, l)
                    } else {
                        self.foothold(a, c)
                    };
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
                    if j.haul.is_some() && j.load == 0 {
                        // (somebody else has had it, or it is somebody's by now: nobody carries nothing home)
                        a.act = Act::None;
                        a.job = None;
                        return want;
                    }
                    if j.haul.is_some() {
                        // a tree down, or a stone out: off to the heap with it
                        j.phase = Phase::Carry;
                        (j.t, j.near) = (0.0, 1e9);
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

    /// Is it a bench to be carried into a house, and no wall to go up?
    fn indoors(&self, l: Place) -> bool {
        self.soc.towns[l.0 as usize].sites.iter().any(|s| s.lot == l.1 && s.work == Work::Fit)
    }

    /// Put the block in. False if somebody is standing in it.
    fn lay(&mut self, a: &mut Live, j: &mut Job) -> bool {
        let at = j.at;
        if !passable(j.what) {
            let lo = Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32);
            let hit = self.shades.iter().any(|q| !q.kept && q.pos.x + 0.22 > lo.x && q.pos.x - 0.22 < lo.x + 1.0 && q.pos.z + 0.22 > lo.z && q.pos.z - 0.22 < lo.z + 1.0 && q.pos.y < lo.y + 0.98 && q.pos.y + q.tall > lo.y);
            if hit && j.t < 6.0 {
                return false;
            }
        }
        let town = j.lot.0 as usize;
        let what = j.what;
        if j.haul.is_some() {
            return self.take_down(a, j);
        }
        if !self.soc.towns[town].yard.take(what) {
            // there was some when they set out
            if let Some(k) = stuff(id(what)) {
                self.soc.miss(j.lot, k);
            }
            j.load = 0;
            return true;
        }
        self.soc.towns[town].treasury -= 0.03;
        space::put(&self.store, at[0], at[1], at[2], what);
        self.changed((at[0], at[1], at[2]));
        let c = Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5);
        self.events.push(Event::Sound { name: if what == AIR { "dig" } else if fast()[id(what) as usize].flags & f::WOOD != 0 { "hammer" } else { dig_sound(what) }, at: c, loud: 0.45 });
        self.crew.scent.push((at, 1.0));
        if self.crew.scent.len() > 90 {
            self.crew.scent.remove(0);
        }
        self.crew.laid += 1;
        // quick work close at hand is worth doing again
        let went = (1.0 - (a.pos - j.from).length() * 0.06 - j.t * 0.08).clamp(-0.5, 1.0);
        self.crew.hand.teach(&j.x, 0.75 * sensible(&j.x) + 0.25 * went, 0.01);
        let mut spill = vec![];
        if let Some(r) = self.soc.land.rising.write().get_mut(&j.lot) {
            let k = j.cell as usize;
            if let Some(b) = r.laid.get_mut(k) {
                *b = true;
            }
            if k < r.dug {
                // ground goes by the shovelful: whatever of the same is round it goes with it
                for i in 0..r.dug {
                    let (q, s) = r.cells[i];
                    if !r.laid[i] && (s == AIR) == (what == AIR) && (q[0] - at[0]).abs() <= 1 && (q[2] - at[2]).abs() <= 1 && (q[1] - at[1]).abs() <= 3 && spill.len() < 30 {
                        r.laid[i] = true;
                        spill.push((q, s));
                    }
                }
            }
        }
        for (q, s) in spill {
            space::put(&self.store, q[0], q[1], q[2], s);
            self.changed((q[0], q[1], q[2]));
        }
        // (where building goes fast, somebody else has laid three while one was looking at these hands)
        let quick = self.soc.land.map.set.pace;
        if quick > 1.05 && self.rng.chance((quick - 1.0) / 3.0) { self.soc.labour_on(j.lot.0, Some(j.lot.1), 3.0 / quick); }
        self.soc.p_mut(a.id).practise(Skill::Build, 0.012);
        self.soc.p_mut(a.id).need.purpose = (self.soc.p(a.id).need.purpose + 0.002).min(1.0);
        if self.crew.laid % 8 == 0 {
            self.soc.measure(j.lot);
        }
        let over = self.soc.land.rising.read().get(&j.lot).is_some_and(|r| r.laid.iter().all(|b| *b));
        if over {
            self.soc.measure(j.lot);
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
        let what = arch::title(self.soc.drawn(l), self.soc.land.towns[l.0 as usize].culture);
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
        // (what somebody else has in hand is theirs for as long as they are at it, and no longer)
        let held: rustc_hash::FxHashSet<u32> = self.live.iter().flatten().filter(|b| b.id != a.id).filter_map(|b| b.job.as_ref()).filter(|j| j.lot == l && j.haul.is_none()).map(|j| j.cell).collect();
        let mid = if crew.is_empty() { a.pos } else { crew.iter().map(|c| c.0).sum::<Vec3>() / crew.len() as f32 };
        let drift = if crew.is_empty() { Vec3::ZERO } else { (crew.iter().map(|c| c.1 - c.0).sum::<Vec3>() / crew.len() as f32).normalize_or_zero() };
        // one's own noise is one's own habit: no two people build a wall the same way
        let mut best: Option<(f32, Job)> = None;
        let mut eyed: Vec<([i32; 3], f32)> = vec![];
        let yard = self.soc.towns[l.0 as usize].yard.clone();
        let mut out: Vec<Stuff> = vec![];
        let mut first = None;
        let mut n = 0;
        for (i, (at, s)) in cells.iter().enumerate() {
            if laid[i] || held.contains(&(i as u32)) {
                continue;
            }
            let lead = *first.get_or_insert(i);
            if i > lead + 160 {
                break;
            }
            // what there is nothing left of has to wait
            if !yard.has(*s) {
                let k = stuff(id(*s)).expect("only what is made of something can run out");
                if !out.contains(&k) {
                    out.push(k);
                }
                continue;
            }
            n += 1;
            if n > 42 {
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
            eyed.push((*at, v));
            if best.as_ref().is_none_or(|b| v > b.0) {
                best = Some((v, Job { lot: l, cell: i as u32, at: *at, what: *s, from: a.pos, x, t: 0.0, phase: if *s == AIR { Phase::Walk } else { Phase::Fetch }, load: 0, near: 1e9, haul: None, eyed: vec![], with: 0 }));
            }
        }
        out.into_iter().for_each(|k| self.soc.miss(l, k));
        if best.is_none() {
            self.soc.measure(l);
        }
        let mut j = best?.1;
        eyed.sort_by(|a, b| b.1.total_cmp(&a.1));
        eyed.truncate(5);
        j.eyed = eyed;
        // whoever is nearest to where this goes is whom it is done with, whether either has said so or not
        let c = Vec3::new(j.at[0] as f32, j.at[1] as f32, j.at[2] as f32);
        j.with = self.live.iter().flatten().filter(|b| b.id != a.id && b.job.as_ref().is_some_and(|q| q.lot == l)).min_by(|p, q| (p.pos - c).length().total_cmp(&(q.pos - c).length())).filter(|b| (b.pos - c).length() < 9.0).map_or(0, |b| b.id);
        Some(j)
    }
}

impl Stage {
    /// Nothing to lay it with: is there anything within a walk that could be cut, or dug, and carried back?
    fn go_for_more(&mut self, a: &mut Live, l: Place) -> Option<Job> {
        let t = &self.soc.towns[l.0 as usize];
        let s = t.sites.iter().find(|s| s.lot == l.1)?;
        let k = s.short.iter().filter(|q| t.yard.have[q.what as usize] < 12.0).max_by(|a, b| a.wish.total_cmp(&b.wish))?.what;
        if let Some(at) = self.source(a.pos, k) {
            return Some(Job { lot: l, cell: u32::MAX, at, what: AIR, from: a.pos, x: [0.0; WEIGHS], t: 0.0, phase: Phase::Walk, load: 0, near: 1e9, haul: Some(k), eyed: vec![], with: 0 });
        }
        // nothing here. Somebody will have to go and see about it, and it will take them the rest of the day
        if let Some(e) = &mut self.soc.errands[a.id as usize] {
            e.until = self.soc.clock.t;
        }
        a.plan.clear();
        None
    }

    /// A tree nobody planted, or rock with nothing on it, near enough to go to.
    pub(super) fn source(&mut self, from: Vec3, k: Stuff) -> Option<[i32; 3]> {
        let land = self.soc.land.clone();
        let mut all: Vec<(f32, [i32; 3])> = vec![];
        for q in 0..90 {
            let t = crate::rng::hash01(self.crew.laid as u64 ^ 0x7EE5, &[q, from.x as i64, from.z as i64]) * std::f32::consts::TAU;
            let r = 10.0 + 54.0 * crate::rng::hash01(self.crew.laid as u64 ^ 0x7EE6, &[q, from.z as i64]);
            let (x, z) = ((from.x + t.cos() * r).floor() as i32, (from.z + t.sin() * r).floor() as i32);
            if !self.soc.may_take(x, z) {
                continue;
            }
            let Some(col) = self.store.col(x >> 5, z >> 5) else { continue };
            let top = { col.read().top[((z & 31) * 32 + (x & 31)) as usize] as i32 };
            let town = land.map_at(x, z).and_then(|t| t.ix(x, z).map(|i| t.hold.at(i))).unwrap_or(0);
            // (what grows along a street belongs to the street)
            if town > 200 {
                continue;
            }
            let hit = match k {
                Stuff::Timber => {
                    let mut y = top;
                    // down through the leaves to a trunk, and down that to where it can be reached
                    let mut log = None;
                    while y > 1 && y > top - 80 {
                        let b = self.store.get(x, y, z).unwrap_or(AIR);
                        let f0 = &fast()[id(b) as usize];
                        if f0.flags & f::WOOD != 0 && f0.flags & f::NATURAL != 0 { log = Some(y) } else if log.is_some() || b != AIR && f0.kind == block::Kind::Mat { break }
                        y -= 1;
                    }
                    log.map(|y| [x, y, z])
                }
                Stuff::Stone | Stuff::Lime | Stuff::Earth | Stuff::Glass | Stuff::Clay => {
                    let y = top - 1;
                    let b = self.store.get(x, y, z).unwrap_or(AIR);
                    let raw = match k {
                        Stuff::Stone => fast()[id(b) as usize].flags & f::ROCK != 0 && stuff(id(b)) == Some(Stuff::Stone),
                        Stuff::Lime => matches!(id(b), LIMESTONE | CHALK),
                        Stuff::Glass => matches!(id(b), SAND | RED_SAND),
                        Stuff::Clay => matches!(id(b), CLAY | MUD),
                        _ => matches!(id(b), DIRT | GRASS | COARSE_DIRT | GRAVEL),
                    };
                    // (a pit, and not a shaft: where it is three deep already, somebody digs beside it)
                    let mut r = Reader::new(&self.store);
                    let sunk = |r: &mut Reader| DIR.iter().any(|d| r.top(x + d.0, z + d.1).is_some_and(|t| t > top + 2));
                    (raw && fast()[id(b) as usize].flags & f::NATURAL != 0 && town == 0 && !sunk(&mut r)).then_some([x, y, z])
                }
                _ => None,
            };
            if let Some(at) = hit {
                all.push(((at[0] as f32 - from.x).hypot(at[2] as f32 - from.z) + (at[1] as f32 - from.y).abs() * 2.0, at));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut all = all.into_iter().map(|a| a.1);
        // (a tree with a bough over somebody's ground is not the next best one)
        if k == Stuff::Timber { self.first_free(all) } else { all.next() }
    }

    /// Take down whatever they went out for: the whole tree, if it is a tree.
    fn take_down(&mut self, a: &mut Live, j: &mut Job) -> bool {
        let at = j.at;
        let first = self.store.get(at[0], at[1], at[2]).unwrap_or(AIR);
        let wood = |s: State| fast()[id(s) as usize].flags & f::WOOD != 0 && fast()[id(s) as usize].flags & f::NATURAL != 0;
        let mut n = 0u32;
        if wood(first) {
            // everything that hangs on this trunk and on nothing else
            n = self.fell(at).iter().filter(|c| wood(c.1)).count() as u32;
        } else if first != AIR {
            space::put(&self.store, at[0], at[1], at[2], AIR);
            self.changed((at[0], at[1], at[2]));
            self.bared(at);
            self.events.push(Event::Sound { name: dig_sound(first), at: Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5), loud: 0.6 });
            n = 3;
        }
        self.soc.p_mut(a.id).practise(Skill::Endure, 0.05);
        j.load = n.min(40) as u8;
        true
    }

    /// People with nothing in their hands hear the hammering, and some of them come. Not on orders: each hears
    /// it as loud as it is near and as much as they are the sort, and whoever has come makes the rest hear it less.
    fn call_out(&mut self) {
        let sites: Vec<(Place, Vec3, Id)> = self.live.iter().flatten().filter_map(|b| b.job.as_ref().map(|j| (j.lot, b.pos, b.id))).filter(|s| !self.indoors(s.0)).collect();
        if sites.is_empty() {
            return;
        }
        let clock = self.soc.clock;
        let mut come: Option<(f32, Id, Place, Id)> = None;
        for b in self.live.iter().flatten().filter(|b| b.job.is_none() && b.react.is_none() && b.bound == Bound::Free) {
            let p = self.soc.p(b.id);
            let Some(e) = &self.soc.errands[b.id as usize] else { continue };
            if b.id <= PLAYER || p.role == Role::Builder || !p.adult(&clock) || p.follows != 0 || !matches!(e.goal, super::mind::Goal::Stroll | super::mind::Goal::Chat | super::mind::Goal::Rest | super::mind::Goal::Fun | super::mind::Goal::Visit | super::mind::Goal::Play) {
                continue;
            }
            let handy = self.soc.handy(b.id);
            for (l, at, by) in &sites {
                if l.0 != p.town {
                    continue;
                }
                let n = sites.iter().filter(|s| s.0 == *l).count() as f32;
                let d = (*at - b.pos).length();
                let fond = p.tie(*by).map_or(0.0, |t| t.like);
                let v = handy * 0.9 + fond * 0.35 + (0.6 - p.need.purpose).max(0.0) * 0.4 + self.soc.towns[l.0 as usize].zeal * 0.3 - d / 55.0 - n * 0.11 - (0.5 - p.need.food).max(0.0) - (0.4 - p.need.sleep).max(0.0) + crate::rng::hash01(b.id as u64, &[(self.time / 6.0) as i64]) * 0.25;
                if v > 0.42 && come.is_none_or(|c| v > c.0) {
                    come = Some((v, b.id, *l, *by));
                }
            }
        }
        let Some((_, who, l, by)) = come else { return };
        let entry = self.soc.entry(l);
        let name = self.soc.p(by).given.clone();
        self.soc.drop_errand(who);
        let at = self.get(who).map_or(entry, |a| a.pos.into());
        let arrive = clock.t + self.soc.walk(at, entry);
        let until = arrive + self.soc.rng.range(0.8, 2.4) as f64 * crate::time::HOUR;
        self.soc.set(who, super::mind::Errand { goal: super::mind::Goal::Build, lot: Some(l), spot: u16::MAX, with: by, set_out: clock.t, arrive, until, from: at, to: entry, why: format!("{name} could do with another pair of hands"), task: 0, haste: false });
        if let Some(a) = self.get_mut(who) {
            a.halt();
            a.anchored = false;
            a.plan.clear();
        }
        let t = self.soc.p_mut(who).tie_mut(by, clock.t);
        t.known = (t.known + 0.03).min(1.0);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use super::super::society::tests::world;
    use super::*;
    use crate::world::gen::Generator;
    use crate::world::chunk::Store;

    /// Stone is to be had from any bare rock, and nobody sinks a shaft for it: a few deep, and then beside it.
    #[test]
    fn a_pit_and_not_a_shaft() {
        let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
        for x in -2..=2 {
            for z in -2..=2 {
                let c = st.store.col(x, z).expect("floor");
                let mut c = c.write();
                for i in 0..14 * 1024 {
                    c.set(i & 31, 50 + (i >> 10), i >> 5 & 31, STONE);
                }
            }
        }
        let from = Vec3::new(8.5, 64.0, 8.5);
        let mut deep: FxHashMap<(i32, i32), i32> = Default::default();
        for _ in 0..400 {
            let Some(at) = st.source(from, Stuff::Stone) else { break };
            space::put(&st.store, at[0], at[1], at[2], AIR);
            *deep.entry((at[0], at[2])).or_default() += 1;
        }
        assert!(deep.len() > 20 && deep.values().all(|n| *n <= 3), "{} places, down to {:?}", deep.len(), deep.values().max());
        assert!(st.source(from, Stuff::Stone).is_none(), "the same spot again and again");
    }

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
    }

    /// Nobody takes the road up for the sake of what it is made of, however near it is.
    #[test]
    fn the_road_is_no_quarry() {
        use crate::civ::land::{node, unbend};
        let s = world(5);
        let (land, seed) = (s.land.clone(), s.land.map.seed);
        let gen = Generator { map: land.map.clone(), over: Some(land.clone()) };
        // the middle of a stretch with loose stuff on it, well away from any place
        let (x, z) = land.roads.all().into_iter().map(|(a, b)| {
            let (p, q) = (node(&land.map, a), node(&land.map, b));
            let (x, z) = unbend(seed, (p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
            (x as i32, z as i32)
        }).filter(|(x, z)| land.high_road(*x, *z) && [(0, 0), (70, 0), (-70, 0), (0, 70), (0, -70)].iter().all(|d| land.map_at(x + d.0, z + d.1).is_none()))
            .find(|(x, z)| matches!(id(gen.column(x >> 5, z >> 5).get(x & 31, gen.height(*x, *z).0, z & 31)), GRAVEL | COARSE_DIRT)).expect("a road of gravel");
        let store = Arc::new(Store::default());
        for i in 0..49 {
            store.insert(gen.column((x >> 5) + i % 7 - 3, (z >> 5) + i / 7 - 3));
        }
        let from = Vec3::new(x as f32 + 0.5, gen.height(x, z).0 as f32 + 1.0, z as f32 + 0.5);
        let mut st = Stage::new(s, store);
        let mut found = 0;
        for n in 0..60 {
            st.crew.laid = n;
            for k in [Stuff::Earth, Stuff::Stone, Stuff::Glass, Stuff::Timber] {
                if let Some(at) = st.source(from, k) {
                    found += 1;
                    assert!(!land.high_road(at[0], at[2]), "{} out of the road at {at:?}", k.text());
                }
            }
        }
        assert!(found > 0, "nothing to be had for sixty metres round");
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
        // (somebody has seen to it that there is plenty of everything)
        stage.soc.towns[town as usize].yard.have = [6000.0; STUFFS];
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

    /// Whoever has their bed in another town has it there: nobody looks it up among the houses of the place they are from, when
    /// something is wanted or a house is finished. And a wedding makes no more of them than it has to.
    #[test]
    fn a_bed_in_another_town() {
        let mut s = world(5);
        let clock = s.clock;
        let (town, lot) = s.land.towns.iter().enumerate().filter(|(i, t)| t.kind == crate::civ::history::Kind::Village && s.towns[*i].folk.len() > 20).find_map(|(i, t)| t.lots.iter().position(|l| l.plot > 0 && ARCHES[l.order.arch as usize].cat == Cat::Home).map(|k| (i as u16, k as u16))).expect("a plot");
        let ti = town as usize;
        // a bed in the largest city there is, under a number the village has not got
        let far = (0..s.land.towns.len() as u16).max_by_key(|t| s.land.towns[*t as usize].lots.len()).expect("a city");
        let there = Post { town: far, lot: s.land.towns[far as usize].lots.len() as u16 - 1, spot: 0 };
        assert!(there.lot as usize >= s.land.towns[ti].lots.len());
        let single: Vec<Id> = s.towns[ti].folk.iter().copied().filter(|i| s.p(*i).adult(&clock) && s.p(*i).partner == 0).collect();
        let (who, bride) = (single[0], single[1]);
        s.p_mut(who).home = Some(there);
        s.p_mut(who).coins = 500.0;
        assert!(!s.wants(ti).is_empty());
        s.break_ground(town, lot, 0.5);
        for _ in 0..60 {
            s.towns[ti].yard.have = [2000.0; STUFFS];
            s.labour_on(town, Some(lot), 900.0);
        }
        assert!(s.land.stands((town, lot)), "it was never finished");
        assert!(s.towns[ti].folk.iter().any(|i| s.p(*i).home.is_some_and(|h| (h.town, h.lot) == (town, lot))), "and nobody moved in");
        assert_eq!(s.p(who).home, Some(there), "that is where they live");
        // ---- the player has a house in the city, and marries somebody of the village
        s.people[PLAYER as usize].died = None;
        for i in [PLAYER, bride] {
            s.p_mut(i).home = None;
        }
        s.p_mut(PLAYER).home = Some(there);
        s.wed(bride, PLAYER);
        assert_eq!((s.p(bride).partner, s.p(PLAYER).partner), (PLAYER, bride));
        assert!(s.p(PLAYER).home == Some(there) && s.p(bride).home.is_none_or(|h| h.town == s.p(bride).town), "of the one town, and in bed in the other");
        assert!(!s.wants(ti).is_empty());
    }
}
