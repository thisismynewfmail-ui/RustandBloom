//! The walls of what is high.
//!
//! A house has a front that somebody drew, bay by bay (`art`). Something with forty storeys has a wall: one idea, kept up from the podium to the lift
//! motors, and it is that idea one sees from the next town. These are the ideas. Each is told where on the wall it is (`u` along it, the storey, the
//! row in the storey) and says what is in the wall there and what hangs before it; and it is laid over whatever these people would have
//! built by themselves, from one storey to another, so that a tower may begin as shops, go on as flats, and have its boilers half way up.

use super::grand::{middle, within, Rect};
use super::wall::*;
use super::Build;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::rng::hash01;
use crate::world::block::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Skin {
    /// Glass from edge to edge, a thin post every so many, a band at every floor.
    Curtain { glass: Id, post: Id, band: Id, every: i32 },
    /// Piers from the foot to the sky; between them the windows stand one over the other, with a panel between storeys.
    Piers { stone: Id, panel: Id, glass: Id },
    /// A long wall and a long window, in turns.
    Ribbon { wall: Id, glass: Id },
    /// Windows set deep in a net of something heavy.
    Net { frame: Id, glass: Id },
    /// A balcony to every flat, and what people put on balconies; the walls between them in three colours.
    Homes { wall: Id, slab: Id, rail: Id, hue: [Id; 3] },
    /// Glass, and steel before it from corner to corner over so many storeys; a line of light where they meet.
    Braced { glass: Id, steel: Id, over: i32, light: Id },
    /// No windows: louvres, ducts, pipes.
    Plant { wall: Id },
    /// Boxes that came by crane, each with one window.
    Pods { shell: Id, glass: Id },
    /// A tenant to every storey, and over every tenant a sign as long as the front.
    Tenants { signs: [Id; 4], glass: Id },
    /// Windows by twos in a wall of brick, a course of stone every third storey.
    Brick { wall: Id, stone: Id, glass: Id },
    /// No windows at all, but a joint every so many.
    Blank { wall: Id, joint: Id, every: i32 },
    /// Blades of stone or timber that stand out, close together, and glass behind them.
    Fins { fin: Id, glass: Id, band: Id },
}

/// What stands on the top of something high.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Crown {
    /// a mast of lattice so high, with red lamps on it
    Mast(i32),
    /// the wall goes on over the roof by so many, and is open at the top
    Screen(i32, Id),
    /// a ring of light that hangs over it and goes round
    Halo(Id),
    /// somewhere for what flies to come down
    Pad,
    /// steps, each smaller than the one below, and a needle
    Steps(Id, Id),
    /// a roof of glass that slopes from one side to the other
    Slope(Id),
    /// tanks on legs, as on every old roof
    Tanks,
}

impl Build<'_> {
    /// The cells of the walls of `q` between two storeys that have the air before them: the face they belong to, where along that, and where along `q`.
    fn cladding(&self, q: Rect, f: i32) -> Vec<(Face, i32, i32, i32)> {
        let mut v = vec![];
        for face in self.faces(f) {
            let (along, n) = (face.dir % 2 == 0, if face.dir % 2 == 0 { q.2 - q.0 + 1 } else { q.3 - q.1 + 1 });
            for u in 0..face.len {
                let (x, z) = face.at(u, 0);
                let on = match face.dir { 0 => z == q.1, 2 => z == q.3, 1 => x == q.2, _ => x == q.0 } && x >= q.0 && x <= q.2 && z >= q.1 && z <= q.3;
                if on { v.push((face, u, if along { x - q.0 } else { z - q.1 }, n)); }
            }
        }
        v
    }
    /// Lay a wall over the storeys from `f0` up to `f1` of the part that stands on `q`.
    pub fn clothe(&mut self, q: Rect, f0: i32, f1: i32, skin: Skin) {
        let seed = self.g.0;
        let last = self.sh.storeys().min(f1);
        for f in f0.max(0)..last {
            let (lo, hi) = (self.level(f), self.level(f + 1));
            for (w, u, k, n) in self.cladding(q, f) {
                // (not where people come in)
                let (x, z) = w.at(u, 0);
                if (lo + 1..lo + 4).any(|y| fast()[id(self.k.c.get(x, y, z)) as usize].kind == Kind::Door) || self.sh.doors.iter().any(|d| f == 0 && d.2 == w.dir && (d.0 - x).abs() + (d.1 - z).abs() < 3) { continue }
                let end = k == 0 || k == n - 1;
                for y in lo..hi {
                    let h = y - lo;
                    if self.k.c.get(x, y, z) == KEEP { continue }
                    let g = (f - f0, h, hi - lo);
                    let (s, before, far) = draw(skin, seed, k, n, g, end);
                    // (the edge of the floor inside is not for anybody to see, and holds the floor up)
                    self.k.put(x, y, z, if y == lo && !full_opaque(s) { st(id(s), shape::CUBE) } else { s });
                    // whatever hung there is gone
                    for out in 1..=2 { let (a, b) = w.at(u, out); if self.k.c.inside(a, y, b) && self.outside(a, y, b) && self.k.c.get(a, y, b) != KEEP { self.k.put(a, y, b, AIR); } }
                    if before != AIR { self.off(&w, u, y, 1, before); }
                    if far != AIR { self.off(&w, u, y, 2, far); }
                }
            }
        }
        if let Skin::Braced { steel, over, light, .. } = skin { self.braces(q, f0, last, steel, over, light); }
    }
    /// Steel from corner to corner.
    fn braces(&mut self, q: Rect, f0: i32, f1: i32, steel: Id, over: i32, light: Id) {
        for f in f0..f1 {
            let g = (f - f0) / over;
            let (y0, y1) = (self.level(f0 + g * over), self.level((f0 + (g + 1) * over).min(f1)));
            let (lo, hi) = (self.level(f), self.level(f + 1));
            for (w, u, k, n) in self.cladding(q, f) {
                for y in lo..hi {
                    let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
                    let (a, b) = (t * (n - 1) as f32, (1.0 - t) * (n - 1) as f32);
                    let thick = ((n - 1) as f32 / (y1 - y0).max(1) as f32 * 0.5).max(0.8);
                    if y == y0 { self.off(&w, u, y, 1, half(light)); } else if k == 0 || k == n - 1 || (k as f32 - a).abs() < thick || (k as f32 - b).abs() < thick { self.off(&w, u, y, 1, half(steel)); }
                }
            }
        }
    }
    /// A line of light round the foot of a storey, or up the four corners.
    pub fn lit(&mut self, q: Rect, f0: i32, f1: i32, m: Id) {
        for (x, z) in [(q.0 - 1, q.1 - 1), (q.2 + 1, q.1 - 1), (q.0 - 1, q.3 + 1), (q.2 + 1, q.3 + 1)] {
            for y in self.level(f0) + 1..self.level(f1) { if self.k.c.inside(x, y, z) && self.outside(x, y, z) { self.k.soft(x, y, z, st(m, shape::POST)); } }
        }
    }
    /// Signs one over the other on the near wall of `q`, from a column on: so wide, so high, from that storey on.
    pub fn hoard(&mut self, q: Rect, at: i32, wide: i32, f0: i32, f1: i32, of: &[Id], rim: Id) {
        let (y0, y1) = (self.level(f0) + 1, self.level(f1));
        for y in y0..y1 {
            for a in 0..wide {
                let (x, z) = (q.0 + at + a, q.1 - 1);
                if !self.k.c.inside(x, y, z) || !self.outside(x, y, z) { continue }
                let edge = y == y0 || y == y1 - 1 || (wide > 3 && (a == 0 || a == wide - 1));
                self.k.put(x, y, z, if edge { half(rim) } else { st(of[((y - y0) / 5) as usize % of.len()], shape::PANEL + S as u16) });
            }
        }
        // the irons it hangs on
        for y in (y0 + 1..y1).step_by(6) { for a in [0, wide - 1] { let (x, z) = (q.0 + at + a, q.1 - 2); if self.k.c.inside(x, y, z) { self.k.soft(x, y, z, st(STEEL_DARK, shape::BEAM_Z)); } } }
    }
    /// Put something on the top of it: the part that stands on `q` and has `n` storeys.
    pub fn crown(&mut self, q: Rect, n: i32, what: Crown) {
        let (y, (x, z)) = (self.level(n), middle(q));
        let (w, d) = (q.2 - q.0 + 1, q.3 - q.1 + 1);
        let top = self.k.c.h;
        match what {
            Crown::Mast(high) => {
                let high = high.min(top - y - 3);
                for h in 1..high {
                    let r = if h < high / 3 { 2 } else if h < high * 2 / 3 { 1 } else { 0 };
                    if r == 0 { self.k.put(x, y + h, z, st(STEEL_DARK, shape::POST)); continue }
                    for a in -r..=r { for c in -r..=r { let e = (a as i32).abs().max((c as i32).abs()); if e != r { continue } let leg = (a as i32).abs() == r && (c as i32).abs() == r; if leg { self.k.put(x + a, y + h, z + c, st(STEEL_DARK, shape::WALL)); } else if h % 4 == 0 { self.k.put(x + a, y + h, z + c, st(STEEL_DARK, if (c as i32).abs() == r { shape::BEAM_X } else { shape::BEAM_Z })); } } }
                }
                for h in [high / 3, high * 2 / 3, high] { self.k.put(x, y + h, z, NEON_RED); }
                for (a, h) in [(2, high / 3 + 3), (-2, high / 3 + 5)] { self.k.soft(x + a, y + h, z, st(CONCRETE_WHITE, shape::PANEL + if a > 0 { W } else { E } as u16)); }
            }
            Crown::Screen(high, m) => {
                for h in 1..=high.min(top - y - 2) {
                    for px in q.0..=q.2 { for pz in q.1..=q.3 {
                        if px != q.0 && px != q.2 && pz != q.1 && pz != q.3 { continue }
                        let post = (px + pz - q.0 - q.1) % 4 == 0 || h == high;
                        self.k.put(px, y + h, pz, if post { m } else { st(m, shape::PANE) });
                    } }
                }
            }
            Crown::Halo(m) => {
                let r = (w.min(d) / 2 + 2).min(14) as f32;
                let ring: Vec<([i16; 3], State)> = (0..64).map(|i| { let a = i as f32 / 64.0 * std::f32::consts::TAU; ([(a.cos() * r).round() as i16, 0, (a.sin() * r).round() as i16], if i % 16 < 2 { STEEL_DARK } else { m }) }).collect::<std::collections::BTreeMap<_, _>>().into_iter().collect();
                self.k.mover(v(x as f32 + 0.5, (y + 9).min(top - 3) as f32 + 0.5, z as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.02 }, ring);
                for (a, c) in [(w / 2 - 2, 0), (2 - w / 2, 0), (0, d / 2 - 2), (0, 2 - d / 2)] { for h in 1..8 { self.k.soft(x + a, y + h, z + c, st(STEEL_DARK, shape::POST)); } }
            }
            Crown::Pad => {
                let r = (w.min(d) / 2 - 1).min(8);
                for a in -r..=r { for c in -r..=r { let e = (a as f32).hypot(c as f32); if e > r as f32 + 0.3 { continue } let letter = ((a as i32).abs() == 2 && (c as i32).abs() <= 3) || (c == 0 && (a as i32).abs() <= 2); self.k.put(x + a, y + 1, z + c, st(if e > r as f32 - 0.9 { HAZARD } else if letter { CONCRETE_WHITE } else { STEEL_DARK }, shape::SLAB)); } }
                for (a, c) in [(r, 0), (-r, 0), (0, r), (0, -r)] { self.k.put(x + a, y + 2, z + c, st(LAMP_WARM, shape::POST)); }
            }
            Crown::Steps(m, light) => {
                let (mut p, mut h) = (within(q, 2), y + 1);
                while p.2 - p.0 >= 3 && p.3 - p.1 >= 3 && h + 4 < top {
                    for k in 0..3 { for px in p.0..=p.2 { for pz in p.1..=p.3 { let rim = px == p.0 || px == p.2 || pz == p.1 || pz == p.3; if rim || k == 2 { self.k.put(px, h + k, pz, if k == 2 { m } else if (px + pz) % 3 == 1 { light } else { m }); } } } }
                    h += 3;
                    p = within(p, 2);
                }
                for k in 0..(top - h - 2).min(18) { self.k.put(x, h + k, z, st(if k % 6 == 5 { BRASS } else { STEEL }, if k < 8 { shape::WALL } else { shape::THIN })); }
            }
            Crown::Slope(m) => {
                let high = (w / 2).min(top - y - 2);
                for px in q.0..=q.2 { let t = (px - q.0) * high / (w - 1).max(1); for h in 1..=t.max(1) { for pz in [q.1, q.3] { self.k.put(px, y + h, pz, if h == t || px % 5 == 0 { STEEL_DARK } else { m }); } } for pz in q.1..=q.3 { self.k.put(px, y + t.max(1), pz, if pz % 5 == 0 { STEEL_DARK } else { m }); } }
                for pz in q.1..=q.3 { for h in 1..=high { self.k.put(q.2, y + h, pz, if pz % 5 == 0 || h == high { STEEL_DARK } else { m }); } }
            }
            Crown::Tanks => {
                for (i, (a, c)) in [(-w / 4, -d / 4), (w / 4, d / 5)].into_iter().enumerate() {
                    if w < 12 && i > 0 { continue }
                    let (cx, cz) = (x + a, z + c);
                    for (e, o) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] { for h in 1..=4 { self.k.put(cx + e, y + h, cz + o, st(STEEL_DARK, shape::POST)); } }
                    for h in 5..=9 { self.k.disc(cx as f32 + 0.5, cz as f32 + 0.5, 2.9, y + h, if h % 2 == 0 { DARK_OAK } else { st(SPRUCE, shape::CUBE) }); }
                    self.k.cone(cx as f32 + 0.5, y + 10, cz as f32 + 0.5, 3.6, 3, 0.0, ROOF_ASH, None);
                }
            }
        }
    }
}

/// What there is in the wall at a place, what stands before it, and what stands before that. `g`: the storey from where this wall begins, the row in
/// it (nought is the edge of the floor), and how many rows there are.
fn draw(skin: Skin, seed: u64, k: i32, n: i32, (f, h, high): (i32, i32, i32), end: bool) -> (State, State, State) {
    let r = |a: i32, b: i32| hash01(seed, &[a as i64, b as i64, n as i64]);
    // (the same read from either end)
    let m = k.min(n - 1 - k);
    let top = h == high - 1;
    match skin {
        Skin::Curtain { glass, post, band, every } => (if h == 0 { band } else if end { post } else { glass }, if m % every == 0 || end { flat(post) } else if h == 0 { flat(band) } else { AIR }, AIR),
        Skin::Piers { stone, panel, glass } => {
            let pier = m % 4 == 0 || m < 2;
            (if pier { stone } else if h == 0 { panel } else if h == 1 && f % 6 == 5 { panel } else { pane(glass) }, if pier { if m % 8 == 0 { stone } else { half(stone) } } else { AIR }, if m % 8 == 0 && !end { half(stone) } else { AIR })
        }
        Skin::Ribbon { wall, glass } => (if h <= 1 || m == 0 { wall } else { pane(glass) }, if h == 0 { shelf(wall) } else if h > 1 && m % 6 == 0 { flat(STEEL_DARK) } else { AIR }, AIR),
        Skin::Net { frame, glass } => {
            let bar = m % 4 == 0 || h == 0;
            (if bar { frame } else { glass }, if bar { frame } else { AIR }, if m % 4 == 0 && h == 0 { half(frame) } else { AIR })
        }
        Skin::Homes { wall, slab, rail, hue } => {
            let (flat_no, a) = (k / 6, k % 6);
            let c = hue[((flat_no + f / 3) % 3) as usize];
            let x = r(flat_no, f);
            let inside = if a == 0 || end { c } else if h == 0 || top { wall } else if a < 4 { pane(if x < 0.3 { GLASS_CURTAINED } else { WINDOW }) } else { wall };
            let near = if h == 0 { slab } else if a == 0 || k == n - 1 { st(c, shape::PANEL + W as u16) } else if h == 1 { lip(rail) } else if h == 2 && a == 5 && x > 0.45 { half(AC_UNIT) } else if h == 2 && (1..4).contains(&a) && x > 0.62 { lip([SAILCLOTH, AWNING_RED, AWNING_INDIGO, GINGHAM, CARPET_GREEN][(r(k, f) * 4.99) as usize]) } else { AIR };
            (inside, near, AIR)
        }
        Skin::Braced { glass, steel, .. } => (if h == 0 { steel } else { glass }, AIR, AIR),
        Skin::Plant { wall } => {
            let a = k % 9;
            (if a == 4 || a == 5 { VENT } else if h == 0 { RIVETED } else if r(k / 3, f) < 0.2 { GREEBLE_DARK } else { wall }, match a { 1 | 2 => half(PIPES), 7 if h == 1 => half(AC_UNIT), 4 | 5 if h % 2 == 1 => sill(STEEL_DARK), _ => AIR }, if a == 1 && (f * high + h) % 11 == 5 { flat(HAZARD) } else { AIR })
        }
        Skin::Pods { shell, glass } => {
            let (i, a) = ((k - 1).div_euclid(4), (k - 1).rem_euclid(4));
            let out = if (i + f) % 3 == 0 { 2 } else { 1 };
            if k == 0 || k > n - 2 || a == 3 || h == 0 || (k - 1) / 4 * 4 + 3 > n - 1 { return (STEEL_DARK, if h == 0 { AIR } else if r(k, 7) < 0.4 { half(PIPES) } else { AIR }, AIR) }
            let eye = a == 1 && h == 2;
            let hole = if r(i, f) < 0.35 { LAMP_WARM } else { glass };
            (if eye { pane(glass) } else { shell }, if eye && out == 1 { pane(hole) } else if eye { AIR } else { shell }, if out == 2 { if eye { pane(hole) } else { shell } } else if a == 1 && h == 1 && r(i, f + 50) < 0.4 { half(AC_UNIT) } else { AIR })
        }
        Skin::Tenants { signs, glass } => {
            let s = signs[((f * 7 + (k / 9) * 3) % 4) as usize];
            (if h == 0 || end { STEEL_DARK } else if h == 1 && f % 3 == 1 { CLAD_BLACK } else { glass }, if top { half(s) } else if h == 0 { shelf(STEEL_DARK) } else if m % 9 == 0 { flat(STEEL_DARK) } else if h == 1 && r(k, f) < 0.12 { half(AC_UNIT) } else { AIR }, AIR)
        }
        Skin::Brick { wall, stone, glass } => {
            let a = m % 4;
            let open = (a == 1 || a == 2) && m > 0 && h > 0 && !(h == 1 && f % 4 == 3);
            (if h == 0 && f % 3 == 0 { stone } else if open && h >= 1 { if h == 1 { stone } else { pane(glass) } } else { wall }, if h == 0 && f % 3 == 0 { half(stone) } else if open && h == 1 { shelf(stone) } else if end { half(stone) } else { AIR }, AIR)
        }
        Skin::Blank { wall, joint, every } => (if (m % every == 0 && m > 0) || h == 0 && f % 2 == 0 { joint } else { wall }, if end { flat(joint) } else { AIR }, AIR),
        Skin::Fins { fin, glass, band } => (if h == 0 { band } else { glass }, if k % 3 == 0 || end { st(fin, shape::BEAM_Z) } else if h == 0 { half(band) } else { AIR }, if k % 3 == 0 { st(fin, shape::BEAM_Z) } else { AIR }),
    }
}
