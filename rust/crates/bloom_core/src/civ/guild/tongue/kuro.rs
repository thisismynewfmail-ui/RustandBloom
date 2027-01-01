//! Kurogane never took anything down. It built on.
//!
//! At the foot there is still the old house, with its tiles and its paper lanterns, and somebody boiling noodles in it. On that
//! stands a slab of somebody's year of plenty, each floor a different tenant and each with a sign as large as the floor; over
//! that, pods that came by crane; and the pipes of all of them go down the outside, because there was no more inside. The
//! walls are warm to the hand. Something turns on every roof. Nobody knows whose bill that is on.

use super::super::art::Art;
use super::super::deck::On;
use super::super::gene::Of;
use super::super::roof::Form;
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
use crate::world::props::p;

pub struct Kuro;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// as wide as a room, and a tenant to a floor
    Pencil,
    /// long balconies, one over the other, in the colour of the year it was built
    Slab,
    /// pods on a core
    Pods,
    /// what there was before: timber, tiles, lanterns
    Old,
    /// not built for anybody to live in, and lived in
    Works,
    /// black glass
    Spire,
}

// ---- bays; letters of their own in `ink`
const WINDOW_BAND: Art = &["g", "g", "w"];
const TENANT: Art = &["Z/Z", "g", "g", "S"];
const TENANT_AC: Art = &["Z/Z", "g", "g", "S/U"];
const BALCONY: Art = &["g", "g", "d/O"];
const BALCONY_AC: Art = &["g", "g/U ", "d/O"];
const POD: Art = &["w/M", "k/M M", "w/M"];
const OLD_LOW: Art = &["K", "K", "K/i"];
const OLD_UP: Art = &["Q", "Q", "t/_"];
const PIPED: Art = &["w/C ", "g/C ", "w/C "];
const GLASS_UP: Art = &["k"];
const SHOP: Art = &["N/N", "E/ ", "G", "G", "G"];
const SHOP_ROLLED: Art = &["N/N", "R", "G", "G"];
const BAR: Art = &["D/~", "G/h", "t/-"];
const SHUT: Art = &["w", "B", "w"];

impl Kuro {
    fn way(b: &Build) -> Way {
        let w = b.body.2 - b.body.0 + 1;
        let high = if b.o().high > 0 { b.o().high as i32 } else { b.a.floors.1 };
        let g = b.g.get(Of::Mass);
        if matches!(b.kin, FACTORY | FOUNDRY | GENERATOR | WAREHOUSE | GARAGE | LABORATORY) {
            return Way::Works;
        }
        if high <= 2 || matches!(b.kin, SHRINE | TEAHOUSE | NOODLES | BATHHOUSE) && high <= 3 {
            return if g < 11 { Way::Old } else { Way::Works };
        }
        match b.tier() {
            0 => if g < 8 { Way::Works } else if g < 12 { Way::Slab } else { Way::Pods },
            1 => if g < 7 { Way::Slab } else if g < 11 { Way::Pencil } else { Way::Pods },
            2 => if w <= 10 || g < 7 { Way::Pencil } else if g < 12 { Way::Slab } else { Way::Pods },
            _ => if high >= 9 || g > 9 { Way::Spire } else { Way::Pencil },
        }
    }
    /// The colour a neon of this house has, and the glyphs on it.
    fn neon(b: &Build) -> (Id, [Id; 3]) {
        b.g.pick(Of::Show, &[
            (NEON_BAR_PINK, [GLYPH_PINK, GLYPH_PINK2, AD_LOTUS]), (NEON_BAR_CYAN, [GLYPH_CYAN, GLYPH_CYAN2, AD_CARP]), (NEON_BAR_AMBER, [GLYPH_AMBER, GLYPH_AMBER2, AD_BOWL]), (NEON_BAR_VIOLET, [GLYPH_PINK2, GLYPH_CYAN, AD_EYE]),
            (NEON_BAR_GREEN, [GLYPH_GREEN, GLYPH_CYAN2, AD_CAN]), (NEON_BAR_PINK, [GLYPH_RED, GLYPH_PAPER, AD_EYE]), (NEON_BAR_CYAN, [GLYPH_CYAN2, GLYPH_GREEN, AD_CAN]), (NEON_BAR_AMBER, [GLYPH_RED, GLYPH_AMBER, AD_BOWL]),
        ])
    }
}

impl Tongue for Kuro {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        let _ = (b, q, floor, along_x);
    }
    fn room(&self, _: &Order) -> [i32; 4] {
        [2, 1, 1, 1]
    }

    fn mats(&self, b: &mut Build) {
        let t = b.tier() as usize;
        let way = Self::way(b);
        let hue = b.g.get(Of::Hue) as usize;
        let of = |v: &[Id]| v[hue * v.len() / 16];
        let neon = Self::neon(b).0;
        let m = &mut b.m;
        m.base = CONCRETE_DARK;
        (m.wall, m.upper, m.frame, m.trim, m.accent) = match way {
            Way::Pencil => { let q = of(&[CLAD_WHITE, CLAD_BLACK, RED_BRICK, CONCRETE_PANEL, BLACK_BRICK, CLAD_BLUE, TILE_WHITE, CLAD_RED, DARK_BRICK, GREEBLE_LIGHT]); (CLAD_BLACK, q, STEEL_DARK, STEEL_DARK, of(&[CLAD_BLACK, STEEL_DARK, CLAD_WHITE])) }
            Way::Slab => (CONCRETE_DARK, of(&[CONCRETE, CONCRETE_DARK, CONCRETE_PANEL, BOARD_CONCRETE]), CONCRETE_DARK, of(&[CLAD_RED, CORTEN, CLAD_BLUE, GLAZED_OXBLOOD, SIDING_TEAL, ROOF_RUST, GLAZED_GREEN, CLAD_RED]), CONCRETE),
            Way::Pods => (CONCRETE_DARK, of(&[GREEBLE_LIGHT, CLAD_WHITE, GREEBLE_DARK, GREEBLE_RUST]), STEEL_DARK, STEEL, CONCRETE_DARK),
            Way::Old => (BATTEN_TAR, of(&[BATTEN_DARK, PLASTER_WHITE, BATTEN_TAR, BAMBOO_WALL]), DARK_OAK, DARK_OAK, KUMIKO),
            Way::Works => (of(&[GREEBLE_DARK, CORRUGATED_RUST, CORRUGATED, RIVETED]), of(&[GREEBLE_DARK, GREEBLE_RUST, CORRUGATED, CORRUGATED_RUST]), STEEL_DARK, RUST_PLATE, VENT),
            Way::Spire => (BLACK_MARBLE, of(&[GLASS_DARK, GLASS_DARK, GLASS_BRONZE, GLASS_BLUE]), STEEL_DARK, STEEL_DARK, LACQUER_BLACK),
        };
        m.cornice = if way == Way::Slab { m.trim } else { m.frame };
        m.sill = STEEL_DARK;
        m.roof = b.g.pick(Of::Crown, &[ROOF_TEAL, ROOF_BLACK, ROOF_ASH, ROOF_BLACK]);
        m.ridge = ROOF_BLACK;
        m.verge = DARK_OAK;
        m.gable = BATTEN_DARK;
        m.glass = match way { Way::Old => SHOJI, Way::Slab => WINDOW, _ => GLASS_DARK };
        m.shop = GLASS_SHOP;
        m.shutter = AIR;
        m.door = if way == Way::Old { DOOR_SHOJI } else if t >= 3 { DOOR_GLASS } else { DOOR_STEEL };
        m.awning = b.g.pick(Of::Foot, &[AWNING_INDIGO, AWNING_RED, AWNING_INDIGO]);
        m.stripe = m.awning;
        m.rail = BARS;
        m.metal = STEEL_DARK;
        m.pipe = PIPES;
        m.lamp = if way == Way::Old { PAPER_LANTERN } else { st(neon, shape::WALL) };
        m.chimney = PIPES;
        m.pave = PAVER_DARK;
        let s = &mut b.sh.st;
        if way == Way::Old {
            (s.inner, s.floor, s.floor_up) = (PLASTER_WHITE, SPRUCE, TATAMI);
        }
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let n = b.floors();
        let way = Self::way(b);
        b.levels(n, 0, b.a.tall.clamp(4, 6), 3);
        let body = (x0, z0, x1, z1);
        match way {
            Way::Old => {
                b.wing(body, 0, n);
                b.top(if w > d { Form::Irimoya(1.0) } else { Form::Swept(0.95) }, body, n, w >= d, 1.0);
            }
            Way::Works if matches!(b.kin, FACTORY | FOUNDRY | WAREHOUSE) => {
                b.wing(body, 0, n);
                b.top(if b.g.coin(4, 0.5) { Form::Saw(4) } else { Form::Barrel(0.6) }, body, n, true, 0.0).m = Some(CORRUGATED_RUST);
            }
            Way::Pods => {
                // a core, and round it whatever was hung on it
                b.wing(body, 0, 1);
                for f in 1..n {
                    let off = |i: i64| if b.g.coin(i * 13 + f as i64 * 29, 0.45) { 2 } else { 0 };
                    let q = (x0 + if b.sh.attached[W] { 0 } else { off(1) }, z0 + off(2), x1 - if b.sh.attached[E] { 0 } else { off(3) }, z1 - off(4).min(d / 4));
                    b.wing(q, f, f + 1);
                }
            }
            Way::Spire if n >= 7 => {
                // it gets thinner, and stands on black legs
                let foot = (n / 8).clamp(1, 3);
                b.wing(body, 0, foot);
                let i = (w / 8).clamp(1, 2);
                b.wing((x0 + i, z0 + 1, x1 - i, z1 - 1), foot, n * 2 / 3).cut = 1;
                b.wing((x0 + i + 2, z0 + 1, x1 - i - 2, z1 - 3), n * 2 / 3, n).cut = if w > 14 { 3 } else { 1 };
            }
            _ => {
                let back = n >= 5 && d >= 9 && b.g.get(Of::Crown) >= 8;
                b.wing(body, 0, if back { n - 2 } else { n });
                if back {
                    b.wing((x0, z0 + 3, x1, z1), n - 2, n);
                }
            }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let way = Self::way(b);
        let (bar, _) = Self::neon(b);
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] && n < 9 {
                    continue;
                }
                let bay = match way { Way::Pencil => q.len - 2, Way::Slab => 3, Way::Pods => 3, Way::Old => 2, Way::Works => 2, Way::Spire => q.len };
                let v = if way == Way::Spire { vec![(0, q.len)] } else { rhythm(q.len, bay.max(1), 1, 1) };
                if f == 0 && q.front {
                    let rolled = b.g.get(Of::Foot) % 3 == 0 && b.tier() < 2;
                    b.way_in(&q, &rhythm(q.len, 3, 1, 1), &Fronts { shop: if way == Way::Old { BAR } else if rolled { SHOP_ROLLED } else { SHOP }, house: if way == Way::Old { OLD_LOW } else { PIPED }, shut: SHUT });
                    self.street(b, &q, way);
                    continue;
                }
                for (i, (u, w)) in v.iter().enumerate() {
                    let odd = b.g.coin(f as i64 * 37 + i as i64 * 5 + q.dir as i64, 0.35);
                    let front = q.dir == N || q.street;
                    let art = if b.sh.sealed && f < 2 { SHUT } else {
                        match way {
                            Way::Pencil => if !front { WINDOW_BAND } else if odd { TENANT_AC } else { TENANT },
                            Way::Slab => if odd { BALCONY_AC } else { BALCONY },
                            Way::Pods => POD,
                            Way::Old => if f == 0 { OLD_LOW } else { OLD_UP },
                            Way::Works => if odd { PIPED } else { WINDOW_BAND },
                            Way::Spire => GLASS_UP,
                        }
                    };
                    b.bay(&q, *u, *w, art);
                }
                match way {
                    // a strip of light round the edge of every third floor
                    Way::Spire => {
                        for u in 0..q.len {
                            if u % 4 == 0 || u == q.len - 1 {
                                for y in q.lo..q.hi { b.on(&q, u, y, flat(STEEL_DARK)); }
                            }
                            if f % 5 == 4 { b.on(&q, u, q.hi, flat(bar)); }
                        }
                    }
                    Way::Slab => b.course(&q, q.lo, shelf(CONCRETE_DARK)),
                    Way::Old => {
                        for u in [0, q.len - 1] {
                            for y in q.lo + 1..q.hi { b.wall(&q, u, y, m.frame); }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        let way = Self::way(b);
        if way == Way::Old {
            return;
        }
        if b.tops.is_empty() {
            b.parapet(1, if fast()[m.upper as usize].kind == Kind::Glass { m.frame } else { m.upper }, low(m.trim));
        }
        let of: &[On] = if way == Way::Spire { &[On::Cooler, On::Mast, On::Mast, On::Duct] } else { &[On::Hut, On::Cooler, On::Duct, On::Mast, On::Dish, On::Cooler, On::Tank, On::Life] };
        for f in 0..n {
            let k = b.roof_cells(f, 1).len() as i32;
            if k > 8 {
                b.clutter(f, (k / 9).clamp(1, 9), of);
            }
        }
        self.hoarding(b);
    }

    fn heart(&self, b: &mut Build) {
        let m = b.m;
        let n = b.sh.storeys();
        // what comes down the front of it in pipes
        let Some(q) = b.faces(0).into_iter().find(|q| q.front) else { return };
        let u = if b.g.get(Of::Whim) & 1 == 0 { q.len - 1 } else { 0 };
        if Self::way(b) != Way::Old {
            for y in 1..b.sh.ys[n as usize] {
                b.off(&q, u, y, 1, half(if y % 7 == 3 { VENT } else { m.pipe }));
            }
        }
        // and a fan where there is cooking, or welding, or three hundred people dancing
        if n >= 2 && (matches!(b.a.cat, Cat::Table | Cat::Craft | Cat::Works) || matches!(b.kin, CLUB | ARCADE | BATHHOUSE)) {
            let Some(w) = b.faces(1).into_iter().filter(|q| q.dir == N).max_by_key(|q| q.len) else { return };
            let u = if u == 0 { w.len - 3 } else { 2 };
            if w.len >= 6 && b.room_before(&w, u - 1, u + 1, w.lo + 2, 1) {
                for a in -1..=1 {
                    for k in 1..=3 {
                        b.wall(&w, u + a, w.lo + k, if a == 0 && k == 2 { VENT } else { m.upper });
                        if a != 0 || k != 2 { b.on(&w, u + a, w.lo + k, flat(m.metal)); }
                    }
                }
                let at = b.point(&w, u, w.lo + 2, 1);
                let (axis, _) = b.axes(&w);
                let blades = vec![([0, 0, 0], st(STEEL_DARK, shape::POST)), (if axis == 2 { [1, 0, 0] } else { [0, 0, 1] }, st(STEEL, shape::CARPET)), (if axis == 2 { [-1, 0, 0] } else { [0, 0, -1] }, st(STEEL, shape::CARPET))];
                b.moves(at, Motion::Spin { axis, rate: 0.9 }, blades, false);
            }
        }
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        let old = Self::way(b) == Way::Old;
        for x in u..u + w {
            for y in q.lo + 1..q.hi {
                b.wall(q, x, y, if old { m.frame } else { m.wall });
            }
        }
        b.wall(q, d, q.lo + 3, if old { m.frame } else { LAMP_TUBE });
        b.door(q, d, m.door);
        if old {
            // a cloth one ducks under, and a lantern on each side
            for s in [d - 1, d + 1] {
                b.on(q, s, q.lo + 3, PAPER_LANTERN);
            }
            b.on(q, d, q.lo + 3, flat(m.awning));
        }
        let (x, z) = q.at(d, 1);
        b.k.sign(x, q.hi, z, q.dir);
    }

    fn portal(&self, b: &mut Build, q: &Face) {
        // a gate of light in a black wall
        let (bar, glyph) = Self::neon(b);
        let mid = q.mid();
        let half = if q.len >= 11 { 3 } else { 2 };
        for u in mid - half..=mid + half {
            for y in q.lo + 1..q.hi {
                b.bare(q, u, y, 1);
                b.wall(q, u, y, if (u - mid).abs() == half { LACQUER_BLACK } else { pane(GLASS_DARK) });
            }
            b.on(q, u, q.hi, flat(bar));
        }
        for u in [mid - half, mid + half] {
            for y in q.lo + 1..=q.hi {
                b.on(q, u, y, flat(bar));
            }
        }
        for u in mid - 1..=mid + 1 {
            b.on(q, u, q.hi + 1, glyph[(u - mid + 1) as usize % 2]);
        }
        b.door(q, mid, DOOR_GLASS);
        b.door(q, mid - 1, DOOR_GLASS);
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Swept(1.1), q, floor, true, 1.0);
    }

    fn ink(&self, b: &Build, c: u8, u: i32, f: i32) -> Option<State> {
        let m = &b.m;
        let (bar, glyph) = Self::neon(b);
        let r = hash01(b.g.0, &[u as i64 / 2, f as i64]);
        Some(match c {
            b'Z' => if f % 2 == 1 { flat(bar) } else { flat(m.frame) },
            b'S' => if r < 0.3 { glyph[0] } else if r < 0.5 { glyph[1] } else if r < 0.58 { glyph[2] } else { m.accent },
            b'N' => half(if r < 0.5 { glyph[0] } else { glyph[1] }),
            b'E' => LAMP_TUBE,
            b'R' => if r < 0.6 { ROLLER_TAGGED } else { ROLLER },
            b'U' => half(AC_UNIT),
            b'C' => half(if r < 0.5 { CABLES } else { m.pipe }),
            b'd' => pane(DOOR_GLASS_PANE),
            b'O' => half(m.trim),
            b'M' => half(m.upper),
            b'k' => if fast()[m.upper as usize].kind == Kind::Glass { m.upper } else { pane(GLASS_FROST) },
            b'K' => KUMIKO,
            b'Q' => pane(SHOJI),
            b'D' => if u % 2 == 0 { PLASTER_WHITE } else { m.frame },
            _ => return None,
        })
    }
}
/// What is behind the rail of a balcony.
const DOOR_GLASS_PANE: Id = GLASS_DARK;

impl Kuro {
    /// What there is at the height of one's eyes: a roof of tiles over the pavement, lanterns, a machine that sells things.
    fn street(&self, b: &mut Build, q: &Face, way: Way) {
        let m = b.m;
        let (_, glyph) = Self::neon(b);
        let food = b.a.cat == Cat::Table;
        if way != Way::Old && (food || b.g.get(Of::Foot) >= 11) {
            for u in 0..q.len {
                b.off(q, u, q.hi, 1, slope(m.roof));
                b.off(q, u, q.hi - 1, 2, slope(m.roof));
                if u % 2 == 0 {
                    b.off(q, u, q.hi - 2, 2, PAPER_LANTERN);
                }
            }
        }
        // a sign that stands out over the street, read from both ends of it
        let n = b.sh.storeys();
        let u = if b.g.get(Of::Whim) & 1 == 0 { 0 } else { q.len - 1 };
        if way != Way::Old && n >= 3 && (b.a.cat != Cat::Home || b.g.get(Of::Show) > 11) {
            let y0 = b.sh.ys[1] + 2;
            let high = (b.sh.ys[n as usize] - y0 - 2).clamp(3, 9);
            for k in 0..high {
                let g = glyph[(k as usize / 2) % 2];
                b.off(q, u, y0 + k, 1, st(STEEL_DARK, shape::THIN));
                b.off(q, u, y0 + k, 2, g);
            }
        }
        if b.g.get(Of::Foot) % 2 == 0 {
            let u = if u == 0 { q.len - 2 } else { 1 };
            let (x, z) = q.at(u, 1);
            if b.clear(x, q.lo + 1, z) && b.sh.doors.iter().all(|d| (d.0 - x).abs() > 1) {
                b.k.prop(p::VENDING, x as f32 + 0.5, q.lo as f32 + 1.0, z as f32 + 0.4, q.dir as f32);
            }
        }
    }
    /// On the roof: a board on an iron frame, or a thing of light that turns.
    fn hoarding(&self, b: &mut Build) {
        let (bar, glyph) = Self::neon(b);
        let show = b.g.get(Of::Show);
        if b.tier() == 0 && show < 12 || b.a.cat == Cat::Home && show < 10 {
            return;
        }
        let Some(q) = b.faces_last().into_iter().filter(|q| q.dir == N && q.len >= 6).max_by_key(|q| q.hi) else { return };
        let y = q.hi + 2;
        let (w, h) = ((q.len - 2).min(7), 4);
        let u0 = (q.len - w) / 2;
        if show % 3 == 0 {
            // (as high again as the house, and one can see through it)
            let at = b.point(&q, q.mid(), y + 4, -(b.body.3 - b.body.1) / 2);
            let mut c: Vec<([i16; 3], State)> = vec![];
            for a in -2i16..=2 {
                for k in -2i16..=2 {
                    let rim = a.abs() == 2 || k.abs() == 2;
                    if a.abs() + k.abs() < 4 { c.push(([a, k, 0], st(if rim { bar } else { glyph[2] }, shape::PANE))); }
                }
            }
            b.moves(at, Motion::Spin { axis: 1, rate: 0.05 }, c, false);
            let (x, z) = (at.x as i32, at.z as i32);
            for k in 0..3 { b.k.soft(x, y - 1 + k, z, st(STEEL_DARK, shape::THIN)); }
            return;
        }
        for u in u0..u0 + w {
            for k in 0..h {
                let edge = k == h - 1 || u == u0 || u == u0 + w - 1;
                b.put(&q, u, y + 1 + k, 0, if edge { st(bar, shape::CUBE) } else { glyph[if (u + k) % 5 == 0 { 2 } else { (u as usize / 2) % 2 }] });
            }
            if (u - u0) % 3 == 0 {
                for k in 0..h { b.put(&q, u, y + k, -1, st(STEEL_DARK, shape::THIN)); }
                b.put(&q, u, y, 0, st(STEEL_DARK, shape::POST));
            }
        }
        let _ = (KEEP, v(0.0, 0.0, 0.0));
    }
}
