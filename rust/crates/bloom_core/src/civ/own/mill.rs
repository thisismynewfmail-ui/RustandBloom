//! The scrap works: what stands in every town of the two modern peoples where androids are taken to when nobody wants them any more, or when somebody has died, or for money.
//!
//! Above the pavement there is a municipal office with a tiled hall, and a shop. Behind them, through a wall that is not talked about, a shaft goes down forty-seven metres, with galleries
//! round it, bays along the galleries, and a machine in every bay; and at the bottom of it is the fire that never goes out.
//!
//! * `mill/numbers.rs`: how large everything is and what stands where, in both houses;
//! * `mill/rails.rs`: the rail with the frames; `mill/course.rs`: every way through the building, and [`layout`], which everybody asks who wants to know where anything is;
//! * here: the building itself, from the bottom up; `mill/street.rs`: what one sees of it from outside, and the rooms people are let into; `mill/inside.rs`: what stands in it and is no machine;
//! * `mill/clad.rs`: what the town has put over the outside of it;
//! * `mill/cut.rs`: the holes for everything that goes through a wall or a floor, and what the ways hang from; `mill/lamps.rs`: every light there is, and why it is there; `mill/decay.rs`: what has
//!   become of all this since; `mill/growth.rs`: where something has grown through it.
//!
//! What to know before changing anything here. Whoever has a head in a rack is remembered by the number of the rack, which is how many pieces of furniture were set down before it: all that has a
//! place for a head comes first, and new ones go after the last of them. A bench (`ST_*`) is somebody's post, and who has which post comes of their order: the benches of the ground floor stay as many as
//! they are and in the order they are in, and there are none below ground. And no wall is drawn where a way goes: they are cut out at the end (`mill/cut.rs`), so that nobody has to think of it.

use crate::civ::own::kit::{v, Rect, Work};
use crate::civ::canvas::*;
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use bloom_mill::flow::Kind;
use glam::{IVec3, Vec3};

mod clad;
pub mod course;
pub mod cut;
pub mod decay;
pub mod growth;
pub mod inside;
pub mod lamps;
pub mod numbers;
pub mod rails;
pub mod street;
pub use course::{in_the_world, layout, Layout};
use numbers::*;

/// What a floor is lined with: tiles as high as a hose reaches, what is over them, and what one walks on in the bays.
#[derive(Clone, Copy)]
pub struct Lining { low: Id, high: Id, floor: Id }
/// What it is all made of.
pub struct Skin {
    /// the rim of every floor, and what holds it
    edge: Id,
    /// the gallery
    deck: Id,
    /// the solid rock of it
    dark: Id,
    rail: Id,
    lining: [Lining; 5],
    hall: Id,
    brick: Id,
    /// outside: the tiles of the municipal front, what is over them, what has run down; and the black plate over the street
    tile: Id,
    over: Id,
    run: Id,
    plate: Id,
    /// how much rust there is, and whose dice it was thrown with
    rust: f32,
    seed: u32,
}
const fn line(low: Id, high: Id, floor: Id) -> Lining {
    Lining { low, high, floor }
}
/// No two towns have it in the same colours; and where people are poor there is more rust.
fn skin(h: &House, o: &crate::civ::plan::Order) -> Skin {
    let seed = (crate::rng::hash(o.seed, &[0x3111]) & 0xFFFF) as u32;
    let one = |n: i64, v: &[Id]| v[(hash01(o.seed, &[0x3112, n]) * v.len() as f32) as usize % v.len()];
    let rust = [0.02f32, 0.0, -0.04, -0.08, -0.12][o.tier.min(4) as usize];
    if h.kuro {
        Skin {
            edge: IRON_WEEP, deck: LUGS, dark: BASALT, rail: RAILING_BLACK, hall: SLAG, brick: BURNT,
            lining: [line(JET, HIDE_BLACK, SLABS_BLACK), line(JET, HIDE_BLACK, SLABS_BLACK), line(JET, HIDE_BLACK, SLABS_BLACK), line(DRAWERS, HIDE_BLACK, SLABS_BLACK), line(IRON_WEEP, HIDE_BLACK, SLABS_BLACK)],
            tile: JET, over: one(1, &[HIDE_BLACK, HIDE_BLACK, JET]), run: IRON_WEEP, plate: one(3, &[HIDE_BLACK, HIDE_BLACK, IRON_WEEP]), rust, seed,
        }
    } else {
        Skin {
            edge: IRON_WEEP, deck: LUGS, dark: CONCRETE_DARK, rail: RAILING, hall: SLAG, brick: BURNT,
            lining: [line(TEETH, UMBER, SLABS), line(TEETH, UMBER, SLABS), line(BILE, UMBER, SLABS), line(DRAWERS, UMBER, SLABS_DEEP), line(IRON_WEEP, UMBER, SLABS_DEEP)],
            tile: one(1, &[TEETH, TEETH, BILE]), over: BURNT, run: BURNT_RUN, plate: IRON_WEEP, rust, seed,
        }
    }
}
fn grow(q: Rect, n: i32) -> Rect {
    (q.0 - n, q.1 - n, q.2 + n, q.3 + n)
}
fn within(q: Rect, x: i32, z: i32) -> bool {
    x >= q.0 && x <= q.2 && z >= q.1 && z <= q.3
}
/// The whole of it inside its outer walls.
fn inside(h: &House) -> Rect {
    (1, 1, h.w - 2, h.d - 2)
}

// ---------------------------------------------------------------- walls that are thinner than a block

/// An upright wall from one corner to the other, in metres to the half: whatever of a block it fills, the whole of it, a half, or a sheet.
fn screen(k: &mut Work, (x0, z0, x1, z1): (f32, f32, f32, f32), y0: i32, y1: i32, m: Id) {
    for z in z0.floor() as i32..z1.ceil() as i32 {
        for x in x0.floor() as i32..x1.ceil() as i32 {
            let (a, b) = ((x0 - x as f32).max(0.0), (x1 - x as f32).min(1.0));
            let (c, d) = ((z0 - z as f32).max(0.0), (z1 - z as f32).min(1.0));
            let (wide, deep) = (b - a, d - c);
            if wide <= 0.01 || deep <= 0.01 { continue; }
            let side = if wide < deep { if a < 1.0 - b { W } else { E } } else if c < 1.0 - d { N } else { S };
            let thin = wide.min(deep);
            let s = if thin > 0.8 { m } else { st(m, if thin > 0.3 { shape::PANEL } else { shape::PLATE } + side as u16) };
            for y in y0..=y1 { k.put(x, y, z, s); }
        }
    }
}
/// The walls between the bays of one floor, those of the stairs, and what shuts off the space behind the machines. In metres; the last is what it is: a wall, or a grating through which one sees that something moves behind it.
const PARTS: [&[(f32, f32, f32, f32, u8)]; 2] = [
    &[
        // the north side: behind the bays runs a passage for whatever rides by itself
        (8.0, 3.0, 9.0, 9.0, 0), (16.0, 3.0, 17.0, 9.0, 0), (24.0, 3.0, 25.0, 9.0, 0), (9.0, 2.5, 16.0, 3.0, 0), (17.0, 2.5, 24.0, 3.0, 0),
        // the east
        (26.0, 11.0, 32.0, 12.0, 0), (26.0, 19.0, 32.0, 19.5, 0), (26.0, 26.5, 29.0, 27.0, 0),
        // the south
        (25.5, 30.0, 26.0, 36.0, 0), (17.0, 30.0, 18.5, 36.0, 0), (9.0, 30.0, 10.0, 36.0, 0),
        // the west: a space a metre wide behind the bays, with bars before it
        (1.0, 28.0, 8.0, 29.0, 0), (2.0, 20.5, 8.0, 21.0, 0), (2.0, 13.0, 8.0, 13.5, 0), (2.0, 13.5, 2.2, 28.0, 1), (7.8, 11.0, 8.0, 13.0, 1),
    ],
    &[
        (9.0, 2.0, 9.5, 8.0, 0), (16.5, 2.0, 17.0, 8.0, 0), (9.5, 1.8, 16.5, 2.0, 1),
        (20.0, 7.0, 26.0, 7.5, 0), (20.0, 15.0, 26.0, 15.2, 0),
        (13.0, 26.0, 13.5, 32.0, 0), (20.5, 26.0, 21.0, 32.0, 0),
        (1.0, 25.5, 7.0, 26.0, 0), (1.0, 18.0, 7.0, 18.2, 0),
    ],
];
fn screens(k: &mut Work, h: &House, q: &Skin, f: i32, l: Lining) {
    let _ = q;
    for (x0, z0, x1, z1, sort) in PARTS[h.number() as usize] {
        // (the wall of heads is as long as two bays)
        if f == -21 && *sort == 0 && within(if h.kuro { (1, 11, 7, 25) } else { (2, 13, 7, 27) }, ((x0 + x1) * 0.5) as i32, ((z0 + z1) * 0.5) as i32) && (z1 - z0) < 1.0 && *z0 > if h.kuro { 12.0 } else { 14.0 } && *z0 < if h.kuro { 25.0 } else { 27.0 } { continue; }
        if f == -21 && *sort == 1 && *x1 - *x0 < 0.5 && *z1 - *z0 > 9.0 { continue; }
        // (and where two share a bay, one of them reaches into the corner by the stair)
        if f == -21 && h.kuro && *x0 == 20.5 { continue; }
        let r = (*x0, *z0, *x1, *z1);
        if *sort == 1 {
            screen(k, r, f + 1, f + 1, IRON_WEEP);
            screen(k, r, f + 2, f + 5, NETTING);
            screen(k, r, f + 6, f + 6, IRON_WEEP);
        } else {
            screen(k, r, f + 1, f + 3, l.low);
            screen(k, r, f + 4, f + 6, l.high);
        }
    }
}

// ---------------------------------------------------------------- from the bottom up

/// All of it is cut out of one block, so that no cave comes in.
fn rock(k: &mut Work, h: &House, q: &Skin) {
    k.fill((0, h.hall - 5, 0), (h.w - 1, 0, h.d - 1), q.dark);
}
/// A floor: the air over it, what one walks on, the lining of the outer walls. The shaft comes afterwards.
fn deck(k: &mut Work, h: &House, q: &Skin, i: usize) {
    let (f, l) = (h.decks[i], q.lining[i]);
    let all = inside(h);
    k.hollow(all, f + 1, f + 6);
    let (sh, [a0, b0, a1, b1]) = (h.sh, h.loop_);
    let ring = (a0 as i32 - 2, b0 as i32 - 2, a1 as i32 + 1, b1 as i32 + 1);
    k.floor(all, f, |x, z| if within(grow(sh, 1), x, z) { q.edge } else if within(ring, x, z) { q.deck } else { l.floor });
    for (x, z, ox, oz) in (all.1..=all.3).flat_map(|z| [(all.0, z, -1, 0), (all.2, z, 1, 0)]).chain((all.0..=all.2).flat_map(|x| [(x, all.1, 0, -1), (x, all.3, 0, 1)])) {
        for y in f + 1..=f + 6 { k.put(x + ox, y, z + oz, if y <= f + 3 { l.low } else { l.high }); }
    }
    screens(k, h, q, f, l);
    // ---- a line along the front of every bay that one is not to stand on, and ribs under its ceiling
    for b in h.bays {
        let ((x, z), (dx, dz)) = (b.mid, DIR[b.dir]);
        let c = |along: f32, out: f32| ((x + dx as f32 * out - dz as f32 * along).floor() as i32, (z + dz as f32 * out + dx as f32 * along).floor() as i32);
        for a in -3..=3 { let (px, pz) = c(a as f32, 2.6); if full_opaque(k.c.get(px, f, pz)) { k.put(px, f, pz, WARNED); } }
    }
}
/// The hole through all of it, four columns in its corners, and the ribs that hold the floors to them.
fn shaft(k: &mut Work, h: &House, q: &Skin) {
    let s = h.sh;
    k.hollow(s, h.hall + 1, h.lid - 1);
    for (i, (x, z)) in [(s.0, s.1), (s.2, s.1), (s.2, s.3), (s.0, s.3)].into_iter().enumerate() {
        // (it is only the core of it: what one sees has grown round that. Where the frames go by close to it, it is only as thick as they leave it)
        for y in h.hall + 1..h.lid {
            // (an iron shoe in every floor)
            let band = h.decks.contains(&y);
            let bone = decay::column(h, y);
            k.put(x, y, z, if band { q.edge } else { st(bone, if i == 3 { shape::POST } else { shape::WALL }) });
        }
    }
}
/// A stair in a well of its own: flights between the heights it is given, from the bottom up, one lane up and the other back, and a rail between them.
fn well(k: &mut Work, lanes: Rect, from: usize, ys: &[i32], m: Id) {
    let (mut dir, mut x) = if from == N { (S, lanes.2) } else { (N, lanes.0) };
    let mut z = if from == N { lanes.1 } else { lanes.3 };
    for w in ys.windows(2) {
        let run = w[1] - w[0];
        k.switchback((x, z), dir, run, w[0], w[1], m, AIR);
        let (dz, side) = (DIR[dir].1, (dir + 1) % 4);
        for i in 0..run { k.put(x, w[0] + 2 + i, z + dz * (1 + i), st(BARS, shape::PLATE + side as u16)); }
        z += dz * (run + 1);
        x = if x == lanes.0 { lanes.2 } else { lanes.0 };
        dir = (dir + 2) % 4;
    }
}
/// At which end of its well a stair arrives at each height.
pub fn ends(lanes: Rect, from: usize, ys: &[i32]) -> Vec<(i32, i32)> {
    let mut z = if from == N { lanes.1 } else { lanes.3 };
    let mut s = if from == N { 1 } else { -1 };
    let mut v = vec![(ys[0], z)];
    for w in ys.windows(2) {
        z += s * (w[1] - w[0] + 1);
        s = -s;
        v.push((w[1], z));
    }
    v
}
/// The doors of a stair: at each height the two squares of the well's wall that are left open. (Four high: whoever is three metres tall goes through.)
pub fn landings(h: &House, i: usize) -> Vec<(i32, i32, [i32; 2])> {
    let (lanes, from) = h.stairs[i];
    let x = if from == N { lanes.2 + 1 } else { lanes.0 - 1 };
    let doors = h.heights();
    ends(lanes, from, &h.rests()).into_iter().filter(|q| doors.contains(&q.0)).map(|(y, z)| (y, x, [z, if (z == lanes.1) == (from == N) || z == lanes.1 { z + 1 } else { z - 1 }])).map(|(y, x, [z, _])| (y, x, [z, if z == lanes.1 { z + 1 } else { z - 1 }])).collect()
}
/// Where the street is open over a stair: so far under the last flight as somebody's head needs who is three metres tall.
pub fn hatch(h: &House, i: usize) -> Vec<(i32, i32)> {
    let (lanes, from) = h.stairs[i];
    let v = h.rests();
    let n = v.len() - 1;
    // (the lane of the last flight, which way it goes, and where it sets out)
    let x = if (from == N) == ((n - 1) % 2 == 0) { lanes.2 } else { lanes.0 };
    let (z0, z1) = { let e = ends(lanes, from, &v); (e[n - 1].1, e[n].1) };
    let s = (z1 - z0).signum();
    let rise = v[n] - v[n - 1];
    (0..rise).filter(|i| v[n - 1] + 2 + i > -4).map(|i| (x, z0 + s * (1 + i))).collect()
}
fn stairs(k: &mut Work, h: &House, q: &Skin) {
    let ys = h.rests();
    for (i, (lanes, from)) in h.stairs.into_iter().enumerate() {
        let wx = if from == N { lanes.2 + 1 } else { lanes.0 - 1 };
        let (y0, y1) = (h.hall + 1, *h.decks.last().unwrap());
        // walls of its own, all the way
        k.fill((lanes.0.min(wx), y0, (lanes.1 - 1).max(1)), (lanes.2.max(wx), y1, (lanes.3 + 1).min(h.d - 2)), q.brick);
        for f in &h.decks[1..] {
            let l = q.lining[h.decks.iter().position(|d| d == f).unwrap()];
            for z in (lanes.1 - 1).max(1)..=(lanes.3 + 1).min(h.d - 2) { for y in f + 1..=f + 6 { k.put(wx, y, z, if y <= f + 3 { l.low } else { l.high }); } }
            let z = if from == N { lanes.3 + 1 } else { lanes.1 - 1 };
            for x in lanes.0..=lanes.2 { for y in f + 1..=f + 6 { k.put(x, y, z, if y <= f + 3 { l.low } else { l.high }); } }
        }
        // (what stands over it in the street stays there, and so does the street)
        let open = hatch(h, i);
        let was: Vec<((i32, i32, i32), State)> = (0..=4).flat_map(|y| (lanes.1..=lanes.3).flat_map(move |z| (lanes.0..=lanes.2).map(move |x| (x, y, z)))).map(|c| (c, k.c.get(c.0, c.1, c.2))).collect();
        well(k, lanes, from, &ys, STEEL_DARK);
        for ((x, y, z), s) in was { if y > 0 || !open.contains(&(x, z)) { k.put(x, y, z, if y == 0 && passable(s) { q.edge } else { s }); } }
        for (y, x, zs) in landings(h, i) {
            for z in zs {
                k.fill((x, y + 1, z), (x, y + if y == 0 { 2 } else { 4 }, z), AIR);
                k.put(x, y, z, q.edge);
            }
        }
    }
}
/// The two wells that go through every floor: for goods, right down; for heads, behind the north bays.
fn wells(k: &mut Work, h: &House) {
    k.hollow(h.hoist, h.hall + 1, 0);
    // (it ends under the pavement before the Intake, and under the floor of the hall: whatever goes through that cuts a hole for itself)
    k.hollow(h.riser, h.breaking() + 1, -1);
}
/// Every cell of the stack on the floors, and how far in from its skin that is.
fn round_the_stack(h: &House, mut f: impl FnMut(i32, i32, i32, f32)) {
    let (cx, cz, r) = h.fire;
    for y in *h.decks.last().unwrap()..=0 {
        for z in (cz - r - 1.0) as i32..=(cz + r + 1.0) as i32 { for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
            if d <= r && x >= 1 && z <= h.d - 2 { f(x, y, z, r - d); }
        } }
    }
}
/// The hoops that hold it together.
fn hooped(h: &House, y: i32) -> bool {
    (y - h.decks.last().unwrap()).rem_euclid(7) == 5
}
/// The well of the cage ([`House::cage`]): open from top to bottom but for a grating at every floor where it stops, so that nobody who only looks for it falls after it; wire round it, and none where one gets
/// in. (The cage goes through the gratings: they are hinged. It is a thing by itself: `bloom_godot/src/works_cage.rs`.)
fn cage(k: &mut Work, h: &House) {
    let Some(((x0, z0, x1, z1), out, stops)) = h.cage() else { return };
    let (low, high) = (stops[stops.len() - 1], stops[0]);
    for y in low..=high + 5 { for z in z0..=z1 { for x in x0..=x1 {
        if y == low { continue; }
        if stops.contains(&y) { k.put(x, y, z, st(GRATE, shape::CEIL)); continue; }
        // (one gets in where it is three metres high)
        let door = stops.iter().any(|f| (1..=3).contains(&(y - f)));
        let sides: Vec<usize> = (0..4).filter(|d| match *d { N => z == z0, S => z == z1, E => x == x1, _ => x == x0 }).filter(|d| !(door && *d == out)).collect();
        let sheet = match sides[..] { [] => { k.put(x, y, z, AIR); continue } [d] => shape::PLATE + d as u16, [a, b] => shape::PLATE_L + if (a, b) == (0, 3) { 3 } else { a as u16 }, _ => unreachable!() };
        k.put(x, y, z, st(NETTING, sheet));
    } } }
    // (over the door of it one sees from far off where it is)
    for f in stops { for (x, z) in (z0..=z1).flat_map(|z| (x0..=x1).map(move |x| (x, z))).filter(|(x, z)| match out { N => *z == z0, S => *z == z1, E => *x == x1, _ => *x == x0 }) { let (a, b) = (x + DIR[out].0, z + DIR[out].1); k.soft(a, f + 4, b, st(WARNED, shape::PLATE + (out as u16 + 2) % 4)); } }
}
/// The stack of the furnace through every floor: brick in iron, warm to the hand.
fn stack(k: &mut Work, h: &House, q: &Skin) {
    round_the_stack(h, |x, y, z, deep| {
        let n = hash01(17, &[x as i64, y as i64, z as i64]);
        k.put(x, y, z, if deep > 1.0 { q.brick } else if hooped(h, y) { q.edge } else if n < 0.3 { BURNT_RUN } else { q.brick });
    });
}
/// Where it has cracked, on one floor.
fn cracks(h: &House, floor: i32) -> Vec<(i32, i32, i32)> {
    let mut v = vec![];
    round_the_stack(h, |x, y, z, deep| if (floor..floor + 7).contains(&y) && deep <= 1.0 && !hooped(h, y) && hash01(17, &[x as i64, y as i64, z as i64]) < 0.05 { v.push((x, y, z)); });
    v
}

// ---------------------------------------------------------------- the foundry

/// The hall under everything: eighteen metres of soot.
fn foundry(k: &mut Work, h: &House, q: &Skin) {
    let low = *h.decks.last().unwrap();
    let all = inside(h);
    k.hollow(all, h.hall + 1, low - 1);
    k.floor(all, h.hall, |x, z| { let n = hash01(9, &[x as i64 / 2, z as i64 / 2]); if n < 0.16 { q.deck } else if n < 0.24 { ASH } else { q.hall } });
    let iron = |y: i32| h.hung.contains(&y);
    for y in h.hall + 1..low {
        for (x, z) in (0..h.w).flat_map(|x| [(x, 0), (x, h.d - 1)]).chain((0..h.d).flat_map(|z| [(0, z), (h.w - 1, z)])) {
            let along = if z == 0 || z == h.d - 1 { x } else { z };
            // piers every five metres that go up into the slab, soot between them, a course of iron at the height of the decks
            let m = if iron(y) { q.edge } else if along % 5 == 1 { if along % 10 == 1 { decay::column(h, y) } else { q.edge } } else { q.brick };
            k.put(x, y, z, m);
        }
    }
    // the mason's trench: his wall is higher than the deck over it allows
    let t: Rect = if h.kuro { (8, 1, 19, 8) } else { (12, 1, 24, 8) };
    k.hollow(t, h.hall, h.hall);
    k.floor(t, h.hall - 1, |x, z| if hash01(9, &[x as i64, z as i64]) < 0.2 { ASH } else { q.deck });
    for x in t.0..=t.2 { k.put(x, h.hall, t.3 + 1, WARNED); }
    // (and a step at the end of it, two wide, so that whoever goes down to him comes up again without having to climb)
    for x in if h.kuro { [t.0, t.0 + 1] } else { [t.2 - 1, t.2] } { k.put(x, h.hall, t.3, st(STEEL_DARK, shape::STAIR + S as u16)); }
    // girders under the slab
    for z in (3..h.d - 2).step_by(6) { for x in 1..h.w - 1 { k.put(x, low - 1, z, st(q.edge, 0)); } }
    for x in [h.sh.0 - 1, h.sh.2 + 1] { for z in 1..h.d - 1 { k.put(x, low - 1, z, st(q.edge, 0)); } }
}
/// What hangs in it, deck by deck: rectangles of riveted plate, open in the middle.
fn platforms(h: &House, y: i32) -> &'static [Rect] {
    match (h.kuro, y) {
        (false, _) => &[(1, 11, 10, 26), (4, 1, 24, 12), (25, 1, 27, 12), (28, 7, 31, 12), (22, 11, 31, 19), (26, 27, 28, 30)],
        (true, -35) => &[(1, 11, 7, 17), (4, 1, 7, 10), (21, 23, 22, 27)],
        (true, _) => &[(1, 11, 8, 23), (4, 1, 21, 11), (18, 7, 25, 22), (22, 6, 25, 6), (21, 22, 22, 31)],
    }
}
fn hung(k: &mut Work, h: &House, q: &Skin, l: &Layout) {
    for y in h.hung {
        let v = platforms(h, *y);
        let on = |x: i32, z: i32| v.iter().any(|r| within(*r, x, z)) && !within(h.hoist, x, z) && !within(h.riser, x, z);
        for r in v { for z in r.1..=r.3 { for x in r.0..=r.2 {
            if !on(x, z) { continue; }
            let rim = DIR.iter().any(|(a, b)| !on(x + a, z + b));
            k.soft(x, *y, z, if rim { q.edge } else if (x + z * 2) % 7 == 0 { GRATE } else { q.deck });
        } } }
        // (what has fallen behind the machines there nobody has fetched out again: whoever falls on it gets up on to that, and out)
        let full = course::busy(h.number());
        for (r, f) in if h.kuro { [((14, 6, 14, 6), -41)] } else { [((1, 20, 4, 22), -40)] } { if f == *y { for z in r.1..=r.3 { for x in r.0..=r.2 { if !full.contains(&IVec3::new(x, y + 1, z)) { k.soft(x, y + 1, z, SLAG); } } } } }
        // it hangs from the slab by rods as thick as an arm, where no frame goes by, and stands on nothing
        let rails: Vec<_> = l.ways.iter().filter(|w| w.kind == Kind::Rail && w.floor <= -28).collect();
        let near = |x: i32, y: i32, z: i32| { let p = Vec3::new(x as f32 + 0.5, y as f32 + 6.0, z as f32 + 0.5); rails.iter().any(|w| w.track.points().iter().any(|q| (q.x - p.x).hypot(q.z - p.z) < 1.2)) };
        for r in v { for (x, z) in [(r.0, r.1), (r.2, r.1), (r.0, r.3), (r.2, r.3)] {
            if !on(x, z) || DIR.iter().all(|(a, b)| on(x + a, z + b)) || x <= 1 || z <= 1 || x >= h.w - 2 || z >= h.d - 2 || near(x, *y, z) { continue; }
            let up = *h.decks.last().unwrap();
            for p in y + 1..up { k.soft(x, p, z, st(STEEL_DARK, shape::POST)); }
        } }
    }
}
/// The fire under the shaft: a pit with embers in it, a dome of ribs and netting over it. What falls from above lies on that until somebody comes with a rake.
fn pit(k: &mut Work, h: &House, q: &Skin) {
    let r: Rect = h.pit();
    let f = h.hall;
    k.fill((r.0 - 1, f - 3, r.1 - 1), (r.2 + 1, f, r.3 + 1), q.edge);
    k.hollow(r, f - 2, f);
    // (no rim where the claw and the ladle stand at the edge with their feet in it)
    let full = course::busy(h.number());
    for x in r.0 - 1..=r.2 + 1 { for z in r.1 - 1..=r.3 + 1 { if !within(r, x, z) && !full.contains(&IVec3::new(x, f + 1, z)) { k.put(x, f + 1, z, st(WARNED, shape::SLAB)); } } }
    let (cx, cz) = ((r.0 + r.2 + 1) as f32 * 0.5, (r.1 + r.3 + 1) as f32 * 0.5);
    let (wx, wz) = ((r.2 - r.0 + 2) as f32 * 0.5, (r.3 - r.1 + 2) as f32 * 0.5);
    // chain-link over a frame of iron: a dome no higher than somebody reaches with a rake
    let up = |x: f32, z: f32| { let t = ((x - cx) / wx).abs().max(((z - cz) / wz).abs()); 1.0 + 2.4 * (1.0 - t * t).max(0.0).sqrt() };
    for x in r.0 - 1..=r.2 + 1 { for z in r.1 - 1..=r.3 + 1 {
        let y = f as f32 + 1.0 + up(x as f32 + 0.5, z as f32 + 0.5);
        let bar = (x - r.0 + 1) % 3 == 0 || (z - r.1 + 1) % 3 == 0;
        k.soft(x, y.floor() as i32, z, st(if bar { IRON_WEEP } else { NETTING }, if y.fract() > 0.5 { shape::CEIL } else { shape::CARPET }));
        // (and where it is steep the netting goes down as well: nobody crawls in under it)
        for d in 0..4 {
            let to = f as f32 + 1.0 + up(x as f32 + 0.5 + DIR[d].0 as f32, z as f32 + 0.5 + DIR[d].1 as f32);
            let edge = !within(grow(r, 1), x + DIR[d].0, z + DIR[d].1);
            for a in (if edge { f + 1 } else { to.floor() as i32 })..y.floor() as i32 { k.soft(x, a, z, st(NETTING, shape::PLATE + d as u16)); }
        }
    } }
    let _ = v;
}
/// A small hole in a floor has a grating round whatever goes down through it: nobody puts a foot into it, and nobody has to go round it. (Rails are for the shaft, the wells, and where a deck ends.)
fn grids(k: &mut Work, h: &House) {
    // (at the height of the street a hole ends at the cage round the well of the hoist, and at the wall behind which the hall over the shaft begins: there are rails)
    let hall = |x: i32, z: i32| z >= h.hut.1 && x >= h.hut.0 && !within(h.store, x, z);
    let open = |k: &Work, x: i32, y: i32, z: i32| k.c.get(x, y, z) == AIR && !(y == 0 && (within(h.hoist, x, z) || hall(x, z)));
    for f in h.decks.iter().chain(h.hung) {
        let mut seen: rustc_hash::FxHashSet<(i32, i32)> = Default::default();
        for z in 1..h.d - 1 { for x in 1..h.w - 1 {
            if seen.contains(&(x, z)) || !open(k, x, *f, z) { continue; }
            let mut v = vec![(x, z)];
            seen.insert((x, z));
            let mut i = 0;
            while i < v.len() { for (a, b) in DIR { let c = (v[i].0 + a, v[i].1 + b); if !seen.contains(&c) && open(k, c.0, *f, c.1) { seen.insert(c); v.push(c); } } i += 1; }
            // (the shaft is no small hole, nor is a well or a stair, nor where a deck ends; and the hole in the yard is there for whatever is thrown into it)
            if *f == 0 && v.iter().any(|c| within(street::gullet(h), c.0, c.1)) { continue; }
            if v.len() > 40 || v.iter().any(|c| within(h.sh, c.0, c.1) || within(h.hoist, c.0, c.1) || within(h.riser, c.0, c.1) || h.stairs.iter().any(|(r, _)| within(grow(*r, 1), c.0, c.1))) { continue; }
            for (a, b) in v { k.put(a, *f, b, st(GRATE, shape::CEIL)); }
        } }
    }
}

/// Rails wherever a floor ends over a drop, on every height there is, thin, on the edge of the floor itself: on this side of the line if there is room for it, on the other if there is not. Whatever
/// goes by has the way: where a belt goes over the edge at the height of a knee there is no rail; it says where that is.
fn rails(k: &mut Work, h: &House, q: &Skin, l: &Layout) -> Vec<(i32, i32, i32, usize)> {
    let t = cut::Sweep::of(l);
    let thin = |k: &Work, x: i32, y: i32, z: i32| { let s = k.c.get(x, y, z); s == KEEP && y > 0 || s != KEEP && passable(s) };
    let mut left = vec![];
    // (the office and its landing as well)
    for f in h.decks.iter().chain(h.hung).chain([&6]) {
        let mut put: Vec<((i32, i32, i32), u8)> = vec![];
        for z in 0..h.d { for x in 0..h.w {
            let g = k.c.get(x, *f, z);
            if g == KEEP || !stand_height(g).is_some_and(|v| v >= 0.94) || passable(g) && meta(g) & 31 != shape::CEIL || !thin(k, x, f + 1, z) || !thin(k, x, f + 2, z) { continue; }
            for d in 0..4 {
                let (a, b) = (x + DIR[d].0, z + DIR[d].1);
                if a < 0 || b < 0 || a >= h.w || b >= h.d || !(-1..=1).all(|y| thin(k, a, f + y, b)) || stand_height(k.c.get(a, *f, b)).is_some_and(|v| v >= 0.94) { continue; }
                // is it closed already?
                let shut = |s: State, d: usize| s != KEEP && matches!(meta(s) & 31, m if m == shape::PLATE + d as u16 || m >= shape::PLATE_L && m <= 31 && { let c = (m - shape::PLATE_L) as usize; c == d || (c + 1) % 4 == d });
                if shut(k.c.get(x, f + 1, z), d) || shut(k.c.get(a, f + 1, b), (d + 2) % 4) { continue; }
                // (in one cell there is room for one sheet, or for two that meet in a corner; if there hangs one already, it is made longer)
                let there = |k: &Work, c: (i32, i32, i32)| { let s = k.c.get(c.0, c.1, c.2); match meta(s) & 31 { _ if k.free(c.0, c.1, c.2) => Some(0u8), m @ 22..=25 if s != KEEP => Some(1 << (m - 22)), _ => None } };
                let one = |m: u8| m.count_ones() == 1 || m.count_ones() == 2 && m != 0b0101 && m != 0b1010;
                let mut hang = |c: (i32, i32, i32), d: usize| {
                    let i = put.iter().position(|p| p.0 == c);
                    let Some(m) = i.map(|i| put[i].1).or_else(|| there(k, c)) else { return false };
                    if !one(m | 1 << d) || !t.clear(c.0, c.1, c.2, d) { return false; }
                    match i { Some(i) => put[i].1 = m | 1 << d, None => put.push((c, m | 1 << d)) }
                    true
                };
                if !hang((x, f + 1, z), d) && !hang((a, f + 1, b), (d + 2) % 4) { left.push((x, f + 1, z, d)); }
            }
        } }
        for ((x, y, z), m) in put {
            let shape = match m { 0b0001 => 22, 0b0010 => 23, 0b0100 => 24, 0b1000 => 25, 0b0011 => 28, 0b0110 => 29, 0b1100 => 30, _ => 31 };
            k.put(x, y, z, st(if k.free(x, y, z) { q.rail } else { id(k.c.get(x, y, z)) }, shape));
        }
    }
    left
}
/// The numbers of the floors, five blocks high: three to a row, the topmost row first.
const FIGURES: [u16; 10] = [0b111101101101111, 0b010110010010111, 0b111001111100111, 0b111001111001111, 0b101101111001001, 0b111100111001111, 0b111100111101111, 0b111001010010010, 0b111101111101111, 0b111101111001111];
/// Where the blocks of a number are, written in the wall itself: read from the side `dir` points to.
fn figures(n: i32, (x, y, z): (i32, i32, i32), dir: usize) -> Vec<(i32, i32, i32)> {
    let t = n.abs().to_string();
    let right = if dir == E { -1 } else { 1 };
    let wide = t.len() as i32 * 4 - 1;
    let on = |c: u8, row: i32, col: i32| FIGURES[(c - b'0') as usize] >> (14 - row * 3 - col) & 1 == 1;
    t.bytes().enumerate().flat_map(|(i, c)| (0..5).flat_map(move |row| (0..3).filter(move |col| on(c, row, *col)).map(move |col| (x, y + 4 - row, z + right * (i as i32 * 4 + col - wide / 2))))).collect()
}
/// What has grown on the walls since: a spine half in the plaster every few metres, pipes along the ceiling, ribs where a wall between two bays ends, and a grating in the floor where it
/// drains. Only where nothing goes by and nobody stands.
fn dress(k: &mut Work, h: &House, _q: &Skin) {
    let busy = course::busy(h.number());
    // (nor in a stair, nor in the wells)
    let well = |x: i32, z: i32| h.stairs.iter().any(|(r, _)| within(grow(*r, 1), x, z)) || within(h.hoist, x, z) || within(h.riser, x, z);
    // (nor where a lamp hangs, or right before it)
    let lit: rustc_hash::FxHashSet<IVec3> = lamps::lamps(h.number()).iter().filter(|l| l.floor < 0).flat_map(|l| l.blocks.iter().map(|b| b.0)).flat_map(|c| (-2..=1).flat_map(move |y| (-1..=1).flat_map(move |z| (-1..=1).map(move |x| c + IVec3::new(x, y, z))))).collect();
    let free = |k: &Work, x: i32, y: i32, z: i32| k.free(x, y, z) && !busy.contains(&IVec3::new(x, y, z)) && !lit.contains(&IVec3::new(x, y, z)) && !well(x, z);
    let (x1, z1) = (h.w - 2, h.d - 2);
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        // ---- along the outer walls: the cell before the wall, and which wall that is
        let wall: Vec<(i32, i32, usize)> = (1..=x1).flat_map(|x| [(x, 1, N), (x, z1, S)]).chain((2..z1).flat_map(|z| [(1, z, W), (x1, z, E)])).collect();
        for (x, z, side) in wall {
            let along = if side % 2 == 0 { x } else { z };
            let behind = k.c.get(x + DIR[side].0, f + 2, z + DIR[side].1);
            if !full_opaque(behind) { continue; }
            if along % 5 == 2 { for y in f + 1..=f + 6 { if free(k, x, y, z) { k.put(x, y, z, st(decay::column(h, *f), shape::PANEL + side as u16)); } } }
            else if free(k, x, f + 6, z) && (i + side) % 2 == 0 { k.put(x, f + 6, z, st(if (i + side + along as usize / 9) % 3 != 0 { LAGGED } else { CABLES }, if side % 2 == 0 { shape::BEAM_X } else { shape::BEAM_Z })); }
        }
        // ---- where the walls between the bays end
        for (a0, b0, a1, b1, sort) in PARTS[h.number() as usize].iter().filter(|p| p.4 == 0) {
            let _ = sort;
            let (cx, cz) = ((h.sh.0 + h.sh.2) as f32 * 0.5, (h.sh.1 + h.sh.3) as f32 * 0.5);
            let long_x = a1 - a0 > b1 - b0;
            let (x, z) = if long_x { (if (a0 - cx).abs() < (a1 - cx).abs() { a0.floor() - 1.0 } else { *a1 }, ((b0 + b1) * 0.5).floor()) } else { (((a0 + a1) * 0.5).floor(), if (b0 - cz).abs() < (b1 - cz).abs() { b0.floor() - 1.0 } else { *b1 }) };
            let (x, z) = (x as i32, z as i32);
            if !(f + 1..=f + 6).all(|y| free(k, x, y, z)) || !full_opaque(k.c.get(x, *f, z)) { continue; }
            for y in f + 1..=f + 6 { k.put(x, y, z, st(decay::column(h, *f), if y == f + 1 || y == f + 4 { shape::WALL } else { shape::POST })); }
            let (dx, dz) = if long_x { (0, 1) } else { (1, 0) };
            for s in [-1, 1] { if free(k, x + dx * s, f + 6, z + dz * s) { let up = if long_x { if s > 0 { N } else { S } } else if s > 0 { W } else { E }; k.put(x + dx * s, f + 6, z + dz * s, st(decay::column(h, *f), shape::STAIR_TOP + up as u16)); } }
        }
        // ---- a drain before every machine: one sees through it who hangs on the next floor
        for b in h.bays {
            let ((x, z), (dx, dz)) = (b.mid, DIR[b.dir]);
            for a in -1..=1 { let (px, pz) = ((x + dx as f32 * 2.1 - dz as f32 * a as f32).floor() as i32, (z + dz as f32 * 2.1 + dx as f32 * a as f32).floor() as i32); if full_opaque(k.c.get(px, *f, pz)) && k.free(px, f + 1, pz) && k.free(px, f - 1, pz) { k.put(px, *f, pz, st(GRATE, shape::CEIL)); } }
        }
    }
}
/// Draw one of the two.
pub fn draw(k: &mut Work, h: &House) {
    let l = layout(h.number());
    bare(k, h, l);
    let q = skin(h, &k.o);
    cut::pierce(k, h, &q, l);
    street::flaps(k, h, &q);
    dress(k, h, &q);
    grids(k, h);
    rails(k, h, &q, l);
    decay::age(k, h, q.seed);
    lamps::hang(k, h);
    clad::clad(k, h);
}
/// The same before anything has been cut through it: for whoever lays the ways.
pub fn bare(k: &mut Work, h: &House, l: &Layout) {
    let q = skin(h, &k.o);
    k.sheet(60, 52);
    inside::heads(k, h, l);
    rock(k, h, &q);
    foundry(k, h, &q);
    for i in 1..h.decks.len() { deck(k, h, &q, i); }
    street::draw(k, h, &q);
    wells(k, h);
    stack(k, h, &q);
    cage(k, h);
    stairs(k, h, &q);
    shaft(k, h, &q);
    hung(k, h, &q, l);
    pit(k, h, &q);
    inside::furnish(k, h, l);
}

/// Lots as they were written down when there was only a yard on them, or a works that was drawn otherwise (`drawn`: as which of its drawings, [`numbers::DRAWN`]): what is to be found there is noted anew. Says how
/// many there were. (What becomes of whoever was there: `life/mill/once.rs`.)
pub fn afresh(lots: &mut [crate::civ::town::Lot], drawn: u16) -> usize {
    use crate::civ::own::{great::house_of, machina::unmakes};
    let mut n = 0;
    for l in lots.iter_mut().filter(|l| unmakes(l.order.arch)) {
        // (one knows a yard by its door)
        if drawn == numbers::DRAWN && l.stand.uncell(l.entry[0], l.entry[2]) == (house(house_of(l.order.arch)).door, 0) { continue; }
        *l = crate::civ::town::Lot { plot: l.plot, ..crate::civ::town::inspect(&l.order, l.stand) };
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::own::machina::{tests::lit, RECLAIM_YARD, RECYCLER};
    use crate::civ::plan::{build, Order, Plan};
    use crate::civ::style::{KURO as BLACK, METRO as TOWN};
    use crate::civ::ways::{unreached, Walk};
    use crate::life::space::{prop_box, Legs};
    use crate::world::props::DEFS;
    use bloom_mill::lay::girth;
    use bloom_mill::station;
    use std::sync::OnceLock;

    fn order(kuro: bool, tier: u8, seed: u64) -> Order {
        Order { arch: if kuro { RECLAIM_YARD } else { RECYCLER }, culture: if kuro { BLACK } else { TOWN }, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
    }
    /// Both of them, as they are built.
    fn both() -> &'static [(&'static House, Plan); 2] {
        static V: OnceLock<[(&'static House, Plan); 2]> = OnceLock::new();
        V.get_or_init(|| [(&METRO, build(&order(false, 2, 7))), (&KURO, build(&order(true, 2, 7)))])
    }
    fn name(h: &House) -> &'static str {
        if h.kuro { "the black one" } else { "the municipal one" }
    }
    /// Everywhere somebody gets on foot who is so tall, has every key, does not climb over anything and does not walk through machines.
    fn walks(p: &Plan, house: u8, tall: f32) -> Walk {
        Walk::among(&p.c, &Legs { tall, swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() }, course::solid(house))
    }
    fn held(bad: Vec<String>) {
        let n = bad.len();
        assert!(bad.is_empty(), "{n} things are wrong:\n  {}", bad.into_iter().take(60).collect::<Vec<_>>().join("\n  "));
    }
    /// The solid boxes of a cell, in the house's room.
    fn stuff(p: &Plan, (x, y, z): (i32, i32, i32)) -> Vec<[f32; 6]> {
        let s = p.c.get(x, y, z);
        if s == KEEP || passable(s) { return vec![]; }
        let mut v = vec![];
        boxes(s, 0, &mut v);
        v.into_iter().map(|b| [b[0] + x as f32, b[1] + y as f32, b[2] + z as f32, b[3] + x as f32, b[4] + y as f32, b[5] + z as f32]).collect()
    }
    fn meet(a: &[f32; 6], b: &[f32; 6]) -> bool {
        (0..3).all(|i| a[i] < b[i + 3] && b[i] < a[i + 3])
    }
    /// Every block a box is in.
    fn walls(p: &Plan, b: &[f32; 6]) -> Option<(i32, i32, i32)> {
        let f = |v: f32| v.floor() as i32;
        (f(b[1])..=f(b[4])).flat_map(|y| (f(b[2])..=f(b[5])).flat_map(move |z| (f(b[0])..=f(b[3])).map(move |x| (x, y, z)))).find(|c| stuff(p, *c).iter().any(|s| meet(s, b)))
    }
    /// The lumps a machine is made of, each in a box of its own, in the house's room, a little smaller than they are.
    fn lumps(m: &course::Machine, less: f32) -> Vec<[f32; 6]> {
        let Some(k) = station::by_id(m.make) else { return vec![] };
        let r = k.bones(&m.spec);
        let f = r.solve(&r.still(), &[]);
        r.lumps.iter().map(|q| {
            let t = m.at * f.bones[q.bone as usize];
            let v: Vec<Vec3> = (0..8).map(|i| t.transform_point3(Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z }))).collect();
            let (a, b) = v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            [a.x + less, a.y + less, a.z + less, b.x - less, b.y - less, b.z - less]
        }).filter(|b| (0..3).all(|i| b[i] < b[i + 3])).collect()
    }

    /// It is as wide and as deep as the yards were, so that no town has moved; one goes in from the street; and nobody had to cut a door into it afterwards.
    #[test]
    fn it_stands_on_the_lot_the_yards_stood_on() {
        for (h, p) in both() {
            assert_eq!((p.c.w, p.c.d), if h.kuro { (27, 33) } else { (33, 37) });
            let e = p.c.marks.iter().find(|m| m.kind == MarkKind::Entry).expect("a way in");
            assert!(e.at.2 == 0 && e.at.0 >= h.intake.0 && e.at.0 <= h.intake.2);
            // all round it there is rock, down to the bottom
            for y in h.hall - 4..-1 { for (x, z) in (0..h.w).flat_map(|x| [(x, 0), (x, h.d - 1)]).chain((0..h.d).flat_map(|z| [(0, z), (h.w - 1, z)])) { assert!(full_opaque(p.c.get(x, y, z)), "{} is open at {x} {y} {z}", name(h)); } }
        }
    }
    /// Everything somebody works at can be walked to from the street as it is drawn: nobody has had to cut a door afterwards.
    #[test]
    fn nobody_had_to_cut_a_door_afterwards() {
        for kuro in [false, true] {
            let (o, h) = (order(kuro, 2, 7), house(kuro as u8));
            let mut r = crate::rng::Rng::new(5);
            let s = crate::civ::style::style_as(o.culture, 2, 0, 3);
            let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
            draw(&mut k, h);
            assert_eq!(unreached(&k.c), 0, "{}", name(h));
        }
    }
    /// No machine is in a wall, a floor or a piece of furniture, and every one of them stands on something.
    #[test]
    fn every_station_fits_its_bay_and_stands_on_something() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            for m in layout(i as u8).machines.iter().filter(|m| !m.make.is_empty()) {
                // (a hand's breadth is nothing; and what is let into the floor it stands on may be, as long as it does not come out below)
                let v = lumps(m, 0.16);
                let stands = m.at.translation.y;
                let mut n = 0;
                for b in &v {
                    let sunk = b[1] > stands - 1.5 && b[1] < stands;
                    let b = &if sunk { [b[0], stands + 0.01, b[2], b[3], b[4], b[5]] } else { *b };
                    if b[1] >= b[4] { continue; }
                    let deck = h.hung.iter().chain(h.decks).any(|y| b[1] < *y as f32 + 1.0 && b[4] > *y as f32 && *y > m.floor as i32);
                    if deck && cut::aslant(Vec3::new(b[0] - 0.16, b[1], b[2] - 0.16), Vec3::new(b[3] + 0.16, b[4], b[5] + 0.16)) { continue; }
                    if let Some(c) = walls(p, b) { n += 1; if n <= 2 { bad.push(format!("{} of {}: {:.1?} is in {} at {c:?}", m.id, name(h), b, BLOCKS[id(p.c.get(c.0, c.1, c.2)) as usize].name)); } }
                }
                for q in p.c.props.iter().filter(|q| DEFS[q.kind as usize].solid) {
                    let b = prop_box(q);
                    let b = [b[0] + 0.06, b[1] + 0.06, b[2] + 0.06, b[3] - 0.06, b[4] - 0.06, b[5] - 0.06];
                    // (the racks of the librarian are the wall she works on)
                    if m.id == "vault" && q.kind == crate::world::props::p::HEAD_SHELF { continue; }
                    if v.iter().any(|a| meet(a, &b)) { bad.push(format!("{} of {} and the {} at {:.1?} are in one place", m.id, name(h), DEFS[q.kind as usize].name, q.pos)); }
                }
                if matches!(m.id, "magnet" | "ladle") { continue; }
                // (some have a hole under their middle, for whatever they let fall: it is their feet that have to stand on something. By the square metre)
                let (floor, mut on, mut off) = (m.at.translation.y, 0.0f32, 0.0f32);
                // (or on the back of a machine that comes up through the floor there)
                let under: Vec<[f32; 6]> = layout(i as u8).machines.iter().filter(|q| q.floor < m.floor).flat_map(|q| lumps(q, 0.0)).filter(|b| b[4] > floor - 1.0 && b[1] < floor).collect();
                for b in lumps(m, 0.0).iter().filter(|b| (b[1] - floor).abs() < 0.35) {
                    let (nx, nz) = (((b[3] - b[0]) / 0.25).ceil().max(1.0) as i32, ((b[5] - b[2]) / 0.25).ceil().max(1.0) as i32);
                    let part = (b[3] - b[0]).max(0.05) * (b[5] - b[2]).max(0.05) / (nx * nz) as f32;
                    for i in 0..nx { for j in 0..nz {
                        let q = (b[0] + (b[3] - b[0]) * (i as f32 + 0.5) / nx as f32, b[2] + (b[5] - b[2]) * (j as f32 + 0.5) / nz as f32);
                        let s = p.c.get(q.0.floor() as i32, (floor - 0.5).floor() as i32, q.1.floor() as i32);
                        if s != KEEP && stand_height(s).is_some_and(|h| h > 0.9) || under.iter().any(|b| q.0 > b[0] && q.0 < b[3] && q.1 > b[2] && q.1 < b[5]) { on += part; } else { off += part; }
                    } }
                }
                if off > 0.6 && off > on { bad.push(format!("{} of {} has too little under it: {on:.1} square metres of its feet stand on something, {off:.1} do not", m.id, name(h))); }
            }
        }
        held(bad);
    }
    /// Whoever goes along a way meets no wall, no floor, no machine but the two it goes between, and nobody else.
    #[test]
    fn no_way_goes_through_anything_without_a_hole() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let l = layout(i as u8);
            let g = bloom_mill::plan::graph(i as u8, &|_| None);
            let made: Vec<(&str, Vec<[f32; 6]>)> = l.machines.iter().map(|m| (m.id, lumps(m, 0.12))).collect();
            let ends = |w: usize| [g.ways[w].from, g.ways[w].to];
            let mine = |w: usize, id: &str| ends(w).iter().any(|e| matches!(e, bloom_mill::flow::End::At(s) if g.posts[*s as usize].id == id));
            let along: Vec<Vec<Vec3>> = l.ways.iter().map(|w| { let n = (w.track.long() / 0.3).ceil().max(1.0) as i32; (0..=n).map(|i| w.track.at(w.track.long() * i as f32 / n as f32).0).collect() }).collect();
            for (j, w) in l.ways.iter().enumerate().filter(|w| w.1.drawn) {
                let q = girth(w.kind);
                let (mut a, mut b) = (0, 0);
                for (i, v) in along[j].iter().enumerate() {
                    // (as much of it as is really there: an arm that dangles gives way; and at either end the tray of a lift lies on the floor)
                    let down = if w.kind == Kind::Lift && i.min(along[j].len() - 1 - i) < 3 { 0.05 } else { q.down * 0.8 };
                    let c = [v.x - q.side * 0.7, v.y - down, v.z - q.side * 0.7, v.x + q.side * 0.7, v.y + q.up * 0.7, v.z + q.side * 0.7];
                    if let Some(c) = walls(p, &c) { a += 1; if a == 1 { bad.push(format!("{} of {} goes through {} at {c:?}", w.id, name(h), BLOCKS[id(p.c.get(c.0, c.1, c.2)) as usize].name)); } }
                    let c = [v.x - 0.12, v.y - 0.10, v.z - 0.12, v.x + 0.12, v.y + 0.10, v.z + 0.12];
                    // (past a strut, or a corner of something, it may go; not through anything as wide as a step. And behind the wall of heads there is nothing but its braces, and room for a chute)
                    if let Some(m) = made.iter().find(|m| !mine(j, m.0) && !(m.0 == "vault" && w.kind == Kind::Chute) && m.1.iter().any(|b| meet(b, &c))) { b += 1; if b == 4 { bad.push(format!("{} of {} goes through the {} at {v:.1}", w.id, name(h), m.0)); } }
                }
            }
        }
        held(bad);
    }
    /// Every way of both plans has been laid: none goes straight from one mouth to the other, through whatever there is.
    #[test]
    fn every_way_has_been_laid() {
        let mut bad = vec![];
        let laid = include_str!("mill/courses.txt");
        for (i, (h, _)) in both().iter().enumerate() {
            let name = ["metro", "kuro"][i];
            for w in layout(i as u8).ways.iter().filter(|w| w.kind != Kind::Rail && !w.id.starts_with("ring")) {
                if !laid.lines().any(|l| l.strip_prefix(name).and_then(|l| l.trim_start().strip_prefix(w.id.as_str())).is_some_and(|l| l.starts_with(' '))) { bad.push(format!("{} of {}", w.id, self::name(h))); }
            }
        }
        held(bad);
    }
    /// For whoever has moved a machine, a wall or the mouth of something: `LAY=metro` or `LAY=kuro` lays the ways of that house anew and writes them into `courses.txt`: all of them, or with
    /// `WAYS=weigh.receive,belt*` only those (a star stands for whatever follows), and the others stay where they are. Says what could not be laid. Asked for nothing it does nothing.
    #[test]
    fn the_ways_are_laid_anew_for_whoever_asks() {
        let Ok(name) = std::env::var("LAY") else { return };
        let n = ["metro", "kuro"].iter().position(|h| *h == name).expect("LAY=metro or LAY=kuro") as u8;
        let only = std::env::var("WAYS").unwrap_or("*".into());
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/src/civ/own/mill/courses.txt");
        let was = std::fs::read_to_string(file).expect("it lies beside the house");
        let again = |l: &str| { let id = l.split(' ').nth(1).unwrap_or(""); only.split(',').any(|w| w.strip_suffix('*').map_or(w == id, |w| id.starts_with(w))) };
        let keep: String = was.lines().filter(|l| l.split(' ').next() == Some(&name) && !again(l)).map(|l| format!("{l}\n")).collect();
        let o = order(n == 1, 2, 7);
        let (h, s) = (house(n), crate::civ::style::style_as(o.culture, 2, 0, 3));
        let mut r = crate::rng::Rng::new(5);
        let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
        bare(&mut k, h, &Layout::new(n, ""));
        let laid = course::lay_all(n, &k.c, &keep, &mut |s| eprintln!("{s}"));
        eprintln!("{name}: {} ways, {} of them as they were", laid.lines().count(), keep.lines().count());
        // (the other house stays as it is, and in its place)
        let other: String = was.lines().filter(|l| l.split(' ').next() != Some(&name)).map(|l| format!("{l}\n")).collect();
        std::fs::write(file, if n == 0 { laid + &other } else { other + &laid }).expect("it can be written");
    }
    /// From the street to the desk of every station, on foot: down a stair, along a gallery. Whoever is three metres tall as well.
    #[test]
    fn every_desk_is_reached_on_foot_from_the_street_and_by_whoever_is_three_metres_tall() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let (small, tall) = (walks(p, i as u8, 1.7), walks(p, i as u8, 3.0));
            for m in layout(i as u8).machines.iter().filter(|m| !m.make.is_empty()) {
                let q = m.hand().floor().as_ivec3();
                if !small.near(q.x, q.y, q.z) { bad.push(format!("nobody gets to the desk of {} in {}, at {q}", m.id, name(h))); }
                // (behind the counter it is only for the Keeper)
                if m.id != "weigh" && !tall.near(q.x, q.y, q.z) { bad.push(format!("nobody who is three metres tall gets to the desk of {} in {}, at {q}", m.id, name(h))); }
            }
            for f in h.decks.iter().chain(h.hung).chain([&h.hall]) {
                let n = (0..h.d).flat_map(|z| (0..h.w).map(move |x| (x, z))).filter(|(x, z)| tall.near(*x, f + 1, *z)).count();
                if n < 60 { bad.push(format!("on {f} in {} there are only {n} squares for whoever is three metres tall", name(h))); }
            }
        }
        held(bad);
    }
    /// What is noted down of a house that was drawn otherwise then, or was only a yard, is noted down anew; what is noted down of the house as it is stays as it was written, for there may be more in it than the drawing says.
    #[test]
    fn what_was_noted_down_of_an_older_drawing_is_noted_anew() {
        use crate::civ::canvas::Stand;
        for (h, p) in both() {
            let stand = Stand { x: 100, y: 64, z: 200, w: h.w, d: h.d, rot: 1 };
            let now = crate::civ::town::inspect(&p.order, stand);
            let mut old = now.clone();
            old.spots.truncate(1);
            let mut v = [old.clone()];
            assert_eq!((afresh(&mut v, numbers::DRAWN), v[0].spots.len()), (0, 1), "{}: it is the house of today", name(h));
            assert_eq!((afresh(&mut v, numbers::DRAWN - 1), v[0].spots.len()), (1, now.spots.len()), "{}: it was drawn otherwise", name(h));
            // (and a yard has its door somewhere else)
            old.entry[0] += 3;
            old.entry[2] += 3;
            let mut v = [old];
            assert_eq!((afresh(&mut v, numbers::DRAWN), v[0].spots.len(), v[0].entry), (1, now.spots.len(), now.entry), "{}: there was only a yard", name(h));
        }
    }
    /// The cage stops where its well has a way in, one gets to that on foot on every floor, and there is always something to stand on there, whether the cage is there or not.
    #[test]
    fn one_gets_to_the_cage_on_every_floor_where_it_stops() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let on = walks(p, i as u8, 1.7);
            let Some(((x0, z0, x1, z1), out, stops)) = h.cage() else { continue };
            for f in stops {
                for (x, z) in [(x0, z0), (x1, z1)] {
                    if !on.near(x, f + 1, z) { bad.push(format!("on {f} in {} nobody gets to {x} {z}", name(h))); }
                    if stand_height(p.c.get(x, *f, z)).is_none_or(|v| v < 0.94) { bad.push(format!("on {f} in {} there is nothing to stand on at {x} {z}: {}", name(h), BLOCKS[id(p.c.get(x, *f, z)) as usize].name)); }
                    let (a, b) = (x + DIR[out].0 * 2, z + DIR[out].1 * 2);
                    if !on.near(a, f + 1, b) { bad.push(format!("on {f} in {} one gets out before a wall, at {a} {b}", name(h))); }
                }
            }
            // ---- and it is where it says: at every floor in turn, and never faster than somebody can stand
            let mut seen = vec![];
            for s in 0..4000 { let (y, v, open) = h.caged(s as f64 * 0.1); if open >= 1.0 && seen.last() != Some(&(y as i32 - 1)) { seen.push(y as i32 - 1); } assert!(v.abs() < 3.4 && (open == 0.0 || v == 0.0) && y >= *stops.last().unwrap() as f32 && y <= stops[0] as f32 + 1.0); }
            assert!(stops.iter().all(|f| seen.contains(f)), "{seen:?}");
        }
        held(bad);
    }
    /// Wherever a floor ends over a drop there is a rail.
    #[test]
    fn nobody_falls_in_who_does_not_climb_over_the_rail() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let v = walks(p, i as u8, 1.7).falls(&p.c, 1.4);
            let n = v.len();
            for ((x, y, z), deep) in v.into_iter().take(16) { bad.push(format!("in {} one steps off at {x} {y} {z} and falls {deep:.1} m ({n} such places)", name(h))); }
        }
        held(bad);
    }
    /// From the street to the counters, to the shop and to the stairs there is a floor under every square on which somebody can set a foot, by whichever half of a door they come in and however they have got there. Only the
    /// hole in the yard is open, and the well of the hoist, and those are behind rails and wire.
    #[test]
    fn there_is_a_floor_under_every_square_between_the_street_and_the_counters() {
        let mut bad = vec![];
        for (h, p) in both() {
            let mut n = 0;
            for z in 0..=h.store.3.max(h.intake.3) { for x in 0..h.w {
                let c = |y: i32| p.c.get(x, y, z);
                // (there is room for their feet and for their head)
                if !(1..=2).all(|y| c(y) == KEEP || passable(c(y))) { continue; }
                if within(h.hoist, x, z) || within(street::gullet(h), x, z) || h.stairs.iter().any(|(r, _)| within(*r, x, z)) || x >= h.hut.0 && z >= h.hut.1 && !within(h.store, x, z) { continue; }
                n += 1;
                if c(0) != KEEP && !stand_height(c(0)).is_some_and(|v| v >= 0.94) { bad.push(format!("in {} there is nothing under one's feet at {x} {z}", name(h))); }
            } }
            assert!(n > 150, "only {n} squares were looked at");
        }
        held(bad);
    }
    /// And whoever has climbed over the rail, or let themselves down somewhere, gets out again: there is no hole without a way up, on whatever legs somebody has.
    #[test]
    fn whoever_has_got_in_somewhere_gets_out_again() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let legs = Legs { tall: 1.7, swim: false, crawl: true, jump: true, arms: true, rungs: true, key: true, drop: 3.2, haul: 1.15, ..Default::default() };
            // (where a machine reaches by itself nobody stays, one way or the other)
            let v: Vec<_> = Walk::among(&p.c, &legs, course::solid(i as u8)).traps(&legs).into_iter().filter(|q| !course::busy(i as u8).contains(&IVec3::new(q.0, q.1, q.2))).collect();
            let n = v.len();
            for q in v.into_iter().step_by((n / 12).max(1)) { bad.push(format!("in {} nobody gets away from {q:?} ({n} such places)", name(h))); }
        }
        held(bad);
    }
    /// No daylight comes down the shaft; but wherever somebody works one sees one's feet, by lights that nobody puts out.
    #[test]
    fn it_is_dark_and_one_sees_ones_feet() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let l = lit(p);
            let s = h.sh;
            for y in (h.hall + 2..0).step_by(4) { let c = l((s.0 + s.2) / 2, y, (s.1 + s.3) / 2); if c[3] > 0 { bad.push(format!("there is daylight in the shaft of {}, at {y}: {}", name(h), c[3])); } }
            for m in layout(i as u8).machines.iter().filter(|m| !m.make.is_empty()) {
                for (what, q) in [("whoever works", m.hand()), ("whoever looks at", m.watch())] {
                    let q = q.floor().as_ivec3();
                    let c = l(q.x, q.y, q.z);
                    if c[0].max(c[1]).max(c[2]).max(c[3]) < 3 { bad.push(format!("{what} {} in {} stands in the dark, at {q}: {c:?}", m.id, name(h))); }
                }
            }
            // and in every landing of either stair
            for a in 0..2 { for (y, x, z) in landings(h, a) { let c = l(x, y + 1, z[0]); if y < 0 && c[0].max(c[1]).max(c[2]) < 2 { bad.push(format!("on {y} the door of stair {a} of {} is in the dark: {c:?}", name(h))); } } }
        }
        held(bad);
    }
    /// Every lamp of the table hangs where the table says, and nothing else in the building glows; and each of them can say why it is there.
    #[test]
    fn every_lamp_hangs_where_the_table_says() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let mut known = rustc_hash::FxHashSet::default();
            for l in lamps::lamps(i as u8) {
                assert!(!l.why.is_empty() && l.shine.far > 0.0 && l.shine.strong > 0.0);
                let there = l.blocks.iter().filter(|(c, s)| p.c.get(c.x, c.y, c.z) == *s).count();
                if there * 4 < l.blocks.len() * 3 { let c = l.blocks[0].0; let s = p.c.get(c.x, c.y, c.z); bad.push(format!("{:?} ({}) of {} at {c} has no room: {}", l.make, l.why, name(h), if s == KEEP { "nothing" } else { BLOCKS[id(s) as usize].name })); }
                known.extend(l.blocks.iter().map(|b| b.0));
            }
            for y in -p.c.below..p.c.h { for z in 0..p.c.d { for x in 0..p.c.w {
                let s = p.c.get(x, y, z);
                if s != KEEP && fast()[id(s) as usize].light != 0 && fast()[id(s) as usize].kind == crate::world::block::Kind::Mat && !known.contains(&IVec3::new(x, y, z)) { bad.push(format!("in {} the {} at {x} {y} {z} glows, and nobody knows why", name(h), BLOCKS[id(s) as usize].name)); }
            } } }
        }
        held(bad);
    }
    /// Whatever is kept has a place of its own, in the open, and nothing else is there.
    #[test]
    fn whatever_is_kept_has_a_place_of_its_own() {
        for (i, (h, p)) in both().iter().enumerate() {
            let l = layout(i as u8);
            assert!(l.racks.len() * 6 >= 150 && l.pegs.len() >= 96 && l.cubes.len() == 24, "{}: {} {} {}", name(h), l.racks.len(), l.pegs.len(), l.cubes.len());
            // (the racks are the first pieces of furniture, in the same order)
            for (r, q) in l.racks.iter().zip(&p.c.props) { assert!(q.kind == crate::world::props::p::HEAD_SHELF && Vec3::from(q.pos).distance(r.translation.into()) < 0.01); }
            for m in l.machines.iter() {
                let n = bloom_mill::plan::posts(i as u8).iter().find(|q| q.id == m.id).map_or(0, |q| q.keeps);
                let v: Vec<Vec3> = (0..n).filter_map(|n| l.kept(m.id, n)).map(|t| t.translation.into()).collect();
                for (a, q) in v.iter().enumerate() {
                    assert!(v[..a].iter().all(|o| o.distance(*q) > 0.12), "{}: two of {} are in one place, at {q}", name(h), m.id);
                    let c = q.floor().as_ivec3();
                    assert!(m.id != "pegs" && m.id != "yard" || stuff(p, (c.x, c.y, c.z)).is_empty(), "{}: what is kept at {} is in a wall, at {q}", name(h), m.id);
                }
            }
        }
    }
    /// Whoever makes the blocks of a town does not have to wait for it: a tenth of a second on a thread of its own, and the picture has asked for it long before.
    #[test]
    fn it_does_not_take_long_to_draw() {
        layout(0);
        layout(1);
        let mut v = vec![];
        for kuro in [false, true] {
            // (whoever measures while forty others are building measures the best of several)
            let t = (0..5u64).map(|s| { let t = std::time::Instant::now(); std::hint::black_box(build(&order(kuro, 1, s))); t.elapsed().as_secs_f32() * 1e3 }).fold(f32::MAX, f32::min);
            v.push(t);
        }
        eprintln!("the municipal one takes {:.0} ms to draw, the black one {:.0}", v[0], v[1]);
        assert!(v.iter().all(|t| *t < 900.0), "{v:?}");
    }
}
