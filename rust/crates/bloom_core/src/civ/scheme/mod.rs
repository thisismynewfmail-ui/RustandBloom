//! How a town is laid out.
//!
//! A town is not a number of houses beside a road. Somebody stood there first, with the hills and the water before them and the
//! roads that came by, and knew what a town is: a green with a pond in it and the long gardens behind, an arch with eight
//! avenues, a wall, a keep, and one street that winds up to it. Each people has its own idea of that, for a city, a town and a
//! village, and a file here to say so (`hearth`, `crown`, `metro` and the rest). What is drawn there are the bones: squares, the ways in, rings,
//! canals, walls, parks, and the ground set aside for what is large (`pen`).
//!
//! The rest follows in the same way for everybody. What lies between the streets is divided by lesser streets until a block is as
//! large as such people in such a quarter make them (`block`). Every side of every block is a front. Fronts are dealt out without
//! a gap between one house and the next: first to whatever needs a certain place, the bank a corner on the square, the tannery
//! the water below the town, the school a quiet street; then, from corner to corner, to people to live in (`deal`). What is
//! left inside is gardens, yards and courts, and what is left outside is fields (`green`). Last come trees, lamps and benches, in rows, as
//! somebody sets them who means them to be looked at (`dress`).
//!
//! Towns from before there was this are laid out by `town::Planner` alone; it is there for them, and its tools are used here.

use super::guild::gene::{Gene, Of};
use super::history::{Kind, Settlement};
use super::style::*;
use super::town::*;
use super::ward::{self, Quarter};
use crate::rng::{hash, Rng};
use crate::world::block::DIR;
use crate::world::genesis::Genesis;

mod block;
mod camp;
mod crown;
mod deal;
mod deep;
mod dress;
mod estate;
mod grau;
mod green;
mod hearth;
mod kuro;
mod metro;
mod ossu;
mod pen;
mod salt;
mod yuki;

pub(super) use block::{Grain, Side};
pub(super) use deal::Row;
pub(super) use green::Garden;
pub(super) use pen::{Way, P};

/// A design as it comes out in this world: higher or lower, and with more or less in its walls, than where nobody has touched those dials.
pub fn tuned(g: Gene, set: &Genesis) -> Gene {
    let by = |g: Gene, k: Of, much: f32| if (much - 1.0).abs() < 0.01 { g } else { g.with(k, (g.get(k) as f32 * much + if much > 1.0 { (much - 1.0) * 1.5 } else { 0.0 }).round().clamp(0.0, 15.0) as u8) };
    by(by(g, Of::Tall, set.height), Of::Graft, set.grafts)
}

/// Is this one of the places that are laid out here?
pub fn lays(s: &Settlement) -> bool {
    s.culture < 9 && matches!(s.kind, Kind::Capital | Kind::Town | Kind::Village | Kind::Hamlet)
}

/// And is it, in this world?
pub fn laid_out(map: &crate::world::map::Map, s: &Settlement) -> bool {
    map.set.plans > 0 && lays(s)
}

/// What a people thinks a town is.
pub(super) trait Scheme: Sync {
    /// The bones of it. Streets, squares and everything that has to lie where it lies.
    fn bones(&self, d: &mut Draft);
    /// What runs over the streets on legs, if anything does: it comes when the great works stand, and goes where they do not.
    fn lines(&self, _: &mut Draft) {}
    /// How what is left between them is divided: how large a block is in such a quarter, so far out (0 at the middle, 1 at the
    /// edge), and by what sort of street.
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain;
    /// Who lives along such a front: what sort of houses, how wide, how deep, wall to wall or with a hedge between, how high.
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row;
    /// Streets, from the ones everybody comes in by to the ones where two people cannot pass.
    fn ways(&self, big: bool) -> [Way; 4];
    /// How many trees there are, lamps, benches: what is done for whoever walks there.
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb::default()
    }
}
fn scheme_of(people: u8) -> &'static dyn Scheme {
    match people { HEARTH => &hearth::Hearth, CROWN => &crown::Crown, METRO => &metro::Metro, KURO => &kuro::Kuro, GRAU => &grau::Grau, YUKI => &yuki::Yuki, DEEP => &deep::Deep, SALT => &salt::Salt, _ => &ossu::Ossu }
}

/// A town while it is being laid out.
pub(super) struct Draft<'q, 'a> {
    pub p: &'q mut Planner<'a>,
    pub of: &'static dyn Scheme,
    pub r: Rng,
    /// what whoever made the world has settled
    pub set: Genesis,
    /// the middle of it, how far out it goes, and how far it really goes in each of so many directions
    pub m: P,
    pub rad: f32,
    pub edge: Vec<f32>,
    /// where the roads from elsewhere come to the edge
    pub gates: Vec<P>,
    /// and how they go on, if that is known
    pub roads: Vec<Gate>,
    /// how much of a street each cell of street belongs to, from 1; nought is no street
    pub rank: Vec<u8>,
    /// ground that is spoken for and not built on
    pub held: Vec<bool>,
    /// which block each cell is in, from 1
    pub at: Vec<u16>,
    pub blocks: Vec<block::Block>,
    /// the street that is being laid is called this
    pub name: u8,
    pub town: Gene,
    /// which lot stands on each cell, from 1
    pub owner: Vec<u16>,
    /// places that are not to have a wall in common with their neighbours
    pub loose: Vec<bool>,
}

/// Lay out all of it.
pub fn lay(p: &mut Planner, ways: &[(f32, f32)], gates: &[Gate]) {
    let s = p.s;
    let cells = (p.t.n * p.t.n) as usize;
    let m = (s.x as f32, s.z as f32);
    let rad = p.t.radius;
    let of = scheme_of(s.culture);
    // (every road that arrives has a place where it does; and if none does, one goes out by the land all the same)
    let mut at: Vec<P> = gates.iter().map(|g| g.at).collect();
    for w in ways.iter().filter(|_| gates.is_empty()) {
        if at.iter().all(|g| { let q = ((g.0 - m.0) / rad, (g.1 - m.1) / rad); q.0 * w.0 + q.1 * w.1 < 0.86 * q.0.hypot(q.1).max(0.1) }) { at.push((m.0 + w.0 * rad, m.1 + w.1 * rad)); }
    }
    let mut d = Draft {
        r: Rng::new(hash(s.seed, &[0x5C4E3E])), set: p.map.set.clone(), m, rad, edge: vec![rad; pen::ROUND], gates: at, roads: gates.to_vec(), rank: vec![0; cells], held: vec![false; cells], at: vec![0; cells], blocks: vec![], name: 0,
        town: Gene::of(s.culture, hash(s.seed, &[0x6E])), owner: vec![0; cells], loose: vec![], of, p,
    };
    d.p.marked = true;
    d.ragged(0.06);
    d.wards();
    // (soldiers, and people who will be gone in spring, lay a place out in the same way whoever they are)
    let nomads = camp::camp_here(&d);
    if nomads { camp::camp(&mut d); } else if camp::fort_here(&d) { camp::fort(&mut d); } else { of.bones(&mut d); }
    // (and where somebody would have it so there is a canal in every town, and in a large one two)
    if d.set.water > 1.45 && d.big() && !matches!(s.culture, KURO | OSSU) { kuro::cut(&mut d, rad * 0.34, 4.0, 2.2); }
    if d.set.water > 1.75 && d.capital() { kuro::cut(&mut d, rad * 0.62, 3.4, 2.0); }
    // (the great works of a modern capital choose as they always have: `lately`)
    d.p.great_yard();
    d.sync();
    of.lines(&mut d);
    d.belt();
    d.hearts();
    if !nomads { d.estates(); }
    d.parks();
    if !nomads {
        d.reach_out();
        d.divide();
    }
    d.mend();
    d.bridges();
    d.number();
    d.settle_wards();
    if nomads { d.neighbours(); } else { d.deal(); }
    d.green();
    d.p.baptise(&mut Rng::new(hash(s.seed, &[0xBA97])));
    d.draw();
    d.dress();
    d.p.settle_edges();
    d.flood();
    let lanes = std::mem::take(&mut d.p.lanes);
    d.p.t.streets = lanes.into();
    super::lately::streets(&mut d.p.t);
}

impl Draft<'_, '_> {
    pub fn kind(&self) -> Kind {
        self.p.s.kind
    }
    pub fn big(&self) -> bool {
        matches!(self.p.s.kind, Kind::Capital | Kind::Town)
    }
    /// How much larger it is than the places of its sort for which these plans were first drawn; and how much larger its squares are, for those do not
    /// grow as fast as a town does.
    pub fn k(&self) -> f32 {
        self.rad / match self.p.s.kind { Kind::Capital => 262.0, Kind::Town => 150.0, Kind::Village => 86.0, _ => 49.0 }
    }
    pub fn q(&self) -> f32 {
        self.k().powf(0.6)
    }
    pub fn capital(&self) -> bool {
        self.p.s.kind == Kind::Capital
    }
    pub fn culture(&self) -> u8 {
        self.p.s.culture
    }
    /// Streets of one rank, as these people build them in a place of this size.
    pub fn way(&self, rank: u8) -> Way {
        let mut w = self.of.ways(self.big())[(rank.clamp(1, 4) - 1) as usize];
        w.rank = rank.clamp(1, 4);
        // (a larger town can pay for longer bridges)
        w.bridge *= self.k().max(1.0);
        w
    }

    /// Divide it into quarters, and give each of them a design that comes from that of the town.
    fn wards(&mut self) {
        let dirs: Vec<(f32, f32)> = self.gates.iter().map(|g| { let (x, z) = (g.0 - self.m.0, g.1 - self.m.1); let l = x.hypot(z).max(1.0); (x / l, z / l) }).collect();
        let mut r = self.r.fork("wards");
        let mut v = ward::lay_out(&self.p.t, &dirs, self.culture(), Some(self.p.s.calling), self.set.mixing, &mut r);
        for w in &mut v {
            let g = if w.culture == self.culture() { self.town.child(w.culture, 0.34, &mut r) } else { Gene::of(w.culture, r.next_u64()) };
            w.gene = g.0;
        }
        self.p.t.wards = v.into();
        self.p.t.chart = ward::chart(&self.p.t);
    }
    /// A block belongs to one quarter, and not to two: where the border would run through houses, it runs along the street.
    fn settle_wards(&mut self) {
        if self.p.t.wards.is_empty() {
            return;
        }
        let m = ward::across(&self.p.t);
        for k in 0..(m * m) as usize {
            let (x, z) = (self.p.t.x0 + k as i32 % m * ward::FINE + ward::FINE / 2, self.p.t.z0 + k as i32 / m * ward::FINE + ward::FINE / 2);
            let Some(i) = self.p.i(x, z) else { continue };
            if let Some(b) = (self.at[i] as usize).checked_sub(1).and_then(|b| self.blocks.get(b)) {
                self.p.t.chart.set(k, b.ward as u8);
            }
        }
    }
    /// Draw every house there is a place for, all at once.
    fn draw(&mut self) {
        let marked: Vec<Lot> = self.p.t.lots.iter().cloned().collect();
        let n = marked.len();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out: Vec<parking_lot::Mutex<Option<Lot>>> = (0..n).map(|_| parking_lot::Mutex::new(None)).collect();
        // (a village is not worth waking anybody for)
        let hands = if n > 60 { std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 6) } else { 1 };
        std::thread::scope(|s| {
            for _ in 0..hands {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(l) = marked.get(i) else { return };
                    *out[i].lock() = Some(Lot { plot: l.plot, ..inspect(&l.order, l.stand) });
                });
            }
        });
        self.p.t.lots = out.into_iter().map(|l| l.into_inner().expect("every house was drawn")).collect();
        self.p.marked = false;
    }
    /// Let the water into whatever has been dug for it. Not before: nobody levels the bed of a lake.
    fn flood(&mut self) {
        self.still();
        for i in 0..self.p.t.tile.len() {
            if dug(self.p.t.tile.at(i)) {
                self.p.t.wet.set(i, true);
            }
        }
    }
    /// Water stands level. Each pond is as high as the lowest of its banks, and the ground beside it comes down to it gently.
    fn still(&mut self) {
        let n = self.p.t.n;
        let near = |i: usize| { let (x, z) = (i as i32 % n, i as i32 / n); DIR.iter().filter_map(move |(a, b)| (x + a >= 0 && z + b >= 0 && x + a < n && z + b < n).then(|| ((z + b) * n + x + a) as usize)) };
        let mut seen = vec![false; self.p.t.tile.len()];
        for from in 0..seen.len() {
            if seen[from] || self.p.t.tile.at(from) != POND { continue }
            let (mut all, mut shore, mut k) = (vec![from], vec![], 0);
            seen[from] = true;
            while k < all.len() {
                for j in near(all[k]) { if self.p.t.tile.at(j) == POND { if !seen[j] { seen[j] = true; all.push(j); } } else { shore.push(j); } }
                k += 1;
            }
            let low = all.iter().chain(&shore).map(|i| self.p.t.h2.at(*i)).min().unwrap_or(0).div_euclid(2) * 2;
            for i in &all { self.p.t.h2.set(*i, low); }
            // as far as it is garden
            let mut edge = shore;
            for step in 0..14i16 {
                let mut next = vec![];
                for i in edge {
                    if !matches!(self.p.t.tile.at(i), LAWN | BED | GROVE | PATH_T | HEDGE_T | GREEN) || seen[i] { continue }
                    seen[i] = true;
                    let most = low + step;
                    if self.p.t.h2.at(i) > most { self.p.t.h2.set(i, most); next.extend(near(i)); }
                }
                edge = next;
            }
        }
        // (and a fountain stands in its water, and not over it)
        for k in 0..self.p.t.runs.len() {
            let Some(r) = self.p.t.runs.get(k).copied().filter(|r| r.sort == run::FOUNT) else { continue };
            if let Some(y) = self.cell((r.a[0], r.a[1])).map(|i| (self.p.t.h2.at(i) as i32).div_euclid(2) as f32) { if let Some(r) = self.p.t.runs.get_mut(k) { r.y = [y, y]; } }
        }
    }
}
