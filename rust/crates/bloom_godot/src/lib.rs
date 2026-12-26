//! Godot binding for Rust & Bloom.
mod art;
mod ask;
mod cast;
mod conv;
mod drive;
mod fumes;
mod gard;
mod herd;
mod iron;
mod kept;
mod marks;
mod mind;
mod play;
mod powers;
mod rig;
mod sim;
mod sky;
mod terrain;
mod wheels;
mod world;

use godot::prelude::*;

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {
    fn on_stage_deinit(stage: InitStage) {
        if stage == InitStage::Scene {
            kept::give_back();
        }
        // the library is about to go: nobody may still be running in it. Most are done in
        // a moment, but one waiting on a language model's answer could be a minute
        if stage == InitStage::Scene && bloom_core::crew::home(std::time::Duration::from_secs(3)) > 0 {
            extern "C" {
                fn _exit(code: i32) -> !;
            }
            // SAFETY: ends the process at once, which is the point
            unsafe { _exit(0) }
        }
    }
}
