//! What moves in a great room.
//!
//! A crane that goes from one end of the shop to the other with a hook under it, hammers in a row, an engine as high as a house with its beam going up and down, a belt of
//! hooks that never stops: each of them is set down here in one line by whoever draws the building. All of it is overhead, behind a rail or in a pit, for nobody in
//! the town knows that it moves except by having been told. What somebody works with stands still when nobody is at work.

use super::grand::{middle, Rect};
use super::works::{cog, shaft};
use super::Build;
use crate::civ::canvas::KEEP;
use crate::civ::mover::{Motion, Mover};
use crate::civ::own::kit::{bell, v};
use crate::world::block::*;
use crate::world::props::p;

type Blocks = Vec<([i16; 3], State)>;

impl Build<'_> {
    fn sets(&mut self, at: glam::Vec3, motion: Motion, b: Blocks, works: bool) {
        self.k.c.movers.push(Mover { at: at.into(), motion, b, props: vec![], works });
    }
    /// A rail round something nobody is to walk into: waist high, with the corners whole.
    pub fn fence(&mut self, (x0, z0, x1, z1): Rect, y: i32) {
        for x in x0..=x1 { for z in [z0, z1] { self.k.put(x, y, z, st(RAILING, shape::PANE)); } }
        for z in z0..=z1 { for x in [x0, x1] { self.k.put(x, y, z, st(RAILING, shape::PANE)); } }
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] { self.k.put(x, y, z, st(STEEL_DARK, shape::WALL)); }
    }
    /// A crane that runs along a hall on two rails under the roof: a girder from wall to wall, a trolley on it, a hook.
    pub fn crane(&mut self, (x0, z0, x1, z1): Rect, y: i32, load: Option<State>) {
        let along_x = x1 - x0 >= z1 - z0;
        let (long, wide) = if along_x { (x1 - x0 - 1, z1 - z0 - 1) } else { (z1 - z0 - 1, x1 - x0 - 1) };
        for l in 0..long { for a in [0, wide - 1] { let (x, z) = if along_x { (x0 + 1 + l, z0 + 1 + a) } else { (x0 + 1 + a, z0 + 1 + l) }; if matches!(self.k.c.get(x, y - 1, z), AIR | KEEP) { self.k.put(x, y - 1, z, st(STEEL_DARK, shape::SLAB_TOP)); } } }
        let mut b: Blocks = vec![];
        for a in 0..wide as i16 { for l in 0..2i16 { b.push((if along_x { [l, 0, a] } else { [a, 0, l] }, if a % 4 == 0 { HAZARD } else { STEEL_DARK })); } }
        let c = (wide / 2) as i16;
        for l in -1..3i16 { b.push((if along_x { [l, 1, c] } else { [c, 1, l] }, RIVETED)); }
        for h in 1..5i16 { b.push((if along_x { [0, -h, c] } else { [c, -h, 0] }, CHAIN)); }
        b.push((if along_x { [0, -5, c] } else { [c, -5, 0] }, st(IRON, shape::WALL)));
        if let Some(s) = load { for i in -1..=1i16 { for j in -1..=1i16 { b.push((if along_x { [i, -6, c + j] } else { [c + j, -6, i] }, s)); } } }
        let late = self.k.r.f32();
        let at = v(x0 as f32 + 1.5 + if along_x { 2.0 } else { 0.0 }, y as f32 + 0.5, z0 as f32 + 1.5 + if along_x { 0.0 } else { 2.0 });
        self.sets(at, Motion::Slide { axis: if along_x { 0 } else { 2 }, far: (long - 6).max(4) as f32, every: 40.0 + long as f32, rest: 0.16, late }, b, true);
    }
    /// A row of hammers that fall one after the other: each in a frame, on an anvil, behind a rail. Along x from (x, z).
    pub fn hammers(&mut self, (x, z): (i32, i32), y: i32, n: i32) {
        for i in 0..n {
            let px = x + i * 5;
            for a in [0, 3] { for h in 0..7 { self.k.put(px + a, y + h, z, STEEL_DARK); } }
            for a in 0..4 { self.k.put(px + a, y + 7, z, RIVETED); self.k.put(px + a, y - 1, z, IRON); }
            for a in 1..3 { self.k.put(px + a, y, z, IRON); self.k.put(px + a, y + 1, z, st(LAMP_WARM, shape::SLAB)); }
            let b: Blocks = vec![([0, 0, 0], IRON), ([1, 0, 0], IRON), ([0, 1, 0], RIVETED), ([1, 1, 0], RIVETED), ([0, 2, 0], st(STEEL, shape::POST)), ([0, 3, 0], st(STEEL, shape::POST))];
            self.sets(v(px as f32 + 1.5, y as f32 + 2.0, z as f32 + 0.5), Motion::Slide { axis: 1, far: 2.6, every: 2.8, rest: 0.12, late: i as f32 * 0.19 }, b, true);
        }
        self.fence((x - 1, z - 2, x + n * 5, z + 2), y);
    }
    /// An engine with a beam: a column with the beam across it, a cylinder under one end, a flywheel under the other. It stands along x in a pen of its own, and wants
    /// seventeen by seven, and eleven high.
    pub fn beam_engine(&mut self, (x, z): (i32, i32), y: i32) {
        for a in 0..17 { for c in 0..7 { self.k.put(x + a, y - 1, z + c, if a % 4 == 0 { RIVETED } else { GRATE }); } }
        for h in 0..7 { for c in [2, 4] { self.k.put(x + 8, y + h, z + c, IRON); } }
        for c in 2..5 { self.k.put(x + 8, y + 7, z + c, RIVETED); }
        for h in 0..4 { self.k.disc(x as f32 + 2.5, z as f32 + 3.5, 1.9, y + h, if h == 3 { BRASS } else { RIVETED }); }
        let beam: Blocks = (-6..=6i16).flat_map(|a| { let t: i16 = if a.abs() < 3 { 1 } else { 0 }; (-t..=0).map(move |h| ([a, h, 0], if a == 0 { BRASS } else { IRON })) }).collect();
        self.sets(v(x as f32 + 8.5, y as f32 + 8.5, z as f32 + 3.5), Motion::Swing { axis: 2, far: 0.22, every: 4.6, late: 0.0 }, beam, true);
        self.sets(v(x as f32 + 2.5, y as f32 + 5.0, z as f32 + 3.5), Motion::Slide { axis: 1, far: 2.4, every: 4.6, rest: 0.0, late: 0.25 }, (0..4).map(|h| ([0, h as i16, 0], st(STEEL, shape::POST))).collect(), true);
        let mut wheel = cog(4, 2, IRON, BRASS);
        wheel.extend(cog(4, 2, IRON, BRASS).into_iter().map(|(q, s)| ([q[0], q[1], q[2] + 1], s)));
        self.sets(v(x as f32 + 13.5, y as f32 + 4.5, z as f32 + 3.5), Motion::Spin { axis: 2, rate: 1.0 / 4.6 }, wheel, true);
        self.fence((x - 1, z - 1, x + 17, z + 7), y);
    }
    /// A turbine lying on its side: a casing, a shaft out of it, a fan at the end of that. Along z, eleven by five.
    pub fn turbine(&mut self, (x, z): (i32, i32), y: i32) {
        for c in 0..8 { let r = if c < 2 { 2.4 } else if c < 6 { 2.9 } else { 2.0 }; for a in -3..=3 { for h in -1..=5 { let q = (a as f32).hypot(h as f32 - 2.2); if q <= r { self.k.put(x + a, y + h.max(0), z + c, if c == 2 || c == 5 { BRASS } else if q > r - 1.0 { RIVETED } else { STEEL_DARK }); } } } }
        self.sets(v(x as f32 + 0.5, y as f32 + 2.5, z as f32 + 8.5), Motion::Spin { axis: 2, rate: 1.7 }, { let mut b = shaft(4, 2, STEEL, BRASS); b.extend(cog(2, 2, COPPER, BRASS).into_iter().map(|(q, s)| ([q[0], q[1], 3], s))); b }, true);
        self.fence((x - 4, z - 1, x + 4, z + 13), y);
    }
    /// A fan in a round frame, for a wall or a roof. `axis`: 0, 1 or 2.
    pub fn fan(&mut self, at: glam::Vec3, r: i32, axis: u8, rate: f32, m: Id) {
        self.k.arms(at, axis % 3, 6, (0.6, r as f32), 1.0, Motion::Spin { axis, rate }, STEEL_DARK, m);
    }
    /// Hooks on a chain that goes round and round under the roof, each with something on it: from one end of a line to the other, and out through the wall.
    pub fn hooks(&mut self, (x0, z0): (i32, i32), (x1, z1): (i32, i32), y: i32, what: &[State]) {
        let along_x = (x1 - x0).abs() >= (z1 - z0).abs();
        let long = if along_x { (x1 - x0).abs() } else { (z1 - z0).abs() };
        for l in 0..=long { let (x, z) = if along_x { (x0 + l, z0) } else { (x0, z0 + l) }; if matches!(self.k.c.get(x, y + 1, z), AIR | KEEP) { self.k.put(x, y + 1, z, st(STEEL_DARK, if along_x { shape::BEAM_X } else { shape::BEAM_Z })); } }
        let n = (long / 5).max(2);
        for i in 0..n {
            let b: Blocks = vec![([0, 0, 0], CHAIN), ([0, -1, 0], what[i as usize % what.len()])];
            let axis = if along_x { 0 } else { 2 };
            self.sets(v(x0 as f32 + 0.5, y as f32 + 0.5, z0 as f32 + 0.5), Motion::Belt { axis, far: long as f32, every: long as f32 * 1.4, late: i as f32 / n as f32 }, b, true);
        }
    }
    /// The works of a great clock, open to be looked at: wheels on a wall that looks toward `dir` from (x, y, z), a pendulum under them.
    pub fn clockwork(&mut self, (x, y, z): (i32, i32, i32), dir: usize, r: i32) {
        let (axis, side) = if dir % 2 == 0 { (2u8, (1.0, 0.0)) } else { (0u8, (0.0, 1.0)) };
        let at = |a: f32, h: f32, o: f32| v(x as f32 + 0.5 + side.0 * a + DIR[dir].0 as f32 * o, y as f32 + 0.5 + h, z as f32 + 0.5 + side.1 * a + DIR[dir].1 as f32 * o);
        let r2 = (r * 2 / 3).max(2);
        self.sets(at(0.0, 0.0, 1.0), Motion::Spin { axis, rate: 0.03 }, cog(r, axis, BRASS, IRON), false);
        self.sets(at((r + r2 + 1) as f32, 1.0, 1.0), Motion::Spin { axis, rate: -0.03 * r as f32 / r2 as f32 }, cog(r2, axis, IRON, BRASS), false);
        self.sets(at(-(r + 3) as f32, 2.0, 1.0), Motion::Spin { axis, rate: -0.03 * r as f32 / 2.0 }, cog(2, axis, COPPER, BRASS), false);
        let long = (r + 3).min(y - 2).max(3) as i16;
        let mut b: Blocks = (1..long).map(|h| ([0, -h, 0], st(IRON, shape::THIN))).collect();
        b.push(([0, -long, 0], BRASS));
        self.sets(at(0.0, -(r as f32) * 0.3, 2.0), Motion::Swing { axis, far: 0.16, every: 3.6, late: 0.0 }, b, false);
    }
    /// Something heavy on a long wire that says which way the world turns: under a dome. A ring of brass on the floor for it to swing over.
    pub fn pendulum(&mut self, (x, z): (i32, i32), y: i32, top: i32) {
        self.k.ring(x as f32 + 0.5, z as f32 + 0.5, 3.0, 4.0, y - 1, BRASS);
        let long = (top - y - 1) as i16;
        let mut b: Blocks = (0..long - 1).map(|h| ([0, -h, 0], st(IRON, shape::THIN))).collect();
        b.extend([([0, 1 - long, 0], BRASS), ([0, -long, 0], st(BRASS, shape::THIN))]);
        self.sets(v(x as f32 + 0.5, top as f32 - 0.5, z as f32 + 0.5), Motion::Swing { axis: 2, far: 2.6 / long as f32, every: 7.0, late: 0.0 }, b, false);
        self.fence((x - 5, z - 5, x + 5, z + 5), y);
    }
    /// The sun in the middle and nine others round it, on arms of brass: overhead.
    pub fn orrery(&mut self, (x, z): (i32, i32), y: i32, r: i32) {
        let c = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
        self.sets(c, Motion::Spin { axis: 1, rate: 0.05 }, { let mut b: Blocks = vec![]; for a in -1..=1i16 { for h in -1..=1i16 { for d in -1..=1i16 { b.push(([a, h, d], LAMP_WARM)); } } } b }, false);
        for (i, m) in [COPPER, CLAD_BLUE, RUST_PLATE, BRASS, MARBLE].into_iter().enumerate() {
            let far = (3 + i as i32 * (r - 2).max(5) / 5) as i16;
            let mut b: Blocks = (2..far).map(|a| ([a, 0, 0], st(BRASS, shape::BEAM_X))).collect();
            b.push(([far, 0, 0], m));
            if i > 2 { for (a, d) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { b.push(([far + a, 0, d], m)); } }
            self.sets(c, Motion::Spin { axis: 1, rate: 0.045 / (1.0 + i as f32 * 0.8) }, b, false);
        }
    }
    /// A lift that never stops: boxes going up on the one side and down on the other, for paper, or whoever is quick. In a shaft three by two.
    pub fn paternoster(&mut self, (x, z): (i32, i32), y0: i32, y1: i32) {
        let far = (y1 - y0) as f32;
        let n = ((y1 - y0) / 6).max(2);
        for s in 0..2 {
            for i in 0..n {
                let b: Blocks = vec![([0, 0, 0], st(OAK, shape::SLAB)), ([0, 1, 0], st(BRASS, shape::PANE)), ([0, 2, 0], st(OAK, shape::SLAB_TOP))];
                self.sets(v(x as f32 + 0.5 + s as f32, if s == 0 { y0 } else { y1 } as f32 + 0.5, z as f32 + 0.5), Motion::Belt { axis: if s == 0 { 1 } else { 4 }, far, every: far * 1.9, late: i as f32 / n as f32 }, b, false);
            }
        }
    }
    /// Arms over a table, each with something at the end of it, that bend down and straighten up.
    pub fn arms_over(&mut self, (x, z): (i32, i32), y: i32, n: i32) {
        for i in 0..n {
            let t = i as f32 / n as f32;
            let m = [COPPER, BRASS, STEEL][i as usize % 3];
            let b: Blocks = vec![([0, 0, 0], RIVETED), ([0, -1, 0], st(STEEL, shape::POST)), ([0, -2, 0], st(STEEL, shape::POST)), ([0, -3, 0], st(m, shape::WALL)), ([0, -4, 0], st(m, shape::THIN))];
            self.sets(v(x as f32 + 0.5 + i as f32 * 2.0, y as f32 + 0.5, z as f32 + 0.5), Motion::Swing { axis: if i % 2 == 0 { 2 } else { 0 }, far: 0.38, every: 3.4 + t * 2.0, late: t }, b, true);
        }
    }
    /// Bells in a row, large to small, along x.
    pub fn bells(&mut self, (x, z): (i32, i32), y: i32, n: i32) {
        for i in 0..n {
            // (one alone hangs in the top of a tower, and somebody has to get past it to the rope)
            let r = if n == 1 { 1 } else { (3 - i * 3 / n.max(1)).clamp(1, 3) };
            self.sets(v(x as f32 + 0.5 + i as f32 * 5.0, y as f32 + 0.5, z as f32 + 0.5), Motion::Swing { axis: 0, far: 0.34, every: 3.0 + r as f32 * 0.5, late: i as f32 * 0.27 }, bell(r, BRASS, Some(IRON)), true);
        }
    }
    /// Shafts under a roof with wheels on them, and belts down to the machines: along x, from (x, z), so long.
    pub fn line_shaft(&mut self, (x, z): (i32, i32), y: i32, long: i32) {
        self.sets(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.6 }, shaft(long, 0, STEEL, BRASS), true);
        for i in (4..long - 2).step_by(8) { self.sets(v((x + i) as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.6 }, cog(2, 0, OAK, IRON), true); for h in 1..3 { self.k.soft(x + i, y - h, z, st(DARK_OAK, shape::THIN)); } }
        for i in (0..long).step_by(8) { for h in 1..3 { self.k.soft(x + i, y + h, z, st(IRON, shape::POST)); } }
    }
    /// A vat as wide as a room with an arm going round in it. On the floor, with a rail.
    pub fn vat(&mut self, (x, z): (i32, i32), y: i32, r: i32, m: Id, full: State) {
        let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
        for h in 0..3 { self.k.ring(cx, cz, r as f32 - 0.6, r as f32 + 0.5, y + h, if h == 1 { st(IRON, shape::CUBE) } else { st(m, shape::CUBE) }); }
        // (it has a bottom, so that nobody is given a bench to work at in there)
        for h in 0..2 { self.k.disc(cx, cz, r as f32 - 0.6, y + h, if h == 0 { m } else { full }); }
        let b: Blocks = (-(r as i16) + 1..r as i16).map(|a| ([a, 0, 0], st(OAK, shape::BEAM_X))).chain((1..3i16).map(|h| ([0, h, 0], st(IRON, shape::POST)))).collect();
        self.sets(v(cx, y as f32 + 2.5, cz), Motion::Spin { axis: 1, rate: 0.09 }, b, true);
    }
    /// A light on a mast that looks for somebody all night.
    pub fn searchlight(&mut self, (x, y, z): (i32, i32, i32)) {
        self.k.put(x, y, z, st(STEEL_DARK, shape::WALL));
        let b: Blocks = vec![([0, 0, 0], STEEL_DARK), ([0, 0, -1], st(LAMP_STREET, shape::PANEL + S as u16)), ([0, 1, 0], st(IRON, shape::SLAB))];
        let late = self.k.r.f32();
        self.sets(v(x as f32 + 0.5, y as f32 + 1.5, z as f32 + 0.5), Motion::Swing { axis: 1, far: 1.35, every: 21.0, late }, b, false);
    }
    /// Something hung by chains that is let down and drawn up again: a gate, a curtain of iron, a stage light.
    pub fn portcullis(&mut self, x: i32, half: i32, y: i32, high: i32, z: i32) {
        // (as much of it as hangs under the floor above: whoever sleeps up there does not sleep between its bars)
        let foot = y + high - 1;
        let high = self.sh.ys.iter().find(|q| **q > foot).map_or(high, |q| (q - foot).min(high)).max(1);
        let b: Blocks = (-half..=half).flat_map(|a| (0..high).map(move |h| ([a as i16, h as i16, 0], st(BARS, shape::PANE)))).collect();
        self.sets(v(x as f32 + 0.5, foot as f32 + 0.5, z as f32 + 0.5), Motion::Slide { axis: 1, far: 0.8, every: 30.0, rest: 0.42, late: 0.0 }, b, false);
    }
    /// A press as wide as a door: two columns, a plate that comes down. On the floor.
    pub fn press(&mut self, (x, z): (i32, i32), y: i32) {
        for a in [-2, 2] { for h in 0..6 { self.k.put(x + a, y + h, z, st(STEEL, shape::WALL)); } }
        for a in -2..=2 { self.k.put(x + a, y + 6, z, RIVETED); self.k.put(x + a, y, z, IRON); }
        self.k.gear(v(x as f32 + 0.5, y as f32 + 7.5, z as f32 + 0.5), 2, 2, 0.2, BRASS, IRON);
        let b: Blocks = (-1..=1i16).flat_map(|a| [([a, 0, 0], IRON), ([a, 1, 0], if a == 0 { st(BRASS, shape::POST) } else { st(IRON, shape::SLAB) })]).collect();
        let late = self.k.r.f32();
        self.sets(v(x as f32 + 0.5, y as f32 + 2.1, z as f32 + 0.5), Motion::Slide { axis: 1, far: 1.8, every: 5.0, rest: 0.2, late }, b, true);
    }
    /// What hangs in the middle of a great room, so large that one remembers it: two rings of lamps, turning very slowly the one against the other.
    pub fn great_lamp(&mut self, (x, z): (i32, i32), y: i32, r: i32, chain: i32) {
        let c = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
        for (k, q) in [r, r * 3 / 5].into_iter().enumerate() {
            let mut b: Blocks = vec![];
            for a in -q..=q { for d in -q..=q { let l = (a as f32).hypot(d as f32); if (l - q as f32).abs() < 0.55 { b.push(([a as i16, k as i16 * 2, d as i16], if (a + d * 3) % 4 == 0 { LAMP_WARM } else { st(BRASS, shape::SLAB) })); } else if (a == 0 || d == 0) && l < q as f32 { b.push(([a as i16, k as i16 * 2, d as i16], st(BRASS, if d == 0 { shape::BEAM_X } else { shape::BEAM_Z }))); } } }
            self.sets(c, Motion::Spin { axis: 1, rate: if k == 0 { 0.008 } else { -0.013 } }, b, false);
        }
        for h in 3..chain { self.k.soft(x, y + h, z, CHAIN); }
    }
    /// Is there a statue somewhere that ought to look at whoever comes in? One, on a block, facing the street.
    pub fn statue(&mut self, (x, z): (i32, i32), y: i32, high: i32) {
        let m = self.m.trim;
        self.k.fill((x - 1, y, z - 1), (x + 1, y + high - 1, z + 1), m);
        self.k.prop(p::STATUE, x as f32 + 0.5, (y + high) as f32, z as f32 + 0.5, 0.0);
    }
    /// The middle of a room, as the engines want it.
    pub fn heart_of(&self, q: Rect) -> (i32, i32) {
        middle(q)
    }
}
