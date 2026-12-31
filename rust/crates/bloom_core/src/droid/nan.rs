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
use crate::body::mesh::{Hair, W};
use crate::body::paint::{Part, Tx, GLIMMER};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::civ::style::{DEEP, KURO, METRO, YUKI};
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use glam::{Quat, Vec2, Vec3};

/// What is at the side of the head, where a person has ears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ears { Cups, Horns, Buttons }

/// What is painted on her legs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hose {
    Bare,
    /// stockings, to well over the knee
    Stocking(u32),
    /// a sock to the ankle, with a frill
    Sock(u32),
    /// ribbons, crossed
    Laced(u32),
    /// the shoe goes up to the calf, and is buttoned
    Buttoned,
}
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
    /// fired on with the rest of her, and not to be taken off: shoes, and what there is above them
    pub shoes: u32,
    pub hose: Hose,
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
const ART: Art = Art { wig: &CLEMENTINE, hair: 0xE08A40, ribbon: 0x5A78C8, iris: 0x4E62DC, lid: 1.0, lashes: 3, rouge: 0xCB666E, lips: None, dress: 0x4A68C0, shoes: 0x4A54A8, hose: Hose::Bare, freckles: false, ears: Ears::Cups, key: false, gold: false, specs: false };

// ---------------------------------------------------------------- wigs
// Places are right, up from the chin, and back, in thirteenths of the head: its sides are at 6.5, its crown at 13, and the
// plate with the face on it at -7.2.
const F: [f32; 3] = [0.0, 0.12, -1.0];
const BACK: [f32; 3] = [0.0, 0.05, 1.0];
const OUT: [f32; 3] = [1.0, 0.0, -0.05];
const EDGE: [f32; 3] = [0.72, 0.0, 0.72];
/// Up, forward and out: how a ribbon of hair lies that is combed over the forehead and stands off it.
const BROW: [f32; 3] = [0.36, 0.54, -0.76];

/// A length that hangs, from the crown down: `x` and `z` say which of the eight places round a head it has.
const fn hang(x: f32, z: f32, w: f32, made: Made, shade: f32) -> Lock {
    let t = 1.15;
    match (x > 7.0, x > 4.0) {
        (true, _) if z < -4.0 => Lock { p: &[[7.1, 13.5, -5.3], [7.6, 6.4, -5.3], [7.6, -0.5, -5.3]], w: [w, w, w], t, out: OUT, made, shade, sway: Sway::Side, pair: true },
        (true, _) if z < 0.0 => Lock { p: &[[7.1, 13.5, -1.6], [7.6, 6.4, -1.6], [7.6, -0.8, -1.6]], w: [w, w, w], t, out: OUT, made, shade, sway: Sway::Side, pair: true },
        (true, _) if z < 3.0 => Lock { p: &[[7.1, 13.5, 2.0], [7.6, 6.4, 2.0], [7.6, -0.6, 2.0]], w: [w, w, w], t, out: OUT, made, shade, sway: Sway::Side, pair: true },
        (true, _) => Lock { p: &[[7.1, 13.5, 5.5], [7.6, 6.4, 5.5], [7.6, -0.9, 5.5]], w: [w, w, w], t, out: OUT, made, shade, sway: Sway::Side, pair: true },
        (_, true) => Lock { p: &[[4.7, 13.5, 7.0], [4.7, 6.4, 7.5], [4.7, -0.9, 7.4]], w: [w, w, w], t, out: BACK, made, shade, sway: Sway::Tail, pair: true },
        _ => Lock { p: &[[0.0, 13.5, 7.0], [0.0, 6.4, 7.6], [0.0, -1.2, 7.5]], w: [w, w, w], t, out: BACK, made, shade, sway: Sway::Tail, pair: false },
    }
}

/// All round in folds, down to the shoulders.
const FOLD: Made = Made::Waved(0.82, 3.0);
const WAVES: &[Lock] = &[
    hang(0.0, 7.0, 4.6, FOLD, 1.0), hang(4.7, 7.0, 4.6, FOLD, 0.90),
    hang(7.4, 5.5, 3.7, FOLD, 0.92), hang(7.4, 2.0, 3.7, FOLD, 0.98), hang(7.4, -1.6, 3.8, FOLD, 1.08), hang(7.4, -5.3, 3.8, FOLD, 1.0),
];
/// The same cut straight.
const COMB: Made = Made::Combed(3);
const STRAIGHT: &[Lock] = &[
    hang(0.0, 7.0, 4.6, COMB, 1.0), hang(4.7, 7.0, 4.6, COMB, 0.90),
    hang(7.4, 5.5, 3.7, COMB, 0.94), hang(7.4, 2.0, 3.7, COMB, 1.0), hang(7.4, -1.6, 3.8, COMB, 0.92), hang(7.4, -5.3, 3.8, COMB, 1.04),
];
/// Turned under all round.
const BOB: &[Lock] = &[
    Lock { p: &[[0.0, 13.5, 7.0], [0.0, 9.0, 7.9], [0.0, 4.2, 8.0], [0.0, 0.8, 6.8]], w: [4.7, 4.8, 4.6], t: 1.3, out: BACK, made: Made::Combed(3), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[4.8, 13.5, 6.9], [4.9, 9.0, 7.8], [4.9, 4.2, 7.9], [4.8, 0.9, 6.8]], w: [4.7, 4.8, 4.6], t: 1.3, out: BACK, made: Made::Combed(3), shade: 0.91, sway: Sway::Head, pair: true },
    Lock { p: &[[7.1, 13.5, 4.8], [7.9, 9.0, 4.8], [8.1, 4.4, 4.8], [7.1, 1.0, 4.7]], w: [4.5, 4.6, 4.4], t: 1.3, out: OUT, made: Made::Combed(3), shade: 0.96, sway: Sway::Side, pair: true },
    Lock { p: &[[7.1, 13.5, 0.4], [7.9, 9.0, 0.4], [8.1, 4.4, 0.4], [7.1, 1.0, 0.4]], w: [4.5, 4.6, 4.4], t: 1.3, out: OUT, made: Made::Combed(3), shade: 1.03, sway: Sway::Side, pair: true },
    Lock { p: &[[7.1, 13.5, -4.0], [7.9, 9.0, -4.1], [8.1, 4.4, -4.3], [7.1, 1.0, -4.4]], w: [4.5, 4.6, 4.4], t: 1.3, out: OUT, made: Made::Combed(3), shade: 0.95, sway: Sway::Side, pair: true },
];
/// In at the jaw, and out again at the ends.
const FLIP: &[Lock] = &[
    Lock { p: &[[0.0, 13.5, 7.0], [0.0, 8.0, 7.6], [0.0, 2.6, 7.0], [0.0, 0.2, 8.2]], w: [4.7, 4.8, 4.8], t: 1.15, out: BACK, made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[4.8, 13.5, 6.9], [4.9, 8.0, 7.5], [4.8, 2.6, 6.9], [5.2, 0.3, 8.1]], w: [4.7, 4.8, 4.8], t: 1.15, out: BACK, made: Made::Combed(4), shade: 0.91, sway: Sway::Head, pair: true },
    Lock { p: &[[7.1, 13.5, 5.2], [7.7, 8.4, 5.2], [7.0, 3.4, 5.2], [8.0, 0.9, 5.3], [9.9, 0.9, 5.5]], w: [4.0, 4.1, 3.9], t: 1.1, out: OUT, made: Made::Combed(4), shade: 0.95, sway: Sway::Side, pair: true },
    Lock { p: &[[7.1, 13.5, 1.3], [7.7, 8.4, 1.3], [7.0, 3.4, 1.3], [8.0, 0.7, 1.3], [10.0, 0.8, 1.3]], w: [4.0, 4.1, 3.9], t: 1.1, out: OUT, made: Made::Combed(4), shade: 1.02, sway: Sway::Side, pair: true },
    Lock { p: &[[7.1, 13.5, -2.4], [7.7, 8.4, -2.5], [7.0, 3.4, -2.6], [8.0, 0.8, -2.7], [10.0, 1.0, -2.9]], w: [3.8, 3.9, 3.7], t: 1.1, out: OUT, made: Made::Combed(4), shade: 0.94, sway: Sway::Side, pair: true },
    Lock { p: &[[7.0, 13.0, -5.9], [7.6, 8.4, -6.2], [7.0, 3.6, -6.2], [7.9, 1.2, -6.4], [9.7, 1.5, -6.8]], w: [2.8, 3.0, 2.8], t: 1.1, out: [0.72, 0.0, -0.7], made: Made::Combed(3), shade: 1.0, sway: Sway::Side, pair: true },
];
/// Put up, off the ears and the neck.
const UP: &[Lock] = &[
    Lock { p: &[[3.1, 13.5, 7.0], [3.2, 9.6, 7.7], [3.2, 6.0, 7.7], [3.1, 3.0, 7.0]], w: [6.1, 6.2, 6.0], t: 1.15, out: BACK, made: Made::Rolled(0.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[7.0, 13.5, 3.7], [7.5, 9.8, 3.7], [7.1, 6.0, 3.7]], w: [6.0, 6.0, 5.8], t: 1.1, out: OUT, made: Made::Rolled(0.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[7.0, 13.5, -2.8], [7.5, 10.8, -2.8], [7.1, 7.9, -2.8]], w: [5.8, 5.8, 5.6], t: 1.05, out: OUT, made: Made::Rolled(0.0), shade: 1.0, sway: Sway::Head, pair: true },
];
/// Long, down the back.
const LONG: &[Lock] = &[
    Lock { p: &[[0.0, 13.5, 7.0], [0.0, 6.0, 7.7], [0.0, -1.0, 7.9], [0.0, -8.6, 7.6]], w: [4.6, 4.7, 4.0], t: 1.15, out: BACK, made: Made::Waved(0.8, 4.0), shade: 1.0, sway: Sway::Tail, pair: false },
    Lock { p: &[[4.7, 13.5, 6.9], [4.8, 6.0, 7.5], [4.7, -1.0, 7.6], [4.4, -7.6, 7.3]], w: [4.5, 4.6, 3.8], t: 1.15, out: BACK, made: Made::Waved(0.8, 4.0), shade: 0.90, sway: Sway::Tail, pair: true },
    hang(7.4, 5.5, 3.7, FOLD, 0.94), hang(7.4, 2.0, 3.7, FOLD, 1.0), hang(7.4, -1.6, 3.8, FOLD, 0.93), hang(7.4, -5.3, 3.8, FOLD, 1.03),
];

/// Parted to the right of the middle: the greater half goes over to their left and stands well out past the eye.
const SWEEP: &[Lock] = &[
    Lock { p: &[[2.2, 14.7, -0.8], [-0.4, 15.1, -4.9], [-4.4, 13.9, -7.8], [-7.7, 11.4, -9.1], [-9.3, 8.6, -9.0]], w: [4.8, 6.0, 5.6], t: 1.35, out: [-0.34, 0.44, -0.84], made: Made::Combed(4), shade: 1.04, sway: Sway::Head, pair: false },
    Lock { p: &[[1.4, 12.9, -7.2], [-2.2, 12.1, -7.9], [-5.2, 9.9, -8.1], [-7.2, 7.8, -7.8]], w: [2.0, 2.6, 2.0], t: 0.7, out: [-0.22, 0.05, -1.0], made: Made::Combed(2), shade: 0.64, sway: Sway::Head, pair: false },
    Lock { p: &[[2.3, 14.7, -0.8], [4.6, 15.0, -4.8], [7.4, 12.9, -7.2]], w: [4.6, 5.6, 5.3], t: 1.3, out: [0.38, 0.52, -0.76], made: Made::Combed(4), shade: 0.95, sway: Sway::Head, pair: false },
    Lock { p: &[[2.2, 13.1, -7.0], [5.0, 12.0, -8.0], [7.3, 9.4, -8.4]], w: [3.2, 4.0, 3.8], t: 1.0, out: [0.34, 0.24, -0.90], made: Made::Combed(3), shade: 0.80, sway: Sway::Head, pair: false },
    Lock { p: &[[2.0, 13.2, -7.6], [1.2, 11.7, -8.2], [0.4, 10.3, -8.1]], w: [1.7, 1.5, 1.0], t: 0.7, out: F, made: Made::Combed(1), shade: 0.92, sway: Sway::Head, pair: false },
];
/// Parted in the middle, both halves alike.
const CURTAIN: &[Lock] = &[
    Lock { p: &[[0.9, 14.7, -0.8], [2.6, 14.9, -4.9], [5.6, 13.4, -7.7], [8.1, 10.7, -8.6], [9.2, 8.2, -8.4]], w: [4.8, 6.1, 5.7], t: 1.35, out: [0.36, 0.44, -0.82], made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[0.8, 12.9, -7.2], [3.6, 11.9, -7.9], [5.9, 9.7, -8.0], [7.2, 8.0, -7.6]], w: [1.8, 2.4, 2.0], t: 0.7, out: [0.22, 0.05, -1.0], made: Made::Combed(2), shade: 0.62, sway: Sway::Head, pair: true },
];
/// Cut straight across, in three blocks.
const BLUNT: &[Lock] = &[
    Lock { p: &[[0.0, 14.1, -3.4], [0.0, 14.5, -7.2], [0.0, 12.6, -8.7], [0.0, 10.35, -8.25]], w: [4.6, 4.8, 4.6], t: 1.0, out: [0.0, 0.35, -1.0], made: Made::Combed(4), shade: 1.03, sway: Sway::Head, pair: false },
    Lock { p: &[[4.7, 14.0, -3.3], [4.9, 14.3, -6.9], [5.0, 12.6, -8.3], [5.0, 10.45, -8.0]], w: [4.4, 4.7, 4.5], t: 1.0, out: [0.12, 0.35, -1.0], made: Made::Combed(4), shade: 0.93, sway: Sway::Head, pair: true },
];
/// Little curls along the forehead.
const CURLETS: &[Lock] = &[
    Lock { p: &[[-4.4, 13.2, -7.4], [-2.0, 12.4, -8.0]], w: [2.7, 2.9, 2.7], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[-1.3, 12.8, -8.0], [1.2, 12.6, -8.0]], w: [2.7, 2.9, 2.7], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 0.92, sway: Sway::Head, pair: false },
    Lock { p: &[[2.0, 12.4, -8.0], [4.4, 13.2, -7.4]], w: [2.7, 2.9, 2.7], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[5.0, 13.0, -7.0], [7.0, 11.0, -6.6]], w: [2.6, 2.8, 2.6], t: 1.4, out: F, made: Made::Ringlet(1.0), shade: 0.96, sway: Sway::Head, pair: true },
];
/// A flat length before each ear, to the jaw.
const FRAME: &[Lock] = &[
    Lock { p: &[[7.0, 12.6, -6.4], [7.8, 7.0, -7.0], [7.7, 1.6, -6.9]], w: [2.6, 2.8, 2.6], t: 0.95, out: [0.50, 0.0, -0.86], made: Made::Combed(3), shade: 1.0, sway: Sway::Side, pair: true },
];
const WISPS: &[Lock] = &[
    Lock { p: &[[7.0, 9.6, -6.0], [8.2, 5.6, -6.3], [7.9, 1.8, -6.0], [8.6, 0.0, -6.0]], w: [0.9, 1.1, 0.6], t: 0.65, out: [0.8, 0.0, -0.6], made: Made::Combed(1), shade: 1.0, sway: Sway::Side, pair: true },
];

pub static CLEMENTINE: Wig = Wig { cap: 1.0, up: false, locks: &[SWEEP, WAVES], pins: &[] };
static MARIGOLD: Wig = Wig { cap: 1.05, up: false, locks: &[&[
    // put up in rolls, square ones: five over the forehead, and three down either side, and so all the way round
    Lock { p: &[[0.0, 16.8, -6.1], [0.0, 12.2, -6.8]], w: [4.8, 4.8, 4.8], t: 2.0, out: F, made: Made::Ringlet(0.5), shade: 1.04, sway: Sway::Head, pair: false },
    Lock { p: &[[4.6, 15.9, -5.8], [4.9, 11.9, -6.5]], w: [4.1, 4.1, 4.1], t: 2.0, out: F, made: Made::Ringlet(0.5), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[8.0, 14.9, -4.6], [8.5, 11.0, -5.0]], w: [3.9, 3.9, 3.9], t: 2.0, out: OUT, made: Made::Ringlet(0.5), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[9.3, 11.3, -5.1], [9.2, 5.2, -5.3], [8.3, -0.9, -5.0]], w: [4.5, 4.4, 4.0], t: 2.0, out: OUT, made: Made::Ringlet(1.5), shade: 0.97, sway: Sway::Side, pair: true },
    Lock { p: &[[8.2, 15.2, -0.9], [8.6, 11.5, -1.0]], w: [3.9, 3.9, 3.9], t: 2.0, out: OUT, made: Made::Ringlet(0.5), shade: 0.98, sway: Sway::Head, pair: true },
    Lock { p: &[[9.0, 11.3, -1.0], [8.9, 5.2, -1.0], [8.1, -0.9, -1.0]], w: [4.5, 4.4, 4.2], t: 2.0, out: OUT, made: Made::Ringlet(1.5), shade: 0.93, sway: Sway::Side, pair: true },
    Lock { p: &[[8.1, 15.2, 2.9], [8.5, 11.5, 3.1]], w: [3.9, 3.9, 3.9], t: 2.0, out: OUT, made: Made::Ringlet(0.5), shade: 1.04, sway: Sway::Head, pair: true },
    Lock { p: &[[8.9, 11.3, 3.1], [8.8, 5.2, 3.1], [8.0, -0.9, 3.0]], w: [4.5, 4.4, 4.2], t: 2.0, out: OUT, made: Made::Ringlet(1.5), shade: 0.99, sway: Sway::Side, pair: true },
    Lock { p: &[[6.9, 15.2, 6.8], [7.3, 11.5, 7.2]], w: [3.9, 3.9, 3.9], t: 2.0, out: EDGE, made: Made::Ringlet(0.5), shade: 0.97, sway: Sway::Head, pair: true },
    Lock { p: &[[7.7, 11.3, 7.2], [7.6, 5.2, 7.2], [6.8, -0.9, 7.1]], w: [4.5, 4.4, 4.2], t: 2.0, out: EDGE, made: Made::Ringlet(1.5), shade: 0.92, sway: Sway::Side, pair: true },
    Lock { p: &[[1.8, 15.2, 8.1], [2.2, 11.5, 8.6]], w: [4.2, 4.2, 4.2], t: 2.0, out: BACK, made: Made::Ringlet(0.5), shade: 1.03, sway: Sway::Head, pair: true },
    Lock { p: &[[2.6, 11.3, 8.6], [2.5, 5.2, 8.6], [1.7, -0.9, 8.4]], w: [4.8, 4.7, 4.5], t: 2.0, out: BACK, made: Made::Ringlet(1.5), shade: 0.98, sway: Sway::Tail, pair: true },
    Lock { p: &[[2.1, 15.0, 5.2], [5.7, 14.7, 4.8]], w: [3.9, 3.9, 3.9], t: 2.0, out: [0.0, 1.0, 0.0], made: Made::Ringlet(0.5), shade: 0.93, sway: Sway::Head, pair: true },
    Lock { p: &[[2.0, 15.4, 1.2], [5.8, 15.0, 0.8]], w: [3.9, 3.9, 3.9], t: 2.0, out: [0.0, 1.0, 0.0], made: Made::Ringlet(0.5), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[2.0, 15.4, -2.6], [5.7, 15.0, -2.8]], w: [3.8, 3.8, 3.8], t: 2.0, out: [0.0, 1.0, 0.0], made: Made::Ringlet(0.5), shade: 0.95, sway: Sway::Head, pair: true },
]], pins: &[] };
static ROSEMARY: Wig = Wig { cap: 1.0, up: false, locks: &[CURTAIN, FLIP], pins: &[] };
static BEATRIX: Wig = Wig { cap: 1.0, up: true, locks: &[UP, &[
    // one great roll over the forehead, that ends in a curl
    Lock { p: &[[-7.8, 9.8, -6.9], [-6.6, 12.8, -8.4], [-2.8, 14.6, -9.0], [2.2, 14.7, -9.0], [6.4, 14.0, -8.4], [8.9, 14.9, -7.8], [8.8, 17.0, -7.4], [7.0, 17.7, -7.2]], w: [3.6, 5.2, 2.6], t: 2.3, out: [0.0, 0.45, -1.0], made: Made::Combed(1), shade: 1.02, sway: Sway::Head, pair: false },
    Lock { p: &[[0.7, 13.4, 3.0], [0.6, 17.4, 3.6], [1.1, 20.6, 2.6], [2.2, 21.6, 0.4]], w: [3.8, 5.2, 4.4], t: 2.0, out: BACK, made: Made::Combed(3), shade: 0.98, sway: Sway::Head, pair: false },
    Lock { p: &[[-1.2, 13.4, 3.6], [-2.6, 17.0, 5.0], [-3.4, 18.6, 7.2], [-3.2, 15.4, 9.0]], w: [3.0, 3.9, 3.0], t: 1.6, out: BACK, made: Made::Combed(2), shade: 0.90, sway: Sway::Head, pair: false },
    Lock { p: &[[7.1, 11.0, -6.2], [7.9, 8.6, -6.3], [7.7, 6.2, -6.0]], w: [2.2, 2.3, 1.6], t: 1.0, out: OUT, made: Made::Combed(2), shade: 0.95, sway: Sway::Head, pair: true },
]], pins: &[Pin::Tie([0.0, 13.9, 3.4], 2.4), Pin::Drops] };
static TABITHA: Wig = Wig { cap: 1.0, up: false, locks: &[BLUNT, FRAME, UP, &[
    Lock { p: &[[0.0, 13.6, 2.6], [0.0, 18.8, 2.6], [0.0, 21.2, 5.4], [0.0, 17.6, 9.6], [0.0, 10.0, 11.0], [0.0, 3.0, 10.6]], w: [3.8, 6.8, 4.8], t: 2.1, out: BACK, made: Made::Combed(4), shade: 1.0, sway: Sway::Tail, pair: false },
    Lock { p: &[[1.8, 13.6, 2.6], [3.6, 18.0, 2.8], [4.0, 19.8, 5.4], [3.7, 16.0, 9.0], [3.1, 8.6, 10.2]], w: [2.8, 4.2, 2.8], t: 1.8, out: [0.5, 0.0, 1.0], made: Made::Combed(3), shade: 0.92, sway: Sway::Tail, pair: true },
]], pins: &[Pin::Tie([0.0, 14.3, 2.6], 3.0)] };
static WINIFRED: Wig = Wig { cap: 1.0, up: false, locks: &[&[
    Lock { p: &[[2.4, 14.2, -1.6], [1.2, 14.9, -4.8], [-2.4, 14.5, -7.4], [-5.8, 12.6, -8.6], [-8.4, 9.8, -8.2]], w: [4.4, 5.2, 4.4], t: 1.5, out: [-0.34, 0.54, -0.76], made: Made::Waved(0.45, 2.5), shade: 1.02, sway: Sway::Head, pair: false },
    Lock { p: &[[2.6, 14.2, -1.6], [4.0, 14.7, -4.8], [6.4, 13.4, -7.2], [8.4, 10.6, -7.4]], w: [4.2, 4.8, 4.0], t: 1.4, out: [0.38, 0.58, -0.70], made: Made::Waved(0.45, 2.0), shade: 0.94, sway: Sway::Head, pair: false },
    Lock { p: &[[1.6, 13.4, -7.2], [0.8, 12.0, -7.9], [-0.6, 10.8, -7.8]], w: [1.8, 1.8, 1.0], t: 0.8, out: F, made: Made::Combed(1), shade: 0.86, sway: Sway::Head, pair: false },
    // set in rolls at the ears
    Lock { p: &[[8.6, 8.0, -5.4], [8.8, 4.8, -5.2]], w: [3.2, 3.5, 3.2], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.4, 7.4, -1.4], [8.6, 3.8, -1.4]], w: [3.3, 3.6, 3.3], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.92, sway: Sway::Side, pair: true },
    Lock { p: &[[8.2, 7.0, 2.8], [8.4, 3.2, 2.8]], w: [3.4, 3.7, 3.4], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.98, sway: Sway::Side, pair: true },
    Lock { p: &[[6.4, 5.6, 7.6], [3.0, 5.2, 8.3]], w: [3.4, 3.8, 3.4], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[5.0, 2.4, 7.4], [1.6, 2.0, 8.0]], w: [3.3, 3.6, 3.3], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 0.92, sway: Sway::Head, pair: true },
    Lock { p: &[[2.2, 13.45, 7.0], [2.2, 10.4, 7.5], [2.2, 7.4, 7.6]], w: [4.5, 4.6, 4.5], t: 1.25, out: BACK, made: Made::Waved(0.5, 1.5), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[7.05, 13.45, 4.4], [7.5, 11.0, 4.4], [7.6, 8.4, 4.4]], w: [4.6, 4.7, 4.6], t: 1.25, out: OUT, made: Made::Waved(0.5, 1.5), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[7.05, 13.45, -0.2], [7.5, 11.0, -0.3], [7.7, 8.6, -0.4]], w: [4.6, 4.7, 4.6], t: 1.25, out: OUT, made: Made::Waved(0.5, 1.5), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[7.05, 13.45, -4.6], [7.6, 11.2, -4.7], [7.9, 9.0, -4.8]], w: [4.2, 4.3, 4.2], t: 1.25, out: OUT, made: Made::Waved(0.5, 1.5), shade: 0.93, sway: Sway::Head, pair: true },
]], pins: &[] };
static ODETTE: Wig = Wig { cap: 0.9, up: true, locks: &[UP, &[
    Lock { p: &[[0.7, 13.9, -2.0], [2.2, 14.1, -5.4], [4.9, 13.0, -7.5], [7.4, 10.4, -7.7], [8.3, 8.4, -7.0]], w: [3.0, 3.7, 3.0], t: 1.0, out: [0.32, 0.55, -0.78], made: Made::Combed(3), shade: 1.0, sway: Sway::Head, pair: true },
    // a dancer's knot
    Lock { p: &[[-2.4, 15.2, 4.4], [2.4, 15.2, 4.4]], w: [4.8, 5.4, 4.8], t: 2.2, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[0.0, 17.6, 4.4], [0.0, 14.0, 4.4]], w: [4.2, 5.0, 4.6], t: 2.2, out: BACK, made: Made::Ringlet(1.0), shade: 0.94, sway: Sway::Head, pair: false },
], WISPS], pins: &[Pin::Drops] };
static PHILIPPA: Wig = Wig { cap: 1.05, up: false, locks: &[BLUNT, BOB, &[
    Lock { p: &[[7.0, 12.8, -6.6], [8.0, 7.6, -7.4], [7.2, 1.8, -7.6]], w: [3.0, 3.5, 3.2], t: 1.4, out: [0.62, 0.0, -0.80], made: Made::Rolled(-0.5), shade: 0.97, sway: Sway::Side, pair: true },
]], pins: &[] };
static CORDELIA: Wig = Wig { cap: 1.0, up: false, locks: &[CURTAIN, STRAIGHT, &[
    Lock { p: &[[8.0, 8.4, -6.0], [8.7, 4.4, -6.5], [8.4, -0.4, -6.5], [7.9, -5.0, -6.8]], w: [2.7, 3.0, 2.3], t: 1.6, out: OUT, made: Made::Plait(6), shade: 0.96, sway: Sway::Side, pair: true },
]], pins: &[] };
static DOROTHEA: Wig = Wig { cap: 1.0, up: false, locks: &[&[
    Lock { p: &[[0.8, 14.1, -1.4], [1.9, 14.9, -4.8], [4.6, 14.0, -7.2], [7.2, 11.6, -8.2], [9.0, 8.8, -7.8]], w: [3.9, 4.7, 4.0], t: 1.3, out: BROW, made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[0.8, 13.6, -7.0], [1.8, 12.0, -7.9], [2.4, 10.2, -7.8]], w: [1.6, 1.6, 0.9], t: 0.75, out: F, made: Made::Combed(1), shade: 1.04, sway: Sway::Head, pair: true },
    Lock { p: &[[7.8, 6.4, -4.4], [9.2, 2.4, -5.0], [9.4, -4.0, -5.8], [8.9, -9.4, -6.4]], w: [3.0, 3.4, 2.7], t: 2.0, out: OUT, made: Made::Plait(8), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[7.0, 13.4, 3.2], [7.5, 9.4, 1.6], [7.6, 6.2, -2.0]], w: [6.2, 5.4, 3.2], t: 1.2, out: OUT, made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[7.0, 13.4, -3.4], [7.5, 10.4, -3.8], [7.7, 7.2, -4.2]], w: [5.4, 5.0, 3.4], t: 1.15, out: OUT, made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[3.0, 13.4, 7.0], [4.2, 9.0, 7.5], [6.8, 5.6, 6.2]], w: [6.0, 5.8, 3.4], t: 1.2, out: BACK, made: Made::Combed(1), shade: 0.98, sway: Sway::Head, pair: true },
    Lock { p: &[[2.2, 7.0, 7.3], [4.4, 4.6, 7.3], [7.0, 4.2, 5.4]], w: [4.0, 4.2, 3.0], t: 1.1, out: BACK, made: Made::Combed(1), shade: 0.90, sway: Sway::Head, pair: true },
]], pins: &[Pin::Bow([8.9, -9.2, -6.6], 1.5), Pin::Bow([-8.9, -9.2, -6.6], 1.5)] };
static HENRIETTA: Wig = Wig { cap: 1.0, up: true, locks: &[UP, &[
    Lock { p: &[[0.2, 13.7, -5.4], [3.6, 13.4, -7.4], [6.8, 11.8, -7.4], [7.9, 8.6, -6.8], [7.8, 4.4, -6.6], [7.6, 0.8, -6.4]], w: [1.6, 2.2, 1.9], t: 0.9, out: [0.35, 0.35, -0.9], made: Made::Combed(2), shade: 0.95, sway: Sway::Side, pair: true },
    Lock { p: &[[1.3, 15.4, -3.8], [5.5, 15.2, -3.6]], w: [4.7, 5.2, 4.7], t: 2.2, out: F, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[-2.4, 14.6, 4.0], [2.4, 14.6, 4.0]], w: [4.4, 4.8, 4.4], t: 2.2, out: BACK, made: Made::Ringlet(1.0), shade: 0.92, sway: Sway::Head, pair: false },
]], pins: &[Pin::Clip([3.4, 13.4, -5.0], 0.4)] };
static JOSEPHINE: Wig = Wig { cap: 1.05, up: false, locks: &[CURLETS, &[
    Lock { p: &[[8.4, 9.4, -4.4], [8.8, 6.4, -4.6], [8.6, 3.0, -4.4]], w: [3.2, 3.6, 3.2], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.4, 11.6, -0.6], [8.7, 7.0, -0.4], [8.4, 2.2, -0.4]], w: [3.4, 3.8, 3.4], t: 1.8, out: OUT, made: Made::Ringlet(1.5), shade: 0.92, sway: Sway::Side, pair: true },
    Lock { p: &[[8.0, 11.4, 3.6], [8.4, 7.0, 3.8], [8.2, 2.0, 3.8]], w: [3.4, 3.8, 3.4], t: 1.8, out: OUT, made: Made::Ringlet(1.5), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[5.4, 11.4, 7.4], [5.6, 7.0, 8.0], [5.4, 1.8, 8.0]], w: [3.4, 3.8, 3.4], t: 1.8, out: BACK, made: Made::Ringlet(1.5), shade: 0.94, sway: Sway::Tail, pair: true },
    Lock { p: &[[1.9, 11.4, 7.6], [1.9, 7.0, 8.3], [1.9, 1.6, 8.2]], w: [3.4, 3.8, 3.4], t: 1.8, out: BACK, made: Made::Ringlet(1.5), shade: 1.0, sway: Sway::Tail, pair: true },
]], pins: &[Pin::Kerchief] };
static LAVINIA: Wig = Wig { cap: 1.0, up: false, locks: &[SWEEP, LONG, &[
    Lock { p: &[[7.6, 9.4, -6.6], [9.4, 5.6, -7.0], [8.2, 0.6, -6.8], [9.2, -4.6, -7.0], [8.2, -9.6, -7.0]], w: [2.2, 2.6, 1.7], t: 1.0, out: [0.75, 0.0, -0.7], made: Made::Waved(0.45, 3.5), shade: 1.0, sway: Sway::Side, pair: true },
]], pins: &[] };
static MILLICENT: Wig = Wig { cap: 0.95, up: true, locks: &[&[
    Lock { p: &[[0.7, 13.9, -2.0], [2.0, 14.3, -5.2], [4.7, 13.3, -7.4], [7.3, 10.8, -8.0], [8.8, 8.4, -7.6]], w: [3.4, 4.1, 3.4], t: 1.05, out: [0.32, 0.62, -0.72], made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: true },
], UP, &[
    Lock { p: &[[-2.8, 6.6, 8.6], [2.8, 6.6, 8.6]], w: [5.0, 5.6, 5.0], t: 2.2, out: BACK, made: Made::Ringlet(1.0), shade: 0.96, sway: Sway::Head, pair: false },
], WISPS], pins: &[Pin::Drops] };
static OTTILIE: Wig = Wig { cap: 1.0, up: false, locks: &[&[
    Lock { p: &[[0.8, 14.1, -1.4], [1.9, 14.8, -4.8], [4.7, 14.0, -7.2], [7.4, 11.4, -8.2], [9.0, 8.8, -7.8]], w: [3.9, 4.8, 4.0], t: 1.3, out: BROW, made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[0.8, 13.6, -6.6], [3.2, 12.4, -7.8], [5.6, 10.0, -7.9]], w: [2.0, 2.4, 1.8], t: 0.9, out: F, made: Made::Combed(2), shade: 0.82, sway: Sway::Head, pair: true },
    Lock { p: &[[8.7, 7.6, -5.4], [8.9, 4.4, -5.4]], w: [3.0, 3.3, 3.0], t: 1.6, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
], BOB], pins: &[Pin::Posy([0.0, 15.4, -4.8], 7)] };
static PRUDENCE: Wig = Wig { cap: 1.0, up: false, locks: &[&[
    Lock { p: &[[0.7, 13.9, -2.2], [2.0, 14.0, -5.6], [4.8, 12.8, -7.4], [7.2, 10.2, -7.6], [8.0, 7.0, -7.0]], w: [3.4, 4.2, 3.6], t: 1.0, out: [0.32, 0.55, -0.78], made: Made::Combed(2), shade: 1.0, sway: Sway::Head, pair: true },
], STRAIGHT, FRAME], pins: &[] };
static SUSANNAH: Wig = Wig { cap: 1.15, up: false, locks: &[CURLETS, &[
    // close curls all over, rounder than the head
    Lock { p: &[[7.8, 13.0, -4.8], [8.9, 10.6, -4.8]], w: [3.0, 3.3, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[9.2, 9.4, -4.6], [9.6, 6.6, -4.6]], w: [3.1, 3.4, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.90, sway: Sway::Head, pair: true },
    Lock { p: &[[9.2, 5.6, -4.4], [8.8, 3.0, -4.2]], w: [3.0, 3.3, 2.9], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.8, 12.6, -1.0], [9.6, 9.6, -1.0]], w: [3.2, 3.5, 3.2], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[9.6, 8.0, -0.8], [9.2, 4.8, -0.8]], w: [3.2, 3.5, 3.1], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.4, 12.0, 3.0], [9.2, 8.8, 3.2]], w: [3.2, 3.5, 3.2], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[9.0, 7.2, 3.2], [8.4, 3.6, 3.2]], w: [3.2, 3.5, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(1.0), shade: 0.91, sway: Sway::Side, pair: true },
    Lock { p: &[[6.6, 12.4, 7.2], [3.4, 12.8, 8.2]], w: [3.2, 3.6, 3.2], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[7.0, 9.0, 7.6], [3.0, 9.2, 9.0]], w: [3.3, 3.7, 3.3], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[6.8, 5.6, 7.6], [2.8, 5.6, 8.8]], w: [3.3, 3.6, 3.2], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 0.92, sway: Sway::Head, pair: true },
    Lock { p: &[[5.6, 2.6, 7.4], [2.2, 2.4, 8.2]], w: [3.0, 3.3, 2.9], t: 1.8, out: BACK, made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[5.8, 14.4, -3.0], [2.2, 15.0, -3.0]], w: [3.3, 3.7, 3.3], t: 1.8, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[5.8, 14.4, 2.0], [2.2, 15.0, 2.2]], w: [3.3, 3.7, 3.3], t: 1.8, out: [0.0, 1.0, 0.0], made: Made::Ringlet(1.0), shade: 0.94, sway: Sway::Head, pair: true },
]], pins: &[Pin::Band(-1.2), Pin::Bow([-2.6, 16.8, -2.4], 1.6), Pin::Drops] };
static THEODORA: Wig = Wig { cap: 1.0, up: false, locks: &[&[
    Lock { p: &[[3.4, 14.1, -1.6], [2.0, 15.0, -4.8], [-1.8, 14.7, -7.5], [-5.6, 12.5, -8.8], [-8.4, 8.8, -8.8], [-9.0, 5.4, -8.2]], w: [4.6, 5.6, 5.0], t: 1.35, out: [-0.34, 0.50, -0.80], made: Made::Combed(4), shade: 1.03, sway: Sway::Head, pair: false },
    Lock { p: &[[3.6, 14.1, -1.6], [4.8, 14.6, -4.8], [6.8, 13.2, -7.0], [8.6, 10.2, -7.2]], w: [3.8, 4.4, 3.8], t: 1.3, out: [0.42, 0.56, -0.70], made: Made::Combed(4), shade: 0.95, sway: Sway::Head, pair: false },
    Lock { p: &[[-7.2, 9.4, -7.0], [-8.4, 5.4, -7.4], [-8.2, 0.4, -7.2]], w: [3.0, 3.3, 3.0], t: 1.1, out: [-0.7, 0.0, -0.75], made: Made::Combed(3), shade: 1.0, sway: Sway::Side, pair: false },
], STRAIGHT], pins: &[] };
static VERITY: Wig = Wig { cap: 1.0, up: false, locks: &[&[
    Lock { p: &[[2.8, 14.1, -1.6], [1.4, 15.0, -4.8], [-2.2, 14.7, -7.4], [-5.8, 12.5, -8.7], [-8.8, 9.2, -8.6]], w: [4.4, 5.2, 4.6], t: 1.35, out: [-0.34, 0.52, -0.78], made: Made::Combed(4), shade: 1.0, sway: Sway::Head, pair: false },
    Lock { p: &[[3.0, 14.1, -1.6], [4.4, 14.6, -4.8], [6.8, 12.8, -7.2], [8.8, 9.6, -7.6]], w: [3.9, 4.6, 4.0], t: 1.3, out: [0.40, 0.56, -0.72], made: Made::Combed(4), shade: 0.95, sway: Sway::Head, pair: false },
], BOB, FRAME], pins: &[Pin::Clip([-4.9, 14.6, -8.9], -0.45)] };
static WILHELMINA: Wig = Wig { cap: 1.1, up: false, locks: &[&[
    // a tower of it, over a cushion
    Lock { p: &[[1.9, 10.9, -7.9], [2.1, 16.0, -8.6], [2.1, 20.6, -6.4], [1.9, 22.4, -1.4]], w: [3.9, 4.3, 4.0], t: 1.9, out: [0.0, 0.3, -1.0], made: Made::Combed(1), shade: 1.03, sway: Sway::Head, pair: true },
    Lock { p: &[[5.6, 10.9, -7.3], [6.4, 15.8, -7.8], [6.0, 20.0, -5.4], [4.6, 21.8, -0.6]], w: [3.7, 4.3, 3.8], t: 1.9, out: [0.3, 0.3, -1.0], made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: true },
    Lock { p: &[[7.4, 11.0, -4.0], [8.8, 15.6, -3.6], [7.8, 19.6, -1.6], [5.0, 21.4, 1.2]], w: [4.6, 5.2, 4.0], t: 1.8, out: OUT, made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[7.3, 11.0, 1.2], [8.6, 15.4, 1.6], [7.4, 19.4, 2.6], [4.2, 21.2, 3.2]], w: [4.8, 5.2, 4.0], t: 1.8, out: OUT, made: Made::Combed(1), shade: 0.93, sway: Sway::Head, pair: true },
    Lock { p: &[[5.6, 10.8, 6.4], [6.4, 15.4, 7.6], [5.2, 19.4, 6.4], [2.8, 21.2, 4.2]], w: [4.8, 5.4, 4.0], t: 1.8, out: EDGE, made: Made::Combed(1), shade: 1.0, sway: Sway::Head, pair: true },
    Lock { p: &[[0.0, 10.8, 7.2], [0.0, 15.4, 8.8], [0.0, 19.8, 7.4], [0.0, 21.6, 3.4]], w: [5.2, 6.0, 4.6], t: 1.8, out: BACK, made: Made::Combed(1), shade: 0.95, sway: Sway::Head, pair: false },
    Lock { p: &[[8.6, 10.8, -5.2], [9.2, 6.6, -5.6], [9.0, 2.0, -5.6], [8.6, -2.4, -5.4]], w: [3.0, 3.4, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(2.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[8.4, 10.2, -0.8], [9.0, 5.8, -0.8], [8.8, 0.6, -0.8], [8.4, -3.8, -0.8]], w: [3.1, 3.5, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(2.0), shade: 0.93, sway: Sway::Side, pair: true },
    Lock { p: &[[7.8, 10.0, 3.6], [8.4, 5.4, 4.0], [8.2, 0.2, 4.0], [7.8, -4.6, 3.8]], w: [3.1, 3.5, 3.0], t: 1.8, out: OUT, made: Made::Ringlet(2.0), shade: 1.0, sway: Sway::Side, pair: true },
    Lock { p: &[[4.6, 9.8, 7.8], [5.0, 5.0, 8.4], [4.8, 0.0, 8.4], [4.4, -5.4, 8.2]], w: [3.1, 3.5, 3.0], t: 1.8, out: BACK, made: Made::Ringlet(2.0), shade: 0.95, sway: Sway::Tail, pair: true },
    Lock { p: &[[1.5, 9.8, 7.9], [1.6, 4.8, 8.7], [1.6, -0.4, 8.7], [1.5, -6.2, 8.5]], w: [3.1, 3.5, 3.0], t: 1.8, out: BACK, made: Made::Ringlet(2.0), shade: 1.0, sway: Sway::Tail, pair: true },
]], pins: &[Pin::Clip([3.4, 17.6, -9.2], 0.6), Pin::Drops] };

// ---------------------------------------------------------------- the models
/// The outline they share: small, narrow in the waist, and drawn by somebody who had been looking at dolls and dancers.
const MADE: Build = Build { tall: 162.0, fat: 0.33, muscle: 0.40, mould: Some(&super::book::DOLL), neck: 1.55, thick: [1.0; 3], arms: 1.0, hands: 1.0, kilos: 41.0, ..HER };
const HAND: Can = Can { speed: 0.96, lift: 0.55, deft: 1.55, hit: 0.45, guard: 0.05, sight: 1.15, hearing: 1.35 };
const KIND: Mind = Mind { open: 0.55, consc: 0.74, extra: 0.52, agree: 0.76, neuro: 0.66, novelty: 0.42, aggro: 0.12, empathy: 0.80, self_control: 0.58, bond: 0.78, learn: 0.62, passion: 0.50, stray: 0.95 };
const CHINA: Paint = Paint { shell: 0xD9D6D5, second: 0xE6E8EE, trim: 0x8FB4D8, joint: 0xB8C4D0, rubber: 0x1E1F24, glow: 0xBFE2FF, livery: Livery::Plain, badge: Badge::None };

macro_rules! nan {
    ($id:literal $name:literal $price:literal $common:literal $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] Build { $($b:tt)* } Paint { $($p:tt)* } Mind { $($m:tt)* } Art { $($a:tt)* }) => {
        Model {
            id: $id, name: $name, maker: "Emmeline & Daughters", blurb: $blurb,
            build: Build { $($b)* ..MADE }, paint: Paint { $($p)* ..CHINA }, can: HAND, mind: Mind { $($m)* ..KIND },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::Legs, arms: true, voice: Voice::She,
            art: Art_::Nan({ static A: Art = Art { $($a)* ..ART }; &A }),
        }
    };
}
use super::book::Art as Art_;

pub static MODELS: [Model; 20] = [
    nan!("clementine" "Clementine" 1450.0 9.0 "The one they are all named after. She will learn your children's names before you have shut the door, and she worries about getting them wrong."
        ["earnest" "caring" "nervous" "brave" "dutiful"] [Servant Librarian Teacher] [METRO KURO]
        Build {} Paint { shell: 0xDAD7D3, } Mind { neuro: 0.70, empathy: 0.86, }
        Art { wig: &CLEMENTINE, hair: 0xDB8A48, iris: 0x5A6CF2, }),
    nan!("marigold" "Marigold" 1520.0 6.0 "Talks. To visitors, to the kettle, to herself, to a cat if there is one. A house with a Marigold in it has not been quiet since."
        ["cheerful" "chatty" "caring" "vain"] [Servant Waiter Keeper] [METRO]
        Build { bust: 0.5, hip: 0.6, } Paint { shell: 0xDEDAD0, trim: 0xD8B45A, } Mind { extra: 0.90, neuro: 0.50, novelty: 0.60, }
        Art { wig: &MARIGOLD, lashes: 5, hair: 0xDCA440, iris: 0x5A5AE4, ribbon: 0xD8B45A, dress: 0xC88A2E, }),
    nan!("rosemary" "Rosemary" 1580.0 6.0 "Has kept a garden, a ledger and other people's secrets for longer than she will say. Nothing surprises her, or she does not let on."
        ["wry" "patient" "gardener" "discreet"] [Gardener Servant Apothecary] [METRO YUKI]
        Build { tall: 162.0, } Paint { trim: 0x7A9A6A, } Mind { neuro: 0.38, extra: 0.40, consc: 0.80, self_control: 0.80, }
        Art { wig: &ROSEMARY, hair: 0x8E3E28, iris: 0x4A58CE, lid: 0.62, dress: 0x4E6A4C, ribbon: 0x7A9A6A, }),
    nan!("beatrix" "Beatrix" 1890.0 4.0 "Head housekeeper. She runs a finger along the shelf, and then she looks at the finger, and then at you."
        ["bossy" "proud" "careful" "tidy"] [Servant Clerk Keeper] [METRO KURO]
        Build { tall: 165.0, shoulder: -0.3, } Paint { trim: 0xC8A048, } Mind { agree: 0.50, neuro: 0.44, aggro: 0.30, consc: 0.90, extra: 0.62, }
        Art { wig: &BEATRIX, hair: 0xC6A222, iris: 0x4A60E0, ribbon: 0x2E3E8E, dress: 0x2E3A66, lashes: 4, }),
    nan!("tabitha" "Tabitha" 1640.0 6.0 "Does what she is asked, exactly what she is asked, and watches to see what happens."
        ["deadpan" "sly" "bookish" "loyal"] [Barkeep Dealer Librarian] [KURO METRO]
        Build { tall: 161.0, waist: -1.2, } Paint { trim: 0xB85A3A, } Mind { agree: 0.55, neuro: 0.42, open: 0.72, extra: 0.34, novelty: 0.62, }
        Art { wig: &TABITHA, hair: 0xC4502A, iris: 0x3E4ED0, lid: 0.55, lashes: 4, ribbon: 0x2A2A30, dress: 0x2C2E38, }),
    nan!("winifred" "Winifred" 1380.0 5.0 "An older line, with an older line's manners. She has buried three families, and still sets a place for one of them."
        ["gentle" "old-fashioned" "storyteller" "grieving"] [Nurse Servant Teacher] [METRO YUKI DEEP]
        Build { tall: 157.0, hip: 0.7, bust: 0.6, } Paint { shell: 0xDAD7D2, trim: 0x9AB0C4, } Mind { empathy: 0.88, bond: 0.90, }
        Art { wig: &WINIFRED, hose: Hose::Buttoned, hair: 0x8C97A8, iris: 0x7AB8DC, ribbon: 0x9AB0C4, dress: 0x4C5E7E, ears: Ears::Horns, }),
    nan!("odette" "Odette" 2350.0 2.5 "Built for the stage of an opera house that has since burnt down. She was the last thing carried out, and she has not danced since where anybody could see."
        ["graceful" "melancholy" "dreamer" "proud"] [Dancer Actor Servant] [METRO KURO]
        Build { tall: 164.0, limb: 0.9, bust: -0.4, waist: -1.3, } Paint { shell: 0xDEDCDC, trim: 0xA8B0E0, livery: Livery::Piping, second: 0xDFE2F2, } Mind { open: 0.82, passion: 0.76, extra: 0.38, neuro: 0.68, }
        Art { wig: &ODETTE, hose: Hose::Laced(0x3E4A9A), hair: 0xE8E4DC, iris: 0x7C88E2, dress: 0x6E76B4, lips: Some(0xC8707A), lashes: 4, ribbon: 0xDFE2F2, }),
    nan!("philippa" "Philippa" 1560.0 7.0 "Made for libraries. She has read everything in this one, and would be so glad if you were to ask her about it."
        ["bookish" "shy" "curious" "dutiful"] [Librarian Scholar Teacher] [METRO KURO YUKI]
        Build { tall: 158.0, } Paint { shell: 0xDDD8CE, trim: 0x8A6A42, } Mind { open: 0.88, extra: 0.30, learn: 0.86, neuro: 0.68, }
        Art { wig: &PHILIPPA, hose: Hose::Sock(0xEDEBE6), hair: 0x6A3A24, iris: 0x4EB46A, dress: 0x5A3E2C, ribbon: 0x8A6A42, }),
    nan!("cordelia" "Cordelia" 1720.0 3.5 "Goes about with her eyes shut, humming, and has never been known to walk into anything. If she opens them, turn round."
        ["dreamer" "devout" "quiet" "gentle"] [Servant Nurse Monk] [YUKI METRO]
        Build { tall: 159.0, } Paint { trim: 0x6A6A78, } Mind { extra: 0.28, open: 0.80, neuro: 0.48, self_control: 0.76, }
        Art { wig: &CORDELIA, shoes: 0x33303C, hair: 0x26242A, iris: 0x9A8AD8, lid: 0.0, lashes: 0, dress: 0x33303C, lips: Some(0xB8505A), }),
    nan!("dorothea" "Dorothea" 1410.0 5.0 "Sent out to a farm, and came back with opinions about cows. Not afraid of weather, or of mud, or, much, of you."
        ["hearty" "curious" "outdoors" "brave"] [Dairy Gardener Herder Baker] [METRO DEEP]
        Build { tall: 163.0, hip: 0.6, muscle: 0.42, } Paint { shell: 0xDFD9CD, trim: 0x6AA8D8, } Mind { neuro: 0.42, novelty: 0.70, extra: 0.68, }
        Art { wig: &DOROTHEA, hose: Hose::Stocking(0xE6E9EE), hair: 0xE08050, iris: 0x54AEE0, ribbon: 0x6AA8D8, dress: 0x7A9CC4, freckles: true, }),
    nan!("henrietta" "Henrietta" 1690.0 4.5 "Archivist. Everything has a place, and if it has not she will stand there holding it until somebody says where."
        ["strict" "careful" "bookish" "tidy"] [Scribe Librarian Clerk Banker] [METRO KURO]
        Build { tall: 164.0, bust: -0.2, } Paint { shell: 0xDAD6CC, trim: 0xB8923E, } Mind { consc: 0.94, open: 0.60, extra: 0.30, agree: 0.56, novelty: 0.22, }
        Art { wig: &HENRIETTA, hose: Hose::Stocking(0x6A5444), hair: 0x7A6450, iris: 0x8AB858, ribbon: 0xB8923E, dress: 0x4A4238, specs: true, }),
    nan!("josephine" "Josephine" 1500.0 4.5 "Mends things. It started with the clock, and then she did her own left hand, and now people come from the next street."
        ["maker" "cheerful" "stubborn" "brave"] [Mechanic Servant Engineer] [KURO METRO DEEP]
        Build { tall: 160.0, muscle: 0.45, shoulder: 0.0, } Paint { shell: 0xDDD5C6, trim: 0xC8963A, joint: 0xC8A868, } Mind { neuro: 0.36, novelty: 0.66, consc: 0.70, aggro: 0.26, }
        Art { wig: &JOSEPHINE, hose: Hose::Buttoned, hair: 0x3E241C, iris: 0xE09028, ribbon: 0xC03028, dress: 0x35508E, lips: Some(0xB84A40), }),
    nan!("lavinia" "Lavinia" 2100.0 2.5 "Writes verses, and leaves them where they will be found: under a plate, in a glove, inside the piano."
        ["poet" "dreamer" "romantic" "melancholy"] [Scribe Librarian Actor] [KURO YUKI]
        Build { tall: 163.0, limb: 0.6, } Paint { shell: 0xDCD8DA, trim: 0xA888C8, livery: Livery::Florets, second: 0xC4B0D8, } Mind { open: 0.94, passion: 0.80, consc: 0.52, extra: 0.42, }
        Art { wig: &LAVINIA, shoes: 0x4A3E8E, hair: 0x9A7EB8, iris: 0x9A50E0, ribbon: 0xA888C8, dress: 0x6A5290, }),
    nan!("millicent" "Millicent" 1290.0 6.5 "Says sorry to doors. Whoever had her first has a good deal to answer for, and she will tell you that he had his reasons."
        ["timid" "apologetic" "caring" "careful"] [Servant Waiter Nurse] [METRO KURO DEEP]
        Build { tall: 156.0, bust: -0.3, } Paint { trim: 0x9AC0E0, } Mind { neuro: 0.86, extra: 0.26, agree: 0.88, aggro: 0.05, }
        Art { wig: &MILLICENT, hair: 0xC09A62, iris: 0x7AA8E8, dress: 0x7E9CC8, }),
    nan!("ottilie" "Ottilie" 1540.0 5.0 "Painted by hand, by a woman who did plates. Winds up at the back. She knows it is a joke; she likes it when people turn the key."
        ["cheerful" "playful" "vain" "trusting"] [Keeper Baker Servant] [METRO]
        Build { tall: 158.0, hip: 0.5, } Paint { shell: 0xDCDDE0, second: 0x4A6AB0, trim: 0x5A7ABC, livery: Livery::Florets, } Mind { neuro: 0.44, extra: 0.78, novelty: 0.58, }
        Art { wig: &OTTILIE, shoes: 0x8A5030, hair: 0xE8C858, iris: 0x3E92E4, ribbon: 0x4A6AB0, dress: 0x3E60A8, lips: Some(0xC86068), key: true, }),
    nan!("prudence" "Prudence" 1480.0 5.0 "Will not run in the house, or in a fire. Has carried people out of two."
        ["formal" "careful" "steady" "loyal"] [Clerk Servant Nurse Banker] [METRO KURO]
        Build { tall: 165.0, shoulder: -0.2, } Paint { trim: 0x7A86A8, } Mind { self_control: 0.92, consc: 0.86, neuro: 0.40, extra: 0.32, }
        Art { wig: &PRUDENCE, shoes: 0x2E3048, hair: 0x2A2A2E, iris: 0x6A7CC0, dress: 0x303848, ears: Ears::Buttons, }),
    nan!("susannah" "Susannah" 1620.0 4.5 "Sings while she works. Has been told to stop, in four languages, and has learnt songs in all of them."
        ["musical" "warm" "bold" "caring"] [Minstrel Cook Servant Barista] [METRO DEEP]
        Build { tall: 162.0, hip: 0.8, bust: 0.7, } Paint { shell: 0xE1D9CA, trim: 0x3E9A92, } Mind { extra: 0.82, neuro: 0.34, passion: 0.70, aggro: 0.24, }
        Art { wig: &SUSANNAH, hair: 0x5A3222, iris: 0xE8AA30, ribbon: 0x2E8E86, dress: 0x2E6E72, lips: Some(0xA84A48), }),
    nan!("theodora" "Theodora" 1980.0 3.0 "Counts things. Steps, spoons, exits. She has worked out what you are going to say, and is waiting for you to get there."
        ["analytical" "cool" "bookish" "watchful"] [Scientist Clerk Librarian Medic] [KURO METRO]
        Build { tall: 164.0, bust: -0.3, waist: -1.2, } Paint { shell: 0xDCDEDF, trim: 0x5AC0A8, glow: 0x9AFFE0, } Mind { open: 0.76, learn: 0.92, empathy: 0.55, neuro: 0.36, extra: 0.28, self_control: 0.84, }
        Art { wig: &THEODORA, hose: Hose::Stocking(0xD6DEE6), hair: 0xB4BEC8, iris: 0x34C89A, ribbon: 0x5AC0A8, dress: 0x3E5A62, ears: Ears::Horns, }),
    nan!("verity" "Verity" 1470.0 5.0 "Cannot lie. It was thought to be a fault, and then it was thought to be a feature, and now nobody will tell her anything."
        ["honest" "blunt" "stubborn" "loyal"] [Clerk Reporter Servant Judge] [METRO KURO]
        Build { tall: 161.0, } Paint { shell: 0xDBD8D3, trim: 0xD0A040, } Mind { agree: 0.44, neuro: 0.46, aggro: 0.30, consc: 0.82, }
        Art { wig: &VERITY, hair: 0x5A3E2C, iris: 0x5A74D0, ribbon: 0xD0A040, dress: 0x5E3A44, }),
    nan!("wilhelmina" "Wilhelmina" 2600.0 2.0 "She has been dropped down a marble staircase, and was put together again with gold by an admirer. She tells it better every time."
        ["grand" "storyteller" "vain" "generous"] [Actor Servant Jeweller] [METRO KURO]
        Build { tall: 164.0, hip: 0.5, bust: 0.5, waist: -1.3, } Paint { shell: 0xDFDCD8, trim: 0xD0A84A, joint: 0xC8B078, } Mind { extra: 0.88, open: 0.74, neuro: 0.46, passion: 0.72, }
        Art { wig: &WILHELMINA, hair: 0xE6D49A, iris: 0x6AAEE8, ribbon: 0xD0A84A, dress: 0x7A2E4A, gold: true, lashes: 4, lips: Some(0xC05A62), }),
];

fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { Art_::Nan(a) => a, _ => &MODELS_ART }
}
static MODELS_ART: Art = ART;

// ---------------------------------------------------------------- how she is put together

pub fn part(k: &mut Kit) {
    let a = art(&k.l);
    match k.seat {
        Seat::Head => head(k, a),
        Seat::Torso => torso(k, a),
        Seat::ArmL | Seat::ArmR => arm(k),
        Seat::LegL | Seat::LegR => leg(k),
    }
}

/// Where a point of the face is on the head: `x` and `y` as they are painted, 0..52 from the upper left.
fn on_plate(x: f32, y: f32) -> (f32, f32) {
    (-(x - 26.0) / 52.0 * 12.7, PLATE_TOP - y / 52.0 * (PLATE_TOP - PLATE_LOW))
}
/// From where to where the plate goes, in thirteenths of the head: a little higher than it is wide, and down to the very
/// end of her chin.
const PLATE_TOP: f32 = 12.62;
const PLATE_LOW: f32 = 0.26;
/// How far in front of the middle of the head the plate stands, in thirteenths of it.
const PLATE: f32 = -7.16;

fn head(k: &mut Kit, a: &Art) {
    let h = W::one(B::Head);
    let hk = k.hk();
    let open = shell::open(&k.l);
    let q = |s: &crate::body::shape::Shape, r: f32| {
        // a box with its edges broken: a little at the top and at the corners, more underneath
        let i = if r < 0.7 { (0.7 - r) / 0.7 * 0.72 } else if r > 12.1 { (r - 12.1) / 0.9 * 0.86 } else { 0.0 } * hk;
        let q = s.head(r);
        Sec { hw: s.head_w * 0.5 - i, hf: s.head_d * 0.5 - i, hb: s.head_d * 0.5 - i, ch: 0.55 * hk, bu: 0.0, ..q }
    };
    // the box of it: sides, back and lid. The front is a plate of its own
    {
        let uv = crate::body::paint::Layer::Skin.uv(crate::body::paint::HEAD);
        let s = k.s;
        let mut at = vec![0.0f32, 0.7];
        at.extend((1..=6).map(|i| 0.7 + 11.4 * i as f32 / 6.0));
        at.push(13.0);
        k.b.loft(&at, &|r| q(s, r), &|_| 0.0, &|_, _| h, uv, Some(&|i, _| i > 1));
        let v = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
        k.b.cap(&q(s, 0.0), 0.0, true, h, v(crate::body::paint::HEAD_TOP), Vec2::splat(13.0));
        k.b.cap(&q(s, 13.0), 0.0, false, h, v(crate::body::paint::HEAD_BOT), Vec2::splat(13.0));
    }
    // a black gasket, and the plate let into it
    let (top, low) = (PLATE_TOP, PLATE_LOW);
    let mid = |k: &Kit, z: f32| k.head(0.0, (top + low) * 0.5, z);
    let wide = 12.7 / 13.0 * k.s.head_w;
    let c = mid(k, -6.42);
    k.plate(c, Vec3::new(wide - 0.22 * hk, (top - low - 0.2) * hk, 0.86 * hk), Quat::IDENTITY, Dab::Black, h);
    let c = mid(k, -6.92);
    k.plate(c, Vec3::new(wide, (top - low) * hk, 0.42 * hk), Quat::IDENTITY, Dab::Shell, h);
    let p = |k: &Kit, x: f32, y: f32| k.head(x, y, PLATE);
    let e = [p(k, 6.35, top), p(k, -6.35, top), p(k, -6.35, low), p(k, 6.35, low)];
    k.screen(e, [0.0, 1.0], [0.0, 1.0]);
    // a small nose: it is of one piece with the plate, and has on it what is painted there, so that from in front one sees
    // only the light on it and the shadow under it
    {
        let q = |k: &Kit, x: f32, y: f32, out: f32| { let (a, b) = on_plate(x, y); k.head(a, b, PLATE - out) };
        let (x0, x1, y0, y1, out) = (24.5f32, 27.5f32, 30.0f32, 37.6f32, 0.25f32);
        let (a, b, c, d) = (q(k, x0, y0, 0.01), q(k, x1, y0, 0.01), q(k, x1 + 0.25, y1, out), q(k, x0 - 0.25, y1, out));
        let (e, f) = (q(k, x1 + 0.25, y1 + 0.4, 0.0), q(k, x0 - 0.25, y1 + 0.4, 0.0));
        let n = FACE as f32;
        k.screen([a, b, c, d], [x0 / n, x1 / n], [y0 / n, y1 / n]);
        k.screen([d, c, e, f], [x0 / n, x1 / n], [38.2 / n, 38.8 / n]);
        k.screen([a, a, d, f], [22.0 / n, 23.0 / n], [39.0 / n, 40.0 / n]);
        k.screen([b, b, e, c], [22.0 / n, 23.0 / n], [39.0 / n, 40.0 / n]);
    }
    // lashes: drawn on the plate they would be lines, and these are something one could count
    if a.lashes > 0 && a.lid > 0.05 {
        const LASH: [([f32; 2], [f32; 2]); 6] = [([1.78, 1.92], [3.72, 3.44]), ([1.30, 2.56], [2.62, 4.40]), ([2.24, 1.20], [4.20, 1.86]), ([0.62, 2.92], [1.22, 4.42]), ([-0.35, 3.02], [-0.18, 4.10]), ([2.40, 0.50], [3.96, 0.62])];
        let n = (a.lashes as usize + (k.cast.lash > 1.0) as usize).min(6);
        let (cx, cy) = on_plate(EYE.0, EYE.1);
        let grow = 1.14 + 0.10 * k.cast.lash.clamp(-1.5, 2.0);
        // (the edge of a hat bends them back)
        let top = if k.clad.rim > 0.0 { 12.85 - k.clad.rim } else { f32::MAX };
        for side in [1.0f32, -1.0] {
            for (f, t) in &LASH[..n] {
                let at = |v: [f32; 2], g: f32| Vec3::new(side * (cx.abs() + f[0] + (v[0] - f[0]) * g), cy + 0.25 + f[1] + (v[1] - f[1]) * g, 0.0);
                let (p, mut q) = (at(*f, 0.0), at(*t, grow));
                if p.y > top - 0.1 {
                    continue;
                }
                if q.y > top {
                    q = p + (q - p) * ((top - p.y) / (q.y - p.y));
                }
                let (p, q) = (k.head(p.x, p.y, PLATE - 0.02), k.head(q.x, q.y, PLATE - 0.75));
                k.plate((p + q) * 0.5, Vec3::new(0.24 * hk, (p - q).length(), 0.18 * hk), facing(q - p, Vec3::NEG_Z), Dab::Black, h);
            }
        }
    }
    // at the sides, where one would look for ears
    for side in [1.0f32, -1.0] {
        let out = Vec3::X * side;
        let c = k.head(6.5 * side, 6.7, 0.5);
        // (nobody has cut a hole in her hair for them)
        let ears = a.wig.up || k.l.grade < 2;
        match a.ears {
            _ if !ears => {}
            Ears::Cups => {
                k.boss(c + out * 0.18 * hk, out, 3.7 * hk, 3.9 * hk, 0.62 * hk, 0.42 * hk, Dab::ShellLight, h);
                k.boss(c + out * 0.62 * hk, out, 2.9 * hk, 2.8 * hk, 0.50 * hk, 0.34 * hk, Dab::Joint, h);
                k.boss(c + out * 0.98 * hk, out, 2.1 * hk, 1.9 * hk, 0.46 * hk, 0.30 * hk, Dab::ShellLight, h);
                k.plate(c + out * 1.21 * hk, Vec3::new(0.10, 0.80, 0.80) * hk, Quat::IDENTITY, Dab::Joint, h);
            }
            Ears::Horns => {
                // a little trumpet to hear with
                k.boss(c + out * 0.18 * hk, out, 3.1 * hk, 3.1 * hk, 0.56 * hk, 0.38 * hk, Dab::ShellLight, h);
                k.cone(c + out * 2.1 * hk + Vec3::Y * 0.6 * hk, c + out * 0.3 * hk, 1.50 * hk, 0.52 * hk, 8, Dab::Joint, Dab::Black, h);
                k.collar(c + out * 2.05 * hk + Vec3::Y * 0.58 * hk, out + Vec3::Y * 0.28, 1.66 * hk, 0.26 * hk, Dab::Trim, h);
            }
            Ears::Buttons => {
                k.boss(c + out * 0.20 * hk, out, 3.0 * hk, 3.0 * hk, 0.72 * hk, 0.34 * hk, Dab::ShellLight, h);
                k.boss(c + out * 0.56 * hk, out, 2.2 * hk, 2.2 * hk, 0.24 * hk, 0.14 * hk, Dab::ShellDark, h);
                for (dy, dz) in [(0.40f32, 0.40f32), (-0.40, 0.40), (0.40, -0.40), (-0.40, -0.40)] {
                    k.plate(c + out * 0.70 * hk + Vec3::new(0.0, dy, dz) * hk, Vec3::new(0.08, 0.34, 0.34) * hk, Quat::IDENTITY, Dab::Black, h);
                }
            }
        }
        // the line the jaw opens along, and the latch that keeps it shut, with a slot for a screwdriver
        let at = |k: &Kit, y: f32, z: f32| k.head(6.5 * side, y, z) + out * 0.02 * hk;
        let (p, q) = (at(k, 3.27, -5.7), at(k, 3.27, 1.8));
        k.plate((p + q) * 0.5, Vec3::new(0.08 * hk, 0.17 * hk, (p - q).length()), Quat::IDENTITY, Dab::Black, h);
        let (p, q) = (at(k, 3.9, 2.05), at(k, 4.95, 2.05));
        k.plate((p + q) * 0.5, Vec3::new(0.08 * hk, (p - q).length(), 0.17 * hk), Quat::IDENTITY, Dab::Black, h);
        let p = at(k, 3.27, 2.68);
        k.boss(p + out * 0.16 * hk, out, 1.95 * hk, 2.05 * hk, 0.46 * hk, 0.34 * hk, Dab::Joint, h);
        k.plate(p + out * 0.41 * hk, Vec3::new(0.06, 1.12, 0.27) * hk, rx(-32.0), Dab::Black, h);
    }
    // the port at the back of it
    let p = k.head(0.0, 2.75, 6.5);
    k.boss(p + Vec3::Z * 0.12 * hk, Vec3::Z, 1.6 * hk, 2.3 * hk, 0.42 * hk, 0.20 * hk, Dab::Joint, h);
    k.plate(p + Vec3::Z * 0.34 * hk, Vec3::new(1.30, 0.84, 0.06) * hk, Quat::IDENTITY, Dab::Black, h);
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
    // the lower end of it, that goes over a neck
    let c = Vec3::new(0.0, k.s.chin - 0.34 * hk, 0.35 * k.k);
    k.hull(c, Quat::IDENTITY, &[[0.46 * hk, 1.36 * hk, 1.36 * hk, 0.0, 0.0], [0.24 * hk, 1.50 * hk, 1.50 * hk, 0.0, 0.0], [-0.20 * hk, 1.54 * hk, 1.54 * hk, 0.0, 0.0], [-0.40 * hk, 1.40 * hk, 1.40 * hk, 0.0, 0.0]], 0.56, Dab::Joint, &|_| h);
    let at = k.b.v.len();
    pins(k, a);
    k.b.is_hair(at, Hair::Tied);
}

/// Ribbons and things in her hair.
fn pins(k: &mut Kit, a: &Art) {
    let h = W::one(B::Head);
    let hk = k.hk();
    if k.l.grade <= 1 {
        return;
    }
    let shown = if k.clad.hat { &[][..] } else { a.wig.pins };
    for p in shown {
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
    match k.clad.lenses {
        0 if a.specs => spectacles(k, 1),
        0 => {}
        n => spectacles(k, n),
    }
}

/// A frame before each of her lenses: square, round or dark; or a single one, on a cord.
fn spectacles(k: &mut Kit, of: u8) {
    let h = W::one(B::Head);
    let hk = k.hk();
    let (ex, ey) = on_plate(EYE.0, EYE.1);
    let zf = k.head(0.0, 0.0, PLATE).z - 0.55 * hk;
    for side in [1.0f32, -1.0] {
        if of == 4 && side < 0.0 {
            continue;
        }
        let mut c = k.head(ex.abs() * side, ey, 0.0);
        c.z = zf;
        if of == 2 || of == 4 {
            for i in 0..8 {
                let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
                k.plate(c + Vec3::new(a.sin() * 2.66, a.cos() * 2.82, 0.0) * hk, Vec3::new(2.36, 0.32, 0.32) * hk, Quat::from_rotation_z(-a), Dab::Trim, h);
            }
        } else {
            for (d, s) in [(Vec3::Y * 2.8, Vec3::new(5.1, 0.34, 0.34)), (Vec3::Y * -2.8, Vec3::new(5.1, 0.34, 0.34)), (Vec3::X * 2.40, Vec3::new(0.34, 5.6, 0.34)), (Vec3::X * -2.40, Vec3::new(0.34, 5.6, 0.34))] {
                k.plate(c + d * hk, s * hk, Quat::IDENTITY, if of == 3 { Dab::Black } else { Dab::Trim }, h);
            }
            if of == 3 {
                k.plate(c, Vec3::new(4.6, 5.4, 0.12) * hk, Quat::IDENTITY, Dab::Glass, h);
            }
        }
        if of == 4 {
            // the cord of it, that goes behind her neck
            let (a, b, e) = (c + Vec3::new(2.6, -0.6, 0.1) * hk, k.head(6.9, 1.4, -3.4), k.head(5.4, 0.2, 2.0));
            k.hose(&[a, b, e], 0.10 * hk, Dab::Black, &|_| h);
        } else {
            let t = k.head(side * 6.9, ey, -2.8);
            k.plate(t, Vec3::new(0.3, 0.4, 8.8) * hk, Quat::IDENTITY, if of == 3 { Dab::Black } else { Dab::Trim }, h);
        }
    }
    if of != 4 {
        let c = k.head(0.0, ey + 0.4, 0.0);
        k.plate(Vec3::new(c.x, c.y, zf), Vec3::new(1.3, 0.34, 0.34) * hk, Quat::IDENTITY, if of == 3 { Dab::Black } else { Dab::Trim }, h);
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
    // neck, chest, waist and hips, each a casting of its own, with a dark line between any two of them
    let stalk = |q: Sec, _: f32| { let m = q.hw; Sec { cz: 0.35 * u, hw: m * 0.96, hf: m * 0.93, hb: m * 0.93, ch: m * 0.52, bu: 0.0, ..q } };
    k.shell_of(Part::Neck, 0.0, 4.0, &|_| 0.0, &stalk);
    // (flat in front from the chest down, with its corners off; the hips have more off them)
    let egg = |q: Sec, r: f32| Kit::cast(q, if r < 1.5 { 0.62 } else if r < 9.8 { 0.40 } else if r < 12.6 { 0.46 } else { 0.62 }, 0.03);
    let (c0, w0, w1, p0) = (9.78f32, 9.94f32, 12.50f32, 12.66f32);
    k.shell_of(Part::Torso, 0.0, c0, &|_| 0.0, &egg);
    // (toward the end there is nothing left for either end of a casting to be fixed to)
    let whole = shell::age(&k.l) < 3.3;
    if whole {
        k.lid_of(&egg(s.torso(0.0), 0.0), 0.0, true, Dab::ShellLight, W::one(B::Chest));
        k.lid_of(&egg(s.torso(c0), 9.0), 0.0, false, Dab::Black, W::one(B::Chest));
    }
    k.shell_of(Part::Torso, w0, w1, &|_| -0.06 * u, &egg);
    k.shell_of(Part::Torso, p0, 20.0, &|_| 0.0, &egg);
    if whole && !shell::open(&k.l) {
        k.lid_of(&egg(s.torso(w0), w0), -0.06 * u, true, Dab::Black, W::one(B::Spine));
        k.lid_of(&egg(s.torso(w1), w1), -0.06 * u, false, Dab::Black, W::one(B::Spine));
        k.lid_of(&egg(s.torso(p0), p0), 0.0, true, Dab::ShellLight, W::one(B::Spine));
    }
    if whole {
        k.lid_of(&egg(s.torso(20.0), 20.0), 0.0, false, Dab::ShellDark, W::one(B::Pelvis));
    }
    // (what is in there when she bends)
    let q = s.torso(11.2);
    if !shell::open(&k.l) {
        k.dome(Vec3::new(0.0, q.y, (q.hb - q.hf) * 0.5), Vec3::new(q.hw * 0.84, 2.3 * u, (q.hf + q.hb) * 0.41), Quat::IDENTITY, -0.95, 0.95, 4, 12, Dab::ShellDark, W::one(B::Spine));
    }
    for (r, w) in [((c0 + w0) * 0.5, B::Chest), ((w1 + p0) * 0.5, B::Spine)] {
        if whole {
            k.band(&egg(s.torso(r), 11.0), 0.03 * u, 0.13 * u, Dab::Black, W::one(w));
        }
    }
    // shoulders: a gasket, and a hollow for the ball
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = s.arm_at(side);
        let out = Vec3::X * side;
        let c = Vec3::new(side * (s.torso(2.4).hw - 0.12 * u), at.joint + 0.22 * u, -0.05 * u);
        k.boss(c, out, 2.45 * u, 2.70 * u, 0.90 * u, 0.30 * u, Dab::Black, W::one(B::Chest));
        if k.bare[1 + i] {
            k.socket(c + out * 0.34 * u, out, 1.15 * u, W::one(B::Chest));
        }
        let l = s.leg_at(side);
        if k.bare[3 + i] {
            k.socket(Vec3::new(side * l.x, s.torso(19.7).y, 0.0), Vec3::NEG_Y, 1.6 * u, W::one(B::Pelvis));
        }
    }
    if k.bare[0] {
        let c = Vec3::new(0.0, s.shoulder + 0.7 * u, 0.35 * u);
        k.socket(c, Vec3::Y, 1.25 * u, W::one(B::Neck));
    }
    if a.key && !k.clad.chest {
        let c = Vec3::new(0.0, s.torso(5.0).y, s.torso(5.0).hb * 0.98);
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
    let side = k.side();
    let sd = side as i8;
    if shell::open(&k.l) {
        k.arm_frame(Works::Clock);
    }
    // a cap of polished metal over the ball of the shoulder
    let dome = [[1.34f32, 0.56f32, 0.64f32], [1.00, 1.08, 1.20], [0.42, 1.50, 1.64], [-0.34, 1.60, 1.75], [-0.80, 1.44, 1.58], [-1.04, 1.18, 1.32]].map(|[y, w, d]| [y * u, w * u, d * u, 0.0, 0.0]);
    k.hull(a.shoulder + Vec3::Y * 0.06 * u, Quat::IDENTITY, &dome, 0.50, Dab::Joint, &|_| W::one(up));
    let p = Part::Arm(sd);
    let cast = |q: Sec, _: f32| Kit::cast(q, 0.42, 0.02);
    // each half of it is a tube with its edges broken, and hangs on a narrower thing than itself
    let (r0, r1, r2, r3) = (2.15f32, 8.95f32, 10.1f32, 18.95f32);
    let end = |r: f32| if r < r0 + 0.01 || (r - r1).abs() < 0.01 || (r - r2).abs() < 0.01 || r > r3 - 0.01 { -0.26 * u } else { 0.0 };
    k.shell_of(p, r0, r1, &end, &cast);
    k.lid_of(&cast(k.s.arm(side, r0), 0.0), -0.26 * u, true, Dab::ShellLight, W::one(up));
    k.lid_of(&cast(k.s.arm(side, r1), 0.0), -0.26 * u, false, Dab::ShellDark, W::one(up));
    // the elbow: a ball inside, and a polished ring round it
    k.ball(a.elbow, Vec3::new(0.86, 0.98, 0.92) * u, Dab::ShellDark, W::one(fo));
    let q = k.s.arm(side, 9.5);
    ring(k, a.elbow, q.hw * 0.84, q.hf * 0.84, 1.02 * u, W::one(fo));
    k.shell_of(p, r2, r3, &end, &cast);
    k.lid_of(&cast(k.s.arm(side, r2), 0.0), -0.26 * u, true, Dab::ShellLight, W::one(fo));
    k.lid_of(&cast(k.s.arm(side, r3), 0.0), -0.26 * u, false, Dab::ShellDark, W::one(fo));
    let w = a.wrist + Vec3::Y * 0.42 * u;
    let q = k.s.arm(side, 19.6);
    ring(k, w, q.hw * 0.92, q.hf * 0.92, 0.74 * u, W::one(ha));
    hand(k, a.wrist + Vec3::Y * 0.16 * u, a.hand, u, Dab::Shell, Dab::ShellDark);
}

/// A shoe of the colour of a part's own dab, for whoever has feet that would go in one.
pub fn foot(k: &mut Kit, side: f32, _thin: f32) {
    let o = k.dab(Dab::Own);
    crate::body::gown::shoe(k.b, k.s, k.rest, side, 0.05 * k.k, 23.0, [o; 3]);
}

/// A ring of polished metal between two castings, its edges broken.
pub fn ring(k: &mut Kit, c: Vec3, hw: f32, hd: f32, high: f32, w: W) {
    let h = high * 0.5;
    // (it leans in toward the top and more so underneath: so there is sky on most of it, and ground on the rest)
    k.hull(c, Quat::IDENTITY, &[[h, hw * 0.84, hd * 0.84, 0.0, 0.0], [h * 0.52, hw * 1.0, hd * 1.0, 0.0, 0.0], [-h * 0.34, hw * 1.05, hd * 1.05, 0.0, 0.0], [-h, hw * 0.88, hd * 0.88, 0.0, 0.0]], 0.50, Dab::Joint, &|_| w);
}

/// Five fingers, three joints to each. The palm faces the body and the thumb goes forward, as an arm hangs.
pub fn hand(k: &mut Kit, wrist: Vec3, long: f32, u: f32, skin: Dab, gap: Dab) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    // (a left hand on the right has its thumb behind)
    let fore = k.side() * k.made();
    let side = k.side();
    let g = long / 4.35;
    // the palm: narrow at the wrist, and as wide as four fingers where they begin
    k.hull(wrist, Quat::IDENTITY, &[[0.0, 0.40 * g, 0.62 * g, 0.0, 0.0], [-0.34 * g, 0.50 * g, 0.80 * g, 0.0, 0.0], [-1.42 * g, 0.47 * g, 1.16 * g, 0.0, 0.0], [-1.78 * g, 0.38 * g, 1.12 * g, 0.0, 0.0]], 0.34, skin, &|_| W::one(ha));
    let top = wrist.y - 1.80 * g;
    const JOINT: [[f32; 3]; 4] = [[0.92, 0.56, 0.44], [1.02, 0.62, 0.48], [0.94, 0.58, 0.45], [0.72, 0.46, 0.38]];
    for (i, len) in JOINT.iter().enumerate() {
        let z = (-0.885 + 0.59 * i as f32) * g * fore;
        let r = [0.245, 0.25, 0.245, 0.215][i] * g;
        let (mut y, mut x) = (top, wrist.x);
        for (j, l) in len.iter().enumerate() {
            let l = l * g;
            let lean = -side * [0.04, 0.16, 0.30][j];
            let m = Vec3::new(x + lean * l * 0.5, y - l * 0.5, z);
            let t = r * (1.0 - 0.07 * j as f32);
            k.block(m, Vec3::new(t * 2.1, l * 0.93, t * 2.0), Quat::from_rotation_z(-lean), t * 0.30, skin, W::one(fi));
            if j < 2 {
                k.plate(Vec3::new(x + lean * l, y - l, z), Vec3::new(t * 1.4, 0.16 * g, t * 1.4), Quat::IDENTITY, gap, W::one(fi));
            }
            x += lean * l;
            y -= l;
        }
    }
    // the thumb
    let b = Vec3::new(wrist.x - side * 0.14 * g, wrist.y - 0.62 * g, -0.86 * g * fore);
    let d = Vec3::new(-side * 0.10, -0.80, -0.60 * fore).normalize();
    k.ball(b, Vec3::splat(0.34 * g), gap, W::one(ha));
    let mut at = b + d * 0.10 * g;
    for (l, r) in [(0.96f32, 0.255f32), (0.72, 0.225)] {
        k.block(at + d * l * 0.5 * g, Vec3::new(r * 2.0 * g, l * 0.92 * g, r * 2.0 * g), along(-d), 0.075 * g, skin, W::one(th));
        at += d * l * g;
    }
    let _ = u;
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
    let hip = Vec3::new(k.s.leg(side, 1.0).cx, l.hip.y - 0.5 * u, 0.0);
    if shell::open(&k.l) { k.ball(hip, Vec3::splat(1.25 * u), Dab::JointDark, W::one(th)) } else { k.ball(hip, Vec3::new(1.9, 1.9, 2.0) * u, Dab::ShellDark, W::one(th)) }
    let egg = |q: Sec, _: f32| Kit::cast(q, 0.46, 0.05);
    k.shell_of(p, 0.6, 11.72, &|_| 0.0, &egg);
    k.lid_of(&egg(k.s.leg(side, 0.6), 0.0), 0.0, true, Dab::ShellLight, W::one(th));
    k.lid_of(&egg(k.s.leg(side, 11.7), 0.0), 0.0, false, Dab::ShellDark, W::one(th));
    // the knee: a ball inside, a polished band round it, and a dark line where it meets what is over and under it
    let q = egg(k.s.leg(side, 12.6), 0.0);
    let mid = Vec3::new(q.cx, l.knee.y - 0.06 * u, (q.hb - q.hf) * 0.5);
    k.ball(mid, Vec3::new(1.50, 1.46, 1.50) * u, Dab::ShellDark, W::one(sh));
    let (w, d) = (q.hw * 0.97, (q.hf + q.hb) * 0.485);
    k.hull(mid, Quat::IDENTITY, &[[0.70 * u, w * 0.90, d * 0.90, 0.0, 0.0], [0.50 * u, w * 1.02, d * 1.02, 0.0, 0.0], [-0.52 * u, w * 0.96, d * 0.96, 0.0, 0.0], [-0.70 * u, w * 0.88, d * 0.88, 0.0, 0.0]], 0.46, Dab::Joint, &|_| W::one(sh));
    for (r, w) in [(11.80f32, th), (13.55, sh)] {
        let q = egg(k.s.leg(side, r), 0.0);
        k.band(&q, 0.05 * u, 0.13 * u, Dab::Black, W::one(w));
    }
    k.shell_of(p, 13.65, 24.6, &|_| 0.0, &egg);
    k.lid_of(&egg(k.s.leg(side, 13.65), 0.0), 0.0, true, Dab::ShellLight, W::one(sh));
    k.lid_of(&egg(k.s.leg(side, 24.6), 0.0), 0.0, false, Dab::ShellDark, W::one(sh));
    let an = Vec3::new(k.s.leg(side, 24.6).cx, l.ankle.y - 0.05 * u, 0.0);
    k.ball(an, Vec3::new(0.94, 0.90, 1.0) * u, Dab::Joint, W::one(ft));
    if !k.clad.shoes {
        // shoes, fired on with the rest
        let o = k.dab(Dab::Own);
        let high = if art(&k.l).hose == Hose::Buttoned { 17.2 } else { 20.9 };
        crate::body::gown::shoe(k.b, k.s, k.rest, side, 0.10 * u, high, [o; 3]);
        if high < 20.0 {
            for i in 0..4 {
                let q = k.s.leg(side, 18.2 + 1.7 * i as f32);
                k.plate(Vec3::new(q.cx + side * (q.hw * 0.62), q.y, -q.hf * 0.80 - 0.16 * u), Vec3::splat(0.26 * u), Quat::from_rotation_y(-side * 0.7), Dab::ShellLight, W::one(sh));
            }
        }
    }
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
        let (u, v) = (x.gx as f32 + 0.5 * x.sub[0] as f32, x.row as f32 + 0.5 * x.sub[1] as f32);
        let n = (crate::noise::tile_value(seed ^ 0x601D, u / 6.0, v / 7.0, 64) - 0.5).abs();
        if n < 0.018 { Ink::new(Rgb::hex(0xC99A34), Stuff::Metal).lit(1.0) } else { i }
    };
    // half a texel, counted from the top of a part
    let half = |x: &Tx| x.row * 2 + x.sub[1];
    // the linen that is modelled and glazed with the rest of her: there is nothing under it
    let linen = t.shell.mix(Rgb::hex(0xF4F2F0), 0.55);
    match seat {
        Seat::Head => {
            q.part(c, Part::Head, &|x| {
                let mut i = china(t.shell);
                if x.face == 2 && x.mid().abs() < 0.6 && x.sub[0] == (x.mid() < 0.0) as i32 && x.row > 1 && x.row < 9 { i = i.seam(0.4) }
                gold(x, i)
            });
            q.crown(c, &|_, _, _| china(t.shell));
        }
        Seat::Torso => {
            q.part(c, Part::Neck, &|x| china(t.shell).lit(if x.row > 2 { -0.8 } else { 0.0 }));
            q.part(c, Part::Torso, &|x| {
                let (m, h) = (x.mid().abs(), half(x));
                // under the fullest of the chest it is in the shade; the hips are glazed once more than the rest
                let i = if h >= 25 { china(linen) } else { body(x) };
                let i = match h { 11 | 12 if x.face == 0 => i.lit(-0.9), 13..=17 if x.face == 0 => i.lit(-0.5), 18 | 19 | 24 | 25 => i.seam(0.8), _ => i };
                if x.face == 2 && m < 0.6 && x.sub[0] == (x.mid() < 0.0) as i32 && h > 4 && h < 18 { return i.seam(0.4); }
                gold(x, i)
            });
        }
        Seat::ArmL | Seat::ArmR => {
            let sd = seat.side() as i8;
            q.part(c, Part::Arm(sd), &|x| {
                let i = body(x);
                gold(x, match half(x) { 4 | 17 | 20 | 21 | 37 => i.seam(0.8), _ => i })
            });
            q.part(c, Part::Hand(sd), &|_| china(t.shell));
        }
        Seat::LegL | Seat::LegR => {
            let sd = seat.side() as i8;
            q.part(c, Part::Leg(sd), &|x| {
                let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
                let over = |c: u32, s: Stuff| Ink::new(Rgb::hex(c), s);
                // what is painted on over it
                let i = match a.hose {
                    Hose::Stocking(c) if h >= 12 => { let i = over(c, Stuff::Porcelain); if h == 12 || h == 13 { i.lit(1.0) } else if x.face == 2 && x.mid().abs() < 0.6 && x.sub[0] == 0 { i.lit(-1.4) } else { i } }
                    Hose::Sock(c) if h >= 37 + (g % 6 < 3) as i32 => { let i = over(c, Stuff::Cloth); if h < 41 { i.lit(if g % 3 == 0 { -0.6 } else { 0.8 }) } else { i } }
                    Hose::Laced(c) if h > 27 && { let z = (h * 2 + if x.face % 2 == 0 { (x.mid() * 1.2) as i32 } else { 0 }).rem_euclid(14); z < 2 } => over(c, Stuff::Cloth),
                    _ => body(x),
                };
                gold(x, match h { 22 | 23 | 27 | 28 => i.seam(0.8), _ => i })
            });
            q.part(c, Part::Foot(sd), &|_| china(Rgb::hex(a.shoes)));
        }
    }
    q.dabs(c, seat, Stuff::Porcelain, Rgb::hex(a.ribbon));
    if seat.leg() {
        q.own(c, seat, Rgb::hex(a.shoes), Stuff::Enamel);
    }
}

// ---------------------------------------------------------------- her face

pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let a = art(&m.head);
    let t = m.tints();
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, t.shell, 0.012);
    let shade = t.shell.mix(Rgb::hex(0x6A6468), 0.40);
    // where the plates of it meet round the jaw, one can just see
    for x in [16, 35] {
        for y in 48..FACE - 1 {
            c.over(x, y, shade, 0.16);
        }
    }
    // the hollow each eye lies in: deepest over it, and hardly there underneath
    for i in 0..2 {
        let cx = if i == 0 { EYE.0 } else { 52.0 - EYE.0 };
        for y in 10..40 {
            for x in 1..FACE - 1 {
                let (u, v) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - EYE.1);
                let d = visage::oval(u, v, EYE.2, EYE.3, 2.6);
                let deep = (0.34 - 0.28 * ((v + EYE.3) / (1.5 * EYE.3)).clamp(0.0, 1.0)) * (1.0 - (d - 1.0) / 0.46);
                if d > 0.9 && deep > 0.02 {
                    c.over(x, y, shade, deep);
                }
            }
        }
    }
    rouge(&mut c, m, a, st);
    // the light on the bridge of her nose, and the shadow under the end of it
    for x in 24..28 {
        c.over(x, 38, shade, if x == 24 { 0.55 } else { 0.95 });
        if x == 25 || x == 26 { c.over(x, 34, Rgb::hex(0xFFFCF6), 0.50) }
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
    // the gasket round it, and a screw in each of the lower corners
    let black = Rgb::hex(0x2A2724);
    for y in 0..FACE {
        c.set(0, y, black);
        c.set(FACE - 1, y, black);
        c.set(y, FACE - 1, black);
    }
    c.set(1, FACE - 2, black);
    c.set(FACE - 2, FACE - 2, black);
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
    let k = (0.66 + 0.04 * m.cast.rouge + 0.32 * st.blush - 0.40 * st.pallor - 0.05 * m.age()).clamp(0.12, 0.98);
    for side in 0..2 {
        let cx = if side == 0 { 8.0 } else { 44.0 };
        for y in 34..48 {
            for x in 1..FACE - 1 {
                let d = visage::oval(x as f32 + 0.5 - cx, y as f32 + 0.5 - 40.4, 5.6, 4.2, 2.2);
                // put on with a puff: palest in the middle of it, and gone within two texels of the edge
                let much = if d < 0.56 { 0.90 } else if d < 0.92 { 1.0 } else if d < 1.06 { 0.74 } else if d < 1.20 { 0.40 } else if d < 1.36 { 0.16 } else { continue };
                c.over(x, y, col, k * much);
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
                let (x, y) = (cx as i32 - 6 + (12.0 * m.h(i, 5 + side as i64)) as i32, 36 + (7.0 * m.h(i, 9 + side as i64)) as i32);
                c.over(x, y, Rgb::hex(0xA8704A), 0.62);
            }
        }
    }
    if a.freckles {
        for i in 0..5i64 {
            c.over(21 + (10.0 * m.h(i, 15)) as i32, 40 + (2.0 * m.h(i, 16)) as i32, Rgb::hex(0xA8704A), 0.5);
        }
    }
}

/// Where an eye is on the plate, and how large: across, down, half its width and half its height.
const EYE: (f32, f32, f32, f32) = (13.5, 26.0, 9.5, 10.0);
/// The outline of a lens: squarer over the middle than under it.
fn lens(x: f32, y: f32, rx: f32, ry: f32) -> f32 {
    visage::oval(x, y, rx, ry, if y < 0.0 { 4.0 } else { 2.35 })
}

/// A lens as large as a saucer, two lids over it, and a brow.
fn eye(c: &mut Canvas, m: &Mask, a: &Art, st: &FaceState, i: usize) {
    let t = m.tints();
    let big = 1.0 + 0.018 * m.cast.eye.clamp(-2.0, 1.2);
    let (rx, ry) = (EYE.2 * big, EYE.3 * big);
    let cx = if i == 0 { EYE.0 } else { 52.0 - EYE.0 };
    let cy = EYE.1;
    let out = if i == 0 { -1.0f32 } else { 1.0 };
    let inn = |x: f32| ((x - cx) / rx) * -out;
    let ruin = st.ruined[i].max(st.bruise[i] * 0.2);
    let rest = (a.lid + if a.lid > 0.1 { 0.045 * m.cast.lid } else { 0.0 }).clamp(0.0, 1.08);
    let lid = if a.lid < 0.1 { ((st.lid[i] - 1.02) / 0.2).clamp(0.0, 1.0) } else { (st.lid[i] * rest * (1.0 - 0.25 * st.tired)).clamp(0.0, 1.22) };
    // (whoever goes about with them closed has them open when she is off: there is nobody to keep them shut)
    let lid = if !m.on && a.lid < 0.1 { 0.46 } else { lid };
    // (one of them has stopped going all the way up)
    let lid = if m.age() > 2.6 && i == (m.seed / 2 % 2) as usize { lid.min(0.62) } else { lid };
    let squint = st.squint[i].clamp(0.0, 1.0);
    let f = st.furrow[i].clamp(-1.0, 1.0);
    // (whatever pulls at a brow pulls at the lid under it: grief at the outer corner of it, anger at the inner)
    let lid = if lid > 0.7 { lid.min(1.0 - 0.24 * ((f.abs() - 0.25) / 0.75).max(0.0)) } else { lid };
    let merry = st.smile > 0.45 && lid < 0.35;
    let shut = lid < 0.12;
    // (she goes about with them closed; when she means it she closes them tighter)
    let tight = if a.lid < 0.1 { (1.0 - st.lid[i]).clamp(0.0, 1.0) * 1.6 } else { 0.0 };
    // where the upper lid is: out of the way altogether when nothing is the matter
    let top = |x: f32| {
        let u = ((x - cx) / rx).clamp(-1.0, 1.0);
        let base = cy + tight + 0.58 * ry + (-1.70 * ry) * lid.min(1.0) - (lid - 1.0).max(0.0) * 6.0;
        let arc = 1.0 - u * u;
        base + f * inn(x) * 2.9 - f.max(0.0) * -0.6 + if merry { -4.0 * arc * (1.0 - lid) } else { 1.9 * arc * (1.0 - lid).max(0.0) - 0.6 * arc * lid.min(1.0) }
    };
    let low = |x: f32| { let u = ((x - cx) / rx).clamp(-1.0, 1.0); cy + ry * (1.04 - 0.58 * squint * (1.0 - 0.4 * u * u)) };
    let base = m.cast.iris(Rgb::hex(a.iris));
    // (the one with something in it that nobody put there has one eye of another colour)
    let ir = if m.cast.ghost && i == 1 { base.shift(0.05, 0.9, 1.3) } else { base };
    let dim = if m.on { ((0.16 - m.charge) / 0.16).clamp(0.0, 1.0) * 0.6 } else { 0.0 } + if m.age() > 2.6 && i == (m.seed % 2) as usize { 0.35 + 0.3 * (st.clock * 9.0).sin().max(0.0) } else { 0.0 };
    let dark = |c: Rgb| if dim > 0.01 { c.lerp(Rgb::hex(0x1A1C24), dim.min(0.9)) } else { c };
    // (measured off the third and the fifth in the picture: one smooth dome in the colour of the shell, the darker the lower she
    // carries it, and a thin line round the top of it)
    let lid_c = t.shell.mix(Rgb::hex(0x9A8E7A), (0.40 - (a.lid - 0.55).max(0.0) * 3.7).max(0.14));
    let ink = Rgb::hex(0x211E20);
    // the glass, whatever its colour, is lit from behind: this is how pale it is where
    let [_, ia, ib] = ir.lab();
    let glass = |l: f32, k: f32| Rgb::from_lab([l, ia * k, ib * k]);
    // (measured off the first of them that ever was painted)
    let (rim, field, low_field, ring, low_ring) = (glass(0.622, 0.70), glass(0.724, 0.585), glass(0.764, 0.475), glass(0.770, 0.470), glass(0.800, 0.385));
    let (navy, over, disc, hole, halo) = (glass(0.382, 0.62), glass(0.470, 0.75), glass(0.574, 0.69), glass(0.272, 0.45), glass(0.664, 0.70));
    let g = st.gaze[i];
    let (ix, iy) = (cx + 0.5 + (g[0].clamp(-1.0, 1.0) * 4.0 * big).round(), cy - (g[1].clamp(-1.0, 1.0) * 4.0).round());
    for y in (cy - ry - 3.0) as i32..=(cy + ry + 3.0) as i32 {
        for x in (cx - rx - 3.0) as i32..=(cx + rx + 3.0) as i32 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = lens(px - cx, py - cy, rx, ry);
            if d > 1.0 {
                // the edge of it, dark where it turns under
                let (s, v) = (inn(px), (py - cy) / ry);
                if shut {
                    if d < 1.10 && (v < 0.2 || s.abs() > 0.4) && m.h(x as i64, y as i64) > 0.30 {
                        c.over(x, y, Rgb::hex(0x5E5852), 0.72);
                    }
                } else if d < 1.056 && v > 0.42 && s.abs() > 0.38 {
                    c.over(x, y, if s < 0.0 { navy.lerp(ink, 0.45) } else { navy }, 0.88);
                } else if d < 1.12 && v > 0.9 && s.abs() <= 0.30 {
                    c.over(x, y, Rgb::hex(0x5C5258), 0.74);
                } else if (-0.25..0.22).contains(&v) && s > 0.0 && d < 1.12 {
                    // (it stands out a little on the side of the nose)
                    c.put(x, y, if m.on && m.charge > 0.02 { let q = dark(rim); [q.0, q.1, q.2, GLIMMER] } else { let q = rim.lerp(ink, 0.7); [q.0, q.1, q.2, 255] });
                }
                continue;
            }
            let (tp, lw) = (top(px), low(px));
            if py < tp || py > lw || shut {
                // a lid
                let up = py < tp || shut;
                let mut col = if up { lid_c } else { lid_c.lerp(t.shell, 0.45) };
                if d > 0.895 {
                    col = col.scale(if up && py < cy + 0.15 * ry { 0.70 } else { 0.86 });
                }
                c.set(x, y, col);
                continue;
            }
            if !m.on {
                // nobody in: two black lenses, as deep as wells, and a little of the colour at the edge of them
                let edge = d > 0.92 && inn(px) > 0.5 && m.h(x as i64, y as i64 + 90) > 0.60;
                c.set(x, y, if edge { glass(0.60, 0.8) } else { Rgb::hex(0x262425) });
                continue;
            }
            // a rim, a pale ring inside it with one texel between them, and the light lies at the bottom of it
            let v = ((py - (cy - ry)) / (2.0 * ry)).clamp(0.0, 1.0);
            let (deep, lit) = ((1.0 - d) * rx.min(ry), ((v - 0.10) / 0.10).clamp(0.0, 1.0));
            let ground = field.lerp(low_field, ((v - 0.42) / 0.40).clamp(0.0, 1.0));
            let mut col = if deep < 1.0 { rim.lerp(field, 0.10 * v) } else if deep < 2.0 { ground.lerp(rim, 0.52 * (1.0 - lit)) } else if deep < 3.0 { ground.lerp(ring.lerp(low_ring, ((v - 0.5) / 0.4).clamp(0.0, 1.0)), lit) } else { ground };
            let (dx, dy) = (px - ix, py - iy);
            let e = visage::oval(dx, dy, 4.0 * big, 5.0 * big, 2.0);
            if (1.0..1.17).contains(&e) && dx.abs() < 4.0 * big && deep >= 1.0 {
                col = halo.lerp(ground, 0.16);
            }
            if e < 1.0 {
                col = if e > 0.76 { navy } else { over.lerp(disc, ((dy + 2.6) / 5.4).clamp(0.0, 1.0)) };
                // the hole in the middle of it, and what is lit behind
                let wide = 0.62 + 0.76 * st.pupil[i].clamp(0.0, 1.0);
                if visage::oval(dx - 0.5, dy + 0.5, 1.55 * wide, 2.55 * wide, 2.0) < 1.0 {
                    col = hole;
                }
                if (dx - 0.5).abs() < 0.5 && dy.abs() < 1.0 {
                    col = glass(0.63, 0.56);
                }
            }
            col = col.lerp(Rgb::hex(0xF0B8B4), (st.tears * 0.16).min(0.3));
            if lid < 0.9 && py - tp < 1.3 {
                col = col.scale(0.72);
            } else if lid < 0.9 && py - tp < 2.4 {
                col = col.scale(0.90);
            }
            let col = dark(col);
            c.put(x, y, [col.0, col.1, col.2, if m.charge > 0.02 { GLIMMER } else { 255 }]);
        }
    }
    // light in them
    if m.on && ruin < 0.4 && !shut {
        let mut dot = |dx: i32, dy: i32, col: Rgb, k: f32| {
            let (px, py) = (ix as i32 + dx, iy as i32 + dy);
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            if fy > top(fx) + 0.8 && fy < low(fx) - 0.4 && lens(fx - cx, fy - cy, rx, ry) < 0.97 {
                c.over(px, py, col, k * (1.0 - dim));
            }
        };
        let white = Rgb::hex(0xFDFEFF);
        match st.glint {
            Glint::Normal => {
                for (x, y, k) in [(-3, -4, 1.0), (-2, -4, 1.0), (-4, -3, 1.0), (-3, -3, 1.0), (-2, -3, 1.0), (-1, -3, 0.97), (-4, -2, 0.42), (-3, -2, 1.0), (-2, -2, 1.0)] {
                    dot(x, y, white, k);
                }
                for (x, y, k) in [(2, 3, 0.80), (3, 3, 0.94), (2, 4, 0.94), (3, 4, 0.82)] {
                    dot(x, y, Rgb::hex(0xEEF3FF), k);
                }
            }
            Glint::Heart => {
                for (y, r) in [b"11.11", b"11111", b"11111", b".111.", b"..1.."].iter().enumerate() {
                    for (x, v) in r.iter().enumerate() {
                        if *v == b'1' { dot(x as i32 - 3, y as i32 - 3, white, 0.97) }
                    }
                }
            }
            Glint::Swirl => {
                for k in 0..14 {
                    let q = k as f32 * 0.8 + st.clock * 3.0;
                    let r = 0.3 + k as f32 * 0.32;
                    dot((q.cos() * r - 0.5).floor() as i32, (q.sin() * r - 0.5).floor() as i32, white, 0.9);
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
                let d = lens(px - cx, py - cy, rx, ry);
                if d < 0.94 {
                    let n = m.h(x as i64 / 2, y as i64 / 2);
                    let ring = visage::oval(px - cx, py - cy, 4.0, 4.0, 2.0);
                    let mut col = Rgb::hex(0x101014).lerp(Rgb::hex(0x2A2A30), n);
                    if (0.8..1.05).contains(&ring) { col = t.joint.scale(0.7) }
                    if ring < 0.35 && (st.clock * 7.0).sin() > 0.2 { col = Rgb::hex(0xFF7A3A) }
                    if d > 0.78 && n < 0.45 { col = low_field } // what is left of the glass
                    c.set(x, y, col);
                }
            }
        }
        visage::run_down(c, m, cx as i32 - 1, (cy + ry) as i32, 9, Rgb::hex(0x1A1512), 70 + i as i64);
    }
    // the edge of the upper lid: how it was painted, texel by texel, counted from the middle toward the nose
    const LINE: [(i32, i32, i32); 18] = [(-9, 1, 1), (-8, 0, 1), (-7, 0, 0), (-6, 0, 1), (-5, 0, 1), (-4, -1, 0), (-3, -1, 0), (-2, -1, 0), (-1, -1, 0), (0, -1, 0), (1, 0, 0), (2, 0, 1), (3, 0, 1), (4, 0, 0), (5, 0, 0), (6, 0, 0), (7, 1, 1), (8, 1, 1)];
    let at = |s: i32| if out < 0.0 { 14 + s } else { 37 - s };
    for (s, p, q) in LINE {
        let x = at(s);
        let px = x as f32 + 0.5;
        // (it goes down with the lid, and lies along the edge of it)
        let y0 = if lid > 0.93 { (cy - ry - 1.0 - (lid - 1.0).max(0.0) * 5.0).round() as i32 } else { top(px).max(cy - ry - 1.0) as i32 - 1 };
        if lid <= 0.93 && lens(px - cx, y0 as f32 + 1.5 - cy, rx, ry) > 1.12 {
            continue;
        }
        let (p, q) = if shut { (0, 0) } else if lid <= 0.93 { (p.min(0), 0) } else { (p, q) };
        for y in p..=q {
            c.over(x, y0 + y, if lid > 0.93 && y > 0 && s < 5 { navy.lerp(ink, 0.6) } else { ink }, 0.97);
        }
    }
    if shut {
        for j in 0..4 {
            let x = at(-1 - j * 3);
            let px = x as f32 + 0.5;
            let (y, d) = (top(px) as i32, if merry { -1 } else { 1 });
            c.set(x, y + d, ink);
            c.over(x + out as i32, y + 2 * d, ink, 0.8);
        }
    } else {
        // the marks of a brush at the outer corner
        for (dy, k) in [(-1, 0.8f32), (1, 0.7), (5, 0.55), (6, 0.55), (7, 0.55)] {
            c.over(at(-11), cy as i32 + dy, Rgb::hex(0x4A4640), k);
        }
    }
    // the brow, and the two lines that come down from it
    let bc = m.cast.wig(Rgb::hex(a.hair)).mix(Rgb::hex(0x2C2220), 0.80);
    const BROW: [(i32, i32); 16] = [(-3, 0), (-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (-5, 1), (-4, 1), (4, 1), (5, 1), (6, 1), (6, 2), (-2, 1), (-2, 2)];
    let by = cy - ry - 6.0 - st.brow[i] * 2.6 - (lid - 1.0).max(0.0) * 7.0;
    for (n, (s, y)) in BROW.into_iter().enumerate() {
        let u = (6.0 - s as f32) / 10.0; // 0 at the inner end .. 1 at the outer
        let lean = f.max(0.0) * (1.0 - u) * 3.6 + f.min(0.0) * (1.0 - u) * 4.6 - f.min(0.0) * u * 1.6;
        c.over(at(s), (by + lean).round() as i32 + y, bc, if n > 13 { 0.80 } else { 0.95 });
    }
    if m.cast.brow > 0.6 {
        for s in -2..5 {
            let u = (6.0 - s as f32) / 10.0;
            c.over(at(s), (by + f.max(0.0) * (1.0 - u) * 3.6 + f.min(0.0) * ((1.0 - u) * 4.6 - u * 1.6)).round() as i32 + 1, bc, 0.7);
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
    let line = Rgb::hex(0x402E2A);
    let faint = t.shell.mix(Rgb::hex(0x6E655E), 0.55);
    let lip = a.lips.map_or(t.shell.mix(Rgb::hex(0x9A7A74), 0.42), Rgb::hex);
    let open = (st.open.clamp(0.0, 1.0) * 7.0).round() as i32;
    let teeth = st.teeth > 0.45;
    // (it was made with the corners turned up, and has to be pulled to be anything else)
    let smile = if m.on { (st.smile + 0.26).min(1.0) } else { 0.26 };
    let hw = (3.6 + st.wide * 2.2 + smile.abs() * 1.6 - if open > 1 && st.wide < 0.25 { 1.4 } else { 0.0 }).clamp(2.0, 8.0);
    let n = hw.round() as i32;
    let cy = 44.4 + 0.8 * smile.max(0.0);
    let bend = |j: i32, side: f32| { let u = (j as f32 + 0.4) / hw; -(smile + st.smirk * side) * 4.2 * u.max(0.0).powf(3.0) + if smile < -0.05 { smile * -0.6 } else { 0.0 } };
    for side in [-1i32, 1] {
        for j in 0..n {
            let x = if side < 0 { 25 - j } else { 26 + j };
            let y = (cy + bend(j, side as f32)).floor() as i32;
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
                // (no step in it without something to join the two halves of the step)
                if j > 0 {
                    let was = (cy + bend(j - 1, side as f32)).floor() as i32;
                    if was != y { c.over(x - side, y, line, 0.85) }
                }
                if a.lips.is_some() && j <= n / 2 {
                    c.over(x, y - 1, lip, 0.85);
                    c.over(x, y + 1, lip, 0.95);
                }
            }
        }
        // a dimple at the corner
        if open < 2 && !teeth && smile > -0.1 {
            let x = if side < 0 { 25 - n - 1 } else { 26 + n + 1 };
            c.over(x, (cy + bend(n - 1, side as f32)).floor() as i32 - 1, faint, 0.62);
        }
    }
    // what light there is under her lower lip
    if open < 2 && a.lips.is_none() {
        for x in 24..28 {
            c.over(x, 46, faint, 0.42);
        }
    }
}

/// When there is not all of it left.
fn broken(c: &mut Canvas, m: &Mask, a: &Art, st: &FaceState) {
    let g = m.age();
    if g < 2.7 {
        return;
    }
    // (and some have all of it to the last, only that nobody would know them)
    if m.h(3, 91) < 0.45 {
        if g > 3.6 {
            for (i, cx) in [EYE.0, 52.0 - EYE.0].into_iter().enumerate() {
                for y in 14..38 {
                    for x in 0..FACE {
                        let d = visage::oval(x as f32 + 0.5 - cx, y as f32 + 0.5 - EYE.1, EYE.2, EYE.3, 3.0);
                        if d < 1.0 {
                            let n = shell::brick(m.seed, x, y, 3, 2, 92 + i as i64);
                            c.over(x, y, Rgb::hex(if n < 0.4 { 0x2A2522 } else { 0x3A332E }), if d > 0.55 || !m.on { 0.86 } else { 0.55 });
                        }
                    }
                }
            }
        }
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
        let (cx, cy) = (if left { EYE.0 } else { 52.0 - EYE.0 }, EYE.1);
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
