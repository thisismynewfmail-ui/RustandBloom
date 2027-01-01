//! Yukimori builds so that the snow has somewhere to go.
//!
//! A foot of stone without mortar; posts that stand on it and are not fastened; walls that slide. Over all of it the roof,
//! which is the house: black tiles, falling in a curve and turned up at the corners, one over the other where there was money
//! for more than one. Under the eaves runs a boarded walk. In the garden a bamboo fills with water, tips, knocks on a stone,
//! and fills: that is not for the deer. It drives the shadows that one sees on the paper in the evening, going about the rooms
//! in which nobody is.

use super::super::art::Art;
use super::super::gene::Of;
use super::super::roof::{Form, Spot};
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::plan::Order;
use crate::world::block::*;

pub struct Yuki;

/// Tiles, and a pale course at the edge of them.
fn tiles(m: Id, _: i32, _: i32, _: i32, s: &Spot) -> Id {
    if s.rim < 0.6 && m != THATCH { ROOF_ASH } else { m }
}

/// foot, walls below, walls above, posts, trim, roof
type Pal = (Id, Id, Id, Id, Id, Id);
const PALS: [&[Pal]; 5] = [
    &[(COBBLE, GREY_WOOD, GREY_WOOD, GREY_WOOD, SPRUCE, THATCH), (MOSSY_COBBLE, BATTEN_PALE, REED_MAT, GREY_WOOD, GREY_WOOD, THATCH)],
    &[(FIELD_STONE, BATTEN_DARK, PLASTER_WHITE, DARK_OAK, DARK_OAK, THATCH), (FIELD_STONE, PLASTER_CREAM, PLASTER_WHITE, SPRUCE, DARK_OAK, ROOF_WOOD), (STONE_BRICK, BATTEN_TAR, PLASTER_CREAM, DARK_OAK, DARK_OAK, ROOF_ASH)],
    &[(FIELD_STONE, BATTEN_DARK, PLASTER_WHITE, DARK_OAK, DARK_OAK, ROOF_BLACK), (STONE_BRICK, NAMAKO, PLASTER_WHITE, DARK_OAK, DARK_OAK, ROOF_BLACK), (STONE_BRICK, BATTEN_RED, PLASTER_WHITE, RED_LACQUER, DARK_OAK, ROOF_TEAL), (FIELD_STONE, BAMBOO_WALL, PLASTER_CREAM, DARK_OAK, SPRUCE, ROOF_SLATE)],
    &[(STONE_BRICK, PLASTER_WHITE, PLASTER_WHITE, RED_LACQUER, RED_LACQUER, ROOF_BLUE), (STONE_BRICK, NAMAKO, PLASTER_WHITE, LACQUER_BLACK, DARK_OAK, ROOF_BLACK), (ASHLAR_GREY, BATTEN_RED, PLASTER_WHITE, RED_LACQUER, DARK_OAK, ROOF_TEAL)],
    &[(ASHLAR_GREY, LACQUER_BLACK, PLASTER_WHITE, RED_LACQUER, GILT, ROOF_BLACK), (ASHLAR_GREY, RED_LACQUER, SCREEN_CRANE, LACQUER_BLACK, GILT, ROOF_PATINA)],
];

// ---- bays: paper between posts
const SCREEN: Art = &["Q", "Q", "h_/_"];
const LATTICE_W: Art = &["K", "K", "K/i"];
const SLIDING: Art = &["Q", "Q", "Q"];
const UPPER: Art = &["Q", "Q", "u/_"];
const PLASTER: Art = &["u"];
const SHUTTERED: Art = &["u", "K", "u/_"];
const SHOP: Art = &["C/x ", "Q/ ", "G", "t/-"];
const SHOP_LOW: Art = &["C/N", "G", "t/-"];
const SHUT: Art = &["w", "K", "w"];

impl Yuki {
    fn stone(b: &Build) -> bool {
        matches!(b.kin, WAREHOUSE | GRANARY | BANK | PRISON | BREWERY | ARMS)
    }
}

impl Tongue for Yuki {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        b.top(Form::Irimoya(0.95), q, floor, along_x, 2.0);
    }
    fn room(&self, _: &Order) -> [i32; 4] {
        [2, 2, 2, 2]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let p = b.g.pick(Of::Hue, PALS[t]);
        let m = &mut b.m;
        (m.base, m.wall, m.upper, m.frame, m.trim, m.roof) = p;
        if matches!(b.kin, WAREHOUSE | GRANARY | BANK | BREWERY) && t > 0 {
            (m.wall, m.upper) = (NAMAKO, PLASTER_WHITE);
        }
        m.accent = b.g.pick(Of::Stone, &[KUMIKO, BATTEN_DARK, NAMAKO]);
        m.cornice = m.frame;
        m.sill = m.frame;
        m.ridge = if m.roof == THATCH { HAY } else if t >= 4 { GILT } else { ROOF_BLACK };
        m.verge = m.frame;
        m.gable = m.upper;
        m.bond = tiles;
        m.glass = SHOJI;
        m.shop = SHOJI;
        m.shutter = AIR;
        m.door = if t == 0 { DOOR_PLANK } else { DOOR_SHOJI };
        m.awning = if t >= 3 { AWNING_RED } else { AWNING_INDIGO };
        m.stripe = m.awning;
        m.rail = if t >= 3 { RED_LACQUER } else { DARK_OAK };
        m.metal = STEEL_DARK;
        m.pipe = BAMBOO_WALL;
        m.lamp = PAPER_LANTERN;
        m.chimney = PLASTER_WHITE;
        m.pave = GRAVEL;
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let t = b.tier();
        let row = b.sh.attached[1] || b.sh.attached[3];
        b.levels(n, if row || t == 0 { 0 } else { 1 }, if b.a.cat == Cat::Home { 3 } else { b.a.tall.clamp(3, 6) }, 3);
        let p = 0.95 + 0.5 * b.g.much(Of::Pitch);
        let along = w >= d || row;
        let form = if b.m.roof == THATCH { Form::Gable(1.25) } else if row { Form::Gable(0.8) } else { match b.g.one(Of::Crown, 3) { 0 => Form::Swept(p), _ => Form::Irimoya(p) } };
        // every storey a little smaller than the one under it, with a roof of its own round its foot
        let step = if n > 1 && !row && w >= 9 && d >= 9 { 1 } else { 0 };
        for f in 0..n {
            let i = (step * f).min((w.min(d) - 5) / 2).max(0);
            let q = (x0 + i, z0 + i, x1 - i, z1 - i);
            b.wing(q, f, f + 1);
            if f + 1 == n {
                b.top(form, q, f + 1, along, if row { 1.0 } else { 2.0 });
            } else if step > 0 {
                b.top(Form::Swept(0.55), q, f + 1, along, 2.0);
            }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let stone = Self::stone(b);
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] {
                    continue;
                }
                let bay = if stone { 1 } else { b.g.pick(Of::Rhythm, &[2, 3, 2]) };
                let v = rhythm(q.len, bay, if stone { 4 } else { 1 }, 1);
                // posts, and a beam from one to the next
                for u in 0..q.len {
                    let pier = v.iter().all(|(a, w)| u < *a || u >= a + w);
                    if pier && !stone || u == 0 || u == q.len - 1 {
                        for y in q.lo + 1..q.hi {
                            b.wall(&q, u, y, m.frame);
                        }
                    }
                }
                if f == 0 && q.front {
                    b.way_in(&q, &v, &Fronts { shop: if q.high() >= 4 { SHOP } else { SHOP_LOW }, house: LATTICE_W, shut: SHUT });
                } else {
                    for (i, (u, w)) in v.iter().enumerate() {
                        let art = if stone || b.sh.sealed { SHUT } else if f > 0 { if q.dir != N && i % 2 == 1 { PLASTER } else { [UPPER, PLASTER, SHUTTERED, PLASTER][(i + f as usize + b.g.get(Of::Window) as usize) % 4] } } else if q.dir == S { SLIDING } else { [LATTICE_W, SCREEN][(i + b.g.get(Of::Window) as usize) % 2] };
                        b.bay(&q, *u, *w, art);
                    }
                }
                if !stone {
                    for u in 0..q.len {
                        b.on(&q, u, q.hi - 1, flat(m.frame));
                    }
                }
                // a roof between the floors, over the street
                let row = b.sh.attached[1] || b.sh.attached[3];
                if row && f == 0 && n > 1 && q.dir == N {
                    for u in 0..q.len {
                        b.on(&q, u, q.hi, slope(m.roof));
                        b.off(&q, u, q.hi - 1, 2, slope(m.roof));
                    }
                }
                // and brackets under the large one, which carry nothing but look as if
                if q.last && b.tier() >= 3 {
                    for u in (0..q.len).step_by(2) {
                        b.on(&q, u, q.hi, corbel(m.trim));
                    }
                }
            }
        }
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        for g in b.gables.clone() {
            if b.sh.attached[g.q.dir] || g.y - g.base < 2 {
                continue;
            }
            // the fish that hangs in a gable, against fire
            b.on(&g.q, g.u, g.y - 1, st(if b.tier() >= 3 { GILT } else { m.frame }, shape::WALL));
        }
        // and at both ends of the ridge the face of something that has horns
        for t in b.tops.clone() {
            if !matches!(t.form, Form::Swept(_) | Form::Irimoya(_)) || b.tier() == 0 {
                continue;
            }
            let (cx, cz) = ((t.x0 + t.x1) / 2, (t.z0 + t.z1) / 2);
            for (x, z) in if t.along_x { [(t.x0 + 2, cz), (t.x1 - 2, cz)] } else { [(cx, t.z0 + 2), (cx, t.z1 - 2)] } {
                let Some(y) = (1..b.k.c.h - 2).rev().find(|y| !matches!(b.k.c.get(x, *y, z), KEEP | AIR)) else { continue };
                b.k.put(x, y + 1, z, st(if b.tier() >= 4 { GILT } else { ROOF_ASH }, shape::WALL));
                b.k.put(x, y + 2, z, st(ROOF_ASH, shape::THIN));
            }
        }
    }

    fn heart(&self, b: &mut Build) {
        // behind the paper of the upper floor something goes round that looks, from outside, like somebody
        let n = b.sh.storeys();
        if b.tier() == 0 || b.g.get(Of::Heart) < 6 || Self::stone(b) {
            return;
        }
        let Some(q) = b.faces(n - 1).into_iter().filter(|q| q.dir == N && q.len >= 6).max_by_key(|q| q.len) else { return };
        // a bamboo on a pin, in the front garden or beside the door
        let u = if b.g.get(Of::Whim) & 1 == 0 { q.len - 1 } else { 0 };
        let Some(g) = b.faces(0).into_iter().find(|q| q.front) else { return };
        let (x, z) = g.at(u.min(g.len - 1), 1);
        if b.clear(x, 1, z) && b.sh.doors.iter().all(|d| (d.0 - x).abs() > 1) {
            b.k.put(x, 1, z, st(STONE_BRICK, shape::SLAB));
            let at = b.point(&g, u.min(g.len - 1), 2, 1);
            let (axis, _) = b.axes(&g);
            b.moves(at, Motion::Swing { axis, far: 0.55, every: 9.0, late: b.g.much(Of::Show) }, vec![([0, 0, 0], st(BAMBOO, shape::WALL)), ([0, 1, 0], st(BAMBOO, shape::THIN))], false);
        }
        b.k.soft(q.at(q.mid(), -2).0, q.lo + 3, q.at(q.mid(), -2).1, PAPER_LANTERN);
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, if x == d { m.frame } else { pane(SHOJI) });
            }
        }
        b.door(q, d, m.door);
        // a cloth with the name on it, and a lantern on either side
        for x in u..u + w {
            b.on(q, x, q.lo + 3, flat(m.awning));
        }
        for s in [u - 1, u + w] {
            b.off(q, s, q.lo + 3, 1, m.lamp);
        }
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi, z, q.dir);
    }

    /// Two red posts and a roof on them, before the door.
    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        let mid = q.mid();
        for u in mid - 3..=mid + 3 {
            for y in q.lo + 1..q.hi {
                b.bare(q, u, y, 1);
                b.wall(q, u, y, if (u - mid).abs() >= 2 { m.frame } else { pane(SHOJI) });
            }
            b.off(q, u, q.hi, 1, beam(RED_LACQUER));
            let rise = (3 - (u - mid).abs()) / 2;
            b.off(q, u, q.hi + 1, 1, m.roof);
            b.off(q, u, q.hi + 1 + rise, 1, if u == mid { m.ridge } else { stair(m.roof, if u < mid { E } else { W }) });
        }
        for u in [mid - 3, mid + 3] {
            for y in q.lo + 1..q.hi {
                b.off(q, u, y, 1, RED_LACQUER);
            }
        }
        b.door(q, mid, m.door);
        b.door(q, mid - 1, m.door);
        for u in [mid - 2, mid + 2] {
            b.off(q, u, q.hi - 1, 1, m.lamp);
        }
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Swept(1.0), q, floor, true, 1.0);
    }

    fn ink(&self, b: &Build, c: u8, u: i32, _: i32) -> Option<State> {
        let m = &b.m;
        Some(match c {
            b'Q' => pane(SHOJI),
            b'K' => KUMIKO,
            b'C' => m.upper,
            b'u' => m.upper,
            b'N' => if u % 2 == 0 { flat(m.awning) } else { return None },
            b'x' => flat(m.awning),
            _ => return None,
        })
    }
}
