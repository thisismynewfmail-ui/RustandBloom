#![allow(dead_code, unused_imports)]
// My machines by themselves, with the picture tool: a small thing to build.
pub use bloom_mill::*;
mod tool;
mod checks;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("every") => checks::every(),
        Some("through") => checks::through(),
        Some("asked") => checks::asked(),
        _ => tool::main(),
    }
}
