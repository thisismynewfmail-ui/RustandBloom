//! What goes round in a house.
//!
//! Cogs, shafts, bellows, weights, hammers. All of it is before the walls, in a gable, or in a pit, where nobody walks; and
//! what somebody works with stands still when nobody is at work (`Mover::works`).

use super::wall::*;
use super::Build;
use crate::civ::mover::{Motion, Mover};
use crate::civ::own::kit::v;
use crate::world::block::*;

/// A cog half a block thick: a rim so far out, four spokes or eight, a tooth for every other block of the edge.
pub fn cog(r: i32, axis: u8, m: Id, hub: Id) -> Vec<([i16; 3], State)> {
    let n = (r * 4).max(6) as f32;
    let leaf = |m: Id| st(m, shape::PANEL + if axis == 0 { E } else { S } as u16);
    let mut b = vec![];
    for a in -r - 1..=r + 1 {
        for c in -r - 1..=r + 1 {
            let q = (a as f32).hypot(c as f32);
            let turn = (c as f32).atan2(a as f32) / std::f32::consts::TAU;
            let rim = (q - r as f32).abs() <= 0.52;
            let tooth = q > r as f32 + 0.52 && q < r as f32 + 1.2 && ((turn * n + 0.25).rem_euclid(1.0)) < 0.5;
            let spoke = q < r as f32 && (a == 0 || c == 0 || r > 3 && a.abs() == c.abs());
            let s = if q < 0.6 { hub } else if rim || tooth || spoke { m } else { continue };
            let p = match axis { 0 => [0, a as i16, c as i16], 1 => [a as i16, 0, c as i16], _ => [a as i16, c as i16, 0] };
            b.push((p, if axis == 1 { st(s, shape::SLAB) } else { leaf(s) }));
        }
    }
    b
}

/// A shaft along an axis, with a collar here and there.
pub fn shaft(len: i32, axis: u8, m: Id, collar: Id) -> Vec<([i16; 3], State)> {
    let form = [shape::BEAM_X, shape::POST, shape::BEAM_Z][axis as usize % 3];
    (0..len).map(|i| (match axis % 3 { 0 => [i as i16, 0, 0], 1 => [0, i as i16, 0], _ => [0, 0, i as i16] }, st(if i % 4 == 1 { collar } else { m }, form))).collect()
}

impl Build<'_> {
    /// Something that turns or goes to and fro. `works`: only while somebody is at work.
    pub fn moves(&mut self, at: glam::Vec3, motion: Motion, b: Vec<([i16; 3], State)>, works: bool) {
        self.k.c.movers.push(Mover { at: at.into(), motion, b, props: vec![], works });
    }
    /// The axis that comes out of a wall, and the one along it: for `Motion`.
    pub fn axes(&self, q: &Face) -> (u8, u8) {
        if q.dir % 2 == 0 { (2, 0) } else { (0, 2) }
    }
    /// The middle of a cell before, in or behind a wall.
    pub fn point(&self, q: &Face, u: i32, y: i32, out: i32) -> glam::Vec3 {
        let (x, z) = q.at(u, out);
        v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)
    }

    /// A round hole in a gable with the works behind it, and a light behind those: the middle of it, and how far it goes each
    /// way (one or two). Two cogs that take hold of one another turn against each other.
    pub fn machine_window(&mut self, q: &Face, u: i32, y: i32, r: i32, frame: Id, m: Id, hub: Id) {
        for a in -r - 1..=r + 1 {
            for h in -r - 1..=r + 1 {
                let l = (a as f32).hypot(h as f32);
                if l > r as f32 + 1.35 {
                    continue;
                }
                if l <= r as f32 + 0.3 {
                    self.wall(q, u + a, y + h, AIR);
                    for o in 1..=2 {
                        self.put(q, u + a, y + h, -o, if o == 1 { AIR } else { DARK_OAK });
                    }
                } else if self.solid(q, u + a, y + h) {
                    self.on(q, u + a, y + h, flat(frame));
                    self.put(q, u + a, y + h, -1, DARK_OAK);
                }
            }
        }
        self.put(q, u, y - r, -1, LAMP_WARM);
        let (axis, _) = self.axes(q);
        let at = self.point(q, u, y, 0);
        self.moves(at, Motion::Spin { axis, rate: 0.07 }, cog(r, axis, m, hub), false);
    }
    /// Two cogs on a wall, a large one and the small one it drives.
    pub fn cog_pair(&mut self, q: &Face, u: i32, y: i32, r: i32, side: i32, m: Id, hub: Id) {
        let (axis, _) = self.axes(q);
        let (a, b) = (self.point(q, u, y, 1), self.point(q, u + side * (r + 2), y - 1, 1));
        self.moves(a, Motion::Spin { axis, rate: 0.05 }, cog(r, axis, m, hub), false);
        self.moves(b, Motion::Spin { axis, rate: -0.05 * r as f32 }, cog(1, axis, hub, m), false);
    }
    /// A sack on a rope that goes up to a beam and comes down again, while there is work.
    pub fn hoist(&mut self, q: &Face, u: i32, top: i32, foot: i32, load: Id) {
        let long = top - foot - 1;
        if long < 3 {
            return;
        }
        let at = self.point(q, u, top - 1, 1);
        // (the rope is as long as it has to be, and comes out of the beam)
        let mut b: Vec<([i16; 3], State)> = (0..long).map(|k| ([0, k as i16, 0], CHAIN)).collect();
        b.truncate(1);
        b.push(([0, -1, 0], st(load, shape::WALL)));
        self.moves(at, Motion::Slide { axis: 4, far: (long - 2) as f32, every: 16.0 + long as f32, rest: 0.18, late: 0.0 }, b, true);
    }
}
