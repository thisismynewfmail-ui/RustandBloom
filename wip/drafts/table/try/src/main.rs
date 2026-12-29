#![allow(dead_code, unused_imports)]
// My machines by themselves, with the picture tool: a small thing to build.
pub use bloom_mill::{arm, bale, body, check, dice, doll, draw, fly, heard, kit, line, paint, phrases, rig, score, shapes, squash, stuff, track};
pub mod station {
    pub use bloom_mill::station::*;
    pub mod trial;
}
mod tool;
mod checks;
use station::Make;
pub static ALL: &[&Make] = &[&station::trial::MAKE, &bloom_mill::station::cradle::MAKE, &bloom_mill::station::clasp::MAKE, &bloom_mill::station::usher::MAKE, &bloom_mill::station::crossing::MAKE, &bloom_mill::station::fitting::MAKE, &bloom_mill::station::round::MAKE];
pub fn mine(id: &str) -> Option<&'static Make> {
    ALL.iter().copied().find(|m| m.id == id).or_else(|| bloom_mill::station::by_id(id))
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("every") => checks::every(),
        _ => tool::main(),
    }
}
