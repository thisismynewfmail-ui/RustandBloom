//! Yukimori. The castle looks south, and the town lies at its feet in the order in which people are to be asked in: those with two swords first, behind hedges;
//! then whoever sells them things, in streets as straight as a comb, narrow in front and deep as a well; then the temples in one long row where an army would come from; and
//! on an island of its own, with one bridge, everything nobody admits to. The great road comes through, and turns twice at right angles on the way, so that nobody rides through at a gallop.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct Yuki;

const MACHIYA: Row = wall(&[(ROW_HOUSE, 5), (TOWNHOUSE, 3)], (6, 9), (12, 17), (2, 2), 44);
const URADANA: Row = wall(&[(ROW_HOUSE, 4), (TOWNHOUSE, 1)], (6, 9), (9, 13), (2, 2), 10);
const SAMURAI: Row = free(&[(VILLA, 4), (TOWNHOUSE, 2), (MANSION, 1)], (14, 20), (17, 23), 6, 4, (0, 0));
const NAGAYA: Row = wall(&[(ROW_HOUSE, 4), (LODGING, 1), (SHACK, 2)], (6, 8), (7, 10), (1, 2), 8);
const MINKA: Row = free(&[(FARMHOUSE, 4), (COTTAGE, 3), (LONGHOUSE, 1)], (11, 15), (13, 18), 7, 3, (0, 0));
const RYOKAN: Row = wall(&[(TOWNHOUSE, 2), (ROW_HOUSE, 2), (LODGING, 2)], (9, 14), (11, 15), (2, 3), 40);

impl Scheme for Yuki {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(3.8, 1.3, 40.0), way(2.7, 1.0, 28.0), way(2.0, 0.6, 16.0), way(1.3, 0.0, 7.0)] } else { [way(2.5, 0.8, 28.0), way(2.0, 0.5, 18.0), way(1.5, 0.0, 10.0), way(1.1, 0.0, 6.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { trees: [18.0, 0.0], lamps: [15.0, 20.0, 30.0, 0.0], things: 15.0, shade: true }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        let (w, h, bend) = match q { Quarter::Villas | Quarter::Garrison => (62.0, 54.0, 0.0), Quarter::Slum | Quarter::Night => (34.0, 30.0, 0.0), Quarter::Faith => (66.0, 60.0, 0.0), Quarter::Edge => (72.0, 68.0, 2.4), Quarter::Works | Quarter::Harbour => (56.0, 50.0, 0.0), _ => (44.0, 64.0, 0.0) };
        if !d.big() { return Grain { w: 64.0, d: 58.0, way: d.way(3), bend: 2.6, shake: 0.2 } }
        Grain { w, d: h, way: d.way(if matches!(q, Quarter::Slum | Quarter::Night) { 4 } else { 3 }), bend: if far > 0.85 { 1.6 } else { bend }, shake: 0.03 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, _tier: f32) -> Row {
        if !d.big() { return if s.rank == 1 && s.far < 0.45 { URADANA.shops(18) } else { MINKA } }
        match q {
            Quarter::Villas | Quarter::Garrison | Quarter::Faith => SAMURAI,
            Quarter::Slum => NAGAYA,
            Quarter::Edge => MINKA,
            Quarter::Night => RYOKAN,
            _ => if s.rank <= 2 { MACHIYA } else if s.far > 0.84 { MINKA } else { URADANA },
        }
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital => castle(d), Kind::Town => if d.p.s.seed % 3 == 0 || d.water().is_some_and(|w| w.1 < 0.14) { springs(d) } else { post(d) }, _ => terraces(d) }
    }
}

fn castle(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let rad = d.rad;
    // ---- the castle on the best ground north of the middle, two waters round it
    let works = crate::civ::site::great_works_of(d.p.s, d.p.map.seed, 1);
    let mut keep = None;
    if let Some(a) = works.first().copied() {
        let q = ARCHES[a as usize].d.1 as f32;
        let wide = (ARCHES[a as usize].w.1.max(ARCHES[a as usize].d.1) + 58) as f32;
        if let Some(c) = d.room(rad * 0.28, rad * 0.56, wide, wide, |p| d.high(p) * 0.14 - (p.1 - m.1) * 0.05 - apart(p, (m.0, m.1 - rad * 0.42)) * 0.06) {
            if d.seat_one(a, (c.0, c.1 + q * 0.5), 2, 7, 0) { keep = Some(c); }
        }
    }
    for a in works.iter().copied().skip(1) { d.estate(a, 0.4, 0.76); }
    if let Some(c) = keep {
        let r = works.first().map_or(50.0, |a| ARCHES[*a as usize].w.1.max(ARCHES[*a as usize].d.1) as f32 * 0.5 + 16.0);
        let round = move |t: f32, r: f32| { let (x, z) = (t.cos().abs() / r, t.sin().abs() / r); (x.powi(6) + z.powi(6)).powf(-1.0 / 6.0) };
        if d.steep(c, r + 2.0) < 13.0 * d.set.water.min(1.4) {
            let n = (r * TAU / 7.0) as i32;
            let line: Vec<P> = (0..=n).map(|i| { let t = i as f32 / n as f32 * TAU; out(c, t, round(t, r)) }).collect();
            // (the way in goes over it before there is any)
            d.lay((c.0, c.1 + r - 12.0), (c.0, c.1 + r + 12.0), w1);
            d.canal(&line, 5.4, 0.0, run::MOAT);
        }
        d.call(true);
        d.ring(c, move |t| round(t, r + 8.0 + w2.wide()), w2);
        // the street from its gate to the middle of town
        d.call(true);
        d.lay((c.0, c.1 + r + 8.0), (c.0, m.1), w1);
        if (c.0 - m.0).abs() > 4.0 { d.lay((c.0, m.1), m, w1); }
    }
    // ---- the crossing where distances are measured from
    d.call(true);
    d.square(m, 23.0, |x, z| x.abs() <= 21.0 && z.abs() <= 21.0);
    let o = d.order_of(MONUMENT, 3.0, m);
    let (w, q) = crate::civ::plan::footprint(&o);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - w / 2, y, z: m.1 as i32 - q / 2, rot: 2, w, d: q }, true);
    // ---- the great road, with its two turnings; and the streets to both sides of it
    let a = upright(d.axis());
    great_road(d, a, 34.0, w1);
    let (ux, uz) = (a.cos(), a.sin());
    for s in [-1.0f32, 1.0] {
        for k in 1..6 {
            let (o, e) = (106.0 * k as f32 * s, 118.0 * k as f32 * s);
            if o.abs() < rad * 0.88 { d.call(k < 3); d.across((m.0 - uz * o, m.1 + ux * o), a, if k % 2 == 1 { w2 } else { w3 }); }
            if e.abs() < rad * 0.88 { d.call(k < 3); d.across((m.0 + ux * e, m.1 + uz * e), a + FRAC_PI_2, if k % 2 == 1 { w2 } else { w3 }); }
        }
    }
    // ---- temples in a row, on the side nobody comes from on business
    row_of_temples(d, 0.76, w2);
    super::kuro::cut(d, rad * 0.30, 3.2, 1.8);
    let (gx, gz) = (30.0 * (d.k() * 0.74).max(1.0), 25.0 * (d.k() * 0.74).max(1.0));
    if let Some(c) = d.room(rad * 0.34, rad * 0.74, gx * 2.0 + 8.0, gz * 2.0 + 8.0, |p| if d.p.t.ward_at(p.0 as i32, p.1 as i32).is_some_and(|w| matches!(w.kind, Quarter::Villas | Quarter::Faith)) { 4.0 } else { 0.0 }) {
        d.garden(c, gx + 3.0, Garden::Stroll, |x, z| x.abs() < gx && z.abs() < gz);
        d.call(false);
        let (rx, rz) = (gx + w3.wide(), gz + w3.wide());
        d.run(&[(c.0 - rx, c.1 - rz), (c.0 + rx, c.1 - rz), (c.0 + rx, c.1 + rz), (c.0 - rx, c.1 + rz), (c.0 - rx, c.1 - rz)], w3);
    }
}

/// In at one end and out at the other, and twice round a corner between them.
fn great_road(d: &mut Draft, a: f32, step: f32, w: Way) {
    let (ux, uz) = (a.cos(), a.sin());
    let m = d.m;
    let side = if d.p.s.seed % 2 == 0 { 1.0 } else { -1.0 };
    d.call(true);
    for s in [-1.0f32, 1.0] {
        let k = d.rad * 0.46 * s;
        let o = step * side * s;
        let (p, q) = ((m.0 + ux * k, m.1 + uz * k), (m.0 + ux * k - uz * o, m.1 + uz * k + ux * o));
        d.run(&[m, p, q, (q.0 + ux * (d.rad * 0.95 - k.abs()) * s, q.1 + uz * (d.rad * 0.95 - k.abs()) * s)], w);
    }
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 18.0), 1) { if q > 1.0 { d.stray(g, p, 1.0, w); } } }
}
fn row_of_temples(d: &mut Draft, far: f32, w: Way) {
    let a = d.p.t.wards.iter().find(|w| w.kind == Quarter::Faith).map_or(d.axis() + FRAC_PI_2, |w| d.angle((w.x as f32, w.z as f32)));
    let a = upright(a);
    let (ux, uz) = (a.cos(), a.sin());
    let c = (d.m.0 + ux * d.rad * far, d.m.1 + uz * d.rad * far);
    d.call(false);
    let l = d.rad * 0.44;
    d.lay((c.0 - uz * l, c.1 + ux * l), (c.0 + uz * l, c.1 - ux * l), w);
    d.lay(c, (d.m.0 + ux * d.rad * 0.3, d.m.1 + uz * d.rad * 0.3), w);
    let (x, z) = (c.0 + ux * (w.wide() + 2.0), c.1 + uz * (w.wide() + 2.0));
    let f = toward((x, z), d.m);
    for (k, v) in [(-1.0f32, &[PAGODA, SHRINE][..]), (0.0, &[TEMPLE, MONASTERY]), (1.0, &[SHRINE, PAGODA])] { d.seat(v, (x - uz * k * 62.0, z + ux * k * 62.0), f, 2, 0); }
}

/// A town on the great road: inns, and a flight of steps up to the temple at the far end.
fn post(d: &mut Draft) {
    let (w1, w2) = (d.way(1), d.way(2));
    let m = d.m;
    let a = upright(d.axis());
    d.call(true);
    d.square(m, 17.0, |x, z| x.abs() <= 15.0 && z.abs() <= 15.0);
    let o = d.order_of(MONUMENT, 2.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 5, y, z: m.1 as i32 - 5, rot: 2, w: 10, d: 10 }, true);
    d.great(m, (15.0, 15.0));
    great_road(d, a, 27.0, w1);
    let (ux, uz) = (a.cos(), a.sin());
    for s in [-2.0f32, -1.0, 1.0, 2.0] { d.call(false); let o = 84.0 * s; d.across((m.0 - uz * o, m.1 + ux * o), a, w2); }
    for k in [-2.0f32, -1.0, 0.0, 1.0, 2.0] { d.call(false); let o = 92.0 * k; d.across((m.0 + ux * o, m.1 + uz * o), a + FRAC_PI_2, w2); }
    row_of_temples(d, 0.7, w2);
}

/// A town at the hot springs: a stream down the middle of it between stone walls, a bridge every few houses, and steam.
fn springs(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let l = d.rad * 0.82;
    let at = |t: f32, o: f32| (m.0 + ux * t - uz * o, m.1 + uz * t + ux * o);
    d.call(true);
    d.square(m, 18.0, |x, z| x.abs() <= 17.0 && z.abs() <= 17.0);
    d.great(m, (17.0, 17.0));
    let n = (l * 2.0 / 7.0) as i32;
    let side = 5.4 + w2.wide();
    // (both streets and the bridges first; the water goes under them)
    for s in [-1.0f32, 1.0] { d.call(s > 0.0); d.lay(at(-l, side * s), at(l, side * s), if s > 0.0 { Way { rank: 1, ..w2 } } else { w2 }); }
    let mut t = -l + 16.0;
    while t < l { if t.abs() > 20.0 { d.nameless(); d.lay(at(t, -side), at(t, side), w3); } t += 34.0; }
    for s in [-1.0f32, 1.0] { let line: Vec<P> = (0..=n / 2).map(|i| at(s * (18.0 + i as f32 / (n / 2) as f32 * (l - 18.0)), 0.0)).collect(); d.canal(&line, 3.4, 0.0, run::CANAL); }
    for k in [-2.0f32, -1.0, 1.0, 2.0] { d.call(false); let o = 86.0 * k; d.lay(at(o, -d.rad * 0.8), at(o, d.rad * 0.8), w2); d.call(false); d.lay(at(-d.rad * 0.7, 88.0 * k), at(d.rad * 0.7, 88.0 * k), w3); }
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 18.0), 2) { if q > 1.0 { d.stray(g, p, 1.0, w1); } } }
    row_of_temples(d, 0.72, w2);
}

/// A village: one lane that keeps to the height it began at, steep roofs along it, and a flight of gates up to whoever lives in the wood.
fn terraces(d: &mut Draft) {
    let (w1, w3) = (d.way(1), d.way(3));
    let village = d.kind() == Kind::Village;
    let m = d.m;
    d.call(true);
    d.square(m, 12.0, |x, z| x.hypot(z) < if village { 11.0 } else { 8.0 });
    let o = d.order_of(WELLHOUSE, 1.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 4, y, z: m.1 as i32 - 4, rot: 2, w: 9, d: 9 }, true);
    let land = d.soften((0..d.p.t.h2.len()).map(|i| d.p.t.h2.at(i) as f32 * 0.5).collect(), 7);
    let here = d.cell(m).map_or(0.0, |i| land[i]);
    let line = d.level(&land, m, here, 0.9);
    if line.len() > 9 { d.bend(&line.iter().copied().step_by(3).collect::<Vec<_>>(), w1); } else { let a = d.axis(); d.stray(out(m, a, d.rad * 0.9), out(m, a + PI, d.rad * 0.9), 7.0, w1); }
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 30.0), 1) { if q > 1.0 { d.stray(g, p, 3.0, w1); } } }
    if !village { return }
    // up the hill, where the trees are left alone
    let c = d.room(d.rad * 0.46, d.rad * 0.76, 46.0, 48.0, |p| d.high(p) * 0.5);
    if let Some(c) = c {
        let f = toward(c, m);
        let (fx, fz) = crate::world::block::DIR[f];
        d.seat(&[SHRINE], c, f, 1, 0);
        d.garden(c, 25.0, Garden::Stroll, |x, z| x.abs() < 21.0 && z.abs() < 21.0);
        d.nameless();
        d.lay((c.0 + fx as f32 * 23.0, c.1 + fz as f32 * 23.0), (c.0 + fx as f32 * 3.0, c.1 + fz as f32 * 3.0), w3);
        d.stray((c.0 + fx as f32 * 23.0, c.1 + fz as f32 * 23.0), m, 2.0, w3.of(sort::SACRED));
    }
    for (k, off) in [(0, 62.0f32), (1, -62.0), (2, 112.0), (3, -112.0)] {
        if off.abs() > d.rad * 0.8 { continue }
        d.call(false);
        let (a, h) = (d.axis() + FRAC_PI_2, here);
        let p = out(m, a, off);
        let _ = (k, h);
        let want = d.cell(p).map_or(here, |i| land[i]);
        let line = d.level(&land, p, want, 0.8);
        if line.len() > 7 { d.bend(&line.iter().copied().step_by(3).collect::<Vec<_>>(), w3); d.nameless(); d.stray(p, m, 2.0, w3); } else { let b = d.axis(); d.stray(out(p, b, d.rad * 0.5), out(p, b + PI, d.rad * 0.5), 4.0, w3); d.nameless(); d.stray(p, m, 2.0, w3); }
    }
}
