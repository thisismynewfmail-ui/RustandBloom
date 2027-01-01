//! Meridian has been rebuilt over itself four times, and nothing was ever quite taken away.
//!
//! Tenements of dark brick with iron stairs down the front; brown houses with steps up to the door; lofts on iron columns, for
//! whoever needed light and a floor that holds. Over them the apartment houses, on a foot of limestone, with a canopy to the
//! kerb and a tank on the roof. Towers from when they were proud, all piers, that step back as they go up; slabs of raw concrete
//! from when they were in a hurry; bronze and black glass from when there was money; and now glass from the street to the
//! clouds, every floor a line. Where the line ends stand boards and shingles, a porch, a lawn.
//!
//! None of it is there to be looked at. All of it looks at whoever comes along the street.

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
use crate::civ::shell::Front;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::props::p;

pub struct Metro;

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Way {
    /// dark brick, a shop underneath, iron stairs down the front
    Tenement,
    /// a narrow house with steps up to the door, and a bay to look out of
    Stoop,
    /// columns, and windows from one to the next
    Loft,
    /// a foot of limestone, ten storeys of brick, something to look up at on top of that
    Prewar,
    /// piers that go up until they are tired, and then step back
    Deco,
    /// the same people building for the public: stone, tall windows, bronze doors
    Hall,
    /// raw concrete with deep holes in it
    Raw,
    /// one frame like the next, a window deep in each
    Grid,
    /// bronze and black glass, standing on legs
    Bronze,
    /// glass, and every floor a line
    Glass,
    /// boards, shingles, a porch
    Porch,
    /// one storey and a signboard
    Strip,
    /// brick, steel sashes, saw-teeth
    Mill,
}
use Way::*;
const WAYS: [Way; 13] = [Tenement, Stoop, Loft, Prewar, Deco, Hall, Raw, Grid, Bronze, Glass, Porch, Strip, Mill];

// ---- bays: top row first, and before the wall after the stroke
const SASH: Art = &["g", "g", "w/_"];
const SASH_DRAWN: Art = &["g", "d", "w/_"];
const SASH_BOX: Art = &["g", "g", "w/A"];
const LOFTY: Art = &["W", "W", "W"];
const SILLED: Art = &["W", "W", "a"];
const DEEP_SET: Art = &["k/eee", "k/e e", "k/eee"];
const DEEP_LOW: Art = &["k/eee", "k/e e", "a/e e"];
const HOLE: Art = &["w/e", "k/e e", "k/e e", "w/e"];
const LOGGIA: Art = &["g", "g", "g/+", "w"];
const CURTAIN: Art = &["k"];
const LIT: Art = &["L", "k", "k"];
const SHOP: Art = &["S/S", "T/~", "G", "G", "b"];
const SHOP_PLAIN: Art = &["S/S", "T", "G", "G", "b"];
const SHOP_SHUT: Art = &["S/S", "R", "R", "R", "b"];
const LOBBY: Art = &["T", "G", "G", "G"];
const TALL: Art = &["g", "g", "g", "b"];
const SHUT: Art = &["w", "B", "w"];
const SASHES: Art = &["W", "W", "W", "w/_"];

/// A house for one family, or two.
fn small(k: u16) -> bool {
    matches!(k, ROW_HOUSE | TOWNHOUSE | VILLA | MANSION | COTTAGE | FARMHOUSE | SHACK | LONGHOUSE)
}

impl Metro {
    /// How high it goes, and which way it is built, by what it is for and who can afford it. It is known before anything is drawn.
    fn settle(o: &Order) -> (Way, i32) {
        let a = &ARCHES[o.arch as usize];
        let g = super::super::gene_of(o);
        let (k, t) = (kin(o.arch), o.tier);
        let much = (g.much(Of::Tall) * 0.5 + hash01(o.seed ^ 0x77, &[o.arch as i64]) * 0.25 + t as f32 / 4.0 * 0.25).clamp(0.0, 1.0);
        let n = if o.high > 0 { (o.high as i32).clamp(1, a.floors.1.max(3) + 2) } else { a.floors.0 + ((a.floors.1 - a.floors.0) as f32 * much).round() as i32 };
        let row = o.attached[1] || o.attached[3];
        let of = |v: &[Way]| g.pick(Of::Mass, v);
        let way = match k {
            _ if small(k) => if row && n >= 2 { if t >= 1 { of(&[Stoop, Stoop, Tenement]) } else { Tenement } } else { Porch },
            TENEMENT => if t == 0 { of(&[Tenement, Tenement, Raw]) } else { Tenement },
            LODGING | INN => if n <= 2 && !row { Porch } else { Tenement },
            LOFT => Loft,
            APARTMENTS => match t { 0 | 1 => of(&[Tenement, Prewar, Raw, Prewar]), 2 => of(&[Prewar, Prewar, Grid, Prewar, Raw]), _ => of(&[Prewar, Grid, Prewar, Bronze]) },
            SKYSCRAPER => match t { 0..=2 => of(&[Raw, Grid, Prewar, Raw]), 3 => of(&[Deco, Glass, Bronze, Grid, Deco]), _ => of(&[Deco, Glass, Bronze, Deco, Glass]) },
            HOTEL => if n >= 9 { of(&[Deco, Prewar, Glass, Prewar]) } else { Prewar },
            DEPARTMENT => of(&[Loft, Hall, Loft]),
            TOWN_HALL | COURTHOUSE | LIBRARY | BANK | MUSEUM | GUILDHALL | EMBASSY | POST_OFFICE | TEMPLE | CATHEDRAL | CHAPEL | MONASTERY | OBSERVATORY => if t >= 2 { of(&[Hall, Hall, Hall, Raw]) } else { of(&[Hall, Raw]) },
            WATCH_HOUSE | FIRE_STATION | PRISON | BARRACKS => of(&[Hall, Raw, Tenement, Hall]),
            SCHOOL | ACADEMY | HOSPITAL | CLINIC | ORPHANAGE => of(&[Prewar, Raw, Grid, Prewar]),
            THEATRE | MUSIC_HALL | CASINO | CLUB | ARCADE | GYM | BATHHOUSE => of(&[Hall, Loft, Hall, Strip]),
            LABORATORY => of(&[Raw, Grid]),
            _ if matches!(a.cat, Cat::Works | Cat::Farm) || matches!(k, FACTORY | FOUNDRY | WAREHOUSE | GARAGE | JOINERY | MASON | WEAVER | TANNERY | BOATYARD) => Mill,
            _ if n == 1 => Strip,
            _ => if row { of(&[Tenement, Loft, Tenement, Tenement]) } else { of(&[Strip, Tenement, Loft]) },
        };
        // (what stands on legs or is all glass has to be high enough for it)
        let way = match way { Bronze | Glass | Deco if n < 8 => Grid, w => w };
        (way, n)
    }
    fn way(b: &Build) -> Way {
        WAYS[b.way as usize]
    }
}

impl Tongue for Metro {
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        // (a parapet, and what stands behind it)
        let _ = (b, q, floor, along_x);
    }
    fn room(&self, o: &Order) -> [i32; 4] {
        let (way, _) = Self::settle(o);
        match way {
            Stoop => [3, 1, 1, 1],
            Porch => [4, 2, 2, 2],
            Prewar | Deco | Bronze | Glass => [2, 1, 1, 1],
            Hall => [3, 1, 1, 1],
            _ => [1, 1, 1, 1],
        }
    }

    fn mats(&self, b: &mut Build) {
        let (way, n) = b.wish.map_or_else(|| Self::settle(b.o()), |(w, n)| (WAYS[w as usize], n));
        (b.way, b.n) = (way as u8, n);
        let t = b.tier() as usize;
        let hue = b.g.get(Of::Hue) as usize;
        let of = |v: &[Id]| v[hue * v.len() / 16];
        let (second, show) = (b.g.get(Of::Stone) as usize, b.g.get(Of::Show));
        let and = |v: &[Id]| v[second * v.len() / 16];
        let m = &mut b.m;
        // foot, street wall, walls over it, what holds them, trim, and something to set against it
        (m.base, m.wall, m.upper, m.frame, m.trim, m.accent) = match way {
            Tenement => { let q = of(&[DARK_BRICK, BROWN_BRICK, RED_BRICK, BRICK_LONG, DARK_BRICK, BRICK_DIAPER]); (RUSTIC_DARK, and(&[BLACK_BRICK, RUSTIC_DARK, q, STEEL_DARK]), q, STEEL_DARK, and(&[ASHLAR_GREY, CONCRETE, STONE_BRICK, ASHLAR_GREY]), and(&[GLAZED_OXBLOOD, CLAD_BLACK, GLAZED_GREEN, CLAD_BLACK])) }
            Stoop => { let q = of(&[BRICK_LONG, BROWN_BRICK, DARK_BRICK, BRICK_LONG, RED_BRICK]); (and(&[RUSTIC_GREY, RUSTIC_DARK]), q, q, ASHLAR_GREY, and(&[ASHLAR_GREY, STONE_TRIM, CONCRETE]), and(&[ASHLAR_GREY, BRICK_LONG])) }
            Loft => { let q = of(&[STONE_TRIM, ASHLAR_GREY, CONCRETE, RUSTIC_GREY, STEEL_DARK]); (RUSTIC_DARK, STEEL_DARK, q, if q == STEEL_DARK { STEEL } else { COLUMN }, q, STEEL_DARK) }
            Prewar => (and(&[RUSTIC_GREY, RUSTIC_DARK, LIMESTONE_BRICK]), and(&[LIMESTONE_BRICK, ASHLAR_GREY, LIMESTONE_BRICK]), of(&[BROWN_BRICK, RED_BRICK, BRICK_LONG, DARK_BRICK, LIMESTONE_BRICK, BROWN_BRICK]), LIMESTONE_BRICK, STONE_TRIM, and(&[BRICK_DIAPER, BRICK_LONG, FRIEZE])),
            Deco => { let q = of(&[LIMESTONE_BRICK, ASHLAR_GREY, STONE_BRICK, LIMESTONE_BRICK, BRICK_LONG, TRAVERTINE]); (BLACK_MARBLE, BLACK_MARBLE, q, q, and(&[STONE_TRIM, BRASS, STONE_TRIM]), and(&[FRIEZE_DARK, CLAD_BLACK, CORTEN, FRIEZE_DARK])) }
            Hall => { let q = of(&[LIMESTONE_BRICK, ASHLAR_GREY, STONE_BRICK, TRAVERTINE]); (RUSTIC_GREY, q, q, if show > 7 { COLUMN } else { q }, STONE_TRIM, and(&[FRIEZE_DARK, CLAD_BLACK, CORTEN])) }
            Raw => (CONCRETE_DARK, BOARD_CONCRETE, of(&[BOARD_CONCRETE, CONCRETE, CONCRETE_RIB, CONCRETE_PANEL]), CONCRETE, CONCRETE, and(&[CONCRETE_DARK, CONCRETE_RIB, CONCRETE_DARK, CORTEN])),
            Grid => { let q = of(&[CONCRETE_PANEL, TRAVERTINE, CONCRETE, ASHLAR_GREY, BRICK_LONG]); (CONCRETE_DARK, CONCRETE_DARK, q, q, q, and(&[CONCRETE_DARK, CLAD_BLACK, CONCRETE_RIB])) }
            Bronze => (BLACK_MARBLE, BLACK_MARBLE, of(&[GLASS_BRONZE, GLASS_DARK, GLASS_DARK]), and(&[STEEL_DARK, CORTEN, STEEL_DARK]), STEEL_DARK, CLAD_BLACK),
            Glass => (BLACK_MARBLE, STEEL_DARK, of(&[GLASS_DARK, CURTAIN_WALL, GLASS_DARK, GLASS_BRONZE]), STEEL, and(&[STEEL, STEEL_DARK, STEEL]), STEEL_DARK),
            Porch => { let q = if t == 0 { SIDING_PEELING } else { of(&[SIDING_WHITE, BATTEN_DARK, BATTEN_PALE, SIDING_WHITE, BROWN_BRICK, SIDING_GREEN, RED_BRICK, SIDING_BLACK]) }; (if t < 2 { CONCRETE } else { FIELD_STONE }, q, q, PANEL_WHITE, if t == 0 { GREY_WOOD } else { SIDING_WHITE }, and(&[BRICK_LONG, FIELD_STONE, BROWN_BRICK])) }
            Strip => (CONCRETE_DARK, and(&[BROWN_BRICK, CONCRETE, BRICK_LONG, CONCRETE_PANEL]), and(&[BROWN_BRICK, CONCRETE, BRICK_LONG, CONCRETE_PANEL]), STEEL_DARK, STEEL_DARK, of(&[CLAD_BLACK, GLAZED_OXBLOOD, GLAZED_GREEN, CLAD_BLACK, CORTEN])),
            Mill => { let q = of(&[DARK_BRICK, BROWN_BRICK, RED_BRICK, BRICK_LONG, CONCRETE]); (RUSTIC_DARK, q, q, q, CONCRETE, CONCRETE_DARK) }
        };
        // (a floor is not to be seen from outside, unless it is meant to be)
        m.cornice = match way { Deco => m.accent, Glass | Bronze => m.accent, Raw | Grid => m.trim, _ => m.upper };
        m.sill = match way { Porch | Tenement | Stoop => m.trim, Prewar => STONE_TRIM, _ => CONCRETE };
        m.roof = match way { Porch => and(&[ROOF_ASH, ROOF_BROWN, ROOF_SLATE, ROOF_ASH]), Mill => if t < 2 { CORRUGATED } else { ROOF_SLATE }, _ => CONCRETE_DARK };
        m.ridge = m.roof;
        m.verge = m.trim;
        m.gable = m.upper;
        m.glass = match way { Tenement | Stoop | Porch => if t == 0 { WINDOW } else { and(&[WINDOW, GLASS_CURTAINED, WINDOW]) }, Loft | Mill => WINDOW, Prewar => and(&[WINDOW, GLASS_DARK, WINDOW]), Raw | Grid | Deco | Hall => and(&[GLASS_DARK, GLASS_BRONZE, GLASS_DARK]), _ => GLASS_DARK };
        m.shop = GLASS_SHOP;
        m.shutter = if way == Porch && show > 5 { and(&[BATTEN_DARK, PANEL_DARK, SHUTTER_GREEN]) } else { AIR };
        m.door = match way { Tenement | Mill => DOOR_STEEL, Stoop | Porch => of(&[DOOR_DARK, DOOR_BLACK, DOOR_OAK, DOOR_GREEN]), Prewar | Deco | Hall => DOOR_PANE, _ => if t == 0 { DOOR_STEEL } else { DOOR_GLASS } };
        m.awning = of(&[AWNING_GREEN, AWNING_OCHRE, AWNING_INDIGO, AWNING_RED]);
        m.stripe = m.awning;
        m.rail = match way { Porch => WROUGHT, Glass | Bronze => GLASS, _ => BARS };
        m.metal = match way { Glass => m.trim, _ => STEEL_DARK };
        m.pipe = PIPES;
        m.lamp = LANTERN;
        m.chimney = if way == Porch { m.accent } else { DARK_BRICK };
        m.pave = if way == Porch { PAVER } else { CURB };
        let s = &mut b.sh.st;
        s.inner = [PLASTER_CREAM, PLASTER_CREAM, PLASTER_WHITE, PANEL_WHITE, TRAVERTINE][t];
        s.floor = match way { Porch | Stoop => HERRING_OAK, Mill => CONCRETE, _ => [CONCRETE, TILE_OCTAGON, TERRAZZO, TERRAZZO, MARBLE][t] };
        s.floor_up = if t == 0 { GREY_WOOD } else if t < 3 { OAK } else { HERRING_DARK };
        // (the topmost ceiling is the roof as well)
        s.ceil = if matches!(way, Porch) { PLASTER_WHITE } else { CONCRETE };
        b.k.s = b.sh.st.clone();
    }

    fn masses(&self, b: &mut Build) {
        let (x0, z0, x1, z1) = b.body;
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let (way, n) = (Self::way(b), b.n);
        let body = (x0, z0, x1, z1);
        let row = b.sh.attached[1] || b.sh.attached[3];
        b.levels(n, match way { Stoop => 2, Porch => 1, Hall => 2, _ => 0 }, match way { Stoop | Porch => 4, Hall => b.a.tall.clamp(5, 7), _ => b.a.tall.clamp(4, 6) }, if matches!(way, Loft | Hall) { 4 } else { 3 });
        match way {
            Porch => self.cottage(b, body, n),
            Stoop => {
                b.wing(body, 0, n);
                // a bay that goes up past the parlour
                if w >= 7 && n >= 2 && b.g.get(Of::Eyes) >= 5 {
                    let u = if b.g.get(Of::Whim) & 1 == 0 { x0 + 1 } else { x1 - 3 };
                    b.wing((u, z0 - 1, u + 2, z0), 0, n - 1);
                }
            }
            Mill => {
                b.wing(body, 0, n);
                if n <= 2 {
                    b.top(if w.min(d) >= 11 { Form::Saw(5) } else { Form::Gable(0.5) }, body, n, w >= d || row, 0.0);
                }
            }
            Prewar if n >= 6 && w >= 13 => {
                // the back of it is cut in, so that everybody has a window; and the top of it stands back
                let top = if n >= 8 { 2 } else { 1 };
                let deep = d / 2 + 1;
                b.wing((x0, z0, x1, z0 + deep - 1), 0, n - top);
                let side = (w - 4) / 2;
                b.wing((x0, z0 + deep - 1, x0 + side - 1, z1), 0, n - top);
                b.wing((x1 - side + 1, z0 + deep - 1, x1, z1), 0, n - top);
                b.wing(body, 0, 1);
                b.wing((x0 + 2, z0 + 2, x1 - 2, z0 + deep - 1), n - top, n);
            }
            Deco => {
                // a foot as wide as the plot, and then four times a little less
                let foot = (n / 6).clamp(2, 4);
                b.wing(body, 0, foot);
                let steps = if w.min(d) >= 16 { 4 } else { 3 };
                let mut from = foot;
                for k in 0..steps {
                    let to = if k == steps - 1 { n } else { foot + ((n - foot) as f32 * [0.45, 0.72, 0.90][k as usize]) as i32 };
                    let i = 1 + k * if w.min(d) >= 20 { 2 } else { 1 };
                    if to > from && w - 2 * i >= 7 && d - 2 * i >= 7 {
                        b.wing((x0 + i, z0 + i, x1 - i, z1 - i), from, to);
                        from = to;
                    }
                }
                if from < n { b.wing((x0 + 2, z0 + 2, x1 - 2, z1 - 2), from, n); }
            }
            Raw => {
                // the stairs in a shaft of their own, without a window
                b.wing(body, 0, n);
                if w >= 12 && n >= 3 {
                    let x = if b.g.get(Of::Whim) & 1 == 0 { x0 } else { x1 - 4 };
                    let y = b.sh.ys[n as usize];
                    b.sh.ys.push(y + 4);
                    b.wing((x, z1 - 4, x + 4, z1), 0, n + 1);
                }
            }
            Grid if n >= 6 => {
                let foot = (n / 6).clamp(1, 2);
                b.wing(body, 0, foot);
                b.wing((x0 + 1, z0 + 1, x1 - 1, z1 - 1), foot, n);
            }
            Bronze => {
                b.wing((x0 + 2, z0 + 3, x1 - 2, z1 - 2), 0, 1);
                b.wing((x0, z0, x1, z1), 1, n);
            }
            Glass => {
                let foot = (n / 7).clamp(1, 3);
                b.wing(body, 0, foot);
                let (cut, half) = (b.g.pick(Of::Corner, &[0, 2, 3, 4]), foot + (n - foot) * 3 / 5);
                match b.g.one(Of::Crown, 3) {
                    // one shaft
                    0 => { b.wing((x0 + 1, z0 + 1, x1 - 1, z1 - 1), foot, n).cut = cut; }
                    // one that lets its shoulder drop
                    1 => {
                        b.wing((x0 + 1, z0 + 1, x1 - 1, z1 - 1), foot, half).cut = cut;
                        let q = if b.g.get(Of::Whim) & 1 == 0 { (x0 + 1, z0 + 1, x1 - 1 - w / 4, z1 - 1) } else { (x0 + 1 + w / 4, z0 + 1, x1 - 1, z1 - 1) };
                        b.wing(q, half, n).cut = cut;
                    }
                    // and one that grows narrower, a third at a time
                    _ => for k in 0..3 {
                        let i = 1 + k;
                        b.wing((x0 + i, z0 + i, x1 - i, z1 - i), foot + (n - foot) * k / 3, foot + (n - foot) * (k + 1) / 3).cut = cut;
                    },
                }
            }
            _ => { b.wing(body, 0, n); }
        }
    }

    fn skin(&self, b: &mut Build) {
        let m = b.m;
        let way = Self::way(b);
        let n = b.sh.storeys();
        if way == Porch {
            return self.boards(b);
        }
        // how many storeys of it are foot
        let foot = match way { Prewar if b.n >= 9 => 3, Prewar if b.n >= 5 => 2, Deco | Glass | Grid => b.sh.wings[0].to, _ => 1 };
        for f in 0..n {
            for q in b.faces(f) {
                if b.sh.attached[q.dir] && b.n < 9 {
                    continue;
                }
                if f == 0 && q.front {
                    let shops = b.sh.front == Front::Shop;
                    let bay = match way { Stoop => 2, Hall => 2, _ if shops => if q.len >= 9 { (q.len - 3) / 2 } else { 3 }, Tenement => 1, _ => 4 };
                    let shop = if b.tier() == 0 && b.g.get(Of::Show) < 7 { SHOP_SHUT } else if b.g.get(Of::Foot) > 7 && matches!(way, Tenement | Loft | Strip | Prewar) { SHOP } else { SHOP_PLAIN };
                    b.way_in(&q, &if shops { storefront(q.len, bay, b.g.get(Of::Whim) as usize) } else { rhythm(q.len, bay, 1, 1) }, &Fronts { shop, house: match way { Hall | Stoop => TALL, Tenement | Raw | Prewar => SASH, _ => LOBBY }, shut: SHUT });
                    continue;
                }
                if f == 0 && q.street {
                    for (u, w) in rhythm(q.len, if way == Stoop { 2 } else { 4 }, 1, 1) {
                        b.bay(&q, u, w, if b.sh.sealed { SHUT } else if matches!(way, Hall | Stoop) { TALL } else if b.a.cat == Cat::Home { SASH } else { SHOP_PLAIN });
                    }
                    continue;
                }
                if b.sh.sealed && f < 2 {
                    for (u, w) in rhythm(q.len, 1, 3, 1) { b.bay(&q, u, w, SHUT); }
                    continue;
                }
                // (a shaft with stairs in it has a slit, if that)
                if way == Raw && q.len <= 5 && f > 0 {
                    for (u, _) in rhythm(q.len, 1, 3, 2) { b.bay(&q, u, 1, CURTAIN); }
                    continue;
                }
                self.storey(b, &q, way, f < foot);
            }
        }
        if way == Prewar {
            self.limestone(b, foot);
        }
        for q in b.faces_last() {
            // (the hut over the stairs is no house)
            if !b.sh.attached[q.dir] && q.f < b.n && (q.f + 1 >= b.n || q.len > 5) {
                self.cornice(b, &q, way);
            }
        }
        if way == Bronze {
            self.legs(b);
        }
        if way == Tenement && b.g.get(Of::Foot) >= 5 && b.n >= 3 {
            self.fire_stairs(b);
        }
        let _ = m;
    }

    fn tops(&self, b: &mut Build) {
        let m = b.m;
        let way = Self::way(b);
        let n = b.sh.storeys();
        if way == Porch {
            return self.stack(b);
        }
        if !b.tops.is_empty() {
            return;
        }
        // a wall to the roof, of whatever the house is of, and a coping on that
        let wall = match way { Glass | Bronze => m.upper, Deco | Prewar | Loft => m.trim, _ => m.upper };
        b.parapet(if way == Glass { 2 } else { 1 }, wall, if matches!(way, Glass | Bronze) { flat_cap(m.metal) } else { low(m.trim) });
        let of: &[On] = match way {
            Tenement | Stoop => &[On::Cooler, On::Duct, On::Life],
            Loft | Prewar | Hall => &[On::Cooler, On::Duct],
            Strip => &[On::Cooler, On::Duct],
            _ => &[On::Cooler, On::Duct, On::Cooler, On::Mast],
        };
        for f in 0..n {
            let k = b.roof_cells(f, 1).len() as i32;
            if k > 16 {
                b.clutter(f, (k / 34).clamp(1, 5), of);
            }
        }
        // water has to be carried up where there are more than six floors to carry it to
        if matches!(way, Loft | Prewar | Tenement) && b.n >= 6 && b.g.get(Of::Crown) >= 6 {
            self.tank(b);
        }
        if b.n >= 9 {
            self.crown(b, way);
        }
    }

    fn heart(&self, b: &mut Build) {
        let way = Self::way(b);
        let n = b.n;
        // a cradle on two ropes: by the time the last window is clean the first is not
        if !matches!(way, Glass | Bronze | Grid | Deco) || n < 10 {
            return;
        }
        let f = b.sh.wings[0].to.min(n - 1).max(1);
        let Some(q) = b.faces(f + 1).into_iter().filter(|q| q.dir != S && !b.sh.attached[q.dir]).max_by_key(|q| q.len) else { return };
        let to = (f + 1..n).take_while(|k| b.faces(*k).iter().any(|w| (w.dir, w.x, w.z, w.len) == (q.dir, q.x, q.z, q.len))).last().unwrap_or(f + 1);
        let (top, low_) = (b.sh.ys[to as usize + 1] - 1, q.lo + 2);
        if q.len < 8 || top - low_ < 12 {
            return;
        }
        let u = 2 + b.g.one(Of::Whim, (q.len - 6).max(1) as usize) as i32;
        let (_, along) = b.axes(&q);
        let at = b.point(&q, u, low_, 2);
        let step = |k: i16, y: i16| if along == 0 { [k, y, 0] } else { [0, y, k] };
        let mut c = vec![];
        for k in -1i16..=1 {
            c.push((step(k, 0), st(STEEL, shape::SLAB)));
            c.push((step(k, 1), if k == 0 { st(BARS, shape::CARPET) } else { CHAIN }));
        }
        if b.room_before(&q, u - 1, u + 1, top - 1, 2) {
            b.moves(at, Motion::Slide { axis: 1, far: (top - low_ - 2) as f32, every: 220.0 + n as f32 * 2.0, rest: 0.1, late: b.g.much(Of::Heart) }, c, false);
        }
    }

    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32) {
        let m = b.m;
        let way = Self::way(b);
        match way {
            Stoop => {
                // up the steps, between two walls one can sit on, under a hood
                b.door(q, d, m.door);
                b.wall(q, d, q.lo + 3, pane(m.glass));
                for y in q.lo + 1..=q.lo + 3 {
                    for s in [-1, 1] { b.on(q, d + s, y, flat(m.trim)); }
                }
                for k in d - 1..=d + 1 { b.on(q, k, q.lo + 4, shelf(m.trim)); }
                for o in 1..=2 {
                    for s in [-1, 1] {
                        for y in 0..q.lo + 1 - o { b.off(q, d + s, y + 1, o, m.base); }
                        b.off(q, d + s, q.lo + 2 - o, o, low(m.trim));
                    }
                }
            }
            Prewar | Deco | Bronze | Glass => {
                for x in u..u + w {
                    for y in q.lo + 1..q.hi { b.wall(q, x, y, if y == q.hi - 1 { m.trim } else { pane(m.shop) }); }
                }
                b.door(q, d, m.door);
                // the canopy comes out to the kerb, and somebody stands under it
                if way == Prewar {
                    for o in 1..=2 {
                        for k in d - 1..=d + 1 { b.off(q, k, q.lo + 4, o, shelf(CLAD_BLACK)); }
                    }
                    for s in [-1, 1] { for y in q.lo + 1..=q.lo + 3 { b.off(q, d + s, y, 2, st(BRASS, shape::THIN)); } }
                } else {
                    for k in u..u + w { b.on(q, k, q.hi, shelf(m.metal)); }
                }
            }
            Strip => {
                for x in u..u + w {
                    for y in q.lo + 1..q.hi { b.wall(q, x, y, if y == q.hi - 1 { m.accent } else { pane(m.shop) }); }
                }
                b.door(q, d, m.door);
                for k in u..u + w { b.on(q, k, q.hi - 1, half(m.accent)); }
            }
            _ => {
                // set back half a step between two shop windows, or between two piers
                let home = b.a.cat == Cat::Home;
                for x in u..u + w {
                    for y in q.lo + 1..q.hi {
                        b.wall(q, x, y, if x == d || home { m.wall } else if y == q.hi - 1 { m.accent } else { pane(m.shop) });
                    }
                }
                b.door(q, d, m.door);
                b.wall(q, d, q.lo + 3, pane(m.glass));
                for y in q.lo + 1..=q.lo + 3 {
                    for s in [-1, 1] { b.on(q, d + s, y, flat(m.trim)); }
                }
                for k in d - 1..=d + 1 { b.on(q, k, q.lo + 4, shelf(m.trim)); }
            }
        }
        let (x, z) = q.at(d, 1);
        if b.a.cat != Cat::Home { b.k.sign(x, q.hi, z, q.dir); }
    }

    fn portal(&self, b: &mut Build, q: &Face) {
        let m = b.m;
        let mid = q.mid();
        let way = Self::way(b);
        let half_ = if q.len >= 15 { 4 } else if q.len >= 11 { 3 } else { 2 };
        // two storeys of it, if there are two
        let up = b.faces(1).into_iter().find(|w| w.dir == q.dir && w.x == q.x && w.z == q.z && w.len == q.len && w.f == 1);
        let high = if way == Hall { up.map_or(q.hi - 1, |w| w.hi - 2) } else { q.hi - 1 };
        for u in mid - half_..=mid + half_ {
            let pier = (u - mid).rem_euclid(2) == 0 && way == Hall || (u - mid).abs() == half_;
            for y in q.lo + 1..=high {
                if y == q.hi && !pier {
                    b.wall(q, u, y, m.accent);
                } else {
                    b.wall(q, u, y, if pier { m.wall } else { pane(m.shop) });
                }
                b.bare(q, u, y, 1);
                if pier && way == Hall { b.on(q, u, y, if m.frame == COLUMN { post(COLUMN) } else { half(m.frame) }); }
            }
        }
        for u in mid - half_ - 1..=mid + half_ + 1 {
            b.on(q, u, high + 1, if way == Hall { m.trim } else { shelf(m.metal) });
            if way == Hall { b.on(q, u, high + 2, low(m.trim)); }
        }
        for u in [mid - 1, mid + 1] {
            if (0..q.len).contains(&u) {
                b.wall(q, u, q.lo + 3, m.accent);
                b.door(q, u, m.door);
            }
        }
        // steps from one end of it to the other
        if q.lo > 0 { b.threshold(q, mid - half_, half_ * 2 + 1); }
        let (x, z) = q.at(mid, 1);
        b.k.sign(x, q.hi.min(high), z, q.dir);
        // two flags, for whoever has forgotten where this is
        if way == Hall && b.a.cat == Cat::Civic {
            for s in [-1, 1] {
                let u = mid + s * (half_ + 2);
                if (1..q.len - 1).contains(&u) {
                    for o in 1..=2 { b.off(q, u, high - 1, o, st(STEEL, shape::BEAM_Z)); }
                    let at = b.point(q, u, high - 2, 2);
                    let (axis, _) = b.axes(q);
                    b.moves(at, Motion::Swing { axis: 2 - axis, far: 0.12, every: 4.1, late: if s > 0 { 0.4 } else { 0.0 } }, vec![([0, 0, 0], st(CLAD_BLUE, shape::PLATE + E as u16)), ([0, -1, 0], st(CLAD_RED, shape::PLATE + E as u16))], false);
                }
            }
        }
    }

    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        // (a board on a wall is what there is on most of them, and a low roof on those that stand in a garden)
        if Self::way(b) == Porch {
            b.top(Form::Hip(0.8), q, floor, true, 1.0);
        }
    }

    fn ink(&self, b: &Build, c: u8, u: i32, f: i32) -> Option<State> {
        let m = &b.m;
        Some(match c {
            b'k' => if fast()[m.upper as usize].kind == Kind::Glass { m.upper } else { pane(m.glass) },
            b'W' => pane(WINDOW),
            b'd' => pane(if b.g.coin(u as i64 * 7 + f as i64 * 13, 0.5) { GLASS_CURTAINED } else { m.glass }),
            b'L' => LED_WHITE,
            b'S' => half(m.accent),
            b'T' => pane(if b.g.get(Of::Show) > 8 { GLASS_AMBER } else { m.glass }),
            b'R' => if b.g.coin(u as i64, 0.35) { ROLLER_TAGGED } else { ROLLER },
            b'A' => half(VENT),
            b'e' => half(m.trim),
            _ => return None,
        })
    }
}
/// A thin edge of metal on a wall of glass.
fn flat_cap(m: Id) -> State {
    st(m, shape::CARPET)
}

impl Metro {
    /// One storey of one wall, over the street.
    fn storey(&self, b: &mut Build, q: &Face, way: Way, foot: bool) {
        let m = b.m;
        let g = b.g;
        let odd = |i: i64, p: f32| g.coin(q.f as i64 * 37 + i * 5 + q.dir as i64 * 3, p);
        match way {
            Tenement | Stoop => {
                let bay = if way == Stoop && q.len >= 7 { 1 } else { g.pick(Of::Rhythm, &[1, 1, 2, 1]) };
                let pier = if bay == 2 { 2 } else { g.pick(Of::Window, &[1, 2, 1, 2]) };
                for (i, (u, w)) in rhythm(q.len, bay, pier, 1).into_iter().enumerate() {
                    let art = if odd(i as i64, 0.16) && b.tier() < 3 { SASH_BOX } else if odd(i as i64 + 9, 0.35) { SASH_DRAWN } else { SASH };
                    b.bay(q, u, w, art);
                    // a stone over every window
                    for k in u..u + w { b.on(q, k, q.hi, flat(m.trim)); }
                }
                if q.f == 1 { b.course(q, q.lo, shelf(m.trim)); }
            }
            Loft => {
                for (u, w) in rhythm(q.len, g.pick(Of::Rhythm, &[3, 2, 3, 4]), 1, 1) {
                    b.bay(q, u, w, LOFTY);
                }
                for u in columns(q.len, &rhythm(q.len, g.pick(Of::Rhythm, &[3, 2, 3, 4]), 1, 1)) {
                    for y in q.lo + 1..q.hi { b.on(q, u, y, if m.frame == COLUMN { half(COLUMN) } else { half(m.frame) }); }
                }
                b.course(q, q.lo, shelf(m.trim));
            }
            Prewar => {
                let v = rhythm(q.len, 2, 2, 1);
                for (i, (u, w)) in v.iter().enumerate() {
                    b.bay(q, *u, *w, if odd(i as i64, 0.10) { SASH_BOX } else if odd(i as i64 + 9, 0.3) { SASH_DRAWN } else { SASH });
                }
                // two rows near the top that somebody took trouble with
                if q.f == b.n - 3 || q.f == b.n - 4 && b.n >= 9 {
                    for (u, w) in &v {
                        for s in [*u - 1, u + w] { if (0..q.len).contains(&s) { for y in q.lo + 1..q.hi { b.on(q, s, y, flat(m.accent)); } } }
                    }
                }
                if q.f == b.n - 4 && b.n >= 8 { b.course(q, q.lo, shelf(m.trim)); }
            }
            Deco | Hall => {
                // piers from the ground to the sky, and between them nothing but windows and what is dark
                let v = rhythm(q.len, if way == Hall { 2 } else { g.pick(Of::Rhythm, &[2, 1, 2, 2]) }, 1, 1);
                for (u, w) in &v {
                    b.bay(q, *u, *w, if way == Hall { &["g", "g", "g", "a"] } else { &["g", "g", "a"] });
                    for k in *u..u + w {
                        if way == Hall && q.hi < b.sh.ys[b.n as usize] { b.wall(q, k, q.hi, m.accent); }
                        if way == Deco && foot { b.wall(q, k, q.lo + 1, m.accent); }
                    }
                }
                for u in columns(q.len, &v) {
                    for y in q.lo + 1..=q.hi { b.on(q, u, y, half(m.upper)); }
                }
            }
            Raw => {
                let v = rhythm(q.len, 3, 1, 1);
                for (i, (u, w)) in v.iter().enumerate() {
                    b.bay(q, *u, *w, if b.a.cat == Cat::Home && (i as i32 + q.f) % 2 == g.get(Of::Whim) as i32 % 2 { LOGGIA } else { HOLE });
                }
                b.course(q, q.lo, shelf(m.trim));
            }
            Grid => {
                for (i, (u, w)) in rhythm(q.len, g.pick(Of::Rhythm, &[2, 3, 2, 4]), 1, 0).into_iter().enumerate() {
                    b.bay(q, u, w, if b.a.cat == Cat::Home && odd(i as i64, 0.3) { DEEP_LOW } else { DEEP_SET });
                }
            }
            Bronze => {
                b.bay(q, 0, q.len, CURTAIN);
                for u in 0..q.len {
                    b.wall(q, u, q.lo + 1, m.accent);
                    if u % 2 == 0 || u == q.len - 1 {
                        for y in q.lo..q.hi { b.on(q, u, y, flat(m.frame)); }
                    }
                }
            }
            Glass => {
                b.bay(q, 0, q.len, if q.f % 9 == 7 { LIT } else { CURTAIN });
                b.course(q, q.lo, flat(m.trim));
                if g.get(Of::Window) >= 6 {
                    for u in (0..q.len).step_by(4) { for y in q.lo + 1..q.hi { b.on(q, u, y, flat(m.trim)); } }
                }
            }
            Mill => {
                let v = rhythm(q.len, 3, 1, 1);
                for (u, w) in &v {
                    b.bay(q, *u, *w, if q.high() > 3 { SASHES } else { SILLED });
                    for k in *u..u + w { b.on(q, k, q.hi, flat(m.trim)); }
                }
                for u in columns(q.len, &v) { for y in 1..q.hi { b.on(q, u, y, half(m.upper)); } }
            }
            _ => for (u, w) in rhythm(q.len, 2, 1, 1) { b.bay(q, u, w, SASH); },
        }
    }
    /// The lowest storeys of an apartment house are of stone, in large courses.
    fn limestone(&self, b: &mut Build, foot: i32) {
        let m = b.m;
        for f in 0..foot {
            for q in b.faces(f) {
                for u in 0..q.len {
                    for y in q.lo + 1..=q.hi {
                        if b.solid(&q, u, y) && id(b.see(&q, u, y, 0)) != m.accent { b.wall(&q, u, y, if y == 1 { m.base } else { m.wall }); }
                    }
                }
                if f == foot - 1 && !b.sh.attached[q.dir] { b.course(&q, q.hi, shelf(m.trim)); }
            }
        }
    }
    /// What the wall ends with.
    fn cornice(&self, b: &mut Build, q: &Face, way: Way) {
        let m = b.m;
        match way {
            Tenement | Stoop | Loft => {
                // pressed tin on brackets, and painted over so often that the leaves on it have gone
                b.course(q, q.hi, shelf(DENTIL_DARK));
                for u in (0..q.len).step_by(2) { b.on(q, u, q.hi - 1, corbel(STEEL_DARK)); }
                b.course(q, q.hi + 1, low(STEEL_DARK));
            }
            Prewar => { b.course(q, q.hi, corbel(m.trim)); b.course(q, q.hi + 1, low(m.trim)); }
            Hall => { b.course(q, q.hi, shelf(DENTIL)); }
            Deco => for u in (0..q.len).step_by(2) { b.put(q, u, q.hi + 2, 0, st(m.upper, shape::SLAB)); },
            _ => {}
        }
    }
    /// What a tower of bronze stands on.
    fn legs(&self, b: &mut Build) {
        let m = b.m;
        let (x0, z0, x1, z1) = b.body;
        let y1 = b.sh.ys[1];
        for (x, z) in (x0..=x1).step_by(4).flat_map(|x| [(x, z0), (x, z1)]).chain((z0..=z1).step_by(4).flat_map(|z| [(x0, z), (x1, z)])) {
            for y in 1..y1 {
                if matches!(b.k.c.get(x, y, z), KEEP | AIR) { b.k.put(x, y, z, m.frame); }
            }
        }
    }

    /// Iron landings with stairs from one to the next, this way and that, and a ladder that does not quite reach the ground.
    fn fire_stairs(&self, b: &mut Build) {
        let n = b.n;
        let Some(first) = b.faces(1).into_iter().filter(|q| q.dir == N).max_by_key(|q| q.len) else { return };
        if first.len < 9 {
            return;
        }
        let u = if b.g.get(Of::Whim) & 1 == 0 { 1 } else { first.len - 8 };
        for f in 1..n {
            let Some(q) = b.faces(f).into_iter().find(|q| (q.dir, q.x, q.z) == (N, first.x, first.z)) else { return };
            // one landing to a storey, on either side by turns; and the stairs between them go along the wall
            let left = f % 2 == 1;
            let at = if left { [u, u + 1] } else { [u + 5, u + 6] };
            for k in at {
                b.bare(&q, k, q.lo, 1);
                b.bare(&q, k, q.lo + 1, 1);
                b.off(&q, k, q.lo, 1, shelf(GRATE));
                b.off(&q, k, q.lo + 1, 1, lip(BARS));
            }
            if f + 1 < n {
                for i in 0..4 {
                    let (k, y) = (if left { u + 2 + i } else { u + 4 - i }, q.lo + 1 + i);
                    for h in 0..3 { b.bare(&q, k, y + h, 1); }
                    b.off(&q, k, y, 1, stair(STEEL_DARK, if left { E } else { W }));
                    b.off(&q, k, y + 1, 1, lip(BARS));
                }
            }
        }
        for y in 3..first.lo { b.bare(&first, u, y, 1); b.off(&first, u, y, 1, st(LADDER, S as u16)); }
    }

    /// A tank of staves on iron legs, and a lid like a hat.
    fn tank(&self, b: &mut Build) {
        let f = (0..b.sh.storeys()).rev().find(|f| b.roof_cells(*f, 1).len() >= 24);
        let Some(f) = f else { return };
        let cells = b.roof_cells(f, 1);
        let y = b.sh.ys[f as usize + 1] + 1;
        let free = |x: i32, z: i32| (0..4).all(|i| (0..4).all(|k| cells.contains(&(x + i, z + k)) && (0..8).all(|h| matches!(b.k.c.get(x + i, y + h, z + k), KEEP | AIR))));
        let Some((x, z)) = cells.iter().copied().filter(|(x, z)| free(*x, *z)).max_by_key(|(x, z)| z * 2 + x) else { return };
        for (i, k) in [(0, 0), (3, 0), (0, 3), (3, 3)] {
            for h in 0..3 { b.k.put(x + i, y + h, z + k, st(STEEL_DARK, if h == 2 { shape::WALL } else { shape::THIN })); }
        }
        let (cx, cz) = (x as f32 + 1.5, z as f32 + 1.5);
        b.k.disc(cx, cz, 2.1, y + 3, low(STEEL_DARK));
        for h in 3..6 { b.k.ring(cx, cz, 0.0, 1.9, y + h, if h == 4 { STAVES } else { GREY_WOOD }); }
        b.k.cone(cx, y + 6, cz, 2.2, 2, 1.0, ROOF_ASH, None);
    }

    /// What one knows a tower by from the other side of the river.
    fn crown(&self, b: &mut Build, way: Way) {
        let m = b.m;
        let Some(w) = b.sh.wings.iter().filter(|w| w.to >= b.n && w.x1 - w.x0 >= 6).max_by_key(|w| w.to).copied() else { return };
        let (cx, cz) = ((w.x0 + w.x1) / 2, (w.z0 + w.z1) / 2);
        let y = b.sh.ys[w.to as usize] + 1;
        match way {
            Deco => {
                // three more steps, a lantern, and a needle
                let r = ((w.x1 - w.x0).min(w.z1 - w.z0) / 2 - 2).max(2);
                let mut at = y;
                for k in 0..3 {
                    let i = (r - k).max(1);
                    for h in 0..3 {
                        for z in -i..=i {
                            for x in -i..=i {
                                let edge = x.abs() == i || z.abs() == i;
                                let corner = x.abs() == i && z.abs() == i;
                                if edge || h == 2 { b.k.put(cx + x, at + h, cz + z, if h < 2 && !corner && (x + z).rem_euclid(2) == 0 { if k == 2 { LAMP_WARM } else { m.accent } } else { m.upper }); }
                            }
                        }
                    }
                    at += 3;
                    if i == 1 { break }
                }
                let h = 8 + b.n / 3;
                for k in 0..h { b.k.put(cx, at + k, cz, st(m.trim, if k < 2 { shape::WALL } else if k < h / 2 { shape::POST } else { shape::THIN })); }
                b.k.put(cx, at + h, cz, st(NEON_RED, shape::WALL));
            }
            Glass | Bronze | Grid | Raw => {
                // behind a screen, what cools it, and a light for whatever flies
                let (ax, az) = ((w.x1 - w.x0) / 2 - 2, (w.z1 - w.z0) / 2 - 2);
                if ax >= 2 && az >= 2 {
                    for z in -az..=az {
                        for x in -ax..=ax {
                            let edge = x.abs() == ax || z.abs() == az;
                            for h in 0..4 {
                                let here = b.k.c.get(cx + x, y + h, cz + z);
                                if (edge || h == 3) && matches!(here, KEEP | AIR) { b.k.put(cx + x, y + h, cz + z, if h == 3 { CONCRETE_DARK } else if (x + z) % 4 == 0 { m.metal } else { FIN_STEEL }); }
                            }
                        }
                    }
                }
                let h = 5 + b.n / 4;
                for k in 4..4 + h { b.k.put(cx + ax.max(0) / 2, y + k, cz, st(STEEL_DARK, if k < 6 { shape::WALL } else { shape::THIN })); }
                b.k.put(cx + ax.max(0) / 2, y + 4 + h, cz, st(NEON_RED, shape::WALL));
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ where the line ends

    /// A house of boards: the long side to the street or the gable, a wing that stands forward, a porch in the corner.
    fn cottage(&self, b: &mut Build, (x0, z0, x1, z1): (i32, i32, i32, i32), n: i32) {
        let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
        let p = 0.75 + b.g.much(Of::Pitch) * 0.45;
        let right = b.g.get(Of::Whim) & 1 == 0;
        if w >= 11 && d >= 8 {
            // the wing, with its gable to the street
            let a = (w * 2 / 5).clamp(5, 8);
            let q = if right { (x1 - a + 1, z0, x1, z1 - 1) } else { (x0, z0, x0 + a - 1, z1 - 1) };
            let main = (x0, z0 + 2, x1, z1);
            b.wing(main, 0, n);
            b.wing(q, 0, n);
            b.top(Form::Gable(p), main, n, true, 1.0);
            b.top(Form::Gable(p * (d - 2) as f32 / a as f32 * 0.9).min_pitch(1.1), q, n, false, 1.0);
        } else {
            b.wing((x0, z0, x1, z1), 0, n);
            b.top(if b.g.get(Of::Crown) > 11 { Form::Hip(p) } else { Form::Gable(p) }, (x0, z0, x1, z1), n, w > d, 1.0);
        }
    }
    fn boards(&self, b: &mut Build) {
        let m = b.m;
        let n = b.n;
        for f in 0..n {
            for q in b.faces(f) {
                // corner boards, painted
                for u in [0, q.len - 1] { for y in q.lo + 1..=q.hi { b.wall(&q, u, y, m.frame); } }
                if f == 0 && q.front {
                    let v = rhythm(q.len, 2, 2, 1);
                    b.way_in(&q, &v, &Fronts { shop: SHOP_PLAIN, house: SASH, shut: SHUT });
                    continue;
                }
                for (u, w) in rhythm(q.len, 2, 2, 1) {
                    b.bay(&q, u, w, SASH);
                    b.shutters(&q, u, w, q.lo + 2, q.lo + 3, m.shutter);
                    for k in u..u + w { b.on(&q, k, q.hi, flat(m.trim)); }
                }
                if f == 1 { b.course(&q, q.lo, flat(m.trim)); }
            }
        }
        // the porch: a deck two deep along the front, four posts, a roof of its own
        let Some(q) = b.faces(0).into_iter().find(|q| q.front) else { return };
        if q.len < 5 {
            return;
        }
        let (door, lo) = (b.sh.doors.first().copied(), q.lo);
        let y = lo + 4;
        for u in 0..q.len {
            for o in 1..=2 {
                let (x, z) = q.at(u, o);
                if !b.outside(x, lo, z) || b.sh.mask(0, x, z) { continue }
                for k in 0..=lo { b.put(&q, u, k, o, if k == lo { GREY_WOOD } else { m.base }); }
                for k in 1..4 { b.bare(&q, u, lo + k, o); }
                b.off(&q, u, y, o, if o == 2 { slope(m.roof) } else { shelf(m.roof) });
                let here = door.is_some_and(|d| q.at(u, 0) == (d.0, d.1));
                if o == 2 {
                    if u == 0 || u == q.len - 1 || u % 4 == 0 && !here { for k in 1..4 { b.off(&q, u, lo + k, o, st(m.frame, shape::POST)); } } else if !here { b.off(&q, u, lo + 1, o, lip(m.rail)); }
                }
                if here && o == 2 {
                    // and down to the path
                    for s in 1..=lo { b.off(&q, u, lo + 1 - s, o + s, slope(m.base)); }
                }
            }
        }
        if let Some(d) = door {
            let u = (0..q.len).find(|u| q.at(*u, 0) == (d.0, d.1)).unwrap_or(q.mid());
            let (x, z) = q.at(if u + 2 < q.len { u + 2 } else { u - 2 }, 1);
            b.k.prop(p::ROCKER, x as f32 + 0.5, lo as f32 + 1.0, z as f32 + 0.5, 0.0);
        }
    }
    fn stack(&self, b: &mut Build) {
        let m = b.m;
        let (x0, z0, x1, z1) = b.body;
        let x = if b.g.get(Of::Whim) & 2 == 0 { x0 } else { x1 };
        let z = (z0 + z1) / 2 + 1;
        let Some(top) = (x0..=x1).filter_map(|x| b.eaves(x, z)).max_by(f32::total_cmp) else { return };
        let to = top.ceil() as i32 + 1;
        for y in 1..=to {
            let s = b.k.c.get(x, y, z);
            if y > b.sh.ys[b.n as usize] || s != KEEP && full_opaque(s) { b.k.put(x, y, z, m.chimney); }
        }
        b.k.put(x, to + 1, z, st(m.trim, shape::SLAB));
        b.k.smoke(x, to + 2, z);
    }
}
impl Form {
    /// No flatter than that.
    fn min_pitch(self, p: f32) -> Form {
        match self { Form::Gable(q) => Form::Gable(q.clamp(0.7, p)), f => f }
    }
}
const STAVES: Id = SPRUCE;

/// A shop: a door as wide as a door between two windows as wide as there is room for, and the door seldom in the middle of a narrow one.
fn storefront(len: i32, bay: i32, whim: usize) -> Vec<(i32, i32)> {
    if len < 9 {
        // one window, one door
        let w = (len - 4).max(1);
        return if whim % 2 == 0 { vec![(1, w), (w + 2, 1)] } else { vec![(1, 1), (3, w)] };
    }
    let door = len - 4 - bay * 2;
    vec![(1, bay), (bay + 2, door.max(1)), (bay + 3 + door.max(1), bay)]
}
/// The piers between some openings, and at either end.
fn columns(len: i32, v: &[(i32, i32)]) -> Vec<i32> {
    (0..len).filter(|u| !v.iter().any(|(a, w)| (*a..a + w).contains(u))).collect()
}
