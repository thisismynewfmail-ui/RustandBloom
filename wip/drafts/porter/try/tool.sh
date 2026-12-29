#!/bin/bash
# makes src/tool.rs out of the picture tool of the copy
sed -e 's/bloom_mill::/crate::/g' -e '/^\/\/!/d' -e 's/^fn main()/pub fn main()/' /tmp/claude-0/s/988394540130/scratchpad/copy/porter/rust/crates/bloom_mill/examples/mill.rs > /tmp/claude-0/s/988394540130/scratchpad/mill/porter/try/src/tool.rs
