//! Ossuun. A wall against the sand, and in it one street that was made for a god to be carried along, so wide and so straight that the sun rises at one end of it twice a year. At the other end is where he lives. To both sides the town has grown together like a loaf: houses
//! without a window to the lane, and inside each of them a court with a palm in it; lanes that turn so that no wind gets in; a street with a roof over it where everything is sold. And water, cut in straight lines, from as far away as it takes.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::noise::perlin2;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct Ossu;

const INSULA: Row = wall(&[(TOWNHOUSE, 4), (ROW_HOUSE, 3), (TENEMENT, 1)], (8, 13), (10, 15), (2, 3), 12);
const SOUK_ROW: Row = wall(&[(ROW_HOUSE, 4), (TOWNHOUSE, 2)], (6, 9), (9, 13), (2, 3), 74);
const GREAT_WAY: Row = wall(&[(TOWNHOUSE, 3), (APARTMENTS, 2), (TENEMENT, 1)], (11, 16), (12, 16), (3, 4), 30);
const MUD: Row = wall(&[(ROW_HOUSE, 4), (TENEMENT, 2), (LODGING, 1)], (6, 9), (7, 11), (1, 3), 8);
const COURTS: Row = free(&[(VILLA, 4), (MANSION, 2)], (16, 23), (17, 23), 4, 2, (0, 0));
const OASIS: Row = free(&[(COTTAGE, 3), (FARMHOUSE, 2), (TOWNHOUSE, 1), (LONGHOUSE, 1)], (9, 13), (12, 16), 3, 1, (0, 0));

impl Scheme for Ossu {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(5.2, 2.6, 44.0), way(2.8, 1.2, 30.0), way(1.8, 0.4, 14.0), way(1.2, 0.0, 7.0)] } else { [way(2.5, 0.8, 28.0), way(1.9, 0.4, 18.0), way(1.5, 0.0, 10.0), way(1.1, 0.0, 6.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { trees: [11.0, 0.0], lamps: [15.0, 24.0, 40.0, 0.0], things: 14.0, shade: true }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        let (w, h, rank) = match q { Quarter::Heart => (48.0, 46.0, 3), Quarter::Market => (36.0, 32.0, 4), Quarter::Villas => (62.0, 56.0, 3), Quarter::Works | Quarter::Harbour | Quarter::Garrison => (58.0, 52.0, 3), Quarter::Edge => (64.0, 62.0, 3), Quarter::Faith | Quarter::College => (54.0, 50.0, 3), _ => (36.0, 34.0, 4) };
        let _ = far;
        Grain { w, d: h, way: d.way(rank), bend: if rank == 4 { 1.5 } else { 0.0 }, shake: if rank == 4 { 0.2 } else { 0.05 } }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, _tier: f32) -> Row {
        if !d.big() { return OASIS }
        match q {
            _ if s.rank == 1 || s.square => GREAT_WAY,
            Quarter::Market => SOUK_ROW,
            Quarter::Villas => COURTS,
            Quarter::Slum => MUD,
            Quarter::Edge => OASIS,
            _ => INSULA,
        }
    }
    /// Water from the hills, over everybody's head, to the basin in the square.
    fn lines(&self, d: &mut Draft) {
        if !d.capital() { return }
        let (a, m) = (upright(d.axis()), d.m);
        let s = 16.0 * d.q();
        let mut v: Vec<(f32, Vec<P>)> = [a + FRAC_PI_2, a - FRAC_PI_2].into_iter().map(|t| { let (p, q) = (out(m, t, d.rad * 0.76), out(m, t, s + 12.0)); (d.high(p) - d.high(q), pieces(p, q, 13.0)) }).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        d.over_the_street(v.into_iter().map(|q| q.1).collect(), 1.6, 9.0, run::AQUEDUCT);
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital | Kind::Town => processional(d), _ => oasis(d) }
    }
}

fn processional(d: &mut Draft) {
    let big = d.capital();
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let rad = d.rad;
    // ---- which way he is carried: from the gate that matters most, straight
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let walls = d.set.walls > 0.2;
    // the wall: four long sides and round corners
    let side = rad * 0.84;
    let wall_at = move |t: f32| { let (c, s) = (t.cos().abs() / side, t.sin().abs() / (side * 0.94)); (c.powi(5) + s.powi(5)).powf(-0.2).min(rad * 0.97) };
    let (l, s) = if big { (24.0 * d.q(), 16.0 * d.q()) } else { (15.0 * d.q(), 11.0 * d.q()) };
    d.call(true);
    let (rx, rz) = if ux.abs() > 0.5 { (l, s) } else { (s, l) };
    d.square(m, l + 1.0, |x, z| x.abs() <= rx && z.abs() <= rz);
    super::crown::basin(d, m, if big { 6.4 } else { 4.2 });
    // ---- the house at the end of it, in a court of its own
    let works = crate::civ::site::great_works_of(d.p.s, d.p.map.seed, 1);
    let mut temple = false;
    for (k, w) in works.into_iter().enumerate() {
        if k == 0 {
            for (e, off) in [(-1.0f32, 62.0f32), (1.0, 62.0), (-1.0, 40.0), (1.0, 40.0)] {
                let at = (m.0 + ux * (l + off) * e, m.1 + uz * (l + off) * e);
                if d.steep(at, 40.0) < 15.0 && d.seat_one(w, at, toward(at, m), 5, 2) { temple = true; d.call(true); d.lay(at, m, w1.of(sort::SACRED)); break }
            }
            if temple { continue }
        }
        d.estate(w, 0.36, 0.7);
    }
    if !temple { let at = (m.0 - ux * (l + 30.0), m.1 - uz * (l + 30.0)); d.seat(&[TEMPLE], at, toward(at, m), 4, 2); }
    d.call(true);
    d.lay((m.0 - ux * rad * 0.95, m.1 - uz * rad * 0.95), (m.0 + ux * rad * 0.95, m.1 + uz * rad * 0.95), w1.of(sort::SACRED));
    d.call(true);
    d.lay((m.0 - uz * rad * 0.95, m.1 + ux * rad * 0.95), (m.0 + uz * rad * 0.95, m.1 - ux * rad * 0.95), w2);
    for g in d.gates.clone() { d.nameless(); let t = upright(d.angle(g)); d.stray(g, out(m, t, (wall_at(t) + 9.0).min(rad * 0.96)), 0.0, w1); }
    // ---- the street with a roof
    let e = if d.p.s.seed % 2 == 0 { 1.0 } else { -1.0 };
    let o = (s + 56.0) * e;
    // streets beside the way, as straight as it is, and others across them
    for k in 1..4 { for e in [-1.0f32, 1.0] {
        let o = rad * 0.23 * k as f32 * e;
        if !big && k > 1 { continue }
        let o = if big { o } else { rad * 0.44 * e };
        d.call(k == 1);
        d.lay((m.0 - uz * o - ux * side * 0.95, m.1 + ux * o - uz * side * 0.95), (m.0 - uz * o + ux * side * 0.95, m.1 + ux * o + uz * side * 0.95), if k == 2 { w2 } else { w3 });
        d.call(false);
        d.lay((m.0 + ux * o - uz * side * 0.9, m.1 + uz * o + ux * side * 0.9), (m.0 + ux * o + uz * side * 0.9, m.1 + uz * o - ux * side * 0.9), if k == 2 { w2 } else { w3 });
    } }
    let souk = Way { half: 2.6, walk: 0.8, rank: 2, sort: sort::COVERED, bridge: 20.0 };
    d.call(true);
    let q = if big { 74.0 } else { 46.0 } * d.k();
    d.lay((m.0 - uz * o - ux * q, m.1 + ux * o - uz * q), (m.0 - uz * o + ux * q, m.1 + ux * o + uz * q), souk);
    // ---- water, and a garden in four parts
    super::kuro::cut(d, rad * 0.46, if big { 4.4 } else { 2.8 }, 2.2);
    let (gx, gz) = if big { (26.0 * (d.k() * 0.8), 22.0 * (d.k() * 0.8)) } else { (17.0 * d.q(), 15.0 * d.q()) };
    if let Some(c) = d.room(rad * 0.26, rad * 0.66, gx * 2.0 + 10.0, gz * 2.0 + 10.0, |p| if d.p.t.ward_at(p.0 as i32, p.1 as i32).is_some_and(|w| w.kind == Quarter::Villas) { 5.0 } else { 0.0 }) {
        d.garden(c, gx + 1.0, Garden::Quartered, |x, z| x.abs() < gx && z.abs() < gz);
        d.call(false);
        let (ox, oz) = (gx + w3.wide(), gz + w3.wide());
        d.run(&[(c.0 - ox, c.1 - oz), (c.0 + ox, c.1 - oz), (c.0 + ox, c.1 + oz), (c.0 - ox, c.1 + oz), (c.0 - ox, c.1 - oz)], w3);
    }
    if walls {
        for k in 0..4 { let t = k as f32 * FRAC_PI_2; let p = out(m, t, wall_at(t)); if d.cell(p).is_some_and(|i| d.p.t.tile.at(i) == ROAD) { d.gate_at(p, toward(m, p)); } }
        d.wall(m, wall_at, 30.0);
        d.call(false);
        d.ring(m, |t| wall_at(t) - 6.0, d.way(4));
        // and one outside it, for the brickmakers, and whoever came by night and was not let in
        d.call(false);
        let edge = d.edge.clone();
        d.ring(m, |t| (wall_at(t) + 14.0).min(super::hearth::d_reach(&edge, t) * 0.96), w3);
    }
    let _ = TAU;
}

/// A village: water, and everybody round it.
fn oasis(d: &mut Draft) {
    let (w1, w3) = (d.way(1), d.way(3));
    let village = d.kind() == Kind::Village;
    let m = d.m;
    let r = if village { 27.0 } else { 16.0 };
    let seed = d.p.s.seed as u32 ^ 0x0A515;
    d.call(true);
    d.square(m, 8.0, |x, z| x.hypot(z) < 7.6);
    let o = d.order_of(WELLHOUSE, 1.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 4, y, z: m.1 as i32 - 4, rot: 2, w: 9, d: 9 }, true);
    let ring = move |t: f32| r + 3.0 + perlin2(seed, t.cos() * 1.4, t.sin() * 1.4) * 5.0;
    d.ring(m, ring, w1);
    d.garden(m, r + 6.0, Garden::Green, move |x, z| x.hypot(z) < ring(z.atan2(x)) - 1.0);
    d.path(&[(m.0 - r - 3.0, m.1), (m.0 + r + 3.0, m.1)], 1.0);
    for g in d.gates.clone() { let t = d.angle(g); d.stray(g, out(m, t, ring(t)), 4.0, w1); }
    let t = d.axis();
    for k in 0..if village { 4 } else { 3 } { d.call(false); let a = t + PI / 4.0 + k as f32 * if village { FRAC_PI_2 } else { PI }; d.stray(out(m, a, ring(a)), out(m, a, d.rad * 0.85), 4.0, w3); }
    if village { d.call(false); let edge = d.edge.clone(); d.ring(m, move |t| (ring(t) + 56.0).min(super::hearth::d_reach(&edge, t) * 0.82), w3); }
}
