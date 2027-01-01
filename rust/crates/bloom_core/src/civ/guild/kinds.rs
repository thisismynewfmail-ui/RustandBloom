//! What a stranger can tell from across the street.
//!
//! A watch house has a lookout, a cage and bars; a bakery has loaves on the sill; a school has a bell. What each kind of place
//! has is said here once, and every people makes it in its own way: the lookout is a yagura in the one town and a steel crow's
//! nest in the next, because the walls of it, the roof of it and the letters it is drawn with are theirs (`tongue`).

use super::gene::Of;
use super::roof::{Form, Spot};
use super::wall::*;
use super::{tongue_of, Build};
use crate::civ::arch::*;
use crate::civ::canvas::{MarkKind, KEEP};
use crate::civ::face::badge;
use crate::civ::mover::Motion;
use crate::civ::own::kit::{bell, v};
use crate::civ::shell::Wing;
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::props::{self, p};

/// What stands on top of a tower.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Crow {
    /// open on all sides, a lamp that looks about, a bell to ring
    Lookout,
    /// a dial on each side
    Clock,
    /// nothing but bells
    Belfry,
    /// where wet hoses are hung to dry
    Hoses,
    /// glass all round and a light in it
    Lantern,
    Plain,
}

/// Towers: what sort of a place has one, how wide, how many storeys over the roof, and what is on top.
const TOWERS: &[(u16, i32, i32, Crow)] = &[
    (WATCH_HOUSE, 5, 2, Crow::Lookout), (FIRE_STATION, 5, 2, Crow::Hoses), (TOWN_HALL, 6, 3, Crow::Clock), (GUILDHALL, 5, 2, Crow::Clock), (SCHOOL, 4, 1, Crow::Belfry), (CHAPEL, 5, 3, Crow::Belfry),
    (ACADEMY, 6, 2, Crow::Clock), (BARRACKS, 5, 1, Crow::Lookout), (HOTEL, 6, 1, Crow::Lantern), (DEPARTMENT, 6, 1, Crow::Lantern), (POST_OFFICE, 4, 1, Crow::Clock), (MUSIC_HALL, 5, 1, Crow::Lantern),
    (COURTHOUSE, 7, 1, Crow::Lantern), (LIBRARY, 7, 1, Crow::Lantern), (INN, 5, 1, Crow::Plain), (OBSERVATORY, 7, 1, Crow::Plain), (GRANARY, 5, 1, Crow::Plain), (MONASTERY, 6, 2, Crow::Belfry),
];
/// What lies on the board before the window, by what rooms would ask for it as.
const WARES: &[(u16, &[&str])] = &[
    (BAKERY, &["bread", "cakes"]), (BUTCHER, &["meat", "larder"]), (GROCER, &["fruit", "larder", "bread"]), (GENERAL, &["supplies", "keep", "lamp"]), (TAILOR, &["tailor", "keep"]), (COBBLER, &["shoes", "craft"]),
    (JEWELLER, &["topclock", "curiotop"]), (BOOKSHOP, &["read"]), (FLORIST, &["bloom"]), (BARBER, &["dressing", "mirror"]), (PHARMACY, &["cure", "lab"]), (TOYSHOP, &["toy", "plaything"]), (FURNITURE, &["lamp", "curiotop"]),
    (TOOLSHOP, &["tool", "craft"]), (ARMS, &["arms", "keep"]), (PAWN, &["curiotop", "tune", "topclock"]), (MART, &["canned", "drink"]), (ELECTRONICS, &["gadget"]), (CAFE, &["cakes", "sweet"]), (RESTAURANT, &["dish"]),
    (FISHERY, &["fish"]), (POTTERY, &["curiotop", "bloom"]), (DAIRY, &["larder"]), (SOAPWORKS, &["lamp"]), (GLASSWORKS, &["lab", "curiotop"]), (TAVERN, &["strong"]), (NOODLES, &["dish"]), (TEAHOUSE, &["sweet", "drink"]),
    (WEAVER, &["bale", "tailor"]), (WINERY, &["strong"]), (BREWERY, &["strong"]),
];

/// Glass, with a rib of iron in every fourth course.
fn ribbed(m: Id, x: i32, _: i32, z: i32, s: &Spot) -> Id {
    if (x + z * 7).rem_euclid(4) == 0 && s.ridge > 0.6 { IRON } else { m }
}

impl Build<'_> {
    /// What kind of a tower there is, if there is to be one.
    fn tower_of(&self) -> Option<(i32, i32, Crow)> {
        let (_, size, up, top) = TOWERS.iter().find(|t| t.0 == self.kin)?;
        let (x0, _, x1, z1) = self.body;
        let size = (*size).min((x1 - x0 + 1) / 2).min(z1 - self.body.1 + 1);
        // (an inn has one if it is proud, and a small place is glad of its four walls)
        let wants = !matches!(self.kin, INN | POST_OFFICE | MUSIC_HALL | HOTEL | GRANARY) || self.g.get(Of::Show) > 7;
        (size >= 3 && wants).then_some((size, *up, *top))
    }
    /// What the trade itself adds to the heap: before there are any walls.
    pub fn trade_masses(&mut self) {
        let Some((size, up, top)) = self.tower_of() else { return };
        let n = self.sh.storeys();
        let front = self.sh.wings.iter().map(|w| w.z0).min().unwrap_or(self.body.1);
        let (x0, _, x1, _) = self.body;
        // at the corner that looks on two streets, if it has one; what is solemn has it in the middle
        let east = if self.streets[E] != self.streets[W] { self.streets[E] } else { self.g.get(Of::Whim) & 1 == 1 };
        let mid = matches!(self.kin, COURTHOUSE | LIBRARY | TOWN_HALL | DEPARTMENT | ACADEMY) && x1 - x0 + 1 >= size + 6 && !self.streets[E] && !self.streets[W];
        let a = if mid { (x0 + x1 + 1 - size) / 2 } else if east { x1 - size + 1 } else { x0 };
        let z = if matches!(self.kin, LIBRARY | COURTHOUSE) { front + 3 } else { front };
        let q = (a, z, a + size - 1, z + size - 1);
        let step = 4;
        for _ in 0..up {
            let y = *self.sh.ys.last().expect("a floor");
            self.sh.ys.push(y + if top == Crow::Clock { 5 } else { step });
        }
        self.sh.wings.push(Wing { from: 0, ..Wing::new(q.0, q.1, q.2, q.3, n + up, Roof::None) });
        tongue_of(self.k.o.culture).cap(self, q, n + up);
        self.crow = Some((q, n + up - 1, top));
    }

    /// A house of glass: a foot of brick, ribs of iron, and a vault.
    pub fn glass_house(&mut self) {
        let old = !matches!(self.k.o.culture, METRO | KURO);
        let m = &mut self.m;
        (m.wall, m.upper, m.roof, m.gable, m.ridge, m.verge) = (GLASS, GLASS, GLASS, GLASS, if old { IRON } else { STEEL_DARK }, if old { IRON } else { STEEL_DARK });
        (m.cornice, m.frame, m.bond) = (m.ridge, m.ridge, ribbed);
        self.levels(1, 0, 4, 3);
        let q = self.body;
        self.wing(q, 0, 1);
        let along = q.2 - q.0 > q.3 - q.1;
        self.top(Form::Barrel(1.0), q, 1, along, 0.0);
    }
    pub fn glass_walls(&mut self) {
        let m = self.m;
        for q in self.faces(0) {
            for u in 0..q.len {
                self.wall(&q, u, q.lo + 1, m.base);
                if u % 3 == 0 || u == q.len - 1 {
                    for y in q.lo + 2..q.hi { self.wall(&q, u, y, m.frame); }
                }
            }
            if q.front {
                let d = q.mid();
                for y in q.lo + 1..q.hi { for u in d - 1..=d + 1 { self.wall(&q, u, y, if u == d && y < q.lo + 4 { pane(GLASS) } else { m.frame }); } }
                self.door(&q, d, m.door);
            }
        }
    }

    /// What is on top of a tower, once its walls are drawn.
    pub fn trade_tower(&mut self) {
        let Some((q, f, top)) = self.crow else { return };
        let m = self.m;
        let (lo, hi) = (self.sh.ys[f as usize], self.sh.ys[f as usize + 1]);
        let (cx, cz) = ((q.0 + q.2 + 1) as f32 * 0.5, (q.1 + q.3 + 1) as f32 * 0.5);
        let faces: Vec<Face> = self.faces(f).into_iter().filter(|w| { let (x, z) = w.at(0, 0); (q.0..=q.2).contains(&x) && (q.1..=q.3).contains(&z) }).collect();
        match top {
            Crow::Lookout | Crow::Belfry => {
                // corner posts, a parapet, and the wind
                for w in &faces {
                    for u in 1..w.len - 1 {
                        for y in lo + 1..hi {
                            self.wall(w, u, y, if y == lo + 1 { st(m.rail, shape::PANE) } else { AIR });
                        }
                    }
                }
                if top == Crow::Belfry {
                    let r = ((q.2 - q.0) / 2 - 1).clamp(1, 2);
                    let at = v(cx, hi as f32 - 0.5, cz);
                    self.moves(at, Motion::Swing { axis: 0, far: 0.30, every: 3.4, late: 0.0 }, bell(r, BRASS, Some(IRON)), true);
                } else {
                    // a lamp on a yoke that goes from one end of the street to the other, all night
                    let b = vec![([0, 0, 0], st(STEEL_DARK, shape::CUBE)), ([0, 0, -1], st(LAMP_STREET, shape::PANEL + S as u16)), ([0, 1, 0], st(IRON, shape::SLAB))];
                    self.moves(v(cx, lo as f32 + 2.5, cz), Motion::Swing { axis: 1, far: 1.2, every: 19.0, late: 0.0 }, b, false);
                    let (x, z) = ((q.0 + q.2) / 2, (q.1 + q.3) / 2);
                    self.k.c.soft(x, lo + 1, z, st(IRON, shape::POST));
                }
            }
            Crow::Clock => {
                for w in faces.iter().filter(|w| w.len >= 4) {
                    let y = lo + 1;
                    for u in 0..w.len {
                        for k in -1..4 {
                            self.bare(w, u, y + k, 1);
                            if u > 0 && u < w.len - 1 && (0..3).contains(&k) {
                                self.wall(w, u, y + k, m.accent);
                            }
                        }
                    }
                    // (the middle of the wall, an inch before it)
                    let (a, b, o) = (w.at(0, 0), w.at(w.len - 1, 0), DIR[w.dir]);
                    let (x, z) = ((a.0 + b.0 + 1) as f32 * 0.5 + o.0 as f32 * 0.58, (a.1 + b.1 + 1) as f32 * 0.5 + o.1 as f32 * 0.58);
                    self.k.prop(p::TOWER_CLOCK, x, y as f32, z, w.dir as f32);
                }
            }
            Crow::Hoses => {
                for w in &faces {
                    for u in 1..w.len - 1 {
                        for y in lo + 1..hi {
                            self.wall(w, u, y, if u % 2 == 1 { st(m.trim, shape::PANE) } else { AIR });
                        }
                    }
                }
                // long grey tongues of canvas, and the wind in them
                for (i, x) in (q.0 + 1..q.2).enumerate() {
                    let b = (0..6).map(|k| ([0, -k, 0], st(SAILCLOTH, shape::THIN))).collect();
                    self.moves(v(x as f32 + 0.5, hi as f32 - 0.5, cz), Motion::Swing { axis: 2, far: 0.06, every: 4.0 + i as f32 * 0.7, late: i as f32 * 0.3 }, b, false);
                }
            }
            Crow::Lantern => {
                for w in &faces {
                    for u in 1..w.len - 1 {
                        for y in lo + 1..hi {
                            self.wall(w, u, y, pane(GLASS_AMBER));
                        }
                    }
                }
                let (x, z) = ((q.0 + q.2) / 2, (q.1 + q.3) / 2);
                self.k.c.soft(x, hi - 1, z, LAMP_WARM);
            }
            Crow::Plain => {}
        }
    }

    /// What is before the house for everybody to see: the wares, the picture of the trade, and what gives it away.
    pub fn trade_front(&mut self) {
        let tags = WARES.iter().find(|w| w.0 == self.kin).map_or(&[][..], |w| w.1);
        if !tags.is_empty() {
            let (c, t) = (self.k.o.culture, self.tier());
            let goods: Vec<u16> = (0..props::COUNT_P as u16)
                .filter(|k| { let d = &props::DEFS[*k as usize]; d.tags.iter().any(|q| tags.contains(q)) && d.who >> c & 1 == 1 && (d.tier.0..=d.tier.1).contains(&t) && d.size[0].max(d.size[2]) <= 30.0 && d.size[1] <= 30.0 })
                .collect();
            if !goods.is_empty() {
                for (x, y, z, dir) in std::mem::take(&mut self.shelves) {
                    if self.k.r.chance(0.8) && matches!(self.k.c.get(x, y, z), KEEP | AIR) {
                        let k = goods[self.k.r.below(goods.len())];
                        self.k.prop(k, x as f32 + 0.5, y as f32, z as f32 + 0.5, dir as f32);
                    }
                }
            }
        }
        // the door, and where there is wall beside it
        let Some(q) = self.faces(0).into_iter().find(|q| q.front) else { return };
        let door = self.sh.doors.iter().find(|d| d.2 == q.dir).map(|d| (d.0, d.1));
        let du = door.map_or(q.mid(), |(x, z)| (0..q.len).find(|u| q.at(*u, 0) == (x, z)).unwrap_or(q.mid()));
        if signed(self.k.o.arch) && !self.k.c.marks.iter().any(|m| m.kind == MarkKind::Sign) {
            let (x, z) = q.at(du, 1);
            self.k.sign(x, q.hi, z, q.dir);
        }
        match self.kin {
            BARBER => { let (x, z) = q.at((du + 1).min(q.len - 1), 1); self.k.prop(p::BARBER_POLE, x as f32 + 0.5, q.lo as f32 + 2.4, z as f32 + 0.75, q.dir as f32); }
            CLINIC | HOSPITAL | PHARMACY => { let y = q.hi + 1; let (x, z) = q.at(du, 1); self.k.prop(p::CLINIC_SIGN, x as f32 + 0.5, y as f32 + 0.4, z as f32 + 0.85, q.dir as f32); }
            WATCH_HOUSE | PRISON => {
                // blue light to both sides of the door; and where there is still a law about it, a cage on a chain
                for s in [-2, 2] {
                    if (0..q.len).contains(&(du + s)) {
                        self.off(&q, du + s, q.lo + 3, 1, st(POLICE_LAMP, shape::POST));
                    }
                }
                let u = if du < q.len / 2 { q.len - 2 } else { 1 };
                let y = q.hi + 1;
                let old = matches!(self.k.o.culture, GRAU | HEARTH | OSSU);
                if old && self.off(&q, u, y + 1, 1, st(IRON, shape::BEAM_Z)) {
                    let b = vec![([0, 0, 0], CHAIN), ([0, -1, 0], st(BARS, shape::CUBE)), ([0, -2, 0], st(BARS, shape::CUBE))];
                    let at = self.point(&q, u, y, 1);
                    let (axis, _) = self.axes(&q);
                    self.moves(at, Motion::Swing { axis, far: 0.10, every: 5.3, late: 0.2 }, b, false);
                }
            }
            _ => {}
        }
        // (a small place has a board on a bracket; a great one has room for the picture itself)
        if badge::shown(self.kin) && self.a.cat != Cat::Home {
            let u = if du + 1 < q.len { du + 1 } else { du - 1 };
            let (x, z) = q.at(u, 1);
            let (fx, fz) = DIR[q.dir];
            self.k.prop(p::HANG_SIGN, x as f32 + 0.5 - fx as f32 * 0.1, q.hi as f32 - 0.9, z as f32 + 0.5 - fz as f32 * 0.1, (q.dir + 1) as f32);
        }
    }

    /// And what stands about on the plot.
    pub fn trade_yard(&mut self) {
        let feats: Vec<&str> = self.a.feat.split(',').collect();
        let has = |f: &str| feats.contains(&f);
        let front = self.body.1;
        let door = self.sh.doors.first().copied();
        // along the front, on the flags, where nobody has to go round it
        let mut free: Vec<(i32, i32)> = (self.body.0..=self.body.2).map(|x| (x, front - 1)).filter(|(x, z)| *z >= 0 && door.is_none_or(|d| (d.0 - x).abs() > 1) && self.clear(*x, 1, *z)).collect();
        let mut put = |b: &mut Self, k: u16, dir: f32| {
            if free.is_empty() { return }
            let i = b.k.r.below(free.len());
            let (x, z) = free.swap_remove(i);
            b.k.prop(k, x as f32 + 0.5, 1.0, z as f32 + 0.5, dir);
        };
        for (f, k, n) in [("barrels", p::BARREL, 2), ("crates", p::CRATE_S, 2), ("baskets", p::BASKET, 2), ("sacks", p::SACK, 2), ("churns", p::CHURN, 2), ("flowers", p::VASE, 2), ("planters", p::POT_PLANT, 2), ("stools", p::STOOL, 2), ("bins", p::TRASH, 1), ("logs", p::LOG_PILE, 1), ("mailbox", p::MAILBOX, 1)] {
            if has(f) {
                for _ in 0..n {
                    let turn = self.k.r.int(0, 3) as f32;
                    put(self, k, turn);
                }
            }
        }
    }
    /// Is there nothing there, for the height of a person?
    pub fn clear(&self, x: i32, y: i32, z: i32) -> bool {
        self.k.c.inside(x, y, z) && (y..y + 2).all(|k| matches!(self.k.c.get(x, k, z), KEEP | AIR)) && !self.k.c.props.iter().any(|q| (q.pos[0] - x as f32 - 0.5).abs() < 0.9 && (q.pos[2] - z as f32 - 0.5).abs() < 0.9 && (q.pos[1] - y as f32).abs() < 1.6)
    }
}
