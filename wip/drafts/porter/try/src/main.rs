pub use bloom_mill::{arm, bale, body, cage, check, dice, doll, draw, flow, fly, growth, hall, heard, kit, lay, lights, line, paint, phrases, plan, ride, rig, score, shapes, shown, squash, stuff, toy, track, ways, works};
pub mod station {
    pub use bloom_mill::station::*;
    pub mod porter;
    pub mod magpie;
    pub const ALL: &[Make] = &[porter::MAKE, magpie::MAKE];
    pub fn by_id(id: &str) -> Option<&'static Make> { ALL.iter().find(|m| m.id == id).or_else(|| bloom_mill::station::by_id(id)) }
}
mod tool;
fn main() { tool::main() }
