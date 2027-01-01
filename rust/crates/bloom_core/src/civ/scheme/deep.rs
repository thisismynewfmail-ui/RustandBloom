//! Deepworks. There is a hole, and everything else is there because of it. Rails from the hole to the hammers and from the hammers to the gate; rows for the people who go down, all of a length,
//! all with their backs to the next; the canteen where the shift ends; what came up and was no use, in heaps, downwind if anybody thought of that; and the managers on the hill, above the dust.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use std::f32::consts::PI;

pub struct Deep;

const ROWS: Row = wall(&[(ROW_HOUSE, 6), (TENEMENT, 1)], (7, 9), (9, 12), (2, 2), 7);
const BARRACK: Row = wall(&[(TENEMENT, 3), (ROW_HOUSE, 3), (LODGING, 1)], (9, 14), (10, 13), (3, 4), 10);
const FRONT: Row = wall(&[(TOWNHOUSE, 3), (ROW_HOUSE, 2), (TENEMENT, 1)], (8, 12), (10, 14), (2, 3), 48);
const MANAGERS: Row = free(&[(VILLA, 4), (MANSION, 1), (TOWNHOUSE, 1)], (14, 20), (16, 22), 7, 5, (0, 0));
const SPOIL: Row = wall(&[(SHACK, 4), (ROW_HOUSE, 2), (LODGING, 1)], (6, 8), (7, 10), (0, 0), 8);
const CAMP_ROW: Row = wall(&[(ROW_HOUSE, 4), (COTTAGE, 1), (LONGHOUSE, 1)], (7, 10), (8, 12), (0, 0), 8);

impl Scheme for Deep {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(4.0, 1.6, 40.0), way(2.7, 1.0, 30.0), way(1.9, 0.6, 18.0), way(1.3, 0.0, 9.0)] } else { [way(2.6, 0.8, 30.0), way(2.0, 0.5, 20.0), way(1.6, 0.0, 12.0), way(1.2, 0.0, 7.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { lamps: [16.0, 22.0, 26.0, 0.0], things: 13.0, ..Default::default() }
    }
    fn grain(&self, d: &Draft, q: Quarter, _far: f32) -> Grain {
        // long and thin: two rows back to back, and a lane to carry the ashes out by
        let (w, h) = match q { Quarter::Heart | Quarter::Market | Quarter::Night => (46.0, 44.0), Quarter::Villas => (64.0, 58.0), Quarter::Works | Quarter::Harbour => (76.0, 64.0), Quarter::Edge => (80.0, 70.0), Quarter::Garrison | Quarter::College | Quarter::Faith => (56.0, 50.0), _ => (92.0, 32.0) };
        let (w, h) = if d.p.s.seed % 2 == 0 { (w, h) } else { (h, w) };
        Grain { w, d: h, way: d.way(3), bend: 0.0, shake: 0.03 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row {
        if !d.big() { return CAMP_ROW }
        match q {
            _ if s.square || s.rank == 1 && s.far < 0.6 => FRONT,
            Quarter::Villas => MANAGERS,
            Quarter::Slum => SPOIL,
            Quarter::Heart | Quarter::Market | Quarter::Night => if s.rank <= 2 { FRONT } else { BARRACK },
            _ => if tier < 0.9 { BARRACK } else { ROWS },
        }
    }
    /// What comes up goes over the houses to where it is melted, day and night.
    fn lines(&self, d: &mut Draft) {
        if !d.capital() { return }
        let (a, m) = (upright(d.axis()), d.m);
        let works = d.p.t.wards.iter().find(|w| w.kind == Quarter::Works).map_or(m, |w| (w.x as f32, w.z as f32));
        let mut v: Vec<Vec<P>> = vec![];
        for t in [a, a + PI, a + PI / 2.0, a - PI / 2.0] { for (from, to) in [(0.10, 0.84), (0.16, 0.70), (0.24, 0.84), (0.34, 0.84)] { v.push(pieces(out(m, t, d.rad * from), out(m, t, d.rad * to), 10.0)); } }
        v.sort_by(|p, q| apart(p[p.len() - 1], works).total_cmp(&apart(q[q.len() - 1], works)));
        d.over_the_street(v, 1.7, 7.0, run::IRON);
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital | Kind::Town => collar(d), _ => camp(d) }
    }
}

fn collar(d: &mut Draft) {
    let big = d.capital();
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let rad = d.rad;
    let q = if big { 21.0 } else { 14.0 } * d.q();
    d.call(true);
    d.square(m, q + 1.0, |x, z| x.abs().max(z.abs()) <= q && x.abs() + z.abs() <= q * 1.55);
    let o = d.order_of(MONUMENT, 2.0, m);
    let (w, e) = crate::civ::plan::footprint(&o);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - w / 2, y, z: m.1 as i32 - e / 2, rot: 2, w, d: e }, true);
    d.great(m, (q, q));
    if !big || d.p.t.lots.len() < 2 { for f in 0..4usize { let (fx, fz) = crate::world::block::DIR[f]; let at = (m.0 - fx as f32 * (q + 8.0), m.1 - fz as f32 * (q + 8.0)); if d.seat(&[MINE_HEAD], at, f, 3, 3).is_some() { break } } }
    // ---- the haulway: from the gate to the hole and on to the works, with rails in it
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let haul = w1.of(sort::TRAM);
    d.call(true);
    d.lay((m.0 - ux * rad * 0.95, m.1 - uz * rad * 0.95), (m.0 + ux * rad * 0.95, m.1 + uz * rad * 0.95), haul);
    d.call(true);
    d.lay((m.0 - uz * rad * 0.93, m.1 + ux * rad * 0.93), (m.0 + uz * rad * 0.93, m.1 - ux * rad * 0.93), w1);
    for g in d.gates.clone() { d.nameless(); if let Some((p, e)) = d.nearest(out(g, d.angle(g) + PI, 24.0), 1) { if e > 1.0 { d.stray(g, p, 0.0, w1); } } }
    for s in [-1.0f32, 1.0] {
        for (k, o) in [(0, 102.0f32), (1, 204.0), (2, 306.0), (3, 408.0), (4, 510.0)] {
            if o > rad * 0.86 { continue }
            d.call(k == 0);
            d.across((m.0 - uz * o * s, m.1 + ux * o * s), a, if k % 2 == 0 { w2 } else { w3 });
            d.call(false);
            d.across((m.0 + ux * o * s, m.1 + uz * o * s), a + std::f32::consts::FRAC_PI_2, if k % 2 == 0 { w2 } else { w3 });
        }
    }
    // ---- the yard: where the trucks stand, beside whatever smokes
    if let Some((x, z)) = d.p.t.wards.iter().find(|w| w.kind == Quarter::Works).map(|w| (w.x as f32, w.z as f32)) {
        let b = upright(d.angle((x, z)));
        let (vx, vz) = (b.cos(), b.sin());
        let (long, deep) = (36.0 * d.k().min(2.0), 9.0 * d.k().min(1.8));
        let (rx, rz) = if vx.abs() > 0.5 { (long, deep) } else { (deep, long) };
        if let Some(c) = d.room(rad * 0.34, rad * 0.8, rx * 2.0 + 8.0, rz * 2.0 + 8.0, |p| -apart(p, (x, z)) * 0.1) {
            let v = d.over(c, long + 4.0, |x, z| x.abs() < rx && z.abs() < rz);
            d.keep(&v, YARD);
            let v = d.over(c, long + 4.0, |x, z| x.abs() < rx && z.abs() < rz && (if vx.abs() > 0.5 { z + rz } else { x + rx }) as i32 % 4 == 1);
            d.sow(&v, RAIL_T);
            d.nameless();
            let (ox, oz) = (rx + w3.wide(), rz + w3.wide());
            d.run(&[(c.0 - ox, c.1 - oz), (c.0 + ox, c.1 - oz), (c.0 + ox, c.1 + oz), (c.0 - ox, c.1 + oz), (c.0 - ox, c.1 - oz)], w3);
        }
    }
    // ---- a place for the names, with a few thin trees
    let (gx, gz) = (17.0 * d.k().min(2.0), 15.0 * d.k().min(2.0));
    if let Some(c) = d.room(rad * 0.3, rad * 0.7, gx * 2.0 + 6.0, gz * 2.0 + 6.0, |_| 0.0) { d.garden(c, gx + 3.0, Garden::Graves, |x, z| x.abs() < gx && z.abs() < gz); d.nameless(); let (x, z) = (gx + 4.0, gz + 4.0); d.run(&[(c.0 - x, c.1 - z), (c.0 + x, c.1 - z), (c.0 + x, c.1 + z), (c.0 - x, c.1 + z), (c.0 - x, c.1 - z)], w3); }
    // what came up and was no use
    for k in 0..if big { 6 } else { 3 } {
        let r = d.r.range(18.0, 34.0) * if big { 1.0 } else { 0.7 };
        if let Some(c) = d.room(rad * 0.72, rad * 0.98, r * 2.0, r * 2.0, |p| k as f32 * 0.01 - d.high(p) * 0.05) { heap(d, c, r); }
    }
    super::crown::quays(d, w2);
}

/// A heap of spoil: a hill with a flat top that nobody has asked for.
fn heap(d: &mut Draft, c: P, r: f32) {
    let v = d.over(c, r, |x, z| x.hypot(z) < r);
    let n = d.p.t.n;
    d.keep(&v, GREEN);
    for i in v {
        if d.p.t.tile.at(i) != GREEN { continue }
        let (x, z) = ((d.p.t.x0 + i as i32 % n) as f32 - c.0, (d.p.t.z0 + i as i32 / n) as f32 - c.1);
        let up = ((r - x.hypot(z)) * 0.8).clamp(0.0, 14.0);
        let h = d.p.t.h2.at(i);
        d.p.t.h2.set(i, h + (up * 2.0) as i16);
    }
}

/// A camp: the hole, the lamp over it, and two rows that look at one another.
fn camp(d: &mut Draft) {
    let (w1, w3) = (d.way(1), d.way(3));
    let village = d.kind() == Kind::Village;
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    d.call(true);
    d.square(m, 13.0, |x, z| x.abs().max(z.abs()) < 12.0);
    let o = d.order_of(WELLHOUSE, 1.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 4, y, z: m.1 as i32 - 4, rot: 2, w: 9, d: 9 }, true);
    if d.p.s.people >= 24 { for s in [1.0f32, -1.0] { let at = (m.0 - uz * 18.0 * s, m.1 + ux * 18.0 * s); if d.seat(&[MINE_HEAD], at, toward(at, m), 2, 3).is_some() { break } } }
    d.lay((m.0 - ux * d.rad * 0.92, m.1 - uz * d.rad * 0.92), (m.0 + ux * d.rad * 0.92, m.1 + uz * d.rad * 0.92), if village { w1.of(sort::TRAM) } else { w1 });
    for g in d.gates.clone() { d.nameless(); let e = if (g.0 - m.0) * ux + (g.1 - m.1) * uz > 0.0 { 0.7 } else { -0.7 }; d.stray(g, (m.0 + ux * d.rad * e, m.1 + uz * d.rad * e), 1.0, w1); }
    if !village { return }
    for s in [-2.0f32, -1.0, 1.0, 2.0] { d.call(false); let o = 54.0 * s; d.lay((m.0 - uz * o - ux * d.rad * 0.62, m.1 + ux * o - uz * d.rad * 0.62), (m.0 - uz * o + ux * d.rad * 0.62, m.1 + ux * o + uz * d.rad * 0.62), w3); for e in [-1.0f32, 1.0] { d.nameless(); let t = d.rad * 0.5 * e; d.lay((m.0 - uz * o + ux * t, m.1 + ux * o + uz * t), (m.0 + ux * t, m.1 + uz * t), w3); } }
    let r = 20.0;
    if let Some(c) = d.room(d.rad * 0.66, d.rad * 0.95, r * 2.0, r * 2.0, |_| 0.0) { heap(d, c, r); }
}
