//! Labour robots: whatever is too heavy, too hot, too dirty or too sad for anybody else.
//!
//! They are not dressed as people and were never meant to be liked. Each was drawn round one job: what it lifts, what it
//! stands in, what is going to fall on it. Nobody asked what it would be like to be that shape in the evening. They
//! know very well what they are for, and most of them are good at it, and the paint wears off first where hands go.
//!
//! This is the list, and the outlines (`Mould`) they are built over. What they are built of is in `yard`; they are
//! drawn in `gang`, `relief` and `nights`.

use super::book::*;
use super::kit::*;
use super::shell::Coat;
use super::visage::Mask;
use super::{gang, knackers, nights, relief, Seat};
use crate::body::face::FaceState;
use crate::civ::style::{DEEP, GRAU, KURO, METRO, SALT, YUKI};
use crate::color::Canvas;
use crate::life::person::Role;

/// What draws one: its parts, what is painted on them, and its face.
#[derive(Debug)]
pub struct Art {
    pub part: fn(&mut Kit),
    pub paint: fn(&mut Canvas, &Coat, Seat),
    pub face: fn(&Mask, &FaceState) -> Canvas,
}

// ---------------------------------------------------------------- outlines

/// Four men's work and one man's height, and a little over: a wedge of a chest on a black stalk.
pub static LIFTER: Mould = Mould {
    torso: &[
        [0.0, 6.30, 3.70, 3.60], [2.0, 6.90, 4.20, 3.90], [5.0, 6.80, 4.30, 3.90], [8.0, 6.10, 3.90, 3.70], [10.4, 5.50, 3.60, 3.50], [10.6, 2.80, 2.50, 2.50], [13.1, 2.80, 2.50, 2.50],
        [13.3, 5.20, 3.20, 3.20], [16.8, 4.50, 2.90, 3.00], [18.0, 3.40, 2.40, 2.60], [20.0, 3.00, 2.20, 2.40],
    ],
    arm: &[[0.0, 2.00, 2.20], [3.0, 2.00, 2.15], [8.4, 1.95, 2.10], [9.5, 1.60, 1.70], [11.0, 2.00, 2.10], [14.0, 2.05, 2.15], [18.8, 1.75, 1.85], [20.0, 1.30, 1.40]],
    leg: &[
        [0.0, 2.10, 2.30, 2.30, 2.75], [2.0, 2.20, 2.45, 2.45, 2.75], [6.0, 2.25, 2.55, 2.45, 2.75], [11.2, 2.10, 2.35, 2.25, 2.75], [12.5, 1.80, 1.80, 1.80, 2.75],
        [15.0, 2.10, 2.15, 2.25, 2.75], [18.0, 2.25, 2.25, 2.50, 2.75], [23.2, 2.00, 2.00, 2.10, 2.75], [24.5, 1.20, 1.20, 1.20, 2.75], [26.0, 1.20, 1.20, 1.20, 2.75],
    ],
    head: [9.8, 10.8, 10.4], shoulder: 41.4, hip: 22.6, crotch: 21.0, knee: 12.0, ankle: 2.7, joint: 1.80, elbow: 10.9, wrist: 19.0, hand: 4.9, reach: 9.15, foot: [7.4, 4.7], neck: 1.90,
};
/// The body in the photograph: measured off it, drum by drum.
pub static SOLDIER: Mould = Mould {
    torso: &[
        [0.0, 6.10, 3.90, 3.90], [3.0, 6.35, 4.15, 4.05], [7.5, 6.25, 4.05, 4.00], [10.3, 5.90, 3.85, 3.85], [10.5, 2.90, 2.50, 2.50], [13.0, 2.90, 2.50, 2.50],
        [13.2, 5.15, 3.30, 3.30], [17.0, 4.10, 2.70, 2.90], [18.0, 3.40, 2.40, 2.60], [20.0, 3.00, 2.20, 2.40],
    ],
    arm: &[[0.0, 1.70, 1.90], [3.0, 1.70, 1.85], [8.4, 1.68, 1.82], [9.5, 1.40, 1.50], [11.0, 1.75, 1.85], [14.0, 1.80, 1.90], [18.8, 1.55, 1.62], [20.0, 1.20, 1.30]],
    leg: &[
        [0.0, 2.00, 2.20, 2.20, 2.55], [2.0, 2.10, 2.30, 2.30, 2.55], [6.0, 2.15, 2.40, 2.35, 2.55], [11.2, 2.00, 2.20, 2.15, 2.55], [12.5, 1.70, 1.70, 1.70, 2.55],
        [15.0, 2.00, 2.05, 2.10, 2.55], [19.0, 2.20, 2.15, 2.35, 2.55], [23.2, 1.95, 1.90, 2.00, 2.55], [24.5, 1.20, 1.20, 1.20, 2.55], [26.0, 1.20, 1.20, 1.20, 2.55],
    ],
    head: [9.6, 10.6, 10.8], shoulder: 40.9, hip: 22.4, crotch: 20.8, knee: 12.1, ankle: 2.6, joint: 1.70, elbow: 10.4, wrist: 18.3, hand: 4.7, reach: 8.70, foot: [7.2, 4.4], neck: 1.90,
};

/// Three metres of it, two thirds of that shoulders: a small cab sunk between them, and hands that hang to its knees.
pub static GIANT: Mould = Mould {
    torso: &[
        [0.0, 7.40, 4.50, 4.70], [1.6, 8.70, 5.10, 5.30], [4.6, 8.80, 5.30, 5.40], [7.4, 7.50, 4.70, 5.00], [9.6, 6.30, 4.20, 4.50], [9.8, 3.40, 3.00, 3.00], [12.4, 3.40, 3.00, 3.00],
        [12.6, 6.10, 3.90, 3.90], [16.5, 5.00, 3.40, 3.60], [18.0, 3.60, 2.60, 2.80], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 2.40, 2.60], [3.0, 2.40, 2.60], [8.2, 2.35, 2.50], [9.5, 1.90, 2.00], [11.2, 2.80, 3.00], [14.0, 3.00, 3.25], [18.9, 2.55, 2.75], [20.0, 1.80, 1.90]],
    leg: &[
        [0.0, 2.60, 2.80, 2.80, 3.60], [2.0, 2.70, 3.00, 3.00, 3.60], [6.0, 2.75, 3.10, 3.00, 3.60], [11.0, 2.55, 2.80, 2.70, 3.60], [12.5, 2.20, 2.20, 2.20, 3.60],
        [15.0, 2.70, 2.70, 2.90, 3.60], [19.0, 3.00, 2.90, 3.20, 3.60], [23.2, 2.85, 2.75, 2.95, 3.60], [24.5, 1.50, 1.50, 1.50, 3.60], [26.0, 1.50, 1.50, 1.50, 3.60],
    ],
    head: [6.9, 6.7, 7.3], shoulder: 44.0, hip: 21.0, crotch: 19.5, knee: 10.9, ankle: 2.9, joint: 2.80, elbow: 14.4, wrist: 25.2, hand: 7.6, reach: 12.30, foot: [9.6, 6.0], neck: 2.00,
};
/// As wide as a door and not much higher: a drum in three steps, on cones.
pub static STUMP: Mould = Mould {
    torso: &[
        [0.0, 7.90, 5.40, 5.40], [1.2, 8.30, 5.70, 5.70], [5.3, 8.40, 5.80, 5.80], [5.6, 8.95, 6.20, 6.20], [10.7, 9.10, 6.35, 6.35], [10.9, 7.60, 5.20, 5.20], [11.6, 7.60, 5.20, 5.20],
        [11.8, 9.60, 6.80, 6.80], [17.2, 9.85, 7.00, 7.00], [17.6, 5.00, 3.60, 3.60], [20.0, 3.60, 2.60, 2.60],
    ],
    arm: &[[0.0, 2.00, 2.20], [3.0, 2.00, 2.20], [8.4, 1.95, 2.15], [9.5, 1.60, 1.70], [11.0, 2.15, 2.35], [14.0, 2.25, 2.45], [18.9, 1.95, 2.10], [20.0, 1.50, 1.60]],
    leg: &[
        [0.0, 2.80, 2.90, 2.90, 4.55], [2.0, 2.90, 3.10, 3.10, 4.55], [8.0, 2.85, 3.05, 3.05, 4.55], [11.2, 2.60, 2.80, 2.80, 4.55], [12.5, 2.00, 2.00, 2.00, 4.55],
        [14.6, 1.75, 1.75, 1.75, 4.55], [24.4, 3.10, 3.10, 3.10, 4.55], [25.0, 2.40, 2.40, 2.40, 4.55], [26.0, 2.20, 2.20, 2.20, 4.55],
    ],
    head: [17.4, 9.6, 5.4], shoulder: 39.0, hip: 15.2, crotch: 13.5, knee: 8.3, ankle: 2.6, joint: 2.60, elbow: 12.2, wrist: 20.6, hand: 5.0, reach: 12.00, foot: [8.6, 7.6], neck: 2.20,
};
/// Bent under a roof that is always too low: all of it is behind its head and above it, and its hands are where its knees are.
pub static HUNCH: Mould = Mould {
    torso: &[
        [0.0, 6.60, 2.80, 6.60], [2.0, 7.70, 3.60, 7.60], [5.0, 8.10, 4.20, 7.80], [8.0, 7.40, 3.90, 6.60], [10.2, 6.20, 3.50, 5.00], [10.4, 3.00, 2.60, 2.80], [12.6, 3.00, 2.60, 2.80],
        [12.8, 5.80, 3.60, 4.00], [16.8, 5.00, 3.20, 3.70], [18.0, 3.60, 2.60, 3.00], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 2.10, 2.30], [3.0, 2.10, 2.30], [8.3, 2.05, 2.20], [9.5, 1.70, 1.80], [11.2, 2.45, 2.65], [14.0, 2.60, 2.80], [18.9, 2.35, 2.50], [20.0, 1.70, 1.80]],
    leg: &[
        [0.0, 2.70, 2.90, 3.00, 3.60], [2.4, 2.80, 3.05, 3.15, 3.60], [6.0, 2.80, 3.00, 3.10, 3.60], [11.0, 2.55, 2.70, 2.70, 3.60], [12.5, 2.10, 2.10, 2.10, 3.60],
        [15.0, 2.50, 2.50, 2.60, 3.60], [19.0, 2.80, 2.70, 3.00, 3.60], [23.4, 2.95, 2.80, 3.00, 3.60], [24.5, 1.50, 1.50, 1.50, 3.60], [26.0, 1.50, 1.50, 1.50, 3.60],
    ],
    head: [9.2, 9.6, 9.2], shoulder: 42.4, hip: 20.2, crotch: 18.4, knee: 10.6, ankle: 2.7, joint: 3.00, elbow: 14.6, wrist: 25.4, hand: 6.4, reach: 10.30, foot: [8.6, 6.2], neck: 2.40,
};
/// A gatepost with arms: square, keeled, and sunk to the eyes in its own collar.
pub static WALL: Mould = Mould {
    torso: &[
        [0.0, 7.10, 4.10, 4.30], [1.6, 7.90, 4.60, 4.70], [5.0, 8.00, 4.80, 4.70], [8.0, 7.50, 4.50, 4.40], [10.2, 6.80, 4.10, 4.10], [10.4, 3.20, 2.70, 2.70], [12.8, 3.20, 2.70, 2.70],
        [13.0, 6.00, 3.80, 3.80], [17.0, 5.20, 3.30, 3.40], [18.0, 3.60, 2.60, 2.80], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 2.10, 2.30], [3.0, 2.10, 2.30], [8.3, 2.05, 2.25], [9.5, 1.70, 1.80], [11.0, 2.10, 2.30], [14.0, 2.20, 2.40], [18.9, 1.80, 1.95], [20.0, 1.40, 1.50]],
    leg: &[
        [0.0, 2.35, 2.50, 2.50, 3.05], [2.0, 2.45, 2.65, 2.65, 3.05], [6.0, 2.50, 2.75, 2.65, 3.05], [11.0, 2.35, 2.55, 2.45, 3.05], [12.5, 1.90, 1.90, 1.90, 3.05],
        [15.0, 2.35, 2.35, 2.45, 3.05], [19.0, 2.55, 2.45, 2.70, 3.05], [23.3, 2.40, 2.30, 2.45, 3.05], [24.5, 1.30, 1.30, 1.30, 3.05], [26.0, 1.30, 1.30, 1.30, 3.05],
    ],
    head: [8.8, 9.8, 9.6], shoulder: 42.4, hip: 22.0, crotch: 20.4, knee: 11.7, ankle: 2.8, joint: 2.10, elbow: 11.6, wrist: 20.0, hand: 5.0, reach: 10.60, foot: [7.8, 5.0], neck: 2.20,
};

/// All chest, and it leans on it.
pub static BULL: Mould = Mould {
    torso: &[
        [0.0, 7.10, 4.70, 4.90], [1.5, 8.50, 5.40, 5.40], [4.5, 8.70, 5.70, 5.50], [7.5, 7.60, 5.10, 5.00], [9.8, 6.10, 4.30, 4.40], [10.0, 3.20, 2.80, 2.80], [12.4, 3.20, 2.80, 2.80],
        [12.6, 5.90, 3.80, 3.90], [16.6, 4.90, 3.30, 3.50], [18.0, 3.60, 2.60, 2.80], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 2.30, 2.50], [3.0, 2.30, 2.50], [8.2, 2.25, 2.40], [9.5, 1.80, 1.90], [11.2, 2.45, 2.65], [14.0, 2.60, 2.85], [18.9, 2.20, 2.40], [20.0, 1.60, 1.70]],
    leg: &[
        [0.0, 2.60, 2.80, 2.80, 3.45], [2.0, 2.70, 2.95, 2.95, 3.45], [6.0, 2.75, 3.05, 2.95, 3.45], [10.9, 2.55, 2.80, 2.70, 3.45], [12.5, 2.10, 2.10, 2.10, 3.45],
        [15.0, 2.55, 2.55, 2.70, 3.45], [19.0, 2.80, 2.70, 2.95, 3.45], [23.3, 2.60, 2.50, 2.65, 3.45], [24.5, 1.40, 1.40, 1.40, 3.45], [26.0, 1.40, 1.40, 1.40, 3.45],
    ],
    head: [9.6, 9.0, 9.2], shoulder: 43.0, hip: 21.4, crotch: 20.0, knee: 11.3, ankle: 2.9, joint: 2.50, elbow: 12.8, wrist: 22.4, hand: 5.8, reach: 11.60, foot: [8.6, 5.8], neck: 2.10,
};
/// A bell: hung plate from the shoulders to the shins, wider every step of the way down.
pub static BELL: Mould = Mould {
    torso: &[
        [0.0, 5.60, 3.90, 3.90], [1.6, 7.10, 4.90, 4.90], [5.0, 7.50, 5.40, 5.30], [9.0, 7.70, 5.60, 5.50], [13.0, 8.30, 6.10, 6.10], [16.5, 9.10, 6.80, 6.80], [19.9, 9.70, 7.30, 7.30], [20.0, 9.70, 7.30, 7.30],
    ],
    arm: &[[0.0, 1.90, 2.10], [3.0, 2.00, 2.20], [8.8, 2.05, 2.25], [9.5, 1.70, 1.80], [10.8, 1.95, 2.15], [14.0, 2.05, 2.25], [19.4, 2.00, 2.20], [20.0, 1.60, 1.70]],
    leg: &[
        [0.0, 2.60, 2.70, 2.70, 3.70], [3.0, 2.60, 2.80, 2.80, 3.70], [11.4, 2.40, 2.55, 2.55, 3.70], [12.5, 2.00, 2.00, 2.00, 3.70],
        [14.2, 2.10, 2.20, 2.20, 3.70], [19.0, 2.25, 2.40, 2.40, 3.70], [24.7, 2.30, 2.60, 2.50, 3.70], [26.0, 1.60, 1.60, 1.60, 3.70],
    ],
    head: [9.8, 10.8, 9.8], shoulder: 41.4, hip: 19.6, crotch: 17.6, knee: 10.6, ankle: 2.6, joint: 2.30, elbow: 11.6, wrist: 20.4, hand: 5.2, reach: 10.00, foot: [7.8, 5.2], neck: 2.40,
};

/// Made to go up ladders: a wedge of a chest and a narrow waist, and most of its weight on its back.
pub static LADDER: Mould = Mould {
    torso: &[
        [0.0, 6.00, 3.60, 3.60], [2.0, 6.70, 4.10, 3.90], [5.0, 6.50, 4.20, 3.90], [8.0, 5.70, 3.80, 3.60], [10.3, 5.00, 3.40, 3.40], [10.5, 2.60, 2.30, 2.30], [13.0, 2.60, 2.30, 2.30],
        [13.2, 5.00, 3.20, 3.20], [17.0, 4.20, 2.80, 2.90], [18.0, 3.30, 2.40, 2.60], [20.0, 2.90, 2.20, 2.40],
    ],
    arm: &[[0.0, 1.80, 2.00], [3.0, 1.80, 2.00], [8.3, 1.75, 1.95], [9.5, 1.45, 1.55], [11.0, 1.80, 1.95], [14.0, 1.85, 2.00], [18.8, 1.55, 1.65], [20.0, 1.20, 1.30]],
    leg: &[
        [0.0, 2.00, 2.20, 2.20, 2.65], [2.0, 2.10, 2.30, 2.30, 2.65], [6.0, 2.10, 2.35, 2.30, 2.65], [11.0, 1.90, 2.10, 2.05, 2.65], [12.5, 1.65, 1.65, 1.65, 2.65],
        [15.0, 2.00, 2.05, 2.15, 2.65], [18.5, 2.10, 2.10, 2.30, 2.65], [23.2, 2.05, 2.00, 2.10, 2.65], [24.5, 1.20, 1.20, 1.20, 2.65], [26.0, 1.20, 1.20, 1.20, 2.65],
    ],
    head: [9.6, 10.4, 10.6], shoulder: 41.0, hip: 22.8, crotch: 21.2, knee: 12.2, ankle: 2.6, joint: 1.80, elbow: 10.7, wrist: 18.8, hand: 4.8, reach: 9.00, foot: [7.2, 4.5], neck: 1.90,
};
/// Long in the leg and short in the body, for ground that is all roots.
pub static RANGY: Mould = Mould {
    torso: &[
        [0.0, 5.80, 3.50, 3.50], [2.0, 6.60, 4.00, 3.80], [5.0, 6.40, 4.10, 3.80], [8.0, 5.40, 3.60, 3.50], [10.1, 4.60, 3.20, 3.20], [10.3, 2.40, 2.10, 2.10], [12.8, 2.40, 2.10, 2.10],
        [13.0, 4.60, 3.00, 3.00], [17.0, 3.90, 2.60, 2.70], [18.0, 3.00, 2.20, 2.40], [20.0, 2.70, 2.00, 2.20],
    ],
    arm: &[[0.0, 1.70, 1.90], [3.0, 1.70, 1.90], [8.4, 1.62, 1.80], [9.5, 1.35, 1.45], [11.0, 1.70, 1.85], [14.0, 1.78, 1.92], [18.9, 1.55, 1.65], [20.0, 1.20, 1.30]],
    leg: &[
        [0.0, 1.80, 2.00, 2.00, 2.50], [2.0, 1.90, 2.10, 2.10, 2.50], [6.0, 1.90, 2.15, 2.05, 2.50], [11.1, 1.65, 1.85, 1.80, 2.50], [12.5, 1.50, 1.50, 1.50, 2.50],
        [15.0, 1.75, 1.80, 1.90, 2.50], [18.5, 1.85, 1.85, 2.05, 2.50], [23.4, 1.65, 1.65, 1.75, 2.50], [24.5, 1.15, 1.15, 1.15, 2.50], [26.0, 1.15, 1.15, 1.15, 2.50],
    ],
    head: [8.8, 9.4, 9.4], shoulder: 42.6, hip: 25.6, crotch: 24.0, knee: 13.8, ankle: 2.7, joint: 1.80, elbow: 12.2, wrist: 22.0, hand: 5.0, reach: 8.80, foot: [7.6, 4.4], neck: 1.80,
};

/// A cupboard, with a clock on it.
pub static LARDER: Mould = Mould {
    torso: &[
        [0.0, 7.00, 4.10, 4.10], [5.0, 7.10, 4.20, 4.20], [10.8, 7.00, 4.10, 4.10], [11.0, 3.00, 2.60, 2.60], [12.6, 3.00, 2.60, 2.60],
        [12.8, 6.20, 3.80, 3.80], [16.8, 5.60, 3.50, 3.50], [18.0, 3.60, 2.60, 2.80], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 1.90, 2.05], [3.0, 1.90, 2.05], [8.4, 1.90, 2.05], [9.5, 1.60, 1.70], [11.0, 1.95, 2.10], [14.0, 1.95, 2.10], [18.9, 1.80, 1.95], [20.0, 1.40, 1.50]],
    leg: &[
        [0.0, 2.20, 2.30, 2.30, 3.05], [2.0, 2.30, 2.45, 2.45, 3.05], [11.0, 2.25, 2.35, 2.35, 3.05], [12.5, 1.80, 1.80, 1.80, 3.05],
        [14.9, 2.20, 2.20, 2.25, 3.05], [19.0, 2.25, 2.25, 2.40, 3.05], [23.6, 2.15, 2.15, 2.20, 3.05], [24.5, 1.30, 1.30, 1.30, 3.05], [26.0, 1.30, 1.30, 1.30, 3.05],
    ],
    head: [10.6, 10.8, 6.4], shoulder: 41.8, hip: 20.9, crotch: 19.2, knee: 11.2, ankle: 2.8, joint: 2.00, elbow: 11.4, wrist: 20.0, hand: 4.8, reach: 9.90, foot: [7.8, 4.8], neck: 1.90,
};
/// A pier of brick on two blocks, and one more brick on top.
pub static PIER: Mould = Mould {
    torso: &[
        [0.0, 7.10, 4.40, 4.40], [5.0, 7.20, 4.50, 4.50], [10.4, 7.00, 4.40, 4.40], [10.6, 3.20, 2.80, 2.80], [12.8, 3.20, 2.80, 2.80],
        [13.0, 6.00, 3.80, 3.80], [17.0, 5.20, 3.40, 3.50], [18.0, 3.60, 2.60, 2.80], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 2.05, 2.20], [3.0, 2.05, 2.20], [8.4, 2.05, 2.20], [9.5, 1.70, 1.80], [11.0, 2.20, 2.35], [14.0, 2.25, 2.40], [18.9, 2.10, 2.25], [20.0, 1.50, 1.60]],
    leg: &[
        [0.0, 2.55, 2.60, 2.60, 3.30], [2.0, 2.65, 2.75, 2.75, 3.30], [10.9, 2.60, 2.70, 2.70, 3.30], [12.5, 2.00, 2.00, 2.00, 3.30],
        [15.0, 2.55, 2.55, 2.65, 3.30], [19.0, 2.60, 2.60, 2.75, 3.30], [23.5, 2.65, 2.65, 2.75, 3.30], [24.5, 1.40, 1.40, 1.40, 3.30], [26.0, 1.40, 1.40, 1.40, 3.30],
    ],
    head: [13.4, 7.4, 7.4], shoulder: 43.4, hip: 21.4, crotch: 19.8, knee: 11.5, ankle: 2.8, joint: 2.10, elbow: 12.0, wrist: 21.0, hand: 5.0, reach: 10.20, foot: [7.8, 5.2], neck: 2.20,
};

/// Eight feet of post.
pub static STILT: Mould = Mould {
    torso: &[
        [0.0, 4.40, 3.10, 3.10], [5.0, 4.50, 3.20, 3.20], [10.1, 4.40, 3.10, 3.10], [10.3, 1.90, 1.80, 1.80], [12.8, 1.90, 1.80, 1.80],
        [13.0, 4.10, 2.80, 2.80], [17.2, 3.40, 2.40, 2.50], [18.0, 2.60, 2.00, 2.20], [20.0, 2.40, 1.80, 2.00],
    ],
    arm: &[[0.0, 1.25, 1.40], [3.0, 1.25, 1.40], [8.6, 1.20, 1.35], [9.5, 1.05, 1.15], [10.8, 1.30, 1.42], [14.0, 1.30, 1.42], [19.2, 1.15, 1.25], [20.0, 1.00, 1.10]],
    leg: &[
        [0.0, 1.45, 1.60, 1.60, 2.10], [2.0, 1.50, 1.65, 1.65, 2.10], [11.5, 1.40, 1.55, 1.50, 2.10], [12.5, 1.25, 1.25, 1.25, 2.10],
        [14.0, 1.45, 1.50, 1.60, 2.10], [18.0, 1.45, 1.50, 1.65, 2.10], [24.0, 1.30, 1.35, 1.40, 2.10], [24.6, 1.00, 1.00, 1.00, 2.10], [26.0, 1.00, 1.00, 1.00, 2.10],
    ],
    head: [9.4, 9.8, 9.0], shoulder: 42.4, hip: 27.4, crotch: 26.0, knee: 14.6, ankle: 2.5, joint: 1.60, elbow: 12.6, wrist: 23.2, hand: 4.6, reach: 6.90, foot: [7.4, 3.9], neck: 1.60,
};
/// Room for one.
pub static RIG: Mould = Mould {
    torso: &[
        [0.0, 6.60, 4.40, 4.80], [3.0, 7.00, 4.80, 5.00], [10.0, 6.80, 4.60, 4.80], [15.4, 6.20, 4.20, 4.20], [18.2, 5.00, 3.60, 3.60], [20.0, 3.60, 2.80, 2.80],
    ],
    arm: &[[0.0, 2.10, 2.10], [3.0, 2.10, 2.10], [8.8, 2.10, 2.00], [9.5, 1.80, 1.80], [10.8, 2.10, 2.00], [19.6, 1.90, 1.80], [20.0, 1.60, 1.60]],
    leg: &[
        [0.0, 2.50, 2.50, 2.50, 3.40], [2.0, 2.60, 2.60, 2.60, 3.40], [11.5, 2.40, 2.40, 2.40, 3.40], [12.5, 2.00, 2.00, 2.00, 3.40],
        [14.0, 2.40, 2.30, 2.40, 3.40], [19.0, 2.30, 2.20, 2.40, 3.40], [24.2, 2.10, 2.00, 2.10, 3.40], [24.6, 1.40, 1.40, 1.40, 3.40], [26.0, 1.40, 1.40, 1.40, 3.40],
    ],
    head: [8.6, 9.0, 8.6], shoulder: 43.0, hip: 23.6, crotch: 22.0, knee: 12.8, ankle: 3.0, joint: 2.00, elbow: 12.4, wrist: 21.8, hand: 6.2, reach: 9.80, foot: [8.4, 5.4], neck: 1.90,
};

/// Rings, all the way down.
pub static DIVER: Mould = Mould {
    torso: &[
        [0.0, 5.60, 4.60, 4.60], [1.6, 6.30, 5.00, 5.00], [4.0, 6.50, 5.10, 5.10], [6.8, 6.20, 4.90, 4.90], [8.0, 5.60, 4.50, 4.50], [13.0, 5.60, 4.50, 4.50], [15.5, 5.80, 4.70, 4.80], [17.4, 5.40, 4.40, 4.60], [18.5, 4.00, 3.20, 3.40], [20.0, 3.40, 2.80, 3.00],
    ],
    arm: &[[0.0, 2.20, 2.30], [3.0, 2.25, 2.35], [8.6, 2.10, 2.20], [9.5, 1.90, 2.00], [11.6, 2.10, 2.20], [14.0, 2.20, 2.30], [17.4, 1.95, 2.05], [20.0, 1.50, 1.60]],
    leg: &[
        [0.0, 2.50, 2.60, 2.60, 3.05], [2.0, 2.60, 2.70, 2.70, 3.05], [5.0, 2.60, 2.75, 2.70, 3.05], [8.4, 2.50, 2.60, 2.55, 3.05], [12.5, 2.20, 2.20, 2.20, 3.05],
        [15.4, 2.35, 2.35, 2.40, 3.05], [20.6, 2.25, 2.25, 2.35, 3.05], [24.0, 1.90, 1.90, 1.90, 3.05], [26.0, 1.80, 1.80, 1.80, 3.05],
    ],
    head: [12.4, 12.6, 12.4], shoulder: 40.2, hip: 21.6, crotch: 19.8, knee: 11.8, ankle: 3.4, joint: 1.90, elbow: 11.0, wrist: 19.4, hand: 5.0, reach: 9.30, foot: [8.2, 5.2], neck: 2.90,
};
/// The front end of an engine, stood up on its driving wheels.
pub static ENGINE: Mould = Mould {
    torso: &[
        [0.0, 6.40, 4.60, 5.00], [1.6, 7.10, 5.20, 5.60], [5.0, 7.30, 5.40, 5.80], [8.0, 7.00, 5.20, 5.50], [10.0, 6.40, 4.60, 5.00], [10.2, 3.00, 2.70, 2.70], [12.6, 3.00, 2.70, 2.70],
        [12.8, 5.80, 3.90, 3.90], [16.8, 5.00, 3.40, 3.50], [18.0, 3.60, 2.60, 2.80], [20.0, 3.20, 2.40, 2.60],
    ],
    arm: &[[0.0, 2.00, 2.20], [3.0, 2.00, 2.20], [8.3, 1.95, 2.15], [9.5, 1.65, 1.75], [11.0, 2.05, 2.20], [14.0, 2.10, 2.30], [18.9, 1.80, 1.95], [20.0, 1.40, 1.50]],
    leg: &[
        [0.0, 2.15, 2.30, 2.30, 2.90], [2.0, 2.25, 2.45, 2.45, 2.90], [6.0, 2.25, 2.50, 2.45, 2.90], [10.8, 2.10, 2.30, 2.25, 2.90], [12.5, 1.80, 1.80, 1.80, 2.90],
        [15.2, 2.15, 2.15, 2.25, 2.90], [19.0, 2.25, 2.20, 2.40, 2.90], [23.4, 2.10, 2.05, 2.15, 2.90], [24.5, 1.30, 1.30, 1.30, 2.90], [26.0, 1.30, 1.30, 1.30, 2.90],
    ],
    head: [9.0, 10.2, 7.8], shoulder: 42.0, hip: 22.2, crotch: 20.6, knee: 12.0, ankle: 2.8, joint: 2.20, elbow: 11.6, wrist: 20.4, hand: 5.0, reach: 9.90, foot: [8.0, 4.8], neck: 2.00,
};
/// What is left of a hill.
pub static TOR: Mould = Mould {
    torso: &[
        [0.0, 7.80, 4.80, 5.20], [2.0, 8.70, 5.30, 5.60], [6.0, 8.20, 5.10, 5.30], [9.8, 7.00, 4.60, 4.80], [10.0, 3.60, 3.20, 3.20], [12.4, 3.60, 3.20, 3.20],
        [12.6, 6.40, 4.20, 4.20], [16.8, 5.70, 3.80, 3.80], [18.0, 4.00, 2.80, 3.00], [20.0, 3.60, 2.60, 2.80],
    ],
    arm: &[[0.0, 2.40, 2.60], [3.0, 2.40, 2.60], [8.3, 2.40, 2.55], [9.5, 1.90, 2.00], [11.0, 2.65, 2.85], [14.0, 2.75, 2.95], [19.0, 2.55, 2.75], [20.0, 1.80, 1.90]],
    leg: &[
        [0.0, 2.75, 2.85, 2.85, 3.60], [2.0, 2.85, 3.00, 3.00, 3.60], [10.9, 2.75, 2.90, 2.80, 3.60], [12.5, 2.20, 2.20, 2.20, 3.60],
        [15.0, 2.80, 2.75, 2.90, 3.60], [19.0, 2.95, 2.90, 3.10, 3.60], [23.6, 2.90, 2.85, 3.00, 3.60], [24.5, 1.60, 1.60, 1.60, 3.60], [26.0, 1.60, 1.60, 1.60, 3.60],
    ],
    head: [9.0, 11.0, 9.4], shoulder: 41.4, hip: 20.6, crotch: 19.0, knee: 10.9, ankle: 3.0, joint: 2.60, elbow: 13.0, wrist: 22.8, hand: 6.2, reach: 11.90, foot: [8.8, 6.2], neck: 2.30,
};

/// Broad where people can see it, and lighter on its feet than one would think.
pub static CHAMP: Mould = Mould {
    torso: &[
        [0.0, 6.40, 3.80, 3.80], [2.0, 7.20, 4.40, 4.10], [5.0, 6.90, 4.50, 4.10], [8.0, 5.80, 4.00, 3.80], [10.2, 5.00, 3.50, 3.50], [10.4, 2.80, 2.40, 2.40], [12.8, 2.80, 2.40, 2.40],
        [13.0, 5.40, 3.50, 3.50], [17.0, 4.60, 3.00, 3.20], [18.0, 3.40, 2.40, 2.60], [20.0, 3.00, 2.20, 2.40],
    ],
    arm: &[[0.0, 2.00, 2.20], [3.0, 2.05, 2.25], [8.2, 1.95, 2.10], [9.5, 1.60, 1.70], [11.0, 2.05, 2.20], [14.0, 2.15, 2.30], [18.8, 1.80, 1.95], [20.0, 1.40, 1.50]],
    leg: &[
        [0.0, 2.30, 2.45, 2.45, 2.95], [2.0, 2.40, 2.60, 2.60, 2.95], [6.0, 2.45, 2.70, 2.55, 2.95], [10.9, 2.15, 2.35, 2.25, 2.95], [12.5, 1.80, 1.80, 1.80, 2.95],
        [15.0, 2.20, 2.20, 2.35, 2.95], [18.5, 2.35, 2.30, 2.60, 2.95], [23.3, 2.05, 2.00, 2.10, 2.95], [24.5, 1.30, 1.30, 1.30, 2.95], [26.0, 1.30, 1.30, 1.30, 2.95],
    ],
    head: [9.2, 10.4, 10.0], shoulder: 41.4, hip: 22.6, crotch: 21.0, knee: 12.0, ankle: 2.7, joint: 2.00, elbow: 11.4, wrist: 19.8, hand: 5.0, reach: 9.80, foot: [7.8, 4.9], neck: 2.00,
};
/// Tall, narrow, and buttoned to the chin.
pub static FLUE: Mould = Mould {
    torso: &[
        [0.0, 5.10, 3.50, 3.50], [1.6, 5.80, 3.90, 3.90], [5.0, 5.90, 4.00, 3.90], [9.6, 5.60, 3.80, 3.80], [10.4, 5.60, 3.80, 3.80], [14.0, 5.80, 3.90, 4.00], [17.6, 5.60, 3.80, 3.90], [18.2, 3.40, 2.40, 2.60], [20.0, 3.00, 2.20, 2.40],
    ],
    arm: &[[0.0, 1.70, 1.90], [3.0, 1.70, 1.90], [8.5, 1.62, 1.80], [9.5, 1.40, 1.50], [10.8, 1.70, 1.85], [14.0, 1.72, 1.88], [19.0, 1.60, 1.72], [20.0, 1.20, 1.30]],
    leg: &[
        [0.0, 2.00, 2.10, 2.10, 2.55], [2.0, 2.05, 2.20, 2.20, 2.55], [11.0, 1.90, 2.05, 2.00, 2.55], [12.5, 1.65, 1.65, 1.65, 2.55],
        [14.8, 1.95, 1.95, 2.05, 2.55], [18.5, 1.95, 1.95, 2.15, 2.55], [23.5, 1.80, 1.80, 1.90, 2.55], [24.5, 1.20, 1.20, 1.20, 2.55], [26.0, 1.20, 1.20, 1.20, 2.55],
    ],
    head: [8.4, 9.6, 9.0], shoulder: 42.4, hip: 22.8, crotch: 21.2, knee: 12.4, ankle: 2.6, joint: 1.80, elbow: 11.6, wrist: 20.6, hand: 5.0, reach: 8.20, foot: [7.4, 4.2], neck: 1.80,
};
/// Whatever came out when they were put together.
pub static PATCH: Mould = Mould {
    torso: &[
        [0.0, 6.40, 4.00, 4.00], [2.0, 7.10, 4.50, 4.30], [6.0, 7.00, 4.50, 4.30], [10.2, 6.10, 3.90, 3.90], [10.4, 2.90, 2.50, 2.50], [12.8, 2.90, 2.50, 2.50],
        [13.0, 5.60, 3.60, 3.60], [17.0, 4.80, 3.10, 3.30], [18.0, 3.50, 2.50, 2.70], [20.0, 3.10, 2.30, 2.50],
    ],
    arm: &[[0.0, 2.10, 2.30], [3.0, 2.10, 2.30], [8.2, 2.05, 2.20], [9.5, 1.70, 1.80], [11.2, 2.20, 2.40], [14.0, 2.30, 2.50], [18.9, 2.00, 2.15], [20.0, 1.50, 1.60]],
    leg: &[
        [0.0, 2.10, 2.30, 2.30, 2.90], [2.0, 2.20, 2.40, 2.40, 2.90], [6.0, 2.20, 2.45, 2.40, 2.90], [11.0, 2.05, 2.25, 2.20, 2.90], [12.5, 1.80, 1.80, 1.80, 2.90],
        [15.0, 2.10, 2.10, 2.20, 2.90], [19.0, 2.25, 2.20, 2.40, 2.90], [23.3, 2.00, 1.95, 2.05, 2.90], [24.5, 1.25, 1.25, 1.25, 2.90], [26.0, 1.25, 1.25, 1.25, 2.90],
    ],
    head: [9.8, 9.8, 10.0], shoulder: 41.8, hip: 22.2, crotch: 20.6, knee: 12.0, ankle: 2.7, joint: 2.10, elbow: 11.8, wrist: 20.6, hand: 5.4, reach: 10.00, foot: [7.6, 4.8], neck: 2.00,
};
/// Bent over what is before it, for so long that it does not come up any more: all of it is back.
pub static KNACK: Mould = Mould {
    torso: &[
        [0.0, 6.90, 3.90, 6.00], [1.5, 8.30, 4.80, 6.90], [4.5, 8.60, 5.60, 6.60], [7.5, 7.80, 5.50, 5.70], [9.9, 6.60, 4.80, 4.80], [10.1, 3.40, 3.00, 3.00], [12.6, 3.40, 3.00, 3.00],
        [12.8, 6.10, 4.00, 4.20], [16.6, 5.20, 3.50, 3.70], [18.0, 3.80, 2.70, 2.90], [20.0, 3.30, 2.50, 2.70],
    ],
    arm: &[[0.0, 2.25, 2.45], [3.0, 2.25, 2.45], [8.2, 2.15, 2.30], [9.5, 1.75, 1.85], [11.2, 2.35, 2.55], [14.0, 2.45, 2.65], [18.9, 2.05, 2.25], [20.0, 1.55, 1.65]],
    leg: &[
        [0.0, 2.45, 2.65, 2.65, 3.35], [2.0, 2.55, 2.80, 2.80, 3.35], [6.0, 2.60, 2.85, 2.80, 3.35], [10.9, 2.40, 2.60, 2.55, 3.35], [12.5, 2.00, 2.00, 2.00, 3.35],
        [15.0, 2.40, 2.40, 2.55, 3.35], [19.0, 2.55, 2.50, 2.70, 3.35], [23.3, 2.35, 2.25, 2.40, 3.35], [24.5, 1.40, 1.40, 1.40, 3.35], [26.0, 1.40, 1.40, 1.40, 3.35],
    ],
    head: [10.4, 10.6, 10.4], shoulder: 42.0, hip: 20.6, crotch: 19.2, knee: 10.9, ankle: 2.8, joint: 2.90, elbow: 13.0, wrist: 22.8, hand: 5.6, reach: 11.40, foot: [8.2, 5.4], neck: 2.20,
};

// ---------------------------------------------------------------- the list

/// What they are made of when nobody has said otherwise.
const WORK: Paint = Paint { shell: 0xD8A81C, second: 0x68707A, trim: 0x20222A, joint: 0xA8B0BC, rubber: 0x26282E, glow: 0xFFB040, livery: Livery::Plain, badge: Badge::None };
/// What they can do, set against somebody who gets tired.
const HEFT: Can = Can { speed: 0.86, lift: 4.0, deft: 0.60, hit: 3.0, guard: 0.55, sight: 1.0, hearing: 0.9 };
/// And what the works meant them to be like.
const TOIL: Mind = Mind { open: 0.42, consc: 0.80, extra: 0.38, agree: 0.60, neuro: 0.34, novelty: 0.32, aggro: 0.30, empathy: 0.55, self_control: 0.78, bond: 0.60, learn: 0.42, passion: 0.34, stray: 0.60 };

macro_rules! lab {
    ($id:literal $name:literal $maker:literal $price:literal $common:literal $voice:ident $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] $mould:ident Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($m:tt)* } $part:path, $paint:path, $face:path) => {
        Model {
            id: $id, name: $name, maker: $maker, blurb: $blurb,
            build: Build { mould: Some(&$mould), $($b)* ..HIM }, paint: Paint { $($p)* ..WORK }, can: Can { $($c)* ..HEFT }, mind: Mind { $($m)* ..TOIL },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::Legs, arms: true, voice: Voice::$voice,
            art: Art_::Labor({ static A: Art = Art { part: $part, paint: $paint, face: $face }; &A }),
        }
    };
}
use super::book::Art as Art_;


// ---------------------------------------------------------------- the list

/// What they are made of when nobody has said otherwise.
const WORK: Paint = Paint { shell: 0xD8A81C, second: 0x68707A, trim: 0x20222A, joint: 0xA8B0BC, rubber: 0x26282E, glow: 0xFFB040, livery: Livery::Plain, badge: Badge::None };
/// What they can do, set against somebody who gets tired.
const HEFT: Can = Can { speed: 0.86, lift: 4.0, deft: 0.60, hit: 3.0, guard: 0.55, sight: 1.0, hearing: 0.9 };
/// And what the works meant them to be like.
const TOIL: Mind = Mind { open: 0.42, consc: 0.80, extra: 0.38, agree: 0.60, neuro: 0.34, novelty: 0.32, aggro: 0.30, empathy: 0.55, self_control: 0.78, bond: 0.60, learn: 0.42, passion: 0.34, stray: 0.60 };

macro_rules! lab {
    ($id:literal $name:literal $maker:literal $price:literal $common:literal $voice:ident $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] $mould:ident Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($m:tt)* } $part:path, $paint:path, $face:path) => {
        Model {
            id: $id, name: $name, maker: $maker, blurb: $blurb,
            build: Build { mould: Some(&$mould), $($b)* ..HIM }, paint: Paint { $($p)* ..WORK }, can: Can { $($c)* ..HEFT }, mind: Mind { $($m)* ..TOIL },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::Legs, arms: true, voice: Voice::$voice,
            art: Art_::Labor({ static A: Art = Art { part: $part, paint: $paint, face: $face }; &A }),
        }
    };
}
use super::book::Art as Art_;

/// Whose streets those are seen in that the scrap works makes for itself: nobody's.
pub const NOBODYS: u8 = 250;

pub static MODELS: [Model; 21] = [
    lab!("yellowback" "Yellowback" "Hallam & Rudge" 1900.0 9.0 It "Lifts what four men lift, and does not go home at five. They were painted yellow so that nobody would walk into one, and they are the ones who are walked into."
        ["dutiful" "steady" "gentle" "plain-spoken"] [Labourer Builder Porter] []
        LIFTER Build { tall: 190.0, neck: 0.9, kilos: 260.0, } Paint { shell: 0xDAAE22, livery: Livery::Hazard, badge: Badge::Number, } Can { lift: 4.2, } Mind { empathy: 0.62, }
        gang::yellowback, gang::yellowback_paint, gang::yellowback_face),
    lab!("goliath" "Goliath" "Anstruther & Pike" 8800.0 2.5 It "Three metres to the roof of the cab, and twelve tonnes on the hook. It knows to the gram what it is holding, and nobody has asked it why it wants to."
        ["patient" "gentle" "plain-spoken" "steady"] [Labourer Builder Shipwright] [METRO KURO SALT]
        GIANT Build { tall: 306.0, neck: 0.6, kilos: 940.0, } Paint { shell: 0x4F918C, second: 0x3C464C, trim: 0xE6E2D6, glow: 0xFFE2A4, livery: Livery::Hazard, badge: Badge::Word("12T"), }
        Can { speed: 0.70, lift: 12.0, deft: 0.45, hit: 5.5, guard: 0.60, sight: 1.2, } Mind { neuro: 0.22, self_control: 0.88, extra: 0.28, empathy: 0.66, aggro: 0.18, }
        gang::goliath, gang::goliath_paint, gang::goliath_face),
    lab!("bollard" "Bollard" "Ministry of Ways" 1550.0 7.0 It "Stands in the road so that something does. It has been driven into eleven times, and remembers every number plate."
        ["stubborn" "patient" "honest" "cheerful"] [Labourer Builder Guard] [METRO KURO]
        STUMP Build { tall: 172.0, neck: 0.8, kilos: 310.0, } Paint { shell: 0xDC5E20, second: 0x4A4E54, trim: 0x1E1F24, joint: 0x9AA2AC, rubber: 0x232428, glow: 0xFFA41C, livery: Livery::Bands, badge: Badge::Number, }
        Can { speed: 0.72, lift: 3.4, guard: 0.72, sight: 0.9, } Mind { neuro: 0.24, consc: 0.86, agree: 0.66, extra: 0.58, novelty: 0.20, aggro: 0.22, }
        gang::bollard, gang::bollard_paint, gang::bollard_face),
    lab!("pitpony" "Pitpony" "Deepworks Colliery Stores" 1650.0 6.0 It "Goes down on Monday and comes up on Friday. Somebody painted the canary on it for luck; it has asked about that, and been told not to worry."
        ["patient" "loyal" "gentle" "early bird"] [Miner Labourer Porter] [DEEP METRO GRAU]
        HUNCH Build { tall: 162.0, neck: 0.4, kilos: 330.0, } Paint { shell: 0x35353A, second: 0x55504A, trim: 0xC8C6BC, joint: 0x8E9298, rubber: 0x202024, glow: 0xFFD48A, livery: Livery::Dipped, badge: Badge::Bird, }
        Can { speed: 0.80, lift: 5.0, deft: 0.40, hit: 3.6, guard: 0.62, sight: 0.8, hearing: 1.5, } Mind { neuro: 0.40, bond: 0.84, extra: 0.34, open: 0.30, empathy: 0.72, }
        gang::pitpony, gang::pitpony_paint, gang::pitpony_face),
    lab!("bulwark" "Bulwark" "Marrow Ordnance" 4600.0 4.5 It "For doors, and for whoever is on the other side of them. The paint does not come off, and after the third time they stopped trying."
        ["disciplined" "reserved" "steady" "lonely"] [Guard Captain Soldier] [METRO KURO]
        WALL Build { tall: 214.0, neck: 0.3, kilos: 380.0, } Paint { shell: 0x2A3A56, second: 0x1E2738, trim: 0xD4D8DA, joint: 0x8A94A4, rubber: 0x1E2026, glow: 0xBFE4FF, livery: Livery::Plain, badge: Badge::Number, }
        Can { speed: 0.88, lift: 3.6, deft: 0.50, hit: 3.8, guard: 0.92, sight: 0.8, hearing: 1.1, } Mind { self_control: 0.92, aggro: 0.40, agree: 0.46, extra: 0.18, neuro: 0.42, empathy: 0.58, }
        gang::bulwark, gang::bulwark_paint, gang::bulwark_face),
    lab!("halberd" "Halberd" "Marrow Ordnance" 5200.0 4.0 It "Model nine of the military pattern, sold off when the war was. It still sleeps standing up, facing the door."
        ["disciplined" "loyal" "watchful" "reserved"] [Guard Soldier Captain] [METRO KURO GRAU DEEP]
        SOLDIER Build { tall: 196.0, neck: 1.2, kilos: 230.0, } Paint { shell: 0x5A633C, second: 0x363E2A, trim: 0xD8D6CC, joint: 0x9CA4B0, glow: 0xFFA04A, livery: Livery::Plain, badge: Badge::Star, }
        Can { speed: 1.05, lift: 2.8, hit: 3.4, guard: 0.70, sight: 1.3, hearing: 1.2, } Mind { consc: 0.86, aggro: 0.44, self_control: 0.88, bond: 0.76, extra: 0.26, neuro: 0.40, }
        gang::halberd, gang::halberd_paint, gang::halberd_face),
    lab!("wrecker" "Wrecker" "Hallam & Rudge" 3900.0 3.5 It "Takes down what others put up, and is thanked by whoever puts up the next thing. It reads the wallpaper before it goes in."
        ["blunt" "patient" "hot-tempered" "curious"] [Labourer Builder Miner] [METRO KURO GRAU]
        BULL Build { tall: 238.0, neck: 0.6, kilos: 610.0, } Paint { shell: 0x8A3A28, second: 0x45403E, trim: 0xDEDACE, joint: 0xA0A4A8, rubber: 0x232124, glow: 0xFFF0CC, livery: Livery::Rivets, badge: Badge::Number, }
        Can { speed: 0.78, lift: 7.5, deft: 0.35, hit: 6.5, guard: 0.74, } Mind { aggro: 0.52, open: 0.60, self_control: 0.56, extra: 0.50, neuro: 0.26, passion: 0.52, }
        gang::wrecker, gang::wrecker_paint, gang::wrecker_face),
    lab!("slag" "Slag" "Corbel & Daughter, Founders" 4200.0 3.0 It "Stands where nobody can, and hands out what nobody could hold. When the furnaces are let go out it does not know where to put itself."
        ["reserved" "steady" "stubborn" "warm"] [Smith Labourer Engineer] [DEEP KURO METRO]
        BELL Build { tall: 212.0, neck: 0.6, kilos: 480.0, } Paint { shell: 0x84807C, second: 0x7A6A5A, trim: 0xD8D0C0, joint: 0x9A948E, rubber: 0x211E1E, glow: 0xD8541C, livery: Livery::Dipped, badge: Badge::Flame, }
        Can { speed: 0.70, lift: 5.5, deft: 0.45, hit: 4.2, guard: 0.80, sight: 0.7, hearing: 0.7, } Mind { neuro: 0.24, extra: 0.20, self_control: 0.86, passion: 0.62, bond: 0.70, }
        nights::slag, nights::slag_paint, nights::slag_face),
    lab!("brandmeister" "Brandmeister" "Lindqvist Appliance" 5600.0 3.0 It "Runs in when everybody else runs out. It counts who it has brought down the ladder, and then it counts the windows."
        ["brave" "disciplined" "loyal" "caring"] [Firefighter Captain Guard] [METRO KURO YUKI]
        LADDER Build { tall: 206.0, neck: 0.8, kilos: 290.0, } Paint { shell: 0xB0241C, second: 0x24252A, trim: 0xD0A040, joint: 0xC4CCD6, rubber: 0x1F2024, glow: 0xFF9A3A, livery: Livery::Piping, badge: Badge::Flame, }
        Can { speed: 1.15, lift: 4.0, deft: 0.70, hit: 3.2, guard: 0.62, sight: 1.1, hearing: 1.3, } Mind { neuro: 0.28, empathy: 0.80, extra: 0.56, bond: 0.80, novelty: 0.44, passion: 0.60, }
        nights::brandmeister, nights::brandmeister_paint, nights::brandmeister_face),
    lab!("timberjack" "Timberjack" "Skov & Daughters" 3300.0 4.0 It "Knows which way it will fall before it is cut. The boards are where it was mended by people who had only trees."
        ["patient" "loner" "practical" "steady"] [Woodcutter Carpenter Labourer] [YUKI METRO DEEP]
        RANGY Build { tall: 230.0, neck: 0.9, kilos: 300.0, } Paint { shell: 0x2F5236, second: 0x3E3A34, trim: 0xD8702A, joint: 0xA8B0B4, rubber: 0x202220, glow: 0xD6F07A, livery: Livery::Timber, badge: Badge::Leaf, }
        Can { speed: 1.10, lift: 4.6, deft: 0.60, hit: 4.2, guard: 0.48, sight: 1.2, hearing: 0.6, } Mind { extra: 0.16, neuro: 0.24, open: 0.56, bond: 0.44, self_control: 0.82, agree: 0.50, }
        nights::timberjack, nights::timberjack_paint, nights::timberjack_face),
    lab!("cleaver" "Cleaver" "Municipal Abattoirs" 2900.0 4.0 It "Weighs what is put before it, to the gram, and never hurries. The animals are quieter with it than with anybody, and it has not told a soul what it says to them."
        ["steady" "gentle" "reserved" "honest"] [Butcher Labourer Cook] [METRO KURO]
        LARDER Build { tall: 214.0, neck: 0.4, kilos: 330.0, } Paint { shell: 0xC3CCC6, second: 0x6E787C, trim: 0x2A2C30, joint: 0xAEB8BE, rubber: 0x24272B, glow: 0xFFE0A0, livery: Livery::Checker, badge: Badge::Number, }
        Can { speed: 0.84, lift: 4.4, deft: 0.80, hit: 4.0, guard: 0.52, } Mind { extra: 0.14, neuro: 0.30, empathy: 0.84, self_control: 0.92, aggro: 0.12, open: 0.52, }
        relief::cleaver, relief::cleaver_paint, relief::cleaver_face),
    lab!("grout" "Grout" "Hallam & Rudge" 1700.0 6.0 It "Has built more houses than there are in this street, and has not been asked in. It can tell you which of your walls is not straight."
        ["stubborn" "honest" "diligent" "plain-spoken"] [Mason Builder Labourer] []
        PIER Build { tall: 186.0, neck: 0.5, kilos: 420.0, } Paint { shell: 0x9A5038, second: 0x9A948A, trim: 0x7A5636, joint: 0xA4AAAE, rubber: 0x2A2826, glow: 0xC8E060, livery: Livery::Patchwork, badge: Badge::Number, }
        Can { speed: 0.76, lift: 4.6, deft: 0.76, hit: 3.8, guard: 0.72, } Mind { consc: 0.94, novelty: 0.18, open: 0.36, neuro: 0.28, agree: 0.48, extra: 0.32, }
        relief::grout, relief::grout_paint, relief::grout_face),
    lab!("palisade" "Palisade" "Frontier Commission" 2600.0 4.0 It "Stands at the edge of things and asks where one is going. The line it was posted to has been moved twice, and it did not see any reason to go with it."
        ["watchful" "loner" "disciplined" "blunt"] [Guard Soldier Captain] [METRO KURO GRAU SALT]
        STILT Build { tall: 246.0, neck: 0.9, kilos: 190.0, } Paint { shell: 0xD2D2CA, second: 0xA82C24, trim: 0x2A2C32, joint: 0x9AA2AA, rubber: 0x222328, glow: 0xDDEBFF, livery: Livery::Chevrons, badge: Badge::Word("HALT"), }
        Can { speed: 1.20, lift: 1.6, deft: 0.70, hit: 2.0, guard: 0.34, sight: 1.9, hearing: 1.4, } Mind { extra: 0.16, self_control: 0.86, novelty: 0.22, agree: 0.40, neuro: 0.44, open: 0.38, }
        relief::palisade, relief::palisade_paint, relief::palisade_face),
    lab!("hollow" "Hollow" "Calloway Dynamics" 6100.0 2.0 It "Made for a man to sit in, and to do whatever he did, only more so. Nobody has sat in it for years. It gets up in the morning and goes to work."
        ["loyal" "gloomy" "dutiful" "patient"] [Porter Labourer Soldier] [METRO KURO]
        RIG Build { tall: 242.0, neck: 0.9, kilos: 270.0, } Paint { shell: 0x8E9A4E, second: 0x4A4E54, trim: 0xB82C22, joint: 0xA6AEB6, rubber: 0x232428, glow: 0x7CFFA0, livery: Livery::Rivets, badge: Badge::None, }
        Can { speed: 1.05, lift: 6.0, deft: 0.72, hit: 3.6, guard: 0.30, sight: 1.1, } Mind { bond: 0.94, agree: 0.80, neuro: 0.62, extra: 0.28, novelty: 0.20, passion: 0.50, empathy: 0.70, }
        relief::hollow, relief::hollow_paint, relief::hollow_face),
    lab!("fathom" "Fathom" "Saltmarch Salvage" 3800.0 3.0 It "Goes down where the light stops, and walks about. It says that it is quiet there, and then it says that it is not."
        ["dreamy" "gentle" "patient" "superstitious"] [Fisher Sailor Shipwright Labourer] [SALT METRO KURO]
        DIVER Build { tall: 200.0, neck: 0.2, kilos: 440.0, } Paint { shell: 0xB4703E, second: 0x6E7278, trim: 0x4A3626, joint: 0xA8A294, rubber: 0x26282C, glow: 0xCFFFE0, livery: Livery::Bands, badge: Badge::Anchor, }
        Can { speed: 0.66, lift: 4.0, deft: 0.50, hit: 3.0, guard: 0.66, sight: 0.8, hearing: 1.6, } Mind { open: 0.74, extra: 0.22, neuro: 0.42, novelty: 0.56, self_control: 0.72, passion: 0.48, }
        relief::fathom, relief::fathom_paint, relief::fathom_face),
    lab!("sleeper" "Sleeper" "Midland Junction Works" 3600.0 4.0 It "Runs on time. Where there are no trains any more it still goes out at six and stands beside the line, in case."
        ["punctual" "loyal" "disciplined" "early bird"] [Porter Engineer Mechanic Labourer] [METRO DEEP KURO]
        ENGINE Build { tall: 224.0, neck: 0.7, kilos: 520.0, } Paint { shell: 0x6A1F2A, second: 0x9A2A22, trim: 0x1C1D21, joint: 0xA8B0B8, rubber: 0x222328, glow: 0x3CF08A, livery: Livery::Piping, badge: Badge::Wheel, }
        Can { speed: 0.98, lift: 5.6, deft: 0.50, hit: 4.0, guard: 0.66, hearing: 1.2, } Mind { consc: 0.96, novelty: 0.10, agree: 0.60, neuro: 0.40, bond: 0.72, extra: 0.36, stray: 0.40, }
        relief::sleeper, relief::sleeper_paint, relief::sleeper_face),
    lab!("basalt" "Basalt" "Tor & Whinfell Quarries" 4400.0 2.5 It "Was cut out of the hill it works in. It is taking the rest of that away, a block at a time, and has not said what it means to do when it has finished."
        ["patient" "reserved" "stubborn" "steady"] [Miner Mason Labourer] [DEEP METRO YUKI]
        TOR Build { tall: 266.0, neck: 0.6, kilos: 980.0, } Paint { shell: 0x76766E, second: 0x5E7238, trim: 0xB0402A, joint: 0x9AA0A0, rubber: 0x24241F, glow: 0xB8D86A, livery: Livery::Plain, badge: Badge::None, }
        Can { speed: 0.58, lift: 9.0, deft: 0.30, hit: 6.0, guard: 0.95, sight: 0.8, hearing: 0.7, } Mind { neuro: 0.12, extra: 0.08, novelty: 0.12, self_control: 0.94, open: 0.40, passion: 0.18, aggro: 0.16, }
        relief::basalt, relief::basalt_paint, relief::basalt_face),
    lab!("gladius" "Gladius" "Sporting Automata" 5400.0 3.0 It "Won, mostly. The flames are painted on and the dents are not. They come to see it lose, and it has never been told that that is what they are shouting."
        ["brave" "proud" "restless" "hot-tempered"] [Gladiator Trainer Guard] [METRO KURO]
        CHAMP Build { tall: 218.0, neck: 0.8, kilos: 340.0, } Paint { shell: 0x35254E, second: 0x4E5258, trim: 0x3A2A24, joint: 0xC0CAD6, rubber: 0x201E24, glow: 0xFF4A20, livery: Livery::Flames, badge: Badge::Star, }
        Can { speed: 1.18, lift: 4.2, deft: 0.62, hit: 6.0, guard: 0.72, sight: 1.1, } Mind { aggro: 0.72, extra: 0.74, neuro: 0.46, self_control: 0.48, passion: 0.76, novelty: 0.62, empathy: 0.46, stray: 0.80, }
        nights::gladius, nights::gladius_paint, nights::gladius_face),
    lab!("cinder" "Cinder" "Eventide Appliances" 3100.0 3.0 He "He is the last to touch anybody, and he takes his time. Families have written to the works about his hands."
        ["gentle" "kind" "reserved" "patient"] [Gravedigger Caretaker Priest] [METRO KURO DEEP]
        FLUE Build { tall: 230.0, neck: 0.8, kilos: 250.0, } Paint { shell: 0x24232A, second: 0xC4C0B8, trim: 0xDAD6CC, joint: 0xA49A8C, rubber: 0x1C1B1F, glow: 0xFF9A38, livery: Livery::Piping, badge: Badge::Flame, }
        Can { speed: 0.80, lift: 3.4, deft: 1.15, hit: 1.6, guard: 0.46, hearing: 1.3, } Mind { empathy: 0.96, agree: 0.82, aggro: 0.04, extra: 0.16, neuro: 0.38, self_control: 0.92, open: 0.66, bond: 0.70, }
        nights::cinder, nights::cinder_paint, nights::cinder_face),
    lab!("graft" "Graft" "Nobody in particular" 1500.0 5.0 It "Six went into the yard one winter, and in the spring this walked out. It answers to any of their names. It does not dream, it says, it is reminded."
        ["restless" "dreamy" "kind" "messy"] [Labourer Porter Mechanic Beggar] [METRO KURO DEEP SALT GRAU]
        PATCH Build { tall: 206.0, neck: 0.8, kilos: 330.0, } Paint { shell: 0x8A6A2C, second: 0x545A5E, trim: 0x20222A, joint: 0xA4A8AC, rubber: 0x232428, glow: 0xFFE2A4, livery: Livery::Patchwork, badge: Badge::None, }
        Can { speed: 0.86, lift: 3.8, deft: 0.58, hit: 3.0, guard: 0.44, sight: 0.9, hearing: 0.9, } Mind { neuro: 0.66, open: 0.72, consc: 0.46, bond: 0.66, passion: 0.60, self_control: 0.44, novelty: 0.56, empathy: 0.68, stray: 1.0, }
        nights::graft, nights::graft_paint, nights::graft_face),
    // ---- not for sale: the scrap works puts them together for itself, out of whatever has come in (`knackers`)
    lab!("knacker" "Knacker" "The works that uses it" 2200.0 0.000000001 It "Not in the catalogue. When the works is short of a pair of hands it has several; this is what lifts, holds and pulls. The face came in with a lot of forty, and was the only one that still smiled."
        ["hearty" "blunt" "patient" "cruel"] [Labourer Butcher Smith] [NOBODYS]
        KNACK Build { tall: 232.0, neck: 0.1, kilos: 520.0, } Paint { shell: 0x3C3834, second: 0x5C4636, trim: 0xCDBF9E, joint: 0x9A9690, rubber: 0x1C1A1A, glow: 0xFF9A3C, livery: Livery::Rivets, badge: Badge::Number, }
        Can { speed: 0.80, lift: 7.0, deft: 0.70, hit: 5.5, guard: 0.78, sight: 0.8, hearing: 1.2, } Mind { aggro: 0.80, empathy: 0.14, agree: 0.42, extra: 0.68, neuro: 0.24, passion: 0.66, self_control: 0.46, open: 0.44, bond: 0.40, novelty: 0.50, stray: 0.75, }
        knackers::knacker, knackers::knacker_paint, knackers::knacker_face),
];
fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { Art_::Labor(a) => a, _ => match MODELS[0].art { Art_::Labor(a) => a, _ => unreachable!("it is one of these") } }
}

pub fn part(k: &mut Kit) {
    (art(&k.l).part)(k)
}
pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    (art(q.l).paint)(c, q, seat)
}
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    (art(&m.head).face)(m, st)
}

#[cfg(test)]
mod tests {
    use super::super::code::Cast;
    use super::super::form::{self, Figure};
    use super::super::shell::SHEET;
    use super::super::{Class, Droid, Limb};
    use super::*;
    use crate::body::build::PersonLook;
    use crate::body::face::FACE;
    use crate::body::paint::GLOW;
    use crate::rng::Rng;

    /// There is hardly a nose among the twenty of them, and still one can tell how they are: no two states of one face are
    /// one face. And when nobody is in, nothing is lit.
    #[test]
    fn a_lamp_and_a_shutter_will_do() {
        let calm = FaceState::default();
        let states = [
            ("calm", calm),
            ("content", FaceState { smile: 0.8, ..calm }),
            ("sad", FaceState { smile: -0.8, lid: [0.6; 2], furrow: [-0.8; 2], ..calm }),
            ("frightened", FaceState { smile: -0.5, lid: [1.22; 2], furrow: [-0.7; 2], open: 0.35, ..calm }),
            ("angry", FaceState { smile: -0.5, lid: [0.78; 2], furrow: [0.9; 2], teeth: 0.6, ..calm }),
            ("in pain", FaceState { smile: -0.7, lid: [0.12; 2], furrow: [0.4; 2], teeth: 0.9, ..calm }),
            ("talking", FaceState { smile: 0.2, open: 0.8, ..calm }),
            ("asleep", FaceState { lid: [0.0; 2], ..calm }),
        ];
        let bright = |c: &Canvas| c.px.iter().map(|q| q[..3].iter().map(|v| *v as u32).sum::<u32>()).sum::<u32>();
        for (i, model) in MODELS.iter().enumerate() {
            for grade in [5u8, 3, 1] {
                let m = Mask { head: Limb { grade, ..Limb::new(Class::Labor, i as u8, Seat::Head, 40 + i as u32) }, cast: Cast::plain(), on: true, charge: 0.9, dread: 0.0, seed: 9 };
                let drawn = states.map(|(what, s)| (what, face(&m, &s)));
                for (j, (a, p)) in drawn.iter().enumerate() {
                    assert!(p.w == FACE && p.h == FACE && p.px.iter().all(|q| q[3] > 0), "{} grade {grade}, {a}: a hole in its face", model.id);
                    for (b, q) in &drawn[j + 1..] {
                        let n = p.px.iter().zip(&q.px).filter(|(p, q)| p != q).count();
                        assert!(n >= 12, "{} grade {grade}: is it {a}, or {b}? {n}", model.id);
                    }
                }
                let low = face(&Mask { charge: 0.02, ..m.clone() }, &calm);
                let off = face(&Mask { on: false, ..m.clone() }, &calm);
                assert!(off.px.iter().all(|q| q[3] != GLOW), "{} grade {grade}: somebody has left a light on", model.id);
                let (full, low, off) = (bright(&drawn[0].1), bright(&low), bright(&off));
                assert!(off < low && low < full, "{} grade {grade}: {full} full, {low} nearly empty, {off} off", model.id);
            }
        }
    }

    /// How many triangles there are to one.
    fn triangles(d: &Droid) -> usize {
        let f = Figure::of(d, Cast::plain(), 0.9);
        let look = PersonLook { pheno: d.model().build.person(0.0), cond: crate::body::shape::Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: None };
        let m = form::build(&look, &f);
        (m.body.idx.len() + m.face.idx.len()) / 3
    }

    /// None of them is more than there is room for, at any age, nor when it is as good as new and somebody has shot at it: then
    /// it still has everything on, and one sees what is inside as well.
    #[test]
    fn there_is_room_for_every_one_of_them() {
        let mut r = Rng::new(31);
        for (i, model) in MODELS.iter().enumerate() {
            let mut d = Droid::new(Class::Labor, i as u8, &mut r);
            for (grade, holes) in [(5u8, 0u8), (5, 3), (2, 0), (1, 0)] {
                d.head.grade = grade;
                for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) {
                    (l.grade, l.holes) = (grade, holes);
                }
                let n = triangles(&d);
                assert!((3_000..=13_000).contains(&n), "{} grade {grade}, {holes} holes: {n} triangles", model.id);
            }
        }
    }

    const CROSSED: [(Seat, Seat); 4] = [(Seat::ArmL, Seat::ArmR), (Seat::ArmR, Seat::ArmL), (Seat::LegL, Seat::LegR), (Seat::LegR, Seat::LegL)];

    /// An arm does not turn into another by going in at the other shoulder: what came off the crane is still a crane's.
    #[test]
    fn a_limb_is_whose_it_was() {
        let mut r = Rng::new(32);
        for (i, model) in MODELS.iter().enumerate() {
            for (made, socket) in CROSSED {
                let mut d = Droid::new(Class::Labor, i as u8, &mut r);
                let l = d.take(made).unwrap();
                d.take(socket);
                let mut e = d.clone();
                d.fit(l.clone(), made).unwrap();
                e.fit(l, socket).unwrap();
                assert_eq!(triangles(&d), triangles(&e), "{}: its {made:?} in the {socket:?}", model.id);
            }
        }
    }

    /// And it is painted as it was: whatever came off the crane is green wherever it is.
    #[test]
    fn a_limb_keeps_its_colours() {
        let coat = |i: u8, made: Seat, socket: Seat| -> [f32; 3] {
            let l = Limb::new(Class::Labor, i, made, 7);
            let mut c = Canvas::new(SHEET, SHEET);
            paint(&mut c, &Coat::of(&l, &l.model().paint), socket);
            let on: Vec<_> = c.px.iter().filter(|q| q[3] > 0).collect();
            assert!(on.len() > 400, "{}: {made:?} is hardly painted", l.model().id);
            [0, 1, 2].map(|j| on.iter().map(|q| q[j] as f32).sum::<f32>() / on.len() as f32)
        };
        for (i, model) in MODELS.iter().enumerate() {
            for (made, socket) in CROSSED {
                let (home, away) = (coat(i as u8, made, made), coat(i as u8, made, socket));
                let off: f32 = (0..3).map(|j| (home[j] - away[j]).abs()).sum();
                assert!(off < 12.0, "{}: its {made:?} in the {socket:?}: {off}", model.id);
            }
        }
    }
}
