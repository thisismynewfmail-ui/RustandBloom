//! Holes, for whatever goes through a wall or through a floor, with a rim of riveted plate round every one of them; and what each of the ways hangs from or stands on.
//!
//! The walls are drawn as if there were no ways, and the ways are laid through whatever is there; so this comes after both, and nobody else has to think of it.

use super::course::Layout;
use super::numbers::*;
use super::Skin;
use crate::civ::canvas::*;
use crate::civ::own::kit::Work;
use crate::world::block::*;
use bloom_mill::flow::Kind;
use bloom_mill::lay::{girth, Girth};
use bloom_mill::line::Hold;
use glam::{IVec3, Vec3};
use rustc_hash::FxHashMap;

/// Every cell a way goes through, with all that is on it, and whether it stays under the middle of that cell and so under the floor.
pub(in crate::civ::own) fn through(l: &Layout, mut f: impl FnMut(IVec3, &super::course::Course, Vec3, Vec3)) {
    for w in l.ways.iter().filter(|w| w.drawn) {
        let g = girth(w.kind);
        let long = w.track.long();
        let n = (long / 0.3).ceil().max(1.0) as i32;
        for i in 0..=n {
            let (p, d) = w.track.at(long * i as f32 / n as f32);
            // (whoever hangs from a rail is as wide as their shoulders; the rail itself is not; and at either end a tray lies on the floor there is)
            let end = w.kind == Kind::Lift && (i as f32 * long / (n as f32)).min(long - i as f32 * long / n as f32) < 0.8;
            let (lo, hi) = (p - Vec3::new(g.side, if end { 0.1 } else { g.down }, g.side) + 0.06, p + Vec3::new(g.side, g.up, g.side) - 0.06);
            let (a, b) = (lo.floor().as_ivec3(), hi.floor().as_ivec3());
            for y in a.y..=b.y { for z in a.z..=b.z { for x in a.x..=b.x { f(IVec3::new(x, y, z), w, p, d); } } }
        }
    }
}
/// Is it something that is never cut: the rock round all of it, the wells of the stairs, the columns, the stack.
fn whole(h: &House, c: IVec3) -> bool {
    let s = h.sh;
    let column = |x: i32, z: i32| (x == s.0 || x == s.2) && (z == s.1 || z == s.3);
    c.y < 0 && (c.x < 1 || c.z < 1 || c.x > h.w - 2 || c.z > h.d - 2) || column(c.x, c.z)
        || h.stairs.iter().any(|(r, _)| c.x >= r.0 - 1 && c.x <= r.2 + 1 && c.z >= r.1 - 1 && c.z <= r.3 + 1 && c.x > 0)
}
const SIX: [IVec3; 6] = [IVec3::new(1, 0, 0), IVec3::new(-1, 0, 0), IVec3::new(0, 1, 0), IVec3::new(0, -1, 0), IVec3::new(0, 0, 1), IVec3::new(0, 0, -1)];

/// What may be left standing of a block when something goes through part of it: the half of it, or a sheet, that is in nobody's way. `floor`: people walk on it, so nothing is left but the upper half.
fn rest(q: &[f32; 6], floor: bool) -> Option<u16> {
    let free = |b: [f32; 6]| (0..3).any(|i| q[i] >= b[i + 3] - 0.01 || b[i] >= q[i + 3] - 0.01);
    let half = |s: usize| match s { N => [0.0, 0.0, 0.0, 1.0, 1.0, 0.5], E => [0.5, 0.0, 0.0, 1.0, 1.0, 1.0], S => [0.0, 0.0, 0.5, 1.0, 1.0, 1.0], _ => [0.0, 0.0, 0.0, 0.5, 1.0, 1.0] };
    if free([0.0, 0.5, 0.0, 1.0, 1.0, 1.0]) { return Some(shape::SLAB_TOP); }
    if floor { return None; }
    (0..4).find(|s| free(half(*s))).map(|s| shape::PANEL + s as u16)
}
/// Something of a machine that is as wide as a step both ways and yet goes through a deck does so aslant: a pipe, a shoulder. That has no hole of its own; one would only see how large the box is it came in.
pub(super) fn aslant(lo: Vec3, hi: Vec3) -> bool {
    let d = hi - lo;
    d.x > 1.6 && d.z > 1.6
}
/// Cut them. Where a way stays under the floor that people walk on, they get a grating to walk on.
pub(super) fn pierce(k: &mut Work, h: &House, q: &Skin, l: &Layout) {
    // (machines that stand lower than a deck or a girder and are higher than that go through it as well)
    let low = *h.decks.last().unwrap();
    holes(k, l, q.edge, &|m| ((m.floor as i32) < low).then_some(low), &|c| whole(h, c), &|y| h.decks.contains(&y) || h.hung.contains(&y));
}
/// The same for any house: what the rim round a hole is made of; up to which height a machine makes one for itself; what is never cut; and at which heights people walk.
pub(in crate::civ::own) fn holes(k: &mut Work, l: &Layout, edge: Id, high: &dyn Fn(&super::course::Machine) -> Option<i32>, whole: &dyn Fn(IVec3) -> bool, deck: &dyn Fn(i32) -> bool) {
    // (how high the top of what goes there comes in this cell; and how much of the cell it needs)
    let mut holes: FxHashMap<IVec3, (f32, [f32; 6])> = FxHashMap::default();
    through(l, |c, w, p, _| {
        if whole(c) { return; }
        let s = k.c.get(c.x, c.y, c.z);
        let there = s != AIR && s != KEEP && !passable(s);
        if !there && !holes.contains_key(&c) { return; }
        let g = girth(w.kind);
        let o = holes.entry(c).or_insert((0.0, [1.0, 1.0, 1.0, 0.0, 0.0, 0.0]));
        o.0 = o.0.max(p.y + g.up - c.y as f32);
        let (lo, hi) = (p - Vec3::new(g.side, g.down, g.side) - c.as_vec3(), p + Vec3::new(g.side, g.up, g.side) - c.as_vec3());
        for i in 0..3 { o.1[i] = o.1[i].min(lo[i].max(0.0)); o.1[i + 3] = o.1[i + 3].max(hi[i].min(1.0)); }
    });
    for m in &l.machines {
        let Some(make) = bloom_mill::station::by_id(m.make) else { continue };
        let Some(low) = high(m) else { continue };
        let r = make.bones(&m.spec);
        let f = r.solve(&r.still(), &[]);
        for b in &r.lumps {
            let t = m.at * f.bones[b.bone as usize];
            let v: Vec<Vec3> = (0..8).map(|i| t.transform_point3(Vec3::new(if i & 1 == 0 { b.lo.x } else { b.hi.x }, if i & 2 == 0 { b.lo.y } else { b.hi.y }, if i & 4 == 0 { b.lo.z } else { b.hi.z }))).collect();
            let (lo, hi) = v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            if aslant(lo, hi) { continue; }
            let (a, e) = ((lo - 0.06).floor().as_ivec3(), (hi + 0.06).floor().as_ivec3());
            for y in a.y.max(m.floor as i32 + 1)..=e.y.min(low - 1) { for z in a.z..=e.z { for x in a.x..=e.x {
                let c = IVec3::new(x, y, z);
                if whole(c) { continue; }
                let s = k.c.get(x, y, z);
                if (s == AIR || s == KEEP || passable(s)) && !holes.contains_key(&c) { continue; }
                let o = holes.entry(c).or_insert((0.0, [1.0, 1.0, 1.0, 0.0, 0.0, 0.0]));
                o.0 = 1.0;
                for i in 0..3 { o.1[i] = o.1[i].min((lo[i] - 0.06 - c[i] as f32).max(0.0)); o.1[i + 3] = o.1[i + 3].max((hi[i] + 0.06 - c[i] as f32).min(1.0)); }
            } } }
        }
    }
    // (what stands on it needs what is left)
    let loads: Vec<[f32; 6]> = k.c.props.iter().filter(|q| crate::world::props::DEFS[q.kind as usize].solid).map(crate::life::space::prop_box).collect();
    let left: Vec<(IVec3, State)> = holes.iter().filter_map(|(c, (_, need))| {
        let s = k.c.get(c.x, c.y, c.z);
        if meta(s) & 31 != shape::CUBE || fast()[id(s) as usize].kind != crate::world::block::Kind::Mat { return None; }
        let deck = deck(c.y);
        let under = loads.iter().any(|b| (b[1] - c.y as f32 - 1.0).abs() < 0.1 && b[0] < c.x as f32 + 1.0 && b[3] > c.x as f32 && b[2] < c.z as f32 + 1.0 && b[5] > c.z as f32);
        rest(need, deck && !under).map(|m| (*c, st(id(s), m)))
    }).collect();
    for c in holes.keys() { k.put(c.x, c.y, c.z, AIR); }
    for (c, s) in &left { k.put(c.x, c.y, c.z, *s); }
    let holes: FxHashMap<IVec3, f32> = holes.into_iter().map(|(c, v)| (c, v.0)).collect();
    for (c, top) in &holes {
        // ---- a rim round it
        for d in SIX {
            let e = *c + d;
            if holes.contains_key(&e) || whole(e) { continue; }
            let s = k.c.get(e.x, e.y, e.z);
            if s == KEEP || s == AIR || passable(s) || fast()[id(s) as usize].kind != crate::world::block::Kind::Mat || matches!(id(s), HAZARD | WARNED | EMBER | MAGMA) { continue; }
            // (thin ones stay thin; what is glazed stays glazed)
            if matches!(meta(s) & 31, shape::CUBE | shape::PANEL..=14 | shape::PLATE..=25) { k.put(e.x, e.y, e.z, st(edge, meta(s) & 31)); }
        }
        // ---- a grating over what goes along in the floor
        if deck(c.y) && *top < 0.92 && k.free(c.x, c.y, c.z) && k.free(c.x, c.y + 1, c.z) { k.put(c.x, c.y, c.z, st(GRATE, shape::CEIL)); }
    }
}
/// Everything that goes along the ways, by the cubic metre, as large as it is: for whoever puts up something thin beside it.
pub(in crate::civ::own) struct Sweep { at: FxHashMap<IVec3, Vec<[f32; 6]>> }
impl Sweep {
    pub(in crate::civ::own) fn of(l: &Layout) -> Sweep {
        let mut at: FxHashMap<IVec3, Vec<[f32; 6]>> = FxHashMap::default();
        for w in l.ways.iter().filter(|w| w.drawn) {
            let (g, long) = (girth(w.kind), w.track.long());
            let n = (long / 0.25).ceil().max(1.0) as i32;
            for i in 0..=n {
                let p = w.track.at(long * i as f32 / n as f32).0;
                // (as much of it as is really there: an arm that dangles gives way)
                let b = [p.x - g.side * 0.8, p.y - g.down * if w.kind == Kind::Line { 0.7 } else { 0.9 }, p.z - g.side * 0.8, p.x + g.side * 0.8, p.y + g.up * 0.8, p.z + g.side * 0.8];
                let (lo, hi) = (Vec3::new(b[0], b[1], b[2]).floor().as_ivec3(), Vec3::new(b[3], b[4], b[5]).floor().as_ivec3());
                for y in lo.y..=hi.y { for z in lo.z..=hi.z { for x in lo.x..=hi.x { at.entry(IVec3::new(x, y, z)).or_default().push(b); } } }
            }
        }
        Sweep { at }
    }
    /// Does nothing go by within so much of a place?
    pub(in crate::civ::own) fn free(&self, p: Vec3, r: f32) -> bool {
        let (lo, hi) = ((p - r).floor().as_ivec3(), (p + r).floor().as_ivec3());
        !(lo.y..=hi.y).any(|y| (lo.z..=hi.z).any(|z| (lo.x..=hi.x).any(|x| self.at.get(&IVec3::new(x, y, z)).into_iter().flatten().any(|v| p.clamp(Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5])).distance_squared(p) < r * r))))
    }
    /// Would a sheet on that side of the cell be in nobody's way?
    pub(in crate::civ::own) fn clear(&self, x: i32, y: i32, z: i32, side: usize) -> bool {
        let (a, b, c) = (x as f32, y as f32, z as f32);
        let q = match side { N => [a, b, c, a + 1.0, b + 1.0, c + 0.13], E => [a + 0.87, b, c, a + 1.0, b + 1.0, c + 1.0], S => [a, b, c + 0.87, a + 1.0, b + 1.0, c + 1.0], _ => [a, b, c, a + 0.13, b + 1.0, c + 1.0] };
        !self.at.get(&IVec3::new(x, y, z)).into_iter().flatten().any(|v| (0..3).all(|i| v[i] < q[i + 3] && q[i] < v[i + 3]))
    }
}

// ---------------------------------------------------------------- what holds them

/// How far apart they are held.
fn apart(k: Kind) -> f32 {
    match k { Kind::Rail => 3.4, Kind::Belt => 2.6, Kind::Chute => 2.8, Kind::Cups => 2.4, Kind::Lift => 3.4, Kind::Wire => 9.0, Kind::Line => 5.0, Kind::Plate => 6.0, Kind::Drop => 3.4, Kind::Pipe => 4.0 }
}
/// Everything that goes along the ways, by the cubic metre: so that nobody drives a rod through somebody's head.
struct Traffic { at: FxHashMap<IVec3, Vec<(u16, f32, Vec3, Girth)>> }
impl Traffic {
    fn of(l: &Layout) -> Traffic {
        let mut at: FxHashMap<IVec3, Vec<(u16, f32, Vec3, Girth)>> = FxHashMap::default();
        for (i, w) in l.ways.iter().enumerate() {
            let n = (w.track.long() / 0.5).ceil().max(1.0) as i32;
            for j in 0..=n { let s = w.track.long() * j as f32 / n as f32; let p = w.track.at(s).0; at.entry(p.floor().as_ivec3()).or_default().push((i as u16, s, p, girth(w.kind))); }
        }
        Traffic { at }
    }
    /// Does a rod from here to there meet anybody, but whoever is held by it?
    fn meets(&self, a: Vec3, b: Vec3, me: (u16, f32)) -> bool {
        let n = (a.distance(b) / 0.35).ceil().max(1.0) as i32;
        (0..=n).any(|i| {
            let p = a.lerp(b, i as f32 / n as f32);
            let c = p.floor().as_ivec3();
            (-1..=1).any(|x| (-1..=1).any(|z| (-1..=3).any(|y| self.at.get(&(c + IVec3::new(x, y, z))).into_iter().flatten().any(|(w, s, q, g)| {
                !(*w == me.0 && (s - me.1).abs() < 1.3) && (p.x - q.x).abs() < g.side + 0.04 && (p.z - q.z).abs() < g.side + 0.04 && p.y < q.y + g.up && p.y > q.y - g.down
            }))))
        })
    }
}
/// What every way hangs from, stands on or is bracketed to, in the order of [`Layout::ways`]: looked for in the house as it has been drawn. For whoever draws them (`bloom_mill::line::build_on`).
pub fn holds(l: &Layout, c: &Canvas) -> Vec<Vec<Hold>> {
    let there = |p: Vec3| { let v = p.floor().as_ivec3(); let s = c.get(v.x, v.y, v.z); s != AIR && s != KEEP && !passable(s) && !matches!(id(s), GRATE | BIO_GRATE | BARS | CHAIN | RAILING | RAILING_BLACK | NETTING) || s == KEEP && p.y < 0.0 };
    let traffic = Traffic::of(l);
    l.ways.iter().enumerate().map(|(i, w)| {
        let long = w.track.long();
        if long < 1.0 || !w.drawn { return vec![]; }
        let n = (long / apart(w.kind)).round().max(1.0) as i32;
        let g = girth(w.kind);
        (0..n).filter_map(|j| {
            // (if it is in somebody's way here, perhaps a little further on)
            [0.0f32, 0.7, -0.7, 1.3, -1.3].into_iter().find_map(|off| {
                let s = ((j as f32 + 0.5) * long / n as f32 + off).clamp(0.2, long - 0.2);
                let (p, d) = w.track.at(s);
                let r = Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X);
                let hangs = matches!(w.kind, Kind::Rail | Kind::Line | Kind::Wire);
                let from = if hangs { p + Vec3::Y * (g.up + 0.1) } else { p - Vec3::Y * 0.12 };
                // straight up or down, as far as whatever is there; then out to one side first, and up or down from there; then to a wall beside it
                let reach = |a: Vec3, d: Vec3, most: f32| { let m = (most / 0.25) as i32; (1..=m).map(|q| a + d * q as f32 * 0.25).find(|q| there(*q)).map(|q| if d.y.abs() > 0.5 { q.with_y(if d.y > 0.0 { q.y.floor() } else { q.y.floor() + 1.0 }) } else { q }) };
                let mut best: Option<(f32, Hold)> = None;
                let mut offer = |cost: f32, bend: Vec3, at: Vec3| {
                    if best.as_ref().is_some_and(|b| b.0 <= cost) || traffic.meets(from, bend, (i as u16, s)) || traffic.meets(bend, at, (i as u16, s)) { return; }
                    best = Some((cost, Hold { s, at, bend }));
                };
                let ways: &[Vec3] = if hangs { &[Vec3::Y] } else if w.kind == Kind::Belt || w.kind == Kind::Chute { &[Vec3::NEG_Y, Vec3::Y] } else { &[Vec3::Y, Vec3::NEG_Y] };
                let upright = d.y.abs() > 0.8;
                if !upright { for (o, u) in ways.iter().enumerate() { if let Some(at) = reach(from, *u, 6.5) { offer(from.distance(at) + o as f32 * 1.5, from, at); } } }
                for q in [r, -r, d.with_y(0.0).normalize_or(Vec3::Z), -d.with_y(0.0).normalize_or(Vec3::Z)].into_iter().take(if upright { 4 } else { 2 }) {
                    if let Some(at) = reach(p, q, 2.6) { offer(p.distance(at) * 1.3 + 0.8, at, at); }
                    if upright { continue; }
                    for out in [1.0f32, 1.4, 1.8, 2.2] { for u in ways { let e = from + q * out; if there(e) { continue; } if let Some(at) = reach(e, *u, 6.5) { offer(out * 1.4 + e.distance(at) + 1.5, e, at); } } }
                }
                best.map(|b| b.1)
            })
        }).collect()
    }).collect()
}
