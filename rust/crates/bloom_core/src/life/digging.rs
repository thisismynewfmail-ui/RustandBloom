//! What is taken out of the ground is gone from it.
//!
//! A find has so much in it (`Find::left`), and that much is really there, as blocks: ore that shows in a bank, trees, a slope
//! of herbs. Whoever is out of sight works by the hour (`trek::dig_out`), and as much as they carry off is taken out of the
//! ground there and then (`hew`), block by block and tree by tree, nearest the spot first. What that lays bare is part of the same seam:
//! a find has nothing left in it when nothing of it shows, and not before. The ground out there is not kept, it is made when
//! somebody comes near; so what is missing from it is written down (`Land::worked` for the ground, by the column, and `Land::felled`
//! for the trees, which the land knows one by one) and left out when it is made. Where it is loaded already it goes at once
//! (`show_hewn`). A wood that is left alone comes back. What nobody lays a hand on is said in one place, for all of them (`may_take`).
//!
//! Whoever is in sight does it by hand (`hew_on`): walks up to a block of it, works at it with the right thing for as long as it
//! takes, takes it out, and carries it to where the others put theirs. It comes out of the same books.

use super::item::{Skill, AXE, PICKAXE, SHOVEL};
use super::live::*;
use super::person::{Id, *};
use super::plant::{Kin, KINDS};
use super::society::{Find, Society};
use super::space;
use super::stage::{Event, Reach, Stage};
use super::trek::{vein, Aim, Leg, Sort};
use super::yard::{self, Stuff};
use crate::anim::clip::Act;
use crate::time::DAY;
use crate::world::block::{f, fast, id, meta, passable, shape, Kind, State, AIR, BLOCKS, BERRY_BUSH, GLOWCAP, GOLDENROD, LAVENDER, MUSHROOM, SAPLING};
use crate::world::chunk::{Column, CS};
use crate::world::gen::{Generator, Rooted};
use crate::world::wonders::Sight;
use glam::{IVec3, Vec3};
use rustc_hash::{FxHashMap, FxHashSet};

/// A block that is no more: where, what it was, and what is there now (the crown of the next tree, or nothing).
pub type Gone = ([i32; 3], State, State);

/// How much is carried home for every block that goes: the same numbers `spy` reckons with when it says how much there is.
pub fn per_block(s: Sort) -> f32 {
    match s {
        Sort::Ore | Sort::Gems => 9.0,
        Sort::Timber => 14.0,
        Sort::Plants => 3.0,
        _ => 0.0,
    }
}

pub(super) fn trunk(s: State) -> bool {
    let q = &fast()[id(s) as usize];
    q.flags & f::WOOD != 0 && q.flags & f::NATURAL != 0
}
fn leaf(s: State) -> bool {
    fast()[id(s) as usize].kind == Kind::Leaves
}
fn herb(s: State) -> bool {
    matches!(id(s), LAVENDER | GLOWCAP | BERRY_BUSH | MUSHROOM | GOLDENROD)
}
/// Something one could stand on that did not grow there. (Nobody stands on what hangs in a palm.)
fn ground(s: State) -> bool {
    s != AIR && fast()[id(s) as usize].kind == Kind::Mat && !trunk(s) && meta(s) != shape::THIN
}

/// Where the ground is in a column: under the leaves, and under whatever has been dug away since anybody last looked from above.
pub fn floor(c: &Column, x: i32, z: i32) -> i32 {
    let t = c.top[(z * CS + x) as usize] as i32;
    // (no tree is higher than that)
    let lo = (t - 80).max(1);
    (lo..=t).rev().find(|y| ground(c.get(x, *y, z))).unwrap_or(lo)
}

/// Every block of a find that somebody could go up to and put a hand on, in this column, nearest the spot first. `free` says where
/// anything may be taken at all. It goes by the same rules as `spy` and `inside`, or else there would be finds with nothing in them.
pub fn showing(c: &Column, q: &Find, free: &dyn Fn(i32, i32) -> bool) -> Vec<[i32; 3]> {
    let (ox, oz) = (c.cx * CS, c.cz * CS);
    let air = |x: i32, y: i32, z: i32| (0..CS).contains(&x) && (0..CS).contains(&z) && c.get(x, y, z) == AIR;
    let bare = |x: i32, y: i32, z: i32| air(x, y + 1, z) || air(x + 1, y, z) || air(x - 1, y, z) || air(x, y, z + 1) || air(x, y, z - 1);
    let deep = (ox..ox + CS).contains(&q.at[0]) && (oz..oz + CS).contains(&q.at[2]) && q.at[1] < floor(c, q.at[0] - ox, q.at[2] - oz) - 6;
    let mut v = vec![];
    for z in 0..CS {
        for x in 0..CS {
            if !free(ox + x, oz + z) {
                continue;
            }
            let g = floor(c, x, z);
            let (lo, hi) = match q.sort {
                Sort::Ore | Sort::Gems if deep => (4, g),
                Sort::Ore | Sort::Gems => ((g - 6).max(2), g),
                Sort::Timber | Sort::Plants => (g + 1, c.top[(z * CS + x) as usize] as i32),
                _ => continue,
            };
            for y in lo..=hi {
                let s = c.get(x, y, z);
                if s != AIR && match q.sort {
                    Sort::Timber => trunk(s),
                    Sort::Plants => herb(s),
                    _ => vein(id(s)).is_some_and(|v| v.3 == q.item) && (bare(x, y, z) || !deep && g - y < 2),
                } {
                    v.push([ox + x, y, oz + z]);
                }
            }
        }
    }
    v.sort_by_key(|p| ((p[0] - q.at[0]).pow(2) + (p[1] - q.at[1]).pow(2) * 2 + (p[2] - q.at[2]).pow(2), *p));
    v
}

/// What is written down about a find and what is there do not always agree, and what is there counts. The block that has
/// been begun stays begun.
fn reckon(left: f32, blocks: usize, per: f32) -> f32 {
    if blocks == 0 {
        return 0.0;
    }
    let begun = left - ((left / per).ceil() - 1.0).max(0.0) * per;
    (blocks as f32 - 1.0) * per + if begun > 0.0 { begun } else { per }
}

/// What is there of one of these trees and belongs to none of the others: what one takes away with it.
pub(super) fn alone(trees: &[Rooted], k: usize, get: &mut dyn FnMut(i32, i32, i32) -> State) -> Vec<Gone> {
    let mine: FxHashSet<[i32; 3]> = trees[k].1.iter().map(|c| c.0).collect();
    let mut theirs: FxHashMap<[i32; 3], State> = Default::default();
    for (_, t) in trees.iter().enumerate().filter(|(j, _)| *j != k) {
        for (p, s) in t.1.iter().filter(|c| mine.contains(&c.0)) {
            // (as in `plants`: a leaf gives way to wood, and otherwise whoever came first)
            let e = theirs.entry(*p).or_insert(*s);
            if !leaf(*s) && leaf(*e) {
                *e = *s;
            }
        }
    }
    trees[k].1.iter().filter_map(|(p, s)| {
        let was = get(p[0], p[1], p[2]);
        let now = theirs.get(p).copied().unwrap_or(AIR);
        (id(was) == id(*s) && id(now) != id(was)).then_some((*p, was, now))
    }).collect()
}

/// A whole tree that the land has no record of, because somebody planted it, from any piece of its wood: what hangs together with it and is
/// nearer to its foot than to that of any other. With what was lying on it, or hanging from it.
pub fn tree(at: [i32; 3], get: &mut dyn FnMut(i32, i32, i32) -> State) -> Vec<Gone> {
    let round = |p: [i32; 3]| (0..27).filter(|k| *k != 13).map(move |k| [p[0] + k % 3 - 1, p[1] + k / 9 - 1, p[2] + k / 3 % 3 - 1]);
    let flat = |a: [i32; 3], b: [i32; 3]| (a[0] - b[0]).pow(2) + (a[2] - b[2]).pow(2);
    // down whatever wood there is, to where it stands
    let (mut foot, mut open, mut seen) = (at, vec![at], FxHashSet::from_iter([at]));
    while let Some(p) = open.pop() {
        if (p[1], flat(p, at)) < (foot[1], flat(foot, at)) {
            foot = p;
        }
        if seen.len() > 900 {
            break;
        }
        for q in round(p) {
            if flat(q, at) <= 64 && !seen.contains(&q) && trunk(get(q[0], q[1], q[2])) {
                seen.insert(q);
                open.push(q);
            }
        }
    }
    // whoever stands round it
    let mut others = vec![];
    for x in foot[0] - 14..=foot[0] + 14 {
        for z in foot[2] - 14..=foot[2] + 14 {
            if (x - foot[0]).abs().max((z - foot[2]).abs()) > 2 {
                others.extend((foot[1] - 5..=foot[1] + 5).find(|y| trunk(get(x, *y, z)) && ground(get(x, *y - 1, z))).map(|y| [x, y, z]));
            }
        }
    }
    let ours = |p: [i32; 3]| { let d = flat(p, foot); d <= 100 && others.iter().all(|o| d <= flat(p, *o)) };
    let mut out = vec![];
    let (mut open, mut seen) = (vec![foot], FxHashSet::from_iter([foot]));
    while let Some(p) = open.pop() {
        let s = get(p[0], p[1], p[2]);
        if !trunk(s) && !leaf(s) {
            // (snow, and moss)
            let k = fast()[id(s) as usize].kind;
            if p[1] > foot[1] && (matches!(k, Kind::Layer | Kind::Plant) && seen.contains(&[p[0], p[1] - 1, p[2]]) || k == Kind::Vine) {
                out.push((p, s, AIR));
            }
            continue;
        }
        out.push((p, s, AIR));
        if seen.len() > 9000 {
            continue;
        }
        for q in round(p) {
            // roots stay in the ground
            if q[1] >= foot[1] - 1 && ours(q) && seen.insert(q) {
                open.push(q);
            }
        }
    }
    out
}

/// Ground that is made as it is asked for.
struct Made<'a> {
    by: &'a Generator,
    cols: FxHashMap<(i32, i32), Column>,
}
impl Made<'_> {
    fn col(&mut self, c: (i32, i32)) -> &mut Column {
        let by = self.by;
        self.cols.entry(c).or_insert_with(|| by.column(c.0, c.1))
    }
    fn get(&mut self, x: i32, y: i32, z: i32) -> State {
        self.col((x >> 5, z >> 5)).get(x & 31, y, z & 31)
    }
}

impl Society {
    /// So much of a find is carried off, or as much as there is, and the ground has that much less in it. How much it came to.
    pub(super) fn hew(&mut self, ti: usize, find: u32, want: f32) -> f32 {
        let Some(q) = self.towns[ti].finds.iter().find(|q| q.id == find).cloned() else { return 0.0 };
        // (nobody walks a day for the last handful: it goes with the rest)
        let share = |left: f32| if left - want < 4.0 { left } else { want.max(0.0).floor() };
        let per = per_block(q.sort);
        let (n, left);
        if per == 0.0 || q.item == 0 {
            n = share(q.left);
            left = q.left - n;
        } else {
            let land = self.land.clone();
            let by = Generator { map: land.map.clone(), over: Some(land.clone()) };
            let mut made = Made { by: &by, cols: Default::default() };
            let free = |x: i32, z: i32| self.may_take(x, z);
            let mut v = showing(made.col(q.cell), &q, &free);
            let mut trees = if q.sort == Sort::Timber { by.trees_over(q.cell.0, q.cell.1) } else { vec![] };
            let spared = if q.sort == Sort::Timber { self.spared(&trees, &v, &mut |x, y, z| made.get(x, y, z)) } else { Default::default() };
            v.retain(|p| !spared.contains(p));
            let has = reckon(q.left, v.len(), per);
            n = share(has);
            let keep = ((has - n) / per).ceil() as usize;
            let mut out: Vec<Gone> = vec![];
            if q.sort == Sort::Timber {
                while v.len() > keep {
                    let set: FxHashSet<[i32; 3]> = v.iter().copied().collect();
                    // the nearest, and rather one that stands well inside: the crowns of the others hang over next door, which has to be made as well
                    let far = |t: &Rooted| t.1.iter().filter(|c| trunk(c.1) && set.contains(&c.0)).map(|c| (c.0[0] - q.at[0]).pow(2) + (c.0[2] - q.at[2]).pow(2)).min();
                    let out_of_it = |t: &Rooted| t.1.iter().any(|c| (c.0[0] >> 5, c.0[2] >> 5) != q.cell);
                    let next = (0..trees.len()).filter_map(|k| far(&trees[k]).map(|d| (out_of_it(&trees[k]), d, k))).min();
                    let t = match next {
                        Some((_, _, k)) => {
                            let t = alone(&trees, k, &mut |x, y, z| made.get(x, y, z));
                            land.felled.write().insert(trees.remove(k).0, self.clock.t);
                            t
                        }
                        None => {
                            let t = tree(v[0], &mut |x, y, z| made.get(x, y, z));
                            t.iter().for_each(|(p, was, _)| self.gone(*p, *was));
                            t
                        }
                    };
                    if t.is_empty() && next.is_none() {
                        break;
                    }
                    for (p, _, now) in &t {
                        made.col((p[0] >> 5, p[2] >> 5)).set(p[0] & 31, p[1], p[2] & 31, *now);
                    }
                    out.extend(t);
                    v = showing(made.col(q.cell), &q, &free);
                    v.retain(|p| !spared.contains(p));
                }
            } else {
                let c = made.col(q.cell);
                for p in &v[..v.len() - keep.min(v.len())] {
                    let was = c.get(p[0] & 31, p[1], p[2] & 31);
                    c.set(p[0] & 31, p[1], p[2] & 31, AIR);
                    self.gone(*p, was);
                    out.push((*p, was, AIR));
                }
                v = showing(c, &q, &free);
            }
            left = reckon(has - n, v.len(), per);
            self.hewn.extend(out);
        }
        if let Some(q) = self.towns[ti].finds.iter_mut().find(|q| q.id == find) {
            q.left = left;
        }
        n
    }

    /// May anything be taken out of the ground here at all? Not from under what somebody has built, nor out of the road; and nobody lays an axe to one
    /// of the great trees, of which there are few.
    pub fn may_take(&self, x: i32, z: i32) -> bool {
        let m = &self.land.map;
        !self.is_yours(x, z) && self.land.lot_at(x, z).is_none() && !self.land.high_road(x, z) && m.sight_no(x, z, 0).is_none_or(|i| m.wonders[i].kind != Sight::GreatTree)
    }

    /// The wood that is left alone: all there is of any tree that has so much as a bough over ground where nothing may be taken. (Of the trees the
    /// land has no record of, those that `logs` belong to are looked at.)
    fn spared(&self, trees: &[Rooted], logs: &[[i32; 3]], get: &mut dyn FnMut(i32, i32, i32) -> State) -> FxHashSet<[i32; 3]> {
        let mut asked: FxHashMap<(i32, i32), bool> = Default::default();
        let (mut known, mut out) = (FxHashSet::default(), FxHashSet::default());
        let mut look = |wood: Vec<[i32; 3]>| {
            if wood.iter().any(|p| !*asked.entry((p[0], p[2])).or_insert_with(|| self.may_take(p[0], p[2]))) {
                out.extend(wood);
            }
        };
        for t in trees {
            let wood: Vec<[i32; 3]> = t.1.iter().filter(|c| trunk(c.1)).map(|c| c.0).collect();
            known.extend(wood.iter().copied());
            look(wood);
        }
        for p in logs {
            if !known.contains(p) {
                let wood: Vec<[i32; 3]> = tree(*p, get).iter().filter(|g| trunk(g.1)).map(|g| g.0).chain([*p]).collect();
                known.extend(wood.iter().copied());
                look(wood);
            }
        }
        out
    }

    /// Nobody has been back to cut it again: after a few years there is a wood there.
    pub(super) fn woods_come_back(&mut self) {
        let (now, year) = (self.clock.t, self.clock.year_days() as f64 * DAY);
        self.land.felled.write().retain(|_, t| now - *t < 3.0 * year);
    }

    /// Whatever goes out of the ground goes out of the books, whoever took it: nobody is to come for it from a long way off and find it there.
    pub(super) fn gone(&self, p: [i32; 3], was: State) {
        if vein(id(was)).is_some() || trunk(was) || leaf(was) || herb(was) || fast()[id(was) as usize].kind == Kind::Layer {
            self.land.worked.write().entry((p[0] >> 5, p[2] >> 5)).or_default().push((p, AIR));
        }
    }
}

/// A place in the rock, or a tree, that somebody is at work on.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub at: [i32; 3],
    pub what: State,
    pub phase: Doing,
    pub t: f32,
    /// when they were last at it
    pub last: f32,
    /// the nearest they have come to it
    pub near: f32,
    /// where they mean to stand, where there is no getting to, and the end of the way that comes nearest
    pub foot: Option<Vec3>,
    pub no: Vec<Vec3>,
    pub end: Option<Vec3>,
    /// what stands in the way and is coming out first, and how much of that there has been
    pub way: Option<([i32; 3], State)>,
    pub cut: u8,
    /// how much is in their arms
    pub load: f32,
    /// which find it belongs to, if to any: whose, and which
    pub find: Option<(u16, u32)>,
    /// where the others put theirs
    pub heap: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing { Walk, /** taking out what is in the way */ Clear, Work, Carry }
impl Face {
    fn new(at: [i32; 3], what: State, find: Option<(u16, u32)>, heap: Vec3, now: f32) -> Face {
        Face { at, what, phase: Doing::Walk, t: 0.0, last: now, near: 1e9, foot: None, no: vec![], end: None, way: None, cut: 0, load: 0.0, find, heap }
    }
}
/// As much as one of them carries home from one stop, dug by hand or by the hour.
pub const EACH: f32 = 60.0;
/// As much as anybody takes out of the way of one block.
const WAY: u8 = 14;
/// Can somebody whose feet are here put a hand, or a pick, on that?
fn touches(feet: Vec3, c: Vec3) -> bool {
    let d = c - feet - Vec3::Y;
    d.x.hypot(d.z) < 2.3 && (-2.6..3.4).contains(&d.y)
}
fn middle(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5)
}

impl Stage {
    /// Ground that was loaded while somebody worked at it out of sight.
    pub(super) fn show_hewn(&mut self) {
        for (p, was, now) in std::mem::take(&mut self.soc.hewn) {
            // (what somebody has put there since is theirs)
            if self.store.get(p[0], p[1], p[2]).is_some_and(|s| id(s) == id(was)) {
                space::put(&self.store, p[0], p[1], p[2], now);
                self.changed((p[0], p[1], p[2]));
            }
        }
    }

    /// The places people have given up trying to reach.
    pub fn shy_places(&self) -> Vec<[i32; 3]> {
        self.shy.iter().copied().collect()
    }

    /// A step of honest work: up to it, at it, and off with it. Nothing, if this is nobody who digs, or there is nothing here to dig.
    pub(super) fn hew_on(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        // (whoever was called away and has been gone a while looks again)
        if a.face.as_ref().is_some_and(|f| self.time - f.last > 8.0 && f.phase != Doing::Carry) {
            a.face = None;
        }
        if a.face.is_none() {
            if self.time < a.face_due {
                return a.face_wait.then(|| self.stand_back(a));
            }
            (a.face, a.face_wait) = self.next_face(a);
            if a.face.is_none() {
                a.face_due = self.time + 9.0;
                self.enough(a.id);
                return a.face_wait.then(|| self.stand_back(a));
            }
            a.act = Act::None;
            a.halt();
        }
        let mut q = a.face.take()?;
        (q.t, q.last) = (q.t + dt, self.time);
        let c = middle(q.at);
        if q.phase != Doing::Carry && self.store.get(q.at[0], q.at[1], q.at[2]).is_none_or(|s| id(s) != id(q.what)) {
            // somebody else has had it
            a.act = Act::None;
            return Some(Vec3::ZERO);
        }
        let mut want = Vec3::ZERO;
        match q.phase {
            Doing::Walk => {
                let flat = (c.x - a.pos.x).hypot(c.z - a.pos.z);
                if flat < q.near - 0.4 {
                    (q.near, q.t) = (flat, 0.0);
                }
                if touches(a.pos, c) {
                    a.halt();
                    // (what lies under the turf is dug for)
                    q.way = self.lid(q.at, q.what);
                    (q.phase, q.t) = (if q.way.is_some() { Doing::Clear } else { Doing::Work }, 0.0);
                } else if let Some(f) = q.foot {
                    match self.go(a, f, 0.35, Pace::Walk, dt) {
                        Reach::Going(v) if q.t < 12.0 => want = v,
                        r => {
                            // there, and it was only a step on the way; or not from there, then
                            if !matches!(r, Reach::There) {
                                q.no.push(f);
                            }
                            (q.foot, q.t) = (None, 0.0);
                            a.halt();
                        }
                    }
                } else if q.t > 0.2 && !self.way_up(a, &mut q, c) {
                    // there is no way up to it
                    if self.shy.len() > 500 {
                        self.shy.clear();
                    }
                    self.shy.insert(q.at);
                    a.halt();
                    a.face_due = self.time + 0.5;
                    return Some(want);
                }
            }
            Doing::Clear => {
                let Some((w, was)) = q.way.filter(|w| self.store.get(w.0[0], w.0[1], w.0[2]).is_some_and(|s| id(s) == id(w.1))) else {
                    (q.way, q.phase, q.t) = (None, Doing::Walk, 0.0);
                    a.face = Some(q);
                    return Some(want);
                };
                let rock = fast()[id(was) as usize].flags & f::ROCK != 0;
                self.dig_away(a, middle(w), if rock { Act::Mine } else { Act::Dig }, if rock { PICKAXE } else { SHOVEL }, dt);
                if q.t > if rock { 8.0 } else { 3.5 } {
                    self.take_out(w, was);
                    (q.way, q.phase, q.t, q.near) = (None, Doing::Walk, 0.0, 1e9);
                    (q.no, q.end) = (vec![], None);
                    q.cut += 1;
                    a.act = Act::None;
                }
            }
            Doing::Work => {
                let (act, tool, secs) = if trunk(q.what) { (Act::Swing, AXE, 70.0) } else if herb(q.what) { (Act::PickUp, 0, 4.0) } else { (Act::Mine, PICKAXE, 40.0) };
                self.dig_away(a, c, act, tool, dt);
                let p = self.soc.p(a.id);
                let k = p.skill(p.role.skill()).max(p.skill(Skill::Endure));
                if q.t > secs * (1.0 - 0.5 * k) {
                    q.load = self.out_with_it(a, &q);
                    (q.phase, q.t, q.near) = (Doing::Carry, 0.0, 1e9);
                    a.act = Act::None;
                    if q.load == 0.0 {
                        // (it is somebody's by now, and stays where it is)
                        return Some(want);
                    }
                }
            }
            Doing::Carry => {
                a.hold = [0, id(q.what)];
                match self.go(a, q.heap, 1.8, Pace::Walk, dt) {
                    Reach::Going(v) if q.t < 45.0 => want = v,
                    _ => {
                        if a.act != Act::PickUp {
                            a.act = Act::PickUp;
                            a.tgt = Some(a.pos + dir_of(a.yaw) * 0.7);
                            q.t = 45.0;
                        }
                        if q.t > 45.9 {
                            self.put_by(a, &q);
                            a.act = Act::None;
                            a.hold = [0; 2];
                            return Some(want);
                        }
                    }
                }
            }
        }
        a.face = Some(q);
        Some(want)
    }

    /// They have what they can carry, or all of it that can be got at: nobody stands about out there. The leg is over, for all of them, unless one
    /// is still at it.
    fn enough(&mut self, id: Id) {
        let now = self.soc.clock.t;
        let busy = |i: &Id| *i != id && self.get(*i).is_some_and(|b| b.face.as_ref().is_some_and(|f| self.time - f.last < 8.0));
        let Some(k) = self.soc.treks.iter().position(|t| t.who.contains(&id) && t.leg == Leg::Look && matches!(t.aim, Aim::Fetch(_)) && !t.back && t.way.is_empty()) else { return };
        // (fish and wrecks go by the hour)
        if self.soc.before_them(id).is_none_or(|q| per_block(q.sort) == 0.0) || self.soc.treks[k].who.iter().any(busy) {
            return;
        }
        let t = &mut self.soc.treks[k];
        // what they have, they have been seen to dig: the hours add nothing to it
        (t.until, t.by_hand) = (t.until.min(now), f32::MAX);
        for i in t.who.clone() {
            if let Some(e) = &mut self.soc.errands[i as usize] {
                e.until = e.until.min(now);
            }
        }
    }

    /// Somewhere to stand from which it can be touched, and to which a way leads; or as near as one gets, and from there straight at it, a block
    /// and a step at a time. False if that will not do either.
    fn way_up(&mut self, a: &mut Live, q: &mut Face, c: Vec3) -> bool {
        // (one way looked for at a time: that is what it costs)
        q.t = 0.0;
        let store = self.store.clone();
        let mut best: Option<(f32, Vec3)> = None;
        if q.no.len() < 4 {
            for dy in [-0.9, -3.0, 1.2] {
                self.space.beside(&store, c + Vec3::Y * dy, 2, |p| {
                    let v = (p - a.pos).length() * 0.2 + ((p.x - c.x).hypot(p.z - c.z) - 1.3).abs() + (p.y - a.pos.y).abs() * 0.3;
                    if touches(p, c) && !q.no.iter().any(|n| (*n - p).length() < 0.6) && best.is_none_or(|b| v < b.0) {
                        best = Some((v, p));
                    }
                    v
                });
            }
        }
        if let Some((_, p)) = best {
            let legs = self.legs(a);
            let (way, good) = self.space.path(&store, a.pos, p, 0.35, &legs, 5000);
            if good {
                q.foot = Some(p);
            } else {
                q.no.push(p);
                q.end = q.end.or(way.last().map(|w| w.at));
            }
            return true;
        }
        if let Some(e) = q.end.take().filter(|e| q.cut == 0 && (*e - a.pos).length() > 1.2) {
            q.foot = Some(e);
            return true;
        }
        // ---- a way of their own
        if q.cut >= WAY {
            return false;
        }
        let p = (a.pos + Vec3::Y * 0.05).floor().as_ivec3();
        let d = c - a.pos;
        let side = if d.x.abs() > d.z.abs() { IVec3::X * d.x.signum() as i32 } else { IVec3::Z * d.z.signum() as i32 };
        let open = |q: IVec3| store.get(q.x, q.y, q.z).is_some_and(passable);
        let rise = c.y - a.pos.y - 1.0;
        let up = if rise > 2.0 && !open(p + side) { 1 } else if rise < -1.5 && !open(p + side - IVec3::Y) { -1 } else { 0 };
        let n = p + side + IVec3::Y * up;
        // from the top down: room to climb, a head, feet
        let rooms = [if up == 1 { p + IVec3::Y * 2 } else { n + IVec3::Y * (1 - up) }, n + IVec3::Y, n];
        match rooms.into_iter().find(|r| !open(*r)) {
            Some(r) => {
                let (r, was) = ([r.x, r.y, r.z], store.get(r.x, r.y, r.z).unwrap_or(AIR));
                if !self.may_go(r, was) {
                    return false;
                }
                (q.way, q.phase, q.t) = (Some((r, was)), Doing::Clear, 0.0);
            }
            // nothing in the way: there is a step, or there is a drop
            None => {
                if open(n - IVec3::Y) && open(n - IVec3::Y * 2) {
                    return false;
                }
                q.cut += 1;
                (q.no, q.end) = (vec![], None);
                (q.foot, q.t) = (Some(n.as_vec3() + Vec3::new(0.5, 0.0, 0.5)), 0.0);
            }
        }
        true
    }

    /// Is this only ground, nobody's, with no water behind it? (And no tree: nobody cuts steps into one to get at the rest of it.)
    fn may_go(&self, p: [i32; 3], s: State) -> bool {
        let q = &fast()[id(s) as usize];
        let wet = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::Z, IVec3::NEG_Z].iter().any(|d| self.store.get(p[0] + d.x, p[1] + d.y, p[2] + d.z).is_some_and(|s| fast()[id(s) as usize].kind == Kind::Liquid));
        q.flags & f::NATURAL != 0 && matches!(q.kind, Kind::Mat | Kind::Leaves) && !trunk(s) && BLOCKS[id(s) as usize].hard < 900.0 && !wet && self.soc.may_take(p[0], p[2])
    }

    /// The turf over a block that shows on no side.
    fn lid(&self, at: [i32; 3], what: State) -> Option<([i32; 3], State)> {
        let shut = |d: IVec3| self.store.get(at[0] + d.x, at[1] + d.y, at[2] + d.z).is_some_and(|s| !passable(s));
        if trunk(what) || herb(what) || [IVec3::Y, IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z].into_iter().any(|d| !shut(d)) {
            return None;
        }
        let over = [at[0], at[1] + 1, at[2]];
        self.store.get(over[0], over[1], over[2]).filter(|s| self.may_go(over, *s)).map(|s| (over, s))
    }

    /// Whatever it is, one stands before it, looks at it and hits it.
    fn dig_away(&mut self, a: &mut Live, c: Vec3, act: Act, tool: u16, dt: f32) {
        self.turn(a, yaw_of(c - a.pos), dt * 1.6);
        (a.act, a.hold, a.tgt) = (act, [0, tool], Some(c));
        a.focus = Focus { at: c, who: 0, pull: 0.9, until: self.time + 0.3 };
        self.clang(a);
    }
    fn take_out(&mut self, p: [i32; 3], was: State) {
        space::put(&self.store, p[0], p[1], p[2], AIR);
        self.changed((p[0], p[1], p[2]));
        self.soc.gone(p, was);
        self.bared(p);
        self.events.push(Event::Sound { name: super::hands::dig_sound(was), at: middle(p), loud: 0.6 });
    }

    /// Everything within reach is spoken for, or they have as much as they can carry.
    fn stand_back(&mut self, a: &mut Live) -> Vec3 {
        a.act = Act::HandOnHip;
        a.hold = [0; 2];
        Vec3::ZERO
    }

    /// What there is of a find in ground that is loaded, for whoever stands before it: by the same rules as `hew`, or the books do not balance.
    fn shows(&self, q: &Find) -> Option<Vec<[i32; 3]>> {
        let col = self.store.col(q.cell.0, q.cell.1)?;
        let mut v = showing(&col.read(), q, &|x, z| self.soc.may_take(x, z));
        if q.sort == Sort::Timber && !v.is_empty() {
            let land = self.soc.land.clone();
            let trees = Generator { map: land.map.clone(), over: Some(land) }.trees_over(q.cell.0, q.cell.1);
            let spared = self.soc.spared(&trees, &v, &mut |x, y, z| self.store.get(x, y, z).unwrap_or(AIR));
            v.retain(|p| !spared.contains(p));
        }
        Some(v)
    }

    /// What to go at: for a party, whatever they were sent for; for anybody else who digs or fells, what the town has been
    /// told of and is within a walk, and failing that a tree nobody planted or bare rock. If there is nothing: is it worth waiting?
    fn next_face(&mut self, a: &Live) -> (Option<Face>, bool) {
        let sent = self.soc.trek_of(a.id).filter(|t| matches!(t.aim, Aim::Fetch(_)) && !t.back && t.way.is_empty()).map(|t| (t.home, Vec3::from(t.to), t.by_hand >= EACH * t.who.len() as f32 - 0.5));
        let p = self.soc.p(a.id);
        let (role, town) = (p.role, sent.map_or(p.town, |s| s.0));
        if !p.adult(&self.soc.clock) || sent.is_none() && !matches!(role, Role::Miner | Role::Woodcutter | Role::Mason) {
            return (None, false);
        }
        // ---- a find
        let near = |q: &&Find| q.left > 0.0 && per_block(q.sort) > 0.0 && (q.at[0] as f32 - a.pos.x).hypot(q.at[2] as f32 - a.pos.z) < 110.0 && if role == Role::Woodcutter { q.sort == Sort::Timber } else { matches!(q.sort, Sort::Ore | Sort::Gems) };
        let finds: Vec<Find> = match sent {
            Some(_) => self.soc.before_them(a.id).filter(|q| per_block(q.sort) > 0.0).into_iter().collect(),
            None => self.soc.towns.get(town as usize).map_or(vec![], |t| t.finds.iter().filter(near).cloned().collect()),
        };
        if sent.is_some_and(|s| s.2) {
            return (None, true);
        }
        let heap = sent.map(|s| s.1).or_else(|| self.soc.errands[a.id as usize].as_ref().filter(|e| e.lot.is_some()).map(|e| Vec3::from(e.to))).filter(|h| (*h - a.pos).length() < 70.0).unwrap_or(a.pos);
        let taken: Vec<[i32; 3]> = self.live.iter().flatten().filter(|b| b.id != a.id).filter_map(|b| b.face.as_ref().filter(|f| self.time - f.last < 8.0 && f.phase != Doing::Carry).map(|f| f.at)).collect();
        for q in &finds {
            let Some(v) = self.shows(q) else { continue };
            // whoever stands before it sees how much there is
            let left = reckon(q.left, v.len(), per_block(q.sort));
            let apart = if q.sort == Sort::Timber { 4 } else { 1 };
            let best = v.into_iter().filter(|p| !self.shy.contains(p) && !taken.iter().any(|t| (t[0] - p[0]).abs().max((t[2] - p[2]).abs()) < apart && (apart > 1 || t[1] == p[1]))).min_by(|x, y| {
                let d = |p: &[i32; 3]| (p[0] as f32 - a.pos.x).hypot(p[2] as f32 - a.pos.z) + (p[1] as f32 - a.pos.y - 1.0).abs() * 1.6;
                d(x).total_cmp(&d(y))
            });
            let found = best.and_then(|at| Some(Face::new(at, self.store.get(at[0], at[1], at[2])?, Some((town, q.id)), heap, self.time)));
            if let Some(f) = self.soc.towns.get_mut(town as usize).and_then(|t| t.finds.iter_mut().find(|f| f.id == q.id)) {
                f.left = left;
            }
            if found.is_some() {
                return (found, false);
            }
        }
        if sent.is_some() {
            return (None, !finds.is_empty());
        }
        // ---- or whatever there is
        let at = self.source(a.pos, if role == Role::Woodcutter { Stuff::Timber } else { Stuff::Stone }).filter(|p| !self.shy.contains(p) && !taken.contains(p));
        (at.and_then(|at| Some(Face::new(at, self.store.get(at[0], at[1], at[2])?, None, heap, self.time))), false)
    }

    /// The first of these pieces of wood that belongs to a tree which may be felled.
    pub(super) fn first_free(&self, logs: impl IntoIterator<Item = [i32; 3]>) -> Option<[i32; 3]> {
        let land = self.soc.land.clone();
        let by = Generator { map: land.map.clone(), over: Some(land) };
        let mut trees: FxHashMap<(i32, i32), Vec<Rooted>> = Default::default();
        logs.into_iter().find(|at| {
            let c = (at[0] >> 5, at[2] >> 5);
            self.to_fell(trees.entry(c).or_insert_with(|| by.trees_over(c.0, c.1)), *at).is_some()
        })
    }
    /// Which of the trees it is that this piece of wood belongs to, if it is one of them; and nothing at all if that is one to be left alone.
    fn to_fell(&self, trees: &[Rooted], at: [i32; 3]) -> Option<Option<usize>> {
        let mut get = |x: i32, y: i32, z: i32| self.store.get(x, y, z).unwrap_or(AIR);
        let was = id(get(at[0], at[1], at[2]));
        let k = trees.iter().position(|t| t.1.iter().any(|c| c.0 == at && id(c.1) == was));
        let one = k.map_or(&[][..], |k| &trees[k..=k]);
        (!self.soc.spared(one, &[at], &mut get).contains(&at)).then_some(k)
    }

    /// Down with the whole of the tree that this piece of wood belongs to. What it was. (Nothing, if somebody has built on it since anybody set out.)
    pub(super) fn fell(&mut self, at: [i32; 3]) -> Vec<Gone> {
        let land = self.soc.land.clone();
        let by = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let store = self.store.clone();
        let mut get = |x: i32, y: i32, z: i32| store.get(x, y, z).unwrap_or(AIR);
        let trees = by.trees_over(at[0] >> 5, at[2] >> 5);
        let Some(which) = self.to_fell(&trees, at) else { return vec![] };
        let t = match which {
            Some(k) => {
                land.felled.write().insert(trees[k].0, self.soc.clock.t);
                alone(&trees, k, &mut get)
            }
            None => {
                let t = tree(at, &mut get);
                t.iter().for_each(|(p, was, _)| self.soc.gone(*p, *was));
                t
            }
        };
        for (p, _, now) in &t {
            space::put(&store, p[0], p[1], p[2], *now);
            self.changed((p[0], p[1], p[2]));
        }
        // a crack, and a long rustle
        for (name, loud) in [("wood", 1.0), ("leaves", 1.0)] {
            self.events.push(Event::Sound { name, at: Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5), loud });
        }
        t
    }

    /// Out of the ground, and off the books. How much there is to carry.
    fn out_with_it(&mut self, a: &mut Live, q: &Face) -> f32 {
        let gone = if trunk(q.what) {
            self.fell(q.at)
        } else {
            self.take_out(q.at, q.what);
            vec![(q.at, q.what, AIR)]
        };
        self.soc.p_mut(a.id).practise(Skill::Endure, 0.05);
        // (three to a block of stone, as builders reckon it)
        let load = if trunk(q.what) { gone.iter().filter(|g| trunk(g.1)).count().min(40) as f32 } else { 3.0 };
        let party = self.soc.trek_of(a.id).is_some();
        if trunk(q.what) && !party {
            self.replant(&gone);
        }
        if let Some((ti, k)) = q.find {
            let Some(f) = self.soc.towns.get(ti as usize).and_then(|t| t.finds.iter().find(|f| f.id == k)).cloned() else { return load };
            let per = per_block(f.sort);
            let n = gone.iter().filter(|g| if f.sort == Sort::Timber { trunk(g.1) } else { true }).count() as f32 * per;
            let shows = self.shows(&f).map_or(0, |v| v.len());
            if let Some(f) = self.soc.towns[ti as usize].finds.iter_mut().find(|f| f.id == k) {
                f.left = reckon((f.left - n).max(0.0), shows, per);
            }
            if let Some(t) = self.soc.treks.iter_mut().find(|t| t.who.contains(&a.id)) {
                // (`dig_out` counts the hours, and takes this off; and what they cannot carry stays where it fell)
                let n = n.min(EACH * t.who.len() as f32 - t.by_hand).max(0.0);
                t.by_hand += n;
                match t.load.iter_mut().find(|l| l.0 == f.item) {
                    Some(l) => l.1 += n,
                    None => t.load.push((f.item, n)),
                }
            }
        }
        load
    }

    /// Whoever lives by a wood puts something back where a tree stood.
    fn replant(&mut self, gone: &[Gone]) {
        let Some(k) = gone.iter().find_map(|g| KINDS.iter().position(|k| k.1 == id(g.1))) else { return };
        // where the stem was, and not at the end of a root
        let stem = |p: &[i32; 3]| gone.iter().filter(|g| trunk(g.1) && (g.0[0], g.0[2]) == (p[0], p[2])).count();
        let soil = |p: &[i32; 3]| self.store.get(p[0], p[1] - 1, p[2]).is_some_and(|s| fast()[id(s) as usize].flags & f::SOIL != 0);
        let foot = gone.iter().filter(|g| trunk(g.1) && soil(&g.0)).map(|g| g.0).max_by_key(|p| (stem(p), *p));
        if let Some(c) = foot.map(|p| (p[0], p[1], p[2])).filter(|c| self.store.get(c.0, c.1, c.2) == Some(AIR)) {
            space::put(&self.store, c.0, c.1, c.2, SAPLING);
            self.changed(c);
            let vigour = 4 + self.rng.below(6) as u8;
            self.sow(c, Kin { form: k as u8, leaf: k as u8, vigour }.pack());
        }
    }

    /// On the heap with it. What a party digs is in their packs already; everybody else's is the town's.
    fn put_by(&mut self, a: &Live, q: &Face) {
        self.events.push(Event::Sound { name: if trunk(q.what) { "wood" } else if herb(q.what) { "leaves" } else { "stone" }, at: a.pos, loud: 0.5 });
        if self.soc.trek_of(a.id).is_some() {
            return;
        }
        let item = vein(id(q.what)).map(|v| v.3).or(herb(q.what).then_some(super::item::HERBS));
        let ti = self.soc.p(a.id).town as usize;
        let Some(t) = self.soc.towns.get_mut(ti) else { return };
        // (as much as a builder brings back from the same tree. Nobody builds with crystals, or with herbs)
        if let Some((sort, w)) = yard::worth(id(q.what)) {
            t.yard.put(sort, q.load * if item.is_some() { w } else { 6.0 });
        }
        if let Some(i) = item {
            t.market.good(i).stock += q.load;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::super::trek::{spy, Trek};
    use super::*;
    use crate::time::HOUR;
    use crate::world::block::{st, OAK, ORE_IRON};

    fn made(s: &Society, c: (i32, i32)) -> Column {
        Generator { map: s.land.map.clone(), over: Some(s.land.clone()) }.column(c.0, c.1)
    }
    /// Somewhere out in the wild where such a thing shows, not too far from the first town.
    fn somewhere(s: &Society, sort: Sort, item: u16) -> Find {
        wherever(s, sort, item).next().expect("somewhere with some of it showing")
    }
    fn wherever(s: &Society, sort: Sort, item: u16) -> impl Iterator<Item = Find> + '_ {
        let mid = s.land.history.places[0].clone();
        (0..6000)
            .map(move |i| { let (a, r) = (i as f32 * 0.61, 8.0 + (i as f32).sqrt() * 1.6); ((mid.x >> 5) + (a.cos() * r) as i32, (mid.z >> 5) + (a.sin() * r) as i32) })
            .filter(|c| s.land.map.holds(*c) && s.land.map_at(c.0 * 32 + 16, c.1 * 32 + 16).is_none())
            .filter_map(move |c| spy(&made(s, c), &|x, z| s.may_take(x, z)).into_iter().find(|q| q.sort == sort && (item == 0 || q.item == item)).map(|q| Find { id: 77, cell: c, at: q.at, what: q.what, worth: q.worth, sort: q.sort, item: q.item, left: q.left, ..Default::default() }))
    }
    /// All of a find that anybody may take, by the rules that `hew` goes by.
    fn there(s: &Society, q: &Find) -> Vec<[i32; 3]> {
        let by = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        let mut m = Made { by: &by, cols: Default::default() };
        let mut v = showing(m.col(q.cell), q, &|x, z| s.may_take(x, z));
        if q.sort == Sort::Timber {
            let spared = s.spared(&by.trees_over(q.cell.0, q.cell.1), &v, &mut |x, y, z| m.get(x, y, z));
            v.retain(|p| !spared.contains(p));
        }
        v
    }
    fn party(s: &mut Society, ti: usize) -> usize {
        let clock = s.clock;
        let who: Vec<Id> = s.towns[ti].folk.iter().copied().filter(|i| { let p = s.p(*i); *i > PLAYER && p.alive() && p.adult(&clock) }).take(3).collect();
        s.treks.push(Trek { id: 9001, lead: who[0], who, home: ti as u16, aim: Aim::Fetch(77), leg: Leg::Look, since: clock.t, began: clock.t, until: clock.t, from: [0.0; 3], to: [0.0; 3], food: 3.0, path: vec![], way: vec![], goal: (0, 0), back: false, nights: 0, finds: vec![], worth: 0.0, x: vec![], load: vec![], notes: vec![], by_hand: 0.0, marks: vec![], strong: 0, purse: 0.0, had: vec![] });
        s.treks.len() - 1
    }

    /// They go back for more until there is no more, and then there is a hole where it was.
    #[test]
    fn a_worked_out_vein_is_a_hole() {
        let mut s = world(5);
        let f = somewhere(&s, Sort::Ore, ORE_IRON);
        let ti = (0..s.towns.len()).find(|t| s.towns[*t].folk.len() > 40).expect("a town");
        let before = there(&s, &f).len();
        assert!(before > 0 && f.left > 0.0);
        s.towns[ti].finds.push(f.clone());
        let k = party(&mut s, ti);
        let mut trips = 0;
        loop {
            s.treks[k].began = s.clock.t - 6.0 * HOUR;
            let now = s.clock.t;
            s.dig_out(k, 77, now);
            trips += 1;
            let left = s.towns[ti].finds.iter().find(|q| q.id == 77).expect("still known").left;
            let n = there(&s, &f).len();
            assert_eq!(n, (left / 9.0).ceil() as usize, "{left} units left of it and {n} blocks showing");
            if left == 0.0 {
                break;
            }
            assert!(trips < 200, "there is no end to it");
        }
        let c = made(&s, f.cell);
        assert_eq!(c.get(f.at[0] & 31, f.at[1], f.at[2] & 31), AIR, "the very spot is as it was");
        assert!(!spy(&c, &|x, z| s.may_take(x, z)).iter().any(|q| q.item == ORE_IRON), "anybody walking past would find it again");
        // what they carried is what is missing, to the block
        let carried: f32 = s.treks[k].load.iter().filter(|l| l.0 == ORE_IRON).map(|l| l.1).sum();
        let gone = s.land.worked.read()[&f.cell].len();
        assert!((carried - gone as f32 * 9.0).abs() < 0.01, "{gone} blocks gone and {carried} units carried home");
        assert!(gone >= before && s.land.worked.read().len() == 1);
        eprintln!("{before} blocks of iron showed; {trips} trips, {gone} blocks gone, {carried} units");
    }

    /// How much wood and how many leaves hang on nothing, in and round a column.
    fn adrift(s: &Society, c: (i32, i32)) -> usize {
        let by = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        let mut m = Made { by: &by, cols: Default::default() };
        let (x0, z0) = (c.0 * 32 - 32, c.1 * 32 - 32);
        let (mut all, mut open) = (FxHashSet::default(), vec![]);
        for x in x0..x0 + 96 {
            for z in z0..z0 + 96 {
                let t = m.col((x >> 5, z >> 5)).top[((z & 31) * 32 + (x & 31)) as usize] as i32;
                for y in (t - 40).max(1)..=t {
                    let b = m.get(x, y, z);
                    if trunk(b) || leaf(b) {
                        all.insert([x, y, z]);
                        // (bushes are leaves that lie on the ground, and that is where they belong; and nobody knows what is over the edge)
                        if ground(m.get(x, y - 1, z)) || [x - x0, z - z0].iter().any(|d| *d == 0 || *d == 95) {
                            open.push([x, y, z]);
                        }
                    }
                }
            }
        }
        let mut held: FxHashSet<[i32; 3]> = open.iter().copied().collect();
        while let Some(p) = open.pop() {
            for k in 0..27 {
                let q = [p[0] + k % 3 - 1, p[1] + k / 9 - 1, p[2] + k / 3 % 3 - 1];
                if all.contains(&q) && held.insert(q) {
                    open.push(q);
                }
            }
        }
        if all.len() != held.len() && std::env::var("SAY").is_ok() {
            for p in all.iter().filter(|p| !held.contains(*p)).take(50) { eprintln!("   {} hangs at {p:?} over {}", BLOCKS[id(m.get(p[0], p[1], p[2])) as usize].name, BLOCKS[id(m.get(p[0], p[1] - 1, p[2])) as usize].name); }
        }
        all.len() - held.len()
    }

    /// Woods get thinner by the tree, from the foot to the last leaf.
    #[test]
    fn a_felled_tree_is_gone_to_the_last_leaf() {
        // (in three woods, a large one and two that are next to it)
        let some: Vec<Find> = wherever(&world(5), Sort::Timber, 0).take(3).collect();
        let clean = some.into_iter().enumerate().filter(|(k, f)| cut_down(f.clone(), *k == 0)).count();
        assert_eq!(clean, 3, "woods of which nothing hangs in the air");
    }
    /// All of one wood. Does nothing hang in the air afterwards?
    fn cut_down(f: Find, large: bool) -> bool {
        let mut s = world(5);
        let ti = (0..s.towns.len()).find(|t| s.towns[*t].folk.len() > 40).expect("a town");
        let logs = |s: &Society| there(s, &f).len();
        let (n0, loose) = (logs(&s), adrift(&s, f.cell));
        s.towns[ti].finds.push(f.clone());
        let got = s.hew(ti, 77, 150.0);
        let n1 = logs(&s);
        assert!(got == 150.0 || !large && got > 0.0);
        assert!(n1 < n0 && (!large || n1 + 60 > n0), "{n0} logs before and {n1} after: they came for a cartload");
        // and then all of it
        while s.towns[ti].finds.iter().find(|q| q.id == 77).expect("still known").left > 0.0 {
            s.hew(ti, 77, 600.0);
        }
        assert_eq!(logs(&s), 0);
        let now = adrift(&s, f.cell);
        if now > loose {
            eprintln!("{now} pieces of wood and leaf hang in the air, and {loose} did before, in {:?}", f.cell);
            return false;
        }
        let cut = s.land.felled.read().len();
        assert!(cut > if large { 3 } else { 0 } && s.land.worked.read().is_empty());
        eprintln!("{n0} logs, {n1} after a day; at the end {cut} trees are down, {loose} pieces adrift before and {now} after");
        // what is gone from ground that is loaded is the same as what is missing when it is made
        let gone: FxHashSet<[i32; 3]> = s.hewn.iter().map(|h| h.0).collect();
        let now = made(&s, f.cell);
        let was = { s.land.felled.write().clear(); made(&s, f.cell) };
        let (mut both, mut only) = (0, 0);
        for (i, y) in (0..1024).flat_map(|i| (1..now.top.iter().chain(&was.top).copied().max().unwrap_or(0) as i32 + 1).map(move |y| (i, y))) {
            let (x, z) = (i & 31, i >> 5);
            let (a, b) = (was.get(x, y, z), now.get(x, y, z));
            let cut = gone.contains(&[f.cell.0 * 32 + x, y, f.cell.1 * 32 + z]);
            if cut && b == a || !cut && b != a {
                only += 1;
                if std::env::var("SAY").is_ok() && only < 60 { eprintln!("   {x} {y} {z}: cut {cut}, was {}, is {}", BLOCKS[id(a) as usize].name, BLOCKS[id(b) as usize].name); }
            } else if cut {
                both += 1;
            }
        }
        // (a tuft of grass comes up where a stem was)
        assert!((both > 300 || !large) && only * 50 < both.max(300), "{both} blocks are gone by both accounts, {only} by one of them");
        true
    }

    /// Whoever cuts one that stands in a wood leaves the others as they were.
    #[test]
    fn one_tree_out_of_many() {
        let s = world(5);
        let f = somewhere(&s, Sort::Timber, 0);
        let at = there(&s, &f)[0];
        let by = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        let store = std::sync::Arc::new(crate::world::chunk::Store::default());
        for (x, z) in (0..9).map(|i| (f.cell.0 + i % 3 - 1, f.cell.1 + i / 3 - 1)) {
            store.insert(by.column(x, z));
        }
        let mut st = Stage::new(s, store);
        let t = st.fell(at);
        assert!(t.iter().any(|c| c.0 == at) && t.len() > 5);
        assert!(t.iter().all(|c| st.store.get(c.0[0], c.0[1], c.0[2]) == Some(c.2)));
        let after = by.column(f.cell.0, f.cell.1);
        let odd = (0..1024).flat_map(|i| (1..200).map(move |y| (i & 31, y, i >> 5))).filter(|(x, y, z)| { let q = [f.cell.0 * 32 + x, *y, f.cell.1 * 32 + z]; let (a, b) = (after.get(*x, *y, *z), st.store.get(q[0], q[1], q[2]).unwrap_or(AIR)); id(a) != id(b) && (trunk(a) || leaf(a) || trunk(b) || leaf(b)) }).count();
        assert!(odd <= 2, "{odd} blocks of wood and leaf are not as they would be if it had never grown there");
        assert_eq!(st.soc.land.felled.read().len(), 1);
    }

    /// A tree with its foot in the player's garden is the player's to the last bough, whoever comes for the timber; and the wood round it is not.
    #[test]
    fn a_tree_in_a_garden_is_left_alone() {
        let mut s = world(5);
        let by = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        // one that has a bough out over the next square (there are woods of nothing but poles)
        let square = |p: &[i32; 3]| (p[0] >> 2, p[2] >> 2);
        let (f, cell, wood, foot, bough) = wherever(&s, Sort::Timber, 0).find_map(|f| {
            let offered = there(&s, &f);
            by.trees_over(f.cell.0, f.cell.1).into_iter().find_map(|t| {
                let wood: FxHashSet<[i32; 3]> = t.1.iter().filter(|c| trunk(c.1)).map(|c| c.0).collect();
                let foot = *wood.iter().min_by_key(|p| (p[1], **p))?;
                let bough = *offered.iter().find(|p| wood.contains(*p) && square(p) != square(&foot))?;
                // (and there are others)
                (offered.iter().filter(|p| !wood.contains(*p)).count() > 60).then(|| (f.clone(), t.0, wood, foot, bough))
            })
        }).expect("a tree that spreads");
        s.mine.insert(square(&foot));
        let left = there(&s, &f);
        assert!(!left.is_empty() && !wood.iter().any(|p| left.contains(p)), "they have their eye on it");
        // ---- out of sight: all there is to be had
        let store = std::sync::Arc::new(crate::world::chunk::Store::default());
        for (x, z) in (0..9).map(|i| (f.cell.0 + i % 3 - 1, f.cell.1 + i / 3 - 1)) {
            store.insert(by.column(x, z));
        }
        let ti = (0..s.towns.len()).find(|t| s.towns[*t].folk.len() > 40).expect("a town");
        s.towns[ti].finds.push(f.clone());
        for _ in 0..200 {
            if s.towns[ti].finds.iter().find(|q| q.id == 77).expect("still known").left <= 0.0 {
                break;
            }
            s.hew(ti, 77, 600.0);
        }
        assert!(there(&s, &f).is_empty(), "there is some left that anybody may have");
        let gone: FxHashSet<[i32; 3]> = s.hewn.iter().filter(|h| h.2 == AIR).map(|h| h.0).collect();
        assert!(!gone.is_empty() && !wood.iter().any(|p| gone.contains(p)), "some of it has been carried off");
        assert!(!s.land.felled.read().is_empty() && !s.land.felled.read().contains_key(&cell));
        // ---- and in sight, by a bough that is over nobody's ground
        let mut st = Stage::new(s, store);
        assert_eq!(st.first_free([bough]), None);
        assert!(st.fell(bough).is_empty() && st.store.get(bough[0], bough[1], bough[2]).is_some_and(trunk));
    }

    /// Parties sent for timber leave a great tree standing, whatever the find in their book says (there are worlds in which it was one).
    #[test]
    fn a_great_tree_is_no_timber() {
        let mut s = world(5);
        let w = *s.land.map.wonders.iter().find(|w| w.kind == Sight::GreatTree && s.land.map_at(w.x, w.z).is_none()).expect("a great tree");
        let cells: Vec<(i32, i32)> = ((w.z - w.r) >> 5..=(w.z + w.r) >> 5).flat_map(|z| ((w.x - w.r) >> 5..=(w.x + w.r) >> 5).map(move |x| (x, z))).collect();
        let near = |x: i32, z: i32| (x - w.x).pow(2) + (z - w.z).pow(2) < w.r * w.r;
        // what stands there, and what anybody passing by would call timber
        let wood = |s: &Society| cells.iter().map(|c| { let m = made(s, *c); (0..1024).filter(|i| near(c.0 * 32 + (i & 31), c.1 * 32 + (i >> 5))).map(|i| (w.y..w.y + w.tall).filter(|y| trunk(m.get(i & 31, *y, i >> 5))).count()).sum::<usize>() }).sum::<usize>();
        let n = wood(&s);
        assert!(n > 2000, "{n} logs in a great tree");
        assert!(!s.may_take(w.x, w.z) && !s.may_take(w.x + w.r - 2, w.z));
        for c in &cells {
            assert!(!spy(&made(&s, *c), &|x, z| s.may_take(x, z)).iter().any(|q| q.sort == Sort::Timber && near(q.at[0], q.at[2])));
        }
        for (i, c) in cells.iter().enumerate() {
            s.towns[0].finds.push(Find { id: 800 + i as u32, cell: *c, at: [w.x, w.y + 3, w.z], what: "timber".into(), worth: 0.6, sort: Sort::Timber, item: crate::world::block::OAK_LOG, left: 9000.0, ..Default::default() });
            s.hew(0, 800 + i as u32, 600.0);
        }
        assert_eq!(wood(&s), n, "somebody has taken an axe to it");
    }

    /// Whoever stands at the foot of a tree has some of it before them, however high it is; and the ground is where the tree stands.
    #[test]
    fn the_tallest_trees_have_a_foot() {
        use crate::world::flora::{grow, Tree};
        for (t, look) in [Tree::Redwood, Tree::Kapok, Tree::GiantSpruce].into_iter().flat_map(|t| (0..14u64).map(move |k| (t, k))) {
            let mut c = Column::empty(0, 0);
            for i in 0..1024 {
                c.set(i & 31, 63, i >> 5, crate::world::block::GRASS);
            }
            grow(t, look << 7, false, &mut |x, y, z, s| if y >= 0 { c.set(14 + x, 64 + y, 14 + z, s) });
            c.rebuild_top();
            assert_eq!(floor(&c, 14, 14), 63, "{t:?} {look}");
            let q = Find { id: 1, at: [14, 66, 14], sort: Sort::Timber, ..Default::default() };
            let low = showing(&c, &q, &|_, _| true).iter().map(|p| p[1]).min().expect("it is made of wood");
            assert!(low <= 66, "{t:?} {look}: the lowest log is {} above the ground", low - 63);
        }
    }

    /// No quarryman goes after herbs, and whoever has an armful of them all the same has no stone.
    #[test]
    fn herbs_are_not_stone() {
        let (mut st, who) = sent(&[[3, 65, 10]]);
        st.soc.treks.clear();
        st.soc.p_mut(who).role = Role::Miner;
        let ti = st.soc.p(who).town as usize;
        let at = [3, 64, 5];
        space::put(&st.store, at[0], at[1], at[2], LAVENDER);
        st.soc.towns[ti].finds = vec![Find { id: 78, cell: (0, 0), at, what: "herbs".into(), worth: 0.5, sort: Sort::Plants, item: super::super::item::HERBS, left: 3.0, ..Default::default() }];
        let a = st.live[0].take().expect("on the stage");
        let (face, _) = st.next_face(&a);
        assert!(face.is_none_or(|f| f.what != LAVENDER), "a miner picking flowers");
        let had = (st.soc.towns[ti].yard.have, st.soc.towns[ti].market.good(super::super::item::HERBS).stock);
        st.put_by(&a, &Face { load: 3.0, ..Face::new(at, LAVENDER, None, a.pos, 0.0) });
        assert_eq!(st.soc.towns[ti].yard.have, had.0, "and somebody will build with them");
        assert_eq!(st.soc.towns[ti].market.good(super::super::item::HERBS).stock, had.1 + 3.0);
    }

    /// Where a block goes, what grew on it goes; and nobody digs through a tree, or through a road.
    #[test]
    fn no_grass_hangs_over_a_hole() {
        use super::super::findings::tests::{bank, Bank};
        use crate::world::block::{GRASS, OAK_LOG, SHORT_GRASS, SNOW_LAYER, STONE};
        let mut st = Stage::new(world(5), bank(Bank::Shows));
        for (at, was, over) in [([3, 63, 5], GRASS, SHORT_GRASS), ([4, 69, 12], STONE, SNOW_LAYER)] {
            space::put(&st.store, at[0], at[1] + 1, at[2], over);
            assert!(st.may_go(at, was));
            st.take_out(at, was);
            assert_eq!((st.store.get(at[0], at[1], at[2]), st.store.get(at[0], at[1] + 1, at[2])), (Some(AIR), Some(AIR)));
        }
        assert!(!st.may_go([3, 64, 7], OAK_LOG));
        st.soc.mine.insert((3 >> 2, 7 >> 2));
        assert!(!st.may_go([3, 63, 7], GRASS));
    }

    /// Where a wood was, a house may stand; and it has no holes in it where the trees were.
    #[test]
    fn a_house_is_whole_where_a_wood_was_cut() {
        let s = world(5);
        let l = s.land.towns.iter().enumerate().find_map(|(i, t)| t.lots.iter().enumerate().position(|(k, _)| s.land.stands((i as u16, k as u16))).map(|k| t.lots[k].stand.clone())).expect("a house");
        let c = ((l.x + 3) >> 5, (l.z + 3) >> 5);
        let before = made(&s, c);
        let mut n = 0;
        for y in 1..200 {
            for (x, z) in (0..1024).map(|i| (i & 31, i >> 5)) {
                if s.land.lot_at(c.0 * 32 + x, c.1 * 32 + z).is_some() && fast()[id(before.get(x, y, z)) as usize].flags & f::NATURAL == 0 && before.get(x, y, z) != AIR {
                    s.land.worked.write().entry(c).or_default().push(([c.0 * 32 + x, y, c.1 * 32 + z], AIR));
                    n += 1;
                }
            }
        }
        let after = made(&s, c);
        let holes = s.land.worked.read()[&c].iter().filter(|(p, _)| after.get(p[0] & 31, p[1], p[2] & 31) == AIR).count();
        assert!(n > 100 && holes == 0, "{holes} holes in {n} blocks of house");
    }

    /// Somebody with a pick, in sight: the block they were at is gone, there is less in the find, and it is in the yard.
    #[test]
    fn a_miner_in_sight_takes_a_real_block_out() {
        use super::super::findings::tests::{bank, Bank};
        use super::super::mind::{Errand, Goal};
        let mut st = Stage::new(world(5), bank(Bank::Shows));
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let who = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&clock) && p.role != Role::Stock && p.plight.is_none() && p.follows == 0 && st.soc.trek_of(*i).is_none() }).expect("somebody");
        st.soc.p_mut(who).role = Role::Miner;
        let ti = st.soc.p(who).town as usize;
        let gold = crate::world::block::ORE_GOLD;
        // (somebody said there was a good deal more of it than there is)
        st.soc.towns[ti].finds = vec![Find { id: 77, cell: (0, 0), at: [7, 65, 10], what: "gold".into(), worth: 1.0, sort: Sort::Gems, item: gold, left: 540.0, ..Default::default() }];
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Work, lot: None, spot: u16::MAX, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 900.0, from: [7.0, 64.0, 2.0], to: [7.0, 64.0, 2.0], why: "it is there".into(), task: 0, haste: false });
        let mut l = Live::new(who, Vec3::new(7.0, 64.0, 2.0), 0.0, 1.7, 9);
        l.plan.push_back(Step::Stay(Stay::Field));
        st.live.push(Some(Box::new(l)));
        st.at.insert(who, 0);
        let count = |st: &Stage| (6..9).flat_map(|x| (65..67).map(move |y| (x, y))).filter(|(x, y)| st.store.get(*x, *y, 10).is_some_and(|s| id(s) == gold)).count();
        assert_eq!(count(&st), 6);
        let (mut carried, mut pick, had) = (false, false, st.soc.towns[ti].yard.have);
        for _ in 0..20 * 170 {
            st.time += 0.05;
            st.sit_in(0.05);
            let a = st.get(who).expect("at work");
            carried |= a.hold[1] == gold;
            pick |= a.hold[1] == PICKAXE && a.act == Act::Mine && a.face.is_some();
        }
        let n = count(&st);
        assert!(pick, "nobody took a pick to it");
        assert!(n < 6, "nearly three minutes with a pick, and all of it is there");
        assert!(carried, "and nobody carried any of it");
        assert_eq!(st.soc.towns[ti].finds[0].left, 9.0 * n as f32, "{n} blocks there");
        assert_eq!(st.soc.land.worked.read()[&(0, 0)].len(), 6 - n, "whoever makes this ground again will put it back");
        assert!(st.soc.towns[ti].yard.have != had, "it never got to the yard");
        eprintln!("{} blocks in nearly three minutes", 6 - n);

        // and what is taken out of sight goes from ground that is loaded, but not what somebody has put there since
        let (x, y) = (6..9).flat_map(|x| (65..67).map(move |y| (x, y))).find(|(x, y)| st.store.get(*x, *y, 10).is_some_and(|s| id(s) == gold)).expect("one left");
        space::put(&st.store, 7, 65, 9, st_oak());
        st.soc.hewn = vec![([x, y, 10], gold, AIR), ([7, 65, 9], gold, AIR)];
        st.show_hewn();
        assert_eq!((st.store.get(x, y, 10), st.store.get(7, 65, 9)), (Some(AIR), Some(st_oak())));
    }
    /// Somebody who was sent for gold in a bank of stone, with ten hours to do it in.
    fn sent(gold: &[[i32; 3]]) -> (Stage, Id) {
        use super::super::findings::tests::{bank, Bank};
        use super::super::mind::{Errand, Goal};
        let mut st = Stage::new(world(5), bank(Bank::Nook));
        st.soc.pace = 0.0;
        for p in gold {
            space::put(&st.store, p[0], p[1], p[2], crate::world::block::ORE_GOLD);
        }
        st.store.col(0, 0).expect("ground").write().rebuild_top();
        let clock = st.soc.clock;
        let who = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&clock) && p.role != Role::Stock && p.plight.is_none() && p.follows == 0 && st.soc.trek_of(*i).is_none() }).expect("somebody");
        let ti = st.soc.p(who).town;
        st.soc.towns[ti as usize].finds = vec![Find { id: 77, cell: (0, 0), at: gold[0], what: "gold".into(), worth: 1.0, sort: Sort::Gems, item: crate::world::block::ORE_GOLD, left: 9.0, ..Default::default() }];
        let to = [gold[0][0] as f32 + 0.5, 64.0, 3.5];
        st.soc.treks.push(Trek { id: 9001, lead: who, who: vec![who], home: ti, aim: Aim::Fetch(77), leg: Leg::Look, since: clock.t, began: clock.t, until: clock.t + 600.0, from: to, to, food: 3.0, path: vec![], way: vec![], goal: (0, 0), back: false, nights: 0, finds: vec![], worth: 0.0, x: vec![], load: vec![], notes: vec![], by_hand: 0.0, marks: vec![], strong: 0, purse: 0.0, had: vec![] });
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Explore, lot: None, spot: u16::MAX, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 600.0, from: to, to, why: "as much of it as can be carried".into(), task: 0, haste: false });
        let mut l = Live::new(who, Vec3::from(to), 0.0, 1.7, 9);
        l.plan.push_back(Step::Stay(Stay::Field));
        l.arrived = true;
        st.live.push(Some(Box::new(l)));
        st.at.insert(who, 0);
        (st, who)
    }
    /// How long they were at it before they had enough. (And what they had then)
    fn until_enough(st: &mut Stage, who: Id, most: i32) -> (Option<f32>, f32) {
        for i in 0..20 * most {
            st.time += 0.05;
            st.sit_in(0.05);
            let t = st.soc.trek_of(who).expect("still out there");
            if t.until <= st.soc.clock.t {
                return (Some(i as f32 / 20.0), t.load.iter().map(|l| l.1).sum());
            }
        }
        (None, st.soc.trek_of(who).map_or(0.0, |t| t.load.iter().map(|l| l.1).sum()))
    }

    /// In sight nobody carries more than out of sight, and nobody stands about once they have it.
    #[test]
    fn as_much_as_can_be_carried_and_then_home() {
        let gold: Vec<[i32; 3]> = (0..12).map(|i| [1 + i % 4, 65 + i / 4, 10]).collect();
        let (mut st, who) = sent(&gold);
        let (secs, load) = until_enough(&mut st, who, 700);
        let left = gold.iter().filter(|p| st.store.get(p[0], p[1], p[2]).is_some_and(|s| s != AIR)).count();
        eprintln!("{load} units and {left} of twelve blocks left after {secs:?} s");
        assert!(secs.is_some(), "still there, with {load} units");
        assert_eq!((load, left), (EACH, 5), "what they carry, and what they left where it was");
    }

    fn st_oak() -> State {
        st(OAK, 3)
    }

    /// A tree comes down, and something is put back.
    #[test]
    fn whoever_lives_by_a_wood_plants_what_they_cut() {
        use super::super::findings::tests::{bank, Bank};
        use super::super::mind::{Errand, Goal};
        let mut st = Stage::new(world(5), bank(Bank::Shows));
        st.soc.pace = 0.0;
        crate::world::flora::grow(crate::world::flora::Tree::Oak, 7, false, &mut |x, y, z, s| {
            if st.store.get(4 + x, 64 + y, -6 + z) == Some(AIR) && y >= 0 {
                space::put(&st.store, 4 + x, 64 + y, -6 + z, s);
            }
        });
        let wood = |st: &Stage| (-20..28).flat_map(|x| (-20..9).flat_map(move |z| (64..90).map(move |y| (x, y, z)))).filter(|p| st.store.get(p.0, p.1, p.2).is_some_and(|s| trunk(s) || leaf(s))).count();
        assert!(wood(&st) > 20);
        let clock = st.soc.clock;
        let who = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&clock) && p.role != Role::Stock && p.plight.is_none() && p.follows == 0 && st.soc.trek_of(*i).is_none() }).expect("somebody");
        st.soc.p_mut(who).role = Role::Woodcutter;
        let ti = st.soc.p(who).town as usize;
        st.soc.towns[ti].finds = vec![Find { id: 78, cell: (0, -1), at: [4, 65, -6], what: "timber".into(), worth: 0.5, sort: Sort::Timber, item: crate::world::block::OAK_LOG, left: 60.0, ..Default::default() }];
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Work, lot: None, spot: u16::MAX, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 900.0, from: [7.0, 64.0, 2.0], to: [7.0, 64.0, 2.0], why: "it is there".into(), task: 0, haste: false });
        let mut l = Live::new(who, Vec3::new(7.0, 64.0, 2.0), 0.0, 1.7, 9);
        l.plan.push_back(Step::Stay(Stay::Field));
        st.live.push(Some(Box::new(l)));
        st.at.insert(who, 0);
        for _ in 0..20 * 110 {
            st.time += 0.05;
            st.sit_in(0.05);
        }
        assert_eq!(wood(&st), 0, "some of it is there yet");
        assert_eq!(st.store.get(4, 64, -6).map(id), Some(SAPLING));
        assert!(st.sown.contains_key(&(4, 64, -6)));
        assert_eq!(st.soc.towns[ti].finds[0].left, 0.0);
    }
}
