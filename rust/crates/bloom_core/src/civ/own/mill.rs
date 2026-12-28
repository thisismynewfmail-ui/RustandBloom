//! The scrap works: what stands in every town of the two modern peoples where androids are taken to when nobody wants them any more, or when somebody has died, or for money.
//!
//! Above the pavement there is a municipal office with a tiled hall, and a shop. Behind them, through a wall that is not talked about, a shaft goes down forty-seven metres, with galleries
//! round it, bays along the galleries, and a machine in every bay; and at the bottom of it is the fire that never goes out.
//!
//! * `mill/numbers.rs`: how large everything is and what stands where, in both houses;
//! * `mill/rails.rs`: the rail with the frames; `mill/course.rs`: every way through the building, and [`layout`], which everybody asks who wants to know where anything is;
//! * here: the building itself, from the bottom up; `mill/street.rs`: what one sees of it from outside, and the rooms people are let into; `mill/inside.rs`: what stands in it and is no machine;
//! * `mill/cut.rs`: the holes for everything that goes through a wall or a floor, and what the ways hang from.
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
use glam::Vec3;

pub mod course;
pub mod cut;
pub mod inside;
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
    rib: Id,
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
            edge: GREEBLE_DARK, deck: CLAD_BLACK, rib: BIO_RIB, dark: BASALT, rail: BIO_GRATE, hall: BASALT, brick: BLACK_BRICK,
            lining: [line(CLAD_BLACK, BASALT, ASPHALT), line(CLAD_BLACK, BIO_PLATE, BLACK_MARBLE), line(LACQUER_BLACK, BASALT, TILE_SLATE), line(BLACK_MARBLE, BIO_CONDUIT, BLACK_MARBLE), line(GREEBLE_DARK, BASALT, STEEL_DARK)],
            tile: CLAD_BLACK, over: one(1, &[CLAD_BLACK, BLACK_MARBLE, BASALT]), run: one(2, &[LACQUER_BLACK, GREEBLE_DARK, STEEL_DARK]), plate: one(3, &[CLAD_BLACK, BASALT, STEEL_DARK]), rust, seed,
        }
    } else {
        Skin {
            edge: RIVETED, deck: TREAD_PLATE, rib: BIO_RIB, dark: CONCRETE_DARK, rail: GRATE, hall: CINDER, brick: DARK_BRICK,
            lining: [line(BRICK_IVORY, CONCRETE_DARK, CONCRETE_DARK), line(BRICK_IVORY, CONCRETE_DARK, CONCRETE_DARK), line(GLAZED_WHITE, BROWN_BRICK, TERRAZZO), line(STEEL, STEEL_DARK, TILE_SLATE), line(BROWN_BRICK, BLACK_BRICK, CONCRETE_DARK)],
            tile: one(1, &[GLAZED_WHITE, GLAZED_WHITE, WHITE_BRICK, TILE_WHITE]), over: one(2, &[BRICK_IVORY, YELLOW_BRICK, CONCRETE_PANEL, BRICK_LONG]), run: one(3, &[BROWN_BRICK, RED_BRICK, CORTEN]), plate: one(4, &[RIVETED, STEEL_DARK, RIVETED]), rust, seed,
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
        let r = (*x0, *z0, *x1, *z1);
        if *sort == 1 {
            screen(k, r, f + 1, f + 1, if h.kuro { BIO_PLATE } else { RIVETED });
            screen(k, r, f + 2, f + 5, GRATE);
            screen(k, r, f + 6, f + 6, if h.kuro { BIO_PLATE } else { RIVETED });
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
        for a in -3..=3 { let (px, pz) = c(a as f32, 2.6); if full_opaque(k.c.get(px, f, pz)) { k.put(px, f, pz, HAZARD); } }
    }
}
/// The hole through all of it, four columns in its corners, and the ribs that hold the floors to them.
fn shaft(k: &mut Work, h: &House, q: &Skin) {
    let s = h.sh;
    k.hollow(s, h.hall + 1, h.lid - 1);
    for (i, (x, z)) in [(s.0, s.1), (s.2, s.1), (s.2, s.3), (s.0, s.3)].into_iter().enumerate() {
        // (where the frames go by close to it, a column is only as thick as they leave it)
        let thin = h.kuro || i == 3;
        for y in h.hall + 1..h.lid {
            let band = (y - h.hall) % 7 == 0;
            k.put(x, y, z, if thin && !band { st(if h.kuro { q.rib } else { BIO_CONDUIT }, if i == 3 { shape::POST } else { shape::WALL }) } else if band { q.edge } else { q.rib });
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
    ends(lanes, from, &h.heights()).into_iter().map(|(y, z)| (y, x, [z, if (z == lanes.1) == (from == N) || z == lanes.1 { z + 1 } else { z - 1 }])).map(|(y, x, [z, _])| (y, x, [z, if z == lanes.1 { z + 1 } else { z - 1 }])).collect()
}
fn stairs(k: &mut Work, h: &House, q: &Skin) {
    let ys = h.heights();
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
        well(k, lanes, from, &ys, STEEL_DARK);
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
    k.hollow(h.riser, h.breaking() + 1, 0);
}
/// The stack of the furnace through every floor: brick in iron, warm to the hand, with holes to look in by.
fn stack(k: &mut Work, h: &House, q: &Skin) {
    let (cx, cz, r) = h.fire;
    let low = h.decks.last().unwrap();
    for y in *low..=0 {
        for z in (cz - r - 1.0) as i32..=(cz + r + 1.0) as i32 { for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
            if d > r || x < 1 || z > h.d - 2 { continue; }
            let n = hash01(17, &[x as i64, y as i64, z as i64]);
            let hoop = (y - low).rem_euclid(7) == 5;
            k.put(x, y, z, if d < r - 1.0 { q.brick } else if hoop { q.edge } else if n < 0.05 { MAGMA } else if n < 0.2 { RUST_HEAVY } else { q.brick });
        } }
    }
}

// ---------------------------------------------------------------- the foundry

/// The hall under everything: eighteen metres of soot.
fn foundry(k: &mut Work, h: &House, q: &Skin) {
    let low = *h.decks.last().unwrap();
    let all = inside(h);
    k.hollow(all, h.hall + 1, low - 1);
    k.floor(all, h.hall, |x, z| { let n = hash01(9, &[x as i64, z as i64]); if n < 0.12 { q.edge } else if n < 0.3 { ASH } else { q.hall } });
    let iron = |y: i32| h.hung.contains(&y);
    for y in h.hall + 1..low {
        for (x, z) in (0..h.w).flat_map(|x| [(x, 0), (x, h.d - 1)]).chain((0..h.d).flat_map(|z| [(0, z), (h.w - 1, z)])) {
            let along = if z == 0 || z == h.d - 1 { x } else { z };
            // piers every five metres that go up into the slab, soot between them, a course of iron at the height of the decks
            let m = if iron(y) { q.edge } else if along % 5 == 1 { if h.kuro { BIO_RIB } else { q.edge } } else if fbm2(8, along as f32 * 0.3, y as f32 * 0.2, 2) > 0.12 { BLACK_BRICK } else { q.brick };
            k.put(x, y, z, m);
        }
    }
    // the mason's trench: his wall is higher than the deck over it allows
    let t: Rect = if h.kuro { (8, 1, 19, 8) } else { (12, 1, 24, 8) };
    k.hollow(t, h.hall, h.hall);
    k.floor(t, h.hall - 1, |x, z| if hash01(9, &[x as i64, z as i64]) < 0.2 { ASH } else { q.deck });
    for x in t.0..=t.2 { k.put(x, h.hall, t.3 + 1, HAZARD); }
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
    k.floor(r, f - 3, |x, z| if hash01(4, &[x as i64, z as i64]) < 0.55 { EMBER } else { MAGMA });
    for x in r.0 - 1..=r.2 + 1 { for z in r.1 - 1..=r.3 + 1 { if !within(r, x, z) { k.put(x, f + 1, z, st(HAZARD, shape::SLAB)); } } }
    let (cx, cz) = ((r.0 + r.2 + 1) as f32 * 0.5, (r.1 + r.3 + 1) as f32 * 0.5);
    let (wx, wz) = ((r.2 - r.0 + 2) as f32 * 0.5, (r.3 - r.1 + 2) as f32 * 0.5);
    // chain-link over a frame of iron: a dome no higher than somebody reaches with a rake
    let up = |x: f32, z: f32| { let t = ((x - cx) / wx).abs().max(((z - cz) / wz).abs()); 1.0 + 2.4 * (1.0 - t * t).max(0.0).sqrt() };
    for x in r.0 - 1..=r.2 + 1 { for z in r.1 - 1..=r.3 + 1 {
        let y = f as f32 + 1.0 + up(x as f32 + 0.5, z as f32 + 0.5);
        let bar = (x - r.0 + 1) % 3 == 0 || (z - r.1 + 1) % 3 == 0;
        k.soft(x, y.floor() as i32, z, st(if bar { STEEL_DARK } else { BIO_GRATE }, if y.fract() > 0.5 { shape::CEIL } else { shape::CARPET }));
    } }
    let _ = v;
}
/// Rails wherever a floor ends over a drop.
fn rails(k: &mut Work, h: &House, q: &Skin) {
    for f in h.decks.iter().chain(h.hung) {
        k.hem(inside(h), *f, q.rail);
    }
}
/// Lights that never go out.
fn lamps(k: &mut Work, h: &House) {
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        for b in h.bays {
            let ((x, z), (dx, dz)) = (b.mid, DIR[b.dir]);
            let m = match (h.kuro, i) { (false, 1) => EMBER, (false, 2) => EMBER, (_, 3) => LED_BLUE, _ => EMBER };
            k.put((x + dx as f32 * 2.0) as i32, f + 6, (z + dz as f32 * 2.0) as i32, st(m, shape::CEIL));
        }
    }
}

/// Draw one of the two.
pub fn draw(k: &mut Work, h: &House) {
    let l = layout(h.number());
    bare(k, h, l);
    let q = skin(h, &k.o);
    cut::pierce(k, h, &q, l);
    rails(k, h, &q);
    cut::open(k, h, l);
    lamps(k, h);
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
    stairs(k, h, &q);
    shaft(k, h, &q);
    hung(k, h, &q, l);
    pit(k, h, &q);
    inside::furnish(k, h, l);
}
