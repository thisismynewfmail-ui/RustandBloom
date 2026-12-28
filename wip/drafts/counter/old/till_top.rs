//! The till. A trunk with a counter for shoulders; whoever knows what things cost stands on it by the neck, and has been given one hand back: it turns
//! things over, takes coins out of palms, rings them, counts change into a row. The drawer is fastened to her: two rods go from it up behind her ears, and
//! every time it opens it goes right through her.
//!
//! What the numbers of a job mean: `much` what it comes to, as it is to stand on the drums; `kind` how many coins (0: as it comes), of change (`sale`) or laid down (`short`); `at` where whoever
//! pays stands, or the door that a thief makes for. Serve(0) is the second at which it is said, paid, refused; Serve(1): it has hold of them.
//! `Now::state`: 0 open, about .25 somebody near has something in their hand (the figures begin to creep), 1 the shop is shut.

use super::throat::{self, with_shared, Limb, Manner, Mood, Throat, OWN};
use super::*;
use crate::body::J;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Arm, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};

pub const MAKE: Make = Make {
    id: "till",
    name: "attended till",
    sort: Sort::Head,
    room: [1.0, 0.875, 1.5625],
    options: with_shared![
        Choice { id: "price", name: "What is it worth?", about: "It turns it over once, and does not take it.", takes: takes::HEAD },
        Choice { id: "naught", name: "Hold out an empty hand", about: "It opens beneath yours, and waits.", takes: takes::HEAD },
        Choice { id: "sale", name: "Pay", about: "Looked at, rung, swallowed. The drawer goes through her.", takes: takes::HEAD },
        Choice { id: "short", name: "Pay too little", about: "Counted, looked at, and pushed back one by one.", takes: takes::HEAD },
        Choice { id: "refuse", name: "Be refused", about: "A hand laid flat over it.", takes: takes::HEAD },
        Choice { id: "thief", name: "Take something", about: "It comes down like a trap.", takes: takes::HEAD },
        Choice { id: "count", name: "Cash up", about: "The drawer is held out, and her head with it.", takes: takes::HEAD },
        Choice { id: "empty", name: "Nobody in it", about: "The drawer comes out, and goes in.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.02, 24.0, 12.0, 2.7],
};

/// The end of the neck: `berths::seat_at` has the same.
const NECK: P3 = [-0.169, 1.019, 0.081];
/// How high the counter is.
const TOP: f32 = 0.915;
/// Where the arm comes up out of it, how high its shoulder is over that, and how long it is.
const ROOT: P3 = [0.365, TOP, 0.155];
const LIFT: f32 = 0.075;
const LONG: [f32; 2] = [0.39, 0.37];
