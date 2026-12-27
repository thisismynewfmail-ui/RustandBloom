//! Everything with wheels, and the boats.
pub mod calls;
pub mod chauffeur;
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
pub use chauffeur::Auto;
pub use fleet::*;
pub use makes::*;
pub use motion::*;
pub use ride::Side;
pub use road::{lane, right};
pub use roll::Sweep;
pub use trip::{cruise, Trip};

use crate::world::wheels::{keeps_left, Dress};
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
    /// four doors, the back, the hood: 0 shut .. 1 open
    pub open: [f32; 6],
    /// headlamps, tail lamps, which side flashes, reversing and beacon; as the shader takes them
    pub lamps: [f32; 4],
    /// rust, dirt, blood
    pub worn: [f32; 3],
    /// engine speed and how far the pedal is down, 0 .. 1; nought and nought when it is off
    pub revs: f32,
    pub gas: f32,
    pub running: bool,
    pub fuel: f32,
    /// smoke from where there should be none
    pub smoke: f32,
    /// how badly the tyres are losing hold
    pub skid: f32,
    /// legs on the pedals, arms at the oars: turns so far
    pub turns: f32,
    /// how hard each oar is pulled, left and right, -1 .. 1
    pub oars: [f32; 2],
    /// nobody has moved it for a while
    pub still: bool,
    /// somebody has the reins, and something is pulling on them
    pub reins: bool,
    /// a battery and not a tank
    pub electric: bool,
    /// blue light and siren
    pub siren: bool,
    /// it is being sounded just now
    pub horn: bool,
}
