//! Godot binding for Rust & Bloom.
mod another;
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
mod droids;
mod gard;
mod flock;
mod heads;
mod herd;
mod iron;
mod kept;
mod laps;
mod lid;
mod marks;
mod mill;
mod mill_air;
mod mill_ear;
mod mill_hall;
mod mill_growth;
mod mill_lamps;
mod mill_show;
mod milled;
mod mind;
mod movers;
mod palms;
mod parts;
mod plans;
mod play;
mod powers;
mod pressed;
mod quick;
mod racks;
mod restless;
mod rig;
mod sim;
mod sky;
mod terrain;
mod trigger;
mod works;
mod works_cage;
mod works_goods;
mod works_hand;
mod works_many;
mod works_pages;
mod works_trial;
mod works_ways;
mod world;

use godot::prelude::*;

/// Which scripts this library belongs to. `tests/bridge.rs` works it out from everything that is offered here, `game.gd` has the
/// same, and the start scripts look for it in the compiled file before they start anything.
pub const EDITION: &str = "bloom-bridge-440eb80f";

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
