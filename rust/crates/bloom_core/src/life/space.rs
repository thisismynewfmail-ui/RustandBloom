//! Where bodies can be: collision, sight lines and finding the way.
//!
//! Every loaded column is boiled down to its walkable surfaces ("spans"), so a search
//! through a town, its stairwells and its crawl spaces touches almost no block data.

use crate::world::block::{self, *};
use crate::world::chunk::{Column, Reader, Sec, Store};
use crate::world::props;
use crate::world::chunk::{HEIGHT, SECTIONS};
use glam::Vec3;
use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

pub const WET: u16 = 1;
pub const CLIMB: u16 = 2;
pub const DOOR: u16 = 4;
pub const LOCKED: u16 = 8;
/// Furniture stands here.
pub const FURN: u16 = 16;
pub const HOT: u16 = 32;
pub const DEEP: u16 = 64;
/// Leaves, tall grass: hides whoever is in it.
pub const COVER: u16 = 128;
/// A stair: half a block at a time, in stride.
pub const STAIR: u16 = 256;
/// which way a stair climbs, two bits
const RISES: u16 = 9;
/// Something narrow stands between the middle of this cell and the next one north, east,
/// south or west: four bits.
const BAR: u16 = 11;
/// Something stands at a corner: no cutting across.
const POST: u16 = 1 << 15;
const BARRED: u16 = 15 << BAR | POST;
/// Half a body's width, and a finger more.
const GIRTH: f32 = 0.22;
pub(crate) const BODY: f32 = GIRTH;

/// One surface a person could stand on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// the cell the feet are in (there are houses now that are higher than a byte can count)
    pub y: u16,
    /// how far above the bottom of that cell, sixteenths
    pub lift: u8,
    /// clear height above the feet, eighths of a metre, up to 31
    pub clear: u8,
    pub flags: u16,
}
impl Span {
    pub fn height(&self) -> f32 {
        self.y as f32 + self.lift as f32 / 16.0
    }
}

pub struct Spans {
    ver: u32,
    start: Box<[u16; 1025]>,
    v: Vec<Span>,
    /// solid furniture: box and the prop's id
    pub furn: Vec<([f32; 6], u32)>,
}
impl Spans {
    #[inline]
    pub fn at(&self, x: i32, z: i32) -> &[Span] {
        let i = ((z & 31) << 5 | (x & 31)) as usize;
        &self.v[self.start[i] as usize..self.start[i + 1] as usize]
    }
}

/// Box around a piece of furniture as it stands.
pub fn prop_box(q: &props::Prop) -> [f32; 6] {
    let d = &props::DEFS[q.kind as usize];
    let (mut w, h, mut l) = (d.size[0] / 32.0, d.size[1] / 32.0, d.size[2] / 32.0);
    let (s, c) = q.yaw.sin_cos();
    (w, l) = (w * c.abs() + l * s.abs(), w * s.abs() + l * c.abs());
    [q.pos[0] - w * 0.5, q.pos[1], q.pos[2] - l * 0.5, q.pos[0] + w * 0.5, q.pos[1] + h, q.pos[2] + l * 0.5]
}

impl Spans {
    /// `over`: furniture next door that reaches across the line.
    pub fn build(c: &Column, over: &[[f32; 6]]) -> Spans {
        let mut furn = vec![];
        for q in &c.props {
            if props::DEFS[q.kind as usize].solid {
                furn.push((prop_box(q), q.id));
            }
        }
        // (carts left standing are in everybody's way as much as tables are)
        furn.extend(c.guests.iter().map(|g| (g.1, 0)));
        let mine = furn.len();
        furn.extend(over.iter().map(|b| (*b, 0)));
        let mut start = Box::new([0u16; 1025]);
        let mut v = Vec::with_capacity(2600);
        // tops of each section that hold anything but one see-through or solid block
        let busy: Vec<i32> = (0..SECTIONS as i32).filter(|s| !matches!(&c.sec[*s as usize], Sec::Same(a) if *a == AIR)).collect();
        let hi = busy.last().map_or(0, |s| (s + 1) * 32);
        let mut close: Vec<[f32; 6]> = vec![];
        for z in 0..32 {
            for x in 0..32 {
                let i = (z << 5 | x) as usize;
                start[i] = v.len() as u16;
                let (fx, fz) = ((c.cx * 32 + x) as f32 + 0.5, (c.cz * 32 + z) as f32 + 0.5);
                const R: f32 = 1.0 + GIRTH;
                close.clear();
                close.extend(furn.iter().map(|f| f.0).filter(|b| fx + R > b[0] && fx - R < b[3] && fz + R > b[2] && fz - R < b[5]));
                // solid rock and empty sky are skipped a section at a time
                let skip = |y: i32, below: State| match &c.sec[(y >> 5) as usize] {
                    _ if y & 31 != 0 => None,
                    Sec::Same(a) if full_opaque(*a) || (*a == AIR && !surface(below)) => Some((y + 32, *a)),
                    _ => None,
                };
                shaft(|y| c.get(x, y, z), skip, hi.min(HEIGHT - 1), (fx, fz), &close, &mut v);
            }
        }
        start[1024] = v.len() as u16;
        furn.truncate(mine);
        Spans { ver: c.ground, start, v, furn }
    }
}

/// Every surface in a shaft one cell wide, from the bottom up to `hi`. `skip` may jump over
/// stretches where there can be none; `close` is the furniture within reach of `at`.
pub(crate) fn shaft(get: impl Fn(i32) -> State, skip: impl Fn(i32, State) -> Option<(i32, State)>, hi: i32, (fx, fz): (f32, f32), close: &[[f32; 6]], v: &mut Vec<Span>) {
    let mut y = 1;
    let mut below = get(0);
    while y <= hi {
        if let Some((to, a)) = skip(y, below) {
            (y, below) = (to, a);
            continue;
        }
        let s = get(y);
        if let Some(lift) = foothold(below, s) {
            let k = fast()[id(s) as usize].kind;
            let mut top = y as f32 + lift;
            // headroom
            let mut q = y + (lift >= 1.0) as i32;
            let mut ceil = top;
            while ceil - top < 3.8 && q < HEIGHT {
                match overhead(get(q), q == y) {
                    Some(h) => {
                        ceil = q as f32 + h;
                        if h < 1.0 {
                            break;
                        }
                    }
                    None => break,
                }
                q += 1;
            }
            let mut flags = 0;
            match k {
                Kind::Liquid => {
                    flags |= if id(s) == LAVA { HOT } else { WET };
                    let mut d = y;
                    while fast()[id(get(d + 1)) as usize].kind == Kind::Liquid {
                        d += 1;
                    }
                    // people swim at the top of deep water
                    if d > y {
                        flags |= DEEP;
                        top = d as f32 + 0.1;
                        // open sky, or the underside of a bridge
                        ceil = d as f32 + 1.0;
                        for q in d + 1..(d + 5).min(HEIGHT) {
                            let Some(h) = overhead(get(q), false) else { break };
                            ceil = q as f32 + h;
                            if h < 1.0 {
                                break;
                            }
                        }
                        y = d;
                    }
                }
                // a door is gone through the way it faces, never past the edge of the leaf
                Kind::Door => flags |= DOOR | (meta(s) & 1) << RISES | if meta(s) & 16 != 0 { LOCKED } else { 0 },
                Kind::Ladder | Kind::Vine => flags |= CLIMB,
                Kind::Mat if (shape::STAIR..=6).contains(&(meta(s) & 31)) => flags |= STAIR | (meta(s) & 31).wrapping_sub(shape::STAIR) << RISES,
                _ => {}
            }
            if fast()[id(s) as usize].flags & f::COVER != 0 {
                flags |= COVER;
            }
            // a railing, a shutter, a sign: too thin to stand on, and nobody walks through it
            let feet = y + (lift >= 1.0) as i32;
            flags |= (leaves(get(feet)) | leaves(get((feet + 1).min(HEIGHT - 1)))) << BAR;
            if id(s) == FIRE || id(below) == LAVA {
                flags |= HOT;
            }
            let clear = ((ceil - top) * 8.0) as i32;
            if clear >= 7 {
                for b in close.iter().filter(|b| b[1] < top + 1.3 && b[4] > top + 0.3) {
                    let hit = |x0: f32, z0: f32, x1: f32, z1: f32| x1 + GIRTH > b[0] && x0 - GIRTH < b[3] && z1 + GIRTH > b[2] && z0 - GIRTH < b[5];
                    // the middle of the cell must be free of tables
                    if hit(fx, fz, fx, fz) {
                        flags |= FURN;
                    }
                    // and so must the way out of it
                    for (d, (dx, dz)) in DIR.iter().enumerate() {
                        let (tx, tz) = (fx + *dx as f32, fz + *dz as f32);
                        if hit(fx.min(tx), fz.min(tz), fx.max(tx), fz.max(tz)) {
                            flags |= 1 << (BAR + d as u16);
                        }
                    }
                    if [(0.5, 0.5), (0.5, -0.5), (-0.5, 0.5), (-0.5, -0.5)].iter().any(|(a, q)| hit(fx + a, fz + q, fx + a, fz + q)) {
                        flags |= POST;
                    }
                }
                let cell = if top.fract() > 0.97 { top.ceil() } else { top.floor() };
                v.push(Span { y: cell as u16, lift: ((top - cell).max(0.0) * 16.0) as u8, clear: clear.min(31) as u8, flags });
            }
        } else if matches!(fast()[id(s) as usize].kind, Kind::Ladder | Kind::Vine) {
            // hanging on a ladder with nothing underfoot
            let clear = (0..3).take_while(|d| overhead(get(y + d), false).is_some_and(|h| h >= 1.0)).count() as u8 * 8;
            if clear >= 8 {
                v.push(Span { y: y as u16, lift: 0, clear: clear.min(31), flags: CLIMB });
            }
        } else if low(below) {
            // the top of a fence or a garden wall. Nobody stands there, but like a table it
            // can be got over by whoever has no other way
            let clear = (0..3).take_while(|d| overhead(get(y + d), false).is_some_and(|h| h >= 1.0)).count() as u8 * 8;
            if clear >= 8 {
                v.push(Span { y: y as u16, lift: 0, clear, flags: FURN });
            }
        }
        below = get(y);
        y += 1;
    }
}

pub(crate) fn surface(s: State) -> bool {
    stand_height(s).is_some_and(|h| h >= 0.94)
}

/// The tops of fences and garden walls, which are for cats.
fn thin(s: State) -> bool {
    matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) && matches!(meta(s) & 31, shape::WALL | shape::FENCE | shape::PANE | shape::POST | shape::THIN | shape::BEAM_X | shape::BEAM_Z)
}

/// A fence or a garden wall: low enough to swing a leg over.
fn low(s: State) -> bool {
    fast()[id(s) as usize].kind == Kind::Mat && matches!(meta(s) & 31, shape::FENCE | shape::WALL)
}

/// Which sides of a cell a thin leaf in it closes: a bit each for north, east, south, west.
pub(crate) fn leaves(s: State) -> u16 {
    if !matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) {
        return 0;
    }
    match meta(s) & 31 {
        m @ shape::PLATE..=25 => 1 << (m - shape::PLATE),
        m @ shape::PLATE_L..=31 => { let k = m - shape::PLATE_L; 1 << k | 1 << ((k + 1) % 4) }
        _ => 0,
    }
}

/// Feet height inside cell `s` given what lies beneath it.
fn foothold(below: State, s: State) -> Option<f32> {
    let q = &fast()[id(s) as usize];
    match q.kind {
        Kind::Mat | Kind::Glass => match meta(s) & 31 {
            shape::SLAB => return Some(0.5),
            shape::STAIR..=6 => return Some(0.5),
            shape::CARPET => return Some(0.0625),
            _ if !passable(s) => return None,
            _ => {}
        },
        Kind::Layer => return Some((((meta(s) & 7) + 1) as f32 / 8.0).min(0.94)),
        _ if thin(below) => return None,
        Kind::Liquid => return (surface(below) || full_opaque(below)).then_some(0.0),
        _ if !passable(s) => return None,
        _ => {}
    }
    if surface(below) && !matches!(fast()[id(below) as usize].kind, Kind::Leaves) || fast()[id(below) as usize].kind == Kind::Layer && meta(below) & 7 == 7 { Some(0.0) } else if fast()[id(below) as usize].kind == Kind::Leaves { Some(0.0) } else { None }
}

/// Free height within a cell overhead: all of it, part of it, or none.
fn overhead(s: State, own: bool) -> Option<f32> {
    let q = &fast()[id(s) as usize];
    match q.kind {
        Kind::Mat | Kind::Glass => match meta(s) & 31 {
            shape::CEIL => Some(0.8125),
            shape::SLAB_TOP => Some(0.5),
            shape::SLAB | shape::CARPET => own.then_some(1.0),
            shape::STAIR..=6 => own.then_some(1.0),
            7..=10 => Some(0.5),
            _ if passable(s) => Some(1.0),
            _ => None,
        },
        Kind::Layer => own.then_some(1.0),
        _ if passable(s) => Some(1.0),
        _ => None,
    }
}

/// How a body is held to pass somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Gait { #[default] Walk, Jump, Drop, Crouch, Crawl, Climb, Swim }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub at: Vec3,
    pub gait: Gait,
    pub door: bool,
    /// a leg has to be swung over something here: a fence, a bench
    pub over: bool,
}

/// What a walker is able and willing to do.
#[derive(Clone, Copy, Debug)]
pub struct Legs {
    pub tall: f32,
    pub swim: bool,
    pub crawl: bool,
    pub jump: bool,
    /// can get up a step on hands and knees, when jumping is out of the question
    pub arms: bool,
    /// longest drop they would take, metres
    pub drop: f32,
    /// has the key to every door there is
    pub key: bool,
    /// or only to those within these bounds: x0 z0 x1 z1
    pub keys: [[i32; 4]; 4],
    /// how high they will pull themselves up by the arms, when there is no other way
    pub haul: f32,
    /// can get up a stair and down one; and a ladder. (Not whoever goes on wheels.)
    pub stairs: bool,
    pub rungs: bool,
    /// will climb over furniture, fences and garden walls: when there is no other way
    pub squeeze: bool,
    /// only wants to know where it is possible to go, not how
    pub scout: bool,
}
impl Default for Legs {
    fn default() -> Self {
        Legs { tall: 1.7, swim: true, crawl: true, jump: true, arms: true, drop: 3.0, key: false, keys: [[0; 4]; 4], haul: 1.15, stairs: true, rungs: true, squeeze: false, scout: false }
    }
}

impl Legs {
    pub fn opens(&self, x: i32, z: i32) -> bool {
        self.key || self.keys.iter().any(|k| x >= k[0] && z >= k[1] && x < k[2] && z < k[3])
    }
}

impl Span {
    /// Can one leave this spot in direction `d` (four sides, then four corners) at all?
    #[inline]
    pub(crate) fn lets_out(&self, d: usize, squeeze: bool) -> bool {
        (squeeze || !(d < 4 && self.flags >> BAR >> d & 1 == 1 || d >= 4 && self.flags & POST != 0)) && self.through(d)
    }
    /// Doors are gone through the way they face.
    #[inline]
    fn through(&self, d: usize) -> bool {
        self.flags & DOOR == 0 || d < 4 && (self.flags >> RISES & 1) as usize == d % 2
    }
}

/// From one surface to the next in direction `d`: what it costs and how it is done, if it
/// can be. The rules everyone lives by, whether walking the world or checking a drawing.
/// (Keys, and what stands around where one starts, are the caller's business.)
#[inline]
pub(crate) fn step(me: &Span, t: &Span, d: usize, legs: &Legs) -> Option<(f32, Gait)> {
    if !t.through(d) || t.flags & HOT != 0 || t.flags & FURN != 0 && !legs.squeeze {
        return None;
    }
    // what stands on the far side of the line is as much in the way as what stands on this
    if d < 4 && !legs.squeeze && t.flags >> BAR >> ((d + 2) % 4) & 1 == 1 {
        return None;
    }
    let rise = t.height() - me.height();
    // out of the water one hauls oneself up by the arms
    if rise > if me.flags & DEEP != 0 { legs.haul.max(2.3) } else { legs.haul } || rise < -legs.drop || (d >= 4 && rise.abs() > 0.6) {
        return None;
    }
    // headroom is only measured so far: beyond that it is open sky
    let ceil = |s: &Span| if s.clear >= 31 { s.height() + 9.0 } else { s.height() + s.clear as f32 / 8.0 };
    // nothing may roof the way down
    if rise < -1.2 && me.flags & CLIMB == 0 && ceil(t) < me.height() + 1.2 {
        return None;
    }
    let mut c = if d < 4 { 1.0 } else { 1.414 } + if t.flags & FURN != 0 { 4.0 } else { 0.0 };
    let mut gait = Gait::Walk;
    if t.flags & DEEP != 0 {
        if !legs.swim {
            return None;
        }
        c *= 5.0;
        gait = Gait::Swim;
    } else if t.flags & WET != 0 {
        c *= 2.2;
    }
    // a ladder is no use to whoever has nothing to put on it
    if !legs.rungs && (me.flags | t.flags) & CLIMB != 0 && rise.abs() > 0.62 {
        return None;
    }
    // stairs are taken head on, or side by side with others climbing the same way
    if (me.flags | t.flags) & STAIR != 0 {
        if !legs.stairs {
            return None;
        }
        let along = |s: &Span| s.flags & STAIR == 0 || (s.flags >> RISES & 3) as usize % 2 == d % 2;
        let abreast = me.flags & t.flags & STAIR != 0 && me.flags >> RISES & 3 == t.flags >> RISES & 3 && me.y == t.y;
        if d >= 4 || !(along(me) && along(t) || abreast) {
            return None;
        }
    }
    // the gap must also be tall enough at the threshold between levels
    // (whoever steps down goes under the lintel at the height they came from)
    let gap = ceil(me).min(ceil(t)) - me.height().max(t.height());
    if gap < 1.4 && t.flags & (WET | DEEP) != 0 {
        // nobody swims in under a low roof: one floats, and there is nowhere for the head
        return None;
    }
    if gap < legs.tall {
        if !legs.crawl || gap < 0.86 || gait == Gait::Swim {
            return None;
        }
        if rise.abs() > 0.6 {
            // up into a hole that is a block off the ground, or down out of one: hands on the sill, and in on their belly; if there is room to stand up straight on this side of it
            let out = if rise > 0.0 { me } else { t };
            if d >= 4 || !legs.arms || rise.abs() > legs.haul.min(1.15) || ceil(out) - out.height() < legs.tall || (me.flags | t.flags) & (DEEP | WET | DOOR | STAIR | CLIMB | FURN) != 0 {
                return None;
            }
            gait = if rise > 0.0 { Gait::Climb } else { Gait::Drop };
            c = c * 4.0 + 5.0;
        } else if gap >= stoop(legs.tall) {
            gait = Gait::Crouch;
            c *= 2.0;
        } else {
            gait = Gait::Crawl;
            c *= 4.0;
        }
    } else if rise > 0.62 && (me.flags | t.flags) & STAIR == 0 {
        if !legs.jump && !legs.arms && me.flags & CLIMB == 0 || ceil(me) - me.height() < legs.tall + rise - 0.1 {
            return None;
        }
        gait = if me.flags & (CLIMB | DEEP) != 0 || rise > 1.15 || !legs.jump { Gait::Climb } else { Gait::Jump };
        c += 1.4 * rise.max(1.0).powi(2) * if legs.jump { 1.0 } else { 4.0 };
    } else if rise < -1.2 {
        gait = Gait::Drop;
        c += 1.0 + rise.abs() * 1.6;
    } else if rise.abs() > 0.1 {
        c += 0.12;
    }
    if t.flags & DOOR != 0 {
        if d >= 4 {
            return None;
        }
        c += 0.8;
    }
    Some((c, gait))
}

/// Reached by a drop or a swim: there may be no going back.
const SUNK: u8 = 64;

/// How tall somebody is with their knees bent.
pub fn stoop(tall: f32) -> f32 {
    (tall * 0.74).min(1.4)
}

/// Cached surfaces around whoever is awake.
#[derive(Default)]
pub struct Space {
    spans: FxHashMap<(i32, i32), Arc<Spans>>,
    g: FxHashMap<u64, (f32, u64, u8)>,
    /// did the last search give up, rather than run out of places to go?
    pub spent: bool,
}

fn key(x: i32, y: i32, z: i32) -> u64 {
    (x as u32 as u64 & 0xFFFFFF) << 40 | (z as u32 as u64 & 0xFFFFFF) << 16 | y as u64 & 0xFFFF
}
fn unkey(k: u64) -> (i32, i32, i32) {
    let s = |v: u64| ((v as u32) << 8) as i32 >> 8;
    (s(k >> 40 & 0xFFFFFF), (k & 0xFFFF) as i32, s(k >> 16 & 0xFFFFFF))
}

impl Space {
    /// Surfaces of a column, rebuilt if somebody has been digging.
    pub fn spans(&mut self, store: &Store, cx: i32, cz: i32) -> Option<Arc<Spans>> {
        let c = store.col(cx, cz)?;
        let c = c.read();
        if let Some(s) = self.spans.get(&(cx, cz)) {
            if s.ver == c.ground {
                return Some(s.clone());
            }
        }
        let (x0, z0) = ((cx * 32) as f32, (cz * 32) as f32);
        let mut over = vec![];
        for (dx, dz) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            // whoever is changing the ground next door can be waited for another time
            let Some(n) = store.col(cx + dx, cz + dz) else { continue };
            let Some(n) = n.try_read() else { continue };
            over.extend(n.props.iter().filter(|q| props::DEFS[q.kind as usize].solid && q.pos[0] > x0 - 3.0 && q.pos[0] < x0 + 35.0 && q.pos[2] > z0 - 3.0 && q.pos[2] < z0 + 35.0).map(prop_box).filter(|b| b[3] > x0 - 1.0 && b[0] < x0 + 33.0 && b[5] > z0 - 1.0 && b[2] < z0 + 33.0));
        }
        let s = Arc::new(Spans::build(&c, &over));
        self.spans.insert((cx, cz), s.clone());
        Some(s)
    }
    pub fn forget_far(&mut self, x: f32, z: f32, r: f32) {
        self.spans.retain(|k, _| (k.0 as f32 * 32.0 + 16.0 - x).abs() < r && (k.1 as f32 * 32.0 + 16.0 - z).abs() < r);
    }
    fn here<'a>(&mut self, store: &Store, last: &'a mut Vec<((i32, i32), Option<Arc<Spans>>)>, x: i32, z: i32) -> Option<&'a Arc<Spans>> {
        let k = (x >> 5, z >> 5);
        if let Some(i) = last.iter().position(|e| e.0 == k) {
            return last[i].1.as_ref();
        }
        last.push((k, self.spans(store, k.0, k.1)));
        last.last().and_then(|e| e.1.as_ref())
    }

    /// The surface nearest to a height at some place.
    pub fn stand(&mut self, store: &Store, at: Vec3) -> Option<Span> {
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let s = self.spans(store, x >> 5, z >> 5)?;
        s.at(x, z).iter().filter(|s| s.flags & FURN == 0).min_by(|a, b| (a.height() - at.y).abs().total_cmp(&(b.height() - at.y).abs())).copied()
    }

    /// How much room there is over somebody's feet, metres, wherever a body so broad reaches; nine, if there is nothing over them.
    pub fn room(&mut self, store: &Store, at: Vec3, r: f32) -> f32 {
        let mut out = 9.0f32;
        for (dx, dz) in [(0.0, 0.0), (r, r), (-r, r), (r, -r), (-r, -r)] {
            let (x, z) = ((at.x + dx).floor() as i32, (at.z + dz).floor() as i32);
            let Some(s) = self.spans(store, x >> 5, z >> 5) else { continue };
            // (what they stand on there; and not what is under it, or a ledge that they are only beside)
            if let Some(q) = s.at(x, z).iter().filter(|q| q.flags & FURN == 0 && (q.height() - at.y).abs() < 0.4).min_by(|a, b| (a.height() - at.y).abs().total_cmp(&(b.height() - at.y).abs())) {
                if q.clear < 31 { out = out.min(q.height() + q.clear as f32 / 8.0 - at.y); }
            }
            if r <= 0.0 { break; }
        }
        out
    }

    /// Somewhere free to stand close to a point, on much the same level.
    pub fn beside(&mut self, store: &Store, at: Vec3, reach: i32, mut score: impl FnMut(Vec3) -> f32) -> Option<Vec3> {
        let (x0, z0) = (at.x.floor() as i32, at.z.floor() as i32);
        let mut best: Option<(f32, Vec3)> = None;
        for dz in -reach..=reach {
            for dx in -reach..=reach {
                let (x, z) = (x0 + dx, z0 + dz);
                let Some(s) = self.spans(store, x >> 5, z >> 5) else { continue };
                for q in s.at(x, z) {
                    if q.flags & (FURN | HOT | DEEP | CLIMB) != 0 || q.clear < 13 || (q.height() - at.y).abs() > 1.6 {
                        continue;
                    }
                    let p = Vec3::new(x as f32 + 0.5, q.height(), z as f32 + 0.5);
                    let v = score(p) + (q.height() - at.y).abs() * 0.5;
                    if best.is_none_or(|b| v < b.0) {
                        best = Some((v, p));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Find a way. `ok` is how near is near enough. Returns the best partial way and
    /// whether it arrives.
    pub fn path(&mut self, store: &Store, from: Vec3, to: Vec3, ok: f32, legs: &Legs, most: usize) -> (Vec<Way>, bool) {
        let mut last: Vec<((i32, i32), Option<Arc<Spans>>)> = Vec::with_capacity(16);
        let (mut sx, mut sz) = (from.x.floor() as i32, from.z.floor() as i32);
        // (somebody pressed against a fence shares its square, but is not on top of it)
        let mut aside = false;
        let mut first = self.stand(store, from).filter(|s| (s.height() - from.y).abs() < 0.7);
        if first.is_none() {
            // half off a kerb or squeezed against a table: begin from the nearest sound footing
            if let Some(p) = self.beside(store, from, 1, |q| (q - from).length()) {
                (sx, sz) = (p.x.floor() as i32, p.z.floor() as i32);
                first = self.stand(store, p);
                aside = true;
            }
        }
        if first.is_none() && legs.squeeze {
            first = self.spans(store, sx >> 5, sz >> 5).and_then(|s| s.at(sx, sz).iter().filter(|s| (s.height() - from.y).abs() < 1.3).min_by(|a, b| (a.height() - from.y).abs().total_cmp(&(b.height() - from.y).abs())).copied());
        }
        // balanced on top of a wall: the first thing is to get down off it
        let mut down = false;
        if first.is_none() {
            let mut near: Option<(f32, (i32, i32), Span)> = None;
            for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
                let (x, z) = (from.x.floor() as i32 + dx, from.z.floor() as i32 + dz);
                let Some(sp) = self.spans(store, x >> 5, z >> 5) else { continue };
                for s in sp.at(x, z).iter().filter(|s| s.flags & (FURN | HOT) == 0 && (-4.5..0.6).contains(&(s.height() - from.y)) && s.height() + s.clear as f32 / 8.0 > from.y) {
                    let v = (x as f32 + 0.5 - from.x).hypot(z as f32 + 0.5 - from.z) + (from.y - s.height()).max(0.0) * 0.4;
                    if near.as_ref().is_none_or(|n| v < n.0) {
                        near = Some((v, (x, z), *s));
                    }
                }
            }
            if let Some((_, at, s)) = near {
                (sx, sz) = at;
                first = Some(s);
                down = true;
            }
        }
        let Some(first) = first else { return (vec![], false) };
        let h = |x: i32, y: f32, z: i32| {
            let (dx, dz) = ((x as f32 + 0.5 - to.x).abs(), (z as f32 + 0.5 - to.z).abs());
            let (a, b) = if dx > dz { (dx, dz) } else { (dz, dx) };
            // floors above and below are further than they look
            a + 0.41 * b + (y - to.y).abs() * 1.2
        };
        let mut g = std::mem::take(&mut self.g);
        g.clear();
        let mut open: BinaryHeap<Reverse<(u32, u64)>> = BinaryHeap::with_capacity(512);
        let q = |f: f32| (f * 64.0) as u32;
        let start = key(sx, first.y as i32, sz);
        g.insert(start, (0.0, 0, 0));
        open.push(Reverse((q(h(sx, first.height(), sz)), start)));
        let mut best = (f32::MAX, start);
        let mut done = None;
        let mut n = 0;
        self.spent = false;
        while let Some(Reverse((_, k))) = open.pop() {
            let (cost, from_k, mode) = g[&k];
            if mode & 128 != 0 {
                continue;
            }
            g.insert(k, (cost, from_k, mode | 128));
            let (x, y, z) = unkey(k);
            let Some(sp) = self.here(store, &mut last, x, z).cloned() else { continue };
            let Some(me) = sp.at(x, z).iter().find(|s| s.y as i32 == y).copied() else { continue };
            // half a way is only worth going if one could come back from the end of it
            let sunk = mode & SUNK != 0;
            let left = h(x, me.height(), z);
            if left < best.0 && !(sunk && first.flags & DEEP == 0) {
                best = (left, k);
            }
            let flat = (x as f32 + 0.5 - to.x).hypot(z as f32 + 0.5 - to.z);
            if flat <= ok && (me.height() - to.y).abs() < 1.3 {
                done = Some(k);
                break;
            }
            n += 1;
            if n > most {
                self.spent = true;
                break;
            }
            // up and down a ladder
            if me.flags & CLIMB != 0 {
                for t in sp.at(x, z) {
                    let d = t.y as i32 - y;
                    if d.abs() == 1 {
                        relax(&mut g, &mut open, k, key(x, t.y as i32, z), cost + 1.6, Gait::Climb as u8 | mode & SUNK, q(h(x, t.height(), z)));
                    }
                }
            }
            let mut side = [false; 4];
            for d in 0..8 {
                let (dx, dz) = if d < 4 { DIR[d] } else { [(1, -1), (1, 1), (-1, 1), (-1, -1)][d - 4] };
                // corners are only cut when both sides are open
                if d >= 4 && !([(N, E), (E, S), (S, W), (W, N)][d - 4].0 < 4 && side[[N, E, S, W][d - 4]] && side[[E, S, W, N][d - 4]]) {
                    continue;
                }
                if !me.lets_out(d, legs.squeeze) {
                    continue;
                }
                let (tx, tz) = (x + dx, z + dz);
                let Some(tp) = self.here(store, &mut last, tx, tz).cloned() else { continue };
                for t in tp.at(tx, tz) {
                    if t.flags & LOCKED != 0 && !legs.opens(tx, tz) {
                        continue;
                    }
                    let Some((c, gait)) = step(&me, t, d, legs) else { continue };
                    let rise = t.height() - me.height();
                    // over the edge, then: unless there is a railing on the outside of it, or a
                    // floor (headroom is only measured so far, and a high ceiling is not the sky)
                    if rise < -0.9 {
                        let rail = d < 4 && !legs.squeeze && store.get(tx, me.y as i32, tz).is_some_and(|b| leaves(b) >> ((d + 2) % 4) & 1 == 1);
                        let open = |b: State| overhead(b, false).is_some_and(|h| h >= 1.0);
                        if rail || !(t.y as i32 + 1..=me.y as i32 + 1).all(|y| store.get(tx, y, tz).is_none_or(open)) {
                            continue;
                        }
                    }
                    if d < 4 {
                        side[d] |= rise.abs() <= 0.62 && gait == Gait::Walk && (me.flags | t.flags) & (DOOR | STAIR) == 0;
                    }
                    let sink = if sunk || t.flags & DEEP != 0 || rise < -1.2 && me.flags & CLIMB == 0 || rise > 1.2 { SUNK } else { 0 };
                    relax(&mut g, &mut open, k, key(tx, t.y as i32, tz), cost + c, gait as u8 | sink, q(h(tx, t.height(), tz)));
                }
            }
        }
        if legs.scout {
            self.g = g;
            return (vec![], done.is_some());
        }
        let goal = done.unwrap_or(best.1);
        let mut out = vec![];
        let mut k = goal;
        while k != start {
            let (_, p, m) = g[&k];
            let (x, y, z) = unkey(k);
            let s = self.here(store, &mut last, x, z).and_then(|s| s.at(x, z).iter().find(|s| s.y as i32 == y).copied());
            let Some(s) = s else { break };
            out.push(Way { at: Vec3::new(x as f32 + 0.5, s.height(), z as f32 + 0.5), gait: GAITS[(m & 63) as usize], door: s.flags & DOOR != 0, over: s.flags & FURN != 0 });
            k = p;
        }
        out.reverse();
        self.g = g;
        if aside {
            // clear of whatever they were pressed against, before anything else
            out.insert(0, Way { at: Vec3::new(sx as f32 + 0.5, first.height(), sz as f32 + 0.5), gait: Gait::Walk, door: false, over: false });
            return (out, done.is_some());
        }
        if down {
            // no short cuts from up here
            out.insert(0, Way { at: Vec3::new(sx as f32 + 0.5, first.height(), sz as f32 + 0.5), gait: Gait::Drop, door: false, over: false });
            return (out, done.is_some());
        }
        (self.straighten(store, from, out), done.is_some())
    }

    /// Everywhere one could get to from here on foot, giving up after so many squares (and then
    /// `spent` says so: there was more). None when one is not standing on anything.
    pub fn roam(&mut self, store: &Store, from: Vec3, legs: &Legs, most: usize) -> Option<Vec<(i32, i32, i32)>> {
        self.g.clear();
        self.path(store, from, from + Vec3::X * 4000.0, 0.5, &Legs { scout: true, ..*legs }, most);
        (!self.g.is_empty()).then(|| self.visited().collect())
    }

    /// Everywhere the last search went, as feet positions.
    pub fn visited(&self) -> impl Iterator<Item = (i32, i32, i32)> + '_ {
        self.g.iter().filter(|e| e.1 .2 & 128 != 0).map(|e| unkey(*e.0))
    }

    /// Cut out the steps nobody needs to be told about.
    fn straighten(&mut self, store: &Store, from: Vec3, w: Vec<Way>) -> Vec<Way> {
        if w.len() < 3 {
            return w;
        }
        let plain = |a: &Way| a.gait == Gait::Walk && !a.door && !a.over;
        let mut out = Vec::with_capacity(w.len() / 2);
        let mut at = from;
        let mut i = 0;
        while i < w.len() {
            let mut j = i;
            if plain(&w[i]) {
                let far = (i + 14).min(w.len() - 1);
                let mut k = far;
                while k > i {
                    if w[i..=k].iter().all(plain) && self.clear_walk(store, at, w[k].at) {
                        j = k;
                        break;
                    }
                    k -= 1;
                }
            }
            at = w[j].at;
            out.push(w[j]);
            i = j + 1;
        }
        out
    }

    /// Can someone stroll straight from one point to another?
    pub fn clear_walk(&mut self, store: &Store, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let len = d.x.hypot(d.z);
        if len < 0.01 {
            return d.y.abs() < 0.6;
        }
        let side = Vec3::new(-d.z, 0.0, d.x) / len * 0.32;
        let n = (len / 0.35).ceil() as i32;
        let mut narrow: Vec<Arc<Spans>> = vec![];
        for s in [side, -side] {
            let mut y = a.y;
            let mut last = (i32::MIN, 0);
            for i in 0..=n {
                let p = a + d * (i as f32 / n as f32) + s;
                let c = (p.x.floor() as i32, p.z.floor() as i32);
                if c == last {
                    continue;
                }
                last = c;
                let Some(sp) = self.spans(store, c.0 >> 5, c.1 >> 5) else { return false };
                let Some(q) = sp.at(c.0, c.1).iter().find(|q| (q.height() - y).abs() <= 0.6) else { return false };
                if q.flags & (FURN | HOT | DOOR | WET | DEEP | CLIMB | STAIR) != 0 || q.clear < 14 {
                    return false;
                }
                if q.flags & BARRED != 0 && !narrow.iter().any(|x| Arc::ptr_eq(x, &sp)) {
                    narrow.push(sp.clone());
                }
                y = q.height();
            }
            // the same floor all the way, not the one below
            if (y - b.y).abs() > 0.6 {
                return false;
            }
        }
        // squeezing past something narrow: look at the thing itself
        let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
        let inv = Vec3::new(1.0 / if d.x.abs() < 1e-5 { 1e-5 } else { d.x }, 0.0, 1.0 / if d.z.abs() < 1e-5 { 1e-5 } else { d.z });
        !narrow.iter().flat_map(|s| s.furn.iter()).any(|(q, _)| {
            if q[1] > hi + 1.3 || q[4] < lo + 0.3 {
                return false;
            }
            const M: f32 = GIRTH + 0.03;
            let (x0, x1) = ((q[0] - M - a.x) * inv.x, (q[3] + M - a.x) * inv.x);
            let (z0, z1) = ((q[2] - M - a.z) * inv.z, (q[5] + M - a.z) * inv.z);
            let (t0, t1) = (x0.min(x1).max(z0.min(z1)), x0.max(x1).min(z0.max(z1)));
            t0 < t1 && t1 > 0.0 && t0 < 1.0
        })
    }
}

const GAITS: [Gait; 7] = [Gait::Walk, Gait::Jump, Gait::Drop, Gait::Crouch, Gait::Crawl, Gait::Climb, Gait::Swim];

fn relax(g: &mut FxHashMap<u64, (f32, u64, u8)>, open: &mut BinaryHeap<Reverse<(u32, u64)>>, from: u64, to: u64, cost: f32, mode: u8, h: u32) {
    if let Some(e) = g.get(&to) {
        if e.0 <= cost + 1e-4 {
            return;
        }
    }
    g.insert(to, (cost, from, mode));
    open.push(Reverse(((cost * 64.0) as u32 + h, to)));
}

// ------------------------------------------------------------------ bodies

/// An upright body: feet at the origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bulk {
    pub r: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Touch {
    pub ground: bool,
    pub wall: Vec3,
    pub head: bool,
    /// how much of the body is under water, 0..1
    pub water: f32,
    pub ladder: bool,
    pub hot: bool,
    /// speed at which the ground was met
    pub fell: f32,
    /// what lies underfoot
    pub floor: State,
}

/// Everything solid near a body, gathered once a step.
#[derive(Default)]
pub struct Solid {
    pub b: Vec<[f32; 6]>,
    /// swinging a leg over: fences and low walls are no obstacle just now
    pub over: bool,
    /// thin walls hold as well
    pub sheets: bool,
    /// for whatever only falls: a fence is as high as it is, and no higher
    pub bare: bool,
    tmp: Vec<[f32; 6]>,
}

/// Sides a fence, wall, pane or stair joins to, as the mesher draws them.
pub fn links(s: State, r: &mut Reader, x: i32, y: i32, z: i32) -> u8 {
    if !matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) {
        return 0;
    }
    match meta(s) & 31 {
        shape::STAIR..=10 => {
            let n = DIR.map(|(a, b)| r.get(x + a, y, z + b));
            stair_form(s, |d| n[d])
        }
        shape::WALL | shape::FENCE | shape::PANE => (0..4).fold(0u8, |a, d| a | (joins(s, r.get(x + DIR[d].0, y, z + DIR[d].1)) as u8) << d),
        _ => 0,
    }
}

impl Solid {
    pub fn gather(&mut self, r: &mut Reader, furn: Option<&Arc<Spans>>, lo: Vec3, hi: Vec3) {
        self.b.clear();
        for y in lo.y.floor() as i32 - 1..=hi.y.floor() as i32 {
            for z in lo.z.floor() as i32..=hi.z.floor() as i32 {
                for x in lo.x.floor() as i32..=hi.x.floor() as i32 {
                    let s = r.get(x, y, z);
                    let k = fast()[id(s) as usize].kind;
                    if s == AIR || matches!(k, Kind::Air | Kind::Plant | Kind::Crop | Kind::Liquid | Kind::Torch | Kind::Rail | Kind::Flat | Kind::Vine | Kind::Lantern | Kind::Chain | Kind::Ladder) {
                        continue;
                    }
                    let m = meta(s) & 31;
                    if matches!(k, Kind::Mat | Kind::Glass) && m == shape::CARPET || self.over && low(s) {
                        continue;
                    }
                    // a sheet that lines a wall is nothing to bump into. One with nothing behind it is all the wall there is, but only for
                    // whoever plays: people know where one stands without running into it, and have to get over a railing of them
                    if matches!(k, Kind::Mat | Kind::Glass) && matches!(m, 22..=25 | 28..=31) {
                        let on = leaves(s);
                        if !self.sheets || !(0..4).any(|d| on >> d & 1 == 1 && passable(r.get(x + DIR[d].0, y, z + DIR[d].1))) {
                            continue;
                        }
                    }
                    let c = links(s, r, x, y, z);
                    boxes(s, c, &mut self.tmp);
                    for b in &self.tmp {
                        let (fx, fy, fz) = (x as f32, y as f32, z as f32);
                        self.b.push([b[0] + fx, b[1] + fy, b[2] + fz, b[3] + fx, b[4] + fy, b[5] + fz]);
                    }
                    if low(s) && !self.bare {
                        // nobody hops a fence by accident
                        if let Some(l) = self.b.last_mut() {
                            l[4] += 0.4;
                        }
                    }
                }
            }
        }
        if let Some(f) = furn {
            for (b, _) in &f.furn {
                if b[0] < hi.x && b[3] > lo.x && b[2] < hi.z && b[5] > lo.z && b[1] < hi.y && b[4] > lo.y - 1.0 {
                    self.b.push(*b);
                }
            }
        }
    }
    pub fn hits(&self, p: Vec3, k: Bulk) -> bool {
        self.b.iter().any(|b| overlap(b, p, k))
    }
}
#[inline]
fn overlap(b: &[f32; 6], p: Vec3, k: Bulk) -> bool {
    const E: f32 = 1e-4;
    p.x + k.r > b[0] + E && p.x - k.r < b[3] - E && p.z + k.r > b[2] + E && p.z - k.r < b[5] - E && p.y + k.h > b[1] + E && p.y < b[4] - E
}

/// Is there anything between two places near together that one would have to go round: a wall, a
/// pane, a railing? (Not what is in either of the two squares themselves, and not furniture.)
pub fn parted(r: &mut Reader, a: Vec3, b: Vec3) -> bool {
    let d = b - a;
    let n = (d.length() / 0.12).ceil().max(1.0) as i32;
    let (from, to) = (a.floor().as_ivec3(), b.floor().as_ivec3());
    let mut last = from;
    for i in 0..=n {
        let p = a + d * (i as f32 / n as f32);
        for h in [0.45, 1.25] {
            let c = (p + Vec3::Y * h).floor().as_ivec3();
            let s = r.get(c.x, c.y, c.z);
            if (c.x, c.z) != (from.x, from.z) && (c.x, c.z) != (to.x, to.z) && !passable(s) {
                return true;
            }
            // over a line, there may be a leaf on either side of it
            for (dir, (dx, dz)) in DIR.iter().enumerate() {
                if (c.x - last.x, c.z - last.z) == (*dx, *dz) && (leaves(s) >> ((dir + 2) % 4) & 1 == 1 || leaves(r.get(last.x, c.y, last.z)) >> dir & 1 == 1) {
                    return true;
                }
            }
        }
        last = p.floor().as_ivec3();
    }
    false
}

/// Move a body through the world for one step: walls stop it, low steps lift it.
pub fn slide(sol: &mut Solid, r: &mut Reader, pos: &mut Vec3, vel: &mut Vec3, k: Bulk, dt: f32, step: f32) -> Touch {
    let mut t = Touch::default();
    // whatever one is already inside of does not hold one there
    let at = *pos;
    sol.b.retain(|b| !overlap(b, at, k) || b[4] - at.y < 0.05);
    let was = vel.y;
    let mut d = *vel * dt;
    // vertical first so that walking off a kerb feels like walking
    if d.y != 0.0 {
        let mut y = pos.y + d.y;
        for b in &sol.b {
            if pos.x + k.r > b[0] + 1e-4 && pos.x - k.r < b[3] - 1e-4 && pos.z + k.r > b[2] + 1e-4 && pos.z - k.r < b[5] - 1e-4 {
                if d.y < 0.0 && pos.y >= b[4] - 1e-3 && y < b[4] {
                    y = b[4];
                    t.ground = true;
                } else if d.y > 0.0 && pos.y + k.h <= b[1] + 1e-3 && y + k.h > b[1] {
                    y = b[1] - k.h;
                    t.head = true;
                }
            }
        }
        if t.ground || t.head {
            vel.y = 0.0;
        }
        pos.y = y;
    }
    t.fell = if t.ground { (-was).max(0.0) } else { 0.0 };
    // afloat, there is nothing to step up from, and no need: the knees find the shallows
    let deep = |r: &mut Reader, p: Vec3| fast()[id(r.get(p.x.floor() as i32, (p.y + k.h * 0.35).floor() as i32, p.z.floor() as i32)) as usize].kind == Kind::Liquid;
    let grounded = t.ground || sol.hits(*pos - Vec3::Y * 0.05, k) || step > 0.0 && deep(r, *pos);
    for axis in 0..2 {
        let m = if axis == 0 { Vec3::new(d.x, 0.0, 0.0) } else { Vec3::new(0.0, 0.0, d.z) };
        if m == Vec3::ZERO {
            continue;
        }
        let to = *pos + m;
        if !sol.hits(to, k) {
            *pos = to;
            continue;
        }
        if grounded && step > 0.0 {
            // try the same move from a little higher, then settle back down
            let mut top = 0.0f32;
            for b in &sol.b {
                if overlap(b, to, k) {
                    top = top.max(b[4] - pos.y);
                }
            }
            if top > 0.0 && top <= step && !sol.hits(Vec3::new(pos.x, pos.y + top + 1e-3, pos.z), k) && !sol.hits(Vec3::new(to.x, pos.y + top + 1e-3, to.z), k) {
                *pos = Vec3::new(to.x, pos.y + top, to.z);
                t.ground = true;
                vel.y = vel.y.max(0.0);
                continue;
            }
        }
        // slide up to the obstacle and stop
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..6 {
            let mid = (lo + hi) * 0.5;
            if sol.hits(*pos + m * mid, k) { hi = mid } else { lo = mid }
        }
        *pos += m * lo;
        if axis == 0 {
            t.wall.x = -d.x.signum();
            vel.x = 0.0;
            d.x = 0.0;
        } else {
            t.wall.z = -d.z.signum();
            vel.z = 0.0;
            d.z = 0.0;
        }
    }
    t.ground |= was <= 0.0 && sol.hits(*pos - Vec3::Y * 0.03, k);
    let (x, z) = (pos.x.floor() as i32, pos.z.floor() as i32);
    for i in 0..3 {
        let y = pos.y + k.h * (i as f32 + 0.5) / 3.0;
        let s = r.get(x, y.floor() as i32, z);
        match fast()[id(s) as usize].kind {
            Kind::Liquid => {
                t.water += 0.334;
                t.hot |= id(s) == LAVA;
            }
            Kind::Ladder | Kind::Vine => t.ladder = true,
            _ => t.hot |= id(s) == FIRE,
        }
    }
    let y = (pos.y - 0.05).floor() as i32;
    t.floor = r.get(x, y, z);
    if t.floor == AIR {
        t.floor = r.get(x, y - 1, z);
    }
    t
}

// ------------------------------------------------------------------ rays

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub cell: (i32, i32, i32),
    pub at: Vec3,
    pub normal: Vec3,
    pub dist: f32,
    pub state: State,
}

/// First solid thing along a ray.
pub fn cast(r: &mut Reader, from: Vec3, dir: Vec3, most: f32, water: bool) -> Option<Hit> {
    let dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }
    let mut c = from.floor().as_ivec3();
    let step = dir.signum().as_ivec3();
    let inv = dir.map(|v| if v.abs() < 1e-8 { 1e8 } else { 1.0 / v });
    let next = |p: f32, c: i32, s: i32, i: f32| if s > 0 { (c as f32 + 1.0 - p) * i } else { (c as f32 - p) * i };
    let mut t = Vec3::new(next(from.x, c.x, step.x, inv.x), next(from.y, c.y, step.y, inv.y), next(from.z, c.z, step.z, inv.z)).abs();
    let dt = inv.abs();
    let mut bs = Vec::with_capacity(4);
    let mut at = 0.0;
    while at <= most {
        let s = r.get(c.x, c.y, c.z);
        let k = fast()[id(s) as usize].kind;
        if s != AIR && (water || k != Kind::Liquid) {
            let l = links(s, r, c.x, c.y, c.z);
            boxes(s, l, &mut bs);
            if matches!(k, Kind::Plant | Kind::Crop) {
                bs.push([0.15, 0.0, 0.15, 0.85, 0.8, 0.85]);
            } else if matches!(k, Kind::Liquid) {
                bs.push([0.0, 0.0, 0.0, 1.0, 0.9, 1.0]);
            } else if k == Kind::Vine {
                bs.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
            }
            let mut best: Option<(f32, Vec3)> = None;
            for b in &bs {
                let lo = Vec3::new(b[0], b[1], b[2]) + c.as_vec3();
                let hi = Vec3::new(b[3], b[4], b[5]) + c.as_vec3();
                if let Some((d, n)) = ray_box(from, inv, lo, hi) {
                    if d <= most && best.is_none_or(|b| d < b.0) {
                        best = Some((d, n));
                    }
                }
            }
            if let Some((d, n)) = best {
                return Some(Hit { cell: (c.x, c.y, c.z), at: from + dir * d, normal: n, dist: d, state: s });
            }
        }
        if t.x < t.y && t.x < t.z {
            c.x += step.x;
            at = t.x;
            t.x += dt.x;
        } else if t.y < t.z {
            c.y += step.y;
            at = t.y;
            t.y += dt.y;
        } else {
            c.z += step.z;
            at = t.z;
            t.z += dt.z;
        }
    }
    None
}

/// Distance along a ray to a box, and the side it enters by.
pub fn ray_box(from: Vec3, inv: Vec3, lo: Vec3, hi: Vec3) -> Option<(f32, Vec3)> {
    let a = (lo - from) * inv;
    let b = (hi - from) * inv;
    let (n, f) = (a.min(b), a.max(b));
    let near = n.max_element();
    let far = f.min_element();
    if near > far || far < 0.0 {
        return None;
    }
    let nrm = if near == n.x { Vec3::new(-inv.x.signum(), 0.0, 0.0) } else if near == n.y { Vec3::new(0.0, -inv.y.signum(), 0.0) } else { Vec3::new(0.0, 0.0, -inv.z.signum()) };
    Some((near.max(0.0), nrm))
}

/// How clearly one point can be seen from another: 1 open air, 0 blocked.
pub fn sight(r: &mut Reader, a: Vec3, b: Vec3) -> f32 {
    line(r, a, b, false)
}
/// Would whatever stands at `b` be in a picture taken from `a`? A picture goes through a door of glass or bars, and through water, where
/// eyes are not taken to be so sure.
pub fn shows(r: &mut Reader, a: Vec3, b: Vec3) -> bool {
    line(r, a, b, true) > 0.01
}
fn line(r: &mut Reader, a: Vec3, b: Vec3, drawn: bool) -> f32 {
    let d = b - a;
    let len = d.length();
    if len < 0.3 {
        return 1.0;
    }
    let dir = d / len;
    let mut c = a.floor().as_ivec3();
    let end = b.floor().as_ivec3();
    let step = dir.signum().as_ivec3();
    let inv = dir.map(|v| if v.abs() < 1e-8 { 1e8 } else { 1.0 / v });
    let next = |p: f32, c: i32, s: i32, i: f32| if s > 0 { (c as f32 + 1.0 - p) * i } else { (c as f32 - p) * i };
    let mut t = Vec3::new(next(a.x, c.x, step.x, inv.x), next(a.y, c.y, step.y, inv.y), next(a.z, c.z, step.z, inv.z)).abs();
    let dt = inv.abs();
    let mut v = 1.0f32;
    let mut bs = Vec::new();
    let mut guard = 0;
    while c != end && guard < 220 {
        guard += 1;
        if t.min_element() > len + 1e-4 {
            // (the far end lies on the edge of a cell, and one has come past it on the other side)
            break;
        }
        if t.x < t.y && t.x < t.z {
            c.x += step.x;
            t.x += dt.x;
        } else if t.y < t.z {
            c.y += step.y;
            t.y += dt.y;
        } else {
            c.z += step.z;
            t.z += dt.z;
        }
        let s = r.get(c.x, c.y, c.z);
        if s == AIR {
            continue;
        }
        if full_opaque(s) {
            return 0.0;
        }
        let q = &fast()[id(s) as usize];
        match q.kind {
            Kind::Liquid if drawn => {}
            Kind::Door if drawn && (q.flags & f::CUT != 0 || matches!(id(s), DOOR_GLASS | DOOR_BIO)) => {}
            Kind::Leaves => v *= 0.45,
            Kind::Plant | Kind::Crop => v *= if q.flags & f::COVER != 0 { 0.72 } else { 0.93 },
            Kind::Liquid => v *= 0.7,
            Kind::Mat | Kind::Door | Kind::Model => {
                let l = links(s, r, c.x, c.y, c.z);
                boxes(s, l, &mut bs);
                let hit = bs.iter().any(|b| {
                    let lo = Vec3::new(b[0], b[1], b[2]) + c.as_vec3();
                    let hi = Vec3::new(b[3], b[4], b[5]) + c.as_vec3();
                    ray_box(a, inv, lo, hi).is_some_and(|h| h.0 < len)
                });
                if hit {
                    return 0.0;
                }
            }
            _ => {}
        }
        if v < 0.06 {
            return 0.0;
        }
    }
    v
}

/// Height of whatever a foot at this point would come down on, and its slope.
pub fn footing(r: &mut Reader, x: f32, y: f32, z: f32) -> (f32, Vec3) {
    let (cx, cz) = (x.floor() as i32, z.floor() as i32);
    let (fx, fz) = (x - cx as f32, z - cz as f32);
    let top = (y + 0.62).floor() as i32;
    let mut bs = Vec::new();
    for cy in (top - 3..=top).rev() {
        let s = r.get(cx, cy, cz);
        let k = fast()[id(s) as usize].kind;
        if s == AIR || matches!(k, Kind::Plant | Kind::Crop | Kind::Liquid | Kind::Torch | Kind::Vine | Kind::Lantern | Kind::Chain | Kind::Ladder | Kind::Door) {
            continue;
        }
        let l = links(s, r, cx, cy, cz);
        boxes(s, l, &mut bs);
        let h = bs.iter().filter(|b| fx >= b[0] && fx <= b[3] && fz >= b[2] && fz <= b[5]).map(|b| b[4] + cy as f32).filter(|h| *h <= y + 0.62).fold(f32::MIN, f32::max);
        if h > f32::MIN {
            return (h, Vec3::Y);
        }
    }
    (y - 3.0, Vec3::Y)
}
/// The first floor below a point, however far down that is; and where there is none, the bottom of the world.
pub fn ground(r: &mut Reader, x: f32, mut y: f32, z: f32) -> f32 {
    loop {
        // (for want of anything nearer it says three metres, and then one looks again from there)
        let (h, _) = footing(r, x, y, z);
        if h > y - 2.99 || h < 1.0 {
            return h.max(1.0);
        }
        y = h;
    }
}

/// Change a block and tell everyone who cares that the ground is different.
pub fn put(store: &Store, x: i32, y: i32, z: i32, s: State) -> Option<State> {
    let c = store.col(x >> 5, z >> 5)?;
    let mut c = c.write();
    let old = c.get(x & 31, y, z & 31);
    if old == s {
        return Some(old);
    }
    c.set(x & 31, y, z & 31, s);
    // (a roof is a roof as soon as it is up: the light goes by it, and the cold, and whoever looks whether this is a room)
    if y + 1 >= c.top[((z & 31) << 5 | (x & 31)) as usize] as i32 {
        c.retop(x & 31, z & 31);
    }
    c.version += 1;
    c.edited = true;
    // a door swinging changes nobody's idea of where one can walk
    let swing = id(old) == id(s) && fast()[id(s) as usize].kind == Kind::Door && (meta(old) ^ meta(s)) & !4 == 0;
    if !swing {
        c.ground += 1;
    }
    Some(old)
}

/// Swing a door, both halves of it.
/// Turn the key in a door, both halves of it. True if that changed anything.
pub fn latch(store: &Store, x: i32, y: i32, z: i32, shut: bool) -> bool {
    let Some(s) = store.get(x, y, z).filter(|s| fast()[id(*s) as usize].kind == Kind::Door) else { return false };
    let y0 = if meta(s) & 8 != 0 { y - 1 } else { y };
    let mut did = false;
    for y in [y0, y0 + 1] {
        if let Some(q) = store.get(x, y, z).filter(|q| id(*q) == id(s)) {
            let m = if shut { meta(q) | 16 } else { meta(q) & !16 };
            if m != meta(q) {
                put(store, x, y, z, st(id(q), m));
                did = true;
            }
        }
    }
    did
}
pub fn swing(store: &Store, x: i32, y: i32, z: i32, open: bool) -> bool {
    let Some(s) = store.get(x, y, z) else { return false };
    if fast()[id(s) as usize].kind != Kind::Door || (meta(s) & 4 != 0) == open {
        return false;
    }
    let y0 = if meta(s) & 8 != 0 { y - 1 } else { y };
    for (k, y) in [(0, y0), (8, y0 + 1)] {
        if let Some(q) = store.get(x, y, z).filter(|q| id(*q) == id(s)) {
            let m = meta(q) & !12 | k | if open { 4 } else { 0 };
            put(store, x, y, z, block::st(id(q), m));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Across an empty floor everybody sees everybody, whatever corner of a flagstone they stand on.
    #[test]
    fn nothing_in_the_way_is_nothing_in_the_way() {
        let store = crate::life::ropes::tests::floor();
        let mut r = Reader::new(&store);
        let to = Vec3::new(8.0, 65.0, 5.0);
        for i in 0..2000 {
            let from = Vec3::new(-20.0 + (i % 61) as f32 * 0.93, 65.1 + (i % 7) as f32 * 0.11, -20.0 + (i / 61) as f32 * 1.37);
            assert_eq!(sight(&mut r, from, to), 1.0, "from {from}");
            assert_eq!(sight(&mut r, to, from), 1.0, "to {from}");
        }
        assert_eq!(sight(&mut r, Vec3::new(0.5, 65.0, 0.5), Vec3::new(9.5, 62.0, 0.5)), 0.0, "through the ground");
    }

    /// A walled room of planks with a door, a one-block hole, a stair and a ladder.
    fn yard() -> Store {
        let st = Store::default();
        for cx in 0..2 {
            for cz in 0..2 {
                let mut c = Column::empty(cx, cz);
                for x in 0..32 {
                    for z in 0..32 {
                        for y in 0..10 {
                            c.set(x, y, z, STONE);
                        }
                    }
                }
                st.insert(c);
            }
        }
        for i in 0..20 {
            for y in 10..13 {
                for (x, z) in [(10 + i, 10), (10 + i, 29), (10, 10 + i), (29, 10 + i)] {
                    st.col(x >> 5, z >> 5).expect("made").write().set(x & 31, y, z & 31, OAK);
                }
            }
        }
        st
    }
    fn set(st: &Store, x: i32, y: i32, z: i32, s: State) {
        put(st, x, y, z, s);
    }

    /// What is laid and what is taken away counts at once for whoever stands under it, as if the whole column had been gone over again.
    #[test]
    fn a_roof_is_a_roof_at_once() {
        let st = yard();
        let c = st.col(0, 0).expect("made");
        c.write().rebuild_top();
        let mut r = crate::rng::Rng::new(9);
        let what = [AIR, AIR, OAK, STONE, LEAVES_OAK, GLASS, WATER, block::st(OAK, block::shape::SLAB), block::st(OAK, block::shape::SLAB_TOP), block::st(OAK, block::shape::STAIR + 1)];
        for _ in 0..4000 {
            set(&st, r.below(4) as i32, 4 + r.below(16) as i32, r.below(4) as i32, what[r.below(what.len())]);
        }
        let now = c.read().top.clone();
        c.write().rebuild_top();
        assert!(now == c.read().top, "{:?} and not {:?}", &now[..4], &c.read().top[..4]);
        // a roof, and the roof off again
        for (what, high) in [(OAK, 16), (AIR, 10)] {
            for i in 0..25 {
                set(&st, 20 + i % 5, 15, 20 + i / 5, what);
            }
            assert_eq!(Reader::new(&st).top(22, 22), Some(high));
        }
    }

    /// A landing three metres up, a railing along its edge, and a gap at the far end of it. The
    /// way down is round by the gap, not through the banister; and leaves on the far side of
    /// the line are as shut as leaves on this.
    #[test]
    fn nobody_walks_through_a_railing() {
        for far_side in [false, true] {
            let st = yard();
            let mut sp = Space::default();
            for x in 13..=26 {
                for z in 13..=18 {
                    for y in 10..13 {
                        set(&st, x, y, z, OAK);
                    }
                }
                if x < 26 {
                    let rail = if far_side { block::st(OAK, block::shape::PLATE + N as u16) } else { block::st(OAK, block::shape::PLATE + S as u16) };
                    set(&st, x, 13, if far_side { 19 } else { 18 }, rail);
                }
            }
            let (up, down) = (Vec3::new(18.5, 13.0, 18.5), Vec3::new(18.5, 10.0, 21.5));
            let (w, ok) = sp.path(&st, up, down, 0.5, &Legs::default(), 9000);
            assert!(ok, "there is a way");
            let at = w.windows(2).find(|w| w[0].at.y > 12.5 && w[1].at.y < 12.5).map(|w| w[0].at.x).or(w.first().filter(|w| w.at.y < 12.5).map(|_| 18.5));
            // off the bare end of it, or through the gap; but not where the railing is
            assert!(at.is_some_and(|x| !(14.0..25.0).contains(&x)), "leaving it at {at:?}: {w:?}");
        }
    }

    /// Under a floor five metres up there is a room, and the way into it is not down through
    /// the boards, whatever anybody dares.
    #[test]
    fn a_high_ceiling_is_not_the_sky() {
        let st = yard();
        for x in 14..=24 {
            for z in 14..=24 {
                set(&st, x, 15, z, OAK);
                if x == 14 || z == 14 || x == 24 || z == 24 {
                    for y in 10..15 {
                        set(&st, x, y, z, OAK);
                    }
                }
            }
        }
        // a hatch in the far corner of it
        set(&st, 22, 15, 22, AIR);
        let mut sp = Space::default();
        let (up, down) = (Vec3::new(17.5, 16.0, 17.5), Vec3::new(17.5, 10.0, 17.5));
        let bold = Legs { drop: 7.0, ..Default::default() };
        let (w, ok) = sp.path(&st, up, down, 0.5, &bold, 9000);
        assert!(ok, "down the hatch");
        let hop = w.iter().find(|w| w.gait == Gait::Drop).expect("a drop");
        assert!((hop.at.x - 22.5).abs() < 0.1 && (hop.at.z - 22.5).abs() < 0.1, "through the floor at {hop:?}");
        set(&st, 22, 15, 22, OAK);
        assert!(!sp.path(&st, up, down, 0.5, &bold, 9000).1);
        // nor off the foot of a ladder that goes up from there
        for y in 16..19 {
            set(&st, 15, y, 15, block::st(LADDER, 1));
        }
        assert!(!sp.path(&st, up, down, 0.5, &bold, 9000).1);
    }

    /// The nearest free floor is not on the other side of the window.
    #[test]
    fn a_window_parts_two_places() {
        let st = yard();
        let mut r = Reader::new(&st);
        let (sofa, inside, outside) = (Vec3::new(13.4, 10.0, 11.5), Vec3::new(13.5, 10.0, 13.5), Vec3::new(13.5, 10.0, 9.5));
        assert!(!parted(&mut r, sofa, inside) && parted(&mut r, sofa, outside), "a wall");
        for y in 10..13 {
            set(&st, 13, y, 10, GLASS);
        }
        let mut r = Reader::new(&st);
        assert!(sight(&mut r, sofa + Vec3::Y * 1.3, outside + Vec3::Y * 1.3) > 0.3, "one can see out");
        assert!(parted(&mut r, sofa, outside), "and not walk out");
        for y in 10..13 {
            set(&st, 13, y, 10, AIR);
        }
        assert!(!parted(&mut Reader::new(&st), sofa, outside), "a doorway");
        set(&st, 13, 10, 10, block::st(OAK, block::shape::PLATE + S as u16));
        assert!(parted(&mut Reader::new(&st), sofa, outside), "with a railing across it");
    }

    #[test]
    fn doors_holes_and_ladders() {
        let st = yard();
        let mut sp = Space::default();
        let (out, in_) = (Vec3::new(5.5, 10.0, 20.5), Vec3::new(20.5, 10.0, 20.5));
        let legs = Legs::default();
        assert!(!sp.path(&st, out, in_, 0.5, &legs, 9000).1, "walls hold");
        // a hole one block high
        set(&st, 10, 10, 15, AIR);
        let (w, ok) = sp.path(&st, out, in_, 0.5, &legs, 9000);
        assert!(ok && w.iter().any(|w| w.gait == Gait::Crawl), "{w:?}");
        assert!(!sp.path(&st, out, in_, 0.5, &Legs { crawl: false, ..legs }, 9000).1);
        // a door is worth walking to
        set(&st, 10, 10, 22, block::st(DOOR_OAK, 1));
        set(&st, 10, 11, 22, block::st(DOOR_OAK, 1 | 8));
        let (w, ok) = sp.path(&st, out, in_, 0.5, &legs, 9000);
        assert!(ok && w.iter().any(|w| w.door) && !w.iter().any(|w| w.gait == Gait::Crawl));
        assert!(w.len() < 12, "straightened: {}", w.len());
        // locked, it is the hole again, unless one has the key
        set(&st, 10, 10, 22, block::st(DOOR_OAK, 1 | 16));
        assert!(sp.path(&st, out, in_, 0.5, &legs, 9000).0.iter().any(|w| w.gait == Gait::Crawl));
        assert!(sp.path(&st, out, in_, 0.5, &Legs { key: true, ..legs }, 9000).0.iter().any(|w| w.door));
        // a ladder to a loft
        for x in 14..20 {
            for z in 14..20 {
                set(&st, x, 15, z, OAK);
            }
        }
        for y in 10..16 {
            set(&st, 13, y, 16, block::st(LADDER, 1));
        }
        let (w, ok) = sp.path(&st, in_, Vec3::new(16.5, 16.0, 16.5), 0.5, &legs, 9000);
        assert!(ok && w.iter().any(|w| w.gait == Gait::Climb), "{ok} {w:?}");
    }

    /// A hole that is a block off the ground is a way in for whoever has arms, and room to stand up in front of it; and it is a way out again. Two blocks up it is only a hole.
    #[test]
    fn a_hole_a_block_up() {
        let st = yard();
        let mut sp = Space::default();
        let (out, in_) = (Vec3::new(5.5, 10.0, 20.5), Vec3::new(20.5, 10.0, 20.5));
        let legs = Legs::default();
        set(&st, 10, 11, 15, AIR);
        let (w, ok) = sp.path(&st, out, in_, 0.5, &legs, 9000);
        assert!(ok && w.iter().any(|w| w.gait == Gait::Climb) && w.iter().any(|w| w.gait == Gait::Drop), "{w:?}");
        assert!(sp.path(&st, in_, out, 0.5, &legs, 9000).1, "and out again");
        assert!(!sp.path(&st, out, in_, 0.5, &Legs { arms: false, ..legs }, 9000).1, "with nothing to take hold of the sill with");
        assert!(!sp.path(&st, out, in_, 0.5, &Legs { crawl: false, ..legs }, 9000).1);
        set(&st, 10, 11, 15, OAK);
        set(&st, 10, 12, 15, AIR);
        assert!(!sp.path(&st, out, in_, 0.5, &legs, 9000).1, "two blocks up");
    }

    #[test]
    fn bodies_stop_at_walls_and_climb_kerbs() {
        let st = yard();
        set(&st, 20, 10, 20, SLAB_OAK_TEST);
        let mut r = Reader::new(&st);
        let mut sol = Solid::default();
        let k = Bulk { r: 0.25, h: 1.7 };
        let mut run = |mut p: Vec3, v: Vec3, secs: f32| {
            let mut vel = v;
            let mut t = Touch::default();
            for _ in 0..(secs * 60.0) as i32 {
                vel.x = v.x;
                vel.z = v.z;
                vel.y -= 24.0 / 60.0;
                sol.gather(&mut r, None, p - Vec3::splat(1.0), p + Vec3::new(1.0, 3.0, 1.0));
                t = slide(&mut sol, &mut r, &mut p, &mut vel, k, 1.0 / 60.0, 0.6);
            }
            (p, t)
        };
        let (p, t) = run(Vec3::new(25.5, 10.0, 20.5), Vec3::new(6.0, 0.0, 0.0), 2.0);
        assert!((p.x - (29.0 - 0.25)).abs() < 0.02 && t.wall.x < 0.0 && t.ground, "{p} {t:?}");
        let (p, _) = run(Vec3::new(20.5, 14.0, 20.5), Vec3::ZERO, 1.5);
        assert!((p.y - 10.5).abs() < 0.01, "stands on the slab: {p}");
        let (p, _) = run(Vec3::new(18.5, 10.0, 20.5), Vec3::new(2.0, 0.0, 0.0), 1.0);
        assert!((p.y - 10.5).abs() < 0.01 && p.x > 20.0, "walked up onto it: {p}");
        // falling fast never tunnels
        let (p, _) = run(Vec3::new(15.5, 60.0, 15.5), Vec3::new(0.0, -90.0, 0.0), 1.0);
        assert!((p.y - 10.0).abs() < 0.01);
    }
    const SLAB_OAK_TEST: State = OAK | shape::SLAB << 10;

    #[test]
    fn seeing_through_windows_not_walls() {
        let st = yard();
        let mut r = Reader::new(&st);
        let (a, b) = (Vec3::new(5.5, 11.6, 20.5), Vec3::new(20.5, 11.6, 20.5));
        assert_eq!(sight(&mut r, a, b), 0.0);
        set(&st, 10, 11, 20, GLASS);
        assert!(sight(&mut r, a, b) > 0.9);
        set(&st, 14, 11, 20, LEAVES_OAK);
        let v = sight(&mut r, a, b);
        assert!(v > 0.2 && v < 0.6);
        let h = cast(&mut r, a, Vec3::X, 30.0, false).expect("glass is solid");
        assert_eq!(h.cell, (10, 11, 20));
        assert!((h.dist - 4.5).abs() < 0.01 && h.normal.x < -0.5);
    }

    /// On flat ground, by itself: the building, its lot, and somewhere in the street before its door.
    fn stood_by_itself(a: u16, c: u8) -> (Store, crate::civ::town::Lot, crate::civ::place::Placed, Vec3) {
        use crate::civ::{arch, canvas::Stand, place::Placed, plan, town};
        const G: i32 = 80;
        let d = &arch::ARCHES[a as usize];
        let o = plan::Order { arch: a, culture: c, tier: (d.tier.0 + d.tier.1) / 2, seed: 40 + a as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
        let p = plan::build(&o);
        let stand = Stand { x: 40, y: G, z: 40, rot: 0, w: p.c.w, d: p.c.d };
        let lot = town::inspect(&o, stand);
        let st = Store::default();
        let (nx, nz) = ((40 + p.c.w) / 32 + 1, (40 + p.c.d) / 32 + 1);
        let placed = Placed { stand, plan: Arc::new(p) };
        for (cx, cz) in (0..=nx).flat_map(|x| (0..=nz).map(move |z| (x, z))) {
            let mut col = Column::empty(cx, cz);
            for i in 0..1024 {
                for y in 0..=G {
                    col.set(i & 31, y, i >> 5, if y == G { GRASS } else { DIRT });
                }
            }
            placed.stamp(&mut col);
            st.insert(col);
        }
        let out = Vec3::new(lot.entry[0] as f32 + 0.5, G as f32 + 1.0, 37.5);
        (st, lot, placed, out)
    }

    /// Nobody finds a desk on the twentieth floor by trying every square of nineteen. Whoever goes by what is known of the house gets there with as much patience as anybody has
    /// in the street, and out again.
    #[test]
    fn one_finds_the_way_about_a_large_house() {
        use crate::civ::{arch, town};
        let jobs: Vec<(u16, u8)> = (0..arch::COUNT as u16).filter(|a| { let q = &arch::ARCHES[*a as usize]; q.cat != arch::Cat::Husk && q.w.0 as i32 * q.d.0 as i32 > 700 && !crate::civ::own::great::is_great(*a) }).filter_map(|a| (0..9u8).find(|c| arch::builds(*c, a)).map(|c| (a, c))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let sum = parking_lot::Mutex::new((0, 0, 0, vec![]));
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| loop {
                    let Some((a, c)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).copied() else { return };
                    let (st, lot, placed, out) = stood_by_itself(a, c);
                    if !lot.vast() { continue }
                    let g = placed.plan.guide();
                    let mut sp = Space::default();
                    let legs = Legs { key: true, drop: 1.2, ..Default::default() };
                    let spots: Vec<_> = lot.spots.iter().filter(|q| !matches!(q.what, town::SpotKind::Seat) && !matches!(q.room, "cell" | "cells")).collect();
                    let (mut n, mut ok, mut why) = (0, 0, String::new());
                    for q in spots.iter().step_by((spots.len() / 24).max(1)) {
                        n += 1;
                        let to = Vec3::from(q.at);
                        let inside = |p: Vec3| [p.x - 40.0, p.y - 80.0, p.z - 40.0];
                        let world = |p: [f32; 3]| Vec3::new(p[0] + 40.0, p[1] + 80.0, p[2] + 40.0);
                        let Some(way) = g.way(None, Some(inside(to))) else { why = format!("no way is known to {} at {:?}", q.room, inside(to)); continue };
                        let mut at = out;
                        let mut good = true;
                        for (p, near, most) in way.iter().map(|p| (world(*p), 0.9, 4500)).chain([(to, 1.7, 9000)]) {
                            let (w, there) = sp.path(&st, at, p, near, &legs, most);
                            if !there { good = false; why = format!("{} at {:?}: from {:?} to {:?}, one of {}", q.room, inside(to), inside(at), inside(p), way.len()); break }
                            at = w.last().map_or(at, |w| w.at);
                        }
                        // and home again
                        let back = g.way(Some(inside(to)), None).map_or(0, |v| v.len());
                        ok += (good && (back + 2 >= way.len())) as i32;
                    }
                    let mut s = sum.lock();
                    s.0 += 1;
                    s.1 += n;
                    s.2 += ok;
                    if ok < n { s.3.push(format!("{} {ok} of {n}: {why}", arch::ARCHES[a as usize].name)); }
                });
            }
        });
        let (houses, n, ok, bad) = sum.into_inner();
        eprintln!("{houses} large houses; {ok} of {n} found; trouble in {bad:#?}");
        assert!(houses > 30 && ok as f32 > n as f32 * 0.985, "{ok} of {n}: {bad:#?}");
    }

    /// Every kind of building, stood on flat ground and walked through from the street.
    #[test]
    fn people_can_reach_their_beds_and_benches() {
        use crate::civ::{arch, town};
        let jobs: Vec<(u16, u8)> = (0..arch::COUNT as u16).filter(|a| arch::ARCHES[*a as usize].cat != arch::Cat::Husk && *a != arch::RUIN).filter_map(|a| (0..9u8).map(|c| ((c as u16 + a) % 9) as u8).find(|c| arch::builds(*c, a)).map(|c| (a, c))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let sum = parking_lot::Mutex::new((0, 0, vec![]));
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| loop {
                    let Some((a, c)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).copied() else { return };
                    let d = &arch::ARCHES[a as usize];
                    let (st, lot, _, out) = stood_by_itself(a, c);
                    let mut sp = Space::default();
                    sp.path(&st, out, Vec3::new(9999.0, 0.0, 9999.0), -1.0, &Legs { key: true, drop: 1.2, ..Default::default() }, 2_000_000);
                    let seen: rustc_hash::FxHashSet<(i32, i32, i32)> = sp.visited().collect();
                    for q in &lot.spots {
                        if matches!(q.what, town::SpotKind::Seat) || matches!(q.room, "cell" | "cells") {
                            continue;
                        }
                        let at = Vec3::from(q.at).floor().as_ivec3();
                        let got = (-1..=1).any(|y| (-1..=1).any(|x| (-1..=1).any(|z| seen.contains(&(at.x + x, at.y + y, at.z + z)))));
                        let mut s = sum.lock();
                        s.0 += 1;
                        s.1 += got as i32;
                        if !got && !s.2.contains(&d.name) {
                            s.2.push(d.name);
                        }
                    }
                });
            }
        });
        let (n, ok, bad) = sum.into_inner();
        eprintln!("{ok}/{n} beds and benches reachable; trouble in {bad:?}");
        assert!(ok as f32 > n as f32 * 0.975);
    }
}
