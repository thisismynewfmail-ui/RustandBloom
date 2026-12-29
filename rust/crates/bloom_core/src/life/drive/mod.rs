//! Everything that is pushed, pedalled, pulled by a beast or rowed. Nothing here has an engine.
pub mod driver;
pub mod fleet;
pub mod makes;
pub mod motion;
pub mod ride;
pub mod road;
pub mod roll;
pub mod trip;
#[cfg(test)]
mod street;
#[cfg(test)]
mod tests;
pub use driver::Auto;
pub use fleet::*;
pub use makes::*;
pub use motion::*;
pub use ride::Side;
pub use road::{lane, right};
pub use roll::Sweep;
pub use trip::{pace_of, Trip};

use crate::world::carts::{has_lantern, keeps_left, Dress};
use glam::Vec3;

/// Which vehicle. One that was put down as a prop keeps that prop's number.
pub type Vid = u32;

/// What the screen needs to know of a vehicle.
#[derive(Clone, Debug)]
pub struct Shape {
    pub id: Vid,
    pub dress: Dress,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub vel: Vec3,
    /// how far the front wheels are turned, radians, left positive
    pub steer: f32,
    /// how far it has rolled, metres: front wheels, rear wheels
    pub rolled: [f32; 2],
    /// how far each wheel hangs below where it rests, metres
    pub sag: [f32; 4],
    /// the ground under the front wheels, above that under the middle
    pub front: f32,
    /// its doors, left and right, and the back: 0 shut .. 1 open
    pub open: [f32; 3],
    /// the lantern is lit
    pub lit: bool,
    /// rust, dirt, blood
    pub worn: [f32; 3],
    /// how hard whoever drives means it to go, 0 .. 1
    pub go: f32,
    /// legs on the pedals, arms at the oars: turns so far
    pub turns: f32,
    /// how hard each oar is pulled, left and right, -1 .. 1
    pub oars: [f32; 2],
    /// nobody has moved it for a while
    pub still: bool,
    /// somebody has the reins, and something is pulling on them
    pub reins: bool,
    /// how far ahead its lantern lights the road, and how fast it goes flat out: metres, and metres a second
    pub lamp: f32,
    pub top: f32,
}
