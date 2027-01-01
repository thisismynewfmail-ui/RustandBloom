//! Hearthvale. Nobody has ever laid out a town here, and every one of them is laid out the same way: the road widens where the market is, and
//! narrows again; the houses stand with their ends to it, shoulder to shoulder, each with a garden behind as long as one man could
//! plough in a morning; and along the far end of the gardens runs the back lane. The church is on the rise and the geese are on the green.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::noise::perlin2;
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct Hearth;

const BURGAGE: Row = wall(&[(TOWNHOUSE, 3), (ROW_HOUSE, 2)], (7, 10), (10, 15), (2, 3), 34);
const LANE: Row = wall(&[(ROW_HOUSE, 3), (TOWNHOUSE, 2)], (7, 10), (9, 12), (0, 0), 8);
const CROFT: Row = free(&[(COTTAGE, 4), (TOWNHOUSE, 2), (FARMHOUSE, 1)], (9, 12), (12, 16), 5, 2, (0, 0));
const RISE: Row = free(&[(VILLA, 3), (MANSION, 1), (TOWNHOUSE, 1)], (15, 21), (16, 21), 7, 5, (0, 0));
const SINKS: Row = wall(&[(SHACK, 1), (ROW_HOUSE, 3), (LODGING, 1)], (6, 9), (7, 10), (0, 0), 10);
const YARDS: Row = free(&[(LODGING, 2), (ROW_HOUSE, 2), (LONGHOUSE, 1)], (9, 13), (12, 16), 3, 0, (0, 0));
const FARMS: Row = free(&[(FARMHOUSE, 3), (COTTAGE, 2), (LONGHOUSE, 1)], (11, 15), (13, 18), 9, 3, (0, 0));

impl Scheme for Hearth {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(3.0, 1.6, 34.0), way(2.4, 1.1, 26.0), way(1.8, 0.6, 14.0), way(1.2, 0.0, 7.0)] } else { [way(2.4, 0.8, 26.0), way(2.0, 0.5, 18.0), way(1.5, 0.0, 10.0), way(1.1, 0.0, 6.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { lamps: [22.0, 30.0, 46.0, 0.0], things: 13.0, shade: true, ..Default::default() }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        let (w, h, bend) = match q { Quarter::Heart => (40.0, 52.0, 1.6), Quarter::Market => (42.0, 56.0, 1.6), Quarter::Villas => (66.0, 62.0, 2.6), Quarter::Slum => (30.0, 42.0, 1.8), Quarter::Works | Quarter::Harbour => (58.0, 54.0, 1.2), Quarter::Edge => (78.0, 84.0, 3.0), Quarter::Night => (32.0, 40.0, 1.6), _ => (44.0, 62.0, 2.2) };
        let k = if d.big() { 1.0 } else { 1.25 } * (0.95 + far * 0.18);
        Grain { w: w * k, d: h * k, way: d.way(if matches!(q, Quarter::Slum | Quarter::Night) { 4 } else { 3 }), bend, shake: 0.14 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row {
        if !d.big() { return if s.square || s.rank == 1 && s.far < 0.5 { LANE.shops(14) } else if s.far > 0.7 { FARMS } else { CROFT } }
        match q {
            Quarter::Heart | Quarter::Market => if s.square || s.rank <= 2 { BURGAGE } else { LANE },
            Quarter::Villas => RISE,
            Quarter::Slum => SINKS,
            Quarter::Works | Quarter::Harbour | Quarter::Garrison => YARDS,
            Quarter::Edge => FARMS,
            Quarter::Night => BURGAGE,
            _ => if s.rank <= 2 && s.far < 0.62 { LANE.shops(16) } else if tier > 2.6 { RISE } else if s.far < 0.45 { LANE } else { CROFT },
        }
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() {
            Kind::Capital | Kind::Town => market(d),
            _ => green(d),
        }
    }
}

/// A town: a market street that is wide in the middle, roads to it from everywhere, back lanes, and a lane all round.
fn market(d: &mut Draft) {
    let big = d.capital();
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let m = d.m;
    let (half, wide) = if big { (46.0 * d.q(), 15.0 * d.q()) } else { (31.0 * d.q(), 11.0 * d.q()) };
    // like a cigar: whoever drove cattle here wanted them between two rows of houses
    let lens = move |x: f32, z: f32| { let (t, s) = (x * ux + z * uz, (x * uz - z * ux).abs()); t.abs() <= half && s <= 4.0 + (wide - 4.0) * (1.0 - (t / half).powi(2)) };
    d.call(true);
    d.square(m, half + 2.0, lens);
    let span = if ux.abs() > 0.5 { (half, wide) } else { (wide, half) };
    d.seat_one(MARKET_HALL, (m.0 - ux * 8.0, m.1 - uz * 8.0), 2, 0, 0);
    if d.p.t.lots.is_empty() { let o = d.order_of(MONUMENT, 2.0, m); let y = d.high(m) as i32; d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 5, y, z: m.1 as i32 - 5, rot: 2, w: 10, d: 10 }, true); }
    d.great(m, span);
    // every road comes to one end of it or the other
    let ends = [(m.0 + ux * half, m.1 + uz * half), (m.0 - ux * half, m.1 - uz * half)];
    for g in d.gates.clone() {
        d.call(true);
        let e = if apart(g, ends[0]) < apart(g, ends[1]) { ends[0] } else { ends[1] };
        d.stray(g, e, 5.0, w1);
    }
    for (k, e) in ends.into_iter().enumerate() {
        // (and if none does, the street goes on all the same)
        if d.gates.iter().all(|g| apart(*g, e) > apart(*g, ends[1 - k])) { d.call(true); let s = if k == 0 { 1.0 } else { -1.0 }; d.stray(e, out(d.m, a + if k == 0 { 0.0 } else { std::f32::consts::PI }, d.rad * 0.93), 5.0 * s, w2); }
    }
    // the church on the rise, with its yard, and a lane up to it from the square
    let c = d.room(d.rad * 0.24, d.rad * 0.52, 44.0, 44.0, |p| d.high(p) * 0.35 - apart(p, d.m) * 0.03);
    if let Some(c) = c {
        let f = toward(c, m);
        let (fx, fz) = crate::world::block::DIR[f];
        if d.seat(&[CHAPEL], (c.0 + fx as f32 * 7.0, c.1 + fz as f32 * 7.0), f, 1, 0).is_some() {
            d.garden(c, 24.0, Garden::Graves, |x, z| x.hypot(z) < 21.0);
            d.ring(c, |_| 23.5, w3);
            d.stray(out(c, d.angle(c) + std::f32::consts::PI, 23.0), m, 2.0, w2);
        }
    }
    // the far end of the long gardens
    for s in [-1.0f32, 1.0] {
        d.call(false);
        let off = wide + 64.0;
        let (p, q) = ((m.0 - uz * off * s - ux * half * 1.5, m.1 + ux * off * s - uz * half * 1.5), (m.0 - uz * off * s + ux * half * 1.5, m.1 + ux * off * s + uz * half * 1.5));
        d.stray(p, q, 4.0, w3);
        for e in [(p, ends[1]), (q, ends[0])] { d.nameless(); d.stray(e.0, e.1, 2.0, w3); }
    }
    // somewhere for the geese, and a lane all the way round
    let seed = d.p.s.seed as u32 ^ 0x9EE5;
    let much = if big { 0.62 } else { 0.66 };
    d.call(false);
    let edge = d.edge.clone();
    let reach = move |a: f32| edge[(a.rem_euclid(TAU) / TAU * ROUND as f32) as usize % ROUND];
    d.ring(m, |a| reach(a) * (much + perlin2(seed, a.cos() * 1.6, a.sin() * 1.6) * 0.13), w2);
    // another round the middle of it, and lanes that go out between the roads to where the cows are
    if big { d.call(true); d.ring(m, |a| reach(a) * (0.33 + perlin2(seed ^ 5, a.cos() * 1.6, a.sin() * 1.6) * 0.07), w2); }
    let n = if big { 9 } else { 5 };
    for k in 0..n {
        let t = a + (k as f32 + 0.5) * TAU / n as f32;
        if d.gates.iter().any(|g| ((d.angle(*g) - t + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI).abs() < 0.22) { continue }
        d.call(false);
        d.stray(out(m, t, reach(t) * if big { 0.33 } else { 0.30 }), out(m, t, reach(t) * 0.93), 6.0, w3);
    }
    for _ in 0..if big { 3 } else { 1 } {
        let r = if big { 36.0 } else { 25.0 };
        if let Some(c) = d.room(d.rad * 0.42, d.rad * 0.80, r * 2.0, r * 2.0, |_| 0.0) {
            d.garden(c, r, Garden::Green, |x, z| (x * 0.9).hypot(z) < r);
            d.ring(c, |_| r + 2.0, w3);
        }
    }
    waterside(d, w2);
}

/// A village: one road, and where it is widest a green with a pond, the church at one end of it and the inn at the other.
fn green(d: &mut Draft) {
    let (w1, w3) = (d.way(1), d.way(3));
    let village = d.kind() == Kind::Village;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let m = d.m;
    d.call(true);
    let (l, s) = if village { (37.0, 20.0) } else { (18.0, 13.0) };
    let (rx, rz) = if ux.abs() > 0.5 { (l, s) } else { (s, l) };
    // a well on a few flagstones, and grass round it
    d.square(m, 7.0, |x, z| x.hypot(z) < 6.5);
    let o = d.order_of(WELLHOUSE, 1.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 4, y, z: m.1 as i32 - 4, rot: 2, w: 9, d: 9 }, true);
    d.ring(m, |t| { let (c, q) = (t.cos() / (rx + 2.5), t.sin() / (rz + 2.5)); 1.0 / c.hypot(q) }, w1);
    d.garden(m, l + 1.0, Garden::Green, |x, z| (x / rx).hypot(z / rz) < 1.0);
    d.path(&[(m.0 - rx, m.1), (m.0 + rx, m.1)], 1.1);
    d.path(&[(m.0, m.1 - rz), (m.0, m.1 + rz)], 1.1);
    for g in d.gates.clone() {
        let t = d.angle(g);
        d.stray(g, (m.0 + t.cos() * (rx + 2.0), m.1 + t.sin() * (rz + 2.0)), 5.0, w1);
    }
    if !village { let t = d.axis() + std::f32::consts::PI; d.nameless(); d.stray((m.0 + t.cos() * (rx + 2.0), m.1 + t.sin() * (rz + 2.0)), out(m, t, d.rad * 0.8), 3.0, w3); return }
    if let Some(c) = d.room(l + 16.0, d.rad * 0.62, 32.0, 36.0, |p| d.high(p) * 0.3 - apart(p, m) * 0.05) {
        let f = toward(c, m);
        let (fx, fz) = crate::world::block::DIR[f];
        if d.p.s.people >= 26 && d.seat(&[CHAPEL], (c.0 + fx as f32 * 9.0, c.1 + fz as f32 * 9.0), f, 1, 0).is_some() {
            d.garden(c, 17.0, Garden::Graves, |x, z| x.abs().max(z.abs()) < 15.0);
            d.nameless();
            d.stray((c.0 + fx as f32 * 16.0, c.1 + fz as f32 * 16.0), m, 1.0, w3);
        }
    }
    // a back lane round the crofts, and two that go out between them
    d.call(false);
    let turn = d.axis() + FRAC_PI_2;
    let edge = d.edge.clone();
    d.ring(m, |t| { let (c, q) = (t.cos() / (rx + 62.0), t.sin() / (rz + 60.0)); (1.0 / c.hypot(q)).min(d_reach(&edge, t) * 0.86) }, w3);
    for k in 0..4 {
        d.nameless();
        let t = turn + k as f32 * std::f32::consts::FRAC_PI_2 + if k % 2 == 1 { 0.5 } else { 0.0 };
        d.stray((m.0 + t.cos() * (rx + 2.0), m.1 + t.sin() * (rz + 2.0)), out(m, t, d.rad * 0.85), 4.0, w3);
    }
    waterside(d, w3);
}
pub fn d_reach(edge: &[f32], a: f32) -> f32 {
    edge[(a.rem_euclid(TAU) / TAU * ROUND as f32) as usize % ROUND]
}

/// A mill where there is water to turn it, and a street along the bank.
pub fn waterside(d: &mut Draft, w: Way) {
    let Some((a, _)) = d.water() else { return };
    let Some(b) = d.bank(d.m, a, d.rad * 0.95) else { return };
    let field = d.distance(|i| d.p.t.wet.at(i));
    let line = d.level(&field, out(b, a + std::f32::consts::PI, 8.0), 9.0, 0.9);
    if line.len() > 5 {
        d.call(false);
        d.bend(&line.iter().copied().step_by(3).collect::<Vec<_>>(), w);
        let p = line[line.len() / 2];
        d.nameless();
        d.stray(p, d.m, 2.0, w);
    }
}
