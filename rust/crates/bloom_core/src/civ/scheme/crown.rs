//! Crown. Somebody drew it with a ruler on a table, standing up, and the table was very large. A round place with an arch in the middle and
//! avenues from it to every gate; a boulevard where the walls once were, with four rows of trees; fronts of one height from corner to corner, and behind
//! them courts that nobody is shown. Where an avenue ends there is always something to look at. That was the point of it.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

pub struct Crown;

const BOULEVARD: Row = wall(&[(APARTMENTS, 5), (TOWNHOUSE, 1)], (14, 20), (13, 17), (5, 6), 34);
const RUE: Row = wall(&[(APARTMENTS, 3), (TENEMENT, 2), (TOWNHOUSE, 2), (LOFT, 1)], (11, 17), (11, 15), (4, 5), 16);
const MANSARD: Row = wall(&[(TOWNHOUSE, 3), (ROW_HOUSE, 3), (LOFT, 1)], (8, 11), (10, 13), (3, 4), 10);
const HOTELS: Row = free(&[(MANSION, 2), (VILLA, 3)], (16, 24), (17, 23), 6, 6, (0, 0));
const COURS: Row = wall(&[(TENEMENT, 4), (ROW_HOUSE, 2), (LODGING, 1), (SHACK, 1)], (8, 14), (10, 13), (3, 5), 12);
const FAUBOURG: Row = free(&[(TOWNHOUSE, 3), (COTTAGE, 2), (VILLA, 1)], (10, 13), (13, 17), 4, 3, (2, 2));

impl Scheme for Crown {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(5.0, 3.2, 46.0), way(3.4, 2.4, 36.0), way(2.5, 1.5, 24.0), way(1.4, 0.0, 8.0)] } else { [way(3.0, 2.0, 30.0), way(2.4, 1.0, 20.0), way(1.8, 0.6, 12.0), way(1.2, 0.0, 6.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { trees: [8.0, 10.0], lamps: [16.0, 20.0, 30.0, 0.0], things: 17.0, shade: true }
    }
    fn grain(&self, d: &Draft, q: Quarter, far: f32) -> Grain {
        let (w, h) = match q { Quarter::Heart | Quarter::Market => (48.0, 52.0), Quarter::Villas => (74.0, 70.0), Quarter::Slum => (34.0, 40.0), Quarter::Works | Quarter::Harbour => (66.0, 62.0), Quarter::Edge => (80.0, 76.0), Quarter::Night => (38.0, 42.0), _ => (52.0, 56.0) };
        let k = 0.95 + far * 0.15;
        Grain { w: w * k, d: h * k, way: d.way(if matches!(q, Quarter::Slum | Quarter::Night) { 4 } else { 3 }), bend: if q == Quarter::Slum { 1.4 } else { 0.0 }, shake: 0.05 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, tier: f32) -> Row {
        if !d.big() { return if s.square || s.rank == 1 { MANSARD.shops(20) } else { FAUBOURG } }
        let small = !d.capital();
        match q {
            Quarter::Villas => HOTELS,
            Quarter::Slum => COURS,
            Quarter::Edge => FAUBOURG,
            _ if small => if s.rank <= 2 { MANSARD.shops(26) } else if s.far > 0.7 { FAUBOURG } else { MANSARD },
            Quarter::Heart | Quarter::Market => if s.rank <= 2 || s.square { BOULEVARD } else { RUE.shops(26) },
            _ => if s.rank <= 2 { BOULEVARD.shops(22) } else if tier > 2.8 && s.far > 0.6 { HOTELS } else if s.far > 0.86 { MANSARD } else { RUE },
        }
    }
    /// The old line into town. No train has come in on it for a hundred years, and on Sundays everybody walks up there under the roses.
    fn lines(&self, d: &mut Draft) {
        if !d.capital() { return }
        let (m, s) = (d.m, (d.p.s.seed % 4) as f32);
        let mut v: Vec<Vec<P>> = vec![];
        for (from, to) in [(0.86, 0.34), (0.76, 0.34), (0.86, 0.60)] { for k in 0..4 { let t = ((k as f32 + s) * 2.0 + 1.0) * FRAC_PI_4; v.push(pieces(out(m, t, d.rad * from), out(m, t, d.rad * to), 14.0)); } }
        for k in 0..8 { let t = (k as f32 + 0.5) * FRAC_PI_4; v.push(pieces(out(m, t, d.rad * 0.82), out(m, t, d.rad * 0.36), 14.0)); }
        d.over_the_street(v, 1.7, 8.0, run::ARCHES);
    }
    fn bones(&self, d: &mut Draft) {
        match d.kind() { Kind::Capital => etoile(d), Kind::Town => place(d), _ => platanes(d) }
    }
}

fn etoile(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let rad = d.rad;
    let q = 24.0 * d.q();
    d.call(true);
    d.square(m, q + 1.0, |x, z| x.hypot(z) < q);
    let o = d.order_of(ARCH, 4.0, m);
    let (w, e) = crate::civ::plan::footprint(&o);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - w / 2, y, z: m.1 as i32 - e / 2, rot: 2, w, d: e }, true);
    // the great axis: to what the town is known for, with a garden before it as long as one can see
    d.great(m, (q, q));
    let mega = d.p.t.lots.get(1).map(|l| { let (w, q) = l.stand.span(); (l.stand.x as f32 + w as f32 / 2.0, l.stand.z as f32 + q as f32 / 2.0) });
    // eight of them, and every gate at the end of one or close to it
    let avenue = w1.of(sort::AVENUE);
    for k in 0..8 {
        let a = k as f32 * FRAC_PI_4;
        // (not through what it leads to)
        let from = if mega.is_some_and(|g| { let v = d.angle(g) - a; ((v + PI).rem_euclid(TAU) - PI).abs() < 0.3 && apart(g, m) < rad * 0.4 }) { mega.map_or(q, |g| apart(g, m) + 96.0) } else { q - 4.0 };
        d.call(true);
        d.lay(out(m, a, from), out(m, a, d.reach(a) * 0.96), if k % 2 == 0 { avenue } else { w2 });
    }
    for g in d.gates.clone() {
        d.nameless();
        let a = (d.angle(g) / FRAC_PI_4).round() * FRAC_PI_4;
        d.stray(g, out(m, a, rad * 0.76), 0.0, w1);
    }
    // boulevards, one inside the other, eight-sided: nobody has ever walked along a circle
    let rounds: &[f32] = if rad > 400.0 { &[0.29, 0.55, 0.81] } else { &[0.42, 0.78] };
    for (k, r) in rounds.iter().copied().enumerate() {
        d.call(true);
        let v: Vec<P> = (0..=8).map(|i| { let a = i as f32 * FRAC_PI_4; out(m, a, rad * r * if i % 2 == 0 { 1.0 } else { 1.16 }) }).collect();
        // (with corners, and upright between them where it can be)
        let mut line = vec![];
        for q in v.windows(2) { line.push(q[0]); line.push(mix(q[0], q[1], 0.5)); }
        line.push(v[8]);
        d.run(&line, if k == 1 { w1.of(sort::AVENUE) } else { w2.of(sort::AVENUE) });
    }
    // between every two avenues, from the first boulevard on, a lesser one
    for k in 0..8 { let a = (k as f32 + 0.5) * FRAC_PI_4; d.call(false); d.lay(out(m, a, rad * rounds[0]), out(m, a, d.reach(a) * 0.95), w2); }
    // round places where avenues cross the boulevards, each with a fountain
    for (k, r) in (0..8).map(|k| (k, rounds[(k / 4) as usize % rounds.len()])) {
        let c = out(m, k as f32 * FRAC_PI_2 + if k >= 4 { FRAC_PI_4 } else { 0.0 }, rad * r * if k >= 4 { 1.16 } else { 1.0 });
        let s = if k < 4 { 19.0 } else { 15.0 };
        if d.dry(c, s + 2.0) && d.cell(c).is_some_and(|i| !d.held[i]) { d.square(c, s + 1.0, |x, z| x.hypot(z) < s); basin(d, c, s * 0.26); }
    }
    // the park of whoever had it laid out, and the one that was a fortress
    let (px, pz) = (43.0 * (d.k() * 0.74).max(1.0), 34.0 * (d.k() * 0.74).max(1.0));
    if let Some(c) = d.room(rad * 0.36, rad * 0.74, px * 2.0 + 10.0, pz * 2.0 + 10.0, |p| if d.p.t.ward_at(p.0 as i32, p.1 as i32).is_some_and(|w| w.kind == Quarter::Villas) { 6.0 } else { 0.0 }) {
        d.garden(c, px + 2.0, Garden::Formal, |x, z| x.abs() < px && z.abs() < pz);
        d.call(true);
        let (x, z) = (px + w3.wide() + 0.5, pz + w3.wide() + 0.5);
        d.run(&[(c.0 - x, c.1 - z), (c.0 + x, c.1 - z), (c.0 + x, c.1 + z), (c.0 - x, c.1 + z), (c.0 - x, c.1 - z)], w3);
    }
    let r = 40.0 * (d.k() * 0.66).max(1.0);
    if let Some(c) = d.room(rad * 0.50, rad * 0.84, r * 2.1, r * 2.1, |_| 0.0) { star(d, c, r, w3); }
    quays(d, w2);
}

/// A fortress with five points that nobody has needed for a hundred years: water round it, and roses in it.
fn star(d: &mut Draft, c: P, r: f32, w: Way) {
    let edge = move |t: f32, r: f32| { let k = (t / TAU * 5.0).rem_euclid(1.0); r * (0.62 + 0.38 * (k - 0.5).abs() * 2.0) };
    let at = move |x: f32, z: f32, r: f32| x.hypot(z) < edge(z.atan2(x), r);
    let moat = d.over(c, r, |x, z| at(x, z, r) && !at(x, z, r - 6.5));
    if d.steep(c, r) > 7.0 { d.garden(c, r, Garden::Formal, move |x, z| at(x, z, r)); d.ring(c, |_| r + 4.0, w); return }
    d.garden(c, r - 6.0, Garden::Formal, move |x, z| at(x, z, r - 7.0));
    d.keep(&moat, POND);
    // two bridges over the water
    for s in [-1.0f32, 1.0] { let v = d.over(c, r + 4.0, |x, z| z.abs() < 1.6 && x * s > 0.0 && x.abs() > 8.0); for i in v { if d.p.t.tile.at(i) == POND { d.p.t.tile.set(i, PATH_T); } } }
    d.call(false);
    d.ring(c, |_| r + 4.0, w);
}
/// A basin of water in the middle of a square.
pub fn basin(d: &mut Draft, c: P, r: f32) {
    let c = (c.0.floor() + 0.5, c.1.floor() + 0.5);
    for i in d.over(c, r + 1.0, |x, z| x.hypot(z) < r) { if d.p.t.tile.at(i) == PLAZA_T { d.p.t.tile.set(i, POND); d.held[i] = true; d.rank[i] = 0; } }
    // (and what stands in it, if it is large enough for that)
    if r >= 4.0 && d.cell(c).is_some_and(|i| d.p.t.tile.at(i) == POND) { let y = d.high(c); d.p.t.runs.push(Run { a: [c.0, c.1], b: [c.0, c.1], half: r.min(6.5), y: [y, y], sort: run::FOUNT }); }
}
/// A street along both banks.
pub fn quays(d: &mut Draft, w: Way) {
    let Some((a, _)) = d.water() else { return };
    let field = d.distance(|i| d.p.t.wet.at(i));
    for (k, b) in d.banks(a).into_iter().enumerate() {
        let line = d.level(&field, b, 8.0, 0.94);
        if line.len() < 6 { continue }
        d.call(k == 0);
        d.bend(&line.iter().copied().step_by(3).collect::<Vec<_>>(), w);
    }
}

/// A town: a long place with arcades, the church at the end of it, and a ring of trees where the wall was.
fn place(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let (l, s) = (24.0 * d.q(), 15.0 * d.q());
    let (rx, rz) = if ux.abs() > 0.5 { (l, s) } else { (s, l) };
    d.call(true);
    d.square(m, l + 1.0, |x, z| x.abs() <= rx && z.abs() <= rz);
    basin(d, m, 4.6);
    d.great(m, (rx, rz));
    let church = (m.0 + ux * (l + 9.0), m.1 + uz * (l + 9.0));
    d.seat(&[CHAPEL], church, toward(church, m), 2, 3);
    for k in 0..4 {
        let t = a + k as f32 * FRAC_PI_2;
        d.call(true);
        let from = (m.0 + t.cos() * rx, m.1 + t.sin() * rz);
        d.lay(from, out(m, t, d.reach(t) * 0.95), if k % 2 == 0 { w1.of(sort::AVENUE) } else { w2 });
    }
    for g in d.gates.clone() { d.nameless(); let t = upright(d.angle(g)); d.stray(g, out(m, t, d.rad * 0.66), 0.0, w1); }
    d.call(true);
    let r = d.rad * 0.64;
    // eight-sided, with long straight sides
    let k = 0.42;
    let v = [(-1.0, -k), (-k, -1.0), (k, -1.0), (1.0, -k), (1.0, k), (k, 1.0), (-k, 1.0), (-1.0, k), (-1.0, -k)].map(|q: P| (m.0 + q.0 * r, m.1 + q.1 * r));
    d.run(&v, w2.of(sort::AVENUE));
    // and half-way to it from the square another, for shops
    d.call(true);
    d.run(&v.map(|q| mix(m, q, 0.5)), w3);
    let (gx, gz) = (40.0, 31.0);
    if let Some(c) = d.room(d.rad * 0.48, d.rad * 0.82, gx * 2.0 + 8.0, gz * 2.0 + 8.0, |p| d.high(p) * 0.1) {
        d.garden(c, gx + 2.0, Garden::Formal, |x, z| x.abs() < gx && z.abs() < gz);
        d.call(false);
        let (x, z) = (gx + 4.0, gz + 4.0);
        d.run(&[(c.0 - x, c.1 - z), (c.0 + x, c.1 - z), (c.0 + x, c.1 + z), (c.0 - x, c.1 + z), (c.0 - x, c.1 - z)], w3);
    }
    quays(d, w2);
}

/// A village: a straight road between planes, with a square to one side of it where old men throw balls.
fn platanes(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let village = d.kind() == Kind::Village;
    let m = d.m;
    let a = upright(d.axis());
    let (ux, uz) = (a.cos(), a.sin());
    let side: f32 = if d.p.s.seed % 2 == 0 { 1.0 } else { -1.0 };
    let (px, pz) = (-uz * side, ux * side);
    d.call(true);
    let q = if village { 18.0 } else { 11.0 };
    d.square(m, q, |x, z| x.abs() < q && z.abs() < q - 1.0);
    let o = d.order_of(WELLHOUSE, 1.0, m);
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - 4, y, z: m.1 as i32 - 4, rot: 2, w: 9, d: 9 }, true);
    let road = (m.0 - px * (q + 2.0), m.1 - pz * (q + 2.0));
    d.lay((road.0 - ux * d.rad * 0.9, road.1 - uz * d.rad * 0.9), (road.0 + ux * d.rad * 0.9, road.1 + uz * d.rad * 0.9), w1.of(sort::AVENUE));
    for g in d.gates.clone() { let t = upright(d.angle(g)); let _ = t; let e = if (g.0 - m.0) * ux + (g.1 - m.1) * uz > 0.0 { 0.72 } else { -0.72 }; d.stray(g, (road.0 + ux * d.rad * e, road.1 + uz * d.rad * e), 1.0, w1); }
    if !village { return }
    let church = (m.0 + px * (q + 3.0), m.1 + pz * (q + 3.0));
    if d.p.s.people >= 26 { d.seat(&[CHAPEL], church, toward(church, m), 2, 3); }
    d.call(false);
    for s in [-2.0f32, -1.0, 1.0, 2.0] { let c = (m.0 + ux * 46.0 * s, m.1 + uz * 46.0 * s); d.lay((c.0 - px * (q + 2.0), c.1 - pz * (q + 2.0)), (c.0 + px * d.rad * 0.62, c.1 + pz * d.rad * 0.62), w2); d.nameless(); d.lay((c.0 - px * (q + 2.0), c.1 - pz * (q + 2.0)), (c.0 - px * (q + 66.0), c.1 - pz * (q + 66.0)), w3); }
    // a lane behind the gardens on either side
    for (o, far) in [(q + 62.0, 0.7f32), (-(q + 66.0), 0.66)] { d.call(false); let c = (m.0 + px * o, m.1 + pz * o); d.stray((c.0 - ux * d.rad * far, c.1 - uz * d.rad * far), (c.0 + ux * d.rad * far, c.1 + uz * d.rad * far), 2.0, w3); }
    quays(d, w3);
}
