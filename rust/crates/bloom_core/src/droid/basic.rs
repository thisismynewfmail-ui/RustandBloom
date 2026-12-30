//! Basic humanoids: two arms, two legs, and nothing on its face that anybody put there on purpose.
//!
//! The commonest androids there are. They were made by whoever made typewriters, vending machines, shop fittings and
//! crash barriers, each in the shape of what else came out of that works, and given for a face whatever it had lying
//! about: a tube, a price display, two dials. Nobody thought that there would be anything to show on it.
//!
//! This is the catalogue, and the moulds. How they are drawn is in `droid/basic_art.rs`, `droid/basic_more.rs` and
//! `droid/basic_rest.rs`, what with in `droid/basic_kit.rs`, and their faces in `droid/basic_face.rs`.

use super::basic_art as one;
use super::basic_face as face_of;
use super::basic_more as more;
use super::basic_rest as rest;
use super::book::*;
use super::kit::Kit;
use super::knackers;
use super::labor::NOBODYS;
use super::staff::{self, STOOL};
use super::shell::Coat;
use super::visage::Mask;
use super::Seat;
use crate::body::face::FaceState;
use crate::civ::style::{DEEP, GRAU, HEARTH, KURO, METRO, SALT, YUKI};
use crate::color::Canvas;
use crate::life::person::Role;

/// What draws one: its four sorts of part, what is painted on them, and its face.
#[derive(Debug)]
pub struct Art {
    /// (none of them has any. It is what whoever dresses heads looks for)
    pub wig: Option<&'static super::wig::Wig>,
    pub hair: u32,
    pub head: fn(&mut Kit),
    pub torso: fn(&mut Kit),
    pub arm: fn(&mut Kit),
    pub leg: fn(&mut Kit),
    pub paint: fn(&mut Canvas, &Coat, Seat),
    pub face: fn(&Mask, &FaceState) -> Canvas,
}

fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { super::book::Art::Basic(a) => a, _ => match MODELS[0].art { super::book::Art::Basic(a) => a, _ => unreachable!("it is one of these") } }
}
pub fn part(k: &mut Kit) {
    let a = art(&k.l);
    match k.seat { Seat::Head => (a.head)(k), Seat::Torso => (a.torso)(k), Seat::ArmL | Seat::ArmR => (a.arm)(k), _ => (a.leg)(k) }
}
pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    (art(q.l).paint)(c, q, seat)
}
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    (art(&m.head).face)(m, st)
}

// ---------------------------------------------------------------- moulds
// Heights and widths are texels of a body fifty-three high. A shirt is cut to these: so where there is only a stalk of
// rubber for a waist the mould goes on as a body would, and the stalk is drawn inside it.

/// Square as a computer: a chest, a stalk, a bowl, and four boxes to a side.
static CLERK: Mould = Mould {
    torso: &[[0.0, 6.25, 4.05, 4.05], [11.2, 6.25, 4.05, 4.05], [12.0, 5.70, 3.75, 3.75], [13.2, 5.10, 3.45, 3.45], [14.6, 4.80, 3.45, 3.45], [16.5, 4.60, 3.35, 3.40], [18.7, 4.10, 2.90, 3.00], [20.0, 3.85, 2.60, 2.70]],
    arm: &[[0.0, 1.62, 1.92], [8.5, 1.68, 2.00], [10.0, 1.50, 1.78], [12.0, 1.55, 1.88], [18.0, 1.50, 1.80], [20.0, 1.20, 1.38]],
    leg: &[
        [0.0, 1.92, 2.10, 2.15, 2.08], [2.0, 2.00, 2.22, 2.25, 2.08], [11.0, 2.00, 2.22, 2.20, 2.08], [12.5, 1.82, 1.95, 1.95, 2.08], [14.2, 1.95, 2.08, 2.25, 2.08], [21.0, 1.90, 2.00, 2.20, 2.08], [23.2, 1.84, 1.90, 2.08, 2.08],
        [24.6, 1.12, 1.12, 1.12, 2.08], [26.0, 1.08, 1.08, 1.08, 2.08],
    ],
    head: [10.8, 9.9, 10.0], shoulder: 41.4, hip: 24.0, crotch: 23.4, knee: 12.7, ankle: 3.1, joint: 2.45, elbow: 11.0, wrist: 18.7, hand: 4.7, reach: 8.05, foot: [6.0, 3.5], neck: 1.70,
};
/// A cabinet that somebody was meant to sit in front of: short in the leg, and all of a piece as far as the hips.
static TERMINAL: Mould = Mould {
    torso: &[[0.0, 5.10, 2.50, 3.10], [0.8, 5.65, 2.95, 3.35], [4.0, 5.80, 3.35, 3.45], [8.5, 5.80, 3.85, 3.45], [10.8, 5.65, 3.80, 3.35], [12.4, 5.10, 3.40, 3.20], [14.0, 4.75, 3.25, 3.20], [16.4, 4.60, 3.25, 3.35], [18.8, 4.10, 2.85, 2.95], [20.0, 3.80, 2.55, 2.65]],
    arm: &[[0.0, 1.50, 1.62], [3.0, 1.50, 1.62], [8.5, 1.42, 1.54], [12.0, 1.48, 1.60], [16.0, 1.56, 1.68], [19.0, 1.48, 1.58], [20.0, 1.20, 1.28]],
    leg: &[
        [0.0, 1.95, 2.15, 2.25, 2.18], [2.0, 2.02, 2.22, 2.30, 2.18], [8.0, 1.95, 2.14, 2.15, 2.18], [12.5, 1.80, 1.90, 1.90, 2.18], [15.0, 1.90, 1.96, 2.15, 2.18], [20.0, 2.00, 2.06, 2.25, 2.18], [23.4, 2.10, 2.16, 2.30, 2.18],
        [24.8, 1.22, 1.22, 1.22, 2.18], [26.0, 1.16, 1.16, 1.16, 2.18],
    ],
    head: [11.7, 10.4, 11.2], shoulder: 40.4, hip: 22.8, crotch: 21.8, knee: 11.9, ankle: 3.1, joint: 2.30, elbow: 10.6, wrist: 17.8, hand: 4.4, reach: 7.55, foot: [6.6, 4.0], neck: 1.70,
};
/// An astronaut, or somebody's idea of one: thick in every limb, and careful where it treads.
static WALKER: Mould = Mould {
    torso: &[[0.0, 4.25, 2.65, 2.75], [0.8, 5.15, 3.20, 3.20], [4.0, 5.45, 3.50, 3.35], [8.0, 5.25, 3.50, 3.35], [10.4, 4.80, 3.30, 3.20], [12.0, 4.55, 3.20, 3.20], [14.0, 4.75, 3.30, 3.30], [17.0, 4.70, 3.30, 3.45], [19.0, 4.15, 2.80, 3.00], [20.0, 3.80, 2.55, 2.70]],
    arm: &[[0.0, 1.76, 1.96], [4.0, 1.80, 2.00], [8.5, 1.62, 1.82], [10.5, 1.76, 1.96], [13.0, 1.98, 2.18], [17.0, 1.68, 1.84], [19.0, 1.40, 1.50], [20.0, 1.22, 1.32]],
    leg: &[
        [0.0, 2.10, 2.28, 2.38, 2.40], [2.0, 2.25, 2.50, 2.46, 2.40], [6.0, 2.30, 2.58, 2.46, 2.40], [11.0, 2.02, 2.22, 2.18, 2.40], [12.5, 1.84, 1.95, 2.00, 2.40], [15.0, 2.14, 2.18, 2.50, 2.40], [20.0, 2.20, 2.28, 2.55, 2.40], [23.0, 2.06, 2.18, 2.32, 2.40],
        [25.0, 1.36, 1.36, 1.36, 2.40], [26.0, 1.26, 1.26, 1.26, 2.40],
    ],
    head: [10.6, 10.8, 11.0], shoulder: 40.4, hip: 23.2, crotch: 22.0, knee: 12.2, ankle: 3.2, joint: 2.70, elbow: 11.0, wrist: 18.2, hand: 4.5, reach: 7.95, foot: [8.2, 4.5], neck: 2.00,
};
/// Broad at the shoulder, nothing at the waist, long in the leg: what is drawn on the box.
static HERO: Mould = Mould {
    torso: &[[0.0, 4.50, 2.40, 2.70], [0.8, 5.70, 2.90, 3.10], [3.2, 5.80, 3.45, 3.20], [6.5, 5.10, 3.40, 3.00], [9.0, 4.30, 3.00, 2.85], [11.8, 4.00, 2.80, 2.80], [14.0, 4.25, 2.95, 3.00], [16.4, 4.40, 3.00, 3.15], [18.6, 4.10, 2.70, 2.90], [20.0, 3.60, 2.40, 2.60]],
    arm: &[[0.0, 1.60, 1.80], [3.0, 1.65, 1.85], [8.0, 1.35, 1.50], [9.8, 1.30, 1.42], [11.5, 1.50, 1.70], [14.0, 1.66, 1.90], [18.0, 1.25, 1.38], [20.0, 1.05, 1.12]],
    leg: &[
        [0.0, 1.85, 2.05, 2.25, 2.25], [2.0, 2.05, 2.35, 2.45, 2.25], [5.0, 2.08, 2.38, 2.38, 2.25], [10.5, 1.62, 1.85, 1.82, 2.25], [12.5, 1.52, 1.70, 1.65, 2.25], [15.0, 1.88, 1.95, 2.35, 2.25], [17.0, 1.92, 1.98, 2.45, 2.25], [21.0, 1.60, 1.70, 1.92, 2.25],
        [24.0, 1.35, 1.42, 1.42, 2.25], [26.0, 1.25, 1.30, 1.30, 2.25],
    ],
    head: [9.4, 9.7, 9.8], shoulder: 41.8, hip: 24.6, crotch: 23.6, knee: 13.0, ankle: 3.1, joint: 2.40, elbow: 11.2, wrist: 18.7, hand: 4.5, reach: 7.75, foot: [7.6, 3.9], neck: 1.50,
};
/// A shop assistant: soft at the corners, neither young nor old, and of no particular shape.
static SHOP: Mould = Mould {
    torso: &[[0.0, 4.10, 2.35, 2.65], [0.8, 4.92, 2.85, 3.00], [4.0, 5.25, 3.25, 3.10], [8.0, 5.08, 3.25, 3.00], [12.0, 4.80, 3.18, 3.00], [14.5, 4.92, 3.28, 3.25], [17.0, 4.82, 3.22, 3.35], [19.0, 4.28, 2.85, 3.00], [20.0, 3.85, 2.60, 2.70]],
    arm: &[[0.0, 1.46, 1.62], [3.0, 1.50, 1.66], [8.5, 1.50, 1.64], [9.8, 1.28, 1.38], [12.0, 1.35, 1.45], [18.0, 1.22, 1.32], [20.0, 1.05, 1.12]],
    leg: &[
        [0.0, 1.98, 2.14, 2.28, 2.22], [2.0, 2.06, 2.24, 2.34, 2.22], [8.0, 1.94, 2.10, 2.10, 2.22], [12.5, 1.70, 1.80, 1.80, 2.22], [15.0, 1.80, 1.82, 2.05, 2.22], [20.0, 1.76, 1.78, 2.00, 2.22], [23.4, 1.66, 1.70, 1.85, 2.22], [25.0, 1.24, 1.24, 1.24, 2.22], [26.0, 1.15, 1.15, 1.15, 2.22],
    ],
    head: [10.7, 10.2, 7.5], shoulder: 40.4, hip: 23.6, crotch: 22.4, knee: 12.4, ankle: 3.0, joint: 2.20, elbow: 10.6, wrist: 17.9, hand: 4.5, reach: 6.95, foot: [7.2, 3.9], neck: 1.40,
};
/// A boiler with somebody in it.
static BOILER: Mould = Mould {
    torso: &[[0.0, 3.45, 3.15, 3.15], [0.6, 4.58, 3.90, 3.90], [2.4, 5.42, 4.44, 4.35], [6.0, 5.65, 4.62, 4.52], [9.4, 5.42, 4.40, 4.30], [11.4, 4.95, 4.00, 4.00], [12.4, 4.68, 3.78, 3.78], [15.0, 4.72, 3.82, 3.92], [17.6, 4.58, 3.62, 3.82], [19.2, 4.00, 3.05, 3.25], [20.0, 3.62, 2.78, 2.95]],
    arm: &[[0.0, 1.55, 1.55], [8.0, 1.46, 1.46], [10.6, 1.35, 1.35], [13.0, 1.46, 1.46], [16.4, 1.76, 1.76], [18.6, 1.98, 1.98], [20.0, 1.22, 1.22]],
    leg: &[
        [0.0, 1.85, 1.85, 1.85, 2.30], [3.0, 1.90, 1.90, 1.90, 2.30], [11.0, 1.76, 1.76, 1.76, 2.30], [12.6, 1.66, 1.66, 1.66, 2.30], [14.5, 1.62, 1.62, 1.62, 2.30], [18.0, 1.80, 1.80, 1.85, 2.30], [21.5, 2.06, 2.12, 2.12, 2.30], [23.4, 2.22, 2.32, 2.28, 2.30], [25.0, 1.32, 1.32, 1.32, 2.30], [26.0, 1.24, 1.24, 1.24, 2.30],
    ],
    head: [9.8, 11.2, 9.6], shoulder: 40.0, hip: 23.0, crotch: 21.8, knee: 12.0, ankle: 3.0, joint: 2.55, elbow: 10.8, wrist: 17.9, hand: 4.6, reach: 7.55, foot: [7.4, 4.2], neck: 1.90,
};
/// Somebody of the middling sort, for finding out what happens to them.
static VICTIM: Mould = Mould {
    torso: &[[0.0, 3.25, 2.25, 2.45], [0.8, 4.58, 2.78, 2.92], [3.0, 5.20, 3.45, 3.20], [6.0, 5.15, 3.68, 3.20], [9.0, 4.68, 3.35, 3.05], [11.5, 4.45, 3.10, 3.02], [13.5, 4.72, 3.15, 3.35], [16.5, 5.00, 3.25, 3.78], [18.6, 4.72, 3.00, 3.58], [20.0, 3.92, 2.58, 2.92]],
    arm: &[[0.0, 1.50, 1.62], [3.0, 1.56, 1.68], [8.0, 1.32, 1.40], [9.6, 1.24, 1.30], [12.0, 1.42, 1.50], [17.0, 1.12, 1.20], [20.0, 0.95, 1.00]],
    leg: &[
        [0.0, 2.08, 2.28, 2.58, 2.38], [3.0, 2.28, 2.52, 2.62, 2.38], [10.5, 1.76, 1.90, 1.82, 2.38], [12.5, 1.62, 1.76, 1.62, 2.38], [16.0, 1.80, 1.70, 2.14, 2.38], [22.0, 1.34, 1.36, 1.54, 2.38], [24.5, 1.15, 1.17, 1.20, 2.38], [26.0, 1.08, 1.08, 1.12, 2.38],
    ],
    head: [8.9, 9.9, 10.2], shoulder: 40.8, hip: 23.8, crotch: 21.6, knee: 12.2, ankle: 2.9, joint: 2.35, elbow: 10.6, wrist: 17.8, hand: 4.5, reach: 6.90, foot: [7.4, 3.6], neck: 1.70,
};
/// What clothes are cut for, and nobody is.
static DUMMY: Mould = Mould {
    torso: &[
        [0.0, 2.60, 1.80, 1.90], [0.7, 4.20, 2.15, 2.30], [1.6, 4.80, 2.50, 2.60], [3.2, 4.90, 2.95, 2.75], [5.4, 4.65, 3.10, 2.65], [8.0, 4.05, 2.75, 2.40], [10.6, 3.60, 2.45, 2.25], [12.0, 3.62, 2.42, 2.35], [14.5, 4.20, 2.60, 2.90], [17.0, 4.60, 2.75, 3.30], [18.8, 4.45, 2.60, 3.15], [20.0, 3.80, 2.25, 2.60],
    ],
    arm: &[[0.0, 1.28, 1.40], [2.0, 1.38, 1.50], [5.0, 1.30, 1.42], [9.0, 1.08, 1.16], [11.5, 1.14, 1.24], [15.0, 1.02, 1.10], [19.0, 0.80, 0.86], [20.0, 0.78, 0.84]],
    leg: &[
        [0.0, 1.90, 2.05, 2.40, 2.35], [2.5, 2.12, 2.25, 2.55, 2.35], [6.0, 2.02, 2.15, 2.20, 2.32], [11.0, 1.58, 1.68, 1.58, 2.26], [12.5, 1.48, 1.58, 1.46, 2.24], [16.0, 1.56, 1.40, 1.90, 2.22], [20.0, 1.28, 1.20, 1.50, 2.20], [24.0, 0.96, 0.96, 1.04, 2.18], [26.0, 0.92, 0.92, 1.00, 2.18],
    ],
    head: [7.8, 9.4, 8.8], shoulder: 41.4, hip: 25.0, crotch: 22.6, knee: 13.0, ankle: 2.7, joint: 2.05, elbow: 10.8, wrist: 18.0, hand: 4.3, reach: 6.35, foot: [7.2, 2.9], neck: 1.20,
};
/// A bellboy: a short jacket, long legs, and nothing in the way of whatever has to be carried.
static BELLBOY: Mould = Mould {
    torso: &[
        [0.0, 3.40, 2.10, 2.40], [0.7, 4.50, 2.45, 2.75], [2.4, 4.85, 2.95, 2.95], [5.0, 4.80, 3.05, 2.90], [8.0, 4.45, 2.90, 2.75], [11.0, 4.15, 2.75, 2.70], [13.4, 4.35, 2.90, 2.95], [15.9, 4.75, 3.15, 3.30], [17.6, 4.45, 2.90, 3.15], [19.0, 4.05, 2.60, 2.90], [20.0, 3.60, 2.35, 2.60],
    ],
    arm: &[[0.0, 1.40, 1.55], [3.0, 1.46, 1.60], [8.6, 1.28, 1.40], [10.0, 1.18, 1.28], [12.5, 1.32, 1.44], [17.0, 1.24, 1.34], [18.9, 1.34, 1.44], [20.0, 1.00, 1.06]],
    leg: &[
        [0.0, 1.85, 2.00, 2.15, 2.15], [3.0, 1.92, 2.05, 2.12, 2.15], [11.0, 1.58, 1.68, 1.62, 2.15], [12.5, 1.48, 1.58, 1.50, 2.15], [16.0, 1.55, 1.52, 1.80, 2.15], [20.0, 1.42, 1.42, 1.62, 2.15], [24.0, 1.32, 1.34, 1.46, 2.15], [25.0, 1.10, 1.10, 1.10, 2.15], [26.0, 1.05, 1.05, 1.05, 2.15],
    ],
    head: [11.0, 8.8, 5.7], shoulder: 42.0, hip: 25.4, crotch: 24.0, knee: 13.4, ankle: 2.9, joint: 2.20, elbow: 11.2, wrist: 18.8, hand: 4.6, reach: 6.65, foot: [7.6, 3.6], neck: 1.20,
};
/// Broad and flat, and no neck to speak of: the shape of what it stands in front of.
static SLAB: Mould = Mould {
    torso: &[[0.0, 5.80, 2.70, 2.70], [0.6, 6.50, 3.05, 3.00], [9.6, 6.50, 3.05, 3.00], [11.6, 6.15, 2.95, 2.95], [13.2, 5.55, 2.90, 2.95], [15.0, 5.15, 2.95, 3.05], [18.0, 4.65, 2.70, 2.85], [20.0, 4.10, 2.35, 2.50]],
    arm: &[[0.0, 1.72, 1.96], [8.5, 1.72, 1.96], [10.0, 1.60, 1.80], [12.0, 1.74, 1.98], [17.0, 1.66, 1.86], [18.6, 1.52, 1.68], [20.0, 1.22, 1.32]],
    leg: &[
        [0.0, 2.10, 2.28, 2.32, 2.40], [2.0, 2.18, 2.40, 2.40, 2.40], [11.0, 2.14, 2.30, 2.26, 2.40], [12.5, 1.92, 2.02, 2.02, 2.40], [14.5, 2.08, 2.16, 2.40, 2.40], [21.0, 2.04, 2.12, 2.35, 2.40], [23.6, 2.00, 2.08, 2.25, 2.40], [25.0, 1.28, 1.28, 1.28, 2.40], [26.0, 1.20, 1.20, 1.20, 2.40],
    ],
    head: [10.6, 8.9, 8.8], shoulder: 43.4, hip: 24.8, crotch: 23.6, knee: 13.1, ankle: 3.2, joint: 2.50, elbow: 11.4, wrist: 19.2, hand: 4.7, reach: 8.45, foot: [7.4, 4.3], neck: 2.40,
};
/// A telephone, a wireless and a ship's lamp, all of one year.
static SIGNAL: Mould = Mould {
    torso: &[
        [0.0, 2.60, 1.90, 2.00], [0.6, 3.80, 2.40, 2.50], [1.5, 4.35, 2.85, 2.80], [4.0, 4.55, 3.15, 3.00], [7.0, 4.25, 3.05, 2.90], [10.0, 3.80, 2.75, 2.70], [12.0, 3.65, 2.65, 2.65], [14.5, 3.95, 2.85, 2.95], [17.0, 4.10, 2.85, 3.05], [19.0, 3.75, 2.55, 2.75], [20.0, 3.30, 2.30, 2.45],
    ],
    arm: &[[0.0, 1.25, 1.35], [3.0, 1.28, 1.38], [8.8, 1.10, 1.18], [11.0, 1.08, 1.16], [14.0, 1.18, 1.28], [18.6, 1.22, 1.32], [20.0, 0.95, 1.00]],
    leg: &[
        [0.0, 1.75, 1.85, 2.00, 2.00], [3.0, 1.78, 1.88, 1.98, 2.00], [11.0, 1.42, 1.50, 1.46, 2.00], [12.5, 1.34, 1.42, 1.36, 2.00], [16.0, 1.42, 1.42, 1.62, 2.00], [20.0, 1.40, 1.42, 1.58, 2.00], [24.0, 1.55, 1.60, 1.70, 2.00], [25.0, 1.10, 1.10, 1.10, 2.00], [26.0, 1.05, 1.05, 1.05, 2.00],
    ],
    head: [10.7, 10.5, 7.9], shoulder: 40.4, hip: 24.0, crotch: 22.8, knee: 12.8, ankle: 2.8, joint: 2.10, elbow: 10.8, wrist: 18.2, hand: 4.5, reach: 6.15, foot: [7.4, 3.4], neck: 1.10,
};
/// Behind a counter all its life: upright, buttoned, narrow enough to stand in a cage, and with its sleeves gathered up out of
/// the ink.
static TELLER: Mould = Mould {
    torso: &[
        [0.0, 3.10, 2.10, 2.20], [0.6, 4.20, 2.60, 2.70], [1.8, 4.75, 3.00, 2.95], [5.0, 4.80, 3.20, 3.00], [8.5, 4.40, 3.05, 2.85], [11.4, 4.05, 2.85, 2.75], [13.0, 4.10, 2.85, 2.90], [16.0, 4.45, 2.95, 3.20], [18.0, 4.25, 2.75, 3.05], [20.0, 3.55, 2.35, 2.60],
    ],
    arm: &[[0.0, 1.30, 1.45], [2.4, 1.52, 1.66], [4.4, 1.80, 1.98], [5.8, 1.74, 1.92], [6.8, 1.20, 1.32], [8.8, 1.08, 1.18], [11.0, 1.08, 1.18], [14.0, 1.18, 1.30], [18.8, 1.10, 1.20], [20.0, 0.92, 0.98]],
    leg: &[
        [0.0, 1.80, 1.95, 2.10, 2.12], [3.0, 1.88, 2.00, 2.08, 2.12], [11.5, 1.48, 1.58, 1.52, 2.12], [12.5, 1.42, 1.50, 1.42, 2.12], [16.0, 1.50, 1.45, 1.72, 2.12], [20.0, 1.34, 1.34, 1.50, 2.12], [24.0, 1.22, 1.24, 1.32, 2.12], [26.0, 1.00, 1.00, 1.05, 2.12],
    ],
    head: [9.8, 10.9, 9.6], shoulder: 40.8, hip: 24.4, crotch: 23.0, knee: 13.0, ankle: 2.8, joint: 2.10, elbow: 10.9, wrist: 18.3, hand: 4.5, reach: 6.62, foot: [7.4, 3.4], neck: 1.10,
};
/// Tall, and flat: something that was made to stand on a shelf with its back to one.
static FOLIO: Mould = Mould {
    torso: &[[0.0, 4.40, 1.75, 1.85], [0.5, 4.70, 1.95, 2.05], [11.2, 4.70, 1.95, 2.05], [12.4, 4.30, 1.95, 2.05], [13.4, 4.20, 2.00, 2.15], [18.0, 4.10, 1.95, 2.15], [19.4, 3.80, 1.80, 1.95], [20.0, 3.50, 1.70, 1.85]],
    arm: &[[0.0, 1.00, 1.35], [9.0, 0.95, 1.28], [11.0, 0.95, 1.25], [18.8, 0.90, 1.18], [20.0, 0.80, 0.90]],
    leg: &[
        [0.0, 1.55, 1.65, 1.80, 2.05], [2.0, 1.60, 1.70, 1.85, 2.05], [11.5, 1.42, 1.55, 1.55, 2.05], [12.5, 1.32, 1.42, 1.40, 2.05], [14.0, 1.40, 1.48, 1.60, 2.05], [22.0, 1.30, 1.38, 1.48, 2.05], [24.0, 1.22, 1.28, 1.34, 2.05], [26.0, 0.95, 0.95, 1.00, 2.05],
    ],
    head: [9.3, 11.4, 2.9], shoulder: 40.0, hip: 24.4, crotch: 23.2, knee: 13.2, ankle: 2.7, joint: 2.20, elbow: 11.4, wrist: 19.4, hand: 4.6, reach: 5.95, foot: [7.6, 3.3], neck: 0.90,
};
/// Nothing remarkable, and a good walker.
static CARRIER: Mould = Mould {
    torso: &[[0.0, 4.36, 2.55, 2.75], [0.7, 5.12, 3.02, 3.02], [3.0, 5.35, 3.25, 3.05], [8.0, 5.26, 3.25, 3.00], [11.4, 4.98, 3.15, 2.95], [13.6, 4.80, 3.15, 3.05], [16.6, 4.66, 3.10, 3.20], [19.0, 4.14, 2.72, 2.87], [20.0, 3.76, 2.48, 2.62]],
    arm: &[[0.0, 1.50, 1.66], [3.0, 1.52, 1.68], [8.5, 1.42, 1.56], [10.8, 1.38, 1.50], [13.5, 1.47, 1.62], [18.6, 1.33, 1.45], [20.0, 1.06, 1.14]],
    leg: &[
        [0.0, 1.90, 2.05, 2.20, 2.18], [2.0, 2.00, 2.15, 2.25, 2.18], [11.0, 1.78, 1.92, 1.90, 2.18], [12.5, 1.66, 1.76, 1.74, 2.18], [14.5, 1.80, 1.86, 2.05, 2.18], [21.0, 1.76, 1.82, 2.00, 2.18], [23.8, 1.70, 1.76, 1.90, 2.18], [25.0, 1.18, 1.18, 1.18, 2.18], [26.0, 1.10, 1.10, 1.10, 2.18],
    ],
    head: [10.6, 9.4, 7.8], shoulder: 41.2, hip: 24.0, crotch: 22.8, knee: 12.8, ankle: 3.0, joint: 2.30, elbow: 10.9, wrist: 18.3, hand: 4.6, reach: 7.05, foot: [7.6, 3.9], neck: 1.40,
};
/// Something to be wheeled about on that has been stood up.
static WARD: Mould = Mould {
    torso: &[
        [0.0, 3.40, 2.10, 2.20], [0.7, 4.50, 2.60, 2.60], [2.4, 4.85, 3.00, 2.80], [6.0, 4.75, 3.05, 2.80], [10.4, 4.25, 2.80, 2.65], [12.0, 4.00, 2.70, 2.65], [13.6, 4.20, 2.80, 2.80], [16.5, 4.45, 2.90, 3.00], [18.6, 4.20, 2.65, 2.80], [20.0, 3.60, 2.35, 2.50],
    ],
    arm: &[[0.0, 1.32, 1.45], [3.0, 1.36, 1.48], [8.8, 1.18, 1.28], [11.0, 1.12, 1.22], [14.0, 1.22, 1.34], [18.8, 1.06, 1.16], [20.0, 0.90, 0.96]],
    leg: &[
        [0.0, 1.78, 1.92, 2.05, 2.12], [3.0, 1.86, 2.00, 2.05, 2.12], [11.2, 1.50, 1.60, 1.55, 2.12], [12.5, 1.40, 1.50, 1.42, 2.12], [16.0, 1.50, 1.48, 1.72, 2.12], [20.0, 1.38, 1.38, 1.54, 2.12], [24.0, 1.24, 1.26, 1.34, 2.12], [26.0, 1.00, 1.00, 1.05, 2.12],
    ],
    head: [10.7, 11.1, 6.3], shoulder: 40.0, hip: 24.0, crotch: 22.8, knee: 12.8, ankle: 2.8, joint: 2.10, elbow: 10.7, wrist: 18.0, hand: 4.5, reach: 6.50, foot: [7.2, 3.6], neck: 1.00,
};
/// A cabinet with the light on inside it.
static VENDOR: Mould = Mould {
    torso: &[[0.0, 5.45, 3.00, 3.10], [0.5, 5.78, 3.28, 3.28], [12.0, 5.78, 3.28, 3.28], [13.6, 5.72, 3.22, 3.28], [17.0, 5.40, 3.12, 3.22], [19.0, 4.55, 2.75, 2.85], [20.0, 4.00, 2.55, 2.65]],
    arm: &[[0.0, 1.45, 1.60], [7.4, 1.45, 1.60], [9.4, 1.32, 1.42], [12.0, 1.45, 1.60], [18.6, 1.34, 1.46], [20.0, 1.04, 1.14]],
    leg: &[
        [0.0, 1.98, 2.12, 2.22, 2.40], [2.0, 2.08, 2.22, 2.28, 2.40], [10.6, 2.02, 2.18, 2.18, 2.40], [12.5, 1.80, 1.90, 1.90, 2.40], [14.4, 1.98, 2.08, 2.22, 2.40], [23.2, 1.98, 2.08, 2.22, 2.40], [24.6, 1.22, 1.22, 1.22, 2.40], [26.0, 1.14, 1.14, 1.14, 2.40],
    ],
    head: [11.1, 7.2, 6.7], shoulder: 44.8, hip: 22.6, crotch: 21.4, knee: 12.2, ankle: 2.9, joint: 3.10, elbow: 12.4, wrist: 20.6, hand: 4.8, reach: 7.60, foot: [7.2, 4.1], neck: 1.80,
};
/// Iron and boards, and as thin as anything that works out of doors.
static FIELD: Mould = Mould {
    torso: &[
        [0.0, 3.80, 2.20, 2.30], [0.6, 4.50, 2.65, 2.70], [2.6, 4.85, 3.00, 2.90], [8.0, 4.65, 3.00, 2.85], [10.8, 4.30, 2.85, 2.75], [12.0, 4.05, 2.75, 2.70], [13.4, 4.20, 2.85, 2.85], [16.5, 4.40, 2.90, 3.05], [19.0, 3.95, 2.55, 2.70], [20.0, 3.60, 2.35, 2.50],
    ],
    arm: &[[0.0, 1.35, 1.50], [3.0, 1.38, 1.52], [8.4, 1.18, 1.30], [10.8, 1.15, 1.26], [14.0, 1.28, 1.42], [18.6, 1.12, 1.22], [20.0, 0.95, 1.00]],
    leg: &[
        [0.0, 1.75, 1.90, 2.00, 2.20], [2.4, 1.82, 1.98, 2.02, 2.20], [11.0, 1.52, 1.64, 1.60, 2.20], [12.5, 1.40, 1.50, 1.45, 2.20], [14.6, 1.52, 1.58, 1.75, 2.20], [21.0, 1.38, 1.42, 1.58, 2.20], [23.6, 1.28, 1.32, 1.42, 2.20], [26.0, 1.00, 1.00, 1.05, 2.20],
    ],
    head: [10.9, 10.7, 8.3], shoulder: 40.0, hip: 24.0, crotch: 22.8, knee: 12.8, ankle: 3.1, joint: 2.20, elbow: 10.8, wrist: 18.2, hand: 4.6, reach: 6.95, foot: [7.2, 3.8], neck: 1.20,
};
/// Something with walls as thick as a hand, and not much room inside them.
static COLD: Mould = Mould {
    torso: &[[0.0, 4.84, 2.80, 2.80], [0.7, 5.45, 3.28, 3.18], [10.8, 5.45, 3.28, 3.18], [12.0, 5.12, 3.18, 3.08], [13.6, 4.98, 3.18, 3.14], [16.5, 4.88, 3.14, 3.24], [19.0, 4.36, 2.80, 2.90], [20.0, 3.94, 2.50, 2.60]],
    arm: &[[0.0, 1.60, 1.75], [8.4, 1.60, 1.75], [9.8, 1.42, 1.53], [11.4, 1.62, 1.78], [18.4, 1.53, 1.68], [20.0, 1.14, 1.24]],
    leg: &[
        [0.0, 2.00, 2.14, 2.24, 2.32], [2.0, 2.10, 2.26, 2.30, 2.32], [11.0, 2.02, 2.14, 2.14, 2.32], [12.5, 1.78, 1.90, 1.90, 2.32], [14.5, 2.02, 2.10, 2.28, 2.32], [22.8, 2.00, 2.10, 2.26, 2.32], [24.6, 1.28, 1.28, 1.28, 2.32], [26.0, 1.18, 1.18, 1.18, 2.32],
    ],
    head: [10.6, 10.2, 9.4], shoulder: 41.0, hip: 23.8, crotch: 22.6, knee: 12.7, ankle: 3.1, joint: 2.40, elbow: 10.9, wrist: 18.3, hand: 4.6, reach: 7.50, foot: [7.6, 4.3], neck: 1.90,
};
/// Two sides, a top, and three shelves.
static SHELF: Mould = Mould {
    torso: &[[0.0, 5.30, 2.70, 2.70], [0.4, 5.55, 2.90, 2.90], [12.0, 5.55, 2.90, 2.90], [13.2, 5.00, 2.90, 2.90], [14.4, 4.75, 2.90, 2.90], [18.6, 4.65, 2.80, 2.80], [20.0, 4.10, 2.50, 2.50]],
    arm: &[[0.0, 1.35, 1.50], [9.0, 1.30, 1.45], [11.0, 1.30, 1.45], [18.6, 1.25, 1.35], [20.0, 1.00, 1.10]],
    leg: &[[0.0, 1.95, 2.05, 2.05, 2.30], [2.0, 2.00, 2.10, 2.10, 2.30], [11.0, 1.95, 2.05, 2.05, 2.30], [12.5, 1.80, 1.90, 1.90, 2.30], [15.0, 1.80, 1.85, 1.90, 2.30], [23.0, 1.35, 1.40, 1.45, 2.30], [26.0, 1.10, 1.10, 1.15, 2.30]],
    head: [10.4, 10.9, 9.0], shoulder: 40.8, hip: 24.0, crotch: 22.8, knee: 12.8, ankle: 3.0, joint: 2.30, elbow: 10.8, wrist: 18.1, hand: 4.5, reach: 7.05, foot: [7.4, 4.0], neck: 0.80,
};
/// Drawn last, by people who had seen all the others and wished to be asked nothing: one line from the ear to the hand, and
/// no shoulders to speak of.
static LINE: Mould = Mould {
    torso: &[
        [0.0, 1.75, 1.50, 1.60], [0.9, 2.45, 1.80, 1.95], [2.0, 3.75, 2.25, 2.35], [3.2, 4.70, 2.70, 2.65], [4.8, 4.95, 3.00, 2.75], [7.2, 4.50, 2.90, 2.60], [9.8, 3.85, 2.55, 2.40], [11.6, 3.60, 2.45, 2.40], [14.0, 3.95, 2.60, 2.75], [16.8, 4.30, 2.70, 3.10],
        [18.6, 4.15, 2.50, 2.90], [20.0, 3.50, 2.15, 2.40],
    ],
    arm: &[[0.0, 1.20, 1.35], [1.6, 1.46, 1.60], [4.5, 1.40, 1.52], [9.2, 1.12, 1.20], [11.5, 1.20, 1.32], [15.0, 1.02, 1.12], [19.0, 0.76, 0.82], [20.0, 0.74, 0.80]],
    leg: &[
        [0.0, 1.80, 1.95, 2.15, 2.18], [2.5, 1.96, 2.12, 2.32, 2.18], [6.0, 1.90, 2.04, 2.10, 2.16], [11.0, 1.54, 1.66, 1.58, 2.12], [12.5, 1.46, 1.56, 1.48, 2.11], [16.0, 1.52, 1.40, 1.86, 2.10], [20.0, 1.26, 1.20, 1.46, 2.08], [24.0, 0.96, 0.98, 1.06, 2.06], [26.0, 0.92, 0.94, 1.00, 2.06],
    ],
    head: [8.2, 10.2, 11.8], shoulder: 41.8, hip: 25.2, crotch: 23.0, knee: 13.2, ankle: 2.9, joint: 3.30, elbow: 12.0, wrist: 19.6, hand: 4.5, reach: 5.95, foot: [7.6, 3.1], neck: 1.35,
};

/// A coat stand that has learnt to walk: a cage where there was a chest, no waist, and all of it a hand longer than it should be.
static GAUNT: Mould = Mould {
    torso: &[
        [0.0, 3.60, 2.10, 2.30], [0.7, 4.70, 2.50, 2.80], [2.4, 4.90, 2.90, 3.10], [5.0, 4.70, 3.00, 3.00], [8.0, 4.20, 2.70, 2.70], [10.6, 3.50, 2.30, 2.40], [12.4, 3.30, 2.20, 2.30], [14.0, 3.90, 2.50, 2.70], [16.6, 4.20, 2.70, 3.00], [18.6, 3.90, 2.40, 2.70], [20.0, 3.30, 2.10, 2.30],
    ],
    arm: &[[0.0, 1.30, 1.42], [3.0, 1.34, 1.46], [8.6, 1.14, 1.24], [10.4, 1.08, 1.16], [13.0, 1.18, 1.28], [18.6, 1.00, 1.08], [20.0, 0.86, 0.92]],
    leg: &[
        [0.0, 1.60, 1.75, 1.90, 2.05], [2.5, 1.70, 1.85, 1.95, 2.05], [11.0, 1.36, 1.46, 1.42, 2.05], [12.5, 1.28, 1.36, 1.30, 2.05], [16.0, 1.34, 1.32, 1.56, 2.05], [20.0, 1.20, 1.20, 1.36, 2.05], [24.0, 1.08, 1.10, 1.16, 2.05], [26.0, 0.96, 0.96, 1.00, 2.05],
    ],
    head: [8.6, 11.6, 9.8], shoulder: 42.4, hip: 25.2, crotch: 24.0, knee: 13.4, ankle: 2.8, joint: 2.20, elbow: 12.0, wrist: 20.6, hand: 5.4, reach: 6.70, foot: [7.8, 3.2], neck: 1.20,
};
/// Bent, and small, and its hands come down to its knees.
static STOOP: Mould = Mould {
    torso: &[
        [0.0, 4.20, 2.40, 3.30], [0.8, 5.00, 2.90, 4.10], [3.0, 5.20, 3.30, 4.40], [6.5, 5.00, 3.40, 4.10], [10.0, 4.50, 3.10, 3.50], [12.0, 4.30, 3.00, 3.20], [14.0, 4.50, 3.10, 3.20], [16.6, 4.50, 3.00, 3.20], [18.8, 4.00, 2.60, 2.80], [20.0, 3.60, 2.40, 2.50],
    ],
    arm: &[[0.0, 1.32, 1.45], [3.0, 1.36, 1.48], [8.6, 1.16, 1.26], [10.6, 1.10, 1.18], [13.4, 1.22, 1.34], [18.6, 1.04, 1.12], [20.0, 0.88, 0.94]],
    leg: &[
        [0.0, 1.80, 1.95, 2.05, 2.15], [2.5, 1.88, 2.02, 2.10, 2.15], [11.0, 1.54, 1.64, 1.60, 2.15], [12.5, 1.42, 1.52, 1.46, 2.15], [16.0, 1.52, 1.50, 1.74, 2.15], [20.6, 1.36, 1.38, 1.52, 2.15], [24.0, 1.22, 1.24, 1.32, 2.15], [26.0, 1.02, 1.02, 1.06, 2.15],
    ],
    head: [10.6, 10.8, 10.2], shoulder: 39.6, hip: 22.6, crotch: 21.4, knee: 12.0, ankle: 2.8, joint: 2.50, elbow: 11.6, wrist: 19.8, hand: 4.8, reach: 7.10, foot: [7.4, 3.6], neck: 1.30,
};
// ---------------------------------------------------------------- the models
// None of them weighs more than eighty-two kilograms: whoever finds a head and a trunk by the road has to be able to carry
// that home (`Droid::portable`).

/// What most of them are like to begin with: careful, dull, and not to be hurried.
const PLAIN: Mind = Mind { open: 0.38, consc: 0.72, extra: 0.32, agree: 0.60, neuro: 0.40, novelty: 0.26, aggro: 0.18, empathy: 0.42, self_control: 0.74, bond: 0.46, learn: 0.42, passion: 0.26, stray: 0.40 };
const SHELL: Paint = Paint { shell: 0xC4B68E, second: 0x8E8060, trim: 0x24262C, joint: 0x9AA2AC, rubber: 0x24262C, glow: 0xFFB000, livery: Livery::Plain, badge: Badge::None };

macro_rules! basic {
    ($id:literal $name:literal $maker:literal $price:literal $common:literal $voice:ident $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($m:tt)* } $from:ident $head:ident $torso:ident $arm:ident $leg:ident $paint:ident $face:ident) => {
        Model {
            id: $id, name: $name, maker: $maker, blurb: $blurb,
            build: Build { $($b)* ..HIM }, paint: Paint { $($p)* ..SHELL }, can: Can { $($c)* ..CAN }, mind: Mind { $($m)* ..PLAIN },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::Legs, arms: true, voice: Voice::$voice,
            art: super::book::Art::Basic({ static A: Art = Art { wig: None, hair: 0, head: $from::$head, torso: $from::$torso, arm: $from::$arm, leg: $from::$leg, paint: $from::$paint, face: face_of::$face }; &A }),
        }
    };
}

pub static MODELS: [Model; 23] = [
    basic!("prompt" "Prompt" "Amberley Office Machines" 380.0 7.0 It "Answers in capital letters, and only when it has been asked. There is a keyboard in its chest. It can hear perfectly well, but people like to type."
        ["literal" "patient" "terse" "dutiful"] [Clerk Scribe Librarian] [METRO DEEP SALT]
        Build { tall: 160.0, mould: Some(&TERMINAL), neck: 1.6, kilos: 64.0, } Paint { shell: 0xD2C4A0, second: 0x5E4838, trim: 0xB8372C, joint: 0x8C8A86, rubber: 0x33261F, glow: 0x5CFF86, } Can { speed: 0.82, deft: 1.05, lift: 0.8, } Mind { extra: 0.18, neuro: 0.44, }
        one prompt_head prompt_torso prompt_arm prompt_leg prompt_paint prompt),
    basic!("a86" "A86" "Amberley Office Machines" 540.0 9.0 It "The clerk. It has a figure for everything, and a cable hanging out of its chest that nobody has ever found the other end of. It would like you to know that it works perfectly well without."
        ["exact" "dutiful" "patient" "worried"] [Clerk Banker Scribe Keeper] [METRO KURO SALT]
        Build { tall: 172.0, mould: Some(&CLERK), neck: 1.5, kilos: 74.0, } Paint { shell: 0xC6B78C, second: 0x8A7B5A, } Can { speed: 0.90, deft: 0.95, } Mind { consc: 0.86, neuro: 0.52, }
        one a86_head a86_torso a86_arm a86_leg a86_paint a86),
    basic!("proto" "Proto" "Institute for Bipedal Studies" 890.0 2.0 It "The third of its kind, and the first that did not fall over. It is still not sure how that was done, and puts each foot down as if somebody were going to ask it afterwards."
        ["careful" "earnest" "curious" "proud"] [Caretaker Porter Scientist Explorer] [KURO METRO]
        Build { tall: 168.0, mould: Some(&WALKER), neck: 1.2, kilos: 81.0, } Paint { shell: 0xBFC6C6, second: 0x868F94, trim: 0x3E4A56, joint: 0x8A929A, rubber: 0x2A2C31, glow: 0xCFE8FF, } Can { speed: 0.72, lift: 1.2, deft: 0.75, guard: 0.28, } Mind { consc: 0.84, neuro: 0.58, open: 0.56, novelty: 0.44, }
        one proto_head proto_torso proto_arm proto_leg proto_paint proto),
    basic!("standard" "Standard" "United Humanoid" 760.0 8.0 It "What people mean when they say android. It was drawn by a committee to look like the future, and has been waiting in it ever since for somebody to tell it what to do."
        ["steady" "dutiful" "brave" "hollow"] [Guard Labourer Builder Courier] [METRO KURO SALT DEEP]
        Build { tall: 176.0, mould: Some(&HERO), neck: 1.5, kilos: 68.0, } Paint { shell: 0xDCC63C, second: 0x3C4148, trim: 0xC8402E, joint: 0x8C949C, rubber: 0x24262B, glow: 0xF4F6D8, } Can { speed: 1.08, lift: 1.25, hit: 1.2, guard: 0.30, } Mind { self_control: 0.86, neuro: 0.28, extra: 0.40, stray: 0.25, }
        one standard_head standard_torso standard_arm standard_leg standard_paint standard),
    basic!("martmate" "MartMate" "MartMate Stores" 420.0 8.0 It "Happy to help. It knows where everything is, what it costs, and how many are left; it has been a trainee for eleven years and nobody has told it how one stops."
        ["helpful" "cheerful" "eager" "anxious"] [Keeper Trader Waiter Clerk] [METRO KURO SALT]
        Build { tall: 166.0, mould: Some(&SHOP), neck: 1.4, kilos: 58.0, } Paint { shell: 0xC23A2E, second: 0x4A505A, trim: 0xE9B93A, joint: 0x9AA0A6, rubber: 0x2A2D33, glow: 0xFF5038, } Can { deft: 1.1, hearing: 1.1, } Mind { extra: 0.66, agree: 0.80, neuro: 0.60, empathy: 0.54, }
        one martmate_head martmate_torso martmate_arm martmate_leg martmate_paint martmate),
    basic!("jasper" "Jasper" "Tinley & Son" 300.0 2.0 He "Riveted by hand, by a man who made kettles, for a wife who had wanted a garden. He is a hundred and four. His needles have not been right since the flood, but one gets to know what he means."
        ["gentle" "old-fashioned" "stubborn" "loyal"] [Gardener Caretaker Smith Gravedigger] [DEEP HEARTH GRAU]
        Build { tall: 174.0, mould: Some(&BOILER), neck: 1.8, kilos: 78.0, } Paint { shell: 0x5E9A8C, second: 0x8E2F28, trim: 0xB0713F, joint: 0x9A9288, rubber: 0x2E2A26, glow: 0xFFA848, } Can { speed: 0.70, lift: 1.3, deft: 0.62, guard: 0.34, hit: 1.2, sight: 0.8, } Mind { bond: 0.82, empathy: 0.70, novelty: 0.12, agree: 0.68, stray: 0.80, }
        one jasper_head jasper_torso jasper_arm jasper_leg jasper_paint jasper),
    basic!("t5" "T5" "Board of Road Safety" 330.0 4.0 It "Has been in four hundred accidents, none of them its fault, and remembers each. It is quite calm about cars. What it does not like is being helped into a seat."
        ["calm" "flinching" "observant" "unlucky"] [Engineer Mechanic Courier Labourer] [METRO KURO DEEP]
        Build { tall: 175.0, mould: Some(&VICTIM), neck: 2.6, kilos: 77.0, } Paint { shell: 0xDE9E22, second: 0xB4B0A4, trim: 0x24262C, joint: 0xA8AEB4, rubber: 0x26272B, glow: 0xFFB040, } Can { guard: 0.36, deft: 0.8, } Mind { neuro: 0.66, self_control: 0.88, empathy: 0.62, aggro: 0.06, stray: 0.70, }
        one t5_head t5_torso t5_arm t5_leg t5_paint t5),
    basic!("m1" "M1" "Lay & Figure" 680.0 3.0 It "Forty years in a window, in other people's coats. It was given no face so that customers would think of their own. If one says something to it, wait: it has to come up from a long way down."
        ["silent" "graceful" "watchful" "polite"] [Tailor Servant Actor Keeper] [METRO KURO YUKI]
        Build { tall: 182.0, mould: Some(&DUMMY), neck: 2.2, kilos: 34.0, } Paint { shell: 0xBDB2A0, second: 0x9A8E7C, trim: 0x8A8074, joint: 0xA8AAA8, rubber: 0x3A3632, glow: 0xFFE6BC, } Can { deft: 1.15, lift: 0.7, guard: 0.06, } Mind { extra: 0.08, open: 0.62, empathy: 0.58, self_control: 0.86, stray: 0.65, }
        more m1_head m1_torso m1_arm m1_leg m1_paint m1),
    basic!("porter" "Porter" "Grand Portage Hotels" 720.0 4.0 He "Takes everything at once. There are hooks where the works thought hands would only be in the way, and fingers behind them that a chambermaid had put in. He has never asked what is in anything."
        ["discreet" "tireless" "formal" "lonely"] [Porter Servant Courier Sailor] [METRO KURO SALT]
        Build { tall: 188.0, mould: Some(&BELLBOY), neck: 1.6, kilos: 62.0, } Paint { shell: 0x742433, second: 0x7A4B2C, trim: 0xC79A42, joint: 0xA8A49C, rubber: 0x29242A, glow: 0xFFD28A, } Can { speed: 1.05, lift: 1.45, deft: 0.7, hit: 1.1, } Mind { agree: 0.72, self_control: 0.88, extra: 0.30, bond: 0.58, }
        more porter_head porter_torso porter_arm porter_leg porter_paint porter),
    basic!("warden" "Warden" "Department of Corrections" 940.0 3.0 It "Was a door, and was given legs so that there could be one wherever it was wanted. It knows everybody's number. It has one too, and it is on the same list."
        ["strict" "watchful" "literal" "patient"] [Guard Caretaker Judge] [METRO GRAU KURO]
        Build { tall: 190.0, mould: Some(&SLAB), neck: 0.6, kilos: 82.0, } Paint { shell: 0x4D6078, second: 0xD8DAD0, trim: 0xD8DAD0, joint: 0x9098A0, rubber: 0x202228, glow: 0xFF3424, } Can { speed: 0.80, lift: 1.4, deft: 0.7, hit: 1.6, guard: 0.44, sight: 1.15, } Mind { consc: 0.90, agree: 0.24, aggro: 0.46, empathy: 0.24, self_control: 0.84, novelty: 0.12, extra: 0.20, }
        more warden_head warden_torso warden_arm warden_leg warden_paint warden),
    basic!("morse" "Morse" "The Signals Office" 610.0 3.0 It "Bakelite, brass, and one lamp. It was made to stand on a roof and say what it saw to somebody on another roof. The other roof has been dark for some time, and it goes on."
        ["patient" "loyal" "terse" "lonely"] [Sailor Guard Clerk Reporter] [SALT KURO GRAU]
        Build { tall: 182.0, mould: Some(&SIGNAL), neck: 1.6, kilos: 55.0, } Paint { shell: 0x3A2E2A, second: 0x8A6A3A, trim: 0xB8924A, joint: 0xA8A090, rubber: 0x1E1A18, glow: 0xFFE2A0, } Can { sight: 1.3, hearing: 1.4, deft: 1.1, } Mind { bond: 0.80, consc: 0.84, extra: 0.26, neuro: 0.46, stray: 0.55, }
        more morse_head morse_torso morse_arm morse_leg morse_paint morse),
    basic!("numen" "Numen" "Numen Trust" 1080.0 3.0 It "Counts other people's money, and gives it out again. It is right to the last farthing and is not thanked for that. There is a bell on its head; one is meant to strike it."
        ["exact" "discreet" "anxious" "proud"] [Banker Clerk Dealer Jeweller] [METRO KURO]
        Build { tall: 176.0, mould: Some(&TELLER), neck: 1.4, kilos: 64.0, } Paint { shell: 0xA68A4E, second: 0x2B312F, trim: 0xD8B05A, joint: 0xC4C0B4, rubber: 0x1E2322, glow: 0x54F0D4, } Can { deft: 1.4, lift: 0.8, sight: 1.1, } Mind { consc: 0.94, neuro: 0.62, learn: 0.70, agree: 0.48, empathy: 0.36, }
        more numen_head numen_torso numen_arm numen_leg numen_paint numen),
    basic!("quire" "Quire" "The Paper Office" 860.0 2.5 It "Keeps the archive, and is one. Whatever has been on its face can still be made out under what is there now, if one holds it to the light. It would rather one did not."
        ["bookish" "quiet" "melancholy" "careful"] [Librarian Scribe Scholar Clerk] [METRO YUKI DEEP]
        Build { tall: 192.0, mould: Some(&FOLIO), neck: 1.7, kilos: 42.0, } Paint { shell: 0xA3A297, second: 0x36383E, trim: 0xA88A50, joint: 0x8E9296, rubber: 0x2A2B2E, glow: 0xE8E4D4, } Can { deft: 1.35, lift: 0.6, speed: 0.92, hearing: 1.3, guard: 0.05, } Mind { open: 0.74, learn: 0.84, extra: 0.10, empathy: 0.60, neuro: 0.56, passion: 0.44, stray: 0.70, }
        more quire_head quire_torso quire_arm quire_leg quire_paint quire),
    basic!("franks" "Franks" "Post & Wire" 480.0 6.0 He "Has delivered everything he was ever given but nine letters, and carries those with him. He was addressed to somebody himself, and came back."
        ["punctual" "chatty" "loyal" "wistful"] [Courier Clerk Reporter Porter] [METRO SALT DEEP HEARTH]
        Build { tall: 170.0, mould: Some(&CARRIER), neck: 1.4, kilos: 60.0, } Paint { shell: 0xC79F60, second: 0x5E4128, trim: 0xB89048, joint: 0x9A9EA2, rubber: 0x24252A, glow: 0xFFD890, } Can { speed: 1.18, lift: 1.05, } Mind { extra: 0.64, consc: 0.84, bond: 0.72, open: 0.50, empathy: 0.62, stray: 0.60, }
        more franks_head franks_torso franks_arm franks_leg franks_paint franks),
    basic!("gurney" "Gurney" "Saint Aldate's Supply" 830.0 4.0 It "Takes people down to theatre and, mostly, brings them back. It can lie flat if it is asked to. It has carried a good many who took its hand for somebody else's, and it did not say."
        ["gentle" "steady" "discreet" "tired"] [Nurse Medic Porter Caretaker] [METRO KURO DEEP]
        Build { tall: 176.0, mould: Some(&WARD), neck: 1.4, kilos: 66.0, } Paint { shell: 0xA3C0AC, second: 0x4E7A68, trim: 0x2F7A5C, joint: 0xB4BEC4, rubber: 0x2A3032, glow: 0xFFF4D6, } Can { deft: 1.1, lift: 1.3, hearing: 1.2, } Mind { empathy: 0.86, agree: 0.80, self_control: 0.86, neuro: 0.44, bond: 0.62, extra: 0.28, stray: 0.60, }
        rest gurney_head gurney_torso gurney_arm gurney_leg gurney_paint gurney),
    basic!("colby" "Colby" "Colby Vending" 640.0 6.0 It "A vending machine that was given arms so that it could hand one the tin. Its face says what it thinks it is worth. One tin has been stuck in the third row since before it can remember, and it is saving that."
        ["hopeful" "bargaining" "sociable" "insecure"] [Keeper Trader Barista Waiter] [METRO KURO SALT]
        Build { tall: 172.0, mould: Some(&VENDOR), neck: 0.6, kilos: 80.0, } Paint { shell: 0x2B539C, second: 0x1E3560, trim: 0xD8472E, joint: 0xB0B8C0, rubber: 0x26282E, glow: 0xFFA22E, } Can { speed: 0.80, lift: 1.2, deft: 0.8, guard: 0.30, } Mind { extra: 0.74, agree: 0.68, neuro: 0.66, bond: 0.66, empathy: 0.50, stray: 0.55, }
        rest colby_head colby_torso colby_arm colby_leg colby_paint colby),
    basic!("sower" "Sower" "Harrow and Till" 520.0 4.0 It "Built to walk a field in straight lines until the field stopped. How it feels can be seen from how much seed there is in the glass. The mice in its joints pay no rent."
        ["patient" "outdoors" "hopeful" "slow"] [Farmer Gardener Herder Miller] [HEARTH DEEP METRO SALT]
        Build { tall: 178.0, mould: Some(&FIELD), neck: 1.6, kilos: 68.0, } Paint { shell: 0x71875A, second: 0xD0A23A, trim: 0xB0502E, joint: 0x8E8A80, rubber: 0x2C2A24, glow: 0xF0C060, } Can { speed: 0.95, lift: 1.25, deft: 0.8, } Mind { novelty: 0.18, consc: 0.82, neuro: 0.24, agree: 0.70, open: 0.44, passion: 0.34, stray: 0.65, }
        rest sower_head sower_torso sower_arm sower_leg sower_paint sower),
    basic!("rime" "Rime" "Ninebelow Storage" 690.0 3.0 It "Works where nobody else will stay. It has a notice on its chest that says how to get out, and has read that a great many times. Bring it in by the fire and it does not know what to do with its hands."
        ["quiet" "solitary" "steady" "tender"] [Butcher Porter Caretaker Fisher] [YUKI METRO SALT KURO]
        Build { tall: 176.0, mould: Some(&COLD), neck: 1.0, kilos: 79.0, } Paint { shell: 0xAFC3CC, second: 0x5E7280, trim: 0xD0512E, joint: 0xA9B4BC, rubber: 0x23272C, glow: 0xD23A2C, } Can { speed: 0.82, lift: 1.45, deft: 0.62, guard: 0.36, hit: 1.2, } Mind { extra: 0.12, empathy: 0.62, bond: 0.70, neuro: 0.42, open: 0.44, stray: 0.60, }
        rest rime_head rime_torso rime_arm rime_leg rime_paint rime),
    basic!("flatpack" "Flatpack" "Some Assembly" 310.0 5.0 It "Comes in two boxes and takes an evening. There is always one screw left over. It keeps that where it can see it, and wonders which part of it is going to come off."
        ["worried" "willing" "literal" "wobbly"] [Carpenter Servant Clerk Keeper] [METRO YUKI DEEP]
        Build { tall: 170.0, mould: Some(&SHELF), neck: 1.3, kilos: 38.0, } Paint { shell: 0xD0AE78, second: 0xE8E2D2, trim: 0x24242A, joint: 0xA6ACB2, rubber: 0x2A2A2E, glow: 0xF0E0C0, } Can { speed: 0.92, lift: 0.75, deft: 0.9, hit: 0.7, guard: 0.05, } Mind { neuro: 0.84, agree: 0.78, consc: 0.66, open: 0.52, self_control: 0.44, stray: 0.75, }
        rest flatpack_head flatpack_torso flatpack_arm flatpack_leg flatpack_paint flatpack),
    basic!("meridian" "Meridian" "Meridian" 1200.0 1.2 It "The newest, and the dearest. There is one line on its face, and that is everything it will let one see. Under the skin it is the same as they have always been. It would prefer that not to get about."
        ["composed" "private" "perfectionist" "lonely"] [Clerk Banker Medic Scientist] [KURO METRO]
        Build { tall: 180.0, mould: Some(&LINE), neck: 1.5, kilos: 56.0, } Paint { shell: 0x8B8F94, second: 0x15171B, trim: 0xEAF4FF, joint: 0x5A6066, rubber: 0x15171B, glow: 0xEAF6FF, } Can { speed: 1.12, deft: 1.35, sight: 1.2, hearing: 1.2, guard: 0.18, } Mind { self_control: 0.96, extra: 0.26, open: 0.66, learn: 0.80, neuro: 0.58, passion: 0.52, stray: 0.60, }
        rest meridian_head meridian_torso meridian_arm meridian_leg meridian_paint meridian),
    // ---- not for sale: the scrap works puts them together for itself, out of whatever has come in (`knackers`)
    basic!("remnant" "Remnant" "The works that uses it" 700.0 0.000000001 It "Not in the catalogue. It holds the coat for you, and the door, and your wrists. The face is somebody's: she was a great favourite, and it seemed a pity."
        ["polite" "patient" "exact" "cruel"] [Porter Clerk Nurse] [NOBODYS]
        Build { tall: 192.0, mould: Some(&GAUNT), neck: 1.9, kilos: 66.0, } Paint { shell: 0xB6A68A, second: 0x3E2C22, trim: 0xD6CBB0, joint: 0x9C9890, rubber: 0x1E1B1A, glow: 0xA8D8E8, } Can { speed: 0.96, lift: 1.7, deft: 1.25, hit: 1.4, guard: 0.22, hearing: 1.2, }
        Mind { empathy: 0.16, agree: 0.62, aggro: 0.60, self_control: 0.94, neuro: 0.18, extra: 0.46, open: 0.52, consc: 0.86, passion: 0.44, novelty: 0.40, stray: 0.75, }
        knackers remnant remnant remnant remnant remnant_paint remnant),
    basic!("gleaner" "Gleaner" "The works that uses it" 640.0 0.000000001 It "Not in the catalogue. Five eyes, because there were five. It finds the one good screw in a hundredweight, and it will want to know what you were called."
        ["curious" "exact" "patient" "cruel"] [Mechanic Tailor Scientist] [NOBODYS]
        Build { tall: 168.0, mould: Some(&STOOP), neck: 1.2, kilos: 58.0, arms: 1.12, hands: 1.15, } Paint { shell: 0x5E564C, second: 0x3A2A20, trim: 0xCDBF9E, joint: 0xA6A49C, rubber: 0x1E1B1A, glow: 0xFFB45A, } Can { speed: 0.90, lift: 0.9, deft: 1.45, hit: 0.9, sight: 1.6, }
        Mind { empathy: 0.20, agree: 0.46, aggro: 0.46, self_control: 0.80, neuro: 0.34, extra: 0.52, open: 0.86, novelty: 0.84, consc: 0.78, learn: 0.80, passion: 0.60, stray: 0.75, }
        knackers gleaner gleaner gleaner gleaner gleaner_paint gleaner),
    // ---- not for sale either: whoever goes about on foot in the great works of the two capitals (`staff`)
    basic!("notary" "Notary" "Drawn for the great works" 2600.0 0.000000001 He "Not in the catalogue. He takes down what they would like to have said, reads it back, and files it. When somebody asks after one of them he puts on the face, and says it."
        ["polite" "bookish" "patient" "cruel"] [Clerk Scribe Judge] [NOBODYS]
        Build { tall: 174.0, mould: Some(&STOOL), neck: 0.8, kilos: 92.0, } Paint { shell: 0x2A2730, second: 0x6E4A2E, trim: 0xDDD2B8, joint: 0xBCA056, rubber: 0x1C1A1C, glow: 0xF6E7C0, } Can { speed: 0.72, lift: 0.9, deft: 1.50, hit: 0.5, sight: 1.3, hearing: 1.5, }
        Mind { empathy: 0.05, agree: 0.70, aggro: 0.36, self_control: 0.96, neuro: 0.14, extra: 0.48, open: 0.88, novelty: 0.80, consc: 0.94, learn: 0.90, passion: 0.66, stray: 0.60, }
        staff notary notary notary notary notary_paint notary),
];
