//! Godot binding for Rust & Bloom.
mod arms;
mod art;
mod ask;
mod bearings;
mod blaze;
mod cards;
mod carts;
mod cast;
mod conv;
mod dash;
mod drive;
mod gard;
mod herd;
mod iron;
mod kept;
mod lid;
mod marks;
mod mind;
mod movers;
mod plans;
mod play;
mod powers;
mod quick;
mod racks;
mod rig;
mod sim;
mod sky;
mod terrain;
mod trigger;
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
