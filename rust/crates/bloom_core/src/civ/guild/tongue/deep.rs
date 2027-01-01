//! The Deepworks build as the seam goes: in rows, quickly, and out of what the train brings.
//!
//! A shift's house is a vault of sheet iron on a foot of brick; it comes flat on a wagon and stands in two days. Where the seam
//! has lasted there are terraces of brick with a stack to every fire, and behind them works with a roof like a saw, for the
//! light. Whoever owns the hole builds in black brick and brass. Only where there is work for an engine is there one: a beam
//! that goes up and down over a foundry or a pump house, a belt wheel on the wall of a smithy.

use super::super::art::Art;
use super::super::deck::On;
use super::super::gene::Of;
use super::super::roof::{Form, Spot};
use super::super::wall::*;
use super::super::works::cog;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::plan::Order;
use crate::rng::hash01;
use crate::world::block::*;

pub struct Deep;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// a vault of sheet iron on a foot of brick
    Vault,
    /// brick, and a roof with teeth
    Shed,
    /// timber from the pit, and whatever keeps the rain off
    Prop,
    /// brick and brass: whoever owns the hole
    Brass,
}

/// Sheets that have been mended with other sheets.
fn sheets(m: Id, x: i32, y: i32, z: i32, _: &Spot) -> Id {
    let r = hash01(75, &[x as i64 / 2, y as i64, z as i64 / 2]);
    match m { CORRUGATED => if r < 0.24 { CORRUGATED_RUST } else { m }, RIVETED => if r < 0.14 { RUST_PLATE } else { m }, _ => m }
}

const LOW: Art = &["g", "g", "w/_"];
const GRID: Art = &["l", "l", "w/_"];
const GRID_TALL: Art = &["l", "l", "l", "w/_"];
const PORT: Art = &["w/y", "k", "w/y"];
const STEAM: Art = &["w/z ", "w/z ", "W/z "];
const PROPS: Art = &["p/^", "g", "p/_"];
const SHOP: Art = &["S/S", "G", "G", "t/-"];
const SHUT: Art = &["w", "B", "w"];

impl Deep {
    fn way(b: &Build) -> Way {
        let g = b.g.get(Of::Mass);
        match (b.a.cat, b.tier()) {
            (Cat::Craft | Cat::Works, 0..=2) => if g < 9 { Way::Shed } else { Way::Vault },
            (_, 0) => if g < 9 { Way::Prop } else { Way::Vault },
            (_, 1) => if g < 5 { Way::Prop } else if g < 12 { Way::Vault } else { Way::Shed },
            (_, 2) => if g < 8 { Way::Vault } else { Way::Shed },
            _ => if g < 4 { Way::Vault } else { Way::Brass },
        }
    }
}

impl Tongue for Deep {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        b.top(Form::Barrel(0.85), q, floor, along_x, 0.0);
    }
    fn room(&self, _: &Order) -> [i32; 4] {
        [2, 1, 1, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let way = Self::way(b);
        let hue = b.g.get(Of::Hue) as usize;
        let of = |v: &[Id]| v[hue * v.len() / 16];
        let m = &mut b.m;
        m.base = if t >= 3 { RUSTIC_DARK } else { DEEP_COBBLE };
        (m.wall, m.upper, m.frame, m.trim, m.roof) = match way {
            Way::Vault => (of(&[DARK_BRICK, BROWN_BRICK, DEEP_COBBLE, RED_BRICK]), of(&[CORRUGATED, SIDING_PEELING, CORRUGATED, CORRUGATED_RUST]), STEEL_DARK, STEEL_DARK, of(&[CORRUGATED, CORRUGATED, CORRUGATED_RUST, CORRUGATED])),
            Way::Shed => (of(&[RED_BRICK, DARK_BRICK, BROWN_BRICK, BRICK_DIAPER]), of(&[RED_BRICK, DARK_BRICK, BROWN_BRICK, BRICK_DIAPER]), BROWN_BRICK, STEEL_DARK, of(&[CORRUGATED, CORRUGATED_RUST, ROOF_SLATE, CORRUGATED])),
            Way::Prop => (of(&[MINE_TIMBER, BATTEN_TAR, TARRED, GREY_WOOD]), of(&[CORRUGATED_RUST, TARRED, SIDING_PEELING, CORRUGATED]), MINE_TIMBER, RUST_PLATE, CORRUGATED),
            Way::Brass => (BLACK_BRICK, of(&[BLACK_BRICK, DARK_BRICK, BRICK_DIAPER]), RUSTIC_DARK, BRASS, of(&[ROOF_COPPER, ROOF_SLATE, VERDIGRIS])),
        };
        m.accent = if matches!(b.a.cat, Cat::Craft | Cat::Works) { b.g.pick(Of::Stone, &[VENT, RIVETED, VENT, PIPES_BRASS]) } else { m.trim };
        m.cornice = m.trim;
        m.sill = STEEL_DARK;
        m.ridge = m.trim;
        m.verge = m.trim;
        m.gable = m.upper;
        m.bond = sheets;
        m.glass = b.g.pick(Of::Window, &[WINDOW, PANES, WINDOW, GLASS_AMBER]);
        m.shop = WINDOW;
        m.shutter = if t == 1 { RUST_PLATE } else { AIR };
        m.door = [DOOR_PLANK, DOOR_PLANK, DOOR_STEEL, DOOR_STEEL, DOOR_BLACK][t];
        m.awning = AWNING_OCHRE;
        m.stripe = CORRUGATED;
        m.rail = RAILING;
        m.metal = if way == Way::Brass { BRASS } else { STEEL_DARK };
        m.pipe = if t >= 3 { PIPES_BRASS } else { PIPES };
        m.lamp = LANTERN;
        m.chimney = if t == 0 { PIPES } else { DARK_BRICK };
        m.pave = if t >= 3 { PAVER_DARK } else { CINDER };
        let s = &mut b.sh.st;
        s.inner = [GREY_WOOD, TARRED, RIVETED, PANEL_DARK, DAMASK_GREEN][t];
        s.floor = [GRAVEL, GREY_WOOD, TREAD_PLATE, DARK_OAK, BLACK_MARBLE][t];
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let way = Self::way(b);
        b.levels(n, 0, b.a.tall.clamp(3, 8), if way == Way::Brass { 4 } else { 3 });
        let body = (x0, z0, x1, z1);
        b.wing(body, 0, n);
        let row = b.sh.attached[1] || b.sh.attached[3];
        match way {
            Way::Vault => {
                // one drum, or, where it is broad, two side by side
                if w >= 13 {
                    let h = w / 2;
                    b.top(Form::Barrel(0.95), (x0, z0, x0 + h - 1, z1), n, false, 0.0);
                    b.top(Form::Barrel(0.95), (x0 + h, z0, x1, z1), n, false, 0.0);
                } else {
                    b.top(Form::Barrel(0.95), body, n, d < w || row && w > 9, 0.0);
                }
            }
            Way::Shed => { b.top(if b.a.cat == Cat::Home || w < 9 { Form::Gable(0.7) } else { Form::Saw(5) }, body, n, true, 0.0); }
            Way::Prop => { b.top(if b.g.coin(5, 0.5) { Form::Shed(0.4, 2) } else { Form::Gable(0.75) }, body, n, w >= d || row, 1.0); }
            Way::Brass => {
                b.top(Form::Mansard(3.0), body, n, w >= d, 1.0);
            }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let way = Self::way(b);
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] {
                    continue;
                }
                let iron = way == Way::Vault && f > 0;
                let bay = if iron { 1 } else { b.g.pick(Of::Rhythm, &[2, 3, 2, 4]) };
                let v = rhythm(q.len, bay, if iron { 2 } else { 1 }, 1);
                if f == 0 && q.front {
                    b.way_in(&q, &v, &Fronts { shop: SHOP, house: if way == Way::Prop { PROPS } else { LOW }, shut: SHUT });
                } else {
                    for (i, (u, w)) in v.iter().enumerate() {
                        let steam = b.g.coin(f as i64 * 17 + i as i64 * 3 + q.dir as i64, 0.18);
                        let art = if b.sh.sealed && f < 2 { SHUT } else if steam { STEAM } else if iron { PORT } else if way == Way::Prop { LOW } else if q.high() > 4 { GRID_TALL } else { GRID };
                        b.bay(&q, *u, *w, art);
                    }
                }
                for u in 0..q.len {
                    let edge = u == 0 || u == q.len - 1;
                    let pier = edge || v.iter().all(|(a, w)| u < *a || u >= a + w);
                    if !pier { continue }
                    for y in q.lo + 1..q.hi {
                        match way {
                            Way::Prop => if edge || u % 3 == 0 { b.wall(&q, u, y, m.frame) },
                            // hoops round the drum
                            Way::Vault if f > 0 => { if u % 3 == 0 { b.on(&q, u, y, flat(m.trim)); } }
                            Way::Shed | Way::Brass => if edge || q.len > 8 && u % 2 == 0 { b.on(&q, u, y, half(m.frame)); },
                            _ => {}
                        }
                    }
                }
                if f > 0 || q.last {
                    b.course(&q, if q.last { q.hi } else { q.lo }, if way == Way::Brass { corbel(m.trim) } else { flat(m.metal) });
                }
            }
        }
        if way != Way::Brass && n > 1 && b.g.get(Of::Foot) >= 6 {
            self.outer_stair(b);
        }
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        let way = Self::way(b);
        let (x0, z0, x1, z1) = b.body;
        // a stack for every fire, and there are several
        let n = if matches!(b.a.cat, Cat::Craft | Cat::Works) { 2 } else { 1 };
        for i in 0..n {
            let x = if (b.g.get(Of::Whim) as i32 + i) % 2 == 0 { x0 + 1 } else { x1 - 1 };
            let z = z1 - 1 - i * 2;
            let Some(top) = b.eaves(x, z) else { continue };
            let from = b.sh.ys[b.sh.wings[0].to as usize] + 1;
            let to = top.ceil() as i32 + if n > 1 { 11 } else { 4 } + b.g.one(Of::Tall, 4) as i32;
            for y in from..=to {
                let s = if n > 1 { m.chimney } else { st(m.chimney, shape::WALL) };
                b.k.put(x, y, z, if y == to - 1 { HAZARD_IF(n > 1, s) } else { s });
                if n > 1 && y < to - 3 {
                    for (a, c) in DIR { b.k.soft(x + a, y, z + c, st(m.chimney, shape::PANEL + (((DIR.iter().position(|q| *q == (a, c)).unwrap_or(0)) + 2) % 4) as u16)); }
                }
            }
            b.k.put(x, to + 1, z, st(m.metal, shape::WALL));
            b.k.smoke(x, to + 2, z);
        }
        for g in b.gables.clone() {
            if b.sh.attached[g.q.dir] || g.y - g.base < 2 {
                continue;
            }
            // a vault has a vent in the end of it, over the window
            if way == Way::Vault {
                b.wall(&g.q, g.u, g.base + 1, pane(WINDOW));
                if b.solid(&g.q, g.u, g.base + 2) { b.on(&g.q, g.u, g.base + 2, flat(VENT)); }
            } else {
                b.glaze(&g.q, g.u, 1, g.base + 1, g.base + 1, m.glass);
            }
        }
        if b.tops.iter().all(|t| t.form == Form::Flat) {
            b.parapet(1, m.upper, low(m.trim));
            b.clutter(b.sh.storeys() - 1, 3, &[On::Duct, On::Cooler]);
        }
    }

    /// The beam: a post on the roof, a beam on the post, a rod at one end and a weight at the other.
    fn heart(&self, b: &mut Build) {
        let m = b.m;
        let (x0, z0, x1, z1) = b.body;
        // (nobody has an engine in a bedroom)
        if x1 - x0 < 6 || !matches!(b.a.cat, Cat::Craft | Cat::Works) {
            return;
        }
        if matches!(b.kin, FOUNDRY | GENERATOR | SAWMILL | MASON | BREWERY | FACTORY | GLASSWORKS) {
            // the beam of the engine that drives the hammers, or the pump
            let (cx, cz) = ((x0 + x1) / 2, (z0 + z1) / 2);
            let Some(top) = b.eaves(cx, cz) else { return };
            let y = top.ceil() as i32;
            let from = b.sh.ys[b.sh.wings[0].to as usize] + 1;
            for k in from..y + 2 {
                if b.k.c.get(cx, k, cz) == AIR || b.k.c.get(cx, k, cz) == KEEP { b.k.put(cx, k, cz, st(STEEL_DARK, shape::CUBE)); }
            }
            let long = ((x1 - x0) / 2).min(5) as i16;
            let mut c: Vec<([i16; 3], State)> = (-long..=long).map(|a| ([a, 0, 0], st(if a.abs() % 2 == 0 { RIVETED } else { RUST_PLATE }, if a.abs() < 2 { shape::CUBE } else { shape::SLAB_TOP }))).collect();
            c.push(([long, -1, 0], RIVETED));
            c.push(([-long, -1, 0], st(STEEL_DARK, shape::THIN)));
            c.push(([-long, -2, 0], st(STEEL_DARK, shape::THIN)));
            b.moves(v(cx as f32 + 0.5, y as f32 + 2.5, cz as f32 + 0.5), Motion::Swing { axis: 2, far: 0.16, every: 6.4, late: b.g.much(Of::Whim) }, c, true);
        } else if let Some(q) = b.faces(0).into_iter().find(|q| q.front) {
            // the wheel on the wall that the belt of every bench inside comes from
            let u = if b.g.get(Of::Whim) & 1 == 0 { 1 } else { q.len - 2 };
            let y = q.hi + 1;
            if b.room_before(&q, u - 1, u + 1, y, 1) && b.sh.storeys() > 1 {
                let at = b.point(&q, u, y, 1);
                let (axis, _) = b.axes(&q);
                b.moves(at, Motion::Spin { axis, rate: 0.12 }, cog(1, axis, m.metal, BRASS), true);
            }
        }
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, m.wall);
            }
        }
        b.wall(q, d, q.lo + 3, if q.high() > 3 { pane(PANES_LIT) } else { m.trim });
        b.door(q, d, m.door);
        for s in [d - 1, d + 1] {
            for y in q.lo + 1..=q.lo + 3 {
                b.on(q, s, y, flat(m.trim));
            }
        }
        for s in d - 1..=d + 1 {
            b.on(q, s, q.lo + 4.min(q.high() + 1), slope(CORRUGATED_RUST));
        }
        b.on(q, if d + 2 < q.len { d + 2 } else { d - 2 }, q.lo + 3, m.lamp);
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi + 1, z, q.dir);
    }

    fn portal(&self, b: &mut Build, q: &Face) {
        // the door of a safe, for people
        let m = b.m;
        let mid = q.mid();
        for u in mid - 3..=mid + 3 {
            for y in q.lo + 1..=q.hi + 1 {
                let (a, k) = ((u - mid) as f32, (y - q.lo) as f32 - 2.0);
                let r = a.hypot(k);
                b.bare(q, u, y, 1);
                if r <= 3.4 && r > 2.4 {
                    b.off(q, u, y, 1, if (u + y) % 2 == 0 { half(m.trim) } else { half(RIVETED) });
                } else if r <= 2.4 && y < q.hi {
                    b.wall(q, u, y, if y > q.lo + 2 { pane(PANES_LIT) } else { RIVETED });
                }
            }
        }
        b.door(q, mid, m.door);
        b.door(q, mid - 1, m.door);
        b.off(q, mid + 2, q.lo + 3, 2, m.lamp);
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Pyramid(1.0), q, floor, true, 1.0).m = Some(if b.tier() >= 3 { ROOF_COPPER } else { CORRUGATED });
    }

    fn ink(&self, b: &Build, c: u8, u: i32, f: i32) -> Option<State> {
        let m = &b.m;
        Some(match c {
            // a window of small panes; behind some of them there is always somebody
            b'l' => if hash01(b.g.0, &[u as i64 / 3, f as i64, 9]) < 0.3 { pane(PANES_LIT) } else { pane(m.glass) },
            b'k' => pane(GLASS_AMBER),
            b'W' => VENT,
            b'S' => CORRUGATED,
            b'p' => m.frame,
            _ => return None,
        })
    }
}
#[allow(non_snake_case)]
fn HAZARD_IF(yes: bool, s: State) -> State {
    if yes { HAZARD } else { s }
}

impl Deep {
    /// Iron steps up the front of it to a landing and a second door.
    fn outer_stair(&self, b: &mut Build) {
        let Some(q) = b.faces(0).into_iter().find(|q| q.front) else { return };
        let Some(w) = b.faces(1).into_iter().filter(|w| w.dir == N).max_by_key(|w| w.len) else { return };
        if q.len < 9 || w.len < 9 {
            return;
        }
        // along the wall, away from the door, in the second row, so that one can still get by
        let door = b.sh.doors.first().map_or(q.mid(), |d| (0..q.len).find(|u| q.at(*u, 0).0 == d.0).unwrap_or(0));
        let left = door > q.len / 2;
        let high = w.lo;
        let u0 = if left { 0 } else { q.len - 1 };
        let step = if left { 1 } else { -1 };
        if high > q.len - 3 {
            return;
        }
        for k in 0..3 {
            let u = u0 + step * k;
            b.bare(&w, u, w.lo + 1, 1);
            b.off(&w, u, w.lo, 1, shelf(TREAD_PLATE));
            b.off(&w, u, w.lo + 1, 1, lip(b.m.rail));
        }
        for y in 1..=w.lo {
            b.off(&w, u0, y - 1 + 1, 2, KEEP_OR(st(LADDER, S as u16)));
        }
        let _ = high;
    }
}
#[allow(non_snake_case)]
fn KEEP_OR(s: State) -> State {
    s
}
