//! Maid nandroids: porcelain over clockwork, ball-jointed, and made to be fond of people.
//!
//! They were built for nurseries and front halls, and somebody took trouble over them: no two lines share a wig, a pair of
//! eyes or a way of standing, and every one is glad to see you. That is also what is wrong with them. They feel what is
//! said to them, they mind what they look like, and they break.

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::wig::{Lock, Made, Pin, Sway, Wig};
use super::Seat;
use crate::body::face::{FaceState, Glint, FACE};
use crate::body::mesh::W;
use crate::body::paint::{Part, Tx};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::civ::style::{DEEP, KURO, METRO, YUKI};
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use glam::{Quat, Vec2, Vec3};

/// What is at the side of the head, where a person has ears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ears { Cups, Horns, Buttons }

#[derive(Debug)]
pub struct Art {
    pub wig: &'static Wig,
    pub hair: u32,
    pub ribbon: u32,
    pub iris: u32,
    /// how far open her eyes are when nothing in particular is going on: 1 wide, 0.6 half, 0 shut
    pub lid: f32,
    pub lashes: u8,
    pub rouge: u32,
    pub lips: Option<u32>,
    /// what she wears by choice, when it is hers to choose
    pub dress: u32,
    pub freckles: bool,
    pub ears: Ears,
    /// a key in the back, that turns
    pub key: bool,
    /// mended with gold, once, by somebody who cared
    pub gold: bool,
    /// spectacles that are part of the face
    pub specs: bool,
}
impl std::fmt::Debug for Wig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "wig of {} locks", self.locks.iter().map(|g| g.len()).sum::<usize>())
    }
}
const ART: Art = Art { wig: &CLEMENTINE, hair: 0xE08A40, ribbon: 0x5A78C8, iris: 0x4E62DC, lid: 1.0, lashes: 3, rouge: 0xD8787C, lips: None, dress: 0x4A68C0, freckles: false, ears: Ears::Cups, key: false, gold: false, specs: false };

// ---------------------------------------------------------------- wigs
const F: [f32; 3] = [0.0, 0.12, -1.0];
const BACK: [f32; 3] = [0.0, 0.05, 1.0];
const OUT: [f32; 3] = [1.0, 0.0, -0.10];

/// The back of a head in waves, down to the nape.
const WAVES: &[Lock] = &[
    Lock { p: &[[0.0, 12.8, 6.3], [0.0, 8.4, 7.5], [0.0, 4.2, 7.4], [0.0, 0.0, 7.2]], w: [3.1, 3.4, 2.9], t: 1.6, out: BACK, made: Made::Waved(0.55, 2.2), shade: 1.0, sway: Sway::Tail, pair: false },
    Lock { p: &[[2.8, 12.7, 6.2], [3.0, 8.2, 7.4], [3.1, 4.0, 7.3], [3.0, -0.3, 7.0]], w: [3.0, 3.3, 2.8], t: 1.55, out: BACK, made: Made::Waved(0.55, 2.2), shade: 0.95, sway: Sway::Tail, pair: true },
    Lock { p: &[[5.4, 12.5, 5.6], [5.9, 8.0, 6.6], [5.9, 3.8, 6.6], [5.7, 0.1, 6.2]], w: [2.9, 3.2, 2.6], t: 1.5, out: [0.6, 0.0, 1.0], made: Made::Waved(0.5, 2.2), shade: 0.98, sway: Sway::Tail, pair: true },
    Lock { p: &[[6.5, 12.6, 3.2], [7.4, 8.4, 3.4], [7.3, 4.2, 3.3], [7.2, 0.0, 3.2]], w: [3.2, 3.5, 2.8], t: 1.4, out: OUT, made: Made::Waved(0.5, 2.1), shade: 0.94, sway: Sway::Side, pair: true },
    Lock { p: &[[6.5, 12.7, 0.0], [7.4, 8.6, -0.1], [7.3, 4.4, -0.2], [7.3, 0.4, -0.3]], w: [3.1, 3.4, 2.7], t: 1.4, out: OUT, made: Made::Waved(0.5, 2.1), shade: 1.0, sway: Sway::Side, pair: true },
];
/// The same cut straight.
const STRAIGHT: &[Lock] = &[
    Lock { p: &[[0.0, 12.8, 6.3], [0.0, 8.0, 7.3], [0.0, 1.4, 7.1]], w: [3.4, 3.6, 3.3], t: 1.5, out: BACK, made: Made::Combed(3), shade: 1.0, sway: Sway::Tail, pair: false },
    Lock { p: &[[3.1, 12.7, 6.2], [3.3, 8.0, 7.2], [3.3, 1.2, 7.0]], w: [3.3, 3.5, 3.2], t: 1.45, out: BACK, made: Made::Combed(3), shade: 0.95, sway: Sway::Tail, pair: true },
    Lock { p: &[[5.8, 12.4, 5.2], [6.3, 8.0, 6.1], [6.3, 1.3, 5.9]], w: [3.0, 3.2, 3.0], t: 1.4, out: [0.6, 0.0, 1.0], made: Made::Combed(3), shade: 0.98, sway: Sway::Tail, pair: true },
    Lock { p: &[[6.6, 12.5, 2.6], [7.4, 8.0, 2.7], [7.4, 1.4, 2.6]], w: [3.3, 3.5, 3.3], t: 1.35, out: OUT, made: Made::Combed(3), shade: 0.94, sway: Sway::Side, pair: true },
    Lock { p: &[[6.6, 12.6, -0.8], [7.4, 8.0, -0.8], [7.5, 1.6, -0.9]], w: [3.2, 3.4, 3.2], t: 1.35, out: OUT, made: Made::Combed(3), shade: 1.0, sway: Sway::Side, pair: true },
];
/// Turned under all round.
const BOB: &[Lock] = &[
    Lock { p: &[[0.0, 12.8, 6.3], [0.0, 8.0, 7.6], [0.0, 2.0, 7.2]], w: [3.4, 3.9, 3.6], t: 1.7, out: BACK, made: Made::Rolled(-1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[3.2, 12.7, 6.2], [3.5, 8.0, 7.5], [3.4, 2.0, 7.0]], w: [3.3, 3.8, 3.5], t: 1.65, out: BACK, made: Made::Rolled(-1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[5.9, 12.4, 5.0], [6.7, 8.0, 6.0], [6.5, 2.2, 5.7]], w: [3.1, 3.5, 3.2], t: 1.6, out: [0.7, 0.0, 1.0], made: Made::Rolled(-1.0), shade: 0.98, sway: Sway::Head, pair: true },
    Lock { p: &[[6.6, 12.5, 2.2], [7.9, 8.0, 2.3], [7.6, 2.2, 2.2]], w: [3.4, 3.8, 3.5], t: 1.6, out: OUT, made: Made::Rolled(-1.0), shade: 0.94, sway: Sway::Side, pair: true },
    Lock { p: &[[6.6, 12.6, -1.2], [7.9, 8.0, -1.4], [7.6, 2.4, -1.6]], w: [3.2, 3.6, 3.3], t: 1.55, out: OUT, made: Made::Rolled(-1.0), shade: 1.0, sway: Sway::Side, pair: true },
];
/// Turned up and out at the ends.
const FLIP: &[Lock] = &[
    Lock { p: &[[0.0, 12.8, 6.3], [0.0, 8.0, 7.3], [0.0, 1.6, 7.0]], w: [3.8, 4.0, 3.8], t: 1.4, out: BACK, made: Made::Rolled(0.9), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[3.9, 12.7, 6.1], [4.1, 8.0, 7.1], [4.1, 1.6, 6.8]], w: [3.7, 3.9, 3.7], t: 1.4, out: BACK, made: Made::Rolled(0.9), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[6.6, 12.5, 3.0], [7.3, 8.0, 3.1], [7.2, 2.0, 3.2]], w: [3.7, 3.9, 3.6], t: 1.35, out: OUT, made: Made::Rolled(1.0), shade: 0.97, sway: Sway::Side, pair: true },
    Lock { p: &[[6.6, 12.5, -0.6], [7.3, 8.2, -1.0], [7.1, 2.4, -1.6]], w: [3.2, 3.3, 2.8], t: 1.35, out: [1.0, 0.0, -0.4], made: Made::Rolled(1.3), shade: 1.0, sway: Sway::Side, pair: true },
];
/// Put up at the back, off the neck.
const UP: &[Lock] = &[
    Lock { p: &[[0.0, 1.6, 6.2], [0.0, 6.0, 7.5], [0.0, 11.8, 7.0]], w: [3.6, 4.0, 3.2], t: 1.2, out: BACK, made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: false },
    Lock { p: &[[3.6, 1.9, 6.1], [3.7, 6.4, 7.3], [2.4, 11.9, 7.0]], w: [3.4, 3.8, 3.0], t: 1.2, out: BACK, made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[6.4, 3.6, 3.6], [7.2, 7.4, 4.0], [5.4, 12.6, 4.8]], w: [3.2, 3.6, 3.0], t: 1.15, out: [1.0, 0.1, 0.4], made: Made::Combed(1), shade: 0.94, sway: Sway::Head, pair: true },
    Lock { p: &[[6.7, 6.6, -1.2], [7.3, 9.4, -0.4], [5.6, 13.2, 1.6]], w: [3.0, 3.4, 2.8], t: 1.1, out: [1.0, 0.2, 0.0], made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
];
/// Long, down the back.
const LONG: &[Lock] = &[
    Lock { p: &[[0.0, 12.8, 6.3], [0.0, 8.0, 7.5], [0.0, 1.0, 7.6], [0.0, -7.0, 7.4]], w: [3.4, 3.9, 2.8], t: 1.6, out: BACK, made: Made::Waved(0.4, 1.4), shade: 1.0, sway: Sway::Tail, pair: false },
    Lock { p: &[[3.2, 12.7, 6.2], [3.4, 8.0, 7.4], [3.5, 1.0, 7.5], [3.2, -6.2, 7.2]], w: [3.3, 3.8, 2.6], t: 1.55, out: BACK, made: Made::Waved(0.4, 1.4), shade: 0.94, sway: Sway::Tail, pair: true },
    Lock { p: &[[5.8, 12.4, 5.2], [6.4, 8.0, 6.2], [6.4, 1.0, 6.2], [6.0, -5.0, 5.8]], w: [3.0, 3.5, 2.3], t: 1.5, out: [0.6, 0.0, 1.0], made: Made::Waved(0.4, 1.4), shade: 0.98, sway: Sway::Tail, pair: true },
    Lock { p: &[[6.6, 12.5, 2.4], [7.4, 8.0, 2.5], [7.4, 1.6, 2.6], [7.2, -2.4, 2.8]], w: [3.3, 3.6, 2.4], t: 1.4, out: OUT, made: Made::Waved(0.4, 1.4), shade: 0.95, sway: Sway::Side, pair: true },
];

/// Parted, the greater half to their left and down past the ear.
const SWEEP: &[Lock] = &[
    Lock { p: &[[1.4, 14.3, -4.6], [-2.4, 14.5, -7.2], [-6.0, 11.9, -8.0], [-8.3, 7.6, -6.6]], w: [4.4, 5.3, 4.0], t: 2.0, out: [-0.22, 0.35, -1.0], made: Made::Combed(4), shade: 1.02, sway: Sway::Head, pair: false },
    Lock { p: &[[1.2, 14.2, -4.8], [4.2, 13.8, -7.2], [6.7, 11.2, -7.6], [8.0, 8.1, -6.2]], w: [4.0, 4.8, 3.7], t: 1.9, out: [0.25, 0.35, -1.0], made: Made::Combed(3), shade: 0.97, sway: Sway::Head, pair: false },
    Lock { p: &[[0.6, 13.2, -6.6], [3.2, 11.3, -7.3], [5.6, 8.7, -7.0]], w: [2.2, 2.5, 1.6], t: 1.0, out: F, made: Made::Combed(2), shade: 0.86, sway: Sway::Head, pair: false },
    Lock { p: &[[1.7, 13.4, -6.6], [1.4, 12.0, -7.1], [0.6, 10.4, -7.1]], w: [1.3, 1.3, 0.8], t: 0.7, out: F, made: Made::Combed(1), shade: 1.05, sway: Sway::Head, pair: false },
];
/// Parted in the middle, both halves alike.
const CURTAIN: &[Lock] = &[
    Lock { p: &[[0.2, 14.3, -4.4], [3.4, 14.2, -7.1], [6.3, 11.8, -7.8], [8.2, 7.8, -6.4]], w: [4.0, 5.0, 3.9], t: 1.95, out: [0.24, 0.35, -1.0], made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[1.0, 13.3, -6.5], [3.4, 11.4, -7.2], [5.6, 9.0, -6.9]], w: [2.0, 2.3, 1.5], t: 0.9, out: F, made: Made::Combed(2), shade: 0.86, sway: Sway::Head, pair: true },
];
/// Cut straight across.
const BLUNT: &[Lock] = &[
    Lock { p: &[[0.0, 14.0, -4.8], [0.0, 12.6, -7.4], [0.0, 9.9, -7.6]], w: [3.0, 3.3, 3.2], t: 1.7, out: F, made: Made::Rolled(-0.55), shade: 1.02, sway: Sway::Head, pair: false },
    Lock { p: &[[2.9, 14.0, -4.7], [3.1, 12.5, -7.3], [3.2, 9.9, -7.5]], w: [2.9, 3.2, 3.1], t: 1.7, out: F, made: Made::Rolled(-0.55), shade: 0.96, sway: Sway::Head, pair: true },
    Lock { p: &[[5.4, 13.8, -4.2], [6.0, 12.3, -6.8], [6.1, 9.6, -7.0]], w: [2.6, 2.8, 2.7], t: 1.6, out: [0.35, 0.1, -1.0], made: Made::Rolled(-0.55), shade: 1.0, sway: Sway::Head, pair: true },
];
/// Little curls along the forehead.
const CURLETS: &[Lock] = &[
    Lock { p: &[[-3.9, 13.6, -6.6], [-1.3, 12.8, -7.4]], w: [2.4, 2.6, 2.4], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[1.3, 12.8, -7.4], [3.9, 13.6, -6.6]], w: [2.4, 2.6, 2.4], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: false },
    Lock { p: &[[4.6, 13.0, -6.4], [6.6, 11.0, -5.9]], w: [2.3, 2.5, 2.2], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 0.98, sway: Sway::Head, pair: true },
];
/// Two locks before the ears, waving.
const FRAME_WAVY: &[Lock] = &[
    Lock { p: &[[6.7, 9.6, -5.0], [7.8, 6.6, -5.3], [7.2, 3.2, -5.1], [7.8, -0.9, -4.7]], w: [2.3, 2.7, 2.0], t: 1.3, out: [0.8, 0.0, -0.8], made: Made::Waved(0.5, 1.3), shade: 0.97, sway: Sway::Side, pair: true },
];
/// The same, plain, to the jaw.
const FRAME: &[Lock] = &[
    Lock { p: &[[6.6, 11.2, -5.2], [7.4, 6.8, -5.6], [7.3, 1.6, -5.4]], w: [2.4, 2.7, 2.3], t: 1.25, out: [0.8, 0.0, -0.8], made: Made::Combed(3), shade: 0.97, sway: Sway::Side, pair: true },
];
const WISPS: &[Lock] = &[
    Lock { p: &[[6.6, 9.4, -4.6], [7.5, 5.6, -4.9], [7.8, 1.0, -4.4]], w: [0.9, 1.1, 0.5], t: 0.7, out: [0.9, 0.0, -0.6], made: Made::Waved(0.35, 1.4), shade: 1.02, sway: Sway::Side, pair: true },
];

pub static CLEMENTINE: Wig = Wig { cap: 1.0, locks: &[SWEEP, WAVES, FRAME_WAVY], pins: &[] };
static MARIGOLD: Wig = Wig { cap: 1.05, locks: &[&[
    // a head of ringlets, large ones, and three on top
    Lock { p: &[[-1.7, 15.6, -5.4], [1.7, 15.6, -5.4]], w: [4.2, 4.6, 4.2], t: 2.0, out: F, made: Made::Ringlet(1.0), shade: 1.03, sway: Sway::Head, pair: false },
    Lock { p: &[[2.6, 15.0, -5.6], [5.6, 13.7, -5.2]], w: [4.0, 4.2, 3.8], t: 2.0, out: F, made: Made::Ringlet(1.0), shade: 0.96, sway: Sway::Head, pair: true },
    Lock { p: &[[7.0, 14.0, -3.4], [8.0, 11.0, -3.2]], w: [3.6, 3.9, 3.6], t: 2.0, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[8.0, 11.8, -2.0], [8.9, 7.4, -2.4], [8.7, 2.6, -2.2], [8.3, -1.8, -2.0]], w: [3.8, 4.5, 3.4], t: 2.0, out: OUT, made: Made::Ringlet(2.6), shade: 0.97, sway: Sway::Side, pair: true },
    Lock { p: &[[8.0, 11.6, 1.8], [8.8, 7.0, 1.9], [8.6, 2.0, 2.0], [8.2, -2.0, 2.0]], w: [3.8, 4.4, 3.4], t: 2.0, out: OUT, made: Made::Ringlet(2.6), shade: 0.92, sway: Sway::Side, pair: true },
    Lock { p: &[[6.2, 11.6, 6.4], [6.8, 7.0, 7.4], [6.6, 2.0, 7.4], [6.2, -2.2, 7.2]], w: [3.8, 4.4, 3.4], t: 2.0, out: BACK, made: Made::Ringlet(2.6), shade: 0.97, sway: Sway::Tail, pair: true },
    Lock { p: &[[2.2, 11.6, 7.2], [2.4, 7.0, 8.2], [2.4, 2.0, 8.2], [2.2, -2.6, 8.0]], w: [3.8, 4.4, 3.4], t: 2.0, out: BACK, made: Made::Ringlet(2.6), shade: 1.0, sway: Sway::Tail, pair: true },
    Lock { p: &[[2.4, 14.6, 5.6], [5.6, 13.8, 4.6]], w: [4.0, 4.4, 4.0], t: 2.0, out: BACK, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[-1.8, 15.0, 1.4], [1.8, 15.0, 1.4]], w: [4.4, 4.8, 4.4], t: 2.0, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: false },
]], pins: &[] };
static ROSEMARY: Wig = Wig { cap: 1.0, locks: &[CURTAIN, FLIP], pins: &[] };
static BEATRIX: Wig = Wig { cap: 1.0, locks: &[UP, &[
    // one great roll over the forehead, that ends in a curl
    Lock { p: &[[-7.4, 11.6, -5.8], [-3.2, 14.0, -8.4], [2.4, 15.0, -8.8], [6.6, 14.4, -7.8], [8.8, 16.2, -6.4], [7.2, 17.8, -6.0]], w: [4.2, 5.6, 2.2], t: 3.0, out: [0.0, 0.55, -1.0], made: Made::Combed(1), shade: 1.02, sway: Sway::Head, pair: false },
    Lock { p: &[[0.6, 13.6, 3.6], [0.4, 17.6, 4.6], [0.8, 20.4, 3.0], [2.0, 21.2, 0.8]], w: [3.4, 5.0, 3.6], t: 2.6, out: BACK, made: Made::Rolled(1.2), shade: 0.98, sway: Sway::Head, pair: false },
    Lock { p: &[[-1.0, 13.6, 4.2], [-2.4, 17.4, 5.8], [-3.0, 18.6, 7.6], [-2.6, 15.6, 9.0]], w: [2.6, 3.6, 2.2], t: 1.8, out: BACK, made: Made::Combed(2), shade: 0.92, sway: Sway::Head, pair: false },
    Lock { p: &[[7.0, 11.4, -5.0], [7.8, 9.0, -4.8], [7.6, 6.6, -4.4]], w: [2.4, 2.4, 1.4], t: 1.2, out: OUT, made: Made::Combed(2), shade: 0.95, sway: Sway::Head, pair: true },
]], pins: &[Pin::Tie([0.0, 13.8, 4.2], 2.4), Pin::Drops] };
static TABITHA: Wig = Wig { cap: 1.0, locks: &[BLUNT, FRAME, UP, &[
    Lock { p: &[[0.0, 13.8, 3.2], [0.0, 19.6, 3.8], [0.0, 20.6, 7.4], [0.0, 14.0, 10.6], [0.0, 5.6, 10.2]], w: [3.4, 6.4, 3.4], t: 2.6, out: BACK, made: Made::Combed(5), shade: 1.0, sway: Sway::Tail, pair: false },
    Lock { p: &[[1.6, 13.8, 3.0], [2.8, 18.6, 3.6], [3.2, 19.0, 6.8], [2.8, 13.0, 9.6], [2.2, 7.4, 9.4]], w: [2.6, 4.4, 2.2], t: 2.2, out: [0.6, 0.0, 1.0], made: Made::Combed(3), shade: 0.94, sway: Sway::Tail, pair: true },
]], pins: &[Pin::Tie([0.0, 14.4, 3.2], 3.0)] };
static WINIFRED: Wig = Wig { cap: 1.0, locks: &[&[
    Lock { p: &[[2.0, 14.2, -4.8], [-2.0, 14.4, -7.4], [-5.8, 12.2, -8.0], [-7.6, 9.4, -6.6]], w: [4.2, 5.0, 3.6], t: 2.0, out: [-0.2, 0.35, -1.0], made: Made::Waved(0.5, 1.5), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[2.2, 14.1, -5.0], [5.0, 13.2, -7.0], [7.4, 10.8, -6.2]], w: [3.6, 4.2, 3.2], t: 1.8, out: [0.3, 0.3, -1.0], made: Made::Waved(0.4, 1.2), shade: 0.95, sway: Sway::Head, pair: false },
    // set in rolls at the ears
    Lock { p: &[[8.2, 8.2, -3.8], [8.4, 5.2, -3.6]], w: [3.0, 3.3, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.0, 7.6, 0.0], [8.2, 4.0, 0.0]], w: [3.0, 3.4, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.94, sway: Sway::Side, pair: true },
    Lock { p: &[[7.2, 7.0, 4.2], [7.4, 3.0, 4.4]], w: [3.0, 3.4, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.98, sway: Sway::Side, pair: true },
    Lock { p: &[[4.4, 6.0, 7.2], [1.6, 5.6, 7.8]], w: [3.0, 3.4, 3.0], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[4.6, 3.0, 7.0], [1.6, 2.6, 7.6]], w: [3.0, 3.2, 2.8], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 0.94, sway: Sway::Head, pair: true },
    Lock { p: &[[0.0, 12.8, 6.3], [0.0, 10.0, 7.4], [0.0, 7.0, 7.6]], w: [5.0, 5.2, 4.8], t: 1.4, out: BACK, made: Made::Waved(0.4, 1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[4.4, 12.7, 5.8], [4.8, 10.0, 7.0], [4.8, 7.4, 7.0]], w: [4.4, 4.6, 4.2], t: 1.4, out: [0.4, 0.0, 1.0], made: Made::Waved(0.4, 1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[6.6, 12.6, 1.6], [7.5, 10.6, 1.8], [7.7, 8.0, 1.8]], w: [5.4, 5.6, 5.2], t: 1.4, out: OUT, made: Made::Waved(0.4, 1.0), shade: 0.98, sway: Sway::Head, pair: true },
]], pins: &[] };
static ODETTE: Wig = Wig { cap: 0.9, locks: &[UP, &[
    Lock { p: &[[0.2, 14.0, -4.8], [3.4, 13.8, -7.0], [6.2, 11.6, -7.2], [7.6, 9.0, -5.6]], w: [3.2, 3.8, 2.8], t: 1.4, out: [0.25, 0.4, -1.0], made: Made::Combed(2), shade: 1.0, sway: Sway::Head, pair: true },
    // a dancer's knot
    Lock { p: &[[-2.2, 15.6, 5.0], [2.2, 15.6, 5.0]], w: [4.6, 5.4, 4.6], t: 2.4, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[0.0, 17.4, 5.0], [0.0, 14.4, 5.0]], w: [4.2, 5.0, 4.6], t: 2.4, out: BACK, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: false },
], WISPS], pins: &[Pin::Drops] };
static PHILIPPA: Wig = Wig { cap: 1.05, locks: &[BLUNT, BOB, &[
    Lock { p: &[[6.7, 12.2, -4.2], [8.0, 8.0, -4.9], [7.4, 2.0, -5.0]], w: [3.0, 3.5, 3.0], t: 1.6, out: [0.8, 0.0, -0.7], made: Made::Rolled(-0.9), shade: 0.97, sway: Sway::Side, pair: true },
]], pins: &[] };
static CORDELIA: Wig = Wig { cap: 1.0, locks: &[CURTAIN, STRAIGHT, &[
    Lock { p: &[[7.0, 8.4, -4.4], [7.9, 4.4, -5.0], [7.6, -1.0, -5.0], [7.0, -6.4, -5.4]], w: [2.6, 2.9, 2.0], t: 1.6, out: OUT, made: Made::Plait(7), shade: 0.96, sway: Sway::Side, pair: true },
]], pins: &[] };
static DOROTHEA: Wig = Wig { cap: 1.0, locks: &[&[
    Lock { p: &[[0.2, 14.2, -4.6], [3.2, 13.9, -7.0], [6.0, 11.6, -7.5], [7.9, 8.6, -6.0]], w: [3.8, 4.5, 3.4], t: 1.8, out: [0.25, 0.35, -1.0], made: Made::Combed(3), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[1.0, 13.2, -6.5], [2.0, 11.6, -7.2], [2.6, 10.0, -7.1]], w: [1.6, 1.7, 1.0], t: 0.8, out: F, made: Made::Combed(1), shade: 1.05, sway: Sway::Head, pair: true },
    Lock { p: &[[7.2, 6.8, -2.0], [8.6, 2.4, -3.2], [8.8, -4.4, -4.4], [8.2, -10.6, -5.2]], w: [3.0, 3.4, 2.6], t: 2.0, out: OUT, made: Made::Plait(9), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[6.6, 12.5, 0.6], [7.5, 9.6, 0.2], [7.6, 6.6, -1.4]], w: [6.4, 6.0, 3.0], t: 1.4, out: OUT, made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[1.2, 12.8, 6.3], [3.6, 9.0, 7.2], [6.6, 6.2, 4.2]], w: [4.6, 5.0, 3.0], t: 1.4, out: BACK, made: Made::Combed(1), shade: 0.98, sway: Sway::Head, pair: true },
    Lock { p: &[[2.6, 7.8, 7.0], [4.6, 5.4, 6.8], [6.8, 4.6, 3.6]], w: [3.6, 4.0, 2.6], t: 1.2, out: BACK, made: Made::Combed(1), shade: 0.92, sway: Sway::Head, pair: true },
]], pins: &[Pin::Bow([8.2, -10.4, -5.4], 1.5), Pin::Bow([-8.2, -10.4, -5.4], 1.5)] };
static HENRIETTA: Wig = Wig { cap: 1.0, locks: &[UP, &[
    Lock { p: &[[0.0, 14.0, -5.4], [3.6, 13.6, -6.8], [6.6, 11.8, -6.2], [7.4, 8.8, -4.6]], w: [3.0, 3.6, 2.8], t: 1.2, out: [0.3, 0.4, -1.0], made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[1.6, 16.0, -1.0], [5.2, 15.6, -1.0]], w: [4.4, 5.0, 4.2], t: 2.4, out: F, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[7.0, 9.2, -4.8], [7.4, 5.0, -5.0], [7.2, 0.6, -4.6]], w: [1.6, 1.8, 1.2], t: 1.0, out: OUT, made: Made::Combed(2), shade: 0.95, sway: Sway::Side, pair: true },
]], pins: &[Pin::Clip([3.4, 13.4, -2.4], 0.4)] };
static JOSEPHINE: Wig = Wig { cap: 1.05, locks: &[CURLETS, &[
    Lock { p: &[[8.0, 9.8, -2.6], [8.4, 6.4, -2.8], [8.2, 2.8, -2.6]], w: [3.0, 3.4, 2.8], t: 1.8, out: OUT, made: Made::Ringlet(2.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.0, 9.4, 1.2], [8.2, 6.0, 1.4], [8.0, 2.4, 1.4]], w: [3.0, 3.4, 2.8], t: 1.8, out: OUT, made: Made::Ringlet(2.0), shade: 0.94, sway: Sway::Side, pair: true },
    Lock { p: &[[6.6, 9.4, 5.2], [6.8, 6.0, 5.8], [6.6, 2.2, 5.8]], w: [3.0, 3.4, 2.8], t: 1.8, out: BACK, made: Made::Ringlet(2.0), shade: 1.0, sway: Sway::Tail, pair: true },
    Lock { p: &[[3.4, 9.4, 7.4], [3.4, 6.0, 7.9], [3.3, 2.0, 7.7]], w: [3.0, 3.4, 2.8], t: 1.8, out: BACK, made: Made::Ringlet(2.0), shade: 0.95, sway: Sway::Tail, pair: true },
    Lock { p: &[[0.0, 9.4, 7.6], [0.0, 6.0, 8.1], [0.0, 1.8, 7.9]], w: [3.0, 3.4, 2.8], t: 1.8, out: BACK, made: Made::Ringlet(2.0), shade: 1.0, sway: Sway::Tail, pair: false },
]], pins: &[Pin::Kerchief] };
static LAVINIA: Wig = Wig { cap: 1.0, locks: &[SWEEP, LONG, &[
    Lock { p: &[[6.8, 9.4, -5.0], [8.4, 5.6, -5.6], [7.4, 0.6, -5.4], [8.4, -4.6, -5.6], [7.4, -9.6, -5.6]], w: [2.4, 2.9, 1.4], t: 1.4, out: [0.8, 0.0, -0.8], made: Made::Waved(0.6, 1.9), shade: 1.0, sway: Sway::Side, pair: true },
]], pins: &[] };
static MILLICENT: Wig = Wig { cap: 0.95, locks: &[&[
    Lock { p: &[[0.0, 14.0, -4.8], [3.0, 13.6, -6.9], [5.8, 11.5, -7.1], [7.4, 8.8, -5.6]], w: [3.2, 3.7, 2.4], t: 1.5, out: [0.25, 0.4, -1.0], made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: true },
], UP, &[
    Lock { p: &[[0.0, 9.4, 7.6], [0.0, 6.6, 8.8], [0.0, 3.8, 7.8]], w: [4.6, 5.4, 4.2], t: 2.2, out: BACK, made: Made::Rolled(-1.2), shade: 0.96, sway: Sway::Head, pair: false },
], WISPS], pins: &[Pin::Drops] };
static OTTILIE: Wig = Wig { cap: 1.0, locks: &[&[
    Lock { p: &[[0.0, 14.2, -4.6], [3.2, 14.0, -7.0], [6.2, 11.8, -7.6], [8.0, 8.6, -6.0]], w: [3.8, 4.6, 3.4], t: 1.9, out: [0.25, 0.35, -1.0], made: Made::Combed(3), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[8.0, 7.8, -4.2], [8.2, 4.8, -4.2]], w: [2.8, 3.0, 2.6], t: 1.6, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
], BOB], pins: &[Pin::Posy([0.0, 15.0, -3.2], 7)] };
static PRUDENCE: Wig = Wig { cap: 1.0, locks: &[&[
    Lock { p: &[[0.1, 14.0, -5.0], [3.2, 13.5, -6.9], [6.0, 11.2, -7.0], [7.4, 7.4, -5.6]], w: [3.6, 4.2, 3.2], t: 1.4, out: [0.25, 0.4, -1.0], made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
], STRAIGHT, FRAME], pins: &[] };
static SUSANNAH: Wig = Wig { cap: 1.15, locks: &[CURLETS, &[
    // close curls all over, rounder than the head
    Lock { p: &[[7.6, 13.0, -3.6], [8.6, 10.6, -3.4]], w: [2.8, 3.1, 2.8], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[8.8, 9.6, -3.2], [9.2, 6.8, -3.2]], w: [2.9, 3.2, 2.8], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.92, sway: Sway::Head, pair: true },
    Lock { p: &[[8.8, 5.8, -3.0], [8.4, 3.2, -2.8]], w: [2.8, 3.1, 2.6], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.6, 12.4, 0.2], [9.4, 9.4, 0.2]], w: [3.0, 3.3, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[9.4, 8.0, 0.4], [9.0, 4.6, 0.4]], w: [3.0, 3.3, 2.8], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.0, 11.6, 4.0], [8.8, 8.4, 4.2]], w: [3.0, 3.3, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[8.6, 7.0, 4.2], [8.0, 3.4, 4.2]], w: [3.0, 3.3, 2.8], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.93, sway: Sway::Side, pair: true },
    Lock { p: &[[5.4, 12.4, 7.0], [2.4, 12.6, 7.8]], w: [3.0, 3.4, 3.0], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[5.8, 9.2, 7.6], [2.2, 9.0, 8.6]], w: [3.1, 3.5, 3.1], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[5.8, 5.8, 7.6], [2.2, 5.6, 8.4]], w: [3.1, 3.4, 3.0], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 0.94, sway: Sway::Head, pair: true },
    Lock { p: &[[5.0, 3.0, 7.2], [1.8, 2.8, 7.8]], w: [2.8, 3.1, 2.7], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[5.4, 14.8, -1.8], [2.0, 15.4, -1.8]], w: [3.1, 3.5, 3.1], t: 1.8, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[5.4, 14.6, 2.6], [2.0, 15.2, 2.8]], w: [3.1, 3.5, 3.1], t: 1.8, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: true },
]], pins: &[Pin::Band(-1.2), Pin::Bow([-2.6, 16.6, -2.4], 1.6), Pin::Drops] };
static THEODORA: Wig = Wig { cap: 1.0, locks: &[&[
    Lock { p: &[[3.0, 14.0, -4.6], [-1.4, 14.6, -7.3], [-5.6, 12.0, -8.2], [-8.0, 6.6, -7.0]], w: [4.4, 5.4, 4.4], t: 1.9, out: [-0.2, 0.35, -1.0], made: Made::Combed(4), shade: 1.02, sway: Sway::Head, pair: false },
    Lock { p: &[[3.2, 13.9, -4.8], [5.6, 12.8, -6.8], [7.4, 10.2, -6.2]], w: [3.4, 3.9, 3.0], t: 1.7, out: [0.35, 0.3, -1.0], made: Made::Combed(3), shade: 0.96, sway: Sway::Head, pair: false },
    Lock { p: &[[-6.8, 9.8, -5.2], [-7.8, 5.6, -5.6], [-7.6, 0.6, -5.4]], w: [2.9, 3.2, 2.8], t: 1.3, out: [-0.8, 0.0, -0.8], made: Made::Combed(3), shade: 1.0, sway: Sway::Side, pair: false },
], STRAIGHT], pins: &[] };
static VERITY: Wig = Wig { cap: 1.0, locks: &[&[
    Lock { p: &[[2.6, 14.1, -4.6], [-1.6, 14.5, -7.2], [-5.6, 12.0, -8.0], [-8.0, 8.4, -6.6]], w: [4.2, 5.0, 3.8], t: 1.9, out: [-0.2, 0.35, -1.0], made: Made::Combed(3), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[2.8, 14.0, -4.8], [5.6, 12.6, -6.8], [7.8, 9.4, -6.2]], w: [3.4, 4.0, 3.2], t: 1.7, out: [0.35, 0.3, -1.0], made: Made::Combed(3), shade: 0.95, sway: Sway::Head, pair: false },
], BOB, FRAME], pins: &[Pin::Clip([-4.6, 14.2, -7.6], -0.45)] };
static WILHELMINA: Wig = Wig { cap: 1.1, locks: &[&[
    // a tower of it, over a cushion
    Lock { p: &[[0.0, 11.6, -7.2], [0.0, 16.4, -8.2], [0.0, 21.4, -5.2], [0.0, 22.2, 0.0]], w: [3.6, 4.4, 4.0], t: 2.4, out: [0.0, 0.3, -1.0], made: Made::Combed(1), shade: 1.03, sway: Sway::Head, pair: false },
    Lock { p: &[[3.2, 11.6, -7.0], [3.9, 16.2, -7.8], [3.6, 20.8, -4.8], [2.8, 21.8, 0.4]], w: [3.4, 4.3, 3.8], t: 2.4, out: [0.2, 0.3, -1.0], made: Made::Combed(1), shade: 0.96, sway: Sway::Head, pair: true },
    Lock { p: &[[6.2, 11.4, -5.4], [7.6, 16.0, -5.2], [6.6, 20.0, -2.4], [4.4, 21.2, 1.6]], w: [3.2, 4.2, 3.4], t: 2.2, out: [1.0, 0.3, -0.6], made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[6.9, 11.2, -0.6], [8.4, 15.6, 0.0], [7.0, 19.8, 1.6], [3.8, 21.2, 3.0]], w: [4.0, 4.8, 3.6], t: 2.2, out: OUT, made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[5.6, 10.8, 5.6], [6.4, 15.4, 7.0], [5.2, 19.6, 6.0], [2.6, 21.2, 3.8]], w: [4.4, 5.2, 3.8], t: 2.2, out: [0.6, 0.2, 1.0], made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[0.0, 10.6, 7.0], [0.0, 15.4, 8.6], [0.0, 20.0, 7.2], [0.0, 21.8, 3.0]], w: [4.4, 5.4, 4.0], t: 2.2, out: BACK, made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: false },
    Lock { p: &[[7.8, 10.4, -3.8], [8.6, 6.4, -4.2], [8.4, 1.8, -4.2], [8.0, -2.8, -4.0]], w: [2.8, 3.2, 2.6], t: 1.8, out: OUT, made: Made::Ringlet(3.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[7.8, 9.8, 1.6], [8.4, 5.6, 1.8], [8.2, 0.6, 1.8], [7.8, -4.2, 1.8]], w: [2.8, 3.2, 2.6], t: 1.8, out: OUT, made: Made::Ringlet(3.0), shade: 0.95, sway: Sway::Side, pair: true },
    Lock { p: &[[4.4, 9.4, 7.4], [4.8, 5.0, 8.0], [4.6, 0.0, 8.0], [4.2, -5.0, 7.8]], w: [2.8, 3.2, 2.6], t: 1.8, out: BACK, made: Made::Ringlet(3.0), shade: 1.0, sway: Sway::Tail, pair: true },
    Lock { p: &[[1.4, 9.4, 7.6], [1.6, 4.6, 8.4], [1.6, -0.6, 8.4], [1.4, -6.0, 8.2]], w: [2.8, 3.2, 2.6], t: 1.8, out: BACK, made: Made::Ringlet(3.0), shade: 0.95, sway: Sway::Tail, pair: true },
]], pins: &[Pin::Clip([3.2, 17.6, -8.4], 0.6), Pin::Drops] };

// ---------------------------------------------------------------- the models
/// The outline they share: small, narrow in the waist, and drawn by somebody who had been looking at dolls and dancers.
const DOLL: Build = Build { tall: 160.0, shoulder: -0.6, hip: 0.35, waist: -1.0, bust: 0.25, seat: 0.3, limb: 0.1, fat: 0.30, muscle: 0.30, head: 1.02, neck: 1.35, thick: [0.97, 0.86, 0.90], arms: 0.95, hands: 1.42, kilos: 41.0, ..HER };
const HAND: Can = Can { speed: 0.96, lift: 0.55, deft: 1.55, hit: 0.45, guard: 0.05, sight: 1.15, hearing: 1.35 };
const KIND: Mind = Mind { open: 0.55, consc: 0.74, extra: 0.52, agree: 0.76, neuro: 0.66, novelty: 0.42, aggro: 0.12, empathy: 0.80, self_control: 0.58, bond: 0.78, learn: 0.62, passion: 0.50, stray: 0.95 };
const CHINA: Paint = Paint { shell: 0xD9D6D5, second: 0xE6E8EE, trim: 0x8FB4D8, joint: 0xB8C4D0, rubber: 0x1E1F24, glow: 0xBFE2FF, livery: Livery::Plain, badge: Badge::None };

macro_rules! nan {
    ($id:literal $name:literal $price:literal $common:literal $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] Build { $($b:tt)* } Paint { $($p:tt)* } Mind { $($m:tt)* } Art { $($a:tt)* }) => {
        Model {
            id: $id, name: $name, maker: "Emmeline & Daughters", blurb: $blurb,
            build: Build { $($b)* ..DOLL }, paint: Paint { $($p)* ..CHINA }, can: HAND, mind: Mind { $($m)* ..KIND },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::Legs, arms: true, voice: Voice::She,
            art: Art_::Nan({ static A: Art = Art { $($a)* ..ART }; &A }),
        }
    };
}
use super::book::Art as Art_;

pub static MODELS: [Model; 20] = [
    nan!("clementine" "Clementine" 1450.0 9.0 "The one they are all named after. She will learn your children's names before you have shut the door, and she worries about getting them wrong."
        ["earnest" "caring" "nervous" "brave" "dutiful"] [Servant Librarian Teacher] [METRO KURO]
        Build {} Paint {} Mind { neuro: 0.70, empathy: 0.86, }
        Art { wig: &CLEMENTINE, hair: 0xE08A40, iris: 0x4E62DC, }),
    nan!("marigold" "Marigold" 1520.0 6.0 "Talks. To visitors, to the kettle, to herself, to a cat if there is one. A house with a Marigold in it has not been quiet since."
        ["cheerful" "chatty" "caring" "vain"] [Servant Waiter Keeper] [METRO]
        Build { bust: 0.5, hip: 0.6, } Paint { shell: 0xE2DBCB, trim: 0xD8B45A, } Mind { extra: 0.90, neuro: 0.50, novelty: 0.60, }
        Art { wig: &MARIGOLD, hair: 0xE0A838, iris: 0x5A5AE4, ribbon: 0xD8B45A, dress: 0xC88A2E, rouge: 0xE08078, }),
    nan!("rosemary" "Rosemary" 1580.0 6.0 "Has kept a garden, a ledger and other people's secrets for longer than she will say. Nothing surprises her, or she does not let on."
        ["wry" "patient" "gardener" "discreet"] [Gardener Servant Apothecary] [METRO YUKI]
        Build { tall: 162.0, } Paint { trim: 0x7A9A6A, } Mind { neuro: 0.38, extra: 0.40, consc: 0.80, self_control: 0.80, }
        Art { wig: &ROSEMARY, hair: 0x8E3E28, iris: 0x4A58CE, lid: 0.62, dress: 0x4E6A4C, ribbon: 0x7A9A6A, }),
    nan!("beatrix" "Beatrix" 1890.0 4.0 "Head housekeeper. She runs a finger along the shelf, and then she looks at the finger, and then at you."
        ["bossy" "proud" "careful" "tidy"] [Servant Clerk Keeper] [METRO KURO]
        Build { tall: 165.0, shoulder: -0.3, } Paint { trim: 0xC8A048, } Mind { agree: 0.50, neuro: 0.44, aggro: 0.30, consc: 0.90, extra: 0.62, }
        Art { wig: &BEATRIX, hair: 0xC89A20, iris: 0x4A60E0, ribbon: 0x2E3E8E, dress: 0x2E3A66, lashes: 4, }),
    nan!("tabitha" "Tabitha" 1640.0 6.0 "Does what she is asked, exactly what she is asked, and watches to see what happens."
        ["deadpan" "sly" "bookish" "loyal"] [Barkeep Dealer Librarian] [KURO METRO]
        Build { tall: 161.0, waist: -1.2, } Paint { trim: 0xB85A3A, } Mind { agree: 0.55, neuro: 0.42, open: 0.72, extra: 0.34, novelty: 0.62, }
        Art { wig: &TABITHA, hair: 0xC4502A, iris: 0x3E4ED0, lid: 0.55, lashes: 4, ribbon: 0x2A2A30, dress: 0x2C2E38, }),
    nan!("winifred" "Winifred" 1380.0 5.0 "An older line, with an older line's manners. She has buried three families, and still sets a place for one of them."
        ["gentle" "old-fashioned" "storyteller" "grieving"] [Nurse Servant Teacher] [METRO YUKI DEEP]
        Build { tall: 157.0, hip: 0.7, bust: 0.6, } Paint { shell: 0xDDD8D0, trim: 0x9AB0C4, } Mind { empathy: 0.88, bond: 0.90, }
        Art { wig: &WINIFRED, hair: 0x8C97A8, iris: 0x7AB8DC, ribbon: 0x9AB0C4, dress: 0x4C5E7E, ears: Ears::Horns, }),
    nan!("odette" "Odette" 2350.0 2.5 "Built for the stage of an opera house that has since burnt down. She was the last thing carried out, and she has not danced since where anybody could see."
        ["graceful" "melancholy" "dreamer" "proud"] [Dancer Actor Servant] [METRO KURO]
        Build { tall: 164.0, limb: 0.9, bust: -0.4, waist: -1.3, } Paint { shell: 0xDEDCDC, trim: 0xA8B0E0, livery: Livery::Piping, second: 0xDFE2F2, } Mind { open: 0.82, passion: 0.76, extra: 0.38, neuro: 0.68, }
        Art { wig: &ODETTE, hair: 0xE8E4DC, iris: 0x7C88E2, dress: 0x6E76B4, lips: Some(0xC8707A), lashes: 4, ribbon: 0xDFE2F2, }),
    nan!("philippa" "Philippa" 1560.0 7.0 "Made for libraries. She has read everything in this one, and would be so glad if you were to ask her about it."
        ["bookish" "shy" "curious" "dutiful"] [Librarian Scholar Teacher] [METRO KURO YUKI]
        Build { tall: 158.0, } Paint { shell: 0xDED8CC, trim: 0x8A6A42, } Mind { open: 0.88, extra: 0.30, learn: 0.86, neuro: 0.68, }
        Art { wig: &PHILIPPA, hair: 0x6A3A24, iris: 0x4EB46A, dress: 0x5A3E2C, ribbon: 0x8A6A42, }),
    nan!("cordelia" "Cordelia" 1720.0 3.5 "Goes about with her eyes shut, humming, and has never been known to walk into anything. If she opens them, turn round."
        ["dreamer" "devout" "quiet" "gentle"] [Servant Nurse Monk] [YUKI METRO]
        Build { tall: 159.0, } Paint { trim: 0x6A6A78, } Mind { extra: 0.28, open: 0.80, neuro: 0.48, self_control: 0.76, }
        Art { wig: &CORDELIA, hair: 0x26242A, iris: 0x9A8AD8, lid: 0.0, lashes: 0, dress: 0x33303C, lips: Some(0xB8505A), }),
    nan!("dorothea" "Dorothea" 1410.0 5.0 "Sent out to a farm, and came back with opinions about cows. Not afraid of weather, or of mud, or, much, of you."
        ["hearty" "curious" "outdoors" "brave"] [Dairy Gardener Herder Baker] [METRO DEEP]
        Build { tall: 163.0, hip: 0.6, muscle: 0.42, } Paint { shell: 0xE0D8C8, trim: 0x6AA8D8, } Mind { neuro: 0.42, novelty: 0.70, extra: 0.68, }
        Art { wig: &DOROTHEA, hair: 0xE08050, iris: 0x54AEE0, ribbon: 0x6AA8D8, dress: 0x7A9CC4, freckles: true, }),
    nan!("henrietta" "Henrietta" 1690.0 4.5 "Archivist. Everything has a place, and if it has not she will stand there holding it until somebody says where."
        ["strict" "careful" "bookish" "tidy"] [Scribe Librarian Clerk Banker] [METRO KURO]
        Build { tall: 164.0, bust: -0.2, } Paint { shell: 0xDAD5C8, trim: 0xB8923E, } Mind { consc: 0.94, open: 0.60, extra: 0.30, agree: 0.56, novelty: 0.22, }
        Art { wig: &HENRIETTA, hair: 0x7A6450, iris: 0x8AB858, ribbon: 0xB8923E, dress: 0x4A4238, specs: true, }),
    nan!("josephine" "Josephine" 1500.0 4.5 "Mends things. It started with the clock, and then she did her own left hand, and now people come from the next street."
        ["maker" "cheerful" "stubborn" "brave"] [Mechanic Servant Engineer] [KURO METRO DEEP]
        Build { tall: 160.0, muscle: 0.45, shoulder: 0.0, } Paint { shell: 0xDCD2BE, trim: 0xC8963A, joint: 0xC8A868, } Mind { neuro: 0.36, novelty: 0.66, consc: 0.70, aggro: 0.26, }
        Art { wig: &JOSEPHINE, hair: 0x3E241C, iris: 0xE09028, ribbon: 0xC03028, dress: 0x35508E, lips: Some(0xB84A40), }),
    nan!("lavinia" "Lavinia" 2100.0 2.5 "Writes verses, and leaves them where they will be found: under a plate, in a glove, inside the piano."
        ["poet" "dreamer" "romantic" "melancholy"] [Scribe Librarian Actor] [KURO YUKI]
        Build { tall: 163.0, limb: 0.6, } Paint { shell: 0xDCD8DA, trim: 0xA888C8, livery: Livery::Florets, second: 0xC4B0D8, } Mind { open: 0.94, passion: 0.80, consc: 0.52, extra: 0.42, }
        Art { wig: &LAVINIA, hair: 0x9A7EB8, iris: 0x9A50E0, ribbon: 0xA888C8, dress: 0x6A5290, }),
    nan!("millicent" "Millicent" 1290.0 6.5 "Says sorry to doors. Whoever had her first has a good deal to answer for, and she will tell you that he had his reasons."
        ["timid" "apologetic" "caring" "careful"] [Servant Waiter Nurse] [METRO KURO DEEP]
        Build { tall: 156.0, bust: -0.3, } Paint { trim: 0x9AC0E0, } Mind { neuro: 0.86, extra: 0.26, agree: 0.88, aggro: 0.05, }
        Art { wig: &MILLICENT, hair: 0xC09A62, iris: 0x7AA8E8, dress: 0x7E9CC8, }),
    nan!("ottilie" "Ottilie" 1540.0 5.0 "Painted by hand, by a woman who did plates. Winds up at the back. She knows it is a joke; she likes it when people turn the key."
        ["cheerful" "playful" "vain" "trusting"] [Keeper Baker Servant] [METRO]
        Build { tall: 158.0, hip: 0.5, } Paint { shell: 0xDCDDE0, second: 0x4A6AB0, trim: 0x5A7ABC, livery: Livery::Florets, } Mind { neuro: 0.44, extra: 0.78, novelty: 0.58, }
        Art { wig: &OTTILIE, hair: 0xE8C858, iris: 0x3E92E4, ribbon: 0x4A6AB0, dress: 0x3E60A8, lips: Some(0xC86068), key: true, }),
    nan!("prudence" "Prudence" 1480.0 5.0 "Will not run in the house, or in a fire. Has carried people out of two."
        ["formal" "careful" "steady" "loyal"] [Clerk Servant Nurse Banker] [METRO KURO]
        Build { tall: 165.0, shoulder: -0.2, } Paint { trim: 0x7A86A8, } Mind { self_control: 0.92, consc: 0.86, neuro: 0.40, extra: 0.32, }
        Art { wig: &PRUDENCE, hair: 0x2A2A2E, iris: 0x6A7CC0, dress: 0x303848, ears: Ears::Buttons, }),
    nan!("susannah" "Susannah" 1620.0 4.5 "Sings while she works. Has been told to stop, in four languages, and has learnt songs in all of them."
        ["musical" "warm" "bold" "caring"] [Minstrel Cook Servant Barista] [METRO DEEP]
        Build { tall: 162.0, hip: 0.8, bust: 0.7, } Paint { shell: 0xE4DAC6, trim: 0x3E9A92, } Mind { extra: 0.82, neuro: 0.34, passion: 0.70, aggro: 0.24, }
        Art { wig: &SUSANNAH, hair: 0x5A3222, iris: 0xE8AA30, ribbon: 0x2E8E86, dress: 0x2E6E72, lips: Some(0xA84A48), }),
    nan!("theodora" "Theodora" 1980.0 3.0 "Counts things. Steps, spoons, exits. She has worked out what you are going to say, and is waiting for you to get there."
        ["analytical" "cool" "bookish" "watchful"] [Scientist Clerk Librarian Medic] [KURO METRO]
        Build { tall: 164.0, bust: -0.3, waist: -1.2, } Paint { shell: 0xDCDEDF, trim: 0x5AC0A8, glow: 0x9AFFE0, } Mind { open: 0.76, learn: 0.92, empathy: 0.55, neuro: 0.36, extra: 0.28, self_control: 0.84, }
        Art { wig: &THEODORA, hair: 0xB4BEC8, iris: 0x34C89A, ribbon: 0x5AC0A8, dress: 0x3E5A62, ears: Ears::Horns, }),
    nan!("verity" "Verity" 1470.0 5.0 "Cannot lie. It was thought to be a fault, and then it was thought to be a feature, and now nobody will tell her anything."
        ["honest" "blunt" "stubborn" "loyal"] [Clerk Reporter Servant Judge] [METRO KURO]
        Build { tall: 161.0, } Paint { shell: 0xDBD7D0, trim: 0xD0A040, } Mind { agree: 0.44, neuro: 0.46, aggro: 0.30, consc: 0.82, }
        Art { wig: &VERITY, hair: 0x5A3E2C, iris: 0x5A74D0, ribbon: 0xD0A040, dress: 0x5E3A44, }),
    nan!("wilhelmina" "Wilhelmina" 2600.0 2.0 "She has been dropped down a marble staircase, and was put together again with gold by an admirer. She tells it better every time."
        ["grand" "storyteller" "vain" "generous"] [Actor Servant Jeweller] [METRO KURO]
        Build { tall: 164.0, hip: 0.5, bust: 0.5, waist: -1.3, } Paint { shell: 0xE0DCD6, trim: 0xD0A84A, joint: 0xC8B078, } Mind { extra: 0.88, open: 0.74, neuro: 0.46, passion: 0.72, }
        Art { wig: &WILHELMINA, hair: 0xE6D49A, iris: 0x6AAEE8, ribbon: 0xD0A84A, dress: 0x7A2E4A, gold: true, lashes: 4, lips: Some(0xC05A62), }),
];

fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { Art_::Nan(a) => a, _ => &MODELS_ART }
}
static MODELS_ART: Art = ART;

// ---------------------------------------------------------------- how she is put together

/// Thinner toward both ends of a length of limb, fullest a third of the way down it.
fn spindle(r: f32, a: f32, b: f32, ends: [f32; 2], full: f32) -> f32 {
    let t = ((r - a) / (b - a)).clamp(0.0, 1.0);
    let u = if t < full { t / full } else { 1.0 - (t - full) / (1.0 - full) };
    let e = if t < full { ends[0] } else { ends[1] };
    e + (1.0 - e) * (1.0 - (1.0 - u) * (1.0 - u))
}
fn slim(q: Sec, k: f32, round: f32) -> Sec {
    Kit::round(Sec { hw: q.hw * k, hf: q.hf * k, hb: q.hb * k, ..q }, round)
}

pub fn part(k: &mut Kit) {
    let a = art(&k.l);
    match k.seat {
        Seat::Head => head(k, a),
        Seat::Torso => torso(k, a),
        Seat::ArmL | Seat::ArmR => arm(k),
        Seat::LegL | Seat::LegR => leg(k),
    }
}

fn head(k: &mut Kit, a: &Art) {
    let h = W::one(B::Head);
    let hk = k.hk();
    let open = shell::open(&k.l);
    // the box of it: sides, back and lid. The front is a plate of its own
    {
        let uv = crate::body::paint::Layer::Skin.uv(crate::body::paint::HEAD);
        let s = k.s;
        k.b.loft(&crate::body::mesh::rows(0.0, 13.0, 1.0), &|r| Sec { ch: s.head(r).ch + 0.35 * hk, ..s.head(r) }, &|_| 0.0, &|_, _| h, uv, Some(&|i, _| i > 1));
        let v = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
        k.b.cap(&k.s.head(0.0), 0.0, true, h, v(crate::body::paint::HEAD_TOP), Vec2::splat(13.0));
        k.b.cap(&k.s.head(13.0), 0.0, false, h, v(crate::body::paint::HEAD_BOT), Vec2::splat(13.0));
    }
    let front = k.s.head(6.0);
    let z = front.cz - front.hf;
    let (w, top, low) = (k.s.head_w * 0.5, k.s.chin + 12.75 * hk, k.s.chin + 0.30 * hk);
    // a black gasket, and the face let into it
    let y = (top + low) * 0.5;
    k.plate(Vec3::new(0.0, y, z + 0.05 * hk), Vec3::new(w * 2.0 - 0.10 * hk, top - low + 0.30 * hk, 0.62 * hk), Quat::IDENTITY, Dab::Black, h);
    let e = 0.30 * hk;
    let zf = z - 0.40 * hk;
    let p = |x: f32, y: f32| Vec3::new(x, y, zf);
    k.screen([p(w - e, top - e * 0.3), p(-w + e, top - e * 0.3), p(-w + e, low + e * 0.6), p(w - e, low + e * 0.6)], [0.0, 1.0], [0.0, 1.0]);
    // (and the thickness of it, so that it is a plate and not a picture)
    for (c, s) in [(Vec3::new(0.0, low + e * 0.5, zf + 0.12 * hk), Vec3::new((w - e) * 2.0, 0.16 * hk, 0.24 * hk)), (Vec3::new(w - e, y, zf + 0.12 * hk), Vec3::new(0.14 * hk, top - low - e, 0.24 * hk)), (Vec3::new(-w + e, y, zf + 0.12 * hk), Vec3::new(0.14 * hk, top - low - e, 0.24 * hk))] {
        k.plate(c, s, Quat::IDENTITY, Dab::ShellDark, h);
    }
    // a small nose, that catches the light
    k.wedge(k.head(0.0, 3.35, 0.0) * Vec3::new(1.0, 1.0, 0.0) + Vec3::Z * (zf - 0.10 * hk), Vec3::new(0.62, 0.72, 0.42) * hk, rx(16.0), Vec2::new(1.25, 1.2), Dab::ShellDark, h);
    // lashes: drawn on the plate they would be lines, and these are something one could count
    let n = a.lashes as i32 + (k.cast.lash > 1.0) as i32;
    if a.lashes > 0 {
        for side in [1.0f32, -1.0] {
            for i in 0..n {
                let t = i as f32 / (n - 1).max(1) as f32;
                let ang = 0.20 + 1.05 * t;
                let c = Vec3::new(side * 2.72 * k.s.head_w / 13.0, k.s.chin + 6.55 * hk, zf - 0.12 * hk);
                let d = Vec3::new(side * ang.cos(), ang.sin(), -0.18);
                let long = (1.55 + 0.45 * (1.0 - t) + 0.12 * k.cast.lash.clamp(-1.5, 2.0)) * hk;
                let root = c + Vec3::new(d.x * 2.02, d.y * 2.42, 0.0) * hk;
                k.wedge(root + d * long * 0.5, Vec3::new(0.34 * hk, long, 0.22 * hk), Quat::from_rotation_z(-side * (std::f32::consts::FRAC_PI_2 - ang)) * rx(-10.0), Vec2::new(1.15, 1.0), Dab::Black, h);
            }
        }
    }
    // at the sides, where one would look for ears
    for side in [1.0f32, -1.0] {
        let out = Vec3::X * side;
        let c = k.head(6.55 * side, 5.0, 0.8);
        match a.ears {
            Ears::Cups => {
                k.cone(c + out * 0.85 * hk, c, 1.25 * hk, 1.62 * hk, 10, Dab::ShellLight, Dab::Shell, h);
                k.hub(c + out * 0.95 * hk, out, 0.72 * hk, 0.46 * hk, 8, Dab::Trim, Dab::Joint, h);
            }
            Ears::Horns => {
                // a little trumpet to hear with
                k.cone(c + out * 1.9 * hk + Vec3::Y * 0.5 * hk, c, 1.55 * hk, 0.62 * hk, 10, Dab::Joint, Dab::Black, h);
                k.collar(c + out * 1.86 * hk + Vec3::Y * 0.48 * hk, out + Vec3::Y * 0.26, 1.72 * hk, 0.24 * hk, Dab::Trim, h);
            }
            Ears::Buttons => {
                k.hub(c + out * 0.3 * hk, out, 1.35 * hk, 0.7 * hk, 10, Dab::ShellDark, Dab::ShellLight, h);
                for (dy, dz) in [(0.36f32, 0.36f32), (-0.36, 0.36), (0.36, -0.36), (-0.36, -0.36)] {
                    k.hub(c + out * 0.66 * hk + Vec3::new(0.0, dy, dz) * hk, out, 0.17 * hk, 0.14 * hk, 6, Dab::Black, Dab::Black, h);
                }
            }
        }
        // the pin the jaw turns on, with a slot for a screwdriver
        let p = k.head(6.5 * side, 1.9, 2.6);
        k.block(p + out * 0.22 * hk, Vec3::new(0.62, 1.30, 1.30) * hk, Quat::IDENTITY, 0.2 * hk, Dab::Trim, h);
        k.plate(p + out * 0.56 * hk, Vec3::new(0.10, 0.22, 0.98) * hk, rx(40.0), Dab::Black, h);
    }
    // the port at the nape
    let p = k.head(0.0, 1.9, 6.5);
    k.block(p + Vec3::Z * 0.12 * hk, Vec3::new(2.5, 1.7, 0.6) * hk, Quat::IDENTITY, 0.18 * hk, Dab::Joint, h);
    k.plate(p + Vec3::Z * 0.44 * hk, Vec3::new(1.25, 0.78, 0.12) * hk, Quat::IDENTITY, Dab::Black, h);
    if open {
        // what one can see through the holes in it
        let c = k.head(0.0, 6.4, 0.6);
        k.block(c, Vec3::new(8.4, 8.6, 8.2) * hk, Quat::IDENTITY, 1.2 * hk, Dab::Black, h);
        for (x, y, z, r, ax) in [(4.4f32, 8.0f32, 1.0f32, 2.4f32, Vec3::X), (-4.5, 6.0, 2.0, 2.8, Vec3::X), (1.0, 11.0, -0.5, 2.5, Vec3::Y), (-1.0, 7.2, 5.2, 2.7, Vec3::Z)] {
            let at = k.head(x, y, z);
            k.cog(at, ax, r * hk, 0.5 * hk, 9, if x > 0.0 { Dab::Joint } else { Dab::JointDark }, h);
        }
        for side in [1.0f32, -1.0] {
            let at = k.head(side * 2.7, 6.5, -4.8);
            k.ball(at, Vec3::splat(1.75 * hk), Dab::ShellLight, h);
            let (a, b, c) = (k.head(side * 2.7, 6.5, -3.4), k.head(side * 1.6, 7.6, -0.6), k.head(side * 0.6, 5.0, 2.6));
            k.hose(&[a, b, c], 0.28 * hk, Dab::Wire, &|_| h);
        }
    }
    // the lower end of it, that goes into a neck
    let c = Vec3::new(0.0, k.s.chin - 0.05 * hk, 0.35 * k.k);
    k.collar(c, Vec3::Y, 1.95 * hk, 0.55 * hk, Dab::Trim, W::mix(B::Neck, B::Head, 0.6));
    pins(k, a);
}

/// Ribbons and things in her hair.
fn pins(k: &mut Kit, a: &Art) {
    let h = W::one(B::Head);
    let hk = k.hk();
    if k.clad.hat || k.l.grade <= 1 {
        return;
    }
    for p in a.wig.pins {
        match *p {
            Pin::Bow(at, size) => {
                let side = if at[0].abs() < 3.0 { 0.0 } else { at[0].signum() };
                let c = k.head(at[0], at[1], at[2]);
                let w = if at[1] < 0.0 { W::one(if side > 0.0 { B::LockR2 } else { B::LockL2 }) } else { h };
                bow(k, c, Quat::from_rotation_y(-side * 0.5), size * hk, w);
            }
            Pin::Band(z) => {
                let s = 12;
                for i in 0..s {
                    let (a0, a1) = ((i as f32 / s as f32 - 0.5) * 3.3, ((i + 1) as f32 / s as f32 - 0.5) * 3.3);
                    let at = |a: f32| k.head(a.sin() * 8.4, 7.4 + a.cos() * 8.6, z);
                    let (p, q) = (at(a0), at(a1));
                    k.plate((p + q) * 0.5, Vec3::new((p - q).length() * 1.1, 0.5 * hk, 1.8 * hk), Quat::from_rotation_arc(Vec3::NEG_X, (q - p).normalize_or(Vec3::X)), Dab::Own, h);
                }
            }
            Pin::Clip(at, tilt) => {
                let c = k.head(at[0], at[1], at[2]);
                k.block(c, Vec3::new(3.4, 0.95, 0.6) * hk, Quat::from_rotation_z(tilt), 0.2 * hk, Dab::Trim, h);
            }
            Pin::Posy(at, n) => {
                for i in 0..n {
                    let t = i as f32 / (n - 1).max(1) as f32 * 2.0 - 1.0;
                    let c = k.head(at[0] + t * 6.4, at[1] - t * t * 2.0, at[2]);
                    for j in 0..5 {
                        let g = j as f32 / 5.0 * std::f32::consts::TAU;
                        k.plate(c + Vec3::new(g.cos() * 0.52, g.sin() * 0.52, -0.1) * hk, Vec3::new(0.62, 0.62, 0.32) * hk, Quat::from_rotation_z(g), Dab::Own, h);
                    }
                    k.plate(c - Vec3::Z * 0.3 * hk, Vec3::new(0.46, 0.46, 0.34) * hk, Quat::IDENTITY, Dab::Trim, h);
                }
            }
            Pin::Drops => {
                for side in [1.0f32, -1.0] {
                    let c = k.head(side * 7.0, 2.9, -1.0);
                    k.rod(c + Vec3::Y * 0.9 * hk, c, 0.12 * hk, Dab::Trim, h);
                    k.ball(c - Vec3::Y * 0.35 * hk, Vec3::splat(0.55 * hk), Dab::ShellLight, h);
                }
            }
            Pin::Tie(at, r) => {
                let c = k.head(at[0], at[1], at[2]);
                k.collar(c, Vec3::new(0.0, 1.0, 0.15), r * 0.72 * hk, 0.9 * hk, Dab::Own, h);
            }
            Pin::Kerchief => {
                // folded over the crown and knotted on top
                for i in 0..10 {
                    let (a0, a1) = ((i as f32 / 10.0 - 0.5) * 3.5, ((i + 1) as f32 / 10.0 - 0.5) * 3.5);
                    let at = |a: f32| k.head(a.sin() * 8.7, 6.4 + a.cos() * 8.9, -3.6 + 2.6 * (1.0 - a.cos()));
                    let (p, q) = (at(a0), at(a1));
                    k.plate((p + q) * 0.5, Vec3::new((p - q).length() * 1.12, 0.7 * hk, 3.0 * hk), Quat::from_rotation_arc(Vec3::NEG_X, (q - p).normalize_or(Vec3::X)), Dab::Own, h);
                }
                let c = k.head(0.0, 16.0, -4.6);
                bow(k, c, rx(-20.0), 1.9 * hk, h);
            }
            Pin::Specs => {}
        }
    }
    if a.specs {
        let zf = k.s.head(6.0).cz - k.s.head(6.0).hf - 0.85 * hk;
        for side in [1.0f32, -1.0] {
            let c = Vec3::new(side * 2.72 * k.s.head_w / 13.0, k.s.chin + 6.4 * hk, zf);
            for (d, s) in [(Vec3::Y * 2.7, Vec3::new(5.0, 0.34, 0.34)), (Vec3::Y * -2.7, Vec3::new(5.0, 0.34, 0.34)), (Vec3::X * 2.35, Vec3::new(0.34, 5.4, 0.34)), (Vec3::X * -2.35, Vec3::new(0.34, 5.4, 0.34))] {
                k.plate(c + d * hk, s * hk, Quat::IDENTITY, Dab::Trim, h);
            }
            let t = k.head(side * 6.9, 6.9, -2.8);
            k.plate(t, Vec3::new(0.3, 0.4, 8.6) * hk, Quat::IDENTITY, Dab::Trim, h);
        }
        k.plate(Vec3::new(0.0, k.s.chin + 6.9 * hk, zf), Vec3::new(1.2, 0.34, 0.34) * hk, Quat::IDENTITY, Dab::Trim, h);
    }
}

/// A bow with two loops and two ends.
fn bow(k: &mut Kit, c: Vec3, q: Quat, s: f32, w: W) {
    k.block(c + q * Vec3::new(0.0, 0.0, -0.18) * s, Vec3::new(0.62, 0.72, 0.62) * s, q, 0.12 * s, Dab::Own, w);
    for side in [1.0f32, -1.0] {
        k.wedge(c + q * Vec3::new(side * 0.98, 0.24, 0.0) * s, Vec3::new(0.95, 1.5, 0.44) * s, q * Quat::from_rotation_z(side * 1.32), Vec2::new(0.45, 1.0), Dab::Own, w);
        k.wedge(c + q * Vec3::new(side * 0.42, -0.98, 0.05) * s, Vec3::new(0.46, 1.5, 0.22) * s, q * Quat::from_rotation_z(side * 0.32), Vec2::new(1.5, 1.0), Dab::Own, w);
    }
}

fn torso(k: &mut Kit, a: &Art) {
    let u = k.k;
    let s = k.s;
    if shell::open(&k.l) {
        k.torso_frame(Works::Clock);
    }
    // neck, bust, and hips, each a casting of its own; between them a waist that bends
    k.shell_of(Part::Neck, 0.0, 4.0, &|_| 0.0, &|q, _| slim(q, 0.80, 1.0));
    let bust = |q: Sec, r: f32| slim(q, if r < 1.0 { 0.80 + 0.20 * r } else { 1.0 - 0.10 * ((r - 7.4) / 2.0).clamp(0.0, 1.0) }, 0.62);
    k.shell_of(Part::Torso, 0.0, 9.4, &|_| 0.0, &bust);
    let top = bust(s.torso(0.0), 0.0);
    k.lid_of(&top, 0.0, true, Dab::ShellLight, W::one(B::Chest));
    let low = bust(s.torso(9.4), 9.4);
    k.lid_of(&low, 0.0, false, Dab::Black, W::one(B::Spine));
    let hips = |q: Sec, r: f32| slim(q, 0.84 + 0.16 * ((r - 11.0) / 2.4).clamp(0.0, 1.0), 0.62);
    k.shell_of(Part::Torso, 11.0, 20.0, &|_| 0.0, &hips);
    k.lid_of(&hips(s.torso(11.0), 11.0), 0.0, true, Dab::Black, W::one(B::Spine));
    k.lid_of(&hips(s.torso(20.0), 20.0), 0.0, false, Dab::ShellDark, W::one(B::Pelvis));
    let (q, c) = (s.torso(10.2), Vec3::new(0.0, s.torso(10.2).y, 0.0));
    k.dome(c, Vec3::new(q.hw * 0.86, 2.0 * u, (q.hf + q.hb) * 0.45), Quat::IDENTITY, -0.8, 0.8, 5, 12, Dab::Rubber, W::one(B::Spine));
    for d in [-0.62f32, 0.0, 0.62] {
        let r = (1.0 - (d / 2.0).powi(2)).sqrt();
        let e = Sec { y: c.y + d * u, hw: q.hw * 0.90 * r, hf: q.hf * 0.90 * r, hb: q.hb * 0.90 * r, ..Kit::round(q, 0.8) };
        let w = W::one(B::Spine);
        let uv = k.dab(Dab::JointDark);
        let ring = [e.y + 0.16 * u, e.y - 0.16 * u].map(|y| Sec { y, ..e }.ring(0.0));
        for i in 0..12 {
            let j = (i + 1) % 12;
            let m = |p: Vec3, a: f32, b: f32| crate::body::mesh::V { p, uv: uv + Vec2::new(a, b), w, c: [255; 4] };
            k.b.quad(m(ring[0][i], 0.5, 2.0), m(ring[1][i], 0.5, 4.0), m(ring[1][j], 6.0, 4.0), m(ring[0][j], 6.0, 2.0));
        }
    }
    // shoulders: a gasket, and a hollow for the ball
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = s.arm_at(side);
        let c = Vec3::new(side * (s.torso(1.8).hw * 0.96), at.joint - 0.1 * u, 0.0);
        k.hub(c, Vec3::X * side, 1.72 * u, 0.7 * u, 12, Dab::Black, Dab::Rubber, W::one(B::Chest));
        if k.bare[1 + i] {
            k.socket(c + Vec3::X * side * 0.1 * u, Vec3::X * side, 1.45 * u, W::one(B::Chest));
        }
        let l = s.leg_at(side);
        if k.bare[3 + i] {
            k.socket(Vec3::new(side * l.x, s.torso(19.6).y, 0.0), Vec3::NEG_Y, 1.9 * u, W::one(B::Pelvis));
        }
    }
    if k.bare[0] {
        let c = Vec3::new(0.0, s.shoulder + 0.7 * u, 0.35 * u);
        k.socket(c, Vec3::Y, 1.5 * u, W::one(B::Neck));
    }
    if a.key && !k.clad.chest {
        let c = Vec3::new(0.0, s.torso(5.0).y, s.torso(5.0).hb);
        key(k, c, u);
    }
}

/// It turns while she goes: slowly, and more slowly toward evening.
fn key(k: &mut Kit, c: Vec3, u: f32) {
    let w = W::one(B::Chest);
    k.hub(c, Vec3::Z, 1.0 * u, 0.4 * u, 10, Dab::Joint, Dab::JointDark, w);
    k.rod(c, c + Vec3::Z * 2.6 * u, 0.36 * u, Dab::Joint, w);
    for side in [1.0f32, -1.0] {
        k.hub(c + Vec3::new(side * 1.25, 0.0, 2.7) * u, Vec3::Z, 1.15 * u, 0.42 * u, 10, Dab::Trim, Dab::Trim, w);
        k.hub(c + Vec3::new(side * 1.25, 0.0, 2.7) * u, Vec3::Z, 0.55 * u, 0.48 * u, 8, Dab::Black, Dab::Black, w);
    }
}

fn arm(k: &mut Kit) {
    let a = k.arm();
    let u = k.k;
    let [_, up, fo, ha, ..] = a.upper;
    let sd = k.side() as i8;
    if shell::open(&k.l) {
        k.arm_frame(Works::Clock);
    }
    // a ball at the shoulder, polished
    k.ball(a.shoulder + Vec3::Y * 0.15 * u, Vec3::new(1.55, 1.62, 1.62) * u, Dab::Joint, W::one(up));
    k.collar(a.shoulder - Vec3::Y * 1.05 * u, Vec3::Y, 1.42 * u, 0.34 * u, Dab::Rubber, W::one(up));
    let p = Part::Arm(sd);
    let hi = |q: Sec, r: f32| slim(q, spindle(r, 2.4, 8.7, [0.80, 0.78], 0.34), 0.75);
    k.shell_of(p, 2.4, 8.7, &|_| 0.0, &hi);
    k.lid_of(&hi(k.s.arm(k.side(), 2.4), 2.4), 0.0, true, Dab::ShellLight, W::one(up));
    k.lid_of(&hi(k.s.arm(k.side(), 8.7), 8.7), 0.0, false, Dab::ShellDark, W::one(up));
    k.ball(a.elbow, Vec3::new(1.12, 1.22, 1.25) * u, Dab::ShellDark, W::one(fo));
    for side in [1.0f32, -1.0] {
        k.hub(a.elbow + Vec3::X * side * 1.08 * u, Vec3::X * side, 0.52 * u, 0.26 * u, 8, Dab::Trim, Dab::Joint, W::one(fo));
    }
    let lo = |q: Sec, r: f32| slim(q, spindle(r, 10.4, 18.5, [0.80, 0.70], 0.30), 0.75);
    k.shell_of(p, 10.4, 18.5, &|_| 0.0, &lo);
    k.lid_of(&lo(k.s.arm(k.side(), 10.4), 10.4), 0.0, true, Dab::ShellLight, W::one(fo));
    k.lid_of(&lo(k.s.arm(k.side(), 18.5), 18.5), 0.0, false, Dab::ShellDark, W::one(fo));
    // a ring of light at the wrist
    let w = a.wrist + Vec3::Y * 0.35 * u;
    k.collar(w, Vec3::Y, 1.02 * u, 0.42 * u, Dab::Glow, W::one(ha));
    k.ball(w - Vec3::Y * 0.35 * u, Vec3::splat(0.82 * u), Dab::Trim, W::one(ha));
    hand(k, a.wrist, a.hand, u, Dab::Shell, Dab::ShellDark);
}

/// Five fingers, three joints to each. The palm faces the body and the thumb goes forward, as an arm hangs.
pub fn hand(k: &mut Kit, wrist: Vec3, long: f32, u: f32, skin: Dab, gap: Dab) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    // (a left hand on the right has its thumb behind)
    let fore = k.side() * k.made();
    let side = k.side();
    let palm = long * 0.44;
    let wide = 2.35 * u;
    let c = wrist - Vec3::Y * (0.35 * u + palm * 0.5);
    k.block(c, Vec3::new(1.02 * u, palm, wide), Quat::IDENTITY, 0.26 * u, skin, W::one(ha));
    k.plate(c - Vec3::X * side * 0.52 * u, Vec3::new(0.12 * u, palm * 0.62, wide * 0.72), Quat::IDENTITY, gap, W::one(ha));
    let top = c.y - palm * 0.5;
    for i in 0..4 {
        let z = (-0.88 + 0.585 * i as f32) * u * fore;
        let len = long * [0.50, 0.56, 0.52, 0.40][i];
        let r = [0.26, 0.27, 0.26, 0.22][i] * u;
        let mut y = top;
        let mut x = 0.0;
        for (j, share) in [0.42f32, 0.32, 0.26].into_iter().enumerate() {
            let l = len * share;
            let lean = -side * [0.05, 0.13, 0.22][j];
            let m = Vec3::new(wrist.x + x + lean * l * 0.5, y - l * 0.5, z);
            let t = r * (1.0 - 0.10 * j as f32);
            k.block(m, Vec3::new(t * 2.0, l * 0.90, t * 2.0), Quat::from_rotation_z(-lean), t * 0.5, skin, W::one(fi));
            if j < 2 {
                k.hub(Vec3::new(wrist.x + x + lean * l, y - l, z), Vec3::Z, t * 0.80, t * 1.7, 6, gap, gap, W::one(fi));
            }
            x += lean * l;
            y -= l;
        }
    }
    // the thumb
    let b = Vec3::new(wrist.x - side * 0.20 * u, c.y + palm * 0.16, -1.18 * u * fore);
    let d = Vec3::new(-side * 0.16, -1.0, -0.42 * fore).normalize();
    k.ball(b, Vec3::splat(0.40 * u), gap, W::one(ha));
    for j in 0..2 {
        let l = long * [0.25, 0.20][j];
        let m = b + d * (l * (0.5 + j as f32 * 1.04) + 0.12 * u);
        k.block(m, Vec3::new(0.56, l / u * 0.92, 0.56) * u, along(-d), 0.14 * u, skin, W::one(th));
    }
}

fn leg(k: &mut Kit) {
    let l = k.leg();
    let u = k.k;
    let [th, sh, ft, _] = l.bones;
    let side = k.side();
    let sd = side as i8;
    let p = Part::Leg(sd);
    if shell::open(&k.l) {
        k.leg_frame(Works::Clock);
    }
    let hip = Vec3::new(k.s.leg(side, 1.0).cx, l.hip.y - 0.4 * u, 0.0);
    k.ball(hip, Vec3::new(2.1, 2.0, 2.2) * u, Dab::ShellDark, W::one(th));
    let hi = |q: Sec, r: f32| slim(q, spindle(r, 1.2, 11.3, [0.90, 0.72], 0.28), 0.72);
    k.shell_of(p, 1.2, 11.3, &|_| 0.0, &hi);
    k.lid_of(&hi(k.s.leg(side, 1.2), 1.2), 0.0, true, Dab::ShellLight, W::one(th));
    k.lid_of(&hi(k.s.leg(side, 11.3), 11.3), 0.0, false, Dab::ShellDark, W::one(th));
    // the knee: a ball, and a pale blue stud either side of it
    let kn = Vec3::new(k.s.leg(side, 12.5).cx, l.knee.y, 0.0);
    k.ball(kn, Vec3::new(1.62, 1.75, 1.80) * u, Dab::ShellDark, W::one(sh));
    for q in [1.0f32, -1.0] {
        k.hub(kn + Vec3::X * q * 1.55 * u, Vec3::X * q, 0.92 * u, 0.30 * u, 10, Dab::Trim, Dab::Trim, W::one(sh));
    }
    k.dome(kn + Vec3::new(0.0, 0.1, -0.35) * u, Vec3::new(1.42, 1.5, 1.68) * u, rx(-90.0), 0.35, 1.0, 3, 10, Dab::ShellLight, W::one(sh));
    let lo = |q: Sec, r: f32| slim(q, spindle(r, 13.8, 24.0, [0.78, 0.62], 0.30), 0.72);
    k.shell_of(p, 13.8, 24.0, &|_| 0.0, &lo);
    k.lid_of(&lo(k.s.leg(side, 13.8), 13.8), 0.0, true, Dab::ShellLight, W::one(sh));
    k.lid_of(&lo(k.s.leg(side, 24.0), 24.0), 0.0, false, Dab::ShellDark, W::one(sh));
    let an = Vec3::new(k.s.leg(side, 24.6).cx, l.ankle.y - 0.1 * u, 0.0);
    k.ball(an, Vec3::new(1.12, 1.05, 1.15) * u, Dab::Joint, W::one(ft));
    if !k.clad.shoes {
        // a slipper, fired on with the rest
        foot(k, side, 0.90);
    }
}

/// A foot in the shape of a shoe, and the sole of it.
pub fn foot(k: &mut Kit, side: f32, thin: f32) {
    let [_, _, ft, to] = B::leg(side);
    let u = k.k;
    let z = k.rest.at(to).z;
    let s = k.s;
    let uv = crate::body::paint::Layer::Skin.uv(crate::body::paint::unwrap(Part::Foot(side as i8)));
    let sec = |r: f32| { let q = s.foot(side, r); let t = if r < 1.2 { thin * 0.86 } else { thin }; Kit::round(Sec { hw: q.hw * t, hf: q.hf * if r < 1.2 { t } else { 1.0 }, hb: q.hb * t, ..q }, 0.55) };
    let w = |_: f32, p: Vec3| W::mix(ft, to, ((z - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
    k.b.loft(&crate::body::mesh::rows(0.6, 4.0, 0.85), &sec, &|_| 0.0, &w, uv, None);
    let q = sec(4.0);
    k.lid_of(&q, 0.0, false, Dab::Black, W::one(ft));
}

// ---------------------------------------------------------------- what is painted on her

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let a = art(q.l);
    let p = &q.l.model().paint;
    let t = q.t;
    let (seed, liv) = (q.seed, p.livery);
    let china = |col: Rgb| Ink::new(col, Stuff::Porcelain);
    // flowers are painted on afterwards; so is what the works calls a second colour
    let body = |x: &Tx| -> Ink {
        let (k, line) = shell::livery(liv, x, seed);
        let mut i = china(match k { 1 => t.second, 2 => t.trim, _ => t.shell });
        if line {
            i = i.seam(0.5);
        }
        i
    };
    // mended with gold, along the cracks
    let gold = |x: &Tx, i: Ink| -> Ink {
        if !a.gold {
            return i;
        }
        let v = (crate::noise::tile_value(seed ^ 0x601D, x.gx as f32 / 6.0, x.row as f32 / 7.0, 64) - 0.5).abs();
        if v < 0.022 { Ink::new(Rgb::hex(0xC99A34), Stuff::Metal).lit(1.0) } else { i }
    };
    match seat {
        Seat::Head => {
            q.part(c, Part::Head, &|x| {
                let mut i = china(t.shell);
                // the jaw is a piece of its own, and so is the back of the head
                if x.face % 2 == 1 {
                    let front = if x.face == 1 { x.ux } else { x.fw - 1 - x.ux };
                    if x.row == 10 && front < 9 { i = i.seam(0.4) } else if (x.row - 10).abs() == 1 && front < 9 { i = i.seam(1.4) }
                    if front == 0 { i = i.seam(0.4) }
                }
                if x.face == 2 && x.mid().abs() < 0.6 && x.row > 7 { i = i.seam(0.5) }
                gold(x, i)
            });
            q.crown(c, &|_, _, _| china(t.shell));
        }
        Seat::Torso => {
            q.part(c, Part::Neck, &|x| { let i = china(t.shell); if x.row == 0 { i.seam(0.5) } else { i } });
            q.part(c, Part::Torso, &|x| {
                let (m, r) = (x.mid().abs(), x.row);
                // a camisole and drawers, modelled and glazed with the rest of her: there is nothing under them
                let lace = |edge: i32| (x.gx % 2 == 0) as i32 + edge;
                let top = if x.face == 0 { 3 } else { 4 };
                let linen = china(t.second.mix(Rgb::WHITE, 0.25));
                let i = if (top..9).contains(&r) || r == top - 1 && x.gx % 2 == 0 {
                    if r <= top { linen.lit(0.9).seam(if r == top { 1.4 } else { 9.0 }) } else if x.gx % 4 == 0 { linen.lit(-0.5) } else { linen }
                } else if x.face % 2 == 0 && r < 3 && (3.4..4.8).contains(&m) {
                    linen.lit(0.4)
                } else if r >= 14 {
                    if r == 14 { linen.lit(0.8).seam(1.4) } else if x.gx % 5 == 0 { linen.lit(-0.6) } else { linen }
                } else {
                    body(x)
                };
                let _ = lace;
                let i = if r == 9 || r == 11 { i.seam(0.6) } else { i };
                if x.face == 2 && m < 0.6 && r > 2 && r < 9 { return i.seam(0.6); }
                gold(x, i)
            });
        }
        Seat::ArmL | Seat::ArmR => {
            let sd = seat.side() as i8;
            q.part(c, Part::Arm(sd), &|x| {
                let i = body(x);
                let i = match x.row { 2 | 8 | 10 | 18 => i.seam(0.9), 3 | 7 | 11 | 17 => i.seam(1.6), _ => i };
                gold(x, i)
            });
            q.part(c, Part::Hand(sd), &|_| china(t.shell));
        }
        Seat::LegL | Seat::LegR => {
            let sd = seat.side() as i8;
            q.part(c, Part::Leg(sd), &|x| {
                if x.row < 4 {
                    // the hem of what she has on
                    let linen = china(t.second.mix(Rgb::WHITE, 0.25));
                    if x.row < 3 || x.gx % 2 == 0 { return if x.row == 2 { linen.lit(0.8).seam(1.4) } else { linen }; }
                }
                let i = body(x);
                let i = match x.row { 11 | 13 | 23 => i.seam(0.9), 10 | 14 | 22 => i.seam(1.6), _ => i };
                gold(x, i)
            });
            q.part(c, Part::Foot(sd), &|x| {
                // a slipper of the colour of her ribbon, with a strap
                let i = china(Rgb::hex(a.ribbon).mix(t.shell, 0.25));
                if x.row < 1 { china(t.shell) } else if x.row == 1 && x.face == 0 { i.lit(0.8) } else if x.row >= 4 { i.lit(-1.6) } else { i }
            });
        }
    }
    q.dabs(c, seat, Stuff::Porcelain, Rgb::hex(a.ribbon));
}

// ---------------------------------------------------------------- her face

pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let a = art(&m.head);
    let t = m.tints();
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, t.shell, 0.030);
    let shade = t.shell.mix(Rgb::hex(0x6A6468), 0.40);
    // hairlines where the plates of it meet: down through each eye, and round the jaw
    for i in 0..2 {
        let x = if i == 0 { 15 } else { 36 };
        for y in 0..14 {
            c.over(x, y, shade, 0.55);
        }
        for y in [5, 9] {
            c.over(x - 1, y, shade, 0.7);
            c.over(x + 1, y, shade, 0.7);
        }
        let jx = if i == 0 { 17 } else { 34 };
        for y in 46..FACE {
            c.over(jx, y, shade, 0.45);
        }
    }
    for x in 18..34 {
        c.over(x, 50, shade, 0.20);
    }
    rouge(&mut c, m, a, st);
    // under the nose
    for (x, y, k) in [(24, 38, 0.25f32), (25, 38, 0.6), (26, 38, 0.6), (27, 38, 0.25), (25, 36, 0.12)] {
        c.over(x, y, shade, k);
    }
    for i in 0..2 {
        eye(&mut c, m, a, st, i);
    }
    mouth(&mut c, m, a, st);
    if a.gold {
        for (i, (p, q)) in [((3.0, 4.0), (15.0, 15.0)), ((50.0, 30.0), (38.0, 46.0))].into_iter().enumerate() {
            gilt(&mut c, m, p, q, 800 + i as i64 * 9);
        }
    }
    visage::wear(&mut c, m, st, true);
    broken(&mut c, m, a, st);
    c
}

fn gilt(c: &mut Canvas, m: &Mask, p: (f32, f32), q: (f32, f32), k: i64) {
    let n = ((q.0 - p.0).hypot(q.1 - p.1)) as i64;
    let mut o = 0.0f32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        o = (o + (m.h(k, i) - 0.5) * 1.9) * 0.85;
        let (x, y) = ((p.0 + (q.0 - p.0) * t + o) as i32, (p.1 + (q.1 - p.1) * t) as i32);
        c.set(x, y, Rgb::hex(if i % 5 < 2 { 0xF0CE72 } else { 0xC2922E }));
        c.over(x + 1, y, Rgb::hex(0x7A5A20), 0.35);
    }
}

fn rouge(c: &mut Canvas, m: &Mask, a: &Art, st: &FaceState) {
    let col = Rgb::hex(a.rouge);
    let k = (0.50 + 0.05 * m.cast.rouge + 0.42 * st.blush - 0.30 * st.pallor - 0.05 * m.age()).clamp(0.10, 0.95);
    for side in 0..2 {
        let cx = if side == 0 { 8.8 } else { 43.2 };
        for y in 34..48 {
            for x in 0..FACE {
                let d = visage::oval(x as f32 + 0.5 - cx, y as f32 + 0.5 - 40.6, 5.7, 4.5, 2.1);
                if d < 1.0 {
                    c.over(x, y, col, k * (1.0 - 0.45 * d * d));
                } else if d < 1.16 {
                    c.over(x, y, col, k * 0.22);
                }
            }
        }
        if st.blush > 0.6 {
            for i in 0..3 {
                for j in 0..3 {
                    c.over(cx as i32 - 3 + i * 3 - j / 2, 39 + j, Rgb::hex(0xA83A44), 0.55);
                }
            }
        }
        if a.freckles {
            for i in 0..9i64 {
                let (x, y) = (cx as i32 - 6 + (12.0 * m.h(i, 5 + side as i64)) as i32, 35 + (7.0 * m.h(i, 9 + side as i64)) as i32);
                c.over(x, y, Rgb::hex(0xA8704A), 0.62);
            }
        }
    }
    if a.freckles {
        for i in 0..5i64 {
            c.over(21 + (10.0 * m.h(i, 15)) as i32, 35 + (3.0 * m.h(i, 16)) as i32, Rgb::hex(0xA8704A), 0.5);
        }
    }
}

/// A lens in a ring, two lids over it, and a brow.
fn eye(c: &mut Canvas, m: &Mask, a: &Art, st: &FaceState, i: usize) {
    let t = m.tints();
    let big = 1.0 + 0.030 * m.cast.eye.clamp(-2.0, 2.0);
    let (rx, ry) = (8.7 * big, 9.7 * big);
    let cx = if i == 0 { 15.2 } else { 36.8 };
    let cy = 26.0;
    // toward the nose
    let inn = |x: f32| ((x - cx) / rx) * if i == 0 { 1.0 } else { -1.0 };
    let ruin = st.ruined[i].max(st.bruise[i] * 0.2);
    let rest = (a.lid + if a.lid > 0.1 { 0.045 * m.cast.lid } else { 0.0 }).clamp(0.0, 1.08);
    let lid = if a.lid < 0.1 { ((st.lid[i] - 1.02) / 0.2).clamp(0.0, 1.0) } else { (st.lid[i] * rest * (1.0 - 0.25 * st.tired)).clamp(0.0, 1.22) };
    let squint = st.squint[i].clamp(0.0, 1.0);
    let f = st.furrow[i].clamp(-1.0, 1.0);
    let merry = st.smile > 0.45 && lid < 0.35;
    let top = |x: f32| {
        let u = ((x - cx) / rx).clamp(-1.0, 1.0);
        let base = cy + 0.44 * ry + (-1.46 * ry) * lid.min(1.0) - (lid - 1.0).max(0.0) * 6.0;
        let arc = 1.0 - u * u;
        base + f * inn(x) * 2.9 - f.max(0.0) * -0.6 + if merry { -4.0 * arc * (1.0 - lid) } else { 1.9 * arc * (1.0 - lid).max(0.0) - 1.5 * arc * lid.min(1.0) }
    };
    let low = |x: f32| { let u = ((x - cx) / rx).clamp(-1.0, 1.0); cy + ry * (1.02 - 0.58 * squint * (1.0 - 0.4 * u * u)) };
    let base = m.cast.iris(Rgb::hex(a.iris));
    // (the one with something in it that nobody put there has one eye of another colour)
    let ir = if m.cast.ghost && i == 1 { base.shift(0.05, 0.9, 1.3) } else { base };
    let dim = if m.on { ((0.16 - m.charge) / 0.16).clamp(0.0, 1.0) * 0.6 } else { 0.0 } + if m.age() > 2.6 && i == (m.seed % 2) as usize { 0.35 + 0.3 * (st.clock * 9.0).sin().max(0.0) } else { 0.0 };
    let dark = |c: Rgb| if dim > 0.01 { c.lerp(Rgb::hex(0x1A1C24), dim.min(0.9)) } else { c };
    let lid_c = t.shell.mix(Rgb::hex(0x9A9296), 0.42);
    let ink = Rgb::hex(0x17171C);
    let g = st.gaze[i];
    let (ix, iy) = (cx + g[0].clamp(-1.0, 1.0) * 3.9 * big, cy + 0.4 - g[1].clamp(-1.0, 1.0) * 3.7);
    for y in (cy - ry - 3.0) as i32..=(cy + ry + 3.0) as i32 {
        for x in (cx - rx - 3.0) as i32..=(cx + rx + 3.0) as i32 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = visage::oval(px - cx, py - cy, rx, ry, 2.5);
            if d > 1.20 {
                continue;
            }
            if d > 1.0 {
                // the ring it is set in: a dark line, broken here and there
                if d < 1.115 && m.h(x as i64, y as i64) > 0.16 {
                    c.over(x, y, Rgb::hex(0x3A3840), 0.78);
                } else {
                    c.over(x, y, lid_c, 0.35);
                }
                continue;
            }
            let (tp, lw) = (top(px), low(px));
            if py < tp || py > lw {
                // a lid, with the fold in it
                let up = py < tp;
                let k = if up { (tp - py) / (tp - (cy - ry)).max(1.0) } else { 0.5 };
                let mut col = lid_c.lerp(t.shell, if up { 0.25 + 0.5 * k } else { 0.45 });
                if up && (k - 0.42).abs() < 0.055 && tp - (cy - ry) > 6.0 {
                    col = lid_c.scale(0.80);
                }
                if d > 0.93 {
                    col = col.scale(0.86);
                }
                c.set(x, y, col);
                continue;
            }
            if !m.on {
                // nobody in: two black lenses, and the window in them
                let mut col = Rgb::hex(0x202024);
                if (px - cx + 3.0).abs() < 1.6 && (py - cy + 4.5).abs() < 1.6 { col = Rgb::hex(0x4A4C54); }
                c.set(x, y, col);
                continue;
            }
            // glass: pale and deep, a brighter band inside the ring
            let v = ((py - (cy - ry)) / (2.0 * ry)).clamp(0.0, 1.0);
            let mut col = ir.mix(Rgb::WHITE, 0.46 + 0.20 * v);
            if d > 0.80 {
                col = ir.mix(Rgb::WHITE, 0.62 + 0.14 * v);
            } else if d > 0.70 {
                col = ir.mix(Rgb::WHITE, 0.40);
            }
            col = col.lerp(Rgb::hex(0xF0B8B4), (st.tears * 0.16).min(0.3));
            let e = visage::oval(px - ix, py - iy, 4.4 * big, 5.5 * big, 2.7);
            if e < 1.0 {
                let u = ((py - iy) / (5.5 * big) * 0.5 + 0.5).clamp(0.0, 1.0);
                col = ir.mix(Rgb::hex(0x14162C), 0.42 - 0.32 * u);
                if e > 0.84 {
                    col = ir.mix(Rgb::hex(0x0E1020), 0.62);
                }
                let pr = 0.34 + 0.34 * st.pupil[i].clamp(0.0, 1.0);
                if e < pr {
                    col = ir.mix(Rgb::hex(0x0A0B16), 0.86);
                    if e < pr * 0.42 {
                        col = ir.mix(Rgb::WHITE, 0.18);
                    }
                } else if (e - pr - 0.10).abs() < 0.05 {
                    col = ir.mix(Rgb::WHITE, 0.30);
                }
            }
            if py - tp < 1.4 {
                col = col.scale(0.74);
            } else if py - tp < 2.8 {
                col = col.scale(0.90);
            }
            c.set(x, y, dark(col));
        }
    }
    // light in them
    if m.on && ruin < 0.4 {
        let mut dot = |dx: f32, dy: f32, w: i32, h: i32, col: Rgb, k: f32| {
            for y in 0..h {
                for x in 0..w {
                    let (px, py) = ((ix + dx) as i32 + x, (iy + dy) as i32 + y);
                    let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                    if fy > top(fx) + 0.8 && fy < low(fx) - 0.4 && visage::oval(fx - cx, fy - cy, rx, ry, 2.5) < 0.96 {
                        c.over(px, py, col, k * (1.0 - dim));
                    }
                }
            }
        };
        let white = Rgb::hex(0xF8FCFF);
        match st.glint {
            Glint::Normal => {
                dot(-3.6, -4.2, 3, 3, white, 0.97);
                dot(-0.6, -5.0, 1, 1, white, 0.9);
                dot(1.4, 2.4, 2, 2, white, 0.85);
            }
            Glint::Heart => {
                for (y, r) in [b"11.11", b"11111", b"11111", b".111.", b"..1.."].iter().enumerate() {
                    for (x, v) in r.iter().enumerate() {
                        if *v == b'1' { dot(-2.5 + x as f32, -2.6 + y as f32, 1, 1, white, 0.97) }
                    }
                }
            }
            Glint::Swirl => {
                for k in 0..14 {
                    let q = k as f32 * 0.8 + st.clock * 3.0;
                    let r = 0.3 + k as f32 * 0.32;
                    dot(q.cos() * r - 0.5, q.sin() * r - 0.5, 1, 1, white, 0.9);
                }
            }
            Glint::None => {}
        }
    }
    if ruin > 0.35 {
        // the lens has gone, and one can see what turned it
        for y in (cy - ry) as i32..=(cy + ry) as i32 {
            for x in (cx - rx) as i32..=(cx + rx) as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let d = visage::oval(px - cx, py - cy, rx, ry, 2.5);
                if d < 0.94 {
                    let n = m.h(x as i64 / 2, y as i64 / 2);
                    let ring = visage::oval(px - cx, py - cy, 4.0, 4.0, 2.0);
                    let mut col = Rgb::hex(0x101014).lerp(Rgb::hex(0x2A2A30), n);
                    if (0.8..1.05).contains(&ring) { col = t.joint.scale(0.7) }
                    if ring < 0.35 && (st.clock * 7.0).sin() > 0.2 { col = Rgb::hex(0xFF7A3A) }
                    if d > 0.78 && n < 0.45 { col = ir.mix(Rgb::WHITE, 0.55) } // what is left of the glass
                    c.set(x, y, col);
                }
            }
        }
        visage::run_down(c, m, cx as i32 - 1, (cy + ry) as i32, 9, Rgb::hex(0x1A1512), 70 + i as i64);
    }
    // the edge of the lid, and its flick
    let out = if i == 0 { -1.0f32 } else { 1.0 };
    let heavy = if lid < 0.12 { 1 } else { 2 };
    for x in (cx - rx) as i32..=(cx + rx) as i32 {
        let px = x as f32 + 0.5;
        let y = top(px);
        let d = visage::oval(px - cx, (y - cy).clamp(-ry * 0.98, ry), rx, ry, 2.5);
        if d < 1.08 || lid > 0.9 {
            let y = if lid > 0.9 { y.max(cy - ry * (1.0 - ((px - cx) / rx).abs().powf(2.5)).max(0.0).powf(0.4)) } else { y };
            for j in 0..heavy {
                c.set(x, y as i32 - j, ink);
            }
        }
    }
    let ex = cx + out * rx * 0.92;
    for j in 0..3 {
        c.set((ex + out * j as f32) as i32, (top(ex) - j as f32 * if lid < 0.12 && !merry { -0.7 } else { 0.7 }) as i32, ink);
    }
    if lid < 0.12 && a.lashes == 0 || lid < 0.12 {
        for j in 0..3 {
            let x = cx + out * (2.0 + 2.2 * j as f32);
            c.set(x as i32, (top(x) + if merry { -2.0 } else { 1.6 }) as i32, ink);
            c.over((x + out * 0.8) as i32, (top(x) + if merry { -3.0 } else { 2.6 }) as i32, ink, 0.7);
        }
    }
    // the brow
    let bc = m.cast.wig(Rgb::hex(a.hair)).mix(Rgb::hex(0x1E1618), 0.55);
    let by = cy - ry - 4.0 - st.brow[i] * 2.8 - (lid - 1.0).max(0.0) * 8.0;
    for j in 0..10 {
        let u = j as f32 / 9.0; // from the inner end out
        let x = cx - out * (4.6 - 10.0 * u);
        let y = by + f.max(0.0) * (1.0 - u) * 3.6 + f.min(0.0) * (1.0 - u) * 3.6 - f.min(0.0) * u * 1.4 - (1.0 - (u * 2.0 - 0.9).powi(2)).max(0.0) * 1.3;
        c.over(x as i32, y as i32, bc, 0.95);
        if j < 7 {
            c.over(x as i32, y as i32 + 1, bc, if m.cast.brow > 0.6 { 0.9 } else { 0.45 });
        }
    }
    // it is not salt water, but it comes when salt water would
    if st.tears > 0.05 {
        let wet = Rgb::hex(0x9EDCF2);
        for x in (cx - rx * 0.7) as i32..=(cx + rx * 0.7) as i32 {
            let y = low(x as f32 + 0.5);
            c.over(x, y as i32 - 1, wet, 0.8 * (st.tears * 2.0).min(1.0));
        }
        if st.tears > 0.28 {
            let x = (cx + out * 3.0) as i32;
            for y in (cy + ry) as i32 - 1..FACE {
                c.over(x, y, wet, 0.62);
                c.over(x + 1, y, wet, 0.42);
            }
            let q = (st.clock * 0.55 + i as f32 * 0.41).fract();
            let y = (cy + ry) as i32 + (q * q * 15.0) as i32;
            for (dx, dy) in [(0, 0), (0, 1), (1, 1), (-1, 2), (0, 2), (1, 2), (2, 2), (0, 3), (1, 3)] {
                c.over(x + dx, y + dy, Rgb::hex(0xE4FAFF), 0.95);
            }
        }
    }
}

fn mouth(c: &mut Canvas, m: &Mask, a: &Art, st: &FaceState) {
    let t = m.tints();
    let line = Rgb::hex(0x4A2A2C);
    let lip = a.lips.map_or(t.shell.mix(Rgb::hex(0xB86A6A), 0.45), Rgb::hex);
    let cy = 43.6;
    let open = (st.open.clamp(0.0, 1.0) * 7.0).round() as i32;
    let teeth = st.teeth > 0.45;
    let smile = if m.on { st.smile } else { 0.0 };
    let hw = (3.4 + st.wide * 2.8 + smile.abs() * 1.4 - if open > 1 && st.wide < 0.25 { 1.4 } else { 0.0 }).clamp(2.0, 8.0);
    let n = hw.round() as i32;
    let bend = |j: i32, side: f32| { let u = j as f32 / hw; -(smile + st.smirk * side) * 3.0 * u * u + if smile < -0.05 { smile * -0.6 } else { 0.0 } };
    for side in [-1i32, 1] {
        for j in 0..n {
            let x = if side < 0 { 25 - j } else { 26 + j };
            let y = (cy + bend(j, side as f32)).round() as i32;
            let edge = j == n - 1;
            if open >= 2 {
                let (p, q) = (y - open / 3 + edge as i32, y + open * 2 / 3 - edge as i32);
                for py in p..=q {
                    let mut col = Rgb::hex(0x3A1218);
                    if py > q - open / 3 && !edge { col = Rgb::hex(0xC86068) }
                    if py == p && st.wide > 0.3 && !edge { col = Rgb::hex(0xF6F2EC) }
                    c.set(x, py, col);
                }
                c.set(x, p - 1, line);
                c.over(x, q + 1, line, 0.8);
                if !edge { c.over(x, q + 2, lip, 0.55) }
            } else if teeth {
                for py in y - 1..=y + 1 {
                    c.set(x, py, if j % 2 == 1 { Rgb::hex(0xC8C0B8) } else { Rgb::hex(0xF4EFE8) });
                }
                c.set(x, y - 2, line);
                c.set(x, y + 2, line);
                if edge { for py in y - 1..=y + 1 { c.set(x + side, py, line) } }
            } else {
                c.set(x, y, line);
                if a.lips.is_some() && j <= n / 2 {
                    c.over(x, y - 1, lip, 0.85);
                    c.over(x, y + 1, lip, 0.95);
                } else if j <= n / 2 - 1 {
                    c.over(x, y + 1, lip, 0.5);
                }
            }
        }
        // the corner turns up, or does not
        let x = if side < 0 { 25 - n } else { 26 + n };
        let y = (cy + bend(n, side as f32)).round() as i32;
        if open < 2 && !teeth {
            c.over(x, y, line, if smile.abs() > 0.2 { 0.9 } else { 0.4 });
        }
    }
    // (the chin plate goes down with it)
    for x in 22..30 {
        c.over(x, 48 + open / 3, t.shell.mix(Rgb::hex(0x6A6468), 0.4), 0.30);
    }
}

/// When there is not all of it left.
fn broken(c: &mut Canvas, m: &Mask, a: &Art, st: &FaceState) {
    let g = m.age();
    if g < 2.7 {
        return;
    }
    let left = m.seed % 2 == 0;
    let mir = |x: f32| if left { x } else { 52.0 - x };
    let n = |x: f32, y: f32| crate::noise::tile_value(m.seed ^ 0xB0, x / 6.0, y / 6.0, 64) * 5.0;
    if g < 3.7 {
        // a corner of the forehead has gone, and a piece out of the cheek
        let big = 6.0 + 5.0 * (g - 2.7);
        visage::within(c, m, &|x, y| { let x = mir(x); let d1 = big + 2.5 - (x - 2.0).hypot(y - 3.0) + n(x, y) - 2.5; let d2 = big * 0.55 - (x - 46.0).hypot(y - 47.0) + n(y, x) * 0.7 - 1.5; d1.max(d2) });
    } else {
        // half of it has: what looks out of there is an eye in a ring
        visage::within(c, m, &|x, y| { let x = mir(x); 25.0 + 6.0 * (y * 0.13).sin() - x + n(x, y) - 2.5 });
        let (cx, cy) = (if left { 14.5 } else { 37.5 }, 26.0);
        let ir = m.cast.iris(Rgb::hex(a.iris));
        let go = st.gaze[if left { 0 } else { 1 }];
        for y in 14..39 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = px.hypot(py);
                if d < 8.4 {
                    let (qx, qy) = (px - go[0] * 3.2, py + go[1] * 3.0);
                    let e = qx.hypot(qy);
                    let mut col = Rgb::hex(0xE6E2DE).scale(1.0 - 0.30 * (d / 8.4).powi(3) - if py > 3.0 { 0.10 } else { 0.0 });
                    if m.on {
                        if e < 3.6 { col = ir.mix(Rgb::hex(0x10121E), if e > 2.9 { 0.6 } else { 0.2 }) }
                        if e < 1.5 { col = Rgb::hex(0x0A0A10) }
                        if (qx + 1.6).hypot(qy + 1.8) < 1.0 { col = Rgb::hex(0xF8FCFF) }
                    } else if e < 3.6 {
                        col = Rgb::hex(0x1C1C20);
                    }
                    c.set(x, y, col);
                } else if d < 9.8 {
                    c.set(x, y, m.tints().joint.scale(if py < 0.0 { 0.95 } else { 0.6 }));
                }
            }
        }
    }
}
