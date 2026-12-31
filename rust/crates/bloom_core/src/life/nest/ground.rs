//! What of a nest one cannot walk through, though it is no part of the house: the machines, the cages and their doors, the leaves, those along the walls. It is put on the ground there as boxes, column by column, as the
//! machines of a scrap works are (`life/mill/house.rs`), so that feet, paths, chains and whatever flies know of it. What opens and shuts has a number of its own, and is taken away and put back as it does.

use super::{At, Form, Nest, Works};
use crate::civ::own::nest::numbers::BELT;
use crate::civ::own::nest::plan;
use crate::civ::own::mill::course::boxed;
use crate::life::person::Id;
use crate::life::stage::Stage;
use crate::rng::hash;
use bloom_mill::nest::score;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// How wide a cage is, from its middle to its bars.
const BARS: f32 = 1.46;
/// From how far off all of it is there, metres.
const NEAR: f32 = 130.0;
const MARK: u32 = 0x6E00_0000;

type Solid = [f32; 6];

fn around(at: &Affine3A, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    boxed(at, &[lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]])
}
/// All that never moves, in the nest's own room.
fn still() -> &'static Vec<Solid> {
    static S: OnceLock<Vec<Solid>> = OnceLock::new();
    S.get_or_init(|| {
        let l = plan();
        let mut v = vec![];
        for s in &l.works {
            let m = s.room();
            // (how wide what stands on its foot is, and how high)
            let (r, h) = match s.what {
                Works::Turn => (1.05, 2.3), Works::Roll => (1.15, 2.4), Works::Set | Works::Crown | Works::Fit | Works::Tap => (0.85, 2.4), Works::Glass => (0.95, 2.6), Works::Square => (1.15, 2.2), Works::Undo => (1.2, 2.3),
                Works::Vat => (0.95, 2.1), Works::Thread | Works::Helm => (0.75, 2.2), Works::Comb => (0.9, 1.4), Works::Table => (0.55, 1.0), Works::Count | Works::Hang | Works::Let => (0.0, 0.0),
            };
            if r > 0.0 { v.push(around(&m, [-r, 0.0, -r], [r, h, r])); }
            // the two that carry the beam, what stands before it to be lain on, and the desk
            if score::railed(s.what) { for x in [-1.0f32, 1.0] { v.push(around(&m, [x * 2.90 - 0.28, 0.0, 0.25], [x * 2.90 + 0.28, 3.2, 0.95])); } }
            if !matches!(s.what, Works::Count | Works::Hang | Works::Let) { let c = score::CRADLE; v.push(around(&m, [c.x - 0.38, 0.0, c.z - 1.02], [c.x + 0.38, score::LIES, c.z + 1.02])); }
            v.push(desk(&m));
        }
        for (at, yaw) in &l.idols { v.push(around(&Affine3A::from_rotation_translation(Quat::from_rotation_y(*yaw), *at), [-0.95, 0.0, -0.80], [0.95, 3.4, 0.72])); }
        for s in l.seats(Form::Posted) { v.push(around(s, [-0.42, -0.55, -0.36], [0.42, 2.6, 0.42])); }
        for s in l.seats(Form::Voiced) { v.push(around(s, [-0.40, -0.10, -0.05], [0.40, 0.74, 0.55])); }
        for s in l.seats(Form::Tapped) { v.push(around(s, [-0.45, -0.45, 0.22], [0.45, 2.1, 0.80])); }
        for s in l.seats(Form::Reeded) { v.push(around(s, [-0.50, -0.05, 0.28], [0.50, 2.1, 1.60])); }
        for s in l.seats(Form::Spun) { v.push(around(s, [-0.52, -0.40, -1.26], [0.52, 1.50, 0.40])); }
        for s in l.seats(Form::Jarred) { v.push(around(s, [-0.58, -0.35, -0.58], [0.58, 2.3, 0.58])); }
        // the belt that the stones drop on, and the wheel at the end of it
        v.push([BELT.0 - 0.45, -37.0, BELT.1, BELT.0 + 0.45, -36.4, BELT.1 + BELT.2]);
        v.push([BELT.0 - 0.60, -37.0, BELT.1 + BELT.2, BELT.0 + 0.60, -35.2, BELT.1 + BELT.2 + 1.2]);
        // the bars of the cages, all but their doors
        for c in 0..cages() { let m = cage(c); for i in 0..RING { if i != 0 { v.push(bars(&m, i)); } } }
        v
    })
}
/// Whatever never moves and is in the way of somebody who stands there, in the nest's own room.
#[cfg(test)]
pub(super) fn in_the_way(at: Vec3) -> Option<[f32; 6]> {
    still().iter().find(|b| at.x > b[0] - 0.12 && at.x < b[3] + 0.12 && at.z > b[2] - 0.12 && at.z < b[5] + 0.12 && at.y + 1.6 > b[1] && at.y + 0.4 < b[4]).copied()
}
const RING: usize = 10;
pub fn cages() -> u16 {
    plan().seats(Form::Caged).len() as u16 / 2
}
/// One of the cages: its middle, and which way its door is.
pub fn cage(c: u16) -> Affine3A {
    let s = &plan().seats(Form::Caged)[c as usize * 2];
    Affine3A { translation: super::hunt::cage_middle(c).into(), ..*s }
}
/// So much of the ring of one; the door is where nought is.
fn bars(m: &Affine3A, i: usize) -> Solid {
    let a = i as f32 / RING as f32 * TAU;
    let (x, z) = (a.sin() * BARS, -a.cos() * BARS);
    around(m, [x - 0.40, 0.0, z - 0.40], [x + 0.40, 2.6, z + 0.40]).map_mid(0.42)
}
trait Thin { fn map_mid(self, k: f32) -> Self; }
impl Thin for Solid {
    /// (bars are thin: only the middle of what they stand in)
    fn map_mid(self, k: f32) -> Solid {
        let (cx, cz) = ((self[0] + self[3]) * 0.5, (self[2] + self[5]) * 0.5);
        [cx - k, self[1], cz - k, cx + k, self[4], cz + k]
    }
}
/// The desk of a machine: where one lays one's hand on it.
pub fn desk(room: &Affine3A) -> Solid {
    let h = score::HAND;
    around(room, [h.x - 0.38, 0.0, h.z + 0.36], [h.x + 0.38, 1.18, h.z + 0.94])
}
/// One of the leaves over the bays, as it stands when it is shut.
pub fn leaf(n: u16) -> Option<Solid> {
    plan().seats(Form::Leaved).get(n as usize).map(|s| around(s, [-0.98, 0.0, -0.18], [0.98, 2.8, 0.30]))
}

impl Nest {
    /// Is that cage shut? As long as somebody is in it; and the player's own as long as nobody has lifted the catch.
    pub fn is_shut(&self, c: u16) -> bool {
        self.yours == Some(c) || self.in_cage(c).iter().any(|w| w.is_some())
    }
    /// Who sits in one of the cages.
    pub fn in_cage(&self, c: u16) -> [Option<Id>; 2] {
        [0, 1].map(|k| self.held.iter().find(|h| match h.1.at { At::Seat(Form::Caged, n) => n == c * 2 + k, At::Led(Works::Count, t) => t < 0.0 && h.1.cage == c * 2 + k, _ => false }).map(|h| *h.0))
    }
    /// Who is one of the leaves.
    pub fn in_leaf(&self, n: u16) -> Option<Id> {
        self.held.iter().find(|h| h.1.at == At::Seat(Form::Leaved, n)).map(|h| *h.0)
    }
    /// Would one walk into that leaf?
    pub fn leaf_is_shut(&self, n: u16) -> bool {
        self.in_leaf(n).is_some() && self.leaves.get(n as usize).copied().unwrap_or(0.0) < 0.55
    }
}

impl Stage {
    /// Twice a second: wherever the ground of the nest one is near has been unpacked, all that stands in it is put on it; and what has opened is taken off, and what has shut is put back.
    pub(in crate::life) fn stands_in_the_nest(&mut self) {
        let Some(nest) = self.soc.nest_seen else { self.stood = Default::default(); return };
        let Some(room) = self.soc.nest_room(nest) else { return };
        let Some(n) = self.soc.nest(nest) else { return };
        let id = MARK | (hash(0x6E, &[nest as i64]) & 0xFFFF) as u32;
        // ---- which of the doors are shut: a number each
        let mut doors: Vec<(u32, Solid)> = vec![];
        for c in 0..cages() { if n.is_shut(c) { doors.push((id | 0x10_0000 | c as u32, bars(&cage(c), 0))); } }
        for k in 0..plan().seats(Form::Leaved).len() as u16 { if n.leaf_is_shut(k) { if let Some(b) = leaf(k) { doors.push((id | 0x20_0000 | k as u32, b)); } } }
        let now: Vec<u32> = doors.iter().map(|d| d.0).collect();
        let changed = now != self.stood;
        self.stood = now;
        let c = self.you.pos;
        let mid = room.transform_point3(Vec3::new(48.0, 0.0, 56.0));
        if (mid.x - c.x).hypot(mid.z - c.z) > NEAR + 60.0 { return }
        let (a, b) = (room.transform_point3(Vec3::ZERO), room.transform_point3(Vec3::new(96.0, 0.0, 112.0)));
        let (lo, hi) = (a.min(b), a.max(b));
        for z in lo.z as i32 >> 5..=hi.z as i32 >> 5 { for x in lo.x as i32 >> 5..=hi.x as i32 >> 5 {
            let Some(col) = self.store.col(x, z) else { continue };
            let new = col.try_read().is_some_and(|c| !c.guests.iter().any(|g| g.0 == id));
            if !new && !changed { continue }
            let (x0, z0, x1, z1) = ((x << 5) as f32 - 1.3, (z << 5) as f32 - 1.3, ((x + 1) << 5) as f32 + 1.3, ((z + 1) << 5) as f32 + 1.3);
            let here = |b: &Solid| b[0] < x1 && b[3] > x0 && b[2] < z1 && b[5] > z0;
            let mut v: Vec<(u32, Solid)> = doors.iter().map(|(k, b)| (*k, boxed(&room, b))).filter(|q| here(&q.1)).collect();
            if new {
                v.extend(still().iter().map(|b| boxed(&room, b)).filter(here).map(|b| (id, b)));
                // (a column with nothing in it says so with a box that nobody ever meets)
                if !v.iter().any(|q| q.0 == id) { v.push((id, [x0, -99.0, z0, x0 + 0.1, -98.9, z0 + 0.1])); }
            }
            let mut c = col.write();
            c.guests.retain(|g| g.0 & 0xFF30_0000 != MARK | 0x10_0000 && g.0 & 0xFF30_0000 != MARK | 0x20_0000);
            c.guests.extend(v);
            c.ground = c.ground.wrapping_add(1);
        } }
    }
    /// The leaves over the bays: each opens for whoever belongs there, and for whoever she has been asked to let through; and shuts again.
    pub(in crate::life) fn leaves_swing(&mut self, dt: f32) {
        let Some(nest) = self.soc.nest_seen else { return };
        let Some(room) = self.soc.nest_room(nest) else { return };
        let back = room.inverse();
        let seats = plan().seats(Form::Leaved);
        let mut near: Vec<Vec3> = self.live.iter().flatten().filter(|a| self.soc.p(a.id).bare_faced() && a.fast.is_none()).map(|a| back.transform_point3(a.pos)).collect();
        let Some(n) = self.soc.nest_mut(nest) else { return };
        near.extend(n.bearers.iter().filter(|b| b.job.is_some()).map(|b| Vec3::from(b.at)));
        n.leaves.resize(seats.len(), 0.0);
        n.asked.resize(seats.len(), 0.0);
        let mut heard = vec![];
        for (i, s) in seats.iter().enumerate() {
            let at = Vec3::from(s.translation);
            n.asked[i] = (n.asked[i] - dt).max(0.0);
            let open = n.desk.doors == 1 || n.desk.doors != 2 && (n.asked[i] > 0.0 || near.iter().any(|p| (p.y - at.y).abs() < 2.0 && (p.x - at.x).hypot(p.z - at.z) < 2.3));
            let was = n.leaves[i];
            n.leaves[i] = (was + if open { dt * 1.1 } else { -dt * 0.8 }).clamp(0.0, 1.0);
            if (was < 0.02 && n.leaves[i] >= 0.02 || was > 0.98 && n.leaves[i] <= 0.98) && n.held.values().any(|h| h.at == At::Seat(Form::Leaved, i as u16)) { heard.push(at); }
        }
        for at in heard { self.events.push(crate::life::stage::Event::Sound { name: "nest.leaf", at: room.transform_point3(at + Vec3::Y * 1.4), loud: 0.6 }); }
    }
}
/// How a leaf stands that is so far open: in its own seat's room, round its hinge.
pub fn swung(open: f32) -> Affine3A {
    let hinge = Vec3::new(-0.95, 0.0, 0.10);
    let k = open * open * (3.0 - 2.0 * open);
    Affine3A::from_translation(hinge) * Affine3A::from_rotation_y(1.45 * k) * Affine3A::from_translation(-hinge)
}
