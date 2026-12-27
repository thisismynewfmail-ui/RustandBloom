//! How it works: what every part, and each of the two hands, is doing at any moment of a shot and of
//! loading it again.
//!
//! Nothing here knows what a body looks like. A hand is told *where* to be ([`Where`]: on the magazine, at
//! the belt, on the bolt), and whoever moves the arms finds the place. A part is told how far along its way
//! it is ([`Shares`]). So a child-sized gun and a giant's are loaded with the same gestures, and so is one
//! that has been put together out of the parts of three others.
//!
//! Loading is made of `open`, then `each` once for every round that goes in by itself, then `close`. It can be
//! broken off between two rounds, and what has gone in by then is in.

use crate::class::{Action, Class, Hold};
use crate::kit::Bone;

/// Where a hand is asked to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Where {
    /// where it belongs: on the grip, on the fore-end
    #[default]
    Home,
    /// on the magazine, wherever that has got to
    Mag,
    /// at the mouth the magazine goes into
    Well,
    /// at the belt, on its own side
    Pouch,
    /// over the shoulder
    Quiver,
    /// on the handle of the bolt, wherever that has got to
    Bolt,
    Gate,
    Hammer,
    /// on the end of the ramrod, wherever that has got to
    Ram,
    Muzzle,
    Pump,
    Lever,
    Crank,
    /// on the string, wherever that has got to
    String,
    /// round the cylinder, thumb on the catch
    Wheel,
    /// flat against its side
    Side,
    /// out of the way, hanging
    Loose,
}

/// What a hand has in it, other than the weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cargo {
    /// the magazine, drum, cell or tank: full
    Mag,
    /// or empty, on its way to the ground
    Empty,
    /// a round, a shell, an arrow
    Round,
    /// a powder flask
    Flask,
}

/// Where the magazine is, when it is not simply in its place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kept { #[default] In, /** in the other hand */ Hand, Gone }

/// How far each part has turned and slid along its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shares(pub [(f32, f32); 24]);
impl Default for Shares {
    fn default() -> Self {
        Shares([(0.0, 0.0); 24])
    }
}
impl Shares {
    pub fn of(&self, b: Bone) -> (f32, f32) {
        self.0[b as usize]
    }
    pub fn set(&mut self, b: Bone, turn: f32, slide: f32) {
        self.0[b as usize] = (turn, slide);
    }
    pub fn both(&mut self, b: Bone, v: f32) {
        self.set(b, v, v);
    }
}

/// One hand between two places.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reach {
    pub from: Where,
    pub to: Where,
    /// 0 there .. 1 here
    pub k: f32,
}

/// An instant of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    pub left: Reach,
    pub right: Reach,
    /// 0 held as it is for shooting .. 1 brought in front of the chest to be worked on
    pub work: f32,
    /// stood on its butt (or, for a crossbow, on its nose), 0 .. 1
    pub post: f32,
    /// degrees it is turned from how it would be held: muzzle up, muzzle to the shooter's left, top to the left
    pub tip: [f32; 3],
    /// texels it is moved: right, up, back
    pub push: [f32; 3],
    pub shares: Shares,
    pub mag: Kept,
    /// what is in the left hand, and in the right
    pub cargo: [Option<Cargo>; 2],
}

/// A gesture as a handful of moments.
struct Key {
    t: f32,
    left: Where,
    right: Where,
    work: f32,
    post: f32,
    tip: [f32; 3],
    push: [f32; 3],
}
/// One part's way through it: when, how far turned, how far slid.
struct Track(Bone, &'static [(f32, f32, f32)]);
struct Gesture {
    keys: &'static [Key],
    tracks: &'static [Track],
    /// from when to when the magazine is not in its place
    mag: &'static [(f32, f32, Kept)],
    /// from when to when each hand has something in it: 0 left, 1 right
    cargo: &'static [(f32, f32, usize, Cargo)],
    /// what is heard, and when
    cues: &'static [(f32, Cue)],
}

/// What is heard or falls out at a certain moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    MagOut,
    MagIn,
    BoltBack,
    BoltHome,
    RoundIn,
    /// the catch of a cylinder or of barrels that drop
    Latch,
    Shut,
    /// spent cases go everywhere
    Cases,
    PumpBack,
    PumpHome,
    Powder,
    Ram,
    Cock,
    CellOut,
    CellIn,
    Valve,
    Crank,
    Nock,
    Wind,
    Slap,
}
impl Cue {
    /// The sound of it (`bloom_core::sound`).
    pub fn sound(self) -> &'static str {
        match self {
            Cue::MagOut => "arm.magout", Cue::MagIn => "arm.magin", Cue::BoltBack | Cue::PumpBack => "arm.back", Cue::BoltHome | Cue::PumpHome => "arm.forth", Cue::RoundIn => "arm.shellin", Cue::Latch => "arm.latch",
            Cue::Shut => "arm.shut", Cue::Cases => "arm.case.0", Cue::Powder => "arm.powder", Cue::Ram => "arm.ram", Cue::Cock => "arm.cock", Cue::CellOut => "arm.cellout", Cue::CellIn => "arm.cellin", Cue::Valve => "steam",
            Cue::Crank | Cue::Wind => "arm.crank", Cue::Nock => "arm.nock", Cue::Slap => "arm.slap",
        }
    }
}

const fn k(t: f32, left: Where, right: Where, work: f32, tip: [f32; 3], push: [f32; 3]) -> Key {
    Key { t, left, right, work, post: 0.0, tip, push }
}
const fn on_end(t: f32, left: Where, right: Where, work: f32, post: f32, tip: [f32; 3], push: [f32; 3]) -> Key {
    Key { t, left, right, work, post, tip, push }
}
const O: [f32; 3] = [0.0; 3];

use Bone as B;
use Where::*;

// ---- a magazine in the grip: the pistol comes up beside the face, tipped so that one sees the hole
static SLIDE: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), k(0.12, Mag, Home, 1.0, [22.0, 8.0, -24.0], [0.0, 1.0, 0.0]), k(0.20, Mag, Home, 1.0, [26.0, 10.0, -28.0], [0.0, 1.4, 0.0]), k(0.34, Pouch, Home, 1.0, [30.0, 12.0, -30.0], [0.0, 1.6, 0.0]),
        k(0.46, Pouch, Home, 1.0, [30.0, 12.0, -30.0], [0.0, 1.6, 0.0]), k(0.62, Well, Home, 1.0, [28.0, 10.0, -30.0], [0.0, 1.2, 0.0]), k(0.70, Well, Home, 1.0, [20.0, 8.0, -24.0], [0.0, 2.2, 0.0]), k(0.80, Bolt, Home, 0.9, [8.0, 4.0, -8.0], [0.0, 0.6, 0.0]),
        k(0.88, Bolt, Home, 0.7, [4.0, 2.0, -4.0], [0.0, 0.2, 0.6]), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[Track(B::Mag, &[(0.0, 0.0, 0.0), (0.16, 0.0, 0.0), (0.25, 0.2, 1.0), (0.60, 0.0, 0.5), (0.68, 0.0, 0.0)]), Track(B::Bolt, &[(0.0, 1.0, 1.0), (0.80, 1.0, 1.0), (0.86, 1.05, 1.05), (0.885, 0.0, 0.0)])],
    mag: &[(0.25, 0.44, Kept::Gone), (0.44, 0.60, Kept::Hand)],
    cargo: &[(0.44, 0.66, 0, Cargo::Mag)],
    cues: &[(0.16, Cue::MagOut), (0.68, Cue::MagIn), (0.885, Cue::BoltHome)],
};
// ---- a magazine underneath: tucked against the ribs, muzzle up, and the bolt let go with the right hand
static AUTO: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), k(0.12, Mag, Home, 1.0, [20.0, 14.0, -16.0], [0.0, 0.0, 1.0]), k(0.18, Mag, Home, 1.0, [22.0, 16.0, -20.0], [0.0, 0.4, 1.0]), k(0.26, Mag, Home, 1.0, [16.0, 14.0, -18.0], [0.0, 1.0, 1.0]),
        k(0.38, Pouch, Home, 1.0, [24.0, 18.0, -26.0], [0.0, 0.6, 1.0]), k(0.47, Pouch, Home, 1.0, [24.0, 18.0, -26.0], [0.0, 0.6, 1.0]), k(0.62, Well, Home, 1.0, [20.0, 14.0, -20.0], [0.0, 0.0, 1.0]), k(0.69, Well, Home, 1.0, [14.0, 10.0, -14.0], [0.0, 1.4, 1.0]),
        k(0.76, Home, Home, 0.8, [6.0, 4.0, 12.0], O), k(0.84, Home, Bolt, 0.6, [2.0, 2.0, 16.0], O), k(0.90, Home, Bolt, 0.5, [0.0, 0.0, 16.0], [0.0, 0.0, 1.0]), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[Track(B::Mag, &[(0.0, 0.0, 0.0), (0.17, 0.0, 0.0), (0.28, 0.3, 1.0), (0.60, 0.0, 0.5), (0.68, 0.0, 0.0)]), Track(B::Bolt, &[(0.0, 0.0, 0.0), (0.84, 0.0, 0.0), (0.90, 1.0, 1.0), (0.925, 0.0, 0.0)])],
    mag: &[(0.28, 0.45, Kept::Gone), (0.45, 0.60, Kept::Hand)],
    cargo: &[(0.19, 0.29, 0, Cargo::Empty), (0.45, 0.66, 0, Cargo::Mag)],
    cues: &[(0.17, Cue::MagOut), (0.68, Cue::MagIn), (0.69, Cue::Slap), (0.89, Cue::BoltBack), (0.925, Cue::BoltHome)],
};
// ---- a cylinder that swings out: muzzle to the sky, the cases knocked out, then one after another
static WHEEL_OPEN: Gesture = Gesture {
    keys: &[k(0.00, Home, Home, 0.0, O, O), k(0.35, Wheel, Home, 1.0, [14.0, 10.0, 16.0], O), k(0.55, Wheel, Home, 1.0, [60.0, 10.0, 6.0], [0.0, 2.0, 0.0]), k(0.72, Wheel, Home, 1.0, [66.0, 10.0, 6.0], [0.0, 3.0, 0.0]), k(0.78, Wheel, Home, 1.0, [62.0, 10.0, 6.0], [0.0, 1.0, 0.0]), k(1.00, Pouch, Home, 1.0, [-24.0, 10.0, 14.0], O)],
    tracks: &[Track(B::Crane, &[(0.0, 0.0, 0.0), (0.38, 0.0, 0.0), (0.50, 1.0, 1.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.38, Cue::Latch), (0.76, Cue::Cases)],
};
static WHEEL_EACH: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [-24.0, 10.0, 14.0], O), k(0.55, Gate, Home, 1.0, [-22.0, 9.0, 13.0], O), k(0.72, Gate, Home, 1.0, [-24.0, 10.0, 14.0], [0.0, -0.4, 0.0]), k(1.00, Pouch, Home, 1.0, [-24.0, 10.0, 14.0], O)],
    tracks: &[Track(B::Crane, &[(0.0, 1.0, 1.0)])],
    mag: &[],
    cargo: &[(0.05, 0.70, 0, Cargo::Round)],
    cues: &[(0.68, Cue::RoundIn)],
};
static WHEEL_SHUT: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [-24.0, 10.0, 14.0], O), k(0.40, Wheel, Home, 1.0, [4.0, 8.0, 14.0], O), k(0.62, Wheel, Home, 0.7, [8.0, 0.0, -10.0], O), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Crane, &[(0.0, 1.0, 1.0), (0.42, 1.0, 1.0), (0.56, 0.0, 0.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.55, Cue::Shut)],
};
// ---- barrel and cylinder tip forward
static TIP_OPEN: Gesture = Gesture {
    keys: &[k(0.00, Home, Home, 0.0, O, O), k(0.40, Wheel, Home, 1.0, [30.0, 8.0, 0.0], O), k(0.62, Wheel, Home, 1.0, [46.0, 8.0, 0.0], [0.0, 2.0, 0.0]), k(1.00, Pouch, Home, 1.0, [10.0, 8.0, 0.0], O)],
    tracks: &[Track(B::Hinge, &[(0.0, 0.0, 0.0), (0.44, 0.0, 0.0), (0.60, 1.0, 1.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.44, Cue::Latch), (0.62, Cue::Cases)],
};
static TIP_EACH: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [10.0, 8.0, 0.0], O), k(0.55, Gate, Home, 1.0, [12.0, 8.0, 0.0], O), k(0.72, Gate, Home, 1.0, [10.0, 8.0, 0.0], [0.0, -0.4, 0.0]), k(1.00, Pouch, Home, 1.0, [10.0, 8.0, 0.0], O)],
    tracks: &[Track(B::Hinge, &[(0.0, 1.0, 1.0)])],
    mag: &[],
    cargo: &[(0.05, 0.70, 0, Cargo::Round)],
    cues: &[(0.68, Cue::RoundIn)],
};
static TIP_SHUT: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [10.0, 8.0, 0.0], O), k(0.35, Loose, Home, 1.0, [4.0, 8.0, 0.0], O), k(0.55, Loose, Home, 0.8, [34.0, 4.0, 0.0], [0.0, 1.0, 0.0]), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Hinge, &[(0.0, 1.0, 1.0), (0.42, 1.0, 1.0), (0.54, 0.0, 0.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.54, Cue::Shut)],
};
// ---- a bolt worked by hand, and rounds pressed down through the top
static BOLT_OPEN: Gesture = Gesture {
    keys: &[k(0.00, Home, Home, 0.0, O, O), k(0.34, Home, Bolt, 0.9, [10.0, 8.0, -14.0], O), k(0.70, Home, Bolt, 1.0, [12.0, 10.0, -18.0], [0.0, 0.0, 0.6]), k(1.00, Home, Pouch, 1.0, [12.0, 10.0, -18.0], O)],
    tracks: &[Track(B::Bolt, &[(0.0, 0.0, 0.0), (0.36, 0.0, 0.0), (0.48, 1.0, 0.0), (0.68, 1.0, 1.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.48, Cue::Latch), (0.66, Cue::BoltBack)],
};
static BOLT_EACH: Gesture = Gesture {
    keys: &[k(0.00, Home, Pouch, 1.0, [12.0, 10.0, -18.0], O), k(0.55, Home, Gate, 1.0, [12.0, 10.0, -18.0], O), k(0.74, Home, Gate, 1.0, [11.0, 10.0, -18.0], [0.0, -0.6, 0.0]), k(1.00, Home, Pouch, 1.0, [12.0, 10.0, -18.0], O)],
    tracks: &[Track(B::Bolt, &[(0.0, 1.0, 1.0)])],
    mag: &[],
    cargo: &[(0.05, 0.70, 1, Cargo::Round)],
    cues: &[(0.70, Cue::RoundIn)],
};
static BOLT_SHUT: Gesture = Gesture {
    keys: &[k(0.00, Home, Pouch, 1.0, [12.0, 10.0, -18.0], O), k(0.35, Home, Bolt, 1.0, [10.0, 8.0, -14.0], O), k(0.65, Home, Bolt, 0.7, [6.0, 4.0, -8.0], O), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Bolt, &[(0.0, 1.0, 1.0), (0.38, 1.0, 1.0), (0.55, 1.0, 0.0), (0.68, 0.0, 0.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.54, Cue::BoltHome)],
};
// ---- shells up into the belly of it
static PUMP_OPEN: Gesture = Gesture {
    keys: &[k(0.00, Home, Home, 0.0, O, O), k(1.00, Pouch, Home, 1.0, [16.0, 16.0, 34.0], [0.0, 0.6, 1.0])],
    tracks: &[],
    mag: &[],
    cargo: &[],
    cues: &[],
};
static PUMP_EACH: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [16.0, 16.0, 34.0], [0.0, 0.6, 1.0]), k(0.52, Gate, Home, 1.0, [15.0, 15.0, 32.0], [0.0, 0.2, 1.0]), k(0.72, Gate, Home, 1.0, [18.0, 16.0, 34.0], [0.0, 1.0, 1.0]), k(1.00, Pouch, Home, 1.0, [16.0, 16.0, 34.0], [0.0, 0.6, 1.0])],
    tracks: &[],
    mag: &[],
    cargo: &[(0.05, 0.68, 0, Cargo::Round)],
    cues: &[(0.68, Cue::RoundIn)],
};
static PUMP_SHUT: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [16.0, 16.0, 34.0], [0.0, 0.6, 1.0]), k(0.40, Home, Home, 0.7, [8.0, 4.0, 4.0], O), k(0.58, Home, Home, 0.6, [12.0, 2.0, 0.0], [0.0, 0.0, 0.6]), k(0.74, Home, Home, 0.5, [2.0, 0.0, 0.0], [0.0, 0.0, -0.4]), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Pump, &[(0.0, 0.0, 0.0), (0.42, 0.0, 0.0), (0.58, 1.0, 1.0), (0.72, 0.0, 0.0)]), Track(B::Bolt, &[(0.0, 0.0, 0.0), (0.42, 0.0, 0.0), (0.58, 1.0, 1.0), (0.72, 0.0, 0.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.56, Cue::PumpBack), (0.72, Cue::PumpHome)],
};
// ---- the same through a gate in its side, and the lever thrown at the end
static LEVER_EACH: Gesture = Gesture {
    keys: &[k(0.00, Home, Pouch, 1.0, [14.0, 14.0, -22.0], O), k(0.52, Home, Gate, 1.0, [14.0, 14.0, -22.0], O), k(0.72, Home, Gate, 1.0, [13.0, 13.0, -20.0], [-0.6, 0.0, 0.0]), k(1.00, Home, Pouch, 1.0, [14.0, 14.0, -22.0], O)],
    tracks: &[],
    mag: &[],
    cargo: &[(0.05, 0.68, 1, Cargo::Round)],
    cues: &[(0.68, Cue::RoundIn)],
};
static LEVER_OPEN: Gesture = Gesture { keys: &[k(0.00, Home, Home, 0.0, O, O), k(1.00, Home, Pouch, 1.0, [14.0, 14.0, -22.0], O)], tracks: &[], mag: &[], cargo: &[], cues: &[] };
static LEVER_SHUT: Gesture = Gesture {
    keys: &[k(0.00, Home, Pouch, 1.0, [14.0, 14.0, -22.0], O), k(0.38, Home, Lever, 0.8, [10.0, 6.0, -8.0], O), k(0.58, Home, Lever, 0.7, [18.0, 4.0, -4.0], O), k(0.76, Home, Lever, 0.5, [2.0, 0.0, 0.0], O), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Lever, &[(0.0, 0.0, 0.0), (0.40, 0.0, 0.0), (0.58, 1.0, 1.0), (0.74, 0.0, 0.0)]), Track(B::Bolt, &[(0.0, 0.0, 0.0), (0.42, 0.0, 0.0), (0.58, 1.0, 1.0), (0.74, 0.0, 0.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.56, Cue::BoltBack), (0.74, Cue::BoltHome)],
};
// ---- the barrels drop over the forearm
static BREAK_OPEN: Gesture = Gesture {
    keys: &[k(0.00, Home, Home, 0.0, O, O), k(0.35, Home, Home, 1.0, [-4.0, 12.0, -8.0], O), k(0.55, Home, Home, 1.0, [22.0, 14.0, -10.0], [0.0, 0.6, 1.0]), k(1.00, Pouch, Home, 1.0, [16.0, 14.0, -12.0], [0.0, 0.0, 1.0])],
    tracks: &[Track(B::Hinge, &[(0.0, 0.0, 0.0), (0.36, 0.0, 0.0), (0.52, 1.0, 1.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.36, Cue::Latch), (0.54, Cue::Cases)],
};
static BREAK_EACH: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [16.0, 14.0, -12.0], [0.0, 0.0, 1.0]), k(0.52, Gate, Home, 1.0, [15.0, 14.0, -12.0], [0.0, 0.0, 1.0]), k(0.72, Gate, Home, 1.0, [13.0, 13.0, -12.0], [0.0, -0.3, 1.0]), k(1.00, Pouch, Home, 1.0, [16.0, 14.0, -12.0], [0.0, 0.0, 1.0])],
    tracks: &[Track(B::Hinge, &[(0.0, 1.0, 1.0)])],
    mag: &[],
    cargo: &[(0.05, 0.70, 0, Cargo::Round)],
    cues: &[(0.68, Cue::RoundIn)],
};
static BREAK_SHUT: Gesture = Gesture {
    keys: &[k(0.00, Pouch, Home, 1.0, [16.0, 14.0, -12.0], [0.0, 0.0, 1.0]), k(0.40, Home, Home, 1.0, [18.0, 10.0, -8.0], [0.0, 0.0, 1.0]), k(0.58, Home, Home, 0.7, [-6.0, 4.0, 0.0], [0.0, 1.0, 0.0]), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Hinge, &[(0.0, 1.0, 1.0), (0.44, 1.0, 1.0), (0.56, 0.0, 0.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.56, Cue::Shut)],
};
// ---- powder, ball, rod, pan, cock: a whole ceremony
static MUZZLE: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), on_end(0.08, Home, Loose, 1.0, 1.0, O, O), on_end(0.13, Home, Pouch, 1.0, 1.0, O, O), on_end(0.20, Home, Muzzle, 1.0, 1.0, [0.0, 0.0, 6.0], O), on_end(0.27, Home, Muzzle, 1.0, 1.0, [0.0, 0.0, 8.0], O), on_end(0.32, Home, Pouch, 1.0, 1.0, O, O),
        on_end(0.39, Home, Muzzle, 1.0, 1.0, O, O), on_end(0.45, Home, Ram, 1.0, 1.0, O, O), on_end(0.51, Home, Ram, 1.0, 1.0, O, O), on_end(0.57, Home, Ram, 1.0, 1.0, O, [0.0, -0.4, 0.0]), on_end(0.61, Home, Ram, 1.0, 1.0, O, O), on_end(0.65, Home, Ram, 1.0, 1.0, O, [0.0, -0.4, 0.0]),
        on_end(0.71, Home, Ram, 1.0, 1.0, O, O), k(0.80, Home, Hammer, 1.0, [14.0, 10.0, -16.0], O), k(0.87, Home, Hammer, 1.0, [10.0, 8.0, -14.0], O), k(0.92, Home, Hammer, 0.8, [6.0, 4.0, -8.0], O), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[
        Track(B::Ram, &[(0.0, 0.0, 0.0), (0.45, 0.0, 0.0), (0.51, 0.0, 1.0), (0.57, 0.0, 0.25), (0.61, 0.0, 0.8), (0.65, 0.0, 0.25), (0.68, 0.0, 1.0), (0.72, 0.0, 0.0)]),
        Track(B::Cover, &[(0.0, 0.0, 0.0), (0.80, 0.0, 0.0), (0.83, 1.0, 1.0), (0.87, 0.0, 0.0)]), Track(B::Hammer, &[(0.0, 0.0, 0.0), (0.88, 0.0, 0.0), (0.93, 1.0, 1.0)]),
    ],
    mag: &[],
    cargo: &[(0.13, 0.30, 1, Cargo::Flask), (0.33, 0.40, 1, Cargo::Round)],
    cues: &[(0.22, Cue::Powder), (0.39, Cue::RoundIn), (0.57, Cue::Ram), (0.65, Cue::Ram), (0.72, Cue::Ram), (0.84, Cue::Powder), (0.93, Cue::Cock)],
};
// ---- a drum as heavy as a child
static SPIN: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), k(0.12, Mag, Home, 1.0, [-10.0, 0.0, -20.0], [0.0, -1.0, 0.0]), k(0.24, Mag, Home, 1.0, [-6.0, 0.0, -24.0], [0.0, 1.0, 0.0]), k(0.36, Pouch, Home, 1.0, [-12.0, 0.0, -20.0], [0.0, -1.0, 0.0]), k(0.50, Pouch, Home, 1.0, [-12.0, 0.0, -20.0], [0.0, -1.4, 0.0]),
        k(0.66, Well, Home, 1.0, [-8.0, 0.0, -24.0], O), k(0.75, Well, Home, 1.0, [-2.0, 0.0, -20.0], [0.0, 1.8, 0.0]), k(0.84, Side, Home, 0.8, [0.0, 0.0, -10.0], O), k(0.88, Side, Home, 0.7, [0.0, 0.0, -4.0], [0.4, 0.0, 0.0]), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[Track(B::Mag, &[(0.0, 0.0, 0.0), (0.18, 0.0, 0.0), (0.28, 0.2, 1.0), (0.64, 0.0, 0.5), (0.74, 0.0, 0.0)])],
    mag: &[(0.30, 0.48, Kept::Gone), (0.48, 0.64, Kept::Hand)],
    cargo: &[(0.20, 0.31, 0, Cargo::Empty), (0.48, 0.72, 0, Cargo::Mag)],
    cues: &[(0.18, Cue::MagOut), (0.74, Cue::MagIn), (0.88, Cue::Slap)],
};
// ---- a cell pulled, thrown away, and another pushed in until it hums
static CELL: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), k(0.16, Mag, Home, 1.0, [12.0, 12.0, 20.0], O), k(0.28, Mag, Home, 1.0, [10.0, 12.0, 22.0], [0.0, 0.6, 0.0]), k(0.36, Loose, Home, 1.0, [14.0, 12.0, 22.0], O), k(0.46, Pouch, Home, 1.0, [14.0, 12.0, 20.0], O), k(0.54, Pouch, Home, 1.0, [14.0, 12.0, 20.0], O),
        k(0.70, Well, Home, 1.0, [12.0, 12.0, 22.0], O), k(0.78, Well, Home, 1.0, [8.0, 8.0, 16.0], [0.0, 0.8, 0.0]), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[Track(B::Mag, &[(0.0, 0.0, 0.0), (0.20, 0.0, 0.0), (0.24, 0.6, 0.0), (0.32, 1.0, 1.0), (0.68, 0.6, 0.5), (0.77, 0.0, 0.0)])],
    mag: &[(0.32, 0.51, Kept::Gone), (0.51, 0.68, Kept::Hand)],
    cargo: &[(0.24, 0.36, 0, Cargo::Empty), (0.51, 0.75, 0, Cargo::Mag)],
    cues: &[(0.22, Cue::CellOut), (0.77, Cue::CellIn)],
};
// ---- a tank with a tap: shut it, off, on, open it
static TANK: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), k(0.12, Side, Home, 1.0, [4.0, 14.0, 12.0], O), k(0.18, Side, Home, 1.0, [4.0, 14.0, 16.0], O), k(0.28, Mag, Home, 1.0, [8.0, 14.0, 18.0], O), k(0.36, Mag, Home, 1.0, [10.0, 14.0, 18.0], O), k(0.46, Pouch, Home, 1.0, [8.0, 14.0, 18.0], O), k(0.54, Pouch, Home, 1.0, [8.0, 14.0, 18.0], O),
        k(0.70, Well, Home, 1.0, [8.0, 14.0, 18.0], O), k(0.78, Well, Home, 1.0, [6.0, 12.0, 14.0], [0.0, 0.8, 0.0]), k(0.88, Side, Home, 0.8, [2.0, 6.0, 8.0], O), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[Track(B::Mag, &[(0.0, 0.0, 0.0), (0.28, 0.0, 0.0), (0.33, 1.0, 0.0), (0.40, 1.0, 1.0), (0.68, 1.0, 0.5), (0.74, 0.6, 0.0), (0.79, 0.0, 0.0)])],
    mag: &[(0.40, 0.51, Kept::Gone), (0.51, 0.68, Kept::Hand)],
    cargo: &[(0.32, 0.42, 0, Cargo::Empty), (0.51, 0.76, 0, Cargo::Mag)],
    cues: &[(0.15, Cue::Valve), (0.30, Cue::MagOut), (0.78, Cue::MagIn), (0.88, Cue::Valve)],
};
static CRANK: Gesture = Gesture {
    keys: &[k(0.00, Home, Home, 0.0, O, O), k(0.15, Home, Crank, 1.0, [4.0, 10.0, -12.0], O), k(0.85, Home, Crank, 1.0, [4.0, 10.0, -12.0], O), k(1.00, Home, Home, 0.0, O, O)],
    tracks: &[Track(B::Crank, &[(0.0, 0.0, 0.0), (0.18, 0.0, 0.0), (0.84, 4.0, 0.0)]), Track(B::Coil, &[(0.0, 0.0, 0.0), (0.84, 1.0, 1.0)])],
    mag: &[],
    cargo: &[],
    cues: &[(0.25, Cue::Crank), (0.42, Cue::Crank), (0.58, Cue::Crank), (0.75, Cue::Crank)],
};
// ---- an arrow over the shoulder and on to the string
static DRAW: Gesture = Gesture {
    keys: &[k(0.00, Home, Loose, 0.0, O, O), k(0.35, Home, Quiver, 0.3, [0.0, 0.0, -14.0], O), k(0.48, Home, Quiver, 0.3, [0.0, 0.0, -14.0], O), k(0.86, Home, String, 0.5, [-4.0, 0.0, -18.0], O), k(1.00, Home, String, 0.2, O, O)],
    tracks: &[],
    mag: &[],
    cargo: &[(0.44, 0.84, 1, Cargo::Round)],
    cues: &[(0.86, Cue::Nock)],
};
// ---- nose to the ground, a foot in the stirrup, and the back does the work
static WINDLASS: Gesture = Gesture {
    keys: &[
        k(0.00, Home, Home, 0.0, O, O), on_end(0.14, String, String, 1.0, -1.0, O, [0.0, -2.0, 0.0]), on_end(0.24, String, String, 1.0, -1.0, O, [0.0, -2.0, 0.0]), on_end(0.52, String, String, 1.0, -1.0, O, O), on_end(0.60, Home, Loose, 1.0, -0.4, O, O), k(0.70, Home, Pouch, 1.0, [8.0, 8.0, -10.0], O),
        k(0.86, Home, Gate, 1.0, [6.0, 6.0, -10.0], O), k(1.00, Home, Home, 0.0, O, O),
    ],
    tracks: &[Track(B::StringU, &[(0.0, 0.0, 0.0), (0.24, 0.0, 0.0), (0.52, 1.0, 1.0)]), Track(B::StringD, &[(0.0, 0.0, 0.0), (0.24, 0.0, 0.0), (0.52, 1.0, 1.0)]), Track(B::LimbU, &[(0.0, 0.0, 0.0), (0.24, 0.0, 0.0), (0.52, 1.0, 1.0)]), Track(B::LimbD, &[(0.0, 0.0, 0.0), (0.24, 0.0, 0.0), (0.52, 1.0, 1.0)]), Track(B::Crank, &[(0.0, 0.0, 0.0), (0.24, 0.0, 0.0), (0.52, 2.0, 0.0)])],
    mag: &[],
    cargo: &[(0.72, 0.86, 1, Cargo::Round)],
    cues: &[(0.30, Cue::Wind), (0.40, Cue::Wind), (0.52, Cue::Latch), (0.86, Cue::Nock)],
};

/// Loading, from first to last, for so many rounds.
#[derive(Clone, Copy)]
pub struct Reload {
    open: &'static Gesture,
    each: Option<&'static Gesture>,
    shut: Option<&'static Gesture>,
    /// seconds each of them takes
    secs: [f32; 3],
    n: u8,
    /// how many it is good for when there is no `each`
    all: u8,
}

/// What the weapon has to tell about itself for this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Works {
    pub class: Class,
    pub action: Action,
    /// is there a magazine to take out, whatever the action is?
    pub boxed: bool,
    /// how many it holds
    pub holds: u8,
    /// seconds to load it from empty
    pub reload: f32,
    /// seconds between shots
    pub pace: f32,
    pub kick: f32,
}

impl Works {
    pub fn of(w: &crate::piece::Weapon) -> Works {
        Works { class: w.piece.class, action: w.action, boxed: w.piece.part[crate::parts::Slot::Mag as usize] != 0, holds: w.load, reload: w.reload, pace: w.pace, kick: w.kick }
    }
    /// Are rounds put in one at a time?
    pub fn singly(&self) -> bool {
        self.each().1.is_some()
    }
    fn each(&self) -> (&'static Gesture, Option<&'static Gesture>, Option<&'static Gesture>) {
        match self.action {
            Action::Slide => (&SLIDE, None, None),
            Action::Auto | Action::Open => (&AUTO, None, None),
            Action::Bolt if self.boxed => (&AUTO, None, None),
            Action::Wheel => (&WHEEL_OPEN, Some(&WHEEL_EACH), Some(&WHEEL_SHUT)),
            Action::TopBreak => (&TIP_OPEN, Some(&TIP_EACH), Some(&TIP_SHUT)),
            Action::Bolt => (&BOLT_OPEN, Some(&BOLT_EACH), Some(&BOLT_SHUT)),
            Action::Pump => (&PUMP_OPEN, Some(&PUMP_EACH), Some(&PUMP_SHUT)),
            Action::Lever => (&LEVER_OPEN, Some(&LEVER_EACH), Some(&LEVER_SHUT)),
            Action::Break => (&BREAK_OPEN, Some(&BREAK_EACH), Some(&BREAK_SHUT)),
            Action::Muzzle => (&MUZZLE, None, None),
            Action::Spin => (&SPIN, None, None),
            Action::Cell | Action::Jars => (&CELL, None, None),
            Action::Tank => (&TANK, None, None),
            Action::Crank => (&CRANK, None, None),
            Action::Draw => (&DRAW, None, None),
            Action::Windlass => (&WINDLASS, None, None),
            Action::Hand => (&CELL, None, None),
        }
    }
    /// Loading so many: `need` of them are missing.
    pub fn loading(&self, need: u8) -> Reload {
        let (open, each, shut) = self.each();
        let need = need.max(1);
        let secs = match (each, self.action) {
            (None, Action::Jars) => [self.reload * 0.4 + self.reload * 0.6 * need as f32 / self.holds.max(1) as f32, 0.0, 0.0],
            (None, _) => [self.reload, 0.0, 0.0],
            // opening and shutting take as long as they take; the rest is by the round
            (Some(_), _) => { let a = (self.reload * 0.2).clamp(0.25, 0.8); [a, ((self.reload - 2.0 * a) / self.holds.max(1) as f32).max(0.22), a] }
        };
        Reload { open, each, shut, secs, n: if each.is_some() { need } else { 1 }, all: self.holds }
    }

    /// `t` seconds after the shot: the kick of it, and whatever has to be done by hand before the next.
    pub fn firing(&self, t: f32) -> Moment {
        let mut m = Moment::default();
        let kick = self.kick;
        // it comes back at once and settles slowly
        let back = (t / 0.03).min(1.0) * (-(t - 0.03).max(0.0) / 0.10).exp();
        let up = (t / 0.05).min(1.0) * (-(t - 0.05).max(0.0) / 0.16).exp();
        m.tip = [up * (3.0 + 15.0 * kick), up * kick * 2.0, -up * kick * 3.0];
        m.push = [0.0, up * kick * 0.8, back * (0.8 + 3.6 * kick)];
        let trig = (1.0 - (t - 0.05).max(0.0) / 0.10).clamp(0.0, 1.0);
        m.shares.both(Bone::Trigger, trig);
        let blow = |a: f32, b: f32| if t < a { t / a } else { (1.0 - (t - a) / (b - a)).clamp(0.0, 1.0) };
        let by_hand = |from: f32| ((t - from) / (self.pace - from - 0.06).max(0.1)).clamp(0.0, 1.0);
        match self.action {
            Action::Slide => { m.shares.both(Bone::Bolt, blow(0.025, 0.09)); m.shares.both(Bone::Hammer, 1.0) }
            Action::Auto | Action::Open => m.shares.both(Bone::Bolt, blow((self.pace * 0.35).min(0.03), (self.pace * 0.9).min(0.10))),
            Action::Wheel | Action::TopBreak => {
                m.shares.both(Bone::Hammer, 1.0 - blow(0.012, 0.012) + ((t - 0.2) / 0.12).clamp(0.0, 1.0));
                m.shares.set(Bone::Cylinder, ((t - 0.18) / 0.14).clamp(0.0, 1.0) / self.holds.max(1) as f32, 0.0);
            }
            Action::Bolt => {
                let q = by_hand(0.22);
                if q > 0.0 && q < 1.0 {
                    m.right = Reach { from: Where::Home, to: Where::Bolt, k: bump(q, 0.18, 0.86) };
                    m.shares.set(Bone::Bolt, bump(q, 0.30, 0.80), bump_in(q, 0.30, 0.48, 0.52, 0.70));
                    m.tip[2] -= 8.0 * bump(q, 0.25, 0.8);
                    m.tip[0] += 3.0 * bump(q, 0.25, 0.8);
                }
            }
            Action::Pump => {
                let q = by_hand(0.18);
                let p = bump_in(q, 0.10, 0.42, 0.50, 0.90);
                m.shares.both(Bone::Pump, p);
                m.shares.both(Bone::Bolt, p);
                m.left = Reach { from: Where::Pump, to: Where::Pump, k: 1.0 };
                m.tip[0] += 5.0 * p;
            }
            Action::Lever => {
                let q = by_hand(0.18);
                let p = bump_in(q, 0.10, 0.46, 0.52, 0.92);
                m.shares.both(Bone::Lever, p);
                m.shares.both(Bone::Bolt, p);
                m.right = Reach { from: Where::Home, to: Where::Lever, k: bump(q, 0.05, 0.95) };
                m.tip[0] += 6.0 * p;
            }
            Action::Muzzle => { m.shares.both(Bone::Hammer, 0.0); m.shares.both(Bone::Cover, (t / 0.02).min(1.0)) }
            Action::Draw | Action::Windlass => {
                // it is over before one sees it, and the string sings
                let q = (-t / 0.05).exp() * (t * 160.0).cos() * 0.10;
                for b in [Bone::StringU, Bone::StringD] {
                    m.shares.both(b, if t < 0.012 { 1.0 - t / 0.012 } else { -q });
                }
                m.shares.both(Bone::LimbU, 0.0);
                m.shares.both(Bone::LimbD, 0.0);
            }
            _ => {}
        }
        m
    }

    /// Drawn so far, for a bow; for anything that gathers itself, how much it has gathered.
    pub fn drawn(&self, k: f32) -> Moment {
        let mut m = Moment::default();
        if self.action == Action::Draw {
            for b in [Bone::StringU, Bone::StringD, Bone::LimbU, Bone::LimbD, Bone::Round] {
                m.shares.both(b, k);
            }
            m.right = Reach { from: Where::String, to: Where::String, k: 1.0 };
        }
        m.shares.both(Bone::Coil, k);
        m
    }

    /// It has jammed: struck, drawn back, looked into, drawn back again. `t` 0 .. 1.
    pub fn clearing(&self, t: f32) -> Moment {
        let mut m = Moment { work: ease(t / 0.15).min(ease((1.0 - t) / 0.15)), ..Default::default() };
        let hit = bump(t, 0.16, 0.24);
        m.left = Reach { from: Where::Home, to: Where::Side, k: bump(t, 0.08, 0.30) };
        m.push = [0.8 * hit, 0.0, 0.0];
        let pull = bump_in(t, 0.40, 0.48, 0.50, 0.54) + bump_in(t, 0.72, 0.80, 0.82, 0.86);
        m.right = Reach { from: Where::Home, to: Where::Bolt, k: bump(t, 0.34, 0.58) + bump(t, 0.66, 0.90) };
        for b in [Bone::Bolt, Bone::Pump] {
            m.shares.both(b, pull.min(1.0));
        }
        m.tip = [10.0 * m.work, 12.0 * m.work, (24.0 + 14.0 * bump(t, 0.56, 0.70)) * -m.work];
        m
    }

    /// Turned over, by somebody who likes it: `t` in seconds, for as long as they like.
    pub fn admired(&self, t: f32) -> Moment {
        let k = ease(t / 0.4);
        let q = (t * 0.9).sin();
        Moment { work: k, tip: [14.0 * k + 8.0 * (t * 0.6).cos() * k, 34.0 * q * k, -36.0 * (t * 0.75).sin() * k], push: [0.0, 1.0 * k, 0.0], ..Default::default() }
    }
    /// Turned over, by somebody who has no idea what it is: upside down, looked into, shaken.
    pub fn puzzled(&self, t: f32, who: f32) -> Moment {
        let k = ease(t / 0.35);
        let f = |a: f32, b: f32| (t * a + who * 6.28 + b).sin();
        let shake = bump((t * 0.31 + who).fract(), 0.70, 0.88) * (t * 24.0).sin();
        let left = if (t * 0.4 + who).fract() < 0.5 { Where::Side } else { Where::Muzzle };
        Moment {
            work: k,
            tip: [(26.0 * f(0.7, 0.0) + 8.0) * k + shake * 6.0, (48.0 * f(0.5, 1.0)) * k, 70.0 * f(0.42, 2.0) * k + shake * 8.0],
            push: [shake * 0.8, 1.2 * k, 0.0],
            left: Reach { from: Where::Home, to: left, k: bump((t * 0.8 + who).fract(), 0.15, 0.85) },
            ..Default::default()
        }
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Up from `a`, all the way by the middle, down again by `b`.
fn bump(t: f32, a: f32, b: f32) -> f32 {
    let q = (b - a) * 0.3;
    ease((t - a) / q).min(ease((b - t) / q))
}
/// Up from `a` to `b`, stays, down from `c` to `d`.
fn bump_in(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    ease((t - a) / (b - a)).min(1.0 - ease((t - c) / (d - c)))
}

impl Gesture {
    fn at(&self, t: f32) -> Moment {
        let t = t.clamp(0.0, 1.0);
        let j = self.keys.iter().position(|k| k.t > t).unwrap_or(self.keys.len()).max(1);
        let (a, b) = (&self.keys[j - 1], &self.keys[j.min(self.keys.len() - 1)]);
        let f = if b.t > a.t { ease((t - a.t) / (b.t - a.t)) } else { 1.0 };
        let l = |x: f32, y: f32| x + (y - x) * f;
        let l3 = |x: [f32; 3], y: [f32; 3]| [0, 1, 2].map(|i| l(x[i], y[i]));
        let mut m = Moment { left: Reach { from: a.left, to: b.left, k: f }, right: Reach { from: a.right, to: b.right, k: f }, work: l(a.work, b.work), post: l(a.post, b.post), tip: l3(a.tip, b.tip), push: l3(a.push, b.push), ..Default::default() };
        for Track(bone, keys) in self.tracks {
            let j = keys.iter().position(|k| k.0 > t).unwrap_or(keys.len());
            let v = if j == 0 { (keys[0].1, keys[0].2) } else if j == keys.len() { (keys[j - 1].1, keys[j - 1].2) } else {
                let (p, q) = (keys[j - 1], keys[j]);
                let f = ((t - p.0) / (q.0 - p.0)).clamp(0.0, 1.0);
                (p.1 + (q.1 - p.1) * f, p.2 + (q.2 - p.2) * f)
            };
            m.shares.set(*bone, v.0, v.1);
        }
        m.mag = self.mag.iter().find(|q| t >= q.0 && t < q.1).map_or(Kept::In, |q| q.2);
        for (a, b, hand, what) in self.cargo {
            if t >= *a && t < *b {
                m.cargo[*hand] = Some(*what);
            }
        }
        m
    }
}

impl Reload {
    pub fn secs(&self) -> f32 {
        self.secs[0] + self.secs[1] * if self.each.is_some() { self.n as f32 } else { 0.0 } + if self.shut.is_some() { self.secs[2] } else { 0.0 }
    }
    /// Which gesture is going on, and how far along.
    fn stage(&self, t: f32) -> (&'static Gesture, f32, u8) {
        let Some(each) = self.each else { return (self.open, t / self.secs[0], 0) };
        if t < self.secs[0] {
            return (self.open, t / self.secs[0], 0);
        }
        let u = (t - self.secs[0]) / self.secs[1];
        if u < self.n as f32 {
            return (each, u.fract(), u as u8);
        }
        (self.shut.unwrap_or(each), (t - self.secs[0] - self.secs[1] * self.n as f32) / self.secs[2], self.n)
    }
    pub fn at(&self, t: f32) -> Moment {
        let (g, u, n) = self.stage(t.max(0.0));
        let mut m = g.at(u);
        if self.each.is_some() {
            // the cylinder goes on by one for each
            m.shares.set(Bone::Cylinder, (n as f32 + if n < self.n { ease((u - 0.75) / 0.25) } else { 0.0 }) / self.all.max(1) as f32, 0.0);
        }
        m
    }
    /// How many are in by then.
    pub fn loaded(&self, t: f32) -> u8 {
        match self.each {
            None => if t >= self.secs[0] * 0.8 { self.all } else { 0 },
            Some(_) => (((t - self.secs[0]) / self.secs[1] + 0.3).max(0.0) as u8).min(self.n),
        }
    }
    /// What is heard between two instants.
    pub fn cues(&self, from: f32, to: f32) -> impl Iterator<Item = Cue> + '_ {
        let mut v = vec![];
        let mut add = |g: &'static Gesture, at: f32, secs: f32| for (t, c) in g.cues {
            let q = at + t * secs;
            if q > from && q <= to {
                v.push(*c);
            }
        };
        add(self.open, 0.0, self.secs[0]);
        if let Some(e) = self.each {
            for i in 0..self.n {
                add(e, self.secs[0] + i as f32 * self.secs[1], self.secs[1]);
            }
            if let Some(s) = self.shut {
                add(s, self.secs[0] + self.n as f32 * self.secs[1], self.secs[2]);
            }
        }
        v.into_iter()
    }
    /// From here on, only the shutting of it is left: for whoever cannot wait any longer.
    pub fn enough(&self, t: f32) -> f32 {
        if self.each.is_none() { t } else { (self.secs[0] + self.secs[1] * self.n as f32).max(t) }
    }
}

/// The three or four ways each kind of hand weapon is swung, one after another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swing {
    /// from the right shoulder down to the left hip
    Down,
    /// and back up
    Back,
    /// level, from the right
    Across,
    /// straight down on the head
    Over,
    Thrust,
    /// low, at the legs
    Low,
    /// a flick of the wrist, from above
    Lash,
    /// the butt or the pommel, short
    Butt,
}
impl Class {
    pub fn swings(self) -> &'static [Swing] {
        use Swing::*;
        match self {
            Class::Knife | Class::Scalpel => &[Thrust, Across, Back],
            Class::Cleaver | Class::Hatchet => &[Down, Across, Over],
            Class::Sword => &[Down, Back, Thrust, Across],
            Class::Curved => &[Down, Back, Over, Across],
            Class::Great => &[Over, Across, Down],
            Class::Mace | Class::Cudgel => &[Down, Across, Over],
            Class::Board => &[Across, Over, Down],
            Class::Sledge => &[Over, Across],
            Class::Spear => &[Thrust, Thrust, Low],
            Class::Bill => &[Over, Across, Thrust],
            Class::Whip => &[Lash, Lash, Across],
            Class::Baton => &[Down, Thrust, Across],
            Class::Prod | Class::Stick => &[Thrust, Thrust, Low],
            _ => &[Butt],
        }
    }
    /// Is it anything a rifleman's hold would do for?
    pub fn is_long(self) -> bool {
        matches!(self.hold(), Hold::Shoulder | Hold::Hip | Hold::Pole | Hold::Both)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn works(c: Class, action: Action) -> Works {
        let b = c.base();
        Works { class: c, action, boxed: false, holds: b.load.max(1), reload: b.reload.max(1.0), pace: b.pace, kick: b.kick }
    }

    /// Every way of loading begins and ends with the hands where they belong, makes a sound, and puts in
    /// what was missing.
    #[test]
    fn loading_ends_where_it_began() {
        for c in Class::ALL.iter().filter(|c| c.base().load > 0) {
            for a in [Action::Slide, Action::Wheel, Action::TopBreak, Action::Auto, Action::Bolt, Action::Pump, Action::Lever, Action::Break, Action::Muzzle, Action::Spin, Action::Cell, Action::Jars, Action::Crank, Action::Tank, Action::Draw, Action::Windlass, c.action()] {
                let w = works(*c, a);
                let r = w.loading(w.holds);
                let (a0, z) = (r.at(0.0), r.at(r.secs()));
                assert_eq!((a0.left.from, z.left.to), (Where::Home, Where::Home), "{c:?} {a:?}");
                assert!(z.work < 0.25 && z.post.abs() < 0.01 && z.mag == Kept::In, "{c:?} {a:?}: {z:?}");
                assert_eq!(r.loaded(r.secs()), w.holds, "{c:?} {a:?}");
                assert_eq!(r.loaded(0.0), 0);
                assert!(r.cues(-1.0, r.secs()).count() >= 1, "{c:?} {a:?} is silent");
                let mut was = 0;
                for i in 0..200 {
                    let t = r.secs() * i as f32 / 200.0;
                    let n = r.loaded(t);
                    assert!(n >= was);
                    was = n;
                    let m = r.at(t);
                    assert!(m.tip.iter().chain(&m.push).all(|v| v.is_finite()) && m.shares.0.iter().all(|s| s.0.is_finite() && s.1.is_finite()));
                    // whatever is in the hand is not also in the weapon
                    if m.mag == Kept::Hand {
                        assert_eq!(m.cargo[0], Some(Cargo::Mag), "{c:?} {a:?} at {t}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_shot_settles() {
        for c in Class::ALL.iter().filter(|c| c.flies()) {
            let w = works(*c, c.action());
            let (a, z) = (w.firing(0.03), w.firing(w.pace.max(0.9) + 0.4));
            assert!(a.push[2] >= z.push[2] && z.push[2].abs() < 0.2, "{c:?}");
            assert!(z.shares.of(Bone::Bolt).1.abs() < 0.01, "{c:?} is left open");
        }
    }
}
