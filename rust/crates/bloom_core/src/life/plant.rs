//! Things in the ground: crops that ripen, saplings that become trees like the ones
//! they came from, and flowers whose colours are bred rather than bought.
//!
//! A flower's every visible trait fits in one number, so a plant, a seed packet and a
//! picture of either agree about what it looks like; its genes are kept in a register
//! of strains, numbered, named after whoever first raised them.

use super::item::*;
use super::person::{Id, PLAYER};
use super::society::{News, Society};
use super::space;
use super::stage::{Event, Stage};
use super::water::Cell;
use crate::genome::{Bloom, Genome, Population, FLOWER};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::block::*;
use crate::world::chunk::Reader;
use crate::world::flora::{self, Tree};
use crate::world::props::{p, Prop};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// One line of flowers, all alike.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Strain {
    pub genes: Genome,
    pub name: String,
    pub look: u32,
    /// who raised it, and from what
    pub by: Id,
    pub from: [u32; 2],
    pub made: f64,
}

/// What is in the ground and still changing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sown {
    pub since: f64,
    /// a sapling's parentage; nothing for a crop
    pub kin: u32,
}

/// Everything the eye can see of a flower, in a number.
pub fn encode(b: &Bloom) -> u32 {
    let c = |v: u8| (v >> 3) as u32;
    let two = |v: f32, lo: f32, hi: f32| ((v - lo) / (hi - lo) * 4.0).clamp(0.0, 3.0) as u32;
    c(b.petal[0]) | c(b.petal[1]) << 5 | c(b.petal[2]) << 10 | (b.petals as u32 - 4) << 15 | (b.double as u32) << 17 | two(b.size, 0.7, 1.2) << 18 | two(b.height, 0.35, 0.85) << 20
        | (b.edge as u32) << 22 | (b.vein as u32) << 23 | (b.spot as u32) << 24 | (b.glow as u32) << 25 | ((b.pointed > 0.5) as u32) << 26 | ((b.accent[0] > 110 && b.accent[2] < 30) as u32) << 27
}

/// How out of the way a flower is, 0 hedgerow .. 1 the talk of nine towns.
pub fn rarity(b: &Bloom) -> f32 {
    let [r, g, bl] = b.petal.map(|v| v as f32 / 255.0);
    let dark = 1.0 - r.max(g).max(bl);
    let blue = (bl - r.max(g)).max(0.0);
    (0.05 + dark * 0.55 + blue * 1.1 + b.double as u8 as f32 * 0.16 + b.edge as u8 as f32 * 0.09 + b.vein as u8 as f32 * 0.07 + b.spot as u8 as f32 * 0.07 + b.glow as u8 as f32 * 0.6 + (b.size - 0.9).max(0.0) * 0.2).clamp(0.0, 1.0)
}

/// What a gardener would call it.
pub fn describe(b: &Bloom) -> String {
    let mut w = vec![];
    if b.glow { w.push("shining") }
    if b.edge { w.push("white-edged") } else if b.vein { w.push("veined") } else if b.spot { w.push("speckled") }
    w.push(&b.name);
    if b.double { w.push("double") }
    w.push(match b.petals { 4 => "fourleaf", 6 => "star", _ => if b.pointed > 0.5 { "campion" } else { "rose" } });
    w.join(" ")
}

// ------------------------------------------------------------- out of a catalogue

/// How a flower is built, and what there is on its petals, in the words of [`describe`].
pub const BUILDS: [&str; 4] = ["rose", "campion", "star", "fourleaf"];
pub const PETALS: [&str; 5] = ["plain", "veined", "white-edged", "speckled", "shining"];
/// The genes that colour comes from.
const PIGMENT: [&str; 7] = ["CHS", "F3H", "F3'H", "F35H", "MYB", "CCD4", "PH1"];
/// Every colour that breeds true, and all the ways to it.
pub fn colours() -> &'static [(String, Vec<[u8; 7]>)] {
    static C: std::sync::OnceLock<Vec<(String, Vec<[u8; 7]>)>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        const ROUND: [&str; 14] = ["white", "pink", "rose", "salmon", "scarlet", "crimson", "orange", "yellow", "green", "blue", "lilac", "violet", "magenta", "grey"];
        let many = PIGMENT.map(|p| FLOWER.loci.iter().find(|l| l.gene == p).map_or(1, |l| l.alleles.len()));
        let mut v: Vec<(String, Vec<[u8; 7]>)> = vec![];
        for n in 0..many.iter().product::<usize>() {
            let mut left = n;
            let of = many.map(|m| { let a = left % m; left /= m; a as u8 });
            let name = Bloom::of(&line(&of, |_| 0)).name;
            match v.iter_mut().find(|c| c.0 == name) { Some(c) => c.1.push(of), None => v.push((name, vec![of])) }
        }
        v.sort_by_key(|c| (ROUND.iter().position(|r| c.0.ends_with(r)), c.0.len()));
        v
    })
}
/// A line that breeds true: with these genes for its colour, and for everything else whatever `of` says of a gene.
fn line(pigment: &[u8; 7], mut of: impl FnMut(&crate::genome::Locus) -> u8) -> Genome {
    let half: Vec<u8> = FLOWER.loci.iter().map(|l| PIGMENT.iter().position(|p| *p == l.gene).map_or_else(|| of(l), |i| pigment[i])).collect();
    Genome { mat: half.clone(), pat: half, dev: 0, male: false, mt: 0, y: 0 }
}
/// By which of the colours, builds and petals one would ask for it, each counted from 1.
pub fn asked_as(b: &Bloom) -> [u32; 3] {
    let colour = colours().iter().position(|c| c.0 == b.name).map_or(0, |i| i as u32 + 1);
    [colour, match b.petals { 4 => 4, 6 => 3, _ => 1 + (b.pointed > 0.5) as u32 }, if b.glow { 5 } else if b.edge { 3 } else if b.vein { 2 } else if b.spot { 4 } else { 1 }]
}
/// A flower that could be raised, and that nobody has raised yet: what it was asked for by, in one number, and dice for the rest of it.
/// It is the same one whenever one looks, and nobody writes it down before somebody has it ([`Society::raised`]).
pub fn to_order([what, lo, hi]: [u32; 3]) -> Genome {
    let [colour, build, petals] = [what & 255, what >> 8 & 255, what >> 16 & 255];
    let mut r = Rng::new((hi as u64) << 32 | lo as u64);
    let c = &colours()[(colour as usize).saturating_sub(1).min(colours().len() - 1)].1;
    let pigment = *r.pick(c);
    line(&pigment, |l| {
        let dice = r.below(l.alleles.len()) as u8;
        match l.gene {
            "CYC" => match build { 4 => 0, 3 => 2, _ => 1 },
            "KNOX" if build < 3 => (build == 2) as u8,
            "VENOSA" => (petals == 2) as u8,
            "UND" => (petals == 3) as u8,
            "SPOT" => (petals == 4) as u8,
            "LUX" => (petals == 5) as u8,
            _ => dice,
        }
    })
}
/// A packet of its seed, or one of them cut (`id`), as it stands in the catalogue: `make` is what it was ordered as.
pub fn ordered(id: u16, as_: [u32; 3]) -> Stack {
    let b = Bloom::of(&to_order(as_));
    Stack { q: fineness(&b), text: Some(describe(&b)), make: Some(as_), ..Stack::new(id, 1) }
}
/// The quality of what is this far out of the way.
fn fineness(b: &Bloom) -> u8 {
    5 - (rarity(b) * 4.6) as u8
}

impl Society {
    /// Whatever has come out of the catalogue is entered in the register like any other flower, and is one from then on.
    pub fn raised(&mut self, s: &Stack) -> Stack {
        let Some(m) = s.make.filter(|_| matches!(s.id, FLOWER_SEED | CUT_FLOWER)) else { return s.clone() };
        let n = self.register(to_order(m), 0, [0, 0]);
        Stack { id: s.id, ..self.seed_packet(n, s.n) }
    }
    pub fn strain(&self, n: u32) -> Option<&Strain> {
        self.strains.get((n as usize).checked_sub(1)?)
    }
    /// Enter a flower in the register. The same genes are the same strain.
    pub fn register(&mut self, genes: Genome, by: Id, from: [u32; 2]) -> u32 {
        if let Some(i) = self.strains.iter().position(|s| s.genes == genes) {
            return i as u32 + 1;
        }
        let b = Bloom::of(&genes);
        let mut name = describe(&b);
        if by != 0 && rarity(&b) > 0.35 {
            name = format!("{}'s {name}", self.p(by).given);
        }
        self.strains.push(Strain { look: encode(&b), genes, name, by, from, made: self.clock.t });
        self.strains.len() as u32
    }
    /// A flower as it grows wild somewhere: each country has its own drift.
    pub fn wildflower(&mut self, x: i32, z: i32) -> u32 {
        let pop = Population { seed: hash(self.seed, &[(x >> 10) as i64, (z >> 10) as i64, 0xF10]), drift: 0.20, bias: vec![] };
        let mut r = Rng::new(hash(self.seed, &[x as i64, z as i64, 0xF11]));
        let g = Genome::founder(&FLOWER, &pop, false, &mut r);
        self.register(g, 0, [0, 0])
    }
    /// Pollen of one, seed of the other. Every seed is its own throw of the dice.
    pub fn cross(&mut self, a: u32, b: u32, by: Id) -> Option<u32> {
        let (x, y) = (self.strain(a)?.genes.clone(), self.strain(b)?.genes.clone());
        let g = Genome::cross(&FLOWER, &x, &y, &mut self.rng);
        Some(self.register(g, by, [a, b]))
    }
    pub fn seed_packet(&self, n: u32, count: u16) -> Stack {
        let mut s = Stack::new(FLOWER_SEED, count);
        s.data = n;
        if let Some(x) = self.strain(n) {
            s.q = fineness(&Bloom::of(&x.genes));
            s.text = Some(x.name.clone());
        }
        s
    }

    /// Those who keep gardens keep notes too. Now and then a night's work is worth telling.
    pub fn gardens(&mut self, ti: u16) {
        use super::person::{Deed, Role};
        use crate::civ::arch::{FLORIST, GREENHOUSE};
        let shop = self.lots.iter().filter(|(l, f)| l.0 == ti && matches!(f.trade, FLORIST | GREENHOUSE) && f.owner > PLAYER).map(|(l, f)| (*l, f.owner)).min();
        let keeper = shop.map(|s| s.1).or_else(|| self.towns[ti as usize].folk.iter().copied().find(|i| self.p(*i).role == Role::Gardener));
        let Some(who) = keeper.filter(|_| self.rng.chance(0.18)) else { return };
        let s = &self.land.history.places[ti as usize];
        let (x, z) = (s.x, s.z);
        let mut beds = std::mem::take(&mut self.towns[ti as usize].strains);
        while beds.len() < 3 {
            let (dx, dz) = (self.rng.int(-900, 900), self.rng.int(-900, 900));
            beds.push(self.wildflower(x + dx, z + dz));
        }
        if self.rng.chance(0.4) {
            // somebody came back from a walk with something new
            let (dx, dz) = (self.rng.int(-2400, 2400), self.rng.int(-2400, 2400));
            let n = self.wildflower(x + dx, z + dz);
            beds.push(n);
        }
        // the best of what they have, and the best of four that come up
        let worth = |s: &Society, n: u32| s.strain(n).map_or(0.0, |s| rarity(&Bloom::of(&s.genes)));
        beds.sort_by(|a, b| worth(self, *b).total_cmp(&worth(self, *a)));
        let (a, b) = (beds[0], beds[1 + self.rng.below(beds.len() - 1)]);
        let had = worth(self, a);
        let (x, y) = (self.strain(a).expect("just sorted").genes.clone(), self.strain(b).expect("just sorted").genes.clone());
        let best = (0..4).map(|_| Genome::cross(&FLOWER, &x, &y, &mut self.rng)).max_by(|a, b| rarity(&Bloom::of(a)).total_cmp(&rarity(&Bloom::of(b)))).expect("four of them");
        let n = self.register(best, who, [a, b]);
        beds.push(n);
        beds.sort_by(|a, b| worth(self, *b).total_cmp(&worth(self, *a)).then(a.cmp(b)));
        beds.dedup();
        beds.truncate(9);
        self.towns[ti as usize].strains = beds;
        self.p_mut(who).practise(Skill::Farm, 1.0);
        if let Some((l, _)) = shop {
            let s = self.seed_packet(n, 4);
            let _ = self.lots.get_mut(&l).expect("seen above").stock.add(s);
        }
        if worth(self, n) > had + 0.08 {
            let what = describe(&Bloom::of(&self.strain(n).expect("just made").genes));
            let text = format!("{} has raised a {what} flower such as nobody had seen", self.p(who).name());
            let news = News { t: self.clock.t, town: ti, act: Deed::Wonder, by: who, to: 0, text };
            self.towns[ti as usize].news.push(news.clone());
            self.notable.push(news);
            self.p_mut(who).mood.pride = 0.7;
        }
    }
}

// ------------------------------------------------------------- trees

pub const KINDS: [(Tree, u16); 7] = [(Tree::Oak, LEAVES_OAK), (Tree::Birch, LEAVES_BIRCH), (Tree::Spruce, LEAVES_SPRUCE), (Tree::Cherry, LEAVES_CHERRY), (Tree::Maple, LEAVES_MAPLE), (Tree::Palm, LEAVES_PALM), (Tree::GreatOak, LEAVES_OAK)];

/// A sapling's blood: what shape it takes, whose leaves it wears, how strongly it grows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kin {
    pub form: u8,
    pub leaf: u8,
    /// 0..15
    pub vigour: u8,
}
impl Kin {
    pub fn pack(self) -> u32 {
        1 << 31 | self.form as u32 | (self.leaf as u32) << 4 | (self.vigour as u32) << 8
    }
    pub fn unpack(v: u32) -> Kin {
        if v >> 31 == 0 { Kin { form: 0, leaf: 0, vigour: 7 } } else { Kin { form: (v & 15).min(6) as u8, leaf: (v >> 4 & 15).min(6) as u8, vigour: (v >> 8 & 15) as u8 } }
    }
    pub const TREES: [&str; 7] = ["oak", "birch", "spruce", "cherry", "maple", "palm", "great oak"];
    pub fn name(self) -> String {
        const N: [&str; 7] = Kin::TREES;
        if KINDS[self.form as usize].1 == KINDS[self.leaf as usize].1 { format!("{} sapling", N[self.form as usize]) } else { format!("{}-leaved {} sapling", N[self.leaf as usize], N[self.form as usize]) }
    }
}

impl Stage {
    /// What a leaf let fall: itself, or itself crossed with whatever flowered nearby.
    pub fn seedling(&mut self, leaf: u16, c: Cell) -> Stack {
        let k = |l: u16| KINDS.iter().position(|q| q.1 == l).unwrap_or(0) as u8;
        let mut r = Reader::new(&self.store);
        let mut other = None;
        for d in 3..14 {
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                let q = id(r.get(c.0 + a * d, c.1, c.2 + b * d));
                if q != leaf && KINDS.iter().any(|k| k.1 == q) {
                    other = other.or(Some(q));
                }
            }
        }
        let (me, them) = (k(leaf), other.map(k));
        let mut kin = Kin { form: me, leaf: me, vigour: (6 + self.rng.below(5)) as u8 };
        if let Some(o) = them.filter(|_| self.rng.chance(0.45)) {
            if self.rng.chance(0.5) { kin.leaf = o } else { kin.form = o }
            kin.vigour = (kin.vigour + 2 + self.rng.below(3) as u8).min(15);
        }
        let mut s = Stack::new(SAPLING, 1);
        s.data = kin.pack();
        s.text = Some(kin.name());
        s
    }

    /// Note that something has been planted, or cut back to begin again.
    pub fn sow(&mut self, c: Cell, kin: u32) {
        self.sown.insert(c, Sown { since: self.soc.clock.t, kin });
    }

    /// Plant a flower from a packet of seed.
    pub fn bed_out(&mut self, at: Vec3, strain: u32) -> bool {
        let c = at.floor().as_ivec3();
        let below = self.store.get(c.x, c.y - 1, c.z).unwrap_or(AIR);
        if fast()[id(below) as usize].flags & f::SOIL == 0 || !self.store.get(c.x, c.y, c.z).is_some_and(|s| matches!(fast()[id(s) as usize].kind, Kind::Air | Kind::Plant)) {
            return false;
        }
        if self.store.get(c.x, c.y, c.z).is_some_and(|s| s != AIR) {
            self.smash((c.x, c.y, c.z), 0, false);
        }
        let n = if self.soc.strain(strain).is_some() { strain } else { self.soc.wildflower(c.x, c.z) };
        let look = self.soc.strain(n).map_or(0, |s| s.look);
        let q = Prop { id: 0, kind: p::BLOSSOM, pos: [at.x, c.y as f32, at.z], yaw: self.rng.range(-3.1, 3.1), culture: 0, tier: 2, seed: look, fill: 0.1, owner: PLAYER };
        if !self.stand_prop(q) {
            return false;
        }
        self.beds.push(Bed { prop: self.next_prop, strain: n, since: self.soc.clock.t, cell: (c.x >> 5, c.z >> 5) });
        self.me().practise(Skill::Farm, 0.3);
        true
    }
    pub fn bed(&self, prop: u32) -> Option<&Bed> {
        self.beds.iter().find(|b| b.prop == prop)
    }

    /// Every few moments: whatever is in the ground gets on with it.
    pub fn grow_things(&mut self, dt: f32) {
        self.grow_t -= dt;
        if self.grow_t > 0.0 {
            return;
        }
        self.grow_t = 2.0;
        let now = self.soc.clock.t;
        // spring and summer do the work; winter only waits
        let warm = match self.soc.clock.season() { s if s < 2.2 => 1.0, s if s < 3.0 => 0.6, _ => 0.25 };
        let mut ripe: Vec<(Cell, Sown, State)> = vec![];
        let mut gone = vec![];
        for (c, s) in &self.sown {
            if !self.store.loaded(c.0, c.2) {
                continue;
            }
            match self.store.get(c.0, c.1, c.2) {
                Some(b) if fast()[id(b) as usize].kind == Kind::Crop || id(b) == SAPLING => ripe.push((*c, *s, b)),
                _ => gone.push(*c),
            }
        }
        for c in gone {
            self.sown.remove(&c);
        }
        for (c, s, b) in ripe {
            let days = ((now - s.since) / DAY) as f32 * warm;
            if id(b) == SAPLING {
                let k = Kin::unpack(s.kin);
                if days > 4.5 - k.vigour as f32 * 0.18 && self.raise_tree(c, k) {
                    self.sown.remove(&c);
                }
                continue;
            }
            // wet feet and tilled earth
            let watered = (-4..=4).any(|dx| (-4..=4).any(|dz| self.store.get(c.0 + dx, c.1 - 1, c.2 + dz).is_some_and(|s| id(s) == WATER)));
            let stage = (days * if watered { 3.2 } else { 1.9 }).floor().min(7.0) as u16;
            if stage > meta(b) & 7 {
                space::put(&self.store, c.0, c.1, c.2, st(id(b), stage));
                self.events.push(Event::Block { x: c.0, y: c.1, z: c.2 });
            }
            if stage >= 7 {
                self.sown.remove(&c);
            }
        }
        for i in 0..self.beds.len() {
            let b = self.beds[i];
            let quick = self.soc.strain(b.strain).map_or(1.0, |s| 0.7 + Bloom::of(&s.genes).yield_ * 0.7);
            let fill = (0.1 + ((now - b.since) / DAY) as f32 * 0.45 * warm * quick).min(1.0);
            let Some(col) = self.store.col(b.cell.0, b.cell.1) else { continue };
            let mut col = col.write();
            let Some(q) = col.props.iter_mut().find(|q| q.id == b.prop) else { continue };
            if fill - q.fill > 0.12 || fill >= 1.0 && q.fill < 1.0 {
                q.fill = fill;
                let at = q.pos;
                col.edited = true;
                drop(col);
                self.changed((at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32));
            }
        }
    }

    /// A sapling's day has come. False if there is no room for it yet.
    fn raise_tree(&mut self, c: Cell, k: Kin) -> bool {
        // it will not come up through somebody's floor
        if (1..7).any(|y| self.store.get(c.0, c.1 + y, c.2).is_some_and(|s| !matches!(fast()[id(s) as usize].kind, Kind::Air | Kind::Leaves | Kind::Plant))) {
            return false;
        }
        let (form, own) = KINDS[k.form as usize];
        let leaf = KINDS[k.leaf as usize].1;
        let form = if form == Tree::Oak && k.vigour > 12 { Tree::GreatOak } else if form == Tree::Spruce && k.vigour > 13 { Tree::GiantSpruce } else { form };
        let mut put = vec![];
        flora::grow(form, hash(self.soc.seed, &[c.0 as i64, c.1 as i64, c.2 as i64]), false, &mut |x, y, z, s| put.push(((c.0 + x, c.1 + y, c.2 + z), s)));
        space::put(&self.store, c.0, c.1, c.2, AIR);
        let mut seen: rustc_hash::FxHashSet<(i32, i32)> = Default::default();
        for (q, s) in put {
            let s = if id(s) == own { st(leaf, meta(s)) } else { s };
            let here = self.store.get(q.0, q.1, q.2).unwrap_or(STONE);
            let soft = matches!(fast()[id(here) as usize].kind, Kind::Air | Kind::Plant | Kind::Layer);
            let wood = fast()[id(s) as usize].kind != Kind::Leaves;
            if soft || wood && fast()[id(here) as usize].kind == Kind::Leaves {
                space::put(&self.store, q.0, q.1, q.2, s);
                if seen.insert((q.0 >> 3, q.2 >> 3)) {
                    self.changed(q);
                }
            }
        }
        self.events.push(Event::Sound { name: "leaves", at: Vec3::new(c.0 as f32, c.1 as f32 + 3.0, c.2 as f32), loud: 1.0 });
        true
    }

    /// Pollen in hand, or pollen given. Says what came of it.
    pub fn pollinate(&mut self, prop: u32) -> String {
        let Some(b) = self.bed(prop).copied() else { return "It has been cut.".into() };
        let name = self.soc.strain(b.strain).map_or(String::new(), |s| s.name.clone());
        match self.pollen.filter(|q| q.0 != prop) {
            None => {
                self.pollen = Some((prop, b.strain));
                format!("You carry away pollen of the {name} on a fingertip.")
            }
            Some((_, a)) => {
                self.pollen = None;
                let n = 2 + (self.soc.p(PLAYER).skill(Skill::Farm) * 3.0) as usize;
                let mut names = vec![];
                for _ in 0..n {
                    if let Some(x) = self.soc.cross(a, b.strain, PLAYER) {
                        let s = self.soc.seed_packet(x, 1);
                        names.push(self.soc.strain(x).map_or(String::new(), |s| s.name.clone()));
                        self.give(s);
                    }
                }
                self.me().practise(Skill::Farm, 1.0);
                names.dedup();
                format!("{} seeds set. By the look of them: {}.", n, super::folk::list(&names))
            }
        }
    }
    /// Cut a bloom that has opened.
    pub fn cut(&mut self, prop: u32) -> Option<Stack> {
        let i = self.beds.iter().position(|b| b.prop == prop)?;
        let b = self.beds.remove(i);
        let mut s = self.soc.seed_packet(b.strain, 1);
        s.id = CUT_FLOWER;
        self.lift_prop(prop, b.cell.0, b.cell.1);
        Some(s)
    }
}

/// A flower that somebody planted.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bed {
    pub prop: u32,
    pub strain: u32,
    pub since: f64,
    pub cell: (i32, i32),
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    #[test]
    fn what_is_sown_comes_up() {
        let mut s = Stage::new(world(5), floor());
        s.you.here = true;
        s.soc.p_mut(PLAYER).bag = Bag::sized(36);
        for x in 0..30 {
            space::put(&s.store, x, 63, 8, if x < 10 { FARMLAND } else { GRASS });
        }
        space::put(&s.store, 3, 64, 8, st(WHEAT, 0));
        s.sow((3, 64, 8), 0);
        let kin = Kin { form: 1, leaf: 3, vigour: 12 };
        space::put(&s.store, 20, 64, 8, SAPLING);
        s.sow((20, 64, 8), kin.pack());
        assert_eq!((Kin::unpack(kin.pack()), kin.name().as_str()), (kin, "cherry-leaved birch sapling"));
        // two flowers of different country
        let (a, b) = (s.soc.wildflower(100, 100), s.soc.wildflower(9000, 9000));
        assert_ne!(s.soc.strain(a).expect("a").look, s.soc.strain(b).expect("b").look);
        assert!(s.bed_out(Vec3::new(12.5, 64.0, 8.5), a) && s.bed_out(Vec3::new(14.5, 64.0, 8.5), b));
        assert!(!s.bed_out(Vec3::new(14.5, 64.0, 20.5), b), "stone is no use to a flower");
        s.soc.clock.hold = 1.0;
        for _ in 0..9 {
            s.soc.clock.t += DAY;
            s.grow_things(3.0);
        }
        let at = |s: &Stage, x: i32, y: i32| id(s.store.get(x, y, 8).unwrap_or(AIR));
        assert_eq!(s.store.get(3, 64, 8), Some(st(WHEAT, 7)), "the wheat is ripe");
        assert_eq!(at(&s, 20, 66), BIRCH_LOG);
        let leaves = (0..14).flat_map(|y| (-4..5).map(move |x| (x, y))).filter(|(x, y)| at(&s, 20 + x, 64 + y) == LEAVES_CHERRY).count();
        assert!(leaves > 10, "a birch in cherry's clothes: {leaves}");
        let (p0, p1) = (s.beds[0].prop, s.beds[1].prop);
        // it is the flowers that have opened, and not whatever was set down before them
        let flower = |s: &Stage, n: u32| s.store.col(0, 0).expect("here").read().props.iter().find(|q| q.id == n && q.kind == p::BLOSSOM).cloned();
        assert!([p0, p1].iter().all(|n| flower(&s, *n).is_some_and(|q| q.fill >= 1.0)), "they are shut still: {:?}", flower(&s, p0));
        assert!(s.pollinate(p0).contains("fingertip"));
        let t = s.pollinate(p1);
        assert!(t.contains("seeds set"), "{t}");
        let seeds: Vec<u32> = s.soc.p(PLAYER).bag.iter().filter(|x| x.id == FLOWER_SEED).map(|x| x.data).collect();
        assert!(seeds.len() >= 2);
        let kid = s.soc.strain(seeds[0]).expect("a strain");
        assert_eq!((kid.by, kid.from), (PLAYER, [a, b]));
        let c = s.cut(p1).expect("cut");
        assert_eq!((c.id, c.data), (CUT_FLOWER, b));
        assert!(s.bed(p1).is_none() && flower(&s, p1).is_none());
        // and one that is hit is off its stalk
        let q = flower(&s, p0).expect("the other one");
        assert!(s.wreck(&q) && flower(&s, p0).is_none() && s.beds.is_empty());
        assert!(s.things.iter().any(|t| (t.stack.id, t.stack.data) == (CUT_FLOWER, a)));
    }

    #[test]
    fn patient_gardeners_get_somewhere() {
        let mut s = world(5);
        let ti = (0..s.towns.len() as u16).find(|t| s.lots.iter().any(|(l, f)| l.0 == *t && f.trade == crate::civ::arch::FLORIST && f.owner > 1)).expect("a florist");
        let mut best = vec![];
        for _ in 0..500 {
            s.gardens(ti);
            let v: Vec<f32> = s.towns[ti as usize].strains.iter().filter_map(|n| s.strain(*n)).map(|x| rarity(&Bloom::of(&x.genes))).collect();
            best.push(v.iter().sum::<f32>() / v.len().max(1) as f32);
        }
        let news: Vec<&News> = s.towns[ti as usize].news.iter().filter(|n| n.text.contains("raised")).collect();
        // one lucky seed proves nothing: the whole bed has to be better than it was
        eprintln!("on the whole {:.2} then {:.2}; {} strains; {:?}", best[8], best[499], s.strains.len(), news.last().map(|n| &n.text));
        assert!(best[499] > best[8] && !news.is_empty());
    }
}
