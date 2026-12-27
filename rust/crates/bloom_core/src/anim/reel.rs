//! What a body does about having been struck, all by itself, before anybody in it has thought about it.
//!
//! It goes by where the blow landed and by what it was made of. Current makes an arm go rigid and then hang;
//! through the trunk it makes a bow of the whole back. A bullet jerks whatever it hits and is gone; a club takes
//! the body along with it. A lash makes the back arch away and a hand fly to the place. Whoever is on fire beats
//! at it with both hands. All of it is laid over whatever they were doing, weapon and all.

use super::*;
use crate::life::med::Part;
use bloom_arms::Harm;

/// The latest blow, as the body has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reel {
    pub part: Part,
    pub how: Harm,
    /// 0 a tap .. 1.4 no getting up from
    pub force: f32,
    /// seconds since
    pub t: f32,
    /// the way it was going, world
    pub dir: Vec3,
    /// which one it is, to tell it from the last
    pub n: u32,
}

/// What passes off by itself, or goes on until it does (`life/med.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Woe {
    /// left arm, right arm, left leg, right leg: 1 hanging there
    pub limp: [f32; 4],
    pub alight: f32,
    pub chill: f32,
    pub acid: f32,
    pub ring: f32,
    /// dread of what is being pointed at them, or of what was
    pub cringe: f32,
}
impl Woe {
    pub fn of(b: &crate::life::med::Body) -> Woe {
        Woe { limp: b.limp, alight: b.alight, chill: b.chill, acid: b.acid, ring: b.ring, cringe: 0.0 }
    }
}
