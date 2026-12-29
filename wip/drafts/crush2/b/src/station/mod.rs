pub use bloom_a::station::*;
use crate::kit::Bench;
use crate::rig::{Pose, Rig};
use crate::score::Score;
use glam::Vec3;
pub mod over;
pub mod jaws;
pub mod shredder;
pub mod cuber;
pub mod mangle;
pub const ALL: &[Make] = &[hanger::MAKE, cup::MAKE, belt::MAKE, cuber::MAKE, jaws::MAKE, shredder::MAKE, mangle::MAKE];
pub fn by_id(id: &str) -> Option<&'static Make> { ALL.iter().find(|m| m.id == id) }
