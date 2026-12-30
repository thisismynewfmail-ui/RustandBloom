//! The gunsmith of Rust & Bloom: what a weapon is, who made it, what it is put together from, how it
//! looks and how it works. There are no people in here and no engine; it compiles in seconds, so
//! that one can look at what one is making.

pub mod ammo;
pub mod check;
pub mod class;
pub mod coats;
pub mod dice;
pub mod draw;
pub mod finish;
pub mod frame;
pub mod kit;
pub mod load;
pub mod look;
pub mod maker;
pub mod mark;
pub mod mech;
pub mod model;
pub mod name;
pub mod of;
pub mod paint;
pub mod parts;
pub mod piece;
pub mod quirk;
pub mod skin;
pub mod story;
pub mod weave;

pub use frame::Frame;
pub use class::{Action, Class, Era, Harm, Hold};
pub use load::Load;
pub use maker::Maker;
pub use model::Model;
pub use piece::{Piece, Weapon};
pub use quirk::Trick;
