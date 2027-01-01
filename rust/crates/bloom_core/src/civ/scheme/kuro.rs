//! Kurogane. The station was first. Everything else is as near to it as it could get: the crossing where everybody crosses at once, the towers over
//! that, and between the towers what was there before them, lanes as wide as an umbrella with a bar behind every door. A ring of rails goes round it on a beam, and the
//! water goes through it in a cut of concrete. Blocks have numbers. Nobody can find anything, and nobody is lost.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct Kuro;

const TOWERS: Row = wall(&[(SKYSCRAPER, 5), (APARTMENTS, 2)], (16, 22), (16, 22), (14, 24), 14);
const PENCILS: Row = wall(&[(CAPSULE, 4), (APARTMENTS, 2), (LOFT, 1)], (9, 14), (11, 15), (5, 10), 40);
const DANCHI: Row = wall(&[(APARTMENTS, 5), (TENEMENT, 2)], (16, 22), (12, 15), (5, 8), 6);
const LANES: Row = wall(&[(ROW_HOUSE, 5), (TOWNHOUSE, 2), (CAPSULE, 1)], (6, 9), (8, 11), (2, 3), 18);
const YOKOCHO: Row = wall(&[(ROW_HOUSE, 3), (LOFT, 1), (CAPSULE, 1)], (6, 9), (8, 11), (2, 4), 68);
const SUMP: Row = wall(&[(SHACK, 2), (TENEMENT, 4), (CAPSULE, 2), (LODGING, 1)], (6, 12), (8, 12), (2, 6), 12);
const GARDENED: Row = free(&[(VILLA, 4), (TOWNHOUSE, 2), (MANSION, 1)], (13, 18), (15, 20), 4, 3, (2, 3));
const SHED: Row = wall(&[(TENEMENT, 2), (LODGING, 2), (CAPSULE, 1)], (10, 15), (10, 14), (2, 5), 12);

impl Scheme for Kuro {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(5.6, 3.0, 60.0), way(3.8, 2.0, 46.0), way(2.5, 1.0, 28.0), way(1.5, 0.0, 12.0)] } else { [way(3.2, 1.4, 34.0), way(2.4, 0.8, 24.0), way(1.8, 0.0, 14.0), way(1.2, 0.0, 8.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { trees: [16.0, 0.0], lamps: [14.0, 16.0, 22.0, 26.0], things: 9.0, shade: false }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        let (w, h, rank) = match q { Quarter::Heart => (64.0, 58.0, 3), Quarter::Market => (48.0, 42.0, 3), Quarter::Night => (30.0, 27.0, 4), Quarter::Slum => (34.0, 30.0, 4), Quarter::Works | Quarter::Harbour => (84.0, 72.0, 3), Quarter::Villas => (58.0, 50.0, 3), Quarter::Edge => (66.0, 58.0, 3), _ => if far < 0.5 { (52.0, 46.0, 3) } else { (42.0, 34.0, 4) } };
        Grain { w, d: h, way: d.way(rank), bend: if rank == 4 { 0.9 } else { 0.0 }, shake: if rank == 4 { 0.16 } else { 0.06 } }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row {
        if !d.big() { return if s.rank <= 2 && s.far < 0.6 { LANES.shops(40) } else { LANES } }
        let city = d.capital();
        match q {
            Quarter::Heart if city => if s.rank <= 2 || s.square { TOWERS } else { PENCILS },
            Quarter::Heart | Quarter::Market => if s.rank <= 2 { PENCILS } else { YOKOCHO },
            Quarter::Night => YOKOCHO,
            Quarter::Slum => SUMP,
            Quarter::Villas => if s.far < 0.45 && city { TOWERS.shops(4) } else { GARDENED },
            Quarter::Works | Quarter::Harbour => SHED,
            _ => if s.rank <= 2 && s.far < 0.55 && city { PENCILS.shops(24) } else if s.far > 0.6 && s.len() > 34 && tier < 2.6 && city { DANCHI } else { LANES },
        }
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital => station(d), Kind::Town => arcade(d), _ => road(d) }
    }
}

fn station(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let rad = d.rad;
    d.ragged(0.04);
    d.call(true);
    d.square(m, 24.0, |x, z| x.abs() <= 21.0 && z.abs() <= 16.0);
    let o = d.order_of(MONUMENT, 3.0, m);
    let (w, q) = crate::civ::plan::footprint(&o);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - w / 2, y, z: m.1 as i32 - q / 2, rot: 2, w, d: q }, true);
    d.great(m, (21.0, 16.0));
    // the station, on whichever side of it is left
    for f in [0usize, 2, 1, 3] {
        let (fx, fz) = crate::world::block::DIR[f];
        let at = (m.0 - fx as f32 * (23.0 + w2.wide() * 2.0), m.1 - fz as f32 * (18.0 + w2.wide() * 2.0));
        if d.seat(&[STATION], at, f, 2, 0).is_some() { break }
    }
    // ---- a street round the square, and eight that go out from the corners and the sides of it
    let (qx, qz) = (21.0 + w2.wide(), 16.0 + w2.wide());
    d.call(true);
    d.run(&[(m.0 - qx, m.1 - qz), (m.0 + qx, m.1 - qz), (m.0 + qx, m.1 + qz), (m.0 - qx, m.1 + qz), (m.0 - qx, m.1 - qz)], w2);
    for s in [-1.0f32, 1.0] {
        d.call(true);
        d.lay((m.0 + qx * s, m.1 - rad), (m.0 + qx * s, m.1 + rad), if s > 0.0 { w1 } else { w2 });
        d.call(true);
        d.lay((m.0 - rad, m.1 + qz * s), (m.0 + rad, m.1 + qz * s), if s > 0.0 { w1.of(sort::TRAM) } else { w2 });
    }
    // ---- the loop: the line that never stops, and the road under it
    let (a, b) = (rad * 0.50, rad * 0.43);
    let round = move |t: f32| { let (c, s) = (t.cos().abs() / a, t.sin().abs() / b); (c.powi(4) + s.powi(4)).powf(-0.25) };
    d.call(true);
    d.ring(m, round, w2);
    let n = (a * TAU / 9.0) as i32;
    let line: Vec<P> = (0..=n).map(|i| { let t = i as f32 / n as f32 * TAU; out(m, t, round(t)) }).collect();
    d.viaduct(&line, 2.0, 9.0, run::BEAM);
    d.call(true);
    d.ring(m, move |t| round(t) * 1.66, w1);
    for g in d.gates.clone() { d.nameless(); let t = d.angle(g); d.stray(g, out(m, t, (round(t) * 1.66).min(d.reach(t) * 0.9)), 0.0, w1); }
    // ---- water, in a cut
    cut(d, rad * 0.30, 3.6, 2.4);
    // ---- a wood with a shrine in it, in the middle of all that, which nobody has ever dared to build on
    if let Some(c) = d.room(rad * 0.30, rad * 0.72, 70.0, 62.0, |p| -apart(p, m) * 0.02) {
        let f = toward(c, m);
        let (fx, fz) = crate::world::block::DIR[f];
        d.seat(&[PAGODA, SHRINE], (c.0 + fx as f32 * 4.0, c.1 + fz as f32 * 4.0), f, 1, 0);
        d.garden(c, 36.0, Garden::Stroll, |x, z| x.abs() < 32.0 && z.abs() < 28.0);
        d.path(&[c, (c.0 + fx as f32 * 34.0, c.1 + fz as f32 * 30.0)], 1.5);
        d.call(false);
        let (rx, rz) = (32.0 + w3.wide(), 28.0 + w3.wide());
        d.run(&[(c.0 - rx, c.1 - rz), (c.0 + rx, c.1 - rz), (c.0 + rx, c.1 + rz), (c.0 - rx, c.1 + rz), (c.0 - rx, c.1 - rz)], w3);
    }
}

/// A canal right across the town, past the middle of it at some distance: from the water to the water, if there is any.
pub fn cut(d: &mut Draft, off: f32, half: f32, walk: f32) {
    let a = d.water().map_or(d.axis() + FRAC_PI_2, |w| w.0);
    let a = upright(a);
    let (ux, uz) = (a.cos(), a.sin());
    let side = if d.p.s.seed % 2 == 0 { 1.0 } else { -1.0 };
    let c = (d.m.0 - uz * off * side, d.m.1 + ux * off * side);
    let n = (d.rad * 2.0 / 8.0) as i32;
    let line: Vec<P> = (0..=n).map(|i| { let t = (i as f32 / n as f32 * 2.0 - 1.0) * d.rad; (c.0 + ux * t, c.1 + uz * t) }).filter(|p| apart(*p, d.m) < d.reach(d.angle(*p)) && !d.is_wet(*p)).collect();
    // (not up a hill, and not through somebody's front door)
    let (lo, hi) = line.iter().map(|p| d.high(*p)).fold((f32::MAX, f32::MIN), |q, h| (q.0.min(h), q.1.max(h)));
    if line.len() < 8 || hi - lo > 9.0 || line.windows(2).any(|q| apart(q[0], q[1]) > 12.0) || line.iter().any(|p| d.cell(*p).is_none_or(|i| matches!(d.p.t.tile.at(i), LOT | PLAZA_T))) { return }
    d.canal(&line, half, walk, run::CANAL);
}

/// A town: the covered street from the station to the shrine, and lanes to both sides of it.
fn arcade(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let a = upright(d.axis() + FRAC_PI_2);
    let (ux, uz) = (a.cos(), a.sin());
    let l = d.rad * 0.46;
    d.call(true);
    d.square(m, 11.0, |x, z| x.abs() < 10.0 && z.abs() < 10.0);
    let covered = Way { half: 3.0, walk: 1.4, rank: 1, sort: sort::COVERED, bridge: 30.0 };
    d.lay((m.0 - ux * l, m.1 - uz * l), (m.0 + ux * l, m.1 + uz * l), covered);
    d.great(m, (10.0, 10.0));
    let (s, t) = ((m.0 - ux * (l + 6.0), m.1 - uz * (l + 6.0)), (m.0 + ux * (l + 4.0), m.1 + uz * (l + 4.0)));
    d.square((m.0 - ux * l, m.1 - uz * l), 14.0, |x, z| x.abs() < 12.0 && z.abs() < 12.0);
    let st = (s.0 - ux * 8.0, s.1 - uz * 8.0);
    d.seat(&[STATION], st, toward(st, m), 2, 2);
    let c = (t.0 + ux * 16.0, t.1 + uz * 16.0);
    d.seat(&[SHRINE, PAGODA], c, toward(c, m), 1, 0);
    d.garden(c, 24.0, Garden::Stroll, |x, z| x.hypot(z) < 21.0);
    d.path(&[t, c], 1.5);
    d.call(false);
    d.ring(c, |_| 23.0, w3);
    for k in [-1.0f32, 0.0, 1.0] {
        d.call(true);
        let p = (m.0 + ux * k * l * 0.78, m.1 + uz * k * l * 0.78);
        d.lay((p.0 - uz * d.rad * 0.95, p.1 + ux * d.rad * 0.95), (p.0 + uz * d.rad * 0.95, p.1 - ux * d.rad * 0.95), if k == 0.0 { w1 } else { w2 });
    }
    for s in [-1.0f32, 1.0] { d.call(false); let o = 54.0 * s; d.lay((m.0 - uz * o - ux * d.rad * 0.9, m.1 + ux * o - uz * d.rad * 0.9), (m.0 - uz * o + ux * d.rad * 0.9, m.1 + ux * o + uz * d.rad * 0.9), w2); }
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 20.0), 2) { if q > 1.0 { d.stray(g, p, 0.0, w1); } } }
    cut(d, d.rad * 0.62, 2.6, 1.4);
}

fn road(d: &mut Draft) {
    let (w1, w3) = (d.way(1), d.way(3));
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    d.call(true);
    d.square(m, 8.0, |x, z| x.abs() < 7.0 && z.abs() < 7.0);
    d.lay((m.0 - ux * d.rad * 0.95, m.1 - uz * d.rad * 0.95), (m.0 + ux * d.rad * 0.95, m.1 + uz * d.rad * 0.95), w1);
    for g in d.gates.clone() { d.nameless(); let e = if (g.0 - m.0) * ux + (g.1 - m.1) * uz > 0.0 { 0.7 } else { -0.7 }; d.stray(g, (m.0 + ux * d.rad * e, m.1 + uz * d.rad * e), 1.0, w1); }
    let side = if d.p.s.seed % 2 == 0 { 1.0 } else { -1.0 };
    let c = (m.0 - uz * d.rad * 0.55 * side, m.1 + ux * d.rad * 0.55 * side);
    d.seat(&[SHRINE], c, toward(c, m), 1, 0);
    d.garden(c, 18.0, Garden::Stroll, |x, z| x.hypot(z) < 15.0);
    d.call(false);
    d.lay(m, mix(m, c, 0.66), w3);
    d.lay(m, (m.0 + uz * d.rad * 0.7 * side, m.1 - ux * d.rad * 0.7 * side), w3);
    for s in [-1.0f32, 1.0] { d.nameless(); let o = 34.0 * s; d.lay((m.0 + ux * o - uz * d.rad * 0.5, m.1 + uz * o + ux * d.rad * 0.5), (m.0 + ux * o + uz * d.rad * 0.5, m.1 + uz * o - ux * d.rad * 0.5), w3); }
}
