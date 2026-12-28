//! Rust & Bloom simulation core. Knows nothing about Godot.
// angles in poses and plans are drawn by eye; one that is close to a sixth of pi is not pi
#![allow(clippy::approx_constant)]
pub mod anim;
pub mod body;
pub mod civ;
pub mod color;
pub mod crew;
pub mod droid;
pub mod genome;
pub mod ledger;
pub mod life;
pub mod llm;
pub mod mood;
pub mod nn;
pub mod noise;
pub mod rng;
pub mod save;
pub mod sound;
pub mod time;
pub mod world;
