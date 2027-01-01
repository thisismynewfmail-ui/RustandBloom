//! Walls, as one sees them from the street.
//!
//! Whoever draws a front draws it as if he stood before it: `u` runs along the wall, `y` up, and `out` toward whoever is
//! looking. Nought is the wall itself, one the row of cells before it, where everything goes that stands out from it: posts,
//! sills, shutters, brackets, cornices. A state is given as it would look on a wall that faces north and is turned with the
//! wall (`canvas::rotate`), so that no front has to be drawn four times.

use super::Build;
use crate::civ::canvas::{rotate, KEEP};
use crate::world::block::*;

/// Which way `u` runs on a wall facing N E S W.
const ALONG: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// A straight stretch of outer wall, one storey high.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// the wall at the beginning of it
    pub x: i32,
    pub z: i32,
    pub dir: usize,
    pub len: i32,
    pub f: i32,
    /// the floor it stands on, and the one above it
    pub lo: i32,
    pub hi: i32,
    /// does the wall go round a corner there, at the beginning and at the end, or does it run into another
    pub ends: (bool, bool),
    /// people come in by it
    pub front: bool,
    /// there is a street before it
    pub street: bool,
    /// nothing stands on it but the roof
    pub last: bool,
}
impl Face {
    pub fn at(&self, u: i32, out: i32) -> (i32, i32) {
        let (a, o) = (ALONG[self.dir], DIR[self.dir]);
        (self.x + a.0 * u + o.0 * out, self.z + a.1 * u + o.1 * out)
    }
    /// How high it is inside.
    pub fn high(&self) -> i32 {
        self.hi - self.lo - 1
    }
    pub fn mid(&self) -> i32 {
        self.len / 2
    }
}

// What a thing looks like on a wall that faces north.

/// An eighth of a block thick, on the wall.
pub fn flat(m: Id) -> State {
    st(m, shape::PLATE + S as u16)
}
/// Half a block thick, on the wall.
pub fn half(m: Id) -> State {
    st(m, shape::PANEL + S as u16)
}
/// Carries something: full above, and only half as deep below.
pub fn corbel(m: Id) -> State {
    st(m, shape::STAIR_TOP + S as u16)
}
/// Sheds the rain: full at the wall, and half as high before it.
pub fn slope(m: Id) -> State {
    st(m, shape::STAIR + S as u16)
}
/// A thin leaf at the outer edge of the cell: railings.
pub fn lip(m: Id) -> State {
    st(m, shape::PLATE + N as u16)
}
/// The upper half of it, the lower half, a thin leaf on top and one at the bottom.
pub fn shelf(m: Id) -> State {
    st(m, shape::SLAB_TOP)
}
pub fn low(m: Id) -> State {
    st(m, shape::SLAB)
}
pub fn sill(m: Id) -> State {
    st(m, shape::CEIL)
}
pub fn sheet(m: Id) -> State {
    st(m, shape::CARPET)
}
/// A beam along the wall, and one that comes out of it.
pub fn beam(m: Id) -> State {
    st(m, shape::BEAM_X)
}
pub fn joist(m: Id) -> State {
    st(m, shape::BEAM_Z)
}
pub fn post(m: Id) -> State {
    st(m, shape::POST)
}
/// Glass, set back half a block in the wall.
pub fn pane(m: Id) -> State {
    st(m, shape::PANEL + S as u16)
}
/// The thin leaf on one end of the cell: what goes back to the wall beside a railing. `E` is the far end.
pub fn cheek(m: Id, d: usize) -> State {
    st(m, shape::PLATE + d as u16)
}
/// A step that climbs to one side.
pub fn stair(m: Id, d: usize) -> State {
    st(m, shape::STAIR + d as u16)
}
pub fn under(m: Id, d: usize) -> State {
    st(m, shape::STAIR_TOP + d as u16)
}

/// Openings along a wall so long, each `bay` wide with a `pier` between and at least `edge` at either end: where each
/// begins and how wide it is. The same read from either end; whatever is left over goes where it is least seen.
pub fn rhythm(len: i32, bay: i32, pier: i32, edge: i32) -> Vec<(i32, i32)> {
    let room = len - edge * 2;
    if room < 1 {
        return if len >= 3 { vec![(1, len - 2)] } else { vec![] };
    }
    let bay = bay.clamp(1, room);
    let n = ((room + pier) / (bay + pier)).max(1);
    let (mut pier, mut edge) = (pier, edge);
    let mut rest = room - n * bay - (n - 1) * pier;
    while n > 1 && rest >= n - 1 && pier < 3 {
        pier += 1;
        rest -= n - 1;
    }
    edge += rest / 2;
    let odd = rest % 2;
    let mut v = vec![];
    let mut u = edge;
    for i in 0..n {
        let mid = n % 2 == 1 && i == n / 2;
        let w = bay + if mid { odd } else { 0 };
        v.push((u, w));
        u += w + pier + if n % 2 == 0 && i + 1 == n / 2 { odd } else { 0 };
    }
    v
}

impl Build<'_> {
    /// All the walls of a storey that have the open air before them.
    pub fn faces(&self, f: i32) -> Vec<Face> {
        let sh = &self.sh;
        let (w, d) = (self.k.w, self.k.d);
        let mut v: Vec<Face> = vec![];
        for dir in 0..4usize {
            let (o, a) = (DIR[dir], ALONG[dir]);
            let on = |x: i32, z: i32| sh.mask(f, x, z) && !sh.mask(f, x + o.0, z + o.1);
            for z in 0..d {
                for x in 0..w {
                    // (only where one begins)
                    if !on(x, z) || on(x - a.0, z - a.1) {
                        continue;
                    }
                    let mut len = 1;
                    while on(x + a.0 * len, z + a.1 * len) {
                        len += 1;
                    }
                    let end = |u: i32| !sh.mask(f, x + a.0 * u, z + a.1 * u);
                    let top = (0..len).all(|u| !sh.mask(f + 1, x + a.0 * u, z + a.1 * u));
                    v.push(Face {
                        x, z, dir, len, f, lo: sh.ys[f as usize], hi: sh.ys[f as usize + 1], ends: (end(-1), end(len)),
                        front: false, street: self.streets[dir], last: top,
                    });
                }
            }
        }
        // the way in is in the longest of those that look on the street, and of two alike in the one nearer to it
        if f == 0 {
            if let Some(i) = (0..v.len()).filter(|i| v[*i].dir == N).max_by_key(|i| v[*i].len.min(9) * 100 - v[*i].z * 9 + v[*i].len) {
                v[i].front = true;
            }
        }
        v
    }

    /// Is this cell outside the house, at that height? (Under an upper storey that leans out it is.)
    pub fn outside(&self, x: i32, y: i32, z: i32) -> bool {
        let ys = &self.sh.ys;
        let n = self.sh.storeys();
        if y <= ys[0] {
            return !self.sh.mask(0, x, z);
        }
        let f = (0..n).find(|f| y <= ys[*f as usize + 1]).unwrap_or(n);
        // (a floor belongs to the storey under it and to the one on it)
        !(f < n && self.sh.mask(f, x, z)) && !(f + 1 < n && y == ys[f as usize + 1] && self.sh.mask(f + 1, x, z))
    }

    pub fn see(&self, q: &Face, u: i32, y: i32, out: i32) -> State {
        let (x, z) = q.at(u, out);
        self.k.c.get(x, y, z)
    }
    /// Whatever is there already, this is there now.
    pub fn put(&mut self, q: &Face, u: i32, y: i32, out: i32, s: State) {
        let (x, z) = q.at(u, out);
        self.k.c.put(x, y, z, rotate(s, q.dir as u8));
    }
    /// The wall itself.
    pub fn wall(&mut self, q: &Face, u: i32, y: i32, s: State) {
        self.put(q, u, y, 0, s);
    }
    /// Something before the wall, where there is nothing yet and it is out of doors.
    pub fn on(&mut self, q: &Face, u: i32, y: i32, s: State) -> bool {
        self.off(q, u, y, 1, s)
    }
    /// The same so many cells out.
    pub fn off(&mut self, q: &Face, u: i32, y: i32, out: i32, s: State) -> bool {
        let (x, z) = q.at(u, out);
        let free = self.k.c.inside(x, y, z) && matches!(self.k.c.get(x, y, z), KEEP | AIR) && self.outside(x, y, z);
        if free {
            self.k.c.put(x, y, z, rotate(s, q.dir as u8));
        }
        free
    }
    /// And there is nothing before the wall any more.
    pub fn bare(&mut self, q: &Face, u: i32, y: i32, out: i32) {
        let (x, z) = q.at(u, out);
        if self.outside(x, y, z) && self.k.c.inside(x, y, z) {
            self.k.c.put(x, y, z, AIR);
        }
    }
    /// Is there room before the wall, so many cells of it, to let something stand out?
    pub fn room_before(&self, q: &Face, u0: i32, u1: i32, y: i32, out: i32) -> bool {
        (u0..=u1).all(|u| { let (x, z) = q.at(u, out); self.k.c.inside(x, y, z) && matches!(self.k.c.get(x, y, z), KEEP | AIR) && self.outside(x, y, z) })
    }
    /// A course along the whole of a wall, in front of it. What is thicker than a leaf goes round the corners.
    pub fn course(&mut self, q: &Face, y: i32, s: State) {
        let round = meta(s) & 31 <= 10;
        let from = if q.ends.0 && round { -1 } else { 0 };
        let to = if q.ends.1 && round { q.len } else { q.len - 1 };
        for u in from..=to {
            self.off(q, u, y, 1, s);
        }
    }
    /// A window: glass set back in the wall, from `y0` to `y1`.
    pub fn glaze(&mut self, q: &Face, u: i32, w: i32, y0: i32, y1: i32, m: Id) {
        for y in y0..=y1 {
            for k in u..u + w {
                self.wall(q, k, y, pane(m));
            }
        }
    }
    /// Shutters on both sides of an opening, if there is a wall for them.
    pub fn shutters(&mut self, q: &Face, u: i32, w: i32, y0: i32, y1: i32, m: Id) {
        if m == AIR {
            return;
        }
        for k in [u - 1, u + w] {
            if k >= 0 && k < q.len && (y0..=y1).all(|y| self.solid(q, k, y)) {
                for y in y0..=y1 {
                    self.on(q, k, y, flat(m));
                }
            }
        }
    }
    /// Is there a wall there, and not a window?
    pub fn solid(&self, q: &Face, u: i32, y: i32) -> bool {
        let s = self.see(q, u, y, 0);
        s != KEEP && full_opaque(s)
    }
    /// A railing round a balcony `w` wide and `out` deep whose floor is at `y`.
    pub fn balcony(&mut self, q: &Face, u: i32, w: i32, y: i32, out: i32, floor: Id, rail: Id) {
        for o in 1..=out {
            for k in u..u + w {
                self.off(q, k, y, o, shelf(floor));
                let edge = o == out;
                let s = match (edge, k == u, k == u + w - 1) {
                    (true, true, true) => lip(rail),
                    (true, true, _) => st(rail, shape::PLATE_L + W as u16),
                    (true, _, true) => st(rail, shape::PLATE_L + N as u16),
                    (true, ..) => lip(rail),
                    (_, true, _) => cheek(rail, W),
                    (_, _, true) => cheek(rail, E),
                    _ => AIR,
                };
                self.bare(q, k, y + 1, o);
                self.bare(q, k, y + 2, o);
                if s != AIR {
                    self.off(q, k, y + 1, o, s);
                }
            }
        }
        for k in [u, u + w - 1] {
            self.off(q, k, y - 1, 1, corbel(floor));
        }
    }
    /// A door in the wall, `high` blocks of it a door and what is over that glass or wall: its foot at the floor. Says whether
    /// it could be hung.
    pub fn door(&mut self, q: &Face, u: i32, m: Id) {
        self.wall(q, u, q.lo + 1, st(m, N as u16));
        self.wall(q, u, q.lo + 2, st(m, N as u16 | 8));
        let (x, z) = q.at(u, 0);
        self.sh.doors.push((x, z, q.dir));
        for y in q.lo + 1..=q.lo + 3 {
            self.bare(q, u, y, 1);
        }
        self.threshold(q, u, 1);
        if q.dir == N && q.front && !self.entered {
            self.entered = true;
            let (x, z) = q.at(u, 1);
            self.k.c.marks.retain(|m| m.kind != crate::civ::canvas::MarkKind::Entry);
            self.k.c.mark(crate::civ::canvas::MarkKind::Entry, x, q.lo + 1, z, N);
        }
    }
    /// Steps down to the street before a door, `w` wide, or just the flags if it is level with that.
    pub fn threshold(&mut self, q: &Face, u: i32, w: i32) {
        let base = self.m.base;
        for o in 1..=3 {
            let drop = q.lo - o + 1;
            for k in u..u + w {
                let (x, z) = q.at(k, o);
                if !self.k.c.inside(x, 1, z) || !self.outside(x, 1, z) {
                    continue;
                }
                if drop >= 1 {
                    self.put(q, k, drop, o, slope(base));
                    for y in 0..drop {
                        self.put(q, k, y, o, base);
                    }
                    for y in drop + 1..=drop + 3 {
                        self.bare(q, k, y, o);
                    }
                }
            }
        }
    }
}

/// The pictures a people has for the ground floor on the street.
pub struct Fronts {
    pub shop: super::art::Art,
    pub house: super::art::Art,
    /// where nobody is to look in
    pub shut: super::art::Art,
}

impl Build<'_> {
    /// The side people come in by, whatever sort of a place it is. Says where along it the door is.
    pub fn way_in(&mut self, q: &Face, v: &[(i32, i32)], a: &Fronts) -> i32 {
        use crate::civ::shell::Front;
        let tongue = super::tongue_of(self.k.o.culture);
        let front = self.sh.front;
        let mid = q.mid();
        match front {
            Front::Grand if q.len >= 7 => {
                for (u, w) in v {
                    self.bay(q, *u, *w, if self.sh.sealed { a.shut } else { a.house });
                }
                tongue.portal(self, q);
                return mid;
            }
            Front::Open | Front::Bay => {
                // wide enough for a cart: a shed stands open from post to post, a workshop has two leaves that are folded back
                let wide = if front == Front::Open { q.len - 2 } else { (q.len - 4).clamp(2, 5) };
                let high = q.high().min(if front == Front::Open { 5 } else { 4 });
                let u0 = (q.len - wide) / 2;
                let m = self.m;
                if front == Front::Bay {
                    for (u, w) in v.iter().filter(|(u, w)| u + w <= u0 - 1 || *u > u0 + wide) {
                        self.bay(q, *u, *w, a.shut);
                    }
                }
                for u in u0..u0 + wide {
                    for y in q.lo + 1..=q.lo + high {
                        self.wall(q, u, y, AIR);
                        self.bare(q, u, y, 1);
                    }
                    if high < q.high() {
                        self.wall(q, u, q.lo + high + 1, m.frame);
                    }
                }
                if front == Front::Bay {
                    for (u, s) in [(u0 - 1, W), (u0 + wide, E)] {
                        for y in q.lo + 1..=q.lo + high {
                            self.wall(q, u, y, m.frame);
                            // the leaf stands against the wall beside the opening
                            let k = if s == W { u - 1 } else { u + 1 };
                            if (0..q.len).contains(&k) {
                                self.off(q, k, y, 1, flat(m.trim));
                            }
                        }
                    }
                } else {
                    for u in (u0 - 1..=u0 + wide).step_by(1).filter(|u| (u - u0 + 1) % 4 == 0 || *u == u0 - 1 || *u == u0 + wide) {
                        if (u - mid).abs() > 1 {
                            for y in q.lo + 1..q.hi {
                                self.wall(q, u, y, m.frame);
                            }
                        }
                    }
                }
                let (x, z) = q.at(mid, 0);
                self.sh.doors.push((x, z, q.dir));
                self.entered = true;
                let (x, z) = q.at(mid, 1);
                self.k.c.mark(crate::civ::canvas::MarkKind::Entry, x, q.lo + 1, z, N);
                return mid;
            }
            _ => {}
        }
        // a door in one of the bays, and not often in the middle one
        let n = v.len().max(1);
        // (whoever has drawn one bay narrower than the rest has drawn it for the door)
        let least = v.iter().map(|q| q.1).min().unwrap_or(1);
        let only = v.iter().filter(|q| q.1 == least).count() == 1 && n > 1 && least <= 2;
        let k = if only { v.iter().position(|q| q.1 == least).unwrap_or(0) } else { match self.g.one(super::gene::Of::Whim, 3) { 0 => 0, 1 => n / 2, _ => n - 1 } };
        for (i, (u, w)) in v.iter().enumerate() {
            if i != k {
                self.bay(q, *u, *w, if self.sh.sealed { a.shut } else if front == Front::Shop { a.shop } else { a.house });
                if front != Front::Shop && !self.sh.sealed {
                    self.shutters(q, *u, *w, q.lo + 2, q.lo + 3, self.m.shutter);
                }
            }
        }
        let (u, w) = v.get(k).copied().unwrap_or((mid, 1));
        let d = u + (w - 1) / 2;
        tongue.doorway(self, q, d, u, w);
        d
    }

    /// Steps, columns and a pediment: what a portal is to somebody who has never thought about it.
    pub fn temple_front(&mut self, q: &Face) {
        let m = self.m;
        let mid = q.mid();
        let half = if q.len >= 13 { 3 } else { 2 };
        let high = q.high();
        for u in mid - half..=mid + half {
            for y in q.lo + 1..q.hi {
                self.bare(q, u, y, 1);
                self.wall(q, u, y, if (u - mid).abs() <= 1 { m.accent } else { m.wall });
            }
            self.off(q, u, q.hi, 1, m.trim);
            let rise = half - (u - mid).abs();
            for k in 0..=rise {
                let s = if k < rise { m.trim } else if u == mid { low(m.trim) } else { stair(m.trim, if u < mid { E } else { W }) };
                self.off(q, u, q.hi + 1 + k, 1, s);
            }
        }
        for u in [mid - half, mid + half] {
            for y in q.lo + 1..q.hi {
                self.off(q, u, y, 1, post(m.frame));
            }
        }
        for u in [mid - 1, mid] {
            self.wall(q, u, q.lo + 3, pane(m.glass));
            if high > 3 {
                self.wall(q, u, q.lo + 4, m.trim);
            }
        }
        self.door(q, mid, m.door);
        self.door(q, mid - 1, m.door);
        for u in [mid - 2, mid + 1] {
            self.off(q, u, q.lo + 3, 1, m.lamp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rhythm_reads_the_same_both_ways() {
        for len in 1..60 {
            for bay in 1..6 {
                for pier in 1..4 {
                    for edge in 0..3 {
                        let v = rhythm(len, bay, pier, edge);
                        let mut last = -1;
                        for (u, w) in &v {
                            assert!(*w >= 1 && *u >= 0 && u + w <= len && *u > last, "{len} {bay} {pier} {edge}: {v:?}");
                            last = u + w;
                        }
                        let back: Vec<_> = v.iter().rev().map(|(u, w)| (len - u - w, *w)).collect();
                        // (one cell to one side, where there is no middle to put it in)
                        assert!(v.iter().zip(&back).all(|(a, b)| (a.0 - b.0).abs() <= 1 && a.1 == b.1), "{len} {bay} {pier} {edge}: {v:?}");
                    }
                }
            }
        }
    }
}
