//! The Crownlands build as if somebody were coming to inspect it.
//!
//! Everything is of one pale stone, cut, numbered and entered in a book. A rough foot, a row of arches; over that columns that
//! go up past three storeys at once as though people were an inch high; a cornice one could walk on, and then a roof that
//! begins again from the beginning, with windows in it like the eyes of somebody who pretends to sleep. At the corner there is
//! a dome. Under the cornice runs a tube of brass, and in the tube, with a cough, a brass cylinder: who came in, who went
//! out, how many there are tonight. The heads over the doors turn to see who it was.

use super::super::art::Art;
use super::super::gene::Of;
use super::super::roof::{Form, Spot};
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::civ::plan::Order;
use crate::civ::shell::Front;
use crate::world::block::*;

pub struct Crown;

/// Slates, in bands of two sorts where there was money for that.
fn slates(m: Id, _: i32, y: i32, _: i32, _: &Spot) -> Id {
    if m == ROOF_SLATE && y.rem_euclid(5) == 0 { ROOF_SCALE } else { m }
}

/// foot, ground walls, upper walls, piers, trim, roof, and what is set against them
type Pal = (Id, Id, Id, Id, Id, Id, Id);
const PALS: [&[Pal]; 5] = [
    &[(RUSTIC_GREY, BROWN_BRICK, PLASTER_CREAM, BROWN_BRICK, STONE_TRIM, ROOF_RUST, PLASTER_CREAM), (COBBLE, CRACKED_BRICK, SIDING_PEELING, BROWN_BRICK, STONE_TRIM, ROOF_BROWN, PLASTER_YELLOW)],
    &[(RUSTIC_GREY, RED_BRICK, RED_BRICK, LIMESTONE_BRICK, STONE_TRIM, ROOF_SLATE, BRICK_BANDED), (RUSTIC, PLASTER_CREAM, PLASTER_CREAM, LIMESTONE_BRICK, STONE_TRIM, ROOF_RED, ASHLAR), (RUSTIC, PLASTER_PINK, PLASTER_PINK, ASHLAR, STONE_TRIM, ROOF_RUST, ASHLAR)],
    &[(RUSTIC, RUSTIC, ASHLAR, ASHLAR, DENTIL, ROOF_SLATE, BRICK_BANDED), (RUSTIC, RUSTIC, PLASTER_YELLOW, ASHLAR_WHITE, DENTIL_WHITE, ROOF_SLATE, ASHLAR), (RUSTIC_GREY, RUSTIC_GREY, BRICK_BANDED, ASHLAR, DENTIL, ROOF_ZINC, RED_BRICK), (RUSTIC, RUSTIC, PLASTER_WHITE, ASHLAR, DENTIL, ROOF_RED, ASHLAR_ROSE)],
    &[(RUSTIC, RUSTIC, ASHLAR, ASHLAR_WHITE, DENTIL, ROOF_SLATE, FRIEZE), (RUSTIC, RUSTIC, ASHLAR_WHITE, ASHLAR_WHITE, DENTIL_WHITE, ROOF_ZINC, FRIEZE), (RUSTIC_GREY, RUSTIC_GREY, ASHLAR_ROSE, ASHLAR_WHITE, DENTIL_WHITE, ROOF_SCALE, FRIEZE)],
    &[(RUSTIC_DARK, MARBLE_BRICK, ASHLAR_WHITE, MARBLE_BRICK, DENTIL_WHITE, ROOF_COPPER, FRIEZE_GOLD), (RUSTIC, ASHLAR_WHITE, ASHLAR_WHITE, ASHLAR_WHITE, DENTIL, ROOF_PATINA, FRIEZE_GOLD)],
];

// ---- bays
const ARCH: Art = &["e", "g", "g", "b/I"];
const SHOPS: Art = &["t/~", "G", "G", "G", "b/-"];
const NOBLE: Art = &["a", "g", "g", "g/r"];
const SASH: Art = &["g", "g", "w/_"];
const SASH_RAIL: Art = &["g", "g", "g/r"];
const SASH_BOX: Art = &["g", "g", "w/="];
const ATTIC: Art = &["w", "g", "w/_"];
const SHUT: Art = &["w", "B", "w", "w"];

impl Crown {
    fn grand(b: &Build) -> bool {
        b.tier() >= 2
    }
}

impl Tongue for Crown {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        let high = (((q.2 - q.0).min(q.3 - q.1)) as f32 * 0.34).clamp(3.0, 6.0);
        b.top(Form::Mansard(high), q, floor, along_x, 1.0);
    }
    fn room(&self, o: &Order) -> [i32; 4] {
        [if o.tier >= 2 { 2 } else { 1 }, 1, 1, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let p = b.g.pick(Of::Hue, PALS[t]);
        let m = &mut b.m;
        (m.base, m.wall, m.upper, m.frame, m.trim, m.roof, m.accent) = p;
        m.cornice = m.trim;
        m.sill = STONE_TRIM;
        m.ridge = if t >= 2 { ROOF_ZINC } else { m.roof };
        m.verge = STONE_TRIM;
        m.gable = m.upper;
        m.bond = slates;
        m.glass = b.g.pick(Of::Window, &[GLASS_CURTAINED, WINDOW, GLASS_DRAPE, GLASS_CURTAINED]);
        m.shop = GLASS_SHOP;
        m.shutter = if t == 1 || t == 2 { b.g.pick(Of::Eyes, &[AIR, SHUTTER_WHITE, AIR, SHUTTER_GREEN, AIR, SHUTTER_BLUE]) } else { AIR };
        m.door = b.g.pick(Of::Whim, &[DOOR_BLACK, DOOR_GREEN, DOOR_BLUE, DOOR_RED]);
        m.awning = b.g.pick(Of::Hue, &[AWNING_RED, AWNING_GREEN, AWNING_RED, AWNING_INDIGO]);
        m.stripe = m.awning;
        m.rail = if t >= 3 { BALUSTER } else { WROUGHT };
        m.metal = BRASS;
        m.pipe = PIPES_BRASS;
        m.lamp = LANTERN;
        m.chimney = RED_BRICK;
        m.pave = if t >= 2 { PLAZA } else { PAVER_WARM };
        let s = &mut b.sh.st;
        s.inner = [PLASTER_CREAM, PAPER_STRIPE, WAINSCOT, DAMASK_GREEN, DAMASK_RED][t];
        s.floor = [SPRUCE, OAK, HERRING_OAK, PARQUET, MARBLE][t];
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let row = b.sh.attached[1] || b.sh.attached[3];
        // (what stands in a street is as high as the street)
        let n = b.floors().max(if row && b.a.cat != Cat::Farm && b.a.floors.1 >= 2 && b.tier() > 0 { 3 } else { 1 });
        let raise = if b.a.front == Front::Grand && b.tier() >= 2 { 1 } else { 0 };
        b.levels(n, raise, if b.tier() > 0 { b.a.tall.clamp(4, 6) } else { 3 }, if n <= 4 && b.tier() >= 2 { 4 } else { 3 });
        let body = (x0, z0, x1, z1);
        b.wing(body, 0, n);
        if b.sh.sealed || b.tier() == 0 {
            b.top(Form::Gable(0.8), body, n, true, 1.0);
            return;
        }
        // a roof one can live in, and where it is broad a part of it that comes forward, higher than the rest
        let steep = if b.g.get(Of::Crown) >= 3 { Form::Mansard(3.4) } else { Form::Hip(0.8) };
        b.top(steep, body, n, w >= d, 1.0);
        if w >= 15 && b.tier() >= 2 {
            let half = (w / 6).clamp(2, 4);
            let c = (x0 + x1) / 2;
            let q = (c - half, z0 - 1, c + half, z0 + (d / 2).max(4));
            b.wing(q, 0, n);
            if b.g.coin(3, 0.5) { b.top(Form::Dome(1.0), (c - half, z0 - 1, c + half, z0 - 1 + half * 2), n, false, 0.0).m = Some(b.m.ridge); } else { b.top(Form::Gable(0.75), q, n, false, 0.6).m = Some(b.m.ridge); }
        }
        // the corner of a street is where a street is looked at from
        let corner = b.streets[1] || b.streets[3];
        if corner && w >= 8 && b.tier() >= 1 {
            let size = 6.min(w / 2 + 1);
            let a = if b.streets[1] { x1 - size + 1 } else { x0 };
            let q = (a, z0 - 1, a + size - 1, z0 + size - 2);
            let y = *b.sh.ys.last().expect("a floor");
            b.sh.ys.push(y + 4);
            b.wing(q, 0, n + 1).cut = 2;
            self.cap(b, q, n + 1);
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let grand = Self::grand(b);
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] {
                    continue;
                }
                // (a wall of two or three blocks is a corner that has been taken off: it is all pier)
                let bay = if q.len < 4 { 1 } else { b.g.pick(Of::Rhythm, &[1, 2, 2, 2]) };
                let v = rhythm(q.len, bay, if q.len > 9 { 2 } else { 1 }, 1);
                if f == 0 && q.front {
                    b.way_in(&q, &v, &Fronts { shop: SHOPS, house: ARCH, shut: SHUT });
                } else {
                    for (i, (u, w)) in v.iter().enumerate() {
                        let art = if b.sh.sealed { SHUT } else if f == 0 { ARCH } else if f == 1 && grand { NOBLE } else if f + 1 == n && n > 3 { ATTIC } else { [SASH, SASH_RAIL, SASH_BOX][(b.g.one(Of::Window, 3) + f as usize / 2) % 3] };
                        b.bay(&q, *u, *w, art);
                        if f > 0 && art != NOBLE && art != SASH_RAIL {
                            b.shutters(&q, *u, *w, q.lo + 2, q.lo + 3, m.shutter);
                        }
                        // over the windows of the best floor there is a little roof, by turns pointed and round
                        if f == 1 && grand && q.dir == N {
                            for k in 0..*w {
                                let s = if *w == 1 { low(m.sill) } else if (i + b.g.get(Of::Show) as usize) % 2 == 0 { stair(m.sill, if k * 2 < *w { E } else { W }) } else { shelf(m.sill) };
                                b.on(&q, u + k, q.hi - 1, s);
                            }
                        }
                    }
                    if f == 1 && grand && q.dir == N && q.len >= 7 && b.g.get(Of::Eyes) >= 7 && v.len() % 2 == 1 {
                        // a balcony over the door, for waving from
                        let (u, w) = v[v.len() / 2];
                        b.balcony(&q, u - 1, w + 2, q.lo, 1, m.sill, WROUGHT);
                    }
                }
                self.order(b, &q, &v, n);
            }
        }
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let (x0, z0, x1, z1) = b.body;
        for t in b.tops.clone() {
            if matches!(t.form, Form::Dome(_)) {
                b.crest(&t, GILT, t.x1 - t.x0 >= 5);
            }
        }
        // windows in the steep part of the roof, over those in the wall
        let steep = b.tops.iter().any(|t| matches!(t.form, Form::Mansard(_)));
        for q in b.faces_last() {
            let main = b.sh.ys[q.f as usize + 1];
            if b.sh.attached[q.dir] || q.len < 5 || q.f + 1 < n - 1 {
                continue;
            }
            if steep {
                let v = rhythm(q.len, 1, 2, 2);
                for (i, (u, _)) in v.iter().enumerate() {
                    if b.tops.iter().any(|t| matches!(t.form, Form::Dome(_)) && { let (x, z) = q.at(*u, 0); t.at(x as f32 + 0.5, z as f32 + 0.5).is_some() }) {
                        continue;
                    }
                    if v.len() < 4 || i % 2 == 0 || b.g.get(Of::Eyes) > 9 {
                        b.dormer(&q, *u, 1, main + 1, 2, m.upper, m.ridge, m.glass);
                    }
                }
            }
        }
        // a row of pots on a long wall of brick
        for x in [x0, x1] {
            if b.tier() == 0 || b.sh.sealed { continue }
            let z = (z0 + z1) / 2;
            let Some(top) = b.eaves(x, z) else { continue };
            let to = top.ceil() as i32 + 3;
            let from = b.sh.ys[b.sh.wings[0].to as usize] + 1;
            for zz in z - 1..=z + 1 {
                for y in from..=to {
                    b.k.put(x, y, zz, m.chimney);
                }
                b.k.put(x, to + 1, zz, st(CLAY_POT, shape::THIN));
            }
            b.k.smoke(x, to + 2, z);
        }
    }

    fn heart(&self, b: &mut Build) {
        // a lamp on an arm to either side of the door of whatever is open after dark
        if b.tier() == 0 || b.a.cat == Cat::Home && b.tier() < 3 {
            return;
        }
        let Some(q) = b.faces(0).into_iter().find(|q| q.front) else { return };
        let Some(du) = b.sh.doors.iter().filter(|d| d.2 == q.dir).find_map(|d| (0..q.len).find(|u| q.at(*u, 0) == (d.0, d.1))) else { return };
        for s in [-2, 2] {
            let u = du + s;
            if u > 0 && u < q.len - 1 && b.room_before(&q, u, u, q.lo + 4, 1) {
                b.off(&q, u, q.lo + 4, 1, LANTERN);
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
        b.wall(q, d, q.lo + 3, pane(m.glass));
        b.door(q, d, m.door);
        for s in [d - 1, d + 1] {
            if (0..q.len).contains(&s) {
                for y in q.lo + 1..=q.lo + 3 {
                    b.on(q, s, y, half(m.sill));
                }
            }
        }
        for s in d - 1..=d + 1 {
            b.on(q, s, q.lo + 4, if s == d { shelf(MEDALLION) } else { corbel(m.sill) });
        }
        b.on(q, if d + 2 < q.len { d + 2 } else { d - 2 }, q.lo + 3, m.lamp);
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi, z, q.dir);
    }

    /// Columns as high as the house, and what they carry.
    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        b.temple_front(q);
        // two heads over the door, which see who it is
        let mid = q.mid();
        let at = b.point(q, mid, q.hi + 2, 1);
        if b.outside(at.x as i32, at.y as i32, at.z as i32) {
            b.moves(at + v(0.0, 0.0, -0.1), Motion::Swing { axis: 1, far: 0.9, every: 13.0, late: 0.0 }, vec![([0, 0, 0], st(MEDALLION, shape::WALL))], false);
        }
        let _ = m;
    }

    /// A dome of copper on eight sides, and a lantern on that.
    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        let m = if b.tier() >= 2 { ROOF_PATINA } else { ROOF_SLATE };
        b.top(Form::Dome(1.5), q, floor, true, 0.0).m = Some(m);
    }

    fn ink(&self, _: &Build, c: u8, _: i32, _: i32) -> Option<State> {
        Some(match c {
            // the head of an arch
            b'e' => pane(GLASS_LANCET),
            _ => return None,
        })
    }
}
/// What a chimney ends in.
const CLAY_POT: Id = TILE_TERRACOTTA;

impl Crown {
    /// Piers, belts and the cornice: what makes one thing of a wall full of windows.
    fn order(&self, b: &mut Build, q: &Face, v: &[(i32, i32)], n: i32) {
        let m = b.m;
        let grand = Self::grand(b);
        let t = b.tier();
        for u in 0..q.len {
            let pier = v.iter().all(|(a, w)| u < *a || u >= a + w);
            let edge = u == 0 || u == q.len - 1;
            if q.f == 0 {
                continue;
            }
            if edge && t >= 1 {
                // (stones, a long one and a short one)
                for y in q.lo + 1..q.hi {
                    if grand || y % 2 == 0 { b.wall(q, u, y, m.frame); }
                }
            }
            // columns that pay no attention to storeys
            if pier && grand && (edge || b.g.get(Of::Corner) >= 5) && q.dir != S {
                for y in q.lo..=q.hi {
                    if q.f == 1 && y == q.lo || q.last && y == q.hi { continue }
                    let s = if q.last && y == q.hi - 1 { half(CAPITAL) } else { half(COLUMN) };
                    b.on(q, u, y, s);
                }
            }
        }
        if t == 0 {
            return;
        }
        if q.f == 0 && n > 1 {
            b.course(q, q.hi, shelf(STONE_TRIM));
        } else if q.last {
            b.course(q, q.hi, corbel(m.trim));
            b.course(q, q.hi + 1, low(STONE_TRIM));
        } else if !grand && q.f > 0 {
            b.course(q, q.hi, sill(STONE_TRIM));
        }
    }
}
