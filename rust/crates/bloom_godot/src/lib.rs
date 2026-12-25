//! Godot binding for Rust & Bloom.
mod conv;
mod rig;
mod sky;
mod terrain;
mod world;

use godot::prelude::*;

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {}
