//! Interiors: stairs, partitions, doors, furniture.
//!
//! A room is furnished from its recipe in `civ/arch.rs`. A token names a thing, or what it is for:
//! then the room takes something of that sort that its people would have, at their class, and that
//! is not in it yet. So no two bakeries are alike, and nobody has anything above their purse.

pub mod grand;

use super::arch;
use super::canvas::*;
use super::shell::Shell;
use super::style::*;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::props::{self, p, Use};
use std::collections::BinaryHeap;

const OUT: u8 = 0;
const FREE: u8 = 1;
const TAKEN: u8 = 2;
/// Walked through; nothing may be put here.
const LANE: u8 = 3;

/// What nobody minds having two of, where there is the room.
const MORE: [&str; 27] = [
    "easy", "couch", "side", "books", "plant", "stand", "wall", "walllamp", "curio", "chest", "rug", "bench", "shelf", "wallshelf", "holywall", "kitchenwall", "goods", "stores", "supplies", "cask", "screen", "hang", "cluster", "bookstand",
    "craft", "cupboard", "low",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
}
impl Rect {
    fn w(&self) -> i32 {
        self.x1 - self.x0 + 1
    }
    fn d(&self) -> i32 {
        self.z1 - self.z0 + 1
    }
    fn area(&self) -> i32 {
        self.w().max(0) * self.d().max(0)
    }
    fn has(&self, x: i32, z: i32) -> bool {
        x >= self.x0 && x <= self.x1 && z >= self.z0 && z <= self.z1
    }
    fn hits(&self, o: &Rect) -> bool {
        self.x0 <= o.x1 && o.x0 <= self.x1 && self.z0 <= o.z1 && o.z0 <= self.z1
    }
    fn mid(&self) -> (f32, f32) {
        ((self.x0 + self.x1 + 1) as f32 * 0.5, (self.z0 + self.z1 + 1) as f32 * 0.5)
    }
}

/// Working state for one storey.
struct Floor<'a> {
    c: &'a mut Canvas,
    st: &'a Style,
    occ: Vec<u8>,
    /// feet level and the ceiling block
    y: i32,
    top: i32,
    unit: u16,
    tops: Vec<Top>,
    hung: Vec<(i32, i32, usize)>,
    /// what this room has already
    used: Vec<u16>,
    /// one dye for all its cloth, where somebody could afford to match things
    dye: u32,
    /// every room before anything stood in it: what was kept clear, and what was free
    bare: Vec<(&'static str, Rect, Vec<u8>)>,
    /// whatever else has to go, a bed stays if it can
    abed: bool,
    /// what to brick a window up with, if there is no other wall for a stove (`Shell::mend`)
    mend: Option<Id>,
}

/// A flat top that small things can stand on.
struct Top {
    /// the middle of it
    at: [f32; 3],
    half: [f32; 2],
    /// which way it looks into the room, if it stands against a wall
    face: Option<f32>,
    /// before every seat: a place on it, and which side that is
    seats: Vec<(f32, f32, usize)>,
}

/// Fit out the whole building.
pub fn furnish(c: &mut Canvas, sh: &Shell, ground: &str, upper: &str, r: &mut Rng) {
    fit_out(c, sh, ground, upper, false, false, r);
}
/// The same for a house that people live in: whatever has become of its plan on the plot there was, there is a bed in it. (A house that
/// has one anyway comes out as it always did: things are known by their place in the list, in saved worlds too.)
pub fn furnish_home(c: &mut Canvas, sh: &Shell, ground: &str, upper: &str, r: &mut Rng) {
    let was = (c.clone(), r.clone());
    fit_out(c, sh, ground, upper, false, sh.mend.is_some(), r);
    if beds(c) == 0 {
        (*c, *r) = was;
        fit_out(c, sh, ground, upper, true, sh.mend.is_some(), r);
    }
}
/// Beds there are, in the whole building.
fn beds(c: &Canvas) -> usize {
    c.props.iter().filter(|p| matches!(p.def().what, Use::Sleep(_)) && props::sleeps(p.kind) > 0).count()
}
fn fit_out(c: &mut Canvas, sh: &Shell, ground: &str, upper: &str, abed: bool, full: bool, r: &mut Rng) {
    let n = sh.storeys();
    let ways = wells(sh);
    // the last storey there is for a bed: not the top of a turret, if somebody has put one on the house since
    let roomy = |f: i32| (0..c.d).flat_map(|z| (0..c.w).map(move |x| (x, z))).filter(|(x, z)| sh.mask(f, *x, *z) && !sh.boundary(f, *x, *z)).count() >= 14;
    let last = if sh.mend.is_some() { (0..n).rev().find(|f| roomy(*f)).unwrap_or(0) } else { n - 1 };
    for f in 0..n {
        let plan = if f == 0 || upper.is_empty() { ground } else { upper };
        let (y, top) = (sh.ys[f as usize] + 1, sh.ys[f as usize + 1]);
        let mut occ = vec![OUT; (c.w * c.d) as usize];
        for z in 0..c.d {
            for x in 0..c.w {
                if sh.mask(f, x, z) && !sh.boundary(f, x, z) {
                    occ[(z * c.w + x) as usize] = FREE;
                }
            }
        }
        let mut fl = Floor { c, st: &sh.st, occ, y, top, unit: f as u16, tops: vec![], hung: vec![], used: vec![], dye: 0, bare: vec![], abed, mend: sh.mend };
        if f == 0 {
            for (x, z, d) in &sh.doors {
                fl.keep_door(*x, *z, *d);
            }
        } else {
            // balcony doors
            for z in 1..fl.c.d - 1 {
                for x in 1..fl.c.w - 1 {
                    if sh.boundary(f, x, z) && fast()[id(fl.c.get(x, y, z)) as usize].kind == Kind::Door {
                        let d = (meta(fl.c.get(x, y, z)) & 3) as usize;
                        fl.keep_door(x, z, d);
                    }
                }
            }
        }
        let here: Vec<Well> = ways.iter().filter(|w| w.from <= f && f <= w.to).copied().collect();
        for w in &here {
            fl.stairs(w, f, sh);
        }
        let shafts: Vec<Rect> = here.iter().map(|w| w.rect).collect();
        // a bedsit tower has the same plan on every floor; vary only the contents
        let mut q = r.fork(&format!("storey {f}"));
        // a tower raised over a one-storey plan is bare inside
        if f == 0 || !upper.is_empty() {
            fl.lay_out(sh, f, plan, &shafts, &mut q);
        }
        fl.reach(sh, f, &here);
        // (a new house is as full as it looks: whoever could live there has somewhere to lie, upstairs or, if there is no upstairs, wherever there is)
        if full && (f > 0 || last == 0) {
            let floor = fl.occ.iter().filter(|o| **o != OUT).count();
            fl.more_beds((floor / 24).clamp(1, 14), &mut r.fork(&format!("sleepers {f}")));
            fl.reach(sh, f, &here);
        }
        // (on the top floor, which is the last chance there is; and what has to be got at may have cost the bed again)
        for go in 0..4 {
            if !abed || f != last || beds(fl.c) > 0 {
                break;
            }
            fl.somewhere_to_sleep(&mut r.fork(&format!("bed {go}")));
            fl.reach(sh, f, &here);
        }
    }
}

/// Furnish one room of a structure that was drawn by hand. Anything open to walk in
/// between the corners counts as floor.
#[allow(clippy::too_many_arguments)]
pub fn fit(c: &mut Canvas, st: &Style, kind: &str, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, top: i32, r: &mut Rng) {
    let mut occ = vec![OUT; (c.w * c.d) as usize];
    for z in z0..=z1 {
        for x in x0..=x1 {
            let open = |s: State| s == AIR || s == KEEP || fast()[id(s) as usize].kind == Kind::Plant;
            let floor = c.get(x, y - 1, z);
            if c.inside(x, y, z) && open(c.get(x, y, z)) && open(c.get(x, y + 1, z)) && (floor == KEEP || full_opaque(floor)) {
                occ[(z * c.w + x) as usize] = FREE;
            }
        }
    }
    let mut f = Floor { c, st, occ, y, top, unit: 0, tops: vec![], hung: vec![], used: vec![], dye: 0, bare: vec![], abed: false, mend: None };
    // the feet of ladders and the insides of doorways stay clear
    let mut ways = vec![];
    for z in z0..=z1 {
        for x in x0..=x1 {
            let by = |k: Kind| DIR.iter().any(|(a, b)| f.c.inside(x + a, y, z + b) && fast()[id(f.c.get(x + a, y, z + b)) as usize].kind == k && f.c.get(x + a, y, z + b) != KEEP);
            if f.at(x, z) == FREE && (by(Kind::Ladder) || by(Kind::Door)) {
                f.set(x, z, LANE);
                ways.push((x, z));
            }
        }
    }
    f.room(room_name(kind), Rect { x0, z0, x1, z1 }, r);
    if let Some(w) = ways.first() {
        f.open_up(vec![*w]);
    }
}

/// A way up: a flight of stairs with a lane beside it, or a ladder where there is no
/// room for one.
#[derive(Clone, Copy)]
struct Well {
    rect: Rect,
    /// flight runs along z when true
    along_z: bool,
    /// lane A is on the low side
    low: bool,
    steps: i32,
    /// first and last storeys it serves
    from: i32,
    to: i32,
    /// the ladder's cell and the side it hangs on
    ladder: Option<(i32, i32, usize)>,
}

/// Every storey gets a way to the next. One stair climbs as far as it can; where the
/// building narrows, another takes over, or a ladder.
fn wells(sh: &Shell) -> Vec<Well> {
    let n = sh.storeys();
    let anywhere = |_: i32, _: i32| true;
    let mut v: Vec<Well> = vec![];
    let mut f = 0;
    while f < n - 1 {
        let w = (f + 1..n).rev().find_map(|to| stairwell(sh, f, to, &v, &anywhere)).or_else(|| ladder(sh, f, &v, &anywhere));
        f = w.map_or(f + 1, |w| w.to);
        v.extend(w);
    }
    // a storey broken in two by a court or a gap needs a way up to each part
    for f in 1..n {
        for part in parts(sh, f) {
            if part.len() < 9 || v.iter().any(|w| w.from < f && f <= w.to && part.contains(&(w.rect.x1, w.rect.z1))) {
                continue;
            }
            let here = |x: i32, z: i32| part.contains(&(x, z));
            let w = stairwell(sh, f - 1, f, &v, &here).or_else(|| ladder(sh, f - 1, &v, &here));
            v.extend(w);
        }
    }
    v
}

/// The separate stretches of floor on one storey.
fn parts(sh: &Shell, f: i32) -> Vec<rustc_hash::FxHashSet<(i32, i32)>> {
    let inner = |x: i32, z: i32| sh.mask(f, x, z) && !sh.boundary(f, x, z);
    let mut seen = rustc_hash::FxHashSet::default();
    let mut out = vec![];
    for w in sh.wings.iter().filter(|w| w.from <= f && f < w.to) {
        for z in w.z0..=w.z1 {
            for x in w.x0..=w.x1 {
                if !inner(x, z) || !seen.insert((x, z)) {
                    continue;
                }
                let mut part = rustc_hash::FxHashSet::default();
                let mut open = vec![(x, z)];
                while let Some((x, z)) = open.pop() {
                    part.insert((x, z));
                    for (a, b) in DIR {
                        // wings joined by a shared wall are joined by a door in it
                        for k in 1..=2 {
                            let q = (x + a * k, z + b * k);
                            if inner(q.0, q.1) && (k == 1 || sh.mask(f, x + a, z + b)) && seen.insert(q) {
                                open.push(q);
                            }
                        }
                    }
                }
                out.push(part);
            }
        }
    }
    out
}

/// A cell with a wall behind it and a free one before it, on two storeys.
fn ladder(sh: &Shell, f: i32, taken: &[Well], here: &dyn Fn(i32, i32) -> bool) -> Option<Well> {
    let free = |x: i32, z: i32| here(x, z) && (f..=f + 1).all(|f| sh.mask(f, x, z) && !sh.boundary(f, x, z)) && !taken.iter().any(|w| w.rect.has(x, z));
    let mut best: Option<(i32, Well)> = None;
    for w in &sh.wings {
        for z in w.z0..=w.z1 {
            for x in w.x0..=w.x1 {
                if !free(x, z) {
                    continue;
                }
                for d in 0..4 {
                    let (dx, dz) = DIR[d];
                    if !sh.boundary(f, x + dx, z + dz) || !sh.boundary(f + 1, x + dx, z + dz) && sh.mask(f + 1, x + dx, z + dz) || !free(x - dx, z - dz) {
                        continue;
                    }
                    let near = sh.doors.iter().map(|q| (q.0 - x).abs() + (q.1 - z).abs()).min().unwrap_or(9);
                    let corner = (0..4).filter(|k| sh.boundary(f, x + DIR[*k].0, z + DIR[*k].1)).count() as i32;
                    let score = corner * 10 + near.min(8);
                    if best.as_ref().is_none_or(|b| score > b.0) {
                        let (x1, z1) = (x - dx, z - dz);
                        let rect = Rect { x0: x.min(x1), z0: z.min(z1), x1: x.max(x1), z1: z.max(z1) };
                        best = Some((score, Well { rect, along_z: dz != 0, low: true, steps: 0, from: f, to: f + 1, ladder: Some((x, z, d)) }));
                    }
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// Find a place where one stair can climb from storey `lo` to storey `hi`.
fn stairwell(sh: &Shell, lo: i32, hi: i32, taken: &[Well], here: &dyn Fn(i32, i32) -> bool) -> Option<Well> {
    let steps = (lo..hi).map(|f| sh.ys[f as usize + 1] - sh.ys[f as usize]).max().unwrap_or(4);
    let inside = |x: i32, z: i32| here(x, z) && (lo..=hi).all(|f| sh.mask(f, x, z) && !sh.boundary(f, x, z));
    let (mut x0, mut z0, mut x1, mut z1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for w in &sh.wings {
        for z in w.z0..=w.z1 {
            for x in w.x0..=w.x1 {
                if inside(x, z) {
                    (x0, z0, x1, z1) = (x0.min(x), z0.min(z), x1.max(x), z1.max(z));
                }
            }
        }
    }
    if x0 > x1 {
        return None;
    }
    let door = sh.doors.first().copied().unwrap_or((x0, z0, 0));
    let mut best: Option<(i32, Well)> = None;
    // the biggest wing keeps its walls when the others are fitted round it
    let main = sh.wings.iter().filter(|w| w.from <= lo && w.to > hi).max_by_key(|w| w.size().0 * w.size().1);
    for along_z in [true, false] {
        let (lx, lz) = if along_z { (2, steps + 2) } else { (steps + 2, 2) };
        for z in z0..=z1 - lz + 1 {
            for x in x0..=x1 - lx + 1 {
                let rect = Rect { x0: x, z0: z, x1: x + lx - 1, z1: z + lz - 1 };
                if !(rect.z0..=rect.z1).all(|b| (rect.x0..=rect.x1).all(|a| inside(a, b))) || taken.iter().any(|w| w.rect.hits(&rect)) {
                    continue;
                }
                // nobody should open the front door onto the side of a staircase
                if lo == 0 && sh.doors.iter().any(|(x, z, d)| (1..=2).any(|k| rect.has(x - DIR[*d].0 * k, z - DIR[*d].1 * k))) {
                    continue;
                }
                for low in [true, false] {
                    // hug a wall on the flight's side, stay away from the front door
                    let wall = if along_z { if low { x == x0 } else { x + 1 == x1 } } else if low { z == z0 } else { z + 1 == z1 };
                    let far = (x - door.0).abs() + (z - door.1).abs();
                    let near_door = lo == 0 && far < 4;
                    let corner = (x == x0 || x + lx - 1 == x1) as i32 + (z == z0 || z + lz - 1 == z1) as i32;
                    let home = main.is_some_and(|w| rect.x0 > w.x0 && rect.x1 < w.x1 && rect.z0 > w.z0 && rect.z1 < w.z1);
                    let score = wall as i32 * 40 + corner * 12 + far.min(14) - near_door as i32 * 60 + home as i32 * 200;
                    if best.as_ref().is_none_or(|b| score > b.0) {
                        best = Some((score, Well { rect, along_z, low, steps, from: lo, to: hi, ladder: None }));
                    }
                }
            }
        }
    }
    best.map(|b| b.1)
}

impl Floor<'_> {
    #[inline]
    fn i(&self, x: i32, z: i32) -> Option<usize> {
        (x >= 0 && z >= 0 && x < self.c.w && z < self.c.d).then_some((z * self.c.w + x) as usize)
    }
    fn at(&self, x: i32, z: i32) -> u8 {
        self.i(x, z).map_or(OUT, |i| self.occ[i])
    }
    fn set(&mut self, x: i32, z: i32, v: u8) {
        if let Some(i) = self.i(x, z) {
            if self.occ[i] != OUT {
                self.occ[i] = v;
            }
        }
    }
    fn keep_door(&mut self, x: i32, z: i32, d: usize) {
        let (dx, dz) = DIR[d];
        for k in 1..=2 {
            self.set(x - dx * k, z - dz * k, LANE);
        }
    }

    fn stairs(&mut self, w: &Well, f: i32, sh: &Shell) {
        let st = self.st.clone();
        let q = w.rect;
        if let Some((x, z, d)) = w.ladder {
            self.set(x - DIR[d].0, z - DIR[d].1, LANE);
            for y in self.y..self.top {
                self.c.put(x - DIR[d].0, y, z - DIR[d].1, AIR);
            }
            self.set(x, z, TAKEN);
            if f == w.from {
                // through the floor and one rung beyond, to step off
                for y in self.y..=self.top + 1 {
                    self.c.put(x, y, z, st_of(LADDER, d as u16));
                }
            }
            return;
        }
        let cell = |i: i32, lane: i32| -> (i32, i32) {
            let l = if w.low { lane } else { 1 - lane };
            if w.along_z { (q.x0 + l, q.z0 + i) } else { (q.x0 + i, q.z0 + l) }
        };
        let len = w.steps + 2;
        for i in 0..len {
            for l in 0..2 {
                let (x, z) = cell(i, l);
                self.set(x, z, LANE);
                for y in self.y..self.top {
                    self.c.put(x, y, z, AIR);
                }
            }
        }
        if f < w.to {
            let rise = sh.ys[f as usize + 1] - sh.ys[f as usize];
            let up = if w.along_z { S } else { E };
            for i in 0..rise {
                let (x, z) = cell(i + 1 + (w.steps - rise), 0);
                let y = self.y + i;
                self.c.put(x, y, z, st_of(st.stair, shape::STAIR + up as u16));
                self.set(x, z, TAKEN);
                if f == w.from {
                    for k in self.y..y {
                        self.c.put(x, k, z, st.inner);
                    }
                }
                // headroom through the floor above
                for k in y + 1..=(y + 3).max(self.top) {
                    if k <= self.top {
                        self.c.put(x, k, z, AIR);
                    }
                }
            }
        }
        if f > w.from {
            // a balustrade beside the opening
            let side = if w.along_z { if w.low { W } else { E } } else if w.low { N } else { S };
            for i in 1..len - 1 {
                let (x, z) = cell(i, 1);
                if self.c.get(x, self.y, z) == AIR {
                    self.c.put(x, self.y, z, st_of(st.trim_solid(), shape::PLATE + side as u16));
                }
            }
        }
    }

    // ------------------------------------------------------------ rooms

    fn lay_out(&mut self, sh: &Shell, f: i32, plan: &str, well: &[Rect], r: &mut Rng) {
        let regions = self.regions(sh, f);
        let Some((kind, rest)) = plan.split_once(':') else { return };
        match kind {
            "one" => {
                let kind = room_name(rest);
                for (i, q) in regions.iter().enumerate() {
                    self.room(if i == 0 { kind } else { "store" }, *q, r);
                }
            }
            "hall" => {
                let (a, b) = rest.split_once(';').unwrap_or(("hall", rest));
                // (several sorts of room along one corridor: one after the other, and then from the beginning)
                let (a, b): (_, Vec<&'static str>) = (room_name(a), b.split('+').map(room_name).collect());
                for (i, q) in regions.iter().enumerate() {
                    if q.w().min(q.d()) < 6 {
                        self.room(if i == 0 && f == 0 { a } else { b[i % b.len()] }, *q, r);
                    } else {
                        self.corridor(*q, a, &b, i == 0 && f == 0, well, sh, r);
                    }
                }
            }
            _ => {
                let list: Vec<(&'static str, f32)> = rest
                    .split(',')
                    .filter_map(|t| {
                        let (n, w) = t.split_once('/')?;
                        Some((room_name(n), w.parse().ok()?))
                    })
                    .collect();
                self.divide_among(&regions, &list, well, sh, f, r);
            }
        }
    }

    /// Interior rectangles, one per wing, with a wall and a door between them.
    fn regions(&mut self, sh: &Shell, f: i32) -> Vec<Rect> {
        let mut v: Vec<Rect> = vec![];
        let mut ws: Vec<_> = sh.wings.iter().filter(|w| w.from <= f && f < w.to).copied().collect();
        ws.sort_by_key(|w| -(w.size().0 * w.size().1));
        for w in ws {
            let mut q = Rect { x0: w.x0 + 1, z0: w.z0 + 1, x1: w.x1 - 1, z1: w.z1 - 1 };
            if w.round || w.cut > 0 {
                // the largest rectangle that is wholly inside
                while q.w() > 2 && q.d() > 2 && !(self.at(q.x0, q.z0) != OUT && self.at(q.x1, q.z0) != OUT && self.at(q.x0, q.z1) != OUT && self.at(q.x1, q.z1) != OUT) {
                    q = Rect { x0: q.x0 + 1, z0: q.z0 + 1, x1: q.x1 - 1, z1: q.z1 - 1 };
                }
            }
            let mut ok = true;
            for o in v.clone() {
                if !q.hits(&Rect { x0: o.x0 - 1, z0: o.z0 - 1, x1: o.x1 + 1, z1: o.z1 + 1 }) {
                    continue;
                }
                // keep the biggest piece left outside the other room
                let cand = [
                    Rect { z0: o.z1 + 2, ..q },
                    Rect { z1: o.z0 - 2, ..q },
                    Rect { x0: o.x1 + 2, ..q },
                    Rect { x1: o.x0 - 2, ..q },
                ];
                let best = cand.into_iter().max_by_key(|c| if c.w() < 1 || c.d() < 1 { 0 } else { c.area() }).unwrap_or(q);
                if best.w() < 3 || best.d() < 3 {
                    ok = false;
                    break;
                }
                self.join(&o, &best);
                q = best;
            }
            if ok && q.w() >= 2 && q.d() >= 2 {
                v.push(q);
            }
        }
        v
    }

    /// Wall off the opening between two neighbouring regions and hang a door in it.
    fn join(&mut self, a: &Rect, b: &Rect) {
        let mut line = vec![];
        let (dir, fixed) = if b.z0 == a.z1 + 2 { (N, a.z1 + 1) } else if b.z1 == a.z0 - 2 { (N, a.z0 - 1) } else if b.x0 == a.x1 + 2 { (E, a.x1 + 1) } else { (E, a.x0 - 1) };
        if dir == N {
            for x in b.x0..=b.x1 {
                line.push((x, fixed));
            }
        } else {
            for z in b.z0..=b.z1 {
                line.push((fixed, z));
            }
        }
        let open: Vec<_> = line.into_iter().filter(|(x, z)| self.at(*x, *z) != OUT).collect();
        self.partition(&open, dir, None);
    }

    /// Build a wall along `line` with one door. `dir` is the way the door faces.
    fn partition(&mut self, line: &[(i32, i32)], dir: usize, arch: Option<bool>) {
        if line.is_empty() {
            return;
        }
        let (dx, dz) = DIR[dir];
        let good = |s: &Self, x: i32, z: i32| s.at(x, z) == FREE && matches!(s.at(x + dx, z + dz), FREE | LANE) && matches!(s.at(x - dx, z - dz), FREE | LANE);
        let mid = line.len() as i32 / 2;
        let spot = (0..line.len() as i32)
            .filter(|i| good(self, line[*i as usize].0, line[*i as usize].1))
            .min_by_key(|i| ((i - mid).abs(), *i))
            .or_else(|| (0..line.len() as i32).find(|i| self.at(line[*i as usize].0, line[*i as usize].1) == LANE));
        for (i, (x, z)) in line.iter().enumerate() {
            if matches!(self.at(*x, *z), LANE | TAKEN) {
                continue; // never block a way already promised, nor wall up a stair
            }
            let is_door = spot == Some(i as i32);
            for y in self.y..self.top {
                self.c.put(*x, y, *z, self.st.inner);
            }
            if is_door {
                let d = if arch == Some(true) { AIR } else { self.st.door };
                self.c.put(*x, self.y, *z, if d == AIR { AIR } else { st_of(d, dir as u16) });
                self.c.put(*x, self.y + 1, *z, if d == AIR { AIR } else { st_of(d, dir as u16 | 8) });
                self.set(*x, *z, LANE);
                for k in [-1, 1] {
                    self.set(x + dx * k, z + dz * k, LANE);
                }
            } else {
                let i = self.i(*x, *z);
                if let Some(i) = i {
                    self.occ[i] = OUT;
                }
            }
        }
    }

    fn divide_among(&mut self, regions: &[Rect], list: &[(&'static str, f32)], well: &[Rect], sh: &Shell, f: i32, r: &mut Rng) {
        let total: i32 = regions.iter().map(|q| q.area()).sum();
        let sum: f32 = list.iter().map(|l| l.1).sum();
        let mut left = list.to_vec();
        for (i, q) in regions.iter().enumerate() {
            let mut share = q.area() as f32 / total.max(1) as f32 * sum;
            let mut take = vec![];
            let last = i + 1 == regions.len();
            while !left.is_empty() && (take.is_empty() || last || share > left[0].1 * 0.5) {
                share -= left[0].1;
                take.push(left.remove(0));
            }
            if take.is_empty() {
                take.push(("store", 1.0));
            }
            let mut leaves = vec![];
            self.split(*q, &take, well, sh, f, r, &mut leaves);
            for (k, q) in leaves {
                self.room(k, q, r);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn split(&mut self, q: Rect, list: &[(&'static str, f32)], well: &[Rect], sh: &Shell, f: i32, r: &mut Rng, out: &mut Vec<(&'static str, Rect)>) {
        if list.len() <= 1 {
            if let Some(l) = list.first() {
                out.push((l.0, q));
            }
            return;
        }
        // halve the list by weight; public rooms stay at the front of the house
        let sum: f32 = list.iter().map(|l| l.1).sum();
        let (mut acc, mut cut) = (0.0, 1);
        for (i, l) in list.iter().enumerate() {
            acc += l.1;
            if acc >= sum * 0.45 {
                cut = i + 1;
                break;
            }
        }
        let cut = cut.min(list.len() - 1);
        let share: f32 = list[..cut].iter().map(|l| l.1).sum::<f32>() / sum;
        // the first cut separates front from back when there is depth for it
        let along_z = if q.d() >= 9 && q.d() * 5 >= q.w() * 4 { true } else { q.d() > q.w() };
        let (len, base) = if along_z { (q.d(), q.z0) } else { (q.w(), q.x0) };
        if len < 7 {
            out.push((list[0].0, q));
            return;
        }
        let want = base + (len as f32 * share).round() as i32;
        let clash = |p: i32| -> i32 {
            let mut bad = 0;
            for w in well {
                let (a, b) = if along_z { (w.z0, w.z1) } else { (w.x0, w.x1) };
                let near = if along_z { w.x0 <= q.x1 && w.x1 >= q.x0 } else { w.z0 <= q.z1 && w.z1 >= q.z0 };
                if near && p >= a && p <= b {
                    bad += 100;
                }
            }
            // do not run a wall into a window
            let ends = if along_z { [(q.x0 - 1, p), (q.x1 + 1, p)] } else { [(p, q.z0 - 1), (p, q.z1 + 1)] };
            for (x, z) in ends {
                if sh.boundary(f, x, z) && !full_opaque(self.c.get(x, self.y + 1, z)) {
                    bad += 3;
                }
            }
            // nor across a doorway
            let cells = if along_z { (q.x0..=q.x1).map(|x| (x, p)).collect::<Vec<_>>() } else { (q.z0..=q.z1).map(|z| (p, z)).collect() };
            bad + cells.iter().filter(|(x, z)| self.at(*x, *z) == LANE).count() as i32 * 8
        };
        let p = (base + 3..=base + len - 4).min_by_key(|p| clash(*p) + (p - want).abs() * 2);
        let Some(p) = p.filter(|p| clash(*p) < 60) else {
            out.push((list[0].0, q));
            return;
        };
        let line: Vec<(i32, i32)> = if along_z { (q.x0..=q.x1).map(|x| (x, p)).collect() } else { (q.z0..=q.z1).map(|z| (p, z)).collect() };
        self.partition(&line, if along_z { N } else { E }, None);
        let (a, b) = if along_z { (Rect { z1: p - 1, ..q }, Rect { z0: p + 1, ..q }) } else { (Rect { x1: p - 1, ..q }, Rect { x0: p + 1, ..q }) };
        self.split(a, &list[..cut], well, sh, f, r, out);
        self.split(b, &list[cut..], well, sh, f, r, out);
    }

    #[allow(clippy::too_many_arguments)]
    fn corridor(&mut self, q: Rect, a: &'static str, of: &[&'static str], entry: bool, well: &[Rect], sh: &Shell, r: &mut Rng) {
        let along_x = q.w() >= q.d();
        let (short, long, l0) = if along_x { (q.d(), q.w(), q.x0) } else { (q.w(), q.d(), q.z0) };
        let b = of[0];
        let mut next = 0;
        let need = match b { "pod" | "monkcell" | "cells" => 3, "office" | "garret" => 4, "guestroom" => 5, "flat" => 6, "classroom" | "ward" | "lab" => 8, _ => 5 };
        let wide = if short >= 13 { 2 } else { 1 };
        // two-sided when both sides still make rooms
        let side = (short - wide - 2) / 2;
        let s0 = if along_x { q.z0 } else { q.x0 };
        let (c0, sides): (i32, Vec<(i32, i32)>) = if side >= 3 {
            let c0 = s0 + side + 1;
            (c0, vec![(s0, c0 - 2), (c0 + wide + 1, s0 + short - 1)])
        } else {
            (s0 + short - wide, vec![(s0, s0 + short - wide - 2)])
        };
        for l in l0..l0 + long {
            for k in 0..wide {
                let (x, z) = if along_x { (l, c0 + k) } else { (c0 + k, l) };
                self.set(x, z, LANE);
            }
        }
        let put = |l: i32, s: i32| if along_x { (l, s) } else { (s, l) };
        let door = sh.doors.iter().find(|d| d.2 == N && q.has(d.0, q.z0)).map(|d| (d.0, d.1));
        let mut rooms = vec![];
        for (k, (s1, s2)) in sides.iter().enumerate() {
            let wall = if k == 0 { s2 + 1 } else { s1 - 1 };
            let face = if along_x { if k == 0 { S } else { N } } else if k == 0 { E } else { W };
            // the lobby opens straight onto the corridor
            let hall: Option<(i32, i32)> = door.filter(|_| entry).and_then(|(dx, _)| {
                if along_x { (k == 0).then_some((dx - 2, dx + 2)) } else { Some((l0, l0 + 3)) }
            });
            let shaft = well.iter().find(|w| {
                let r = Rect { x0: put(l0, *s1).0.min(put(l0 + long - 1, *s2).0), z0: put(l0, *s1).1.min(put(l0 + long - 1, *s2).1), x1: put(l0, *s1).0.max(put(l0 + long - 1, *s2).0), z1: put(l0, *s1).1.max(put(l0 + long - 1, *s2).1) };
                w.hits(&r)
            });
            let blocked = |l: i32| hall.is_some_and(|h| l >= h.0 && l <= h.1) || shaft.is_some_and(|w| if along_x { l >= w.x0 && l <= w.x1 } else { l >= w.z0 && l <= w.z1 });
            // stretches between lobby and stairs become rows of rooms
            let mut l = l0;
            while l < l0 + long {
                if blocked(l) {
                    l += 1;
                    continue;
                }
                let start = l;
                while l < l0 + long && !blocked(l) {
                    l += 1;
                }
                let (mut u, end) = (start, l - 1);
                // a wall against whatever is next door
                if u > l0 {
                    self.solid_line(&(*s1..=*s2).map(|s| put(u, s)).collect::<Vec<_>>());
                    u += 1;
                }
                let end = if end < l0 + long - 1 {
                    self.solid_line(&(*s1..=*s2).map(|s| put(end, s)).collect::<Vec<_>>());
                    end - 1
                } else {
                    end
                };
                let len = end - u + 1;
                if len < 3 {
                    continue;
                }
                let n = ((len + 1) / (need + 1)).max(1);
                for i in 0..n {
                    let a0 = u + i * (len + 1) / n;
                    let a1 = u + (i + 1) * (len + 1) / n - 2;
                    if i + 1 < n {
                        self.solid_line(&(*s1..=*s2).map(|s| put(a1 + 1, s)).collect::<Vec<_>>());
                    }
                    let line: Vec<_> = (a0..=a1).map(|l| put(l, wall)).collect();
                    self.partition(&line, face, None);
                    let ((x0, z0), (x1, z1)) = (put(a0, *s1), put(a1, *s2));
                    rooms.push((of[next % of.len()], Rect { x0: x0.min(x1), z0: z0.min(z1), x1: x0.max(x1), z1: z0.max(z1) }));
                    next += 1;
                }
                // close the corners between door walls
                for l in start..=l - 1 {
                    let (x, z) = put(l, wall);
                    if self.at(x, z) == FREE {
                        self.solid_line(&[(x, z)]);
                    }
                }
            }
            if let Some(h) = hall {
                let ((x0, z0), (x1, z1)) = (put(h.0.max(l0), *s1), put(h.1.min(l0 + long - 1), *s2));
                rooms.push((a, Rect { x0: x0.min(x1), z0: z0.min(z1), x1: x0.max(x1), z1: z0.max(z1) }));
            }
        }
        // each door along the corridor is somebody's own address
        let storey = self.unit;
        for (i, (k, q)) in rooms.into_iter().enumerate() {
            self.unit = (storey + 1) * 64 + i as u16;
            self.room(k, q, r);
        }
        self.unit = storey;
        // light the corridor
        for l in (l0 + 2..l0 + long).step_by(6) {
            let (x, z) = put(l, c0);
            if self.c.get(x, self.top - 1, z) == AIR {
                self.c.put(x, self.top - 1, z, self.st.lamp_in);
            }
        }
    }

    fn solid_line(&mut self, line: &[(i32, i32)]) {
        for (x, z) in line {
            if matches!(self.at(*x, *z), FREE) {
                for y in self.y..self.top {
                    self.c.put(*x, y, *z, self.st.inner);
                }
                if let Some(i) = self.i(*x, *z) {
                    self.occ[i] = OUT;
                }
            }
        }
    }

    // ------------------------------------------------------------ furniture

    fn room(&mut self, kind: &'static str, q: Rect, r: &mut Rng) {
        self.c.rooms.push(Room { kind, x0: q.x0, z0: q.z0, x1: q.x1, z1: q.z1, y: self.y, unit: self.unit });
        let st = self.st.clone();
        // wet rooms are tiled, workrooms are paved
        let floor = match kind {
            "bath" | "toilets" | "scullery" | "kitchen" | "surgery" | "bathhall" | "changing" | "butcher" | "coldroom" | "dairy" | "fishery" | "ward" => Some(st.wet),
            "smithy" | "foundry" | "boiler" | "kilnroom" | "sawmill" | "masonry" | "factory" | "warehouse" | "garage" | "enginebay" | "glassworks" | "fitters" | "assembly" | "partstore" | "scrapyard" | "partsorting" => Some(match st.culture { METRO | KURO => CONCRETE, OSSU => SANDSTONE_BRICK, _ => COBBLE }),
            "barn" | "stable" | "coop" | "granary" => Some(COARSE_DIRT),
            "bathhouse" => Some(st.wet),
            _ => None,
        };
        if let Some(m) = floor {
            for z in q.z0..=q.z1 {
                for x in q.x0..=q.x1 {
                    if self.at(x, z) != OUT && full_opaque(self.c.get(x, self.y - 1, z)) {
                        self.c.put(x, self.y - 1, z, m);
                    }
                }
            }
        }
        self.bare.push((kind, q, (q.z0..=q.z1).flat_map(|z| (q.x0..=q.x1).map(move |x| (x, z))).map(|(x, z)| self.at(x, z)).collect()));
        if self.mend.is_some() {
            self.for_everybody(kind, q, r);
        }
        self.fill(kind, q, &[], r);
    }
    /// In a new house (`guild`) there are as many beds as there is room for, before anybody thinks of a wardrobe: of each of these the first that
    /// goes in.
    fn for_everybody(&mut self, kind: &str, q: Rect, r: &mut Rng) {
        const TWO: &[&str] = &["w:=double", "w:=bed", "k:=bed"];
        const ONE: &[&str] = &["w:=bed", "k:=bed"];
        const OVER: &[&str] = &["w:=bunk", "w:=bed", "k:=bed"];
        let want: &[&[&str]] = match (kind, q.area()) {
            ("flat", 42..) => &[TWO, OVER],
            ("flat" | "studio", 20..) => &[TWO],
            ("flat" | "pod" | "garret", _) => &[ONE],
            ("bedroom", 24..) => &[TWO, ONE],
            ("bedroom", 12..) => &[TWO],
            ("bedroom", _) => &[ONE],
            ("nursery", 12..) => &[OVER],
            _ => return,
        };
        let st = self.st.clone();
        self.used.clear();
        self.dye = r.next_u64() as u32;
        for one in want {
            let n = beds(self.c);
            for it in one.iter().map(|t| parse(t)).filter(|it| it.meant_for(&st)) {
                self.put(&it, q, r);
                if beds(self.c) > n { break }
            }
        }
    }

    /// So many people are to sleep on this storey, or as many as there is a free wall for.
    fn more_beds(&mut self, want: usize, r: &mut Rng) {
        const WHERE: [&str; 8] = ["nursery", "garret", "bedroom", "flat", "studio", "study", "living", "dining"];
        let (lo, hi) = (self.y as f32 - 0.1, self.top as f32 + 0.9);
        let here = |s: &Self| s.c.props.iter().filter(|p| matches!(p.def().what, Use::Sleep(_)) && p.pos[1] > lo && p.pos[1] < hi).map(|p| props::sleeps(p.kind) as usize).sum::<usize>();
        let mut v: Vec<(&'static str, Rect)> = self.bare.iter().map(|b| (b.0, b.1)).filter(|b| WHERE.contains(&b.0) && b.1.area() >= 6).collect();
        v.sort_by_key(|(k, q)| (WHERE.iter().position(|w| w == k), -q.area()));
        let st = self.st.clone();
        for what in ["w:=bunk", "w:=bed", "k:=bed"] {
            let it = parse(what);
            for (kind, q) in &v {
                if here(self) >= want { return }
                // (a bunk is for those who are small, or poor)
                if what == "w:=bunk" && (st.tier > 2 && *kind != "nursery" || q.area() < 12) { continue }
                self.put(&it, *q, r);
            }
        }
    }

    /// Somebody lives here, and the plan has come out without anywhere to lie down. The room that suits best is emptied and furnished
    /// again, beginning with a bed.
    fn somewhere_to_sleep(&mut self, r: &mut Rng) {
        const BEST: [&str; 7] = ["bedroom", "garret", "living", "studio", "nursery", "study", "hall"];
        let mut v = self.bare.clone();
        v.sort_by_key(|(k, q, _)| (BEST.iter().position(|b| b == k).unwrap_or(BEST.len()), -q.area()));
        // (as whoever has room for it would put it; and then wherever it goes at all)
        for (tight, (kind, q, was)) in v.iter().map(|x| (false, x)).chain(v.iter().map(|x| (true, x))) {
            let (kind, q) = (*kind, *q);
            let kept = (self.c.props.clone(), self.occ.clone(), self.tops.len());
            // out with everything
            let (lo, hi) = (self.y as f32 - 0.1, self.top as f32 + 0.9);
            self.c.props.retain(|p| !(q.has(p.pos[0].floor() as i32, p.pos[2].floor() as i32) && p.pos[1] > lo && p.pos[1] < hi));
            for (i, o) in was.iter().copied().enumerate() {
                let (x, z) = (q.x0 + i as i32 % q.w(), q.z0 + i as i32 / q.w());
                let s = self.c.get(x, self.y, z);
                // (what has been built in stays)
                self.set(x, z, if o != OUT && s != AIR && s != KEEP && !matches!(fast()[id(s) as usize].kind, Kind::Plant | Kind::Flat) && !passable(s) { TAKEN } else { o });
            }
            let all = std::mem::take(&mut self.tops);
            self.tops = all.into_iter().filter(|t| !q.has(t.at[0].floor() as i32, t.at[2].floor() as i32)).collect();
            self.hung.retain(|h| !q.has(h.0, h.1));
            if tight && self.squeeze_in(q, r) {
                self.fill(kind, q, &[], r);
                return;
            }
            if !tight && self.fill(kind, q, &["w:=double@2", "w:=bed", "k:=bed", "c:=bed"], r) {
                return;
            }
            (self.c.props, self.occ) = (kept.0, kept.1);
        }
    }

    /// A bed on any two squares side by side that are not the way in, as long as one can stand beside it.
    fn squeeze_in(&mut self, q: Rect, r: &mut Rng) -> bool {
        let clear = |s: &Self, x: i32, z: i32| q.has(x, z) && matches!(s.at(x, z), FREE | LANE);
        let doorstep = |s: &Self, x: i32, z: i32| DIR.iter().any(|(a, b)| s.c.inside(x + a, s.y, z + b) && fast()[id(s.c.get(x + a, s.y, z + b)) as usize].kind == Kind::Door);
        let mut best: Option<(i32, i32, i32, usize)> = None;
        for z in q.z0..=q.z1 {
            for x in q.x0..=q.x1 {
                for d in [E, S] {
                    let (a, b) = (x + DIR[d].0, z + DIR[d].1);
                    if !clear(self, x, z) || !clear(self, a, b) || doorstep(self, x, z) || doorstep(self, a, b) {
                        continue;
                    }
                    let by = |x: i32, z: i32| DIR.iter().filter(|(i, k)| clear(self, x + i, z + k) && (x + i, z + k) != (a, b)).count();
                    if by(x, z) + by(a, b) == 0 {
                        continue;
                    }
                    let walls = [(x, z), (a, b)].iter().flat_map(|(x, z)| DIR.iter().map(move |(i, k)| (x + i, z + k))).filter(|(x, z)| self.at(*x, *z) == OUT).count() as i32;
                    let v = walls - 3 * [(x, z), (a, b)].iter().filter(|(x, z)| self.at(*x, *z) == LANE).count() as i32;
                    if best.is_none_or(|w| v > w.0) {
                        best = Some((v, x, z, d));
                    }
                }
            }
        }
        let Some((_, x, z, d)) = best else { return false };
        // (whatever there is that is no longer than that)
        let fits = |k: u16| { let s = props::DEFS[k as usize].size; s[0] <= 40.0 && s[2] <= 68.0 };
        let Some(What::Prop(k)) = self.pick(&[What::Any("bed")], r, &fits) else { return false };
        let (a, b) = (x + DIR[d].0, z + DIR[d].1);
        self.place(k, (x + a + 1) as f32 * 0.5, (z + b + 1) as f32 * 0.5, d as f32, r);
        self.set(x, z, TAKEN);
        self.set(a, b, TAKEN);
        true
    }

    /// Put in what belongs there; `first` is one thing or, failing that, the next, that has to be there. False, and nothing, if
    /// there is no room for any of them.
    fn fill(&mut self, kind: &'static str, q: Rect, first: &[&'static str], r: &mut Rng) -> bool {
        let st = self.st.clone();
        let start = self.tops.len();
        self.used.clear();
        self.dye = r.next_u64() as u32;
        if !first.is_empty() {
            let n = beds(self.c);
            for it in first.iter().map(|t| parse(t)).filter(|it| it.meant_for(&st)) {
                self.put(&it, q, r);
                if beds(self.c) > n {
                    break;
                }
            }
            if beds(self.c) == n {
                return false;
            }
        }
        for it in compiled(kind) {
            if it.meant_for(&st) && r.chance(it.chance) {
                self.put(it, q, r);
            }
        }
        // a big room has more in it than a small one, if there was money for it: another chair,
        // another picture, one more thing in the corner
        let more = ((q.area() as f32 * [0.0, 0.5, 0.8, 1.0, 1.15][st.tier.min(4) as usize] - 24.0) / 30.0).clamp(0.0, 3.0);
        for round in 0..more.ceil() as i32 {
            for it in compiled(kind) {
                if it.meant_for(&st) && matches!(it.goods.first(), Some(What::Any(t)) if MORE.contains(t)) && r.chance(0.6 * (more - round as f32).min(1.0)) {
                    self.put(&Item { n: 1, apart: false, ..it.clone() }, q, r);
                }
            }
        }
        // (and in a new house nobody leaves half a hall empty: what there is once for forty square metres there is twice for eighty)
        if self.mend.is_some() {
            let again = ((q.area() as f32 / if matches!(kind, "flat" | "bedroom" | "living" | "study" | "bath" | "office") { 60.0 } else { 46.0 }).round() as i32 - 1).clamp(0, 7);
            for _ in 0..again {
                for it in compiled(kind) {
                    if it.meant_for(&st) && matches!(it.place, b'w' | b'c' | b'r' | b'b' | b'h' | b'a') && r.chance(it.chance * 0.85) {
                        self.put(it, q, r);
                    }
                }
            }
        }
        self.dress_tops(start, kind, r);
        true
    }

    fn put(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        match it.place {
            b'!' => self.special(it.special, q, r),
            b'w' | b'k' => self.along_walls(it, q, r),
            b'c' => self.in_the_middle(it, q, r),
            b'f' => self.counter(it, q, r),
            b'a' => self.on_the_wall(it, q, r),
            b'h' => self.overhead(it, q, r),
            b'r' => self.rows(it, q, r),
            b'b' => self.booths(it, q, r),
            _ => {}
        }
    }

    /// What a token stands for in this room: the thing it names, or the first sort of thing it
    /// asks for that these people have. Never the same twice, as long as there is another.
    fn pick(&self, goods: &[What], r: &mut Rng, ok: &dyn Fn(u16) -> bool) -> Option<What> {
        let (c, t) = (self.st.culture, self.st.tier);
        goods.iter().find_map(|w| match w {
            What::Any(tag) => props::choose(tag, c, t, &self.used, r, ok).or_else(|| props::choose(tag, c, t, &[], r, ok)).map(What::Prop),
            What::Prop(k) if !ok(*k) => None,
            w => Some(*w),
        })
    }
    /// The number a copy of something is made from. Cloth matches, if anybody minded.
    fn make(&self, k: u16, r: &mut Rng) -> u32 {
        const CLOTH: [&str; 14] = ["seat", "deskseat", "floorseat", "easy", "couch", "booth", "bed", "double", "rug", "table", "low", "kneel", "screen", "dressing"];
        let own = r.next_u64() as u32;
        if self.st.tier >= 2 && props::DEFS[k as usize].tags.iter().any(|t| CLOTH.contains(t)) { self.dye } else { own }
    }
    /// Something to sit on that is the right height for a top this high.
    fn seat_for(&self, high: f32, tags: &[&str], r: &mut Rng) -> Option<u16> {
        let (c, t) = (self.st.culture, self.st.tier);
        let ok = |k: u16| (0.15..0.50).contains(&(high - props::rest_height(k, c, t)));
        tags.iter().find_map(|tag| props::choose(tag, c, t, &[], r, &ok))
    }

    /// Cells against a wall of the room, with the side the wall is on.
    fn slots(&self, q: Rect, r: &mut Rng, corners: bool) -> Vec<(i32, i32, usize)> {
        let mut v = vec![];
        for z in q.z0..=q.z1 {
            for x in q.x0..=q.x1 {
                if self.at(x, z) != FREE {
                    continue;
                }
                let walls: Vec<usize> = (0..4).filter(|d| self.at(x + DIR[*d].0, z + DIR[*d].1) == OUT).collect();
                if walls.is_empty() || (corners && walls.len() < 2) {
                    continue;
                }
                v.push((x, z, walls[r.below(walls.len())]));
            }
        }
        r.shuffle(&mut v);
        v
    }

    fn see_through(&self, x: i32, z: i32, dir: usize, up: i32) -> bool {
        let (dx, dz) = DIR[dir];
        let g = self.c.get(x + dx, self.y + up, z + dz);
        g == KEEP || !full_opaque(g)
    }

    fn along_walls(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let n = if it.n == 0 { (q.w() + q.d()).min(16) } else { it.n };
        for n in if it.apart { vec![1; n as usize] } else { vec![n] } {
            // so many of one kind; if what comes to hand is too big for the room, another
            let mut no: Vec<u16> = vec![];
            for _ in 0..5 {
                let Some(what) = self.pick(&it.goods, r, &|k| !no.contains(&k)) else { break };
                let mut done = 0;
                while done < n {
                    let mut slots = self.slots(q, r, it.place == b'k');
                    if slots.is_empty() && it.place == b'k' {
                        slots = self.slots(q, r, false);
                    }
                    if !slots.into_iter().any(|(x, z, d)| self.try_wall(what, it, x, z, d, q, r)) {
                        if let (What::Station(b), 0) = (what, done) { self.before_a_window(b, q, r); }
                        break;
                    }
                    done += 1;
                }
                let What::Prop(k) = what else { break };
                if done > 0 {
                    self.used.push(k);
                    break;
                }
                no.push(k);
            }
        }
    }
    /// There was no wall for it but one with a window in it. Then there was a window in it.
    fn before_a_window(&mut self, b: Id, q: Rect, r: &mut Rng) -> bool {
        let Some(m) = self.mend else { return false };
        for (x, z, d) in self.slots(q, r, false) {
            let (dx, dz) = DIR[d];
            if !matches!(self.at(x - dx, z - dz), FREE | LANE) {
                continue;
            }
            for y in self.y..self.top {
                let s = self.c.get(x + dx, y, z + dz);
                if s != KEEP && s != AIR && matches!(fast()[id(s) as usize].kind, Kind::Glass) || s == AIR {
                    self.c.put(x + dx, y, z + dz, m);
                }
            }
            self.station(b, x, z, (d + 2) % 4, 0);
            return true;
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn try_wall(&mut self, what: What, it: &Item, x: i32, z: i32, d: usize, q: Rect, r: &mut Rng) -> bool {
        let (dx, dz) = DIR[d];
        let along = if d % 2 == 0 { (1, 0) } else { (0, 1) };
        match what {
            What::Station(b) => {
                if self.at(x - dx, z - dz) != FREE && self.at(x - dx, z - dz) != LANE {
                    return false;
                }
                let tall = matches!(b, ST_FORGE | ST_OVEN | ST_KILN | ST_VAULT | ST_APOTHECARY | ST_STOVE | ST_LOOM | ST_BREWER);
                if tall && self.see_through(x, z, d, 1) {
                    return false;
                }
                self.station(b, x, z, (d + 2) % 4, 0);
                true
            }
            What::Prop(k) => {
                let def = &props::DEFS[k as usize];
                let cw = (((def.size[0] - 8.0) / 32.0).ceil() as i32).max(1);
                let cd = (((def.size[2] - 8.0) / 32.0).ceil() as i32).max(1);
                // (the head of a bed may stand a hand's breadth into a window: it always has)
                let sill = if matches!(def.what, Use::Sleep(_)) { 44.0 } else { 34.0 };
                let cell = |i: i32, j: i32| (x + along.0 * i - dx * j, z + along.1 * i - dz * j);
                for i in 0..cw {
                    for j in 0..cd {
                        let (a, b) = cell(i, j);
                        if self.at(a, b) != FREE || !q.has(a, b) {
                            return false;
                        }
                    }
                    // the piece must have wall behind all of it, and not block a window
                    let (a, b) = cell(i, 0);
                    if self.at(a + dx, b + dz) != OUT || (def.size[1] > sill && self.see_through(a, b, d, 1)) {
                        return false;
                    }
                }
                // it does not go through the ceiling
                if def.size[1] / 32.0 > (self.top - self.y) as f32 {
                    return false;
                }
                // somewhere to stand in front of it
                let front: Vec<_> = (0..cw).map(|i| cell(i, cd)).filter(|(a, b)| matches!(self.at(*a, *b), FREE | LANE)).collect();
                if def.solid && front.is_empty() {
                    return false;
                }
                for i in 0..cw {
                    for j in 0..cd {
                        let (a, b) = cell(i, j);
                        self.set(a, b, TAKEN);
                    }
                }
                let depth = def.size[2] / 64.0 + 0.14;
                let mid = (cw as f32) * 0.5;
                let px = x as f32 + if along.0 == 1 { mid } else if dx > 0 { 1.0 - depth } else { depth };
                let pz = z as f32 + if along.1 == 1 { mid } else if dz > 0 { 1.0 - depth } else { depth };
                let face = ((d + 2) % 4) as f32;
                self.place(k, px, pz, face, r);
                self.table_top(k, px, pz, d % 2 == 1, Some(face), vec![]);
                let sat = it.chairs && self.sit_at_wall(k, cell(cw / 2, cd), d, r);
                if !sat && matches!(def.what, Use::Sit(_) | Use::Sleep(_) | Use::Store(_) | Use::Cook(_) | Use::Wash(_) | Use::Read(_) | Use::Write | Use::Play(_) | Use::Music(_) | Use::Groom(_) | Use::Pray(_) | Use::Study(_)) {
                    if let Some((a, b)) = front.first() {
                        self.set(*a, *b, LANE);
                    }
                }
                true
            }
            What::Lamp | What::Any(_) => false,
        }
    }

    /// Draw a chair up to something against a wall, if one can still get round it.
    fn sit_at_wall(&mut self, k: u16, (x, z): (i32, i32), d: usize, r: &mut Rng) -> bool {
        let (c, t) = (self.st.culture, self.st.tier);
        let clear = |s: &Self, a: i32, b: i32| matches!(s.at(a, b), FREE | LANE);
        if self.at(x, z) != FREE || DIR.iter().filter(|(a, b)| clear(self, x + a, z + b)).count() < 2 {
            return false;
        }
        let high = props::top(k, c, t).map_or(0.74, |t| t.0);
        let Some(s) = self.seat_for(high, &["deskseat", "seat", "floorseat"], r) else { return false };
        let (dx, dz) = DIR[d];
        self.place(s, x as f32 + 0.5 + dx as f32 * 0.2, z as f32 + 0.5 + dz as f32 * 0.2, d as f32, r);
        self.set(x, z, TAKEN);
        for (a, b) in DIR {
            if self.at(x + a, z + b) == FREE {
                self.set(x + a, z + b, LANE);
            }
        }
        true
    }

    fn place(&mut self, k: u16, x: f32, z: f32, face: f32, r: &mut Rng) {
        let y = self.y as f32;
        let made = self.make(k, r);
        self.c.prop(k, x, y, z, face, self.st.culture, self.st.tier, made);
    }

    /// Remember surfaces that small things can stand on.
    fn table_top(&mut self, k: u16, x: f32, z: f32, turned: bool, face: Option<f32>, seats: Vec<(f32, f32, usize)>) {
        let Some((h, b)) = props::top(k, self.st.culture, self.st.tier) else { return };
        let h = if k == p::SCHOOL_DESK { 22.0 / 32.0 } else { h };
        // (its own middle, and which way round it stands)
        let (cx, cz, a, d) = ((b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5, (b[2] - b[0]) * 0.5 - 0.04, (b[3] - b[1]) * 0.5 - 0.04);
        let (cx, cz) = match face.unwrap_or(if turned { 1.0 } else { 0.0 }) as i32 & 3 { 0 => (cx, cz), 1 => (-cz, cx), 2 => (-cx, -cz), _ => (cz, -cx) };
        self.tops.push(Top { at: [x + cx, self.y as f32 + h, z + cz], half: if turned { [d, a] } else { [a, d] }, face, seats });
    }

    fn in_the_middle(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let n = it.n.max(1);
        for n in if it.apart { vec![1; n as usize] } else { vec![n] } {
            let mut no: Vec<u16> = vec![];
            for _ in 0..4 {
                let Some(what) = self.pick(&it.goods, r, &|k| !no.contains(&k)) else { break };
                let done = self.stand_free(what, it, n, q, r);
                let What::Prop(k) = what else { break };
                if done {
                    self.used.push(k);
                    break;
                }
                no.push(k);
            }
        }
    }

    /// So many of one thing, out on the floor, with room to walk round each. False if there was
    /// no place even for one.
    fn stand_free(&mut self, what: What, it: &Item, n: i32, q: Rect, r: &mut Rng) -> bool {
        let mut chair: Option<u16> = None;
        for done in 0..n {
            let (cw, cd, size) = match what {
                What::Prop(k) => {
                    let s = props::DEFS[k as usize].size;
                    (((s[0] - 8.0) / 32.0).ceil().max(1.0) as i32, ((s[2] - 8.0) / 32.0).ceil().max(1.0) as i32, s)
                }
                _ => (1, 1, [32.0; 3]),
            };
            let flat = size[1] < 2.0;
            let turn = (cw != cd) && q.d() > q.w();
            let (cw, cd) = if turn { (cd, cw) } else { (cw, cd) };
            let (mx, mz) = q.mid();
            let mut best: Option<(f32, i32, i32)> = None;
            for z in q.z0..=q.z1 - cd + 1 {
                for x in q.x0..=q.x1 - cw + 1 {
                    let clear = (0..cd).all(|b| (0..cw).all(|a| if flat { self.at(x + a, z + b) != OUT } else { self.at(x + a, z + b) == FREE }));
                    if !clear {
                        continue;
                    }
                    // room to walk round it on at least three sides
                    let mut ring = 0;
                    let mut open = 0;
                    for b in -1..=cd {
                        for a in -1..=cw {
                            if (0..cw).contains(&a) && (0..cd).contains(&b) {
                                continue;
                            }
                            ring += 1;
                            open += matches!(self.at(x + a, z + b), FREE | LANE) as i32;
                        }
                    }
                    if !flat && open * 10 < ring * 8 {
                        continue;
                    }
                    let d = ((x as f32 + cw as f32 * 0.5 - mx).abs() / q.w() as f32 + (z as f32 + cd as f32 * 0.5 - mz).abs() / q.d() as f32) + r.f32() * 0.5;
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, x, z));
                    }
                }
            }
            let Some((_, x, z)) = best else { return done > 0 };
            let (px, pz) = (x as f32 + cw as f32 * 0.5, z as f32 + cd as f32 * 0.5);
            match what {
                What::Station(b) => {
                    let dir = (0..4).find(|d| matches!(self.at(x + DIR[*d].0, z + DIR[*d].1), FREE | LANE)).unwrap_or(N);
                    self.station(b, x, z, dir, 0);
                    for (dx, dz) in DIR {
                        if self.at(x + dx, z + dz) == FREE {
                            self.set(x + dx, z + dz, LANE);
                        }
                    }
                }
                What::Prop(k) => {
                    self.place(k, px, pz, if turn { 1.0 } else { 0.0 }, r);
                    if flat {
                        continue;
                    }
                    for b in 0..cd {
                        for a in 0..cw {
                            self.set(x + a, z + b, TAKEN);
                        }
                    }
                    let mut seats = vec![];
                    let high = props::top(k, self.st.culture, self.st.tier).map_or(0.75, |t| t.0);
                    // where the edge of the top is, from the middle of it
                    let edge = props::top(k, self.st.culture, self.st.tier).map_or([0.4, 0.4], |(_, b)| if turn { [b[3], b[2]] } else { [b[2], b[3]] });
                    // chairs of one make, but for those who take what they can get
                    if self.st.tier >= 2 && chair.is_none() || self.st.tier == 1 {
                        chair = self.seat_for(high, if it.cushions { &["floorseat"] } else { &["seat", "floorseat"] }, r);
                    }
                    if it.chairs {
                        for d in 0..4usize {
                            let (dx, dz) = DIR[d];
                            // a chair for every metre of table edge
                            let run = if d % 2 == 0 { cw } else { cd };
                            for i in 0..run {
                                let (sx, sz) = match d { N => (x + i, z - 1), S => (x + i, z + cd), E => (x + cw, z + i), _ => (x - 1, z + i) };
                                if self.at(sx, sz) != FREE {
                                    continue;
                                }
                                // leave a way behind the sitter
                                if !matches!(self.at(sx + dx, sz + dz), FREE | LANE) && r.chance(0.6) {
                                    continue;
                                }
                                let kind = if self.st.tier == 0 { self.seat_for(high, &["seat", "floorseat"], r) } else { chair };
                                let Some(kind) = kind else { continue };
                                let pull = 0.10;
                                let (cx, cz) = (sx as f32 + 0.5, sz as f32 + 0.5);
                                self.place(kind, cx - dx as f32 * pull, cz - dz as f32 * pull, ((d + 2) % 4) as f32, r);
                                self.set(sx, sz, TAKEN);
                                // and a place laid before it, a hand's breadth in from the edge
                                seats.push(if dx != 0 { (px + dx as f32 * (edge[0] - 0.17), cz, d) } else { (cx, pz + dz as f32 * (edge[1] - 0.17), d) });
                            }
                        }
                    }
                    // the ring stays walkable
                    for b in -1..=cd {
                        for a in -1..=cw {
                            if self.at(x + a, z + b) == FREE {
                                self.set(x + a, z + b, LANE);
                            }
                        }
                    }
                    self.table_top(k, px, pz, turn, None, seats);
                }
                What::Lamp | What::Any(_) => {}
            }
        }
        true
    }

    /// Two benches face to face across a table, their ends to the wall: a booth in a diner, a
    /// settle by a tavern fire.
    fn booths(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let (c, t) = (self.st.culture, self.st.tier);
        let fit = |k: u16| { let s = props::DEFS[k as usize].size; (38.0..56.0).contains(&s[0]) && s[2] < 25.0 };
        let Some(What::Prop(bench)) = self.pick(&it.goods, r, &fit) else { return };
        let rest = props::rest_height(bench, c, t);
        let good = |k: u16| {
            let s = props::DEFS[k as usize].size;
            s[0] < 46.0 && s[2] < 36.0 && props::top(k, c, t).is_some_and(|(h, _)| (0.16..0.50).contains(&(h - rest)))
        };
        let Some(table) = props::choose("table", c, t, &[], r, &good) else { return };
        let mut done = 0;
        for d in { let mut v = [0usize, 1, 2, 3]; r.shuffle(&mut v); v } {
            let (dx, dz) = DIR[d];
            let along = if d % 2 == 0 { (1, 0) } else { (0, 1) };
            let run = if d % 2 == 0 { (q.x0, q.x1) } else { (q.z0, q.z1) };
            let wall = match d { 0 => q.z0, 1 => q.x1, 2 => q.z1, _ => q.x0 };
            // along the wall by `i`, out into the room by `j`
            let cell = |i: i32, j: i32| if d % 2 == 0 { (i, wall - dz * j) } else { (wall - dx * j, i) };
            let mut i = run.0;
            while i + 2 <= run.1 && done < it.n.max(1) {
                let clear = (0..3).all(|a| (0..2).all(|j| { let (x, z) = cell(i + a, j); self.at(x, z) == FREE }) && { let (x, z) = cell(i + a, 2); matches!(self.at(x, z), FREE | LANE) } && { let (x, z) = cell(i + a, -1); self.at(x, z) == OUT });
                if !clear {
                    i += 1;
                    continue;
                }
                // (the middle of a bench lies a hair nearer the room, where people come from)
                let point = |a: f32, j: f32| if d % 2 == 0 { (i as f32 + a, if dz < 0 { wall as f32 + j } else { wall as f32 + 1.0 - j }) } else { (if dx < 0 { wall as f32 + j } else { wall as f32 + 1.0 - j }, i as f32 + a) };
                let half = props::DEFS[bench as usize].size[2] / 64.0 + 0.03;
                let (on, back) = if along.0 == 1 { (1.0, 3.0) } else { (2.0, 0.0) };
                let (x, z) = point(half, 1.03);
                self.place(bench, x, z, on, r);
                let (x, z) = point(3.0 - half, 1.03);
                self.place(bench, x, z, back, r);
                let (x, z) = point(1.5, 1.0);
                // long side to the sitters
                let turned = d % 2 == 0;
                self.place(table, x, z, if turned { 1.0 } else { 0.0 }, r);
                let b = props::top(table, c, t).map_or([0.4, 0.4], |(_, b)| [b[2], b[3]]);
                let mut seats = vec![];
                for (side, dir) in if along.0 == 1 { [(-1.0, 3usize), (1.0, 1)] } else { [(-1.0, 0), (1.0, 2)] } {
                    for off in if b[0] > 0.45 { vec![-0.27, 0.27] } else { vec![0.0] } {
                        seats.push(if along.0 == 1 { (x + side * (b[1] - 0.15), z + off, dir) } else { (x + off, z + side * (b[1] - 0.15), dir) });
                    }
                }
                self.table_top(table, x, z, turned, None, seats);
                for a in 0..3 {
                    for j in 0..2 {
                        let (x, z) = cell(i + a, j);
                        self.set(x, z, TAKEN);
                    }
                    let (x, z) = cell(i + a, 2);
                    self.set(x, z, LANE);
                }
                done += 1;
                i += 3;
            }
        }
        if done > 0 {
            self.used.push(bench);
        }
    }

    /// A line between the public and whoever serves them, open at one end.
    fn counter(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let depth = q.d();
        if depth < 5 || q.w() < 3 {
            // too small for a counter: stand the first thing against a wall
            let one = Item { goods: vec![it.goods[0]], place: b'w', n: 1, apart: false, ..it.clone() };
            self.along_walls(&one, q, r);
            return;
        }
        // a third of the way from the back, clear of doors
        let want = q.z1 - (depth / 3).clamp(2, 4);
        let row = |s: &Self, z: i32| (q.x0..=q.x1).filter(|x| s.at(*x, z) == FREE).count() as i32;
        let Some(z) = (q.z0 + 2..=q.z1 - 2).max_by_key(|z| row(self, *z) * 3 - (z - want).abs() * 2) else { return };
        let span = q.w() - 1;
        let count = (it.goods.len() as i32).max(span.min(it.goods.len() as i32 + (span - it.goods.len() as i32).max(0) / 2)).min(span);
        let left = r.chance(0.5);
        let mut i = 0;
        for k in 0..q.w() {
            if i >= count {
                break;
            }
            let x = if left { q.x0 + k } else { q.x1 - k };
            if self.at(x, z) != FREE {
                continue;
            }
            // extra length is plain counter
            let what = it.goods.get(i as usize).copied().unwrap_or(What::Prop(p::COUNTER_S));
            let slim = |k: u16| props::DEFS[k as usize].size[0] <= 40.0;
            match self.pick(&[what, What::Prop(p::COUNTER_S)], r, &slim) {
                Some(What::Station(b)) => self.station(b, x, z, S, 0),
                Some(What::Prop(p)) => {
                    self.place(p, x as f32 + 0.5, z as f32 + 0.5, 0.0, r);
                    self.set(x, z, TAKEN);
                    self.table_top(p, x as f32 + 0.5, z as f32 + 0.5, false, Some(0.0), vec![]);
                    self.used.push(p);
                }
                _ => {}
            }
            for d in [-1, 1] {
                if self.at(x, z + d) == FREE {
                    self.set(x, z + d, LANE);
                }
            }
            i += 1;
        }
        for x in q.x0..=q.x1 {
            if self.at(x, z) == FREE {
                self.set(x, z, LANE);
            }
        }
    }

    fn on_the_wall(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let n = if it.n == 0 { (q.w() + q.d()) / 3 } else { it.n };
        for n in if it.apart { vec![1; n as usize] } else { vec![n] } {
            let Some(What::Prop(k)) = self.pick(&it.goods, r, &|_| true) else { return };
            if self.hang_up(k, it, n, q, r) {
                self.used.push(k);
            }
        }
    }
    fn hang_up(&mut self, k: u16, it: &Item, n: i32, q: Rect, r: &mut Rng) -> bool {
        let def = &props::DEFS[k as usize];
        let wide = ((def.size[0] - 4.0) / 32.0).ceil().max(1.0) as i32;
        let mut spots = vec![];
        for z in q.z0..=q.z1 {
            for x in q.x0..=q.x1 {
                if self.at(x, z) == OUT {
                    continue;
                }
                for d in 0..4usize {
                    let (dx, dz) = DIR[d];
                    if self.at(x + dx, z + dz) == OUT && (!it.back || d == S) {
                        spots.push((x, z, d));
                    }
                }
            }
        }
        r.shuffle(&mut spots);
        let clear = self.top - self.y;
        if def.size[1] / 32.0 > clear as f32 - 0.2 {
            return false;
        }
        for done in 0..n {
            let found = spots.iter().copied().find(|(x, z, d)| {
                let along = if d % 2 == 0 { (1, 0) } else { (0, 1) };
                (0..wide).all(|i| {
                    let (a, b) = (x + along.0 * i, z + along.1 * i);
                    let (dx, dz) = DIR[*d];
                    self.at(a, b) != OUT
                        && self.at(a + dx, b + dz) == OUT
                        && !self.see_through(a, b, *d, 1)
                        && !self.see_through(a, b, *d, 2.min(clear - 1))
                        && !self.hung.contains(&(a, b, *d))
                        && !self.c.props.iter().any(|p| {
                            let t = &props::DEFS[p.kind as usize];
                            t.size[1] > 44.0 && (p.pos[0] - a as f32 - 0.5).abs() < 0.8 && (p.pos[2] - b as f32 - 0.5).abs() < 0.8 && (p.pos[1] - self.y as f32).abs() < 1.0
                        })
                })
            });
            let Some((x, z, d)) = found else { return done > 0 };
            let along = if d % 2 == 0 { (1, 0) } else { (0, 1) };
            for i in 0..wide {
                self.hung.push((x + along.0 * i, z + along.1 * i, d));
            }
            let (dx, dz) = DIR[d];
            let off = 0.5 - def.size[2] / 64.0 - 0.13;
            let mid = wide as f32 * 0.5;
            let px = x as f32 + if along.0 == 1 { mid } else { 0.5 + dx as f32 * off };
            let pz = z as f32 + if along.1 == 1 { mid } else { 0.5 + dz as f32 * off };
            let h = def.size[1] / 32.0;
            let y = self.y as f32 + (1.72 - h * 0.5).max(0.9).min(clear as f32 - h - 0.05);
            self.c.prop(k, px, y.max(self.y as f32), pz, ((d + 2) % 4) as f32, self.st.culture, self.st.tier, r.next_u64() as u32);
        }
        true
    }

    fn overhead(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let n = it.n.max(1);
        let long_x = q.w() >= q.d();
        // nothing that anybody would walk into
        let clear = (self.top - self.y) as f32;
        let Some(what) = self.pick(&it.goods, r, &|k| clear - props::DEFS[k as usize].size[1] / 32.0 > if props::DEFS[k as usize].tags.contains(&"hangfood") { 1.0 } else { 1.86 } || k == p::PUNCHBAG) else { return };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (fx, fz) = if long_x { (q.x0 as f32 + t * q.w() as f32, q.mid().1) } else { (q.mid().0, q.z0 as f32 + t * q.d() as f32) };
            let (mut x, mut z) = (fx as i32, fz as i32);
            // slide off anything already hanging there
            for _ in 0..8 {
                if self.at(x, z) != OUT && self.c.get(x, self.top - 1, z) == AIR && full_opaque(self.c.get(x, self.top, z)) {
                    break;
                }
                x = r.int(q.x0, q.x1);
                z = r.int(q.z0, q.z1);
            }
            if self.at(x, z) == OUT || self.c.get(x, self.top - 1, z) != AIR {
                continue;
            }
            match what {
                What::Lamp => self.c.put(x, self.top - 1, z, self.st.lamp_in),
                What::Prop(k) => {
                    let h = props::DEFS[k as usize].size[1] / 32.0;
                    let (px, pz) = if k == p::PUNCHBAG || props::DEFS[k as usize].tags.contains(&"hangfood") { (x as f32 + 0.5, z as f32 + 0.5) } else { (fx, fz) };
                    self.c.prop(k, px, self.top as f32 - h, pz, r.int(0, 3) as f32, self.st.culture, self.st.tier, r.next_u64() as u32);
                    if k == p::PUNCHBAG {
                        self.set(x, z, TAKEN);
                    }
                }
                What::Station(_) | What::Any(_) => {}
            }
        }
    }

    /// Ranks of seats or stalls facing the far end.
    fn rows(&mut self, it: &Item, q: Rect, r: &mut Rng) {
        let Some(what) = self.pick(&it.goods, r, &|_| true) else { return };
        match what {
            What::Station(b) => {
                for z in (q.z0 + 2..=q.z1 - 1).step_by(4) {
                    for x in (q.x0 + 1..=q.x1 - 1).step_by(3) {
                        if self.at(x, z) == FREE && self.at(x, z + 1) == FREE {
                            self.station(b, x, z, S, 0);
                        }
                    }
                }
            }
            What::Prop(k) => {
                let s = props::DEFS[k as usize].size;
                let wide = ((s[0] - 8.0) / 32.0).ceil().max(1.0) as i32;
                let step = 2;
                let aisle = (q.x0 + q.x1) / 2;
                let end = q.z1 - (q.d() / 4).clamp(3, 6) - 1;
                for z in (q.z0 + 2..=end).step_by(step) {
                    let mut x = q.x0 + 1;
                    while x + wide - 1 <= q.x1 - 1 {
                        let hits = (x..x + wide).any(|a| a == aisle || a == aisle + (q.w() % 2 == 0) as i32);
                        if hits {
                            x += 1;
                            continue;
                        }
                        if (x..x + wide).all(|a| self.at(a, z) == FREE) {
                            self.place(k, x as f32 + wide as f32 * 0.5, z as f32 + 0.5, 2.0, r);
                            for a in x..x + wide {
                                self.set(a, z, TAKEN);
                            }
                            if k == p::SCHOOL_DESK {
                                self.table_top(k, x as f32 + 0.5, z as f32 + 0.6, false, Some(2.0), vec![]);
                            }
                        }
                        x += wide;
                    }
                    for x in q.x0..=q.x1 {
                        for dz in [-1, 1] {
                            if self.at(x, z + dz) == FREE {
                                self.set(x, z + dz, LANE);
                            }
                        }
                    }
                }
            }
            What::Lamp | What::Any(_) => {}
        }
    }

    fn special(&mut self, s: &str, q: Rect, r: &mut Rng) {
        let st = self.st.clone();
        let mid = q.mid().0.floor() as i32;
        // the place of honour is the middle of the far wall, or as near as the stairs allow
        let mx = (q.x0..=q.x1).filter(|x| self.at(*x, q.z1) == FREE && matches!(self.at(*x, q.z1 - 1), FREE | LANE)).min_by_key(|x| ((x - mid).abs(), *x)).unwrap_or(mid);
        match s {
            "stage" => {
                let depth = (q.d() / 4).clamp(3, 6);
                for z in q.z1 - depth + 1..=q.z1 {
                    for x in q.x0..=q.x1 {
                        if self.at(x, z) == FREE {
                            self.c.put(x, self.y, z, if z == q.z1 - depth + 1 { st_of(st.floor_up, shape::STAIR + S as u16) } else { st.floor_up });
                            self.set(x, z, if z == q.z1 { TAKEN } else { LANE });
                        }
                    }
                }
                // drapes either side and across the top
                let z = q.z1 - depth + 2;
                for x in q.x0..=q.x1 {
                    let edge = x - q.x0 < 2 || q.x1 - x < 2;
                    for y in self.y + 1..self.top {
                        if edge || y >= self.top - 1 {
                            self.c.put(x, y, z, CARPET_RED);
                        }
                    }
                    if edge {
                        self.set(x, z, TAKEN);
                    }
                }
                self.c.mark(MarkKind::Focus, mx, self.y + 1, q.z1 - 1, N);
                self.station(ST_STAGE, mx, q.z1 - 1, N, 1);
                for (x, d) in [(q.x0 + 2, 0.4), (q.x1 - 2, -0.4)] {
                    self.c.prop(p::SPEAKER, x as f32 + 0.5, (self.y + 1) as f32, q.z1 as f32 - 0.2, d, st.culture, st.tier, r.next_u64() as u32);
                }
            }
            "altar" => {
                for z in q.z1 - 1..=q.z1 {
                    for x in mx - 2..=mx + 2 {
                        if self.at(x, z) == FREE {
                            self.c.put(x, self.y, z, st_of(st.trim_solid(), shape::SLAB));
                            self.set(x, z, LANE);
                        }
                    }
                }
                // the altar itself stands on a full step so it is seen from the back row
                self.c.put(mx, self.y, q.z1, st.trim_solid());
                self.station(ST_ALTAR, mx, q.z1, N, 1);
                self.set(mx, q.z1, TAKEN);
                self.c.mark(MarkKind::Focus, mx, self.y, q.z1 - 1, N);
                for x in [mx - 2, mx + 2] {
                    if self.at(x, q.z1) != OUT {
                        self.c.prop(p::CANDLES, x as f32 + 0.5, self.y as f32 + 0.5, q.z1 as f32 + 0.5, 0.0, st.culture, st.tier.max(1), 1);
                    }
                }
            }
            "dais" | "throne" => {
                let half = (q.w() / 3).clamp(1, 4);
                for z in q.z1 - 2..=q.z1 {
                    for x in mx - half..=mx + half {
                        if self.at(x, z) == FREE {
                            self.c.put(x, self.y, z, if z == q.z1 - 2 { st_of(st.floor_up, shape::STAIR + S as u16) } else { st.floor_up });
                            self.set(x, z, LANE);
                        }
                    }
                }
                self.c.mark(MarkKind::Focus, mx, self.y + 1, q.z1 - 1, N);
                if s == "throne" {
                    self.c.prop(p::THRONE, mx as f32 + 0.5, (self.y + 1) as f32, q.z1 as f32 + 0.45, 0.0, st.culture, st.tier, 5);
                } else {
                    self.station(ST_DESK, mx, q.z1 - 1, S, 1);
                }
                self.set(mx, q.z1, TAKEN);
            }
            "pool" => {
                let (a, b) = (2, 2);
                let water = Rect { x0: q.x0 + a, z0: q.z0 + b + 1, x1: q.x1 - a, z1: q.z1 - b };
                for z in water.z0..=water.z1 {
                    for x in water.x0..=water.x1 {
                        if self.at(x, z) == FREE {
                            self.c.put(x, self.y - 1, z, WATER);
                            self.c.put(x, self.y - 2, z, st.wet);
                            self.set(x, z, TAKEN);
                        }
                    }
                }
                self.c.mark(MarkKind::Spout, mx, self.y, water.z1, N);
            }
            "cells" => {
                // barred rooms along the back wall, and along the front if there is depth
                for (z0, z1, front) in [(q.z1 - 2, q.z1, q.z1 - 3), (q.z0, q.z0 + 2, q.z0 + 3)] {
                    if q.d() < if z0 == q.z0 { 10 } else { 5 } {
                        continue;
                    }
                    let mut x = q.x0;
                    while x + 2 <= q.x1 {
                        let clear = (x..=x + 2).all(|a| (z0.min(front)..=z1.max(front)).all(|b| self.at(a, b) == FREE));
                        if !clear {
                            x += 1;
                            continue;
                        }
                        for a in x..=(x + 3).min(q.x1) {
                            for y in self.y..self.top {
                                if a <= x + 2 {
                                    self.c.put(a, y, front, st_of(BARS, shape::PANE));
                                }
                            }
                        }
                        self.c.put(x + 1, self.y, front, st_of(DOOR_BARS, N as u16));
                        self.c.put(x + 1, self.y + 1, front, st_of(DOOR_BARS, N as u16 | 8));
                        for a in [x, x + 2] {
                            if let Some(i) = self.i(a, front) {
                                self.occ[i] = OUT;
                            }
                        }
                        self.set(x + 1, front, LANE);
                        if x + 3 <= q.x1 {
                            self.solid_line(&(z0..=z1).chain([front]).map(|b| (x + 3, b)).collect::<Vec<_>>());
                        }
                        let bed = if st.tier == 0 { p::COT } else { p::BED };
                        let deep = if front < z0 { (z1 as f32, 0.0) } else { (z0 as f32 + 1.0, 2.0) };
                        self.c.prop(bed, x as f32 + 0.5, self.y as f32, deep.0, deep.1, st.culture, 0, r.next_u64() as u32);
                        self.c.prop(p::BUCKET, x as f32 + 2.5, self.y as f32, if front < z0 { z1 as f32 + 0.5 } else { z0 as f32 + 0.5 }, 0.0, st.culture, 0, 3);
                        for b in z0..=z1 {
                            self.set(x, b, TAKEN);
                            self.set(x + 1, b, LANE);
                        }
                        self.c.rooms.push(Room { kind: "cell", x0: x, z0, x1: x + 2, z1, y: self.y, unit: self.unit });
                        x += 4;
                    }
                }
            }
            "beds" => {
                // raised beds with a channel of water between
                for (i, x) in (q.x0..=q.x1).enumerate() {
                    if i % 3 == 2 || (x - mx).abs() == 0 {
                        continue;
                    }
                    for z in q.z0 + 2..=q.z1 - 1 {
                        if self.at(x, z) == FREE {
                            self.c.put(x, self.y - 1, z, if (z - q.z0) % 7 == 6 { WATER } else { FARMLAND });
                            if (z - q.z0) % 7 != 6 {
                                let crop = [TOMATO, CARROT, WHEAT, TOMATO][(i / 3) % 4];
                                self.c.put(x, self.y, z, st_of(crop, r.int(2, 7) as u16));
                            }
                            self.set(x, z, TAKEN);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Put a workstation down as a block; its user stands in front of it.
    fn station(&mut self, b: Id, x: i32, z: i32, dir: usize, up: i32) {
        self.c.put(x, self.y + up, z, st_of(b, dir as u16 | (self.st.culture as u16) << 2));
        self.set(x, z, TAKEN);
        let (dx, dz) = DIR[dir];
        if self.at(x + dx, z + dz) == FREE {
            self.set(x + dx, z + dz, LANE);
        }
    }

    /// Lay the tables, and put on everything else what belongs there.
    fn dress_tops(&mut self, from: usize, room: &'static str, r: &mut Rng) {
        let Some(small) = small_things(room) else { return };
        let st = self.st.clone();
        let any = |_: u16| true;
        // the same service for everybody, where there is one
        let laid: Vec<Option<u16>> = small.laid.iter().map(|i| if i.meant_for(&st) { self.pick(&i.goods, r, &any) } else { None }).map(|w| match w { Some(What::Prop(k)) => Some(k), _ => None }).collect();
        let (cloth, list): (Vec<&Item>, Vec<&Item>) = small.about.iter().filter(|i| i.meant_for(&st)).partition(|i| i.goods[0] == What::Any("cloth"));
        for i in from..self.tops.len() {
            let Top { at: c, half, face, .. } = self.tops[i];
            let seats = std::mem::take(&mut self.tops[i].seats);
            let mut put: Vec<(f32, f32, f32)> = vec![];
            // a cloth goes on before the rest, and everything else stands on it
            if let Some(it) = cloth.first().filter(|it| half[0].min(half[1]) > 0.33 && r.chance(it.chance)) {
                if let Some(What::Prop(k)) = self.pick(&it.goods, r, &any) {
                    let (n, made) = (if half[0].max(half[1]) > 0.8 { 2 } else { 1 }, r.next_u64() as u32);
                    for j in 0..n {
                        let t = (j as f32 + 0.5 - n as f32 * 0.5) * 0.72;
                        let (x, z) = if half[0] >= half[1] { (c[0] + t, c[2]) } else { (c[0], c[2] + t) };
                        self.c.prop(k, x, c[1], z, 0.0, st.culture, st.tier, made);
                    }
                }
            }
            // where a thing of this size would stand wholly on it, and clear of the rest
            let spot = |put: &[(f32, f32, f32)], k: u16, x: f32, z: f32| {
                let d = &props::DEFS[k as usize];
                let rad = (d.size[0].max(d.size[2]) / 64.0).max(0.05);
                if rad > half[0].max(half[1]) + 0.1 || rad > half[0].min(half[1]) + 0.14 {
                    return None;
                }
                let (hx, hz) = ((half[0] - rad).max(0.0), (half[1] - rad).max(0.0));
                let (x, z) = (x.clamp(c[0] - hx, c[0] + hx), z.clamp(c[2] - hz, c[2] + hz));
                (!put.iter().any(|(a, b, s)| (a - x).hypot(b - z) < (s + rad) * 0.86)).then_some((x, z, rad))
            };
            for (sx, sz, d) in &seats {
                let (dx, dz) = (DIR[*d].0 as f32, DIR[*d].1 as f32);
                for (j, k) in laid.iter().enumerate() {
                    // whoever has nothing matching has this today and that tomorrow
                    let k = if st.tier <= 1 && small.laid[j].meant_for(&st) { match self.pick(&small.laid[j].goods, r, &any) { Some(What::Prop(k)) => Some(k), _ => None } } else { *k };
                    let Some(k) = k else { continue };
                    if !r.chance(small.laid[j].chance) || r.chance([0.45, 0.25, 0.12, 0.06, 0.04][st.tier.min(4) as usize]) {
                        continue;
                    }
                    // the plate before them, the glass at the right hand
                    let side = [0.0, 0.17, -0.17][j.min(2)];
                    let (x, z) = (sx - dz * side - dx * 0.05 * j as f32, sz + dx * side - dz * 0.05 * j as f32);
                    if let Some((x, z, rad)) = spot(&put, k, x, z) {
                        put.push((x, z, rad));
                        let lean = if st.tier <= 1 { r.range(-0.4, 0.4) } else { 0.0 };
                        self.c.prop(k, x, c[1], z, *d as f32 + lean, st.culture, st.tier, r.next_u64() as u32);
                    }
                }
            }
            if list.is_empty() {
                continue;
            }
            // and the rest of it: heaped about by the poor, set out by the rich
            let long = half[0].max(half[1]);
            let n = match st.tier { 0 => 1, 1 => 2, _ => 1 } + (long * 2.2) as usize + (st.tier < 3 && r.chance(0.5)) as usize;
            let mut had: Vec<u16> = vec![];
            for j in 0..n * 2 {
                if had.len() >= n {
                    break;
                }
                let it = list[r.below(list.len())];
                if !r.chance(it.chance) {
                    continue;
                }
                let Some(What::Prop(k)) = self.pick(&it.goods, r, &|k| !had.contains(&k)) else { continue };
                let tall = props::DEFS[k as usize].size[1] > 9.0;
                let t = if st.tier >= 3 { ((had.len() as f32 + 0.5) / n as f32 - 0.5) * 1.7 } else { r.range(-0.8, 0.8) };
                let deep = match face { Some(_) if tall => 0.55, Some(_) => -0.2 + r.range(-0.4, 0.3), None if st.tier >= 3 => 0.0, None => r.range(-0.7, 0.7) };
                // `t` along it, `deep` towards the wall behind it
                let (x, z) = match face.map(|f| f as i32 & 3) {
                    Some(0) => (c[0] + t * half[0], c[2] + deep * half[1]),
                    Some(2) => (c[0] + t * half[0], c[2] - deep * half[1]),
                    Some(1) => (c[0] - deep * half[0], c[2] + t * half[1]),
                    Some(_) => (c[0] + deep * half[0], c[2] + t * half[1]),
                    None if half[0] >= half[1] => (c[0] + t * half[0], c[2] + deep * half[1]),
                    None => (c[0] + deep * half[0], c[2] + t * half[1]),
                };
                if let Some((x, z, rad)) = spot(&put, k, x, z) {
                    put.push((x, z, rad));
                    had.push(k);
                    let about = face.unwrap_or((j % 4) as f32) + if st.tier >= 3 { 0.0 } else { r.range(-0.5, 0.5) };
                    self.c.prop(k, x, c[1], z, about, st.culture, st.tier, r.next_u64() as u32);
                }
            }
        }
    }

    /// Make sure every bed, bench and seat can be walked to; clear a way if not.
    fn reach(&mut self, sh: &Shell, f: i32, ways: &[Well]) {
        let mut starts = vec![];
        if f == 0 {
            for (x, z, dir) in &sh.doors {
                let (dx, dz) = DIR[*dir];
                starts.push((x - dx, z - dz));
            }
        }
        // upstairs, one begins where the way up comes out
        let doorless = starts.is_empty() && f == 0;
        for w in ways.iter().filter(|w| w.from < f || doorless) {
            let q = w.rect;
            starts.push(match w.ladder { Some((x, z, d)) => (x - DIR[d].0, z - DIR[d].1), None => (q.x1, q.z1) });
            if w.ladder.is_none() {
                starts.push(if w.along_z { (q.x0, q.z1) } else { (q.x1, q.z0) });
            }
        }
        self.open_up(starts);
    }

    /// Clear whatever stands between a way in and any corner of the floor.
    fn open_up(&mut self, starts: Vec<(i32, i32)>) {
        let (w, d) = (self.c.w, self.c.d);
        // (where there would be no bed otherwise, rather round one than through it, and what stands beside one can go without it)
        let low = self.y as f32;
        let over = |p: &crate::world::props::Prop, x: i32, z: i32| {
            let s = &props::DEFS[p.kind as usize].size;
            let across = p.yaw.sin().abs() > 0.7;
            let (hx, hz) = if across { (s[2], s[0]) } else { (s[0], s[2]) };
            (p.pos[0] - x as f32 - 0.5).abs() < hx / 64.0 + 0.42 && (p.pos[2] - z as f32 - 0.5).abs() < hz / 64.0 + 0.42
        };
        let bed = |p: &crate::world::props::Prop| matches!(p.def().what, Use::Sleep(_)) && p.pos[1] >= low - 0.1 && p.pos[1] < low + 1.6;
        let theirs: Vec<crate::world::props::Prop> = if self.abed { self.c.props.iter().filter(|p| bed(p)).cloned().collect() } else { vec![] };
        let on_one = |i: usize| theirs.iter().any(|p| over(p, i as i32 % w, i as i32 / w));
        let mut cost = vec![i32::MAX; (w * d) as usize];
        let mut from = vec![usize::MAX; (w * d) as usize];
        let mut heap = BinaryHeap::new();
        for (x, z) in starts {
            if let Some(i) = self.i(x, z) {
                if self.occ[i] != OUT {
                    cost[i] = 0;
                    heap.push((0, i));
                }
            }
        }
        while let Some((c, i)) = heap.pop() {
            let c = -c;
            if c > cost[i] {
                continue;
            }
            let (x, z) = (i as i32 % w, i as i32 / w);
            for (dx, dz) in DIR {
                let Some(j) = self.i(x + dx, z + dz) else { continue };
                let k = match self.occ[j] { OUT => continue, TAKEN if on_one(j) => 160, TAKEN => 20, _ => 1 };
                if c + k < cost[j] {
                    cost[j] = c + k;
                    from[j] = i;
                    heap.push((-(c + k), j));
                }
            }
        }
        // free cells that lie behind furniture: open the cheapest path to one per pocket
        let mut open: Vec<usize> = vec![];
        for i in 0..cost.len() {
            if matches!(self.occ[i], FREE | LANE) && cost[i] != i32::MAX && cost[i] >= 20 {
                let mut j = i;
                while from[j] != usize::MAX {
                    if self.occ[j] == TAKEN {
                        open.push(j);
                    }
                    j = from[j];
                }
            }
        }
        open.sort_unstable();
        open.dedup();
        for j in open {
            let (x, z) = (j as i32 % w, j as i32 / w);
            let g = self.c.get(x, self.y, z);
            // stairs, water and stages stay
            if matches!(fast()[id(g) as usize].kind, Kind::Model) {
                self.c.put(x, self.y, z, AIR);
            } else if g != AIR && g != KEEP && !passable(g) {
                continue;
            }
            let y = self.y as f32;
            self.c.props.retain(|p| {
                if self.abed && bed(p) {
                    return !over(p, x, z);
                }
                let b = &props::DEFS[p.kind as usize];
                let r = b.size[0].max(b.size[2]) / 64.0;
                !(p.pos[1] >= y - 0.1 && p.pos[1] < y + 1.6 && b.solid && (p.pos[0] - x as f32 - 0.5).abs() < r * 0.9 + 0.3 && (p.pos[2] - z as f32 - 0.5).abs() < r * 0.9 + 0.3)
            });
            self.occ[j] = FREE;
        }
    }
}

fn st_of(i: Id, m: u16) -> State {
    st(i, m)
}
fn room_name(n: &str) -> &'static str {
    arch::ROOMS.iter().find(|r| r.0 == n).map_or("store", |r| r.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Prop(u16),
    /// something of this sort that these people have
    Any(&'static str),
    Station(Id),
    Lamp,
}

#[derive(Clone, Debug)]
struct Item {
    place: u8,
    /// alternatives, the first that can be had; along a counter, one after the other
    goods: Vec<What>,
    special: &'static str,
    /// 0 means as many as fit
    n: i32,
    /// each of the `n` a different one
    apart: bool,
    chance: f32,
    min: u8,
    max: u8,
    modern: Option<bool>,
    chairs: bool,
    cushions: bool,
    back: bool,
}
impl Item {
    fn meant_for(&self, st: &Style) -> bool {
        (self.min..=self.max).contains(&st.tier) && self.modern.is_none_or(|m| m == matches!(st.culture, METRO | KURO))
    }
}

/// `place:name[|name][+][~][*n|&n][?p][^m|^o][@min][<max][!n]`. A name is a thing (they may contain
/// spaces), `#` a workstation, `=` whatever serves that purpose, `lamp` a light in the ceiling.
fn parse(tok: &'static str) -> Item {
    let mut it = Item { place: b'!', goods: vec![], special: "", n: 1, apart: false, chance: 1.0, min: 0, max: 4, modern: None, chairs: false, cushions: false, back: false };
    if let Some(s) = tok.strip_prefix('!') {
        it.special = s;
        return it;
    }
    it.place = tok.as_bytes()[0];
    let body = &tok[2..];
    let cut = body.find(['+', '~', '*', '&', '?', '^', '@', '<', '!']).unwrap_or(body.len());
    for name in body[..cut].split('|') {
        let name = name.trim();
        let w = if name == "lamp" {
            What::Lamp
        } else if let Some(t) = name.strip_prefix('=') {
            assert!(!props::known_as(t).is_empty(), "nothing serves as {t:?}");
            What::Any(t)
        } else if let Some(b) = name.strip_prefix('#') {
            What::Station(by_name(b).unwrap_or_else(|| panic!("no workstation called {b:?}")))
        } else {
            What::Prop(props::kind(name).unwrap_or_else(|| panic!("no furniture called {name:?}")))
        };
        it.goods.push(w);
    }
    let mut s = body[cut..].chars().peekable();
    while let Some(c) = s.next() {
        let digit = |s: &mut std::iter::Peekable<std::str::Chars>| {
            let mut v = None;
            while let Some(d) = s.peek().and_then(|c| c.to_digit(10)) {
                v = Some(v.unwrap_or(0) * 10 + d as i32);
                s.next();
            }
            v
        };
        match c {
            '+' => it.chairs = true,
            '~' => (it.chairs, it.cushions) = (true, true),
            '*' => it.n = digit(&mut s).unwrap_or(0),
            '&' => (it.n, it.apart) = (digit(&mut s).unwrap_or(2), true),
            '?' => it.chance = digit(&mut s).unwrap_or(5) as f32 / 10.0,
            '@' => it.min = digit(&mut s).unwrap_or(0) as u8,
            '<' => it.max = digit(&mut s).unwrap_or(4) as u8,
            '^' => it.modern = match s.next() { Some('m') => Some(true), Some('o') => Some(false), _ => None },
            '!' => {
                it.back = true;
                s.next();
            }
            _ => {}
        }
    }
    it
}

/// A recipe comes in three parts: the furniture, ` S:` what is laid before everybody who sits at
/// a table, ` T:` what stands about on tops.
fn parts_of(text: &'static str) -> (&'static str, &'static str, &'static str) {
    let (rest, about) = text.split_once(" T:").unwrap_or((text, ""));
    let (furniture, laid) = rest.split_once(" S:").unwrap_or((rest, ""));
    (furniture, laid, about)
}

fn compiled(room: &str) -> &'static [Item] {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static M: OnceLock<HashMap<&'static str, Vec<Item>>> = OnceLock::new();
    let m = M.get_or_init(|| {
        arch::ROOMS
            .iter()
            .map(|(name, text)| {
                // a token begins at `x:` or `!`; everything up to the next belongs to it
                let text = parts_of(text).0;
                let b = text.as_bytes();
                let starts: Vec<usize> = (0..b.len())
                    .filter(|i| (*i == 0 || b[i - 1] == b' ') && (b[*i] == b'!' || (i + 1 < b.len() && b[i + 1] == b':')))
                    .collect();
                let items = starts
                    .iter()
                    .enumerate()
                    .map(|(k, s)| parse(text[*s..starts.get(k + 1).copied().unwrap_or(text.len())].trim()))
                    .collect();
                (*name, items)
            })
            .collect()
    });
    m.get(room).map_or(&[], |v| v.as_slice())
}

struct Small {
    laid: Vec<Item>,
    about: Vec<Item>,
}
fn small_things(room: &'static str) -> Option<&'static Small> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static M: OnceLock<HashMap<&'static str, Small>> = OnceLock::new();
    M.get_or_init(|| {
        // (the same marks as the furniture, but for the place, which is the table)
        let list = |t: &'static str| t.split(',').map(str::trim).filter(|t| !t.is_empty()).map(|t| parse(Box::leak(format!("t:{t}").into_boxed_str()))).collect::<Vec<_>>();
        arch::ROOMS.iter().map(|(n, s)| (*n, { let (_, laid, about) = parts_of(s); Small { laid: list(laid), about: list(about) } })).filter(|(_, s)| !s.laid.is_empty() || !s.about.is_empty()).collect()
    })
    .get(room)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recipes_name_real_things() {
        for (room, text) in arch::ROOMS {
            // (a name nobody knows is a panic)
            assert!(!compiled(room).is_empty(), "{room}");
            assert_eq!(text.contains(" T:") || text.contains(" S:"), small_things(room).is_some(), "{room}");
        }
        // and every room named in a plan has a recipe
        for a in &arch::ARCHES {
            for plan in [a.ground, a.upper] {
                let Some((_, rest)) = plan.split_once(':') else { continue };
                for n in rest.split([',', ';']) {
                    let n = n.split('/').next().unwrap_or(n);
                    let special = matches!(a.mass[0], super::super::arch::Mass::Special) || a.cat == super::super::arch::Cat::Mega;
                    assert!(special || arch::ROOMS.iter().any(|r| r.0 == n), "{}: {n}", a.name);
                }
            }
        }
    }

    /// Everything a room of theirs may be furnished with, and everything that was in the
    /// buildings when some were built: so many kinds, and so many looks of them.
    /// And nobody goes without one because of the plot their house stands on: there is a bed in every home of every people and class, as
    /// it is drawn, on the smallest plot there is for it, and squeezed in between two others.
    #[test]
    fn there_is_a_bed_in_every_home() {
        use crate::civ::{arch::*, canvas::Stand, plan::Order, town::inspect};
        let (mut n, mut without) = (0, vec![]);
        for arch in (0..COUNT as u16).filter(|a| ARCHES[*a as usize].cat == Cat::Home) {
            let a = &ARCHES[arch as usize];
            for culture in (0..9u8).filter(|c| builds(*c, arch)) {
                for tier in [a.tier.0, a.tier.1] {
                    for (k, (w, d)) in [(0, 0), (a.w.0, a.d.0), (a.w.0, a.d.1)].into_iter().enumerate() {
                        let o = Order { arch, culture, tier, seed: 7919 * k as u64 + arch as u64 + culture as u64, attached: [false, k == 2, false, k > 0], w, d, look: culture, wear: 0, fit: None, form: 0, face: 0, high: 0 };
                        let l = inspect(&o, Stand { x: 0, y: 64, z: 0, rot: 0, w: 1, d: 1 });
                        n += 1;
                        if l.beds_for_locals() == 0 {
                            without.push(format!("the {} of {culture}, tier {tier}, {w} by {d}, seed {}", a.name, o.seed));
                        }
                    }
                }
            }
        }
        assert!(n > 300 && without.is_empty(), "{} of {n} homes have no bed: {without:#?}", without.len());
    }
    /// Nobody goes without a bed because of who they are.
    #[test]
    fn everybody_has_the_needful() {
        for c in 0..9u8 {
            for t in 0..5u8 {
                for tags in [&["bed"][..], &["double", "bed"], &["table", "kneel"], &["seat", "floorseat"], &["stove", "hearth"], &["lamp"], &["wash", "sink"], &["privy"], &["store", "chest"], &["dish"], &["drink"], &["read"], &["plate"]] {
                    let any = |tag: &&str| props::known_as(tag).iter().any(|k| props::fits(*k, c, t) && !props::DEFS[*k as usize].tags.contains(&"odd"));
                    assert!(tags.iter().any(any), "{} {t} have nothing that serves as {tags:?}", props::CULTURES[c as usize]);
                }
                assert!(t < 2 || props::known_as("double").iter().any(|k| props::fits(*k, c, t)), "{} {t} sleep alone", props::CULTURES[c as usize]);
            }
        }
    }

    #[test]
    fn every_people_and_class_can_furnish_with_a_hundred_things() {
        use super::super::arch::{builds, Cat, ARCHES, COUNT, RUIN};
        use super::super::plan::{build, Order};
        use std::collections::{BTreeMap, BTreeSet};
        let look = |k: u16, c: u8, t: u8, seed: u32| {
            props::model(k, c, t, seed, 1.0).iter().fold(k as u64, |h, q| {
                let v = q.p[0];
                crate::rng::splitmix(h ^ q.layer as u64 ^ (q.tint[0] as u64) << 16 ^ (q.tint[1] as u64) << 24 ^ (q.tint[2] as u64) << 32 ^ (((v.x * 8.0) as i64 * 31 + (v.y * 8.0) as i64 * 1009 + (v.z * 8.0) as i64 * 9176) as u64) << 40)
            })
        };
        let may = |c: u8, t: u8| -> BTreeSet<u16> {
            let st = style(c, t, 1);
            arch::ROOMS
                .iter()
                .flat_map(|(n, _)| compiled(n).iter().chain(small_things(n).into_iter().flat_map(|s| s.laid.iter().chain(&s.about))))
                .filter(|i| i.meant_for(&st))
                .flat_map(|i| i.goods.iter())
                .flat_map(|w| match w { What::Prop(k) => vec![*k], What::Any(tag) => props::known_as(tag).iter().copied().filter(|k| props::fits(*k, c, t)).collect(), _ => vec![] })
                .collect()
        };
        let jobs: Vec<(u8, u8)> = (0..9).flat_map(|c| (0..5).map(move |t| (c, t))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let sum = parking_lot::Mutex::new(BTreeMap::new());
        std::thread::scope(|sc| {
            for _ in 0..3 {
                sc.spawn(|| loop {
                    let Some(&(c, t)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                    let may = may(c, t);
                    let looks: usize = may.iter().map(|k| (0..6).map(|s| look(*k, c, t, 40 + s * 7)).collect::<BTreeSet<_>>().len()).sum();
                    let (mut seen, mut faces, mut odd) = (BTreeSet::new(), BTreeSet::new(), 0);
                    for a in (0..COUNT as u16).filter(|a| builds(c, *a) && *a != RUIN && !matches!(ARCHES[*a as usize].cat, Cat::Husk | Cat::Mega) && (ARCHES[*a as usize].tier.0..=ARCHES[*a as usize].tier.1).contains(&t)) {
                        for seed in 0..2 {
                            for q in build(&Order { arch: a, culture: c, tier: t, seed: 77 + seed * 31 + a as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }).c.props {
                                seen.insert(q.kind);
                                faces.insert(look(q.kind, q.culture, q.tier, q.seed));
                                odd += props::DEFS[q.kind as usize].tags.contains(&"odd") as usize;
                            }
                        }
                    }
                    sum.lock().insert((c, t), (may.len(), looks, seen.len(), faces.len(), odd));
                });
            }
        });
        eprintln!("people class | kinds a room may hold, their looks | kinds found in two of every building, their looks | nobody bought");
        for ((c, t), v) in sum.lock().iter() {
            eprintln!("{:<6} {t}     | {:>5} {:>6} | {:>5} {:>6} | {:>3}", props::CULTURES[*c as usize], v.0, v.1, v.2, v.3, v.4);
        }
        for ((c, t), v) in sum.lock().iter() {
            assert!(v.0 >= 100 && v.2 >= 100, "{} {t}: rooms may hold {} kinds of thing, and held {}", props::CULTURES[*c as usize], v.0, v.2);
        }
    }
}
