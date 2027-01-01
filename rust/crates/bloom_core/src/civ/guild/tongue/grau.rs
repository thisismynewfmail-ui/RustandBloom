//! Grauholt builds upward, because of what is below.
//!
//! Stone the colour of weather, narrow, high, pointed: a gable goes up in steps, as if something were to be able to climb it; the
//! windows are as thin as somebody standing behind them. Ribs of stone run down the walls and into the ground. At the corner
//! hangs a turret with room for one chair. Chains go up and down the front with weights on them, for the shutters, the
//! spits, the doors, all worked from one cellar; and on the roof stand the pipes of the chimneys in a row, each of its own
//! length, and when the wind is in the north the houses sing. Nobody has ever written down what.

use super::super::art::Art;
use super::super::gene::Of;
use super::super::roof::{Form, Gable, Spot};
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::plan::Order;
use crate::civ::shell::Front;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::props::p;

pub struct Grau;

fn scales(m: Id, x: i32, y: i32, z: i32, _: &Spot) -> Id {
    let r = hash01(74, &[x as i64, y as i64, z as i64]);
    if r < 0.05 { ROOF_MOSS } else if r < 0.16 { ROOF_SCALE } else { m }
}

/// foot, ground walls, upper walls, trim, roof, gable
type Pal = (Id, Id, Id, Id, Id, Id);
const PALS: [&[Pal]; 5] = [
    &[(DEEP_COBBLE, MOSSY_COBBLE, GREY_WOOD, DARK_OAK, ROOF_ASH, GREY_WOOD), (DEEP_COBBLE, COBBLE, BATTEN_TAR, DARK_OAK, ROOF_SLATE, BATTEN_TAR)],
    &[(DEEP_COBBLE, STONE_BRICK, FRAME_DIAG, DARK_OAK, ROOF_SLATE, FRAME), (DEEP_COBBLE, CRACKED_BRICK, STONE_BRICK, GOTHIC_TRIM, ROOF_ASH, STONE_BRICK), (RUSTIC_DARK, MOSSY_BRICK, STONE_BRICK, GOTHIC_TRIM, ROOF_SLATE, STONE_BRICK)],
    &[(RUSTIC_DARK, GOTHIC_BRICK, GOTHIC_BRICK, GOTHIC_TRIM, ROOF_SLATE, GOTHIC_BRICK), (RUSTIC_DARK, STONE_BRICK, STONE_BRICK, GOTHIC_TRIM, ROOF_BLACK, STONE_BRICK), (RUSTIC_DARK, GOTHIC_BRICK, DARK_BRICK, GOTHIC_TRIM, ROOF_SLATE, DARK_BRICK), (BASALT, GOTHIC_BRICK, FRAME, DARK_OAK, ROOF_SLATE, FRAME)],
    &[(RUSTIC_DARK, GOTHIC_BRICK, GOTHIC_BRICK, GOTHIC_TRIM, ROOF_SCALE, BLIND_ARCH), (BASALT, RUSTIC_DARK, GOTHIC_BRICK, GOTHIC_TRIM, ROOF_BLACK, GOTHIC_BRICK), (RUSTIC_DARK, BLACK_BRICK, BLACK_BRICK, GOTHIC_TRIM, ROOF_SCALE, BLACK_BRICK)],
    &[(OBSIDIAN, GOTHIC_BRICK, GOTHIC_BRICK, GOTHIC_TRIM, ROOF_PATINA, BLIND_ARCH), (BASALT, BLACK_MARBLE, BLACK_BRICK, GOTHIC_TRIM, ROOF_SCALE, QUATREFOIL)],
];

// ---- bays; a pointed head is two stones that lean on each other: `<` and `>`
const LANCET: Art = &["T", "<>", "g", "g", "w/_"];
const LANCET_LOW: Art = &["<>", "g", "g", "w/_"];
const PAIR: Art = &["<>", "g", "g/r"];
const SLIM: Art = &["w", "e", "g", "w/_"];
const NICHE: Art = &["w/v", "H", "H", "w/n"];
const SHOP: Art = &["f/^", "<>", "G", "G", "b/-"];
const LOW: Art = &["<>", "g", "g", "b/_"];
const SHUT: Art = &["w", "B", "w", "w"];

impl Tongue for Grau {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        b.top(Form::Gable(1.75), q, floor, along_x, 0.0);
    }
    fn room(&self, o: &Order) -> [i32; 4] {
        [if o.tier >= 1 { 2 } else { 1 }, 1, 1, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let p = b.g.pick(Of::Hue, PALS[t]);
        let m = &mut b.m;
        (m.base, m.wall, m.upper, m.trim, m.roof, m.gable) = p;
        m.frame = if matches!(p.2, FRAME | FRAME_DIAG | GREY_WOOD | BATTEN_TAR) { DARK_OAK } else { GOTHIC_TRIM };
        m.accent = b.g.pick(Of::Stone, &[BLIND_ARCH, QUATREFOIL, MEDALLION_DARK, BLIND_ARCH]);
        m.cornice = m.trim;
        m.sill = GOTHIC_TRIM;
        m.ridge = if t >= 3 { VERDIGRIS } else { ROOF_BLACK };
        m.verge = m.trim;
        m.bond = scales;
        m.glass = b.g.pick(Of::Window, &[LATTICE, GLASS_AMBER, GLASS_DRAPE, LATTICE, GLASS_LANCET]);
        m.shop = LATTICE;
        m.shutter = AIR;
        m.door = b.g.pick(Of::Whim, &[DOOR_DARK, DOOR_BLACK, DOOR_PLANK, DOOR_RED]);
        m.awning = DARK_OAK;
        m.stripe = DARK_OAK;
        m.rail = if t >= 2 { BALUSTER_DARK } else { WROUGHT };
        m.metal = STEEL_DARK;
        m.pipe = PIPES;
        m.lamp = LANTERN;
        m.chimney = BLACK_BRICK;
        m.pave = [DEEP_COBBLE, COBBLE, STONE_BRICK, STONE_BRICK, TILE_SLATE][t];
        let s = &mut b.sh.st;
        s.inner = [COBBLE, PLASTER_CREAM, STONE_BRICK, PANEL_DARK, DAMASK_RED][t];
        s.floor = [COBBLE, SPRUCE, TILE_SLATE, TILE_CHECK, BLACK_MARBLE][t];
        s.ceil = DARK_OAK;
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let t = b.tier();
        b.levels(n, if b.a.front == Front::Grand { 1 } else { 0 }, if t > 0 { b.a.tall.clamp(4, 7) } else { 3 }, if t >= 2 { 4 } else { 3 });
        let pitch = 1.45 + 0.9 * b.g.much(Of::Pitch);
        let body = (x0, z0, x1, z1);
        b.wing(body, 0, n);
        if w <= 11 && !b.sh.sealed {
            b.top(Form::Gable(pitch), body, n, false, 0.0);
        } else {
            b.top(Form::Gable(pitch.min(1.9)), body, n, true, 0.0);
            // gables side by side, each as if it stood alone
            let k = (w / 9).clamp(1, 4);
            let step = w / k;
            for i in 0..k {
                let half = (step / 2 - 1).clamp(2, 4);
                let c = x0 + step * i + step / 2;
                b.top(Form::Gable(pitch), (c - half, z0, c + half, z0 + d / 2), n, false, 0.0);
            }
        }
        // a turret that begins on the first floor and has nothing under it but a bracket
        if t >= 1 && n >= 2 && w >= 7 && b.g.get(Of::Corner) >= 6 && !b.sh.sealed {
            let east = if b.streets[1] != b.streets[3] { b.streets[1] } else { b.g.get(Of::Whim) & 1 == 1 };
            let x = if east { x1 - 2 } else { x0 };
            let q = (x, z0 - 2, x + 2, z0);
            let y = *b.sh.ys.last().expect("a floor");
            if b.sh.ys.len() as i32 == n + 1 {
                b.sh.ys.push(y + 4);
            }
            b.wing(q, 1, n + 1);
            b.top(Form::Pyramid(3.0), q, n + 1, true, 0.0);
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let t = b.tier();
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] {
                    continue;
                }
                if q.len <= 3 {
                    // (a turret: one slit to a side)
                    if f > 0 && q.len == 3 {
                        b.bay(&q, 1, 1, if f + 1 == n { SLIM } else { LANCET_LOW });
                        if f == 1 { for u in 0..3 { b.put(&q, u, q.lo - 1, 0, corbel(m.trim)); } }
                    }
                    continue;
                }
                let bay = b.g.pick(Of::Rhythm, &[1, 2, 2, 1, 2]);
                let v = rhythm(q.len, bay, if bay == 1 { 2 } else { 1 }, 1);
                if f == 0 && q.front {
                    b.way_in(&q, &v, &Fronts { shop: SHOP, house: LOW, shut: SHUT });
                } else {
                    for (i, (u, w)) in v.iter().enumerate() {
                        let art = if b.sh.sealed { SHUT } else if f == 0 { LOW } else if i % 4 == 2 && b.g.get(Of::Show) > 10 { NICHE } else { [LANCET_LOW, PAIR, SLIM][(b.g.one(Of::Window, 3) + f as usize) % 3] };
                        b.bay(&q, *u, *w, if q.high() >= 5 && art == LANCET_LOW { LANCET } else { art });
                    }
                }
                self.ribs(b, &q, &v);
                // a belt at every floor, and under the roof a row of brackets
                if t >= 1 && f > 0 { b.course(&q, q.lo, shelf(m.trim)); }
                if q.last && t >= 2 {
                    for u in 0..q.len {
                        b.on(&q, u, q.hi, if u % 2 == 0 { corbel(m.trim) } else { shelf(m.trim) });
                    }
                }
            }
        }
    }

    fn tops(&self, b: &mut Build) {
        for g in b.gables.clone() {
            self.steps(b, &g);
        }
        let m = b.m;
        for t in b.tops.clone() {
            if matches!(t.form, Form::Pyramid(_)) {
                b.crest(&t, m.metal, false);
            }
            // along the ridge, something that could be thorns
            if let Form::Gable(_) = t.form {
                if b.tier() >= 2 {
                    let (cx, cz) = ((t.x0 + t.x1) / 2, (t.z0 + t.z1) / 2);
                    for i in (if t.along_x { t.x0 + 1 } else { t.z0 + 2 }..if t.along_x { t.x1 } else { t.z1 }).step_by(2) {
                        let (x, z) = if t.along_x { (i, cz) } else { (cx, i) };
                        if let Some(y) = b.eaves(x, z) {
                            b.k.soft(x, y.ceil() as i32, z, st(m.metal, shape::THIN));
                        }
                    }
                }
            }
        }
        self.organ(b);
        // whoever looks down from the eaves
        if b.tier() >= 2 {
            if let Some(q) = b.faces(b.sh.wings[0].to - 1).into_iter().find(|q| q.dir == N && q.len >= 6) {
                for u in [1, q.len - 2] {
                    let (x, z) = q.at(u, 1);
                    b.k.prop(p::GARGOYLE, x as f32 + 0.5, q.hi as f32 - 1.0, z as f32 + 0.6, q.dir as f32);
                }
            }
        }
    }

    fn heart(&self, b: &mut Build) {
        // a chain over a wheel, and two weights, one up and one down
        let m = b.m;
        // (where goods go up, and nowhere else)
        if !matches!(b.a.cat, Cat::Craft | Cat::Works | Cat::Farm) && !matches!(b.kin, GENERAL | GROCER | GUILDHALL | DEPARTMENT) {
            return;
        }
        let n = b.sh.wings[0].to;
        let Some(q) = b.faces(n - 1).into_iter().filter(|q| q.dir == N && q.len >= 6).max_by_key(|q| q.len) else { return };
        let u = if b.g.get(Of::Whim) & 1 == 1 { 1 } else { q.len - 2 };
        let (top, foot) = (q.hi - 1, b.sh.ys[0] + 4);
        if top - foot < 5 || !b.room_before(&q, u, u, top, 1) {
            return;
        }
        for y in foot..top {
            b.on(&q, u, y, CHAIN);
        }
        b.put(&q, u, top, 1, st(m.metal, shape::WALL));
        let far = (top - foot - 2) as f32;
        let at = b.point(&q, u, foot, 1);
        b.moves(at, Motion::Slide { axis: 1, far, every: 31.0, rest: 0.22, late: b.g.much(Of::Whim) }, vec![([0, 0, 0], st(RIVETED, shape::WALL)), ([0, -1, 0], st(STEEL_DARK, shape::POST))], true);
    }

    /// A door at the end of a throat of stone.
    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, m.wall);
            }
        }
        b.wall(q, d, q.lo + 3, if q.high() > 3 { pane(GLASS_LANCET) } else { m.frame });
        b.door(q, d, m.door);
        for s in [d - 1, d + 1] {
            for y in q.lo + 1..=q.lo + 3 {
                b.on(q, s, y, half(m.trim));
            }
        }
        b.on(q, d - 1, q.lo + 4, stair(m.trim, E));
        b.on(q, d + 1, q.lo + 4, stair(m.trim, W));
        b.on(q, d, q.lo + 4, m.trim);
        b.on(q, d, q.lo + 5, st(m.trim, shape::WALL));
        let l = if d + 2 < q.len { d + 2 } else { d - 2 };
        b.on(q, l, q.lo + 3, m.lamp);
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi + 1, z, q.dir);
    }

    /// Arch within arch within arch, and a rose over it.
    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        let mid = q.mid();
        let half_w = if q.len >= 13 { 4 } else { 3 };
        let high = q.high();
        for u in mid - half_w..=mid + half_w {
            let a = (u - mid).abs();
            let top = q.lo + high + (half_w - a) * 2;
            for y in q.lo + 1..=top {
                b.bare(q, u, y, 1);
                if y < q.hi {
                    b.wall(q, u, y, if a <= 1 { m.accent } else { m.wall });
                }
                if a >= 2 {
                    b.off(q, u, y, 1, if a == half_w { m.trim } else { half(m.trim) });
                }
            }
            if a < half_w {
                b.off(q, u, top, 1, if a == 0 { m.trim } else { stair(m.trim, if u < mid { E } else { W }) });
                b.off(q, u, top - 1, 1, under(m.trim, if a == 0 { S } else if u < mid { W } else { E }));
            } else {
                b.off(q, u, top + 1, 1, st(m.trim, shape::WALL));
                b.off(q, u, top + 2, 1, st(m.trim, shape::THIN));
            }
        }
        for u in [mid - 1, mid] {
            b.wall(q, u, q.lo + 3, pane(GLASS_ROSE));
        }
        b.door(q, mid, m.door);
        b.door(q, mid - 1, m.door);
        for u in [mid - 2, mid + 1] {
            b.off(q, u, q.lo + 3, 2, m.lamp);
        }
    }

    /// A spire, four times as high as it is wide.
    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Pyramid(3.1), q, floor, true, 0.0);
    }

    fn ink(&self, b: &Build, c: u8, _: i32, _: i32) -> Option<State> {
        let m = &b.m;
        Some(match c {
            b'<' => under(m.trim, W),
            b'>' => under(m.trim, E),
            b'T' => m.accent,
            b'e' => pane(GLASS_LANCET),
            // somebody of stone, in the wall
            b'H' => MEDALLION_DARK,
            _ => return None,
        })
    }
}

impl Grau {
    /// What holds the wall up from outside.
    fn ribs(&self, b: &mut Build, q: &Face, v: &[(i32, i32)]) {
        let m = b.m;
        let t = b.tier();
        if t == 0 || q.dir == S {
            return;
        }
        for u in 0..q.len {
            let edge = u == 0 || u == q.len - 1;
            let pier = v.iter().all(|(a, w)| u < *a || u >= a + w);
            if !(edge || pier && t >= 2 && b.g.get(Of::Corner) % 3 != 0) {
                continue;
            }
            for y in q.lo + 1..=q.hi {
                if q.f == 0 {
                    b.on(q, u, y, if y == q.hi { slope(m.trim) } else { m.base });
                } else {
                    b.on(q, u, y, half(m.trim));
                }
            }
            if q.last && t >= 2 {
                b.on(q, u, q.hi + 1, st(m.trim, shape::WALL));
                b.on(q, u, q.hi + 2, st(m.trim, shape::THIN));
            }
        }
    }
    /// A gable that goes up in steps, with a window in it for whoever is up there.
    fn steps(&self, b: &mut Build, g: &Gable) {
        let m = b.m;
        let q = g.q;
        if b.sh.attached[q.dir] && g.y - g.base < 3 {
            return;
        }
        let cap = if matches!(m.gable, FRAME | GREY_WOOD | BATTEN_TAR) { m.trim } else { m.gable };
        for u in 0..q.len {
            // two blocks to a step, counted from the nearer end of it
            let top = |u: i32| { let (x, z) = q.at(u, 0); b.eaves(x, z).map_or(g.base, |y| y.ceil() as i32) };
            let near = if u <= g.u { (u / 2 * 2 + 1).min(g.u) } else { let e = (q.len - 1 - u) / 2 * 2 + 1; (q.len - 1 - e).max(g.u) };
            let h = top(near).max(top(u));
            if h < g.base + 1 {
                continue;
            }
            let from = (g.base + 1..=h).rev().take_while(|y| b.see(&q, u, *y, 0) == KEEP || b.see(&q, u, *y, 0) == AIR || id(b.see(&q, u, *y, 0)) != m.gable).last().unwrap_or(h + 1);
            for y in from..=h {
                b.put(&q, u, y, 0, cap);
            }
            b.put(&q, u, h + 1, 0, low(m.trim));
        }
        let high = g.y - g.base;
        if q.dir != N && b.sh.attached[q.dir] || high < 3 {
            return;
        }
        if high >= 7 && b.g.get(Of::Show) >= 6 {
            // an eye
            b.wall(&q, g.u, g.base + 3, pane(GLASS_ROSE));
            for (a, k, s) in [(-1, 0, cheek_out(m.trim)), (1, 0, cheek_out(m.trim)), (0, 1, cheek_out(m.trim)), (0, -1, cheek_out(m.trim))] {
                b.on(&q, g.u + a, g.base + 3 + k, s);
            }
        } else {
            b.glaze(&q, g.u, 1, g.base + 1, g.base + 2, m.glass);
            b.on(&q, g.u, g.base + 3, corbel(m.trim));
        }
        let (x, z) = q.at(g.u, 0);
        if let Some(y) = (g.base..g.y + 4).rev().find(|y| !matches!(b.k.c.get(x, *y, z), KEEP | AIR)) {
            b.k.put(x, y + 1, z, st(m.metal, shape::WALL));
            b.k.put(x, y + 2, z, st(m.metal, shape::THIN));
        }
    }
    /// Chimneys: a row of pipes, no two as long as each other.
    fn organ(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let m = b.m;
        if b.sh.sealed {
            return;
        }
        let x = if b.g.get(Of::Whim) & 2 == 0 { x0 } else { x1 };
        let z = z0 + (z1 - z0) * 2 / 3;
        let Some(top) = b.eaves((x0 + x1) / 2, z) else { return };
        let from = b.sh.ys[b.sh.wings[0].to as usize] + 1;
        let to = top.ceil() as i32;
        for k in 0..4 {
            let zz = z - 2 + k;
            for y in from..to {
                b.k.put(x, y, zz, m.chimney);
            }
            let long = 2 + [1, 3, 4, 2][(k as usize + b.g.get(Of::Whim) as usize) % 4];
            for y in to..to + long {
                b.k.put(x, y, zz, st(if b.tier() >= 3 { PIPES_BRASS } else { PIPES }, shape::WALL));
            }
            if k % 2 == 1 {
                b.k.smoke(x, to + long, zz);
            }
        }
    }
}
fn cheek_out(m: Id) -> State {
    flat(m)
}
