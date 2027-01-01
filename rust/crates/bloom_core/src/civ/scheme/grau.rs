//! Grauholt. They had been burnt down often enough. So there is a wall, with water before it, and as few holes in it as one can live with; inside it nothing is straight, for
//! nobody who gets in is to see the other end of a street. The keep is on the highest ground and the cathedral on the next highest, and there has always been
//! an argument about that. The market lies between them. A village is a ring of houses with their backs to the forest.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::noise::perlin2;
use std::f32::consts::{PI, TAU};

pub struct Grau;

const GABLES: Row = wall(&[(TOWNHOUSE, 4), (ROW_HOUSE, 2), (TENEMENT, 1)], (8, 12), (11, 16), (3, 5), 36);
const GASSE: Row = wall(&[(ROW_HOUSE, 4), (TOWNHOUSE, 3), (LOFT, 1)], (7, 10), (9, 13), (3, 4), 12);
const WINKEL: Row = wall(&[(TENEMENT, 3), (ROW_HOUSE, 3), (LODGING, 1), (SHACK, 1)], (6, 12), (8, 12), (3, 5), 10);
const HERREN: Row = free(&[(VILLA, 3), (MANSION, 2), (TOWNHOUSE, 1)], (15, 22), (17, 23), 5, 3, (0, 0));
const VORSTADT: Row = free(&[(COTTAGE, 3), (TOWNHOUSE, 2), (FARMHOUSE, 2)], (10, 13), (12, 16), 4, 2, (0, 0));
const RING: Row = free(&[(FARMHOUSE, 3), (LONGHOUSE, 3), (COTTAGE, 1)], (10, 14), (15, 22), 6, 2, (0, 0));

impl Scheme for Grau {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(3.1, 1.5, 40.0), way(2.3, 1.0, 28.0), way(1.7, 0.5, 14.0), way(1.1, 0.0, 7.0)] } else { [way(2.4, 0.8, 28.0), way(1.9, 0.5, 18.0), way(1.5, 0.0, 10.0), way(1.1, 0.0, 6.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { lamps: [20.0, 26.0, 36.0, 0.0], things: 14.0, ..Default::default() }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        let (w, h) = match q { Quarter::Heart | Quarter::Market => (36.0, 42.0), Quarter::Slum | Quarter::Night => (28.0, 32.0), Quarter::Villas => (56.0, 52.0), Quarter::Works | Quarter::Harbour => (52.0, 48.0), Quarter::Edge => (70.0, 74.0), _ => (40.0, 46.0) };
        let k = 0.95 + far * 0.12;
        Grain { w: w * k, d: h * k, way: d.way(if matches!(q, Quarter::Slum | Quarter::Night) || far < 0.3 { 4 } else { 3 }), bend: 2.0, shake: 0.18 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row {
        if !d.big() { return if s.far > 0.72 { VORSTADT } else { RING } }
        match q {
            _ if s.far > 0.86 => VORSTADT,
            Quarter::Heart | Quarter::Market => GABLES,
            Quarter::Villas => HERREN,
            Quarter::Slum => WINKEL,
            Quarter::Edge => VORSTADT,
            _ => if s.rank <= 2 || s.square { GABLES.shops(20) } else if tier < 1.0 { WINKEL } else { GASSE },
        }
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital | Kind::Town => hill(d), _ => rundling(d) }
    }
}

fn hill(d: &mut Draft) {
    let big = d.capital();
    let (w1, w2, w3, w4) = (d.way(1), d.way(2), d.way(3), d.way(4));
    let m = d.m;
    let seed = d.p.s.seed as u32 ^ 0xB0A6;
    // ---- where the wall goes: as the ground does, and never in a circle
    let edge = d.edge.clone();
    let wall_at = move |a: f32| super::hearth::d_reach(&edge, a) * (0.80 + perlin2(seed, a.cos() * 1.5, a.sin() * 1.5) * 0.12);
    // ---- the market, longer than it is wide, and not quite square
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let (l, s) = if big { (25.0 * d.q(), 16.0 * d.q()) } else { (18.0 * d.q(), 12.0 * d.q()) };
    d.call(true);
    let skew = if d.p.s.seed % 2 == 0 { 0.16 } else { -0.16 };
    d.square(m, l + 5.0, move |x, z| { let (t, q) = (x * ux + z * uz, x * uz - z * ux); t.abs() <= l && q.abs() <= s + t * skew });
    let o = d.order_of(MONUMENT, 3.0, m);
    let (w, q) = crate::civ::plan::footprint(&o);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - w / 2, y, z: m.1 as i32 - q / 2, rot: 2, w, d: q }, true);
    let span = if ux.abs() > 0.5 { (l, s) } else { (s, l) };
    // ---- who rules, on the highest ground, and a way up that turns twice
    let works = crate::civ::site::great_works_of(d.p.s, d.p.map.seed, 1);
    for (k, a) in works.into_iter().enumerate() {
        let side = (ARCHES[a as usize].w.1.max(ARCHES[a as usize].d.1) + 24) as f32;
        let c = d.room(d.rad * if k == 0 { 0.26 } else { 0.34 }, d.rad * 0.60, side, side, |p| d.high(p) * 0.30 - apart(p, m) * 0.01);
        let Some(c) = c else { continue };
        let f = toward(c, m);
        let (fx, fz) = crate::world::block::DIR[f];
        let deep = ARCHES[a as usize].d.1 as f32;
        if !d.seat_one(a, (c.0 + fx as f32 * deep * 0.5, c.1 + fz as f32 * deep * 0.5), f, 3, 3) { continue }
        d.call(true);
        let door = (c.0 + fx as f32 * (deep * 0.5 + 5.0), c.1 + fz as f32 * (deep * 0.5 + 5.0));
        let b = mix(door, m, 0.5);
        let t = d.angle(c);
        d.bend(&[door, (b.0 - t.sin() * 13.0, b.1 + t.cos() * 13.0), m], w2);
    }
    d.seat(&[CATHEDRAL, CHAPEL], { let p = (m.0 - ux * (span.0.max(span.1) + 8.0), m.1 - uz * (span.0.max(span.1) + 8.0)); p }, toward((m.0 - ux * 40.0, m.1 - uz * 40.0), m), 3, 3);
    // ---- the wall, the water before it, and the gates
    let walls = d.set.walls > 0.2;
    let mut gates: Vec<f32> = d.gates.iter().map(|g| d.angle(*g)).collect();
    if gates.is_empty() { gates.push(a); }
    if gates.len() < 3 { gates.push(gates[0] + PI * 0.9); }
    for (k, t) in gates.iter().copied().enumerate() {
        d.call(true);
        let g = d.gates.get(k).copied().unwrap_or(out(m, t, d.reach(t) * 0.96));
        let gate = out(m, t, wall_at(t));
        // (straight through the gate, and crooked as soon as it is inside)
        let (inner, outer) = (out(m, t, wall_at(t) - 13.0), out(m, t, wall_at(t) + 11.0));
        if k < d.gates.len() { d.stray(g, outer, 2.0, w1); }
        d.lay(outer, inner, w1);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let b = mix(inner, m, 0.48);
        d.bend(&[inner, (b.0 - t.sin() * 9.0 * side, b.1 + t.cos() * 9.0 * side), (m.0 + t.cos() * span.0 * 0.8, m.1 + t.sin() * span.1 * 0.8)], w1);
        let _ = gate;
    }
    if walls {
        for t in gates.iter().copied() { let f = toward(m, out(m, t, 9.0)); d.gate_at(out(m, t, wall_at(t)), f); }
        d.wall(m, &wall_at, 34.0);
        let flat = (0..24).map(|i| d.high(out(m, i as f32 / 24.0 * TAU, wall_at(i as f32 / 24.0 * TAU) + 9.0))).fold((f32::MAX, f32::MIN), |q, h| (q.0.min(h), q.1.max(h)));
        if flat.1 - flat.0 < 9.0 * d.set.water.min(1.4) {
            let n = (d.rad * 0.8 * TAU / 9.0) as i32;
            let line: Vec<P> = (0..=n).map(|i| { let t = i as f32 / n as f32 * TAU; out(m, t, wall_at(t) + 7.5) }).collect();
            d.canal(&line, 3.4, 0.0, run::MOAT);
        }
        // a lane behind the wall, for whoever has to run along it
        d.call(false);
        d.ring(m, |t| wall_at(t) - 6.5, w4);
        // and one before it, beyond the water, where those live who came too late
        d.call(false);
        let edge = d.edge.clone();
        d.ring(m, |t| (wall_at(t) + 24.0).min(super::hearth::d_reach(&edge, t) * 0.95), w3);
    }
    // ---- streets that begin at no gate
    for k in 0..if big { 7 } else { 4 } {
        let t = gates[0] + (k as f32 + 0.5) * TAU / if big { 7.0 } else { 4.0 };
        if gates.iter().any(|g| ((g - t + PI).rem_euclid(TAU) - PI).abs() < 0.24) { continue }
        d.call(false);
        d.stray(out(m, t, wall_at(t) * 0.24), out(m, t, wall_at(t) - 7.0), 5.0, w3);
    }
    if big { for (r, s) in [(0.27, 3u32), (0.80, 5)] { d.call(true); d.ring(m, |t| wall_at(t) * (r + perlin2(seed ^ s, t.cos() * 2.0, t.sin() * 2.0) * 0.09), if r < 0.5 { w2 } else { w3 }); } }
    // ---- half-way out, a street that joins the gate streets up
    d.call(true);
    d.ring(m, |t| wall_at(t) * (0.54 + perlin2(seed ^ 7, t.cos() * 2.0, t.sin() * 2.0) * 0.14), w2);
    let g = 13.0 * d.k();
    if let Some(c) = d.room(d.rad * 0.36, d.rad * 0.66, g * 2.0 + 6.0, g * 2.0 + 6.0, |_| 0.0) { d.garden(c, g + 2.0, Garden::Graves, |x, z| x.abs().max(z.abs()) < g); d.nameless(); d.ring(c, |_| g * 1.2, w3); }
}

/// A village: one way in, a round green, and all the houses looking at it.
fn rundling(d: &mut Draft) {
    let (w1, w3) = (d.way(1), d.way(3));
    let village = d.kind() == Kind::Village;
    let m = d.m;
    let r = if village { 25.0 } else { 15.0 };
    d.call(true);
    d.square(m, 8.0, |x, z| x.hypot(z) < 7.6);
    let o = d.order_of(WELLHOUSE, 1.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 4, y, z: m.1 as i32 - 4, rot: 2, w: 9, d: 9 }, true);
    d.garden(m, r, Garden::Green, |x, z| x.hypot(z) < r);
    d.path(&[(m.0 - r, m.1), (m.0 + r, m.1)], 1.0);
    d.path(&[(m.0, m.1 - r), (m.0, m.1 + r)], 1.0);
    d.ring(m, |_| r + 2.5, w1);
    for g in d.gates.clone() { let t = d.angle(g); d.stray(g, out(m, t, r + 2.0), 4.0, w1); }
    if !village { return }
    let t = d.axis() + PI;
    let c = out(m, t, r + 30.0);
    if d.p.s.people >= 26 && d.dry(c, 12.0) { d.seat(&[CHAPEL], c, toward(c, m), 2, 0); d.nameless(); d.lay(c, out(m, t, r), w3); }
    // behind the barns a path all the way round, and the forest begins
    d.call(false);
    let edge = d.edge.clone();
    d.ring(m, move |a| (r + 66.0).min(super::hearth::d_reach(&edge, a) * 0.84), w3);
    for k in 0..4 { d.nameless(); let a = t + 1.0 + k as f32 * 1.6; d.stray(out(m, a, r + 2.0), out(m, a, r + 66.0), 2.0, w3); d.nameless(); d.stray(out(m, a + 0.3, r + 66.0), out(m, a + 0.3, d.reach(a) * 0.9), 3.0, w3); }
}
