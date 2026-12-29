//! What has grown in a scrap works, put up: backbones, ribs, claws, spines out of the walls, pipe in bandages. Where there is any of it says the house (`civ/own/mill/growth.rs`), what it looks like the
//! machines' crate (`bloom_mill/src/growth.rs`). One storey is one thing to draw, and it stands there and does nothing.
//!
//! What is under the street stands as long as somebody is in the house ([`Grown`]). The bones on which its front stands, and its hall, are there for whoever comes along the street as well ([`Fronts`]): one
//! sees them from the other end of it, long before the works has anything to say.

use crate::heads::round_it;
use crate::mill::{Cooked, Floor, Kind};
use crate::mill_lamps::LAMP;
use crate::works::{Here, Moment};
use bloom_core::civ::land::Land;
use bloom_core::civ::own::{great::is_great, machina::{unmakes, RECLAIM_YARD}};
use bloom_core::civ::own::mill::{course, growth, numbers};
use bloom_core::world::chunk::{Reader, Store};
use glam::{Affine3A, Vec3};
use godot::prelude::*;
use std::sync::Arc;

/// What the millwright calls it; which storey it is says the variant.
pub const MAKE: &str = "house growth";
/// Numbers on the sheet: what is under the street goes with the lamps of the house, and when those go; the fronts have numbers of their own.
const GROWN: u64 = LAMP | 0x4000;
const FRONT: u64 = 1 << 45;
/// So many places of the lattice of light are looked at in one picture.
const LOOKS: usize = 40;
/// So far off one sees what a front stands on, metres from its walls; and how far one goes before one looks round for others.
const FAR: f32 = 190.0;
const STEP: f32 = 9.0;
/// So near to its walls, metres, what stands under the street is made ready.
const SOON: f32 = 16.0;

/// One storey, for the millwright.
pub fn model(k: &Kind) -> Option<Cooked> {
    let s = growth::storeys(k.house).get(k.variant as usize)?;
    let r = bloom_mill::growth::storey(s, k.house, 0x6120 + k.variant as u64 * 31 + k.house as u64);
    let (lo, hi) = r.bounds();
    Some(Cooked::of(r, lo - 0.6, hi + 0.6))
}
fn kind(house: u8, storey: usize) -> Kind {
    Kind { make: MAKE, variant: storey as u8, house, long: 0 }
}
/// Its light: all of it the first time, and then a little of it in every picture, for somebody may have put a lamp out. `lit`: nought it never was; else one more than how far one has got.
fn lights(key: u64, lit: &mut usize, floor: &mut Floor, store: &Arc<Store>) {
    let r = &mut Reader::new(store);
    let (from, many) = if *lit == 0 { (0, usize::MAX / 2) } else { (*lit - 1, LOOKS) };
    let n = floor.light_some(key, from, many, &mut |p| round_it(r, p));
    *lit = if from + many.min(n) >= n { 1 } else { from + many + 1 };
}

/// What stands of it under the street, and how far its light has been looked at: storey by storey.
#[derive(Default)]
pub struct Grown {
    stands: Vec<Option<(usize, bool)>>,
}
impl Grown {
    /// Once in every picture.
    pub fn show(&mut self, h: &Here, m: &mut Moment) {
        let q = numbers::house(h.house);
        let p = h.room.inverse().transform_point3(m.eye);
        self.stands.resize(q.decks.len() + 1, None);
        // (the shaft is open from the hall to the fire: whoever is in the hall, or under it, may see any of it)
        let inside = p.x > 0.0 && p.x < q.w as f32 && p.z > 0.0 && p.z < q.d as f32 && (p.y < 0.5 || p.x > q.hut.0 as f32 && p.x < q.hut.2 as f32 + 1.0 && p.z > q.hut.1 as f32 && p.z < q.hut.3 as f32 + 1.0);
        let soon = p.x > -SOON && p.x < q.w as f32 + SOON && p.z > -SOON && p.z < q.d as f32 + SOON;
        for i in 1..self.stands.len() {
            let key = GROWN | h.no << 32 | i as u64;
            let Some((lit, shown)) = &mut self.stands[i] else {
                // (it takes a second or two to put one up, and longer on a busy machine: that is begun while one is still in the street)
                if (inside || soon) && m.floor.put(key, kind(h.house, i), h.room, m.on, false) {
                    self.stands[i] = Some((0, inside));
                    if !inside { if let Some(n) = m.floor.node(key) { n.set_visible(false); } }
                }
                continue;
            };
            if inside != *shown { *shown = inside; if let Some(n) = m.floor.node(key) { n.set_visible(inside); } }
            if inside { lights(key, lit, m.floor, m.store); }
        }
    }
}

/// One front that somebody may see.
struct Front {
    key: u64,
    lot: (u16, u16),
    house: u8,
    room: Affine3A,
    /// how far its light has been looked at, if it stands
    lit: Option<usize>,
    /// it belongs to no town: a house to try things out in
    alone: bool,
}
/// Every front there is within sight.
#[derive(Default)]
pub struct Fronts {
    all: Vec<Front>,
    from: Option<Vec3>,
    next: u64,
}
impl Fronts {
    /// Which there are, whenever one has gone on a little.
    pub fn hear(&mut self, land: Option<&Land>, eye: Vec3) {
        let Some(land) = land else { return };
        if self.from.is_some_and(|f| f.distance(eye) < STEP) { return; }
        self.from = Some(eye);
        let mut there = vec![];
        for (i, t) in land.towns.iter().enumerate() {
            if ((t.x0 + t.n / 2) as f32 - eye.x).hypot((t.z0 + t.n / 2) as f32 - eye.z) > t.radius + FAR + 40.0 { continue; }
            for (j, l) in t.lots.iter().enumerate().filter(|(_, l)| unmakes(l.order.arch) && !is_great(l.order.arch)) {
                let lot = (i as u16, j as u16);
                let (w, d) = l.stand.span();
                let off = (l.stand.x as f32 - eye.x).max(eye.x - (l.stand.x + w) as f32).max(0.0).hypot((l.stand.z as f32 - eye.z).max(eye.z - (l.stand.z + d) as f32).max(0.0));
                if off < FAR && land.stands(lot) { there.push((lot, (l.order.arch == RECLAIM_YARD) as u8, course::in_the_world(&l.stand))); }
            }
        }
        for (lot, house, room) in &there {
            if self.all.iter().any(|f| f.lot == *lot && f.lit != Some(usize::MAX)) { continue; }
            self.next += 1;
            self.all.push(Front { key: FRONT | self.next, lot: *lot, house: *house, room: *room, lit: None, alone: false });
        }
        // (whoever is out of sight is taken down in the next picture)
        for f in self.all.iter_mut().filter(|f| !f.alone) { if !there.iter().any(|t| t.0 == f.lot) { f.lit = Some(usize::MAX); } }
    }
    /// A house that the works has something to say of has a front, whether it stands in a town or not.
    pub fn has(&mut self, lot: (u16, u16), house: u8, room: Affine3A) {
        if self.all.iter().any(|f| f.lot == lot) { return; }
        self.next += 1;
        self.all.push(Front { key: FRONT | self.next, lot, house, room, lit: None, alone: true });
    }
    /// Once in every picture.
    pub fn show(&mut self, floor: &mut Floor, on: &mut Gd<Node3D>, store: &Arc<Store>) {
        let gone: Vec<u64> = self.all.iter().filter(|f| f.lit == Some(usize::MAX)).map(|f| f.key).collect();
        if !gone.is_empty() { floor.keep(|k| !gone.contains(&k)); self.all.retain(|f| !gone.contains(&f.key)); }
        for f in &mut self.all {
            match &mut f.lit {
                None => if floor.put(f.key, kind(f.house, 0), f.room, on, false) { f.lit = Some(0); },
                Some(lit) => lights(f.key, lit, floor, store),
            }
        }
    }
}
