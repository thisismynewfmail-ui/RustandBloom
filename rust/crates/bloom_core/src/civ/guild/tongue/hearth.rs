//! Hearthvale builds with what fell in the last storm.
//!
//! A foot of field stone, and on it a frame of whole trees: every storey leans a little farther out over the lane than the one
//! under it, because that is how one gets a larger bedroom out of the same plot. Between the posts there is clay and horsehair.
//! The roof is steep and goes down over the windows like a hat. Nothing is quite upright. And because they grind, full, saw
//! and churn, there is a wheel in every house: it turns in a round hole under the ridge with a light behind it, and the whole
//! street hears if one of them has stopped.

use super::super::art::Art;
use super::super::gene::Of;
use super::super::roof::{Form, Gable, Spot};
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::plan::Order;
use crate::civ::shell::Front;
use crate::rng::hash01;
use crate::world::block::*;

pub struct Hearth;

/// Thatch in bands, and moss on the side the sun does not come to.
fn thatch(m: Id, x: i32, y: i32, z: i32, s: &Spot) -> Id {
    if s.ridge < 1.7 { HAY } else if hash01(71, &[x as i64 / 2, y as i64 / 2, z as i64 / 2]) < 0.05 { ROOF_MOSS } else { m }
}
/// Tiles with one here and there that somebody had to replace.
fn tiled(m: Id, x: i32, y: i32, z: i32, _: &Spot) -> Id {
    let r = hash01(72, &[x as i64, y as i64, z as i64]);
    if r < 0.04 { ROOF_BROWN } else if r < 0.055 { ROOF_MOSS } else { m }
}

/// What they paint and lay it with, from the hovel to the squire's: foot, ground walls, upper walls, timber, trim, roof, gable.
type Pal = (Id, Id, Id, Id, Id, Id, Id);
const PALS: [&[Pal]; 5] = [
    &[(MOSSY_COBBLE, GREY_WOOD, DRIFTWOOD, GREY_WOOD, GREY_WOOD, ROOF_MOSS, GREY_WOOD), (COBBLE, MOSSY_COBBLE, FRAME, GREY_WOOD, GREY_WOOD, THATCH, GREY_WOOD), (COBBLE, BATTEN_PALE, BATTEN_PALE, GREY_WOOD, SPRUCE, ROOF_WOOD, GREY_WOOD)],
    &[(COBBLE, FIELD_STONE, FRAME, SPRUCE, SPRUCE, THATCH, FRAME), (MOSSY_COBBLE, FRAME_BRICK, FRAME, DARK_OAK, SPRUCE, ROOF_WOOD, FRAME), (FIELD_STONE, COBBLE, PLASTER_CREAM, DARK_OAK, DARK_OAK, THATCH, FRAME), (COBBLE, FRAME, FRAME, SPRUCE, DARK_OAK, ROOF_WOOD, FRAME)],
    &[
        (FIELD_STONE, FIELD_STONE, FRAME, DARK_OAK, OAK, ROOF_BROWN, FRAME), (FIELD_STONE, FRAME_BRICK, FRAME, DARK_OAK, DARK_OAK, ROOF_RUST, FRAME), (COBBLE, RED_BRICK, FRAME, DARK_OAK, DARK_OAK, ROOF_RED, FRAME_BRICK),
        (FIELD_STONE, BROWN_BRICK, PLASTER_YELLOW, DARK_OAK, SPRUCE, ROOF_WOOD, FRAME), (FIELD_STONE, FRAME, PLASTER_GREEN, DARK_OAK, DARK_OAK, ROOF_BROWN, FRAME), (STONE_BRICK, FRAME, FRAME, SPRUCE, SPRUCE, ROOF_SLATE, FRAME),
    ],
    &[
        (STONE_BRICK, FIELD_STONE, FRAME, DARK_OAK, DARK_OAK, ROOF_RED, FRAME), (STONE_BRICK, BRICK_DIAPER, FRAME, DARK_OAK, OAK, ROOF_SLATE, FRAME), (FIELD_STONE, FRAME_BRICK, FRAME, DARK_OAK, OAK, ROOF_SCALE_RED, FRAME),
        (STONE_BRICK, STONE_BRICK, PLASTER_RED, DARK_OAK, OAK, ROOF_SLATE, FRAME), (FIELD_STONE, BRICK_DIAPER, PLASTER_BLUE, DARK_OAK, OAK, ROOF_BROWN, FRAME),
    ],
    &[(ASHLAR_GREY, STONE_BRICK, FRAME, DARK_OAK, CHERRY, ROOF_HARLEQUIN, FRAME), (STONE_BRICK, BRICK_DIAPER, FRAME, DARK_OAK, TEAK, ROOF_SCALE, FRAME), (STONE_BRICK, ASHLAR_GREY, FRAME_BRICK, DARK_OAK, OAK, ROOF_SCALE_RED, FRAME)],
];

// ---- bays: rows from the top down; in the wall, and before it
const LOW: Art = &["g", "g", "w/_"];
const LOW_BROAD: Art = &["f", "g", "g", "a/_"];
const SHOP: Art = &["h/~", "G", "G", "a/-"];
const SHOP_LOW: Art = &["G/~", "G", "a/-"];
const BAND: Art = &["g", "g", "a/_"];
const BOXES: Art = &["g", "g", "a/="];
const TALL: Art = &["g", "g", "g/r"];
const PEEP: Art = &["w", "g", "w/_"];
const BLANK: Art = &["w", "w", "a"];
const SLIT: Art = &["w", "B", "w"];

impl Hearth {
    /// Is it of wood over the ground floor, and does it lean out? What has to keep something in is of stone.
    fn leans(b: &Build) -> bool {
        b.sh.storeys() > 1 && !matches!(b.kin, WATCH_HOUSE | PRISON | BANK | GRANARY | CHAPEL | BARRACKS | FIRE_STATION | SMOKEHOUSE)
    }
}

impl Tongue for Hearth {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        b.top(Form::Gable(1.25), q, floor, along_x, 1.0);
    }
    fn room(&self, _: &Order) -> [i32; 4] {
        [2, 1, 2, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let p = b.g.pick(Of::Hue, PALS[t]);
        let m = &mut b.m;
        (m.base, m.wall, m.upper, m.frame, m.trim, m.roof, m.gable) = p;
        m.accent = if t == 0 { m.frame } else { b.g.pick(Of::Stone, &[FRAME_CROSS, FRAME_DIAG, FRAME_CURVED, FRAME_CROSS]) };
        m.cornice = m.frame;
        m.sill = m.trim;
        m.ridge = if p.5 == THATCH || p.5 == ROOF_MOSS { HAY } else if t >= 3 { m.trim } else { ROOF_BROWN };
        m.verge = m.frame;
        m.bond = if p.5 == THATCH { thatch } else { tiled };
        m.glass = if t == 0 { LATTICE } else { b.g.pick(Of::Window, &[WINDOW, GLASS_CURTAINED, WINDOW, GLASS_AMBER, WINDOW, GLASS_CURTAINED]) };
        m.shop = if t < 2 { WINDOW } else { GLASS_SHOP };
        m.shutter = if t == 0 { AIR } else { b.g.pick(Of::Eyes, &[SHUTTER_GREEN, AIR, SHUTTER_RED, SHUTTER_BLUE, AIR, SHUTTER_GREEN]) };
        m.door = b.g.pick(Of::Whim, &[DOOR_PLANK, DOOR_OAK, DOOR_GREEN, DOOR_DARK]);
        m.awning = b.g.pick(Of::Hue, &[AWNING_RED, AWNING_GREEN, AWNING_OCHRE, AWNING_GREEN]);
        m.stripe = m.awning;
        m.rail = WROUGHT;
        m.metal = IRON;
        m.lamp = LANTERN;
        m.chimney = if t < 2 { COBBLE } else { b.g.pick(Of::Stone, &[RED_BRICK, FIELD_STONE, BROWN_BRICK]) };
        m.pave = if t >= 3 { COBBLE } else { PATH };
        let s = &mut b.sh.st;
        s.inner = [GREY_WOOD, FRAME, FRAME, PANEL_OAK, PANEL_OAK][t];
        s.ceil = SPRUCE;
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let public = matches!(b.a.front, Front::Shop | Front::Open | Front::Bay | Front::Grand) || matches!(b.a.cat, Cat::Table | Cat::Play | Cat::Civic);
        b.levels(n, 0, if public { b.a.tall.clamp(4, 6) } else { 3 }, 3);
        let row = b.sh.attached[1] || b.sh.attached[3];
        let pitch = 1.0 + 0.55 * b.g.much(Of::Pitch);
        let lean = Self::leans(b) as i32;
        let body = (x0, z0, x1, z1);
        // the ground floor stands where it may; what is over it leans out
        b.wing(body, 0, if lean > 0 { 1 } else { n });
        let up = (x0, z0 - lean, x1, z1);
        if lean > 0 {
            b.wing(up, 1, n);
        }
        let main = if lean > 0 { up } else { body };
        if w <= 9 && b.g.get(Of::Crown) >= 5 {
            // its gable to the lane
            b.top(if b.g.get(Of::Crown) > 13 { Form::Jerkin(pitch, 0.6) } else { Form::Gable(pitch) }, main, n, false, 1.0);
            return;
        }
        let form = match b.g.one(Of::Crown, 5) { 1 if !row => Form::Jerkin(pitch, 0.55), 4 if d > 12 && w > 10 => Form::Gambrel, _ => Form::Gable(pitch) };
        b.top(form, main, n, true, 1.0);
        // and where it is broad, a part of it comes forward with a gable of its own
        if w >= 8 {
            let half = (w / 3).clamp(3, 5).min((w - 1) / 2);
            let c = match b.g.one(Of::Mass, 3) { 0 => x0 + half, 1 => (x0 + x1) / 2, _ => x1 - half };
            let q = (c - half, z0 - lean, c + half, (z0 + z1) / 2 + 1);
            b.top(Form::Gable(pitch + 0.1), q, n, false, 1.0);
            if w >= 17 {
                let c2 = x0 + x1 - c;
                if (c2 - c).abs() > half * 2 + 2 {
                    b.top(Form::Gable(pitch + 0.1), (c2 - half, q.1, c2 + half, q.3), n, false, 1.0);
                }
            }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let lean = Self::leans(b);
        for f in 0..n {
            for q in b.faces(f) {
                // whole trees at the corners, or a quoin of stone under them
                let edge = if f == 0 && !matches!(m.wall, FRAME | FRAME_BRICK | GREY_WOOD | BATTEN_PALE) { m.base } else { m.frame };
                for u in [0, q.len - 1] {
                    for y in q.lo + 1..q.hi {
                        b.wall(&q, u, y, edge);
                    }
                }
                if b.sh.attached[q.dir] {
                    continue;
                }
                let bay = b.g.pick(Of::Rhythm, &[2, 2, 3, 2, 3]).min(q.len - 2).max(1);
                let v = rhythm(q.len, bay, if q.len > 12 { 2 } else { 1 }, 1);
                if f == 0 && q.front {
                    b.way_in(&q, &v, &Fronts { shop: if q.high() >= 4 { SHOP } else { SHOP_LOW }, house: if q.high() >= 4 { LOW_BROAD } else { LOW }, shut: SLIT });
                } else {
                    self.storey(b, &q, &v);
                }
                // brackets under what leans out
                if lean && f == 0 && q.dir == N {
                    for u in 0..q.len {
                        if u == 0 || u == q.len - 1 || v.iter().any(|(a, w)| u + 1 == *a || u == a + w) && u % 2 == 0 {
                            b.on(&q, u, q.hi - 1, corbel(m.frame));
                        }
                    }
                }
            }
        }
    }

    fn tops(&self, b: &mut Build) {
        for g in b.gables.clone() {
            if !b.sh.attached[g.q.dir] {
                self.gable(b, &g);
            }
        }
        self.chimney(b);
    }

    /// Posts, a door, a little roof over it on two brackets, and a lamp.
    fn doorway(&self, b: &mut Build, q: &Face, d: i32, _: i32, _: i32) {
        let m = b.m;
        for s in [d - 1, d + 1] {
            if (1..q.len - 1).contains(&s) {
                for y in q.lo + 1..=q.lo + 3 {
                    b.wall(q, s, y, m.frame);
                }
            }
        }
        b.wall(q, d, q.lo + 3, if q.high() > 3 { pane(m.glass) } else { m.frame });
        b.door(q, d, m.door);
        let y = q.lo + q.high().min(4);
        for s in d - 1..=d + 1 {
            b.on(q, s, y, slope(m.roof));
        }
        for s in [d - 1, d + 1] {
            b.on(q, s, y - 1, corbel(m.frame));
        }
        b.on(q, if b.g.get(Of::Whim) & 1 == 0 { d - 2 } else { d + 2 }, q.lo + 2, m.lamp);
        let (x, z) = q.at(d, 1);
        b.k.sign(x, y + 1, z, q.dir);
    }

    /// Two whole trees and a gable on them, and under it a door for two.
    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        b.temple_front(q);
        let mid = q.mid();
        for u in [mid - 2, mid + 2] {
            b.off(q, u, q.hi - 1, 1, corbel(m.frame));
        }
    }

    /// A hat of shingles, twice as high as it is wide.
    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Pyramid(2.1), q, floor, true, 1.0);
    }

    fn heart(&self, b: &mut Build) {
        let m = b.m;
        // whoever lifts, lifts with a beam over the door
        if matches!(b.a.cat, Cat::Craft | Cat::Farm | Cat::Works) || matches!(b.kin, BAKERY | GENERAL | GROCER | BREWERY) {
            if let Some(g) = b.gables.iter().find(|g| g.q.dir == N && g.y - g.base >= 3).copied() {
                b.put(&g.q, g.u, g.y - 1, 1, joist(m.frame));
                b.hoist(&g.q, g.u, g.y - 1, b.sh.ys[1] + 1, SAILCLOTH);
            }
        }
    }
}

impl Hearth {
    /// A storey between posts.
    fn storey(&self, b: &mut Build, q: &Face, v: &[(i32, i32)]) {
        let m = b.m;
        let arts = [BAND, BOXES, TALL, PEEP];
        let kind = arts[(b.g.one(Of::Window, 4) + q.f as usize) % 4];
        let plain = !matches!(m.upper, FRAME | FRAME_BRICK);
        for (i, (u, w)) in v.iter().enumerate() {
            let window = !b.sh.sealed && (b.g.coin(q.f as i64 * 31 + i as i64 * 7 + q.dir as i64, 0.9) || q.dir == N);
            if plain {
                // where there is paint instead of a frame, the posts show
                for x in [u - 1, u + w] {
                    for y in q.lo + 1..q.hi {
                        b.wall(q, x, y, m.frame);
                    }
                }
            }
            b.bay(q, *u, *w, if b.sh.sealed { SLIT } else if !window { BLANK } else if kind == TALL && q.f == 0 { LOW } else { kind });
            if window && kind != TALL {
                b.shutters(q, *u, *w, q.lo + 2, q.lo + 3, m.shutter);
            }
        }
    }

    /// The wall under a ridge: beams across it, and in the middle the works, or a window.
    fn gable(&self, b: &mut Build, g: &Gable) {
        let m = b.m;
        let high = g.y - g.base;
        for y in (g.base + 1..g.y).step_by(4) {
            for u in 0..g.q.len {
                if b.see(&g.q, u, y, 0) == m.gable {
                    b.wall(&g.q, u, y, m.frame);
                }
            }
        }
        let r = if high >= 9 { 2 } else { 1 };
        if g.q.dir == N && high >= 5 && b.tier() > 0 && b.g.get(Of::Heart) >= 4 {
            b.machine_window(&g.q, g.u, g.base + 2 + r, r, m.frame, TEAK, BRASS);
        } else if high >= 3 {
            let y = g.base + if high >= 5 { 2 } else { 1 };
            b.glaze(&g.q, g.u, 1, y, y + (high >= 6) as i32, m.glass);
            b.shutters(&g.q, g.u, 1, y, y + (high >= 6) as i32, m.shutter);
            b.on(&g.q, g.u, y - 1, sill(m.sill));
        }
    }

    fn chimney(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let m = b.m;
        let x = if b.g.get(Of::Whim) & 2 == 0 { x0 + 1 } else { x1 - 1 };
        let z = z0 + (z1 - z0) * 3 / 5;
        let Some(top) = (z..=z + 1).filter_map(|z| b.eaves(x, z)).max_by(f32::total_cmp) else { return };
        let n = b.sh.storeys();
        let from = b.sh.ys[n as usize];
        let to = top.ceil() as i32 + 2;
        for y in from + 1..=to {
            for zz in z..=z + 1 {
                b.k.put(x, y, zz, m.chimney);
            }
        }
        for zz in z..=z + 1 {
            b.k.put(x, to + 1, zz, st(m.chimney, shape::WALL));
        }
        b.k.smoke(x, to + 2, z);
    }
}
