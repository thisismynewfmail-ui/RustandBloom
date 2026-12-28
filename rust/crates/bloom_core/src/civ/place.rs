//! Setting finished plans down in the world.

use super::canvas::*;
use super::plan::{build, Order, Plan};
use crate::rng::hash;
use crate::world::block::*;
use crate::world::chunk::*;
use crate::world::far::Mass;
use crate::world::gen::Overlay;
use std::sync::Arc;

/// A structure at its address.
#[derive(Clone)]
pub struct Placed {
    pub stand: Stand,
    pub plan: Arc<Plan>,
}
impl Placed {
    /// Where a plate with the name of the street would go: high on the front, by the corner, on two blocks of wall with nothing
    /// before them. In the building's own cells; it faces the street.
    pub fn plate(&self) -> Option<(i32, i32, i32)> {
        use super::canvas::{MarkKind, KEEP};
        use crate::world::block::{fast, id, passable, Kind, AIR};
        let c = &self.plan.c;
        let e = c.marks.iter().find(|m| m.kind == MarkKind::Entry).map_or((c.w / 2, 1, 0), |m| m.at);
        let free = |x: i32, y: i32, z: i32| matches!(c.get(x, y, z), KEEP | AIR);
        let wall = |x: i32, y: i32, z: i32| { let s = c.get(x, y, z); s != KEEP && !passable(s) && fast()[id(s) as usize].kind == Kind::Mat };
        for up in [3, 2, 4] {
            let y = e.1 + up;
            for k in 0..c.w - 1 {
                // from the one corner and from the other in turn
                let x = if k % 2 == 0 { k / 2 } else { c.w - 2 - k / 2 };
                let front = |x: i32| (0..(e.2 + 4).min(c.d - 1)).find(|z| free(x, y, *z) && wall(x, y, *z + 1) && (0..=*z).all(|b| free(x, y, b)));
                if let Some(z) = front(x) {
                    if front(x + 1) == Some(z) {
                        return Some((x, y, z));
                    }
                }
            }
        }
        None
    }
}

impl Placed {
    pub fn touches(&self, cx: i32, cz: i32) -> bool {
        let (w, d) = self.stand.span();
        let (x, z) = (self.stand.x, self.stand.z);
        x < (cx + 1) * CS && x + w > cx * CS && z < (cz + 1) * CS && z + d > cz * CS
    }

    /// Write whatever part of the structure falls in this column.
    pub fn stamp(&self, col: &mut Column) {
        let s = &self.stand;
        let c = &self.plan.c;
        let (w, d) = s.span();
        let (ox, oz) = (col.cx * CS, col.cz * CS);
        for wz in s.z.max(oz)..(s.z + d).min(oz + CS) {
            for wx in s.x.max(ox)..(s.x + w).min(ox + CS) {
                let (x, z) = s.uncell(wx, wz);
                for y in -c.below..c.h {
                    let b = c.get(x, y, z);
                    if b != KEEP {
                        col.set(wx - ox, s.y + y, wz - oz, rotate(b, s.rot));
                    }
                }
            }
        }
        self.furnish(col);
    }

    /// The same in a column that has been put away with another house on that spot: what stood there of that is cleared off first, up to where any roof could be, and its furniture with it.
    /// What somebody has put down there themselves stays.
    pub fn renew(&self, col: &mut Column) {
        let s = &self.stand;
        let (w, d) = s.span();
        let (ox, oz) = (col.cx * CS, col.cz * CS);
        let old: rustc_hash::FxHashSet<u32> = (0..900i64).map(|i| (hash(0x9A0B, &[s.x as i64, s.z as i64, i]) & 0x7FFF_FFFF) as u32 | 1).collect();
        col.props.retain(|q| !old.contains(&q.id));
        for wz in s.z.max(oz)..(s.z + d).min(oz + CS) {
            for wx in s.x.max(ox)..(s.x + w).min(ox + CS) {
                for y in s.y + 1..s.y + 46 {
                    col.set(wx - ox, y, wz - oz, AIR);
                }
            }
        }
        self.stamp(col);
    }

    /// Only the furniture.
    pub fn furnish(&self, col: &mut Column) {
        for (i, p) in self.plan.c.props.iter().enumerate() {
            let (x, z) = self.stand.point(p.pos[0], p.pos[2]);
            if (x.floor() as i32).div_euclid(CS) == col.cx && (z.floor() as i32).div_euclid(CS) == col.cz {
                col.props.push(self.prop(i));
            }
        }
    }
    /// One piece of it, as it stands in the world.
    fn prop(&self, i: usize) -> crate::world::props::Prop {
        let (s, p) = (&self.stand, &self.plan.c.props[i]);
        let (x, z) = s.point(p.pos[0], p.pos[2]);
        let mut q = p.clone();
        q.pos = [x, p.pos[1] + s.y as f32, z];
        q.yaw = s.yaw(p.yaw);
        q.id = (hash(0x9A0B, &[s.x as i64, s.z as i64, i as i64]) & 0x7FFF_FFFF) as u32 | 1;
        q
    }
    /// All of it.
    pub fn props(&self) -> Vec<crate::world::props::Prop> {
        (0..self.plan.c.props.len()).map(|i| self.prop(i)).collect()
    }

    pub fn masses(&self, out: &mut Vec<Mass>) {
        let s = &self.stand;
        for b in &self.plan.bulk {
            let (a, c) = (s.point(b.lo[0] as f32, b.lo[2] as f32), s.point(b.hi[0] as f32, b.hi[2] as f32));
            out.push(Mass {
                lo: [a.0.min(c.0), (s.y + b.lo[1]) as f32, a.1.min(c.1)],
                hi: [a.0.max(c.0), (s.y + b.hi[1]) as f32, a.1.max(c.1)],
                wall: b.wall,
                roof: b.roof,
                taper: b.taper,
                windows: b.windows,
                glow: false,
            });
        }
    }
}

/// A level field with buildings set out on it, for looking at them.
pub struct Exhibit {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub items: Vec<Placed>,
    w: i32,
    d: i32,
}

impl Exhibit {
    /// Lay plans out in rows no longer than `wide`, all facing south.
    pub fn new(x: i32, z: i32, y: i32, wide: i32, orders: &[Order]) -> Exhibit {
        let (mut cx, mut cz, mut deep, mut far) = (0, 0, 0, 0);
        let mut items = vec![];
        for o in orders {
            let p = build(o);
            let (w, d) = (p.c.w, p.c.d);
            if cx > 0 && cx + w > wide {
                cx = 0;
                cz += deep + 7;
                deep = 0;
            }
            items.push(Placed { stand: Stand { x: x + cx, y, z: z + cz, rot: 2, w, d }, plan: Arc::new(p) });
            cx += w + 2;
            far = far.max(cx);
            deep = deep.max(d);
        }
        // align every row to its front
        Exhibit { x, z, y, items, w: far, d: cz + deep }
    }
}

impl Overlay for Exhibit {
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (dx, dz) = ((self.x as f32 - 20.0 - x).max(x - (self.x + self.w) as f32 - 20.0), (self.z as f32 - 20.0 - z).max(z - (self.z + self.d) as f32 - 40.0));
        let out = dx.max(dz);
        (out < 40.0).then(|| (self.y as f32 + 0.5, (1.0 - out / 40.0).clamp(0.0, 1.0)))
    }
    fn cleared(&self, x: i32, z: i32) -> bool {
        x > self.x - 20 && x < self.x + self.w + 20 && z > self.z - 20 && z < self.z + self.d + 40
    }
    fn stamp(&self, col: &mut Column, _: &dyn Fn(i32, i32) -> i32) {
        for p in &self.items {
            if p.touches(col.cx, col.cz) {
                p.stamp(col);
            }
        }
    }
    fn skyline(&self, x0: f32, z0: f32, x1: f32, z1: f32, _: u8, out: &mut Vec<Mass>) {
        for p in &self.items {
            let (x, z) = (p.stand.x as f32 + 4.0, p.stand.z as f32 + 4.0);
            if x >= x0 && x < x1 && z >= z0 && z < z1 {
                p.masses(out);
            }
        }
    }
    fn paint(&self, _: f32, _: f32) -> Option<State> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::arch;
    #[test]
    fn stamping_covers_the_building_once() {
        for rot in 0..4u8 {
            let p = build(&Order { arch: arch::COTTAGE, culture: 0, tier: 2, seed: 3, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None });
            let want = p.c.b.iter().filter(|s| **s != KEEP && **s != AIR).count();
            let props = p.c.props.len();
            let (w, d) = (p.c.w, p.c.d);
            let q = Placed { stand: Stand { x: 25, y: 80, z: 27, rot, w, d }, plan: Arc::new(p) };
            let (mut got, mut gp) = (0, 0);
            for cz in 0..3 {
                for cx in 0..3 {
                    let mut c = Column::empty(cx, cz);
                    q.stamp(&mut c);
                    gp += c.props.len();
                    for y in 0..HEIGHT {
                        for z in 0..32 {
                            for x in 0..32 {
                                got += (c.get(x, y, z) != AIR) as usize;
                            }
                        }
                    }
                }
            }
            assert_eq!((got, gp), (want, props), "facing {rot}");
        }
    }
}
