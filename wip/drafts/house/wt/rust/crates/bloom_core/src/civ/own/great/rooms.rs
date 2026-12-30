//! What stands in it and is no machine: the racks with heads in them, first of all, because whoever is in one is remembered by its number; the desks of the stations; the counters, and whatever people sit on who wait for their turn.

use super::numbers::{at, WIDE};
use super::Pen;
use crate::civ::own::mill;
use crate::world::block::*;
use crate::world::props::p as thing;

/// Every rack for heads in the shop: how far from the left wall and from the street its middle stands, which way it looks, and how many stand on one another. (The order is for ever: new ones go to the end.)
const RACKS: [&[(f32, f32, usize, i32)]; 2] = [
    &[(80.67, 15.2, E, 2), (80.67, 17.4, E, 2), (80.67, 19.6, E, 2), (80.67, 21.8, E, 2), (79.2, 14.33, S, 2)],
    &[(20.33, 17.2, W, 2), (20.33, 19.4, W, 2), (21.2, 14.33, S, 2), (23.4, 14.33, S, 2)],
];
const TIER: f32 = 2.19;

/// Whatever has a place for a head, before anything else is set down.
pub(super) fn heads(p: &mut Pen) {
    let kuro = p.g.kuro;
    for (a, b, dir, n) in RACKS[kuro as usize] { for i in 0..*n { put(p, thing::HEAD_SHELF, *a, *b, 1.0 + i as f32 * TIER, *dir); } }
    if kuro {
        put(p, thing::HEAD_TILL, 25.5, 14.5, 1.0, W);
        put(p, thing::HEAD_CRADLE, 80.5, 21.4, 1.0, E);
    } else {
        put(p, thing::HEAD_TILL, 71.5, 19.5, 1.0, W);
        put(p, thing::HEAD_CRADLE, 40.0, 20.0, 8.0, N);
    }
    put(p, thing::HEAD_SIGNAL, 9.5, 11.6, 1.0, N);
}
/// The middle of its foot, in metres from the wall on the left hand, from the street and over it; and which way it looks.
fn put(p: &mut Pen, what: u16, a: f32, b: f32, y: f32, dir: usize) {
    let q = at(a, b, y);
    p.k.prop(what, q.x, q.y, q.z, dir as f32);
}
/// Something somebody works at who stands on this side of it.
fn bench(p: &mut Pen, what: Id, a: i32, b: i32, y: i32, dir: usize) {
    p.k.bench(what, WIDE as i32 - 1 - a, y, b, dir);
}
/// What a room is for, from one corner to the other, both of them in it.
fn room(p: &mut Pen, what: &'static str, a: [i32; 2], b: [i32; 2], y: i32) {
    let x = |a: i32| WIDE as i32 - 1 - a;
    p.k.place(what, (x(a[1]), b[0], x(a[0]), b[1]), y);
}

/// All the rest of it.
pub(super) fn furnish(p: &mut Pen) {
    // ---- a desk to every station at which somebody works: not to those that hang, or go to and fro on a rail
    for m in mill::layout(p.n).machines.iter().filter(|m| !m.make.is_empty() && !matches!(m.make, "matron" | "tailor" | "tuner" | "regulator" | "hat" | "points" | "control")) {
        let at = m.desk();
        let look = m.desk.transform_vector3(glam::Vec3::NEG_Z);
        let dir = if look.z < -0.7 { N } else if look.x > 0.7 { E } else if look.z > 0.7 { S } else { W };
        p.k.prop(thing::WORKS_DESK, at.x, at.y, at.z, dir as f32);
    }
    if p.g.kuro { black(p) } else { municipal(p) }
}
fn municipal(p: &mut Pen) {
    // ================ on the left, where one gives up what one has: the counter beside the scales, a rail for whoever waits, the list of prices, benches along the wall
    for a in [25, 26] { bench(p, ST_COUNTER, a, 20, 1, N); }
    for a in [27.4, 28.8] { put(p, thing::ROPE_POST, a, 17.6, 1.0, S); }
    put(p, thing::PRICE_LIST, 17.0, 23.95, 2.06, N);
    put(p, thing::CLOCK, 36.6, 23.93, 3.4, N);
    // (beside the door, outside: when it is open)
    put(p, thing::DOOR_BOARD, 23.5, 12.95, 2.4, N);
    for a in [37.4, 52.0] { put(p, thing::BENCH, a, 22.9, 1.0, N); }
    room(p, "intake", [20, 37], [17, 23], 1);
    // ================ in the corner: what the machines leave over is gone through by hand
    for (b, what) in [(15, ST_WORKBENCH), (17, ST_WORKBENCH), (19, ST_GENERATOR)] { bench(p, what, 11, b, 1, W); }
    room(p, "partsorting", [11, 14], [14, 22], 1);
    // ================ on the right the shop: a counter between the door and the place where it comes down
    for (b, what) in [(16, ST_COUNTER), (17, ST_REGISTER), (18, ST_COUNTER)] { bench(p, what, 71, b, 1, W); }
    put(p, thing::ARM_RACK, 69.0, 14.32, 1.0, S);
    put(p, thing::LEG_RACK, 77.05, 14.38, 1.0, S);
    put(p, thing::PART_SCALE, 71.6, 20.9, 1.0, W);
    put(p, thing::WANTED_BOARD, 71.0, 23.82, 1.0, N);
    put(p, thing::FACE_BOARD, 80.9, 17.4, 5.55, E);
    put(p, thing::HAND_BOARD, 80.9, 20.4, 5.55, E);
    room(p, "partshop", [67, 80], [14, 23], 1);
    // ================ and over all that the offices
    bench(p, ST_DESK, 44, 18, 8, S);
    for a in [30.0, 30.6, 31.2, 31.8] { put(p, thing::FILES, a, 23.55, 8.0, N); }
    put(p, thing::COAT_RACK, 28.4, 22.8, 8.0, N);
    put(p, thing::CLOCK, 36.6, 23.93, 11.2, N);
    room(p, "office", [27, 64], [14, 23], 8);
}
fn black(p: &mut Pen) {
    // ================ in the middle the scales, and the counter beside them. (There is nothing to sit on but one bench, and it stands under the slot)
    for a in [37, 38] { bench(p, ST_COUNTER, a, 19, 1, N); }
    // (behind the grating: on it nothing stands firm)
    for a in [34.4, 35.8] { put(p, thing::ROPE_POST, a, 18.4, 1.0, S); }
    put(p, thing::PRICE_LIST, 45.3, 23.95, 2.06, N);
    put(p, thing::CLOCK, 34.6, 23.93, 3.7, N);
    put(p, thing::DOOR_BOARD, 32.5, 12.95, 2.4, N);
    put(p, thing::BENCH, 36.0, 14.36, 1.0, S);
    room(p, "intake", [33, 46], [17, 23], 1);
    // ================ on the left the shop
    bench(p, ST_REGISTER, 25, 15, 1, W);
    put(p, thing::ARM_RACK, 20.34, 21.6, 1.0, W);
    put(p, thing::LEG_RACK, 24.6, 23.6, 1.0, N);
    put(p, thing::PART_SCALE, 27.3, 15.3, 1.0, W);
    put(p, thing::FACE_BOARD, 20.1, 17.4, 5.55, W);
    put(p, thing::HAND_BOARD, 20.1, 20.4, 5.55, W);
    room(p, "partshop", [20, 28], [14, 23], 1);
    // ================ at the ends of it: benches on the left, and on the right a desk under a lamp
    for (b, what) in [(15, ST_WORKBENCH), (17, ST_WORKBENCH), (19, ST_GENERATOR)] { bench(p, what, 10, b, 1, W); }
    room(p, "partsorting", [10, 13], [14, 22], 1);
    bench(p, ST_DESK, 79, 16, 1, S);
    for b in [17.6, 18.2, 18.8] { put(p, thing::FILES, 81.55, b, 1.0, E); }
    put(p, thing::WANTED_BOARD, 64.7, 14.2, 1.0, S);
    room(p, "office", [72, 81], [14, 18], 1);
}
