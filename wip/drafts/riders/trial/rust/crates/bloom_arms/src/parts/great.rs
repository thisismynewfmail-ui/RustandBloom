//! What the great works make weapons of: parts of somebody. One file for the seventeenth maker.
//!
//! A backbone is a whip: fourteen vertebrae, as many as a whip has joints, on a cord of their own wire; the ball of a shoulder for a pommel, a handle bound with cord in the colour of the
//! hair, and the last piece of brass. The colours are laid over it by its number (`of.rs`).
//!
//! What shoots is her own arm, and that is drawn by whoever has seen it (`of::drawn`). Of those there is only as much here as anybody needs who has not: a pipe, something to hold it by, and what it does to the numbers.

use super::*;
use crate::kit::{Bone, F};
use crate::look::{Look, GREAT_WIRE};
use crate::paint::Mat;
use crate::piece::LASH;

/// One of them, so large, with its middle there: the body of it, the spine that stands up behind, and one to either side.
fn vertebra(b: &mut Bench, c: [f32; 3], q: f32, deg: [f32; 3], bone: Mat) {
    b.turned(c, deg, |b| {
        b.cube(c, [1.5 * q, 1.5 * q, 1.25 * q], bone);
        b.cube([c[0], c[1] + 1.25 * q, c[2] + 0.12 * q], [0.5 * q, 1.2 * q, 0.85 * q], bone);
        b.cube([c[0], c[1] + 0.05 * q, c[2] + 0.02], [3.7 * q, 0.55 * q, 0.6 * q], bone);
    });
}

/// Where the lash comes out of the handle, and where it does its work.
fn ends(b: &mut Bench, s: &Seat) {
    b.at.edge = Some([[0.0, 0.0, s.nose].into(), [0.0, 0.0, s.nose - 4.0].into()]);
}

/// Bound with cord, for a hand; brass at either end of that.
pub fn bound_handle(b: &mut Bench, s: &mut Seat, _k: &Spec) {
    let l = b.look;
    const BACK: f32 = 6.4;
    b.oct([0.0, 0.0], 0.95, BACK, -4.0, l.wrap).draw(F::Round, |t, _| for u in (0..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } });
    for z in [BACK - 0.2, -4.1] { b.oct([0.0, 0.0], 1.25, z + 0.45, z - 0.45, l.trim); }
    b.oct([0.0, 0.0], 0.8, -4.5, -5.3, l.metal);
    const FRONT: f32 = -5.0;
    *s = Seat { nose: FRONT, face: FRONT, chin: [FRONT, -1.0], tail: [BACK, 0.0, 2.0], hand: [0.0; 2], well: [0.0, -1.0], crown: [BACK, FRONT, 1.0], flank: [0.9, 0.0, FRONT + 1.0], wide: 2.0, port: [1.0, 0.0, FRONT], bore: 1.4 };
    b.at.grip = [0.0, 0.0, (BACK + FRONT) * 0.5 + 0.3].into();
}
/// The ball of a shoulder, and the pin that it turned on.
pub fn shoulder_ball(b: &mut Bench, s: &mut Seat, _k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.oct([0.0, y], 1.35, z + 3.0, z + 0.2, l.metal);
    b.oct([0.0, y], 1.75, z + 2.45, z + 0.75, l.metal);
    b.cube([0.0, y, z + 1.6], [4.1, 0.8, 0.8], l.blade);
    s.tail[0] = z + 3.0;
}

/// The least that a weapon can be, for whoever asks in here alone: a forearm of iron, bent down at the wrist.
fn a_pipe(b: &mut Bench, s: &mut Seat, y: f32, back: f32, front: f32) {
    let l = b.look;
    b.oct([0.0, y], 2.0, back, front * 0.5, l.accent);
    b.oct([0.0, y], 0.7, front * 0.5, front, l.dark);
    b.cube([0.0, y * 0.4 - 1.0, 0.0], [2.2, y + 3.0, 2.6], l.metal);
    *s = Seat { nose: front, face: front * 0.5, tail: [back, y, 3.0], crown: [back, front * 0.5, y + 2.0], port: [2.0, y, front * 0.5], bore: 1.4, ..*s };
    b.at.grip = [0.0; 3].into();
}
pub fn forearm(b: &mut Bench, s: &mut Seat, k: &Spec) {
    a_pipe(b, s, 4.0, 2.0, -12.0 - k.long * 0.4);
}
pub fn whole_arm(b: &mut Bench, s: &mut Seat, k: &Spec) {
    a_pipe(b, s, 4.0, 12.0, -10.0 - k.long * 0.7);
}
/// (it is on that already)
pub fn nothing_more(_: &mut Bench, _: &mut Seat, _: &Spec) {}

/// Hung up in a loop, as it is carried.
fn looped(b: &mut Bench, s: &mut Seat, k: &Spec, g: f32) {
    let l = b.look;
    let z = s.nose + 0.3;
    b.rod([0.0, 0.0, z], [0.0, -1.0, z - 1.2], 0.9, false, GREAT_WIRE);
    let at = |i: f32| {
        // round once and a half, closing in, and each a little smaller than the last
        let a = -1.1 + i * 0.60;
        let r = (5.0 + k.whim[0] - i * 0.17) * g.sqrt();
        ([-0.62 * g + i * 0.10 * g, -4.6 * g.sqrt() + r * 0.82 * a.cos(), z + 3.8 * g.sqrt() + r * a.sin()], a.to_degrees())
    };
    for i in 0..LASH {
        let (c, a) = at(i as f32);
        b.rod(c, at(i as f32 + 1.0).0, 0.42, false, GREAT_WIRE);
        vertebra(b, c, g * (1.0 - 0.036 * i as f32), [90.0 - a, 0.0, 0.0], l.accent);
    }
    let (c, a) = at(LASH as f32);
    b.turned(c, [90.0 - a, 0.0, 0.0], |b| { b.cube(c, [0.8 * g, 0.8 * g, 2.2 * g], l.trim); });
    ends(b, s);
}
pub fn backbone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    looped(b, s, k, 1.0)
}
/// Out of somebody who was built to lift: every one of them is as thick as a fist.
pub fn great_backbone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    looped(b, s, k, 1.55)
}
/// And when it unrolls: a vertebra to each of the joints of a whip, each on its own bone and along it.
pub fn unrolled(b: &mut Bench, look: &Look, one: f32, heavy: bool) {
    let g = if heavy { 1.55 } else { 1.0 };
    for i in 0..LASH {
        b.on(Bone::ALL[i], |b| {
            b.rod([0.0; 3], [0.0, one + 0.12, 0.0], 0.42, false, GREAT_WIRE);
            let (q, y) = (g * (1.0 - 0.036 * i as f32), one * 0.5);
            if i + 1 == LASH {
                // (the last piece is brass, and that is what cracks)
                b.cube([0.0, y, 0.0], [0.9 * g, one * 0.7, 0.9 * g], look.trim);
            } else {
                // drawn out as far as they will go: more than half of it is bone, and the rest is wire
                b.cube([0.0, y, 0.0], [1.6 * q, one * 0.52, 1.6 * q], look.accent);
                b.cube([0.0, y - one * 0.06, 1.25 * q], [0.55 * q, one * 0.30, 1.3 * q], look.accent);
                b.cube([0.0, y + one * 0.04, 0.05], [4.0 * q, one * 0.13, 0.7 * q], look.accent);
            }
        });
    }
}
