//! Godot binding for Rust & Bloom.
mod art;
mod ask;
mod cast;
mod conv;
mod gard;
mod herd;
mod mind;
mod play;
mod rig;
mod sim;
mod sky;
mod terrain;
mod world;

use godot::prelude::*;

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {}
