// A bench for the animation module by itself: everything else is taken from the core as it was built last.
#![allow(dead_code, unused_imports, unused)]
pub use bloom_core::{body, civ, color, crew, genome, mood, noise, rng, world};
pub mod droid {
    pub use bloom_core::droid::*;
    pub mod form {
        pub use bloom_core::droid::form::*;
        include!("slack.rs");
    }
}
pub mod life {
    pub use bloom_core::life::*;
    pub mod passion {
        pub struct Show { pub act: crate::anim::Act, pub stance: crate::anim::Stance, pub feel: &'static str, pub secs: (f32, f32) }
        pub const SHOWS: &[Show] = &[];
    }
}
pub mod anim;
