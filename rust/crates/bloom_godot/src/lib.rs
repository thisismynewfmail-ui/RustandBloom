//! Godot binding for Rust & Bloom.
mod conv;
mod rig;
mod terrain;

use godot::prelude::*;

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {}
