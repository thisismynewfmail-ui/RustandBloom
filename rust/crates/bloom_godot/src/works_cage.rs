//! The cage in which one goes up and down in a scrap works who hangs on nothing. It goes by itself, by the clock of the house (`civ/own/mill/numbers.rs`, `House::caged`): down past every floor and up again,
//! and wherever it stops its gate stands open for as long as it takes to count to nine. What it looks like is in `bloom_mill/src/cage.rs`.
//!
//! Whoever is in it when the gate shuts goes along ([`Works::rides`]): one may walk about in it, and gets out again where it opens. It waits for nobody; whoever stands in its well when it comes is put out
//! before the door ([`Works::is_in_its_way`]).

use crate::conv;
use crate::mill::{Cooked, Kind};
use crate::mill_lamps::LAMP;
use crate::works::{Here, Moment, Works};
use crate::world::BloomWorld;
use bloom_core::civ::own::mill::numbers::{self, House};
use bloom_mill::cage::{self, EYE, HIGH, TURNS};
use glam::{Affine3A, Vec3};
use godot::prelude::*;

/// What the millwright calls it, and what it hangs from.
const CAGE: &str = "house cage";
const GALLOWS: &str = "house gallows";
/// Its numbers on the sheet: they go with the lamps of the house.
const KEY: u64 = LAMP | 0x2000;

pub fn ours(make: &str) -> bool {
    matches!(make, CAGE | GALLOWS)
}
pub fn model(k: &Kind) -> Option<Cooked> {
    let r = if k.make == CAGE { cage::cage(k.house) } else { cage::gallows(k.house, k.long as f32 / 100.0) };
    let (lo, hi) = r.bounds();
    Some(Cooked::of(r, lo - 0.6, hi + 0.6))
}

/// The cage of a house, as it is at this moment.
#[derive(Clone, Copy, Debug)]
pub struct Caged {
    room: Affine3A,
    /// its well, in the house's room: from corner to corner
    lo: Vec3,
    hi: Vec3,
    out: Vec3,
    /// how high its floor is in that room, how fast it goes, and how far its gate is open, 0 .. 1
    y: f32,
    pub goes: f32,
    pub open: f32,
}
/// How high over the uppermost floor the wheel is.
const WHEEL: f32 = 5.6;
fn caged(house: &House, room: Affine3A, now: f64) -> Option<Caged> {
    let ((x0, z0, x1, z1), out, _) = house.cage()?;
    let (y, goes, open) = house.caged(now);
    Some(Caged { room, lo: Vec3::new(x0 as f32, 0.0, z0 as f32), hi: Vec3::new(x1 as f32 + 1.0, 0.0, z1 as f32 + 1.0), out: numbers::way(out), y, goes, open })
}
impl Caged {
    /// Where somebody in it is who would be there: between its ribs, on its floor.
    pub fn holds(&self, at: Vec3) -> Vec3 {
        let p = self.room.inverse().transform_point3(at);
        let (lo, hi) = (self.lo + 0.34, self.hi - 0.34);
        self.room.transform_point3(Vec3::new(p.x.clamp(lo.x, hi.x), self.y, p.z.clamp(lo.z, hi.z)))
    }
    fn within(&self, p: Vec3, by: f32) -> bool {
        p.x > self.lo.x + by && p.x < self.hi.x - by && p.z > self.lo.z + by && p.z < self.hi.z - by
    }
}

impl Works {
    /// The cage somebody is in whose gate is shut, or shuts: they go where it goes.
    pub fn rides(&self, at: Vec3) -> Option<Caged> {
        self.in_sight().filter_map(|(h, _)| caged(numbers::house(h.house), h.room, h.now)).find(|c| {
            let p = c.room.inverse().transform_point3(at);
            c.open < 0.55 && c.within(p, 0.05) && (-0.45..1.4).contains(&(p.y - c.y))
        })
    }
    /// It comes down on somebody, or up under them, who stands in its well: which way that puts them, and how fast.
    pub fn is_in_its_way(&self, at: Vec3, tall: f32) -> Vec3 {
        self.in_sight().filter_map(|(h, _)| caged(numbers::house(h.house), h.room, h.now)).find_map(|c| {
            let p = c.room.inverse().transform_point3(at);
            let under = c.goes < -0.05 && (0.0..tall + 0.7).contains(&(c.y - p.y));
            let over = c.goes > 0.05 && (0.0..0.9 + HIGH).contains(&(p.y - c.y)) && p.y - c.y > 1.4;
            (c.within(p, -0.2) && (under || over)).then(|| c.room.transform_vector3(c.out) * 2.6)
        }).unwrap_or(Vec3::ZERO)
    }
}

/// What there is of it to be seen.
#[derive(Default)]
pub struct Cage {
    parts: Option<[(usize, Affine3A); 3]>,
    wheel: Option<usize>,
    lit: [usize; 2],
}
impl Cage {
    /// Once in every picture.
    pub fn show(&mut self, h: &Here, m: &mut Moment) {
        let q = numbers::house(h.house);
        let Some(c) = caged(q, h.room, h.now) else { return };
        let Some((_, out, stops)) = q.cage() else { return };
        let (top, long) = (stops[0] as f32 + 1.0 + WHEEL, (stops[0] - stops[stops.len() - 1]) as f32 + WHEEL + 0.5);
        let mid = (c.lo + c.hi) * 0.5;
        if m.eye.distance(h.room.transform_point3(mid.with_y(c.y))) > 70.0 { return; }
        // ---- the rails, and the wheel at the top of them
        let key = KEY | h.no << 32;
        let stands = |y: f32| h.room * numbers::stands((mid.x, mid.z), y, out);
        if !m.floor.put(key, Kind { make: GALLOWS, variant: 0, house: h.house, long: (long * 100.0) as u32 }, stands(top), m.on, false) { return; }
        if self.wheel.is_none() { self.wheel = m.floor.rig(key).and_then(|r| r.has("wheel")).map(|b| b as usize); }
        let rope = top - 0.38 - (c.y + EYE);
        if let Some(b) = self.wheel { m.floor.part(key, b, &Affine3A::from_rotation_z(rope / 0.36), 0.0, 0.0); }
        // ---- the cage (its rope is as long as there is of it, and is seen wherever it goes by)
        let k = key | 1;
        let kind = Kind { make: CAGE, variant: 0, house: h.house, long: 0 };
        if !m.floor.put_in(k, kind, stands(c.y), Some((Vec3::new(-1.5, -0.8, -1.8), Vec3::new(1.5, long + 1.0, 1.5))), m.on, false) { return; }
        if self.parts.is_none() {
            let Some(r) = m.floor.rig(k) else { return };
            let f = r.solve(&r.still(), &[]);
            self.parts = Some(["gate.l", "gate.r", "rope"].map(|n| { let b = r.bone(n) as usize; (b, f.bones[b]) }));
        }
        let Some(p) = &self.parts else { return };
        // (it shuts slowly and all at once)
        let turn = c.open * c.open * (3.0 - 2.0 * c.open) * TURNS.to_radians();
        for ((b, at), s) in [p[0], p[1]].iter().zip([1.0f32, -1.0]) { m.floor.part(k, *b, &(*at * Affine3A::from_rotation_y(turn * s)), 0.0, 0.0); }
        m.floor.part(k, p[2].0, &(p[2].1 * Affine3A::from_scale(Vec3::new(1.0, rope.max(0.05), 1.0))), 0.0, 0.0);
        m.floor.part(k, 0, &Affine3A::IDENTITY, 0.0, 0.8);
        // ---- its light goes with it
        let hue = if h.house == 1 { [1.0, 0.12, 0.05] } else { [1.0, 0.50, 0.16] };
        m.air.lamp(k, h.room.transform_point3(mid.with_y(c.y + 2.86)), hue.map(|v: f32| v * 0.8), 5.0);
        let r = &mut bloom_core::world::chunk::Reader::new(m.store);
        for (i, k) in [key, k].into_iter().enumerate() {
            let many = if self.lit[i] == 0 { usize::MAX / 2 } else { 16 };
            let from = self.lit[i].saturating_sub(1);
            let n = m.floor.light_some(k, from, many, &mut |p| crate::heads::round_it(r, p));
            self.lit[i] = if from + many.min(n) >= n { 1 } else { from + many + 1 };
        }
        // ---- and one hears it
        let at = h.room.transform_point3(mid.with_y(c.y));
        if c.goes.abs() > 0.05 && at.distance(m.eye) < 24.0 { m.hums.push((k, "arm.on.mill.chainrun", at, 0.16 + 0.10 * c.goes.abs(), 0.72 + 0.10 * c.goes.abs())); }
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// The cage of the works one is in: the middle of its floor just now (`mid`), where one waits for it at that height (`door`), how fast it goes, upward more than nought (`goes`), how far its gate is
    /// open, 0 .. 1 (`open`), and how high the floors are at which it stops, in the house's own room, from the top down (`stops`). Empty, where there is none.
    #[func]
    fn works_cage(&self) -> VarDictionary {
        let Some((h, _)) = self.works.in_sight().next() else { return VarDictionary::new() };
        let q = numbers::house(h.house);
        let (Some(c), Some((_, _, stops))) = (caged(q, h.room, h.now), q.cage()) else { return VarDictionary::new() };
        let mid = ((c.lo + c.hi) * 0.5).with_y(c.y);
        let at = |p: Vec3| conv::v3(h.room.transform_point3(p));
        vdict! { "mid" => at(mid), "door" => at(mid + c.out * 1.75), "goes" => c.goes, "open" => c.open, "stops" => &stops.iter().map(|f| *f as f32 + 1.0).collect::<PackedFloat32Array>() }
    }
}
