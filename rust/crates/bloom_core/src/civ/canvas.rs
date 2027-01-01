//! A block drawing board for one structure, in its own coordinates.
//!
//! The front faces -z and stands on the ground at y = 0. Finished drawings are
//! turned and set down in the world without being redrawn.

use crate::world::block::*;
use crate::world::props::{self, Prop};
use serde::{Deserialize, Serialize};

/// Untouched: whatever the ground has here stays.
pub const KEEP: State = u16::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum MarkKind {
    /// Way in from the street.
    Entry,
    /// Chimney or stack that smokes while the place is in use.
    Smoke,
    /// Written sign over the door.
    Sign,
    /// Turning sails, wheels and drums; the number picks the machine.
    Machine(u8),
    /// Where somebody would stand to be seen: stages, pulpits, plinths.
    Focus,
    /// Water that should flow from here.
    Spout,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub kind: MarkKind,
    pub at: (i32, i32, i32),
    pub dir: u8,
}

/// A furnished space with a purpose.
#[derive(Clone, Debug)]
pub struct Room {
    pub kind: &'static str,
    /// interior cells, inclusive
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    /// y a person's feet stand at
    pub y: i32,
    pub unit: u16,
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub d: i32,
    pub h: i32,
    /// layers below ground
    pub below: i32,
    pub b: Vec<State>,
    pub props: Vec<Prop>,
    pub marks: Vec<Mark>,
    pub rooms: Vec<Room>,
    /// the parts of it that move
    pub movers: Vec<super::mover::Mover>,
    /// furniture that has come into an old drawing since: it is set down last of all, for a thing is known by its place in the list
    pub since: Vec<Prop>,
}

impl Canvas {
    pub fn new(w: i32, d: i32, h: i32, below: i32) -> Canvas {
        Canvas { w, d, h, below, b: vec![KEEP; (w * d * (h + below)) as usize], props: vec![], marks: vec![], rooms: vec![], movers: vec![], since: vec![] }
    }
    #[inline]
    pub fn inside(&self, x: i32, y: i32, z: i32) -> bool {
        x >= 0 && z >= 0 && x < self.w && z < self.d && y >= -self.below && y < self.h
    }
    #[inline]
    fn ix(&self, x: i32, y: i32, z: i32) -> usize {
        (((y + self.below) * self.d + z) * self.w + x) as usize
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32, z: i32) -> State {
        if self.inside(x, y, z) { self.b[self.ix(x, y, z)] } else { KEEP }
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, z: i32, s: State) {
        if self.inside(x, y, z) {
            let i = self.ix(x, y, z);
            self.b[i] = s;
        }
    }
    /// One material for another, from some height up, whatever has been cut from it.
    pub fn swap(&mut self, from: crate::world::block::Id, to: crate::world::block::Id, y: i32) {
        let at = (((y + self.below).max(0)) * self.d * self.w) as usize;
        for s in self.b.iter_mut().skip(at).filter(|s| **s != KEEP && crate::world::block::id(**s) == from) {
            *s = crate::world::block::st(to, crate::world::block::meta(*s));
        }
    }
    /// Only where nothing solid was drawn yet.
    pub fn soft(&mut self, x: i32, y: i32, z: i32, s: State) {
        let g = self.get(x, y, z);
        if g == KEEP || g == AIR {
            self.put(x, y, z, s);
        }
    }
    pub fn fill(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), s: State) {
        for y in a.1.min(b.1)..=a.1.max(b.1) {
            for z in a.2.min(b.2)..=a.2.max(b.2) {
                for x in a.0.min(b.0)..=a.0.max(b.0) {
                    self.put(x, y, z, s);
                }
            }
        }
    }
    /// Four walls, no floor.
    pub fn walls(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), s: State) {
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                self.put(x, y, a.2, s);
                self.put(x, y, b.2, s);
            }
            for z in a.2..=b.2 {
                self.put(a.0, y, z, s);
                self.put(b.0, y, z, s);
            }
        }
    }
    pub fn line(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), s: State) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max((b.2 - a.2).abs()).max(1);
        for i in 0..=n {
            let f = |p: i32, q: i32| ((p * (n - i) + q * i) as f32 / n as f32).round() as i32;
            self.put(f(a.0, b.0), f(a.1, b.1), f(a.2, b.2), s);
        }
    }
    /// A timber or girder at a slant: every block of it touches the last face to face, so
    /// it could stand.
    pub fn strut(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), s: State) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max((b.2 - a.2).abs()).max(1);
        let mut at = a;
        self.put(at.0, at.1, at.2, s);
        for i in 1..=n {
            let f = |p: i32, q: i32| ((p * (n - i) + q * i) as f32 / n as f32).round() as i32;
            let to = (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2));
            // up first, then across
            for step in [(at.0, to.1, at.2), (to.0, to.1, at.2), to] {
                if step != at {
                    self.put(step.0, step.1, step.2, s);
                    at = step;
                }
            }
        }
    }
    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        let g = self.get(x, y, z);
        g != KEEP && full_opaque(g)
    }
    pub fn mark(&mut self, kind: MarkKind, x: i32, y: i32, z: i32, dir: usize) {
        self.marks.push(Mark { kind, at: (x, y, z), dir: dir as u8 });
    }
    /// A solid of revolution, layer by layer: domes, spires, cones, onions.
    /// `r(y)` gives the half-width at each layer; `round` picks circle or square.
    #[allow(clippy::too_many_arguments)]
    pub fn turn(&mut self, cx: f32, y0: i32, cz: f32, height: i32, round: f32, r: impl Fn(f32) -> f32, s: Id, cap: Option<State>) {
        let inside = |x: i32, z: i32, y: i32| -> bool {
            if y >= height {
                return false;
            }
            let (dx, dz) = ((x as f32 - cx).abs(), (z as f32 - cz).abs());
            let rad = r(y as f32 + 0.5);
            let sq = dx.max(dz);
            let ci = (dx * dx + dz * dz).sqrt();
            sq + (ci - sq) * round <= rad
        };
        let m = (0..height).map(|y| r(y as f32 + 0.5)).fold(0.0f32, f32::max).ceil() as i32 + 1;
        let (ix, iz) = (cx.round() as i32, cz.round() as i32);
        for y in 0..height {
            for z in iz - m..=iz + m {
                for x in ix - m..=ix + m {
                    if !inside(x, z, y) {
                        continue;
                    }
                    let above = inside(x, z, y + 1);
                    // solid too behind a half tile, or one could see in past it
                    let edge = DIR.iter().any(|(a, b)| !inside(x + a, z + b, y) || !inside(x + a, z + b, y + 1));
                    if above && !edge {
                        continue; // hollow
                    }
                    if above {
                        self.put(x, y0 + y, z, s);
                        continue;
                    }
                    // the lip of a step: slope it toward whichever side rises
                    let up = (0..4).find(|d| inside(x + DIR[*d].0, z + DIR[*d].1, y + 1));
                    self.put(x, y0 + y, z, match up {
                        Some(d) => st(s, shape::STAIR + d as u16),
                        None => st(s, shape::SLAB),
                    });
                }
            }
        }
        if let Some(c) = cap {
            self.put(ix, y0 + height, iz, c);
        }
    }

    /// Set down a prop. `x`, `z` are in blocks and may be fractional.
    #[allow(clippy::too_many_arguments)]
    pub fn prop(&mut self, kind: u16, x: f32, y: f32, z: f32, dir: f32, culture: u8, tier: u8, seed: u32) {
        let fill = match props::DEFS[kind as usize].what {
            props::Use::Light | props::Use::Warm(_) => 1.0,
            _ => 1.0,
        };
        self.props.push(Prop { id: 0, kind, pos: [x, y, z], yaw: -dir * std::f32::consts::FRAC_PI_2, culture, tier, seed, fill, owner: 0 });
    }
}

/// Turn a block with the building it belongs to.
pub fn rotate(s: State, r: u8) -> State {
    if r == 0 || s == KEEP {
        return s;
    }
    let (i, m, r) = (id(s), meta(s), r as u16);
    let turn = |base: u16, v: u16| base + (v - base + r) % 4;
    match fast()[i as usize].kind {
        Kind::Mat | Kind::Glass => {
            let v = match m & 31 {
                v @ 3..=6 => turn(3, v),
                v @ 7..=10 => turn(7, v),
                v @ 11..=14 => turn(11, v),
                v @ 22..=25 => turn(22, v),
                v @ 28..=31 => turn(28, v),
                shape::BEAM_X if r & 1 == 1 => shape::BEAM_Z,
                shape::BEAM_Z if r & 1 == 1 => shape::BEAM_X,
                v => v,
            };
            st(i, m & 32 | v)
        }
        Kind::Door | Kind::Ladder | Kind::Vine | Kind::Model => st(i, m & !3 | ((m & 3) + r) % 4),
        Kind::Torch if m & 7 > 0 => st(i, m & !7 | ((m & 7) - 1 + r) % 4 + 1),
        Kind::Rail if r & 1 == 1 => st(i, m ^ 1),
        _ => s,
    }
}

/// Where a structure stands and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stand {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// side the front faces: N E S W
    pub rot: u8,
    pub w: i32,
    pub d: i32,
}
impl Stand {
    /// World size along x and z.
    pub fn span(&self) -> (i32, i32) {
        if self.rot & 1 == 1 { (self.d, self.w) } else { (self.w, self.d) }
    }
    pub fn cell(&self, x: i32, z: i32) -> (i32, i32) {
        let (a, b) = match self.rot {
            0 => (x, z),
            1 => (self.d - 1 - z, x),
            2 => (self.w - 1 - x, self.d - 1 - z),
            _ => (z, self.w - 1 - x),
        };
        (self.x + a, self.z + b)
    }
    pub fn uncell(&self, wx: i32, wz: i32) -> (i32, i32) {
        let (a, b) = (wx - self.x, wz - self.z);
        match self.rot {
            0 => (a, b),
            1 => (b, self.d - 1 - a),
            2 => (self.w - 1 - a, self.d - 1 - b),
            _ => (self.w - 1 - b, a),
        }
    }
    pub fn point(&self, x: f32, z: f32) -> (f32, f32) {
        let (w, d) = (self.w as f32, self.d as f32);
        let (a, b) = match self.rot {
            0 => (x, z),
            1 => (d - z, x),
            2 => (w - x, d - z),
            _ => (z, w - x),
        };
        (self.x as f32 + a, self.z as f32 + b)
    }
    /// And back: where in the drawing a place in the world is.
    pub fn unpoint(&self, wx: f32, wz: f32) -> (f32, f32) {
        let (w, d) = (self.w as f32, self.d as f32);
        let (a, b) = (wx - self.x as f32, wz - self.z as f32);
        match self.rot {
            0 => (a, b),
            1 => (b, d - a),
            2 => (w - a, d - b),
            _ => (w - b, a),
        }
    }
    pub fn yaw(&self, y: f32) -> f32 {
        y - self.rot as f32 * std::f32::consts::FRAC_PI_2
    }
    pub fn dir(&self, d: u8) -> u8 {
        (d + self.rot) % 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turning_is_consistent() {
        for rot in 0..4u8 {
            let s = Stand { x: 100, y: 0, z: 200, rot, w: 7, d: 11 };
            let (sx, sz) = s.span();
            for z in 0..11 {
                for x in 0..7 {
                    let (a, b) = s.cell(x, z);
                    assert!((100..100 + sx).contains(&a) && (200..200 + sz).contains(&b));
                    assert_eq!(s.uncell(a, b), (x, z));
                    let (px, pz) = s.point(x as f32 + 0.5, z as f32 + 0.5);
                    assert_eq!((px.floor() as i32, pz.floor() as i32), (a, b));
                }
            }
            // the front row ends up on the side the building faces
            let (dx, dz) = DIR[rot as usize];
            let (a, b) = s.cell(3, 0);
            let (c, d) = s.cell(3, 1);
            assert_eq!((a - c, b - d), (dx, dz));
            // and a stair rising to the front still does
            assert_eq!(rotate(st(OAK, shape::STAIR), rot), st(OAK, shape::STAIR + rot as u16));
        }
    }
}
