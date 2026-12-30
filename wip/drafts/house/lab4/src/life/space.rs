//! Where bodies can be: collision, sight lines and finding the way.
//!
//! Every loaded column is boiled down to its walkable surfaces ("spans"), so a search
//! through a town, its stairwells and its crawl spaces touches almost no block data.

use crate::world::block::{self, *};
use crate::world::props;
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
    /// the cell the feet are in
    pub y: u8,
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

/// Box around a piece of furniture as it stands.
pub fn prop_box(q: &props::Prop) -> [f32; 6] {
    let d = &props::DEFS[q.kind as usize];
    let (mut w, h, mut l) = (d.size[0] / 32.0, d.size[1] / 32.0, d.size[2] / 32.0);
    let (s, c) = q.yaw.sin_cos();
    (w, l) = (w * c.abs() + l * s.abs(), w * s.abs() + l * c.abs());
    [q.pos[0] - w * 0.5, q.pos[1], q.pos[2] - l * 0.5, q.pos[0] + w * 0.5, q.pos[1] + h, q.pos[2] + l * 0.5]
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
                v.push(Span { y: cell as u8, lift: ((top - cell).max(0.0) * 16.0) as u8, clear: clear.min(31) as u8, flags });
            }
        } else if matches!(fast()[id(s) as usize].kind, Kind::Ladder | Kind::Vine) {
            // hanging on a ladder with nothing underfoot
            let clear = (0..3).take_while(|d| overhead(get(y + d), false).is_some_and(|h| h >= 1.0)).count() as u8 * 8;
            if clear >= 8 {
                v.push(Span { y: y as u8, lift: 0, clear: clear.min(31), flags: CLIMB });
            }
        } else if low(below) {
            // the top of a fence or a garden wall. Nobody stands there, but like a table it
            // can be got over by whoever has no other way
            let clear = (0..3).take_while(|d| overhead(get(y + d), false).is_some_and(|h| h >= 1.0)).count() as u8 * 8;
            if clear >= 8 {
                v.push(Span { y: y as u8, lift: 0, clear, flags: FURN });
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
        if gap >= stoop(legs.tall) {
            gait = Gait::Crouch;
            c *= 2.0;
        } else {
            gait = Gait::Crawl;
            c *= 4.0;
        }
        if rise.abs() > 0.6 {
            return None;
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

const HEIGHT: i32 = 256;
pub fn stoop(tall: f32) -> f32 {
    (tall * 0.74).min(1.4)
}
