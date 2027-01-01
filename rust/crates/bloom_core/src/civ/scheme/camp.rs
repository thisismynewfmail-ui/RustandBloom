//! Forts and camps: places that were not founded, but taken up.
//!
//! A fort is laid out by somebody who thinks in lines of fire. The wall goes in and out in points, so that there is nowhere at the foot of it where one cannot be
//! shot at; water lies before it; and everything inside is where it is because of how long it takes to run from there to the wall. Families live in what is left.
//! A camp is laid out by nobody, and always comes out the same: the fire in the middle, the wagons round the outside, the beasts downwind.

use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::civ::guild::marks::common;
use crate::civ::terms::Calling;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Is it a place for soldiers, or one that will be gone in spring, and not a town that happens to be small?
pub fn fort_here(d: &Draft) -> bool {
    matches!(d.kind(), Kind::Village | Kind::Hamlet) && d.p.s.calling == Calling::Garrison
}
pub fn camp_here(d: &Draft) -> bool {
    d.kind() == Kind::Hamlet && d.p.s.calling == Calling::Camp
}

/// How far out a wall with so many points is in a direction. Where a gate is to be, it is furthest in.
fn points(t: f32, n: f32, r: f32) -> f32 {
    let k = (t / TAU * n + 0.5).rem_euclid(1.0);
    r * (0.76 + 0.24 * (k - 0.5).abs() * 2.0)
}

pub fn fort(d: &mut Draft) {
    let village = d.kind() == Kind::Village;
    let (w1, w2, w3, w4) = (d.way(1), d.way(2), d.way(3), d.way(4));
    let m = d.m;
    let rad = d.rad;
    // ---- what it is all for. The middle of the place is the ground before it, where everybody has to stand in rows; the wall goes round both
    let what = if village && rad > 150.0 { common::FORT } else { common::STOCKADE };
    let (half, deep) = (ARCHES[what as usize].w.1 as f32 * 0.5, ARCHES[what as usize].d.1 as f32);
    let n = 8.0;
    let r = rad * 0.875;
    let c = (m.0, m.1 - rad * 0.30);
    let at = move |t: f32| points(t, n, r);
    // the great road goes past it, in by one gate and out by another
    let road = if village { c.1 + at(std::f32::consts::FRAC_PI_4) * std::f32::consts::FRAC_1_SQRT_2 } else { m.1 + 17.0 };
    let (sx, sz) = (if village { 36.0 } else { 20.0 }, road - m.1 - w1.wide());
    d.call(true);
    d.square(m, sx + 2.0, |x, z| x.abs() <= sx && z.abs() <= sz);
    // (on poor ground a smaller one, which does not need as much of it level)
    if !d.seat_one(what, (m.0, m.1 - sz - 5.0), 2, 2, 0) { d.seat_one(common::STOCKADE, (m.0, m.1 - sz - 5.0), 2, 2, 0); }
    d.call(true);
    d.lay((m.0 - rad * 0.97, road), (m.0 + rad * 0.97, road), w1);
    d.call(true);
    d.lay((m.0, m.1 + sz - 2.0), (m.0, m.1 + rad * 0.97), w1);
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 22.0), 2) { if q > 1.0 { d.stray(g, p, 1.0, w1); } } }
    // ---- a street down either side of it, and one behind
    let side = half + 3.0 + w3.wide();
    let back = m.1 - sz - 5.0 - deep - 3.0 - w3.wide();
    for s in [-1.0f32, 1.0] { d.call(s > 0.0); d.lay((m.0 + side * s, road), (m.0 + side * s, back), w2); }
    d.nameless();
    d.lay((m.0 - side, back), (m.0 + side, back), w3);
    d.call(false);
    d.lay((m.0, back), (m.0, m.1 - rad * 1.1), w2);
    // ---- and for those who live here because somebody else has to
    for s in [-1.0f32, 1.0] {
        let o = side + 50.0;
        if o < rad * 0.80 { d.call(false); d.lay((m.0 + o * s, m.1 - rad * 0.74), (m.0 + o * s, m.1 + rad * 0.62), w3); }
        d.call(false);
        d.lay((m.0 + side * s, m.1 - rad * 0.34), (m.0 + rad * 0.86 * s, m.1 - rad * 0.34), w3);
    }
    d.call(false);
    d.lay((m.0 - rad * 0.66, road + 52.0), (m.0 + rad * 0.66, road + 52.0), w3);
    if !village || d.set.walls < 0.1 { return }
    // ---- the gates are where the roads go through, and there the wall goes in
    let q = at(std::f32::consts::FRAC_PI_4) * std::f32::consts::FRAC_1_SQRT_2;
    for (p, f) in [((c.0 + q, road), 1usize), ((c.0 - q, road), 3), ((c.0, c.1 + at(FRAC_PI_2)), 2), ((c.0, c.1 - at(-FRAC_PI_2)), 0)] { d.gate_at(p, f); }
    d.wall(c, at, 36.0);
    // water, as far before it as a man can jump and no further
    let count = (r * TAU / 5.0) as i32;
    let line: Vec<P> = (0..=count).map(|i| { let t = i as f32 / count as f32 * TAU; out(c, t, at(t) + 9.0) }).collect();
    let (lo, hi) = line.iter().map(|p| d.high(*p)).fold((f32::MAX, f32::MIN), |q, h| (q.0.min(h), q.1.max(h)));
    if hi - lo < 12.0 && d.set.water > 0.05 { d.canal(&line, 3.2, 0.0, run::MOAT); }
    // and a lane behind it, for whoever has to run
    d.call(false);
    d.ring(c, |t| at(t) - 7.0, w4);
}

pub fn camp(d: &mut Draft) {
    let (w2, w3) = (d.way(2), Way { walk: 0.0, ..d.way(3) });
    let rad = d.rad;
    d.nameless();
    // ---- the great fire and the tents round it, its gate to where they came from
    let a = d.gates.first().map_or(FRAC_PI_2, |g| d.angle(*g));
    let f = toward(d.m, out(d.m, a, 9.0));
    let (fx, fz) = crate::world::block::DIR[f];
    // (nobody pitches a tent in a river. They go along it until there is ground enough)
    let about: Vec<P> = std::iter::once(d.m).chain((1..7).flat_map(|k| (0..8).map(move |e| (k as f32 * 13.0, e as f32 * TAU / 8.0))).map(|(r, e)| out(d.m, a + e, r))).collect();
    let m = about.into_iter().find(|c| (c.0 == d.m.0 && c.1 == d.m.1 || d.dry(*c, 34.0)) && d.seat_one(common::ENCAMPMENT, (c.0 + fx as f32 * 42.0, c.1 + fz as f32 * 42.0), f, 2, 0)).unwrap_or(d.m);
    // a track all round it, and one to every road
    let round = |t: f32| { let (c, s) = (t.cos().abs() / 56.0, t.sin().abs() / 54.0); (c.powi(6) + s.powi(6)).powf(-1.0 / 6.0) };
    d.ring(m, round, w3);
    for g in d.gates.clone() { let t = d.angle(g); d.stray(g, out(m, t, round(t)), 4.0, w2); }
    // ---- others who have joined them since, each with a fire of their own; carts; and a place for the beasts
    let n = if d.p.s.people > 40 { 4 } else { 3 };
    let mut had = 0;
    for k in 0..10 {
        if had >= n { break }
        let t = a + 1.1 + k as f32 * 0.72;
        if d.gates.iter().any(|g| ((d.angle(*g) - t + PI).rem_euclid(TAU) - PI).abs() < 0.35) { continue }
        let what = if had == 1 { common::WAGON_PARK } else { common::TENT_LINES };
        let (w, e) = (ARCHES[what as usize].w.1 as f32, ARCHES[what as usize].d.1 as f32);
        let c = out(m, t, (round(t) + 6.0 + w.max(e) * 0.5).min(rad * 1.02));
        let g = toward(c, m);
        let (gx, gz) = crate::world::block::DIR[g];
        if d.seat_one(what, (c.0 + gx as f32 * e * 0.5, c.1 + gz as f32 * e * 0.5), g, 1, 0) { had += 1; }
    }
    for k in 0..3 { let t = a + 2.6 + k as f32 * 1.3; let c = out(m, t, rad * 0.9); if d.dry(c, 8.0) { let v = d.over(c, 9.0, |x, z| x.hypot(z) < 8.0); d.keep(&v, YARD); } }
}
