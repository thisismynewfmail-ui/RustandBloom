//! Godot binding for Rust & Bloom.
mod agents;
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
mod cords;
mod dash;
mod drive;
mod droids;
mod field;
mod gard;
mod genesis;
mod goods;
mod flock;
mod frost;
mod heads;
mod herd;
mod iron;
mod kept;
mod laps;
mod lid;
mod marks;
mod mill;
mod mill_air;
mod mill_band;
mod mill_ear;
mod great;
mod great_far;
mod great_shade;
mod great_stroke;
mod great_window;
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
mod plenty;
mod powers;
mod pressed;
mod quick;
mod racks;
mod restless;
mod rig;
mod second;
mod nest;
mod nest_show;
mod sim;
mod strewn;
mod sky;
mod stand;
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
pub const EDITION: &str = "bloom-bridge-acd77677";

struct Bloom;

#[gdextension]
unsafe impl ExtensionLibrary for Bloom {
    fn on_stage_init(stage: InitStage) {
        if stage == InitStage::Scene {
            few_heaps();
        }
    }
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

/// On Linux the system lays a heap of its own for nearly every thread that asks it for memory, and keeps in each of them what has been given back. Here a dozen threads make bodies, machines
/// and ground, and hand them over to another one: what the game holds without needing it grew to more than a gigabyte within half an hour in a scrap works. So all of them share three heaps, and
/// whatever is large is asked of the system by itself and given back to it at once.
fn few_heaps() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        extern "C" {
            fn mallopt(what: std::ffi::c_int, to: std::ffi::c_int) -> std::ffi::c_int;
        }
        const HEAPS: std::ffi::c_int = -8;
        const LARGE: std::ffi::c_int = -3;
        const LEFT_AT_THE_END: std::ffi::c_int = -1;
        // SAFETY: tells the allocator how it is to go about it from now on; what has been handed out already stays as it is
        unsafe {
            mallopt(HEAPS, 3);
            mallopt(LARGE, 2 << 20);
            mallopt(LEFT_AT_THE_END, 32 << 20);
        }
    }
}
