//! PAPER MODEL of civ/own/mill.rs (architect's trial, not in the repository). Same kit, same names.
use bloom_core::civ::canvas::*;
use bloom_core::civ::mover::Motion;
use bloom_core::civ::own::kit::{v, Rect, Work};
use bloom_core::civ::style::*;
use bloom_core::noise::fbm2;
use bloom_core::rng::hash01;
use bloom_core::world::block::*;
use bloom_core::world::props::{p, DEFS};
use glam::Vec3;

pub struct Bay { pub n: u8, pub plot: Rect, pub dir: usize }
/// Everything that has to agree with everything else, for one of the two houses.
pub struct House {
    pub kuro: bool,
    pub w: i32,
    pub d: i32,
    /// the shaft, and the gallery round it (outer edge)
    pub sh: Rect,
    pub ring: Rect,
    /// the decks one works on, street first; the bridges in the foundry; its floor; the bottom of the fire
    pub decks: Vec<i32>,
    pub cats: Vec<i32>,
    pub hall: i32,
    pub bays: Vec<Bay>,
    /// the lanes of the two stairs
    pub a: Rect,
    pub b: Rect,
    pub hoist: Rect,
    pub riser: Rect,
    pub gullet: Rect,
    /// middle and half width of the furnace
    pub fire: (f32, f32, f32),
    pub lid: i32,
    /// where the android goes through the wall: the lane, and the hole behind it
    pub lane: Rect,
    pub hole: Rect,
}
pub fn metro() -> House {
    House {
        kuro: false, w: 33, d: 37, sh: (11, 13, 21, 25), ring: (9, 11, 23, 27),
        decks: vec![0, -7, -14, -21, -28], cats: vec![-34, -40], hall: -47,
        bays: vec![
            Bay { n: 1, plot: (8, 3, 14, 8), dir: S }, Bay { n: 2, plot: (20, 3, 26, 8), dir: S },
            Bay { n: 3, plot: (26, 11, 31, 17), dir: W }, Bay { n: 4, plot: (26, 19, 31, 25), dir: W },
            Bay { n: 5, plot: (19, 30, 25, 35), dir: N }, Bay { n: 6, plot: (10, 30, 16, 35), dir: N },
            Bay { n: 7, plot: (1, 21, 6, 27), dir: E }, Bay { n: 8, plot: (1, 11, 6, 17), dir: E },
        ],
        a: (1, 1, 2, 9), b: (30, 27, 31, 35), hoist: (28, 3, 31, 6), riser: (16, 6, 18, 8), gullet: (1, 18, 5, 20),
        fire: (5.0, 32.0, 4.0), lid: 16, lane: (10, 5, 12, 9), hole: (10, 11, 12, 12),
    }
}
pub fn kuro() -> House {
    House {
        kuro: true, w: 27, d: 33, sh: (9, 12, 17, 22), ring: (7, 10, 19, 24),
        decks: vec![0, -7, -14, -21, -28, -35], cats: vec![-41], hall: -47,
        bays: vec![
            Bay { n: 1, plot: (10, 2, 16, 7), dir: S }, Bay { n: 2, plot: (20, 7, 25, 13), dir: W }, Bay { n: 3, plot: (20, 15, 25, 21), dir: W },
            Bay { n: 4, plot: (10, 26, 16, 31), dir: N }, Bay { n: 5, plot: (1, 19, 6, 25), dir: E }, Bay { n: 6, plot: (1, 11, 6, 17), dir: E },
        ],
        a: (1, 1, 2, 9), b: (24, 23, 25, 31), hoist: (22, 3, 25, 5), riser: (7, 5, 8, 7), gullet: (7, 27, 8, 30),
        fire: (3.5, 29.5, 2.5), lid: 16, lane: (12, 4, 14, 8), hole: (12, 10, 14, 11),
    }
}
/// What it is all made of.
pub struct Skin { edge: Id, deck: Id, rib: Id, dark: Id, rail: Id, dado: [Id; 6], floor: [Id; 6], hall: Id, brick: Id }
pub fn skin(h: &House) -> Skin {
    if h.kuro {
        Skin { edge: GREEBLE_DARK, deck: CLAD_BLACK, rib: BIO_RIB, dark: BASALT, rail: BIO_GRATE, dado: [CLAD_BLACK, CLAD_BLACK, LACQUER_BLACK, BLACK_MARBLE, GREEBLE_DARK, BIO_PLATE], floor: [ASPHALT, BLACK_MARBLE, TILE_SLATE, BLACK_MARBLE, STEEL_DARK, STEEL_DARK], hall: BASALT, brick: BLACK_BRICK }
    } else {
        Skin { edge: RIVETED, deck: TREAD_PLATE, rib: BIO_RIB, dark: CONCRETE_DARK, rail: GRATE, dado: [BRICK_IVORY, BRICK_IVORY, GLAZED_WHITE, STEEL, BROWN_BRICK, BROWN_BRICK], floor: [CONCRETE_DARK, TILE_OCTAGON, TERRAZZO, TILE_SLATE, CONCRETE_DARK, CONCRETE_DARK], hall: CINDER, brick: DARK_BRICK }
    }
}
fn grow(q: Rect, n: i32) -> Rect { (q.0 - n, q.1 - n, q.2 + n, q.3 + n) }
fn within(q: Rect, x: i32, z: i32) -> bool { x >= q.0 && x <= q.2 && z >= q.1 && z <= q.3 }

// ---------------------------------------------------------------- the pieces

/// Everything under the street is cut out of one block of this, so that no cave comes in.
fn rock(k: &mut Work, h: &House, q: &Skin) {
    k.fill((0, h.hall - 5, 0), (h.w - 1, 0, h.d - 1), q.dark);
}
/// One deck: the air over it, its floor, the walls between the bays. The shaft comes afterwards.
fn deck(k: &mut Work, h: &House, q: &Skin, i: usize) {
    let f = h.decks[i];
    let all = (1, 1, h.w - 2, h.d - 2);
    k.hollow(all, f + 1, f + 6);
    let (ring, sh) = (h.ring, h.sh);
    k.floor(all, f, |x, z| if within(grow(sh, 1), x, z) { q.edge } else if within(ring, x, z) { q.deck } else { q.floor[i] });
    // the lining: tiles as high as a hose reaches, and dark over that
    for z in all.1..=all.3 { for x in all.0..=all.2 {
        if x == all.0 || x == all.2 || z == all.1 || z == all.3 {
            for y in f + 1..=f + 6 {
                let (ox, oz) = (if x == all.0 { -1 } else if x == all.2 { 1 } else { 0 }, if z == all.1 { -1 } else if z == all.3 { 1 } else { 0 });
                let m = if y <= f + 3 { q.dado[i] } else { q.dark };
                if ox != 0 { k.put(x + ox, y, z, m) }
                if oz != 0 { k.put(x, y, z + oz, m) }
            }
        }
    } }
}
fn wall(k: &mut Work, (x0, z0, x1, z1): Rect, f: i32, m: Id, over: Id) {
    k.fill((x0, f + 1, z0), (x1, f + 3, z1), m);
    k.fill((x0, f + 4, z0), (x1, f + 6, z1), over);
}
/// What parts one bay from the next, in both houses.
fn piers(k: &mut Work, h: &House, q: &Skin, i: usize) {
    let f = h.decks[i];
    let (m, o) = (q.dado[i], q.dark);
    let v: &[Rect] = if h.kuro {
        &[(3, 1, 3, 10), (1, 10, 6, 10), (6, 2, 6, 8), (9, 2, 9, 7), (17, 2, 17, 7), (20, 6, 25, 6), (20, 14, 25, 14), (20, 22, 25, 22), (23, 23, 23, 31), (17, 26, 17, 31), (18, 26, 19, 31), (9, 26, 9, 31), (1, 26, 6, 26), (6, 26, 6, 31), (7, 31, 8, 31), (7, 26, 8, 26), (1, 18, 6, 18)]
    } else {
        &[(3, 1, 3, 9), (1, 10, 6, 10), (6, 3, 7, 8), (15, 3, 15, 8), (19, 3, 19, 8), (27, 1, 27, 7), (27, 10, 31, 10), (26, 18, 31, 18), (26, 26, 31, 26), (29, 27, 29, 35), (26, 30, 26, 35), (17, 30, 18, 35), (9, 30, 9, 35), (1, 28, 6, 28), (28, 2, 31, 2), (32, 3, 32, 6)]
    };
    for r in v { wall(k, *r, f, m, o); }
    // a strip of warning along the foot of every bay's front
    for b in &h.bays {
        let r = b.plot;
        let e: Rect = match b.dir { S => (r.0, r.3, r.2, r.3), N => (r.0, r.1, r.2, r.1), W => (r.0, r.1, r.0, r.3), _ => (r.2, r.1, r.2, r.3) };
        k.floor(e, f, |_, _| HAZARD);
    }
}
/// The hole through all of it, four columns in its corners, and what runs down them.
fn shaft(k: &mut Work, h: &House, q: &Skin) {
    let s = h.sh;
    k.hollow(s, h.hall + 1, h.lid - 1);
    for (x, z) in [(s.0, s.1), (s.2, s.1), (s.2, s.3), (s.0, s.3)] {
        for y in h.hall + 1..h.lid {
            k.put(x, y, z, if (y - h.hall) % 7 == 0 { q.edge } else { q.rib });
        }
    }
    // under every deck the ribs come out of the columns and take hold of its edge
    for f in &h.decks {
        for (x, z, a, b) in [(s.0, s.1, 1, 1), (s.2, s.1, -1, 1), (s.2, s.3, -1, -1), (s.0, s.3, 1, -1)] {
            for t in 0..=2 {
                k.soft(x + a * t, f - 1, z - b, st(q.edge, shape::STAIR_TOP + if a > 0 { W } else { E } as u16));
                k.soft(x - a, f - 1, z + b * t, st(q.edge, shape::STAIR_TOP + if b > 0 { N } else { S } as u16));
            }
        }
    }
}
/// A stair in a well of its own: flights between the heights it is given, from the bottom up, one lane up and the other back.
fn well(k: &mut Work, lanes: Rect, from: usize, ys: &[i32], m: Id) {
    // (x of the first lane is on the left hand of whoever climbs)
    let (mut dir, mut x) = if from == N { (S, lanes.2) } else { (N, lanes.0) };
    let mut z = if from == N { lanes.1 } else { lanes.3 };
    for w in ys.windows(2) {
        let run = w[1] - w[0];
        k.switchback((x, z), dir, run, w[0], w[1], m, AIR);
        // a rail between the lanes, or they jump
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
    for w in ys.windows(2) { z += s * (w[1] - w[0] + 1); s = -s; v.push((w[1], z)); }
    v
}
pub fn heights(h: &House) -> Vec<i32> {
    let mut v = vec![h.hall];
    v.extend(h.cats.iter().rev());
    v.extend(h.decks.iter().rev());
    v
}
fn stairs(k: &mut Work, h: &House, q: &Skin) {
    let ys = heights(h);
    for (lanes, from, wx) in [(h.a, N, h.a.2 + 1), (h.b, S, h.b.0 - 1)] {
        // the well has walls of its own in the foundry
        let (y0, y1) = (h.hall + 1, *h.decks.last().unwrap());
        k.fill((lanes.0.min(wx), y0, (lanes.1 - 1).max(1)), (lanes.2.max(wx), y1, (lanes.3 + 1).min(h.d - 2)), q.brick);
        well(k, lanes, from, &ys, STEEL_DARK);
        for (y, z) in ends(lanes, from, &ys) {
            // two wide where there is a wall to put them in, and four high: whoever is three metres tall goes through
            let z2 = if from == N { if z == lanes.1 { z + 1 } else { z - 1 } } else if z == lanes.3 { z - 1 } else { z + 1 };
            for z in [z, z2] { k.fill((wx, y + 1, z), (wx, y + if y == 0 { 2 } else { 3 }, z), AIR); }
            k.put(wx, y, z, q.edge);
            k.put(wx, y, z2, q.edge);
        }
    }
}
fn voids(k: &mut Work, h: &House, q: &Skin) {
    // the hoist, right down
    let r = h.hoist;
    k.hollow(r, h.hall + 1, 0);
    // the riser for heads, from the hatch in the Intake down to the lowest deck
    let low = *h.decks.last().unwrap();
    k.hollow(h.riser, low + 1, 0);
    // the gullet: from the yard into the foundry, a box of riveted plate two metres wide inside
    let g = h.gullet;
    if h.kuro {
        k.hollow(g, low - 1, 0);
    } else {
        for y in low..=0 { for x in g.0..=g.2 {
            k.put(x, y, g.1, st(RIVETED, shape::PANEL + N as u16));
            k.put(x, y, g.1 + 1, AIR);
            k.put(x, y, g.3, st(RIVETED, shape::PANEL + S as u16));
        }
        for z in g.1..=g.3 { k.put(g.2 + 1, y, z, RIVETED); } }
        for f in &h.decks[1..] {
            // a grating to look into it by
            k.put(g.2 + 1, f + 2, g.1 + 1, GRATE);
            k.put(g.2 + 1, f + 3, g.1 + 1, GRATE);
        }
    }
}
/// The furnace goes up through every deck: brick in iron, warm to the hand, with holes to look in by.
fn furnace(k: &mut Work, h: &House, q: &Skin) {
    let (cx, cz, r) = h.fire;
    let top = if h.kuro { 34 } else { 38 };
    let body = |y: i32| -> f32 { if y <= 1 { r } else if y < 18 { r - 0.4 } else { let t = (y - 18) as f32 / (top - 18) as f32; r - 0.6 - 0.9 * t } };
    for y in h.hall + 1..=top {
        let b = body(y);
        for z in (cz - r - 1.0) as i32..=(cz + r + 1.0) as i32 { for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let q0 = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
            if q0 > b + 0.1 || x < 1 || z > h.d - 2 && y <= 0 { continue }
            let hoop = (y - h.hall) % 7 == 6;
            let n = hash01(17, &[x as i64, y as i64, z as i64]);
            let skin = q0 > b - 1.0;
            let m = if !skin { if y > 30 || y < h.hall + 9 { EMBER } else { q.brick } } else if hoop { q.edge } else if n < 0.05 && y < 0 { MAGMA } else if n < 0.22 { RUST_HEAVY } else if y > 0 { q.edge } else { q.brick };
            k.put(x, y, z, m);
        } }
    }
}
fn foundry(k: &mut Work, h: &House, q: &Skin) {
    let low = *h.decks.last().unwrap();
    let all = (1, 1, h.w - 2, h.d - 2);
    k.hollow(all, h.hall + 1, low - 1);
    k.floor(all, h.hall, |x, z| { let n = hash01(9, &[x as i64, z as i64]); if n < 0.12 { q.edge } else if n < 0.3 { ASH } else { q.hall } });
    for y in h.hall + 1..low {
        for (x, z) in (0..h.w).flat_map(|x| [(x, 0), (x, h.d - 1)]).chain((0..h.d).flat_map(|z| [(0, z), (h.w - 1, z)])) {
            let along = if z == 0 || z == h.d - 1 { x } else { z };
            // piers every five metres that go up into the slab, soot between them, a course of iron at the height of the bridges
            let m = if h.cats.contains(&y) { q.edge } else if along % 5 == 1 { if h.kuro { BIO_RIB } else { q.edge } } else if fbm2(8, along as f32 * 0.3, y as f32 * 0.2, 2) > 0.12 { BLACK_BRICK } else { q.brick };
            k.put(x, y, z, m);
        }
    }
    // girders under the slab, both ways, so that eighteen metres look like eighteen metres
    for z in (3..h.d - 2).step_by(6) { for x in 1..h.w - 1 { k.put(x, low - 1, z, st(q.edge, 0)); } }
}
/// Where the great machines stand: name, plot, how high at the most, which way they look.
pub fn great(h: &House) -> Vec<(&'static str, Rect, i32, usize)> {
    if h.kuro {
        vec![("jaws", (1, 11, 6, 17), 10, E), ("shredder", (1, 18, 6, 24), 10, E), ("heavy", (8, 1, 18, 7), 10, S), ("stacks", (20, 7, 25, 11), 6, W), ("cuber", (20, 12, 25, 16), 6, W), ("forge", (20, 17, 25, 22), 10, W), ("caster", (9, 27, 21, 31), 4, N)]
    } else {
        vec![("jaws", (1, 11, 8, 18), 13, E), ("shredder", (1, 20, 8, 27), 13, E), ("heavy", (11, 1, 21, 9), 12, S), ("stacks", (4, 1, 9, 8), 7, S), ("cuber", (25, 9, 31, 14), 6, W), ("forge", (24, 16, 31, 24), 14, W), ("caster", (16, 30, 26, 35), 5, N)]
    }
}
/// The bridges in the foundry: one round the mouths of the machines, a pulpit lower down.
fn bridges(k: &mut Work, h: &House, q: &Skin) {
    let y = h.cats[0];
    let r = h.ring;
    let m = |x: i32, z: i32| if (x + z) % 3 == 0 { st(GRATE, 0) } else { q.deck };
    let (a, b) = (h.a, h.b);
    let ring: Vec<Rect> = vec![(r.0, r.1, r.0 + 1, h.fire.1 as i32 - h.fire.2 as i32), (r.0, r.1, r.2, r.1 + 1), (r.2 - 1, r.1, r.2, r.3)];
    let arms: Vec<Rect> = if h.kuro { vec![(a.2 + 2, 1, a.2 + 3, 9), (a.2 + 2, 8, r.0 + 1, 9), (r.0, 9, r.0 + 1, 11), (r.2 - 1, r.3 - 1, b.0 - 2, r.3), (b.0 - 3, 24, b.0 - 2, 31)] } else { vec![(a.2 + 2, 2, a.2 + 3, 10), (a.2 + 2, 9, r.0 + 1, 10), (r.0, 9, r.0 + 1, 11), (r.2 - 1, r.3 - 1, b.0 - 2, r.3), (b.0 - 3, r.3 - 1, b.0 - 2, 35)] };
    for t in ring.iter().chain(&arms) { k.floor(*t, y, |x, z| m(x, z)); }
    if h.cats.len() > 1 {
        let y = h.cats[1];
        k.floor((22, 26, 28, 29), y, |x, z| m(x, z));
        k.floor((4, 8, 7, 10), y, |x, z| m(x, z));
    }
}
/// The fire under the shaft, and the ribs over it. What falls from above lies on them until somebody comes with a rake.
fn pit(k: &mut Work, h: &House, q: &Skin) {
    let s = h.sh;
    let r: Rect = (s.0 + 1, s.1 + 6, s.2 - 1, s.3 - 1);
    let f = h.hall;
    k.fill((r.0 - 1, f - 3, r.1 - 1), (r.2 + 1, f, r.3 + 1), q.edge);
    k.hollow(r, f - 2, f);
    k.floor(r, f - 3, |x, z| if hash01(4, &[x as i64, z as i64]) < 0.55 { EMBER } else { MAGMA });
    for x in r.0 - 1..=r.2 + 1 { for z in r.1 - 1..=r.3 + 1 { if x < r.0 || x > r.2 || z < r.1 || z > r.3 { k.put(x, f + 1, z, st(HAZARD, shape::SLAB)); } } }
    let (cx, cz) = ((r.0 + r.2 + 1) as f32 * 0.5, (r.1 + r.3 + 1) as f32 * 0.5);
    let (wx, wz) = ((r.2 - r.0 + 2) as f32 * 0.5, (r.3 - r.1 + 2) as f32 * 0.5);
    let bone = if h.kuro { BIO_PLATE } else { BIO_BONE };
    let n = 10;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
        let (dx, dz) = (a.sin() * wx * 1.12, a.cos() * wz * 1.12);
        k.curve(&[(v(cx + dx, f as f32 + 1.0, cz + dz), 0.42), (v(cx + dx, f as f32 + 2.6, cz + dz), 0.36), (v(cx + dx * 0.80, f as f32 + 4.2, cz + dz * 0.80), 0.34), (v(cx + dx * 0.40, f as f32 + 5.0, cz + dz * 0.40), 0.32)], bone);
    }
    // netting between the ribs
    for x in r.0 - 1..=r.2 + 1 { for z in r.1 - 1..=r.3 + 1 {
        let t = ((x as f32 + 0.5 - cx) / wx).hypot((z as f32 + 0.5 - cz) / wz);
        if t > 1.15 { continue }
        let y = f + 2 + (3.4 * (1.0 - t * t).max(0.0).sqrt()).round() as i32;
        k.soft(x, y, z, st(BIO_GRATE, shape::CEIL));
    } }
    // the table under the great hook
    k.fill(((s.0 + s.2) / 2 - 1, f + 1, s.1 + 1), ((s.0 + s.2) / 2 + 1, f + 1, s.1 + 3), st(HAZARD, shape::SLAB));
}
// ---------------------------------------------------------------- the street

/// Pale tiles gone brown (Meridian), or black that shines when it is wet (Kurogane).
fn tiled(k: &mut Work, h: &House, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32)) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let n = hash01(31, &[x as i64, y as i64, z as i64]);
        let drip = hash01(37, &[x as i64, z as i64]) < 0.16;
        let m = if h.kuro { if n < 0.86 { CLAD_BLACK } else { LACQUER_BLACK } } else if drip && y > y0 { DAMASK_FADED } else if y == y0 { TILE_SLATE } else if n < 0.62 { BRICK_IVORY } else if n < 0.9 { GLAZED_WHITE } else { TRAVERTINE };
        k.put(x, y, z, m);
    } } }
}
fn iron(k: &mut Work, h: &House, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32), step: i32) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let along = if x1 - x0 > z1 - z0 { x } else { z };
        let n = fbm2(5, along as f32 * 0.23, y as f32 * 0.11, 3);
        let m = if along % step == 0 { STEEL_DARK } else if h.kuro { if n > 0.3 { GREEBLE_DARK } else { CLAD_BLACK } } else if n > 0.22 { RUST_HEAVY } else if n > 0.08 { GREEBLE_RUST } else { RIVETED };
        k.put(x, y, z, m);
    } } }
}
fn chain_link(k: &mut Work, a: (i32, i32), b: (i32, i32), y1: i32, every: i32) {
    let along_x = a.1 == b.1;
    let n = if along_x { b.0 - a.0 } else { b.1 - a.1 };
    for i in 0..=n {
        let (x, z) = if along_x { (a.0 + i, a.1) } else { (a.0, a.1 + i) };
        for y in 1..=y1 { k.put(x, y, z, if i % every == 0 || i == n { st(STEEL_DARK, shape::POST) } else { st(BIO_GRATE, shape::PANE) }); }
        k.put(x, y1 + 1, z, st(CABLES, if along_x { shape::BEAM_X } else { shape::BEAM_Z }));
    }
}
/// What has been tipped against a wall (`machina::heap`).
fn heap(k: &mut Work, (x0, z0, x1, z1): Rect, high: i32, seed: u64) {
    let of = [GREEBLE_RUST, GREEBLE_DARK, RUST_PLATE, GREEBLE_RUST, RUST_HEAVY, GREEBLE_DARK, GREEBLE_RUST, STEEL_DARK];
    let step = |a: i32| (high - (a / 2) * ((high + 1) / 3).max(1)).max(0);
    for z in z0..=z1 { for x in x0..=x1 {
        let a = x - x0; let b = (z - z0).min(z1 - z);
        let rough = hash01(seed, &[x as i64, z as i64]);
        let half = step(a) * 2 - if b == 0 { 1 + (rough * 3.4) as i32 } else { 0 };
        for y in 1..=(half + 1) / 2 {
            let m = of[(hash01(seed, &[(x / 2) as i64, y as i64, (z / 2) as i64, 3]) * 8.0) as usize % 8];
            k.put(x, y, z, if y * 2 > half { st(m, shape::SLAB) } else { m });
        }
    } }
    for a in 0..2 { let y = step(a * 2) as f32 + 1.0; k.prop(p::PART_HEAP, x0 as f32 + a as f32 * 2.0 + 1.0, y, (z0 + z1 + 1) as f32 * 0.5 + if a == 1 { 1.0 } else { -0.6 }, a as f32); }
}
fn yard_ground(k: &mut Work, r: Rect) {
    k.floor(r, 0, |x, z| {
        let n = fbm2(77, x as f32 * 0.21, z as f32 * 0.21, 3) * 1.6;
        let g = hash01(7, &[x as i64, z as i64]);
        if n < -0.34 { MUD } else if n > 0.40 { CONCRETE_DARK } else if g < 0.09 { GRAVEL } else { ASPHALT }
    });
}
fn lights(k: &mut Work, (x0, z0, x1, z1): Rect, y: i32, (a, b): (i32, i32), lamp: Id) {
    for z in z0..=z1 { for x in x0..=x1 {
        if (x - x0) % a == a / 2 && (z - z0) % b == b / 2 && k.free(x, y - 1, z) && full_opaque(k.c.get(x, y, z)) { k.put(x, y - 1, z, st(lamp, shape::CEIL)); }
    } }
}
/// Between the pavement and the shaft: whoever comes in by the front.
fn intake(k: &mut Work, h: &House, q: &Skin) {
    let (x0, x1, z1) = if h.kuro { (6, 18, 9) } else { (9, 21, 10) };
    let (l, top) = (h.lane, if h.kuro { 26 } else { 11 });
    tiled(k, h, (x0, 1, 2), (x1, top, z1));
    k.hollow((x0 + 1, 3, x1 - 1, z1 - 1), 1, 5);
    k.floor((x0 + 1, 3, x1 - 1, z1 - 1), 0, |x, z| if within(l, x, z) { TREAD_PLATE } else if h.kuro { BLACK_MARBLE } else { TILE_OCTAGON });
    k.hollow((x0 + 1, 3, x1 - 1, z1 - 1), 7, 10);
    k.floor((x0 + 1, 3, x1 - 1, z1 - 1), 6, |_, _| if h.kuro { CLAD_BLACK } else { TILE_SLATE });
    // the front: a door for people, a wider one for what they bring, and frosted glass, so that nobody has to look in
    let d = if h.kuro { 9 } else { 14 };
    for x in x0 + 1..x1 {
        let lane = x >= l.0 && x <= l.2;
        for y in 1..=4 {
            let _ = lane; let s = if x == d + 1 { if y <= 2 { AIR } else { GLASS_FROST } } else if x == d { if y <= 2 { AIR } else { GLASS_FROST } } else if y == 1 || (x - x0) % 4 == 0 { continue } else { GLASS_FROST };
            k.put(x, y, 2, s);
        }
    }
    for x in [d, d + 1] { k.door(x, 1, 2, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE }); }
    for x in x0 + 2..x1 - 1 { if (x - x0) % 3 != 0 { k.put(x, 8, 2, if h.kuro { GLASS_DARK } else { GLASS }); k.put(x, 9, 2, if h.kuro { GLASS_DARK } else { GLASS }); } }
    // ---- the mouth in the back wall, and beside it the pane
    k.fill((l.0, 1, z1), (l.2, 3, z1), AIR);
    k.fill((l.0, 4, z1), (l.2, 4, z1), HAZARD);
    let g = if h.kuro { (l.0 - 3, l.0 - 2) } else { (l.2 + 2, l.2 + 4) };
    k.fill((g.0, 2, z1), (g.1, 3, z1), GLASS);
    // the scale: a plate in the lane and a dial on the wall over the street door
    k.floor((l.0, l.1, l.2, l.1 + 1), 0, |_, _| IRON);
    // rails that make a queue of a crowd
    let lx = if h.kuro { l.2 + 1 } else { l.2 + 1 };
    for z in 3..z1 { if z != 4 { k.put(lx, 1, z, st(WROUGHT, shape::PLATE + W as u16)); } }
    if h.kuro { for z in 3..z1 { if z != 4 { k.put(l.0 - 1, 1, z, st(WROUGHT, shape::PLATE + E as u16)); } } }
    // ---- the desk; the clerk's stair behind it; the hatch where heads are handed over
    let desk: &[(i32, i32)] = if h.kuro { &[(16, 6)] } else { &[(15, 7), (16, 7)] };
    for (x, z) in desk { k.bench(ST_COUNTER, *x, 1, *z, N); }
    let r = h.riser;
    k.floor((r.0, r.1, r.2, r.3), 0, |x, z| if z == r.3 { AIR } else { let _ = x; q.dark });
    if h.kuro { k.put(7, 1, 6, BIO_PLATE); k.put(8, 1, 6, BIO_PLATE); k.put(8, 1, 7, st(BARS, shape::PLATE + E as u16)); k.put(7, 1, 7, AIR); } else {
        for x in r.0..=r.2 { k.put(x, 1, r.3, st(BARS, shape::PLATE + N as u16)); }
        k.put(r.2 + 1, 1, r.3, st(q.edge, 0));
    }
    // up to the office
    if h.kuro { k.flight((17, 1, 8), N, 6, 1, STEEL_DARK, KEEP); } else { k.flight((20, 1, 9), N, 6, 1, STEEL_DARK, KEEP); }
    k.hem((x0 + 1, 3, x1 - 1, z1 - 1), 6, BARS);
    // the door that is not for them
    let s = if h.kuro { 16 } else { 19 };
    k.put(s, 1, z1, st(DOOR_STEEL, S as u16 | 16));
    k.put(s, 2, z1, st(DOOR_STEEL, S as u16 | 24));
    // ---- the office: from its back window one looks straight down
    k.bench(ST_DESK, x0 + 3, 7, 5, S);
    if h.kuro { k.bench(ST_TERMINAL, x0 + 6, 7, 6, S); }
    for x in x0 + 2..x1 - 1 { for y in 8..=9 { if (x - x0) % 4 != 0 { k.put(x, y, z1, GLASS); } } }
}
fn store(k: &mut Work, h: &House, q: &Skin) {
    let (x0, x1, z1) = if h.kuro { (18, 26, 13) } else { (21, 32, 13) };
    let top = if h.kuro { 26 } else { 9 };
    let back = if h.kuro { 9 } else { z1 };
    tiled(k, h, (x0, 1, 2), (x1, top, back));
    if h.kuro { tiled(k, h, (x0, 1, 9), (x1, 6, z1)); }
    k.hollow((x0 + 1, 3, x1 - 1, z1 - 1), 1, if h.kuro { 5 } else { 8 });
    k.floor((x0 + 1, 3, x1 - 1, z1 - 1), 0, |x, z| if h.kuro { BLACK_MARBLE } else if (x + z) % 2 == 0 { TERRAZZO } else { TILE_SLATE });
    k.hollow(h.hoist, 0, 0);
    // the window: what is for sale comes up into it out of the floor
    let hx = h.hoist;
    let dx = x0 + 2;
    for x in x0 + 1..x1 { for y in 1..=4 {
        let s = if x == dx { if y <= 2 { AIR } else { LED_WHITE } } else if y == 1 && x < hx.0 { continue } else { if x >= hx.0 { GLASS_SHOP } else { GLASS } };
        k.put(x, y, 2, s);
    } }
    k.door(dx, 1, 2, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE });
    let cz = 9;
    let v: &[i32] = if h.kuro { &[20, 21] } else { &[23, 24, 25] };
    for (i, x) in v.iter().enumerate() { k.bench(if i == 0 { ST_REGISTER } else { ST_COUNTER }, *x, 1, cz, N); }
    // the cage round the hoist
    if h.kuro { for z in hx.1..=hx.3 { for y in 1..=3 { k.put(hx.0, y, z, st(BARS, shape::PLATE + W as u16)); } } }
    else { for x in hx.0..=hx.2 { for y in 1..=3 { k.put(x, y, hx.3 + 1, st(BARS, shape::PLATE + N as u16)); } } for z in hx.1..=hx.3 { for y in 1..=3 { k.put(hx.0 - 1, y, z, st(BARS, shape::PLATE + E as u16)); } } }
    let s = if h.kuro { 19 } else { 26 };
    k.put(s, 1, z1, st(DOOR_STEEL, S as u16 | 16));
    k.put(s, 2, z1, st(DOOR_STEEL, S as u16 | 24));
    let _ = q;
}
/// The hall over the shaft: black, closed, and nothing in it but the edge.
fn hall(k: &mut Work, h: &House, q: &Skin) {
    let (r, lid) = (h.ring, h.lid);
    let (x0, z0, x1, z1) = (r.0 - 1, r.1 - 1, h.w - 1, h.d - 1);
    k.floor((x0, z0, x1, z1), 0, |x, z| if within(grow(h.sh, 1), x, z) { q.edge } else if within(r, x, z) { TREAD_PLATE } else { q.dark });
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, lid - 1);
    iron(k, h, (x0, 1, z0), (x0, lid + 1, z1), 4);
    iron(k, h, (x1, 1, z0), (x1, lid + 1, z1), 4);
    iron(k, h, (x0, 1, z1), (x1, lid + 1, z1), 4);
    iron(k, h, (x0, 1, z0), (x1, lid + 1, z0), 4);
    k.floor((x0, z0, x1, z1), lid, |_, _| q.dark);
}
fn behind(k: &mut Work, h: &House, q: &Skin) {
    // what is behind the shop, and what gives the light
    let (r, lid) = (h.ring, h.lid);
    if h.kuro {
        iron(k, h, (20, 1, 13), (20, 6, 22), 4);
        k.floor((20, 13, 25, 22), 6, |_, _| q.dark);
        k.hollow((21, 14, 25, 21), 1, 5);
        wall(k, (20, 22, 25, 22), 0, CLAD_BLACK, CLAD_BLACK);
        k.bench(ST_WORKBENCH, 23, 1, 16, S); k.bench(ST_WORKBENCH, 23, 1, 19, S);
        k.put(20, 1, 20, st(DOOR_STEEL, W as u16 | 16)); k.put(20, 2, 20, st(DOOR_STEEL, W as u16 | 24));
        k.bench(ST_GENERATOR, 13, 1, 29, N);
    } else {
        iron(k, h, (24, 1, 13), (24, 6, 26), 4);
        k.floor((24, 13, 31, 26), 6, |_, _| q.dark);
        k.hollow((25, 14, 31, 25), 1, 5);
        wall(k, (24, 26, 31, 26), 0, BRICK_IVORY, CONCRETE_DARK);
        k.bench(ST_WORKBENCH, 28, 1, 17, S); k.bench(ST_WORKBENCH, 28, 1, 22, S);
        k.put(24, 1, 24, st(DOOR_STEEL, W as u16 | 16)); k.put(24, 2, 24, st(DOOR_STEEL, W as u16 | 24));
        k.bench(ST_GENERATOR, 19, 1, 33, N);
    }
    let _ = (r, lid);
}
fn yard(k: &mut Work, h: &House, q: &Skin) {
    let x1 = h.ring.0 - 2;
    let (zf, g) = (h.fire.1 - h.fire.2, h.gullet);
    let z1 = zf as i32 - 1;
    k.fill((0, 1, 2), (x1, 40, z1), AIR);
    yard_ground(k, (0, 2, x1, z1));
    let high = if h.kuro { 8 } else { 5 };
    let gate = if h.kuro { 4 } else { 5 };
    chain_link(k, (0, 2), (gate - 1, 2), high, 4);
    k.post(gate - 1, 2, 1, high + 1, STEEL_DARK);
    if !h.kuro { k.post(8, 2, 1, high + 1, STEEL_DARK); }
    k.floor((gate, 2, x1, 2), 0, |_, _| HAZARD);
    // the wall to the neighbour
    for z in 2..=z1 { for y in 1..=4 { k.put(0, y, z, if h.kuro { BASALT } else { CRACKED_BRICK }); } if z % 4 == 2 { k.put(0, 5, z, st(STEEL_DARK, shape::POST)); } }
    // the head of the staff stair, and whoever watches it
    let a = h.a;
    let e = if h.kuro { 3 } else { 4 };
    for y in 1..=4 { for z in 4..=10 { for x in 0..=e { if x == 0 || x == e || z == 4 || z == 10 { tiled(k, h, (x, y, z), (x, y, z)); } } } }
    k.floor((0, 4, e, 10), 5, |_, _| if h.kuro { CLAD_BLACK } else { TILE_SLATE });
    k.hollow((1, 5, e - 1, 9), 1, 4);
    k.floor((1, 5, e - 1, 9), 0, |x, z| if x <= a.2 && z < 9 { AIR } else { q.edge });
    k.door(e, 1, 9, E, DOOR_STEEL);
    k.put(e, 1, 9, st(DOOR_STEEL, E as u16 | 16)); k.put(e, 2, 9, st(DOOR_STEEL, E as u16 | 24));
    if !h.kuro { k.bench(ST_GUARD, 3, 1, 5, N); k.put(3, 2, 4, GLASS); k.put(3, 3, 4, GLASS); k.put(4, 2, 5, GLASS); k.put(4, 2, 6, GLASS); }
    // ---- what has come in, and the hole it goes down
    if !h.kuro {
        k.hollow((1, g.1, 5, g.3), 0, 0);
        k.floor((1, 18, 5, 20), 0, |x, z| if z == 19 && x <= 4 { AIR } else { GRATE });
        for x in 1..=5 { k.put(x, 0, 17, HAZARD); k.put(x, 0, 21, HAZARD); }
        k.floor((0, 17, 6, 21), 6, |_, z| if z % 2 == 0 { CORRUGATED_RUST } else { RUST_PLATE });
        for (x, z) in [(6, 17), (6, 21)] { k.post(x, z, 1, 5, st(STEEL_DARK, 0)); }
        heap(k, (1, 22, 6, 27), 5, 11);
        heap(k, (1, 11, 6, 13), 3, 12);
    } else {
        heap(k, (1, 18, 5, 24), 6, 11);
    }
}
/// Over the roofs: the lid with its louvres, the winch house, the beam over the yard, the tower, silos, stacks, pipes.
fn above(k: &mut Work, h: &House, q: &Skin) {
    let (s, r, lid) = (h.sh, h.ring, h.lid);
    // louvres: slits that look sideways, so that no sky falls down the shaft
    let (x0, x1, z0, z1) = (r.0 + 1, r.2 - 1, r.1 + 1, r.3 - 1);
    for (i, z) in (s.1..=s.3 - 1).step_by(4).enumerate() {
        let _ = i;
        k.hollow((s.0 + 1, z, s.2 - 1, z + 1), lid, lid + 1);
        for y in lid + 1..=lid + 2 { for x in s.0..=s.2 { for zz in [z - 1, z + 2] { k.put(x, y, zz, st(q.edge, shape::SLAB_TOP)); } } for zz in z - 1..=z + 2 { k.put(s.0, y, zz, q.edge); k.put(s.2, y, zz, q.edge); } }
        k.floor((s.0, z - 1, s.2, z + 2), lid + 3, |_, _| q.edge);
        for x in (s.0 + 2..s.2).step_by(3) { k.put(x, lid + 1, z, EMBER); }
    }
    let _ = (x0, x1, z0, z1);
    // the winch house stands across them
    let (cx, cz) = ((s.0 + s.2) / 2, (s.1 + s.3) / 2);
    iron(k, h, (cx - 3, lid + 4, cz - 4), (cx + 3, lid + 8, cz + 4), 3);
    k.hollow((cx - 2, cz - 3, cx + 2, cz + 3), lid + 4, lid + 7);
    for x in cx - 2..=cx + 2 { k.put(x, lid + 6, cz - 4, if x % 2 == 0 { GLASS_AMBER } else { STEEL_DARK }); }
    k.gear(v(cx as f32 + 0.5, lid as f32 + 7.5, cz as f32 - 4.7), 3, 2, 0.03, RUST_HEAVY, STEEL_DARK);
    // ---- the beam the great hook runs on
    let bz = s.1 + 3;
    for z in [bz - 1, bz + 1] { for x in 1..=s.2 { k.put(x, lid - 2, z, st(STEEL_DARK, 0)); k.put(x, lid - 1, z, st(q.edge, shape::BEAM_X)); } }
    let wx = r.0 - 1;
    k.fill((wx, lid - 7, bz - 2), (wx, lid - 1, bz + 2), AIR);
    for z in [bz - 1, bz + 1] { k.put(wx, lid - 2, z, STEEL_DARK); k.post(1, z, 1, lid - 3, st(STEEL_DARK, 0)); k.strut((1, lid - 7, z), (4, lid - 3, z), STEEL_DARK); }
    // ---- the tower
    let (fx, fz, fr) = h.fire;
    let top = if h.kuro { 34 } else { 38 };
    k.disc(fx - 0.5, fz - 0.5, fr + 1.0, top - 6, st(GRATE, 0));
    for i in 0..8 { let a = i as f32 / 8.0 * std::f32::consts::TAU; let (x, z) = ((fx - 0.5 + a.sin() * (fr + 0.8)).round() as i32, (fz - 0.5 - a.cos() * (fr + 0.8)).round() as i32); k.put(x, top - 5, z, st(STEEL_DARK, shape::POST)); k.put(x, top - 4, z, if i % 2 == 0 { NEON_RED } else { st(STEEL_DARK, shape::POST) }); }
    k.disc(fx - 0.5, fz - 0.5, (fr - 2.0).max(1.0), top, EMBER);
    k.disc(fx - 0.5, fz - 0.5, (fr - 2.0).max(1.0), top + 1, FIRE);
    k.flame(v(fx, top as f32 + 2.0, fz), 2);
    k.smoke(fx as i32, top + 5, fz as i32);
    if !h.kuro {
        // four uptakes like the fingers of a hand that has shut round the fire, and one pipe down from where they meet
        for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            k.curve(&[(v(fx + a * 2.4, 34.0, fz + b * 2.4), 0.7), (v(fx + a * 3.0, 39.0, fz + b * 2.6), 0.7), (v(fx + a * 2.0, 43.0, fz + b * 1.8), 0.7), (v(fx, 45.0, fz), 0.8)], RIVETED);
        }
        k.curve(&[(v(fx, 45.0, fz), 0.9), (v(fx + 5.0, 45.5, fz - 1.0), 1.0), (v(14.0, 37.0, 31.0), 1.1), (v(21.0, 25.0, 31.5), 1.1), (v(23.5, 23.0, 31.5), 1.1)], RIVETED);
        for (x, z, y1) in [(24.0f32, 32.0f32, 30i32), (29.0, 32.0, 27)] {
            for y in 17..=y1 { k.disc(x, z, 2.2, y, if y % 5 == 0 { STEEL_DARK } else { let n = hash01(3, &[y as i64, x as i64]); if n < 0.3 { RUST_HEAVY } else { CORTEN } }); }
            k.dome(x, y1 + 1, z, 2.4, 3, RIVETED, Some(st(STEEL_DARK, shape::THIN)));
        }
        for (i, (x, z)) in [(30, 15), (30, 19), (30, 23)].into_iter().enumerate() {
            let y1 = 31 + i as i32 * 7;
            k.fill((x - 1, 17, z - 1), (x + 1, 19, z + 1), STEEL_DARK);
            k.fill((x, 20, z), (x, y1, z), st(RUST_HEAVY, shape::WALL));
            for y in (22..y1).step_by(6) { k.put(x, y, z, STEEL_DARK); }
            k.put(x, y1 + 1, z, EMBER);
            k.flame(v(x as f32 + 0.5, y1 as f32 + 2.0, z as f32 + 0.5), 1);
        }
        // a main as thick as a man along the face of the hall, and down to the pavement beside the shop: it is warm in winter
        k.curve(&[(v(29.0, 21.0, 29.5), 0.9), (v(28.5, 20.0, 16.0), 0.9), (v(27.0, 15.0, 11.5), 0.9), (v(12.0, 14.0, 9.4), 0.9), (v(9.4, 12.0, 9.0), 0.9)], RUST_HEAVY);
        k.curve(&[(v(21.5, 14.5, 10.5), 0.8), (v(21.5, 13.0, 3.0), 0.8), (v(21.5, 6.0, 1.4), 0.8), (v(21.5, 0.5, 1.4), 0.8)], RUST_HEAVY);
    } else {
        for (i, x) in [20, 22, 24].into_iter().enumerate() {
            let y1 = 33 + i as i32 * 5;
            k.fill((x, 27, 6), (x, y1, 6), st(STEEL_DARK, shape::WALL));
            k.put(x, y1 + 1, 6, EMBER);
            k.flame(v(x as f32 + 0.5, y1 as f32 + 2.0, 6.5), 1);
        }
        // hoses down the front of it, like wet hair
        for x in [7, 8, 11, 17, 19] { let to = 5 + (hash01(2, &[x as i64]) * 6.0) as i32; for y in to..=26 { k.put(x, y, 1, st(BIO_CONDUIT, shape::PANEL + S as u16)); } }
        for (x, m) in [(10, NEON_BAR_PINK), (16, NEON_BAR_CYAN)] { for y in 6..=25 { k.put(x, y, 1, st(m, shape::PLATE + S as u16)); } }
    }
}
/// Lights that never go out, deck by deck.
fn lamps(k: &mut Work, h: &House) {
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        for b in &h.bays {
            let r = b.plot;
            let (cx, cz) = ((r.0 + r.2) / 2, (r.1 + r.3) / 2);
            let (x, z) = match b.dir { S => (cx, r.3 - 1), N => (cx, r.1 + 1), W => (r.0 + 1, cz), _ => (r.2 - 1, cz) };
            if let Some(m) = bay_lamp(h, i, b.n) { k.put(x, f + 6, z, st(m, shape::CEIL)); }
        }
    }
}
/// What burns over a bay, if anybody works there: deck, bay.
fn bay_lamp(h: &House, deck: usize, bay: u8) -> Option<Id> {
    let _ = h;
    Some(match (deck, bay) { (1, 6) | (2, 6) | (3, 8) | (3, 7) | (4, 6) => return None, (1, _) => LAMP_WARM, (2, 1) => NEON_RED, (2, _) => LAMP_TUBE, (3, _) => LED_BLUE, _ => LAMP_WARM })
}
fn rails(k: &mut Work, h: &House, q: &Skin) {
    for f in h.decks.iter().chain(&h.cats) {
        k.hem((1, 1, h.w - 2, h.d - 2), *f, q.rail);
        k.hem(grow(h.hoist, 2), *f, BARS);
    }
}
pub fn draw(k: &mut Work, h: &House) {
    let q = skin(h);
    k.sheet(60, 52);
    rock(k, h, &q);
    foundry(k, h, &q);
    for i in 0..h.decks.len() { if i > 0 { deck(k, h, &q, i); piers(k, h, &q, i); } }
    k.floor((0, 0, h.w - 1, h.d - 1), 0, |x, z| if z < 2 { if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK } } else { q.dark });
    hall(k, h, &q);
    voids(k, h, &q);
    stairs(k, h, &q);
    shaft(k, h, &q);
    intake(k, h, &q);
    store(k, h, &q);
    behind(k, h, &q);
    yard(k, h, &q);
    furnace(k, h, &q);
    pit(k, h, &q);
    bridges(k, h, &q);
    k.floor((0, 0, h.w - 1, 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK });
    // the hole behind the mouth
    k.hollow(h.hole, 0, 0);
    above(k, h, &q);
    rails(k, h, &q);
    lamps(k, h);
    k.entry(h.lane.2 + 3, 0);
}

// ---------------------------------------------------------------- the ways

pub struct Way { pub name: String, pub pts: Vec<Vec3>, pub round: f32, pub closed: bool }
/// Rail over the deck (from the block of the floor), and how far it stands off the edge of the shaft.
pub const RAIL: f32 = 6.0;
pub const OFF: f32 = 0.9;
/// How far in front of a station's middle they wait.
pub const PORT: f32 = 3.5;
/// The course of the Line round the shaft, from where it meets the loop of every deck: metres along it (clockwise from above) to a place.
pub fn course(h: &House) -> (f32, impl Fn(f32) -> (f32, f32)) {
    let (x0, z0, x1, z1) = (h.sh.0 as f32 + OFF, h.sh.1 as f32 + OFF, h.sh.2 as f32 + 1.0 - OFF, h.sh.3 as f32 + 1.0 - OFF);
    let r = if h.kuro { 1.6 } else { 2.0 };
    let start = x0 + r + 1.6;
    let (a, b) = (x1 - x0 - 2.0 * r, z1 - z0 - 2.0 * r);
    let q = r * std::f32::consts::FRAC_PI_2;
    let l = 2.0 * (a + b) + 4.0 * q;
    (l, move |s: f32| {
        let mut s = s.rem_euclid(l);
        let first = start - (x0 + r);
        if s < first { return (start - s, z1) }
        s -= first;
        let arc = |s: f32, cx: f32, cz: f32, from: f32| { let t = from + s / r; (cx + t.cos() * r, cz + t.sin() * r) };
        use std::f32::consts::FRAC_PI_2 as H;
        // (z grows southwards: clockwise from above is growing angle)
        if s < q { return arc(s, x0 + r, z1 - r, H) }
        s -= q; if s < b { return (x0, z1 - r - s) }
        s -= b; if s < q { return arc(s, x0 + r, z0 + r, 2.0 * H) }
        s -= q; if s < a { return (x0 + r + s, z0) }
        s -= a; if s < q { return arc(s, x1 - r, z0 + r, 3.0 * H) }
        s -= q; if s < b { return (x1, z0 + r + s) }
        s -= b; if s < q { return arc(s, x1 - r, z1 - r, 0.0) }
        s -= q; (x1 - r - s, z1)
    })
}
/// The middle of a station (0.25 off the wall, 5.5 deep), and which way is in.
pub fn middle(b: &Bay) -> (f32, f32, (f32, f32)) {
    let r = b.plot;
    let (cx, cz) = ((r.0 + r.2 + 1) as f32 * 0.5, (r.1 + r.3 + 1) as f32 * 0.5);
    match b.dir { S => (cx, r.1 as f32 + 3.0, (0.0, -1.0)), N => (cx, r.3 as f32 + 1.0 - 3.0, (0.0, 1.0)), W => (r.2 as f32 + 1.0 - 3.0, cz, (1.0, 0.0)), _ => (r.0 as f32 + 3.0, cz, (-1.0, 0.0)) }
}
pub fn ways(h: &House) -> Vec<Way> {
    let mut v: Vec<Way> = vec![];
    let (l, at) = course(h);
    let n = h.decks.len() as f32 - 2.0;
    let first = h.decks[1] as f32 + RAIL;
    let step = l / 48.0;
    let path = |a: f32, b: f32, dy: f32| -> Vec<Vec3> { let k = ((b - a).abs() / step).ceil() as i32; (0..=k).map(|i| { let s = a + (b - a) * i as f32 / k as f32; let (x, z) = at(s); Vec3::new(x, first - 7.0 * s / l + dy, z) }).collect() };
    v.push(Way { name: "down".into(), pts: path(0.0, (n + 1.0) * l, 0.0), round: 0.3, closed: false });
    v.push(Way { name: "up".into(), pts: path((n + 0.5) * l, -1.5 * l, -3.5), round: 0.3, closed: false });
    let r = h.ring;
    let c = (r.0 as f32 + 1.0, r.1 as f32 + 1.0, r.2 as f32, r.3 as f32);
    for (i, f) in h.decks.iter().enumerate().skip(1) {
        if i == 3 && !h.kuro || i == 3 && h.kuro { continue }
        let y = *f as f32 + RAIL;
        let zn = if i == 1 { c.1 - 2.5 } else { c.1 };
        v.push(Way { name: format!("loop {f}"), pts: vec![Vec3::new(c.0, y, c.3), Vec3::new(c.0, y, zn), Vec3::new(c.2, y, zn), Vec3::new(c.2, y, c.3)], round: 1.5, closed: true });
        for b in &h.bays {
            let (mx, mz, (ix, iz)) = middle(b);
            let p = |a: f32, d: f32| Vec3::new(mx - ix * d + iz.abs() * a, y, mz - iz * d + ix.abs() * a);
            v.push(Way { name: format!("spur {f} {}", b.n), pts: vec![p(0.0, PORT), p(0.0, -0.1)], round: 0.0, closed: false });
        }
    }
    v
}
