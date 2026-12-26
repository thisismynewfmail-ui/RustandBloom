//! Godot binding for Rust & Bloom.
mod cast;
mod conv;
mod rig;
mod sim;
mod sky;
mod terrain;
mod world;

use godot::prelude::*;

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {}
