#!/bin/bash
# the animator as it is in motion/work, file by file, but for the beasts
rm -rf /tmp/claude-0/s/988394540130/scratchpad/motion/lab/core/src/anim
mkdir -p /tmp/claude-0/s/988394540130/scratchpad/motion/lab/core/src/anim
for f in /tmp/claude-0/s/988394540130/scratchpad/motion/work/rust/crates/bloom_core/src/anim/*; do b=$(basename $f); [ $b = beast.rs ] || ln -s $f /tmp/claude-0/s/988394540130/scratchpad/motion/lab/core/src/anim/$b; done
echo "// (none here)" > /tmp/claude-0/s/988394540130/scratchpad/motion/lab/core/src/anim/beast.rs
ln -sfn /tmp/claude-0/s/988394540130/scratchpad/motion/work/rust/crates/bloom_core/examples/droids.rs /tmp/claude-0/s/988394540130/scratchpad/motion/lab/core/examples/droids.rs
ln -sfn /tmp/claude-0/s/988394540130/scratchpad/motion/work/rust/crates/bloom_mill/src /tmp/claude-0/s/988394540130/scratchpad/motion/lab/mill/src
