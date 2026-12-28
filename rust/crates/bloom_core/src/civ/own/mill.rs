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
use glam::{IVec3, Vec3};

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
/// The numbers of the floors, five blocks high: three to a row, the topmost row first.
const FIGURES: [u16; 10] = [0b111101101101111, 0b010110010010111, 0b111001111100111, 0b111001111001111, 0b101101111001001, 0b111100111001111, 0b111100111101111, 0b111001010010010, 0b111101111101111, 0b111101111001111];
/// Written in the wall itself, in light: read from the side `dir` points to.
fn figures(k: &mut Work, n: i32, (x, y, z): (i32, i32, i32), dir: usize, m: Id) {
    let t = n.abs().to_string();
    let right = if dir == E { -1 } else { 1 };
    let wide = t.len() as i32 * 4 - 1;
    for (i, c) in t.bytes().enumerate() { for row in 0..5 { for col in 0..3 {
        if FIGURES[(c - b'0') as usize] >> (14 - row * 3 - col) & 1 == 1 { k.put(x, y + 4 - row, z + right * (i as i32 * 4 + col - wide / 2), m); }
    } } }
}
/// What has grown on the walls since: a spine half in the plaster every few metres, pipes along the ceiling, ribs where a wall between two bays ends, a grating in the floor where it drains, and the number of the
/// floor beside each stair. Only where nothing goes by and nobody stands.
fn dress(k: &mut Work, h: &House, _q: &Skin) {
    let busy = course::busy(h.number());
    let free = |k: &Work, x: i32, y: i32, z: i32| k.free(x, y, z) && !busy.contains(&IVec3::new(x, y, z));
    let (x1, z1) = (h.w - 2, h.d - 2);
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        // ---- along the outer walls: the cell before the wall, and which wall that is
        let wall: Vec<(i32, i32, usize)> = (1..=x1).flat_map(|x| [(x, 1, N), (x, z1, S)]).chain((2..z1).flat_map(|z| [(1, z, W), (x1, z, E)])).collect();
        for (x, z, side) in wall {
            let along = if side % 2 == 0 { x } else { z };
            let behind = k.c.get(x + DIR[side].0, f + 2, z + DIR[side].1);
            if !full_opaque(behind) { continue; }
            if along % 5 == 2 { for y in f + 1..=f + 6 { if free(k, x, y, z) { k.put(x, y, z, st(if h.kuro { BIO_CONDUIT } else { BIO_SPINE }, shape::PANEL + side as u16)); } } }
            else if free(k, x, f + 6, z) && (i + side) % 2 == 0 { k.put(x, f + 6, z, st(if (i + side) % 4 == 0 { PIPES } else { CABLES }, if side % 2 == 0 { shape::BEAM_X } else { shape::BEAM_Z })); }
        }
        // ---- where the walls between the bays end
        for (a0, b0, a1, b1, sort) in PARTS[h.number() as usize].iter().filter(|p| p.4 == 0) {
            let _ = sort;
            let (cx, cz) = ((h.sh.0 + h.sh.2) as f32 * 0.5, (h.sh.1 + h.sh.3) as f32 * 0.5);
            let long_x = a1 - a0 > b1 - b0;
            let (x, z) = if long_x { (if (a0 - cx).abs() < (a1 - cx).abs() { a0.floor() - 1.0 } else { *a1 }, ((b0 + b1) * 0.5).floor()) } else { (((a0 + a1) * 0.5).floor(), if (b0 - cz).abs() < (b1 - cz).abs() { b0.floor() - 1.0 } else { *b1 }) };
            let (x, z) = (x as i32, z as i32);
            if !(f + 1..=f + 6).all(|y| free(k, x, y, z)) || !full_opaque(k.c.get(x, *f, z)) { continue; }
            for y in f + 1..=f + 6 { k.put(x, y, z, st(BIO_BONE, if y == f + 1 || y == f + 4 { shape::WALL } else { shape::POST })); }
            let (dx, dz) = if long_x { (0, 1) } else { (1, 0) };
            for s in [-1, 1] { if free(k, x + dx * s, f + 6, z + dz * s) { let up = if long_x { if s > 0 { N } else { S } } else if s > 0 { W } else { E }; k.put(x + dx * s, f + 6, z + dz * s, st(BIO_BONE, shape::STAIR_TOP + up as u16)); } }
        }
        // ---- a drain before every machine: one sees through it who hangs on the next floor
        for b in h.bays {
            let ((x, z), (dx, dz)) = (b.mid, DIR[b.dir]);
            for a in -1..=1 { let (px, pz) = ((x + dx as f32 * 2.1 - dz as f32 * a as f32).floor() as i32, (z + dz as f32 * 2.1 + dx as f32 * a as f32).floor() as i32); if full_opaque(k.c.get(px, *f, pz)) && k.free(px, f + 1, pz) && k.free(px, f - 1, pz) { k.put(px, *f, pz, st(GRATE, shape::CEIL)); } }
        }
        // ---- which floor it is, beside each stair
        for i in 0..2 {
            let (r, from) = h.stairs[i];
            let x = if from == N { r.2 + 1 } else { r.0 - 1 };
            let door = landings(h, i).into_iter().find(|d| d.0 == *f).map_or(r.1, |d| d.2[0]);
            figures(k, *f, (x, f + 1, if door < (r.1 + r.3) / 2 { r.3 - 3 } else { r.1 + 3 }), if from == N { E } else { W }, if h.decks[3] == *f { LED_BLUE } else { NEON_BAR_AMBER });
        }
    }
}
/// Lights that never go out: over every bay one in the ceiling, cold where heads are kept, embers everywhere else; and down in the foundry, where there is no ceiling to speak of, a brazier on an
/// iron foot beside every desk, along the platforms, and by the doors of the stairs.
fn lamps(k: &mut Work, h: &House, l: &Layout) {
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        let m = if i == 3 { LED_BLUE } else { EMBER };
        for b in h.bays {
            let ((x, z), (dx, dz)) = (b.mid, DIR[b.dir]);
            let c = |along: f32, out: f32| ((x + dx as f32 * out - dz as f32 * along).floor() as i32, (z + dz as f32 * out + dx as f32 * along).floor() as i32);
            for at in [c(0.0, 2.0), c(0.0, 4.6)] { if k.free(at.0, f + 6, at.1) && full_opaque(k.c.get(at.0, f + 7, at.1)) { k.put(at.0, f + 6, at.1, st(m, shape::CEIL)); } }
        }
        // (the corners between the bays, where whoever is waiting stands about)
        let c: &[(i32, i32)] = if h.kuro { &[(5, 5), (22, 25), (5, 27)] } else { &[(5, 6), (26, 8), (26, 31)] };
        for (x, z) in c { if k.free(*x, f + 6, *z) && full_opaque(k.c.get(*x, f + 7, *z)) { k.put(*x, f + 6, *z, st(m, shape::CEIL)); } }
        // (and where the stairs come up)
        for i in 0..2 { for (y, x, z) in landings(h, i) { if y == *f { let x = if x > h.w / 2 { x - 1 } else { x + 1 }; if k.free(x, f + 6, z[0]) { k.put(x, f + 6, z[0], st(LED_WHITE, shape::CEIL)); } } } }
    }
    for i in 0..2 { for (y, z) in ends(h.stairs[i].0, h.stairs[i].1, &h.heights()) {
        // on the landing itself, in the wall behind it
        let (r, zb) = (h.stairs[i].0, if z == h.stairs[i].0.1 { z - 1 } else { z + 1 });
        if y < 0 && zb > 0 && zb < h.d - 1 { k.put(r.0, y + 3, zb, LED_WHITE); } else if y < 0 { k.put(r.0, y + 3, z, st(LED_WHITE, shape::PLATE + if zb <= 0 { N } else { S } as u16)); }
    } }
    let ways: Vec<Vec3> = l.ways.iter().filter(|w| w.drawn && w.floor < -28).flat_map(|w| { let n = (w.track.long() / 0.5) as i32; (0..=n).map(|i| w.track.at(i as f32 * 0.5).0).collect::<Vec<_>>() }).collect();
    let mut stand = |k: &mut Work, x: i32, f: i32, z: i32| {
        let p = Vec3::new(x as f32 + 0.5, f as f32 + 2.0, z as f32 + 0.5);
        let clear = full_opaque(k.c.get(x, f, z)) && (1..=3).all(|y| k.free(x, f + y, z)) && !k.c.props.iter().any(|q| (q.pos[0] - p.x).abs() < 0.9 && (q.pos[2] - p.z).abs() < 0.9 && (q.pos[1] - f as f32 - 1.0).abs() < 1.0) && !ways.iter().any(|q| (q.x - p.x).hypot(q.z - p.z) < 1.0 && q.y > f as f32 + 0.5 && q.y < f as f32 + 5.0);
        if clear { k.put(x, f + 1, z, st(STEEL_DARK, shape::POST)); k.put(x, f + 2, z, st(EMBER, shape::POST)); }
        clear
    };
    for m in l.machines.iter().filter(|m| !m.make.is_empty() && m.floor < -28) {
        let f = m.floor as i32;
        let q = m.desk;
        let _ = [[1.3f32, -0.2], [-1.3, -0.2], [1.3, -1.2], [-1.3, -1.2], [2.2, -0.6], [-2.2, -0.6]].iter().any(|v| { let p = q.transform_point3(Vec3::new(v[0], 0.0, v[1])); stand(k, p.x.floor() as i32, f, p.z.floor() as i32) });
    }
    for f in h.hung { for r in platforms(h, *f) { for (x, z) in [(r.0 + 1, r.1 + 1), (r.2 - 1, r.3 - 1), (r.0 + 1, r.3 - 1), (r.2 - 1, r.1 + 1), ((r.0 + r.2) / 2, (r.1 + r.3) / 2)] { let near = (-5..=5).any(|a| (-5..=5).any(|b| id(k.c.get(x + a, f + 2, z + b)) == EMBER)); if !near { stand(k, x, *f, z); } } } }
    for z in (4..h.d - 2).step_by(6) { for x in (4..h.w - 2).step_by(6) { let near = (-5..=5).any(|a| (-5..=5).any(|b| id(k.c.get(x + a, h.hall + 2, z + b)) == EMBER)); if !near { stand(k, x, h.hall, z); } } }
}

/// Draw one of the two.
pub fn draw(k: &mut Work, h: &House) {
    let l = layout(h.number());
    bare(k, h, l);
    let q = skin(h, &k.o);
    cut::pierce(k, h, &q, l);
    rails(k, h, &q);
    cut::open(k, h, l);
    dress(k, h, &q);
    lamps(k, h, l);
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

/// Lots as they were written down when there was only a yard on them: what is to be found there is noted anew. Says how many there were. (What becomes of whoever was there: `life/mill/once.rs`.)
pub fn afresh(lots: &mut [crate::civ::town::Lot]) -> usize {
    use crate::civ::own::machina::{unmakes, RECLAIM_YARD};
    let mut n = 0;
    for l in lots.iter_mut().filter(|l| unmakes(l.order.arch)) {
        // (one knows it by the door)
        if l.stand.uncell(l.entry[0], l.entry[2]) == (house((l.order.arch == RECLAIM_YARD) as u8).door, 0) { continue; }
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
        Order { arch: if kuro { RECLAIM_YARD } else { RECYCLER }, culture: if kuro { BLACK } else { TOWN }, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None }
    }
    /// Both of them, as they are built.
    fn both() -> &'static [(&'static House, Plan); 2] {
        static V: OnceLock<[(&'static House, Plan); 2]> = OnceLock::new();
        V.get_or_init(|| [(&METRO, build(&order(false, 2, 7))), (&KURO, build(&order(true, 2, 7)))])
    }
    fn name(h: &House) -> &'static str {
        if h.kuro { "the black one" } else { "the municipal one" }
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
                let v = lumps(m, 0.10);
                let mut n = 0;
                for b in &v {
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
                let at = m.at.translation;
                let under = (at.x.floor() as i32, (at.y - 0.5).floor() as i32, at.z.floor() as i32);
                if !full_opaque(p.c.get(under.0, under.1, under.2)) { bad.push(format!("{} of {} has nothing under it", m.id, name(h))); }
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
                for v in &along[j] {
                    // (as much of it as is really there: an arm that dangles gives way)
                    let c = [v.x - q.side * 0.7, v.y - q.down * 0.8, v.z - q.side * 0.7, v.x + q.side * 0.7, v.y + q.up * 0.7, v.z + q.side * 0.7];
                    if let Some(c) = walls(p, &c) { a += 1; if a == 1 { bad.push(format!("{} of {} goes through {} at {c:?}", w.id, name(h), BLOCKS[id(p.c.get(c.0, c.1, c.2)) as usize].name)); } }
                    let c = [v.x - 0.12, v.y - 0.10, v.z - 0.12, v.x + 0.12, v.y + 0.10, v.z + 0.12];
                    if let Some(m) = made.iter().find(|m| !mine(j, m.0) && m.1.iter().any(|b| meet(b, &c))) { b += 1; if b == 1 { bad.push(format!("{} of {} goes through the {} at {v:.1}", w.id, name(h), m.0)); } }
                }
            }
        }
        held(bad);
    }
    /// From the street to the desk of every station, on foot: down a stair, along a gallery. Whoever is three metres tall as well.
    #[test]
    fn every_desk_is_reached_on_foot_from_the_street_and_by_whoever_is_three_metres_tall() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let small = Walk::of(&p.c);
            let tall = Walk::by(&p.c, &Legs { tall: 3.0, swim: false, crawl: false, jump: false, key: true, drop: 1.2, ..Default::default() });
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
    /// Wherever a floor ends over a drop there is a rail.
    #[test]
    fn nobody_falls_in_who_does_not_climb_over_the_rail() {
        let mut bad = vec![];
        for (h, p) in both() {
            let v = Walk::of(&p.c).falls(1.4);
            let n = v.len();
            for ((x, y, z), deep) in v.into_iter().take(16) { bad.push(format!("in {} one steps off at {x} {y} {z} and falls {deep:.1} m ({n} such places)", name(h))); }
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
