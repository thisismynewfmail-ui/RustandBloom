//! Meridian was finished last year, and will be next year.
//!
//! What it is of depends on when the money came: slabs of raw concrete with a hole for everybody, brick with iron stairs down
//! the front of it, panels clipped on over the weekend, and at the top glass from one floor to the next, with fins on it that
//! open and close a little, all together, every eleven seconds. The lifts go up on the outside, so that one can see them. They
//! go up empty too. There are more of them at night.

use super::super::art::Art;
use super::super::deck::On;
use super::super::gene::Of;
use super::super::roof::Form;
use super::super::wall::*;
use super::super::Build;
use super::Tongue;
use crate::civ::arch::*;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::plan::Order;
use crate::civ::shell::Front;
use crate::world::block::*;

pub struct Metro;

/// Six ways a block of it may be, by when it was built and how high it was allowed to go.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way { Raw, Brick, Panel, Frame, Glass, Deco }
/// And four that a wall of glass may be.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Skin { Fins, Bands, Lattice, Bare }

// ---- bays; letters of their own in `ink`
const RAW: Art = &["w/e", "g/e e", "g/e e", "w/e"];
const RAW_LOGGIA: Art = &["g", "g", "g/+", "w"];
const SASH: Art = &["g", "g", "w/_"];
const SASH_AC: Art = &["g", "g", "w/A"];
const RIBBON: Art = &["k", "k", "P"];
const PANEL: Art = &["g", "g", "P"];
const PANEL_RAIL: Art = &["g", "g", "g/r"];
const CURTAIN: Art = &["k"];
const CURTAIN_LIT: Art = &["L", "k", "k"];
const PILLARS: Art = &["a", "g", "g", "w"];
const GREEN: Art = &["k", "k", "k/=", "P"];
const SHOP: Art = &["S/S", "L/ ", "G", "G", "G"];
const SHOP_CLOSED: Art = &["S/S", "R", "R", "R"];
const LOBBY: Art = &["k", "k", "k", "k"];
const SHUT: Art = &["w", "B", "w"];
const REVEAL: Art = &["k/eee", "k/e e", "k/e e"];
const REVEAL_GREEN: Art = &["k/eee", "k/e e", "k/e=e"];
const SLATS: Art = &["W", "W", "W"];

impl Metro {
    fn way(b: &Build) -> Way {
        let v: &[Way] = match b.tier() { 0 => &[Way::Raw, Way::Raw, Way::Brick], 1 => &[Way::Brick, Way::Panel, Way::Raw, Way::Brick], 2 => &[Way::Panel, Way::Brick, Way::Panel, Way::Deco, Way::Glass], 3 => &[Way::Glass, Way::Glass, Way::Deco, Way::Panel], _ => &[Way::Glass, Way::Glass, Way::Deco] };
        let way = b.g.pick(Of::Mass, v);
        // (glass from top to bottom is for what goes up so far that one stops counting)
        if way == Way::Glass && b.sh.ys.len() > 1 && b.sh.storeys() < 9 || way == Way::Glass && b.o().high > 0 && b.o().high < 9 || way == Way::Glass && b.o().high == 0 && b.a.floors.1 < 9 { Way::Frame } else { way }
    }
    fn skin_of(b: &Build) -> Skin {
        b.g.pick(Of::Window, &[Skin::Fins, Skin::Bands, Skin::Lattice, Skin::Fins, Skin::Bare, Skin::Bands])
    }
    /// Is it a tower, or a house in a street?
    fn tall(b: &Build) -> bool {
        b.sh.storeys() >= 9
    }
}

impl Tongue for Metro {
    fn room(&self, _: &Order) -> [i32; 4] {
        [1, 1, 1, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let way = Self::way(b);
        let hue = b.g.get(Of::Hue) as usize;
        let of = |v: &[Id]| v[hue * v.len() / 16];
        let m = &mut b.m;
        m.base = CONCRETE_DARK;
        (m.wall, m.upper, m.frame, m.trim, m.accent) = match way {
            Way::Raw => (BOARD_CONCRETE, of(&[BOARD_CONCRETE, CONCRETE, CONCRETE_RIB, CONCRETE_PANEL]), CONCRETE, CONCRETE_DARK, of(&[CONCRETE_DARK, CORTEN, GLAZED_OXBLOOD, CONCRETE_DARK])),
            Way::Brick => { let q = of(&[RED_BRICK, BROWN_BRICK, BRICK_LONG, YELLOW_BRICK, DARK_BRICK, WHITE_BRICK, BRICK_IVORY, GLAZED_GREEN]); (q, q, q, CONCRETE_WHITE, of(&[CONCRETE_WHITE, DARK_BRICK, STONE_TRIM])) }
            Way::Panel => { let q = of(&[CLAD_WHITE, CONCRETE_PANEL, TRAVERTINE, CORTEN, CLAD_BLACK, CONCRETE_WHITE, FIN_WOOD, GREEBLE_LIGHT]); (q, q, STEEL_DARK, CONCRETE_WHITE, of(&[CLAD_BLUE, CLAD_RED, FIN_WOOD, CORTEN, CLAD_BLACK, GLAZED_GREEN])) }
            Way::Frame => { let q = of(&[TRAVERTINE, CONCRETE_WHITE, CLAD_BLACK, BOARD_CONCRETE, ASHLAR_GREY, CORTEN, CLAD_WHITE, BRICK_LONG]); (q, q, q, if q == CLAD_BLACK || q == CORTEN { STEEL_DARK } else { CONCRETE_WHITE }, of(&[FIN_WOOD, CORTEN, FIN_WOOD, GREEN_WALL])) }
            Way::Glass => (BLACK_MARBLE, of(&[CURTAIN_WALL, GLASS_BLUE, GLASS_BRONZE, GLASS_GREEN, GLASS_DARK, GLASS_BLUE]), STEEL, STEEL_DARK, FIN_STEEL),
            Way::Deco => (RUSTIC_DARK, of(&[ASHLAR, YELLOW_BRICK, ASHLAR_WHITE, TRAVERTINE]), ASHLAR, DENTIL, of(&[FRIEZE, FRIEZE_GOLD, GLAZED_GREEN])),
        };
        m.cornice = if way == Way::Glass { STEEL_DARK } else { m.trim };
        m.sill = CONCRETE_WHITE;
        m.roof = CONCRETE;
        m.ridge = m.trim;
        m.verge = m.trim;
        m.gable = m.upper;
        m.glass = match way { Way::Raw => WINDOW, Way::Brick => b.g.pick(Of::Window, &[WINDOW, GLASS_CURTAINED]), _ => GLASS_BLUE };
        m.shop = GLASS_SHOP;
        m.shutter = AIR;
        m.door = if t == 0 { DOOR_STEEL } else { b.g.pick(Of::Whim, &[DOOR_GLASS, DOOR_PANE]) };
        m.awning = b.g.pick(Of::Hue, &[AWNING_RED, AWNING_GREEN]);
        m.stripe = m.awning;
        m.rail = if way == Way::Brick { WROUGHT } else { GLASS_GREEN };
        m.metal = if way == Way::Glass { b.g.pick(Of::Stone, &[CONCRETE_WHITE, STEEL, STEEL_DARK, CONCRETE_WHITE, BRASS, FIN_STEEL]) } else { STEEL_DARK };
        m.pipe = PIPES;
        m.lamp = st(LAMP_STREET, shape::WALL);
        m.chimney = CONCRETE;
        m.pave = PAVER;
        let s = &mut b.sh.st;
        s.inner = [BOARD_CONCRETE, PLASTER_WHITE, PLASTER_WHITE, CLAD_WHITE, TRAVERTINE][t];
        s.floor = [CONCRETE, CARPET_GREY, TERRAZZO, TERRAZZO, MARBLE][t];
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let way = Self::way(b);
        b.levels(n, 0, b.a.tall.clamp(4, 6), if b.tier() >= 4 { 4 } else { 3 });
        let body = (x0, z0, x1, z1);
        if matches!(b.kin, WAREHOUSE | FACTORY | FOUNDRY | GENERATOR) && n <= 2 {
            b.wing(body, 0, n);
            b.top(Form::Saw(5), body, n, true, 0.0);
            return;
        }
        if n < 9 || w < 12 || d < 12 {
            // a house in a street: now and then the topmost floors stand back from it, and it has a garden up there
            let back = n >= 4 && d >= 9 && b.g.get(Of::Crown) >= 7 && way != Way::Raw;
            b.wing(body, 0, if back { n - 1 } else { n });
            if back {
                b.wing((x0, z0 + 3, x1, z1), n - 1, n);
            }
            return;
        }
        let foot = (n / 7).clamp(1, 3);
        match (b.g.one(Of::Crown, 8), way) {
            // boxes that somebody has piled up in a hurry
            (6 | 7, Way::Glass | Way::Panel) => {
                b.wing(body, 0, foot);
                let mut f = foot;
                let mut k = 0;
                while f < n {
                    let to = (f + 2 + (k % 2)).min(n);
                    let off = |i: i64| if b.g.coin(i * 7 + k as i64 * 31, 0.5) { 0 } else { 2 };
                    let q = (x0 + off(1), z0 + off(2), x1 - off(3), z1 - off(4));
                    b.wing(q, f, to);
                    (f, k) = (to, k + 1);
                }
            }
            // steps, up to a point: how they built when they were still proud of it
            (_, Way::Deco) => {
                let steps = 4;
                for k in 0..steps {
                    let i = k * (w.min(d) / 10).max(1);
                    let (a, z) = (n * k / steps, n * (k + 1) / steps);
                    b.wing((x0 + i, z0 + i, x1 - i, z1 - i), a, z).cut = if k > 0 { 1 } else { 0 };
                }
            }
            // turned a little with every few floors, until it looks the other way
            (0 | 1, _) => {
                b.wing(body, 0, foot);
                let parts = ((n - foot) / 2).max(4);
                for k in 0..parts {
                    let t = k as f32 / parts as f32;
                    let c = ((t * 2.0 - 1.0).abs() * 4.0).round() as i32;
                    let (a, z) = (foot + (n - foot) * k / parts, foot + (n - foot) * (k + 1) / parts);
                    b.wing((x0 + 1, z0 + 1, x1 - 1, z1 - 1), a, z.max(a + 1)).cut = 1 + c;
                }
            }
            // two that lean on one foot, with a bridge between them
            (2, _) if w >= 18 => {
                let t = (w - 5) / 2;
                b.wing(body, 0, foot);
                b.wing((x0, z0 + 1, x0 + t - 1, z1 - 1), foot, n).cut = 2;
                b.wing((x1 - t + 1, z0 + 1, x1, z1 - 1), foot, n * 4 / 5).cut = 2;
                let y = n * 3 / 5;
                b.wing((x0 + t - 1, z0 + d / 2 - 2, x1 - t + 1, z0 + d / 2 + 2), y, y + 1);
            }
            // round at the corners, and narrower toward the top
            (3, _) => {
                b.wing(body, 0, foot);
                for k in 0..3 {
                    let i = 1 + k;
                    b.wing((x0 + i, z0 + i, x1 - i, z1 - i), foot + (n - foot) * k / 3, foot + (n - foot) * (k + 1) / 3).cut = 3;
                }
            }
            // a slab on a table, with a storey of air under it
            (4, _) => {
                b.wing(body, 0, foot);
                b.wing((x0 + 3, z0 + 3, x1 - 3, z1 - 3), foot, foot + 1);
                b.wing((x0, z0 + 1, x1, z1 - 1), foot + 1, n);
            }
            _ => {
                b.wing(body, 0, foot);
                b.wing((x0 + 1, z0 + 1, x1 - 1, z1 - 1), foot, n * 3 / 4);
                b.wing((x0 + 3, z0 + 1, x1 - 1, z1 - 4), n * 3 / 4, n);
            }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let way = Self::way(b);
        let tall = Self::tall(b);
        let poor = b.tier() == 0;
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] && !tall {
                    continue;
                }
                let bay = match way { Way::Raw => 3, Way::Brick => 2, Way::Frame => b.g.pick(Of::Rhythm, &[3, 4, 5, 4]), Way::Panel => b.g.pick(Of::Rhythm, &[3, 4, 2, 5]), Way::Glass => 3, Way::Deco => 2 };
                let v = match way { Way::Glass => vec![(0, q.len)], _ => rhythm(q.len, bay, 1, if q.len > 5 { 1 } else { 0 }) };
                if f == 0 && q.front {
                    let shop = if poor && b.g.get(Of::Show) < 8 { SHOP_CLOSED } else { SHOP };
                    b.way_in(&q, &rhythm(q.len, if way == Way::Brick { 3 } else { 4 }, 1, 1), &Fronts { shop, house: if way == Way::Raw || b.a.cat == Cat::Home && b.tier() < 2 { PANEL } else { LOBBY }, shut: SHUT });
                    self.order(b, &q, way);
                    continue;
                }
                if f == 0 && q.street {
                    for (u, w) in rhythm(q.len, 4, 1, 1) {
                        b.bay(&q, u, w, if b.sh.sealed { SHUT } else { SHOP });
                    }
                    continue;
                }
                for (i, (u, w)) in v.iter().enumerate() {
                    let odd = b.g.coin(f as i64 * 37 + i as i64 * 5 + q.dir as i64, 0.3);
                    let art = if b.sh.sealed && f < 2 { SHUT } else {
                        match way {
                            Way::Raw => if (i as i32 + f) % 2 == 0 && b.g.get(Of::Eyes) > 5 { RAW_LOGGIA } else { RAW },
                            Way::Brick => if odd && b.tier() < 3 { SASH_AC } else { SASH },
                            Way::Panel => if f % 4 == 3 && b.g.get(Of::Show) > 9 { GREEN } else if b.g.get(Of::Window) > 9 { RIBBON } else if odd { PANEL_RAIL } else { PANEL },
                            Way::Frame => if i as i32 == (f * 3 + b.g.get(Of::Whim) as i32) % 5 { SLATS } else if odd { REVEAL_GREEN } else { REVEAL },
                            Way::Glass => if f % 6 == 5 { CURTAIN_LIT } else { CURTAIN },
                            Way::Deco => PILLARS,
                        }
                    };
                    b.bay(&q, *u, *w, art);
                }
                self.order(b, &q, way);
            }
        }
        if way == Way::Brick && !tall && b.g.get(Of::Foot) >= 6 {
            self.fire_stairs(b);
        }
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let way = Self::way(b);
        let t = b.tier();
        if b.tops.is_empty() {
            let cap = match way { Way::Glass => KEEP, _ => low(m.trim) };
            // the top of a tower is what it is known by: some of them have been cut off at a slant
            if way == Way::Glass && Self::tall(b) && b.g.get(Of::Show) >= 6 {
                let w = b.sh.wings.iter().max_by_key(|w| (w.to, (w.x1 - w.x0) * (w.z1 - w.z0))).copied().expect("a wing");
                let to = b.g.one(Of::Whim, 4);
                let y = b.sh.ys[w.to as usize] + 1;
                let span = if to % 2 == 0 { w.z1 - w.z0 } else { w.x1 - w.x0 } as f32;
                for z in w.z0..=w.z1 {
                    for x in w.x0..=w.x1 {
                        if !w.covers(x, z) { continue }
                        let t = match to { 0 => w.z1 - z, 1 => x - w.x0, 2 => z - w.z0, _ => w.x1 - x } as f32;
                        let h = ((1.0 - t / span) * span * 0.8).round() as i32;
                        let edge = DIR.iter().any(|(a, c)| !w.covers(x + a, z + c));
                        for k in 0..=h {
                            if edge || k == h { b.k.soft(x, y + k, z, if k == h { st(m.metal, shape::CUBE) } else { m.upper }); }
                        }
                    }
                }
                return self.crown_lights(b);
            }
            b.parapet(1, if way == Way::Glass { m.upper } else if way == Way::Deco { m.accent } else { m.upper }, cap);
        }
        if way == Way::Brick || way == Way::Deco {
            for q in b.faces_last() {
                if !b.sh.attached[q.dir] {
                    b.course(&q, q.hi, corbel(m.trim));
                }
            }
        }
        let of: &[On] = match (way, t) {
            (_, 0) => &[On::Hut, On::Tank, On::Dish, On::Life, On::Duct],
            (Way::Brick, _) => &[On::Tank, On::Hut, On::Life, On::Cooler, On::Dish],
            (Way::Glass, _) => &[On::Cooler, On::Cooler, On::Mast, On::Garden, On::Duct],
            (_, 1) => &[On::Hut, On::Cooler, On::Duct, On::Life],
            _ => &[On::Hut, On::Garden, On::Cooler, On::Solar, On::Solar],
        };
        for f in 0..n {
            let k = b.roof_cells(f, 1).len() as i32;
            if k > 8 {
                b.clutter(f, (k / 14).clamp(1, 7), of);
            }
        }
        self.crown_lights(b);
    }

    fn heart(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        if b.tier() == 0 || n < 4 {
            return;
        }
        let Some(q) = b.faces(n / 2).into_iter().filter(|q| q.dir != S && !b.sh.attached[q.dir]).max_by_key(|q| q.len) else { return };
        let top = b.sh.ys[n as usize] - 1;
        let foot = b.sh.ys[1] + 1;
        if q.len >= 6 && top - foot > 8 {
            // the lift, on its two rails
            let u = if b.g.get(Of::Whim) & 1 == 0 { 1 } else { q.len - 2 };
            for y in foot..=top {
                b.on(&q, u, y, st(STEEL, shape::PLATE + S as u16));
            }
            let at = b.point(&q, u, foot, 1);
            let cab = vec![([0, 0, 0], st(GLASS_GREEN, shape::CUBE)), ([0, 1, 0], st(LAMP, shape::SLAB))];
            b.moves(at, Motion::Slide { axis: 1, far: (top - foot - 1) as f32, every: 24.0 + n as f32, rest: 0.16, late: b.g.much(Of::Whim) }, cab, false);
        }
        if Self::way(b) == Way::Glass {
            // fins that open a little, all together
            let w = b.sh.wings.iter().map(|w| w.to).max().unwrap_or(1);
            for f in (1..w).step_by(3) {
                for q in b.faces(f).into_iter().filter(|q| q.dir == N && q.len >= 5) {
                    for u in (2..q.len - 2).step_by(6) {
                        let at = b.point(&q, u, q.lo + 2, 1);
                        if b.room_before(&q, u, u, q.lo + 2, 1) {
                            let fin = (0..2).map(|k| ([0, k, 0], st(m.metal, shape::PLATE + W as u16))).collect();
                            b.moves(at, Motion::Swing { axis: 1, far: 0.35, every: 11.0, late: 0.0 }, fin, false);
                        }
                    }
                }
            }
        }
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        let home = b.a.cat == Cat::Home;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, if (x - d).abs() <= 1 && !home { pane(m.shop) } else { m.wall });
            }
        }
        b.wall(q, d, q.lo + 3, pane(m.shop));
        b.door(q, d, m.door);
        // a slab over it, and a strip of light under that
        for x in d - 1..=d + 1 {
            b.on(q, x, q.lo + 4, low(m.trim));
            b.on(q, x, q.lo + 3, if x == d { st(LAMP_TUBE, shape::CEIL) } else { KEEP_AIR });
        }
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi, z, q.dir);
    }

    fn portal(&self, b: &mut Build, q: &Face) {
        // a hall two storeys high, of nothing
        let m = b.m;
        let mid = q.mid();
        let half = if q.len >= 13 { 4 } else { 2 };
        for u in mid - half..=mid + half {
            for y in q.lo + 1..q.hi {
                b.wall(q, u, y, pane(m.shop));
                b.bare(q, u, y, 1);
            }
        }
        for u in [mid - half - 1, mid + half + 1] {
            for y in q.lo + 1..=q.hi {
                if (0..q.len).contains(&u) {
                    b.on(q, u, y, half_of(m.trim));
                }
            }
        }
        for u in mid - half - 1..=mid + half + 1 {
            b.on(q, u, q.hi, shelf(m.trim));
            b.on(q, u, q.hi + 1, st(NEON_BAR_WHITE, shape::CARPET));
        }
        b.door(q, mid, m.door);
        b.door(q, mid - 1, m.door);
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        // nothing so old-fashioned as a roof: a plate, and a light round it
        let y = b.sh.ys[floor as usize];
        let _ = (q, y);
    }

    fn ink(&self, b: &Build, c: u8, u: i32, _: i32) -> Option<State> {
        let m = &b.m;
        Some(match c {
            b'k' => if fast()[m.upper as usize].kind == Kind::Glass { m.upper } else { GLASS_BLUE },
            b'P' | b'W' => m.accent,
            b'L' => LED_WHITE,
            b'S' => half(if b.g.get(Of::Hue) % 3 == 0 { CLAD_BLACK } else if b.g.get(Of::Hue) % 3 == 1 { CLAD_RED } else { CLAD_BLUE }),
            b'R' => if b.g.coin(u as i64, 0.5) { ROLLER_TAGGED } else { ROLLER },
            b'A' => if u % 2 == 0 { half(AC_UNIT) } else { return None },
            b'D' => flat(m.metal),
            b'e' => half(m.trim),
            _ => return None,
        })
    }
}
const KEEP_AIR: State = AIR;
fn half_of(m: Id) -> State {
    half(m)
}

impl Metro {
    fn crown_lights(&self, b: &mut Build) {
        let (m, n) = (b.m, b.sh.storeys());
        // the tallest of them have to be seen by whatever flies
        if Self::tall(b) {
            let w = b.sh.wings.iter().max_by_key(|w| w.to).copied().expect("a wing");
            let (x, z) = ((w.x0 + w.x1) / 2, (w.z0 + w.z1) / 2);
            let y = b.sh.ys[w.to as usize] + 1;
            let h = 6 + n / 2;
            for k in 0..h {
                let s = st(if k % 4 == 3 { NEON_BAR_WHITE } else { m.metal }, if k < h / 3 { shape::WALL } else { shape::THIN });
                b.k.put(x, y + k, z, s);
            }
            b.k.put(x, y + h, z, st(NEON_RED, shape::WALL));
        }
    }
    /// What goes up the whole of it between the windows, and round it between the floors.
    fn order(&self, b: &mut Build, q: &Face, way: Way) {
        let m = b.m;
        match way {
            Way::Raw => {
                if q.f > 0 { b.course(q, q.lo, shelf(m.trim)) }
            }
            Way::Deco => {
                // ribs that do not stop until they are over the roof
                for u in (0..q.len).step_by(3) {
                    for y in q.lo + 1..=q.hi {
                        b.on(q, u, y, half(m.frame));
                    }
                }
            }
            Way::Panel => {
                if q.f > 0 && b.g.get(Of::Corner) > 7 { b.course(q, q.lo, shelf(m.trim)) }
            }
            Way::Frame => {
                if q.last { b.course(q, q.hi, shelf(m.trim)) }
            }
            Way::Glass => {
                let skin = Self::skin_of(b);
                for u in 0..q.len {
                    match skin {
                        // blades from the street to the sky
                        Skin::Fins => if u % 3 == (q.len - 1) % 3 / 2 || u == 0 || u == q.len - 1 {
                            for y in q.lo..q.hi { b.on(q, u, y, half(m.metal)); }
                        },
                        // every floor a shelf
                        Skin::Bands => { b.on(q, u, q.lo, shelf(m.metal)); }
                        // and some are held together from outside
                        Skin::Lattice => for y in q.lo..q.hi {
                            let k = (y + u).rem_euclid(12);
                            let l = (y - u).rem_euclid(12);
                            if k == 0 || l == 0 { b.on(q, u, y, half(m.metal)); }
                        },
                        Skin::Bare => { b.on(q, u, q.lo, flat(m.metal)); }
                    }
                }
            }
            Way::Brick => {
                if q.f == 1 { b.course(q, q.lo, shelf(m.trim)) }
            }
        }
    }
    /// Iron landings and ladders down the front of it.
    fn fire_stairs(&self, b: &mut Build) {
        let n = b.sh.storeys();
        let u0 = if b.g.get(Of::Whim) & 1 == 0 { 1 } else { -5 };
        for f in 1..n {
            let Some(q) = b.faces(f).into_iter().filter(|q| q.dir == N).max_by_key(|q| q.len) else { return };
            if q.len < 7 {
                return;
            }
            let u = if u0 < 0 { q.len + u0 } else { u0 };
            for k in u..u + 4 {
                b.bare(&q, k, q.lo + 1, 1);
                b.off(&q, k, q.lo, 1, sill_of(GRATE));
                b.off(&q, k, q.lo + 1, 1, lip(BARS));
            }
            if f + 1 < n {
                let k = if f % 2 == 0 { u } else { u + 3 };
                for y in q.lo + 1..=q.hi {
                    b.bare(&q, k, y, 1);
                    b.off(&q, k, y, 1, st(LADDER, S as u16));
                }
            }
        }
    }
}
fn sill_of(m: Id) -> State {
    st(m, shape::SLAB_TOP)
}
