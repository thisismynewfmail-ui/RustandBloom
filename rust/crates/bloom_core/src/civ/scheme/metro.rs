//! Meridian. First comes the grid, and then whatever will pay for a block of it. Numbered streets one way and avenues the other; one street that is older than
//! all of them and goes across at an angle; towers where the ground costs most, and houses with a porch where it costs least; a park in the middle that
//! somebody fought for. The trains run over the street on legs of iron, because that was cheaper than digging. Small towns are one street, wide enough to turn a wagon.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::civ::guild::marks;
use std::f32::consts::{FRAC_PI_2, PI};

pub struct Metro;

const DOWNTOWN: Row = wall(&[(APARTMENTS, 3), (SKYSCRAPER, 4)], (16, 22), (15, 22), (8, 20), 20);
const AVENUE: Row = wall(&[(APARTMENTS, 5), (TENEMENT, 1)], (14, 20), (13, 17), (5, 9), 36);
const WALKUP: Row = wall(&[(TENEMENT, 5), (APARTMENTS, 1), (LOFT, 1)], (12, 16), (11, 15), (4, 6), 16);
const STOOPS: Row = wall(&[(ROW_HOUSE, 5), (TOWNHOUSE, 2)], (7, 10), (10, 14), (3, 4), 6);
const PORCHES: Row = free(&[(TOWNHOUSE, 5), (ROW_HOUSE, 1)], (10, 13), (14, 18), 5, 5, (2, 2));
const LAWNS: Row = free(&[(VILLA, 5), (MANSION, 1)], (15, 21), (17, 23), 8, 7, (2, 2));
const MAIN: Row = wall(&[(ROW_HOUSE, 2), (TOWNHOUSE, 2), (LOFT, 1)], (9, 13), (11, 15), (2, 3), 62);
const FLATS: Row = wall(&[(TENEMENT, 4), (ROW_HOUSE, 2), (LODGING, 1)], (8, 14), (10, 13), (3, 5), 10);
const SHEDS: Row = wall(&[(TENEMENT, 2), (LODGING, 2), (LOFT, 2)], (11, 15), (11, 15), (2, 4), 10);

impl Scheme for Metro {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(6.0, 3.4, 60.0), way(4.0, 2.8, 46.0), way(3.0, 2.2, 32.0), way(1.7, 0.0, 10.0)] } else { [way(4.0, 2.0, 34.0), way(3.0, 1.2, 24.0), way(2.4, 1.0, 16.0), way(1.5, 0.0, 8.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { trees: [14.0, 11.0], lamps: [18.0, 20.0, 26.0, 0.0], things: 12.0, shade: true }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        // blocks are longer than they are wide, and the long side faces the numbered streets
        let (w, h, bend) = match q { Quarter::Heart => (62.0, 48.0, 0.0), Quarter::Villas => (82.0, 66.0, if far > 0.55 { 4.0 } else { 0.0 }), Quarter::Works | Quarter::Harbour => (84.0, 70.0, 0.0), Quarter::Edge => (88.0, 78.0, 2.4), Quarter::Night => (54.0, 42.0, 0.0), Quarter::Slum => (58.0, 44.0, 0.0), _ => (70.0, 50.0, if far > 0.82 { 2.6 } else { 0.0 }) };
        Grain { w, d: h, way: d.way(3), bend, shake: 0.02 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row {
        if !d.big() { return if s.rank == 1 && s.far < 0.55 { MAIN } else { PORCHES } }
        if !d.capital() {
            return match q { _ if s.square || s.rank == 1 && s.far < 0.6 => MAIN, Quarter::Villas => LAWNS, Quarter::Works | Quarter::Harbour => SHEDS, Quarter::Slum => FLATS, _ => if s.far < 0.42 { STOOPS } else { PORCHES } };
        }
        // what the ground costs: most in the middle, and along an avenue more than round the corner
        let price = 1.15 - s.far * 1.55 + if s.rank <= 2 { 0.22 } else { 0.0 } + tier * 0.05;
        match q {
            Quarter::Villas => if s.far < 0.5 { AVENUE } else { LAWNS },
            Quarter::Works | Quarter::Harbour => SHEDS,
            Quarter::Slum => FLATS,
            Quarter::Edge => PORCHES,
            _ if price > 0.95 => DOWNTOWN,
            _ if price > 0.62 => AVENUE,
            _ if price > 0.34 => if tier > 2.4 { STOOPS } else { WALKUP },
            _ => if s.far > 0.80 { PORCHES } else { STOOPS },
        }
    }
    fn lines(&self, d: &mut Draft) {
        if d.capital() { elevated(d); }
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital => city(d), Kind::Town => main_street(d), _ => crossroads(d) }
    }
}

fn city(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    d.bound(|_| f32::MAX);
    d.ragged(0.05);
    let rad = d.rad;
    let (sx, sz) = (22.0 * d.q(), 17.0 * d.q());
    // ---- the civic square, city hall at the head of it
    d.call(true);
    d.square(m, sx + 2.0, |x, z| x.abs() <= sx && z.abs() <= sz);
    super::crown::basin(d, m, 5.6);
    d.great(m, (sx, sz));
    for f in [0usize, 1, 2, 3] {
        let (fx, fz) = crate::world::block::DIR[f];
        let at = (m.0 - fx as f32 * (sx + w1.wide() * 2.0 + 2.0), m.1 - fz as f32 * (sz + w1.wide() * 2.0 + 2.0));
        if d.seat(&[marks::metro::CITY_HALL], at, f, 3, 0).is_some() { break }
    }
    // ---- the park: as large as anybody dared to ask for
    let (gx, gz) = (rad * 0.215, rad * 0.135);
    let park = d.room(rad * 0.36, rad * 0.64, gx * 2.0 + 24.0, gz * 2.0 + 24.0, |p| if d.p.t.ward_at(p.0 as i32, p.1 as i32).is_some_and(|w| matches!(w.kind, Quarter::Villas | Quarter::College | Quarter::Homes)) { 5.0 } else { -3.0 });
    if let Some(c) = park {
        d.garden(c, gx + 2.0, Garden::Common, |x, z| x.abs() < gx && z.abs() < gz);
        d.call(true);
        let (a, b) = (gx + w2.wide(), gz + w2.wide());
        d.run(&[(c.0 - a, c.1 - b), (c.0 + a, c.1 - b), (c.0 + a, c.1 + b), (c.0 - a, c.1 + b), (c.0 - a, c.1 - b)], w2);
    }
    // ---- avenues one way, numbered streets the other, every one from one side of the town to the other
    let (px, pz) = (sx + w1.wide(), sz + w1.wide());
    let (ax, az) = (112.0, 138.0);
    for s in [-1.0f32, 1.0] {
        d.call(true);
        d.across((m.0 + px * s, m.1), FRAC_PI_2, if s < 0.0 { w1.of(sort::TRAM) } else { w1 });
        d.call(true);
        d.across((m.0, m.1 + pz * s), 0.0, if s > 0.0 { w1.of(sort::TRAM) } else { w2 });
    }
    for k in 1..9 {
        for s in [-1.0f32, 1.0] {
            let (x, z) = (m.0 + (px + ax * k as f32) * s, m.1 + (pz + az * k as f32) * s);
            if (x - m.0).abs() < rad * 0.92 { d.call(true); d.across((x, m.1), FRAC_PI_2, if k % 3 == 2 { w1 } else { w2 }); }
            if (z - m.1).abs() < rad * 0.92 { d.call(true); d.across((m.0, z), 0.0, if k % 3 == 0 { w1 } else { w2 }); }
        }
    }
    // ---- and the one that was there before them
    let a = d.axis();
    let slant = if (a.tan().abs() - 1.0).abs() < 0.8 { a } else { PI * 0.30 * if d.p.s.seed % 2 == 0 { 1.0 } else { -1.0 } };
    d.call(true);
    for s in [0.0, PI] { let t = slant + s; d.lay(out(m, t, sx + 8.0), out(m, t, d.reach(t) * 0.97), w2); }
    for g in d.gates.clone() {
        d.nameless();
        if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 26.0), 2) { if q > 2.0 { d.stray(g, p, 0.0, w1); } else { d.lay(g, p, w1); } }
    }
    yards(d, w3);
}

/// The iron road over the street.
fn elevated(d: &mut Draft) {
    let (m, rad, w1) = (d.m, d.rad, d.way(1));
    let (sx, sz) = (22.0 * d.q(), 17.0 * d.q());
    let (px, pz, ax, az) = (sx + w1.wide(), sz + w1.wide(), 112.0, 138.0);
    let _ = rad;
    // ---- over the street: once round the middle of town, and from there out to the edge of it
    let corner = |a: f32, b: f32| (m.0 + a, m.1 + b);
    let row = |v: &[P]| -> Vec<P> { let mut line = vec![]; for q in v.windows(2) { let n = (apart(q[0], q[1]) / 10.0).ceil() as i32; for k in 0..n { line.push(mix(q[0], q[1], k as f32 / n as f32)); } } line.push(v[v.len() - 1]); line };
    let at = |k: i32, px: f32, step: f32| if k >= 0 { px + step * k as f32 } else { -px - step * (-k - 1) as f32 };
    let mut rounds = vec![];
    for (w, e, n, s) in [(-2, 1, -1, 1), (-1, 2, -1, 1), (-2, 1, -2, 0), (-1, 2, -2, 0), (-3, 2, -2, 1), (-2, 2, -2, 1), (-3, 1, -2, 2), (-3, 3, -3, 2), (1, 3, -2, 1), (-4, -1, -2, 1), (-4, 3, -3, 3)] {
        let (x0, x1, z0, z1) = (at(w, px, ax), at(e, px, ax), at(n, pz, az), at(s, pz, az));
        rounds.push(row(&[corner(x0, z0), corner(x1, z0), corner(x1, z1), corner(x0, z1), corner(x0, z0)]));
    }
    d.over_the_street(rounds, 2.2, 8.0, run::IRON);
    let mut outward = vec![];
    for k in [1, -2, 2, -3, 3, -4] { let x = m.0 + at(k, px, ax); for s in [1.0f32, -1.0] { let mut t = az; while d.inside(x as i32, (m.1 + (t + 10.0) * s) as i32) && !d.is_wet((x, m.1 + (t + 10.0) * s)) { t += 10.0; } if t > az * 2.0 { outward.push(row(&[(x, m.1 + pz * s + 4.0), (x, m.1 + t * s)])); } } }
    d.over_the_street(outward, 2.2, 8.0, run::IRON);
}

/// Rails from the edge of town to where things are made, with sidings. Nobody lives beside them who can help it.
fn yards(d: &mut Draft, w: Way) {
    let Some((x, z)) = d.p.t.wards.iter().find(|w| w.kind == Quarter::Works).map(|w| (w.x as f32, w.z as f32)) else { return };
    let a = upright(d.angle((x, z)));
    let (ux, uz) = (a.cos(), a.sin());
    // straight in from outside, along the edge of the quarter
    let (l, e) = (42.0 * d.k().min(2.0), 7.0 * d.k().min(2.0));
    let Some(c) = d.room(d.rad * 0.5, d.rad * 0.86, if ux.abs() > 0.5 { l * 2.0 } else { e * 2.0 + 2.0 }, if ux.abs() > 0.5 { e * 2.0 + 2.0 } else { l * 2.0 }, |p| -apart(p, (x, z)) * 0.12) else { return };
    let v = d.over(c, l + 20.0, |px, pz| { let (t, s) = (px * ux + pz * uz, px * uz - pz * ux); t.abs() < l && s.abs() < e });
    d.keep(&v, YARD);
    let rails = d.over(c, l + 20.0, |px, pz| { let (t, s) = (px * ux + pz * uz, px * uz - pz * ux); t.abs() < l && s.abs() < e && ((s + e) as i32 % 4 == 1) });
    d.sow(&rails, RAIL_T);
    d.nameless();
    for s in [-1.0f32, 1.0] { let (o, l) = (e + w.wide(), l + 4.0); d.lay((c.0 + uz * o * s - ux * l, c.1 - ux * o * s - uz * l), (c.0 + uz * o * s + ux * l, c.1 - ux * o * s + uz * l), w); }
}

/// A town: one street so wide that the people on one side of it have never met those on the other, a square with the courthouse on it, and the railroad.
fn main_street(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let wide = way(w1.half + 1.0, w1.walk + 1.2, w1.bridge);
    let wide = Way { rank: 1, ..wide };
    let (l, s) = (21.0 * d.q(), 16.0 * d.q());
    let off = wide.wide() + s;
    let c = (m.0 - uz * off, m.1 + ux * off);
    d.call(true);
    d.square(m, 9.0, |x, z| x.abs() < 8.0 && z.abs() < 8.0);
    d.across(m, a, wide);
    // the square beside it, grass and old trees, and the town hall in the middle with its door to the street
    let f = toward(c, m);
    let (fx, fz) = crate::world::block::DIR[f];
    d.seat(&[TOWN_HALL], (c.0 + fx as f32 * 8.0, c.1 + fz as f32 * 8.0), f, 0, 0);
    let (rx, rz) = if ux.abs() > 0.5 { (l, s) } else { (s, l) };
    d.garden(c, l + 1.0, Garden::Formal, |x, z| x.abs() < rx && z.abs() < rz);
    d.call(false);
    let (qx, qz) = (rx + w3.wide(), rz + w3.wide());
    d.run(&[(c.0 - qx, c.1 - qz), (c.0 + qx, c.1 - qz), (c.0 + qx, c.1 + qz), (c.0 - qx, c.1 + qz), (c.0 - qx, c.1 - qz)], w3);
    d.great(m, (10.0, 10.0));
    // and across it, where it began
    for k in -4..=4 {
        let t = k as f32 * 88.0;
        if t.abs() > d.rad * 0.9 { continue }
        d.call(k == 0);
        d.across((m.0 + ux * t, m.1 + uz * t), a + FRAC_PI_2, if k % 2 == 0 { w2 } else { w3 });
    }
    for k in [-2, -1, 1, 2] { let o = off + s + (k as f32).abs() * 96.0; if o < d.rad * 0.86 { let e = (k as f32).signum(); d.call(false); d.across((m.0 - uz * o * e, m.1 + ux * o * e), a, if (k as i32).abs() == 1 { w2 } else { w3 }); } }
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 20.0), 2) { if q > 1.0 { d.stray(g, p, 0.0, w1); } } }
    yards(d, w3);
}

/// A village: somewhere to fill up, somewhere to eat, somewhere to sleep, and the road goes on.
fn crossroads(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let village = d.kind() == Kind::Village;
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    d.call(true);
    d.square(m, 8.0, |x, z| x.abs() < 7.0 && z.abs() < 7.0);
    d.across(m, a, w1);
    for g in d.gates.clone() { d.nameless(); let e = if (g.0 - m.0) * ux + (g.1 - m.1) * uz > 0.0 { 0.7 } else { -0.7 }; d.stray(g, (m.0 + ux * d.rad * e, m.1 + uz * d.rad * e), 1.0, w1); }
    d.call(false);
    d.lay((m.0 - uz * d.rad * 0.72, m.1 + ux * d.rad * 0.72), (m.0 + uz * d.rad * 0.72, m.1 - ux * d.rad * 0.72), w2);
    if !village { return }
    // what stands along the highway stands back from it, with room before the door to stop
    for (k, a) in [marks::metro::DINER, marks::metro::MOTEL, marks::metro::SILOS].into_iter().enumerate() {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let t = [-44.0f32, 62.0, 86.0][k];
        let o = w1.wide() + if k == 1 { 3.0 } else { 1.0 };
        let p = (m.0 + ux * t - uz * o * side, m.1 + uz * t + ux * o * side);
        let like = ARCHES[a as usize].own.map_or(0, |o| o.want.0);
        if d.p.s.people >= like { d.seat_one(a, p, toward(p, (m.0 + ux * t, m.1 + uz * t)), 1, 0); }
    }
    for s in [-1.0f32, 1.0] {
        d.nameless();
        let o = 66.0 * s;
        d.lay((m.0 - uz * o - ux * d.rad * 0.5, m.1 + ux * o - uz * d.rad * 0.5), (m.0 - uz * o + ux * d.rad * 0.5, m.1 + ux * o + uz * d.rad * 0.5), w3);
        for e in [-1.0f32, 1.0] { let q = d.rad * 0.5 * e; d.lay((m.0 - uz * o + ux * q, m.1 + ux * o + uz * q), (m.0 + ux * q, m.1 + uz * q), w3); }
    }
    let _ = FRAC_PI_2;
}
