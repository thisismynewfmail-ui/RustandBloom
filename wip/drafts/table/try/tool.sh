#!/bin/bash
# the picture tool as it is in my copy, for the machines of this small crate
sed -e 's/station::by_id(words\[1\])/crate::mine(words[1])/g' -e 's/station::ALL\.iter()/crate::ALL.iter()/g' -e 's/for m in station::ALL/for m in crate::ALL/g' -e 's/^fn main()/pub fn main()/' -e 's/^\/\/! /\/\/ /' -e 's/^\/\/!$/\/\//' -e 's/cradle::GATE/bloom_mill::station::cradle::GATE/' /tmp/claude-0/s/988394540130/scratchpad/mill/table/next/rust/crates/bloom_mill/examples/mill.rs > /tmp/claude-0/s/988394540130/scratchpad/mill/table/try/src/tool.rs
