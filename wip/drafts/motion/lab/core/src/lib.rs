#![allow(clippy::approx_constant)]
pub use bloom_base::{body, civ, color, droid, genome, mood, noise, rng, world};
pub mod life {
    pub use bloom_base::life::{double, item, med, mill, person};
    pub mod passion { pub struct Show { pub feel: &'static str, pub act: crate::anim::Act, pub stance: crate::anim::Stance, pub secs: (f32, f32) } pub const SHOWS: &[Show] = &[]; }
}
pub mod anim;
