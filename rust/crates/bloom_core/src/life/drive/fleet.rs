//! Every vehicle there is: whose it is, where it stands, and what has become of it.
//!
//! The street plans have always said where a car or a cart is put (`Town::kit`), and buildings put
//! down more of them. Each of those props is one vehicle, with the prop's own number, and never a
//! prop again: `Column::wheels` keeps the props out of the furniture. Those of the street plans are
//! known from the first day, whether anybody has been there or not, because people own them.

use super::*;
use crate::civ::arch;
use crate::civ::land::Land;
use crate::civ::style::*;
use crate::life::folk::Lots;
use crate::life::item::{self, Bag, Stack};
use crate::life::live::yaw_of;
use crate::life::person::{Id, Person, Role, PLAYER};
use crate::rng::{hash, hash01};
use crate::time::Clock;
use crate::world::props::{self, Prop};
use crate::world::wheels::Harm;
use glam::Vec2;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Which house a vehicle goes with: town, lot.
pub type House = (u16, u16);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: Vid,
    pub make: Make,
    pub culture: u8,
    pub tier: u8,
    pub seed: u32,
    pub pos: Vec3,
    pub yaw: f32,
    /// nobody's is 0
    #[serde(default, skip_serializing_if = "none")]
    pub owner: Id,
    /// goes with a trade and not with a person: whoever works there may take it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub house: Option<House>,
    /// share of a full tank, bunker or battery
    #[serde(default)]
    pub fuel: f32,
    #[serde(default, skip_serializing_if = "unhurt")]
    pub harm: Harm,
    #[serde(default)]
    pub dirt: f32,
    #[serde(default, skip_serializing_if = "nought")]
    pub blood: f32,
    #[serde(default, skip_serializing_if = "no")]
    pub locked: bool,
    #[serde(default, skip_serializing_if = "no")]
    pub lit: bool,
    #[serde(default, skip_serializing_if = "empty")]
    pub boot: Bag,
    /// where its people leave it
    pub spot: (Vec3, f32),
    /// taken by somebody without leave
    #[serde(default, skip_serializing_if = "none")]
    pub thief: Id,
    /// who may have it, and until when
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lent: Option<(Id, f64)>,
    /// metres
    #[serde(default, skip_serializing_if = "nought")]
    pub far: f32,
    /// lies on its side
    #[serde(default, skip_serializing_if = "no")]
    pub down: bool,
    /// how many it has to pull it, when it is of the sort that is pulled
    #[serde(default, skip_serializing_if = "none8")]
    pub horses: u8,
    /// moved, used or changed since the world was made
    #[serde(default, skip_serializing_if = "no")]
    pub touched: bool,
    /// whoever built the ground under it has been asked whether it fits there
    #[serde(skip)]
    pub placed: bool,
    #[serde(skip)]
    pub m: Motion,
    #[serde(skip)]
    pub crew: [Id; 6],
    /// the beasts in front, when anybody can see them
    #[serde(skip)]
    pub team: Vec<Id>,
    #[serde(skip)]
    pub want: Want,
    #[serde(skip)]
    pub on: bool,
    /// doors, back and hood: how far open, and which of them should be
    #[serde(skip)]
    pub open: [f32; 6],
    #[serde(skip)]
    pub ajar: [f32; 6],
    /// seconds until the back falls shut again
    #[serde(skip)]
    pub back_t: f32,
    #[serde(skip)]
    pub horn: f32,
    /// lights flash: 1 left, 2 right, 3 both
    #[serde(skip)]
    pub blink: u8,
    #[serde(skip)]
    pub beacon: bool,
    /// the parked boxes the ground has been told of
    #[serde(skip)]
    pub told: Vec<[f32; 6]>,
    /// something about it has changed since the screen was last told
    #[serde(skip)]
    pub news: bool,
    /// where somebody is taking it, and how they mean to get there
    #[serde(skip)]
    pub auto: Option<Box<Auto>>,
    /// time since the last sound of each sort
    #[serde(skip)]
    pub hush: f32,
}

// (what need not be written down)
fn none(i: &u32) -> bool {
    *i == 0
}
fn none8(i: &u8) -> bool {
    *i == 0
}
fn nought(f: &f32) -> bool {
    *f == 0.0
}
fn no(b: &bool) -> bool {
    !*b
}
fn empty(b: &Bag) -> bool {
    b.slots.is_empty()
}
fn unhurt(h: &Harm) -> bool {
    *h == Harm::default()
}

impl Vehicle {
    pub fn new(id: Vid, make: Make, culture: u8, tier: u8, seed: u32, pos: Vec3, yaw: f32) -> Vehicle {
        let h = |k: i64| hash01(seed as u64 ^ 0xF1E, &[k]);
        let worn = [0.5, 0.25, 0.08, 0.0, 0.0][tier.min(4) as usize];
        let harm = Harm { front: if h(1) < worn { h(2) * 0.4 } else { 0.0 }, left: if h(3) < worn { h(4) * 0.4 } else { 0.0 }, right: if h(5) < worn { h(6) * 0.35 } else { 0.0 }, rear: if h(7) < worn { h(8) * 0.35 } else { 0.0 }, works: h(9) * worn * 0.6, lamps: (h(10) < worn * 0.4) as u8, ..Harm::default() };
        Vehicle {
            id, make, culture, tier, seed, pos, yaw, owner: 0, house: None, fuel: 0.25 + 0.7 * h(11), harm, dirt: 0.05 + 0.3 * h(12) * (1.0 - tier as f32 * 0.18), blood: 0.0, locked: false, lit: false, boot: Bag::default(),
            spot: (pos, yaw), thief: 0, lent: None, back_t: 0.0, far: 0.0, down: false, horses: make.spec().team as u8, touched: false, placed: false, m: Motion::default(), crew: [0; 6], team: vec![], want: Want::default(), on: false, open: [0.0; 6], ajar: [0.0; 6], horn: 0.0,
            blink: 0, beacon: false, told: vec![], news: true, auto: None, hush: 0.0,
        }
    }
    pub fn spec(&self) -> &'static Spec {
        self.make.spec()
    }
    /// Runs on a battery: the neon city has gone over to them, the rest of the world has not.
    pub fn electric(&self) -> bool {
        self.make.spec().power == Power::Motor && self.culture == KURO && hash01(self.seed as u64, &[0xE1EC]) < 0.6
    }
    /// A seat, on the side people of that country sit.
    pub fn seat(&self, i: usize) -> Seat {
        self.spec().seat(i, self.culture)
    }
    /// A point of it, given in texels, in the world.
    pub fn point(&self, p: [f32; 3]) -> Vec3 {
        let q = glam::Quat::from_rotation_y(self.yaw) * glam::Quat::from_rotation_x(self.m.pitch) * glam::Quat::from_rotation_z(self.m.roll);
        self.pos + q * Vec3::from(p) / 32.0
    }
    /// Where somebody in that seat has their feet, and which way they face.
    pub fn sits(&self, i: usize) -> (Vec3, f32) {
        let s = self.seat(i);
        let mut at = s.at;
        if s.how == How::Shafts {
            // on their own two feet
            let p = self.pos + Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos()) * at[2] / 32.0;
            return (Vec3::new(p.x, (self.m.feel[0] + self.m.feel[1]) * 0.5, p.z), self.yaw);
        }
        at[1] += 0.5;
        (self.point(at), if s.back { crate::life::live::wrap(self.yaw + std::f32::consts::PI) } else { self.yaw })
    }
    pub fn driver(&self) -> Id {
        self.crew[0]
    }
    pub fn aboard(&self) -> impl Iterator<Item = (usize, Id)> + '_ {
        self.crew.iter().copied().enumerate().filter(|c| c.1 != 0)
    }
    pub fn free_seat(&self, driving: bool) -> Option<usize> {
        let n = self.spec().seats.len();
        (if driving { 0 } else { 1 }..n).find(|i| self.crew[*i] == 0 && self.spec().seats[*i].how != How::Laid)
    }
    /// Would go if somebody asked it to.
    pub fn runs(&self) -> bool {
        self.harm.works < 0.95 && !(self.spec().motor() && self.fuel <= 0.0) && !(self.spec().power == Power::Beast && self.team.is_empty())
    }
    pub fn laden(&self) -> f32 {
        1.0 + (self.boot.weight() * 0.5 + self.aboard().count() as f32 * 62.0 * (self.spec().power != Power::Hands) as u8 as f32) / self.spec().mass.max(60.0)
    }
    pub fn body(&self) -> Body {
        let held = self.crew[0] != 0;
        let power = if !held || !self.runs() || self.down { 0.0 } else { (1.0 - 0.75 * ((self.harm.works - 0.35) / 0.6).clamp(0.0, 1.0)).max(0.1) };
        Body { make: self.make, laden: self.laden(), power, top: 0.0, held, down: self.down }
    }
    pub fn place(&self) -> Place {
        Place { pos: self.pos, yaw: self.yaw }
    }
    /// How badly it has been used, all in all.
    pub fn wear(&self) -> f32 {
        let h = &self.harm;
        (h.works * 0.55 + (h.front + h.rear + h.left + h.right) * 0.11).min(1.0)
    }
    /// What it is seen as by another that is about to run into it.
    pub fn other(&self) -> Other {
        let s = self.spec();
        let f = heading(self.yaw);
        let hull = s.hull[0].map(|v| v / 32.0);
        // the whole length of it, at the width of its body
        let (a, b) = (s.hull.iter().map(|h| h[2]).fold(f32::MAX, f32::min) / 32.0, s.hull.iter().map(|h| h[5]).fold(f32::MIN, f32::max) / 32.0);
        Other { id: self.id, mid: Vec2::new(self.pos.x, self.pos.z) - f * (a + b) * 0.5, fwd: f, half: Vec2::new(hull[3], (b - a) * 0.5), lo: self.pos.y + 0.1, hi: self.pos.y + s.half().y, mass: s.mass * self.laden(), vel: Vec2::new(self.m.vel.x, self.m.vel.z), spin: self.m.spin, pos: Vec2::new(self.pos.x, self.pos.z) }
    }
    /// Boxes square to the world that cover it as it stands, near enough for whoever plans a way
    /// round it: one if it stands square itself, a handful of small ones if it does not.
    pub fn boxes(&self) -> Vec<[f32; 6]> {
        let o = self.other();
        let (f, r) = (o.fwd, Vec2::new(-o.fwd.y, o.fwd.x));
        let (lo, hi) = (self.pos.y, o.hi);
        if (2.0 * self.yaw).sin().abs() < 0.07 {
            let (w, l) = (r.x.abs() * o.half.x + f.x.abs() * o.half.y, r.y.abs() * o.half.x + f.y.abs() * o.half.y);
            return vec![[o.mid.x - w, lo, o.mid.y - l, o.mid.x + w, hi, o.mid.y + l]];
        }
        let (nx, nz) = (((o.half.x * 2.0) / 0.55).ceil().max(1.0) as i32, ((o.half.y * 2.0) / 0.55).ceil().max(1.0) as i32);
        let (sx, sz) = (o.half.x / nx as f32, o.half.y / nz as f32);
        let e = Vec2::new(r.x.abs() * sx + f.x.abs() * sz, r.y.abs() * sx + f.y.abs() * sz);
        let mut v = vec![];
        for i in 0..nx {
            for k in 0..nz {
                // only the rim: nobody plans a way through the middle
                if i > 0 && i < nx - 1 && k > 0 && k < nz - 1 {
                    continue;
                }
                let p = o.mid + r * ((i * 2 + 1 - nx) as f32 * sx) + f * ((k * 2 + 1 - nz) as f32 * sz);
                v.push([p.x - e.x, lo, p.y - e.y, p.x + e.x, hi, p.y + e.y]);
            }
        }
        v
    }
    /// How far a point is outside it, on the ground, and which way out is.
    pub fn outside(&self, p: Vec3) -> (f32, Vec2) {
        let o = self.other();
        let d = Vec2::new(p.x, p.z) - o.mid;
        let r = Vec2::new(-o.fwd.y, o.fwd.x);
        let (x, z) = (d.dot(r), d.dot(o.fwd));
        let (ex, ez) = (x.abs() - o.half.x, z.abs() - o.half.y);
        if ex > 0.0 || ez > 0.0 {
            let q = Vec2::new(ex.max(0.0), ez.max(0.0));
            let n = r * q.x * x.signum() + o.fwd * q.y * z.signum();
            (q.length(), n.normalize_or(r))
        } else if ex > ez {
            (ex, r * x.signum())
        } else {
            (ez, o.fwd * z.signum())
        }
    }
    /// What one would call it.
    pub fn title(&self) -> String {
        let m = crate::world::wheels::marque(self.make, self.culture, self.seed);
        let n = self.spec().name;
        if m.is_empty() { n.to_string() } else { format!("{m} {n}") }
    }
    /// A set of keys to it, with a tag.
    pub fn keys(&self) -> Stack {
        Stack { data: self.id, text: Some(format!("the {}, {}", self.title(), self.plate())), ..Stack::new(item::KEYS, 1) }
    }
    pub fn plate(&self) -> String {
        crate::world::wheels::plate(self.culture, self.seed)
    }
    pub fn dress(&self) -> Dress {
        let q = |v: f32| (v * 8.0).round() / 8.0;
        let h = self.harm;
        let n = self.boot.slots.len().max(1) as f32;
        let load = (self.boot.iter().count() as f32 / n * 4.0).ceil() / 4.0;
        Dress { make: self.make, culture: self.culture, tier: self.tier, seed: self.seed, harm: Harm { front: q(h.front), rear: q(h.rear), left: q(h.left), right: q(h.right), works: 0.0, ..h }, load }
    }
    pub fn shape(&self) -> Shape {
        let m = &self.m;
        let motor = self.spec().power == Power::Motor;
        let braking = self.want.gas < -0.05 && heading(self.yaw).dot(Vec2::new(m.vel.x, m.vel.z)) > 0.4 || self.want.hand && self.crew[0] != 0;
        let back = self.want.gas < -0.05 && !braking && self.on;
        let lit = self.lit && (self.fuel > 0.0 || !motor);
        Shape {
            id: self.id, dress: self.dress(), pos: self.pos, yaw: self.yaw, pitch: m.pitch, roll: m.roll, vel: m.vel, steer: m.steer, rolled: m.rolled, sag: m.sag, open: self.open, front: if m.feel[0] > 0.0 { (m.feel[0] + m.feel[1]) * 0.5 - self.pos.y } else { 0.0 },
            lamps: [if lit { 1.0 } else { 0.0 }, if braking && self.crew[0] != 0 { 1.0 } else if lit { 0.42 } else { 0.0 }, self.blink as f32, back as u8 as f32 + 2.0 * self.beacon as u8 as f32],
            worn: [self.dress().rust(), self.dirt, self.blood], revs: m.revs, gas: self.want.gas.abs(), running: self.on, fuel: self.fuel,
            smoke: if self.spec().motor() { ((self.harm.works - 0.45) * 1.9).clamp(0.0, 1.0) * (self.on || self.harm.works > 0.9) as u8 as f32 } else { 0.0 },
            skid: m.skid, turns: m.turns, oars: m.oars, still: m.asleep && self.crew[0] == 0, reins: self.crew[0] != 0 && !self.team.is_empty(), electric: self.electric(), siren: self.beacon && self.on, horn: self.horn > 0.0,
        }
    }
    /// The first look anybody takes into the back of it.
    pub fn unpack(&mut self) -> &mut Bag {
        let n = self.spec().boot;
        if self.boot.slots.len() < n {
            let first = self.boot.slots.is_empty();
            self.boot.slots.resize(n, None);
            if first {
                for s in stowed(self) {
                    let _ = self.boot.add(s);
                }
            }
        }
        &mut self.boot
    }
}

/// What people leave in the back of things.
fn stowed(v: &Vehicle) -> Vec<Stack> {
    let h = |k: i64| hash01(v.seed as u64 ^ 0xB007, &[k]);
    let give = |n: &str, c: u16| item::by_name(n).map(|i| Stack::new(i, c));
    let mut out: Vec<Option<Stack>> = vec![];
    if v.spec().motor() && v.spec().power == Power::Motor && !v.spec().leans() {
        if h(1) < 0.35 { out.push(give(if v.electric() { "power cell" } else { "fuel can" }, 1)) }
        if h(2) < 0.30 { out.push(give("wrench", 1)) }
        if h(3) < 0.25 { out.push(give("blanket", 1)) }
        if h(4) < 0.30 { out.push(give("water bottle", 1)) }
    }
    match v.make {
        Make::Ambulance => { out.push(give("bandage", 6)); out.push(give("medicine", 3)) }
        Make::Cruiser => { out.push(give("handcuffs", 2)); out.push(give("bandage", 2)) }
        Make::FireEngine => { out.push(give("axe", 2)); out.push(give("rope", 3)); out.push(give("bandage", 4)) }
        Make::SteamWagon => { out.push(give("coal", 24)); out.push(give("iron ore", 12)) }
        Make::Rowboat => { if h(5) < 0.6 { out.push(give("fishing rod", 1)) } if h(6) < 0.5 { out.push(give("raw fish", 3)) } }
        Make::HandCart | Make::Wain => {
            let what: &[&str] = match v.culture { HUSK => &["bone", "leather", "raw meat"], DEEP => &["coal", "iron ore", "stone"], SALT => &["raw fish", "salt", "rope"], _ => &["wheat", "apple", "carrot", "wool", "oak log", "potato"] };
            for k in 0..4 {
                if h(20 + k) < 0.55 { out.push(give(what[(h(30 + k) * what.len() as f32) as usize % what.len()], 4 + (h(40 + k) * 12.0) as u16)) }
            }
        }
        Make::Lorry | Make::Kei | Make::Pickup => {
            for k in 0..5 {
                if h(20 + k) < 0.5 { out.push(give(["cloth", "bread", "iron ingot", "glass", "paper", "coffee beans", "rice"][(h(30 + k) * 7.0) as usize % 7], 3 + (h(40 + k) * 10.0) as u16)) }
            }
        }
        _ => {}
    }
    out.into_iter().flatten().collect()
}

/// The four props that are not props.
pub fn is_vehicle(kind: u16) -> bool {
    kind == props::p::CAR || kind == props::p::BICYCLE || kind == props::p::CART || kind == props::p::BOAT
}

/// What one of those props is, there.
pub fn make_of(kind: u16, culture: u8, tier: u8, id: u32) -> Make {
    let h = hash01(id as u64 ^ 0x3A4E, &[1]);
    let pick = |t: &[(f32, Make)]| {
        let mut a = h * t.iter().map(|q| q.0).sum::<f32>();
        t.iter().find(|q| { a -= q.0; a <= 0.0 }).unwrap_or(&t[0]).1
    };
    let rich = tier as f32 / 4.0;
    if kind == props::p::CAR {
        match culture {
            KURO => pick(&[(26.0, Make::Kei), (20.0, Make::City), (8.0 + 10.0 * rich, Make::Estate), (11.0, Make::Taxi), (12.0, Make::Motorbike), (14.0, Make::Scooter), (4.0, Make::Pickup), (3.0, Make::Lorry)]),
            _ => pick(&[(32.0, Make::City), (14.0 + 12.0 * rich, Make::Estate), (18.0 - 10.0 * rich, Make::Pickup), (10.0, Make::Taxi), (7.0, Make::Motorbike), (6.0, Make::Scooter), (4.0, Make::Lorry)]),
        }
    } else if kind == props::p::BICYCLE {
        Make::Bicycle
    } else if kind == props::p::BOAT {
        Make::Rowboat
    } else {
        match culture {
            CROWN if tier >= 2 => pick(&[(4.0, Make::Coach), (3.0, Make::Wain), (3.0, Make::HandCart)]),
            DEEP => pick(&[(4.0, Make::SteamWagon), (2.0, Make::Wain), (4.0, Make::HandCart)]),
            METRO | KURO => Make::HandCart,
            _ => pick(&[(4.0, Make::Wain), (6.0, Make::HandCart)]),
        }
    }
}

impl Vehicle {
    /// What such a prop is a picture of, standing where it was put, and nobody's.
    pub fn laid(q: &Prop) -> Vehicle {
        Vehicle::new(q.id, make_of(q.kind, q.culture, q.tier, q.id), q.culture, q.tier, q.seed, Vec3::from(q.pos), q.yaw)
    }
}

/// The number a prop of the streets gets when the ground is laid out: as in `civ/land.rs`.
fn number(kind: u16, x: f32, z: f32) -> u32 {
    (hash(0x51DE, &[(x * 8.0) as i64, (z * 8.0) as i64, kind as i64]) & 0x7FFF_FFFF) as u32 | 1
}

#[derive(Default)]
pub struct Fleet {
    pub all: BTreeMap<Vid, Box<Vehicle>>,
    /// broken up, sunk or burnt out: what stood there once does not come back
    pub gone: FxHashSet<Vid>,
    owns: FxHashMap<Id, Vec<Vid>>,
    houses: FxHashMap<House, Vec<Vid>>,
    /// journeys under way that nobody is watching
    pub trips: FxHashMap<Id, Trip>,
    /// ambulances that have been sent for
    pub calls: Vec<super::calls::Call>,
    /// come into sight, and not on the ground yet: the nearest last
    pub due: Vec<Vid>,
    /// within sight of the player
    pub near: Vec<Vid>,
    /// where the player stands, once there is one
    pub eye: Option<Vec3>,
    /// what the player sits in
    pub mine: Option<Vid>,
    nets: FxHashMap<u16, (Arc<road::Net>, bool)>,
    /// for whatever was never a prop: always even
    pub next: u32,
}

/// What is written down of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ledger {
    pub all: Vec<Vehicle>,
    pub gone: Vec<Vid>,
    pub trips: Vec<(Id, Trip)>,
    pub next: u32,
    /// the yards have been filled: a world from before there were any is filled when it is opened
    pub stocked: bool,
}

/// How far off the player may still notice that a car has gone.
const SIGHT: f32 = 104.0;

impl Fleet {
    pub fn get(&self, id: Vid) -> Option<&Vehicle> {
        self.all.get(&id).map(|v| &**v)
    }
    pub fn get_mut(&mut self, id: Vid) -> Option<&mut Vehicle> {
        self.all.get_mut(&id).map(|v| &mut **v)
    }
    pub fn of(&self, who: Id) -> &[Vid] {
        self.owns.get(&who).map_or(&[], |v| v)
    }
    pub fn house(&self, h: House) -> &[Vid] {
        self.houses.get(&h).map_or(&[], |v| v)
    }
    pub fn put(&mut self, v: Vehicle) -> Vid {
        let id = v.id;
        if v.owner != 0 {
            let o = self.owns.entry(v.owner).or_default();
            if !o.contains(&id) {
                o.push(id);
            }
        }
        if let Some(h) = v.house {
            let o = self.houses.entry(h).or_default();
            if !o.contains(&id) {
                o.push(id);
            }
        }
        self.all.insert(id, Box::new(v));
        id
    }
    /// A number nobody has.
    pub fn number(&mut self) -> Vid {
        loop {
            self.next += 2;
            if !self.all.contains_key(&self.next) {
                return self.next;
            }
        }
    }
    /// It changes hands.
    pub fn give(&mut self, id: Vid, to: Id) {
        let Some(v) = self.all.get_mut(&id) else { return };
        if let Some(o) = self.owns.get_mut(&v.owner) {
            o.retain(|i| *i != id);
        }
        (v.owner, v.thief, v.touched, v.news) = (to, 0, true, true);
        if to != 0 {
            if let Some(o) = v.house.take().and_then(|h| self.houses.get_mut(&h)) {
                o.retain(|i| *i != id);
            }
            self.owns.entry(to).or_default().push(id);
        }
    }
    /// It is no more.
    pub fn scrap(&mut self, id: Vid) -> Option<Box<Vehicle>> {
        let v = self.all.remove(&id)?;
        for o in self.owns.get_mut(&v.owner).into_iter().chain(v.house.and_then(|h| self.houses.get_mut(&h))) {
            o.retain(|i| *i != id);
        }
        self.near.retain(|i| *i != id);
        self.trips.retain(|_, t| t.id != id);
        self.gone.insert(id);
        Some(v)
    }
    /// The streets of a town as laid out; and `roads`, with every corner of it joined up, for
    /// whoever means to drive there.
    fn net(&mut self, land: &Land, town: u16) -> Arc<road::Net> {
        self.nets.entry(town).or_insert_with(|| (Arc::new(road::Net::of(&land.towns[town as usize])), false)).0.clone()
    }
    pub fn roads(&mut self, land: &Land, town: u16) -> Arc<road::Net> {
        self.net(land, town);
        let n = self.nets.get_mut(&town).expect("just laid");
        if !n.1 {
            let mut k = road::Net::of(&land.towns[town as usize]);
            k.tie(&land.towns[town as usize]);
            *n = (Arc::new(k), true);
        }
        n.0.clone()
    }
    /// Would the player notice if it were suddenly somewhere else?
    pub fn watched(&self, id: Vid) -> bool {
        self.eye.is_some_and(|e| self.get(id).is_some_and(|v| (v.pos - e).length() < SIGHT))
    }
    /// Everything that stands, or is about to stand, within reach of a place: where, and half its
    /// length.
    pub fn about(&self, at: Vec2, r: f32, but: Vid) -> Vec<(Vec2, f32)> {
        let near = |p: Vec3| { let q = Vec2::new(p.x, p.z); (q - at).length_squared() < r * r };
        let long = |i: Vid| self.get(i).map_or(2.0, |v| v.spec().half().z);
        let here = self.all.values().filter(|v| v.id != but && near(v.pos)).map(|v| (v.pos, v.spec().half().z));
        let bound = self.trips.values().filter(|t| t.id != but && near(t.to.0)).map(|t| (t.to.0, long(t.id)));
        let coming = self.all.values().filter(|v| v.id != but).filter_map(|v| v.auto.as_ref().map(|a| (a.end.0, v.spec().half().z))).filter(|a| near(a.0));
        here.chain(bound).chain(coming).map(|(p, l)| (Vec2::new(p.x, p.z), l)).collect()
    }
    /// Is a kerb long enough, with those about it, to get something so long in and out again?
    pub fn room(full: &[(Vec2, f32)], at: Vec2, half: f32) -> bool {
        full.iter().all(|(p, h)| (*p - at).length() > h + half + 0.62 * half)
    }
    pub fn stands(&self, at: Vec2, r: f32, but: Vid) -> bool {
        !self.about(at, r, but).is_empty()
    }

    /// Fill the yards and the kerbs of a new world. `houses` says who lives where.
    pub fn stock(&mut self, land: &Land, people: &mut [Person], clock: &Clock) {
        let mut homes: FxHashMap<House, Vec<Id>> = FxHashMap::default();
        for p in people.iter().filter(|p| p.alive() && p.id > PLAYER && p.role != Role::Stock) {
            if let Some(h) = p.home {
                homes.entry((h.town, h.lot)).or_default().push(p.id);
            }
        }
        for t in 0..land.towns.len() as u16 {
            self.stock_town(land, t, people, clock, &homes);
        }
        // whoever has an engine has a key to it
        for v in self.all.values().filter(|v| v.owner > PLAYER && v.spec().motor()) {
            if let Some(p) = people.get_mut(v.owner as usize) {
                let _ = p.bag.add(v.keys());
            }
        }
    }

    fn stock_town(&mut self, land: &Land, ti: u16, people: &[Person], clock: &Clock, homes: &FxHashMap<House, Vec<Id>>) {
        let t = &land.towns[ti as usize];
        let net = self.net(land, ti);
        let modern = matches!(t.culture, METRO | KURO);
        let door = |l: usize| { let e = t.lots[l].entry; Vec2::new(e[0] as f32 + 0.5, e[2] as f32 + 0.5) };
        let adult = |i: &Id| people[*i as usize].adult(clock);
        let mut has: FxHashSet<Id> = FxHashSet::default();
        // the lots nearest a place, with somebody in them who could have what stands there
        let whose = |at: Vec2, has: &FxHashSet<Id>, k: u64, test: &dyn Fn(&Person) -> bool| -> Id {
            let mut near: Vec<(f32, usize)> = (0..t.lots.len()).map(|l| ((door(l) - at).length(), l)).filter(|l| l.0 < 55.0).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, l) in near.iter().take(14) {
                let Some(v) = homes.get(&(ti, *l as u16)) else { continue };
                let c: Vec<Id> = v.iter().copied().filter(|i| !has.contains(i) && test(&people[*i as usize])).collect();
                if !c.is_empty() {
                    return c[(hash(k, &[*l as i64]) % c.len() as u64) as usize];
                }
            }
            0
        };
        // ---- what the street plan has
        let mut cars: Vec<Vid> = vec![];
        for (kind, x, z, face) in &t.kit {
            if !is_vehicle(*kind) {
                continue;
            }
            let Some(j) = t.ix(x.floor() as i32, z.floor() as i32) else { continue };
            if t.wet[j] || t.tile[j] == crate::civ::town::LOT {
                continue;
            }
            let id = number(*kind, *x, *z);
            if self.gone.contains(&id) || self.all.contains_key(&id) {
                continue;
            }
            let at = Vec2::new(*x, *z);
            let old = !modern;
            let owner = match *kind {
                k if k == props::p::CAR => whose(at, &has, id as u64, &|p| p.adult(clock) && p.class() >= 1),
                k if k == props::p::BICYCLE => whose(at, &has, id as u64, &|p| p.age(clock) > 9.0 && p.age(clock) < 70.0),
                k if k == props::p::CART => whose(at, &has, id as u64, &|p| p.adult(clock) && matches!(p.role, Role::Trader | Role::Porter | Role::Farmer | Role::Miller | Role::Labourer | Role::Mason | Role::Woodcutter | Role::Miner | Role::Keeper | Role::Smith) || old && p.adult(clock) && p.class() >= 3),
                _ => 0,
            };
            let tier = if owner != 0 { people[owner as usize].class() } else { (t.wealth * 4.0) as u8 };
            let make = make_of(*kind, t.culture, tier, id);
            let y = t.h2[j] as f32 * 0.5 + 1.0;
            // it stands the way the traffic goes on that side
            let mut yaw = -face * std::f32::consts::FRAC_PI_2;
            if let Some((l, _, _)) = net.near(at) {
                let l = &net.links[l as usize];
                let (a, b) = (net.nodes[l.a as usize], net.nodes[l.b as usize]);
                let d = (b - a).normalize_or(Vec2::X);
                let side = (at - a).dot(road::right(d)) > 0.0;
                let d = if side != net.left { d } else { -d };
                yaw = yaw_of(Vec3::new(d.x, 0.0, d.y));
            }
            let mut v = Vehicle::new(id, make, t.culture, tier, hash(t.seed, &[id as i64]) as u32, Vec3::new(*x, y, *z), yaw);
            v.owner = owner;
            // a street of the poor is not worth locking
            v.locked = v.spec().motor() && owner != 0 && hash01(id as u64, &[0x10C]) < 0.55 + 0.1 * tier as f32;
            if owner != 0 {
                has.insert(owner);
            }
            if *kind == props::p::CAR {
                cars.push(id);
            }
            self.put(v);
        }
        if !modern {
            return;
        }
        // ---- the watch, the hospital, the fire house and the post have their own
        let taken = |f: &Fleet, at: Vec2, m: Make| !Fleet::room(&f.about(at, 9.0, 0), at, m.spec().half().z);
        for (l, lot) in t.lots.iter().enumerate() {
            let what: &[Make] = match lot.order.arch {
                arch::WATCH_HOUSE => &[Make::Cruiser, Make::Cruiser],
                arch::HOSPITAL => &[Make::Ambulance, Make::Ambulance],
                arch::CLINIC => &[Make::Ambulance],
                arch::FIRE_STATION => &[Make::FireEngine],
                arch::POST_OFFICE => &[Make::Kei, Make::Scooter],
                arch::GARAGE => &[Make::Pickup],
                arch::WAREHOUSE => &[Make::Lorry],
                _ => continue,
            };
            if !land.stands((ti, l as u16)) {
                continue;
            }
            for (n, make) in what.iter().enumerate() {
                let Some(s) = net.kerbs(door(l), 60.0).into_iter().find(|s| !taken(self, s.at, *make)) else { break };
                let id = self.number();
                let y = land.level(s.at.x, s.at.y);
                let mut v = Vehicle::new(id, *make, t.culture, 2 + (t.wealth > 0.6) as u8, hash(t.seed, &[l as i64, n as i64, 0xCA2]) as u32, Vec3::new(s.at.x, y, s.at.y), yaw_of(Vec3::new(s.dir.x, 0.0, s.dir.y)));
                (v.house, v.locked, v.fuel) = (Some((ti, l as u16)), true, 0.9);
                self.put(v);
            }
        }
        // ---- and people who live there keep theirs by the kerb
        let room = net.slots.len() * 45 / 100;
        let mut n = cars.len();
        for l in 0..t.lots.len() {
            let Some(v) = homes.get(&(ti, l as u16)) else { continue };
            for id in v.iter().filter(|i| adult(i)) {
                if n >= room {
                    return;
                }
                let p = &people[*id as usize];
                let c = p.class();
                if has.contains(id) || hash01(*id as u64 ^ 0x0CA2, &[]) > [0.08, 0.22, 0.42, 0.56, 0.70][c as usize] {
                    continue;
                }
                let make = match (p.role, make_of(props::p::CAR, t.culture, c, hash(*id as u64, &[3]) as u32)) {
                    // a taxi is a trade
                    (_, Make::Taxi) if hash01(*id as u64, &[5]) < 0.5 => Make::City,
                    // and nobody goes home in a lorry
                    (_, Make::Lorry) => Make::Kei,
                    (Role::Trader | Role::Builder | Role::Mason | Role::Farmer, _) => Make::Pickup,
                    (_, m) => m,
                };
                let Some(s) = net.kerbs(door(l), 48.0).into_iter().find(|s| !taken(self, s.at, make)) else { continue };
                let k = self.number();
                let y = land.level(s.at.x, s.at.y);
                let mut v = Vehicle::new(k, make, t.culture, c, hash(*id as u64, &[0xCA2]) as u32, Vec3::new(s.at.x, y, s.at.y), yaw_of(Vec3::new(s.dir.x, 0.0, s.dir.y)));
                (v.owner, v.locked) = (*id, hash01(k as u64, &[0x10C]) < 0.55 + 0.1 * c as f32);
                has.insert(*id);
                n += 1;
                self.put(v);
            }
        }
    }

    /// A prop seen for the first time: which vehicle that is. Nothing if it is one no longer.
    pub fn wake(&mut self, q: &Prop, land: &Land, people: &[Person], lots: &Lots, clock: &Clock) -> Option<Vid> {
        if self.gone.contains(&q.id) {
            return None;
        }
        if self.all.contains_key(&q.id) {
            return Some(q.id);
        }
        let house = land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        let arch = house.map(|(t, l)| land.towns[t as usize].lots[l as usize].order.arch);
        let mut make = make_of(q.kind, q.culture, q.tier, q.id);
        if q.kind == props::p::CAR && arch == Some(arch::FIRE_STATION) {
            make = Make::FireEngine;
        }
        // whoever left it here: the keeper of the house, a customer, somebody parked for the day
        let owner = (q.owner != 0).then_some(q.owner).unwrap_or_else(|| {
            let Some((t, l)) = house else { return 0 };
            let firm = lots.get(&(t, l));
            match arch {
                Some(arch::FIRE_STATION) => 0,
                _ if matches!(q.kind, k if k == props::p::BOAT || k == props::p::CART) => firm.map_or(0, |f| f.staff.iter().copied().find(|i| *i > PLAYER).unwrap_or(f.owner)),
                _ => {
                    let v: Vec<Id> = people.iter().filter(|p| p.town == t && p.alive() && p.id > PLAYER && p.adult(clock) && p.class() >= 1 && p.role != Role::Stock && self.of(p.id).is_empty()).map(|p| p.id).collect();
                    if v.is_empty() { 0 } else { v[(hash(q.id as u64, &[9]) % v.len() as u64) as usize] }
                }
            }
        });
        let tier = if owner > PLAYER { people[owner as usize].class() } else { q.tier };
        let mut v = Vehicle::new(q.id, make, q.culture, tier, q.seed, Vec3::from(q.pos), q.yaw);
        v.owner = owner;
        v.house = house.filter(|_| owner == 0 && q.owner == 0);
        v.locked = v.spec().motor() && owner > PLAYER && hash01(q.id as u64, &[0x10C]) < 0.7;
        if q.owner == PLAYER {
            v.touched = true;
        }
        Some(self.put(v))
    }

    /// Everything there is, to be written down. Whoever is driving in sight of the player will have
    /// got there by the time anybody looks again.
    pub fn ledger(&self) -> Ledger {
        let put = |v: &Vehicle| {
            let mut v = Vehicle { told: vec![], team: vec![], crew: [0; 6], auto: None, ..v.clone() };
            if let Some(a) = self.get(v.id).and_then(|v| v.auto.as_ref()) {
                (v.pos, v.yaw) = a.end;
                v.arrive(a.left(Vec2::new(v.pos.x, v.pos.z)));
            }
            v
        };
        Ledger {
            all: self.all.values().map(|v| put(v)).collect(),
            gone: self.gone.iter().copied().collect(),
            trips: self.trips.iter().filter(|t| self.get(t.1.id).is_some_and(|v| v.auto.is_none())).map(|t| (*t.0, t.1.clone())).collect(),
            next: self.next,
            stocked: true,
        }
    }
    /// Somebody goes by another number from now on.
    pub fn rename(&mut self, re: impl Fn(&mut Id)) {
        for v in self.all.values_mut() {
            re(&mut v.owner);
            re(&mut v.thief);
            if let Some(l) = &mut v.lent {
                re(&mut l.0);
            }
            v.crew.iter_mut().for_each(&re);
            if let Some(a) = &mut v.auto {
                re(&mut a.who);
            }
        }
        self.owns = std::mem::take(&mut self.owns).into_iter().map(|(mut k, v)| { re(&mut k); (k, v) }).collect();
        self.trips = std::mem::take(&mut self.trips).into_iter().map(|(mut k, v)| { re(&mut k); (k, v) }).collect();
        self.owns.remove(&0);
    }
    pub fn restore(k: Ledger) -> Fleet {
        let mut f = Fleet { gone: k.gone.into_iter().collect(), trips: k.trips.into_iter().collect(), next: k.next, ..Default::default() };
        for v in k.all {
            f.put(v);
        }
        f
    }
}
