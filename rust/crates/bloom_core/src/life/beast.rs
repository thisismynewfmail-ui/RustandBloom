//! Whatever moves and is not a person: wild things, livestock, pets, and the machines
//! that keep the rest of us.

use super::item::*;
use super::live::*;
use super::person::{Id, *};
use super::space::{self, Bulk, Solid, Touch};
use super::stage::*;
use super::tidings::Tone;
use crate::civ::arch::{BARN, COOP, FARMHOUSE, FIELD, ORCHARD, PASTURE, STABLE};
use crate::civ::history::Kind as Size;
use crate::genome::{Coat, Genome, Population, BEAST};
use crate::rng::{hash, hash01, Rng};
use crate::time::DAY;
use crate::world::chunk::Reader;
use crate::world::map::Biome;
use crate::world::props::p;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Numbers from here up belong to animals and machines, never to people.
pub const BEAST0: Id = 1 << 24;
pub fn is_beast(id: Id) -> bool {
    id >= BEAST0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet { Grass, Meat, Any, Count }

/// What a kind of creature is like.
pub struct Kind {
    pub name: &'static str,
    /// width, height, length in metres
    pub size: [f32; 3],
    pub hp: f32,
    pub walk: f32,
    pub run: f32,
    /// 0 bolts at a footstep .. 1 comes looking for you
    pub bold: f32,
    pub herd: (i32, i32),
    pub diet: Diet,
    pub harm: f32,
    pub reach: f32,
    pub drops: &'static [(u16, u8)],
    pub call: &'static str,
    /// how high it hovers; nought for anything with feet on the ground
    pub fly: f32,
    pub machine: bool,
}

const fn g(k: u16) -> u16 {
    goods(k)
}
macro_rules! kinds {
    ($($id:ident $n:literal [$w:literal $h:literal $l:literal] $hp:literal $walk:literal $run:literal $bold:literal ($a:literal $b:literal) $diet:ident $harm:literal $reach:literal [$(($i:expr, $c:literal)),*] $call:literal $fly:literal $m:literal;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        #[repr(u8)]
        enum Ix { $($id),* }
        $(pub const $id: u8 = Ix::$id as u8;)*
        pub static KINDS: &[Kind] = &[$(Kind { name: $n, size: [$w, $h, $l], hp: $hp, walk: $walk, run: $run, bold: $bold, herd: ($a, $b), diet: Diet::$diet, harm: $harm, reach: $reach, drops: &[$(($i, $c)),*], call: $call, fly: $fly, machine: $m }),*];
    };
}
kinds! {
    DEER "deer" [0.55 1.45 1.40] 60.0 1.1 8.2 0.02 (2 6) Grass 4.0 1.2 [(g(p::MEAT), 4), (HIDE, 2), (BONE, 2)] "" 0.0 false;
    BOAR "boar" [0.55 0.85 1.15] 80.0 1.0 6.4 0.45 (1 4) Any 16.0 1.2 [(g(p::MEAT), 4), (HIDE, 1), (BONE, 1)] "grunt" 0.0 false;
    RABBIT "rabbit" [0.22 0.30 0.36] 8.0 0.9 7.0 0.0 (1 4) Grass 0.0 0.4 [(g(p::MEAT), 1), (HIDE, 1)] "" 0.0 false;
    FOX "fox" [0.30 0.50 0.75] 22.0 1.2 7.2 0.10 (1 2) Meat 7.0 0.9 [(HIDE, 1), (BONE, 1)] "yip" 0.0 false;
    WOLF "wolf" [0.42 0.85 1.20] 55.0 1.4 8.4 0.80 (2 5) Meat 18.0 1.3 [(HIDE, 1), (BONE, 2)] "howl" 0.0 false;
    BEAR "bear" [0.95 1.25 1.75] 190.0 1.0 7.0 0.70 (1 1) Any 38.0 1.7 [(g(p::MEAT), 7), (HIDE, 3), (BONE, 3)] "roar" 0.0 false;
    GOAT "goat" [0.42 0.85 0.95] 40.0 1.0 5.6 0.15 (2 5) Grass 7.0 1.0 [(g(p::MEAT), 2), (HIDE, 1), (WOOL, 1)] "bleat" 0.0 false;
    SHEEP "sheep" [0.60 0.95 1.05] 36.0 0.7 4.6 0.0 (3 7) Grass 0.0 0.8 [(g(p::MEAT), 2), (WOOL, 3)] "bleat" 0.0 false;
    COW "cow" [0.80 1.45 1.90] 120.0 0.7 4.8 0.05 (2 5) Grass 9.0 1.3 [(g(p::MEAT), 7), (HIDE, 3)] "moo" 0.0 false;
    PIG "pig" [0.55 0.75 1.15] 60.0 0.8 4.4 0.05 (2 5) Any 4.0 0.9 [(g(p::MEAT), 5), (HIDE, 1)] "grunt" 0.0 false;
    HEN "hen" [0.24 0.42 0.34] 6.0 0.7 3.4 0.0 (3 8) Any 0.0 0.4 [(g(p::MEAT), 1), (FEATHER, 2)] "cluck" 0.0 false;
    HORSE "horse" [0.60 1.75 1.95] 110.0 1.4 10.5 0.05 (1 3) Grass 14.0 1.4 [(g(p::MEAT), 5), (HIDE, 3)] "neigh" 0.0 false;
    DOG "dog" [0.32 0.62 0.85] 34.0 1.5 7.0 0.35 (1 1) Any 10.0 1.0 [(BONE, 1)] "bark" 0.0 false;
    CAT "cat" [0.18 0.32 0.48] 14.0 1.0 6.2 0.05 (1 1) Meat 3.0 0.6 [(BONE, 1)] "meow" 0.0 false;
    CROW "crow" [0.20 0.26 0.36] 4.0 1.2 6.0 0.0 (2 6) Any 0.0 0.3 [(FEATHER, 1)] "crow" 3.5 false;
    SHEPHERD "shepherd" [1.30 4.60 1.30] 420.0 1.9 4.4 1.0 (1 1) Count 26.0 2.6 [(SCRAP, 9), (GEAR, 4), (MARROW, 3), (CELL, 1)] "groan" 0.0 true;
    HOUND "thresher" [0.70 1.10 1.70] 130.0 1.6 7.6 1.0 (1 3) Count 24.0 1.5 [(SCRAP, 4), (GEAR, 2), (SPRING, 2), (MARROW, 1)] "servo" 0.0 true;
    COUNTER "counter" [0.60 0.60 0.60] 40.0 1.6 4.2 0.3 (1 1) Count 0.0 0.5 [(CELL, 1), (BOARD, 1), (NERVE, 1)] "servo" 6.5 true;
    SUTURE "suture" [1.10 1.35 1.10] 160.0 1.1 4.6 0.9 (1 2) Count 20.0 1.9 [(SCRAP, 4), (SPRING, 4), (MARROW, 2)] "servo" 0.0 true;
}
pub fn kind(k: u8) -> &'static Kind {
    &KINDS[(k as usize).min(KINDS.len() - 1)]
}

/// What it is set on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Urge {
    #[default]
    Graze,
    Roam,
    Flee(Vec3),
    Hunt(Id),
    Sleep,
    Heel(Id),
    /// a machine going home with what it came for
    Haul,
    /// sweeping a street with its light
    Scan,
    Dead,
    /// goaded: that way, and it does not ask why
    Driven(Vec3),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Creature {
    pub id: Id,
    pub kind: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub urge: Urge,
    pub home: Vec3,
    pub pack: u32,
    pub owner: Id,
    /// 0 has never seen you .. 1 would follow you anywhere
    pub trust: f32,
    pub genes: Genome,
    pub born: f64,
    pub name: String,
    /// fullness, 1 lately fed
    pub fed: f32,
    /// due to give birth, and by whom
    pub young: Option<(f64, Genome)>,
    #[serde(skip)]
    pub vel: Vec3,
    #[serde(skip)]
    pub coat: Option<Arc<Coat>>,
    #[serde(skip)]
    pub touch: Touch,
    #[serde(skip)]
    pub t: f32,
    #[serde(skip)]
    pub cool: f32,
    #[serde(skip)]
    pub stun: f32,
    #[serde(skip)]
    pub goal: Option<Vec3>,
    #[serde(skip)]
    pub look: Vec3,
    /// whoever it has hold of
    #[serde(skip)]
    pub grab: Id,
    /// 1 at the moment of a blow, falling
    #[serde(skip)]
    pub strike: f32,
    /// how far it keeps to its pen; below nought it follows its owner about
    pub pen: f32,
    /// what it is harnessed to, if anything: it goes where that goes
    #[serde(default, skip_serializing_if = "loose")]
    pub hitch: u32,
}
fn loose(h: &u32) -> bool {
    *h == 0
}
impl Creature {
    /// Stands in the herd's list while the real one is thinking.
    fn nothing() -> Creature {
        Creature {
            id: 0, kind: 0, pos: Vec3::ZERO, yaw: 0.0, hp: 0.0, urge: Urge::Dead, home: Vec3::ZERO, pack: 0, owner: 0, trust: 0.0, genes: Genome { mat: vec![], pat: vec![], dev: 0, male: false, mt: 0, y: 0 }, born: 0.0, name: String::new(),
            fed: 0.0, young: None, vel: Vec3::ZERO, coat: None, touch: Touch::default(), t: 0.0, cool: 0.0, stun: 0.0, goal: None, look: Vec3::ZERO, grab: 0, strike: 0.0, pen: 0.0, hitch: 0,
        }
    }
    pub fn kind(&self) -> &'static Kind {
        kind(self.kind)
    }
    pub fn alive(&self) -> bool {
        self.urge != Urge::Dead
    }
    /// 0.3 newborn .. 1 grown, in a tenth of a year.
    pub fn grown(&self, now: f64) -> f32 {
        if self.kind().machine { 1.0 } else { (0.35 + ((now - self.born) / (DAY * 5.0)) as f32 * 0.65).clamp(0.35, 1.0) }
    }
    pub fn coat(&mut self) -> Arc<Coat> {
        self.coat.get_or_insert_with(|| Arc::new(Coat::of(&self.genes))).clone()
    }
    pub fn size(&mut self, now: f64) -> f32 {
        let c = if self.kind().machine { 1.0 } else { self.coat().size };
        c * self.grown(now)
    }
}

/// One animal as the screen needs it.
#[derive(Clone, Debug)]
pub struct Shape {
    pub id: Id,
    pub kind: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub look: Vec3,
    pub size: f32,
    pub coat: Arc<Coat>,
    pub male: bool,
    pub urge: Urge,
    pub strike: f32,
    pub stun: f32,
    pub hp: f32,
    pub grab: Id,
}

/// Who lives where, by day and by night.
fn wild(b: Biome, night: bool, r: &mut Rng) -> Option<u8> {
    let v: &[(u8, f32)] = match b {
        Biome::Meadow | Biome::Lavender => &[(RABBIT, 3.0), (DEER, 2.0), (FOX, 0.8), (CROW, 1.2), (HORSE, 0.3)],
        Biome::Oakwood | Biome::Birchwood | Biome::MapleWood | Biome::CherryGrove => &[(DEER, 2.6), (BOAR, 1.4), (RABBIT, 1.6), (FOX, 1.0), (WOLF, 0.5), (BEAR, 0.25), (CROW, 0.8)],
        Biome::Darkwood => &[(WOLF, 1.6), (BOAR, 1.4), (DEER, 1.2), (BEAR, 0.7), (CROW, 1.4)],
        Biome::Taiga | Biome::SnowTaiga | Biome::Tundra => &[(WOLF, 1.6), (DEER, 2.0), (RABBIT, 1.2), (BEAR, 0.7), (FOX, 0.8)],
        Biome::Steppe | Biome::Badlands => &[(HORSE, 1.2), (GOAT, 1.4), (RABBIT, 1.4), (WOLF, 0.6), (CROW, 0.8)],
        Biome::Alpine | Biome::Peaks => &[(GOAT, 3.0), (WOLF, 0.5), (CROW, 0.6)],
        Biome::Marsh => &[(BOAR, 1.4), (CROW, 2.0), (FOX, 0.6)],
        Biome::Blight => &[(CROW, 2.0), (HOUND, 0.8), (COUNTER, 0.8)],
        _ => &[(CROW, 1.0), (RABBIT, 0.6)],
    };
    let w: Vec<f32> = v.iter().map(|(k, w)| w * match (kind(*k).diet, night) { (Diet::Meat, true) => 1.8, (Diet::Meat, false) => 0.45, (Diet::Grass, true) => 0.5, _ => 1.0 }).collect();
    Some(v[r.weighted(&w)].0)
}

impl Stage {
    pub fn beast(&self, id: Id) -> Option<&Creature> {
        self.herd.iter().find(|c| c.id == id)
    }
    pub fn beast_mut(&mut self, id: Id) -> Option<&mut Creature> {
        self.herd.iter_mut().find(|c| c.id == id)
    }

    pub fn spawn(&mut self, k: u8, pos: Vec3, seed: u64) -> Id {
        self.next_beast += 1;
        let id = BEAST0 + self.next_beast;
        let mut r = Rng::new(seed ^ 0xBEA57);
        let male = r.chance(0.5);
        let genes = Genome::founder(&BEAST, &Population::default(), male, &mut r);
        let q = kind(k);
        let c = Creature {
            id, kind: k, pos, yaw: r.range(-3.1, 3.1), hp: q.hp, urge: if q.machine { Urge::Scan } else { Urge::Graze }, home: pos, pack: seed as u32 | 1, owner: 0, trust: 0.0, genes,
            born: self.soc.clock.t - r.range(4.0, 160.0) as f64 * DAY, name: String::new(), fed: r.range(0.4, 1.0), young: None, vel: Vec3::ZERO, coat: None, touch: Touch::default(), t: r.range(0.0, 4.0), cool: 0.0, stun: 0.0,
            goal: None, look: pos + Vec3::Y, grab: 0, strike: 0.0, pen: 0.0, hitch: 0,
        };
        self.herd.push(c);
        id
    }

    /// Fill the country round the player, and let what is far behind go.
    pub fn stock(&mut self) {
        let c = self.you.pos;
        let now = self.soc.clock.t;
        let night = self.soc.clock.is_night();
        let far = |p: Vec3| (p.x - c.x).hypot(p.z - c.z);
        self.herd.retain(|b| b.owner == PLAYER || far(b.pos) < 128.0 && (b.alive() && b.hitch == 0 || b.hitch != 0 && self.soc.fleet.get(b.hitch).is_some_and(|v| v.team.contains(&b.id)) || !b.alive() && b.t < 240.0));
        let here: rustc_hash::FxHashSet<Id> = self.herd.iter().map(|b| b.id).collect();
        self.pens.retain(|_, v| {
            v.retain(|i| here.contains(i));
            !v.is_empty()
        });
        self.cells.retain(|k| ((k.0 as f32 + 0.5) * 48.0 - c.x).abs() < 170.0 && ((k.1 as f32 + 0.5) * 48.0 - c.z).abs() < 170.0);
        let store = self.store.clone();
        let land = self.soc.land.clone();
        // ---- the wild, cell by cell
        if self.herd.iter().filter(|b| b.owner == 0 && b.pen == 0.0).count() < 26 {
            let (cx, cz) = ((c.x / 48.0).floor() as i32, (c.z / 48.0).floor() as i32);
            for dz in -2..=2 {
                for dx in -2..=2 {
                    let k = (cx + dx, cz + dz);
                    if self.cells.contains(&k) {
                        continue;
                    }
                    let (x, z) = ((k.0 as f32 + 0.5) * 48.0, (k.1 as f32 + 0.5) * 48.0);
                    let d = (x - c.x).hypot(z - c.z);
                    if d < 34.0 || !store.loaded(x as i32, z as i32) {
                        continue;
                    }
                    self.cells.insert(k);
                    // the same cell holds different company from one day to the next
                    let mut r = Rng::new(hash(self.soc.seed, &[k.0 as i64, k.1 as i64, (now / DAY) as i64, night as i64]));
                    if land.town_at(x as i32, z as i32).is_some() || !r.chance(0.42) {
                        continue;
                    }
                    let b = land.map.biome_at(x, z);
                    let Some(what) = wild(b, night, &mut r) else { continue };
                    let n = r.int(kind(what).herd.0, kind(what).herd.1);
                    let seed = r.next_u64();
                    for i in 0..n {
                        let at = Vec3::new(x + r.range(-9.0, 9.0), 0.0, z + r.range(-9.0, 9.0));
                        if let Some(at) = self.turf(at) {
                            let id = self.spawn(what, at, hash(seed, &[i as i64]));
                            if let Some(b) = self.beast_mut(id) {
                                b.pack = seed as u32 | 1;
                            }
                        }
                    }
                }
            }
        }
        // ---- farms, and the machines about their own houses
        let Some(t) = land.towns.iter().find(|t| (t.x0 + t.n / 2 - c.x as i32).abs() < t.radius as i32 + 130 && (t.z0 + t.n / 2 - c.z as i32).abs() < t.radius as i32 + 130) else { return };
        for (li, l) in t.lots.iter().enumerate() {
            let k = (t.place, li as u16);
            let (w, d) = l.stand.span();
            let mid = Vec3::new(l.stand.x as f32 + w as f32 * 0.5, l.stand.y as f32 + 1.0, l.stand.z as f32 + d as f32 * 0.5);
            if self.pens.contains_key(&k) || far(mid) > 96.0 || !store.loaded(mid.x as i32, mid.z as i32) || !land.stands(k) {
                continue;
            }
            let mut r = Rng::new(hash(self.soc.seed, &[t.place as i64, li as i64, 0xFA2]));
            let list: &[u8] = match crate::civ::arch::kin(l.order.arch) {
                BARN | PASTURE => [&[COW][..], &[SHEEP], &[SHEEP], &[GOAT], &[PIG]][r.below(5)],
                COOP => &[HEN],
                STABLE => &[HORSE],
                FARMHOUSE => &[HEN, DOG],
                FIELD | ORCHARD if r.chance(0.4) => &[CROW],
                _ if t.kind == Size::Works => &[SUTURE],
                _ => continue,
            };
            let mut ids = vec![];
            for what in list {
                let q = kind(*what);
                let gone = self.soc.culled.get(&k).copied().unwrap_or(0) as i32;
                let n = (r.int(q.herd.0, q.herd.1) - gone).max(0);
                for i in 0..n {
                    let at = mid + Vec3::new(r.range(-0.36, 0.36) * w as f32, 0.0, r.range(-0.36, 0.36) * d as f32);
                    let Some(at) = self.space.beside(&store, at, 3, |q| (q - at).length()) else { continue };
                    let id = self.spawn(*what, at, hash(self.soc.seed, &[t.place as i64, li as i64, i as i64, *what as i64]));
                    let owner = self.soc.lots.get(&k).map_or(0, |f| f.owner);
                    if let Some(b) = self.beast_mut(id) {
                        b.owner = owner;
                        b.home = mid;
                        b.pen = (w.min(d) as f32 * 0.42).max(4.0);
                    }
                    ids.push(id);
                }
            }
            if ids.is_empty() {
                // remember that there is nobody home, so as not to ask again at once
                ids.push(0);
            }
            self.pens.insert(k, ids);
        }
        // ---- a dog or a cat beside whoever keeps one
        let folk: Vec<(Id, Vec3)> = self.live.iter().flatten().map(|a| (a.id, a.pos)).collect();
        for (id, at) in folk {
            let h = hash01(self.soc.seed ^ 0xCA7, &[id as i64]);
            if h > 0.07 || self.herd.iter().any(|b| b.owner == id && b.pen < 0.0) || !self.soc.p(id).adult(&self.soc.clock) || self.soc.p(id).role == Role::Stock {
                continue;
            }
            let pet = self.spawn(if h < 0.045 { DOG } else { CAT }, at + Vec3::X * 0.6, hash(self.soc.seed, &[id as i64, 0xD06]));
            if let Some(b) = self.beast_mut(pet) {
                b.owner = id;
                b.pen = -1.0;
                b.urge = Urge::Heel(id);
            }
        }
    }

    /// The top of the ground at a place, if a body could stand there.
    fn turf(&mut self, at: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        let s = self.space.spans(&store, at.x.floor() as i32 >> 5, at.z.floor() as i32 >> 5)?;
        let s = s.at(at.x.floor() as i32, at.z.floor() as i32).iter().filter(|s| s.clear >= 13 && s.flags & space::DEEP == 0).max_by(|a, b| a.height().total_cmp(&b.height()))?;
        Some(Vec3::new(at.x, s.height(), at.z))
    }

    /// A step in the life of everything on four legs, or more, or none.
    pub fn roam(&mut self, dt: f32) {
        self.stock_t -= dt;
        if self.stock_t <= 0.0 {
            self.stock_t = 1.5;
            if self.you.here {
                self.stock();
            }
            self.breed();
        }
        self.raiders(dt);
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let mut sol = Solid::default();
        let now = self.soc.clock.t;
        let night = self.soc.clock.is_night();
        for i in 0..self.herd.len() {
            let mut c = std::mem::replace(&mut self.herd[i], Creature::nothing());
            self.creature(&mut c, i, dt, now, night, &mut r, &mut sol);
            self.herd[i] = c;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn creature(&mut self, c: &mut Creature, ix: usize, dt: f32, now: f64, night: bool, r: &mut Reader, sol: &mut Solid) {
        let q = c.kind();
        c.t += dt;
        c.cool = (c.cool - dt).max(0.0);
        c.stun = (c.stun - dt).max(0.0);
        c.strike = (c.strike - dt * 3.0).max(0.0);
        c.fed = (c.fed - dt * self.soc.pace / (60.0 * 40.0)).max(0.0);
        let size = c.size(now);
        let tick = (self.time * 20.0) as u32 + ix as u32;
        let mut want = Vec3::ZERO;
        let mut speed = 0.0;
        if c.hitch != 0 && c.alive() {
            // between the shafts there is nowhere to go but where the cart goes
            let up = Vec3::Y * q.size[1] * size * if c.vel.length_squared() > 0.3 { 0.75 } else { 0.55 };
            c.look = c.pos + dir_of(c.yaw + (self.time * 0.31 + c.id as f32).sin() * 0.4) * 3.0 + up;
            c.urge = if c.vel.length_squared() > 0.3 { Urge::Roam } else { Urge::Graze };
            if self.soc.fleet.get(c.hitch).is_none_or(|v| v.m.asleep) {
                c.vel = Vec3::ZERO;
            }
            return;
        }
        if c.alive() && c.stun <= 0.0 {
            if tick % 6 == 0 {
                self.instinct(c, night);
            }
            let mut rng = Rng::new(hash(c.id as u64, &[tick as i64]));
            let eye = c.pos + Vec3::Y * q.size[1] * size * 0.8;
            match c.urge {
                Urge::Dead => {}
                Urge::Sleep => c.look = c.pos + dir_of(c.yaw) + Vec3::Y * 0.1,
                Urge::Graze | Urge::Scan => {
                    let down = if q.machine { -2.0 } else { -q.size[1] * 0.7 };
                    if q.machine {
                        // the light goes back and forth along the street
                        let a = c.yaw + (self.time * 0.7 + c.id as f32).sin() * 0.9;
                        c.look = eye + dir_of(a) * 6.0 + Vec3::Y * (down - 3.0);
                    } else {
                        c.look = eye + dir_of(c.yaw + (self.time * 0.4 + c.id as f32).sin() * 0.5) * 0.9 + Vec3::Y * down;
                    }
                    if rng.chance(dt * if q.machine { 0.30 } else { 0.12 }) {
                        let reach = if c.pen > 0.0 { c.pen } else if q.machine { 26.0 } else { 13.0 };
                        let a = rng.range(0.0, std::f32::consts::TAU);
                        let mid = if c.pen > 0.0 || q.machine { c.home } else { c.pos };
                        c.goal = Some(mid + Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(0.3, 1.0) * reach);
                        if !q.machine {
                            c.urge = Urge::Roam;
                        }
                    }
                    if let Some(to) = c.goal.filter(|_| q.machine) {
                        let d = to - c.pos;
                        if d.x.hypot(d.z) < 1.5 { c.goal = None } else { (want, speed) = (d, q.walk) }
                    }
                }
                Urge::Roam => match c.goal {
                    Some(to) => {
                        let d = to - c.pos;
                        c.look = eye + d.normalize_or_zero() * 3.0;
                        if d.x.hypot(d.z) < 1.0 || c.t > 14.0 {
                            c.goal = None;
                            c.urge = Urge::Graze;
                        } else {
                            (want, speed) = (d, q.walk);
                        }
                    }
                    None => c.urge = Urge::Graze,
                },
                Urge::Driven(way) => {
                    // a jump, a few steps at a run, and then on at a trot until it has forgotten why
                    if c.t >= 0.0 {
                        let a = (c.id as f32 * 1.7 + self.time * 0.6).sin() * 0.25;
                        (want, speed) = (glam::Quat::from_rotation_y(a) * way, if c.t < 0.7 { q.run } else { q.walk * 2.2 });
                        c.look = eye + way * 3.0;
                    }
                    if c.t > 5.0 {
                        c.urge = Urge::Graze;
                        // and here it stays
                        c.home = c.pos;
                    }
                }
                Urge::Flee(from) => {
                    let d = c.pos - from;
                    (want, speed) = (d + dir_of(c.yaw) * 0.5, q.run);
                    c.look = eye + d.normalize_or_zero() * 4.0;
                    if c.t > 5.0 || d.x.hypot(d.z) > 34.0 {
                        c.urge = Urge::Graze;
                        c.home = c.pos;
                    }
                }
                Urge::Hunt(prey) => match self.target(prey) {
                    None => c.urge = Urge::Roam,
                    Some((at, vel, tall)) => {
                        let d = at + vel * 0.3 - c.pos;
                        let flat = d.x.hypot(d.z);
                        c.look = at + Vec3::Y * tall * 0.7;
                        if flat > 46.0 || c.t > 40.0 && !q.machine {
                            c.urge = Urge::Roam;
                        } else if flat > (q.reach + q.size[2] * 0.4 * size).max(0.9) {
                            // wolves come round the side
                            let side = Vec3::new(-d.z, 0.0, d.x) * if c.id % 2 == 0 { 0.35 } else { -0.35 };
                            (want, speed) = (d + if q.herd.1 > 2 && flat > 5.0 { side } else { Vec3::ZERO }, q.run);
                        } else if c.cool <= 0.0 {
                            self.bite(c, prey, d.normalize_or_zero());
                        } else {
                            want = d;
                            speed = 0.02;
                        }
                    }
                },
                Urge::Heel(who) => match self.target(who) {
                    None => c.urge = Urge::Roam,
                    Some((at, vel, tall)) => {
                        let d = at - c.pos;
                        let flat = d.x.hypot(d.z);
                        c.look = at + Vec3::Y * tall * 0.9;
                        if flat > 40.0 && who == PLAYER {
                            // nothing loyal is ever left behind for good
                            if let Some(p) = self.turf(at - vel.normalize_or(Vec3::X) * 6.0) {
                                c.pos = p;
                            }
                        } else if flat > 2.3 {
                            (want, speed) = (d, if flat > 6.0 { q.run * 0.8 } else { (vel.length() + 0.6).max(q.walk) });
                        }
                    }
                },
                Urge::Haul => {
                    let d = c.home - c.pos;
                    c.look = eye + d.normalize_or_zero() * 5.0;
                    (want, speed) = (d, q.walk * 1.5);
                }
            }
        }
        // ---- together, but not on top of one another
        if speed > 0.0 && c.alive() {
            let (mut near, mut mid, mut n, mut off) = (Vec3::ZERO, Vec3::ZERO, 0.0f32, Vec3::ZERO);
            for o in self.herd.iter().filter(|o| o.id != c.id && o.id != 0 && o.alive()) {
                let d = c.pos - o.pos;
                let l = d.x.hypot(d.z);
                if l < q.size[2] * size * 1.1 && l > 0.01 {
                    off += Vec3::new(d.x, 0.0, d.z) / (l * l);
                }
                if o.pack == c.pack && l < 24.0 {
                    near += o.vel;
                    mid += o.pos;
                    n += 1.0;
                }
            }
            let mut w = Vec3::new(want.x, 0.0, want.z).normalize_or_zero();
            if n > 0.0 && !matches!(c.urge, Urge::Hunt(_) | Urge::Heel(_)) {
                w += (mid / n - c.pos).normalize_or_zero() * 0.25 + (near / n).normalize_or_zero() * 0.45;
            }
            w += off * 0.8;
            want = Vec3::new(w.x, 0.0, w.z).normalize_or_zero();
        }
        // ---- feet
        let k = Bulk { r: (q.size[0] * 0.5 * size).clamp(0.12, 0.55), h: (q.size[1] * size).min(if q.size[1] > 3.0 { 1.9 } else { 9.0 }) };
        if q.fly > 0.0 && c.alive() {
            let g = self.turf(c.pos).map_or(c.pos.y - q.fly, |p| p.y);
            let high = if matches!(c.urge, Urge::Graze) && !q.machine { 0.0 } else { q.fly } + (self.time * 0.9 + c.id as f32).sin() * 0.25;
            let up = ((g + high - c.pos.y) * 1.6).clamp(-4.0, 4.0);
            let v = want * speed;
            c.vel += (Vec3::new(v.x, up, v.z) - c.vel) * (dt * 3.0).min(1.0);
            c.pos += c.vel * dt;
        } else {
            let grip = if c.touch.ground { 9.0 } else { 1.5 };
            let v = want * speed * if c.stun > 0.0 { 0.0 } else { 1.0 };
            c.vel.x += (v.x - c.vel.x) * (dt * grip).min(1.0);
            c.vel.z += (v.z - c.vel.z) * (dt * grip).min(1.0);
            c.vel.y -= 20.0 * dt;
            if c.touch.water > 0.4 {
                c.vel.y += 26.0 * dt;
                c.vel.y *= 0.9;
            }
            // over a wall or up a bank rather than along it for ever
            if c.touch.wall.length_squared() > 0.1 && c.touch.ground && speed > 0.1 {
                c.vel.y = if q.size[1] > 0.7 { 7.2 } else { 6.0 };
            }
            let m = Vec3::splat(k.r + 0.4) + c.vel.abs() * dt;
            let spans = self.space.spans(&self.store.clone(), c.pos.x.floor() as i32 >> 5, c.pos.z.floor() as i32 >> 5);
            sol.gather(r, spans.as_ref(), c.pos - m, c.pos + m + Vec3::Y * k.h);
            c.touch = space::slide(sol, r, &mut c.pos, &mut c.vel, k, dt, if q.size[1] > 3.0 { 1.6 } else { 0.62 });
        }
        if want.length_squared() > 0.01 {
            let t = wrap(yaw_of(want) - c.yaw);
            c.yaw = wrap(c.yaw + t * (dt * if speed > q.walk * 1.2 { 7.0 } else { 3.5 }).min(1.0));
        }
        // ---- what is held goes along
        if c.grab != 0 {
            let at = c.pos + Vec3::Y * (q.size[1] * 0.42) + dir_of(c.yaw) * 1.0;
            let away = self.soc.land.town_at(c.pos.x as i32, c.pos.z as i32).is_none();
            let who = c.grab;
            if who == PLAYER {
                self.events.push(Event::Carried { at });
                // it counts what moves
                if self.keep.still > 5.0 && self.rng.chance(dt * 0.22) {
                    (c.grab, c.urge, c.stun, c.t) = (0, Urge::Scan, 1.5, 0.0);
                    (self.keep.still, self.keep.spared) = (0.0, 40.0);
                    self.toast(Tone::Omen, "It has lost count of you. It sets you down.");
                }
            } else if let Some(a) = self.get_mut(who) {
                a.pos = at;
                a.vel = Vec3::ZERO;
            } else {
                c.grab = 0;
            }
            let gone = c.urge == Urge::Haul && ((c.home - c.pos).length() < 6.0 || away && c.t > 25.0);
            if gone && c.grab != 0 {
                c.grab = 0;
                self.carried_off(who);
                c.urge = Urge::Scan;
            }
        }
        // a voice now and then
        if c.alive() && !q.call.is_empty() && hash01(c.id as u64, &[tick as i64, 7]) < dt * if matches!(c.urge, Urge::Hunt(_)) { 0.5 } else { 0.035 } {
            self.events.push(Event::Sound { name: q.call, at: c.pos + Vec3::Y * q.size[1] * 0.8, loud: if q.machine { 0.8 } else { 0.45 } });
        }
    }

    /// Where something is, how it is moving and how tall it stands: person or beast.
    fn target(&self, id: Id) -> Option<(Vec3, Vec3, f32)> {
        if is_beast(id) {
            return self.beast(id).filter(|c| c.alive()).map(|c| (c.pos, c.vel, c.kind().size[1]));
        }
        if id == PLAYER {
            return (self.you.here && self.soc.p(PLAYER).alive()).then_some((self.you.pos, self.you.vel, self.you.tall));
        }
        self.get(id).filter(|_| self.soc.p(id).alive()).map(|a| (a.pos, a.vel, a.tall))
    }

    /// What it notices, and what that makes it want.
    fn instinct(&mut self, c: &mut Creature, night: bool) {
        let q = c.kind();
        if matches!(c.urge, Urge::Haul | Urge::Driven(_)) {
            return;
        }
        let me = c.pos;
        let tame = c.coat().tame;
        let mut prey: Option<(f32, Id)> = None;
        let mut fear: Option<(f32, Vec3)> = None;
        let grown = |st: &Stage, id: Id| st.soc.p(id).adult(&st.soc.clock);
        for s in self.near(me, if q.machine { 38.0 } else { 20.0 }).filter(|s| s.id != c.id) {
            let d = (s.pos - me).length();
            // stillness, and going low, are both a kind of invisibility
            let seen = d < 5.0 || s.vel.length() > 0.3 || q.machine;
            let hid = if s.sneak { 0.45 } else { 1.0 } * if s.vel.length() < 0.2 { 0.6 } else { 1.0 };
            match s.kind {
                Being::Person | Being::You => {
                    if q.machine {
                        // it takes nobody under age, and nobody behind a wall
                        let fit = !s.down && (if s.id == PLAYER { self.keep.spared <= 0.0 } else { grown(self, s.id) }) && self.soc.p(s.id).role != Role::Stock;
                        let v = d / hid / if s.foe != 0 { 1.6 } else { 1.0 };
                        if fit && v < 34.0 && (d < 9.0 || self.outside(s.pos)) && prey.is_none_or(|p| v < p.0) {
                            prey = Some((v, s.id));
                        }
                    } else if s.id != c.owner {
                        let calm = if s.id == PLAYER { c.trust } else if c.owner != 0 { 0.8 } else { 0.0 } + tame * 0.3;
                        let edge = (3.0 + s.vel.length() * 2.2) * (1.0 - calm).max(0.0) * hid;
                        if c.pen <= 0.0 && seen && d < edge * 2.2 && q.bold < 0.4 && fear.is_none_or(|f| d < f.0) {
                            fear = Some((d, s.pos));
                        }
                        if q.bold > 0.6 && c.owner == 0 && c.fed < 0.55 + if night { 0.25 } else { 0.0 } && d < 17.0 * hid && self.outside(s.pos) && grown(self, s.id) && prey.is_none_or(|p| d < p.0) {
                            prey = Some((d, s.id));
                        }
                    }
                }
                Being::Machine if !q.machine => fear = Some((0.0, s.pos)),
                Being::Beast if !q.machine => {
                    let o = self.beast(s.id).map(|o| (o.kind, o.owner));
                    if let Some((ok, owner)) = o {
                        let k = kind(ok);
                        if q.diet == Diet::Meat && c.owner == 0 && c.fed < 0.6 && k.size[1] < q.size[1] * 1.9 && k.diet != Diet::Meat && k.bold < 0.5 && prey.is_none_or(|p| d < p.0) {
                            prey = Some((d, s.id));
                        }
                        if k.diet == Diet::Meat && owner == 0 && k.bold > q.bold && k.size[1] > q.size[1] * 0.45 && d < 13.0 {
                            fear = Some((d, s.pos));
                        }
                    }
                }
                _ => {}
            }
        }
        if q.kind_is(COUNTER) {
            // it does not touch anybody. It counts, and tells the others.
            if let Some((_, id)) = prey {
                if let Some((at, ..)) = self.target(id) {
                    c.goal = Some(at);
                    c.look = at + Vec3::Y;
                    if c.cool <= 0.0 {
                        c.cool = 6.0;
                        self.events.push(Event::Sound { name: "servo", at: c.pos, loud: 0.9 });
                        for o in self.herd.iter_mut().filter(|o| o.id != 0 && o.kind().machine && o.kind != COUNTER && o.grab == 0 && (o.pos - at).length() < 80.0 && !matches!(o.urge, Urge::Dead | Urge::Haul)) {
                            o.urge = Urge::Hunt(id);
                            o.t = 0.0;
                        }
                    }
                }
            }
            return;
        }
        if let Urge::Hunt(h) = c.urge {
            if self.target(h).is_some() && (q.machine || c.hp > q.hp * 0.3) {
                return;
            }
        }
        if !q.machine && c.hp < q.hp * 0.35 {
            c.urge = Urge::Flee(self.you.pos);
            return;
        }
        if let Some((_, from)) = fear {
            if !matches!(c.urge, Urge::Flee(_)) {
                c.t = 0.0;
                c.urge = Urge::Flee(from);
                // one bolts, all bolt
                for o in self.herd.iter_mut().filter(|o| o.pack == c.pack && o.id != 0 && (o.pos - me).length() < 16.0 && o.alive() && o.owner == 0) {
                    o.urge = Urge::Flee(from);
                    o.t = 0.0;
                }
            }
            return;
        }
        if let Some((_, id)) = prey {
            c.t = 0.0;
            c.urge = Urge::Hunt(id);
            return;
        }
        if c.owner != 0 && c.pen < 0.0 || c.owner == PLAYER {
            if !matches!(c.urge, Urge::Heel(_) | Urge::Sleep) || c.t > 30.0 {
                c.urge = Urge::Heel(c.owner);
                c.t = 0.0;
            }
        } else if night != matches!(q.diet, Diet::Meat) && !q.machine && matches!(c.urge, Urge::Graze) && c.t > 20.0 {
            c.urge = Urge::Sleep;
            c.t = 0.0;
        } else if c.urge == Urge::Sleep && c.t > 25.0 && night == matches!(q.diet, Diet::Meat) {
            c.urge = Urge::Graze;
        } else if q.diet == Diet::Grass && matches!(c.urge, Urge::Graze) {
            c.fed = (c.fed + 0.004).min(1.0);
        }
    }
    fn outside(&self, at: Vec3) -> bool {
        self.store.light(at.x.floor() as i32, (at.y + 1.0) as i32, at.z.floor() as i32) >> 12 > 9
    }

    /// Teeth, tusks, or something that was once a farm implement.
    fn bite(&mut self, c: &mut Creature, prey: Id, dir: Vec3) {
        let q = c.kind();
        c.strike = 1.0;
        c.cool = if q.machine { 1.5 } else { 1.1 };
        self.events.push(Event::Sound { name: if q.machine { "slash" } else { "flesh" }, at: c.pos + Vec3::Y * q.size[1] * 0.6, loud: 0.8 });
        if is_beast(prey) {
            let dead = self.hurt_beast(prey, c.id, q.harm, dir);
            if dead {
                c.fed = 1.0;
                c.urge = Urge::Graze;
                c.t = 0.0;
            }
            return;
        }
        if q.kind_is(SHEPHERD) && c.grab == 0 {
            // it did not come to hurt anybody
            let grown = self.soc.p(prey).adult(&self.soc.clock);
            if grown && self.rng.chance(0.55) {
                self.take_hold(c, prey);
                return;
            }
        }
        let arm = Arm { how: if q.machine { How::Edge } else { How::Point }, damage: q.harm, reach: q.reach, pace: 1.0, noise: 6.0, ..Arm::BARE };
        let h = (q.size[1] * 0.6 / self.target(prey).map_or(1.7, |t| t.2)).clamp(0.12, 0.9);
        let side = self.rng.range(-0.7, 0.7);
        self.wound(prey, c.id, h, side, &arm, 1.0, dir);
        if !self.soc.p(prey).alive() || !self.soc.p(prey).body.conscious() {
            c.fed = 1.0;
            c.urge = if q.machine { Urge::Scan } else { Urge::Graze };
        }
    }

    fn take_hold(&mut self, c: &mut Creature, who: Id) {
        c.grab = who;
        self.pluck(who);
        c.urge = Urge::Haul;
        c.t = 0.0;
        self.events.push(Event::Sound { name: "groan", at: c.pos + Vec3::Y * 3.0, loud: 1.0 });
        if who == PLAYER {
            self.toast(Tone::Harm, "It has you. Fight it, or be very still.");
            return;
        }
        if let Some(a) = self.get_mut(who) {
            a.halt();
            a.plan.clear();
            a.chat = None;
            a.bound = Bound::Hung;
            a.stance = crate::anim::Stance::Hang;
            a.feel("fear", 1.0);
            a.react = React::None;
        }
        self.events.push(Event::Sound { name: "scream", at: c.pos + Vec3::Y * 2.0, loud: 1.0 });
        self.noises.push(Noise { at: c.pos, loud: 34.0, by: c.id, dire: true, plea: Plea::None });
    }

    /// Gone over the hill with it.
    fn carried_off(&mut self, who: Id) {
        let at = self.you.pos;
        let places = &self.soc.land.history.places;
        let Some(works) = places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()).min_by_key(|p| ((p.x as f32 - at.x).hypot(p.z as f32 - at.z)) as i32).map(|p| p.id) else { return };
        if who == PLAYER {
            self.events.push(Event::Taken { works });
            return;
        }
        self.soc.live.remove(&who);
        if let Some(i) = self.at.remove(&who) {
            self.live[i] = None;
        }
        self.soc.seize(who, works);
        let name = self.soc.p(who).name();
        self.toast(Tone::Harm, format!("{name} has been taken."));
    }

    /// Current that was made for hides: it hurts, and it says which way to go. The rest of them take the hint.
    /// True if that is all that comes of it.
    pub(super) fn goad(&mut self, id: Id, by: Id, arm: &Arm, dir: Vec3) -> bool {
        if arm.how != How::Shock || !matches!(arm.class(), Some(Class::Stick | Class::Prod | Class::Baton)) {
            return false;
        }
        let Some((q, pos, hitch, owner)) = self.beast(id).filter(|c| c.alive()).map(|c| (c.kind(), c.pos, c.hitch, c.owner)) else { return false };
        if q.machine {
            // whatever one of them has hold of, it lets go of
            let held = self.beast_mut(id).map_or(0, |c| std::mem::take(&mut c.grab));
            if held != 0 {
                self.set_down(held);
            }
            return false;
        }
        if q.bold > 0.3 && owner == 0 {
            return false;
        }
        let way = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::NEG_Z);
        let at = pos + Vec3::Y * q.size[1] * 0.55;
        if let Some(c) = self.beast_mut(id) {
            c.hp = (c.hp - 0.8).max(1.0);
            c.trust = (c.trust - 0.03).max(0.0);
            (c.stun, c.t, c.goal) = (0.22, 0.0, None);
            c.vel.y = 2.6;
            if hitch != 0 {
                // between the shafts it can only pull
                c.vel += way * 1.5;
            } else {
                c.urge = Urge::Driven(way);
            }
        }
        self.events.push(Event::Sound { name: q.call, at, loud: 1.0 });
        let k = self.beast(id).map_or(0, |c| c.kind);
        for c in &mut self.herd {
            let d = (c.pos - pos).length();
            if c.id != id && c.kind == k && c.alive() && c.hitch == 0 && d < 9.0 {
                // (one after another, as such news travels)
                c.urge = Urge::Driven(glam::Quat::from_rotation_y((c.id as f32 * 2.1).sin() * 0.3) * way);
                (c.t, c.goal) = (-0.12 * d, None);
            }
        }
        if by > 0 && !is_beast(by) {
            self.soc.p_mut(by).practise(Skill::Animals, 0.3);
        }
        if by == PLAYER && self.tells(id, by, 0.3) {
            let n = self.called(id).0;
            self.toast(Tone::Harm, format!("You goad {n}."));
        }
        true
    }

    /// Harm done to something that is not a person. True if that was the end of it.
    pub fn hurt_beast(&mut self, id: Id, by: Id, harm: f32, dir: Vec3) -> bool {
        let Some(i) = self.herd.iter().position(|c| c.id == id) else { return false };
        let c = &mut self.herd[i];
        if !c.alive() {
            return false;
        }
        let q = c.kind();
        c.hp -= harm;
        c.vel += dir * (harm * 1.4 / q.hp.sqrt()).min(5.0);
        let at = c.pos + Vec3::Y * q.size[1] * 0.55;
        self.events.push(if q.machine { Event::Spark { at } } else { Event::Blood { at, dir, amount: (harm / 40.0).min(1.0) } });
        let mut dropped = 0;
        if by == PLAYER && self.tells(id, by, 0.3) {
            let n = self.called(id).0;
            self.toast(Tone::Harm, format!("You hit {n}."));
        }
        let c = &mut self.herd[i];
        // enough of that and it lets go
        if c.grab != 0 && (harm > 30.0 || c.hp < q.hp * 0.55) {
            dropped = std::mem::take(&mut c.grab);
            c.urge = Urge::Hunt(by);
            c.stun = 1.5;
        }
        let dead = c.hp <= 0.0;
        if dead {
            dropped = dropped.max(std::mem::take(&mut c.grab));
            c.urge = Urge::Dead;
            c.t = 0.0;
        } else if by != 0 && c.owner != by {
            c.trust = 0.0;
            c.t = 0.0;
            c.urge = if q.bold > 0.3 { Urge::Hunt(by) } else { Urge::Flee(c.pos - dir * 3.0) };
        }
        let (owner, pen, pos) = (c.owner, c.pen, c.pos);
        if dropped != 0 {
            self.set_down(dropped);
        }
        if dead {
            if by == PLAYER {
                *self.soc.kills.entry(self.herd[i].kind).or_insert(0) += 1;
            }
            self.events.push(Event::Sound { name: if q.machine { "metal" } else { "thud" }, at, loud: 1.0 });
            if q.machine {
                for (item, n) in q.drops {
                    let v = Vec3::new(self.rng.range(-2.0, 2.0), 4.0, self.rng.range(-2.0, 2.0));
                    self.drop_at(Stack::new(*item, *n as u16), at, v);
                }
                if by == PLAYER {
                    let town = self.soc.land.town_at(pos.x as i32, pos.z as i32).map_or(0, |t| t.place);
                    let seen: Vec<Id> = self.live.iter().flatten().map(|a| a.id).collect();
                    self.soc.deed(Deed::Won, PLAYER, 0, town, None, format!("a {}", q.name));
                    for w in seen {
                        let now = self.soc.clock.t;
                        self.soc.hear(w, &Memory { when: now, act: Deed::Saved, by: PLAYER, to: w, place: town, feel: 0.6, sure: 1.0, from: 0, note: String::new() }, PLAYER);
                    }
                }
            }
            if owner > PLAYER && by == PLAYER {
                self.caught(owner, 12.0);
            }
            if pen > 0.0 {
                if let Some(k) = self.pens.iter().find(|(_, v)| v.contains(&id)).map(|(k, _)| *k) {
                    *self.soc.culled.entry(k).or_insert(0) += 1;
                }
            }
        }
        dead
    }
    fn set_down(&mut self, who: Id) {
        if let Some(a) = self.get_mut(who) {
            a.bound = Bound::Free;
            a.stance = crate::anim::Stance::Stand;
            a.react = React::Flee { from: a.pos, t: 14.0 };
        }
    }
    /// The player struggles in something's grip. True once they are free.
    pub fn struggle(&mut self, force: f32) -> bool {
        let Some(i) = self.herd.iter().position(|c| c.grab == PLAYER) else { return true };
        let id = self.herd[i].id;
        self.keep.still = 0.0;
        if self.rng.chance(force) {
            self.herd[i].grab = 0;
            self.herd[i].stun = 2.5;
            self.herd[i].urge = Urge::Hunt(PLAYER);
            return true;
        }
        self.hurt_beast(id, PLAYER, 0.5, Vec3::Y);
        false
    }

    // ------------------------------------------------------------- the night shift

    /// Now and then they come. More often to places that have been counted lately.
    fn raiders(&mut self, dt: f32) {
        self.raid_t -= dt;
        if self.raid_t > 0.0 {
            return;
        }
        self.raid_t = 20.0;
        let h = self.soc.clock.hour();
        if !(21.0..24.0).contains(&h) && !(0.0..4.5).contains(&h) || !self.you.here || self.herd.iter().any(|c| c.kind == SHEPHERD && c.alive()) {
            return;
        }
        let c = self.you.pos;
        let land = self.soc.land.clone();
        let near = land.history.places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()).map(|p| (p.x as f32 - c.x).hypot(p.z as f32 - c.z)).fold(1e9, f32::min);
        // nearer the works, worse the nights
        let odds = (0.05 * (1.0 - near / 3200.0)).clamp(0.006, 0.05);
        if self.rng.chance(odds) && self.send_raid(c) > 0 {
            self.forebode();
        }
    }

    /// They come out of the dark from whichever way the works lie.
    pub fn send_raid(&mut self, c: Vec3) -> usize {
        let land = self.soc.land.clone();
        let Some(w) = land.history.places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()).min_by_key(|p| ((p.x as f32 - c.x).hypot(p.z as f32 - c.z)) as i32) else { return 0 };
        let dir = Vec3::new(w.x as f32 - c.x, 0.0, w.z as f32 - c.z).normalize_or(Vec3::X);
        let mut n = 0;
        for (i, k) in [COUNTER, SHEPHERD, HOUND, HOUND].into_iter().enumerate() {
            for far in [74.0, 60.0, 48.0, 36.0] {
                let side = Vec3::new(-dir.z, 0.0, dir.x) * (i as f32 * 7.0 - 10.0);
                if let Some(at) = self.turf(c + dir * far + side) {
                    let seed = self.rng.next_u64();
                    let id = self.spawn(k, at, seed);
                    if let Some(b) = self.beast_mut(id) {
                        b.home = c + dir * 170.0;
                        b.goal = Some(c + side);
                        b.pack = 0x4AD;
                    }
                    n += 1;
                    break;
                }
            }
        }
        // nobody is told. If there is to be a bell, somebody has to see them, and run
        n
    }

    // ------------------------------------------------------------- husbandry, the old kind

    /// Kept animals of a kind, well fed and left together, have young that take after both.
    fn breed(&mut self) {
        let now = self.soc.clock.t;
        let hours = 1.5 * self.soc.pace / 60.0;
        let mut born = vec![];
        for i in 0..self.herd.len() {
            let c = &self.herd[i];
            if c.owner == 0 || !c.alive() || c.kind().machine || c.grown(now) < 0.95 {
                continue;
            }
            if let Some((due, father)) = &c.young {
                if now >= *due {
                    let mut r = self.rng.fork("litter");
                    let kid = Genome::cross(&BEAST, &c.genes, father, &mut r);
                    born.push((c.kind, c.pos, kid, c.owner, c.pack, c.home, c.pen, i));
                }
                continue;
            }
            if c.genes.male || c.fed < 0.6 {
                continue;
            }
            let crowd = self.herd.iter().filter(|o| o.kind == c.kind && o.alive() && (o.pos - c.pos).length() < 16.0).count();
            let mate = self.herd.iter().find(|o| o.kind == c.kind && o.genes.male && o.alive() && o.fed > 0.5 && o.grown(now) > 0.95 && (o.pos - c.pos).length() < 9.0).map(|o| o.genes.clone());
            if let Some(m) = mate.filter(|_| crowd < 9 && self.rng.chance(hours * 0.05)) {
                self.herd[i].young = Some((now + DAY * 6.0, m));
            }
        }
        for (k, pos, genes, owner, pack, home, pen, i) in born {
            self.herd[i].young = None;
            let id = self.spawn(k, pos, 0);
            if let Some(b) = self.beast_mut(id) {
                (b.genes, b.owner, b.pack, b.home, b.pen, b.born, b.coat) = (genes, owner, pack, home, pen, now, None);
            }
            if owner == PLAYER {
                self.toast(Tone::Gift, format!("There is a new {}.", kind(k).name));
            }
        }
    }

    /// Offer food. Says how it was taken.
    pub fn feed(&mut self, id: Id, item: u16) -> Option<String> {
        let What::Food { food, .. } = def(item).kind else { return None };
        let c = self.beast_mut(id).filter(|c| c.alive() && !c.kind().machine)?;
        let meat = item == goods(p::MEAT) || item == goods(p::FISH) || item == goods(p::HAM);
        let likes = match c.kind().diet { Diet::Grass => !meat, Diet::Meat => meat, _ => true };
        let name = c.kind().name;
        if !likes {
            return Some(format!("The {name} sniffs at it and turns away."));
        }
        let tame = c.coat().tame;
        c.fed = (c.fed + food * 2.0 + 0.2).min(1.0);
        c.trust = (c.trust + 0.12 + 0.22 * tame).min(1.0);
        c.hp = (c.hp + c.kind().hp * 0.1).min(c.kind().hp);
        if c.trust > 0.6 && c.owner == 0 {
            c.owner = PLAYER;
            c.urge = Urge::Heel(PLAYER);
            c.t = 0.0;
            return Some(format!("The {name} has decided you are its person."));
        }
        c.urge = Urge::Graze;
        Some(format!("The {name} eats out of your hand."))
    }

    /// What a live animal gives, or a dead one leaves.
    pub fn gather_from(&mut self, id: Id) -> Option<String> {
        let now = self.soc.clock.t;
        let c = self.beast_mut(id)?;
        let q = c.kind();
        let coat = c.coat();
        if !c.alive() {
            let k = c.grown(now);
            let i = self.herd.iter().position(|c| c.id == id)?;
            let at = self.herd[i].pos;
            self.herd.remove(i);
            for (item, n) in q.drops {
                let n = ((*n as f32 * k).ceil() as u16).max(1);
                self.give(Stack::new(*item, n));
            }
            self.me().practise(Skill::Animals, 0.5);
            self.events.push(Event::Sound { name: "knife", at, loud: 0.6 });
            return Some(format!("You take what the {} has left.", q.name));
        }
        if c.cool > 0.0 {
            return None;
        }
        let kind = c.kind;
        let what = match kind {
            COW | GOAT if !c.genes.male => (MILK, (2.0 * coat.milk).round() as u16),
            SHEEP => (WOOL, (3.0 * coat.wool).round() as u16),
            HEN if !c.genes.male => (EGG, (1.6 * coat.egg).round() as u16),
            _ => return Some(format!("The {} looks back at you.", q.name)),
        };
        if c.fed < 0.35 {
            return Some("It is too thin to give anything.".into());
        }
        c.cool = 500.0;
        c.fed -= 0.25;
        self.give(Stack::new(what.0, what.1.max(1)));
        self.me().practise(Skill::Animals, 0.4);
        Some(format!("{} {}.", what.1.max(1), def(what.0).name))
    }

    pub fn shapes(&mut self) -> Vec<Shape> {
        let now = self.soc.clock.t;
        self.herd
            .iter_mut()
            .map(|c| {
                let (size, coat) = (c.size(now), c.coat());
                Shape { id: c.id, kind: c.kind, pos: c.pos, yaw: c.yaw, vel: c.vel, look: c.look, size, coat, male: c.genes.male, urge: c.urge, strike: c.strike, stun: c.stun, hp: c.hp / c.kind().hp, grab: c.grab }
            })
            .collect()
    }
    /// How animals look to everything else on the stage.
    pub(super) fn shade_beasts(&mut self) {
        for c in &self.herd {
            let q = c.kind();
            self.shades.push(Shade {
                id: c.id, pos: c.pos, vel: c.vel, yaw: c.yaw, eye: c.pos + Vec3::Y * q.size[1] * 0.85, tall: q.size[1], stance: crate::anim::Stance::Stand, drawn: false, sneak: false, hurt: 0.0, blood: 0.0, bare: 0.0, foe: 0,
                down: !c.alive(), lit: 1.0, kind: if q.machine { Being::Machine } else { Being::Beast }, wide: q.size[0].max(q.size[2] * 0.6) * 0.5, arm: None });
        }
    }
}
impl Kind {
    fn kind_is(&self, k: u8) -> bool {
        std::ptr::eq(self, kind(k))
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::world::chunk::{Column, Store};

    use crate::world::block::GRASS;

    fn field() -> Arc<Store> {
        let s = Store::default();
        for z in -3..=3 {
            for x in -3..=3 {
                let mut c = Column::empty(x, z);
                for i in 0..1024 {
                    c.set(i & 31, 63, i >> 5, GRASS);
                }
                c.rebuild_top();
                s.insert(c);
            }
        }
        Arc::new(s)
    }
    fn step(st: &mut Stage, n: i32) {
        for _ in 0..n {
            st.time += 0.05;
            st.sit_in(0.05);
        }
    }

    #[test]
    fn wolves_hunt_deer_and_deer_run() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let deer: Vec<Id> = (0..4).map(|i| st.spawn(DEER, Vec3::new(10.0 + i as f32, 64.0, 10.0), 9)).collect();
        for d in &deer {
            st.beast_mut(*d).expect("there").pack = 7;
        }
        step(&mut st, 60);
        let before = st.beast(deer[0]).expect("there").pos;
        assert!((before.y - 64.0).abs() < 0.3, "deer at {before}");
        let wolf = st.spawn(WOLF, Vec3::new(-2.0, 64.0, 6.0), 3);
        st.beast_mut(wolf).expect("there").fed = 0.1;
        step(&mut st, 100);
        let ran = deer.iter().filter_map(|d| st.beast(*d)).map(|d| (d.pos - before).length()).fold(0.0, f32::max);
        assert!(ran > 8.0, "they only went {ran}");
        assert!(matches!(st.beast(wolf).expect("there").urge, Urge::Hunt(_) | Urge::Graze | Urge::Roam));
        // tame one with food and it stays
        let hare = st.spawn(RABBIT, Vec3::new(40.0, 64.0, 40.0), 4);
        for _ in 0..8 {
            st.feed(hare, goods(p::APPLE));
        }
        assert_eq!(st.beast(hare).expect("there").owner, PLAYER);
    }

    #[test]
    fn a_shepherd_takes_the_grown_and_can_be_made_to_let_go() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let man = (20..4000).find(|i| st.soc.p(*i).adult(&clock) && st.soc.p(*i).alive()).expect("a grown person");
        let kid = (20..9000).find(|i| st.soc.p(*i).alive() && (5.0..15.0).contains(&st.soc.p(*i).age(&clock))).expect("a child");
        for (k, (id, x)) in [(man, 9.0), (kid, 4.0)].into_iter().enumerate() {
            let mut l = Live::new(id, Vec3::new(x, 64.0, 3.0), 0.0, 1.6, 5);
            l.posed = true;
            st.live.push(Some(Box::new(l)));
            st.at.insert(id, k);
        }
        let m = st.spawn(SHEPHERD, Vec3::new(-4.0, 64.0, 3.0), 11);
        st.beast_mut(m).expect("there").home = Vec3::new(-300.0, 64.0, 0.0);
        // it walks past the child
        for _ in 0..900 {
            step(&mut st, 1);
            if st.beast(m).expect("there").grab != 0 {
                break;
            }
            st.soc.p_mut(man).body = Default::default();
        }
        assert_eq!(st.beast(m).expect("there").grab, man, "it holds somebody else");
        assert_eq!(st.get(man).expect("there").bound, Bound::Hung);
        while st.beast(m).expect("there").grab != 0 {
            st.hurt_beast(m, PLAYER, 40.0, Vec3::X);
        }
        assert_eq!(st.get(man).expect("there").bound, Bound::Free);
        while !st.hurt_beast(m, PLAYER, 60.0, Vec3::X) {}
        assert!(st.things.iter().any(|t| t.stack.id == SCRAP));
    }

    #[test]
    fn it_loses_count_of_whoever_hangs_still() {
        let held = |turning: bool, seed: u64| {
            let mut st = Stage::new(world(5), field());
            st.rng = Rng::new(seed);
            st.soc.pace = 0.0;
            (st.you.here, st.you.pos) = (true, Vec3::new(2.0, 64.0, 3.0));
            st.me().died = None;
            let m = st.spawn(SHEPHERD, Vec3::new(0.0, 64.0, 3.0), 11);
            let c = st.beast_mut(m).expect("there");
            (c.home, c.grab, c.urge) = (Vec3::new(-3000.0, 64.0, 0.0), PLAYER, Urge::Haul);
            // (after twenty-five seconds it is over the hill with them)
            for i in 0..440 {
                if turning {
                    st.you.look = dir_of(i as f32 * 0.4);
                }
                st.keep_you(0.05);
                step(&mut st, 1);
                if st.beast(m).expect("there").grab == 0 {
                    // and has no use for them, until they run
                    assert!(st.keep.spared > 30.0 && i > 95);
                    st.you.vel = Vec3::X * 5.0;
                    st.keep_you(0.05);
                    assert_eq!(st.keep.spared, 0.0);
                    return true;
                }
            }
            false
        };
        assert!((1..5).filter(|s| held(false, *s)).count() >= 3, "most of the time");
        assert!(!held(true, 1), "it goes on counting whoever looks about");
    }
}
