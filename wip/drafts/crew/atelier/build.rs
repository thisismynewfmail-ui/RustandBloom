//! Points the modules of this little crate at a checkout of the game: `ATELIER=/path/to/checkout cargo run ..`
use std::{env, fs, path::Path};
fn main() {
    let root = env::var("ATELIER").unwrap_or_else(|_| "/home/user/RustandBloom".into());
    let src = format!("{root}/rust/crates/bloom_core/src");
    let mut out = String::new();
    for m in ["body", "droid"] { out += &format!("#[path = \"{src}/{m}/mod.rs\"]\npub mod {m};\n"); }
    for m in ["genome", "color", "noise", "rng", "mood"] { out += &format!("#[path = \"{src}/{m}.rs\"]\npub mod {m};\n"); }
    // the few things of the world that bodies and androids know by name
    let person = fs::read_to_string(format!("{src}/life/person.rs")).unwrap();
    let a = person.find("pub enum Role {").unwrap();
    let role = &person[a..a + person[a..].find("\n}").unwrap() + 2];
    let med = fs::read_to_string(format!("{src}/life/med.rs")).unwrap();
    let a = med.find("pub enum Part {").unwrap();
    let part = &med[a..a + med[a..].find('}').unwrap() + 1];
    out += &format!("pub mod life {{\n pub mod person {{ use serde::{{Serialize, Deserialize}};\n #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n {role}\n }}\n pub mod med {{ use serde::{{Serialize, Deserialize}};\n #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n {part}\n impl Part {{ pub fn region(self) -> usize {{ 0 }} }}\n }}\n}}\n");
    let style = fs::read_to_string(format!("{src}/civ/style.rs")).unwrap();
    let consts: String = style.lines().filter(|l| l.starts_with("pub const ") && l.contains(": u8 = ")).map(|l| format!("  {l}\n")).collect();
    out += &format!("pub mod civ {{ pub mod style {{\n{consts} }} }}\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("mods.rs"), out).unwrap();
    println!("cargo:rerun-if-env-changed=ATELIER");
    println!("cargo:rerun-if-changed={src}/life/person.rs");
    println!("cargo:rerun-if-changed=build.rs");
}
