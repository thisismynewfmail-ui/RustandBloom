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
pub mod gene;
pub mod kinds;
pub mod roof;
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
    let a = &ARCHES[o.arch as usize];
    let mut r = Rng::new(hash(o.seed, &[0xF007, o.arch as i64]));
    let m = margins(o);
    let (w, d) = (pick(&mut r, a.w, o.tier) + m[1] + m[3], pick(&mut r, a.d, o.tier) + m[0] + m[2]);
    (if o.w > 0 { o.w } else { w }, if o.d > 0 { o.d } else { d })
}

/// As it was on the day it was finished.
pub fn raise(o: &Order) -> Plan {
    let a = &ARCHES[o.arch as usize];
    let (lw, ld) = footprint(o);
    let mut r = Rng::new(hash(o.seed, &[0x6171D, o.arch as i64, o.culture as i64]));
    let t = tongue_of(o.culture);
    let m = margins(o);
    let st = style_as(o.culture, o.tier, o.look, r.next_u64());
    let mut dice = r.fork("by hand");
    let k = Work::new(o, &st, lw, ld, &mut dice);
    // as deep as such a house is, and the rest of the plot behind it
    let deep = (ld - m[0] - m[2]).min(a.d.1.max(8) + 2).max(5);
    let body = (m[3], m[0], lw - 1 - m[1], m[0] + deep - 1);
    let mut b = Build {
        k, a, kin: kin(o.arch), g: gene_of(o), m: Mats::from(&st), sh: Shell::new(st, vec![], vec![0], a.front), tops: vec![], gables: vec![], body, entered: false, shelves: vec![], crow: None,
        streets: [true, o.face & 1 == 1, o.face & 2 == 2, o.face & 4 == 4],
    };
    b.sh.arch = o.arch;
    b.sh.attached = o.attached;
    t.mats(&mut b);
    b.sh.lined = o.tier > 0;
    b.sh.sealed = matches!(b.kin, PRISON | CLUB | WAREHOUSE | BARN | FOUNDRY | GENERATOR | GRANARY | SMOKEHOUSE);
    t.masses(&mut b);
    b.trade_masses();
    let top = *b.sh.ys.last().expect("a floor at least");
    let span = (body.2 - body.0).max(body.3 - body.1) + 1;
    b.k.sheet(top + span * 3 / 2 + 20, 4);
    b.walls();
    t.skin(&mut b);
    b.trade_tower();
    b.roofing();
    t.tops(&mut b);
    b.trade_front();
    t.heart(&mut b);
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
        let a = self.a.floors;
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
                    c.put(x, y, z, if f == 0 { if edge { m.base } else { sh.st.floor } } else if edge { m.cornice } else if here { sh.st.floor_up } else { sh.st.ceil });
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
        if self.a.cat == Cat::Home { rooms::furnish_home(&mut self.k.c, &self.sh, self.a.ground, self.a.upper, self.k.r) } else { rooms::furnish(&mut self.k.c, &self.sh, self.a.ground, self.a.upper, self.k.r) }
        self.trade_yard();
        self.ground();
        let mut c = self.k.c;
        super::ways::open_up(&mut c);
        let mut bulk = bulk_of(&self.sh);
        bulk.extend(self.k.bulk);
        Plan { order: o, c, bulk, storeys: self.sh.storeys() }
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
