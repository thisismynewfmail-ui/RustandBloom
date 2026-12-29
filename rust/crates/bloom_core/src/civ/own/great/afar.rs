//! What one sees of it from the other end of the town, and from the hills: some thirty boxes, before anybody has come near enough for the house itself. Whatever burns is burning there as well, and from far off that is nearly all one sees by
//! night.

use super::Pen;
use crate::world::block::*;

/// What such a box is: a wall; one with tall panes and fire behind all of them, on the beat of the house; or something that burns by itself.
#[derive(Clone, Copy, PartialEq)]
enum Is { Wall, Panes, Fire }

pub(super) fn draw(p: &mut Pen) {
    if p.g.kuro { black(p) } else { municipal(p) }
}
/// From here to there from the left wall, over the pavement, from the street; how much narrower it is at the top.
fn put(p: &mut Pen, a: [i32; 2], y: [i32; 2], b: [i32; 2], taper: f32, wall: Id, roof: Id, is: Is) {
    let (lo, hi) = ([92 - a[1], y[0], b[0]], [92 - a[0], y[1], b[1]]);
    match is { Is::Wall => p.k.far(lo, hi, taper, wall, roof, false), Is::Panes => p.k.burns(lo, hi, taper, wall, roof, true), Is::Fire => p.k.burns(lo, hi, taper, wall, roof, false) }
}
/// The same on both sides.
fn both(p: &mut Pen, a: [i32; 2], y: [i32; 2], b: [i32; 2], taper: f32, wall: Id, roof: Id, is: Is) {
    for a in [a, [92 - a[1], 92 - a[0]]] { put(p, a, y, b, taper, wall, roof, is); }
}
fn municipal(p: &mut Pen) {
    // ---- the terraces, the middle with the long window and the word, and the nave with its two rows of windows
    put(p, [0, 92], [0, 8], [13, 91], 0.0, BURNT, CINDER, Is::Wall);
    put(p, [26, 66], [8, 15], [12, 25], 0.0, BURNT, IRON_WEEP, Is::Panes);
    put(p, [25, 67], [8, 22], [25, 91], 0.0, BURNT, IRON_WEEP, Is::Panes);
    for (i, a) in [(0, 25), (1, 32), (2, 39)] { put(p, [a, 92 - a], [22 + 3 * i, 25 + 3 * i], [24, 91], 0.06, BURNT, RUST_HEAVY, Is::Wall); }
    // ---- the dial, and over it the beam on its two towers
    put(p, [40, 52], [16, 27], [23, 24], 0.0, LAMP_WARM, LAMP_WARM, Is::Fire);
    put(p, [12, 80], [31, 35], [23, 24], 0.0, IRON_WEEP, IRON_WEEP, Is::Wall);
    both(p, [11, 14], [8, 33], [22, 25], 0.1, BURNT, IRON_WEEP, Is::Wall);
    // ---- the stoves, her neck and her hat, and the two stacks with what burns in the mouth of them
    for b in [60, 69] { both(p, [3, 10], [8, 26], [b - 3, b + 4], 0.0, RUST_HEAVY, IRON_WEEP, Is::Wall); both(p, [4, 9], [26, 31], [b - 2, b + 3], 0.5, RUST_HEAVY, IRON_WEEP, Is::Wall); }
    put(p, [41, 51], [22, p.g.hat as i32], [80, 90], 0.2, BURNT, IRON_WEEP, Is::Wall);
    for (a, top) in [(35, 84), (54, 80)] { put(p, [a - 1, a + 3], [22, top], [87, 91], 0.0, RUST_HEAVY, BURNT, Is::Wall); put(p, [a, a + 2], [top, top + 2], [88, 90], 0.0, EMBER, EMBER, Is::Fire); }
}
fn black(p: &mut Pen) {
    put(p, [0, 92], [0, 8], [13, 92], 0.0, HIDE_BLACK, CINDER, Is::Wall);
    put(p, [32, 60], [8, 57], [23, 92], 0.0, HIDE_BLACK, HIDE_BLACK, Is::Wall);
    // ---- the slit, and on the roof the mouths out of which the smoke lies down
    put(p, [44, 48], [8, 52], [22, 23], 0.0, EMBER, EMBER, Is::Fire);
    for k in 0..5 { put(p, [40, 52], [57, 58], [35 + 11 * k, 36 + 11 * k], 0.0, EMBER, EMBER, Is::Fire); }
    put(p, [12, 80], [19, 23], [24, 25], 0.0, IRON_WEEP, IRON_WEEP, Is::Wall);
    both(p, [11, 14], [8, 19], [23, 26], 0.0, IRON_WEEP, IRON_WEEP, Is::Wall);
}
