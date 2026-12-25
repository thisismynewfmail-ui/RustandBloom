//! Godot binding for Rust & Bloom.
mod conv;
mod rig;

use godot::prelude::*;

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {}
