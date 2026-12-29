#!/bin/bash
# the crate as it is in the tree now, in a folder of my own
S=/tmp/claude-0/s/988394540130/scratchpad; R=/home/user/RustandBloom/rust/crates/bloom_mill; D=$S/mill/sound/crate
mkdir -p $D && (cd $R && tar cf - src examples) | (cd $D && tar xf -)
cat > $D/Cargo.toml <<'T'
[package]
name = "bloom_mill"
version = "0.1.0"
edition = "2021"
[dependencies]
glam = { version = "0.30", features = ["serde"] }
serde = { version = "1", features = ["derive", "rc"] }
rustc-hash = "2"
[profile.quick]
inherits = "dev"
opt-level = 1
debug = false
codegen-units = 256
[profile.quick.package."*"]
opt-level = 3
T
