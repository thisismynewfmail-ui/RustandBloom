//! What stands in the works and is no machine: the racks with heads in them, first of all, because whoever is in one is remembered by its number; the desk of every station; frames of pegs, shelves with
//! what was in people's pockets, benches on which the staff mend one another, somewhere to sit and wait for one's turn.
//!
//! The order in [`heads`] is for ever: new ones go to the end of it. `Layout::racks` has the same places in the same order, the wall of the librarian first, as her own table has them
//! (`bloom_mill::station::vault::racks`).

use super::course::{Layout, Machine};
use super::numbers::*;
use super::street::gullet;
use crate::civ::canvas::KEEP;
use crate::civ::own::kit::Work;
use crate::world::block::{E, N, S, W};
use crate::world::props::{p, DEFS};
use bloom_mill::station::vault;
use glam::{Affine3A, Vec3};

/// From one tier of racks to the one on top of it.
const TIER: f32 = 2.19;

/// Every rack for heads there is in a house: its middle on the floor, and which way it looks. The wall of the librarian, the shop, the hatch where heads come in that come alone, and (Meridian) the
/// corner where they are read to.
pub fn racks(h: &House, machines: &[Machine]) -> Vec<(Vec3, usize)> {
    let mut v = vec![];
    if let Some(m) = machines.iter().find(|m| m.id == "vault") { v.extend(vault::racks(&m.spec).into_iter().map(|q| (m.at.transform_point3(q), m.dir))); }
    // (x, the floor one stands on, z; which way; how many on top of one another)
    let list: &[(f32, f32, f32, usize, i32)] = if h.kuro {
        &[(19.33, 1.0, 4.35, E, 3), (19.33, 1.0, 6.46, E, 3), (20.3, 1.0, 11.67, N, 3), (22.4, 1.0, 11.67, N, 3), (11.0, -20.0, 2.33, S, 1), (13.1, -20.0, 2.33, S, 1), (15.2, -20.0, 2.33, S, 1)]
    } else {
        &[(22.33, 1.0, 4.35, E, 3), (22.33, 1.0, 6.46, E, 3), (23.3, 1.0, 11.67, N, 2), (25.4, 1.0, 11.67, N, 3), (27.5, 1.0, 11.67, N, 3), (11.2, -20.0, 3.33, S, 1), (13.3, -20.0, 3.33, S, 1), (11.4, -20.0, 35.67, N, 2), (13.5, -20.0, 35.67, N, 2), (15.6, -20.0, 35.67, N, 2)]
    };
    for (x, y, z, dir, n) in list { for i in 0..*n { v.push((Vec3::new(*x, y + i as f32 * TIER, *z), *dir)); } }
    v
}
/// The frames of pegs of the bay where arms and legs are kept: three at the back wall, two at either side, and between those and the wall a gap for the belts.
pub fn frames(m: &Machine) -> Vec<(Vec3, usize)> {
    let turn = |d: usize| (m.dir + d) % 4;
    let mut v = vec![];
    for x in [-2.09f32, 0.0, 2.09] { v.push((m.spot([x, 0.0, 2.72]), m.dir)); }
    for z in [0.15f32, -1.95] { v.push((m.spot([3.24, 0.0, z]), turn(3))); v.push((m.spot([-3.24, 0.0, z]), turn(1))); }
    v
}
/// The peg a limb hangs from, one after the other: its root, and which way its front looks (to -z).
pub fn pegs(m: &Machine) -> Vec<Affine3A> {
    use crate::world::goods::mill::PEGS;
    frames(m).into_iter().flat_map(|(at, dir)| { let f = stands((at.x, at.z), at.y, dir); PEGS.iter().map(move |q| f * Affine3A::from_translation(Vec3::from(*q) / 32.0)) }).collect()
}
/// Where the cubes lie that have been sent up into the yard: the middle of each. The first of them right behind the wire, on top of one another, and whoever is on the outside of them looks into the street; the
/// rest by the hole, where they are let down.
pub fn cubes(h: &House) -> Vec<Vec3> {
    let g = gullet(h);
    let (n, x) = if h.kuro { (2, 1.46f32) } else { (3, 1.46) };
    let fence = (0..12).map(|i| Vec3::new(x + (i % n) as f32 * 0.87, 1.37 + (i / n) as f32 * 0.74, 3.02));
    let hole = (0..12).map(|i| Vec3::new(1.46 + (i % 4) as f32 * 0.87, 1.37 + (i / 4) as f32 * 0.74, g.3 as f32 + 1.62));
    fence.chain(hole).collect()
}

fn put(k: &mut Work, what: u16, (x, y, z): (f32, f32, f32), dir: usize) {
    k.prop(what, x, y, z, dir as f32);
}
/// Side by side along a wall, their backs to it: from a corner on, to the left hand of whoever looks at them.
fn row(k: &mut Work, what: &[u16], (x, z): (f32, f32), y: f32, face: usize, gap: f32) {
    let mut q = 0.0;
    for t in what {
        let [w, _, d] = DEFS[*t as usize].size.map(|v| v / 32.0);
        let (a, b) = (q + w * 0.5, d * 0.5 + 0.04);
        let (px, pz) = match face { N => (x + a, z - b), S => (x + a, z + b), E => (x + b, z + a), _ => (x - b, z + a) };
        k.prop(*t, px, y, pz, face as f32);
        q += w + gap;
    }
}

/// Whatever has a place for a head, before anything else is set down.
pub(super) fn heads(k: &mut Work, h: &House, l: &Layout) {
    for (at, dir) in racks(h, &l.machines) { put(k, p::HEAD_SHELF, (at.x, at.y, at.z), dir); }
    if h.kuro {
        put(k, p::HEAD_TILL, (22.6, 1.0, 9.45), N);
        put(k, p::HEAD_CRADLE, (15.4, 7.0, 6.9), N);
        put(k, p::HEAD_SIGNAL, (3.4, 1.0, 3.3), N);
        put(k, p::HEAD_HEAP, (4.3, 1.0, 20.0), E);
    } else {
        put(k, p::HEAD_TILL, (26.7, 1.0, 9.45), N);
        put(k, p::HEAD_CRADLE, (17.0, 7.0, 6.9), N);
        put(k, p::HEAD_SIGNAL, (4.4, 1.0, 3.3), N);
        put(k, p::HEAD_HEAP, (5.1, 1.0, 20.2), E);
        put(k, p::HEAD_CRADLE, (16.3, -20.0, 32.0), W);
    }
}

/// All the rest of it.
pub(super) fn furnish(k: &mut Work, h: &House, l: &Layout) {
    // ---- a desk to every station
    for m in l.machines.iter().filter(|m| !m.make.is_empty()) {
        let at = m.desk();
        let look = m.desk.transform_vector3(Vec3::NEG_Z);
        let dir = if look.z < -0.7 { N } else if look.x > 0.7 { E } else if look.z > 0.7 { S } else { W };
        put(k, p::WORKS_DESK, (at.x, at.y, at.z), dir);
    }
    if let Some(m) = l.machine("pegs") { for (at, dir) in frames(m) { put(k, p::PEG_FRAME, (at.x, at.y, at.z), dir); } }
    if h.kuro { black(k) } else { municipal(k) }
}
/// It has all stood there for as long as the house: only what somebody's head is in, and the desks of the stations, are somebody else's work (`world/goods/aged.rs`).
pub(super) fn worn(k: &mut Work, h: &House) {
    use crate::world::block::{fast, id, meta, st, Kind};
    use crate::world::{berths, goods::aged::WORN};
    for q in k.c.props.iter_mut().filter(|q| q.tier < WORN && q.kind != p::WORKS_DESK && berths::sockets(q.kind) == 0) {
        let (lo, hi) = DEFS[q.kind as usize].tier;
        q.tier = WORN + 1u8.clamp(lo, hi);
    }
    for y in 1..=14 { for z in 0..h.d { for x in 0..h.w {
        let s = k.c.get(x, y, z);
        if s != KEEP && fast()[id(s) as usize].kind == Kind::Model { k.put(x, y, z, st(id(s), meta(s) & 3 | (10 + h.kuro as u16) << 2)); }
    } } }
}
fn municipal(k: &mut Work) {
    // ================ the Intake: a rail for whoever waits, the list of prices, a bench, a clock
    for x in [14.7, 16.0] { put(k, p::ROPE_POST, (x, 1.0, 3.4), S); }
    put(k, p::PRICE_LIST, (15.6, 2.0, 7.93), N);
    put(k, p::CLOCK, (18.6, 3.3, 7.92), N);
    put(k, p::BENCH, (20.7, 1.0, 4.0), W);
    put(k, p::TRASH, (16.4, 1.0, 3.35), S);
    put(k, p::DOOR_BOARD, (19.5, 2.4, 1.95), N);
    k.place("intake", (14, 3, 20, 7), 1);
    // ================ the shop
    row(k, &[p::ARM_RACK, p::LEG_RACK], (32.0, 7.1), 1.0, W, 0.05);
    put(k, p::TRUNK_RAIL, (25.8, 1.0, 3.55), N);
    put(k, p::PART_SCALE, (22.75, 1.0, 8.3), E);
    put(k, p::WANTED_BOARD, (29.6, 1.0, 7.25), S);
    put(k, p::HAND_BOARD, (31.88, 3.7, 8.2), W);
    put(k, p::FACE_BOARD, (31.88, 3.7, 10.2), W);
    put(k, p::CLOCK, (27.6, 3.4, 3.12), S);
    k.place("partshop", (22, 3, 31, 11), 1);
    // ================ the yard: what has been tipped there, and what is to go down the hole
    for (x, z, d) in [(5.0, 13.2, E), (5.0, 15.4, W), (4.9, 17.7, E)] { put(k, p::PART_HEAP, (x, 1.0, z), d); }
    put(k, p::PART_HEAP, (2.4, 1.0, 20.9), N);
    for x in [1.7, 2.7] { put(k, p::BARREL, (x, 1.0, 11.4), N); }
    put(k, p::PART_BIN, (4.4, 1.0, 11.4), S);
    k.place("scrapyard", (5, 3, 7, 21), 1);
    // ================ over the Intake
    row(k, &[p::FILES, p::FILES, p::FILES, p::FILES], (10.0, 3.2), 7.0, E, 0.03);
    put(k, p::COAT_RACK, (19.4, 7.0, 3.4), S);
    put(k, p::CHAIR, (12.5, 7.0, 6.5), N);
    put(k, p::CLOCK, (20.9, 8.6, 5.5), W);
    k.place("office", (10, 3, 20, 7), 7);
    // ================ behind the shop, at the edge
    put(k, p::CONVEYOR, (26.4, 1.0, 19.0), E);
    put(k, p::ASSEMBLY_BENCH, (27.2, 1.0, 15.2), N);
    row(k, &[p::PART_BIN, p::PART_BIN, p::PART_BIN], (25.6, 13.0), 1.0, S, 0.25);
    put(k, p::TOOL_TROLLEY, (29.0, 1.0, 17.0), W);
    put(k, p::OIL_PUMP, (31.3, 1.0, 24.4), W);
    row(k, &[p::LOCKER, p::LOCKER, p::LOCKER, p::LOCKER], (32.0, 25.6), 1.0, W, 0.02);
    put(k, p::CLOCK, (31.9, 3.4, 20.0), W);
    k.place("partsorting", (24, 13, 31, 25), 1);
    // ================ -7: shelves with what was in their pockets, and the staff's own things
    row(k, &[p::BELONGINGS, p::BELONGINGS, p::BELONGINGS, p::BELONGINGS], (10.15, 36.0), -6.0, N, 0.03);
    row(k, &[p::BELONGINGS, p::BELONGINGS, p::BELONGINGS], (10.0, 30.6), -6.0, E, 0.03);
    row(k, &[p::LOCKER, p::LOCKER, p::LOCKER, p::LOCKER, p::LOCKER, p::LOCKER, p::LOCKER], (17.0, 31.0), -6.0, W, 0.02);
    put(k, p::BENCH, (13.6, -6.0, 33.2), N);
    put(k, p::BENCH, (13.6, -6.0, 32.4), S);
    // ================ -14: where they mend one another
    put(k, p::ASSEMBLY_BENCH, (13.5, -13.0, 33.0), N);
    row(k, &[p::PARTS_CABINET, p::CHARGING_POST, p::CHARGING_POST, p::PARTS_CABINET], (10.8, 36.0), -13.0, N, 0.30);
    put(k, p::TOOL_TROLLEY, (15.7, -13.0, 33.0), W);
    put(k, p::OIL_PUMP, (10.5, -13.0, 31.4), E);
    put(k, p::DIAGNOSTIC_FRAME, (10.7, -13.0, 33.6), E);
    // ================ -21: the hatch; the corner where they are read to; a bench before the quiet
    put(k, p::FILES, (9.5, -20.0, 5.2), E);
    put(k, p::BOARD_TABLE, (15.2, -20.0, 6.4), W);
    put(k, p::PART_BIN, (15.4, -20.0, 4.2), W);
    put(k, p::ARMCHAIR, (13.5, -20.0, 32.2), S);
    put(k, p::SIDE_TABLE, (12.4, -20.0, 32.0), S);
    put(k, p::BOOKCASE, (10.3, -20.0, 32.4), E);
    put(k, p::BENCH, (18.9, -20.0, 26.45), S);
    // ================ what has been left standing about
    for (x, y, z) in [(6.2, -6.0, 1.7), (7.0, -6.0, 1.8), (6.4, -13.0, 1.7), (6.2, -27.0, 1.8), (28.9, -13.0, 35.3), (28.9, -20.0, 35.3), (28.8, -27.0, 35.3), (9.4, -46.0, 35.2), (10.2, -46.0, 35.3)] { put(k, p::BARREL, (x, y, z), N); }
    for (x, y, z, d) in [(26.9, -6.0, 35.3, N), (7.3, -13.0, 1.6, S), (27.0, -20.0, 35.3, N), (7.2, -27.0, 1.6, S)] { put(k, p::LOCKER, (x, y, z), d); }
    for (x, y, z) in [(5.4, -13.0, 1.5), (27.6, -27.0, 35.4), (22.6, -46.0, 35.4)] { put(k, p::BUCKET, (x, y, z), N); }
    for (x, y, z, d) in [(10.6, -46.0, 28.6, E), (22.4, -46.0, 28.6, W)] { put(k, p::ORE_CART, (x, y, z), d); }
}
fn black(k: &mut Work) {
    // ================ the Intake
    for z in [3.5, 4.6] { put(k, p::ROPE_POST, (11.4, 1.0, z), W); }
    put(k, p::PRICE_LIST, (10.5, 2.0, 7.93), N);
    put(k, p::CLOCK, (7.08, 3.3, 5.6), E);
    put(k, p::TRASH, (7.4, 1.0, 5.4), E);
    k.place("intake", (7, 3, 11, 7), 1);
    // ================ the shop
    row(k, &[p::ARM_RACK, p::LEG_RACK], (26.0, 6.4), 1.0, W, 0.05);
    put(k, p::PART_SCALE, (19.7, 1.0, 8.4), E);
    put(k, p::HAND_BOARD, (25.88, 3.7, 7.5), W);
    put(k, p::FACE_BOARD, (25.88, 3.7, 9.6), W);
    k.place("partshop", (19, 3, 25, 11), 1);
    // ================ the yard
    for (x, z, d) in [(4.0, 13.2, E), (4.0, 15.4, W), (4.0, 17.6, E)] { put(k, p::PART_HEAP, (x, 1.0, z), d); }
    for z in [11.2, 12.0] { put(k, p::BARREL, (5.4, 1.0, z), N); }
    put(k, p::PART_HEAP, (1.9, 1.0, 26.9), N);
    k.place("scrapyard", (4, 3, 6, 21), 1);
    // ================ over the Intake
    row(k, &[p::FILES, p::FILES, p::FILES], (7.0, 3.2), 7.0, E, 0.03);
    put(k, p::CHAIR, (9.5, 7.0, 6.5), N);
    put(k, p::SCREEN_WALL, (13.0, 8.2, 3.1), S);
    put(k, p::CLOCK, (17.9, 8.6, 5.5), W);
    k.place("office", (8, 3, 17, 7), 7);
    // ================ behind the shop, at the edge
    put(k, p::CONVEYOR, (21.4, 1.0, 17.6), E);
    row(k, &[p::PART_BIN, p::PART_BIN], (20.2, 13.0), 1.0, S, 0.25);
    put(k, p::TRUNK_RAIL, (24.3, 1.0, 13.45), S);
    put(k, p::TOOL_TROLLEY, (23.4, 1.0, 20.0), W);
    put(k, p::CLOCK, (25.9, 3.4, 18.6), W);
    k.place("partsorting", (19, 13, 25, 20), 1);
    // ================ -21: the hatch
    put(k, p::FILES, (10.3, -20.0, 4.2), E);
    put(k, p::BOARD_TABLE, (15.7, -20.0, 5.4), W);
    // ================ what has been left standing about
    for (x, y, z) in [(5.4, -6.0, 1.7), (6.1, -13.0, 1.7), (5.4, -27.0, 1.7), (22.3, -13.0, 31.3), (22.3, -20.0, 31.3), (8.4, -46.0, 31.3), (9.2, -46.0, 31.2)] { put(k, p::BARREL, (x, y, z), N); }
    for (x, y, z, d) in [(7.4, -6.0, 1.6, S), (7.6, -13.0, 1.6, S), (7.4, -27.0, 1.6, S)] { put(k, p::LOCKER, (x, y, z), d); }
}
