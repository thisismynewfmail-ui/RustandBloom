//! How houses are built now.
//!
//! A house here comes of four things. What it is for says what has to be in it, and what a stranger has to be able to see from
//! across the street: cells and a lookout, an oven that bulges out of the back wall (`kinds`). Who builds it says how: every
//! people has a language of its own, with its own way to make a wall, a window, a corner, a roof, and a machine that keeps the
//! house going (`tongue`, `works`). What it comes from says which of a thousand ways (`gene`): a house is the child of its street. And
//! the plot and the neighbours say how large, and where it touches whom.
//!
//! The rest is done by everybody in the same way. Walls are drawn as seen from the street, with a row of cells before them for
//! whatever stands out (`wall`), a bay at a time, from little pictures (`art`); roofs are heights over a plot (`roof`); rooms are laid out and furnished by whoever always did
//! that (`civ::rooms`), from the same recipes. And in some of them something else has grown in (`graft`).
//!
//! Houses from before this are drawn as they were (`Order::form` nought), or nobody would find their own door again.

pub mod art;
pub mod deck;
pub mod engine;
pub mod gene;
mod graft;
pub mod grand;
pub mod kinds;
pub mod marks;
pub mod program;
pub mod roof;
pub mod skin;
pub mod tongue;
pub mod wall;
pub mod works;

use super::arch::*;
use super::canvas::*;
use super::own::Work;
use super::plan::{bulk_of, Order, Plan};
use super::rooms;
use super::shell::{Front, Shell, Wing};
use super::style::*;
use crate::rng::{hash, Rng};
use crate::world::block::*;
use gene::{Gene, Of};
use roof::{Form, Gable, Spot, Top};
use tongue::Tongue;

/// What a house is made of.
#[derive(Clone, Copy)]
pub struct Mats {
    /// its foot, its walls on the street and over it, and something to set against them
    pub base: Id,
    pub wall: Id,
    pub upper: Id,
    pub accent: Id,
    /// what holds it up: timber, piers, steel
    pub frame: Id,
    pub trim: Id,
    pub cornice: Id,
    pub sill: Id,
    pub roof: Id,
    pub ridge: Id,
    pub verge: Id,
    pub gable: Id,
    /// how the courses of the roof are laid
    pub bond: fn(Id, i32, i32, i32, &Spot) -> Id,
    pub glass: Id,
    pub shop: Id,
    pub shutter: Id,
    pub door: Id,
    pub awning: Id,
    /// every other stripe of it
    pub stripe: Id,
    pub rail: Id,
    pub metal: Id,
    pub pipe: Id,
    pub lamp: State,
    pub chimney: Id,
    /// what is underfoot before the door
    pub pave: Id,
}
impl Mats {
    /// As good as anything to begin with.
    pub fn from(s: &Style) -> Mats {
        Mats {
            base: s.base, wall: s.wall, upper: s.upper, accent: s.trim, frame: s.frame, trim: s.trim, cornice: s.trim, sill: s.trim, roof: s.roof, ridge: s.roof, verge: s.trim, gable: s.gable, bond: plain,
            glass: s.glass, shop: GLASS_SHOP, shutter: s.shutter, door: s.door, awning: s.awning, stripe: SAILCLOTH, rail: BARS, metal: IRON, pipe: PIPES, lamp: s.lamp, chimney: BROWN_BRICK, pave: s.path,
        }
    }
}
/// All of one sort.
pub fn plain(m: Id, _: i32, _: i32, _: i32, _: &Spot) -> Id {
    m
}

/// A house while it is being drawn.
pub struct Build<'a> {
    /// the sheet, with the tools for drawing by hand
    pub k: Work<'a>,
    pub a: &'static Arch,
    /// what it is for, whatever it is called
    pub kin: u16,
    pub g: Gene,
    pub m: Mats,
    pub sh: Shell,
    pub tops: Vec<Top>,
    pub gables: Vec<Gable>,
    /// what the walls may stand on: x0 z0 x1 z1
    pub body: (i32, i32, i32, i32),
    /// sides with a street before them: N E S W
    pub streets: [bool; 4],
    /// there is a door to the street already
    pub entered: bool,
    /// boards before windows that something could lie on: where, and which way they look
    pub shelves: Vec<(i32, i32, i32, usize)>,
    /// there is a way out on the roof
    pub hut: bool,
    /// what somebody has settled already: which way, and how many storeys
    pub wish: Option<(u8, i32)>,
    /// which of its ways of building a people has settled on for this house, and how many storeys it is to have (`Tongue::mats`)
    pub way: u8,
    pub n: i32,
    /// the topmost room of its tower, and what that is for
    pub crow: Option<((i32, i32, i32, i32), i32, kinds::Crow)>,
}

/// The tongue of whoever builds.
pub fn tongue_of(people: u8) -> &'static dyn Tongue {
    tongue::ALL[(people as usize).min(tongue::ALL.len() - 1)]
}

/// The gene of an order, its first number put right.
pub fn gene_of(o: &Order) -> Gene {
    Gene(o.form | 1)
}

/// What a wall looks like to somebody who is too far away to tell one stone from the next: all that one sees of it, over the shops and under the eaves, mixed together. (A tower is hung with
/// blue, and two thirds of it are windows with nobody behind them yet.)
fn from_afar(c: &Canvas, b: &super::plan::Bulk) -> Option<crate::color::Rgb> {
    let ([x0, _, z0], [x1, top, z1]) = (b.lo, b.hi.map(|v| v - 1));
    let low = b.lo[1].max(1) + if top > 7 { 4 } else { 0 };
    let (mut sum, mut n) = ([0.0f32; 3], 0.0f32);
    for y in (low..top).step_by(((top - low) / 22).max(1) as usize) {
        for side in 0..4 {
            let (from, to) = if side < 2 { (x0, x1) } else { (z0, z1) };
            for u in (from..=to).step_by(((to - from) / 26).max(1) as usize) {
                let seen = (-1..3).find_map(|d| { let (x, z) = match side { 0 => (u, z0 + d), 1 => (u, z1 - d), 2 => (x0 + d, u), _ => (x1 - d, u) }; let s = c.get(x, y, z); (s != KEEP && s != AIR && !matches!(fast()[id(s) as usize].kind, Kind::Plant)).then_some(s) });
                let Some(s) = seen else { continue };
                let q = &fast()[id(s) as usize];
                let m = crate::world::tex::mean(q.layers[1]);
                // (behind glass it is dark by day)
                let k = if matches!(q.kind, Kind::Glass) { 0.55 } else { 1.0 };
                for (a, v) in sum.iter_mut().zip([m.0, m.1, m.2]) { *a += v as f32 * k; }
                n += 1.0;
            }
        }
    }
    (n > 12.0).then(|| { let v = sum.map(|a| (a / n).clamp(0.0, 255.0) as u8); crate::color::Rgb(v[0], v[1], v[2]) })
}

/// Is this one of those that are drawn here?
pub fn draws(o: &Order) -> bool {
    let a = &ARCHES[o.arch as usize];
    o.form > 0 && (o.culture as usize) < tongue::ALL.len() && a.own.is_none() && a.mass[0] != Mass::Special
}

/// Space round the walls that the house itself wants: N E S W.
fn margins(o: &Order) -> [i32; 4] {
    let m = tongue_of(o.culture).room(o);
    let y = ARCHES[o.arch as usize].yard;
    // (what stands wall to wall has no side yard, and hardly any front)
    let free = !o.attached[1] && !o.attached[3];
    let yard = if free { [y.0.min(3), y.1.min(2), y.2, y.1.min(2)] } else { [y.0.min(1), 0, y.2.min(2), 0] };
    [m[0] + yard[0], if o.attached[1] { 0 } else { m[1] + yard[1] }, if o.attached[2] { 0 } else { m[2] + yard[2] }, if o.attached[3] { 0 } else { m[3] + yard[3] }]
}

fn pick(r: &mut Rng, (a, b): (i32, i32), tier: u8) -> i32 {
    let t = (r.f32() * 0.6 + tier as f32 / 4.0 * 0.4).clamp(0.0, 1.0);
    a + ((b - a) as f32 * t).round() as i32
}

/// How much ground an order takes: what it was given, or what it would like.
pub fn footprint(o: &Order) -> (i32, i32) {
    let (gw, gd) = program::ground(o.arch);
    let mut r = Rng::new(hash(o.seed, &[0xF007, o.arch as i64]));
    let m = margins(o);
    let (w, d) = (pick(&mut r, gw, o.tier) + m[1] + m[3], pick(&mut r, gd, o.tier) + m[0] + m[2]);
    (if o.w > 0 { o.w } else { w }, if o.d > 0 { o.d } else { d })
}

/// What is different about a house that is like no other in its street.
#[derive(Default, Clone, Copy)]
pub struct Twist<'t> {
    /// what the walls may stand on, if not the whole plot: x0 z0 x1 z1
    pub body: Option<(i32, i32, i32, i32)>,
    /// which of its ways of building, as the people itself numbers them, and how many storeys
    pub way: Option<(u8, i32)>,
    /// how it is heaped up, in place of how it would be
    pub masses: Option<&'t dyn Fn(&mut Build)>,
    /// what is drawn when walls and roofs are there and nobody has moved in yet
    pub more: Option<&'t dyn Fn(&mut Build)>,
    /// how much sky there has to be over the last floor, if that is a great deal
    pub over: i32,
    /// no tower, no wares, nothing that such a place would have otherwise
    pub plain: bool,
}

/// As it was on the day it was finished.
pub fn raise(o: &Order) -> Plan {
    raise_as(o, footprint(o), &Twist::default())
}
/// The same, with something different about it, on so much ground.
pub fn raise_as(o: &Order, (lw, ld): (i32, i32), tw: &Twist) -> Plan {
    let a = &ARCHES[o.arch as usize];
    let mut r = Rng::new(hash(o.seed, &[0x6171D, o.arch as i64, o.culture as i64]));
    let t = tongue_of(o.culture);
    let m = margins(o);
    let st = style_as(o.culture, o.tier, o.look, r.next_u64());
    let mut dice = r.fork("by hand");
    let k = Work::new(o, &st, lw, ld, &mut dice);
    // as deep as such a house is, and the rest of the plot behind it
    let deep = (ld - m[0] - m[2]).min(program::ground(o.arch).1 .1.max(8) + 2).max(5);
    let body = tw.body.unwrap_or((m[3], m[0], lw - 1 - m[1], m[0] + deep - 1));
    let mut b = Build {
        k, a, kin: kin(o.arch), g: gene_of(o), m: Mats::from(&st), sh: Shell::new(st, vec![], vec![0], a.front), tops: vec![], gables: vec![], body, entered: false, shelves: vec![], hut: false, wish: tw.way, way: 0, n: 0, crow: None,
        streets: [true, o.face & 1 == 1, o.face & 2 == 2, o.face & 4 == 4],
    };
    b.sh.arch = o.arch;
    b.sh.attached = o.attached;
    t.mats(&mut b);
    marks::cloth::dress(&mut b);
    b.sh.lined = o.tier > 0;
    b.sh.sealed = matches!(b.kin, PRISON | CLUB | WAREHOUSE | BARN | FOUNDRY | GENERATOR | GRANARY | SMOKEHOUSE);
    b.sh.mend = Some(b.m.wall);
    let glass = b.kin == GREENHOUSE && tw.masses.is_none();
    if glass {
        b.glass_house();
    } else {
        match tw.masses { Some(f) => f(&mut b), None => t.masses(&mut b) }
        if !tw.plain { b.trade_masses(); }
        if !b.sh.grand { b.stairhead(); }
    }
    let top = *b.sh.ys.last().expect("a floor at least");
    let span = ((body.2 - body.0).max(body.3 - body.1) + 1).min(44);
    b.k.sheet(top + (span * 3 / 2 + 20).max(tw.over), 4);
    b.walls();
    if glass {
        b.glass_walls();
    } else {
        t.skin(&mut b);
    }
    b.trade_tower();
    b.roof_doors();
    b.roofing();
    if !glass {
        t.tops(&mut b);
    }
    if !tw.plain { b.trade_front(); }
    if !glass {
        t.heart(&mut b);
    }
    if let Some(f) = tw.more { f(&mut b); }
    b.finish()
}

impl Build<'_> {
    pub fn o(&self) -> &Order {
        &self.k.o
    }
    pub fn tier(&self) -> u8 {
        self.k.o.tier
    }
    /// How many storeys such a house has here.
    pub fn floors(&mut self) -> i32 {
        let a = program::storeys(self.k.o.arch);
        if self.k.o.high > 0 {
            return (self.k.o.high as i32).clamp(1, a.1.max(3) + 2);
        }
        let t = (self.g.much(Of::Tall) * 0.5 + self.k.r.f32() * 0.25 + self.tier() as f32 / 4.0 * 0.25).clamp(0.0, 1.0);
        a.0 + ((a.1 - a.0) as f32 * t).round() as i32
    }
    /// The heights of its floors: the first so high over the street, the ground storey so high inside, and the rest.
    pub fn levels(&mut self, n: i32, raise: i32, ground: i32, rest: i32) {
        let mut ys = vec![raise, raise + ground + 1];
        for f in 1..n {
            ys.push(ys[f as usize] + rest + 1);
        }
        self.sh.ys = ys;
    }
    pub fn wing(&mut self, q: (i32, i32, i32, i32), from: i32, to: i32) -> &mut Wing {
        self.sh.wings.push(Wing { from, ..Wing::new(q.0, q.1, q.2, q.3, to, Roof::None) });
        self.sh.wings.last_mut().expect("just put there")
    }
    /// A roof over some of it. Its eaves do not hang over a neighbour.
    pub fn top(&mut self, form: Form, q: (i32, i32, i32, i32), floor: i32, along_x: bool, eave: f32) -> &mut Top {
        let base = self.sh.ys[floor as usize] + 1;
        let mut t = Top::over(form, q, base, along_x, eave);
        let at = [q.1 <= self.body.1, q.2 >= self.body.2, q.3 >= self.body.3, q.0 <= self.body.0];
        for i in 0..4 {
            if self.sh.attached[i] && at[i] {
                t.over[i] = 0.0;
            }
        }
        // (nor over the edge of the plot)
        let free = [q.1, self.k.w - 1 - q.2, self.k.d - 1 - q.3, q.0];
        for i in 0..4 {
            t.over[i] = t.over[i].min(free[i] as f32);
        }
        if let Some(w) = self.sh.wings.iter_mut().rev().find(|w| (w.x0, w.z0, w.x1, w.z1) == q) {
            w.roof = form.plain();
        }
        self.tops.push(t);
        self.tops.last_mut().expect("just put there")
    }

    /// Floors, and plain walls from one to the next.
    fn walls(&mut self) {
        let sh = &self.sh;
        let (m, n) = (self.m, sh.storeys());
        let c = &mut self.k.c;
        for f in 0..=n {
            let y = sh.ys[f as usize];
            for z in 0..c.d {
                for x in 0..c.w {
                    let here = f < n && sh.mask(f, x, z);
                    let under = f > 0 && sh.mask(f - 1, x, z);
                    if !here && !under {
                        continue;
                    }
                    if f == 0 {
                        for k in -c.below..y {
                            c.put(x, k, z, m.base);
                        }
                    }
                    let edge = (here && sh.boundary(f, x, z)) || (under && sh.boundary(f - 1, x, z));
                    // (a hall goes up through all of them)
                    let hollow = f > 0 && here && sh.hollow(f, x, z);
                    c.put(x, y, z, if hollow { AIR } else if f == 0 { if edge { m.base } else { sh.st.floor } } else if edge { m.cornice } else if here { sh.st.floor_up } else { sh.st.ceil });
                    if here {
                        let wall = sh.boundary(f, x, z);
                        for k in y + 1..sh.ys[f as usize + 1] {
                            c.put(x, k, z, if !wall { AIR } else if f == 0 { m.wall } else { m.upper });
                        }
                    }
                }
            }
        }
    }

    /// Rooms, and whatever else every house has.
    fn finish(mut self) -> Plan {
        let o = self.k.o;
        if self.sh.lined {
            super::shell::line_inside(&mut self.k.c, &self.sh);
        }
        // (a street may have made a house higher than such a house is anywhere else: then somebody lives up there)
        // (a house that has room for it has more in it than the old table says)
        let inner = { let sh = &self.sh; (0..self.k.d).flat_map(|z| (0..self.k.w).map(move |x| (x, z))).filter(|(x, z)| sh.mask(0, *x, *z)).count() as i32 };
        let wide = if self.a.own.is_none() { program::rooms(self.k.o.arch, self.tier(), inner) } else { None };
        let ground = wide.map_or(self.a.ground, |w| w.0);
        let upper = if let Some((_, u)) = wide.filter(|w| !w.1.is_empty()) { u } else if !self.a.upper.is_empty() || self.sh.storeys() < 2 { self.a.upper } else if self.a.cat == Cat::Home { "split:bedroom/5,study/3,bath/2" } else if matches!(self.a.cat, Cat::Shop | Cat::Table | Cat::Craft) { "split:living/4,kitchen/3,bedroom/4,bath/2" } else { "one:store" };
        if self.sh.grand { rooms::grand::furnish(&mut self.k.c, &self.sh, self.a.cat == Cat::Home, self.k.r) } else if self.a.cat == Cat::Home { rooms::furnish_home(&mut self.k.c, &self.sh, ground, upper, self.k.r) } else { rooms::furnish(&mut self.k.c, &self.sh, ground, upper, self.k.r) }
        // (a town has so many weapons and no more: what hangs in a house with seventy guard posts hangs in ten of them)
        let racks = self.k.c.props.iter().filter(|q| q.kind == crate::world::props::p::WEAPON_RACK).count();
        if racks > 10 {
            let (mut k, every) = (0, racks as f32 / 10.0);
            self.k.c.props.retain(|q| { if q.kind != crate::world::props::p::WEAPON_RACK { return true } k += 1; (k as f32 / every) as i32 != ((k - 1) as f32 / every) as i32 });
        }
        self.trade_yard();
        self.ground();
        self.somewhere_to_work();
        let mut c = self.k.c;
        super::ways::open_up(&mut c);
        super::ways::clear_lost(&mut c);
        if self.a.own.is_none() {
            let (below, top) = (c.below, *self.sh.ys.last().unwrap_or(&4));
            graft::grown_in(&mut c, &o, self.g, below, top);
        }
        // (and from far off it is the colour it has from close by)
        let m = self.m;
        (self.sh.st.wall, self.sh.st.upper, self.sh.st.roof, self.sh.st.gable) = (m.wall, m.upper, m.roof, m.gable);
        let mut bulk = bulk_of(&self.sh);
        for b in bulk.iter_mut().filter(|b| b.windows) { if let Some(v) = from_afar(&c, b) { b.wall = v; } }
        bulk.extend(self.k.bulk);
        Plan::new(o, c, bulk, self.sh.storeys())
    }
    /// Whoever works here has something to work at, if the rooms have come out without it: in whichever of them there is a wall for it,
    /// with a window in it or without.
    fn somewhere_to_work(&mut self) {
        let has = |b: &Self| b.k.c.b.iter().any(|s| *s != KEEP && fast()[id(*s) as usize].kind == Kind::Model);
        if has(self) {
            return;
        }
        // (the words after a `#` are the name of it, up to whatever says how many or for whom)
        let bench = self.a.ground.split([':', ',', ';']).map(|r| r.split('/').next().unwrap_or(r)).find_map(|room| {
            let rest = recipe(room).split('#').nth(1)?;
            (1..=rest.len()).rev().filter(|n| rest.is_char_boundary(*n)).find_map(|n| by_name(&rest[..n])).map(id)
        });
        let Some(bench) = bench else { return };
        let y = self.sh.ys[0] + 1;
        let boxes: Vec<[f32; 6]> = self.k.c.props.iter().map(crate::life::space::prop_box).collect();
        let free = |b: &Self, x: i32, z: i32| b.sh.mask(0, x, z) && !b.sh.boundary(0, x, z) && (y..y + 2).all(|k| { let s = b.k.c.get(x, k, z); s == AIR || s != KEEP && passable(s) && fast()[id(s) as usize].kind == Kind::Mat }) && !boxes.iter().any(|q| q[0] < x as f32 + 0.95 && q[3] > x as f32 + 0.05 && q[2] < z as f32 + 0.95 && q[5] > z as f32 + 0.05 && q[1] < y as f32 + 1.5 && q[4] > y as f32 + 0.1);
        let doors = self.sh.doors.clone();
        let before = super::ways::unreached(&self.k.c);
        let (w, d) = (self.k.w, self.k.d);
        let mut v: Vec<(i32, i32, i32, usize)> = vec![];
        for z in 1..d - 1 {
            for x in 1..w - 1 {
                if !free(self, x, z) || doors.iter().any(|q| (q.0 - x).abs() + (q.1 - z).abs() < 3) {
                    continue;
                }
                for (f, (a, b)) in DIR.iter().enumerate() {
                    if !free(self, x - a, z - b) && !matches!(self.k.c.get(x - a, y, z - b), AIR) && free(self, x + a, z + b) {
                        // as far from the street as may be
                        v.push((-z, x, z, f));
                    }
                }
            }
        }
        v.sort();
        for (_, x, z, f) in v.into_iter().take(40) {
            self.k.bench(bench, x, y, z, f);
            if super::ways::unreached(&self.k.c) <= before {
                let (a, b) = DIR[f];
                for k in y..y + 2 {
                    let s = self.k.c.get(x - a, k, z - b);
                    if s != KEEP && matches!(fast()[id(s) as usize].kind, Kind::Glass) { self.k.c.put(x - a, k, z - b, self.m.wall); }
                }
                return;
            }
            self.k.c.put(x, y, z, AIR);
        }
    }
    /// What is left of the plot: flags before the door, and a yard behind.
    fn ground(&mut self) {
        let (m, w, d) = (self.m, self.k.w, self.k.d);
        for z in 0..d {
            for x in 0..w {
                if self.sh.mask(0, x, z) || self.k.c.get(x, 0, z) != KEEP {
                    continue;
                }
                let front = z < self.body.1 || self.streets[E] && x > self.body.2 || self.streets[W] && x < self.body.0 || self.streets[S] && z > self.body.3;
                self.k.c.put(x, 0, z, if front { m.pave } else { GRASS });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::plan::{build, footprint};
    use crate::civ::ways;
    use crate::world::props::Use;

    fn order(arch: u16, culture: u8, tier: u8, seed: u64) -> Order {
        let form = Gene::of(culture, seed * 31 + arch as u64).0;
        Order { arch, culture, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form, face: 0, high: 0 }
    }
    /// Every kind of house there is, for everybody who builds it: free-standing, in a row, on a corner, for the poorest and the richest.
    fn each(seeds: std::ops::Range<u64>, f: impl Fn(&Order, &Plan) + Sync) {
        let mut v = vec![];
        for seed in seeds {
            for a in 0..crate::civ::arch::COUNT as u16 {
                for c in (0..9u8).filter(|c| builds(*c, a)) {
                    let t = ARCHES[a as usize].tier;
                    let mut o = order(a, c, t.0 + ((a as u64 + c as u64 + seed) % (t.1 - t.0 + 1) as u64) as u8, seed);
                    if !draws(&o) {
                        continue;
                    }
                    match (a as u64 + seed * 2 + c as u64) % 5 { 0 => o.attached = [false, true, false, true], 1 => o.attached = [false, true, false, false], 2 => { o.attached = [false, false, false, true]; o.face = 1; } 3 => o.face = 4, _ => {} }
                    v.push(o);
                }
            }
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()).min(4) {
                s.spawn(|| loop {
                    let Some(o) = v.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                    f(o, &build(o));
                });
            }
        });
    }
    fn what(o: &Order) -> String {
        format!("{} of {}, tier {}, seed {}, attached {:?}", ARCHES[o.arch as usize].name, PEOPLES[o.culture as usize], o.tier, o.seed, o.attached)
    }

    /// It stands on its plot, it has a door, a stranger finds in it what he was promised, and nobody is shut in.
    #[test]
    fn everybody_can_live_in_them() {
        let bad = std::sync::Mutex::new(vec![]);
        let n = std::sync::atomic::AtomicUsize::new(0);
        each(0..3, |o, p| {
            n.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut say = |t: String| bad.lock().expect("the list").push(format!("{}: {t}", what(o)));
            if (p.c.w, p.c.d) != footprint(o) { say(format!("{} x {} on a plot of {:?}", p.c.w, p.c.d, footprint(o))) }
            if !p.c.marks.iter().any(|m| m.kind == MarkKind::Entry) { say("no way in".into()) }
            let lost = ways::lost(&p.c);
            if !lost.is_empty() { say(format!("nobody gets to {lost:?} of {} x {}, form {}", p.c.w, p.c.d, o.form)) }
            let beds = p.c.props.iter().filter(|q| matches!(q.def().what, Use::Sleep(_))).count();
            let a = &ARCHES[o.arch as usize];
            if a.cat == Cat::Home && beds == 0 { say("nobody can sleep there".into()) }
            let wants = a.ground.split([':', ',', ';', '/']).any(|r| crate::civ::arch::recipe(r).contains('#'));
            let bench = p.c.b.iter().any(|s| *s != KEEP && fast()[id(*s) as usize].kind == Kind::Model);
            if wants && !bench {
                // (some of them never had anything, in some of their rooms)
                let old = build(&Order { form: 0, ..*o });
                let had = old.c.b.iter().any(|s| *s != KEEP && fast()[id(*s) as usize].kind == Kind::Model);
                if had { say("nothing to work at".into()) }
            }
        });
        let bad = bad.into_inner().expect("the list");
        let n = n.into_inner();
        bad.iter().take(60).for_each(|b| eprintln!("{b}"));
        eprintln!("{n} houses, {} with something wrong", bad.len());
        assert!(n > 1500 && bad.is_empty());
    }
}
