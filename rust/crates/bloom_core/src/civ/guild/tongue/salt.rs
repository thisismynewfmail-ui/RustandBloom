//! The Saltmarch builds as it builds boats: of boards, tarred and painted, and tight.
//!
//! The foot is of stone, for twice a year the sea comes in to have a look, and the boards are painted with whatever was left
//! from the boat. Steep roofs, white edges, shutters that shut. Whoever waits for somebody has a railed walk on the ridge to
//! wait on, and the watch has a mast with a yard to hoist signals from. On the gable of a store or a fish house is a beam with
//! a winch; it is for the nets. The hook is cleaned more often than one would for nets.

use super::super::art::Art;
use super::super::gene::Of;
use super::super::roof::{Form, Spot};
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::plan::Order;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::props::p;

pub struct Salt;

/// Planks with tar in the seams, and here and there what has grown on them.
fn planks(m: Id, x: i32, y: i32, z: i32, s: &Spot) -> Id {
    let r = hash01(76, &[x as i64, y as i64, z as i64]);
    if matches!(m, TARRED | HULL_RED | HULL_GREEN) && s.rim < 1.6 && r < 0.3 { BARNACLES } else if r < 0.04 { DRIFTWOOD } else { m }
}

/// foot, walls below, walls above, posts, trim, roof
type Pal = (Id, Id, Id, Id, Id, Id);
const PALS: [&[Pal]; 5] = [
    &[(DRIFTWOOD, DRIFTWOOD, SIDING_PEELING, GREY_WOOD, GREY_WOOD, TARRED), (BARNACLES, TARRED, DRIFTWOOD, GREY_WOOD, DRIFTWOOD, CORRUGATED_RUST)],
    &[(BARNACLES, SIDING_TEAL, SIDING_TEAL, DRIFTWOOD, SIDING_WHITE, TARRED), (FIELD_STONE, TARRED, SIDING_WHITE, GREY_WOOD, SIDING_WHITE, ROOF_WOOD), (FIELD_STONE, SIDING_PEELING, SIDING_BLUE, GREY_WOOD, SIDING_WHITE, HULL_RED)],
    &[
        (FIELD_STONE, SIDING_BLUE, SIDING_WHITE, OAK, SIDING_WHITE, TARRED), (FIELD_STONE, SIDING_YELLOW, SIDING_YELLOW, OAK, SIDING_WHITE, HULL_GREEN), (LIMESTONE, SIDING_RED, SIDING_RED, OAK, SIDING_WHITE, TARRED),
        (FIELD_STONE, PLASTER_WHITE, SIDING_TEAL, OAK, SIDING_WHITE, HULL_RED), (FIELD_STONE, SIDING_GREEN, SIDING_WHITE, OAK, OAK, ROOF_SLATE),
    ],
    &[(LIMESTONE_BRICK, PLASTER_WHITE, SIDING_WHITE, TEAK, SIDING_BLUE, HULL_GREEN), (LIMESTONE_BRICK, SIDING_WHITE, SIDING_BLUE, TEAK, SIDING_WHITE, ROOF_SCALE), (LIMESTONE_BRICK, WHITE_BRICK, SIDING_WHITE, TEAK, GILT, TARRED)],
    &[(ASHLAR_WHITE, PLASTER_WHITE, SIDING_WHITE, TEAK, GILT, ROOF_PATINA), (ASHLAR_WHITE, TEAK, TEAK, GILT, GILT, TARRED)],
];

const LOW: Art = &["g", "g", "w/_"];
const STERN: Art = &["t/i", "a", "a", "x/n"];
const STERN_LOW: Art = &["a", "a", "x/n"];
const ROUND: Art = &["w", "o/ ", "w"];
const PAIR: Art = &["g", "g", "w/="];
const RAILED: Art = &["g", "g", "g/r"];
const SHOP: Art = &["t/~", "G", "G", "t/-"];
const SHOP_LOW: Art = &["G/~", "G", "t/-"];
const SHUT: Art = &["w", "B", "w"];

impl Tongue for Salt {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        b.top(Form::Gambrel, q, floor, along_x, 1.0);
    }
    fn room(&self, _: &Order) -> [i32; 4] {
        [2, 1, 2, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let p = b.g.pick(Of::Hue, PALS[t]);
        let m = &mut b.m;
        (m.base, m.wall, m.upper, m.frame, m.trim, m.roof) = p;
        m.accent = b.g.pick(Of::Stone, &[PANEL_OAK, TEAK, FRIEZE_GOLD, HULL_RED]);
        if t < 3 && m.accent == FRIEZE_GOLD { m.accent = TEAK; }
        m.cornice = m.trim;
        m.sill = m.trim;
        m.ridge = if t >= 3 { GILT } else { m.frame };
        m.verge = m.trim;
        m.gable = m.upper;
        m.bond = planks;
        m.glass = b.g.pick(Of::Window, &[WINDOW, GLASS_CURTAINED, WINDOW, GLASS_AMBER]);
        m.shop = GLASS_SHOP;
        m.shutter = if t == 0 { AIR } else { b.g.pick(Of::Eyes, &[SHUTTER_WHITE, AIR, SHUTTER_BLUE, SHUTTER_GREEN, AIR]) };
        m.door = b.g.pick(Of::Whim, &[DOOR_BLUE, DOOR_PLANK, DOOR_GREEN, DOOR_WHITE]);
        m.awning = b.g.pick(Of::Hue, &[AWNING_INDIGO, AWNING_RED, AWNING_GREEN]);
        m.stripe = SAILCLOTH;
        m.rail = if t >= 3 { BALUSTER } else { NETTING };
        m.metal = IRON;
        m.pipe = ROPE_BALE;
        m.lamp = LANTERN;
        m.chimney = if t < 2 { FIELD_STONE } else { WHITE_BRICK };
        m.pave = DRIFTWOOD;
        let s = &mut b.sh.st;
        s.inner = [DRIFTWOOD, SIDING_WHITE, SIDING_BLUE, TEAK, TEAK][t];
        s.ceil = TARRED;
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let public = b.a.cat != Cat::Home;
        // on posts, where it may (`feet`)
        let up = if public || b.tier() == 0 { 1 } else { b.g.one(Of::Foot, 3) as i32 };
        b.levels(n, up, if public { b.a.tall.clamp(4, 6) } else { 3 }, 3);
        let body = (x0, z0, x1, z1);
        let lean = (n > 1) as i32;
        b.wing(body, 0, if lean > 0 { 1 } else { n });
        let top = (x0, z0 - lean, x1, z1);
        if lean > 0 {
            b.wing(top, 1, n);
        }
        let row = b.sh.attached[1] || b.sh.attached[3];
        let hull = b.g.get(Of::Crown);
        let over = if lean > 0 { top } else { body };
        if hull >= 6 && w.min(d) <= 13 {
            // a ship, keel up: its bows over the street, or its side
            let along = if row && w <= 10 { false } else { w > d };
            b.top(Form::Hull(1.25), over, n, along, if row { 0.0 } else { 1.0 });
        } else {
            let pitch = 1.0 + 0.4 * b.g.much(Of::Pitch);
            b.top(if hull < 2 { Form::Gambrel } else { Form::Gable(pitch) }, over, n, !(w <= 9), 1.0);
            if w > 9 {
                let half = (w / 4).clamp(2, 4);
                let c = if b.g.get(Of::Whim) & 1 == 0 { x0 + half } else { x1 - half };
                b.top(Form::Gable(pitch + 0.2), (c - half, z0 - lean, c + half, (z0 + z1) / 2), n, false, 1.0);
            }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        for f in 0..n {
            for q in b.faces(f) {
                for u in [0, q.len - 1] {
                    for y in q.lo + 1..q.hi {
                        b.wall(&q, u, y, m.frame);
                    }
                }
                if b.sh.attached[q.dir] {
                    continue;
                }
                let bay = b.g.pick(Of::Rhythm, &[2, 1, 2, 3]);
                let v = rhythm(q.len, bay.min(q.len - 2).max(1), 1, 1);
                if f == 0 && q.front {
                    b.way_in(&q, &v, &Fronts { shop: if q.high() >= 4 { SHOP } else { SHOP_LOW }, house: LOW, shut: SHUT });
                } else if f == 1 && q.dir == N && q.len >= 7 && b.g.get(Of::Show) >= 6 {
                    // the stern of something that was called after somebody
                    for u in 1..q.len - 1 {
                        for y in q.lo + 1..q.hi { b.wall(&q, u, y, m.accent); }
                    }
                    for (u, w) in rhythm(q.len, 2, 1, 1) {
                        b.bay(&q, u, w, if q.high() > 3 { STERN } else { STERN_LOW });
                    }
                    b.course(&q, q.lo, corbel(m.accent));
                } else {
                    for (i, (u, w)) in v.iter().enumerate() {
                        let art = if b.sh.sealed { SHUT } else { [PAIR, ROUND, LOW, RAILED][(i + f as usize + b.g.one(Of::Window, 4)) % if f == 0 { 3 } else { 4 }] };
                        b.bay(&q, *u, *w, art);
                        if art == LOW { b.shutters(&q, *u, *w, q.lo + 2, q.lo + 3, m.shutter); }
                    }
                }
            }
        }
        self.feet(b);
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        for g in b.gables.clone() {
            if b.sh.attached[g.q.dir] || g.y - g.base < 2 {
                continue;
            }
            b.wall(&g.q, g.u, g.base + 1, pane(GLASS_AMBER));
            // whoever was nailed to the bows of it
            if g.q.dir == N && b.g.get(Of::Show) >= 9 {
                let (x, z) = g.q.at(g.u, 1);
                b.k.prop(p::FIGUREHEAD, x as f32 + 0.5, g.base as f32 + 1.4, z as f32 + 0.5, g.q.dir as f32);
            }
        }
        let (x0, z0, x1, z1) = b.body;
        let (x, z) = ((x0 + x1) / 2, (z0 + z1) / 2);
        if matches!(b.kin, WATCH_HOUSE | TOWN_HALL) {
            self.signals(b, x, z);
        } else if b.tier() >= 2 && b.g.get(Of::Show) >= 8 && x1 - x0 >= 8 && matches!(b.a.cat, Cat::Home) {
            self.walk(b, x, z);
        }
        // the smoke goes out through a pipe of bricks
        let x = if b.g.get(Of::Whim) & 2 == 0 { x0 + 1 } else { x1 - 1 };
        let z = (z0 + z1) / 2 + 1;
        if let (Some(top), false) = (b.eaves(x, z), b.sh.sealed) {
            let to = top.ceil() as i32 + 2;
            for y in b.sh.ys[b.sh.storeys().min(b.sh.wings[0].to.max(1)) as usize] + 1..=to {
                b.k.put(x, y, z, m.chimney);
            }
            b.k.put(x, to + 1, z, st(m.chimney, shape::WALL));
            b.k.smoke(x, to + 2, z);
        }
    }

    /// A hook on a rope, over the door.
    fn heart(&self, b: &mut Build) {
        // a winch over the doors of whoever has something to lift
        if !matches!(b.a.cat, Cat::Craft | Cat::Works | Cat::Farm) && !matches!(b.kin, GENERAL | GROCER) {
            return;
        }
        let Some(g) = b.gables.iter().find(|g| g.q.dir == N && g.y - g.base >= 3).copied() else { return };
        b.put(&g.q, g.u, g.y, 1, joist(OAK_LOG));
        b.hoist(&g.q, g.u, g.y, b.sh.ys[1] + 1, NETTING);
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, m.wall);
            }
        }
        b.wall(q, d, q.lo + 3, if q.high() > 3 { pane(m.glass) } else { m.trim });
        b.door(q, d, m.door);
        // two ribs of something large, that meet over the door
        for s in [d - 1, d + 1] {
            for y in q.lo + 1..=q.lo + 2 {
                b.on(q, s, y, post(BONE_BRICK));
            }
            b.on(q, s, q.lo + 3, stair(BONE_BRICK, if s < d { E } else { W }));
        }
        b.on(q, d, q.lo + 4, low(BONE_BRICK));
        b.on(q, if d + 2 < q.len { d + 2 } else { d - 2 }, q.lo + 3, m.lamp);
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi + 1, z, q.dir);
    }

    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        b.temple_front(q);
        let mid = q.mid();
        let (x, z) = q.at(mid, 1);
        b.k.prop(p::ANCHOR, x as f32 + 0.5, q.hi as f32 + 1.0, z as f32 + 0.3, q.dir as f32);
        let _ = m;
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Pyramid(1.5), q, floor, true, 1.0);
    }

    fn ink(&self, _: &Build, c: u8, _: i32, _: i32) -> Option<State> {
        Some(match c {
            b'a' => pane(GLASS_AMBER),
            b'o' => pane(GLASS_ROSE_OR),
            _ => return None,
        })
    }
}
/// What a round window is glazed with.
const GLASS_ROSE_OR: Id = GLASS_GREEN;

impl Salt {
    /// Where the floor is off the ground, one sees what it stands on.
    fn feet(&self, b: &mut Build) {
        let y = b.sh.ys[0];
        if y < 1 {
            return;
        }
        let m = b.m;
        for q in b.faces(0) {
            for u in 0..q.len {
                for k in 0..y {
                    b.put(&q, u, k + 0, 0, if u % 2 == 0 { st(OAK_LOG, shape::CUBE) } else { m.base });
                }
            }
        }
    }
}

impl Salt {
    /// A mast with a yard, for signals: whoever keeps the watch can be read from the sea.
    fn signals(&self, b: &mut Build, x: i32, z: i32) {
        let Some(top) = b.eaves(x, z) else { return };
        let y0 = b.sh.ys[b.sh.storeys() as usize].min(top as i32);
        let (y, h) = (top.ceil() as i32, 10);
        for k in y0 + 1..y + h {
            let g = b.k.c.get(x, k, z);
            if g == KEEP || g == AIR || k > y - 2 { b.k.put(x, k, z, st(OAK_LOG, if k < y + 2 { shape::CUBE } else { shape::WALL })); }
        }
        for a in -2..=2i32 {
            b.k.soft(x + a, y + h - 4, z, st(OAK_LOG, shape::BEAM_X));
        }
        // black balls hoisted for a storm, and a flag
        for (a, late) in [(-2i32, 0.0), (2, 0.5)] {
            b.moves(v(x as f32 + a as f32 + 0.5, (y + 2) as f32 + 0.5, z as f32 + 0.5), Motion::Slide { axis: 1, far: (h - 8) as f32, every: 90.0, rest: 0.42, late }, vec![([0, 0, 0], st(TARRED, shape::WALL))], false);
        }
        let flag = vec![([0, 0, 0], st(CLAD_RED, shape::PANE)), ([1, 0, 0], st(SAILCLOTH, shape::PANE))];
        b.moves(v(x as f32 + 0.9, (y + h) as f32 - 0.5, z as f32 + 0.5), Motion::Swing { axis: 1, far: 0.35, every: 3.1, late: 0.0 }, flag, false);
    }
    /// A railed walk on the ridge, and somebody has stood on it a great deal.
    fn walk(&self, b: &mut Build, x: i32, z: i32) {
        let m = b.m;
        let Some(top) = b.eaves(x, z) else { return };
        let y = top.ceil() as i32;
        let n = b.sh.ys[b.sh.storeys() as usize];
        for a in -2..=2i32 {
            for c in -2..=2i32 {
                // the posts go down through the slope of the roof
                let edge = a.abs() == 2 || c.abs() == 2;
                if a.abs() == 2 && c.abs() == 2 {
                    for k in (n + 1..y).rev() {
                        if matches!(b.k.c.get(x + a, k, z + c), KEEP | AIR) { b.k.put(x + a, k, z + c, st(m.trim, shape::POST)); } else { break }
                    }
                }
                b.k.put(x + a, y, z + c, low(OAK));
                if edge { b.k.put(x + a, y + 1, z + c, st(m.trim, shape::FENCE)); }
            }
        }
    }
}
